//! What "My page" can do with a player's own wishlist. Every function takes the signed-in
//! player's id from their session, never from the page.

use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::db::{Database, FoundSource};
use crate::site::{item_image_path, slug};
use crate::state::{Error, lock_db};

/// The most of one unique a player can add by name.
pub const MAX_ADDED: u32 = 12;
const SUGGESTIONS: usize = 20;

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub name: String,
    pub base: String,
    pub slot: String,
    /// A path in the site folder, once the picture has been downloaded.
    pub image: Option<String>,
    pub remaining: u32,
    pub core: bool,
    /// Added by name, and the player's builds that want it.
    pub added: bool,
    pub builds: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Add,
    Remove,
    /// Undo a remove.
    Restore,
    Found,
    /// Undo a found.
    Unfound,
    Priority,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub action: Action,
    pub unique: String,
    /// For add and priority: build-enabling or not.
    #[serde(default)]
    pub core: bool,
}

/// Why a change wasn't made, in words for the player.
#[derive(Debug, PartialEq)]
pub struct Refused(pub &'static str);

const NOT_LISTED: Refused = Refused("That isn't on your wishlist any more.");

pub fn rows(db: &Mutex<Database>, owner: i64, site_dir: &Path) -> Result<Vec<Row>, Error> {
    let db = lock_db(db);
    let sources = db.wanted_sources(owner)?;
    let mut out = Vec::new();
    for need in db.remaining_needs()? {
        if need.owner_id != owner {
            continue;
        }
        let entry = db.catalog_get(&need.name)?;
        let or = |listed: Option<&String>, own: &str| {
            listed
                .filter(|v| !v.is_empty())
                .map_or_else(|| own.to_string(), Clone::clone)
        };
        let file = item_image_path(&slug(&need.name));
        let key = need.name.to_lowercase();
        let mine = sources.iter().filter(|s| s.unique.to_lowercase() == key);
        out.push(Row {
            base: or(entry.as_ref().map(|e| &e.base), &need.base),
            slot: or(entry.as_ref().map(|e| &e.slot), &need.slot),
            image: site_dir.join(&file).is_file().then_some(file),
            remaining: need.remaining,
            core: need.core,
            added: mine.clone().any(|s| s.added_by_name),
            builds: mine
                .filter(|s| !s.added_by_name)
                .map(|s| s.build.clone())
                .collect(),
            name: need.name,
        });
    }
    Ok(out)
}

/// Unique names matching what's been typed.
pub fn suggestions(db: &Mutex<Database>, typed: &str) -> Result<Vec<String>, Error> {
    Ok(lock_db(db).catalog_search(typed, SUGGESTIONS)?)
}

/// Make one change to `owner`'s wishlist. The inner result carries a note for the player.
pub fn apply(
    db: &Mutex<Database>,
    owner: i64,
    change: &Change,
) -> Result<Result<String, Refused>, Error> {
    let db = lock_db(db);
    let wanted = change.unique.trim().to_lowercase();
    let listed = || -> Result<Option<crate::db::Need>, Error> {
        Ok(db
            .remaining_needs()?
            .into_iter()
            .find(|n| n.owner_id == owner && n.name.to_lowercase() == wanted))
    };
    let note = match change.action {
        Action::Add => {
            let Some(entry) = db.catalog_get(&change.unique)? else {
                return Ok(Err(Refused("Pick a unique from the suggestions.")));
            };
            if db.added_count(owner, &entry.name)? >= MAX_ADDED {
                return Ok(Err(Refused("You can't add any more of that one.")));
            }
            db.wishlist_add(owner, &entry, change.core)?;
            let showing = db
                .wanters(&entry.name)?
                .into_iter()
                .any(|(o, _)| o == owner);
            if showing {
                format!("Added {} to your wishlist.", entry.name)
            } else {
                format!(
                    "Added {}, but you've already marked it found, so it isn't on the list. \
                     Use /unfound in Discord if you need another.",
                    entry.name
                )
            }
        }
        Action::Remove => {
            let Some(need) = listed()? else {
                return Ok(Err(NOT_LISTED));
            };
            db.dismiss(owner, &need.name)?;
            format!("Removed {} from your wishlist.", need.name)
        }
        Action::Restore => {
            if !db.restore_dismissed(owner, &change.unique)? {
                return Ok(Err(Refused("There's nothing to undo.")));
            }
            "Put it back on your wishlist.".to_string()
        }
        Action::Found => {
            let Some(need) = listed()? else {
                return Ok(Err(NOT_LISTED));
            };
            db.mark_found(owner, &need.name, FoundSource::Manual, 1)?;
            format!("Marked {} found.", need.name)
        }
        Action::Unfound => {
            let found = db.found_counts(owner)?;
            let Some(name) = found.keys().find(|n| n.to_lowercase() == wanted) else {
                return Ok(Err(Refused("There's nothing to undo.")));
            };
            db.unmark_found(owner, name)?;
            format!("Put {name} back on your wishlist.")
        }
        Action::Priority => {
            let Some(need) = listed()? else {
                return Ok(Err(NOT_LISTED));
            };
            if need.core != change.core {
                db.toggle_core(owner, &need.name)?;
            }
            let tier = if change.core {
                "build-enabling"
            } else {
                "nice to have"
            };
            format!("{} is now {tier}.", need.name)
        }
    };
    // Counts as using the bot, so the player's builds don't expire.
    db.touch_owner(owner)?;
    Ok(Ok(note))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db as empty_db, hh, hh_count, hh_entry};

    fn db() -> Mutex<Database> {
        let db = empty_db();
        lock_db(&db).replace_catalog(&[hh_entry()]).unwrap();
        db
    }

    fn act(db: &Mutex<Database>, owner: i64, action: Action, core: bool) -> Result<String, Refused> {
        let change = Change {
            action,
            unique: " headhunter ".to_string(),
            core,
        };
        apply(db, owner, &change).unwrap()
    }

    fn mine(db: &Mutex<Database>, owner: i64) -> Vec<Row> {
        rows(db, owner, Path::new("no-such-folder")).unwrap()
    }

    #[test]
    fn a_removed_build_unique_stays_gone_until_restored() {
        let db = db();
        let add_build = |name: &str| {
            lock_db(&db)
                .upsert_build(7, name, "s", &[hh()], "", "")
                .unwrap()
        };
        add_build("Main");
        assert_eq!(mine(&db, 7)[0].builds, ["Main"]);
        act(&db, 7, Action::Remove, false).unwrap();
        // Updating the build, or adding another, doesn't bring it back.
        add_build("Main");
        add_build("Second");
        assert!(mine(&db, 7).is_empty());
        assert!(lock_db(&db).wanters("Headhunter").unwrap().is_empty());
        act(&db, 7, Action::Restore, false).unwrap();
        assert_eq!(mine(&db, 7).len(), 1);
        assert!(act(&db, 7, Action::Restore, false).is_err());
    }

    #[test]
    fn adding_again_after_a_remove_starts_at_one() {
        let db = db();
        act(&db, 7, Action::Add, false).unwrap();
        act(&db, 7, Action::Add, false).unwrap();
        assert_eq!(mine(&db, 7)[0].remaining, 2);
        act(&db, 7, Action::Remove, false).unwrap();
        assert!(lock_db(&db).wishlist_items(7).unwrap().is_empty());
        act(&db, 7, Action::Add, true).unwrap();
        let row = &mine(&db, 7)[0];
        assert_eq!((row.remaining, row.core, row.added), (1, true, true));
    }

    #[test]
    fn nobody_can_change_someone_elses_wishlist() {
        let db = db();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh_count(2)], "", "")
            .unwrap();
        for action in [Action::Remove, Action::Found, Action::Priority] {
            assert_eq!(act(&db, 8, action, true), Err(NOT_LISTED));
        }
        assert!(act(&db, 8, Action::Unfound, false).is_err());
        let row = &mine(&db, 7)[0];
        assert_eq!((row.remaining, row.core), (2, false));
    }

    #[test]
    fn found_priority_and_unknown_names() {
        let db = db();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh()], "", "")
            .unwrap();
        act(&db, 7, Action::Priority, true).unwrap();
        act(&db, 7, Action::Priority, true).unwrap();
        assert!(mine(&db, 7)[0].core);
        act(&db, 7, Action::Found, false).unwrap();
        assert!(mine(&db, 7).is_empty());
        act(&db, 7, Action::Unfound, false).unwrap();
        assert_eq!(mine(&db, 7).len(), 1);
        let nonsense = Change {
            action: Action::Add,
            unique: "Not A Unique".to_string(),
            core: false,
        };
        assert!(apply(&db, 7, &nonsense).unwrap().is_err());
    }
}
