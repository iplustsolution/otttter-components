use std::rc::Rc;

use super::{Act, Mind, Press};
use crate::{Maybe, Num, Visual};

pub mod draw;

const LEAVE: u32 = 260;
const REGRET: u32 = 6000;
const PRETEND: u32 = 90;
const THUMB: u32 = 160;
const PHOTO: u32 = 720;
const BIG: u32 = 1600;
const MOST_ZOOM: f64 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Ready,
    Preparing,
    Waiting,
    Sending,
    Paused,
    Resting,
    Done,
    Failed,
    Refused,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Ready => "ready",
            Stage::Preparing => "preparing",
            Stage::Waiting => "waiting",
            Stage::Sending => "sending",
            Stage::Paused => "paused",
            Stage::Resting => "resting",
            Stage::Done => "done",
            Stage::Failed => "failed",
            Stage::Refused => "refused",
        }
    }

    fn moving(self) -> bool {
        matches!(self, Stage::Preparing | Stage::Waiting | Stage::Sending | Stage::Paused | Stage::Resting)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Image,
    Video,
    Audio,
    Pdf,
    Sheet,
    Words,
    Slides,
    Zip,
    Code,
    Other,
}

const KINDS: [(Kind, &str, &[&str]); 9] = [
    (Kind::Image, "image", &["png", "jpg", "jpeg", "gif", "webp", "avif", "svg", "heic", "heif", "bmp", "ico", "tif", "tiff"]),
    (Kind::Video, "video", &["mp4", "mov", "webm", "mkv", "avi", "m4v"]),
    (Kind::Audio, "audio", &["mp3", "wav", "m4a", "ogg", "flac", "aac", "opus"]),
    (Kind::Pdf, "pdf", &["pdf"]),
    (Kind::Sheet, "sheet", &["csv", "xls", "xlsx", "ods", "numbers", "tsv"]),
    (Kind::Words, "words", &["doc", "docx", "odt", "rtf", "txt", "md", "pages"]),
    (Kind::Slides, "slides", &["ppt", "pptx", "key", "odp"]),
    (Kind::Zip, "zip", &["zip", "rar", "7z", "tar", "gz", "bz2"]),
    (Kind::Code, "code", &["js", "ts", "rs", "py", "html", "css", "json", "xml", "yaml", "yml", "toml", "sh", "sql", "go", "java", "c", "cpp"]),
];

impl Kind {
    pub fn name(self) -> &'static str {
        KINDS.iter().find(|(kind, ..)| *kind == self).map_or("other", |(_, name, _)| name)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Upfile {
    pub id: u32,
    pub name: String,
    pub size: u64,
    pub mime: String,
    pub path: String,
    pub modified: f64,
    pub token: String,
    pub width: u32,
    pub height: u32,
    pub seconds: f64,
    pub thumb: Rc<String>,
    pub text: Rc<String>,
    pub was: u64,
    pub sent: u64,
    pub stage: Stage,
    pub why: String,
    pub reply: String,
    pub url: String,
    pub given: bool,
    pub tries: u32,
    pub part: u64,
    pub leaving: bool,
}

impl Upfile {
    pub fn percent(&self) -> u32 {
        match (self.stage, self.size) {
            (Stage::Done, _) => 100,
            (_, 0) => 0,
            (_, size) => (self.sent.min(size) as f64 / size as f64 * 100.0) as u32,
        }
    }

    pub fn extension(&self) -> String {
        self.name.rsplit_once('.').filter(|(stem, end)| !stem.is_empty() && !end.is_empty() && end.len() <= 8).map(|(_, end)| end.to_ascii_lowercase()).unwrap_or_default()
    }

    pub fn kind(&self) -> Kind {
        let end = self.extension();
        let start = self.mime.split('/').next().unwrap_or_default();
        let known = KINDS.iter().find(|(_, name, ends)| ends.contains(&end.as_str()) || *name == start).map(|(kind, ..)| *kind);
        known.unwrap_or(Kind::Other)
    }

    pub fn is_done(&self) -> bool {
        self.stage == Stage::Done
    }

    fn raster(&self) -> bool {
        matches!(self.mime.as_str(), "image/png" | "image/jpeg" | "image/webp" | "image/avif" | "image/bmp")
    }

