//! Game icons for farming mechanics (and classes), uploaded to the bot itself as application
//! emojis, so they use none of the server's emoji slots.
//!
//! Mechanic images come from the PoE2 wiki (poe2wiki.net) and are embedded from
//! `assets/mechanics/`. Class icons are optional PNGs named `<class>.png`, read at runtime from
//! `<exe>/assets/classes`, `<cwd>/poe2bot/assets/classes` (the Python bot's folder) or
//! `<cwd>/assets/classes`, in that order. If the bot can't upload them, the plain emojis in
//! `mechanics::ICONS` are used instead.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use base64::Engine;
use serenity::all::{EmojiId, GuildId, Http};
use sha2::{Digest, Sha256};

use crate::classes::{self, CLASSES};
use crate::db::Database;
use crate::list_service::{DiscordError, classify};
use crate::mechanics;
use crate::state::{Error, lock_db};

pub const PREFIX: &str = "poe2_";
pub const FINGERPRINT_KEY: &str = "icons_fingerprint";
/// Class icon folder next to the executable or in the working directory.
pub const CLASS_ASSETS: &str = "assets/classes";
/// Class icon folder shared with the Python bot (relative to the repo root).
pub const SHARED_CLASS_ASSETS: &str = "poe2bot/assets/classes";

/// Pick the class-icon folder: `<exe_dir>/assets/classes`, else `<cwd>/poe2bot/assets/classes`
/// (shared with the Python bot), else `<cwd>/assets/classes` (which may not exist; then no class
/// icons are used).
pub fn pick_class_dir(exe_dir: Option<&Path>, cwd: &Path) -> PathBuf {
    let candidates = [
        exe_dir.map(|d| d.join(CLASS_ASSETS)),
        Some(cwd.join(SHARED_CLASS_ASSETS)),
    ];
    for dir in candidates.into_iter().flatten() {
        if dir.is_dir() {
            return dir;
        }
    }
    cwd.join(CLASS_ASSETS)
}

/// The class-icon folder for this process, resolved (and logged) once.
pub fn class_assets_dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let exe = std::env::current_exe().ok();
        let exe_dir = exe.as_deref().and_then(Path::parent);
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let dir = pick_class_dir(exe_dir, &cwd);
        if dir.is_dir() {
            tracing::info!("Class icons folder: {}", dir.display());
        } else {
            tracing::info!(
                "Class icons folder {} is missing; classes show no icon",
                dir.display()
            );
        }
        dir
    })
}

const REPLACE_PROBLEM: &str = "Discord wouldn't let the bot replace its icons.";
const UPLOAD_PROBLEM: &str = "Discord wouldn't let the bot upload its icons.";
const CLEANUP_PROBLEM: &str = "Couldn't remove the old icons from the server. Give the bot the \
     **Manage Expressions** permission, or delete the `poe2_` emojis by hand.";

pub const ICON_FILES: [(&str, &[u8]); 8] = [
    ("Breach", include_bytes!("../assets/mechanics/breach.png")),
    (
        "Delirium",
        include_bytes!("../assets/mechanics/delirium.png"),
    ),
    ("Ritual", include_bytes!("../assets/mechanics/ritual.png")),
    (
        "Expedition",
        include_bytes!("../assets/mechanics/expedition.png"),
    ),
    ("Abyss", include_bytes!("../assets/mechanics/abyss.png")),
    (
        "Trial of the Sekhemas",
        include_bytes!("../assets/mechanics/sekhemas.png"),
    ),
    (
        "Trial of Chaos",
        include_bytes!("../assets/mechanics/chaos.png"),
    ),
    (
        "Vaal temple",
        include_bytes!("../assets/mechanics/vaal.png"),
    ),
];

/// Python's `re.sub(r"[^a-z0-9]+", "_", s.lower()).strip("_")`.
fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in s.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            if gap && !out.is_empty() {
                out.push('_');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    out
}

