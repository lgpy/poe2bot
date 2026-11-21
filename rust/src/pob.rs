//! Decode a Path of Building (PoE2) build code and pull out the uniques it uses.
//!
//! A PoB code is URL-safe base64 of zlib-compressed XML. Format reference:
//! PathOfBuilding-PoE2 Modules/Build.lua, Classes/ItemsTab.lua, Classes/PassiveSpec.lua.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_PAD_INDIFFERENT;
use flate2::read::ZlibDecoder;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::io::Read;

pub const SLOT_ORDER: [&str; 13] = [
    "Weapon",
    "Offhand",
    "Helmet",
    "Body Armour",
    "Gloves",
    "Boots",
    "Amulet",
    "Ring",
    "Belt",
    "Flask",
    "Charm",
    "Jewel",
    "Other",
];

const MAX_XML_BYTES: u64 = 20 * 1024 * 1024; // guard against zip bombs
const NOT_POB: &str = "That doesn't look like a Path of Building code.";

/// A message that can be shown to the player as-is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PobError(pub String);

impl std::fmt::Display for PobError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PobError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniqueNeed {
    pub name: String,
    pub base: String,
    pub slot: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParsedBuild {
    pub default_name: String,
    pub uniques: Vec<UniqueNeed>,
    pub class_name: String,
    pub ascendancy: String,
}

/// Index of a slot name in `SLOT_ORDER` (unknown slots sort last).
pub fn slot_rank(slot: &str) -> usize {
    SLOT_ORDER
        .iter()
        .position(|s| *s == slot)
        .unwrap_or(SLOT_ORDER.len())
}

pub fn normalize_slot(pob_slot: &str) -> String {
    let s = pob_slot.trim();
    if s.contains("Jewel Socket") {
        return "Jewel".into();
    }
    if s.starts_with("Weapon 1") {
        return "Weapon".into();
    }
    if s.starts_with("Weapon 2") {
        return "Offhand".into();
    }
    for group in ["Ring", "Flask", "Charm"] {
        if let Some(rest) = s.strip_prefix(group) {
            // "{group}( \d+)?" must match the whole string.
            let digits = rest.strip_prefix(' ');
            if rest.is_empty()
                || digits.is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
            {
                return group.into();
            }
        }
    }
    if ["Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Belt"].contains(&s) {
        return s.into();
    }
    "Other".into()
}

/// Length of a code-fence opener at the start of `s` ("```" plus an optional known
/// language tag) when it is followed by optional spaces/tabs and a line break.
fn fence_len(s: &str) -> Option<usize> {
    let rest = s.strip_prefix("```")?;
    let followed_by_newline = |r: &str| {
        let r = r.trim_start_matches([' ', '\t']);
        r.starts_with('\n') || r.starts_with("\r\n")
    };
    // Only strip known fence language tags: a PoB code is itself [A-Za-z0-9_-]+ and
    // would otherwise be mistaken for one when the fence opens on the same line.
    for tag in ["text", "txt", "xml", "pob"] {
        if rest.len() >= tag.len()
            && rest.is_char_boundary(tag.len())
            && rest[..tag.len()].eq_ignore_ascii_case(tag)
            && followed_by_newline(&rest[tag.len()..])
        {
            return Some(3 + tag.len());
        }
    }
    followed_by_newline(rest).then_some(3)
}

fn clean_code(code: &str) -> String {
    let mut stripped = String::with_capacity(code.len());
    let mut i = 0;
    while i < code.len() {
        if let Some(n) = fence_len(&code[i..]) {
            i += n;
            continue;
        }
        let Some(c) = code[i..].chars().next() else {
            break;
        };
        // Python's urlsafe_b64decode silently discards non-alphabet characters
        // (markdown, punctuation, zero-width chars), so keep only the alphabet and '='.
        match c {
            '+' => stripped.push('-'),
            '/' => stripped.push('_'),
            c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '=') => stripped.push(c),
            _ => {}
        }
        i += c.len_utf8();
    }
    stripped
}

