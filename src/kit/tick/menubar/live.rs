use crate::kit::menu::plan::fold;
use crate::kit::menu::{Chord, Stroke};

const REST: f64 = 90.0;
const PHONE: f64 = 328.0;
const SIGNS: [(&str, &str, bool); 14] = [
    ("⌘", "mod", false),
    ("⇧", "shift", false),
    ("⌥", "alt", false),
    ("⌃", "ctrl", false),
    ("mod", "mod", true),
    ("control", "ctrl", true),
    ("ctrl", "ctrl", true),
    ("command", "cmd", true),
    ("cmd", "cmd", true),
    ("meta", "cmd", true),
    ("option", "alt", true),
    ("alt", "alt", true),
    ("shift", "shift", true),
    ("win", "cmd", true),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarSpot {
    pub panel: String,
    pub trigger: String,
    pub word: String,
    pub letter: Option<char>,
    pub off: bool,
    pub bound: bool,
    pub plain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarWay {
    To(usize),
    Out,
    Leave,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seat {
    pub deep: bool,
    pub opens: bool,
    pub first: bool,
    pub last: bool,
}

#[derive(Debug, Default)]
pub struct Rail {
    pub spots: Vec<BarSpot>,
    pub mirrored: bool,
}

pub fn entered(before: (usize, f64), at: usize, now: f64) -> bool {
    before.0 != at || now - before.1 > REST
}

impl Rail {
    pub fn near(&self, at: usize) -> usize {
        match self.spots.get(at) {
            Some(spot) if !spot.off => at,
            _ => self.first().unwrap_or(0),
        }
    }

    pub fn first(&self) -> Option<usize> {
        self.spots.iter().position(|spot| !spot.off)
    }

    pub fn last(&self) -> Option<usize> {
        self.spots.iter().rposition(|spot| !spot.off)
    }

    pub fn step(&self, at: usize, on: bool) -> Option<usize> {
        let count = self.spots.len();
        (1..=count).map(|by| if on { (at + by) % count } else { (at + count * 2 - by) % count }).find(|to| !self.spots[*to].off)
    }

    pub fn on_bar(&self, at: usize, key: &str, held: bool) -> Option<usize> {
        match key {
            "ArrowRight" => self.step(at, !self.mirrored),
            "ArrowLeft" => self.step(at, self.mirrored),
            "Home" => self.first(),
            "End" => self.last(),
            _ if held || key == " " || key.chars().count() != 1 => None,
            _ => {
                let (count, wanted) = (self.spots.len(), fold(key));
                let near = |test: &dyn Fn(&BarSpot) -> bool| (1..=count).map(|by| (at + by) % count).find(|to| !self.spots[*to].off && test(&self.spots[*to]));
                near(&|spot| spot.letter.is_some_and(|letter| fold(&letter.to_string()) == wanted)).or_else(|| near(&|spot| fold(&spot.word).starts_with(&wanted)))
            }
        }
    }

    pub fn within(&self, at: usize, key: &str, seat: Seat) -> Option<BarWay> {
        let on = match key {
            "ArrowRight" => !self.mirrored,
            "ArrowLeft" => self.mirrored,
            "Escape" if !seat.deep => return Some(BarWay::Out),
            "Tab" => return Some(BarWay::Leave),
            _ => return None,
        };
        let free = if on { !seat.opens && seat.last } else { !seat.deep && seat.first };
        self.step(at, on).filter(|_| free).map(BarWay::To)
    }

    pub fn summon(&self, stroke: &Stroke) -> Option<usize> {
        if !stroke.alt || stroke.ctrl || stroke.meta || stroke.shift {
            return None;
        }
        self.spots.iter().position(|spot| {
            !spot.off
                && spot.letter.is_some_and(|letter| {
                    let letter = letter.to_lowercase().to_string();
                    let code = stroke.code.to_lowercase();
                    code == format!("key{letter}") || code == format!("digit{letter}") || stroke.key.to_lowercase() == letter
                })
        })
    }
}

pub fn letters(names: &[(String, Option<char>)], all: bool) -> Vec<Option<char>> {
    let mut taken: Vec<char> = names.iter().filter_map(|(_, given)| *given).flat_map(char::to_lowercase).collect();
    names
        .iter()
        .map(|(name, given)| {
            given.or_else(|| {
                let found = name.chars().find(|c| c.is_alphanumeric() && c.to_lowercase().all(|c| !taken.contains(&c))).filter(|_| all)?;
                taken.extend(found.to_lowercase());
                Some(found)
            })
        })
        .collect()
}

pub fn split(name: &str, letter: char) -> Option<(String, String, String)> {
    let wanted = letter.to_lowercase().to_string();
    let (at, found) = name.char_indices().find(|(_, c)| c.to_lowercase().to_string() == wanted)?;
    Some((name[..at].to_string(), found.to_string(), name[at + found.len_utf8()..].to_string()))
}

pub fn crowded(names: &[String]) -> bool {
    let wide = |c: char| if c as u32 > 0x2e80 { 14.0 } else { 7.6 };
    names.iter().map(|name| name.chars().map(wide).sum::<f64>() + 22.0).sum::<f64>() > PHONE
}

fn pieces(text: &str) -> (Vec<&'static str>, String) {
    let whole = text.trim().replace("⌘/Ctrl", "⌘");
    let mut rest = whole.as_str();
    let mut held = Vec::new();
    loop {
        let found = SIGNS.iter().find_map(|(sign, name, spelled)| {
            let head = rest.get(..sign.len())?;
            let after = &rest[sign.len()..];
            let ends = !spelled || after.starts_with('+') || after.starts_with(char::is_whitespace);
            (head.eq_ignore_ascii_case(sign) && ends && !after.trim().is_empty()).then_some((*name, after.trim_start()))
        });
        let Some((name, after)) = found else { break };
        if !held.contains(&name) {
            held.push(name);
        }
        rest = after.strip_prefix('+').filter(|more| !more.trim().is_empty()).unwrap_or(after).trim_start();
    }
    (held, rest.trim().to_string())
}

pub fn chord(text: &str) -> Option<Chord> {
    let (held, key) = pieces(text);
    let mut all = held.join("+");
    if !all.is_empty() {
        all.push('+');
    }
    Chord::read(&(all + &key))
}

pub fn caps(text: &str, apple: Option<bool>) -> String {
    let (held, key) = pieces(text);
    let Some(apple) = apple.filter(|_| !held.is_empty()) else { return text.to_string() };
    let key = match (key.to_lowercase().as_str(), apple) {
        ("⌫" | "backspace", true) => "⌫".to_string(),
        ("⌫" | "backspace", false) => "Backspace".to_string(),
        ("⌦" | "delete" | "del", true) => "⌦".to_string(),
        ("⌦" | "delete" | "del", false) => "Del".to_string(),
        ("↵" | "⏎" | "enter" | "return", true) => "↵".to_string(),
        ("↵" | "⏎" | "enter" | "return", false) => "Enter".to_string(),
        (small, _) if small.chars().count() == 1 => small.to_uppercase(),
        _ => key,
    };
    if apple {
        let sign = |name: &str| match name {
            "ctrl" => '⌃',
            "alt" => '⌥',
            "shift" => '⇧',
            _ => '⌘',
        };
        return held.into_iter().map(sign).collect::<String>() + &key;
    }
    let mut words: Vec<&str> = Vec::new();
    for name in ["mod", "ctrl", "cmd", "alt", "shift"].into_iter().filter(|name| held.contains(name)) {
        let word = match name {
            "cmd" => "Win",
            "alt" => "Alt",
            "shift" => "Shift",
            _ => "Ctrl",
        };
        if !words.contains(&word) {
            words.push(word);
        }
    }
    format!("{}+{key}", words.join("+"))
}
