use std::rc::Rc;

use super::words::{say, FoldWord};
use super::{clean, marked, number, FoldPick, SURFACE_HEAD};
use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::menu::plan::{fits, fold};
use crate::kit::sect::Bell;

const QUESTION: &str = "https://schema.org/Question";
const ANSWER: &str = "https://schema.org/Answer";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pane {
    pub key: String,
    pub id: Option<String>,
    pub title: String,
    pub text: String,
    pub parent: Option<usize>,
    pub open: bool,
    pub off: bool,
    pub bound: bool,
    pub hue: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>, String),
    Seen(String, bool),
    All,
    Type,
    Key,
    Clear,
    Done(String),
    Vote(String, bool),
    More,
    Step(String),
}

#[derive(Clone, Debug, Default)]
pub struct Poke {
    pub value: String,
    pub key: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub open: Option<Vec<String>>,
    pub before: Option<Vec<String>>,
    pub asked: String,
    pub done: Vec<String>,
    pub votes: Vec<(String, bool)>,
    pub more: bool,
}

#[derive(Default)]
pub struct Outcome {
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub flips: Vec<(usize, bool)>,
    pub focus: Option<String>,
    pub bring: Option<String>,
    pub keep: Option<String>,
}

type Reads = Rc<dyn Fn(&[String]) -> Vec<String>>;
type Writes = Rc<dyn Fn(Vec<String>, &[String])>;

#[derive(Clone)]
pub struct Tied {
    pub read: Reads,
    pub write: Writes,
}

pub fn tied<T: FoldPick>(read: impl Fn() -> T + 'static, write: impl Fn(T) + 'static) -> Tied {
    Tied { read: Rc::new(move |all| read().keys(all)), write: Rc::new(move |keys, all| write(T::made(keys, all))) }
}

