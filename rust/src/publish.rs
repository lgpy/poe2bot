//! Publish the website folder to Cloudflare Pages with wrangler, after each site update.
//!
//! Enabled only when `.env` sets all of `CLOUDFLARE_PAGES_PROJECT`, `CLOUDFLARE_API_TOKEN` and
//! `CLOUDFLARE_ACCOUNT_ID`. Needs Node.js (`npx`) on PATH. The site ends up at
//! `https://<project>.pages.dev`.
//!
//! Safety:
//! - wrangler never sees `SITE_DIR` itself: each deploy copies an allowlist of files (the page,
//!   its script, `data.json`, `_headers`, the fonts and `img/{items,mech,classes,site,avatars,guide}/<slug>.png`, plus the GIFs in `img/guide/`) into a
//!   freshly wiped staging folder and deploys that. With `BACKEND_URL` set it also writes the
//!   Pages Function (`_worker.js` and `_routes.json`) there, never copying either from
//!   `SITE_DIR`.
//! - wrangler runs with a cleared environment plus a short allowlist (so it never sees
//!   `DISCORD_TOKEN`); the Cloudflare token and account id are passed as variables, never on
//!   the command line.
//! - The project name and the staging path are validated, because Windows' `cmd /C` re-parses
//!   the command line.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tokio::io::{AsyncRead, AsyncReadExt};

/// Pinned so a wrangler release can't change behaviour under the bot.
pub const WRANGLER: &str = "wrangler@4.166.0";
/// A deploy taking longer than this is killed.
pub const DEPLOY_TIMEOUT: Duration = Duration::from_secs(3 * 60);
/// After a failed deploy, unchanged site passes retry it at most this often.
pub const RETRY_EVERY: Duration = Duration::from_secs(10 * 60);
/// How many lines of wrangler output are logged when a deploy fails.
pub const TAIL_LINES: usize = 5;
/// Only the end of wrangler's output is kept.
const MAX_OUTPUT: usize = 64 * 1024;

pub const PROJECT_KEY: &str = "CLOUDFLARE_PAGES_PROJECT";
pub const TOKEN_KEY: &str = "CLOUDFLARE_API_TOKEN";
pub const ACCOUNT_KEY: &str = "CLOUDFLARE_ACCOUNT_ID";
/// The bot's own server, which the published site's sign-in and My page requests go to.
pub const BACKEND_KEY: &str = "BACKEND_URL";

const WORKER: &str = include_str!("../site/worker.js");
const BACKEND_PLACEHOLDER: &str = "__BACKEND_URL__";
/// The only requests that run the Function.
const ROUTES: &str = r#"{"version":1,"include":["/auth/*","/api/*"],"exclude":[]}"#;

/// Environment variables wrangler (and npx / node / cmd) may see, besides the Cloudflare ones.
pub const CHILD_ENV: [&str; 10] = [
    "PATH",
    "PATHEXT",
    "SystemRoot",
    "ComSpec",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "HOME",
];

/// Top-level files copied to the staging folder.
pub const STAGED_FILES: [&str; 11] = [
    "index.html",
    "app.js",
    "app.css",
    "data.json",
    "_headers",
    crate::site::FONTS[0].0,
    crate::site::FONTS[1].0,
    crate::site::FONTS[2].0,
    crate::site::FONTS[3].0,
    crate::site::FONTS[4].0,
    crate::site::FONTS[5].0,
];
/// Picture folders (under `img/`) copied to the staging folder.
pub const STAGED_IMAGE_DIRS: [&str; 6] = ["items", "mech", "classes", "site", "avatars", "guide"];
/// The one picture folder that may also hold GIFs: the home page's command animations.
const GIF_DIR: &str = "guide";

/// Cloudflare Pages settings. `Debug` never shows the token.
#[derive(Clone, PartialEq, Eq)]
pub struct PagesConfig {
    pub project: String,
    pub account_id: String,
    pub token: String,
}

impl std::fmt::Debug for PagesConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PagesConfig")
            .field("project", &self.project)
            .field("account_id", &"<set>")
            .field("token", &"<hidden>")
            .finish()
    }
}

