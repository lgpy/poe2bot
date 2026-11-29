//! The private league's ladder, read from its public page on pathofexile.com. GGG's ladder API
//! needs authorisation, so this reads the table in the page's HTML. When a read fails, the last
//! good table is kept.

use std::sync::Mutex;
use std::time::Duration;

use crate::db::Database;
use crate::sources::{HttpGet, https_link_on};
use crate::state::{Error, lock_db};

/// Settings key of the league page's address (/setup ladder).
pub const URL_KEY: &str = "ladder_url";
/// Settings key of when the table last changed (RFC 3339).
pub const CHANGED_KEY: &str = "ladder_changed_at";
pub const REFRESH_EVERY: Duration = Duration::from_secs(15 * 60);

const HOSTS: [&str; 2] = ["www.pathofexile.com", "pathofexile.com"];
const PAGE_PATH: &str = "/private-leagues/league/";
const MAX_ACCOUNT: usize = 64;

/// One character on the ladder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub rank: u32,
    /// "Name#1234".
    pub account: String,
    pub character: String,
    /// The page's class code, e.g. "Monk1" or "Huntress".
    pub class_id: String,
    pub level: u32,
}

/// The address if it is a private league's page on pathofexile.com.
pub fn league_url(text: &str) -> Option<String> {
    let url = https_link_on(text, &HOSTS)?;
    let path = url::Url::parse(&url).ok()?.path().to_string();
    let name = path.strip_prefix(PAGE_PATH)?;
    (!name.trim_matches('/').is_empty()).then_some(url)
}

/// A PoE account name as typed: "Name#1234".
pub fn account_name(text: &str) -> Option<String> {
    let text = text.trim();
    let (name, number) = text.rsplit_once('#')?;
    let ok = !name.is_empty()
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
        && text.chars().count() <= MAX_ACCOUNT
        && !name.contains(|c: char| c.is_whitespace() || c.is_control() || "#`@<>".contains(c));
    ok.then(|| text.to_string())
}

fn decode(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// The text of some HTML, without its tags.
fn text_of(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    decode(out.trim())
}

/// The inside of the row's `<td class="...">`.
fn cell<'a>(row: &'a str, class: &str) -> Option<&'a str> {
    let start = row.find(&format!("<td class=\"{class}\""))?;
    let rest = &row[start..];
    let rest = &rest[rest.find('>')? + 1..];
    Some(&rest[..rest.find("</td>")?])
}

fn entry(row: &str) -> Option<Entry> {
    let text = |class| cell(row, class).map(text_of);
    let e = Entry {
        rank: text("rank")?.parse().ok()?,
        account: text("account")?,
        character: text("character")?,
        class_id: text("class")?,
        level: text("level")?.parse().ok()?,
    };
    (!e.account.is_empty() && !e.character.is_empty()).then_some(e)
}

