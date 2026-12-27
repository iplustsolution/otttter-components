use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::flow::{group_of, lane_sort, movers, scene, Aim, Rule, Scene, Sieve};
use super::item::{level, level_name, named_lanes, quick, tasklane, CardLabel, CardPerson, Deck, KanbanCard, KanbanCards, KanbanLane, KanbanMove, KanbanNews};
use super::{kanban_focus, Extra, Kanban};
use crate::kit::data::{page_when, MANY_ROWS};
use crate::kit::picker::Date;
use crate::kit::short_hash;
use crate::kit::tick::plural;
use crate::{Color, Num, Strs};

const PAGE: usize = 100;
const LIFT: f64 = 4.0;
const SWIPE: f64 = 48.0;
const LAND: u32 = 340;
const GLIDE: u32 = 420;
const SHUT: u32 = 240;
const NOTE: u32 = 7000;
const EDGE: f64 = 56.0;
const WINDOW: &str = "page";
const PULL: f64 = 12.0;
const STUCK: u8 = 20;
const PAST: usize = 100;
const GLIDERS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    Open,
    Edit,
    Duplicate,
    Copy,
    Link,
    Pick,
    Top,
    Bottom,
    Lane(String),
    Rank(u8),
    Person(String),
    Label(String),
    Archive,
    Delete,
    Own(usize),
    Rename(String),
    Fold(String),
    Add(String, bool),
    Order(String, Option<String>),
    Every(String),
    Empty(String),
    Shift(String, bool),
    Drop(String),
    Group(Option<String>),
    Sort(Option<String>),
    View(String),
    Only(String, String),
    All,
    Set(String, Field, String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Card(String),
    Lane(String),
    Group,
    Sort,
    View,
    Filter,
    Move,
    Set(String, Field),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Draft {
    Add(String, String, bool),
    Title(String),
    Lane(String),
    NewLane,
    Step(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Title,
    Text,
    Lane,
    Priority,
    Due,
    Points,
    Blocked,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>),
    Outside,
    Lost,
    Copied(bool, String),
    Press(String, bool),
    Field(String, String),
    Head(String),
    Move,
    Up,
    Cancel,
    Half(String, bool),
    Over(String, String, bool),
    Stay,
    Net,
    Zone(&'static str),
    Edge(String, i8),
    Roll(u32),
    Still(u32),
    Landed(u32),
    Closed(u32),
    Glided(u32),
    Calm(u32),
    Start(String),
    End,
    Dropped,
    Stop(usize),
    Key,
    Out,
    Do(Job),
    Menu(What, bool),
    Hot(usize),
    Shut,
    Find,
    Only(String, String),
    Wipe,
    Fold(String),
    FoldGroup(String),
    More(String),
    Show(String),
    Close,
    Opened,
    PanelKey,
    Steps(String),
    Tick(String, usize),
    Untick(String, usize),
    Vote(String),
    Pick(String),
    Clear,
    Write(Draft),
    Typed,
    TypeKey,
    TypeOut,
    Save(String, Field),
    FieldKey(String, Field),
    Step(String, bool),
    Month(i32),
    Undo,
    Redo,
    Hush(u32),
    Hold(bool),
    Shift(String, Way),
    Go(String),
    Retry,
    Help,
    Scrolled(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asks {
    Copy(String, String),
    Focus(String),
    Select(String),
    See(String, String),
    Still(String),
    Roll(f64),
}

#[derive(Clone, Debug, Default)]
pub struct Poke {
    pub key: String,
    pub value: String,
    pub shift: bool,
    pub alt: bool,
    pub command: bool,
    pub button: i32,
    pub buttons: i32,
    pub at: (f64, f64),
    pub inner: (f64, f64),
    pub scroll: (f64, f64),
    pub finger: bool,
    pub view: (f64, f64),
    pub roll: (f64, f64),
}

#[derive(Default)]
pub struct Done {
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub asks: Vec<Asks>,
    pub later: Vec<(u32, Deed)>,
    pub tone: Option<f64>,
}

impl Done {
    fn call(&mut self, run: impl FnOnce() + 'static) {
        self.calls.push(Box::new(run));
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Press {
    pub id: String,
    pub lane: bool,
    pub grip: bool,
    pub at: (f64, f64),
    pub grab: (f64, f64),
    pub shift: bool,
    pub command: bool,
    pub sweep: Option<(String, String)>,
    pub over: Option<Deed>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub ids: Vec<String>,
    pub at: (f64, f64),
    pub grab: (f64, f64),
    pub grip: bool,
    pub aim: Aim,
    pub home: Aim,
    pub still: bool,
    pub native: bool,
    pub keys: bool,
    pub tilt: f64,
    pub zone: Option<&'static str>,
    pub edge: Option<Edge>,
    pub no: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub name: String,
    pub way: i8,
    pub to: f64,
    rim: f64,
    stuck: u8,
}

impl Edge {
    fn new(name: &str, way: i8, rim: f64) -> Edge {
        Edge { name: name.to_string(), way, to: 0.0, rim, stuck: 0 }
    }

    fn along(&self, at: (f64, f64)) -> f64 {
        if self.name.is_empty() {
            at.0
        } else {
            at.1
        }
    }

    fn left(&mut self, at: (f64, f64)) -> bool {
        let deeper = (self.along(at) - self.rim) * f64::from(self.way);
        if deeper > 0.0 {
            self.rim = self.along(at);
        }
        self.name != WINDOW && deeper < -PULL
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LaneDrag {
    pub id: String,
    pub from: usize,
    pub to: usize,
    pub at: (f64, f64),
    pub grab: (f64, f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Land {
    pub ids: Vec<String>,
    pub at: (f64, f64),
    pub gone: bool,
    pub stamp: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Glider {
    pub id: String,
    pub from: Aim,
    pub top: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub what: What,
    pub at: Option<(f64, f64)>,
    pub up: bool,
    pub hot: usize,
    pub day: Option<Date>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: String,
    pub undo: bool,
    pub bad: bool,
    pub stamp: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub deck: Deck,
    pub lanes: Option<Vec<KanbanLane>>,
    pub said: String,
}

#[derive(Clone, Debug)]
pub struct Seen(pub Rc<KanbanCards>);

impl PartialEq for Seen {
    fn eq(&self, other: &Seen) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub warm: bool,
    pub stamp: u32,
    pub deck: Option<Deck>,
    pub seen: Option<Seen>,
    pub lanes: Option<Vec<KanbanLane>>,
    pub lanes_seen: Vec<KanbanLane>,
    pub past: Vec<Step>,
    pub next: Vec<Step>,
    pub trail: Vec<(String, Aim)>,
    pub lost: Vec<String>,
    pub active: Option<String>,
    pub keyed: bool,
    pub chosen: Vec<String>,
    pub anchor: Option<String>,
    pub press: Option<Press>,
    pub drag: Option<Drag>,
    pub lane_drag: Option<LaneDrag>,
    pub shut: Vec<(Aim, u32, Vec<String>)>,
    pub land: Option<Land>,
    pub glide: Vec<Glider>,
    pub glided: u32,
    pub sieve: Option<Sieve>,
    pub group: Option<Option<String>>,
    pub sort: Option<Option<String>>,
    pub view: Option<String>,
    pub folded: Option<Vec<String>>,
    pub shut_groups: Vec<String>,
    pub opened: Vec<String>,
    pub pages: HashMap<String, usize>,
    pub menu: Option<Menu>,
    pub panel: Option<String>,
    pub opening: bool,
    pub slips: u32,
    pub help: bool,
    pub draft: Option<(Draft, String)>,
    pub note: Option<Note>,
    pub held: bool,
    pub said: String,
    pub shake: (u32, Vec<String>),
    pub flash: Vec<String>,
    pub party: Option<(String, u32)>,
    pub voted: Vec<String>,
}

#[derive(Clone, Default)]
pub struct Cache(Rc<Shelf>);

type Settled = (Rc<KanbanCards>, Vec<KanbanLane>, Deck);

#[derive(Default)]
struct Shelf {
    raw: RefCell<Option<Rc<KanbanCards>>>,
    settled: RefCell<Option<Settled>>,
    rolls: RefCell<HashMap<String, (f64, f64)>>,
    still: Cell<bool>,
}

pub struct Kit {
    pub p: Kanban<()>,
    pub uid: String,
    pub id: String,
    pub lanes: Vec<KanbanLane>,
    pub today: Option<Date>,
    pub given: Rc<KanbanCards>,
    pub cache: Cache,
    face: String,
}

fn drawn(at: Aim, set: &[String]) -> Aim {
    Aim { before: at.before.filter(|id| !set.contains(id)), ..at }
}

impl Kit {
    pub fn new<N>(p: Kanban<N>, uid: &str, cache: Cache) -> (Kit, Extra<N>) {
        let (mut p, extra) = p.split();
        let fresh = match &p.data {
            Some(both) => (both.get)(),
            None => p.cards.take().unwrap_or_default(),
        };
        let given = {
            let mut raw = cache.0.raw.borrow_mut();
            match raw.as_ref().filter(|old| ***old == fresh) {
                Some(old) => Rc::clone(old),
                None => Rc::clone(raw.insert(Rc::new(fresh))),
            }
        };
        let lanes = named_lanes(p.lanes.take().unwrap_or_default().0, given.rows());
        let id = p.look.id.take().unwrap_or_else(|| format!("kanban-{uid}"));
        let today = p.today.as_deref().and_then(Date::parse);
        let face = p.face();
        (Kit { p, uid: uid.to_string(), id, lanes, today, given, cache, face }, extra)
    }

    pub fn same(&self, other: &Kit) -> bool {
        self.face == other.face && Rc::ptr_eq(&self.given, &other.given) && self.lanes == other.lanes
    }

    pub fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    pub fn wait(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub fn frozen(&self) -> bool {
        self.p.readonly.unwrap_or_else(|| self.has("readonly")) || self.wait()
    }

    pub fn can(&self, word: &str) -> bool {
        let looks = matches!(word, "search" | "filter" | "people" | "group" | "sort" | "views" | "open" | "menu" | "help");
        (self.has("pro") || self.has(word)) && (looks || !self.frozen())
    }

    pub fn tall(&self) -> Option<f64> {
        self.p.height.map(Num::get).filter(|tall| *tall > 0.0).or_else(|| self.has("tall").then_some(32.0))
    }

    pub fn all_lanes(&self, mood: &Mood) -> Vec<KanbanLane> {
        mood.lanes.clone().filter(|_| mood.lanes_seen == self.lanes).unwrap_or_else(|| self.lanes.clone())
    }

    pub fn shown_lanes(&self, mood: &Mood) -> Vec<KanbanLane> {
        self.all_lanes(mood).into_iter().filter(|lane| !lane.has("gone")).collect()
    }

    fn store(&self, mood: &Mood) -> Vec<KanbanLane> {
        let now = self.all_lanes(mood);
        let more = now.into_iter().filter(|lane| !self.lanes.iter().any(|known| known.id == lane.id));
        self.lanes.iter().cloned().chain(more).collect()
    }

    fn given(&self) -> Rc<KanbanCards> {
        self.cache.0.raw.borrow().clone().unwrap_or_else(|| Rc::clone(&self.given))
    }

    fn settled(&self, mood: &Mood) -> Deck {
        let given = self.given();
        let lanes = self.store(mood);
        let mut settled = self.cache.0.settled.borrow_mut();
        if let Some((_, _, deck)) = settled.as_ref().filter(|(raw, known, _)| Rc::ptr_eq(raw, &given) && *known == lanes) {
            return deck.clone();
        }
        let deck = (*given).clone().settle(&lanes);
        *settled = Some((given, lanes, deck.clone()));
        deck
    }

    pub fn late(&self, mood: &Mood) -> bool {
        mood.live && mood.seen.as_ref().map_or(true, |seen| !Rc::ptr_eq(&seen.0, &self.given()) && *seen.0 != *self.given())
    }

    pub fn lost(&self, mood: &Mood) -> bool {
        mood.live && self.p.failed.as_ref().map_or(!mood.lost.is_empty(), |failed| failed.0 != mood.lost)
    }

    pub fn deck(&self, mood: &Mood) -> Deck {
        mood.deck.clone().unwrap_or_else(|| self.settled(mood))
    }

    pub fn group(&self, mood: &Mood) -> Option<String> {
        mood.group.clone().unwrap_or_else(|| self.p.group.clone()).filter(|name| !name.is_empty() && name != "none")
    }

    pub fn sort(&self, mood: &Mood) -> Option<String> {
        mood.sort.clone().unwrap_or_else(|| self.p.sort.clone()).filter(|name| !name.is_empty() && name != "manual")
    }

    pub fn sieve(&self, mood: &Mood) -> Sieve {
        mood.sieve.clone().unwrap_or_else(|| Sieve { find: self.p.find.clone().unwrap_or_default(), picks: self.p.only.as_ref().map(|only| only.0.clone()).unwrap_or_default() })
    }

    pub fn lay(&self, mood: &Mood) -> String {
        mood.view.clone().or_else(|| self.p.layout.clone()).unwrap_or_else(|| "board".into())
    }

    pub fn scene(&self, mood: &Mood, deck: &Deck) -> Scene {
        let (sieve, group, sort) = (self.sieve(mood), self.group(mood), self.sort(mood));
        scene(deck, &self.shown_lanes(mood), &Rule { sieve: &sieve, group: group.as_deref(), sort: sort.as_deref(), today: self.today })
    }

    pub fn is_folded(&self, mood: &Mood, lane: &KanbanLane, empty: bool) -> bool {
        match &mood.folded {
            Some(folded) => folded.contains(&lane.id) || (lane.has("tidy") && empty && !folded.contains(&format!("+{}", lane.id))),
            None => lane.has("folded") || (lane.has("tidy") && empty),
        }
    }

    pub fn step(&self, total: usize, whole: usize, live: bool) -> usize {
        let many = live && self.p.page_size.is_none() && whole > MANY_ROWS && total > PAGE;
        page_when(self.p.page_size, total, live).or(many.then_some(PAGE)).unwrap_or(total)
    }

    pub fn shown(&self, mood: &Mood, cell: &str, total: usize, whole: usize) -> usize {
        let pages = mood.pages.get(cell).copied().unwrap_or(1);
        self.step(total, whole, mood.live).saturating_mul(pages).min(total)
    }

    pub fn card_id(&self, id: &str) -> String {
        format!("{}-c-{}", self.id, short_hash(id))
    }

    pub fn host(&self) -> String {
        format!("{}-keys", self.id)
    }

    pub fn roll(&self, name: &str) -> (f64, f64) {
        self.cache.0.rolls.borrow().get(name).copied().unwrap_or_default()
    }

    pub fn people(&self, deck: &Deck) -> Vec<CardPerson> {
        let mut all: Vec<CardPerson> = Vec::new();
        for person in deck.0.iter().flat_map(|card| card.people.iter()) {
            match all.iter_mut().find(|known| known.name == person.name) {
                Some(known) if known.image.is_none() => known.image = person.image.clone(),
                Some(_) => {}
                None => all.push(person.clone()),
            }
        }
        for name in self.p.team.iter().flat_map(Strs::iter) {
            if !all.iter().any(|known| known.name == *name) {
                all.push(CardPerson::from(name));
            }
        }
        all
    }

    pub fn labels(&self, deck: &Deck) -> Vec<CardLabel> {
        let mut all: Vec<CardLabel> = self.p.labels.iter().flat_map(|notes| notes.0.iter()).map(|(name, color)| CardLabel { name: name.clone(), color: Some(Color::from(color.as_str())) }).collect();
        for label in deck.0.iter().flat_map(|card| card.labels.iter()) {
            match all.iter_mut().find(|known| known.name == label.name) {
                Some(known) if known.color.is_none() => known.color = label.color,
                Some(_) => {}
                None => all.push(label.clone()),
            }
        }
        all
    }

    pub fn paint(&self, label: &CardLabel) -> Color {
        let known = self.p.labels.iter().flat_map(|notes| notes.0.iter()).find(|(name, _)| *name == label.name).map(|(_, color)| Color::from(color.as_str()));
        label.color.or(known).unwrap_or_else(|| Color::from_text(&label.name))
    }

    pub fn save(&self, mood: &Mood) -> String {
        if self.p.remember.is_none() || !mood.live {
            return String::new();
        }
        let mut out: Vec<String> = Vec::new();
        let mut line = |name: &str, parts: &[&str]| out.push(format!("{name}\t{}", parts.join("\t").replace('\n', " ")));
        if let Some(folded) = &mood.folded {
            line("fold", &folded.iter().map(String::as_str).collect::<Vec<_>>());
        }
        if !mood.shut_groups.is_empty() {
            line("shut", &mood.shut_groups.iter().map(String::as_str).collect::<Vec<_>>());
        }
        if let Some(group) = &mood.group {
            line("group", &[group.as_deref().unwrap_or("none")]);
        }
        if let Some(sort) = &mood.sort {
            line("sort", &[sort.as_deref().unwrap_or("manual")]);
        }
        if let Some(view) = &mood.view {
            line("view", &[view]);
        }
        if let Some(sieve) = &mood.sieve {
            for (field, value) in &sieve.picks {
                line("only", &[field, value]);
            }
        }
        if self.p.data.is_none() && !mood.past.is_empty() || mood.trail.iter().any(|(id, _)| id.is_empty()) {
            for card in self.deck(mood).0.iter() {
                line("card", &[&card.id, &card.lane]);
            }
        }
        out.join("\n")
    }

    fn load(&self, mood: &mut Mood, text: &str) {
        let lanes = self.all_lanes(mood);
        let mut order: Vec<(String, String)> = Vec::new();
        for line in text.lines() {
            let mut parts = line.split('\t');
            let name = parts.next().unwrap_or_default();
            let rest: Vec<String> = parts.filter(|part| !part.is_empty()).map(str::to_string).collect();
            let first = rest.first().cloned();
            match (name, first) {
                ("fold", _) => mood.folded = Some(rest),
                ("shut", _) => mood.shut_groups = rest,
                ("group", Some(field)) => mood.group = Some(Some(field).filter(|field| field != "none")),
                ("sort", Some(field)) => mood.sort = Some(Some(field).filter(|field| field != "manual")),
                ("view", Some(view)) => mood.view = Some(view),
                ("only", Some(field)) => mood.sieve.get_or_insert_with(Sieve::default).picks.push((field, rest.get(1).cloned().unwrap_or_default())),
                ("card", Some(id)) => order.push((id, rest.get(1).cloned().unwrap_or_default())),
                _ => {}
            }
        }
        if order.is_empty() || self.p.data.is_some() {
            return;
        }
        let deck = self.deck(mood);
        let places: HashMap<&str, usize> = order.iter().enumerate().map(|(at, (id, _))| (id.as_str(), at)).collect();
        let mut cards: Vec<Rc<KanbanCard>> = (*deck.0).clone();
        for card in &mut cards {
            let saved = places.get(card.id.as_str()).map(|at| &order[*at].1).filter(|lane| **lane != card.lane && lanes.iter().any(|known| known.id == **lane));
            if let Some(lane) = saved {
                Rc::make_mut(card).lane = lane.clone();
            }
        }
        cards.sort_by_key(|card| places.get(card.id.as_str()).copied().unwrap_or(usize::MAX));
        mood.deck = Some(Deck::new(cards));
        mood.trail.push((String::new(), Aim::default()));
    }

    fn write(&self, mood: &mut Mood, done: &mut Done, deck: Deck) {
        let lanes = self.store(mood);
        if let Some(both) = &self.p.data {
            let echo = Rc::new((both.echo)(&deck, &lanes));
            *self.cache.0.raw.borrow_mut() = Some(Rc::clone(&echo));
            mood.seen = Some(Seen(echo));
            let (set, new) = (Rc::clone(&both.set), deck.clone());
            done.call(move || set(&new, &lanes));
        }
        mood.deck = Some(deck);
    }

    fn stamp(&self, mood: &mut Mood) -> u32 {
        mood.stamp = mood.stamp.wrapping_add(1);
        mood.stamp
    }

    fn tell(&self, mood: &mut Mood, done: &mut Done, text: impl Into<String>, undo: bool, bad: bool) {
        let stamp = self.stamp(mood);
        let text = text.into();
        mood.said = text.clone();
        mood.held = false;
        mood.note = Some(Note { text, undo, bad, stamp });
        done.later.push((NOTE, Deed::Hush(stamp)));
    }

    fn refuse(&self, mood: &mut Mood, done: &mut Done, ids: Vec<String>, why: String) {
        let stamp = self.stamp(mood);
        mood.shake = (stamp, ids);
        done.later.push((600, Deed::Calm(stamp)));
        self.tell(mood, done, why, false, true);
        done.tone = Some(160.0);
    }

    fn commit(&self, mood: &mut Mood, done: &mut Done, deck: Deck, said: impl Into<String>) {
        let step = Step { deck: self.deck(mood), lanes: mood.lanes.clone(), said: said.into() };
        mood.past.push(step);
        if mood.past.len() > PAST {
            mood.past.remove(0);
        }
        mood.next.clear();
        self.write(mood, done, deck);
    }

    fn glide(&self, mood: &mut Mood, done: &mut Done, old: &Scene, lanes: &[KanbanLane], only: Option<&[String]>) {
        let deck = self.deck(mood);
        let new = self.scene(mood, &deck);
        let moved: Vec<String> = movers(old, &new).into_iter().filter(|id| only.map_or(true, |only| only.contains(id))).collect();
        if moved.is_empty() || moved.len() > GLIDERS || new.cells.first().map_or(0, Vec::len) != lanes.len() {
            return;
        }
        let mine = self.shown_lanes(mood);
        let reach = |scene: &Scene, id: &str| {
            let (row, col, at) = scene.find(id)?;
            let cell = &scene.cells[row][col];
            (at < self.shown(mood, &cell_key(&lanes[col].id, &scene.groups[row]), cell.cards.len(), deck.0.len())).then_some(())
        };
        let gliders: Vec<Glider> = moved
            .iter()
            .filter(|id| reach(old, id).is_some() && reach(&new, id).is_some())
            .filter_map(|id| {
                let from = old.spot(lanes, id, &moved)?;
                let from = if new.groups.contains(&from.group) && mine.iter().any(|lane| lane.id == from.lane) { from } else { return None };
                let from = Aim { before: from.before.filter(|before| new.find(before).is_some_and(|(row, col, _)| new.groups[row] == from.group && mine[col].id == from.lane)), ..from };
                let top = self.roll(&from.lane).1;
                Some(Glider { id: id.clone(), from, top })
            })
            .collect();
        let stamp = self.stamp(mood);
        mood.glide = gliders;
        mood.glided = stamp;
        done.later.push((GLIDE, Deed::Glided(stamp)));
    }

    pub fn why(&self, mood: &Mood, deck: &Deck, ids: &[String], lane: &str, place: usize, before: Option<&str>) -> Option<String> {
        let lanes = self.all_lanes(mood);
        let to = lanes.iter().find(|known| known.id == lane)?;
        let cards: Vec<&Rc<KanbanCard>> = ids.iter().filter_map(|id| deck.find(id)).collect();
        if let Some(card) = cards.iter().find(|card| card.has("locked")) {
            return Some(format!("{} is locked", card.title));
        }
        let coming: Vec<&&Rc<KanbanCard>> = cards.iter().filter(|card| card.lane != lane).collect();
        let own = |text: String| Some(to.why.clone().unwrap_or(text));
        if !coming.is_empty() {
            if to.has("locked") {
                return own(format!("{} is locked", to.title));
            }
            for card in &coming {
                let Some(from) = lanes.iter().find(|known| known.id == card.lane) else { continue };
                if from.has("locked") {
                    return Some(format!("{} is locked", from.title));
                }
                if from.to.as_ref().is_some_and(|names| !names.iter().any(|name| to.is(name))) {
                    return Some(from.why.clone().unwrap_or_else(|| format!("Cards leave {} only to {}", from.title, from.to.clone().unwrap_or_default().join(" or "))));
                }
                if to.from.as_ref().is_some_and(|names| !names.iter().any(|name| from.is(name))) {
                    return own(format!("{} takes cards only from {}", to.title, to.from.clone().unwrap_or_default().join(" or ")));
                }
            }
            let have = deck.0.iter().filter(|card| card.lane == lane).count();
            if let Some(limit) = to.limit.filter(|limit| to.has("strict") && have + coming.len() > *limit as usize) {
                return own(format!("{} is full: {limit} cards at most", to.title));
            }
        }
        let check = self.p.check.as_ref()?;
        let first = cards.first()?;
        check(&KanbanMove { card: first.id.clone(), from: first.lane.clone(), to: lane.to_string(), place, before: before.unwrap_or_default().to_string(), cards: ids.to_vec() })
    }

    fn place_of(&self, deck: &Deck, ids: &[String], aim: &Aim) -> usize {
        let mut place = 0;
        for card in deck.0.iter().filter(|card| card.lane == aim.lane && !ids.contains(&card.id)) {
            if Some(&card.id) == aim.before.as_ref() {
                break;
            }
            place += 1;
        }
        place
    }

    fn send(&self, mood: &mut Mood, done: &mut Done, ids: &[String], aim: &Aim, note: bool) -> bool {
        let deck = self.deck(mood);
        let lanes = self.all_lanes(mood);
        let place = self.place_of(&deck, ids, aim);
        if let Some(why) = self.why(mood, &deck, ids, &aim.lane, place, aim.before.as_deref()) {
            self.refuse(mood, done, ids.to_vec(), why);
            return false;
        }
        let group = self.group(mood);
        let field = group.clone();
        let wanted = aim.group.clone();
        let new = deck.place(ids, &aim.lane, aim.before.as_deref(), &|card| {
            if let Some(field) = &field {
                let own = group_of(card, Some(field));
                if own != wanted {
                    card.put(field, &own, &wanted);
                }
            }
        });
        if new == deck {
            return true;
        }
        let before = self.scene(mood, &deck);
        let name = |id: &str| lanes.iter().find(|lane| lane.id == id).map(|lane| lane.title.clone()).unwrap_or_default();
        let Some(first) = ids.first().and_then(|id| deck.find(id)).cloned() else { return false };
        let what = if ids.len() == 1 { first.title.clone() } else { plural(ids.len(), "card", "cards") };
        let total = new.0.iter().filter(|card| card.lane == aim.lane).count();
        let at = new.0.iter().filter(|card| card.lane == aim.lane).position(|card| card.id == first.id).unwrap_or(0);
        for id in ids {
            let spot = before.spot(&self.shown_lanes(mood), id, ids);
            mood.trail.retain(|(known, _)| known != id);
            mood.trail.extend(spot.map(|aim| (id.clone(), aim)));
        }
        self.commit(mood, done, new.clone(), format!("Moved {what}"));
        let said = format!("Moved {what} to {}, {} of {total}", name(&aim.lane), at + 1);
        if note {
            self.tell(mood, done, said, self.can("undo"), false);
        } else {
            mood.said = said;
        }
        let ends = lanes.iter().any(|lane| lane.id == aim.lane && lane.has("done")) && first.lane != aim.lane;
        if ends && self.has("party") {
            let stamp = self.stamp(mood);
            mood.party = Some((aim.lane.clone(), stamp));
            done.later.push((1100, Deed::Calm(stamp)));
        }
        done.tone = Some(if ends { 660.0 } else { 440.0 });
        self.reach(mood, &first.id);
        if let Some(tell) = self.p.onmove.clone() {
            let step = KanbanMove { card: first.id.clone(), from: first.lane.clone(), to: aim.lane.clone(), place: at, before: aim.before.clone().unwrap_or_default(), cards: ids.to_vec() };
            done.call(move || tell(step));
        }
        true
    }

    fn reach(&self, mood: &mut Mood, id: &str) {
        let deck = self.deck(mood);
        let scene = self.scene(mood, &deck);
        let Some((row, col, at)) = scene.find(id) else { return };
        let lanes = self.shown_lanes(mood);
        let key = cell_key(&lanes[col].id, &scene.groups[row]);
        let total = scene.cells[row][col].cards.len();
        while at >= self.shown(mood, &key, total, deck.0.len()) {
            *mood.pages.entry(key.clone()).or_insert(1) += 1;
        }
    }

    fn picked(&self, mood: &Mood, id: &str) -> Vec<String> {
        if mood.chosen.iter().any(|chosen| chosen == id) {
            let order = self.scene(mood, &self.deck(mood)).order();
            return order.into_iter().filter(|id| mood.chosen.contains(id)).collect();
        }
        vec![id.to_string()]
    }

    fn lift(&self, mood: &mut Mood, done: &mut Done, id: &str, at: (f64, f64), grab: (f64, f64), way: (bool, bool, bool)) {
        let (grip, native, keys) = way;
        let deck = self.deck(mood);
        let Some(card) = deck.find(id).cloned() else { return };
        if card.has("locked") {
            mood.press = None;
            self.refuse(mood, done, vec![id.to_string()], format!("{} is locked", card.title));
            return;
        }
        let ids = self.picked(mood, id);
        let scene = self.scene(mood, &deck);
        let Some(home) = scene.spot(&self.shown_lanes(mood), id, &ids) else { return };
        self.stamp(mood);
        mood.menu = None;
        mood.land = None;
        mood.glide.clear();
        mood.shut.clear();
        mood.said = format!("Picked up {}. Use the arrow keys to move it, space to drop it, escape to leave it", card.title);
        mood.active = Some(id.to_string());
        let ids = std::iter::once(id.to_string()).chain(ids.into_iter().filter(|other| other != id)).collect();
        mood.drag = Some(Drag { ids, at, grab, grip, aim: home.clone(), home, still: true, native, keys, tilt: 0.0, zone: None, edge: None, no: None });
        done.tone = Some(330.0);
    }

    fn aim(&self, mood: &mut Mood, done: &mut Done, aim: Aim) {
        let Some(mut drag) = mood.drag.take() else { return };
        let deck = self.deck(mood);
        let lanes = self.shown_lanes(mood);
        let sort = self.sort(mood);
        let sorted = lanes.iter().find(|lane| lane.id == aim.lane).and_then(|lane| lane_sort(lane, sort.as_deref())).map(str::to_string);
        let aim = match (sorted, drag.ids.first().and_then(|id| deck.find(id))) {
            (Some(sort), Some(card)) => {
                let scene = self.scene(mood, &deck);
                let row = scene.groups.iter().position(|name| *name == aim.group).unwrap_or(0);
                let col = lanes.iter().position(|lane| lane.id == aim.lane).unwrap_or(0);
                let after = scene.cells[row][col].cards.iter().filter(|other| !drag.ids.contains(&other.id)).find(|other| super::flow::compare(&sort, card, other) == std::cmp::Ordering::Less);
                Aim { before: after.map(|card| card.id.clone()), ..aim }
            }
            _ => aim,
        };
        drag.zone = None;
        drag.edge = drag.edge.take().filter(|edge| edge.name != WINDOW);
        if drag.aim != aim {
            let stamp = self.stamp(mood);
            let was = std::mem::replace(&mut drag.aim, aim);
            mood.shut.retain(|(old, ..)| *old != was && *old != drag.aim);
            mood.shut.push((was, stamp, drag.ids.clone()));
            if mood.shut.len() > 2 {
                mood.shut.remove(0);
            }
            done.later.push((SHUT, Deed::Closed(stamp)));
            drag.still = false;
            let place = self.place_of(&deck, &drag.ids, &drag.aim);
            drag.no = self.why(mood, &deck, &drag.ids, &drag.aim.lane, place, drag.aim.before.as_deref());
        }
        mood.drag = Some(drag);
    }

    fn land(&self, mood: &mut Mood, done: &mut Done, drag: &Drag, gone: bool) {
        if drag.native || drag.keys {
            return;
        }
        let stamp = self.stamp(mood);
        mood.land = Some(Land { ids: drag.ids.clone(), at: self.corner(drag), gone, stamp });
        done.later.push((LAND, Deed::Landed(stamp)));
    }

    pub fn corner(&self, drag: &Drag) -> (f64, f64) {
        (drag.at.0 - drag.grab.0, drag.at.1 - drag.grab.1)
    }

    fn drop(&self, mood: &mut Mood, done: &mut Done) {
        let Some(drag) = mood.drag.take() else { return };
        mood.shut.clear();
        match drag.zone {
            Some("done") => {
                let lanes = self.shown_lanes(mood);
                if let Some(lane) = lanes.iter().find(|lane| lane.has("done")) {
                    self.land(mood, done, &drag, false);
                    self.send(mood, done, &drag.ids, &Aim { lane: lane.id.clone(), group: drag.home.group.clone(), before: None }, true);
                }
            }
            Some(zone) => {
                self.land(mood, done, &drag, true);
                self.take(mood, done, &drag.ids, zone == "archive");
            }
            None if drag.aim == drag.home => self.land(mood, done, &drag, false),
            None => {
                self.land(mood, done, &drag, false);
                self.send(mood, done, &drag.ids, &drag.aim, false);
            }
        }
        if drag.keys {
            let lead = drag.ids.first().cloned().unwrap_or_default();
            done.asks.push(Asks::See(self.card_id(&lead), self.host()));
        }
    }

    fn leave(&self, mood: &mut Mood, done: &mut Done) {
        if let Some(drag) = mood.drag.take() {
            mood.shut.clear();
            self.land(mood, done, &drag, false);
            mood.said = "Put back".into();
        }
        mood.press = None;
        mood.lane_drag = None;
    }

    fn take(&self, mood: &mut Mood, done: &mut Done, ids: &[String], archive: bool) {
        let deck = self.deck(mood);
        let ids: Vec<String> = ids.iter().filter(|id| deck.find(id).is_some_and(|card| !card.has("locked"))).cloned().collect();
        let Some(first) = ids.first().and_then(|id| deck.find(id)).cloned() else {
            self.refuse(mood, done, Vec::new(), "Locked cards stay on the board".into());
            return;
        };
        let word = if archive { "Archived" } else { "Deleted" };
        let what = if ids.len() == 1 { first.title.clone() } else { plural(ids.len(), "card", "cards") };
        let order = self.scene(mood, &deck).order();
        let at = order.iter().position(|id| *id == first.id).unwrap_or(0);
        let next = order[at..].iter().chain(order[..at].iter().rev()).find(|id| !ids.contains(id)).cloned();
        self.commit(mood, done, deck.without(&ids), format!("{word} {what}"));
        self.tell(mood, done, format!("{word} {what}"), true, false);
        mood.chosen.retain(|id| !ids.contains(id));
        mood.panel = mood.panel.take().filter(|id| !ids.contains(id));
        mood.active = next;
        done.tone = Some(220.0);
        let told = if archive { self.p.onarchive.clone() } else { self.p.ondelete.clone() };
        if let Some(tell) = told {
            done.call(move || tell(ids));
        }
    }

    fn turn(&self, mood: &mut Mood, done: &mut Done, back: bool) {
        let step = if back { mood.past.pop() } else { mood.next.pop() };
        let Some(step) = step else {
            mood.said = if back { "Nothing to undo".into() } else { "Nothing to redo".into() };
            return;
        };
        let (deck, lanes) = (self.deck(mood), self.shown_lanes(mood));
        let old = self.scene(mood, &deck);
        let turned = Step { deck, lanes: mood.lanes.clone(), said: step.said.clone() };
        if back {
            mood.next.push(turned);
        } else {
            mood.past.push(turned);
        }
        mood.lanes = step.lanes;
        mood.lanes_seen = self.lanes.clone();
        self.write(mood, done, step.deck);
        self.glide(mood, done, &old, &lanes, None);
        mood.note = None;
        mood.panel = None;
        mood.said = format!("{}: {}", if back { "Undone" } else { "Done again" }, step.said);
    }

    fn edit(&self, mood: &mut Mood, done: &mut Done, id: &str, said: &str, change: impl FnOnce(&mut KanbanCard)) {
        let deck = self.deck(mood);
        let new = deck.change(id, change);
        if new == deck {
            return;
        }
        let card = new.find(id).cloned();
        self.commit(mood, done, new, said);
        if let (Some(tell), Some(card)) = (self.p.onedit.clone(), card) {
            done.call(move || tell((*card).clone()));
        }
    }

    fn relane(&self, mood: &mut Mood, done: &mut Done, lanes: Vec<KanbanLane>, said: &str, news: KanbanNews) {
        let deck = self.deck(mood);
        let step = Step { deck: deck.clone(), lanes: mood.lanes.clone(), said: said.into() };
        mood.past.push(step);
        mood.next.clear();
        mood.lanes = Some(lanes);
        mood.lanes_seen = self.lanes.clone();
        self.write(mood, done, deck);
        mood.said = said.into();
        if let Some(tell) = self.p.onlane.clone() {
            done.call(move || tell(news));
        }
    }

    fn shift_lane(&self, mood: &mut Mood, done: &mut Done, id: &str, to: usize) {
        let mut lanes = self.all_lanes(mood);
        let shown: Vec<String> = lanes.iter().filter(|lane| !lane.has("gone")).map(|lane| lane.id.clone()).collect();
        let Some(from) = shown.iter().position(|known| known == id) else { return };
        let to = to.min(shown.len().saturating_sub(1));
        if from == to {
            return;
        }
        let Some(at) = lanes.iter().position(|lane| lane.id == id) else { return };
        let lane = lanes.remove(at);
        let title = lane.title.clone();
        let spot = lanes.iter().position(|known| known.id == shown[to]).map_or(lanes.len(), |spot| if to > from { spot + 1 } else { spot });
        lanes.insert(spot, lane);
        self.relane(mood, done, lanes, &format!("Moved {title} to place {}", to + 1), KanbanNews { lane: id.into(), what: "moved".into(), title, place: to });
    }

    fn fold(&self, mood: &mut Mood, id: &str) {
        let deck = self.deck(mood);
        let lanes = self.shown_lanes(mood);
        let empty = |id: &str| !deck.0.iter().any(|card| card.lane == id);
        let mut folded = mood.folded.clone().unwrap_or_else(|| lanes.iter().filter(|lane| lane.has("folded")).map(|lane| lane.id.clone()).collect());
        let Some(lane) = lanes.iter().find(|lane| lane.id == id) else { return };
        let shut = self.is_folded(mood, lane, empty(id));
        let kept = format!("+{id}");
        folded.retain(|known| known != id && *known != kept);
        if !shut {
            folded.push(id.into());
        } else if lane.has("tidy") {
            folded.push(kept);
        }
        mood.said = format!("{} {}", lane.title, if shut { "opened" } else { "folded" });
        mood.folded = Some(folded);
    }

    fn add(&self, mood: &mut Mood, done: &mut Done, lane: &str, group: &str, top: bool, text: &str) {
        let deck = self.deck(mood);
        let made = quick(text, &self.people(&deck), &self.labels(&deck), self.today).card;
        if made.title.is_empty() {
            return;
        }
        let lanes = self.all_lanes(mood);
        if let Some(to) = lanes.iter().find(|known| known.id == lane) {
            let have = deck.0.iter().filter(|card| card.lane == lane).count();
            if to.limit.is_some_and(|limit| to.has("strict") && have >= limit as usize) {
                let why = to.why.clone().unwrap_or_else(|| format!("{} is full: {} cards at most", to.title, to.limit.unwrap_or(0)));
                self.refuse(mood, done, Vec::new(), why);
                return;
            }
        }
        let mut card = KanbanCard { id: deck.free(&made.title), lane: lane.into(), ..made }.new();
        if let Some(field) = self.group(mood).filter(|_| !group.is_empty()) {
            let own = group_of(&card, Some(&field));
            card.put(&field, &own, group);
        }
        let mut cards = (*deck.0).clone();
        let spot = if top { cards.iter().position(|card| card.lane == lane) } else { cards.iter().rposition(|card| card.lane == lane).map(|at| at + 1) };
        let at = spot.unwrap_or(cards.len());
        cards.insert(at, Rc::new(card.clone()));
        self.commit(mood, done, Deck::new(cards), format!("Added {}", card.title));
        mood.said = format!("Added {}", card.title);
        mood.active = Some(card.id.clone());
        self.reach(mood, &card.id);
        if let Some(tell) = self.p.onadd.clone() {
            done.call(move || tell(card));
        }
    }

    fn typed(&self, mood: &mut Mood, done: &mut Done, stay: bool) {
        let Some((draft, text)) = mood.draft.take() else { return };
        let text = text.trim().to_string();
        match draft {
            Draft::Add(lane, group, top) => {
                self.add(mood, done, &lane, &group, top, &text);
                if stay {
                    mood.draft = Some((Draft::Add(lane, group, top), String::new()));
                }
            }
            Draft::Title(id) => {
                if !text.is_empty() {
                    self.edit(mood, done, &id, &format!("Renamed to {text}"), |card| card.title = text.clone());
                }
                done.asks.push(Asks::Focus(self.host()));
            }
            Draft::Lane(id) => {
                let mut lanes = self.all_lanes(mood);
                let found = lanes.iter_mut().find(|lane| lane.id == id).filter(|lane| lane.title != text && !text.is_empty());
                if let Some(lane) = found {
                    lane.title = text.clone();
                    self.relane(mood, done, lanes, &format!("Renamed to {text}"), KanbanNews { lane: id, what: "renamed".into(), title: text, place: 0 });
                }
            }
            Draft::NewLane => {
                if text.is_empty() {
                    return;
                }
                let mut lanes = self.all_lanes(mood);
                let taken = |name: &str| lanes.iter().any(|lane| lane.id == name);
                let id = if taken(&text) { (2..).map(|turn| format!("{text} {turn}")).find(|name| !taken(name)).unwrap_or_default() } else { text.clone() };
                let place = lanes.len();
                lanes.push(tasklane(&text).id(&id).mark("fresh", true));
                self.relane(mood, done, lanes, &format!("Added the lane {text}"), KanbanNews { lane: id, what: "added".into(), title: text, place });
            }
            Draft::Step(id) => {
                if !text.is_empty() {
                    self.edit(mood, done, &id, "Added a step", |card| card.steps.push((text.clone(), false)));
                    mood.draft = stay.then(|| (Draft::Step(id), String::new()));
                }
            }
        }
    }

    pub fn draft_box(&self, draft: &Draft) -> String {
        match draft {
            Draft::Add(lane, group, top) => format!("{}-add-{}-{top}", self.id, short_hash(&cell_key(lane, group))),
            Draft::Title(id) => format!("{}-title", self.card_id(id)),
            Draft::Lane(id) => format!("{}-lane-{}-name", self.id, short_hash(id)),
            Draft::NewLane => format!("{}-new-lane", self.id),
            Draft::Step(_) => format!("{}-new-step", self.id),
        }
    }

    fn start(&self, mood: &mut Mood, done: &mut Done, draft: Draft) {
        let deck = self.deck(mood);
        let text = match &draft {
            Draft::Title(id) => deck.find(id).map(|card| card.title.clone()),
            Draft::Lane(id) => self.all_lanes(mood).into_iter().find(|lane| lane.id == *id).map(|lane| lane.title),
            _ => None,
        };
        let home = self.draft_box(&draft);
        done.asks.push(if text.is_some() { Asks::Select(home) } else { Asks::Focus(home) });
        mood.menu = None;
        mood.draft = Some((draft, text.unwrap_or_default()));
    }

    fn open(&self, mood: &mut Mood, done: &mut Done, id: &str) {
        mood.active = Some(id.into());
        if self.can("open") {
            mood.panel = Some(id.into());
            mood.menu = None;
            mood.opening = true;
            done.later.push((300, Deed::Opened));
            done.asks.push(Asks::Focus(format!("{}-panel", self.id)));
        }
        if let Some(tell) = self.p.onopen.clone() {
            let id = id.to_string();
            done.call(move || tell(id));
        }
    }

    fn choose(&self, mood: &mut Mood, done: &mut Done, id: &str, range: bool) {
        if !self.can("many") {
            return;
        }
        let order = self.scene(mood, &self.deck(mood)).order();
        let place = |id: &str| order.iter().position(|known| known == id);
        let span = mood.anchor.as_deref().and_then(place).zip(place(id)).filter(|_| range);
        if let Some((one, two)) = span {
            for id in &order[one.min(two)..=one.max(two)] {
                if !mood.chosen.contains(id) {
                    mood.chosen.push(id.clone());
                }
            }
        } else {
            let had = mood.chosen.len();
            mood.chosen.retain(|known| known != id);
            if mood.chosen.len() == had {
                mood.chosen.push(id.into());
            }
            mood.anchor = Some(id.into());
        }
        mood.said = format!("{} chosen", plural(mood.chosen.len(), "card", "cards"));
        self.chose(mood, done);
    }

    fn chose(&self, mood: &Mood, done: &mut Done) {
        if let Some(tell) = self.p.onchoose.clone() {
            let ids = mood.chosen.clone();
            done.call(move || tell(ids));
        }
    }

    fn targets(&self, mood: &Mood) -> Vec<String> {
        let lead = match &mood.menu {
            Some(Menu { what: What::Card(id), .. }) => Some(id.clone()),
            _ => mood.active.clone(),
        };
        match (&mood.menu, lead) {
            (Some(Menu { what: What::Move, .. }), _) | (_, None) => self.picked(mood, mood.chosen.first().map_or("", String::as_str)),
            (_, Some(id)) => self.picked(mood, &id),
        }
    }

    fn moves(&self, mood: &mut Mood, done: &mut Done, ids: &[String], aim: &Aim, note: bool) {
        let deck = self.deck(mood);
        let (old, lanes) = (self.scene(mood, &deck), self.shown_lanes(mood));
        if self.send(mood, done, ids, aim, note) {
            self.glide(mood, done, &old, &lanes, Some(ids));
        }
    }

    pub fn home(&self, mood: &Mood, id: &str) -> Option<Aim> {
        self.scene(mood, &self.deck(mood)).spot(&self.shown_lanes(mood), id, &[])
    }

    pub(super) fn work(&self, mood: &mut Mood, done: &mut Done, job: &Job) {
        let from = mood.menu.as_ref().map(|menu| menu.what.clone());
        let hot = mood.menu.as_ref().map_or(usize::MAX, |menu| menu.hot);
        let ids = self.targets(mood);
        let lead = ids.first().cloned().unwrap_or_default();
        let bar = mood.menu.is_none();
        let ids = if bar && !mood.chosen.is_empty() { self.picked(mood, &mood.chosen[0].clone()) } else { ids };
        let lead_one = match &from {
            Some(What::Card(id)) => id.clone(),
            _ => mood.active.clone().unwrap_or(lead),
        };
        mood.menu = None;
        let card_job = !matches!(from, Some(What::Group | What::Sort | What::View | What::Filter | What::Lane(_) | What::Set(..)));
        let stays = bar && mood.panel.is_some() && matches!(job, Job::Person(_) | Job::Label(_) | Job::Copy);
        if card_job && !stays {
            done.asks.push(Asks::Focus(self.host()));
        }
        match job {
            Job::Open => {
                done.asks.clear();
                self.open(mood, done, &lead_one);
            }
            Job::Edit => {
                done.asks.clear();
                self.start(mood, done, Draft::Title(lead_one));
            }
            Job::Duplicate => {
                let deck = self.deck(mood);
                let mut cards = (*deck.0).clone();
                let mut last = None;
                for id in &ids {
                    let Some(at) = cards.iter().position(|card| card.id == *id) else { continue };
                    let copy = KanbanCard { id: Deck::new(cards.clone()).free(&cards[at].id), ..(*cards[at]).clone() }.mark("locked", false).new();
                    last = Some(copy.clone());
                    cards.insert(at + 1, Rc::new(copy));
                }
                self.commit(mood, done, Deck::new(cards), "Duplicated");
                mood.said = "Duplicated".into();
                if let Some(card) = last {
                    mood.active = Some(card.id.clone());
                    if let Some(tell) = self.p.onadd.clone() {
                        done.call(move || tell(card));
                    }
                }
            }
            Job::Copy => done.asks.push(Asks::Copy(lead_one.clone(), format!("Copied {lead_one}"))),
            Job::Link => {
                let link = self.deck(mood).find(&lead_one).and_then(|card| card.href.clone()).unwrap_or_default();
                done.asks.push(Asks::Copy(link, "Link copied".into()));
            }
            Job::Pick => self.choose(mood, done, &lead_one, false),
            Job::Top | Job::Bottom => {
                let deck = self.deck(mood);
                if let Some(home) = self.home(mood, &lead_one) {
                    let scene = self.scene(mood, &deck);
                    let first = scene.find(&lead_one).and_then(|(row, col, _)| scene.cells[row][col].cards.iter().find(|card| !ids.contains(&card.id)).map(|card| card.id.clone()));
                    let before = first.filter(|_| *job == Job::Top);
                    self.moves(mood, done, &ids, &Aim { before, ..home }, false);
                    done.asks.push(Asks::See(self.card_id(&lead_one), self.host()));
                }
            }
            Job::Lane(lane) => {
                let group = self.home(mood, &lead_one).map(|home| home.group).unwrap_or_default();
                self.moves(mood, done, &ids, &Aim { lane: lane.clone(), group, before: None }, true);
            }
            Job::Rank(rank) => {
                let new = (*rank > 0).then(|| level_name(*rank).to_lowercase());
                self.each(mood, done, &ids, "Priority changed", &|card| card.priority = new.clone());
            }
            Job::Person(name) => {
                let deck = self.deck(mood);
                let person = self.people(&deck).into_iter().find(|person| person.name == *name).unwrap_or_else(|| CardPerson::from(name));
                self.each(mood, done, &ids, "People changed", &|card| {
                    let had = card.people.len();
                    card.people.retain(|known| known.name != person.name);
                    if card.people.len() == had {
                        card.people.push(person.clone());
                    }
                });
            }
            Job::Label(name) => {
                let deck = self.deck(mood);
                let label = self.labels(&deck).into_iter().find(|label| label.name == *name).unwrap_or_else(|| CardLabel::from(name));
                self.each(mood, done, &ids, "Labels changed", &|card| {
                    let had = card.labels.len();
                    card.labels.retain(|known| known.name != label.name);
                    if card.labels.len() == had {
                        card.labels.push(label.clone());
                    }
                });
            }
            Job::Archive => self.take(mood, done, &ids, true),
            Job::Delete => self.take(mood, done, &ids, false),
            Job::Own(at) => {
                let act = self.p.actions.as_ref().and_then(|all| all.0.get(*at)).map(|act| act.name.clone());
                if let (Some(tell), Some(name)) = (self.p.onaction.clone(), act) {
                    done.call(move || tell(name, ids));
                }
            }
            Job::Rename(lane) => self.start(mood, done, Draft::Lane(lane.clone())),
            Job::Fold(lane) => self.fold(mood, lane),
            Job::Add(lane, top) => {
                let group = self.scene(mood, &self.deck(mood)).groups.into_iter().next().unwrap_or_default();
                self.start(mood, done, Draft::Add(lane.clone(), group, *top));
            }
            Job::Order(id, sort) => {
                let mut lanes = self.all_lanes(mood);
                if let Some(lane) = lanes.iter_mut().find(|lane| lane.id == *id) {
                    lane.sort = sort.clone();
                    let title = lane.title.clone();
                    let said = format!("{title} sorted {}", sort.as_deref().map_or("by hand".into(), |sort| format!("by {sort}")));
                    self.relane(mood, done, lanes, &said, KanbanNews { lane: id.clone(), what: "sorted".into(), title, place: 0 });
                }
            }
            Job::Every(lane) => {
                let scene = self.scene(mood, &self.deck(mood));
                mood.chosen = scene.cells.iter().flatten().flat_map(|cell| cell.cards.iter()).filter(|card| card.lane == *lane).map(|card| card.id.clone()).collect();
                mood.said = format!("{} chosen", plural(mood.chosen.len(), "card", "cards"));
                self.chose(mood, done);
            }
            Job::Empty(lane) => {
                let ids: Vec<String> = self.deck(mood).0.iter().filter(|card| card.lane == *lane).map(|card| card.id.clone()).collect();
                self.take(mood, done, &ids, true);
            }
            Job::Shift(lane, back) => {
                let at = self.shown_lanes(mood).iter().position(|known| known.id == *lane).unwrap_or(0);
                self.shift_lane(mood, done, lane, if *back { at.saturating_sub(1) } else { at + 1 });
            }
            Job::Drop(id) => {
                let mut lanes = self.all_lanes(mood);
                if let Some(lane) = lanes.iter_mut().find(|lane| lane.id == *id) {
                    let title = lane.title.clone();
                    *lane = lane.clone().mark("gone", true);
                    self.relane(mood, done, lanes, &format!("Removed the lane {title}"), KanbanNews { lane: id.clone(), what: "removed".into(), title: title.clone(), place: 0 });
                    self.tell(mood, done, format!("Removed the lane {title}"), true, false);
                }
            }
            Job::Group(field) => {
                mood.group = Some(field.clone());
                mood.said = field.as_deref().map_or("No groups".into(), |field| format!("Grouped by {field}"));
            }
            Job::Sort(field) => {
                mood.sort = Some(field.clone());
                mood.said = field.as_deref().map_or("In your own order".into(), |field| format!("Sorted by {field}"));
            }
            Job::View(view) => mood.view = Some(view.clone()),
            Job::Only(field, value) => {
                self.only(mood, field, value);
                mood.menu = Some(Menu { what: What::Filter, at: None, up: false, hot, day: None });
            }
            Job::All => mood.sieve = Some(Sieve::default()),
            Job::Set(id, field, value) => {
                done.asks.push(Asks::Focus(self.pane_id(*field)));
                self.save_field(mood, done, id, *field, value);
            }
        }
    }

    fn each(&self, mood: &mut Mood, done: &mut Done, ids: &[String], said: &str, change: &dyn Fn(&mut KanbanCard)) {
        let deck = self.deck(mood);
        let mut cards = (*deck.0).clone();
        for card in cards.iter_mut().filter(|card| ids.contains(&card.id)) {
            change(Rc::make_mut(card));
        }
        let new = Deck::new(cards);
        if new == deck {
            return;
        }
        let told: Vec<KanbanCard> = ids.iter().filter_map(|id| new.find(id)).map(|card| (**card).clone()).collect();
        self.commit(mood, done, new, said);
        mood.said = said.into();
        if let Some(tell) = self.p.onedit.clone() {
            done.call(move || told.into_iter().for_each(|card| tell(card)));
        }
    }

    fn only(&self, mood: &mut Mood, field: &str, value: &str) {
        let mut sieve = self.sieve(mood);
        let had = sieve.picks.len();
        sieve.picks.retain(|(known, old)| known != field || old != value);
        if sieve.picks.len() == had {
            sieve.picks.push((field.into(), value.into()));
        }
        mood.sieve = Some(sieve);
        mood.pages.clear();
        self.count(mood);
    }

    fn count(&self, mood: &mut Mood) {
        let found = self.scene(mood, &self.deck(mood)).count();
        mood.said = plural(found, "card found", "cards found");
    }

    fn carry(&self, mood: &mut Mood, done: &mut Done, way: Way) {
        let Some(drag) = mood.drag.clone() else { return };
        let deck = self.deck(mood);
        let scene = self.scene(mood, &deck);
        let lanes = self.shown_lanes(mood);
        let (Some(mut col), Some(mut row)) = (lanes.iter().position(|lane| lane.id == drag.aim.lane), scene.groups.iter().position(|name| *name == drag.aim.group)) else { return };
        let list = |row: usize, col: usize| -> Vec<String> { scene.cells[row][col].cards.iter().filter(|card| !drag.ids.contains(&card.id)).map(|card| card.id.clone()).collect() };
        let here = list(row, col);
        let mut at = drag.aim.before.as_ref().and_then(|id| here.iter().position(|known| known == id)).unwrap_or(here.len());
        match way {
            Way::Up if at > 0 => at -= 1,
            Way::Up if row > 0 => {
                row -= 1;
                at = list(row, col).len();
            }
            Way::Down if at < here.len() => at += 1,
            Way::Down if row + 1 < scene.groups.len() => {
                row += 1;
                at = 0;
            }
            Way::Left if col > 0 => col -= 1,
            Way::Right if col + 1 < lanes.len() => col += 1,
            _ => return,
        }
        let now = list(row, col);
        let at = at.min(now.len());
        let aim = Aim { lane: lanes[col].id.clone(), group: scene.groups[row].clone(), before: now.get(at).cloned() };
        if self.is_folded(mood, &lanes[col], now.is_empty()) {
            self.fold(mood, &lanes[col].id);
        }
        self.aim(mood, done, aim);
        mood.shut.clear();
        let no = mood.drag.as_ref().and_then(|drag| drag.no.clone());
        mood.said = no.unwrap_or_else(|| format!("{}, {} of {}", lanes[col].title, at + 1, now.len() + 1));
        done.asks.push(Asks::See(format!("{}-slot", self.id), self.host()));
    }

    fn walk(&self, mood: &mut Mood, done: &mut Done, key: &str, reach: bool) {
        let scene = self.scene(mood, &self.deck(mood));
        let now = mood.active.as_deref().and_then(|id| scene.find(id));
        let next = match now {
            None => scene.order().into_iter().next(),
            Some((row, col, at)) => {
                let cell = |row: usize, col: usize| &scene.cells[row][col].cards;
                let side = |back: bool| {
                    let cols: Vec<usize> = if back { (0..col).rev().collect() } else { (col + 1..scene.cells[row].len()).collect() };
                    cols.into_iter().find_map(|col| cell(row, col).get(at).or_else(|| cell(row, col).last()))
                };
                let found = match key {
                    "ArrowUp" if at > 0 => cell(row, col).get(at - 1),
                    "ArrowUp" => (0..row).rev().find_map(|row| cell(row, col).last()),
                    "ArrowDown" if at + 1 < cell(row, col).len() => cell(row, col).get(at + 1),
                    "ArrowDown" => (row + 1..scene.cells.len()).find_map(|row| cell(row, col).first()),
                    "ArrowLeft" => side(true),
                    "ArrowRight" => side(false),
                    "Home" => cell(row, col).first(),
                    _ => cell(row, col).last(),
                };
                found.map(|card| card.id.clone())
            }
        };
        let Some(id) = next else { return };
        if reach && self.can("many") {
            if mood.anchor.is_none() || mood.chosen.is_empty() {
                mood.anchor = mood.active.clone();
            }
            self.choose(mood, done, &id, true);
        }
        self.reach(mood, &id);
        done.asks.push(Asks::See(self.card_id(&id), self.host()));
        mood.active = Some(id);
    }

    fn key(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        mood.keyed = true;
        let key = poke.key.as_str();
        let way = match key {
            "ArrowUp" => Some(Way::Up),
            "ArrowDown" => Some(Way::Down),
            "ArrowLeft" => Some(Way::Left),
            "ArrowRight" => Some(Way::Right),
            _ => None,
        };
        if let Some(menu) = mood.menu.clone() {
            if menu.day.is_some() {
                self.day_key(mood, done, &menu, poke);
            } else {
                self.menu_key(mood, done, &menu, key);
            }
            return;
        }
        if mood.drag.is_some() {
            match (key, way) {
                (_, Some(way)) => self.carry(mood, done, way),
                (" " | "Enter", _) => self.drop(mood, done),
                ("Escape" | "Tab", _) => self.leave(mood, done),
                _ => {}
            }
            return;
        }
        let active = mood.active.clone();
        let edits = !self.frozen();
        match (key, active) {
            ("z" | "Z", _) if poke.command && self.can("undo") => self.turn(mood, done, !poke.shift),
            ("y" | "Y", _) if poke.command && self.can("undo") => self.turn(mood, done, false),
            ("a" | "A", _) if poke.command && self.can("many") => {
                mood.chosen = self.scene(mood, &self.deck(mood)).order();
                mood.said = format!("{} chosen", plural(mood.chosen.len(), "card", "cards"));
                self.chose(mood, done);
            }
            _ if poke.command => {}
            ("?", _) if self.can("help") => mood.help = !mood.help,
            ("/", _) if self.can("search") => done.asks.push(Asks::Focus(format!("{}-find", self.id))),
            ("Escape", _) if mood.help => mood.help = false,
            ("Escape", _) => {
                if !mood.chosen.is_empty() {
                    mood.chosen.clear();
                    self.chose(mood, done);
                }
            }
            ("n" | "N", Some(id)) if self.can("add") => {
                if let Some(home) = self.home(mood, &id) {
                    self.start(mood, done, Draft::Add(home.lane, home.group, true));
                }
            }
            (" ", Some(id)) if edits => self.lift(mood, done, &id, (0.0, 0.0), (0.0, 0.0), (false, false, true)),
            ("Enter", Some(id)) => self.open(mood, done, &id),
            ("x" | "X", Some(id)) => self.choose(mood, done, &id, poke.shift),
            ("e" | "E" | "F2", Some(id)) if self.can("edit") => self.start(mood, done, Draft::Title(id)),
            ("m" | "M" | "ContextMenu" | "F10", Some(id)) if self.can("menu") && (key != "F10" || poke.shift) => {
                let hot = self.rows(mood, &What::Card(id.clone())).iter().position(|row| row.job.is_some()).unwrap_or(0);
                mood.menu = Some(Menu { what: What::Card(id), at: None, up: false, hot, day: None });
            }
            ("Delete" | "Backspace", Some(id)) if self.can("remove") => {
                let ids = self.picked(mood, &id);
                self.take(mood, done, &ids, false);
            }
            ("1" | "2" | "3" | "4" | "0", Some(id)) if self.can("edit") => {
                let ids = self.picked(mood, &id);
                let rank = 5 - key.parse::<u8>().unwrap_or(5);
                let new = (rank < 5).then(|| level_name(rank).to_lowercase());
                self.each(mood, done, &ids, "Priority changed", &|card| card.priority = new.clone());
            }
            (_, Some(id)) if way.is_some() && poke.alt && edits => self.shift(mood, done, &id, way.unwrap_or(Way::Up), false),
            _ if way.is_some() || key == "Home" || key == "End" => self.walk(mood, done, key, poke.shift),
            _ => {}
        }
    }

    fn menu_key(&self, mood: &mut Mood, done: &mut Done, menu: &Menu, key: &str) {
        let rows = self.rows(mood, &menu.what);
        let picks: Vec<usize> = rows.iter().enumerate().filter(|(_, row)| row.job.is_some()).map(|(at, _)| at).collect();
        let now = picks.iter().position(|at| *at == menu.hot);
        let hot = match (key, now) {
            ("ArrowDown", None) | ("Home", _) => picks.first(),
            ("ArrowDown", Some(at)) => picks.get((at + 1) % picks.len()),
            ("ArrowUp", None) | ("End", _) => picks.last(),
            ("ArrowUp", Some(at)) => picks.get((at + picks.len() - 1) % picks.len()),
            ("Enter" | " ", _) => {
                if let Some(job) = rows.get(menu.hot).and_then(|row| row.job.clone()) {
                    self.work(mood, done, &job);
                }
                return;
            }
            ("Escape" | "Tab" | "ArrowLeft", _) => {
                self.shut(mood, done);
                return;
            }
            (letter, now) if letter.chars().count() == 1 => {
                let from = now.map_or(0, |at| at + 1);
                picks[from..].iter().chain(&picks[..from]).find(|at| rows[**at].text.to_lowercase().starts_with(&letter.to_lowercase()))
            }
            _ => None,
        };
        if let Some(hot) = hot {
            mood.menu = Some(Menu { hot: *hot, ..menu.clone() });
            done.asks.push(Asks::See(format!("{}-m-{hot}", self.id), self.host()));
        }
    }

    fn shift(&self, mood: &mut Mood, done: &mut Done, id: &str, way: Way, button: bool) {
        let deck = self.deck(mood);
        let scene = self.scene(mood, &deck);
        let lanes = self.shown_lanes(mood);
        let Some((row, col, at)) = scene.find(id) else { return };
        let cards = &scene.cells[row][col].cards;
        let name = |at: usize| cards.get(at).map(|card| card.id.clone());
        let group = scene.groups[row].clone();
        let here = |before: Option<String>| Aim { lane: lanes[col].id.clone(), group: group.clone(), before };
        let aim = match way {
            Way::Up if at > 0 => here(name(at - 1)),
            Way::Down if at + 1 < cards.len() => here(name(at + 2)),
            Way::Left if col > 0 => Aim { lane: lanes[col - 1].id.clone(), group, before: None },
            Way::Right if col + 1 < lanes.len() => Aim { lane: lanes[col + 1].id.clone(), group, before: None },
            _ => return,
        };
        self.moves(mood, done, &[id.to_string()], &aim, false);
        let after = self.scene(mood, &self.deck(mood));
        let Some((row, col, at)) = after.find(id) else { return };
        if button {
            let word = match way {
                Way::Up => "up",
                Way::Down => "down",
                Way::Left => "left",
                Way::Right => "right",
            };
            let word = kanban_focus(word, (col, at), lanes.len(), after.cells[row][col].cards.len());
            done.asks.push(Asks::Focus(format!("{}-{word}", self.card_id(id))));
        } else {
            done.asks.push(Asks::See(self.card_id(id), self.host()));
        }
    }

    fn click(&self, mood: &mut Mood, done: &mut Done, press: &Press) {
        if press.lane {
            return;
        }
        mood.keyed = false;
        mood.active = Some(press.id.clone());
        done.asks.push(Asks::Focus(self.host()));
        if press.shift || press.command {
            if mood.anchor.is_none() {
                mood.anchor = Some(press.id.clone());
            }
            self.choose(mood, done, &press.id, press.shift);
        } else if !mood.chosen.is_empty() {
            mood.chosen.clear();
            self.chose(mood, done);
        } else {
            self.open(mood, done, &press.id);
        }
    }

    fn tick(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        let Some(mut drag) = mood.drag.take() else { return };
        if self.tall().is_none() && drag.edge.is_none() && poke.view.1 > 0.0 {
            let by = if drag.at.1 < EDGE { drag.at.1 - EDGE } else { (drag.at.1 - poke.view.1 + EDGE).max(0.0) };
            if by != 0.0 && (by > 0.0 || poke.roll.1 > 0.0) {
                drag.edge = Some(Edge::new(WINDOW, if by > 0.0 { 1 } else { -1 }, drag.at.1));
                let stamp = self.stamp(mood);
                done.later.push((16, Deed::Roll(stamp)));
            }
        }
        mood.drag = Some(drag);
    }

    fn rolls(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        let Some(mut drag) = mood.drag.take() else { return };
        if let Some(edge) = drag.edge.take() {
            let way = f64::from(edge.way);
            if edge.name == WINDOW {
                let deep = if way < 0.0 { EDGE - drag.at.1 } else { drag.at.1 - poke.view.1 + EDGE };
                if deep > 0.0 {
                    drag.edge = Some(edge);
                    done.asks.push(Asks::Roll(way * (2.0 + deep.min(EDGE) * 0.28)));
                    let stamp = self.stamp(mood);
                    done.later.push((16, Deed::Roll(stamp)));
                }
            } else {
                let to = (edge.along(self.roll(&edge.name)) + way * 14.0).max(0.0);
                let stuck = if to == edge.to { edge.stuck + 1 } else { 0 };
                if stuck < STUCK {
                    drag.edge = Some(Edge { to, stuck, ..edge });
                    done.asks.push(Asks::Still(format!("{}-roll", self.id)));
                    let stamp = self.stamp(mood);
                    done.later.push((16, Deed::Roll(stamp)));
                }
            }
        }
        mood.drag = Some(drag);
    }

    fn moved(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        if let Some(drag) = &mut mood.lane_drag {
            drag.at = poke.at;
            if poke.buttons == 0 && !poke.finger {
                self.up(mood, done);
            }
            return;
        }
        if mood.drag.as_ref().is_some_and(|drag| !drag.keys) {
            let mut turn = false;
            if let Some(drag) = &mut mood.drag {
                let by = poke.at.0 - drag.at.0;
                let tilt = (drag.tilt * 0.6 + by * 0.35).clamp(-9.0, 9.0);
                turn = !drag.native && tilt.abs() > 0.4;
                drag.tilt = if drag.native { 0.0 } else { tilt };
                drag.at = poke.at;
                if drag.edge.as_mut().is_some_and(|edge| edge.left(poke.at)) {
                    drag.edge = None;
                }
            }
            if poke.buttons == 0 && !poke.finger && mood.drag.as_ref().is_some_and(|drag| !drag.native) {
                self.up(mood, done);
                return;
            }
            if turn && !self.cache.0.still.replace(true) {
                done.later.push((110, Deed::Still(0)));
            }
            self.tick(mood, done, poke);
            return;
        }
        let Some(press) = mood.press.clone() else { return };
        if poke.buttons == 0 && !poke.finger {
            mood.press = None;
            return;
        }
        if (poke.at.0 - press.at.0).hypot(poke.at.1 - press.at.1) < LIFT {
            return;
        }
        if press.sweep.is_some() {
            return;
        }
        if press.lane {
            let shown = self.shown_lanes(mood);
            if let Some(at) = shown.iter().position(|lane| lane.id == press.id).filter(|_| self.can("reorder")) {
                let over = match &press.over {
                    Some(Deed::Over(lane, ..)) => Some(lane.clone()),
                    Some(Deed::Half(id, _)) => self.deck(mood).find(id).map(|card| card.lane.clone()),
                    _ => None,
                };
                let to = over.and_then(|over| shown.iter().position(|lane| lane.id == over)).unwrap_or(at);
                mood.lane_drag = Some(LaneDrag { id: press.id, from: at, to, at: poke.at, grab: press.grab });
            }
            mood.press = None;
            return;
        }
        if self.frozen() {
            return;
        }
        done.asks.push(Asks::Focus(self.host()));
        self.lift(mood, done, &press.id, poke.at, press.grab, (press.grip, false, false));
        match press.over {
            Some(Deed::Half(id, low)) => self.half(mood, done, &id, low),
            Some(Deed::Over(lane, group, first)) => self.over(mood, done, &lane, &group, first),
            _ => {}
        }
    }

    fn over(&self, mood: &mut Mood, done: &mut Done, lane: &str, group: &str, first: bool) {
        let Some(ids) = mood.drag.as_ref().filter(|drag| !drag.keys).map(|drag| drag.ids.clone()) else { return };
        let scene = self.scene(mood, &self.deck(mood));
        let lanes = self.shown_lanes(mood);
        let cell = lanes.iter().position(|known| known.id == lane).zip(scene.groups.iter().position(|name| name == group));
        let top = cell.and_then(|(col, row)| scene.cells[row][col].cards.iter().find(|card| !ids.contains(&card.id)).map(|card| card.id.clone()));
        self.aim(mood, done, Aim { lane: lane.into(), group: group.into(), before: top.filter(|_| first) });
    }

    fn swiped(&self, mood: &mut Mood, done: &mut Done, way: i8) {
        let (Some(drag), Some(press)) = (&mood.drag, &mood.press) else { return };
        let far = (drag.at.0 - press.at.0) * f64::from(way);
        if !drag.grip || drag.aim != drag.home || far < SWIPE {
            return;
        }
        let home = drag.home.clone();
        let lanes = self.shown_lanes(mood);
        let next = lanes.iter().position(|lane| lane.id == home.lane).and_then(|at| at.checked_add_signed(isize::from(way))).and_then(|at| lanes.get(at));
        if let Some(lane) = next {
            self.aim(mood, done, Aim { lane: lane.id.clone(), before: None, ..home });
        }
    }

    fn up(&self, mood: &mut Mood, done: &mut Done) {
        if let Some(drag) = mood.lane_drag.take() {
            mood.press = None;
            self.shift_lane(mood, done, &drag.id, drag.to);
            return;
        }
        if mood.drag.as_ref().is_some_and(|drag| !drag.keys && !drag.native) {
            mood.press = None;
            self.drop(mood, done);
            return;
        }
        if let Some(press) = mood.press.take().filter(|_| mood.drag.is_none()) {
            if press.sweep.is_some() {
                if press.id.is_empty() && !mood.chosen.is_empty() {
                    mood.chosen.clear();
                }
                self.chose(mood, done);
                return;
            }
            self.click(mood, done, &press);
        }
    }

    fn outside(&self, mood: &mut Mood, done: &mut Done) {
        let first = mood.deck.is_none();
        let (deck, lanes) = (self.deck(mood), self.shown_lanes(mood));
        let old = self.scene(mood, &deck);
        mood.seen = Some(Seen(self.given()));
        let new = self.settled(mood);
        if !first {
            let stamp = self.stamp(mood);
            mood.flash = new.0.iter().filter(|card| deck.find(&card.id) != Some(*card)).map(|card| card.id.clone()).take(40).collect();
            done.later.push((1600, Deed::Calm(stamp)));
        }
        mood.deck = Some(new.clone());
        if mood.drag.as_ref().is_some_and(|drag| drag.ids.iter().any(|id| new.find(id).is_none())) {
            mood.drag = None;
        }
        if !first && mood.drag.is_none() {
            self.glide(mood, done, &old, &lanes, None);
        }
    }

    fn back(&self, mood: &mut Mood, done: &mut Done) {
        let failed = self.p.failed.as_ref().map(|failed| failed.0.clone()).unwrap_or_default();
        let new: Vec<String> = failed.iter().filter(|id| !mood.lost.contains(id)).cloned().collect();
        mood.lost = failed;
        for id in new {
            let deck = self.deck(mood);
            let Some((_, aim)) = mood.trail.iter().find(|(known, _)| *known == id).cloned() else { continue };
            let Some(card) = deck.find(&id).cloned() else { continue };
            let (old, lanes) = (self.scene(mood, &deck), self.shown_lanes(mood));
            let put = deck.place(std::slice::from_ref(&id), &aim.lane, aim.before.as_deref(), &|_| ());
            mood.past.pop();
            self.write(mood, done, put);
            self.glide(mood, done, &old, &lanes, None);
            let name = lanes.iter().find(|lane| lane.id == aim.lane).map(|lane| lane.title.clone()).unwrap_or_default();
            self.refuse(mood, done, vec![id], format!("{} could not be saved, so it went back to {name}", card.title));
        }
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        let out = &mut done;
        if let (Deed::Half(..) | Deed::Over(..) | Deed::Net, Some(press), None, None) = (deed, &mut mood.press, &mood.drag, &mood.lane_drag) {
            press.over = Some(deed.clone());
        }
        match deed {
            Deed::Wake(text) => {
                mood.live = true;
                self.outside(mood, out);
                if let Some(text) = text {
                    self.load(mood, text);
                }
            }
            Deed::Outside => self.outside(mood, out),
            Deed::Lost => self.back(mood, out),
            Deed::Copied(true, said) => self.tell(mood, out, said.clone(), false, false),
            Deed::Copied(false, _) => self.tell(mood, out, "Copying was refused by the browser", false, true),
            Deed::Press(id, grip) => {
                mood.warm = true;
                if poke.button == 0 && mood.drag.is_none() {
                    mood.menu = None;
                    mood.press = Some(Press { id: id.clone(), lane: false, grip: *grip, at: poke.at, grab: poke.inner, shift: poke.shift, command: poke.command, sweep: None, over: None });
                }
            }
            Deed::Field(lane, group) => {
                if poke.button == 0 && !poke.finger && self.can("many") {
                    mood.warm = true;
                    mood.menu = None;
                    mood.press = Some(Press { id: String::new(), lane: false, grip: false, at: poke.at, grab: poke.at, shift: poke.shift, command: poke.command, sweep: Some((lane.clone(), group.clone())), over: None });
                }
            }
            Deed::Head(id) => {
                if poke.button == 0 && self.can("reorder") {
                    mood.warm = true;
                    mood.menu = None;
                    mood.press = Some(Press { id: id.clone(), lane: true, grip: false, at: poke.at, grab: poke.inner, shift: false, command: false, sweep: None, over: None });
                }
            }
            Deed::Move => {
                if let Some(press) = mood.press.as_mut().filter(|press| press.sweep.is_some()) {
                    press.grab = poke.at;
                }
                self.moved(mood, out, poke);
            }
            Deed::Up => self.up(mood, out),
            Deed::Cancel => {
                if !mood.drag.as_ref().is_some_and(|drag| drag.native || drag.keys) {
                    self.leave(mood, out);
                }
            }
            Deed::Half(id, low) => self.half(mood, out, id, *low),
            Deed::Over(lane, group, first) => self.over(mood, out, lane, group, *first),
            Deed::Stay => {}
            Deed::Net => {
                if let Some(drag) = mood.drag.as_mut().filter(|drag| !drag.keys) {
                    drag.edge = None;
                    let home = drag.home.clone();
                    self.aim(mood, out, home);
                }
            }
            Deed::Zone(zone) => {
                if let Some(drag) = &mut mood.drag {
                    drag.zone = Some(zone);
                    drag.edge = None;
                    drag.no = None;
                }
            }
            Deed::Edge(name, way) => {
                if let Some(drag) = &mut mood.drag {
                    let had = drag.edge.is_some();
                    let mut edge = Edge::new(name, *way, 0.0);
                    (edge.rim, edge.to) = (edge.along(drag.at), edge.along(self.roll(name)));
                    drag.edge = Some(edge);
                    if !had {
                        if name.is_empty() {
                            self.swiped(mood, out, *way);
                        }
                        self.rolls(mood, out, poke);
                    }
                }
            }
            Deed::Roll(stamp) => {
                if mood.stamp == *stamp || mood.drag.as_ref().is_some_and(|drag| drag.edge.is_some()) {
                    self.rolls(mood, out, poke);
                }
            }
            Deed::Still(_) => {
                self.cache.0.still.set(false);
                if let Some(drag) = &mut mood.drag {
                    drag.tilt = 0.0;
                }
            }
            Deed::Landed(stamp) => mood.land = mood.land.take().filter(|land| land.stamp != *stamp),
            Deed::Closed(stamp) => mood.shut.retain(|(_, known, _)| known != stamp),
            Deed::Glided(stamp) => {
                if mood.glided == *stamp {
                    mood.glide.clear();
                }
            }
            Deed::Calm(stamp) => {
                if mood.shake.0 == *stamp {
                    mood.shake.1.clear();
                } else if mood.party.as_ref().is_some_and(|(_, known)| known == stamp) {
                    mood.party = None;
                } else {
                    mood.flash.clear();
                }
            }
            Deed::Start(id) => {
                if mood.drag.is_none() && !self.frozen() {
                    mood.warm = true;
                    mood.press = None;
                    self.lift(mood, out, id, poke.at, (0.0, 0.0), (false, true, false));
                }
            }
            Deed::End => {
                if mood.drag.as_ref().is_some_and(|drag| drag.native) {
                    self.leave(mood, out);
                }
            }
            Deed::Dropped => {
                if mood.drag.as_ref().is_some_and(|drag| drag.native) {
                    self.drop(mood, out);
                }
            }
            Deed::Stop(at) => {
                if let Some(drag) = &mut mood.lane_drag {
                    drag.to = *at;
                }
            }
            Deed::Key => {
                mood.warm = true;
                self.key(mood, out, poke);
            }
            Deed::Out => {
                if mood.drag.as_ref().is_some_and(|drag| drag.keys) {
                    mood.keyed = false;
                }
            }
            Deed::Do(job) => self.work(mood, out, job),
            Deed::Menu(what, button) => self.menu(mood, out, what, *button, poke),
            Deed::Hot(at) => {
                if let Some(menu) = &mut mood.menu {
                    menu.hot = *at;
                }
            }
            Deed::Shut => {
                self.shut(mood, out);
                mood.help = false;
            }
            Deed::Find => {
                let mut sieve = self.sieve(mood);
                sieve.find = poke.value.clone();
                mood.sieve = Some(sieve);
                mood.pages.clear();
                self.count(mood);
            }
            Deed::Only(field, value) => self.only(mood, field, value),
            Deed::Wipe => {
                mood.sieve = Some(Sieve::default());
                self.count(mood);
            }
            Deed::Fold(lane) => self.fold(mood, lane),
            Deed::FoldGroup(name) => {
                if mood.shut_groups.contains(name) {
                    mood.shut_groups.retain(|known| known != name);
                } else {
                    mood.shut_groups.push(name.clone());
                }
            }
            Deed::More(cell) => {
                *mood.pages.entry(cell.clone()).or_insert(1) += 1;
            }
            Deed::Show(id) => self.open(mood, out, id),
            Deed::PanelKey if poke.key != "Escape" => {}
            Deed::Opened => mood.opening = false,
            Deed::Close | Deed::PanelKey => {
                mood.panel = None;
                mood.draft = None;
                out.asks.push(Asks::Focus(self.host()));
            }
            Deed::Steps(id) => {
                if mood.opened.contains(id) {
                    mood.opened.retain(|known| known != id);
                } else {
                    mood.opened.push(id.clone());
                }
            }
            Deed::Tick(id, at) => self.edit(mood, out, id, "Step changed", |card| {
                if let Some(step) = card.steps.get_mut(*at) {
                    step.1 = !step.1;
                }
            }),
            Deed::Untick(id, at) => self.edit(mood, out, id, "Step removed", |card| {
                if *at < card.steps.len() {
                    card.steps.remove(*at);
                }
            }),
            Deed::Vote(id) => {
                let had = mood.voted.contains(id);
                mood.voted.retain(|known| known != id);
                if !had {
                    mood.voted.push(id.clone());
                }
                self.edit(mood, out, id, "Voted", |card| card.votes = Some(if had { card.votes.unwrap_or(1).saturating_sub(1) } else { card.votes.unwrap_or(0) + 1 }));
            }
            Deed::Pick(id) => {
                mood.warm = true;
                self.choose(mood, out, id, poke.shift);
            }
            Deed::Clear => {
                mood.chosen.clear();
                self.chose(mood, out);
            }
            Deed::Write(draft) => self.start(mood, out, draft.clone()),
            Deed::Typed => {
                if let Some((_, text)) = &mut mood.draft {
                    *text = poke.value.clone();
                }
            }
            Deed::TypeKey => match poke.key.as_str() {
                "Enter" => self.typed(mood, out, true),
                "Escape" => {
                    mood.draft = None;
                    out.asks.push(Asks::Focus(self.host()));
                }
                _ => {}
            },
            Deed::TypeOut => match &mood.draft {
                Some((Draft::Add(..) | Draft::Step(_), text)) if !text.trim().is_empty() => {}
                Some(_) => {
                    self.typed(mood, out, false);
                    out.asks.clear();
                }
                None => {}
            },
            Deed::Save(id, field) => self.save_field(mood, out, id, *field, poke.value.trim()),
            Deed::FieldKey(id, field) => self.field_key(mood, out, id, *field, poke),
            Deed::Step(id, more) => self.count_by(mood, out, id, *more, None),
            Deed::Month(by) => self.month(mood, out, *by),
            Deed::Undo => self.turn(mood, out, true),
            Deed::Redo => self.turn(mood, out, false),
            Deed::Hush(stamp) => {
                if mood.note.as_ref().is_some_and(|note| note.stamp == *stamp) {
                    if mood.held {
                        out.later.push((1500, Deed::Hush(*stamp)));
                    } else {
                        mood.note = None;
                    }
                }
            }
            Deed::Hold(on) => mood.held = *on,
            Deed::Shift(id, way) => self.shift(mood, out, id, *way, true),
            Deed::Go(lane) => {
                out.asks.push(Asks::Still(format!("{}-lane-{}", self.id, short_hash(lane))));
            }
            Deed::Retry => {
                if let Some(run) = self.p.onretry.clone() {
                    out.call(move || run());
                }
            }
            Deed::Help => mood.help = !mood.help,
            Deed::Scrolled(name) => {
                self.cache.0.rolls.borrow_mut().insert(name.clone(), poke.scroll);
            }
        }
        done
    }

    fn half(&self, mood: &mut Mood, done: &mut Done, id: &str, low: bool) {
        if mood.press.as_ref().is_some_and(|press| press.sweep.is_some()) {
            if let Some(press) = &mut mood.press {
                press.id = id.to_string();
            }
            let range = !mood.chosen.is_empty();
            if !range {
                mood.anchor = Some(id.to_string());
            }
            if !mood.chosen.iter().any(|known| known == id) {
                self.choose(mood, done, id, range);
            }
            return;
        }
        let Some(ids) = mood.drag.as_ref().filter(|drag| !drag.keys).map(|drag| drag.ids.clone()) else { return };
        let scene = self.scene(mood, &self.deck(mood));
        let lanes = self.shown_lanes(mood);
        let Some((row, col, at)) = scene.find(id) else { return };
        let rest = &scene.cells[row][col].cards[at + usize::from(low)..];
        let before = rest.iter().find(|card| !ids.contains(&card.id)).map(|card| card.id.clone());
        self.aim(mood, done, drawn(Aim { lane: lanes[col].id.clone(), group: scene.groups[row].clone(), before }, &ids));
    }

    pub(super) fn menu(&self, mood: &mut Mood, done: &mut Done, what: &What, button: bool, poke: &Poke) {
        let same = mood.menu.as_ref().is_some_and(|menu| menu.what == *what && button);
        mood.press = None;
        if same {
            self.shut(mood, done);
            return;
        }
        if mood.drag.is_some() {
            return;
        }
        if let What::Card(id) = what {
            if !self.can("menu") {
                return;
            }
            mood.active = Some(id.clone());
            if !mood.chosen.contains(id) && !mood.chosen.is_empty() {
                mood.chosen.clear();
                self.chose(mood, done);
            }
        }
        let (hot, day) = self.start_at(mood, what);
        mood.menu = Some(Menu { what: what.clone(), at: (!button).then_some(poke.at), up: !button && poke.at.1 > poke.view.1 / 2.0, hot, day });
        done.asks.push(Asks::Focus(self.host()));
    }

    pub(super) fn save_field(&self, mood: &mut Mood, done: &mut Done, id: &str, field: Field, value: &str) {
        let text = Some(value.to_string()).filter(|text| !text.is_empty());
        match field {
            Field::Lane => {
                let home = self.home(mood, id).unwrap_or_default();
                if home.lane != value {
                    self.moves(mood, done, &[id.to_string()], &Aim { lane: value.into(), group: home.group, before: None }, false);
                }
            }
            Field::Title => {
                if let Some(title) = text {
                    self.edit(mood, done, id, "Title changed", |card| card.title = title);
                }
            }
            Field::Text => self.edit(mood, done, id, "Description changed", |card| card.text = text),
            Field::Priority => self.edit(mood, done, id, "Priority changed", |card| card.priority = text.filter(|text| level(text) > 0)),
            Field::Due => self.edit(mood, done, id, "Due date changed", |card| card.due = text),
            Field::Points => match value.replace(',', ".").parse::<f64>() {
                Ok(points) if points.is_finite() && points >= 0.0 => self.edit(mood, done, id, "Points changed", |card| card.points = Some(points)),
                _ if text.is_none() => self.edit(mood, done, id, "Points changed", |card| card.points = None),
                _ => {
                    mood.slips += 1;
                    self.tell(mood, done, "Points are a number, like 3 or 0.5", false, true);
                }
            },
            Field::Blocked => self.edit(mood, done, id, "Blocker changed", |card| card.blocked = text),
        }
    }
}

pub fn cell_key(lane: &str, group: &str) -> String {
    format!("{lane}\t{group}")
}
