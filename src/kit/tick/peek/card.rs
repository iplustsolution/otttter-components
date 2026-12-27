use crate::kit::folk::People;
use crate::kit::user::{Levels, Pairs};
use crate::{Color, Maybe, Num, Nums, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Plain,
    Person,
    Company,
    Repo,
    Issue,
    Link,
    Product,
    Place,
    Event,
    File,
    Term,
    Convert,
    Stock,
    Weather,
    Metric,
    Commit,
    Song,
    Day,
    Swatch,
    Code,
    Note,
}

impl Kind {
    pub const ALL: [Kind; 21] = [
        Kind::Plain,
        Kind::Person,
        Kind::Company,
        Kind::Repo,
        Kind::Issue,
        Kind::Link,
        Kind::Product,
        Kind::Place,
        Kind::Event,
        Kind::File,
        Kind::Term,
        Kind::Convert,
        Kind::Stock,
        Kind::Weather,
        Kind::Metric,
        Kind::Commit,
        Kind::Song,
        Kind::Day,
        Kind::Swatch,
        Kind::Code,
        Kind::Note,
    ];
}

macro_rules! peeks {
    ([$($text:ident)*] [$($number:ident)*] [$($flag:ident)*]) => {
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct Peek {
            pub kind: Kind,
            pub title: String,
            pub logo: Option<Visual>,
            pub color: Option<Color>,
            pub facts: Pairs,
            pub items: Pairs,
            pub tags: Strs,
            pub colors: Strs,
            pub languages: Levels,
            pub points: Nums,
            pub people: People,
            pub act: Option<(String, String)>,
            pub link: Option<(String, String)>,
            $(pub $text: Option<String>,)*
            $(pub $number: Option<f64>,)*
            $(pub $flag: bool,)*
        }

        impl Peek {
            $(pub fn $text(mut self, text: impl Maybe) -> Self {
                self.$text = text.maybe();
                self
            })*

            $(pub fn $number(mut self, number: impl Into<Num>) -> Self {
                self.$number = Some(number.into().get()).filter(|number| number.is_finite());
                self
            })*

            $(pub fn $flag(mut self, on: bool) -> Self {
                self.$flag = on;
                self
            })*
        }
    };
}

peeks! {
    [handle role company pronouns status status_text text location local_time picture cover href was price stock license updated state repo branch number date time author
        author_picture phonetic speech example source owner size hours distance artist album length language badge high low site signature hash]
    [followers following stars forks issues reviews rating comments added removed files change target progress minutes more_people passed checks]
    [verified playing acted private]
}

macro_rules! kinds {
    ($($name:ident $kind:ident)*) => {$(
        pub fn $name(title: impl Into<String>) -> Peek {
            Peek { kind: Kind::$kind, title: title.into(), ..Peek::default() }
        }
    )*};
}

impl Peek {
    kinds! {
        person Person
        firm Company
        repository Repo
        issue Issue
        page Link
        product Product
        place Place
        event Event
        file File
        term Term
        stock_price Stock
        weather Weather
        metric Metric
        commit Commit
        song Song
        day Day
        swatch Swatch
        code Code
        note Note
    }

    pub fn convert(from: impl Into<String>, to: impl Into<Pairs>) -> Peek {
        Peek { kind: Kind::Convert, title: from.into(), items: to.into(), ..Peek::default() }
    }

    pub fn logo(mut self, logo: impl Into<Visual>) -> Self {
        self.logo = Some(logo.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn facts(mut self, facts: impl Into<Pairs>) -> Self {
        self.facts = facts.into();
        self
    }

    pub fn items(mut self, items: impl Into<Pairs>) -> Self {
        self.items = items.into();
        self
    }

    pub fn tags(mut self, tags: impl Into<Strs>) -> Self {
        self.tags = tags.into();
        self
    }

    pub fn colors(mut self, colors: impl Into<Strs>) -> Self {
        self.colors = colors.into();
        self
    }

    pub fn languages(mut self, languages: impl Into<Levels>) -> Self {
        self.languages = languages.into();
        self
    }

    pub fn points(mut self, points: impl Into<Nums>) -> Self {
        self.points = points.into();
        self
    }

    pub fn people(mut self, people: impl Into<People>) -> Self {
        self.people = people.into();
        self
    }

    pub fn act(mut self, off: impl Into<String>, on: impl Into<String>) -> Self {
        self.act = Some((off.into(), on.into()));
        self
    }

    pub fn follow(self, on: bool) -> Self {
        self.act("", "").acted(on)
    }

    pub fn link(mut self, text: impl Into<String>, href: impl Into<String>) -> Self {
        self.link = Some((text.into(), href.into()));
        self
    }

    pub fn busy(&self) -> bool {
        self.act.is_some() || self.link.is_some() || self.href.is_some() || (self.kind == Kind::Term || self.kind == Kind::Note) && self.source.as_deref().and_then(goes).is_some()
    }
}

pub fn goes(href: &str) -> Option<String> {
    let href = href.trim();
    if let Some(known) = crate::kit::area::safe(href) {
        return Some(known);
    }
    let first = href.split(['/', '?', '#']).next().unwrap_or_default();
    let plain = !href.is_empty() && !first.contains([':', '&', '%', '\\']) && !href.starts_with("//") && !href.contains('\\') && !href.contains(|c: char| c.is_whitespace() || c.is_control());
    plain.then(|| href.to_string())
}

pub fn short(value: f64) -> String {
    let size = value.abs();
    let cut = |value: f64, unit: &str| {
        let text = if value.abs() < 100.0 { format!("{value:.1}") } else { format!("{value:.0}") };
        format!("{}{unit}", text.trim_end_matches(".0"))
    };
    if size >= 999_950_000.0 {
        cut(value / 1e9, "B")
    } else if size >= 999_950.0 {
        cut(value / 1e6, "M")
    } else if size >= 10_000.0 {
        cut(value / 1e3, "k")
    } else if value.fract() == 0.0 {
        crate::value::grouped(value)
    } else {
        crate::value::number(value)
    }
}
