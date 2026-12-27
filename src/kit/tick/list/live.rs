use std::cmp::Ordering;
use std::rc::Rc;

use super::item::{change, drop_all, find, flat, listrow, named, rowact, ListMove, ListRow, ListRows, RowAct};
use super::{view, Extra, Listing, Packed};
use crate::kit::short_hash;
use crate::kit::stat::figure;
use crate::kit::tick::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use crate::Num;

pub const STEP: f64 = 76.0;
const SLIP: f64 = 6.0;
const NEAR: f64 = 34.0;
const BEYOND: f64 = 96.0;
const LEAVE: u32 = 260;
const LAND: u32 = 340;
const REGRET: u32 = 7000;
const PARTY: u32 = 1900;
const PAUSE: u32 = 900;

type Out = Deeds<ListRows>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Press(String),
    Tick(String),
    Pick(String),
    Switch(String),
    Key(String),
    Fold(String),
    Open(String),
    Edit(String),
    Type,
    TypeKey(String),
    Leave(String),
    Draft,
    DraftKey,
    Add,
    Remove(String),
    Gone(u32),
    Undo,
    Calm(u32),
    Do(String, String),
    Bulk(String),
    BulkRemove,
    All,
    Nothing,
    Hold(String),
    Pull(String),
    Let(String),
    Quit,
    Grab(String),
    Edge,
    Track,
    Over(usize, usize),
    Drop,
    Land(u32),
    Shift(String),
    Move(String, bool),
    Menu(String),
    MenuKey(String, usize),
    Shut,
    Find,
    FindKey,
    Wipe,
    Only(String),
    Sort(String),
    See,
    Cheer(u32),
    Hush(u32),
    More,
    Near,
    Retry,
    Letter(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Grab {
    pub id: String,
    pub from: f64,
    pub top: f64,
    pub by: f64,
    pub left: f64,
    pub aside: f64,
    pub tall: Option<f64>,
    pub to: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    pub row: ListRow,
    pub lane: usize,
    pub at: usize,
    pub side: Option<Side>,
    pub mark: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Regret {
    pub mark: u32,
    pub text: String,
    pub rows: Vec<ListRow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub picked: Vec<String>,
    pub anchor: Option<String>,
    pub find: String,
    pub only: String,
    pub sort: String,
    pub down: bool,
    pub edit: Option<(String, String)>,
    pub draft: String,
    pub undo: Option<Regret>,
    pub ghosts: Vec<Ghost>,
    pub hold: Option<(String, f64, f64, f64)>,
    pub pull: f64,
    pub swung: Option<(String, Side)>,
    pub grab: Option<Grab>,
    pub land: Option<(String, (f64, f64), i64, u32)>,
    pub still: bool,
    pub menu: Option<String>,
    pub seek: String,
    pub sought: u32,
    pub folds: Vec<String>,
    pub shown: usize,
    pub asked: usize,
    pub party: Option<u32>,
    pub seen: u32,
    pub mark: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub name: Option<String>,
    pub rows: Vec<ListRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Own(RowAct),
    Edit,
    Up,
    Down,
    Delete,
    Sort(String),
}

pub struct Kit {
    pub p: Listing<()>,
    pub uid: String,
    pub id: String,
    packed: Packed,
}

pub(super) struct Live<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub said: &'a str,
}

pub fn act(deed: Deed) -> Act {
    Act::List(deed)
}

fn number(row: &ListRow, by: &str) -> Option<f64> {
    match by {
        "amount" | "price" => row.amount.as_ref().map(|(amount, _)| *amount),
        "progress" => row.progress,
        "rating" => row.rating,
        "count" => row.count.map(f64::from),
        "value" => row.value.as_deref().and_then(figure::read),
        _ => None,
    }
}

fn words(row: &ListRow, by: &str) -> String {
    let text = match by {
        "text" => row.text.clone(),
        "time" | "date" => row.time.clone(),
        "status" => row.status.clone(),
        "kind" => row.kind.clone(),
        "value" => row.value.clone(),
        _ => Some(row.title.clone()),
    };
    text.unwrap_or_default().to_lowercase()
}

pub fn natural(one: &str, two: &str) -> Ordering {
    let (mut one, mut two) = (one.chars().peekable(), two.chars().peekable());
    loop {
        match (one.peek().copied(), two.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(a), Some(b)) if a.is_ascii_digit() && b.is_ascii_digit() => {
                let read = |digits: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut value = 0u64;
                    while let Some(digit) = digits.peek().and_then(|letter| letter.to_digit(10)) {
                        value = value.saturating_mul(10).saturating_add(u64::from(digit));
                        digits.next();
                    }
                    value
                };
                let order = read(&mut one).cmp(&read(&mut two));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(a), Some(b)) => {
                if a != b {
                    return a.cmp(&b);
                }
                one.next();
                two.next();
            }
        }
    }
}

