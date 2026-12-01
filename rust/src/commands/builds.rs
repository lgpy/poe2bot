//! /build add | remove | list, /builds, and the build-enabling picker.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{2026} ellipsis,
//! \u{00D7} multiplication sign, \u{2705} check mark, \u{2022} bullet, \u{1F525} fire.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use crate::commands::{
    MAX_CHOICES, MAX_LABEL, Reply, Select, SelectOpt, author_id, autocomplete, clip, contains_ci,
    is_admin, name_fn, send,
};
use crate::db::{Database, WISHLIST};
use crate::game_build::{build_file_link, looks_like_build_file, parse_build_file};
use crate::pob::{ParsedBuild, PobError, UniqueNeed, parse_pob};
use crate::roster::render_roster;
use crate::sources::{HttpGet, fetch_code, page_link, parse_source};
use crate::state::{Context, Error, lock_db};

pub const MAX_ATTACHMENT_BYTES: u64 = 1_000_000;
const NEED_INPUT: &str =
    "Give me a pobb.in / poe.ninja / pastebin link, a PoB code, or attach the code as a .txt file.";
const TOO_LARGE: &str = "That file is too large to be a PoB code.";
const REPLACED: &str = " (replaced your previous build with this name)";
const NOT_YOURS_PICKER: &str = "That isn't your build.";
const GONE: &str = "This build was replaced or removed since \u{2014} use the dropdown on your newest /build add reply.";

/// A build just saved for a player.
pub struct Saved {
    pub id: i64,
    pub name: String,
    pub replaced: bool,
}

/// Save a loaded build under `name` (else its own), replacing theirs of the same name.
pub fn save_build(
    db: &Database,
    uid: i64,
    loaded: &Loaded,
    name: Option<&str>,
) -> Result<Saved, Error> {
    let parsed = &loaded.parsed;
    let wanted_name = name
        .filter(|n| !n.is_empty())
        .unwrap_or(&parsed.default_name);
    let mut name = clip(wanted_name.trim(), 100);
    if name.is_empty() {
        name = "Unnamed build".into();
    }
    if name.to_lowercase() == WISHLIST.to_lowercase() {
        name = format!("{name} (build)"); // the Wishlist name is reserved for /want
    }
    let replaced = db.build_exists(uid, &name)?;
    let id = db.upsert_build_linked(
        uid,
        &name,
        &loaded.source,
        &parsed.uniques,
        &parsed.class_name,
        &parsed.ascendancy,
        loaded.link.as_deref(),
    )?;
    Ok(Saved { id, name, replaced })
}

/// Join lines, cutting off with "\u{2026}and N more" so a reply never exceeds Discord's limit.
pub fn fit(lines: &[String], limit: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut size = 0;
    for (i, ln) in lines.iter().enumerate() {
        let n = ln.chars().count();
        if size + n + 1 > limit {
            out.push(format!("\u{2026}and {} more", lines.len() - i));
            break;
        }
        out.push(ln.clone());
        size += n + 1;
    }
    out.join("\n")
}

fn base(u: &UniqueNeed) -> String {
    if u.base.is_empty() {
        String::new()
    } else {
        format!(" ({})", u.base)
    }
}

fn qty(u: &UniqueNeed) -> String {
    if u.count > 1 {
        format!(" \u{00D7}{}", u.count)
    } else {
        String::new()
    }
}

fn is_found(u: &UniqueNeed, found: &HashMap<String, u32>) -> bool {
    found.get(&u.name.to_lowercase()).copied().unwrap_or(0) >= u.count
}

pub fn unique_line(u: &UniqueNeed, found: &HashMap<String, u32>) -> String {
    let done = if is_found(u, found) {
        " \u{2014} already found \u{2705}"
    } else {
        ""
    };
    format!("\u{2022} {}{}{}{done}", u.name, base(u), qty(u))
}

fn found_lower(db: &Database, user_id: i64) -> Result<HashMap<String, u32>, Error> {
    Ok(db
        .found_counts(user_id)?
        .into_iter()
        .map(|(k, v)| (k.to_lowercase(), v))
        .collect())
}

