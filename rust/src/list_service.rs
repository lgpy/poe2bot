//! Owns the shared wanted-uniques message(s) and keeps them current.
//!
//! Discord is reached through the small [`ListChannel`] trait so the edit / repost / delete
//! logic can be tested with fakes; [`SerenityList`] is the real implementation.

use std::sync::{Arc, Mutex};

use serenity::all::{
    Cache, ChannelId, CreateAllowedMentions, CreateMessage, EditMessage, GuildId, Http, MessageId,
    UserId,
};

use crate::db::Database;
use crate::state::lock_db;
use crate::wanted::{aggregate, render_list};

pub const CHANNEL_KEY: &str = "list_channel_id";
pub const MESSAGES_KEY: &str = "list_message_ids";
/// Each list message stays under this many UTF-16 units.
pub const LIST_LIMIT: usize = 1900;

/// Website address shown under the list's header (set at startup when publishing is on).
static SITE_URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub fn set_site_url(url: String) {
    let _ = SITE_URL.set(url);
}

/// Put "Full list, builds and farms: <url>" right under the first line of the first message.
/// `<…>` stops Discord from adding a big link preview. Kept within Discord's 2000-unit limit.
pub fn with_site_link(mut chunks: Vec<String>, url: Option<&str>) -> Vec<String> {
    let (Some(url), Some(first)) = (url, chunks.first_mut()) else {
        return chunks;
    };
    let line = format!("Full list, builds and farms: <{url}>");
    let updated = match first.split_once('\n') {
        Some((head, rest)) => format!("{head}\n{line}\n{rest}"),
        None => format!("{first}\n{line}"),
    };
    if crate::text::units(&updated) <= 2000 {
        *first = updated;
    }
    chunks
}

/// A failed Discord call, classified the way the list (and icon) logic cares about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscordError {
    NotFound(String),
    Forbidden(String),
    Other(String),
}

impl DiscordError {
    pub fn text(&self) -> &str {
        match self {
            DiscordError::NotFound(t) | DiscordError::Forbidden(t) | DiscordError::Other(t) => t,
        }
    }
}

impl std::fmt::Display for DiscordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for DiscordError {}

/// Classify a serenity error: HTTP 404 -> NotFound, 403 -> Forbidden, anything else -> Other.
/// The text is Discord's error message when there is one.
pub fn classify(e: &serenity::Error) -> DiscordError {
    if let serenity::Error::Http(serenity::all::HttpError::UnsuccessfulRequest(r)) = e {
        let text = if r.error.message.is_empty() {
            e.to_string()
        } else {
            r.error.message.clone()
        };
        return match r.status_code.as_u16() {
            404 => DiscordError::NotFound(text),
            403 => DiscordError::Forbidden(text),
            _ => DiscordError::Other(text),
        };
    }
    DiscordError::Other(e.to_string())
}

/// What the list service needs from Discord.
#[allow(async_fn_in_trait)]
pub trait ListChannel {
    /// Make sure the channel exists and the bot can see it.
    async fn resolve(&self, channel_id: u64) -> Result<(), DiscordError>;
    /// The current text of one of our messages.
    async fn fetch_message(&self, channel_id: u64, message_id: u64)
    -> Result<String, DiscordError>;
    /// Post a message (no pings); returns its id.
    async fn send(&self, channel_id: u64, content: &str) -> Result<u64, DiscordError>;
    /// Replace a message's text (no pings).
    async fn edit(
        &self,
        channel_id: u64,
        message_id: u64,
        content: &str,
    ) -> Result<(), DiscordError>;
    async fn delete(&self, channel_id: u64, message_id: u64) -> Result<(), DiscordError>;
    /// A player's display name on the server, or "(left server)".
    fn name_of(&self, user_id: i64) -> String;
}

/// Parse the stored message ids (a JSON list of ints); bad data counts as none.
pub fn parse_ids(raw: Option<&str>) -> Vec<u64> {
    let raw = raw.unwrap_or("[]");
    match serde_json::from_str::<Vec<u64>>(raw) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!("Ignoring unreadable {MESSAGES_KEY} setting {raw:?}: {e}");
            Vec::new()
        }
    }
}

