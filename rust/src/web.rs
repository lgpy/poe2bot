//! The bot's own web server: the website, plus signing in with Discord so a server member can
//! see their own page. Off unless `PUBLIC_URL` and `DISCORD_CLIENT_SECRET` are both in `.env`.
//! The Cloudflare copy of the site has none of this, and the page hides sign-in there.
//!
//! Sessions are kept in the database, so they last through restarts. The browser gets a random
//! token and the database only a hash of it. Membership is checked again on every request.

use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::commands::builds::Loaded;
use crate::db::Database;
use crate::pob::PobError;
use crate::showcase::Item;
use crate::state::lock_db;
use crate::web_builds;
use crate::web_farms;
use crate::web_showcase;
use crate::web_wishlist::{self, Change};

pub const PUBLIC_URL_KEY: &str = "PUBLIC_URL";
pub const SECRET_KEY: &str = "DISCORD_CLIENT_SECRET";
pub const ADDR_KEY: &str = "WEB_ADDR";
/// Only this computer can reach the server unless `WEB_ADDR` says otherwise.
pub const DEFAULT_ADDR: &str = "127.0.0.1:8080";

pub const SESSION_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const STATE_SECONDS: u64 = 10 * 60;
/// One player's oldest session is dropped past this many.
const MAX_SESSIONS_EACH: usize = 5;
/// Most sign-ins sent on to Discord in a minute, from everyone together.
const MAX_SIGNINS_A_MINUTE: usize = 30;
/// Most changes one player can make in a minute.
const MAX_CHANGES_A_MINUTE: usize = 60;
const MAX_BODY: usize = 1024;
/// Room for a pasted item, which is at most 4000 characters.
const MINUTE: Duration = Duration::from_secs(60);
const MAX_ITEM_BODY: usize = 32 * 1024;
/// Room for a pasted PoB code.
const MAX_BUILD_BODY: usize = 512 * 1024;

#[derive(Clone, PartialEq, Eq)]
pub struct WebConfig {
    /// The address people open, without a trailing slash.
    pub public_url: String,
    pub client_secret: String,
    pub addr: String,
}

/// None when sign-in isn't set up at all; an error when it's half set up or unsafe.
pub fn web_config<F>(get: F) -> Result<Option<WebConfig>, String>
where
    F: Fn(&str) -> Option<String>,
{
    let value = |name: &str| get(name).unwrap_or_default().trim().to_string();
    let (public_url, client_secret) = (value(PUBLIC_URL_KEY), value(SECRET_KEY));
    if public_url.is_empty() && client_secret.is_empty() {
        return Ok(None);
    }
    if public_url.is_empty() || client_secret.is_empty() {
        return Err(format!(
            "{PUBLIC_URL_KEY} and {SECRET_KEY} must both be set"
        ));
    }
    let bad = || {
        format!(
            "{PUBLIC_URL_KEY} must be an address like https://name.example.org, with nothing \
             after it (http is only allowed for localhost)"
        )
    };
    let url = url::Url::parse(&public_url).map_err(|_| bad())?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1"));
    let secure_enough = url.scheme() == "https" || (url.scheme() == "http" && local);
    let origin_only = url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    if !secure_enough || !origin_only {
        return Err(bad());
    }
    let addr = value(ADDR_KEY);
    Ok(Some(WebConfig {
        public_url: url.origin().ascii_serialization(),
        client_secret,
        addr: if addr.is_empty() {
            DEFAULT_ADDR.to_string()
        } else {
            addr
        },
    }))
}

impl WebConfig {
    /// The address to register in the Discord Developer Portal (OAuth2, Redirects).
    pub fn redirect_uri(&self) -> String {
        format!("{}/auth/callback", self.public_url)
    }

    fn secure(&self) -> bool {
        self.public_url.starts_with("https://")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Membership {
    /// On the server, with their display name.
    Member(String),
    NotMember,
    /// The bot doesn't have the server's member list right now.
    Unknown,
}

pub type Lookup<'a> = Pin<Box<dyn Future<Output = Result<i64, String>> + Send + 'a>>;
pub type Fetched<'a> =
    Pin<Box<dyn Future<Output = Result<Result<Loaded, PobError>, crate::state::Error>> + Send + 'a>>;
pub type Picture<'a> = Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>>;

/// What the server needs from Discord and the bot, so tests can stand in for both.
pub trait Backend: Send + Sync + 'static {
    /// Swap the code Discord sent back for the id of the person who signed in.
    fn discord_id<'a>(&'a self, code: &'a str) -> Lookup<'a>;
    fn membership(&self, user_id: i64) -> Membership;
    /// The player's key in data.json.
    fn player_key(&self, user_id: i64) -> Option<String>;
    /// The bot's Discord application id.
    fn client_id(&self) -> String;
    fn database(&self) -> &Mutex<Database>;
    /// A wishlist changed, so the list in Discord needs redrawing.
    fn wishlist_changed(&self);
    /// Read a build from a pasted link or PoB code. The inner error is for the player.
    fn load_build<'a>(&'a self, link_or_code: &'a str) -> Fetched<'a>;
    /// The picture for an item, if the catalog has one.
    fn find_picture<'a>(&'a self, item: &'a Item) -> Picture<'a>;
    /// Post a new showcase in Discord. False if there's no showcase channel.
    fn announce(&self, showcase_id: i64) -> bool;
    fn delete_message(&self, channel_id: u64, message_id: u64);
}

pub struct Web {
    cfg: WebConfig,
    site_dir: PathBuf,
    backend: Box<dyn Backend>,
    signins: Mutex<Vec<Instant>>,
    changes: Mutex<HashMap<i64, Vec<Instant>>>,
    adds: Mutex<HashMap<i64, Vec<Instant>>>,
    build_adds: Mutex<HashMap<i64, Vec<Instant>>>,
}

impl Web {
    pub fn new(cfg: WebConfig, site_dir: PathBuf, backend: Box<dyn Backend>) -> Arc<Self> {
        Arc::new(Self {
            cfg,
            site_dir,
            backend,
            signins: Mutex::default(),
            changes: Mutex::default(),
            adds: Mutex::default(),
            build_adds: Mutex::default(),
        })
    }

