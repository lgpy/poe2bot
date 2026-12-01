//! Discord wiring: the poise framework, error reply, startup, events and background loops.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use poise::{CreateReply, FrameworkError};
use serenity::all::{
    ChunkGuildFilter, ClientBuilder, ComponentInteraction, ComponentInteractionDataKind,
    CreateInteractionResponse, FullEvent, GatewayIntents, GuildId, Interaction,
};

use crate::catalog::CatalogError;
use crate::commands::{ComponentAction, Reply, builds, farms, offered_options};
use crate::housekeeping::{self, MemberSnapshot, SerenityDm};
use crate::icons::class_assets_dir;
use crate::list_service::{ListService, avatar_url, display_name, username};
use crate::state::{BotData, Command, Error};
use crate::{ladder, reply_cleanup, site, web};

/// Reply sent when a command fails, so players never see a command hang.
pub const SORRY: &str = "Something went wrong running that command \u{2014} please try again. (The error was logged for the admin.)";

const CATALOG_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const HOUSEKEEPING_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// Every slash command the bot registers.
pub fn commands() -> Vec<Command> {
    #[allow(unused_mut)]
    let mut commands = crate::commands::all();
    #[cfg(feature = "deadlock")]
    commands.push(deadlock_randomizer::command());
    commands
}

/// Default intents plus members (needed to show players' display names) and message content
/// (to spot items pasted in the showcase channel). Both are switched on for the bot in the
/// Discord Developer Portal (Bot, Privileged Gateway Intents).
pub fn intents() -> GatewayIntents {
    GatewayIntents::non_privileged()
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::MESSAGE_CONTENT
}

/// Build the framework and run the client until it stops.
pub async fn run(token: &str, data: BotData, commands: Vec<Command>) -> Result<(), Error> {
    let guild_id = data.guild_id;
    if guild_id == 0 {
        return Err("GUILD_ID must be a number (your Discord server id).".into());
    }
    tracing::info!(
        "{}",
        reply_cleanup::startup_message(reply_cleanup::setting().as_deref())
    );
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands,
            on_error: |e| Box::pin(on_error(e)),
            event_handler: |fctx, event| Box::pin(event_handler(fctx, event)),
            ..Default::default()
        })
        .initialize_owners(false)
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                let cmds = &framework.options().commands;
                poise::builtins::register_in_guild(ctx, cmds, GuildId::new(guild_id)).await?;
                tracing::info!("Synced {} commands to server {}", cmds.len(), guild_id);
                Ok(data)
            })
        })
        .build();
    let mut client = ClientBuilder::new(token, intents())
        .framework(framework)
        .await?;
    let shards = client.shard_manager.clone();
    tokio::spawn(async move {
        match shutdown_signal().await {
            Ok(()) => {
                tracing::info!("Stopping: closing the Discord connection");
                shards.shutdown_all().await;
            }
            Err(e) => tracing::warn!("Can't watch for the stop signal: {e}"),
        }
    });
    client.start().await?;
    tracing::info!("Bot stopped");
    Ok(())
}

/// Waits to be asked to stop: Ctrl+C, or SIGTERM (what Docker and Linux servers send).
#[cfg(unix)]
async fn shutdown_signal() -> std::io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        r = tokio::signal::ctrl_c() => r,
        _ = terminate.recv() => Ok(()),
    }
}

#[cfg(not(unix))]
async fn shutdown_signal() -> std::io::Result<()> {
    tokio::signal::ctrl_c().await
}

fn describe(err: &FrameworkError<'_, BotData, Error>) -> String {
    match err {
        FrameworkError::Command { error, .. } => error.to_string(),
        FrameworkError::CommandPanic { payload, .. } => {
            format!("panic: {}", payload.as_deref().unwrap_or("(no message)"))
        }
        FrameworkError::ArgumentParse { error, input, .. } => {
            format!("bad argument {input:?}: {error}")
        }
        FrameworkError::CommandStructureMismatch { description, .. } => description.to_string(),
        _ => "command was rejected".to_string(),
    }
}

