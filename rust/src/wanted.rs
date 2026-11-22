//! Combine everyone's needs into the shared list and render it as Discord embed cards.
//!
//! The list is two cards: build-enabling items (one inline field per slot) and the
//! nice-to-have items (one description line per slot). [`render_cards`] builds them and the
//! pure packers below split them so every Discord limit holds, without ever cutting an item.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::db::Need;
use crate::pob::slot_rank as slot_index;
use crate::text::{WRAP, units, wrap_items};

pub const CORE_TITLE: &str = "WANTED UNIQUES";
pub const NICE_TITLE: &str = "NICE TO HAVE";
pub const CORE_COLOUR: (u8, u8, u8) = (232, 118, 58);
pub const NICE_COLOUR: (u8, u8, u8) = (127, 157, 179);
pub const EMPTY_TEXT: &str = "Nothing wanted right now. Add a build with `/build add`.";
pub const NO_CORE_TEXT: &str = "Nothing build-enabling wanted right now.";
pub const NO_NICE_TEXT: &str = "Nothing else wanted right now.";

// Discord's embed limits, counted in UTF-16 units like message text.
pub const TITLE_MAX: usize = 256;
pub const DESCRIPTION_MAX: usize = 4096;
pub const FIELDS_MAX: usize = 25;
pub const FIELD_NAME_MAX: usize = 256;
pub const FIELD_VALUE_MAX: usize = 1024;
pub const EMBED_TOTAL_MAX: usize = 6000;
pub const EMBEDS_PER_MESSAGE: usize = 10;
pub const MESSAGE_TOTAL_MAX: usize = 6000;

/// Item, base and player names are cut to this many characters (with "...") so one entry
/// always fits in a field.
const NAME_CHARS: usize = 100;

pub fn slot_plural(slot: &str) -> &str {
    match slot {
        "Weapon" => "Weapons",
        "Offhand" => "Off-hands",
        "Helmet" => "Helmets",
        "Body Armour" => "Body Armours",
        "Gloves" => "Gloves",
        "Boots" => "Boots",
        "Amulet" => "Amulets",
        "Ring" => "Rings",
        "Belt" => "Belts",
        "Flask" => "Flasks",
        "Charm" => "Charms",
        "Jewel" => "Jewels",
        "Other" => "Other",
        _ => slot,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedLine {
    pub name: String,
    pub base: String,
    pub slot: String,
    /// (owner_id, remaining)
    pub wanters: Vec<(i64, u32)>,
    /// Build-enabling for at least one player.
    pub core: bool,
}

pub fn aggregate(needs: &[Need]) -> Vec<WantedLine> {
    let mut lines: Vec<WantedLine> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for n in needs {
        let i = *index.entry(n.name.to_lowercase()).or_insert_with(|| {
            lines.push(WantedLine {
                name: n.name.clone(),
                base: n.base.clone(),
                slot: n.slot.clone(),
                wanters: Vec::new(),
                core: false,
            });
            lines.len() - 1
        });
        lines[i].wanters.push((n.owner_id, n.remaining));
        lines[i].core = lines[i].core || n.core;
    }
    for l in &mut lines {
        l.wanters.sort();
    }
    lines.sort_by_cached_key(|l| (slot_index(&l.slot), l.name.to_lowercase()));
    lines
}

/// One embed field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListField {
    pub name: String,
    pub value: String,
    pub inline: bool,
}

/// One embed card of the list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListEmbed {
    pub title: String,
    /// Title link; empty for none.
    pub url: String,
    pub description: String,
    pub colour: (u8, u8, u8),
    pub fields: Vec<ListField>,
}

impl ListEmbed {
    fn new(title: &str, url: &str, colour: (u8, u8, u8)) -> Self {
        Self {
            title: title.to_string(),
            url: url.to_string(),
            colour,
            ..Default::default()
        }
    }

    /// Characters Discord counts towards the 6000 total (title, description, fields).
    pub fn units(&self) -> usize {
        units(&self.title)
            + units(&self.description)
            + self
                .fields
                .iter()
                .map(|f| units(&f.name) + units(&f.value))
                .sum::<usize>()
    }
}

