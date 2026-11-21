//! /found and /unfound.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash.

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::commands::{Reply, author_id, autocomplete, name_choices, send};
use crate::db::{Database, FoundSource};
use crate::state::{Context, Error, lock_db};

/// lower(name) -> (display name, remaining) for this player's still-needed uniques.
fn my_needs(db: &Database, user_id: i64) -> Result<BTreeMap<String, (String, u32)>, Error> {
    Ok(db
        .remaining_needs()?
        .into_iter()
        .filter(|n| n.owner_id == user_id)
        .map(|n| (n.name.to_lowercase(), (n.name, n.remaining)))
        .collect())
}

pub fn handle_found(db: &Mutex<Database>, uid: i64, unique: &str) -> Result<Reply, Error> {
    let db = lock_db(db);
    let needs = my_needs(&db, uid)?;
    let key = unique.trim().to_lowercase();
    let Some((display, _)) = needs.get(&key) else {
        return Ok(Reply::private(format!(
            "**{}** isn't on your list.",
            unique.trim()
        )));
    };
    db.mark_found(uid, display, FoundSource::Manual, 1)?;
    db.touch_owner(uid)?;
    let left = my_needs(&db, uid)?.get(&key).map(|(_, r)| *r).unwrap_or(0);
    let msg = if left > 0 {
        format!("Marked **{display}** found. Remaining: {left}")
    } else {
        format!("Marked **{display}** found \u{2014} off your list.")
    };
    Ok(Reply::private(msg).refreshing())
}

pub fn found_choices(
    db: &Mutex<Database>,
    uid: i64,
    current: &str,
) -> Result<Vec<(String, String)>, Error> {
    let mut names: Vec<String> = my_needs(&lock_db(db), uid)?
        .into_values()
        .map(|(d, _)| d)
        .collect();
    names.sort();
    Ok(name_choices(&names, current))
}

pub fn handle_unfound(db: &Mutex<Database>, uid: i64, unique: &str) -> Result<Reply, Error> {
    let db = lock_db(db);
    let counts: BTreeMap<String, String> = db
        .found_counts(uid)?
        .into_keys()
        .map(|k| (k.to_lowercase(), k))
        .collect();
    let key = unique.trim().to_lowercase();
    let Some(display) = counts.get(&key) else {
        return Ok(Reply::private(format!(
            "**{}** isn't marked found.",
            unique.trim()
        )));
    };
    let left = db.unmark_found(uid, display)?;
    db.touch_owner(uid)?;
    Ok(Reply::private(format!(
        "Put **{display}** back on your list (found count now {left})."
    ))
    .refreshing())
}

pub fn unfound_choices(
    db: &Mutex<Database>,
    uid: i64,
    current: &str,
) -> Result<Vec<(String, String)>, Error> {
    let mut names: Vec<String> = lock_db(db).found_counts(uid)?.into_keys().collect();
    names.sort();
    Ok(name_choices(&names, current))
}

fn log_failed(cmd: &str, e: &Error) {
    tracing::error!("Autocomplete for /{cmd} failed: {e}");
}

async fn found_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::all::CreateAutocompleteResponse {
    let c = found_choices(&ctx.data().db, author_id(ctx), current).unwrap_or_else(|e| {
        log_failed("found", &e);
        Vec::new()
    });
    autocomplete(c)
}

async fn unfound_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::all::CreateAutocompleteResponse {
    let c = unfound_choices(&ctx.data().db, author_id(ctx), current).unwrap_or_else(|e| {
        log_failed("unfound", &e);
        Vec::new()
    });
    autocomplete(c)
}

/// Mark a unique you were looking for as found
#[poise::command(slash_command, rename = "found")]
pub async fn found(
    ctx: Context<'_>,
    #[description = "The unique you got"]
    #[autocomplete = "found_autocomplete"]
    unique: String,
) -> Result<(), Error> {
    let reply = handle_found(&ctx.data().db, author_id(ctx), &unique)?;
    send(ctx, reply).await
}

/// Undo a /found (puts the unique back on your list)
#[poise::command(slash_command, rename = "unfound")]
pub async fn unfound(
    ctx: Context<'_>,
    #[description = "The unique to put back"]
    #[autocomplete = "unfound_autocomplete"]
    unique: String,
) -> Result<(), Error> {
    let reply = handle_unfound(&ctx.data().db, author_id(ctx), &unique)?;
    send(ctx, reply).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, hh, hh_count};

    #[test]
    fn found_then_unfound() {
        let db = db();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh_count(2)], "", "")
            .unwrap();
        let r = handle_found(&db, 7, "Mageblood").unwrap();
        assert_eq!(r.content, "**Mageblood** isn't on your list.");
        assert!(!r.refresh_list);

        let r = handle_found(&db, 7, " headhunter ").unwrap();
        assert_eq!(r.content, "Marked **Headhunter** found. Remaining: 1");
        assert!(r.refresh_list);
        let r = handle_found(&db, 7, "Headhunter").unwrap();
        assert_eq!(
            r.content,
            "Marked **Headhunter** found \u{2014} off your list."
        );
        assert!(found_choices(&db, 7, "").unwrap().is_empty());
        assert_eq!(
            unfound_choices(&db, 7, "HEAD").unwrap(),
            [("Headhunter".to_string(), "Headhunter".to_string())]
        );

        let r = handle_unfound(&db, 7, "headhunter").unwrap();
        assert_eq!(
            r.content,
            "Put **Headhunter** back on your list (found count now 1)."
        );
        assert!(r.refresh_list);
        let r = handle_unfound(&db, 7, "Mageblood").unwrap();
        assert_eq!(r.content, "**Mageblood** isn't marked found.");
    }

    #[test]
    fn found_autocomplete_sorted_and_filtered() {
        let db = db();
        let mut b = hh();
        b.name = "Astramentis".into();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh(), b], "", "")
            .unwrap();
        let names: Vec<String> = found_choices(&db, 7, "")
            .unwrap()
            .into_iter()
            .map(|c| c.0)
            .collect();
        assert_eq!(names, ["Astramentis", "Headhunter"]);
        assert_eq!(found_choices(&db, 7, "hunt").unwrap().len(), 1);
        assert!(found_choices(&db, 8, "").unwrap().is_empty());
    }
}