    fn cookie_name(&self, kind: &str) -> String {
        // "__Host-" makes the browser insist on https and this exact host.
        let prefix = if self.cfg.secure() { "__Host-" } else { "" };
        format!("{prefix}poe2bot_{kind}")
    }

    fn set_cookie(&self, kind: &str, value: &str, seconds: u64) -> HeaderValue {
        let secure = if self.cfg.secure() { "; Secure" } else { "" };
        let text = format!(
            "{}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={seconds}{secure}",
            self.cookie_name(kind)
        );
        HeaderValue::from_str(&text).expect("cookie values are hex")
    }

    fn cookie<'a>(&self, headers: &'a HeaderMap, kind: &str) -> Option<&'a str> {
        let name = self.cookie_name(kind);
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v)
    }

    fn start_session(&self, user_id: i64) -> Option<String> {
        let token = random_hex()?;
        let expires = chrono::Utc::now().timestamp() + SESSION_FOR.as_secs() as i64;
        let saved = lock_db(self.backend.database()).add_session(
            &token_hash(&token),
            user_id,
            expires,
            MAX_SESSIONS_EACH,
        );
        match saved {
            Ok(()) => Some(token),
            Err(e) => {
                tracing::error!("Couldn't save a website sign-in: {e}");
                None
            }
        }
    }

    /// The signed-in member's id and name. Someone who has left the server is signed out.
    pub fn signed_in(&self, headers: &HeaderMap) -> Option<(i64, String)> {
        let token = self.cookie(headers, "session")?;
        // Bound first, so the database is free again before anything else asks for it.
        let found = lock_db(self.backend.database()).session_user(&token_hash(token));
        let user_id = found
            .inspect_err(|e| tracing::error!("Couldn't check a website sign-in: {e}"))
            .ok()??;
        match self.backend.membership(user_id) {
            Membership::Member(name) => Some((user_id, name)),
            Membership::NotMember => {
                if let Err(e) = lock_db(self.backend.database()).remove_user_sessions(user_id) {
                    tracing::error!("Couldn't end a former member's sign-ins: {e}");
                }
                None
            }
            Membership::Unknown => None,
        }
    }

    fn allow_signin(&self) -> bool {
        let mut recent = self.signins.lock().unwrap_or_else(|e| e.into_inner());
        within(&mut recent, MAX_SIGNINS_A_MINUTE, MINUTE)
    }

    fn allow_change(&self, user_id: i64) -> bool {
        let mut changes = self.changes.lock().unwrap_or_else(|e| e.into_inner());
        let recent = changes.entry(user_id).or_default();
        within(recent, MAX_CHANGES_A_MINUTE, MINUTE)
    }

    fn allow_add(&self, user_id: i64) -> bool {
        let mut adds = self.adds.lock().unwrap_or_else(|e| e.into_inner());
        let recent = adds.entry(user_id).or_default();
        within(recent, web_showcase::MAX_ADDS_AN_HOUR, 60 * MINUTE)
    }

    fn allow_build_add(&self, user_id: i64) -> bool {
        let mut adds = self.build_adds.lock().unwrap_or_else(|e| e.into_inner());
        let recent = adds.entry(user_id).or_default();
        within(recent, web_builds::MAX_ADDS_AN_HOUR, 60 * MINUTE)
    }

    /// Whether the request came from our own page, so other websites can't act for someone.
    fn same_origin(&self, headers: &HeaderMap) -> bool {
        let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
        origin == Some(self.cfg.public_url.as_str())
    }
}

/// Count this attempt, unless there have been `most` in the last `period`.
fn within(recent: &mut Vec<Instant>, most: usize, period: Duration) -> bool {
    recent.retain(|at| at.elapsed() < period);
    let allowed = recent.len() < most;
    if allowed {
        recent.push(Instant::now());
    }
    allowed
}

fn problem(status: StatusCode, message: &str) -> Response {
    (status, axum::Json(json!({ "error": message }))).into_response()
}

fn signed_out() -> Response {
    problem(StatusCode::UNAUTHORIZED, "Please sign in again.")
}

fn broke(e: crate::state::Error) -> Response {
    tracing::error!("Website wishlist failed: {e}");
    problem(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Something went wrong. Please try again.",
    )
}

fn wishlist_reply(web: &Web, user_id: i64, note: &str) -> Response {
    match web_wishlist::rows(web.backend.database(), user_id, &web.site_dir) {
        Ok(items) => (
            [(header::CACHE_CONTROL, "no-store")],
            axum::Json(json!({ "items": items, "note": note })),
        )
            .into_response(),
        Err(e) => broke(e),
    }
}

async fn wishlist(State(web): State<Arc<Web>>, headers: HeaderMap) -> Response {
    match web.signed_in(&headers) {
        Some((user_id, _)) => wishlist_reply(&web, user_id, ""),
        None => signed_out(),
    }
}

async fn change_wishlist(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    // Only accepts a JSON content type, which a plain form on another site can't send.
    body: Result<axum::Json<Change>, JsonRejection>,
) -> Response {
    if !web.same_origin(&headers) {
        return problem(StatusCode::FORBIDDEN, "That didn't come from this site.");
    }
    let Some((user_id, _)) = web.signed_in(&headers) else {
        return signed_out();
    };
    let Ok(axum::Json(change)) = body else {
        return problem(StatusCode::BAD_REQUEST, "That change wasn't understood.");
    };
    if !web.allow_change(user_id) {
        return problem(
            StatusCode::TOO_MANY_REQUESTS,
            "That's a lot of changes. Wait a minute and try again.",
        );
    }
    match web_wishlist::apply(web.backend.database(), user_id, &change) {
        Ok(Ok(note)) => {
            web.backend.wishlist_changed();
            wishlist_reply(&web, user_id, &note)
        }
        Ok(Err(refused)) => problem(StatusCode::CONFLICT, refused.0),
        Err(e) => broke(e),
    }
}

