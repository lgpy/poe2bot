//! Static website export: the bot keeps a folder (`SITE_DIR`, default `site/` next to `.env`)
//! up to date with `index.html`, `data.json` and pictures. Any plain static file server can
//! serve it; `publish.rs` can also upload it to Cloudflare Pages.
//!
//! Folder layout:
//! ```text
//! index.html            the page (embedded in the binary from rust/site/dist, built from
//! app.js                its script  rust/site/app by `npm run build`)
//! app.css               its styles
//! fontin-smallcaps.ttf  the page's fonts (embedded from rust/site/): Fontin SmallCaps for
//! spectral-*.woff2      headings and labels, Spectral for body text
//! _headers              security headers for Cloudflare Pages (embedded, rust/site/_headers)
//! data.json             the snapshot below
//! img/items/<slug>.png  unique pictures, downloaded from the wiki a few per pass
//! img/mech/<slug>.png   mechanic icons (embedded in the binary)
//! img/classes/<slug>.png class icons (copied from the class icon folder, when present)
//! img/avatars/<key>-<version>.png players' Discord pictures (unused ones are deleted)
//! img/guide/<slug>.gif|png the home page's command animations (embedded, rust/site/guide)
//! ```
//!
//! `data.json` shape (stable; the page reads exactly this):
//! ```text
//! {
//!   "generated_at": "<RFC3339 UTC>",
//!   "slot_order": ["Weapon", "Offhand", ...],          // pob::SLOT_ORDER
//!   "players": {"<key>": "<display name>"},             // "(left server)" if unknown
//!   "avatars": {"<key>": "img/avatars/<slug>.png"},     // players with a downloaded one
//!   "items": [{
//!     "name": str, "base": str, "item_class": str, "slot": str,
//!     "image": "img/items/<slug>.png" | null,           // null until downloaded
//!     "wiki_url": "https://www.poe2wiki.net/..." | null,
//!     "core": bool,                                     // any wanter marked it build-enabling
//!     "wanters": [{"player": "<key>", "remaining": n, "core": bool}]
//!   }],
//!   "builds": [{"player": "<key>", "name": str, "class": str, "ascendancy": str,
//!               "link": "https://pobb.in/..." | null,       // only allowlisted hosts
//!               "added": "<RFC 3339>"}],
//!   "classes": [{"name": str, "icon": "img/classes/<slug>.png" | null}],
//!   "mechanics": [{"name": str, "icon": "img/mech/<slug>.png"}],
//!   "farms": {"<mechanic>": ["<key>", ...]},            // every mechanic, maybe empty
//!   "found": [{"player": "<key>", "name": str,          // newest first, at most FOUND_LIMIT
//!              "image": "img/items/<slug>.png" | null, "wiki_url": str | null, "at": "<RFC3339>"}],
//!   "showcase": [{"id": n, "player": "<key>", "source": "crafted" | "dropped",  // newest first
//!                 "note": str, "at": "<RFC3339>", "slot": str,
//!                 "image": "img/items/<slug>.png" | null, "item": <showcase::Item>}],
//!   "ladder": {"changed_at": "<RFC3339>" | null,         // when the table last changed
//!              "entries": [{"player": "<key>" | "",      // highest level first
//!                           "discord": str | null,       // username; null while not linked
//!                           "character": str, "class": str, "ascendancy": str, "level": n}]}
//!                                                        // PoE account names aren't published
//! }
//! ```
//! Player keys are opaque and stable: "p" + the first 10 hex characters of
//! sha256(salt || Discord id as a decimal string), where the salt is 16 random bytes (hex) kept
//! in the `site_key_salt` setting and never exported. The public site never shows Discord ids,
//! and a key can't be turned back into one without the salt. The page links to a player at
//! `#player-<key>`.
//! Items come from `Database::remaining_needs` (aggregated per unique); base, item class, slot
//! and wiki link come from the catalog when the unique is in it, else from the need itself.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::catalog::CatalogEntry;
use crate::classes::{CLASSES, from_game_id};
use crate::db::{Database, Need, RosterRow, Showcase, key};
use crate::icons::{ICON_FILES, class_icon_files};
use crate::ladder;
use crate::mechanics::MECHANICS;
use crate::pob::SLOT_ORDER;
use crate::showcase;
use crate::sources::{HttpGet, fetch_image};
use crate::state::{Error, lock_db};
use crate::underlines;

/// The page, written into the site folder on every export. It and the next two are built from
/// site/app by `npm run build`; build.rs stops a build with a stale or missing page.
pub const INDEX_HTML: &str = include_str!("../site/dist/index.html");
/// The page's script (a separate file so the CSP can be `script-src 'self'`).
pub const APP_JS: &str = include_str!("../site/dist/app.js");
/// The page's styles.
pub const APP_CSS: &str = include_str!("../site/dist/app.css");
/// Security headers, read by Cloudflare Pages.
pub const HEADERS: &str = include_str!("../site/_headers");
/// Site logo (Discord link preview picture), published as img/site/logo.png.
pub const LOGO_PNG: &[u8] = include_bytes!("../site/logo.png");
/// The page's fonts, published next to `app.css`: Fontin SmallCaps by exljbris (headings and
/// labels, credited in app.css) and Spectral (body text, SIL Open Font License).
pub const FONTS: [(&str, &[u8]); 6] = [
    ("fontin-smallcaps.ttf", include_bytes!("../site/fontin-smallcaps.ttf")),
    ("spectral-400.woff2", include_bytes!("../site/spectral-400.woff2")),
    ("spectral-400i.woff2", include_bytes!("../site/spectral-400i.woff2")),
    ("spectral-500.woff2", include_bytes!("../site/spectral-500.woff2")),
    ("spectral-600.woff2", include_bytes!("../site/spectral-600.woff2")),
    ("spectral-700.woff2", include_bytes!("../site/spectral-700.woff2")),
];

macro_rules! guide_files {
    ($($name:literal),+) => {
        [$(($name, include_bytes!(concat!("../site/guide/", $name)).as_slice())),+]
    };
}
/// The home page's command animations and their still pictures, and the Gear guide's slot
/// pictures, published under img/guide/.
pub const GUIDE_FILES: [(&str, &[u8]); 28] = guide_files!(
    "builds.gif",
    "builds.png",
    "uniques.gif",
    "uniques.png",
    "showcase.gif",
    "showcase.png",
    "farms.gif",
    "farms.png",
    "gear-bow.png",
    "gear-wand.png",
    "gear-offhand.png",
    "gear-focus.png",
    "gear-helmet.png",
    "gear-body.png",
    "gear-belt.png",
    "gear-ring.png",
    "gear-ringb.png",
    "gear-amulet.png",
    "gear-gloves.png",
    "gear-boots.png",
    "gear-lifeflask.png",
    "gear-manaflask.png",
    "gear-charma.png",
    "gear-charmb.png",
    "gear-charmc.png",
    "exalted-orb.png",
    "video-beginner.png",
    "video-act1.png"
);
/// Only wiki links starting with this are published.
pub const WIKI_PREFIX: &str = "https://www.poe2wiki.net/";
/// Where RePoE's item pictures live; the pictures people see come from here.
pub use crate::catalog::ART_PREFIX;

/// Whether a picture may be downloaded: only from RePoE. The bot never fetches from the wiki
/// (Cloudflare blocks the server), so old wiki URLs wait for the next catalog refresh.
pub fn picture_allowed(url: &str) -> bool {
    url.starts_with(ART_PREFIX)
}
/// A picture that failed to download is retried after this long.
pub const IMAGE_RETRY_AFTER: Duration = Duration::from_secs(60 * 60);
/// How often the snapshot is rebuilt (files are only rewritten when it changed).
pub const EXPORT_EVERY: Duration = Duration::from_secs(60);
/// `.env` key that overrides EXPORT_EVERY, in seconds (clamped to 10..=3600).
pub const CHECK_SECONDS_KEY: &str = "SITE_CHECK_SECONDS";

/// How often to check for changes: `SITE_CHECK_SECONDS` if set to a number, clamped to
/// 10 s – 1 h (an upload takes ~10 s, so faster than that only queues uploads), else 60 s.
pub fn export_interval(setting: Option<&str>) -> Duration {
    match setting.map(str::trim).and_then(|s| s.parse::<u64>().ok()) {
        Some(secs) => Duration::from_secs(secs.clamp(10, 3600)),
        None => EXPORT_EVERY,
    }
}
/// The first export runs this long after startup.
pub const FIRST_EXPORT_AFTER: Duration = Duration::from_secs(10);
/// At most this many unique pictures are downloaded per pass, so a fresh install doesn't
/// hammer the wiki.
pub const MAX_NEW_IMAGES: usize = 10;
/// How many finds the site gets (the sidebar shows the first 20, the Found uniques tab all).
pub const FOUND_LIMIT: usize = 2000;
/// Most item showcases on the site.
pub const SHOWCASE_LIMIT: usize = 300;

/// A change is written out once nothing else has changed for this long, so a run of quick
/// edits makes one upload.
pub const QUIET_FOR: Duration = Duration::from_secs(3);
/// The longest a change waits while others keep coming.
pub const MAX_CHANGE_WAIT: Duration = Duration::from_secs(15);

/// Decides when the next export pass runs: soon after the database changes, and every
/// `interval` regardless, for what isn't in the database (names and pictures).
#[derive(Debug)]
pub struct Pacer {
    interval: Duration,
    last_pass: Option<Instant>,
    /// The change count the last pass started with, and the latest one seen.
    written: i64,
    seen: i64,
    /// When the changes still waiting began, and when the latest arrived.
    waiting: Option<(Instant, Instant)>,
}

