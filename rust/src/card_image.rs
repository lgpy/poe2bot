//! A picture of an item's website card, for posting showcases and found uniques in Discord.
//!
//! The website's own page is served from memory on this machine, holding just the one
//! showcase, and a headless Chrome, Edge or Chromium takes a picture of its card. Nothing waits for the
//! published site, and the picture always matches the site's design.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::Command;
use tokio_tungstenite::tungstenite::Message;

use crate::db::Showcase;
use crate::icons::{class_assets_dir, class_icon_files};
use crate::site::{self, Images, Rows};
use crate::sources::fetch_image;
use crate::state::{Data, Error, lock_db};

/// The card's width in page pixels. Wider than on the site, so the picture is less tall:
/// Discord shrinks tall pictures, which makes the text small.
const CARD_WIDTH: u32 = 440;
/// Pixels in the picture per page pixel, to keep the text sharp.
const SCALE: u32 = 2;
/// Give up (and post the text card instead) after this long.
const TIME_LIMIT: Duration = Duration::from_secs(20);

/// Path under the page's address -> (content type, contents).
type Files = HashMap<String, (&'static str, Vec<u8>)>;

/// A PNG of showcase `id`'s card. None, with a warning in the log, if it can't be made.
pub async fn render(data: &Data, id: i64, poster_name: &str) -> Option<Vec<u8>> {
    let made = async {
        let mut rows = Rows::load(&lock_db(&data.db))?;
        rows.showcases.retain(|s| s.id == id);
        let entry = rows.showcases.pop().ok_or("the showcase isn't saved")?;
        draw(data, rows, entry, poster_name, None).await
    };
    warn_on_failure(&format!("Showcase {id}"), made.await)
}

/// A PNG of the card for a found unique, which isn't saved as a showcase: `entry` is only
/// used to draw it. The card says "found" where a showcase says "crafted" or "dropped".
pub async fn render_found(data: &Data, entry: Showcase, poster_name: &str) -> Option<Vec<u8>> {
    let made = async {
        let rows = Rows::load(&lock_db(&data.db))?;
        draw(data, rows, entry, poster_name, Some("found")).await
    };
    warn_on_failure("Found unique", made.await)
}

fn warn_on_failure(what: &str, made: Result<Vec<u8>, Error>) -> Option<Vec<u8>> {
    made.map_err(|e| tracing::warn!("{what}: couldn't draw the card picture: {e}"))
        .ok()
}

async fn draw(
    data: &Data,
    rows: Rows,
    entry: Showcase,
    poster_name: &str,
    label: Option<&str>,
) -> Result<Vec<u8>, Error> {
    let files = page_files(data, rows, entry, poster_name, label).await?;
    let browser = find_browser().ok_or("Chrome, Edge or Chromium isn't installed")?;
    screenshot(&browser, files).await
}

/// The website, with a `data.json` whose only showcase is `entry`. `label` replaces the
/// card's "crafted" or "dropped".
async fn page_files(
    data: &Data,
    mut rows: Rows,
    entry: Showcase,
    poster_name: &str,
    label: Option<&str>,
) -> Result<Files, Error> {
    let owner = entry.owner_id;
    let picture_url = entry.image_url.clone();
    rows.showcases = vec![entry];
    // The card needs the poster's builds (for the class icon) and nobody else's anything.
    rows.roster.retain(|r| r.owner_id == owner);
    rows.needs.clear();
    rows.farms.clear();
    rows.found.clear();

    let mut files = Files::new();
    let mut images = Images::default();
    for (slug, url) in site::showcase_images(&rows) {
        if url == picture_url
            && let Some(bytes) = fetch_image(Some(&data.http), &url).await
        {
            files.insert(site::item_image_path(&slug), ("image/png", bytes));
            images.items.insert(slug);
        }
    }
    for (class, bytes) in class_icon_files(class_assets_dir()) {
        files.insert(site::class_icon_path(&class), ("image/png", bytes));
        images.classes.insert(class);
    }
    let now = chrono::Utc::now().to_rfc3339();
    let mut snapshot = site::build_snapshot(&rows, &images, &|_| poster_name.to_string(), &|_| None, &now);
    if let (Some(label), Some(shown)) = (label, snapshot.showcase.first_mut()) {
        shown.source = label.into();
    }
    files.insert(
        "data.json".into(),
        ("application/json", serde_json::to_vec(&snapshot)?),
    );
    for (name, bytes) in site::FONTS {
        let kind = if name.ends_with(".ttf") { "font/ttf" } else { "font/woff2" };
        files.insert(name.into(), (kind, bytes.to_vec()));
    }
    for (name, kind, text) in [
        ("index.html", "text/html; charset=utf-8", include_str!("../site/dist/index.html")),
        ("app.js", "text/javascript", include_str!("../site/dist/app.js")),
        ("app.css", "text/css", include_str!("../site/dist/app.css")),
    ] {
        files.insert(name.into(), (kind, text.as_bytes().to_vec()));
    }
    Ok(files)
}

// --- the page server ----------------------------------------------------------

async fn serve(listener: TcpListener, files: Arc<Files>) {
    while let Ok((stream, _)) = listener.accept().await {
        let files = files.clone();
        tokio::spawn(async move {
            if let Err(e) = answer(stream, &files).await {
                tracing::debug!("Card picture page: {e}");
            }
        });
    }
}

async fn answer(mut stream: TcpStream, files: &Files) -> std::io::Result<()> {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() < 16 * 1024 {
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            return Ok(()); // a spare connection the browser never used
        }
        request.extend_from_slice(&chunk[..n]);
    }
    let request = String::from_utf8_lossy(&request);
    let target = request.split_whitespace().nth(1).unwrap_or("/");
    let path = target.split(['?', '#']).next().unwrap_or("").trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    let (status, kind, body) = match files.get(path) {
        Some((kind, body)) => ("200 OK", *kind, body.as_slice()),
        None => ("404 Not Found", "text/plain", &b""[..]),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.shutdown().await
}

// --- the browser --------------------------------------------------------------

fn find_browser() -> Option<PathBuf> {
    if cfg!(windows) {
        find_windows_browser()
    } else {
        find_on_path(&std::env::var_os("PATH")?)
    }
}

fn find_windows_browser() -> Option<PathBuf> {
    let roots = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let programs = [
        r"Google\Chrome\Application\chrome.exe",
        r"Microsoft\Edge\Application\msedge.exe",
    ];
    programs.iter().find_map(|program| {
        roots
            .iter()
            .filter_map(std::env::var_os)
            .map(|root| Path::new(&root).join(program))
            .find(|p| p.is_file())
    })
}

/// Linux (and the Docker image): the first Chromium or Chrome found in `path`.
fn find_on_path(path: &std::ffi::OsStr) -> Option<PathBuf> {
    let programs = ["chromium", "chromium-browser", "google-chrome", "google-chrome-stable"];
    programs.iter().find_map(|program| {
        std::env::split_paths(path)
            .map(|dir| dir.join(program))
            .find(|p| p.is_file())
    })
}

/// Set to `1` only where the browser's own sandbox can't start, as inside the Docker image.
const NO_SANDBOX_KEY: &str = "CHROME_NO_SANDBOX";

/// Extra browser arguments for this machine.
fn container_args(no_sandbox: Option<&str>) -> &'static [&'static str] {
    if no_sandbox == Some("1") {
        // Containers also give /dev/shm very little room.
        &["--no-sandbox", "--disable-dev-shm-usage"]
    } else {
        &[]
    }
}