/// Dropdown shown after /build add: tick the uniques the build needs to work.
pub fn core_picker(
    build_id: i64,
    owner_id: i64,
    names: &[String],
    preselected: &HashSet<String>,
) -> Select {
    let names = &names[..names.len().min(MAX_CHOICES)]; // Discord's limit for one dropdown
    Select {
        custom_id: format!("core:{build_id}:{owner_id}"),
        placeholder: "Build-enabling uniques (optional)".into(),
        min_values: 0,
        max_values: names.len() as u8,
        options: names
            .iter()
            .map(|n| SelectOpt {
                label: clip(n, MAX_LABEL),
                value: clip(n, MAX_LABEL),
                default: preselected.contains(&n.to_lowercase()),
                emoji: None,
            })
            .collect(),
    }
}

/// A choice in the build-enabling picker. `offered` is what the dropdown showed (read back from
/// the message); without it, the build's first 25 uniques.
pub fn apply_core(
    db: &Mutex<Database>,
    build_id: i64,
    owner_id: i64,
    invoker: i64,
    names: &[String],
    offered: Option<Vec<String>>,
) -> Result<Reply, Error> {
    if invoker != owner_id {
        return Ok(Reply::private(NOT_YOURS_PICKER));
    }
    let db = lock_db(db);
    if db.get_build(build_id)?.is_none() {
        return Ok(Reply::private(GONE));
    }
    let uniques = db.build_uniques(build_id)?;
    let left_out = uniques.len().saturating_sub(MAX_CHOICES);
    let offered = offered.unwrap_or_else(|| {
        uniques
            .iter()
            .take(MAX_CHOICES)
            .map(|u| u.name.clone())
            .collect()
    });
    db.set_core(build_id, names, Some(&offered))?;
    db.touch_owner(owner_id)?;
    let core = db.build_core(build_id)?.len();
    let total = db.build_uniques(build_id)?.len();
    let mut msg = format!(
        "Saved \u{2014} {core} build-enabling, {} nice to have. Change one later with /priority.",
        total.saturating_sub(core)
    );
    if left_out > 0 {
        msg += &format!(
            " ({left_out} more uniques didn't fit in the dropdown \u{2014} use /priority for those.)"
        );
    }
    Ok(Reply::private(msg).refreshing())
}

/// An uploaded file (a Discord attachment, or a fake in tests).
#[allow(async_fn_in_trait)]
pub trait UploadedFile {
    fn filename(&self) -> &str;
    fn size(&self) -> u64;
    async fn read(&self) -> Result<Vec<u8>, Error>;
}

impl UploadedFile for serenity::all::Attachment {
    fn filename(&self) -> &str {
        &self.filename
    }
    fn size(&self) -> u64 {
        u64::from(self.size)
    }
    async fn read(&self) -> Result<Vec<u8>, Error> {
        Ok(self.download().await?)
    }
}

/// A build read from a file or link: what it wants, where it came from, and its page (if any).
pub struct Loaded {
    pub parsed: ParsedBuild,
    pub source: String,
    pub link: Option<String>,
}

/// Read the build from the file or link. The outer error is unexpected (it reaches the error
/// handler); the inner one is a message for the player.
pub async fn load_build(
    http: &impl HttpGet,
    link_or_code: Option<&str>,
    file: Option<&impl UploadedFile>,
) -> Result<Result<Loaded, PobError>, Error> {
    if let Some(f) = file {
        if f.size() > MAX_ATTACHMENT_BYTES {
            return Ok(Err(PobError(TOO_LARGE.into())));
        }
        let code = String::from_utf8_lossy(&f.read().await?).into_owned();
        let source = format!("(file: {})", f.filename());
        let (parsed, link) = if looks_like_build_file(&code) {
            (parse_build_file(&code), build_file_link(&code))
        } else {
            (parse_pob(&code), None)
        };
        return Ok(parsed.map(|parsed| Loaded {
            parsed,
            source,
            link,
        }));
    }
    let Some(link) = link_or_code.filter(|l| !l.trim().is_empty()) else {
        return Ok(Err(PobError(NEED_INPUT.into())));
    };
    let r = match parse_source(link) {
        Ok(r) => r,
        Err(e) => return Ok(Err(e)),
    };
    let code = match fetch_code(&r, http).await {
        Ok(c) => c,
        Err(e) => return Ok(Err(e)),
    };
    Ok(parse_pob(&code).map(|parsed| Loaded {
        parsed,
        source: link.trim().to_string(),
        link: page_link(link),
    }))
}

