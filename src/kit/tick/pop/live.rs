use super::row::{within, Hold, PopNote};
use crate::kit::entry::Tell;
use crate::kit::area::safe;
use crate::kit::list::RowTell;
use crate::kit::many::Listed as Lister;
use crate::kit::picks;
use crate::kit::sect::{Bell, Run};
use crate::kit::tick::Ticked;

const LEAVE: u32 = 130;
const THANKS: u32 = 1_700;
const HUSH: u32 = 1_600;
const LONGEST: usize = 4_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>),
    Opened,
    Closed,
    Why(&'static str),
    Key,
    Leave(&'static str),
    Reborn(u32),
    Yes,
    No,
    Retry,
    Star(usize),
    Type,
    Enter,
    Save,
    Send,
    Clear,
    Pick(String),
    Tick(String),
    Reset,
    Apply,
    Shift(usize, i32),
    Day(usize),
    Press(char),
    Copy(String),
    Copied(bool),
    Hush(u32),
    Rest,
    Turn(i32),
    Goto(usize),
    Row(String),
    Slide(String),
    Count(String, i32),
    Tell(String),
    Quit(&'static str),
    Drop,
    Edge(String),
    Page(Option<String>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Poke {
    pub value: String,
    pub key: String,
    pub code: String,
    pub command: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub shown: bool,
    pub away: bool,
    pub turn: u32,
    pub why: Option<&'static str>,
    pub typed: Option<String>,
    pub score: usize,
    pub sent: bool,
    pub wrong: u32,
    pub chosen: Option<Vec<String>>,
    pub order: Option<Vec<String>>,
    pub day: usize,
    pub copied: Option<bool>,
    pub stamp: u32,
    pub step: usize,
    pub back: bool,
    pub hushed: bool,
    pub page: Option<String>,
    pub rows: Vec<(String, String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Focus(String),
    Copy(String),
    Keep(String, String),
    See(String),
}

#[derive(Default)]
pub struct Done {
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Deed)>,
    pub asks: Vec<Ask>,
}

impl Done {
    fn run(&mut self, run: &Option<Run>) {
        if let Some(run) = run.clone() {
            self.calls.push(Box::new(move || run()));
        }
    }

    fn tell(&mut self, tell: &Option<Tell>, text: impl Into<String>) {
        if let Some(tell) = tell.clone() {
            let text = text.into();
            self.calls.push(Box::new(move || tell(text)));
        }
    }

    fn list(&mut self, tell: &Option<Lister>, all: Vec<String>) {
        if let Some(tell) = tell.clone() {
            self.calls.push(Box::new(move || tell(all)));
        }
    }

    fn row(&mut self, tell: &Option<RowTell>, name: &str, value: String) {
        if let Some(tell) = tell.clone() {
            let name = name.to_string();
            self.calls.push(Box::new(move || tell(name, value)));
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    None,
    Share,
    Feedback,
    Rename,
    Link,
    Calc,
    Pick,
    Filter,
    Columns,
    Slots,
    Tour,
}

#[derive(Clone, Default)]
pub struct Kit {
    pub id: String,
    pub kind: Kind,
    pub back: String,
    pub open: Option<(bool, Ticked)>,
    pub persistent: bool,
    pub remember: Option<String>,
    pub given: String,
    pub options: Vec<String>,
    pub chosen: Vec<String>,
    pub days: Vec<(String, Vec<String>)>,
    pub enters: Option<String>,
    pub aims: Vec<Option<String>>,
    pub at: Option<(usize, Bell<usize>)>,
    pub holds: Vec<(String, Option<Hold>, Option<Run>)>,
    pub onopen: Option<Run>,
    pub onclose: Option<Tell>,
    pub onyes: Option<Run>,
    pub onno: Option<Run>,
    pub onretry: Option<Run>,
    pub onpick: Option<Tell>,
    pub onsave: Option<Tell>,
    pub onsend: Option<Bell<PopNote>>,
    pub onfilter: Option<Lister>,
    pub onrow: Option<RowTell>,
    pub onstep: Option<Bell<usize>>,
}

pub fn write(value: f64) -> String {
    let short = format!("{value:.10}");
    let short = short.trim_end_matches('0').trim_end_matches('.');
    if short == "-0" { "0" } else { short }.to_string()
}

pub fn address(text: &str) -> Option<String> {
    let text = text.trim();
    let bare = text.contains('.') && !text.contains(':') && !text.starts_with(['/', '#', '.']);
    safe(&if bare { format!("https://{text}") } else { text.to_string() }).filter(|text| !text.ends_with("://"))
}

impl Kit {
    pub fn text(&self, mood: &Mood) -> String {
        mood.typed.clone().unwrap_or_else(|| self.given.clone())
    }

    pub fn picked(&self, mood: &Mood) -> Vec<String> {
        mood.chosen.clone().unwrap_or_else(|| self.chosen.clone())
    }

    pub fn order(&self, mood: &Mood) -> Vec<String> {
        match &mood.order {
            Some(order) if order.len() == self.options.len() && order.iter().all(|one| self.options.contains(one)) => order.clone(),
            _ => self.options.clone(),
        }
    }

    pub fn step(&self, mood: &Mood) -> usize {
        self.at.as_ref().map_or(mood.step, |(at, _)| *at).min(self.aims.len().saturating_sub(1))
    }

    pub fn shown(&self, mood: &Mood) -> bool {
        let ready = self.remember.is_none() || self.kind != Kind::Tour || mood.live;
        self.open.as_ref().map_or(mood.shown, |(shown, _)| *shown && ready)
    }

    pub fn saveable(&self, mood: &Mood) -> bool {
        let text = self.text(mood);
        match self.kind {
            Kind::Link => address(&text).is_some(),
            _ => !text.trim().is_empty(),
        }
    }

    fn leave(&self, mood: &mut Mood, done: &mut Done, why: &'static str) {
        match &self.open {
            Some((shown, tell)) => {
                if *shown {
                    let tell = tell.clone();
                    done.calls.push(Box::new(move || tell(false)));
                    done.tell(&self.onclose, why);
                    done.asks.push(Ask::Focus(self.back.clone()));
                }
            }
            None => {
                if mood.away {
                    return;
                }
                mood.away = true;
                mood.why = Some(why);
                mood.stamp += 1;
                done.later.push((LEAVE, Deed::Reborn(mood.stamp)));
            }
        }
        self.fresh(mood);
    }

    fn fresh(&self, mood: &mut Mood) {
        let quiet = matches!(self.kind, Kind::Rename | Kind::Link | Kind::Feedback);
        if quiet {
            mood.typed = None;
            mood.score = 0;
        }
        mood.wrong = 0;
        mood.copied = None;
    }

    fn close_with(&self, mood: &mut Mood, why: &'static str, done: &mut Done) {
        if self.open.is_some() {
            self.leave(mood, done, why);
        } else {
            mood.why = Some(why);
        }
    }

    fn go(&self, mood: &mut Mood, done: &mut Done, to: usize) {
        let to = to.min(self.aims.len().saturating_sub(1));
        mood.back = to < self.step(mood);
        mood.step = to;
        if let Some((_, tell)) = self.at.clone() {
            done.calls.push(Box::new(move || tell(to)));
        }
        if let Some(tell) = self.onstep.clone() {
            done.calls.push(Box::new(move || tell(to)));
        }
        if let Some(Some(aim)) = self.aims.get(to) {
            done.asks.push(Ask::See(aim.clone()));
        }
    }

    fn quit(&self, mood: &mut Mood, done: &mut Done, why: &'static str, clicked: bool) {
        if let Some(name) = self.remember.as_ref().filter(|_| self.kind == Kind::Tour) {
            done.asks.push(Ask::Keep(name.clone(), why.into()));
        }
        if clicked {
            self.close_with(mood, why, done);
        } else {
            self.leave(mood, done, why);
        }
    }

    pub fn held(&self, mood: &Mood, name: &str) -> Option<Hold> {
        let (_, given, _) = self.holds.iter().find(|(known, ..)| known == name)?;
        let given = given.clone()?;
        let own = mood.rows.iter().find(|(known, from, _)| known == name && *from == format!("{given:?}")).map(|(.., now)| now.clone());
        let Some(own) = own else { return Some(given) };
        Some(match given {
            Hold::Switch(_) => Hold::Switch(own == "true"),
            Hold::Slide(now, min, max) => Hold::Slide(within(own.parse().unwrap_or(now), min, max), min, max),
            Hold::Count(now, min, max) => Hold::Count(within(own.parse().unwrap_or(now), min, max), min, max),
        })
    }

    fn set(&self, mood: &mut Mood, done: &mut Done, name: &str, value: String) {
        let Some((_, Some(given), _)) = self.holds.iter().find(|(known, ..)| known == name) else { return };
        mood.rows.retain(|(known, ..)| known != name);
        mood.rows.push((name.into(), format!("{given:?}"), value.clone()));
        done.row(&self.onrow, name, value);
    }

    fn save(&self, mood: &mut Mood, done: &mut Done, clicked: bool) {
        if !self.saveable(mood) {
            mood.wrong += 1;
            done.asks.push(Ask::Focus(format!("{}-field", self.id)));
            return;
        }
        let text = self.text(mood).trim().to_string();
        let text = if self.kind == Kind::Link { address(&text).unwrap_or(text) } else { text };
        done.tell(&self.onsave, text);
        if clicked {
            self.close_with(mood, "saved", done);
        } else {
            self.leave(mood, done, "saved");
        }
    }

    fn typed(&self, mood: &mut Mood, sign: char) {
        let mut text = self.text(mood);
        match sign {
            'c' => text.clear(),
            '<' => {
                text.pop();
            }
            '=' => {
                if let Some(value) = picks::sum(&text) {
                    text = write(value);
                }
            }
            _ => {
                let last = text.chars().last();
                let sums = |c: char| matches!(c, '+' | '*' | '/' | '-');
                if sums(sign) && last.is_some_and(sums) {
                    text.pop();
                }
                if text.len() < 60 {
                    text.push(sign);
                }
            }
        }
        mood.typed = Some(text);
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        match deed {
            Deed::Wake(saved) => {
                mood.live = true;
                if self.kind == Kind::Tour && self.open.as_ref().is_some_and(|(shown, _)| *shown) {
                    if saved.is_some() {
                        self.leave(mood, &mut done, "seen");
                    } else if let Some(Some(aim)) = self.aims.get(self.step(mood)) {
                        done.asks.push(Ask::See(aim.clone()));
                    }
                }
            }
            Deed::Opened => {
                mood.shown = true;
                mood.why = None;
                mood.sent = false;
                mood.page = None;
                mood.back = false;
                if self.kind == Kind::Tour {
                    let first = if self.at.is_some() { self.step(mood) } else { 0 };
                    self.go(mood, &mut done, first);
                }
                if let Some(into) = &self.enters {
                    done.asks.push(Ask::Focus(into.clone()));
                }
                done.run(&self.onopen);
            }
            Deed::Closed => {
                if mood.shown {
                    mood.shown = false;
                    let why = mood.why.take().unwrap_or("outside");
                    self.fresh(mood);
                    done.tell(&self.onclose, why);
                }
            }
            Deed::Why(why) => mood.why = Some(why),
            Deed::Key => match poke.key.as_str() {
                "Escape" if self.persistent && self.kind != Kind::Tour => {}
                "Escape" if self.kind == Kind::Tour => self.quit(mood, &mut done, "skipped", false),
                "Escape" if self.open.is_some() => self.leave(mood, &mut done, "escape"),
                "Escape" => {
                    mood.why = Some("escape");
                    mood.hushed = true;
                    done.asks.push(Ask::Focus(self.back.clone()));
                }
                "Tab" => mood.hushed = false,
                "ArrowRight" if self.kind == Kind::Tour && self.step(mood) + 1 < self.aims.len() => self.go(mood, &mut done, self.step(mood) + 1),
                "ArrowLeft" if self.kind == Kind::Tour && self.step(mood) > 0 => self.go(mood, &mut done, self.step(mood) - 1),
                _ => {}
            },
            Deed::Leave(why) => self.leave(mood, &mut done, why),
            Deed::Reborn(stamp) => {
                if mood.away && *stamp == mood.stamp {
                    mood.away = false;
                    mood.turn += 1;
                    mood.shown = false;
                    mood.sent = false;
                    let why = mood.why.take().unwrap_or("code");
                    done.tell(&self.onclose, why);
                    done.asks.push(Ask::Focus(self.back.clone()));
                }
            }
            Deed::Yes => {
                done.run(&self.onyes);
                mood.why = Some("yes");
            }
            Deed::No => {
                done.run(&self.onno);
                self.close_with(mood, "no", &mut done);
            }
            Deed::Retry => done.run(&self.onretry),
            Deed::Star(score) => mood.score = if mood.score == *score { 0 } else { (*score).min(5) },
            Deed::Type => {
                mood.typed = Some(poke.value.chars().take(LONGEST).collect());
                mood.wrong = 0;
            }
            Deed::Enter if poke.key == "Enter" => match self.kind {
                Kind::Calc => self.typed(mood, '='),
                Kind::Feedback if !poke.command => {}
                Kind::Feedback => return self.act(mood, &Deed::Send, poke),
                _ => self.save(mood, &mut done, false),
            },
            Deed::Enter => {}
            Deed::Save => self.save(mood, &mut done, true),
            Deed::Clear => {
                mood.typed = Some(String::new());
                done.asks.push(Ask::Focus(format!("{}-field", self.id)));
            }
            Deed::Send => {
                if mood.sent {
                    return done;
                }
                let text = self.text(mood).trim().to_string();
                if mood.score == 0 && text.is_empty() {
                    mood.wrong += 1;
                    return done;
                }
                if let Some(tell) = self.onsend.clone() {
                    let note = PopNote { score: mood.score, text };
                    done.calls.push(Box::new(move || tell(note)));
                }
                mood.sent = true;
                mood.stamp += 1;
                done.asks.push(Ask::Focus(self.id.clone()));
                done.later.push((THANKS, Deed::Leave("sent")));
            }
            Deed::Pick(name) => {
                mood.chosen = Some(vec![name.clone()]);
                done.tell(&self.onpick, name.clone());
                self.close_with(mood, "picked", &mut done);
            }
            Deed::Tick(name) => {
                let mut all = self.picked(mood);
                match all.iter().position(|one| one == name) {
                    Some(at) => {
                        all.remove(at);
                    }
                    None => all.push(name.clone()),
                }
                if self.kind == Kind::Columns {
                    let shown = self.order(mood).into_iter().filter(|one| all.contains(one)).collect();
                    done.list(&self.onfilter, shown);
                }
                mood.chosen = Some(all);
            }
            Deed::Reset => {
                mood.typed = None;
                mood.order = None;
                mood.chosen = Some(if self.kind == Kind::Columns { self.options.clone() } else { Vec::new() });
                done.list(&self.onfilter, self.picked(mood));
            }
            Deed::Apply => {
                let all = self.picked(mood);
                done.list(&self.onfilter, self.options.iter().filter(|one| all.contains(one)).cloned().collect());
                self.close_with(mood, "applied", &mut done);
            }
            Deed::Shift(at, way) => {
                let mut order = self.order(mood);
                let to = (*at as i32 + way).max(0) as usize;
                if *at < order.len() && to < order.len() && to != *at {
                    order.swap(*at, to);
                    let chosen = self.picked(mood);
                    done.asks.push(Ask::Focus(format!("{}-{}-{}", self.id, if *way < 0 { "up" } else { "down" }, to)));
                    done.list(&self.onfilter, order.iter().filter(|one| chosen.contains(one)).cloned().collect());
                    mood.order = Some(order);
                }
            }
            Deed::Day(day) => mood.day = (*day).min(self.days.len().saturating_sub(1)),
            Deed::Press(sign) => {
                self.typed(mood, *sign);
                if *sign == '=' {
                    done.tell(&self.onpick, self.text(mood));
                }
            }
            Deed::Copy(text) => done.asks.push(Ask::Copy(text.clone())),
            Deed::Copied(good) => {
                mood.copied = Some(*good);
                mood.stamp += 1;
                done.later.push((HUSH, Deed::Hush(mood.stamp)));
            }
            Deed::Hush(stamp) => {
                if *stamp == mood.stamp {
                    mood.copied = None;
                }
            }
            Deed::Rest => mood.hushed = false,
            Deed::Turn(way) => {
                let (now, all) = (self.step(mood), self.aims.len());
                if *way > 0 && now + 1 >= all {
                    self.quit(mood, &mut done, "done", true);
                } else {
                    self.go(mood, &mut done, (now as i32 + way).max(0) as usize);
                }
            }
            Deed::Goto(step) => self.go(mood, &mut done, *step),
            Deed::Row(name) => {
                if let Some((_, _, run)) = self.holds.iter().find(|(known, ..)| known == name) {
                    done.run(run);
                }
                match self.held(mood, name) {
                    Some(Hold::Switch(on)) => self.set(mood, &mut done, name, (!on).to_string()),
                    Some(_) => {}
                    None => {
                        done.row(&self.onrow, name, String::new());
                        self.close_with(mood, "picked", &mut done);
                    }
                }
            }
            Deed::Slide(name) => {
                if let Some(Hold::Slide(_, min, max)) = self.held(mood, name) {
                    self.set(mood, &mut done, name, write(within(poke.value.parse().unwrap_or(min), min, max)));
                }
            }
            Deed::Count(name, way) => {
                if let Some(Hold::Count(now, min, max)) = self.held(mood, name) {
                    let next = within(now + f64::from(*way), min, max);
                    if next != now {
                        self.set(mood, &mut done, name, write(next));
                    }
                }
            }
            Deed::Tell(text) => done.tell(&self.onpick, text.clone()),
            Deed::Quit(why) => self.quit(mood, &mut done, why, true),
            Deed::Drop => {
                done.tell(&self.onsave, "");
                self.close_with(mood, "removed", &mut done);
            }
            Deed::Page(to) => {
                let from = std::mem::replace(&mut mood.page, to.clone());
                mood.back = to.is_none();
                let into = to.as_ref().map(|_| format!("{}-back", self.id)).or_else(|| from.map(|from| format!("{}-to-{from}", self.id)));
                done.asks.extend(into.map(Ask::Focus));
            }
            Deed::Edge(to) => done.asks.push(Ask::Focus(to.clone())),
        }
        done
    }
}
