use std::cell::RefCell;

use super::board::{learn, pack, unpack, Board, Use, What};
use super::chord::{Chord, Tap};
use super::item::{CmdField, CmdRow, CmdRun};
use super::seek::rank;
use super::seek::{Entry, Query, Words};
use super::words::Word;
use super::Kit;

const QUIET: u32 = 200;
const TELL: u32 = 650;
const FREE: u32 = 350;
const ARM: u32 = 550;
const CALM: u32 = 4000;
const LEAVE: u32 = 140;
const FAR: f64 = 160.0;
const PAGE: usize = 8;
const ALONE: f64 = 40.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(bool, String, Option<String>),
    Follow(bool),
    Toggled,
    Rang,
    Unsure(u32),
    Typed,
    Compose(bool),
    Composed,
    Blinked,
    Key,
    Caret,
    Over(usize),
    Pick(usize),
    Check(usize),
    Quiet(u32),
    Say(u32),
    Free(u32),
    Armed(u32),
    Calm(u32),
    Back(usize),
    Wipe,
    Mean,
    Wheel,
    Scroll,
    Nudge,
    Focus,
    Blur,
    Leave(u32),
    ActsToggled,
    ActsTyped,
    ActsKey,
    ActsOver(usize),
    ActsPick(usize),
    Listen,
    Heard(String, bool),
    Deaf,
    Copied(bool),
    Hush(u32),
    Forget,
    Global,
    Shut,
    Caught,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asks {
    Click(String),
    Focus(String),
    Select(String),
    Copy(String),
    Go(String),
    Listen(Option<String>),
}

#[derive(Clone, Debug, Default)]
pub struct Poke {
    pub tap: Tap,
    pub value: String,
    pub at: (f64, f64),
    pub scroll: f64,
}

#[derive(Default)]
pub struct Done {
    pub text: Option<String>,
    pub open: Option<bool>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub asks: Vec<Asks>,
    pub later: Vec<(u32, Deed)>,
}

impl Done {
    pub fn idle(&self) -> bool {
        self.text.is_none() && self.open.is_none() && self.calls.is_empty() && self.asks.is_empty() && self.later.is_empty()
    }
}

thread_local! {
    static LEAD: RefCell<(Option<String>, f64)> = const { RefCell::new((None, -1.0)) };
}

pub fn leads(id: &str, open: bool) {
    LEAD.with(|lead| {
        let mut lead = lead.borrow_mut();
        if open {
            lead.0 = Some(id.into());
        } else if lead.0.as_deref() == Some(id) {
            lead.0 = None;
        }
    });
}

