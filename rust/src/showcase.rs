//! Item showcase: parse the text Path of Exile 2 copies for an item (Ctrl+C, or the advanced
//! Ctrl+Alt+C copy with mod tiers and roll ranges), and turn it into a Discord card.
//!
//! The raw text is what gets stored; it is parsed again whenever it is shown, so parser fixes
//! apply to old showcases too.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{b7} middle dot.

use serde::Serialize;

use crate::commands::Card;
use crate::db::Database;

/// Longest item text accepted (Discord's own limit for a long text box).
pub const MAX_TEXT: usize = 4000;
/// Longest note accepted.
pub const MAX_NOTE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
}

impl Rarity {
    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "normal" => Some(Self::Normal),
            "magic" => Some(Self::Magic),
            "rare" => Some(Self::Rare),
            "unique" => Some(Self::Unique),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Magic => "Magic",
            Self::Rare => "Rare",
            Self::Unique => "Unique",
        }
    }

    /// Card colour, the same colours the website uses.
    pub fn colour(self) -> (u8, u8, u8) {
        match self {
            Self::Normal => (200, 200, 200),
            Self::Magic => (136, 136, 255),
            Self::Rare => (226, 192, 96),
            Self::Unique => (192, 112, 46),
        }
    }
}

/// What kind of line a modifier is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ModKind {
    Explicit,
    Implicit,
    Rune,
    Enchant,
    Fractured,
    Desecrated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemMod {
    pub text: String,
    pub kind: ModKind,
    /// From the advanced copy: "(Tier: 1)".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<u32>,
    /// The text with the game's underlined words in [brackets]. Filled in for the website.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marked: Option<String>,
}

/// A property line such as "Quality: +25%".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Prop {
    pub name: String,
    pub value: String,
    /// Shown as boosted (blue) in game.
    pub augmented: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub item_class: String,
    pub rarity: Rarity,
    pub name: String,
    /// Base type when the copy names it (rare and unique items); the name for normal items;
    /// empty for magic items, whose base is part of the name.
    pub base: String,
    pub props: Vec<Prop>,
    /// "Level 70, 90 Dex"
    pub requires: String,
    pub requires_augmented: bool,
    pub sockets: String,
    pub item_level: Option<u32>,
    pub implicits: Vec<ItemMod>,
    pub mods: Vec<ItemMod>,
    pub flavour: String,
    pub corrupted: bool,
    pub fractured: bool,
    pub mirrored: bool,
    pub unidentified: bool,
}

impl Item {
    /// True when any mod is desecrated.
    pub fn desecrated(&self) -> bool {
        self.mods.iter().any(|m| m.kind == ModKind::Desecrated)
    }

    /// "Fractured, Desecrated, Corrupted" style tags.
    pub fn tags(&self) -> Vec<&'static str> {
        let mut t = Vec::new();
        if self.fractured || self.mods.iter().any(|m| m.kind == ModKind::Fractured) {
            t.push("Fractured");
        }
        if self.desecrated() {
            t.push("Desecrated");
        }
        if self.mirrored {
            t.push("Mirrored");
        }
        if self.unidentified {
            t.push("Unidentified");
        }
        if self.corrupted {
            t.push("Corrupted");
        }
        t
    }

    /// "Body Armour" from "Body Armours".
    pub fn class_singular(&self) -> String {
        singular(&self.item_class)
    }

    /// The board's slot for this item ("Body Armour", "Weapon", "Jewel", ...).
    pub fn slot(&self) -> String {
        crate::catalog::class_to_slot(&self.class_singular())
    }

    /// Names to try, in order, when looking for the base type's picture on the wiki.
    pub fn picture_names(&self) -> Vec<String> {
        if self.rarity == Rarity::Unique {
            let mut v = vec![self.name.clone()];
            if !self.base.is_empty() {
                v.push(self.base.clone());
            }
            return v;
        }
        if !self.base.is_empty() {
            return vec![self.base.clone()];
        }
        // Magic: "Potent Sapphire of Alacrity" -> "Potent Sapphire", "Sapphire".
        let head = match self.name.find(" of ") {
            Some(i) => &self.name[..i],
            None => self.name.as_str(),
        };
        let words: Vec<&str> = head.split_whitespace().collect();
        (0..words.len()).map(|i| words[i..].join(" ")).collect()
    }
}

fn singular(class: &str) -> String {
    let c = class.trim();
    match c {
        "Body Armours" => "Body Armour".into(),
        "Boots" | "Gloves" => c.into(),
        "Foci" => "Focus".into(),
        "Staves" => "Staff".into(),
        "Quarterstaves" => "Quarterstaff".into(),
        _ if c.ends_with("ies") => format!("{}y", &c[..c.len() - 3]),
        _ if c.ends_with('s') && !c.ends_with("ss") => c[..c.len() - 1].into(),
        _ => c.into(),
    }
}

