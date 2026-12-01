//! Item showcase: paste an item in the showcase channel (set with /setup showcase), or use
//! /showcase add; /showcase remove takes one down. Each becomes a card in Discord and an
//! entry on the website.
//!
//! Non-ASCII characters are written as escapes: \u{b7} middle dot.

use std::sync::Mutex;

use poise::CreateReply;
use poise::serenity_prelude as serenity;
use serenity::{ChannelId, CreateAllowedMentions, CreateAttachment, MessageId};

use crate::card_image;
use crate::commands::{
    MAX_CHOICES, MAX_LABEL, Reply, author_id, autocomplete, card_embed, clip, contains_ci,
    is_admin, name_fn, send,
};
use crate::db::{Database, Showcase};
use crate::showcase::{self, MAX_NOTE, MAX_TEXT, Source};
use crate::state::{Context, Error, lock_db};

#[derive(Debug, poise::Modal)]
#[name = "Showcase an item"]
struct ShowcaseModal {
    #[name = "Item text (Ctrl+C or Ctrl+Alt+C in game)"]
    #[placeholder = "Hover the item in game, press Ctrl+C, then paste it here"]
    #[paragraph]
    #[max_length = 4000]
    item: String,
    #[name = "Note (optional)"]
    #[placeholder = "6 Exalts in, got lucky"]
    #[max_length = 200]
    note: Option<String>,
}

