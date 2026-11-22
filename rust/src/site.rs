//! Static website export: the bot keeps a folder (`SITE_DIR`, default `site/` next to `.env`)
//! up to date with `index.html`, `data.json` and pictures. Any plain static file server can
//! serve it; `publish.rs` can also upload it to Cloudflare Pages.
//!
//! Folder layout:
//! ```text
//! index.html            the page (embedded in the binary from rust/site/index.html)
//! app.js                its script (embedded, from rust/site/app.js)
//! _headers              security headers for Cloudflare Pages (embedded, rust/site/_headers)
//! data.json             the snapshot below
//! img/items/<slug>.png  unique pictures, downloaded from the wiki a few per pass
//! img/mech/<slug>.png   mechanic icons (embedded in the binary)
//! img/classes/<slug>.png class icons (copied from the class icon folder, when present)
//! ```
//!
//! `data.json` shape (stable; the page reads exactly this):
//! ```text
//! {
//!   "generated_at": "<RFC3339 UTC>",
//!   "slot_order": ["Weapon", "Offhand", ...],          // pob::SLOT_ORDER
//!   "players": {"<key>": "<display name>"},             // "(left server)" if unknown
//!   "items": [{
//!     "name": str, "base": str, "item_class": str, "slot": str,
//!     "image": "img/items/<slug>.png" | null,           // null until downloaded
//!     "wiki_url": "https://www.poe2wiki.net/..." | null,
//!     "core": bool,                                     // any wanter marked it build-enabling
//!     "wanters": [{"player": "<key>", "remaining": n, "core": bool}]
//!   }],
//!   "builds": [{"player": "<key>", "name": str, "class": str, "ascendancy": str}],
//!   "classes": [{"name": str, "icon": "img/classes/<slug>.png" | null}],
//!   "mechanics": [{"name": str, "icon": "img/mech/<slug>.png"}],
//!   "farms": {"<mechanic>": ["<key>", ...]}             // every mechanic, maybe empty
//! }
//! ```
//! Player keys are opaque ("p0", "p1", ...: the snapshot's distinct Discord ids, sorted, then
//! numbered) so the public site never exposes Discord user ids.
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
use crate::classes::CLASSES;
use crate::db::{Database, Need, key};
use crate::icons::{ICON_FILES, class_icon_files};
use crate::mechanics::MECHANICS;
use crate::pob::SLOT_ORDER;
use crate::sources::{HttpGet, fetch_image};
use crate::state::{Error, lock_db};

/// The page, written into the site folder on every export.
pub const INDEX_HTML: &str = include_str!("../site/index.html");
/// The page's script (a separate file so the CSP can be `script-src 'self'`).
pub const APP_JS: &str = include_str!("../site/app.js");
/// Security headers, read by Cloudflare Pages.
pub const HEADERS: &str = include_str!("../site/_headers");
/// Only wiki links starting with this are published.
pub const WIKI_PREFIX: &str = "https://www.poe2wiki.net/";
/// A picture that failed to download is retried after this long.
pub const IMAGE_RETRY_AFTER: Duration = Duration::from_secs(60 * 60);
/// How often the snapshot is rebuilt (files are only rewritten when it changed).
pub const EXPORT_EVERY: Duration = Duration::from_secs(60);
/// The first export runs this long after startup.
pub const FIRST_EXPORT_AFTER: Duration = Duration::from_secs(10);
/// At most this many unique pictures are downloaded per pass, so a fresh install doesn't
/// hammer the wiki.
pub const MAX_NEW_IMAGES: usize = 10;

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
    pub items: Vec<SiteItem>,
    pub builds: Vec<SiteBuild>,
    pub classes: Vec<SiteClass>,
    pub mechanics: Vec<SiteMechanic>,
    pub farms: BTreeMap<String, Vec<String>>,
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
#[derive(Debug, Clone, Default)]
pub struct Rows {
    pub needs: Vec<Need>,
    /// `db::key(name)` -> catalog entry, for the uniques in `needs` that are in the catalog.
    pub catalog: HashMap<String, CatalogEntry>,
    /// (owner, build name, class, ascendancy), wishlists excluded.
    pub roster: Vec<(i64, String, String, String)>,
    /// (owner, mechanic).
    pub farms: Vec<(i64, String)>,
}

