//! Which words the game underlines in a modifier line.
//!
//! Copied item text doesn't say, so each line is matched against the game's own wording
//! (`data/underlines.txt`, rebuilt with `data/make_underlines.py`).

use std::sync::LazyLock;

/// One wording per line: underlined words in `[brackets]`, `#` where a number goes.
static WORDINGS: LazyLock<Vec<Wording>> =
    LazyLock::new(|| include_str!("../data/underlines.txt").lines().map(Wording::new).collect());

struct Wording {
    /// The stretches between numbers, without brackets.
    plain: Vec<String>,
    /// The same stretches, with brackets.
    marked: Vec<String>,
    /// How many bytes are underlined.
    underlined: usize,
}

impl Wording {
    fn new(line: &str) -> Self {
        let marked: Vec<String> = line.split('#').map(str::to_string).collect();
        let plain = marked.iter().map(|s| s.replace(['[', ']'], "")).collect();
        let underlined = line
            .split('[')
            .skip(1)
            .filter_map(|s| s.find(']'))
            .sum();
        Self { plain, marked, underlined }
    }

    /// The numbers `text` has in this wording's gaps, if it is worded this way.
    fn numbers<'a>(&self, text: &'a str) -> Option<Vec<&'a str>> {
        let mut rest = text.strip_prefix(self.plain[0].as_str())?;
        let mut numbers = Vec::new();
        for next in &self.plain[1..] {
            let (number, after) = rest.split_at(number_length(rest)?);
            numbers.push(number);
            rest = after.strip_prefix(next.as_str())?;
        }
        rest.is_empty().then_some(numbers)
    }

    /// How much of the wording is fixed text. More means a closer match.
    fn fixed(&self) -> usize {
        self.plain.iter().map(String::len).sum()
    }
}

/// The length of the number that `s` starts with, such as `+84`, `-5` or `1.5`.
fn number_length(s: &str) -> Option<usize> {
    let sign = usize::from(s.starts_with(['+', '-']));
    let digits = &s[sign..];
    let mut end = digits
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(digits.len());
    // A full stop that ends a sentence isn't part of the number.
    end = digits[..end].trim_end_matches('.').len();
    (end > 0).then_some(sign + end)
}

/// `text` with the underlined words in `[brackets]`. None if the game's wording isn't known,
/// so the website can fall back to its short list of words.
pub fn mark(text: &str) -> Option<String> {
    if text.contains(['[', ']']) {
        return None;
    }
    let (wording, numbers, _) = WORDINGS
        .iter()
        .filter_map(|w| {
            let numbers = w.numbers(text)?;
            // The closest wording wins. Some come both with and without underlines, or with
            // longer and shorter ones: take the shortest underline there is, as in game.
            let rank = (std::cmp::Reverse(w.fixed()), w.underlined == 0, w.underlined);
            Some((w, numbers, rank))
        })
        .min_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.marked.cmp(&b.0.marked)))?;
    let mut out = wording.marked[0].clone();
    for (number, next) in numbers.iter().zip(&wording.marked[1..]) {
        out.push_str(number);
        out.push_str(next);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::mark;

    /// Read off in-game screenshots.
    #[test]
    fn underlines_match_the_game() {
        for expected in [
            "Adds 5 to 12 [Physical] Damage to [Attacks]",
            "Adds 11 to 20 [Physical] Damage to [Attacks]",
            "Adds 1 to 62 [Lightning] damage to [Attacks]",
            "+116 to maximum Life",
            "13% increased [Rarity of Items] found",
            "24% increased [Critical Damage Bonus]",
            "+29 to [Dexterity]",
            "60% increased [Armour], [Evasion] and [Energy Shield]",
            "+84 to [Evasion] Rating",
            "39% increased [Evasion] Rating",
            "+295 to [Evasion] Rating",
            "25% reduced [Attribute] Requirements",
            "+43% to [Cold Resistance]",
            "+39% to [Lightning Resistance]",
        ] {
            let copied = expected.replace(['[', ']'], "");
            assert_eq!(mark(&copied).as_deref(), Some(expected));
        }
    }

    #[test]
    fn unknown_wording_is_left_to_the_website() {
        assert_eq!(mark("Does something no item has ever done"), None);
        assert_eq!(mark("+ to maximum Life"), None);
    }
}