/// Publishing settings, or the names of the missing keys (never their values).
pub fn pages_config<F>(get: F) -> Result<PagesConfig, Vec<&'static str>>
where
    F: Fn(&str) -> Option<String>,
{
    let val = |k: &str| get(k).unwrap_or_default().trim().to_string();
    let (project, token, account_id) = (val(PROJECT_KEY), val(TOKEN_KEY), val(ACCOUNT_KEY));
    let missing: Vec<&'static str> = [
        (PROJECT_KEY, &project),
        (TOKEN_KEY, &token),
        (ACCOUNT_KEY, &account_id),
    ]
    .into_iter()
    .filter(|(_, v)| v.is_empty())
    .map(|(k, _)| k)
    .collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    Ok(PagesConfig {
        project,
        account_id,
        token,
    })
}

/// `BACKEND_URL` as an origin, None when unset. Only a plain https address is accepted: it is
/// written into the Function, and sign-in cookies travel to it.
pub fn backend_url<F>(get: F) -> Result<Option<String>, String>
where
    F: Fn(&str) -> Option<String>,
{
    let value = get(BACKEND_KEY).unwrap_or_default().trim().to_string();
    if value.is_empty() {
        return Ok(None);
    }
    url::Url::parse(&value)
        .ok()
        .filter(|u| {
            u.scheme() == "https"
                && u.host_str().is_some()
                && u.path() == "/"
                && u.query().is_none()
                && u.fragment().is_none()
                && u.username().is_empty()
                && u.password().is_none()
        })
        .map(|u| u.origin().ascii_serialization())
        // The URL parser lets a few characters into host names that could end a JS string.
        .filter(|o| {
            o.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b":/.-[]".contains(&c))
        })
        .map(Some)
        .ok_or_else(|| {
            format!(
                "{BACKEND_KEY} must be an address like https://name.example.org, with nothing                  after it"
            )
        })
}

/// Add the Pages Function to a staged site. `backend` must come from `backend_url`.
fn write_function(out: &Path, backend: &str) -> std::io::Result<()> {
    std::fs::write(
        out.join("_worker.js"),
        WORKER.replace(BACKEND_PLACEHOLDER, backend),
    )?;
    std::fs::write(out.join("_routes.json"), ROUTES)
}

/// `^[a-z0-9][a-z0-9-]{0,57}$`: a Cloudflare Pages project name, and safe on a command line.
pub fn valid_project(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 58
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// A path that `cmd /C` can pass through unchanged: none of `& | ^ % " < >`.
pub fn cmd_safe_path(path: &Path) -> bool {
    !path
        .to_string_lossy()
        .chars()
        .any(|c| matches!(c, '&' | '|' | '^' | '%' | '"' | '<' | '>'))
}

/// Program and arguments for the deploy. Windows runs `npx` (a .cmd script) through `cmd /C`.
pub fn deploy_command(deploy_dir: &Path, project: &str, windows: bool) -> (String, Vec<String>) {
    let mut args: Vec<String> = vec![
        "-y".into(),
        WRANGLER.into(),
        "pages".into(),
        "deploy".into(),
        deploy_dir.to_string_lossy().into_owned(),
        "--project-name".into(),
        project.into(),
        "--branch".into(),
        "main".into(),
        "--commit-dirty=true".into(),
    ];
    if windows {
        let mut all = vec!["/C".to_string(), "npx".to_string()];
        all.append(&mut args);
        ("cmd".into(), all)
    } else {
        ("npx".into(), args)
    }
}

/// The whole environment wrangler gets: the allowlisted variables that are set, the Cloudflare
/// credentials from `cfg`, and metrics off.
pub fn child_env<F>(cfg: &PagesConfig, get: F) -> Vec<(String, String)>
where
    F: Fn(&str) -> Option<String>,
{
    let mut env: Vec<(String, String)> = CHILD_ENV
        .iter()
        .filter_map(|k| get(k).map(|v| (k.to_string(), v)))
        .collect();
    env.push((TOKEN_KEY.into(), cfg.token.clone()));
    env.push((ACCOUNT_KEY.into(), cfg.account_id.clone()));
    env.push(("WRANGLER_SEND_METRICS".into(), "false".into()));
    env
}

/// `<slug>.png` with a slug of `[a-z0-9-]`.
fn is_png_slug(name: &str) -> bool {
    name.strip_suffix(".png").is_some_and(is_slug)
}

/// Not empty, and only `[a-z0-9-]`.
fn is_slug(stem: &str) -> bool {
    !stem.is_empty()
        && stem
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

/// A regular file (not a symlink, not a folder).
fn plain_file(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_file())
}

/// A real folder (not a symlink).
fn plain_dir(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_dir())
}