#[derive(Deserialize)]
struct Typed {
    #[serde(default)]
    q: String,
}

async fn uniques(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    Query(typed): Query<Typed>,
) -> Response {
    if web.signed_in(&headers).is_none() {
        return signed_out();
    }
    let typed: String = typed.q.chars().take(60).collect();
    match web_wishlist::suggestions(web.backend.database(), &typed) {
        Ok(names) => axum::Json(json!({ "names": names })).into_response(),
        Err(e) => broke(e),
    }
}

/// What the database keeps of a session token, so a copy of it can't be used to sign in.
fn token_hash(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn random_hex() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn redirect(to: &str, cookies: &[HeaderValue]) -> Response {
    let Ok(to) = HeaderValue::from_str(to) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mut response = StatusCode::SEE_OTHER.into_response();
    let headers = response.headers_mut();
    headers.insert(header::LOCATION, to);
    for cookie in cookies {
        headers.append(header::SET_COOKIE, cookie.clone());
    }
    response
}

async fn login(State(web): State<Arc<Web>>) -> Response {
    let Some(state) = random_hex() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mut url = url::Url::parse("https://discord.com/oauth2/authorize").expect("fixed address");
    url.query_pairs_mut()
        .append_pair("client_id", &web.backend.client_id())
        .append_pair("response_type", "code")
        .append_pair("scope", "identify")
        .append_pair("redirect_uri", &web.cfg.redirect_uri())
        .append_pair("state", &state);
    redirect(
        url.as_str(),
        &[web.set_cookie("state", &state, STATE_SECONDS)],
    )
}

#[derive(Deserialize)]
struct Callback {
    code: Option<String>,
    state: Option<String>,
}

async fn callback(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    Query(query): Query<Callback>,
) -> Response {
    let forget = web.set_cookie("state", "", 0);
    let fail = |page: &str| redirect(&format!("/#{page}"), std::slice::from_ref(&forget));
    // Only the browser that started this sign-in has the matching cookie.
    let expected = web.cookie(&headers, "state").filter(|s| !s.is_empty());
    if expected.is_none() || expected != query.state.as_deref() {
        return fail("signin-failed");
    }
    // No code: they pressed Cancel on Discord's page.
    let Some(code) = query.code.as_deref() else {
        return fail("home");
    };
    if !web.allow_signin() {
        return fail("signin-failed");
    }
    let user_id = match web.backend.discord_id(code).await {
        Ok(id) => id,
        Err(e) => {
            tracing::warn!("Website sign-in failed: {e}");
            return fail("signin-failed");
        }
    };
    match web.backend.membership(user_id) {
        Membership::Member(_) => {}
        Membership::NotMember => return fail("signin-not-member"),
        Membership::Unknown => return fail("signin-failed"),
    }
    let Some(token) = web.start_session(user_id) else {
        return fail("signin-failed");
    };
    let session = web.set_cookie("session", &token, SESSION_FOR.as_secs());
    redirect("/#me", &[forget, session])
}

async fn logout(State(web): State<Arc<Web>>, headers: HeaderMap) -> Response {
    // Stops another website signing people out.
    if !web.same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Some(token) = web.cookie(&headers, "session") {
        let removed = lock_db(web.backend.database()).remove_session(&token_hash(token));
        // Don't say they're signed out while the sign-in still works.
        if let Err(e) = removed {
            return broke(e.into());
        }
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, web.set_cookie("session", "", 0));
    response
}

/// Who is looking at the page. Never includes a Discord id.
async fn me(State(web): State<Arc<Web>>, headers: HeaderMap) -> Response {
    let body = match web.signed_in(&headers) {
        Some((user_id, name)) => json!({
            "signedIn": true,
            "name": name,
            "player": web.backend.player_key(user_id),
        }),
        None => json!({ "signedIn": false }),
    };
    ([(header::CACHE_CONTROL, "no-store")], axum::Json(body)).into_response()
}

const NOT_UNDERSTOOD: &str = "That change wasn't understood.";
const TOO_FAST: &str = "That's a lot of changes. Wait a minute and try again.";

fn showcase_reply(web: &Web, user_id: i64, note: &str) -> Response {
    let key = web.backend.player_key(user_id).unwrap_or_default();
    match web_showcase::mine(web.backend.database(), user_id, &key, &web.site_dir) {
        Ok(items) => (
            [(header::CACHE_CONTROL, "no-store")],
            axum::Json(json!({ "items": items, "note": note })),
        )
            .into_response(),
        Err(e) => broke(e),
    }
}

async fn showcase(State(web): State<Arc<Web>>, headers: HeaderMap) -> Response {
    match web.signed_in(&headers) {
        Some((user_id, _)) => showcase_reply(&web, user_id, ""),
        None => signed_out(),
    }
}

/// The checks every request that sends something has to pass: our own page, a signed-in
/// member, understood JSON, and not too many.
fn accept<T>(
    web: &Web,
    headers: &HeaderMap,
    body: Result<axum::Json<T>, JsonRejection>,
) -> Result<(i64, T), Box<Response>> {
    if !web.same_origin(headers) {
        return Err(Box::new(problem(
            StatusCode::FORBIDDEN,
            "That didn't come from this site.",
        )));
    }
    let Some((user_id, _)) = web.signed_in(headers) else {
        return Err(Box::new(signed_out()));
    };
    let Ok(axum::Json(body)) = body else {
        return Err(Box::new(problem(StatusCode::BAD_REQUEST, NOT_UNDERSTOOD)));
    };
    if !web.allow_change(user_id) {
        return Err(Box::new(problem(StatusCode::TOO_MANY_REQUESTS, TOO_FAST)));
    }
    Ok((user_id, body))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Paste {
    text: String,
}

async fn preview_showcase(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    body: Result<axum::Json<Paste>, JsonRejection>,
) -> Response {
    let (user_id, paste) = match accept(&web, &headers, body) {
        Ok(accepted) => accepted,
        Err(response) => return *response,
    };
    let key = web.backend.player_key(user_id).unwrap_or_default();
    match web_showcase::preview(&paste.text, &key, &web.site_dir) {
        Ok(item) => axum::Json(json!({ "item": item })).into_response(),
        Err(why) => problem(StatusCode::CONFLICT, &why),
    }
}

async fn change_showcase(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    body: Result<axum::Json<web_showcase::Change>, JsonRejection>,
) -> Response {
    let (user_id, change) = match accept(&web, &headers, body) {
        Ok(accepted) => accepted,
        Err(response) => return *response,
    };
    let db = web.backend.database();
    match change {
        web_showcase::Change::Add {
            text,
            note,
            source,
            post,
        } => {
            let item = match web_showcase::read(&text) {
                Ok(item) => item,
                Err(why) => return problem(StatusCode::CONFLICT, &why),
            };
            let note = match web_showcase::clean_note(&note) {
                Ok(note) => note,
                Err(refused) => return problem(StatusCode::CONFLICT, refused.0),
            };
            if !web.allow_add(user_id) {
                return problem(
                    StatusCode::TOO_MANY_REQUESTS,
                    "You've added a lot of items. Try again later.",
                );
            }
            let picture = web.backend.find_picture(&item).await.unwrap_or_default();
            let id = match web_showcase::add(db, user_id, &text, &source, &note, &picture) {
                Ok(id) => id,
                Err(e) => return broke(e),
            };
            let said = match post {
                false => "Added to your showcase.",
                true if web.backend.announce(id) => {
                    "Added to your showcase. It'll appear in Discord in a moment."
                }
                true => "Added to your showcase. There's no showcase channel to post it in.",
            };
            showcase_reply(&web, user_id, said)
        }
        web_showcase::Change::Note { id, note } => {
            match web_showcase::set_note(db, user_id, id, &note) {
                Ok(Ok(())) => showcase_reply(&web, user_id, "Note saved."),
                Ok(Err(refused)) => problem(StatusCode::CONFLICT, refused.0),
                Err(e) => broke(e),
            }
        }
        web_showcase::Change::Remove { id } => match web_showcase::remove(db, user_id, id) {
            Ok(Ok(message)) => {
                if let Some((channel, message)) = message {
                    web.backend.delete_message(channel, message);
                }
                showcase_reply(&web, user_id, "Removed from your showcase.")
            }
            Ok(Err(refused)) => problem(StatusCode::CONFLICT, refused.0),
            Err(e) => broke(e),
        },
    }
}

fn builds_reply(web: &Web, user_id: i64, note: &str, added: Option<i64>) -> Response {
    match web_builds::mine(web.backend.database(), user_id) {
        Ok(items) => (
            [(header::CACHE_CONTROL, "no-store")],
            axum::Json(json!({ "items": items, "note": note, "added": added })),
        )
            .into_response(),
        Err(e) => broke(e),
    }
}

async fn builds(State(web): State<Arc<Web>>, headers: HeaderMap) -> Response {
    match web.signed_in(&headers) {
        Some((user_id, _)) => builds_reply(&web, user_id, "", None),
        None => signed_out(),
    }
}

async fn change_builds(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    body: Result<axum::Json<web_builds::Change>, JsonRejection>,
) -> Response {
    let (user_id, change) = match accept(&web, &headers, body) {
        Ok(accepted) => accepted,
        Err(response) => return *response,
    };
    let db = web.backend.database();
    let done = match change {
        web_builds::Change::Add { link, name } => {
            if !web.allow_build_add(user_id) {
                return problem(
                    StatusCode::TOO_MANY_REQUESTS,
                    "You've added a lot of builds. Try again later.",
                );
            }
            let loaded = match web.backend.load_build(&link).await {
                Ok(Ok(loaded)) => loaded,
                Ok(Err(why)) => return problem(StatusCode::CONFLICT, &why.0),
                Err(e) => return broke(e),
            };
            web_builds::add(db, user_id, &loaded, &name).map(|(id, note)| Ok((note, Some(id))))
        }
        other => web_builds::apply(db, user_id, &other).map(|r| r.map(|note| (note, None))),
    };
    match done {
        Ok(Ok((note, added))) => {
            web.backend.wishlist_changed();
            builds_reply(&web, user_id, &note, added)
        }
        Ok(Err(refused)) => problem(StatusCode::CONFLICT, refused.0),
        Err(e) => broke(e),
    }
}

fn farms_reply(web: &Web, user_id: i64, note: &str) -> Response {
    match web_farms::mine(web.backend.database(), user_id) {
        Ok(farms) => (
            [(header::CACHE_CONTROL, "no-store")],
            axum::Json(json!({ "farms": farms, "note": note })),
        )
            .into_response(),
        Err(e) => broke(e),
    }
}

async fn farms(State(web): State<Arc<Web>>, headers: HeaderMap) -> Response {
    match web.signed_in(&headers) {
        Some((user_id, _)) => farms_reply(&web, user_id, ""),
        None => signed_out(),
    }
}

async fn change_farms(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    body: Result<axum::Json<web_farms::Change>, JsonRejection>,
) -> Response {
    let (user_id, change) = match accept(&web, &headers, body) {
        Ok(accepted) => accepted,
        Err(response) => return *response,
    };
    match web_farms::apply(web.backend.database(), user_id, &change) {
        Ok(Ok(note)) => farms_reply(&web, user_id, &note),
        Ok(Err(refused)) => problem(StatusCode::CONFLICT, refused.0),
        Err(e) => broke(e),
    }
}

#[derive(Deserialize)]
struct Since {
    /// When the data the page has was made, in milliseconds.
    since: Option<i64>,
}

/// The bot's own copy of data.json, which is newer than Cloudflare's until the next upload
/// lands. Only for members, as every ask counts towards Cloudflare's daily limit.
async fn live_data(
    State(web): State<Arc<Web>>,
    headers: HeaderMap,
    Query(have): Query<Since>,
) -> Response {
    if web.signed_in(&headers).is_none() {
        return signed_out();
    }
    let Ok(bytes) = tokio::fs::read(web.site_dir.join("data.json")).await else {
        return problem(StatusCode::SERVICE_UNAVAILABLE, "The data isn't ready yet.");
    };
    let no_store = (header::CACHE_CONTROL, "no-store");
    if have.since.is_some_and(|since| made_at(&bytes) == Some(since)) {
        return (StatusCode::NO_CONTENT, [no_store]).into_response();
    }
    ([no_store, (header::CONTENT_TYPE, "application/json")], bytes).into_response()
}

/// A data.json's `generated_at`, in milliseconds.
fn made_at(bytes: &[u8]) -> Option<i64> {
    #[derive(Deserialize)]
    struct Stamp {
        generated_at: String,
    }
    let stamp: Stamp = serde_json::from_slice(bytes).ok()?;
    let at = chrono::DateTime::parse_from_rfc3339(&stamp.generated_at).ok()?;
    Some(at.timestamp_millis())
}

/// The site folder, serving only the files publishing would upload.
async fn site_file(State(web): State<Arc<Web>>, uri: Uri) -> Response {
    let path = match uri.path() {
        "/" => "index.html",
        p => p.trim_start_matches('/'),
    };
    let Some(file) = crate::publish::public_file(&web.site_dir, path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Ok(bytes) = tokio::fs::read(file).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let kind = match path.rsplit_once('.').map(|(_, e)| e) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("ttf") => "font/ttf",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    };
    let mut response = ([(header::CONTENT_TYPE, kind)], bytes).into_response();
    if path == "data.json" {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    }
    response
}

/// The headers in the `/*` block of a Cloudflare `_headers` file.
fn shared_headers(file: &str) -> Vec<(HeaderName, HeaderValue)> {
    file.lines()
        .skip_while(|line| line.trim_end() != "/*")
        .skip(1)
        .take_while(|line| line.starts_with(char::is_whitespace))
        .filter_map(|line| line.trim().split_once(": "))
        .filter_map(|(n, v)| Some((n.parse().ok()?, v.parse().ok()?)))
        .collect()
}

/// Add the headers Cloudflare takes from `_headers` to every response.
async fn security_headers(mut response: Response) -> Response {
    response
        .headers_mut()
        .extend(shared_headers(crate::site::HEADERS));
    response
}

pub fn router(web: Arc<Web>) -> Router {
    Router::new()
        .route("/auth/login", get(login))
        .route("/auth/callback", get(callback))
        .route("/auth/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/wishlist", get(wishlist).post(change_wishlist))
        .route("/api/uniques", get(uniques))
        .route("/api/data", get(live_data))
        .route("/api/farms", get(farms).post(change_farms))
        .route(
            "/api/builds",
            get(builds)
                .post(change_builds)
                .layer(DefaultBodyLimit::max(MAX_BUILD_BODY)),
        )
        .route(
            "/api/showcase",
            get(showcase)
                .post(change_showcase)
                .layer(DefaultBodyLimit::max(MAX_ITEM_BODY)),
        )
        .route(
            "/api/showcase/preview",
            post(preview_showcase).layer(DefaultBodyLimit::max(MAX_ITEM_BODY)),
        )
        .fallback(get(site_file))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(axum::middleware::map_response(security_headers))
        .with_state(web)
}

/// Serve until the bot stops.
pub async fn serve(web: Arc<Web>) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(&web.cfg.addr).await?;
    tracing::info!(
        "Website with sign-in at {} (listening on {}). Discord redirect address: {}",
        web.cfg.public_url,
        web.cfg.addr,
        web.cfg.redirect_uri()
    );
    axum::serve(listener, router(web)).await
}

/// The real Discord and bot behind the server.
pub struct BotBackend {
    cfg: WebConfig,
    client_id: String,
    http: reqwest::Client,
    ctx: serenity::all::Context,
    data: crate::state::BotData,
}

impl BotBackend {
    pub fn new(
        cfg: WebConfig,
        client_id: String,
        ctx: serenity::all::Context,
        data: crate::state::BotData,
    ) -> reqwest::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            cfg,
            client_id,
            http,
            ctx,
            data,
        })
    }
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
}

