//! Who's playing what: builds grouped by class and ascendancy, with player counts.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{00B7} middle dot,
//! \u{2022} bullet, \u{1F9D9} mage emoji.

use std::collections::{BTreeMap, HashSet};

use crate::classes::class_icon;
use crate::text::{WRAP, split_messages, wrap_items};

pub const NO_ASC: &str = "No ascendancy yet";

type Ascs = BTreeMap<String, Vec<(i64, String)>>;

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn players(entries: &[(i64, String)]) -> usize {
    entries
        .iter()
        .map(|(o, _)| *o)
        .collect::<HashSet<_>>()
        .len()
}

/// rows: (owner_id, build name, class, ascendancy).
pub fn render_roster(
    rows: &[(i64, String, String, String)],
    name_of: &dyn Fn(i64) -> String,
    class_filter: Option<&str>,
    limit: usize,
) -> Vec<String> {
    let class_filter = class_filter.filter(|c| !c.is_empty());
    let filtered: Vec<&(i64, String, String, String)>;
    if let Some(cf) = class_filter {
        filtered = rows
            .iter()
            .filter(|r| r.2.to_lowercase() == cf.trim().to_lowercase())
            .collect();
        if filtered.is_empty() {
            return vec![format!("Nobody is playing **{}** yet.", cf.trim())];
        }
    } else {
        filtered = rows.iter().collect();
    }
    if filtered.is_empty() {
        return vec!["No builds registered yet \u{2014} add one with /build add.".to_string()];
    }

    let known: Vec<_> = filtered.iter().filter(|r| !r.2.is_empty()).collect();
    let unknown: Vec<_> = filtered.iter().filter(|r| r.2.is_empty()).collect();
    let mut tree: BTreeMap<&str, Ascs> = BTreeMap::new();
    for r in &known {
        let asc = if r.3.is_empty() {
            NO_ASC.to_string()
        } else {
            r.3.clone()
        };
        tree.entry(r.2.as_str())
            .or_default()
            .entry(asc)
            .or_default()
            .push((r.0, r.1.clone()));
    }

    let title = match (class_filter, known.first()) {
        (Some(_), Some(k)) => format!("BUILDS \u{2014} {}", k.2),
        _ => "BUILDS".to_string(),
    };
    let owners: HashSet<i64> = filtered.iter().map(|r| r.0).collect();
    let mut out = vec![format!(
        "\u{1F9D9} **{title}** \u{2014} {} \u{00B7} {}",
        plural(owners.len(), "player"),
        plural(filtered.len(), "build")
    )];

    let entry = |o: i64, b: &str| format!("{} \u{2014} {b}", name_of(o));
    let class_players = |ascs: &Ascs| -> usize {
        let all: Vec<(i64, String)> = ascs.values().flatten().cloned().collect();
        players(&all)
    };

    let mut classes: Vec<(&str, &Ascs)> = tree.iter().map(|(c, a)| (*c, a)).collect();
    classes.sort_by_key(|(c, a)| (std::cmp::Reverse(class_players(a)), *c));
    for (cls, ascs) in classes {
        let icon = class_icon(cls);
        let label = if icon.is_empty() {
            format!("**{cls}**")
        } else {
            format!("{icon} **{cls}**")
        };
        out.push(String::new());
        out.push(format!(
            "{label} \u{2014} {}",
            plural(class_players(ascs), "player")
        ));
        let mut asc_list: Vec<(&String, &Vec<(i64, String)>)> = ascs.iter().collect();
        asc_list.sort_by_key(|(a, e)| {
            (
                std::cmp::Reverse(players(e)),
                a.as_str() == NO_ASC,
                a.as_str(),
            )
        });
        for (asc, entries) in asc_list {
            let mut entries = entries.clone();
            entries.sort_by_cached_key(|(o, b)| (name_of(*o).to_lowercase(), b.to_lowercase()));
            let items: Vec<String> = entries.iter().map(|(o, b)| entry(*o, b)).collect();
            out.extend(wrap_items(
                &format!("\u{2022} *{asc}* ({}): ", players(&entries)),
                &format!("\u{2022} *{asc}* (cont.): "),
                &items,
                WRAP,
            ));
        }
    }
    if !unknown.is_empty() {
        out.push(String::new());
        out.push("**Unknown class** \u{2014} re-add these builds to fill it in".to_string());
        let mut entries: Vec<_> = unknown.iter().map(|r| (r.0, r.1.as_str())).collect();
        entries.sort_by_cached_key(|(o, b)| (name_of(*o).to_lowercase(), b.to_lowercase()));
        let items: Vec<String> = entries.iter().map(|(o, b)| entry(*o, b)).collect();
        out.extend(wrap_items("\u{2022} ", "\u{2022} ", &items, WRAP));
    }
    split_messages(&out, limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::units;
    use std::collections::HashMap;

    fn name_of(i: i64) -> String {
        match i {
            1 => "Wanners".into(),
            2 => "Tal".into(),
            3 => "Mako".into(),
            4 => "Jess".into(),
            5 => "Rook".into(),
            6 => "Ash".into(),
            _ => format!("p{i}"),
        }
    }

    fn row(o: i64, b: &str, c: &str, a: &str) -> (i64, String, String, String) {
        (o, b.into(), c.into(), a.into())
    }

    fn rows() -> Vec<(i64, String, String, String)> {
        vec![
            row(1, "Minion Army Spirit Walker", "Huntress", "Spirit Walker"),
            row(2, "Twister Spirit Walker", "Huntress", "Spirit Walker"),
            row(3, "Lightning Spear Amazon", "Huntress", "Amazon"),
            row(4, "Ice Strike Invoker", "Monk", "Invoker"),
            row(4, "Backup Invoker", "Monk", "Invoker"),
            row(5, "Tempest Flurry", "Monk", "Invoker"),
            row(6, "Contagion Lich", "Witch", "Lich"),
        ]
    }

    fn rr(rows: &[(i64, String, String, String)], cf: Option<&str>) -> Vec<String> {
        let _g = crate::mechanics::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        crate::classes::set_class_icons(HashMap::new());
        render_roster(rows, &name_of, cf, 2000)
    }

    #[test]
    fn exact_format() {
        assert_eq!(
            rr(&rows(), None),
            vec![
                "\u{1F9D9} **BUILDS** \u{2014} 6 players \u{00B7} 7 builds\n\
                 \n**Huntress** \u{2014} 3 players\n\
                 \u{2022} *Spirit Walker* (2): Tal \u{2014} Twister Spirit Walker, Wanners \u{2014} Minion Army Spirit Walker\n\
                 \u{2022} *Amazon* (1): Mako \u{2014} Lightning Spear Amazon\n\
                 \n**Monk** \u{2014} 2 players\n\
                 \u{2022} *Invoker* (2): Jess \u{2014} Backup Invoker, Jess \u{2014} Ice Strike Invoker, Rook \u{2014} Tempest Flurry\n\
                 \n**Witch** \u{2014} 1 player\n\
                 \u{2022} *Lich* (1): Ash \u{2014} Contagion Lich"
            ]
        );
    }

    #[test]
    fn class_filter_case_insensitive() {
        let out = rr(&rows(), Some("monk"));
        assert_eq!(out.len(), 1);
        assert!(out[0].starts_with(
            "\u{1F9D9} **BUILDS \u{2014} Monk** \u{2014} 2 players \u{00B7} 3 builds\n"
        ));
        assert!(!out[0].contains("Huntress") && !out[0].contains("Witch"));
    }

    #[test]
    fn class_filter_nobody() {
        assert_eq!(
            rr(&rows(), Some("Druid")),
            vec!["Nobody is playing **Druid** yet."]
        );
    }

    #[test]
    fn unknown_class_and_no_ascendancy() {
        let r = vec![
            row(1, "Old build", "", ""),
            row(2, "Fresh Witch", "Witch", ""),
        ];
        let out = rr(&r, None).remove(0);
        assert!(out.contains(
            "**Witch** \u{2014} 1 player\n\u{2022} *No ascendancy yet* (1): Tal \u{2014} Fresh Witch"
        ));
        assert!(out.ends_with(
            "**Unknown class** \u{2014} re-add these builds to fill it in\n\u{2022} Wanners \u{2014} Old build"
        ));
    }

    #[test]
    fn empty() {
        assert_eq!(
            rr(&[], None),
            vec!["No builds registered yet \u{2014} add one with /build add."]
        );
    }

    #[test]
    fn long_roster_splits_under_limit() {
        let r: Vec<_> = (0..200)
            .map(|i| {
                row(
                    i,
                    &format!("Build number {i:03} with a long name"),
                    "Monk",
                    "Invoker",
                )
            })
            .collect();
        let chunks = rr(&r, None);
        assert!(chunks.iter().all(|c| units(c) <= 2000));
        let joined = chunks.join("\n");
        assert!((0..200).all(|i| joined.contains(&format!("Build number {i:03}"))));
    }

    #[test]
    fn class_icon_rendered_when_set() {
        let _g = crate::mechanics::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        crate::classes::set_class_icons(HashMap::from([(
            "Monk".to_string(),
            "<:poe2_class_monk:1>".to_string(),
        )]));
        let out = render_roster(
            &[row(1, "Ice Strike", "Monk", "Invoker")],
            &|_| "Jess".into(),
            None,
            2000,
        )
        .remove(0);
        crate::classes::set_class_icons(HashMap::new());
        assert!(out.contains("<:poe2_class_monk:1> **Monk** \u{2014} 1 player"));
    }
}
