use std::fmt::{self, Debug, Formatter};
use std::rc::Rc;

use crate::kit::picks::Picks;

pub type Send = Rc<dyn Fn(Auth) -> Option<String>>;

pub trait Next {
    fn next(self) -> Option<String>;
}

impl Next for () {
    fn next(self) -> Option<String> {
        None
    }
}

impl Next for &str {
    fn next(self) -> Option<String> {
        Some(self.to_string()).filter(|text| !text.is_empty())
    }
}

impl Next for String {
    fn next(self) -> Option<String> {
        Some(self).filter(|text| !text.is_empty())
    }
}

impl<T: Next> Next for Option<T> {
    fn next(self) -> Option<String> {
        self.and_then(Next::next)
    }
}

pub fn sender<R: Next>(send: impl Fn(Auth) -> R + 'static) -> Send {
    Rc::new(move |auth| send(auth).next())
}

#[derive(Clone, Default, PartialEq)]
pub struct Secret(pub String);

impl Debug for Secret {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_empty() { "Secret(empty)" } else { "Secret(hidden)" })
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct Auth {
    pub screen: String,
    pub way: String,
    pub email: String,
    pub phone: String,
    pub name: String,
    pub password: String,
    pub code: String,
    pub remember: bool,
    pub accepted: bool,
    pub org: String,
    pub invite: String,
    pub extra: Vec<(String, String)>,
}

impl Debug for Auth {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let hide = |text: &str| Secret(text.into());
        f.debug_struct("Auth")
            .field("screen", &self.screen)
            .field("way", &self.way)
            .field("email", &self.email)
            .field("phone", &self.phone)
            .field("name", &self.name)
            .field("password", &hide(&self.password))
            .field("code", &hide(&self.code))
            .field("remember", &self.remember)
            .field("accepted", &self.accepted)
            .field("org", &self.org)
            .field("invite", &self.invite)
            .field("extra", &self.extra)
            .finish()
    }
}

impl Auth {
    pub fn get(&self, label: &str) -> &str {
        self.extra.iter().find(|(name, _)| name == label).map_or("", |(_, text)| text)
    }

