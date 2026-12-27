use crate::kit::tick::{part, Part};

pub const MINUS: &str = "\u{2212}";
pub const NOTHING: &str = "\u{2014}";
const THIN: &str = "\u{202f}";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub group: &'static str,
    pub point: char,
    pub after: bool,
    pub gap: bool,
    pub lakh: bool,
}

const ENGLISH: Place = Place { group: ",", point: '.', after: false, gap: false, lakh: false };
const INDIAN: Place = Place { lakh: true, ..ENGLISH };
const DOTTED: Place = Place { group: ".", point: ',', after: true, gap: true, lakh: false };
const DUTCH: Place = Place { group: ".", point: ',', after: false, gap: true, lakh: false };
const SPACED: Place = Place { group: THIN, point: ',', after: true, gap: true, lakh: false };
const SWISS: Place = Place { group: "\u{2019}", point: '.', after: false, gap: true, lakh: false };
const TURKISH: Place = Place { group: ".", point: ',', after: false, gap: false, lakh: false };

const PLACES: [(&str, Place); 12] = [
    ("en ja zh ko he th 1,234.5 1,234,567.8 1,234,567", ENGLISH),
    ("in en-in hi hi-in bn ta te mr gu 12,34,567 12,34,567.8 lakh", INDIAN),
    ("de es it id da el sl hr ro vi 1.234,5 1.234.567,8 1.234.567", DOTTED),
    ("nl pt pt-br", DUTCH),
    ("fr sv nb no fi pl cs sk ru uk hu bg pt-pt 1 234,5 1 234 567,8", SPACED),
    ("1 234 567", SPACED),
    ("de-ch fr-ch it-ch ch 1'234.5 1'234'567.8 1'234'567", SWISS),
    ("tr", TURKISH),
    ("de-at de-de es-es it-it", DOTTED),
    ("en-us en-gb en-au en-ca es-mx es-us", ENGLISH),
    ("fr-fr fr-ca sv-se nb-no fi-fi pl-pl cs-cz ru-ru uk-ua", SPACED),
    ("nl-nl nl-be", DUTCH),
];

impl Place {
    pub fn named(name: &str) -> Place {
        let name = name.trim().to_lowercase().replace('_', "-").replace(['\u{202f}', '\u{a0}'], " ").replace('\u{2019}', "'");
        let find = |name: &str| {
            PLACES.iter().find(|(names, _)| *names == name || if name.contains(' ') { names.contains(name) } else { names.split(' ').any(|known| known == name) }).map(|(_, place)| *place)
        };
        find(&name).or_else(|| find(name.split('-').next().unwrap_or_default())).unwrap_or(ENGLISH)
    }

    fn whole(&self, digits: &str) -> String {
        let mut out = String::new();
        for (at, digit) in digits.chars().enumerate() {
            let left = digits.len() - at;
            let cut = if self.lakh { left == 3 || left > 3 && (left - 3) % 2 == 0 } else { left % 3 == 0 };
            if at > 0 && cut {
                out.push_str(self.group);
            }
            out.push(digit);
        }
        out
    }
}