/// Same text Python's `json.dumps` writes for a list of ints: "[1, 2, 3]".
pub fn dump_ids(ids: &[u64]) -> String {
    let parts: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
    format!("[{}]", parts.join(", "))
}

#[derive(Debug)]
enum RefreshError {
    Discord(DiscordError),
    Db(rusqlite::Error),
}

impl From<DiscordError> for RefreshError {
    fn from(e: DiscordError) -> Self {
        RefreshError::Discord(e)
    }
}

impl From<rusqlite::Error> for RefreshError {
    fn from(e: rusqlite::Error) -> Self {
        RefreshError::Db(e)
    }
}

/// Keeps the wanted list current. Refreshes are serialized so two never interleave.
#[derive(Default)]
pub struct ListService {
    lock: tokio::sync::Mutex<()>,
}

impl ListService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ids of the messages that currently make up the list.
    pub fn message_ids(db: &Mutex<Database>) -> Result<Vec<u64>, rusqlite::Error> {
        let raw = lock_db(db).get_setting(MESSAGES_KEY)?;
        Ok(parse_ids(raw.as_deref()))
    }

    /// True if any of these message ids is part of the list (used by the delete events).
    pub fn owns_any(db: &Mutex<Database>, ids: &[u64]) -> bool {
        match Self::message_ids(db) {
            Ok(mine) => ids.iter().any(|i| mine.contains(i)),
            Err(e) => {
                tracing::error!("Couldn't read the list message ids: {e}");
                false
            }
        }
    }

    async fn channel(
        db: &Mutex<Database>,
        discord: &impl ListChannel,
    ) -> Result<Option<u64>, RefreshError> {
        let raw = lock_db(db).get_setting(CHANNEL_KEY)?;
        let Some(raw) = raw.filter(|r| !r.is_empty()) else {
            return Ok(None);
        };
        let Ok(id) = raw.trim().parse::<u64>() else {
            tracing::warn!("List channel {raw} is gone or not visible; run /setup channel again.");
            return Ok(None);
        };
        match discord.resolve(id).await {
            Ok(()) => Ok(Some(id)),
            Err(DiscordError::NotFound(_) | DiscordError::Forbidden(_)) => {
                tracing::warn!(
                    "List channel {raw} is gone or not visible; run /setup channel again."
                );
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Delete the current list messages (used when moving the list to a new channel).
    pub async fn clear_messages(&self, db: &Mutex<Database>, discord: &impl ListChannel) {
        let _guard = self.lock.lock().await;
        if let Err(e) = Self::clear_inner(db, discord).await {
            tracing::error!("Couldn't clear the list messages: {e:?}");
        }
    }

    async fn clear_inner(
        db: &Mutex<Database>,
        discord: &impl ListChannel,
    ) -> Result<(), RefreshError> {
        if let Some(cid) = Self::channel(db, discord).await? {
            for mid in Self::message_ids(db)? {
                let _ = discord.delete(cid, mid).await;
            }
        }
        lock_db(db).set_setting(MESSAGES_KEY, "[]")?;
        Ok(())
    }

    /// Move the list to another channel: delete the old messages, store the new channel, then
    /// post the list there. Everything happens under one hold of the refresh lock, so a refresh
    /// queued by the delete events only runs after the new channel is saved.
    pub async fn move_to(
        &self,
        db: &Mutex<Database>,
        discord: &impl ListChannel,
        new_channel_id: u64,
    ) {
        let _guard = self.lock.lock().await;
        if let Err(e) = Self::clear_inner(db, discord).await {
            tracing::error!("Couldn't clear the old list messages: {e:?}");
        }
        let saved = {
            let d = lock_db(db);
            d.set_setting(CHANNEL_KEY, &new_channel_id.to_string())
                .and_then(|()| d.set_setting(MESSAGES_KEY, "[]"))
        };
        if let Err(e) = saved {
            tracing::error!("Couldn't save the new list channel: {e}");
            return;
        }
        Self::report(Self::refresh_inner(db, discord).await);
    }

    /// Redraw the list: edit messages in place, post more if it grew, delete extras if it
    /// shrank. If one of our messages was deleted, remove the rest and repost in order.
    pub async fn refresh(&self, db: &Mutex<Database>, discord: &impl ListChannel) {
        let _guard = self.lock.lock().await;
        Self::report(Self::refresh_inner(db, discord).await);
    }

    fn report(result: Result<(), RefreshError>) {
        match result {
            Ok(()) => {}
            Err(RefreshError::Discord(DiscordError::Forbidden(_))) => tracing::warn!(
                "Missing permission to post/edit the list (needs Send Messages + Read Message History)."
            ),
            Err(RefreshError::Discord(e)) => {
                tracing::error!("Discord error while refreshing the list: {e}")
            }
            Err(RefreshError::Db(e)) => {
                tracing::error!("Database error while refreshing the list: {e}")
            }
        }
    }

    async fn refresh_inner(
        db: &Mutex<Database>,
        discord: &impl ListChannel,
    ) -> Result<(), RefreshError> {
        let Some(cid) = Self::channel(db, discord).await? else {
            return Ok(());
        };
        let needs = lock_db(db).remaining_needs()?;
        let name_of = |id: i64| discord.name_of(id);
        let chunks = with_site_link(
            render_list(&aggregate(&needs), &name_of, LIST_LIMIT),
            SITE_URL.get().map(String::as_str),
        );

        let mut msgs: Vec<(u64, String)> = Vec::new();
        let mut missing = false;
        for mid in Self::message_ids(db)? {
            match discord.fetch_message(cid, mid).await {
                Ok(content) => msgs.push((mid, content)),
                Err(DiscordError::NotFound(_)) => missing = true,
                Err(e) => return Err(e.into()),
            }
        }
        if missing {
            // One of our messages was deleted: remove every survivor and repost so order stays right.
            for (mid, _) in &msgs {
                let _ = discord.delete(cid, *mid).await;
            }
            msgs.clear();
        }

        let mut new_ids: Vec<u64> = Vec::new();
        for (i, chunk) in chunks.iter().enumerate() {
            if let Some((mid, content)) = msgs.get(i) {
                if content != chunk {
                    discord.edit(cid, *mid, chunk).await?;
                }
                new_ids.push(*mid);
            } else {
                new_ids.push(discord.send(cid, chunk).await?);
            }
        }
        lock_db(db).set_setting(MESSAGES_KEY, &dump_ids(&new_ids))?;
        for (mid, _) in msgs.iter().skip(chunks.len()) {
            let _ = discord.delete(cid, *mid).await;
        }
        Ok(())
    }
}

/// The real Discord side of the list, backed by serenity's HTTP client and cache.
#[derive(Clone)]
pub struct SerenityList {
    pub http: Arc<Http>,
    pub cache: Arc<Cache>,
    pub guild_id: u64,
}

impl SerenityList {
    pub fn new(ctx: &serenity::all::Context, guild_id: u64) -> Self {
        Self {
            http: ctx.http.clone(),
            cache: ctx.cache.clone(),
            guild_id,
        }
    }
}

fn not_found(what: &str) -> DiscordError {
    DiscordError::NotFound(format!("Unknown {what}"))
}

fn channel_id(id: u64) -> Result<ChannelId, DiscordError> {
    if id == 0 {
        Err(not_found("Channel"))
    } else {
        Ok(ChannelId::new(id))
    }
}

fn message_id(id: u64) -> Result<MessageId, DiscordError> {
    if id == 0 {
        Err(not_found("Message"))
    } else {
        Ok(MessageId::new(id))
    }
}

fn no_mentions() -> CreateAllowedMentions {
    CreateAllowedMentions::new()
}

impl ListChannel for SerenityList {
    async fn resolve(&self, channel_id_raw: u64) -> Result<(), DiscordError> {
        let cid = channel_id(channel_id_raw)?;
        let cached = self.guild_id != 0
            && self
                .cache
                .guild(GuildId::new(self.guild_id))
                .is_some_and(|g| {
                    g.channels.contains_key(&cid) || g.threads.iter().any(|t| t.id == cid)
                });
        if cached {
            return Ok(());
        }
        self.http
            .get_channel(cid)
            .await
            .map(|_| ())
            .map_err(|e| classify(&e))
    }

    async fn fetch_message(&self, cid: u64, mid: u64) -> Result<String, DiscordError> {
        let m = self
            .http
            .get_message(channel_id(cid)?, message_id(mid)?)
            .await
            .map_err(|e| classify(&e))?;
        Ok(m.content)
    }

    async fn send(&self, cid: u64, content: &str) -> Result<u64, DiscordError> {
        let m = channel_id(cid)?
            .send_message(
                &self.http,
                CreateMessage::new()
                    .content(content)
                    .allowed_mentions(no_mentions()),
            )
            .await
            .map_err(|e| classify(&e))?;
        Ok(m.id.get())
    }

    async fn edit(&self, cid: u64, mid: u64, content: &str) -> Result<(), DiscordError> {
        channel_id(cid)?
            .edit_message(
                &self.http,
                message_id(mid)?,
                EditMessage::new()
                    .content(content)
                    .allowed_mentions(no_mentions()),
            )
            .await
            .map(|_| ())
            .map_err(|e| classify(&e))
    }

    async fn delete(&self, cid: u64, mid: u64) -> Result<(), DiscordError> {
        self.http
            .delete_message(channel_id(cid)?, message_id(mid)?, None)
            .await
            .map_err(|e| classify(&e))
    }

    fn name_of(&self, user_id: i64) -> String {
        display_name(&self.cache, self.guild_id, user_id)
    }
}

/// A member's display name from the cache, or "(left server)".
pub fn display_name(cache: &Cache, guild_id: u64, user_id: i64) -> String {
    const LEFT: &str = "(left server)";
    if guild_id == 0 || user_id <= 0 {
        return LEFT.to_string();
    }
    let Some(guild) = cache.guild(GuildId::new(guild_id)) else {
        return LEFT.to_string();
    };
    guild
        .members
        .get(&UserId::new(user_id as u64))
        .map(|m| m.display_name().to_string())
        .unwrap_or_else(|| LEFT.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    #[test]
    fn site_link_goes_under_the_header() {
        let url = Some("https://fat-ark-board.pages.dev");
        let got = with_site_link(vec!["HEADER\n\nbody".into(), "more".into()], url);
        assert_eq!(
            got,
            [
                "HEADER\nFull list, builds and farms: <https://fat-ark-board.pages.dev>\n\nbody",
                "more"
            ]
        );
        // single-line list (nothing wanted)
        assert_eq!(
            with_site_link(vec!["Nothing wanted.".into()], url),
            ["Nothing wanted.\nFull list, builds and farms: <https://fat-ark-board.pages.dev>"]
        );
        // no website configured: unchanged
        assert_eq!(with_site_link(vec!["A\nB".into()], None), ["A\nB"]);
        // never pushes a message over Discord's limit
        let full = format!("H\n{}", "x".repeat(1990));
        assert_eq!(with_site_link(vec![full.clone()], url), [full]);
    }

    use crate::pob::UniqueNeed;

    /// In-memory channel: message id -> content.
    struct FakeChannel {
        messages: RefCell<BTreeMap<u64, String>>,
        next: RefCell<u64>,
        edits: RefCell<u32>,
        exists: bool,
        /// "send <channel>" / "delete <channel>/<message>" in call order.
        log: RefCell<Vec<String>>,
    }

    impl FakeChannel {
        fn new() -> Self {
            Self {
                messages: RefCell::new(BTreeMap::new()),
                next: RefCell::new(1000),
                edits: RefCell::new(0),
                exists: true,
                log: RefCell::new(Vec::new()),
            }
        }
        fn put(&self, mid: u64, content: &str) {
            self.messages.borrow_mut().insert(mid, content.to_string());
        }
        fn ids(&self) -> Vec<u64> {
            self.messages.borrow().keys().copied().collect()
        }
    }

    impl ListChannel for FakeChannel {
        async fn resolve(&self, _cid: u64) -> Result<(), DiscordError> {
            if self.exists {
                Ok(())
            } else {
                Err(not_found("Channel"))
            }
        }
        async fn fetch_message(&self, _cid: u64, mid: u64) -> Result<String, DiscordError> {
            self.messages
                .borrow()
                .get(&mid)
                .cloned()
                .ok_or_else(|| not_found("Message"))
        }
        async fn send(&self, cid: u64, content: &str) -> Result<u64, DiscordError> {
            self.log.borrow_mut().push(format!("send {cid}"));
            let mut n = self.next.borrow_mut();
            *n += 1;
            self.put(*n, content);
            Ok(*n)
        }
        async fn edit(&self, _cid: u64, mid: u64, content: &str) -> Result<(), DiscordError> {
            *self.edits.borrow_mut() += 1;
            self.put(mid, content);
            Ok(())
        }
        async fn delete(&self, cid: u64, mid: u64) -> Result<(), DiscordError> {
            self.log.borrow_mut().push(format!("delete {cid}/{mid}"));
            self.messages.borrow_mut().remove(&mid);
            Ok(())
        }
        fn name_of(&self, user_id: i64) -> String {
            format!("P{user_id}")
        }
    }

    fn run<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn db() -> Mutex<Database> {
        Mutex::new(Database::open(":memory:").unwrap())
    }

    fn stored_ids(db: &Mutex<Database>) -> Vec<u64> {
        ListService::message_ids(db).unwrap()
    }

    #[test]
    fn deleted_first_message_leaves_no_orphans() {
        let db = db();
        let ch = FakeChannel::new();
        for mid in [1, 2, 3] {
            ch.put(mid, &format!("old {mid}"));
        }
        {
            let d = lock_db(&db);
            d.set_setting(CHANNEL_KEY, "42").unwrap();
            d.set_setting(MESSAGES_KEY, "[1, 2, 3]").unwrap();
        }
        ch.messages.borrow_mut().remove(&1); // someone deleted the first list message

        run(ListService::new().refresh(&db, &ch));

        assert!(ch.messages.borrow().values().all(|c| !c.starts_with("old")));
        let mut stored = stored_ids(&db);
        stored.sort();
        assert_eq!(ch.ids(), stored);
    }

    #[test]
    fn no_channel_set_does_nothing() {
        let db = db();
        let ch = FakeChannel::new();
        run(ListService::new().refresh(&db, &ch));
        assert!(ch.ids().is_empty());
        assert_eq!(lock_db(&db).get_setting(MESSAGES_KEY).unwrap(), None);
    }

    #[test]
    fn missing_channel_is_skipped() {
        let db = db();
        let mut ch = FakeChannel::new();
        ch.exists = false;
        lock_db(&db).set_setting(CHANNEL_KEY, "42").unwrap();
        run(ListService::new().refresh(&db, &ch));
        assert!(ch.ids().is_empty());
    }

    #[test]
    fn posts_then_edits_in_place_and_only_when_changed() {
        let db = db();
        let ch = FakeChannel::new();
        lock_db(&db).set_setting(CHANNEL_KEY, "42").unwrap();
        let svc = ListService::new();
        run(svc.refresh(&db, &ch));
        assert_eq!(ch.ids(), vec![1001]);
        assert_eq!(
            lock_db(&db).get_setting(MESSAGES_KEY).unwrap().unwrap(),
            "[1001]"
        );
        run(svc.refresh(&db, &ch));
        assert_eq!(*ch.edits.borrow(), 0, "unchanged text is not re-sent");
        lock_db(&db)
            .upsert_build(
                5,
                "b",
                "s",
                &[UniqueNeed {
                    name: "Headhunter".into(),
                    base: "Heavy Belt".into(),
                    slot: "Belt".into(),
                    count: 1,
                }],
                "",
                "",
            )
            .unwrap();
        run(svc.refresh(&db, &ch));
        assert_eq!(*ch.edits.borrow(), 1);
        assert_eq!(ch.ids(), vec![1001]);
        let text = ch.messages.borrow()[&1001].clone();
        assert!(text.contains("Headhunter"), "{text}");
    }

    #[test]
    fn shrinking_list_deletes_extra_messages() {
        let db = db();
        let ch = FakeChannel::new();
        for mid in [1, 2, 3] {
            ch.put(mid, &format!("old {mid}"));
        }
        {
            let d = lock_db(&db);
            d.set_setting(CHANNEL_KEY, "42").unwrap();
            d.set_setting(MESSAGES_KEY, "[1, 2, 3]").unwrap();
        }
        run(ListService::new().refresh(&db, &ch));
        assert_eq!(ch.ids(), vec![1]);
        assert_eq!(stored_ids(&db), vec![1]);
        assert!(!ch.messages.borrow()[&1].starts_with("old"));
    }

    #[test]
    fn clear_messages_deletes_and_forgets() {
        let db = db();
        let ch = FakeChannel::new();
        ch.put(7, "x");
        ch.put(8, "y");
        {
            let d = lock_db(&db);
            d.set_setting(CHANNEL_KEY, "42").unwrap();
            d.set_setting(MESSAGES_KEY, "[7, 8]").unwrap();
        }
        assert!(ListService::owns_any(&db, &[3, 8]));
        assert!(!ListService::owns_any(&db, &[3]));
        run(ListService::new().clear_messages(&db, &ch));
        assert!(ch.ids().is_empty());
        assert_eq!(
            lock_db(&db).get_setting(MESSAGES_KEY).unwrap().unwrap(),
            "[]"
        );
        assert!(!ListService::owns_any(&db, &[8]));
    }

    #[test]
    fn move_to_clears_old_channel_then_posts_in_new_one() {
        let db = db();
        let ch = FakeChannel::new();
        ch.put(7, "x");
        ch.put(8, "y");
        {
            let d = lock_db(&db);
            d.set_setting(CHANNEL_KEY, "42").unwrap();
            d.set_setting(MESSAGES_KEY, "[7, 8]").unwrap();
        }
        let svc = ListService::new();
        run(svc.move_to(&db, &ch, 99));
        assert_eq!(
            *ch.log.borrow(),
            vec!["delete 42/7", "delete 42/8", "send 99"]
        );
        assert_eq!(
            lock_db(&db).get_setting(CHANNEL_KEY).unwrap().unwrap(),
            "99"
        );
        assert_eq!(stored_ids(&db), vec![1001]);
        assert_eq!(ch.ids(), vec![1001]);
        // A refresh queued by the delete events now redraws in the new channel, in place.
        run(svc.refresh(&db, &ch));
        assert_eq!(ch.log.borrow().len(), 3);
        assert_eq!(stored_ids(&db), vec![1001]);
    }

    #[test]
    fn move_to_with_no_previous_channel_just_posts() {
        let db = db();
        let ch = FakeChannel::new();
        run(ListService::new().move_to(&db, &ch, 5));
        assert_eq!(*ch.log.borrow(), vec!["send 5"]);
        assert_eq!(stored_ids(&db), vec![1001]);
    }

    #[test]
    fn ids_round_trip_like_python_json() {
        assert_eq!(dump_ids(&[]), "[]");
        assert_eq!(dump_ids(&[1, 22, 333]), "[1, 22, 333]");
        assert_eq!(parse_ids(Some("[1, 22,333]")), vec![1, 22, 333]);
        assert_eq!(parse_ids(None), Vec::<u64>::new());
        assert_eq!(parse_ids(Some("garbage")), Vec::<u64>::new());
    }
}
