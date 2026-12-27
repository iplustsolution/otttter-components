use super::paint::Dye;
use crate::kit::tick::stat::figure::{round, Format, Kind};
use crate::kit::tick::stat::meter::Amount;
use crate::{Color, Num, Visual};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Run,
    Wait,
    Busy,
    Pause,
    Fail,
    Done,
}

impl Phase {
    pub fn named(name: &str) -> Option<Phase> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "run" | "running" | "active" | "loading" => Phase::Run,
            "wait" | "waiting" | "queued" | "pending" | "idle" => Phase::Wait,
            "busy" | "unknown" | "indeterminate" => Phase::Busy,
            "pause" | "paused" | "held" => Phase::Pause,
            "fail" | "failed" | "error" | "canceled" | "cancelled" => Phase::Fail,
            "done" | "complete" | "completed" | "success" | "finished" => Phase::Done,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Phase::Run => "run",
            Phase::Wait => "wait",
            Phase::Busy => "busy",
            Phase::Pause => "pause",
            Phase::Fail => "fail",
            Phase::Done => "done",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Phase::Run | Phase::Busy => "",
            Phase::Wait => "Waiting",
            Phase::Pause => "Paused",
            Phase::Fail => "Failed",
            Phase::Done => "Done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub low: f64,
    pub high: f64,
}

impl Scale {
    pub fn new(low: Option<Num>, high: Option<Num>) -> Scale {
        let real = |number: Option<Num>| number.map(Num::get).filter(|number| number.is_finite());
        let low = real(low).unwrap_or(0.0);
        Scale { low, high: real(high).unwrap_or(if low < 100.0 { 100.0 } else { low + 1.0 }) }
    }

    pub fn free(&self, value: f64) -> f64 {
        if self.high > self.low && value.is_finite() { (value - self.low) / (self.high - self.low) * 100.0 } else { 0.0 }
    }

    pub fn share(&self, value: f64) -> f64 {
        self.free(value).clamp(0.0, 100.0)
    }
}

pub fn rounded(share: f64) -> f64 {
    if share >= 100.0 {
        share.round()
    } else if share >= 99.0 {
        99.0
    } else {
        share.round()
    }
}

pub fn percent(share: f64, format: &Format) -> String {
    let near = rounded(share);
    let plain = Format { kind: Kind::Percent, place: format.place, decimals: format.decimals, ..Format::default() };
    if share > 0.0 && near == 0.0 && format.decimals.is_none() {
        return format!("<{}", plain.write(1.0));
    }
    let shown = match format.decimals {
        Some(places) => {
            let near = round(share, places);
            if near >= 100.0 && share < 100.0 { 100.0 - 0.1f64.powi(places as i32) } else { near }
        }
        None => near,
    };
    plain.write(shown)
}

pub fn format(unit: Option<&str>, currency: Option<&str>, locale: Option<&str>, decimals: Option<Num>) -> Format {
    const KINDS: [&str; 17] = ["money", "currency", "compact", "short", "percent", "%", "bytes", "size", "duration", "seconds", "time", "ms", "clock", "plain", "year", "ordinal", "rank"];
    let unit = unit.map(str::trim).filter(|unit| !unit.is_empty());
    let known = unit.filter(|unit| KINDS.contains(&unit.to_lowercase().as_str()));
    let mut format = Format::new(known, currency, locale);
    if let (Some(unit), None) = (unit, known) {
        let close = unit.starts_with(['\u{b0}', '\u{d7}', '"', '\'']) || unit == "x";
        format.suffix = if close { unit.into() } else { format!("\u{a0}{unit}") };
    }
    format.decimals = decimals.map(Num::get).filter(|places| places.is_finite()).map(|places| places.clamp(0.0, 8.0) as usize);
    format
}

pub fn out_of(value: f64, all: f64, format: &Format, word: &str) -> String {
    let (one, two) = (format.write(value), format.write(all));
    let short = match (one.rsplit_once('\u{a0}'), two.rsplit_once('\u{a0}')) {
        (Some((number, unit)), Some((_, whole))) if unit == whole && number.chars().any(|c| c.is_ascii_digit()) => number.to_string(),
        _ => one,
    };
    format!("{short} {word} {two}")
}