const COINS: [(&str, &str, usize); 45] = [
    ("USD", "$", 2), ("EUR", "\u{20ac}", 2), ("GBP", "\u{a3}", 2), ("INR", "\u{20b9}", 2), ("JPY", "\u{a5}", 0), ("CNY", "CN\u{a5}", 2), ("KRW", "\u{20a9}", 0), ("VND", "\u{20ab}", 0),
    ("AUD", "A$", 2), ("CAD", "CA$", 2), ("NZD", "NZ$", 2), ("HKD", "HK$", 2), ("SGD", "S$", 2), ("TWD", "NT$", 0), ("MXN", "MX$", 2), ("BRL", "R$", 2), ("ARS", "AR$", 2),
    ("CLP", "CL$", 0), ("COP", "CO$", 0), ("CHF", "CHF", 2), ("SEK", "kr", 2), ("NOK", "kr", 2), ("DKK", "kr.", 2), ("ISK", "kr.", 0), ("PLN", "z\u{142}", 2), ("CZK", "K\u{10d}", 2),
    ("HUF", "Ft", 0), ("RON", "lei", 2), ("TRY", "\u{20ba}", 2), ("RUB", "\u{20bd}", 2), ("UAH", "\u{20b4}", 2), ("ILS", "\u{20aa}", 2), ("AED", "AED", 2), ("SAR", "SAR", 2),
    ("KWD", "KWD", 3), ("BHD", "BHD", 3), ("ZAR", "R", 2), ("NGN", "\u{20a6}", 2), ("KES", "KSh", 2), ("EGP", "E\u{a3}", 2), ("THB", "\u{e3f}", 2), ("IDR", "Rp", 0),
    ("MYR", "RM", 2), ("PHP", "\u{20b1}", 2), ("BTC", "\u{20bf}", 8),
];

pub fn coin(code: &str) -> Option<(&'static str, usize)> {
    let code = code.trim().to_uppercase();
    COINS.iter().find(|(known, ..)| *known == code).map(|(_, sign, cents)| (*sign, *cents))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Number,
    Compact,
    Percent,
    Ratio,
    Bytes,
    Seconds,
    Millis,
    Clock,
    Ordinal,
    Plain,
}

