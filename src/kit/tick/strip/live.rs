use std::rc::Rc;

use super::super::{Act, Deeds, Engine, Mind, Part, Press, Slots};
use super::kinds::{known, Kind};
use super::paint::{paint, Ground, Paint, Wish, SKINS};
use super::place::{Place, Spot};
use super::{count, Banner, BannerLine, Memory, Net, Pulse};
use crate::kit::entry::Tell;
use crate::kit::sect::Run;
use crate::kit::sections::clock;
use crate::Num;

const SWIPE: f64 = 36.0;
const THANKS: u32 = 3600;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Close,
    Shut,
    Fold,
    Grow,
    Shrink,
    Key,
    Next,
    Back,
    Turn(usize),
    Halt,
    Hold,
    Lift,
    Copy,
    Do,
    Second,
    Type,
    Send,
    SendKey,
    Rate(String),
    More,
    Flip(String),
    Accept,
    Reject,
    Save,
    Again,
    Wait,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    pub open: bool,
    pub picks: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub small: bool,
    pub panel: bool,
    pub halt: bool,
    pub moved: bool,
    pub way: i8,
    pub from: usize,
    pub typed: String,
    pub wrong: bool,
    pub shakes: usize,
    pub done: bool,
    pub drafts: Vec<String>,
    pub wait: Option<f64>,
    pub left: u32,
    pub hold: Option<f64>,
}

pub struct Kit {
    pub p: Banner<()>,
    pub uid: String,
    pub kind: Option<&'static Kind>,
    pub spot: Spot,
    pub paint: Paint,
    pub skin: Option<&'static str>,
    pub memory: Memory,
}

fn mail(text: &str) -> bool {
    let text = text.trim();
    text.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty() && !host.contains('@') && !text.contains(char::is_whitespace) && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
    })
}

