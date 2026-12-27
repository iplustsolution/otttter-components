use std::fmt;

use super::words::{Level, Voice, Word};
use crate::kit::sect::{Bell, Run};

const ARM: u32 = 320;
const BACK: u32 = 40;
const REST: u32 = 280;
const AGAIN: u32 = 700;
const SOON: u32 = 120;
const ADMIRE: u32 = 1_250;
const LEAP: f64 = 24.0;
const END: f64 = 95.0;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Hushed(pub String);

impl fmt::Debug for Hushed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_empty() { "none" } else { "•••" })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Pop,
    Bound,
    Near,
    Inline,
    Card,
    Undo,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Ask,
    Busy,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grab {
    #[default]
    No,
    Fresh,
    On,
    Bad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Tick(usize),
    Phrase,
    Secret,
    Approval,
    Wait(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>),
    Toggle,
    Shown,
    Opened(bool),
    Go,
    Arm(u32),
    Second(u32),
    Back,
    Rest(u32),
    Free(u32),
    Soon(u32),
    Leave(u32),
    Lapse(u32),
    Held(u32),
    Work(bool, Option<String>),
    Yes,
    No(&'static str),
    Save,
    Key,
    YesKey,
    YesUp,
    Press,
    Let,
    Grab,
    Slide,
    Drop,
    SlideKey,
    Settle,
    Type,
    Paste,
    Enter,
    Secret,
    Tick(usize),
    Again,
    Request,
    Undo,
    Nudge,
    Edge(bool),
}

#[derive(Clone, Default, PartialEq)]
pub struct Poke {
    pub now: f64,
    pub value: String,
    pub key: String,
    pub checked: bool,
    pub repeat: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub open: bool,
    pub armed: bool,
    pub shut: bool,
    pub skip: bool,
    pub phase: Phase,
    pub since: f64,
    pub seconds: u32,
    pub stamp: u32,
    pub turn: u32,
    pub typed: String,
    pub refill: u32,
    pub pasted: bool,
    pub secret: Hushed,
    pub odd: bool,
    pub ticked: Vec<usize>,
    pub holding: bool,
    pub held: u32,
    pub touched: bool,
    pub twice: bool,
    pub grab: Grab,
    pub raw: f64,
    pub slide: f64,
    pub shakes: u32,
    pub nudges: u32,
    pub why: Option<String>,
    pub again: bool,
    pub known: bool,
    pub requested: bool,
    pub escaped: bool,
    pub answered: bool,
    pub barred: bool,
    pub seen: bool,
}

#[derive(Default)]
pub struct Done {
    pub calls: Vec<Run>,
    pub later: Vec<(u32, Deed)>,
    pub focus: Option<String>,
    pub keep: Option<(String, String)>,
    pub tone: Option<f64>,
}

#[derive(Clone)]
pub struct Kit {
    pub id: String,
    pub form: Form,
    pub level: Level,
    pub voice: Voice,
    pub open: Option<(bool, Run, Run)>,
    pub own_end: bool,
    pub locked: bool,
    pub first: String,
    pub back: Option<String>,
    pub phrase: Option<String>,
    pub loose: bool,
    pub paste: bool,
    pub hold: Option<u32>,
    pub slide: bool,
    pub ticks: usize,
    pub wait: u32,
    pub eager: bool,
    pub secret: bool,
    pub digits: Option<usize>,
    pub approver: Option<String>,
    pub approved: bool,
    pub undo: Option<u32>,
    pub remember: Option<String>,
    pub works: bool,
    pub busy: bool,
    pub failed: Option<String>,
    pub ends: bool,
    pub expires: Option<u32>,
    pub focus_next: Option<String>,
    pub feels: (bool, bool),
    pub onyes: Vec<Run>,
    pub onno: Option<Run>,
    pub onclose: Option<Bell<String>>,
    pub onopen: Option<Run>,
    pub onsecret: Option<Bell<String>>,
    pub onrequest: Option<Run>,
    pub onsave: Option<Run>,
    pub onundo: Option<Run>,
}

impl Default for Kit {
    fn default() -> Kit {
        Kit {
            id: String::new(),
            form: Form::Pop,
            level: Level::Ask,
            voice: Voice::default(),
            open: None,
            own_end: false,
            locked: false,
            first: String::new(),
            back: None,
            phrase: None,
            loose: false,
            paste: false,
            hold: None,
            slide: false,
            ticks: 0,
            wait: 0,
            eager: false,
            secret: false,
            digits: None,
            approver: None,
            approved: false,
            undo: None,
            remember: None,
            works: false,
            busy: false,
            failed: None,
            ends: false,
            expires: None,
            focus_next: None,
            feels: (false, false),
            onyes: Vec::new(),
            onno: None,
            onclose: None,
            onopen: None,
            onsecret: None,
            onrequest: None,
            onsave: None,
            onundo: None,
        }
    }
}

pub fn same(one: char, two: char, loose: bool) -> bool {
    one == two || (loose && one.to_lowercase().eq(two.to_lowercase()))
}

pub fn matched(phrase: &str, typed: &str, loose: bool) -> usize {
    phrase.chars().zip(typed.chars()).take_while(|(one, two)| same(*one, *two, loose)).count()
}

fn whole(phrase: &str, typed: &str, loose: bool) -> bool {
    let long = phrase.chars().count();
    long == typed.chars().count() && matched(phrase, typed, loose) == long
}

fn ring(bell: &Bell<String>, text: &str) -> Run {
    let (bell, text) = (bell.clone(), text.to_string());
    std::rc::Rc::new(move || bell(text.clone()))
}

impl Kit {
    pub fn right(&self, mood: &Mood) -> bool {
        self.phrase.as_deref().map_or(true, |phrase| whole(phrase, mood.typed.trim(), self.loose))
    }

    pub fn told(&self, mood: &Mood) -> bool {
        match self.digits {
            _ if !self.secret => true,
            Some(long) => !mood.odd && mood.secret.0.chars().count() == long,
            None => !mood.secret.0.is_empty(),
        }
    }

    pub fn left(&self, mood: &Mood) -> u32 {
        if self.eager && self.phrase.is_some() && self.right(mood) {
            return 0;
        }
        self.wait.saturating_sub(mood.seconds)
    }

    pub fn ends_in(&self, mood: &Mood) -> Option<u32> {
        self.expires.map(|all| all.saturating_sub(mood.seconds))
    }

    pub fn gate(&self, mood: &Mood) -> Option<Gate> {
        if let Some(at) = (0..self.ticks).find(|at| !mood.ticked.contains(at)) {
            Some(Gate::Tick(at))
        } else if !self.right(mood) {
            Some(Gate::Phrase)
        } else if !self.told(mood) {
            Some(Gate::Secret)
        } else if self.approver.is_some() && !self.approved {
            Some(Gate::Approval)
        } else {
            Some(self.left(mood)).filter(|left| *left > 0).map(Gate::Wait)
        }
    }

    pub fn gated(&self) -> bool {
        self.ticks > 0 || self.phrase.is_some() || self.secret || self.approver.is_some() || self.wait > 0
    }

    pub fn shown(&self, mood: &Mood) -> bool {
        match (&self.open, self.form) {
            (Some((open, ..)), _) => *open,
            (_, Form::Card) => true,
            _ => mood.open,
        }
    }

    fn popped(&self) -> bool {
        matches!(self.form, Form::Pop | Form::Near)
    }

    fn part(&self, name: &str) -> Option<String> {
        Some(format!("{}-{name}", self.id))
    }

    fn forget(&self, mood: &mut Mood) {
        if mood.odd || !mood.secret.0.is_empty() {
            mood.odd = false;
            mood.secret = Hushed::default();
            mood.refill = mood.refill.wrapping_add(1);
        }
    }

    fn clean(&self, mood: &mut Mood) {
        self.forget(mood);
        let used = self.form == Form::Card || mood.refill > 0 || mood.seconds > 0 || mood.again || !mood.typed.is_empty() || !mood.ticked.is_empty();
        *mood = Mood {
            live: mood.live,
            known: mood.known,
            shut: mood.shut,
            skip: mood.skip,
            open: mood.open,
            stamp: mood.stamp.wrapping_add(1),
            turn: mood.turn.wrapping_add(u32::from(used)),
            held: mood.held.wrapping_add(1),
            requested: mood.requested,
            ..Mood::default()
        };
    }

    fn start(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        if mood.open {
            return;
        }
        let turn = mood.turn;
        self.clean(mood);
        mood.open = true;
        mood.since = now;
        done.later.push((ARM, Deed::Arm(mood.stamp)));
        if self.wait > 0 || self.expires.is_some() || self.undo.is_some() {
            done.later.push((1_000, Deed::Second(mood.stamp)));
        }
        if let Some(seconds) = self.undo {
            done.later.push((seconds.saturating_mul(1_000), Deed::Lapse(mood.stamp)));
        }
        if !self.first.is_empty() && (mood.turn != turn || !self.popped()) {
            done.focus = Some(self.first.clone());
        }
        done.calls.extend(self.onopen.iter().cloned());
    }

    fn end(&self, mood: &mut Mood, done: &mut Done, why: &str) {
        self.shut(mood, done, why, false);
    }

    fn shut(&self, mood: &mut Mood, done: &mut Done, why: &str, native: bool) {
        if self.form == Form::Card {
            self.clean(mood);
            done.later.push((ARM, Deed::Arm(mood.stamp)));
            if self.wait > 0 || self.expires.is_some() {
                mood.since = 0.0;
                done.later.push((1_000, Deed::Second(mood.stamp)));
            }
        } else {
            if !mood.open && self.popped() {
                return;
            }
            mood.open = false;
            mood.armed = false;
            mood.holding = false;
            mood.held = mood.held.wrapping_add(1);
            self.forget(mood);
            mood.stamp = mood.stamp.wrapping_add(1);
            done.later.push((REST, Deed::Rest(mood.stamp)));
            if self.popped() && !native {
                mood.shut = true;
                mood.skip = true;
                done.later.push((BACK, Deed::Back));
            }
            if !(native && why == "outside") {
                done.focus = self.back.clone();
            }
        }
        if why == "yes" {
            done.focus = self.focus_next.clone().or(done.focus.take());
        } else {
            done.calls.extend(self.onno.iter().cloned());
        }
        done.calls.extend(self.onclose.iter().map(|bell| ring(bell, why)));
        done.calls.extend(self.open.iter().filter(|(open, ..)| *open).map(|(_, hide, _)| hide.clone()));
    }

    fn refuse(&self, mood: &mut Mood, done: &mut Done, why: Option<String>, focus: Option<String>) {
        mood.shakes = mood.shakes.wrapping_add(1);
        mood.holding = false;
        mood.held = mood.held.wrapping_add(1);
        mood.why = why;
        done.focus = focus;
    }

    fn open_gate(&self, mood: &mut Mood, done: &mut Done) -> bool {
        let voice = &self.voice;
        let Some(gate) = self.gate(mood) else { return true };
        let (why, focus) = match gate {
            Gate::Tick(at) => (voice.say(Word::Ticks), self.part(&format!("tick-{at}"))),
            Gate::Phrase if mood.typed.is_empty() => (voice.say(Word::Fill), self.part("phrase")),
            Gate::Phrase => (voice.say(Word::Differs), self.part("phrase")),
            Gate::Secret => (voice.say(if mood.odd { Word::Digits } else { Word::Fill }), self.part("secret")),
            Gate::Approval => (voice.person(Word::Needs, self.approver.as_deref().unwrap_or_default()), None),
            Gate::Wait(left) => (voice.count(Word::Wait, left), None),
        };
        self.refuse(mood, done, Some(why), focus);
        false
    }

    pub fn quiet(&self, mood: &Mood) -> bool {
        mood.answered || matches!(mood.phase, Phase::Busy | Phase::Done) || (!mood.armed && self.form != Form::Card)
    }

    fn fire(&self, mood: &mut Mood, done: &mut Done) {
        mood.answered = true;
        mood.holding = false;
        mood.why = None;
        mood.twice = false;
        done.tone = Some(if self.level.grave() { 196.0 } else { 523.0 });
        let secret = std::mem::take(&mut mood.secret);
        if self.secret {
            mood.refill = mood.refill.wrapping_add(1);
            done.calls.extend(self.onsecret.iter().map(|bell| ring(bell, &secret.0)));
        }
        done.calls.extend(self.onyes.iter().cloned());
        if let Some(name) = self.remember.as_ref().filter(|_| mood.again) {
            mood.known = true;
            done.keep = Some((name.clone(), "yes".into()));
        }
        if self.works {
            mood.phase = Phase::Busy;
            mood.seen = false;
            done.focus = self.part("card");
            done.later.push((SOON, Deed::Soon(mood.stamp)));
        } else {
            self.finish(mood, done);
        }
    }

    fn finish(&self, mood: &mut Mood, done: &mut Done) {
        if self.ends {
            mood.phase = Phase::Done;
            mood.why = None;
            done.focus = self.part("card");
            if self.form != Form::Card {
                done.later.push((ADMIRE, Deed::Leave(mood.stamp)));
            }
        } else if self.own_end {
            done.later.push((AGAIN, Deed::Free(mood.stamp)));
        } else {
            self.end(mood, done, "yes");
        }
    }

    fn fail(&self, mood: &mut Mood, done: &mut Done) {
        mood.phase = Phase::Failed;
        mood.answered = false;
        mood.slide = 0.0;
        mood.raw = 0.0;
        mood.shakes = mood.shakes.wrapping_add(1);
        done.tone = Some(147.0);
        done.focus = self.part(if self.secret { "secret" } else { "yes" });
    }

    fn agree(&self, mood: &mut Mood, done: &mut Done) {
        if !self.quiet(mood) && self.open_gate(mood, done) {
            self.fire(mood, done);
        }
    }

    fn press(&self, mood: &mut Mood, done: &mut Done) {
        let Some(all) = self.hold else { return };
        mood.touched = true;
        if self.quiet(mood) || mood.holding || !self.open_gate(mood, done) {
            return;
        }
        mood.holding = true;
        mood.why = None;
        mood.held = mood.held.wrapping_add(1);
        done.later.push((all, Deed::Held(mood.held)));
    }

    fn release(&self, mood: &mut Mood) {
        if mood.holding {
            mood.holding = false;
            mood.held = mood.held.wrapping_add(1);
            mood.why = Some(self.voice.say(Word::Holding));
        }
    }

    fn settle(&self, mood: &mut Mood, done: &mut Done) {
        mood.grab = Grab::No;
        done.later.push((0, Deed::Settle));
    }

    fn slid(&self, mood: &mut Mood, done: &mut Done) {
        if self.quiet(mood) || !self.open_gate(mood, done) {
            self.settle(mood, done);
        } else {
            mood.slide = 100.0;
            mood.raw = 100.0;
            mood.grab = Grab::No;
            self.fire(mood, done);
        }
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        let now = poke.now;
        let ours = |stamp: &u32, mood: &Mood| *stamp == mood.stamp;
        if *deed == Deed::Enter {
            mood.pasted = false;
        }
        let deed = if poke.key == "Escape" && matches!(deed, Deed::Enter | Deed::YesKey | Deed::SlideKey) { &Deed::Key } else { deed };
        match deed {
            Deed::Wake(saved) => {
                mood.live = true;
                mood.known = self.remember.is_some() && saved.as_deref() == Some("yes");
                if self.form == Form::Card {
                    mood.armed = true;
                    mood.since = now;
                    if self.wait > 0 || self.expires.is_some() {
                        done.later.push((1_000, Deed::Second(mood.stamp)));
                    }
                }
            }
            Deed::Toggle if mood.skip => mood.skip = false,
            Deed::Toggle if mood.open => {
                let why = if mood.escaped { "escape" } else { "outside" };
                self.shut(mood, &mut done, why, true);
            }
            Deed::Toggle | Deed::Shown => self.start(mood, &mut done, now),
            Deed::Opened(true) => self.start(mood, &mut done, now),
            Deed::Opened(false) if mood.open => {
                mood.open = false;
                mood.armed = false;
                self.forget(mood);
                mood.stamp = mood.stamp.wrapping_add(1);
                done.focus = self.back.clone();
                done.later.push((REST, Deed::Rest(mood.stamp)));
                let why = if mood.answered { "yes" } else { "closed" };
                if !mood.answered {
                    done.calls.extend(self.onno.iter().cloned());
                }
                done.calls.extend(self.onclose.iter().map(|bell| ring(bell, why)));
            }
            Deed::Go if mood.known => {
                if !mood.barred {
                    mood.barred = true;
                    done.later.push((AGAIN, Deed::Free(mood.stamp)));
                    done.calls.extend(self.onyes.iter().cloned());
                    done.calls.extend(self.onclose.iter().map(|bell| ring(bell, "remembered")));
                }
            }
            Deed::Go => match &self.open {
                Some((_, _, show)) => done.calls.push(show.clone()),
                None => self.start(mood, &mut done, now),
            },
            Deed::Arm(stamp) if ours(stamp, mood) => mood.armed = true,
            Deed::Second(stamp) if ours(stamp, mood) && (mood.open || self.form == Form::Card) => {
                if mood.since <= 0.0 {
                    mood.since = now - 1_000.0;
                }
                let gone = ((now - mood.since) / 1_000.0 + 0.2).floor().clamp(0.0, 86_400.0) as u32;
                let slept = mood.seconds < self.wait;
                mood.seconds = gone.max(mood.seconds);
                if slept && mood.seconds >= self.wait {
                    mood.why = None;
                }
                let still = matches!(mood.phase, Phase::Ask | Phase::Failed);
                if self.ends_in(mood) == Some(0) && still && self.undo.is_none() {
                    self.end(mood, &mut done, "expired");
                } else if mood.seconds < self.wait || self.expires.is_some() || self.undo.is_some() {
                    done.later.push((1_000, Deed::Second(mood.stamp)));
                }
            }
            Deed::Back => mood.shut = false,
            Deed::Rest(stamp) if ours(stamp, mood) && !mood.open => self.clean(mood),
            Deed::Free(stamp) if ours(stamp, mood) => {
                mood.answered = false;
                mood.barred = false;
                mood.slide = 0.0;
                mood.raw = 0.0;
            }
            Deed::Leave(stamp) if ours(stamp, mood) => self.end(mood, &mut done, "yes"),
            Deed::Lapse(stamp) if ours(stamp, mood) && mood.open => {
                mood.open = false;
                mood.stamp = mood.stamp.wrapping_add(1);
                done.calls.extend(self.onyes.iter().cloned());
                done.calls.extend(self.onclose.iter().map(|bell| ring(bell, "yes")));
                done.focus = self.focus_next.clone().or(self.back.clone());
            }
            Deed::Undo if mood.open => {
                mood.open = false;
                mood.stamp = mood.stamp.wrapping_add(1);
                done.calls.extend(self.onundo.iter().cloned());
                done.calls.extend(self.onclose.iter().map(|bell| ring(bell, "undo")));
                done.focus = self.back.clone();
            }
            Deed::Soon(stamp) if ours(stamp, mood) && mood.phase == Phase::Busy && !mood.seen && !self.busy => {
                if self.failed.is_some() {
                    self.fail(mood, &mut done);
                } else {
                    self.finish(mood, &mut done);
                }
            }
            Deed::Work(true, _) => {
                if mood.phase != Phase::Busy {
                    mood.phase = Phase::Busy;
                }
                mood.seen = true;
            }
            Deed::Work(false, failed) if mood.phase == Phase::Busy && (mood.seen || failed.is_some()) => {
                if failed.is_some() {
                    self.fail(mood, &mut done);
                } else {
                    self.finish(mood, &mut done);
                }
            }
            Deed::Yes if mood.barred => {
                if self.level == Level::Critical {
                    mood.why = Some(self.voice.say(Word::NoEnter));
                    mood.shakes = mood.shakes.wrapping_add(1);
                }
            }
            Deed::Yes if self.hold.is_some() => {
                if mood.touched {
                    mood.touched = false;
                } else if mood.twice {
                    self.agree(mood, &mut done);
                } else if !self.quiet(mood) && self.open_gate(mood, &mut done) {
                    mood.twice = true;
                    mood.why = Some(self.voice.say(Word::Twice));
                }
            }
            Deed::Yes => self.agree(mood, &mut done),
            Deed::YesKey if poke.repeat => mood.barred = true,
            Deed::YesKey if poke.key == "Enter" && self.level == Level::Critical => mood.barred = true,
            Deed::YesKey if matches!(poke.key.as_str(), "Enter" | " ") => self.press(mood, &mut done),
            Deed::YesUp => {
                mood.barred = false;
                if matches!(poke.key.as_str(), "Enter" | " ") {
                    self.release(mood);
                }
            }
            Deed::Press => self.press(mood, &mut done),
            Deed::Let => self.release(mood),
            Deed::Held(stamp) if *stamp == mood.held && mood.holding => self.agree(mood, &mut done),
            Deed::No(why) => {
                if self.shown(mood) && mood.phase != Phase::Busy && mood.phase != Phase::Done {
                    self.end(mood, &mut done, why);
                }
            }
            Deed::Save if !self.quiet(mood) => {
                mood.answered = true;
                done.calls.extend(self.onsave.iter().cloned());
                let no = Kit { onno: None, ..self.clone() };
                no.end(mood, &mut done, "save");
            }
            Deed::Key if poke.key == "Escape" => {
                if self.locked || matches!(mood.phase, Phase::Busy | Phase::Done) {
                    mood.nudges = mood.nudges.wrapping_add(1);
                } else if self.popped() && !self.works {
                    mood.escaped = true;
                } else if !matches!(self.form, Form::Card | Form::Undo) {
                    self.end(mood, &mut done, "escape");
                }
            }
            Deed::Nudge => mood.nudges = mood.nudges.wrapping_add(1),
            Deed::Grab => mood.grab = Grab::Fresh,
            Deed::Slide => {
                let to = poke.value.parse::<f64>().unwrap_or(0.0).clamp(0.0, 100.0);
                if mood.grab == Grab::Fresh {
                    mood.grab = if (to - mood.slide).abs() > LEAP { Grab::Bad } else { Grab::On };
                }
                mood.raw = to;
                if mood.grab != Grab::Bad && !self.quiet(mood) {
                    mood.slide = to;
                    mood.why = None;
                }
            }
            Deed::Drop => match mood.grab {
                Grab::On if mood.slide >= END => self.slid(mood, &mut done),
                Grab::On | Grab::Bad => {
                    mood.why = Some(self.voice.say(Word::ToTheEnd));
                    self.settle(mood, &mut done);
                }
                _ => {}
            },
            Deed::SlideKey if poke.key == "Enter" && self.level == Level::Critical => mood.why = Some(self.voice.say(Word::NoEnter)),
            Deed::SlideKey if matches!(poke.key.as_str(), "Enter" | " ") && !poke.repeat => {
                if mood.slide >= END {
                    self.slid(mood, &mut done);
                } else {
                    mood.why = Some(self.voice.say(Word::ToTheEnd));
                }
            }
            Deed::Settle if !mood.answered => {
                mood.raw = 0.0;
                mood.slide = 0.0;
            }
            Deed::Type => {
                if mood.pasted && !self.paste {
                    mood.typed.clear();
                    mood.pasted = false;
                    mood.refill = mood.refill.wrapping_add(1);
                    mood.why = Some(self.voice.say(Word::ByHand));
                    mood.shakes = mood.shakes.wrapping_add(1);
                    done.focus = self.part("phrase");
                } else {
                    let leap = poke.value.chars().count() > mood.typed.chars().count() + 3;
                    mood.typed = poke.value.chars().take(400).collect();
                    mood.why = None;
                    if leap && !self.paste && self.right(mood) {
                        mood.typed.clear();
                        mood.refill = mood.refill.wrapping_add(1);
                        mood.why = Some(self.voice.say(Word::ByHand));
                        done.focus = self.part("phrase");
                    }
                }
            }
            Deed::Paste => mood.pasted = true,
            Deed::Secret => {
                let typed = &poke.value;
                mood.odd = self.digits.is_some() && typed.chars().any(|letter| !letter.is_ascii_digit() && !matches!(letter, ' ' | '-'));
                mood.secret = Hushed(match self.digits {
                    Some(long) => typed.chars().filter(char::is_ascii_digit).take(long).collect(),
                    None => typed.chars().take(1_024).collect(),
                });
                mood.why = mood.odd.then(|| self.voice.say(Word::Digits));
            }
            Deed::Enter if poke.key == "Enter" && !poke.repeat => {
                if self.level == Level::Critical || self.hold.is_some() || self.slide {
                    if self.open_gate(mood, &mut done) {
                        done.focus = self.part("yes");
                    }
                } else {
                    self.agree(mood, &mut done);
                }
            }
            Deed::Tick(at) => {
                mood.ticked.retain(|have| have != at);
                if poke.checked {
                    mood.ticked.push(*at);
                }
                mood.why = None;
            }
            Deed::Again => mood.again = poke.checked,
            Deed::Request if !mood.requested => {
                mood.requested = true;
                done.calls.extend(self.onrequest.iter().cloned());
            }
            Deed::Edge(first) => done.focus = self.part(if *first && !matches!(mood.phase, Phase::Busy | Phase::Done) { "yes" } else { "card" }),
            _ => {}
        }
        done
    }
}
