use crate::kit::badge::words::state;
use crate::kit::picker::Date;
use crate::kit::stat::figure;
use crate::{Color, Num, Rows, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sense {
    #[default]
    Text,
    Number,
    Money,
    Percent,
    Meter,
    Rating,
    Date,
    Status,
    Tags,
    Person,
    Link,
    Email,
    Phone,
    Place,
    Secret,
    Swatch,
    Flag,
    File,
    Code,
    Toggle,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FactTerm {
    pub name: String,
    pub cells: Vec<String>,
    pub sense: Sense,
    pub icon: Option<Visual>,
    pub hint: Option<String>,
    pub note: Option<String>,
    pub tip: Option<String>,
    pub unit: Option<String>,
    pub group: Option<String>,
    pub href: Option<String>,
    pub src: Option<String>,
    pub action: Option<String>,
    pub was: Option<String>,
    pub id: Option<String>,
    pub color: Option<Color>,
    pub choices: Vec<String>,
    pub inside: Vec<FactTerm>,
    pub most: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub words: Vec<&'static str>,
    pub slot: Option<usize>,
    pub beat: u32,
    pub turn: u32,
}

pub trait FactValue {
    fn cells(self) -> (Vec<String>, Sense);
}

macro_rules! simple {
    ($($ty:ty)*) => {$(
        impl FactValue for $ty {
            fn cells(self) -> (Vec<String>, Sense) {
                (vec![self.to_string()], Sense::Text)
            }
        }
    )*};
}
simple!(&str String &String char f64 f32 i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);

impl FactValue for bool {
    fn cells(self) -> (Vec<String>, Sense) {
        (vec![if self { "yes" } else { "no" }.into()], Sense::Toggle)
    }
}

impl<V: FactValue> FactValue for Option<V> {
    fn cells(self) -> (Vec<String>, Sense) {
        self.map_or_else(|| (vec![String::new()], Sense::Text), FactValue::cells)
    }
}

impl<V: ToString> FactValue for Vec<V> {
    fn cells(self) -> (Vec<String>, Sense) {
        (self.iter().map(ToString::to_string).collect(), Sense::Text)
    }
}

impl<V: ToString, const N: usize> FactValue for [V; N] {
    fn cells(self) -> (Vec<String>, Sense) {
        (self.iter().map(ToString::to_string).collect(), Sense::Text)
    }
}

impl FactValue for Strs {
    fn cells(self) -> (Vec<String>, Sense) {
        (self.0, Sense::Text)
    }
}

pub fn term(name: impl ToString, value: impl FactValue) -> FactTerm {
    let (cells, sense) = value.cells();
    FactTerm { name: name.to_string(), cells, sense, ..FactTerm::default() }
}

macro_rules! senses {
    ($($name:ident = $sense:ident)*) => {$(
        pub fn $name(mut self) -> Self {
            self.sense = Sense::$sense;
            self
        }
    )*};
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl crate::Maybe) -> Self {
            self.$name = $name.maybe();
            self
        }
    )*};
}

macro_rules! counts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl Into<Num>) -> Self {
            self.$name = Some($name.into().get());
            self
        }
    )*};
}

macro_rules! marks {
    ($($name:ident = $word:literal)*) => {$(
        pub fn $name(mut self) -> Self {
            self.words.push($word);
            self
        }
    )*};
}

impl FactTerm {
    senses!(number = Number percent = Percent rating = Rating date = Date status = Status person = Person email = Email phone = Phone place = Place
        secret = Secret swatch = Swatch flag = Flag file = File code = Code toggle = Toggle);
    texts!(hint note tip unit group src action id);
    counts!(min max step);
    marks!(copy = "copy" total = "total" strong = "strong" muted = "muted" rule = "rule" required = "required" edited = "edited" fixed = "fixed" wide = "wide" good = "good" bad = "bad"
        warn = "warn" long = "long" ago = "ago" falls = "falls" struck = "struck");

    pub fn was(mut self, before: impl ToString) -> Self {
        self.was = Some(before.to_string());
        self
    }

    pub fn money(mut self, currency: impl ToString) -> Self {
        self.sense = Sense::Money;
        self.unit = Some(currency.to_string()).filter(|code| !code.trim().is_empty());
        self
    }

