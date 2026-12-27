use std::collections::BTreeMap;

use crate::kit::entry::Tell;
use crate::kit::field::Field;
use crate::kit::form::Choice;
use crate::kit::picks::{is_sum, sum, Picks};
use crate::kit::{cx, FOCUS_RING};
use crate::{Color, Look, Num, Nums, Radius, Strs, Visual};

pub trait Step: Copy {
    fn to_f64(self) -> f64;
    fn from_f64(value: f64) -> Self;
}

macro_rules! steps {
    ($($ty:ty),*) => {$(
        impl Step for $ty {
            fn to_f64(self) -> f64 {
                self as f64
            }
            fn from_f64(value: f64) -> Self {
                value as $ty
            }
        }
    )*};
}
steps!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

impl<T: Step> Step for Option<T> {
    fn to_f64(self) -> f64 {
        self.map_or(f64::NAN, T::to_f64)
    }
    fn from_f64(value: f64) -> Self {
        (!value.is_nan()).then(|| T::from_f64(value))
    }
}

pub fn grain<T: Step>(_: T) -> (bool, f64) {
    (T::from_f64(0.5).to_f64() != 0.5, T::from_f64(f64::INFINITY).to_f64())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    kind: &'static str,
    name: &'static str,
    note: &'static str,
    factor: f64,
    zero: f64,
}

const fn m(kind: &'static str, name: &'static str, note: &'static str, factor: f64) -> Measure {
    Measure { kind, name, note, factor, zero: 0.0 }
}

const MEASURES: [Measure; 45] = [
    m("length", "mm", "Millimeters", 0.001), m("length", "cm", "Centimeters", 0.01), m("length", "m", "Meters", 1.0), m("length", "km", "Kilometers", 1000.0),
    m("length", "in", "Inches", 0.0254), m("length", "ft", "Feet", 0.3048), m("length", "yd", "Yards", 0.9144), m("length", "mi", "Miles", 1609.344),
    m("weight", "mg", "Milligrams", 0.001), m("weight", "g", "Grams", 1.0), m("weight", "kg", "Kilograms", 1000.0), m("weight", "t", "Tonnes", 1e6),
    m("weight", "oz", "Ounces", 28.349523125), m("weight", "lb", "Pounds", 453.59237), m("weight", "st", "Stone", 6350.29318),
    Measure { zero: 273.15, ..m("temperature", "°C", "Celsius", 1.0) }, Measure { zero: 459.67 * 5.0 / 9.0, ..m("temperature", "°F", "Fahrenheit", 5.0 / 9.0) }, m("temperature", "K", "Kelvin", 1.0),
    m("data", "B", "Bytes", 1.0), m("data", "KB", "Kilobytes", 1e3), m("data", "MB", "Megabytes", 1e6), m("data", "GB", "Gigabytes", 1e9), m("data", "TB", "Terabytes", 1e12),
    m("data", "KiB", "1,024 bytes", 1024.0), m("data", "MiB", "1,024 KiB", 1_048_576.0), m("data", "GiB", "1,024 MiB", 1_073_741_824.0),
    m("time", "ms", "Milliseconds", 0.001), m("time", "s", "Seconds", 1.0), m("time", "min", "Minutes", 60.0), m("time", "h", "Hours", 3600.0), m("time", "days", "Days", 86400.0), m("time", "weeks", "Weeks", 604_800.0),
    m("volume", "ml", "Milliliters", 0.001), m("volume", "l", "Liters", 1.0), m("volume", "tsp", "Teaspoons", 0.00492892159375), m("volume", "tbsp", "Tablespoons", 0.01478676478125),
    m("volume", "fl oz", "Fluid ounces", 0.0295735295625), m("volume", "cup", "US cups", 0.2365882365), m("volume", "pt", "US pints", 0.473176473), m("volume", "gal", "US gallons", 3.785411784),
    m("speed", "m/s", "Meters a second", 1.0), m("speed", "km/h", "Kilometers an hour", 1.0 / 3.6), m("speed", "mph", "Miles an hour", 0.44704), m("speed", "kn", "Knots", 1852.0 / 3600.0), m("speed", "ft/s", "Feet a second", 0.3048),
];

pub fn measure(name: &str) -> Option<Measure> {
    let same = |one: &&Measure| one.name.trim_start_matches('°').eq_ignore_ascii_case(name.trim_start_matches('°'));
    MEASURES.iter().find(|one| one.name == name).or_else(|| MEASURES.iter().find(same)).copied()
}

pub fn convert(value: f64, from: Measure, to: Measure) -> f64 {
    if from.kind != to.kind || from == to {
        return value;
    }
    (value * from.factor + from.zero - to.zero) / to.factor
}

const MONEY: [(&str, &str, usize); 28] = [
    ("USD", "$", 2), ("EUR", "€", 2), ("GBP", "£", 2), ("INR", "₹", 2), ("JPY", "¥", 0), ("CNY", "¥", 2), ("KRW", "₩", 0), ("AUD", "A$", 2), ("CAD", "C$", 2), ("NZD", "NZ$", 2),
    ("SGD", "S$", 2), ("HKD", "HK$", 2), ("CHF", "CHF ", 2), ("AED", "AED ", 2), ("SAR", "SAR ", 2), ("BRL", "R$", 2), ("MXN", "MX$", 2), ("ZAR", "R", 2), ("SEK", "kr ", 2), ("NOK", "kr ", 2),
    ("DKK", "kr ", 2), ("PLN", "zł ", 2), ("TRY", "₺", 2), ("RUB", "₽", 2), ("ILS", "₪", 2), ("THB", "฿", 2), ("VND", "₫", 0), ("NGN", "₦", 2),
];

pub fn money(name: &str) -> (String, usize) {
    MONEY.iter().find(|(code, ..)| code.eq_ignore_ascii_case(name)).map_or_else(
        || (if name.len() == 3 && name.chars().all(char::is_alphabetic) { format!("{name} ") } else { name.to_string() }, 2),
        |(_, sign, places)| ((*sign).to_string(), *places),
    )
}

pub fn rounded(value: f64) -> String {
    let scale = 10f64.powi((4 - value.abs().max(1e-9).log10().floor() as i32).clamp(2, 12));
    let near = (value * scale).round() / scale;
    if near.is_finite() { (near + 0.0).to_string() } else { value.to_string() }
}

fn spoken(name: &str) -> Option<Measure> {
    let low = name.trim().trim_end_matches('.').to_lowercase();
    let one = low.trim_end_matches('s');
    measure(name.trim()).or_else(|| MEASURES.iter().find(|unit| unit.name.eq_ignore_ascii_case(one) || (one.len() > 2 && unit.note.to_lowercase().starts_with(one))).copied())
}

pub fn conversions(typed: &str) -> Vec<(String, &'static str)> {
    let typed = typed.trim();
    let Some(cut) = typed.find(|c: char| c.is_alphabetic() || c == '°') else { return Vec::new() };
    let Ok(value) = typed[..cut].trim().replace(',', "").parse::<f64>() else { return Vec::new() };
    let rest = &typed[cut..];
    let (from, to) = [" to ", " in ", " as "].iter().find_map(|word| rest.split_once(word)).unwrap_or((rest, ""));
    let Some(from) = spoken(from) else { return Vec::new() };
    let whole = spoken(to);
    let to = to.trim().to_lowercase();
    let fits = |unit: &&Measure| unit.kind == from.kind && **unit != from && whole.map_or(true, |whole| **unit == whole) && (whole.is_some() || unit.name.to_lowercase().starts_with(&to) || unit.note.to_lowercase().starts_with(&to));
    MEASURES.iter().filter(fits).map(|unit| (format!("{} {}", rounded(convert(value, from, *unit)), unit.name), unit.note)).collect()
}

