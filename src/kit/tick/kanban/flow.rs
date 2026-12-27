use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::item::{level, level_name, Deck, KanbanCard, KanbanLane};
use crate::kit::list::live::natural;
use crate::kit::picker::Date;

pub const NOBODY: &str = "";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aim {
    pub lane: String,
    pub group: String,
    pub before: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sieve {
    pub find: String,
    pub picks: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct Cell {
    pub cards: Vec<Rc<KanbanCard>>,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub groups: Vec<String>,
    pub cells: Vec<Vec<Cell>>,
    pub hidden: usize,
}

pub struct Rule<'a> {
    pub sieve: &'a Sieve,
    pub group: Option<&'a str>,
    pub sort: Option<&'a str>,
    pub today: Option<Date>,
}

pub fn away(due: Option<&str>, today: Option<Date>) -> Option<i64> {
    let date = Date::parse(due?)?;
    today.map(|today| date.days() - today.days())
}

fn due_word(card: &KanbanCard, today: Option<Date>) -> &'static str {
    match away(card.due.as_deref(), today) {
        Some(days) if days < 0 => "Overdue",
        Some(0) => "Today",
        Some(days) if days < 7 => "This week",
        Some(_) => "Later",
        None => "No date",
    }
}

impl Sieve {
    pub fn is_empty(&self) -> bool {
        self.find.trim().is_empty() && self.picks.is_empty()
    }

    pub fn lets(&self, card: &KanbanCard, today: Option<Date>) -> bool {
        let words: Vec<String> = self.find.to_lowercase().split_whitespace().map(str::to_string).collect();
        if !words.iter().all(|word| card.hits(word)) {
            return false;
        }
        let fields: HashSet<&str> = self.picks.iter().map(|(field, _)| field.as_str()).collect();
        fields.into_iter().all(|field| {
            let mut wanted = self.picks.iter().filter(|(known, _)| known == field).map(|(_, value)| value.as_str());
            if field == "due" {
                let own = due_word(card, today);
                return wanted.any(|value| value == own);
            }
            let own = card.values(field);
            wanted.any(|value| if value == NOBODY { own.is_empty() } else { own.iter().any(|one| one == value) })
        })
    }
}

pub fn compare(sort: &str, one: &KanbanCard, two: &KanbanCard) -> Ordering {
    let late = |card: &KanbanCard| card.due.as_deref().and_then(Date::parse).map_or(i64::MAX, Date::days);
    let much = |number: Option<f64>| number.unwrap_or(f64::MIN);
    match sort {
        "priority" => {
            let rank = |card: &KanbanCard| card.priority.as_deref().map_or(0, level);
            rank(two).cmp(&rank(one))
        }
        "due" => late(one).cmp(&late(two)),
        "title" => natural(&one.title, &two.title),
        "points" => much(two.points).total_cmp(&much(one.points)),
        "votes" => two.votes.unwrap_or(0).cmp(&one.votes.unwrap_or(0)),
        "progress" => much(two.share()).total_cmp(&much(one.share())),
        "age" => two.age.unwrap_or(0).cmp(&one.age.unwrap_or(0)),
        _ => Ordering::Equal,
    }
}

pub fn lane_sort<'a>(lane: &'a KanbanLane, board: Option<&'a str>) -> Option<&'a str> {
    board.or(lane.sort.as_deref()).filter(|sort| *sort != "manual")
}

pub fn group_of(card: &KanbanCard, group: Option<&str>) -> String {
    group.and_then(|field| card.values(field).into_iter().next()).filter(|name| name != level_name(0)).unwrap_or_default()
}

pub fn groups(deck: &Deck, group: Option<&str>) -> Vec<String> {
    let Some(field) = group else { return vec![String::new()] };
    let mut known: Vec<String> = Vec::new();
    let mut some = false;
    for card in deck.0.iter() {
        let name = group_of(card, group);
        if name.is_empty() {
            some = true;
        } else if !known.contains(&name) {
            known.push(name);
        }
    }
    if field == "priority" {
        known.sort_by_key(|name| std::cmp::Reverse(level(name)));
    } else {
        known.sort_by(|one, two| natural(one, two));
    }
    if some || known.is_empty() {
        known.push(String::new());
    }
    known
}

pub fn scene(deck: &Deck, lanes: &[KanbanLane], rule: &Rule<'_>) -> Scene {
    let groups = groups(deck, rule.group);
    let rows: HashMap<&str, usize> = groups.iter().enumerate().map(|(at, name)| (name.as_str(), at)).collect();
    let cols: HashMap<&str, usize> = lanes.iter().enumerate().map(|(at, lane)| (lane.id.as_str(), at)).collect();
    let mut cells: Vec<Vec<Cell>> = groups.iter().map(|_| lanes.iter().map(|_| Cell::default()).collect()).collect();
    let mut hidden = 0;
    let open = rule.sieve.is_empty();
    for card in deck.0.iter() {
        let Some(col) = cols.get(card.lane.as_str()) else { continue };
        if !open && !rule.sieve.lets(card, rule.today) {
            hidden += 1;
            continue;
        }
        let row = if rule.group.is_some() { rows.get(group_of(card, rule.group).as_str()).copied().unwrap_or(0) } else { 0 };
        cells[row][*col].cards.push(Rc::clone(card));
    }
    for row in &mut cells {
        for (cell, lane) in row.iter_mut().zip(lanes) {
            if let Some(sort) = lane_sort(lane, rule.sort) {
                cell.cards.sort_by(|one, two| compare(sort, one, two));
            }
        }
    }
    let full = |row: &[Cell]| row.iter().any(|cell| !cell.cards.is_empty());
    if hidden > 0 && cells.iter().any(|row| full(row)) {
        let (groups, cells) = groups.into_iter().zip(cells).filter(|(_, row)| full(row)).unzip();
        return Scene { groups, cells, hidden };
    }
    Scene { groups, cells, hidden }
}