/// One Discord message of the list: text (empty for the list) plus its embeds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListMessage {
    pub content: String,
    pub embeds: Vec<ListEmbed>,
}

impl ListMessage {
    /// Characters across all embeds, which Discord caps at 6000 per message.
    pub fn embed_units(&self) -> usize {
        self.embeds.iter().map(ListEmbed::units).sum()
    }
}

/// Escape Discord markdown so a name can't change the formatting around it, and break up
/// `@everyone` / `@here`.
pub fn escape_markdown(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(
            c,
            '\\' | '*' | '_' | '~' | '`' | '|' | '>' | '<' | '#' | '[' | ']'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    if out.starts_with('-') || out.starts_with('+') {
        out.insert(0, '\\');
    }
    out.replace("@everyone", "@\u{200B}everyone")
        .replace("@here", "@\u{200B}here")
}

/// Shorten to `max` characters, ending with "..." when cut.
fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(3)).collect();
    out.push_str("...");
    out
}

/// A name ready to show: trimmed, shortened and escaped.
fn clean(s: &str) -> String {
    escape_markdown(&clip(s.trim(), NAME_CHARS))
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

/// Lines grouped by slot (slot order), each group most-wanted first, then by name.
fn by_slot<'a>(lines: &[&'a WantedLine]) -> Vec<(&'a str, Vec<&'a WantedLine>)> {
    let mut groups: BTreeMap<(usize, &str), Vec<&WantedLine>> = BTreeMap::new();
    for l in lines {
        groups
            .entry((slot_index(&l.slot), l.slot.as_str()))
            .or_default()
            .push(l);
    }
    groups
        .into_iter()
        .map(|((_, slot), mut items)| {
            items.sort_by_cached_key(|l| (Reverse(l.wanters.len()), l.name.to_lowercase()));
            (slot, items)
        })
        .collect()
}

/// Join with ", " within `budget` units; what doesn't fit becomes "+N more".
fn join_within(items: &[String], budget: usize) -> String {
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        let sep = if i == 0 { "" } else { ", " };
        let left_after = items.len() - i - 1;
        let reserve = if left_after > 0 {
            units(&format!(", +{left_after} more"))
        } else {
            0
        };
        if units(&out) + units(sep) + units(item) + reserve > budget {
            out.push_str(&format!("{sep}+{} more", items.len() - i));
            return out;
        }
        out.push_str(sep);
        out.push_str(item);
    }
    out
}

/// "**Item** (k)" (count only when 2+ players want it) then the wanters on the next line;
/// always fits in one field. No base type: the columns are narrow (the website has bases).
fn core_entry(l: &WantedLine, name_of: &dyn Fn(i64) -> String) -> String {
    let mut head = format!("**{}**", clean(&l.name));
    if l.wanters.len() > 1 {
        head.push_str(&format!(" ({})", l.wanters.len()));
    }
    let who: Vec<String> = l
        .wanters
        .iter()
        .map(|(o, r)| {
            let mut s = clean(&name_of(*o));
            if *r > 1 {
                s.push_str(&format!(" \u{d7}{r}"));
            }
            s
        })
        .collect();
    // Names as Discord "subtext" (`-# `: smaller, grey) so they sit under the item quietly.
    let budget = FIELD_VALUE_MAX.saturating_sub(units(&head) + 1 + units(SUBTEXT));
    format!("{head}\n{SUBTEXT}{}", join_within(&who, budget))
}

/// Discord's subtext marker: the rest of the line renders smaller and grey.
const SUBTEXT: &str = "-# ";

/// One inline field per slot; a slot that doesn't fit in 1024 continues in "<Slot> (cont.)".
fn core_fields(core: &[&WantedLine], name_of: &dyn Fn(i64) -> String) -> Vec<ListField> {
    let mut fields = Vec::new();
    for (slot, items) in by_slot(core) {
        // Column headers in capitals so they stand apart from the bold item names
        // (Discord doesn't reliably render underline in embed field names).
        let label = slot_plural(slot).to_uppercase();
        let mut name = label.clone();
        let mut value = String::new();
        for l in items {
            let entry = core_entry(l, name_of);
            if !value.is_empty() && units(&value) + 1 + units(&entry) > FIELD_VALUE_MAX {
                fields.push(ListField {
                    name: std::mem::replace(&mut name, format!("{label} (cont.)")),
                    value: std::mem::take(&mut value),
                    inline: true,
                });
            }
            if !value.is_empty() {
                value.push('\n');
            }
            value.push_str(&entry);
        }
        fields.push(ListField {
            name,
            value,
            inline: true,
        });
    }
    fields
}