/// Show off a crafted or dropped item
#[poise::command(slash_command, rename = "showcase", subcommands("add", "remove"))]
pub async fn showcase(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// Paste an item from the game and post it here and on the website
#[poise::command(slash_command, rename = "add")]
pub async fn add(
    ctx: Context<'_>,
    #[description = "Did you craft it or did it drop?"] how: Source,
) -> Result<(), Error> {
    let poise::Context::Application(actx) = ctx else {
        return Ok(());
    };
    let Some(form) = poise::execute_modal::<_, _, ShowcaseModal>(actx, None, None).await? else {
        return Ok(()); // closed or timed out
    };
    let text = clip(form.item.trim(), MAX_TEXT);
    let note = clip(form.note.as_deref().unwrap_or("").trim(), MAX_NOTE);
    let item = match showcase::parse(&text) {
        Ok(i) => i,
        Err(e) => return send(ctx, Reply::private(e.to_string())).await,
    };
    let picture = showcase::find_picture(&ctx.data().db(), &item).unwrap_or_default();
    let uid = author_id(ctx);
    let id = lock_db(&ctx.data().db).add_showcase(uid, &text, how.as_str(), &note, &picture)?;
    let poster = showcase::Poster {
        name: name_fn(ctx)(uid),
        build: main_build(&ctx.data().db, uid),
        avatar: Some(ctx.author().face()),
    };
    let site_url = ctx.data().publisher.as_ref().map(|p| p.url());
    let card = showcase::card(
        &item,
        &poster,
        &note,
        (!picture.is_empty()).then(|| picture.clone()),
        site_url.as_deref(),
    );
    let lead = showcase::lead(&poster.name, how, &item);
    let picture = card_image::render(ctx.data(), id, &poster.name).await;
    let posted = match picture {
        // The form has been answered already, so the card goes out as a follow-up.
        Some(png) => Some(
            ctx.http()
                .create_followup_message(
                    &actx.interaction.token,
                    &boxed_post(&with_site_link(lead, &card.url), card.colour),
                    vec![CreateAttachment::bytes(png, CARD_FILE)],
                )
                .await?,
        ),
        None => {
            // Plain names only and no allowed mentions: the bot never pings anyone.
            let msg = CreateReply::default()
                .allowed_mentions(CreateAllowedMentions::new())
                .content(lead)
                .embed(card_embed(&card));
            let handle = ctx.send(msg).await?;
            match handle.message().await {
                Ok(m) => Some(m.into_owned()),
                Err(e) => {
                    tracing::debug!("Showcase {id}: couldn't read the posted message: {e}");
                    None
                }
            }
        }
    };
    if let Some(m) = posted {
        lock_db(&ctx.data().db).set_showcase_message(id, m.channel_id.get(), m.id.get())?;
    }
    Ok(())
}

/// File name of the card picture attached to a showcase or found post.
const CARD_FILE: &str = "card.png";

/// A post holding `text` and the card picture in one bordered box, with `colour` down its side.
/// serenity can't build these ("components V2"), so the request is written out by hand.
fn boxed_post(text: &str, (r, g, b): (u8, u8, u8)) -> serde_json::Value {
    const IS_COMPONENTS_V2: u32 = 1 << 15;
    const TEXT: u8 = 10;
    const MEDIA_GALLERY: u8 = 12;
    const CONTAINER: u8 = 17;
    serde_json::json!({
        "flags": IS_COMPONENTS_V2,
        // Plain names only and no allowed mentions: the bot never pings anyone.
        "allowed_mentions": CreateAllowedMentions::new(),
        "components": [{
            "type": CONTAINER,
            "accent_color": u32::from_be_bytes([0, r, g, b]),
            "components": [
                { "type": TEXT, "content": text },
                {
                    "type": MEDIA_GALLERY,
                    "items": [{ "media": { "url": format!("attachment://{CARD_FILE}") } }],
                },
            ],
        }],
    })
}

/// A picture can't be clicked through to the website the way a text card's title can, so the
/// link goes under the line above it. The angle brackets stop Discord adding a preview.
fn with_site_link(lead: String, url: &str) -> String {
    if url.is_empty() {
        lead
    } else {
        format!("{lead}\n[View on the website](<{url}>)")
    }
}

/// Settings key of the channel where pasted items become showcases.
pub const CHANNEL_KEY: &str = "showcase_channel_id";
/// How long the bot's "couldn't read that" reply stays in the showcase channel.
const ERROR_REPLY_SECONDS: u64 = 30;

/// Settings key of the channel where pasted uniques are logged as found.
pub const FOUND_CHANNEL_KEY: &str = "found_channel_id";

/// A channel id from the settings, if set.
fn channel_setting(db: &Mutex<Database>, key: &str) -> Option<u64> {
    lock_db(db)
        .get_setting(key)
        .ok()
        .flatten()
        .and_then(|v| v.trim().parse().ok())
        .filter(|id| *id != 0)
}

/// The showcase channel, if one is set.
pub fn showcase_channel(db: &Mutex<Database>) -> Option<u64> {
    channel_setting(db, CHANNEL_KEY)
}

/// The found-uniques channel, if one is set.
pub fn found_channel(db: &Mutex<Database>) -> Option<u64> {
    channel_setting(db, FOUND_CHANNEL_KEY)
}

/// Name of the showcase channel the bot creates when none is set.
pub const CHANNEL_NAME: &str = "showcase";
/// Name of the found-uniques channel the bot creates when none is set.
pub const FOUND_CHANNEL_NAME: &str = "found-uniques";

const SHOWCASE_TOPIC: &str = "Paste an item from the game (hover it, press Ctrl+C) to show it \
                              off. Add a note before or after it. It also appears on the website.";
const FOUND_TOPIC: &str = "Found a unique? Hover it in game, press Ctrl+C and paste it here. It \
                           goes on the website's Recently found list, comes off your wishlist, \
                           and the post shows who else has it on their wishlist.";

/// Make sure the showcase and found-uniques channels exist (see [`ensure_one`]).
pub async fn ensure_channel(ctx: &serenity::Context, data: &crate::state::Data) {
    ensure_one(ctx, data, CHANNEL_KEY, CHANNEL_NAME, SHOWCASE_TOPIC).await;
    ensure_one(
        ctx,
        data,
        FOUND_CHANNEL_KEY,
        FOUND_CHANNEL_NAME,
        FOUND_TOPIC,
    )
    .await;
}

/// Keep the channel saved under `key` if it still exists, else use a text channel called
/// `name`, else create one (needs Manage Channels).
async fn ensure_one(
    ctx: &serenity::Context,
    data: &crate::state::Data,
    key: &str,
    name: &str,
    topic: &str,
) {
    let guild = serenity::GuildId::new(data.guild_id);
    let channels = match guild.channels(&ctx.http).await {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("Couldn't list channels to find #{name}: {e}");
            return;
        }
    };
    if let Some(id) = channel_setting(&data.db, key)
        && channels.contains_key(&ChannelId::new(id))
    {
        return;
    }
    let existing = channels
        .values()
        .find(|c| c.kind == serenity::ChannelType::Text && c.name == name)
        .map(|c| c.id);
    let id = match existing {
        Some(id) => id,
        None => match guild
            .create_channel(
                &ctx.http,
                serenity::CreateChannel::new(name)
                    .kind(serenity::ChannelType::Text)
                    .topic(topic),
            )
            .await
        {
            Ok(c) => {
                tracing::info!("Created #{name}");
                c.id
            }
            Err(e) => {
                tracing::warn!("Couldn't create #{name} (needs Manage Channels): {e}");
                return;
            }
        },
    };
    if let Err(e) = lock_db(&data.db).set_setting(key, &id.get().to_string()) {
        tracing::warn!("Couldn't save the #{name} channel: {e}");
    }
}

