//! SQLite storage: builds, the uniques each build wants, and what players have found.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension, Result, params, params_from_iter};

use crate::catalog::CatalogEntry;
use crate::ladder;
use crate::mechanics::{MECHANICS, RENAMED};
use crate::pob::{SLOT_ORDER, UniqueNeed};
use crate::sources::page_link;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS builds (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    source TEXT NOT NULL,
    added_at TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS builds_owner_name ON builds(owner_id, lower(name));
CREATE TABLE IF NOT EXISTS wanted (
    build_id INTEGER NOT NULL REFERENCES builds(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    base TEXT NOT NULL,
    slot TEXT NOT NULL,
    count INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS wanted_build ON wanted(build_id);
CREATE TABLE IF NOT EXISTS found (
    owner_id INTEGER NOT NULL,
    key TEXT NOT NULL,
    name TEXT NOT NULL,
    count INTEGER NOT NULL,
    source TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    PRIMARY KEY (owner_id, key)
);
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
-- Uniques a player took off their wishlist on the website. Their builds can't bring them back.
CREATE TABLE IF NOT EXISTS dismissed (
    owner_id INTEGER NOT NULL,
    key TEXT NOT NULL,
    PRIMARY KEY (owner_id, key)
);
CREATE TABLE IF NOT EXISTS farms (
    owner_id INTEGER NOT NULL,
    mechanic TEXT NOT NULL,
    PRIMARY KEY (owner_id, mechanic)
);
CREATE TABLE IF NOT EXISTS uniques (
    key TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    base TEXT NOT NULL,
    item_class TEXT NOT NULL,
    slot TEXT NOT NULL,
    image_url TEXT NOT NULL,
    wiki_url TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS drops (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS showcases (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner_id INTEGER NOT NULL,
    item_text TEXT NOT NULL,
    source TEXT NOT NULL,
    note TEXT NOT NULL,
    image_url TEXT NOT NULL,
    channel_id INTEGER NOT NULL DEFAULT 0,
    message_id INTEGER NOT NULL DEFAULT 0,
    posted_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS accounts (
    key TEXT PRIMARY KEY,
    account TEXT NOT NULL,
    owner_id INTEGER NOT NULL
);
-- Website sign-ins, kept so a restart doesn't end them. Only a hash of each token is stored.
CREATE TABLE IF NOT EXISTS sessions (
    token_hash TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL,
    expires INTEGER NOT NULL
);
-- Picture address for each unique and released base name (db::key of the name), for pasted items.
CREATE TABLE IF NOT EXISTS art (
    key TEXT PRIMARY KEY,
    url TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS ladder (
    rank INTEGER NOT NULL,
    account TEXT NOT NULL,
    character TEXT NOT NULL,
    class_id TEXT NOT NULL,
    level INTEGER NOT NULL
);
";

pub const WISHLIST: &str = "Wishlist";
pub const WISHLIST_SOURCE: &str = "(wishlist)";
const CATALOG_KEY: &str = "catalog_updated_at";

/// Columns added after the first release; added to older databases on startup.
const MIGRATIONS: [(&str, &str, &str); 7] = [
    ("wanted", "core", "INTEGER NOT NULL DEFAULT 0"),
    ("builds", "last_active", "TEXT"),
    ("builds", "warned_at", "TEXT"),
    ("builds", "class_name", "TEXT NOT NULL DEFAULT ''"),
    ("builds", "ascendancy", "TEXT NOT NULL DEFAULT ''"),
    // The build's page (pobb.in / poe.ninja / pastebin / maxroll), for the website.
    ("builds", "link", "TEXT"),
    // The build its owner says they're playing (at most one each), picked on the website.
    ("builds", "playing", "INTEGER NOT NULL DEFAULT 0"),
];

/// Sources longer than this are pasted PoB codes, never links (skipped by the link backfill).
const MAX_LINK_SOURCE: i64 = 500;

/// Catalog lookup key: case-insensitive, and phone keyboards' curly apostrophes count as straight.
pub fn key(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .replace(['\u{2019}', '\u{2018}'], "'")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildRow {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub source: String,
    pub added_at: String,
}

impl BuildRow {
    fn from_row(r: &rusqlite::Row<'_>) -> Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            owner_id: r.get(1)?,
            name: r.get(2)?,
            source: r.get(3)?,
            added_at: r.get(4)?,
        })
    }
}

/// One real build (wishlists excluded), for the website.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterRow {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub class_name: String,
    pub ascendancy: String,
    pub link: Option<String>,
    pub added_at: String,
    /// The owner picked this as the one they're playing.
    pub playing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    pub owner_id: i64,
    pub name: String,
    pub base: String,
    pub slot: String,
    pub remaining: u32,
    /// Build-enabling (vs nice to have).
    pub core: bool,
}

/// Where a "found" came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundSource {
    Manual,
    Api,
}

impl FoundSource {
    fn as_str(self) -> &'static str {
        match self {
            FoundSource::Manual => "manual",
            FoundSource::Api => "api",
        }
    }
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, false)
}

fn cutoff(days: f64) -> String {
    let secs = (days * 86400.0) as i64;
    (Utc::now() - Duration::seconds(secs)).to_rfc3339_opts(SecondsFormat::Secs, false)
}

fn mechanic_index(m: &str) -> usize {
    MECHANICS
        .iter()
        .position(|x| *x == m)
        .unwrap_or(MECHANICS.len())
}

fn slot_index(slot: &str) -> usize {
    SLOT_ORDER
        .iter()
        .position(|x| *x == slot)
        .unwrap_or(SLOT_ORDER.len())
}

/// One build's want of a unique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedSource {
    pub unique: String,
    pub build: String,
    pub added_by_name: bool,
}

/// What a league-start wipe removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wiped {
    pub builds: usize,
    pub finds: usize,
    pub showcases: usize,
    pub farms: usize,
}