impl Scene {
    pub fn find(&self, id: &str) -> Option<(usize, usize, usize)> {
        self.cells.iter().enumerate().find_map(|(row, cells)| {
            cells.iter().enumerate().find_map(|(col, cell)| cell.cards.iter().position(|card| card.id == id).map(|at| (row, col, at)))
        })
    }

    pub fn spot(&self, lanes: &[KanbanLane], id: &str, without: &[String]) -> Option<Aim> {
        let (row, col, at) = self.find(id)?;
        let before = self.cells[row][col].cards[at + 1..].iter().find(|card| !without.contains(&card.id)).map(|card| card.id.clone());
        Some(Aim { lane: lanes[col].id.clone(), group: self.groups[row].clone(), before })
    }

    pub fn order(&self) -> Vec<String> {
        let wide = self.cells.first().map_or(0, Vec::len);
        (0..wide).flat_map(|col| self.cells.iter().flat_map(move |row| row[col].cards.iter().map(|card| card.id.clone()))).collect()
    }

    pub fn count(&self) -> usize {
        self.cells.iter().flatten().map(|cell| cell.cards.len()).sum()
    }
}

fn steady(places: &[usize]) -> HashSet<usize> {
    let mut tails: Vec<usize> = Vec::new();
    let mut back: Vec<Option<usize>> = vec![None; places.len()];
    for (at, place) in places.iter().enumerate() {
        let spot = tails.partition_point(|tail| places[*tail] < *place);
        back[at] = spot.checked_sub(1).map(|before| tails[before]);
        if spot == tails.len() {
            tails.push(at);
        } else {
            tails[spot] = at;
        }
    }
    let mut kept = HashSet::new();
    let mut next = tails.last().copied();
    while let Some(at) = next {
        kept.insert(at);
        next = back[at];
    }
    kept
}

pub fn movers(old: &Scene, new: &Scene) -> Vec<String> {
    let mut was: HashMap<&str, (usize, usize, usize)> = HashMap::new();
    for (row, cells) in old.cells.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            was.extend(cell.cards.iter().enumerate().map(|(at, card)| (card.id.as_str(), (row, col, at))));
        }
    }
    let same = old.groups == new.groups;
    let mut out = Vec::new();
    for (row, cells) in new.cells.iter().enumerate() {
        for (col, cell) in cells.iter().enumerate() {
            let mut stay: Vec<(usize, &str)> = Vec::new();
            for card in &cell.cards {
                match was.get(card.id.as_str()) {
                    Some((r, c, at)) if (*r == row || !same) && *c == col => stay.push((*at, card.id.as_str())),
                    Some(_) => out.push(card.id.clone()),
                    None => {}
                }
            }
            let places: Vec<usize> = stay.iter().map(|(at, _)| *at).collect();
            let kept = steady(&places);
            out.extend(stay.iter().enumerate().filter(|(at, _)| !kept.contains(at)).map(|(_, (_, id))| (*id).to_string()));
        }
    }
    out
}

pub fn figures(deck: &Deck, lanes: &[KanbanLane], today: Option<Date>) -> Figures {
    let done: HashSet<&str> = lanes.iter().filter(|lane| lane.has("done")).map(|lane| lane.id.as_str()).collect();
    let first = lanes.iter().find(|lane| !lane.has("done")).map(|lane| lane.id.as_str());
    let mut all = Figures::default();
    for card in deck.0.iter() {
        let points = card.points.unwrap_or(0.0);
        all.cards += 1;
        all.points += points;
        if done.contains(card.lane.as_str()) || card.has("done") {
            all.done += 1;
            all.done_points += points;
            continue;
        }
        all.busy += usize::from(Some(card.lane.as_str()) != first);
        all.blocked += usize::from(card.blocked.is_some());
        all.late += usize::from(away(card.due.as_deref(), today).is_some_and(|days| days < 0));
    }
    all
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figures {
    pub cards: usize,
    pub done: usize,
    pub busy: usize,
    pub blocked: usize,
    pub late: usize,
    pub points: f64,
    pub done_points: f64,
}

impl Figures {
    pub fn share(&self) -> f64 {
        let (part, whole) = if self.points > 0.0 { (self.done_points, self.points) } else { (self.done as f64, self.cards as f64) };
        if whole > 0.0 { part / whole * 100.0 } else { 0.0 }
    }
}