fn cap32(mut s: String) -> String {
    s.truncate(32); // always ASCII
    s
}

pub fn emoji_name(mechanic: &str) -> String {
    cap32(format!("{PREFIX}{}", slug(mechanic)))
}

pub fn class_emoji_name(class_name: &str) -> String {
    cap32(format!("{PREFIX}class_{}", slug(class_name)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Mechanic,
    Class,
}

impl IconKind {
    fn label(self) -> &'static str {
        match self {
            IconKind::Mechanic => "mechanic",
            IconKind::Class => "class",
        }
    }
}

/// One emoji the bot manages.
#[derive(Debug, Clone)]
pub struct Icon {
    pub name: String,
    pub kind: IconKind,
    /// Mechanic or class name.
    pub key: String,
    pub image: Cow<'static, [u8]>,
}

/// Class icons that have been dropped into `<dir>/<class>.png` (e.g. monk.png).
pub fn class_icon_files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for (c, _) in CLASSES {
        let path = dir.join(format!("{}.png", c.to_lowercase()));
        if !path.is_file() {
            continue;
        }
        match std::fs::read(&path) {
            Ok(bytes) => out.push((c.to_string(), bytes)),
            Err(e) => tracing::warn!("Couldn't read class icon {}: {e}", path.display()),
        }
    }
    out
}

/// Every icon the bot manages: mechanics first, then classes with an image.
pub fn all_icons(class_dir: &Path) -> Vec<Icon> {
    let mut out: Vec<Icon> = ICON_FILES
        .iter()
        .map(|(m, bytes)| Icon {
            name: emoji_name(m),
            kind: IconKind::Mechanic,
            key: m.to_string(),
            image: Cow::Borrowed(*bytes),
        })
        .collect();
    out.extend(
        class_icon_files(class_dir)
            .into_iter()
            .map(|(c, bytes)| Icon {
                name: class_emoji_name(&c),
                kind: IconKind::Class,
                key: c,
                image: Cow::Owned(bytes),
            }),
    );
    out
}

/// Changes whenever an icon image (or the set of icons) changes. Same value as the Python bot.
pub fn assets_fingerprint(icons: &[Icon]) -> String {
    let mut sorted: Vec<&Icon> = icons.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut h = Sha256::new();
    for icon in sorted {
        h.update(icon.name.as_bytes());
        h.update(&icon.image);
    }
    let digest = h.finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    hex[..16].to_string()
}

/// A custom emoji, the bot's or a server's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomEmoji {
    pub id: u64,
    pub name: String,
    /// How to write it in a message, e.g. "<:poe2_breach:123>".
    pub mention: String,
}

/// What icon sync needs from a set of emojis.
#[allow(async_fn_in_trait)]
pub trait EmojiStore {
    async fn emojis(&self) -> Result<Vec<CustomEmoji>, DiscordError>;
    async fn delete_emoji(&self, emoji: &CustomEmoji, reason: &str) -> Result<(), DiscordError>;
    async fn create_emoji(
        &self,
        name: &str,
        image: &[u8],
        reason: &str,
    ) -> Result<CustomEmoji, DiscordError>;
}

