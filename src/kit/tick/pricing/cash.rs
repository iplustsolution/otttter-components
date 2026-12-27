use crate::kit::stat::figure::{coin, Format};
use crate::{Num, Sets};

const ONE: i128 = 1_000_000_000;
const PLACES: usize = 9;
const MOST: f64 = 1e15;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cash(i128);

fn halves(top: i128, bottom: i128) -> i128 {
    let (far, by) = (top.abs(), bottom.abs().max(1));
    let near = (far + by / 2) / by;
    if (top < 0) == (bottom < 0) { near } else { -near }
}

impl Cash {
    pub const NONE: Cash = Cash(0);

    pub fn of(value: f64) -> Cash {
        if !value.is_finite() {
            return Cash::NONE;
        }
        let text = format!("{:.PLACES$}", value.abs().min(MOST));
        let far = text.bytes().filter(u8::is_ascii_digit).fold(0i128, |sum, digit| sum * 10 + i128::from(digit - b'0'));
        Cash(if value < 0.0 { -far } else { far })
    }

    pub fn get(self) -> f64 {
        let (whole, rest) = (self.0.unsigned_abs() / ONE as u128, self.0.unsigned_abs() % ONE as u128);
        let far = format!("{whole}.{rest:09}").parse().unwrap_or(0.0);
        if self.0 < 0 { -far } else { far }
    }

    pub fn zero(self) -> bool {
        self.0 == 0
    }

    pub fn plus(self, other: Cash) -> Cash {
        Cash(self.0.saturating_add(other.0))
    }

    pub fn less(self, other: Cash) -> Cash {
        Cash(self.0.saturating_sub(other.0))
    }

    pub fn floor(self) -> Cash {
        Cash(self.0.max(0))
    }

    pub fn times(self, by: f64) -> Cash {
        let by = Cash::of(by);
        match self.0.checked_mul(by.0) {
            Some(all) => Cash(halves(all, ONE)),
            None => Cash::of(self.get() * by.get()),
        }
    }

    pub fn over(self, by: f64) -> Cash {
        let by = Cash::of(by);
        match self.0.checked_mul(ONE) {
            Some(_) if by.zero() => Cash::NONE,
            Some(all) => Cash(halves(all, by.0)),
            None => Cash::of(self.get() / by.get()),
        }
    }

    pub fn percent(self, by: f64) -> Cash {
        match self.0.checked_mul(Cash::of(by).0) {
            Some(all) => Cash(halves(all, ONE * 100)),
            None => Cash::of(self.get() * by / 100.0),
        }
    }

    pub fn near(self, places: usize) -> Cash {
        self.step(Cash(10i128.pow(PLACES.saturating_sub(places) as u32)))
    }

    pub fn step(self, step: Cash) -> Cash {
        if step.0 <= 1 { self } else { Cash(halves(self.0, step.0).saturating_mul(step.0)) }
    }

    pub fn settle(self, places: usize, like: Cash) -> Cash {
        if like.near(places) == like { self.near(places) } else { self }
    }

    pub fn share(self, whole: Cash) -> u32 {
        if whole.0 <= 0 || self.0 <= 0 {
            return 0;
        }
        self.0.checked_mul(100).map_or(0, |all| (all / whole.0).clamp(0, 100) as u32)
    }

    pub fn exactly(self, part: Cash) -> Option<u32> {
        (part.0 > 0 && self.0 > 0 && self.0 % part.0 == 0).then(|| (self.0 / part.0).min(999) as u32)
    }
}

