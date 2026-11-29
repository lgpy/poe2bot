//! /account link, and the admins' /setup account and /setup ladder.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash.

use std::sync::Mutex;

use serenity::all::{CreateAutocompleteResponse, User};

use crate::commands::admin::ONLY_ADMINS;
use crate::commands::{Reply, author_id, autocomplete, is_admin, name_choices, send};
use crate::db::Database;
use crate::ladder;
use crate::state::{Context, Error, lock_db};

const BAD_ACCOUNT: &str =
    "That doesn't look like a PoE account name. Include the number, like `Name#1234`.";

/// `/account link`: players claim their own PoE account.
pub fn handle_link(db: &Mutex<Database>, owner: i64, typed: &str) -> Result<Reply, Error> {
    let Some(account) = ladder::account_name(typed) else {
        return Ok(Reply::private(BAD_ACCOUNT));
    };
    let db = lock_db(db);
    if db.account_owner(&account)?.is_some_and(|o| o != owner) {
        return Ok(Reply::private(format!(
            "`{account}` is already linked to someone else. If it's yours, ask an admin to fix it."
        )));
    }
    let account = db.link_account(owner, &account)?;
    Ok(Reply::private(format!(
        "Linked `{account}` to you. {}",
        ladder_note(&db, &account)?
    )))
}

/// `/setup account`: an admin links (or moves) an account to a player.
pub fn handle_admin_link(
    db: &Mutex<Database>,
    owner: i64,
    typed: &str,
    name_of: &dyn Fn(i64) -> String,
) -> Result<Reply, Error> {
    let Some(account) = ladder::account_name(typed) else {
        return Ok(Reply::private(BAD_ACCOUNT));
    };
    let db = lock_db(db);
    let previous = db.account_owner(&account)?.filter(|o| *o != owner);
    let account = db.link_account(owner, &account)?;
    let moved = previous.map_or(String::new(), |p| {
        format!(" It was linked to **{}** before.", name_of(p))
    });
    Ok(Reply::private(format!(
        "Linked `{account}` to **{}**.{moved} {}",
        name_of(owner),
        ladder_note(&db, &account)?
    )))
}

fn ladder_note(db: &Database, account: &str) -> Result<&'static str, Error> {
    let on_ladder = db
        .ladder()?
        .iter()
        .any(|e| e.account.eq_ignore_ascii_case(account));
    Ok(if on_ladder {
        "The leaderboard will update in a minute or so."
    } else {
        "It isn't on the ladder yet, so it will show once it appears there."
    })
}

/// Ladder accounts matching `current`. `free_for` hides accounts linked to anyone else.
pub fn account_choices(
    db: &Mutex<Database>,
    current: &str,
    free_for: Option<i64>,
) -> Result<Vec<(String, String)>, Error> {
    let db = lock_db(db);
    let mut names: Vec<String> = Vec::new();
    for e in db.ladder()? {
        let taken = match free_for {
            Some(me) => db.account_owner(&e.account)?.is_some_and(|o| o != me),
            None => false,
        };
        if !taken && !names.contains(&e.account) {
            names.push(e.account);
        }
    }
    Ok(name_choices(names, current))
}

async fn own_account<'a>(ctx: Context<'a>, partial: &'a str) -> CreateAutocompleteResponse {
    let choices = account_choices(&ctx.data().db, partial, Some(author_id(ctx)));
    autocomplete(choices.unwrap_or_default())
}

async fn any_account<'a>(ctx: Context<'a>, partial: &'a str) -> CreateAutocompleteResponse {
    let choices = account_choices(&ctx.data().db, partial, None);
    autocomplete(choices.unwrap_or_default())
}

