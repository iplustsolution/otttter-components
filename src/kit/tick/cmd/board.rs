use std::cell::RefCell;
use std::rc::Rc;

use super::item::{CmdField, CmdModes, CmdRow};
use super::seek::{rank, relaid, Entry, Query, Words};
use super::sums::answer;
use super::words::{Speech, Word};
use crate::kit::search::closest;

const KEPT: usize = 60;
const LONG_WORD: usize = 16;
const COMPARED: usize = 3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Row(usize),
    Far(usize),
    Option(usize),
    Sign(usize),
    Sum,
    Make,
    Ask,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Find {
    pub what: What,
    pub spots: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub from: usize,
    pub many: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub finds: Vec<Find>,
    pub parts: Vec<Part>,
    pub text: String,
    pub sign: Option<String>,
    pub sum: Option<String>,
    pub mean: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Use {
    pub id: String,
    pub times: u32,
    pub words: Vec<String>,
}

pub fn learn(uses: &mut Vec<Use>, id: &str, typed: &str) {
    let mut one = uses.iter().position(|one| one.id == id).map_or_else(|| Use { id: id.into(), ..Use::default() }, |at| uses.remove(at));
    one.times = one.times.saturating_add(1);
    let word = typed.trim().to_lowercase();
    if !word.is_empty() && word.chars().count() <= LONG_WORD {
        one.words.retain(|old| *old != word);
        one.words.insert(0, word);
        one.words.truncate(4);
    }
    uses.insert(0, one);
    uses.truncate(KEPT);
}

pub fn pack(uses: &[Use]) -> String {
    let bare = |text: &str| text.replace(['\t', '\n', '\r', '\u{1f}'], " ");
    uses.iter().map(|one| format!("{}\t{}\t{}", one.times, bare(&one.id), one.words.iter().map(|word| bare(word)).collect::<Vec<_>>().join("\u{1f}"))).collect::<Vec<_>>().join("\n")
}

pub fn unpack(text: &str) -> Vec<Use> {
    text.lines()
        .take(KEPT)
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let times = fields.next()?.parse().ok()?;
            let id = fields.next().filter(|id| !id.is_empty())?.to_string();
            let words = fields.next().unwrap_or_default().split('\u{1f}').filter(|word| !word.is_empty()).take(4).map(String::from).collect();
            Some(Use { id, times, words })
        })
        .collect()
}

pub fn boost(uses: &[Use], id: &str, typed: &str) -> i32 {
    let Some(at) = uses.iter().position(|one| one.id == id) else { return 0 };
    let one = &uses[at];
    let often = (f64::from(one.times.min(999)) + 1.0).log2() * 14.0;
    let lately = 24 - 6 * at.min(4) as i32;
    let typed = typed.trim().to_lowercase();
    let known = one.words.contains(&typed);
    (often as i32).min(70) + lately + if known { 420 } else { 0 }
}