impl Kit {
    pub fn new<N>(p: Banner<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, slots) = p.bare();
        let consent = p.cookies.is_some();
        let usual = match p.pulse.as_ref().map(|pulse| pulse.net) {
            Some(Net::Back) => Some("online"),
            Some(Net::Lost | Net::Fine) => Some("offline"),
            _ if consent => Some("cookies"),
            _ => None,
        };
        let kind = p.kind.as_deref().or(usual).and_then(known);
        let spot = Spot::read(&p.look, consent, p.under.is_some());
        let skin = SKINS.iter().copied().find(|skin| p.look.has(skin));
        let calm = matches!(spot.place, Place::Float | Place::Card | Place::Corner | Place::Inline) || kind.is_some_and(|kind| kind.color == crate::Color::Default);
        let bare = p.look.color.is_none() && p.own.is_none();
        let color = match p.look.color {
            None if p.own.is_none() && !spot.stacked() => kind.map(|kind| kind.color).filter(|color| *color != crate::Color::Default && *color != crate::Color::Primary),
            given => given,
        };
        let mut paint = paint(&Wish {
            color,
            own: p.own,
            variant: p.look.variant,
            skin,
            neutral: bare && calm,
            pictured: p.photo.is_some() || p.video.is_some(),
            boxed: spot.boxed(),
            over: spot.above(),
            low: spot.low,
        });
        if spot.place == Place::Island && skin.is_none() {
            paint.ground = Ground::Night;
        }
        let memory = p.memory();
        (Kit { p, uid: uid.into(), kind, spot, paint, skin, memory }, slots)
    }

    pub fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    pub fn pulse(&self) -> Pulse {
        self.p.pulse.clone().unwrap_or_default()
    }

    pub fn now(&self) -> f64 {
        clock(self.p.pulse.as_ref().and_then(|pulse| pulse.clock.as_ref()).map_or(0.0, |clock| clock()))
    }

    pub fn lines(&self) -> &[BannerLine] {
        self.p.items.as_ref().map_or(&[], |items| &items.0)
    }

    pub fn at(&self, seat: &Seat) -> usize {
        seat.picks.first().and_then(|at| at.parse().ok()).unwrap_or(0).min(self.lines().len().saturating_sub(1))
    }

    pub fn consents(&self) -> bool {
        self.p.cookies.is_some()
    }

    pub fn grown(&self, seat: &Seat) -> bool {
        self.spot.place == Place::Island && !seat.picks.is_empty()
    }

    pub fn state(&self) -> &str {
        self.p.state.as_deref().map_or("", str::trim)
    }

    pub fn answered(&self, mood: &Mood) -> bool {
        mood.done || self.state() == "done"
    }

    pub fn ended(&self) -> bool {
        self.p.pulse.as_ref().is_some_and(Pulse::over)
    }

    pub fn shows(&self, seat: &Seat) -> bool {
        let Some(pulse) = &self.p.pulse else { return seat.open };
        seat.open && !pulse.waiting && !pulse.early() && !(pulse.over() && self.has("gone")) && pulse.net != Net::Fine
    }

    pub fn closes(&self) -> bool {
        (self.has("close") || self.p.remember.is_some()) && !(self.has("noclose") || self.has("fold") || self.consents())
    }

    pub fn root(&self) -> String {
        self.p.look.id.clone().unwrap_or_else(|| format!("{}-root", self.uid))
    }

    pub fn offers(&self) -> &'static str {
        self.kind.map_or("", |kind| kind.cta)
    }

    pub fn does(&self, act: &Act, set: &Option<Rc<dyn Fn(bool)>>, reload: &Run) -> Option<Run> {
        let Act::Strip(deed) = act else { return None };
        match (deed, set.clone(), self.p.onclose.clone()) {
            (Deed::Close | Deed::Shut, None, told) => told,
            (Deed::Close | Deed::Shut, Some(set), told) => Some(Rc::new(move || {
                set(false);
                if let Some(told) = &told {
                    told();
                }
            })),
            (Deed::Do, ..) => self.p.onaction.clone().or_else(|| self.reloads().then(|| Rc::clone(reload))),
            (Deed::Second, ..) => self.p.onsecond.clone(),
            _ => None,
        }
    }

    fn reloads(&self) -> bool {
        self.kind.is_some_and(|kind| kind.name == "update") && self.p.cta_href.is_none()
    }

    fn keep(&self, picks: &[String], deeds: &mut Deeds<Seat>) {
        if let (Some(save), Some(_)) = (self.p.pulse.as_ref().and_then(|pulse| pulse.save.clone()), &self.memory.key) {
            let text = self.memory.write(self.now(), picks);
            deeds.call(move || save(text));
        }
    }

    fn close(&self, seat: &Seat, deeds: &mut Deeds<Seat>) {
        self.keep(&seat.picks, deeds);
        run(&self.p.onclose, deeds);
        deeds.value = Some(Seat { open: false, ..seat.clone() });
    }

    fn turn(&self, mood: &mut Mood, seat: &Seat, to: usize, way: i8, deeds: &mut Deeds<Seat>) {
        let (now, all) = (self.at(seat), self.lines().len());
        let to = to % all.max(1);
        if to == now {
            return;
        }
        (mood.from, mood.way, mood.moved) = (now, way, true);
        deeds.value = Some(Seat { picks: vec![to.to_string()], ..seat.clone() });
        if let Some(bell) = self.p.onturn.clone() {
            deeds.call(move || bell(to));
        }
    }

    fn choose(&self, mood: &mut Mood, picks: Vec<String>, deeds: &mut Deeds<Seat>) {
        self.keep(&picks, deeds);
        let (memory, told) = (self.memory.clone(), picks.clone());
        deeds.call(move || memory.tell(&told));
        run(&self.p.onclose, deeds);
        (mood.panel, mood.moved) = (false, true);
        deeds.value = Some(Seat { open: false, picks });
        if self.p.again.is_some() {
            deeds.focus = Some(format!("{}-again", self.uid));
        }
    }

    fn finish(&self, mood: &mut Mood, seat: &Seat, answer: String, tell: &Option<Tell>, deeds: &mut Deeds<Seat>) {
        if let Some(tell) = tell.clone() {
            let answer = answer.clone();
            deeds.call(move || tell(answer));
        }
        let picks = vec![answer];
        self.keep(&picks, deeds);
        (mood.done, mood.moved) = (self.p.state.is_none(), true);
        deeds.value = Some(Seat { picks, ..seat.clone() });
        deeds.focus = Some(format!("{}-said", self.uid));
        if mood.done && self.closes() {
            deeds.later.push((THANKS, Act::Strip(Deed::Shut)));
        }
    }

    fn pause(&self, mood: &mut Mood, deeds: &mut Deeds<Seat>) {
        let left = mood.wait.map_or(0.0, |end| end - self.now());
        mood.left = count::seconds(left) as u32;
        match count::wake(left) {
            Some(next) => deeds.later.push((next, Act::Strip(Deed::Wait))),
            None => mood.wait = None,
        }
    }

    fn names(&self, all: bool) -> Vec<String> {
        self.p.cookies.iter().flat_map(|uses| &uses.0).filter(|one| all || one.always).map(|one| one.name.clone()).collect()
    }

    pub fn perform(&self, mood: &mut Mood, seat: &Seat, deed: &Deed, press: &Press) -> Deeds<Seat> {
        let mut deeds = Deeds::default();
        let near = |name: &str| Some(format!("{}-{name}", self.uid));
        let count = self.lines().len();
        match deed {
            Deed::Close | Deed::Shut => {
                if seat.open {
                    mood.moved = true;
                    self.close(seat, &mut deeds);
                    if *deed == Deed::Close && self.p.again.is_some() {
                        deeds.focus = near("again");
                    }
                }
            }
            Deed::Fold => {
                (mood.small, mood.moved) = (!mood.small, true);
                deeds.focus = near(if mood.small { "nub" } else { "fold" });
            }
            Deed::Grow => {
                mood.moved = true;
                deeds.value = Some(Seat { picks: vec!["yes".into()], ..seat.clone() });
                deeds.focus = near("shrink");
                run(&self.p.onopen, &mut deeds);
            }
            Deed::Shrink => {
                deeds.value = Some(Seat { picks: Vec::new(), ..seat.clone() });
                deeds.focus = near("pill");
            }
            Deed::Key if press.key == "Escape" => {
                if self.grown(seat) {
                    return self.perform(mood, seat, &Deed::Shrink, press);
                }
                if mood.panel {
                    mood.panel = false;
                    deeds.focus = near("more");
                } else if self.closes() && self.spot.above() {
                    return self.perform(mood, seat, &Deed::Close, press);
                }
            }
            Deed::Key if count < 2 || self.p.field.is_some() => {}
            Deed::Key => match press.key.as_str() {
                "ArrowRight" => return self.perform(mood, seat, &Deed::Next, press),
                "ArrowLeft" => return self.perform(mood, seat, &Deed::Back, press),
                _ => {}
            },
            Deed::Next => self.turn(mood, seat, self.at(seat) + 1, 1, &mut deeds),
            Deed::Back => self.turn(mood, seat, self.at(seat) + count.saturating_sub(1), -1, &mut deeds),
            Deed::Turn(to) => self.turn(mood, seat, *to, if *to < self.at(seat) { -1 } else { 1 }, &mut deeds),
            Deed::Halt => mood.halt = !mood.halt,
            Deed::Hold => mood.hold = (press.button == 0 && count > 1).then_some(press.page.0),
            Deed::Lift => {
                let by = mood.hold.take().map_or(0.0, |from| press.page.0 - from);
                if by.abs() > SWIPE {
                    return self.perform(mood, seat, if by < 0.0 { &Deed::Next } else { &Deed::Back }, press);
                }
            }
            Deed::Copy => {
                if let (Some(copy), Some(code)) = (self.pulse().copy, self.p.code.clone()) {
                    deeds.call(move || copy(code));
                }
            }
            Deed::Do => {
                if let Some(seconds) = self.p.wait.map(Num::get).filter(|seconds| *seconds > 0.0) {
                    if mood.wait.is_some() {
                        return deeds;
                    }
                    mood.wait = Some(self.now() + seconds * 1000.0);
                    self.pause(mood, &mut deeds);
                }
                match (&self.p.onaction, self.p.pulse.as_ref().and_then(|pulse| pulse.reload.clone())) {
                    (None, Some(reload)) if self.reloads() => deeds.call(move || reload()),
                    (told, _) => run(told, &mut deeds),
                }
            }
            Deed::Second => run(&self.p.onsecond, &mut deeds),
            Deed::Wait => self.pause(mood, &mut deeds),
            Deed::Type => (mood.typed, mood.wrong) = (press.value.clone(), false),
            Deed::SendKey if press.key == "Enter" => return self.perform(mood, seat, &Deed::Send, press),
            Deed::SendKey => {}
            Deed::Send => {
                if self.state() == "busy" {
                    return deeds;
                }
                if mail(&mood.typed) {
                    let answer = mood.typed.trim().to_string();
                    self.finish(mood, seat, answer, &self.p.onsend, &mut deeds);
                } else {
                    (mood.wrong, mood.shakes) = (true, mood.shakes + 1);
                    deeds.focus = near("field");
                }
            }
            Deed::Rate(answer) => self.finish(mood, seat, answer.clone(), &self.p.onrate, &mut deeds),
            Deed::More => {
                (mood.panel, mood.moved) = (!mood.panel, true);
                if mood.panel {
                    mood.drafts = seat.picks.clone();
                    run(&self.p.onopen, &mut deeds);
                }
            }
            Deed::Flip(name) => {
                if mood.drafts.contains(name) {
                    mood.drafts.retain(|one| one != name);
                } else {
                    mood.drafts.push(name.clone());
                }
            }
            Deed::Accept => self.choose(mood, self.names(true), &mut deeds),
            Deed::Reject => self.choose(mood, self.names(false), &mut deeds),
            Deed::Save => {
                let picks = self.names(true).into_iter().filter(|name| mood.drafts.contains(name) || self.names(false).contains(name)).collect();
                self.choose(mood, picks, &mut deeds);
            }
            Deed::Again => {
                (mood.panel, mood.moved) = (self.consents(), true);
                mood.drafts = seat.picks.clone();
                deeds.value = Some(Seat { open: true, ..seat.clone() });
                deeds.focus = if self.consents() { near("save") } else { Some(self.root()) };
                run(&self.p.onopen, &mut deeds);
            }
        }
        deeds
    }
}

fn run(told: &Option<Run>, deeds: &mut Deeds<Seat>) {
    if let Some(told) = told.clone() {
        deeds.call(move || told());
    }
}

impl Engine for Kit {
    type Value = Seat;

    fn act(&self, mind: &mut Mind, value: &Seat, act: &Act, press: &Press) -> Deeds<Seat> {
        match act {
            Act::Strip(deed) => self.perform(&mut mind.strip, value, deed, press),
            _ => Deeds::default(),
        }
    }

    fn draw<N>(&self, mind: &Mind, value: &Seat, slots: Slots<N>) -> Part<N> {
        self.whole(value, &mind.strip, true, slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        None
    }

    fn save(&self, _: &Mind, _: &Seat) -> String {
        String::new()
    }

    fn load(&self, _: &mut Mind, _: &str) -> Seat {
        Seat { open: true, picks: Vec::new() }
    }

    fn feels(&self) -> (bool, bool) {
        (false, false)
    }
}