/// "**Rings**: Item (2), Item" per slot, wrapped into "**Rings** (cont.): ..." lines.
fn nice_lines(nice: &[&WantedLine]) -> Vec<String> {
    let mut out = Vec::new();
    for (slot, items) in by_slot(nice) {
        let labels: Vec<String> = items
            .iter()
            .map(|l| {
                if l.wanters.len() > 1 {
                    format!("{} ({})", clean(&l.name), l.wanters.len())
                } else {
                    clean(&l.name)
                }
            })
            .collect();
        let label = slot_plural(slot);
        out.extend(wrap_items(
            &format!("**{label}**: "),
            &format!("**{label}** (cont.): "),
            &labels,
            WRAP,
        ));
    }
    out
}

/// Add fields to `first`; when it is full (25 fields or 6000 units) continue in new embeds of
/// the same colour titled `cont_title`.
pub fn pack_fields(first: ListEmbed, cont_title: &str, fields: Vec<ListField>) -> Vec<ListEmbed> {
    let mut out = Vec::new();
    let mut cur = first;
    for f in fields {
        let size = units(&f.name) + units(&f.value);
        if !cur.fields.is_empty()
            && (cur.fields.len() >= FIELDS_MAX || cur.units() + size > EMBED_TOTAL_MAX)
        {
            let next = ListEmbed::new(cont_title, "", cur.colour);
            out.push(std::mem::replace(&mut cur, next));
        }
        cur.fields.push(f);
    }
    out.push(cur);
    out
}

/// Put lines into descriptions (at most 4096 units each), continuing in embeds titled
/// `cont_title`. Lines are never split.
pub fn pack_lines(
    title: &str,
    cont_title: &str,
    colour: (u8, u8, u8),
    lines: &[String],
) -> Vec<ListEmbed> {
    let mut out = Vec::new();
    let mut cur = ListEmbed::new(title, "", colour);
    let mut size = 0usize; // units of cur.description
    for line in lines {
        let extra = units(line) + usize::from(!cur.description.is_empty());
        if !cur.description.is_empty()
            && (size + extra > DESCRIPTION_MAX || cur.units() + extra > EMBED_TOTAL_MAX)
        {
            out.push(std::mem::replace(
                &mut cur,
                ListEmbed::new(cont_title, "", colour),
            ));
        }
        if !cur.description.is_empty() {
            cur.description.push('\n');
        }
        cur.description.push_str(line);
        size = units(&cur.description);
    }
    out.push(cur);
    out
}

/// Group embeds into messages: at most 10 per message and 6000 units across them.
pub fn pack_messages(embeds: Vec<ListEmbed>) -> Vec<ListMessage> {
    let mut out = Vec::new();
    let mut cur = ListMessage::default();
    let mut size = 0usize;
    for e in embeds {
        let n = e.units();
        if !cur.embeds.is_empty()
            && (cur.embeds.len() >= EMBEDS_PER_MESSAGE || size + n > MESSAGE_TOTAL_MAX)
        {
            out.push(std::mem::take(&mut cur));
            size = 0;
        }
        cur.embeds.push(e);
        size += n;
    }
    if !cur.embeds.is_empty() {
        out.push(cur);
    }
    out
}

