//! Start the PoE2 wanted-uniques bot:  cargo run --release

use std::sync::Arc;

use poe2bot::db::Database;
use poe2bot::sources::ReqwestHttp;
use poe2bot::state::Data;
use poe2bot::{bot, config, publish};

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(1);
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
    let http = ReqwestHttp::new()
        .unwrap_or_else(|e| fail(&format!("Couldn't create the HTTP client: {e}")));
    let site_dir =
        std::path::absolute(&cfg.site_dir).unwrap_or_else(|_| cfg.site_dir.clone().into());
    tracing::info!("Website folder: {}", site_dir.display());
    let mut data = Data::new(db, http, cfg.guild_id, site_dir.clone());
    match publish::pages_config(|name| std::env::var(name).ok()) {
        Ok(pages) => {
            let work_dir = std::path::absolute(&cfg.wrangler_dir)
                .unwrap_or_else(|_| cfg.wrangler_dir.clone().into());
            let publisher = publish::Publisher::new(pages, site_dir, work_dir);
            tracing::info!("Publishing the site to {} after updates", publisher.url());
            data = data.with_publisher(publisher);
        }
        Err(missing) => tracing::info!(
            "Publishing to Cloudflare Pages is off (not set in .env: {})",
            missing.join(", ")
        ),
    }
    let data = Arc::new(data);
    if let Err(e) = bot::run(&cfg.token, data, bot::commands()).await {
        tracing::error!("Bot stopped: {e}");
        std::process::exit(1);
    }
}
