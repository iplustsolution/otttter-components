use crate::{Nums, Strs};

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct PlayTime(pub f64);

pub fn seconds(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    if text.is_empty() || text.starts_with(['-', '+', ':']) {
        return None;
    }
    let mut total = 0.0;
    for part in text.split(':') {
        total = total * 60.0 + part.trim().parse::<f64>().ok().filter(|part| part.is_finite())?;
    }
    Some(total)
}

pub fn clock(time: f64, long: bool) -> String {
    let whole = if time.is_finite() { time.max(0.0) as u64 } else { 0 };
    let (hours, minutes, rest) = (whole / 3600, whole / 60 % 60, whole % 60);
    if long || hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}")
    } else {
        format!("{minutes}:{rest:02}")
    }
}

pub fn spoken(time: f64) -> String {
    let whole = if time.is_finite() { time.max(0.0) as u64 } else { 0 };
    let mut out: Vec<String> = Vec::new();
    for (count, name) in [(whole / 3600, "hour"), (whole / 60 % 60, "minute"), (whole % 60, "second")] {
        if count > 0 || name == "second" && out.is_empty() {
            out.push(format!("{count} {name}{}", if count == 1 { "" } else { "s" }));
        }
    }
    out.join(" ")
}

macro_rules! times {
    ($($ty:ty)*) => {$(
        impl From<$ty> for PlayTime {
            fn from(time: $ty) -> PlayTime {
                PlayTime((time as f64).max(0.0))
            }
        }
    )*};
}
times!(i32 i64 u32 u64 usize f32 f64);

impl From<&str> for PlayTime {
    fn from(text: &str) -> PlayTime {
        PlayTime(seconds(text).unwrap_or(0.0))
    }
}

