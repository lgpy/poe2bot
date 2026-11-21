//! What everyone is farming: mechanics with player counts and names.

use std::collections::{BTreeMap, BTreeSet};

use crate::mechanics::{MECHANICS, icon};
use crate::text::{WRAP, split_messages, wrap_items};

fn index(m: &str) -> usize {
    MECHANICS
        .iter()
        .position(|x| *x == m)
        .unwrap_or(MECHANICS.len())
}

/// rows: (owner_id, mechanic).
pub fn render_farms(
    rows: &[(i64, String)],
    name_of: &dyn Fn(i64) -> String,
    limit: usize,
) -> Vec<String> {
    if rows.is_empty() {
        return vec!["Nobody has said what they're farming yet — use /farming.".to_string()];
    }
    let mut by_mech: BTreeMap<&str, BTreeSet<i64>> = BTreeMap::new();
    for (owner, mech) in rows {
        by_mech.entry(mech.as_str()).or_default().insert(*owner);
    }
    let players: BTreeSet<i64> = rows.iter().map(|r| r.0).collect();
    let s = if players.len() != 1 { "s" } else { "" };
    let mut out = vec![
        format!("**FARMING** — {} player{s}", players.len()),
        String::new(),
    ];
    let mut mechs: Vec<(&str, &BTreeSet<i64>)> = by_mech.iter().map(|(m, o)| (*m, o)).collect();
    mechs.sort_by_key(|(m, o)| (std::cmp::Reverse(o.len()), index(m), *m));
    for (mech, owners) in mechs {
        let mut names: Vec<String> = owners.iter().map(|o| name_of(*o)).collect();
        names.sort_by_cached_key(|n| n.to_lowercase());
        let ic = icon(mech);
        let label = if ic.is_empty() {
            format!("**{mech}**")
        } else {
            format!("{ic} **{mech}**")
        };
        out.extend(wrap_items(
            &format!("{label} ({}): ", names.len()),
            &format!("{label} (cont.): "),
            &names,
            WRAP,
        ));
    }
    split_messages(&out, limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mechanics::{ICONS, set_custom_icons};
    use std::collections::HashMap;

    fn name_of(i: i64) -> String {
        match i {
            1 => "Wanners".into(),
            2 => "Tal".into(),
            3 => "Mako".into(),
            4 => "Jess".into(),
            _ => format!("p{i}"),
        }
    }

    fn rows(v: &[(i64, &str)]) -> Vec<(i64, String)> {
        v.iter().map(|(o, m)| (*o, m.to_string())).collect()
    }

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        let g = crate::mechanics::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        set_custom_icons(HashMap::new());
        g
    }

    fn ic(m: &str) -> &'static str {
        ICONS
            .iter()
            .find(|(k, _)| *k == m)
            .map(|(_, v)| *v)
            .unwrap_or("")
    }

    #[test]
    fn every_mechanic_has_an_icon() {
        let keys: BTreeSet<&str> = ICONS.iter().map(|(k, _)| *k).collect();
        let mechs: BTreeSet<&str> = MECHANICS.iter().copied().collect();
        assert_eq!(keys, mechs);
        assert!(ICONS.iter().all(|(_, v)| !v.is_empty()));
    }

    #[test]
    fn exact_format_sorted_by_popularity_then_list_order() {
        let _g = lock();
        let r = rows(&[
            (1, "Ritual"),
            (2, "Breach"),
            (3, "Breach"),
            (4, "Breach"),
            (4, "Delirium"),
            (1, "Delirium"),
        ]);
        assert_eq!(
            render_farms(&r, &name_of, 2000),
            vec![format!(
                "**FARMING** — 4 players\n\
                 \n{} **Breach** (3): Jess, Mako, Tal\n\
                 {} **Delirium** (2): Jess, Wanners\n\
                 {} **Ritual** (1): Wanners",
                ic("Breach"),
                ic("Delirium"),
                ic("Ritual")
            )]
        );
    }

    #[test]
    fn unknown_mechanic_still_renders() {
        let _g = lock();
        let out = render_farms(&rows(&[(1, "Heist")]), &name_of, 2000).remove(0);
        assert!(out.ends_with("**Heist** (1): Wanners"));
    }

    #[test]
    fn empty() {
        assert_eq!(
            render_farms(&[], &name_of, 2000),
            vec!["Nobody has said what they're farming yet — use /farming."]
        );
    }

    #[test]
    fn many_players_wrap() {
        let _g = lock();
        let r: Vec<(i64, String)> = (0..300).map(|i| (i, "Breach".to_string())).collect();
        let chunks = render_farms(&r, &name_of, 2000);
        assert!(chunks.iter().all(|c| crate::text::units(c) <= 2000));
        let joined = chunks.join("\n");
        assert!((5..300).all(|i| joined.contains(&format!("p{i}"))));
    }
}
