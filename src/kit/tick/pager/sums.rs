use crate::Num;

pub const MOST: u64 = 9_007_199_254_740_991;
const REFUSED: [&str; 3] = ["javascript:", "vbscript:", "data:"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Page(usize),
    Gap(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub action: String,
    pub name: String,
    pub fields: Vec<(String, String)>,
}

pub fn whole(number: Option<Num>) -> Option<u64> {
    number.map(Num::get).filter(|number| !number.is_nan()).map(|number| number.clamp(0.0, MOST as f64) as u64)
}

pub fn narrow(number: u64) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}

pub fn pages(total: u64, size: usize) -> usize {
    let size = size.max(1) as u64;
    narrow(total / size + u64::from(total % size > 0)).max(1)
}

pub fn rows(page: usize, size: usize, total: u64) -> (u64, u64) {
    if total == 0 {
        return (0, 0);
    }
    let size = size.max(1) as u64;
    let before = (page.max(1) as u64 - 1).saturating_mul(size).min(total - 1);
    (before + 1, before.saturating_add(size).min(total))
}

pub fn moved(page: usize, old: usize, new: usize) -> usize {
    let before = (page.max(1) as u64 - 1).saturating_mul(old.max(1) as u64);
    narrow(before / new.max(1) as u64).saturating_add(1)
}

pub fn slots(page: usize, pages: usize, beside: usize, ends: usize) -> Vec<Slot> {
    let (beside, ends) = (beside.min(50), ends.min(10));
    if pages == 0 {
        return Vec::new();
    }
    let pages = pages.min(usize::MAX - 1);
    let page = page.clamp(1, pages);
    if pages <= beside * 2 + ends * 2 + 3 {
        return (1..=pages).map(Slot::Page).collect();
    }
    let block = beside * 2 + ends + 2;
    let leap = beside * 2 + 1;
    let back = Slot::Gap(page.saturating_sub(leap).max(ends + 1));
    let ahead = Slot::Gap(page.saturating_add(leap).min(pages - ends));
    let first = (1..=ends).map(Slot::Page);
    let last = (pages - ends + 1..=pages).map(Slot::Page);
    let left = page > beside + ends + 2;
    let right = page < pages - beside - ends - 1;
    match (left, right) {
        (false, _) => (1..=block).map(Slot::Page).chain([ahead]).chain(last).collect(),
        (true, false) => first.chain([back]).chain((pages - block + 1..=pages).map(Slot::Page)).collect(),
        (true, true) => first.chain([back]).chain((page - beside..=page + beside).map(Slot::Page)).chain([ahead]).chain(last).collect(),
    }
}

pub fn run(page: usize, pages: usize, most: usize) -> std::ops::RangeInclusive<usize> {
    let most = most.max(1);
    if pages <= most {
        return 1..=pages.max(1);
    }
    let first = page.clamp(1, pages).saturating_sub(most / 2).clamp(1, pages - most + 1);
    first..=first + (most - 1)
}

pub fn clean(address: &str) -> Option<String> {
    let clean: String = address.trim().chars().filter(|c| !c.is_control()).collect();
    let low: String = clean.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    (!clean.is_empty() && !REFUSED.iter().any(|start| low.starts_with(start))).then_some(clean)
}

pub fn address(pattern: &str, page: &str, size: Option<usize>) -> Option<String> {
    let base = pattern.replace("{size}", &size.map(|size| size.to_string()).unwrap_or_default());
    let whole = if base.contains("{}") { base.replace("{}", page) } else { format!("{base}{page}") };
    let Some(size) = size.filter(|_| !pattern.contains("{size}") && !pattern.starts_with('#')) else {
        return clean(&whole);
    };
    let (start, hash) = whole.split_once('#').map_or((whole.as_str(), None), |(start, hash)| (start, Some(hash)));
    let join = if start.contains('?') { '&' } else { '?' };
    clean(&format!("{start}{join}per={size}{}", hash.map(|hash| format!("#{hash}")).unwrap_or_default()))
}

pub fn encode(text: &str) -> String {
    text.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
        out
    })
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let pair = (bytes[at] == b'%').then(|| text.get(at + 1..at + 3)).flatten().and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (pair, bytes[at]) {
            (Some(byte), _) => {
                out.push(byte);
                at += 2;
            }
            (None, b'+') => out.push(b' '),
            (None, byte) => out.push(byte),
        }
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn pairs(query: &str) -> impl Iterator<Item = (&str, &str)> {
    query.split('&').filter(|pair| !pair.is_empty()).map(|pair| pair.split_once('=').unwrap_or((pair, "")))
}

pub fn form(pattern: &str, size: Option<usize>) -> Option<Form> {
    if pattern.starts_with('#') {
        return None;
    }
    let filled = address(pattern, "{}", size)?;
    let start = filled.split('#').next().unwrap_or_default();
    let (action, query) = start.split_once('?')?;
    let mut form = Form { action: action.to_string(), name: String::new(), fields: Vec::new() };
    for (name, value) in pairs(query) {
        if value == "{}" {
            form.name = decode(name);
        } else {
            form.fields.push((decode(name), decode(value)));
        }
    }
    (!form.name.is_empty() && !action.contains("{}")).then_some(form)
}

fn plain(address: &str) -> &str {
    let start = address.split(['?', '#']).next().unwrap_or_default();
    let trimmed = start.trim_end_matches('/');
    if trimmed.is_empty() && !start.is_empty() {
        "/"
    } else {
        trimmed
    }
}

pub fn same(one: &str, other: &str) -> bool {
    !plain(one).is_empty() && plain(one) == plain(other)
}

pub fn found(pattern: &str, here: &str) -> Option<usize> {
    if let Some(form) = form(pattern, None) {
        let query = here.split('#').next().unwrap_or_default().split_once('?')?.1;
        let value = pairs(query).find(|(name, _)| decode(name) == form.name)?.1;
        return value.parse().ok().filter(|page| *page > 0);
    }
    let (before, after) = pattern.split_once("{}").unwrap_or((pattern, ""));
    let start = here.find(before)? + before.len();
    let rest = &here[start..];
    let digits = &rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())];
    (after.is_empty() || rest[digits.len()..].starts_with(after)).then(|| digits.parse().ok()).flatten().filter(|page| *page > 0)
}

pub fn marked(here: &str, name: &str, page: usize) -> String {
    let (start, hash) = here.split_once('#').map_or((here, None), |(start, hash)| (start, Some(hash)));
    let (path, query) = start.split_once('?').unwrap_or((start, ""));
    let mut kept: Vec<String> = query.split('&').filter(|pair| !pair.is_empty() && decode(pair.split('=').next().unwrap_or_default()) != name).map(str::to_string).collect();
    if page > 1 {
        kept.push(format!("{}={page}", encode(name)));
    }
    let query = if kept.is_empty() { String::new() } else { format!("?{}", kept.join("&")) };
    format!("{path}{query}{}", hash.map(|hash| format!("#{hash}")).unwrap_or_default())
}

pub fn typed(text: &str, pages: usize) -> Option<usize> {
    let digits: String = text.chars().filter(|c| !c.is_whitespace() && !matches!(c, ',' | '.' | '_' | '\'')).collect();
    let all = !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit());
    all.then(|| digits.parse::<usize>().ok()).flatten().filter(|page| (1..=pages).contains(page))
}

pub fn kept(text: &str) -> (Option<usize>, Option<usize>) {
    let (page, size) = text.split_once(':').unwrap_or((text, ""));
    let read = |part: &str| part.trim().parse::<usize>().ok().filter(|number| *number > 0);
    (read(page), read(size))
}