/// What logging a pasted unique did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundPaste {
    /// The unique's name as the wishlist spells it (else as pasted).
    pub name: String,
    /// It was on the finder's own wishlist and is now marked found there.
    pub own: bool,
    /// How many the finder still needs after this (0 when not on their list).
    pub left: u32,
    /// Other players who still have it on their wishlist, named in the post (not pinged).
    pub wanters: Vec<i64>,
    /// The finder already logged this unique a moment ago (e.g. pasted it in the other
    /// channel too), so nothing was logged again.
    pub repeat: bool,
}

/// A second paste of the same unique by the same player within this many minutes counts once.
pub const REPEAT_MINUTES: i64 = 15;

/// Log a unique the player found: mark it off their own wishlist like /found when it's on it,
/// otherwise record it for Recently found only. Either way it shows in Recently found once.
pub fn log_found_paste(db: &Mutex<Database>, uid: i64, unique: &str) -> Result<FoundPaste, Error> {
    let db = lock_db(db);
    let key = unique.trim().to_lowercase();
    let needs = db.remaining_needs()?;
    let mine = needs
        .iter()
        .find(|n| n.owner_id == uid && n.name.to_lowercase() == key);
    let mut wanters: Vec<i64> = needs
        .iter()
        .filter(|n| n.owner_id != uid && n.name.to_lowercase() == key)
        .map(|n| n.owner_id)
        .collect();
    wanters.sort_unstable();
    wanters.dedup();
    if db.found_recently(uid, unique, REPEAT_MINUTES)? {
        let name = mine
            .map(|n| n.name.clone())
            .unwrap_or_else(|| unique.trim().to_string());
        return Ok(FoundPaste {
            name,
            own: false,
            left: 0,
            wanters,
            repeat: true,
        });
    }
    let (name, own, left) = match mine {
        Some(n) => {
            let name = n.name.clone();
            db.mark_found(uid, &name, crate::db::FoundSource::Manual, 1)?;
            db.touch_owner(uid)?;
            let left = n.remaining.saturating_sub(1);
            (name, true, left)
        }
        None => {
            db.add_drop(uid, unique)?;
            (unique.trim().to_string(), false, 0)
        }
    };
    Ok(FoundPaste {
        name,
        own,
        left,
        wanters,
        repeat: false,
    })
}

/// The line posted above the found card. Players are written as plain names, never as
/// mentions, so the bot can't ping anyone.
pub fn found_lead(finder: &str, f: &FoundPaste, name_of: &dyn Fn(i64) -> String) -> String {
    format!(
        "**{}** found **{}**.{}",
        plain(finder),
        f.name.replace(['*', '@', '<', '>'], ""),
        found_suffix(f, name_of)
    )
}