pub fn compare(one: &ListRow, two: &ListRow, by: &str) -> Ordering {
    match by {
        "done" => return one.has("done").cmp(&two.has("done")),
        "unread" => return two.has("unread").cmp(&one.has("unread")),
        _ => {}
    }
    match (number(one, by), number(two, by)) {
        (Some(a), Some(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        _ => natural(&words(one, by), &words(two, by)),
    }
}

impl Listing<()> {
    pub(super) fn lane_of(&self, row: &ListRow) -> Option<String> {
        let by = self.group_by.as_deref().unwrap_or(if self.lay() == "contacts" && row.group.is_none() { "letter" } else { "group" });
        match by {
            "letter" => Some(row.initial()),
            "kind" => row.kind.clone(),
            "status" => row.status.clone(),
            "time" => row.time.clone(),
            "none" => None,
            _ => row.group.clone(),
        }
    }

    pub(super) fn lanes(&self, rows: Vec<ListRow>, keep: bool) -> Vec<Lane> {
        let mut out: Vec<Lane> = Vec::new();
        if keep && self.lay() == "board" {
            let given = self.items.iter().flat_map(|rows| &rows.0).filter_map(|row| self.lane_of(row));
            for name in self.notes.iter().flat_map(|notes| &notes.0).map(|(name, _)| name.clone()).chain(given) {
                if !out.iter().any(|lane| lane.name.as_ref() == Some(&name)) {
                    out.push(Lane { name: Some(name), rows: Vec::new() });
                }
            }
        }
        for row in rows {
            let name = self.lane_of(&row);
            match out.iter_mut().find(|lane| lane.name == name) {
                Some(lane) => lane.rows.push(row),
                None => out.push(Lane { name, rows: vec![row] }),
            }
        }
        out
    }
}

fn place(rows: &mut Vec<ListRow>, row: ListRow, before: Option<&String>, after: Option<&String>) -> usize {
    let spot = |id: Option<&String>, rows: &[ListRow]| id.and_then(|id| rows.iter().position(|one| one.id == *id));
    let at = spot(before, rows).or_else(|| spot(after, rows).map(|at| at + 1)).unwrap_or(rows.len());
    rows.insert(at, row);
    at
}

impl Kit {
    pub fn new<N>(p: Listing<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, extra) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("list-{uid}"));
        let (packed, slots) = Packed::pack(extra);
        (Kit { p, uid: uid.into(), id, packed }, slots)
    }

    pub fn has(&self, word: &str) -> bool {
        self.p.has(word)
    }

    pub fn spot(&self, id: &str) -> String {
        format!("{}-{}", self.id, short_hash(id))
    }

    pub fn ticks(&self) -> bool {
        self.p.lay() == "checklist" || self.p.ontick.is_some()
    }

    pub fn many(&self) -> bool {
        self.has("many")
    }

    pub fn picks(&self) -> bool {
        self.many() || self.has("pick") || self.p.onpick.is_some() || self.p.picked.is_some()
    }

    pub fn edits(&self) -> bool {
        self.has("edit") || self.p.onedit.is_some()
    }

    pub fn deletes(&self) -> bool {
        self.has("delete") || self.p.ondelete.is_some()
    }

    pub fn adds(&self) -> bool {
        self.has("add") || self.p.add.is_some() || self.p.onadd.is_some()
    }

    pub fn sorts(&self, mood: &Mood) -> bool {
        (self.has("reorder") || self.p.onmove.is_some()) && mood.find.trim().is_empty() && mood.only.is_empty() && mood.sort.is_empty()
    }

    pub fn swipes(&self, row: &ListRow, side: Side) -> Vec<RowAct> {
        let (own, all) = match side {
            Side::Left => (&row.left, &self.p.left),
            Side::Right => (&row.right, &self.p.right),
        };
        let mut acts = if own.is_empty() { all.clone().unwrap_or_default().0 } else { own.clone() };
        if side == Side::Right && self.deletes() && !acts.iter().any(|act| act.name == "Delete") {
            acts.push(rowact("Delete"));
        }
        if row.has("locked") {
            acts.clear();
        }
        acts
    }

    pub fn slides(&self, row: &ListRow) -> bool {
        [Side::Left, Side::Right].into_iter().any(|side| !self.swipes(row, side).is_empty())
    }

    pub fn opens(&self, row: &ListRow) -> bool {
        self.p.onopen.is_some() || row.href.is_some()
    }

    pub fn has_main(&self, row: &ListRow) -> bool {
        self.opens(row) || self.picks() || self.ticks() || (self.edits() && !row.has("locked"))
    }

    pub fn home(&self, mood: &Mood, row: &ListRow) -> String {
        let spot = self.spot(&row.id);
        if self.has_main(row) {
            spot
        } else if self.sorts(mood) {
            format!("{spot}-grip")
        } else {
            format!("{spot}-tool")
        }
    }

    pub fn picked(&self, mood: &Mood) -> Vec<String> {
        self.p.picked.as_ref().map_or_else(|| mood.picked.clone(), |picked| (picked.get)())
    }

    pub fn choices(&self, mood: &Mood, row: &ListRow) -> Vec<Choice> {
        let own = if row.menu.is_empty() { self.p.menu.clone().unwrap_or_default().0 } else { row.menu.clone() };
        let mut out: Vec<Choice> = own.into_iter().map(Choice::Own).collect();
        if row.has("locked") {
            return out;
        }
        let asked = !out.is_empty();
        let sorts = self.sorts(mood);
        if self.edits() && (asked || sorts) {
            out.push(Choice::Edit);
        }
        if sorts {
            out.extend([Choice::Up, Choice::Down]);
        }
        if self.deletes() && !out.is_empty() {
            out.push(Choice::Delete);
        }
        out
    }

    pub fn orders(&self) -> Vec<String> {
        match &self.p.sort {
            Some(all) => all.0.clone(),
            None if self.has("sort") => vec!["Title".into()],
            None => Vec::new(),
        }
    }

    pub fn fits(&self, mood: &Mood, row: &ListRow) -> bool {
        let only = mood.only.as_str();
        only.is_empty() || row.kind.as_deref() == Some(only) || row.tags.iter().any(|tag| tag == only) || (only == "Unread" && row.has("unread"))
    }

    fn held(&self, mood: &Mood) -> Vec<String> {
        let Some(track) = self.p.track.as_ref().filter(|_| self.has("fresh")) else { return Vec::new() };
        let mut track = track.borrow_mut();
        let given = || self.p.items.iter().flat_map(|rows| &rows.0).map(|row| row.id.clone());
        if track.known.is_empty() || track.seen != mood.seen {
            track.known = given().collect();
            track.seen = mood.seen;
        }
        given().filter(|id| !track.known.contains(id)).collect()
    }

    pub fn waiting(&self, mood: &Mood, rows: &[ListRow]) -> usize {
        let held = self.held(mood);
        rows.iter().filter(|row| held.contains(&row.id)).count()
    }

    pub fn board(&self, mood: &Mood, rows: &[ListRow]) -> Vec<Lane> {
        let held = self.held(mood);
        let needle = mood.find.trim().to_lowercase();
        let mut shown: Vec<ListRow> = rows.iter().filter(|row| !held.contains(&row.id) && row.hits(&needle) && self.fits(mood, row)).cloned().collect();
        if !mood.sort.is_empty() {
            let by = mood.sort.to_lowercase();
            shown.sort_by(|one, two| if mood.down { compare(two, one, &by) } else { compare(one, two, &by) });
        }
        if self.has("sink") {
            shown.sort_by_key(|row| row.has("done"));
        }
        shown.sort_by_key(|row| !row.has("pinned"));
        self.p.lanes(shown, needle.is_empty())
    }

    fn unfolded(&self, row: &ListRow, folds: &[String]) -> bool {
        !self.has("fold") || open(row, folds)
    }

    pub fn most(&self, mood: &Mood) -> usize {
        let step = self.p.more.or(self.p.page_size).map_or(0, |more| more.get().max(0.0) as usize);
        if step == 0 || !mood.find.trim().is_empty() { usize::MAX } else { step + mood.shown }
    }

    fn order(&self, mood: &Mood, rows: &[ListRow]) -> Vec<String> {
        fn walk(kit: &Kit, rows: &[ListRow], folds: &[String], out: &mut Vec<String>) {
            for row in rows {
                out.push(row.id.clone());
                if !row.inside.is_empty() && kit.unfolded(row, folds) {
                    walk(kit, &row.inside, folds, out);
                }
            }
        }
        let mut out = Vec::new();
        for lane in self.board(mood, rows) {
            walk(self, &lane.rows, &mood.folds, &mut out);
        }
        out.truncate(self.most(mood));
        out
    }

    fn save(&self, rows: Vec<ListRow>, deeds: &mut Out) {
        if let Some(tell) = self.p.change.clone() {
            let rows = rows.clone();
            deeds.call(move || tell(rows));
        }
        deeds.value = Some(ListRows(rows));
    }

    fn name(rows: &[ListRow], id: &str) -> String {
        find(rows, id).map(|row| row.title.clone()).unwrap_or_default()
    }

    fn regret(&self, mind: &mut Mind, text: String, rows: &[ListRow], deeds: &mut Out) {
        mind.list.mark = mind.list.mark.wrapping_add(1);
        mind.list.undo = Some(Regret { mark: mind.list.mark, text: text.clone(), rows: rows.to_vec() });
        mind.said = format!("{text}. Undo is at the end of the list");
        deeds.later.push((REGRET, act(Deed::Calm(mind.list.mark))));
    }

    fn remove(&self, mind: &mut Mind, rows: &[ListRow], ids: &[String], what: &str, side: Option<Side>, deeds: &mut Out) {
        let ids: Vec<String> = ids.iter().filter(|id| find(rows, id).is_some_and(|row| !row.has("locked"))).cloned().collect();
        let Some(first) = ids.first() else { return };
        let order = self.order(&mind.list, rows);
        let place = order.iter().position(|id| id == first).unwrap_or(0);
        let next = order.iter().skip(place).find(|id| !ids.contains(id)).or_else(|| order.iter().take(place).rev().find(|id| !ids.contains(id)));
        deeds.focus = Some(match next.and_then(|id| find(rows, id)) {
            Some(row) => self.home(&mind.list, row),
            None if self.adds() => format!("{}-add", self.id),
            None => format!("{}-undo", self.id),
        });
        let colon = if what == "Deleted" { "" } else { ":" };
        let text = if ids.len() == 1 { format!("{what}{colon} \u{201c}{}\u{201d}", Kit::name(rows, first)) } else { format!("{what}{colon} {} items", ids.len()) };
        self.regret(mind, text, rows, deeds);
        let mark = mind.list.mark;
        for (lane, board) in self.board(&mind.list, rows).into_iter().enumerate() {
            let mut kept = 0;
            for row in board.rows {
                if ids.contains(&row.id) {
                    mind.list.ghosts.push(Ghost { row, lane, at: kept, side, mark });
                } else {
                    kept += 1;
                }
            }
        }
        deeds.later.push((LEAVE, act(Deed::Gone(mark))));
        let mut left = rows.to_vec();
        drop_all(&mut left, &ids);
        self.choose(mind, self.picked(&mind.list).into_iter().filter(|id| !ids.contains(id)).collect(), deeds);
        self.save(left, deeds);
        deeds.tone = Some(420.0);
        if what == "Deleted" {
            if let Some(tell) = self.p.ondelete.clone() {
                deeds.call(move || tell(ids));
            }
        }
    }

    fn choose(&self, mind: &mut Mind, picked: Vec<String>, deeds: &mut Out) {
        if picked == self.picked(&mind.list) {
            return;
        }
        mind.list.picked = picked.clone();
        if let Some(both) = self.p.picked.clone() {
            let picked = picked.clone();
            deeds.call(move || (both.set)(picked));
        }
        if let Some(tell) = self.p.onpick.clone() {
            deeds.call(move || tell(picked));
        }
    }

    fn pick(&self, mind: &mut Mind, rows: &[ListRow], id: &str, press: &Press, deeds: &mut Out) {
        let mut picked = self.picked(&mind.list);
        let on = picked.iter().any(|one| one == id);
        if !self.many() {
            self.choose(mind, if on && self.p.picked.is_none() { Vec::new() } else { vec![id.into()] }, deeds);
            mind.said = format!("{} {}", Kit::name(rows, id), if on && self.p.picked.is_none() { "not chosen" } else { "chosen" });
            return;
        }
        let order = self.order(&mind.list, rows);
        let anchor = mind.list.anchor.clone().filter(|_| press.shift).and_then(|anchor| order.iter().position(|one| *one == anchor));
        let targets: Vec<String> = match (anchor, order.iter().position(|one| one == id)) {
            (Some(from), Some(to)) => order[from.min(to)..=from.max(to)].to_vec(),
            _ => vec![id.into()],
        };
        let most = self.p.max.map_or(usize::MAX, |max| max.get().max(1.0) as usize);
        for one in &targets {
            if on && anchor.is_none() {
                picked.retain(|known| known != one);
            } else if !picked.contains(one) {
                if picked.len() >= most {
                    mind.shakes += 1;
                    mind.shaken = id.into();
                    mind.said = format!("At most {most}");
                    return;
                }
                picked.push(one.clone());
            }
        }
        mind.list.anchor = Some(id.into());
        mind.said = format!("{} chosen", picked.len());
        self.choose(mind, picked, deeds);
    }

    fn tick(&self, mind: &mut Mind, rows: &[ListRow], id: &str, deeds: &mut Out) {
        let Some(row) = find(rows, id).filter(|row| !row.has("locked")) else { return };
        let on = !row.has("done");
        let mut next = rows.to_vec();
        change(&mut next, id, &mut |row| {
            row.set("done", on);
            for inner in &mut row.inside {
                inner.set("done", on);
            }
        });
        for row in &mut next {
            if !row.inside.is_empty() && row.id != id && find(&row.inside, id).is_some() {
                let all = row.inside.iter().all(|inner| inner.has("done"));
                row.set("done", all);
            }
        }
        let all = flat(&next);
        let done = all.iter().filter(|row| row.has("done")).count();
        mind.said = format!("{} {}. {done} of {}", row.title, if on { "done" } else { "not done" }, all.len());
        if on && done == all.len() && all.len() > 1 {
            mind.list.mark = mind.list.mark.wrapping_add(1);
            mind.list.party = Some(mind.list.mark);
            mind.said = "All done".into();
            deeds.later.push((PARTY, act(Deed::Cheer(mind.list.mark))));
        }
        deeds.tone = Some(if on { 720.0 } else { 440.0 });
        self.save(next, deeds);
        if let Some(tell) = self.p.ontick.clone() {
            let id = id.to_string();
            deeds.call(move || tell(id, on));
        }
    }

    fn rename(&self, mind: &mut Mind, rows: &[ListRow], deeds: &mut Out) {
        let Some((id, text)) = mind.list.edit.take() else { return };
        let text = text.trim().to_string();
        let old = Kit::name(rows, &id);
        if text.is_empty() {
            if self.deletes() {
                self.remove(mind, rows, &[id], "Deleted", None, deeds);
            }
            return;
        }
        if text == old {
            return;
        }
        let mut next = rows.to_vec();
        change(&mut next, &id, &mut |row| row.title.clone_from(&text));
        mind.said = format!("{old} is now {text}");
        self.save(next, deeds);
        if let Some(tell) = self.p.onedit.clone() {
            deeds.call(move || tell(id, text));
        }
    }

    fn add(&self, mind: &mut Mind, rows: &[ListRow], deeds: &mut Out) {
        let title = mind.list.draft.trim().to_string();
        deeds.focus = Some(format!("{}-add", self.id));
        if title.is_empty() {
            return;
        }
        mind.list.draft.clear();
        let mut next = rows.to_vec();
        let lane = rows.last().and_then(|row| row.group.clone());
        next.push(ListRow { group: lane, ..listrow(&title) });
        let next = named(next);
        if let (Some(track), Some(row)) = (&self.p.track, next.last()) {
            track.borrow_mut().known.push(row.id.clone());
        }
        mind.said = format!("Added {title}");
        deeds.tone = Some(660.0);
        self.save(next, deeds);
        if let Some(tell) = self.p.onadd.clone() {
            deeds.call(move || tell(title));
        }
    }

    fn work(&self, mind: &mut Mind, rows: &[ListRow], ids: Vec<String>, what: &RowAct, side: Option<Side>, deeds: &mut Out) {
        if what.name == "Delete" && what.flips.is_none() && self.deletes() {
            return self.remove(mind, rows, &ids, "Deleted", side, deeds);
        }
        if let Some(word) = &what.flips {
            let on = !ids.iter().all(|id| find(rows, id).is_some_and(|row| row.has(word)));
            let mut next = rows.to_vec();
            for id in &ids {
                change(&mut next, id, &mut |row| row.set(word, on));
            }
            mind.said = format!("{}: {}", what.name, if on { "on" } else { "off" });
            self.save(next, deeds);
        } else if what.away {
            self.remove(mind, rows, &ids, &what.name, side, deeds);
        } else {
            mind.said = what.name.clone();
        }
        if let Some(tell) = self.p.onact.clone() {
            for id in ids {
                let (tell, name) = (Rc::clone(&tell), what.name.clone());
                deeds.call(move || tell(id, name));
            }
        }
    }

    pub fn act_named(&self, row: &ListRow, name: &str) -> Option<RowAct> {
        let menu = if row.menu.is_empty() { self.p.menu.clone().unwrap_or_default().0 } else { row.menu.clone() };
        self.swipes(row, Side::Left).into_iter().chain(self.swipes(row, Side::Right)).chain(menu).find(|act| act.name == name)
    }

    pub fn bulk(&self) -> Vec<RowAct> {
        self.p.bulk.clone().unwrap_or_default().0
    }

    fn lay_down(&self, mind: &mut Mind, rows: &[ListRow], id: &str, to: (usize, usize), deeds: &mut Out) -> Option<i64> {
        let lanes = self.board(&mind.list, rows);
        let (lane, at) = spot_in(&lanes, id)?;
        let target = lanes.get(to.0)?;
        let by = self.p.group_by.as_deref().unwrap_or("group");
        if to.0 != lane && !matches!(by, "group" | "kind" | "status") {
            return None;
        }
        let from = rows.iter().position(|row| row.id == id)?;
        let near: Vec<&ListRow> = target.rows.iter().filter(|one| one.id != id).collect();
        let place_at = to.1.min(near.len());
        if (lane, at) == (to.0, place_at) {
            return None;
        }
        let alike = |one: &&&ListRow| one.has("pinned") == rows[from].has("pinned") && (!self.has("sink") || one.has("done") == rows[from].has("done"));
        let before = near[place_at..].iter().find(alike).map(|row| &row.id);
        let after = near[..place_at].iter().rev().find(alike).map(|row| &row.id);
        let mut next = rows.to_vec();
        let mut row = next.remove(from);
        if to.0 != lane {
            let name = target.name.clone();
            match by {
                "kind" => row.kind = name,
                "status" => row.status = name,
                _ => row.group = name,
            }
        }
        let title = row.title.clone();
        let done = place(&mut next, row, before, after);
        let group = target.name.clone().unwrap_or_default();
        let total = target.rows.len() + usize::from(to.0 != lane);
        let now = spot_in(&self.board(&mind.list, &next), id).map_or(place_at, |(_, at)| at);
        mind.said = if to.0 == lane { format!("{title} moved to {} of {total}", now + 1) } else { format!("{title} moved to {group}, {} of {total}", now + 1) };
        if let Some(tell) = self.p.onmove.clone() {
            let told = ListMove { id: id.into(), from, to: done, group, before: before.cloned().unwrap_or_default() };
            deeds.call(move || tell(told));
        }
        self.save(next, deeds);
        Some(if to.0 == lane { now as i64 - at as i64 } else { 0 })
    }

    fn step(&self, mind: &mut Mind, rows: &[ListRow], id: &str, key: &str, deeds: &mut Out) -> bool {
        if !self.sorts(&mind.list) {
            return false;
        }
        let lanes = self.board(&mind.list, rows);
        let Some((lane, at)) = spot_in(&lanes, id) else { return false };
        let last = lanes[lane].rows.len().saturating_sub(1);
        let to = match key {
            "ArrowUp" if at > 0 => (lane, at - 1),
            "ArrowUp" if lane > 0 => (lane - 1, lanes[lane - 1].rows.len()),
            "ArrowDown" if at < last => (lane, at + 1),
            "ArrowDown" if lane + 1 < lanes.len() => (lane + 1, 0),
            "ArrowLeft" if lane > 0 => (lane - 1, at),
            "ArrowRight" if lane + 1 < lanes.len() => (lane + 1, at),
            "Home" => (lane, 0),
            "End" => (lane, last),
            _ => return false,
        };
        mind.list.still = false;
        self.lay_down(mind, rows, id, to, deeds).is_some()
    }

    fn drop(&self, mind: &mut Mind, rows: &[ListRow], deeds: &mut Out) {
        let Some(grab) = mind.list.grab.take() else { return };
        let lane = spot_in(&self.board(&mind.list, rows), &grab.id).map(|(lane, _)| lane);
        let moved = grab.to.and_then(|to| self.lay_down(mind, rows, &grab.id, to, deeds));
        if moved.is_some() {
            deeds.tone = Some(520.0);
        }
        let steps = moved.unwrap_or(0);
        mind.list.mark = mind.list.mark.wrapping_add(1);
        mind.list.still = true;
        deeds.focus = Some(format!("{}-grip", self.spot(&grab.id)));
        let away = moved.is_some() && grab.to.map(|(to, _)| to) != lane;
        mind.list.land = Some((grab.id, if away { (0.0, 0.0) } else { (grab.aside, grab.by) }, steps, mind.list.mark));
        deeds.later.push((LAND, act(Deed::Land(mind.list.mark))));
    }

    fn key(&self, mind: &mut Mind, rows: &[ListRow], id: &str, press: &Press, deeds: &mut Out) {
        let order = self.order(&mind.list, rows);
        let Some(at) = order.iter().position(|one| one == id) else { return };
        let Some(row) = find(rows, id) else { return };
        let key = press.key.as_str();
        if press.alt && key.starts_with("Arrow") {
            if self.step(mind, rows, id, key, deeds) {
                deeds.focus = Some(self.home(&mind.list, row));
            }
            return;
        }
        let to = match key {
            "ArrowDown" => Some((at + 1).min(order.len() - 1)),
            "ArrowUp" => Some(at.saturating_sub(1)),
            "Home" => Some(0),
            "End" => Some(order.len() - 1),
            "ArrowRight" if !row.inside.is_empty() && !self.unfolded(row, &mind.list.folds) => {
                flip(&mut mind.list.folds, id);
                None
            }
            "ArrowLeft" if self.has("fold") && !row.inside.is_empty() && open(row, &mind.list.folds) => {
                flip(&mut mind.list.folds, id);
                None
            }
            "Delete" | "Backspace" if self.deletes() => {
                let picked = self.picked(&mind.list);
                let ids = if picked.iter().any(|one| one == id) { picked } else { vec![id.into()] };
                return self.remove(mind, rows, &ids, "Deleted", None, deeds);
            }
            "F2" if self.edits() => return self.start(mind, rows, id, deeds),
            "a" | "A" if press.command && self.many() => return self.choose(mind, order, deeds),
            "Escape" => {
                mind.list.swung = None;
                return self.choose(mind, Vec::new(), deeds);
            }
            letter if letter.chars().count() == 1 && letter != " " && !press.command && !press.alt => {
                mind.list.seek.push_str(&letter.to_lowercase());
                mind.list.sought = mind.list.sought.wrapping_add(1);
                deeds.later.push((PAUSE, act(Deed::Hush(mind.list.sought))));
                let seek = &mind.list.seek;
                let from = if seek.chars().count() == 1 { at + 1 } else { at };
                (0..order.len()).map(|by| (from + by) % order.len()).find(|at| Kit::name(rows, &order[*at]).to_lowercase().starts_with(seek.as_str()))
            }
            _ => None,
        };
        let Some(target) = to.and_then(|to| order.get(to)) else { return };
        if press.shift && self.many() {
            if mind.list.anchor.is_none() {
                mind.list.anchor = Some(id.into());
            }
            let anchor = mind.list.anchor.clone();
            let from = anchor.as_ref().and_then(|anchor| order.iter().position(|one| one == anchor)).unwrap_or(at);
            let to = to.unwrap_or(at);
            self.choose(mind, order[from.min(to)..=from.max(to)].to_vec(), deeds);
        }
        if let Some(row) = find(rows, target) {
            deeds.focus = Some(self.home(&mind.list, row));
        }
    }

    fn start(&self, mind: &mut Mind, rows: &[ListRow], id: &str, deeds: &mut Out) {
        if find(rows, id).is_some_and(|row| !row.has("locked")) {
            mind.list.edit = Some((id.into(), Kit::name(rows, id)));
            let input = format!("{}-in", self.spot(id));
            deeds.focus = Some(input.clone());
            deeds.ask = Some(Ask::Select(input));
        }
    }

    fn let_go(&self, mind: &mut Mind, rows: &[ListRow], id: &str, deeds: &mut Out) {
        let pull = mind.list.pull;
        let held = mind.list.hold.take();
        mind.list.pull = 0.0;
        let Some(row) = held.and(find(rows, id)) else { return };
        if pull == 0.0 {
            return;
        }
        let side = if pull > 0.0 { Side::Left } else { Side::Right };
        let acts = self.swipes(row, side);
        let wide = acts.len() as f64 * STEP;
        match full(side, &acts) {
            Some(first) if pull.abs() > wide + BEYOND => {
                mind.list.swung = None;
                let (first, away) = (first.clone(), first.away || first.name == "Delete");
                self.work(mind, rows, vec![id.into()], &first, away.then_some(side), deeds);
                deeds.focus = None;
            }
            Some(_) if pull.abs() > NEAR => mind.list.swung = Some((id.into(), side)),
            _ => mind.list.swung = None,
        }
    }

    fn known(&self, name: &str) -> RowAct {
        self.bulk().into_iter().find(|act| act.name == name).unwrap_or_else(|| rowact(name))
    }
}