impl From<String> for PlayTime {
    fn from(text: String) -> PlayTime {
        PlayTime::from(text.as_str())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayMark {
    pub at: f64,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayMarks(pub Vec<PlayMark>);

impl PlayMarks {
    fn sorted(mut marks: Vec<PlayMark>) -> PlayMarks {
        marks.sort_by(|one, two| one.at.total_cmp(&two.at));
        PlayMarks(marks)
    }

    pub fn at(&self, time: f64) -> Option<usize> {
        self.0.iter().rposition(|mark| mark.at <= time + 0.05)
    }
}

impl<T: Into<PlayTime>, S: ToString> From<Vec<(T, S)>> for PlayMarks {
    fn from(marks: Vec<(T, S)>) -> PlayMarks {
        PlayMarks::sorted(marks.into_iter().map(|(at, text)| PlayMark { at: at.into().0, text: text.to_string() }).collect())
    }
}

impl<T: Into<PlayTime>, S: ToString, const N: usize> From<[(T, S); N]> for PlayMarks {
    fn from(marks: [(T, S); N]) -> PlayMarks {
        PlayMarks::from(Vec::from(marks))
    }
}

impl From<&str> for PlayMarks {
    fn from(text: &str) -> PlayMarks {
        let line = |line: &str| {
            let (at, text) = line.trim().split_once(char::is_whitespace)?;
            Some(PlayMark { at: seconds(at)?, text: text.trim().to_string() })
        };
        PlayMarks::sorted(text.lines().filter_map(line).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayNote {
    pub at: f64,
    pub who: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayNotes(pub Vec<PlayNote>);

impl<T: Into<PlayTime>, W: ToString, S: ToString> From<Vec<(T, W, S)>> for PlayNotes {
    fn from(notes: Vec<(T, W, S)>) -> PlayNotes {
        let mut notes: Vec<PlayNote> = notes.into_iter().map(|(at, who, text)| PlayNote { at: at.into().0, who: who.to_string(), text: text.to_string() }).collect();
        notes.sort_by(|one, two| one.at.total_cmp(&two.at));
        PlayNotes(notes)
    }
}

impl<T: Into<PlayTime>, W: ToString, S: ToString, const N: usize> From<[(T, W, S); N]> for PlayNotes {
    fn from(notes: [(T, W, S); N]) -> PlayNotes {
        PlayNotes::from(Vec::from(notes))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayText {
    pub name: String,
    pub lang: String,
    pub src: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayTexts(pub Vec<PlayText>);

const LANGUAGES: [(&str, &str); 22] = [
    ("en", "English"), ("es", "Español"), ("hi", "हिन्दी"), ("fr", "Français"), ("de", "Deutsch"), ("it", "Italiano"), ("pt", "Português"), ("nl", "Nederlands"), ("pl", "Polski"), ("tr", "Türkçe"),
    ("ru", "Русский"), ("uk", "Українська"), ("ar", "العربية"), ("he", "עברית"), ("ja", "日本語"), ("ko", "한국어"), ("zh", "中文"), ("bn", "বাংলা"), ("ta", "தமிழ்"), ("te", "తెలుగు"), ("vi", "Tiếng Việt"), ("id", "Bahasa Indonesia"),
];

pub fn language(code: &str) -> Option<&'static str> {
    let short = code.split('-').next().unwrap_or(code);
    LANGUAGES.iter().find(|(known, _)| known.eq_ignore_ascii_case(short)).map(|(_, name)| *name)
}

impl From<&str> for PlayTexts {
    fn from(src: &str) -> PlayTexts {
        PlayTexts::from(src.to_string())
    }
}

impl From<String> for PlayTexts {
    fn from(src: String) -> PlayTexts {
        PlayTexts(if src.trim().is_empty() { Vec::new() } else { vec![PlayText { name: String::new(), lang: String::new(), src }] })
    }
}

impl<L: ToString, S: ToString, const N: usize> From<[(L, S); N]> for PlayTexts {
    fn from(texts: [(L, S); N]) -> PlayTexts {
        PlayTexts(
            texts
                .iter()
                .map(|(lang, src)| {
                    let lang = lang.to_string();
                    PlayText { name: language(&lang).map_or_else(|| lang.clone(), Into::into), lang, src: src.to_string() }
                })
                .collect(),
        )
    }
}

impl<A: ToString, L: ToString, S: ToString, const N: usize> From<[(A, L, S); N]> for PlayTexts {
    fn from(texts: [(A, L, S); N]) -> PlayTexts {
        PlayTexts(texts.iter().map(|(name, lang, src)| PlayText { name: name.to_string(), lang: lang.to_string(), src: src.to_string() }).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayFile {
    pub name: String,
    pub src: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayFiles(pub Vec<PlayFile>);

impl<A: ToString, S: Into<Strs>, const N: usize> From<[(A, S); N]> for PlayFiles {
    fn from(files: [(A, S); N]) -> PlayFiles {
        PlayFiles(files.into_iter().map(|(name, src)| PlayFile { name: name.to_string(), src: src.into().0 }).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayLink {
    pub title: String,
    pub href: String,
    pub image: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayLinks(pub Vec<PlayLink>);

impl<A: ToString, B: ToString, C: ToString, const N: usize> From<[(A, B, C); N]> for PlayLinks {
    fn from(links: [(A, B, C); N]) -> PlayLinks {
        PlayLinks(links.iter().map(|(title, href, image)| PlayLink { title: title.to_string(), href: href.to_string(), image: image.to_string() }).collect())
    }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl ToString) -> Self {
            self.$name = Some(text.to_string()).filter(|text| !text.is_empty());
            self
        }
    )*};
}

macro_rules! given {
    ($($name:ident: $ty:ty)*) => {$(
        pub fn $name(mut self, value: impl Into<$ty>) -> Self {
            self.$name = value.into();
            self
        }
    )*};
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayItem {
    pub src: Vec<String>,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub text: Option<String>,
    pub image: Option<String>,
    pub lyrics: Option<String>,
    pub preview: Option<String>,
    pub length: f64,
    pub subtitles: PlayTexts,
    pub chapters: PlayMarks,
    pub quality: PlayFiles,
    pub wave: Nums,
}

pub fn playitem(src: impl Into<Strs>) -> PlayItem {
    PlayItem { src: src.into().0, ..PlayItem::default() }
}

impl PlayItem {
    texts!(kind title artist album text image lyrics preview);
    given!(subtitles: PlayTexts chapters: PlayMarks quality: PlayFiles wave: Nums);

    pub fn length(mut self, length: impl Into<PlayTime>) -> Self {
        self.length = length.into().0;
        self
    }

    pub fn name(&self) -> String {
        self.title.clone().unwrap_or_else(|| {
            let file = self.src.first().map_or("", String::as_str).split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("");
            file.rsplit_once('.').map_or(file, |(name, _)| name).replace(['-', '_'], " ")
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CueCard {
    pub at: f64,
    pub until: Option<f64>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub image: Option<String>,
    pub button: Option<(String, String)>,
    pub choices: Vec<String>,
    pub right: Option<usize>,
    pub because: Option<String>,
    pub stops: bool,
    pub middle: bool,
}

pub fn cuecard(at: impl Into<PlayTime>, title: impl ToString) -> CueCard {
    CueCard { at: at.into().0, title: Some(title.to_string()).filter(|title| !title.is_empty()), ..CueCard::default() }
}

impl CueCard {
    texts!(text image because);

    pub fn until(mut self, until: impl Into<PlayTime>) -> Self {
        self.until = Some(until.into().0);
        self
    }

    pub fn button(mut self, text: impl ToString, href: impl ToString) -> Self {
        self.button = Some((text.to_string(), href.to_string()));
        self
    }

    pub fn choices(mut self, choices: impl Into<Strs>) -> Self {
        self.choices = choices.into().0;
        self.stops = true;
        self.middle = true;
        self
    }

    pub fn right(mut self, right: usize) -> Self {
        self.right = Some(right);
        self
    }

    pub fn stops(mut self) -> Self {
        self.stops = true;
        self
    }

    pub fn middle(mut self) -> Self {
        self.middle = true;
        self
    }

    pub fn ends(&self) -> f64 {
        self.until.filter(|until| *until > self.at).unwrap_or(self.at + 6.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub from: f64,
    pub to: f64,
    pub who: Option<String>,
    pub text: String,
}

fn plain(text: &str) -> (Option<String>, String) {
    let mut who = None;
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        let Some((tag, left)) = after.split_once('>') else {
            out.push('<');
            rest = after;
            break;
        };
        if let Some(name) = tag.strip_prefix('v').filter(|name| name.starts_with([' ', '.'])).and_then(|name| name.split_once(' ')) {
            who.get_or_insert_with(|| name.1.trim().to_string());
        }
        rest = left;
    }
    out.push_str(rest);
    let clean = out.replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&lrm;", "").replace("&rlm;", "").replace("&amp;", "&");
    (who.filter(|who| !who.is_empty()), clean)
}

fn span(line: &str) -> Option<(f64, f64)> {
    let (from, to) = line.split_once("-->")?;
    let (from, to) = (seconds(from)?, seconds(to.split_whitespace().next()?)?);
    (to > from).then_some((from, to))
}

fn stamped(line: &str) -> (Vec<f64>, &str) {
    let (mut times, mut rest) = (Vec::new(), line.trim());
    while let Some((stamp, left)) = rest.strip_prefix('[').and_then(|inner| inner.split_once(']')) {
        match seconds(stamp) {
            Some(time) => times.push(time),
            None => return (times, ""),
        }
        rest = left.trim_start();
    }
    (times, rest.trim())
}

fn sung(text: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for line in text.lines() {
        let (times, words) = stamped(line);
        lines.extend(times.into_iter().map(|from| Line { from, to: f64::MAX, who: None, text: words.to_string() }));
    }
    lines.sort_by(|one, two| one.from.total_cmp(&two.from));
    for at in 1..lines.len() {
        lines[at - 1].to = lines[at].from;
    }
    lines.retain(|line| !line.text.is_empty());
    lines
}

pub fn lines(text: &str) -> Vec<Line> {
    if !text.contains("-->") {
        return sung(text);
    }
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let mut found = Vec::new();
    for block in text.split("\n\n") {
        let mut rows = block.lines().skip_while(|row| !row.contains("-->"));
        let Some((from, to)) = rows.next().and_then(span) else { continue };
        let (mut who, mut words) = (None, Vec::new());
        for row in rows {
            let (name, row) = plain(row.trim());
            who = who.or(name);
            if !row.trim().is_empty() {
                words.push(row.trim().to_string());
            }
        }
        if !words.is_empty() {
            found.push(Line { from, to, who, text: words.join("\n") });
        }
    }
    found.sort_by(|one, two| one.from.total_cmp(&two.from));
    found
}

pub fn spoken_at(lines: &[Line], time: f64) -> Option<usize> {
    let last = lines.partition_point(|line| line.from <= time).checked_sub(1)?;
    (lines[last].to > time).then_some(last)
}

pub fn wave(seed: &str, count: usize) -> Vec<f64> {
    let mut state = crate::kit::hash(seed) | 1;
    let mut last = 0.4;
    (0..count)
        .map(|at| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = f64::from(state >> 16) / 65_535.0;
            let swell = ((at as f64 / 5.3).sin() * 0.5 + 0.5) * ((at as f64 / 17.0 + f64::from(state >> 28)).cos() * 0.25 + 0.75);
            last = last * 0.35 + (0.12 + 0.88 * noise * swell) * 0.65;
            let edge = ((at.min(count - 1 - at) as f64 + 1.0) / 5.0).min(1.0);
            (last * edge).clamp(0.08, 1.0)
        })
        .collect()
}
