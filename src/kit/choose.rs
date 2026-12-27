use std::rc::Rc;

pub mod combo;

use self::combo::Pen;
use crate::kit::entry::Tell;
use crate::kit::field::{waits, Field, ERROR, MESSAGE};
use crate::kit::form::{choices, drawn, found, one_letter, Choice, Visuals};
use crate::kit::picks::{countries, flag, palette, Picks};
use crate::kit::search::{closest, hit, parts, rank};
use crate::kit::{cx, hash, initials};
use crate::{icons, Color, Num, Strs, Variant, Visual};

props! {
    Selectbox [
        "required", "disabled", "readonly", "underline", "autofocus", "loading", "clear", "lock", "undo", "steps", "again", "reset",
        "find", "make", "count", "sticky", "fold", "sheet", "tree", "segments", "wheel",
        "chip", "inline", "button", "icon_only", "card", "fit",
        "float", "notch", "inset", "beside", "hide_label", "optional",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "lift", "appear",
        "raised", "terminal", "holo", "cyber", "clay", "crystal", "orbit",
    ] {
        label: String,
        loading: bool,
        options: Strs,
        values: Strs,
        hints: Strs,
        icons: Visuals,
        groups: Strs,
        items: Picks,
        kind: String,
        only: Strs,
        images: Strs,
        badges: Strs,
        details: Strs,
        dots: Strs,
        meters: Strs,
        about: Strs,
        also: Strs,
        off: Strs,
        off_why: Strs,
        recent: Strs,
        starred: Strs,
        placeholder: String,
        value: String,
        default: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        missing: String,
        lock: String,
        corner: String,
        icon: Visual,
        prefix: String,
        suffix: String,
        name: String,
        empty: String,
        failed: String,
        find_text: String,
        find_from: Num,
        wait: Num,
        page_size: Num,
        list: String,
        columns: Num,
        place: String,
        animate: String,
        tall: Num,
        foot: String,
        action: String,
        confirm: String,
        risky: Strs,
        change: Tell,
        trying: Tell,
        opened: Tell,
        closed: Tell,
        made: Tell,
        search: Tell,
        more: Tell,
        retry: Tell,
        act: Tell,
        input_class: String,
        box_class: String,
        label_class: String,
        panel_class: String,
        option_class: String,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct One {
    pub value: String,
    pub text: String,
    pub hint: Option<String>,
    pub icon: Option<Visual>,
    pub group: Option<String>,
    pub image: Option<String>,
    pub badge: Option<String>,
    pub detail: Option<String>,
    pub dot: Option<String>,
    pub about: Option<String>,
    pub also: String,
    pub meters: Vec<(String, usize)>,
    pub off: bool,
    pub why: Option<String>,
    pub path: Vec<String>,
}

impl From<Choice> for One {
    fn from(choice: Choice) -> One {
        One { value: choice.value, text: choice.text, hint: choice.hint, icon: choice.icon, group: choice.group, ..One::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Row,
    Branch,
    Head,
    Make,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub sort: Sort,
    pub one: Rc<One>,
    pub key: String,
    pub spots: Vec<usize>,
    pub place: Option<usize>,
    pub leaves: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub name: Option<String>,
    pub count: usize,
    pub shut: bool,
    pub head: Option<usize>,
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub sections: Vec<Section>,
    pub stops: Vec<Stop>,
    pub shown: usize,
    pub total: usize,
    pub most: Option<usize>,
    pub early: usize,
    pub near: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub open: bool,
    pub by_key: bool,
    pub shut: bool,
    pub typed: String,
    pub at: Option<usize>,
    pub loose: bool,
    pub keyed: bool,
    pub path: Option<Vec<String>>,
    pub back: bool,
    pub folded: Vec<String>,
    pub asks: Option<String>,
    pub old: Option<String>,
    pub stamp: u32,
    pub letters: String,
    pub last: f64,
    pub tried: Option<String>,
    pub free: bool,
    pub touched: bool,
    pub said: String,
    pub kept: Option<One>,
    pub raw: Option<String>,
    pub was: Option<String>,
    pub tab: Option<String>,
    pub pressed: bool,
    pub composing: bool,
    pub turn: u32,
    pub left: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sent {
    pub key: String,
    pub value: String,
    pub top: f64,
    pub chord: bool,
}

pub type Act = Rc<dyn Fn(Sent)>;

pub enum Part {
    Word(String),
    Draw(String),
    Tag(Box<Tag>),
}

pub enum Val {
    Text(String),
    Flag(bool),
}

pub struct Tag {
    pub name: &'static str,
    pub key: Option<String>,
    pub lead: bool,
    pub attrs: Vec<(&'static str, Val)>,
    pub on: Vec<(&'static str, Act)>,
    pub kids: Vec<Part>,
}

pub fn tag(name: &'static str) -> Tag {
    Tag { name, key: None, lead: false, attrs: Vec::new(), on: Vec::new(), kids: Vec::new() }
}

impl Tag {
    fn set(mut self, name: &'static str, value: impl Into<String>) -> Tag {
        self.attrs.push((name, Val::Text(value.into())));
        self
    }

    fn class(self, value: impl Into<String>) -> Tag {
        self.set("class", value)
    }

    fn maybe(self, name: &'static str, value: Option<String>) -> Tag {
        match value {
            Some(value) => self.set(name, value),
            None => self,
        }
    }

    fn mark(self, name: &'static str, on: bool) -> Tag {
        if on {
            self.set(name, "true")
        } else {
            self
        }
    }

    fn flag(mut self, name: &'static str, on: bool) -> Tag {
        self.attrs.push((name, Val::Flag(on)));
        self
    }

    fn on(mut self, name: &'static str, act: impl Fn(Sent) + 'static) -> Tag {
        self.on.push((name, Rc::new(act)));
        self
    }

    fn kid(mut self, kid: impl Into<Part>) -> Tag {
        self.kids.push(kid.into());
        self
    }

    fn kids<P: Into<Part>>(mut self, kids: impl IntoIterator<Item = P>) -> Tag {
        self.kids.extend(kids.into_iter().map(Into::into));
        self
    }

    fn key(mut self, key: impl Into<String>) -> Tag {
        self.key = Some(key.into());
        self
    }
}

impl From<Tag> for Part {
    fn from(tag: Tag) -> Part {
        Part::Tag(Box::new(tag))
    }
}

impl From<&str> for Part {
    fn from(text: &str) -> Part {
        Part::Word(text.into())
    }
}

impl From<String> for Part {
    fn from(text: String) -> Part {
        Part::Word(text)
    }
}

impl From<Visual> for Part {
    fn from(visual: Visual) -> Part {
        match visual {
            Visual::Svg(svg) => Part::Draw(svg),
            Visual::Text(text) => Part::Word(text),
        }
    }
}

#[derive(Clone)]
pub struct Hands {
    pub read: Rc<dyn Fn() -> Run>,
    pub write: Rc<dyn Fn(Run)>,
    pub set: Rc<dyn Fn(String)>,
    pub focus: fn(&str),
    pub after: fn(u32, Box<dyn FnOnce()>),
    pub now: fn() -> f64,
}

const CURRENCIES: [(&str, &str, &str, &str); 24] = [
    ("USD", "US Dollar", "$", "US"), ("EUR", "Euro", "€", "EU"), ("GBP", "British Pound", "£", "GB"), ("INR", "Indian Rupee", "₹", "IN"),
    ("JPY", "Japanese Yen", "¥", "JP"), ("CNY", "Chinese Yuan", "¥", "CN"), ("AUD", "Australian Dollar", "A$", "AU"), ("CAD", "Canadian Dollar", "C$", "CA"),
    ("CHF", "Swiss Franc", "CHF", "CH"), ("SEK", "Swedish Krona", "kr", "SE"), ("NOK", "Norwegian Krone", "kr", "NO"), ("DKK", "Danish Krone", "kr", "DK"),
    ("PLN", "Polish Zloty", "zł", "PL"), ("CZK", "Czech Koruna", "Kč", "CZ"), ("BRL", "Brazilian Real", "R$", "BR"), ("MXN", "Mexican Peso", "MX$", "MX"),
    ("ZAR", "South African Rand", "R", "ZA"), ("AED", "UAE Dirham", "د.إ", "AE"), ("SAR", "Saudi Riyal", "ر.س", "SA"), ("SGD", "Singapore Dollar", "S$", "SG"),
    ("HKD", "Hong Kong Dollar", "HK$", "HK"), ("KRW", "South Korean Won", "₩", "KR"), ("TRY", "Turkish Lira", "₺", "TR"), ("NZD", "New Zealand Dollar", "NZ$", "NZ"),
];

const LANGUAGES: [(&str, &str, &str); 24] = [
    ("en", "English", "English"), ("es", "Español", "Spanish"), ("fr", "Français", "French"), ("de", "Deutsch", "German"), ("it", "Italiano", "Italian"), ("pt", "Português", "Portuguese"),
    ("nl", "Nederlands", "Dutch"), ("pl", "Polski", "Polish"), ("sv", "Svenska", "Swedish"), ("cs", "Čeština", "Czech"), ("tr", "Türkçe", "Turkish"), ("ru", "Русский", "Russian"),
    ("uk", "Українська", "Ukrainian"), ("el", "Ελληνικά", "Greek"), ("ar", "العربية", "Arabic"), ("he", "עברית", "Hebrew"), ("hi", "हिन्दी", "Hindi"), ("bn", "বাংলা", "Bengali"),
    ("ur", "اردو", "Urdu"), ("zh", "中文", "Chinese"), ("ja", "日本語", "Japanese"), ("ko", "한국어", "Korean"), ("vi", "Tiếng Việt", "Vietnamese"), ("id", "Bahasa Indonesia", "Indonesian"),
];

const ZONES: [(&str, &str, &str, &str, &str); 26] = [
    ("Pacific/Honolulu", "Honolulu", "UTC−10", "", "Americas"), ("America/Anchorage", "Anchorage", "UTC−9", "UTC−8", "Americas"), ("America/Los_Angeles", "Los Angeles", "UTC−8", "UTC−7", "Americas"),
    ("America/Denver", "Denver", "UTC−7", "UTC−6", "Americas"), ("America/Chicago", "Chicago", "UTC−6", "UTC−5", "Americas"), ("America/New_York", "New York", "UTC−5", "UTC−4", "Americas"),
    ("America/Sao_Paulo", "São Paulo", "UTC−3", "", "Americas"), ("Etc/UTC", "UTC", "UTC+0", "", "Europe and Africa"), ("Europe/London", "London", "UTC+0", "UTC+1", "Europe and Africa"),
    ("Africa/Lagos", "Lagos", "UTC+1", "", "Europe and Africa"), ("Europe/Paris", "Paris", "UTC+1", "UTC+2", "Europe and Africa"), ("Europe/Berlin", "Berlin", "UTC+1", "UTC+2", "Europe and Africa"),
    ("Europe/Athens", "Athens", "UTC+2", "UTC+3", "Europe and Africa"), ("Africa/Johannesburg", "Johannesburg", "UTC+2", "", "Europe and Africa"), ("Africa/Nairobi", "Nairobi", "UTC+3", "", "Europe and Africa"),
    ("Europe/Istanbul", "Istanbul", "UTC+3", "", "Europe and Africa"), ("Asia/Dubai", "Dubai", "UTC+4", "", "Asia and Pacific"), ("Asia/Karachi", "Karachi", "UTC+5", "", "Asia and Pacific"),
    ("Asia/Kolkata", "Kolkata", "UTC+5:30", "", "Asia and Pacific"), ("Asia/Dhaka", "Dhaka", "UTC+6", "", "Asia and Pacific"), ("Asia/Bangkok", "Bangkok", "UTC+7", "", "Asia and Pacific"),
    ("Asia/Singapore", "Singapore", "UTC+8", "", "Asia and Pacific"), ("Asia/Shanghai", "Shanghai", "UTC+8", "", "Asia and Pacific"), ("Asia/Tokyo", "Tokyo", "UTC+9", "", "Asia and Pacific"),
    ("Australia/Sydney", "Sydney", "UTC+10", "UTC+11", "Asia and Pacific"), ("Pacific/Auckland", "Auckland", "UTC+12", "UTC+13", "Asia and Pacific"),
];

const URGENT: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"5\" fill=\"#ea580c\"/><path d=\"M12 7.5v5.2M12 16.3v.2\" fill=\"none\" stroke=\"#fff\" stroke-width=\"2.4\" stroke-linecap=\"round\"/></svg>";
const MONTHS:[&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const SIZES: [(&str, &str); 6] = [("XS", "Extra small"), ("S", "Small"), ("M", "Medium"), ("L", "Large"), ("XL", "Extra large"), ("XXL", "Double extra large")];

fn plain(value: &str, text: &str) -> One {
    One { value: value.into(), text: text.into(), ..One::default() }
}

fn bars(level: usize) -> Visual {
    let one = |at: usize| format!("<rect x=\"{}\" y=\"{}\" width=\"3.6\" height=\"{}\" rx=\"1.2\" fill=\"currentColor\" fill-opacity=\"{}\"/>", 4 + at * 6, 15 - at * 4, 5 + at * 4, if at < level { "1" } else { ".25" });
    Visual::Svg(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\">{}{}{}</svg>", one(0), one(1), one(2)))
}

fn ring(share: usize) -> Visual {
    let inner = match share {
        0 => String::new(),
        3 => "<circle cx=\"12\" cy=\"12\" r=\"9\" fill=\"currentColor\"/><path d=\"m8 12.2 2.7 2.7L16 9.6\" fill=\"none\" stroke=\"#fff\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>".into(),
        share => format!("<circle cx=\"12\" cy=\"12\" r=\"3\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"6\" stroke-dasharray=\"{:.2} 18.85\" transform=\"rotate(-90 12 12)\"/>", share as f64 * std::f64::consts::TAU),
    };
    let edge = if share == 0 { " stroke-dasharray=\"3 2.6\"" } else { "" };
    Visual::Svg(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"{edge}/>{inner}</svg>"))
}

pub fn ready(kind: &str) -> Vec<One> {
    match kind {
        "country" => countries()
            .into_iter()
            .map(|one| One { detail: one.hint.clone(), also: one.value.clone(), hint: None, ..One::from(Choice { hint: None, ..one }) })
            .collect(),
        "currency" => CURRENCIES
            .iter()
            .map(|(code, name, sign, land)| One { icon: Some(flag(land).into()), detail: Some((*sign).into()), hint: Some((*name).into()), ..plain(code, code) })
            .collect(),
        "language" => LANGUAGES.iter().map(|(code, own, name)| One { hint: (own != name).then(|| (*name).to_string()), detail: Some(code.to_uppercase()), ..plain(code, own) }).collect(),
        "timezone" => ZONES
            .iter()
            .map(|(id, city, offset, summer, land)| One {
                hint: (!summer.is_empty()).then(|| format!("{summer} in summer")),
                detail: Some((*offset).into()),
                group: Some((*land).into()),
                also: id.replace(['/', '_'], " "),
                ..plain(id, city)
            })
            .collect(),
        "theme" => vec![
            One { icon: Some(icons::monitor().into()), ..plain("system", "System") },
            One { icon: Some(icons::sun().into()), ..plain("light", "Light") },
            One { icon: Some(icons::moon().into()), ..plain("dark", "Dark") },
        ],
        "priority" => vec![
            One { icon: Some(icons::minus().into()), ..plain("none", "No priority") },
            One { icon: Some(Visual::Svg(URGENT.into())), ..plain("urgent", "Urgent") },
            One { icon: Some(bars(3)), ..plain("high", "High") },
            One { icon: Some(bars(2)), ..plain("medium", "Medium") },
            One { icon: Some(bars(1)), ..plain("low", "Low") },
        ],
        "status" => [("backlog", "Backlog", 0, "#78716c"), ("todo", "To do", 1, "#0ea5e9"), ("progress", "In progress", 2, "#f59e0b"), ("done", "Done", 3, "#10b981")]
            .into_iter()
            .map(|(value, text, share, color)| {
                let icon = match ring(share) {
                    Visual::Svg(svg) => Visual::Svg(svg.replace("currentColor", color)),
                    text => text,
                };
                One { icon: Some(icon), ..plain(value, text) }
            })
            .collect(),
        "month" => MONTHS.iter().enumerate().map(|(at, name)| One { also: format!("{:02}", at + 1), ..plain(&(at + 1).to_string(), name) }).collect(),
        "weekday" => DAYS.iter().enumerate().map(|(at, name)| plain(&(at + 1).to_string(), name)).collect(),
        "hour" => (0..24)
            .map(|hour| {
                let short = match hour % 12 {
                    0 => 12,
                    hour => hour,
                };
                One { also: format!("{hour:02}:00"), ..plain(&format!("{hour:02}:00"), &format!("{short}:00 {}", if hour < 12 { "AM" } else { "PM" })) }
            })
            .collect(),
        "color" => palette().into_iter().map(|one| One { dot: Some(one.value.clone()), text: one.hint.unwrap_or_default(), value: one.value, ..One::default() }).collect(),
        "size" => SIZES.iter().map(|(short, name)| One { also: (*name).into(), ..plain(short, short) }).collect(),
        "model" => [
            ("auto", "Auto", "Picks the right one for each question", "", icons::sparkles().to_string()),
            ("fast", "Fast", "Short answers without a wait", "Speed 5, Depth 2", icons::zap().to_string()),
            ("balanced", "Balanced", "Good for most work", "Speed 3, Depth 4", icons::scale().to_string()),
            ("deep", "Deep", "Takes its time on hard questions", "Speed 1, Depth 5", icons::brain().to_string()),
        ]
        .into_iter()
        .map(|(value, text, hint, meters, icon)| One { hint: Some(hint.into()), meters: levels(meters), icon: Some(Visual::Svg(icon)), ..plain(value, text) })
        .collect(),
        _ => Vec::new(),
    }
}

pub fn levels(text: &str) -> Vec<(String, usize)> {
    text.split(',')
        .filter_map(|part| part.trim().rsplit_once(' '))
        .filter_map(|(name, level)| level.parse::<usize>().ok().map(|level| (name.trim().to_string(), level.min(5))))
        .collect()
}

pub fn paint(color: &str) -> Option<Visual> {
    let color = color.trim();
    let hex = color.strip_prefix('#').map(|code| matches!(code.len(), 3 | 4 | 6 | 8) && code.chars().all(|c| c.is_ascii_hexdigit()));
    let named = || !color.is_empty() && color.len() < 24 && color.chars().all(|c| c.is_ascii_alphabetic());
    let made = || {
        color.len() < 64
            && ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("].iter().any(|start| color.starts_with(start))
            && color.ends_with(')')
            && color.matches('(').count() == 1
            && color.chars().all(|c| c.is_ascii_alphanumeric() || " .,%/()-".contains(c))
    };
    hex.unwrap_or_else(|| named() || made())
        .then(|| Visual::Svg(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"11\" fill=\"{color}\" stroke=\"currentColor\" stroke-opacity=\".22\"/></svg>")))
}

fn wants(list: Option<&Strs>, one: &One) -> Option<usize> {
    list?.iter().position(|name| *name == one.value || *name == one.text)
}

fn says(list: Option<&Strs>, at: usize) -> Option<String> {
    list.and_then(|list| list.get(at)).filter(|text| !text.is_empty()).map(str::to_string)
}

fn close_to(one: &One, typed: &str) -> Option<usize> {
    let head = |text: &str| {
        found(text, typed).map(|(at, _)| match at {
            0 => 0,
            at if text[..at].ends_with(|c: char| !c.is_alphanumeric()) => 1,
            _ => 2,
        })
    };
    let rest = [one.hint.as_deref(), one.detail.as_deref(), one.group.as_deref(), Some(one.also.as_str()), Some(one.value.as_str())];
    head(&one.text).or_else(|| (one.path.len() > 1 && found(&one.path.join(" "), typed).is_some()).then_some(3)).or_else(|| rest.into_iter().flatten().filter_map(head).min().map(|near| near + 4))
}

fn lit(text: &str, typed: &str) -> Vec<usize> {
    found(text, typed).map_or_else(Vec::new, |(from, to)| {
        let start = text[..from].chars().count();
        (start..start + text[from..to].chars().count()).collect()
    })
}

pub fn matching(all: &[Rc<One>], typed: &str) -> Vec<(Rc<One>, Vec<usize>)> {
    let typed = typed.trim();
    if typed.is_empty() {
        return all.iter().map(|one| (Rc::clone(one), Vec::new())).collect();
    }
    let mut near: Vec<(usize, &Rc<One>)> = all.iter().filter_map(|one| close_to(one, typed).map(|far| (far, one))).collect();
    if !near.is_empty() {
        near.sort_by_key(|(far, _)| *far);
        return near.into_iter().map(|(_, one)| (Rc::clone(one), lit(&one.text, typed))).collect();
    }
    let guess = |one: &Rc<One>| {
        let mut asked = hit(one.text.clone());
        asked.note = one.hint.clone();
        asked.group = one.group.clone();
        asked.words = cx(&[&one.also, one.detail.as_deref().unwrap_or_default(), &one.path.join(" ")]);
        rank(&asked, typed).map(|(cost, spots)| (cost, Rc::clone(one), spots))
    };
    let mut far: Vec<(usize, Rc<One>, Vec<usize>)> = all.iter().filter_map(guess).collect();
    far.sort_by_key(|(cost, ..)| *cost);
    far.into_iter().map(|(_, one, spots)| (one, spots)).collect()
}

pub fn walk(key: &str, at: Option<usize>, off: &[bool], columns: usize) -> Option<usize> {
    let count = off.len();
    let last = count.checked_sub(1)?;
    let here = at.unwrap_or(0).min(last);
    let ahead = |from: usize| (from..count).find(|&at| !off[at]);
    let behind = |from: usize| (0..=from.min(last)).rev().find(|&at| !off[at]);
    match key {
        "ArrowDown" if at.is_none() => ahead(0),
        "ArrowDown" if columns > 1 => ahead(here + columns).or(Some(here)),
        "ArrowDown" => ahead(here + 1).or_else(|| ahead(0)),
        "ArrowUp" if at.is_none() => behind(last),
        "ArrowUp" if columns > 1 => here.checked_sub(columns).and_then(behind).or(Some(here)),
        "ArrowUp" => here.checked_sub(1).and_then(behind).or_else(|| behind(last)),
        "ArrowRight" if columns > 1 => ahead(here + 1).or(Some(here)),
        "ArrowLeft" if columns > 1 => here.checked_sub(1).and_then(behind).or(Some(here)),
        "Home" => ahead(0),
        "End" => behind(last),
        "PageDown" => ahead((here + 10).min(last)).or_else(|| behind(last)),
        "PageUp" => behind(here.saturating_sub(10)).or_else(|| ahead(0)),
        _ => None,
    }
}

pub fn jump(texts: &[(String, bool)], at: Option<usize>, letters: &str) -> Option<usize> {
    let low = letters.to_lowercase();
    let first = low.chars().next()?;
    let same = low.chars().all(|c| c == first);
    let (want, from) = if same { (first.to_string(), at.map_or(0, |at| at + 1)) } else { (low, at.unwrap_or(0)) };
    let count = texts.len();
    (0..count).map(|step| (from + step) % count).find(|&at| !texts[at].1 && texts[at].0.to_lowercase().starts_with(&want))
}

fn heard(run: &mut Run, key: &str, now: f64) -> String {
    if now - run.last > 500.0 {
        run.letters.clear();
    }
    run.last = now;
    run.letters.push_str(key);
    run.letters.clone()
}

const SKINS: [&str; 17] = ["glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "lift", "appear", "raised", "terminal", "holo", "cyber", "clay", "crystal", "orbit"];
const OUTER: &str = "[--sl-p:#fff] [--sl-ink:#1c1917] [--sl-dim:#57534e] [--sl-line:rgb(28_25_23/0.1)] [--sl-wash:rgb(28_25_23/0.06)] [--sl-shade:rgb(28_25_23/0.34)] dark:[--sl-p:#1c1917] dark:[--sl-ink:#fafaf9] dark:[--sl-dim:#a8a29e] dark:[--sl-line:rgb(255_255_255/0.13)] dark:[--sl-wash:rgb(255_255_255/0.09)] dark:[--sl-shade:#000]";
const GOOD: &str = "text-xs font-medium leading-5 text-emerald-700 dark:text-emerald-400";
const WARN: &str = "text-xs font-medium leading-5 text-amber-700 dark:text-amber-400";
const TERMINAL: &str = "[--sl-ink:#6ee7b7] [--sl-dim:#34d399] dark:[--sl-ink:#6ee7b7] dark:[--sl-dim:#34d399]";
const EDGES: [&str; 2] = ["border-emerald-500 hover:border-emerald-600 dark:border-emerald-500 dark:hover:border-emerald-400", "border-amber-500 hover:border-amber-600 dark:border-amber-500 dark:hover:border-amber-400"];
const PARTS: &str = "ot-sl-top ot-sl-soft ot-sl-pop ot-sl-grab ot-sl-title ot-sl-find ot-sl-ask ot-sl-num ot-sl-back ot-sl-main ot-sl-scroll ot-sl-glide ot-sl-level ot-sl-rows ot-sl-group ot-sl-head ot-sl-headtext ot-sl-tally ot-sl-turn ot-sl-row ot-sl-face ot-sl-bare ot-sl-photo ot-sl-dot ot-sl-body ot-sl-text ot-sl-hint ot-sl-lit ot-sl-badge ot-sl-detail ot-sl-meters ot-sl-meter ot-sl-check ot-sl-next ot-sl-bone ot-sl-none ot-sl-near ot-sl-more ot-sl-about ot-sl-abouttext ot-sl-confirm ot-sl-yes ot-sl-no ot-sl-foot ot-sl-action ot-sl-veil ot-sl-now ot-sl-tool ot-sl-chev ot-sl-stripe ot-sl-note";

const SHEET: &str = "@layer theme,base,components,utilities;@layer components{\
@property --sl-a{syntax:\"<length>\";inherits:false;initial-value:0px}@property --sl-b{syntax:\"<length>\";inherits:false;initial-value:0px}\
@keyframes ot-sl-edge{0%{--sl-a:0px;--sl-b:28px}8%{--sl-a:28px}92%{--sl-b:28px}100%{--sl-a:28px;--sl-b:0px}}\
@keyframes ot-sl-in{from{opacity:0;transform:translateY(-.45rem)}}@keyframes ot-sl-swap{from{opacity:0;transform:translateY(.5em)}}@keyframes ot-sl-pop{from{opacity:0;transform:scale(.6)}}\
@keyframes ot-sl-deep{from{opacity:0;transform:translateX(1.6rem)}}@keyframes ot-sl-up{from{opacity:0;transform:translateX(-1.6rem)}}\
@keyframes ot-sl-say{from{opacity:0;transform:translateY(-.3em)}}@keyframes ot-sl-no{20%,60%{transform:translateX(-4px)}40%,80%{transform:translateX(4px)}}@keyframes ot-sl-bone{50%{opacity:.4}}\
@keyframes ot-sl-left{to{stroke-dashoffset:56.6}}\
.ot-sl-sample{display:none!important}.ot-sl{--sl-f:.875rem;--sl-h:2.75rem;position:relative;min-width:0}\
.ot-sl[data-size=xs]{--sl-f:.75rem;--sl-h:2rem}.ot-sl[data-size=sm]{--sl-f:.8125rem;--sl-h:2.25rem}.ot-sl[data-size=lg]{--sl-f:1rem;--sl-h:3rem}.ot-sl[data-size=xl]{--sl-f:1.125rem;--sl-h:3.5rem}\
.ot-sl-line{position:relative;display:flex;min-width:0;align-items:center;gap:.375rem}.ot-sl-line>.ot-sl-box{flex:1 1 0%}.ot-sl[data-fit=true]{width:fit-content;max-width:100%}.ot-sl[data-fit=true] .ot-sl-line>.ot-sl-box{flex:0 1 auto}\
.ot-sl-box{position:relative;min-width:0;cursor:pointer}.ot-sl-well{position:relative;display:flex;flex:1 1 0%;align-self:stretch;min-width:0;align-items:center;gap:inherit}\
.ot-sl-btn{display:flex;flex:1 1 0%;align-self:stretch;min-width:0;align-items:center;gap:inherit;text-align:start;color:var(--sl-ink);font:inherit;cursor:pointer;outline:none}\
.ot-sl-btn::after{content:\"\";position:absolute;inset:0;border-radius:inherit;z-index:1}.ot-sl-btn[data-empty=true]{color:var(--sl-dim)}.ot-sl-btn:disabled,.ot-sl-btn[aria-disabled=true]{cursor:not-allowed}\
.ot-sl-well:has(>.ot-sl-btn){position:static}.ot-sl-now{display:flex;flex:1 1 auto;min-width:0;align-items:center;gap:.6rem}.ot-sl-now>.ot-sl-value{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}\
.ot-sl-lead{display:inline-grid;flex:none;place-items:center;width:1.35em;height:1.35em;font-size:1.05em;color:var(--sl-dim)}.ot-sl-lead svg{width:100%;height:100%}.ot-sl-lead[data-bare=true]{width:auto;height:auto;font-size:1.2em;line-height:1}.ot-sl-lead img{width:100%;height:100%;border-radius:.35em;object-fit:cover}\
.ot-sl-unit{flex:none;color:var(--sl-dim)}.ot-sl-quiet{color:var(--sl-dim);font-weight:400}.ot-sl-crumb{display:inline-flex;align-items:center;gap:.3em;color:var(--sl-dim)}\
.ot-sl-chev{display:inline-flex;flex:none;margin-inline-start:auto;color:var(--sl-dim)}.ot-sl-chev svg{width:1.1em;height:1.1em}\
.ot-sl-tool{position:relative;z-index:2;display:inline-grid;flex:none;place-items:center;min-width:1.6rem;height:1.6rem;border-radius:.5rem;color:var(--sl-dim);cursor:pointer}.ot-sl-tool svg{width:.95rem!important;height:.95rem!important}\
.ot-sl-tool::before{content:\"\";position:absolute;inset:-.5rem -.15rem}.ot-sl-tool:hover{background:var(--sl-wash);color:var(--sl-ink)}.ot-sl-tool:focus-visible,.ot-sl-step:focus-visible,.ot-sl-seg:focus-visible,.ot-sl-action:focus-visible,.ot-sl-back:focus-visible,.ot-sl-grab:focus-visible,.ot-sl-yes:focus-visible,.ot-sl-no:focus-visible,.ot-sl-more:focus-visible,.ot-sl-near:focus-visible{outline:2px solid currentColor;outline-offset:-2px}\
.ot-sl-undo{display:inline-flex;align-items:center;gap:.35rem;width:auto;padding:0 .5rem;font-size:.75rem;font-weight:600;color:var(--sl-ink);background:var(--sl-wash)}.ot-sl-undo circle{fill:none;stroke:currentColor;stroke-width:2.6;stroke-dasharray:56.6;transform:rotate(-90deg);transform-origin:center}\
.ot-sl-step{display:grid;flex:none;place-items:center;width:var(--sl-h);height:var(--sl-h);border-radius:.75rem;color:var(--sl-dim);cursor:pointer}.ot-sl-step svg{width:1.05rem;height:1.05rem}.ot-sl-step:hover{background:var(--sl-wash);color:var(--sl-ink)}.ot-sl-step:disabled{opacity:.35;cursor:not-allowed;background:none}\
.ot-sl-halo{position:absolute;inset:-1px;border:1.5px solid currentColor;border-radius:inherit;box-shadow:0 0 0 4px color-mix(in oklab,currentColor 15%,transparent);opacity:0;pointer-events:none}\
.ot-sl:has(.ot-sl-pop:is(:popover-open,[data-open=key])) .ot-sl-halo{opacity:1}.ot-sl:has(.ot-sl-pop:is(:popover-open,[data-open=key])) .ot-sl-chev{transform:rotate(180deg)}\
.ot-sl-veil{position:fixed;inset:0;z-index:98}\
.ot-sl-pop{position:fixed;inset:0;margin:auto;border:0;padding:0;z-index:99;display:none;flex-direction:column;overflow:hidden;width:min(22rem,100vw - 2rem);height:fit-content;max-width:calc(100vw - 1rem);max-height:min(var(--sl-tall,22rem),50dvh - var(--sl-half,2.6rem));border-radius:1.05rem;background:var(--sl-p);color:var(--sl-ink);font-size:var(--sl-f);font-weight:400;line-height:1.4;letter-spacing:normal;text-align:start;box-shadow:0 0 0 1px var(--sl-line),inset 0 1px 0 rgb(255 255 255/.06),0 26px 60px -18px var(--sl-shade),0 10px 22px -14px var(--sl-shade)}\
.ot-sl-pop:is(:popover-open,[data-open=key]){display:flex}.ot-sl-pop[data-glass=true]{background:color-mix(in srgb,var(--sl-p) 74%,transparent);backdrop-filter:blur(24px) saturate(1.8)}\
.ot-sl-pop[data-skin=rainbow]{border:1.5px solid transparent;background:linear-gradient(var(--sl-p),var(--sl-p)) padding-box,linear-gradient(100deg,#6366f1,#d946ef,#fb923c,#22d3ee) border-box}\
@supports(anchor-scope:all){.ot-sl-pop{inset:auto;margin:.45rem 0;position-anchor:--ot;position-area:bottom span-right;position-try-fallbacks:flip-block,flip-inline,flip-block flip-inline;width:max(anchor-size(width),var(--sl-wide,13rem))}\
.ot-sl-pop[data-about=true]{--sl-wide:min(39rem,100vw - 1rem)}.ot-sl-pop[data-place=top]{position-area:top span-right}.ot-sl-pop[data-place=right]{position-area:right span-bottom;margin:0 .45rem;position-try-fallbacks:flip-inline,flip-block,--ot-sl-low}.ot-sl-pop[data-place=left]{position-area:left span-bottom;margin:0 .45rem;position-try-fallbacks:flip-inline,flip-block,--ot-sl-low}\
.ot-sl-pop[data-place=over]{position-area:none;top:calc(anchor(top) - .3rem);left:calc(anchor(left) - .3rem);margin:0;width:max(anchor-size(width) + .6rem,var(--sl-wide,13rem));max-height:min(var(--sl-tall,22rem),100dvh - 1rem);position-try-fallbacks:--ot-sl-raise}\
.ot-sl-pop[data-open=key]:where([data-place=bottom]){position-area:none;top:anchor(bottom);left:anchor(left)}.ot-sl-pop[data-open=key]:where([data-place=top]){position-area:none;bottom:anchor(top);left:anchor(left)}\
.ot-sl-pop[data-line]{top:max(.5rem,anchor(center) - .4rem - (var(--sl-at) + .5)*var(--sl-row));position-try-fallbacks:--ot-sl-sit,--ot-sl-raise}}\
@position-try --ot-sl-sit{top:calc(anchor(top) - .3rem)}@property --sl-at{syntax:\"<number>\";inherits:false;initial-value:0}\
.ot-sl-pop[data-line]{--sl-row:2.6rem}.ot-sl-pop[data-line] .ot-sl-row{height:var(--sl-row)}@media(pointer:coarse){.ot-sl-pop[data-line]{--sl-row:2.75rem}}\
.ot-sl-pop[data-line=\"1\"]{--sl-at:1}.ot-sl-pop[data-line=\"2\"]{--sl-at:2}.ot-sl-pop[data-line=\"3\"]{--sl-at:3}.ot-sl-pop[data-line=\"4\"]{--sl-at:4}.ot-sl-pop[data-line=\"5\"]{--sl-at:5}.ot-sl-pop[data-line=\"6\"]{--sl-at:6}\
@position-try --ot-sl-low{position-area:bottom span-right;margin:.45rem 0}@position-try --ot-sl-raise{top:auto;bottom:calc(anchor(bottom) - .3rem)}\
.ot-sl-title,.ot-sl-grab{display:none}.ot-sl-find{display:flex;flex:none;align-items:center;gap:.6rem;height:2.9rem;padding:0 .9rem;border-bottom:1px solid var(--sl-line);color:var(--sl-dim)}.ot-sl-find svg{flex:none;width:1.05rem;height:1.05rem}\
.ot-sl-ask{flex:1;min-width:0;height:100%;background:none;color:var(--sl-ink);font:inherit;outline:none}.ot-sl-ask::placeholder{color:var(--sl-dim);opacity:1}.ot-sl-num{flex:none;font-size:.75rem;font-variant-numeric:tabular-nums;color:var(--sl-dim)}\
.ot-sl-back{display:flex;flex:none;align-items:center;gap:.5rem;min-height:2.5rem;padding:0 .8rem;border-bottom:1px solid var(--sl-line);font-weight:600;text-align:start;cursor:pointer}.ot-sl-back svg{width:1rem;height:1rem;color:var(--sl-dim)}.ot-sl-back .ot-sl-quiet{font-weight:400}\
.ot-sl-main{display:flex;flex:1 1 auto;min-height:0}.ot-sl-scroll{position:relative;flex:1 1 0%;min-width:0;overflow-y:auto;overscroll-behavior:contain;padding:.4rem;scrollbar-width:thin;scrollbar-color:var(--sl-line) transparent;scrollbar-gutter:auto}\
.ot-sl-scroll[data-hold=true]{overflow-y:hidden}.ot-sl-scroll[data-snap=true]{scroll-snap-type:y mandatory}.ot-sl-scroll[data-snap=true] .ot-sl-row[data-at=true]{scroll-snap-align:center}\
@supports(animation-timeline:scroll()){.ot-sl-scroll{mask:linear-gradient(#0000,#000 var(--sl-a),#000 calc(100% - var(--sl-b)),#0000);animation:ot-sl-edge linear both;animation-timeline:scroll(self)}.ot-sl-scroll[data-stuck=true]{--sl-a:0px;mask:linear-gradient(#000 0 0)}}\
.ot-sl-rows,.ot-sl-level{display:grid;grid-template-columns:minmax(0,1fr)}.ot-sl-group+.ot-sl-group{margin-top:.35rem;border-top:1px solid var(--sl-line);padding-top:.35rem}\
.ot-sl-head{position:relative;z-index:1;display:flex;width:100%;align-items:center;gap:.4rem;padding:.45rem .65rem .3rem;font-size:.7rem;font-weight:600;letter-spacing:.045em;text-transform:uppercase;text-align:start;color:var(--sl-dim);outline:none}.ot-sl-headtext{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-sl-tally{font-weight:500;font-variant-numeric:tabular-nums;opacity:.85}\
button.ot-sl-head{min-height:2.1rem;border-radius:.7rem;cursor:pointer}.ot-sl-turn{display:grid}.ot-sl-turn svg{width:.95rem;height:.95rem}.ot-sl-head[aria-expanded=false] .ot-sl-turn{transform:rotate(-90deg)}\
.ot-sl-pop[data-sticky=true] .ot-sl-head{position:sticky;top:0;z-index:3;background:var(--sl-p);border-radius:0}.ot-sl-pop[data-sticky=true] .ot-sl-scroll{padding-top:0}\
.ot-sl-row{position:relative;z-index:1;display:flex;width:100%;min-width:0;align-items:center;gap:.7rem;min-height:2.4rem;padding:.4rem .65rem;border-radius:.7rem;color:var(--sl-ink);font:inherit;text-align:start;cursor:pointer;outline:none;user-select:none;scroll-margin:.5rem}.ot-sl-row[aria-selected=true]{font-weight:550}\
.ot-sl-row[aria-disabled=true]{cursor:not-allowed}.ot-sl-row[aria-disabled=true]>:not(.ot-sl-body,.ot-sl-badge){opacity:.5}.ot-sl-row[aria-disabled=true] .ot-sl-text{color:var(--sl-dim);text-decoration:line-through;text-decoration-color:var(--sl-line)}\
.ot-sl-face{display:grid;flex:none;place-items:center;width:1.75rem;height:1.75rem;overflow:hidden;border-radius:.55rem;background:var(--sl-wash);color:var(--sl-dim)}.ot-sl-face svg{width:1rem;height:1rem}.ot-sl-row[data-two=true] .ot-sl-face{width:2.15rem;height:2.15rem;border-radius:.65rem}.ot-sl-face.ot-sl-bare{width:1.5rem;height:1.5rem;background:none;font-size:1.2rem;line-height:1}.ot-sl-row[data-two=true] .ot-sl-face.ot-sl-bare{width:1.75rem;font-size:1.45rem}\
.ot-sl-photo{flex:none;width:2.15rem;height:2.15rem;border-radius:.65rem;object-fit:cover}.ot-sl-face[data-hue]{color:#fff;font-size:.75rem;font-weight:700;letter-spacing:.01em;background:linear-gradient(140deg,var(--sl-h1),var(--sl-h2))}[data-hue=\"0\"]{--sl-h1:#c2410c;--sl-h2:#be123c}[data-hue=\"1\"]{--sl-h1:#4f46e5;--sl-h2:#7e22ce}[data-hue=\"2\"]{--sl-h1:#047857;--sl-h2:#0e7490}[data-hue=\"3\"]{--sl-h1:#0369a1;--sl-h2:#4338ca}[data-hue=\"4\"]{--sl-h1:#a21caf;--sl-h2:#be185d}\
.ot-sl-dot{display:inline-grid;flex:none;place-items:center;width:.8rem;height:.8rem;color:var(--sl-ink)}.ot-sl-dot svg{display:block;width:100%!important;height:100%!important}.ot-sl-now>.ot-sl-dot{width:1.05em;height:1.05em}\
.ot-sl-body{display:grid;flex:1 1 0%;min-width:0}.ot-sl-text{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-sl-hint{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:.86em;font-weight:400;color:var(--sl-dim)}.ot-sl-lit{border-radius:3px;background:color-mix(in oklab,currentColor 13%,transparent);color:inherit;font-weight:650}\
.ot-sl-badge{flex:none;border-radius:99px;padding:.1rem .5rem;font-size:.6875rem;font-weight:600;line-height:1.35;background:color-mix(in oklab,currentColor 12%,transparent)}.ot-sl-detail{flex:none;font-size:.86em;font-weight:400;font-variant-numeric:tabular-nums;color:var(--sl-dim)}\
.ot-sl-meters{display:grid;flex:none;gap:.25rem;font-size:.6875rem;font-weight:500;color:var(--sl-dim)}.ot-sl-meter{display:grid;grid-template-columns:2.6rem auto;align-items:center;gap:.4rem}.ot-sl-stripe{width:2.25rem;height:.35rem}\
.ot-sl-check{display:grid;flex:none;place-items:center;width:1.1rem}.ot-sl-check svg{width:1.05rem;height:1.05rem}.ot-sl-check path,.ot-sl-check polyline{stroke-dasharray:26;stroke-dashoffset:26}.ot-sl-row[aria-selected=true] .ot-sl-check :is(path,polyline){stroke-dashoffset:0}.ot-sl-next{display:grid;color:var(--sl-dim)}.ot-sl-next svg{width:1rem;height:1rem}\
.ot-sl-glide{position:absolute;z-index:0;border-radius:.7rem;background:var(--sl-wash);opacity:0;pointer-events:none}\
@supports(anchor-scope:all){.ot-sl-scroll{anchor-scope:--ot-sl-on}.ot-sl-scroll[data-loose=true] .ot-sl-row:hover:not([aria-disabled=true]),.ot-sl-scroll:not([data-loose=true]) :is(.ot-sl-row,.ot-sl-head)[data-at=true],.ot-sl-scroll[data-loose=true]:not(:has(.ot-sl-row:hover:not([aria-disabled=true]))) :is(.ot-sl-row,.ot-sl-head)[data-at=true]{anchor-name:--ot-sl-on}\
.ot-sl-glide{position-anchor:--ot-sl-on;top:anchor(top);left:anchor(left);width:anchor-size(width);height:anchor-size(height)}.ot-sl-scroll:has([data-at=true],.ot-sl-row:hover) .ot-sl-glide{opacity:1}}\
@supports not (anchor-scope:all){.ot-sl-row:hover,.ot-sl-row[data-at=true]{background:var(--sl-wash)}}\
@media(forced-colors:active){.ot-sl-row[data-at=true]{outline:2px solid Highlight;outline-offset:-2px}}\
.ot-sl-bone{display:flex;align-items:center;gap:.7rem;height:2.4rem;padding:0 .65rem}.ot-sl-bone::before{content:\"\";width:1.6rem;height:1.6rem;border-radius:.5rem;background:var(--sl-wash)}.ot-sl-bone::after{content:\"\";width:55%;height:.7rem;border-radius:9px;background:var(--sl-wash)}.ot-sl-bone:nth-child(even)::after{width:38%}\
.ot-sl-none{display:grid;justify-items:center;gap:.5rem;padding:1.6rem 1rem;text-align:center;color:var(--sl-dim)}.ot-sl-near,.ot-sl-more{min-height:2.25rem;padding:0 .8rem;border-radius:.65rem;font-weight:600;cursor:pointer;color:var(--sl-ink);background:var(--sl-wash)}.ot-sl-more{display:block;width:calc(100% - .5rem);margin:.35rem .25rem .1rem}.ot-sl-note{padding:.6rem .8rem;font-size:.75rem;text-align:center;color:var(--sl-dim)}\
.ot-sl-about{flex:none;width:13rem;overflow-y:auto;padding:1rem;border-inline-start:1px solid var(--sl-line);font-size:.8125rem;color:var(--sl-dim)}.ot-sl-abouttext{display:grid;gap:.45rem}.ot-sl-about b{color:var(--sl-ink);font-size:.95rem;font-weight:600}.ot-sl-about img{width:100%;aspect-ratio:16/10;border-radius:.7rem;object-fit:cover}\
@media(max-width:36rem){.ot-sl-pop[data-about=true]{--sl-wide:16rem}.ot-sl-row:has(.ot-sl-meters){flex-wrap:wrap}.ot-sl-meters{order:9;display:flex;flex-basis:100%;gap:1.25rem}.ot-sl-meter{grid-template-columns:auto auto}.ot-sl-main:has(>.ot-sl-about){flex-direction:column}.ot-sl-main:has(>.ot-sl-about)>.ot-sl-scroll{flex:1 1 auto}.ot-sl-about{width:auto;max-height:6rem;border-inline-start:0;border-top:1px solid var(--sl-line);padding:.8rem 1rem}.ot-sl-about img{display:none}}\
.ot-sl-confirm{display:grid;flex:none;gap:.7rem;padding:.9rem;border-top:1px solid var(--sl-line);background:color-mix(in oklab,#f59e0b 9%,transparent)}.ot-sl-confirm b{font-weight:600}.ot-sl-answers{display:flex;justify-content:flex-end;gap:.5rem}.ot-sl-yes,.ot-sl-no{min-height:2.25rem;padding:0 .9rem;border-radius:.65rem;font-weight:600;cursor:pointer}.ot-sl-no{background:var(--sl-wash)}.ot-sl-yes{background:var(--sl-ink);color:var(--sl-p)}\
.ot-sl-foot{display:flex;flex:none;align-items:center;gap:.6rem;padding:.55rem .9rem;border-top:1px solid var(--sl-line);font-size:.75rem;color:var(--sl-dim)}.ot-sl-action{display:flex;flex:none;align-items:center;gap:.6rem;min-height:2.65rem;padding:0 1.05rem;border-top:1px solid var(--sl-line);font-weight:550;text-align:start;cursor:pointer}.ot-sl-action svg{width:1.05rem;height:1.05rem;color:var(--sl-dim)}.ot-sl-action:hover{background:var(--sl-wash)}\
.ot-sl-say{display:flex;align-items:baseline;gap:.35rem}.ot-sl-top{display:flex;min-width:0;align-items:center;gap:.5rem}.ot-sl-soft{position:absolute;z-index:-1;inset:0;border-radius:inherit;background:color-mix(in oklab,currentColor 9%,transparent)}\
@media(pointer:coarse){.ot-sl-row{min-height:2.75rem}.ot-sl-ask{font-size:max(1rem,var(--sl-f))}button.ot-sl-head,.ot-sl-back,.ot-sl-action,.ot-sl-yes,.ot-sl-no,.ot-sl-near,.ot-sl-more{min-height:2.75rem}}\
@media(prefers-reduced-motion:no-preference){.ot-sl-chev{transition:transform .28s cubic-bezier(.3,1.4,.5,1)}.ot-sl-halo{transition:opacity .2s}.ot-sl-now[data-fresh=true]{animation:ot-sl-swap .3s cubic-bezier(.2,.9,.3,1)}.ot-sl-tool,.ot-sl-step{transition:background-color .15s,color .15s,transform .15s}.ot-sl-step:active:not(:disabled),.ot-sl-tool:active{transform:scale(.88)}.ot-sl-undo{animation:ot-sl-pop .25s cubic-bezier(.3,1.5,.5,1)}.ot-sl-undo circle{animation:ot-sl-left 6s linear both}\
.ot-sl-say{animation:ot-sl-say .25s ease-out}.ot-sl-box[data-bad=true]{animation:ot-sl-no .35s}\
.ot-sl-pop{--sl-from:translateY(-.4rem) scale(.965);opacity:0;transform:var(--sl-from);transform-origin:50% 0;transition:opacity .15s ease-out,transform .24s cubic-bezier(.2,1.1,.3,1),filter .24s,display .24s allow-discrete,overlay .24s allow-discrete}.ot-sl-pop:is(:popover-open,[data-open=key]){opacity:1;transform:none;filter:none}@starting-style{.ot-sl-pop:is(:popover-open,[data-open=key]){opacity:0;transform:var(--sl-from);filter:var(--sl-blur,none)}}\
.ot-sl-pop[data-line]{transform-origin:50% calc(.4rem + (var(--sl-at) + .5)*var(--sl-row));--sl-from:scale(.96)}.ot-sl-pop[data-line]:not(:popover-open,[data-open=key],[data-animate=none]){transition:opacity .15s ease-out,transform .24s,display .24s allow-discrete,overlay .24s allow-discrete,--sl-at 0s .3s}\
.ot-sl-pop[data-animate=slide]{--sl-from:translateY(-1.1rem)}.ot-sl-pop[data-animate=fade]{--sl-from:none}.ot-sl-pop[data-animate=blur]{--sl-from:scale(1.03);--sl-blur:blur(12px)}.ot-sl-pop[data-animate=blur]:not(:popover-open,[data-open=key]){filter:blur(12px)}.ot-sl-pop[data-animate=none]{transition:none}\
.ot-sl-glide{transition:top .18s cubic-bezier(.2,.9,.3,1),left .18s cubic-bezier(.2,.9,.3,1),width .18s,height .18s,opacity .15s}.ot-sl-turn{transition:transform .22s}.ot-sl-check :is(path,polyline){transition:stroke-dashoffset .35s cubic-bezier(.4,0,.2,1)}\
.ot-sl-pop:not([data-animate=none]) .ot-sl-row{animation:ot-sl-in .3s cubic-bezier(.2,.9,.3,1) backwards}.ot-sl-row:nth-child(2){animation-delay:18ms!important}.ot-sl-row:nth-child(3){animation-delay:36ms!important}.ot-sl-row:nth-child(4){animation-delay:54ms!important}.ot-sl-row:nth-child(5){animation-delay:72ms!important}.ot-sl-row:nth-child(6){animation-delay:88ms!important}.ot-sl-row:nth-child(7){animation-delay:102ms!important}.ot-sl-row:nth-child(n+8){animation-delay:114ms!important}\
.ot-sl-level[data-way=deep]{animation:ot-sl-deep .28s cubic-bezier(.2,.9,.3,1)}.ot-sl-level[data-way=up]{animation:ot-sl-up .28s cubic-bezier(.2,.9,.3,1)}.ot-sl-level[data-way] .ot-sl-row{animation:none!important}.ot-sl-bone{animation:ot-sl-bone 1.2s ease-in-out infinite}.ot-sl-confirm{animation:ot-sl-say .22s ease-out}.ot-sl-abouttext{animation:ot-sl-swap .22s ease-out}}\
}";

const SHAPES: &str = "@layer components{.ot-sl-rows[data-cols=\"2\"]{grid-template-columns:repeat(2,minmax(0,1fr))}.ot-sl-rows[data-cols=\"3\"]{grid-template-columns:repeat(3,minmax(0,1fr))}.ot-sl-rows[data-cols=\"4\"]{grid-template-columns:repeat(4,minmax(0,1fr))}.ot-sl-rows[data-cols=\"5\"]{grid-template-columns:repeat(5,minmax(0,1fr))}.ot-sl-rows[data-cols=\"6\"]{grid-template-columns:repeat(6,minmax(0,1fr))}.ot-sl-rows[data-cols=\"7\"]{grid-template-columns:repeat(7,minmax(0,1fr))}.ot-sl-rows[data-cols=\"8\"]{grid-template-columns:repeat(8,minmax(0,1fr))}\
[data-list=cards] :is(.ot-sl-rows,.ot-sl-level){gap:.4rem}[data-list=cards] .ot-sl-row{padding:.75rem .8rem;border-radius:.85rem;box-shadow:inset 0 0 0 1px var(--sl-line);align-items:center}[data-list=cards] .ot-sl-glide{border-radius:.85rem}[data-list=cards] .ot-sl-photo{width:3.25rem;height:3.25rem;border-radius:.75rem}[data-list=cards] .ot-sl-hint{white-space:normal}\
[data-list=grid] .ot-sl-rows{gap:.4rem}[data-list=grid] .ot-sl-row{flex-direction:column;justify-content:flex-start;gap:.5rem;padding:.6rem;text-align:center;border-radius:.85rem}[data-list=grid] .ot-sl-glide{border-radius:.85rem}[data-list=grid] .ot-sl-photo{width:100%;height:auto;aspect-ratio:4/3;border-radius:.6rem}[data-list=grid] .ot-sl-body{width:100%;flex:none}[data-list=grid] .ot-sl-check{position:absolute;top:.75rem;right:.75rem;width:1.35rem;height:1.35rem;border-radius:50%;background:var(--sl-p);opacity:0}[data-list=grid] [aria-selected=true] .ot-sl-check{opacity:1}[data-list=grid] .ot-sl-check svg{width:.85rem;height:.85rem}\
[data-list=tiles] .ot-sl-rows{gap:.35rem}[data-list=tiles] .ot-sl-row{flex-direction:column;justify-content:center;gap:.15rem;min-height:2.75rem;padding:.4rem .3rem;text-align:center;box-shadow:inset 0 0 0 1px var(--sl-line)}[data-list=tiles] .ot-sl-body{flex:none;width:100%}[data-list=tiles] :is(.ot-sl-check,.ot-sl-detail){display:none}[data-list=tiles] .ot-sl-soft{box-shadow:inset 0 0 0 2px currentColor}[data-list=tiles] .ot-sl-top,[data-list=grid] .ot-sl-top{justify-content:center}[data-list=tiles] .ot-sl-row[aria-disabled=true]{background:linear-gradient(to top right,transparent calc(50% - .5px),var(--sl-line) 0 calc(50% + .5px),transparent 0)}\
[data-list=swatches] .ot-sl-rows{gap:.15rem;justify-items:center}[data-list=swatches] .ot-sl-row{justify-content:center;min-height:0;max-width:2.85rem;aspect-ratio:1;padding:.35rem}[data-list=swatches] :is(.ot-sl-badge,.ot-sl-detail,.ot-sl-hint){display:none}[data-list=swatches] .ot-sl-body{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}[data-list=swatches] .ot-sl-dot{width:100%;height:100%;max-width:2rem}[data-list=swatches] .ot-sl-check{position:absolute;inset:0;width:auto;color:#fff!important;filter:drop-shadow(0 0 2px rgb(0 0 0/.75))}[data-list=swatches] .ot-sl-row:not([aria-selected=true]) .ot-sl-check{display:none}[data-list=swatches] .ot-sl-soft{background:none;box-shadow:inset 0 0 0 2px currentColor}\
[data-list=compact] .ot-sl-row{min-height:1.85rem;padding:.2rem .6rem;gap:.55rem;border-radius:.5rem}[data-list=compact] .ot-sl-glide{border-radius:.5rem}[data-list=compact] .ot-sl-face{width:1.25rem;height:1.25rem;background:none}[data-list=compact] .ot-sl-hint{display:none}\
@media(pointer:coarse){[data-list=compact] .ot-sl-row{min-height:2.75rem}}\
@media(prefers-reduced-motion:no-preference){[data-list=swatches] .ot-sl-dot{transition:transform .2s cubic-bezier(.3,1.6,.5,1)}[data-list=swatches] .ot-sl-row:is(:hover,[data-at=true]) .ot-sl-dot{transform:scale(1.12)}}}";

const BARE: &str = "@layer components{.ot-sl-box[data-as]{display:inline-flex;align-items:center;gap:.5rem;font-size:var(--sl-f);max-width:100%}.ot-sl-box[data-as] .ot-sl-btn{color:inherit;flex:0 1 auto}.ot-sl-box[data-as]:has(>.ot-sl-btn:focus-visible){outline:2px solid currentColor;outline-offset:2px}.ot-sl-box[data-as]:has(:disabled){opacity:.55}\
.ot-sl-box[data-as=chip]{height:calc(var(--sl-h) - .65rem);padding:0 .7rem 0 .8rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--sl-line);font-weight:550;gap:.4rem;color:var(--sl-ink)}.ot-sl-box[data-as=chip][data-filled=false]{box-shadow:none;border:1px dashed color-mix(in oklab,var(--sl-ink) 28%,transparent);color:var(--sl-dim)}.ot-sl-box[data-as=chip]:hover{background-color:var(--sl-wash)}.ot-sl-box[data-as=chip] .ot-sl-quiet{color:inherit;opacity:.78}\
.ot-sl-box[data-as=inline]{display:inline-flex;gap:.2em;font:inherit;font-weight:600;line-height:inherit;border-bottom:1.5px dotted currentColor;vertical-align:baseline}.ot-sl-box[data-as=inline] .ot-sl-chev{color:inherit;opacity:.7}.ot-sl-box[data-as=inline] .ot-sl-chev svg{width:.85em;height:.85em}.ot-sl-box[data-as=inline] .ot-sl-btn::after{inset:-.35em -.2em}.ot-sl[data-as=inline]{display:inline-flex;width:auto;vertical-align:baseline}.ot-sl[data-as=inline] .ot-sl-line{display:inline-flex}\
.ot-sl-box[data-as=button]{height:var(--sl-h);padding:0 1rem;border-radius:.8rem;font-weight:600}.ot-sl-box[data-as=button] :is(.ot-sl-chev,.ot-sl-lead){color:inherit;opacity:.8}\
.ot-sl-box[data-as=icon]{justify-content:center;width:var(--sl-h);height:var(--sl-h);border-radius:.8rem;box-shadow:inset 0 0 0 1px var(--sl-line);color:var(--sl-ink)}.ot-sl-box[data-as=icon]:hover{background:var(--sl-wash)}.ot-sl-box[data-as=icon] .ot-sl-btn{justify-content:center}.ot-sl-box[data-as=icon] .ot-sl-lead{color:inherit}\
.ot-sl[data-as=card]{--sl-half:3.5rem}.ot-sl-box[data-as=card]{display:flex;width:100%;gap:.9rem;padding:.85rem 1rem;border-radius:1.1rem;background:var(--sl-p);color:var(--sl-ink);box-shadow:0 0 0 1px var(--sl-line),0 1px 2px rgb(0 0 0/.05),0 16px 30px -22px var(--sl-shade)}.ot-sl-box[data-as=card]:hover{box-shadow:0 0 0 1px color-mix(in oklab,var(--sl-ink) 26%,transparent),0 18px 34px -20px var(--sl-shade)}.ot-sl-box[data-as=card] .ot-sl-btn{flex:1 1 0%;gap:.9rem}.ot-sl-box[data-as=card] .ot-sl-now{gap:.9rem}.ot-sl-box[data-as=card] :is(.ot-sl-face,.ot-sl-photo){width:2.9rem;height:2.9rem;border-radius:.85rem}.ot-sl-box[data-as=card] .ot-sl-face svg{width:1.35rem;height:1.35rem}.ot-sl-box[data-as=card] .ot-sl-face.ot-sl-bare{font-size:2rem;background:var(--sl-wash)}.ot-sl-box[data-as=card] .ot-sl-face[data-hue]{font-size:1rem}.ot-sl-box[data-as=card] .ot-sl-text{font-weight:600}\
@media(prefers-reduced-motion:no-preference){.ot-sl-box[data-as]{transition:background-color .15s,box-shadow .2s,transform .15s}.ot-sl-box:is([data-as=chip],[data-as=icon],[data-as=button]):active{transform:scale(.97)}}\
@media(pointer:coarse){.ot-sl-box:is([data-as=chip],[data-as=icon]) .ot-sl-btn::after{inset:-.4rem}}}";

const FOLDS: &str = "@layer components{.ot-sl-segs{position:relative;display:inline-grid;grid-auto-flow:column;grid-auto-columns:minmax(max-content,1fr);max-width:100%;padding:.25rem;border-radius:.9rem;background:var(--sl-wash);anchor-scope:--ot-sl-seg}.ot-sl[data-fit=false] .ot-sl-segs{display:grid}\
.ot-sl-seg{position:relative;z-index:1;display:inline-flex;align-items:center;justify-content:center;gap:.45rem;height:calc(var(--sl-h) - .5rem);padding:0 .9rem;border-radius:.7rem;font-size:var(--sl-f);font-weight:550;white-space:nowrap;color:var(--sl-dim);cursor:pointer}.ot-sl-seg svg{width:1.05em;height:1.05em}.ot-sl-seg[aria-checked=true]{color:var(--sl-ink);anchor-name:--ot-sl-seg}.ot-sl-seg:disabled{opacity:.45;cursor:not-allowed}\
.ot-sl-thumb{position:absolute;border-radius:.7rem;background:var(--sl-p);box-shadow:0 0 0 1px var(--sl-line),0 6px 14px -8px var(--sl-shade)}@supports(anchor-scope:all){.ot-sl-thumb{position-anchor:--ot-sl-seg;top:anchor(top);left:anchor(left);width:anchor-size(width);height:anchor-size(height)}}@supports not (anchor-scope:all){.ot-sl-seg[aria-checked=true]{background:var(--sl-p)}}\
.ot-sl-fold{container-type:inline-size;min-width:0;width:100%}.ot-sl-fold>.ot-sl-line{display:none}\
@media(pointer:coarse){.ot-sl-seg{min-height:2.75rem}}@media(prefers-reduced-motion:no-preference){.ot-sl-thumb{transition:left .34s cubic-bezier(.3,1.25,.4,1),top .34s,width .34s cubic-bezier(.3,1.25,.4,1)}.ot-sl-seg{transition:color .2s}}}";

const WHEEL: &str = "@layer components{@keyframes ot-sl-roll{0%{opacity:.08;transform:perspective(22rem) rotateX(62deg) scale(.86)}50%{opacity:1;transform:none}100%{opacity:.08;transform:perspective(22rem) rotateX(-62deg) scale(.86)}}\
.ot-sl-drum{position:relative;overflow:hidden;border-radius:1.05rem;background:var(--sl-p);box-shadow:0 0 0 1px var(--sl-line),inset 0 12px 22px -18px var(--sl-shade),inset 0 -12px 22px -18px var(--sl-shade)}.ot-sl-drum::before{content:\"\";position:absolute;inset:80px .5rem auto;height:40px;border-radius:.7rem;background:var(--sl-wash);box-shadow:inset 0 0 0 1px var(--sl-line)}\
.ot-sl-wheel{position:relative;height:200px;overflow-y:auto;overscroll-behavior:contain;scroll-snap-type:y mandatory;scrollbar-width:none;padding-block:80px;outline:none;cursor:grab;mask:linear-gradient(#0000,#000 35%,#000 65%,#0000)}.ot-sl-wheel::-webkit-scrollbar{display:none}.ot-sl-drum:has(.ot-sl-wheel:focus-visible){outline:2px solid currentColor;outline-offset:2px}\
.ot-sl-spoke{display:flex;width:100%;height:40px;padding-inline:1.4rem;white-space:nowrap;align-items:center;justify-content:center;gap:.6rem;font-size:1.05rem;font-weight:500;color:var(--sl-dim);cursor:pointer;outline:none}.ot-sl-spoke[aria-selected=true]{color:var(--sl-ink);font-weight:650}.ot-sl-spoke[aria-disabled=true]{text-decoration:line-through}.ot-sl-wheel[data-free=true] .ot-sl-spoke,.ot-sl-spoke[aria-selected=true]{scroll-snap-align:center}\
@media(prefers-reduced-motion:no-preference){@supports(animation-timeline:view()){.ot-sl-spoke{animation:ot-sl-roll linear both;animation-timeline:view()}}}}";

const SHEETED: &str = "@layer components{@media(max-width:40rem){.ot-sl-pop[data-sheet=true]{position-area:none;position-try-fallbacks:none;inset:auto 0 0;margin:0;width:100%;max-width:none;max-height:82dvh;border-radius:1.4rem 1.4rem 0 0;padding-bottom:env(safe-area-inset-bottom);--sl-from:translateY(100%);transform-origin:50% 100%}.ot-sl-pop[data-sheet=true]::backdrop{background:rgb(12 10 9/.45);backdrop-filter:blur(2px)}.ot-sl-pop[data-sheet=true][data-open=key]{box-shadow:0 0 0 200vmax rgb(12 10 9/.45)}\
[data-sheet=true] .ot-sl-grab{display:grid;flex:none;place-items:center;width:100%;height:1.6rem;cursor:pointer;color:var(--sl-dim)}[data-sheet=true] .ot-sl-grab::before{content:\"\";width:2.4rem;height:.28rem;border-radius:9px;background:currentColor;opacity:.45}[data-sheet=true] .ot-sl-title{display:block;flex:none;padding:.1rem 1.1rem .7rem;font-size:1.05rem;font-weight:650}[data-sheet=true] .ot-sl-row{min-height:3rem;font-size:1rem}\
@media(prefers-reduced-motion:no-preference){.ot-sl-pop[data-sheet=true]{opacity:1;transition:transform .36s cubic-bezier(.2,.95,.25,1),display .36s allow-discrete,overlay .36s allow-discrete}.ot-sl-pop[data-sheet=true]::backdrop{transition:opacity .3s,display .3s allow-discrete,overlay .3s allow-discrete;opacity:0}.ot-sl-pop[data-sheet=true]:popover-open::backdrop{opacity:1}@starting-style{.ot-sl-pop[data-sheet=true]:popover-open::backdrop{opacity:0}.ot-sl-pop[data-sheet=true]:is(:popover-open,[data-open=key]){opacity:1}}}}}";

const NAMED: &str = ".ot-sl-box .ot-name{z-index:0;left:auto}.ot-sl-box .ot-name[data-up=true]:is([data-name=float],[data-name=inset]){top:.95rem;scale:.8}.ot-sl-box .ot-name[data-up=true][data-name=notch]{top:0;scale:.82;padding-inline:.4em;margin-left:-.4em}.ot-sl-box .ot-name[data-name=notch]{z-index:2}.ot-sl-btn[data-hush=true] .ot-sl-value{opacity:0}";

impl<N> Selectbox<N> {
    pub fn choices(&self) -> Vec<Choice> {
        match &self.items {
            Some(items) => items.0.clone(),
            None => choices(self.options.as_ref(), self.values.as_ref(), self.hints.as_ref(), self.icons.as_ref(), self.groups.as_ref()),
        }
    }

    fn sort(&self) -> &str {
        self.kind.as_deref().unwrap_or_default()
    }

    pub fn all(&self) -> Vec<Rc<One>> {
        let own = self.choices();
        let mut all: Vec<One> = if own.is_empty() && self.options.is_none() && self.items.is_none() { ready(self.sort()) } else { own.into_iter().map(One::from).collect() };
        if self.items.is_some() {
            all.iter_mut().enumerate().for_each(|(at, one)| if let Some(value) = says(self.values.as_ref(), at) { one.value = value });
        }
        for (at, one) in all.iter_mut().enumerate() {
            one.image = says(self.images.as_ref(), at).or(one.image.take());
            one.badge = says(self.badges.as_ref(), at).or(one.badge.take());
            one.detail = says(self.details.as_ref(), at).or(one.detail.take());
            one.dot = says(self.dots.as_ref(), at).or(one.dot.take());
            one.about = says(self.about.as_ref(), at);
            if let Some(more) = says(self.also.as_ref(), at) {
                one.also = cx(&[&one.also, &more]);
            }
            if let Some(meters) = says(self.meters.as_ref(), at) {
                one.meters = levels(&meters);
            }
            if let Some(place) = wants(self.off.as_ref(), one) {
                one.off = true;
                one.why = says(self.off_why.as_ref(), place);
            }
            if self.look.has("tree") {
                one.path = one.text.split('/').map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect();
            }
        }
        if self.only.is_some() {
            all.retain(|one| wants(self.only.as_ref(), one).is_some());
        }
        all.into_iter().map(Rc::new).collect()
    }

    fn way(&self) -> Option<&'static str> {
        [("chip", "chip"), ("inline", "inline"), ("button", "button"), ("icon_only", "icon"), ("card", "card")].into_iter().find(|(word, _)| self.look.has(word)).map(|(_, way)| way)
    }

    fn list_name(&self) -> &str {
        let usual = match self.sort() {
            "size" | "hour" | "month" => "tiles",
            "color" => "swatches",
            "model" => "cards",
            _ => "rows",
        };
        self.list.as_deref().filter(|name| matches!(*name, "rows" | "cards" | "grid" | "tiles" | "swatches" | "compact")).unwrap_or(usual)
    }

    fn cols(&self) -> usize {
        let usual = match self.list_name() {
            "tiles" => 3,
            "swatches" => 8,
            "grid" => 2,
            _ => 1,
        };
        self.columns.map_or(usual, |most| most.get().clamp(1.0, 8.0) as usize)
    }

    fn finds(&self, most: Option<usize>) -> bool {
        self.look.has("find") || self.look.has("make") || self.search.is_some() || self.find_text.is_some() || most.is_some() || matches!(self.sort(), "country" | "currency" | "language" | "timezone")
    }

    fn off(&self) -> bool {
        self.look.has("disabled")
    }

    fn least(&self) -> usize {
        self.find_from.map_or(0, |least| least.get().max(0.0) as usize)
    }

    fn broke(&self) -> Option<&str> {
        self.failed.as_deref().filter(|text| !text.is_empty())
    }

    fn stalled(&self, board: &Board) -> bool {
        waits(self.loading, &self.look) == Some(true) && (board.stops.is_empty() || self.search.is_some())
    }

    fn frozen(&self) -> bool {
        self.off() || self.look.has("readonly") || self.look.has("lock") || self.lock.is_some()
    }

    fn field(&self) -> Field<N> {
        Field { look: self.look.clone(), box_class: self.box_class.clone(), label_class: self.label_class.clone(), ..Field::default() }
    }

    fn below(&self, all: &[Rc<One>], path: &[String]) -> Vec<Stop> {
        let mut out: Vec<Stop> = Vec::new();
        for one in all.iter().filter(|one| one.path.len() > path.len() && one.path.starts_with(path)) {
            let name = &one.path[path.len()];
            if one.path.len() == path.len() + 1 {
                out.push(Stop { sort: Sort::Row, one: Rc::clone(one), key: one.value.clone(), spots: Vec::new(), place: None, leaves: 0 });
                continue;
            }
            match out.iter_mut().find(|stop| stop.sort == Sort::Branch && stop.one.text == *name) {
                Some(stop) => stop.leaves += 1,
                None => {
                    let branch = One { value: name.clone(), text: name.clone(), icon: one.icon.clone(), ..One::default() };
                    out.push(Stop { sort: Sort::Branch, one: Rc::new(branch), key: format!("{name}/"), spots: Vec::new(), place: None, leaves: 1 });
                }
            }
        }
        out
    }

    pub fn board(&self, all: &[Rc<One>], run: &Run, now: &str) -> Board {
        let typed = run.typed.trim();
        let mut board = Board { most: drawn(all.len(), self.page_size), ..Board::default() };
        if self.finds(board.most) && typed.chars().count() < self.least() {
            board.early = self.least();
            return board;
        }
        let tree = self.look.has("tree");
        if tree && typed.is_empty() {
            board.stops = self.below(all, run.path.as_deref().unwrap_or(&[]));
            board.shown = board.stops.len();
            board.total = board.shown;
            board.sections.push(Section { count: board.shown, to: board.shown, ..Section::default() });
            return board;
        }
        let served = self.search.is_some() || self.look.has("served");
        let rows = if served { all.iter().map(|one| (Rc::clone(one), lit(&one.text, typed))).collect() } else { matching(all, typed) };
        board.total = rows.len();
        let most = board.most.unwrap_or(usize::MAX);
        let mut lists: Vec<(Option<String>, &'static str, Vec<Stop>)> = Vec::new();
        if typed.is_empty() {
            for (name, picked) in [("Starred", &self.starred), ("Recent", &self.recent)] {
                let stops: Vec<Stop> = picked
                    .iter()
                    .flat_map(|names| names.iter())
                    .filter_map(|name| all.iter().find(|one| one.value == *name || one.text == *name))
                    .map(|one| Stop { sort: Sort::Row, one: Rc::clone(one), key: format!("{name} {}", one.value), spots: Vec::new(), place: None, leaves: 0 })
                    .collect();
                if !stops.is_empty() {
                    lists.push((Some(name.into()), "top", stops));
                }
            }
        }
        let grouped = typed.is_empty() || served;
        let rest = (!lists.is_empty()).then(|| "All".to_string());
        let mut kept = 0;
        for (place, (one, spots)) in rows.into_iter().enumerate() {
            if place >= most {
                if !typed.is_empty() || kept > 0 || one.value != now {
                    continue;
                }
                kept += 1;
            }
            let group = one.group.clone().filter(|_| grouped).or_else(|| rest.clone());
            let stop = Stop { sort: Sort::Row, key: one.value.clone(), spots, place: Some(place + 1), leaves: 0, one };
            board.shown += 1;
            match lists.last_mut() {
                Some((name, "own", stops)) if *name == group => stops.push(stop),
                _ => lists.push((group, "own", vec![stop])),
            }
        }
        let folds = self.look.has("fold");
        for (name, _, stops) in lists {
            let shut = folds && name.as_ref().is_some_and(|name| run.folded.contains(name));
            let head = name.as_ref().filter(|_| folds).map(|name| {
                board.stops.push(Stop { sort: Sort::Head, one: Rc::new(plain(name, name)), key: format!("{name} "), spots: Vec::new(), place: None, leaves: 0 });
                board.stops.len() - 1
            });
            let (count, from) = (stops.len(), board.stops.len());
            if !shut {
                board.stops.extend(stops);
            }
            board.sections.push(Section { name, count, shut, head, from, to: board.stops.len() });
        }
        if self.look.has("make") && !typed.is_empty() && !all.iter().any(|one| one.text.to_lowercase() == typed.to_lowercase()) {
            let from = board.stops.len();
            board.stops.push(Stop { sort: Sort::Make, one: Rc::new(plain(typed, typed)), key: "make a new one".into(), spots: Vec::new(), place: None, leaves: 0 });
            board.sections.push(Section { count: 1, from, to: from + 1, ..Section::default() });
        } else if board.stops.is_empty() && !served {
            board.near = closest(typed, all.iter().map(|one| one.text.as_str()));
        }
        board
    }

    fn sheet(&self, uid: &str) -> String {
        let mut all = String::new();
        let marks = SKINS.iter().any(|skin| self.look.has(skin));
        let named = self.field().name_place().is_some();
        if marks || named {
            all.push_str(&self.field().sheet());
            all.push_str(NAMED);
        }
        all.push_str(SHEET);
        if self.list_name() != "rows" || self.cols() > 1 {
            all.push_str(SHAPES);
        }
        if self.way().is_some() {
            all.push_str(BARE);
        }
        if self.look.has("segments") {
            all.push_str(FOLDS);
            let letters: usize = self.all().iter().map(|one| one.text.chars().count().max(2)).sum();
            let room = letters as f64 * 0.56 + self.all().len() as f64 * if self.all().iter().any(|one| one.icon.is_some()) { 3.5 } else { 2.1 } + 0.5;
            all.push_str(&format!("@layer components{{@container(max-width:{room:.1}rem){{.ot-sl-{uid} .ot-sl-fold>.ot-sl-segs{{display:none}}.ot-sl-{uid} .ot-sl-fold>.ot-sl-line{{display:flex}}}}}}"));
        }
        if self.look.has("wheel") {
            all.push_str(WHEEL);
        }
        if self.look.has("sheet") {
            all.push_str(SHEETED);
        }
        if let Some(tall) = self.tall {
            all.push_str(&format!(".ot-sl-{uid}{{--sl-tall:{}px}}", tall.get().clamp(80.0, 2000.0)));
        }
        all
    }

    fn message(&self, run: &Run, now: &str) -> Option<(&'static str, String)> {
        let missing = || self.missing.clone().filter(|_| self.look.has("required") && run.touched && now.is_empty());
        self.error
            .clone()
            .or_else(missing)
            .map(|text| ("bad", text))
            .or_else(|| self.good.clone().filter(|_| !now.is_empty()).map(|text| ("good", text)))
            .or_else(|| self.warn.clone().map(|text| ("warn", text)))
            .or_else(|| self.lock.clone().map(|text| ("hint", text)))
            .or_else(|| self.hint.clone().map(|text| ("hint", text)))
    }

    pub fn draw(&self, uid: &str, now: &str, hands: Hands) -> Part {
        self.draw_with(uid, now, hands, None)
    }

    fn draw_with(&self, uid: &str, now: &str, hands: Hands, mut pen: Option<Pen>) -> Part {
        let run = (hands.read)();
        let id = self.look.id_with(if pen.is_some() { "combo" } else { "select" }, uid);
        let mut all = self.all();
        let current = all.iter().find(|one| one.value == now).cloned().or_else(|| run.kept.clone().filter(|one| one.value == now && !now.is_empty()).map(Rc::new)).or_else(|| pen.as_ref().and_then(Pen::known));
        if let Some(pen) = &mut pen {
            pen.trim(&mut all, &run);
        }
        let home = || current.as_ref().filter(|one| one.path.len() > 1).map(|one| one.path[..one.path.len() - 1].to_vec());
        let run = Run { path: run.path.clone().or_else(home), ..run };
        let run = match &pen {
            Some(pen) => pen.seek(run, &all, current.is_some()),
            None => run,
        };
        let board = self.board(&all, &run, now);
        let mut desk = Desk::new(self, &id, now, &all, &board, hands);
        if let Some(pen) = pen {
            desk.hold(pen, &run, current.as_deref());
        }
        let desk = Rc::new(desk);
        let current = current.filter(|_| desk.pen.is_none() || run.raw.is_none());
        let (block, way) = (if self.look.has("inline") { "span" } else { "div" }, self.way());
        let message = self.message(&run, now);
        let bad = message.as_ref().is_some_and(|(tone, _)| *tone == "bad");
        let view = View { p: self, run: &run, desk: &desk, board: &board, id: &id, now, current: current.as_deref(), block, way, bad, says: message.is_some() };
        let field = self.field();
        let fit = self.look.has("fit") || (way.is_some() && way != Some("card"));
        let wide = match way {
            Some("inline") => "inline-flex w-auto max-w-full align-baseline",
            _ if fit => "w-fit max-w-full",
            _ => "",
        };
        let base = Field::<N> { look: crate::Look { class: None, ..self.look.clone() }, ..Field::default() }.whole_class();
        let whole = crate::tw(&cx(&["ot-sl", &format!("ot-sl-{uid}"), OUTER, &crate::tw(&base, Some(wide))]), self.look.class.as_deref());
        let label = self.label.as_ref().filter(|_| field.name_place().is_none()).map(|text| {
            let hidden = self.look.has("hide_label") || matches!(way, Some("chip" | "inline" | "icon"));
            let class = if hidden { "sr-only".to_string() } else { field.label_classes() };
            tag("label")
                .class(class)
                .set("id", format!("{id}-label"))
                .set("for", id.clone())
                .kid(text.as_str())
                .kids(self.look.has("required").then(|| tag("span").class("text-red-500").set("aria-hidden", "true").kid("*")))
                .kids(self.look.has("optional").then(|| tag("span").class("text-xs font-normal text-stone-500 dark:text-stone-400").kid("Optional")))
                .kids(self.corner.as_ref().map(|corner| tag("span").class("ml-auto text-xs font-normal text-stone-500 dark:text-stone-400").kid(corner.as_str())))
        });
        let line = view.line();
        let middle: Vec<Tag> = if self.look.has("wheel") {
            vec![view.wheel(&all)]
        } else if self.look.has("segments") {
            vec![tag(block).class("ot-sl-fold").kid(view.segments(&all)).kid(line), view.panel()]
        } else {
            vec![line, view.panel()]
        };
        let ids = message.is_some().then(|| format!("{id}-hint"));
        let said = view.said();
        view.around(tag(block))
            .class(whole)
            .set("data-size", self.look.size.name())
            .set("data-fit", fit.to_string())
            .maybe("data-as", way.map(str::to_string))
            .kid(tag("style").kid(self.sheet(uid) + if desk.pen.is_some() { combo::SHEET } else { "" }))
            .kids(label)
            .kids(middle)
            .kids(self.name.as_ref().map(|name| tag("input").set("type", "hidden").set("name", name.clone()).set("value", now).flag("disabled", self.off())))
            .kids(message.map(|(tone, text)| {
                let class = match tone {
                    "bad" => ERROR,
                    "good" => GOOD,
                    "warn" => WARN,
                    _ => MESSAGE,
                };
                tag(block).key(format!("say {tone} {text}")).class(cx(&["ot-sl-say", class])).set("id", ids.unwrap_or_default()).set("data-tone", tone).maybe("role", (tone == "bad").then(|| "alert".into())).kid(text)
            }))
            .kid(tag("span").class("sr-only").set("role", "status").kid(said))
            .into()
    }
}

pub struct Desk {
    hands: Hands,
    id: String,
    now: String,
    stops: Vec<Stop>,
    texts: Vec<(String, bool)>,
    start: Option<usize>,
    all: Vec<Rc<One>>,
    columns: usize,
    finds: bool,
    frozen: bool,
    words: Vec<&'static str>,
    default: Option<String>,
    confirm: bool,
    risky: Option<Strs>,
    extras: bool,
    wait: u32,
    least: usize,
    change: Option<Tell>,
    trying: Option<Tell>,
    opened: Option<Tell>,
    closed: Option<Tell>,
    made: Option<Tell>,
    search: Option<Tell>,
    pen: Option<Pen>,
}

fn tell(who: &Option<Tell>, text: &str) {
    if let Some(who) = who {
        who(text.to_string());
    }
}

impl Desk {
    fn new<N>(p: &Selectbox<N>, id: &str, now: &str, all: &[Rc<One>], board: &Board, hands: Hands) -> Desk {
        let typed = (hands.read)().typed;
        let first = || board.stops.iter().position(|stop| stop.sort != Sort::Head && !stop.one.off).or_else(|| (!board.stops.is_empty()).then_some(0));
        let picked = || {
            let deep = all.iter().find(|one| one.value == now);
            board.stops.iter().position(|stop| match stop.sort {
                Sort::Row => stop.one.value == now,
                Sort::Branch => deep.is_some_and(|one| one.path.contains(&stop.one.text)),
                _ => false,
            })
        };
        Desk {
            hands,
            id: id.into(),
            now: now.into(),
            texts: board.stops.iter().map(|stop| (stop.one.path.last().unwrap_or(&stop.one.text).clone(), stop.one.off || stop.sort == Sort::Head)).collect(),
            start: if typed.trim().is_empty() { picked().or_else(first) } else { first() },
            stops: board.stops.clone(),
            all: all.to_vec(),
            columns: p.cols(),
            finds: p.finds(board.most),
            frozen: p.frozen(),
            words: p.look.words.clone(),
            default: p.default.clone(),
            confirm: p.confirm.is_some(),
            risky: p.risky.clone(),
            extras: p.action.is_some()
                || match (p.broke(), board.stops.is_empty()) {
                    (Some(_), _) => p.retry.is_some(),
                    (None, true) => board.near.is_some(),
                    (None, false) => p.more.is_some() && !p.stalled(board),
                },
            wait: p.wait.map_or(250, |wait| wait.get().max(0.0) as u32),
            least: p.least(),
            change: p.change.clone(),
            trying: p.trying.clone(),
            opened: p.opened.clone(),
            closed: p.closed.clone(),
            made: p.made.clone(),
            search: p.search.clone(),
            pen: None,
        }
    }

    fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    fn run(&self) -> Run {
        (self.hands.read)()
    }

    fn keep(&self, run: Run) {
        if self.run() != run {
            (self.hands.write)(run);
        }
    }

    fn row(&self, at: usize) -> String {
        format!("{}-list-{at}", self.id)
    }

    fn at(&self, run: &Run) -> Option<usize> {
        run.at.filter(|at| *at < self.stops.len()).or(self.start)
    }

    fn look_at(&self, run: &mut Run, at: usize) {
        run.at = Some(at);
        let Some(stop) = self.stops.get(at).filter(|stop| stop.sort == Sort::Row && !stop.one.off) else { return };
        if self.trying.is_some() && run.tried.as_ref() != Some(&stop.one.value) {
            run.tried = Some(stop.one.value.clone());
            tell(&self.trying, &stop.one.value);
        }
    }

    fn aim(&self, at: usize) {
        if !self.finds {
            (self.hands.focus)(&self.row(at));
        }
    }

    fn put(self: &Rc<Self>, run: &mut Run, value: &str) {
        run.tried = None;
        run.touched = true;
        if value == self.now {
            return;
        }
        run.stamp = run.stamp.wrapping_add(1);
        run.kept = self.all.iter().find(|one| one.value == value).map(|one| (**one).clone()).or_else(|| run.kept.take());
        if self.has("undo") {
            run.old = Some(run.was.take().unwrap_or_else(|| self.now.clone()));
            let (stamp, desk) = (run.stamp, Rc::clone(self));
            (self.hands.after)(
                6000,
                Box::new(move || {
                    let run = desk.run();
                    if run.stamp == stamp && run.old.is_some() {
                        desk.keep(Run { old: None, ..run });
                    }
                }),
            );
        }
        (self.hands.set)(value.to_string());
        tell(&self.change, value);
    }

    fn tidy(&self, run: &mut Run) {
        run.open = false;
        run.by_key = false;
        run.shut = false;
        run.typed.clear();
        run.at = None;
        run.path = None;
        run.back = false;
        run.asks = None;
        run.loose = false;
        run.keyed = false;
        run.touched = true;
        run.said.clear();
        run.raw = None;
        run.was = None;
        run.pressed = false;
        run.left = (self.hands.now)();
        if run.tried.take().is_some() {
            tell(&self.trying, &self.now);
        }
    }

    fn leave(&self, run: &mut Run) {
        self.leave_with(run, &self.now);
    }

    fn leave_with(&self, run: &mut Run, now: &str) {
        if run.by_key {
            self.tidy(run);
            tell(&self.closed, now);
            (self.hands.focus)(&self.id);
        } else {
            run.open = true;
            run.shut = true;
        }
    }

    fn toggled(&self) {
        let mut run = self.run();
        if run.by_key {
            return;
        }
        if run.open {
            self.tidy(&mut run);
            self.keep(run);
            tell(&self.closed, &self.now);
        } else {
            run.typed.clear();
            run.open = true;
            self.keep(run);
            tell(&self.opened, &self.now);
        }
    }

    fn open_by_key(&self, up: bool) {
        if self.frozen || self.has("segments") {
            return;
        }
        let run = Run { open: true, by_key: true, keyed: true, typed: String::new(), ..self.run() };
        let at = self.start.or(if up { self.stops.len().checked_sub(1) } else { None });
        self.keep(run);
        tell(&self.opened, &self.now);
        let target = if self.finds { format!("{}-search", self.id) } else { self.row(at.unwrap_or(0)) };
        (self.hands.focus)(&target);
    }

    fn pick(self: &Rc<Self>, at: usize, by_click: bool) {
        let Some(stop) = self.stops.get(at) else { return };
        let mut run = Run { open: true, ..self.run() };
        let one = &stop.one;
        match stop.sort {
            Sort::Head => {
                match run.folded.iter().position(|name| *name == one.text) {
                    Some(place) => drop(run.folded.remove(place)),
                    None => run.folded.push(one.text.clone()),
                }
                run.at = Some(at);
                return self.keep(run);
            }
            Sort::Branch => {
                let mut path = run.path.take().unwrap_or_else(|| self.home());
                path.push(one.text.clone());
                run.path = Some(path);
                run.back = false;
                run.at = None;
                self.keep(run);
                return self.aim(0);
            }
            Sort::Make => {
                run.kept = Some((**one).clone());
                tell(&self.made, &one.text);
            }
            Sort::Row if one.off => {
                run.said = one.why.clone().unwrap_or_else(|| format!("{} cannot be picked", one.text));
                return self.keep(run);
            }
            Sort::Row if self.confirm && one.value != self.now && self.risky.as_ref().map_or(true, |list| wants(Some(list), one).is_some()) => {
                run.asks = Some(one.value.clone());
                run.at = Some(at);
                self.keep(run);
                return (self.hands.focus)(&format!("{}-yes", self.id));
            }
            Sort::Row => {}
        }
        let value = if self.has("again") && one.value == self.now { "" } else { one.value.as_str() };
        self.put(&mut run, value);
        if by_click && run.by_key {
            self.leave_with(&mut run, value);
        }
        self.keep(run);
        if !by_click {
            let (desk, value) = (Rc::clone(self), value.to_string());
            (self.hands.after)(
                20,
                Box::new(move || {
                    let mut run = desk.run();
                    if run.open {
                        desk.leave_with(&mut run, &value);
                        desk.keep(run);
                    }
                }),
            );
        }
    }

    fn home(&self) -> Vec<String> {
        self.all.iter().find(|one| one.value == self.now && one.path.len() > 1).map(|one| one.path[..one.path.len() - 1].to_vec()).unwrap_or_default()
    }

    fn up(&self) {
        let mut run = self.run();
        let mut path = run.path.take().unwrap_or_else(|| self.home());
        let left = path.pop();
        run.path = Some(path);
        run.back = true;
        run.at = None;
        if left.is_some() {
            self.keep(run);
            self.aim(0);
        }
    }

    fn answer(self: &Rc<Self>, yes: bool) {
        let mut run = self.run();
        let Some(value) = run.asks.take() else { return };
        if yes {
            self.put(&mut run, &value);
            self.leave_with(&mut run, &value);
            return self.keep(run);
        }
        self.keep(run);
        self.refocus();
    }

    fn extra_key(&self, sent: &Sent, last: bool) {
        let mut run = self.run();
        match sent.key.as_str() {
            "ArrowUp" | "ArrowDown" => self.refocus(),
            "Tab" if !last => {}
            "Tab" => {
                self.leave(&mut run);
                self.keep(run);
            }
            "Escape" if run.by_key => {
                self.leave(&mut run);
                self.keep(run);
            }
            _ => {}
        }
    }

    fn refocus(&self) {
        let at = self.at(&self.run()).unwrap_or(0);
        (self.hands.focus)(&if self.finds { format!("{}-search", self.id) } else { self.row(at) });
    }

    fn key(self: &Rc<Self>, sent: &Sent) {
        let mut run = Run { open: true, ..self.run() };
        let at = self.at(&run);
        if run.asks.is_some() {
            if sent.key == "Escape" && run.by_key {
                self.answer(false);
            }
            return;
        }
        let sort = at.and_then(|at| self.stops.get(at)).map(|stop| stop.sort);
        match sent.key.as_str() {
            "Escape" if run.by_key => {
                self.leave(&mut run);
                return self.keep(run);
            }
            "Tab" if self.extras => return,
            "Tab" => {
                self.leave(&mut run);
                return self.keep(run);
            }
            "Enter" if self.finds => {
                if let Some(at) = at {
                    self.pick(at, false);
                }
                return;
            }
            "ArrowRight" if sort == Some(Sort::Branch) && run.typed.is_empty() => return self.pick(at.unwrap_or(0), false),
            "ArrowLeft" | "Backspace" if self.has("tree") && run.typed.is_empty() => return self.up(),
            _ => {}
        }
        if self.finds && matches!(sent.key.as_str(), "ArrowLeft" | "ArrowRight" | "Home" | "End") && (self.columns < 2 || !run.typed.is_empty()) {
            return;
        }
        let off: Vec<bool> = self.stops.iter().map(|stop| stop.one.off).collect();
        let next = walk(&sent.key, at, &off, self.columns).or_else(|| {
            let letter = !self.finds && !sent.chord && one_letter(&sent.key);
            letter.then(|| heard(&mut run, &sent.key, (self.hands.now)())).and_then(|letters| jump(&self.texts, at, &letters))
        });
        if let Some(next) = next {
            run.loose = false;
            run.keyed = true;
            self.look_at(&mut run, next);
            self.keep(run);
            self.aim(next);
        } else {
            self.keep(run);
        }
    }

    fn shut_key(self: &Rc<Self>, sent: &Sent) {
        if self.frozen || sent.chord {
            return;
        }
        match sent.key.as_str() {
            "ArrowDown" => self.open_by_key(false),
            "ArrowUp" => self.open_by_key(true),
            "Backspace" | "Delete" if self.has("clear") => self.choose(""),
            key if one_letter(key) => {
                let mut run = self.run();
                let letters = heard(&mut run, key, (self.hands.now)());
                let texts: Vec<(String, bool)> = self.all.iter().map(|one| (one.path.last().unwrap_or(&one.text).clone(), one.off)).collect();
                let next = jump(&texts, self.all.iter().position(|one| one.value == self.now), &letters);
                if let Some(one) = next.and_then(|at| self.all.get(at)).filter(|_| !self.confirm) {
                    self.put(&mut run, &one.value);
                    run.said = one.text.clone();
                }
                self.keep(run);
            }
            _ => {}
        }
    }

    fn choose(self: &Rc<Self>, value: &str) {
        let mut run = self.run();
        self.put(&mut run, value);
        run.raw = None;
        run.was = None;
        run.left = (self.hands.now)();
        run.free = false;
        run.said = match self.all.iter().find(|one| one.value == value) {
            Some(one) => one.text.clone(),
            None => "Nothing chosen".into(),
        };
        self.keep(run);
    }

    fn undo(&self) {
        let run = self.run();
        if let Some(old) = run.old.clone() {
            self.keep(Run { old: None, raw: None, was: None, left: (self.hands.now)(), stamp: run.stamp.wrapping_add(1), said: "Undone".into(), ..run });
            tell(&self.change, &old);
            (self.hands.set)(old);
        }
        (self.hands.focus)(&self.id);
    }

    fn beside(&self, up: bool) -> Option<String> {
        let at = self.all.iter().position(|one| one.value == self.now);
        let next = match (at, up) {
            (None, _) => self.all.iter().find(|one| !one.off),
            (Some(at), false) => self.all.iter().skip(at + 1).find(|one| !one.off),
            (Some(at), true) => self.all[..at].iter().rev().find(|one| !one.off),
        };
        next.map(|one| one.value.clone())
    }

    fn typed(self: &Rc<Self>, text: &str) {
        let run = Run { open: true, typed: text.into(), at: None, loose: false, keyed: true, said: String::new(), ..self.run() };
        self.keep(run);
        if self.search.is_some() && text.trim().chars().count() >= self.least {
            let (desk, text) = (Rc::clone(self), text.to_string());
            (self.hands.after)(self.wait, Box::new(move || if desk.run().typed == text { tell(&desk.search, text.trim()) }));
        }
    }

    fn loosen(&self) {
        let run = self.run();
        if !run.loose || run.keyed {
            self.keep(Run { loose: true, keyed: false, ..run });
        }
    }

    fn hover(&self, at: usize) {
        let mut run = self.run();
        if run.loose && run.at != Some(at) {
            self.look_at(&mut run, at);
            self.keep(run);
        }
    }

    fn free(&self, free: bool) {
        let run = self.run();
        if run.free != free {
            self.keep(Run { free, ..run });
        }
    }

    fn rolled(self: &Rc<Self>, top: f64) {
        let run = self.run();
        let place = (top / 40.0).round().max(0.0) as usize;
        if let Some(one) = self.all.get(place).filter(|one| run.free && !one.off && one.value != self.now) {
            let mut run = run;
            self.put(&mut run, &one.value);
            self.keep(run);
        }
    }

    fn roll_key(self: &Rc<Self>, sent: &Sent) {
        if self.frozen || sent.chord {
            return;
        }
        let at = self.all.iter().position(|one| one.value == self.now);
        let off: Vec<bool> = self.all.iter().map(|one| one.off).collect();
        let texts: Vec<(String, bool)> = self.all.iter().map(|one| (one.text.clone(), one.off)).collect();
        let next = walk(&sent.key, at, &off, 1).or_else(|| {
            let mut run = self.run();
            let letters = one_letter(&sent.key).then(|| heard(&mut run, &sent.key, (self.hands.now)()))?;
            self.keep(run);
            jump(&texts, at, &letters)
        });
        let wraps = matches!((sent.key.as_str(), at, next), ("ArrowDown", Some(at), Some(next)) if next < at) || matches!((sent.key.as_str(), at, next), ("ArrowUp", Some(at), Some(next)) if next > at);
        if let Some(one) = next.filter(|_| !wraps).and_then(|next| self.all.get(next)) {
            self.choose(&one.value.clone());
        }
    }
}

struct View<'a, N> {
    p: &'a Selectbox<N>,
    run: &'a Run,
    desk: &'a Rc<Desk>,
    board: &'a Board,
    id: &'a str,
    now: &'a str,
    current: Option<&'a One>,
    block: &'static str,
    way: Option<&'static str>,
    bad: bool,
    says: bool,
}

fn draw(icon: impl ToString) -> Part {
    Part::Draw(icon.to_string())
}

fn sign(class: &str, icon: impl Into<Part>) -> Tag {
    tag("span").class(class).set("aria-hidden", "true").kid(icon)
}

fn meter(level: usize) -> Part {
    let one = |at: usize| format!("<rect x=\"{}\" width=\"7\" height=\"6\" rx=\"2\" fill=\"currentColor\" fill-opacity=\"{}\"/>", at * 9, if at < level { "1" } else { ".2" });
    Part::Draw(format!("<svg viewBox=\"0 0 43 6\" class=\"ot-sl-stripe\" aria-hidden=\"true\">{}</svg>", (0..5).map(one).collect::<String>()))
}

fn marked(text: &str, spots: &[usize]) -> Vec<Part> {
    if spots.is_empty() {
        return vec![text.into()];
    }
    parts(text, spots).into_iter().map(|(lit, part)| if lit { tag("mark").class("ot-sl-lit").kid(part).into() } else { part.into() }).collect()
}

impl<N> View<'_, N> {
    fn does(&self, act: impl Fn(&Rc<Desk>, Sent) + 'static) -> impl Fn(Sent) + 'static {
        let desk = Rc::clone(self.desk);
        move |sent| act(&desk, sent)
    }

    fn face(&self, one: &One) -> Option<Tag> {
        if let Some(image) = &one.image {
            return Some(tag("img").class("ot-sl-photo").set("src", image.clone()).set("alt", ""));
        }
        if let Some(dot) = one.dot.as_deref().and_then(paint) {
            return Some(sign("ot-sl-dot", dot));
        }
        match &one.icon {
            Some(Visual::Text(text)) => Some(sign("ot-sl-face ot-sl-bare", text.as_str())),
            Some(icon) => Some(sign("ot-sl-face", icon.clone())),
            None if self.p.sort() == "account" => Some(sign("ot-sl-face", initials(&one.text)).set("data-hue", (hash(&one.text) % 5).to_string())),
            None => None,
        }
    }

    fn lead(&self) -> Option<Tag> {
        if let Some(icon) = &self.p.icon {
            return Some(sign("ot-sl-lead", icon.clone()).mark("data-bare", matches!(icon, Visual::Text(_))));
        }
        let one = self.current?;
        if let Some(image) = &one.image {
            return Some(sign("ot-sl-lead", tag("img").set("src", image.clone()).set("alt", "")));
        }
        if let Some(dot) = one.dot.as_deref().and_then(paint) {
            return Some(sign("ot-sl-dot", dot));
        }
        if self.p.sort() == "account" && one.icon.is_none() {
            return Some(sign("ot-sl-face", initials(&one.text)).set("data-hue", (hash(&one.text) % 5).to_string()));
        }
        one.icon.as_ref().map(|icon| sign("ot-sl-lead", icon.clone()).mark("data-bare", matches!(icon, Visual::Text(_))))
    }

    fn tone(&self) -> &'static crate::Tone {
        self.p.look.tone_or(Color::Primary)
    }

    fn inside(&self) -> Tag {
        let empty = self.current.is_none();
        let wait = self.p.placeholder.clone().unwrap_or_else(|| "Choose…".into());
        let now = tag("span").class("ot-sl-now").key(format!("now {}", self.now)).mark("data-fresh", self.run.stamp > 0);
        if self.way == Some("card") {
            let one = self.current.cloned().unwrap_or_else(|| One { text: wait, icon: Some(icons::plus().into()), ..One::default() });
            return now.kids(self.face(&one)).kid(
                tag("span").class("ot-sl-body").kid(tag("span").class("ot-sl-text").kid(one.path.last().unwrap_or(&one.text).as_str())).kids(one.hint.as_ref().map(|hint| tag("span").class("ot-sl-hint").kid(hint.as_str()))),
            );
        }
        let now = now.kids(self.lead());
        if self.way == Some("icon") {
            return now.kids((self.p.icon.is_none() && empty).then(|| sign("ot-sl-lead", draw(icons::chevrons_up_down()))));
        }
        let mut value = tag("span").class("ot-sl-value");
        match self.current {
            Some(one) if one.path.len() > 1 => {
                let deep = one.path.len() - 1;
                for name in &one.path[..deep] {
                    value = value.kid(tag("span").class("ot-sl-quiet").kid(format!("{name} › ")));
                }
                value = value.kid(one.path[deep].as_str());
            }
            Some(one) => value = value.kid(one.text.as_str()),
            None if self.way == Some("chip") && self.p.label.is_some() && self.p.placeholder.is_none() => return now.kids(self.p.label.as_deref()),
            None => value = value.kid(wait),
        }
        let name = self.p.label.as_ref().filter(|_| self.way == Some("chip") && !self.p.look.has("hide_label")).map(|label| tag("span").class("ot-sl-quiet").kid(format!("{label}:")));
        now.kids(name).kid(value)
    }

    fn trigger(&self) -> Tag {
        let p = self.p;
        let (id, frozen) = (self.id, p.frozen());
        let name = p.field().name_place();
        let up = self.current.is_some() || self.run.open;
        let labelled = p.label.is_some() && (self.way != Some("chip") || p.look.has("hide_label"));
        let mut button = tag("button")
            .class(crate::tw("ot-sl-btn", p.input_class.as_deref()))
            .set("id", id)
            .set("type", "button")
            .set("aria-haspopup", if self.desk.finds { "dialog" } else { "listbox" })
            .set("aria-expanded", self.run.open.to_string())
            .maybe("popovertarget", (!frozen).then(|| format!("{id}-pop")))
            .maybe("aria-controls", (!frozen).then(|| format!("{id}-pop")))
            .maybe("aria-labelledby", labelled.then(|| format!("{id}-label {id}")))
            .maybe("aria-describedby", self.says.then(|| format!("{id}-hint")))
            .mark("aria-invalid", self.bad)
            .mark("aria-required", p.look.has("required"))
            .mark("aria-busy", waits(p.loading, &p.look) == Some(true))
            .mark("aria-disabled", frozen && !p.off())
            .mark("data-hush", name.is_some() && !up)
            .set("data-empty", self.current.is_none().to_string())
            .flag("disabled", p.off())
            .flag("autofocus", p.look.has("autofocus"))
            .on("keydown", self.does(|desk, sent| desk.shut_key(&sent)))
            .kid(self.inside());
        if self.way == Some("icon") {
            button = button.kid(tag("span").class("sr-only").kid(self.current.map_or_else(|| "Choose".to_string(), |one| one.text.clone())));
        }
        button.lead = true;
        button
    }

    fn tool(&self, class: &str, name: &str, icon: impl ToString, act: impl Fn(&Rc<Desk>, Sent) + 'static) -> Tag {
        tag("button").key(format!("tool {name}")).class(cx(&["ot-sl-tool", class])).set("type", "button").set("aria-label", name).set("title", name).on("click", self.does(act)).kid(draw(icon))
    }

    fn line(&self) -> Tag {
        let p = self.p;
        let field = p.field();
        let base = match self.way {
            None => crate::tw(&field.room_class(), Some("ot-sl-box")),
            Some("button") => cx(&["ot-sl-box [anchor-name:--ot]", &p.look.variant_or(Variant::Outline).paint(p.look.tone())]),
            Some("inline") => cx(&["ot-sl-box [anchor-name:--ot]", self.tone().text]),
            Some("chip") if self.current.is_some() && p.look.color.is_some() => cx(&["ot-sl-box [anchor-name:--ot]", self.tone().soft]),
            Some(_) => "ot-sl-box [anchor-name:--ot]".into(),
        };
        let class = if self.way.is_some() { crate::tw(&cx(&[&base, p.look.radius.map_or("", crate::Radius::class)]), p.box_class.as_deref()) } else { base };
        let tone = match (self.bad, p.good.is_some() && !self.now.is_empty(), p.warn.is_some()) {
            (true, ..) => "",
            (_, true, _) => EDGES[0],
            (_, _, true) => EDGES[1],
            _ => "",
        };
        let class = crate::tw(&class, Some(tone));
        let class = if p.look.has("terminal") { cx(&[&class, TERMINAL]) } else { class };
        let up = self.current.is_some() || self.run.open || !self.shows().is_empty();
        let name = field.name_place().zip(p.label.as_ref()).map(|(place, text)| {
            tag("label")
                .class(field.name_class())
                .set("id", format!("{}-label", self.id))
                .set("for", self.id)
                .set("data-name", place)
                .mark("data-up", up)
                .kid(text.as_str())
                .kids(p.look.has("required").then(|| tag("span").class("text-red-500").set("aria-hidden", "true").kid("*")))
        });
        let mut well = tag("span").class("ot-sl-well");
        if matches!(field.name_place(), Some("float" | "inset")) {
            well = well.set("data-tall", "true");
        }
        let trigger = if self.desk.pen.is_some() { self.entry() } else { self.trigger() };
        let lead = self.slot();
        let trigger = if matches!(field.name_place(), Some("float" | "inset")) { pad(trigger) } else { trigger };
        let busy = waits(p.loading, &p.look).map(|on| {
            tag("span")
                .class("flex shrink-0 items-center text-stone-500 dark:text-stone-400")
                .flag("hidden", !on)
                .kid(tag("span").class(crate::kit::button::SPINNER).set("aria-hidden", "true"))
                .kid(tag("span").class("sr-only").set("role", "status").kid(if on { "Loading…" } else { "" }))
        });
        let live = !p.frozen();
        let undo = self.run.old.as_ref().filter(|_| live).map(|_| {
            tag("button")
                .key(format!("undo {}", self.run.stamp))
                .class("ot-sl-tool ot-sl-undo")
                .set("type", "button")
                .on("click", self.does(|desk, _| desk.undo()))
                .kid(Part::Draw("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>".into()))
                .kid("Undo")
        });
        let clear = (live && p.look.has("clear") && !self.shows().is_empty()).then(|| {
            self.tool("", "Clear", icons::x(), |desk, _| {
                desk.choose("");
                (desk.hands.focus)(&desk.id);
            })
        });
        let reset = p.default.as_ref().filter(|first| live && p.look.has("reset") && **first != self.now).map(|_| {
            self.tool("", "Back to default", icons::rotate_ccw(), |desk, _| {
                let first = desk.default.clone().unwrap_or_default();
                desk.choose(&first);
                (desk.hands.focus)(&desk.id);
            })
        });
        let locked = p.look.has("lock") || p.lock.is_some();
        let end = if locked {
            Some(sign("ot-sl-chev", draw(icons::lock())))
        } else if self.desk.pen.is_some() {
            self.turner()
        } else {
            (self.way != Some("icon") && !p.look.has("readonly")).then(|| sign("ot-sl-chev", draw(if self.way == Some("card") || p.sort() == "account" { icons::chevrons_up_down() } else { icons::chevron_down() })))
        };
        let layers = field.layers().into_iter().map(|bit| tag("span").class(bit.class).set("aria-hidden", "true"));
        let unit = |text: &Option<String>| text.as_ref().map(|text| tag("span").class("ot-sl-unit").kid(text.as_str()));
        let bare = self.way.is_some();
        let body = tag(self.block)
            .class(class)
            .maybe("data-entry", field.marks())
            .maybe("data-as", self.way.map(str::to_string))
            .set("data-filled", self.current.is_some().to_string())
            .mark("data-bad", self.bad);
        let body = body.kids((!bare).then(|| tag("span").class(cx(&["ot-sl-halo", self.tone().text])).set("aria-hidden", "true"))).kids(unit(&p.prefix)).kids(lead);
        let body = match name {
            Some(name) => body.kid(well.kid(name).kid(trigger)),
            None => body.kid(trigger),
        };
        let body = body.kids(unit(&p.suffix)).kids(busy).kids(undo).kids(reset).kids(clear).kids(end).kids(layers);
        let step = |up: bool, name: &str, icon: String| {
            let next = self.desk.beside(up);
            tag("button").class("ot-sl-step").set("type", "button").set("aria-label", name).flag("disabled", next.is_none() || !live).on("click", self.does(move |desk, _| if let Some(next) = desk.beside(up) { desk.choose(&next) })).kid(draw(icon))
        };
        let steps = p.look.has("steps");
        tag(self.block)
            .class("ot-sl-line")
            .kids(steps.then(|| step(true, "Previous option", icons::chevron_left().to_string())))
            .kid(body)
            .kids(steps.then(|| step(false, "Next option", icons::chevron_right().to_string())))
    }

    fn row(&self, at: usize) -> Tag {
        let p = self.p;
        let stop = &self.board.stops[at];
        let one = &*stop.one;
        let active = self.desk.at(self.run) == Some(at);
        let picked = stop.sort == Sort::Row && one.value == self.now;
        let asks = p.confirm.is_some() && !picked && p.risky.as_ref().map_or(true, |list| wants(Some(list), one).is_some());
        let closes = matches!(stop.sort, Sort::Row | Sort::Make) && !one.off && !asks;
        let typing = !self.run.typed.trim().is_empty();
        let text = one.path.last().filter(|_| stop.sort == Sort::Row).unwrap_or(&one.text);
        let trail = (typing && one.path.len() > 1).then(|| one.path[..one.path.len() - 1].join(" › "));
        let hint = one.why.clone().filter(|_| one.off).or(trail).or_else(|| one.hint.clone());
        let two = hint.is_some() || one.image.is_some();
        let spots = if one.path.len() > 1 { lit(text, &self.run.typed) } else { stop.spots.clone() };
        let class = crate::tw("ot-sl-row", p.option_class.as_deref());
        let mut row = tag("button")
            .key(stop.key.clone())
            .class(class)
            .set("type", "button")
            .set("id", self.desk.row(at))
            .set("role", "option")
            .set("tabindex", "-1")
            .set("aria-selected", picked.to_string())
            .set("data-value", one.value.clone())
            .mark("data-at", active)
            .mark("data-two", two)
            .mark("aria-disabled", one.off)
            .maybe("aria-posinset", self.board.most.and(stop.place).map(|place| place.to_string()))
            .maybe("aria-setsize", self.board.most.map(|_| self.board.total.to_string()))
            .maybe("popovertarget", closes.then(|| format!("{}-pop", self.id)))
            .maybe("popovertargetaction", closes.then(|| "hide".into()))
            .maybe("title", (p.list_name() == "swatches").then(|| one.text.clone()))
            .flag("autofocus", active && !self.desk.finds)
            .on("click", self.does(move |desk, _| desk.pick(at, true)));
        if p.trying.is_some() || p.about.is_some() {
            row = row.on("mouseenter", self.does(move |desk, _| desk.hover(at)));
            if !self.run.loose || self.run.keyed {
                row = row.on(
                    "mousemove",
                    self.does(move |desk, _| {
                        desk.loosen();
                        desk.hover(at);
                    }),
                );
            }
        }
        if stop.sort == Sort::Make {
            return row.kid(sign("ot-sl-face", draw(icons::plus()))).kid(tag("span").class("ot-sl-body").kid(tag("span").class("ot-sl-text").kid("Create “").kid(tag("b").kid(text.as_str())).kid("”")));
        }
        let first = p.default.as_deref() == Some(one.value.as_str()) && stop.sort == Sort::Row;
        let badge = one.badge.clone().or_else(|| first.then(|| "Default".into()));
        let top = tag("span")
            .class("ot-sl-top")
            .kid(tag("span").class("ot-sl-text").kids(marked(text, &spots)))
            .kids(badge.map(|badge| tag("span").class(cx(&["ot-sl-badge", self.tone().text])).kid(badge)));
        row.kids(picked.then(|| sign(&cx(&["ot-sl-soft", self.tone().text]), "")))
            .kids(self.face(one))
            .kid(tag("span").class("ot-sl-body").kid(top).kids(hint.map(|hint| tag("span").class("ot-sl-hint").kid(hint))))
            .kids((!one.meters.is_empty()).then(|| {
                tag("span").class("ot-sl-meters").kids(one.meters.iter().map(|(name, level)| {
                    tag("span").class("ot-sl-meter").kid(name.as_str()).kid(tag("span").class(self.tone().text).kid(meter(*level)).kid(tag("span").class("sr-only").kid(format!("{level} of 5"))))
                }))
            }))
            .kids(one.detail.as_ref().map(|detail| tag("span").class("ot-sl-detail").kid(detail.as_str())))
            .kids((stop.sort == Sort::Branch).then(|| tag("span").class("ot-sl-detail").kid(stop.leaves.to_string())))
            .kid(if stop.sort == Sort::Branch { sign("ot-sl-next", draw(icons::chevron_right())) } else { sign(&cx(&["ot-sl-check", self.tone().text]), draw(icons::check().stroke_width(2.5))) })
    }

    fn section(&self, at: usize, section: &Section) -> Vec<Tag> {
        let rows = (section.from..section.to).map(|at| self.row(at));
        let list = |rows: Vec<Tag>| tag(self.block).class("ot-sl-rows").set("role", "presentation").maybe("data-cols", (self.desk.columns > 1).then(|| self.desk.columns.to_string())).kids(rows);
        let Some(name) = &section.name else {
            return if self.desk.columns > 1 { vec![list(rows.collect()).key(format!("rows {at}"))] } else { rows.collect() };
        };
        let head = format!("{}-list-g{at}", self.id);
        let words = [tag("span").class("ot-sl-headtext").kid(name.as_str()), tag("span").class("ot-sl-tally").set("aria-hidden", "true").kid(section.count.to_string())];
        let top = match section.head {
            Some(place) => tag("button")
                .set("type", "button")
                .set("tabindex", "-1")
                .set("aria-expanded", (!section.shut).to_string())
                .mark("data-at", self.desk.at(self.run) == Some(place))
                .on("click", self.does(move |desk, _| desk.pick(place, false)))
                .kids(words)
                .kid(sign("ot-sl-turn", draw(icons::chevron_down()))),
            None => tag(self.block).set("role", "presentation").kids(words),
        };
        let top = top.class("ot-sl-head").set("id", section.head.map_or_else(|| head.clone(), |place| self.desk.row(place)));
        let named = section.head.map_or(head, |place| self.desk.row(place));
        vec![tag(self.block).key(format!("group {name}")).class("ot-sl-group").set("role", "group").set("aria-labelledby", named).kid(top).kid(list(rows.collect()))]
    }

    fn list(&self) -> Tag {
        let p = self.p;
        let busy = waits(p.loading, &p.look) == Some(true);
        let deep = self.run.path.clone().unwrap_or_default();
        let way = (p.look.has("tree") && (self.run.back || deep.len() != self.desk.home().len())).then_some(if self.run.back { "up" } else { "deep" });
        let named = |tag: Tag| match &p.label {
            Some(_) => tag.set("aria-labelledby", format!("{}-label", self.id)),
            None => tag.set("aria-label", p.placeholder.clone().unwrap_or_else(|| "Options".into())),
        };
        let waiting = p.stalled(self.board);
        let sections: Vec<Tag> = if waiting || p.broke().is_some() { Vec::new() } else { self.board.sections.iter().enumerate().flat_map(|(at, section)| self.section(at, section)).collect() };
        let inner = named(tag(self.block).key(format!("level {}", deep.join("/"))).class("ot-sl-level").set("id", format!("{}-list", self.id)).set("role", "listbox"))
            .maybe("data-way", way.map(str::to_string))
            .kids(sections);
        let bones = waiting.then(|| tag(self.block).set("aria-hidden", "true").kids((0..5).map(|_| tag(self.block).class("ot-sl-bone"))));
        let said = |text: String| tag(self.block).class("ot-sl-none").set("role", "status").kid(text);
        let none = if waiting {
            Some(tag("span").class("sr-only").set("role", "status").kid("Loading…"))
        } else if let Some(failed) = p.broke() {
            let retry = p.retry.clone();
            let again = retry.map(|retry| self.extra("ot-sl-near").set("type", "button").on("click", self.does(move |desk, _| {
                retry(desk.run().typed);
                desk.refocus();
            })).kid("Try again"));
            Some(tag(self.block).class("ot-sl-none").set("role", "alert").kid(failed).kids(again))
        } else if self.board.early > 0 {
            Some(said(format!("Type {} letters to search", self.board.early)))
        } else if self.board.stops.is_empty() {
            let near = self.board.near.clone().map(|near| {
                let word = near.clone();
                self.extra("ot-sl-near").set("type", "button").on("click", self.does(move |desk, _| {
                    desk.fill(&word);
                    desk.refocus();
                })).kid(format!("Did you mean {near}?"))
            });
            Some(tag(self.block).class("ot-sl-none").kid(tag("span").set("role", "status").kid(p.empty.clone().unwrap_or_else(|| "No options".into()))).kids(near))
        } else {
            None
        };
        let capped = self.board.most.filter(|_| self.board.total > self.board.shown && self.board.shown > 0);
        let note = capped.map(|_| tag(self.block).class("ot-sl-note").set("role", "status").kid(format!("Showing {} of {}. Type more to narrow the list.", self.board.shown, self.board.total)));
        let more = p.more.clone().filter(|_| !waiting && p.broke().is_none() && !self.board.stops.is_empty()).map(|more| {
            self.extra("ot-sl-more").set("type", "button").flag("disabled", busy).on("click", self.does(move |desk, _| {
                more(desk.run().typed);
                desk.refocus();
            })).kid(if busy { "Loading…" } else { "Load more" })
        });
        let mut scroll = tag(self.block)
            .class("ot-sl-scroll")
            .set("data-list", p.list_name())
            .mark("data-loose", self.run.loose)
            .mark("data-hold", self.run.keyed && !self.desk.finds)
            .mark("data-snap", self.desk.finds && !self.run.loose && self.desk.columns < 2)
            .mark("data-stuck", p.look.has("sticky"));
        if !self.run.loose || self.run.keyed {
            for kind in ["mousemove", "wheel", "touchstart"] {
                scroll = scroll.on(kind, self.does(|desk, _| desk.loosen()));
            }
        }
        scroll.kid(sign("ot-sl-glide", "")).kid(inner).kids(bones).kids(none).kids(note).kids(more)
    }

    fn extra(&self, class: &'static str) -> Tag {
        let last = class == "ot-sl-action" || self.p.action.is_none();
        tag("button").class(class).on("keydown", self.does(move |desk, sent| desk.extra_key(&sent, last)))
    }

    fn level(&self) -> Option<usize> {
        let (p, stops) = (self.p, &self.board.stops);
        let short = p.place.as_deref() == Some("over") && p.list_name() == "rows" && p.broke().is_none() && !self.desk.finds && (1..8).contains(&stops.len());
        let bare = p.tall.is_none() && p.about.is_none() && p.meters.is_none() && self.board.sections.iter().all(|section| section.name.is_none());
        let single = |stop: &Stop| stop.sort == Sort::Row && stop.one.hint.is_none() && stop.one.why.is_none() && stop.one.image.is_none();
        (short && bare && stops.iter().all(single)).then(|| stops.iter().position(|stop| stop.one.value == self.now).unwrap_or(0))
    }

    fn panel(&self) -> Tag {
        let p = self.p;
        let id = self.id;
        let title = p.label.clone().or_else(|| p.placeholder.clone()).unwrap_or_else(|| "Options".into());
        let active = self.desk.at(self.run);
        let apart = self.desk.pen.is_some();
        let find = (self.desk.finds && !apart).then(|| {
            tag(self.block)
                .class("ot-sl-find")
                .kid(draw(icons::search()))
                .kid(
                    tag("input")
                        .class("ot-sl-ask")
                        .set("id", format!("{id}-search"))
                        .set("type", "text")
                        .set("role", "combobox")
                        .set("form", "")
                        .set("value", self.run.typed.clone())
                        .set("autocomplete", "off")
                        .set("spellcheck", "false")
                        .set("placeholder", p.find_text.clone().unwrap_or_else(|| "Search…".into()))
                        .set("aria-label", "Search the options")
                        .set("aria-autocomplete", "list")
                        .set("aria-expanded", "true")
                        .set("aria-controls", format!("{id}-list"))
                        .maybe("aria-activedescendant", active.filter(|_| !self.board.stops.is_empty() && p.broke().is_none() && !p.stalled(self.board)).map(|at| self.desk.row(at)))
                        .flag("autofocus", true)
                        .on("input", self.does(|desk, sent| desk.typed(&sent.value))),
                )
                .kids(((p.look.has("count") || !self.run.typed.trim().is_empty()) && p.broke().is_none() && !p.stalled(self.board) && self.board.early == 0).then(|| {
                    let count = if self.run.typed.trim().is_empty() { self.desk.all.len() } else { self.board.total };
                    tag("span").class("ot-sl-num").set("role", "status").kid(if count == 1 { "1 result".into() } else { format!("{count} results") })
                }))
        });
        let count = (p.look.has("count") && find.is_none()).then(|| tag(self.block).class("ot-sl-foot").kid(format!("{} options", self.desk.all.len())));
        let path = self.run.path.clone().unwrap_or_default();
        let back = path.split_last().filter(|_| p.look.has("tree") && self.run.typed.is_empty()).map(|(last, before)| {
            tag("button")
                .key("back")
                .class("ot-sl-back")
                .set("type", "button")
                .set("aria-label", format!("Back from {last}"))
                .on("click", self.does(|desk, _| desk.up()))
                .kid(draw(icons::chevron_left()))
                .kids((!before.is_empty()).then(|| tag("span").class("ot-sl-quiet").kid(format!("{} ›", before.join(" › ")))))
                .kid(last.as_str())
        });
        let about = p.about.as_ref().map(|_| {
            let one = active.and_then(|at| self.board.stops.get(at)).map(|stop| Rc::clone(&stop.one));
            tag(self.block).class("ot-sl-about").set("role", "note").kids(one.map(|one| {
                tag(self.block)
                    .key(format!("about {}", one.value))
                    .class("ot-sl-abouttext")
                    .kids(one.image.as_ref().map(|image| tag("img").set("src", image.clone()).set("alt", "")))
                    .kid(tag("b").kid(one.text.as_str()))
                    .kids(one.about.as_ref().map(|text| tag("span").kid(text.as_str())))
            }))
        });
        let ask = self.run.asks.as_ref().zip(p.confirm.as_ref()).map(|(value, words)| {
            let name = self.desk.all.iter().find(|one| one.value == *value).map_or(value.as_str(), |one| one.text.as_str());
            let button = |class: &str, text: &str, yes: bool| tag("button").class(class).set("type", "button").on("click", self.does(move |desk, _| desk.answer(yes))).kid(text);
            tag(self.block)
                .key("ask")
                .class("ot-sl-confirm")
                .set("role", "alertdialog")
                .set("aria-label", format!("Pick {name}?"))
                .set("aria-describedby", format!("{id}-words"))
                .kid(tag("span").set("id", format!("{id}-words")).kid(tag("b").kid(format!("{name}? "))).kid(words.as_str()))
                .kid(tag(self.block).class("ot-sl-answers").kid(button("ot-sl-no", "Cancel", false)).kid(button("ot-sl-yes", "Yes, change", true).set("id", format!("{id}-yes"))))
        });
        let act = p.action.as_ref().map(|action| {
            let act = p.act.clone();
            self.extra("ot-sl-action")
                .set("type", "button")
                .set("popovertarget", format!("{id}-pop"))
                .set("popovertargetaction", "hide")
                .on("click", self.does(move |desk, _| {
                    let mut run = desk.run();
                    if run.by_key {
                        desk.leave(&mut run);
                        desk.keep(run);
                    }
                    tell(&act, &desk.now);
                }))
                .kid(draw(icons::plus()))
                .kid(action.as_str())
        });
        let rainbow = ["holo", "aurora", "orbit", "beam"].iter().any(|word| p.look.has(word));
        let mut pop = tag(self.block)
            .class(crate::tw("ot-sl-pop", p.panel_class.as_deref()))
            .set("id", format!("{id}-pop"))
            .maybe("popover", (!self.run.by_key).then(|| if self.run.shut { "manual".into() } else { "auto".into() }))
            .maybe("data-open", self.run.by_key.then(|| "key".into()))
            .set("data-place", p.place.clone().unwrap_or_else(|| "bottom".into()))
            .maybe("data-line", self.level().map(|at| at.to_string()))
            .set("data-animate", p.animate.clone().unwrap_or_else(|| "pop".into()))
            .mark("data-sheet", p.look.has("sheet"))
            .mark("data-sticky", p.look.has("sticky"))
            .mark("data-about", p.about.is_some())
            .mark("data-glass", p.look.variant == Some(Variant::Glass) || p.look.has("crystal"))
            .maybe("data-skin", rainbow.then(|| "rainbow".into()))
            .on("toggle", self.does(|desk, _| if desk.pen.is_none() { desk.toggled() }))
            .on("keydown", self.does(|desk, sent| if desk.pen.is_none() { desk.key(&sent) }));
        if self.desk.finds && !apart {
            pop = pop.set("role", "dialog").set("aria-label", title.clone());
        }
        let grab = p.look.has("sheet").then(|| {
            tag("button").class("ot-sl-grab").set("type", "button").set("aria-label", "Close").on("click", self.does(|desk, _| {
                let mut run = desk.run();
                desk.leave(&mut run);
                desk.keep(run);
            }))
        });
        let samples = tag("span").class(cx(&["ot-sl-sample", PARTS, if apart { combo::PARTS } else { "" }, self.tone().text, self.tone().soft, ERROR, MESSAGE, GOOD, WARN, EDGES[0], EDGES[1]])).flag("hidden", true).set("aria-hidden", "true");
        let veil = (self.run.by_key && !apart).then(|| tag("span").key("veil").class("ot-sl-veil").set("aria-hidden", "true").on("pointerdown", self.does(|desk, _| {
            let mut run = desk.run();
            desk.leave(&mut run);
            desk.keep(run);
        })));
        let pop = pop
            .kids(grab)
            .kids(p.look.has("sheet").then(|| tag(self.block).class("ot-sl-title").set("aria-hidden", "true").kid(title)))
            .kids(find)
            .kids(self.tabs())
            .kids(back)
            .kid(tag(self.block).class("ot-sl-main").kid(self.list()).kids(about))
            .kids(ask)
            .kids(count)
            .kids(p.foot.as_ref().map(|foot| tag(self.block).class("ot-sl-foot").kid(foot.as_str())))
            .kids(act)
            .kids(self.legend())
            .kid(samples);
        tag("span").class("contents").kids(veil).kid(pop)
    }

    fn segments(&self, all: &[Rc<One>]) -> Tag {
        let p = self.p;
        let picked = all.iter().position(|one| one.value == self.now);
        let rows = all.iter().enumerate().map(|(at, one)| {
            let value = one.value.clone();
            tag("button")
                .class("ot-sl-seg")
                .set("type", "button")
                .set("id", format!("{}-seg-{at}", self.id))
                .set("role", "radio")
                .set("aria-checked", (picked == Some(at)).to_string())
                .set("tabindex", if picked.unwrap_or(0) == at { "0" } else { "-1" })
                .flag("disabled", one.off || p.frozen())
                .on("click", self.does(move |desk, _| desk.choose(&value)))
                .kids(one.dot.as_deref().and_then(paint).or_else(|| one.icon.clone()).map(|icon| sign("inline-flex", icon)))
                .kid(one.text.as_str())
        });
        let mut group = tag(self.block).class("ot-sl-segs").set("role", "radiogroup");
        group = match &p.label {
            Some(_) => group.set("aria-labelledby", format!("{}-label", self.id)),
            None => group.set("aria-label", "Options"),
        };
        group
            .on("keydown", self.does(move |desk, sent| {
                let key = match sent.key.as_str() {
                    "ArrowRight" => "ArrowDown",
                    "ArrowLeft" => "ArrowUp",
                    key => key,
                };
                let off: Vec<bool> = desk.all.iter().map(|one| one.off).collect();
                if let Some(next) = walk(key, picked, &off, 1).filter(|_| !desk.frozen) {
                    desk.choose(&desk.all[next].value);
                    (desk.hands.focus)(&format!("{}-seg-{next}", desk.id));
                }
            }))
            .kids(picked.map(|_| sign("ot-sl-thumb", "")))
            .kids(rows)
    }

    fn wheel(&self, all: &[Rc<One>]) -> Tag {
        let p = self.p;
        let picked = all.iter().position(|one| one.value == self.now);
        let rows = all.iter().enumerate().map(|(at, one)| {
            let value = one.value.clone();
            let off = one.off;
            tag("button")
                .class("ot-sl-spoke")
                .set("type", "button")
                .set("id", format!("{}-list-{at}", self.id))
                .set("role", "option")
                .set("tabindex", "-1")
                .set("aria-selected", (picked == Some(at)).to_string())
                .mark("aria-disabled", off)
                .set("data-value", one.value.clone())
                .on("click", self.does(move |desk, _| if !off && !desk.frozen { desk.choose(&value) }))
                .kids(one.dot.as_deref().and_then(paint).or_else(|| one.icon.clone()).map(|icon| sign("ot-sl-lead", icon)))
                .kid(one.text.as_str())
        });
        let mut wheel = tag(self.block)
            .class("ot-sl-wheel")
            .set("id", self.id)
            .set("role", "listbox")
            .set("tabindex", if p.off() { "-1" } else { "0" })
            .mark("data-free", self.run.free)
            .maybe("aria-activedescendant", picked.map(|at| format!("{}-list-{at}", self.id)))
            .maybe("aria-describedby", self.says.then(|| format!("{}-hint", self.id)))
            .mark("aria-invalid", self.bad);
        wheel = match &p.label {
            Some(_) => wheel.set("aria-labelledby", format!("{}-label", self.id)),
            None => wheel.set("aria-label", "Options"),
        };
        if !p.frozen() {
            for kind in ["wheel", "touchstart", "pointerdown"] {
                wheel = wheel.on(kind, self.does(|desk, _| desk.free(true)));
            }
        }
        tag(self.block).class(cx(&["ot-sl-drum", self.tone().text])).kid(wheel.on("scrollend", self.does(|desk, sent| desk.rolled(sent.top))).on("keydown", self.does(|desk, sent| desk.roll_key(&sent))).kids(rows))
    }
}

fn pad(mut trigger: Tag) -> Tag {
    for (name, value) in &mut trigger.attrs {
        if let ("class", Val::Text(class)) = (*name, value) {
            class.push_str(" pt-4");
        }
    }
    trigger
}

#[macro_export]
macro_rules! selectbox {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __chosen: State<::std::string::String> = $b;
        $crate::__selectbox!($p __chosen [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __chosen: State<::std::string::String> = state($p.value.take().or_else(|| $p.default.clone()).unwrap_or_default());
        $crate::__selectbox!($p __chosen [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start selectbox Selectbox; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start selectbox Selectbox; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sl_plant {
    () => {
        fn __plant(__part: $crate::kit::choose::Part, __extra: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __tag = match __part {
                $crate::kit::choose::Part::Word(__word) => return Node::from(__word),
                $crate::kit::choose::Part::Draw(__svg) => return markup(__svg),
                $crate::kit::choose::Part::Tag(__tag) => *__tag,
            };
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::new();
            for (__name, __value) in __tag.attrs {
                __attrs.push(match __value {
                    $crate::kit::choose::Val::Text(__text) => ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__text) },
                    $crate::kit::choose::Val::Flag(__on) => ::otttter::Attr { name: __name, value: ::otttter::Value::Bool(__on) },
                });
            }
            for (__name, __act) in __tag.on {
                __attrs.push(::otttter::Attr {
                    name: __name,
                    value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __act($crate::kit::choose::Sent { chord: __e.ctrl || __e.meta || __e.alt, key: __e.key, value: __e.value, top: __e.scroll_top })
                    })),
                });
            }
            let __mine = if __tag.lead { ::std::mem::take(__extra) } else { ::std::vec::Vec::new() };
            let __kids: ::std::vec::Vec<Node> = __tag.kids.into_iter().map(|__kid| __plant(__kid, __extra)).collect();
            let __node = Node::element(__tag.name, __attrs, __kids);
            let __node = if __mine.is_empty() { __node } else { $crate::__pk_merge!(__node, __mine) };
            match __tag.key {
                ::core::option::Option::Some(__key) => keyed(__key, __node),
                ::core::option::Option::None => __node,
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __selectbox {
    ($p:ident $chosen:ident [$($a:tt)*]) => {{
        $crate::__sl_plant!();
        fn __draw(
            __p: $crate::kit::Selectbox<Node>, __chosen: State<::std::string::String>, mut __extra: ::std::vec::Vec<::otttter::Attr>,
            __changes: ::std::vec::Vec<(&'static str, ::otttter::EventHandler)>,
        ) -> Node {
            let __uid = uid();
            let __run: State<$crate::kit::choose::Run> = state($crate::kit::choose::Run::default());
            let __hands = $crate::kit::choose::Hands {
                read: ::std::rc::Rc::new(move || __run.get()),
                write: ::std::rc::Rc::new(move |__new| __run.set(__new)),
                set: ::std::rc::Rc::new(move |__new: ::std::string::String| {
                    __chosen.set(__new.clone());
                    $crate::__pk_fire!(__changes, __new);
                }),
                focus: page::focus,
                after: |__wait, __then| {
                    timer::after(__wait, __then);
                },
                now: time::now,
            };
            let __now: ::std::string::String = __chosen.get();
            let __part = $crate::kit::entry::stage(|| __p.draw(&__uid, &__now, __hands));
            $crate::kit::entry::stage(|| __plant(__part, &mut __extra))
        }
        let (__attrs, __changes) = $crate::__pk_split!([$($a)*], ["change"]);
        __draw($p, $chosen, __attrs, __changes)
    }};
}
