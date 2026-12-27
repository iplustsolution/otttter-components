use std::fmt;

use super::words::Kind;
use crate::kit::color::math::{parse, Rgba};
use crate::kit::sect::{runner, Run};
use crate::kit::short_hash;
use crate::{Color, Num, Visual};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lasting(pub f64);

impl Lasting {
    pub fn parse(text: &str) -> Option<Lasting> {
        let text = text.trim().trim_start_matches('+').to_lowercase();
        let mut total = 0.0;
        let mut number = String::new();
        let mut found = false;
        for letter in text.chars().filter(|letter| !letter.is_whitespace()) {
            if letter.is_ascii_digit() || letter == '.' {
                number.push(letter);
                continue;
            }
            let count: f64 = number.parse().ok()?;
            total += count
                * match letter {
                    's' => 1.0,
                    'm' => 60.0,
                    'h' => 3600.0,
                    'd' => 86_400.0,
                    'w' => 604_800.0,
                    _ => return None,
                };
            number.clear();
            found = true;
        }
        if !number.is_empty() {
            total += number.parse::<f64>().ok()?;
            found = true;
        }
        found.then_some(Lasting(total))
    }

    pub fn millis(self) -> f64 {
        (self.0 * 1000.0).clamp(0.0, 2_000_000_000.0)
    }
}

impl<T: Into<Num>> From<T> for Lasting {
    fn from(seconds: T) -> Self {
        Lasting(seconds.into().get())
    }
}

impl From<&str> for Lasting {
    fn from(text: &str) -> Self {
        Lasting::parse(text).unwrap_or(Lasting(0.0))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tint {
    Named(Color),
    Own(String),
}

pub trait AsTint {
    fn tint(self) -> Option<Tint>;
}

impl AsTint for Color {
    fn tint(self) -> Option<Tint> {
        Some(Tint::Named(self))
    }
}

impl AsTint for &str {
    fn tint(self) -> Option<Tint> {
        let name = self.trim();
        if name.is_empty() || name == "auto" {
            return None;
        }
        match Color::parse(name) {
            Some(color) => Some(Tint::Named(color)),
            None if own(name).is_some() => Some(Tint::Own(name.to_string())),
            None => Some(Tint::Named(Color::from(name))),
        }
    }
}

impl AsTint for String {
    fn tint(self) -> Option<Tint> {
        self.as_str().tint()
    }
}

impl AsTint for &String {
    fn tint(self) -> Option<Tint> {
        self.as_str().tint()
    }
}

impl<T: AsTint> AsTint for Option<T> {
    fn tint(self) -> Option<Tint> {
        self.and_then(AsTint::tint)
    }
}

pub fn own(text: &str) -> Option<(String, String)> {
    let color = parse(text.trim())?.solid();
    let seen = |ground: &str, want: f64| Rgba::from_hex(ground).and_then(|ground| color.fixed(ground, want)).unwrap_or(color).hex();
    Some((seen("#ffffff", 3.4), seen("#1c1917", 3.4)))
}

pub fn dye(color: &mut Option<Color>, code: &mut Option<String>, tint: impl AsTint) {
    match tint.tint() {
        Some(Tint::Named(named)) => *color = Some(named),
        Some(Tint::Own(own)) => *code = Some(own),
        None => {}
    }
}

#[derive(Clone)]
pub struct AlertItem {
    pub id: String,
    pub kind: Option<Kind>,
    pub color: Option<Color>,
    pub title: String,
    pub text: String,
    pub icon: Option<Visual>,
    pub stamp: String,
    pub cta: String,
    pub href: String,
    pub run: Option<Run>,
}

impl fmt::Debug for AlertItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlertItem").field("id", &self.id).field("title", &self.title).field("text", &self.text).finish_non_exhaustive()
    }
}

pub fn alertitem(title: impl Into<String>) -> AlertItem {
    let title = title.into();
    AlertItem { id: short_hash(&title), kind: None, color: None, title, text: String::new(), icon: None, stamp: String::new(), cta: String::new(), href: String::new(), run: None }
}

impl AlertItem {
    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn kind(mut self, name: impl AsRef<str>) -> Self {
        self.kind = Kind::of(name.as_ref());
        self
    }

    pub fn danger(self) -> Self {
        self.kind("danger")
    }

    pub fn warning(self) -> Self {
        self.kind("warning")
    }

    pub fn success(self) -> Self {
        self.kind("success")
    }

    pub fn info(self) -> Self {
        self.kind("info")
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn stamp(mut self, stamp: impl Into<String>) -> Self {
        self.stamp = stamp.into();
        self
    }

    pub fn cta(mut self, cta: impl Into<String>) -> Self {
        self.cta = cta.into();
        self
    }

    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = href.into();
        self
    }

    pub fn onclick(mut self, run: impl Fn() + 'static) -> Self {
        self.run = Some(runner(run));
        self
    }

    pub fn shade(&self) -> Color {
        self.color.or(self.kind.map(|kind| kind.color)).unwrap_or(Color::Info)
    }

    pub fn weight(&self) -> u8 {
        match self.shade() {
            Color::Danger | Color::Red | Color::Rose => 0,
            Color::Warning | Color::Amber | Color::Orange | Color::Yellow => 1,
            Color::Success | Color::Emerald | Color::Green => 3,
            _ => 2,
        }
    }
}

impl From<&str> for AlertItem {
    fn from(title: &str) -> Self {
        alertitem(title)
    }
}

impl From<String> for AlertItem {
    fn from(title: String) -> Self {
        alertitem(title)
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for AlertItem {
    fn from((title, text): (A, B)) -> Self {
        alertitem(title).text(text)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AlertItems(pub Vec<AlertItem>);

impl AlertItems {
    pub fn sorted(mut self) -> Self {
        self.0.sort_by_key(AlertItem::weight);
        self
    }
}

impl<T: Into<AlertItem>, const N: usize> From<[T; N]> for AlertItems {
    fn from(all: [T; N]) -> Self {
        AlertItems(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<AlertItem>> From<Vec<T>> for AlertItems {
    fn from(all: Vec<T>) -> Self {
        AlertItems(all.into_iter().map(Into::into).collect())
    }
}