pub fn full(side: Side, acts: &[RowAct]) -> Option<&RowAct> {
    match side {
        Side::Left => acts.first(),
        Side::Right => acts.last(),
    }
}

pub fn spot_in(lanes: &[Lane], id: &str) -> Option<(usize, usize)> {
    lanes.iter().enumerate().find_map(|(lane, one)| one.rows.iter().position(|row| row.id == id).map(|at| (lane, at)))
}

pub fn open(row: &ListRow, folds: &[String]) -> bool {
    row.has("open") != folds.contains(&row.id)
}

pub fn flip(list: &mut Vec<String>, id: &str) {
    match list.iter().position(|one| one == id) {
        Some(at) => {
            list.remove(at);
        }
        None => list.push(id.into()),
    }
}

impl Engine for Kit {
    type Value = ListRows;

    fn act(&self, mind: &mut Mind, value: &ListRows, deed: &Act, press: &Press) -> Out {
        let mut deeds = Deeds::default();
        let Act::List(deed) = deed else { return deeds };
        let rows = &value.0;
        mind.live = true;
        if !matches!(deed, Deed::Land(_) | Deed::Calm(_) | Deed::Gone(_) | Deed::Hush(_) | Deed::Cheer(_)) {
            mind.list.still = false;
        }
        match deed {
            Deed::Press(id) => {
                if let Some(tell) = self.p.onopen.clone() {
                    let id = id.clone();
                    deeds.call(move || tell(id));
                }
                if find(rows, id).is_some_and(|row| row.has("unread")) {
                    let mut next = rows.clone();
                    change(&mut next, id, &mut |row| row.set("unread", false));
                    self.save(next, &mut deeds);
                }
            }
            Deed::Tick(id) => self.tick(mind, rows, id, &mut deeds),
            Deed::Pick(id) => self.pick(mind, rows, id, press, &mut deeds),
            Deed::Switch(id) => {
                let Some(row) = find(rows, id).filter(|row| !row.has("locked")) else { return deeds };
                let on = !row.switch.unwrap_or(false);
                let mut next = rows.clone();
                change(&mut next, id, &mut |row| row.switch = Some(on));
                deeds.tone = Some(if on { 660.0 } else { 440.0 });
                self.save(next, &mut deeds);
                if let Some(tell) = self.p.onswitch.clone() {
                    let id = id.clone();
                    deeds.call(move || tell(id, on));
                }
            }
            Deed::Key(id) => self.key(mind, rows, id, press, &mut deeds),
            Deed::Fold(id) => flip(&mut mind.list.folds, id),
            Deed::Open(id) | Deed::Edit(id) => {
                mind.list.menu = None;
                self.start(mind, rows, id, &mut deeds);
            }
            Deed::Type => {
                if let Some((_, text)) = &mut mind.list.edit {
                    text.clone_from(&press.value);
                }
            }
            Deed::TypeKey(id) => match press.key.as_str() {
                "Enter" => {
                    deeds.focus = Some(self.spot(id));
                    self.rename(mind, rows, &mut deeds);
                }
                "Escape" => {
                    mind.list.edit = None;
                    deeds.focus = Some(self.spot(id));
                }
                _ => {}
            },
            Deed::Leave(id) => {
                if mind.list.edit.as_ref().is_some_and(|(open, _)| open == id) {
                    self.rename(mind, rows, &mut deeds);
                }
            }
            Deed::Draft => mind.list.draft.clone_from(&press.value),
            Deed::DraftKey => match press.key.as_str() {
                "Enter" => self.add(mind, rows, &mut deeds),
                "Escape" => mind.list.draft.clear(),
                _ => {}
            },
            Deed::Add => self.add(mind, rows, &mut deeds),
            Deed::Remove(id) => {
                mind.list.menu = None;
                self.remove(mind, rows, std::slice::from_ref(id), "Deleted", None, &mut deeds);
            }
            Deed::Gone(mark) => mind.list.ghosts.retain(|ghost| ghost.mark != *mark),
            Deed::Undo => {
                if let Some(undo) = mind.list.undo.take() {
                    mind.list.ghosts.clear();
                    mind.said = "Put back".into();
                    let back = undo.rows.iter().find(|row| find(rows, &row.id).is_none()).map(|row| self.home(&mind.list, row));
                    deeds.focus = back;
                    self.save(undo.rows, &mut deeds);
                }
            }
            Deed::Calm(mark) => {
                if mind.list.undo.as_ref().is_some_and(|undo| undo.mark == *mark) {
                    mind.list.undo = None;
                }
            }
            Deed::Do(id, name) => {
                mind.list.menu = None;
                let side = mind.list.swung.take().filter(|(swung, _)| swung == id).map(|(_, side)| side);
                if let Some((row, what)) = find(rows, id).and_then(|row| self.act_named(row, name).map(|what| (row, what))) {
                    deeds.focus = Some(self.home(&mind.list, row));
                    self.work(mind, rows, vec![id.clone()], &what, side, &mut deeds);
                }
            }
            Deed::Bulk(name) => {
                let ids = self.picked(&mind.list);
                self.work(mind, rows, ids, &self.known(name), None, &mut deeds);
                self.choose(mind, Vec::new(), &mut deeds);
            }
            Deed::BulkRemove => {
                let ids = self.picked(&mind.list);
                self.remove(mind, rows, &ids, "Deleted", None, &mut deeds);
            }
            Deed::All => {
                let all = self.order(&mind.list, rows);
                mind.said = format!("{} chosen", all.len());
                self.choose(mind, all, &mut deeds);
            }
            Deed::Nothing => {
                mind.list.anchor = None;
                self.choose(mind, Vec::new(), &mut deeds);
            }
            Deed::Hold(id) => {
                if press.button == 0 {
                    let start = match &mind.list.swung {
                        Some((swung, side)) if swung == id => {
                            let wide = find(rows, id).map_or(0, |row| self.swipes(row, *side).len()) as f64 * STEP;
                            if *side == Side::Left { wide } else { -wide }
                        }
                        _ => 0.0,
                    };
                    mind.list.hold = Some((id.clone(), press.page.0, press.page.1, start));
                    mind.list.pull = 0.0;
                }
            }
            Deed::Pull(id) => {
                let Some((_, x, y, start)) = mind.list.hold.clone().filter(|(held, ..)| held == id) else { return deeds };
                if press.buttons == 0 {
                    mind.list.hold = None;
                    mind.list.pull = 0.0;
                    return deeds;
                }
                let (by, down) = (press.page.0 - x, press.page.1 - y);
                if mind.list.pull == 0.0 && (by.abs() < SLIP || down.abs() > by.abs()) {
                    return deeds;
                }
                let Some(row) = find(rows, id) else { return deeds };
                let whole = by + start;
                let none = self.swipes(row, if whole > 0.0 { Side::Left } else { Side::Right }).is_empty();
                let pull = if none { whole * 0.12 } else { whole };
                mind.list.pull = if pull.abs() < 1.0 { 1.0 } else { pull.round() };
            }
            Deed::Let(id) => self.let_go(mind, rows, id, &mut deeds),
            Deed::Quit => {
                mind.list.hold = None;
                mind.list.pull = 0.0;
                mind.list.grab = None;
            }
            Deed::Grab(id) => {
                if press.button == 0 && self.sorts(&mind.list) {
                    mind.list.swung = None;
                    mind.list.land = None;
                    mind.list.grab = Some(Grab { id: id.clone(), from: press.page.1, top: press.page.1 - press.offset.1, by: 0.0, left: press.page.0, aside: 0.0, tall: None, to: None });
                    deeds.focus = Some(format!("{}-grip", self.spot(id)));
                }
            }
            Deed::Edge | Deed::Track => {
                let Some(grab) = &mut mind.list.grab else { return deeds };
                if press.buttons == 0 {
                    self.drop(mind, rows, &mut deeds);
                    return deeds;
                }
                grab.by = (press.page.1 - grab.from).round();
                if self.p.lay() == "board" || self.p.cols.is_some() {
                    grab.aside = (press.page.0 - grab.left).round();
                }
                if *deed == Deed::Edge && grab.tall.is_none() {
                    grab.tall = Some(press.page.1 - press.offset.1 - grab.top).filter(|tall| *tall > 8.0);
                }
            }
            Deed::Over(lane, at) => {
                if let Some(grab) = &mut mind.list.grab {
                    grab.to = Some((*lane, *at));
                }
            }
            Deed::Drop => self.drop(mind, rows, &mut deeds),
            Deed::Land(mark) => {
                if mind.list.land.as_ref().is_some_and(|(.., known)| known == mark) {
                    mind.list.land = None;
                }
            }
            Deed::Shift(id) => {
                if press.key == "Escape" && mind.list.grab.is_some() {
                    mind.list.grab = None;
                    mind.said = "Not moved".into();
                } else if self.step(mind, rows, id, &press.key, &mut deeds) {
                    deeds.focus = Some(format!("{}-grip", self.spot(id)));
                }
            }
            Deed::Move(id, up) => {
                mind.list.menu = None;
                self.step(mind, rows, id, if *up { "ArrowUp" } else { "ArrowDown" }, &mut deeds);
                deeds.focus = Some(format!("{}-tool", self.spot(id)));
            }
            Deed::Menu(id) => {
                let shut = mind.list.menu.as_deref() == Some(id);
                mind.list.menu = (!shut).then(|| id.clone());
                if !shut {
                    mind.list.swung = None;
                    deeds.focus = Some(format!("{}-menu-0", self.id));
                }
            }
            Deed::MenuKey(id, count) => {
                let at = press.value.parse::<usize>().unwrap_or(0);
                let to = match press.key.as_str() {
                    "ArrowDown" => (at + 1) % count,
                    "ArrowUp" => (at + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    "Escape" | "Tab" => {
                        mind.list.menu = None;
                        deeds.focus = Some(if id.is_empty() { format!("{}-sort", self.id) } else { format!("{}-tool", self.spot(id)) });
                        return deeds;
                    }
                    _ => return deeds,
                };
                deeds.focus = Some(format!("{}-menu-{to}", self.id));
            }
            Deed::Shut => mind.list.menu = None,
            Deed::Find => {
                mind.list.find.clone_from(&press.value);
                let lanes = self.board(&mind.list, rows);
                mind.said = if press.value.trim().is_empty() { String::new() } else { format!("{} found", lanes.iter().map(|lane| lane.rows.len()).sum::<usize>()) };
                if let Some(tell) = self.p.onsearch.clone() {
                    let text = press.value.clone();
                    deeds.call(move || tell(text));
                }
            }
            Deed::FindKey => match press.key.as_str() {
                "Escape" => mind.list.find.clear(),
                "ArrowDown" => {
                    let first = self.order(&mind.list, rows).first().and_then(|id| find(rows, id)).map(|row| self.home(&mind.list, row));
                    deeds.focus = first;
                }
                _ => {}
            },
            Deed::Wipe => {
                mind.list.find.clear();
                mind.list.only.clear();
                if self.has("search") {
                    deeds.focus = Some(format!("{}-find", self.id));
                }
            }
            Deed::Only(kind) => {
                mind.list.only = if mind.list.only == *kind { String::new() } else { kind.clone() };
                mind.said = if mind.list.only.is_empty() { "All shown".into() } else { format!("Only {kind}") };
            }
            Deed::Sort(by) => {
                mind.list.menu = None;
                let same = mind.list.sort == *by;
                mind.list.down = same && !by.is_empty() && !mind.list.down;
                mind.list.sort.clone_from(by);
                mind.said = if by.is_empty() { "Own order".into() } else { format!("Sorted by {by}{}", if mind.list.down { ", last first" } else { "" }) };
                deeds.focus = Some(format!("{}-sort", self.id));
            }
            Deed::Letter(spot) => deeds.bring = Some(spot.clone()),
            Deed::See => mind.list.seen = mind.list.seen.wrapping_add(1),
            Deed::Cheer(mark) => {
                if mind.list.party == Some(*mark) {
                    mind.list.party = None;
                }
            }
            Deed::Hush(mark) => {
                if *mark == mind.list.sought {
                    mind.list.seek.clear();
                }
            }
            Deed::More | Deed::Near => {
                let step = self.p.more.or(self.p.page_size).map_or(0.0, Num::get).max(0.0) as usize;
                let hidden = step > 0 && rows.len() > self.most(&mind.list);
                if hidden {
                    mind.list.shown += step;
                } else if let Some(more) = self.p.onmore.clone().filter(|_| *deed == Deed::More || mind.list.asked != rows.len() + 1) {
                    mind.list.asked = rows.len() + 1;
                    deeds.call(move || more());
                }
            }
            Deed::Retry => {
                if let Some(retry) = self.p.onretry.clone() {
                    deeds.call(move || retry());
                }
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &ListRows, slots: Slots<N>) -> Part<N> {
        let extra: Extra<N> = self.packed.open(slots);
        if let Some(track) = &self.p.track {
            let order = self.order(&mind.list, &value.0);
            track.borrow_mut().step(&order, mind.list.still);
        }
        let live = Live { kit: self, mood: &mind.list, said: &mind.said };
        view::dress(view::draw(&self.p, &value.0, Some(&live), extra))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.trim().is_empty())
    }

    fn save(&self, mind: &Mind, value: &ListRows) -> String {
        let given = self.p.items.as_ref().map_or(&[][..], |rows| &rows.0);
        let all = flat(&value.0);
        let ids = |word: &str| all.iter().filter(|row| row.has(word)).map(|row| row.id.clone()).collect::<Vec<_>>().join("\u{1f}");
        let pairs = |list: Vec<(String, String)>| list.into_iter().map(|(one, two)| format!("{one}\u{1e}{two}")).collect::<Vec<_>>().join("\u{1f}");
        let gone: Vec<String> = flat(given).into_iter().filter(|row| find(&value.0, &row.id).is_none()).map(|row| row.id.clone()).collect();
        let titles = all.iter().filter(|row| find(given, &row.id).map_or(true, |old| old.title != row.title)).map(|row| (row.id.clone(), row.title.clone())).collect();
        let order = value.0.iter().map(|row| (row.id.clone(), row.group.clone().unwrap_or_default())).collect();
        let switches = all.iter().filter_map(|row| row.switch.map(|on| (row.id.clone(), on.to_string()))).collect();
        [
            mind.list.sort.clone(),
            mind.list.down.to_string(),
            mind.list.only.clone(),
            pairs(order),
            ids("done"),
            ids("unread"),
            ids("pinned"),
            pairs(switches),
            gone.join("\u{1f}"),
            pairs(titles),
            mind.list.picked.join("\u{1f}"),
            mind.list.folds.join("\u{1f}"),
        ]
        .join("\u{1d}")
    }

    fn load(&self, mind: &mut Mind, text: &str) -> ListRows {
        let parts: Vec<&str> = text.split('\u{1d}').collect();
        let part = |at: usize| parts.get(at).copied().unwrap_or_default();
        let list = |at: usize| -> Vec<String> { part(at).split('\u{1f}').filter(|one| !one.is_empty()).map(String::from).collect() };
        let pairs = |at: usize| -> Vec<(String, String)> { list(at).iter().filter_map(|one| one.split_once('\u{1e}')).map(|(one, two)| (one.to_string(), two.to_string())).collect() };
        let mut rows = self.p.items.clone().unwrap_or_default().0;
        if parts.len() < 12 {
            return ListRows(rows);
        }
        mind.list.sort = part(0).into();
        mind.list.down = part(1) == "true";
        mind.list.only = part(2).into();
        mind.list.folds = list(11);
        drop_all(&mut rows, &list(8));
        let order = pairs(3);
        for (id, title) in pairs(9) {
            if !change(&mut rows, &id, &mut |row| row.title.clone_from(&title)) && order.iter().any(|(known, _)| *known == id) {
                rows.push(listrow(&title).id(&id));
            }
        }
        for (word, at) in [("done", 4), ("unread", 5), ("pinned", 6)] {
            let on = list(at);
            for row in rows.iter_mut().filter(|row| order.iter().any(|(id, _)| *id == row.id)) {
                mark_all(std::slice::from_mut(row), word, &on);
            }
        }
        for (id, on) in pairs(7) {
            change(&mut rows, &id, &mut |row| row.switch = Some(on == "true"));
        }
        for row in &mut rows {
            if let Some((_, group)) = order.iter().find(|(id, _)| *id == row.id) {
                row.group = Some(group.clone()).filter(|group| !group.is_empty());
            }
        }
        rows.sort_by_key(|row| order.iter().position(|(id, _)| *id == row.id).unwrap_or(usize::MAX));
        mind.list.picked = list(10).into_iter().filter(|id| find(&rows, id).is_some()).collect();
        ListRows(rows)
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

fn mark_all(rows: &mut [ListRow], word: &str, on: &[String]) {
    for row in rows {
        row.set(word, on.contains(&row.id));
        mark_all(&mut row.inside, word, on);
    }
}
