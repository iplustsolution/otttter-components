use std::cell::{Cell, RefCell};

const PAUSE: f64 = 700.0;
const DRIFT: f64 = 26.0;
const BACK: f64 = 6.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    pub id: String,
    pub word: String,
    pub into: Option<String>,
    pub group: usize,
    pub flat: bool,
    pub on: bool,
}

#[derive(Debug, Default)]
pub struct Route {
    pub field: Option<String>,
    pub parent: Option<String>,
    pub cols: bool,
    pub stay: bool,
    pub mirrored: bool,
    pub deep: Cell<bool>,
    pub spots: RefCell<Vec<Spot>>,
    pub at: Cell<Option<(f64, f64)>>,
    pub typed: RefCell<(String, f64)>,
}

pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => 'i',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' => 'u',
            'ý' | 'ÿ' => 'y',
            'ś' | 'š' | 'ş' => 's',
            'ź' | 'ż' | 'ž' => 'z',
            'ğ' => 'g',
            other => other,
        })
        .collect()
}

pub fn fits(text: &str, asked: &str) -> bool {
    let text = fold(text);
    fold(asked).split_whitespace().all(|word| text.contains(word))
}

impl Route {
    pub fn start(&self) -> Option<String> {
        self.spots.borrow().iter().find(|spot| spot.on).map(|spot| spot.id.clone()).or_else(|| self.first())
    }

    pub fn add(&self, spot: Spot) -> usize {
        let mut spots = self.spots.borrow_mut();
        spots.push(spot);
        spots.len() - 1
    }

    pub fn len(&self) -> usize {
        self.spots.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn first(&self) -> Option<String> {
        self.spots.borrow().first().map(|spot| spot.id.clone())
    }

    pub fn last(&self) -> Option<String> {
        self.spots.borrow().last().map(|spot| spot.id.clone())
    }

    fn step(&self, at: usize, down: bool) -> Option<String> {
        let spots = self.spots.borrow();
        let here = spots.get(at)?;
        let other = |spot: &&Spot| !(here.flat && spot.flat && spot.group == here.group);
        let edge = if down { spots.first() } else { spots.last() };
        let next = if down { spots.iter().skip(at + 1).find(other) } else { spots.iter().take(at).rev().find(other) };
        match (next, &self.field) {
            (Some(next), _) if next.flat && !down => spots.iter().find(|spot| spot.flat && spot.group == next.group).map(|spot| spot.id.clone()),
            (Some(next), _) => Some(next.id.clone()),
            (None, Some(field)) => Some(field.clone()),
            (None, None) => edge.map(|spot| spot.id.clone()),
        }
    }

    fn side(&self, at: usize, right: bool) -> Option<String> {
        let spots = self.spots.borrow();
        let here = spots.get(at)?;
        if here.flat {
            let to = if right { at + 1 } else { at.checked_sub(1)? };
            return spots.get(to).filter(|spot| spot.flat && spot.group == here.group).map(|spot| spot.id.clone());
        }
        if right && here.into.is_some() {
            return here.into.clone();
        }
        if !right && self.parent.is_some() {
            return self.parent.clone();
        }
        if !self.cols {
            return None;
        }
        let inside: Vec<usize> = (0..spots.len()).filter(|one| spots[*one].group == here.group).collect();
        let place = inside.iter().position(|one| *one == at)?;
        let group = if right { here.group + 1 } else { here.group.checked_sub(1)? };
        let near: Vec<&Spot> = spots.iter().filter(|spot| spot.group == group).collect();
        near.get(place).or_else(|| near.last()).map(|spot| spot.id.clone())
    }

    fn letter(&self, at: usize, key: &str, now: f64) -> Option<String> {
        let mut typed = self.typed.borrow_mut();
        if now - typed.1 > PAUSE {
            typed.0.clear();
        }
        if key == " " && typed.0.is_empty() {
            return None;
        }
        typed.0 += &fold(key);
        typed.1 = now;
        let same = typed.0.chars().all(|c| typed.0.starts_with(c));
        let wanted = if same { typed.0.chars().take(1).collect() } else { typed.0.clone() };
        let spots = self.spots.borrow();
        let from = if same { at + 1 } else { at };
        let count = spots.len();
        (0..count).map(|step| &spots[(from + step) % count]).find(|spot| fold(&spot.word).starts_with(&wanted)).map(|spot| spot.id.clone())
    }

    pub fn key(&self, at: usize, key: &str, held: bool, now: f64) -> Option<String> {
        match key {
            "ArrowDown" => self.step(at, true),
            "ArrowUp" => self.step(at, false),
            "ArrowRight" => self.side(at, !self.mirrored),
            "ArrowLeft" => self.side(at, self.mirrored),
            "Home" | "PageUp" => self.first(),
            "End" | "PageDown" => self.last(),
            _ if held || key.chars().count() != 1 => None,
            _ if key != " " && self.field.is_some() => self.field.clone(),
            _ => self.letter(at, key, now),
        }
    }

    pub fn moved(&self, x: f64, y: f64) -> bool {
        let before = self.at.replace(Some((x, y)));
        before.is_some_and(|before| before != (x, y))
    }
}

#[derive(Debug, Default)]
pub struct Travel {
    at: Cell<(f64, f64)>,
    lost: Cell<f64>,
    seen: Cell<f64>,
    turn: Cell<u32>,
}

impl Travel {
    pub fn step(&self, x: f64, y: f64, right: bool, now: f64) -> (bool, u32) {
        let (then_x, then_y) = self.at.replace((x, y));
        let fresh = now - self.seen.replace(now) > PAUSE;
        self.turn.set(self.turn.get().wrapping_add(1));
        if fresh {
            self.lost.set(0.0);
            return (false, self.turn.get());
        }
        let toward = if right { x - then_x } else { then_x - x };
        let fall = (y - then_y).abs();
        let gain = if toward > 0.0 { fall * 0.35 - toward * 2.0 } else { fall - toward * DRIFT / BACK };
        let lost = (self.lost.get() + gain).max(0.0);
        self.lost.set(lost);
        (lost > DRIFT, self.turn.get())
    }

