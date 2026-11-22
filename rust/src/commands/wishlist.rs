//! /want, /unwant, /priority and /unique: add uniques by name and look them up.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{00D7} multiplication sign,
//! \u{1F525} fire.

use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::catalog::CatalogEntry;
use crate::commands::{
    Card, MAX_CHOICES, MAX_LABEL, Reply, author_id, autocomplete, clip, contains_ci, name_choices,
    name_fn, send,
};
use crate::db::Database;
use crate::sources::fetch_image;
use crate::state::{Context, Error, lock_db};

pub const NOT_LOADED: &str =
    "The unique list hasn't loaded yet \u{2014} an admin can run /setup refresh-uniques.";
pub const IMAGE_NAME: &str = "unique.png";
pub const COLOUR: (u8, u8, u8) = (175, 96, 37);

pub fn unknown(name: &str) -> String {
    format!(
        "I don't know a unique called **{}**. Pick one from the suggestions.",
        name.trim()
    )
}

fn loaded(db: &Database) -> Result<bool, Error> {
    Ok(db.catalog_age_days()?.is_some())
}

pub fn catalog_choices(
    db: &Mutex<Database>,
    current: &str,
) -> Result<Vec<(String, String)>, Error> {
    Ok(lock_db(db)
        .catalog_search(current, MAX_CHOICES)?
        .into_iter()
        .map(|n| (clip(&n, MAX_LABEL), clip(&n, MAX_LABEL)))
        .collect())
}

pub fn handle_want(
    db: &Mutex<Database>,
    uid: i64,
    unique: &str,
    core: bool,
) -> Result<Reply, Error> {
    let db = lock_db(db);
    if !loaded(&db)? {
        return Ok(Reply::private(NOT_LOADED));
    }
    let Some(entry) = db.catalog_get(unique)? else {
        return Ok(Reply::private(unknown(unique)));
    };
    let count = db.wishlist_add(uid, &entry, core)?;
    db.touch_owner(uid)?;
    let showing = db
        .wanters(&entry.name)?
        .into_iter()
        .find(|(o, _)| *o == uid)
        .map(|(_, r)| r)
        .unwrap_or(0);
    let msg = if showing == 0 {
        format!(
            "Added **{}** to your wishlist, but you've already marked it found, \
             so it isn't on the list. Use /unfound if you need another.",
            entry.name
        )
    } else {
        let mut m = format!(
            "Added **{}** to your wishlist \u{2014} the list shows you wanting {showing}.",
            entry.name
        );
        if db.other_builds_want(uid, &entry.name)? >= count {
            m += " One of your builds already wants it, so the list counts the bigger number, not both.";
        }
        if core {
            m += " Marked as **build-enabling** \u{1F525}.";
        }
        m
    };
    Ok(Reply::private(msg).refreshing())
}

pub fn handle_unwant(db: &Mutex<Database>, uid: i64, unique: &str) -> Result<Reply, Error> {
    let db = lock_db(db);
    let wanted = unique.trim().to_lowercase();
    let Some(found) = db
        .wishlist_items(uid)?
        .into_iter()
        .find(|n| n.to_lowercase() == wanted)
    else {
        return Ok(Reply::private(format!(
            "**{}** isn't on your wishlist.",
            unique.trim()
        )));
    };
    let left = db.wishlist_remove(uid, &found)?;
    db.touch_owner(uid)?;
    let tail = if left > 0 {
        format!(" (still want {left}).")
    } else {
        ".".to_string()
    };
    Ok(Reply::private(format!("Removed one **{found}** from your wishlist{tail}")).refreshing())
}

pub fn unwant_choices(
    db: &Mutex<Database>,
    uid: i64,
    current: &str,
) -> Result<Vec<(String, String)>, Error> {
    Ok(name_choices(lock_db(db).wishlist_items(uid)?, current))
}

pub fn handle_priority(db: &Mutex<Database>, uid: i64, unique: &str) -> Result<Reply, Error> {
    let db = lock_db(db);
    let state = db.toggle_core(uid, unique)?;
    db.touch_owner(uid)?;
    let Some(state) = state else {
        return Ok(Reply::private(format!(
            "**{}** isn't on your list.",
            unique.trim()
        )));
    };
    let tier = if state {
        "**build-enabling** \u{1F525}"
    } else {
        "**nice to have**"
    };
    Ok(Reply::private(format!("**{}** is now {tier}.", unique.trim())).refreshing())
}

