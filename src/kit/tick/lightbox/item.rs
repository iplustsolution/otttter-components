use std::borrow::Cow;

use crate::kit::gallery::Pictured;
use crate::{Num, Strs};

const FILMS: [&str; 6] = ["mp4", "webm", "mov", "m4v", "ogv", "mkv"];
const SOUNDS: [&str; 7] = ["mp3", "m4a", "ogg", "oga", "wav", "aac", "flac"];
const LINE: char = '\n';
const FOLD: char = '\u{1}';
const PIECE: char = '\u{2}';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoxKind {
    #[default]
    Picture,
    Video,
    Sound,
    Web,
    Pdf,
    Code,
    Quote,
    Pair,
    Spin,
    Slot,
}

const KINDS: [(BoxKind, &str, &str); 10] = [
    (BoxKind::Picture, "picture", "picture"),
    (BoxKind::Video, "video", "video"),
    (BoxKind::Sound, "sound", "sound"),
    (BoxKind::Web, "web", "page"),
    (BoxKind::Pdf, "pdf", "document"),
    (BoxKind::Code, "code", "code"),
    (BoxKind::Quote, "quote", "quote"),
    (BoxKind::Pair, "pair", "comparison"),
    (BoxKind::Spin, "spin", "360 degree view"),
    (BoxKind::Slot, "slot", "details"),
];

impl BoxKind {
    pub fn name(self) -> &'static str {
        KINDS.iter().find(|kind| kind.0 == self).map_or("picture", |kind| kind.1)
    }

    pub fn word(self) -> &'static str {
        KINDS.iter().find(|kind| kind.0 == self).map_or("picture", |kind| kind.2)
    }

    pub fn of(address: &str) -> BoxKind {
        let bare = address.split(['?', '#']).next().unwrap_or_default();
        let end = bare.rsplit('/').next().and_then(|file| file.rsplit_once('.')).map(|(_, end)| end.to_ascii_lowercase()).unwrap_or_default();
        if FILMS.contains(&end.as_str()) {
            BoxKind::Video
        } else if SOUNDS.contains(&end.as_str()) {
            BoxKind::Sound
        } else if end == "pdf" {
            BoxKind::Pdf
        } else if framed(address).is_some() {
            BoxKind::Web
        } else {
            BoxKind::Picture
        }
    }
}

pub fn framed(address: &str) -> Option<String> {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.trim_start_matches("www.").trim_start_matches("m.");
    let clean = |id: &str| -> Option<String> {
        let id: String = id.chars().take_while(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_')).collect();
        (!id.is_empty()).then_some(id)
    };
    let tube = |id: String| format!("https://www.youtube-nocookie.com/embed/{id}?autoplay=1&rel=0");
    match host {
        "youtu.be" => clean(path).map(tube),
        "youtube.com" | "youtube-nocookie.com" => {
            let named = path.split(['?', '&']).find_map(|piece| piece.strip_prefix("v="));
            let short = ["shorts/", "embed/", "live/"].into_iter().find_map(|start| path.strip_prefix(start));
            named.or(short).and_then(clean).map(tube)
        }
        "vimeo.com" => clean(path).filter(|id| id.chars().all(|letter| letter.is_ascii_digit())).map(|id| format!("https://player.vimeo.com/video/{id}?autoplay=1")),
        _ => None,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxItem {
    pub kind: BoxKind,
    pub shot: Pictured,
    pub source: String,
    pub other: String,
    pub lang: Option<String>,
    pub by: Option<String>,
    pub cta: Option<String>,
    pub deep: Option<String>,
    pub srcset: Option<String>,
    pub sizes: Option<String>,
    pub subtitles: Option<String>,
    pub names: Option<(String, String)>,
    pub frames: Vec<String>,
}

pub fn boxitem(src: impl ToString) -> BoxItem {
    let src = src.to_string();
    match BoxKind::of(&src) {
        BoxKind::Picture => BoxItem { shot: Pictured { src, ..Pictured::default() }, ..BoxItem::default() },
        kind => BoxItem { kind, source: src, ..BoxItem::default() },
    }
}

macro_rules! shots {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl ToString) -> Self {
            self.shot = self.shot.$name(text);
            self
        }
    )*};
}

macro_rules! own {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl ToString) -> Self {
            self.$name = Some(text.to_string()).filter(|text| !text.is_empty());
            self
        }
    )*};
}

macro_rules! kinds {
    ($($name:ident $kind:ident)*) => {$(
        pub fn $name(mut self, address: impl ToString) -> Self {
            self.kind = BoxKind::$kind;
            self.source = address.to_string();
            self
        }
    )*};
}

impl BoxItem {
    shots!(id alt title text author avatar date place badge price href full blur length link tint tag);
    own!(lang by cta deep srcset sizes subtitles);
    kinds!(video Video sound Sound web Web pdf Pdf code Code quote Quote);

    pub fn poster(mut self, src: impl ToString) -> Self {
        self.shot.src = src.to_string();
        self
    }

