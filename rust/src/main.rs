//! Start the PoE2 wanted-uniques bot:  cargo run --release

use std::path::{Path, PathBuf};
use std::sync::Arc;

use poe2bot::db::Database;
use poe2bot::sources::ReqwestHttp;
use poe2bot::state::Data;
use poe2bot::{bot, config, publish, site, web};

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(1);
}

/// The website folder, or None (logged) if it would expose the bot's own files.
fn checked_site_dir(cfg: &config::Config, abs_db: &Path) -> Option<PathBuf> {
    let site_dir =
        std::path::absolute(&cfg.site_dir).unwrap_or_else(|_| cfg.site_dir.clone().into());
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let env_dir = cfg.env_dir.clone().unwrap_or(cwd);
    let db_dir = abs_db
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| env_dir.clone());
    let wrangler_dir = PathBuf::from(&cfg.wrangler_dir);
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let protected: [&Path; 4] = [&env_dir, &db_dir, &wrangler_dir, crate_dir];
    match site::site_dir_problem(&site_dir, &protected) {
        None => {
            tracing::info!("Website folder: {}", site_dir.display());
            Some(site_dir)
        }
        Some(problem) => {
            tracing::error!(
                "Website export and publishing are off: {problem}. Set SITE_DIR in .env to a \
                 folder used only for the website (the default is \"site\")."
            );
            None
        }
    }
}

/// One-time league-start wipe (`poe2bot --wipe-player-data`, with the bot stopped): back up the
/// database, ask for confirmation, then delete all player data. The bot does not start; the
/// next normal start posts an empty wishlist and updates the website.
fn wipe_player_data(db: &Database) {
    println!(
        "This deletes every build, wishlist item, found unique, showcase and farm pick, as if \
         nobody had used the bot. PoE account links, channels and settings stay.\nType WIPE and press Enter to \
         continue, or anything else to cancel:"
    );
    let mut answer = String::new();
    if std::io::stdin().read_line(&mut answer).is_err() || answer.trim() != "WIPE" {
        println!("Cancelled. Nothing was deleted.");
        return;
    }
    let backup = db
        .backup_dated()
        .unwrap_or_else(|e| fail(&format!("Backup failed, nothing was deleted: {e}")));
    println!("Backup saved: {backup}");
    match db.wipe_player_data() {
        Ok(w) => println!(
            "Done. Removed {} build(s), {} find(s), {} showcase(s) and {} farm pick(s).\nStart the \
             bot normally and it will post an empty wishlist and update the website.",
            w.builds, w.finds, w.showcases, w.farms
        ),
        Err(e) => fail(&format!("The wipe failed: {e}. Your backup is at {backup}.")),
    }
}

#[tokio::main]
async fn main() {
    let cfg = config::load_config().unwrap_or_else(|msg| fail(&msg));
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    let abs_db = std::path::absolute(&cfg.db_path).unwrap_or_else(|_| cfg.db_path.clone().into());
    tracing::info!("Database: {}", abs_db.display());
    let db = Database::open(&cfg.db_path)
        .unwrap_or_else(|e| fail(&format!("Couldn't open the database {}: {e}", cfg.db_path)));
    if std::env::args().any(|a| a == "--wipe-player-data") {
        wipe_player_data(&db);
        return;
    }
    if std::env::args().any(|a| a == "--backup") {
        // Safe while the bot is running.
        match db.backup_dated() {
            Ok(path) => println!("Backup saved: {path}"),
            Err(e) => fail(&format!("Backup failed: {e}")),
        }
        return;
    }
    let http = ReqwestHttp::new()
        .unwrap_or_else(|e| fail(&format!("Couldn't create the HTTP client: {e}")));
    let site_dir = checked_site_dir(&cfg, &abs_db);
    let work_dir =
        std::path::absolute(&cfg.wrangler_dir).unwrap_or_else(|_| cfg.wrangler_dir.clone().into());
    let mut data = Data::new(db, http, cfg.guild_id, site_dir.clone());
    match (
        site_dir,
        publish::pages_config(|name| std::env::var(name).ok()),
    ) {
        (None, _) => tracing::info!("Publishing to Cloudflare Pages is off (no website folder)"),
        (Some(site_dir), Ok(pages)) => match publish::Publisher::new(pages, site_dir, work_dir) {
            Ok(publisher) => {
                let backend = publish::backend_url(|name| std::env::var(name).ok())
                    .unwrap_or_else(|e| {
                        tracing::error!("The website's sign-in Function is off: {e}");
                        None
                    });
                if let Some(backend) = &backend {
                    tracing::info!("The website passes sign-in on to {backend}");
                }
                let publisher = publisher.with_backend(backend);
                tracing::info!("Publishing the site to {} after updates", publisher.url());
                poe2bot::list_service::set_site_url(publisher.url());
                data = data.with_publisher(publisher);
            }
            Err(e) => tracing::error!("Publishing to Cloudflare Pages is off: {e}"),
        },
        (Some(_), Err(missing)) => tracing::info!(
            "Publishing to Cloudflare Pages is off (not set in .env: {})",
            missing.join(", ")
        ),
    }
    match web::web_config(|name| std::env::var(name).ok()) {
        Ok(Some(_)) if data.site_dir.is_none() => {
            tracing::error!("Website sign-in is off (no website folder)")
        }
        Ok(cfg) => data.web = cfg,
        Err(e) => tracing::error!("Website sign-in is off: {e}"),
    }
    let data = Arc::new(data);
    if let Err(e) = bot::run(&cfg.token, data, bot::commands()).await {
        tracing::error!("Bot stopped: {e}");
        std::process::exit(1);
    }
}