    fn counts(&self) -> bool {
        self.stage != Stage::Refused && !self.leaving
    }
}

impl From<&str> for Upfile {
    fn from(name: &str) -> Upfile {
        Upfile { name: name.into(), given: true, stage: Stage::Done, ..Upfile::default() }
    }
}

impl From<String> for Upfile {
    fn from(name: String) -> Upfile {
        Upfile::from(name.as_str())
    }
}

impl<N: ToString, U: ToString> From<(N, U)> for Upfile {
    fn from((name, url): (N, U)) -> Upfile {
        let mut file = Upfile { url: url.to_string(), ..Upfile::from(name.to_string()) };
        if file.kind() == Kind::Image {
            file.thumb = Rc::new(file.url.clone());
        }
        file
    }
}

impl<N: ToString, U: ToString> From<(N, U, u64)> for Upfile {
    fn from((name, url, size): (N, U, u64)) -> Upfile {
        Upfile { size, ..Upfile::from((name, url)) }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Given(pub Vec<Upfile>);

impl<T: Into<Upfile>, const N: usize> From<[T; N]> for Given {
    fn from(files: [T; N]) -> Given {
        Given(files.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Upfile>> From<Vec<T>> for Given {
    fn from(files: Vec<T>) -> Given {
        Given(files.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Weight(pub u64);

impl From<&str> for Weight {
    fn from(text: &str) -> Weight {
        let text = text.trim().to_ascii_lowercase();
        let cut = text.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(text.len());
        let times = match text[cut..].trim_start().chars().next() {
            Some('k') => 1024.0,
            Some('m') => 1024.0 * 1024.0,
            Some('g') => 1024.0 * 1024.0 * 1024.0,
            _ => 1.0,
        };
        Weight((text[..cut].parse::<f64>().unwrap_or(0.0) * times) as u64)
    }
}

impl From<String> for Weight {
    fn from(text: String) -> Weight {
        Weight::from(text.as_str())
    }
}

macro_rules! weights {
    ($($ty:ty)*) => {$(
        impl From<$ty> for Weight {
            fn from(bytes: $ty) -> Weight {
                Weight(bytes.max(0) as u64)
            }
        }
    )*};
}
weights!(i32 i64 u32 u64 usize);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pairs(pub Vec<(String, String)>);

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for Pairs {
    fn from(pairs: [(A, B); N]) -> Pairs {
        Pairs(pairs.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for Pairs {
    fn from(pairs: Vec<(A, B)>) -> Pairs {
        Pairs(pairs.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect())
    }
}

pub type Heard = Rc<dyn Fn(Vec<Upfile>)>;
pub type Each = Rc<dyn Fn(Upfile)>;
pub type Judge = Rc<dyn Fn(Upfile) -> Option<String>>;

pub fn heard(tell: impl Fn(Vec<Upfile>) + 'static) -> Heard {
    Rc::new(tell)
}

pub fn each(tell: impl Fn(Upfile) + 'static) -> Each {
    Rc::new(tell)
}

pub fn judge<R: Maybe>(check: impl Fn(Upfile) -> R + 'static) -> Judge {
    Rc::new(move |file| check(file).maybe())
}

pub type Address = Rc<dyn Fn(Upfile) -> String>;

pub fn address<S: Into<String>>(find: impl Fn(Upfile) -> S + 'static) -> Address {
    Rc::new(move |file| find(file).into())
}

pub trait Kept: Clone + PartialEq {
    fn kept(files: &[Upfile]) -> Self;
    fn names(&self) -> Vec<String>;
}

impl Kept for Vec<String> {
    fn kept(files: &[Upfile]) -> Self {
        files.iter().map(|file| file.name.clone()).collect()
    }
    fn names(&self) -> Vec<String> {
        self.clone()
    }
}

impl Kept for String {
    fn kept(files: &[Upfile]) -> Self {
        files.iter().map(|file| file.name.clone()).collect::<Vec<_>>().join(", ")
    }
    fn names(&self) -> Vec<String> {
        self.split(", ").filter(|name| !name.is_empty()).map(Into::into).collect()
    }
}

impl Kept for Vec<Upfile> {
    fn kept(files: &[Upfile]) -> Self {
        files.to_vec()
    }
    fn names(&self) -> Vec<String> {
        self.iter().map(|file| file.name.clone()).collect()
    }
}

impl Kept for Option<Upfile> {
    fn kept(files: &[Upfile]) -> Self {
        files.first().cloned()
    }
    fn names(&self) -> Vec<String> {
        self.iter().map(|file| file.name.clone()).collect()
    }
}

props! {
    Upload [
        "multiple", "compact", "disabled", "required", "paste", "page", "folder", "camera", "manual", "raw", "pretend", "sort", "undo",
        "clear", "totals", "preview", "turn", "crop", "nolist", "twice", "loading", "haptic", "sound", "full", "glow", "neon", "aurora", "raised", "clay",
    ] {
        title: String,
        hint: String,
        icon: Visual,
        accept: String,
        error: String,
        name: String,
        button: String,
        zone_class: String,
        icon_class: String,
        title_class: String,
        hint_class: String,
        file_class: String,
        shape: String,
        ratio: Num,
        drop_text: String,
        files: Given,
        max: Num,
        max_size: Weight,
        min_size: Weight,
        max_total: Weight,
        min_width: Num,
        min_height: Num,
        crop: Num,
        shrink: Num,
        quality: Num,
        convert: String,
        url: String,
        address: Address,
        method: String,
        field: String,
        headers: Pairs,
        fields: Pairs,
        at_once: Num,
        tries: Num,
        chunk: Weight,
        send_text: String,
        good: String,
        warn: String,
        lock: String,
        loading: bool,
        motion: String,
        check: Judge,
        change: Heard,
        done: Each,
        failed: Each,
        refused: Each,
        removed: Each,
        all: Heard,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub id: u32,
    pub image: Rc<String>,
    pub width: f64,
    pub height: f64,
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub grab: Option<(f64, f64)>,
    pub busy: bool,
}

impl Frame {
    fn spread(&self, ratio: f64) -> (f64, f64) {
        let own = if self.height > 0.0 { self.width / self.height } else { ratio };
        ((own / ratio).max(1.0) * self.zoom, (ratio / own).max(1.0) * self.zoom)
    }

    fn settle(&mut self, ratio: f64) {
        let (wide, tall) = self.spread(ratio);
        self.x = self.x.clamp(0.0, wide - 1.0);
        self.y = self.y.clamp(0.0, tall - 1.0);
    }

    fn middle(&mut self, ratio: f64) {
        let (wide, tall) = self.spread(ratio);
        (self.x, self.y) = ((wide - 1.0) / 2.0, (tall - 1.0) / 2.0);
    }

    fn zoomed(&mut self, zoom: f64, ratio: f64) {
        let (wide, tall) = self.spread(ratio);
        let (across, down) = ((self.x + 0.5) / wide, (self.y + 0.5) / tall);
        self.zoom = zoom.clamp(1.0, MOST_ZOOM);
        let (wide, tall) = self.spread(ratio);
        (self.x, self.y) = (across * wide - 0.5, down * tall - 0.5);
        self.settle(ratio);
    }

    fn area(&self, ratio: f64) -> (f64, f64, f64, f64) {
        let (wide, tall) = self.spread(ratio);
        (self.x / wide, self.y / tall, 1.0 / wide, 1.0 / tall)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tray {
    pub files: Vec<Upfile>,
    pub live: bool,
    pub over: Option<Vec<String>>,
    pub said: String,
    pub view: Option<(u32, Rc<String>)>,
    pub shown: bool,
    pub frame: Option<Frame>,
    pub queue: Vec<u32>,
    pub grip: Option<u32>,
    pub undo: Vec<(usize, Upfile)>,
    pub stamp: u32,
    pub shakes: u32,
    pub speed: f64,
    pub since: Option<(f64, f64)>,
    pub locked: bool,
}

impl Tray {
    pub fn new(files: Vec<Upfile>) -> Tray {
        let mut tray = Tray::default();
        for file in files {
            tray.admit(file);
        }
        tray
    }

    fn admit(&mut self, file: Upfile) {
        self.stamp += 1;
        self.files.push(Upfile { id: 1_000_000 + self.stamp, ..file });
    }

    pub fn kept(&self) -> Vec<Upfile> {
        self.files.iter().filter(|file| file.counts()).cloned().collect()
    }

    pub fn names(&self) -> Vec<String> {
        self.files.iter().filter(|file| file.counts()).map(|file| file.name.clone()).collect()
    }

    pub fn file(&self, id: u32) -> Option<&Upfile> {
        self.files.iter().find(|file| file.id == id)
    }

    fn with(&mut self, id: u32) -> Option<&mut Upfile> {
        self.files.iter_mut().find(|file| file.id == id)
    }

    fn signs(&self) -> Vec<(u32, Stage, u64)> {
        self.files.iter().filter(|file| file.counts()).map(|file| (file.id, file.stage, file.size)).collect()
    }

    fn weight(&self) -> (u64, u64) {
        self.files.iter().filter(|file| file.counts() && !file.given).fold((0, 0), |(sent, all), file| (sent + if file.is_done() { file.size } else { file.sent.min(file.size) }, all + file.size))
    }

    fn mind(&self) -> Mind {
        Mind { live: self.live, ..Mind::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Remove,
    Gone,
    Forget,
    Back,
    Again,
    Hold,
    Go,
    Tick,
    View,
    Step(i8),
    Toggled,
    Turn,
    Crop,
    CropDone,
    CropSkip,
    Zoom,
    Pan,
    PanMove,
    PanStop,
    PanKey,
    Shift(i8),
    Grip,
    Over,
    Loose,
    GripKey,
    Clear,
    SendAll,
    Ask,
    Camera,
    Locked,
}

#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Over(Vec<String>),
    Out,
    Added(Vec<Upfile>),
    Nothing,
    Reset,
    Names(Vec<String>),
    Seen { id: u32, width: u32, height: u32, seconds: f64, image: String, text: String },
    Sized { id: u32, width: u32, height: u32 },
    Large { id: u32, image: String },
    Altered { id: u32, name: String, size: u64, mime: String },
    Spoilt(u32),
    Going { id: u32, sent: f64, total: f64, at: f64 },
    Answer { id: u32, status: u16, body: String },
    Broken { id: u32, why: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mail {
    pub url: String,
    pub method: String,
    pub field: String,
    pub headers: Vec<(String, String)>,
    pub fields: Vec<(String, String)>,
    pub raw: bool,
    pub part: Option<(u64, u64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remake {
    pub area: Option<(f64, f64, f64, f64)>,
    pub turns: u8,
    pub most: u32,
    pub quality: f64,
    pub mime: String,
}

pub enum Job {
    Keep(Vec<u32>),
    Free(Vec<u32>),
    Look(u32, u32),
    Large(u32, u32),
    Address(u32),
    Alter(u32, Remake),
    Send(u32, Mail),
    Stop(u32),
    Later(u32, Act),
    Ask(String),
    Focus(String),
    Call(Box<dyn FnOnce()>),
    Tone(f64),
}

pub struct Kit {
    p: Upload<()>,
    pub id: String,
    uid: String,
}

const FRIENDLY: [(&str, &str); 7] = [
    ("images", "image/*"),
    ("videos", "video/*"),
    ("audio", "audio/*"),
    ("documents", ".pdf,.doc,.docx,.odt,.rtf,.txt,.md,.pages"),
    ("sheets", ".csv,.xls,.xlsx,.ods,.numbers"),
    ("slides", ".ppt,.pptx,.key,.odp"),
    ("archives", ".zip,.rar,.7z,.tar,.gz"),
];

pub fn size_text(bytes: u64) -> String {
    let mut size = bytes as f64;
    let mut unit = "B";
    for next in ["KB", "MB", "GB", "TB"] {
        if size < 1000.0 {
            break;
        }
        size /= 1024.0;
        unit = next;
    }
    if unit == "B" || size >= 100.0 {
        format!("{size:.0} {unit}")
    } else {
        format!("{} {unit}", (size * 10.0).round() / 10.0)
    }
}

fn reason(body: &str) -> Option<String> {
    let body = body.trim();
    let words = if body.starts_with('{') {
        let after = ["\"error\"", "\"message\""].iter().find_map(|key| body.split_once(key))?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        let mut words = String::new();
        let mut letters = after.chars();
        loop {
            match letters.next()? {
                '"' => break words,
                '\\' => match letters.next()? {
                    'n' | 'r' | 't' => words.push(' '),
                    'u' => {
                        let code: String = letters.by_ref().take(4).collect();
                        words.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                    }
                    other => words.push(other),
                },
                other => words.push(other),
            }
        }
    } else {
        body.to_string()
    };
    (!words.is_empty() && words.chars().count() < 120 && !words.contains(['<', '{'])).then_some(words)
}

fn clock(seconds: f64) -> String {
    let whole = seconds.round() as u64;
    match whole / 3600 {
        0 => format!("{}:{:02}", whole / 60, whole % 60),
        hours => format!("{hours}:{:02}:{:02}", whole / 60 % 60, whole % 60),
    }
}

fn left(seconds: f64) -> String {
    match seconds.ceil() as u64 {
        0 | 1 => "1 second left".into(),
        whole @ 2..=59 => format!("{whole} seconds left"),
        whole => format!("{} min left", (whole + 30) / 60),
    }
}

fn joined(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl Kit {
    pub fn new<N>(p: Upload<N>, uid: &str) -> (Kit, Vec<N>) {
        macro_rules! bare {
            ($($field:ident)*) => {
                Upload { look: p.look, kids: Vec::new(), $($field: p.$field,)* }
            };
        }
        let id = p.look.id_with("upload", uid);
        let kids = p.kids;
        let p = bare!(title hint icon accept error name button zone_class icon_class title_class hint_class file_class shape ratio drop_text files max max_size min_size max_total
            min_width min_height crop shrink quality convert url address method field headers fields at_once tries chunk send_text good warn lock loading motion
            check change done failed refused removed all);
        (Kit { p, id, uid: uid.into() }, kids)
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn shape(&self) -> &str {
        match self.p.shape.as_deref() {
            _ if self.has("compact") => "button",
            Some(shape @ ("grid" | "avatar" | "cover" | "bar" | "button")) => shape,
            _ => "zone",
        }
    }

    fn photo(&self) -> bool {
        matches!(self.shape(), "avatar" | "cover")
    }

    fn many(&self) -> bool {
        self.has("multiple") && !self.photo()
    }

    fn off(&self) -> bool {
        self.has("disabled") || self.p.lock.is_some() || self.busy()
    }

    fn busy(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn sends(&self) -> bool {
        self.p.url.as_deref().is_some_and(|url| !url.is_empty()) || self.p.address.is_some() || self.has("pretend")
    }

    pub fn paste(&self) -> bool {
        self.has("paste")
    }

    pub fn page(&self) -> bool {
        self.has("page")
    }

    pub fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }

    fn most(&self) -> Option<usize> {
        self.p.max.map(|max| max.get().max(1.0) as usize)
    }

    fn ratio(&self) -> f64 {
        let asked = self.p.crop.or(self.p.ratio).map(Num::get).filter(|ratio| ratio.is_finite() && *ratio > 0.0);
        asked.unwrap_or(if self.shape() == "cover" { 3.0 } else { 1.0 })
    }

    fn crops(&self) -> bool {
        self.has("crop") || self.p.crop.is_some()
    }

    fn accept(&self) -> Option<String> {
        let given = self.p.accept.as_deref().map(str::trim).filter(|accept| !accept.is_empty());
        let given = given.or_else(|| (self.photo() || self.crops()).then_some("image/*"))?;
        let one = |token: &str| {
            let token = token.trim();
            FRIENDLY.iter().find(|(name, _)| name.eq_ignore_ascii_case(token)).map_or_else(|| token.to_string(), |(_, real)| real.to_string())
        };
        Some(given.split(',').map(one).collect::<Vec<_>>().join(","))
    }

    fn takes(&self, name: Option<&str>, mime: &str) -> bool {
        let Some(accept) = self.accept() else { return true };
        let (name, mime) = (name.map(str::to_ascii_lowercase), mime.to_ascii_lowercase());
        accept.to_ascii_lowercase().split(',').map(str::trim).filter(|token| !token.is_empty()).any(|token| match token.strip_suffix("/*") {
            _ if token == "*" || token == "*/*" => true,
            Some(start) => {
                let guess = || Upfile { name: name.clone().unwrap_or_default(), ..Upfile::default() }.kind().name() == start;
                mime.split('/').next() == Some(start) || (mime.is_empty() && (name.is_none() || guess()))
            }
            None if token.starts_with('.') => name.as_ref().map_or(true, |name| name.ends_with(token)),
            None => mime == token || (mime.is_empty() && name.is_none()),
        })
    }

    fn taken(&self) -> String {
        let written = self.p.accept.as_deref().unwrap_or("images");
        let mut words: Vec<String> = Vec::new();
        for token in written.split(',').map(str::trim).filter(|token| !token.is_empty()) {
            let word = match token {
                "image/*" => "images".into(),
                "video/*" => "videos".into(),
                "audio/*" => "audio".into(),
                _ if FRIENDLY.iter().any(|(name, _)| *name == token) => token.into(),
                _ => token.trim_start_matches('.').rsplit('/').next().unwrap_or_default().to_ascii_uppercase(),
            };
            if !words.contains(&word) {
                words.push(word);
            }
        }
        joined(&words)
    }

    fn rules(&self) -> Option<String> {
        let p = &self.p;
        let mut words = Vec::new();
        if p.accept.is_some() {
            let taken = self.taken();
            let mut letters = taken.chars();
            words.push(letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect()));
        }
        words.extend(p.max_size.map(|most| format!("up to {}{}", size_text(most.0), if self.many() { " each" } else { "" })));
        words.extend(self.most().filter(|_| self.many()).map(|most| format!("{most} files at most")));
        words.extend(p.max_total.map(|most| format!("{} together", size_text(most.0))));
        (p.max_size.is_some() || p.max.is_some() || p.max_total.is_some()).then(|| words.join(", "))
    }

    fn refuse(&self, tray: &Tray, file: &Upfile) -> Option<String> {
        let p = &self.p;
        let kept = || tray.files.iter().filter(|other| other.counts());
        if !self.takes(Some(&file.name), &file.mime) {
            return Some(format!("Only {} can be added", self.taken()));
        }
        if let Some(most) = p.max_size.filter(|most| most.0 > 0 && file.size > most.0) {
            return Some(format!("{} is over the limit of {}", size_text(file.size), size_text(most.0)));
        }
        if let Some(least) = p.min_size.filter(|least| file.size < least.0) {
            return Some(format!("Smaller than {}", size_text(least.0)));
        }
        if !self.has("twice") && kept().any(|other| !other.given && other.name == file.name && other.path == file.path && other.modified == file.modified && (other.size == file.size || other.was == file.size)) {
            return Some("Already added".into());
        }
        if let Some(most) = self.most().filter(|most| self.many() && kept().count() >= *most) {
            return Some(format!("Only {most} {} can be added", if most == 1 { "file" } else { "files" }));
        }
        if let Some(most) = p.max_total.filter(|most| kept().map(|other| other.size).sum::<u64>() + file.size > most.0) {
            return Some(format!("All files together can be {}", size_text(most.0)));
        }
        p.check.as_ref().and_then(|check| check(file.clone()))
    }

    fn mail(&self, file: &Upfile) -> Mail {
        let p = &self.p;
        let url = p.address.as_ref().map_or_else(|| p.url.clone().unwrap_or_default(), |address| address(file.clone()));
        let mut fields = p.fields.clone().unwrap_or_default().0;
        let (part, parts) = (file.part, self.parts(file));
        if !file.path.is_empty() {
            fields.push(("path".into(), file.path.clone()));
        }
        let slice = p.chunk.filter(|_| parts > 1).map(|chunk| (part * chunk.0, ((part + 1) * chunk.0).min(file.size)));
        if slice.is_some() {
            fields.extend([("upload_id", file.token.clone()), ("part", part.to_string()), ("parts", parts.to_string()), ("size", file.size.to_string())].map(|(name, value)| (name.to_string(), value)));
        }
        Mail {
            url,
            method: p.method.clone().unwrap_or_else(|| if self.has("raw") { "PUT" } else { "POST" }.into()),
            field: p.field.clone().unwrap_or_else(|| "file".into()),
            headers: p.headers.clone().unwrap_or_default().0,
            fields,
            raw: self.has("raw"),
            part: slice,
        }
    }

    fn parts(&self, file: &Upfile) -> u64 {
        match self.p.chunk {
            Some(chunk) if chunk.0 > 0 && !self.has("raw") => file.size.div_ceil(chunk.0).max(1),
            _ => 1,
        }
    }

    fn pauses(&self, file: &Upfile) -> bool {
        self.has("pretend") || self.parts(file) > 1
    }

    fn pump(&self, tray: &mut Tray, jobs: &mut Vec<Job>) {
        let most = self.p.at_once.map_or(3, |most| most.get().max(1.0) as usize);
        loop {
            let going = tray.files.iter().filter(|file| file.stage == Stage::Sending).count();
            if going >= most {
                return;
            }
            let Some(next) = tray.files.iter_mut().find(|file| file.stage == Stage::Waiting && !file.leaving) else { return };
            next.stage = Stage::Sending;
            next.why.clear();
            jobs.push(self.post(next));
        }
    }

    fn post(&self, file: &Upfile) -> Job {
        if self.has("pretend") {
            Job::Later(PRETEND, Act::File(file.id, Deed::Tick))
        } else {
            Job::Send(file.id, self.mail(file))
        }
    }

    fn side(&self) -> u32 {
        if self.photo() { PHOTO } else if self.shape() == "grid" { THUMB * 2 } else { THUMB }
    }

    fn ready(&self, tray: &mut Tray, id: u32, jobs: &mut Vec<Job>) {
        let sends = self.sends() && !self.has("manual");
        if let Some(file) = tray.with(id) {
            file.stage = if sends { Stage::Waiting } else { Stage::Ready };
            jobs.push(Job::Look(id, self.side()));
        }
        self.pump(tray, jobs);
    }

    fn shrinks(&self, file: &Upfile) -> bool {
        file.raster() && (self.p.shrink.is_some() || self.p.convert.is_some())
    }

    fn remake(&self) -> Remake {
        let mime = match self.p.convert.as_deref().map(|kind| kind.trim_start_matches('.').to_ascii_lowercase()).as_deref() {
            Some("webp") => "image/webp",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("png") => "image/png",
            _ => "",
        };
        Remake { most: self.p.shrink.map_or(0, |most| most.get().max(0.0) as u32), quality: self.p.quality.map_or(0.0, Num::get), mime: mime.into(), ..Remake::default() }
    }

    fn prepare(&self, tray: &mut Tray, id: u32, jobs: &mut Vec<Job>) {
        let Some(file) = tray.file(id) else { return };
        if self.crops() && file.raster() {
            tray.queue.push(id);
            self.frame(tray, jobs);
        } else if self.shrinks(file) {
            jobs.push(Job::Alter(id, self.remake()));
        } else {
            self.ready(tray, id, jobs);
        }
    }

    fn frame(&self, tray: &mut Tray, jobs: &mut Vec<Job>) {
        if tray.frame.is_none() && !tray.queue.is_empty() {
            let id = tray.queue.remove(0);
            tray.frame = Some(Frame { id, zoom: 1.0, busy: true, ..Frame::default() });
            jobs.push(Job::Large(id, PHOTO));
        }
    }

    fn uncrop(&self, tray: &mut Tray, id: u32, jobs: &mut Vec<Job>) {
        tray.queue.retain(|other| *other != id);
        if tray.frame.as_ref().is_some_and(|frame| frame.id == id) {
            tray.frame = None;
            self.frame(tray, jobs);
        }
    }

    fn drop_out(&self, tray: &mut Tray, id: u32, jobs: &mut Vec<Job>) {
        self.uncrop(tray, id, jobs);
        if let Some(file) = tray.with(id) {
            if file.stage == Stage::Sending {
                jobs.push(Job::Stop(id));
            }
            if file.stage.moving() {
                file.stage = Stage::Waiting;
            }
            file.leaving = true;
        }
    }

    fn sweep(&self, tray: &mut Tray, ids: &[u32], jobs: &mut Vec<Job>) {
        let undo = self.has("undo");
        if undo && !tray.undo.is_empty() {
            let old = std::mem::take(&mut tray.undo);
            jobs.push(Job::Free(old.iter().map(|(_, file)| file.id).collect()));
        }
        let mut freed = Vec::new();
        for id in ids {
            let Some(at) = tray.files.iter().position(|file| file.id == *id && !file.leaving) else { continue };
            let file = tray.files[at].clone();
            if file.stage == Stage::Refused || !undo {
                freed.push(*id);
            } else {
                tray.undo.push((at, file.clone()));
            }
            if let Some(tell) = self.p.removed.clone().filter(|_| file.stage != Stage::Refused) {
                jobs.push(Job::Call(Box::new(move || tell(file))));
            }
        }
        for id in ids {
            self.drop_out(tray, *id, jobs);
        }
        if !freed.is_empty() {
            jobs.push(Job::Free(freed));
        }
        jobs.push(Job::Later(LEAVE, Act::File(0, Deed::Gone)));
        if !tray.undo.is_empty() {
            tray.stamp += 1;
            jobs.push(Job::Later(REGRET, Act::File(tray.stamp, Deed::Forget)));
        }
        self.pump(tray, jobs);
    }

    fn fail(&self, tray: &mut Tray, id: u32, why: String, again: bool, jobs: &mut Vec<Job>) {
        let most = self.p.tries.map_or(0, |tries| tries.get().max(0.0) as u32);
        let Some(file) = tray.with(id) else { return };
        if again && file.tries < most {
            let wait = 1000 << file.tries.min(5);
            file.tries += 1;
            file.stage = Stage::Resting;
            file.why = format!("{why}. Trying again");
            jobs.push(Job::Later(wait, Act::File(id, Deed::Again)));
        } else {
            file.stage = Stage::Failed;
            file.why = why;
            let file = file.clone();
            tray.shakes += 1;
            jobs.push(Job::Tone(196.0));
            tray.said = format!("{} was not sent. {}", file.name, file.why);
            if let Some(tell) = self.p.failed.clone() {
                jobs.push(Job::Call(Box::new(move || tell(file))));
            }
        }
        self.pump(tray, jobs);
    }

    fn arrived(&self, tray: &mut Tray, id: u32, body: &str, jobs: &mut Vec<Job>) {
        let Some(file) = tray.with(id) else { return };
        file.stage = Stage::Done;
        file.sent = file.size;
        file.why.clear();
        file.reply = body.trim().to_string();
        if file.reply.len() < 2000 && !file.reply.contains(char::is_whitespace) && (file.reply.starts_with('/') || file.reply.starts_with("https://")) {
            file.url = file.reply.clone();
        }
        let file = file.clone();
        tray.said = format!("{} was sent", file.name);
        jobs.push(Job::Tone(660.0));
        if let Some(tell) = self.p.done.clone() {
            jobs.push(Job::Call(Box::new(move || tell(file))));
        }
        self.pump(tray, jobs);
        let kept = tray.kept();
        if kept.iter().all(Upfile::is_done) {
            tray.since = None;
            tray.speed = 0.0;
            if let Some(tell) = self.p.all.clone() {
                jobs.push(Job::Call(Box::new(move || tell(kept))));
            }
        }
    }

    fn add(&self, tray: &mut Tray, files: Vec<Upfile>, jobs: &mut Vec<Job>) {
        tray.files.retain(|file| file.stage != Stage::Refused);
        let (before, mut refused) = (tray.kept(), 0);
        let mut taken: Vec<u32> = Vec::new();
        for mut file in files {
            let why = match self.refuse(tray, &file) {
                None if !self.many() && !taken.is_empty() => Some("Only one file can be added".into()),
                other => other,
            };
            if let Some(why) = why {
                refused += 1;
                file.stage = Stage::Refused;
                file.why = why;
                jobs.push(Job::Free(vec![file.id]));
                if let Some(tell) = self.p.refused.clone() {
                    let file = file.clone();
                    jobs.push(Job::Call(Box::new(move || tell(file))));
                }
                tray.files.push(file);
                continue;
            }
            file.stage = Stage::Preparing;
            taken.push(file.id);
            tray.files.push(file);
        }
        if !self.many() && !taken.is_empty() {
            let old: Vec<u32> = before.iter().map(|file| file.id).collect();
            for id in &old {
                self.drop_out(tray, *id, jobs);
            }
            tray.files.retain(|file| !old.contains(&file.id));
            jobs.push(Job::Free(old));
        }
        for id in &taken {
            self.prepare(tray, *id, jobs);
        }
        if refused > 0 {
            tray.shakes += 1;
        }
        jobs.push(Job::Tone(if taken.is_empty() { 196.0 } else { 520.0 }));
        let names: Vec<String> = taken.iter().filter_map(|id| tray.file(*id)).map(|file| file.name.clone()).collect();
        let mut said = match names.len() {
            0 => String::new(),
            1..=3 => format!("{} added", joined(&names)),
            more => format!("{more} files added"),
        };
        if refused > 0 {
            let why = tray.files.iter().rev().find(|file| file.stage == Stage::Refused).map(|file| format!("{}: {}", file.name, file.why)).unwrap_or_default();
            said = format!("{said}{}{why}", if said.is_empty() { "" } else { ". " });
        }
        tray.said = said;
    }

    pub fn hear(&self, tray: &mut Tray, news: News) -> Vec<Job> {
        let signs = tray.signs();
        let mut jobs = Vec::new();
        match news {
            News::Over(kinds) => tray.over = Some(kinds),
            News::Out => tray.over = None,
            News::Nothing => {}
            News::Added(files) => {
                tray.live = true;
                tray.over = None;
                self.add(tray, files, &mut jobs);
            }
            News::Reset => {
                let ids: Vec<u32> = tray.files.iter().filter(|file| !file.given).map(|file| file.id).collect();
                for id in &ids {
                    self.drop_out(tray, *id, &mut jobs);
                }
                tray.files.retain(|file| !ids.contains(&file.id));
                jobs.push(Job::Free(ids));
            }
            News::Names(names) => {
                let mut names = names;
                let mut gone = Vec::new();
                for file in tray.files.iter().filter(|file| file.counts()) {
                    match names.iter().position(|name| *name == file.name) {
                        Some(at) => drop(names.remove(at)),
                        None => gone.push(file.id),
                    }
                }
                for id in &gone {
                    self.drop_out(tray, *id, &mut jobs);
                }
                tray.files.retain(|file| !gone.contains(&file.id));
                jobs.push(Job::Free(gone));
                names.into_iter().for_each(|name| tray.admit(Upfile::from(name)));
            }
            News::Seen { id, width, height, seconds, image, text } => {
                if let Some(file) = tray.with(id) {
                    (file.width, file.height, file.seconds) = (width, height, seconds);
                    (file.thumb, file.text) = (Rc::new(image), Rc::new(text));
                    let least = |least: Option<Num>| least.map_or(0, |least| least.get().max(0.0) as u32);
                    let (wide, tall) = (least(self.p.min_width), least(self.p.min_height));
                    if width > 0 && (width < wide || height < tall) {
                        let was = file.stage;
                        file.why = match (wide, tall) {
                            (wide, 0) => format!("Must be at least {wide} pixels wide"),
                            (0, tall) => format!("Must be at least {tall} pixels tall"),
                            _ => format!("Must be at least {wide} × {tall} pixels"),
                        };
                        file.stage = Stage::Refused;
                        let file = file.clone();
                        tray.shakes += 1;
                        tray.said = format!("{}: {}", file.name, file.why);
                        if was == Stage::Sending {
                            jobs.push(Job::Stop(id));
                        }
                        jobs.push(Job::Free(vec![id]));
                        if let Some(tell) = self.p.refused.clone() {
                            jobs.push(Job::Call(Box::new(move || tell(file))));
                        }
                        self.pump(tray, &mut jobs);
                    }
                }
            }
            News::Sized { id, width, height } => {
                if let Some(file) = tray.with(id) {
                    (file.width, file.height) = (width, height);
                }
            }
            News::Large { id, image } => {
                let size = tray.file(id).map(|file| (file.width, file.height));
                if let Some(frame) = tray.frame.as_mut().filter(|frame| frame.id == id) {
                    frame.busy = false;
                    frame.image = Rc::new(image);
                    if let Some((width, height)) = size {
                        (frame.width, frame.height) = (width.into(), height.into());
                    }
                    frame.middle(self.ratio());
                    if frame.image.is_empty() {
                        self.uncrop(tray, id, &mut jobs);
                        self.ready(tray, id, &mut jobs);
                    }
                } else if let Some(view) = tray.view.as_mut().filter(|view| view.0 == id) {
                    view.1 = Rc::new(image);
                }
            }
            News::Altered { id, name, size, mime } => {
                let framed = tray.frame.as_ref().is_some_and(|frame| frame.id == id && frame.busy);
                if let Some(file) = tray.with(id) {
                    if size < file.size && file.was == 0 {
                        file.was = file.size;
                    }
                    (file.name, file.size, file.mime) = (name, size, mime);
                    (file.sent, file.part) = (0, 0);
                }
                if framed {
                    jobs.push(Job::Large(id, PHOTO));
                } else {
                    self.ready(tray, id, &mut jobs);
                }
            }
            News::Spoilt(id) => {
                self.uncrop(tray, id, &mut jobs);
                self.ready(tray, id, &mut jobs);
            }
            News::Going { id, sent, total, at } => {
                let chunk = self.p.chunk;
                let parts = tray.file(id).map_or(1, |file| self.parts(file));
                if let Some(file) = tray.with(id).filter(|file| file.stage == Stage::Sending && total > 0.0) {
                    let start = chunk.filter(|_| parts > 1).map_or(0, |chunk| file.part * chunk.0);
                    let length = if parts > 1 { chunk.map_or(file.size, |chunk| chunk.0.min(file.size.saturating_sub(start))) } else { file.size };
                    file.sent = start + (sent / total * length as f64) as u64;
                }
                let now = tray.weight().0 as f64;
                match tray.since {
                    Some((then, had)) if at - then >= 500.0 => {
                        let fresh = (now - had).max(0.0) / (at - then) * 1000.0;
                        tray.speed = if tray.speed > 0.0 { tray.speed * 0.6 + fresh * 0.4 } else { fresh };
                        tray.since = Some((at, now));
                    }
                    Some((then, _)) if at >= then => {}
                    _ => tray.since = Some((at, now)),
                }
            }
            News::Answer { id, status, body } => {
                let Some(file) = tray.file(id).filter(|file| file.stage == Stage::Sending) else { return jobs };
                if !(200..300).contains(&status) {
                    let why = reason(&body).unwrap_or_else(|| match status {
                        413 => "Too large for the server".to_string(),
                        401 | 403 => "The server did not allow it".to_string(),
                        _ => format!("The server answered {status}"),
                    });
                    self.fail(tray, id, why, status >= 500 || matches!(status, 408 | 425 | 429), &mut jobs);
                } else if file.part + 1 < self.parts(file) {
                    if let Some(file) = tray.with(id) {
                        file.part += 1;
                        file.tries = 0;
                        jobs.push(self.post(file));
                    }
                } else {
                    self.arrived(tray, id, &body, &mut jobs);
                }
            }
            News::Broken { id, why } => {
                if tray.file(id).is_some_and(|file| file.stage == Stage::Sending) {
                    let mut letters = why.chars();
                    let why = letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect());
                    self.fail(tray, id, why, true, &mut jobs);
                }
            }
        }
        self.after(tray, &signs, jobs)
    }

    fn after(&self, tray: &Tray, signs: &[(u32, Stage, u64)], mut jobs: Vec<Job>) -> Vec<Job> {
        if tray.signs() != signs {
            if let Some(tell) = self.p.change.clone() {
                let kept = tray.kept();
                jobs.push(Job::Call(Box::new(move || tell(kept))));
            }
        }
        if tray.live {
            let own = !self.sends();
            jobs.push(Job::Keep(tray.files.iter().filter(|file| own && file.counts() && !file.given).map(|file| file.id).collect()));
        }
        jobs
    }

    fn shift(&self, tray: &mut Tray, id: u32, to: usize) {
        if let Some(at) = tray.files.iter().position(|file| file.id == id) {
            let file = tray.files.remove(at);
            let to = to.min(tray.files.len());
            tray.said = format!("{} is now number {}", file.name, to + 1);
            tray.files.insert(to, file);
        }
    }

    pub fn act(&self, tray: &mut Tray, act: &Act, press: &Press) -> Vec<Job> {
        let signs = tray.signs();
        let mut jobs = Vec::new();
        let (id, deed) = match act {
            Act::File(id, deed) => (*id, *deed),
            Act::Undo => (0, Deed::Back),
            _ => return jobs,
        };
        if self.off() && !matches!(deed, Deed::Locked | Deed::View | Deed::Step(_) | Deed::Toggled | Deed::Tick | Deed::Gone | Deed::Forget | Deed::Again) {
            return jobs;
        }
        if !matches!(deed, Deed::View | Deed::Step(_) | Deed::Toggled | Deed::Locked) {
            tray.live = true;
        }
        let at = tray.files.iter().position(|file| file.id == id);
        match deed {
            Deed::Remove => {
                tray.said = tray.file(id).map(|file| format!("{} removed", file.name)).unwrap_or_default();
                self.sweep(tray, &[id], &mut jobs);
                if press.page == (0.0, 0.0) {
                    jobs.push(Job::Focus(self.id.clone()));
                }
            }
            Deed::Clear => {
                let ids: Vec<u32> = tray.files.iter().map(|file| file.id).collect();
                tray.said = "All files removed".into();
                self.sweep(tray, &ids, &mut jobs);
            }
            Deed::Gone => tray.files.retain(|file| !file.leaving),
            Deed::Forget if tray.stamp == id => {
                let old = std::mem::take(&mut tray.undo);
                jobs.push(Job::Free(old.iter().map(|(_, file)| file.id).collect()));
            }
            Deed::Back => {
                let mut back = std::mem::take(&mut tray.undo);
                back.sort_by_key(|(at, _)| *at);
                tray.stamp += 1;
                tray.said = "Files are back".into();
                for (at, mut file) in back {
                    tray.files.retain(|other| other.id != file.id);
                    let framed = file.stage == Stage::Preparing;
                    if file.stage == Stage::Sending || file.stage == Stage::Resting {
                        file.stage = Stage::Waiting;
                    }
                    let id = file.id;
                    tray.files.insert(at.min(tray.files.len()), file);
                    if framed {
                        self.prepare(tray, id, &mut jobs);
                    }
                }
                self.pump(tray, &mut jobs);
            }
            Deed::Again => {
                if let Some(file) = tray.with(id).filter(|file| matches!(file.stage, Stage::Failed | Stage::Resting)) {
                    if file.stage == Stage::Failed {
                        file.tries = 0;
                    }
                    file.stage = Stage::Waiting;
                    file.why.clear();
                }
                self.pump(tray, &mut jobs);
            }
            Deed::Hold => {
                if let Some(file) = tray.with(id).filter(|file| file.stage == Stage::Sending) {
                    file.stage = Stage::Paused;
                    jobs.push(Job::Stop(id));
                }
                self.pump(tray, &mut jobs);
            }
            Deed::Go => {
                if let Some(file) = tray.with(id).filter(|file| matches!(file.stage, Stage::Paused | Stage::Ready)) {
                    file.stage = Stage::Waiting;
                }
                self.pump(tray, &mut jobs);
            }
            Deed::SendAll => {
                for file in tray.files.iter_mut().filter(|file| !file.given && matches!(file.stage, Stage::Ready | Stage::Failed | Stage::Paused)) {
                    file.stage = Stage::Waiting;
                    file.tries = 0;
                    file.why.clear();
                }
                self.pump(tray, &mut jobs);
            }
            Deed::Tick => {
                let then = tray.since.map_or(1.0, |(at, _)| at);
                let going: u64 = tray.files.iter().filter(|file| file.stage == Stage::Sending).map(|file| file.size).sum();
                if let Some(file) = tray.with(id).filter(|file| file.stage == Stage::Sending) {
                    let done = file.sent + (file.size / 26).max(1);
                    if done >= file.size {
                        file.sent = file.size;
                        self.arrived(tray, id, "", &mut jobs);
                    } else {
                        jobs.push(Job::Later(PRETEND, Act::File(id, Deed::Tick)));
                        file.sent = done;
                        tray.speed = going as f64 / 26.0 / f64::from(PRETEND) * 1000.0;
                        tray.since = Some((then + f64::from(PRETEND), done as f64));
                    }
                }
            }
            Deed::View => {
                if let Some(file) = tray.file(id) {
                    let image = file.thumb.clone();
                    match file.kind() {
                        _ if file.given => {}
                        Kind::Image => jobs.push(Job::Large(id, BIG)),
                        Kind::Video | Kind::Audio => jobs.push(Job::Address(id)),
                        _ => {}
                    }
                    let playing = matches!(file.kind(), Kind::Video | Kind::Audio);
                    tray.view = Some((id, if playing { Rc::new(if file.given { file.url.clone() } else { String::new() }) } else { image }));
                }
            }
            Deed::Step(way) => {
                let seen: Vec<u32> = tray.kept().iter().filter(|file| self.sees(file)).map(|file| file.id).collect();
                let now = tray.view.as_ref().and_then(|(id, _)| seen.iter().position(|other| other == id));
                if let Some(now) = now {
                    let next = (now as isize + isize::from(way)).rem_euclid(seen.len() as isize) as usize;
                    return self.act(tray, &Act::File(seen[next], Deed::View), press);
                }
            }
            Deed::Toggled => {
                tray.shown = !tray.shown;
                if !tray.shown {
                    tray.view = None;
                }
            }
            Deed::Turn => {
                let framed = tray.frame.as_mut().filter(|frame| frame.id == id).map(|frame| frame.busy = true).is_some();
                if let Some(file) = tray.with(id).filter(|file| framed || matches!(file.stage, Stage::Ready | Stage::Failed)) {
                    if !framed {
                        file.stage = Stage::Preparing;
                    }
                    jobs.push(Job::Alter(id, Remake { turns: 1, ..Remake::default() }));
                }
            }
            Deed::Crop => {
                if let Some(file) = tray.with(id).filter(|file| file.stage == Stage::Ready) {
                    file.stage = Stage::Preparing;
                    tray.queue.push(id);
                    self.frame(tray, &mut jobs);
                }
            }
            Deed::CropDone => {
                if let Some(frame) = tray.frame.take_if_ready() {
                    let area = frame.area(self.ratio());
                    jobs.push(Job::Alter(frame.id, Remake { area: Some(area), ..self.remake() }));
                    self.frame(tray, &mut jobs);
                }
            }
            Deed::CropSkip => {
                if let Some(frame) = tray.frame.take() {
                    match tray.file(frame.id).map(|file| self.shrinks(file)) {
                        Some(true) => jobs.push(Job::Alter(frame.id, self.remake())),
                        Some(false) => self.ready(tray, frame.id, &mut jobs),
                        None => {}
                    }
                    self.frame(tray, &mut jobs);
                }
            }
            Deed::Zoom => {
                let ratio = self.ratio();
                if let (Some(frame), Ok(zoom)) = (tray.frame.as_mut(), press.value.parse::<f64>()) {
                    frame.zoomed(zoom / 100.0, ratio);
                }
            }
            Deed::Pan => {
                if let Some(frame) = &mut tray.frame {
                    frame.grab = Some(press.page);
                }
            }
            Deed::PanMove => {
                let ratio = self.ratio();
                if let Some(frame) = &mut tray.frame {
                    match frame.grab {
                        Some((x, y)) if press.buttons > 0 => {
                            let (wide, tall) = draw::stage_size(ratio);
                            frame.x -= (press.page.0 - x) / wide;
                            frame.y -= (press.page.1 - y) / tall;
                            frame.grab = Some(press.page);
                            frame.settle(ratio);
                        }
                        _ => frame.grab = None,
                    }
                }
            }
            Deed::PanStop => {
                if let Some(frame) = &mut tray.frame {
                    frame.grab = None;
                }
            }
            Deed::PanKey => {
                let ratio = self.ratio();
                let step = if press.shift { 0.1 } else { 0.02 };
                if let Some(frame) = &mut tray.frame {
                    match press.key.as_str() {
                        "ArrowLeft" => frame.x -= step,
                        "ArrowRight" => frame.x += step,
                        "ArrowUp" => frame.y -= step,
                        "ArrowDown" => frame.y += step,
                        "+" | "=" => frame.zoomed(frame.zoom + 0.1, ratio),
                        "-" => frame.zoomed(frame.zoom - 0.1, ratio),
                        _ => {}
                    }
                    frame.settle(ratio);
                }
            }
            Deed::Shift(way) => {
                if let Some(at) = at {
                    self.shift(tray, id, at.saturating_add_signed(way.into()));
                }
            }
            Deed::GripKey => {
                let way = match press.key.as_str() {
                    "ArrowUp" | "ArrowLeft" => -1,
                    "ArrowDown" | "ArrowRight" => 1,
                    _ => return jobs,
                };
                if let Some(at) = at {
                    self.shift(tray, id, at.saturating_add_signed(way));
                }
            }
            Deed::Grip => tray.grip = Some(id),
            Deed::Over => {
                if press.buttons == 0 {
                    tray.grip = None;
                } else if let (Some(held), Some(at)) = (tray.grip.filter(|held| *held != id), at) {
                    self.shift(tray, held, at);
                }
            }
            Deed::Loose => tray.grip = None,
            Deed::Ask => jobs.push(Job::Ask(self.id.clone())),
            Deed::Camera => jobs.push(Job::Ask(format!("{}-cam", self.id))),
            Deed::Locked => {
                tray.shakes += 1;
                tray.locked = true;
                tray.said = self.p.lock.clone().unwrap_or_default();
            }
            Deed::Forget => {}
        }
        self.after(tray, &signs, jobs)
    }

    fn sees(&self, file: &Upfile) -> bool {
        file.counts() && (matches!(file.kind(), Kind::Video | Kind::Audio) && (!file.given || !file.url.is_empty()) || !file.thumb.is_empty() || !file.text.is_empty())
    }
}

trait Ready {
    fn take_if_ready(&mut self) -> Option<Frame>;
}

impl Ready for Option<Frame> {
    fn take_if_ready(&mut self) -> Option<Frame> {
        if self.as_ref().is_some_and(|frame| !frame.busy) {
            self.take()
        } else {
            None
        }
    }
}

pub fn starts(kit: &Kit, bound: Option<Vec<String>>) -> Vec<Upfile> {
    let given = kit.p.files.clone().unwrap_or_default().0;
    match bound {
        Some(names) if !names.is_empty() => names.into_iter().map(|name| given.iter().find(|file| file.name == name).cloned().unwrap_or_else(|| Upfile::from(name))).collect(),
        _ => given,
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __upload {
    ($p:ident [$($b:expr)?] [$($a:tt)*]) => {{
        struct __Run {
            kit: $crate::kit::drop::Kit,
            tray: State<$crate::kit::drop::Tray>,
            write: ::std::boxed::Box<dyn ::core::ops::Fn(&[$crate::kit::drop::Upfile])>,
        }
        #[derive(Default)]
        struct __Slot {
            run: ::core::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>,
            watch: ::core::cell::Cell<::core::option::Option<files::Handle>>,
            sends: ::core::cell::RefCell<::std::vec::Vec<(u32, files::Handle)>>,
        }
        fn __tell(slot: &::std::rc::Rc<__Slot>, news: $crate::kit::drop::News) {
            let __run = slot.run.borrow().clone();
            if let ::core::option::Option::Some(__run) = __run {
                let mut __tray = __run.tray.get();
                let __jobs = __run.kit.hear(&mut __tray, news);
                __done(slot, &__run, __tray, __jobs);
            }
        }
        fn __act(slot: &::std::rc::Rc<__Slot>, act: &$crate::kit::tick::Act, press: &$crate::kit::tick::Press) {
            let __run = slot.run.borrow().clone();
            if let ::core::option::Option::Some(__run) = __run {
                let mut __tray = __run.tray.get();
                let __jobs = __run.kit.act(&mut __tray, act, press);
                __done(slot, &__run, __tray, __jobs);
            }
        }
        fn __done(slot: &::std::rc::Rc<__Slot>, run: &__Run, tray: $crate::kit::drop::Tray, jobs: ::std::vec::Vec<$crate::kit::drop::Job>) {
            use $crate::kit::drop::{Job, News};
            if run.tray.get() != tray {
                (run.write)(&tray.kept());
                run.tray.set(tray);
            }
            let __stop = |__id: u32| slot.sends.borrow_mut().retain(|(__other, __send)| {
                if *__other == __id {
                    __send.stop();
                }
                *__other != __id
            });
            for __job in jobs {
                let __now = ::std::rc::Rc::clone(slot);
                match (__job, slot.watch.get()) {
                    (Job::Call(__call), _) => __call(),
                    (Job::Ask(__input), _) => files::ask(&__input),
                    (Job::Focus(__id), _) => page::focus(&__id),
                    (Job::Later(__wait, __act_later), _) => {
                        timer::after(__wait, move || __act(&__now, &__act_later, &::core::default::Default::default()));
                    }
                    (Job::Tone(__tone), _) => {
                        let (__haptic, __sound) = run.kit.feels();
                        if __haptic {
                            vibrate::pulse(12);
                        }
                        if __sound {
                            audio::play(&audio::Tone { frequency: __tone, milliseconds: 60, volume: 0.07, ..::core::default::Default::default() });
                        }
                    }
                    (Job::Stop(__id), _) => __stop(__id),
                    (Job::Keep(__ids), ::core::option::Option::Some(__watch)) => files::keep(__watch, &run.kit.id, &__ids),
                    (Job::Free(__ids), ::core::option::Option::Some(__watch)) => files::free(__watch, &__ids),
                    (Job::Look(__id, __most), ::core::option::Option::Some(__watch)) => files::look(__watch, __id, __most, move |__seen| {
                        __tell(&__now, News::Seen { id: __id, width: __seen.width, height: __seen.height, seconds: __seen.seconds, image: __seen.image, text: __seen.text });
                    }),
                    (Job::Large(__id, __most), ::core::option::Option::Some(__watch)) => files::look(__watch, __id, __most, move |__seen| {
                        if __seen.width > 0 {
                            __tell(&__now, News::Sized { id: __id, width: __seen.width, height: __seen.height });
                        }
                        __tell(&__now, News::Large { id: __id, image: __seen.image });
                    }),
                    (Job::Address(__id), ::core::option::Option::Some(__watch)) => {
                        let __image = files::url(__watch, __id);
                        __tell(&__now, News::Large { id: __id, image: __image });
                    }
                    (Job::Alter(__id, __remake), ::core::option::Option::Some(__watch)) => {
                        let __alter = files::Alter { area: __remake.area, turns: __remake.turns, most: __remake.most, quality: __remake.quality, mime: __remake.mime };
                        files::alter(__watch, __id, __alter, move |__made| __tell(&__now, match __made {
                            ::core::result::Result::Ok(__made) => News::Altered { id: __id, name: __made.name, size: __made.size, mime: __made.mime },
                            ::core::result::Result::Err(_) => News::Spoilt(__id),
                        }));
                    }
                    (Job::Send(__id, __mail), ::core::option::Option::Some(__watch)) => {
                        let __parcel = files::Parcel { url: __mail.url, method: __mail.method, field: __mail.field, headers: __mail.headers, fields: __mail.fields, raw: __mail.raw, part: __mail.part };
                        let __send = files::send(__watch, __id, __parcel, move |__post| __tell(&__now, match __post {
                            ::core::result::Result::Ok(files::Post::Going { sent: __sent, total: __total, at: __at }) => News::Going { id: __id, sent: __sent, total: __total, at: __at },
                            ::core::result::Result::Ok(files::Post::Done(__reply)) => News::Answer { id: __id, status: __reply.status, body: __reply.body },
                            ::core::result::Result::Err(__why) => News::Broken { id: __id, why: __why.message },
                        }));
                        let mut __sends = slot.sends.borrow_mut();
                        __sends.retain(|(__other, _)| *__other != __id);
                        __sends.push((__id, __send));
                    }
                    (_, ::core::option::Option::None) => {}
                }
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, slot: &::std::rc::Rc<__Slot>, own: &[::otttter::Attr]) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __deed) in part.acts {
                let __now = ::std::rc::Rc::clone(slot);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    __act(&__now, &__deed, &$crate::kit::tick::Press { key: __e.key, value: __e.value, checked: __e.checked, shift: __e.shift, button: __e.button, buttons: __e.buttons, page: (__e.page_x, __e.page_y), offset: (__e.offset_x, __e.offset_y), ..::core::default::Default::default() });
                })) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, slot, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, own.to_vec());
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(p: $crate::kit::Upload<Node>, bound: ::core::option::Option<::std::vec::Vec<::std::string::String>>, write: ::std::boxed::Box<dyn ::core::ops::Fn(&[$crate::kit::drop::Upfile])>, own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let (__kit, __kids) = $crate::kit::drop::Kit::new(p, &__uid);
            let __tray = state($crate::kit::drop::Tray::new($crate::kit::drop::starts(&__kit, bound.clone())));
            let __slot = keep(::std::rc::Rc::<__Slot>::default()).get();
            let __seen = __tray.get();
            let __part = __kit.draw(&__seen, __kids);
            let (__id, __ways) = (__kit.id.clone(), files::Ways { paste: __kit.paste(), page: __kit.page() });
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, tray: __tray, write });
            let __first = bound.as_ref().is_some_and(|__names| __names.is_empty()) && !__seen.live && !__seen.files.is_empty();
            let __other = bound.filter(|__names| !__first && *__names != __seen.names());
            *__slot.run.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::clone(&__run));
            let (__mine, __later) = (::std::rc::Rc::clone(&__slot), ::std::rc::Rc::clone(&__slot));
            effect_with_cleanup((__id.clone(), __ways), move || {
                let __now = ::std::rc::Rc::clone(&__mine);
                let __handle = files::watch(&__id, __ways, move |__seen| {
                    use $crate::kit::drop::{News, Upfile};
                    __tell(&__now, match __seen {
                        files::Seen::Over(__kinds) => News::Over(__kinds),
                        files::Seen::Out => News::Out,
                        files::Seen::Nothing => News::Nothing,
                        files::Seen::Reset => News::Reset,
                        files::Seen::Added(__files) => News::Added(__files.into_iter().map(|__file| Upfile {
                            id: __file.id, name: __file.name, size: __file.size, mime: __file.mime, modified: __file.modified, path: __file.path, token: __file.token, ..::core::default::Default::default()
                        }).collect()),
                    });
                });
                __mine.watch.set(::core::option::Option::Some(__handle));
                move || {
                    __mine.sends.take().into_iter().for_each(|(_, __send)| __send.stop());
                    __mine.watch.set(::core::option::Option::None);
                    __handle.stop();
                }
            });
            effect(__first, move || if __first { (__run.write)(&__run.tray.get().kept()) });
            effect(__other.clone(), move || if let ::core::option::Option::Some(__names) = __other {
                __tell(&__later, $crate::kit::drop::News::Names(__names));
            });
            __node(__part, &__slot, &own)
        }
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let (__bound, __write) = $crate::__upload_bind!($($b)?);
        __draw($p, __bound, __write, __attrs)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __upload_bind {
    () => {
        (::core::option::Option::None, ::std::boxed::Box::new(|_: &[$crate::kit::drop::Upfile]| ()))
    };
    ($b:expr) => {{
        let __bound = $b;
        (::core::option::Option::Some($crate::kit::drop::Kept::names(&__bound.get())), ::std::boxed::Box::new(move |__files: &[$crate::kit::drop::Upfile]| {
            let __new = $crate::kit::drop::Kept::kept(__files);
            if __new != __bound.get() {
                __bound.set(__new);
            }
        }))
    }};
}
