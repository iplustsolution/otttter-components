use std::rc::Rc;

use super::month_css::BOX;
use super::tag::Judge;
use super::{button, clock_css, message, part, samples, sign, Act, Ask, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::kit::entry::Tell;
use crate::kit::picks::Picks;
use crate::kit::when::{tongue, Tongue, Word};
use crate::{icons, Num, Radius, Strs, Visual};

pub mod faces;
pub mod hours;
pub mod keys;
pub mod read;

use hours::{blocks, far, marks, notes, too, Block, Hours};
use read::{half_first, length, offset, span, stamp, term, unstamp, write, Term, DAY};

pub type Hands = Rc<dyn Fn() -> (String, f64)>;

pub fn hands(read: impl Fn() -> (String, f64) + 'static) -> Hands {
    Rc::new(read)
}

pub fn beat(epoch: f64, seconds: bool) -> u32 {
    let size = if seconds { 1000.0 } else { 60_000.0 };
    (size - epoch.max(0.0) % size) as u32 + 20
}

props! {
    Clock [
        "required", "optional", "disabled", "readonly", "loading", "underline", "autofocus", "ampm", "h24", "seconds", "range", "many", "duration",
        "typed", "stepper", "now", "quick", "clear", "confirm", "inline", "stay", "live", "daylight", "chips", "each", "haptic", "sound",
        "glow", "neon", "aurora", "clay", "raised", "crystal", "sunday", "weekends", "years", "weeks", "fixed",
    ] {
        label: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        value: String,
        min: String,
        max: String,
        step: Num,
        second_step: Num,
        length: Num,
        most: Num,
        shortest: String,
        longest: String,
        today: String,
        now: String,
        home: String,
        zones: Strs,
        placeholder: String,
        name: String,
        icon: Visual,
        face: String,
        trigger: String,
        format: String,
        lang: String,
        remember: String,
        hotkey: String,
        animate: String,
        empty: String,
        presets: Picks,
        off: Strs,
        busy: Strs,
        only: Strs,
        marks: Strs,
        notes: Strs,
        left: Strs,
        loading: bool,
        change: Tell,
        check: Judge,
        hands: Hands,
        input_class: String,
        box_class: String,
        label_class: String,
        panel_class: String,
        slot_class: String,
        day_class: String,
        preset_class: String,
    }
}

#[macro_export]
macro_rules! timepick {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __at: State<::std::string::String> = $b;
        $crate::__timepick!($p __at [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __at: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        $crate::__timepick!($p __at [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start timepick Clock; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start timepick Clock; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __timepick {
    ($p:ident $at:ident [$($a:tt)*]) => {{
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["change"]);
        if !__caught.is_empty() {
            let __told = $p.change.take();
            $p.change = ::core::option::Option::Some($crate::kit::entry::teller(move |__new: ::std::string::String| {
                if let ::core::option::Option::Some(__told) = &__told {
                    __told(__new.clone());
                }
                $crate::__pk_fire!(__caught, __new);
            }));
        }
        if $p.now.is_none() {
            $p.hands = ::core::option::Option::Some($crate::kit::clock::hands(|| {
                let __at = time::now();
                (format::time(__at, format::Style::Medium, ::core::option::Option::Some("en-GB")), __at)
            }));
            let __beat: State<u32> = state(0);
            let (__live, __seconds) = ($p.look.has("live"), $p.look.has("seconds"));
            effect_with_cleanup((__beat.get(), __live, __seconds), move || {
                let __watch = __live.then(|| timer::after($crate::kit::clock::beat(time::now(), __seconds), move || __beat.set(__beat.get().wrapping_add(1))));
                move || if let ::core::option::Option::Some(__watch) = __watch {
                    __watch.stop();
                }
            });
        }
        $crate::__tick_run!(@with $crate::kit::clock::Kit, $crate::kit::Clock<Node>, $p, move || $at.get(), move |__new| $at.set(__new), __attrs, __tags_ask)
    }};
}

const SKINS: [&str; 6] = ["glow", "neon", "aurora", "clay", "raised", "crystal"];
const MOTIONS: [&str; 5] = ["slide", "drop", "flip", "blur", "none"];
const FACES: [&str; 7] = ["wheel", "clock", "columns", "slots", "strip", "keypad", "parts"];
const HOUR: u32 = 3600;
const HALF: u32 = DAY / 2;
const NOON: u32 = HALF;
const SETTLE: u32 = 170;
const TURN: f64 = 18.0;
const THROW: f64 = 11.0;
pub const RULE: f64 = 72.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reel {
    Hour,
    Minute,
    Second,
    Half,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Reel(Reel),
    Dial,
    Rule,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Open,
    Focus,
    Side(usize),
    Stage(usize),
    Grip(Spot),
    Move,
    Drop,
    Calm(u32),
    Roll(Spot),
    Settle(u32),
    SpotKey(Spot),
    Pick(Reel, u32),
    PickKey(Reel, u32),
    Aim(Reel),
    Slot(u32),
    SlotKey(u32),
    Digit(u32),
    Back,
    Half(bool),
    Set,
    PadKey,
    Type,
    TypeKey,
    Leave,
    Seg(usize),
    SegKey(usize),
    SegFocus(usize),
    Tidy,
    FieldKey,
    Push(bool),
    Again(bool, u32),
    Hush,
    Step(bool),
    Preset(usize),
    Offer(u32),
    Now,
    Clear,
    Add,
    Remove(usize),
    Apply,
    Cancel,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hold {
    pub spot: Spot,
    pub from: (f64, f64),
    pub offset: (f64, f64),
    pub base: f64,
    pub last: f64,
    pub speed: f64,
    pub moved: bool,
    pub rolls: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: String,
    pub offer: Option<u32>,
    pub inside: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub draft: Option<String>,
    pub side: usize,
    pub stage: usize,
    pub aim: Option<u32>,
    pub hold: Option<Hold>,
    pub spin: [f64; 4],
    pub was: [f64; 4],
    pub turn: f64,
    pub rule: f64,
    pub pace: u32,
    pub keys: String,
    pub pm: Option<bool>,
    pub bits: Vec<Option<u32>>,
    pub raw: Option<(usize, String)>,
    pub buffer: String,
    pub skip: bool,
    pub text: Option<String>,
    pub note: Option<Note>,
    pub shakes: u32,
    pub mark: u32,
    pub push: u32,
    pub pushed: bool,
    pub over: bool,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.mark = self.mark.wrapping_add(1);
        self.mark
    }
}

pub type Times = Vec<Option<u32>>;

pub struct Kit {
    pub p: Clock<()>,
    uid: String,
    id: String,
    tongue: &'static Tongue,
    pub hours: Hours,
    marks: Vec<Block>,
    notes: Vec<(u32, String)>,
    left: Vec<(u32, String)>,
    step: Option<u32>,
    zones: Vec<(String, i32)>,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Clock { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

pub fn near(from: f64, at: f64, size: f64) -> f64 {
    from + (at - from + size / 2.0).rem_euclid(size) - size / 2.0
}

fn turned(at: u32, by: u32, back: bool) -> u32 {
    if back { (at + DAY - by % DAY) % DAY } else { (at + by) % DAY }
}

fn ends(text: &str) -> Vec<(&str, &str)> {
    [" to ", " until ", "–", "—", "..", ",", " - ", "-"].iter().filter_map(|mark| text.split_once(mark)).collect()
}

impl Kit {
    pub fn new<N>(mut p: Clock<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = bare!(p: label hint error good warn lock value min max step second_step length most shortest longest today now home zones placeholder name icon
            face trigger format lang remember hotkey animate empty presets off busy only marks notes left loading change check hands
            input_class box_class label_class panel_class slot_class day_class preset_class);
        let duration = p.look.has("duration");
        let step = p.step.map(Num::get).filter(|step| *step > 0.0).map(|step| {
            let minutes = if step >= 300.0 { step / 60.0 } else { step };
            (minutes.round() as u32).clamp(1, 720) * 60
        });
        let long = p.length.map_or(0, |length| (length.get().max(0.0) * 60.0) as u32).min(DAY);
        let lone = long.max(60);
        let mut off = blocks(p.off.as_ref(), lone, "");
        off.extend(blocks(p.busy.as_ref(), lone, "Booked"));
        let left = notes(p.left.as_ref());
        off.extend(left.iter().filter(|(_, text)| text.split_whitespace().next() == Some("0")).map(|(at, _)| Block { from: *at, long: lone, why: "Full".into(), hue: None }));
        let edge = |text: Option<&String>| text.and_then(|text| unstamp(text, duration)).map(|at| if duration { at } else { at.min(DAY - 1) });
        let hours = Hours { min: edge(p.min.as_ref()), max: edge(p.max.as_ref()), off, only: p.only.as_ref().map(|only| blocks(Some(only), 60, "")), long, duration };
        let zone = |line: &String| line.trim().rsplit_once(' ').and_then(|(name, shift)| Some((name.trim().to_string(), offset(shift)?)));
        let zones = p.zones.iter().flat_map(Strs::iter).filter_map(zone).collect();
        let id = p.look.id_with("time", uid);
        let kit = Kit { uid: uid.into(), id, tongue: tongue(p.lang.as_deref()), hours, marks: marks(p.marks.as_ref()), notes: notes(p.notes.as_ref()), left, step, zones, p };
        (kit, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn frozen(&self) -> bool {
        self.has("disabled") || self.has("readonly") || self.p.lock.is_some()
    }

    fn duration(&self) -> bool {
        self.hours.duration
    }

    fn range(&self) -> bool {
        self.has("range") && !self.duration()
    }

    fn many(&self) -> bool {
        self.has("many") && !self.range()
    }

    fn half(&self) -> bool {
        !self.duration() && !self.has("h24") && (self.has("ampm") || (self.p.lang.is_some() && self.tongue.half))
    }

    pub fn face(&self) -> &'static str {
        let usual = if self.step.is_some() { "slots" } else { "columns" };
        FACES.into_iter().find(|face| self.p.face.as_deref() == Some(face)).unwrap_or(usual)
    }

    fn panel_face(&self) -> &'static str {
        match self.face() {
            "parts" if self.step.is_some() => "slots",
            "parts" => "columns",
            face => face,
        }
    }

    fn minute_step(&self) -> u32 {
        match self.step {
            Some(step) if HOUR % step == 0 => step / 60,
            Some(step) if step % HOUR == 0 => 60,
            _ => 1,
        }
    }

    fn second_step(&self) -> u32 {
        self.p.second_step.map(|step| step.get() as u32).filter(|step| (1..=30).contains(step) && 60 % step == 0).unwrap_or(1)
    }

    fn snap(&self) -> u32 {
        match self.step {
            Some(step) => step,
            None if self.has("seconds") => self.second_step(),
            None => 60,
        }
    }

    fn reels(&self) -> Vec<Reel> {
        let mut reels = vec![Reel::Hour, Reel::Minute];
        reels.extend(self.has("seconds").then_some(Reel::Second));
        if self.half() {
            reels.insert(if half_first(self.tongue) { 0 } else { reels.len() }, Reel::Half);
        }
        reels
    }

    fn size(&self, reel: Reel) -> u32 {
        match reel {
            Reel::Hour if self.duration() => self.hours.end() / HOUR + 1,
            Reel::Hour => 24,
            Reel::Minute => 60 / self.minute_step(),
            Reel::Second => 60 / self.second_step(),
            Reel::Half => 2,
        }
    }

    fn loops(&self, reel: Reel) -> bool {
        match reel {
            Reel::Hour => !self.duration(),
            Reel::Half => false,
            _ => self.size(reel) > 4,
        }
    }

    fn index(&self, reel: Reel, at: u32) -> f64 {
        match reel {
            Reel::Hour => f64::from(at / HOUR),
            Reel::Minute => f64::from(at / 60 % 60) / f64::from(self.minute_step()),
            Reel::Second => f64::from(at % 60) / f64::from(self.second_step()),
            Reel::Half => f64::from(at / HALF % 2),
        }
    }

    fn with(&self, reel: Reel, at: u32, index: u32) -> u32 {
        match reel {
            Reel::Hour => at % HOUR + index * HOUR,
            Reel::Minute => at / HOUR * HOUR + index * self.minute_step() * 60 + at % 60,
            Reel::Second => at / 60 * 60 + index * self.second_step(),
            Reel::Half => at % HALF + index * HALF,
        }
    }

    fn row(&self, reel: Reel, index: u32) -> String {
        match reel {
            Reel::Hour if self.half() => (if index % 12 == 0 { 12 } else { index % 12 }).to_string(),
            Reel::Hour if self.duration() => index.to_string(),
            Reel::Hour => format!("{index:02}"),
            Reel::Minute => format!("{:02}", index * self.minute_step()),
            Reel::Second => format!("{:02}", index * self.second_step()),
            Reel::Half => (if index == 0 { read::halves(self.tongue).0 } else { read::halves(self.tongue).1 }).into(),
        }
    }

    fn reel_name(&self, reel: Reel) -> String {
        match reel {
            Reel::Hour => term(self.tongue, Term::Hour).into(),
            Reel::Minute => term(self.tongue, Term::Minute).into(),
            Reel::Second => term(self.tongue, Term::Second).into(),
            Reel::Half => format!("{} / {}", read::halves(self.tongue).0, read::halves(self.tongue).1),
        }
    }

    pub fn now(&self) -> Option<u32> {
        match &self.p.now {
            Some(now) => unstamp(now, false),
            None => self.p.hands.as_ref().and_then(|hands| unstamp(&hands().0, false)),
        }
    }

    fn home(&self) -> Option<i32> {
        if let Some(home) = &self.p.home {
            return offset(home);
        }
        let (here, epoch) = self.p.hands.as_ref()?();
        let shift = i64::from(unstamp(&here, false)?) - (epoch / 1000.0) as i64 % i64::from(DAY);
        let shift = (shift + 11 * i64::from(HOUR)).rem_euclid(i64::from(DAY)) - 11 * i64::from(HOUR);
        i32::try_from((shift + 450).div_euclid(900) * 900).ok()
    }

    pub fn show(&self, at: u32) -> String {
        if let Some(format) = &self.p.format {
            return write(at, format, self.tongue);
        }
        if self.duration() {
            return length(at);
        }
        let seconds = if self.has("seconds") { ":ss" } else { "" };
        let pattern = match (self.half(), half_first(self.tongue)) {
            (true, true) => format!("a h:mm{seconds}"),
            (true, false) => format!("h:mm{seconds} a"),
            _ => format!("HH:mm{seconds}"),
        };
        write(at, &pattern, self.tongue)
    }

    pub fn times(&self, value: &str) -> Times {
        let one = |text: &str| unstamp(text, self.duration()).filter(|at| self.duration() || *at < DAY);
        if self.range() {
            let (from, to) = value.split_once(',').unwrap_or((value, ""));
            let from = one(from);
            return vec![from, one(to).filter(|_| from.is_some())];
        }
        if self.many() {
            let mut all: Vec<u32> = value.split(',').filter_map(one).collect();
            all.sort_unstable();
            all.dedup();
            return all.into_iter().map(Some).collect();
        }
        vec![one(value)]
    }

    pub fn store(&self, times: &[Option<u32>]) -> String {
        let one = |at: &Option<u32>| at.map(|at| stamp(at, self.has("seconds"))).unwrap_or_default();
        if times.iter().all(Option::is_none) {
            return String::new();
        }
        times.iter().map(one).collect::<Vec<_>>().join(",")
    }

    fn held<'a>(mood: &'a Mood, value: &'a str) -> &'a str {
        mood.draft.as_deref().unwrap_or(value)
    }

    fn active(&self, mood: &Mood, value: &str) -> Option<u32> {
        let times = self.times(Kit::held(mood, value));
        mood.aim.or_else(|| match (self.many(), self.range()) {
            (true, _) => times.last().copied().flatten(),
            (_, true) => times[mood.side.min(1)].or(if mood.side == 1 { times[0] } else { None }),
            _ => times[0],
        })
    }

    fn base(&self, mood: &Mood, value: &str) -> u32 {
        self.active(mood, value).unwrap_or_else(|| {
            let start = if self.duration() { 0 } else { self.p.now.as_deref().and_then(|now| unstamp(now, false)).unwrap_or(NOON) };
            self.hours.nearest(start, self.snap()).unwrap_or(start)
        })
    }

    fn fit(&self, from: u32, to: u32) -> Option<String> {
        if from == to {
            return Some(format!("The end must be after {}", self.show(from)));
        }
        let long = far(from, to);
        if !self.hours.fits(from, long) {
            return Some(if to < from { format!("The end must be after {}", self.show(from)) } else { "That is outside the open hours".into() });
        }
        if let Some(block) = self.hours.crossed(from, long) {
            let why = if block.why.is_empty() { "not free" } else { &block.why };
            return Some(format!("{} to {} is {why}", self.show(block.from), self.show(block.end() % DAY)));
        }
        let edge = |text: &Option<String>| text.as_deref().and_then(|text| if text.contains(':') { unstamp(text, true) } else { span(text) });
        too(long, edge(&self.p.shortest), edge(&self.p.longest))
    }

    fn why(&self, mood: &Mood, times: &[Option<u32>], at: u32) -> Option<String> {
        if let Some(why) = self.hours.why(at) {
            let ends_here = self.range() && mood.side == 1 && times[0].is_some_and(|from| self.fit(from, at).is_none());
            if !ends_here {
                return Some(why.text(&self.show(at), |at| self.show(at)));
            }
        }
        if self.range() && mood.side == 1 {
            if let Some(why) = times[0].and_then(|from| self.fit(from, at)) {
                return Some(why);
            }
        }
        self.p.check.as_ref().and_then(|check| check(stamp(at, self.has("seconds")))).filter(|why| !why.is_empty())
    }

    pub fn said(&self, times: &[Option<u32>]) -> Option<String> {
        let shown: Vec<String> = times.iter().flatten().map(|at| self.show(*at)).collect();
        match (shown.len(), self.range()) {
            (0, _) => None,
            (1, true) => Some(format!("{} – …", shown[0])),
            (_, true) => Some(shown.join(" – ")),
            (count, _) if count > 3 => Some(format!("{}, +{}", shown[..2].join(", "), count - 2)),
            _ => Some(shown.join(", ")),
        }
    }

    fn field_text(&self, mood: &Mood, value: &str) -> Option<String> {
        let mut times = self.times(value);
        if let Some(aim) = mood.aim.filter(|_| !self.many() && !self.has("confirm")) {
            let side = if self.range() { mood.side.min(1) } else { 0 };
            times[side] = Some(aim);
        }
        self.said(&times)
    }

    fn commit(&self, mind: &mut Mind, value: &str, times: &[Option<u32>], deeds: &mut Deeds<String>) {
        let next = self.store(times);
        let mood = &mut mind.clock;
        mood.note = None;
        mood.bits.clear();
        mood.text = None;
        mind.live = true;
        if next == Kit::held(&mind.clock, value) {
            return;
        }
        deeds.tone = Some(660.0);
        mind.said = self.said(times).unwrap_or_else(|| "Cleared".into());
        if self.has("confirm") {
            mind.clock.draft = Some(next);
        } else {
            self.send(next, deeds);
        }
    }

    fn send(&self, next: String, deeds: &mut Deeds<String>) {
        if let Some(change) = &self.p.change {
            let (change, text) = (Rc::clone(change), next.clone());
            deeds.call(move || change(text));
        }
        deeds.value = Some(next);
    }

    fn refuse(&self, mind: &mut Mind, text: String, offer: Option<u32>, inside: bool, deeds: &mut Deeds<String>) {
        mind.live = true;
        mind.said.clone_from(&text);
        mind.clock.shakes += 1;
        mind.clock.note = Some(Note { text, offer, inside });
        deeds.tone = Some(220.0);
    }

    fn give(&self, mind: &mut Mind, value: &str, at: u32, done: bool, deeds: &mut Deeds<String>) {
        let mut times = self.times(Kit::held(&mind.clock, value));
        if self.many() {
            mind.clock.aim = Some(at);
            return;
        }
        mind.clock.aim = None;
        if !self.range() {
            return self.commit(mind, value, &[Some(at)], deeds);
        }
        if mind.clock.side == 1 && times[0].is_some() {
            times[1] = Some(at);
        } else {
            mind.clock.side = 0;
            if let (Some(from), Some(to)) = (times[0], times[1]) {
                let kept = (at + far(from, to)) % DAY;
                times[1] = [to, kept].into_iter().find(|to| self.fit(at, *to).is_none());
            }
            times[0] = Some(at);
            if done {
                mind.clock.side = 1;
                mind.clock.stage = 0;
            }
        }
        self.commit(mind, value, &times, deeds);
    }

    fn take(&self, mind: &mut Mind, value: &str, at: u32, inside: bool, done: bool, deeds: &mut Deeds<String>) -> bool {
        let times = self.times(Kit::held(&mind.clock, value));
        if mind.clock.side == 1 && self.range() && times[0].is_none() {
            mind.clock.side = 0;
        }
        match self.why(&mind.clock, &times, at) {
            Some(why) => {
                mind.clock.aim = mind.clock.aim.filter(|_| self.many());
                let free = |other: &u32| *other != at && self.why(&mind.clock, &times, *other).is_none();
                let offer = self.hours.nearest(at, self.snap().max(60)).filter(free);
                self.refuse(mind, why, offer, inside, deeds);
                false
            }
            None => {
                self.give(mind, value, at, done, deeds);
                true
            }
        }
    }

    fn toggle(&self, mind: &mut Mind, value: &str, at: u32, deeds: &mut Deeds<String>) {
        let mut times = self.times(Kit::held(&mind.clock, value));
        if let Some(place) = times.iter().position(|have| *have == Some(at)) {
            times.remove(place);
        } else if let Some(why) = self.why(&mind.clock, &times, at) {
            return self.refuse(mind, why, self.hours.nearest(at, self.snap()).filter(|other| *other != at), true, deeds);
        } else if self.p.most.is_some_and(|most| times.len() as f64 >= most.get()) {
            return self.refuse(mind, format!("You can pick up to {}", times.len()), None, true, deeds);
        } else {
            times.push(Some(at));
            times.sort_unstable();
        }
        mind.clock.aim = None;
        self.commit(mind, value, &times, deeds);
    }

    fn land(&self, mind: &mut Mind, value: &str, at: u32, done: bool, deeds: &mut Deeds<String>) {
        let times = self.times(Kit::held(&mind.clock, value));
        let snap = self.snap();
        let at = if at % snap == 0 || self.minute_step() * 60 != snap { at } else { at / snap * snap };
        let place = (at / HOUR * HOUR, HOUR);
        let same_hour = |other: &u32| *other >= place.0 && *other < place.0 + place.1;
        let why = self.why(&mind.clock, &times, at);
        let spare = why.as_ref().and_then(|_| {
            let step = snap.max(60);
            let inside = (0..HOUR / step.min(HOUR)).map(|count| place.0 + count * step).filter(same_hour).filter(|other| self.why(&mind.clock, &times, *other).is_none());
            inside.min_by_key(|other| other.abs_diff(at)).or_else(|| self.hours.nearest(at, step).filter(|other| self.why(&mind.clock, &times, *other).is_none()))
        });
        match (why, spare) {
            (None, _) => self.give(mind, value, at, done, deeds),
            (Some(why), Some(spare)) => {
                self.give(mind, value, spare, done, deeds);
                if !same_hour(&spare) {
                    self.refuse(mind, format!("{why}. Moved to {}", self.show(spare)), None, true, deeds);
                }
            }
            (Some(why), None) => {
                mind.clock.aim = None;
                self.refuse(mind, why, None, true, deeds);
            }
        }
    }

    fn step(&self, mind: &mut Mind, value: &str, back: bool, by: u32, inside: bool, deeds: &mut Deeds<String>) {
        let Some(at) = self.active(&mind.clock, value) else {
            let start = if self.duration() { by } else { self.now().unwrap_or(NOON) };
            if let Some(at) = self.hours.nearest(start, self.snap().max(60)) {
                self.give(mind, value, at, false, deeds);
            }
            return;
        };
        let times = self.times(Kit::held(&mind.clock, value));
        let mut next = at;
        for _ in 0..=DAY / by.max(1) {
            next = match (self.duration(), back) {
                (true, true) => next.saturating_sub(by),
                (true, false) => (next + by).min(self.hours.end()),
                (_, back) => turned(next, by, back),
            };
            match self.hours.why(next) {
                Some(hours::Why::Early(_) | hours::Why::Late(_)) => break,
                Some(_) => {}
                None if self.why(&mind.clock, &times, next).is_none() => return self.give(mind, value, next, false, deeds),
                None => break,
            }
        }
        if let Some(why) = self.why(&mind.clock, &times, next) {
            self.refuse(mind, why, None, inside, deeds);
        }
    }

    fn nudge(&self) -> u32 {
        self.step.unwrap_or(300)
    }

    fn preset(&self, text: &str, held: Option<u32>) -> Times {
        let text = text.trim();
        if self.duration() {
            let more = text.strip_prefix('+').and_then(span).map(|more| (held.unwrap_or_default() + more).min(self.hours.end()));
            return vec![more.or_else(|| span(text))];
        }
        if self.range() {
            if let Some(both) = self.both(text) {
                return both;
            }
        }
        let now = self.now();
        let heard = read::time(text, now, self.tongue).map(|heard| heard.at);
        let moves = text == "now" || text.starts_with(['+', '-']) || text.starts_with("in ");
        let snap = self.step.unwrap_or(60);
        vec![heard.map(|at| if moves { at.div_ceil(snap) * snap % DAY } else { at })]
    }

    fn presets(&self) -> Picks {
        match &self.p.presets {
            Some(presets) => presets.clone(),
            None if !self.has("quick") => Picks::default(),
            None if self.duration() => ["15m", "30m", "45m", "1h", "2h"].into(),
            None if self.range() => [("09:00,17:00", "Workday"), ("09:00,12:00", "Morning"), ("13:00,17:00", "Afternoon")].into(),
            None => ["+15m", "+30m", "+1h"].into(),
        }
    }

    fn smart(&self, heard: read::Heard) -> u32 {
        let later = heard.at + HALF;
        if !heard.sure && later < DAY && !self.hours.open(heard.at) && self.hours.open(later) { later } else { heard.at }
    }

    fn both(&self, text: &str) -> Option<Times> {
        let one = |text: &str| read::time(text, self.now(), self.tongue);
        ends(text).into_iter().find_map(|(from, to)| {
            let (from, to) = (one(from)?, one(to)?);
            let start = self.smart(from);
            let end = self.smart(to);
            let end = if !to.sure && end <= start && end + HALF > start && end < HALF { end + HALF } else { end };
            Some(vec![Some(start), Some(end)])
        })
    }

    pub fn hear(&self, text: &str) -> Option<Times> {
        if self.duration() {
            return span(text).map(|at| vec![Some(at)]);
        }
        let one = |text: &str| read::time(text, self.now(), self.tongue).map(|heard| Some(self.smart(heard)));
        if self.range() {
            return self.both(text).or_else(|| Some(vec![one(text)?, None]));
        }
        if self.many() {
            return text.split(',').map(str::trim).filter(|part| !part.is_empty()).map(one).collect::<Option<Times>>().filter(|all| !all.is_empty());
        }
        one(text).map(|at| vec![at])
    }

    fn put_all(&self, mind: &mut Mind, value: &str, times: Times, inside: bool, deeds: &mut Deeds<String>) -> bool {
        match (&times[..], self.range(), self.many()) {
            ([Some(from), Some(to)], true, _) => {
                let fail = self.hours.why(*from).map(|why| why.text(&self.show(*from), |at| self.show(at))).or_else(|| self.fit(*from, *to));
                if let Some(why) = fail {
                    self.refuse(mind, why, None, inside, deeds);
                    return false;
                }
                mind.clock.aim = None;
                self.commit(mind, value, &times, deeds);
                true
            }
            ([Some(from), None], true, _) => {
                mind.clock.side = 0;
                self.take(mind, value, *from, inside, true, deeds)
            }
            (_, _, true) => {
                let mut all = times;
                all.sort_unstable();
                all.dedup();
                if let Some(why) = all.iter().flatten().find_map(|at| self.why(&mind.clock, &all, *at)) {
                    self.refuse(mind, why, None, inside, deeds);
                    return false;
                }
                self.commit(mind, value, &all, deeds);
                true
            }
            ([Some(at), ..], ..) => self.take(mind, value, *at, inside, true, deeds),
            _ => false,
        }
    }

    fn typed(&self, mind: &mut Mind, value: &str, deeds: &mut Deeds<String>) {
        let Some(text) = mind.clock.text.clone() else {
            return;
        };
        if text.trim().is_empty() {
            let none = self.times("");
            return self.commit(mind, value, &none, deeds);
        }
        match self.hear(&text) {
            Some(times) => {
                if self.put_all(mind, value, times, false, deeds) {
                    mind.clock.text = None;
                }
            }
            None => {
                let sample = match (self.duration(), self.range()) {
                    (true, _) => "Write a length like 1h 30m or 45 min",
                    (_, true) => "Write two times like 9 to 17:30",
                    _ => "Write a time like 9:30 or 3pm",
                };
                self.refuse(mind, sample.into(), None, false, deeds);
            }
        }
    }

    fn told(&self, mind: &Mind) -> Option<(&'static str, String)> {
        if let Some(note) = mind.clock.note.as_ref().filter(|note| !note.inside) {
            return Some(("bad", note.text.clone()));
        }
        let given = [("bad", &self.p.error), ("good", &self.p.good), ("warn", &self.p.warn), ("lock", &self.p.lock)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)));
        given.or_else(|| self.p.hint.clone().map(|hint| ("hint", hint)))
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Clock(deed) = act else {
            return deeds;
        };
        if !self.frozen() || matches!(deed, Deed::Focus) {
            let last = !self.range() || (mind.clock.side == 1 && self.times(Kit::held(&mind.clock, value))[0].is_some());
            self.act_on(mind, value, deed, press, &mut deeds);
            mind.clock.over = self.finishes(&mind.clock, deeds.value.as_ref().unwrap_or(value), deed, last);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        self.paint(mind, value, slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Clock(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &String) -> String {
        value.clone()
    }

    fn load(&self, _: &mut Mind, text: &str) -> String {
        self.store(&self.times(text))
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