    pub fn after(mut self, src: impl ToString) -> Self {
        self.kind = BoxKind::Pair;
        self.other = src.to_string();
        self
    }

    pub fn names(mut self, before: impl ToString, after: impl ToString) -> Self {
        self.names = Some((before.to_string(), after.to_string()));
        self
    }

    pub fn spin(mut self, frames: impl Into<Strs>) -> Self {
        self.kind = BoxKind::Spin;
        self.frames = frames.into().0;
        if self.shot.src.is_empty() {
            self.shot.src = self.frames.first().cloned().unwrap_or_default();
        }
        self
    }

    pub fn slot(mut self) -> Self {
        self.kind = BoxKind::Slot;
        self
    }

    pub fn size(mut self, wide: impl Into<Num>, tall: impl Into<Num>) -> Self {
        self.shot = self.shot.size(wide, tall);
        self
    }

    pub fn focus(mut self, x: impl Into<Num>, y: impl Into<Num>) -> Self {
        self.shot = self.shot.focus(x, y);
        self
    }

    pub fn tags(mut self, tags: impl Into<Strs>) -> Self {
        self.shot = self.shot.tags(tags);
        self
    }

    pub fn fact(mut self, name: impl ToString, value: impl ToString) -> Self {
        self.shot = self.shot.fact(name, value);
        self
    }

    pub fn pin(mut self, x: impl Into<Num>, y: impl Into<Num>, text: impl ToString) -> Self {
        self.shot = self.shot.pin(x, y, text);
        self
    }

    pub fn note(mut self, note: impl ToString) -> Self {
        self.shot = self.shot.note(note);
        self
    }

    pub fn leads(mut self, href: impl ToString) -> Self {
        self.shot = self.shot.leads(href);
        self
    }

    pub fn zooms(&self) -> bool {
        self.kind == BoxKind::Picture
    }

    pub fn foreign(&self) -> bool {
        self.source.contains("://") || self.source.starts_with("//")
    }

    pub fn says(&self) -> &str {
        self.shot.says()
    }

    pub fn told(&self) -> String {
        match (self.says(), self.kind) {
            ("", BoxKind::Quote) => self.source.clone(),
            ("", kind) => kind.word().into(),
            (says, _) => says.into(),
        }
    }

    pub fn file(&self) -> &str {
        match self.kind {
            BoxKind::Picture | BoxKind::Pair => self.deep.as_deref().unwrap_or_else(|| self.shot.big_src()),
            BoxKind::Video | BoxKind::Sound | BoxKind::Web | BoxKind::Pdf => &self.source,
            _ => "",
        }
    }

    pub fn key(&self) -> &str {
        match (&self.shot.id, self.shot.src.as_str()) {
            (Some(id), _) => id,
            (None, "") => &self.source,
            (None, src) => src,
        }
    }

    pub fn has_words(&self) -> bool {
        self.shot.title.is_some() || self.shot.text.is_some()
    }

    pub fn has_more(&self) -> bool {
        self.shot.has_details() || self.shot.price.is_some() || self.cta.is_some()
    }

    pub fn shown(&self) -> Pictured {
        let mut shot = self.shot.clone();
        shot.id = Some(self.key().into());
        if self.kind != BoxKind::Picture {
            shot.full = None;
            shot.pins.clear();
            if self.kind != BoxKind::Pair {
                shot.size = None;
            }
        }
        shot
    }

    pub fn pack(&self) -> String {
        let shot = &self.shot;
        let size = shot.size.map(|(wide, tall)| format!("{wide}{PIECE}{tall}"));
        let focus = shot.focus.map(|(x, y)| format!("{x}{PIECE}{y}"));
        let names = self.names.as_ref().map(|(before, after)| format!("{before}{PIECE}{after}"));
        let whole = |text: &str| Some(text.to_string()).filter(|text| !text.is_empty());
        let one = [
            ("k", whole(self.kind.name())), ("s", whole(&shot.src)), ("f", whole(&self.source)), ("o", whole(&self.other)), ("i", shot.id.clone()), ("a", shot.alt.clone()), ("t", shot.title.clone()),
            ("x", shot.text.clone()), ("w", shot.author.clone()), ("v", shot.avatar.clone()), ("d", shot.date.clone()), ("p", shot.place.clone()), ("c", shot.price.clone()), ("h", shot.href.clone()),
            ("F", shot.full.clone()), ("b", shot.blur.clone()), ("l", shot.link.clone()), ("T", shot.tint.clone()), ("L", self.lang.clone()), ("y", self.by.clone()), ("C", self.cta.clone()),
            ("D", self.deep.clone()), ("S", self.srcset.clone()), ("Z", self.sizes.clone()), ("u", self.subtitles.clone()), ("z", size), ("O", focus), ("N", names),
        ];
        let many = shot.tags.iter().map(|tag| ("g", tag.clone())).chain(shot.facts.iter().map(|(name, value)| ("e", format!("{name}{PIECE}{value}")))).chain(self.frames.iter().map(|frame| ("r", frame.clone())));
        let lines: Vec<String> = one.into_iter().filter_map(|(mark, value)| Some((mark, value?))).chain(many).map(|(mark, value)| format!("{mark}{}", value.replace(LINE, &FOLD.to_string()))).collect();
        lines.join("\n")
    }

