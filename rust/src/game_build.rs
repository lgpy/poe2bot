//! Read PoE2's native build-planner files (.build JSON, what Maxroll's planner exports).
//!
//! Each entry in `inventory_slots` is one item for one stage; stages are told apart by
//! `level_interval`. Uniques carry `unique_name`; the first line of `additional_text`
//! is the base type, wrapped in display markup like `<rgb(..)>{<b>{...}}`.

use crate::classes::from_game_id;
use crate::pob::{Counter, ParsedBuild, PobError, UniqueNeed, slot_rank};
use serde_json::Value;
use std::collections::HashMap;

const NOT_BUILD: &str = "That file doesn't look like a PoE2 .build or Path of Building file.";

fn map_slot(key: &str) -> &'static str {
    match key {
        "Helm" => "Helmet",
        "BodyArmour" => "Body Armour",
        "Gloves" => "Gloves",
        "Boots" => "Boots",
        "Amulet" => "Amulet",
        "Belt" => "Belt",
        "Ring" => "Ring",
        "Weapon" => "Weapon",
        "Offhand" => "Offhand",
        "Trinket" => "Charm",
        "Flask" => "Flask",
        "Jewel" => "Jewel",
        _ => "Other",
    }
}

pub fn looks_like_build_file(text: &str) -> bool {
    text.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n'])
        .starts_with('{')
}

fn slot(inventory_id: &str) -> &'static str {
    map_slot(inventory_id.trim_end_matches(|c: char| c.is_ascii_digit()))
}