/// The file to serve for a request path, if it's one publishing would upload. `_headers` is
/// settings for Cloudflare, not a page.
pub fn public_file(site_dir: &Path, path: &str) -> Option<std::path::PathBuf> {
    if path != "_headers" && STAGED_FILES.contains(&path) {
        let file = site_dir.join(path);
        return plain_file(&file).then_some(file);
    }
    let (folder, name) = path.strip_prefix("img/")?.split_once('/')?;
    let gif = folder == GIF_DIR && name.strip_suffix(".gif").is_some_and(is_slug);
    if !STAGED_IMAGE_DIRS.contains(&folder) || !(is_png_slug(name) || gif) {
        return None;
    }
    let dir = site_dir.join("img").join(folder);
    let file = dir.join(name);
    (plain_dir(&dir) && plain_file(&file)).then_some(file)
}

/// Wipe `out` and copy only the allowlisted site files into it. Returns how many were copied.
/// Fails if the page or its data is missing (nothing worth deploying).
pub fn stage_site(site_dir: &Path, out: &Path) -> std::io::Result<usize> {
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::create_dir_all(out)?;
    let mut copied = 0;
    for name in STAGED_FILES {
        let src = site_dir.join(name);
        if plain_file(&src) {
            std::fs::copy(&src, out.join(name))?;
            copied += 1;
        } else if name == "index.html" || name == "data.json" {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("{} is missing", src.display()),
            ));
        }
    }
    for folder in STAGED_IMAGE_DIRS {
        let src_dir = site_dir.join("img").join(folder);
        if !plain_dir(&src_dir) {
            continue;
        }
        let dst_dir = out.join("img").join(folder);
        std::fs::create_dir_all(&dst_dir)?;
        for entry in std::fs::read_dir(&src_dir)?.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let src = entry.path();
            let gif = folder == GIF_DIR && name.strip_suffix(".gif").is_some_and(is_slug);
            if (is_png_slug(name) || gif) && plain_file(&src) {
                std::fs::copy(&src, dst_dir.join(name))?;
                copied += 1;
            }
        }
    }
    Ok(copied)
}

/// Remove ANSI escape sequences (CSI `ESC [ ... final`, OSC `ESC ] ... BEL/ST`, and two-byte
/// escapes).
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                // parameters / intermediates until a final byte in @..~
                for d in chars.by_ref() {
                    if ('@'..='~').contains(&d) {
                        break;
                    }
                }
            }
            Some(']') => {
                // until BEL or ESC \
                while let Some(d) = chars.next() {
                    if d == '\u{7}' {
                        break;
                    }
                    if d == '\u{1b}' {
                        if chars.peek() == Some(&'\\') {
                            chars.next();
                        }
                        break;
                    }
                }
            }
            _ => {} // two-byte escape (or a lone ESC at the end): dropped
        }
    }
    out
}

/// Strip ANSI codes and replace any secret (at least 4 chars long) with `***`.
pub fn scrub(s: &str, secrets: &[&str]) -> String {
    let mut out = strip_ansi(s);
    for secret in secrets {
        if secret.len() >= 4 {
            out = out.replace(secret, "***");
        }
    }
    out
}

/// The last `n` non-blank lines; for carriage-return progress lines, only the final state.
pub fn tail(s: &str, n: usize) -> String {
    let lines: Vec<&str> = s
        .lines()
        .map(|l| l.rsplit('\r').find(|p| !p.trim().is_empty()).unwrap_or(""))
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

#[derive(Debug, Default)]
struct RunState {
    running: bool,
    pending: bool,
    /// The last deploy failed (or crashed).
    last_failed: bool,
    /// When the last deploy finished.
    last_attempt: Option<Instant>,
}

/// Clears `running` if a deploy loop ends without reaching its normal exit (a panic, or the
/// task being dropped), so later updates can still publish.
struct RunningGuard<'a> {
    publisher: &'a Publisher,
    armed: bool,
}

impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            let mut s = self.publisher.lock();
            s.running = false;
            s.pending = false;
            s.last_failed = true;
            s.last_attempt = Some(Instant::now());
        }
    }
}

/// Runs deploys one at a time; a request during a deploy queues exactly one more.
pub struct Publisher {
    cfg: PagesConfig,
    site_dir: PathBuf,
    work_dir: PathBuf,
    /// Where the Pages Function sends sign-in and My page requests, if there is one.
    backend: Option<String>,
    state: Mutex<RunState>,
}

impl Publisher {
    /// Fails (with a message for the log) if the project name or the staging path can't be
    /// used safely.
    pub fn new(cfg: PagesConfig, site_dir: PathBuf, work_dir: PathBuf) -> Result<Self, String> {
        if !valid_project(&cfg.project) {
            return Err(format!(
                "{PROJECT_KEY} must be lowercase letters, digits and '-' (at most 58), got {:?}",
                cfg.project
            ));
        }
        let p = Self {
            cfg,
            site_dir,
            work_dir,
            backend: None,
            state: Mutex::new(RunState::default()),
        };
        if !cmd_safe_path(&p.out_dir()) {
            return Err(format!(
                "the publishing folder {} contains one of & | ^ % \" < >; move the bot to a \
                 plainer folder",
                p.out_dir().display()
            ));
        }
        Ok(p)
    }

    /// Include the Pages Function in every deploy. `backend` must come from `backend_url`.
    pub fn with_backend(mut self, backend: Option<String>) -> Self {
        self.backend = backend;
        self
    }

    pub fn url(&self) -> String {
        format!("https://{}.pages.dev", self.cfg.project)
    }

    /// The staging folder that is actually deployed.
    pub fn out_dir(&self) -> PathBuf {
        self.work_dir.join("out")
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, RunState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Mark a deploy as wanted. Returns true if the caller should run the deploy loop, false if
    /// one is already running (it will run once more when it finishes).
    fn claim(&self) -> bool {
        let mut s = self.lock();
        if s.running {
            s.pending = true;
            false
        } else {
            s.running = true;
            s.pending = false;
            true
        }
    }

    /// After a deploy: true if another was requested meanwhile (and is now claimed).
    fn again(&self) -> bool {
        let mut s = self.lock();
        if s.pending {
            s.pending = false;
            true
        } else {
            s.running = false;
            false
        }
    }

    fn finished(&self, ok: bool, at: Instant) {
        let mut s = self.lock();
        s.last_failed = !ok;
        s.last_attempt = Some(at);
    }

    /// True when the last deploy failed, none is running, and `RETRY_EVERY` has passed.
    pub fn retry_due(&self, now: Instant) -> bool {
        let s = self.lock();
        !s.running
            && s.last_failed
            && s.last_attempt
                .is_none_or(|t| now.saturating_duration_since(t) >= RETRY_EVERY)
    }

    /// Deploy now, or queue one more if a deploy is already running. Never fails.
    pub async fn request(&self) {
        if !self.claim() {
            return;
        }
        let mut guard = RunningGuard {
            publisher: self,
            armed: true,
        };
        loop {
            self.deploy_once().await;
            if !self.again() {
                guard.armed = false;
                break;
            }
        }
    }

    async fn deploy_once(&self) {
        let result = self.run().await;
        self.finished(result.is_ok(), Instant::now());
        match result {
            Ok(()) => tracing::info!("Site published to Cloudflare ({})", self.url()),
            Err(msg) => tracing::error!("Publishing the site to Cloudflare failed: {msg}"),
        }
    }

    fn clean(&self, text: &str) -> String {
        tail(
            &scrub(text, &[&self.cfg.token, &self.cfg.account_id]),
            TAIL_LINES,
        )
    }

    async fn run(&self) -> Result<(), String> {
        let out = self.out_dir();
        let staged = stage_site(&self.site_dir, &out).and_then(|n| {
            if let Some(backend) = &self.backend {
                write_function(&out, backend)?;
            }
            Ok(n)
        });
        let n = staged.map_err(|e| format!("couldn't prepare {}: {e}", out.display()))?;
        tracing::debug!("Staged {n} site files in {}", out.display());
        let (program, args) = deploy_command(&out, &self.cfg.project, cfg!(windows));
        let mut cmd = tokio::process::Command::new(&program);
        cmd.args(&args)
            .current_dir(&self.work_dir)
            .env_clear()
            .envs(child_env(&self.cfg, |k| std::env::var(k).ok()))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(unix)]
        cmd.process_group(0);
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("couldn't start {program} (is Node.js installed?): {e}"))?;
        let pid = child.id();
        let stdout = child.stdout.take().map(|s| tokio::spawn(read_tail(s)));
        let stderr = child.stderr.take().map(|s| tokio::spawn(read_tail(s)));