/// A display name with Markdown and mention characters taken out.
fn plain(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '*' | '_' | '`' | '@' | '<' | '>' | '~' | '|'))
        .collect()
}

/// " Off their wishlist. Also on the wishlist of Lar Ping." (empty when neither applies).
pub fn found_suffix(f: &FoundPaste, name_of: &dyn Fn(i64) -> String) -> String {
    let mut s = String::new();
    if f.own {
        s.push_str(if f.left > 0 {
            " Marked found on their wishlist."
        } else {
            " Off their wishlist."
        });
    }
    if !f.wanters.is_empty() {
        let who: Vec<String> = f.wanters.iter().map(|w| plain(&name_of(*w))).collect();
        s.push_str(&format!(" Also on the wishlist of {}.", who.join(", ")));
    }
    s
}

/// Reply in the channel with why a paste couldn't be used, and remove the reply after a while.
async fn complain(
    ctx: &serenity::Context,
    msg: &serenity::Message,
    text: &str,
) -> Result<(), Error> {
    let reply = msg
        .channel_id
        .send_message(
            &ctx.http,
            serenity::CreateMessage::new()
                .content(text)
                .allowed_mentions(CreateAllowedMentions::new().replied_user(false))
                .reference_message(msg),
        )
        .await?;
    let http = ctx.http.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(ERROR_REPLY_SECONDS)).await;
        let _ = reply.delete(&http).await;
    });
    Ok(())
}

/// A unique pasted in the found-uniques channel: log it, post a card, tell the wanters.
async fn on_found_message(
    ctx: &serenity::Context,
    data: &crate::state::Data,
    msg: &serenity::Message,
    text: String,
    note: String,
) -> Result<(), Error> {
    let item = match showcase::parse(&text) {
        Ok(i) => i,
        Err(e) => return complain(ctx, msg, &e.to_string()).await,
    };
    if item.rarity != showcase::Rarity::Unique {
        return complain(
            ctx,
            msg,
            "Only uniques go here. To show off another item, paste it in the showcase channel.",
        )
        .await;
    }
    let uid = msg.author.id.get() as i64;
    let found = log_found_paste(&data.db, uid, &item.name)?;
    let picture = showcase::find_picture(&data.db(), &item).unwrap_or_default();
    let poster = showcase::Poster {
        name: data.name_of(ctx, uid),
        build: main_build(&data.db, uid),
        avatar: Some(msg.author.face()),
    };
    let site_url = data.publisher.as_ref().map(|p| p.url());
    let mut card = showcase::card(
        &item,
        &poster,
        &note,
        (!picture.is_empty()).then(|| picture.clone()),
        site_url.as_deref(),
    );
    card.footer = "Found uniques \u{b7} shown in Recently found on the website".into();
    card.url = site_url
        .map(|u| format!("{}/#wanted", u.trim_end_matches('/')))
        .unwrap_or_default();
    let name_of = |id: i64| data.name_of(ctx, id);
    let lead = found_lead(&poster.name, &found, &name_of);
    // Drawn from the paste alone: a found unique isn't added to the showcase.
    let entry = Showcase {
        id: 0,
        owner_id: uid,
        item_text: text,
        source: String::new(),
        note,
        image_url: picture,
        channel_id: 0,
        message_id: 0,
        posted_at: chrono::Utc::now().to_rfc3339(),
    };
    match card_image::render_found(data, entry, &poster.name).await {
        Some(png) => {
            ctx.http
                .send_message(
                    msg.channel_id,
                    vec![CreateAttachment::bytes(png, CARD_FILE)],
                    &boxed_post(&with_site_link(lead, &card.url), card.colour),
                )
                .await?;
        }
        None => {
            // Plain names only and no allowed mentions: the bot never pings anyone.
            let reply = serenity::CreateMessage::new()
                .allowed_mentions(CreateAllowedMentions::new())
                .content(lead)
                .embed(card_embed(&card));
            msg.channel_id.send_message(&ctx.http, reply).await?;
        }
    }
    if let Err(e) = msg.delete(&ctx.http).await {
        tracing::warn!(
            "Found uniques: couldn't delete the pasted item (needs Manage Messages): {e}"
        );
    }
    if found.own {
        data.refresh_list(ctx).await;
    }
    Ok(())
}