/// Log the error and tell the player, ephemerally (poise follows up if already responded).
async fn on_error(err: FrameworkError<'_, BotData, Error>) {
    if let Some(ctx) = err.ctx() {
        tracing::error!(
            "Command failed: /{}: {}",
            ctx.command().qualified_name,
            describe(&err)
        );
        if let poise::Context::Application(a) = ctx
            && a.interaction_type == poise::CommandInteractionType::Autocomplete
        {
            return; // autocomplete can't take a message
        }
        let reply = CreateReply::default().content(SORRY).ephemeral(true);
        let after = reply_cleanup::delay_for(false, false);
        if let Err(e) = reply_cleanup::send_reply(ctx, reply, after).await {
            tracing::warn!("Couldn't send the error reply: {e}");
        }
        return;
    }
    match err {
        FrameworkError::Setup { error, .. } => {
            // Without user data every event would wait forever; exit like Python does when
            // setup_hook raises (e.g. command registration failed).
            tracing::error!("Startup failed: {error}");
            std::process::exit(1);
        }
        FrameworkError::EventHandler { error, event, .. } => {
            tracing::error!("Error handling {}: {error}", event.snake_case_name())
        }
        FrameworkError::UnknownInteraction { interaction, .. } => {
            tracing::warn!("Unknown command /{}", interaction.data.name)
        }
        _ => tracing::warn!("Unhandled framework error"),
    }
}

async fn event_handler(
    fctx: poise::FrameworkContext<'_, BotData, Error>,
    event: &FullEvent,
) -> Result<(), Error> {
    let ctx = fctx.serenity_context;
    let data = fctx.user_data;
    match event {
        FullEvent::Ready { data_about_bot } => {
            tracing::info!("Logged in as {}", data_about_bot.user.name);
        }
        // Every guild from Ready is in the cache: the discord.py `on_ready` moment.
        FullEvent::CacheReady { .. } => {
            if !data.loops_started.swap(true, Ordering::SeqCst) {
                start_loops(ctx.clone(), data.clone());
            }
            on_ready(ctx, data).await;
        }
        // discord.py chunks members before on_ready; ask for the full member list if the
        // gateway only sent part of it, and redraw the list once it has arrived.
        FullEvent::GuildCreate { guild, .. } if guild.id.get() == data.guild_id => {
            if (guild.member_count as usize) > guild.members.len() {
                ctx.shard
                    .chunk_guild(guild.id, None, false, ChunkGuildFilter::None, None);
            }
        }
        FullEvent::GuildMembersChunk { chunk } if chunk.guild_id.get() == data.guild_id => {
            if chunk.chunk_index + 1 >= chunk.chunk_count {
                data.refresh_list(ctx).await;
            }
        }
        FullEvent::Message { new_message } => {
            if let Err(e) = crate::commands::showcase::on_message(ctx, data, new_message).await {
                tracing::warn!("Showcase from a pasted message failed: {e}");
            }
        }
        FullEvent::MessageDelete {
            deleted_message_id, ..
        } => {
            if ListService::owns_any(&data.db, &[deleted_message_id.get()]) {
                data.refresh_list(ctx).await;
            }
        }
        FullEvent::MessageDeleteBulk {
            multiple_deleted_messages_ids,
            ..
        } => {
            let ids: Vec<u64> = multiple_deleted_messages_ids
                .iter()
                .map(|m| m.get())
                .collect();
            if ListService::owns_any(&data.db, &ids) {
                data.refresh_list(ctx).await;
            }
        }
        FullEvent::InteractionCreate {
            interaction: Interaction::Component(component),
        } => {
            handle_component(ctx, data, component).await?;
        }
        _ => {}
    }
    Ok(())
}

