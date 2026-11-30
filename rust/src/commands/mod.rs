//! Slash commands and their component (dropdown / button) handlers.
//!
//! Every command is a thin poise wrapper around a plain `handle_*` function that returns a
//! [`Reply`]; the wrapper sends it and redraws the shared list when asked. Dropdowns and buttons
//! carry their state in the custom_id (see [`ComponentAction`]) so they keep working after a
//! restart.
//!
//! Non-ASCII characters are written as escapes: \u{2014} em dash, \u{2026} ellipsis.

pub mod account;
pub mod admin;
pub mod builds;
pub mod farms;
pub mod found;
pub mod guide;
pub mod showcase;
pub mod wishlist;

use poise::CreateReply;
use serenity::all::{
    Colour, CreateActionRow, CreateAllowedMentions, CreateAttachment, CreateAutocompleteResponse,
    CreateEmbed, CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponseMessage,
    CreateSelectMenu, CreateSelectMenuKind, CreateSelectMenuOption, Message, ReactionType,
};

use crate::housekeeping::KEEP_ID;
use crate::reply_cleanup::{self, Retention};
use crate::state::{Command, Context, Error};

/// Discord's limit for autocomplete choices and dropdown options.
pub const MAX_CHOICES: usize = 25;
/// Discord's limit for a choice / option label or value.
pub const MAX_LABEL: usize = 100;

/// Every slash command the bot registers.
pub fn all() -> Vec<Command> {
    vec![
        builds::build(),
        builds::builds(),
        found::found(),
        found::unfound(),
        wishlist::want(),
        wishlist::unwant(),
        wishlist::priority(),
        wishlist::unique(),
        farms::farming(),
        farms::farms(),
        guide::guide(),
        showcase::showcase(),
        account::account(),
        admin::setup(),
    ]
}

/// An embed, kept as plain data so handlers can be tested.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Card {
    pub title: String,
    pub description: String,
    pub url: String,
    pub colour: (u8, u8, u8),
    /// (name, value, inline)
    pub fields: Vec<(String, String, bool)>,
    pub footer: String,
    pub thumbnail: Option<String>,
    /// Small line above the title (e.g. who posted it), with an optional picture.
    pub author: String,
    pub author_icon: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectOpt {
    pub label: String,
    pub value: String,
    pub default: bool,
    /// Unicode emoji or a custom one ("<:name:id>").
    pub emoji: Option<String>,
}

/// A string dropdown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Select {
    pub custom_id: String,
    pub placeholder: String,
    pub min_values: u8,
    pub max_values: u8,
    pub options: Vec<SelectOpt>,
}

/// What a command (or a dropdown / button) answers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reply {
    pub content: String,
    pub ephemeral: bool,
    /// More messages sent right after, with the same visibility.
    pub followups: Vec<String>,
    pub embed: Option<Card>,
    /// More embeds in the same message, after `embed`.
    pub extra_embeds: Vec<Card>,
    /// How long the reply stays before it is deleted; see [`reply_cleanup::Retention`].
    pub retention: Retention,
    /// (filename, bytes)
    pub attachment: Option<(String, Vec<u8>)>,
    pub select: Option<Select>,
    /// Redraw the shared wanted list after replying.
    pub refresh_list: bool,
}

impl Reply {
    /// An ephemeral text reply.
    pub fn private(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ephemeral: true,
            ..Default::default()
        }
    }

    /// Same reply, but redraw the list afterwards.
    pub fn refreshing(mut self) -> Self {
        self.refresh_list = true;
        self
    }

    fn embed_builder(&self) -> Option<CreateEmbed> {
        self.embed.as_ref().map(card_embed)
    }

    fn components(&self) -> Option<Vec<CreateActionRow>> {
        let s = self.select.as_ref()?;
        if s.options.is_empty() {
            return None; // Discord rejects a dropdown without options
        }
        Some(vec![select_row(s)])
    }

    /// The poise reply for a slash command.
    pub fn create_reply(&self) -> CreateReply {
        let mut r = CreateReply::default()
            .ephemeral(self.ephemeral)
            .allowed_mentions(CreateAllowedMentions::new());
        if !self.content.is_empty() {
            r = r.content(&self.content);
        }
        if let Some(e) = self.embed_builder() {
            r = r.embed(e);
        }
        for card in &self.extra_embeds {
            r = r.embed(card_embed(card));
        }
        if let Some((name, bytes)) = &self.attachment {
            r = r.attachment(CreateAttachment::bytes(bytes.clone(), name.clone()));
        }
        if let Some(c) = self.components() {
            r = r.components(c);
        }
        r
    }

    /// The interaction response for a dropdown / button click.
    pub fn interaction_message(&self) -> CreateInteractionResponseMessage {
        let mut m = CreateInteractionResponseMessage::new()
            .ephemeral(self.ephemeral)
            .allowed_mentions(CreateAllowedMentions::new());
        if !self.content.is_empty() {
            m = m.content(&self.content);
        }
        if let Some(e) = self.embed_builder() {
            m = m.embed(e);
        }
        if let Some(c) = self.components() {
            m = m.components(c);
        }
        m
    }
}