pub fn claim(id: &str, now: f64) -> bool {
    LEAD.with(|lead| {
        let mut lead = lead.borrow_mut();
        let free = lead.0.as_deref().map_or(true, |open| open == id) && (now - lead.1).abs() > ALONE;
        if free {
            lead.1 = now;
        }
        free
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub key: String,
    pub row: usize,
    pub kept: String,
    pub at: usize,
    pub values: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sure {
    pub row: usize,
    pub ready: bool,
    pub stamp: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub mac: bool,
    pub touch: bool,
    pub open: bool,
    pub at: usize,
    pub glide: bool,
    pub keyed: bool,
    pub scroll: f64,
    pub path: Vec<Step>,
    pub way: bool,
    pub turn: u32,
    pub sure: Option<Sure>,
    pub uses: Vec<Use>,
    pub picked: Vec<String>,
    pub acts: bool,
    pub acts_at: usize,
    pub acts_text: String,
    pub said: String,
    pub flash: String,
    pub nudge: u32,
    pub listens: bool,
    pub waits: bool,
    pub blink: bool,
    past: Vec<String>,
    past_at: usize,
    early: bool,
    rang: bool,
    composing: bool,
    ahead: bool,
    busy: bool,
    spot: (f64, f64),
    stamp: u32,
    quiet: u32,
    tell: u32,
    leave: u32,
    hush: u32,
}

impl Default for Mood {
    fn default() -> Self {
        Mood {
            live: false, mac: true, touch: false, open: false, at: 0, glide: false, keyed: true, scroll: 0.0, path: Vec::new(), way: true, turn: 0, sure: None, uses: Vec::new(), picked: Vec::new(), acts: false, acts_at: 0,
            acts_text: String::new(), said: String::new(), flash: String::new(), nudge: 0, listens: false, waits: false, blink: false, past: Vec::new(), past_at: 0, early: false, rang: false, composing: false, ahead: false, busy: false, spot: (-1.0, -1.0), stamp: 0,
            quiet: 0, tell: 0, leave: 0, hush: 0,
        }
    }
}

impl Mood {
    fn stamp(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    pub fn filling(&self) -> Option<(&Step, &Vec<String>)> {
        self.path.last().and_then(|step| step.values.as_ref().map(|values| (step, values)))
    }
}

impl Kit {
    pub fn place(&self, step: &Step) -> Option<usize> {
        if self.rows.get(step.row).is_some_and(|row| row.key() == step.key) {
            return Some(step.row);
        }
        self.rows.iter().position(|row| row.key() == step.key)
    }

    pub fn inside(&self, mood: &Mood) -> Option<usize> {
        mood.path.iter().rev().find(|step| step.values.is_none()).and_then(|step| self.place(step))
    }

    pub fn field(&self, mood: &Mood) -> Option<&CmdField> {
        let (step, values) = mood.filling()?;
        self.rows.get(self.place(step)?)?.fields.get(values.len())
    }

    pub fn count(&self) -> usize {
        self.board.finds.len() + self.own.len()
    }

    pub fn spot(&self, mood: &Mood) -> Option<usize> {
        self.count().checked_sub(1).map(|last| mood.at.min(last))
    }

    pub fn row_of(&self, what: What) -> Option<&CmdRow> {
        match what {
            What::Row(at) => self.rows.get(at),
            What::Far(at) => self.far.get(at),
            _ => None,
        }
    }

    pub fn current(&self, mood: &Mood) -> Option<What> {
        self.board.finds.get(self.spot(mood)?).map(|find| find.what)
    }

    pub fn dom(&self, at: usize) -> String {
        match at.checked_sub(self.board.finds.len()).and_then(|own| self.own.get(own)) {
            Some(own) => own.clone(),
            None => format!("{}-item-{at}", self.id),
        }
    }

    pub fn acts_of(&self, mood: &Mood) -> Option<&CmdRow> {
        self.current(mood).and_then(|what| self.row_of(what)).filter(|row| !row.acts.is_empty() && row.off.is_none())
    }

    pub fn acts_shown(&self, mood: &Mood) -> Vec<(usize, Vec<usize>)> {
        let Some(row) = self.acts_of(mood) else { return Vec::new() };
        let query = Query::of(&mood.acts_text);
        let mut found: Vec<(i32, usize, Vec<usize>)> = row
            .acts
            .iter()
            .enumerate()
            .filter_map(|(at, act)| rank(&query, &Entry { title: Words::of(&act.name), ..Entry::default() }).map(|rank| (rank.score, at, rank.spots)))
            .collect();
        found.sort_by_key(|(score, ..)| -score);
        found.into_iter().map(|(_, at, spots)| (at, spots)).collect()
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    pub fn form(&self) -> &'static str {
        if self.has("inline") {
            "inline"
        } else if self.has("bar") {
            "bar"
        } else {
            "dialog"
        }
    }

    pub fn save(&self, mood: &Mood) -> String {
        pack(&mood.uses)
    }

    pub fn listens(&self) -> bool {
        self.p.keys.is_some() || self.has("global") || self.rows.iter().any(|row| row.global)
    }

    pub fn global(&self, mood: &mut Mood, typed: &str, tap: &Tap) -> Done {
        let mut done = Done::default();
        if tap.again {
            return done;
        }
        if self.p.keys.as_deref().and_then(Chord::read).is_some_and(|chord| chord.quiet() && chord.hit(tap)) {
            if self.form() != "dialog" {
                done.asks.push(Asks::Focus(format!("{}-input", self.id)));
            } else if !mood.open {
                done.asks.push(Asks::Click(format!("{}-show", self.id)));
            } else if self.acts_of(mood).is_none() || tap.key.to_lowercase() != "k" {
                done.asks.push(Asks::Click(format!("{}-hide", self.id)));
            }
            return done;
        }
        if mood.open || mood.busy {
            return done;
        }
        let all = self.has("global");
        let found = self.rows.iter().position(|row| (all || row.global) && row.off.is_none() && row.keys.as_deref().and_then(Chord::read).is_some_and(|chord| chord.quiet() && chord.hit(tap)));
        if let Some(at) = found {
            let row = &self.rows[at];
            if (self.kids[at] || row.deeper() || row.sure.is_some()) && self.form() == "dialog" {
                done.asks.push(Asks::Click(format!("{}-show", self.id)));
            }
            self.run(mood, typed, What::Row(at), None, &mut done);
        }
        done
    }

    fn shut(&self, mood: &mut Mood, done: &mut Done) {
        match self.form() {
            "dialog" => done.asks.push(Asks::Click(format!("{}-hide", self.id))),
            "bar" => {
                if mood.open {
                    done.asks.push(Asks::Click(format!("{}-hide", self.id)));
                }
                self.clear(mood, done);
            }
            _ => self.clear(mood, done),
        }
    }

    fn clear(&self, mood: &mut Mood, done: &mut Done) {
        mood.path.clear();
        mood.sure = None;
        mood.at = 0;
        mood.glide = false;
        mood.keyed = true;
        mood.scroll = 0.0;
        mood.acts_text.clear();
        mood.acts_at = 0;
        mood.ahead = false;
        mood.waits = false;
        mood.quiet = mood.stamp();
        if !self.bound && !self.has("keep") {
            done.text = Some(String::new());
        }
    }

    fn opened(&self, mood: &mut Mood, typed: &str, done: &mut Done) {
        mood.open = true;
        mood.said.clear();
        done.open = Some(true);
        if !typed.is_empty() {
            done.asks.push(Asks::Select(format!("{}-input", self.id)));
        }
        if let Some(tell) = self.p.onopen.clone() {
            done.calls.push(Box::new(move || tell()));
        }
    }

    fn closed(&self, mood: &mut Mood, typed: &str, done: &mut Done) {
        mood.open = false;
        mood.acts = false;
        mood.listens = false;
        mood.picked.clear();
        self.recall(mood, typed);
        self.clear(mood, done);
        done.open = Some(false);
        if let Some(tell) = self.p.onclose.clone() {
            done.calls.push(Box::new(move || tell()));
        }
    }

    fn recall(&self, mood: &mut Mood, typed: &str) {
        let typed = typed.trim();
        if self.has("history") && !typed.is_empty() && mood.filling().is_none() {
            mood.past.retain(|old| old != typed);
            mood.past.insert(0, typed.chars().take(80).collect());
            mood.past.truncate(20);
        }
        mood.past_at = 0;
    }

    fn enter(&self, mood: &mut Mood, typed: &str, at: usize, values: Option<Vec<String>>, done: &mut Done) {
        mood.path.push(Step { key: self.rows[at].key().into(), row: at, kept: typed.into(), at: mood.at, values });
        self.turned(mood, true, String::new(), 0, done);
    }

    fn turned(&self, mood: &mut Mood, way: bool, text: String, at: usize, done: &mut Done) {
        mood.way = way;
        mood.turn = mood.turn.wrapping_add(1);
        mood.at = at;
        mood.glide = false;
        mood.keyed = true;
        mood.scroll = 0.0;
        mood.sure = None;
        mood.ahead = false;
        done.text = Some(text);
        done.asks.push(Asks::Focus(format!("{}-input", self.id)));
    }

    fn back(&self, mood: &mut Mood, to: usize, done: &mut Done) {
        if let Some((_, values)) = mood.filling() {
            if !values.is_empty() && to + 1 == mood.path.len() {
                let last = mood.path.len() - 1;
                if let Some(values) = &mut mood.path[last].values {
                    values.pop();
                }
                return self.turned(mood, false, String::new(), 0, done);
            }
        }
        if to < mood.path.len() {
            let step = mood.path[to].clone();
            mood.path.truncate(to);
            self.turned(mood, false, step.kept, step.at, done);
        }
    }

    pub fn names(&self, at: usize) -> Vec<String> {
        let mut out = Vec::new();
        let mut up = self.up.get(at).copied().flatten();
        while let Some(one) = up {
            out.insert(0, self.rows[one].name.clone());
            up = self.up[one];
        }
        out
    }

    fn hold(&self, mood: &mut Mood, done: &mut Done) {
        mood.busy = true;
        mood.stamp();
        done.later.push((FREE, Deed::Free(mood.stamp)));
    }

    fn refuse(&self, mood: &mut Mood, why: &str, done: &mut Done) {
        mood.nudge = mood.nudge.wrapping_add(1);
        self.flash(mood, why.into(), done);
    }

    fn flash(&self, mood: &mut Mood, text: String, done: &mut Done) {
        mood.hush = mood.stamp();
        mood.flash.clone_from(&text);
        mood.said = text;
        done.later.push((CALM, Deed::Hush(mood.hush)));
    }

    fn run(&self, mood: &mut Mood, typed: &str, what: What, act: Option<usize>, done: &mut Done) {
        let Some(row) = self.row_of(what) else { return };
        if let Some(why) = &row.off {
            return self.refuse(mood, why, done);
        }
        if let (None, What::Row(at)) = (act, what) {
            if self.kids[at] {
                return self.enter(mood, typed, at, None, done);
            }
            if row.deeper() {
                return self.enter(mood, typed, at, Some(Vec::new()), done);
            }
        }
        let one = act.and_then(|act| row.acts.get(act)).unwrap_or(row);
        if let Some(why) = &one.off {
            return self.refuse(mood, why, done);
        }
        let mark = match what {
            What::Row(at) => at * 64,
            What::Far(at) => at * 64 + 32,
            _ => 0,
        } + act.map_or(0, |act| act % 31 + 1);
        if let Some(question) = &one.sure {
            match &mood.sure {
                Some(sure) if sure.row == mark && sure.ready => mood.sure = None,
                Some(sure) if sure.row == mark => return,
                _ => {
                    let stamp = mood.stamp();
                    mood.sure = Some(Sure { row: mark, ready: false, stamp });
                    mood.said = question.clone();
                    done.later.push((ARM, Deed::Armed(stamp)));
                    done.later.push((CALM, Deed::Calm(stamp)));
                    return;
                }
            }
        }
        self.fire(mood, typed, what, act, Vec::new(), done);
    }

    fn fire(&self, mood: &mut Mood, typed: &str, what: What, act: Option<usize>, values: Vec<String>, done: &mut Done) {
        let Some(row) = self.row_of(what).filter(|_| !mood.busy) else { return };
        self.hold(mood, done);
        let one = act.and_then(|act| row.acts.get(act)).unwrap_or(row);
        let first = mood.path.first().map(|step| step.kept.clone()).filter(|_| mood.filling().is_some());
        learn(&mut mood.uses, row.key(), first.as_deref().unwrap_or(typed));
        if let Some(run) = one.run.clone() {
            done.calls.push(Box::new(move || run()));
        }
        if let Some(tell) = self.p.onrun.clone() {
            let page = if let What::Row(at) = what { self.names(at) } else { Vec::new() };
            let told = CmdRun { id: row.key().into(), name: row.name.clone(), page, values, action: act.map(|_| one.key().to_string()).unwrap_or_default(), text: typed.into() };
            done.calls.push(Box::new(move || tell(told)));
        }
        if let Some(to) = one.to.clone().filter(|_| act.is_some()) {
            done.asks.push(Asks::Go(to));
        }
        if act.is_some() && mood.acts {
            done.asks.push(Asks::Click(format!("{}-acts-hide", self.id)));
        }
        if !(one.stay || one.on.is_some()) {
            self.recall(mood, typed);
            self.shut(mood, done);
        }
    }

    fn told(&self, tell: Option<std::rc::Rc<dyn Fn(String)>>, text: &str, mood: &mut Mood, done: &mut Done) {
        if mood.busy || text.trim().is_empty() {
            return;
        }
        self.hold(mood, done);
        if let Some(tell) = tell {
            let text = text.trim().to_string();
            done.calls.push(Box::new(move || tell(text)));
        }
        self.recall(mood, text);
        self.shut(mood, done);
    }

    fn check(&self, mood: &mut Mood, at: usize) {
        let Some(row) = self.board.finds.get(at).and_then(|find| self.row_of(find.what)).filter(|row| row.off.is_none()) else { return };
        let key = row.key().to_string();
        match mood.picked.iter().position(|one| *one == key) {
            Some(old) => {
                mood.picked.remove(old);
            }
            None => mood.picked.push(key),
        }
        mood.said = self.speech.count(Word::Chosen, mood.picked.len());
    }

    fn pick(&self, mood: &mut Mood, typed: &str, at: usize, poke: &Poke, by_key: bool, done: &mut Done) {
        let Some(find) = self.board.finds.get(at) else {
            if by_key && at < self.count() {
                done.asks.push(Asks::Click(self.dom(at)));
            }
            return;
        };
        mood.at = at;
        if self.has("multiple") {
            if poke.tap.shift || (!by_key && mood.filling().is_none()) {
                return self.check(mood, at);
            }
            if let Some(tell) = self.p.onpick.clone().filter(|_| mood.filling().is_none()) {
                if mood.busy {
                    return;
                }
                if mood.picked.is_empty() {
                    self.check(mood, at);
                }
                let all = std::mem::take(&mut mood.picked);
                if !all.is_empty() {
                    self.hold(mood, done);
                    done.calls.push(Box::new(move || tell(all)));
                    self.shut(mood, done);
                }
                return;
            }
        }
        match find.what {
            What::Row(_) | What::Far(_) => {
                let link = self.row_of(find.what).filter(|row| row.to.is_some() && row.off.is_none() && row.sure.is_none());
                if link.is_some() && by_key {
                    done.asks.push(Asks::Click(self.dom(at)));
                } else if link.is_some() && (poke.tap.ctrl || poke.tap.meta) {
                    if let Some(row) = link {
                        learn(&mut mood.uses, row.key(), typed);
                    }
                } else {
                    self.run(mood, typed, find.what, None, done);
                }
            }
            What::Option(option) => {
                let value = self.field(mood).and_then(|field| field.options.get(option)).cloned();
                if let Some(value) = value {
                    self.fill(mood, value, done);
                }
            }
            What::Sign(sign) => {
                if let Some((sign, _)) = self.modes.0.get(sign) {
                    mood.at = 0;
                    mood.glide = false;
                    done.text = Some(sign.clone());
                    done.asks.push(Asks::Focus(format!("{}-input", self.id)));
                }
            }
            What::Sum => {
                if let Some(sum) = &self.board.sum {
                    done.asks.push(Asks::Copy(sum.replace(',', "")));
                }
            }
            What::Make => self.told(self.p.oncreate.clone(), &self.board.text, mood, done),
            What::Ask => self.told(self.p.onask.clone(), &self.board.text, mood, done),
        }
    }

    fn fill(&self, mood: &mut Mood, value: String, done: &mut Done) {
        let Some(at) = mood.filling().and_then(|(step, _)| self.place(step)) else { return };
        let last = mood.path.len() - 1;
        let Some(mut values) = mood.path[last].values.clone() else { return };
        values.push(value);
        if values.len() < self.rows[at].fields.len() {
            mood.path[last].values = Some(values);
            return self.turned(mood, true, String::new(), 0, done);
        }
        self.fire(mood, "", What::Row(at), None, values, done);
        mood.path.clear();
        if done.text.is_none() {
            done.text = Some(String::new());
        }
    }

    fn move_to(&self, mood: &mut Mood, at: usize, done: &mut Done) {
        if mood.at == at {
            return;
        }
        mood.at = at;
        mood.sure = None;
        if let Some((tell, row)) = self.p.onmove.clone().zip(self.board.finds.get(at).and_then(|find| self.row_of(find.what))) {
            let key = row.key().to_string();
            done.calls.push(Box::new(move || tell(key)));
        }
    }

    pub fn columns(&self) -> usize {
        if self.has("grid") { self.p.columns.map_or(8, |columns| columns.get().clamp(2.0, 16.0) as usize) } else { 1 }
    }

    fn walk(&self, mood: &mut Mood, key: &str, done: &mut Done) {
        let Some(at) = self.spot(mood) else { return };
        let (last, columns) = (self.count() - 1, self.columns());
        let to = match key {
            "ArrowDown" if at == last => 0,
            "ArrowDown" => (at + columns).min(last),
            "ArrowUp" if at == 0 => last,
            "ArrowUp" => at.saturating_sub(columns),
            "ArrowRight" => (at + 1).min(last),
            "ArrowLeft" => at.saturating_sub(1),
            "PageDown" => (at + PAGE * columns).min(last),
            "PageUp" => at.saturating_sub(PAGE * columns),
            "Home" => 0,
            _ => last,
        };
        mood.glide = at.abs_diff(to) <= columns;
        mood.keyed = true;
        self.move_to(mood, to, done);
    }

    fn blink(&self, mood: &mut Mood, done: &mut Done) {
        mood.blink = true;
        done.later.push((0, Deed::Blinked));
    }

    fn typed(&self, mood: &mut Mood, typed: &str, poke: &Poke, done: &mut Done) {
        let new = &poke.value;
        let moved = std::mem::take(&mut mood.ahead) && !typed.is_empty();
        let text = match new.strip_suffix(typed).filter(|more| moved && !more.is_empty()) {
            Some(more) => {
                self.blink(mood, done);
                format!("{typed}{more}")
            }
            None if mood.blink => format!("{typed}{new}"),
            None => new.clone(),
        };
        mood.at = 0;
        mood.glide = false;
        mood.keyed = true;
        mood.scroll = 0.0;
        mood.sure = None;
        mood.past_at = 0;
        self.waiting(mood, &text, done);
        done.text = Some(text);
        if self.form() == "bar" && !mood.open {
            done.asks.push(Asks::Click(format!("{}-show", self.id)));
        }
    }

    fn waiting(&self, mood: &mut Mood, text: &str, done: &mut Done) {
        let stamp = mood.stamp();
        (mood.quiet, mood.tell) = (stamp, stamp);
        done.later.push((TELL, Deed::Say(stamp)));
        if self.p.onsearch.is_some() && mood.filling().is_none() {
            mood.waits = !text.trim().is_empty();
            done.later.push((self.p.wait.map_or(QUIET, |wait| wait.get().clamp(0.0, 5000.0) as u32), Deed::Quiet(stamp)));
        }
    }

    fn key(&self, mood: &mut Mood, typed: &str, poke: &Poke, done: &mut Done) {
        let tap = &poke.tap;
        if mood.composing || matches!(tap.key.as_str(), "Process" | "Unidentified") {
            return;
        }
        let held = tap.ctrl || tap.meta;
        let letter = tap.key.to_lowercase();
        let vim = tap.ctrl && !tap.meta && !tap.alt && !tap.shift;
        let key = match letter.as_str() {
            "n" if vim => "ArrowDown",
            "p" if vim => "ArrowUp",
            "j" if vim && self.has("vim") => "ArrowDown",
            "k" if vim && self.has("vim") => "ArrowUp",
            _ => tap.key.as_str(),
        };
        let grid = self.columns() > 1;
        match key {
            "ArrowUp" if self.has("history") && typed.trim() == mood.past.get(mood.past_at.wrapping_sub(1)).map_or("", String::as_str) && mood.path.is_empty() && self.spot(mood).unwrap_or(0) == 0 && mood.past_at < mood.past.len() => {
                let text = mood.past[mood.past_at].clone();
                mood.past_at += 1;
                mood.glide = false;
                done.text = Some(text);
            }
            "ArrowDown" | "ArrowUp" | "PageDown" | "PageUp" | "Home" | "End" if !tap.shift && !self.hears => {
                if self.form() == "bar" && !mood.open {
                    done.asks.push(Asks::Click(format!("{}-show", self.id)));
                    return;
                }
                mood.ahead = matches!(key, "ArrowUp" | "Home" | "PageUp") && key == tap.key;
                self.walk(mood, key, done);
            }
            "ArrowRight" | "ArrowLeft" if grid && typed.is_empty() => self.walk(mood, key, done),
            "ArrowRight" if typed.is_empty() => {
                if let Some(What::Row(at)) = self.current(mood).filter(|what| matches!(what, What::Row(at) if self.kids[*at])) {
                    self.run(mood, typed, What::Row(at), None, done);
                } else if self.acts_of(mood).is_some() {
                    done.asks.push(Asks::Click(format!("{}-more", self.id)));
                }
            }
            "ArrowLeft" | "Backspace" if typed.is_empty() && !tap.again && !mood.path.is_empty() => self.back(mood, mood.path.len() - 1, done),
            "Backspace" if mood.ahead && !held && !tap.alt => {
                let text: String = typed.chars().take(typed.chars().count().saturating_sub(1)).collect();
                self.typed(mood, typed, &Poke { value: text, ..Poke::default() }, done);
                self.blink(mood, done);
            }
            "ArrowLeft" | "ArrowRight" => mood.ahead = false,
            "Enter" if !tap.again => {
                if let Some(field) = self.field(mood) {
                    if field.options.is_empty() {
                        if typed.trim().is_empty() {
                            self.refuse(mood, &field.name.clone(), done);
                        } else {
                            self.fill(mood, typed.trim().into(), done);
                        }
                        return;
                    }
                }
                if let Some(at) = self.spot(mood) {
                    self.pick(mood, typed, at, poke, true, done);
                }
            }
            "Escape" => match self.form() {
                "bar" if mood.open => done.asks.push(Asks::Click(format!("{}-hide", self.id))),
                "dialog" if !self.has("persistent") => {}
                _ if !mood.path.is_empty() => self.back(mood, mood.path.len() - 1, done),
                _ if !typed.is_empty() => done.text = Some(String::new()),
                _ => {}
            },
            _ if held => self.held(mood, typed, tap, &letter, done),
            _ => {}
        }
    }

    fn held(&self, mood: &mut Mood, typed: &str, tap: &Tap, letter: &str, done: &mut Done) {
        if letter == "k" && !tap.shift && !tap.alt && self.acts_of(mood).is_some() {
            done.asks.push(Asks::Click(format!("{}-more", self.id)));
            return;
        }
        if letter == "a" && self.has("multiple") && typed.is_empty() {
            mood.picked = self.board.finds.iter().filter_map(|find| self.row_of(find.what)).filter(|row| row.off.is_none()).map(|row| row.key().to_string()).collect();
            mood.said = self.speech.count(Word::Chosen, mood.picked.len());
            return;
        }
        let hit = |row: &CmdRow| row.keys.as_deref().and_then(Chord::read).is_some_and(|chord| chord.quiet() && chord.hit(tap));
        if let Some(act) = self.acts_of(mood).and_then(|row| row.acts.iter().position(hit)) {
            if let Some(what) = self.current(mood) {
                return self.run(mood, typed, what, Some(act), done);
            }
        }
        if let Some(at) = self.rows.iter().position(hit) {
            self.run(mood, typed, What::Row(at), None, done);
        }
    }

    fn act_run(&self, mood: &mut Mood, typed: &str, nth: usize, done: &mut Done) {
        let act = self.acts_shown(mood).get(nth).map(|(act, _)| *act);
        if let (Some(act), Some(what)) = (act, self.current(mood)) {
            self.run(mood, typed, what, Some(act), done);
        }
    }

    pub fn act(&self, mood: &mut Mood, typed: &str, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        match deed {
            Deed::Wake(touch, platform, kept) => {
                mood.live = true;
                mood.touch = *touch;
                let platform = platform.to_lowercase();
                mood.mac = platform.is_empty() || ["mac", "iphone", "ipad", "ipod"].iter().any(|name| platform.contains(name));
                if let Some(kept) = kept {
                    mood.uses = unpack(kept);
                }
            }
            Deed::Follow(want) => {
                if *want != mood.open && self.form() == "dialog" {
                    done.asks.push(Asks::Click(format!("{}-{}", self.id, if *want { "show" } else { "hide" })));
                }
            }
            Deed::Toggled => {
                if std::mem::take(&mut mood.early) {
                    return done;
                }
                if mood.open {
                    self.closed(mood, typed, &mut done);
                } else {
                    self.opened(mood, typed, &mut done);
                    mood.rang = false;
                    let stamp = mood.stamp();
                    done.later.push((400, Deed::Unsure(stamp)));
                }
            }
            Deed::Rang => {
                if !mood.open {
                    self.opened(mood, typed, &mut done);
                    mood.early = true;
                }
                mood.rang = true;
            }
            Deed::Unsure(_) => {
                if mood.open && !mood.rang && self.form() == "dialog" {
                    self.closed(mood, typed, &mut done);
                }
            }
            Deed::Typed => {
                mood.rang = true;
                self.typed(mood, typed, poke, &mut done);
            }
            Deed::Compose(true) => mood.composing = true,
            Deed::Compose(false) => done.later.push((30, Deed::Composed)),
            Deed::Composed => mood.composing = false,
            Deed::Blinked => mood.blink = false,
            Deed::Key => self.key(mood, typed, poke, &mut done),
            Deed::Caret => mood.ahead = false,
            Deed::Over(at) => {
                if mood.spot != poke.at {
                    mood.spot = poke.at;
                    mood.keyed = false;
                    mood.glide = mood.at.abs_diff(*at) <= self.columns() * 2;
                    self.move_to(mood, *at, &mut done);
                }
            }
            Deed::Pick(at) => {
                self.pick(mood, typed, *at, poke, false, &mut done);
                if !mood.touch && done.asks.is_empty() {
                    done.asks.push(Asks::Focus(format!("{}-input", self.id)));
                }
            }
            Deed::Check(at) => self.check(mood, *at),
            Deed::Quiet(stamp) => {
                if *stamp == mood.quiet {
                    if let Some(tell) = self.p.onsearch.clone() {
                        let text = typed.trim().to_string();
                        done.calls.push(Box::new(move || tell(text)));
                    }
                    mood.waits = false;
                }
            }
            Deed::Say(stamp) => {
                if *stamp == mood.tell {
                    mood.said = self.told_text(&self.board, mood);
                }
            }
            Deed::Free(_) => mood.busy = false,
            Deed::Armed(stamp) => {
                if let Some(sure) = mood.sure.as_mut().filter(|sure| sure.stamp == *stamp) {
                    sure.ready = true;
                }
            }
            Deed::Calm(stamp) => {
                if mood.sure.as_ref().is_some_and(|sure| sure.stamp == *stamp) {
                    mood.sure = None;
                }
            }
            Deed::Back(to) => self.back(mood, *to, &mut done),
            Deed::Wipe => {
                mood.at = 0;
                mood.glide = false;
                mood.ahead = false;
                self.waiting(mood, "", &mut done);
                done.text = Some(String::new());
                done.asks.push(Asks::Focus(format!("{}-input", self.id)));
            }
            Deed::Mean => {
                if let Some(mean) = self.board.mean.clone() {
                    self.waiting(mood, &mean, &mut done);
                    done.text = Some(mean);
                    done.asks.push(Asks::Focus(format!("{}-input", self.id)));
                }
            }
            Deed::Wheel => mood.keyed = false,
            Deed::Scroll => {
                if (mood.scroll - poke.scroll).abs() > FAR {
                    mood.scroll = poke.scroll;
                }
            }
            Deed::Nudge => {
                mood.nudge = mood.nudge.wrapping_add(1);
                done.asks.push(Asks::Focus(format!("{}-input", self.id)));
            }
            Deed::Focus => {
                mood.leave = mood.stamp();
                if self.form() == "bar" && !mood.open {
                    done.asks.push(Asks::Click(format!("{}-show", self.id)));
                }
            }
            Deed::Blur => {
                if self.form() == "bar" {
                    let stamp = mood.stamp();
                    mood.leave = stamp;
                    done.later.push((LEAVE, Deed::Leave(stamp)));
                }
            }
            Deed::Leave(stamp) => {
                if *stamp == mood.leave && mood.open {
                    done.asks.push(Asks::Click(format!("{}-hide", self.id)));
                }
            }
            Deed::ActsToggled => {
                mood.acts = !mood.acts;
                mood.acts_at = 0;
                mood.acts_text.clear();
                mood.sure = None;
                if !mood.acts && !mood.touch && (mood.open || self.form() == "inline") {
                    done.asks.push(Asks::Focus(format!("{}-input", self.id)));
                }
            }
            Deed::ActsTyped => {
                mood.acts_text = poke.value.clone();
                mood.acts_at = 0;
            }
            Deed::ActsKey => {
                let last = self.acts_shown(mood).len().saturating_sub(1);
                let held = poke.tap.ctrl || poke.tap.meta;
                match poke.tap.key.as_str() {
                    "ArrowDown" => mood.acts_at = if mood.acts_at >= last { 0 } else { mood.acts_at + 1 },
                    "ArrowUp" => mood.acts_at = if mood.acts_at == 0 { last } else { mood.acts_at - 1 },
                    "Enter" if !poke.tap.again => self.act_run(mood, typed, mood.acts_at, &mut done),
                    "ArrowLeft" if mood.acts_text.is_empty() => done.asks.push(Asks::Click(format!("{}-acts-hide", self.id))),
                    key if held && !poke.tap.again => self.held(mood, typed, &poke.tap, &key.to_lowercase(), &mut done),
                    _ => return done,
                }
                if poke.tap.key.starts_with("Arrow") {
                    mood.sure = None;
                }
            }
            Deed::ActsOver(at) => {
                if mood.acts_at != *at && mood.spot != poke.at {
                    mood.spot = poke.at;
                    mood.acts_at = *at;
                    mood.sure = None;
                }
            }
            Deed::ActsPick(at) => {
                mood.acts_at = *at;
                self.act_run(mood, typed, *at, &mut done);
            }
            Deed::Listen => {
                mood.listens = !mood.listens;
                done.asks.push(Asks::Listen(mood.listens.then(|| self.speech.code().to_string())));
            }
            Deed::Heard(text, last) => {
                if mood.listens {
                    mood.listens = !last;
                    mood.at = 0;
                    self.waiting(mood, text, &mut done);
                    done.text = Some(text.clone());
                }
            }
            Deed::Deaf => {
                if mood.listens {
                    mood.listens = false;
                    let why = self.speech.say(Word::Failed);
                    self.refuse(mood, &why, &mut done);
                }
            }
            Deed::Copied(true) => {
                let sum = self.board.sum.as_deref().unwrap_or_default();
                self.flash(mood, format!("{} {sum}", self.speech.say(Word::Copied)), &mut done);
            }
            Deed::Copied(false) => {
                let why = self.speech.say(Word::Blocked);
                self.refuse(mood, &why, &mut done);
            }
            Deed::Hush(stamp) => {
                if *stamp == mood.hush {
                    mood.flash.clear();
                }
            }
            Deed::Forget => {
                mood.uses.clear();
                mood.at = 0;
                done.asks.push(Asks::Focus(format!("{}-input", self.id)));
            }
            Deed::Global => return self.global(mood, typed, &poke.tap),
            Deed::Shut => self.shut(mood, &mut done),
            Deed::Caught => done.asks.push(Asks::Focus(format!("{}-input", self.id))),
        }
        done
    }

    pub fn told_text(&self, board: &Board, mood: &Mood) -> String {
        if !mood.picked.is_empty() {
            return self.speech.count(Word::Chosen, mood.picked.len());
        }
        if let (Some(sum), Some(What::Sum)) = (&board.sum, board.finds.first().map(|find| find.what)) {
            return format!("{} = {sum}", board.text);
        }
        match board.finds.iter().filter(|find| !matches!(find.what, What::Make | What::Ask)).count() + self.own.len() {
            0 if self.waits(mood) => self.speech.say(Word::Wait),
            0 => self.speech.say(Word::None),
            1 => self.speech.say(Word::One),
            many => self.speech.count(Word::Count, many),
        }
    }
}