pub async fn handle_add(
    db: &Mutex<Database>,
    http: &impl HttpGet,
    uid: i64,
    link_or_code: Option<&str>,
    file: Option<&impl UploadedFile>,
    name: Option<&str>,
) -> Result<Reply, Error> {
    let loaded = match load_build(http, link_or_code, file).await? {
        Ok(v) => v,
        Err(e) => return Ok(Reply::private(e.0)),
    };
    let db = lock_db(db);
    let Saved {
        id: build_id,
        name: build_name,
        replaced,
    } = save_build(&db, uid, &loaded, name)?;
    let parsed = loaded.parsed;

    if parsed.uniques.is_empty() {
        let mut msg = format!(
            "Saved **{build_name}**, but it has no uniques \u{2014} nothing added to the list."
        );
        if replaced {
            msg += REPLACED;
        }
        return Ok(Reply::private(msg).refreshing());
    }
    let found = found_lower(&db, uid)?;
    let mut header = format!(
        "Added **{build_name}** \u{2014} {} uniques:",
        parsed.uniques.len()
    );
    if replaced {
        header += REPLACED;
    }
    let mut lines = vec![header];
    lines.extend(parsed.uniques.iter().map(|u| unique_line(u, &found)));
    lines.push(
        "\nWhich of these does your build **need to work**? Pick them below (optional) \u{2014} \
         they go in the build-enabling section of the list; the rest are nice to have."
            .into(),
    );
    let names: Vec<String> = parsed.uniques.iter().map(|u| u.name.clone()).collect();
    let picker = core_picker(build_id, uid, &names, &db.build_core(build_id)?);
    Ok(Reply {
        select: Some(picker),
        ..Reply::private(fit(&lines, 1900)).refreshing()
    })
}

pub fn handle_builds(
    db: &Mutex<Database>,
    name_of: &dyn Fn(i64) -> String,
    class_name: Option<&str>,
    public: bool,
) -> Result<Reply, Error> {
    let rows = lock_db(db).roster()?;
    let mut chunks = render_roster(&rows, name_of, class_name, 2000).into_iter();
    let first = chunks.next().unwrap_or_default();
    Ok(Reply {
        content: first,
        ephemeral: !public,
        followups: chunks.collect(),
        ..Default::default()
    })
}

pub fn handle_remove(
    db: &Mutex<Database>,
    uid: i64,
    admin: bool,
    build: &str,
) -> Result<Reply, Error> {
    let db = lock_db(db);
    let id = if !build.is_empty() && build.chars().all(|c| c.is_ascii_digit()) {
        build.parse::<i64>().ok()
    } else {
        None
    };
    let row = match id {
        Some(i) => db.get_build(i)?,
        None => None,
    };
    let Some(row) = row else {
        return Ok(Reply::private("I couldn't find that build."));
    };
    if row.owner_id != uid && !admin {
        return Ok(Reply::private("That's not your build."));
    }
    db.remove_build(row.id)?;
    Ok(Reply::private(format!("Removed **{}**.", row.name)).refreshing())
}

pub fn remove_choices(
    db: &Mutex<Database>,
    uid: i64,
    admin: bool,
    name_of: &dyn Fn(i64) -> String,
    current: &str,
) -> Result<Vec<(String, String)>, Error> {
    let rows = lock_db(db).list_builds(if admin { None } else { Some(uid) })?;
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let label = if admin {
                format!("{} \u{2014} {}", r.name, name_of(r.owner_id))
            } else {
                r.name.clone()
            };
            contains_ci(&label, current).then(|| (clip(&label, MAX_LABEL), r.id.to_string()))
        })
        .take(MAX_CHOICES)
        .collect())
}

