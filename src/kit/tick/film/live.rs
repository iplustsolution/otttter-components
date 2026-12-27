use std::cell::RefCell;
use std::rc::Rc;

use super::clip::{self, clock, Line, PlayFile, PlayItem, PlayText};
use super::{Packed, Player};
use crate::kit::number;
use crate::kit::tick::{Part, Slots};
use crate::Num;

thread_local! {
    static NOW: RefCell<String> = const { RefCell::new(String::new()) };
}

const QUIET: f64 = 3000.0;
const SPEEDS: [f64; 7] = [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0];
const NAPS: [u32; 5] = [5, 15, 30, 45, 60];
pub const SIZES: [&str; 4] = ["small", "medium", "large", "huge"];
pub const INKS: [&str; 4] = ["white", "yellow", "cyan", "green"];
pub const BACKS: [&str; 3] = ["box", "shadow", "solid"];

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake,
    Seen,
    Wanted,
    Placed,
    Recalled,
    Check,
    Missing,
    Broken,
    Refused,
    Retry,
    Began,
    Rolling,
    Rested,
    Stuck,
    Slow(u32),
    Seeking,
    Sought,
    Known,
    Moved,
    Tick,
    Finish,
    Loud,
    Toggle,
    Face(i8),
    Stir,
    Gone,
    Rest,
    Enter,
    Edge,
    Point,
    Away,
    Slide,
    Slid,
    Key,
    KeyUp,
    Own,
    Skip(f64),
    Goto(f64),
    Volume,
    Mute,
    Speed(f64),
    Faster,
    Panel(&'static str),
    Shut,
    Side(&'static str),
    Text(Option<usize>),
    Dress(u8, usize),
    Lower,
    Quality(usize),
    Full,
    Fullness,
    NoFull,
    Tiny,
    Small(bool),
    Peek,
    Wide,
    Repeat,
    Part,
    Shuffle,
    Next,
    Prev,
    Pick(usize),
    Count(u32),
    Stay,
    Like,
    Copy,
    Send,
    Copied(bool),
    Nap(Option<u32>),
    Sleep(u32),
    Read(String, bool),
    Find,
    Follow(bool),
    Answer(usize, usize),
    Pass(usize),
    Unhint(u32),
    Unskip(u32),
    Unback,
    Again,
    Left,
    Hover(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Want {
    Play,
    Pause,
    Quiet(String),
    Seek(f64),
    Volume(f64),
    Mute(bool),
    Speed(f64),
    Full(bool),
    Small(bool),
    Copy(String),
    Share(String, String),
    Fetch(String),
    Probe(String),
    Keep(String, String),
    Recall(String),
    Look,
    Pulse,
    Focus(String),
    Bring(String),
}

#[derive(Clone, Debug, Default)]
pub struct Tap {
    pub key: String,
    pub value: String,
    pub shift: bool,
    pub other: bool,
    pub page: f64,
    pub offset: f64,
    pub pointer: String,
    pub time: f64,
    pub length: f64,
    pub paused: bool,
    pub now: f64,
    pub sound: Option<(f64, bool)>,
    pub full: bool,
    pub small: bool,
}

#[derive(Default)]
pub struct Orders {
    pub wants: Vec<Want>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Deed)>,
}

impl Orders {
    fn call(&mut self, run: impl FnOnce() + 'static) {
        self.calls.push(Box::new(run));
    }
}

#[derive(Clone, Debug)]
pub struct Lines(pub Rc<Vec<Line>>);

impl PartialEq for Lines {
    fn eq(&self, other: &Lines) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nap {
    After(u32, u32),
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Again {
    #[default]
    No,
    One,
    All,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    #[default]
    Fresh,
    Begun,
    Over,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub on: bool,
    pub roll: bool,
    pub slow: bool,
    pub phase: Phase,
    pub anchor: f64,
    pub turn: bool,
    pub len: f64,
    pub drag: Option<f64>,
    pub over: Option<f64>,
    pub idle: bool,
    pub keys: bool,
    pub touch: bool,
    pub volume: Option<f64>,
    pub mute: bool,
    pub rate: f64,
    pub text: Option<usize>,
    pub dress: [usize; 3],
    pub top: bool,
    pub quality: Option<usize>,
    pub moved: bool,
    pub pick: usize,
    pub tries: u32,
    pub panel: Option<&'static str>,
    pub back: bool,
    pub spot: usize,
    pub side: Option<&'static str>,
    pub full: bool,
    pub small: bool,
    pub wide: bool,
    pub again: Again,
    pub part: (Option<f64>, Option<f64>),
    pub at: usize,
    pub order: Vec<usize>,
    pub left: Option<u32>,
    pub chapter: Option<usize>,
    pub line: Option<usize>,
    pub sung: Option<usize>,
    pub note: Option<usize>,
    pub cue: Option<usize>,
    pub passed: Vec<usize>,
    pub answers: Vec<(usize, usize)>,
    pub texts: Vec<(String, Option<Lines>)>,
    pub lost: Vec<String>,
    pub find: String,
    pub follow: bool,
    pub liked: bool,
    pub nap: Option<Nap>,
    pub hint: Option<(&'static str, String, u32)>,
    pub skip: Option<(bool, f64, u32)>,
    pub resumed: Option<f64>,
    pub remain: bool,
    pub said: String,
}

#[derive(Clone, Debug, Default)]
pub struct Clock {
    pub anchor: f64,
    pub stamp: f64,
    pub last: f64,
    pub moved: f64,
    pub resting: bool,
    pub from: f64,
    pub to: f64,
    pub keyed: bool,
    pub tapped: (f64, i8),
    pub serial: u32,
    pub count: u32,
    pub stuck: u32,
    pub ahead: f64,
    pub resume: Option<f64>,
    pub owed: Option<f64>,
    pub wish: f64,
    pub swap: bool,
    pub screen: bool,
    pub told: f64,
    pub kept: f64,
    pub known: bool,
}

impl Clock {
    fn next(&mut self) -> u32 {
        self.serial = self.serial.wrapping_add(1);
        self.serial
    }
}

pub struct Row {
    pub icon: &'static str,
    pub name: String,
    pub value: String,
    pub on: Option<bool>,
    pub more: bool,
    pub deed: Deed,
    pub href: Option<String>,
}

fn row(icon: &'static str, name: impl Into<String>, deed: Deed) -> Row {
    Row { icon, name: name.into(), value: String::new(), on: None, more: false, deed, href: None }
}

impl Row {
    fn value(mut self, value: impl Into<String>) -> Row {
        self.value = value.into();
        self
    }

    fn on(mut self, on: bool) -> Row {
        self.on = Some(on);
        self
    }

    fn more(mut self) -> Row {
        self.more = true;
        self
    }
}

pub struct Kit {
    pub(super) p: Player<()>,
    pub(super) uid: String,
    pub(super) items: Vec<PlayItem>,
    pub(super) packed: Packed,
    pub(super) guest: bool,
}

impl Mood {
    pub fn rate(&self) -> f64 {
        if self.rate > 0.0 {
            self.rate
        } else {
            1.0
        }
    }

    pub fn loud(&self) -> f64 {
        if self.mute {
            0.0
        } else {
            self.volume.unwrap_or(1.0)
        }
    }

    pub fn begun(&self) -> bool {
        matches!(self.phase, Phase::Begun | Phase::Over)
    }

    pub fn now(&self) -> f64 {
        self.drag.unwrap_or(self.anchor)
    }
}

pub fn times(rate: f64) -> String {
    format!("{}×", number(rate))
}

impl Kit {
    pub fn new<N>(p: Player<N>, uid: &str) -> (Kit, Slots<N>) {
        let (mut p, packed, slots) = p.split();
        let list = p.playlist.take().map(|list| list.0).filter(|list| !list.is_empty());
        let items = list.unwrap_or_else(|| {
            vec![PlayItem {
                src: p.files(),
                kind: p.kind.clone(),
                title: p.title.clone(),
                artist: p.artist.clone(),
                album: p.album.clone(),
                text: p.text.clone(),
                image: if p.sound().is_some() { p.cover.clone().or_else(|| p.poster.clone()) } else { p.poster.clone() },
                lyrics: p.lyrics.clone(),
                preview: p.preview.clone(),
                length: p.length.map_or(0.0, |length| length.0),
                subtitles: p.subtitles.clone().unwrap_or_default(),
                chapters: p.chapters.clone().unwrap_or_default(),
                quality: p.quality.clone().unwrap_or_default(),
                wave: p.wave.clone().unwrap_or_default(),
            }]
        });
        (Kit { p, uid: uid.to_string(), items, packed, guest: false }, slots)
    }

    pub fn media(&self) -> String {
        format!("{}-film", self.uid)
    }

    pub fn stage(&self) -> String {
        format!("{}-stage", self.uid)
    }

    pub(super) fn id(&self, name: &str) -> String {
        format!("{}-{name}", self.uid)
    }

    pub fn wanted(&self) -> Option<bool> {
        self.p.playing.as_ref().map(|tie| (tie.read)())
    }

    pub fn placed(&self) -> Option<f64> {
        self.p.at.as_ref().map(|tie| (tie.read)())
    }

    pub(super) fn item(&self, mood: &Mood) -> &PlayItem {
        &self.items[mood.at.min(self.items.len() - 1)]
    }

    pub(super) fn many(&self) -> bool {
        self.items.len() > 1
    }

    pub(super) fn sounds(&self) -> bool {
        self.p.sound().is_some()
    }

    pub(super) fn len(&self, mood: &Mood) -> f64 {
        if mood.len > 0.0 {
            mood.len
        } else {
            self.item(mood).length
        }
    }

    pub(super) fn files<'a>(&'a self, mood: &Mood) -> &'a [String] {
        let item = self.item(mood);
        match self.sharp(mood) {
            Some(file) if mood.quality.is_some() || item.src.is_empty() => &file.src,
            _ => &item.src,
        }
    }

    pub(super) fn sharp<'a>(&'a self, mood: &Mood) -> Option<&'a PlayFile> {
        self.item(mood).quality.0.get(self.grade(mood))
    }

    pub(super) fn grade(&self, mood: &Mood) -> usize {
        let item = self.item(mood);
        let same = || item.quality.0.iter().position(|file| file.src.iter().any(|src| item.src.contains(src)));
        mood.quality.or_else(same).unwrap_or(0)
    }

    pub(super) fn back(&self) -> f64 {
        self.span(self.p.back, if self.p.has("podcast") { 15.0 } else { 10.0 })
    }

    pub(super) fn ahead(&self) -> f64 {
        self.span(self.p.skip, if self.p.has("podcast") { 30.0 } else { 10.0 })
    }

    fn span(&self, given: Option<Num>, usual: f64) -> f64 {
        given.or(self.p.skip).map(Num::get).filter(|skip| skip.is_finite() && *skip > 0.0).unwrap_or(usual)
    }

    pub(super) fn speeds(&self) -> Vec<f64> {
        let own: Vec<f64> = self.p.speeds.iter().flat_map(|speeds| speeds.iter().copied()).filter(|speed| (0.0625..=16.0).contains(speed)).collect();
        match (own.is_empty(), self.p.has("voice")) {
            (false, _) => own,
            (_, true) => vec![1.0, 1.5, 2.0],
            _ => SPEEDS.to_vec(),
        }
    }

    pub(super) fn tracks<'a>(&'a self, mood: &Mood) -> &'a [PlayText] {
        &self.item(mood).subtitles.0
    }

    pub(super) fn usual(&self, mood: &Mood) -> Option<usize> {
        let tracks = self.tracks(mood);
        let own = self.p.lang.as_deref().and_then(|lang| tracks.iter().position(|text| text.lang.eq_ignore_ascii_case(lang)));
        own.or_else(|| (!tracks.is_empty()).then_some(0))
    }

    pub(super) fn lines<'a>(&self, mood: &'a Mood, src: &str) -> Option<&'a [Line]> {
        mood.texts.iter().find(|(known, _)| known == src).and_then(|(_, lines)| lines.as_ref()).map(|lines| lines.0.as_slice())
    }

    pub(super) fn talk<'a>(&self, mood: &'a Mood) -> Option<&'a [Line]> {
        let track = mood.text.or_else(|| self.usual(mood))?;
        self.lines(mood, &self.tracks(mood).get(track)?.src)
    }

    pub(super) fn words<'a>(&self, mood: &'a Mood) -> Option<&'a [Line]> {
        self.lines(mood, self.item(mood).lyrics.as_deref()?)
    }

    fn hearing(&self) -> bool {
        self.p.has("transcript") || self.sounds()
    }

    fn time(&self, mood: &Mood, clock: &Clock, now: f64) -> f64 {
        let run = if mood.roll { ((now - clock.stamp) / 1000.0).max(0.0) * mood.rate() } else { 0.0 };
        let time = clock.anchor + run;
        match self.len(mood) {
            len if len > 0.0 => time.min(len),
            _ => time,
        }
    }

    fn sync(&self, mood: &mut Mood, clock: &mut Clock, time: f64, now: f64) {
        clock.anchor = time;
        clock.stamp = now;
        mood.anchor = (time * 1000.0).round() / 1000.0;
        mood.turn = !mood.turn;
    }

    fn seek(&self, mood: &mut Mood, clock: &mut Clock, to: f64, now: f64, orders: &mut Orders) {
        let len = self.len(mood);
        let to = if len > 0.0 { to.clamp(0.0, len) } else { to.max(0.0) };
        orders.wants.push(Want::Seek(to));
        clock.owed = None;
        clock.wish = to;
        mood.roll = false;
        if mood.phase == Phase::Over {
            mood.phase = Phase::Begun;
        }
        mood.left = None;
        self.sync(mood, clock, to, now);
        clock.last = to;
        self.place(mood, clock, to, false, orders);
        if let Some(tell) = self.p.onseek.clone() {
            orders.call(move || tell(to));
        }
        self.tell(clock, to, true, orders);
    }

    fn tell(&self, clock: &mut Clock, time: f64, now: bool, orders: &mut Orders) {
        let Some(tie) = &self.p.at else { return };
        if now || time.floor() != clock.told.floor() {
            clock.told = time;
            let write = Rc::clone(&tie.write);
            orders.call(move || write(time));
        }
    }

    fn told(&self, on: bool, orders: &mut Orders) {
        if let Some(tie) = &self.p.playing {
            let write = Rc::clone(&tie.write);
            orders.call(move || write(on));
        }
    }

    fn hint(&self, mood: &mut Mood, clock: &mut Clock, icon: &'static str, text: impl Into<String>, orders: &mut Orders) {
        let serial = clock.next();
        let text = text.into();
        mood.said = text.clone();
        mood.hint = Some((icon, text, serial));
        orders.later.push((900, Deed::Unhint(serial)));
    }

    fn cues(&self) -> &[clip::CueCard] {
        self.p.cues.as_ref().map_or(&[], |cues| &cues.0)
    }

    fn place(&self, mood: &mut Mood, clock: &mut Clock, time: f64, flows: bool, orders: &mut Orders) {
        let chapter = self.item(mood).chapters.at(time);
        if chapter != mood.chapter {
            mood.chapter = chapter;
            let named = chapter.and_then(|at| Some((at, self.item(mood).chapters.0.get(at)?.text.clone())));
            if let (Some(tell), Some((at, name))) = (self.p.onchapter.clone(), named) {
                orders.call(move || tell(at, name));
            }
        }
        let line = self.talk(mood).and_then(|lines| clip::spoken_at(lines, time));
        if line != mood.line {
            mood.line = line;
            if let (Some(at), true, "transcript") = (line, mood.follow, self.side(mood)) {
                orders.wants.push(Want::Bring(self.id(&format!("say{at}"))));
            }
        }
        let sung = self.words(mood).and_then(|lines| clip::spoken_at(lines, time));
        if sung != mood.sung {
            mood.sung = sung;
            if let (Some(at), "lyrics") = (sung, self.side(mood)) {
                orders.wants.push(Want::Bring(self.id(&format!("sing{at}"))));
            }
        }
        mood.note = self.p.comments.as_ref().and_then(|notes| notes.0.iter().rposition(|note| note.at <= time && time < note.at + 4.0));
        let holds = mood.cue.is_some_and(|at| self.cues().get(at).is_some_and(|cue| cue.stops) && !mood.passed.contains(&at));
        if holds && flows {
            return;
        }
        let before = clock.last;
        let shown = self.cues().iter().enumerate().position(|(at, cue)| {
            !mood.passed.contains(&at) && if cue.stops { flows && before < cue.at && cue.at <= time && time - before < 1.5 } else { cue.at <= time && time < cue.ends() }
        });
        mood.cue = shown;
        if shown.is_some_and(|at| self.cues()[at].stops) {
            orders.wants.push(Want::Pause);
            mood.panel = None;
        }
    }

    fn ahead_of(&self, mood: &Mood, time: f64) -> Option<f64> {
        let mut near: Vec<f64> = Vec::new();
        for lines in [self.talk(mood), self.words(mood)].into_iter().flatten() {
            let at = lines.partition_point(|line| line.from <= time);
            near.extend(lines.get(at).map(|line| line.from));
            near.extend(at.checked_sub(1).map(|last| lines[last].to));
        }
        near.extend(self.item(mood).chapters.0.iter().map(|mark| mark.at));
        near.extend(self.cues().iter().map(|cue| cue.at));
        near.extend(mood.part.1);
        near.extend(self.p.end.map(|end| end.0));
        near.into_iter().filter(|at| *at > time && *at - time < 0.32 * mood.rate()).min_by(f64::total_cmp)
    }

    fn bounds(&self, mood: &mut Mood, clock: &mut Clock, time: f64, now: f64, orders: &mut Orders) -> bool {
        if let (Some(from), Some(to)) = mood.part {
            if time >= to - 0.02 {
                self.seek(mood, clock, from, now, orders);
                return true;
            }
        }
        let end = self.p.end.map(|end| end.0).filter(|end| *end > 0.0 && time >= end - 0.02 && clock.last < *end);
        if end.is_some() && mood.on {
            let start = self.p.start.map_or(0.0, |start| start.0);
            if mood.again == Again::One {
                self.seek(mood, clock, start, now, orders);
            } else {
                orders.wants.push(Want::Pause);
                self.finish(mood, clock, orders);
            }
            return true;
        }
        false
    }

    fn flow(&self, mood: &mut Mood, clock: &mut Clock, time: f64, now: f64, orders: &mut Orders) {
        if !self.bounds(mood, clock, time, now, orders) {
            self.place(mood, clock, time, true, orders);
            clock.last = time;
            self.tell(clock, time, false, orders);
        }
        if let Some(next) = self.ahead_of(mood, time).filter(|next| *next != clock.ahead && mood.roll) {
            clock.ahead = next;
            orders.later.push((((next - time) / mood.rate() * 1000.0) as u32 + 12, Deed::Tick));
        }
    }

    fn keep(&self, mood: &Mood, time: f64, orders: &mut Orders) {
        let Some(name) = self.p.remember.clone() else { return };
        let len = self.len(mood);
        let time = if mood.phase == Phase::Over || len > 0.0 && time > len * 0.97 { 0.0 } else { time };
        let text = mood.text.map_or(-1, |at| at as i64);
        let [size, ink, back] = mood.dress;
        let saved = format!("{time:.1};{};{};{};{text};{};{size};{ink};{back};{}", mood.volume.unwrap_or(1.0), u8::from(mood.mute), mood.rate(), mood.at, u8::from(mood.liked));
        orders.wants.push(Want::Keep(name, saved));
    }

    fn recall(&self, mood: &mut Mood, clock: &mut Clock, saved: &str, now: f64, orders: &mut Orders) {
        let fields: Vec<f64> = saved.split(';').map(|field| field.parse().unwrap_or(0.0)).collect();
        let [time, volume, mute, rate, text, at, size, ink, back, liked] = fields[..] else { return };
        mood.volume = Some(volume.clamp(0.0, 1.0));
        orders.wants.push(Want::Volume(volume.clamp(0.0, 1.0)));
        if !self.p.has("autoplay") && mute > 0.0 {
            mood.mute = true;
            orders.wants.push(Want::Mute(true));
        }
        if rate > 0.0 && rate != 1.0 {
            mood.rate = rate;
            orders.wants.push(Want::Speed(rate));
        }
        mood.liked = liked > 0.0;
        mood.dress = [(size as usize).min(SIZES.len() - 1), (ink as usize).min(INKS.len() - 1), (back as usize).min(BACKS.len() - 1)];
        if at > 0.0 && (at as usize) < self.items.len() && !mood.begun() {
            mood.at = at as usize;
            mood.moved = true;
            mood.len = 0.0;
        }
        mood.text = (text >= 0.0).then_some(text as usize).filter(|text| *text < self.tracks(mood).len());
        self.gather(mood, orders);
        let len = self.len(mood);
        if time > 5.0 && (len <= 0.0 || time < len * 0.97) && !mood.on {
            self.seek(mood, clock, time, now, orders);
            clock.resume = Some(time);
            mood.resumed = Some(time);
        }
    }

    fn gather(&self, mood: &mut Mood, orders: &mut Orders) {
        let track = mood.text.or_else(|| self.usual(mood).filter(|_| self.hearing()));
        let talk = track.and_then(|at| self.tracks(mood).get(at)).map(|text| text.src.clone());
        for src in talk.into_iter().chain(self.item(mood).lyrics.clone()) {
            if mood.texts.iter().any(|(known, _)| *known == src) {
                continue;
            }
            let lines = src.contains('\n').then(|| Lines(Rc::new(clip::lines(&src))));
            if lines.is_none() {
                orders.wants.push(Want::Fetch(src.clone()));
            }
            mood.texts.push((src, lines));
        }
    }

    fn finish(&self, mood: &mut Mood, clock: &mut Clock, orders: &mut Orders) {
        mood.on = false;
        mood.roll = false;
        mood.slow = false;
        mood.idle = false;
        mood.phase = Phase::Over;
        self.told(false, orders);
        if mood.nap == Some(Nap::End) {
            mood.nap = None;
            return;
        }
        if self.p.has("nonext") || self.beside(mood, true).is_none() {
            return;
        }
        if self.sounds() {
            orders.later.push((0, Deed::Next));
            return;
        }
        let wait = self.p.next.map_or(5.0, Num::get).max(0.0) as u32;
        let serial = clock.next();
        clock.count = serial;
        mood.left = Some(wait);
        orders.later.push((1000, Deed::Count(serial)));
    }

    pub(super) fn beside(&self, mood: &Mood, next: bool) -> Option<usize> {
        let count = self.items.len();
        if count < 2 {
            return None;
        }
        let spot = mood.order.iter().position(|at| *at == mood.at).unwrap_or(mood.at);
        let to = if next { spot + 1 } else { spot.checked_sub(1).or((mood.again == Again::All).then_some(count - 1))? };
        let to = if to < count { to } else if mood.again == Again::All { 0 } else { return None };
        Some(mood.order.get(to).copied().unwrap_or(to))
    }

    fn go(&self, mood: &mut Mood, clock: &mut Clock, at: usize, now: f64, orders: &mut Orders) {
        if at >= self.items.len() {
            return;
        }
        mood.at = at;
        mood.moved = true;
        mood.pick = 0;
        mood.quality = None;
        mood.len = 0.0;
        mood.phase = Phase::Begun;
        mood.left = None;
        mood.part = (None, None);
        mood.over = None;
        mood.resumed = None;
        mood.text = mood.text.map(|text| text.min(self.tracks(mood).len().saturating_sub(1))).filter(|_| !self.tracks(mood).is_empty());
        clock.swap = true;
        clock.last = 0.0;
        clock.resume = None;
        mood.on = true;
        mood.roll = false;
        self.sync(mood, clock, 0.0, now);
        self.gather(mood, orders);
        self.place(mood, clock, 0.0, false, orders);
        orders.wants.push(Want::Play);
        mood.said = format!("Now playing: {}", self.item(mood).name());
        if let Some(tell) = self.p.onnext.clone() {
            orders.call(move || tell(at));
        }
    }

    fn start(&self, mood: &mut Mood, clock: &mut Clock, now: f64, orders: &mut Orders) {
        let time = self.time(mood, clock, now);
        let len = self.len(mood);
        if mood.phase == Phase::Over || self.p.end.is_some_and(|end| end.0 > 0.0 && time >= end.0 - 0.05) || len > 0.0 && time >= len - 0.05 {
            let start = self.p.start.map_or(0.0, |start| start.0);
            self.seek(mood, clock, start, now, orders);
            mood.passed.clear();
            mood.answers.clear();
        }
        if let Some(at) = mood.cue.filter(|at| self.cues()[*at].stops) {
            mood.passed.push(at);
            mood.cue = None;
        }
        orders.wants.extend(clock.owed.take().map(Want::Seek));
        orders.wants.push(Want::Play);
    }

    fn toggle(&self, mood: &mut Mood, clock: &mut Clock, now: f64, orders: &mut Orders) {
        if mood.on {
            orders.wants.push(Want::Pause);
        } else {
            self.start(mood, clock, now, orders);
        }
        if self.p.has("haptic") {
            orders.wants.push(Want::Pulse);
        }
    }

    fn jump(&self, mood: &mut Mood, clock: &mut Clock, by: f64, now: f64, orders: &mut Orders) {
        let to = self.time(mood, clock, now) + by;
        self.seek(mood, clock, to, now, orders);
        let ahead = by > 0.0;
        let before = mood.skip.filter(|(side, ..)| *side == ahead).map_or(0.0, |(_, total, _)| total);
        let serial = clock.next();
        mood.skip = Some((ahead, before + by.abs(), serial));
        mood.said = clip::spoken(to);
        orders.later.push((750, Deed::Unskip(serial)));
    }

    fn speed(&self, mood: &mut Mood, clock: &mut Clock, rate: f64, now: f64, orders: &mut Orders) {
        let time = self.time(mood, clock, now);
        mood.rate = rate;
        self.sync(mood, clock, time, now);
        orders.wants.push(Want::Speed(rate));
        mood.said = format!("Speed {}", times(rate));
        if let Some(tell) = self.p.onspeed.clone() {
            orders.call(move || tell(rate));
        }
        self.keep(mood, time, orders);
    }

    fn loud(&self, mood: &mut Mood, level: f64, orders: &mut Orders) {
        let level = (level.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        mood.volume = Some(level);
        orders.wants.push(Want::Volume(level));
        if mood.mute != (level == 0.0) {
            mood.mute = level == 0.0;
            orders.wants.push(Want::Mute(mood.mute));
        }
    }

    fn mute(&self, mood: &mut Mood, orders: &mut Orders) {
        if mood.loud() > 0.0 {
            mood.mute = true;
        } else {
            mood.mute = false;
            if mood.volume.is_some_and(|level| level < 0.05) {
                mood.volume = Some(0.5);
                orders.wants.push(Want::Volume(0.5));
            }
        }
        orders.wants.push(Want::Mute(mood.mute));
    }

    fn broken(&self, mood: &mut Mood, clock: &mut Clock, orders: &mut Orders) {
        let files = self.files(mood).len();
        if files > 1 && mood.moved && mood.pick + 1 < files {
            mood.pick += 1;
            clock.swap = true;
            if mood.on {
                orders.wants.push(Want::Play);
            }
            return;
        }
        if mood.phase == Phase::Failed {
            return;
        }
        mood.phase = Phase::Failed;
        mood.on = false;
        mood.roll = false;
        mood.slow = false;
        mood.idle = false;
        mood.panel = None;
        mood.said = "This file could not be played".into();
        self.told(false, orders);
        if let Some(tell) = self.p.onfail.clone() {
            orders.call(move || tell());
        }
    }

    fn restart(&self, mood: &mut Mood, clock: &mut Clock, time: f64, now: f64, orders: &mut Orders) {
        mood.moved = true;
        mood.pick = 0;
        clock.swap = true;
        clock.resume = Some(time);
        mood.roll = false;
        self.sync(mood, clock, time, now);
        orders.wants.push(Want::Seek(time));
        if mood.on {
            orders.wants.push(Want::Play);
        }
    }

    fn look(&self, mood: &mut Mood, clock: &mut Clock, tap: &Tap, orders: &mut Orders) {
        if tap.length > 0.0 {
            mood.len = tap.length;
        }
        if let Some((volume, mute)) = tap.sound {
            let level = (volume * 100.0).round() / 100.0;
            let heard = (mood.volume.unwrap_or(1.0), mood.mute) != (level, mute);
            mood.volume = Some(level);
            mood.mute = mute;
            if let (Some(tell), true) = (self.p.onvolume.clone(), heard) {
                let now = mood.loud();
                orders.call(move || tell(now));
            }
        }
        mood.full = clock.screen && tap.full;
        clock.screen = mood.full;
        if !clock.known {
            clock.known = true;
            if tap.time > 0.0 && tap.sound.is_some() {
                self.sync(mood, clock, tap.time, tap.now);
                clock.last = tap.time;
                mood.phase = Phase::Begun;
                mood.on = !tap.paused;
                mood.roll = mood.on;
                self.place(mood, clock, tap.time, false, orders);
                if mood.on {
                    self.rest(mood, clock, tap.now, orders);
                    self.told(true, orders);
                }
            } else if tap.sound.is_some() && !tap.paused {
                mood.phase = Phase::Begun;
                mood.on = true;
            }
        }
    }

    fn rest(&self, mood: &mut Mood, clock: &mut Clock, now: f64, orders: &mut Orders) {
        mood.idle = false;
        clock.moved = now;
        if !clock.resting && !self.sounds() {
            clock.resting = true;
            orders.later.push((QUIET as u32, Deed::Rest));
        }
    }

    fn fraction(&self, clock: &Clock, page: f64) -> Option<f64> {
        let width = clock.to - clock.from;
        (width > 1.0).then(|| (((page - clock.from) / width).clamp(0.0, 1.0) * 1000.0).round() / 1000.0)
    }

    pub(super) fn sides(&self, mood: &Mood) -> Vec<&'static str> {
        let item = self.item(mood);
        let mut sides = Vec::new();
        if self.many() {
            sides.push("queue");
        }
        if self.p.has("transcript") && !self.tracks(mood).is_empty() {
            sides.push("transcript");
        }
        if self.sounds() && !item.chapters.0.is_empty() {
            sides.push("chapters");
        }
        if item.lyrics.is_some() {
            sides.push("lyrics");
        }
        sides
    }

    pub(super) fn side(&self, mood: &Mood) -> &'static str {
        let sides = self.sides(mood);
        match mood.side {
            Some(side) if side.is_empty() || sides.contains(&side) => side,
            _ if self.sounds() && !self.p.has("music") && !self.p.has("podcast") => "",
            _ => sides.first().copied().unwrap_or(""),
        }
    }

    pub(super) fn link(&self, time: f64) -> Option<String> {
        self.p.share.as_ref().map(|url| {
            let at = time.max(0.0) as u64;
            if at == 0 {
                url.clone()
            } else {
                format!("{url}{}t={at}", if url.contains('?') { '&' } else { '?' })
            }
        })
    }

    pub(super) fn rows(&self, mood: &Mood) -> Vec<Row> {
        let item = self.item(mood);
        match mood.panel {
            Some("speed") => self.speeds().into_iter().map(|rate| row("", if rate == 1.0 { "Normal".to_string() } else { times(rate) }, Deed::Speed(rate)).on(rate == mood.rate())).collect(),
            Some("text") => {
                let mut rows = vec![row("", "Off", Deed::Text(None)).on(mood.text.is_none())];
                rows.extend(self.tracks(mood).iter().enumerate().map(|(at, text)| row("", if text.name.is_empty() { "On".into() } else { text.name.clone() }, Deed::Text(Some(at))).on(mood.text == Some(at))));
                rows.push(row("dress", "Subtitle style", Deed::Panel("dress")).more());
                rows
            }
            Some("dress") => {
                let mut rows: Vec<Row> = Vec::new();
                for (kind, names) in [(0u8, &SIZES[..]), (1, &INKS[..]), (2, &BACKS[..])] {
                    let label = ["Size", "Color", "Background"][usize::from(kind)];
                    let now = mood.dress[usize::from(kind)];
                    rows.push(row(label, label, Deed::Dress(kind, (now + 1) % names.len())).value(names[now]));
                }
                rows.push(row("Place", "Place", Deed::Lower).value(if mood.top { "top" } else { "bottom" }));
                rows
            }
            Some("quality") => item.quality.0.iter().enumerate().map(|(at, file)| row("", file.name.clone(), Deed::Quality(at)).on(at == self.grade(mood))).collect(),
            Some("chapters") => item.chapters.0.iter().enumerate().map(|(at, mark)| row("", mark.text.clone(), Deed::Goto(mark.at)).value(clock(mark.at, false)).on(mood.chapter == Some(at))).collect(),
            Some("sleep") => {
                let mut rows = vec![row("", "Off", Deed::Nap(None)).on(mood.nap.is_none())];
                rows.extend(NAPS.into_iter().map(|minutes| row("", format!("{minutes} minutes"), Deed::Nap(Some(minutes))).on(matches!(mood.nap, Some(Nap::After(chosen, _)) if chosen == minutes))));
                rows.push(row("", "When this one ends", Deed::Nap(Some(0))).on(mood.nap == Some(Nap::End)));
                rows
            }
            Some("main") => {
                let mut rows = Vec::new();
                if !item.chapters.0.is_empty() {
                    let name = mood.chapter.and_then(|at| item.chapters.0.get(at)).map_or(String::new(), |mark| mark.text.clone());
                    rows.push(row("chapters", "Chapters", Deed::Panel("chapters")).value(name).more());
                }
                rows.push(row("speed", "Speed", Deed::Panel("speed")).value(if mood.rate() == 1.0 { "Normal".into() } else { times(mood.rate()) }).more());
                if !self.tracks(mood).is_empty() {
                    let name = mood.text.and_then(|at| self.tracks(mood).get(at)).map_or("Off".into(), |text| if text.name.is_empty() { "On".into() } else { text.name.clone() });
                    rows.push(row("text", "Subtitles", Deed::Panel("text")).value(name).more());
                }
                if item.quality.0.len() > 1 {
                    rows.push(row("quality", "Quality", Deed::Panel("quality")).value(self.sharp(mood).map_or(String::new(), |file| file.name.clone())).more());
                }
                rows.push(row("repeat", "Repeat", Deed::Repeat).value(match mood.again {
                    Again::No => "Off",
                    Again::One => "This one",
                    Again::All => "All",
                }));
                let part = match mood.part {
                    (Some(from), Some(to)) => format!("{} – {}", clock(from, false), clock(to, false)),
                    (Some(from), None) => format!("from {}", clock(from, false)),
                    _ => "Set start".into(),
                };
                rows.push(row("part", "Repeat a part", Deed::Part).value(part));
                let nap = match mood.nap {
                    None => "Off".into(),
                    Some(Nap::End) => "At the end".into(),
                    Some(Nap::After(minutes, _)) => format!("{minutes} min"),
                };
                rows.push(row("sleep", "Sleep timer", Deed::Panel("sleep")).value(nap).more());
                if !self.sounds() {
                    rows.push(row("pip", "Picture in picture", Deed::Tiny).on(mood.small));
                }
                if self.p.share.is_some() {
                    rows.push(row("link", "Copy link at this time", Deed::Copy));
                }
                if self.p.has("download") {
                    let mut save = row("download", "Download", Deed::Own);
                    save.href = self.files(mood).first().cloned();
                    rows.push(save);
                }
                if !self.sounds() {
                    rows.push(row("keys", "Keyboard shortcuts", Deed::Panel("keys")).more());
                }
                rows
            }
            _ => Vec::new(),
        }
    }

    fn spot(&self, mood: &mut Mood, to: usize, orders: &mut Orders) {
        mood.spot = to;
        orders.wants.push(Want::Focus(self.id(&format!("row{to}"))));
    }

    fn open(&self, mood: &mut Mood, page: &'static str, orders: &mut Orders) {
        mood.back = page == "main" || page == "text" && mood.panel == Some("dress");
        mood.panel = Some(page);
        let rows = self.rows(mood);
        let now = rows.iter().position(|row| row.on == Some(true)).unwrap_or(0);
        if rows.is_empty() {
            orders.wants.push(Want::Focus(self.id("back")));
        } else {
            self.spot(mood, now, orders);
        }
    }

    fn shut(&self, mood: &mut Mood, orders: &mut Orders) {
        mood.panel = None;
        orders.wants.push(Want::Focus(self.id("gear")));
    }

    fn key(&self, mood: &mut Mood, clock: &mut Clock, tap: &Tap, orders: &mut Orders) {
        if tap.other {
            return;
        }
        let now = tap.now;
        let sliding = !tap.value.is_empty();
        mood.keys = true;
        mood.over = None;
        self.rest(mood, clock, now, orders);
        if mood.panel.is_some() {
            let count = self.rows(mood).len();
            match tap.key.as_str() {
                "Escape" => return self.shut(mood, orders),
                "ArrowDown" if count > 0 => return self.spot(mood, (mood.spot + 1) % count, orders),
                "ArrowUp" if count > 0 => return self.spot(mood, (mood.spot + count - 1) % count, orders),
                "Home" if count > 0 => return self.spot(mood, 0, orders),
                "End" if count > 0 => return self.spot(mood, count - 1, orders),
                "ArrowLeft" | "Backspace" if mood.panel != Some("main") => return self.open(mood, if mood.panel == Some("dress") { "text" } else { "main" }, orders),
                "ArrowRight" | "ArrowLeft" => return,
                _ => {}
            }
        }
        clock.keyed = matches!(tap.key.as_str(), "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End" | "PageUp" | "PageDown");
        let time = self.time(mood, clock, now);
        let len = self.len(mood);
        match tap.key.as_str() {
            " " if sliding => self.toggle(mood, clock, now, orders),
            "k" | "K" => self.toggle(mood, clock, now, orders),
            "ArrowLeft" => self.jump(mood, clock, -5.0, now, orders),
            "ArrowRight" => self.jump(mood, clock, 5.0, now, orders),
            "j" | "J" => self.jump(mood, clock, -self.back(), now, orders),
            "l" | "L" => self.jump(mood, clock, self.ahead(), now, orders),
            "ArrowUp" | "ArrowDown" => {
                let level = mood.loud() + if tap.key == "ArrowUp" { 0.05 } else { -0.05 };
                self.loud(mood, level, orders);
                self.hint(mood, clock, "volume", format!("{}%", (mood.loud() * 100.0).round()), orders);
            }
            "m" | "M" => {
                self.mute(mood, orders);
                self.hint(mood, clock, "volume", if mood.mute { "Sound off" } else { "Sound on" }, orders);
            }
            "Home" => self.seek(mood, clock, 0.0, now, orders),
            "End" if len > 0.0 => self.seek(mood, clock, len - 0.1, now, orders),
            "PageUp" | "PageDown" => {
                let marks = &self.item(mood).chapters;
                let here = marks.at(time);
                let to = if tap.key == "PageUp" { marks.0.get(here.map_or(0, |at| at + 1)) } else { here.and_then(|at| marks.0.get(at.saturating_sub(usize::from(time - marks.0[at].at < 2.0)))) };
                if let Some((to, name)) = to.map(|mark| (mark.at, mark.text.clone())) {
                    self.seek(mood, clock, to, now, orders);
                    self.hint(mood, clock, "chapters", name, orders);
                }
            }
            "<" | ">" => {
                let speeds = self.speeds();
                let rate = if tap.key == ">" { speeds.iter().find(|speed| **speed > mood.rate()) } else { speeds.iter().rev().find(|speed| **speed < mood.rate()) }.copied();
                if let Some(rate) = rate {
                    self.speed(mood, clock, rate, now, orders);
                }
                let text = times(mood.rate());
                self.hint(mood, clock, "speed", text, orders);
            }
            "," | "." if !mood.on => {
                let step = if tap.key == "." { 1.0 / 30.0 } else { -1.0 / 30.0 };
                self.seek(mood, clock, time + step, now, orders);
            }
            "c" | "C" if !self.tracks(mood).is_empty() => {
                let to = if mood.text.is_some() { None } else { self.usual(mood) };
                self.text(mood, clock, to, now, orders);
                self.hint(mood, clock, "text", if to.is_some() { "Subtitles on" } else { "Subtitles off" }, orders);
            }
            "f" | "F" if !self.sounds() => self.full(mood, clock, orders),
            "t" | "T" if !self.sounds() && !self.guest => mood.wide = !mood.wide,
            "i" | "I" if !self.sounds() => orders.wants.push(Want::Small(!mood.small)),
            "n" | "N" => {
                if let Some(at) = self.beside(mood, true) {
                    self.go(mood, clock, at, now, orders);
                }
            }
            "p" | "P" => {
                if let Some(at) = self.beside(mood, false) {
                    self.go(mood, clock, at, now, orders);
                }
            }
            "?" if !self.sounds() => self.open(mood, "keys", orders),
            "Escape" => mood.wide = false,
            digit if digit.len() == 1 && len > 0.0 => {
                if let Some(tenth) = digit.chars().next().and_then(|digit| digit.to_digit(10)) {
                    self.seek(mood, clock, len * f64::from(tenth) / 10.0, now, orders);
                    self.hint(mood, clock, "goto", format!("{}%", tenth * 10), orders);
                }
            }
            _ => {}
        }
    }

    fn full(&self, mood: &mut Mood, clock: &mut Clock, orders: &mut Orders) {
        if mood.wide {
            mood.wide = false;
            return;
        }
        clock.screen = true;
        orders.wants.push(Want::Full(!mood.full));
    }

    fn text(&self, mood: &mut Mood, clock: &mut Clock, to: Option<usize>, now: f64, orders: &mut Orders) {
        mood.text = to;
        mood.line = None;
        self.gather(mood, orders);
        let time = self.time(mood, clock, now);
        self.place(mood, clock, time, false, orders);
        self.keep(mood, time, orders);
    }

    pub fn act(&self, mood: &mut Mood, clock: &mut Clock, deed: &Deed, tap: &Tap) -> Orders {
        let mut done = Orders::default();
        let orders = &mut done;
        let now = tap.now;
        match deed {
            Deed::Wake => {
                mood.live = true;
                mood.follow = true;
                mood.again = if self.p.has("loop") { Again::One } else { Again::No };
                mood.mute = self.p.has("muted") || self.p.has("autoplay");
                mood.text = self.usual(mood).filter(|_| !self.hearing());
                self.gather(mood, orders);
                orders.wants.push(Want::Look);
                if let Some(start) = self.p.start.filter(|start| start.0 > 0.0) {
                    self.sync(mood, clock, start.0, now);
                    if self.item(mood).image.is_some() && !self.p.has("autoplay") {
                        clock.owed = Some(start.0);
                    } else {
                        orders.wants.push(Want::Seek(start.0));
                    }
                }
                if let Some(at) = self.placed().filter(|at| *at > 0.0) {
                    self.sync(mood, clock, at, now);
                    orders.wants.push(Want::Seek(at));
                }
                if self.p.has("shuffle") {
                    mood.order = self.mixed(0);
                }
                orders.wants.extend(self.p.remember.clone().map(Want::Recall));
                if self.wanted() == Some(true) {
                    orders.wants.push(Want::Play);
                }
                orders.later.push((1500, Deed::Check));
            }
            Deed::Seen => self.look(mood, clock, tap, orders),
            Deed::Wanted => {
                if let Some(on) = self.wanted().filter(|on| mood.live && *on != mood.on) {
                    if on {
                        self.start(mood, clock, now, orders);
                    } else {
                        orders.wants.push(Want::Pause);
                    }
                }
            }
            Deed::Placed => {
                if let Some(at) = self.placed().filter(|at| mood.live && (*at - self.time(mood, clock, now)).abs() > 1.2 && *at != clock.told) {
                    self.seek(mood, clock, at, now, orders);
                }
            }
            Deed::Recalled => self.recall(mood, clock, &tap.value, now, orders),
            Deed::Check => {
                let file = self.files(mood).first().filter(|src| src.starts_with('/') && !src.starts_with("//"));
                if let Some(src) = file.filter(|_| tap.length <= 0.0 && !mood.begun()) {
                    orders.wants.push(Want::Probe(src.clone()));
                }
            }
            Deed::Missing => {
                if !mood.begun() && mood.len <= 0.0 {
                    self.broken(mood, clock, orders);
                }
            }
            Deed::Broken => self.broken(mood, clock, orders),
            Deed::Refused => {
                let why = tap.value.to_lowercase();
                if why.contains("interrupt") || why.contains("abort") {
                    return done;
                }
                if why.contains("support") || why.contains("suitable") {
                    self.broken(mood, clock, orders);
                } else {
                    mood.on = false;
                    mood.roll = false;
                    mood.said = "Press play to start".into();
                    self.told(false, orders);
                }
            }
            Deed::Retry => {
                mood.phase = Phase::Begun;
                mood.tries += 1;
                mood.on = true;
                let time = clock.anchor;
                self.restart(mood, clock, time, now, orders);
            }
            Deed::Began => {
                mood.on = true;
                mood.phase = Phase::Begun;
                mood.resumed = None;
                mood.left = None;
                if !mood.mute && !self.p.has("together") {
                    let mine = self.media();
                    let before = NOW.with(|now| now.replace(mine.clone()));
                    if !before.is_empty() && before != mine {
                        orders.wants.push(Want::Quiet(before));
                    }
                }
                let owed = clock.owed.take();
                orders.wants.extend(owed.map(Want::Seek));
                self.sync(mood, clock, owed.unwrap_or(tap.time), now);
                self.rest(mood, clock, now, orders);
                self.told(true, orders);
            }
            Deed::Rolling => {
                mood.on = true;
                mood.roll = true;
                mood.slow = false;
                self.sync(mood, clock, tap.time, now);
            }
            Deed::Rested => {
                if clock.swap {
                    return done;
                }
                mood.on = false;
                mood.roll = false;
                mood.slow = false;
                mood.idle = false;
                self.sync(mood, clock, tap.time, now);
                self.keep(mood, tap.time, orders);
                self.told(false, orders);
            }
            Deed::Stuck => {
                if mood.roll {
                    mood.roll = false;
                    self.sync(mood, clock, tap.time, now);
                }
                let serial = clock.next();
                clock.stuck = serial;
                orders.later.push((350, Deed::Slow(serial)));
            }
            Deed::Slow(serial) => {
                if *serial == clock.stuck {
                    mood.slow = mood.on && !mood.roll;
                }
            }
            Deed::Seeking => {
                if mood.roll {
                    mood.roll = false;
                    self.sync(mood, clock, tap.time, now);
                }
            }
            Deed::Sought => {
                let wish = std::mem::take(&mut clock.wish);
                if wish > 1.0 && tap.time < 0.05 && tap.length > wish {
                    self.hint(mood, clock, "info", "This server cannot jump inside a file", orders);
                }
                mood.roll = mood.on && !tap.paused;
                self.sync(mood, clock, tap.time, now);
                self.place(mood, clock, tap.time, false, orders);
                clock.last = tap.time;
                self.keep(mood, tap.time, orders);
            }
            Deed::Known => {
                if tap.length > 0.0 {
                    mood.len = tap.length;
                }
                clock.swap = false;
                if mood.phase == Phase::Failed {
                    mood.phase = Phase::Fresh;
                }
                if mood.rate() != 1.0 {
                    orders.wants.push(Want::Speed(mood.rate()));
                }
                if let Some(time) = clock.resume.take().filter(|time| (*time - tap.time).abs() > 0.3) {
                    orders.wants.push(Want::Seek(time));
                }
                if mood.resumed.is_some() {
                    orders.later.push((9000, Deed::Unback));
                }
            }
            Deed::Moved => {
                if tap.length > 0.0 && mood.len != tap.length {
                    mood.len = tap.length;
                }
                if mood.drag.is_none() && !clock.swap {
                    let went = tap.time > clock.anchor + 0.03;
                    if mood.on && !mood.roll && !tap.paused && went {
                        mood.roll = true;
                        mood.slow = false;
                        self.sync(mood, clock, tap.time, now);
                    } else if mood.roll && (self.time(mood, clock, now) - tap.time).abs() > 0.22 * mood.rate().max(1.0) {
                        self.sync(mood, clock, tap.time, now);
                    }
                    if mood.on {
                        self.flow(mood, clock, tap.time, now, orders);
                    }
                }
                if let Some(tell) = self.p.ontime.clone() {
                    let time = tap.time;
                    orders.call(move || tell(time));
                }
                if now - clock.kept > 5000.0 {
                    clock.kept = now;
                    self.keep(mood, tap.time, orders);
                }
            }
            Deed::Tick => {
                if mood.roll && mood.drag.is_none() {
                    let time = self.time(mood, clock, now);
                    self.flow(mood, clock, time, now, orders);
                }
            }
            Deed::Finish => {
                self.sync(mood, clock, self.len(mood), now);
                self.finish(mood, clock, orders);
                self.keep(mood, 0.0, orders);
            }
            Deed::Loud | Deed::Fullness => orders.wants.push(Want::Look),
            Deed::Toggle => self.toggle(mood, clock, now, orders),
            Deed::Face(side) => self.face(mood, clock, *side, tap, orders),
            Deed::Stir => {
                mood.keys = false;
                mood.touch = tap.pointer == "touch";
                if !mood.touch {
                    self.rest(mood, clock, now, orders);
                }
            }
            Deed::Gone => {
                if mood.on && mood.panel.is_none() && tap.pointer != "touch" {
                    mood.idle = true;
                }
            }
            Deed::Rest => {
                clock.resting = false;
                let since = now - clock.moved;
                if mood.on && mood.panel.is_none() && mood.drag.is_none() {
                    if since >= QUIET - 80.0 {
                        mood.idle = true;
                    } else {
                        clock.resting = true;
                        orders.later.push(((QUIET - since) as u32, Deed::Rest));
                    }
                }
            }
            Deed::Enter => clock.from = tap.page - tap.offset,
            Deed::Edge => clock.to = tap.page - tap.offset,
            Deed::Point => {
                mood.keys = false;
                if tap.pointer != "touch" {
                    mood.over = self.fraction(clock, tap.page);
                    self.rest(mood, clock, now, orders);
                }
            }
            Deed::Away => mood.over = None,
            Deed::Slide | Deed::Slid => self.slide(mood, clock, *deed == Deed::Slid, tap, orders),
            Deed::Key => self.key(mood, clock, tap, orders),
            Deed::KeyUp => clock.keyed = false,
            Deed::Own => {}
            Deed::Skip(by) => self.jump(mood, clock, *by, now, orders),
            Deed::Goto(time) => {
                self.seek(mood, clock, *time, now, orders);
                if mood.phase == Phase::Fresh {
                    orders.wants.push(Want::Play);
                }
            }
            Deed::Volume => {
                if let Ok(level) = tap.value.parse::<f64>() {
                    self.loud(mood, level / 100.0, orders);
                }
            }
            Deed::Mute => self.mute(mood, orders),
            Deed::Speed(rate) => self.speed(mood, clock, *rate, now, orders),
            Deed::Faster => {
                let speeds = self.speeds();
                let rate = speeds.iter().find(|speed| **speed > mood.rate()).or(speeds.first()).copied().unwrap_or(1.0);
                self.speed(mood, clock, rate, now, orders);
            }
            Deed::Panel(page) => {
                if mood.panel == Some(page) {
                    self.shut(mood, orders);
                } else {
                    self.open(mood, page, orders);
                }
            }
            Deed::Shut => {
                mood.panel = None;
                self.rest(mood, clock, now, orders);
            }
            Deed::Side(side) => {
                mood.side = Some(if self.side(mood) == *side && self.sounds() { "" } else { side });
                mood.follow = true;
                mood.line = None;
                mood.sung = None;
                let time = self.time(mood, clock, now);
                self.gather(mood, orders);
                self.place(mood, clock, time, false, orders);
            }
            Deed::Text(to) => self.text(mood, clock, *to, now, orders),
            Deed::Dress(kind, to) => {
                mood.dress[usize::from(*kind)] = *to;
                let time = self.time(mood, clock, now);
                self.keep(mood, time, orders);
            }
            Deed::Lower => mood.top = !mood.top,
            Deed::Quality(to) => {
                if *to != self.grade(mood) {
                    let time = self.time(mood, clock, now);
                    mood.quality = Some(*to);
                    mood.said = format!("Quality {}", self.sharp(mood).map_or("", |file| &file.name));
                    self.restart(mood, clock, time, now, orders);
                }
            }
            Deed::Full => self.full(mood, clock, orders),
            Deed::NoFull => {
                clock.screen = false;
                if self.guest {
                    self.hint(mood, clock, "info", "Full screen is not allowed here", orders);
                } else {
                    mood.wide = true;
                }
            }
            Deed::Tiny => orders.wants.push(Want::Small(!mood.small)),
            Deed::Small(on) => {
                mood.small = *on;
                if *on {
                    orders.later.push((800, Deed::Peek));
                } else {
                    self.hint(mood, clock, "pip", "Picture in picture is not available here", orders);
                }
            }
            Deed::Peek => {
                mood.small = mood.small && tap.small;
                if mood.small {
                    orders.later.push((800, Deed::Peek));
                }
            }
            Deed::Wide => mood.wide = !mood.wide,
            Deed::Repeat => {
                mood.again = match mood.again {
                    Again::No if self.many() => Again::All,
                    Again::No | Again::All => Again::One,
                    Again::One => Again::No,
                };
            }
            Deed::Part => {
                let time = self.time(mood, clock, now);
                mood.part = match mood.part {
                    (Some(from), None) if time > from + 0.3 => (Some(from), Some(time)),
                    (None, None) => (Some(time), None),
                    _ => (None, None),
                };
            }
            Deed::Shuffle => mood.order = if mood.order.is_empty() { self.mixed(mood.at) } else { Vec::new() },
            Deed::Next => {
                if let Some(at) = self.beside(mood, true) {
                    self.go(mood, clock, at, now, orders);
                }
            }
            Deed::Prev => {
                let early = self.time(mood, clock, now) < 3.0;
                match self.beside(mood, false).filter(|_| early) {
                    Some(at) => self.go(mood, clock, at, now, orders),
                    None => self.seek(mood, clock, 0.0, now, orders),
                }
            }
            Deed::Pick(at) => {
                if *at == mood.at && mood.phase != Phase::Failed {
                    self.toggle(mood, clock, now, orders);
                } else {
                    self.go(mood, clock, *at, now, orders);
                }
            }
            Deed::Count(serial) => {
                if let Some(left) = mood.left.filter(|_| *serial == clock.count) {
                    if left > 1 {
                        mood.left = Some(left - 1);
                        orders.later.push((1000, Deed::Count(*serial)));
                    } else if let Some(at) = self.beside(mood, true) {
                        self.go(mood, clock, at, now, orders);
                    }
                }
            }
            Deed::Stay => mood.left = None,
            Deed::Like => {
                mood.liked = !mood.liked;
                let time = self.time(mood, clock, now);
                self.keep(mood, time, orders);
                if let Some(tell) = self.p.onlike.clone() {
                    let on = mood.liked;
                    orders.call(move || tell(on));
                }
            }
            Deed::Copy => orders.wants.extend(self.link(self.time(mood, clock, now)).map(Want::Copy)),
            Deed::Send => {
                if let Some(url) = self.link(0.0) {
                    orders.wants.push(Want::Share(self.item(mood).name(), url));
                }
            }
            Deed::Copied(good) => self.hint(mood, clock, "link", if *good { "Link copied" } else { "Copying was refused by the browser" }, orders),
            Deed::Nap(minutes) => {
                let serial = clock.next();
                mood.nap = minutes.map(|minutes| if minutes == 0 { Nap::End } else { Nap::After(minutes, serial) });
                if let Some(Nap::After(minutes, _)) = mood.nap {
                    orders.later.push((minutes * 60_000, Deed::Sleep(serial)));
                }
                mood.said = if minutes.is_some() { "Sleep timer on".into() } else { "Sleep timer off".into() };
            }
            Deed::Sleep(serial) => {
                if matches!(mood.nap, Some(Nap::After(_, known)) if known == *serial) {
                    mood.nap = None;
                    orders.wants.push(Want::Pause);
                }
            }
            Deed::Read(src, good) => {
                let lines = if *good { clip::lines(&tap.value) } else { Vec::new() };
                if lines.is_empty() {
                    mood.lost.push(src.clone());
                }
                if let Some(slot) = mood.texts.iter_mut().find(|(known, _)| known == src) {
                    slot.1 = Some(Lines(Rc::new(lines)));
                }
                let time = self.time(mood, clock, now);
                self.place(mood, clock, time, false, orders);
            }
            Deed::Find => mood.find = tap.value.clone(),
            Deed::Follow(on) => {
                mood.follow = *on;
                if let Some(at) = mood.line.filter(|_| *on) {
                    orders.wants.push(Want::Bring(self.id(&format!("say{at}"))));
                }
            }
            Deed::Answer(cue, choice) => {
                if !mood.answers.iter().any(|(known, _)| known == cue) {
                    mood.answers.push((*cue, *choice));
                    let right = self.cues().get(*cue).and_then(|card| card.right);
                    mood.said = match right {
                        Some(right) if right == *choice => "Right".into(),
                        Some(_) => "Not quite".into(),
                        None => "Thank you".into(),
                    };
                    if let Some(tell) = self.p.onanswer.clone() {
                        let (cue, choice) = (*cue, *choice);
                        orders.call(move || tell(cue, choice));
                    }
                }
            }
            Deed::Pass(cue) => {
                mood.passed.push(*cue);
                mood.cue = None;
                if self.cues().get(*cue).is_some_and(|card| card.stops) {
                    orders.wants.push(Want::Play);
                }
            }
            Deed::Unhint(serial) => {
                if mood.hint.as_ref().is_some_and(|(.., known)| known == serial) {
                    mood.hint = None;
                }
            }
            Deed::Unskip(serial) => {
                if mood.skip.is_some_and(|(.., known)| known == *serial) {
                    mood.skip = None;
                }
            }
            Deed::Unback => mood.resumed = None,
            Deed::Again => {
                mood.resumed = None;
                clock.resume = None;
                self.seek(mood, clock, 0.0, now, orders);
                orders.wants.push(Want::Play);
            }
            Deed::Left => mood.remain = !mood.remain,
            Deed::Hover(on) => {
                if *on {
                    mood.mute = true;
                    orders.wants.extend([Want::Mute(true), Want::Play]);
                } else {
                    orders.wants.extend([Want::Pause, Want::Seek(0.0)]);
                    mood.phase = Phase::Fresh;
                }
            }
        }
        done
    }

    fn mixed(&self, first: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.items.len()).filter(|at| *at != first).collect();
        let salt = &self.uid;
        order.sort_by_key(|at| crate::kit::hash(&format!("{at}{}{salt}{first}", self.items[*at].name())));
        order.insert(0, first);
        order
    }

    fn face(&self, mood: &mut Mood, clock: &mut Clock, side: i8, tap: &Tap, orders: &mut Orders) {
        let now = tap.now;
        if mood.panel.is_some() {
            mood.panel = None;
            return;
        }
        if tap.pointer.is_empty() || mood.phase != Phase::Begun {
            clock.tapped = (0.0, 0);
            return self.toggle(mood, clock, now, orders);
        }
        let touch = tap.pointer == "touch";
        let twice = now - clock.tapped.0 < 320.0 && clock.tapped.1 == side;
        clock.tapped = (now, side);
        let hidden = mood.idle;
        self.rest(mood, clock, now, orders);
        if side != 0 && (twice || mood.skip.is_some_and(|(ahead, ..)| ahead == (side > 0))) {
            if !touch && mood.skip.is_none() {
                self.toggle(mood, clock, now, orders);
            }
            let by = if side > 0 { self.ahead() } else { -self.back() };
            return self.jump(mood, clock, by, now, orders);
        }
        if touch {
            mood.idle = !hidden && mood.on;
            return;
        }
        self.toggle(mood, clock, now, orders);
        if twice {
            self.full(mood, clock, orders);
        }
    }

    fn slide(&self, mood: &mut Mood, clock: &mut Clock, ends: bool, tap: &Tap, orders: &mut Orders) {
        if clock.keyed {
            return;
        }
        let Ok(value) = tap.value.parse::<f64>() else { return };
        let to = (value / 1000.0).clamp(0.0, 1.0) * self.len(mood);
        self.rest(mood, clock, tap.now, orders);
        if ends {
            mood.drag = None;
            self.seek(mood, clock, to, tap.now, orders);
        } else {
            mood.drag = Some(to);
            mood.turn = !mood.turn;
            if !mood.on && !self.sounds() {
                orders.wants.push(Want::Seek(to));
            }
        }
    }

    pub fn draw<N>(&self, mood: &Mood, slots: Slots<N>) -> Part<N> {
        if self.sounds() {
            self.sound(mood, slots)
        } else {
            self.video(mood, slots)
        }
    }
}
