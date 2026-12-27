use std::borrow::Cow;

use crate::kit::film::guest::Projector;
use crate::{Num, Strs, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GalleryPin {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub note: Option<String>,
    pub href: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pictured {
    pub src: String,
    pub id: Option<String>,
    pub alt: Option<String>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub author: Option<String>,
    pub avatar: Option<String>,
    pub date: Option<String>,
    pub place: Option<String>,
    pub album: Option<String>,
    pub badge: Option<String>,
    pub price: Option<String>,
    pub href: Option<String>,
    pub full: Option<String>,
    pub blur: Option<String>,
    pub video: Option<String>,
    pub projector: Projector,
    pub length: Option<String>,
    pub link: Option<String>,
    pub tint: Option<String>,
    pub shape: Option<String>,
    pub icon: Option<Visual>,
    pub likes: Option<u32>,
    pub size: Option<(f64, f64)>,
    pub focus: Option<(u32, u32)>,
    pub at: Option<(f64, f64)>,
    pub tags: Vec<String>,
    pub facts: Vec<(String, String)>,
    pub pins: Vec<GalleryPin>,
    pub words: Vec<&'static str>,
}

pub fn pictured(src: impl ToString) -> Pictured {
    Pictured { src: src.to_string(), ..Pictured::default() }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl ToString) -> Self {
            self.$name = Some(text.to_string()).filter(|text| !text.is_empty());
            self
        }
    )*};
}

macro_rules! words {
    ($($name:ident)*) => {$(
        pub fn $name(mut self) -> Self {
            self.words.push(stringify!($name));
            self
        }
    )*};
}

fn percent(number: f64) -> f64 {
    if number.is_finite() { number.clamp(0.0, 100.0) } else { 50.0 }
}

impl Pictured {
    texts!(id alt title text author avatar date place album badge price href full blur length link tint shape);
    words!(big wide tall muted cover);

