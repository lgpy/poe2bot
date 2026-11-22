//! Turn what a player pasted (a link or a raw PoB code) into a PoB code,
//! plus the small HTTP abstraction the network code goes through.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::pob::PobError;

const UNSUPPORTED: &str = "I can read pobb.in, poe.ninja and pastebin links, or a pasted PoB code.";
const FETCH_FAILED: &str =
    "Couldn't fetch that link \u{2014} check it opens in your browser and try again.";

const MAX_IMAGE_BYTES: usize = 2_000_000;

/// A transport-level failure (timeout, connection error, bad JSON, bad UTF-8, oversized body).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpError(pub String);

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for HttpError {}

/// Minimal GET interface so tests can substitute canned responses.
#[allow(async_fn_in_trait)]
pub trait HttpGet {
    /// GET a URL and decode the body as UTF-8 text (10 s timeout in the real impl).
    async fn get_text(&self, url: &str) -> Result<(u16, String), HttpError>;
    /// GET a URL with query params and parse the body as JSON (30 s timeout).
    /// On a non-200 status the body may be `Value::Null`.
    async fn get_json(
        &self,
        url: &str,
        params: &[(&str, String)],
    ) -> Result<(u16, serde_json::Value), HttpError>;
    /// GET a URL, returning (status, content type, body). Errors if the body exceeds
    /// `max_bytes`. Non-200 responses may come back with an empty body (8 s timeout).
    async fn get_bytes(
        &self,
        url: &str,
        max_bytes: usize,
    ) -> Result<(u16, String, Vec<u8>), HttpError>;
}

/// Real implementation backed by reqwest.
pub struct ReqwestHttp {
    client: reqwest::Client,
}

impl ReqwestHttp {
    pub fn new() -> Result<Self, HttpError> {
        let client = reqwest::Client::builder()
            .user_agent("poe2-wanted-uniques-bot")
            .build()
            .map_err(|e| HttpError(e.to_string()))?;
        Ok(Self { client })
    }
}

fn err(e: reqwest::Error) -> HttpError {
    HttpError(e.to_string())
}

impl HttpGet for ReqwestHttp {
    async fn get_text(&self, url: &str) -> Result<(u16, String), HttpError> {
        let resp = self
            .client
            .get(url)
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .map_err(err)?;
        let status = resp.status().as_u16();
        let bytes = resp.bytes().await.map_err(err)?;
        let text = String::from_utf8(bytes.to_vec()).map_err(|e| HttpError(e.to_string()))?;
        Ok((status, text))
    }

    async fn get_json(
        &self,
        url: &str,
        params: &[(&str, String)],
    ) -> Result<(u16, serde_json::Value), HttpError> {
        let resp = self
            .client
            .get(url)
            .query(params)
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(err)?;
        let status = resp.status().as_u16();
        let bytes = resp.bytes().await.map_err(err)?;
        match serde_json::from_slice(&bytes) {
            Ok(v) => Ok((status, v)),
            Err(_) if status != 200 => Ok((status, serde_json::Value::Null)),
            Err(e) => Err(HttpError(e.to_string())),
        }
    }

