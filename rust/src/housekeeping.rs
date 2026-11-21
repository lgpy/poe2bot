//! Keep the list honest: drop builds from people who left, and builds nobody has touched in weeks.
//!
//! A build untouched for STALE_DAYS gets its owner a DM with a "Keep my builds" button. No answer
//! within GRACE_DAYS (or DMs closed) and it's removed. Any activity by the player (/found, /want,
//! ...) resets the clock.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{1F44D} thumbs up.

use std::collections::{BTreeMap, HashSet};
use std::future::Future;
use std::sync::{Arc, Mutex};

use serenity::all::{
    ButtonStyle, Cache, CreateActionRow, CreateButton, CreateMessage, GuildId, Http, UserId,
};

use crate::db::{BuildRow, Database};
use crate::state::{Error, lock_db};

pub const STALE_DAYS: u32 = 21;
pub const GRACE_DAYS: u32 = 3;
pub const KEEP_ID: &str = "poe2bot:keep-builds";

/// Who is on the server.
pub trait MemberDirectory {
    /// Only trust the member list once it's complete.
    fn chunked(&self) -> bool;
    fn is_member(&self, user_id: i64) -> bool;
}

/// Sends the reminder DM (with the keep button).
#[allow(async_fn_in_trait)]
pub trait DmSender {
    async fn send_keep_dm(&self, user_id: i64, text: &str) -> Result<(), String>;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HousekeepingResult {
    pub left: usize,
    pub expired: usize,
    pub warned: usize,
}

impl HousekeepingResult {
    pub fn any(&self) -> bool {
        self.left > 0 || self.expired > 0 || self.warned > 0
    }
}

impl std::fmt::Display for HousekeepingResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{'left': {}, 'expired': {}, 'warned': {}}}",
            self.left, self.expired, self.warned
        )
    }
}

/// The reminder DM text.
pub fn reminder_text(builds: &[BuildRow]) -> String {
    let names: Vec<String> = builds.iter().map(|b| format!("**{}**", b.name)).collect();
    format!(
        "Hi! Your build(s) {} on the PoE2 wanted-uniques list haven't been touched in \
         {STALE_DAYS} days. Still playing? Click below to keep them \u{2014} otherwise they'll be \
         removed from the list in {GRACE_DAYS} days.",
        names.join(", ")
    )
}

/// The persistent "Keep my builds" button (works after restarts: handled by custom_id).
pub fn keep_button() -> CreateActionRow {
    CreateActionRow::Buttons(vec![
        CreateButton::new(KEEP_ID)
            .label("Keep my builds")
            .style(ButtonStyle::Success),
    ])
}

/// A click on "Keep my builds".
pub fn keep(db: &Mutex<Database>, user_id: i64) -> Result<String, Error> {
    Ok(if lock_db(db).touch_owner(user_id)? > 0 {
        "Done \u{2014} your builds stay on the list. \u{1F44D}".to_string()
    } else {
        "Those builds were already removed from the list \u{2014} re-add them with /build add."
            .to_string()
    })
}

pub async fn run_housekeeping<F, Fut>(
    db: &Mutex<Database>,
    members: Option<&impl MemberDirectory>,
    dm: &impl DmSender,
    refresh_list: F,
) -> Result<HousekeepingResult, Error>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
{
    let mut result = HousekeepingResult::default();

    if let Some(guild) = members.filter(|g| g.chunked()) {
        let db = lock_db(db);
        let mut owners: Vec<i64> = db.owners()?.into_iter().collect();
        owners.sort();
        for owner in owners {
            if !guild.is_member(owner) {
                db.remove_owner_builds(owner)?;
                result.left += 1;
            }
        }
    }

    let stale = {
        let db = lock_db(db);
        for b in db.expired_builds(f64::from(GRACE_DAYS))? {
            db.remove_build(b.id)?;
            result.expired += 1;
        }
        db.stale_builds(f64::from(STALE_DAYS))?
    };

    let mut by_owner: BTreeMap<i64, Vec<BuildRow>> = BTreeMap::new();
    for b in stale {
        by_owner.entry(b.owner_id).or_default().push(b);
    }
    for (owner, builds) in by_owner {
        let text = reminder_text(&builds);
        if let Err(e) = dm.send_keep_dm(owner, &text).await {
            tracing::info!(
                "Couldn't DM {owner} about stale builds; they'll expire after the grace period. ({e})"
            );
        }
        let ids: Vec<i64> = builds.iter().map(|b| b.id).collect();
        lock_db(db).mark_warned(&ids)?;
        result.warned += 1;
    }

    if result.left > 0 || result.expired > 0 {
        refresh_list().await;
    }
    Ok(result)
}

