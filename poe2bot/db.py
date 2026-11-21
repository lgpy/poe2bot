"""SQLite storage: builds, the uniques each build wants, and what players have found."""
from __future__ import annotations

import sqlite3
from dataclasses import dataclass
from datetime import datetime, timedelta, timezone
from typing import Literal

from poe2bot.catalog import CatalogEntry
from poe2bot.mechanics import MECHANICS
from poe2bot.pob import SLOT_ORDER, UniqueNeed

_SCHEMA = """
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
"""

WISHLIST = "Wishlist"
WISHLIST_SOURCE = "(wishlist)"
_CATALOG_KEY = "catalog_updated_at"


def _key(name: str) -> str:
    """Catalog lookup key: case-insensitive, and phone keyboards' curly apostrophes count as straight."""
    return name.strip().lower().replace("’", "'").replace("‘", "'")


@dataclass(frozen=True)
class BuildRow:
    id: int
    owner_id: int
    name: str
    source: str
    added_at: str


@dataclass(frozen=True)
class Need:
    owner_id: int
    name: str
    base: str
    slot: str
    remaining: int
    core: bool = False  # build-enabling (vs nice to have)


def _now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


# Columns added after the first release; added to older databases on startup.
_MIGRATIONS = [
    ("wanted", "core", "INTEGER NOT NULL DEFAULT 0"),
    ("builds", "last_active", "TEXT"),
    ("builds", "warned_at", "TEXT"),
    ("builds", "class_name", "TEXT NOT NULL DEFAULT ''"),
    ("builds", "ascendancy", "TEXT NOT NULL DEFAULT ''"),
]