pub(crate) fn card_embed(c: &Card) -> CreateEmbed {
    let (r, g, b) = c.colour;
    let mut e = CreateEmbed::new()
        .title(&c.title)
        .colour(Colour::from_rgb(r, g, b));
    if !c.description.is_empty() {
        e = e.description(&c.description);
    }
    if !c.url.is_empty() {
        e = e.url(&c.url);
    }
    for (name, value, inline) in &c.fields {
        e = e.field(name, value, *inline);
    }
    if !c.footer.is_empty() {
        e = e.footer(CreateEmbedFooter::new(&c.footer));
    }
    if let Some(t) = &c.thumbnail {
        e = e.thumbnail(t);
    }
    if !c.author.is_empty() {
        let mut a = CreateEmbedAuthor::new(&c.author);
        if let Some(icon) = &c.author_icon {
            a = a.icon_url(icon);
        }
        e = e.author(a);
    }
    e
}

fn select_row(s: &Select) -> CreateActionRow {
    let options = s
        .options
        .iter()
        .map(|o| {
            let mut opt =
                CreateSelectMenuOption::new(&o.label, &o.value).default_selection(o.default);
            if let Some(e) = &o.emoji
                && let Ok(r) = ReactionType::try_from(e.as_str())
            {
                opt = opt.emoji(r);
            }
            opt
        })
        .collect();
    CreateActionRow::SelectMenu(
        CreateSelectMenu::new(&s.custom_id, CreateSelectMenuKind::String { options })
            .placeholder(&s.placeholder)
            .min_values(s.min_values)
            .max_values(s.max_values),
    )
}

/// Send a reply (plus its follow-ups), then redraw the list if asked. Each message is deleted
/// after `REPLY_DELETE_SECONDS` (longer for a dropdown or a file); see [`reply_cleanup`].
pub async fn send(ctx: Context<'_>, reply: Reply) -> Result<(), Error> {
    let after = reply_cleanup::delay_with(
        reply.retention,
        reply.components().is_some(),
        reply.attachment.is_some(),
    );
    reply_cleanup::send_reply(ctx, reply.create_reply(), after).await?;
    let followup_retention = match reply.retention {
        Retention::Never => Retention::Never,
        _ => Retention::Normal,
    };
    let followup_after = reply_cleanup::delay_with(followup_retention, false, false);
    for extra in &reply.followups {
        let r = CreateReply::default()
            .content(extra)
            .ephemeral(reply.ephemeral)
            .allowed_mentions(CreateAllowedMentions::new());
        reply_cleanup::send_reply(ctx, r, followup_after).await?;
    }
    if reply.refresh_list {
        ctx.data().refresh_list(ctx.serenity_context()).await;
    }
    Ok(())
}

/// The invoking player's id.
pub fn author_id(ctx: Context<'_>) -> i64 {
    ctx.author().id.get() as i64
}

/// Manage Server (administrators have every permission).
pub fn is_admin(ctx: Context<'_>) -> bool {
    let poise::Context::Application(a) = ctx else {
        return false;
    };
    a.interaction
        .member
        .as_ref()
        .and_then(|m| m.permissions)
        .is_some_and(|p| p.manage_guild() || p.administrator())
}

