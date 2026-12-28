use std::rc::Rc;

use super::{Kit, TabItem, TabPick};

const HOLD: u32 = 420;
const OPEN: u32 = 60;
const FAR: f64 = 48.0;
const STEP: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lane {
    Row,
    Side,
    Go,
    Fan,
    Hold(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Press(Lane, usize),
    Down(usize),
    Held(u32),
    Up(usize),
    Lost(bool),
    Menu(usize),
    Open(usize),
    Key(usize),
    Digit,
    Scroll,
    Recall(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub at: Option<usize>,
    pub away: bool,
    pub down: Option<usize>,
    pub armed: Option<usize>,
    pub stamp: u32,
    pub seen: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Tap {
    pub button: i32,
    pub command: bool,
    pub alt: bool,
    pub repeat: bool,
    pub key: String,
    pub code: String,
    pub y: f64,
}

#[derive(Default)]
pub struct Deeds {
    pub at: Option<usize>,
    pub keep: Option<String>,
    pub click: Vec<String>,
    pub focus: Option<String>,
    pub later: Vec<(u32, Deed)>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub buzz: bool,
    pub tone: Option<f64>,
    pub top: bool,
}

type Read = Box<dyn Fn(&[String]) -> Option<usize>>;
type Write = Box<dyn Fn(usize, &str)>;

pub struct Tie {
    pub read: Read,
    pub write: Write,
}

pub fn tie<T: TabPick + 'static>(read: impl Fn() -> T + 'static, write: impl Fn(T) + 'static) -> Tie {
    Tie { read: Box::new(move |ids| read().place(ids)), write: Box::new(move |at, id| write(T::pick(at, id))) }
}

impl Kit {
    pub fn find(&self, lane: Lane, at: usize) -> Option<&TabItem> {
        match lane {
            Lane::Row => self.items.get(at),
            Lane::Side => self.beside.as_ref(),
            Lane::Go => self.action.as_ref(),
            Lane::Fan => self.actions.get(at),
            Lane::Hold(of) => self.items.get(of).and_then(|item| item.hold.get(at)),
        }
    }

    pub fn lit(&self, mood: &Mood, now: Option<usize>, at: usize) -> Option<bool> {
        if self.tied {
            return Some(now == Some(at));
        }
        mood.at.or_else(|| self.items.iter().position(|item| item.active)).map(|on| on == at)
    }

    fn stops(&self) -> Vec<String> {
        let mut all: Vec<String> = (0..self.shown()).map(|at| self.tab_id(Lane::Row, at)).collect();
        if self.folds() {
            all.push(self.more_id());
        }
        all
    }

    fn panel(&self, lane: Lane, at: usize) -> Option<String> {
        match lane {
            Lane::Row => (at >= self.shown()).then(|| self.sheet_id()),
            Lane::Fan => Some(self.fan_id()),
            Lane::Hold(of) => Some(self.hold_id(of)),
            Lane::Side | Lane::Go => None,
        }
    }

    pub fn act(&self, mood: &mut Mood, now: Option<usize>, deed: &Deed, tap: &Tap) -> Deeds {
        let mut out = Deeds::default();
        match deed {
            Deed::Press(lane, at) => self.press(mood, now, (*lane, *at), tap, &mut out),
            Deed::Down(at) => {
                mood.stamp = mood.stamp.wrapping_add(1);
                mood.armed = None;
                mood.down = Some(*at);
                if tap.button == 0 {
                    out.later.push((HOLD, Deed::Held(mood.stamp)));
                }
            }
            Deed::Held(stamp) => {
                if *stamp == mood.stamp && mood.down.is_some() {
                    self.arm(mood, mood.down, &mut out);
                }
            }
            Deed::Up(at) => {
                mood.stamp = mood.stamp.wrapping_add(1);
                mood.down = None;
                if mood.armed == Some(*at) {
                    out.later.push((OPEN, Deed::Open(*at)));
                }
            }
            Deed::Lost(taken) => {
                if mood.down.take().is_some() {
                    mood.stamp = mood.stamp.wrapping_add(1);
                    match mood.armed {
                        Some(at) if *taken => out.later.push((OPEN, Deed::Open(at))),
                        _ => mood.armed = None,
                    }
                }
            }
            Deed::Menu(at) => {
                if mood.down == Some(*at) {
                    self.arm(mood, Some(*at), &mut out);
                } else if mood.armed.is_none() {
                    out.later.push((OPEN, Deed::Open(*at)));
                }
            }
            Deed::Open(at) => {
                mood.armed = None;
                out.click.push(format!("{}-open", self.hold_id(*at)));
            }
            Deed::Key(at) => out.focus = self.step(*at, &tap.key),
            Deed::Digit => {
                let digit = tap.code.strip_prefix("Digit").and_then(|digit| digit.parse::<usize>().ok()).filter(|_| tap.alt && !tap.command && !tap.repeat);
                if let Some(at) = digit.and_then(|digit| digit.checked_sub(1)).filter(|at| *at < self.shown() && !self.items[*at].silent()) {
                    out.click.push(self.tab_id(Lane::Row, at));
                }
            }
            Deed::Scroll => {
                let far = tap.y - mood.seen;
                if far.abs() >= STEP {
                    mood.away = far > 0.0 && tap.y > FAR;
                    mood.seen = tap.y.max(0.0);
                }
            }
            Deed::Recall(id) => {
                if let Some(at) = self.items.iter().position(|item| item.id == *id && item.href.is_none() && !item.silent()) {
                    self.choose(mood, at, &mut out);
                }
            }
        }
        out
    }

    fn arm(&self, mood: &mut Mood, at: Option<usize>, out: &mut Deeds) {
        if mood.armed != at {
            mood.armed = at;
            out.buzz = true;
        }
    }

    fn choose(&self, mood: &mut Mood, at: usize, out: &mut Deeds) {
        if self.tied {
            out.at = Some(at);
        } else {
            mood.at = Some(at);
        }
    }

    fn press(&self, mood: &mut Mood, now: Option<usize>, (lane, at): (Lane, usize), tap: &Tap, out: &mut Deeds) {
        let Some(item) = self.find(lane, at).filter(|item| !item.silent()) else { return };
        if lane == Lane::Row && mood.armed == Some(at) {
            return;
        }
        let link = item.href.is_some();
        if link && tap.command {
            return;
        }
        if lane == Lane::Row {
            if self.has("to_top") && !link && self.lit(mood, now, at) == Some(true) {
                out.top = true;
            }
            if self.tied || !link {
                self.choose(mood, at, out);
            } else {
                mood.at = None;
            }
            out.keep = self.remember.as_ref().filter(|_| !link).map(|_| item.id.clone());
        }
        if link {
            out.click.extend(self.panel(lane, at).map(|panel| format!("{panel}-shut")));
        }
        out.buzz = true;
        out.tone = Some(if lane == Lane::Row { 520.0 + 40.0 * at.min(8) as f64 } else { 760.0 });
        if let Some(run) = item.run.clone() {
            out.calls.push(Box::new(move || run()));
        }
        if let Some(tell) = self.onpick.as_ref().map(Rc::clone) {
            let id = item.id.clone();
            out.calls.push(Box::new(move || tell(id)));
        }
    }

    fn step(&self, at: usize, key: &str) -> Option<String> {
        let ahead = match key {
            "ArrowRight" => !self.mirrored(),
            "ArrowLeft" => self.mirrored(),
            _ => return None,
        };
        let stops = self.stops();
        let count = stops.len();
        stops.into_iter().nth((at + if ahead { 1 } else { count.saturating_sub(1) }) % count.max(1))
    }
}