#[derive(Deserialize)]
struct DiscordUser {
    id: String,
}

impl Backend for BotBackend {
    fn discord_id<'a>(&'a self, code: &'a str) -> Lookup<'a> {
        Box::pin(async move {
            // Errors are logged, so keep addresses out of them.
            let say = |e: reqwest::Error| e.without_url().to_string();
            let redirect_uri = self.cfg.redirect_uri();
            let token: Token = self
                .http
                .post("https://discord.com/api/oauth2/token")
                .basic_auth(&self.client_id, Some(&self.cfg.client_secret))
                .form(&[
                    ("grant_type", "authorization_code"),
                    ("code", code),
                    ("redirect_uri", redirect_uri.as_str()),
                ])
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(say)?
                .json()
                .await
                .map_err(say)?;
            // Used once to learn who they are, then dropped.
            let user: DiscordUser = self
                .http
                .get("https://discord.com/api/users/@me")
                .bearer_auth(&token.access_token)
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(say)?
                .json()
                .await
                .map_err(say)?;
            user.id
                .parse::<i64>()
                .map_err(|_| "Discord sent an unreadable user id".to_string())
        })
    }

    fn membership(&self, user_id: i64) -> Membership {
        let guild_id = self.data.guild_id;
        if user_id <= 0 || guild_id == 0 {
            return Membership::NotMember;
        }
        let Some(guild) = self.ctx.cache.guild(serenity::all::GuildId::new(guild_id)) else {
            return Membership::Unknown;
        };
        let id = serenity::all::UserId::new(user_id as u64);
        match guild.members.get(&id) {
            Some(member) => Membership::Member(member.display_name().to_string()),
            // Not everyone has arrived yet.
            None if (guild.members.len() as u64) < guild.member_count => Membership::Unknown,
            None => Membership::NotMember,
        }
    }

