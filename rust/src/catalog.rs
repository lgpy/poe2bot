//! Catalog of every PoE2 unique, pulled from the PoE2 wiki's public Cargo API.

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;

use crate::sources::HttpGet;

pub const API: &str = "https://www.poe2wiki.net/w/api.php";
pub const WIKI: &str = "https://www.poe2wiki.net/wiki/";
const PAGE: usize = 500;
const IMG_BATCH: usize = 50;

const WEAPONS: &[&str] = &[
    "Bow",
    "Crossbow",
    "Dagger",
    "One Hand Mace",
    "Two Hand Mace",
    "One Hand Sword",
    "Two Hand Sword",
    "Quarterstaff",
    "Spear",
    "Staff",
    "Wand",
    "Talisman",
    "Claw",
    "One Hand Axe",
    "Two Hand Axe",
    "Flail",
    "Trap",
];
const OFFHANDS: &[&str] = &["Buckler", "Focus", "Quiver", "Shield", "Sceptre"];
const SAME: &[&str] = &[
    "Amulet",
    "Belt",
    "Body Armour",
    "Boots",
    "Gloves",
    "Helmet",
    "Ring",
    "Charm",
    "Jewel",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogError(pub String);

impl std::fmt::Display for CatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CatalogError {}

fn cerr(m: impl Into<String>) -> CatalogError {
    CatalogError(m.into())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub name: String,
    pub base: String,
    pub item_class: String,
    pub slot: String,
    pub image_url: String,
    pub wiki_url: String,
}

pub fn class_to_slot(item_class: &str) -> String {
    let c = item_class.trim();
    if WEAPONS.contains(&c) {
        "Weapon".into()
    } else if OFFHANDS.contains(&c) {
        "Offhand".into()
    } else if c.ends_with("Flask") {
        "Flask".into()
    } else if SAME.contains(&c) {
        c.into()
    } else {
        "Other".into()
    }
}

/// Python `html.unescape` for the entities the wiki produces: the common named ones
/// plus decimal and hex numeric references.
pub fn html_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let decoded = rest.find(';').filter(|&j| j <= 12).and_then(|j| {
            let ent = &rest[1..j];
            let ch = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => {
                    let num = ent.strip_prefix('#')?;
                    let code = match num.strip_prefix(['x', 'X']) {
                        Some(h) => u32::from_str_radix(h, 16).ok()?,
                        None => num.parse::<u32>().ok()?,
                    };
                    char::from_u32(code)
                }
            };
            ch.map(|c| (c, j + 1))
        });
        match decoded {
            Some((c, used)) => {
                out.push(c);
                rest = &rest[used..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `urllib.parse.quote(s, safe="_()-,.")`.
fn quote(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~()-,".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn wiki_url(name: &str) -> String {
    format!("{WIKI}{}", quote(&name.replace(' ', "_")))
}

/// Python `str(v or "")`.
fn pystr(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(true)) => "True".into(),
        Some(Value::Number(n)) => {
            if n.as_f64() == Some(0.0) {
                String::new()
            } else {
                n.to_string()
            }
        }
        Some(other) => other.to_string(),
    }
}

fn field(t: &Value, key: &str) -> String {
    html_unescape(&pystr(t.get(key))).trim().to_string()
}

fn title_of(r: &Value) -> Option<&Value> {
    r.get("title").filter(|t| t.is_object())
}

/// Row name, lowercased, plus (drop enabled, entry, icon), with drop-enabled rows
/// preferred over others for the same name; first occurrence keeps its position.
fn dedupe(rows: &[Value]) -> Vec<(bool, CatalogEntry, String)> {
    let mut order: Vec<(bool, CatalogEntry, String)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for r in rows {
        let Some(t) = title_of(r) else { continue };
        let name = field(t, "name");
        if name.is_empty() {
            continue;
        }
        let cls = field(t, "class");
        let entry = CatalogEntry {
            name: name.clone(),
            base: field(t, "base item"),
            slot: class_to_slot(&cls),
            item_class: cls,
            image_url: String::new(),
            wiki_url: wiki_url(&name),
        };
        let icon = field(t, "inventory icon");
        let drop = pystr(t.get("drop enabled")) == "1";
        let key = name.to_lowercase();
        match index.get(&key) {
            None => {
                index.insert(key, order.len());
                order.push((drop, entry, icon));
            }
            Some(&i) if drop && !order[i].0 => order[i] = (drop, entry, icon),
            _ => {}
        }
    }
    order
}

pub fn parse_cargo_rows(rows: &[Value]) -> Vec<CatalogEntry> {
    dedupe(rows).into_iter().map(|(_, e, _)| e).collect()
}

/// lower(name) -> icon file title, using the same preference as `parse_cargo_rows`.
fn icons(rows: &[Value]) -> HashMap<String, String> {
    let mut out: HashMap<String, (bool, String)> = HashMap::new();
    for r in rows {
        let Some(t) = title_of(r) else { continue };
        let name = field(t, "name").to_lowercase();
        let icon = field(t, "inventory icon");
        let drop = pystr(t.get("drop enabled")) == "1";
        if !name.is_empty() && !icon.is_empty() && out.get(&name).is_none_or(|(d, _)| drop && !*d) {
            out.insert(name, (drop, icon));
        }
    }
    out.into_iter().map(|(k, (_, v))| (k, v)).collect()
}

pub fn parse_imageinfo(resp: &Value) -> Result<HashMap<String, String>, CatalogError> {
    let bad = |m: &str| cerr(format!("wiki returned malformed image data: {m}"));
    let mut out = HashMap::new();
    let pages = match resp.get("query").and_then(|q| q.get("pages")) {
        None | Some(Value::Null) => return Ok(out),
        Some(Value::Object(m)) => m,
        Some(Value::Array(a)) if a.is_empty() => return Ok(out),
        Some(_) => return Err(bad("pages is not an object")),
    };
    for p in pages.values() {
        if !p.is_object() {
            return Err(bad("page is not an object"));
        }
        let first = match p.get("imageinfo") {
            Some(Value::Array(a)) if !a.is_empty() => &a[0],
            _ => continue,
        };
        let Some(url) = first
            .get("url")
            .and_then(Value::as_str)
            .filter(|u| !u.is_empty())
        else {
            continue;
        };
        let title = p
            .get("title")
            .and_then(Value::as_str)
            .ok_or_else(|| bad("missing title"))?;
        out.insert(title.to_string(), url.to_string());
    }
    Ok(out)
}

async fn get_json(http: &impl HttpGet, params: &[(&str, String)]) -> Result<Value, CatalogError> {
    let (status, data) = http
        .get_json(API, params)
        .await
        .map_err(|e| cerr(format!("wiki request failed: {e}")))?;
    if status != 200 {
        return Err(cerr(format!("wiki returned HTTP {status}")));
    }
    if !data.is_object() {
        return Err(cerr("wiki returned unexpected data"));
    }
    Ok(data)
}

pub async fn fetch_catalog(http: &impl HttpGet) -> Result<Vec<CatalogEntry>, CatalogError> {
    let mut rows: Vec<Value> = Vec::new();
    let mut offset = 0usize;
    loop {
        let data = get_json(
            http,
            &[
                ("action", "cargoquery".into()),
                ("format", "json".into()),
                ("tables", "items".into()),
                (
                    "fields",
                    "items.name,items.base_item,items.class,items.inventory_icon,items.drop_enabled"
                        .into(),
                ),
                ("where", "items.rarity=\"Unique\"".into()),
                ("limit", PAGE.to_string()),
                ("offset", offset.to_string()),
            ],
        )
        .await?;
        let Some(batch) = data.get("cargoquery").and_then(Value::as_array) else {
            return Err(cerr("wiki returned unexpected data"));
        };
        let n = batch.len();
        rows.extend(batch.iter().cloned());
        if n < PAGE {
            break;
        }
        offset += PAGE;
    }
    rows.retain(|r| title_of(r).is_some());
    let entries = parse_cargo_rows(&rows);
    let icons = icons(&rows);
    if entries.is_empty() {
        return Err(cerr("wiki returned no uniques"));
    }

    let titles: Vec<&String> = icons
        .values()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut urls: HashMap<String, String> = HashMap::new();
    for chunk in titles.chunks(IMG_BATCH) {
        let joined = chunk
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("|");
        let data = get_json(
            http,
            &[
                ("action", "query".into()),
                ("format", "json".into()),
                ("prop", "imageinfo".into()),
                ("iiprop", "url".into()),
                ("titles", joined),
            ],
        )
        .await?;
        urls.extend(parse_imageinfo(&data)?);
    }
    Ok(entries
        .into_iter()
        .map(|mut e| {
            if let Some(u) = icons.get(&e.name.to_lowercase()).and_then(|i| urls.get(i)) {
                e.image_url = u.clone();
            }
            e
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::fake::{Canned, FakeHttp};
    use serde_json::json;

    fn row(name: &str, base: &str, cls: &str, drop: &str) -> Value {
        json!({"title": {"name": name, "base item": base, "class": cls, "drop enabled": drop,
                         "inventory icon": format!("File:{name} inventory icon.png")}})
    }

    #[test]
    fn parse_unescapes_and_maps_slot() {
        let es = parse_cargo_rows(&[row("Kalandra&#039;s Touch", "Ring", "Ring", "1")]);
        assert_eq!(es.len(), 1);
        let e = &es[0];
        assert_eq!(e.name, "Kalandra's Touch");
        assert_eq!(
            (
                e.base.as_str(),
                e.item_class.as_str(),
                e.slot.as_str(),
                e.image_url.as_str()
            ),
            ("Ring", "Ring", "Ring", "")
        );
        assert_eq!(
            e.wiki_url,
            "https://www.poe2wiki.net/wiki/Kalandra%27s_Touch"
        );
    }

    #[test]
    fn unescape_entities() {
        assert_eq!(
            html_unescape("a &amp; b &lt;&gt; &quot;x&quot; &#39;y&#x27; &bogus; &"),
            "a & b <> \"x\" 'y' &bogus; &"
        );
    }

    #[test]
    fn dedupe_prefers_drop_enabled() {
        let es = parse_cargo_rows(&[
            row("Headhunter", "Leather Belt", "Belt", "0"),
            row("Headhunter", "Heavy Belt", "Belt", "1"),
            row("Headhunter", "Other Belt", "Belt", "1"),
        ]);
        let got: Vec<_> = es
            .iter()
            .map(|e| (e.name.as_str(), e.base.as_str()))
            .collect();
        assert_eq!(got, vec![("Headhunter", "Heavy Belt")]);
    }

    #[test]
    fn class_to_slot_table() {
        let cases = [
            ("One Hand Mace", "Weapon"),
            ("Two Hand Sword", "Weapon"),
            ("Bow", "Weapon"),
            ("Talisman", "Weapon"),
            ("Quiver", "Offhand"),
            ("Focus", "Offhand"),
            ("Shield", "Offhand"),
            ("Sceptre", "Offhand"),
            ("Life Flask", "Flask"),
            ("Mana Flask", "Flask"),
            ("Charm", "Charm"),
            ("Jewel", "Jewel"),
            ("Body Armour", "Body Armour"),
            ("Helmet", "Helmet"),
            ("Tablet", "Other"),
            ("Relic", "Other"),
        ];
        for (cls, slot) in cases {
            assert_eq!(class_to_slot(cls), slot, "{cls}");
        }
    }

    #[test]
    fn parse_imageinfo_ok() {
        let resp = json!({"query": {
            "normalized": [{"from": "File:Trenchtimbre_inventory_icon.png", "to": "File:Trenchtimbre inventory icon.png"}],
            "pages": {"1": {"title": "File:Trenchtimbre inventory icon.png",
                            "imageinfo": [{"url": "https://www.poe2wiki.net/images/4/4a/Trenchtimbre_inventory_icon.png"}]},
                      "-1": {"title": "File:Missing.png", "missing": ""}}}});
        let got = parse_imageinfo(&resp).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(
            got["File:Trenchtimbre inventory icon.png"],
            "https://www.poe2wiki.net/images/4/4a/Trenchtimbre_inventory_icon.png"
        );
    }

    fn info(names: &[String]) -> Value {
        let pages: serde_json::Map<String, Value> = names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                (
                    i.to_string(),
                    json!({"title": format!("File:{n} inventory icon.png"),
                           "imageinfo": [{"url": format!("https://img/{n}.png")}]}),
                )
            })
            .collect();
        json!({"query": {"pages": pages}})
    }

    #[tokio::test]
    async fn fetch_catalog_pages_and_fills_images() {
        let p1: Vec<Value> = (0..500)
            .map(|i| row(&format!("U{i:03}"), "Base", "Ring", "1"))
            .collect();
        let p2 = vec![row("Trenchtimbre", "Spiked Club", "One Hand Mace", "1")];
        let mut names: Vec<String> = (0..500).map(|i| format!("U{i:03}")).collect();
        names.push("Trenchtimbre".into());
        let mut r = vec![
            Canned::Json(200, json!({"cargoquery": p1})),
            Canned::Json(200, json!({"cargoquery": p2})),
        ];
        for c in names.chunks(50) {
            r.push(Canned::Json(200, info(c)));
        }
        let http = FakeHttp::new(r);
        let entries = fetch_catalog(&http).await.unwrap();
        assert_eq!(entries.len(), 501);
        let t = entries.iter().find(|e| e.name == "Trenchtimbre").unwrap();
        assert_eq!(
            (t.base.as_str(), t.slot.as_str(), t.image_url.as_str()),
            ("Spiked Club", "Weapon", "https://img/Trenchtimbre.png")
        );
        let params = http.params.lock().unwrap();
        assert_eq!(params.len(), 13);
        assert!(params[1].contains(&("offset".into(), "500".into())));
        assert!(params[0].contains(&("where".into(), "items.rarity=\"Unique\"".into())));
    }

    #[tokio::test]
    async fn fetch_catalog_malformed_rows_raise_catalog_error() {
        let http = FakeHttp::new(vec![Canned::Json(
            200,
            json!({"cargoquery": ["not a dict", 5]}),
        )]);
        assert!(fetch_catalog(&http).await.is_err());
        let good = json!({"cargoquery": [row("Headhunter", "Heavy Belt", "Belt", "1")]});
        let bad_info = json!({"query": {"pages": {"1": {"imageinfo": [{"url": "x"}]}}}});
        let http = FakeHttp::new(vec![Canned::Json(200, good), Canned::Json(200, bad_info)]);
        let e = fetch_catalog(&http).await.unwrap_err();
        assert!(e.0.contains("malformed image data"));
    }

    #[tokio::test]
    async fn fetch_catalog_error_raises() {
        let http = FakeHttp::new(vec![Canned::Json(500, json!({}))]);
        assert_eq!(
            fetch_catalog(&http).await.unwrap_err().0,
            "wiki returned HTTP 500"
        );
        let http = FakeHttp::new(vec![Canned::Fail("bad json".into())]);
        assert!(
            fetch_catalog(&http)
                .await
                .unwrap_err()
                .0
                .starts_with("wiki request failed")
        );
        let http = FakeHttp::new(vec![Canned::Json(200, json!({"cargoquery": []}))]);
        assert_eq!(
            fetch_catalog(&http).await.unwrap_err().0,
            "wiki returned no uniques"
        );
    }
}
