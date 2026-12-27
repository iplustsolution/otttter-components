use super::sums::{self, day, first, Sieve};
use crate::kit::picker::Date;
use crate::kit::tick::stat::figure::{Format, NOTHING};
use crate::kit::when;
use crate::{Num, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    #[default]
    Plain,
    Number,
    Money,
    Percent,
    Bytes,
    Time,
    Change,
    Date,
    Ago,
    Bool,
    Tags,
    Status,
    Person,
    Link,
    Email,
    Phone,
    Progress,
    Bar,
    Spark,
    Rating,
    Image,
    Flag,
    Code,
    Copy,
}

const HOLDS: [(&str, Hold); 40] = [
    ("text", Hold::Plain), ("number", Hold::Number), ("numbers", Hold::Number), ("int", Hold::Number), ("money", Hold::Money), ("currency", Hold::Money), ("price", Hold::Money),
    ("percent", Hold::Percent), ("bytes", Hold::Bytes), ("size", Hold::Bytes), ("duration", Hold::Time), ("time", Hold::Time), ("change", Hold::Change), ("delta", Hold::Change), ("trend", Hold::Change),
    ("date", Hold::Date), ("day", Hold::Date), ("ago", Hold::Ago), ("relative", Hold::Ago), ("bool", Hold::Bool), ("check", Hold::Bool), ("switch", Hold::Bool), ("tags", Hold::Tags), ("list", Hold::Tags),
    ("status", Hold::Status), ("badge", Hold::Status), ("person", Hold::Person), ("user", Hold::Person), ("link", Hold::Link), ("url", Hold::Link), ("email", Hold::Email), ("phone", Hold::Phone),
    ("progress", Hold::Progress), ("bar", Hold::Bar), ("spark", Hold::Spark), ("rating", Hold::Rating), ("image", Hold::Image), ("flag", Hold::Flag), ("code", Hold::Code), ("copy", Hold::Copy),
];

impl Hold {
    fn named(name: &str) -> Hold {
        let name = name.trim().to_lowercase();
        HOLDS.iter().find(|(known, _)| *known == name).map(|(_, hold)| *hold).unwrap_or_default()
    }

    pub fn counts(self) -> bool {
        matches!(self, Hold::Number | Hold::Money | Hold::Percent | Hold::Bytes | Hold::Time | Hold::Change | Hold::Progress | Hold::Bar | Hold::Rating)
    }

    pub fn ends(self) -> bool {
        matches!(self, Hold::Number | Hold::Money | Hold::Percent | Hold::Bytes | Hold::Time | Hold::Change)
    }