/// One stored item showcase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Showcase {
    pub id: i64,
    pub owner_id: i64,
    pub item_text: String,
    pub source: String,
    pub note: String,
    pub image_url: String,
    pub channel_id: u64,
    pub message_id: u64,
    pub posted_at: String,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA foreign_keys = ON")?;
        conn.execute_batch(SCHEMA)?;
        for (table, column, decl) in MIGRATIONS {
            let mut cols: HashSet<String> = HashSet::new();
            {
                let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
                let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
                for c in rows {
                    cols.insert(c?);
                }
            }
            if !cols.contains(column) {
                conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {decl}"))?;
                if column == "last_active" {
                    // Existing builds start their 21-day clock now, not from when they were added.
                    conn.execute("UPDATE builds SET last_active = ?", [now()])?;
                }
            }
        }
        // Renamed mechanics keep their farmers (OR IGNORE: someone already on the new name keeps one row).
        for (old, new) in RENAMED {
            conn.execute(
                "UPDATE OR IGNORE farms SET mechanic = ?2 WHERE mechanic = ?1",
                params![old, new],
            )?;
        }
        // Mechanics removed from mechanics.rs stop showing up in /farms.
        let marks = vec!["?"; MECHANICS.len()].join(",");
        conn.execute(
            &format!("DELETE FROM farms WHERE mechanic NOT IN ({marks})"),
            params_from_iter(MECHANICS.iter()),
        )?;
        let db = Self { conn };
        db.backfill_links()?;
        Ok(db)
    }

    /// Builds added from a supported link before links were stored get their page link.
    fn backfill_links(&self) -> Result<()> {
        let rows: Vec<(i64, String)> = {
            let mut stmt = self.conn.prepare(
                "SELECT id, source FROM builds WHERE link IS NULL AND source != ? AND length(source) <= ?",
            )?;
            let it = stmt.query_map(params![WISHLIST_SOURCE, MAX_LINK_SOURCE], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
            it.collect::<Result<_>>()?
        };
        let found: Vec<(i64, String)> = rows
            .into_iter()
            .filter_map(|(id, source)| page_link(&source).map(|l| (id, l)))
            .collect();
        if found.is_empty() {
            return Ok(());
        }
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare("UPDATE builds SET link = ? WHERE id = ?")?;
            for (id, link) in &found {
                stmt.execute(params![link, id])?;
            }
        }
        tx.commit()
    }

    /// Raw connection, for tests elsewhere in the crate that need to age rows.
    #[cfg(test)]
    pub(crate) fn conn_for_tests(&self) -> &Connection {
        &self.conn
    }

    // --- builds -----------------------------------------------------------
    /// `upsert_build_linked` without a link.
    pub fn upsert_build(
        &self,
        owner_id: i64,
        name: &str,
        source: &str,
        uniques: &[UniqueNeed],
        class_name: &str,
        ascendancy: &str,
    ) -> Result<i64> {
        self.upsert_build_linked(
            owner_id, name, source, uniques, class_name, ascendancy, None,
        )
    }

    /// Save a build, replacing the player's build with the same name (and its link).
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_build_linked(
        &self,
        owner_id: i64,
        name: &str,
        source: &str,
        uniques: &[UniqueNeed],
        class_name: &str,
        ascendancy: &str,
        link: Option<&str>,
    ) -> Result<i64> {
        let mut filled = Vec::with_capacity(uniques.len());
        for u in uniques {
            filled.push(self.fill_from_catalog(u)?);
        }
        let tx = self.conn.unchecked_transaction()?;
        // Keep the player's build-enabling marks when they re-paste an updated build.
        let kept_core: HashSet<String> = {
            let mut stmt = tx.prepare(
                "SELECT lower(w.name) FROM wanted w JOIN builds b ON b.id = w.build_id \
                 WHERE b.owner_id = ? AND lower(b.name) = lower(?) AND w.core = 1",
            )?;
            let rows = stmt.query_map(params![owner_id, name], |r| r.get::<_, String>(0))?;
            rows.collect::<Result<_>>()?
        };
        // Updating the build you're playing keeps it that way.
        let playing: bool = tx
            .query_row(
                "SELECT playing FROM builds WHERE owner_id = ? AND lower(name) = lower(?)",
                params![owner_id, name],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(false);
        tx.execute(
            "DELETE FROM builds WHERE owner_id = ? AND lower(name) = lower(?)",
            params![owner_id, name],
        )?;
        let ts = now();
        tx.execute(
            "INSERT INTO builds (owner_id, name, source, added_at, last_active, class_name, ascendancy, link, playing) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![owner_id, name, source, ts, ts, class_name, ascendancy, link, playing],
        )?;
        let build_id = tx.last_insert_rowid();
        {
            let mut stmt = tx.prepare(
                "INSERT INTO wanted (build_id, name, base, slot, count, core) VALUES (?, ?, ?, ?, ?, ?)",
            )?;
            for u in &filled {
                let core = kept_core.contains(&u.name.to_lowercase());
                stmt.execute(params![
                    build_id,
                    u.name,
                    u.base,
                    u.slot,
                    u.count,
                    core as i64
                ])?;
            }
        }
        tx.commit()?;
        Ok(build_id)
    }

    /// Mark exactly these uniques of a build as build-enabling (others become nice to have).
    /// With `offered`, only those uniques are changed (a dropdown can show at most 25).
    pub fn set_core(
        &self,
        build_id: i64,
        names: &[String],
        offered: Option<&[String]>,
    ) -> Result<()> {
        let keys: HashSet<String> = names.iter().map(|n| n.trim().to_lowercase()).collect();
        let scope: Option<HashSet<String>> =
            offered.map(|o| o.iter().map(|n| n.trim().to_lowercase()).collect());
        let tx = self.conn.unchecked_transaction()?;
        let rows: Vec<(i64, String)> = {
            let mut stmt = tx.prepare("SELECT rowid, name FROM wanted WHERE build_id = ?")?;
            let it = stmt.query_map([build_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            it.collect::<Result<_>>()?
        };
        for (rowid, name) in rows {
            let lname = name.to_lowercase();
            if let Some(s) = &scope
                && !s.contains(&lname)
            {
                continue;
            }
            tx.execute(
                "UPDATE wanted SET core = ? WHERE rowid = ?",
                params![keys.contains(&lname) as i64, rowid],
            )?;
        }
        tx.commit()
    }

    // --- stale builds -----------------------------------------------------
    /// Builds untouched for `days` that haven't been warned yet.
    pub fn stale_builds(&self, days: f64) -> Result<Vec<BuildRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, owner_id, name, source, added_at FROM builds \
             WHERE warned_at IS NULL AND COALESCE(last_active, added_at) < ? ORDER BY owner_id, id",
        )?;
        let rows = stmt.query_map([cutoff(days)], BuildRow::from_row)?;
        rows.collect()
    }

    /// Warned builds whose owner didn't respond within the grace period.
    pub fn expired_builds(&self, grace_days: f64) -> Result<Vec<BuildRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, owner_id, name, source, added_at FROM builds \
             WHERE warned_at IS NOT NULL AND warned_at <= ? ORDER BY owner_id, id",
        )?;
        let rows = stmt.query_map([cutoff(grace_days)], BuildRow::from_row)?;
        rows.collect()
    }

    pub fn mark_warned(&self, build_ids: &[i64]) -> Result<()> {
        let ts = now();
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare("UPDATE builds SET warned_at = ? WHERE id = ?")?;
            for id in build_ids {
                stmt.execute(params![ts, id])?;
            }
        }
        tx.commit()
    }

    /// Player did something: all their builds count as active again. Returns how many builds they have.
    pub fn touch_owner(&self, owner_id: i64) -> Result<usize> {
        self.conn.execute(
            "UPDATE builds SET last_active = ?, warned_at = NULL WHERE owner_id = ?",
            params![now(), owner_id],
        )
    }

    /// (owner_id, build name, class, ascendancy) for every real build (wishlists excluded).
    pub fn roster(&self) -> Result<Vec<(i64, String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT owner_id, name, class_name, ascendancy FROM builds WHERE source != ? ORDER BY lower(name)",
        )?;
        let rows = stmt.query_map([WISHLIST_SOURCE], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
        rows.collect()
    }

    /// `roster()` plus each build's link (None when it has none).
    pub fn roster_with_links(&self) -> Result<Vec<RosterRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT owner_id, name, class_name, ascendancy, link, added_at, playing, id FROM builds WHERE source != ? ORDER BY lower(name)",
        )?;
        let rows = stmt.query_map([WISHLIST_SOURCE], |r| {
            Ok(RosterRow {
                owner_id: r.get(0)?,
                name: r.get(1)?,
                class_name: r.get(2)?,
                ascendancy: r.get(3)?,
                link: r.get(4)?,
                added_at: r.get(5)?,
                playing: r.get(6)?,
                id: r.get(7)?,
            })
        })?;
        rows.collect()
    }

    /// Make this the one build `owner_id` is playing. False if it isn't a build of theirs.
    pub fn set_playing(&self, owner_id: i64, build_id: i64) -> Result<bool> {
        let tx = self.conn.unchecked_transaction()?;
        let theirs = tx.execute(
            "UPDATE builds SET playing = 1 WHERE id = ? AND owner_id = ? AND source != ?",
            params![build_id, owner_id, WISHLIST_SOURCE],
        )? > 0;
        if theirs {
            tx.execute(
                "UPDATE builds SET playing = 0 WHERE owner_id = ? AND id != ?",
                params![owner_id, build_id],
            )?;
        }
        tx.commit()?;
        Ok(theirs)
    }

    /// Everyone with builds or farms.
    pub fn owners(&self) -> Result<HashSet<i64>> {
        let mut stmt = self
            .conn
            .prepare("SELECT owner_id FROM builds UNION SELECT owner_id FROM farms")?;
        let rows = stmt.query_map([], |r| r.get::<_, i64>(0))?;
        rows.collect()
    }

    /// Remove everything a player registered (builds and farms).
    pub fn remove_owner_builds(&self, owner_id: i64) -> Result<usize> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM farms WHERE owner_id = ?", [owner_id])?;
        let n = tx.execute("DELETE FROM builds WHERE owner_id = ?", [owner_id])?;
        tx.commit()?;
        Ok(n)
    }

    /// Rows changed since the database was opened: when it moves, the website may need updating.
    pub fn change_count(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT total_changes()", [], |r| r.get(0))
    }

    // --- website sign-ins -------------------------------------------------
    /// Save a sign-in until `expires` (Unix seconds). Expired ones go, and so do this user's
    /// oldest, so they have at most `most`.
    pub fn add_session(
        &self,
        token_hash: &str,
        user_id: i64,
        expires: i64,
        most: usize,
    ) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM sessions WHERE expires <= ?", [Utc::now().timestamp()])?;
        tx.execute(
            "DELETE FROM sessions WHERE user_id = ?1 AND token_hash NOT IN \
             (SELECT token_hash FROM sessions WHERE user_id = ?1 \
              ORDER BY expires DESC, rowid DESC LIMIT ?2)",
            params![user_id, most.saturating_sub(1) as i64],
        )?;
        tx.execute(
            "INSERT INTO sessions (token_hash, user_id, expires) VALUES (?, ?, ?)",
            params![token_hash, user_id, expires],
        )?;
        tx.commit()
    }

    /// Who a sign-in belongs to, unless it has expired.
    pub fn session_user(&self, token_hash: &str) -> Result<Option<i64>> {
        self.conn
            .query_row(
                "SELECT user_id FROM sessions WHERE token_hash = ? AND expires > ?",
                params![token_hash, Utc::now().timestamp()],
                |r| r.get(0),
            )
            .optional()
    }

    pub fn remove_session(&self, token_hash: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM sessions WHERE token_hash = ?", [token_hash])?;
        Ok(())
    }

    pub fn remove_user_sessions(&self, user_id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM sessions WHERE user_id = ?", [user_id])?;
        Ok(())
    }

    // --- farms --------------------------------------------------------------
    pub fn set_farms(&self, owner_id: i64, mechanics: &[String]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM farms WHERE owner_id = ?", [owner_id])?;
        {
            let mut stmt =
                tx.prepare("INSERT OR IGNORE INTO farms (owner_id, mechanic) VALUES (?, ?)")?;
            for m in mechanics {
                stmt.execute(params![owner_id, m])?;
            }
        }
        tx.commit()
    }

    pub fn farms_of(&self, owner_id: i64) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT mechanic FROM farms WHERE owner_id = ?")?;
        let rows = stmt.query_map([owner_id], |r| r.get::<_, String>(0))?;
        let mut v: Vec<String> = rows.collect::<Result<_>>()?;
        v.sort_by_key(|m| mechanic_index(m));
        Ok(v)
    }

    pub fn all_farms(&self) -> Result<Vec<(i64, String)>> {
        let mut stmt = self.conn.prepare("SELECT owner_id, mechanic FROM farms")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    /// lower(name) of the build's uniques marked build-enabling.
    pub fn build_core(&self, build_id: i64) -> Result<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT lower(name) FROM wanted WHERE build_id = ? AND core = 1")?;
        let rows = stmt.query_map([build_id], |r| r.get::<_, String>(0))?;
        rows.collect()
    }

    /// Flip build-enabling for all of this player's wants of a unique. None if they don't want it.
    pub fn toggle_core(&self, owner_id: i64, name: &str) -> Result<Option<bool>> {
        let rows: Vec<(i64, bool)> = {
            let mut stmt = self.conn.prepare(
                "SELECT w.rowid, w.core FROM wanted w JOIN builds b ON b.id = w.build_id \
                 WHERE b.owner_id = ? AND lower(w.name) = lower(?)",
            )?;
            let cleaned = name.trim().replace(['\u{2019}', '\u{2018}'], "'");
            let it = stmt.query_map(params![owner_id, cleaned], |r| {
                Ok((r.get(0)?, r.get::<_, i64>(1)? != 0))
            })?;
            it.collect::<Result<_>>()?
        };
        if rows.is_empty() {
            return Ok(None);
        }
        let new = !rows.iter().any(|(_, c)| *c);
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare("UPDATE wanted SET core = ? WHERE rowid = ?")?;
            for (rowid, _) in &rows {
                stmt.execute(params![new as i64, rowid])?;
            }
        }
        tx.commit()?;
        Ok(Some(new))
    }

    pub fn build_exists(&self, owner_id: i64, name: &str) -> Result<bool> {
        let row: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM builds WHERE owner_id = ? AND lower(name) = lower(?)",
                params![owner_id, name],
                |r| r.get(0),
            )
            .optional()?;
        Ok(row.is_some())
    }

    pub fn remove_build(&self, build_id: i64) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM builds WHERE id = ?", [build_id])?;
        Ok(n > 0)
    }

    pub fn get_build(&self, build_id: i64) -> Result<Option<BuildRow>> {
        self.conn
            .query_row(
                "SELECT id, owner_id, name, source, added_at FROM builds WHERE id = ?",
                [build_id],
                BuildRow::from_row,
            )
            .optional()
    }

    pub fn list_builds(&self, owner_id: Option<i64>) -> Result<Vec<BuildRow>> {
        let mut sql = String::from("SELECT id, owner_id, name, source, added_at FROM builds");
        if owner_id.is_some() {
            sql.push_str(" WHERE owner_id = ?");
        }
        sql.push_str(" ORDER BY lower(name)");
        let mut stmt = self.conn.prepare(&sql)?;

        match owner_id {
            Some(o) => stmt.query_map([o], BuildRow::from_row)?.collect(),
            None => stmt.query_map([], BuildRow::from_row)?.collect(),
        }
    }

    pub fn build_uniques(&self, build_id: i64) -> Result<Vec<UniqueNeed>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name, base, slot, count FROM wanted WHERE build_id = ?")?;
        let rows = stmt.query_map([build_id], |r| {
            Ok(UniqueNeed {
                name: r.get(0)?,
                base: r.get(1)?,
                slot: r.get(2)?,
                count: r.get(3)?,
            })
        })?;
        let mut needs: Vec<UniqueNeed> = rows.collect::<Result<_>>()?;
        needs.sort_by_key(|u| (slot_index(&u.slot), u.name.to_lowercase()));
        Ok(needs)
    }

    // --- found ------------------------------------------------------------
    fn canonical_name(&self, owner_id: i64, unique_name: &str) -> Result<String> {
        let row: Option<String> = self
            .conn
            .query_row(
                "SELECT w.name FROM wanted w JOIN builds b ON b.id = w.build_id \
                 WHERE b.owner_id = ? AND lower(w.name) = lower(?) LIMIT 1",
                params![owner_id, unique_name],
                |r| r.get(0),
            )
            .optional()?;
        Ok(row.unwrap_or_else(|| unique_name.trim().to_string()))
    }

    /// The single entry point for "player has this unique" (manual command or phase-2 API sync).
    pub fn mark_found(
        &self,
        owner_id: i64,
        unique_name: &str,
        source: FoundSource,
        amount: u32,
    ) -> Result<u32> {
        let name = self.canonical_name(owner_id, unique_name)?;
        let k = name.to_lowercase();
        self.conn.execute(
            "INSERT INTO found (owner_id, key, name, count, source, updated_at) VALUES (?, ?, ?, ?, ?, ?) \
             ON CONFLICT(owner_id, key) DO UPDATE SET count = count + excluded.count, \
             source = excluded.source, updated_at = excluded.updated_at",
            params![owner_id, k, name, amount, source.as_str(), now()],
        )?;
        self.found_count(owner_id, &k)
    }

    pub fn unmark_found(&self, owner_id: i64, unique_name: &str) -> Result<u32> {
        let k = unique_name.trim().to_lowercase();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE found SET count = MAX(count - 1, 0), updated_at = ? WHERE owner_id = ? AND key = ?",
            params![now(), owner_id, k],
        )?;
        tx.execute(
            "DELETE FROM found WHERE owner_id = ? AND key = ? AND count = 0",
            params![owner_id, k],
        )?;
        tx.commit()?;
        self.found_count(owner_id, &k)
    }

    fn found_count(&self, owner_id: i64, k: &str) -> Result<u32> {
        let row: Option<u32> = self
            .conn
            .query_row(
                "SELECT count FROM found WHERE owner_id = ? AND key = ?",
                params![owner_id, k],
                |r| r.get(0),
            )
            .optional()?;
        Ok(row.unwrap_or(0))
    }

    pub fn found_counts(&self, owner_id: i64) -> Result<HashMap<String, u32>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name, count FROM found WHERE owner_id = ? AND count > 0")?;
        let rows = stmt.query_map([owner_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    /// The most recent finds, newest first: (owner, unique name, RFC3339 time). Wishlist finds
    /// (count > 0) plus uniques pasted in the found channel that nobody had wishlisted.
    pub fn recent_found(&self, limit: usize) -> Result<Vec<(i64, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT owner_id, name, updated_at FROM found WHERE count > 0 \
             UNION ALL SELECT owner_id, name, at FROM drops \
             ORDER BY 3 DESC, 2 LIMIT ?",
        )?;
        let rows = stmt.query_map([limit as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        rows.collect()
    }

    pub fn remaining_needs(&self) -> Result<Vec<Need>> {
        let mut stmt = self.conn.prepare(
            "
            SELECT n.owner_id, n.name, n.base, n.slot, n.need - COALESCE(f.count, 0) AS remaining, n.core
            FROM (
                SELECT b.owner_id, lower(w.name) AS key, MIN(w.name) AS name, MAX(w.base) AS base,
                       MIN(w.slot) AS slot, MAX(w.count) AS need, MAX(w.core) AS core
                FROM wanted w JOIN builds b ON b.id = w.build_id
                GROUP BY b.owner_id, lower(w.name)
            ) n
            LEFT JOIN found f ON f.owner_id = n.owner_id AND f.key = n.key
            WHERE n.need - COALESCE(f.count, 0) > 0
              AND NOT EXISTS (SELECT 1 FROM dismissed d WHERE d.owner_id = n.owner_id AND d.key = n.key)
            ORDER BY n.owner_id, n.key
            ",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Need {
                owner_id: r.get(0)?,
                name: r.get(1)?,
                base: r.get(2)?,
                slot: r.get(3)?,
                remaining: r.get(4)?,
                core: r.get::<_, i64>(5)? != 0,
            })
        })?;
        rows.collect()
    }

    pub fn wanters(&self, name: &str) -> Result<Vec<(i64, u32)>> {
        let k = name.trim().to_lowercase();
        Ok(self
            .remaining_needs()?
            .into_iter()
            .filter(|n| n.name.to_lowercase() == k)
            .map(|n| (n.owner_id, n.remaining))
            .collect())
    }

    // --- catalog ----------------------------------------------------------
    pub fn replace_catalog(&self, entries: &[CatalogEntry]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM uniques", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO uniques (key, name, base, item_class, slot, image_url, wiki_url) \
                 VALUES (?, ?, ?, ?, ?, ?, ?)",
            )?;
            for e in entries {
                stmt.execute(params![
                    key(&e.name),
                    e.name,
                    e.base,
                    e.item_class,
                    e.slot,
                    e.image_url,
                    e.wiki_url
                ])?;
            }
        }
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?, ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![CATALOG_KEY, now()],
        )?;
        // Backfill bases (and "Other" slots) for uniques saved without one.
        tx.execute(
            "UPDATE wanted SET base = (SELECT u.base FROM uniques u WHERE u.key = lower(wanted.name)), \
             slot = CASE WHEN slot = 'Other' THEN (SELECT u.slot FROM uniques u WHERE u.key = lower(wanted.name)) \
             ELSE slot END \
             WHERE base = '' AND EXISTS (SELECT 1 FROM uniques u WHERE u.key = lower(wanted.name))",
            [],
        )?;
        tx.commit()
    }

    /// Replace the whole name -> picture map (keys are `db::key` of the names).
    pub fn replace_art(&self, art: &[(String, String)]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM art", [])?;
        {
            let mut stmt = tx.prepare("INSERT OR IGNORE INTO art (key, url) VALUES (?, ?)")?;
            for (k, url) in art {
                stmt.execute(params![k, url])?;
            }
        }
        tx.commit()
    }

    pub fn art_count(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM art", [], |r| r.get(0))
    }

    /// The picture for an item or base name, if the last catalog refresh found one.
    pub fn art_get(&self, name: &str) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT url FROM art WHERE key = ?", [key(name)], |r| {
                r.get(0)
            })
            .optional()
    }

    /// Point one showcase at a different picture ("" for none).
    pub fn set_showcase_image(&self, id: i64, image_url: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE showcases SET image_url = ? WHERE id = ?",
            params![image_url, id],
        )?;
        Ok(())
    }

    pub fn catalog_age_days(&self) -> Result<Option<f64>> {
        let count = self.catalog_count()?;
        let stamp = self.get_setting(CATALOG_KEY)?;
        let stamp = match stamp {
            Some(s) if count > 0 && !s.is_empty() => s,
            _ => return Ok(None),
        };
        // An unparseable stamp is treated as "no catalog age" rather than an error.
        let Ok(then) = DateTime::parse_from_rfc3339(&stamp) else {
            return Ok(None);
        };
        let age = Utc::now().signed_duration_since(then);
        Ok(Some(age.num_milliseconds() as f64 / 1000.0 / 86400.0))
    }

    pub fn catalog_get(&self, name: &str) -> Result<Option<CatalogEntry>> {
        self.conn
            .query_row(
                "SELECT name, base, item_class, slot, image_url, wiki_url FROM uniques WHERE key = ?",
                [key(name)],
                |r| {
                    Ok(CatalogEntry {
                        name: r.get(0)?,
                        base: r.get(1)?,
                        item_class: r.get(2)?,
                        slot: r.get(3)?,
                        image_url: r.get(4)?,
                        wiki_url: r.get(5)?,
                    })
                },
            )
            .optional()
    }

    pub fn catalog_count(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM uniques", [], |r| r.get(0))
    }

    pub fn catalog_search(&self, text: &str, limit: usize) -> Result<Vec<String>> {
        let q = key(text);
        let mut stmt = self.conn.prepare("SELECT key, name FROM uniques")?;
        let rows: Vec<(String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_>>()?;
        let mut prefix: Vec<String> = rows
            .iter()
            .filter(|(k, _)| k.starts_with(&q))
            .map(|(_, n)| n.clone())
            .collect();
        let mut inner: Vec<String> = rows
            .iter()
            .filter(|(k, _)| k.contains(&q) && !k.starts_with(&q))
            .map(|(_, n)| n.clone())
            .collect();
        prefix.sort_by_key(|n| n.to_lowercase());
        inner.sort_by_key(|n| n.to_lowercase());
        prefix.extend(inner);
        prefix.truncate(limit);
        Ok(prefix)
    }

    fn fill_from_catalog(&self, u: &UniqueNeed) -> Result<UniqueNeed> {
        if !u.base.is_empty() {
            return Ok(u.clone());
        }
        match self.catalog_get(&u.name)? {
            None => Ok(u.clone()),
            Some(e) => Ok(UniqueNeed {
                name: u.name.clone(),
                base: e.base,
                slot: if u.slot == "Other" {
                    e.slot
                } else {
                    u.slot.clone()
                },
                count: u.count,
            }),
        }
    }

    // --- wishlist ---------------------------------------------------------
    fn wishlist_id(&self, owner_id: i64) -> Result<Option<i64>> {
        self.conn
            .query_row(
                "SELECT id FROM builds WHERE owner_id = ? AND source = ?",
                params![owner_id, WISHLIST_SOURCE],
                |r| r.get(0),
            )
            .optional()
    }

    pub fn wishlist_add(&self, owner_id: i64, entry: &CatalogEntry, core: bool) -> Result<u32> {
        let tx = self.conn.unchecked_transaction()?;
        // Wanting it again after removing it starts over at one.
        let key = entry.name.to_lowercase();
        let was_dismissed = tx.execute(
            "DELETE FROM dismissed WHERE owner_id = ? AND key = ?",
            params![owner_id, key],
        )? > 0;
        if was_dismissed {
            tx.execute(
                "DELETE FROM wanted WHERE lower(name) = lower(?) AND build_id IN \
                 (SELECT id FROM builds WHERE owner_id = ? AND source = ?)",
                params![entry.name, owner_id, WISHLIST_SOURCE],
            )?;
        }
        let bid = match self.wishlist_id(owner_id)? {
            Some(b) => b,
            None => {
                // An older build may already use the name "Wishlist"; don't take it over.
                let name = if !self.build_exists(owner_id, WISHLIST)? {
                    WISHLIST.to_string()
                } else {
                    format!("{WISHLIST} (by name)")
                };
                let ts = now();
                tx.execute(
                    "INSERT INTO builds (owner_id, name, source, added_at, last_active) VALUES (?, ?, ?, ?, ?)",
                    params![owner_id, name, WISHLIST_SOURCE, ts, ts],
                )?;
                tx.last_insert_rowid()
            }
        };
        let row: Option<(i64, u32)> = tx
            .query_row(
                "SELECT rowid, count FROM wanted WHERE build_id = ? AND lower(name) = lower(?)",
                params![bid, entry.name],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let result = if let Some((rowid, count)) = row {
            tx.execute(
                "UPDATE wanted SET count = count + 1, core = MAX(core, ?) WHERE rowid = ?",
                params![core as i64, rowid],
            )?;
            count + 1
        } else {
            tx.execute(
                "INSERT INTO wanted (build_id, name, base, slot, count, core) VALUES (?, ?, ?, ?, 1, ?)",
                params![bid, entry.name, entry.base, entry.slot, core as i64],
            )?;
            1
        };
        tx.commit()?;
        Ok(result)
    }

    pub fn wishlist_remove(&self, owner_id: i64, name: &str) -> Result<u32> {
        let Some(bid) = self.wishlist_id(owner_id)? else {
            return Ok(0);
        };
        let tx = self.conn.unchecked_transaction()?;
        let row: Option<(i64, i64)> = tx
            .query_row(
                "SELECT rowid, count FROM wanted WHERE build_id = ? AND lower(name) = lower(?)",
                params![bid, name.trim()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((rowid, count)) = row else {
            return Ok(0);
        };
        let new = count - 1;
        if new > 0 {
            tx.execute(
                "UPDATE wanted SET count = ? WHERE rowid = ?",
                params![new, rowid],
            )?;
        } else {
            tx.execute("DELETE FROM wanted WHERE rowid = ?", [rowid])?;
            let left: i64 = tx.query_row(
                "SELECT COUNT(*) FROM wanted WHERE build_id = ?",
                [bid],
                |r| r.get(0),
            )?;
            if left == 0 {
                tx.execute("DELETE FROM builds WHERE id = ?", [bid])?;
            }
        }
        tx.commit()?;
        Ok(new.max(0) as u32)
    }

    /// Highest count of this unique across the player's builds, excluding the Wishlist.
    pub fn other_builds_want(&self, owner_id: i64, name: &str) -> Result<u32> {
        let v: Option<u32> = self.conn.query_row(
            "SELECT MAX(w.count) FROM wanted w JOIN builds b ON b.id = w.build_id \
             WHERE b.owner_id = ? AND b.source != ? AND lower(w.name) = lower(?)",
            params![owner_id, WISHLIST_SOURCE, name],
            |r| r.get(0),
        )?;
        Ok(v.unwrap_or(0))
    }

    /// Take a unique off a player's wishlist, whichever builds want it. Nothing is deleted, so
    /// `restore_dismissed` undoes it.
    pub fn dismiss(&self, owner_id: i64, name: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO dismissed (owner_id, key) VALUES (?, ?)",
            params![owner_id, name.trim().to_lowercase()],
        )?;
        Ok(())
    }

    /// Whether there was a removal to undo.
    pub fn restore_dismissed(&self, owner_id: i64, name: &str) -> Result<bool> {
        let n = self.conn.execute(
            "DELETE FROM dismissed WHERE owner_id = ? AND key = ?",
            params![owner_id, name.trim().to_lowercase()],
        )?;
        Ok(n > 0)
    }

    fn is_dismissed(&self, owner_id: i64, name: &str) -> Result<bool> {
        self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM dismissed WHERE owner_id = ? AND key = ?)",
            params![owner_id, name.to_lowercase()],
            |r| r.get(0),
        )
    }

    /// How many of a unique the player has added by name.
    pub fn added_count(&self, owner_id: i64, name: &str) -> Result<u32> {
        if self.is_dismissed(owner_id, name)? {
            return Ok(0);
        }
        let v: Option<u32> = self.conn.query_row(
            "SELECT MAX(w.count) FROM wanted w JOIN builds b ON b.id = w.build_id \
             WHERE b.owner_id = ? AND b.source = ? AND lower(w.name) = lower(?)",
            params![owner_id, WISHLIST_SOURCE, name.trim()],
            |r| r.get(0),
        )?;
        Ok(v.unwrap_or(0))
    }

    /// Which of the player's builds want each unique.
    pub fn wanted_sources(&self, owner_id: i64) -> Result<Vec<WantedSource>> {
        let mut stmt = self.conn.prepare(
            "SELECT w.name, b.name, b.source = ? FROM wanted w JOIN builds b ON b.id = w.build_id \
             WHERE b.owner_id = ? ORDER BY lower(b.name)",
        )?;
        let rows = stmt.query_map(params![WISHLIST_SOURCE, owner_id], |r| {
            Ok(WantedSource {
                unique: r.get(0)?,
                build: r.get(1)?,
                added_by_name: r.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn wishlist_items(&self, owner_id: i64) -> Result<Vec<String>> {
        let names = match self.wishlist_id(owner_id)? {
            None => Vec::new(),
            Some(bid) => self
                .build_uniques(bid)?
                .into_iter()
                .map(|u| u.name)
                .collect(),
        };
        let mut shown = Vec::new();
        for name in names {
            if !self.is_dismissed(owner_id, &name)? {
                shown.push(name);
            }
        }
        Ok(shown)
    }

    // --- settings ---------------------------------------------------------
    // --- found uniques that weren't on the finder's wishlist ---------------------

    /// Copy the whole database to `<name>-backup-YYYYMMDD-HHMMSS.db` next to it and return
    /// that path. Errors for an in-memory database.
    pub fn backup_dated(&self) -> std::result::Result<String, String> {
        let main: String = self
            .conn
            .query_row(
                "SELECT file FROM pragma_database_list WHERE name = 'main'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if main.is_empty() {
            return Err("the database has no file to back up".into());
        }
        let path = std::path::Path::new(&main);
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("poe2bot");
        let stamp = Utc::now().format("%Y%m%d-%H%M%S");
        let target = path.with_file_name(format!("{stem}-backup-{stamp}.db"));
        let target = target.to_string_lossy().into_owned();
        self.conn
            .execute("VACUUM INTO ?", [&target])
            .map_err(|e| e.to_string())?;
        Ok(target)
    }

    /// League start (`poe2bot --wipe-player-data`): delete every build (and so every wishlist
    /// item), all found marks, the Recently found history, every showcase and every farm pick,
    /// as if nobody had used the bot. PoE account links, settings (channels, the player-key
    /// salt) and the uniques catalog stay.
    pub fn wipe_player_data(&self) -> Result<Wiped> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM wanted", [])?;
        tx.execute("DELETE FROM dismissed", [])?;
        let builds = tx.execute("DELETE FROM builds", [])?;
        let finds = tx.execute("DELETE FROM found", [])? + tx.execute("DELETE FROM drops", [])?;
        let showcases = tx.execute("DELETE FROM showcases", [])?;
        let farms = tx.execute("DELETE FROM farms", [])?;
        // The stored ladder; account links and the league's address (a setting) stay.
        tx.execute("DELETE FROM ladder", [])?;
        tx.commit()?;
        Ok(Wiped {
            builds,
            finds,
            showcases,
            farms,
        })
    }

    /// Log a unique someone found that wasn't on their own wishlist (shown in Recently found).
    pub fn add_drop(&self, owner_id: i64, name: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO drops (owner_id, name, at) VALUES (?, ?, ?)",
            params![owner_id, name.trim(), now()],
        )?;
        Ok(())
    }

    /// True when this player logged this unique as found in the last `minutes` (from their
    /// wishlist or as a drop), so one item pasted in two channels counts once.
    pub fn found_recently(&self, owner_id: i64, name: &str, minutes: i64) -> Result<bool> {
        let since =
            (Utc::now() - Duration::minutes(minutes)).to_rfc3339_opts(SecondsFormat::Secs, false);
        let k = name.trim().to_lowercase();
        let n: i64 = self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM found WHERE owner_id = ?1 AND key = ?2 AND count > 0 AND updated_at >= ?3) \
                  + (SELECT COUNT(*) FROM drops WHERE owner_id = ?1 AND lower(name) = ?2 AND at >= ?3)",
            params![owner_id, k, since],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// Tests: make every logged find look old.
    #[cfg(test)]
    pub fn backdate_found_for_tests(&self) {
        self.conn
            .execute_batch(
                "UPDATE found SET updated_at = '2026-01-01T00:00:00+00:00'; \
                 UPDATE drops SET at = '2026-01-01T00:00:00+00:00';",
            )
            .unwrap();
    }

    // --- item showcase -------------------------------------------------------

    /// Store a showcase; returns its id.
    pub fn add_showcase(
        &self,
        owner_id: i64,
        item_text: &str,
        source: &str,
        note: &str,
        image_url: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO showcases (owner_id, item_text, source, note, image_url, posted_at)              VALUES (?, ?, ?, ?, ?, ?)",
            params![owner_id, item_text, source, note, image_url, now()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Remember the Discord message that shows a showcase, so removing it can delete it too.
    pub fn set_showcase_message(&self, id: i64, channel_id: u64, message_id: u64) -> Result<()> {
        self.conn.execute(
            "UPDATE showcases SET channel_id = ?, message_id = ? WHERE id = ?",
            params![channel_id as i64, message_id as i64, id],
        )?;
        Ok(())
    }

    /// Newest first, at most `limit`.
    pub fn showcases(&self, limit: usize) -> Result<Vec<Showcase>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, owner_id, item_text, source, note, image_url, channel_id, message_id, posted_at              FROM showcases ORDER BY posted_at DESC, id DESC LIMIT ?",
        )?;
        let rows = stmt.query_map([limit as i64], |r| {
            Ok(Showcase {
                id: r.get(0)?,
                owner_id: r.get(1)?,
                item_text: r.get(2)?,
                source: r.get(3)?,
                note: r.get(4)?,
                image_url: r.get(5)?,
                channel_id: r.get::<_, i64>(6)? as u64,
                message_id: r.get::<_, i64>(7)? as u64,
                posted_at: r.get(8)?,
            })
        })?;
        rows.collect()
    }

    /// Change the note on one of `owner_id`'s showcases. False if it isn't theirs.
    pub fn set_showcase_note(&self, id: i64, owner_id: i64, note: &str) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE showcases SET note = ? WHERE id = ? AND owner_id = ?",
            params![note, id, owner_id],
        )?;
        Ok(n > 0)
    }

    /// Delete a showcase; returns it if it existed.
    pub fn remove_showcase(&self, id: i64) -> Result<Option<Showcase>> {
        let found = self
            .showcases(usize::MAX >> 1)?
            .into_iter()
            .find(|s| s.id == id);
        if found.is_some() {
            self.conn
                .execute("DELETE FROM showcases WHERE id = ?", [id])?;
        }
        Ok(found)
    }

    // --- PoE accounts and the ladder ------------------------------------------

    /// Who a PoE account is linked to (capitals don't matter).
    pub fn account_owner(&self, account: &str) -> Result<Option<i64>> {
        self.conn
            .query_row(
                "SELECT owner_id FROM accounts WHERE key = ?",
                [account.to_lowercase()],
                |r| r.get(0),
            )
            .optional()
    }

    /// Link an account to a player, taking it from anyone else. Returns the name as stored:
    /// spelt as on the ladder when it is there.
    pub fn link_account(&self, owner_id: i64, account: &str) -> Result<String> {
        let name = self
            .ladder()?
            .into_iter()
            .map(|e| e.account)
            .find(|a| a.to_lowercase() == account.to_lowercase())
            .unwrap_or_else(|| account.to_string());
        self.conn.execute(
            "INSERT INTO accounts (key, account, owner_id) VALUES (?, ?, ?) \
             ON CONFLICT(key) DO UPDATE SET account = excluded.account, owner_id = excluded.owner_id",
            params![name.to_lowercase(), name, owner_id],
        )?;
        Ok(name)
    }

    /// Lowercased account name -> the Discord id it is linked to.
    pub fn accounts(&self) -> Result<HashMap<String, i64>> {
        let mut stmt = self.conn.prepare("SELECT key, owner_id FROM accounts")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    /// The stored ladder, in the page's order.
    pub fn ladder(&self) -> Result<Vec<ladder::Entry>> {
        let mut stmt = self.conn.prepare(
            "SELECT rank, account, character, class_id, level FROM ladder ORDER BY rank, rowid",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ladder::Entry {
                rank: r.get(0)?,
                account: r.get(1)?,
                character: r.get(2)?,
                class_id: r.get(3)?,
                level: r.get(4)?,
            })
        })?;
        rows.collect()
    }

    /// Replace the stored ladder, noting the time only when it differs.
    pub fn save_ladder(&self, entries: &[ladder::Entry]) -> Result<()> {
        let seen = self
            .get_setting(ladder::CHANGED_KEY)?
            .is_some_and(|v| !v.is_empty());
        if seen && self.ladder()? == entries {
            return Ok(());
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM ladder", [])?;
        for e in entries {
            tx.execute(
                "INSERT INTO ladder (rank, account, character, class_id, level) VALUES (?, ?, ?, ?, ?)",
                params![e.rank, e.account, e.character, e.class_id, e.level],
            )?;
        }
        self.set_setting(ladder::CHANGED_KEY, &now())?;
        tx.commit()
    }

    /// Switch leagues: a different address drops the old league's table.
    pub fn set_ladder_url(&self, url: &str) -> Result<()> {
        if self.get_setting(ladder::URL_KEY)?.as_deref() != Some(url) {
            self.conn.execute("DELETE FROM ladder", [])?;
            self.set_setting(ladder::CHANGED_KEY, "")?;
            self.set_setting(ladder::URL_KEY, url)?;
        }
        Ok(())
    }

    pub fn get_setting(&self, k: &str) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key = ?", [k], |r| {
                r.get(0)
            })
            .optional()
    }

    /// The setting's value; if it has none yet, `make()` is stored first (once: a value that
    /// is already there is never replaced).
    pub fn setting_or_init<E>(
        &self,
        k: &str,
        make: impl FnOnce() -> std::result::Result<String, E>,
    ) -> std::result::Result<String, E>
    where
        E: From<rusqlite::Error>,
    {
        if let Some(v) = self.get_setting(k)?.filter(|v| !v.is_empty()) {
            return Ok(v);
        }
        let v = make()?;
        self.set_setting(k, &v)?;
        Ok(v)
    }

    pub fn set_setting(&self, k: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?, ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![k, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const A: i64 = 111;
    const B: i64 = 222;

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new() -> Self {
            static N: AtomicUsize = AtomicUsize::new(0);
            let p = std::env::temp_dir().join(format!(
                "poe2bot-dbtest-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            std::fs::create_dir_all(&p).unwrap();
            TmpDir(p)
        }
        fn file(&self, name: &str) -> String {
            self.0.join(name).to_string_lossy().into_owned()
        }
    }
    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn un(name: &str, base: &str, slot: &str, count: u32) -> UniqueNeed {
        UniqueNeed {
            name: name.into(),
            base: base.into(),
            slot: slot.into(),
            count,
        }
    }
    fn hh() -> UniqueNeed {
        un("Headhunter", "Heavy Belt", "Belt", 1)
    }
    fn ring2() -> UniqueNeed {
        un("Ventor's Gamble", "Gold Ring", "Ring", 2)
    }
    fn ring1() -> UniqueNeed {
        un("Ventor's Gamble", "Gold Ring", "Ring", 1)
    }
    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }
    fn setup() -> (TmpDir, Database) {
        let d = TmpDir::new();
        let db = Database::open(&d.file("t.db")).unwrap();
        (d, db)
    }
    fn ub(db: &Database, o: i64, name: &str, src: &str, u: &[UniqueNeed]) -> i64 {
        db.upsert_build(o, name, src, u, "", "").unwrap()
    }
    fn needs_of(db: &Database, owner: i64) -> HashMap<String, u32> {
        db.remaining_needs()
            .unwrap()
            .into_iter()
            .filter(|n| n.owner_id == owner)
            .map(|n| (n.name, n.remaining))
            .collect()
    }
    fn core_of(db: &Database, owner: i64) -> HashMap<String, bool> {
        db.remaining_needs()
            .unwrap()
            .into_iter()
            .filter(|n| n.owner_id == owner)
            .map(|n| (n.name, n.core))
            .collect()
    }
    fn map<V: Clone>(v: &[(&str, V)]) -> HashMap<String, V> {
        v.iter().map(|(k, x)| (k.to_string(), x.clone())).collect()
    }
    fn mark(db: &Database, o: i64, name: &str) -> u32 {
        db.mark_found(o, name, FoundSource::Manual, 1).unwrap()
    }
    fn need(o: i64, name: &str, base: &str, slot: &str, rem: u32, core: bool) -> Need {
        Need {
            owner_id: o,
            name: name.into(),
            base: base.into(),
            slot: slot.into(),
            remaining: rem,
            core,
        }
    }
    fn age(db: &Database, build_id: i64, days: i64, column: &str) {
        let t = (Utc::now() - Duration::days(days)).to_rfc3339_opts(SecondsFormat::Secs, false);
        db.conn
            .execute(
                &format!("UPDATE builds SET {column} = ? WHERE id = ?"),
                params![t, build_id],
            )
            .unwrap();
    }
    fn entry(name: &str, base: &str, cls: &str, slot: &str) -> CatalogEntry {
        CatalogEntry {
            name: name.into(),
            base: base.into(),
            item_class: cls.into(),
            slot: slot.into(),
            image_url: format!("https://img/{name}.png"),
            wiki_url: format!("https://wiki/{name}"),
        }
    }
    fn catalog() -> Vec<CatalogEntry> {
        vec![
            entry("Headhunter", "Heavy Belt", "Belt", "Belt"),
            entry("Ventor's Gamble", "Gold Ring", "Ring", "Ring"),
            entry("Trenchtimbre", "Spiked Club", "One Hand Mace", "Weapon"),
            entry("Mjölner", "Hammer", "One Hand Mace", "Weapon"),
            entry("The Taming", "Prismatic Ring", "Ring", "Ring"),
        ]
    }

    #[test]
    fn timestamp_format() {
        let s = now();
        assert!(s.ends_with("+00:00"), "{s}");
        assert_eq!(s.len(), "2026-11-21T22:03:30+00:00".len());
    }

    #[test]
    fn upsert_replaces_same_name() {
        let (_d, db) = setup();
        let first = ub(&db, A, "Ice Monk", "code1", &[hh()]);
        let second = ub(&db, A, "ice monk", "code2", &[ring1()]);
        assert_eq!(db.list_builds(Some(A)).unwrap().len(), 1);
        assert_eq!(db.build_uniques(second).unwrap(), vec![ring1()]);
        assert!(db.get_build(first).unwrap().is_none() || first == second);
    }

    #[test]
    fn remove_cascades() {
        let (_d, db) = setup();
        let bid = ub(&db, A, "x", "s", &[hh()]);
        assert!(db.remove_build(bid).unwrap());
        assert!(db.remaining_needs().unwrap().is_empty());
        assert!(db.build_uniques(bid).unwrap().is_empty());
        assert!(!db.remove_build(bid).unwrap());
    }

    #[test]
    fn need_is_max_across_builds() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[ring2()]);
        ub(&db, A, "b", "s", &[ring1()]);
        assert_eq!(needs_of(&db, A), map(&[("Ventor's Gamble", 2)]));
    }

    #[test]
    fn found_reduces_and_hides() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[ring2()]);
        assert_eq!(mark(&db, A, "Ventor's Gamble"), 1);
        assert_eq!(needs_of(&db, A), map(&[("Ventor's Gamble", 1)]));
        mark(&db, A, "Ventor's Gamble");
        assert!(needs_of(&db, A).is_empty());
    }

    #[test]
    fn found_is_permanent_for_new_builds() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        mark(&db, A, "Headhunter");
        ub(&db, A, "b", "s", &[hh()]);
        assert!(needs_of(&db, A).is_empty());
    }

    #[test]
    fn found_partial_for_bigger_need() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[ring1()]);
        mark(&db, A, "Ventor's Gamble");
        ub(&db, A, "b", "s", &[ring2()]);
        assert_eq!(needs_of(&db, A), map(&[("Ventor's Gamble", 1)]));
    }

    #[test]
    fn wipe_clears_player_data_but_keeps_settings() {
        let (d, db) = setup();
        ub(&db, A, "a", "s", &[ring1()]);
        mark(&db, A, "Ventor's Gamble");
        db.add_drop(B, "Astramentis").unwrap();
        db.set_setting("list_channel_id", "42").unwrap();
        db.link_account(A, "miu#7776").unwrap();
        db.add_showcase(A, "Item Class: Belts", "dropped", "", "")
            .unwrap();
        db.conn
            .execute(
                "INSERT INTO farms (owner_id, mechanic) VALUES (?, ?)",
                params![A, MECHANICS[0]],
            )
            .unwrap();

        let backup = db.backup_dated().unwrap();
        assert!(backup.contains("t-backup-") && backup.ends_with(".db"));
        assert!(std::path::Path::new(&backup).is_file());

        assert_eq!(
            db.wipe_player_data().unwrap(),
            Wiped {
                builds: 1,
                finds: 2,
                showcases: 1,
                farms: 1
            }
        );
        assert!(db.remaining_needs().unwrap().is_empty());
        assert!(db.recent_found(10).unwrap().is_empty());
        assert!(db.showcases(10).unwrap().is_empty());
        assert!(db.all_farms().unwrap().is_empty());
        assert_eq!(
            db.get_setting("list_channel_id").unwrap().as_deref(),
            Some("42")
        );
        assert_eq!(db.account_owner("miu#7776").unwrap(), Some(A));

        // The backup still has everything.
        let old = Database::open(&backup).unwrap();
        assert_eq!(old.recent_found(10).unwrap().len(), 2);
        assert_eq!(old.showcases(10).unwrap().len(), 1);
        assert_eq!(old.found_counts(A).unwrap().len(), 1);
        drop(d);
    }

    #[test]
    fn recent_found_newest_first() {
        let (_d, db) = setup();
        db.mark_found(A, "Headhunter", FoundSource::Manual, 1)
            .unwrap();
        db.conn
            .execute(
                "UPDATE found SET updated_at = '2026-01-01T00:00:00+00:00'",
                [],
            )
            .unwrap();
        db.mark_found(A, "Mageblood", FoundSource::Manual, 1)
            .unwrap();
        db.mark_found(A, "Voices", FoundSource::Manual, 1).unwrap();
        db.unmark_found(A, "Voices").unwrap();
        let got: Vec<String> = db
            .recent_found(10)
            .unwrap()
            .into_iter()
            .map(|r| r.1)
            .collect();
        assert_eq!(got, vec!["Mageblood".to_string(), "Headhunter".to_string()]);
        assert_eq!(db.recent_found(1).unwrap().len(), 1);
        // Drops nobody wishlisted show up too, without touching anyone's list.
        db.conn
            .execute(
                "UPDATE found SET updated_at = '2026-01-02T00:00:00+00:00'",
                [],
            )
            .unwrap();
        db.add_drop(B, "Astramentis").unwrap();
        let got = db.recent_found(10).unwrap();
        assert_eq!(got[0].0, B);
        assert_eq!(got[0].1, "Astramentis");
        assert_eq!(got.len(), 3);
        assert!(db.found_counts(B).unwrap().is_empty());
    }

    #[test]
    fn unfound_floors_at_zero() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        assert_eq!(db.unmark_found(A, "Headhunter").unwrap(), 0);
        mark(&db, A, "Headhunter");
        assert_eq!(db.unmark_found(A, "Headhunter").unwrap(), 0);
        assert_eq!(needs_of(&db, A), map(&[("Headhunter", 1)]));
    }

    #[test]
    fn found_is_per_player() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        ub(&db, B, "a", "s", &[hh()]);
        mark(&db, A, "Headhunter");
        assert!(needs_of(&db, A).is_empty());
        assert_eq!(needs_of(&db, B), map(&[("Headhunter", 1)]));
    }

    #[test]
    fn unique_name_match_is_case_insensitive() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        mark(&db, A, "headhunter");
        assert!(needs_of(&db, A).is_empty());
        assert_eq!(db.found_counts(A).unwrap(), map(&[("Headhunter", 1)]));
    }

    #[test]
    fn need_row_fields() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        assert_eq!(
            db.remaining_needs().unwrap(),
            vec![need(A, "Headhunter", "Heavy Belt", "Belt", 1, false)]
        );
    }

    #[test]
    fn api_source_hook() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        assert_eq!(
            db.mark_found(A, "Headhunter", FoundSource::Api, 1).unwrap(),
            1
        );
    }

    #[test]
    fn settings_roundtrip() {
        let (_d, db) = setup();
        assert_eq!(db.get_setting("k").unwrap(), None);
        db.set_setting("k", "v1").unwrap();
        db.set_setting("k", "v2").unwrap();
        assert_eq!(db.get_setting("k").unwrap(), Some("v2".into()));
    }

    #[test]
    fn catalog_roundtrip_and_search_order() {
        let (_d, db) = setup();
        let c = catalog();
        db.replace_catalog(&c).unwrap();
        assert_eq!(db.catalog_get("headhunter").unwrap(), Some(c[0].clone()));
        assert_eq!(db.catalog_get("nope").unwrap(), None);
        // prefix matches first, then substring matches, each alphabetical
        assert_eq!(
            db.catalog_search("t", 25).unwrap(),
            strs(&[
                "The Taming",
                "Trenchtimbre",
                "Headhunter",
                "Ventor's Gamble"
            ])
        );
        assert_eq!(
            db.catalog_search("", 25).unwrap()[..2],
            strs(&["Headhunter", "Mjölner"])[..]
        );
        db.replace_catalog(&c[..1]).unwrap();
        assert_eq!(db.catalog_get("Trenchtimbre").unwrap(), None);
    }

    #[test]
    fn curly_apostrophes_match() {
        let (_d, db) = setup();
        let c = catalog();
        db.replace_catalog(&c).unwrap();
        assert_eq!(
            db.catalog_get("Ventor\u{2019}s Gamble").unwrap(),
            Some(c[1].clone())
        );
        assert_eq!(
            db.catalog_search("ventor\u{2019}s", 25).unwrap(),
            strs(&["Ventor's Gamble"])
        );
    }

    #[test]
    fn old_build_named_wishlist_is_not_taken_over() {
        let (_d, db) = setup();
        ub(&db, A, "Wishlist", "https://pobb.in/x", &[hh()]);
        db.wishlist_add(A, &catalog()[1], false).unwrap();
        assert_eq!(db.list_builds(Some(A)).unwrap().len(), 2);
        db.wishlist_remove(A, "Ventor's Gamble").unwrap();
        assert_eq!(needs_of(&db, A), map(&[("Headhunter", 1)]));
    }

    #[test]
    fn catalog_age() {
        let (_d, db) = setup();
        assert_eq!(db.catalog_age_days().unwrap(), None);
        db.replace_catalog(&catalog()).unwrap();
        let a = db.catalog_age_days().unwrap().unwrap();
        assert!((0.0..0.01).contains(&a), "{a}");
    }

    #[test]
    fn wishlist_add_increments_and_shows_in_needs() {
        let (_d, db) = setup();
        let c = catalog();
        assert_eq!(db.wishlist_add(A, &c[1], false).unwrap(), 1);
        assert_eq!(db.wishlist_add(A, &c[1], false).unwrap(), 2);
        assert_eq!(
            db.remaining_needs().unwrap(),
            vec![need(A, "Ventor's Gamble", "Gold Ring", "Ring", 2, false)]
        );
        let names: Vec<String> = db
            .list_builds(Some(A))
            .unwrap()
            .into_iter()
            .map(|b| b.name)
            .collect();
        assert_eq!(names, strs(&["Wishlist"]));
    }

    #[test]
    fn wishlist_remove_to_zero_cleans_up() {
        let (_d, db) = setup();
        db.wishlist_add(A, &catalog()[0], false).unwrap();
        assert_eq!(db.wishlist_remove(A, "headhunter").unwrap(), 0);
        assert!(db.remaining_needs().unwrap().is_empty());
        assert!(db.list_builds(Some(A)).unwrap().is_empty());
        assert_eq!(db.wishlist_remove(A, "Headhunter").unwrap(), 0);
    }

    #[test]
    fn wishlist_survives_upsert_of_other_builds() {
        let (_d, db) = setup();
        db.wishlist_add(A, &catalog()[0], false).unwrap();
        ub(&db, A, "Main", "s", &[ring1()]);
        assert_eq!(
            needs_of(&db, A),
            map(&[("Headhunter", 1), ("Ventor's Gamble", 1)])
        );
    }

    #[test]
    fn upsert_fills_missing_base_from_catalog() {
        let (_d, db) = setup();
        db.replace_catalog(&catalog()).unwrap();
        let bid = ub(&db, A, "a", "s", &[un("Trenchtimbre", "", "Other", 1)]);
        assert_eq!(
            db.build_uniques(bid).unwrap(),
            vec![un("Trenchtimbre", "Spiked Club", "Weapon", 1)]
        );
    }

    #[test]
    fn catalog_load_backfills_existing_builds() {
        let (_d, db) = setup();
        let bid = ub(
            &db,
            A,
            "a",
            "s",
            &[
                un("Trenchtimbre", "", "Weapon", 1),
                un("Headhunter", "Custom Belt", "Belt", 1),
            ],
        );
        db.replace_catalog(&catalog()).unwrap();
        let got: HashMap<String, String> = db
            .build_uniques(bid)
            .unwrap()
            .into_iter()
            .map(|u| (u.name, u.base))
            .collect();
        assert_eq!(
            got,
            map(&[
                ("Trenchtimbre", "Spiked Club".to_string()),
                ("Headhunter", "Custom Belt".to_string())
            ])
        );
    }

    #[test]
    fn upsert_keeps_given_base() {
        let (_d, db) = setup();
        db.replace_catalog(&catalog()).unwrap();
        let bid = ub(
            &db,
            A,
            "a",
            "s",
            &[un("Headhunter", "Custom Belt", "Belt", 1)],
        );
        assert_eq!(db.build_uniques(bid).unwrap()[0].base, "Custom Belt");
    }

    #[test]
    fn wanters() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[ring2()]);
        ub(&db, B, "a", "s", &[ring1()]);
        assert_eq!(db.wanters("ventor's gamble").unwrap(), vec![(A, 2), (B, 1)]);
        assert!(db.wanters("Headhunter").unwrap().is_empty());
    }

    #[test]
    fn core_defaults_off_and_set_core() {
        let (_d, db) = setup();
        let bid = ub(&db, A, "a", "s", &[hh(), ring1()]);
        assert_eq!(
            core_of(&db, A),
            map(&[("Headhunter", false), ("Ventor's Gamble", false)])
        );
        db.set_core(bid, &strs(&["headhunter"]), None).unwrap();
        assert_eq!(
            core_of(&db, A),
            map(&[("Headhunter", true), ("Ventor's Gamble", false)])
        );
        db.set_core(bid, &[], None).unwrap();
        assert!(!core_of(&db, A)["Headhunter"]);
    }

    #[test]
    fn core_if_any_build_marks_it() {
        let (_d, db) = setup();
        let b1 = ub(&db, A, "a", "s", &[hh()]);
        ub(&db, A, "b", "s", &[hh()]);
        db.set_core(b1, &strs(&["Headhunter"]), None).unwrap();
        assert_eq!(core_of(&db, A), map(&[("Headhunter", true)]));
    }

    #[test]
    fn toggle_core() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        ub(&db, A, "b", "s", &[hh()]);
        assert_eq!(db.toggle_core(A, "headhunter").unwrap(), Some(true));
        assert_eq!(core_of(&db, A), map(&[("Headhunter", true)]));
        assert_eq!(db.toggle_core(A, "Headhunter").unwrap(), Some(false));
        assert_eq!(core_of(&db, A), map(&[("Headhunter", false)]));
        assert_eq!(db.toggle_core(A, "Nope").unwrap(), None);
    }

    #[test]
    fn wishlist_core_flag() {
        let (_d, db) = setup();
        let c = catalog();
        db.wishlist_add(A, &c[0], true).unwrap();
        assert_eq!(core_of(&db, A), map(&[("Headhunter", true)]));
        db.wishlist_add(A, &c[0], false).unwrap(); // adding again without core doesn't clear it
        assert_eq!(core_of(&db, A), map(&[("Headhunter", true)]));
    }

    #[test]
    fn migrates_old_database() {
        let d = TmpDir::new();
        let p = d.file("old.db");
        {
            let c = Connection::open(&p).unwrap();
            c.execute_batch(
                "CREATE TABLE builds (id INTEGER PRIMARY KEY AUTOINCREMENT, owner_id INTEGER NOT NULL, name TEXT NOT NULL,\
                 source TEXT NOT NULL, added_at TEXT NOT NULL);\
                 CREATE TABLE wanted (build_id INTEGER NOT NULL, name TEXT NOT NULL, base TEXT NOT NULL,\
                 slot TEXT NOT NULL, count INTEGER NOT NULL);\
                 INSERT INTO builds VALUES (1, 111, 'old', 's', '2026-01-01T00:00:00+00:00');\
                 INSERT INTO wanted VALUES (1, 'Headhunter', 'Heavy Belt', 'Belt', 1);",
            )
            .unwrap();
        }
        let db = Database::open(&p).unwrap();
        assert_eq!(
            db.remaining_needs().unwrap(),
            vec![need(A, "Headhunter", "Heavy Belt", "Belt", 1, false)]
        );
    }

    #[test]
    fn sessions_expire_and_only_the_newest_are_kept() {
        let db = Database::open(":memory:").unwrap();
        let later = Utc::now().timestamp() + 1000;
        db.add_session("old", A, 1, 2).unwrap();
        assert_eq!(db.session_user("old").unwrap(), None);
        for (i, hash) in ["a", "b", "c"].into_iter().enumerate() {
            db.add_session(hash, A, later + i as i64, 2).unwrap();
        }
        db.add_session("other", A + 1, later, 2).unwrap();
        assert_eq!(db.session_user("a").unwrap(), None);
        assert_eq!(db.session_user("b").unwrap(), Some(A));
        db.remove_session("b").unwrap();
        assert_eq!(db.session_user("b").unwrap(), None);
        db.remove_user_sessions(A).unwrap();
        assert_eq!(db.session_user("c").unwrap(), None);
        assert_eq!(db.session_user("other").unwrap(), Some(A + 1));
    }

    #[test]
    fn stale_and_expired_builds() {
        let (_d, db) = setup();
        let fresh = ub(&db, A, "fresh", "s", &[hh()]);
        let old = ub(&db, A, "old", "s", &[hh()]);
        age(&db, old, 22, "last_active");
        let ids = |v: Vec<BuildRow>| v.into_iter().map(|b| b.id).collect::<Vec<_>>();
        assert_eq!(ids(db.stale_builds(21.0).unwrap()), vec![old]);
        db.mark_warned(&[old]).unwrap();
        assert!(db.stale_builds(21.0).unwrap().is_empty()); // not warned twice
        assert!(db.expired_builds(3.0).unwrap().is_empty());
        age(&db, old, 4, "warned_at");
        assert_eq!(ids(db.expired_builds(3.0).unwrap()), vec![old]);
        assert!(!ids(db.expired_builds(3.0).unwrap()).contains(&fresh));
    }

    #[test]
    fn touch_owner_resets_clock_and_warning() {
        let (_d, db) = setup();
        let old = ub(&db, A, "old", "s", &[hh()]);
        age(&db, old, 30, "last_active");
        db.mark_warned(&[old]).unwrap();
        db.touch_owner(A).unwrap();
        assert!(
            db.stale_builds(21.0).unwrap().is_empty() && db.expired_builds(0.0).unwrap().is_empty()
        );
    }

    #[test]
    fn set_core_only_touches_offered_names() {
        let (_d, db) = setup();
        let bid = ub(&db, A, "a", "s", &[hh(), ring1()]);
        db.set_core(bid, &strs(&["Ventor's Gamble"]), None).unwrap();
        db.set_core(bid, &[], Some(&strs(&["Headhunter"]))).unwrap(); // picker that only showed Headhunter
        assert_eq!(
            core_of(&db, A),
            map(&[("Headhunter", false), ("Ventor's Gamble", true)])
        );
    }

    #[test]
    fn toggle_core_accepts_curly_apostrophe() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[ring1()]);
        assert_eq!(
            db.toggle_core(A, "Ventor\u{2019}s Gamble").unwrap(),
            Some(true)
        );
    }

    #[test]
    fn migration_starts_old_builds_fresh() {
        let d = TmpDir::new();
        let p = d.file("old2.db");
        {
            let c = Connection::open(&p).unwrap();
            c.execute_batch(
                "CREATE TABLE builds (id INTEGER PRIMARY KEY AUTOINCREMENT, owner_id INTEGER NOT NULL, name TEXT NOT NULL,\
                 source TEXT NOT NULL, added_at TEXT NOT NULL);\
                 INSERT INTO builds VALUES (1, 111, 'old', 's', '2026-01-01T00:00:00+00:00');",
            )
            .unwrap();
        }
        assert!(
            Database::open(&p)
                .unwrap()
                .stale_builds(21.0)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn roster_has_class_and_skips_wishlist() {
        let (_d, db) = setup();
        db.upsert_build(A, "Ice Strike", "s", &[hh()], "Monk", "Invoker")
            .unwrap();
        ub(&db, B, "Old", "s", &[hh()]);
        db.wishlist_add(A, &catalog()[0], false).unwrap();
        let mut r = db.roster().unwrap();
        r.sort();
        let t =
            |o: i64, n: &str, c: &str, a: &str| (o, n.to_string(), c.to_string(), a.to_string());
        assert_eq!(
            r,
            vec![t(A, "Ice Strike", "Monk", "Invoker"), t(B, "Old", "", "")]
        );
    }

    #[test]
    fn farms_set_and_list() {
        let (_d, db) = setup();
        assert!(db.farms_of(A).unwrap().is_empty());
        db.set_farms(A, &strs(&["Breach", "Ritual"])).unwrap();
        db.set_farms(B, &strs(&["Breach"])).unwrap();
        assert_eq!(db.farms_of(A).unwrap(), strs(&["Breach", "Ritual"]));
        db.set_farms(A, &strs(&["Delirium"])).unwrap(); // replaces, doesn't add
        let mut f = db.all_farms().unwrap();
        f.sort();
        assert_eq!(
            f,
            vec![(A, "Delirium".to_string()), (B, "Breach".to_string())]
        );
        db.set_farms(A, &[]).unwrap();
        assert!(db.farms_of(A).unwrap().is_empty());
    }

    #[test]
    fn retired_mechanics_dropped_on_open() {
        let d = TmpDir::new();
        let p = d.file("r.db");
        let db = Database::open(&p).unwrap();
        db.set_farms(A, &strs(&["Breach", "Pinnacle bosses"]))
            .unwrap();
        drop(db);
        assert_eq!(
            Database::open(&p).unwrap().farms_of(A).unwrap(),
            strs(&["Breach"])
        );
    }

    #[test]
    fn renamed_mechanics_keep_their_farmers() {
        let d = TmpDir::new();
        let p = d.file("v.db");
        let db = Database::open(&p).unwrap();
        db.set_farms(A, &strs(&["Breach", "Vaal temple / Incursion"]))
            .unwrap();
        // B somehow has both names: ends up with one row, not an error.
        db.set_farms(B, &strs(&["Vaal temple / Incursion", "Vaal temple"]))
            .unwrap();
        drop(db);
        let db = Database::open(&p).unwrap();
        assert_eq!(db.farms_of(A).unwrap(), strs(&["Breach", "Vaal temple"]));
        assert_eq!(db.farms_of(B).unwrap(), strs(&["Vaal temple"]));
    }

    #[test]
    fn owners_include_farmers_and_removal_clears_farms() {
        let (_d, db) = setup();
        db.set_farms(A, &strs(&["Breach"])).unwrap();
        assert!(db.owners().unwrap().contains(&A));
        db.remove_owner_builds(A).unwrap();
        assert!(db.farms_of(A).unwrap().is_empty());
    }

    #[test]
    fn owners() {
        let (_d, db) = setup();
        ub(&db, A, "a", "s", &[hh()]);
        ub(&db, B, "b", "s", &[hh()]);
        assert_eq!(db.owners().unwrap(), HashSet::from([A, B]));
    }

    #[test]
    fn persists_across_reopen() {
        let d = TmpDir::new();
        let p = d.file("t.db");
        ub(&Database::open(&p).unwrap(), A, "a", "s", &[hh()]);
        assert_eq!(
            Database::open(&p)
                .unwrap()
                .list_builds(Some(A))
                .unwrap()
                .len(),
            1
        );
    }

    fn links(db: &Database) -> Vec<(String, Option<String>)> {
        db.roster_with_links()
            .unwrap()
            .into_iter()
            .map(|r| (r.name, r.link))
            .collect()
    }

    #[test]
    fn upsert_stores_and_replaces_the_link() {
        let (_d, db) = setup();
        db.upsert_build_linked(
            A,
            "Main",
            "s",
            &[hh()],
            "Monk",
            "Invoker",
            Some("https://pobb.in/x"),
        )
        .unwrap();
        assert_eq!(
            links(&db),
            vec![("Main".to_string(), Some("https://pobb.in/x".to_string()))]
        );
        // re-adding from a code drops the old link
        ub(&db, A, "main", "eNrtcode", &[hh()]);
        assert_eq!(links(&db), vec![("main".to_string(), None)]);
        let r = &db.roster_with_links().unwrap()[0];
        assert_eq!((r.owner_id, r.class_name.as_str()), (A, ""));
    }

    #[test]
    fn links_are_backfilled_from_sources_on_open() {
        let d = TmpDir::new();
        let p = d.file("links.db");
        {
            // a database from before the link column
            let c = Connection::open(&p).unwrap();
            c.execute_batch(
                "CREATE TABLE builds (id INTEGER PRIMARY KEY AUTOINCREMENT, owner_id INTEGER NOT NULL, name TEXT NOT NULL,\
                 source TEXT NOT NULL, added_at TEXT NOT NULL);\
                 INSERT INTO builds VALUES (1, 111, 'a pobb', '<https://pobb.in/AbC/raw?x=1>', '2026-01-01T00:00:00+00:00');\
                 INSERT INTO builds VALUES (2, 111, 'b ninja', 'poe.ninja/poe2/pob/q1', '2026-01-01T00:00:00+00:00');\
                 INSERT INTO builds VALUES (3, 111, 'c paste', 'https://pastebin.com/raw/Zz9', '2026-01-01T00:00:00+00:00');\
                 INSERT INTO builds VALUES (4, 111, 'd code', 'eNrtfQlz2zq', '2026-01-01T00:00:00+00:00');\
                 INSERT INTO builds VALUES (5, 111, 'e file', '(file: x.build)', '2026-01-01T00:00:00+00:00');\
                 INSERT INTO builds VALUES (6, 111, 'f other', 'https://example.com/b/1', '2026-01-01T00:00:00+00:00');",
            )
            .unwrap();
        }
        let db = Database::open(&p).unwrap();
        let some = |s: &str| Some(s.to_string());
        assert_eq!(
            links(&db),
            vec![
                ("a pobb".to_string(), some("https://pobb.in/AbC")),
                ("b ninja".to_string(), some("https://poe.ninja/poe2/pob/q1")),
                ("c paste".to_string(), some("https://pastebin.com/Zz9")),
                ("d code".to_string(), None),
                ("e file".to_string(), None),
                ("f other".to_string(), None),
            ]
        );
        // an existing link is never overwritten by the backfill
        db.conn
            .execute(
                "UPDATE builds SET link = 'https://maxroll.gg/x' WHERE id = 1",
                [],
            )
            .unwrap();
        drop(db);
        let db = Database::open(&p).unwrap();
        assert_eq!(links(&db)[0].1, some("https://maxroll.gg/x"));
    }

    #[test]
    fn setting_or_init_creates_once() {
        let d = TmpDir::new();
        let p = d.file("salt.db");
        let db = Database::open(&p).unwrap();
        let first: Result<String> = db.setting_or_init("salt", || Ok("abc".to_string()));
        assert_eq!(first.unwrap(), "abc");
        drop(db);
        let db = Database::open(&p).unwrap();
        let again: Result<String> =
            db.setting_or_init("salt", || panic!("must not be generated again"));
        assert_eq!(again.unwrap(), "abc");
    }

    #[test]
    fn opens_python_database() {
        let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../poe2bot.db");
        if !src.exists() {
            return;
        }
        let d = TmpDir::new();
        let copy = d.file("copy.db");
        std::fs::copy(&src, &copy).unwrap();
        let db = Database::open(&copy).unwrap();
        let needs = db.remaining_needs().unwrap();
        let roster = db.roster().unwrap();
        let builds = db.list_builds(None).unwrap();
        db.all_farms().unwrap();
        assert!(builds.len() >= roster.len());
        assert!(needs.iter().all(|n| n.remaining > 0));
    }
}