/// The server's member list from the cache, taken at one moment.
pub struct MemberSnapshot {
    chunked: bool,
    ids: HashSet<i64>,
}

impl MemberSnapshot {
    /// None when the guild isn't in the cache.
    pub fn from_cache(cache: &Cache, guild_id: u64) -> Option<Self> {
        if guild_id == 0 {
            return None;
        }
        let guild = cache.guild(GuildId::new(guild_id))?;
        let ids: HashSet<i64> = guild.members.keys().map(|u| u.get() as i64).collect();
        Some(Self {
            chunked: ids.len() as u64 >= guild.member_count,
            ids,
        })
    }
}

impl MemberDirectory for MemberSnapshot {
    fn chunked(&self) -> bool {
        self.chunked
    }
    fn is_member(&self, user_id: i64) -> bool {
        self.ids.contains(&user_id)
    }
}

/// Real DMs through Discord.
pub struct SerenityDm {
    pub http: Arc<Http>,
}

impl DmSender for SerenityDm {
    async fn send_keep_dm(&self, user_id: i64, text: &str) -> Result<(), String> {
        if user_id <= 0 {
            return Err(format!("invalid user id {user_id}"));
        }
        let user = UserId::new(user_id as u64);
        let channel = user
            .create_dm_channel(&self.http)
            .await
            .map_err(|e| e.to_string())?;
        let msg = CreateMessage::new()
            .content(text)
            .components(vec![keep_button()]);
        channel
            .send_message(&self.http, msg)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{age, db, hh, run};
    use std::cell::{Cell, RefCell};

    struct FakeGuild {
        chunked: bool,
        members: HashSet<i64>,
    }

    impl MemberDirectory for FakeGuild {
        fn chunked(&self) -> bool {
            self.chunked
        }
        fn is_member(&self, user_id: i64) -> bool {
            self.members.contains(&user_id)
        }
    }

    #[derive(Default)]
    struct FakeDm {
        closed: HashSet<i64>,
        sent: RefCell<Vec<(i64, String)>>,
    }

    impl DmSender for FakeDm {
        async fn send_keep_dm(&self, user_id: i64, text: &str) -> Result<(), String> {
            if self.closed.contains(&user_id) {
                return Err("Cannot send messages to this user".into());
            }
            self.sent.borrow_mut().push((user_id, text.to_string()));
            Ok(())
        }
    }

    fn guild(members: &[i64]) -> FakeGuild {
        FakeGuild {
            chunked: true,
            members: members.iter().copied().collect(),
        }
    }

    fn pass(
        db: &Mutex<Database>,
        g: &FakeGuild,
        dm: &FakeDm,
        refreshes: &Cell<usize>,
    ) -> HousekeepingResult {
        run(run_housekeeping(db, Some(g), dm, || async {
            refreshes.set(refreshes.get() + 1)
        }))
        .unwrap()
    }

    fn owners(db: &Mutex<Database>) -> HashSet<i64> {
        lock_db(db).owners().unwrap()
    }

    #[test]
    fn leavers_removed_stale_warned_expired_removed() {
        let db = db();
        let add = |o: i64, n: &str| {
            lock_db(&db)
                .upsert_build(o, n, "s", &[hh()], "", "")
                .unwrap()
        };
        add(1, "leaver build"); // owner 1 left the server
        let stale = add(2, "Old Build"); // owner 2: stale -> DM
        age(&db, stale, 25, "last_active");
        let expired = add(3, "Ignored"); // owner 3: warned 4 days ago -> removed
        age(&db, expired, 30, "last_active");
        lock_db(&db).mark_warned(&[expired]).unwrap();
        age(&db, expired, 4, "warned_at");
        add(4, "Active"); // owner 4: fine

        let g = guild(&[2, 3, 4]);
        let dm = FakeDm::default();
        let refreshes = Cell::new(0);
        let result = pass(&db, &g, &dm, &refreshes);

        assert_eq!(
            result,
            HousekeepingResult {
                left: 1,
                expired: 1,
                warned: 1
            }
        );
        assert_eq!(result.to_string(), "{'left': 1, 'expired': 1, 'warned': 1}");
        assert_eq!(owners(&db), HashSet::from([2, 4]));
        let sent = dm.sent.borrow().clone();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, 2);
        assert_eq!(
            sent[0].1,
            "Hi! Your build(s) **Old Build** on the PoE2 wanted-uniques list haven't been touched \
             in 21 days. Still playing? Click below to keep them \u{2014} otherwise they'll be \
             removed from the list in 3 days."
        );
        assert_eq!(refreshes.get(), 1);
        // running again doesn't DM twice
        pass(&db, &g, &dm, &refreshes);
        assert_eq!(dm.sent.borrow().len(), 1);
    }

