use crate::kit::sect::{Bell, Run};

pub const POINTER: u8 = 1;
pub const FOCUS: u8 = 2;
pub const HIDDEN: u8 = 4;
pub const BUSY: u8 = 8;
const LEAVE: u32 = 220;
const HUSH: u32 = 2_000;
const BACK: f64 = 2_800.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>),
    Opened(bool),
    Net(bool),
    Hold(u8, bool),
    Close,
    Main,
    Second,
    Undo,
    Snooze,
    Due(u32),
    Ended,
    Type,
    Key,
    Choose,
    Copy(&'static str),
    Copied(&'static str, bool),
    Hush(u32),
    Turn(i32),
    List,
    Drop(String),
    DropAll,
    Pick(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Poke {
    pub now: f64,
    pub value: String,
    pub key: String,
    pub checked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Close,
    Undo,
    Retry,
    Wake,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clock {
    pub what: What,
    pub all: f64,
    pub spent: f64,
    pub from: f64,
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
    pub gone: bool,
    pub undoing: bool,
    pub holds: u8,
    pub clock: Option<Clock>,
    pub stamps: u32,
    pub typed: String,
    pub refused: u32,
    pub said: Option<(&'static str, bool, u32)>,
    pub tries: u32,
    pub chosen: bool,
    pub net: Option<bool>,
    pub at: usize,
    pub dropped: Vec<String>,
    pub list: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Focus(String),
    Copy(&'static str, String),
    Keep(String, String),
    Forget(String),
}

#[derive(Default)]
pub struct Done {
    pub calls: Vec<Run>,
    pub after: Vec<(u32, Run)>,
    pub later: Vec<(u32, Deed)>,
    pub asks: Vec<Ask>,
}

#[derive(Clone, Default)]
pub struct Kit {
    pub time: Option<f64>,
    pub undo: Option<f64>,
    pub snooze: Option<f64>,
    pub retry: Option<f64>,
    pub tries: Option<u32>,
    pub remember: Option<String>,
    pub choice: bool,
    pub confirm: Option<String>,
    pub focus: Option<String>,
    pub offline: bool,
    pub ids: Vec<String>,
    pub copies: Vec<(&'static str, String)>,
    pub mark: Option<String>,
    pub open: Option<(bool, Run)>,
    pub main_leads: bool,
    pub onclose: Option<Run>,
    pub onaction: Option<Run>,
    pub onsecond: Option<Run>,
    pub onundo: Option<Run>,
    pub onretry: Option<Run>,
    pub onend: Option<Run>,
    pub onpick: Option<Bell<String>>,
    pub ondrop: Option<Bell<String>>,
    pub runs: Vec<(String, Run)>,
}

fn alike(one: &str, two: &str) -> bool {
    one.trim() == two.trim()
}

impl Kit {
    pub fn known(&self, mood: &Mood) -> bool {
        self.remember.is_none() || mood.live
    }

    pub fn shown(&self, mood: &Mood) -> bool {
        let there = self.open.as_ref().map_or(true, |(open, _)| *open);
        let cut = !self.offline || mood.net.is_some();
        self.known(mood) && there && cut && !mood.gone
    }

    pub fn alive<'a>(&'a self, mood: &'a Mood) -> impl Iterator<Item = &'a String> + 'a {
        self.ids.iter().filter(|id| !mood.dropped.contains(id))
    }

    pub fn sure(&self, mood: &Mood) -> bool {
        self.confirm.as_deref().map_or(true, |word| alike(word, &mood.typed))
    }

    pub fn wait(&self, tries: u32) -> Option<f64> {
        let first = self.retry?;
        self.tries.map_or(true, |most| tries < most).then(|| (first * 2f64.powi(tries.min(16) as i32)).min(first.max(120_000.0)))
    }

    fn start(&self, mood: &mut Mood, done: &mut Done, what: What, all: f64, now: f64) {
        mood.stamps = mood.stamps.wrapping_add(1);
        let held = self.held(mood.holds, what);
        mood.clock = Some(Clock { what, all, spent: 0.0, from: 0.0, since: (!held).then_some(now), stamp: mood.stamps });
        if !held {
            done.later.push((all as u32, Deed::Due(mood.stamps)));
        }
    }

    fn held(&self, holds: u8, what: What) -> bool {
        match what {
            What::Close | What::Undo => holds & (POINTER | FOCUS | HIDDEN) != 0,
            What::Retry => holds & BUSY != 0,
            What::Wake => false,
        }
    }

    fn begin(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        mood.clock = None;
        if !self.shown(mood) {
            return;
        }
        if let Some(all) = self.wait(mood.tries) {
            self.start(mood, done, What::Retry, all, now);
        } else if self.offline {
            if mood.net == Some(true) {
                self.start(mood, done, What::Close, BACK, now);
            }
        } else if let Some(all) = self.time {
            self.start(mood, done, What::Close, all, now);
        }
    }

    fn hold(&self, mood: &mut Mood, done: &mut Done, bit: u8, on: bool, now: f64) {
        let bits = if mood.undoing && bit == POINTER { POINTER | FOCUS } else { bit };
        mood.holds = if on { mood.holds | bit } else { mood.holds & !bits };
        let holds = mood.holds;
        let Some(clock) = &mut mood.clock else { return };
        let held = self.held(holds, clock.what);
        if held && clock.since.is_some() {
            clock.spent = clock.gone(now);
            clock.since = None;
        } else if !held && clock.since.is_none() {
            mood.stamps = mood.stamps.wrapping_add(1);
            clock.since = Some(now);
            clock.from = clock.spent;
            clock.stamp = mood.stamps;
            done.later.push(((clock.all - clock.spent).max(0.0) as u32, Deed::Due(clock.stamp)));
        }
    }

    fn close(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        match self.undo {
            Some(all) if !mood.undoing => {
                mood.undoing = true;
                self.start(mood, done, What::Undo, all, now);
            }
            _ => self.finish(mood, done),
        }
    }

    fn press(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        self.close(mood, done, now);
        if mood.undoing {
            self.look_at("undo", done);
        }
    }

    fn look_at(&self, part: &str, done: &mut Done) {
        done.asks.extend(self.mark.iter().map(|mark| Ask::Focus(format!("{mark}-{part}"))));
    }

    fn finish(&self, mood: &mut Mood, done: &mut Done) {
        mood.gone = true;
        mood.clock = None;
        if let Some(name) = self.remember.as_ref().filter(|_| !self.choice || mood.chosen) {
            done.asks.push(Ask::Keep(name.clone(), "closed".into()));
        }
        done.calls.extend(self.open.iter().map(|(_, shut)| shut.clone()));
        done.after.extend(self.onclose.iter().map(|tell| (LEAVE, tell.clone())));
        done.asks.extend(self.focus.iter().cloned().map(Ask::Focus));
    }

    fn sleep(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        let Some(all) = self.snooze else { return };
        mood.gone = true;
        if let Some(name) = &self.remember {
            done.asks.push(Ask::Keep(name.clone(), format!("later {:.0}", now + all)));
        }
        done.asks.extend(self.focus.iter().cloned().map(Ask::Focus));
        self.start(mood, done, What::Wake, all, now);
    }

    fn wake(&self, mood: &mut Mood, done: &mut Done, saved: Option<&str>, now: f64) {
        mood.live = true;
        let saved = saved.filter(|_| self.remember.is_some()).unwrap_or("");
        let later = saved.strip_prefix("later ").and_then(|at| at.parse::<f64>().ok());
        if saved == "closed" {
            mood.gone = true;
        } else if let Some(left) = later.map(|at| at - now).filter(|left| *left > 0.0) {
            mood.gone = true;
            self.start(mood, done, What::Wake, left.min(2_000_000_000.0), now);
        } else {
            self.begin(mood, done, now);
        }
    }

    fn due(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        let Some(clock) = mood.clock.clone() else { return };
        match clock.what {
            What::Close => self.close(mood, done, now),
            What::Undo => self.finish(mood, done),
            What::Retry => self.again(mood, done, now),
            What::Wake => {
                mood.gone = false;
                done.asks.extend(self.remember.iter().cloned().map(Ask::Forget));
                self.begin(mood, done, now);
            }
        }
    }

    fn again(&self, mood: &mut Mood, done: &mut Done, now: f64) {
        mood.tries += 1;
        done.calls.extend(self.onretry.iter().cloned());
        self.begin(mood, done, now);
    }

    fn drop_one(&self, mood: &mut Mood, done: &mut Done, id: &str) {
        if !mood.dropped.iter().any(|gone| gone == id) {
            mood.dropped.push(id.into());
        }
        if let Some(tell) = &self.ondrop {
            let (tell, id) = (tell.clone(), id.to_string());
            done.calls.push(std::rc::Rc::new(move || tell(id.clone())));
        }
        let left = self.alive(mood).count();
        if left == 0 {
            self.finish(mood, done);
        } else {
            mood.at = mood.at.min(left - 1);
        }
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        let now = poke.now;
        match deed {
            Deed::Wake(saved) => self.wake(mood, &mut done, saved.as_deref(), now),
            Deed::Opened(true) if mood.gone || mood.undoing => {
                *mood = Mood { live: mood.live, stamps: mood.stamps, holds: mood.holds & HIDDEN, net: mood.net, ..Mood::default() };
                self.begin(mood, &mut done, now);
            }
            Deed::Opened(true) if mood.clock.is_none() => self.begin(mood, &mut done, now),
            Deed::Opened(false) => {
                mood.gone = true;
                mood.clock = None;
            }
            Deed::Net(up) if self.offline => match (up, mood.net) {
                (false, _) => {
                    mood.net = Some(false);
                    mood.gone = false;
                    mood.undoing = false;
                    self.begin(mood, &mut done, now);
                }
                (true, Some(false)) => {
                    mood.net = Some(true);
                    self.begin(mood, &mut done, now);
                }
                _ => {}
            },
            Deed::Hold(bit, on) => self.hold(mood, &mut done, *bit, *on, now),
            Deed::Close => self.press(mood, &mut done, now),
            Deed::Main if !self.sure(mood) => mood.refused += 1,
            Deed::Main if self.onaction.is_some() => done.calls.extend(self.onaction.iter().cloned()),
            Deed::Main if self.retry.is_some() || self.onretry.is_some() => self.again(mood, &mut done, now),
            Deed::Main if self.main_leads => {}
            Deed::Main => self.press(mood, &mut done, now),
            Deed::Second if self.onsecond.is_some() => done.calls.extend(self.onsecond.iter().cloned()),
            Deed::Second => self.press(mood, &mut done, now),
            Deed::Undo => {
                mood.undoing = false;
                self.look_at("close", &mut done);
                done.calls.extend(self.onundo.iter().cloned());
                self.begin(mood, &mut done, now);
            }
            Deed::Snooze => self.sleep(mood, &mut done, now),
            Deed::Due(stamp) if mood.clock.as_ref().is_some_and(|clock| clock.stamp == *stamp && clock.since.is_some()) => self.due(mood, &mut done, now),
            Deed::Ended => done.calls.extend(self.onend.iter().cloned()),
            Deed::Type => mood.typed = poke.value.clone(),
            Deed::Key if poke.key == "Enter" => return self.act(mood, &Deed::Main, poke),
            Deed::Choose => mood.chosen = poke.checked,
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
            Deed::Turn(by) => {
                let count = self.alive(mood).count().max(1);
                mood.at = (mood.at as i64 + i64::from(*by)).rem_euclid(count as i64) as usize;
            }
            Deed::List => mood.list = !mood.list,
            Deed::Drop(id) => self.drop_one(mood, &mut done, id),
            Deed::DropAll => {
                let left: Vec<String> = self.alive(mood).cloned().collect();
                for id in left {
                    self.drop_one(mood, &mut done, &id);
                }
            }
            Deed::Pick(id) => {
                done.calls.extend(self.runs.iter().filter(|(name, _)| name == id).map(|(_, run)| run.clone()));
                if let Some(tell) = &self.onpick {
                    let (tell, id) = (tell.clone(), id.clone());
                    done.calls.push(std::rc::Rc::new(move || tell(id.clone())));
                }
            }
            _ => {}
        }
        done
    }
}