/// Make sure every icon has its custom emoji, uploading missing ones, then switch
/// the bot to use them. With `replace` the bot's emojis are re-uploaded (new images). Emojis for
/// icons that were removed are deleted. Returns (how many were uploaded, problems).
pub async fn ensure_icons(
    guild: &impl EmojiStore,
    icons: &[Icon],
    replace: bool,
) -> Result<(usize, Vec<String>), DiscordError> {
    let wanted: HashSet<&str> = icons.iter().map(|i| i.name.as_str()).collect();
    let mut problems: Vec<String> = Vec::new();
    let mut kept: Vec<CustomEmoji> = Vec::new();
    for e in guild.emojis().await? {
        if e.name.starts_with(PREFIX) && (!wanted.contains(e.name.as_str()) || replace) {
            if guild
                .delete_emoji(&e, "PoE2 bot: replacing mechanic icon")
                .await
                .is_err()
            {
                problems.push(REPLACE_PROBLEM.to_string());
                return Ok((0, problems));
            }
        } else {
            kept.push(e);
        }
    }
    let mut existing: HashMap<String, CustomEmoji> = HashMap::new();
    for e in kept {
        existing.insert(e.name.clone(), e);
    }
    let mut found_mechanic: HashMap<String, String> = HashMap::new();
    let mut found_class: HashMap<String, String> = HashMap::new();
    let mut added = 0;
    for icon in icons {
        let emoji = match existing.get(&icon.name) {
            Some(e) => e.clone(),
            None => {
                let reason = format!("PoE2 bot: {} icon", icon.kind.label());
                match guild.create_emoji(&icon.name, &icon.image, &reason).await {
                    Ok(e) => {
                        added += 1;
                        e
                    }
                    Err(DiscordError::Forbidden(_)) => {
                        problems.push(UPLOAD_PROBLEM.to_string());
                        break;
                    }
                    Err(e) => {
                        problems.push(format!("Couldn't upload the {} icon: {e}", icon.key));
                        continue;
                    }
                }
            }
        };
        let target = match icon.kind {
            IconKind::Mechanic => &mut found_mechanic,
            IconKind::Class => &mut found_class,
        };
        target.insert(icon.key.clone(), emoji.mention);
    }
    mechanics::set_custom_icons(found_mechanic);
    classes::set_class_icons(found_class);
    Ok((added, problems))
}

/// Delete the icons that older versions uploaded to the server, to free its emoji slots.
/// Other emojis are left alone. Returns (how many were deleted, problems).
pub async fn remove_server_icons(
    server: &impl EmojiStore,
) -> Result<(usize, Vec<String>), DiscordError> {
    let mut removed = 0;
    for e in server.emojis().await? {
        if !e.name.starts_with(PREFIX) {
            continue;
        }
        if server
            .delete_emoji(&e, "PoE2 bot: icons now belong to the bot")
            .await
            .is_err()
        {
            return Ok((removed, vec![CLEANUP_PROBLEM.to_string()]));
        }
        removed += 1;
    }
    Ok((removed, Vec::new()))
}

/// Upload icons, replacing the bot's copies if the images changed since the last upload.
pub async fn sync_icons(
    guild: &impl EmojiStore,
    db: &Mutex<Database>,
    class_dir: &Path,
) -> Result<(usize, Vec<String>), Error> {
    let icons = all_icons(class_dir);
    let fp = assets_fingerprint(&icons);
    let stored = lock_db(db).get_setting(FINGERPRINT_KEY)?;
    let replace = stored.as_deref() != Some(fp.as_str());
    let (added, problems) = ensure_icons(guild, &icons, replace).await?;
    if problems.is_empty() {
        lock_db(db).set_setting(FINGERPRINT_KEY, &fp)?;
    }
    Ok((added, problems))
}

/// The real emojis, through serenity's HTTP client: a server's, or with no `server` the bot's
/// own (application emojis), which use no server slots.
pub struct SerenityEmojis {
    pub http: Arc<Http>,
    pub server: Option<GuildId>,
}

impl EmojiStore for SerenityEmojis {
    async fn emojis(&self) -> Result<Vec<CustomEmoji>, DiscordError> {
        let list = match self.server {
            Some(id) => self.http.get_emojis(id).await,
            None => self.http.get_application_emojis().await,
        }
        .map_err(|e| classify(&e))?;
        Ok(list
            .into_iter()
            .map(|e| CustomEmoji {
                id: e.id.get(),
                mention: e.to_string(),
                name: e.name,
            })
            .collect())
    }