        let waited = tokio::select! {
            r = child.wait() => Some(r),
            _ = tokio::time::sleep(DEPLOY_TIMEOUT) => None,
        };
        let status = match waited {
            Some(r) => r.map_err(|e| format!("couldn't run wrangler: {e}"))?,
            None => {
                // Kill the whole tree while the parent is still alive (its pid can't have been
                // reused yet), then the parent itself.
                kill_tree(pid).await;
                let _ = child.kill().await;
                return Err(format!(
                    "wrangler took longer than {} s and was stopped",
                    DEPLOY_TIMEOUT.as_secs()
                ));
            }
        };
        if status.success() {
            return Ok(());
        }
        let mut text = collect(stdout).await;
        text.push('\n');
        text.push_str(&collect(stderr).await);
        Err(format!(
            "wrangler exited with {status}:\n{}",
            self.clean(&text)
        ))
    }
}

/// Read a pipe to the end, keeping only the last `MAX_OUTPUT` bytes.
async fn read_tail<R: AsyncRead + Unpin>(mut r: R) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    while let Ok(n) = r.read(&mut chunk).await {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() > MAX_OUTPUT {
            buf.drain(..buf.len() - MAX_OUTPUT);
        }
    }
    buf
}

async fn collect(task: Option<tokio::task::JoinHandle<Vec<u8>>>) -> String {
    let Some(task) = task else {
        return String::new();
    };
    match tokio::time::timeout(Duration::from_secs(5), task).await {
        Ok(Ok(bytes)) => String::from_utf8_lossy(&bytes).into_owned(),
        _ => String::new(),
    }
}