pub fn handle_list(
    db: &Mutex<Database>,
    invoker: i64,
    target_id: i64,
    target_display: &str,
) -> Result<Reply, Error> {
    let db = lock_db(db);
    let rows = db.list_builds(Some(target_id))?;
    if rows.is_empty() {
        let who = if target_id == invoker {
            "You have".to_string()
        } else {
            format!("{target_display} has")
        };
        return Ok(Reply::private(format!("{who} no builds registered.")));
    }
    let found = found_lower(&db, target_id)?;
    let mut lines = Vec::new();
    for r in rows {
        lines.push(format!("**{}**", r.name));
        let uniques = db.build_uniques(r.id)?;
        if uniques.is_empty() {
            lines.push("\u{2022} (no uniques)".into());
        }
        for u in &uniques {
            let tick = if is_found(u, &found) { " \u{2705}" } else { "" };
            lines.push(format!("\u{2022} {}{}{}{tick}", u.name, base(u), qty(u)));
        }
    }
    Ok(Reply::private(fit(&lines, 1900)))
}

// --- poise wrappers ---------------------------------------------------------

/// Register the builds you're playing
#[poise::command(
    slash_command,
    rename = "build",
    subcommands("build_add", "build_remove", "build_list"),
    subcommand_required
)]
pub async fn build(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Add a build from a Path of Building link, code, or .txt file
#[poise::command(slash_command, rename = "add")]
pub async fn build_add(
    ctx: Context<'_>,
    #[description = "pobb.in / poe.ninja / pastebin link, or a pasted PoB code"]
    link_or_code: Option<String>,
    #[description = "For big builds: a .txt file containing the PoB code"] file: Option<
        serenity::all::Attachment,
    >,
    #[description = "Optional name; reusing one of your build names replaces that build"]
    name: Option<String>,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    let data = ctx.data();
    let reply = handle_add(
        &data.db,
        &data.http,
        author_id(ctx),
        link_or_code.as_deref(),
        file.as_ref(),
        name.as_deref(),
    )
    .await?;
    send(ctx, reply).await
}

/// See what everyone is playing, grouped by class
#[poise::command(slash_command, rename = "builds")]
pub async fn builds(
    ctx: Context<'_>,
    #[rename = "class"]
    #[description = "Only show one class"]
    #[choices(
        "Ranger",
        "Huntress",
        "Warrior",
        "Mercenary",
        "Druid",
        "Witch",
        "Sorceress",
        "Monk",
        "Duelist",
        "Shadow"
    )]
    class_name: Option<&'static str>,
    #[description = "Post it in the channel for everyone"]
    #[flag]
    public: bool,
) -> Result<(), Error> {
    let reply = handle_builds(&ctx.data().db, &name_fn(ctx), class_name, public)?;
    send(ctx, reply).await
}

async fn remove_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::all::CreateAutocompleteResponse {
    match remove_choices(
        &ctx.data().db,
        author_id(ctx),
        is_admin(ctx),
        &name_fn(ctx),
        current,
    ) {
        Ok(c) => autocomplete(c),
        Err(e) => {
            tracing::error!("Autocomplete for /build remove failed: {e}");
            autocomplete(Vec::new())
        }
    }
}

/// Remove one of your builds
#[poise::command(slash_command, rename = "remove")]
pub async fn build_remove(
    ctx: Context<'_>,
    #[description = "The build to remove"]
    #[autocomplete = "remove_autocomplete"]
    build: String,
) -> Result<(), Error> {
    let reply = handle_remove(&ctx.data().db, author_id(ctx), is_admin(ctx), &build)?;
    send(ctx, reply).await
}

