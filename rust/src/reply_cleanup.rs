//! Deleting the bot's interaction replies after a while (`REPLY_DELETE_SECONDS` in `.env`).
//!
//! Only replies to an interaction are ever deleted, through the interaction's webhook token:
//! slash-command replies and their follow-ups, the error reply, and dropdown / button responses.
//! The shared wanted list and housekeeping DMs are plain channel messages and never touched.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use poise::CreateReply;
use serenity::all::{Http, InteractionId, MessageId};

use crate::state::{Context, Error};

pub const DELETE_SECONDS_KEY: &str = "REPLY_DELETE_SECONDS";
/// Delay when the setting is missing or not a number.
pub const DEFAULT_SECONDS: u64 = 60;
pub const MIN_SECONDS: u64 = 5;
/// Interaction tokens expire after 15 minutes; stay well inside that.
pub const MAX_SECONDS: u64 = 840;
/// Replies with a dropdown or a file stay at least this long, so there's time to use them.
pub const LONG_SECONDS: u64 = 300;
/// How long Discord accepts an interaction token, and the margin kept before that.
const TOKEN_LIFETIME_SECONDS: i64 = 900;
const TOKEN_MARGIN_SECONDS: i64 = 30;

/// How long to keep a reply: None = never delete (`0`). Missing or invalid settings mean 60 s;
/// other numbers are clamped to 5..=840 s. Replies with components or a file attachment get
/// `max(delay, 300 s)`, still capped at 840 s.
pub fn reply_delete_after(
    setting: Option<&str>,
    has_components: bool,
    has_attachment: bool,
) -> Option<Duration> {
    let base = base_seconds(setting)?;
    let secs = if has_components || has_attachment {
        base.clamp(LONG_SECONDS, MAX_SECONDS)
    } else {
        base
    };
    Some(Duration::from_secs(secs))
}

/// How long a reply should be kept, on top of the configured delay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Retention {
    /// The normal delay (longer when the reply has a dropdown or a file).
    #[default]
    Normal,
    /// As long as a dropdown or file reply, even without one.
    Long,
    /// Never deleted, whatever the setting says.
    Never,
}

/// [`reply_delete_after`] with an explicit retention.
pub fn delete_after(
    setting: Option<&str>,
    retention: Retention,
    has_components: bool,
    has_attachment: bool,
) -> Option<Duration> {
    match retention {
        Retention::Never => None,
        Retention::Long => reply_delete_after(setting, true, has_attachment),
        Retention::Normal => reply_delete_after(setting, has_components, has_attachment),
    }
}

/// [`delete_after`] for the current setting.
pub fn delay_with(
    retention: Retention,
    has_components: bool,
    has_attachment: bool,
) -> Option<Duration> {
    delete_after(
        setting().as_deref(),
        retention,
        has_components,
        has_attachment,
    )
}

/// The configured delay in seconds, None when deleting is off.
fn base_seconds(setting: Option<&str>) -> Option<u64> {
    let s = setting.map(str::trim).unwrap_or("");
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return Some(DEFAULT_SECONDS);
    }
    // All digits: only overflow can fail, and that is "very large".
    match s.parse::<u64>().unwrap_or(u64::MAX) {
        0 => None,
        n => Some(n.clamp(MIN_SECONDS, MAX_SECONDS)),
    }
}

/// The startup log line for this setting.
pub fn startup_message(setting: Option<&str>) -> String {
    match (
        reply_delete_after(setting, false, false),
        reply_delete_after(setting, true, false),
    ) {
        (Some(normal), Some(long)) => format!(
            "Bot replies are deleted after {} s (replies with a dropdown or file after {} s)",
            normal.as_secs(),
            long.as_secs()
        ),
        _ => "Bot replies are not deleted (REPLY_DELETE_SECONDS=0)".to_string(),
    }
}

/// The setting from the process environment (`.env` is loaded into it at startup).
pub fn setting() -> Option<String> {
    std::env::var(DELETE_SECONDS_KEY).ok()
}

/// [`reply_delete_after`] for the current setting.
pub fn delay_for(has_components: bool, has_attachment: bool) -> Option<Duration> {
    reply_delete_after(setting().as_deref(), has_components, has_attachment)
}

/// Which interaction message to delete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The interaction's initial response.
    Original,
    /// A follow-up (or the edited deferred response), by id.
    Message(MessageId),
}

/// Shorten `after` so the deletion happens before the token expires, given how many seconds
/// ago the interaction was created. None when it's already too late.
fn within_token(after: Duration, elapsed_secs: i64) -> Option<Duration> {
    let left = TOKEN_LIFETIME_SECONDS - TOKEN_MARGIN_SECONDS - elapsed_secs.max(0);
    if left <= 0 {
        return None;
    }
    Some(after.min(Duration::from_secs(left as u64)))
}

/// Delete an interaction message after `after` (None = never). Runs in its own task; any
/// failure (already deleted, token expired, missing permission) is logged at debug only.
pub fn schedule(
    http: Arc<Http>,
    interaction_id: InteractionId,
    token: String,
    target: Target,
    after: Option<Duration>,
) {
    let Some(after) = after else {
        return;
    };
    let elapsed = chrono::Utc::now().timestamp() - interaction_id.created_at().unix_timestamp();
    let Some(after) = within_token(after, elapsed) else {
        tracing::debug!("Not deleting a reply ({target:?}): its interaction token is too old");
        return;
    };
    tokio::spawn(async move {
        tokio::time::sleep(after).await;
        let result = match target {
            Target::Original => http.delete_original_interaction_response(&token).await,
            Target::Message(id) => http.delete_followup_message(&token, id).await,
        };
        if let Err(e) = result {
            tracing::debug!("Couldn't delete a reply ({target:?}): {e}");
        }
    });
}