// ---- minimal XML tree (enough for ElementTree-style queries) ----

#[derive(Debug, Default)]
pub struct Element {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug)]
pub enum Node {
    Text(String),
    Element(Element),
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    /// First direct child with this tag.
    pub fn find(&self, tag: &str) -> Option<&Element> {
        self.elements().find(|e| e.tag == tag)
    }

    /// All direct children with this tag.
    pub fn find_all<'a>(&'a self, tag: &'a str) -> impl Iterator<Item = &'a Element> {
        self.elements().filter(move |e| e.tag == tag)
    }

    /// All descendants with this tag, in document order.
    pub fn descendants<'a>(&'a self, tag: &str, out: &mut Vec<&'a Element>) {
        for e in self.elements() {
            if e.tag == tag {
                out.push(e);
            }
            e.descendants(tag, out);
        }
    }

    /// All text inside this element, children included (ElementTree `itertext`).
    pub fn itertext(&self) -> String {
        let mut s = String::new();
        self.collect_text(&mut s);
        s
    }

    fn collect_text(&self, out: &mut String) {
        for n in &self.children {
            match n {
                Node::Text(t) => out.push_str(t),
                Node::Element(e) => e.collect_text(out),
            }
        }
    }
}

fn start_element(e: &BytesStart<'_>) -> Result<Element, ()> {
    let tag = e.name().as_ref().to_string();
    let mut attrs = Vec::new();
    for a in e.attributes() {
        let a = a.map_err(|_| ())?;
        let key = a.key.as_ref().to_string();
        let value = a
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|_| ())?
            .into_owned();
        attrs.push((key, value));
    }
    Ok(Element {
        tag,
        attrs,
        children: Vec::new(),
    })
}

fn push_text(stack: &mut [Element], text: &str) {
    if let Some(top) = stack.last_mut() {
        if let Some(Node::Text(t)) = top.children.last_mut() {
            t.push_str(text);
        } else {
            top.children.push(Node::Text(text.to_string()));
        }
    }
}