pub fn priority_choices(
    db: &Mutex<Database>,
    uid: i64,
    current: &str,
) -> Result<Vec<(String, String)>, Error> {
    let mine: BTreeSet<(String, bool)> = lock_db(db)
        .remaining_needs()?
        .into_iter()
        .filter(|n| n.owner_id == uid)
        .map(|n| (n.name, n.core))
        .collect();
    Ok(mine
        .into_iter()
        .filter(|(n, _)| contains_ci(n, current))
        .map(|(n, c)| {
            let tier = if c {
                "\u{1F525} build-enabling"
            } else {
                "nice to have"
            };
            (
                clip(&format!("{n} \u{2014} {tier}"), MAX_LABEL),
                clip(&n, MAX_LABEL),
            )
        })
        .take(MAX_CHOICES)
        .collect())
}

/// The /unique card before its picture is fetched.
#[derive(Debug, Clone, PartialEq)]
pub struct UniqueCard {
    pub card: Card,
    pub image_url: String,
}

/// Look the unique up. `Err(reply)` is an immediate answer (catalog not loaded, unknown name).
pub fn prepare_unique(
    db: &Mutex<Database>,
    name: &str,
    name_of: &dyn Fn(i64) -> String,
) -> Result<Result<UniqueCard, Reply>, Error> {
    let db = lock_db(db);
    if !loaded(&db)? {
        return Ok(Err(Reply::private(NOT_LOADED)));
    }
    let Some(entry) = db.catalog_get(name)? else {
        return Ok(Err(Reply::private(unknown(name))));
    };
    let wanted: Vec<String> = db
        .wanters(&entry.name)?
        .into_iter()
        .map(|(o, r)| {
            if r > 1 {
                format!("{} \u{00D7}{r}", name_of(o))
            } else {
                name_of(o)
            }
        })
        .collect();
    Ok(Ok(card_for(&entry, &wanted.join(", "))))
}

fn or_dash(s: &str) -> String {
    if s.is_empty() {
        "\u{2014}".into()
    } else {
        s.into()
    }
}

fn card_for(entry: &CatalogEntry, wanted: &str) -> UniqueCard {
    let wanted = if wanted.is_empty() {
        "Nobody's looking for this right now."
    } else {
        wanted
    };
    UniqueCard {
        card: Card {
            title: entry.name.clone(),
            url: entry.wiki_url.clone(),
            colour: COLOUR,
            fields: vec![
                ("Base".into(), or_dash(&entry.base), true),
                ("Class".into(), or_dash(&entry.item_class), true),
                ("Wanted by".into(), wanted.into(), false),
            ],
            footer: "Data & images: poe2wiki.net".into(),
            thumbnail: None,
            ..Default::default()
        },
        image_url: entry.image_url.clone(),
    }
}

/// Attach the picture, if we got one (Discord's image proxy can't fetch from the wiki).
pub fn finish_unique(card: UniqueCard, image: Option<Vec<u8>>) -> Reply {
    let mut card = card.card;
    let attachment = image.filter(|d| !d.is_empty()).map(|d| {
        card.thumbnail = Some(format!("attachment://{IMAGE_NAME}"));
        (IMAGE_NAME.to_string(), d)
    });
    Reply {
        embed: Some(card),
        attachment,
        ..Reply::private("")
    }
}

// --- poise wrappers ---------------------------------------------------------

async fn catalog_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::all::CreateAutocompleteResponse {
    let c = catalog_choices(&ctx.data().db, current).unwrap_or_else(|e| {
        tracing::error!("Unique autocomplete failed: {e}");
        Vec::new()
    });
    autocomplete(c)
}

async fn unwant_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::all::CreateAutocompleteResponse {
    let c = unwant_choices(&ctx.data().db, author_id(ctx), current).unwrap_or_else(|e| {
        tracing::error!("Autocomplete for /unwant failed: {e}");
        Vec::new()
    });
    autocomplete(c)
}

async fn priority_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::all::CreateAutocompleteResponse {
    let c = priority_choices(&ctx.data().db, author_id(ctx), current).unwrap_or_else(|e| {
        tracing::error!("Autocomplete for /priority failed: {e}");
        Vec::new()
    });
    autocomplete(c)
}

/// Add a unique to your wishlist by name
#[poise::command(slash_command, rename = "want")]
pub async fn want(
    ctx: Context<'_>,
    #[description = "Start typing a unique's name"]
    #[autocomplete = "catalog_autocomplete"]
    unique: String,
    #[description = "Does your build need it to work? (puts it in the \u{1F525} section)"]
    core: Option<bool>,
) -> Result<(), Error> {
    let reply = handle_want(
        &ctx.data().db,
        author_id(ctx),
        &unique,
        core.unwrap_or(false),
    )?;
    send(ctx, reply).await
}