fn tidied(value: f64) -> f64 {
    let scale = 10f64.powi((14 - value.abs().max(1.0).log10() as i32).clamp(0, 9));
    let kept = (value * scale).round() / scale;
    if kept.is_finite() { kept + 0.0 } else { value }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pace {
    Small,
    #[default]
    One,
    Big,
}

impl Pace {
    pub fn of(shift: bool, alt: bool) -> Pace {
        if shift {
            Pace::Big
        } else if alt {
            Pace::Small
        } else {
            Pace::One
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grip {
    Scrub,
    Dial,
    Drum,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Run {
    #[default]
    Still,
    Hold(bool),
    Coast(bool, u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub grip: Grip,
    from: f64,
    start: Point,
    last: Point,
    center: (f64, f64),
    moved: bool,
    speed: f64,
    pub rest: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Click(bool, Pace),
    Step(bool, Pace),
    Set(f64),
    Add(f64),
    Type(String),
    Keep,
    Drop,
    Undo,
    Reset,
    Endless,
    Focus,
    Blur,
    Roll(f64, Pace),
    Hold(bool),
    Free(bool),
    Tick,
    Down(Grip, Point, f64, f64),
    Move(Point, Pace),
    Up(Point),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memo {
    pub draft: Option<String>,
    pub focused: bool,
    pub up: bool,
    pub bumps: u32,
    pub note: Option<String>,
    pub past: Vec<f64>,
    pub run: Run,
    pub pull: Option<Pull>,
    pub loud: bool,
    held: bool,
    saved: bool,
    beats: u32,
    rolled: f64,
    finite: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Done {
    pub value: Option<f64>,
    pub hit: Option<&'static str>,
    pub focus: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Groups {
    #[default]
    None,
    Thousands,
    Indian,
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    low: f64,
    high: f64,
    step: f64,
    big: f64,
    small: f64,
    roof: f64,
    start: f64,
    whole: bool,
    snap: bool,
    wrap: bool,
    nullable: bool,
    unlimited: bool,
    cart: bool,
    compact: bool,
    signed: bool,
    comma: bool,
    percent: bool,
    frozen: bool,
    groups: Groups,
    places: Option<usize>,
    only: Vec<f64>,
    prefix: String,
    suffix: String,
    unit: String,
    units: Option<(Measure, Measure)>,
    warn_at: Option<f64>,
    danger_at: Option<f64>,
    stock: Option<f64>,
    row: f64,
    size: f64,
}

const NEAR: f64 = 1e-9;

impl Plan {
    pub fn out(&self, base: f64) -> f64 {
        self.units.map_or(base, |(from, to)| convert(base, from, to))
    }

    pub fn back(&self, shown: f64) -> f64 {
        self.units.map_or(shown, |(from, to)| convert(shown, to, from))
    }

    pub fn endless(&self, value: f64) -> bool {
        self.unlimited && value >= self.roof
    }

    pub fn span(&self) -> (f64, f64) {
        let low = if self.low > f64::MIN { self.low } else { 0.0 };
        (low, if self.high < f64::MAX { self.high } else { low + 100.0 })
    }

    pub fn level(&self, value: f64) -> f64 {
        let (low, high) = self.span();
        if value.is_nan() { 0.0 } else { ((value - low) / (high - low).max(f64::EPSILON) * 100.0).clamp(0.0, 100.0) }
    }

    pub fn track(&self, value: f64) -> [String; 4] {
        let (low, high) = self.span();
        [self.out(low), self.out(high), self.step, self.out(if value.is_finite() { value.clamp(low, high) } else if value > 0.0 { high } else { low })].map(|one| tidied(one).to_string())
    }

    fn origin(&self) -> f64 {
        if self.low > f64::MIN { self.out(self.low) } else { 0.0 }
    }

    pub fn fit(&self, value: f64) -> f64 {
        if value.is_nan() {
            return if self.nullable { value } else { self.fit(0.0) };
        }
        if value == f64::INFINITY {
            return if self.unlimited { value } else if self.high < f64::MAX { self.high } else { self.fit(0.0) };
        }
        if self.cart && value <= 0.0 {
            return 0.0;
        }
        let mut value = value.clamp(self.low, self.high);
        if self.snap {
            let origin = self.origin();
            let steps = ((self.out(value) - origin) / self.step).round();
            let near = tidied(self.back(origin + steps * self.step));
            value = if near > self.high + NEAR { self.back(origin + (steps - 1.0) * self.step) } else { near };
        }
        if let Some(near) = self.only.iter().copied().min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs())) {
            value = near;
        }
        if let Some(places) = self.places.filter(|_| self.units.is_none()) {
            let scale = 10f64.powi(places as i32);
            value = (value * scale).round() / scale;
        }
        tidied(if self.whole { value.round() } else { value })
    }

    fn amount(&self, pace: Pace) -> f64 {
        let amount = match pace {
            Pace::Small => self.small,
            Pace::One => self.step,
            Pace::Big => self.big,
        };
        if self.whole && self.units.is_none() { amount.max(1.0) } else { amount }
    }

    pub fn next(&self, now: f64, up: bool, pace: Pace, finite: Option<f64>) -> (f64, bool) {
        if self.endless(now) {
            return if up { (now, true) } else { (if self.high < f64::MAX { self.high } else { self.fit(finite.unwrap_or(0.0)) }, false) };
        }
        let floor = self.low > f64::MIN;
        if now.is_nan() {
            return match (up, floor) {
                (true, true) => (self.low, false),
                (false, true) => (now, true),
                _ => (self.fit(self.back(if up { self.step } else { -self.step })), false),
            };
        }
        if self.cart && up && now <= 0.0 {
            return (self.fit(self.low.max(self.step)), self.high <= 0.0);
        }
        let past_top = || {
            if self.wrap && floor {
                (self.low, false)
            } else if self.unlimited {
                (f64::INFINITY, false)
            } else {
                (now, true)
            }
        };
        let past_floor = || {
            if self.cart && now > 0.0 {
                (0.0, false)
            } else if self.nullable {
                (f64::NAN, false)
            } else if self.wrap && self.high < f64::MAX {
                (self.high, false)
            } else {
                (now, true)
            }
        };
        if !self.only.is_empty() {
            let found = if up { self.only.iter().find(|one| **one > now + NEAR) } else { self.only.iter().rev().find(|one| **one < now - NEAR) };
            return match found {
                Some(next) => (*next, false),
                None if up => past_top(),
                None => past_floor(),
            };
        }
        let (shown, amount) = (self.out(now), self.amount(pace));
        let next = if self.snap {
            let at = (shown - self.origin()) / amount;
            self.origin() + amount * if up { (at + NEAR).floor() + 1.0 } else { (at - NEAR).ceil() - 1.0 }
        } else if up {
            shown + amount
        } else {
            shown - amount
        };
        let next = tidied(self.back(next));
        if up && next > self.high + NEAR {
            let top = self.fit(self.high);
            return if now >= top - NEAR { past_top() } else { (top, false) };
        }
        if !up && next < self.low - NEAR {
            return if now <= self.low + NEAR { past_floor() } else { (self.low, false) };
        }
        (self.fit(next), false)
    }

    fn walk(&self, from: f64, steps: i32, pace: Pace, finite: Option<f64>) -> (f64, bool) {
        let mut at = (from, false);
        for _ in 0..steps.unsigned_abs().min(2000) {
            at = self.next(at.0, steps > 0, pace, finite);
            if at.1 {
                break;
            }
        }
        at
    }

    pub fn around(&self, now: f64) -> Vec<(i32, String, bool)> {
        let mut all: Vec<(i32, String, bool)> = vec![(0, self.label(now), true)];
        for up in [false, true] {
            let mut at = now;
            for far in 1..=3 {
                let (next, stuck) = self.next(at, up, Pace::One, None);
                let text = self.label(next);
                if stuck || all.iter().any(|(_, known, _)| *known == text) {
                    break;
                }
                at = next;
                all.push((if up { far } else { -far }, text, false));
            }
        }
        all.sort_by_key(|(far, ..)| *far);
        all
    }

    fn label(&self, value: f64) -> String {
        if value.is_nan() { "–".into() } else { self.spell(value) }
    }

    pub fn act(&self, memo: &mut Memo, now: f64, act: Act) -> Done {
        if self.frozen && !matches!(act, Act::Focus | Act::Blur) {
            memo.run = Run::Still;
            memo.pull = None;
            return Done::default();
        }
        match act {
            Act::Focus => {
                memo.focused = true;
                memo.rolled = 0.0;
                Done::default()
            }
            Act::Blur => {
                memo.focused = false;
                self.settle(memo, now)
            }
            Act::Click(..) if memo.held => {
                memo.held = false;
                Done::default()
            }
            Act::Click(up, pace) | Act::Step(up, pace) => {
                memo.loud = matches!(act, Act::Click(..));
                self.shift(memo, now, up, pace)
            }
            Act::Set(value) => {
                memo.draft = None;
                memo.loud = true;
                self.put(memo, now, self.fit(value))
            }
            Act::Add(amount) => {
                memo.loud = true;
                let from = self.drafted(memo, now);
                let from = if from.is_finite() { from } else { 0.0 };
                let to = self.fit(self.back(self.out(from) + amount));
                let done = self.put(memo, now, to);
                if to == from { self.bump(memo, amount > 0.0) } else { done }
            }
            Act::Type(text) => {
                memo.draft = Some(text);
                memo.note = None;
                Done::default()
            }
            Act::Keep => self.settle(memo, now),
            Act::Drop => {
                memo.draft = None;
                memo.note = None;
                Done::default()
            }
            Act::Undo => {
                memo.draft = None;
                let back = memo.past.pop();
                let done = back.map_or_else(Done::default, |back| self.put(memo, now, back));
                if done.value.is_some() {
                    memo.past.pop();
                }
                done
            }
            Act::Reset => {
                memo.draft = None;
                self.put(memo, now, self.start)
            }
            Act::Endless => {
                memo.draft = None;
                let to = if self.endless(now) { self.next(now, false, Pace::One, memo.finite).0 } else { f64::INFINITY };
                self.put(memo, now, to)
            }
            Act::Roll(delta, pace) => {
                memo.rolled += delta;
                if !memo.focused || memo.rolled.abs() < 40.0 {
                    return Done::default();
                }
                let up = memo.rolled < 0.0;
                memo.rolled = 0.0;
                self.shift(memo, now, up, pace)
            }
            Act::Hold(up) => {
                (memo.held, memo.saved, memo.beats) = (false, false, 0);
                memo.run = Run::Hold(up);
                Done::default()
            }
            Act::Free(clicks) => {
                memo.held &= clicks;
                memo.saved = false;
                memo.run = Run::Still;
                Done::default()
            }
            Act::Tick => self.tick(memo, now),
            Act::Down(grip, at, offset_x, offset_y) => {
                let center = (at.x - offset_x + self.size / 2.0, at.y - offset_y + self.size / 2.0);
                let inside = (at.x - center.0).hypot(at.y - center.1) < self.size * 0.3;
                let grip = if grip == Grip::Dial && inside { Grip::Scrub } else { grip };
                let center = if grip == Grip::Drum { (0.0, offset_y) } else { center };
                memo.run = Run::Still;
                memo.saved = false;
                memo.loud = true;
                let from = self.drafted(memo, now);
                memo.pull = Some(Pull { grip, from, start: at, last: at, center, moved: false, speed: 0.0, rest: 0.0 });
                if grip == Grip::Dial { self.turn(memo, now, at) } else { Done::default() }
            }
            Act::Move(at, pace) => self.drag(memo, now, at, pace),
            Act::Up(at) => self.drop(memo, now, at),
        }
    }

    fn drafted(&self, memo: &mut Memo, now: f64) -> f64 {
        memo.draft.take().and_then(|text| self.read(&text, now)).map_or(now, |value| self.fit(value))
    }

    fn shift(&self, memo: &mut Memo, now: f64, up: bool, pace: Pace) -> Done {
        let from = self.drafted(memo, now);
        memo.up = up;
        let (to, stuck) = self.next(from, up, pace, memo.finite);
        let done = self.put(memo, now, to);
        if stuck { Done { value: done.value, ..self.bump(memo, up) } } else { done }
    }

    fn bump(&self, memo: &mut Memo, up: bool) -> Done {
        memo.up = up;
        memo.bumps += 1;
        memo.run = Run::Still;
        Done { hit: Some(if up { "max" } else { "min" }), ..Done::default() }
    }

    fn put(&self, memo: &mut Memo, now: f64, to: f64) -> Done {
        memo.note = None;
        if to == now || (to.is_nan() && now.is_nan()) {
            return Done::default();
        }
        if !memo.saved {
            memo.past.push(now);
            if memo.past.len() > 50 {
                memo.past.remove(0);
            }
            memo.saved = memo.run != Run::Still || memo.pull.is_some();
        }
        if now.is_finite() && !self.endless(now) {
            memo.finite = Some(now);
        }
        Done { value: Some(to), ..Done::default() }
    }

    fn settle(&self, memo: &mut Memo, now: f64) -> Done {
        let Some(text) = memo.draft.take() else { return Done::default() };
        let Some(typed) = self.read(&text, now) else { return Done::default() };
        let kept = self.fit(typed);
        let mut done = self.put(memo, now, kept);
        if typed.is_finite() && (typed - kept).abs() > 1e-6 {
            let says = self.words(kept);
            let high = typed > self.high;
            memo.note = Some(if high && self.stock == Some(self.high) {
                format!("Only {says} left")
            } else if high {
                format!("{says} is the most")
            } else if typed < self.low {
                format!("{says} is the least")
            } else if self.only.is_empty() {
                format!("Rounded to {says}")
            } else {
                format!("Changed to {says}, the closest choice")
            });
            if high || typed < self.low {
                done.hit = self.bump(memo, high).hit;
            }
        }
        done
    }

    fn tick(&self, memo: &mut Memo, now: f64) -> Done {
        memo.beats += 1;
        match memo.run {
            Run::Hold(up) => {
                let every = match memo.beats {
                    0..=9 => return Done::default(),
                    10..=33 => 3,
                    34..=57 => 2,
                    _ => 1,
                };
                if memo.beats % every != 0 {
                    return Done::default();
                }
                memo.held = true;
                memo.loud = true;
                self.shift(memo, now, up, if memo.beats > 110 { Pace::Big } else { Pace::One })
            }
            Run::Coast(up, left) if memo.beats * left >= 5 || left > 5 => {
                memo.beats = 0;
                let done = self.shift(memo, now, up, Pace::One);
                if done.hit.is_none() {
                    memo.run = if left > 1 { Run::Coast(up, left - 1) } else { Run::Still };
                }
                memo.saved = memo.run != Run::Still;
                done
            }
            _ => Done::default(),
        }
    }

    fn turn(&self, memo: &mut Memo, now: f64, at: Point) -> Done {
        let Some(pull) = memo.pull.as_mut() else { return Done::default() };
        let before = self.level(now) / 100.0;
        let angle = (at.x - pull.center.0).atan2(pull.center.1 - at.y).to_degrees();
        let part = ((angle + 135.0) / 270.0).clamp(0.0, 1.0);
        if pull.moved && (part - before).abs() > 0.5 {
            return Done::default();
        }
        pull.moved = true;
        let (low, high) = self.span();
        let origin = self.out(low);
        let steps = ((self.out(low + (high - low) * part) - origin) / self.step).round();
        let to = self.fit(if part >= 1.0 { high } else { self.back(origin + steps * self.step) });
        memo.up = to > now;
        self.put(memo, now, to)
    }

    fn drag(&self, memo: &mut Memo, now: f64, at: Point, pace: Pace) -> Done {
        let Some(pull) = memo.pull.as_mut() else { return Done::default() };
        if pull.grip == Grip::Dial {
            return self.turn(memo, now, at);
        }
        let (x, y) = (at.x - pull.start.x, pull.start.y - at.y);
        if !pull.moved && x.hypot(y) < 4.0 {
            return Done::default();
        }
        pull.moved = true;
        let lapse = (at.time - pull.last.time).max(1.0);
        pull.speed = pull.speed * 0.4 + (pull.last.y - at.y) / lapse * 0.6;
        pull.last = at;
        let far = if pull.grip == Grip::Drum { y / self.row } else { (x + y) / 6.0 };
        let steps = far.round();
        let (to, stuck) = self.walk(pull.from, steps as i32, pace, memo.finite);
        pull.rest = if pull.grip == Grip::Drum { ((steps - far) * self.row).clamp(-self.row / 2.0, self.row / 2.0) } else { 0.0 };
        if stuck {
            pull.start = at;
            pull.from = to;
        }
        memo.up = to > now;
        let done = self.put(memo, now, to);
        if stuck && done.value.is_none() && steps.abs() >= 1.0 {
            return self.bump(memo, steps > 0.0);
        }
        done
    }

    fn drop(&self, memo: &mut Memo, now: f64, at: Point) -> Done {
        let Some(pull) = memo.pull.take() else { return Done::default() };
        memo.saved = false;
        if !pull.moved {
            let far = if pull.grip == Grip::Drum { ((pull.center.1 - self.row * 2.5) / self.row).round() as i32 } else { 0 };
            if far == 0 {
                return Done { focus: true, ..Done::default() };
            }
            let (to, _) = self.walk(now, far, Pace::One, memo.finite);
            return self.put(memo, now, to);
        }
        let speed = if at.time - pull.last.time > 80.0 { 0.0 } else { pull.speed };
        let left = (speed.abs() * 260.0 / self.row).round().min(24.0) as u32;
        if pull.grip == Grip::Drum && left > 0 {
            memo.beats = 0;
            memo.run = Run::Coast(speed > 0.0, left);
        }
        Done::default()
    }

    pub fn key(&self, key: &str, pace: Pace, command: bool, drafting: bool) -> Option<Act> {
        Some(match key {
            "ArrowUp" => Act::Step(true, pace),
            "ArrowDown" => Act::Step(false, pace),
            "PageUp" => Act::Step(true, Pace::Big),
            "PageDown" => Act::Step(false, Pace::Big),
            "Home" if !drafting && self.low > f64::MIN => Act::Set(self.low),
            "End" if !drafting && self.high < f64::MAX => Act::Set(self.high),
            "Escape" => Act::Drop,
            "z" if command && !drafting => Act::Undo,
            _ => return None,
        })
    }

    fn dots(&self, text: &str) -> String {
        let (point, other) = if self.comma { (',', '.') } else { ('.', ',') };
        let lone = text.matches(other).count() == 1 && !text.contains(point);
        let after = text.split(other).nth(1).map_or(0, |rest| rest.chars().take_while(char::is_ascii_digit).count());
        let point = if lone && after != 3 { other } else { point };
        text.chars().filter(|c| *c == point || !matches!(c, '.' | ',' | '\'' | '_' | '\u{a0}' | '\u{202f}')).map(|c| if c == point { '.' } else { c }).collect()
    }

    pub fn read(&self, text: &str, now: f64) -> Option<f64> {
        let text = text.trim();
        if text.is_empty() {
            return self.nullable.then_some(f64::NAN);
        }
        if self.unlimited && (text.contains('∞') || (text.len() > 2 && "unlimited".starts_with(&text.to_lowercase()))) {
            return Some(f64::INFINITY);
        }
        let mut text = text.to_string();
        let (prefix, suffix) = (self.prefix.trim(), self.suffix.trim());
        if !prefix.is_empty() {
            text = text.replace(prefix, "");
        }
        if !suffix.is_empty() && suffix != "%" {
            text = text.strip_suffix(suffix).unwrap_or(&text).to_string();
        }
        let sign = |c: char| "+-*/×÷−xX(".contains(c);
        if self.percent && !text.trim_start_matches('-').contains(sign) {
            text = text.trim_end_matches('%').to_string();
        }
        let mut text = self.dots(text.trim());
        let at = text.char_indices().rev().take_while(|(_, c)| !c.is_ascii_digit() && !")%.".contains(*c)).last().map_or(text.len(), |(at, _)| at);
        let tail = text.split_off(at).trim().to_string();
        let now_shown = self.out(now);
        let mut unit = None;
        let mut times = 1.0;
        if !tail.is_empty() {
            unit = self.units.and_then(|(base, _)| measure(&tail).filter(|one| one.kind == base.kind));
            if unit.is_none() {
                times = match tail.to_lowercase().as_str() {
                    "k" => 1e3,
                    "m" | "mn" => 1e6,
                    "b" | "bn" => 1e9,
                    "l" | "lakh" => 1e5,
                    "cr" | "crore" => 1e7,
                    _ => return None,
                };
            }
        }
        let clean = text.trim();
        if !clean.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || ".+-*/()%×÷−xX".contains(c)) {
            return None;
        }
        let known = |text: &str| if text.trim().is_empty() { now.is_finite().then_some(now_shown) } else { sum(text) };
        let relative = clean.starts_with(['+', '*', '/', '×', '÷', 'x', 'X']) && now.is_finite();
        let share = clean.strip_suffix('%').and_then(|body| body.rfind(['+', '-', '−']).map(|at| (&body[..at], &body[at..])));
        let value = match share.and_then(|(left, part)| Some((known(left)?, self::share(part)?))) {
            Some((left, part)) => left * (1.0 + part / 100.0),
            None if relative => sum(&format!("({now_shown}){clean}"))?,
            None => clean.parse().ok().filter(|value: &f64| value.is_finite()).or_else(|| sum(clean))?,
        } * times;
        let base = unit.and_then(|unit| self.units.map(|(base, _)| convert(value, unit, base))).unwrap_or_else(|| self.back(value));
        Some(tidied(base))
    }

    pub fn answer(&self, draft: &str, now: f64) -> Option<String> {
        let foreign = self.units.is_some() && draft.trim_end().ends_with(char::is_alphabetic);
        if !foreign && !is_sum(draft) {
            return None;
        }
        self.read(draft, now).filter(|value| value.is_finite()).map(|value| format!("= {}", self.spell(self.fit(value))))
    }

    fn digits(&self, value: f64, places: Option<usize>) -> String {
        let most = places.unwrap_or(if self.units.is_some_and(|(from, to)| from != to) { 2 } else { 6 });
        let text = format!("{:.most$}", value.abs());
        let text = if places.is_none() && text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
        let (whole, part) = text.split_once('.').map_or((text, None), |(whole, part)| (whole, Some(part)));
        let mut out = String::new();
        if value < 0.0 && text.contains(|c: char| c.is_ascii_digit() && c != '0') {
            out.push('-');
        } else if self.signed && value > 0.0 {
            out.push('+');
        }
        for (at, c) in whole.chars().enumerate() {
            let left = whole.len() - at;
            let gap = match self.groups {
                Groups::None => false,
                Groups::Thousands => left % 3 == 0,
                Groups::Indian => left == 3 || (left > 3 && left % 2 == 1),
            };
            if at > 0 && gap {
                out.push(if self.comma { '.' } else { ',' });
            }
            out.push(c);
        }
        if let Some(part) = part {
            out.push(if self.comma { ',' } else { '.' });
            out.push_str(part);
        }
        out
    }

    pub fn spell(&self, value: f64) -> String {
        if value.is_nan() {
            String::new()
        } else if self.endless(value) {
            "∞".into()
        } else {
            self.digits(self.out(value), self.places)
        }
    }

    pub fn short(&self, value: f64) -> String {
        let shown = self.out(value);
        let marks: &[(f64, &str)] = if self.groups == Groups::Indian { &[(1e7, "Cr"), (1e5, "L"), (1e3, "K")] } else { &[(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")] };
        let mark = marks.iter().find(|(size, _)| shown.abs() >= *size).map(|(size, mark)| (*size, *mark));
        match mark.filter(|_| self.compact && value.is_finite() && !self.endless(value)) {
            Some((size, mark)) => {
                let cut = (shown / size * 10.0).trunc() / 10.0;
                format!("{}{mark}", self.digits(cut, None))
            }
            None => self.spell(value),
        }
    }

    pub fn words(&self, value: f64) -> String {
        if value.is_nan() {
            "Empty".into()
        } else if self.endless(value) {
            "Unlimited".into()
        } else {
            let after = if self.suffix.is_empty() { &self.unit } else { &self.suffix };
            let gap = if after.starts_with(|c: char| c.is_alphanumeric()) { " " } else { "" };
            format!("{}{}{gap}{after}", self.prefix, self.spell(value))
        }
    }

    pub fn plain(&self, value: f64) -> String {
        if value.is_nan() {
            String::new()
        } else if self.endless(value) {
            "unlimited".into()
        } else {
            tidied(value).to_string()
        }
    }

    pub fn zone(&self, value: f64) -> Option<&'static str> {
        let falls = matches!((self.warn_at, self.danger_at), (Some(warn), Some(danger)) if danger < warn);
        let past = |limit: Option<f64>| limit.is_some_and(|limit| if falls { value <= limit } else { value >= limit });
        if past(self.danger_at) {
            Some("bad")
        } else if past(self.warn_at) {
            Some("warn")
        } else {
            None
        }
    }

    pub fn left(&self, value: f64) -> Option<(&'static str, String)> {
        let stock = self.stock?;
        let left = stock - if value.is_finite() { value } else { 0.0 };
        Some(if stock <= 0.0 {
            ("bad", "Out of stock".into())
        } else if left <= 0.0 {
            ("warn", "That is all we have".into())
        } else if left <= 5.0 {
            ("warn", format!("Only {} left", self.digits(left, None)))
        } else {
            ("hint", format!("{} in stock", self.digits(stock, None)))
        })
    }

    pub fn at_top(&self, value: f64) -> bool {
        self.next(value, true, Pace::One, None).1
    }

    pub fn at_floor(&self, value: f64) -> bool {
        self.next(value, false, Pace::One, None).1
    }

    pub fn limits(&self) -> [Option<String>; 2] {
        [(self.low > f64::MIN).then(|| tidied(self.out(self.low)).to_string()), (self.high < f64::MAX && !self.unlimited).then(|| tidied(self.out(self.high)).to_string())]
    }

    pub fn read_out(&self, value: f64) -> Option<String> {
        (value.is_finite() && !self.endless(value)).then(|| tidied(self.out(value)).to_string())
    }

    pub fn starts_at(&self) -> f64 {
        self.start
    }

    pub fn point(&self) -> char {
        if self.comma { ',' } else { '.' }
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    pub fn start_from(&mut self, first: f64) {
        if self.start.is_nan() {
            self.start = first;
        }
    }

    pub fn affixes(&self) -> (Option<String>, Option<String>) {
        let some = |text: &String| (!text.is_empty()).then(|| text.clone());
        (some(&self.prefix), some(&self.suffix))
    }
}

pub fn wide(text: &str) -> f64 {
    let glyph = |one: char| match one {
        '.' | ',' | ' ' | '\'' | ':' | 'i' | 'l' | 'j' | '|' | '\u{a0}' | '\u{202f}' => 0.34,
        '∞' => 1.7,
        'm' | 'w' | 'M' | 'W' | '%' => 1.0,
        '0'..='9' => 0.68,
        one if one.is_ascii() => 0.72,
        _ => 1.05,
    };
    text.chars().map(glyph).sum()
}

fn share(part: &str) -> Option<f64> {
    let (sign, rest) = if let Some(rest) = part.strip_prefix('+') { (1.0, rest) } else { (-1.0, part.trim_start_matches(['-', '−'])) };
    rest.trim().parse::<f64>().ok().map(|value| value * sign)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    pub key: String,
    pub place: Option<i32>,
    pub text: String,
    pub fresh: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Rolls {
    last: f64,
    drawn: bool,
    spins: BTreeMap<i32, f64>,
    known: BTreeMap<String, bool>,
}

impl Rolls {
    pub fn turn(&mut self, value: f64, text: &str, point: char) -> Vec<Cell> {
        let up = value >= self.last || value.is_nan();
        let mut place = text.split(point).next().map_or(0, |whole| whole.chars().filter(char::is_ascii_digit).count() as i32);
        let mut cells = Vec::new();
        for (at, c) in text.chars().enumerate() {
            let digit = c.to_digit(10).map(f64::from);
            let key = if digit.is_some() {
                place -= 1;
                format!("d{place}")
            } else {
                match c {
                    '-' | '+' => format!("sign{c}"),
                    '.' | ',' => format!("s{place}"),
                    _ => format!("c{at}{c}"),
                }
            };
            if let Some(digit) = digit {
                let spin = self.spins.entry(place).or_insert(digit);
                let gap = (digit - *spin).rem_euclid(10.0);
                *spin += if up || gap == 0.0 { gap } else { gap - 10.0 };
            }
            let fresh = *self.known.entry(key.clone()).or_insert(self.drawn);
            cells.push(Cell { key, place: digit.map(|_| place), text: c.to_string(), fresh });
        }
        self.known.retain(|key, _| cells.iter().any(|cell| cell.key == *key));
        self.spins.retain(|place, _| cells.iter().any(|cell| cell.place == Some(*place)));
        self.last = if value.is_nan() { self.last } else { value };
        self.drawn = true;
        cells
    }

    pub fn rules(&self, scope: &str) -> String {
        self.spins.iter().map(|(place, spin)| format!("{scope} [data-p=\"{place}\"]{{--ot-nv:{spin}}}")).collect()
    }
}

const STEP_BUTTON: &str = "ot-nm-b grid shrink-0 cursor-pointer place-items-center text-stone-600 transition hover:bg-stone-900/[0.06] hover:text-stone-950 disabled:cursor-not-allowed disabled:opacity-30 disabled:hover:bg-transparent aria-disabled:cursor-not-allowed aria-disabled:opacity-35 aria-disabled:hover:bg-transparent dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white";
const STEP_WIDTH: [&str; 5] = ["w-8", "w-9", "w-11", "w-12", "w-14"];
const HALF_WIDTH: [&str; 5] = ["w-7", "w-8", "w-9", "w-10", "w-12"];
const ROUND: [&str; 5] = ["size-7", "size-8", "size-9", "size-10", "size-12"];
const INSET: [&str; 5] = ["size-6", "size-7", "size-9", "size-10", "size-12"];
const HERO: [&str; 5] = ["text-4xl", "text-5xl", "text-6xl", "text-7xl", "text-8xl"];
const HERO_BUTTON: [&str; 5] = ["size-10", "size-11", "size-12", "size-14", "size-16"];
const DIAL: [f64; 5] = [120.0, 144.0, 176.0, 208.0, 248.0];
const DIAL_TEXT: [&str; 5] = ["text-xl", "text-2xl", "text-3xl", "text-4xl", "text-5xl"];
const DRUM: [f64; 5] = [28.0, 32.0, 38.0, 44.0, 52.0];
const DRUM_TEXT: [&str; 5] = ["text-base", "text-lg", "text-2xl", "text-3xl", "text-4xl"];
const TALL: [&str; 5] = ["min-w-11", "min-w-12", "min-w-14", "min-w-16", "min-w-20"];
const GROWS: [&str; 5] = ["h-auto min-h-8", "h-auto min-h-9", "h-auto min-h-11", "h-auto min-h-12", "h-auto min-h-14"];
const GROWS_NAMED: [&str; 5] = ["h-auto min-h-11", "h-auto min-h-12", "h-auto min-h-14", "h-auto min-h-16", "h-auto min-h-[4.5rem]"];
const HIGH: [f64; 5] = [2.0, 2.25, 2.75, 3.0, 3.5];
const HIGH_NAMED: [f64; 5] = [2.75, 3.0, 3.5, 4.0, 4.5];
pub const PRESET: &str = "ot-nm-chip inline-flex h-8 cursor-pointer select-none items-center rounded-full border border-stone-900/10 bg-stone-900/[0.03] px-3 text-xs font-semibold tabular-nums text-stone-700 transition hover:border-stone-900/25 hover:bg-stone-900/[0.07] disabled:cursor-not-allowed disabled:opacity-40 aria-pressed:border-transparent focus-visible:outline-2 focus-visible:outline-offset-2 pointer-coarse:h-11 pointer-coarse:px-4 dark:border-white/10 dark:bg-white/[0.05] dark:text-stone-200 dark:hover:border-white/25 dark:hover:bg-white/10";
pub const AFFIX: &str = "ot-nm-a shrink-0 select-none whitespace-pre text-[0.85em] font-medium text-stone-500 dark:text-stone-400";
pub const TOTAL: &str = "flex min-w-0 flex-wrap items-baseline justify-between gap-x-3 text-xs leading-5 text-stone-500 dark:text-stone-400";
pub const TOTAL_SUM: &str = "ml-auto inline-flex text-sm font-semibold tabular-nums text-stone-900 dark:text-white";
pub const NOTE: &str = "text-xs leading-5 text-stone-500 dark:text-stone-400";
const BADGE: &str = "ot-nm-badge inline-flex shrink-0 items-center gap-1 rounded-full px-2 py-0.5 text-[0.7rem] font-semibold leading-4 tabular-nums";
pub const TICK: &str = "ot-tick inline-flex shrink-0 items-center border-0 px-2 text-emerald-600 dark:text-emerald-400";
const WORSE: &str = "bg-red-500/10 text-red-700 dark:bg-red-400/15 dark:text-red-300";
const BETTER: &str = "bg-emerald-500/10 text-emerald-800 dark:bg-emerald-400/15 dark:text-emerald-300";

pub fn message_class(tone: &str) -> &'static str {
    match tone {
        "bad" => crate::kit::field::ERROR,
        "good" => "text-xs font-medium leading-5 text-emerald-700 dark:text-emerald-400",
        "warn" => "text-xs font-medium leading-5 text-amber-700 dark:text-amber-400",
        _ => crate::kit::field::MESSAGE,
    }
}

const CORE: &str ="@property --ot-nv{syntax:\"<number>\";inherits:true;initial-value:0}@property --ot-nl{syntax:\"<number>\";inherits:true;initial-value:0}\
:where(.ot-nm-box){position:relative}.ot-nm-outer{position:relative;display:flex;flex:1;flex-wrap:wrap;justify-content:center;min-width:0;align-self:stretch;align-items:center;gap:.25rem}\
.ot-nm-well{display:grid;flex:1;min-width:0;align-self:stretch;grid-template-columns:auto minmax(0,max-content) auto;align-items:center;align-content:center;justify-content:center;column-gap:.2rem;cursor:text;container-type:inline-size;contain-intrinsic-inline-size:calc(var(--ot-nw)*1em + var(--ot-nx));min-width:min(100%,calc(var(--ot-nw)*var(--ot-nk,.7rem) + var(--ot-nx)))}@property --ot-na{syntax:\"<length>\";inherits:true;initial-value:12px}.ot-nm-box{--ot-na:.85em}.ot-nm-a{font-size:var(--ot-na)}\
.ot-nm-flex{flex-wrap:wrap-reverse;justify-content:center}.ot-nm-end{flex-wrap:wrap}.ot-nm-flex>.ot-nm-outer{flex:1 1 calc((var(--ot-nm) - 100%)*999);max-width:100%;min-height:var(--ot-nh)}.ot-nm-flat>:is(.ot-nm-b,.ot-nm-pair){min-height:var(--ot-nh)}\
.ot-nm-flex>:is(.ot-nm-b,.ot-nm-pair){min-width:clamp(0px,calc((var(--ot-nm) - 100%)*999),100%)}.ot-nm-end>.ot-nm-b{min-width:clamp(0px,calc((var(--ot-nm) - 100%)*999),49%)}\
.ot-nm-lines>:is(.ot-nm-b,.ot-nm-pair){background-image:linear-gradient(var(--ot-ng),var(--ot-ng)),linear-gradient(var(--ot-ng),var(--ot-ng));background-repeat:no-repeat;background-position:0 0,100% 0;background-size:clamp(0px,calc((5rem - 100%)*999),var(--ot-gl,0px)) 100%,clamp(0px,calc((5rem - 100%)*999),var(--ot-gr,0px)) 100%}\
.ot-nm-lines>.ot-nm-outer+*,.ot-nm-lines>.ot-nm-b+.ot-nm-b{--ot-gl:1px}.ot-nm-lines>:has(+:is(.ot-nm-outer,.ot-nm-unit,.ot-tick)){--ot-gr:1px}\
.ot-nm-num>*,.ot-nm-o{font-size:min(1em,max(1px,calc((100cqi - var(--ot-nx))/var(--ot-nw))))}.ot-nm-well[data-side=start]{justify-content:start}\
.ot-nm-well:focus-within{overflow:hidden;overscroll-behavior:contain}\
.ot-nm-num{position:relative;grid-column:2;display:grid;min-width:1ch;align-items:center;line-height:1.5;font-kerning:none;overflow-x:clip;overflow-clip-margin:.2em}.ot-nm-num>*{grid-area:1/1;min-width:0;line-height:1.5}\
.ot-nm-num>input{width:0;min-width:100%;height:100%;padding-block:0;text-align:inherit}.ot-nm-outer>.ot-name{left:.75rem}.ot-nm-a:first-child{grid-column:1}.ot-nm-num~*{grid-column:3}\
.ot-nm-f{display:flex;align-items:center;white-space:pre;pointer-events:none;user-select:none;-webkit-user-select:none}.ot-nm-m{visibility:hidden;white-space:pre;padding-right:.15em}\
.ot-nm-num[data-show=face]>input{color:transparent;-webkit-text-fill-color:transparent}.ot-nm-num[data-show=text]>.ot-nm-f{position:absolute;visibility:hidden}\
.ot-nm-f>*{flex:none}.ot-nm-d{position:relative;min-width:1ch;height:1.5em;text-align:center;overflow-x:visible;overflow-y:clip}.ot-nm-d>i{visibility:hidden;font-style:normal}.ot-nm-inf{font-size:1.4em;line-height:1}\
.ot-nm-d::before{content:\"0\\A 1\\A 2\\A 3\\A 4\\A 5\\A 6\\A 7\\A 8\\A 9\\A 0\";position:absolute;inset:0 0 auto;text-align:center;white-space:pre;translate:0 calc(mod(var(--ot-nv),10)*-1.5em)}\
@supports not (translate:0 calc(mod(1,10)*1px)){.ot-nm-d>i{visibility:visible}.ot-nm-d::before{content:none}}\
.ot-nm-b{position:relative;touch-action:manipulation;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none}.ot-nm-b svg{pointer-events:none}\
@media(pointer:coarse){.ot-nm-b{z-index:1}.ot-nm-tool,.ot-nm-unit>button{position:relative}.ot-nm-b::after,.ot-nm-tool::after,.ot-nm-unit>button::after{content:\"\";position:absolute;inset:50% auto auto 50%;width:max(100%,44px);height:max(100%,44px);translate:-50% -50%}\
.ot-nm-b+.ot-nm-b::after,.ot-nm-b:has(+.ot-nm-b)::after{width:100%}.ot-nm-tool:not(:only-of-type)::after{inset:50% -2px auto;width:auto;translate:0 -50%}.ot-nm-tool:first-of-type:not(:only-of-type)::after{left:-14px}\
.ot-nm-pair{flex-direction:row}.ot-nm-pair>*{width:44px;border:0}.ot-nm-pair .ot-nm-b::after{height:100%}}\
@media(prefers-reduced-motion:reduce){[data-nm],[data-nm] *,[data-nm] ::before,[data-nm] ::after{animation:none!important;transition:none!important}}\
.ot-nm-cover{position:fixed;inset:0;z-index:2147483000;touch-action:none;cursor:ew-resize}.ot-nm-cover[data-grip=Dial],.ot-nm-cover[data-grip=Drum]{cursor:grabbing}\
.ot-nm-grab{cursor:ew-resize;touch-action:pan-y;user-select:none;-webkit-user-select:none}.ot-nm-well.ot-nm-grab:not(:focus-within) input{pointer-events:none}\
@keyframes ot-nm-in{from{max-width:0;opacity:0;translate:0 .5em}to{max-width:1.6em}}@keyframes ot-nm-say{from{opacity:0;translate:0 -.35em}}@keyframes ot-nm-pop{from{scale:.5;opacity:0}60%{scale:1.12}}\
@keyframes ot-nm-odd{25%{translate:0 calc(var(--ot-ne)*-.38em)}55%{translate:0 calc(var(--ot-ne)*.16em)}80%{translate:0 calc(var(--ot-ne)*-.06em)}}@keyframes ot-nm-even{25%{translate:0 calc(var(--ot-ne)*-.38em)}55%{translate:0 calc(var(--ot-ne)*.16em)}80%{translate:0 calc(var(--ot-ne)*-.06em)}}\
[data-edge=up]{--ot-ne:1}[data-edge=down]{--ot-ne:-1}\
@media(prefers-reduced-motion:no-preference){.ot-nm-d{transition:--ot-nv .6s cubic-bezier(.16,1,.3,1)}.ot-nm-f>[data-new=true]{animation:ot-nm-in .35s cubic-bezier(.2,1.1,.4,1)}\
[data-bump=odd] .ot-nm-num{animation:ot-nm-odd .42s ease-out}[data-bump=even] .ot-nm-num{animation:ot-nm-even .42s ease-out}\
.ot-nm-b svg{transition:scale .25s cubic-bezier(.3,1.8,.5,1),translate .25s cubic-bezier(.3,1.8,.5,1)}.ot-nm-b:active:not([aria-disabled=true]) svg{scale:.72;transition-duration:.06s}\
.ot-nm-say{animation:ot-nm-say .25s ease-out}.ot-nm-badge,.ot-nm-tool{animation:ot-nm-pop .3s ease-out}.ot-nm-chip:active{scale:.94}}";

const CART: &str = ".ot-nm-fold{display:grid;grid-template-columns:1fr;min-width:0}.ot-nm-fold,.ot-nm-fold>*{border-radius:inherit}.ot-nm-fold>*{min-width:0;overflow:hidden}.ot-nm-fold[data-shut=true]{grid-template-columns:0fr;opacity:0;visibility:hidden}\
@media(prefers-reduced-motion:no-preference){.ot-nm-fold{transition:grid-template-columns .42s cubic-bezier(.3,1.2,.4,1),opacity .25s,visibility .42s}}";

const DIALS: &str = ".ot-nm-dial{position:relative;width:var(--ot-ns);height:var(--ot-ns);display:grid;place-items:center;border-radius:50%}.ot-nm-dial>*{grid-area:1/1}\
.ot-nm-hit{position:absolute;inset:0;border-radius:50%;cursor:grab;touch-action:none}.ot-nm-ring,.ot-nm-ticks{position:absolute;inset:0;border-radius:50%;pointer-events:none}\
.ot-nm-ticks{background:conic-gradient(from 225deg,currentColor calc(var(--ot-nl)*2.7deg),var(--ot-nt) 0 270deg,transparent 0);mask:repeating-conic-gradient(from 224.2deg,#000 0 1.6deg,transparent 0 6.75deg),radial-gradient(closest-side,transparent 91%,#000 92%);mask-composite:intersect}\
.ot-nm-ring{inset:12%;background:conic-gradient(from 225deg,currentColor calc(var(--ot-nl)*2.7deg),var(--ot-nt) 0 270deg,transparent 0);mask:radial-gradient(closest-side,transparent 85%,#000 86%);filter:drop-shadow(0 0 6px color-mix(in oklab,currentColor 45%,transparent))}\
.ot-nm-knob{position:absolute;inset:21%;border-radius:50%;pointer-events:none;background:linear-gradient(160deg,var(--ot-n1),var(--ot-n2));box-shadow:inset 0 1px 1px var(--ot-n3),0 14px 26px -12px rgb(0 0 0/.45),0 1px 2px rgb(0 0 0/.18)}\
.ot-nm-hand{position:absolute;inset:12%;pointer-events:none;rotate:calc(var(--ot-nl)*2.7deg - 135deg)}.ot-nm-hand::before{content:\"\";position:absolute;left:50%;top:0;width:calc(var(--ot-ns)*.085);aspect-ratio:1;translate:-50% -20%;border-radius:50%;background:#fff;border:3px solid currentColor;box-shadow:0 3px 8px -1px rgb(0 0 0/.45)}\
.ot-nm-dial .ot-nm-well{position:relative;min-width:0;max-width:52%;flex:none;align-self:center;pointer-events:none}.ot-nm-dial .ot-nm-well:focus-within{pointer-events:auto}\
@media(prefers-reduced-motion:no-preference){.ot-nm-dial{transition:--ot-nl .5s cubic-bezier(.2,1,.3,1)}[data-pull=Dial] .ot-nm-dial{transition-duration:.12s}.ot-nm-hand::before{transition:scale .25s cubic-bezier(.3,1.7,.5,1)}.ot-nm-dial:hover .ot-nm-hand::before,[data-pull=Dial] .ot-nm-hand::before{scale:1.2}}";

const DRUMS: &str = ".ot-nm-drum{--ot-na:.6em;position:relative;height:calc(var(--ot-nr)*5);width:max(calc(var(--ot-nr)*3.4),calc(var(--ot-nw)*1em + var(--ot-nx)));max-width:100%;overflow:hidden;perspective:600px;mask:linear-gradient(transparent,#000 32%,#000 68%,transparent)}\
.ot-nm-hit{position:absolute;inset:0;cursor:grab;touch-action:none}.ot-nm-band{position:absolute;inset:calc(var(--ot-nr)*2) .5rem;border-radius:.6em;pointer-events:none}\
.ot-nm-reel{position:absolute;inset:0;container-type:inline-size}.ot-nm-o{position:absolute;inset:calc(var(--ot-nr)*2) 0 auto;height:var(--ot-nr);display:grid;place-items:center;pointer-events:none;white-space:pre;transform:translateY(calc(var(--k)*var(--ot-nr)*.94 + var(--ot-nd,0)*1px)) rotateX(calc(var(--k)*-24deg)) scale(calc(1 - max(var(--k),-1*var(--k))*.09));opacity:calc(1 - max(var(--k),-1*var(--k))*.27)}\
.ot-nm-o[data-k=\"-3\"]{--k:-3}.ot-nm-o[data-k=\"-2\"]{--k:-2}.ot-nm-o[data-k=\"-1\"]{--k:-1}.ot-nm-o[data-k=\"0\"]{--k:0}.ot-nm-o[data-k=\"1\"]{--k:1}.ot-nm-o[data-k=\"2\"]{--k:2}.ot-nm-o[data-k=\"3\"]{--k:3}\
.ot-nm-drum:has([data-show=text]) .ot-nm-o[data-k=\"0\"]{visibility:hidden}.ot-nm-drum .ot-nm-f{visibility:hidden}.ot-nm-drum .ot-nm-num~.ot-nm-a{position:absolute;right:1rem;font-size:.6em}.ot-nm-drum .ot-nm-well{position:absolute;inset:calc(var(--ot-nr)*2) 0;pointer-events:none}.ot-nm-drum .ot-nm-well:focus-within{pointer-events:auto}\
@media(prefers-reduced-motion:no-preference){.ot-nm-o{transition:transform .32s cubic-bezier(.2,1,.3,1),opacity .32s}[data-pull=Drum] .ot-nm-o{transition-duration:.09s}[data-bump=odd] .ot-nm-reel{animation:ot-nm-odd .42s ease-out}[data-bump=even] .ot-nm-reel{animation:ot-nm-even .42s ease-out}}";

props! {
    Stepper [
        "disabled", "stacked", "required", "underline", "readonly", "autofocus", "loading", "select_all", "haptic", "sound",
        "split", "arrows", "vertical", "hero", "cart", "dial", "drum", "row",
        "percent", "grouped", "indian", "comma", "compact", "signed", "nullable", "unlimited", "math",
        "scrub", "snap", "wrap", "slider", "reset", "undo", "nowheel", "less_is_good", "tick",
        "float", "notch", "inset", "beside", "hide_label", "optional",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "lift", "appear",
        "raised", "terminal", "holo", "cyber", "clay", "crystal", "orbit",
    ] {
        label: String,
        loading: bool,
        hint: String,
        error: String,
        good: String,
        warn: String,
        min: Num,
        max: Num,
        step: Num,
        big_step: Num,
        small_step: Num,
        value: Num,
        default: Num,
        unit: String,
        units: Picks,
        measure: String,
        onunit: Tell,
        name: String,
        placeholder: String,
        icon: Visual,
        prefix: String,
        suffix: String,
        currency: String,
        decimals: Num,
        presets: Picks,
        adds: Nums,
        only: Nums,
        warn_at: Num,
        danger_at: Num,
        stock: Num,
        before: Num,
        price: Num,
        note: String,
        add_text: String,
        corner: String,
        tip: String,
        enter: Tell,
        settle: Tell,
        limit: Tell,
        wait: Num,
        input_class: String,
        box_class: String,
        label_class: String,
        button_class: String,
    }
}

impl<N> Stepper<N> {
    pub fn unit_name(&self) -> &'static str {
        "Unit"
    }

    pub fn low(&self) -> f64 {
        self.min.map_or(f64::MIN, Num::get)
    }

    pub fn high(&self) -> f64 {
        let high = self.max.map_or(f64::MAX, Num::get);
        self.stock.map_or(high, |stock| high.min(stock.get())).max(self.low())
    }

    pub fn step_by(&self) -> f64 {
        self.step.map(Num::get).filter(|step| *step > 0.0).unwrap_or(1.0)
    }

    pub fn fit(&self, value: f64) -> f64 {
        let value = if value.is_finite() { value } else { 0.0 };
        tidied(value.clamp(self.low(), self.high()))
    }

    pub fn off(&self) -> bool {
        self.look.has("disabled")
    }

    pub fn busy(&self) -> bool {
        crate::kit::field::waits(self.loading, &self.look) == Some(true)
    }

    pub fn first_unit(&self) -> String {
        let listed = || self.units.as_ref().and_then(|all| all.0.first()).map(|one| one.value.clone());
        let kind = || self.measure.as_ref().and_then(|kind| MEASURES.iter().find(|one| one.kind == *kind)).map(|one| one.name.to_string());
        self.unit.clone().or_else(listed).or_else(kind).unwrap_or_default()
    }

    pub fn list_units(&mut self) {
        if let Some(kind) = self.measure.take().filter(|_| self.units.is_none()) {
            let all = MEASURES.iter().filter(|one| one.kind == kind);
            self.units = Some(Picks(all.map(|one| Choice { value: one.name.into(), text: one.name.into(), hint: Some(one.note.into()), icon: None, group: None }).collect()));
        }
        if self.units.is_some() || (self.look.has("tick") && self.good.is_some()) {
            self.look.words.push("tailed");
        }
    }

    pub fn first_value(&self) -> f64 {
        self.value.or(self.default).map_or(if self.look.has("nullable") { f64::NAN } else { 0.0 }, Num::get)
    }

    pub fn plan(&self, (whole, roof): (bool, f64), base: &str, shown: &str) -> Plan {
        let has = |word: &str| self.look.has(word);
        let price = self.price.is_some();
        let cash = self.currency.as_deref().filter(|_| !price).map(money);
        let units = measure(base).zip(measure(shown)).filter(|(from, to)| self.units.is_some() && from.kind == to.kind);
        let mut only: Vec<f64> = self.only.as_ref().map(|all| all.0.clone()).unwrap_or_default();
        only.retain(|one| *one >= self.low() && *one <= self.high());
        only.sort_by(f64::total_cmp);
        let step = self.step_by();
        let edge = |own: f64, listed: Option<&f64>| listed.copied().unwrap_or(own);
        let low = if has("cart") && self.min.is_none() { self.high().min(1.0) } else { edge(self.low(), only.first()) };
        let high = edge(self.high(), only.last());
        Plan {
            low,
            high: high.max(low),
            step,
            big: self.big_step.map_or(step * 10.0, Num::get),
            small: self.small_step.map_or(step / 10.0, Num::get),
            roof,
            start: self.default.map_or(f64::NAN, Num::get),
            whole,
            snap: has("snap"),
            wrap: has("wrap"),
            nullable: has("nullable"),
            unlimited: has("unlimited"),
            cart: has("cart"),
            compact: has("compact"),
            signed: has("signed"),
            comma: has("comma"),
            percent: has("percent"),
            frozen: self.off() || has("readonly") || self.busy(),
            groups: if has("indian") || self.currency.as_deref() == Some("INR") {
                Groups::Indian
            } else if has("grouped") || has("comma") || has("compact") || cash.is_some() {
                Groups::Thousands
            } else {
                Groups::None
            },
            places: self.decimals.map(|places| places.get().clamp(0.0, 9.0) as usize).or_else(|| cash.as_ref().map(|(_, places)| if whole { 0 } else { *places })),
            only,
            prefix: self.prefix.clone().or_else(|| cash.map(|(sign, _)| sign)).unwrap_or_default(),
            suffix: self.suffix.clone().or_else(|| has("percent").then(|| "%".into())).or_else(|| self.unit.clone().filter(|_| self.units.is_none())).unwrap_or_default(),
            unit: if self.units.is_some() { shown.into() } else { String::new() },
            units,
            warn_at: self.warn_at.map(Num::get),
            danger_at: self.danger_at.map(Num::get),
            stock: self.stock.map(Num::get),
            row: self.look.pick(DRUM),
            size: self.look.pick(DIAL),
        }
    }

    pub fn total(&self, value: f64) -> Option<(String, f64, String)> {
        let price = self.price?.get();
        let (sign, places) = money(self.currency.as_deref().unwrap_or("USD"));
        let groups = if self.currency.as_deref() == Some("INR") || self.look.has("indian") { Groups::Indian } else { Groups::Thousands };
        let plan = Plan { groups, comma: self.look.has("comma"), ..Plan::default() };
        let sum = price * if value.is_finite() { value } else { 0.0 };
        Some((format!("{sign}{} each", plan.digits(price, Some(places))), sum, format!("{sign}{}", plan.digits(sum, Some(places)))))
    }

    pub fn change(&self, plan: &Plan, value: f64) -> Option<(String, String, String)> {
        let before = self.before?.get();
        if !value.is_finite() || value == before {
            return None;
        }
        let up = value > before;
        let share = ((value - before) / before * 100.0).abs();
        let text = if before == 0.0 { plan.digits((value - before).abs(), None) } else { format!("{}%", plan.digits(if share < 100.0 { (share * 10.0).round() / 10.0 } else { share.round() }, None)) };
        let paint = if up == self.look.has("less_is_good") { WORSE } else { BETTER };
        let says = format!("{text} {} than {}", if up { "more" } else { "less" }, plan.words(before));
        Some((cx(&[BADGE, paint]), format!("{} {text}", if up { "▲" } else { "▼" }), says))
    }

    pub fn picks(&self, plan: &Plan) -> Vec<(String, f64)> {
        let read = |one: &Choice| {
            let value = one.hint.as_deref().and_then(|text| plan.read(text, f64::NAN)).or_else(|| plan.read(&one.text, f64::NAN))?;
            Some((if one.hint.is_some() { one.text.clone() } else if plan.suffix.starts_with(char::is_alphabetic) { plan.spell(value) } else { plan.words(value) }, value))
        };
        self.presets.iter().flat_map(|all| all.0.iter().filter_map(read)).collect()
    }

    pub fn says(&self, plan: &Plan, value: f64, memo: &Memo) -> Option<(&'static str, String)> {
        if let Some(error) = &self.error {
            return Some(("bad", error.clone()));
        }
        if let Some(note) = &memo.note {
            return Some(("warn", note.clone()));
        }
        let zone = plan.zone(value);
        if let Some((tone, warn)) = zone.zip(self.warn.clone()) {
            return Some((tone, warn));
        }
        if let Some(left) = plan.left(value) {
            return Some(left);
        }
        if let Some(good) = self.good.as_ref().filter(|good| !good.is_empty()) {
            return Some(("good", good.clone()));
        }
        let warn = self.warn.clone().filter(|_| self.warn_at.is_none() && self.danger_at.is_none());
        warn.map(|warn| ("warn", warn)).or_else(|| self.hint.clone().map(|hint| ("hint", hint)))
    }

    pub fn shape(&self) -> &'static str {
        ["dial", "drum", "cart", "hero", "vertical", "split", "arrows", "stacked", "row"].into_iter().find(|word| self.look.has(word)).unwrap_or("classic")
    }

    fn bare(&self) -> bool {
        matches!(self.shape(), "split" | "hero" | "row" | "dial" | "drum")
    }

    pub fn frame(&self) -> Field<()> {
        let mut look = self.look.clone();
        look.words.retain(|word| *word != "slider");
        if self.look.has("row") {
            look.words.retain(|word| !matches!(*word, "float" | "notch" | "inset" | "beside"));
        }
        Field::<()> { look, label_class: self.label_class.clone(), ..Field::default() }
    }

    pub fn root_class(&self) -> String {
        let extra = match self.shape() {
            "hero" => "justify-items-center text-center",
            "dial" | "vertical" | "drum" => "w-fit max-w-full justify-items-center",
            _ => "",
        };
        crate::tw(&crate::tw(&self.frame().whole_class(), Some(extra)), self.look.class.as_deref())
    }

    fn folds(&self) -> bool {
        matches!(self.shape(), "classic" | "stacked" | "arrows")
    }

    fn named_inside(&self) -> bool {
        matches!(self.frame().name_place(), Some("float" | "inset"))
    }

    pub fn box_class(&self) -> String {
        let round = self.look.radius == Some(Radius::Full);
        let tone = self.look.tone_or(Color::Primary);
        let plain = "h-auto w-auto gap-1 border-0 bg-transparent px-0 shadow-none hover:border-transparent hover:bg-transparent focus-within:bg-transparent dark:border-0 dark:bg-transparent dark:shadow-none dark:hover:bg-transparent dark:focus-within:bg-transparent";
        let extra = match self.shape() {
            "hero" => cx(&[plain, "mx-auto max-w-full gap-4 rounded-3xl p-1"]),
            "split" | "row" => cx(&[plain, "w-fit min-w-0 max-w-full gap-1.5 rounded-full p-0.5"]),
            "dial" => cx(&[plain, "mx-auto w-fit rounded-full"]),
            "drum" => "h-auto w-fit max-w-full gap-0 px-0".into(),
            "vertical" => cx(&["h-auto w-fit max-w-full flex-col gap-0 divide-y divide-stone-900/10 px-0 dark:divide-white/10", self.look.pick(TALL)]),
            "cart" => cx(&["w-fit gap-0 border-0 px-0 shadow-md hover:border-0 dark:border-0", tone.solid, if self.look.radius.is_none() { "rounded-full" } else { "" }]),
            _ if round => "gap-0 px-1".into(),
            _ if self.look.has("underline") => "gap-0 px-0".into(),
            _ => "ot-nm-lines gap-0 px-0 [--ot-ng:rgb(28_25_23/0.1)] dark:[--ot-ng:rgb(255_255_255/0.1)]".into(),
        };
        let look = if self.look.has("underline") && !self.bare() { "px-0" } else { "" };
        let grows = if !self.folds() { "" } else if self.named_inside() { self.look.pick(GROWS_NAMED) } else { self.look.pick(GROWS) };
        let folds = if self.folds() { cx(&["ot-nm-flex", if self.shape() == "classic" { "" } else { "ot-nm-end" }, if round { "" } else { "ot-nm-flat" }]) } else { String::new() };
        crate::tw(&crate::tw(&crate::tw(&self.frame().room_class(), Some(&cx(&["ot-nm-box", &folds, &extra, grows]))), Some(look)), self.box_class.as_deref())
    }

    fn ink(&self) -> &'static str {
        if self.look.has("cart") {
            "text-inherit dark:text-inherit"
        } else if self.look.has("terminal") {
            "font-mono text-emerald-300 dark:text-emerald-300"
        } else if self.look.has("crystal") {
            "text-inherit dark:text-inherit"
        } else {
            "text-stone-900 dark:text-white"
        }
    }

    fn text(&self) -> String {
        let size = match self.shape() {
            "hero" => cx(&["font-bold tracking-tight", self.look.pick(HERO)]),
            "dial" => cx(&["font-bold tracking-tight", self.look.pick(DIAL_TEXT)]),
            "drum" => self.look.pick(DRUM_TEXT).into(),
            _ => String::new(),
        };
        crate::tw(&cx(&["font-semibold tabular-nums", self.ink(), &size]), self.input_class.as_deref())
    }

    pub fn input_classes(&self) -> String {
        crate::tw(&cx(&[crate::kit::field::CONTROL, "caret-stone-900 dark:caret-white"]), Some(&self.text()))
    }

    pub fn face_class(&self, zone: Option<&str>) -> String {
        let paint = match zone {
            Some("bad") => "text-red-600 dark:text-red-400",
            Some(_) => "text-amber-700 dark:text-amber-400",
            None => "",
        };
        crate::tw(&cx(&["ot-nm-f", &self.text()]), Some(paint))
    }

    pub fn mirror_class(&self) -> String {
        crate::tw("ot-nm-m", Some(&self.text()))
    }

    pub fn button_classes(&self, up: bool) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let round = self.look.radius == Some(Radius::Full);
        let soft = cx(&["rounded-full pointer-coarse:size-11", tone.soft]);
        let place = match self.shape() {
            "split" | "row" => cx(&[self.look.pick(ROUND), &soft]),
            "hero" => cx(&["rounded-full [&_svg]:!size-6", self.look.pick(HERO_BUTTON), tone.soft]),
            "dial" => cx(&["size-8 rounded-full pointer-coarse:size-11", tone.soft]),
            "drum" => "sr-only".into(),
            "vertical" => cx(&["h-10 w-full", if up { "rounded-t-[inherit]" } else { "rounded-b-[inherit]" }]),
            "arrows" => cx(&["min-h-0 flex-1", self.look.pick(HALF_WIDTH), if self.look.has("tailed") { "" } else if up { "rounded-tr-[inherit]" } else { "rounded-br-[inherit]" }, "[&_svg]:!size-3.5"]),
            "cart" => cx(&["h-full min-w-0 self-stretch rounded-[inherit] text-inherit hover:bg-black/10 hover:text-inherit dark:text-inherit dark:hover:bg-black/10 dark:hover:text-inherit", self.look.pick(STEP_WIDTH)]),
            _ if round => cx(&["rounded-full", self.look.pick(INSET)]),
            shape => cx(&["self-stretch", self.look.pick(STEP_WIDTH), if up && self.look.has("tailed") { "" } else if up { "rounded-r-[inherit]" } else if shape == "stacked" { "" } else { "rounded-l-[inherit]" }]),
        };
        crate::tw(&crate::tw(&cx(&[STEP_BUTTON, FOCUS_RING, "focus-visible:-outline-offset-2", tone.focus]), Some(&place)), self.button_class.as_deref())
    }

    pub fn add_class(&self) -> String {
        crate::tw(&self.button_classes(true), Some("flex w-auto min-w-0 items-center justify-center px-3 font-semibold"))
    }

    pub fn preset_class(&self, on: bool) -> String {
        let tone = self.look.tone_or(Color::Primary);
        crate::tw(&cx(&[PRESET, tone.focus]), Some(if on { tone.solid } else { "" }))
    }

    pub fn later(&self) -> String {
        let mut all = cx(&[message_class("bad"), message_class("good"), message_class("warn"), self.tint(Some("bad")), self.tint(Some("warn")), &self.face_class(Some("bad")), crate::kit::button::SPINNER]);
        if self.look.has("undo") || self.look.has("reset") {
            all = cx(&[&all, crate::kit::entry::TOOL]);
        }
        if self.look.has("tick") {
            all = cx(&[&all, TICK]);
        }
        if self.before.is_some() {
            all =cx(&[&all, BADGE, WORSE, BETTER]);
        }
        if self.presets.is_some() {
            all = cx(&[&all, &self.preset_class(true)]);
        }
        all
    }

    pub fn tint(&self, zone: Option<&str>) -> &'static str {
        match zone {
            Some("bad") => "text-red-500 dark:text-red-400",
            Some(_) => "text-amber-500 dark:text-amber-400",
            None => self.look.tone_or(Color::Primary).text,
        }
    }

    pub fn side(&self) -> Option<&'static str> {
        matches!(self.shape(), "stacked" | "arrows").then_some("start")
    }

    pub fn well_class(&self) -> String {
        let pad = match self.shape() {
            "stacked" | "arrows" => "px-3",
            "vertical" => "w-full px-1.5 py-2",
            "hero" => "px-1 [--ot-nk:1.5rem]",
            "split" | "row" => "min-w-10 px-1",
            "dial" | "drum" => "",
            _ => "px-2",
        };
        let low = if self.named_inside() { "pt-4" } else { "" };
        let text = self.text();
        let sizes: Vec<&str> = text.split(' ').filter(|class| class.rsplit(':').next().is_some_and(|name| name.starts_with("text-"))).collect();
        cx(&["ot-nm-well", if self.scrubs() { "ot-nm-grab" } else { "" }, pad, low, &sizes.join(" ")])
    }

    pub fn scrubs(&self) -> bool {
        self.look.has("scrub") && !matches!(self.shape(), "dial" | "drum")
    }

    pub fn sheet(&self) -> String {
        let frame = self.frame();
        let mut all = String::new();
        if frame.marks().is_some() || frame.name_place().is_some() || self.look.has("slider") || self.look.has("tick") {
            all.push_str(&frame.sheet());
        }
        all.push_str(CORE);
        match self.shape() {
            "cart" => all.push_str(CART),
            "dial" => all.push_str(DIALS),
            "drum" => all.push_str(DRUMS),
            _ => {}
        }
        all
    }

    pub fn live(&self, plan: &Plan, value: f64, memo: &Memo, scope: &str) -> String {
        let (prefix, suffix) = plan.affixes();
        let after = memo.draft.as_ref().and_then(|draft| plan.answer(draft, value)).or(suffix).unwrap_or_default();
        let front = wide(&prefix.unwrap_or_default());
        let shown = match &memo.draft {
            Some(draft) if !draft.is_empty() => wide(draft) + 0.3,
            None if !value.is_nan() => wide(&if memo.focused { plan.spell(value) } else { plan.short(value) }),
            _ => wide(self.placeholder.as_deref().unwrap_or_default()) + 0.3,
        };
        let drum = self.shape() == "drum";
        let room = if drum { plan.around(value).iter().map(|(_, text, _)| wide(text)).fold(shown, f64::max) } else { shown }.max(1.0);
        let below = self.shape() == "dial" && room > 4.0 && !after.is_empty();
        let sides = front + if below { 0.0 } else { wide(&after) };
        let gaps = if !drum { 0.5 } else if sides > 0.0 { 2.6 } else { 1.0 };
        let fit = format!("{scope} :is(.ot-nm-well,.ot-nm-drum,.ot-nm-reel){{--ot-nw:{room:.2};--ot-nx:calc(var(--ot-na)*{:.2} + {gaps}rem)}}", if drum { sides * 2.0 } else { sides });
        match self.shape() {
            "dial" => {
                let under = if below { format!("{scope} .ot-nm-num~.ot-nm-a{{grid-area:2/2;justify-self:center;line-height:1}}") } else { String::new() };
                format!("{fit}{under}{scope}{{--ot-ns:{}px}}{scope} .ot-nm-dial{{--ot-nl:{:.3}}}", plan.size, plan.level(value))
            }
            "drum" => format!("{fit}{scope}{{--ot-nr:{}px;--ot-nd:{:.1}}}", plan.row, memo.pull.map_or(0.0, |pull| pull.rest)),
            _ if self.folds() => {
                let high = self.look.pick(if self.named_inside() { HIGH_NAMED } else { HIGH });
                let extras = 1.5 + if self.units.is_some() { 5.0 } else { 0.0 } + if self.icon.is_some() { 2.25 } else { 0.0 } + if self.look.has("tick") { 2.25 } else { 0.0 };
                format!("{fit}{scope} .ot-nm-flex{{--ot-nh:calc({high}rem - 2px);--ot-nm:calc(var(--ot-na)*{sides:.2} + {:.2}rem)}}", high * 2.0 + extras + room * 0.625)
            }
            _ => fit,
        }
    }

    pub fn keyboard(&self, plan: &Plan) -> &'static str {
        if self.look.has("math") || plan.units.is_some() || (plan.low < 0.0 && plan.low > f64::MIN) {
            "text"
        } else if plan.places == Some(0) || (plan.whole && plan.units.is_none()) {
            "numeric"
        } else {
            "decimal"
        }
    }
}

props! {
    Steppair [
        "disabled", "required", "underline", "readonly", "push", "stacked", "arrows", "split", "percent", "grouped", "indian", "comma", "compact", "scrub", "snap", "haptic", "sound", "nullable", "unlimited",
    ] {
        label: String,
        hint: String,
        error: String,
        from_label: String,
        to_label: String,
        from: Num,
        to: Num,
        min: Num,
        max: Num,
        step: Num,
        gap: Num,
        unit: String,
        prefix: String,
        suffix: String,
        currency: String,
        decimals: Num,
        name: String,
        settle: Tell,
        label_class: String,
        box_class: String,
    }
}

impl<N> Steppair<N> {
    pub fn start(&self) -> (f64, f64) {
        let low = self.from.or(self.min).map_or(0.0, Num::get);
        (low, self.to.or(self.max).map_or(low + self.apart(), Num::get))
    }

    pub fn apart(&self) -> f64 {
        self.gap.map_or(0.0, |gap| gap.get().max(0.0))
    }

    pub fn one(&self, upper: bool, low: f64, high: f64) -> Stepper<N> {
        let push = self.look.has("push");
        let (min, max) = (self.min.map(Num::get), self.max.map(Num::get));
        let inner = |edge: Option<f64>, other: f64, most: bool| {
            let room = if push { None } else { Some(other).filter(|other| other.is_finite()) };
            match (edge, room) {
                (Some(edge), Some(room)) => Some(Num(if most { edge.min(room) } else { edge.max(room) })),
                (edge, room) => edge.or(room).map(Num),
            }
        };
        let gap = self.apart();
        let shrink = |edge: Option<f64>, by: f64| edge.map(|edge| edge + by);
        Stepper {
            look: Look { class: None, id: None, ..self.look.clone() },
            label: Some(if upper { self.to_label.clone().unwrap_or_else(|| "To".into()) } else { self.from_label.clone().unwrap_or_else(|| "From".into()) }),
            min: if upper { inner(shrink(min, gap), low + gap, false) } else { min.map(Num) },
            max: if upper { max.map(Num) } else { inner(shrink(max, -gap), high - gap, true) },
            step: self.step,
            unit: self.unit.clone(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
            currency: self.currency.clone(),
            decimals: self.decimals,
            name: self.name.as_ref().map(|name| format!("{name}_{}", if upper { "to" } else { "from" })),
            box_class: self.box_class.clone(),
            error: self.error.as_ref().map(|_| String::new()),
            ..Stepper::default()
        }
    }

    pub fn meet(&self, upper: bool, value: f64, other: f64) -> Option<f64> {
        let gap = self.apart();
        let wanted = if upper { value - gap } else { value + gap };
        (self.look.has("push") && value.is_finite() && other.is_finite() && if upper { other > wanted } else { other < wanted }).then_some(wanted)
    }
}

props! {
    Stepgroup ["disabled", "readonly", "haptic", "sound", "scrub", "plain"] {
        label: String,
        hint: String,
        error: String,
        rows: Picks,
        columns: Strs,
        values: Nums,
        total: Num,
        min: Num,
        max: Num,
        step: Num,
        name: String,
        settle: Tell,
        label_class: String,
    }
}

impl<N> Stepgroup<N> {
    pub fn wide(&self) -> usize {
        self.columns.as_ref().map_or(1, |all| all.len().max(1))
    }

    pub fn start(&self) -> Vec<f64> {
        let count = self.rows.as_ref().map_or(0, |rows| rows.0.len()) * self.wide();
        (0..count).map(|at| self.values.as_ref().and_then(|all| all.0.get(at).copied()).unwrap_or_else(|| self.min.map_or(0.0, Num::get))).collect()
    }

    pub fn one(&self, row: &Choice, column: Option<&str>, value: f64, used: f64, at: usize) -> Stepper<N> {
        let room = self.total.map(|total| (value + total.get() - used).max(value));
        let most = match (self.max.map(Num::get), room) {
            (Some(max), Some(room)) => Some(max.min(room)),
            (max, room) => max.or(room),
        };
        let mut look = Look { class: column.map(|_| "w-max".into()), id: None, ..self.look.clone() };
        look.words.push(if column.is_some() { "split" } else { "row" });
        if column.is_some() {
            look.words.push("hide_label");
        }
        Stepper {
            look,
            label: Some(column.map_or_else(|| row.text.clone(), |column| format!("{}, {column}", row.text))),
            note: row.hint.clone().filter(|_| column.is_none()),
            icon: row.icon.clone().filter(|_| column.is_none()),
            min: Some(self.min.unwrap_or(Num(0.0))),
            max: most.map(Num),
            step: self.step,
            name: self.name.as_ref().map(|name| format!("{name}_{at}")),
            ..Stepper::default()
        }
    }

    pub fn count(&self, used: f64) -> Option<(String, f64, bool)> {
        let total = self.total?.get();
        Some((format!("{} of {}", crate::kit::number(used), crate::kit::number(total)), (used / total.max(f64::EPSILON) * 100.0).clamp(0.0, 100.0), used >= total))
    }
}

#[macro_export]
macro_rules! stepper {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        let __state = $b;
        let __grain = $crate::kit::numeric::grain(__state.get());
        let __read: ::std::rc::Rc<dyn Fn() -> f64> = ::std::rc::Rc::new(move || $crate::kit::numeric::Step::to_f64(__state.get()));
        let __write: ::std::rc::Rc<dyn Fn(f64)> = ::std::rc::Rc::new(move |__new: f64| __state.set($crate::kit::numeric::Step::from_f64(__new)));
        $crate::__nm_menu!($o $p $a __read __write __grain)
    }};
    (@view $p:ident $a:tt [] $o:tt) => {{
        let __state: State<f64> = state($p.first_value());
        let __read: ::std::rc::Rc<dyn Fn() -> f64> = ::std::rc::Rc::new(move || __state.get());
        let __write: ::std::rc::Rc<dyn Fn(f64)> = ::std::rc::Rc::new(move |__new: f64| __state.set(__new));
        $crate::__nm_menu!($o $p $a __read __write (false, f64::INFINITY))
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start stepper Stepper; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start stepper Stepper; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __nm_menu {
    ([] $($n:tt)*) => { $crate::__stepper!([] $($n)*) };
    ([menu $($o:tt)*] $($n:tt)*) => { $crate::__stepper!([menu] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __nm_face {
    ($cells:expr) => {
        $cells.into_iter().map(|__cell: $crate::kit::numeric::Cell| {
            let __new = __cell.fresh.then_some("true");
            keyed(__cell.key, match __cell.place {
                ::core::option::Option::Some(__place) => span![class: "ot-nm-d", data-p: __place.to_string(), data-new: __new, i![__cell.text]],
                ::core::option::Option::None => span![class: (__cell.text == "∞").then_some("ot-nm-inf"), data-new: __new, __cell.text],
            })
        }).collect::<::std::vec::Vec<Node>>()
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __nm_engine {
    ($p:ident $id:ident $read:ident $write:ident $plan_now:ident $memo:ident) => {{
        let (__settle, __limit) = ($p.settle.take(), $p.limit.take());
        let __wait = $p.wait.map_or(400, |__wait| __wait.get().max(0.0) as u32);
        let __ticks = keep(0u32);
        let (__haptic, __sound) = ($p.look.has("haptic"), $p.look.has("sound"));
        let (__read, __write, __id) = (::std::rc::Rc::clone(&$read), ::std::rc::Rc::clone(&$write), $id.clone());
        let __do: ::std::rc::Rc<dyn Fn($crate::kit::numeric::Act)> = ::std::rc::Rc::new(move |__act| {
            let ::core::option::Option::Some(__plan) = $plan_now.get() else { return };
            let __was = $memo.get();
            let mut __next = __was.clone();
            let __done = __plan.act(&mut __next, __read(), __act);
            if __next != __was {
                $memo.set(__next);
            }
            if __haptic && (__done.value.is_some() || __done.hit.is_some()) {
                vibrate::pulse(if __done.hit.is_some() { 30 } else { 8 });
            }
            if __sound && (__done.value.is_some() || __done.hit.is_some()) {
                audio::play(&audio::Tone { frequency: if __done.hit.is_some() { 220.0 } else { 880.0 }, milliseconds: 25, volume: 0.05, ..::core::default::Default::default() });
            }
            if let ::core::option::Option::Some(__new) = __done.value {
                __write(__new);
                if let ::core::option::Option::Some(__settle) = __settle.clone() {
                    let __mine = __ticks.get().wrapping_add(1);
                    __ticks.set(__mine);
                    let __read = ::std::rc::Rc::clone(&__read);
                    timer::after(__wait, move || if __ticks.get() == __mine { __settle(__plan.plain(__read())) });
                }
            }
            if let (::core::option::Option::Some(__side), ::core::option::Option::Some(__limit)) = (__done.hit, &__limit) {
                __limit(__side.to_string());
            }
            if __done.focus {
                page::focus(&__id);
                page::select(&__id);
            }
        });
        __do
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stepper {
    ($menu:tt $p:ident [] $read:ident $write:ident $grain:expr) => {{
        #[allow(unused_mut)]
        fn __draw(mut __p: $crate::kit::Stepper<Node>, __read: ::std::rc::Rc<dyn Fn() -> f64>, __write: ::std::rc::Rc<dyn Fn(f64)>, __grain: (bool, f64)) -> Node {
            $crate::__stepper!(@draw $menu __p [] __read __write __grain)
        }
        __draw($p, $read, $write, $grain)
    }};
    ($menu:tt $p:ident $a:tt $read:ident $write:ident $grain:expr) => { $crate::__stepper!(@draw $menu $p $a $read $write $grain) };
    (@draw $menu:tt $p:ident [$($a:tt)*] $read:ident $write:ident $grain:expr) => {$crate::kit::entry::stage(|| {
        let __uid = uid();
        let __id = $p.look.id_with("stepper", &__uid);
        let __value: f64 = $read();
        let __base = keep($p.first_unit());
        let __unit: State<::std::string::String> = state(__base.get());
        let __unit_now = __unit.get();
        $p.list_units();
        let __first = keep(__value);
        let mut __plan = $p.plan($grain, &__base.get(), &__unit_now);
        __plan.start_from(__first.get());
        let __plan = ::std::rc::Rc::new(__plan);
        let __plan_now = keep(::core::option::Option::<::std::rc::Rc<$crate::kit::numeric::Plan>>::None);
        __plan_now.set(::core::option::Option::Some(::std::rc::Rc::clone(&__plan)));
        let __memo: State<$crate::kit::numeric::Memo> = state($crate::kit::numeric::Memo::default());
        let __now = __memo.get();
        let __do = $crate::kit::entry::stage(|| $crate::__nm_engine!($p __id $read $write __plan_now __memo));
        {
            let __do = ::std::rc::Rc::clone(&__do);
            let __live = !::core::matches!(__now.run, $crate::kit::numeric::Run::Still);
            effect_with_cleanup(__live, move || {
                let __ticking = __live.then(|| timer::every(40, move || __do($crate::kit::numeric::Act::Tick)));
                move || if let ::core::option::Option::Some(__ticking) = __ticking { __ticking.stop() }
            });
        }
        let (__off, __still, __busy) = ($p.off(), $p.look.has("readonly"), $p.busy());
        let __frozen = __plan.is_frozen();
        let __shape = $p.shape();
        let __zone = __plan.zone(__value);
        let __scope = ::std::format!("[data-nm=\"{__id}\"]");
        let __drafting = __now.draft.is_some();
        let __text = __plan.spell(__value);
        let __faced = if __now.focused { __text.clone() } else { __plan.short(__value) };
        let __rolls = keep($crate::kit::numeric::Rolls::default());
        let mut __turned = __rolls.get();
        let __cells = __turned.turn(__value, &__faced, __plan.point());
        let mut __live_sheet = $p.live(&__plan, __value, &__now, &__scope);
        __live_sheet.push_str(&__turned.rules(&::std::format!("{__scope} .ot-nm-num")));
        __rolls.set(__turned);
        let __sum_rolls = keep($crate::kit::numeric::Rolls::default());
        let __total: ::core::option::Option<Node> = $p.total(__value).map(|(__each, __sum, __words)| {
            let mut __turned = __sum_rolls.get();
            let __cells = __turned.turn(__sum, &__words, __plan.point());
            __live_sheet.push_str(&__turned.rules(&::std::format!("{__scope} .ot-nm-total")));
            __sum_rolls.set(__turned);
            div![class: $crate::kit::numeric::TOTAL, span![__each], span![class: $crate::kit::numeric::TOTAL_SUM, span![class: "sr-only", ::std::format!("Total {__words}")], span![class: "ot-nm-total ot-nm-f leading-normal", aria-hidden: "true", $crate::__nm_face!(__cells)]]]
        });
        let __says = $p.says(&__plan, __value, &__now);
        let __bad = $p.error.is_some();
        let __hint_id = __says.as_ref().filter(|(_, __words)| !__words.is_empty()).map(|_| ::std::format!("{__id}-hint"));
        let __label = $p.label.take();
        let __required = $p.look.has("required");
        let (__prefix, __suffix) = __plan.affixes();
        let __mirror = __now.draft.clone().or_else(|| __value.is_nan().then(::std::string::String::new));
        let __show = if __mirror.is_some() { "text" } else { "face" };
        let __placeholder = $p.placeholder.take();
        let __input = {
            let (__typing, __keyed, __kept, __in, __out) = (::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do));
            let (__plan_keys, __enter, __read_enter) = (::std::rc::Rc::clone(&__plan), $p.enter.take(), ::std::rc::Rc::clone(&$read));
            let (__select, __id_focus) = ($p.look.has("select_all"), __id.clone());
            let [__low, __high] = __plan.limits();
            $crate::__join!(input![
                class: $p.input_classes(), id: __id.clone(), "type": "text", "inputmode": $p.keyboard(&__plan), "autocomplete": "off", "spellcheck": "false", "size": "1",
                value: __now.draft.clone().unwrap_or_else(|| __text.clone()), placeholder: __placeholder.clone().unwrap_or_else(|| " ".into()),
                role: "spinbutton", aria-valuenow: __plan.read_out(__value), aria-valuemin: __low, aria-valuemax: __high, aria-valuetext: __plan.words(__value),
                disabled: __off, readonly: __still || __busy, required: __required, autofocus: $p.look.has("autofocus"), "enterkeyhint": "done",
                aria-invalid: __bad.then_some("true"), aria-describedby: __hint_id.clone(), aria-busy: __busy.then_some("true"),
                aria-label: if __label.is_none() { ::core::option::Option::Some("Number") } else { ::core::option::Option::None },
                oninput: move |__e: Event| __typing($crate::kit::numeric::Act::Type(__e.value)),
                onchange: move |_: Event| __kept($crate::kit::numeric::Act::Keep),
                onfocus: move |_: Event| {
                    __in($crate::kit::numeric::Act::Focus);
                    if __select {
                        page::select(&__id_focus);
                    }
                },
                onblur: move |_: Event| __out($crate::kit::numeric::Act::Blur),
                onkeydown: move |__e: Event| {
                    if __e.key == "Enter" {
                        let (__do, __enter, __read, __plan) = (::std::rc::Rc::clone(&__keyed), __enter.clone(), ::std::rc::Rc::clone(&__read_enter), ::std::rc::Rc::clone(&__plan_keys));
                        timer::after(0, move || {
                            __do($crate::kit::numeric::Act::Keep);
                            if let ::core::option::Option::Some(__enter) = __enter {
                                __enter(__plan.plain(__read()));
                            }
                        });
                    } else if let ::core::option::Option::Some(__act) = __plan_keys.key(&__e.key, $crate::kit::numeric::Pace::of(__e.shift, __e.alt), __e.ctrl || __e.meta, __drafting) {
                        __keyed(__act);
                    }
                },
            ]; $($a)*)
        };
        let __point = |__e: &Event| $crate::kit::numeric::Point { x: __e.x, y: __e.y, time: time::now() };
        let __pulling = __now.pull.as_ref().map(|__pull| ::std::format!("{:?}", __pull.grip));
        let __gripped = |__node: Node, __grip: $crate::kit::numeric::Grip| -> Node {
            let (__down, __move, __up, __gone) = (::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do));
            $crate::__join!(__node;
                onpointerdown: move |__e: Event| if __e.button == 0 { __down($crate::kit::numeric::Act::Down(__grip, __point(&__e), __e.offset_x, __e.offset_y)) },
                onpointermove: move |__e: Event| if __e.buttons != 0 { __move($crate::kit::numeric::Act::Move(__point(&__e), $crate::kit::numeric::Pace::of(__e.shift, __e.alt))) },
                onpointerup: move |__e: Event| __up($crate::kit::numeric::Act::Up(__point(&__e))),
                onpointercancel: move |__e: Event| __gone($crate::kit::numeric::Act::Up(__point(&__e))),
            )
        };
        let __cover: ::core::option::Option<Node> = __pulling.clone().map(|__grip| {
            let (__move, __up) = (::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do));
            span![class: "ot-nm-cover", data-grip: __grip, aria-hidden: "true",
                onpointermove: move |__e: Event| __move(if __e.buttons == 0 { $crate::kit::numeric::Act::Up(__point(&__e)) } else { $crate::kit::numeric::Act::Move(__point(&__e), $crate::kit::numeric::Pace::of(__e.shift, __e.alt)) }),
                onpointerup: move |__e: Event| __up($crate::kit::numeric::Act::Up(__point(&__e))),
            ]
        });
        let __well = {
            let (__roll, __id_well, __wheels) = (::std::rc::Rc::clone(&__do), __id.clone(), !$p.look.has("nowheel"));
            let __guess = __now.draft.as_ref().and_then(|__draft| __plan.answer(__draft, __value));
            let __node = div![class: $p.well_class(), data-side: $p.side(),
                onwheel: move |__e: Event| if __wheels { __roll($crate::kit::numeric::Act::Roll(if __e.delta_y == 0.0 { __e.delta_x } else { __e.delta_y }, $crate::kit::numeric::Pace::of(__e.shift, __e.alt))) },
                onclick: move |_: Event| page::focus(&__id_well),
                __prefix.map(|__prefix| span![class: $crate::kit::numeric::AFFIX, __prefix]),
                div![class: "ot-nm-num", data-show: __show,
                    span![class: $p.face_class(__zone), aria-hidden: "true", $crate::__nm_face!(__cells)],
                    __mirror.map(|__words| span![class: $p.mirror_class(), aria-hidden: "true", if __words.is_empty() { __placeholder.clone().unwrap_or_default() } else { __words }]),
                    __input,
                ],
                __guess.map_or_else(|| __suffix.map(|__suffix| span![class: $crate::kit::numeric::AFFIX, __suffix]), |__guess| ::core::option::Option::Some(span![class: $crate::kit::numeric::AFFIX, role: "status", __guess])),
            ];
            if $p.scrubs() && !__now.focused { __gripped(__node, $crate::kit::numeric::Grip::Scrub) } else { __node }
        };
        let __button = |__up: bool, __class: ::std::string::String, __icon: ::std::string::String, __more: ::core::option::Option<Node>, __edge: bool| -> Node {
            let (__click, __hold, __free, __leave, __gone) = (::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__do));
            let __spins = __busy && __now.up == __up;
            button![class: __class, "type": "button", "tabindex": (__shape != "cart").then_some("-1"), aria-label: if __up { "Increase" } else { "Decrease" }, aria-controls: __id.clone(),
                disabled: __off, aria-disabled: (__edge || __frozen).then_some("true"),
                onclick: move |__e: Event| __click($crate::kit::numeric::Act::Click(__up, $crate::kit::numeric::Pace::of(__e.shift, __e.alt))),
                onpointerdown: move |__e: Event| if __e.button == 0 { __hold($crate::kit::numeric::Act::Hold(__up)) },
                onpointerup: move |_: Event| __free($crate::kit::numeric::Act::Free(true)),
                onpointerleave: move |_: Event| __leave($crate::kit::numeric::Act::Free(false)),
                onpointercancel: move |_: Event| __gone($crate::kit::numeric::Act::Free(false)),
                if __spins { span![class: $crate::kit::button::SPINNER, aria-hidden: "true"] } else { markup(__icon) },
                __more,
            ]
        };
        let (__at_floor, __at_top) = (__plan.at_floor(__value), __plan.at_top(__value));
        let (__less_icon, __more_icon) = if __shape == "arrows" { ($crate::icons::chevron_down().to_string(), $crate::icons::chevron_up().to_string()) } else { ($crate::icons::minus().to_string(), $crate::icons::plus().to_string()) };
        let mut __tools: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for (__on, __name, __icon, __act) in [
            ($p.look.has("undo") && !__now.past.is_empty(), "Undo", $crate::icons::undo().to_string(), $crate::kit::numeric::Act::Undo),
            ($p.look.has("reset") && __value != __plan.starts_at(), "Reset", $crate::icons::rotate_ccw().to_string(), $crate::kit::numeric::Act::Reset),
            ($p.look.has("unlimited"), if __plan.endless(__value) { "Set a limit" } else { "Unlimited" }, $crate::icons::infinity().to_string(), $crate::kit::numeric::Act::Endless),
        ] {
            if __on && !__frozen {
                let __do = ::std::rc::Rc::clone(&__do);
                __tools.push(keyed(__name, button![class: $crate::kit::cx(&["ot-nm-tool", $crate::kit::entry::TOOL]), "type": "button", aria-label: __name, "title": __name, onclick: move |_: Event| __do(__act.clone()), markup(__icon)]));
            }
        }
        let __shown = __plan.plain(__value);
        let __put: ::std::rc::Rc<dyn Fn(::std::string::String, bool)> = ::std::rc::Rc::new(|_, _| {});
        let (__units, _) = $crate::__menus!($menu $p __id __frozen __put __unit __unit_now __shown);
        let __frame = $p.frame();
        let __place = __frame.name_place();
        let __star = || __required.then(|| span![class: "text-red-500", aria-hidden: "true", "*"]);
        let __badge = $p.change(&__plan, __value).map(|(__class, __words, __spoken)| span![class: __class, span![aria-hidden: "true", __words], span![class: "sr-only", __spoken]]);
        let __tip: ::core::option::Option<Node> = $p.tip.take().map(|__tip| button![
            class: "group/button relative inline-grid size-5 shrink-0 cursor-help place-items-center rounded-full text-stone-500 focus-visible:outline-2 dark:text-stone-400 [&_svg]:size-3.5", "type": "button", aria-label: __tip.clone(),
            markup($crate::icons::info().to_string()), span![class: $crate::kit::button::TIP, aria-hidden: "true", __tip],
        ]);
        let __corner = $p.corner.take().or_else(|| $p.look.has("optional").then(|| "Optional".into()));
        let __scrubs = $p.scrubs();
        let __add_text = $p.add_text.take();
        let __named = |__words: ::std::string::String| -> Node {
            let __node = label![class: $crate::kit::cx(&[&__frame.label_classes(), if __scrubs { "ot-nm-grab" } else { "" }]), "for": __id.clone(), __words, __star()];
            if __scrubs { __gripped(__node, $crate::kit::numeric::Grip::Scrub) } else { __node }
        };
        let (__head, __inner): (::core::option::Option<Node>, ::core::option::Option<Node>) = match (__label, __place) {
            (::core::option::Option::Some(__words), ::core::option::Option::Some(__place)) => (__badge, ::core::option::Option::Some(label![class: __frame.name_class(), "for": __id.clone(), data-name: __place, data-up: (__place == "inset").then_some("true"), __words, __star()])),
            (::core::option::Option::Some(__words), ::core::option::Option::None) => (::core::option::Option::Some(div![class: if $p.look.has("hide_label") { "sr-only" } else { "flex min-w-0 max-w-full flex-wrap items-center gap-1.5" },
                __named(__words), __tip, __badge, __corner.map(|__corner| span![class: $crate::kit::entry::ASIDE, __corner])]), ::core::option::Option::None),
            _ => (__badge, ::core::option::Option::None),
        };
        let __outer = |__well: Node| div![class: "ot-nm-outer ot-well", __well, __inner, ::std::mem::take(&mut __tools)];
        let __parts: ::std::vec::Vec<Node> = $crate::kit::entry::stage(|| match __shape {
            "dial" => ::std::vec![div![class: $crate::kit::cx(&["ot-nm-dial [--ot-n1:#fff] [--ot-n2:#e7e5e4] [--ot-n3:#fff] [--ot-nt:rgb(28_25_23/0.13)] dark:[--ot-n1:#44403c] dark:[--ot-n2:#1c1917] dark:[--ot-n3:rgb(255_255_255/0.18)] dark:[--ot-nt:rgb(255_255_255/0.16)]", $p.tint(__zone)]),
                span![class: "ot-nm-ticks", aria-hidden: "true"], span![class: "ot-nm-ring", aria-hidden: "true"], span![class: "ot-nm-knob", aria-hidden: "true"], span![class: "ot-nm-hand", aria-hidden: "true"],
                __gripped(span![class: "ot-nm-hit", aria-hidden: "true"], $crate::kit::numeric::Grip::Dial),
                __well,
                div![class: "absolute inset-x-0 -bottom-1 flex justify-center gap-2", __button(false, $p.button_classes(false), __less_icon, ::core::option::Option::None, __at_floor), __button(true, $p.button_classes(true), __more_icon, ::core::option::Option::None, __at_top)],
            ]],
            "drum" => ::std::vec![
                div![class: $crate::kit::cx(&["ot-nm-drum", &$p.face_class(__zone).replace("ot-nm-f", "")]),
                    span![class: "ot-nm-band bg-stone-900/[0.06] dark:bg-white/10", aria-hidden: "true"],
                    div![class: "ot-nm-reel", aria-hidden: "true", __plan.around(__value).into_iter().map(|(__far, __words, _)| keyed(__words.clone(), span![class: "ot-nm-o", data-k: __far.to_string(), __words])).collect::<::std::vec::Vec<Node>>()],
                    __gripped(span![class: "ot-nm-hit", aria-hidden: "true"], $crate::kit::numeric::Grip::Drum),
                    __well,
                ],
                __button(false, $p.button_classes(false), __less_icon, ::core::option::Option::None, __at_floor), __button(true, $p.button_classes(true), __more_icon, ::core::option::Option::None, __at_top),
            ],
            "cart" => {
                let __empty = !(__value > 0.0) && !__drafting && !__now.focused;
                let __bins = __plan.next(__value, false, $crate::kit::numeric::Pace::One, ::core::option::Option::None).0 <= 0.0;
                let __words = __add_text.unwrap_or_else(|| "Add".into());
                ::std::vec![
                    span![class: "ot-nm-fold self-stretch", data-shut: __empty.to_string(), span![class: "flex rounded-[inherit]", __button(false, $p.button_classes(false), if __bins { $crate::icons::trash().to_string() } else { __less_icon }, ::core::option::Option::None, false), __outer(__well)]],
                    __button(true, $p.add_class(), __more_icon, ::core::option::Option::Some(span![class: "ot-nm-fold", data-shut: (!__empty).to_string(), span![class: "whitespace-nowrap pl-1.5 text-sm", __words]]), __at_top),
                ]
            }
            __shape => {
                let __less = __button(false, $p.button_classes(false), __less_icon, ::core::option::Option::None, __at_floor);
                let __more = __button(true, $p.button_classes(true), __more_icon, ::core::option::Option::None, __at_top);
                let __well = __outer(__well);
                match __shape {
                    "stacked" => ::std::vec![__well, __less, __more],
                    "arrows" => ::std::vec![__well, span![class: "ot-nm-pair flex flex-col self-stretch divide-y divide-stone-900/10 rounded-r-[inherit] dark:divide-white/10", __more, __less]],
                    "vertical" => ::std::vec![__more, __well, __less],
                    _ => ::std::vec![__less, __well, __more],
                }
            }
        });
        let (__icon, __extra) = ($p.icon.take(), ::std::mem::take(&mut $p.kids));
        let (__box_icon, __row_icon) = if __shape == "row" { (::core::option::Option::None, __icon) } else { (__icon, ::core::option::Option::None) };
        let __ticked = $p.look.has("tick") && __says.as_ref().is_some_and(|(__tone, _)| *__tone == "good");
        let __box = div![class: $p.box_class(), role: "group", data-entry: __frame.marks(), data-state: __says.as_ref().map(|(__tone, _)| *__tone).filter(|__tone| *__tone == "good" || (*__tone == "warn" && __zone.is_some())),
            $crate::__bits!(__frame.layers()),
            $crate::__icon!(__box_icon, $crate::kit::cx(&["ot-icon border-0 pl-3", $crate::kit::field::SLOT])),
            __parts,
            __ticked.then(|| span![class: $crate::kit::numeric::TICK, aria-hidden: "true", markup($crate::icons::check().to_string())]),
            __units.map(|__units| div![class: "ot-nm-unit flex items-center border-0 px-3", __units]),
            __extra,
        ];
        let __slide = $p.look.has("slider").then(|| {
            let ([__from, __to, __step, __at], __do, __plan) = (__plan.track(__value), ::std::rc::Rc::clone(&__do), ::std::rc::Rc::clone(&__plan));
            div![class: $crate::kit::cx(&["relative h-4 w-full", $p.tint(__zone)]),
                span![class: "ot-level -mb-px bg-stone-900/10 dark:bg-white/15", aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__plan.level(__value)))],
                input![class: "ot-drag", "type": "range", "form": "", "min": __from, "max": __to, "step": __step, value: __at, disabled: __off || __still, aria-label: "Slide to change", aria-valuetext: __plan.words(__value),
                    oninput: move |__e: Event| if let ::core::result::Result::Ok(__new) = __e.value.parse::<f64>() { __do($crate::kit::numeric::Act::Set(__plan.back(__new))) }],
            ]
        });
        let __adds = $p.adds.take();
        let __quick: ::std::vec::Vec<Node> =$p.picks(&__plan).into_iter().map(|(__words, __new)| {
            let (__do, __on) = (::std::rc::Rc::clone(&__do), __new == __value);
            button![class: $p.preset_class(__on), "type": "button", aria-pressed: __on.to_string(), disabled: __off || __still, onclick: move |_: Event| __do($crate::kit::numeric::Act::Set(__new)), __words]
        }).chain(__adds.into_iter().flat_map(|__all| __all.0).map(|__more| {
            let __do = ::std::rc::Rc::clone(&__do);
            button![class: $p.preset_class(false), "type": "button", disabled: __off || __still, onclick: move |_: Event| __do($crate::kit::numeric::Act::Add(__more)), if __more > 0.0 { ::std::format!("+{}", $crate::kit::number(__more)) } else { $crate::kit::number(__more) }]
        })).collect();
        let __quick = (!__quick.is_empty()).then(|| div![class: if ::core::matches!(__shape, "hero" | "dial" | "drum" | "vertical") { "flex max-w-full flex-wrap justify-center gap-1.5" } else { "flex max-w-full flex-wrap gap-1.5" }, role: "group", aria-label: "Quick choices", __quick]);
        let __message: ::core::option::Option<Node> = __says.filter(|(_, __words)| !__words.is_empty()).map(|(__tone, __words)| p![
            class: $crate::kit::numeric::message_class(__tone),
            id: __hint_id, role: match __tone { "bad" => ::core::option::Option::Some("alert"), "good" | "warn" => ::core::option::Option::Some("status"), _ => ::core::option::Option::None },
            keyed(__words.clone(), span![class: "ot-nm-say inline-block", __words]),
        ]);
        let __note = $p.note.take().map(|__note| p![class: $crate::kit::numeric::NOTE, __note]);
        let __secret = $p.name.take().map(|__name| input!["type": "hidden", name: __name, value: __plan.plain(__value), disabled: __off]);
        let __heard = __now.loud.then(|| __plan.words(__value));
        let __bump = (__now.bumps > 0).then(|| if __now.bumps % 2 == 0 { "even" } else { "odd" });
        let __body: ::std::vec::Vec<Node> = if __shape == "row" {
            ::std::vec![div![class: "flex min-w-0 items-center gap-3", $crate::__icon!(__row_icon, $crate::kit::entry::FACE), div![class: "grid min-w-24 flex-1 gap-0.5", __head, __note], __box]]
        } else {
            [__head, __note, ::core::option::Option::Some(__box)].into_iter().flatten().collect()
        };
        div![class: $p.root_class(), data-nm: __id.clone(), data-bump: __bump, data-edge: if __now.up { "up" } else { "down" }, data-pull: __pulling,
            tag!("style", $p.sheet()), tag!("style", __live_sheet),
            __body, __slide, __total, __quick, __message, __secret, __cover,
            span![class: "sr-only", role: "status", __heard],
            span![hidden: true, aria-hidden: "true", span![class: $p.later()]],
        ]
    }) };
}

#[macro_export]
macro_rules! steppair {
    (@view $p:ident [$($a:tt)*] [$b:expr] $o:tt) => {{
        let (__lo, __hi) = $b;
        $crate::__nm_pair!($p [$($a)*] __lo __hi)
    }};
    (@view $p:ident [$($a:tt)*] [] $o:tt) => {{
        let __start = $p.start();
        let (__lo, __hi): (State<f64>, State<f64>) = (state(__start.0), state(__start.1));
        $crate::__nm_pair!($p [$($a)*] __lo __hi)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start steppair Steppair; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start steppair Steppair; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __nm_pair {
    ($p:ident [$($a:tt)*] $lo:ident $hi:ident) => { $crate::kit::entry::stage(|| {
        let __uid = uid();
        let __pair_id = $p.look.id_with("steppair", &__uid);
        let __grain = $crate::kit::numeric::grain($lo.get());
        let __ends = ($crate::kit::numeric::Step::to_f64($lo.get()), $crate::kit::numeric::Step::to_f64($hi.get()));
        let __pair_hint = $crate::kit::form::hint_id(&__pair_id, &$p.hint, &$p.error);
        let __settle = $p.settle.take();
        let __rule = ::std::rc::Rc::new(::core::mem::take(&mut $p));
        let __one = |__upper: bool| -> Node {
            let mut __props = __rule.one(__upper, __ends.0, __ends.1);
            __props.settle = __settle.clone().map(|__settle| ::std::rc::Rc::new(move |_: ::std::string::String| __settle(::std::format!("{},{}", $crate::kit::numeric::Step::to_f64($lo.get()), $crate::kit::numeric::Step::to_f64($hi.get())))) as $crate::kit::entry::Tell);
            let __read: ::std::rc::Rc<dyn Fn() -> f64> = ::std::rc::Rc::new(move || $crate::kit::numeric::Step::to_f64(if __upper { $hi.get() } else { $lo.get() }));
            let __rule = ::std::rc::Rc::clone(&__rule);
            let __write: ::std::rc::Rc<dyn Fn(f64)> = ::std::rc::Rc::new(move |__new: f64| {
                let (__mine, __other) = if __upper { ($hi, $lo) } else { ($lo, $hi) };
                if let ::core::option::Option::Some(__pushed) = __rule.meet(__upper, __new, $crate::kit::numeric::Step::to_f64(__other.get())) {
                    __other.set($crate::kit::numeric::Step::from_f64(__pushed));
                }
                __mine.set($crate::kit::numeric::Step::from_f64(__new));
            });
            $crate::__stepper!([] __props [$($a)*] __read __write __grain)
        };
        let (__first, __second) = (__one(false), __one(true));
        div![class: __rule.look.finish("grid w-full min-w-0 gap-1.5"), role: "group", aria-labelledby: __rule.label.is_some().then(|| ::std::format!("{__pair_id}-name")), aria-label: __rule.label.is_none().then_some("From and to"), aria-describedby: __pair_hint.clone(),
            __rule.label.clone().map(|__words| span![class: $crate::kit::form::label_classes(&__rule.look, __rule.label_class.as_deref()), id: ::std::format!("{__pair_id}-name"), __words]),
            div![class: "grid min-w-0 grid-cols-[minmax(0,1fr)] items-end gap-3 min-[26rem]:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]", __first, span![class: "hidden h-11 items-center text-stone-400 min-[26rem]:flex [&_svg]:size-4 dark:text-stone-500", aria-hidden: "true", markup($crate::icons::arrow_right().to_string())], __second],
            match (__rule.error.clone(), __rule.hint.clone()) {
                (::core::option::Option::Some(__error), _) => ::core::option::Option::Some(p![class: $crate::kit::field::ERROR, id: __pair_hint, role: "alert", __error]),
                (::core::option::Option::None, ::core::option::Option::Some(__hint)) => ::core::option::Option::Some(p![class: $crate::kit::field::MESSAGE, id: __pair_hint, __hint]),
                _ => ::core::option::Option::None,
            },
        ]
    }) };
}

#[macro_export]
macro_rules! stepgroup {
    (@view $p:ident [$($a:tt)*] [$b:expr] $o:tt) => {{
        let __all = $b;
        $crate::__nm_group!($p [$($a)*] __all)
    }};
    (@view $p:ident [$($a:tt)*] [] $o:tt) => {{
        let __all: State<::std::vec::Vec<f64>> = state($p.start());
        $crate::__nm_group!($p [$($a)*] __all)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start stepgroup Stepgroup; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start stepgroup Stepgroup; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __nm_group {
    ($p:ident [$($a:tt)*] $all:ident) => { $crate::kit::entry::stage(|| {
        let __uid = uid();
        let __group_id = $p.look.id_with("stepgroup", &__uid);
        let __values: ::std::vec::Vec<f64> = $all.with(|__all| __all.iter().map(|__one| $crate::kit::numeric::Step::to_f64(*__one)).collect());
        let __grain = $all.with(|__all| __all.first().map_or((true, f64::INFINITY), |__one| $crate::kit::numeric::grain(*__one)));
        let __used: f64 = __values.iter().filter(|__one| __one.is_finite()).sum();
        let __settle = $p.settle.take();
        let __cell = |__row: &$crate::kit::form::Choice, __column: ::core::option::Option<&str>, __at: usize| -> Node {
            let __value = __values.get(__at).copied().unwrap_or(0.0);
            let mut __props = $p.one(__row, __column, __value, __used, __at);
            __props.settle = __settle.clone().map(|__settle| ::std::rc::Rc::new(move |_: ::std::string::String| __settle($all.with(|__all| __all.iter().map(|__one| $crate::kit::numeric::Step::to_f64(*__one).to_string()).collect::<::std::vec::Vec<_>>().join(",")))) as $crate::kit::entry::Tell);
            let __read: ::std::rc::Rc<dyn Fn() -> f64> = ::std::rc::Rc::new(move || $all.with(|__all| __all.get(__at).map_or(0.0, |__one| $crate::kit::numeric::Step::to_f64(*__one))));
            let __write: ::std::rc::Rc<dyn Fn(f64)> = ::std::rc::Rc::new(move |__new: f64| $all.update(|__all| if let ::core::option::Option::Some(__one) = __all.get_mut(__at) { *__one = $crate::kit::numeric::Step::from_f64(__new) }));
            $crate::__stepper!([] __props [$($a)*] __read __write __grain)
        };
        let (__rows, __columns, __wide) = ($p.rows.clone().unwrap_or_default().0, $p.columns.clone(), $p.wide());
        let __body: Node = match &__columns {
            ::core::option::Option::Some(__columns) => div![class: "max-w-full overflow-x-auto", table![class: "w-full border-collapse text-sm",
                thead![tr![td![class: "p-0"], __columns.iter().map(|__name| th![class: "px-2 pb-2 text-center text-xs font-semibold text-stone-600 dark:text-stone-300", "scope": "col", __name.clone()]).collect::<::std::vec::Vec<Node>>()]],
                tbody![__rows.iter().enumerate().map(|(__at, __row)| tr![class: "border-t border-stone-900/[0.08] dark:border-white/10",
                    th![class: "py-2 pr-3 text-left font-medium text-stone-800 dark:text-stone-200", "scope": "row", __row.text.clone(), __row.hint.clone().map(|__hint| span![class: "block text-xs font-normal text-stone-500 dark:text-stone-400", __hint])],
                    __columns.iter().enumerate().map(|(__near, __name)| td![class: "px-1 py-2", div![class: "flex justify-center", __cell(__row, ::core::option::Option::Some(__name), __at * __wide + __near)]]).collect::<::std::vec::Vec<Node>>(),
                ]).collect::<::std::vec::Vec<Node>>()],
            ]],
            ::core::option::Option::None => div![class: "grid divide-y divide-stone-900/[0.08] dark:divide-white/10", __rows.iter().enumerate().map(|(__at, __row)| div![class: "py-3 first:pt-0 last:pb-0", __cell(__row, ::core::option::Option::None, __at)]).collect::<::std::vec::Vec<Node>>()],
        };
        let __group_hint = $crate::kit::form::hint_id(&__group_id, &$p.hint, &$p.error);
        let __count = $p.count(__used).map(|(__words, __level, __full)| div![class: "grid gap-1.5",
            div![class: "flex items-center justify-between gap-3 text-xs font-medium tabular-nums text-stone-600 dark:text-stone-300", span![role: "status", __words], __full.then(|| span![class: "text-amber-700 dark:text-amber-400", "That is the limit"])],
            span![class: $crate::kit::cx(&["block h-1 overflow-hidden rounded-full bg-stone-900/10 dark:bg-white/15 motion-safe:[&_path]:transition-all motion-safe:[&_path]:duration-500 [&_svg]:!block [&_svg]:!h-full [&_svg]:!w-full [&_svg]:stroke-current", $p.look.tone_or($crate::Color::Primary).text]), aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__level))],
        ]);
        let __frame = if $p.look.has("plain") { "grid w-full min-w-0 gap-3" } else { "grid w-full min-w-0 gap-4 rounded-2xl border border-stone-900/10 bg-white p-4 shadow-sm dark:border-white/10 dark:bg-stone-900" };
        div![class: $p.look.finish(__frame), role: "group", aria-labelledby: $p.label.is_some().then(|| ::std::format!("{__group_id}-name")), aria-label: $p.label.is_none().then_some("Amounts"), aria-describedby: __group_hint.clone(),
            $p.label.take().map(|__words| span![class: $crate::kit::form::label_classes(&$p.look, $p.label_class.as_deref()), id: ::std::format!("{__group_id}-name"), __words]),
            __body, __count,
            match ($p.error.take(), $p.hint.take()) {
                (::core::option::Option::Some(__error), _) => ::core::option::Option::Some(p![class: $crate::kit::field::ERROR, id: __group_hint, role: "alert", __error]),
                (::core::option::Option::None, ::core::option::Option::Some(__hint)) => ::core::option::Option::Some(p![class: $crate::kit::field::MESSAGE, id: __group_hint, __hint]),
                _ => ::core::option::Option::None,
            },
        ]
    }) };
}