/// Remove `<...>{` display-markup openers (no `<`/`>` inside the angle brackets).
fn strip_markup_openers(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with('<')
            && let Some(close) = s[i + 1..].find(['<', '>'])
        {
            let end = i + 1 + close;
            if s[end..].starts_with(">{") {
                i = end + 2;
                continue;
            }
        }
        let Some(c) = s[i..].chars().next() else {
            break;
        };
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// Remove a trailing ` (...Base)` suffix, where the parentheses hold no nested parens.
fn strip_base_suffix(plain: &str) -> String {
    if let Some(body) = plain.strip_suffix("Base)")
        && let Some(open) = body.rfind('(')
        && !body[open + 1..].contains(')')
    {
        return body[..open].trim_end().to_string();
    }
    plain.to_string()
}

fn base(additional_text: &str, unique_name: &str) -> String {
    let text = additional_text.replace('\r', "");
    let first = text.split('\n').next().unwrap_or("");
    let plain = strip_markup_openers(first).replace(['{', '}'], "");
    let plain = plain.trim();
    let plain = strip_base_suffix(plain);
    let plain = plain.trim();
    if plain.to_lowercase() == unique_name.to_lowercase() {
        String::new()
    } else {
        plain.to_string()
    }
}

fn str_field(entry: &serde_json::Map<String, Value>, key: &str) -> String {
    match entry.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// Hosts a .build file's `"link"` may point to (Maxroll's planner and Mobalytics write their
/// own link there).
pub const BUILD_FILE_LINK_HOSTS: [&str; 4] = [
    "maxroll.gg",
    "www.maxroll.gg",
    "mobalytics.gg",
    "www.mobalytics.gg",
];

fn is_id(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The .build file's string `"link"` field, if it is a known build page:
/// - Maxroll planner: `https://maxroll.gg/poe2/planner/<id>`
/// - Mobalytics: `https://mobalytics.gg/poe-2/builds/<slug>` or
///   `https://mobalytics.gg/poe-2/profile/<user>/builds/<slug>`
///
/// `www.` is allowed; every path part and an optional fragment must be `[A-Za-z0-9_-]`.
/// Normalized without `www.`, query string or trailing slash; anything else is refused.
pub fn build_file_link(text: &str) -> Option<String> {
    let data: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let link = data.get("link")?.as_str()?;
    let checked = crate::sources::https_link_on(link, &BUILD_FILE_LINK_HOSTS)?;
    let u = url::Url::parse(&checked).ok()?;
    let path = u.path().strip_suffix('/').unwrap_or(u.path());
    let host = u.host_str()?.trim_start_matches("www.");
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let ok = match (host, parts.as_slice()) {
        ("maxroll.gg", ["poe2", "planner", id]) => is_id(id, 64),
        ("mobalytics.gg", ["poe-2", "builds", slug]) => is_id(slug, 128),
        ("mobalytics.gg", ["poe-2", "profile", user, "builds", slug]) => {
            is_id(user, 64) && is_id(slug, 128)
        }
        _ => false,
    };
    if !ok {
        return None;
    }
    let mut out = format!("https://{host}/{}", parts.join("/"));
    match u.fragment() {
        None | Some("") => {}
        Some(f) if is_id(f, 64) => {
            out.push('#');
            out.push_str(f);
        }
        Some(_) => return None,
    }
    Some(out)
}

pub fn parse_build_file(text: &str) -> Result<ParsedBuild, PobError> {
    let not_build = || PobError(NOT_BUILD.to_string());
    let data: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| not_build())?;
    let Some(obj) = data.as_object() else {
        return Err(not_build());
    };
    let entries = data
        .get("inventory_slots")
        .and_then(Value::as_array)
        .ok_or_else(not_build)?;

    // stage (level_interval) -> counts; insertion-ordered
    let mut stages: Vec<(String, Counter)> = Vec::new();
    let mut base_of: HashMap<String, String> = HashMap::new();
    let mut slot_of: HashMap<String, String> = HashMap::new();
    for entry in entries {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        let name = str_field(entry, "unique_name").trim().to_string();
        if name.is_empty() {
            continue;
        }
        let stage = match entry.get("level_interval") {
            Some(Value::Array(a)) => Value::Array(a.clone()).to_string(),
            _ => "[]".to_string(),
        };
        let idx = match stages.iter().position(|(k, _)| *k == stage) {
            Some(i) => i,
            None => {
                stages.push((stage, Counter::default()));
                stages.len() - 1
            }
        };
        stages[idx].1.add(&name);
        slot_of
            .entry(name.clone())
            .or_insert_with(|| slot(&str_field(entry, "inventory_id")).to_string());
        let b = base(&str_field(entry, "additional_text"), &name);
        if !b.is_empty() && base_of.get(&name).is_none_or(|x| x.is_empty()) {
            base_of.insert(name, b);
        }
    }

    let mut totals = Counter::default();
    for (_, c) in &stages {
        totals.max_with(c); // max per unique across stages
    }
    let mut needs: Vec<UniqueNeed> = totals
        .iter()
        .map(|(n, c)| UniqueNeed {
            name: n.to_string(),
            base: base_of.get(n).cloned().unwrap_or_default(),
            slot: slot_of[n].clone(),
            count: c,
        })
        .collect();
    needs.sort_by_key(|u| (slot_rank(&u.slot), u.name.to_lowercase()));
    let name = str_field(obj, "name").trim().to_string();
    let name = if name.is_empty() {
        "Unnamed build".to_string()
    } else {
        name
    };
    let (class_name, ascendancy) = from_game_id(&str_field(obj, "ascendancy"));
    Ok(ParsedBuild {
        default_name: name,
        uniques: needs,
        class_name,
        ascendancy,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const STAGE1: [i64; 2] = [95, 95];
    const STAGE2: [i64; 2] = [96, 100];

    fn slot(inv: &str, interval: [i64; 2], text: &str, unique: Option<&str>, x: i64) -> Value {
        let mut s = json!({"inventory_id": inv, "slot_x": x, "slot_y": 0, "level_interval": interval, "additional_text": text});
        if let Some(u) = unique {
            s["unique_name"] = json!(u);
        }
        s
    }

    fn sample() -> Value {
        json!({
            "name": "Minion Army Spirit Walker",
            "author": "Unknown Author",
            "ascendancy": "Huntress2",
            "passives": [],
            "skills": [],
            "inventory_slots": [
                slot("Flask1", STAGE1, "Gargantuan Life Flask\r\n\r\n<b>{<m>{Stat Priority}}", Some("Blood of the Warrior"), 0),
                slot("Weapon1", STAGE1, "<rgb(175, 96, 37)>{<b>{<m>{Trenchtimbre}}}\r\n\r\nnotes", Some("Trenchtimbre"), 0),
                slot("Ring2", STAGE1, "Pearl Ring\r\n\r\nstuff", Some("Evergrasping Ring"), 0),
                slot("Ring1", STAGE1, "Topaz Ring\r\nrare ring notes", None, 0),
                slot("Trinket1", STAGE1, "Thawing Charm\r\n...", Some("Nascent Hope"), 3),
                slot("Helm1", STAGE1, "<rgb(162, 207, 251)>{<b>{<m>{Runeforged Kamasan Tiara (Int Base)}}}\r\n", None, 0),
                slot("Flask1", STAGE2, "Gargantuan Life Flask\r\n", Some("Blood of the Warrior"), 0),
                slot("Weapon1", STAGE2, "<rgb(175, 96, 37)>{<b>{<m>{Trenchtimbre}}}", Some("Trenchtimbre"), 0),
                slot("Ring1", STAGE2, "Ring", Some("Kalandra's Touch"), 0),
                slot("Trinket1", STAGE2, "Thawing Charm", Some("Nascent Hope"), 3),
                slot("Trinket1", STAGE2, "Golden Charm", Some("Rite of Passage"), 4),
                slot("Weapon2", STAGE2, "Grand Spear (Str/Dex Base)", None, 0),
            ],
        })
    }

    fn need(name: &str, base: &str, slot: &str, count: u32) -> UniqueNeed {
        UniqueNeed {
            name: name.into(),
            base: base.into(),
            slot: slot.into(),
            count,
        }
    }

    fn find(p: &ParsedBuild, name: &str) -> UniqueNeed {
        p.uniques.iter().find(|u| u.name == name).unwrap().clone()
    }

    #[test]
    fn reads_sample_uniques_across_stages() {
        let parsed = parse_build_file(&sample().to_string()).unwrap();
        let mut names: Vec<&str> = parsed.uniques.iter().map(|u| u.name.as_str()).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "Blood of the Warrior",
                "Evergrasping Ring",
                "Kalandra's Touch",
                "Nascent Hope",
                "Rite of Passage",
                "Trenchtimbre"
            ]
        );
        assert_eq!(
            find(&parsed, "Blood of the Warrior"),
            need("Blood of the Warrior", "Gargantuan Life Flask", "Flask", 1)
        );
        assert_eq!(
            find(&parsed, "Evergrasping Ring"),
            need("Evergrasping Ring", "Pearl Ring", "Ring", 1)
        );
        assert_eq!(
            find(&parsed, "Kalandra's Touch"),
            need("Kalandra's Touch", "Ring", "Ring", 1)
        );
        assert_eq!(
            find(&parsed, "Rite of Passage"),
            need("Rite of Passage", "Golden Charm", "Charm", 1)
        );
        assert_eq!(parsed.default_name, "Minion Army Spirit Walker");
    }

    #[test]
    fn base_unknown_when_text_only_repeats_the_unique_name() {
        let parsed = parse_build_file(&sample().to_string()).unwrap();
        assert_eq!(
            find(&parsed, "Trenchtimbre"),
            need("Trenchtimbre", "", "Weapon", 1)
        );
    }

    #[test]
    fn same_unique_twice_in_one_stage_counts_two_not_across_stages() {
        let data = json!({"name": "x", "inventory_slots": [
            slot("Ring1", STAGE1, "Gold Ring", Some("Ventor's Gamble"), 0),
            slot("Ring2", STAGE1, "Gold Ring", Some("Ventor's Gamble"), 0),
            slot("Ring1", STAGE2, "Gold Ring", Some("Ventor's Gamble"), 0),
            slot("Ring2", STAGE2, "Gold Ring", Some("Ventor's Gamble"), 0),
        ]});
        assert_eq!(
            parse_build_file(&data.to_string()).unwrap().uniques,
            vec![need("Ventor's Gamble", "Gold Ring", "Ring", 2)]
        );
    }

    #[test]
    fn slot_mapping() {
        let invs = [
            "Helm1",
            "BodyArmour1",
            "Gloves1",
            "Boots1",
            "Amulet1",
            "Belt1",
            "Weapon1",
            "Offhand1",
            "Weapon2",
            "Offhand2",
            "Trinket1",
            "Flask1",
            "Mystery1",
        ];
        let slots: Vec<Value> = invs
            .iter()
            .map(|inv| slot(inv, STAGE1, "Base", Some(&format!("U {inv}")), 0))
            .collect();
        let data = json!({"name": "x", "inventory_slots": slots});
        let parsed = parse_build_file(&data.to_string()).unwrap();
        let want = [
            ("Helm1", "Helmet"),
            ("BodyArmour1", "Body Armour"),
            ("Gloves1", "Gloves"),
            ("Boots1", "Boots"),
            ("Amulet1", "Amulet"),
            ("Belt1", "Belt"),
            ("Weapon1", "Weapon"),
            ("Offhand1", "Offhand"),
            ("Weapon2", "Weapon"),
            ("Offhand2", "Offhand"),
            ("Trinket1", "Charm"),
            ("Flask1", "Flask"),
            ("Mystery1", "Other"),
        ];
        assert_eq!(parsed.uniques.len(), want.len());
        for (inv, s) in want {
            assert_eq!(find(&parsed, &format!("U {inv}")).slot, s, "{inv}");
        }
    }

    #[test]
    fn bom_and_detection() {
        let text = format!("\u{feff}{}", sample());
        assert!(looks_like_build_file(&text));
        assert!(!looks_like_build_file("eNrtfQlz2zq"));
        assert_eq!(
            parse_build_file(&text).unwrap().default_name,
            "Minion Army Spirit Walker"
        );
    }

    #[test]
    fn garbage_raises() {
        for bad in [
            "{",
            "[]",
            "{\"name\": \"x\"}",
            "{\"inventory_slots\": \"nope\"}",
        ] {
            let e = parse_build_file(bad).unwrap_err();
            assert_eq!(
                e.0,
                "That file doesn't look like a PoE2 .build or Path of Building file."
            );
        }
    }

    #[test]
    fn link_field_only_from_maxroll() {
        let with = |link: Value| {
            let mut d = sample();
            d["link"] = link;
            build_file_link(&format!("\u{feff}{d}"))
        };
        assert_eq!(
            with(json!("https://maxroll.gg/poe2/planner/abc123")).as_deref(),
            Some("https://maxroll.gg/poe2/planner/abc123")
        );
        // www, trailing slash and query are normalized away; a simple fragment is kept
        assert_eq!(
            with(json!("https://www.maxroll.gg/poe2/planner/x_Y-9/?utm=1#2")).as_deref(),
            Some("https://maxroll.gg/poe2/planner/x_Y-9#2")
        );
        assert_eq!(
            with(json!("https://MAXROLL.gg/poe2/planner/ab#")).as_deref(),
            Some("https://maxroll.gg/poe2/planner/ab")
        );
        // Mobalytics build pages (the real link from a Mobalytics .build export)
        assert_eq!(
            with(json!("https://mobalytics.gg/poe-2/builds/ice-shot-deadeye")).as_deref(),
            Some("https://mobalytics.gg/poe-2/builds/ice-shot-deadeye")
        );
        assert_eq!(
            with(json!(
                "https://www.mobalytics.gg/poe-2/profile/some-user/builds/my_build/?x=1"
            ))
            .as_deref(),
            Some("https://mobalytics.gg/poe-2/profile/some-user/builds/my_build")
        );
        for bad in [
            json!("https://mobalytics.gg/"),
            json!("https://mobalytics.gg/poe-2/builds/"),
            json!("https://mobalytics.gg/poe-2/tier-list"),
            json!("https://mobalytics.gg/poe-2/builds/a/extra"),
            json!("https://mobalytics.gg/poe-2/builds/a%20b"),
            json!("https://mobalytics.gg.evil.example/poe-2/builds/x"),
            json!("https://maxroll.gg/poe-2/builds/x"),
            json!("https://mobalytics.gg/poe2/planner/x"),
            json!("https://maxroll.gg/"),
            json!("https://maxroll.gg/poe2/planner/"),
            json!("https://maxroll.gg/poe2/build-guides/abc"),
            json!("https://maxroll.gg/poe2/planner/abc/extra"),
            json!("https://maxroll.gg/poe2/planner/a%20b"),
            json!("https://maxroll.gg/poe2/planner/abc#x\"onmouseover"),
            json!("https://maxroll.gg/poe2/planner/abc#a/b"),
            json!("http://maxroll.gg/poe2/planner/abc"),
            json!("https://maxroll.gg.evil.example/x"),
            json!("https://evil.example/maxroll.gg"),
            json!("https://user@maxroll.gg/x"),
            json!("https://maxroll.gg:8443/x"),
            json!("javascript:alert(1)"),
            json!("https://pobb.in/AbC"),
            json!(42),
            json!(null),
        ] {
            assert_eq!(with(bad.clone()), None, "{bad}");
        }
        assert_eq!(build_file_link(&sample().to_string()), None); // no link field
        assert_eq!(build_file_link("not json"), None);
    }

    #[test]
    fn game_build_class_and_ascendancy() {
        let p = parse_build_file(
            &json!({"name": "x", "ascendancy": "Huntress2", "inventory_slots": []}).to_string(),
        )
        .unwrap();
        assert_eq!(
            (p.class_name.as_str(), p.ascendancy.as_str()),
            ("Huntress", "Spirit Walker")
        );
        let p = parse_build_file(&json!({"name": "x", "inventory_slots": []}).to_string()).unwrap();
        assert_eq!((p.class_name.as_str(), p.ascendancy.as_str()), ("", ""));
    }
}