    #[test]
    fn closed_dms_still_get_grace_period() {
        let db = db();
        let b = lock_db(&db)
            .upsert_build(2, "Old", "s", &[hh()], "", "")
            .unwrap();
        age(&db, b, 25, "last_active");
        let dm = FakeDm {
            closed: HashSet::from([2]),
            ..Default::default()
        };
        let refreshes = Cell::new(0);
        assert_eq!(pass(&db, &guild(&[2]), &dm, &refreshes).warned, 1);
        assert_eq!(owners(&db), HashSet::from([2])); // not removed yet
        assert_eq!(refreshes.get(), 0);
    }

    #[test]
    fn unchunked_guild_does_not_remove_leavers() {
        let db = db();
        lock_db(&db)
            .upsert_build(1, "a", "s", &[hh()], "", "")
            .unwrap();
        let g = FakeGuild {
            chunked: false,
            members: HashSet::new(),
        };
        let refreshes = Cell::new(0);
        assert_eq!(pass(&db, &g, &FakeDm::default(), &refreshes).left, 0);
        assert_eq!(owners(&db), HashSet::from([1]));
        // no guild at all: same
        let r = run(run_housekeeping(
            &db,
            None::<&FakeGuild>,
            &FakeDm::default(),
            || async {},
        ))
        .unwrap();
        assert_eq!(r.left, 0);
        assert!(!r.any());
    }

    #[test]
    fn keep_after_removal_is_honest() {
        let db = db();
        assert!(keep(&db, 2).unwrap().contains("already removed"));
    }

    #[test]
    fn keep_button_resets() {
        let db = db();
        let b = lock_db(&db)
            .upsert_build(2, "Old", "s", &[hh()], "", "")
            .unwrap();
        age(&db, b, 25, "last_active");
        lock_db(&db).mark_warned(&[b]).unwrap();
        let msg = keep(&db, 2).unwrap();
        assert!(lock_db(&db).stale_builds(21.0).unwrap().is_empty());
        assert!(lock_db(&db).expired_builds(0.0).unwrap().is_empty());
        assert!(msg.contains("stay on the list"));
        assert_eq!(msg, "Done \u{2014} your builds stay on the list. \u{1F44D}");
    }
}