impl Rows {
    pub fn load(db: &Database) -> rusqlite::Result<Self> {
        let needs = db.remaining_needs()?;
        let mut catalog = HashMap::new();
        for n in &needs {
            let k = key(&n.name);
            if catalog.contains_key(&k) {
                continue;
            }
            if let Some(e) = db.catalog_get(&n.name)? {
                catalog.insert(k, e);
            }
        }
        Ok(Self {
            needs,
            catalog,
            roster: db.roster()?,
            farms: db.all_farms()?,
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
        let Some(url) = g.entry.and_then(|e| non_empty(&e.image_url)) else {
            continue;
        };
        let s = slug(&display_name(&g));
        if !s.is_empty() && seen.insert(s.clone()) {
            out.push((s, url.to_string()));
        }
    }
    out
}

/// Build the snapshot. Pure: everything comes from the arguments.
pub fn build_snapshot(
    rows: &Rows,
    images: &Images,
    name_of: &dyn Fn(i64) -> String,
    generated_at: &str,
) -> SiteData {
    // Opaque player keys: every Discord id in the snapshot, sorted, numbered p0, p1, ...
    let owners: BTreeSet<i64> = rows
        .needs
        .iter()
        .map(|n| n.owner_id)
        .chain(rows.roster.iter().map(|r| r.0))
        .chain(
            rows.farms
                .iter()
                .filter(|(_, m)| MECHANICS.contains(&m.as_str()))
                .map(|f| f.0),
        )
        .collect();
    let keys: HashMap<i64, String> = owners
        .iter()
        .enumerate()
        .map(|(i, owner)| (*owner, format!("p{i}")))
        .collect();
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
        .map(|(owner, name, class, asc)| SiteBuild {
            player: id(*owner),
            name: name.clone(),
            class: class.clone(),
            ascendancy: asc.clone(),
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

    let players: BTreeMap<String, String> = owners.iter().map(|p| (id(*p), name_of(*p))).collect();

    SiteData {
        generated_at: generated_at.to_string(),
        slot_order: SLOT_ORDER.iter().map(|s| s.to_string()).collect(),
        players,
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
pub async fn export_site<H, F>(
    site_dir: &Path,
    db: &Mutex<Database>,
    http: Option<&H>,
    class_dir: &Path,
    state: &Mutex<SiteState>,
    name_of: F,
) -> Result<bool, Error>
where
    H: HttpGet,
    F: Fn(i64) -> String,
{
    // Sync: read everything from the database, then release the lock before any await.
    let rows = {
        let guard = lock_db(db);
        Rows::load(&guard)?
    };

    let items_dir = site_dir.join("img").join("items");
    let mech_dir = site_dir.join("img").join("mech");
    let classes_dir = site_dir.join("img").join("classes");
    for d in [&items_dir, &mech_dir, &classes_dir] {
        std::fs::create_dir_all(d)?;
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
        for (s, url) in wanted_images(&rows) {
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

    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let snapshot = build_snapshot(&rows, &images, &name_of, &now);
    let hash = content_hash(&snapshot);
    let data_path = site_dir.join("data.json");
    let pages = [
        (site_dir.join("index.html"), INDEX_HTML),
        (site_dir.join("app.js"), APP_JS),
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
                "https://img/hh.png",
            ),
        );
        catalog.insert(
            "sacred flame".to_string(),
            entry("Sacred Flame", "Shrine Sceptre", "Sceptre", "Offhand", ""),
        );
        Rows {
            needs: vec![
                need(1, "Headhunter", "", "Belt", 1, false),
                need(1, "Homemade Thing", "Gold Ring", "Ring", 2, false),
                need(BIG, "headhunter", "Heavy Belt", "Belt", 1, true),
                need(BIG, "Sacred Flame", "", "Other", 1, false),
            ],
            catalog,
            roster: vec![
                (BIG, "Contagion Lich".into(), "Witch".into(), "Lich".into()),
                (1, "Old build".into(), "".into(), "".into()),
            ],
            farms: vec![
                (BIG, "Breach".into()),
                (1, "Breach".into()),
                (1, "Ritual".into()),
                (1, "Pinnacle Bosses".into()),
            ],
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
        let d = build_snapshot(&rows(), images, &names, "2026-11-21T12:00:00Z");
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
    fn snapshot_shape() {
        let v = snapshot(&Images::default());
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "builds",
                "classes",
                "farms",
                "generated_at",
                "items",
                "mechanics",
                "players",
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
            v["mechanics"][8],
            json!({"name": "Vaal temple / Incursion", "icon": "img/mech/vaal-temple-incursion.png"})
        );
        assert_eq!(v["classes"].as_array().unwrap().len(), 8);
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
                {"player": "p0", "remaining": 1, "core": false},
                {"player": "p1", "remaining": 1, "core": true}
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
            let v =
                serde_json::to_value(build_snapshot(&r, &Images::default(), &names, "t")).unwrap();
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
            vec![("headhunter".to_string(), "https://img/hh.png".to_string())]
        );
    }

    #[test]
    fn players_get_opaque_keys() {
        let v = snapshot(&Images::default());
        // sorted Discord ids -> p0, p1, ...
        assert_eq!(
            v["players"],
            json!({"p0": "Wanners", "p1": "<script>alert(1)</script>"})
        );
        assert_eq!(
            v["builds"],
            json!([
                {"player": "p1", "name": "Contagion Lich", "class": "Witch", "ascendancy": "Lich"},
                {"player": "p0", "name": "Old build", "class": "", "ascendancy": ""}
            ])
        );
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
        let d = build_snapshot(&rows(), &Images::default(), &names, "2026-11-21T12:00:00Z");
        let text = serde_json::to_string_pretty(&d).unwrap();
        assert!(!has_snowflake(&text), "{text}");
        assert!(!text.contains(&BIG.to_string()));
        assert!(has_snowflake(&format!("x{BIG}x"))); // the checker itself works
        // a farmer of a retired mechanic gets no key
        let mut r = rows();
        r.farms.push((999, "Pinnacle Bosses".into()));
        let v = serde_json::to_value(build_snapshot(&r, &Images::default(), &names, "t")).unwrap();
        assert_eq!(v["players"].as_object().unwrap().len(), 2);
    }

    #[test]
    fn farms_list_every_mechanic() {
        let v = snapshot(&Images::default());
        let farms = v["farms"].as_object().unwrap();
        assert_eq!(farms.len(), MECHANICS.len());
        assert_eq!(farms["Breach"], json!(["p0", "p1"]));
        assert_eq!(farms["Ritual"], json!(["p0"]));
        assert_eq!(farms["Delirium"], json!([]));
        assert!(!farms.contains_key("Pinnacle Bosses"));
    }

    #[test]
    fn hash_ignores_generated_at() {
        let r = rows();
        let i = Images::default();
        let a = build_snapshot(&r, &i, &names, "2026-01-01T00:00:00Z");
        let b = build_snapshot(&r, &i, &names, "2026-12-31T23:59:59Z");
        assert_ne!(a, b);
        assert_eq!(content_hash(&a), content_hash(&b));
        let mut r2 = rows();
        r2.needs[0].remaining = 3;
        let c = build_snapshot(&r2, &i, &names, "2026-01-01T00:00:00Z");
        assert_ne!(content_hash(&a), content_hash(&c));
        let d = build_snapshot(&r, &i, &|_| "Someone".to_string(), "x");
        assert_ne!(content_hash(&a), content_hash(&d));
    }

    #[test]
    fn index_html_is_the_real_page() {
        assert!(APP_JS.contains("fetch(\"data.json\""));
        assert!(INDEX_HTML.contains("<script src=\"app.js\"></script>"));
        assert!(INDEX_HTML.contains("Fat Ark League Board"));
        assert!(INDEX_HTML.contains("poe2wiki.net"));
        // no inline script and no inline event handlers, so script-src 'self' is enough
        assert_eq!(INDEX_HTML.matches("<script").count(), 1);
        assert!(!INDEX_HTML.contains(" onclick=") && !INDEX_HTML.contains(" onerror="));
        assert!(INDEX_HTML.contains("script-src 'self'"));
        assert!(!INDEX_HTML.contains("script-src 'unsafe-inline'"));
        assert!(APP_JS.contains("x.hostname === WIKI_HOST"));
        // _headers: CSP + nosniff + referrer for everything, no-cache for data.json
        // (line endings may be CRLF after a Windows checkout)
        let headers = HEADERS.replace("\r\n", "\n");
        assert!(headers.starts_with("/*\n"));
        for h in [
            "Content-Security-Policy: default-src 'self'; script-src 'self';",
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
            &format!("https://img/{tag}/{n}.png"),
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
        let wrote = export_site(&site.0, &db, Some(&http), &classes.0, &state, name)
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
        assert_eq!(v["players"], json!({"p0": "Jess"}));
        assert_eq!(
            std::fs::read_to_string(site.0.join("app.js")).unwrap(),
            APP_JS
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
            std::fs::read(site.0.join("img/mech/vaal-temple-incursion.png")).unwrap(),
            ICON_FILES[8].1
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
            export_site(&site.0, &db, Some(&http), &classes.0, &state, name)
                .await
                .unwrap()
        );
        // third pass: nothing new -> nothing written, no downloads
        let http = FakeHttp::new(vec![]);
        assert!(
            !export_site(&site.0, &db, Some(&http), &classes.0, &state, name)
                .await
                .unwrap()
        );
        // a missing file forces a rewrite even if the data is the same
        std::fs::remove_file(site.0.join("data.json")).unwrap();
        assert!(
            export_site(&site.0, &db, Some(&http), &classes.0, &state, name)
                .await
                .unwrap()
        );
        // a data change is written
        lock_db(&db).set_farms(7, &["Breach".to_string()]).unwrap();
        assert!(
            export_site(&site.0, &db, Some(&http), &classes.0, &state, name)
                .await
                .unwrap()
        );
        let v: Value =
            serde_json::from_slice(&std::fs::read(site.0.join("data.json")).unwrap()).unwrap();
        assert_eq!(v["farms"]["Breach"], json!(["p0"]));
        // a missing app.js forces a rewrite too
        std::fs::remove_file(site.0.join("app.js")).unwrap();
        assert!(
            export_site(&site.0, &db, Some(&http), &classes.0, &state, name)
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
            export_site(&site.0, &db, Some(&http), &no_classes, &state, name)
                .await
                .unwrap()
        );
        let v: Value =
            serde_json::from_slice(&std::fs::read(site.0.join("data.json")).unwrap()).unwrap();
        assert_eq!(v["items"][0]["image"], Value::Null);
        // the empty FakeHttp would panic if the bot tried again
        let http = FakeHttp::new(vec![]);
        assert!(
            !export_site(&site.0, &db, Some(&http), &no_classes, &state, name)
                .await
                .unwrap()
        );
    }
}