    pub fn video(mut self, address: impl ToString) -> Self {
        self.video = Some(address.to_string()).filter(|address| !address.is_empty());
        self.projector = Projector::ready();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn likes(mut self, count: impl Into<Num>) -> Self {
        self.likes = Some(count.into().get().max(0.0) as u32);
        self
    }

    pub fn size(mut self, wide: impl Into<Num>, tall: impl Into<Num>) -> Self {
        let (wide, tall) = (wide.into().get(), tall.into().get());
        self.size = (wide.is_finite() && tall.is_finite() && wide >= 1.0 && tall >= 1.0).then_some((wide, tall));
        self
    }

    pub fn focus(mut self, x: impl Into<Num>, y: impl Into<Num>) -> Self {
        self.focus = Some((percent(x.into().get()).round() as u32, percent(y.into().get()).round() as u32));
        self
    }

    pub fn at(mut self, x: impl Into<Num>, y: impl Into<Num>) -> Self {
        self.at = Some((percent(x.into().get()), percent(y.into().get())));
        self
    }

    pub fn tag(mut self, tag: impl ToString) -> Self {
        self.tags.push(tag.to_string());
        self
    }

    pub fn tags(mut self, tags: impl Into<Strs>) -> Self {
        self.tags.extend(tags.into().0);
        self
    }

    pub fn fact(mut self, name: impl ToString, value: impl ToString) -> Self {
        self.facts.push((name.to_string(), value.to_string()));
        self
    }

    pub fn pin(mut self, x: impl Into<Num>, y: impl Into<Num>, text: impl ToString) -> Self {
        self.pins.push(GalleryPin { x: percent(x.into().get()), y: percent(y.into().get()), text: text.to_string(), note: None, href: None });
        self
    }

    pub fn note(mut self, note: impl ToString) -> Self {
        if let Some(pin) = self.pins.last_mut() {
            pin.note = Some(note.to_string());
        }
        self
    }

    pub fn leads(mut self, href: impl ToString) -> Self {
        if let Some(pin) = self.pins.last_mut() {
            pin.href = Some(href.to_string());
        }
        self
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    pub fn key(&self) -> &str {
        self.id.as_deref().unwrap_or(&self.src)
    }

    pub fn big_src(&self) -> &str {
        self.full.as_deref().unwrap_or(&self.src)
    }

    pub fn says(&self) -> &str {
        self.alt.as_deref().or(self.title.as_deref()).unwrap_or_default()
    }

    pub fn ratio(&self) -> Option<f64> {
        self.size.map(|(wide, tall)| (wide / tall).clamp(0.2, 6.0))
    }

    pub fn is_plain(&self) -> bool {
        let bare = Pictured { src: self.src.clone(), alt: self.alt.clone(), title: self.title.clone(), ..Pictured::default() };
        *self == bare
    }

    pub fn has_details(&self) -> bool {
        self.text.is_some() || self.author.is_some() || self.date.is_some() || self.place.is_some() || !self.tags.is_empty() || !self.facts.is_empty()
    }

    pub fn finds(&self, words: &[String]) -> bool {
        let mut all = String::new();
        let texts = [&self.title, &self.alt, &self.text, &self.author, &self.place, &self.album, &self.date, &self.badge];
        for text in texts.into_iter().flatten().chain(&self.tags).chain(self.facts.iter().map(|(_, value)| value)) {
            all.push_str(&text.to_lowercase());
            all.push('\n');
        }
        words.iter().all(|word| all.contains(word.as_str()))
    }
}

impl From<&str> for Pictured {
    fn from(src: &str) -> Pictured {
        pictured(src)
    }
}

impl From<String> for Pictured {
    fn from(src: String) -> Pictured {
        Pictured { src, ..Pictured::default() }
    }
}

impl From<&String> for Pictured {
    fn from(src: &String) -> Pictured {
        pictured(src)
    }
}

impl From<Cow<'_, str>> for Pictured {
    fn from(src: Cow<'_, str>) -> Pictured {
        Pictured::from(src.into_owned())
    }
}

impl From<&&str> for Pictured {
    fn from(src: &&str) -> Pictured {
        pictured(src)
    }
}

impl From<&Pictured> for Pictured {
    fn from(item: &Pictured) -> Pictured {
        item.clone()
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for Pictured {
    fn from((src, title): (A, B)) -> Pictured {
        pictured(src.to_string()).title(title)
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for Pictured {
    fn from((src, title, text): (A, B, C)) -> Pictured {
        pictured(src.to_string()).title(title).text(text)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GalleryShots(pub Vec<Pictured>);

impl GalleryShots {
    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::with_capacity(self.0.len());
        let mut seen = std::collections::HashMap::new();
        for item in &self.0 {
            let turn = seen.entry(item.key().to_string()).or_insert(0usize);
            *turn += 1;
            keys.push(if *turn > 1 { format!("{}#{turn}", item.key()) } else { item.key().into() });
        }
        keys
    }
}

impl<S: Into<Pictured>, const N: usize> From<[S; N]> for GalleryShots {
    fn from(items: [S; N]) -> GalleryShots {
        GalleryShots(items.into_iter().map(Into::into).collect())
    }
}

impl<S: Into<Pictured>> From<Vec<S>> for GalleryShots {
    fn from(items: Vec<S>) -> GalleryShots {
        GalleryShots(items.into_iter().map(Into::into).collect())
    }
}

impl<'a, S, const N: usize> From<&'a [S; N]> for GalleryShots
where
    &'a S: Into<Pictured>,
{
    fn from(items: &'a [S; N]) -> GalleryShots {
        GalleryShots(items.iter().map(Into::into).collect())
    }
}

impl<'a, S> From<&'a [S]> for GalleryShots
where
    &'a S: Into<Pictured>,
{
    fn from(items: &'a [S]) -> GalleryShots {
        GalleryShots(items.iter().map(Into::into).collect())
    }
}

impl<'a, S> From<&'a Vec<S>> for GalleryShots
where
    &'a S: Into<Pictured>,
{
    fn from(items: &'a Vec<S>) -> GalleryShots {
        GalleryShots(items.iter().map(Into::into).collect())
    }
}

impl From<Strs> for GalleryShots {
    fn from(items: Strs) -> GalleryShots {
        GalleryShots::from(items.0)
    }
}

impl From<&str> for GalleryShots {
    fn from(src: &str) -> GalleryShots {
        GalleryShots(vec![pictured(src)])
    }
}

impl From<String> for GalleryShots {
    fn from(src: String) -> GalleryShots {
        GalleryShots(vec![Pictured::from(src)])
    }
}

impl From<Pictured> for GalleryShots {
    fn from(item: Pictured) -> GalleryShots {
        GalleryShots(vec![item])
    }
}