/// A message in the showcase channel: if it holds an item copied from the game, post the
/// showcase card in its place and delete the raw paste.
pub async fn on_message(
    ctx: &serenity::Context,
    data: &crate::state::Data,
    msg: &serenity::Message,
) -> Result<(), Error> {
    if msg.author.bot || msg.guild_id.map(|g| g.get()) != Some(data.guild_id) {
        return Ok(());
    }
    let channel = msg.channel_id.get();
    let is_found = found_channel(&data.db) == Some(channel);
    if !is_found && showcase_channel(&data.db) != Some(channel) {
        return Ok(());
    }
    let Some((text, note)) = showcase::split_paste(&msg.content) else {
        return Ok(()); // ordinary chat
    };
    let text = clip(text.trim(), MAX_TEXT);
    let note = clip(note.trim(), MAX_NOTE);
    if is_found {
        return on_found_message(ctx, data, msg, text, note).await;
    }
    let item = match showcase::parse(&text) {
        Ok(i) => i,
        Err(e) => return complain(ctx, msg, &e.to_string()).await,
    };
    let how = showcase::guess_source(&item, &note);
    let picture = showcase::find_picture(&data.db(), &item).unwrap_or_default();
    let uid = msg.author.id.get() as i64;
    let id = lock_db(&data.db).add_showcase(uid, &text, how.as_str(), &note, &picture)?;
    let poster = showcase::Poster {
        name: data.name_of(ctx, uid),
        build: main_build(&data.db, uid),
        avatar: Some(msg.author.face()),
    };
    let site_url = data.publisher.as_ref().map(|p| p.url());
    let card = showcase::card(
        &item,
        &poster,
        &note,
        (!picture.is_empty()).then(|| picture.clone()),
        site_url.as_deref(),
    );
    // A unique showcased here also counts as found (once, even if pasted in both channels).
    let found = if item.rarity == showcase::Rarity::Unique {
        Some(log_found_paste(&data.db, uid, &item.name)?)
    } else {
        None
    };
    let mut lead = showcase::lead(&poster.name, how, &item);
    if let Some(f) = &found {
        let name_of = |id: i64| data.name_of(ctx, id);
        let suffix = found_suffix(f, &name_of);
        if !suffix.is_empty() {
            lead.push('.');
            lead.push_str(&suffix);
        }
    }
    let posted = match card_image::render(data, id, &poster.name).await {
        Some(png) => {
            ctx.http
                .send_message(
                    msg.channel_id,
                    vec![CreateAttachment::bytes(png, CARD_FILE)],
                    &boxed_post(&with_site_link(lead, &card.url), card.colour),
                )
                .await?
        }
        None => {
            let reply = serenity::CreateMessage::new()
                .allowed_mentions(CreateAllowedMentions::new())
                .content(lead)
                .embed(card_embed(&card));
            msg.channel_id.send_message(&ctx.http, reply).await?
        }
    };
    lock_db(&data.db).set_showcase_message(id, posted.channel_id.get(), posted.id.get())?;
    if let Err(e) = msg.delete(&ctx.http).await {
        tracing::warn!("Showcase: couldn't delete the pasted item (needs Manage Messages): {e}");
    }
    if found.is_some_and(|f| f.own) {
        data.refresh_list(ctx).await;
    }
    Ok(())
}

