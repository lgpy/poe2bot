//! /guide: the player guide (docs/player-guide.md, built into the program) as embeds.

use crate::commands::{Card, Reply, send};
use crate::reply_cleanup::Retention;
use crate::state::{Context, Error};

/// The guide's source, embedded at compile time.
pub const GUIDE_MD: &str = include_str!("../../../docs/player-guide.md");

/// The site's gold, rgb(201,163,91).
pub const GOLD: (u8, u8, u8) = (201, 163, 91);

/// Discord's limits for embeds.
pub const MAX_DESCRIPTION: usize = 4096;
pub const MAX_TITLE: usize = 256;
pub const MAX_EMBEDS: usize = 10;
pub const MAX_TOTAL: usize = 6000;

/// `<!-- ===== MESSAGE n ===== -->`
fn is_marker(line: &str) -> bool {
    let Some(rest) = line.trim().strip_prefix("<!--") else {
        return false;
    };
    let Some(inner) = rest.strip_suffix("-->") else {
        return false;
    };
    let Some(inner) = inner
        .trim()
        .strip_prefix("=====")
        .and_then(|s| s.strip_suffix("====="))
    else {
        return false;
    };
    inner
        .trim()
        .strip_prefix("MESSAGE")
        .is_some_and(|n| !n.trim().is_empty() && n.trim().chars().all(|c| c.is_ascii_digit()))
}

/// A line that is nothing but an HTML comment.
fn is_comment(line: &str) -> bool {
    let t = line.trim();
    t.starts_with("<!--") && t.ends_with("-->")
}

/// Split the guide into one card per MESSAGE block: the first `# ` / `## ` line is the title, the
/// rest (with `## Heading` turned into `**Heading**`) is the description. Text before the first
/// marker and other HTML comments are ignored; blocks without any text are skipped.
pub fn parse_guide(md: &str) -> Vec<Card> {
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    for line in md.lines() {
        if is_marker(line) {
            blocks.push(Vec::new());
        } else if is_comment(line) {
            continue;
        } else if let Some(block) = blocks.last_mut() {
            block.push(line);
        }
    }
    blocks.iter().filter_map(|b| block_card(b)).collect()
}

fn heading(line: &str) -> Option<&str> {
    let t = line.trim_end();
    t.strip_prefix("## ")
        .or_else(|| t.strip_prefix("# "))
        .map(str::trim)
}

fn block_card(lines: &[&str]) -> Option<Card> {
    let title_at = lines.iter().position(|l| heading(l).is_some());
    let title = title_at
        .and_then(|i| heading(lines[i]))
        .unwrap_or("")
        .to_string();
    let body: Vec<String> = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != title_at)
        .map(|(_, l)| match l.trim_end().strip_prefix("## ") {
            Some(h) => format!("**{}**", h.trim()),
            None => l.trim_end().to_string(),
        })
        .collect();
    let description = body.join("\n").trim().to_string();
    if title.is_empty() && description.is_empty() {
        return None;
    }
    Some(Card {
        title,
        description,
        colour: GOLD,
        ..Default::default()
    })
}

/// The guide as a reply: every embed in one message; private unless `public`.
pub fn handle_guide(md: &str, public: bool) -> Reply {
    let mut cards = parse_guide(md).into_iter();
    Reply {
        content: String::new(),
        ephemeral: !public,
        embed: cards.next(),
        extra_embeds: cards.collect(),
        // a public guide stays (so it can be pinned); a private one stays as long as a picker
        retention: if public {
            Retention::Never
        } else {
            Retention::Long
        },
        ..Default::default()
    }
}

/// How to use the league bot
#[poise::command(slash_command, rename = "guide")]
pub async fn guide(
    ctx: Context<'_>,
    #[description = "Post it in the channel for everyone"]
    #[flag]
    public: bool,
) -> Result<(), Error> {
    send(ctx, handle_guide(GUIDE_MD, public)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> usize {
        s.chars().count()
    }

    #[test]
    fn splits_blocks_and_formats() {
        let md = "<!-- header -->\nignored text\n\n\
<!-- ===== MESSAGE 1 ===== -->\n# Title one\n<!-- note -->\nHello **bold** `code`\n\n## Part\n\u{2022} a\n1. b\n\n\
<!-- ===== MESSAGE 2 ===== -->\nintro\n## Second\nbody\n";
        let cards = parse_guide(md);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].title, "Title one");
        assert_eq!(
            cards[0].description,
            "Hello **bold** `code`\n\n**Part**\n\u{2022} a\n1. b"
        );
        assert_eq!(cards[0].colour, (201, 163, 91));
        // title is the first heading line even when text comes before it
        assert_eq!(cards[1].title, "Second");
        assert_eq!(cards[1].description, "intro\nbody");
    }

    #[test]
    fn marker_detection() {
        assert!(is_marker("<!-- ===== MESSAGE 12 ===== -->"));
        assert!(!is_marker("<!-- ===== MESSAGE x ===== -->"));
        assert!(!is_marker("<!-- MESSAGE 1 -->"));
        assert!(!is_marker("# MESSAGE 1"));
    }

    #[test]
    fn real_guide_fits_discord_limits() {
        let cards = parse_guide(GUIDE_MD);
        assert!(!cards.is_empty() && cards.len() <= MAX_EMBEDS);
        let mut total = 0;
        for c in &cards {
            assert!(!c.title.is_empty());
            assert!(chars(&c.description) <= MAX_DESCRIPTION);
            assert!(chars(&c.title) <= MAX_TITLE);
            assert!(!c.description.contains("<!--"));
            assert!(!c.title.to_lowercase().contains("/filter"));
            assert!(!c.description.to_lowercase().contains("/filter"));
            total += chars(&c.title) + chars(&c.description);
        }
        assert!(total <= MAX_TOTAL, "total {total}");
        assert!(!GUIDE_MD.to_lowercase().contains("/filter"));
        // no emojis anywhere in the guide
        assert!(
            GUIDE_MD
                .chars()
                .all(|c| (c as u32) < 0x2600 || c == '\u{2022}')
        );
        let last = cards.last().map(|c| c.description.as_str()).unwrap_or("");
        assert!(last.ends_with("Run `/guide` any time to see this again."));
    }

    #[test]
    fn guide_reply_visibility_and_retention() {
        let private = handle_guide(GUIDE_MD, false);
        assert!(private.ephemeral);
        assert_eq!(private.retention, Retention::Long);
        let public = handle_guide(GUIDE_MD, true);
        assert!(!public.ephemeral);
        assert_eq!(public.retention, Retention::Never);
        let n = parse_guide(GUIDE_MD).len();
        assert_eq!(1 + public.extra_embeds.len(), n);
        assert!(public.embed.is_some());
        assert!(public.content.is_empty());
    }

    #[test]
    fn guide_command_shape() {
        let c = guide();
        assert_eq!(c.name, "guide");
        assert_eq!(c.description.as_deref(), Some("How to use the league bot"));
        assert_eq!(c.parameters.len(), 1);
        assert_eq!(c.parameters[0].name, "public");
        assert!(!c.parameters[0].required);
    }
}