fn parse_xml(bytes: &[u8]) -> Result<Element, ()> {
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    let mut reader = Reader::from_str(text);
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;

    fn close(stack: &mut [Element], root: &mut Option<Element>, done: Element) -> Result<(), ()> {
        match stack.last_mut() {
            Some(parent) => parent.children.push(Node::Element(done)),
            None if root.is_none() => *root = Some(done),
            None => return Err(()), // second root element
        }
        Ok(())
    }

    loop {
        match reader.read_event().map_err(|_| ())? {
            Event::Start(e) => {
                if root.is_some() {
                    return Err(());
                }
                stack.push(start_element(&e)?);
            }
            Event::Empty(e) => {
                if root.is_some() {
                    return Err(());
                }
                let el = start_element(&e)?;
                close(&mut stack, &mut root, el)?;
            }
            Event::End(_) => {
                let el = stack.pop().ok_or(())?;
                close(&mut stack, &mut root, el)?;
            }
            Event::Text(t) => {
                let s = t.xml10_content();
                if stack.is_empty() {
                    if !s.trim().is_empty() {
                        return Err(());
                    }
                } else {
                    push_text(&mut stack, &s);
                }
            }
            Event::CData(c) => {
                let s = c.xml10_content();
                if stack.is_empty() {
                    return Err(());
                }
                push_text(&mut stack, &s);
            }
            Event::GeneralRef(r) => {
                if stack.is_empty() {
                    return Err(());
                }
                let resolved = match r.resolve_char_ref().map_err(|_| ())? {
                    Some(c) => c.to_string(),
                    None => match &*r {
                        "lt" => "<".into(),
                        "gt" => ">".into(),
                        "amp" => "&".into(),
                        "quot" => "\"".into(),
                        "apos" => "'".into(),
                        _ => return Err(()),
                    },
                };
                push_text(&mut stack, &resolved);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err(());
    }
    root.ok_or(())
}

pub fn decode_pob(code: &str) -> Result<Element, PobError> {
    let not_pob = || PobError(NOT_POB.to_string());
    let s = clean_code(code);
    if s.is_empty() {
        return Err(not_pob());
    }
    let raw = URL_SAFE_PAD_INDIFFERENT
        .decode(s.as_bytes())
        .map_err(|_| not_pob())?;
    let mut xml_bytes = Vec::new();
    ZlibDecoder::new(&raw[..])
        .take(MAX_XML_BYTES + 1)
        .read_to_end(&mut xml_bytes)
        .map_err(|_| not_pob())?;
    if xml_bytes.len() as u64 > MAX_XML_BYTES {
        return Err(PobError("That build is too large to read.".to_string()));
    }
    let root = parse_xml(&xml_bytes).map_err(|_| not_pob())?;
    if !root.tag.starts_with("PathOfBuilding") {
        return Err(not_pob());
    }
    Ok(root)
}

fn read_unique(item: &Element) -> Option<(String, String)> {
    let text = item.itertext();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for (i, ln) in lines.iter().enumerate() {
        if let Some(rarity) = ln.strip_prefix("Rarity:") {
            if rarity.trim().to_uppercase() != "UNIQUE" {
                return None;
            }
            let mut rest = lines[i + 1..].iter().filter(|x| !x.is_empty());
            let name = rest.next()?;
            let base = rest.next()?;
            return Some((name.to_string(), base.to_string()));
        }
    }
    None
}

fn default_name(root: &Element) -> String {
    let build = root.find("Build");
    let attr = |k: &str| build.and_then(|b| b.attr(k));
    let asc = attr("ascendClassName").unwrap_or("").trim();
    let cls = if !asc.is_empty() && asc != "None" {
        asc
    } else {
        attr("className").unwrap_or("").trim()
    };
    let mut skill_name = String::new();
    if let Some(skills) = root.find("Skills") {
        let sets: Vec<&Element> = skills.find_all("SkillSet").collect();
        let container = if sets.is_empty() {
            skills
        } else {
            let active = skills.attr("activeSkillSet").unwrap_or("1");
            sets.iter()
                .find(|s| s.attr("id") == Some(active))
                .copied()
                .unwrap_or(sets[0])
        };
        let skill_list: Vec<&Element> = container.find_all("Skill").collect();
        let idx: i64 = attr("mainSocketGroup")
            .unwrap_or("1")
            .trim()
            .parse::<i64>()
            .map(|n| n - 1)
            .unwrap_or(0);
        if !skill_list.is_empty() {
            let skill = if idx >= 0 && (idx as usize) < skill_list.len() {
                skill_list[idx as usize]
            } else {
                skill_list[0]
            };
            let gem = skill
                .find_all("Gem")
                .find(|g| g.attr("nameSpec").is_some_and(|n| !n.is_empty()));
            if let Some(g) = gem {
                skill_name = g.attr("nameSpec").unwrap_or("").trim().to_string();
            }
        }
    }
    let cls = if cls.is_empty() { "Unknown build" } else { cls };
    if skill_name.is_empty() {
        cls.to_string()
    } else {
        format!("{cls} \u{2013} {skill_name}")
    }
}

/// Insertion-ordered multiset counter (mirrors the parts of `collections.Counter` used here).
#[derive(Default)]
pub(crate) struct Counter(Vec<(String, u32)>);

impl Counter {
    pub(crate) fn add(&mut self, key: &str) {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some((_, n)) => *n += 1,
            None => self.0.push((key.to_string(), 1)),
        }
    }

    /// `|=`: keep the max count per key.
    pub(crate) fn max_with(&mut self, other: &Counter) {
        for (k, n) in &other.0 {
            match self.0.iter_mut().find(|(key, _)| key == k) {
                Some((_, m)) => *m = (*m).max(*n),
                None => self.0.push((k.clone(), *n)),
            }
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, u32)> {
        self.0.iter().map(|(k, n)| (k.as_str(), *n))
    }

    /// `+`: sum counts per key.
    fn plus(&self, other: &Counter) -> Counter {
        let mut out = Counter(self.0.clone());
        for (k, n) in &other.0 {
            match out.0.iter_mut().find(|(key, _)| key == k) {
                Some((_, m)) => *m += *n,
                None => out.0.push((k.clone(), *n)),
            }
        }
        out
    }
}

pub fn parse_pob(code: &str) -> Result<ParsedBuild, PobError> {
    let root = decode_pob(code)?;
    let items_el = root.find("Items");
    // item id -> (name, base)
    let mut uniques: std::collections::HashMap<String, (String, String)> = Default::default();
    if let Some(items) = items_el {
        for it in items.find_all("Item") {
            if let Some(info) = read_unique(it) {
                uniques.insert(it.attr("id").unwrap_or("").to_string(), info);
            }
        }
    }

    let mut base_of: std::collections::HashMap<String, String> = Default::default();
    let mut slot_of: std::collections::HashMap<String, String> = Default::default();

    let mut tally = |pairs: Vec<(String, String)>| -> Counter {
        let mut c = Counter::default();
        for (item_id, slot) in pairs {
            if let Some((name, base)) = uniques.get(&item_id) {
                c.add(name);
                base_of.entry(name.clone()).or_insert_with(|| base.clone());
                slot_of.entry(name.clone()).or_insert(slot);
            }
        }
        c
    };

    let mut gear_max = Counter::default();
    if let Some(items) = items_el {
        for item_set in items.find_all("ItemSet") {
            let pairs = item_set
                .find_all("Slot")
                .map(|s| {
                    (
                        s.attr("itemId").unwrap_or("0").to_string(),
                        normalize_slot(s.attr("name").unwrap_or("")),
                    )
                })
                .collect();
            gear_max.max_with(&tally(pairs));
        }
    }

    let mut jewel_max = Counter::default();
    if let Some(tree) = root.find("Tree") {
        for spec in tree.find_all("Spec") {
            let mut sockets = Vec::new();
            spec.descendants("Socket", &mut sockets);
            let pairs = sockets
                .iter()
                .map(|s| {
                    (
                        s.attr("itemId").unwrap_or("0").to_string(),
                        "Jewel".to_string(),
                    )
                })
                .collect();
            jewel_max.max_with(&tally(pairs));
        }
    }

    let totals = gear_max.plus(&jewel_max);
    let mut needs: Vec<UniqueNeed> = totals
        .iter()
        .filter(|(_, c)| *c > 0)
        .map(|(n, c)| UniqueNeed {
            name: n.to_string(),
            base: base_of[n].clone(),
            slot: slot_of[n].clone(),
            count: c,
        })
        .collect();
    needs.sort_by_key(|u| (slot_rank(&u.slot), u.name.to_lowercase()));
    let build = root.find("Build");
    let attr = |k: &str| build.and_then(|b| b.attr(k)).unwrap_or("");
    let asc = attr("ascendClassName").trim();
    Ok(ParsedBuild {
        default_name: default_name(&root),
        uniques: needs,
        class_name: attr("className").trim().to_string(),
        ascendancy: if asc.is_empty() || asc == "None" {
            String::new()
        } else {
            asc.to_string()
        },
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE;
    use flate2::Compression;
    use flate2::write::ZlibEncoder;
    use std::io::Write;

    fn encode(xml: &str) -> String {
        let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
        e.write_all(xml.as_bytes()).unwrap();
        URL_SAFE.encode(e.finish().unwrap())
    }

    fn fixture() -> String {
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/pob2_format.xml"
        ))
        .unwrap()
    }

    fn item(id: u32, rarity: &str, name: &str, base: &str) -> String {
        format!("<Item id=\"{id}\">Rarity: {rarity}\n{name}\n{base}\n</Item>")
    }

    const DEFAULT_ATTRS: &str =
        "className=\"Monk\" ascendClassName=\"Invoker\" mainSocketGroup=\"1\"";
    const DEFAULT_SKILLS: &str = "<Skills activeSkillSet=\"1\"><SkillSet id=\"1\"><Skill><Gem nameSpec=\"Ice Strike\"/></Skill></SkillSet></Skills>";

    fn build_xml(items: &str, sets: &str, sockets: &str, attrs: &str, skills: &str) -> String {
        format!(
            "<PathOfBuilding2><Build {attrs}/>{skills}<Tree activeSpec=\"1\"><Spec><Sockets>{sockets}</Sockets></Spec></Tree><Items activeItemSet=\"1\">{items}{sets}</Items></PathOfBuilding2>"
        )
    }

    fn simple(items: &str, sets: &str, sockets: &str) -> String {
        build_xml(items, sets, sockets, DEFAULT_ATTRS, DEFAULT_SKILLS)
    }

    fn need(name: &str, base: &str, slot: &str, count: u32) -> UniqueNeed {
        UniqueNeed {
            name: name.into(),
            base: base.into(),
            slot: slot.into(),
            count,
        }
    }

    fn find<'a>(p: &'a ParsedBuild, name: &str) -> Option<&'a UniqueNeed> {
        p.uniques.iter().find(|u| u.name == name)
    }

    const BELT_SET: &str = "<ItemSet id=\"1\"><Slot name=\"Belt\" itemId=\"1\"/></ItemSet>";

    #[test]
    fn decodes_format_fixture() {
        let parsed = parse_pob(&encode(&fixture())).unwrap();
        assert_eq!(
            find(&parsed, "Headhunter").unwrap(),
            &need("Headhunter", "Heavy Belt", "Belt", 1)
        );
        assert_eq!(
            find(&parsed, "Ventor's Gamble").unwrap(),
            &need("Ventor's Gamble", "Gold Ring", "Ring", 2)
        );
        assert_eq!(
            find(&parsed, "Astramentis").unwrap(),
            &need("Astramentis", "Stellar Amulet", "Amulet", 1)
        );
        assert_eq!(
            find(&parsed, "From Nothing").unwrap(),
            &need("From Nothing", "Diamond", "Jewel", 1)
        );
        assert!(find(&parsed, "Unused Leftover").is_none());
        assert!(find(&parsed, "Doom Knuckle").is_none());
        assert_eq!(parsed.default_name, "Invoker \u{2013} Ice Strike");
        let slots: Vec<&str> = parsed.uniques.iter().map(|u| u.slot.as_str()).collect();
        assert_eq!(slots, ["Amulet", "Ring", "Belt", "Jewel"]);
    }

    #[test]
    fn unique_from_item_set() {
        let xml = simple(&item(1, "UNIQUE", "Headhunter", "Heavy Belt"), BELT_SET, "");
        assert_eq!(
            parse_pob(&encode(&xml)).unwrap().uniques,
            vec![need("Headhunter", "Heavy Belt", "Belt", 1)]
        );
    }

    #[test]
    fn ignores_non_unique_and_unequipped() {
        let xml = simple(
            &(item(1, "RARE", "Doom Knuckle", "Iron Ring")
                + &item(2, "UNIQUE", "Leftover", "Gold Ring")),
            "<ItemSet id=\"1\"><Slot name=\"Ring 1\" itemId=\"1\"/></ItemSet>",
            "",
        );
        assert!(parse_pob(&encode(&xml)).unwrap().uniques.is_empty());
    }

    #[test]
    fn two_rings_count_two_not_four() {
        let xml = simple(
            &(item(1, "UNIQUE", "Ventor's Gamble", "Gold Ring")
                + &item(2, "UNIQUE", "Ventor's Gamble", "Gold Ring")),
            "<ItemSet id=\"1\"><Slot name=\"Ring 1\" itemId=\"1\"/><Slot name=\"Ring 2\" itemId=\"2\"/></ItemSet><ItemSet id=\"2\"><Slot name=\"Ring 1\" itemId=\"1\"/><Slot name=\"Ring 2\" itemId=\"2\"/></ItemSet>",
            "",
        );
        assert_eq!(
            parse_pob(&encode(&xml)).unwrap().uniques,
            vec![need("Ventor's Gamble", "Gold Ring", "Ring", 2)]
        );
    }

    #[test]
    fn max_across_sets() {
        let xml = simple(
            &(item(1, "UNIQUE", "Ventor's Gamble", "Gold Ring")
                + &item(2, "UNIQUE", "Ventor's Gamble", "Gold Ring")),
            "<ItemSet id=\"1\"><Slot name=\"Ring 1\" itemId=\"1\"/></ItemSet><ItemSet id=\"2\"><Slot name=\"Ring 1\" itemId=\"1\"/><Slot name=\"Ring 2\" itemId=\"2\"/></ItemSet>",
            "",
        );
        assert_eq!(parse_pob(&encode(&xml)).unwrap().uniques[0].count, 2);
    }

    #[test]
    fn tree_jewel() {
        let xml = simple(
            &item(5, "UNIQUE", "From Nothing", "Diamond"),
            "",
            "<Socket nodeId=\"1\" itemId=\"5\"/><Socket nodeId=\"2\" itemId=\"0\"/>",
        );
        assert_eq!(
            parse_pob(&encode(&xml)).unwrap().uniques,
            vec![need("From Nothing", "Diamond", "Jewel", 1)]
        );
    }

    #[test]
    fn extra_header_lines_and_crlf() {
        let text = "Item Class: Belts\r\nRarity: UNIQUE\r\nHeadhunter\r\nHeavy Belt\r\n";
        let xml = simple(&format!("<Item id=\"1\">{text}</Item>"), BELT_SET, "");
        let u = &parse_pob(&encode(&xml)).unwrap().uniques[0];
        assert_eq!(
            (u.name.as_str(), u.base.as_str()),
            ("Headhunter", "Heavy Belt")
        );
    }

    #[test]
    fn item_text_includes_text_after_child_elements() {
        let xml = simple(
            "<Item id=\"1\">Rarity: UNIQUE\nHeadhunter<ModRange id=\"1\"/>\nHeavy Belt\n</Item>",
            BELT_SET,
            "",
        );
        let u = &parse_pob(&encode(&xml)).unwrap().uniques[0];
        assert_eq!(
            (u.name.as_str(), u.base.as_str()),
            ("Headhunter", "Heavy Belt")
        );
    }

    fn belt_code() -> String {
        encode(&simple(
            &item(1, "UNIQUE", "Headhunter", "Heavy Belt"),
            BELT_SET,
            "",
        ))
    }

    #[test]
    fn tolerates_discord_formatting() {
        let code = belt_code();
        let half = code.len() / 2;
        for wrapped in [
            format!("```\n{code}\n```"),
            format!("`{code}`"),
            format!("  {}\n {}  ", &code[..half], &code[half..]),
            format!("```text\n{code}```"),
        ] {
            assert_eq!(parse_pob(&wrapped).unwrap().uniques[0].name, "Headhunter");
        }
    }

    #[test]
    fn unpadded_code_fenced_on_same_line() {
        let xml = simple(&item(1, "UNIQUE", "Headhunter", "Heavy Belt"), BELT_SET, "");
        let mut code = String::new();
        for pad in 0..6 {
            code = encode(&format!("{xml}{}", " ".repeat(pad)));
            if !code.ends_with('=') {
                break;
            }
        }
        assert!(!code.ends_with('='));
        for wrapped in [
            format!("```{code}\n```"),
            format!("```{code}```"),
            format!("```xml\n{code}\n```"),
            format!("```txt\n{code}```"),
        ] {
            assert_eq!(
                parse_pob(&wrapped).unwrap().uniques[0].name,
                "Headhunter",
                "{wrapped}"
            );
        }
    }

    #[test]
    fn tolerates_markdown_punctuation_and_invisible_chars() {
        let code = belt_code();
        for wrapped in [
            format!("**{code}**"),
            format!("||{code}||"),
            format!("<{code}>"),
            format!("{code}."),
            format!("{code}\u{2026}"),
            format!("\u{200b}{code}\u{200b}, "),
        ] {
            assert_eq!(
                parse_pob(&wrapped).unwrap().uniques[0].name,
                "Headhunter",
                "{wrapped}"
            );
        }
    }

    #[test]
    fn garbage_raises() {
        let not_zlib = URL_SAFE.encode(b"definitely not zlib data");
        let not_pob = encode("<html><body>hi</body></html>");
        for bad in [
            "hello",
            "",
            "   ",
            &not_zlib,
            &not_pob,
            &encode("<<<not xml"),
        ] {
            assert!(parse_pob(bad).is_err(), "{bad}");
        }
        assert_eq!(
            parse_pob("hello").unwrap_err().0,
            "That doesn't look like a Path of Building code."
        );
    }

    #[test]
    fn too_large_raises() {
        let xml = format!(
            "<PathOfBuilding2>{}</PathOfBuilding2>",
            " ".repeat(21 * 1024 * 1024)
        );
        assert_eq!(
            parse_pob(&encode(&xml)).unwrap_err().0,
            "That build is too large to read."
        );
    }

    #[test]
    fn default_name() {
        assert_eq!(
            parse_pob(&encode(&build_xml(
                "",
                "",
                "",
                DEFAULT_ATTRS,
                DEFAULT_SKILLS
            )))
            .unwrap()
            .default_name,
            "Invoker \u{2013} Ice Strike"
        );
        let attrs = "className=\"Monk\" ascendClassName=\"None\" mainSocketGroup=\"1\"";
        assert_eq!(
            parse_pob(&encode(&build_xml("", "", "", attrs, DEFAULT_SKILLS)))
                .unwrap()
                .default_name,
            "Monk \u{2013} Ice Strike"
        );
        assert_eq!(
            parse_pob(&encode(&build_xml("", "", "", "className=\"Monk\"", "")))
                .unwrap()
                .default_name,
            "Monk"
        );
    }

    #[test]
    fn normalize_slot_cases() {
        let cases = [
            ("Weapon 1", "Weapon"),
            ("Weapon 1 Swap", "Weapon"),
            ("Weapon 2", "Offhand"),
            ("Weapon 2 Swap", "Offhand"),
            ("Ring 2", "Ring"),
            ("Ring 3", "Ring"),
            ("Flask 1", "Flask"),
            ("Charm 3", "Charm"),
            ("Body Armour", "Body Armour"),
            ("Helmet", "Helmet"),
            ("Ring 1 Jewel Socket 1", "Jewel"),
            ("Something Odd", "Other"),
            ("Arm 1", "Other"),
        ];
        for (raw, want) in cases {
            assert_eq!(normalize_slot(raw), want, "{raw}");
        }
    }

    #[test]
    fn class_and_ascendancy() {
        let p = parse_pob(&encode("<PathOfBuilding2><Build className=\"Monk\" ascendClassName=\"Invoker\"/></PathOfBuilding2>")).unwrap();
        assert_eq!(
            (p.class_name.as_str(), p.ascendancy.as_str()),
            ("Monk", "Invoker")
        );
        let p = parse_pob(&encode("<PathOfBuilding2><Build className=\"Witch\" ascendClassName=\"None\"/></PathOfBuilding2>")).unwrap();
        assert_eq!(
            (p.class_name.as_str(), p.ascendancy.as_str()),
            ("Witch", "")
        );
    }
}