    async fn delete_emoji(&self, emoji: &CustomEmoji, reason: &str) -> Result<(), DiscordError> {
        if emoji.id == 0 {
            return Err(DiscordError::NotFound("Unknown Emoji".into()));
        }
        let id = EmojiId::new(emoji.id);
        match self.server {
            Some(server) => self.http.delete_emoji(server, id, Some(reason)).await,
            None => self.http.delete_application_emoji(id).await,
        }
        .map_err(|e| classify(&e))
    }

    async fn create_emoji(
        &self,
        name: &str,
        image: &[u8],
        reason: &str,
    ) -> Result<CustomEmoji, DiscordError> {
        let data = base64::engine::general_purpose::STANDARD.encode(image);
        let map = serde_json::json!({
            "name": name,
            "image": format!("data:image/png;base64,{data}"),
        });
        let e = match self.server {
            Some(server) => self.http.create_emoji(server, &map, Some(reason)).await,
            None => self.http.create_application_emoji(&map).await,
        }
        .map_err(|e| classify(&e))?;
        Ok(CustomEmoji {
            id: e.id.get(),
            mention: e.to_string(),
            name: e.name,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::PathBuf;

    use crate::mechanics::{ICONS, MECHANICS, TEST_LOCK};

    struct FakeGuild {
        emojis: RefCell<Vec<CustomEmoji>>,
        forbidden: bool,
        created: RefCell<Vec<String>>,
    }

    fn emoji(name: &str, id: u64) -> CustomEmoji {
        CustomEmoji {
            id,
            name: name.to_string(),
            mention: format!("<:{name}:{id}>"),
        }
    }

    impl FakeGuild {
        fn new(existing: &[String]) -> Self {
            Self {
                emojis: RefCell::new(
                    existing
                        .iter()
                        .enumerate()
                        .map(|(i, n)| emoji(n, 100 + i as u64))
                        .collect(),
                ),
                forbidden: false,
                created: RefCell::new(Vec::new()),
            }
        }
        fn names(&self) -> Vec<String> {
            self.emojis
                .borrow()
                .iter()
                .map(|e| e.name.clone())
                .collect()
        }
    }

    impl EmojiStore for FakeGuild {
        async fn emojis(&self) -> Result<Vec<CustomEmoji>, DiscordError> {
            Ok(self.emojis.borrow().clone())
        }
        async fn delete_emoji(&self, e: &CustomEmoji, _r: &str) -> Result<(), DiscordError> {
            self.emojis.borrow_mut().retain(|x| x.id != e.id);
            Ok(())
        }
        async fn create_emoji(
            &self,
            name: &str,
            image: &[u8],
            _r: &str,
        ) -> Result<CustomEmoji, DiscordError> {
            if self.forbidden {
                return Err(DiscordError::Forbidden("Missing Permissions".into()));
            }
            assert_eq!(&image[..4], b"\x89PNG");
            let e = emoji(name, 900 + self.created.borrow().len() as u64);
            self.created.borrow_mut().push(name.to_string());
            self.emojis.borrow_mut().push(e.clone());
            Ok(e)
        }
    }

    fn run<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "poe2bot-icons-{tag}-{}-{:?}",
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

    fn no_classes() -> PathBuf {
        PathBuf::from("definitely/not/a/real/dir")
    }

    fn mech_names() -> Vec<String> {
        MECHANICS.iter().map(|m| emoji_name(m)).collect()
    }

    fn reset() {
        mechanics::set_custom_icons(HashMap::new());
        classes::set_class_icons(HashMap::new());
    }

    #[test]
    fn every_mechanic_has_an_icon_file() {
        let keys: HashSet<&str> = ICON_FILES.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, MECHANICS.iter().copied().collect::<HashSet<_>>());
        for (_, bytes) in ICON_FILES {
            assert_eq!(&bytes[..4], b"\x89PNG");
            assert!(bytes.len() < 256 * 1024);
        }
    }

    #[test]
    fn emoji_names_are_valid() {
        for m in MECHANICS {
            let n = emoji_name(m);
            assert!((2..=32).contains(&n.len()));
            assert!(
                n.replace('_', "")
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric())
            );
        }
        assert_eq!(
            emoji_name("Vaal temple / Incursion"),
            "poe2_vaal_temple_incursion"
        );
        assert_eq!(class_emoji_name("Monk"), "poe2_class_monk");
        assert_eq!(emoji_name("__A--b__"), "poe2_a_b");
        assert_eq!(emoji_name(&"x".repeat(40)).len(), 32);
    }

    #[test]
    fn uploads_missing_and_reuses_existing() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let guild = FakeGuild::new(&[emoji_name("Breach")]);
        let icons = all_icons(&no_classes());
        let (added, problems) = run(ensure_icons(&guild, &icons, false)).unwrap();
        assert!(problems.is_empty());
        assert_eq!(added, MECHANICS.len() - 1);
        assert!(!guild.created.borrow().contains(&emoji_name("Breach")));
        assert_eq!(
            mechanics::icon("Breach"),
            format!("<:{}:100>", emoji_name("Breach"))
        );
        assert!(mechanics::icon("Ritual").starts_with(&format!("<:{}:", emoji_name("Ritual"))));
        // second run uploads nothing
        let (added, _) = run(ensure_icons(&guild, &icons, false)).unwrap();
        assert_eq!(added, 0);
        reset();
    }

