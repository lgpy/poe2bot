//! /setup channel | showcase | found | refresh-uniques | icons | account | ladder.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash.

use serenity::all::ChannelId;

use crate::catalog::CatalogError;
use crate::commands::{Reply, is_admin, send};
use crate::state::{Context, Error};

pub const ONLY_ADMINS: &str = "Only admins (Manage Server) can do that.";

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

/// Bot setup (admins only)
#[poise::command(
    slash_command,
    rename = "setup",
    subcommands(
        "setup_channel",
        "setup_showcase",
        "setup_found",
        "setup_refresh_uniques",
        "setup_icons",
        "crate::commands::account::setup_account",
        "crate::commands::account::setup_ladder"
    ),
    subcommand_required,
    default_member_permissions = "MANAGE_GUILD"
)]
pub async fn setup(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Choose the channel where pasted items become showcases
#[poise::command(slash_command, rename = "showcase")]
pub async fn setup_showcase(
    ctx: Context<'_>,
    #[description = "Channel where players paste items to showcase them"]
    #[channel_types("Text", "News")]
    channel: ChannelId,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    crate::state::lock_db(&ctx.data().db)
        .set_setting(crate::commands::showcase::CHANNEL_KEY, &channel.get().to_string())?;
    send(
        ctx,
        Reply::private(format!(
            "Items pasted in <#{}> now become showcases. The bot needs Manage Messages there \
             to tidy away the raw paste.",
            channel.get()
        )),
    )
    .await
}

/// Choose the channel where pasted uniques are logged as found
#[poise::command(slash_command, rename = "found")]
pub async fn setup_found(
    ctx: Context<'_>,
    #[description = "Channel where players paste uniques they found"]
    #[channel_types("Text", "News")]
    channel: ChannelId,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    crate::state::lock_db(&ctx.data().db).set_setting(
        crate::commands::showcase::FOUND_CHANNEL_KEY,
        &channel.get().to_string(),
    )?;
    send(
        ctx,
        Reply::private(format!(
            "Uniques pasted in <#{}> are now logged as found.",
            channel.get()
        )),
    )
    .await
}

/// Choose the channel where the wishlist lives
#[poise::command(slash_command, rename = "channel")]
pub async fn setup_channel(
    ctx: Context<'_>,
    #[description = "Channel for the wishlist"]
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
            "The wishlist now lives in <#{}>.",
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
