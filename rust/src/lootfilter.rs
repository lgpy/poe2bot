//! Build a PoE2 loot-filter snippet that highlights the base types of wanted uniques.
//!
//! Two tiers: build-enabling bases get a loud block (first, so it wins), nice-to-have bases a quieter one.

use std::collections::BTreeSet;

use chrono::NaiveDate;

use crate::wanted::WantedLine;

const CORE_STYLE: [&str; 7] = [
    "    SetFontSize 45",
    "    SetTextColor 255 255 255 255",
    "    SetBorderColor 255 0 255 255",
    "    SetBackgroundColor 175 96 37 255",
    "    PlayAlertSound 6 300",
    "    PlayEffect Pink",
    "    MinimapIcon 0 Pink Star",
];
const NICE_STYLE: [&str; 4] = [
    "    SetFontSize 40",
    "    SetTextColor 255 255 255 255",
    "    SetBorderColor 175 96 37 255",
    "    MinimapIcon 2 Brown Circle",
];

fn bases<'a>(lines: impl Iterator<Item = &'a WantedLine>) -> BTreeSet<String> {
    lines
        .filter(|l| !l.base.contains('"') && !l.base.trim().is_empty())
        .map(|l| l.base.clone())
        .collect()
}

fn block(title: &str, bases: &BTreeSet<String>, style: &[&str]) -> Vec<String> {
    let names: Vec<String> = bases.iter().map(|b| format!("\"{b}\"")).collect();
    let mut v = vec![
        format!("# {title}"),
        "Show".to_string(),
        "    Rarity Unique".to_string(),
        format!("    BaseType == {}", names.join(" ")),
    ];
    v.extend(style.iter().map(|s| s.to_string()));
    v
}

/// `today` defaults to the local date.
pub fn build_filter(lines: &[WantedLine], today: Option<NaiveDate>) -> String {
    let today = today.unwrap_or_else(|| chrono::Local::now().date_naive());
    let mut out: Vec<String> = vec![
        "# PoE2 wanted uniques — paste at the TOP of your filter".to_string(),
        format!(
            "# Generated {}. Highlights base types; other uniques on these bases light up too.",
            today.format("%Y-%m-%d")
        ),
    ];
    let core = bases(lines.iter().filter(|l| l.core));
    let nice: BTreeSet<String> = bases(lines.iter().filter(|l| !l.core))
        .difference(&core)
        .cloned()
        .collect();
    if core.is_empty() && nice.is_empty() {
        out.push("# Nothing wanted right now.".to_string());
    }
    if !core.is_empty() {
        out.extend(block("Build-enabling", &core, &CORE_STYLE));
    }
    if !nice.is_empty() {
        if !core.is_empty() {
            out.push(String::new());
        }
        out.extend(block("Nice to have", &nice, &NICE_STYLE));
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d() -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(2026, 11, 21)
    }

    const HEADER: &str = "# PoE2 wanted uniques — paste at the TOP of your filter\n\
        # Generated 2026-11-21. Highlights base types; other uniques on these bases light up too.\n";
    const CORE: &str = "    SetFontSize 45\n\
        \x20   SetTextColor 255 255 255 255\n\
        \x20   SetBorderColor 255 0 255 255\n\
        \x20   SetBackgroundColor 175 96 37 255\n\
        \x20   PlayAlertSound 6 300\n\
        \x20   PlayEffect Pink\n\
        \x20   MinimapIcon 0 Pink Star\n";
    const NICE: &str = "    SetFontSize 40\n\
        \x20   SetTextColor 255 255 255 255\n\
        \x20   SetBorderColor 175 96 37 255\n\
        \x20   MinimapIcon 2 Brown Circle\n";

    fn wl(name: &str, base: &str, core: bool) -> WantedLine {
        WantedLine {
            name: name.into(),
            base: base.into(),
            slot: "Ring".into(),
            wanters: vec![(1, 1)],
            core,
        }
    }

    #[test]
    fn two_tier_blocks_core_first() {
        let out = build_filter(
            &[
                wl("Headhunter", "Heavy Belt", true),
                wl("Ventor's Gamble", "Gold Ring", false),
                wl("Kalandra's Touch", "Ring", true),
                wl("Other", "Heavy Belt", false),
            ],
            d(),
        );
        let expected = format!(
            "{HEADER}# Build-enabling\nShow\n    Rarity Unique\n    BaseType == \"Heavy Belt\" \"Ring\"\n{CORE}\
             \n# Nice to have\nShow\n    Rarity Unique\n    BaseType == \"Gold Ring\"\n{NICE}"
        );
        assert_eq!(out, expected);
    }

    #[test]
    fn only_nice() {
        let out = build_filter(
            &[wl("A", "Gold Ring", false), wl("B", "Gold Ring", false)],
            d(),
        );
        assert_eq!(
            out,
            format!(
                "{HEADER}# Nice to have\nShow\n    Rarity Unique\n    BaseType == \"Gold Ring\"\n{NICE}"
            )
        );
    }

    #[test]
    fn empty() {
        assert_eq!(
            build_filter(&[], d()),
            format!("{HEADER}# Nothing wanted right now.\n")
        );
    }

    #[test]
    fn quotes_in_base_skipped() {
        let out = build_filter(
            &[wl("A", "Bad \"Base", false), wl("B", "Gold Ring", false)],
            d(),
        );
        assert!(out.contains("    BaseType == \"Gold Ring\"\n"));
        assert!(!out.contains("Bad"));
        assert!(
            build_filter(&[wl("A", "Bad \"Base", false)], d())
                .ends_with("# Nothing wanted right now.\n")
        );
    }
}