/// Persistent buttons / dropdowns, routed by custom_id so they keep working after restarts.
async fn handle_component(
    ctx: &serenity::all::Context,
    data: &BotData,
    component: &ComponentInteraction,
) -> Result<(), Error> {
    let custom_id = component.data.custom_id.as_str();
    let Some(action) = ComponentAction::parse(custom_id) else {
        return Ok(()); // not ours
    };
    let invoker = component.user.id.get() as i64;
    let values: Vec<String> = match &component.data.kind {
        ComponentInteractionDataKind::StringSelect { values } => values.clone(),
        _ => Vec::new(),
    };
    let reply = match action {
        ComponentAction::Core { build_id, owner_id } => builds::apply_core(
            &data.db,
            build_id,
            owner_id,
            invoker,
            &values,
            offered_options(&component.message, custom_id),
        )?,
        ComponentAction::Farm { owner_id } => {
            farms::apply_farms(&data.db, owner_id, invoker, &values)?
        }
        ComponentAction::Keep => Reply::private(housekeeping::keep(&data.db, invoker)?),
    };
    component
        .create_response(
            &ctx.http,
            CreateInteractionResponse::Message(reply.interaction_message()),
        )
        .await?;
    // Deletes only this response (in a DM, the Keep reply), never the message clicked on.
    reply_cleanup::schedule(
        ctx.http.clone(),
        component.id,
        component.token.clone(),
        reply_cleanup::Target::Original,
        reply_cleanup::delay_for(false, false),
    );
    if reply.refresh_list {
        data.refresh_list(ctx).await;
    }
    Ok(())
}

/// Sync icons, then catch the list up after downtime. Never fails startup.
async fn on_ready(ctx: &serenity::all::Context, data: &BotData) {
    // CacheReady can fire again (later GuildCreate); skip icon sync if one is already running.
    if data.icon_sync_running.swap(true, Ordering::SeqCst) {
        tracing::info!("Icon sync already running; skipping");
    } else {
        let result = data.sync_icons(ctx.http.clone()).await;
        data.icon_sync_running.store(false, Ordering::SeqCst);
        match result {
            Ok((added, problems)) => {
                for p in problems {
                    tracing::warn!("Mechanic icons: {}", p.replace("**", ""));
                }
                if added > 0 {
                    tracing::info!("Uploaded {added} mechanic icons as bot emojis");
                }
            }
            Err(e) => tracing::error!("Couldn't set up mechanic icons; using plain emojis: {e}"),
        }
    }
    crate::commands::showcase::ensure_channel(ctx, data).await;
    data.refresh_list(ctx).await;
}

/// Daily catalog check and 6-hourly housekeeping; both run once right away, like discord.py
/// `tasks.loop`. Plus the website export every minute. Each pass runs in its own task so a
/// panic doesn't kill the loop.
fn start_loops(ctx: serenity::all::Context, data: BotData) {
    {
        let ctx = ctx.clone();
        let data = data.clone();
        tokio::spawn(every(CATALOG_EVERY, move || {
            let ctx = ctx.clone();
            let data = data.clone();
            async move { catalog_pass(&ctx, &data).await }
        }));
    }
    {
        let ctx = ctx.clone();
        let data = data.clone();
        tokio::spawn(every(HOUSEKEEPING_EVERY, move || {
            let ctx = ctx.clone();
            let data = data.clone();
            async move { housekeeping_pass(&ctx, &data).await }
        }));
    }
    {
        let data = data.clone();
        tokio::spawn(every(ladder::REFRESH_EVERY, move || {
            let data = data.clone();
            async move { ladder_pass(&data).await }
        }));
    }
    start_web(&ctx, &data);
    // Website export: first ~10 s after startup, then every minute (unless SITE_DIR was refused).
    if data.site_dir.is_none() {
        return;
    }
    let interval = site::export_interval(std::env::var(site::CHECK_SECONDS_KEY).ok().as_deref());
    tracing::info!(
        "Checking the website for changes every {} s",
        interval.as_secs()
    );
    tokio::spawn(async move {
        tokio::time::sleep(site::FIRST_EXPORT_AFTER).await;
        watch_site(ctx, data, interval).await
    });
}

/// The web server with Discord sign-in, if `.env` sets it up. A failure is only logged.
fn start_web(ctx: &serenity::all::Context, data: &BotData) {
    let (Some(cfg), Some(site_dir)) = (data.web.clone(), data.site_dir.clone()) else {
        return;
    };
    // A bot's user id is its application id, which sign-in calls the client id.
    let client_id = ctx.cache.current_user().id.to_string();
    let backend =
        match web::BotBackend::new(cfg.clone(), client_id, ctx.clone(), data.clone()) {
            Ok(backend) => backend,
            Err(e) => return tracing::error!("Website sign-in is off: {e}"),
        };
    let server = web::Web::new(cfg, site_dir, Box::new(backend));
    tokio::spawn(async move {
        if let Err(e) = web::serve(server).await {
            tracing::error!("The web server stopped: {e}");
        }
    });
}