impl Pacer {
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            last_pass: None,
            written: 0,
            seen: 0,
            waiting: None,
        }
    }

    /// Whether to run a pass now, given the database's change count.
    pub fn due(&mut self, now: Instant, count: i64) -> bool {
        if count != self.seen {
            self.seen = count;
            let first = self.waiting.map_or(now, |(first, _)| first);
            self.waiting = (count != self.written).then_some((first, now));
        }
        let changed = self.waiting.is_some_and(|(first, latest)| {
            now.saturating_duration_since(latest) >= QUIET_FOR
                || now.saturating_duration_since(first) >= MAX_CHANGE_WAIT
        });
        let scheduled = self
            .last_pass
            .is_none_or(|last| now.saturating_duration_since(last) >= self.interval);
        if changed || scheduled {
            self.last_pass = Some(now);
            self.written = count;
            self.waiting = None;
            return true;
        }
        false
    }
}

/// What the export loop remembers between passes.
#[derive(Debug, Default)]
pub struct SiteState {
    /// Hash of the last `data.json` written (ignoring `generated_at`).
    last_hash: Option<String>,
    /// Picture URL -> when its download failed; retried after `IMAGE_RETRY_AFTER`.
    failed_images: HashMap<String, Instant>,
}

impl SiteState {
    /// True while a failed picture should not be tried again yet.
    fn image_blocked(&self, url: &str, now: Instant) -> bool {
        self.failed_images
            .get(url)
            .is_some_and(|at| now.saturating_duration_since(*at) < IMAGE_RETRY_AFTER)
    }
}

