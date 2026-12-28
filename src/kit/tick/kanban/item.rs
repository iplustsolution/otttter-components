use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::rc::Rc;

use crate::kit::picker::Date;
use crate::kit::when::{read, tongue};
use crate::{Color, Maybe, Num, Rows, Strs, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KanbanCard {
    pub id: String,
    pub title: String,
    pub lane: String,
    pub text: Option<String>,
    pub kind: Option<String>,
    pub priority: Option<String>,
    pub due: Option<String>,
    pub cover: Option<String>,
    pub branch: Option<String>,
    pub request: Option<String>,
    pub blocked: Option<String>,
    pub parent: Option<String>,
    pub spent: Option<String>,
    pub status: Option<String>,
    pub href: Option<String>,
    pub icon: Option<Visual>,
    pub color: Option<Color>,
    pub labels: Vec<CardLabel>,
    pub people: Vec<CardPerson>,
    pub steps: Vec<(String, bool)>,
    pub fields: Vec<(String, String)>,
    pub points: Option<f64>,
    pub progress: Option<f64>,
    pub tasks: Option<(u32, u32)>,
    pub comments: Option<u32>,
    pub files: Option<u32>,
    pub links: Option<u32>,
    pub votes: Option<u32>,
    pub age: Option<u32>,
    pub words: Vec<String>,
}

pub fn taskcard(title: impl ToString) -> KanbanCard {
    KanbanCard { title: title.to_string(), ..KanbanCard::default() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardLabel {
    pub name: String,
    pub color: Option<Color>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardPerson {
    pub name: String,
    pub image: Option<String>,
}

impl<A: ToString> From<A> for CardLabel {
    fn from(name: A) -> CardLabel {
        CardLabel { name: name.to_string(), color: None }
    }
}

impl<A: ToString> From<A> for CardPerson {
    fn from(name: A) -> CardPerson {
        CardPerson { name: name.to_string(), image: None }
    }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl Maybe) -> Self {
            self.$name = $name.maybe();
            self
        }
    )*};
}

macro_rules! counts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl Into<Num>) -> Self {
            self.$name = Some($name.into().get().max(0.0) as u32);
            self
        }
    )*};
}

macro_rules! marks {
    ($($name:ident)*) => {$(
        pub fn $name(self) -> Self {
            self.mark(stringify!($name), true)
        }
    )*};
}

impl KanbanCard {
    texts!(text kind priority due cover branch request blocked parent spent status href);
    counts!(comments files links votes age);
    marks!(locked new saving done);

    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn lane(mut self, lane: impl ToString) -> Self {
        self.lane = lane.to_string();
        self
    }