/// Send a slash-command reply and schedule its deletion after `after` (None = keep it).
pub async fn send_reply(
    ctx: Context<'_>,
    reply: CreateReply,
    after: Option<Duration>,
) -> Result<(), Error> {
    let poise::Context::Application(a) = ctx else {
        ctx.send(reply).await?;
        return Ok(());
    };
    if a.interaction_type == poise::CommandInteractionType::Autocomplete {
        return Ok(()); // autocomplete can't take a message
    }
    // poise sends the initial response first, follow-ups after (also after a defer).
    let initial = !a.has_sent_initial_response.load(Ordering::SeqCst);
    let handle = ctx.send(reply).await?;
    if after.is_none() {
        return Ok(());
    }
    let target = if initial {
        Target::Original
    } else {
        // Follow-ups carry their message already; this makes no request.
        match handle.message().await {
            Ok(m) => Target::Message(m.id),
            Err(e) => {
                tracing::debug!("Not deleting a follow-up: {e}");
                return Ok(());
            }
        }
    };
    schedule(
        ctx.serenity_context().http.clone(),
        a.interaction.id,
        a.interaction.token.clone(),
        target,
        after,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(s: Option<&str>, components: bool, attachment: bool) -> Option<u64> {
        reply_delete_after(s, components, attachment).map(|d| d.as_secs())
    }

    #[test]
    fn default_is_a_minute() {
        assert_eq!(secs(None, false, false), Some(60));
        assert_eq!(secs(Some(""), false, false), Some(60));
        assert_eq!(secs(Some("  "), false, false), Some(60));
    }

    #[test]
    fn zero_never_deletes() {
        assert_eq!(secs(Some("0"), false, false), None);
        assert_eq!(secs(Some(" 0 "), true, false), None);
        assert_eq!(secs(Some("000"), false, true), None);
    }

    #[test]
    fn values_are_clamped() {
        assert_eq!(secs(Some("1"), false, false), Some(5));
        assert_eq!(secs(Some("5"), false, false), Some(5));
        assert_eq!(secs(Some("120"), false, false), Some(120));
        assert_eq!(secs(Some(" 30 "), false, false), Some(30));
        assert_eq!(secs(Some("840"), false, false), Some(840));
        assert_eq!(secs(Some("900"), false, false), Some(840));
        assert_eq!(
            secs(Some("99999999999999999999999"), false, false),
            Some(840)
        );
    }

    #[test]
    fn invalid_values_use_the_default() {
        for bad in ["abc", "-5", "1.5", "60s", "+10"] {
            assert_eq!(secs(Some(bad), false, false), Some(60), "{bad}");
        }
    }

    #[test]
    fn pickers_and_files_stay_longer() {
        assert_eq!(secs(None, true, false), Some(300));
        assert_eq!(secs(None, false, true), Some(300));
        assert_eq!(secs(Some("10"), true, true), Some(300));
        assert_eq!(secs(Some("600"), true, false), Some(600));
        assert_eq!(secs(Some("5000"), false, true), Some(840));
        assert_eq!(secs(Some("abc"), true, false), Some(300));
    }

    #[test]
    fn retention_policy() {
        let d = |s: Option<&str>, r, c, a| delete_after(s, r, c, a).map(|d| d.as_secs());
        // Normal behaves like reply_delete_after
        assert_eq!(d(None, Retention::Normal, false, false), Some(60));
        assert_eq!(d(None, Retention::Normal, true, false), Some(300));
        // Long = picker delay without a picker
        assert_eq!(d(None, Retention::Long, false, false), Some(300));
        assert_eq!(d(Some("600"), Retention::Long, false, false), Some(600));
        assert_eq!(d(Some("5000"), Retention::Long, false, false), Some(840));
        assert_eq!(d(Some("0"), Retention::Long, false, false), None);
        // Never ignores the setting
        for s in [None, Some("0"), Some("10"), Some("abc")] {
            assert_eq!(d(s, Retention::Never, true, true), None);
        }
        assert_eq!(Retention::default(), Retention::Normal);
    }

    #[test]
    fn deletion_happens_before_the_token_expires() {
        let d = Duration::from_secs(840);
        assert_eq!(within_token(d, 0), Some(d));
        assert_eq!(within_token(d, -3), Some(d)); // clock skew
        assert_eq!(within_token(d, 100), Some(Duration::from_secs(770)));
        assert_eq!(within_token(d, 870), None);
        assert_eq!(
            within_token(Duration::from_secs(60), 100),
            Some(Duration::from_secs(60))
        );
    }

    #[test]
    fn startup_message_names_the_delays() {
        assert_eq!(
            startup_message(None),
            "Bot replies are deleted after 60 s (replies with a dropdown or file after 300 s)"
        );
        assert_eq!(
            startup_message(Some("0")),
            "Bot replies are not deleted (REPLY_DELETE_SECONDS=0)"
        );
    }
}