type Changes = Vec<(&'static str, Option<String>)>;

#[derive(Default)]
pub struct Suit {
    pub key: String,
    pub open: bool,
    pub root: Changes,
    pub head: Changes,
    pub title: Changes,
    pub body: Changes,
    pub inner: Changes,
    pub anchor: Option<(String, String)>,
    pub mark: Option<(&'static str, &'static str)>,
    pub asked: String,
    pub hears: bool,
    pub steps: bool,
    pub said: Option<&'static str>,
}

#[derive(Default)]
pub struct Kit {
    pub uid: String,
    pub panes: Vec<Pane>,
    pub live: bool,
    pub single: bool,
    pub anchors: bool,
    pub schema: bool,
    pub checklist: bool,
    pub helpful: bool,
    pub arrows: bool,
    pub stage: bool,
    pub level: Option<usize>,
    pub numbers: Option<String>,
    pub cards: Option<&'static str>,
    pub mark: Option<String>,
    pub show: Option<usize>,
    pub lang: Option<String>,
    pub remember: Option<String>,
    pub tied: Option<Tied>,
    pub ticked: Option<Tied>,
    pub change: Option<Listed>,
    pub onopen: Option<Tell>,
    pub ondone: Option<Listed>,
    pub onvote: Option<Bell<(String, bool)>>,
}

impl Kit {
    pub fn settle(mut self, first: Option<usize>) -> Kit {
        for at in 0..self.panes.len() {
            let key = clean(&self.panes[at].key);
            let mut own = key.clone();
            let mut turn = 2;
            while self.panes[..at].iter().any(|pane| pane.key == own) {
                own = format!("{key}-{turn}");
                turn += 1;
            }
            self.panes[at].key = own;
        }
        let top: Vec<usize> = (0..self.panes.len()).filter(|at| self.panes[*at].parent.is_none()).collect();
        let first = first.or_else(|| (self.stage && !self.panes.iter().any(|pane| pane.open)).then_some(0));
        if let Some(pane) = first.and_then(|first| top.get(first)).and_then(|at| self.panes.get_mut(*at)).filter(|pane| !pane.bound) {
            pane.open = true;
        }
        self
    }

    pub fn keys(&self) -> Vec<String> {
        self.panes.iter().map(|pane| pane.key.clone()).collect()
    }

    fn at(&self, key: &str) -> Option<usize> {
        self.panes.iter().position(|pane| pane.key == key)
    }

    fn above(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.panes[at].parent, |up| self.panes[*up].parent)
    }

    fn alone(&self, on: &mut [bool]) {
        if self.single {
            for at in 0..on.len() {
                on[at] = on[at] && !(0..at).any(|one| on[one] && self.panes[one].parent == self.panes[at].parent);
            }
        }
    }

    pub fn opened(&self, mood: &Mood) -> Vec<bool> {
        let asked = match &self.tied {
            Some(tied) => Some((tied.read)(&self.keys())),
            None => mood.open.clone(),
        };
        let mut on: Vec<bool> = self
            .panes
            .iter()
            .map(|pane| match &asked {
                _ if pane.off => false,
                Some(keys) if !pane.bound => keys.contains(&pane.key),
                _ => pane.open,
            })
            .collect();
        self.alone(&mut on);
        on
    }

    pub fn finished(&self, mood: &Mood) -> Vec<bool> {
        let done = self.ticked.as_ref().map_or_else(|| mood.done.clone(), |ticked| (ticked.read)(&self.keys()));
        self.panes.iter().map(|pane| done.contains(&pane.key)).collect()
    }

    pub fn steps(&self) -> Vec<usize> {
        (0..self.panes.len()).filter(|at| self.panes[*at].parent.is_none() && !self.panes[*at].off).collect()
    }

    pub fn tally(&self, mood: &Mood) -> (usize, usize) {
        let (done, steps) = (self.finished(mood), self.steps());
        (steps.iter().filter(|at| done[**at]).count(), steps.len())
    }

    pub fn shown(&self, mood: &Mood) -> Vec<bool> {
        let asked = mood.asked.trim();
        let hit = |at: usize| {
            let pane = &self.panes[at];
            fits(&format!("{} {}", pane.title, pane.text), asked)
        };
        let mut row = 0;
        (0..self.panes.len())
            .map(|at| {
                row += usize::from(self.panes[at].parent.is_none());
                if !asked.is_empty() {
                    return hit(at) || self.above(at).any(|up| fits(&self.panes[up].title, asked));
                }
                mood.more || self.show.map_or(true, |show| self.panes[at].parent.is_some() || row <= show)
            })
            .collect()
    }

    pub fn hiding(&self, mood: &Mood) -> bool {
        mood.asked.trim().is_empty() && self.shown(mood).contains(&false)
    }

    pub fn found(&self, mood: &Mood) -> usize {
        self.shown(mood).iter().zip(&self.panes).filter(|(shown, pane)| **shown && pane.parent.is_none()).count()
    }

    fn reach(&self, mood: &Mood) -> Vec<usize> {
        let shown = self.shown(mood);
        (0..self.panes.len()).filter(|at| shown[*at] && !self.panes[*at].off).collect()
    }

    pub fn all_open(&self, mood: &Mood) -> bool {
        let (on, reach) = (self.opened(mood), self.reach(mood));
        !reach.is_empty() && reach.iter().all(|at| on[*at])
    }

    pub fn head_id(&self, at: usize) -> String {
        format!("{}-s{at}", self.uid)
    }

    fn picked(&self, on: &[bool]) -> Vec<String> {
        self.panes.iter().zip(on).filter(|(_, on)| **on).map(|(pane, _)| pane.key.clone()).collect()
    }

    fn turn(&self, mood: &mut Mood, was: &[bool], next: &[bool], tell: bool, out: &mut Outcome) {
        if was == next {
            return;
        }
        let keys = self.picked(next);
        out.flips.extend((0..next.len()).filter(|at| self.panes[*at].bound && was[*at] != next[*at]).map(|at| (at, next[at])));
        match self.tied.clone() {
            Some(tied) => {
                let (keys, all) = (keys.clone(), self.keys());
                out.calls.push(Box::new(move || (tied.write)(keys, &all)));
            }
            None => mood.open = Some(keys.clone()),
        }
        if !tell {
            return;
        }
        if let Some(change) = self.change.clone() {
            out.calls.push(Box::new(move || change(keys)));
        }
        if let Some(onopen) = self.onopen.clone() {
            let fresh: Vec<String> = (0..next.len()).filter(|at| next[*at] && !was[*at]).map(|at| self.panes[at].key.clone()).collect();
            out.calls.push(Box::new(move || fresh.into_iter().for_each(|key| onopen(key))));
        }
    }

    fn save(&self, mood: &Mood, on: &[bool], done: &[bool]) -> Option<String> {
        self.remember.as_ref()?;
        let open = mood.before.clone().unwrap_or_else(|| self.picked(on));
        Some(format!("{}\n{}", open.join(" "), self.picked(done).join(" ")))
    }

    fn tick(&self, mood: &mut Mood, done: &[bool], tell: bool, out: &mut Outcome) {
        let keys = self.picked(done);
        match self.ticked.clone() {
            Some(ticked) => {
                let (keys, all) = (keys.clone(), self.keys());
                out.calls.push(Box::new(move || (ticked.write)(keys, &all)));
            }
            None => mood.done = keys.clone(),
        }
        if let Some(ondone) = self.ondone.clone().filter(|_| tell) {
            out.calls.push(Box::new(move || ondone(keys)));
        }
    }

    fn wake(&self, mood: &mut Mood, saved: Option<&str>, hash: &str, out: &mut Outcome) {
        let was = self.opened(mood);
        let mut next = was.clone();
        if let Some((open, done)) = saved.and_then(|text| text.split_once('\n')) {
            let held = |line: &str, pane: &Pane| line.split(' ').any(|key| key == pane.key);
            next = self.panes.iter().enumerate().map(|(at, pane)| if pane.bound { was[at] } else { held(open, pane) && !pane.off }).collect();
            let ticks: Vec<bool> = self.panes.iter().map(|pane| held(done, pane)).collect();
            if ticks != self.finished(mood) {
                self.tick(mood, &ticks, false, out);
            }
        }
        let wanted = hash.trim_start_matches('#');
        let aim = if self.anchors && !wanted.is_empty() { self.panes.iter().position(|pane| self.address(pane) == wanted && !pane.off) } else { None };
        if let Some(at) = aim {
            for one in self.above(at).chain([at]).collect::<Vec<_>>() {
                self.raise(&mut next, one);
            }
            mood.more = true;
            out.bring = Some(wanted.to_string());
        }
        self.alone(&mut next);
        self.turn(mood, &was, &next, false, out);
    }

    fn raise(&self, on: &mut [bool], at: usize) {
        if self.single {
            for (one, open) in on.iter_mut().enumerate() {
                *open = *open && self.panes[one].parent != self.panes[at].parent;
            }
        }
        on[at] = true;
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Outcome {
        let mut out = Outcome::default();
        let was = self.opened(mood);
        let mut next = was.clone();
        let mut ticks = self.finished(mood);
        match deed {
            Deed::Wake(saved, hash) => {
                self.wake(mood, saved.as_deref(), hash, &mut out);
                return out;
            }
            Deed::Seen(key, open) => {
                let Some(at) = self.at(key).filter(|at| was[*at] != *open) else { return out };
                if *open {
                    self.raise(&mut next, at);
                } else {
                    next[at] = false;
                }
                self.turn(mood, &was, &next, true, &mut out);
            }
            Deed::All => {
                let open = !self.all_open(mood);
                for at in self.reach(mood) {
                    next[at] = open;
                }
                self.alone(&mut next);
                self.turn(mood, &was, &next, true, &mut out);
            }
            Deed::Type => {
                let held = mood.before.take();
                let asked = poke.value.trim().to_string();
                let before = held.unwrap_or_else(|| self.picked(&was));
                mood.asked = poke.value.clone();
                if asked.is_empty() {
                    next = self.panes.iter().enumerate().map(|(at, pane)| if pane.bound { was[at] } else { before.contains(&pane.key) }).collect();
                } else {
                    mood.before = Some(before);
                    let shown = self.shown(mood);
                    next = self.panes.iter().enumerate().map(|(at, pane)| shown[at] && !pane.off && fits(&format!("{} {}", pane.title, pane.text), &asked) && !fits(&pane.title, &asked)).collect();
                    self.alone(&mut next);
                }
                self.turn(mood, &was, &next, false, &mut out);
                return out;
            }
            Deed::Key => return if poke.key == "Escape" && !mood.asked.is_empty() { self.act(mood, &Deed::Clear, poke) } else { out },
            Deed::Clear => {
                out = self.act(mood, &Deed::Type, &Poke::default());
                out.focus = Some(format!("{}-find", self.uid));
                return out;
            }
            Deed::Done(key) => {
                let Some(at) = self.at(key) else { return out };
                ticks[at] = !ticks[at];
                self.tick(mood, &ticks, true, &mut out);
                if ticks[at] {
                    next[at] = false;
                    let steps = self.steps();
                    let place = steps.iter().position(|one| *one == at).unwrap_or(0);
                    let after = steps.iter().skip(place + 1).chain(steps.iter().take(place)).copied().find(|one| !ticks[*one]);
                    if let Some(after) = after {
                        self.raise(&mut next, after);
                    }
                    out.focus = Some(self.head_id(after.unwrap_or(at)));
                    self.turn(mood, &was, &next, true, &mut out);
                }
            }
            Deed::Vote(key, up) => {
                if mood.votes.contains(&(key.clone(), *up)) {
                    return out;
                }
                mood.votes.retain(|(voted, _)| voted != key);
                mood.votes.push((key.clone(), *up));
                if let Some(onvote) = self.onvote.clone() {
                    let vote = (key.clone(), *up);
                    out.calls.push(Box::new(move || onvote(vote)));
                }
                return out;
            }
            Deed::More => {
                let shown = self.shown(mood);
                mood.more = true;
                out.focus = shown.iter().position(|shown| !shown).map(|at| self.head_id(at));
                return out;
            }
            Deed::Step(key) => {
                let reach: Vec<usize> = self.reach(mood).into_iter().filter(|at| self.above(*at).all(|up| was[up])).collect();
                let Some(place) = self.at(key).and_then(|at| reach.iter().position(|one| *one == at)) else { return out };
                let last = reach.len() - 1;
                let to = match poke.key.as_str() {
                    "ArrowDown" => (place + 1) % reach.len(),
                    "ArrowUp" => (place + last) % reach.len(),
                    "Home" => 0,
                    "End" => last,
                    _ => return out,
                };
                out.focus = Some(self.head_id(reach[to]));
                return out;
            }
        }
        out.keep = self.save(mood, &next, &ticks);
        out
    }

    pub fn address(&self, pane: &Pane) -> String {
        pane.id.clone().unwrap_or_else(|| pane.key.clone())
    }

    fn place(&self, at: usize) -> Vec<usize> {
        let mut path: Vec<usize> = std::iter::once(at).chain(self.above(at)).map(|one| (0..=one).filter(|other| self.panes[*other].parent == self.panes[one].parent).count()).collect();
        path.reverse();
        path
    }

    pub fn suit(&self, at: usize, mood: &Mood, on: &[bool], shown: &[bool], done: &[bool]) -> Suit {
        let pane = &self.panes[at];
        let top = pane.parent.is_none();
        let some = |text: &str| Some(text.to_string());
        let mut suit = Suit { key: pane.key.clone(), open: on[at], hears: self.live && !pane.bound && !pane.off, steps: self.arrows && !pane.off, asked: mood.asked.trim().to_string(), ..Suit::default() };
        suit.root.push(("data-ac-f", Some(pane.key.clone())));
        if let Some(look) = self.cards.filter(|_| top) {
            suit.root.push(("data-ac-look", some(look)));
        }
        if self.single && !pane.bound {
            suit.root.push(("name", Some(format!("{}-g{}", self.uid, pane.parent.map_or(0, |parent| parent + 1)))));
        }
        if !shown[at] {
            suit.root.extend([("hidden", some("")), ("inert", some(""))]);
        }
        if self.schema && top {
            suit.root.extend([("itemscope", some("")), ("itemprop", some("mainEntity")), ("itemtype", some(QUESTION))]);
            suit.title.push(("itemprop", some("name")));
            suit.body.extend([("itemscope", some("")), ("itemprop", some("acceptedAnswer")), ("itemtype", some(ANSWER))]);
            suit.inner.push(("itemprop", some("text")));
        }
        if let Some(level) = self.level {
            suit.title.extend([("role", some("heading")), ("aria-level", Some((level + self.above(at).count()).min(6).to_string()))]);
        }
        if let Some(style) = &self.numbers {
            suit.head.push((SURFACE_HEAD, Some(number(style, &self.place(at)))));
        }
        if self.live {
            suit.head.push(("id", Some(self.head_id(at))));
        }
        if self.checklist && top && done[at] {
            suit.root.push(("data-ac-done", some("")));
            suit.said = Some(say(self.lang.as_deref(), FoldWord::Done));
        }
        if self.anchors {
            suit.root.push(("id", None));
            suit.anchor = Some((self.address(pane), say(self.lang.as_deref(), FoldWord::Link).to_string()));
        }
        suit.mark = self.mark.as_deref().map(marked);
        suit
    }
}

pub fn cuts(text: &str, asked: &str) -> Vec<(String, bool)> {
    let letters: Vec<char> = text.chars().collect();
    let plain: Vec<(usize, char)> = letters.iter().enumerate().flat_map(|(at, letter)| fold(&letter.to_string()).chars().map(move |one| (at, one)).collect::<Vec<_>>()).collect();
    let mut lit = vec![false; letters.len()];
    for word in fold(asked).split_whitespace() {
        let word: Vec<char> = word.chars().collect();
        for window in plain.windows(word.len()).filter(|window| window.iter().map(|(_, one)| one).eq(word.iter())) {
            for (at, _) in window {
                lit[*at] = true;
            }
        }
    }
    let mut out: Vec<(String, bool)> = Vec::new();
    for (letter, lit) in letters.into_iter().zip(lit) {
        match out.last_mut() {
            Some((piece, last)) if *last == lit => piece.push(letter),
            _ => out.push((letter.to_string(), lit)),
        }
    }
    out
}