/// Why a paste couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

const SEPARATOR: &str = "--------";

/// Remove roll ranges like "(71-90)" or "(-10--5)" from an advanced-copy line.
fn strip_ranges(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('(') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find(')') {
            Some(close) if is_range(&after[..close]) => {
                rest = &after[close + 1..];
            }
            _ => {
                out.push('(');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn is_range(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty()
        || !s
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
    {
        return false;
    }
    // A '-' that separates two numbers (not a leading minus sign).
    s.char_indices()
        .skip(1)
        .any(|(i, c)| c == '-' && s[..i].chars().last().is_some_and(|p| p.is_ascii_digit()))
}

/// Drop a trailing marker like " (augmented)" and say whether it was there.
fn take_suffix(line: &str, marker: &str) -> (String, bool) {
    let t = line.trim_end();
    match t.strip_suffix(marker) {
        Some(head) => (head.trim_end().to_string(), true),
        None => (t.to_string(), false),
    }
}

fn without_augmented(s: &str) -> (String, bool) {
    let had = s.contains("(augmented)");
    let cleaned = s.replace(" (augmented)", "").replace("(augmented)", "");
    (cleaned.trim().to_string(), had)
}

/// One `{ ... }` header from the advanced copy.
#[derive(Debug, Default, Clone, Copy)]
struct Header {
    kind: Option<ModKind>,
    tier: Option<u32>,
}

fn parse_header(line: &str) -> Header {
    let inner = line.trim().trim_start_matches('{').trim_end_matches('}');
    let lower = inner.to_ascii_lowercase();
    // The kind words come before the quoted mod name, which could contain anything.
    let head = lower.split('"').next().unwrap_or_default();
    let kind = if head.contains("fractured") {
        Some(ModKind::Fractured)
    } else if head.contains("desecrated") {
        Some(ModKind::Desecrated)
    } else if head.contains("implicit") {
        Some(ModKind::Implicit)
    } else if head.contains("rune") {
        Some(ModKind::Rune)
    } else if head.contains("enchant") {
        Some(ModKind::Enchant)
    } else {
        None
    };
    let tier = lower.find("tier:").and_then(|i| {
        lower[i + 5..]
            .trim_start()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .ok()
    });
    Header { kind, tier }
}

/// Lines that are game hints, not part of the item.
fn is_hint(line: &str) -> bool {
    let l = line.trim();
    [
        "Place into",
        "Right click",
        "Shift click",
        "Can be used",
        "Travel to",
        "Use this",
        "Can only be equipped",
    ]
    .iter()
    .any(|p| l.starts_with(p))
}

const FLAGS: [&str; 6] = [
    "Corrupted",
    "Fractured Item",
    "Mirrored",
    "Unidentified",
    "Unmodifiable",
    "Split",
];

/// Parse the text the game copies for an item.
pub fn parse(text: &str) -> Result<Item, ParseError> {
    let text = text.replace('\r', "");
    let sections: Vec<Vec<&str>> = text
        .split('\n')
        .collect::<Vec<_>>()
        .split(|l| l.trim() == SEPARATOR)
        .map(|s| s.iter().copied().filter(|l| !l.trim().is_empty()).collect())
        .filter(|s: &Vec<&str>| !s.is_empty())
        .collect();
    let not_item = || {
        ParseError(
            "That doesn't look like item text from the game. Hover the item in game, press \
             Ctrl+C (or Ctrl+Alt+C), and paste it here."
                .into(),
        )
    };
    let head = sections.first().ok_or_else(not_item)?;
    let mut item_class = String::new();
    let mut rarity = None;
    let mut names: Vec<String> = Vec::new();
    for line in head {
        let l = line.trim();
        if let Some(v) = l.strip_prefix("Item Class:") {
            item_class = v.trim().to_string();
        } else if let Some(v) = l.strip_prefix("Rarity:") {
            rarity = Some(Rarity::parse(v).ok_or_else(|| {
                ParseError(format!(
                    "Only gear can be showcased (normal, magic, rare or unique), not {}.",
                    v.trim().to_lowercase()
                ))
            })?);
        } else {
            names.push(l.to_string());
        }
    }
    let rarity = rarity.ok_or_else(not_item)?;
    let (name, base) = match (rarity, names.as_slice()) {
        (_, []) => return Err(not_item()),
        (Rarity::Normal, [n, ..]) => {
            let b = n.strip_prefix("Superior ").unwrap_or(n).to_string();
            (b.clone(), b)
        }
        (Rarity::Magic, [n, ..]) => (n.clone(), String::new()),
        (_, [n]) => (n.clone(), n.clone()), // unidentified: only the base is shown
        (_, [n, b, ..]) => (n.clone(), b.clone()),
    };

    let mut item = Item {
        item_class,
        rarity,
        name,
        base,
        props: Vec::new(),
        requires: String::new(),
        requires_augmented: false,
        sockets: String::new(),
        item_level: None,
        implicits: Vec::new(),
        mods: Vec::new(),
        flavour: String::new(),
        corrupted: false,
        fractured: false,
        mirrored: false,
        unidentified: false,
    };

    // Explicit-mod sections (plain lines), kept apart so a unique's flavour text can be told
    // from its mods.
    let mut explicit_sections: Vec<Vec<ItemMod>> = Vec::new();
    let mut flavour_candidates: Vec<String> = Vec::new();
    let mut seen_level = false;

    for section in &sections[1..] {
        let first = section[0].trim();
        if first.starts_with("Note:") {
            continue; // a trade price note
        }
        if section.iter().all(|l| FLAGS.contains(&l.trim())) {
            for l in section {
                match l.trim() {
                    "Corrupted" => item.corrupted = true,
                    "Fractured Item" => item.fractured = true,
                    "Mirrored" => item.mirrored = true,
                    "Unidentified" => item.unidentified = true,
                    _ => {}
                }
            }
            continue;
        }
        if let Some(v) = first.strip_prefix("Requires:") {
            let (r, aug) = without_augmented(v);
            item.requires = r;
            item.requires_augmented = aug;
            continue;
        }
        if first == "Requirements:" {
            // Older multi-line form: "Level: 70", "Dex: 90 (augmented)".
            let mut parts = Vec::new();
            for l in &section[1..] {
                let (l, aug) = without_augmented(l);
                item.requires_augmented |= aug;
                if let Some((k, v)) = l.split_once(':') {
                    let (k, v) = (k.trim(), v.trim());
                    parts.push(if k == "Level" {
                        format!("Level {v}")
                    } else {
                        format!("{v} {k}")
                    });
                }
            }
            item.requires = parts.join(", ");
            continue;
        }
        if let Some(v) = first.strip_prefix("Sockets:") {
            item.sockets = v.trim().to_string();
            continue;
        }
        if let Some(v) = first.strip_prefix("Item Level:") {
            item.item_level = v.trim().parse().ok();
            seen_level = true;
            continue;
        }
        if !seen_level && section.iter().all(|l| l.contains(": ") || !l.contains(' ')) {
            for l in section {
                let (l, aug) = without_augmented(l);
                // A lone word such as the weapon type ("Bow") in some copies is skipped.
                if let Some((k, v)) = l.split_once(':') {
                    item.props.push(Prop {
                        name: k.trim().to_string(),
                        value: v.trim().to_string(),
                        augmented: aug,
                    });
                }
            }
            continue;
        }

        // Mods.
        let advanced = section.iter().any(|l| l.trim_start().starts_with('{'));
        let mut header = Header::default();
        let mut plain: Vec<ItemMod> = Vec::new();
        let mut any_plain_mod_line = false;
        for raw in section {
            let l = raw.trim();
            if l.starts_with('{') {
                header = parse_header(l);
                continue;
            }
            if is_hint(l) {
                continue;
            }
            let line = strip_ranges(l);
            let line = line
                .split(" \u{2014} ")
                .next()
                .unwrap_or(&line)
                .trim()
                .to_string();
            let (line, implicit) = take_suffix(&line, "(implicit)");
            let (line, rune) = take_suffix(&line, "(rune)");
            let (line, enchant) = take_suffix(&line, "(enchant)");
            let (line, fractured) = take_suffix(&line, "(fractured)");
            let (line, desecrated) = take_suffix(&line, "(desecrated)");
            let (line, _) = take_suffix(&line, "(crafted)");
            let kind = if implicit {
                ModKind::Implicit
            } else if rune {
                ModKind::Rune
            } else if enchant {
                ModKind::Enchant
            } else if fractured {
                ModKind::Fractured
            } else if desecrated {
                ModKind::Desecrated
            } else {
                header.kind.unwrap_or(ModKind::Explicit)
            };
            let m = ItemMod {
                text: line,
                kind,
                tier: header.tier,
                marked: None,
            };
            // Only the first line of a multi-line mod carries the tier.
            header.tier = None;
            match kind {
                ModKind::Implicit | ModKind::Rune | ModKind::Enchant => item.implicits.push(m),
                _ => {
                    if !advanced && kind == ModKind::Explicit {
                        any_plain_mod_line = true;
                    }
                    plain.push(m);
                }
            }
        }
        if plain.is_empty() {
            continue;
        }
        if advanced || !any_plain_mod_line {
            item.mods.extend(plain);
        } else {
            flavour_candidates.push(
                section
                    .iter()
                    .map(|l| l.trim())
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            explicit_sections.push(plain);
        }
    }

    // A unique's flavour text is the last plain section after its mods.
    if item.rarity == Rarity::Unique {
        let has_mods_elsewhere = !item.mods.is_empty();
        if explicit_sections.len() >= 2 || (has_mods_elsewhere && !explicit_sections.is_empty()) {
            explicit_sections.pop();
            item.flavour = unwrap_lines(&flavour_candidates.pop().unwrap_or_default());
        }
    }
    for s in explicit_sections {
        item.mods.extend(s);
    }
    if item.mods.is_empty() && item.implicits.is_empty() && item.item_level.is_none() {
        return Err(not_item());
    }
    Ok(item)
}

/// Undo the game's line wrapping in flavour text: a line starting with a lowercase letter
/// carries on the sentence above. Other breaks (verse, the speaker's name) are kept.
fn unwrap_lines(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if !out.is_empty() {
            out.push(if line.starts_with(char::is_lowercase) {
                ' '
            } else {
                '\n'
            });
        }
        out.push_str(line);
    }
    out
}

/// How a showcased item was got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, poise::ChoiceParameter)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Crafted,
    Dropped,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Crafted => "crafted",
            Self::Dropped => "dropped",
        }
    }

    pub fn from_db(s: &str) -> Self {
        if s == "dropped" {
            Self::Dropped
        } else {
            Self::Crafted
        }
    }
}