class Database:
    def __init__(self, path: str) -> None:
        self._conn = sqlite3.connect(path)
        self._conn.execute("PRAGMA foreign_keys = ON")
        self._conn.executescript(_SCHEMA)
        for table, column, decl in _MIGRATIONS:
            cols = {r[1] for r in self._conn.execute(f"PRAGMA table_info({table})")}
            if column not in cols:
                self._conn.execute(f"ALTER TABLE {table} ADD COLUMN {column} {decl}")
                if column == "last_active":
                    # Existing builds start their 21-day clock now, not from when they were added.
                    self._conn.execute("UPDATE builds SET last_active = ?", (_now(),))
        # Mechanics removed from mechanics.py stop showing up in /farms.
        self._conn.execute(
            f"DELETE FROM farms WHERE mechanic NOT IN ({','.join('?' * len(MECHANICS))})", MECHANICS
        )
        self._conn.commit()

    # --- builds -----------------------------------------------------------
    def upsert_build(self, owner_id: int, name: str, source: str, uniques: list[UniqueNeed],
                     class_name: str = "", ascendancy: str = "") -> int:
        uniques = [self._fill_from_catalog(u) for u in uniques]
        with self._conn:
            # Keep the player's build-enabling marks when they re-paste an updated build.
            kept_core = {
                r[0] for r in self._conn.execute(
                    "SELECT lower(w.name) FROM wanted w JOIN builds b ON b.id = w.build_id "
                    "WHERE b.owner_id = ? AND lower(b.name) = lower(?) AND w.core = 1",
                    (owner_id, name),
                )
            }
            self._conn.execute(
                "DELETE FROM builds WHERE owner_id = ? AND lower(name) = lower(?)", (owner_id, name)
            )
            now = _now()
            cur = self._conn.execute(
                "INSERT INTO builds (owner_id, name, source, added_at, last_active, class_name, ascendancy) "
                "VALUES (?, ?, ?, ?, ?, ?, ?)",
                (owner_id, name, source, now, now, class_name, ascendancy),
            )
            build_id = cur.lastrowid
            self._conn.executemany(
                "INSERT INTO wanted (build_id, name, base, slot, count, core) VALUES (?, ?, ?, ?, ?, ?)",
                [(build_id, u.name, u.base, u.slot, u.count, int(u.name.lower() in kept_core)) for u in uniques],
            )
        return build_id

    def set_core(self, build_id: int, names: list[str], offered: list[str] | None = None) -> None:
        """Mark exactly these uniques of a build as build-enabling (others become nice to have).
        With `offered`, only those uniques are changed (a dropdown can show at most 25)."""
        keys = {n.strip().lower() for n in names}
        scope = None if offered is None else {n.strip().lower() for n in offered}
        with self._conn:
            for rowid, name in self._conn.execute(
                "SELECT rowid, name FROM wanted WHERE build_id = ?", (build_id,)
            ).fetchall():
                if scope is not None and name.lower() not in scope:
                    continue
                self._conn.execute("UPDATE wanted SET core = ? WHERE rowid = ?", (int(name.lower() in keys), rowid))

    # --- stale builds -----------------------------------------------------
    def _cutoff(self, days: float) -> str:
        return (datetime.now(timezone.utc) - timedelta(days=days)).isoformat(timespec="seconds")

    def stale_builds(self, days: float) -> list[BuildRow]:
        """Builds untouched for `days` that haven't been warned yet."""
        rows = self._conn.execute(
            "SELECT id, owner_id, name, source, added_at FROM builds "
            "WHERE warned_at IS NULL AND COALESCE(last_active, added_at) < ? ORDER BY owner_id, id",
            (self._cutoff(days),),
        ).fetchall()
        return [BuildRow(*r) for r in rows]

    def expired_builds(self, grace_days: float) -> list[BuildRow]:
        """Warned builds whose owner didn't respond within the grace period."""
        rows = self._conn.execute(
            "SELECT id, owner_id, name, source, added_at FROM builds "
            "WHERE warned_at IS NOT NULL AND warned_at <= ? ORDER BY owner_id, id",
            (self._cutoff(grace_days),),
        ).fetchall()
        return [BuildRow(*r) for r in rows]

    def mark_warned(self, build_ids: list[int]) -> None:
        now = _now()
        with self._conn:
            self._conn.executemany("UPDATE builds SET warned_at = ? WHERE id = ?", [(now, i) for i in build_ids])

    def touch_owner(self, owner_id: int) -> int:
        """Player did something: all their builds count as active again. Returns how many builds they have."""
        with self._conn:
            return self._conn.execute(
                "UPDATE builds SET last_active = ?, warned_at = NULL WHERE owner_id = ?", (_now(), owner_id)
            ).rowcount

    def roster(self) -> list[tuple[int, str, str, str]]:
        """(owner_id, build name, class, ascendancy) for every real build (wishlists excluded)."""
        return [tuple(r) for r in self._conn.execute(
            "SELECT owner_id, name, class_name, ascendancy FROM builds WHERE source != ? ORDER BY lower(name)",
            (WISHLIST_SOURCE,),
        )]

    def owners(self) -> set[int]:
        """Everyone with builds or farms."""
        return {r[0] for r in self._conn.execute(
            "SELECT owner_id FROM builds UNION SELECT owner_id FROM farms"
        )}

    def remove_owner_builds(self, owner_id: int) -> int:
        """Remove everything a player registered (builds and farms)."""
        with self._conn:
            self._conn.execute("DELETE FROM farms WHERE owner_id = ?", (owner_id,))
            return self._conn.execute("DELETE FROM builds WHERE owner_id = ?", (owner_id,)).rowcount

    # --- farms --------------------------------------------------------------
    def set_farms(self, owner_id: int, mechanics: list[str]) -> None:
        with self._conn:
            self._conn.execute("DELETE FROM farms WHERE owner_id = ?", (owner_id,))
            self._conn.executemany(
                "INSERT OR IGNORE INTO farms (owner_id, mechanic) VALUES (?, ?)",
                [(owner_id, m) for m in mechanics],
            )

    def farms_of(self, owner_id: int) -> list[str]:
        rows = [r[0] for r in self._conn.execute("SELECT mechanic FROM farms WHERE owner_id = ?", (owner_id,))]
        return sorted(rows, key=_mechanic_index)

    def all_farms(self) -> list[tuple[int, str]]:
        return [tuple(r) for r in self._conn.execute("SELECT owner_id, mechanic FROM farms")]

    def build_core(self, build_id: int) -> set[str]:
        """lower(name) of the build's uniques marked build-enabling."""
        return {r[0] for r in self._conn.execute(
            "SELECT lower(name) FROM wanted WHERE build_id = ? AND core = 1", (build_id,)
        )}

    def toggle_core(self, owner_id: int, name: str) -> bool | None:
        """Flip build-enabling for all of this player's wants of a unique. None if they don't want it."""
        rows = self._conn.execute(
            "SELECT w.rowid, w.core FROM wanted w JOIN builds b ON b.id = w.build_id "
            "WHERE b.owner_id = ? AND lower(w.name) = lower(?)",
            (owner_id, name.strip().replace("’", "'").replace("‘", "'")),
        ).fetchall()
        if not rows:
            return None
        new = not any(core for _, core in rows)
        with self._conn:
            self._conn.executemany("UPDATE wanted SET core = ? WHERE rowid = ?", [(int(new), r) for r, _ in rows])
        return new

    def build_exists(self, owner_id: int, name: str) -> bool:
        row = self._conn.execute(
            "SELECT 1 FROM builds WHERE owner_id = ? AND lower(name) = lower(?)", (owner_id, name)
        ).fetchone()
        return row is not None

    def remove_build(self, build_id: int) -> bool:
        with self._conn:
            cur = self._conn.execute("DELETE FROM builds WHERE id = ?", (build_id,))
        return cur.rowcount > 0

    def get_build(self, build_id: int) -> BuildRow | None:
        row = self._conn.execute(
            "SELECT id, owner_id, name, source, added_at FROM builds WHERE id = ?", (build_id,)
        ).fetchone()
        return BuildRow(*row) if row else None

    def list_builds(self, owner_id: int | None = None) -> list[BuildRow]:
        sql = "SELECT id, owner_id, name, source, added_at FROM builds"
        args: tuple = ()
        if owner_id is not None:
            sql += " WHERE owner_id = ?"
            args = (owner_id,)
        sql += " ORDER BY lower(name)"
        return [BuildRow(*r) for r in self._conn.execute(sql, args)]

    def build_uniques(self, build_id: int) -> list[UniqueNeed]:
        rows = self._conn.execute(
            "SELECT name, base, slot, count FROM wanted WHERE build_id = ?", (build_id,)
        ).fetchall()
        needs = [UniqueNeed(*r) for r in rows]
        needs.sort(key=lambda u: (_slot_index(u.slot), u.name.lower()))
        return needs

    # --- found ------------------------------------------------------------
    def _canonical_name(self, owner_id: int, unique_name: str) -> str:
        row = self._conn.execute(
            "SELECT w.name FROM wanted w JOIN builds b ON b.id = w.build_id "
            "WHERE b.owner_id = ? AND lower(w.name) = lower(?) LIMIT 1",
            (owner_id, unique_name),
        ).fetchone()
        return row[0] if row else unique_name.strip()

    def mark_found(
        self,
        owner_id: int,
        unique_name: str,
        source: Literal["manual", "api"] = "manual",
        amount: int = 1,
    ) -> int:
        """The single entry point for "player has this unique" (manual command or phase-2 API sync)."""
        name = self._canonical_name(owner_id, unique_name)
        key = name.lower()
        with self._conn:
            self._conn.execute(
                "INSERT INTO found (owner_id, key, name, count, source, updated_at) VALUES (?, ?, ?, ?, ?, ?) "
                "ON CONFLICT(owner_id, key) DO UPDATE SET count = count + excluded.count, "
                "source = excluded.source, updated_at = excluded.updated_at",
                (owner_id, key, name, amount, source, _now()),
            )
        return self._found_count(owner_id, key)

    def unmark_found(self, owner_id: int, unique_name: str) -> int:
        key = unique_name.strip().lower()
        with self._conn:
            self._conn.execute(
                "UPDATE found SET count = MAX(count - 1, 0), updated_at = ? WHERE owner_id = ? AND key = ?",
                (_now(), owner_id, key),
            )
            self._conn.execute("DELETE FROM found WHERE owner_id = ? AND key = ? AND count = 0", (owner_id, key))
        return self._found_count(owner_id, key)

    def _found_count(self, owner_id: int, key: str) -> int:
        row = self._conn.execute(
            "SELECT count FROM found WHERE owner_id = ? AND key = ?", (owner_id, key)
        ).fetchone()
        return row[0] if row else 0

    def found_counts(self, owner_id: int) -> dict[str, int]:
        rows = self._conn.execute(
            "SELECT name, count FROM found WHERE owner_id = ? AND count > 0", (owner_id,)
        ).fetchall()
        return {name: count for name, count in rows}

    def remaining_needs(self) -> list[Need]:
        rows = self._conn.execute(
            """
            SELECT n.owner_id, n.name, n.base, n.slot, n.need - COALESCE(f.count, 0) AS remaining, n.core
            FROM (
                SELECT b.owner_id, lower(w.name) AS key, MIN(w.name) AS name, MAX(w.base) AS base,
                       MIN(w.slot) AS slot, MAX(w.count) AS need, MAX(w.core) AS core
                FROM wanted w JOIN builds b ON b.id = w.build_id
                GROUP BY b.owner_id, lower(w.name)
            ) n
            LEFT JOIN found f ON f.owner_id = n.owner_id AND f.key = n.key
            WHERE n.need - COALESCE(f.count, 0) > 0
            ORDER BY n.owner_id, n.key
            """
        ).fetchall()
        return [Need(o, n, b, s, r, bool(c)) for o, n, b, s, r, c in rows]

    def wanters(self, name: str) -> list[tuple[int, int]]:
        key = name.strip().lower()
        return [(n.owner_id, n.remaining) for n in self.remaining_needs() if n.name.lower() == key]

    # --- catalog ----------------------------------------------------------
    def replace_catalog(self, entries: list[CatalogEntry]) -> None:
        with self._conn:
            self._conn.execute("DELETE FROM uniques")
            self._conn.executemany(
                "INSERT OR REPLACE INTO uniques (key, name, base, item_class, slot, image_url, wiki_url) "
                "VALUES (?, ?, ?, ?, ?, ?, ?)",
                [(_key(e.name), e.name, e.base, e.item_class, e.slot, e.image_url, e.wiki_url) for e in entries],
            )
            self._conn.execute(
                "INSERT INTO settings (key, value) VALUES (?, ?) "
                "ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                (_CATALOG_KEY, _now()),
            )
            # Backfill bases (and "Other" slots) for uniques saved without one.
            self._conn.execute(
                "UPDATE wanted SET base = (SELECT u.base FROM uniques u WHERE u.key = lower(wanted.name)), "
                "slot = CASE WHEN slot = 'Other' THEN (SELECT u.slot FROM uniques u WHERE u.key = lower(wanted.name)) "
                "ELSE slot END "
                "WHERE base = '' AND EXISTS (SELECT 1 FROM uniques u WHERE u.key = lower(wanted.name))"
            )

    def catalog_age_days(self) -> float | None:
        count = self._conn.execute("SELECT COUNT(*) FROM uniques").fetchone()[0]
        stamp = self.get_setting(_CATALOG_KEY)
        if not count or not stamp:
            return None
        age = datetime.now(timezone.utc) - datetime.fromisoformat(stamp)
        return age.total_seconds() / 86400

    def catalog_get(self, name: str) -> CatalogEntry | None:
        row = self._conn.execute(
            "SELECT name, base, item_class, slot, image_url, wiki_url FROM uniques WHERE key = ?",
            (_key(name),),
        ).fetchone()
        return CatalogEntry(*row) if row else None

    def catalog_count(self) -> int:
        return self._conn.execute("SELECT COUNT(*) FROM uniques").fetchone()[0]

    def catalog_search(self, text: str, limit: int = 25) -> list[str]:
        q = _key(text)
        rows = list(self._conn.execute("SELECT key, name FROM uniques"))
        prefix = sorted((n for k, n in rows if k.startswith(q)), key=str.lower)
        inner = sorted((n for k, n in rows if q in k and not k.startswith(q)), key=str.lower)
        return (prefix + inner)[:limit]

    def _fill_from_catalog(self, u: UniqueNeed) -> UniqueNeed:
        if u.base:
            return u
        e = self.catalog_get(u.name)
        if e is None:
            return u
        return UniqueNeed(u.name, e.base, e.slot if u.slot == "Other" else u.slot, u.count)

    # --- wishlist ---------------------------------------------------------
    def _wishlist_id(self, owner_id: int) -> int | None:
        row = self._conn.execute(
            "SELECT id FROM builds WHERE owner_id = ? AND source = ?", (owner_id, WISHLIST_SOURCE)
        ).fetchone()
        return row[0] if row else None

    def wishlist_add(self, owner_id: int, entry: CatalogEntry, core: bool = False) -> int:
        with self._conn:
            bid = self._wishlist_id(owner_id)
            if bid is None:
                # An older build may already use the name "Wishlist"; don't take it over.
                name = WISHLIST if not self.build_exists(owner_id, WISHLIST) else f"{WISHLIST} (by name)"
                now = _now()
                bid = self._conn.execute(
                    "INSERT INTO builds (owner_id, name, source, added_at, last_active) VALUES (?, ?, ?, ?, ?)",
                    (owner_id, name, WISHLIST_SOURCE, now, now),
                ).lastrowid
            row = self._conn.execute(
                "SELECT rowid, count FROM wanted WHERE build_id = ? AND lower(name) = lower(?)", (bid, entry.name)
            ).fetchone()
            if row:
                self._conn.execute(
                    "UPDATE wanted SET count = count + 1, core = MAX(core, ?) WHERE rowid = ?", (int(core), row[0])
                )
                return row[1] + 1
            self._conn.execute(
                "INSERT INTO wanted (build_id, name, base, slot, count, core) VALUES (?, ?, ?, ?, 1, ?)",
                (bid, entry.name, entry.base, entry.slot, int(core)),
            )
            return 1

    def wishlist_remove(self, owner_id: int, name: str) -> int:
        bid = self._wishlist_id(owner_id)
        if bid is None:
            return 0
        with self._conn:
            row = self._conn.execute(
                "SELECT rowid, count FROM wanted WHERE build_id = ? AND lower(name) = lower(?)", (bid, name.strip())
            ).fetchone()
            if not row:
                return 0
            new = row[1] - 1
            if new > 0:
                self._conn.execute("UPDATE wanted SET count = ? WHERE rowid = ?", (new, row[0]))
            else:
                self._conn.execute("DELETE FROM wanted WHERE rowid = ?", (row[0],))
                left = self._conn.execute("SELECT COUNT(*) FROM wanted WHERE build_id = ?", (bid,)).fetchone()[0]
                if not left:
                    self._conn.execute("DELETE FROM builds WHERE id = ?", (bid,))
            return max(new, 0)

    def other_builds_want(self, owner_id: int, name: str) -> int:
        """Highest count of this unique across the player's builds, excluding the Wishlist."""
        row = self._conn.execute(
            "SELECT MAX(w.count) FROM wanted w JOIN builds b ON b.id = w.build_id "
            "WHERE b.owner_id = ? AND b.source != ? AND lower(w.name) = lower(?)",
            (owner_id, WISHLIST_SOURCE, name),
        ).fetchone()
        return row[0] or 0

    def wishlist_items(self, owner_id: int) -> list[str]:
        bid = self._wishlist_id(owner_id)
        if bid is None:
            return []
        return [u.name for u in self.build_uniques(bid)]

    # --- settings ---------------------------------------------------------
    def get_setting(self, key: str) -> str | None:
        row = self._conn.execute("SELECT value FROM settings WHERE key = ?", (key,)).fetchone()
        return row[0] if row else None

    def set_setting(self, key: str, value: str) -> None:
        with self._conn:
            self._conn.execute(
                "INSERT INTO settings (key, value) VALUES (?, ?) "
                "ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                (key, value),
            )


def _mechanic_index(m: str) -> int:
    return MECHANICS.index(m) if m in MECHANICS else len(MECHANICS)


def _slot_index(slot: str) -> int:
    return SLOT_ORDER.index(slot) if slot in SLOT_ORDER else len(SLOT_ORDER)
