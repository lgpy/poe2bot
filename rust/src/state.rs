//! Shared bot state (`Data`) and the catalog refresh that goes with it.

use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, MutexGuard};

use serenity::all::{GuildId, Http};

use crate::catalog::{Catalog, CatalogError, fetch_catalog};
use crate::db::Database;
use crate::icons::{SerenityEmojis, class_assets_dir, remove_server_icons, sync_icons};
use crate::list_service::{ListService, SerenityList};
use crate::publish::Publisher;
use crate::site::SiteState;
use crate::sources::ReqwestHttp;

/// Error type for commands and event handlers.
pub type Error = Box<dyn std::error::Error + Send + Sync>;
/// What poise stores as user data. `Arc` so background loops can hold it.
pub type BotData = std::sync::Arc<Data>;
/// Poise context for commands.
pub type Context<'a> = poise::Context<'a, BotData, Error>;
/// A poise command over our data.
pub type Command = poise::Command<BotData, Error>;

pub const CATALOG_MAX_AGE_DAYS: f64 = 7.0;
/// PoE2 has ~460 uniques; far fewer means the sources answered with partial data.
pub const MIN_CATALOG_SIZE: usize = 200;

/// Lock the database, recovering from a poisoned lock. Never hold the guard across `.await`.
pub fn lock_db(db: &Mutex<Database>) -> MutexGuard<'_, Database> {
    db.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Data {
    pub db: Mutex<Database>,
    pub http: ReqwestHttp,
    pub list: ListService,
    pub guild_id: u64,
    /// Set once the background loops have been started.
    pub(crate) loops_started: AtomicBool,
    /// True while an icon sync is running, so overlapping `on_ready` runs don't double-upload.
    pub(crate) icon_sync_running: AtomicBool,
    /// Folder the static website is exported to; None when export is disabled (unsafe SITE_DIR).
    pub site_dir: Option<PathBuf>,
    /// What the last website export wrote (and which pictures failed to download).
    pub(crate) site: Mutex<SiteState>,
    /// Publishes the site to Cloudflare Pages after updates, when configured.
    pub publisher: Option<std::sync::Arc<Publisher>>,
    /// The web server with Discord sign-in, when configured.
    pub web: Option<crate::web::WebConfig>,
}

impl Data {
    pub fn new(db: Database, http: ReqwestHttp, guild_id: u64, site_dir: Option<PathBuf>) -> Self {
        Self {
            db: Mutex::new(db),
            http,
            list: ListService::new(),
            guild_id,
            loops_started: AtomicBool::new(false),
            icon_sync_running: AtomicBool::new(false),
            site_dir,
            site: Mutex::new(SiteState::default()),
            publisher: None,
            web: None,
        }
    }

    /// Publish the site with this publisher after each update.
    pub fn with_publisher(mut self, publisher: Publisher) -> Self {
        self.publisher = Some(std::sync::Arc::new(publisher));
        self
    }

    /// Short-lived database access. Drop the guard before any `.await`.
    pub fn db(&self) -> MutexGuard<'_, Database> {
        lock_db(&self.db)
    }

    /// The real Discord side of the list for this server.
    pub fn list_channel(&self, ctx: &serenity::all::Context) -> SerenityList {
        SerenityList::new(ctx, self.guild_id)
    }

    /// Redraw the shared wanted list.
    pub async fn refresh_list(&self, ctx: &serenity::all::Context) {
        self.list.refresh(&self.db, &self.list_channel(ctx)).await;
    }

    /// Move the list to a new channel (/setup channel): clear the old messages, save the
    /// channel and post the list there, atomically with respect to other refreshes.
    pub async fn move_list(&self, ctx: &serenity::all::Context, new_channel_id: u64) {
        self.list
            .move_to(&self.db, &self.list_channel(ctx), new_channel_id)
            .await;
    }

    /// A player's display name on the server, or "(left server)".
    pub fn name_of(&self, ctx: &serenity::all::Context, user_id: i64) -> String {
        crate::list_service::display_name(&ctx.cache, self.guild_id, user_id)
    }

    /// Reload the catalog (GGG trade data + RePoE) when stale (or forced), then redraw the list.
    /// Returns the count, or None if skipped. A `CatalogError` inside the error means a source
    /// answered badly; the existing catalog is kept.
    pub async fn refresh_catalog(
        &self,
        ctx: &serenity::all::Context,
        force: bool,
    ) -> Result<Option<usize>, Error> {
        refresh_catalog(
            &self.db,
            || fetch_catalog(&self.http),
            || self.refresh_list(ctx),
            force,
        )
        .await
    }

    /// Upload / update the bot's own emojis for mechanic and class icons, then clear out the
    /// copies older versions put on the server.
    pub async fn sync_icons(
        &self,
        http: std::sync::Arc<Http>,
    ) -> Result<(usize, Vec<String>), Error> {
        let bot = SerenityEmojis {
            http: http.clone(),
            server: None,
        };
        let (added, mut problems) = sync_icons(&bot, &self.db, class_assets_dir()).await?;
        // Only once the bot has its own copies, so a failed upload leaves the server's alone.
        if problems.is_empty() && self.guild_id != 0 {
            let server = SerenityEmojis {
                http,
                server: Some(GuildId::new(self.guild_id)),
            };
            match remove_server_icons(&server).await {
                Ok((removed, cleanup)) => {
                    if removed > 0 {
                        tracing::info!("Removed {removed} old icon emojis from the server");
                    }
                    problems.extend(cleanup);
                }
                Err(e) => problems.push(format!("Couldn't check the server for old icons: {e}")),
            }
        }
        Ok((added, problems))
    }
}