// --- data.json ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteData {
    pub generated_at: String,
    pub slot_order: Vec<String>,
    pub players: BTreeMap<String, String>,
    pub avatars: BTreeMap<String, String>,
    pub items: Vec<SiteItem>,
    pub builds: Vec<SiteBuild>,
    pub classes: Vec<SiteClass>,
    pub mechanics: Vec<SiteMechanic>,
    pub farms: BTreeMap<String, Vec<String>>,
    pub found: Vec<SiteFound>,
    pub showcase: Vec<SiteShowcase>,
    pub ladder: SiteLadder,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteLadder {
    pub changed_at: Option<String>,
    pub entries: Vec<SiteRank>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteRank {
    pub player: String,
    pub discord: Option<String>,
    pub character: String,
    pub class: String,
    pub ascendancy: String,
    pub level: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteShowcase {
    pub id: i64,
    pub player: String,
    pub source: String,
    pub note: String,
    pub at: String,
    pub slot: String,
    pub image: Option<String>,
    pub item: showcase::Item,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteFound {
    pub player: String,
    pub name: String,
    pub image: Option<String>,
    pub wiki_url: Option<String>,
    /// When it was marked found (RFC3339).
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteItem {
    pub name: String,
    pub base: String,
    pub item_class: String,
    pub slot: String,
    pub image: Option<String>,
    pub wiki_url: Option<String>,
    pub core: bool,
    pub wanters: Vec<SiteWanter>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteWanter {
    pub player: String,
    pub remaining: u32,
    pub core: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteBuild {
    pub player: String,
    pub name: String,
    pub class: String,
    pub ascendancy: String,
    /// The build's page, only if `safe_build_link` accepts it.
    pub link: Option<String>,
    /// When it was added (or last re-added). With none picked, the newest sets a player's colour.
    pub added: String,
    /// The player picked this as the one they're playing, so it sets their colour.
    pub playing: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteClass {
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SiteMechanic {
    pub name: String,
    pub icon: String,
}

/// Database rows the snapshot is built from. Read under the DB lock, which is then released.
#[derive(Clone, Default)]
pub struct Rows {
    pub needs: Vec<Need>,
    /// `db::key(name)` -> catalog entry, for the uniques in `needs` that are in the catalog.
    pub catalog: HashMap<String, CatalogEntry>,
    /// Every real build (wishlists excluded), with its link.
    pub roster: Vec<RosterRow>,
    /// (owner, mechanic).
    pub farms: Vec<(i64, String)>,
    /// Recent finds, newest first: (owner, unique name, RFC3339 time).
    pub found: Vec<(i64, String, String)>,
    /// Item showcases, newest first (at most SHOWCASE_LIMIT).
    pub showcases: Vec<Showcase>,
    /// The league ladder, in the page's order.
    pub ladder: Vec<ladder::Entry>,
    pub ladder_changed_at: Option<String>,
    /// Lowercased PoE account -> linked Discord id.
    pub accounts: HashMap<String, i64>,
    /// Secret salt for the player keys (the `site_key_salt` setting).
    pub salt: String,
}

/// Debug without the salt, so a stray `{:?}` in a log can't leak it.
impl std::fmt::Debug for Rows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rows")
            .field("needs", &self.needs)
            .field("catalog", &self.catalog)
            .field("roster", &self.roster)
            .field("farms", &self.farms)
            .field("found", &self.found)
            .field("showcases", &self.showcases)
            .field("ladder", &self.ladder)
            .field("salt", &"<redacted>")
            .finish()
    }
}

/// Settings key of the player-key salt. Never exported.
pub const SALT_KEY: &str = "site_key_salt";

/// 16 random bytes from the OS CSPRNG, as 32 hex characters.
pub fn new_salt() -> Result<String, Error> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| format!("no secure random numbers: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// The player-key salt, created and stored the first time.
pub fn key_salt(db: &Database) -> Result<String, Error> {
    db.setting_or_init(SALT_KEY, new_salt)
}

/// Opaque key for a player: "p" + the first 10 hex chars of sha256(salt || id as decimal).
pub fn player_key(salt: &str, discord_id: i64) -> String {
    hashed_key(salt, &discord_id.to_string())
}

fn hashed_key(salt: &str, text: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt.as_bytes());
    h.update(text.as_bytes());
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("p{}", &hex[..10])
}

/// Hosts a build link may point to on the public site.
pub const BUILD_LINK_HOSTS: [&str; 8] = [
    "pobb.in",
    "poe.ninja",
    "www.poe.ninja",
    "pastebin.com",
    "maxroll.gg",
    "www.maxroll.gg",
    "mobalytics.gg",
    "www.mobalytics.gg",
];

/// The link if it's https on one of `BUILD_LINK_HOSTS`, with no userinfo or port.
pub fn safe_build_link(link: &str) -> Option<String> {
    crate::sources::https_link_on(link, &BUILD_LINK_HOSTS)
}

impl Rows {
    pub fn load(db: &Database) -> Result<Self, Error> {
        let needs = db.remaining_needs()?;
        let found = db.recent_found(FOUND_LIMIT)?;
        let mut catalog = HashMap::new();
        let names = needs
            .iter()
            .map(|n| &n.name)
            .chain(found.iter().map(|f| &f.1));
        for name in names {
            let k = key(name);
            if catalog.contains_key(&k) {
                continue;
            }
            if let Some(e) = db.catalog_get(name)? {
                catalog.insert(k, e);
            }
        }
        Ok(Self {
            needs,
            catalog,
            roster: db.roster_with_links()?,
            farms: db.all_farms()?,
            found,
            showcases: db.showcases(SHOWCASE_LIMIT)?,
            ladder: db.ladder()?,
            ladder_changed_at: db
                .get_setting(ladder::CHANGED_KEY)?
                .filter(|v| !v.is_empty()),
            accounts: db.accounts()?,
            salt: key_salt(db)?,
        })
    }
}

/// Which pictures are present in the site folder.
#[derive(Debug, Clone, Default)]
pub struct Images {
    /// Slugs with an `img/items/<slug>.png`.
    pub items: HashSet<String>,
    /// Class names with an `img/classes/<slug>.png`.
    pub classes: HashSet<String>,
    /// Player key -> slug of their `img/avatars/<slug>.png`.
    pub avatars: HashMap<String, String>,
}

/// Lowercase; every run of non-alphanumeric (ASCII) characters becomes one '-'; no leading or
/// trailing '-'. "Kalandra's Touch" -> "kalandra-s-touch".
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            if gap && !out.is_empty() {
                out.push('-');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    out
}

pub fn item_image_path(slug: &str) -> String {
    format!("img/items/{slug}.png")
}

pub fn mechanic_icon_path(mechanic: &str) -> String {
    format!("img/mech/{}.png", slug(mechanic))
}

pub fn avatar_path(slug: &str) -> String {
    format!("img/avatars/{slug}.png")
}

/// "<player key>-<version>": the version changes with the picture's URL, so a new picture gets
/// a new file and browsers don't keep showing the old one. Salted, as the URL holds the
/// Discord id.
fn avatar_slug(salt: &str, player_key: &str, url: &str) -> String {
    format!("{player_key}-{}", &hashed_key(salt, url)[1..])
}

pub fn class_icon_path(class_name: &str) -> String {
    format!("img/classes/{}.png", slug(class_name))
}

fn non_empty(s: &str) -> Option<&str> {
    let t = s.trim();
    (!t.is_empty()).then_some(t)
}

/// One unique and everyone who still needs it, in the order first seen.
struct Group<'a> {
    needs: Vec<&'a Need>,
    entry: Option<&'a CatalogEntry>,
}

fn groups(rows: &Rows) -> Vec<(String, Group<'_>)> {
    let mut order: Vec<(String, Group<'_>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for n in &rows.needs {
        let k = key(&n.name);
        match index.get(&k) {
            Some(&i) => order[i].1.needs.push(n),
            None => {
                index.insert(k.clone(), order.len());
                let entry = rows.catalog.get(&k);
                order.push((
                    k,
                    Group {
                        needs: vec![n],
                        entry,
                    },
                ));
            }
        }
    }
    order.sort_by(|a, b| a.0.cmp(&b.0));
    order
}

fn display_name(g: &Group<'_>) -> String {
    g.entry
        .and_then(|e| non_empty(&e.name))
        .or_else(|| g.needs.first().map(|n| n.name.trim()))
        .unwrap_or_default()
        .to_string()
}

/// (slug, picture URL) for every wanted unique the catalog has a picture for.
pub fn wanted_images(rows: &Rows) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, g) in groups(rows) {
        let Some(url) = g
            .entry
            .and_then(|e| non_empty(&e.image_url))
            .filter(|u| picture_allowed(u))
        else {
            continue;
        };
        let s = slug(&display_name(&g));
        if !s.is_empty() && seen.insert(s.clone()) {
            out.push((s, url.to_string()));
        }
    }
    // Pictures for the "recently found" list too.
    for (_, name, _) in &rows.found {
        let Some(e) = rows.catalog.get(&key(name)) else {
            continue;
        };
        let Some(url) = non_empty(&e.image_url).filter(|u| picture_allowed(u)) else {
            continue;
        };
        let s = slug(found_display_name(rows, name));
        if !s.is_empty() && seen.insert(s.clone()) {
            out.push((s, url.to_string()));
        }
    }
    out
}

/// The local picture slug for a showcase's picture URL. A wiki picture uses its file name,
/// slugged ("Slipstrike_Vest_inventory_icon.png" -> "slipstrike-vest-inventory-icon"). A RePoE
/// picture uses its whole path, since different folders reuse file names, plus a short hash of
/// the exact URL so paths that slug the same still get their own file
/// ("Art/2DItems/Rings/Basetypes/GoldRing.png" -> "art-2ditems-rings-basetypes-goldring-<hash>").
pub fn showcase_image_slug(url: &str) -> Option<String> {
    let Some(path) = url.strip_prefix(ART_PREFIX) else {
        let name = url.rsplit('/').next()?;
        let s = slug(name.strip_suffix(".png").unwrap_or(name));
        return (!s.is_empty()).then_some(s);
    };
    let s = slug(path.strip_suffix(".png").unwrap_or(path));
    if s.is_empty() {
        return None;
    }
    let h = Sha256::digest(url.as_bytes());
    Some(format!(
        "{s}-{:02x}{:02x}{:02x}{:02x}",
        h[0], h[1], h[2], h[3]
    ))
}

/// (slug, picture URL) for every showcase with a wiki picture.
pub fn showcase_images(rows: &Rows) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    rows.showcases
        .iter()
        .filter_map(|s| {
            let url = non_empty(&s.image_url)?.to_string();
            if !picture_allowed(&url) {
                return None;
            }
            let slug = showcase_image_slug(&url)?;
            seen.insert(slug.clone()).then_some((slug, url))
        })
        .collect()
}

/// A found unique's name as the catalog spells it, else as stored.
fn found_display_name<'a>(rows: &'a Rows, name: &'a str) -> &'a str {
    rows.catalog
        .get(&key(name))
        .and_then(|e| non_empty(&e.name))
        .unwrap_or_else(|| name.trim())
}

/// `player_key` for each owner. In the (40-bit, practically impossible) case of two owners
/// sharing a key, the higher id is re-hashed with a "#n" suffix until it is unique, so two
/// players never merge on the site.
fn player_keys(salt: &str, owners: &BTreeSet<i64>) -> HashMap<i64, String> {
    let mut taken: HashSet<String> = HashSet::new();
    let mut keys = HashMap::new();
    // `owners` is sorted, so the lower id always keeps the plain key. The higher id's re-hashed
    // key ("<id>#1", "#2", ...) is stable while both players are on the board, but if the
    // lower-id player leaves, the higher one goes back to its plain key (its page link changes).
    for owner in owners {
        let mut k = player_key(salt, *owner);
        let mut n = 1;
        while taken.contains(&k) {
            k = hashed_key(salt, &format!("{owner}#{n}"));
            n += 1;
        }
        taken.insert(k.clone());
        keys.insert(*owner, k);
    }
    keys
}

/// Every player who appears on the site.
fn owner_ids(rows: &Rows) -> BTreeSet<i64> {
    rows.needs
        .iter()
        .map(|n| n.owner_id)
        .chain(rows.roster.iter().map(|r| r.owner_id))
        .chain(
            rows.farms
                .iter()
                .filter(|(_, m)| MECHANICS.contains(&m.as_str()))
                .map(|f| f.0),
        )
        .chain(rows.found.iter().map(|f| f.0))
        .chain(rows.showcases.iter().map(|s| s.owner_id))
        // Linked players who are on the ladder.
        .chain(rows.ladder.iter().filter_map(|e| linked_owner(rows, e)))
        .collect()
}

fn linked_owner(rows: &Rows, entry: &ladder::Entry) -> Option<i64> {
    rows.accounts.get(&entry.account.to_lowercase()).copied()
}

/// Highest level first; equal levels keep the league page's order. A linked player who has left
/// the server shows as not linked.
fn site_ladder(
    rows: &Rows,
    keys: &HashMap<i64, String>,
    username_of: &dyn Fn(i64) -> Option<String>,
) -> SiteLadder {
    let mut sorted: Vec<&ladder::Entry> = rows.ladder.iter().collect();
    sorted.sort_by_key(|e| (std::cmp::Reverse(e.level), e.rank));
    let entries = sorted
        .into_iter()
        .map(|e| {
            let linked = linked_owner(rows, e)
                .and_then(|owner| Some((keys.get(&owner)?.clone(), username_of(owner)?)));
            let (player, discord) = linked.map_or((String::new(), None), |(k, n)| (k, Some(n)));
            let (mut class, ascendancy) = from_game_id(&e.class_id);
            if class.is_empty() {
                class = e.class_id.clone(); // a class the bot doesn't know yet
            }
            SiteRank {
                player,
                discord,
                character: e.character.clone(),
                class,
                ascendancy,
                level: e.level,
            }
        })
        .collect();
    SiteLadder {
        changed_at: rows.ladder_changed_at.clone(),
        entries,
    }
}

/// A showcase as the page reads it. None if its item text can't be read. `downloaded` says
/// whether a picture's path is in the site folder.
pub fn site_showcase(
    s: &Showcase,
    player: String,
    downloaded: impl Fn(&str) -> bool,
) -> Option<SiteShowcase> {
    let mut item = showcase::parse(&s.item_text).ok()?;
    for m in item.implicits.iter_mut().chain(&mut item.mods) {
        m.marked = underlines::mark(&m.text);
    }
    let image = non_empty(&s.image_url)
        .filter(|u| picture_allowed(u))
        .and_then(showcase_image_slug)
        .map(|slug| item_image_path(&slug))
        .filter(|path| downloaded(path));
    Some(SiteShowcase {
        id: s.id,
        player,
        source: showcase::Source::from_db(&s.source).as_str().to_string(),
        note: s.note.clone(),
        at: s.posted_at.clone(),
        slot: item.slot(),
        image,
        item,
    })
}

/// Build the snapshot. Pure: everything comes from the arguments.
pub fn build_snapshot(
    rows: &Rows,
    images: &Images,
    name_of: &dyn Fn(i64) -> String,
    username_of: &dyn Fn(i64) -> Option<String>,
    generated_at: &str,
) -> SiteData {
    // Opaque player keys for every Discord id in the snapshot.
    let owners = owner_ids(rows);
    let keys = player_keys(&rows.salt, &owners);
    let id = |v: i64| keys.get(&v).cloned().unwrap_or_default();

    let items: Vec<SiteItem> = groups(rows)
        .into_iter()
        .map(|(_, g)| {
            let first = g.needs[0];
            let name = display_name(&g);
            let s = slug(&name);
            let has_picture = g.entry.is_some_and(|e| non_empty(&e.image_url).is_some());
            let image = (has_picture && !s.is_empty() && images.items.contains(&s))
                .then(|| item_image_path(&s));
            let base = g
                .entry
                .and_then(|e| non_empty(&e.base))
                .unwrap_or(first.base.trim())
                .to_string();
            let slot = g
                .entry
                .and_then(|e| non_empty(&e.slot))
                .or_else(|| non_empty(&first.slot))
                .unwrap_or("Other")
                .to_string();
            let item_class = g
                .entry
                .and_then(|e| non_empty(&e.item_class))
                .unwrap_or_default()
                .to_string();
            let wiki_url = g
                .entry
                .and_then(|e| non_empty(&e.wiki_url))
                .filter(|u| u.starts_with(WIKI_PREFIX))
                .map(str::to_string);
            let wanters: Vec<SiteWanter> = g
                .needs
                .iter()
                .map(|n| SiteWanter {
                    player: id(n.owner_id),
                    remaining: n.remaining,
                    core: n.core,
                })
                .collect();
            SiteItem {
                core: wanters.iter().any(|w| w.core),
                name,
                base,
                item_class,
                slot,
                image,
                wiki_url,
                wanters,
            }
        })
        .collect();

    let builds: Vec<SiteBuild> = rows
        .roster
        .iter()
        .map(|r| SiteBuild {
            player: id(r.owner_id),
            name: r.name.clone(),
            class: r.class_name.clone(),
            ascendancy: r.ascendancy.clone(),
            link: r.link.as_deref().and_then(safe_build_link),
            added: r.added_at.clone(),
            playing: r.playing,
        })
        .collect();

    let mut farms: BTreeMap<String, Vec<String>> = MECHANICS
        .iter()
        .map(|m| (m.to_string(), Vec::new()))
        .collect();
    let mut farm_rows: Vec<&(i64, String)> = rows.farms.iter().collect();
    farm_rows.sort();
    for (owner, mechanic) in farm_rows {
        if let Some(list) = farms.get_mut(mechanic) {
            let pid = id(*owner);
            if !list.contains(&pid) {
                list.push(pid);
            }
        }
    }

    let found: Vec<SiteFound> = rows
        .found
        .iter()
        .map(|(owner, raw, at)| {
            let name = found_display_name(rows, raw).to_string();
            let s = slug(&name);
            let entry = rows.catalog.get(&key(raw));
            let has_picture = entry.is_some_and(|e| non_empty(&e.image_url).is_some());
            SiteFound {
                player: id(*owner),
                image: (has_picture && !s.is_empty() && images.items.contains(&s))
                    .then(|| item_image_path(&s)),
                wiki_url: entry
                    .and_then(|e| non_empty(&e.wiki_url))
                    .filter(|u| u.starts_with(WIKI_PREFIX))
                    .map(str::to_string),
                name,
                at: at.clone(),
            }
        })
        .collect();

    let showcase: Vec<SiteShowcase> = rows
        .showcases
        .iter()
        .filter_map(|s| {
            let downloaded = |path: &str| {
                images
                    .items
                    .iter()
                    .any(|slug| item_image_path(slug) == path)
            };
            site_showcase(s, id(s.owner_id), downloaded)
        })
        .collect();

    let players: BTreeMap<String, String> = owners.iter().map(|p| (id(*p), name_of(*p))).collect();

    let avatars: BTreeMap<String, String> = players
        .keys()
        .filter_map(|k| Some((k.clone(), avatar_path(images.avatars.get(k)?))))
        .collect();

    SiteData {
        generated_at: generated_at.to_string(),
        slot_order: SLOT_ORDER.iter().map(|s| s.to_string()).collect(),
        players,
        avatars,
        items,
        builds,
        classes: CLASSES
            .iter()
            .map(|(c, _)| SiteClass {
                name: c.to_string(),
                icon: images.classes.contains(*c).then(|| class_icon_path(c)),
            })
            .collect(),
        mechanics: MECHANICS
            .iter()
            .map(|m| SiteMechanic {
                name: m.to_string(),
                icon: mechanic_icon_path(m),
            })
            .collect(),
        farms,
        found,
        showcase,
        ladder: site_ladder(rows, &keys, username_of),
    }
}

/// Hash of the snapshot's content, ignoring `generated_at`.
pub fn content_hash(data: &SiteData) -> String {
    let mut copy = data.clone();
    copy.generated_at.clear();
    let bytes = serde_json::to_vec(&copy).unwrap_or_default();
    let digest = Sha256::digest(&bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

// --- writing files ----------------------------------------------------------

/// Write via a temp file in the same folder, then rename over the target.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let tmp = path.with_file_name(format!(".{file_name}.tmp"));
    std::fs::write(&tmp, bytes)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

/// Write only if the file is missing or different.
fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    match std::fs::read(path) {
        Ok(existing) if existing == bytes => Ok(()),
        _ => write_atomic(path, bytes),
    }
}

fn lock_state(state: &Mutex<SiteState>) -> std::sync::MutexGuard<'_, SiteState> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

/// One export pass: refresh pictures, rebuild the snapshot, and write `index.html` +
/// `data.json` if the content changed (or they're missing). Returns whether they were written.
pub async fn export_site<H, F, A, U>(
    site_dir: &Path,
    db: &Mutex<Database>,
    http: Option<&H>,
    class_dir: &Path,
    state: &Mutex<SiteState>,
    name_of: F,
    avatar_of: A,
    username_of: U,
) -> Result<bool, Error>
where
    H: HttpGet,
    F: Fn(i64) -> String,
    A: Fn(i64) -> Option<String>,
    U: Fn(i64) -> Option<String>,
{
    // Sync: read everything from the database, then release the lock before any await.
    let rows = {
        let guard = lock_db(db);
        Rows::load(&guard)?
    };

    let items_dir = site_dir.join("img").join("items");
    let mech_dir = site_dir.join("img").join("mech");
    let classes_dir = site_dir.join("img").join("classes");
    let logo_dir = site_dir.join("img").join("site");
    let avatars_dir = site_dir.join("img").join("avatars");
    let guide_dir = site_dir.join("img").join("guide");
    for d in [
        &items_dir,
        &mech_dir,
        &classes_dir,
        &logo_dir,
        &avatars_dir,
        &guide_dir,
    ] {
        std::fs::create_dir_all(d)?;
    }

    let logo = logo_dir.join("logo.png");
    if let Err(e) = write_if_changed(&logo, LOGO_PNG) {
        tracing::warn!("Website: couldn't write {}: {e}", logo.display());
    }

    for (name, bytes) in FONTS {
        let font = site_dir.join(name);
        if let Err(e) = write_if_changed(&font, bytes) {
            tracing::warn!("Website: couldn't write {}: {e}", font.display());
        }
    }

    for (name, bytes) in GUIDE_FILES {
        let path = guide_dir.join(name);
        if let Err(e) = write_if_changed(&path, bytes) {
            tracing::warn!("Website: couldn't write {}: {e}", path.display());
        }
    }

    for (mechanic, bytes) in ICON_FILES {
        let path = mech_dir.join(format!("{}.png", slug(mechanic)));
        if let Err(e) = write_if_changed(&path, bytes) {
            tracing::warn!("Website: couldn't write {}: {e}", path.display());
        }
    }

    let mut images = Images::default();
    for (class_name, bytes) in class_icon_files(class_dir) {
        let path = classes_dir.join(format!("{}.png", slug(&class_name)));
        match write_if_changed(&path, &bytes) {
            Ok(()) => {
                images.classes.insert(class_name);
            }
            Err(e) => tracing::warn!("Website: couldn't write {}: {e}", path.display()),
        }
    }

    let mut missing: Vec<(String, String)> = Vec::new();
    {
        let st = lock_state(state);
        let now = Instant::now();
        for (s, url) in wanted_images(&rows)
            .into_iter()
            .chain(showcase_images(&rows))
        {
            if items_dir.join(format!("{s}.png")).is_file() {
                images.items.insert(s);
            } else if !st.image_blocked(&url, now) {
                missing.push((s, url));
            }
        }
    }
    for (s, url) in missing.into_iter().take(MAX_NEW_IMAGES) {
        let Some(bytes) = fetch_image(http, &url).await else {
            lock_state(state).failed_images.insert(url, Instant::now());
            continue;
        };
        lock_state(state).failed_images.remove(&url);
        let path = items_dir.join(format!("{s}.png"));
        match write_atomic(&path, &bytes) {
            Ok(()) => {
                images.items.insert(s);
            }
            Err(e) => tracing::warn!("Website: couldn't write {}: {e}", path.display()),
        }
    }

    images.avatars = sync_avatars(&avatars_dir, &rows, http, state, &avatar_of).await;

    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let snapshot = build_snapshot(&rows, &images, &name_of, &username_of, &now);
    let hash = content_hash(&snapshot);
    let data_path = site_dir.join("data.json");
    let pages = [
        (site_dir.join("index.html"), INDEX_HTML),
        (site_dir.join("app.js"), APP_JS),
        (site_dir.join("app.css"), APP_CSS),
        (site_dir.join("_headers"), HEADERS),
    ];
    let unchanged = lock_state(state).last_hash.as_deref() == Some(hash.as_str());
    if unchanged && data_path.is_file() && pages.iter().all(|(p, _)| p.is_file()) {
        return Ok(false);
    }
    let json = serde_json::to_vec_pretty(&snapshot)?;
    for (path, text) in &pages {
        write_if_changed(path, text.as_bytes())?;
    }
    write_atomic(&data_path, &json)?;
    lock_state(state).last_hash = Some(hash);
    Ok(true)
}

/// Download players' pictures into `dir` and delete every picture no current player uses, so a
/// departed player's stops being published. A player whose new picture can't be downloaded yet
/// keeps their old one. Returns player key -> file slug.
async fn sync_avatars<H, A>(
    dir: &Path,
    rows: &Rows,
    http: Option<&H>,
    state: &Mutex<SiteState>,
    avatar_of: &A,
) -> HashMap<String, String>
where
    H: HttpGet,
    A: Fn(i64) -> Option<String>,
{
    let owners = owner_ids(rows);
    let keys = player_keys(&rows.salt, &owners);
    let have: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".png")?.to_string()))
        .collect();

    let mut out = HashMap::new();
    let mut downloads = 0;
    for owner in &owners {
        let (Some(key), Some(url)) = (keys.get(owner), avatar_of(*owner)) else {
            continue;
        };
        let wanted = avatar_slug(&rows.salt, key, &url);
        let path = dir.join(format!("{wanted}.png"));
        if path.is_file() {
            out.insert(key.clone(), wanted);
            continue;
        }
        let blocked = lock_state(state).image_blocked(&url, Instant::now());
        if !blocked && downloads < MAX_NEW_IMAGES {
            downloads += 1;
            match fetch_image(http, &url).await {
                Some(bytes) => {
                    lock_state(state).failed_images.remove(&url);
                    match write_atomic(&path, &bytes) {
                        Ok(()) => {
                            out.insert(key.clone(), wanted);
                            continue;
                        }
                        Err(e) => {
                            tracing::warn!("Website: couldn't write {}: {e}", path.display())
                        }
                    }
                }
                None => {
                    lock_state(state).failed_images.insert(url, Instant::now());
                }
            }
        }
        let prefix = format!("{key}-");
        if let Some(old) = have.iter().find(|s| s.starts_with(&prefix)) {
            out.insert(key.clone(), old.clone());
        }
    }

    let keep: HashSet<&String> = out.values().collect();
    for old in have.iter().filter(|s| !keep.contains(s)) {
        let path = dir.join(format!("{old}.png"));
        if let Err(e) = std::fs::remove_file(&path) {
            tracing::warn!("Website: couldn't delete {}: {e}", path.display());
        }
    }
    out
}

