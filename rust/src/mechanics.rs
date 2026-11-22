//! Mechanics players can say they're farming (/farming). Edit this list when the league changes.
//! Order here is the order shown in the dropdown and used to break ties in /farms.
//! Every mechanic needs an icon (an emoji) in ICONS.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

pub const MECHANICS: [&str; 10] = [
    "Breach",
    "Delirium",
    "Ritual",
    "Expedition",
    "Abyss",
    "Essences",
    "Trial of the Sekhemas",
    "Trial of Chaos",
    "Vaal temple",
    "Runes of Aldur",
];

/// Mechanics that were renamed: (old name, new name). Players' farms move to the new name.
pub const RENAMED: [(&str, &str); 1] = [("Vaal temple / Incursion", "Vaal temple")];

pub const ICONS: [(&str, &str); 10] = [
    ("Breach", "🖐️"),
    ("Delirium", "🌫️"),
    ("Ritual", "🩸"),
    ("Expedition", "⛏️"),
    ("Abyss", "🕳️"),
    ("Essences", "🔮"),
    ("Trial of the Sekhemas", "🏜️"),
    ("Trial of Chaos", "🎲"),
    ("Vaal temple", "\u{1F6D5}"),
    ("Runes of Aldur", "🗿"),
];

/// Game icons uploaded to the server as custom emojis ("<:name:id>").
static CUSTOM: LazyLock<RwLock<HashMap<String, String>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

pub fn set_custom_icons(mapping: HashMap<String, String>) {
    let mut g = CUSTOM.write().unwrap_or_else(|e| e.into_inner());
    *g = mapping;
}

/// The game icon if it's on the server, else the plain emoji.
pub fn icon(mechanic: &str) -> String {
    let g = CUSTOM.read().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = g.get(mechanic)
        && !c.is_empty()
    {
        return c.clone();
    }
    ICONS
        .iter()
        .find(|(k, _)| *k == mechanic)
        .map(|(_, v)| v.to_string())
        .unwrap_or_default()
}

#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mechanic_has_an_icon() {
        for m in MECHANICS {
            assert!(ICONS.iter().any(|(k, _)| *k == m));
        }
        assert_eq!(MECHANICS.len(), ICONS.len());
    }

    #[test]
    fn icon_values_are_exact() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_custom_icons(HashMap::new());
        assert_eq!(icon("Breach"), "\u{1F590}\u{FE0F}");
        assert_eq!(icon("Delirium"), "\u{1F32B}\u{FE0F}");
        assert_eq!(icon("Expedition"), "\u{26CF}\u{FE0F}");
        assert_eq!(icon("Abyss"), "\u{1F573}\u{FE0F}");
        assert_eq!(icon("Trial of the Sekhemas"), "\u{1F3DC}\u{FE0F}");
        assert_eq!(icon("Ritual"), "\u{1FA78}");
        assert_eq!(icon("Runes of Aldur"), "\u{1F5FF}");
        assert_eq!(icon("Essences"), "\u{1F52E}");
        assert_eq!(icon("Trial of Chaos"), "\u{1F3B2}");
        assert_eq!(icon("Vaal temple"), "\u{1F6D5}");
        assert_eq!(icon("Unknown"), "");
    }

    #[test]
    fn custom_icons_override_and_reset() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_custom_icons(HashMap::from([(
            "Breach".to_string(),
            "<:breach:1>".to_string(),
        )]));
        assert_eq!(icon("Breach"), "<:breach:1>");
        assert_eq!(icon("Ritual"), "\u{1FA78}");
        set_custom_icons(HashMap::new());
        assert_eq!(icon("Breach"), "\u{1F590}\u{FE0F}");
    }
}