/// Remove a unique from your wishlist
#[poise::command(slash_command, rename = "unwant")]
pub async fn unwant(
    ctx: Context<'_>,
    #[description = "A unique on your wishlist"]
    #[autocomplete = "unwant_autocomplete"]
    unique: String,
) -> Result<(), Error> {
    let reply = handle_unwant(&ctx.data().db, author_id(ctx), &unique)?;
    send(ctx, reply).await
}

/// Switch one of your uniques between build-enabling and nice to have
#[poise::command(slash_command, rename = "priority")]
pub async fn priority(
    ctx: Context<'_>,
    #[description = "A unique on your list"]
    #[autocomplete = "priority_autocomplete"]
    unique: String,
) -> Result<(), Error> {
    let reply = handle_priority(&ctx.data().db, author_id(ctx), &unique)?;
    send(ctx, reply).await
}

/// Look up a unique: picture, base type and who wants it
#[poise::command(slash_command, rename = "unique")]
pub async fn unique(
    ctx: Context<'_>,
    #[description = "Start typing a unique's name"]
    #[autocomplete = "catalog_autocomplete"]
    name: String,
) -> Result<(), Error> {
    let data = ctx.data();
    let card = match prepare_unique(&data.db, &name, &name_fn(ctx))? {
        Ok(c) => c,
        Err(reply) => return send(ctx, reply).await,
    };
    ctx.defer_ephemeral().await?;
    let image = if card.image_url.is_empty() {
        None
    } else {
        fetch_image(Some(&data.http), &card.image_url).await
    };
    send(ctx, finish_unique(card, image)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{age, db, hh, hh_count, hh_entry, name_of};

    fn wish_db(catalog: bool) -> Mutex<Database> {
        let db = db();
        if catalog {
            lock_db(&db).replace_catalog(&[hh_entry()]).unwrap();
        }
        db
    }

    fn needs(db: &Mutex<Database>) -> Vec<(String, bool)> {
        lock_db(db)
            .remaining_needs()
            .unwrap()
            .into_iter()
            .map(|n| (n.name, n.core))
            .collect()
    }

    #[test]
    fn want_unknown_refused() {
        let db = wish_db(true);
        let r = handle_want(&db, 7, "Not A Real Item", false).unwrap();
        assert!(
            r.content
                .contains("don't know a unique called **Not A Real Item**")
        );
        assert!(lock_db(&db).list_builds(None).unwrap().is_empty());
        assert!(!r.refresh_list);
    }

    #[test]
    fn want_then_unwant() {
        let db = wish_db(true);
        let r = handle_want(&db, 7, "headhunter", false).unwrap();
        assert_eq!(
            r.content,
            "Added **Headhunter** to your wishlist \u{2014} the list shows you wanting 1."
        );
        assert!(r.refresh_list);
        assert_eq!(needs(&db), [("Headhunter".to_string(), false)]);
        let r = handle_unwant(&db, 7, "Headhunter").unwrap();
        assert_eq!(r.content, "Removed one **Headhunter** from your wishlist.");
        assert!(r.refresh_list);
        assert!(needs(&db).is_empty());
        let r = handle_unwant(&db, 7, "Headhunter").unwrap();
        assert!(r.content.contains("isn't on your wishlist"));
        assert!(!r.refresh_list);
    }

    #[test]
    fn unwant_one_of_two() {
        let db = wish_db(true);
        handle_want(&db, 7, "Headhunter", false).unwrap();
        handle_want(&db, 7, "Headhunter", false).unwrap();
        assert_eq!(
            unwant_choices(&db, 7, "head").unwrap(),
            [("Headhunter".to_string(), "Headhunter".to_string())]
        );
        let r = handle_unwant(&db, 7, "headhunter").unwrap();
        assert_eq!(
            r.content,
            "Removed one **Headhunter** from your wishlist (still want 1)."
        );
    }

    #[test]
    fn unique_embed_fields() {
        let db = wish_db(true);
        let card = prepare_unique(&db, "Headhunter", &name_of)
            .unwrap()
            .unwrap();
        assert_eq!(card.image_url, "https://img/hh.png");
        let r = finish_unique(card, Some(b"\x89PNG fake".to_vec()));
        let e = r.embed.as_ref().unwrap();
        assert_eq!(e.title, "Headhunter");
        assert_eq!(e.url, hh_entry().wiki_url);
        assert_eq!(e.colour, (175, 96, 37));
        // picture is attached by the bot (Discord can't hotlink the wiki)
        assert_eq!(e.thumbnail.as_deref(), Some("attachment://unique.png"));
        assert_eq!(r.attachment.as_ref().unwrap().0, "unique.png");
        assert!(r.ephemeral);
        let fields: Vec<(&str, &str, bool)> = e
            .fields
            .iter()
            .map(|(n, v, i)| (n.as_str(), v.as_str(), *i))
            .collect();
        assert_eq!(
            fields,
            [
                ("Base", "Heavy Belt", true),
                ("Class", "Belt", true),
                ("Wanted by", "Nobody's looking for this right now.", false)
            ]
        );
        assert_eq!(e.footer, "Data & images: poe2wiki.net");

        lock_db(&db)
            .upsert_build(5, "a", "s", &[hh_count(2)], "", "")
            .unwrap();
        lock_db(&db)
            .upsert_build(6, "a", "s", &[hh()], "", "")
            .unwrap();
        let card = prepare_unique(&db, "headhunter", &name_of)
            .unwrap()
            .unwrap();
        assert_eq!(card.card.fields[2].1, "5 \u{00D7}2, 6");
    }

    #[test]
    fn unique_without_picture_still_sends_card() {
        let db = wish_db(true);
        let card = prepare_unique(&db, "Headhunter", &name_of)
            .unwrap()
            .unwrap();
        let r = finish_unique(card, None);
        assert_eq!(r.embed.as_ref().unwrap().title, "Headhunter");
        assert!(r.embed.as_ref().unwrap().thumbnail.is_none());
        assert!(r.attachment.is_none());
    }

    #[test]
    fn want_reply_is_honest_when_already_found() {
        let db = wish_db(true);
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh()], "", "")
            .unwrap();
        lock_db(&db)
            .mark_found(7, "Headhunter", crate::db::FoundSource::Manual, 1)
            .unwrap();
        let r = handle_want(&db, 7, "Headhunter", false).unwrap();
        assert!(r.content.contains("already marked it found"));
    }

    #[test]
    fn want_reply_is_honest_when_build_already_wants_it() {
        let db = wish_db(true);
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh_count(2)], "", "")
            .unwrap();
        let r = handle_want(&db, 7, "Headhunter", false).unwrap();
        assert!(r.content.contains("the list shows you wanting 2"));
        assert!(r.content.contains("already wants"));
    }

    #[test]
    fn want_core_flag() {
        let db = wish_db(true);
        let r = handle_want(&db, 7, "Headhunter", true).unwrap();
        assert_eq!(needs(&db), [("Headhunter".to_string(), true)]);
        assert!(r.content.contains("build-enabling"));
        assert!(
            r.content
                .ends_with(" Marked as **build-enabling** \u{1F525}.")
        );
    }

    #[test]
    fn priority_toggles() {
        let db = wish_db(true);
        handle_want(&db, 7, "Headhunter", false).unwrap();
        assert_eq!(
            priority_choices(&db, 7, "").unwrap(),
            [(
                "Headhunter \u{2014} nice to have".to_string(),
                "Headhunter".to_string()
            )]
        );
        let r = handle_priority(&db, 7, "headhunter").unwrap();
        assert!(r.content.contains("now **build-enabling**"));
        assert_eq!(
            r.content,
            "**headhunter** is now **build-enabling** \u{1F525}."
        );
        assert!(r.refresh_list);
        assert_eq!(needs(&db), [("Headhunter".to_string(), true)]);
        assert_eq!(
            priority_choices(&db, 7, "HUNT").unwrap()[0].0,
            "Headhunter \u{2014} \u{1F525} build-enabling"
        );
        let r = handle_priority(&db, 7, "Headhunter").unwrap();
        assert!(r.content.contains("now **nice to have**"));
        let r = handle_priority(&db, 7, "Mageblood").unwrap();
        assert!(r.content.contains("isn't on your list"));
        assert!(!r.refresh_list);
    }

    #[test]
    fn activity_keeps_builds_fresh() {
        let db = wish_db(true);
        let bid = lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh()], "", "")
            .unwrap();
        age(&db, bid, 30, "last_active");
        assert!(!lock_db(&db).stale_builds(21.0).unwrap().is_empty());
        handle_priority(&db, 7, "Headhunter").unwrap();
        assert!(lock_db(&db).stale_builds(21.0).unwrap().is_empty());
    }

    #[test]
    fn catalog_empty_message() {
        let db = wish_db(false);
        let r = handle_want(&db, 7, "Headhunter", false).unwrap();
        assert!(r.content.contains("hasn't loaded yet"));
        let r = prepare_unique(&db, "Headhunter", &name_of)
            .unwrap()
            .unwrap_err();
        assert!(r.content.contains("hasn't loaded yet"));
        assert_eq!(r.content, NOT_LOADED);
    }

    #[test]
    fn catalog_autocomplete_clips_and_limits() {
        let db = wish_db(true);
        assert_eq!(
            catalog_choices(&db, "head").unwrap(),
            [("Headhunter".to_string(), "Headhunter".to_string())]
        );
    }
}