    pub fn unpack(text: &str) -> BoxItem {
        let mut item = BoxItem::default();
        let two = |value: &str| value.split_once(PIECE).map(|(one, two)| (one.to_string(), two.to_string()));
        for line in text.split(LINE) {
            let mut letters = line.chars();
            let mark = letters.next();
            let value = letters.as_str().replace(FOLD, "\n");
            let some = Some(value.clone());
            match mark {
                Some('k') => item.kind = KINDS.iter().find(|kind| kind.1 == value).map_or(BoxKind::Picture, |kind| kind.0),
                Some('s') => item.shot.src = value,
                Some('f') => item.source = value,
                Some('o') => item.other = value,
                Some('i') => item.shot.id = some,
                Some('a') => item.shot.alt = some,
                Some('t') => item.shot.title = some,
                Some('x') => item.shot.text = some,
                Some('w') => item.shot.author = some,
                Some('v') => item.shot.avatar = some,
                Some('d') => item.shot.date = some,
                Some('p') => item.shot.place = some,
                Some('c') => item.shot.price = some,
                Some('h') => item.shot.href = some,
                Some('F') => item.shot.full = some,
                Some('b') => item.shot.blur = some,
                Some('l') => item.shot.link = some,
                Some('T') => item.shot.tint = some,
                Some('L') => item.lang = some,
                Some('y') => item.by = some,
                Some('C') => item.cta = some,
                Some('D') => item.deep = some,
                Some('S') => item.srcset = some,
                Some('Z') => item.sizes = some,
                Some('u') => item.subtitles = some,
                Some('z') => item.shot.size = two(&value).and_then(|(wide, tall)| Some((wide.parse().ok()?, tall.parse().ok()?))),
                Some('O') => item.shot.focus = two(&value).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))),
                Some('N') => item.names = two(&value),
                Some('g') => item.shot.tags.push(value),
                Some('e') => item.shot.facts.extend(two(&value)),
                Some('r') => item.frames.push(value),
                _ => {}
            }
        }
        item
    }
}

impl From<&str> for BoxItem {
    fn from(src: &str) -> BoxItem {
        boxitem(src)
    }
}

impl From<&&str> for BoxItem {
    fn from(src: &&str) -> BoxItem {
        boxitem(src)
    }
}

impl From<String> for BoxItem {
    fn from(src: String) -> BoxItem {
        boxitem(src)
    }
}

impl From<&String> for BoxItem {
    fn from(src: &String) -> BoxItem {
        boxitem(src)
    }
}

impl From<Cow<'_, str>> for BoxItem {
    fn from(src: Cow<'_, str>) -> BoxItem {
        boxitem(src)
    }
}

impl From<&BoxItem> for BoxItem {
    fn from(item: &BoxItem) -> BoxItem {
        item.clone()
    }
}

impl From<Pictured> for BoxItem {
    fn from(shot: Pictured) -> BoxItem {
        match shot.video.clone() {
            Some(film) => BoxItem { kind: BoxKind::Video, source: film, shot, ..BoxItem::default() },
            None => BoxItem { shot, ..BoxItem::default() },
        }
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for BoxItem {
    fn from((src, title): (A, B)) -> BoxItem {
        boxitem(src.to_string()).title(title)
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for BoxItem {
    fn from((src, title, text): (A, B, C)) -> BoxItem {
        boxitem(src.to_string()).title(title).text(text)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxItems(pub Vec<BoxItem>);

impl<S: Into<BoxItem>, const N: usize> From<[S; N]> for BoxItems {
    fn from(items: [S; N]) -> BoxItems {
        BoxItems(items.into_iter().map(Into::into).collect())
    }
}

impl<S: Into<BoxItem>> From<Vec<S>> for BoxItems {
    fn from(items: Vec<S>) -> BoxItems {
        BoxItems(items.into_iter().map(Into::into).collect())
    }
}

impl<'a, S> From<&'a [S]> for BoxItems
where
    &'a S: Into<BoxItem>,
{
    fn from(items: &'a [S]) -> BoxItems {
        BoxItems(items.iter().map(Into::into).collect())
    }
}

impl<'a, S> From<&'a Vec<S>> for BoxItems
where
    &'a S: Into<BoxItem>,
{
    fn from(items: &'a Vec<S>) -> BoxItems {
        BoxItems(items.iter().map(Into::into).collect())
    }
}

impl From<Strs> for BoxItems {
    fn from(items: Strs) -> BoxItems {
        BoxItems::from(items.0)
    }
}