/// Re-read the league ladder. A failure keeps the last good table.
async fn ladder_pass(data: &Arc<crate::state::Data>) {
    if let Err(e) = ladder::refresh(&data.db, &data.http).await {
        tracing::warn!("Couldn't read the league ladder; keeping the last one: {e}");
    }
}

/// Run an export pass soon after anything changes, and every `interval` regardless.
async fn watch_site(ctx: serenity::all::Context, data: BotData, interval: Duration) {
    let mut pacer = site::Pacer::new(interval);
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        // Bound first, so the database is free while the pass runs.
        let count = data.db().change_count();
        let count = count.unwrap_or_else(|e| {
            tracing::warn!("Website: couldn't check for changes: {e}");
            0
        });
        if !pacer.due(std::time::Instant::now(), count) {
            continue;
        }
        let (ctx, data) = (ctx.clone(), data.clone());
        if let Err(e) = tokio::spawn(async move { site_pass(&ctx, &data).await }).await {
            tracing::error!("Background task crashed: {e}");
        }
    }
}

/// Rewrite the website folder if anything changed. Errors are logged, never fatal.
async fn site_pass(ctx: &serenity::all::Context, data: &Arc<crate::state::Data>) {
    let Some(site_dir) = data.site_dir.as_deref() else {
        return;
    };
    let cache = ctx.cache.clone();
    let guild_id = data.guild_id;
    let result = site::export_site(
        site_dir,
        &data.db,
        Some(&data.http),
        class_assets_dir(),
        &data.site,
        |id| display_name(&cache, guild_id, id),
        |id| avatar_url(&cache, guild_id, id),
        |id| username(&cache, guild_id, id),
    )
    .await;
    let publish = match result {
        Ok(true) => {
            tracing::info!("Site updated: {}", site_dir.display());
            true
        }
        // Nothing changed, but retry a failed deploy every 10 minutes.
        Ok(false) => data
            .publisher
            .as_ref()
            .is_some_and(|p| p.retry_due(std::time::Instant::now())),
        Err(e) => {
            tracing::error!("Website export failed ({}): {e}", site_dir.display());
            false
        }
    };
    // Own task: the site loop keeps ticking during a (slow) deploy, and a deploy requested
    // meanwhile is queued by the publisher.
    if publish && let Some(publisher) = data.publisher.clone() {
        tokio::spawn(async move { publisher.request().await });
    }
}

async fn every<F, Fut>(period: Duration, mut pass: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let mut tick = tokio::time::interval(period);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        if let Err(e) = tokio::spawn(pass()).await {
            tracing::error!("Background task crashed: {e}");
        }
    }
}

/// Only actually downloads when the catalog is over a week old (or empty).
async fn catalog_pass(ctx: &serenity::all::Context, data: &Arc<crate::state::Data>) {
    match data.refresh_catalog(ctx, false).await {
        Ok(_) => {}
        Err(e) if e.downcast_ref::<CatalogError>().is_some() => tracing::warn!(
            "Couldn't refresh the unique list ({e}); keeping the existing one."
        ),
        Err(e) => tracing::error!(
            "Unexpected error refreshing the unique list; keeping the existing one: {e}"
        ),
    }
}

/// Drop leavers' builds, remind owners of stale builds, remove expired ones.
async fn housekeeping_pass(ctx: &serenity::all::Context, data: &Arc<crate::state::Data>) {
    let members = MemberSnapshot::from_cache(&ctx.cache, data.guild_id);
    let dm = SerenityDm {
        http: ctx.http.clone(),
    };
    match housekeeping::run_housekeeping(&data.db, members.as_ref(), &dm, || data.refresh_list(ctx))
        .await
    {
        Ok(result) if result.any() => tracing::info!("Housekeeping: {result}"),
        Ok(_) => {}
        Err(e) => tracing::error!("Housekeeping failed: {e}"),
    }
}