    pub fn name(self) -> &'static str {
        match self {
            Hold::Plain => "text",
            other => HOLDS.iter().find(|(_, hold)| *hold == other).map_or("text", |(name, _)| name),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn named(name: &str) -> Option<Side> {
        match name.trim().to_lowercase().as_str() {
            "left" | "start" => Some(Side::Left),
            "right" | "end" => Some(Side::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableColumn {
    pub title: String,
    pub hold: Hold,
    pub fine: bool,
    pub align: Option<Align>,
    pub width: Option<f64>,
    pub min: Option<f64>,
    pub grow: bool,
    pub pin: Option<Side>,
    pub hidden: bool,
    pub still: bool,
    pub sift: Option<String>,
    pub total: Option<String>,
    pub tip: Option<String>,
    pub class: Option<String>,
    pub format: Option<String>,
    pub currency: Option<String>,
    pub locale: Option<String>,
    pub decimals: Option<usize>,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub wrap: bool,
    pub strong: bool,
    pub heat: bool,
    pub heading: Option<String>,
    pub icon: Option<Visual>,
    pub edits: bool,
    pub needed: bool,
    pub choices: Vec<String>,
    pub tones: Vec<(String, String)>,
    pub max: Option<f64>,
}

pub fn column(title: impl Into<String>) -> TableColumn {
    TableColumn { title: title.into(), fine: true, ..TableColumn::default() }
}

macro_rules! told {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl Into<String>) -> TableColumn {
            self.$name = Some($name.into());
            self
        }
    )*};
}

macro_rules! turned {
    ($($name:ident = $field:ident)*) => {$(
        pub fn $name(mut self) -> TableColumn {
            self.$field = true;
            self
        }
    )*};
}

impl TableColumn {
    told!(total tip class format currency locale prefix suffix);
    turned!(grow = grow hide = hidden unsorted = still wrap = wrap strong = strong heat = heat edit = edits needed = needed);

    pub fn kind(mut self, kind: &str) -> TableColumn {
        self.hold = Hold::named(kind);
        self
    }

    pub fn align(mut self, side: &str) -> TableColumn {
        self.align = match side.trim().to_lowercase().as_str() {
            "right" | "end" => Some(Align::End),
            "center" | "middle" => Some(Align::Center),
            _ => Some(Align::Start),
        };
        self
    }

    pub fn width(mut self, px: impl Into<Num>) -> TableColumn {
        self.width = Some(px.into().get()).filter(|px| *px > 0.0);
        self
    }

    pub fn min(mut self, px: impl Into<Num>) -> TableColumn {
        self.min = Some(px.into().get()).filter(|px| *px > 0.0);
        self
    }

    pub fn max(mut self, max: impl Into<Num>) -> TableColumn {
        self.max = Some(max.into().get()).filter(|max| *max > 0.0);
        self
    }

    pub fn decimals(mut self, places: impl Into<Num>) -> TableColumn {
        self.decimals = Some(places.into().get().clamp(0.0, 12.0) as usize);
        self
    }

    pub fn pin(mut self, side: &str) -> TableColumn {
        self.pin = Side::named(side);
        self
    }

    pub fn filter(mut self, how: &str) -> TableColumn {
        self.sift = Some(how.trim().to_lowercase());
        self
    }

    pub fn group(mut self, heading: impl Into<String>) -> TableColumn {
        self.heading = Some(heading.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> TableColumn {
        self.icon = Some(icon.into());
        self
    }

    pub fn choices(mut self, choices: impl Into<Strs>) -> TableColumn {
        self.choices = choices.into().0;
        self
    }

    pub fn tones<A: Into<String>, B: Into<String>>(mut self, tones: impl IntoIterator<Item = (A, B)>) -> TableColumn {
        self.tones = tones.into_iter().map(|(word, color)| (word.into(), color.into())).collect();
        self
    }

    pub fn aligned(&self) -> Align {
        self.align.unwrap_or(if self.hold.ends() { Align::End } else { Align::Start })
    }

    pub fn comma(&self) -> bool {
        self.locale.as_deref().is_some_and(|_| self.style().place.point == ',')
    }

    pub fn style(&self) -> Format {
        let kind = match self.hold {
            Hold::Money => Some("money"),
            Hold::Percent | Hold::Progress | Hold::Change => Some("percent"),
            Hold::Bytes => Some("bytes"),
            Hold::Time => Some("duration"),
            _ => None,
        };
        let named = self.format.as_deref().filter(|format| self.hold.counts() && !format.is_empty());
        let coin = self.currency.as_deref().or((self.hold == Hold::Money).then_some("USD"));
        let mut format = Format::new(named.or(kind), coin, self.locale.as_deref());
        format.decimals = self.decimals;
        format.prefix = self.prefix.clone().unwrap_or_default();
        format.suffix = self.suffix.clone().unwrap_or_default();
        format
    }

    pub fn write(&self, text: &str, today: Option<Date>) -> String {
        if text.trim().is_empty() {
            return NOTHING.into();
        }
        match self.hold {
            Hold::Date => day(text, today).map_or_else(|| text.to_string(), |date| when::tongue(self.locale.as_deref()).write(date, self.format.as_deref().unwrap_or("d mmm yyyy"))),
            Hold::Ago => day(text, today).zip(today).map_or_else(|| first(text).to_string(), |(date, today)| ago(date.days() - today.days())),
            hold if hold.counts() => sums::value(self, text, today).map_or_else(|| text.to_string(), |value| self.figure(value)),
            _ => first(text).to_string(),
        }
    }

    pub fn figure(&self, value: f64) -> String {
        let text = self.style().write(value);
        if self.hold == Hold::Change && value > 0.0 { format!("+{text}") } else { text }
    }

    pub fn summed(&self, how: &str, value: f64) -> String {
        if matches!(how, "count" | "distinct" | "unique" | "yes") {
            return Format::default().write(value);
        }
        if matches!(self.hold, Hold::Date | Hold::Ago) {
            let date = Date::from_days((value / 86_400.0).floor() as i64);
            return when::tongue(self.locale.as_deref()).write(date, "d mmm yyyy");
        }
        let mut style = self.style();
        if style.decimals.is_none() && matches!(how, "avg" | "average" | "mean" | "median") {
            style.decimals = Some(if self.hold == Hold::Money { 2 } else { usize::from(value.fract() != 0.0) });
        }
        style.write(value)
    }

    pub fn sieve(&self, texts: &[&str]) -> Sieve {
        match self.sift.as_deref() {
            Some("choice" | "pick" | "list" | "select") => return Sieve::Pick,
            Some("range" | "number") => return Sieve::Range,
            Some("date" | "days") => return Sieve::Days,
            Some("text" | "words") => return Sieve::Words,
            _ => {}
        }
        match self.hold {
            Hold::Date | Hold::Ago => Sieve::Days,
            Hold::Tags | Hold::Status | Hold::Bool | Hold::Flag => Sieve::Pick,
            hold if hold.counts() || hold == Hold::Spark => Sieve::Range,
            _ if !self.choices.is_empty() || sums::few(texts) => Sieve::Pick,
            _ => Sieve::Words,
        }
    }

    pub fn sifts(&self) -> bool {
        !matches!(self.sift.as_deref(), Some("none" | "off")) && self.hold != Hold::Image
    }

    pub fn tone(&self, text: &str) -> Option<&str> {
        self.tones.iter().find(|(word, _)| word.eq_ignore_ascii_case(text.trim())).map(|(_, color)| color.as_str())
    }

    pub fn wrong(&self, text: &str, today: Option<Date>) -> Option<String> {
        let text = text.trim();
        if text.is_empty() {
            return self.needed.then(|| format!("{} is needed", self.title));
        }
        match self.hold {
            Hold::Date | Hold::Ago if day(text, today).is_none() => Some("Type a date, like 4 Dec 2026".into()),
            Hold::Email if !text.split_once('@').is_some_and(|(name, home)| !name.is_empty() && home.contains('.') && !home.ends_with('.')) => Some("Type a full email address".into()),
            hold if hold.counts() => match sums::amount(text, self.comma()) {
                None => Some("Type a number".into()),
                Some(value) if self.max.is_some_and(|max| value > max) => Some(format!("At most {}", self.figure(self.max.unwrap_or(value)))),
                Some(_) => None,
            },
            _ => None,
        }
    }

    pub fn neat(&self, text: &str, today: Option<Date>) -> String {
        let text = text.trim();
        match self.hold {
            Hold::Date | Hold::Ago => day(text, today).map_or_else(|| text.to_string(), sums::iso),
            hold if hold.counts() && !text.is_empty() => sums::amount(text, self.comma()).map_or_else(|| text.to_string(), sums::bare),
            _ => text.to_string(),
        }
    }
}

pub fn ago(days: i64) -> String {
    let far = days.unsigned_abs();
    let (count, word) = match far {
        0 => return "Today".into(),
        1 => return if days < 0 { "Yesterday" } else { "Tomorrow" }.into(),
        2..=13 => (far, "day"),
        14..=59 => (far / 7, "week"),
        60..=729 => (far / 30, "month"),
        _ => (far / 365, "year"),
    };
    let text = format!("{count} {word}{}", if count == 1 { "" } else { "s" });
    if days < 0 { format!("{text} ago") } else { format!("in {text}") }
}

macro_rules! titled {
    ($($kind:ty),*) => {$(
        impl From<$kind> for TableColumn {
            fn from(title: $kind) -> TableColumn {
                TableColumn { title: title.to_string(), ..TableColumn::default() }
            }
        }
    )*};
}
titled!(&str, String, &String, &&str, char, i32, i64, u32, u64, usize, f64);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cols(pub Vec<TableColumn>);

impl<C: Into<TableColumn>, const N: usize> From<[C; N]> for Cols {
    fn from(all: [C; N]) -> Cols {
        Cols(all.into_iter().map(Into::into).collect())
    }
}

impl<C: Into<TableColumn>> From<Vec<C>> for Cols {
    fn from(all: Vec<C>) -> Cols {
        Cols(all.into_iter().map(Into::into).collect())
    }
}

impl<C: Into<TableColumn> + Clone> From<&[C]> for Cols {
    fn from(all: &[C]) -> Cols {
        Cols(all.iter().cloned().map(Into::into).collect())
    }
}

impl<C: Into<TableColumn> + Clone> From<&Vec<C>> for Cols {
    fn from(all: &Vec<C>) -> Cols {
        Cols::from(all.as_slice())
    }
}

impl<C: Into<TableColumn> + Clone, const N: usize> From<&[C; N]> for Cols {
    fn from(all: &[C; N]) -> Cols {
        Cols::from(all.as_slice())
    }
}

impl From<Strs> for Cols {
    fn from(all: Strs) -> Cols {
        Cols::from(all.0)
    }
}

impl From<&str> for Cols {
    fn from(one: &str) -> Cols {
        Cols(vec![one.into()])
    }
}

impl From<String> for Cols {
    fn from(one: String) -> Cols {
        Cols(vec![one.into()])
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableView {
    pub name: String,
    pub sifts: Vec<(String, String)>,
    pub sort: Option<String>,
    pub icon: Option<Visual>,
}

pub fn tableview(name: impl Into<String>) -> TableView {
    TableView { name: name.into(), ..TableView::default() }
}

impl TableView {
    pub fn filter(mut self, column: impl Into<String>, rule: impl Into<String>) -> TableView {
        self.sifts.push((column.into(), rule.into()));
        self
    }

    pub fn sort(mut self, by: impl Into<String>) -> TableView {
        self.sort = Some(by.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> TableView {
        self.icon = Some(icon.into());
        self
    }
}

impl From<&str> for TableView {
    fn from(name: &str) -> TableView {
        tableview(name)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Views(pub Vec<TableView>);

impl<V: Into<TableView>, const N: usize> From<[V; N]> for Views {
    fn from(all: [V; N]) -> Views {
        Views(all.into_iter().map(Into::into).collect())
    }
}

impl<V: Into<TableView>> From<Vec<V>> for Views {
    fn from(all: Vec<V>) -> Views {
        Views(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Jobs(pub Vec<(String, Option<Visual>)>);

impl<const N: usize> From<[&str; N]> for Jobs {
    fn from(all: [&str; N]) -> Jobs {
        Jobs(all.into_iter().map(|name| (name.into(), None)).collect())
    }
}

impl From<Vec<String>> for Jobs {
    fn from(all: Vec<String>) -> Jobs {
        Jobs(all.into_iter().map(|name| (name, None)).collect())
    }
}

impl<A: Into<String>, B: Into<Visual>, const N: usize> From<[(A, B); N]> for Jobs {
    fn from(all: [(A, B); N]) -> Jobs {
        Jobs(all.into_iter().map(|(name, icon)| (name.into(), Some(icon.into()))).collect())
    }
}

impl<A: Into<String>, B: Into<Visual>> From<Vec<(A, B)>> for Jobs {
    fn from(all: Vec<(A, B)>) -> Jobs {
        Jobs(all.into_iter().map(|(name, icon)| (name.into(), Some(icon.into()))).collect())
    }
}