/// Every character in the page's ladder table. An error if the page has no table, or rows that
/// can't be read, so a changed layout never replaces a good table with a bad one.
pub fn parse(html: &str) -> Result<Vec<Entry>, String> {
    let start = html
        .find("<tbody class=\"entries\"")
        .ok_or("the page has no ladder table")?;
    let body = &html[start..];
    let body = &body[..body.find("</tbody>").ok_or("the ladder table is cut off")?];
    let rows = body
        .split("<tr class=\"entry")
        .skip(1)
        .map(|row| entry(row).ok_or_else(|| "a ladder row couldn't be read".to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(best_of_each(rows))
}

/// The page can list one character name several times for an account; keep its highest level.
fn best_of_each(rows: Vec<Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for e in rows {
        let same = out
            .iter_mut()
            .find(|o| o.account == e.account && o.character == e.character);
        match same {
            Some(kept) if e.level > kept.level => *kept = e,
            Some(_) => {}
            None => out.push(e),
        }
    }
    out
}

/// Fetch the league page and read its ladder.
pub async fn fetch(url: &str, http: &impl HttpGet) -> Result<Vec<Entry>, Error> {
    let (status, html) = http.get_text(url).await?;
    if status != 200 {
        return Err(format!("the league page answered HTTP {status}").into());
    }
    Ok(parse(&html)?)
}

/// Read the ladder of the saved league and store it. Returns how many characters it has, or
/// None if no league is set.
pub async fn refresh(db: &Mutex<Database>, http: &impl HttpGet) -> Result<Option<usize>, Error> {
    let Some(url) = lock_db(db).get_setting(URL_KEY)?.filter(|u| !u.is_empty()) else {
        return Ok(None);
    };
    let entries = fetch(&url, http).await?;
    let guard = lock_db(db);
    // /setup ladder may have changed the league while this one was being fetched.
    if guard.get_setting(URL_KEY)?.as_deref() == Some(url.as_str()) {
        guard.save_ladder(&entries)?;
    }
    Ok(Some(entries.len()))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A page shaped like the real one.
    pub(crate) const PAGE: &str = r#"<style>.eventView tbody</style><table>
        <tbody class="entries">
        <tr class="entry">
            <td class="rank">1</td>
            <td class="account">    <span class="profile-link"><a href="/account/view-profile/Jagaimo%232993">Jagaimo#2993</a></span></td>
            <td class="character">
                <span class="profile-link"><a href="/x">Hik_Poo</a></span>  </td>
            <td class="class">Monk1</td>
            <td class="level">96</td>
        </tr>
        <tr class="entry">
            <td class="rank">2</td>
            <td class="account">    <span class="profile-link"><a href="/y">miu#7776</a></span></td>
            <td class="character">
                pooformiu     </td>
            <td class="class">Huntress2</td>
            <td class="level">93</td>
        </tr>
        </tbody></table>"#;

    #[test]
    fn reads_the_table() {
        let got = parse(PAGE).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(
            got[0],
            Entry {
                rank: 1,
                account: "Jagaimo#2993".into(),
                character: "Hik_Poo".into(),
                class_id: "Monk1".into(),
                level: 96,
            }
        );
        // A character without a profile link.
        assert_eq!(got[1].character, "pooformiu");
    }

    #[test]
    fn a_repeated_character_keeps_its_highest_level() {
        let row = |rank, level| Entry {
            rank,
            account: "miu#7776".into(),
            character: "pooformiu".into(),
            class_id: "Huntress".into(),
            level,
        };
        assert_eq!(best_of_each(vec![row(1, 2), row(2, 93), row(3, 2)]), [row(2, 93)]);
    }

    #[test]
    fn a_changed_page_is_an_error_and_an_empty_ladder_is_not() {
        assert!(parse("<html>Please log in</html>").is_err());
        assert!(parse(&PAGE.replace("class=\"level\"", "class=\"lvl\"")).is_err());
        assert_eq!(parse("<tbody class=\"entries\">\n</tbody>").unwrap(), []);
    }

    #[test]
    fn only_private_league_pages_are_accepted() {
        let ok = "https://www.pathofexile.com/private-leagues/league/path+of+poo";
        assert_eq!(league_url(ok).as_deref(), Some(ok));
        for bad in [
            "https://evil.com/private-leagues/league/x",
            "http://www.pathofexile.com/private-leagues/league/x",
            "https://www.pathofexile.com/private-leagues/league/",
            "https://www.pathofexile.com/ladders",
            "https://www.pathofexile.com@evil.com/private-leagues/league/x",
        ] {
            assert_eq!(league_url(bad), None, "{bad}");
        }
    }

    #[test]
    fn account_names_need_their_number() {
        assert_eq!(account_name(" miu#7776 ").as_deref(), Some("miu#7776"));
        for bad in ["miu", "#1", "miu#", "miu#ab", "a b#1", "<@1>#2", "a`b#1"] {
            assert_eq!(account_name(bad), None, "{bad}");
        }
    }
}