pub fn lasting(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return String::new();
    }
    let all = seconds.ceil().min(8_640_000.0) as u64;
    let (days, hours, minutes) = (all / 86_400, all / 3600 % 24, all / 60 % 60);
    match (days, hours, minutes) {
        (0, 0, 0) => format!("{all}\u{a0}s"),
        (0, 0, 1..=4) if all % 60 != 0 => format!("{minutes}\u{a0}min {}\u{a0}s", all % 60),
        (0, 0, _) => format!("{}\u{a0}min", (all + 30) / 60),
        (0, _, 0) => format!("{hours}\u{a0}h"),
        (0, _, _) => format!("{hours}\u{a0}h {minutes}\u{a0}min"),
        (_, 0, _) => format!("{days}\u{a0}d"),
        _ => format!("{days}\u{a0}d {hours}\u{a0}h"),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pulse {
    marks: Vec<(f64, f64)>,
}

impl Pulse {
    pub fn beat(&mut self, now: f64, value: f64) -> bool {
        if let Some((at, before)) = self.marks.last().copied() {
            if value < before {
                self.marks.clear();
            } else if value == before || now - at < 150.0 {
                return false;
            }
        }
        self.marks.push((now, value));
        let old = self.marks.iter().take_while(|(at, _)| now - at > 20_000.0).count();
        let drop = old.min(self.marks.len().saturating_sub(4)).max(self.marks.len().saturating_sub(40));
        self.marks.drain(..drop);
        true
    }

    pub fn pace(&self) -> Option<f64> {
        let ((from, low), (to, high)) = (self.marks.first()?, self.marks.last()?);
        (self.marks.len() > 2 && to - from >= 800.0 && high > low).then(|| (high - low) / ((to - from) / 1000.0))
    }

    pub fn left(&self, now: f64, all: f64) -> Option<f64> {
        let (at, value) = self.marks.last()?;
        let rest = (all - value) / self.pace()? - (now - at) / 1000.0;
        rest.is_finite().then(|| rest.max(1.0))
    }
}

fn dye(name: &str) -> Option<Dye> {
    let name = name.trim();
    (!name.is_empty()).then(|| Dye::read(name)).flatten()
}

#[derive(Clone, Debug, PartialEq)]
pub struct PacePart {
    pub name: String,
    pub amount: Amount,
    pub dye: Option<Dye>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaceParts(pub Vec<PacePart>);

impl PacePart {
    pub fn value(&self) -> f64 {
        match &self.amount {
            Amount::Number(value) if value.is_finite() => value.max(0.0),
            Amount::Number(_) => 0.0,
            Amount::Text(text) => crate::kit::tick::stat::figure::read(text).unwrap_or(0.0).max(0.0),
        }
    }

    pub fn shown(&self, format: &Format) -> String {
        match &self.amount {
            Amount::Number(value) => format.write(*value),
            Amount::Text(text) => text.clone(),
        }
    }
}

impl<A: Into<String>, B: Into<Amount>> From<(A, B)> for PacePart {
    fn from((name, amount): (A, B)) -> PacePart {
        PacePart { name: name.into(), amount: amount.into(), dye: None }
    }
}

impl<A: Into<String>, B: Into<Amount>, C: AsRef<str>> From<(A, B, C)> for PacePart {
    fn from((name, amount, color): (A, B, C)) -> PacePart {
        PacePart { dye: dye(color.as_ref()), ..PacePart::from((name, amount)) }
    }
}

impl<T: Into<PacePart>, const N: usize> From<[T; N]> for PaceParts {
    fn from(items: [T; N]) -> PaceParts {
        PaceParts(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<PacePart>> From<Vec<T>> for PaceParts {
    fn from(items: Vec<T>) -> PaceParts {
        PaceParts(items.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaceMark {
    pub at: f64,
    pub name: String,
    pub icon: Option<Visual>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaceMarks(pub Vec<PaceMark>);

impl<A: Into<Num>, B: Into<String>> From<(A, B)> for PaceMark {
    fn from((at, name): (A, B)) -> PaceMark {
        PaceMark { at: at.into().get(), name: name.into(), icon: None }
    }
}

impl<A: Into<Num>, B: Into<String>, C: Into<Visual>> From<(A, B, C)> for PaceMark {
    fn from((at, name, icon): (A, B, C)) -> PaceMark {
        PaceMark { icon: Some(icon.into()), ..PaceMark::from((at, name)) }
    }
}

macro_rules! bare_marks {
    ($($ty:ty)*) => {$(
        impl From<$ty> for PaceMark {
            fn from(at: $ty) -> PaceMark {
                PaceMark { at: Num::from(at).get(), name: String::new(), icon: None }
            }
        }
    )*};
}
bare_marks!(i32 i64 u32 u64 usize f64);

impl<T: Into<PaceMark>, const N: usize> From<[T; N]> for PaceMarks {
    fn from(items: [T; N]) -> PaceMarks {
        PaceMarks(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<PaceMark>> From<Vec<T>> for PaceMarks {
    fn from(items: Vec<T>) -> PaceMarks {
        PaceMarks(items.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaceStage {
    pub name: String,
    pub time: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaceStages(pub Vec<PaceStage>);

impl From<&str> for PaceStage {
    fn from(name: &str) -> PaceStage {
        PaceStage { name: name.into(), time: String::new() }
    }
}

impl From<String> for PaceStage {
    fn from(name: String) -> PaceStage {
        PaceStage { name, time: String::new() }
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for PaceStage {
    fn from((name, time): (A, B)) -> PaceStage {
        PaceStage { name: name.into(), time: time.into() }
    }
}

impl<T: Into<PaceStage>, const N: usize> From<[T; N]> for PaceStages {
    fn from(items: [T; N]) -> PaceStages {
        PaceStages(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<PaceStage>> From<Vec<T>> for PaceStages {
    fn from(items: Vec<T>) -> PaceStages {
        PaceStages(items.into_iter().map(Into::into).collect())
    }
}

pub const PALETTE: [Color; 8] = [Color::Blue, Color::Violet, Color::Amber, Color::Emerald, Color::Pink, Color::Cyan, Color::Orange, Color::Indigo];