impl Kind {
    fn named(name: &str) -> Kind {
        match name.trim().to_lowercase().as_str() {
            "compact" | "short" => Kind::Compact,
            "percent" | "%" => Kind::Percent,
            "ratio" | "share" => Kind::Ratio,
            "bytes" | "size" => Kind::Bytes,
            "duration" | "seconds" | "time" => Kind::Seconds,
            "ms" | "millis" | "milliseconds" | "latency" => Kind::Millis,
            "clock" => Kind::Clock,
            "ordinal" | "rank" => Kind::Ordinal,
            "plain" | "year" | "id" => Kind::Plain,
            _ => Kind::Number,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Format {
    pub kind: Kind,
    pub coin: Option<(String, usize)>,
    pub decimals: Option<usize>,
    pub place: Place,
    pub prefix: String,
    pub suffix: String,
}

impl Default for Format {
    fn default() -> Self {
        Format { kind: Kind::Number, coin: None, decimals: None, place: ENGLISH, prefix: String::new(), suffix: String::new() }
    }
}

pub fn round(value: f64, places: usize) -> f64 {
    let by = 10f64.powi(places.min(15) as i32);
    let far = value.abs() * by;
    if !far.is_finite() || far >= 9.0e15 {
        return value;
    }
    let near = (far * (1.0 + 1e-12)).round() / by;
    if value < 0.0 && near != 0.0 { -near } else { near }
}

fn trimmed(text: String) -> String {
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

impl Format {
    pub fn new(kind: Option<&str>, currency: Option<&str>, locale: Option<&str>) -> Format {
        let money = kind.is_some_and(|kind| matches!(kind.trim().to_lowercase().as_str(), "money" | "currency"));
        let code = currency.map(str::trim).filter(|code| !code.is_empty()).or(money.then_some("USD"));
        let coin = code.map(|code| coin(code).map_or_else(|| (code.to_string(), 2), |(sign, cents)| (sign.to_string(), cents)));
        let usual = if code.is_some_and(|code| code.eq_ignore_ascii_case("INR")) { INDIAN } else { ENGLISH };
        Format { kind: kind.map(Kind::named).unwrap_or_default(), coin, place: locale.map_or(usual, Place::named), ..Format::default() }
    }

    fn points(&self) -> bool {
        matches!(self.kind, Kind::Percent | Kind::Ratio)
    }

    fn digits(&self, far: f64, places: usize, fixed: bool) -> String {
        let text = format!("{:.*}", places, round(far, places));
        let text = if fixed { text } else { trimmed(text) };
        let (whole, rest) = text.split_once('.').map_or((text.as_str(), ""), |(whole, rest)| (whole, rest));
        let whole = self.place.whole(whole);
        if rest.is_empty() { whole } else { format!("{whole}{}{rest}", self.place.point) }
    }

    fn usual(&self, far: f64) -> String {
        if let Some(places) = self.decimals {
            return self.digits(far, places, true);
        }
        if let Some((_, cents)) = &self.coin {
            let whole = round(far, *cents).fract() == 0.0;
            return self.digits(far, if whole { 0 } else { *cents }, true);
        }
        if far > 0.0 && far < 0.01 {
            let places = (2.0 - far.log10().floor() - 1.0).clamp(2.0, 12.0) as usize;
            return self.digits(far, places, false);
        }
        self.digits(far, 2, false)
    }

    fn brief(&self, far: f64) -> String {
        const WIDE: [(f64, &str); 5] = [(1.0, ""), (1e3, "K"), (1e6, "M"), (1e9, "B"), (1e12, "T")];
        const LAKH: [(f64, &str); 4] = [(1.0, ""), (1e3, "K"), (1e5, "L"), (1e7, "Cr")];
        let steps: &[(f64, &str)] = if self.place.lakh { &LAKH } else { &WIDE };
        let places = self.decimals.unwrap_or(1);
        let mut at = steps.iter().rposition(|(size, _)| far >= *size).unwrap_or(0);
        if at + 1 < steps.len() && round(far / steps[at].0, places) * steps[at].0 >= steps[at + 1].0 {
            at += 1;
        }
        let (size, mark) = steps[at];
        if at == 0 && self.decimals.is_none() && far < 0.1 {
            return self.usual(far);
        }
        format!("{}{mark}", self.digits(far / size, places, self.decimals.is_some()))
    }

    fn stepped(&self, far: f64, steps: &[(f64, &str)]) -> String {
        let places = |value: f64| self.decimals.unwrap_or(if value < 10.0 { 2 } else { 1 });
        let mut at = steps.iter().rposition(|(size, _)| far >= *size).unwrap_or(0);
        if at + 1 < steps.len() {
            let here = far / steps[at].0;
            if round(here, places(here)) * steps[at].0 >= steps[at + 1].0 {
                at += 1;
            }
        }
        let here = far / steps[at].0;
        format!("{}\u{a0}{}", self.digits(here, places(here), self.decimals.is_some()), steps[at].1)
    }

    fn lasting(&self, far: f64) -> String {
        if far < 10.0 && (far.fract() != 0.0 || self.decimals.is_some()) {
            return format!("{}s", self.digits(far, self.decimals.unwrap_or(1), self.decimals.is_some()));
        }
        let all = far.round().min(9.0e15) as u64;
        let (days, hours, minutes, seconds) = (all / 86_400, all / 3600 % 24, all / 60 % 60, all % 60);
        match (days, hours, minutes) {
            (0, 0, 0) => format!("{seconds}s"),
            (0, 0, _) => if seconds == 0 { format!("{minutes}m") } else { format!("{minutes}m {seconds:02}s") },
            (0, _, _) => if minutes == 0 { format!("{hours}h") } else { format!("{hours}h {minutes:02}m") },
            _ => {
                let days = self.place.whole(&days.to_string());
                if hours == 0 { format!("{days}d") } else { format!("{days}d {hours:02}h") }
            }
        }
    }

    fn body(&self, far: f64) -> String {
        match self.kind {
            Kind::Number => self.usual(far),
            Kind::Compact => self.brief(far),
            Kind::Percent => self.usual(far),
            Kind::Ratio => self.usual(far * 100.0),
            Kind::Bytes => self.stepped(far, &[(1.0, "B"), (1024.0, "KB"), (1_048_576.0, "MB"), (1_073_741_824.0, "GB"), (1_099_511_627_776.0, "TB"), (1_125_899_906_842_624.0, "PB")]),
            Kind::Millis if round(far, 0) < 1000.0 => format!("{}\u{a0}ms", self.digits(far, self.decimals.unwrap_or(if far < 10.0 { 1 } else { 0 }), self.decimals.is_some())),
            Kind::Millis => self.lasting(far / 1000.0),
            Kind::Seconds => self.lasting(far),
            Kind::Clock => {
                let all = far.round().min(9.0e15) as u64;
                let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
                if hours > 0 { format!("{hours}:{minutes:02}:{seconds:02}") } else { format!("{minutes}:{seconds:02}") }
            }
            Kind::Ordinal => {
                let all = far.round().min(9.0e15) as u64;
                let end = match (all % 10, all % 100) {
                    (_, 11..=13) => "th",
                    (1, _) => "st",
                    (2, _) => "nd",
                    (3, _) => "rd",
                    _ => "th",
                };
                format!("{}{end}", self.place.whole(&all.to_string()))
            }
            Kind::Plain => {
                let places = self.decimals.unwrap_or(2);
                let text = format!("{:.*}", places, round(far, places));
                let text = if self.decimals.is_some() { text } else { trimmed(text) };
                text.replace('.', &self.place.point.to_string())
            }
        }
    }

    fn dressed(&self, sign: &str, body: &str) -> String {
        let space = if self.place.gap { "\u{a0}" } else { "" };
        let body = if self.points() { format!("{body}{space}%") } else { body.to_string() };
        let body = match &self.coin {
            Some((coin, _)) if !self.points() && self.place.after => format!("{sign}{body}\u{a0}{coin}"),
            Some((coin, _)) if !self.points() => {
                let wordy = coin.chars().last().is_some_and(char::is_alphabetic) && coin.chars().count() > 1;
                format!("{sign}{coin}{}{body}", if self.place.gap || wordy { "\u{a0}" } else { "" })
            }
            _ => return format!("{sign}{}{body}{}", self.prefix, self.suffix),
        };
        format!("{}{body}{}", self.prefix, self.suffix)
    }

    pub fn write(&self, value: f64) -> String {
        if !value.is_finite() {
            return NOTHING.into();
        }
        let body = self.body(value.abs());
        let nothing = !body.chars().any(|letter| matches!(letter, '1'..='9'));
        self.dressed(if value < 0.0 && !nothing { MINUS } else { "" }, &body)
    }

    pub fn full(&self, value: f64) -> String {
        if self.kind == Kind::Compact { Format { kind: Kind::Number, ..self.clone() }.write(value) } else { self.write(value) }
    }

    pub fn short(&self, value: f64) -> String {
        if self.kind == Kind::Number && value.abs() >= 10_000.0 { Format { kind: Kind::Compact, decimals: None, ..self.clone() }.write(value) } else { self.write(value) }
    }

    fn signed(&self, value: f64) -> String {
        let text = self.write(value.abs());
        let plus = if value > 0.0 { "+" } else if value < 0.0 { MINUS } else { "" };
        format!("{plus}{text}")
    }

    pub fn change(&self, now: f64, then: f64, both: bool) -> Option<Change> {
        if !now.is_finite() || !then.is_finite() {
            return None;
        }
        let gap = now - then;
        let way = if gap.abs() < 1e-12 * now.abs().max(then.abs()) || gap == 0.0 { 0 } else if gap > 0.0 { 1 } else { -1 };
        let plain = Format { place: self.place, ..Format::default() };
        if self.points() {
            let gap = if self.kind == Kind::Ratio { gap * 100.0 } else { gap };
            let near = round(gap, if gap.abs() < 1.0 { 2 } else { 1 });
            let text = if way != 0 && near == 0.0 { "<0.01".replace('.', &self.place.point.to_string()) } else { plain.signed(near) };
            return Some(Change { way, text: format!("{text}\u{a0}pts"), said: format!("{text} points") });
        }
        if way == 0 {
            return Some(Change { way, text: format!("0{}%", if self.place.gap { "\u{a0}" } else { "" }), said: "0%".into() });
        }
        let size = self.signed(gap);
        if then == 0.0 {
            return Some(Change { way, said: format!("{size} from zero"), text: size });
        }
        let share = share_text(gap / then.abs() * 100.0, self.place);
        Some(if both { Change { way, text: format!("{size} ({share})"), said: format!("{size}, {share}") } } else { Change { way, said: share.clone(), text: share } })
    }
}

fn share_text(share: f64, place: Place) -> String {
    let plain = Format { place, ..Format::default() };
    let far = share.abs();
    let near = round(share, if far >= 100.0 { 0 } else { 1 });
    let space = if place.gap { "\u{a0}" } else { "" };
    if near == 0.0 && far > 0.0 {
        return format!("<{}{space}%", plain.write(0.1));
    }
    format!("{}{space}%", plain.signed(near))
}

pub fn percent(share: f64, place: Place) -> String {
    let near = round(share * 100.0, if share.abs() < 0.1 { 1 } else { 0 });
    let near = if near >= 100.0 && share < 1.0 { 99.0 } else { near };
    Format { kind: Kind::Percent, place, ..Format::default() }.write(if near == 0.0 && share > 0.0 { 0.1 } else { near })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub way: i8,
    pub text: String,
    pub said: String,
}

pub fn read(text: &str) -> Option<f64> {
    let mut clean = String::new();
    let mut scale = 1.0;
    for letter in text.trim().chars() {
        match letter {
            '0'..='9' | '.' => clean.push(letter),
            '-' | '\u{2212}' if clean.is_empty() => clean.push('-'),
            'k' | 'K' if !clean.is_empty() => scale = 1e3,
            'm' | 'M' if !clean.is_empty() => scale = 1e6,
            'b' | 'B' if !clean.is_empty() => scale = 1e9,
            _ => {}
        }
    }
    clean.parse::<f64>().ok().map(|value| value * scale)
}

pub fn letters(text: &str) -> usize {
    text.chars().count()
}

pub fn cells<N>(shown: &str, zero: bool) -> Part<N> {
    let all: Vec<char> = shown.chars().collect();
    let point = all.iter().enumerate().rev().find(|(at, letter)| {
        let after = all[at + 1..].iter().take_while(|next| next.is_ascii_digit()).count();
        matches!(letter, '.' | ',') && *at > 0 && all[at - 1].is_ascii_digit() && after > 0 && after != 3
    });
    let last = all.iter().rposition(char::is_ascii_digit).unwrap_or(0);
    let end = point.map_or(last + 1, |(at, _)| at);
    let mut before = 0;
    let mut wheel = Vec::new();
    for letter in &all {
        match letter.to_digit(10) {
            Some(digit) => {
                wheel.push(Some(digit + if before % 2 == 1 { 10 } else { 0 }));
                before = digit;
            }
            None => {
                if !matches!(letter, '.' | ',' | ' ' | '\u{202f}' | '\u{2019}') {
                    before = 0;
                }
                wheel.push(None);
            }
        }
    }
    let row = all.iter().zip(wheel).enumerate().rev().map(|(at, (letter, digit))| {
        let key = if at < end { format!("a{}", end - at) } else { format!("b{}", at - end) };
        match digit {
            Some(digit) => part("span", "ot-sa-d").set("data-n", digit.to_string()).key(format!("{key}d")),
            None => part("span", if matches!(letter, '.' | ',') { "ot-sa-s" } else { "ot-sa-c" }).key(format!("{key}{letter}")).say(if *letter == ' ' { "\u{a0}".to_string() } else { letter.to_string() }),
        }
    });
    part("span", "ot-sa-n").set("aria-hidden", "true").when(zero, "data-up", "").all(row)
}
