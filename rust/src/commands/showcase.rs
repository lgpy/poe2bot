//! /showcase add and /showcase remove: post an item to the channel and the website.
//!
//! Non-ASCII characters are written as escapes: \u{b7} middle dot.

use std::sync::Mutex;

use poise::CreateReply;
use poise::serenity_prelude as serenity;
use serenity::{ChannelId, CreateAllowedMentions, MessageId};

use crate::commands::{card_embed, MAX_CHOICES, MAX_LABEL, Reply, author_id, autocomplete, clip, contains_ci, is_admin, name_fn, send};
use crate::db::{Database, Showcase};
use crate::showcase::{self, MAX_NOTE, MAX_TEXT, Source};
use crate::state::{Context, Error, lock_db};

#[derive(Debug, poise::Modal)]
#[name = "Showcase an item"]
struct ShowcaseModal {
    #[name = "Item text (Ctrl+C or Ctrl+Alt+C in game)"]
    #[placeholder = "Hover the item in game, press Ctrl+C, then paste it here"]
    #[paragraph]
    #[max_length = 4000]
    item: String,
    #[name = "Note (optional)"]
    #[placeholder = "6 Exalts in, got lucky"]
    #[max_length = 200]
    note: Option<String>,
}

/// Show off a crafted or dropped item
#[poise::command(slash_command, rename = "showcase", subcommands("add", "remove"))]
pub async fn showcase(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Paste an item from the game and post it here and on the website
#[poise::command(slash_command, rename = "add")]
pub async fn add(
    ctx: Context<'_>,
    #[description = "Did you craft it or did it drop?"] how: Source,
) -> Result<(), Error> {
    let poise::Context::Application(actx) = ctx else {
        return Ok(());
    };
    let Some(form) = poise::execute_modal::<_, _, ShowcaseModal>(actx, None, None).await? else {
        return Ok(()); // closed or timed out
    };
    let text = clip(form.item.trim(), MAX_TEXT);
    let note = clip(form.note.as_deref().unwrap_or("").trim(), MAX_NOTE);
    let item = match showcase::parse(&text) {
        Ok(i) => i,
        Err(e) => return send(ctx, Reply::private(e.to_string())).await,
    };
    let picture = showcase::find_picture(&ctx.data().http, &item)
        .await
        .unwrap_or_default();
    let uid = author_id(ctx);
    let id = lock_db(&ctx.data().db).add_showcase(uid, &text, how.as_str(), &note, &picture)?;
    let poster = showcase::Poster {
        name: name_fn(ctx)(uid),
        build: main_build(&ctx.data().db, uid),
        avatar: Some(ctx.author().face()),
    };
    let site_url = ctx.data().publisher.as_ref().map(|p| p.url());
    let card = showcase::card(
        &item,
        &poster,
        &note,
        (!picture.is_empty()).then(|| picture.clone()),
        site_url.as_deref(),
    );
    // No allowed mentions: the poster's name shows highlighted but nobody is pinged.
    let msg = CreateReply::default()
        .allowed_mentions(CreateAllowedMentions::new())
        .content(showcase::lead(uid, how, &item))
        .embed(card_embed(&card));
    let handle = ctx.send(msg).await?;
    match handle.message().await {
        Ok(m) => {
            lock_db(&ctx.data().db).set_showcase_message(id, m.channel_id.get(), m.id.get())?;
        }
        Err(e) => tracing::debug!("Showcase {id}: couldn't read the posted message: {e}"),
    }
    Ok(())
}

/// The player's build for the card: the ascendancy (else class) they have most builds in.
pub fn main_build(db: &Mutex<Database>, uid: i64) -> String {
    let rows = match lock_db(db).roster_with_links() {
        Ok(r) => r,
        Err(e) => {
            tracing::debug!("Showcase: couldn't read builds: {e}");
            return String::new();
        }
    };
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for r in rows.iter().filter(|r| r.owner_id == uid) {
        let b = if r.ascendancy.trim().is_empty() {
            r.class_name.trim()
        } else {
            r.ascendancy.trim()
        };
        if !b.is_empty() {
            *counts.entry(b.to_string()).or_default() += 1;
        }
    }
    let best = counts.values().copied().max().unwrap_or(0);
    counts
        .into_iter()
        .find(|(_, n)| best > 0 && *n == best)
        .map(|(b, _)| b)
        .unwrap_or_default()
}

/// One autocomplete label for a showcase.
fn label(s: &Showcase, poster: Option<&str>) -> String {
    let item = showcase::parse(&s.item_text);
    let name = match &item {
        Ok(i) if !i.base.is_empty() && i.base != i.name => format!("{} ({})", i.name, i.base),
        Ok(i) => i.name.clone(),
        Err(_) => "Unreadable item".into(),
    };
    let day = s.posted_at.get(..10).unwrap_or_default();
    let who = poster.map(|p| format!(" \u{b7} {p}")).unwrap_or_default();
    clip(&format!("{name} \u{b7} {day}{who}"), MAX_LABEL)
}

/// The showcases this player may remove: their own, or everyone's for an admin.
pub fn remove_choices(
    db: &Mutex<Database>,
    uid: i64,
    admin: bool,
    current: &str,
    name_of: &dyn Fn(i64) -> String,
) -> Result<Vec<(String, String)>, Error> {
    let rows = lock_db(db).showcases(500)?;
    Ok(rows
        .iter()
        .filter(|s| admin || s.owner_id == uid)
        .map(|s| {
            let poster = (admin && s.owner_id != uid).then(|| name_of(s.owner_id));
            (label(s, poster.as_deref()), s.id.to_string())
        })
        .filter(|(l, _)| contains_ci(l, current))
        .take(MAX_CHOICES)
        .collect())
}

/// Remove a showcase from the database. Returns the reply and the Discord message to delete.
pub fn handle_remove(
    db: &Mutex<Database>,
    uid: i64,
    admin: bool,
    item: &str,
) -> Result<(Reply, Option<(u64, u64)>), Error> {
    let not_found = || Reply::private("Pick one of your showcased items from the list.");
    let Ok(id) = item.trim().parse::<i64>() else {
        return Ok((not_found(), None));
    };
    let db = lock_db(db);
    let Some(s) = db.showcases(500)?.into_iter().find(|s| s.id == id) else {
        return Ok((not_found(), None));
    };
    if s.owner_id != uid && !admin {
        return Ok((not_found(), None));
    }
    db.remove_showcase(id)?;
    let name = showcase::parse(&s.item_text)
        .map(|i| i.name)
        .unwrap_or_else(|_| "that item".into());
    let message = (s.channel_id != 0 && s.message_id != 0).then_some((s.channel_id, s.message_id));
    Ok((
        Reply::private(format!(
            "Removed **{name}** from the showcase. The website updates within a minute."
        )),
        message,
    ))
}

async fn remove_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::CreateAutocompleteResponse {
    let names = name_fn(ctx);
    let c = remove_choices(&ctx.data().db, author_id(ctx), is_admin(ctx), current, &names)
        .unwrap_or_else(|e| {
            tracing::error!("Autocomplete for /showcase remove failed: {e}");
            Vec::new()
        });
    autocomplete(c)
}

/// Take one of your items off the showcase
#[poise::command(slash_command, rename = "remove")]
pub async fn remove(
    ctx: Context<'_>,
    #[description = "The item to remove"]
    #[autocomplete = "remove_autocomplete"]
    item: String,
) -> Result<(), Error> {
    let (reply, message) = handle_remove(&ctx.data().db, author_id(ctx), is_admin(ctx), &item)?;
    if let Some((c, m)) = message
        && let Err(e) = ChannelId::new(c)
            .delete_message(ctx.http(), MessageId::new(m))
            .await
    {
        tracing::debug!("Couldn't delete the showcase message: {e}");
    }
    send(ctx, reply).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, name_of};

    const ITEM: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 79\n--------\n+56 to maximum Life\n";

    #[test]
    fn remove_own_only_unless_admin() {
        let db = db();
        let id = lock_db(&db).add_showcase(7, ITEM, "dropped", "", "").unwrap();
        lock_db(&db).set_showcase_message(id, 11, 22).unwrap();

        let c = remove_choices(&db, 7, false, "", &name_of).unwrap();
        assert_eq!(c.len(), 1);
        assert!(c[0].0.starts_with("Headhunter (Heavy Belt) \u{b7} "));
        assert_eq!(c[0].1, id.to_string());
        assert!(remove_choices(&db, 8, false, "", &name_of).unwrap().is_empty());
        let admin = remove_choices(&db, 8, true, "", &name_of).unwrap();
        assert!(admin[0].0.ends_with("\u{b7} 7"));

        let (r, m) = handle_remove(&db, 8, false, &id.to_string()).unwrap();
        assert!(r.content.starts_with("Pick one"));
        assert!(m.is_none());
        let (r, m) = handle_remove(&db, 7, false, "nonsense").unwrap();
        assert!(r.content.starts_with("Pick one") && m.is_none());

        let (r, m) = handle_remove(&db, 7, false, &id.to_string()).unwrap();
        assert!(r.content.starts_with("Removed **Headhunter**"));
        assert_eq!(m, Some((11, 22)));
        assert!(lock_db(&db).showcases(10).unwrap().is_empty());
    }
}