    pub fn format(mut self, kind: impl ToString) -> Self {
        self.sense = Sense::Number;
        self.unit = Some(kind.to_string());
        self
    }

    pub fn of(mut self, most: impl Into<Num>) -> Self {
        self.sense = if self.sense == Sense::Rating { Sense::Rating } else { Sense::Meter };
        self.most = Some(most.into().get());
        self
    }

    pub fn tags(mut self, choices: impl Into<Strs>) -> Self {
        self.sense = Sense::Tags;
        self.choices = choices.into().0;
        self
    }

    pub fn choices(mut self, choices: impl Into<Strs>) -> Self {
        self.choices = choices.into().0;
        self
    }

    pub fn link(mut self, href: impl crate::Maybe) -> Self {
        self.sense = if self.sense == Sense::Text { Sense::Link } else { self.sense };
        self.href = href.maybe();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn inside(mut self, rows: impl Into<FactRows>) -> Self {
        self.inside = rows.into().0;
        self
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    pub fn text(&self) -> String {
        match self.sense {
            Sense::Tags => self.cells.iter().map(|tag| tag.trim()).filter(|tag| !tag.is_empty()).collect::<Vec<_>>().join(", "),
            _ => self.cells.first().cloned().unwrap_or_default(),
        }
    }

    pub fn is_plain(&self) -> bool {
        self.sense == Sense::Text
            && self.words.is_empty()
            && self.inside.is_empty()
            && self.choices.is_empty()
            && self.color.is_none()
            && self.icon.is_none()
            && self.slot.is_none()
            && [&self.hint, &self.note, &self.tip, &self.unit, &self.group, &self.href, &self.src, &self.action, &self.was].into_iter().all(Option::is_none)
    }

    pub fn amount(&self) -> Option<f64> {
        let text = self.cells.last()?;
        match self.sense {
            Sense::Money | Sense::Number => number(text),
            Sense::Text if text.chars().all(|letter| letter.is_ascii_digit() || " ,.-\u{2212}$\u{20ac}\u{a3}\u{a5}\u{20b9}".contains(letter)) => number(text),
            _ => None,
        }
    }

    pub fn coin(&self) -> Option<String> {
        if self.sense == Sense::Money {
            return Some(self.unit.clone().unwrap_or_else(|| "USD".into()));
        }
        let text = self.cells.last().filter(|_| self.sense == Sense::Text)?;
        [('$', "USD"), ('\u{20ac}', "EUR"), ('\u{a3}', "GBP"), ('\u{a5}', "JPY"), ('\u{20b9}', "INR")].into_iter().find(|(sign, _)| text.contains(*sign)).map(|(_, code)| code.to_string())
    }

    pub fn learn(&mut self) {
        self.inside.iter_mut().for_each(FactTerm::learn);
        if self.sense == Sense::Text && self.cells.len() == 1 && self.slot.is_none() && self.choices.is_empty() {
            self.sense = guess(&self.cells[0]);
        }
    }
}

pub fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    text.parse::<f64>().ok().or_else(|| if text.chars().any(|letter| letter.is_ascii_digit()) { figure::read(text) } else { None }).filter(|value| value.is_finite())
}

pub fn guess(text: &str) -> Sense {
    let text = text.trim();
    let low = text.to_lowercase();
    let digits = text.chars().filter(char::is_ascii_digit).count();
    if text.is_empty() || text.len() > 200 {
        return Sense::Text;
    }
    if mail(text) {
        return Sense::Email;
    }
    if !text.contains(' ') && (low.starts_with("https://") || low.starts_with("http://") || low.starts_with("www.")) {
        return Sense::Link;
    }
    if text.starts_with('+') && digits >= 8 && text.chars().all(|letter| letter.is_ascii_digit() || matches!(letter, '+' | ' ' | '-' | '(' | ')' | '.')) {
        return Sense::Phone;
    }
    if hex(text) {
        return Sense::Swatch;
    }
    if text.len() == 10 && Date::parse(text).is_some() {
        return Sense::Date;
    }
    if matches!(low.as_str(), "yes" | "no" | "true" | "false") {
        return Sense::Toggle;
    }
    if text.len() < 24 && state(text).icon.is_some() {
        return Sense::Status;
    }
    Sense::Text
}

pub fn mail(text: &str) -> bool {
    match text.split_once('@') {
        Some((name, host)) => !name.is_empty() && !text.contains(char::is_whitespace) && !host.contains('@') && host.split('.').count() > 1 && host.split('.').all(|part| !part.is_empty()),
        None => false,
    }
}

pub fn hex(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|code| matches!(code.len(), 3 | 4 | 6 | 8) && code.chars().all(|letter| letter.is_ascii_hexdigit()) && (code.len() > 4 || code.chars().any(|letter| letter.is_ascii_alphabetic())))
}

