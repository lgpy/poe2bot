//! Owns the shared wanted-uniques message(s) and keeps them current.
//!
//! Discord is reached through the small [`ListChannel`] trait so the edit / repost / delete
//! logic can be tested with fakes; [`SerenityList`] is the real implementation.

use std::sync::{Arc, Mutex};

use serenity::all::{
    Cache, ChannelId, Colour, CreateAllowedMentions, CreateEmbed, CreateMessage, EditMessage,
    GuildId, Http, MessageId, UserId,
};
use sha2::{Digest, Sha256};

use crate::db::Database;
use crate::state::lock_db;
use crate::wanted::{ListEmbed, ListMessage, aggregate, render_cards};

pub const CHANNEL_KEY: &str = "list_channel_id";
pub const MESSAGES_KEY: &str = "list_message_ids";
/// Fingerprint of the last list drawn (without its "Updated" time).
pub const HASH_KEY: &str = "list_render_hash";
/// Unix time the list content last changed; shown as "Updated <t:..:R>".
pub const CHANGED_AT_KEY: &str = "list_changed_at";

/// Website the list's logo thumbnail comes from (set at startup when publishing is on).
static SITE_URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub fn set_site_url(url: String) {
    let _ = SITE_URL.set(url);
}

/// Hash of the rendered messages; equal fingerprints mean nothing to redraw.
pub fn fingerprint(messages: &[ListMessage]) -> String {
    let mut h = Sha256::new();
    for m in messages {
        h.update(b"\x1emessage\x1f");
        h.update(m.content.as_bytes());
        for e in &m.embeds {
            let (r, g, b) = e.colour;
            h.update([0x1e, r, g, b]);
            for part in [&e.title, &e.url, &e.description, &e.thumbnail] {
                h.update(b"\x1f");
                h.update(part.as_bytes());
            }
            for f in &e.fields {
                h.update(if f.inline { b"\x1dI" } else { b"\x1dB" });
                h.update(f.name.as_bytes());
                h.update(b"\x1f");
                h.update(f.value.as_bytes());
            }
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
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
    /// Check one of our messages still exists (NotFound if it was deleted).
    async fn fetch_message(&self, channel_id: u64, message_id: u64) -> Result<(), DiscordError>;
    /// Post a message (no pings); returns its id.
    async fn send(&self, channel_id: u64, message: &ListMessage) -> Result<u64, DiscordError>;
    /// Replace a message's text and embeds (no pings).
    async fn edit(
        &self,
        channel_id: u64,
        message_id: u64,
        message: &ListMessage,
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

/// Current unix time in seconds.
pub type Clock = Box<dyn Fn() -> i64 + Send + Sync>;

/// Keeps the wanted list current. Refreshes are serialized so two never interleave.
pub struct ListService {
    lock: tokio::sync::Mutex<()>,
    clock: Clock,
}

impl Default for ListService {
    fn default() -> Self {
        Self::with_clock(Box::new(|| chrono::Utc::now().timestamp()))
    }
}

impl ListService {
    pub fn new() -> Self {
        Self::default()
    }

    /// A service that reads the time from `clock` (tests).
    pub fn with_clock(clock: Clock) -> Self {
        Self {
            lock: tokio::sync::Mutex::new(()),
            clock,
        }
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
        Self::report(Self::refresh_inner(db, discord, (self.clock)()).await);
    }

    /// Redraw the list: edit messages in place, post more if it grew, delete extras if it
    /// shrank. If one of our messages was deleted, remove the rest and repost in order.
    /// Nothing is sent when the rendered list is the same as last time.
    pub async fn refresh(&self, db: &Mutex<Database>, discord: &impl ListChannel) {
        let _guard = self.lock.lock().await;
        Self::report(Self::refresh_inner(db, discord, (self.clock)()).await);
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
        now: i64,
    ) -> Result<(), RefreshError> {
        let Some(cid) = Self::channel(db, discord).await? else {
            return Ok(());
        };
        let needs = lock_db(db).remaining_needs()?;
        let lines = aggregate(&needs);
        let name_of = |id: i64| discord.name_of(id);
        let site = SITE_URL.get().map(String::as_str);
        // The fingerprint leaves the "Updated" time out (fixed at 0) so only real changes count.
        let fp = fingerprint(&render_cards(&lines, &name_of, site, 0));
        let (stored_fp, stored_at) = {
            let d = lock_db(db);
            (d.get_setting(HASH_KEY)?, d.get_setting(CHANGED_AT_KEY)?)
        };
        let changed = stored_fp.as_deref() != Some(fp.as_str());
        let changed_at = match stored_at.and_then(|s| s.trim().parse::<i64>().ok()) {
            Some(t) if !changed => t,
            _ => now,
        };
        let messages = render_cards(&lines, &name_of, site, changed_at);

        let mut msgs: Vec<u64> = Vec::new();
        let mut missing = false;
        for mid in Self::message_ids(db)? {
            match discord.fetch_message(cid, mid).await {
                Ok(()) => msgs.push(mid),
                Err(DiscordError::NotFound(_)) => missing = true,
                Err(e) => return Err(e.into()),
            }
        }
        if missing {
            // One of our messages was deleted: remove every survivor and repost so order stays right.
            for mid in &msgs {
                let _ = discord.delete(cid, *mid).await;
            }
            msgs.clear();
        }
        if !changed && !missing && msgs.len() == messages.len() {
            return Ok(());
        }

        let mut new_ids: Vec<u64> = Vec::new();
        for (i, message) in messages.iter().enumerate() {
            if let Some(mid) = msgs.get(i) {
                discord.edit(cid, *mid, message).await?;
                new_ids.push(*mid);
            } else {
                new_ids.push(discord.send(cid, message).await?);
            }
        }
        lock_db(db).set_setting(MESSAGES_KEY, &dump_ids(&new_ids))?;
        for mid in msgs.iter().skip(messages.len()) {
            let _ = discord.delete(cid, *mid).await;
        }
        let d = lock_db(db);
        d.set_setting(HASH_KEY, &fp)?;
        d.set_setting(CHANGED_AT_KEY, &changed_at.to_string())?;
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

fn create_embed(e: &ListEmbed) -> CreateEmbed {
    let (r, g, b) = e.colour;
    let mut out = CreateEmbed::new()
        .title(&e.title)
        .colour(Colour::from_rgb(r, g, b));
    if !e.url.is_empty() {
        out = out.url(&e.url);
    }
    if !e.thumbnail.is_empty() {
        out = out.thumbnail(&e.thumbnail);
    }
    if !e.description.is_empty() {
        out = out.description(&e.description);
    }
    for f in &e.fields {
        out = out.field(&f.name, &f.value, f.inline);
    }
    out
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

    async fn fetch_message(&self, cid: u64, mid: u64) -> Result<(), DiscordError> {
        self.http
            .get_message(channel_id(cid)?, message_id(mid)?)
            .await
            .map(|_| ())
            .map_err(|e| classify(&e))
    }

    async fn send(&self, cid: u64, message: &ListMessage) -> Result<u64, DiscordError> {
        let mut create = CreateMessage::new()
            .embeds(message.embeds.iter().map(create_embed).collect())
            .allowed_mentions(no_mentions());
        if !message.content.is_empty() {
            create = create.content(&message.content);
        }
        let m = channel_id(cid)?
            .send_message(&self.http, create)
            .await
            .map_err(|e| classify(&e))?;
        Ok(m.id.get())
    }

    async fn edit(&self, cid: u64, mid: u64, message: &ListMessage) -> Result<(), DiscordError> {
        // Setting the content (even to "") clears the text of an old text-only list message.
        channel_id(cid)?
            .edit_message(
                &self.http,
                message_id(mid)?,
                EditMessage::new()
                    .content(&message.content)
                    .embeds(message.embeds.iter().map(create_embed).collect())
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

/// A member's Discord username (not their server nickname), or None if they aren't in the cache.
pub fn username(cache: &Cache, guild_id: u64, user_id: i64) -> Option<String> {
    if guild_id == 0 || user_id <= 0 {
        return None;
    }
    let guild = cache.guild(GuildId::new(guild_id))?;
    let member = guild.members.get(&UserId::new(user_id as u64))?;
    Some(member.user.name.clone())
}

/// A member's server picture (else their account picture, else Discord's default one) as a
/// small PNG, or None if they aren't in the cache. The URL holds their Discord id, so it must
/// never be published.
pub fn avatar_url(cache: &Cache, guild_id: u64, user_id: i64) -> Option<String> {
    if guild_id == 0 || user_id <= 0 {
        return None;
    }
    let guild = cache.guild(GuildId::new(guild_id))?;
    let member = guild.members.get(&UserId::new(user_id as u64))?;
    Some(small_png(&member.face()))
}

/// The same Discord picture as a 128 px PNG (serenity hands out 1024 px WebP).
fn small_png(url: &str) -> String {
    let path = url.split('?').next().unwrap_or(url);
    let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
    format!("{stem}.png?size=128")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatars_are_asked_for_as_small_pngs() {
        assert_eq!(
            small_png("https://cdn.discordapp.com/avatars/1/a_f0.webp?size=1024"),
            "https://cdn.discordapp.com/avatars/1/a_f0.png?size=128"
        );
        assert_eq!(
            small_png("https://cdn.discordapp.com/embed/avatars/3.png"),
            "https://cdn.discordapp.com/embed/avatars/3.png?size=128"
        );
    }
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use std::sync::atomic::{AtomicI64, Ordering};

    use crate::pob::UniqueNeed;

    const T1: i64 = 1795300000;
    const T2: i64 = 1795400000;

    #[test]
    fn fingerprint_tracks_content() {
        let a = vec![ListMessage {
            content: String::new(),
            embeds: vec![ListEmbed {
                title: "A".into(),
                ..Default::default()
            }],
        }];
        let mut b = a.clone();
        assert_eq!(fingerprint(&a), fingerprint(&b));
        b[0].embeds[0].url = "https://site.example".into();
        assert_ne!(fingerprint(&a), fingerprint(&b));
        let mut c = a.clone();
        c[0].embeds[0].thumbnail = "https://site.example/img/site/logo.png".into();
        assert_ne!(fingerprint(&a), fingerprint(&c));
        assert_eq!(fingerprint(&a).len(), 64);
    }

    /// In-memory channel: message id -> message.
    struct FakeChannel {
        messages: RefCell<BTreeMap<u64, ListMessage>>,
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
        /// An old-style text-only list message.
        fn put(&self, mid: u64, content: &str) {
            self.messages.borrow_mut().insert(
                mid,
                ListMessage {
                    content: content.to_string(),
                    embeds: Vec::new(),
                },
            );
        }
        fn ids(&self) -> Vec<u64> {
            self.messages.borrow().keys().copied().collect()
        }
        fn get(&self, mid: u64) -> ListMessage {
            self.messages.borrow()[&mid].clone()
        }
        /// Every message is in the card format.
        fn all_cards(&self) -> bool {
            self.messages
                .borrow()
                .values()
                .all(|m| m.content.is_empty() && !m.embeds.is_empty())
        }
        fn sends(&self) -> usize {
            self.log
                .borrow()
                .iter()
                .filter(|l| l.starts_with("send"))
                .count()
        }
    }

    /// All the text of a message's embeds.
    fn text_of(m: &ListMessage) -> String {
        m.embeds
            .iter()
            .map(|e| {
                let fields: Vec<String> = e
                    .fields
                    .iter()
                    .map(|f| format!("{}\n{}", f.name, f.value))
                    .collect();
                format!("{}\n{}\n{}", e.title, e.description, fields.join("\n"))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn clock(at: &Arc<AtomicI64>) -> ListService {
        let at = at.clone();
        ListService::with_clock(Box::new(move || at.load(Ordering::SeqCst)))
    }

    fn add_build(db: &Mutex<Database>, owner: i64, names: &[String]) {
        let uniques: Vec<UniqueNeed> = names
            .iter()
            .map(|n| UniqueNeed {
                name: n.clone(),
                base: "Gold Ring".into(),
                slot: "Ring".into(),
                count: 1,
            })
            .collect();
        lock_db(db)
            .upsert_build(owner, "b", "s", &uniques, "", "")
            .unwrap();
    }

    impl ListChannel for FakeChannel {
        async fn resolve(&self, _cid: u64) -> Result<(), DiscordError> {
            if self.exists {
                Ok(())
            } else {
                Err(not_found("Channel"))
            }
        }
        async fn fetch_message(&self, _cid: u64, mid: u64) -> Result<(), DiscordError> {
            if self.messages.borrow().contains_key(&mid) {
                Ok(())
            } else {
                Err(not_found("Message"))
            }
        }
        async fn send(&self, cid: u64, message: &ListMessage) -> Result<u64, DiscordError> {
            self.log.borrow_mut().push(format!("send {cid}"));
            let mut n = self.next.borrow_mut();
            *n += 1;
            self.messages.borrow_mut().insert(*n, message.clone());
            Ok(*n)
        }
        async fn edit(
            &self,
            _cid: u64,
            mid: u64,
            message: &ListMessage,
        ) -> Result<(), DiscordError> {
            *self.edits.borrow_mut() += 1;
            self.messages.borrow_mut().insert(mid, message.clone());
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

        assert!(ch.all_cards());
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
        let text = text_of(&ch.get(1001));
        assert!(text.contains("Headhunter"), "{text}");
    }

    #[test]
    fn converts_old_text_message_into_cards() {
        let db = db();
        let ch = FakeChannel::new();
        ch.put(1, "**WANTED UNIQUES** \u{2014} nothing wanted right now.");
        {
            let d = lock_db(&db);
            d.set_setting(CHANNEL_KEY, "42").unwrap();
            d.set_setting(MESSAGES_KEY, "[1]").unwrap();
        }
        let at = Arc::new(AtomicI64::new(T1));
        run(clock(&at).refresh(&db, &ch));
        assert_eq!(*ch.edits.borrow(), 1);
        assert_eq!(ch.sends(), 0);
        assert_eq!(ch.ids(), vec![1]);
        let m = ch.get(1);
        assert!(m.content.is_empty());
        assert_eq!(m.embeds.len(), 1);
        assert_eq!(m.embeds[0].title, "WISHLIST");
        assert!(
            m.embeds[0]
                .description
                .ends_with("\nUpdated <t:1795300000:R>")
        );
        let d = lock_db(&db);
        assert_eq!(
            d.get_setting(CHANGED_AT_KEY).unwrap().unwrap(),
            "1795300000"
        );
        assert_eq!(d.get_setting(HASH_KEY).unwrap().unwrap().len(), 64);
    }

    #[test]
    fn no_edit_when_unchanged_even_if_time_passed() {
        let db = db();
        let ch = FakeChannel::new();
        lock_db(&db).set_setting(CHANNEL_KEY, "42").unwrap();
        add_build(&db, 5, &["Headhunter".to_string()]);
        let at = Arc::new(AtomicI64::new(T1));
        let svc = clock(&at);
        run(svc.refresh(&db, &ch));
        at.store(T2, Ordering::SeqCst);
        run(svc.refresh(&db, &ch));
        assert_eq!(*ch.edits.borrow(), 0);
        assert_eq!(ch.sends(), 1);
        assert!(text_of(&ch.get(1001)).contains("<t:1795300000:R>"));
        assert_eq!(
            lock_db(&db).get_setting(CHANGED_AT_KEY).unwrap().unwrap(),
            "1795300000"
        );
    }

    #[test]
    fn edit_when_changed_carries_the_new_time() {
        let db = db();
        let ch = FakeChannel::new();
        lock_db(&db).set_setting(CHANNEL_KEY, "42").unwrap();
        let at = Arc::new(AtomicI64::new(T1));
        let svc = clock(&at);
        run(svc.refresh(&db, &ch));
        at.store(T2, Ordering::SeqCst);
        add_build(&db, 5, &["Headhunter".to_string()]);
        run(svc.refresh(&db, &ch));
        assert_eq!(*ch.edits.borrow(), 1);
        let text = text_of(&ch.get(1001));
        assert!(
            text.contains("Headhunter") && text.contains("<t:1795400000:R>"),
            "{text}"
        );
        assert_eq!(
            lock_db(&db).get_setting(CHANGED_AT_KEY).unwrap().unwrap(),
            "1795400000"
        );
    }

    #[test]
    fn big_list_splits_into_several_messages() {
        let db = db();
        let ch = FakeChannel::new();
        lock_db(&db).set_setting(CHANNEL_KEY, "42").unwrap();
        let names: Vec<String> = (0..300)
            .map(|i| format!("Unique Number {i:03} {}", "W".repeat(70)))
            .collect();
        add_build(&db, 5, &names);
        let at = Arc::new(AtomicI64::new(T1));
        let svc = clock(&at);
        run(svc.refresh(&db, &ch));
        let ids = stored_ids(&db);
        assert!(ids.len() > 1, "{ids:?}");
        assert_eq!(ch.ids(), ids);
        assert!(ch.all_cards());
        let mut all = String::new();
        for mid in &ids {
            let m = ch.get(*mid);
            assert!(m.embeds.len() <= crate::wanted::EMBEDS_PER_MESSAGE);
            assert!(m.embed_units() <= crate::wanted::MESSAGE_TOTAL_MAX);
            all.push_str(&text_of(&m));
        }
        for n in &names {
            assert!(all.contains(n.as_str()), "{n}");
        }
        // unchanged: nothing sent
        at.store(T2, Ordering::SeqCst);
        run(svc.refresh(&db, &ch));
        assert_eq!((*ch.edits.borrow(), ch.sends()), (0, ids.len()));
        // a deleted part makes the whole list repost in order, keeping its time
        ch.messages.borrow_mut().remove(&ids[1]);
        run(svc.refresh(&db, &ch));
        let again = stored_ids(&db);
        assert_eq!(again.len(), ids.len());
        assert!(again.iter().all(|m| !ids.contains(m)));
        assert_eq!(ch.ids(), again);
        assert!(text_of(&ch.get(again[0])).contains("<t:1795300000:R>"));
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
        assert!(ch.all_cards());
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
