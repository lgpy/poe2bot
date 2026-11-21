//! Helpers for fitting text into Discord messages.

pub const WRAP: usize = 500;

/// Length as Discord counts it (UTF-16 code units).
pub fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Join items with ", " after prefix; start a new line (with cont_prefix) instead of exceeding width.
pub fn wrap_items(prefix: &str, cont_prefix: &str, items: &[String], width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = prefix.to_string();
    let mut fresh = true;
    for item in items {
        if !fresh && units(&format!("{cur}, {item}")) > width {
            out.push(std::mem::take(&mut cur));
            cur = format!("{cont_prefix}{item}");
        } else {
            if !fresh {
                cur.push_str(", ");
            }
            cur.push_str(item);
        }
        fresh = false;
    }
    out.push(cur);
    out
}

/// Pack lines into messages of at most `limit` units, splitting only between lines.
pub fn split_messages(lines: &[String], limit: usize) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();
    let mut buf: Vec<&str> = Vec::new();
    let mut size = 0usize;
    let flush = |buf: &[&str]| buf.join("\n").trim_matches('\n').to_string();
    for ln in lines {
        let mut line: &str = ln;
        // a single absurdly long line is truncated rather than breaking the split
        while units(line) > limit {
            let mut end = line.len() - 1;
            while !line.is_char_boundary(end) {
                end -= 1;
            }
            line = &line[..end];
        }
        let mut extra = units(line) + usize::from(!buf.is_empty());
        if !buf.is_empty() && size + extra > limit {
            chunks.push(flush(&buf));
            buf.clear();
            size = 0;
            extra = units(line);
        }
        if buf.is_empty() && line.is_empty() {
            continue;
        }
        buf.push(line);
        size += extra;
    }
    if !buf.is_empty() {
        chunks.push(flush(&buf));
    }
    chunks
}
#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn units_counts_utf16() {
        assert_eq!(units("abc"), 3);
        assert_eq!(units("🔥"), 2);
        assert_eq!(units("é"), 1);
        assert_eq!(units(""), 0);
    }

    #[test]
    fn wrap_items_joins_with_comma() {
        assert_eq!(
            wrap_items("P: ", "  ", &s(&["a", "b", "c"]), WRAP),
            vec!["P: a, b, c"]
        );
        assert_eq!(wrap_items("P: ", "  ", &[], WRAP), vec!["P: "]);
    }

    #[test]
    fn wrap_items_wraps_without_losing_items() {
        let items: Vec<String> = (0..300)
            .map(|i| format!("Nice Ring Number {i:03}"))
            .collect();
        let lines = wrap_items("**Rings:** ", "  ", &items, 500);
        assert!(lines.len() > 1);
        for l in &lines {
            assert!(units(l) <= 500, "{}", units(l));
        }
        assert!(lines[1].starts_with("  Nice Ring"));
        let rejoined = lines.join(", ");
        for it in &items {
            assert!(rejoined.contains(it.as_str()));
        }
        // exact small case: width 10
        assert_eq!(
            wrap_items("P:", ">", &s(&["aaaa", "bbbb", "cc"]), 10),
            vec!["P:aaaa", ">bbbb, cc"]
        );
    }

    #[test]
    fn split_messages_packs_and_limits() {
        let lines = s(&["aaaa", "bbbb", "cccc"]);
        assert_eq!(split_messages(&lines, 9), vec!["aaaa\nbbbb", "cccc"]);
        assert_eq!(split_messages(&lines, 100), vec!["aaaa\nbbbb\ncccc"]);
        assert!(split_messages(&[], 2000).is_empty());
    }

    #[test]
    fn split_messages_skips_leading_blank_and_trims_newlines() {
        assert_eq!(
            split_messages(&s(&["", "a", "", "b", ""]), 2000),
            vec!["a\n\nb"]
        );
        assert_eq!(split_messages(&s(&["a", "", "b"]), 3), vec!["a", "b"]);
    }

    #[test]
    fn split_messages_counts_utf16_units() {
        let lines: Vec<String> = (0..200).map(|i| format!("🔥🔥🔥 Unique {i:03}")).collect();
        let chunks = split_messages(&lines, 2000);
        assert!(chunks.len() > 1);
        for c in &chunks {
            assert!(units(c) <= 2000);
        }
        assert_eq!(chunks.join("\n").lines().count(), 200);
    }

    #[test]
    fn split_messages_truncates_overlong_line() {
        let chunks = split_messages(&["🔥".repeat(1500)], 2000);
        assert_eq!(chunks.len(), 1);
        assert_eq!(units(&chunks[0]), 2000);
    }
}