fn mix(mut sum: u64, text: &str) -> u64 {
    for byte in text.bytes().chain([0xff]) {
        sum = (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    sum
}

fn print(rows: &[CmdRow], up: &[Option<usize>]) -> u64 {
    let mut sum = 0xcbf2_9ce4_8422_2325;
    for (at, row) in rows.iter().enumerate() {
        sum = mix(sum, &row.name);
        for text in [&row.id, &row.text, &row.group, &row.mode, &row.badge].into_iter().flatten().chain(&row.also) {
            sum = mix(sum, text);
        }
        let marks = u64::from(row.pin) | u64::from(row.off.is_some()) << 1 | (up.get(at).copied().flatten().map_or(0, |up| up as u64 + 1) << 2);
        sum = (sum ^ marks).wrapping_mul(0x0100_0000_01b3);
    }
    sum
}

fn entry(row: &CmdRow) -> Entry {
    let mut rest = String::new();
    for text in [&row.text, &row.group, &row.badge, &row.value].into_iter().flatten() {
        rest.push_str(text);
        rest.push(' ');
    }
    Entry { title: Words::of(&row.name), also: row.also.iter().map(|name| Words::of(name)).collect(), rest: Words::of(&rest) }
}

#[derive(Clone, Default)]
pub struct Cache(Rc<RefCell<Store>>);

#[derive(Default)]
struct Store {
    print: Option<u64>,
    entries: Rc<Vec<Entry>>,
    asked: Option<Asked>,
    board: Rc<Board>,
}

#[derive(Clone, PartialEq)]
struct Asked {
    prints: (u64, u64),
    typed: String,
    inside: Option<usize>,
    field: Option<CmdField>,
    uses: Vec<Use>,
    many: usize,
}

pub struct Scene<'a> {
    pub rows: &'a [CmdRow],
    pub up: &'a [Option<usize>],
    pub far: &'a [CmdRow],
    pub modes: &'a CmdModes,
    pub suggest: &'a [String],
    pub uses: &'a [Use],
    pub speech: &'a Speech,
    pub typed: &'a str,
    pub inside: Option<usize>,
    pub field: Option<&'a CmdField>,
    pub recent: usize,
    pub calc: bool,
    pub grouped: bool,
    pub make: bool,
    pub ask: bool,
}

impl Cache {
    pub fn board(&self, scene: &Scene) -> Rc<Board> {
        let mut store = self.0.borrow_mut();
        let now = print(scene.rows, scene.up);
        if store.print != Some(now) {
            store.print = Some(now);
            store.entries = Rc::new(scene.rows.iter().map(entry).collect());
        }
        let asked = Asked {
            prints: (now, print(scene.far, &[])),
            typed: scene.typed.into(),
            inside: scene.inside,
            field: scene.field.cloned(),
            uses: scene.uses.to_vec(),
            many: scene.recent + scene.modes.0.len() * 100 + scene.suggest.len() * 10_000,
        };
        if store.asked.as_ref() != Some(&asked) {
            let entries = Rc::clone(&store.entries);
            store.board = Rc::new(scene.compose(&entries));
            store.asked = Some(asked);
        }
        Rc::clone(&store.board)
    }
}

impl Scene<'_> {
    fn compose(&self, entries: &[Entry]) -> Board {
        if let Some(field) = self.field {
            return self.options(field);
        }
        let sign = self.modes.0.iter().map(|(sign, _)| sign.as_str()).chain(self.calc.then_some("=")).chain((!self.modes.0.is_empty()).then_some("?")).find(|sign| !sign.is_empty() && self.inside.is_none() && self.typed.starts_with(sign));
        let text = sign.map_or(self.typed, |sign| &self.typed[sign.len()..]).trim();
        let mut board = Board { text: text.into(), sign: sign.map(String::from), ..Board::default() };
        match sign {
            Some("=") if self.calc => {
                board.sum = answer(text, true);
                if board.sum.is_some() {
                    board.section(String::new(), vec![Find { what: What::Sum, spots: Vec::new() }]);
                }
                return board;
            }
            Some("?") if !self.modes.0.iter().any(|(sign, _)| sign == "?") => {
                let query = Query::of(text);
                let known = self.modes.0.iter().enumerate().filter_map(|(at, (_, name))| rank(&query, &Entry { title: Words::of(name), ..Entry::default() }).map(|rank| Find { what: What::Sign(at), spots: rank.spots }));
                board.section(self.speech.say(Word::Modes), known.collect());
                return board;
            }
            _ => {}
        }
        if text.is_empty() {
            self.start(&mut board);
            return board;
        }
        self.search(&mut board, entries, text);
        if board.finds.is_empty() && self.far.is_empty() && text.chars().count() > 1 {
            if let Some(turned) = relaid(text) {
                self.search(&mut board, entries, &turned);
            }
            if board.finds.is_empty() {
                board.mean = closest(text, self.rows.iter().take(COMPARED).map(|row| row.name.as_str()));
            }
        }
        self.distant(&mut board, text);
        let same = board.finds.iter().any(|find| self.name(find).is_some_and(|name| name.eq_ignore_ascii_case(text)));
        let extra: Vec<Find> = [(self.make && !same, What::Make), (self.ask, What::Ask)].into_iter().filter(|(on, _)| *on).map(|(_, what)| Find { what, spots: Vec::new() }).collect();
        board.section(String::new(), extra);
        board
    }

    fn name(&self, find: &Find) -> Option<&str> {
        match find.what {
            What::Row(at) => self.rows.get(at).map(|row| row.name.as_str()),
            What::Far(at) => self.far.get(at).map(|row| row.name.as_str()),
            _ => None,
        }
    }

    fn options(&self, field: &CmdField) -> Board {
        let query = Query::of(self.typed);
        let mut found: Vec<(i32, Find)> = field.options.iter().enumerate().filter_map(|(at, name)| rank(&query, &Entry { title: Words::of(name), ..Entry::default() }).map(|rank| (rank.score, Find { what: What::Option(at), spots: rank.spots }))).collect();
        found.sort_by_key(|(score, _)| -score);
        let mut board = Board { text: self.typed.trim().into(), ..Board::default() };
        board.section(field.name.clone(), found.into_iter().map(|(_, find)| find).collect());
        board
    }

    fn wanted<'b>(&self, sign: Option<&'b str>) -> Option<&'b str> {
        sign.filter(|sign| self.rows.iter().any(|row| row.mode.as_deref() == Some(sign)))
    }

    fn start(&self, board: &mut Board) {
        let sign = board.sign.clone();
        let wanted = self.wanted(sign.as_deref());
        let mut left: Vec<bool> = self.rows.iter().zip(self.up).map(|(row, up)| *up == self.inside && row.mode.as_deref() == wanted).collect();
        let mut take = |at: usize| {
            let on = left[at];
            left[at] = false;
            on.then(|| Find { what: What::Row(at), spots: Vec::new() })
        };
        let root = self.inside.is_none() && sign.is_none();
        let mut named = false;
        if root {
            let pinned: Vec<Find> = (0..self.rows.len()).filter(|at| self.rows[*at].pin).filter_map(&mut take).collect();
            let recent: Vec<Find> = self.uses.iter().take(KEPT).filter_map(|one| self.rows.iter().position(|row| row.key() == one.id)).filter_map(&mut take).take(self.recent).collect();
            let wanted: Vec<Find> = self.suggest.iter().filter_map(|id| self.rows.iter().position(|row| row.key() == id)).filter_map(&mut take).collect();
            for (word, finds) in [(Word::Pinned, pinned), (Word::Recent, recent), (Word::Suggested, wanted)] {
                named |= !finds.is_empty();
                board.section(self.speech.say(word), finds);
            }
        }
        let mut groups: Vec<(&str, Vec<Find>)> = Vec::new();
        for (at, row) in self.rows.iter().enumerate() {
            if let Some(find) = take(at) {
                let name = row.group.as_deref().unwrap_or_default();
                match groups.iter_mut().find(|(known, _)| *known == name) {
                    Some((_, finds)) => finds.push(find),
                    None => groups.push((name, vec![find])),
                }
            }
        }
        for (name, finds) in groups {
            let name = if name.is_empty() && named { self.speech.say(Word::Commands) } else { name.to_string() };
            board.section(name, finds);
        }
        if root {
            self.distant(board, "");
        }
    }

    fn below(&self, mut at: usize) -> Option<i32> {
        let mut deep = 0;
        loop {
            if self.up[at] == self.inside {
                return Some(deep);
            }
            at = self.up[at]?;
            deep += 1;
        }
    }

    fn search(&self, board: &mut Board, entries: &[Entry], text: &str) {
        let query = Query::of(text);
        if query.is_empty() {
            return;
        }
        let sign = board.sign.clone();
        let wanted = self.wanted(sign.as_deref());
        let mut found: Vec<(i32, usize, Vec<usize>)> = Vec::new();
        for (at, one) in entries.iter().enumerate() {
            if sign.is_some() && self.rows[at].mode.as_deref() != wanted {
                continue;
            }
            let Some(rank) = rank(&query, one) else { continue };
            let Some(deep) = self.below(at) else { continue };
            let row = &self.rows[at];
            let score = rank.score + boost(self.uses, row.key(), text) - 30 * deep - if row.off.is_some() { 200 } else { 0 };
            found.push((score, at, rank.spots));
        }
        found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let least = found.first().map_or(0, |(best, ..)| if *best > 760 { 330 } else { 0 });
        found.retain(|(score, ..)| *score >= least);
        if self.calc && sign.is_none() {
            board.sum = answer(text, false);
            if board.sum.is_some() {
                board.section(String::new(), vec![Find { what: What::Sum, spots: Vec::new() }]);
            }
        }
        if !self.grouped {
            return board.section(String::new(), found.into_iter().map(|(_, at, spots)| Find { what: What::Row(at), spots }).collect());
        }
        let mut groups: Vec<(&str, Vec<Find>)> = Vec::new();
        for (_, at, spots) in found {
            let name = self.rows[at].group.as_deref().unwrap_or_default();
            let find = Find { what: What::Row(at), spots };
            match groups.iter_mut().find(|(known, _)| *known == name) {
                Some((_, finds)) => finds.push(find),
                None => groups.push((name, vec![find])),
            }
        }
        for (name, finds) in groups {
            board.section(name.to_string(), finds);
        }
    }

    fn distant(&self, board: &mut Board, text: &str) {
        if board.sign.is_some() || self.inside.is_some() {
            return;
        }
        let query = Query::of(text);
        let mut groups: Vec<(&str, Vec<Find>)> = Vec::new();
        for (at, row) in self.far.iter().enumerate() {
            let spots = rank(&query, &entry(row)).map(|rank| rank.spots).unwrap_or_default();
            let name = row.group.as_deref().unwrap_or_default();
            let find = Find { what: What::Far(at), spots };
            match groups.iter_mut().find(|(known, _)| *known == name) {
                Some((_, finds)) => finds.push(find),
                None => groups.push((name, vec![find])),
            }
        }
        for (name, finds) in groups {
            board.section(if name.is_empty() { self.speech.say(Word::Results) } else { name.to_string() }, finds);
        }
    }
}

impl Board {
    fn section(&mut self, name: String, finds: Vec<Find>) {
        if finds.is_empty() {
            return;
        }
        self.parts.push(Part { name, from: self.finds.len(), many: finds.len() });
        self.finds.extend(finds);
    }
}
