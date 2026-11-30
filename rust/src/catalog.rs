//! Catalog of every PoE2 unique, built from two public sources that don't block servers:
//! GGG's trade data (which uniques exist, and their base types) and the RePoE game-file
//! export (item classes and picture files). The wiki is only used for links people click.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;

use crate::db::key;
use crate::sources::HttpGet;

pub const WIKI: &str = "https://www.poe2wiki.net/wiki/";
pub const TRADE_ITEMS_URL: &str = "https://www.pathofexile.com/api/trade2/data/items";
/// Where RePoE's files live; pictures are `ART_PREFIX` + the game's art path as `.png`.
pub const ART_PREFIX: &str = "https://repoe-fork.github.io/poe2/";
const UNIQUES_URL: &str = "https://repoe-fork.github.io/poe2/uniques.min.json";
const BASE_ITEMS_URL: &str = "https://repoe-fork.github.io/poe2/base_items.min.json";
/// GGG's trade data lists extra rune-themed copies of the same base.
const BASE_PREFIXES: [&str; 2] = ["Runemastered ", "Runeforged "];
/// At least this share of uniques must have their own picture, and a base with a picture, in
/// RePoE's files. Less means RePoE answered with empty or partial data.
const MIN_ART_PERCENT: usize = 80;

const WEAPONS: &[&str] = &[
    "Bow",
    "Crossbow",
    "Dagger",
    "One Hand Mace",
    "Two Hand Mace",
    "One Hand Sword",
    "Two Hand Sword",
    "Quarterstaff",
    "Spear",
    "Staff",
    "Wand",
    "Talisman",
    "Claw",
    "Warstaff",
    "One Hand Axe",
    "Two Hand Axe",
    "Flail",
    "Trap",
];
const OFFHANDS: &[&str] = &["Buckler", "Focus", "Quiver", "Shield", "Sceptre"];
const SAME: &[&str] = &[
    "Amulet",
    "Belt",
    "Body Armour",
    "Boots",
    "Gloves",
    "Helmet",
    "Ring",
    "Charm",
    "Jewel",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogError(pub String);

impl std::fmt::Display for CatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CatalogError {}

fn cerr(m: impl Into<String>) -> CatalogError {
    CatalogError(m.into())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub name: String,
    pub base: String,
    pub item_class: String,
    pub slot: String,
    pub image_url: String,
    pub wiki_url: String,
}

pub fn class_to_slot(item_class: &str) -> String {
    let c = item_class.trim();
    if WEAPONS.contains(&c) {
        "Weapon".into()
    } else if OFFHANDS.contains(&c) {
        "Offhand".into()
    } else if c.ends_with("Flask") {
        "Flask".into()
    } else if SAME.contains(&c) {
        c.into()
    } else {
        "Other".into()
    }
}

/// `urllib.parse.quote(s, safe="_()-,.")`.
fn quote(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~()-,".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn wiki_url(name: &str) -> String {
    format!("{WIKI}{}", quote(&name.replace(' ', "_")))
}

/// Everything one refresh learns: the uniques, and picture addresses for every unique and
/// released base name (`db::key` of the name -> picture URL), for pasted items.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
    pub entries: Vec<CatalogEntry>,
    pub art: Vec<(String, String)>,
}

// --- source shapes (only the fields we use) ----------------------------------

#[derive(Deserialize, Default)]
struct TradeData {
    #[serde(default)]
    result: Vec<TradeGroup>,
}

#[derive(Deserialize, Default)]
struct TradeGroup {
    #[serde(default)]
    entries: Vec<TradeEntry>,
}

#[derive(Deserialize, Default)]
struct TradeEntry {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "type")]
    base: String,
    #[serde(default)]
    flags: TradeFlags,
}

#[derive(Deserialize, Default)]
struct TradeFlags {
    #[serde(default)]
    unique: bool,
}

#[derive(Deserialize, Default)]
struct Visual {
    #[serde(default)]
    dds_file: String,
}