/// A player's display name, from the cache.
pub fn name_fn(ctx: Context<'_>) -> impl Fn(i64) -> String + '_ {
    let data = ctx.data();
    let sctx = ctx.serenity_context();
    move |id| data.name_of(sctx, id)
}

/// The first `n` characters (Python `s[:n]`).
pub fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Python `needle.lower() in hay.lower()`.
pub fn contains_ci(hay: &str, needle: &str) -> bool {
    hay.to_lowercase().contains(&needle.to_lowercase())
}

/// (label, value) pairs as an autocomplete answer; callers already limit and clip them.
pub fn autocomplete(choices: Vec<(String, String)>) -> CreateAutocompleteResponse {
    choices
        .into_iter()
        .fold(CreateAutocompleteResponse::new(), |r, (name, value)| {
            r.add_string_choice(name, value)
        })
}

/// Names as choices whose label and value are both the (clipped) name, filtered by `current`.
pub fn name_choices<I, S>(names: I, current: &str) -> Vec<(String, String)>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    names
        .into_iter()
        .filter(|n| contains_ci(n.as_ref(), current))
        .map(|n| (clip(n.as_ref(), MAX_LABEL), clip(n.as_ref(), MAX_LABEL)))
        .take(MAX_CHOICES)
        .collect()
}

/// Dropdowns and buttons, decoded from their custom_id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentAction {
    /// Build-enabling picker after /build add: `core:<build_id>:<owner_id>`.
    Core { build_id: i64, owner_id: i64 },
    /// /farming picker: `farm:<owner_id>`.
    Farm { owner_id: i64 },
    /// "Keep my builds" in the reminder DM.
    Keep,
}

impl ComponentAction {
    pub fn parse(custom_id: &str) -> Option<Self> {
        if custom_id == KEEP_ID {
            return Some(Self::Keep);
        }
        let parts: Vec<&str> = custom_id.split(':').collect();
        match parts.as_slice() {
            ["core", b, o] => Some(Self::Core {
                build_id: b.parse().ok()?,
                owner_id: o.parse().ok()?,
            }),
            ["farm", o] => Some(Self::Farm {
                owner_id: o.parse().ok()?,
            }),
            _ => None,
        }
    }
}

/// The option values of the dropdown with this custom_id on a message (what was offered).
pub fn offered_options(message: &Message, custom_id: &str) -> Option<Vec<String>> {
    use serenity::all::ActionRowComponent;
    message
        .components
        .iter()
        .flat_map(|row| row.components.iter())
        .find_map(|c| match c {
            ActionRowComponent::SelectMenu(m) if m.custom_id.as_deref() == Some(custom_id) => {
                Some(m.options.iter().map(|o| o.value.clone()).collect())
            }
            _ => None,
        })
}

#[cfg(test)]
pub(crate) mod testutil {
    use std::sync::Mutex;

    use base64::Engine as _;
    use base64::engine::general_purpose::URL_SAFE;
    use flate2::Compression;
    use flate2::write::ZlibEncoder;

    use crate::catalog::CatalogEntry;
    use crate::db::Database;
    use crate::pob::UniqueNeed;

    pub fn db() -> Mutex<Database> {
        Mutex::new(Database::open(":memory:").unwrap())
    }

    pub fn encode(xml: &str) -> String {
        use std::io::Write as _;
        let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
        e.write_all(xml.as_bytes()).unwrap();
        URL_SAFE.encode(e.finish().unwrap())
    }

    pub fn run<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    pub fn name_of(i: i64) -> String {
        i.to_string()
    }

    pub fn hh() -> UniqueNeed {
        UniqueNeed {
            name: "Headhunter".into(),
            base: "Heavy Belt".into(),
            slot: "Belt".into(),
            count: 1,
        }
    }

    pub fn hh_count(count: u32) -> UniqueNeed {
        UniqueNeed { count, ..hh() }
    }

    pub fn hh_entry() -> CatalogEntry {
        CatalogEntry {
            name: "Headhunter".into(),
            base: "Heavy Belt".into(),
            item_class: "Belt".into(),
            slot: "Belt".into(),
            image_url: "https://img/hh.png".into(),
            wiki_url: "https://www.poe2wiki.net/wiki/Headhunter".into(),
        }
    }