/// The whole list as Discord messages. `site_url` links the first card's title; `updated`
/// (unix seconds) is when the list content last changed.
pub fn render_cards(
    lines: &[WantedLine],
    name_of: &dyn Fn(i64) -> String,
    site_url: Option<&str>,
    updated: i64,
) -> Vec<ListMessage> {
    let url = site_url.unwrap_or("");
    let stamp = format!("Updated <t:{updated}:R>");
    if lines.is_empty() {
        let mut e = ListEmbed::new(CORE_TITLE, url, CORE_COLOUR);
        e.description = format!("{EMPTY_TEXT}\n{stamp}");
        return pack_messages(vec![e]);
    }
    let players: HashSet<i64> = lines
        .iter()
        .flat_map(|l| l.wanters.iter().map(|(o, _)| *o))
        .collect();
    let core: Vec<&WantedLine> = lines.iter().filter(|l| l.core).collect();
    let nice: Vec<&WantedLine> = lines.iter().filter(|l| !l.core).collect();

    let mut description = vec![
        format!(
            "{} build-enabling \u{b7} {} nice to have \u{b7} {}",
            core.len(),
            nice.len(),
            plural(players.len(), "player")
        ),
        stamp,
    ];
    if core.is_empty() {
        description.push(NO_CORE_TEXT.to_string());
    }
    let mut first = ListEmbed::new(CORE_TITLE, url, CORE_COLOUR);
    first.description = description.join("\n");
    let mut embeds = pack_fields(
        first,
        &format!("{CORE_TITLE} (cont.)"),
        core_fields(&core, name_of),
    );

    let nice_text = if nice.is_empty() {
        vec![NO_NICE_TEXT.to_string()]
    } else {
        nice_lines(&nice)
    };
    embeds.extend(pack_lines(
        NICE_TITLE,
        &format!("{NICE_TITLE} (cont.)"),
        NICE_COLOUR,
        &nice_text,
    ));
    pack_messages(embeds)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1795300000;

    fn name_of(i: i64) -> String {
        match i {
            1 => "Jess".into(),
            2 => "Mako".into(),
            3 => "Rook".into(),
            _ => format!("p{i}"),
        }
    }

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

    fn render(needs: &[Need]) -> Vec<ListMessage> {
        render_cards(&aggregate(needs), &name_of, Some("https://site.example"), T)
    }

    fn embeds(msgs: &[ListMessage]) -> Vec<&ListEmbed> {
        msgs.iter().flat_map(|m| m.embeds.iter()).collect()
    }

    fn field(name: &str, value: &str) -> ListField {
        ListField {
            name: name.into(),
            value: value.into(),
            inline: true,
        }
    }

    fn assert_limits(msgs: &[ListMessage]) {
        for m in msgs {
            assert!(m.content.is_empty());
            assert!(!m.embeds.is_empty() && m.embeds.len() <= EMBEDS_PER_MESSAGE);
            assert!(m.embed_units() <= MESSAGE_TOTAL_MAX, "{}", m.embed_units());
            for e in &m.embeds {
                assert!(units(&e.title) <= TITLE_MAX);
                assert!(units(&e.description) <= DESCRIPTION_MAX);
                assert!(e.fields.len() <= FIELDS_MAX);
                assert!(e.units() <= EMBED_TOTAL_MAX);
                for f in &e.fields {
                    assert!(!f.name.is_empty() && units(&f.name) <= FIELD_NAME_MAX);
                    assert!(!f.value.is_empty() && units(&f.value) <= FIELD_VALUE_MAX);
                }
            }
        }
    }

    #[test]
    fn aggregate_groups_players_and_core_if_any() {
        let lines = aggregate(&[
            need(2, "Headhunter", "Heavy Belt", "Belt", 1, false),
            need(1, "Headhunter", "Heavy Belt", "Belt", 1, true),
        ]);
        assert_eq!(
            lines,
            vec![WantedLine {
                name: "Headhunter".into(),
                base: "Heavy Belt".into(),
                slot: "Belt".into(),
                wanters: vec![(1, 1), (2, 1)],
                core: true
            }]
        );
    }

    #[test]
    fn exact_cards_for_a_small_list() {
        let msgs = render(&[
            need(1, "Headhunter", "Heavy Belt", "Belt", 1, true),
            need(2, "Headhunter", "Heavy Belt", "Belt", 1, false),
            need(3, "Kalandra's Touch", "Ring", "Ring", 2, true),
            need(1, "Ventor's Gamble", "Gold Ring", "Ring", 1, false),
            need(2, "Ventor's Gamble", "Gold Ring", "Ring", 1, false),
            need(3, "Evergrasping Ring", "Pearl Ring", "Ring", 1, false),
            need(3, "Soul Tether", "Utility Belt", "Belt", 1, false),
        ]);
        assert_eq!(
            msgs,
            vec![ListMessage {
                content: String::new(),
                embeds: vec![
                    ListEmbed {
                        title: "WANTED UNIQUES".into(),
                        url: "https://site.example".into(),
                        description: "2 build-enabling \u{b7} 3 nice to have \u{b7} 3 players\n\
                                      Updated <t:1795300000:R>"
                            .into(),
                        colour: (232, 118, 58),
                        fields: vec![
                            field("RINGS", "**Kalandra's Touch**\n-# Rook \u{d7}2"),
                            field("BELTS", "**Headhunter** (2)\n-# Jess, Mako"),
                        ],
                    },
                    ListEmbed {
                        title: "NICE TO HAVE".into(),
                        url: String::new(),
                        description: "**Rings**: Ventor's Gamble (2), Evergrasping Ring\n\
                                      **Belts**: Soul Tether"
                            .into(),
                        colour: (127, 157, 179),
                        fields: vec![],
                    },
                ],
            }]
        );
    }

    #[test]
    fn no_site_means_no_title_link() {
        let msgs = render_cards(
            &aggregate(&[need(1, "Headhunter", "Heavy Belt", "Belt", 1, true)]),
            &name_of,
            None,
            T,
        );
        assert!(embeds(&msgs).iter().all(|e| e.url.is_empty()));
        assert!(
            render_cards(&[], &name_of, None, T)[0].embeds[0]
                .url
                .is_empty()
        );
    }

    #[test]
    fn most_wanted_first_then_name() {
        let msgs = render(&[
            need(1, "A Ring", "Ring", "Ring", 1, true),
            need(1, "C Ring", "Ring", "Ring", 1, true),
            need(1, "B Ring", "Ring", "Ring", 1, true),
            need(2, "B Ring", "Ring", "Ring", 1, true),
            need(1, "A Helm", "Helm", "Helmet", 1, true),
            need(1, "Nice A", "Ring", "Ring", 1, false),
            need(1, "Nice B", "Ring", "Ring", 1, false),
            need(2, "Nice B", "Ring", "Ring", 1, false),
        ]);
        let e = embeds(&msgs);
        let names: Vec<&str> = e[0].fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["HELMETS", "RINGS"]);
        assert_eq!(
            e[0].fields[1].value,
            "**B Ring** (2)\n-# Jess, Mako\n**A Ring**\n-# Jess\n**C Ring**\n-# Jess"
        );
        assert_eq!(e[1].description, "**Rings**: Nice B (2), Nice A");
    }

    #[test]
    fn item_line_is_just_the_name() {
        let msgs = render(&[need(1, "Trenchtimbre", "", "Weapon", 1, true)]);
        assert_eq!(
            msgs[0].embeds[0].fields[0].value,
            "**Trenchtimbre**\n-# Jess"
        );
    }

    #[test]
    fn empty_list_is_one_card() {
        assert_eq!(
            render(&[]),
            vec![ListMessage {
                content: String::new(),
                embeds: vec![ListEmbed {
                    title: "WANTED UNIQUES".into(),
                    url: "https://site.example".into(),
                    description: "Nothing wanted right now. Add a build with `/build add`.\n\
                                  Updated <t:1795300000:R>"
                        .into(),
                    colour: (232, 118, 58),
                    fields: vec![],
                }],
            }]
        );
    }

    #[test]
    fn empty_tiers_say_so() {
        let nice_only = render(&[need(1, "Headhunter", "Heavy Belt", "Belt", 1, false)]);
        let e = embeds(&nice_only);
        assert_eq!(
            e[0].description,
            "0 build-enabling \u{b7} 1 nice to have \u{b7} 1 player\n\
             Updated <t:1795300000:R>\n\
             Nothing build-enabling wanted right now."
        );
        assert!(e[0].fields.is_empty());
        assert_eq!(e[1].description, "**Belts**: Headhunter");

        let core_only = render(&[need(1, "Headhunter", "Heavy Belt", "Belt", 1, true)]);
        let e = embeds(&core_only);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].title, "NICE TO HAVE");
        assert_eq!(e[1].description, "Nothing else wanted right now.");
    }

    #[test]
    fn names_are_escaped() {
        assert_eq!(
            escape_markdown("*a_b* ~c~ `d` |e| > \\ @everyone @here"),
            "\\*a\\_b\\* \\~c\\~ \\`d\\` \\|e\\| \\> \\\\ @\u{200B}everyone @\u{200B}here"
        );
        assert_eq!(escape_markdown("- x"), "\\- x");
        assert_eq!(escape_markdown("[x](y)"), "\\[x\\](y)");
        let who = |_: i64| "**Bob** @everyone".to_string();
        let msgs = render_cards(
            &aggregate(&[
                need(1, "Star*Ring", "Ri_ng", "Ring", 1, true),
                need(1, "Nice|One", "Ring", "Ring", 1, false),
            ]),
            &who,
            None,
            T,
        );
        let e = embeds(&msgs);
        assert_eq!(
            e[0].fields[0].value,
            "**Star\\*Ring**\n-# \\*\\*Bob\\*\\* @\u{200B}everyone"
        );
        assert_eq!(e[1].description, "**Rings**: Nice\\|One");
    }

    #[test]
    fn long_core_slot_continues_in_cont_fields() {
        let needs: Vec<Need> = (0..90)
            .map(|i| {
                need(
                    1 + i % 3,
                    &format!("Ring Number {i:02}"),
                    "Gold Ring",
                    "Ring",
                    1,
                    true,
                )
            })
            .chain([need(1, "Headhunter", "Heavy Belt", "Belt", 1, true)])
            .collect();
        let msgs = render(&needs);
        assert_limits(&msgs);
        let e = embeds(&msgs);
        let names: Vec<&str> = e[0].fields.iter().map(|f| f.name.as_str()).collect();
        assert!(names.len() > 2);
        assert_eq!(names[0], "RINGS");
        assert!(
            names[1..names.len() - 1]
                .iter()
                .all(|n| *n == "RINGS (cont.)")
        );
        assert_eq!(names[names.len() - 1], "BELTS");
        // every item sits whole (name line + wanters line) in exactly one field
        for i in 0..90 {
            let entry = format!("**Ring Number {i:02}**\n");
            let hits = e[0]
                .fields
                .iter()
                .filter(|f| f.value.contains(&entry))
                .count();
            assert_eq!(hits, 1, "{entry}");
        }
        assert!(e[0].fields.iter().all(|f| !f.value.ends_with(')')));
    }

    #[test]
    fn many_fields_spill_into_a_cont_embed() {
        let needs: Vec<Need> = (0..400)
            .map(|i| {
                need(
                    1,
                    &format!("Build Enabling Ring {i:03}"),
                    "Gold Ring",
                    "Ring",
                    1,
                    true,
                )
            })
            .collect();
        let msgs = render(&needs);
        assert_limits(&msgs);
        let e = embeds(&msgs);
        assert_eq!(e[0].title, "WANTED UNIQUES");
        assert_eq!(e[1].title, "WANTED UNIQUES (cont.)");
        assert_eq!(e[1].colour, CORE_COLOUR);
        assert!(e[1].description.is_empty() && e[1].url.is_empty());
        assert!(!e[1].fields.is_empty());
        assert_eq!(e[e.len() - 1].title, "NICE TO HAVE");
        let all: String = e
            .iter()
            .flat_map(|x| x.fields.iter().map(|f| f.value.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
        for i in 0..400 {
            assert!(all.contains(&format!("**Build Enabling Ring {i:03}**\n-# Jess")));
        }
    }

    #[test]
    fn long_nice_line_wraps_into_cont_lines() {
        let needs: Vec<Need> = (0..60)
            .map(|i| {
                need(
                    1,
                    &format!("Nice Ring Number {i:02}"),
                    "Ring",
                    "Ring",
                    1,
                    false,
                )
            })
            .collect();
        let msgs = render(&needs);
        let nice = embeds(&msgs)[1].description.clone();
        let lines: Vec<&str> = nice.lines().collect();
        assert!(lines.len() > 1);
        assert!(lines[0].starts_with("**Rings**: Nice Ring Number 00, "));
        assert!(
            lines[1..]
                .iter()
                .all(|l| l.starts_with("**Rings** (cont.): "))
        );
        for i in 0..60 {
            assert!(nice.contains(&format!("Nice Ring Number {i:02}")));
        }
    }

    #[test]
    fn many_wanters_collapse_into_more() {
        let long = |i: i64| format!("Player With A Long Name {i:04}");
        let needs: Vec<Need> = (0..100)
            .map(|i| need(i, "Headhunter", "Heavy Belt", "Belt", 1, true))
            .collect();
        let msgs = render_cards(&aggregate(&needs), &long, None, T);
        assert_limits(&msgs);
        let v = &msgs[0].embeds[0].fields[0].value;
        assert!(v.starts_with("**Headhunter** (100)\n-# Player With A Long Name 0000, "));
        assert!(v.ends_with(" more"), "{v}");
    }

    #[test]
    fn big_list_respects_every_limit() {
        let item = |i: usize| format!("Synthetic Unique {i:03} {}", "Q".repeat(80));
        let needs: Vec<Need> = (0..300)
            .flat_map(|i| {
                let slot = [
                    "Ring", "Belt", "Amulet", "Helmet", "Boots", "Gloves", "Jewel",
                ][i % 7];
                let core = i % 2 == 0;
                (0..3).map(move |k| {
                    need(
                        (i % 40 + k) as i64,
                        &item(i),
                        "A Fairly Long Base Type Name",
                        slot,
                        1 + (k as u32),
                        core,
                    )
                })
            })
            .collect();
        let long = |i: i64| format!("Somebody {i:02} {}", "x".repeat(20));
        let msgs = render_cards(&aggregate(&needs), &long, Some("https://site.example"), T);
        assert_limits(&msgs);
        assert!(msgs.len() > 1, "{} messages", msgs.len());
        let e = embeds(&msgs);
        assert!(e.iter().any(|x| x.title == "WANTED UNIQUES (cont.)"));
        assert!(e.iter().any(|x| x.title == "NICE TO HAVE (cont.)"));
        assert_eq!(e.iter().filter(|x| x.title == "WANTED UNIQUES").count(), 1);
        assert_eq!(e.iter().filter(|x| x.title == "NICE TO HAVE").count(), 1);
        let all: String = e
            .iter()
            .map(|x| {
                let f: Vec<&str> = x.fields.iter().map(|f| f.value.as_str()).collect();
                format!("{}\n{}", x.description, f.join("\n"))
            })
            .collect();
        for i in 0..300 {
            let name = clean(&item(i));
            assert_eq!(all.matches(&name).count(), 1, "{name}");
        }
    }

    #[test]
    fn packers_respect_limits() {
        let fields: Vec<ListField> = (0..60)
            .map(|i| field(&format!("F{i}"), &"v".repeat(1000)))
            .collect();
        let packed = pack_fields(ListEmbed::new("T", "", (1, 2, 3)), "T (cont.)", fields);
        assert!(
            packed
                .iter()
                .all(|e| e.units() <= EMBED_TOTAL_MAX && e.fields.len() <= FIELDS_MAX)
        );
        assert_eq!(packed.iter().map(|e| e.fields.len()).sum::<usize>(), 60);
        assert!(
            packed[1..]
                .iter()
                .all(|e| e.title == "T (cont.)" && e.colour == (1, 2, 3))
        );

        let lines: Vec<String> = (0..100)
            .map(|i| format!("{i:03}{}", "y".repeat(197)))
            .collect();
        let packed = pack_lines("N", "N (cont.)", (1, 2, 3), &lines);
        assert!(packed.len() > 1);
        assert!(
            packed
                .iter()
                .all(|e| units(&e.description) <= DESCRIPTION_MAX)
        );
        let back: Vec<String> = packed
            .iter()
            .flat_map(|e| e.description.lines().map(str::to_string))
            .collect();
        assert_eq!(back, lines);

        let small: Vec<ListEmbed> = (0..25)
            .map(|i| ListEmbed::new(&format!("{i}"), "", (0, 0, 0)))
            .collect();
        let msgs = pack_messages(small);
        assert_eq!(
            msgs.iter().map(|m| m.embeds.len()).collect::<Vec<_>>(),
            [10, 10, 5]
        );
    }
}