// --- where the site may live ------------------------------------------------

/// Absolute path with `.` / `..` removed lexically.
fn normalize(p: &Path) -> PathBuf {
    use std::path::Component;
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Canonical form of `p`, even if it doesn't exist yet: the deepest existing ancestor is
/// canonicalised (symlinks resolved) and the rest appended.
pub fn canonical(p: &Path) -> PathBuf {
    let norm = normalize(p);
    let mut existing = norm.as_path();
    let mut rest: Vec<&std::ffi::OsStr> = Vec::new();
    loop {
        if let Ok(c) = existing.canonicalize() {
            let mut out = c;
            for r in rest.iter().rev() {
                out.push(r);
            }
            return out;
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name);
                existing = parent;
            }
            _ => return norm,
        }
    }
}

/// Files whose presence means a folder is not a dedicated website folder.
const NOT_A_SITE: [&str; 4] = [".env", ".git", "Cargo.toml", ".wrangler-work"];

/// Why `site_dir` must not be used as the website folder, if it mustn't. It is refused when it
/// is (or contains) one of the `protected` folders (the `.env` folder, the database's folder,
/// the wrangler folder, the crate), or already holds `.env`, `*.db`, `.git`, `Cargo.toml` or
/// `.wrangler-work`. This keeps a bad `SITE_DIR` from exporting (and publishing) secrets.
pub fn site_dir_problem(site_dir: &Path, protected: &[&Path]) -> Option<String> {
    let site = canonical(site_dir);
    for p in protected {
        let pc = canonical(p);
        if pc.starts_with(&site) {
            return Some(format!(
                "SITE_DIR {} is or contains {}",
                site.display(),
                pc.display()
            ));
        }
    }
    for name in NOT_A_SITE {
        if site.join(name).exists() {
            return Some(format!(
                "SITE_DIR {} already contains {name}",
                site.display()
            ));
        }
    }
    if let Ok(entries) = std::fs::read_dir(&site) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".db") {
                return Some(format!(
                    "SITE_DIR {} already contains a database file ({name})",
                    site.display()
                ));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pob::UniqueNeed;
    use crate::sources::fake::{Canned, FakeHttp};
    use serde_json::{Value, json};

    fn no_username(_: i64) -> Option<String> {
        None
    }

    fn no_avatar(_: i64) -> Option<String> {
        None
    }

    #[tokio::test]
    async fn avatars_are_saved_replaced_and_removed() {
        let dir = std::env::temp_dir().join(format!("poe2bot-avatars-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rows = Rows {
            salt: "salt".into(),
            farms: vec![(BIG, "Breach".into())],
            ..Rows::default()
        };
        let player = player_key("salt", BIG);
        let state = Mutex::new(SiteState::default());
        let png = |b: &[u8]| Canned::Bytes(200, "image/png".into(), b.to_vec());
        let http = FakeHttp::new(vec![png(b"one"), Canned::Fail("down".into()), png(b"two")]);
        let at = |url: &'static str| move |_: i64| Some(format!("https://cdn/{BIG}/{url}"));

        let first = sync_avatars(&dir, &rows, Some(&http), &state, &at("a")).await;
        let a = first[&player].clone();
        assert!(a.starts_with(&format!("{player}-")), "{a}");
        assert!(!a.contains(&BIG.to_string()));
        assert_eq!(std::fs::read(dir.join(format!("{a}.png"))).unwrap(), b"one");

        // The new picture can't be fetched: the old one stays.
        let kept = sync_avatars(&dir, &rows, Some(&http), &state, &at("b")).await;
        assert_eq!(kept[&player], a);

        let changed = sync_avatars(&dir, &rows, Some(&http), &state, &at("c")).await;
        assert_ne!(changed[&player], a);
        assert!(!dir.join(format!("{a}.png")).exists());

        // Left the server: the picture is deleted.
        let gone = sync_avatars(&dir, &rows, Some(&http), &state, &no_avatar).await;
        assert!(gone.is_empty());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn changes_are_written_soon_and_quick_ones_together() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let mut pacer = Pacer::new(Duration::from_secs(60));
        assert!(pacer.due(at(0), 0));
        assert!(!pacer.due(at(1), 0));
        // Waits for a quiet spell after the latest change.
        assert!(!pacer.due(at(2), 1));
        assert!(!pacer.due(at(4), 2));
        assert!(!pacer.due(at(6), 2));
        assert!(pacer.due(at(7), 2));
        assert!(!pacer.due(at(11), 2));
        // Changes that never stop are still written.
        for secs in 20..35 {
            assert!(!pacer.due(at(secs), secs as i64), "{secs}");
        }
        assert!(pacer.due(at(35), 35));
        // And with no changes at all, the usual check still runs.
        assert!(!pacer.due(at(94), 35));
        assert!(pacer.due(at(95), 35));
    }

    #[test]
    fn export_interval_setting() {
        assert_eq!(export_interval(None), Duration::from_secs(60));
        assert_eq!(export_interval(Some("15")), Duration::from_secs(15));
        assert_eq!(export_interval(Some(" 20 ")), Duration::from_secs(20));
        assert_eq!(export_interval(Some("1")), Duration::from_secs(10));
        assert_eq!(export_interval(Some("99999")), Duration::from_secs(3600));
        assert_eq!(export_interval(Some("fast")), Duration::from_secs(60));
        assert_eq!(export_interval(Some("")), Duration::from_secs(60));
    }
    use std::path::PathBuf;

    const BIG: i64 = 123_456_789_012_345_678;

    fn need(owner: i64, name: &str, base: &str, slot: &str, remaining: u32, core: bool) -> Need {
        Need {
            owner_id: owner,
            name: name.into(),
            base: base.into(),
            slot: slot.into(),
            remaining,
            core,
        }
    }

    const SLIPSTRIKE: &str =
        "https://repoe-fork.github.io/poe2/Art/2DItems/Armours/BodyArmours/Basetypes/BodyDex06.png";

    fn entry(name: &str, base: &str, class: &str, slot: &str, image: &str) -> CatalogEntry {
        CatalogEntry {
            name: name.into(),
            base: base.into(),
            item_class: class.into(),
            slot: slot.into(),
            image_url: image.into(),
            wiki_url: format!("https://www.poe2wiki.net/wiki/{}", name.replace(' ', "_")),
        }
    }

    fn rows() -> Rows {
        let mut catalog = HashMap::new();
        catalog.insert(
            "headhunter".to_string(),
            entry(
                "Headhunter",
                "Heavy Belt",
                "Belt",
                "Belt",
                "https://repoe-fork.github.io/poe2/hh.png",
            ),
        );
        catalog.insert(
            "sacred flame".to_string(),
            entry("Sacred Flame", "Shrine Sceptre", "Sceptre", "Offhand", ""),
        );
        Rows {
            ladder: Vec::new(),
            ladder_changed_at: None,
            accounts: HashMap::new(),
            needs: vec![
                need(1, "Headhunter", "", "Belt", 1, false),
                need(1, "Homemade Thing", "Gold Ring", "Ring", 2, false),
                need(BIG, "headhunter", "Heavy Belt", "Belt", 1, true),
                need(BIG, "Sacred Flame", "", "Other", 1, false),
            ],
            catalog,
            roster: vec![
                roster_row(
                    BIG,
                    "Contagion Lich",
                    "Witch",
                    "Lich",
                    Some("https://pobb.in/AbC123"),
                ),
                roster_row(1, "Old build", "", "", None),
            ],
            farms: vec![
                (BIG, "Breach".into()),
                (1, "Breach".into()),
                (1, "Ritual".into()),
                (1, "Pinnacle Bosses".into()),
            ],
            found: vec![],
            showcases: vec![],
            salt: SALT.into(),
        }
    }

    const SALT: &str = "00112233445566778899aabbccddeeff";

    /// The key a test owner gets with the test salt.
    fn k(owner: i64) -> String {
        player_key(SALT, owner)
    }

    fn roster_row(owner: i64, name: &str, class: &str, asc: &str, link: Option<&str>) -> RosterRow {
        RosterRow {
            id: 0,
            playing: false,
            owner_id: owner,
            name: name.into(),
            class_name: class.into(),
            ascendancy: asc.into(),
            link: link.map(str::to_string),
            added_at: "2026-01-01T00:00:00+00:00".into(),
        }
    }

    fn names(id: i64) -> String {
        match id {
            1 => "Wanners".into(),
            BIG => "<script>alert(1)</script>".into(),
            _ => "(left server)".into(),
        }
    }

    fn snapshot(images: &Images) -> Value {
        let d = build_snapshot(
            &rows(),
            images,
            &names,
            &no_username,
            "2026-11-21T12:00:00Z",
        );
        serde_json::to_value(&d).unwrap()
    }

    fn item<'a>(v: &'a Value, name: &str) -> &'a Value {
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == name)
            .unwrap_or_else(|| panic!("no item {name}"))
    }

    #[test]
    fn slug_rules() {
        assert_eq!(slug("Kalandra's Touch"), "kalandra-s-touch");
        assert_eq!(slug("  Atziri's  Disdain!! "), "atziri-s-disdain");
        assert_eq!(slug("Vaal temple / Incursion"), "vaal-temple-incursion");
        assert_eq!(slug("Headhunter"), "headhunter");
        assert_eq!(slug("A\u{e9}b 2"), "a-b-2");
        assert_eq!(slug("!!!"), "");
    }

    #[test]
    fn found_list_in_snapshot() {
        let mut r = rows();
        r.found = vec![
            (BIG, "headhunter".into(), "2026-11-21T12:00:00+00:00".into()),
            (
                7,
                "Homemade Thing".into(),
                "2026-11-20T12:00:00+00:00".into(),
            ),
        ];
        let images = Images {
            items: HashSet::from(["headhunter".to_string()]),
            ..Images::default()
        };
        let v = serde_json::to_value(build_snapshot(
            &r,
            &images,
            &|_| "Someone".into(),
            &no_username,
            "x",
        ))
        .unwrap();
        let f = v["found"].as_array().unwrap();
        assert_eq!(f.len(), 2);
        assert_eq!(f[0]["name"], "Headhunter");
        assert_eq!(f[0]["player"], k(BIG));
        assert_eq!(f[0]["image"], "img/items/headhunter.png");
        assert_eq!(f[0]["at"], "2026-11-21T12:00:00+00:00");
        assert!(f[0]["wiki_url"].as_str().unwrap().starts_with(WIKI_PREFIX));
        assert_eq!(f[1]["image"], serde_json::Value::Null);
        // a finder with no builds still gets a name
        assert_eq!(v["players"][k(7)], "Someone");
        // found pictures are downloaded too
        assert!(wanted_images(&r).iter().any(|(s, _)| s == "headhunter"));
    }

    #[test]
    fn showcase_in_snapshot() {
        let mut r = rows();
        r.showcases = vec![
            Showcase {
                id: 3,
                owner_id: 1,
                item_text: "Item Class: Body Armours
Rarity: Rare
Woe Suit
Slipstrike Vest
--------
Item Level: 82
--------
+295(262-300) to Evasion Rating
"
                .into(),
                source: "crafted".into(),
                note: "lucky".into(),
                image_url: SLIPSTRIKE.into(),
                channel_id: 0,
                message_id: 0,
                posted_at: "2026-11-28T12:58:00+00:00".into(),
            },
            Showcase {
                id: 2,
                owner_id: 1,
                item_text: "not an item".into(),
                source: "dropped".into(),
                note: String::new(),
                image_url: "https://evil.example/x.png".into(),
                channel_id: 0,
                message_id: 0,
                posted_at: "2026-11-28T12:00:00+00:00".into(),
            },
        ];
        let slip = showcase_image_slug(SLIPSTRIKE).unwrap();
        assert_eq!(
            showcase_images(&r),
            [(slip.clone(), SLIPSTRIKE.to_string())]
        );
        let mut images = Images::default();
        let v =
            serde_json::to_value(build_snapshot(&r, &images, &names, &no_username, "t")).unwrap();
        let sc = v["showcase"].as_array().unwrap();
        assert_eq!(sc.len(), 1, "unreadable items are skipped");
        assert_eq!(sc[0]["player"], k(1));
        assert_eq!(sc[0]["slot"], "Body Armour");
        assert_eq!(sc[0]["image"], Value::Null);
        assert_eq!(sc[0]["item"]["name"], "Woe Suit");
        assert_eq!(sc[0]["item"]["rarity"], "rare");
        assert_eq!(sc[0]["item"]["mods"][0]["text"], "+295 to Evasion Rating");
        assert_eq!(sc[0]["item"]["mods"][0]["tier"], Value::Null);
        images.items.insert(slip.clone());
        let v =
            serde_json::to_value(build_snapshot(&r, &images, &names, &no_username, "t")).unwrap();
        assert_eq!(v["showcase"][0]["image"], item_image_path(&slip));
    }

    #[test]
    fn ladder_is_by_level_with_usernames_and_no_account_names() {
        let at = |rank: u32, account: &str, class: &str, level| ladder::Entry {
            rank,
            account: account.into(),
            character: format!("char{rank}"),
            class_id: class.into(),
            level,
        };
        let mut r = rows();
        r.ladder = vec![
            at(1, "Low#1", "Huntress", 80),
            at(2, "Top#2", "Monk1", 96),
            at(3, "Left#3", "NewClass9", 80),
        ];
        r.accounts = HashMap::from([("top#2".to_string(), 50), ("left#3".to_string(), 51)]);
        let usernames = |id| (id == 50).then(|| "topdog".to_string());
        let d = build_snapshot(&r, &Images::default(), &names, &usernames, "t");
        let text = serde_json::to_string(&d).unwrap();
        assert!(!text.contains("Top#2") && !text.contains("Low#1"));
        let v = serde_json::to_value(d).unwrap();
        assert_eq!(
            v["ladder"]["entries"],
            json!([
                {"player": k(50), "discord": "topdog", "character": "char2", "class": "Monk",
                 "ascendancy": "Martial Artist", "level": 96},
                {"player": "", "discord": null, "character": "char1", "class": "Huntress",
                 "ascendancy": "", "level": 80},
                {"player": "", "discord": null, "character": "char3", "class": "NewClass9",
                 "ascendancy": "", "level": 80}
            ])
        );
        // A linked player on the ladder gets a key, so their picture is fetched.
        assert!(v["players"].get(k(50)).is_some());
    }

    #[test]
    fn snapshot_shape() {
        let v = snapshot(&Images::default());
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "avatars",
                "builds",
                "classes",
                "farms",
                "found",
                "generated_at",
                "items",
                "ladder",
                "mechanics",
                "players",
                "showcase",
                "slot_order"
            ]
        );
        assert_eq!(v["generated_at"], "2026-11-21T12:00:00Z");
        assert_eq!(v["slot_order"], json!(SLOT_ORDER));
        assert_eq!(v["slot_order"][1], "Offhand");
        let hh = item(&v, "Headhunter");
        let mut ikeys: Vec<&str> = hh.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        ikeys.sort();
        assert_eq!(
            ikeys,
            [
                "base",
                "core",
                "image",
                "item_class",
                "name",
                "slot",
                "wanters",
                "wiki_url"
            ]
        );
        // sorted by name
        let order: Vec<&str> = v["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["name"].as_str().unwrap())
            .collect();
        assert_eq!(order, ["Headhunter", "Homemade Thing", "Sacred Flame"]);
        assert_eq!(v["mechanics"].as_array().unwrap().len(), MECHANICS.len());
        assert_eq!(
            v["mechanics"][7],
            json!({"name": "Vaal temple", "icon": "img/mech/vaal-temple.png"})
        );
        assert_eq!(v["classes"].as_array().unwrap().len(), 10);
        assert_eq!(v["classes"][0], json!({"name": "Ranger", "icon": null}));
    }

    #[test]
    fn core_is_aggregated_across_wanters() {
        let v = snapshot(&Images::default());
        let hh = item(&v, "Headhunter");
        assert_eq!(hh["core"], true);
        assert_eq!(
            hh["wanters"],
            json!([
                {"player": k(1), "remaining": 1, "core": false},
                {"player": k(BIG), "remaining": 1, "core": true}
            ])
        );
        assert_eq!(item(&v, "Homemade Thing")["core"], false);
        assert_eq!(item(&v, "Homemade Thing")["wanters"][0]["remaining"], 2);
    }

    #[test]
    fn catalog_wins_and_need_is_the_fallback() {
        let v = snapshot(&Images::default());
        let hh = item(&v, "Headhunter");
        assert_eq!(hh["base"], "Heavy Belt"); // need had "" for owner 1
        assert_eq!(hh["item_class"], "Belt");
        assert_eq!(hh["wiki_url"], "https://www.poe2wiki.net/wiki/Headhunter");
        // catalog slot beats the need's "Other"; empty catalog image -> null
        let sf = item(&v, "Sacred Flame");
        assert_eq!(sf["slot"], "Offhand");
        assert_eq!(sf["base"], "Shrine Sceptre");
        assert_eq!(sf["image"], Value::Null);
        // not in the catalog at all
        let hm = item(&v, "Homemade Thing");
        assert_eq!(
            (&hm["base"], &hm["slot"], &hm["item_class"]),
            (&json!("Gold Ring"), &json!("Ring"), &json!(""))
        );
        assert_eq!(hm["wiki_url"], Value::Null);
        assert_eq!(hm["image"], Value::Null);
    }

    #[test]
    fn picture_slugs_and_allowed_hosts() {
        let wiki = "https://www.poe2wiki.net/images/a/ab/Slipstrike_Vest_inventory_icon.png";
        assert_eq!(
            showcase_image_slug(wiki).as_deref(),
            Some("slipstrike-vest-inventory-icon")
        );
        let a = format!("{ART_PREFIX}Art/2DItems/Rings/Basetypes/GoldRing.png");
        let b = format!("{ART_PREFIX}Art/2DItems/Rings/Uniques/GoldRing.png");
        assert!(
            showcase_image_slug(&a)
                .unwrap()
                .starts_with("art-2ditems-rings-basetypes-goldring-")
        );
        assert_ne!(showcase_image_slug(&a), showcase_image_slug(&b));
        // paths that slug the same still get different files
        let c = format!("{ART_PREFIX}Art/A-B/C.png");
        let d = format!("{ART_PREFIX}Art/A/B-C.png");
        assert_ne!(showcase_image_slug(&c), showcase_image_slug(&d));
        assert!(picture_allowed(&a) && !picture_allowed(wiki));
        assert!(!picture_allowed("https://evil.example/Art/x.png"));
        assert!(!picture_allowed(
            "https://repoe-fork.github.io.evil.example/x.png"
        ));
    }

    #[test]
    fn only_poe2wiki_links_are_published() {
        let mut r = rows();
        for (url, kept) in [
            ("javascript:alert(1)", false),
            ("http://www.poe2wiki.net/wiki/Headhunter", false),
            ("https://www.poe2wiki.net.evil.example/wiki/x", false),
            ("https://evil.example/https://www.poe2wiki.net/", false),
            ("https://www.poe2wiki.net/wiki/Headhunter", true),
        ] {
            r.catalog.get_mut("headhunter").unwrap().wiki_url = url.into();
            let v = serde_json::to_value(build_snapshot(
                &r,
                &Images::default(),
                &names,
                &no_username,
                "t",
            ))
            .unwrap();
            let got = &item(&v, "Headhunter")["wiki_url"];
            if kept {
                assert_eq!(got, url);
            } else {
                assert_eq!(got, &Value::Null, "{url}");
            }
        }
    }

    #[test]
    fn images_only_when_downloaded() {
        let v = snapshot(&Images::default());
        assert_eq!(item(&v, "Headhunter")["image"], Value::Null);
        let images = Images {
            avatars: HashMap::new(),
            items: HashSet::from(["headhunter".to_string(), "homemade-thing".to_string()]),
            classes: HashSet::from(["Monk".to_string()]),
        };
        let v = snapshot(&images);
        assert_eq!(item(&v, "Headhunter")["image"], "img/items/headhunter.png");
        // a stray file for an item the catalog has no picture for is not used
        assert_eq!(item(&v, "Homemade Thing")["image"], Value::Null);
        let monk = v["classes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "Monk")
            .unwrap();
        assert_eq!(monk["icon"], "img/classes/monk.png");
        assert_eq!(
            wanted_images(&rows()),
            vec![(
                "headhunter".to_string(),
                "https://repoe-fork.github.io/poe2/hh.png".to_string()
            )]
        );
    }

    fn is_key(s: &str) -> bool {
        s.len() == 11
            && s.starts_with('p')
            && s[1..]
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    }

    #[test]
    fn player_keys_are_stable_salted_and_well_formed() {
        let a = player_key(SALT, 1);
        assert!(is_key(&a), "{a}");
        assert!(is_key(&player_key(SALT, BIG)));
        assert!(is_key(&player_key("", -5)));
        // stable for the same salt and id
        assert_eq!(a, player_key(SALT, 1));
        // different ids and different salts give different keys
        assert_ne!(a, player_key(SALT, 2));
        assert_ne!(a, player_key("ffeeddccbbaa99887766554433221100", 1));
        // exactly sha256(salt || decimal id), first 10 hex chars
        let digest = Sha256::digest(format!("{SALT}{BIG}").as_bytes());
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(player_key(SALT, BIG), format!("p{}", &hex[..10]));
        assert!(!is_key("p0") && !is_key("p0123456789g"));
        // keys don't depend on who else is in the snapshot
        let one = player_keys(SALT, &BTreeSet::from([BIG]));
        let two = player_keys(SALT, &BTreeSet::from([1, BIG]));
        assert_eq!(one[&BIG], two[&BIG]);
    }

    #[test]
    fn new_salts_are_random_hex() {
        let a = new_salt().unwrap();
        let b = new_salt().unwrap();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn salt_is_created_once_and_kept() {
        let dir = TmpDir::new("salt");
        let path = dir.0.join("salt.db");
        let path = path.to_string_lossy();
        let db = Database::open(&path).unwrap();
        assert_eq!(db.get_setting(SALT_KEY).unwrap(), None);
        let salt = key_salt(&db).unwrap();
        assert_eq!(salt.len(), 32);
        assert_eq!(key_salt(&db).unwrap(), salt);
        drop(db);
        let db = Database::open(&path).unwrap();
        assert_eq!(key_salt(&db).unwrap(), salt);
        assert_eq!(Rows::load(&db).unwrap().salt, salt);
    }

    #[test]
    fn rows_debug_hides_the_salt() {
        let text = format!("{:?}", rows());
        assert!(!text.contains(SALT), "{text}");
        assert!(text.contains("<redacted>") && text.contains("Contagion Lich"));
    }

    #[test]
    fn players_get_opaque_keys() {
        let v = snapshot(&Images::default());
        let mut players = serde_json::Map::new();
        players.insert(k(1), json!("Wanners"));
        players.insert(k(BIG), json!("<script>alert(1)</script>"));
        assert_eq!(v["players"], Value::Object(players));
        assert!(v["players"].as_object().unwrap().keys().all(|p| is_key(p)));
        assert_eq!(
            v["builds"],
            json!([
                {"player": k(BIG), "name": "Contagion Lich", "class": "Witch", "ascendancy": "Lich",
                 "link": "https://pobb.in/AbC123", "added": "2026-01-01T00:00:00+00:00", "playing": false},
                {"player": k(1), "name": "Old build", "class": "", "ascendancy": "", "link": null,
                 "added": "2026-01-01T00:00:00+00:00", "playing": false}
            ])
        );
    }

    #[test]
    fn only_allowlisted_build_links_are_published() {
        for (link, want) in [
            ("https://pobb.in/AbC123", Some("https://pobb.in/AbC123")),
            (
                "https://poe.ninja/poe2/pob/x1",
                Some("https://poe.ninja/poe2/pob/x1"),
            ),
            (
                "https://www.poe.ninja/poe2/pob/x1",
                Some("https://www.poe.ninja/poe2/pob/x1"),
            ),
            ("https://pastebin.com/Zz9", Some("https://pastebin.com/Zz9")),
            (
                "https://maxroll.gg/poe2/planner/a",
                Some("https://maxroll.gg/poe2/planner/a"),
            ),
            (
                "https://www.maxroll.gg/poe2/planner/a",
                Some("https://www.maxroll.gg/poe2/planner/a"),
            ),
            ("javascript:alert(1)", None),
            ("JAVASCRIPT://pobb.in/%0aalert(1)", None),
            ("http://pobb.in/AbC123", None),
            ("https://pobb.in.evil.example/AbC", None),
            ("https://evilpobb.in/AbC", None),
            ("https://www.pobb.in/AbC", None),
            ("https://evil.example/https://pobb.in/", None),
            ("https://user:pw@pobb.in/AbC", None),
            ("https://pobb.in@evil.example/AbC", None),
            ("https://pobb.in:443/AbC", None),
            ("https://pobb.in:8080/AbC", None),
            ("https://pobb.in\\@evil.example/", None),
            ("data:text/html,hi", None),
            ("", None),
        ] {
            let mut r = rows();
            r.roster[0].link = Some(link.to_string());
            let v = serde_json::to_value(build_snapshot(
                &r,
                &Images::default(),
                &names,
                &no_username,
                "t",
            ))
            .unwrap();
            assert_eq!(v["builds"][0]["link"], json!(want), "{link}");
        }
    }

    /// No run of 17+ digits (a Discord snowflake) anywhere in data.json.
    fn has_snowflake(s: &str) -> bool {
        let mut run = 0;
        for c in s.chars() {
            run = if c.is_ascii_digit() { run + 1 } else { 0 };
            if run >= 17 {
                return true;
            }
        }
        false
    }

    #[test]
    fn data_json_has_no_discord_ids() {
        let d = build_snapshot(
            &rows(),
            &Images::default(),
            &names,
            &no_username,
            "2026-11-21T12:00:00Z",
        );
        let text = serde_json::to_string_pretty(&d).unwrap();
        assert!(!has_snowflake(&text), "{text}");
        assert!(!text.contains(&BIG.to_string()));
        assert!(has_snowflake(&format!("x{BIG}x"))); // the checker itself works
        // a farmer of a retired mechanic gets no key
        let mut r = rows();
        r.farms.push((999, "Pinnacle Bosses".into()));
        let v = serde_json::to_value(build_snapshot(
            &r,
            &Images::default(),
            &names,
            &no_username,
            "t",
        ))
        .unwrap();
        assert_eq!(v["players"].as_object().unwrap().len(), 2);
    }

    #[test]
    fn farms_list_every_mechanic() {
        let v = snapshot(&Images::default());
        let farms = v["farms"].as_object().unwrap();
        assert_eq!(farms.len(), MECHANICS.len());
        assert_eq!(farms["Breach"], json!([k(1), k(BIG)]));
        assert_eq!(farms["Ritual"], json!([k(1)]));
        assert_eq!(farms["Delirium"], json!([]));
        assert!(!farms.contains_key("Pinnacle Bosses"));
    }

    #[test]
    fn hash_ignores_generated_at() {
        let r = rows();
        let i = Images::default();
        let a = build_snapshot(&r, &i, &names, &no_username, "2026-01-01T00:00:00Z");
        let b = build_snapshot(&r, &i, &names, &no_username, "2026-12-31T23:59:59Z");
        assert_ne!(a, b);
        assert_eq!(content_hash(&a), content_hash(&b));
        let mut r2 = rows();
        r2.needs[0].remaining = 3;
        let c = build_snapshot(&r2, &i, &names, &no_username, "2026-01-01T00:00:00Z");
        assert_ne!(content_hash(&a), content_hash(&c));
        let d = build_snapshot(&r, &i, &|_| "Someone".to_string(), &no_username, "x");
        assert_ne!(content_hash(&a), content_hash(&d));
    }

    // Only what must be true of the files that get uploaded. What the page does with the data is
    // tested beside it, in site/app (npm test).
    #[test]
    fn index_html_is_the_real_page() {
        assert!(INDEX_HTML.contains("Fat Ark League Board"));
        assert!(APP_JS.contains("poe2wiki.net"));
        // one script and one stylesheet, both our own files
        assert_eq!(INDEX_HTML.matches("<script").count(), 1);
        assert!(
            INDEX_HTML.contains("<script type=\"module\" crossorigin src=\"./app.js\"></script>")
        );
        assert!(INDEX_HTML.contains("href=\"./app.css\""));
        // no inline event handlers or script links, so script-src 'self' is enough
        let page = INDEX_HTML.to_lowercase();
        for h in [
            "onclick=",
            "onerror=",
            "onload=",
            "onmouseover=",
            "javascript:",
        ] {
            assert!(!page.contains(h), "index.html has {h:?}");
        }
        assert!(INDEX_HTML.contains("script-src 'self';"));
        assert!(!INDEX_HTML.contains("script-src 'unsafe-inline'"));
        assert!(!INDEX_HTML.contains("'unsafe-eval'"));
        // _headers: CSP + nosniff + referrer for everything, no-cache for data.json
        // (line endings may be CRLF after a Windows checkout)
        let headers = HEADERS.replace("\r\n", "\n");
        assert!(headers.starts_with("/*\n"));
        for h in [
            "Content-Security-Policy: default-src 'self'; script-src 'self';",
            "font-src 'self'",
            "frame-ancestors 'none'",
            "X-Content-Type-Options: nosniff",
            "Referrer-Policy: no-referrer",
            "/data.json\n  Cache-Control: no-cache",
        ] {
            assert!(headers.contains(h), "_headers lacks {h:?}");
        }
        for gone in [
            "Sample data",
            "Minion Army Spirit Walker",
            "Mock-up with made-up players",
            "const WANTS",
            "const BUILDS",
            "const ME",
            "Kalandra's Touch",
        ] {
            assert!(!INDEX_HTML.contains(gone), "index.html still has {gone:?}");
            assert!(!APP_JS.contains(gone), "app.js still has {gone:?}");
            assert!(!APP_CSS.contains(gone), "app.css still has {gone:?}");
        }
    }

    // --- export to a real folder ----------------------------------------------

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "poe2bot-site-{tag}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            TmpDir(p)
        }
    }
    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake";

    fn png() -> Canned {
        Canned::Bytes(200, "image/png".into(), PNG.to_vec())
    }

    fn unique(n: usize, tag: &str) -> CatalogEntry {
        entry(
            &format!("Unique {n:02}"),
            "Ring",
            "Ring",
            "Ring",
            &format!("https://repoe-fork.github.io/poe2/{tag}/{n}.png"),
        )
    }

    fn db_with(entries: &[CatalogEntry]) -> Mutex<Database> {
        let db = Database::open(":memory:").unwrap();
        db.replace_catalog(entries).unwrap();
        let uniques: Vec<UniqueNeed> = entries
            .iter()
            .map(|e| UniqueNeed {
                name: e.name.clone(),
                base: e.base.clone(),
                slot: e.slot.clone(),
                count: 1,
            })
            .collect();
        db.upsert_build(7, "Ice Strike", "pob", &uniques, "Monk", "Invoker")
            .unwrap();
        Mutex::new(db)
    }

    #[tokio::test]
    async fn export_writes_files_caps_downloads_and_skips_unchanged() {
        let site = TmpDir::new("export");
        let classes = TmpDir::new("export-classes");
        std::fs::write(classes.0.join("monk.png"), PNG).unwrap();
        let entries: Vec<CatalogEntry> = (0..12).map(|n| unique(n, "cap")).collect();
        let db = db_with(&entries);
        let state = Mutex::new(SiteState::default());
        let name = |_: i64| "Jess".to_string();

        // first pass: only MAX_NEW_IMAGES downloads (a 13th canned call would panic)
        let http = FakeHttp::new((0..MAX_NEW_IMAGES).map(|_| png()).collect());
        let wrote = export_site(
            &site.0,
            &db,
            Some(&http),
            &classes.0,
            &state,
            name,
            no_avatar,
            no_username,
        )
        .await
        .unwrap();
        assert!(wrote);
        assert_eq!(*http.calls.lock().unwrap(), MAX_NEW_IMAGES);
        assert_eq!(
            std::fs::read_to_string(site.0.join("index.html")).unwrap(),
            INDEX_HTML
        );
        let v: Value =
            serde_json::from_slice(&std::fs::read(site.0.join("data.json")).unwrap()).unwrap();
        let with_image = v["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| i["image"].is_string())
            .count();
        assert_eq!(with_image, MAX_NEW_IMAGES);
        // the salt was created in the database, and the key is the stable salted one
        let salt = lock_db(&db).get_setting(SALT_KEY).unwrap().unwrap();
        assert_eq!(salt.len(), 32);
        let mut players = serde_json::Map::new();
        players.insert(player_key(&salt, 7), json!("Jess"));
        assert_eq!(v["players"], Value::Object(players));
        let json_text = std::fs::read_to_string(site.0.join("data.json")).unwrap();
        assert!(
            !json_text.contains(&salt),
            "the salt must never be exported"
        );
        assert!(!has_snowflake(&json_text));
        assert_eq!(
            std::fs::read_to_string(site.0.join("app.js")).unwrap(),
            APP_JS
        );
        assert_eq!(
            std::fs::read_to_string(site.0.join("app.css")).unwrap(),
            APP_CSS
        );
        assert_eq!(
            std::fs::read_to_string(site.0.join("_headers")).unwrap(),
            HEADERS
        );
        assert_eq!(
            std::fs::read(site.0.join("img/items/unique-00.png")).unwrap(),
            PNG
        );
        assert!(site.0.join("img/mech/breach.png").is_file());
        assert_eq!(
            std::fs::read(site.0.join("img/mech/vaal-temple.png")).unwrap(),
            ICON_FILES[7].1
        );
        assert_eq!(
            std::fs::read(site.0.join("img/classes/monk.png")).unwrap(),
            PNG
        );
        let monk = v["classes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == "Monk")
            .unwrap();
        assert_eq!(monk["icon"], "img/classes/monk.png");
        // no temp files left behind
        assert!(
            std::fs::read_dir(&site.0).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp"))
        );

        // second pass fetches the last two; the snapshot changed (two more images)
        let http = FakeHttp::new(vec![png(), png()]);
        assert!(
            export_site(
                &site.0,
                &db,
                Some(&http),
                &classes.0,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
        // third pass: nothing new -> nothing written, no downloads
        let http = FakeHttp::new(vec![]);
        assert!(
            !export_site(
                &site.0,
                &db,
                Some(&http),
                &classes.0,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
        // a missing file forces a rewrite even if the data is the same
        std::fs::remove_file(site.0.join("data.json")).unwrap();
        assert!(
            export_site(
                &site.0,
                &db,
                Some(&http),
                &classes.0,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
        // a data change is written
        lock_db(&db).set_farms(7, &["Breach".to_string()]).unwrap();
        assert!(
            export_site(
                &site.0,
                &db,
                Some(&http),
                &classes.0,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
        let v: Value =
            serde_json::from_slice(&std::fs::read(site.0.join("data.json")).unwrap()).unwrap();
        assert_eq!(v["farms"]["Breach"], json!([player_key(&salt, 7)]));
        // a missing app.js forces a rewrite too
        std::fs::remove_file(site.0.join("app.js")).unwrap();
        assert!(
            export_site(
                &site.0,
                &db,
                Some(&http),
                &classes.0,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
        assert!(site.0.join("app.js").is_file());
    }

    #[test]
    fn failed_images_are_retried_after_an_hour() {
        let mut st = SiteState::default();
        let now = Instant::now();
        assert!(!st.image_blocked("u", now));
        st.failed_images.insert("u".into(), now);
        assert!(st.image_blocked("u", now));
        assert!(st.image_blocked("u", now + Duration::from_secs(59 * 60)));
        assert!(!st.image_blocked("u", now + IMAGE_RETRY_AFTER));
        assert!(!st.image_blocked("other", now));
    }

    #[test]
    fn site_dir_guard() {
        let root = TmpDir::new("guard");
        let env_dir = root.0.join("bot");
        let crate_dir = env_dir.join("rust");
        let wrangler = env_dir.join(".wrangler-work");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let protected: [&Path; 3] = [&env_dir, &crate_dir, &wrangler];
        // the default, a fresh folder next to .env, is fine (even before it exists)
        assert_eq!(site_dir_problem(&env_dir.join("site"), &protected), None);
        // the .env folder itself, a parent of it, or "." tricks are refused
        assert!(site_dir_problem(&env_dir, &protected).is_some());
        assert!(site_dir_problem(&root.0, &protected).is_some());
        assert!(site_dir_problem(&env_dir.join("site").join(".."), &protected).is_some());
        assert!(site_dir_problem(&env_dir.join("x").join("..").join("."), &protected).is_some());
        // the wrangler folder (or inside the crate's parent chain)
        assert!(site_dir_problem(&wrangler, &protected).is_some());
        assert!(site_dir_problem(&crate_dir, &protected).is_some());
        // a folder that already holds secrets / a repo / a database
        for bad in [".env", "Cargo.toml", "poe2bot.DB"] {
            let d = root.0.join(format!("other-{}", bad.replace('.', "_")));
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(bad), "x").unwrap();
            assert!(site_dir_problem(&d, &protected).is_some(), "{bad}");
        }
        let d = root.0.join("has-git");
        std::fs::create_dir_all(d.join(".git")).unwrap();
        assert!(site_dir_problem(&d, &protected).is_some());
        // a normal existing site folder with our files is fine
        let ok = root.0.join("ok-site");
        std::fs::create_dir_all(ok.join("img")).unwrap();
        std::fs::write(ok.join("data.json"), "{}").unwrap();
        assert_eq!(site_dir_problem(&ok, &protected), None);
    }

    #[tokio::test]
    async fn failed_downloads_are_not_retried_right_away() {
        let site = TmpDir::new("failed");
        let db = db_with(&[unique(1, "failed")]);
        let state = Mutex::new(SiteState::default());
        let http = FakeHttp::new(vec![Canned::Bytes(404, "text/html".into(), vec![])]);
        let no_classes = PathBuf::from("definitely/not/a/real/dir");
        let name = |_: i64| "Jess".to_string();
        assert!(
            export_site(
                &site.0,
                &db,
                Some(&http),
                &no_classes,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
        let v: Value =
            serde_json::from_slice(&std::fs::read(site.0.join("data.json")).unwrap()).unwrap();
        assert_eq!(v["items"][0]["image"], Value::Null);
        // the empty FakeHttp would panic if the bot tried again
        let http = FakeHttp::new(vec![]);
        assert!(
            !export_site(
                &site.0,
                &db,
                Some(&http),
                &no_classes,
                &state,
                name,
                no_avatar,
                no_username
            )
            .await
            .unwrap()
        );
    }
}
