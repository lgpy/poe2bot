//! /setup channel | refresh-uniques | icons, and /filter.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash.

use std::sync::Mutex;

use serenity::all::ChannelId;

use crate::catalog::CatalogError;
use crate::commands::{Reply, is_admin, send};
use crate::db::Database;
use crate::lootfilter::build_filter;
use crate::state::{Context, Error, lock_db};
use crate::wanted::aggregate;

pub const ONLY_ADMINS: &str = "Only admins (Manage Server) can do that.";
pub const FILTER_NAME: &str = "wanted-uniques.filter";

pub fn handle_filter(db: &Mutex<Database>) -> Result<Reply, Error> {
    let needs = lock_db(db).remaining_needs()?;
    let text = build_filter(&aggregate(&needs), None);
    Ok(Reply {
        attachment: Some((FILTER_NAME.to_string(), text.into_bytes())),
        ..Reply::private("Paste this at the **top** of your loot filter file.")
    })
}

/// What /setup refresh-uniques says. A wiki problem is a message; other errors are raised.
pub fn refresh_message(result: Result<Option<usize>, Error>) -> Result<String, Error> {
    match result {
        Ok(count) => Ok(format!("Loaded {} uniques.", count.unwrap_or(0))),
        Err(e) if e.downcast_ref::<CatalogError>().is_some() => {
            Ok("Couldn't reach the PoE2 wiki \u{2014} kept the existing list.".to_string())
        }
        Err(e) => Err(e),
    }
}

pub fn icons_message(added: usize, problems: &[String]) -> String {
    if problems.is_empty() {
        format!("Done \u{2014} uploaded {added} new icon(s).")
    } else {
        problems.join("\n")
    }
}

/// Download a loot-filter snippet for the wanted uniques
#[poise::command(slash_command, rename = "filter")]
pub async fn filter(ctx: Context<'_>) -> Result<(), Error> {
    let reply = handle_filter(&ctx.data().db)?;
    send(ctx, reply).await
}

/// Bot setup (admins only)
#[poise::command(
    slash_command,
    rename = "setup",
    subcommands("setup_channel", "setup_refresh_uniques", "setup_icons"),
    subcommand_required,
    default_member_permissions = "MANAGE_GUILD"
)]
pub async fn setup(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Choose the channel where the wanted list lives
#[poise::command(slash_command, rename = "channel")]
pub async fn setup_channel(
    ctx: Context<'_>,
    #[description = "Channel for the wanted-uniques list"]
    #[channel_types("Text", "News")]
    channel: ChannelId,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    ctx.defer_ephemeral().await?;
    ctx.data()
        .move_list(ctx.serenity_context(), channel.get())
        .await;
    send(
        ctx,
        Reply::private(format!(
            "The wanted list now lives in <#{}>.",
            channel.get()
        )),
    )
    .await
}

/// Reload the list of PoE2 uniques from the wiki
#[poise::command(slash_command, rename = "refresh-uniques")]
pub async fn setup_refresh_uniques(ctx: Context<'_>) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    ctx.defer_ephemeral().await?;
    let result = ctx
        .data()
        .refresh_catalog(ctx.serenity_context(), true)
        .await;
    if let Err(e) = &result
        && e.downcast_ref::<CatalogError>().is_some()
    {
        tracing::warn!("/setup refresh-uniques: {e}");
    }
    send(ctx, Reply::private(refresh_message(result)?)).await
}

/// Upload the game icons for farming mechanics as server emojis
#[poise::command(slash_command, rename = "icons")]
pub async fn setup_icons(ctx: Context<'_>) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    ctx.defer_ephemeral().await?;
    let (added, problems) = ctx
        .data()
        .sync_icons(ctx.serenity_context().http.clone())
        .await?;
    send(ctx, Reply::private(icons_message(added, &problems))).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, hh};

    #[test]
    fn filter_is_an_attachment() {
        let db = db();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh()], "", "")
            .unwrap();
        let r = handle_filter(&db).unwrap();
        assert_eq!(
            r.content,
            "Paste this at the **top** of your loot filter file."
        );
        assert!(r.ephemeral);
        let (name, bytes) = r.attachment.unwrap();
        assert_eq!(name, "wanted-uniques.filter");
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("\"Heavy Belt\""));
    }

    #[test]
    fn setup_messages() {
        assert_eq!(
            refresh_message(Ok(Some(480))).unwrap(),
            "Loaded 480 uniques."
        );
        let wiki: Error = Box::new(CatalogError("down".into()));
        assert_eq!(
            refresh_message(Err(wiki)).unwrap(),
            "Couldn't reach the PoE2 wiki \u{2014} kept the existing list."
        );
        let other: Error = "db broke".into();
        assert!(refresh_message(Err(other)).is_err());
        assert_eq!(
            icons_message(3, &[]),
            "Done \u{2014} uploaded 3 new icon(s)."
        );
        assert_eq!(
            icons_message(0, &["a".to_string(), "b".to_string()]),
            "a\nb"
        );
    }
}