    pub fn rests(&self, turn: u32) -> bool {
        self.turn.get() == turn
    }
}

pub trait MenuPick {
    fn holds(&self, name: &str) -> bool;
    fn pick(&self, name: &str) -> Self;
    fn all(&self) -> Vec<String>;
    fn keeps(&self) -> bool {
        false
    }
    fn many() -> bool {
        false
    }
}

impl MenuPick for bool {
    fn holds(&self, _: &str) -> bool {
        *self
    }
    fn pick(&self, _: &str) -> bool {
        !*self
    }
    fn all(&self) -> Vec<String> {
        Vec::new()
    }
    fn many() -> bool {
        true
    }
}

impl MenuPick for String {
    fn holds(&self, name: &str) -> bool {
        self == name
    }
    fn pick(&self, name: &str) -> String {
        name.to_string()
    }
    fn all(&self) -> Vec<String> {
        Some(self.clone()).filter(|one| !one.is_empty()).into_iter().collect()
    }
}

impl MenuPick for Option<String> {
    fn holds(&self, name: &str) -> bool {
        self.as_deref() == Some(name)
    }
    fn pick(&self, name: &str) -> Option<String> {
        (!self.holds(name)).then(|| name.to_string())
    }
    fn all(&self) -> Vec<String> {
        self.iter().cloned().collect()
    }
}

impl MenuPick for Vec<String> {
    fn holds(&self, name: &str) -> bool {
        self.iter().any(|one| one == name)
    }
    fn pick(&self, name: &str) -> Vec<String> {
        let mut all = self.clone();
        match all.iter().position(|one| one == name) {
            Some(at) => {
                all.remove(at);
            }
            None => all.push(name.to_string()),
        }
        all
    }
    fn all(&self) -> Vec<String> {
        self.clone()
    }
    fn keeps(&self) -> bool {
        true
    }
    fn many() -> bool {
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chord {
    key: String,
    either: bool,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stroke {
    pub key: String,
    pub code: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl Chord {
    pub fn read(text: &str) -> Option<Chord> {
        let mut chord = Chord::default();
        let lowered = text.trim().to_lowercase();
        if !lowered.contains('+') {
            for (at, c) in lowered.char_indices() {
                match c {
                    '⌘' => chord.either = true,
                    '⌥' => chord.alt = true,
                    '⇧' => chord.shift = true,
                    '⌃' => chord.ctrl = true,
                    _ => {
                        chord.key = lowered[at..].trim().to_string();
                        break;
                    }
                }
            }
        } else {
            for piece in lowered.split('+').map(str::trim) {
                match piece {
                    "mod" => chord.either = true,
                    "ctrl" | "control" => chord.ctrl = true,
                    "alt" | "option" => chord.alt = true,
                    "shift" => chord.shift = true,
                    "cmd" | "command" | "meta" => chord.meta = true,
                    "" => chord.key = "+".into(),
                    other => chord.key = other.into(),
                }
            }
        }
        chord.key = match chord.key.as_str() {
            "⌫" | "backspace" => "backspace".into(),
            "⌦" | "del" => "delete".into(),
            "↵" | "⏎" | "return" => "enter".into(),
            "esc" | "⎋" => "escape".into(),
            other => other.to_string(),
        };
        let strong = chord.either || chord.ctrl || chord.alt || chord.meta;
        let function = chord.key.strip_prefix('f').is_some_and(|rest| rest.parse::<u8>().is_ok());
        ((strong && !chord.key.is_empty()) || function).then_some(chord)
    }

    pub fn hit(&self, stroke: &Stroke) -> bool {
        let code = stroke.code.to_lowercase();
        let named = stroke.key.to_lowercase() == self.key;
        let coded = code == format!("key{}", self.key) || code == format!("digit{}", self.key);
        let command = if self.either { stroke.ctrl != stroke.meta } else { stroke.ctrl == self.ctrl && stroke.meta == self.meta };
        (named || coded) && command && stroke.alt == self.alt && stroke.shift == self.shift
    }
}

pub fn shown(keys: &str, apple: Option<bool>) -> String {
    if !keys.contains('+') || keys.trim() == "+" {
        return keys.to_string();
    }
    let word = |piece: &str| {
        let small = piece.trim().to_lowercase();
        let pair = match small.as_str() {
            "mod" => Some(("⌘", "Ctrl")),
            "cmd" | "command" | "meta" => Some(("⌘", "Win")),
            "ctrl" | "control" => Some(("⌃", "Ctrl")),
            "alt" | "option" => Some(("⌥", "Alt")),
            "shift" => Some(("⇧", "Shift")),
            "backspace" => Some(("⌫", "Backspace")),
            "enter" | "return" => Some(("↵", "Enter")),
            "esc" | "escape" => Some(("esc", "Esc")),
            "" => Some(("+", "+")),
            _ => None,
        };
        match (pair, apple) {
            (Some((mac, _)), Some(true)) => mac.to_string(),
            (Some((_, other)), Some(false)) => other.to_string(),
            (Some((mac, other)), None) if small == "mod" => format!("{mac}/{other}"),
            (Some((_, other)), None) => other.to_string(),
            (None, _) if small.chars().count() == 1 => small.to_uppercase(),
            (None, _) => piece.trim().to_string(),
        }
    };
    let all: Vec<String> = keys.split('+').map(word).collect();
    all.join(if apple == Some(true) { "" } else { " " })
}