    fn player_key(&self, user_id: i64) -> Option<String> {
        let salt = crate::site::key_salt(&self.data.db()).ok()?;
        Some(crate::site::player_key(&salt, user_id))
    }

    fn client_id(&self) -> String {
        self.client_id.clone()
    }

    fn database(&self) -> &Mutex<Database> {
        &self.data.db
    }

    fn wishlist_changed(&self) {
        let (ctx, data) = (self.ctx.clone(), self.data.clone());
        tokio::spawn(async move { data.refresh_list(&ctx).await });
    }

    fn load_build<'a>(&'a self, link_or_code: &'a str) -> Fetched<'a> {
        Box::pin(crate::commands::builds::load_build(
            &self.data.http,
            Some(link_or_code),
            None::<&serenity::all::Attachment>,
        ))
    }

    fn find_picture<'a>(&'a self, item: &'a Item) -> Picture<'a> {
        Box::pin(std::future::ready(crate::showcase::find_picture(
            &self.data.db(),
            item,
        )))
    }

    fn announce(&self, showcase_id: i64) -> bool {
        let Some(channel) = crate::commands::showcase::showcase_channel(&self.data.db) else {
            return false;
        };
        let (ctx, data) = (self.ctx.clone(), self.data.clone());
        // Drawing the card takes a few seconds, so the page doesn't wait for it.
        tokio::spawn(async move {
            let posted = crate::commands::showcase::announce(&ctx, &data, channel, showcase_id);
            if let Err(e) = posted.await {
                tracing::warn!("Showcase {showcase_id}: couldn't post it from the website: {e}");
            }
        });
        true
    }