impl std::iter::Sum for Cash {
    fn sum<I: Iterator<Item = Cash>>(all: I) -> Cash {
        all.fold(Cash::NONE, Cash::plus)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Rate {
    #[default]
    Flat,
    Each,
    Volume(Vec<(f64, Cash)>),
    Graduated(Vec<(f64, Cash)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slice {
    pub units: f64,
    pub unit: Cash,
    pub sum: Cash,
}

pub fn ladder(tiers: &Sets, whole: bool) -> Vec<(f64, Cash)> {
    let mut all: Vec<(f64, Cash)> = tiers
        .iter()
        .filter(|tier| tier.len() > 1 && tier.iter().all(|number| number.is_finite()))
        .map(|tier| (if whole { (tier[0] - 1.0).max(0.0) } else { tier[0].max(0.0) }, Cash::of(tier[1])))
        .collect();
    all.sort_by(|one, two| one.0.total_cmp(&two.0));
    all.dedup_by(|later, first| {
        let same = later.0 == first.0;
        if same {
            first.1 = later.1;
        }
        same
    });
    if let Some(first) = all.first_mut() {
        first.0 = 0.0;
    }
    all
}

impl Rate {
    pub fn tier(&self, units: f64) -> Option<usize> {
        match self {
            Rate::Volume(tiers) | Rate::Graduated(tiers) if !tiers.is_empty() => Some(tiers.iter().rposition(|(after, _)| units > *after).unwrap_or(0)),
            _ => None,
        }
    }

    pub fn slices(&self, price: Cash, units: f64) -> Vec<Slice> {
        let units = if units.is_finite() { units.clamp(0.0, MOST) } else { 0.0 };
        let slice = |units: f64, unit: Cash| Slice { units, unit, sum: unit.times(units) };
        match self {
            Rate::Flat => vec![slice(1.0, price)],
            Rate::Each => vec![slice(units, price)],
            Rate::Volume(tiers) => self.tier(units).map(|at| vec![slice(units, tiers[at].1)]).unwrap_or_default(),
            Rate::Graduated(tiers) => tiers
                .iter()
                .enumerate()
                .filter(|(at, (after, _))| *at == 0 || units > *after)
                .map(|(at, (after, unit))| slice(Cash::of(units.min(tiers.get(at + 1).map_or(units, |next| next.0))).less(Cash::of(*after)).get(), *unit))
                .collect(),
        }
    }

    pub fn cost(&self, price: Cash, units: f64) -> Cash {
        self.slices(price, units).into_iter().map(|slice| slice.sum).sum()
    }

    pub fn map(&self, change: impl Fn(Cash) -> Cash) -> Rate {
        let each = |tiers: &[(f64, Cash)]| tiers.iter().map(|(after, unit)| (*after, change(*unit))).collect();
        match self {
            Rate::Volume(tiers) => Rate::Volume(each(tiers)),
            Rate::Graduated(tiers) => Rate::Graduated(each(tiers)),
            other => other.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tender {
    pub code: String,
    pub rate: f64,
    pub locale: Option<String>,
}

impl Tender {
    fn new(code: &str, rate: f64, locale: Option<&str>) -> Tender {
        let rate = if rate.is_finite() && rate > 0.0 { rate } else { 1.0 };
        Tender { code: code.trim().to_uppercase(), rate, locale: locale.map(String::from) }
    }

    pub fn format(&self, locale: Option<&str>) -> Format {
        Format::new(None, Some(&self.code), self.locale.as_deref().or(locale))
    }

    pub fn places(&self) -> usize {
        coin(&self.code).map_or(2, |(_, places)| places)
    }

    pub fn sign(&self) -> &str {
        coin(&self.code).map_or(self.code.as_str(), |(sign, _)| sign)
    }

    pub fn trade(&self, price: Cash, home: &Tender, neat: Option<f64>) -> Cash {
        if self.code == home.code {
            return price;
        }
        let there = price.times(self.rate).over(home.rate);
        if price.zero() || price.near(home.places()) != price {
            return there;
        }
        match neat.map(Cash::of).filter(|step| step.0 > 0) {
            Some(step) => there.step(step).max(step),
            None => there.near(self.places()),
        }
    }
}

impl From<&str> for Tender {
    fn from(code: &str) -> Tender {
        Tender::new(code, 1.0, None)
    }
}

impl<R: Into<Num>> From<(&str, R)> for Tender {
    fn from((code, rate): (&str, R)) -> Tender {
        Tender::new(code, rate.into().get(), None)
    }
}

impl<R: Into<Num>> From<(&str, R, &str)> for Tender {
    fn from((code, rate, locale): (&str, R, &str)) -> Tender {
        Tender::new(code, rate.into().get(), Some(locale))
    }
}

impl From<&Tender> for Tender {
    fn from(one: &Tender) -> Tender {
        one.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Period {
    pub name: String,
    pub months: u32,
    pub off: f64,
}

impl Period {
    fn new(name: &str, months: f64, off: f64) -> Period {
        let months = if months.is_finite() { months.clamp(0.0, 1200.0).round() as u32 } else { 1 };
        Period { name: name.into(), months, off: if off.is_finite() { off.clamp(0.0, 100.0) } else { 0.0 } }
    }

    pub fn usual() -> Vec<Period> {
        vec![Period::new("Monthly", 1.0, 0.0), Period::new("Yearly", 12.0, 0.0)]
    }

    pub fn word(&self) -> String {
        match self.months {
            0 => "once".into(),
            1 => "a month".into(),
            3 => "a quarter".into(),
            12 => "a year".into(),
            months if months % 12 == 0 => format!("every {} years", months / 12),
            months => format!("every {months} months"),
        }
    }

    pub fn per(&self) -> String {
        match self.months {
            0 => String::new(),
            1 => "/month".into(),
            3 => "/quarter".into(),
            12 => "/year".into(),
            months if months % 12 == 0 => format!("/{} years", months / 12),
            months => format!("/{months} months"),
        }
    }
}

impl From<&str> for Period {
    fn from(name: &str) -> Period {
        let months = match name.trim().to_lowercase().as_str() {
            "yearly" | "annual" | "annually" | "year" => 12.0,
            "quarterly" | "quarter" => 3.0,
            "lifetime" | "once" | "one-time" => 0.0,
            _ => 1.0,
        };
        Period::new(name, months, 0.0)
    }
}

impl<M: Into<Num>> From<(&str, M)> for Period {
    fn from((name, months): (&str, M)) -> Period {
        Period::new(name, months.into().get(), 0.0)
    }
}

impl<M: Into<Num>, O: Into<Num>> From<(&str, M, O)> for Period {
    fn from((name, months, off): (&str, M, O)) -> Period {
        Period::new(name, months.into().get(), off.into().get())
    }
}

impl From<&Period> for Period {
    fn from(one: &Period) -> Period {
        one.clone()
    }
}

pub fn stops(low: f64, high: f64, step: f64) -> Vec<f64> {
    let low = if low.is_finite() { low.max(0.0) } else { 0.0 };
    let high = if high.is_finite() { high.max(low) } else { low };
    let step = if step.is_finite() && step > 0.0 { step } else { 1.0 };
    if (high - low) / step <= 120.0 {
        let count = ((high - low) / step + 1e-9).floor() as usize;
        let mut all: Vec<f64> = (0..=count).map(|at| Cash::of(step).times(at as f64).plus(Cash::of(low)).get()).collect();
        if all.last().is_some_and(|last| *last < high) {
            all.push(high);
        }
        return all;
    }
    let mut all = vec![low];
    let mut now = low;
    while now < high && all.len() < 400 {
        let rough = (now / 12.0).max(step).max(high / 1e5);
        let ten = 10f64.powf(rough.log10().floor());
        let nice = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|by| by * ten).find(|size| *size >= rough * 0.999).unwrap_or(ten * 10.0);
        let size = (nice / step).ceil().max(1.0) * step;
        now = (((now / size) + 1e-9).floor() + 1.0) * size;
        all.push(now.min(high));
    }
    if all.last().is_some_and(|last| *last < high) {
        all.push(high);
    }
    all
}

pub fn spot(stops: &[f64], value: f64) -> usize {
    stops.iter().enumerate().min_by(|one, two| (one.1 - value).abs().total_cmp(&(two.1 - value).abs())).map_or(0, |(at, _)| at)
}