/// Show a player's builds and the uniques they still need
#[poise::command(slash_command, rename = "list")]
pub async fn build_list(
    ctx: Context<'_>,
    #[description = "Whose builds (defaults to you)"] player: Option<serenity::all::Member>,
) -> Result<(), Error> {
    let (target, display) = match &player {
        Some(m) => (m.user.id.get() as i64, m.display_name().to_string()),
        None => (author_id(ctx), ctx.author().display_name().to_string()),
    };
    let reply = handle_list(&ctx.data().db, author_id(ctx), target, &display)?;
    send(ctx, reply).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, encode, hh, name_of, run};
    use crate::sources::fake::FakeHttp;

    const MONK_EMPTY: &str =
        r#"<PathOfBuilding2><Build className="Monk"/><Items/></PathOfBuilding2>"#;

    fn hh_build() -> String {
        encode(
            "<PathOfBuilding2><Build className=\"Monk\"/><Items>\
             <Item id=\"1\">Rarity: UNIQUE\nHeadhunter\nHeavy Belt\n</Item>\
             <ItemSet id=\"1\"><Slot name=\"Belt\" itemId=\"1\"/></ItemSet></Items></PathOfBuilding2>",
        )
    }

    fn two_uniques() -> String {
        encode(
            "<PathOfBuilding2><Build className=\"Monk\"/><Items>\
             <Item id=\"1\">Rarity: UNIQUE\nHeadhunter\nHeavy Belt\n</Item>\
             <Item id=\"2\">Rarity: UNIQUE\nVentor's Gamble\nGold Ring\n</Item>\
             <ItemSet id=\"1\"><Slot name=\"Belt\" itemId=\"1\"/><Slot name=\"Ring 1\" itemId=\"2\"/></ItemSet>\
             </Items></PathOfBuilding2>",
        )
    }

    struct FakeFile {
        data: Vec<u8>,
        size: u64,
    }

    impl FakeFile {
        fn new(data: &[u8]) -> Self {
            Self {
                data: data.to_vec(),
                size: data.len() as u64,
            }
        }
    }

    impl UploadedFile for FakeFile {
        fn filename(&self) -> &str {
            "build.txt"
        }
        fn size(&self) -> u64 {
            self.size
        }
        async fn read(&self) -> Result<Vec<u8>, Error> {
            Ok(self.data.clone())
        }
    }

    fn add(
        db: &Mutex<Database>,
        link: Option<&str>,
        file: Option<&FakeFile>,
        name: Option<&str>,
    ) -> Reply {
        run(handle_add(db, &FakeHttp::default(), 7, link, file, name)).unwrap()
    }

    fn values(r: &Reply) -> Vec<String> {
        let mut v: Vec<String> = r
            .select
            .as_ref()
            .unwrap()
            .options
            .iter()
            .map(|o| o.value.clone())
            .collect();
        v.sort();
        v
    }

    fn core_map(db: &Mutex<Database>) -> Vec<(String, bool)> {
        lock_db(db)
            .remaining_needs()
            .unwrap()
            .into_iter()
            .map(|n| (n.name, n.core))
            .collect()
    }

    fn pick(db: &Mutex<Database>, r: &Reply, invoker: i64, names: &[&str]) -> Reply {
        let s = r.select.as_ref().unwrap();
        let mut parts = s.custom_id.split(':').skip(1);
        let build_id: i64 = parts.next().unwrap().parse().unwrap();
        let owner: i64 = parts.next().unwrap().parse().unwrap();
        let offered = s.options.iter().map(|o| o.value.clone()).collect();
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        apply_core(db, build_id, owner, invoker, &names, Some(offered)).unwrap()
    }

    #[test]
    fn empty_build_replacing_old_one_refreshes_list() {
        let db = db();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh()], "", "")
            .unwrap();
        let r = add(&db, Some(&encode(MONK_EMPTY)), None, Some("Main"));
        assert!(r.refresh_list);
        assert!(r.content.contains("no uniques"));
        assert!(r.content.contains("replaced your previous build"));
        assert!(lock_db(&db).remaining_needs().unwrap().is_empty());
    }

    #[test]
    fn add_from_attachment() {
        let db = db();
        let f = FakeFile::new(hh_build().as_bytes());
        let r = add(&db, None, Some(&f), None);
        let names: Vec<String> = lock_db(&db)
            .remaining_needs()
            .unwrap()
            .into_iter()
            .map(|n| n.name)
            .collect();
        assert_eq!(names, ["Headhunter"]);
        assert!(r.content.contains("Headhunter"));
        assert!(r.ephemeral);
        assert_eq!(
            lock_db(&db).list_builds(None).unwrap()[0].source,
            "(file: build.txt)"
        );
    }

    #[test]
    fn add_from_game_build_file() {
        let data = serde_json::json!({"name": "Spirit Walker", "inventory_slots": [
            {"inventory_id": "Ring1", "slot_x": 0, "slot_y": 0, "level_interval": [1, 100],
             "additional_text": "Ring", "unique_name": "Kalandra's Touch"}]});
        let text = format!("\u{feff}{data}");
        let db = db();
        let r = add(&db, None, Some(&FakeFile::new(text.as_bytes())), None);
        let names: Vec<String> = lock_db(&db)
            .remaining_needs()
            .unwrap()
            .into_iter()
            .map(|n| n.name)
            .collect();
        assert_eq!(names, ["Kalandra's Touch"]);
        assert!(r.content.contains("Spirit Walker"));
    }

    fn link_of(db: &Mutex<Database>, name: &str) -> Option<String> {
        lock_db(db)
            .roster_with_links()
            .unwrap()
            .into_iter()
            .find(|r| r.name == name)
            .and_then(|r| r.link)
    }

    #[test]
    fn add_stores_the_build_link() {
        use crate::sources::fake::Canned;
        let db = db();
        // a supported link: its page (not the raw endpoint, no query) is stored
        let http = FakeHttp::new(vec![Canned::Text(200, hh_build())]);
        run(handle_add(
            &db,
            &http,
            7,
            Some(" https://pobb.in/AbC123/raw?ref=x "),
            None::<&FakeFile>,
            Some("Linked"),
        ))
        .unwrap();
        assert_eq!(
            link_of(&db, "Linked").as_deref(),
            Some("https://pobb.in/AbC123")
        );
        // re-adding the same build from a pasted code replaces the link with none
        add(&db, Some(&hh_build()), None, Some("Linked"));
        assert_eq!(link_of(&db, "Linked"), None);
        // a Maxroll .build file with its link
        let data = serde_json::json!({"name": "Maxroll", "link": "https://maxroll.gg/poe2/planner/ab12",
            "inventory_slots": []});
        add(
            &db,
            None,
            Some(&FakeFile::new(data.to_string().as_bytes())),
            None,
        );
        assert_eq!(
            link_of(&db, "Maxroll").as_deref(),
            Some("https://maxroll.gg/poe2/planner/ab12")
        );
        // a .build file pointing anywhere else: no link
        let data = serde_json::json!({"name": "Elsewhere", "link": "https://evil.example/x",
            "inventory_slots": []});
        add(
            &db,
            None,
            Some(&FakeFile::new(data.to_string().as_bytes())),
            None,
        );
        assert_eq!(link_of(&db, "Elsewhere"), None);
        // a PoB code in a .txt file: no link
        add(
            &db,
            None,
            Some(&FakeFile::new(hh_build().as_bytes())),
            Some("Txt"),
        );
        assert_eq!(link_of(&db, "Txt"), None);
    }

    #[test]
    fn add_offers_build_enabling_picker() {
        let db = db();
        let r = add(&db, Some(&two_uniques()), None, Some("Main"));
        assert_eq!(values(&r), ["Headhunter", "Ventor's Gamble"]);
        let s = r.select.as_ref().unwrap();
        assert_eq!(s.min_values, 0);
        assert_eq!(s.max_values, 2);
        assert!(s.custom_id.starts_with("core:") && s.custom_id.ends_with(":7"));
        assert!(r.refresh_list);

        // someone else can't use it
        let other = pick(&db, &r, 99, &["Headhunter"]);
        assert!(core_map(&db).iter().all(|(_, c)| !c));
        assert!(other.content.contains("isn't your build"));
        assert!(!other.refresh_list && other.ephemeral);

        let owner = pick(&db, &r, 7, &["Headhunter"]);
        assert_eq!(
            core_map(&db),
            [
                ("Headhunter".to_string(), true),
                ("Ventor's Gamble".to_string(), false)
            ]
        );
        assert_eq!(
            owner.content,
            "Saved \u{2014} 1 build-enabling, 1 nice to have. Change one later with /priority."
        );
        assert!(owner.refresh_list && owner.ephemeral);
    }

    #[test]
    fn old_picker_after_build_replaced_is_honest() {
        let db = db();
        let first = add(&db, Some(&two_uniques()), None, Some("Main"));
        add(&db, Some(&two_uniques()), None, Some("Main")); // replaces the build (new id)
        let r = pick(&db, &first, 7, &["Headhunter"]);
        assert!(r.content.contains("replaced or removed"));
        assert!(core_map(&db).iter().all(|(_, c)| !c));
    }

    #[test]
    fn readding_build_keeps_core_marks_and_preselects() {
        let db = db();
        let r = add(&db, Some(&two_uniques()), None, Some("Main"));
        pick(&db, &r, 7, &["Ventor's Gamble"]);
        let r = add(&db, Some(&two_uniques()), None, Some("Main"));
        let defaults: Vec<(String, bool)> = r
            .select
            .unwrap()
            .options
            .into_iter()
            .map(|o| (o.value, o.default))
            .collect();
        assert!(defaults.contains(&("Headhunter".to_string(), false)));
        assert!(defaults.contains(&("Ventor's Gamble".to_string(), true)));
        assert_eq!(defaults.len(), 2);
    }

    #[test]
    fn picker_without_offered_list_uses_first_25_and_notes_the_rest() {
        let db = db();
        let many: Vec<UniqueNeed> = (0..30)
            .map(|i| UniqueNeed {
                name: format!("U{i:02}"),
                base: "B".into(),
                slot: "Ring".into(),
                count: 1,
            })
            .collect();
        let id = lock_db(&db)
            .upsert_build(7, "Big", "s", &many, "", "")
            .unwrap();
        let names: Vec<String> = many.iter().map(|u| u.name.clone()).collect();
        let s = core_picker(id, 7, &names, &HashSet::new());
        assert_eq!(s.options.len(), 25);
        assert_eq!(s.max_values, 25);
        let r = apply_core(&db, id, 7, 7, &["U00".to_string()], None).unwrap();
        assert!(r.content.ends_with(
            " (5 more uniques didn't fit in the dropdown \u{2014} use /priority for those.)"
        ));
    }

    #[test]
    fn add_saves_class_and_builds_command() {
        let db = db();
        let xml = "<PathOfBuilding2><Build className=\"Monk\" ascendClassName=\"Invoker\"/><Items>\
                   <Item id=\"1\">Rarity: UNIQUE\nHeadhunter\nHeavy Belt\n</Item>\
                   <ItemSet id=\"1\"><Slot name=\"Belt\" itemId=\"1\"/></ItemSet></Items></PathOfBuilding2>";
        add(&db, Some(&encode(xml)), None, Some("Ice Strike"));
        assert_eq!(
            lock_db(&db).roster().unwrap(),
            [(
                7,
                "Ice Strike".to_string(),
                "Monk".to_string(),
                "Invoker".to_string()
            )]
        );
        let r = handle_builds(&db, &name_of, None, false).unwrap();
        assert!(r.content.contains("**Monk** \u{2014} 1 player"));
        assert!(r.ephemeral);
        let r = handle_builds(&db, &name_of, Some("Witch"), true).unwrap();
        assert_eq!(r.content, "Nobody is playing **Witch** yet.");
        assert!(!r.ephemeral);
    }

    #[test]
    fn add_needs_link_or_file() {
        let db = db();
        let r = add(&db, None, None, None);
        assert!(r.content.to_lowercase().contains("link"));
        assert_eq!(r.content, NEED_INPUT);
        assert!(!r.refresh_list);
        let r = add(&db, Some("   "), None, None);
        assert_eq!(r.content, NEED_INPUT);
    }

    #[test]
    fn add_rejects_huge_attachment() {
        let db = db();
        let f = FakeFile {
            data: b"x".to_vec(),
            size: 5_000_000,
        };
        let r = add(&db, None, Some(&f), None);
        assert!(r.content.to_lowercase().contains("too large"));
        assert!(lock_db(&db).list_builds(None).unwrap().is_empty());
    }

    #[test]
    fn build_named_wishlist_does_not_clobber_wishlist() {
        let db = db();
        lock_db(&db)
            .wishlist_add(7, &crate::commands::testutil::hh_entry(), false)
            .unwrap();
        let r = add(&db, Some(&encode(MONK_EMPTY)), None, Some("wishlist"));
        assert!(r.content.contains("**wishlist (build)**"));
        let names: Vec<String> = lock_db(&db)
            .remaining_needs()
            .unwrap()
            .into_iter()
            .map(|n| n.name)
            .collect();
        assert_eq!(names, ["Headhunter"]);
    }

    #[test]
    fn remove_and_its_autocomplete() {
        let db = db();
        let id = lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh()], "", "")
            .unwrap();
        lock_db(&db)
            .upsert_build(8, "Other", "s", &[hh()], "", "")
            .unwrap();
        assert_eq!(
            remove_choices(&db, 7, false, &name_of, "").unwrap(),
            [("Main".to_string(), id.to_string())]
        );
        let all = remove_choices(&db, 7, true, &name_of, "other").unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].0, "Other \u{2014} 8");
        assert_eq!(
            handle_remove(&db, 7, false, "abc").unwrap().content,
            "I couldn't find that build."
        );
        let other_id = all[0].1.clone();
        assert_eq!(
            handle_remove(&db, 7, false, &other_id).unwrap().content,
            "That's not your build."
        );
        let r = handle_remove(&db, 7, false, &id.to_string()).unwrap();
        assert_eq!(r.content, "Removed **Main**.");
        assert!(r.refresh_list);
        assert!(handle_remove(&db, 7, true, &other_id).unwrap().refresh_list);
    }

    #[test]
    fn list_shows_ticks() {
        let db = db();
        assert_eq!(
            handle_list(&db, 7, 7, "Me").unwrap().content,
            "You have no builds registered."
        );
        assert_eq!(
            handle_list(&db, 7, 8, "Tal").unwrap().content,
            "Tal has no builds registered."
        );
        lock_db(&db)
            .upsert_build(
                7,
                "Main",
                "s",
                &[crate::commands::testutil::hh_count(2)],
                "",
                "",
            )
            .unwrap();
        lock_db(&db)
            .mark_found(7, "Headhunter", crate::db::FoundSource::Manual, 2)
            .unwrap();
        assert_eq!(
            handle_list(&db, 7, 7, "Me").unwrap().content,
            "**Main**\n\u{2022} Headhunter (Heavy Belt) \u{00D7}2 \u{2705}"
        );
    }

    #[test]
    fn fit_truncates() {
        let lines: Vec<String> = (0..200)
            .map(|i| format!("line {i:04} {}", "x".repeat(40)))
            .collect();
        let out = fit(&lines, 1900);
        assert!(out.chars().count() <= 1900 + 30);
        assert!(out.lines().last().unwrap().starts_with("\u{2026}and "));
        assert_eq!(fit(&["a".to_string(), "b".to_string()], 1900), "a\nb");
    }

    #[test]
    fn unique_line_format() {
        let mut found = HashMap::new();
        assert_eq!(
            unique_line(&hh(), &found),
            "\u{2022} Headhunter (Heavy Belt)"
        );
        found.insert("headhunter".to_string(), 1);
        assert_eq!(
            unique_line(&crate::commands::testutil::hh_count(2), &found),
            "\u{2022} Headhunter (Heavy Belt) \u{00D7}2"
        );
        assert_eq!(
            unique_line(&hh(), &found),
            "\u{2022} Headhunter (Heavy Belt) \u{2014} already found \u{2705}"
        );
    }
}
