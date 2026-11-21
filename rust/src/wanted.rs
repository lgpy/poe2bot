//! Combine everyone's needs into the shared list and render it as Discord messages.

use std::collections::{BTreeMap, HashMap};

use crate::db::Need;
use crate::pob::SLOT_ORDER;
use crate::text::{WRAP, split_messages, wrap_items};

pub const EMPTY_TEXT: &str =
    "📜 **WANTED UNIQUES** — nothing wanted right now. Add a build with /build add.";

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

fn slot_index(slot: &str) -> usize {
    SLOT_ORDER
        .iter()
        .position(|s| *s == slot)
        .unwrap_or(SLOT_ORDER.len())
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

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

pub fn render_list(
    lines: &[WantedLine],
    name_of: &dyn Fn(i64) -> String,
    limit: usize,
) -> Vec<String> {
    if lines.is_empty() {
        return vec![EMPTY_TEXT.to_string()];
    }
    let players: std::collections::HashSet<i64> = lines
        .iter()
        .flat_map(|l| l.wanters.iter().map(|(o, _)| *o))
        .collect();
    let mut core: Vec<&WantedLine> = lines.iter().filter(|l| l.core).collect();
    core.sort_by_cached_key(|l| {
        (
            slot_index(&l.slot),
            std::cmp::Reverse(l.wanters.len()),
            l.name.to_lowercase(),
        )
    });
    let nice: Vec<&WantedLine> = lines.iter().filter(|l| !l.core).collect();
    let mut out: Vec<String> = vec![format!(
        "📜 **WANTED UNIQUES** — {} build-enabling · {} nice-to-have · {}",
        core.len(),
        nice.len(),
        plural(players.len(), "player")
    )];
    if !core.is_empty() {
        out.push(String::new());
        out.push("🔥 **BUILD-ENABLING — pick these up!**".to_string());
        let mut current_slot: Option<&str> = None;
        for l in &core {
            if current_slot != Some(l.slot.as_str()) {
                current_slot = Some(l.slot.as_str());
                out.push(format!("__{}__", slot_plural(&l.slot)));
            }
            let who = l
                .wanters
                .iter()
                .map(|(o, r)| {
                    let mut s = name_of(*o);
                    if *r > 1 {
                        s.push_str(&format!(" ×{r}"));
                    }
                    s
                })
                .collect::<Vec<_>>()
                .join(", ");
            let base = if l.base.is_empty() {
                String::new()
            } else {
                format!(" ({})", l.base)
            };
            let demand = if l.wanters.len() > 1 {
                format!(" **[{}]**", l.wanters.len())
            } else {
                String::new()
            };
            out.push(format!("• **{}**{base} — {who}{demand}", l.name));
        }
    }
    if !nice.is_empty() {
        out.push(String::new());
        out.push("✨ **Nice to have**".to_string());
        let mut by_slot: BTreeMap<(usize, &str), Vec<&WantedLine>> = BTreeMap::new();
        for l in &nice {
            by_slot
                .entry((slot_index(&l.slot), l.slot.as_str()))
                .or_default()
                .push(l);
        }
        for ((_, slot), mut items) in by_slot {
            items.sort_by_cached_key(|l| {
                (std::cmp::Reverse(l.wanters.len()), l.name.to_lowercase())
            });
            let labels: Vec<String> = items
                .iter()
                .map(|l| {
                    if l.wanters.len() > 1 {
                        format!("{} ({})", l.name, l.wanters.len())
                    } else {
                        l.name.clone()
                    }
                })
                .collect();
            let label = slot_plural(slot);
            out.extend(wrap_items(
                &format!("__{label}__: "),
                &format!("__{label}__ (cont.): "),
                &labels,
                WRAP,
            ));
        }
    }
    split_messages(&out, limit)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn rl(lines: &[WantedLine]) -> Vec<String> {
        render_list(lines, &name_of, 2000)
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
    fn render_tiers_exact_format() {
        let lines = aggregate(&[
            need(1, "Headhunter", "Heavy Belt", "Belt", 1, true),
            need(2, "Headhunter", "Heavy Belt", "Belt", 1, false),
            need(3, "Kalandra's Touch", "Ring", "Ring", 2, true),
            need(1, "Ventor's Gamble", "Gold Ring", "Ring", 1, false),
            need(2, "Ventor's Gamble", "Gold Ring", "Ring", 1, false),
            need(3, "Evergrasping Ring", "Pearl Ring", "Ring", 1, false),
            need(3, "Soul Tether", "Utility Belt", "Belt", 1, false),
        ]);
        assert_eq!(
            rl(&lines),
            vec![
                "📜 **WANTED UNIQUES** — 2 build-enabling · 3 nice-to-have · 3 players\n\
                 \n🔥 **BUILD-ENABLING — pick these up!**\n\
                 __Rings__\n\
                 • **Kalandra's Touch** (Ring) — Rook ×2\n\
                 __Belts__\n\
                 • **Headhunter** (Heavy Belt) — Jess, Mako **[2]**\n\
                 \n✨ **Nice to have**\n\
                 __Rings__: Ventor's Gamble (2), Evergrasping Ring\n\
                 __Belts__: Soul Tether"
            ]
        );
    }

    #[test]
    fn core_grouped_by_slot_then_demand() {
        let lines = aggregate(&[
            need(1, "A Ring", "Ring", "Ring", 1, true),
            need(1, "B Ring", "Ring", "Ring", 1, true),
            need(2, "B Ring", "Ring", "Ring", 1, true),
            need(1, "Belt One", "Belt", "Belt", 1, true),
            need(1, "A Helm", "Helm", "Helmet", 1, true),
        ]);
        let out = rl(&lines).remove(0);
        let ix = |s: &str| out.find(s).unwrap();
        assert!(ix("__Helmets__") < ix("A Helm") && ix("A Helm") < ix("__Rings__"));
        assert!(
            ix("__Rings__") < ix("B Ring")
                && ix("B Ring") < ix("A Ring")
                && ix("A Ring") < ix("__Belts__")
        );
        assert!(ix("__Belts__") < ix("Belt One"));
    }

    #[test]
    fn only_nice_section_when_nothing_core() {
        let out = rl(&aggregate(&[need(
            1,
            "Headhunter",
            "Heavy Belt",
            "Belt",
            1,
            false,
        )]))
        .remove(0);
        assert!(
            out.starts_with(
                "📜 **WANTED UNIQUES** — 0 build-enabling · 1 nice-to-have · 1 player\n"
            )
        );
        assert!(!out.contains("BUILD-ENABLING"));
        assert!(out.ends_with("__Belts__: Headhunter"));
    }

    #[test]
    fn unknown_base_omits_parens() {
        let lines = aggregate(&[need(1, "Trenchtimbre", "", "Weapon", 1, true)]);
        assert!(rl(&lines)[0].ends_with("• **Trenchtimbre** — Jess"));
    }

    #[test]
    fn empty() {
        assert_eq!(
            rl(&[]),
            vec!["📜 **WANTED UNIQUES** — nothing wanted right now. Add a build with /build add."]
        );
    }

    #[test]
    fn limit_counts_utf16_units() {
        let needs: Vec<Need> = (0..200)
            .map(|i| need(1, &format!("🔥🔥🔥 Unique {i:03}"), "Base", "Ring", 1, true))
            .collect();
        for c in rl(&aggregate(&needs)) {
            assert!(crate::text::units(&c) <= 2000);
        }
    }

    #[test]
    fn long_nice_slot_line_wraps_without_losing_items() {
        let needs: Vec<Need> = (0..300)
            .map(|i| {
                need(
                    1,
                    &format!("Nice Ring Number {i:03}"),
                    "Ring",
                    "Ring",
                    1,
                    false,
                )
            })
            .collect();
        let chunks = rl(&aggregate(&needs));
        assert!(chunks.iter().all(|c| c.chars().count() <= 2000));
        let joined = chunks.join("\n");
        for i in 0..300 {
            assert!(joined.contains(&format!("Nice Ring Number {i:03}")));
        }
    }

    #[test]
    fn splits_on_line_boundaries() {
        let needs: Vec<Need> = (0..300)
            .map(|i| {
                need(
                    1 + i % 3,
                    &format!("Unique Number {i:03}"),
                    "Some Long Base Type",
                    "Ring",
                    1,
                    true,
                )
            })
            .collect();
        let chunks = rl(&aggregate(&needs));
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|c| c.chars().count() <= 2000));
        assert!(chunks[0].starts_with("📜 **WANTED UNIQUES**"));
        assert!(chunks[1..].iter().all(|c| !c.contains("WANTED UNIQUES")));
        let joined = chunks.join("\n");
        for i in 0..300 {
            assert!(joined.contains(&format!(
                "• **Unique Number {i:03}** (Some Long Base Type) — "
            )));
        }
    }
}
