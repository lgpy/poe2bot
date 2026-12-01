//! What "My page" can do with a player's own builds. As in `web_wishlist`, the player's id
//! always comes from their session.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::commands::builds::{Loaded, save_build};
use crate::db::{Database, WISHLIST_SOURCE};
use crate::site::safe_build_link;
use crate::state::{Error, lock_db};
use crate::web_wishlist::Refused;

/// The most builds one player can add from the website in an hour.
pub const MAX_ADDS_AN_HOUR: usize = 20;

#[derive(Debug, Serialize, PartialEq)]
pub struct Unique {
    pub name: String,
    /// Build-enabling for this build.
    pub core: bool,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub id: i64,
    pub name: String,
    pub class: String,
    pub ascendancy: String,
    pub link: Option<String>,
    pub added: String,
    /// The player picked this as the one they're playing.
    pub playing: bool,
    pub uniques: Vec<Unique>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Change {
    Add {
        /// A build link or a PoB code.
        link: String,
        #[serde(default)]
        name: String,
    },
    Remove {
        id: i64,
    },
    Playing {
        id: i64,
    },
    /// Which of a build's uniques it needs to work.
    Core {
        id: i64,
        names: Vec<String>,
    },
}

const NOT_YOURS: Refused = Refused("That build isn't on your list any more.");

/// The player's builds (the Wishlist isn't one), by name.
pub fn mine(db: &Mutex<Database>, owner: i64) -> Result<Vec<Row>, Error> {
    let db = lock_db(db);
    let mut out = Vec::new();
    for r in db.roster_with_links()? {
        if r.owner_id != owner {
            continue;
        }
        let core = db.build_core(r.id)?;
        out.push(Row {
            uniques: db
                .build_uniques(r.id)?
                .into_iter()
                .map(|u| Unique {
                    core: core.contains(&u.name.to_lowercase()),
                    name: u.name,
                })
                .collect(),
            id: r.id,
            name: r.name,
            class: r.class_name,
            ascendancy: r.ascendancy,
            link: r.link.as_deref().and_then(safe_build_link),
            added: r.added_at,
            playing: r.playing,
        });
    }
    Ok(out)
}

/// Save a build the player pasted. Returns its id and a note for them.
pub fn add(
    db: &Mutex<Database>,
    owner: i64,
    loaded: &Loaded,
    name: &str,
) -> Result<(i64, String), Error> {
    let db = lock_db(db);
    let saved = save_build(&db, owner, loaded, Some(name.trim()))?;
    db.touch_owner(owner)?;
    let verb = if saved.replaced { "Updated" } else { "Added" };
    Ok((saved.id, format!("{verb} {}.", saved.name)))
}

/// Every change but adding. The inner result carries a note for the player.
pub fn apply(
    db: &Mutex<Database>,
    owner: i64,
    change: &Change,
) -> Result<Result<String, Refused>, Error> {
    let db = lock_db(db);
    let (Change::Remove { id } | Change::Playing { id } | Change::Core { id, .. }) = change else {
        return Err("adding goes through add()".into());
    };
    let Some(build) = db
        .get_build(*id)?
        .filter(|b| b.owner_id == owner && b.source != WISHLIST_SOURCE)
    else {
        return Ok(Err(NOT_YOURS));
    };
    let note = match change {
        Change::Remove { .. } => {
            db.remove_build(build.id)?;
            format!("Removed {}.", build.name)
        }
        Change::Playing { .. } => {
            db.set_playing(owner, build.id)?;
            format!("You're now playing {}.", build.name)
        }
        Change::Core { names, .. } => {
            db.set_core(build.id, names, None)?;
            format!("Saved the build-enabling uniques for {}.", build.name)
        }
        Change::Add { .. } => unreachable!("turned away above"),
    };
    db.touch_owner(owner)?;
    Ok(Ok(note))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, hh};

    fn loaded(class: &str) -> Loaded {
        Loaded {
            parsed: crate::pob::ParsedBuild {
                class_name: class.into(),
                ascendancy: String::new(),
                default_name: class.into(),
                uniques: vec![hh()],
            },
            source: "s".into(),
            link: None,
        }
    }

    fn playing(db: &Mutex<Database>, owner: i64) -> Vec<String> {
        let rows = mine(db, owner).unwrap();
        rows.into_iter()
            .filter(|r| r.playing)
            .map(|r| r.name)
            .collect()
    }

    #[test]
    fn one_build_is_playing_and_updating_it_keeps_that() {
        let db = db();
        let (monk, _) = add(&db, 7, &loaded("Monk"), "").unwrap();
        let (witch, _) = add(&db, 7, &loaded("Witch"), "").unwrap();
        assert!(playing(&db, 7).is_empty());
        apply(&db, 7, &Change::Playing { id: monk })
            .unwrap()
            .unwrap();
        apply(&db, 7, &Change::Playing { id: witch })
            .unwrap()
            .unwrap();
        assert_eq!(playing(&db, 7), ["Witch"]);
        let (_, note) = add(&db, 7, &loaded("Witch"), " witch ").unwrap();
        assert_eq!(note, "Updated witch.");
        assert_eq!(playing(&db, 7), ["witch"]);
    }

    #[test]
    fn nobody_else_can_change_a_build() {
        let db = db();
        let (id, _) = add(&db, 7, &loaded("Monk"), "").unwrap();
        for change in [
            Change::Remove { id },
            Change::Playing { id },
            Change::Core { id, names: vec![] },
        ] {
            assert_eq!(apply(&db, 8, &change).unwrap(), Err(NOT_YOURS));
        }
        assert_eq!(mine(&db, 7).unwrap().len(), 1);
        assert!(playing(&db, 7).is_empty());
    }

    #[test]
    fn core_picks_and_removal() {
        let db = db();
        let (id, _) = add(&db, 7, &loaded("Monk"), "").unwrap();
        let names = vec!["Headhunter".to_string()];
        apply(&db, 7, &Change::Core { id, names }).unwrap().unwrap();
        assert!(mine(&db, 7).unwrap()[0].uniques[0].core);
        apply(&db, 7, &Change::Remove { id }).unwrap().unwrap();
        assert!(mine(&db, 7).unwrap().is_empty());
        assert_eq!(
            apply(&db, 7, &Change::Remove { id }).unwrap(),
            Err(NOT_YOURS)
        );
    }
}