    /// Set a build's timestamp column `days` ago.
    pub fn age(db: &Mutex<Database>, build_id: i64, days: i64, column: &str) {
        use chrono::{Duration, SecondsFormat, Utc};
        let t = (Utc::now() - Duration::days(days)).to_rfc3339_opts(SecondsFormat::Secs, false);
        crate::state::lock_db(db)
            .conn_for_tests()
            .execute(
                &format!("UPDATE builds SET {column} = ? WHERE id = ?"),
                rusqlite::params![t, build_id],
            )
            .unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(cmds: &[Command], prefix: &str, out: &mut Vec<String>) {
        for c in cmds {
            let name = if prefix.is_empty() {
                c.name.to_string()
            } else {
                format!("{prefix} {}", c.name)
            };
            walk(&c.subcommands, &name, out);
            out.push(name);
        }
    }

    #[test]
    fn commands_register() {
        let cmds = all();
        let mut names = Vec::new();
        walk(&cmds, "", &mut names);
        for want in [
            "build add",
            "build remove",
            "build list",
            "found",
            "unfound",
            "guide",
            "setup channel",
            "want",
            "unwant",
            "unique",
            "setup refresh-uniques",
            "priority",
            "builds",
            "farming",
            "farms",
            "setup icons",
            "setup account",
            "setup ladder",
            "account link",
            "showcase add",
            "showcase remove",
        ] {
            assert!(names.iter().any(|n| n == want), "missing /{want}");
        }
        let top: Vec<&str> = cmds.iter().map(|c| c.name.as_ref()).collect();
        assert_eq!(
            top,
            [
                "build", "builds", "found", "unfound", "want", "unwant", "priority", "unique",
                "farming", "farms", "guide", "showcase", "account", "setup"
            ]
        );
        // every command and option has a description (Discord requires one)
        fn check(c: &Command) {
            assert!(c.description.is_some(), "/{} has no description", c.name);
            for p in &c.parameters {
                assert!(p.description.is_some(), "{} has no description", p.name);
            }
            c.subcommands.iter().for_each(check);
        }
        cmds.iter().for_each(check);
    }

    #[test]
    fn setup_is_for_managers_and_builds_offers_classes() {
        let cmds = all();
        let setup = cmds.iter().find(|c| c.name == "setup").unwrap();
        assert_eq!(
            setup.default_member_permissions,
            serenity::all::Permissions::MANAGE_GUILD
        );
        let builds = cmds.iter().find(|c| c.name == "builds").unwrap();
        let class = builds
            .parameters
            .iter()
            .find(|p| p.name == "class")
            .unwrap();
        let names: Vec<&str> = class.choices.iter().map(|c| c.name.as_ref()).collect();
        let want: Vec<&str> = crate::classes::CLASSES.iter().map(|(c, _)| *c).collect();
        assert_eq!(names, want);
        assert!(!class.required);
    }

    #[test]
    fn custom_ids_round_trip() {
        assert_eq!(
            ComponentAction::parse("core:12:34"),
            Some(ComponentAction::Core {
                build_id: 12,
                owner_id: 34
            })
        );
        assert_eq!(
            ComponentAction::parse("farm:99"),
            Some(ComponentAction::Farm { owner_id: 99 })
        );
        assert_eq!(
            ComponentAction::parse("poe2bot:keep-builds"),
            Some(ComponentAction::Keep)
        );
        assert_eq!(ComponentAction::parse("core:x:1"), None);
        assert_eq!(ComponentAction::parse("other"), None);
    }

    #[test]
    fn empty_select_is_never_sent() {
        let r = Reply {
            select: Some(Select::default()),
            ..Reply::private("hi")
        };
        assert!(r.components().is_none());
    }

    #[test]
    fn choices_are_filtered_clipped_and_limited() {
        let long = "x".repeat(150);
        let names: Vec<String> = (0..40).map(|i| format!("Item {i}")).chain([long]).collect();
        let got = name_choices(&names, "ITEM");
        assert_eq!(got.len(), 25);
        assert_eq!(got[0], ("Item 0".to_string(), "Item 0".to_string()));
        let got = name_choices(&names, "xx");
        assert_eq!(got[0].0.chars().count(), 100);
    }
}