/// A throwaway browser profile folder, deleted when done.
struct Profile(PathBuf);

impl Profile {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("poe2bot-card-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    /// The browser lets go of its files shortly after it exits, so try a few times.
    async fn remove(self) {
        for _ in 0..10 {
            if std::fs::remove_dir_all(&self.0).is_ok() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        tracing::debug!("Card picture: couldn't delete {}", self.0.display());
    }
}

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>;

/// Send one DevTools command and wait for its result, skipping events.
async fn call(socket: &mut Socket, id: u32, method: &str, params: Value) -> Result<Value, Error> {
    let command = json!({ "id": id, "method": method, "params": params });
    socket.send(Message::Text(command.to_string())).await?;
    while let Some(message) = socket.next().await {
        let Message::Text(text) = message? else {
            continue;
        };
        let reply: Value = serde_json::from_str(&text)?;
        if reply["id"] == id {
            return match reply.get("error") {
                Some(e) => Err(format!("{method}: {e}").into()),
                None => Ok(reply["result"].clone()),
            };
        }
    }
    Err("the browser closed the connection".into())
}

/// The DevTools address of the browser's open page, once it has started.
async fn page_socket(profile: &Path) -> Result<String, Error> {
    let port_file = profile.join("DevToolsActivePort");
    loop {
        let port = std::fs::read_to_string(&port_file)
            .ok()
            .and_then(|s| s.lines().next().and_then(|l| l.parse::<u16>().ok()));
        if let Some(port) = port {
            let list: Value = reqwest::get(format!("http://127.0.0.1:{port}/json/list"))
                .await?
                .json()
                .await?;
            let page = list
                .as_array()
                .and_then(|a| a.iter().find(|t| t["type"] == "page"))
                .and_then(|t| t["webSocketDebuggerUrl"].as_str());
            if let Some(url) = page {
                return Ok(url.to_string());
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Waits for the card, widens it, waits for its fonts and pictures, and says where it is.
/// Run in the page.
const FIND_CARD: &str = "(async () => {
  const wait = () => new Promise((done) => setTimeout(done, 100));
  let card;
  while (!(card = document.querySelector('article.tip'))) await wait();
  card.style.width = 'WIDTHpx';
  card.style.justifySelf = 'start';
  card.style.borderRadius = '0';
  await document.fonts.ready;
  await Promise.all([...card.querySelectorAll('img')].map((i) => i.decode().catch(() => {})));
  await wait();
  const box = card.getBoundingClientRect();
  return { x: box.x + scrollX, y: box.y + scrollY, width: box.width, height: box.height };
})()";

async fn screenshot(browser: &Path, files: Files) -> Result<Vec<u8>, Error> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let page = format!("http://127.0.0.1:{}/#showcase", listener.local_addr()?.port());
    // Both are stopped when dropped, so a time-out leaves nothing running.
    let mut server = tokio::task::JoinSet::new();
    server.spawn(serve(listener, Arc::new(files)));

    let profile = Profile::new()?;
    let mut user_data = std::ffi::OsString::from("--user-data-dir=");
    user_data.push(&profile.0);
    let mut child = Command::new(browser)
        .args([
            "--headless=new",
            "--remote-debugging-port=0",
            "--no-first-run",
            "--disable-extensions",
            "--disable-gpu",
            "--hide-scrollbars",
            "--lang=en-GB",
        ])
        .args(container_args(std::env::var(NO_SANDBOX_KEY).ok().as_deref()))
        .arg(user_data)
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;

    // The browser is stopped and its folder deleted however the picture turns out.
    let taken = tokio::time::timeout(TIME_LIMIT, take(&profile.0, page)).await;
    if let Err(e) = child.kill().await {
        tracing::debug!("Card picture: couldn't stop the browser: {e}");
    }
    profile.remove().await;
    taken?
}

/// Drive the browser: open the page and take a picture of the card.
async fn take(profile: &Path, page: String) -> Result<Vec<u8>, Error> {
    let address = page_socket(profile).await?;
    let (mut socket, _) = tokio_tungstenite::connect_async(address).await?;
    call(
        &mut socket,
        1,
        "Emulation.setDeviceMetricsOverride",
        json!({ "width": 1280, "height": 1400, "deviceScaleFactor": SCALE, "mobile": false }),
    )
    .await?;
    call(
        &mut socket,
        2,
        "Emulation.setEmulatedMedia",
        json!({ "features": [{ "name": "prefers-color-scheme", "value": "dark" }] }),
    )
    .await?;
    call(&mut socket, 3, "Page.navigate", json!({ "url": page })).await?;
    let found = call(
        &mut socket,
        4,
        "Runtime.evaluate",
        json!({
            "expression": FIND_CARD.replace("WIDTH", &CARD_WIDTH.to_string()),
            "awaitPromise": true,
            "returnByValue": true,
        }),
    )
    .await?;
    let mut clip = found["result"]["value"].clone();
    if !clip["height"].is_number() {
        return Err(format!("the card wasn't found: {found}").into());
    }
    clip["scale"] = json!(1);
    let shot = call(
        &mut socket,
        5,
        "Page.captureScreenshot",
        json!({ "format": "png", "clip": clip, "captureBeyondViewport": true }),
    )
    .await?;
    // Closing it this way also stops the browser's helper processes.
    if let Err(e) = call(&mut socket, 6, "Browser.close", json!({})).await {
        tracing::debug!("Card picture: {e}");
    }
    let png = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        shot["data"].as_str().ok_or("no picture came back")?,
    )?;
    Ok(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::sources::ReqwestHttp;

    #[test]
    fn finds_chromium_on_the_path() {
        let dir = std::env::temp_dir().join(format!("poe2bot-path-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = std::env::join_paths([dir.join("empty"), dir.clone()]).unwrap();
        assert_eq!(find_on_path(&path), None);
        std::fs::write(dir.join("chromium"), "").unwrap();
        assert_eq!(find_on_path(&path), Some(dir.join("chromium")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_sandbox_stays_on_unless_asked() {
        assert!(container_args(None).is_empty());
        assert!(container_args(Some("0")).is_empty());
        assert!(container_args(Some("1")).contains(&"--no-sandbox"));
    }

    /// Needs Chrome, Edge or Chromium, and the internet for fonts and the item picture, so it only runs
    /// when asked: `cargo test --lib draws_a_real_card -- --ignored`. CARD_OUT saves the PNG.
    #[tokio::test]
    #[ignore]
    async fn draws_a_real_card() {
        let dir = std::env::temp_dir().join(format!("poe2bot-card-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = Database::open(dir.join("t.db").to_str().unwrap()).unwrap();
        let item = r#"Item Class: Quivers
Rarity: Unique
Cadiro's Gambit
Primed Quiver
--------
Requires: Level 66
--------
Item Level: 79
--------
8% increased Attack Speed (implicit)
--------
Each Arrow fired is a Crescendo, Splinter, Reversing, Diamond, Covetous, or Blunt Arrow
--------
"One can never fully eliminate Chance, but with the right
machinations, all the outcomes may be turned in your favour..."
- Cadiro Perandus
--------
Can only be equipped if you are wielding a Bow."#;
        let picture = "https://www.poe2wiki.net/images/3/3d/Cadiro%27s_Gambit_inventory_icon.png";
        let id = db.add_showcase(1, item, "dropped", "A test note", picture).unwrap();
        let data = Data::new(db, ReqwestHttp::new().unwrap(), 1, None);
        let png = render(&data, id, "Test Player").await.expect("no picture");
        assert!(png.starts_with(b"\x89PNG"));
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        assert_eq!(width, CARD_WIDTH * SCALE);
        if let Ok(out) = std::env::var("CARD_OUT") {
            std::fs::write(out, &png).unwrap();
        }
        let entry = lock_db(&data.db).showcases(1).unwrap().remove(0);
        let png = render_found(&data, entry, "Test Player").await.expect("no found picture");
        assert!(png.starts_with(b"\x89PNG"));
        if let Ok(out) = std::env::var("CARD_OUT") {
            std::fs::write(out, &png).unwrap();
        }
        drop(data);
        let _ = std::fs::remove_dir_all(dir);
    }
}