    fn delete_message(&self, channel_id: u64, message_id: u64) {
        let http = self.ctx.http.clone();
        tokio::spawn(async move {
            let channel = serenity::all::ChannelId::new(channel_id);
            let message = serenity::all::MessageId::new(message_id);
            if let Err(e) = channel.delete_message(&http, message).await {
                tracing::debug!("Couldn't delete the showcase message: {e}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: i64 = 123456789012345678;

    struct Fake(Arc<Mutex<Membership>>, Mutex<Database>);

    impl Backend for Fake {
        fn discord_id<'a>(&'a self, code: &'a str) -> Lookup<'a> {
            Box::pin(async move {
                match code {
                    "good" => Ok(ID),
                    _ => Err("bad code".to_string()),
                }
            })
        }
        fn membership(&self, _: i64) -> Membership {
            self.0.lock().unwrap().clone()
        }
        fn player_key(&self, _: i64) -> Option<String> {
            Some("p0123456789".to_string())
        }
        fn client_id(&self) -> String {
            "42".to_string()
        }
        fn database(&self) -> &Mutex<Database> {
            &self.1
        }
        fn wishlist_changed(&self) {}
        fn load_build<'a>(&'a self, link_or_code: &'a str) -> Fetched<'a> {
            Box::pin(async move {
                Ok(crate::pob::parse_pob(link_or_code).map(|parsed| Loaded {
                    parsed,
                    source: link_or_code.to_string(),
                    link: None,
                }))
            })
        }
        fn find_picture<'a>(&'a self, _: &'a Item) -> Picture<'a> {
            Box::pin(async { None })
        }
        fn announce(&self, _: i64) -> bool {
            true
        }
        fn delete_message(&self, _: u64, _: u64) {}
    }

    fn config(url: &str, secret: &str) -> Result<Option<WebConfig>, String> {
        web_config(|name| match name {
            PUBLIC_URL_KEY => Some(url.to_string()),
            SECRET_KEY => Some(secret.to_string()),
            _ => None,
        })
    }

    #[test]
    fn the_data_stamp_is_read_in_milliseconds() {
        let data = br#"{"generated_at":"1970-01-01T00:00:02Z","items":[]}"#;
        assert_eq!(made_at(data), Some(2000));
        assert_eq!(made_at(b"data.json"), None);
    }

    #[test]
    fn a_sign_in_survives_a_restart() {
        let path = std::env::temp_dir().join(format!("poe2bot-{}.db", random_hex().unwrap()));
        let open = || {
            let db = Database::open(path.to_str().unwrap()).unwrap();
            let member = Arc::new(Mutex::new(Membership::Member("Lar Ping".to_string())));
            let cfg = config("http://localhost:8080", "s").unwrap().unwrap();
            let fake = Fake(member, Mutex::new(db));
            Web::new(cfg, PathBuf::new(), Box::new(fake))
        };
        let before = open();
        let token = before.start_session(ID).unwrap();
        // Only the hash is kept.
        let db = lock_db(before.backend.database());
        assert_eq!(db.session_user(&token).unwrap(), None);
        drop(db);
        drop(before);

        let after = open();
        let mut headers = HeaderMap::new();
        let cookie = format!("{}={token}", after.cookie_name("session"));
        headers.insert(header::COOKIE, cookie.parse().unwrap());
        assert_eq!(after.signed_in(&headers).map(|s| s.0), Some(ID));
        drop(after);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn config_is_off_complete_or_refused() {
        assert!(config("", "").unwrap().is_none());
        assert!(config("http://localhost:8080", "").is_err());
        assert!(config("", "s").is_err());
        for bad in [
            "http://board.example.org",
            "https://board.example.org/path",
            "https://user@board.example.org",
            "ftp://localhost",
            "not an address",
        ] {
            assert!(config(bad, "s").is_err(), "{bad}");
        }
        let local = config("http://localhost:8080/", "s").unwrap().unwrap();
        assert_eq!(local.redirect_uri(), "http://localhost:8080/auth/callback");
        assert_eq!(local.addr, DEFAULT_ADDR);
        assert!(config("https://board.example.org", "s").unwrap().is_some());
    }

    #[test]
    fn only_the_shared_headers_block_is_copied() {
        let names: Vec<String> = shared_headers(crate::site::HEADERS)
            .iter()
            .map(|(n, _)| n.to_string())
            .collect();
        assert_eq!(
            names,
            [
                "content-security-policy",
                "x-content-type-options",
                "referrer-policy"
            ]
        );
    }

    struct Server {
        base: String,
        http: reqwest::Client,
        membership: Arc<Mutex<Membership>>,
        dir: PathBuf,
    }

    impl Drop for Server {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    async fn server() -> Server {
        let dir = std::env::temp_dir().join(format!("poe2bot-web-{}", random_hex().unwrap()));
        std::fs::create_dir_all(dir.join("img/items")).unwrap();
        for name in ["index.html", "data.json", "_headers", "poe2bot.db", ".env"] {
            std::fs::write(dir.join(name), name).unwrap();
        }
        std::fs::write(dir.join("img/items/a-ring.png"), "png").unwrap();
        let membership = Arc::new(Mutex::new(Membership::Member("Lar Ping".to_string())));
        let cfg = config("http://localhost:8080", "s").unwrap().unwrap();
        use crate::commands::testutil::{db, hh_entry};
        let catalog = db();
        crate::state::lock_db(&catalog)
            .replace_catalog(&[hh_entry()])
            .unwrap();
        let fake = Fake(membership.clone(), catalog);
        let web = Web::new(cfg, dir.clone(), Box::new(fake));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router(web)).await.unwrap() });
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        Server {
            base,
            http,
            membership,
            dir,
        }
    }

    impl Server {
        async fn get(&self, path: &str, cookie: &str) -> reqwest::Response {
            let request = self.http.get(format!("{}{path}", self.base));
            request.header("cookie", cookie).send().await.unwrap()
        }

        /// Goes through sign-in and returns where it ended up and the session cookie.
        async fn sign_in(&self, code: &str) -> (String, Option<String>) {
            let start = self.get("/auth/login", "").await;
            let to = url::Url::parse(header_of(&start, "location")).unwrap();
            let state = to.query_pairs().find(|(k, _)| k == "state").unwrap().1;
            let cookie = first_pair(header_of(&start, "set-cookie"));
            let path = format!("/auth/callback?code={code}&state={state}");
            let done = self.get(&path, &cookie).await;
            let session = done
                .headers()
                .get_all("set-cookie")
                .iter()
                .map(|v| first_pair(v.to_str().unwrap()))
                .find(|c| c.starts_with("poe2bot_session="));
            (header_of(&done, "location").to_string(), session)
        }

        async fn who(&self, cookie: &str) -> serde_json::Value {
            self.get("/api/me", cookie).await.json().await.unwrap()
        }
    }

    fn header_of<'a>(response: &'a reqwest::Response, name: &str) -> &'a str {
        response.headers()[name].to_str().unwrap()
    }

    fn first_pair(cookie: &str) -> String {
        cookie.split(';').next().unwrap().to_string()
    }

    #[tokio::test]
    async fn a_member_can_sign_in_and_out() {
        let s = server().await;
        assert_eq!(s.who("").await, json!({ "signedIn": false }));
        let (to, session) = s.sign_in("good").await;
        assert_eq!(to, "/#me");
        let session = session.unwrap();
        assert!(!session.contains(&ID.to_string()));
        assert_eq!(
            s.who(&session).await,
            json!({ "signedIn": true, "name": "Lar Ping", "player": "p0123456789" })
        );
        let out = |origin: &str| {
            s.http
                .post(format!("{}/auth/logout", s.base))
                .header("cookie", session.clone())
                .header("origin", origin.to_string())
                .send()
        };
        assert_eq!(out("https://evil.example").await.unwrap().status(), 403);
        assert_eq!(s.who(&session).await["signedIn"], true);
        assert_eq!(out("http://localhost:8080").await.unwrap().status(), 204);
        assert_eq!(s.who(&session).await["signedIn"], false);
    }

    #[tokio::test]
    async fn sign_in_needs_the_matching_state() {
        let s = server().await;
        for (path, cookie) in [
            ("/auth/callback?code=good&state=abc", ""),
            ("/auth/callback?code=good&state=abc", "poe2bot_state=def"),
            ("/auth/callback?code=good", "poe2bot_state="),
        ] {
            let done = s.get(path, cookie).await;
            assert_eq!(header_of(&done, "location"), "/#signin-failed", "{path}");
        }
    }

    #[tokio::test]
    async fn outsiders_and_bad_codes_get_no_session() {
        let s = server().await;
        assert_eq!(
            s.sign_in("nope").await,
            ("/#signin-failed".to_string(), None)
        );
        *s.membership.lock().unwrap() = Membership::NotMember;
        assert_eq!(
            s.sign_in("good").await,
            ("/#signin-not-member".to_string(), None)
        );
    }

    #[tokio::test]
    async fn leaving_the_server_ends_the_session_for_good() {
        let s = server().await;
        let session = s.sign_in("good").await.1.unwrap();
        // A gap in the member list only hides the sign-in for a moment.
        *s.membership.lock().unwrap() = Membership::Unknown;
        assert_eq!(s.who(&session).await["signedIn"], false);
        *s.membership.lock().unwrap() = Membership::Member("Back".to_string());
        assert_eq!(s.who(&session).await["signedIn"], true);
        *s.membership.lock().unwrap() = Membership::NotMember;
        assert_eq!(s.who(&session).await["signedIn"], false);
        *s.membership.lock().unwrap() = Membership::Member("Back".to_string());
        assert_eq!(s.who(&session).await["signedIn"], false);
    }

    #[tokio::test]
    async fn changes_need_a_session_our_own_page_and_json() {
        let s = server().await;
        let session = s.sign_in("good").await.1.unwrap();
        let ours = "http://localhost:8080";
        let post = |cookie: &str, origin: &str, kind: &str, body: String| {
            s.http
                .post(format!("{}/api/wishlist", s.base))
                .header("cookie", cookie.to_string())
                .header("origin", origin.to_string())
                .header("content-type", kind.to_string())
                .body(body)
                .send()
        };
        let add = r#"{"action":"add","unique":"Headhunter","core":true}"#.to_string();
        let json = "application/json";
        let cases = [
            ("", ours, json, add.clone(), 401),
            (&session, "https://evil.example", json, add.clone(), 403),
            (&session, ours, "text/plain", add.clone(), 400),
            // The page can't say whose wishlist to change.
            (
                &session,
                ours,
                json,
                r#"{"action":"add","unique":"Headhunter","owner":1}"#.to_string(),
                400,
            ),
            (&session, ours, json, "x".repeat(5000), 400),
        ];
        for (cookie, origin, kind, body, status) in cases {
            let got = post(cookie, origin, kind, body).await.unwrap();
            assert_eq!(got.status(), status);
        }
        let mine = || async { s.get("/api/wishlist", &session).await.json().await };
        let before: serde_json::Value = mine().await.unwrap();
        assert_eq!(before["items"], json!([]));
        let added = post(&session, ours, json, add).await.unwrap();
        assert_eq!(added.status(), 200);
        let after: serde_json::Value = mine().await.unwrap();
        assert_eq!(after["items"][0]["name"], "Headhunter");
        assert_eq!(s.get("/api/wishlist", "").await.status(), 401);
        assert_eq!(s.get("/api/uniques?q=head", "").await.status(), 401);
    }

    #[tokio::test]
    async fn a_member_can_preview_add_and_remove_an_item() {
        let s = server().await;
        let session = s.sign_in("good").await.1.unwrap();
        let post = |path: &str, origin: &str, body: serde_json::Value| {
            s.http
                .post(format!("{}{path}", s.base))
                .header("cookie", session.clone())
                .header("origin", origin.to_string())
                .json(&body)
                .send()
        };
        let ours = "http://localhost:8080";
        // Longer than the small limit other requests have.
        let text = format!(
            "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\n{}",
            "+56 to maximum Life\n".repeat(100)
        );
        let add = json!({ "action": "add", "text": text, "source": "dropped", "post": true });
        for path in ["/api/showcase", "/api/showcase/preview"] {
            let got = post(path, "https://evil.example", add.clone())
                .await
                .unwrap();
            assert_eq!(got.status(), 403, "{path}");
        }
        let seen = post("/api/showcase/preview", ours, json!({ "text": text }))
            .await
            .unwrap();
        assert_eq!(seen.status(), 200);
        for n in 0..web_showcase::MAX_ADDS_AN_HOUR {
            let got = post("/api/showcase", ours, add.clone()).await.unwrap();
            assert_eq!(got.status(), 200, "{n}");
        }
        let one_more = post("/api/showcase", ours, add).await.unwrap();
        assert_eq!(one_more.status(), 429);
        let listed: serde_json::Value =
            s.get("/api/showcase", &session).await.json().await.unwrap();
        assert_eq!(listed["items"][0]["item"]["name"], "Headhunter");
        let id = listed["items"][0]["id"].clone();
        let gone = post(
            "/api/showcase",
            ours,
            json!({ "action": "remove", "id": id }),
        )
        .await
        .unwrap();
        assert_eq!(gone.status(), 200);
        assert_eq!(s.get("/api/showcase", "").await.status(), 401);
    }

    #[tokio::test]
    async fn only_members_get_the_live_data() {
        let s = server().await;
        assert_eq!(s.get("/api/data", "").await.status(), 401);
        let cookie = s.sign_in("good").await.1.unwrap();
        let stamped = r#"{"generated_at":"1970-01-01T00:00:02Z"}"#;
        std::fs::write(s.dir.join("data.json"), stamped).unwrap();
        for path in ["/api/data", "/api/data?since=1000"] {
            let got = s.get(path, &cookie).await;
            assert_eq!(header_of(&got, "cache-control"), "no-store");
            assert_eq!(got.text().await.unwrap(), stamped, "{path}");
        }
        assert_eq!(s.get("/api/data?since=2000", &cookie).await.status(), 204);
    }

    #[tokio::test]
    async fn only_website_files_are_served() {
        let s = server().await;
        for path in ["/", "/data.json", "/img/items/a-ring.png"] {
            let got = s.get(path, "").await;
            assert_eq!(got.status(), 200, "{path}");
            assert!(got.headers().contains_key("content-security-policy"));
        }
        for path in [
            "/poe2bot.db",
            "/.env",
            "/_headers",
            "/img/items/../../.env",
            "/img/items/%2e%2e%2f.env",
            "/img/other/a-ring.png",
            "/api/nothing",
        ] {
            assert_eq!(s.get(path, "").await.status(), 404, "{path}");
        }
    }
}