    async fn get_bytes(
        &self,
        url: &str,
        max_bytes: usize,
    ) -> Result<(u16, String, Vec<u8>), HttpError> {
        let mut resp = self
            .client
            .get(url)
            .timeout(Duration::from_secs(8))
            .send()
            .await
            .map_err(err)?;
        let status = resp.status().as_u16();
        let ctype = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let mut buf = Vec::new();
        if status != 200 || !ctype.starts_with("image/") {
            return Ok((status, ctype, buf));
        }
        while let Some(chunk) = resp.chunk().await.map_err(err)? {
            buf.extend_from_slice(&chunk);
            if buf.len() > max_bytes {
                return Err(HttpError("body too large".to_string()));
            }
        }
        Ok((status, ctype, buf))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    Code,
    Url,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRef {
    pub kind: SourceKind,
    pub value: String,
}

impl SourceRef {
    fn code(v: &str) -> Self {
        Self {
            kind: SourceKind::Code,
            value: v.to_string(),
        }
    }
    fn url(v: String) -> Self {
        Self {
            kind: SourceKind::Url,
            value: v,
        }
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_word_dash(c: char) -> bool {
    is_word(c) || c == '-'
}

fn all_chars(s: &str, f: impl Fn(char) -> bool) -> bool {
    !s.is_empty() && s.chars().all(f)
}

/// Case-insensitive (ASCII) prefix strip.
fn strip_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let n = prefix.len();
    if s.len() >= n && s.is_char_boundary(n) && s[..n].eq_ignore_ascii_case(prefix) {
        Some(&s[n..])
    } else {
        None
    }
}

/// Strip an optional `https?://` then an optional `www.`.
fn strip_scheme_www(s: &str) -> &str {
    let s = strip_ci(s, "https://")
        .or_else(|| strip_ci(s, "http://"))
        .unwrap_or(s);
    strip_ci(s, "www.").unwrap_or(s)
}

fn looks_like_url(s: &str) -> bool {
    if strip_ci(s, "http://").is_some()
        || strip_ci(s, "https://").is_some()
        || strip_ci(s, "www.").is_some()
    {
        return true;
    }
    // ^[\w.-]+\.[a-z]{2,}/
    let Some(slash) = s.find('/') else {
        return false;
    };
    let host = &s[..slash];
    if !all_chars(host, |c| is_word(c) || c == '.' || c == '-') {
        return false;
    }
    let Some(dot) = host.rfind('.') else {
        return false;
    };
    let tld = &host[dot + 1..];
    dot > 0 && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

/// A supported link, as (raw endpoint the bot downloads, page a person would open).
struct Link {
    raw: String,
    page: String,
}

fn pobb(s: &str) -> Option<Link> {
    let rest = strip_ci(strip_scheme_www(s), "pobb.in/")?;
    let p = rest.strip_suffix('/').unwrap_or(rest);
    let segs: Vec<&str> = p.split('/').collect();
    let ok = |x: &str| all_chars(x, is_word_dash);
    let is_raw = |x: &str| x.eq_ignore_ascii_case("raw");
    let (user, id) = match segs.as_slice() {
        [u, user, id, raw] if u.eq_ignore_ascii_case("u") && is_raw(raw) && ok(user) => {
            (Some(*user), *id)
        }
        [u, user, id] if u.eq_ignore_ascii_case("u") && ok(user) => (Some(*user), *id),
        [id, raw] if is_raw(raw) => (None, *id),
        [id] => (None, *id),
        _ => return None,
    };
    ok(id).then(|| Link {
        raw: format!("https://pobb.in/{id}/raw"),
        page: match user {
            Some(u) => format!("https://pobb.in/u/{u}/{id}"),
            None => format!("https://pobb.in/{id}"),
        },
    })
}

fn pastebin(s: &str) -> Option<Link> {
    let rest = strip_ci(strip_scheme_www(s), "pastebin.com/")?;
    let p = rest.strip_suffix('/').unwrap_or(rest);
    let id = match p.split('/').collect::<Vec<_>>().as_slice() {
        [raw, id] if raw.eq_ignore_ascii_case("raw") => id.to_string(),
        [id] => id.to_string(),
        _ => return None,
    };
    all_chars(&id, is_word).then(|| Link {
        raw: format!("https://pastebin.com/raw/{id}"),
        page: format!("https://pastebin.com/{id}"),
    })
}

fn poe_ninja(s: &str) -> Option<Link> {
    let rest = strip_ci(strip_scheme_www(s), "poe.ninja/poe2/pob/")?;
    let p = rest.strip_suffix('/').unwrap_or(rest);
    let id = match p.split('/').collect::<Vec<_>>().as_slice() {
        [raw, id] if raw.eq_ignore_ascii_case("raw") => id.to_string(),
        [id] => id.to_string(),
        _ => return None,
    };
    all_chars(&id, is_word_dash).then(|| Link {
        raw: format!("https://poe.ninja/poe2/pob/raw/{id}"),
        page: format!("https://poe.ninja/poe2/pob/{id}"),
    })
}

/// The supported link in what a player pasted. Ok(None) = not a link (a PoB code).
fn supported_link(text: &str) -> Result<Option<Link>, PobError> {
    let s = text.trim().trim_matches(|c| c == '<' || c == '>').trim();
    if !looks_like_url(s) {
        return Ok(None);
    }
    let end = s.find(['?', '#']).unwrap_or(s.len());
    let s = &s[..end];
    for rule in [pobb, pastebin, poe_ninja] {
        if let Some(link) = rule(s) {
            return Ok(Some(link));
        }
    }
    Err(PobError(UNSUPPORTED.to_string()))
}

pub fn parse_source(text: &str) -> Result<SourceRef, PobError> {
    match supported_link(text)? {
        Some(link) => Ok(SourceRef::url(link.raw)),
        None => Ok(SourceRef::code(text)),
    }
}

/// `s` if it is an https URL whose host is exactly one of `hosts` (lowercase), with no
/// userinfo and no port (not even `:443`). Returns the URL as the `url` crate writes it.
pub fn https_link_on(s: &str, hosts: &[&str]) -> Option<String> {
    let s = s.trim();
    if s.contains(|c: char| c == '\\' || c.is_whitespace() || c.is_control()) {
        return None;
    }
    let rest = strip_ci(s, "https://")?;
    // The authority as written: rejects "user@host", "host:443" and backslash tricks.
    let authority = &rest[..rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len())];
    if authority.contains(['@', ':']) {
        return None;
    }
    let u = url::Url::parse(s).ok()?;
    let host = u.host_str()?;
    let ok = u.scheme() == "https"
        && u.username().is_empty()
        && u.password().is_none()
        && u.port().is_none()
        && authority.eq_ignore_ascii_case(host)
        && hosts.contains(&host);
    ok.then(|| u.to_string())
}

/// The page a person would open for a pasted pobb.in / poe.ninja / pastebin link: https,
/// lowercase host without `www.`, no query or fragment, and not the raw endpoint
/// ("pobb.in/AbC/raw?x=1" -> "https://pobb.in/AbC"). None for codes and other sites.
pub fn page_link(text: &str) -> Option<String> {
    supported_link(text).ok().flatten().map(|l| l.page)
}

pub async fn fetch_code(ref_: &SourceRef, http: &impl HttpGet) -> Result<String, PobError> {
    if ref_.kind == SourceKind::Code {
        return Ok(ref_.value.clone());
    }
    match http.get_text(&ref_.value).await {
        Ok((200, body)) => Ok(body),
        _ => Err(PobError(FETCH_FAILED.to_string())),
    }
}

fn image_cache() -> &'static Mutex<HashMap<String, Vec<u8>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Download a unique's picture (cached in memory). Returns None on any failure.
pub async fn fetch_image<H: HttpGet>(http: Option<&H>, url: &str) -> Option<Vec<u8>> {
    if let Ok(cache) = image_cache().lock()
        && let Some(hit) = cache.get(url)
    {
        return Some(hit.clone());
    }
    let http = http?;
    let (status, ctype, data) = http.get_bytes(url, MAX_IMAGE_BYTES).await.ok()?;
    if status != 200 || !ctype.starts_with("image/") {
        return None;
    }
    if data.is_empty() || data.len() > MAX_IMAGE_BYTES {
        return None;
    }
    if let Ok(mut cache) = image_cache().lock() {
        cache.insert(url.to_string(), data.clone());
    }
    Some(data)
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::collections::VecDeque;

    pub enum Canned {
        Text(u16, String),
        Json(u16, serde_json::Value),
        Bytes(u16, String, Vec<u8>),
        Fail(String),
    }

    #[derive(Default)]
    pub struct FakeHttp {
        pub responses: Mutex<VecDeque<Canned>>,
        pub params: Mutex<Vec<Vec<(String, String)>>>,
        pub calls: Mutex<usize>,
    }

    impl FakeHttp {
        pub fn new(r: Vec<Canned>) -> Self {
            Self {
                responses: Mutex::new(r.into()),
                ..Default::default()
            }
        }
        fn next(&self) -> Canned {
            *self.calls.lock().unwrap() += 1;
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .expect("no canned response left")
        }
    }

    impl HttpGet for FakeHttp {
        async fn get_text(&self, _url: &str) -> Result<(u16, String), HttpError> {
            match self.next() {
                Canned::Text(s, b) => Ok((s, b)),
                Canned::Fail(m) => Err(HttpError(m)),
                _ => panic!("wrong canned kind"),
            }
        }
        async fn get_json(
            &self,
            _url: &str,
            params: &[(&str, String)],
        ) -> Result<(u16, serde_json::Value), HttpError> {
            self.params.lock().unwrap().push(
                params
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.clone()))
                    .collect(),
            );
            match self.next() {
                Canned::Json(s, v) => Ok((s, v)),
                Canned::Fail(m) => Err(HttpError(m)),
                _ => panic!("wrong canned kind"),
            }
        }
        async fn get_bytes(
            &self,
            _url: &str,
            _max: usize,
        ) -> Result<(u16, String, Vec<u8>), HttpError> {
            match self.next() {
                Canned::Bytes(s, c, b) => Ok((s, c, b)),
                Canned::Fail(m) => Err(HttpError(m)),
                _ => panic!("wrong canned kind"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::*;
    use super::*;

    fn url(v: &str) -> SourceRef {
        SourceRef::url(v.to_string())
    }

    #[test]
    fn pobb_link() {
        let want = url("https://pobb.in/AbC123xyz/raw");
        assert_eq!(parse_source("https://pobb.in/AbC123xyz").unwrap(), want);
        assert_eq!(parse_source("pobb.in/AbC123xyz").unwrap(), want);
        assert_eq!(parse_source("https://pobb.in/AbC123xyz/").unwrap(), want);
        assert_eq!(parse_source("https://pobb.in/AbC123xyz/raw").unwrap(), want);
        assert_eq!(
            parse_source("https://pobb.in/u/some-user/AbC123xyz").unwrap(),
            want
        );
    }

    #[test]
    fn pastebin_both_forms() {
        let want = url("https://pastebin.com/raw/Qw3rTy12");
        assert_eq!(parse_source("https://pastebin.com/Qw3rTy12").unwrap(), want);
        assert_eq!(parse_source("pastebin.com/raw/Qw3rTy12").unwrap(), want);
    }

    #[test]
    fn poe_ninja_link() {
        assert_eq!(
            parse_source("https://poe.ninja/poe2/pob/1a2b3c").unwrap(),
            url("https://poe.ninja/poe2/pob/raw/1a2b3c")
        );
    }

    #[test]
    fn raw_code_passthrough() {
        assert_eq!(
            parse_source("  eNrtfQlz2zq  ").unwrap(),
            SourceRef::code("  eNrtfQlz2zq  ")
        );
    }

    #[test]
    fn unknown_site_raises() {
        let e = parse_source("https://example.com/build/123").unwrap_err();
        assert!(e.0.contains("pobb.in, poe.ninja and pastebin"));
    }

    #[test]
    fn link_in_angle_brackets() {
        assert_eq!(
            parse_source("<https://pobb.in/AbC123xyz>").unwrap(),
            url("https://pobb.in/AbC123xyz/raw")
        );
    }

    #[test]
    fn link_with_query_or_fragment() {
        assert_eq!(
            parse_source("https://pobb.in/AbC123xyz?ref=reddit#top").unwrap(),
            url("https://pobb.in/AbC123xyz/raw")
        );
    }

    #[test]
    fn page_links_are_the_human_facing_pages() {
        for (input, want) in [
            ("https://pobb.in/AbC123xyz", "https://pobb.in/AbC123xyz"),
            ("pobb.in/AbC123xyz/raw", "https://pobb.in/AbC123xyz"),
            (
                "http://www.POBB.in/AbC123xyz/?ref=x#top",
                "https://pobb.in/AbC123xyz",
            ),
            ("<https://pobb.in/AbC123xyz>", "https://pobb.in/AbC123xyz"),
            (
                "https://pobb.in/u/some-user/AbC123xyz/raw",
                "https://pobb.in/u/some-user/AbC123xyz",
            ),
            (
                "https://poe.ninja/poe2/pob/1a2b3c",
                "https://poe.ninja/poe2/pob/1a2b3c",
            ),
            (
                "www.poe.ninja/poe2/pob/raw/1a2b3c?x",
                "https://poe.ninja/poe2/pob/1a2b3c",
            ),
            (
                "https://pastebin.com/Qw3rTy12",
                "https://pastebin.com/Qw3rTy12",
            ),
            (
                "pastebin.com/raw/Qw3rTy12#x",
                "https://pastebin.com/Qw3rTy12",
            ),
        ] {
            assert_eq!(page_link(input).as_deref(), Some(want), "{input}");
        }
        for none in [
            "eNrtfQlz2zq",
            "https://example.com/build/123",
            "https://pobb.in.evil.example/AbC",
            "https://maxroll.gg/poe2/planner/abc",
            "javascript:alert(1)",
            "https://pobb.in/a/b/c/d/e",
            "(file: build.txt)",
            "",
        ] {
            assert_eq!(page_link(none), None, "{none}");
        }
    }

    #[tokio::test]
    async fn fetch_ok_and_code_passthrough() {
        let r = url("https://pobb.in/x/raw");
        let h = FakeHttp::new(vec![Canned::Text(200, "CODE".into())]);
        assert_eq!(fetch_code(&r, &h).await.unwrap(), "CODE");
        let h = FakeHttp::new(vec![]);
        assert_eq!(
            fetch_code(&SourceRef::code("abc"), &h).await.unwrap(),
            "abc"
        );
    }

    #[tokio::test]
    async fn fetch_binary_body_raises_poberror() {
        let r = url("https://pobb.in/x/raw");
        let h = FakeHttp::new(vec![Canned::Fail("invalid utf-8".into())]);
        let e = fetch_code(&r, &h).await.unwrap_err();
        assert!(e.0.contains("Couldn't fetch that link"));
    }

    #[tokio::test]
    async fn fetch_http_error_raises_poberror() {
        let r = url("https://pobb.in/x/raw");
        let h = FakeHttp::new(vec![Canned::Text(404, String::new())]);
        assert!(
            fetch_code(&r, &h)
                .await
                .unwrap_err()
                .0
                .contains("Couldn't fetch that link")
        );
        let h = FakeHttp::new(vec![Canned::Fail("timeout".into())]);
        assert!(
            fetch_code(&r, &h)
                .await
                .unwrap_err()
                .0
                .contains("Couldn't fetch that link")
        );
    }

    #[tokio::test]
    async fn fetch_image_checks_and_caches() {
        let png = |b: &[u8]| Canned::Bytes(200, "image/png".into(), b.to_vec());
        // success, then served from cache with no further call
        let h = FakeHttp::new(vec![png(b"PNG")]);
        assert_eq!(
            fetch_image(Some(&h), "http://t/ok.png").await,
            Some(b"PNG".to_vec())
        );
        assert_eq!(
            fetch_image(Some(&h), "http://t/ok.png").await,
            Some(b"PNG".to_vec())
        );
        assert_eq!(*h.calls.lock().unwrap(), 1);
        // cache works even without a session
        assert_eq!(
            fetch_image::<FakeHttp>(None, "http://t/ok.png").await,
            Some(b"PNG".to_vec())
        );
        assert_eq!(
            fetch_image::<FakeHttp>(None, "http://t/none.png").await,
            None
        );
        // failures
        let h = FakeHttp::new(vec![
            Canned::Bytes(404, "image/png".into(), b"x".to_vec()),
            Canned::Bytes(200, "text/html".into(), b"x".to_vec()),
            Canned::Bytes(200, "image/png".into(), vec![]),
            Canned::Bytes(200, "image/png".into(), vec![0; MAX_IMAGE_BYTES + 1]),
            Canned::Fail("boom".into()),
        ]);
        for u in ["a", "b", "c", "d", "e"] {
            assert_eq!(
                fetch_image(Some(&h), &format!("http://t/{u}.png")).await,
                None
            );
        }
    }
}
