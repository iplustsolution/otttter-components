use std::rc::Rc;

use crate::kit::sect::{Bell, Run};

pub const POINTER: u8 = 1;
pub const FOCUS: u8 = 2;
pub const HIDDEN: u8 = 4;
const HUSH: u32 = 2_000;
const TRYING: u32 = 900;
const LONGEST: f64 = 120_000.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>),
    Net(bool),
    Hold(u8, bool),
    Main,
    Second,
    Pick(usize),
    Say(String),
    Files,
    Step(usize),
    Copy(&'static str),
    Copied(&'static str, bool),
    Hush(u32),
    Type,
    Send,
    Again,
    Due(u32),
    Tried(u32),
    Stop,
    Leave,
    Ended,
    Rate(u8),
    Print,
    Save,
    Share,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Poke {
    pub now: f64,
    pub value: String,
    pub files: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Retry,
    Next,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    pub what: What,
    pub all: f64,
    pub spent: f64,
    pub since: Option<f64>,
    pub stamp: u32,
}

impl Clock {
    pub fn gone(&self, now: f64) -> f64 {
        (self.spent + self.since.map_or(0.0, |since| (now - since).max(0.0))).min(self.all)
    }

    pub fn left(&self, now: f64) -> i64 {
        ((self.all - self.gone(now)) / 1000.0).ceil() as i64
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub net: Option<bool>,
    pub back: bool,
    pub holds: u8,
    pub clock: Option<Clock>,
    pub stamps: u32,
    pub tries: u32,
    pub trying: Option<u32>,
    pub stopped: bool,
    pub ticked: Option<Vec<bool>>,
    pub typed: Option<String>,
    pub wrong: bool,
    pub sent: Option<String>,
    pub rated: Option<u8>,
    pub said: Option<(&'static str, bool, u32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Copy(&'static str, String),
    Keep(String, String),
    Go(String),
    Print,
    Save(String, String),
    Share(String, String),
}

#[derive(Default)]
pub struct Done {
    pub calls: Vec<Run>,
    pub later: Vec<(u32, Deed)>,
    pub asks: Vec<Ask>,
}

#[derive(Clone, Default)]
pub struct Kit {
    pub steps: usize,
    pub ready: Vec<bool>,
    pub remember: Option<String>,
    pub retry: Option<f64>,
    pub tries: Option<u32>,
    pub auto: bool,
    pub next: Option<String>,
    pub after: Option<f64>,
    pub kind: Option<String>,
    pub start: String,
    pub copies: Vec<(&'static str, String)>,
    pub save: Option<(String, String)>,
    pub share: Option<(String, String)>,
    pub main_href: Option<String>,
    pub onaction: Option<Run>,
    pub onsecond: Option<Run>,
    pub onretry: Option<Run>,
    pub onend: Option<Run>,
    pub onsend: Option<Bell<String>>,
    pub onpick: Option<Bell<String>>,
    pub onfiles: Option<Bell<Vec<String>>>,
    pub onstep: Option<Bell<(usize, bool)>>,
    pub onrate: Option<Bell<u8>>,
    pub picks: Vec<(String, Option<Run>)>,
}

pub fn good(kind: Option<&str>, text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() {
        return false;
    }
    if kind != Some("email") {
        return true;
    }
    let dotted = |host: &str| host.contains('.') && !host.starts_with('.') && !host.ends_with('.');
    text.split_once('@').is_some_and(|(name, host)| !name.is_empty() && dotted(host)) && !text.contains(char::is_whitespace)
}

fn wrap<T: Clone + 'static>(tell: &Bell<T>, value: T) -> Run {
    let tell = tell.clone();
    Rc::new(move || tell(value.clone()))
}

impl Kit {
    pub fn wait(&self, tries: u32) -> Option<f64> {
        let first = self.retry.filter(|first| *first > 0.0)?;
        self.tries.map_or(true, |most| tries < most).then(|| (first * 2f64.powi(tries.min(16) as i32)).min(first.max(LONGEST)))
    }

    pub fn ticks(&self, mood: &Mood) -> Vec<bool> {
        let ticked = mood.ticked.as_deref().unwrap_or_default();
        (0..self.steps).map(|at| ticked.get(at).copied().unwrap_or(false) || self.ready.get(at).copied().unwrap_or(false)).collect()
    }

    pub fn typed(&self, mood: &Mood) -> String {
        mood.typed.clone().unwrap_or_else(|| self.start.clone())
    }

    fn start(&self, mood: &mut Mood, done: &mut Done, what: What, all: f64, now: f64) {
        mood.stamps = mood.stamps.wrapping_add(1);
        let held = held(mood.holds, what);
        mood.clock = Some(Clock { what, all, spent: 0.0, since: (!held).then_some(now), stamp: mood.stamps });
        if !held {
            done.later.push((all as u32, Deed::Due(mood.stamps)));
        }
    }

    fn begin(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        mood.clock = None;
        if mood.net == Some(false) || mood.stopped {
            return;
        }
        if let Some(all) = self.wait(mood.tries) {
            self.start(mood, done, What::Retry, all, now);
        } else if let Some(all) = self.after.filter(|_| self.next.is_some()) {
            self.start(mood, done, What::Next, all, now);
        }
    }

    fn hold(&self, mood: &mut Mood, done: &mut Done, bit: u8, on: bool, now: f64) {
        mood.holds = if on { mood.holds | bit } else { mood.holds & !bit };
        let holds = mood.holds;
        let Some(clock) = &mut mood.clock else { return };
        let held = held(holds, clock.what);
        if held && clock.since.is_some() {
            clock.spent = clock.gone(now);
            clock.since = None;
        } else if !held && clock.since.is_none() {
            mood.stamps = mood.stamps.wrapping_add(1);
            clock.since = Some(now);
            clock.stamp = mood.stamps;
            done.later.push(((clock.all - clock.spent).max(0.0) as u32, Deed::Due(clock.stamp)));
        }
    }

    fn again(&self, mood: &mut Mood, done: &mut Done) {
        mood.clock = None;
        mood.back = false;
        mood.tries += 1;
        mood.stamps = mood.stamps.wrapping_add(1);
        mood.trying = Some(mood.stamps);
        done.calls.extend(self.onretry.iter().cloned());
        done.later.push((TRYING, Deed::Tried(mood.stamps)));
    }

    pub fn fixed(&self, at: usize) -> bool {
        self.onstep.is_none() && self.ready.get(at).copied().unwrap_or(false)
    }

    fn step(&self, mood: &mut Mood, done: &mut Done, at: usize) {
        if self.fixed(at) {
            return;
        }
        let mut ticks = self.ticks(mood);
        let Some(tick) = ticks.get_mut(at) else { return };
        *tick = !*tick;
        let on = *tick;
        if let Some(name) = &self.remember {
            done.asks.push(Ask::Keep(name.clone(), ticks.iter().map(|tick| if *tick { '1' } else { '0' }).collect()));
        }
        mood.ticked = Some(ticks);
        done.calls.extend(self.onstep.iter().map(|tell| wrap(tell, (at, on))));
    }

    fn say(&self, done: &mut Done, text: &str) {
        done.calls.extend(self.onpick.iter().map(|tell| wrap(tell, text.to_string())));
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        let now = poke.now;
        match deed {
            Deed::Wake(saved) => {
                mood.live = true;
                if let Some(saved) = saved.as_deref().filter(|_| self.remember.is_some()) {
                    mood.ticked = Some(saved.chars().map(|letter| letter == '1').collect());
                }
                self.begin(mood, &mut done, now);
            }
            Deed::Net(up) => {
                let back = *up && mood.net == Some(false);
                mood.net = Some(*up);
                if back && self.auto {
                    mood.tries = 0;
                    self.again(mood, &mut done);
                } else if !*up || back {
                    self.begin(mood, &mut done, now);
                }
                mood.back = back || (*up && mood.back);
            }
            Deed::Hold(bit, on) => self.hold(mood, &mut done, *bit, *on, now),
            Deed::Main if self.onaction.is_some() => done.calls.extend(self.onaction.iter().cloned()),
            Deed::Main if self.onretry.is_some() && mood.trying.is_none() => self.again(mood, &mut done),
            Deed::Main => done.asks.extend(self.main_href.iter().cloned().map(Ask::Go)),
            Deed::Again if mood.trying.is_none() => self.again(mood, &mut done),
            Deed::Second => done.calls.extend(self.onsecond.iter().cloned()),
            Deed::Pick(at) => {
                if let Some((name, run)) = self.picks.get(*at) {
                    done.calls.extend(run.iter().cloned());
                    self.say(&mut done, name);
                }
            }
            Deed::Say(text) => self.say(&mut done, text),
            Deed::Files if !poke.files.is_empty() => done.calls.extend(self.onfiles.iter().map(|tell| wrap(tell, poke.files.clone()))),
            Deed::Step(at) => self.step(mood, &mut done, *at),
            Deed::Copy(name) => {
                let text = self.copies.iter().find(|(known, _)| known == name).map(|(_, text)| text.clone());
                done.asks.extend(text.map(|text| Ask::Copy(name, text)));
            }
            Deed::Copied(name, good) => {
                mood.stamps = mood.stamps.wrapping_add(1);
                mood.said = Some((name, *good, mood.stamps));
                done.later.push((HUSH, Deed::Hush(mood.stamps)));
            }
            Deed::Hush(stamp) if mood.said.is_some_and(|(.., last)| last == *stamp) => mood.said = None,
            Deed::Type => {
                mood.typed = Some(poke.value.clone());
                mood.wrong = false;
            }
            Deed::Send => {
                let text = self.typed(mood).trim().to_string();
                mood.wrong = !good(self.kind.as_deref(), &text);
                if !mood.wrong {
                    done.calls.extend(self.onsend.iter().map(|tell| wrap(tell, text.clone())));
                    mood.sent = Some(text);
                }
            }
            Deed::Due(stamp) if mood.clock.as_ref().is_some_and(|clock| clock.stamp == *stamp && clock.since.is_some()) => match mood.clock.as_ref().map(|clock| clock.what) {
                Some(What::Next) => return self.act(mood, &Deed::Leave, poke),
                _ => self.again(mood, &mut done),
            },
            Deed::Tried(stamp) if mood.trying == Some(*stamp) => {
                mood.trying = None;
                self.begin(mood, &mut done, now);
            }
            Deed::Stop => {
                mood.stopped = true;
                mood.clock = None;
            }
            Deed::Leave => {
                mood.stopped = true;
                mood.clock = None;
                done.asks.extend(self.next.iter().cloned().map(Ask::Go));
            }
            Deed::Ended => done.calls.extend(self.onend.iter().cloned()),
            Deed::Rate(value) => {
                mood.rated = Some(*value);
                done.calls.extend(self.onrate.iter().map(|tell| wrap(tell, *value)));
            }
            Deed::Print => done.asks.push(Ask::Print),
            Deed::Save => done.asks.extend(self.save.iter().cloned().map(|(name, text)| Ask::Save(name, text))),
            Deed::Share => done.asks.extend(self.share.iter().cloned().map(|(title, url)| Ask::Share(title, url))),
            _ => {}
        }
        done
    }
}

fn held(holds: u8, what: What) -> bool {
    match what {
        What::Next => holds != 0,
        What::Retry => holds & HIDDEN != 0,
    }
}