/// Skip if fresh (< 7 days) unless forced or the picture map is empty (a database from before
/// the map existed); refuse a result that looks incomplete; otherwise replace the catalog and
/// picture map and redraw the list. Showcases still pointing at wiki pictures are moved to the
/// new ones (idempotent, so a skipped run does it too).
pub async fn refresh_catalog<F, FFut, R, RFut>(
    db: &Mutex<Database>,
    fetch: F,
    refresh_list: R,
    force: bool,
) -> Result<Option<usize>, Error>
where
    F: FnOnce() -> FFut,
    FFut: Future<Output = Result<Catalog, CatalogError>>,
    R: FnOnce() -> RFut,
    RFut: Future<Output = ()>,
{
    let (age, art_rows) = {
        let db = lock_db(db);
        (db.catalog_age_days()?, db.art_count()?)
    };
    if !force && art_rows > 0 && age.is_some_and(|a| a < CATALOG_MAX_AGE_DAYS) {
        crate::showcase::migrate_wiki_pictures(&lock_db(db))?;
        return Ok(None);
    }
    let Catalog { entries, art } = fetch().await?;
    let existing = lock_db(db).catalog_count()?;
    let n = entries.len();
    // Python: len < existing // 2 (floor division; existing is never negative)
    if n < MIN_CATALOG_SIZE || (n as i64) < existing / 2 {
        return Err(Box::new(CatalogError(format!(
            "the sources returned only {n} uniques (had {existing}); looks incomplete"
        ))));
    }
    {
        let db = lock_db(db);
        // Catalog first: if the bot stops in between, the picture map is still empty (on an
        // upgrade) and the next start refreshes again.
        db.replace_catalog(&entries)?;
        db.replace_art(&art)?;
        let moved = crate::showcase::migrate_wiki_pictures(&db)?;
        if moved > 0 {
            tracing::info!("Moved {moved} showcase pictures off the wiki");
        }
    }
    tracing::info!("Loaded {n} uniques (GGG trade data and RePoE)");
    refresh_list().await; // show bases that were just filled in
    Ok(Some(n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CatalogEntry;
    use std::cell::Cell;

    fn entry(name: &str, base: &str, class: &str) -> CatalogEntry {
        CatalogEntry {
            name: name.into(),
            base: base.into(),
            item_class: class.into(),
            slot: class.into(),
            image_url: String::new(),
            wiki_url: String::new(),
        }
    }

    fn hh() -> CatalogEntry {
        CatalogEntry {
            name: "Headhunter".into(),
            base: "Heavy Belt".into(),
            item_class: "Belt".into(),
            slot: "Belt".into(),
            image_url: "https://img/hh.png".into(),
            wiki_url: "https://www.poe2wiki.net/wiki/Headhunter".into(),
        }
    }

    fn rings(n: usize) -> Vec<CatalogEntry> {
        (0..n)
            .map(|i| entry(&format!("U{i}"), "B", "Ring"))
            .collect()
    }

    fn catalog(entries: Vec<CatalogEntry>) -> Catalog {
        Catalog {
            entries,
            art: vec![("headhunter".into(), "https://img/hh.png".into())],
        }
    }

    /// A database whose catalog and picture map are both in place.
    fn seeded(n: usize) -> Mutex<Database> {
        let db = Mutex::new(Database::open(":memory:").unwrap());
        lock_db(&db).replace_catalog(&rings(n)).unwrap();
        lock_db(&db).replace_art(&catalog(vec![]).art).unwrap();
        db
    }

    fn run<F: Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[test]
    fn refresh_catalog_redraws_list() {
        let db = Mutex::new(Database::open(":memory:").unwrap());
        let refreshes = Cell::new(0);
        let mut all = vec![hh()];
        all.extend(rings(300));
        let got = run(refresh_catalog(
            &db,
            || async { Ok(catalog(all)) },
            || async { refreshes.set(refreshes.get() + 1) },
            false,
        ))
        .unwrap();
        assert_eq!(got, Some(301));
        assert_eq!(refreshes.get(), 1);
    }

    #[test]
    fn refresh_catalog_rejects_suspiciously_small_result() {
        let db = Mutex::new(Database::open(":memory:").unwrap());
        lock_db(&db).replace_catalog(&[hh()]).unwrap();
        lock_db(&db).replace_catalog(&rings(400)).unwrap();
        let err = run(refresh_catalog(
            &db,
            || async { Ok(catalog(vec![hh()])) },
            || async {},
            true,
        ))
        .unwrap_err();
        assert!(err.downcast_ref::<CatalogError>().is_some());
        assert!(lock_db(&db).catalog_get("U399").unwrap().is_some());
    }

    #[test]
    fn refresh_catalog_rejects_less_than_half_of_existing() {
        let db = Mutex::new(Database::open(":memory:").unwrap());
        lock_db(&db).replace_catalog(&rings(700)).unwrap();
        let err = run(refresh_catalog(
            &db,
            || async { Ok(catalog(rings(349))) },
            || async {},
            true,
        ))
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "the sources returned only 349 uniques (had 700); looks incomplete"
        );
    }

    #[test]
    fn fresh_catalog_is_not_refetched_unless_forced() {
        let db = seeded(300);
        let fetched = Cell::new(false);
        let got = run(refresh_catalog(
            &db,
            || async {
                fetched.set(true);
                Ok(catalog(rings(300)))
            },
            || async {},
            false,
        ))
        .unwrap();
        assert_eq!(got, None);
        assert!(!fetched.get());
        let got = run(refresh_catalog(
            &db,
            || async { Ok(catalog(rings(250))) },
            || async {},
            true,
        ))
        .unwrap();
        assert_eq!(got, Some(250));
    }

    #[test]
    fn empty_picture_map_makes_the_catalog_stale() {
        let db = Mutex::new(Database::open(":memory:").unwrap());
        lock_db(&db).replace_catalog(&rings(300)).unwrap();
        assert!(
            lock_db(&db)
                .catalog_age_days()
                .unwrap()
                .is_some_and(|a| a < 1.0)
        );
        let got = run(refresh_catalog(
            &db,
            || async { Ok(catalog(rings(300))) },
            || async {},
            false,
        ))
        .unwrap();
        assert_eq!(got, Some(300));
        assert_eq!(lock_db(&db).art_count().unwrap(), 1);
        // now both are in place, so a second unforced run skips
        let got = run(refresh_catalog(
            &db,
            || async { Ok(catalog(rings(300))) },
            || async {},
            false,
        ))
        .unwrap();
        assert_eq!(got, None);
    }

    #[test]
    fn refresh_moves_showcases_off_the_wiki() {
        let db = Mutex::new(Database::open(":memory:").unwrap());
        let id = lock_db(&db)
            .add_showcase(
                1,
                "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 79\n",
                "paste",
                "",
                "https://www.poe2wiki.net/images/h.png",
            )
            .unwrap();
        run(refresh_catalog(
            &db,
            || async { Ok(catalog(rings(300))) },
            || async {},
            false,
        ))
        .unwrap();
        let shown = lock_db(&db).showcases(10).unwrap();
        assert_eq!(shown[0].id, id);
        assert_eq!(shown[0].image_url, "https://img/hh.png");
    }

    #[test]
    fn fetch_error_keeps_catalog() {
        let db = seeded(300);
        let err = run(refresh_catalog(
            &db,
            || async { Err(CatalogError("boom".into())) },
            || async {},
            true,
        ))
        .unwrap_err();
        assert_eq!(err.to_string(), "boom");
        assert_eq!(lock_db(&db).catalog_count().unwrap(), 300);
    }
}
