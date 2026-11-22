//! PoE2 classes and their ascendancies.
//!
//! Order matters: the game (and Maxroll .build files) name ascendancies "<Class><N>", N counting
//! from 1 in this order. Source: PathOfBuilding-PoE2 src/TreeData/0_5/tree.json.
//! Duelist and Shadow (PoE2 1.0, December 2026) are from the announcements, before PoB2 had
//! their data: check their ascendancy names and order against the 1.0 tree data once it ships.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

pub const CLASSES: [(&str, &[&str]); 10] = [
    ("Ranger", &["Deadeye", "Pathfinder"]),
    ("Huntress", &["Amazon", "Spirit Walker", "Ritualist"]),
    ("Warrior", &["Titan", "Warbringer", "Smith of Kitava"]),
    (
        "Mercenary",
        &["Tactician", "Witchhunter", "Gemling Legionnaire"],
    ),
    ("Druid", &["Oracle", "Shaman"]),
    (
        "Witch",
        &["Infernalist", "Blood Mage", "Lich", "Abyssal Lich"],
    ),
    (
        "Sorceress",
        &["Stormweaver", "Chronomancer", "Disciple of Varashta"],
    ),
    ("Monk", &["Martial Artist", "Invoker", "Acolyte of Chayula"]),
    ("Duelist", &["Knight", "Master of Arms"]),
    ("Shadow", &["Assassin", "Infiltrator"]),
];

/// Class icons uploaded to the server as custom emojis ("<:name:id>").
static ICONS: LazyLock<RwLock<HashMap<String, String>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

pub fn set_class_icons(mapping: HashMap<String, String>) {
    let mut g = ICONS.write().unwrap_or_else(|e| e.into_inner());
    *g = mapping;
}

pub fn class_icon(class_name: &str) -> String {
    let g = ICONS.read().unwrap_or_else(|e| e.into_inner());
    g.get(class_name).cloned().unwrap_or_default()
}

/// Ascendancy name (case-insensitive, trimmed) to its class; "" if unknown.
pub fn class_of_ascendancy(ascendancy: &str) -> String {
    let a = ascendancy.trim().to_lowercase();
    for (cls, ascs) in CLASSES {
        if ascs.iter().any(|x| x.to_lowercase() == a) {
            return cls.to_string();
        }
    }
    String::new()
}

/// 'Huntress2' -> ("Huntress", "Spirit Walker"); unknown -> ("", "").
pub fn from_game_id(game_id: &str) -> (String, String) {
    let s = game_id.trim();
    if s.is_empty() {
        return (String::new(), String::new());
    }
    let lower = s.to_lowercase();
    for (cls, ascs) in CLASSES {
        if let Some(a) = ascs.iter().find(|x| x.to_lowercase() == lower) {
            return (cls.to_string(), a.to_string());
        }
    }
    // fullmatch ([A-Za-z]+?)(\d*): ASCII letters, then optional ASCII digits.
    let letters_end = s
        .char_indices()
        .find(|(_, c)| !c.is_ascii_alphabetic())
        .map_or(s.len(), |(i, _)| i);
    let (name, digits) = s.split_at(letters_end);
    if name.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return (String::new(), String::new());
    }
    let Some((cls, ascs)) = CLASSES.iter().find(|(c, _)| c.eq_ignore_ascii_case(name)) else {
        return (String::new(), String::new());
    };
    let n: usize = if digits.is_empty() {
        0
    } else {
        digits.parse().unwrap_or(usize::MAX)
    };
    let asc = if (1..=ascs.len()).contains(&n) {
        ascs[n - 1]
    } else {
        ""
    };
    (cls.to_string(), asc.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(a: &str, b: &str) -> (String, String) {
        (a.to_string(), b.to_string())
    }

    #[test]
    fn test_from_game_id() {
        assert_eq!(from_game_id("Huntress2"), p("Huntress", "Spirit Walker"));
        assert_eq!(from_game_id("Witch3"), p("Witch", "Lich"));
        assert_eq!(from_game_id("Monk1"), p("Monk", "Martial Artist"));
        assert_eq!(from_game_id("Huntress"), p("Huntress", ""));
        assert_eq!(from_game_id("Huntress9"), p("Huntress", ""));
        assert_eq!(from_game_id(""), p("", ""));
        assert_eq!(from_game_id("Nonsense7"), p("", ""));
        assert_eq!(from_game_id("Invoker"), p("Monk", "Invoker"));
    }

    #[test]
    fn from_game_id_edge_cases() {
        assert_eq!(from_game_id("  witch4 "), p("Witch", "Abyssal Lich"));
        assert_eq!(from_game_id("Witch0"), p("Witch", ""));
        assert_eq!(from_game_id("Witch99999999999999999999999"), p("Witch", ""));
        assert_eq!(from_game_id("7Witch"), p("", ""));
        assert_eq!(from_game_id("Wi tch1"), p("", ""));
        assert_eq!(from_game_id("lich"), p("Witch", "Lich"));
    }

    #[test]
    fn test_classes_table_has_all_ten() {
        let names: Vec<&str> = CLASSES.iter().map(|(c, _)| *c).collect();
        assert_eq!(
            names,
            [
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
            ]
        );
        assert_eq!(CLASSES[5].1.len(), 4);
    }

    #[test]
    fn class_of_ascendancy_works() {
        assert_eq!(class_of_ascendancy(" invoker "), "Monk");
        assert_eq!(class_of_ascendancy("Nope"), "");
    }

    #[test]
    fn class_icons_override_and_reset() {
        let _g = crate::mechanics::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        set_class_icons(HashMap::from([(
            "Monk".to_string(),
            "<:monk:2>".to_string(),
        )]));
        assert_eq!(class_icon("Monk"), "<:monk:2>");
        assert_eq!(class_icon("Witch"), "");
        set_class_icons(HashMap::new());
        assert_eq!(class_icon("Monk"), "");
    }
}