/// Post a showcase that was added on the website to `channel`, and remember the message. If
/// the item was removed while the card was being drawn, the post is taken down again.
pub async fn announce(
    ctx: &serenity::Context,
    data: &crate::state::Data,
    channel: u64,
    id: i64,
) -> Result<(), Error> {
    let find = || -> Result<Option<Showcase>, Error> {
        Ok(lock_db(&data.db)
            .showcases(crate::site::SHOWCASE_LIMIT)?
            .into_iter()
            .find(|s| s.id == id))
    };
    let Some(entry) = find()? else {
        return Ok(());
    };
    let item = showcase::parse(&entry.item_text)?;
    let uid = entry.owner_id;
    let poster = showcase::Poster {
        name: data.name_of(ctx, uid),
        build: main_build(&data.db, uid),
        avatar: crate::list_service::avatar_url(&ctx.cache, data.guild_id, uid),
    };
    let site_url = data.publisher.as_ref().map(|p| p.url());
    let card = showcase::card(
        &item,
        &poster,
        &entry.note,
        (!entry.image_url.is_empty()).then(|| entry.image_url.clone()),
        site_url.as_deref(),
    );
    let how = Source::from_db(&entry.source);
    let lead = showcase::lead(&poster.name, how, &item);
    let channel = ChannelId::new(channel);
    let posted = match card_image::render(data, id, &poster.name).await {
        Some(png) => {
            ctx.http
                .send_message(
                    channel,
                    vec![CreateAttachment::bytes(png, CARD_FILE)],
                    &boxed_post(&with_site_link(lead, &card.url), card.colour),
                )
                .await?
        }
        None => {
            // Plain names only and no allowed mentions: the bot never pings anyone.
            let message = serenity::CreateMessage::new()
                .allowed_mentions(CreateAllowedMentions::new())
                .content(lead)
                .embed(card_embed(&card));
            channel.send_message(&ctx.http, message).await?
        }
    };
    if find()?.is_some() {
        lock_db(&data.db).set_showcase_message(id, posted.channel_id.get(), posted.id.get())?;
    } else {
        posted.delete(&ctx.http).await?;
    }
    Ok(())
}

/// The player's build for the card: the ascendancy (else class) of the one they're playing,
/// else the one they have most builds in.
pub fn main_build(db: &Mutex<Database>, uid: i64) -> String {
    let rows = match lock_db(db).roster_with_links() {
        Ok(r) => r,
        Err(e) => {
            tracing::debug!("Showcase: couldn't read builds: {e}");
            return String::new();
        }
    };
    let label = |r: &crate::db::RosterRow| {
        let asc = r.ascendancy.trim();
        if asc.is_empty() { r.class_name.trim() } else { asc }.to_string()
    };
    let picked = rows.iter().find(|r| r.owner_id == uid && r.playing);
    if let Some(b) = picked.map(label).filter(|b| !b.is_empty()) {
        return b;
    }
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for r in rows.iter().filter(|r| r.owner_id == uid) {
        let b = label(r);
        if !b.is_empty() {
            *counts.entry(b).or_default() += 1;
        }
    }
    let best = counts.values().copied().max().unwrap_or(0);
    counts
        .into_iter()
        .find(|(_, n)| best > 0 && *n == best)
        .map(|(b, _)| b)
        .unwrap_or_default()
}

/// One autocomplete label for a showcase.
fn label(s: &Showcase, poster: Option<&str>) -> String {
    let item = showcase::parse(&s.item_text);
    let name = match &item {
        Ok(i) if !i.base.is_empty() && i.base != i.name => format!("{} ({})", i.name, i.base),
        Ok(i) => i.name.clone(),
        Err(_) => "Unreadable item".into(),
    };
    let day = s.posted_at.get(..10).unwrap_or_default();
    let who = poster.map(|p| format!(" \u{b7} {p}")).unwrap_or_default();
    clip(&format!("{name} \u{b7} {day}{who}"), MAX_LABEL)
}