/// Your Path of Exile account
#[poise::command(
    slash_command,
    rename = "account",
    subcommands("account_link"),
    subcommand_required
)]
pub async fn account(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Link your PoE account, so the leaderboard shows your Discord name
#[poise::command(slash_command, rename = "link")]
pub async fn account_link(
    ctx: Context<'_>,
    #[description = "Your PoE account, like Name#1234"]
    #[autocomplete = "own_account"]
    account: String,
) -> Result<(), Error> {
    let reply = handle_link(&ctx.data().db, author_id(ctx), &account)?;
    send(ctx, reply).await
}

/// Link someone's PoE account to them
#[poise::command(slash_command, rename = "account")]
pub async fn setup_account(
    ctx: Context<'_>,
    #[description = "Who the account belongs to"] player: User,
    #[description = "Their PoE account, like Name#1234"]
    #[autocomplete = "any_account"]
    account: String,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    if player.bot {
        return send(ctx, Reply::private("Bots don't play in the league.")).await;
    }
    let data = ctx.data();
    let name_of = |id| data.name_of(ctx.serenity_context(), id);
    let reply = handle_admin_link(&data.db, player.id.get() as i64, &account, &name_of)?;
    send(ctx, reply).await
}

/// Choose the private league shown on the website's leaderboard
#[poise::command(slash_command, rename = "ladder")]
pub async fn setup_ladder(
    ctx: Context<'_>,
    #[description = "The league's page on pathofexile.com"] url: String,
) -> Result<(), Error> {
    if !is_admin(ctx) {
        return send(ctx, Reply::private(ONLY_ADMINS)).await;
    }
    let Some(url) = ladder::league_url(&url) else {
        return send(
            ctx,
            Reply::private(
                "Paste the league's page, like \
                 `https://www.pathofexile.com/private-leagues/league/your+league`.",
            ),
        )
        .await;
    };
    ctx.defer_ephemeral().await?;
    let data = ctx.data();
    lock_db(&data.db).set_ladder_url(&url)?;
    let message = match ladder::refresh(&data.db, &data.http).await {
        Ok(count) => format!(
            "Leaderboard league saved. Found {} characters.",
            count.unwrap_or(0)
        ),
        Err(e) => {
            tracing::warn!("/setup ladder: {e}");
            "Saved the league, but I couldn't read its ladder yet. I'll try again every 15 \
             minutes."
                .to_string()
        }
    };
    send(ctx, Reply::private(message)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, name_of};

    #[test]
    fn players_link_their_own_account_once() {
        let db = db();
        lock_db(&db)
            .save_ladder(&ladder::parse(ladder::tests::PAGE).unwrap())
            .unwrap();
        // The ladder's capitals win over what was typed.
        let r = handle_link(&db, 1, "jagaimo#2993").unwrap();
        assert!(r.ephemeral && r.content.starts_with("Linked `Jagaimo#2993` to you."));
        assert_eq!(lock_db(&db).account_owner("JAGAIMO#2993").unwrap(), Some(1));

        let r = handle_link(&db, 2, "Jagaimo#2993").unwrap();
        assert!(r.content.contains("already linked to someone else"));
        assert_eq!(lock_db(&db).account_owner("Jagaimo#2993").unwrap(), Some(1));

        // A second account, not on the ladder yet.
        let r = handle_link(&db, 1, "Alt#1").unwrap();
        assert!(r.content.contains("isn't on the ladder yet"));
        assert_eq!(lock_db(&db).accounts().unwrap().len(), 2);

        assert_eq!(handle_link(&db, 1, "Alt").unwrap().content, BAD_ACCOUNT);
    }

    #[test]
    fn admins_can_link_and_move_accounts_without_pinging() {
        let db = db();
        let r = handle_admin_link(&db, 1, "miu#7776", &name_of).unwrap();
        assert!(r.content.starts_with("Linked `miu#7776` to **1**. It isn't"));
        let r = handle_admin_link(&db, 2, "MIU#7776", &name_of).unwrap();
        assert!(r.content.contains("It was linked to **1** before."));
        assert!(!r.content.contains("<@"));
        assert_eq!(lock_db(&db).account_owner("miu#7776").unwrap(), Some(2));
        assert_eq!(lock_db(&db).accounts().unwrap().len(), 1);
    }

    #[test]
    fn suggestions_hide_other_players_accounts_from_players() {
        let db = db();
        lock_db(&db)
            .save_ladder(&ladder::parse(ladder::tests::PAGE).unwrap())
            .unwrap();
        handle_link(&db, 1, "miu#7776").unwrap();
        let names = |free_for| -> Vec<String> {
            account_choices(&db, "", free_for)
                .unwrap()
                .into_iter()
                .map(|c| c.1)
                .collect()
        };
        assert_eq!(names(Some(2)), ["Jagaimo#2993"]);
        assert_eq!(names(Some(1)), ["Jagaimo#2993", "miu#7776"]);
        assert_eq!(names(None), ["Jagaimo#2993", "miu#7776"]);
        assert_eq!(account_choices(&db, "MIU", None).unwrap().len(), 1);
    }
}