    pub fn after(&self) -> Option<&'static str> {
        match (self.screen.as_str(), self.way.as_str()) {
            (_, "resend") => None,
            (_, "email") => Some("password"),
            ("forgot", _) | (_, "magic") => Some("sent"),
            (_, "phone") | ("login" | "password" | "mail", "code") => Some("code"),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct News {
    pub page: String,
    pub turn: u32,
    pub busy: bool,
    pub error: Option<String>,
    pub wait: u32,
    pub resend: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Land {
    Page,
    Error,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pulse {
    pub shown: String,
    pub seen: Option<News>,
    pub turn: u32,
    pub next: Option<String>,
    pub jolts: u32,
    pub visits: u32,
    pub again: f64,
    pub free: f64,
    pub now: f64,
}

pub const MOVE: u32 = 440;

fn sends(page: &str) -> bool {
    matches!(page, "sent" | "code" | "text")
}

fn seconds(until: f64, now: f64) -> u32 {
    ((until - now) / 1000.0).ceil().max(0.0) as u32
}

impl Pulse {
    pub fn new(page: &str) -> Pulse {
        Pulse { shown: page.into(), ..Pulse::default() }
    }

    pub fn hear(&self, news: &News, now: f64) -> (Pulse, Option<String>, Option<Land>) {
        let mut next = Pulse { now, seen: Some(news.clone()), ..self.clone() };
        let old = self.seen.clone().unwrap_or_default();
        let first = self.seen.is_none();
        let turned = old.page != news.page;
        if turned && sends(&news.page) {
            next.again = now + f64::from(news.resend) * 1000.0;
        }
        if news.wait != old.wait || (news.wait > 0 && news.error != old.error) {
            next.free = now + f64::from(news.wait) * 1000.0;
        }
        if first {
            return (next, None, None);
        }
        if turned {
            next.visits = self.visits.wrapping_add(1);
            next.next = None;
            return (next, None, Some(Land::Page));
        }
        if news.busy {
            return (next, None, None);
        }
        let stirred = old.busy || old.turn != news.turn;
        if news.error.is_some() {
            next.next = None;
            let hurt = stirred || old.error != news.error;
            next.jolts = self.jolts.wrapping_add(u32::from(hurt));
            return (next, None, hurt.then_some(Land::Error));
        }
        let go = if stirred { next.next.take().filter(|page| *page != news.page) } else { None };
        (next, go, None)
    }

    pub fn sent(&self, auth: &Auth, to: Option<String>, resend: u32, now: f64) -> Pulse {
        let mut next = Pulse { turn: self.turn.wrapping_add(1), now, ..self.clone() };
        if auth.way == "resend" {
            next.again = now + f64::from(resend) * 1000.0;
        }
        next.next = to.or_else(|| auth.after().map(Into::into));
        next
    }

    pub fn again(&self) -> u32 {
        seconds(self.again, self.now)
    }

    pub fn free(&self) -> u32 {
        seconds(self.free, self.now)
    }

    pub fn beat(&self) -> Option<u32> {
        [self.again, self.free].iter().filter(|until| **until > self.now).map(|until| (((until - self.now).ceil() as u32).max(1) - 1) % 1000 + 1).min()
    }
}

const PLACES: [&str; 24] = [
    "gmail.com", "googlemail.com", "outlook.com", "hotmail.com", "hotmail.co.uk", "yahoo.com", "yahoo.co.uk", "yahoo.co.in", "icloud.com", "proton.me", "protonmail.com", "live.com", "msn.com", "aol.com", "mail.com",
    "email.com", "ymail.com", "me.com", "gmx.com", "gmx.net", "gmx.de", "web.de", "fastmail.com", "example.com",
];
const ENDINGS: [(&str, &str); 12] = [
    (".con", ".com"),
    (".cmo", ".com"),
    (".ocm", ".com"),
    (".comm", ".com"),
    (".vom", ".com"),
    (".xom", ".com"),
    (".cim", ".com"),
    (".coom", ".com"),
    (".ney", ".net"),
    (".nte", ".net"),
    (".ogr", ".org"),
    (".orgg", ".org"),
];
const INBOXES: [(&str, &str, &str); 7] = [
    ("gmail.com", "Gmail", "https://mail.google.com/"),
    ("googlemail.com", "Gmail", "https://mail.google.com/"),
    ("outlook.com", "Outlook", "https://outlook.live.com/mail/"),
    ("hotmail.com", "Outlook", "https://outlook.live.com/mail/"),
    ("yahoo.com", "Yahoo Mail", "https://mail.yahoo.com/"),
    ("icloud.com", "iCloud Mail", "https://www.icloud.com/mail"),
    ("proton.me", "Proton Mail", "https://mail.proton.me/"),
];

pub fn place(text: &str) -> &str {
    text.trim().rsplit_once('@').map_or("", |(_, place)| place)
}

pub fn mail(text: &str) -> Option<&'static str> {
    let text = text.trim();
    let mut parts = text.split('@');
    let (name, place) = (parts.next().unwrap_or_default(), parts.next());
    if text.contains(char::is_whitespace) || text.contains(',') {
        return Some("An email has no spaces or commas");
    }
    let Some(place) = place else {
        return Some("Add the @ and what comes after it");
    };
    if parts.next().is_some() {
        return Some("There can be only one @");
    }
    if name.is_empty() {
        return Some("Write what comes before the @");
    }
    let labels: Vec<&str> = place.split('.').collect();
    let sound = labels.len() > 1 && labels.iter().all(|label| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-'));
    let ending = labels.last().is_some_and(|label| label.chars().count() > 1 && !label.chars().all(|c| c.is_ascii_digit()));
    if sound && ending { None } else { Some("The part after the @ is not finished") }
}

fn steps(from: &str, to: &str) -> usize {
    let (from, to): (Vec<char>, Vec<char>) = (from.chars().collect(), to.chars().collect());
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=to.len()).collect();
    for (row, have) in from.iter().enumerate() {
        let mut line = vec![row + 1];
        for (at, want) in to.iter().enumerate() {
            let mut best = (last[at] + usize::from(have != want)).min(last[at + 1] + 1).min(line[at] + 1);
            if row > 0 && at > 0 && from[row - 1] == *want && to[at - 1] == *have {
                best = best.min(before[at - 1] + 1);
            }
            line.push(best);
        }
        before = std::mem::replace(&mut last, line);
    }
    last[to.len()]
}

pub fn typo(text: &str) -> Option<String> {
    let (name, place) = text.trim().rsplit_once('@')?;
    let low = place.to_lowercase();
    if name.is_empty() || low.len() < 4 || PLACES.contains(&low.as_str()) {
        return None;
    }
    let mended = ENDINGS.iter().find_map(|(wrong, right)| low.strip_suffix(wrong).map(|start| format!("{start}{right}")));
    let read = mended.as_deref().unwrap_or(&low);
    let last = |place: &str| place.rsplit('.').next().map(str::to_string);
    let near = PLACES.iter().filter(|known| known.len() > 8 && !known.contains(".co.")).map(|known| (steps(read, known), *known)).min_by_key(|(far, _)| *far);
    match near.filter(|(far, known)| *far <= if known.len() > 9 && last(known) == last(read) { 2 } else { 1 }) {
        Some((_, known)) => Some(format!("{name}@{known}")),
        None => mended.map(|place| format!("{name}@{place}")),
    }
}

pub fn inbox(text: &str) -> Option<(&'static str, &'static str)> {
    let place = place(text).to_lowercase();
    INBOXES.iter().find(|(known, ..)| *known == place).map(|(_, name, link)| (*name, *link))
}

pub fn dial(prefix: Option<&str>, text: &str) -> String {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if text.trim().starts_with('+') {
        return format!("+{digits}");
    }
    if let Some(rest) = digits.strip_prefix("00") {
        return format!("+{rest}");
    }
    match prefix {
        Some(prefix) if !digits.is_empty() => format!("{}{}", prefix.split_whitespace().next().unwrap_or_default(), digits.trim_start_matches('0')),
        _ => digits,
    }
}

pub fn phone(prefix: Option<&str>, text: &str) -> Option<&'static str> {
    if text.chars().any(|c| !c.is_ascii_digit() && !" +-().".contains(c)) {
        return Some("A phone number has only digits");
    }
    match dial(prefix, text).chars().filter(char::is_ascii_digit).count() {
        0..=6 => Some("This number is too short"),
        16.. => Some("This number is too long"),
        _ => None,
    }
}

pub fn code(old: &str, raw: &str, length: usize) -> String {
    let digits = |text: &str| -> String { text.chars().filter(char::is_ascii_digit).collect() };
    let (old, new) = (digits(old), digits(raw));
    let run = raw.split(|c: char| !c.is_ascii_digit()).find(|run| run.len() == length);
    match run {
        Some(run) if new.len() > length => run.into(),
        _ if new.len() > length && old.len() == length && new.starts_with(&old) => new[length..].chars().take(length).collect(),
        _ => new.chars().take(length).collect(),
    }
}

pub fn company(list: Option<&Picks>, email: &str) -> Option<(String, String)> {
    let place = place(email).to_lowercase();
    if place.is_empty() {
        return None;
    }
    let hit = list?.0.iter().find(|one| {
        let known = one.value.trim_start_matches('@').to_lowercase();
        place == known || place.strip_suffix(&known).is_some_and(|front| front.ends_with('.'))
    })?;
    let name = hit.hint.clone().unwrap_or_else(|| {
        let first = hit.value.trim_start_matches('@').split('.').next().unwrap_or_default();
        let mut letters = first.chars();
        letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
    });
    Some((hit.value.trim_start_matches('@').to_string(), name))
}