    #[test]
    fn replace_swaps_images_and_removes_retired_icons() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let retired = "poe2_pinnacle_bosses".to_string();
        let mut existing = mech_names();
        existing.push(retired.clone());
        existing.push("someone_elses_emoji".into());
        let guild = FakeGuild::new(&existing);
        let (added, problems) = run(ensure_icons(&guild, &all_icons(&no_classes()), true)).unwrap();
        assert!(problems.is_empty());
        assert_eq!(added, MECHANICS.len()); // every icon re-uploaded with the new image
        let names = guild.names();
        assert!(!names.contains(&retired) && names.contains(&"someone_elses_emoji".to_string()));
        let mut ours: Vec<String> = names
            .into_iter()
            .filter(|n| n.starts_with("poe2_"))
            .collect();
        ours.sort();
        let mut want = mech_names();
        want.sort();
        assert_eq!(ours, want);
        reset();
    }

    #[test]
    fn retired_icons_removed_even_without_replace() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let guild = FakeGuild::new(&["poe2_pinnacle_bosses".to_string()]);
        run(ensure_icons(&guild, &all_icons(&no_classes()), false)).unwrap();
        assert!(!guild.names().contains(&"poe2_pinnacle_bosses".to_string()));
        reset();
    }

    #[test]
    fn server_cleanup_removes_only_the_bots_icons() {
        let mut existing = mech_names();
        existing.push("poe2_class_monk".into());
        existing.push("someone_elses_emoji".into());
        let server = FakeGuild::new(&existing);
        let (removed, problems) = run(remove_server_icons(&server)).unwrap();
        assert!(problems.is_empty());
        assert_eq!(removed, MECHANICS.len() + 1);
        assert_eq!(server.names(), ["someone_elses_emoji"]);
        assert!(server.created.borrow().is_empty());
    }

    #[test]
    fn sync_replaces_only_when_images_change() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let db = Mutex::new(Database::open(":memory:").unwrap());
        let guild = FakeGuild::new(&mech_names()); // uploaded by an older version
        let (added, _) = run(sync_icons(&guild, &db, &no_classes())).unwrap();
        assert_eq!(added, MECHANICS.len()); // unknown fingerprint -> replaced
        let (added, _) = run(sync_icons(&guild, &db, &no_classes())).unwrap();
        assert_eq!(added, 0); // same images -> left alone
        assert_eq!(
            lock_db(&db).get_setting(FINGERPRINT_KEY).unwrap().unwrap(),
            assets_fingerprint(&all_icons(&no_classes()))
        );
        reset();
    }

    #[test]
    fn class_icons_uploaded_when_files_exist() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = TmpDir::new("classes");
        std::fs::write(dir.0.join("monk.png"), ICON_FILES[0].1).unwrap();
        let guild = FakeGuild::new(&[]);
        run(ensure_icons(&guild, &all_icons(&dir.0), false)).unwrap();
        assert!(
            guild
                .created
                .borrow()
                .contains(&"poe2_class_monk".to_string())
        );
        assert!(
            !guild
                .created
                .borrow()
                .contains(&"poe2_class_witch".to_string())
        );
        assert!(classes::class_icon("Monk").starts_with("<:poe2_class_monk:"));
        let rows = vec![(
            1,
            "Ice Strike".to_string(),
            "Monk".to_string(),
            "Invoker".to_string(),
        )];
        let out = crate::roster::render_roster(&rows, &|_| "Jess".to_string(), None, 2000);
        let want = format!("{} **Monk** \u{2014} 1 player", classes::class_icon("Monk"));
        assert!(out[0].contains(&want), "{}", out[0]);
        reset();
    }

    #[test]
    fn class_dir_prefers_exe_then_shared_then_cwd() {
        let exe = TmpDir::new("exe");
        let cwd = TmpDir::new("cwd");
        // nothing anywhere -> <cwd>/assets/classes (missing)
        assert_eq!(
            pick_class_dir(Some(&exe.0), &cwd.0),
            cwd.0.join(CLASS_ASSETS)
        );
        assert_eq!(pick_class_dir(None, &cwd.0), cwd.0.join(CLASS_ASSETS));
        // the Python bot's folder under the working directory beats <cwd>/assets/classes
        std::fs::create_dir_all(cwd.0.join(CLASS_ASSETS)).unwrap();
        std::fs::create_dir_all(cwd.0.join(SHARED_CLASS_ASSETS)).unwrap();
        assert_eq!(
            pick_class_dir(Some(&exe.0), &cwd.0),
            cwd.0.join(SHARED_CLASS_ASSETS)
        );
        // only <cwd>/assets/classes exists
        std::fs::remove_dir_all(cwd.0.join("poe2bot")).unwrap();
        assert_eq!(pick_class_dir(None, &cwd.0), cwd.0.join(CLASS_ASSETS));
        // the exe folder wins over everything
        std::fs::create_dir_all(cwd.0.join(SHARED_CLASS_ASSETS)).unwrap();
        std::fs::create_dir_all(exe.0.join(CLASS_ASSETS)).unwrap();
        assert_eq!(
            pick_class_dir(Some(&exe.0), &cwd.0),
            exe.0.join(CLASS_ASSETS)
        );
    }

    #[test]
    fn assets_fingerprint_is_stable_and_changes_with_names() {
        let icons = all_icons(&no_classes());
        assert_eq!(assets_fingerprint(&icons), assets_fingerprint(&icons));
        // Before "Vaal temple / Incursion" was renamed to "Vaal temple" the fingerprint
        // was dc93989ca372738c; a rename must change it so the uploaded emoji is replaced.
        assert_ne!(assets_fingerprint(&icons), "dc93989ca372738c");
        assert_eq!(assets_fingerprint(&icons).len(), 16);
    }

    #[test]
    fn no_permission_falls_back_to_plain_emoji() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut guild = FakeGuild::new(&[]);
        guild.forbidden = true;
        let (added, problems) =
            run(ensure_icons(&guild, &all_icons(&no_classes()), false)).unwrap();
        assert_eq!(added, 0);
        assert_eq!(problems, [UPLOAD_PROBLEM]);
        let plain = ICONS.iter().find(|(k, _)| *k == "Breach").unwrap().1;
        assert_eq!(mechanics::icon("Breach"), plain);
        reset();
    }
}
