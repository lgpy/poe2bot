//! Publish the website folder to Cloudflare Pages with wrangler, after each site update.
//!
//! Enabled only when `.env` sets all of `CLOUDFLARE_PAGES_PROJECT`, `CLOUDFLARE_API_TOKEN` and
//! `CLOUDFLARE_ACCOUNT_ID`. wrangler reads the token and account id from the environment (dotenvy
//! has loaded them into the process environment); they never appear on the command line.
//! Needs Node.js (`npx`) on PATH. The site ends up at `https://<project>.pages.dev`.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;

/// Pinned so a wrangler release can't change behaviour under the bot.
pub const WRANGLER: &str = "wrangler@4.166.0";
/// A deploy taking longer than this is killed.
pub const DEPLOY_TIMEOUT: Duration = Duration::from_secs(3 * 60);
/// How many lines of wrangler output are logged when a deploy fails.
pub const TAIL_LINES: usize = 5;

pub const PROJECT_KEY: &str = "CLOUDFLARE_PAGES_PROJECT";
pub const TOKEN_KEY: &str = "CLOUDFLARE_API_TOKEN";
pub const ACCOUNT_KEY: &str = "CLOUDFLARE_ACCOUNT_ID";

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

/// Program and arguments for the deploy. Windows runs `npx` (a .cmd script) through `cmd /C`.
pub fn deploy_command(site_dir: &Path, project: &str, windows: bool) -> (String, Vec<String>) {
    let mut args: Vec<String> = vec![
        "-y".into(),
        WRANGLER.into(),
        "pages".into(),
        "deploy".into(),
        site_dir.to_string_lossy().into_owned(),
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
}

/// Runs deploys one at a time; a request during a deploy queues exactly one more.
pub struct Publisher {
    cfg: PagesConfig,
    site_dir: PathBuf,
    work_dir: PathBuf,
    state: Mutex<RunState>,
}

impl Publisher {
    pub fn new(cfg: PagesConfig, site_dir: PathBuf, work_dir: PathBuf) -> Self {
        Self {
            cfg,
            site_dir,
            work_dir,
            state: Mutex::new(RunState::default()),
        }
    }

    pub fn url(&self) -> String {
        format!("https://{}.pages.dev", self.cfg.project)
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

    /// Deploy now, or queue one more if a deploy is already running. Never panics or fails.
    pub async fn request(&self) {
        if !self.claim() {
            return;
        }
        loop {
            self.deploy_once().await;
            if !self.again() {
                break;
            }
        }
    }

    async fn deploy_once(&self) {
        match self.run().await {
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
        std::fs::create_dir_all(&self.work_dir)
            .map_err(|e| format!("couldn't create {}: {e}", self.work_dir.display()))?;
        let (program, args) = deploy_command(&self.site_dir, &self.cfg.project, cfg!(windows));
        let child = tokio::process::Command::new(&program)
            .args(&args)
            .current_dir(&self.work_dir)
            .env("WRANGLER_SEND_METRICS", "false")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("couldn't start {program} (is Node.js installed?): {e}"))?;
        let pid = child.id();
        match tokio::time::timeout(DEPLOY_TIMEOUT, child.wait_with_output()).await {
            Ok(Ok(out)) if out.status.success() => Ok(()),
            Ok(Ok(out)) => {
                let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
                text.push('\n');
                text.push_str(&String::from_utf8_lossy(&out.stderr));
                Err(format!(
                    "wrangler exited with {}:\n{}",
                    out.status,
                    self.clean(&text)
                ))
            }
            Ok(Err(e)) => Err(format!("couldn't run wrangler: {e}")),
            Err(_) => {
                // The child was dropped (kill_on_drop); on Windows also kill the node process
                // tree under cmd.
                kill_tree(pid).await;
                Err(format!(
                    "wrangler took longer than {} s and was stopped",
                    DEPLOY_TIMEOUT.as_secs()
                ))
            }
        }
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

#[cfg(not(windows))]
async fn kill_tree(_pid: Option<u32>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn get(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn enabled_only_with_all_three_keys() {
        let all = [
            (PROJECT_KEY, " fat-ark-board "),
            (TOKEN_KEY, "tok-123"),
            (ACCOUNT_KEY, "acc-456"),
        ];
        assert_eq!(
            pages_config(get(&all)),
            Ok(PagesConfig {
                project: "fat-ark-board".into(),
                account_id: "acc-456".into(),
                token: "tok-123".into(),
            })
        );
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
    fn debug_hides_the_token() {
        let c = PagesConfig {
            project: "p".into(),
            account_id: "acc-secret".into(),
            token: "tok-secret".into(),
        };
        let s = format!("{c:?}");
        assert!(
            !s.contains("tok-secret") && !s.contains("acc-secret"),
            "{s}"
        );
    }

    #[test]
    fn deploy_command_per_os() {
        let dir = Path::new("C:/bot/site");
        let tail = [
            "-y",
            "wrangler@4.166.0",
            "pages",
            "deploy",
            "C:/bot/site",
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
        assert!(!args.iter().any(|a| a.contains("force")));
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
        let p = Publisher::new(
            PagesConfig {
                project: "p".into(),
                account_id: "a".into(),
                token: "t".into(),
            },
            PathBuf::from("site"),
            PathBuf::from(".wrangler-work"),
        );
        assert_eq!(p.url(), "https://p.pages.dev");
        assert!(p.claim()); // first request runs
        assert!(!p.claim()); // second waits
        assert!(!p.claim()); // third merges with the second
        assert!(p.again()); // one more run after the first
        assert!(!p.again()); // then done
        assert!(p.claim()); // and a new request runs again
        assert!(!p.again());
    }
}