#[cfg(windows)]
async fn kill_tree(pid: Option<u32>) {
    if let Some(pid) = pid {
        let _ = tokio::process::Command::new("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
    }
}

/// The child leads its own process group (`process_group(0)`), so kill the whole group.
#[cfg(unix)]
async fn kill_tree(pid: Option<u32>) {
    if let Some(pid) = pid {
        let _ = tokio::process::Command::new("kill")
            .args(["-KILL", "--", &format!("-{pid}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
    }
}

#[cfg(not(any(windows, unix)))]
async fn kill_tree(_pid: Option<u32>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn the_docker_image_installs_the_same_wrangler() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Dockerfile");
        let dockerfile = std::fs::read_to_string(path).unwrap();
        assert!(dockerfile.contains(&format!("RUN npx -y {WRANGLER} --version")));
    }

    fn get(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    fn cfg(project: &str) -> PagesConfig {
        PagesConfig {
            project: project.into(),
            account_id: "acc-456".into(),
            token: "tok-123".into(),
        }
    }

    fn publisher() -> Publisher {
        Publisher::new(
            cfg("p"),
            PathBuf::from("site"),
            PathBuf::from(".wrangler-work"),
        )
        .unwrap()
    }

    #[test]
    fn enabled_only_with_all_three_keys() {
        let all = [
            (PROJECT_KEY, " fat-ark-board "),
            (TOKEN_KEY, "tok-123"),
            (ACCOUNT_KEY, "acc-456"),
        ];
        assert_eq!(pages_config(get(&all)), Ok(cfg("fat-ark-board")));
        assert_eq!(pages_config(get(&all[1..])), Err(vec![PROJECT_KEY]));
        assert_eq!(
            pages_config(get(&[(PROJECT_KEY, "p"), (TOKEN_KEY, "  ")])),
            Err(vec![TOKEN_KEY, ACCOUNT_KEY])
        );
        assert_eq!(
            pages_config(get(&[])),
            Err(vec![PROJECT_KEY, TOKEN_KEY, ACCOUNT_KEY])
        );
    }

    #[test]
    fn backend_url_is_off_a_plain_https_origin_or_refused() {
        let read = |value: &str| backend_url(get(&[(BACKEND_KEY, value)]));
        assert_eq!(backend_url(get(&[])), Ok(None));
        assert_eq!(read("  "), Ok(None));
        assert_eq!(
            read(" https://Poe2.Example.org/ "),
            Ok(Some("https://poe2.example.org".to_string()))
        );
        for bad in [
            "poe2.example.org",
            "http://poe2.example.org",
            "http://localhost:8080",
            "https://poe2.example.org/path",
            "https://poe2.example.org?q",
            "https://user@poe2.example.org",
            "https://a\"b.example.org",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_function_gets_the_address_and_only_two_routes() {
        let dir = TmpDir::new("function");
        write_function(&dir.0, "https://poe2.example.org").unwrap();
        assert_eq!(files_under(&dir.0), ["_routes.json", "_worker.js"]);
        let worker = std::fs::read_to_string(dir.0.join("_worker.js")).unwrap();
        assert!(worker.contains("const BACKEND = \"https://poe2.example.org\";"));
        assert!(!worker.contains(BACKEND_PLACEHOLDER));
        let routes: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.0.join("_routes.json")).unwrap())
                .unwrap();
        assert_eq!(routes["include"], serde_json::json!(["/auth/*", "/api/*"]));
    }

    #[test]
    fn debug_hides_the_token() {
        let s = format!("{:?}", cfg("p"));
        assert!(!s.contains("tok-123") && !s.contains("acc-456"), "{s}");
    }

    #[test]
    fn project_names_and_paths_are_validated() {
        for ok in ["fat-ark-board", "a", "0x", &"a".repeat(58)] {
            assert!(valid_project(ok), "{ok}");
        }
        for bad in [
            "",
            "-lead",
            "Upper",
            "a b",
            "a&calc",
            "a|b",
            "a_b",
            "a\"b",
            &"a".repeat(59),
            "caf\u{e9}",
        ] {
            assert!(!valid_project(bad), "{bad}");
        }
        assert!(cmd_safe_path(Path::new(
            r"C:\Users\player\poe2bot\.wrangler-work\out"
        )));
        assert!(cmd_safe_path(Path::new("/srv/my bot/out")));
        for bad in ["C:\\a&b", "x|y", "x^y", "%PATH%", "a\"b", "a<b", "a>b"] {
            assert!(!cmd_safe_path(Path::new(bad)), "{bad}");
        }
        assert!(
            Publisher::new(cfg("Bad Name"), PathBuf::from("site"), PathBuf::from("w")).is_err()
        );
        assert!(Publisher::new(cfg("ok"), PathBuf::from("site"), PathBuf::from("a&b")).is_err());
        assert!(publisher().out_dir().ends_with("out"));
    }

    #[test]
    fn deploy_command_per_os() {
        let dir = Path::new("C:/bot/.wrangler-work/out");
        let tail = [
            "-y",
            "wrangler@4.166.0",
            "pages",
            "deploy",
            "C:/bot/.wrangler-work/out",
            "--project-name",
            "fat-ark-board",
            "--branch",
            "main",
            "--commit-dirty=true",
        ];
        let (prog, args) = deploy_command(dir, "fat-ark-board", false);
        assert_eq!(prog, "npx");
        assert_eq!(args, tail);
        let (prog, args) = deploy_command(dir, "fat-ark-board", true);
        assert_eq!(prog, "cmd");
        assert_eq!(args[..2], ["/C", "npx"]);
        assert_eq!(args[2..], tail);
        assert!(
            !args
                .iter()
                .any(|a| a.contains("force") || a.contains("tok-"))
        );
    }

    #[test]
    fn child_env_is_an_allowlist() {
        let parent = get(&[
            ("PATH", "C:\\node"),
            ("SystemRoot", "C:\\Windows"),
            ("APPDATA", "C:\\Users\\x\\AppData\\Roaming"),
            ("DISCORD_TOKEN", "discord-secret"),
            ("GUILD_ID", "1"),
            ("CLOUDFLARE_API_TOKEN", "from-parent"),
        ]);
        let env = child_env(&cfg("p"), parent);
        let map: HashMap<&str, &str> = env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(map["PATH"], "C:\\node");
        assert_eq!(map["SystemRoot"], "C:\\Windows");
        assert_eq!(map[TOKEN_KEY], "tok-123"); // from the config, not the parent
        assert_eq!(map[ACCOUNT_KEY], "acc-456");
        assert_eq!(map["WRANGLER_SEND_METRICS"], "false");
        assert!(!map.contains_key("DISCORD_TOKEN") && !map.contains_key("GUILD_ID"));
        assert!(!env.iter().any(|(_, v)| v.contains("discord-secret")));
        // unset allowlisted vars are simply left out
        assert!(!map.contains_key("HOME") && !map.contains_key("TEMP"));
        let allowed: Vec<&str> = CHILD_ENV
            .iter()
            .copied()
            .chain([TOKEN_KEY, ACCOUNT_KEY, "WRANGLER_SEND_METRICS"])
            .collect();
        assert!(env.iter().all(|(k, _)| allowed.contains(&k.as_str())));
    }

    struct TmpDir(PathBuf);
    impl TmpDir {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "poe2bot-publish-{tag}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            TmpDir(p)
        }
    }
    impl Drop for TmpDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn files_under(dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    let rel = p
                        .strip_prefix(dir)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(rel);
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn staging_copies_only_the_allowlist() {
        let root = TmpDir::new("stage");
        let site = root.0.join("site");
        let out = root.0.join("work").join("out");
        // a SITE_DIR full of things that must never be published
        for (path, body) in [
            ("index.html", "page"),
            ("app.js", "js"),
            ("app.css", "css"),
            ("data.json", "{}"),
            ("_headers", "/*"),
            ("fontin-smallcaps.ttf", "font"),
            ("spectral-400.woff2", "font"),
            ("other.ttf", "x"),
            ("other.woff2", "x"),
            (".env", "DISCORD_TOKEN=x"),
            ("poe2bot.db", "db"),
            ("notes.txt", "x"),
            // only the bot's own copy of the Function is ever uploaded
            ("_worker.js", "x"),
            ("_routes.json", "x"),
            (".git/config", "x"),
            ("img/items/headhunter.png", "png"),
            ("img/items/Bad Name.png", "png"),
            ("img/items/evil.png.exe", "x"),
            ("img/items/.hidden.png", "x"),
            ("img/mech/breach.png", "png"),
            ("img/guide/builds.gif", "gif"),
            ("img/guide/builds.png", "png"),
            ("img/guide/Bad Name.gif", "gif"),
            ("img/items/sneaky.gif", "gif"),
            ("img/classes/monk.png", "png"),
            ("img/other/x.png", "png"),
            ("img/items/sub/deep.png", "png"),
            ("img/stray.png", "png"),
        ] {
            let p = site.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        }
        // leftovers from a previous deploy are wiped
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(out.join("old.txt"), "x").unwrap();

        let n = stage_site(&site, &out).unwrap();
        let want = [
            "_headers",
            "app.css",
            "app.js",
            "data.json",
            "fontin-smallcaps.ttf",
            "img/classes/monk.png",
            "img/guide/builds.gif",
            "img/guide/builds.png",
            "img/items/headhunter.png",
            "img/mech/breach.png",
            "index.html",
            "spectral-400.woff2",
        ];
        assert_eq!(files_under(&out), want);
        assert_eq!(n, want.len());
        assert_eq!(
            std::fs::read_to_string(out.join("data.json")).unwrap(),
            "{}"
        );
    }

    #[test]
    fn staging_needs_the_page_and_data() {
        let root = TmpDir::new("stage-missing");
        let site = root.0.join("site");
        std::fs::create_dir_all(&site).unwrap();
        std::fs::write(site.join("index.html"), "page").unwrap();
        assert!(stage_site(&site, &root.0.join("out")).is_err());
        std::fs::write(site.join("data.json"), "{}").unwrap();
        assert_eq!(stage_site(&site, &root.0.join("out")).unwrap(), 2);
    }

    #[test]
    fn png_slug_names() {
        assert!(is_png_slug("kalandra-s-touch.png"));
        assert!(is_png_slug("a1.png"));
        for bad in [
            ".png",
            "A.png",
            "a b.png",
            "a.PNG",
            "a.png.exe",
            "../a.png",
            "a_b.png",
        ] {
            assert!(!is_png_slug(bad), "{bad}");
        }
    }

    #[test]
    fn strips_ansi_codes() {
        assert_eq!(
            strip_ansi("\u{1b}[31m\u{1b}[1mERROR\u{1b}[0m done"),
            "ERROR done"
        );
        assert_eq!(
            strip_ansi("a\u{1b}]8;;https://x\u{7}link\u{1b}]8;;\u{7}b"),
            "alinkb"
        );
        assert_eq!(strip_ansi("x\u{1b}]0;title\u{1b}\\y"), "xy");
        assert_eq!(
            strip_ansi("\u{1b}[?25lhidden\u{1b}[2K\u{1b}=z\u{1b}"),
            "hiddenz"
        );
        assert_eq!(strip_ansi("plain \u{2728} text"), "plain \u{2728} text");
    }

    #[test]
    fn scrub_removes_secrets_and_colours() {
        let out = scrub(
            "\u{1b}[33mtoken tok-123 for acc-456\u{1b}[0m",
            &["tok-123", "acc-456", ""],
        );
        assert_eq!(out, "token *** for ***");
        // very short or empty "secrets" aren't used, so text isn't mangled
        assert_eq!(scrub("a b c", &["", "a"]), "a b c");
    }

    #[test]
    fn tail_keeps_last_lines() {
        let text = "1\n2\n\n3\r\n4\n5\n6\n  \n";
        assert_eq!(tail(text, 5), "2\n3\n4\n5\n6");
        assert_eq!(
            tail("upload 1%\rupload 50%\rupload 100%\nok", 5),
            "upload 100%\nok"
        );
        assert_eq!(tail("", 5), "");
        assert_eq!(tail("only", 5), "only");
    }

    #[test]
    fn one_deploy_at_a_time_with_one_pending() {
        let p = publisher();
        assert_eq!(p.url(), "https://p.pages.dev");
        assert!(p.claim()); // first request runs
        assert!(!p.claim()); // second waits
        assert!(!p.claim()); // third merges with the second
        assert!(p.again()); // one more run after the first
        assert!(!p.again()); // then done
        assert!(p.claim()); // and a new request runs again
        assert!(!p.again());
    }

    #[test]
    fn failed_deploys_are_retried_every_ten_minutes() {
        let p = publisher();
        let t0 = Instant::now();
        assert!(!p.retry_due(t0)); // nothing failed yet
        p.finished(false, t0);
        assert!(!p.retry_due(t0 + Duration::from_secs(9 * 60)));
        assert!(p.retry_due(t0 + RETRY_EVERY));
        // not while a deploy is running
        assert!(p.claim());
        assert!(!p.retry_due(t0 + RETRY_EVERY));
        assert!(!p.again());
        // a success clears it
        p.finished(true, t0 + RETRY_EVERY);
        assert!(!p.retry_due(t0 + RETRY_EVERY * 3));
    }

    #[test]
    fn guard_clears_running_after_a_panic() {
        let p = publisher();
        assert!(p.claim());
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _g = RunningGuard {
                publisher: &p,
                armed: true,
            };
            panic!("deploy crashed");
        }));
        assert!(r.is_err());
        // not stuck: the next request can run, and the crash counts as a failure to retry
        assert!(p.retry_due(Instant::now() + RETRY_EVERY));
        assert!(p.claim());
        // a disarmed guard (normal exit) leaves the state alone
        {
            let _g = RunningGuard {
                publisher: &p,
                armed: false,
            };
        }
        assert!(!p.claim()); // still running from the claim above
    }
}