/// The showcases this player may remove: their own, or everyone's for an admin.
pub fn remove_choices(
    db: &Mutex<Database>,
    uid: i64,
    admin: bool,
    current: &str,
    name_of: &dyn Fn(i64) -> String,
) -> Result<Vec<(String, String)>, Error> {
    let rows = lock_db(db).showcases(500)?;
    Ok(rows
        .iter()
        .filter(|s| admin || s.owner_id == uid)
        .map(|s| {
            let poster = (admin && s.owner_id != uid).then(|| name_of(s.owner_id));
            (label(s, poster.as_deref()), s.id.to_string())
        })
        .filter(|(l, _)| contains_ci(l, current))
        .take(MAX_CHOICES)
        .collect())
}

/// Remove a showcase from the database. Returns the reply and the Discord message to delete.
pub fn handle_remove(
    db: &Mutex<Database>,
    uid: i64,
    admin: bool,
    item: &str,
) -> Result<(Reply, Option<(u64, u64)>), Error> {
    let not_found = || Reply::private("Pick one of your showcased items from the list.");
    let Ok(id) = item.trim().parse::<i64>() else {
        return Ok((not_found(), None));
    };
    let db = lock_db(db);
    let Some(s) = db.showcases(500)?.into_iter().find(|s| s.id == id) else {
        return Ok((not_found(), None));
    };
    if s.owner_id != uid && !admin {
        return Ok((not_found(), None));
    }
    db.remove_showcase(id)?;
    let name = showcase::parse(&s.item_text)
        .map(|i| i.name)
        .unwrap_or_else(|_| "that item".into());
    let message = (s.channel_id != 0 && s.message_id != 0).then_some((s.channel_id, s.message_id));
    Ok((
        Reply::private(format!(
            "Removed **{name}** from the showcase. The website updates within a minute."
        )),
        message,
    ))
}

async fn remove_autocomplete(
    ctx: Context<'_>,
    current: &str,
) -> serenity::CreateAutocompleteResponse {
    let names = name_fn(ctx);
    let c = remove_choices(
        &ctx.data().db,
        author_id(ctx),
        is_admin(ctx),
        current,
        &names,
    )
    .unwrap_or_else(|e| {
        tracing::error!("Autocomplete for /showcase remove failed: {e}");
        Vec::new()
    });
    autocomplete(c)
}

