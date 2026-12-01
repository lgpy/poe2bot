//! What "My page" can do with a player's own farms: the same picks as `/farming`. As in
//! `web_wishlist`, the player's id always comes from their session.

use std::sync::Mutex;

use serde::Deserialize;

use crate::db::Database;
use crate::mechanics::MECHANICS;
use crate::state::{Error, lock_db};
use crate::web_wishlist::Refused;

/// One tick or untick. Changing one at a time keeps picks made in Discord meanwhile.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub mechanic: String,
    pub farming: bool,
}

/// What the player is farming, in the usual order.
pub fn mine(db: &Mutex<Database>, owner: i64) -> Result<Vec<String>, Error> {
    Ok(lock_db(db).farms_of(owner)?)
}

/// The inner result carries a note for the player.
pub fn apply(
    db: &Mutex<Database>,
    owner: i64,
    change: &Change,
) -> Result<Result<String, Refused>, Error> {
    let Some(mechanic) = MECHANICS.iter().find(|m| **m == change.mechanic) else {
        return Ok(Err(Refused("That farm isn't on the list any more.")));
    };
    let db = lock_db(db);
    let mut farms = db.farms_of(owner)?;
    farms.retain(|m| m != mechanic);
    if change.farming {
        farms.push(mechanic.to_string());
    }
    db.set_farms(owner, &farms)?;
    // Counts as using the bot, so the player's builds don't expire.
    db.touch_owner(owner)?;
    let now = if change.farming {
        "now farming"
    } else {
        "no longer farming"
    };
    Ok(Ok(format!("You're {now} {mechanic}.")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::db;

    fn set(db: &Mutex<Database>, owner: i64, mechanic: &str, farming: bool) -> bool {
        let change = Change {
            mechanic: mechanic.into(),
            farming,
        };
        apply(db, owner, &change).unwrap().is_ok()
    }

    #[test]
    fn one_farm_changes_at_a_time_and_only_your_own() {
        let db = db();
        assert!(set(&db, 7, "Ritual", true));
        assert!(set(&db, 7, "Breach", true));
        assert!(set(&db, 7, "Breach", true));
        assert!(set(&db, 8, "Abyss", true));
        assert_eq!(mine(&db, 7).unwrap(), ["Breach", "Ritual"]);
        assert!(set(&db, 7, "Ritual", false));
        assert_eq!(mine(&db, 7).unwrap(), ["Breach"]);
        assert_eq!(mine(&db, 8).unwrap(), ["Abyss"]);
        assert!(!set(&db, 7, "Fishing", true));
        assert_eq!(mine(&db, 7).unwrap(), ["Breach"]);
    }
}
