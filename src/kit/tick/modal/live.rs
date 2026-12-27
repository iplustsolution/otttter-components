use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use crate::kit::sect::{Bell, Run};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalEnd {
    Yes,
    No,
    Close,
    Outside,
    Escape,
    Swipe,
    Time,
    Done,
    Code,
}

impl ModalEnd {
    pub fn name(self) -> &'static str {
        match self {
            ModalEnd::Yes => "yes",
            ModalEnd::No => "no",
            ModalEnd::Close => "close",
            ModalEnd::Outside => "outside",
            ModalEnd::Escape => "escape",
            ModalEnd::Swipe => "swipe",
            ModalEnd::Time => "time",
            ModalEnd::Done => "done",
            ModalEnd::Code => "code",
        }
    }

    fn free(self) -> bool {
        matches!(self, ModalEnd::Yes | ModalEnd::Time | ModalEnd::Done | ModalEnd::Code)
    }

    fn light(self) -> bool {
        matches!(self, ModalEnd::Outside | ModalEnd::Escape | ModalEnd::Swipe)
    }
}

impl fmt::Display for ModalEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>, bool),
    Told(bool),
    Shown,
    Hidden,
    Nest(bool),
    Leave(ModalEnd),
    Return,
    Stay,
    Drop,
    Yes,
    Other,
    Home,
    Next,
    Back,
    Go(usize),
    Key,
    Turn(bool),
    Read,
    Hush,
    Grab,
    Move,
    Release,
    Finger(bool),
    Scroll,
    Rest,
    Tick(u32),
    Flip,
    Settle,
    Done(bool),
    Finished(u32),
}

#[derive(Clone, Debug, Default)]
pub struct Poke {
    pub now: f64,
    pub key: String,
    pub at: (f64, f64),
    pub buttons: i32,
    pub scroll: f64,
    pub checked: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub awake: bool,
    pub apple: bool,
    pub quiet: bool,
    pub open: bool,
    pub flip: bool,
    pub inner: bool,
    pub asks: Option<ModalEnd>,
    pub at: usize,
    pub shakes: u32,
    pub why: Option<String>,
    pub nudges: u32,
    pub read: bool,
    pub hush: bool,
    pub moved: (f64, f64),
    pub grip: Option<(f64, f64)>,
    pub round: u32,
    pub since: f64,
    pub left: Option<i64>,
    pub last: f64,
    pub hint: Option<ModalEnd>,
    pub keeps: bool,
}

pub struct Bound {
    pub on: bool,
    pub set: Rc<dyn Fn(bool)>,
}

pub struct Placed {
    pub at: usize,
    pub set: Rc<dyn Fn(usize)>,
}

#[derive(Clone, Default)]
pub struct Gate {
    pub ready: bool,
    pub why: Option<String>,
    pub focus: Option<String>,
}

#[derive(Default)]
pub struct Kit {
    pub id: String,
    pub bound: Option<Bound>,
    pub placed: Option<Placed>,
    pub gates: Vec<Gate>,
    pub guard: bool,
    pub guarded: bool,
    pub persistent: bool,
    pub works: bool,
    pub busy: bool,
    pub stays: bool,
    pub clicked: bool,
    pub read: bool,
    pub done: bool,
    pub expires: Option<f64>,
    pub remember: Option<String>,
    pub focus: String,
    pub back: Option<String>,
    pub scrolled: Rc<Cell<(f64, bool)>>,
    pub onopen: Option<Run>,
    pub onclose: Option<Bell<ModalEnd>>,
    pub onconfirm: Option<Run>,
    pub onother: Option<Run>,
    pub onback: Option<Run>,
    pub onexpire: Option<Run>,
    pub onstep: Option<Bell<usize>>,
}

#[derive(Default)]
pub struct Out {
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Deed)>,
    pub focus: Option<String>,
    pub see: Option<String>,
    pub keep: Option<(String, String)>,
    pub sure: bool,
}

impl Out {
    fn run(&mut self, run: &Option<Run>) {
        if let Some(run) = run.clone() {
            self.calls.push(Box::new(move || run()));
        }
    }
}

const TWICE: f64 = 450.0;
const SWEPT: f64 = 48.0;

impl Kit {
    pub fn manual(&self) -> bool {
        self.guard || self.persistent || self.works
    }

    pub fn at(&self, mood: &Mood) -> usize {
        self.placed.as_ref().map_or(mood.at, |placed| placed.at).min(self.gates.len().saturating_sub(1))
    }

