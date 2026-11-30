//! What "My page" can do with a player's own showcase. As in `web_wishlist`, the player's id
//! always comes from their session.

use std::path::Path;
use std::sync::Mutex;

use serde::Deserialize;

use crate::db::{Database, Showcase};
use crate::showcase::{self, Item, MAX_NOTE, MAX_TEXT, Source};
use crate::site::{SHOWCASE_LIMIT, SiteShowcase, site_showcase};
use crate::state::{Error, lock_db};
use crate::web_wishlist::Refused;

/// The most items one player can add from the website in an hour.
pub const MAX_ADDS_AN_HOUR: usize = 10;

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Change {
    Add {
        text: String,
        #[serde(default)]
        note: String,
        /// "crafted" or "dropped".
        source: String,
        /// Whether to post it in the showcase channel too.
        post: bool,
    },
    Note {
        id: i64,
        note: String,
    },
    Remove {
        id: i64,
    },
}

const NOT_YOURS: Refused = Refused("That item isn't in your showcase any more.");

/// The pasted item, or why it can't be used.
pub fn read(text: &str) -> Result<Item, String> {
    if text.chars().count() > MAX_TEXT {
        return Err("That's too long to be one item.".to_string());
    }
    showcase::parse(text.trim()).map_err(|e| e.to_string())
}

pub fn clean_note(note: &str) -> Result<String, Refused> {
    let note = note.trim();
    if note.chars().count() > MAX_NOTE {
        return Err(Refused("Keep the note to 200 characters."));
    }
    Ok(note.to_string())
}

/// What a paste will look like, before it's saved. `key` is the player's key in data.json.
pub fn preview(text: &str, key: &str, site_dir: &Path) -> Result<SiteShowcase, String> {
    let item = read(text)?;
    let unsaved = Showcase {
        id: 0,
        owner_id: 0,
        item_text: text.trim().to_string(),
        source: showcase::guess_source(&item, "").as_str().to_string(),
        note: String::new(),
        image_url: String::new(),
        channel_id: 0,
        message_id: 0,
        posted_at: chrono::Utc::now().to_rfc3339(),
    };
    shown(&unsaved, key, site_dir).ok_or_else(|| "That item couldn't be shown.".to_string())
}

fn shown(s: &Showcase, key: &str, site_dir: &Path) -> Option<SiteShowcase> {
    site_showcase(s, key.to_string(), |path| site_dir.join(path).is_file())
}

/// The player's showcased items, newest first.
pub fn mine(
    db: &Mutex<Database>,
    owner: i64,
    key: &str,
    site_dir: &Path,
) -> Result<Vec<SiteShowcase>, Error> {
    Ok(lock_db(db)
        .showcases(SHOWCASE_LIMIT)?
        .iter()
        .filter(|s| s.owner_id == owner)
        .filter_map(|s| shown(s, key, site_dir))
        .collect())
}

/// Save a new item and return its id.
pub fn add(
    db: &Mutex<Database>,
    owner: i64,
    text: &str,
    source: &str,
    note: &str,
    picture: &str,
) -> Result<i64, Error> {
    let db = lock_db(db);
    let id = db.add_showcase(
        owner,
        text.trim(),
        Source::from_db(source).as_str(),
        note,
        picture,
    )?;
    db.touch_owner(owner)?;
    Ok(id)
}

pub fn set_note(
    db: &Mutex<Database>,
    owner: i64,
    id: i64,
    note: &str,
) -> Result<Result<(), Refused>, Error> {
    let note = match clean_note(note) {
        Ok(note) => note,
        Err(refused) => return Ok(Err(refused)),
    };
    let db = lock_db(db);
    if !db.set_showcase_note(id, owner, &note)? {
        return Ok(Err(NOT_YOURS));
    }
    db.touch_owner(owner)?;
    Ok(Ok(()))
}

/// Take down one of the player's own items. Returns the Discord message showing it, if any.
pub fn remove(
    db: &Mutex<Database>,
    owner: i64,
    id: i64,
) -> Result<Result<Option<(u64, u64)>, Refused>, Error> {
    let db = lock_db(db);
    let Some(found) = db
        .showcases(SHOWCASE_LIMIT)?
        .into_iter()
        .find(|s| s.id == id && s.owner_id == owner)
    else {
        return Ok(Err(NOT_YOURS));
    };
    db.remove_showcase(id)?;
    db.touch_owner(owner)?;
    let message = (found.channel_id != 0 && found.message_id != 0)
        .then_some((found.channel_id, found.message_id));
    Ok(Ok(message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::db;

    const ITEM: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 79\n--------\n+56 to maximum Life\n";

    fn list(db: &Mutex<Database>, owner: i64) -> Vec<SiteShowcase> {
        mine(db, owner, "p1", Path::new("no-such-folder")).unwrap()
    }

    #[test]
    fn only_the_owner_can_edit_or_remove() {
        let db = db();
        let id = add(&db, 7, ITEM, "dropped", "lucky", "").unwrap();
        assert!(list(&db, 8).is_empty());
        assert_eq!(set_note(&db, 8, id, "mine now").unwrap(), Err(NOT_YOURS));
        assert_eq!(remove(&db, 8, id).unwrap(), Err(NOT_YOURS));
        assert_eq!(list(&db, 7)[0].note, "lucky");
        set_note(&db, 7, id, " better ").unwrap().unwrap();
        assert_eq!(list(&db, 7)[0].note, "better");
        assert_eq!(remove(&db, 7, id).unwrap(), Ok(None));
        assert!(list(&db, 7).is_empty());
    }

    #[test]
    fn removing_says_which_message_to_delete() {
        let db = db();
        let id = add(&db, 7, ITEM, "dropped", "", "").unwrap();
        lock_db(&db).set_showcase_message(id, 11, 22).unwrap();
        assert_eq!(remove(&db, 7, id).unwrap(), Ok(Some((11, 22))));
    }

    #[test]
    fn previews_check_the_paste_without_saving() {
        let dir = Path::new("no-such-folder");
        let shown = preview(ITEM, "p1", dir).unwrap();
        assert_eq!((shown.item.name.as_str(), shown.source.as_str()), ("Headhunter", "dropped"));
        assert!(preview("hello there", "p1", dir).is_err());
        assert!(preview(&"x".repeat(MAX_TEXT + 1), "p1", dir).is_err());
        assert!(clean_note(&"n".repeat(MAX_NOTE + 1)).is_err());
    }
}