    pub fn mark(mut self, word: &str, on: bool) -> Self {
        self.words.retain(|known| known != word);
        if on {
            self.words.push(word.into());
        }
        self
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.iter().any(|known| known == word)
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn labels(mut self, labels: impl Into<Strs>) -> Self {
        self.labels.extend(labels.into().0.into_iter().map(CardLabel::from));
        self
    }

    pub fn label(mut self, name: impl ToString, color: impl Into<Color>) -> Self {
        self.labels.push(CardLabel { name: name.to_string(), color: Some(color.into()) });
        self
    }

    pub fn people(mut self, people: impl Into<Strs>) -> Self {
        self.people.extend(people.into().0.into_iter().map(CardPerson::from));
        self
    }

    pub fn person(mut self, name: impl ToString, image: impl Maybe) -> Self {
        self.people.push(CardPerson { name: name.to_string(), image: image.maybe() });
        self
    }

    pub fn step(mut self, name: impl ToString, done: bool) -> Self {
        self.steps.push((name.to_string(), done));
        self
    }

    pub fn steps(mut self, steps: impl Into<Strs>, done: usize) -> Self {
        self.steps = steps.into().0.into_iter().enumerate().map(|(at, name)| (name, at < done)).collect();
        self
    }

    pub fn field(mut self, name: impl ToString, value: impl ToString) -> Self {
        let name = name.to_string();
        self.fields.retain(|(known, _)| *known != name);
        self.fields.push((name, value.to_string()));
        self
    }

    pub fn points(mut self, points: impl Into<Num>) -> Self {
        self.points = Some(points.into().get());
        self
    }

    pub fn progress(mut self, share: impl Into<Num>) -> Self {
        self.progress = Some(share.into().get().clamp(0.0, 100.0));
        self
    }

    pub fn tasks(mut self, done: u32, total: u32) -> Self {
        self.tasks = Some((done.min(total), total));
        self
    }

    pub fn share(&self) -> Option<f64> {
        if self.steps.is_empty() {
            return self.progress;
        }
        let done = self.steps.iter().filter(|(_, done)| *done).count();
        Some(done as f64 / self.steps.len() as f64 * 100.0)
    }

    pub fn hits(&self, needle: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(needle);
        let texts = [&self.text, &self.kind, &self.priority, &self.parent, &self.branch, &self.status];
        needle.is_empty()
            || has(&self.title)
            || has(&self.id)
            || texts.into_iter().flatten().any(|text| has(text))
            || self.labels.iter().any(|label| has(&label.name))
            || self.people.iter().any(|person| has(&person.name))
            || self.fields.iter().any(|(_, value)| has(value))
    }

    pub fn values(&self, field: &str) -> Vec<String> {
        match field {
            "person" | "people" => self.people.iter().map(|person| person.name.clone()).collect(),
            "label" | "labels" => self.labels.iter().map(|label| label.name.clone()).collect(),
            "priority" => self.priority.iter().map(|word| level_name(level(word)).to_string()).collect(),
            "kind" => self.kind.iter().cloned().collect(),
            "parent" => self.parent.iter().cloned().collect(),
            "status" => self.status.iter().cloned().collect(),
            other => self.fields.iter().filter(|(name, _)| name.eq_ignore_ascii_case(other)).map(|(_, value)| value.clone()).collect(),
        }
    }

    pub fn put(&mut self, field: &str, from: &str, to: &str) {
        let new = to.maybe();
        match field {
            "person" | "people" => {
                let at = self.people.iter().position(|person| person.name == from).unwrap_or(0);
                self.people.retain(|person| person.name != from && person.name != to);
                if new.is_some() {
                    self.people.insert(at.min(self.people.len()), CardPerson::from(to));
                }
            }
            "label" | "labels" => {
                let at = self.labels.iter().position(|label| label.name == from).unwrap_or(0);
                self.labels.retain(|label| label.name != from && label.name != to);
                if new.is_some() {
                    self.labels.insert(at.min(self.labels.len()), CardLabel::from(to));
                }
            }
            "priority" => self.priority = new.map(|word| word.to_lowercase()),
            "kind" => self.kind = new,
            "parent" => self.parent = new,
            "status" => self.status = new,
            other => {
                self.fields.retain(|(name, _)| !name.eq_ignore_ascii_case(other));
                self.fields.extend(new.map(|value| (other.to_string(), value)));
            }
        }
    }
}

pub fn level(word: &str) -> u8 {
    match word.trim().to_lowercase().as_str() {
        "urgent" | "critical" | "p0" | "highest" => 4,
        "high" | "p1" => 3,
        "medium" | "normal" | "p2" => 2,
        "low" | "p3" => 1,
        _ => 0,
    }
}

pub fn level_name(level: u8) -> &'static str {
    match level {
        4 => "Urgent",
        3 => "High",
        2 => "Medium",
        1 => "Low",
        _ => "None",
    }
}

macro_rules! plain {
    ($($ty:ty)*) => {$(
        impl From<$ty> for KanbanCard {
            fn from(title: $ty) -> KanbanCard {
                taskcard(title)
            }
        }
    )*};
}
plain!(&str String &String char i32 i64 u32 u64 usize f64);