    pub fn shown(&self, mood: &Mood) -> bool {
        self.bound.as_ref().map_or(mood.open, |bound| bound.on)
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Out {
        let mut out = Out::default();
        match deed {
            Deed::Wake(kept, apple) => {
                mood.awake = true;
                mood.apple = *apple;
                mood.quiet = kept.is_some();
                if self.shown(mood) {
                    self.told(mood, true, poke, &mut out);
                }
            }
            Deed::Told(on) => if mood.awake && *on != mood.open {
                self.told(mood, *on, poke, &mut out);
            },
            Deed::Shown => if self.bound.is_none() {
                if mood.open {
                    self.closed(mood, ModalEnd::Outside, &mut out);
                }
                self.opened(mood, poke, &mut out);
            },
            Deed::Hidden => if self.bound.is_none() && mood.open && !mood.flip {
                let end = mood.hint.take().unwrap_or(ModalEnd::Outside);
                self.closed(mood, end, &mut out);
            },
            Deed::Nest(on) => mood.inner = *on,
            Deed::Leave(end) => self.leave(mood, *end, &mut out),
            Deed::Return => out.focus = self.back.clone(),
            Deed::Stay => {
                mood.asks = None;
                out.focus = Some(self.focus.clone());
            }
            Deed::Drop => if let Some(end) = mood.asks {
                self.close(mood, end, &mut out);
            },
            Deed::Yes => self.yes(mood, poke, &mut out),
            Deed::Other => if !self.busy {
                out.run(&self.onother);
                self.close(mood, ModalEnd::No, &mut out);
            },
            Deed::Home => out.run(&self.onback),
            Deed::Next => self.next(mood, poke, &mut out),
            Deed::Back => if let Some(to) = self.at(mood).checked_sub(1) {
                self.go(mood, to, &mut out);
            },
            Deed::Go(to) => {
                let now = self.at(mood);
                if *to < now || (now..*to).all(|at| self.gates.get(at).map_or(true, |gate| gate.ready)) {
                    self.go(mood, *to, &mut out);
                } else {
                    self.refuse(mood, now, &mut out);
                }
            }
            Deed::Key => if poke.key == "Escape" && !mood.inner && mood.open {
                if mood.asks.is_some() {
                    mood.asks = None;
                    out.focus = Some(self.focus.clone());
                } else if self.bound.is_some() || self.manual() {
                    self.leave(mood, ModalEnd::Escape, &mut out);
                } else {
                    mood.hint = Some(ModalEnd::Escape);
                }
            },
            Deed::Turn(last) => out.focus = Some(if *last { self.id.clone() } else { format!("{}-end", self.id) }),
            Deed::Read => mood.read = true,
            Deed::Hush => mood.hush = poke.checked,
            Deed::Grab => mood.grip = Some((poke.at.0 - mood.moved.0, poke.at.1 - mood.moved.1)),
            Deed::Move => match mood.grip {
                Some(_) if poke.buttons == 0 => mood.grip = None,
                Some((x, y)) => mood.moved = (poke.at.0 - x, poke.at.1 - y),
                None => {}
            },
            Deed::Release => mood.grip = None,
            Deed::Finger(down) => {
                self.scrolled.set((self.scrolled.get().0, *down));
                if !down {
                    out.later.push((180, Deed::Rest));
                }
            }
            Deed::Scroll => {
                self.scrolled.set((poke.scroll, self.scrolled.get().1));
                if poke.scroll < -SWEPT {
                    out.later.push((180, Deed::Rest));
                }
            }
            Deed::Rest => {
                let (top, down) = self.scrolled.get();
                if top < -SWEPT && !down && mood.open && mood.asks.is_none() {
                    self.scrolled.set((0.0, false));
                    self.leave(mood, ModalEnd::Swipe, &mut out);
                }
            }
            Deed::Tick(round) => if mood.open && mood.round == *round {
                self.tick(mood, poke, &mut out);
            },
            Deed::Flip => mood.flip = false,
            Deed::Settle => if !mood.open {
                mood.moved = (0.0, 0.0);
                mood.why = None;
                mood.asks = None;
                if mood.keeps {
                    return out;
                }
                mood.at = 0;
                if self.placed.as_ref().is_some_and(|placed| placed.at > 0) {
                    self.place(0, &mut out);
                }
            },
            Deed::Done(on) => if *on && self.shown(mood) {
                out.later.push((1400, Deed::Finished(mood.round)));
            },
            Deed::Finished(round) => if self.done && mood.round == *round && self.shown(mood) {
                self.close(mood, ModalEnd::Done, &mut out);
            },
        }
        out
    }

    fn told(&self, mood: &mut Mood, on: bool, poke: &Poke, out: &mut Out) {
        if !on {
            self.closed(mood, ModalEnd::Code, out);
        } else if mood.quiet {
            mood.open = false;
            self.set(false, out);
        } else {
            self.opened(mood, poke, out);
            out.focus = Some(self.focus.clone());
        }
    }

    fn set(&self, on: bool, out: &mut Out) {
        if let Some(bound) = &self.bound {
            let set = Rc::clone(&bound.set);
            out.calls.push(Box::new(move || set(on)));
        }
    }

    fn opened(&self, mood: &mut Mood, poke: &Poke, out: &mut Out) {
        mood.open = true;
        if !mood.keeps {
            mood.at = 0;
        }
        mood.keeps = false;
        mood.round = mood.round.wrapping_add(1);
        mood.since = poke.now;
        mood.hint = None;
        mood.asks = None;
        mood.read = false;
        mood.inner = false;
        mood.last = 0.0;
        self.scrolled.set((0.0, false));
        mood.left = self.expires.map(|all| all.ceil() as i64);
        if self.expires.is_some() {
            out.later.push((250, Deed::Tick(mood.round)));
        }
        if self.done {
            out.later.push((1400, Deed::Finished(mood.round)));
        }
        out.run(&self.onopen);
    }

    fn closed(&self, mood: &mut Mood, end: ModalEnd, out: &mut Out) {
        mood.open = false;
        mood.grip = None;
        mood.left = None;
        if let Some(name) = self.remember.as_ref().filter(|_| mood.hush) {
            mood.quiet = true;
            out.keep = Some((name.clone(), "1".into()));
        }
        if self.bound.is_some() {
            out.focus = self.back.clone();
        }
        mood.keeps = !(end.free() || self.gates.is_empty() || mood.asks.is_some());
        out.later.push((320, Deed::Settle));
        if let Some(told) = self.onclose.clone() {
            out.calls.push(Box::new(move || told(end)));
        }
    }

    fn close(&self, mood: &mut Mood, end: ModalEnd, out: &mut Out) {
        if !self.shown(mood) {
            return;
        }
        if self.bound.is_some() {
            self.set(false, out);
        } else {
            mood.flip = true;
            out.later.push((60, Deed::Flip));
        }
        out.focus = self.back.clone();
        self.closed(mood, end, out);
    }

    fn leave(&self, mood: &mut Mood, end: ModalEnd, out: &mut Out) {
        let held = self.busy || self.done || (self.persistent && end.light());
        if held && !end.free() {
            mood.nudges = mood.nudges.wrapping_add(1);
        } else if self.guarded && !end.free() {
            mood.asks = Some(end);
            out.focus = Some(format!("{}-stay", self.id));
        } else {
            self.close(mood, end, out);
        }
    }

    fn yes(&self, mood: &mut Mood, poke: &Poke, out: &mut Out) {
        let twice = poke.now > 0.0 && mood.last > 0.0 && poke.now - mood.last < TWICE;
        if self.busy || self.done || twice || (self.read && !mood.read) {
            return;
        }
        let last = self.gates.len().saturating_sub(1);
        if self.at(mood) < last {
            return self.next(mood, poke, out);
        }
        if self.gates.get(last).is_some_and(|gate| !gate.ready) {
            return self.refuse(mood, last, out);
        }
        mood.last = poke.now;
        mood.why = None;
        out.sure = true;
        out.run(&self.onconfirm);
        if !self.stays && !(self.bound.is_some() && self.clicked) {
            self.close(mood, ModalEnd::Yes, out);
        }
    }

    fn next(&self, mood: &mut Mood, poke: &Poke, out: &mut Out) {
        let at = self.at(mood);
        if poke.now > 0.0 && mood.last > 0.0 && poke.now - mood.last < TWICE / 2.0 {
            return;
        }
        mood.last = poke.now;
        if self.gates.get(at).map_or(true, |gate| gate.ready) {
            self.go(mood, at + 1, out);
        } else {
            self.refuse(mood, at, out);
        }
    }

    fn refuse(&self, mood: &mut Mood, at: usize, out: &mut Out) {
        mood.shakes = mood.shakes.wrapping_add(1);
        let gate = self.gates.get(at);
        mood.why = gate.and_then(|gate| gate.why.clone());
        out.focus = gate.and_then(|gate| gate.focus.clone());
    }

    fn place(&self, to: usize, out: &mut Out) {
        if let Some(placed) = &self.placed {
            let set = Rc::clone(&placed.set);
            out.calls.push(Box::new(move || set(to)));
        }
    }

    fn go(&self, mood: &mut Mood, to: usize, out: &mut Out) {
        let now = self.at(mood);
        let to = to.min(self.gates.len().saturating_sub(1));
        if to == now {
            return;
        }
        mood.at = to;
        mood.why = None;
        self.place(to, out);
        out.see = Some(format!("{}-top", self.id));
        out.focus = Some(format!("{}-step-{to}", self.id));
        if let Some(told) = self.onstep.clone() {
            out.calls.push(Box::new(move || told(to)));
        }
    }

    fn tick(&self, mood: &mut Mood, poke: &Poke, out: &mut Out) {
        let Some(all) = self.expires else { return };
        let left = (all - (poke.now - mood.since) / 1000.0).ceil().max(0.0) as i64;
        mood.left = Some(left);
        if left > 0 {
            out.later.push((250, Deed::Tick(mood.round)));
        } else {
            out.run(&self.onexpire);
            self.close(mood, ModalEnd::Time, out);
        }
    }
}