// --- pasted messages ----------------------------------------------------------

/// Split a chat message into (item text, note) when it holds an item copied from the game.
/// The item starts at "Item Class:" and runs to the first blank line (game copies have none);
/// anything typed before it or after that blank line is the note. Code fences are ignored.
pub fn split_paste(content: &str) -> Option<(String, String)> {
    let content = content.replace('\r', "");
    let start = content.find("Item Class:")?;
    let before = &content[..start];
    let rest = &content[start..];
    let (item, after) = match rest.find("\n\n") {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let clean = |s: &str| {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("```"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let item: String = item
        .lines()
        .filter(|l| !l.trim_start().starts_with("```"))
        .collect::<Vec<_>>()
        .join("\n");
    let note = [clean(before), clean(after)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Some((item, note))
}

/// Crafted or dropped for a pasted item: the note decides when it says so ("dropped",
/// "drop", "crafted", "craft"), else uniques count as dropped and everything else as crafted.
pub fn guess_source(item: &Item, note: &str) -> Source {
    let n = note.to_lowercase();
    let says_drop = n.contains("drop");
    let says_craft = n.contains("craft");
    match (says_drop, says_craft) {
        (true, false) => Source::Dropped,
        (false, true) => Source::Crafted,
        _ if item.rarity == Rarity::Unique => Source::Dropped,
        _ => Source::Crafted,
    }
}

// --- Discord card -------------------------------------------------------------

const ANSI_GREY: &str = "\u{1b}[0;30m";
const ANSI_RED: &str = "\u{1b}[0;31m";
const ANSI_YELLOW: &str = "\u{1b}[0;33m";
const ANSI_BLUE: &str = "\u{1b}[0;34m";
const ANSI_CYAN: &str = "\u{1b}[0;36m";
const ANSI_RESET: &str = "\u{1b}[0m";
/// Mod text is padded to this width so the tier column lines up.
const TIER_COLUMN: usize = 38;
/// Embed descriptions hold 4096 characters; leave room for the rest of the card.
const MAX_BLOCK: usize = 3400;

fn mod_tag(m: &ItemMod) -> String {
    let mut tag = m.tier.map(|t| format!("T{t}")).unwrap_or_default();
    let extra = match m.kind {
        ModKind::Fractured => "fractured",
        ModKind::Desecrated => "desecrated",
        _ => "",
    };
    if !extra.is_empty() {
        if !tag.is_empty() {
            tag.push(' ');
        }
        tag.push_str(extra);
    }
    tag
}

fn colour_of(kind: ModKind) -> &'static str {
    match kind {
        ModKind::Fractured => ANSI_YELLOW,
        ModKind::Rune | ModKind::Enchant => ANSI_CYAN,
        _ => ANSI_BLUE,
    }
}

/// The mods as a coloured block (colours show in the Discord desktop app).
pub fn mods_block(item: &Item) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut summary = Vec::new();
    for p in &item.props {
        if matches!(
            p.name.as_str(),
            "Quality"
                | "Armour"
                | "Evasion Rating"
                | "Energy Shield"
                | "Physical Damage"
                | "Spirit"
                | "Charm Slots"
        ) {
            summary.push(format!("{} {}", short_prop(&p.name), p.value));
        }
    }
    if !item.requires.is_empty() {
        summary.push(format!("Needs {}", item.requires.replace("Level ", "Lv ")));
    }
    if !summary.is_empty() {
        lines.push(format!("{ANSI_GREY}{}", summary.join("   ")));
    }
    for m in item.implicits.iter().chain(&item.mods) {
        let tag = mod_tag(m);
        let text = if tag.is_empty() {
            m.text.clone()
        } else {
            let pad = TIER_COLUMN.saturating_sub(m.text.chars().count()).max(1);
            format!("{}{}{tag}", m.text, " ".repeat(pad))
        };
        lines.push(format!("{}{text}", colour_of(m.kind)));
    }
    if item.corrupted {
        lines.push(format!("{ANSI_RED}Corrupted"));
    }
    let mut out = String::from("```ansi\n");
    for l in lines {
        if out.len() + l.len() + 20 > MAX_BLOCK {
            out.push_str(&format!("{ANSI_GREY}\u{2026}\n"));
            break;
        }
        out.push_str(&l);
        out.push('\n');
    }
    out.push_str(ANSI_RESET);
    out.push_str("\n```");
    out
}

fn short_prop(name: &str) -> &str {
    match name {
        "Evasion Rating" => "Evasion",
        "Physical Damage" => "Phys",
        "Charm Slots" => "Charm slots",
        n => n,
    }
}

/// The line above the card: "**Lar Ping** crafted a **Woe Suit**". The poster is written as a
/// plain name, never a mention, so the bot never pings anyone.
pub fn lead(poster: &str, source: Source, item: &Item) -> String {
    let verb = match source {
        Source::Crafted => "crafted",
        Source::Dropped => "dropped",
    };
    let first = item.name.chars().next().unwrap_or('x').to_ascii_lowercase();
    let article = if "aeiou".contains(first) { "an" } else { "a" };
    let poster: String = poster
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`' | '@' | '<' | '>' | '~' | '|'))
        .collect();
    let name = item.name.replace(['*', '@', '<', '>'], "");
    format!("**{poster}** {verb} {article} **{name}**")
}

/// Who posted it, as shown on the card: their Discord picture, name and build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poster {
    pub name: String,
    /// Ascendancy, else class; empty when they have no build.
    pub build: String,
    pub avatar: Option<String>,
}

/// The card the bot posts for a showcase.
pub fn card(
    item: &Item,
    poster: &Poster,
    note: &str,
    thumbnail: Option<String>,
    site_url: Option<&str>,
) -> Card {
    let mut desc = Vec::new();
    let kind = if item.base.is_empty() || item.base == item.name {
        format!("{} {}", item.rarity.label(), item.class_singular())
    } else {
        format!("{} {}", item.rarity.label(), item.base)
    };
    desc.push(kind);
    let mut facts = Vec::new();
    if !item.class_singular().is_empty() && !(item.base.is_empty() || item.base == item.name) {
        facts.push(item.class_singular());
    }
    if let Some(l) = item.item_level {
        facts.push(format!("Item level {l}"));
    }
    if !item.sockets.is_empty() {
        let n = item.sockets.split_whitespace().count();
        facts.push(format!("{n} socket{}", if n == 1 { "" } else { "s" }));
    }
    if !facts.is_empty() {
        desc.push(facts.join(" \u{b7} "));
    }
    let tags = item.tags();
    if !tags.is_empty() {
        desc.push(tags.join(" \u{b7} "));
    }
    let mut description = desc.join("\n");
    description.push('\n');
    description.push_str(&mods_block(item));
    let mut fields = Vec::new();
    let note = note.trim();
    if !note.is_empty() {
        fields.push(("Note".to_string(), note.to_string(), false));
    }
    let author = if poster.build.is_empty() {
        poster.name.clone()
    } else {
        format!("{} \u{b7} {}", poster.name, poster.build)
    };
    Card {
        title: item.name.clone(),
        description,
        url: site_url
            .map(|u| format!("{}/#showcase", u.trim_end_matches('/')))
            .unwrap_or_default(),
        colour: item.rarity.colour(),
        fields,
        footer: "Item showcase \u{b7} remove it with /showcase remove".into(),
        thumbnail,
        author,
        author_icon: poster.avatar.clone(),
    }
}

// --- pictures ----------------------------------------------------------------

/// The picture for the item (or its base), from the name -> picture map the last catalog
/// refresh saved. The first of `picture_names` that has one wins; None when none does.
pub fn find_picture(db: &Database, item: &Item) -> Option<String> {
    item.picture_names()
        .iter()
        .find_map(|n| db.art_get(n).ok().flatten())
}

/// Showcases saved before pictures came from RePoE still point at the wiki. Look each one's
/// picture up again from its item text ("" when there is none). Returns how many it changed;
/// a second run changes nothing.
pub fn migrate_wiki_pictures(db: &Database) -> rusqlite::Result<usize> {
    let mut changed = 0;
    for s in db.showcases(usize::MAX >> 1)? {
        if !s.image_url.starts_with(crate::site::WIKI_PREFIX) {
            continue;
        }
        let url = parse(&s.item_text)
            .ok()
            .and_then(|item| find_picture(db, &item))
            .unwrap_or_default();
        db.set_showcase_image(s.id, &url)?;
        changed += 1;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const WOE_SUIT: &str = "Item Class: Body Armours
Rarity: Rare
Woe Suit
Slipstrike Vest
--------
Quality: +25% (augmented)
Evasion Rating: 3435 (augmented)
--------
Requires: Level 70, 90 (augmented) Dex
--------
Sockets: S S S
--------
Item Level: 82
--------
60% increased Armour, Evasion and Energy Shield (rune)
--------
{ Fractured Prefix Modifier \"Antelope's\" (Tier: 1) \u{2014} Evasion }
+84(71-90) to Evasion Rating
39(39-42)% increased Evasion Rating
{ Desecrated Prefix Modifier \"Illusion's\" (Tier: 1) \u{2014} Evasion }
107(101-110)% increased Evasion Rating
{ Prefix Modifier \"Fugitive\" (Tier: 1) \u{2014} Evasion }
+295(262-300) to Evasion Rating
{ Suffix Modifier \"of Haast\" (Tier: 1) \u{2014} Elemental, Cold, Resistance }
+43(41-45)% to Cold Resistance
{ Suffix Modifier \"of the Lightning\" (Tier: 2) \u{2014} Elemental, Lightning, Resistance }
+39(36-40)% to Lightning Resistance
{ Suffix Modifier \"of the Talented\" (Tier: 3) }
25% reduced Attribute Requirements
--------
Corrupted
--------
Fractured Item
";

    const WOE_SUIT_PLAIN: &str = "Item Class: Body Armours\r
Rarity: Rare\r
Woe Suit\r
Slipstrike Vest\r
--------\r
Quality: +25% (augmented)\r
Evasion Rating: 3435 (augmented)\r
--------\r
Requires: Level 70, 90 (augmented) Dex\r
--------\r
Sockets: S S S \r
--------\r
Item Level: 82\r
--------\r
60% increased Armour, Evasion and Energy Shield (rune)\r
--------\r
+84 to Evasion Rating (fractured)\r
39% increased Evasion Rating (fractured)\r
107% increased Evasion Rating (desecrated)\r
+295 to Evasion Rating\r
+43% to Cold Resistance\r
+39% to Lightning Resistance\r
25% reduced Attribute Requirements\r
--------\r
Corrupted\r
--------\r
Fractured Item\r
";

    const HEADHUNTER: &str = "Item Class: Belts
Rarity: Unique
Headhunter
Heavy Belt
--------
Charm Slots: 2
--------
Requires: Level 40
--------
Item Level: 79
--------
27% increased Stun Threshold (implicit)
--------
+56 to maximum Life
+28 to Strength
+24 to Dexterity
When you kill a Rare monster, you gain its Modifiers for 20 seconds
--------
A man's soul rules from a cavern of bone, learns and judges
through flesh-born windows.
";

    const JEWEL: &str = "Item Class: Jewels
Rarity: Magic
Potent Sapphire of Alacrity
--------
Item Level: 81
--------
16% increased Spell Damage
4% increased Cast Speed
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.
--------
Note: ~price 1 exalted
";

    fn db_with_art(rows: &[(&str, &str)]) -> Database {
        let db = Database::open(":memory:").unwrap();
        let rows: Vec<(String, String)> = rows
            .iter()
            .map(|(k, u)| (k.to_string(), u.to_string()))
            .collect();
        db.replace_art(&rows).unwrap();
        db
    }

    #[test]
    fn pictures_come_from_the_saved_map() {
        // Slipstrike Vest and Studded Vest share art, which the map just records twice.
        let db = db_with_art(&[
            ("slipstrike vest", "https://art/BodyDex06.png"),
            ("studded vest", "https://art/BodyDex06.png"),
            ("headhunter", "https://art/Headhunter.png"),
            ("heavy belt", "https://art/HeavyBelt.png"),
            ("sapphire", "https://art/Sapphire.png"),
        ]);
        let rare = parse(WOE_SUIT).unwrap();
        assert_eq!(
            find_picture(&db, &rare).as_deref(),
            Some("https://art/BodyDex06.png")
        );
        // a unique's own art beats its base's
        let unique = parse(HEADHUNTER).unwrap();
        assert_eq!(
            find_picture(&db, &unique).as_deref(),
            Some("https://art/Headhunter.png")
        );
        // without its own art the base's is used
        let db2 = db_with_art(&[("heavy belt", "https://art/HeavyBelt.png")]);
        assert_eq!(
            find_picture(&db2, &unique).as_deref(),
            Some("https://art/HeavyBelt.png")
        );
        // a magic jewel falls back to the shortest name
        let jewel = parse(JEWEL).unwrap();
        assert_eq!(
            find_picture(&db, &jewel).as_deref(),
            Some("https://art/Sapphire.png")
        );
        // nothing known: None
        assert_eq!(
            find_picture(&Database::open(":memory:").unwrap(), &rare),
            None
        );
    }

    #[test]
    fn wiki_pictures_are_replaced_once() {
        let db = db_with_art(&[("headhunter", "https://art/Headhunter.png")]);
        let wiki = "https://www.poe2wiki.net/images/h.png";
        let a = db.add_showcase(1, HEADHUNTER, "paste", "", wiki).unwrap();
        let b = db.add_showcase(1, WOE_SUIT, "paste", "", wiki).unwrap(); // no art known
        let c = db
            .add_showcase(1, HEADHUNTER, "paste", "", "https://elsewhere/x.png")
            .unwrap();
        let d = db.add_showcase(1, HEADHUNTER, "paste", "", "").unwrap();
        assert_eq!(migrate_wiki_pictures(&db).unwrap(), 2);
        let urls: std::collections::HashMap<i64, String> = db
            .showcases(10)
            .unwrap()
            .into_iter()
            .map(|s| (s.id, s.image_url))
            .collect();
        assert_eq!(urls[&a], "https://art/Headhunter.png");
        assert_eq!(urls[&b], "");
        assert_eq!(urls[&c], "https://elsewhere/x.png");
        assert_eq!(urls[&d], "");
        assert_eq!(migrate_wiki_pictures(&db).unwrap(), 0);
    }

    #[test]
    fn advanced_copy() {
        let i = parse(WOE_SUIT).unwrap();
        assert_eq!(i.rarity, Rarity::Rare);
        assert_eq!(
            (i.name.as_str(), i.base.as_str()),
            ("Woe Suit", "Slipstrike Vest")
        );
        assert_eq!(i.class_singular(), "Body Armour");
        assert_eq!(i.slot(), "Body Armour");
        assert_eq!(singular("Boots"), "Boots");
        assert_eq!(singular("Two Hand Maces"), "Two Hand Mace");
        assert_eq!(singular("Jewels"), "Jewel");
        assert_eq!(i.item_level, Some(82));
        assert_eq!(i.sockets, "S S S");
        assert_eq!(i.requires, "Level 70, 90 Dex");
        assert!(i.requires_augmented);
        assert_eq!(
            i.props[0],
            Prop {
                name: "Quality".into(),
                value: "+25%".into(),
                augmented: true
            }
        );
        assert_eq!(i.implicits.len(), 1);
        assert_eq!(i.implicits[0].kind, ModKind::Rune);
        assert_eq!(
            i.implicits[0].text,
            "60% increased Armour, Evasion and Energy Shield"
        );
        let texts: Vec<_> = i
            .mods
            .iter()
            .map(|m| (m.text.as_str(), m.kind, m.tier))
            .collect();
        assert_eq!(
            texts,
            [
                ("+84 to Evasion Rating", ModKind::Fractured, Some(1)),
                ("39% increased Evasion Rating", ModKind::Fractured, None),
                (
                    "107% increased Evasion Rating",
                    ModKind::Desecrated,
                    Some(1)
                ),
                ("+295 to Evasion Rating", ModKind::Explicit, Some(1)),
                ("+43% to Cold Resistance", ModKind::Explicit, Some(1)),
                ("+39% to Lightning Resistance", ModKind::Explicit, Some(2)),
                (
                    "25% reduced Attribute Requirements",
                    ModKind::Explicit,
                    Some(3)
                ),
            ]
        );
        assert!(i.corrupted && i.fractured);
        assert_eq!(i.tags(), ["Fractured", "Desecrated", "Corrupted"]);
        assert_eq!(i.picture_names(), ["Slipstrike Vest"]);
    }

    #[test]
    fn plain_copy_matches_advanced() {
        let a = parse(WOE_SUIT).unwrap();
        let p = parse(WOE_SUIT_PLAIN).unwrap();
        let strip = |i: &Item| {
            i.mods
                .iter()
                .map(|m| (m.text.clone(), m.kind))
                .collect::<Vec<_>>()
        };
        assert_eq!(strip(&a), strip(&p));
        assert!(p.mods.iter().all(|m| m.tier.is_none()));
        assert_eq!(a.implicits, p.implicits);
        assert_eq!(a.props, p.props);
    }

    #[test]
    fn unique_with_flavour() {
        let i = parse(HEADHUNTER).unwrap();
        assert_eq!(i.rarity, Rarity::Unique);
        assert_eq!(i.implicits[0].kind, ModKind::Implicit);
        assert_eq!(i.mods.len(), 4);
        assert!(i.flavour.starts_with("A man's soul"));
        assert_eq!(i.picture_names(), ["Headhunter", "Heavy Belt"]);
    }

    #[test]
    fn equip_hint_is_not_the_flavour() {
        let i = parse(
            r#"Item Class: Quivers
Rarity: Unique
Cadiro's Gambit
Primed Quiver
--------
Item Level: 79
--------
8% increased Attack Speed (implicit)
--------
Each Arrow fired is a Blunt Arrow
--------
"One can never fully eliminate Chance, but with the right
machinations, all the outcomes may be turned in your favour..."
- Cadiro Perandus
--------
Can only be equipped if you are wielding a Bow."#,
        )
        .unwrap();
        assert_eq!(i.mods.len(), 1);
        assert_eq!(
            i.flavour,
            r#""One can never fully eliminate Chance, but with the right machinations, all the outcomes may be turned in your favour..."
- Cadiro Perandus"#
        );
    }

    #[test]
    fn magic_jewel_drops_hints_and_notes() {
        let i = parse(JEWEL).unwrap();
        assert_eq!(i.rarity, Rarity::Magic);
        assert_eq!(i.base, "");
        assert_eq!(i.mods.len(), 2);
        assert_eq!(i.picture_names(), ["Potent Sapphire", "Sapphire"]);
    }

    #[test]
    fn rejects_non_items() {
        assert!(parse("hello there").is_err());
        assert!(parse("").is_err());
        let e = parse("Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 1/20")
            .unwrap_err();
        assert!(e.0.contains("Only gear"));
    }

    #[test]
    fn ranges_are_stripped_but_not_other_brackets() {
        assert_eq!(strip_ranges("+84(71-90) to Evasion"), "+84 to Evasion");
        assert_eq!(strip_ranges("-7(-10--5) to x"), "-7 to x");
        assert_eq!(strip_ranges("1.5(1.2-1.8) metres"), "1.5 metres");
        assert_eq!(strip_ranges("Gain 5 (augmented)"), "Gain 5 (augmented)");
        assert_eq!(strip_ranges("(20) seconds"), "(20) seconds");
    }

    #[test]
    fn card_has_no_emoji_and_fits() {
        let i = parse(WOE_SUIT).unwrap();
        let poster = Poster {
            name: "Lar Ping".into(),
            build: "Gemling Legionnaire".into(),
            avatar: Some("https://cdn.discordapp.com/a.png".into()),
        };
        let c = card(
            &i,
            &poster,
            "6 Exalts in",
            None,
            Some("https://x.pages.dev"),
        );
        assert_eq!(c.title, "Woe Suit");
        assert_eq!(c.author, "Lar Ping \u{b7} Gemling Legionnaire");
        assert_eq!(
            c.author_icon.as_deref(),
            Some("https://cdn.discordapp.com/a.png")
        );
        assert_eq!(c.url, "https://x.pages.dev/#showcase");
        assert_eq!(c.colour, (226, 192, 96));
        assert!(
            c.description
                .starts_with("Rare Slipstrike Vest\nBody Armour")
        );
        assert!(c.description.contains("+84 to Evasion Rating"));
        assert!(c.description.contains("T1 fractured"));
        assert!(c.description.len() < 4096);
        assert_eq!(c.fields, [("Note".into(), "6 Exalts in".into(), false)]);
        let all = format!("{}{}{}{}", c.title, c.description, c.footer, c.author);
        assert!(
            all.chars()
                .all(|ch| (ch as u32) < 0x2000 || ch == '\u{2014}' || ch == '\u{2026}')
        );
        let bare = Poster {
            name: "Kesh".into(),
            ..Default::default()
        };
        let c = card(&i, &bare, "", None, None);
        assert_eq!(c.author, "Kesh");
        assert!(c.fields.is_empty() && c.url.is_empty() && c.author_icon.is_none());
    }

    #[test]
    fn pasted_messages() {
        assert_eq!(split_paste("just chatting"), None);
        let (item, note) = split_paste(HEADHUNTER).unwrap();
        assert_eq!(item, HEADHUNTER.trim_end());
        assert_eq!(note, "");
        let msg = format!("look what dropped\n```\n{JEWEL}```\n\nRegal or keep?");
        let (item, note) = split_paste(&msg).unwrap();
        assert!(item.starts_with("Item Class: Jewels") && !item.contains("```"));
        assert_eq!(note, "look what dropped Regal or keep?");
        assert_eq!(parse(&item).unwrap().mods.len(), 2);
    }

    #[test]
    fn source_guess() {
        let rare = parse(WOE_SUIT).unwrap();
        let unique = parse(HEADHUNTER).unwrap();
        assert_eq!(guess_source(&rare, ""), Source::Crafted);
        assert_eq!(guess_source(&unique, ""), Source::Dropped);
        assert_eq!(guess_source(&rare, "Dropped in T15"), Source::Dropped);
        assert_eq!(
            guess_source(&unique, "crafted the corruption"),
            Source::Crafted
        );
        assert_eq!(guess_source(&rare, "dropped then crafted"), Source::Crafted);
    }

    #[test]
    fn lead_line() {
        let i = parse(WOE_SUIT).unwrap();
        assert_eq!(
            lead("Lar Ping", Source::Crafted, &i),
            "**Lar Ping** crafted a **Woe Suit**"
        );
        let mut u = i.clone();
        u.name = "Astramentis".into();
        assert_eq!(
            lead("<@1> *x*", Source::Dropped, &u),
            "**1 x** dropped an **Astramentis**"
        );
    }
}