#[derive(Deserialize, Default)]
struct RepoeUnique {
    #[serde(default)]
    name: String,
    #[serde(default)]
    item_class: String,
    #[serde(default)]
    is_alternate_art: bool,
    #[serde(default)]
    visual_identity: Option<Visual>,
}

#[derive(Deserialize, Default)]
struct RepoeBase {
    #[serde(default)]
    name: String,
    #[serde(default)]
    item_class: String,
    #[serde(default)]
    release_state: String,
    #[serde(default)]
    visual_identity: Option<Visual>,
}

// --- helpers ------------------------------------------------------------------

/// RePoE's picture file for a game art path: `.dds` becomes `.png`, each path segment is
/// percent-encoded, and the path keeps its case. Empty when there is no usable path.
pub fn art_url(dds_file: &str) -> String {
    let path = dds_file.trim().trim_start_matches('/');
    let Some(stem) = path
        .len()
        .checked_sub(4)
        .filter(|&i| path.is_char_boundary(i) && path[i..].eq_ignore_ascii_case(".dds"))
        .map(|i| &path[..i])
        .filter(|s| !s.is_empty())
    else {
        return String::new();
    };
    let mut out = String::from(ART_PREFIX);
    for b in stem.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out.push_str(".png");
    out
}

fn has_rune_prefix(base: &str) -> bool {
    BASE_PREFIXES.iter().any(|p| base.starts_with(p))
}

/// The first base without a rune prefix; if every base has one, the first with it removed.
fn pick_base(bases: &[String]) -> String {
    if let Some(b) = bases.iter().find(|b| !has_rune_prefix(b)) {
        return b.clone();
    }
    let first = bases.first().map(String::as_str).unwrap_or_default();
    BASE_PREFIXES
        .iter()
        .find_map(|p| first.strip_prefix(p))
        .unwrap_or(first)
        .trim()
        .to_string()
}

/// RePoE's class names, spelled the way `class_to_slot` knows them.
fn normalize_class(class: &str, base: &str) -> String {
    match class {
        "Warstaff" => "Quarterstaff".into(),
        "LifeFlask" => "Life Flask".into(),
        "ManaFlask" => "Mana Flask".into(),
        // RePoE files charms under the utility flask class.
        "UtilityFlask" if base.ends_with(" Charm") => "Charm".into(),
        "UtilityFlask" => "Utility Flask".into(),
        "TowerAugmentation" => "Tablet".into(),
        other => other.trim().into(),
    }
}

/// What the base_items file says about one base name.
struct BaseInfo {
    released: bool,
    item_class: String,
    art: String,
}

/// Base name (lowercase) -> info, preferring released entries (the first one wins).
fn index_bases(bases: BTreeMap<String, RepoeBase>) -> HashMap<String, BaseInfo> {
    let mut out: HashMap<String, BaseInfo> = HashMap::new();
    for b in bases.into_values() {
        let name = b.name.trim().to_lowercase();
        if name.is_empty() {
            continue;
        }
        let released = b.release_state == "released";
        let info = BaseInfo {
            released,
            item_class: b.item_class,
            art: b
                .visual_identity
                .map(|v| art_url(&v.dds_file))
                .unwrap_or_default(),
        };
        match out.get(&name) {
            Some(old) if old.released || !released => {}
            _ => {
                out.insert(name, info);
            }
        }
    }
    out
}

async fn get_json<T: for<'de> Deserialize<'de>>(
    http: &impl HttpGet,
    url: &str,
    what: &str,
) -> Result<T, CatalogError> {
    let (status, data) = http
        .get_json(url, &[])
        .await
        .map_err(|e| cerr(format!("{what} request failed: {e}")))?;
    if status != 200 {
        return Err(cerr(format!("{what} returned HTTP {status}")));
    }
    serde_json::from_value(data).map_err(|e| cerr(format!("{what} returned unexpected data: {e}")))
}