pub fn on(text: &str) -> Option<bool> {
    match text.trim().to_lowercase().as_str() {
        "yes" | "true" | "on" | "included" | "1" | "\u{2713}" => Some(true),
        "no" | "false" | "off" | "not included" | "0" | "\u{2717}" => Some(false),
        _ => None,
    }
}

pub fn span(text: &str) -> f64 {
    text.chars()
        .map(|letter| match letter {
            'i' | 'j' | 'l' | 't' | 'f' | 'r' | '.' | ',' | '\'' | ':' | ';' | '|' | ' ' | '(' | ')' | 'I' => 0.31,
            'm' | 'w' | 'M' | 'W' => 0.88,
            letter if letter.is_uppercase() => 0.69,
            letter if letter.is_ascii() => 0.57,
            _ => 1.0,
        })
        .sum()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FactRows(pub Vec<FactTerm>);

fn listed(mut cells: Vec<String>) -> FactTerm {
    if cells.is_empty() {
        return FactTerm::default();
    }
    let name = cells.remove(0);
    FactTerm { name, cells, ..FactTerm::default() }
}

macro_rules! lists {
    ($([$($gen:tt)*] $ty:ty)*) => {$(
        impl<$($gen)*> From<$ty> for FactTerm {
            fn from(cells: $ty) -> FactTerm {
                listed(cells.iter().map(ToString::to_string).collect())
            }
        }
    )*};
}
lists!([S: ToString, const N: usize] [S; N] [S: ToString, const N: usize] &[S; N] [S: ToString] Vec<S> [S: ToString] &Vec<S> [S: ToString] &[S]);

impl From<Strs> for FactTerm {
    fn from(cells: Strs) -> FactTerm {
        listed(cells.0)
    }
}

impl From<&str> for FactTerm {
    fn from(name: &str) -> FactTerm {
        term(name, "")
    }
}

impl From<String> for FactTerm {
    fn from(name: String) -> FactTerm {
        term(name, "")
    }
}

impl<A: ToString, B: FactValue> From<(A, B)> for FactTerm {
    fn from((name, value): (A, B)) -> FactTerm {
        term(name, value)
    }
}

impl<A: ToString, B: FactValue, C: FactValue> From<(A, B, C)> for FactTerm {
    fn from((name, one, two): (A, B, C)) -> FactTerm {
        let mut made = term(name, one);
        made.cells.extend(two.cells().0);
        made
    }
}

impl From<&FactTerm> for FactTerm {
    fn from(one: &FactTerm) -> FactTerm {
        one.clone()
    }
}

impl<R: Into<FactTerm>, const N: usize> From<[R; N]> for FactRows {
    fn from(rows: [R; N]) -> FactRows {
        FactRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<FactTerm>> From<Vec<R>> for FactRows {
    fn from(rows: Vec<R>) -> FactRows {
        FactRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<FactTerm> + Clone> From<&Vec<R>> for FactRows {
    fn from(rows: &Vec<R>) -> FactRows {
        FactRows(rows.iter().cloned().map(Into::into).collect())
    }
}

impl<R: Into<FactTerm> + Clone> From<&[R]> for FactRows {
    fn from(rows: &[R]) -> FactRows {
        FactRows(rows.iter().cloned().map(Into::into).collect())
    }
}

impl From<Rows> for FactRows {
    fn from(rows: Rows) -> FactRows {
        FactRows(rows.0.into_iter().map(listed).collect())
    }
}

impl From<FactTerm> for FactRows {
    fn from(one: FactTerm) -> FactRows {
        FactRows(vec![one])
    }
}
