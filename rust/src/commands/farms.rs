//! /farming (set what you're farming) and /farms (what the whole server is farming).
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash.

use std::sync::Mutex;

use crate::commands::{MAX_CHOICES, Reply, Select, SelectOpt, author_id, name_fn, send};
use crate::db::Database;
use crate::farming::render_farms;
use crate::mechanics::{MECHANICS, icon};
use crate::state::{Context, Error, lock_db};

/// Dropdown with every mechanic; the player's current farms are pre-ticked.
pub fn farm_picker(owner_id: i64, current: &[String]) -> Select {
    let options: Vec<SelectOpt> = MECHANICS
        .iter()
        .take(MAX_CHOICES)
        .map(|m| {
            let ic = icon(m);
            SelectOpt {
                label: m.to_string(),
                value: m.to_string(),
                default: current.iter().any(|c| c == m),
                emoji: (!ic.is_empty()).then_some(ic),
            }
        })
        .collect();
    Select {
        custom_id: format!("farm:{owner_id}"),
        placeholder: "What are you farming right now?".into(),
        min_values: 0,
        max_values: options.len() as u8,
        options,
    }
}

pub fn handle_farming(db: &Mutex<Database>, uid: i64) -> Result<Reply, Error> {
    let current = lock_db(db).farms_of(uid)?;
    let mut intro = "Tick what you're farming now, untick what you've stopped.".to_string();
    if !current.is_empty() {
        intro += &format!(" (Currently: {}.)", current.join(", "));
    }
    Ok(Reply {
        select: Some(farm_picker(uid, &current)),
        ..Reply::private(intro)
    })
}

/// A choice in the /farming dropdown.
pub fn apply_farms(
    db: &Mutex<Database>,
    owner_id: i64,
    invoker: i64,
    mechanics: &[String],
) -> Result<Reply, Error> {
    if invoker != owner_id {
        return Ok(Reply::private(
            "That isn't your list \u{2014} run /farming yourself.",
        ));
    }
    let db = lock_db(db);
    db.set_farms(owner_id, mechanics)?;
    db.touch_owner(owner_id)?;
    let now: Vec<String> = db
        .farms_of(owner_id)?
        .iter()
        .map(|m| format!("{} {m}", icon(m)).trim().to_string())
        .collect();
    let msg = if now.is_empty() {
        "Saved \u{2014} you're not farming anything right now.".to_string()
    } else {
        format!("Saved \u{2014} you're farming: {}.", now.join(", "))
    };
    Ok(Reply::private(msg))
}

pub fn handle_farms(
    db: &Mutex<Database>,
    name_of: &dyn Fn(i64) -> String,
    public: bool,
) -> Result<Reply, Error> {
    let rows = lock_db(db).all_farms()?;
    let mut chunks = render_farms(&rows, name_of, 2000).into_iter();
    Ok(Reply {
        content: chunks.next().unwrap_or_default(),
        ephemeral: !public,
        followups: chunks.collect(),
        ..Default::default()
    })
}

/// Set which mechanics you're farming right now
#[poise::command(slash_command, rename = "farming")]
pub async fn farming(ctx: Context<'_>) -> Result<(), Error> {
    let reply = handle_farming(&ctx.data().db, author_id(ctx))?;
    send(ctx, reply).await
}

/// See what everyone on the server is farming
#[poise::command(slash_command, rename = "farms")]
pub async fn farms(
    ctx: Context<'_>,
    #[description = "Post it in the channel for everyone"]
    #[flag]
    public: bool,
) -> Result<(), Error> {
    let reply = handle_farms(&ctx.data().db, &name_fn(ctx), public)?;
    send(ctx, reply).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, name_of};
    use crate::mechanics::set_custom_icons;
    use std::collections::HashMap;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        let g = crate::mechanics::TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        set_custom_icons(HashMap::new());
        g
    }

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn farming_picker_preselects_and_saves() {
        let _g = lock();
        let db = db();
        lock_db(&db).set_farms(7, &s(&["Ritual"])).unwrap();
        let r = handle_farming(&db, 7).unwrap();
        assert_eq!(
            r.content,
            "Tick what you're farming now, untick what you've stopped. (Currently: Ritual.)"
        );
        let view = r.select.unwrap();
        let defaults: Vec<&str> = view
            .options
            .iter()
            .filter(|o| o.default)
            .map(|o| o.value.as_str())
            .collect();
        assert_eq!(defaults, ["Ritual"]);
        assert_eq!(view.min_values, 0);
        assert_eq!(view.max_values as usize, MECHANICS.len());
        assert_eq!(view.custom_id, "farm:7");
        // dropdown shows the game icon once it's on the server
        set_custom_icons(HashMap::from([(
            "Breach".to_string(),
            "<:poe2_breach:1234567890123456789>".to_string(),
        )]));
        let v2 = farm_picker(7, &[]);
        let breach = v2.options.iter().find(|o| o.value == "Breach").unwrap();
        assert_eq!(
            breach.emoji.as_deref(),
            Some("<:poe2_breach:1234567890123456789>")
        );
        let parsed = serenity::all::ReactionType::try_from(breach.emoji.as_deref().unwrap());
        assert!(matches!(
            parsed,
            Ok(serenity::all::ReactionType::Custom { id, name: Some(n), .. })
                if id.get() == 1234567890123456789 && n == "poe2_breach"
        ));
        set_custom_icons(HashMap::new());

        let owner = apply_farms(&db, 7, 7, &s(&["Breach", "Delirium"])).unwrap();
        assert_eq!(
            lock_db(&db).farms_of(7).unwrap(),
            s(&["Breach", "Delirium"])
        );
        assert!(
            owner
                .content
                .contains("\u{1F590}\u{FE0F} Breach, \u{1F32B}\u{FE0F} Delirium")
        );
        assert!(!owner.refresh_list);

        let owner = apply_farms(&db, 7, 7, &[]).unwrap();
        assert!(lock_db(&db).farms_of(7).unwrap().is_empty());
        assert!(owner.content.contains("not farming anything"));

        let other = apply_farms(&db, 7, 99, &s(&["Breach"])).unwrap();
        assert!(lock_db(&db).farms_of(99).unwrap().is_empty());
        assert!(other.content.contains("isn't your"));
        assert!(lock_db(&db).farms_of(7).unwrap().is_empty());
    }

    #[test]
    fn farms_command_public_and_private() {
        let _g = lock();
        let db = db();
        lock_db(&db).set_farms(7, &s(&["Breach"])).unwrap();
        let r = handle_farms(&db, &name_of, false).unwrap();
        assert!(r.content.contains("**Breach** (1): 7") && r.ephemeral);
        let r = handle_farms(&db, &name_of, true).unwrap();
        assert!(!r.ephemeral);
    }
}