pub async fn fetch_catalog(http: &impl HttpGet) -> Result<Catalog, CatalogError> {
    let trade: TradeData = get_json(http, TRADE_ITEMS_URL, "trade data").await?;
    let uniques: BTreeMap<String, RepoeUnique> =
        get_json(http, UNIQUES_URL, "RePoE uniques").await?;
    let bases: BTreeMap<String, RepoeBase> =
        get_json(http, BASE_ITEMS_URL, "RePoE base items").await?;
    let (catalog, coverage) = build_catalog(trade, uniques, bases)?;
    coverage.check()?;
    Ok(catalog)
}

/// How many of the uniques RePoE's two files had pictures for.
struct Coverage {
    total: usize,
    unique_art: usize,
    base_art: usize,
}

impl Coverage {
    fn check(&self) -> Result<(), CatalogError> {
        for (what, found) in [("uniques", self.unique_art), ("base items", self.base_art)] {
            if found * 100 < self.total * MIN_ART_PERCENT {
                return Err(cerr(format!(
                    "RePoE {what} had pictures for only {found} of {} uniques; looks incomplete",
                    self.total
                )));
            }
        }
        Ok(())
    }
}

fn build_catalog(
    trade: TradeData,
    uniques: BTreeMap<String, RepoeUnique>,
    bases: BTreeMap<String, RepoeBase>,
) -> Result<(Catalog, Coverage), CatalogError> {
    // Unique name -> every base the trade list gives it, in order (first spelling of the name wins).
    let mut order: Vec<(String, Vec<String>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for e in trade.result.into_iter().flat_map(|g| g.entries) {
        let name = e.name.trim();
        if !e.flags.unique || name.is_empty() || name.eq_ignore_ascii_case("INCOMPLETE") {
            continue;
        }
        let i = *index.entry(name.to_lowercase()).or_insert_with(|| {
            order.push((name.to_string(), Vec::new()));
            order.len() - 1
        });
        let base = e.base.trim();
        if !base.is_empty() {
            order[i].1.push(base.to_string());
        }
    }
    if order.is_empty() {
        return Err(cerr("trade data returned no uniques"));
    }

    // RePoE unique name (lowercase) -> (class, art); alternate-art copies are ignored.
    let mut repoe: BTreeMap<String, (String, String)> = BTreeMap::new();
    for u in uniques.into_values() {
        let name = u.name.trim().to_lowercase();
        if u.is_alternate_art || name.is_empty() {
            continue;
        }
        let art = u
            .visual_identity
            .map(|v| art_url(&v.dds_file))
            .unwrap_or_default();
        repoe.entry(name).or_insert((u.item_class, art));
    }
    let base_info = index_bases(bases);

    let mut art: Vec<(String, String)> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut add_art = |name: &str, url: &str| {
        if !url.is_empty() && seen.insert(key(name)) {
            art.push((key(name), url.to_string()));
        }
    };
    let mut entries = Vec::with_capacity(order.len());
    let mut coverage = Coverage {
        total: order.len(),
        unique_art: 0,
        base_art: 0,
    };
    for (name, bs) in order {
        let base = pick_base(&bs);
        let from_base = base_info.get(&base.to_lowercase());
        let from_unique = repoe.get(&name.to_lowercase());
        coverage.unique_art += usize::from(from_unique.is_some_and(|u| !u.1.is_empty()));
        coverage.base_art += usize::from(from_base.is_some_and(|b| !b.art.is_empty()));
        let raw_class = from_base
            .map(|b| b.item_class.as_str())
            .filter(|c| !c.is_empty())
            .or_else(|| from_unique.map(|u| u.0.as_str()))
            .unwrap_or_default();
        let item_class = normalize_class(raw_class, &base);
        let image_url = from_unique
            .map(|u| u.1.as_str())
            .filter(|u| !u.is_empty())
            .or_else(|| from_base.map(|b| b.art.as_str()))
            .unwrap_or_default()
            .to_string();
        add_art(&name, &image_url);
        entries.push(CatalogEntry {
            slot: class_to_slot(&item_class),
            wiki_url: wiki_url(&name),
            name,
            base,
            item_class,
            image_url,
        });
    }
    for (name, u) in &repoe {
        add_art(name, &u.1);
    }
    let mut released: Vec<(&String, &BaseInfo)> =
        base_info.iter().filter(|(_, b)| b.released).collect();
    released.sort_by(|a, b| a.0.cmp(b.0));
    for (name, b) in released {
        add_art(name, &b.art);
    }
    Ok((Catalog { entries, art }, coverage))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::fake::{Canned, FakeHttp};
    use serde_json::{Value, json};

    fn t(name: &str, base: &str) -> Value {
        json!({"type": base, "text": format!("{name} {base}"), "name": name, "flags": {"unique": true}})
    }

    fn plain(base: &str) -> Value {
        json!({"type": base, "text": base})
    }

    fn trade(entries: Vec<Value>) -> Value {
        json!({"result": [{"id": "armour", "label": "Armour", "entries": entries}]})
    }

    fn uniq(name: &str, class: &str, dds: &str, alt: bool) -> (String, Value) {
        (
            format!("{name}{alt}"),
            json!({"id": name, "name": name, "item_class": class, "is_alternate_art": alt,
                   "visual_identity": {"dds_file": dds}}),
        )
    }

    fn base(name: &str, class: &str, state: &str, dds: &str) -> (String, Value) {
        (
            format!("Metadata/{name}/{state}"),
            json!({"name": name, "item_class": class, "release_state": state,
                   "visual_identity": {"dds_file": dds}}),
        )
    }

    fn obj(rows: Vec<(String, Value)>) -> Value {
        Value::Object(rows.into_iter().collect())
    }

    /// Builds from made-up sources, skipping the completeness check.
    fn built(trade: Value, uniques: Vec<(String, Value)>, bases: Vec<(String, Value)>) -> Catalog {
        build_catalog(
            serde_json::from_value(trade).unwrap(),
            serde_json::from_value(obj(uniques)).unwrap(),
            serde_json::from_value(obj(bases)).unwrap(),
        )
        .unwrap()
        .0
    }

    fn find<'a>(c: &'a Catalog, name: &str) -> &'a CatalogEntry {
        c.entries.iter().find(|e| e.name == name).unwrap()
    }

    #[test]
    fn art_urls() {
        assert_eq!(
            art_url("Art/2DItems/Armours/BodyArmours/Basetypes/BodyDex06.dds"),
            "https://repoe-fork.github.io/poe2/Art/2DItems/Armours/BodyArmours/Basetypes/BodyDex06.png"
        );
        assert_eq!(
            art_url("Art/2DItems/Odd Dir/Mj\u{f6}lner's.DDS"),
            "https://repoe-fork.github.io/poe2/Art/2DItems/Odd%20Dir/Mj%C3%B6lner%27s.png"
        );
        assert_eq!(art_url(""), "");
        assert_eq!(art_url("Art/x.png"), "");
        assert_eq!(art_url(".dds"), "");
    }

    #[test]
    fn rune_prefixes_and_multiple_bases() {
        assert_eq!(
            pick_base(&["Runemastered Grand Cuisses".into(), "Grand Cuisses".into()]),
            "Grand Cuisses"
        );
        assert_eq!(
            pick_base(&[
                "Runeforged Grand Cuisses".into(),
                "Runemastered Grand Cuisses".into()
            ]),
            "Grand Cuisses"
        );
        assert_eq!(
            pick_base(&["Ruby".into(), "Emerald".into(), "Sapphire".into()]),
            "Ruby"
        );
        assert_eq!(pick_base(&[]), "");
    }

    #[tokio::test]
    async fn builds_entries_from_trade_and_repoe() {
        let tr = trade(vec![
            t("Ab Aeterno", "Runemastered Grand Cuisses"),
            t("Ab Aeterno", "Grand Cuisses"),
            t("Ab Aeterno", "Runeforged Grand Cuisses"),
            t("Grand Spectrum", "Ruby"),
            t("Grand Spectrum", "Emerald"),
            t("Mj\u{f6}lner", "Runeforged Ancestral Hammer"),
            t("INCOMPLETE", "Heavy Bow"),
            t("Headhunter", "Heavy Belt"),
            t("headhunter", "Other Belt"),
            t("No Art", "Mystery Base"),
            t("Base Art", "Slipstrike Vest"),
            plain("Crimson Amulet"),
        ]);
        let uniques = vec![
            uniq(
                "Ab Aeterno",
                "Boots",
                "Art/2DItems/Boots/Uniques/AbAeterno.dds",
                false,
            ),
            uniq(
                "Ab Aeterno",
                "Boots",
                "Art/2DItems/Boots/Uniques/AbAeternoAlt.dds",
                true,
            ),
            uniq(
                "Headhunter",
                "Belt",
                "Art/2DItems/Belts/Uniques/Headhunter.dds",
                false,
            ),
        ];
        let bases = vec![
            base(
                "Grand Cuisses",
                "Boots",
                "released",
                "Art/2DItems/Boots/Basetypes/Cuisses.dds",
            ),
            base(
                "Ruby",
                "Jewel",
                "released",
                "Art/2DItems/Jewels/RubyJewel.dds",
            ),
            base(
                "Ancestral Hammer",
                "Two Hand Mace",
                "released",
                "Art/2DItems/Weapons/Hammer.dds",
            ),
            base(
                "Heavy Belt",
                "Belt",
                "released",
                "Art/2DItems/Belts/Heavy.dds",
            ),
            base(
                "Slipstrike Vest",
                "Body Armour",
                "released",
                "Art/2DItems/Armours/BodyDex06.dds",
            ),
            base(
                "Studded Vest",
                "Body Armour",
                "released",
                "Art/2DItems/Armours/BodyDex06.dds",
            ),
            base(
                "Cut Base",
                "Belt",
                "unreleased",
                "Art/2DItems/Belts/Cut.dds",
            ),
        ];
        let c = built(tr, uniques, bases);
        let names: Vec<_> = c.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Ab Aeterno",
                "Grand Spectrum",
                "Mj\u{f6}lner",
                "Headhunter",
                "No Art",
                "Base Art"
            ]
        );
        let ab = find(&c, "Ab Aeterno");
        assert_eq!(
            (ab.base.as_str(), ab.item_class.as_str(), ab.slot.as_str()),
            ("Grand Cuisses", "Boots", "Boots")
        );
        // unique art wins over base art; the alternate-art copy is ignored
        assert_eq!(
            ab.image_url,
            "https://repoe-fork.github.io/poe2/Art/2DItems/Boots/Uniques/AbAeterno.png"
        );
        assert_eq!(ab.wiki_url, "https://www.poe2wiki.net/wiki/Ab_Aeterno");
        let gs = find(&c, "Grand Spectrum");
        assert_eq!((gs.base.as_str(), gs.slot.as_str()), ("Ruby", "Jewel"));
        // base art is the fallback
        assert!(gs.image_url.ends_with("/Art/2DItems/Jewels/RubyJewel.png"));
        let mj = find(&c, "Mj\u{f6}lner");
        assert_eq!(
            (mj.base.as_str(), mj.slot.as_str()),
            ("Ancestral Hammer", "Weapon")
        );
        // first spelling and first base win when names repeat
        assert_eq!(find(&c, "Headhunter").base, "Heavy Belt");
        // nothing known: empty class and picture, "Other" slot
        let na = find(&c, "No Art");
        assert_eq!(
            (
                na.item_class.as_str(),
                na.slot.as_str(),
                na.image_url.as_str()
            ),
            ("", "Other", "")
        );
        // pasted-item lookups: uniques and released bases only, keyed by lowercase name
        let art: HashMap<_, _> = c.art.iter().cloned().collect();
        assert!(art["ab aeterno"].ends_with("AbAeterno.png"));
        assert!(art["slipstrike vest"].ends_with("BodyDex06.png"));
        assert_eq!(art["slipstrike vest"], art["studded vest"]);
        assert!(!art.contains_key("cut base"));
        assert!(!art.contains_key("no art"));
        assert_eq!(art.len(), c.art.len(), "no duplicate keys");
    }

    #[tokio::test]
    async fn class_names_map_to_slots() {
        let tr = trade(vec![
            t("A", "Life Base"),
            t("B", "Ruby Charm"),
            t("C", "Heavy Staff"),
            t("D", "Util Base"),
            t("E", "Sceptre Base"),
        ]);
        let bases = vec![
            base("Life Base", "LifeFlask", "released", "Art/a.dds"),
            base("Ruby Charm", "UtilityFlask", "released", "Art/b.dds"),
            base("Heavy Staff", "Warstaff", "released", "Art/c.dds"),
            base("Util Base", "UtilityFlask", "released", "Art/d.dds"),
            base("Sceptre Base", "Sceptre", "released", "Art/e.dds"),
        ];
        let c = built(tr, vec![], bases);
        let got: Vec<_> = c
            .entries
            .iter()
            .map(|e| (e.item_class.as_str(), e.slot.as_str()))
            .collect();
        assert_eq!(
            got,
            [
                ("Life Flask", "Flask"),
                ("Charm", "Charm"),
                ("Quarterstaff", "Weapon"),
                ("Utility Flask", "Flask"),
                ("Sceptre", "Offhand")
            ]
        );
    }

    #[tokio::test]
    async fn class_falls_back_to_repoe_uniques() {
        let tr = trade(vec![t("Lonely", "Unknown Base")]);
        let uniques = vec![uniq("Lonely", "Amulet", "Art/l.dds", false)];
        let c = built(tr, uniques, vec![]);
        assert_eq!(c.entries[0].item_class, "Amulet");
        assert_eq!(c.entries[0].slot, "Amulet");
    }

    #[tokio::test]
    async fn released_base_preferred_over_others_of_the_same_name() {
        let tr = trade(vec![t("X", "Twin")]);
        let bases = vec![
            base("Twin", "Belt", "legacy", "Art/old.dds"),
            base("Twin", "Ring", "released", "Art/new.dds"),
        ];
        let c = built(tr, vec![], bases);
        assert_eq!(c.entries[0].item_class, "Ring");
        assert!(c.entries[0].image_url.ends_with("/Art/new.png"));
    }

    #[tokio::test]
    async fn errors_become_plain_catalog_errors() {
        let http = FakeHttp::new(vec![Canned::Json(500, json!({}))]);
        assert_eq!(
            fetch_catalog(&http).await.unwrap_err().0,
            "trade data returned HTTP 500"
        );
        let http = FakeHttp::new(vec![Canned::Fail("boom".into())]);
        assert!(
            fetch_catalog(&http)
                .await
                .unwrap_err()
                .0
                .starts_with("trade data request failed")
        );
        let http = FakeHttp::new(vec![
            Canned::Json(200, trade(vec![t("A", "B")])),
            Canned::Json(404, Value::Null),
        ]);
        assert_eq!(
            fetch_catalog(&http).await.unwrap_err().0,
            "RePoE uniques returned HTTP 404"
        );
        let http = FakeHttp::new(vec![
            Canned::Json(200, trade(vec![t("A", "B")])),
            Canned::Json(200, json!({})),
            Canned::Json(503, Value::Null),
        ]);
        assert_eq!(
            fetch_catalog(&http).await.unwrap_err().0,
            "RePoE base items returned HTTP 503"
        );
    }

    #[tokio::test]
    async fn empty_or_partial_repoe_data_is_refused() {
        let names = ["A", "B", "C", "D", "E"];
        let tr = || trade(names.iter().map(|n| t(n, &format!("{n} Base"))).collect());
        let uniques = |count: usize| {
            let rows = names.iter().take(count);
            obj(rows.map(|n| uniq(n, "Ring", "Art/u.dds", false)).collect())
        };
        let bases = |count: usize| {
            let rows = names.iter().take(count);
            obj(rows
                .map(|n| base(&format!("{n} Base"), "Ring", "released", "Art/b.dds"))
                .collect())
        };
        let fetch = async |u: Value, b: Value| {
            let http = FakeHttp::new(vec![
                Canned::Json(200, tr()),
                Canned::Json(200, u),
                Canned::Json(200, b),
            ]);
            fetch_catalog(&http).await
        };
        // 4 of 5 is exactly enough
        assert_eq!(fetch(uniques(4), bases(4)).await.unwrap().entries.len(), 5);
        assert_eq!(
            fetch(uniques(3), bases(5)).await.unwrap_err().0,
            "RePoE uniques had pictures for only 3 of 5 uniques; looks incomplete"
        );
        assert_eq!(
            fetch(uniques(5), bases(0)).await.unwrap_err().0,
            "RePoE base items had pictures for only 0 of 5 uniques; looks incomplete"
        );
    }

    #[tokio::test]
    async fn malformed_json_is_an_error() {
        let http = FakeHttp::new(vec![Canned::Json(200, json!({"result": "nope"}))]);
        assert!(
            fetch_catalog(&http)
                .await
                .unwrap_err()
                .0
                .starts_with("trade data returned unexpected data")
        );
        let http = FakeHttp::new(vec![
            Canned::Json(200, trade(vec![t("A", "B")])),
            Canned::Json(200, json!([1, 2])),
        ]);
        assert!(
            fetch_catalog(&http)
                .await
                .unwrap_err()
                .0
                .starts_with("RePoE uniques returned unexpected data")
        );
        let http = FakeHttp::new(vec![
            Canned::Json(200, trade(vec![plain("Crimson Amulet")])),
            Canned::Json(200, json!({})),
            Canned::Json(200, json!({})),
        ]);
        assert_eq!(
            fetch_catalog(&http).await.unwrap_err().0,
            "trade data returned no uniques"
        );
    }

    #[test]
    fn wiki_links_are_still_built_from_the_name() {
        assert_eq!(
            wiki_url("Kalandra's Touch"),
            "https://www.poe2wiki.net/wiki/Kalandra%27s_Touch"
        );
    }

    #[test]
    fn class_to_slot_table() {
        let cases = [
            ("One Hand Mace", "Weapon"),
            ("Two Hand Sword", "Weapon"),
            ("Bow", "Weapon"),
            ("Talisman", "Weapon"),
            ("Quarterstaff", "Weapon"),
            ("Quiver", "Offhand"),
            ("Focus", "Offhand"),
            ("Shield", "Offhand"),
            ("Sceptre", "Offhand"),
            ("Life Flask", "Flask"),
            ("Mana Flask", "Flask"),
            ("Charm", "Charm"),
            ("Jewel", "Jewel"),
            ("Body Armour", "Body Armour"),
            ("Helmet", "Helmet"),
            ("Tablet", "Other"),
            ("Relic", "Other"),
        ];
        for (cls, slot) in cases {
            assert_eq!(class_to_slot(cls), slot, "{cls}");
        }
    }

    /// Hits the real servers: `cargo test --lib live -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn live_catalog_from_trade_and_repoe() {
        let http = crate::sources::ReqwestHttp::new().unwrap();
        let c = fetch_catalog(&http).await.unwrap();
        assert!(c.entries.len() >= 400, "only {} entries", c.entries.len());
        let with_art = c.entries.iter().filter(|e| !e.image_url.is_empty()).count();
        assert!(
            with_art * 100 >= c.entries.len() * 95,
            "{with_art} of {} have pictures",
            c.entries.len()
        );
        assert!(
            c.entries
                .iter()
                .all(|e| e.image_url.is_empty() || e.image_url.starts_with(ART_PREFIX))
        );
        let ab = find(&c, "Ab Aeterno");
        assert_eq!(ab.base, "Grand Cuisses");
        assert_eq!(ab.slot, "Boots");
        assert!(c.art.len() > c.entries.len());
    }
}