impl From<&KanbanCard> for KanbanCard {
    fn from(card: &KanbanCard) -> KanbanCard {
        card.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KanbanCards {
    Rows(Vec<Vec<KanbanCard>>),
    Flat(Vec<KanbanCard>),
}

impl Default for KanbanCards {
    fn default() -> KanbanCards {
        KanbanCards::Rows(Vec::new())
    }
}

impl From<Vec<KanbanCard>> for KanbanCards {
    fn from(cards: Vec<KanbanCard>) -> KanbanCards {
        KanbanCards::Flat(cards)
    }
}

impl<const N: usize> From<[KanbanCard; N]> for KanbanCards {
    fn from(cards: [KanbanCard; N]) -> KanbanCards {
        KanbanCards::Flat(cards.into())
    }
}

impl From<&[KanbanCard]> for KanbanCards {
    fn from(cards: &[KanbanCard]) -> KanbanCards {
        KanbanCards::Flat(cards.to_vec())
    }
}

impl From<&Vec<KanbanCard>> for KanbanCards {
    fn from(cards: &Vec<KanbanCard>) -> KanbanCards {
        KanbanCards::Flat(cards.clone())
    }
}

impl From<Vec<Vec<KanbanCard>>> for KanbanCards {
    fn from(rows: Vec<Vec<KanbanCard>>) -> KanbanCards {
        KanbanCards::Rows(rows)
    }
}

impl<const N: usize> From<[Vec<KanbanCard>; N]> for KanbanCards {
    fn from(rows: [Vec<KanbanCard>; N]) -> KanbanCards {
        KanbanCards::Rows(rows.into())
    }
}

impl From<Rows> for KanbanCards {
    fn from(rows: Rows) -> KanbanCards {
        KanbanCards::Rows(rows.0.into_iter().map(|row| row.into_iter().map(taskcard).collect()).collect())
    }
}

pub struct Given<T>(Cell<Option<T>>);

impl<T> Given<T> {
    pub fn new(given: T) -> Given<T> {
        Given(Cell::new(Some(given)))
    }
}

pub trait AsCards {
    fn cards(&self) -> KanbanCards;
}

impl<T: Into<KanbanCards>> AsCards for &Given<T> {
    fn cards(&self) -> KanbanCards {
        self.0.take().map(Into::into).unwrap_or_default()
    }
}

pub trait AsRows {
    fn cards(&self) -> KanbanCards;
}

impl<T: Into<Rows>> AsRows for &&Given<T> {
    fn cards(&self) -> KanbanCards {
        self.0.take().map(|given| KanbanCards::from(given.into())).unwrap_or_default()
    }
}

pub trait AsLazy {
    fn cards(&self) -> KanbanCards;
}

impl<T: Deref> AsLazy for Given<T>
where
    for<'a> KanbanCards: From<&'a T::Target>,
{
    fn cards(&self) -> KanbanCards {
        self.0.take().map(|given| KanbanCards::from(&*given)).unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KanbanLane {
    pub id: String,
    pub title: String,
    pub text: Option<String>,
    pub color: Option<Color>,
    pub icon: Option<Visual>,
    pub limit: Option<u32>,
    pub sort: Option<String>,
    pub from: Option<Vec<String>>,
    pub to: Option<Vec<String>>,
    pub why: Option<String>,
    pub empty: Option<String>,
    pub foot: Option<String>,
    pub words: Vec<String>,
}

pub fn tasklane(title: impl ToString) -> KanbanLane {
    KanbanLane { title: title.to_string(), ..KanbanLane::default() }
}

impl KanbanLane {
    texts!(text sort why empty foot);
    counts!(limit);
    marks!(strict done folded locked tidy);

    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn mark(mut self, word: &str, on: bool) -> Self {
        self.words.retain(|known| known != word);
        if on {
            self.words.push(word.into());
        }
        self
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.iter().any(|known| known == word)
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn from(mut self, lanes: impl Into<Strs>) -> Self {
        self.from = Some(lanes.into().0);
        self
    }

    pub fn to(mut self, lanes: impl Into<Strs>) -> Self {
        self.to = Some(lanes.into().0);
        self
    }

    pub fn is(&self, name: &str) -> bool {
        self.id == name || self.title.eq_ignore_ascii_case(name)
    }
}

macro_rules! plain_lane {
    ($($ty:ty)*) => {$(
        impl From<$ty> for KanbanLane {
            fn from(title: $ty) -> KanbanLane {
                tasklane(title)
            }
        }
    )*};
}
plain_lane!(&str String &String char i32 i64 u32 u64 usize);

impl From<&KanbanLane> for KanbanLane {
    fn from(lane: &KanbanLane) -> KanbanLane {
        lane.clone()
    }
}

impl<A: ToString, B: Into<Num>> From<(A, B)> for KanbanLane {
    fn from((title, limit): (A, B)) -> KanbanLane {
        tasklane(title).limit(limit)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KanbanLanes(pub Vec<KanbanLane>);

impl<L: Into<KanbanLane>, const N: usize> From<[L; N]> for KanbanLanes {
    fn from(lanes: [L; N]) -> KanbanLanes {
        KanbanLanes(lanes.into_iter().map(Into::into).collect())
    }
}

impl<L: Into<KanbanLane> + Clone, const N: usize> From<&[L; N]> for KanbanLanes {
    fn from(lanes: &[L; N]) -> KanbanLanes {
        KanbanLanes(lanes.iter().cloned().map(Into::into).collect())
    }
}

impl<L: Into<KanbanLane>> From<Vec<L>> for KanbanLanes {
    fn from(lanes: Vec<L>) -> KanbanLanes {
        KanbanLanes(lanes.into_iter().map(Into::into).collect())
    }
}

impl<L: Into<KanbanLane> + Clone> From<&Vec<L>> for KanbanLanes {
    fn from(lanes: &Vec<L>) -> KanbanLanes {
        KanbanLanes(lanes.iter().cloned().map(Into::into).collect())
    }
}

impl<L: Into<KanbanLane> + Clone> From<&[L]> for KanbanLanes {
    fn from(lanes: &[L]) -> KanbanLanes {
        KanbanLanes(lanes.iter().cloned().map(Into::into).collect())
    }
}

impl From<&str> for KanbanLanes {
    fn from(text: &str) -> KanbanLanes {
        KanbanLanes::from(Strs::from(text))
    }
}

impl From<String> for KanbanLanes {
    fn from(text: String) -> KanbanLanes {
        KanbanLanes::from(Strs::from(text))
    }
}

impl From<Strs> for KanbanLanes {
    fn from(titles: Strs) -> KanbanLanes {
        KanbanLanes(titles.0.into_iter().map(tasklane).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KanbanMove {
    pub card: String,
    pub from: String,
    pub to: String,
    pub place: usize,
    pub before: String,
    pub cards: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KanbanNews {
    pub lane: String,
    pub what: String,
    pub title: String,
    pub place: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Deck(pub Rc<Vec<Rc<KanbanCard>>>);

impl PartialEq for Deck {
    fn eq(&self, other: &Deck) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || (self.0.len() == other.0.len() && self.0.iter().zip(other.0.iter()).all(|(a, b)| Rc::ptr_eq(a, b) || a == b))
    }
}

impl Deck {
    pub fn new(cards: Vec<Rc<KanbanCard>>) -> Deck {
        Deck(Rc::new(cards))
    }

    pub fn find(&self, id: &str) -> Option<&Rc<KanbanCard>> {
        self.0.iter().find(|card| card.id == id)
    }

    pub fn change(&self, id: &str, edit: impl FnOnce(&mut KanbanCard)) -> Deck {
        let mut cards = (*self.0).clone();
        if let Some(card) = cards.iter_mut().find(|card| card.id == id) {
            edit(Rc::make_mut(card));
        }
        Deck::new(cards)
    }

    pub fn without(&self, ids: &[String]) -> Deck {
        Deck::new(self.0.iter().filter(|card| !ids.contains(&card.id)).cloned().collect())
    }

    pub fn free(&self, wanted: &str) -> String {
        let taken = |name: &str| self.0.iter().any(|card| card.id == name);
        if !wanted.is_empty() && !taken(wanted) {
            return wanted.to_string();
        }
        (2..).map(|turn| format!("{wanted} {turn}")).find(|name| !taken(name)).unwrap_or_default()
    }

    pub fn place(&self, ids: &[String], lane: &str, before: Option<&str>, touch: &dyn Fn(&mut KanbanCard)) -> Deck {
        let mut moving: Vec<Rc<KanbanCard>> = ids.iter().filter_map(|id| self.find(id).cloned()).collect();
        for card in &mut moving {
            let card = Rc::make_mut(card);
            card.lane = lane.to_string();
            touch(card);
        }
        let mut rest: Vec<Rc<KanbanCard>> = self.0.iter().filter(|card| !ids.contains(&card.id)).cloned().collect();
        let end = || rest.iter().rposition(|card| card.lane == lane).map_or(rest.len(), |at| at + 1);
        let at = before.and_then(|id| rest.iter().position(|card| card.id == id)).unwrap_or_else(end);
        rest.splice(at..at, moving);
        Deck::new(rest)
    }
}

pub fn named_lanes(lanes: Vec<KanbanLane>, rows: usize) -> Vec<KanbanLane> {
    let mut known = HashSet::new();
    let more = (lanes.len()..rows).map(|at| tasklane(format!("Column {}", at + 1)));
    let mut out: Vec<KanbanLane> = Vec::with_capacity(rows.max(lanes.len()));
    for mut lane in lanes.into_iter().chain(more) {
        let base = if lane.id.is_empty() { lane.title.clone() } else { lane.id.clone() };
        let mut name = base.clone();
        let mut turn = 1;
        while !known.insert(name.clone()) {
            turn += 1;
            name = format!("{base} {turn}");
        }
        lane.id = name;
        out.push(lane);
    }
    out
}

impl KanbanCards {
    pub fn rows(&self) -> usize {
        match self {
            KanbanCards::Rows(rows) => rows.len(),
            KanbanCards::Flat(_) => 0,
        }
    }

    pub fn settle(self, lanes: &[KanbanLane]) -> Deck {
        let first = lanes.first().map(|lane| lane.id.clone()).unwrap_or_default();
        let all: Vec<KanbanCard> = match self {
            KanbanCards::Rows(rows) => {
                let placed = rows.into_iter().enumerate().flat_map(|(at, row)| {
                    let lane = lanes.get(at).map(|lane| lane.id.clone()).unwrap_or_default();
                    row.into_iter().map(move |card| KanbanCard { lane: lane.clone(), ..card })
                });
                placed.collect()
            }
            KanbanCards::Flat(cards) => {
                let placed = cards.into_iter().map(|card| {
                    let lane = lanes.iter().find(|lane| lane.is(&card.lane)).map_or_else(|| first.clone(), |lane| lane.id.clone());
                    KanbanCard { lane, ..card }
                });
                placed.collect()
            }
        };
        let (mut known, mut turns) = (HashSet::new(), HashMap::new());
        let named = all.into_iter().map(|mut card| {
            let base = if card.id.is_empty() { card.title.clone() } else { card.id.clone() };
            let turn = turns.entry(base.clone()).or_insert(1);
            let mut name = base.clone();
            while !known.insert(name.clone()) {
                *turn += 1;
                name = format!("{base} {turn}");
            }
            card.id = name;
            Rc::new(card)
        });
        Deck::new(named.collect())
    }
}

fn by_lane(deck: &Deck, lanes: &[KanbanLane]) -> Vec<Vec<KanbanCard>> {
    let mut rows = vec![Vec::new(); lanes.len()];
    let places: HashMap<&str, usize> = lanes.iter().enumerate().map(|(at, lane)| (lane.id.as_str(), at)).collect();
    for card in deck.0.iter() {
        if let Some(at) = places.get(card.lane.as_str()) {
            rows[*at].push((**card).clone());
        }
    }
    rows
}

pub trait KanbanStore: Clone + 'static {
    fn read(&self) -> KanbanCards;
    fn write(deck: &Deck, lanes: &[KanbanLane]) -> Self;
}

impl KanbanStore for Vec<Vec<String>> {
    fn read(&self) -> KanbanCards {
        KanbanCards::Rows(self.iter().map(|row| row.iter().map(taskcard).collect()).collect())
    }
    fn write(deck: &Deck, lanes: &[KanbanLane]) -> Self {
        by_lane(deck, lanes).into_iter().map(|row| row.into_iter().map(|card| card.title).collect()).collect()
    }
}

impl KanbanStore for Vec<Vec<KanbanCard>> {
    fn read(&self) -> KanbanCards {
        KanbanCards::Rows(self.clone())
    }
    fn write(deck: &Deck, lanes: &[KanbanLane]) -> Self {
        by_lane(deck, lanes)
    }
}

impl KanbanStore for Vec<KanbanCard> {
    fn read(&self) -> KanbanCards {
        KanbanCards::Flat(self.clone())
    }
    fn write(deck: &Deck, _: &[KanbanLane]) -> Self {
        deck.0.iter().map(|card| (**card).clone()).collect()
    }
}

pub struct Quick {
    pub card: KanbanCard,
    pub marks: Vec<(&'static str, String)>,
}

pub fn quick(text: &str, people: &[CardPerson], labels: &[CardLabel], today: Option<Date>) -> Quick {
    let mut card = KanbanCard::default();
    let mut marks = Vec::new();
    let mut title: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        let mut letters = word.chars();
        let (sign, body) = (letters.next().unwrap_or_default(), letters.as_str());
        let plain = body.replace(['_', '-'], " ");
        match sign {
            '#' if !body.is_empty() => {
                let known = labels.iter().find(|label| label.name.eq_ignore_ascii_case(&plain) || label.name.eq_ignore_ascii_case(body));
                let label = known.cloned().unwrap_or_else(|| CardLabel::from(body));
                marks.push(("label", label.name.clone()));
                card.labels.push(label);
            }
            '@' if !body.is_empty() => {
                let start = plain.to_lowercase();
                let known = people.iter().find(|person| person.name.to_lowercase().starts_with(&start));
                let person = known.cloned().unwrap_or_else(|| CardPerson::from(&plain));
                marks.push(("person", person.name.clone()));
                card.people.push(person);
            }
            '!' if level(body) > 0 => {
                let name = level_name(level(body));
                marks.push(("priority", name.to_string()));
                card.priority = Some(name.to_lowercase());
            }
            '~' if body.parse::<f64>().is_ok() => {
                card.points = body.parse().ok();
                marks.push(("points", body.to_string()));
            }
            '^' if read(&plain, today, tongue(None)).or_else(|| Date::parse(body)).is_some() => {
                let date = Date::parse(body).or_else(|| read(&plain, today, tongue(None)));
                card.due = date.map(iso);
                marks.push(("due", date.map(near).unwrap_or_default()));
            }
            _ => title.push(word),
        }
    }
    card.title = title.join(" ");
    Quick { card, marks }
}

pub fn iso(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

pub fn near(date: Date) -> String {
    format!("{} {}", date.day, &date.month_name()[..3])
}