/// Take one of your items off the showcase
#[poise::command(slash_command, rename = "remove")]
pub async fn remove(
    ctx: Context<'_>,
    #[description = "The item to remove"]
    #[autocomplete = "remove_autocomplete"]
    item: String,
) -> Result<(), Error> {
    let (reply, message) = handle_remove(&ctx.data().db, author_id(ctx), is_admin(ctx), &item)?;
    if let Some((c, m)) = message
        && let Err(e) = ChannelId::new(c)
            .delete_message(ctx.http(), MessageId::new(m))
            .await
    {
        tracing::debug!("Couldn't delete the showcase message: {e}");
    }
    send(ctx, reply).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil::{db, name_of};

    const ITEM: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 79\n--------\n+56 to maximum Life\n";

    #[test]
    fn the_card_post_is_one_box_that_pings_nobody() {
        let post = boxed_post("**Zed** crafted a **Wrath Call**", (0xe2, 0xc0, 0x60));
        assert_eq!(post["flags"], 32768);
        assert_eq!(post["allowed_mentions"]["parse"], serde_json::json!([]));
        assert!(post.get("content").is_none()); // Discord rejects it beside these components
        let container = &post["components"][0];
        assert_eq!(container["type"], 17);
        assert_eq!(container["accent_color"], 0x00e2_c060);
        assert_eq!(
            container["components"][0]["content"],
            "**Zed** crafted a **Wrath Call**"
        );
        let picture = &container["components"][1]["items"][0]["media"]["url"];
        assert_eq!(picture, "attachment://card.png");
    }

    #[test]
    fn found_paste_marks_own_list_and_names_wanters() {
        use crate::commands::testutil::{hh, hh_count};
        let db = db();
        lock_db(&db)
            .upsert_build(7, "Main", "s", &[hh_count(2)], "", "")
            .unwrap();
        lock_db(&db)
            .upsert_build(8, "Alt", "s", &[hh()], "", "")
            .unwrap();

        // On the finder's own list: marked found like /found, the other wanter is named.
        let f = log_found_paste(&db, 7, "headhunter").unwrap();
        assert_eq!(
            f,
            FoundPaste {
                name: "Headhunter".into(),
                own: true,
                left: 1,
                wanters: vec![8],
                repeat: false
            }
        );
        // Pasting it again straight away (say in the other channel) doesn't count twice.
        let again = log_found_paste(&db, 7, "Headhunter").unwrap();
        assert!(again.repeat && !again.own);
        assert_eq!(again.wanters, vec![8]);
        assert_eq!(lock_db(&db).found_counts(7).unwrap()["Headhunter"], 1);
        lock_db(&db).backdate_found_for_tests();
        let names = |id: i64| format!("P{id}");
        let lead = found_lead("Lar Ping", &f, &names);
        assert_eq!(
            lead,
            "**Lar Ping** found **Headhunter**. Marked found on their wishlist. Also on the wishlist of P8."
        );
        assert!(!lead.contains("<@"), "the bot never writes a mention");
        // Not on the finder's list: only logged for Recently found; nobody's list changes.
        let f = log_found_paste(&db, 9, "Headhunter").unwrap();
        assert!(!f.own && f.left == 0);
        assert_eq!(f.wanters, vec![7, 8]);
        let f = log_found_paste(&db, 9, "Astramentis").unwrap();
        assert_eq!(
            found_lead("Kesh", &f, &names),
            "**Kesh** found **Astramentis**."
        );
        let recent: Vec<(i64, String)> = lock_db(&db)
            .recent_found(10)
            .unwrap()
            .into_iter()
            .map(|r| (r.0, r.1))
            .collect();
        assert_eq!(recent.len(), 3);
        assert!(recent.contains(&(9, "Astramentis".into())));
        assert!(recent.contains(&(7, "Headhunter".into())));
        // The other wanter still needs theirs.
        let still: Vec<i64> = lock_db(&db)
            .remaining_needs()
            .unwrap()
            .into_iter()
            .map(|n| n.owner_id)
            .collect();
        assert_eq!(still, vec![7, 8]);
        // Last copy comes off the list.
        let f = log_found_paste(&db, 7, "Headhunter").unwrap();
        assert!(found_lead("Lar Ping", &f, &names).contains("Off their wishlist."));
    }

    #[test]
    fn remove_own_only_unless_admin() {
        let db = db();
        let id = lock_db(&db)
            .add_showcase(7, ITEM, "dropped", "", "")
            .unwrap();
        lock_db(&db).set_showcase_message(id, 11, 22).unwrap();

        let c = remove_choices(&db, 7, false, "", &name_of).unwrap();
        assert_eq!(c.len(), 1);
        assert!(c[0].0.starts_with("Headhunter (Heavy Belt) \u{b7} "));
        assert_eq!(c[0].1, id.to_string());
        assert!(
            remove_choices(&db, 8, false, "", &name_of)
                .unwrap()
                .is_empty()
        );
        let admin = remove_choices(&db, 8, true, "", &name_of).unwrap();
        assert!(admin[0].0.ends_with("\u{b7} 7"));

        let (r, m) = handle_remove(&db, 8, false, &id.to_string()).unwrap();
        assert!(r.content.starts_with("Pick one"));
        assert!(m.is_none());
        let (r, m) = handle_remove(&db, 7, false, "nonsense").unwrap();
        assert!(r.content.starts_with("Pick one") && m.is_none());

        let (r, m) = handle_remove(&db, 7, false, &id.to_string()).unwrap();
        assert!(r.content.starts_with("Removed **Headhunter**"));
        assert_eq!(m, Some((11, 22)));
        assert!(lock_db(&db).showcases(10).unwrap().is_empty());
    }
}
