use std::borrow::Cow;
use std::collections::HashMap;

use super::column::{Hold, Side, TableColumn};
use super::sums::{self, amount, day, first, How, Leaf, Rule, Sorts};
use super::{DataTable, Extras};
use crate::kit::picker::Date;
use crate::kit::tick::{plural, Press};
use crate::kit::short_hash;

const REGRET: u32 = 6000;
const COOL: u32 = 1600;
const SHUTTING: u32 = 220;
const NARROW: f64 = 64.0;
const WIDE: f64 = 900.0;
pub const USUAL: f64 = 180.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Find,
    Wipe,
    Sort(usize),
    SortTo(usize, bool),
    Unsort(usize),
    Any(usize, String),
    Low(usize),
    High(usize),
    Span(usize, Option<f64>, Option<f64>),
    Within(usize, i64, i64),
    How(usize, How),
    Word(usize),
    Seek(usize),
    Drop(usize),
    Clear,
    View(usize),
    Page(usize),
    Goto,
    Size(usize),
    More,
    Pick(String),
    Whole,
    Every,
    Nobody,
    Open(String),
    Shut(String),
    Fold(String),
    Spot(String, usize),
    Head(usize),
    Tray(usize),
    Job(String),
    Bulk(String),
    Edit(String, usize),
    Draft,
    DraftKey,
    Blur(String, usize),
    Choose(String),
    Flip(String, usize),
    Remove(String),
    RemoveAll,
    Undo,
    Bury(u32),
    Hide(usize),
    Pin(usize, Option<Side>),
    Shift(usize, bool),
    Dense(usize),
    Reset,
    Grip(usize),
    Wider(usize, i32),
    Carry(usize),
    Lift(String),
    Over(usize),
    Above(String),
    Pull,
    Let,
    RowKey(String),
    Copy(String),
    Cool(u32),
    Csv(bool),
    Scroll,
    Add,
    Retry,
    Row(String),
    Step(String, usize, usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Drag {
    Size { column: usize, left: f64 },
    Column { from: usize, over: Option<usize> },
    Row { from: String, over: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub row: String,
    pub column: usize,
    pub draft: String,
    pub wrong: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub row: String,
    pub column: usize,
    pub old: String,
    pub new: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub sorts: Option<Sorts>,
    pub sifts: Vec<(usize, Rule)>,
    pub typed: Vec<(usize, String)>,
    pub view: Option<usize>,
    pub page: Option<usize>,
    pub given: Option<usize>,
    pub size: Option<usize>,
    pub more: usize,
    pub picked: Vec<String>,
    pub anchor: Option<String>,
    pub open: Vec<String>,
    pub shut: Vec<String>,
    pub folded: Vec<String>,
    pub spot: Option<(String, usize)>,
    pub head: Option<usize>,
    pub tray: Option<usize>,
    pub edit: Option<Edit>,
    pub patches: Vec<Patch>,
    pub gone: Vec<String>,
    pub last: Option<(u32, Vec<String>)>,
    pub mark: u32,
    pub hidden: Option<Vec<usize>>,
    pub seats: Option<Vec<usize>>,
    pub pins: Vec<(usize, Option<Side>)>,
    pub wide: Vec<(usize, f64)>,
    pub dense: Option<usize>,
    pub drag: Option<Drag>,
    pub rows: Option<Vec<String>>,
    pub fresh: Option<String>,
    pub top: usize,
    pub asked: String,
    pub said: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asks {
    Copy(String),
    Save(String, String),
}

#[derive(Default)]
pub struct Done {
    pub query: Option<String>,
    pub focus: Option<String>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Deed)>,
    pub tone: Option<f64>,
    pub asks: Option<Asks>,
    pub jump: Option<String>,
}

impl Done {
    fn call(&mut self, run: impl FnOnce() + 'static) {
        self.calls.push(Box::new(run));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pulse {
    seen: HashMap<String, (Vec<String>, Vec<i32>)>,
    place: String,
}

impl Pulse {
    pub fn news(&self, id: &str) -> &[i32] {
        self.seen.get(id).map_or(&[], |(_, beats)| beats)
    }
}

pub struct Kit {
    pub p: DataTable<()>,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Group { name: String, rows: Vec<usize>, shut: bool },
    Row { at: usize, depth: usize, kids: usize, place: usize },
}

pub struct Seen<'a> {
    pub rows: Cow<'a, [Vec<String>]>,
    pub ids: Vec<String>,
    pub order: Vec<usize>,
    pub lines: Vec<Line>,
    pub leaf: Leaf,
    pub all: usize,
}

impl Seen<'_> {
    pub fn cell(&self, at: usize, column: usize) -> &str {
        self.rows[at].get(column).map_or("", String::as_str)
    }

    pub fn shown(&self) -> impl Iterator<Item = usize> + '_ {
        self.lines.iter().filter_map(|line| if let Line::Row { at, .. } = line { Some(*at) } else { None })
    }
}

impl Kit {
    pub fn new<N>(p: DataTable<N>, uid: &str) -> (Kit, Extras<N>) {
        let (mut p, extras) = p.split();
        if let (Some(cols), Some(rows)) = (&mut p.cols, &p.rows) {
            for (at, column) in cols.0.iter_mut().enumerate().filter(|(_, column)| column.hold == Hold::Money && column.decimals.is_none()) {
                let cents = rows.iter().filter_map(|row| row.get(at)).filter_map(|text| amount(text, column.comma())).any(|value| value.fract() != 0.0);
                column.decimals = cents.then_some(2);
            }
        }
        let id = p.look.id.clone().unwrap_or_else(|| format!("table-{uid}"));
        (Kit { p, id }, extras)
    }

    pub fn server(&self) -> bool {
        self.p.total.is_some()
    }

    pub fn width(&self) -> usize {
        self.p.rows.iter().flat_map(|rows| rows.iter()).map(Vec::len).max().unwrap_or(0).max(self.p.columns().len())
    }

    pub fn column(&self, at: usize) -> Cow<'_, TableColumn> {
        self.p.columns().get(at).map_or_else(|| Cow::Owned(TableColumn::default()), Cow::Borrowed)
    }

    pub fn named(&self, title: &str) -> Option<usize> {
        let title = title.trim();
        self.p.columns().iter().position(|column| column.title.eq_ignore_ascii_case(title))
    }

    fn by(&self, name: &Option<String>) -> Option<usize> {
        name.as_deref().and_then(|name| self.named(name))
    }

    pub fn grouped(&self) -> Option<usize> {
        self.by(&self.p.group)
    }

    pub fn under(&self) -> Option<usize> {
        self.by(&self.p.under)
    }

    pub fn tinted(&self) -> Option<usize> {
        self.by(&self.p.tint)
    }

    pub fn linked(&self) -> Option<usize> {
        self.by(&self.p.href)
    }

    pub fn read_sorts(&self, text: &str) -> Sorts {
        text.split(',')
            .filter_map(|one| {
                let one = one.trim();
                let (down, name) = one.strip_prefix('-').map_or((false, one), |name| (true, name));
                self.named(name).map(|at| (at, !down))
            })
            .collect()
    }

    pub fn write_sorts(&self, sorts: &[(usize, bool)]) -> String {
        sorts.iter().map(|(at, up)| format!("{}{}", if *up { "" } else { "-" }, self.column(*at).title)).collect::<Vec<_>>().join(", ")
    }

    pub fn sorts(&self, mood: &Mood) -> Sorts {
        mood.sorts.clone().unwrap_or_else(|| self.p.sort.as_deref().map(|text| self.read_sorts(text)).unwrap_or_default())
    }

    pub fn seats(&self, mood: &Mood) -> Vec<usize> {
        let width = self.width();
        let mut seats = mood.seats.clone().unwrap_or_default();
        seats.retain(|seat| *seat < width);
        seats.extend((0..width).filter(|seat| !mood.seats.as_ref().is_some_and(|seats| seats.contains(seat))));
        let side = |seat: &usize| match self.pinned(mood, *seat) {
            Some(Side::Left) => 0,
            None => 1,
            Some(Side::Right) => 2,
        };
        seats.sort_by_key(side);
        seats
    }

    pub fn buried(&self, at: usize) -> bool {
        [self.under(), self.linked()].contains(&Some(at))
    }

    pub fn hidden(&self, mood: &Mood, at: usize) -> bool {
        mood.hidden.as_ref().map_or_else(|| self.column(at).hidden, |hidden| hidden.contains(&at))
    }

    pub fn visible(&self, mood: &Mood) -> Vec<usize> {
        self.seats(mood).into_iter().filter(|at| !self.buried(*at) && !self.hidden(mood, *at) && !(self.grouped() == Some(*at))).collect()
    }

    pub fn pinned(&self, mood: &Mood, at: usize) -> Option<Side> {
        mood.pins.iter().find(|(column, _)| *column == at).map_or_else(|| self.column(at).pin, |(_, side)| *side)
    }

    pub fn size(&self, mood: &Mood) -> Option<usize> {
        if self.p.long.is_some() {
            return None;
        }
        let kept = self.server() || self.p.sizes.is_some() || self.p.has("more");
        let asked = self.p.page_size.map(|size| size.get().max(0.0) as usize).filter(|size| kept || self.p.count() > *size);
        mood.size.or(asked).or_else(|| if self.server() { Some(self.p.count().max(1)) } else { (self.p.awake == Some(true) && self.p.count() > sums::MANY).then_some(sums::PAGE) }).filter(|size| *size > 0)
    }

    pub fn page(&self, mood: &Mood) -> usize {
        let given = self.p.page.map(|page| page.get().max(1.0) as usize);
        match mood.page {
            Some(page) if mood.given == given => page,
            _ => given.unwrap_or(1),
        }
    }

    pub fn rows(&self, mood: &Mood, ids: &[String]) -> Cow<'_, [Vec<String>]> {
        let rows: &[Vec<String>] = self.p.rows.as_ref().map_or(&[], |rows| &rows.0);
        if mood.patches.is_empty() {
            return Cow::Borrowed(rows);
        }
        let mut rows = rows.to_vec();
        for patch in &mood.patches {
            let Some(at) = ids.iter().position(|id| *id == patch.row) else { continue };
            if rows[at].get(patch.column).map_or("", String::as_str) == patch.old {
                while rows[at].len() <= patch.column {
                    rows[at].push(String::new());
                }
                rows[at][patch.column] = patch.new.clone();
            }
        }
        Cow::Owned(rows)
    }

    pub fn ids(&self) -> Vec<String> {
        let rows: &[Vec<String>] = self.p.rows.as_ref().map_or(&[], |rows| &rows.0);
        let edits = self.p.has("editable") || self.p.onedit.is_some();
        sums::names(rows, self.by(&self.p.key), edits && self.column(0).edits)
    }

    pub fn ask<'a>(&'a self, query: &'a str, sifts: &'a [(usize, Rule)], sorts: &'a [(usize, bool)]) -> sums::Ask<'a> {
        sums::Ask { columns: self.p.columns(), today: self.p.now(), query, sifts, sorts }
    }

    pub fn see(&self, mood: &Mood, query: &str) -> Seen<'_> {
        let ids = self.ids();
        let rows = self.rows(mood, &ids);
        let searching = if self.p.has("search") { query } else { "" };
        let mut sorts = self.sorts(mood);
        let own = sorts.is_empty();
        if let Some(by) = self.grouped() {
            let way = sorts.iter().find(|(at, _)| *at == by).map_or(true, |(_, up)| *up);
            sorts.retain(|(at, _)| *at != by);
            sorts.insert(0, (by, way));
        }
        let mut order = if self.server() { (0..rows.len()).collect() } else { self.ask(searching, &mood.sifts, &[]).order(&rows) };
        if own {
            if let Some(hand) = &mood.rows {
                let place: HashMap<&str, usize> = hand.iter().enumerate().map(|(at, id)| (id.as_str(), at)).collect();
                order.sort_by_key(|at| place.get(ids[*at].as_str()).copied().unwrap_or(usize::MAX));
            }
        }
        if !self.server() || self.grouped().is_some() {
            order = self.ask("", &[], &sorts).sorted(&rows, order);
        }
        order.retain(|at| !mood.gone.contains(&ids[*at]));
        let all = order.len();
        let page = if mood.asked == query { self.page(mood) } else { 1 };
        let (lines, leaf) = self.lines(mood, &rows, &ids, &order, page);
        Seen { rows, ids, order, lines, leaf, all }
    }

    fn leaf(&self, mood: &Mood, total: usize, page: usize) -> Leaf {
        if self.server() {
            let whole = self.p.total.map_or(total, |total| total.get().max(0.0) as usize);
            return sums::leaf(whole, self.size(mood), page);
        }
        if self.p.has("more") {
            let step = self.size(mood).unwrap_or(sums::TALL);
            return Leaf { from: 0, to: (step * (mood.more + 1)).min(total), page: 1, pages: 1, total, size: Some(step) };
        }
        sums::leaf(total, self.size(mood), page)
    }

    fn lines(&self, mood: &Mood, rows: &[Vec<String>], ids: &[String], order: &[usize], page: usize) -> (Vec<Line>, Leaf) {
        let mut lines = Vec::new();
        if let Some(by) = self.grouped() {
            let column = self.column(by);
            let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
            for at in order {
                let name = column.write(rows[*at].get(by).map_or("", String::as_str), self.p.now());
                match groups.last_mut().filter(|(known, _)| known.eq_ignore_ascii_case(&name)) {
                    Some((_, some)) => some.push(*at),
                    None => groups.push((name, vec![*at])),
                }
            }
            let open = groups.iter().filter(|(name, _)| !mood.folded.contains(name)).map(|(_, some)| some.len()).sum();
            let leaf = self.leaf(mood, open, page);
            let mut place = 0;
            for (name, some) in groups {
                let shut = mood.folded.contains(&name);
                let end = place + if shut { 0 } else { some.len() };
                let here = if self.server() || leaf.size.is_none() { true } else if end > place { place < leaf.to && end > leaf.from } else { place >= leaf.from && (place < leaf.to || leaf.page == leaf.pages) };
                let from = place;
                place = end;
                if !here {
                    continue;
                }
                lines.push(Line::Group { name, rows: some.clone(), shut });
                if !shut {
                    let kept = some.into_iter().enumerate().map(|(step, at)| (from + step, at)).filter(|(place, _)| self.server() || (leaf.from..leaf.to).contains(place));
                    lines.extend(kept.map(|(place, at)| Line::Row { at, depth: 0, kids: 0, place }));
                }
            }
            return (lines, leaf);
        }
        let walked: Vec<(usize, usize, usize)> = match self.under() {
            Some(under) => sums::tree(rows, ids, under, order, &mood.folded),
            None => order.iter().map(|at| (*at, 0, 0)).collect(),
        };
        let leaf = self.leaf(mood, walked.len(), page);
        let (from, to) = if self.server() { (0, walked.len()) } else { (leaf.from, leaf.to) };
        lines.extend(walked.into_iter().enumerate().skip(from).take(to - from).map(|(place, (at, depth, kids))| Line::Row { at, depth, kids, place }));
        (lines, leaf)
    }

    pub fn picked(&self, mood: &Mood) -> Vec<String> {
        self.p.picked.as_ref().map_or_else(|| mood.picked.clone(), |taken| (taken.get)())
    }

    pub fn picks(&self) -> bool {
        self.p.has("pick") || self.p.has("single") || self.p.picked.is_some() || self.p.actions.is_some()
    }

    pub fn edits(&self, column: usize) -> bool {
        (self.p.has("editable") || self.p.onedit.is_some()) && self.column(column).edits
    }

    pub fn row_id(&self, id: &str) -> String {
        format!("{}-{}", self.id, short_hash(id))
    }

    pub fn cell_id(&self, id: &str, column: usize) -> String {
        format!("{}-{column}", self.row_id(id))
    }

    fn pick(&self, mood: &mut Mood, new: Vec<String>, done: &mut Done) {
        mood.said = format!("{} picked", new.len());
        done.tone = Some(if new.is_empty() { 440.0 } else { 660.0 });
        if let Some(tell) = self.p.change.clone() {
            let all = new.clone();
            done.call(move || tell(all));
        }
        match self.p.picked.clone() {
            Some(taken) => done.call(move || (taken.set)(new)),
            None => mood.picked = new,
        }
    }

    fn turn(&self, mood: &mut Mood, page: usize) {
        mood.page = Some(page);
        mood.given = self.p.page.map(|page| page.get().max(1.0) as usize);
        mood.more = 0;
        mood.top = 0;
    }

    fn rule(&self, mood: &mut Mood, query: &str, column: usize, rule: Option<Rule>, done: &mut Done) {
        let rule = rule.filter(|rule| !rule.idle() || matches!(rule, Rule::Words(..)));
        match (mood.sifts.iter().position(|(at, _)| *at == column), rule) {
            (Some(at), Some(rule)) => mood.sifts[at].1 = rule,
            (Some(at), None) => {
                mood.sifts.remove(at);
            }
            (None, Some(rule)) => mood.sifts.push((column, rule)),
            (None, None) => {}
        }
        self.sifted(mood, query, done);
    }

    fn sifted(&self, mood: &mut Mood, query: &str, done: &mut Done) {
        self.turn(mood, 1);
        mood.view = None;
        if !self.server() {
            mood.said = plural(self.see(mood, query).all, "row found", "rows found");
        }
        if let Some(tell) = self.p.onfilter.clone() {
            let text = self.write_sifts(&mood.sifts);
            done.call(move || tell(text));
        }
    }

    pub fn write_sifts(&self, sifts: &[(usize, Rule)]) -> String {
        sifts.iter().filter(|(_, rule)| !rule.idle()).map(|(at, rule)| format!("{}: {}", self.column(*at).title, rule.write())).collect::<Vec<_>>().join("; ")
    }

    fn sort_to(&self, mood: &mut Mood, sorts: Sorts, done: &mut Done) {
        self.turn(mood, 1);
        mood.said = match sorts.as_slice() {
            [] => "Not sorted".into(),
            some => format!("Sorted by {}", some.iter().map(|(at, up)| format!("{}, {}", self.column(*at).title, if *up { "up" } else { "down" })).collect::<Vec<_>>().join(", then ")),
        };
        if let Some(tell) = self.p.onsort.clone() {
            let (by, up) = sorts.first().map_or((String::new(), true), |(at, up)| (self.column(*at).title.clone(), *up));
            done.call(move || tell(by, !up));
        }
        mood.sorts = Some(sorts);
        mood.rows = None;
    }

    fn put(&self, mood: &mut Mood, row: &str, column: usize, new: String, done: &mut Done) {
        let ids = self.ids();
        let Some(at) = ids.iter().position(|id| id == row) else { return };
        let given = self.p.rows.as_ref().and_then(|rows| rows.0[at].get(column)).cloned().unwrap_or_default();
        let now = self.rows(mood, &ids)[at].get(column).cloned().unwrap_or_default();
        if now == new {
            return;
        }
        mood.patches.retain(|patch| patch.row != row || patch.column != column);
        if given != new {
            mood.patches.push(Patch { row: row.into(), column, old: given, new: new.clone() });
        }
        mood.mark = mood.mark.wrapping_add(1);
        mood.fresh = Some(self.cell_id(row, column));
        mood.said = format!("{} saved", self.column(column).title);
        done.tone = Some(660.0);
        done.later.push((COOL, Deed::Cool(mood.mark)));
        if let Some(tell) = self.p.onedit.clone() {
            let (row, title) = (row.to_string(), self.column(column).title.clone());
            done.call(move || tell(row, title, new));
        }
    }

    fn commit(&self, mood: &mut Mood, done: &mut Done) -> bool {
        let Some(edit) = mood.edit.take() else { return true };
        let column = self.column(edit.column);
        if let Some(wrong) = column.wrong(&edit.draft, self.p.now()) {
            mood.said = wrong.clone();
            done.focus = Some(format!("{}-input", self.id));
            mood.edit = Some(Edit { wrong: Some(wrong), ..edit });
            return false;
        }
        let new = column.neat(&edit.draft, self.p.now());
        self.put(mood, &edit.row, edit.column, new, done);
        true
    }

    fn start(&self, mood: &mut Mood, query: &str, row: &str, column: usize, done: &mut Done) {
        let seen = self.see(mood, query);
        let Some(at) = seen.ids.iter().position(|id| id == row) else { return };
        let text = seen.cell(at, column).to_string();
        let own = self.column(column);
        if !own.choices.is_empty() || own.hold == Hold::Bool {
            mood.spot = Some((row.into(), column));
            done.focus = Some(self.cell_id(row, column));
            return;
        }
        let draft = match own.hold {
            Hold::Date | Hold::Ago => own.write(&text, self.p.now()),
            _ => text,
        };
        let draft = if draft == crate::kit::tick::stat::figure::NOTHING { String::new() } else { draft };
        mood.edit = Some(Edit { row: row.into(), column, draft, wrong: None });
        done.focus = Some(format!("{}-input", self.id));
    }

    fn beside(&self, mood: &Mood, query: &str, row: &str, column: usize, back: bool) -> Option<(String, usize)> {
        let seen = self.see(mood, query);
        let columns: Vec<usize> = self.visible(mood).into_iter().filter(|at| self.edits(*at)).collect();
        let all: Vec<(usize, usize)> = seen.shown().flat_map(|at| columns.iter().map(move |column| (at, *column))).collect();
        let now = all.iter().position(|(at, own)| seen.ids[*at] == row && *own == column)?;
        let next = if back { now.checked_sub(1)? } else { now + 1 };
        all.get(next).map(|(at, column)| (seen.ids[*at].clone(), *column))
    }

    fn bury(&self, all: Vec<String>, done: &mut Done) {
        if let Some(tell) = self.p.onremove.clone() {
            done.call(move || tell(all));
        }
    }

    fn remove(&self, mood: &mut Mood, all: Vec<String>, done: &mut Done) {
        if all.is_empty() {
            return;
        }
        if let Some((_, last)) = mood.last.take() {
            self.bury(last, done);
        }
        let left: Vec<String> = self.picked(mood).into_iter().filter(|id| !all.contains(id)).collect();
        if left.len() != self.picked(mood).len() {
            self.pick(mood, left, done);
        }
        mood.mark = mood.mark.wrapping_add(1);
        mood.said = format!("{} removed", plural(all.len(), "row", "rows"));
        mood.gone.extend(all.iter().cloned());
        mood.last = Some((mood.mark, all));
        mood.spot = None;
        done.focus = Some(format!("{}-undo", self.id));
        done.later.push((REGRET, Deed::Bury(mood.mark)));
    }

    fn work(&self, job: &str, all: Vec<String>, done: &mut Done) {
        if let Some(tell) = self.p.onaction.clone() {
            let job = job.to_string();
            done.call(move || tell(job, all));
        }
    }

    fn sheet_text(&self, mood: &Mood, query: &str) -> String {
        let seen = self.see(mood, query);
        let columns: Vec<usize> = self.visible(mood).into_iter().collect();
        let picked = self.picked(mood);
        let head: Vec<String> = columns.iter().map(|at| self.column(*at).title.clone()).collect();
        let rows: Vec<Vec<String>> = seen
            .order
            .iter()
            .filter(|at| picked.is_empty() || picked.contains(&seen.ids[**at]))
            .map(|at| {
                columns
                    .iter()
                    .map(|column| {
                        let text = seen.cell(*at, *column);
                        if matches!(self.column(*column).hold, Hold::Person | Hold::Image) { first(text).into() } else { text.to_string() }
                    })
                    .collect()
            })
            .collect();
        sums::csv(&head, &rows)
    }

    fn drop_row(&self, mood: &mut Mood, query: &str, from: &str, to: &str, after: bool, done: &mut Done) {
        let seen = self.see(mood, query);
        let mut order: Vec<String> = seen.order.iter().map(|at| seen.ids[*at].clone()).collect();
        if from == to || !order.iter().any(|id| id == to) {
            return;
        }
        order.retain(|id| id != from);
        let at = order.iter().position(|id| id == to).map_or(order.len(), |at| at + usize::from(after));
        order.insert(at, from.to_string());
        mood.said = format!("{from} is now row {}", at + 1);
        mood.sorts = Some(Vec::new());
        mood.rows = Some(order.clone());
        if let Some(tell) = self.p.onorder.clone() {
            done.call(move || tell(order));
        }
    }

    pub fn apply(&self, mood: &mut Mood, view: usize) {
        let Some(one) = self.p.views.as_ref().and_then(|views| views.0.get(view)) else { return };
        mood.view = Some(view);
        mood.typed.clear();
        mood.sifts = one.sifts.iter().filter_map(|(title, rule)| self.named(title).and_then(|at| Rule::read(&self.column(at), rule, self.p.now()).map(|rule| (at, rule)))).collect();
        mood.sorts = one.sort.as_deref().map(|text| self.read_sorts(text));
        self.turn(mood, 1);
    }

    pub fn act(&self, mood: &mut Mood, query: &str, deed: &Deed, press: &Press) -> Done {
        let mut done = Done::default();
        if mood.asked != query {
            mood.asked = query.into();
            self.turn(mood, 1);
        }
        match deed {
            Deed::Find => {
                self.turn(mood, 1);
                mood.asked = press.value.clone();
                if !self.server() {
                    mood.said = plural(self.see(mood, &press.value).all, "row found", "rows found");
                }
                self.searched(press.value.clone(), &mut done);
            }
            Deed::Wipe => {
                mood.asked = String::new();
                self.turn(mood, 1);
                mood.said = "Search cleared".into();
                done.focus = Some(format!("{}-search", self.id));
                self.searched(String::new(), &mut done);
            }
            Deed::Sort(column) => {
                let mut sorts = self.sorts(mood);
                let now = sorts.iter().position(|(at, _)| at == column);
                match (now, press.shift) {
                    (Some(at), true) if !sorts[at].1 => {
                        sorts.remove(at);
                    }
                    (Some(at), true) => sorts[at].1 = false,
                    (None, true) => sorts.push((*column, true)),
                    (Some(at), false) => sorts = vec![(*column, !sorts[at].1)],
                    (None, false) => sorts = vec![(*column, true)],
                }
                self.sort_to(mood, sorts, &mut done);
            }
            Deed::SortTo(column, up) => self.sort_to(mood, vec![(*column, *up)], &mut done),
            Deed::Unsort(column) => {
                let mut sorts = self.sorts(mood);
                sorts.retain(|(at, _)| at != column);
                self.sort_to(mood, sorts, &mut done);
            }
            Deed::Any(column, name) => {
                let mut all = match mood.sifts.iter().find(|(at, _)| at == column) {
                    Some((_, Rule::Any(all))) => all.clone(),
                    _ => Vec::new(),
                };
                match all.iter().position(|one| one.eq_ignore_ascii_case(name)) {
                    Some(at) => {
                        all.remove(at);
                    }
                    None => all.push(name.clone()),
                }
                self.rule(mood, query, *column, Some(Rule::Any(all)), &mut done);
            }
            Deed::Low(column) | Deed::High(column) => {
                let own = self.column(*column);
                let low = matches!(deed, Deed::Low(_));
                let now = mood.sifts.iter().find(|(at, _)| at == column).map(|(_, rule)| rule.clone());
                let dated = own.sieve(&[]) == sums::Sieve::Days;
                self.type_in(mood, *column, low, &press.value);
                let rule = if dated {
                    let (a, b) = if let Some(Rule::Days(a, b)) = now { (a, b) } else { (None, None) };
                    let new = day(&press.value, self.p.now()).filter(|_| press.value.trim().len() > 3);
                    if low { Rule::Days(new, b) } else { Rule::Days(a, new) }
                } else {
                    let (a, b) = if let Some(Rule::Between(a, b)) = now { (a, b) } else { (None, None) };
                    let new = amount(&press.value, own.comma());
                    if low { Rule::Between(new, b) } else { Rule::Between(a, new) }
                };
                self.rule(mood, query, *column, Some(rule), &mut done);
            }
            Deed::Span(column, low, high) => {
                mood.typed.retain(|(at, _)| at / 4 != *column || at % 4 == 0);
                let same = mood.sifts.iter().any(|(at, rule)| at == column && *rule == Rule::Between(*low, *high));
                self.rule(mood, query, *column, (!same).then_some(Rule::Between(*low, *high)), &mut done);
            }
            Deed::Within(column, from, to) => {
                mood.typed.retain(|(at, _)| at / 4 != *column || at % 4 == 0);
                if let Some(today) = self.p.now() {
                    let rule = Rule::Days(Some(today.add_days(*from)), Some(today.add_days(*to)));
                    let same = mood.sifts.iter().any(|(at, now)| at == column && *now == rule);
                    self.rule(mood, query, *column, (!same).then_some(rule), &mut done);
                }
            }
            Deed::How(column, how) => {
                let text = match mood.sifts.iter().find(|(at, _)| at == column) {
                    Some((_, Rule::Words(_, text))) => text.clone(),
                    _ => String::new(),
                };
                self.rule(mood, query, *column, Some(Rule::Words(*how, text)), &mut done);
                if !how.alone() {
                    done.focus = Some(format!("{}-words-{column}", self.id));
                }
            }
            Deed::Word(column) => {
                let how = match mood.sifts.iter().find(|(at, _)| at == column) {
                    Some((_, Rule::Words(how, _))) => *how,
                    _ => How::Has,
                };
                self.rule(mood, query, *column, Some(Rule::Words(how, press.value.clone())), &mut done);
            }
            Deed::Seek(column) => {
                mood.typed.retain(|(at, _)| *at != column * 4);
                mood.typed.push((column * 4, press.value.clone()));
            }
            Deed::Drop(column) => {
                mood.typed.retain(|(at, _)| at / 4 != *column);
                self.rule(mood, query, *column, None, &mut done);
            }
            Deed::Clear => {
                mood.typed.clear();
                mood.sifts.clear();
                if !query.is_empty() {
                    mood.asked = String::new();
                    self.searched(String::new(), &mut done);
                }
                self.sifted(mood, "", &mut done);
                if self.p.has("search") {
                    done.focus = Some(format!("{}-search", self.id));
                }
            }
            Deed::View(at) => {
                self.apply(mood, *at);
                mood.said = format!("{}, {}", self.p.views.as_ref().and_then(|views| views.0.get(*at)).map_or("", |view| &view.name), plural(self.see(mood, query).all, "row", "rows"));
                if let Some(tell) = self.p.onfilter.clone() {
                    let text = self.write_sifts(&mood.sifts);
                    done.call(move || tell(text));
                }
            }
            Deed::Page(page) => self.go(mood, query, *page, &mut done),
            Deed::Goto => {
                if let Some(page) = press.value.trim().parse::<usize>().ok().filter(|page| *page > 0) {
                    self.go(mood, query, page, &mut done);
                }
            }
            Deed::Size(size) => {
                let from = self.see(mood, query).leaf.from;
                mood.size = Some(*size);
                self.turn(mood, from / (*size).max(1) + 1);
                mood.said = format!("{size} rows a page");
                self.paged(self.page(mood), &mut done);
            }
            Deed::More => {
                let before = self.see(mood, query).leaf.to;
                mood.more += 1;
                let seen = self.see(mood, query);
                mood.said = format!("{} of {} shown", seen.leaf.to, seen.leaf.total);
                let next = seen.shown().nth(before).map(|at| self.row_id(&seen.ids[at]));
                done.focus = next;
            }
            Deed::Pick(id) => {
                let now = self.picked(mood);
                let on = now.contains(id);
                let single = self.p.has("single");
                let order = || {
                    let seen = self.see(mood, query);
                    seen.shown().map(|at| seen.ids[at].clone()).collect::<Vec<String>>()
                };
                let range = mood.anchor.as_ref().filter(|_| press.shift && !single).and_then(|anchor| {
                    let order = order();
                    let (a, b) = (order.iter().position(|one| one == anchor)?, order.iter().position(|one| one == id)?);
                    Some(order[a.min(b)..=a.max(b)].to_vec())
                });
                let new = match (range, on) {
                    (Some(range), false) => {
                        let mut all = now;
                        all.extend(range.into_iter().filter(|one| !all.contains(one)).collect::<Vec<_>>());
                        all
                    }
                    (Some(range), true) => now.into_iter().filter(|one| !range.contains(one)).collect(),
                    (None, true) => now.into_iter().filter(|one| one != id).collect(),
                    (None, false) if single => vec![id.clone()],
                    (None, false) => now.into_iter().chain([id.clone()]).collect(),
                };
                mood.anchor = Some(id.clone());
                self.pick(mood, new, &mut done);
            }
            Deed::Whole => {
                let seen = self.see(mood, query);
                let here: Vec<String> = seen.shown().map(|at| seen.ids[at].clone()).collect();
                let mut now = self.picked(mood);
                if here.iter().all(|id| now.contains(id)) {
                    now.retain(|id| !here.contains(id));
                } else {
                    now.extend(here.into_iter().filter(|id| !now.contains(id)).collect::<Vec<_>>());
                }
                self.pick(mood, now, &mut done);
            }
            Deed::Every => {
                let seen = self.see(mood, query);
                let all = seen.order.iter().map(|at| seen.ids[*at].clone()).collect();
                self.pick(mood, all, &mut done);
            }
            Deed::Nobody => {
                mood.anchor = None;
                self.pick(mood, Vec::new(), &mut done);
            }
            Deed::Open(id) => {
                if mood.open.contains(id) && !mood.shut.contains(id) {
                    mood.shut.push(id.clone());
                    done.later.push((SHUTTING, Deed::Shut(id.clone())));
                    mood.said = "Details closed".into();
                } else {
                    mood.shut.retain(|one| one != id);
                    if !mood.open.contains(id) {
                        mood.open.push(id.clone());
                    }
                    mood.said = "Details open".into();
                }
            }
            Deed::Shut(id) => {
                if mood.shut.contains(id) {
                    mood.shut.retain(|one| one != id);
                    mood.open.retain(|one| one != id);
                }
            }
            Deed::Fold(name) => match mood.folded.iter().position(|one| one == name) {
                Some(at) => {
                    mood.folded.remove(at);
                    mood.said = format!("{name} is open");
                }
                None => {
                    mood.folded.push(name.clone());
                    mood.said = format!("{name} is closed");
                }
            },
            Deed::Spot(id, column) => {
                mood.spot = Some((id.clone(), *column));
                done.focus = Some(if *column < self.width() {
                    let seen = self.see(mood, query);
                    let now = seen.ids.iter().position(|one| one == id).map_or("", |at| seen.cell(at, *column));
                    let at = self.column(*column).choices.iter().position(|choice| choice.eq_ignore_ascii_case(now)).unwrap_or(0);
                    format!("{}-choice-{at}", self.id)
                } else {
                    format!("{}-menu-0", self.id)
                });
            }
            Deed::Head(column) => mood.head = Some(*column),
            Deed::Tray(column) => mood.tray = Some(*column),
            Deed::Job(job) => {
                if let Some((id, _)) = mood.spot.clone() {
                    self.work(job, vec![id], &mut done);
                }
            }
            Deed::Bulk(job) => self.work(job, self.picked(mood), &mut done),
            Deed::Edit(row, column) => {
                if self.commit(mood, &mut done) {
                    self.start(mood, query, row, *column, &mut done);
                }
            }
            Deed::Draft => {
                if let Some(edit) = &mut mood.edit {
                    edit.draft = press.value.clone();
                    edit.wrong = None;
                }
            }
            Deed::DraftKey => {
                let Some(edit) = mood.edit.clone() else { return done };
                match press.key.as_str() {
                    "Enter" => {
                        if self.commit(mood, &mut done) {
                            done.focus = Some(self.cell_id(&edit.row, edit.column));
                        }
                    }
                    "Escape" => {
                        mood.edit = None;
                        mood.said = "Not changed".into();
                        done.focus = Some(self.cell_id(&edit.row, edit.column));
                    }
                    "Tab" => {
                        let next = self.beside(mood, query, &edit.row, edit.column, press.shift);
                        if self.commit(mood, &mut done) {
                            if let Some((row, column)) = next {
                                self.start(mood, query, &row, column, &mut done);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Deed::Blur(row, column) => {
                if mood.edit.as_ref().is_some_and(|edit| edit.row == *row && edit.column == *column) {
                    let wrong = self.column(*column).wrong(mood.edit.as_ref().map_or("", |edit| &edit.draft), self.p.now()).is_some();
                    if wrong {
                        mood.edit = None;
                        mood.said = "Not changed".into();
                    } else {
                        self.commit(mood, &mut done);
                    }
                }
            }
            Deed::Choose(choice) => {
                if let Some((row, column)) = mood.spot.clone() {
                    self.put(mood, &row, column, choice.clone(), &mut done);
                }
            }
            Deed::Flip(row, column) => {
                let ids = self.ids();
                if let Some(at) = ids.iter().position(|id| id == row) {
                    let now = self.rows(mood, &ids)[at].get(*column).cloned().unwrap_or_default();
                    let words = ["yes", "true", "1", "on", "y"].into_iter().zip(["no", "false", "0", "off", "n"]);
                    let new = words.clone().find(|(yes, no)| now.eq_ignore_ascii_case(yes) || now.eq_ignore_ascii_case(no)).map_or(if sums::yes(&now) { "no" } else { "yes" }, |(yes, no)| if sums::yes(&now) { no } else { yes });
                    self.put(mood, row, *column, new.into(), &mut done);
                }
            }
            Deed::Remove(id) => {
                let id = if id.is_empty() { mood.spot.clone().map(|(id, _)| id) } else { Some(id.clone()) };
                self.remove(mood, id.into_iter().collect(), &mut done);
            }
            Deed::RemoveAll => self.remove(mood, self.picked(mood), &mut done),
            Deed::Undo => {
                if let Some((_, all)) = mood.last.take() {
                    mood.gone.retain(|id| !all.contains(id));
                    mood.said = format!("{} back", plural(all.len(), "row is", "rows are"));
                    done.focus = all.first().map(|id| self.row_id(id));
                }
            }
            Deed::Bury(mark) => {
                if mood.last.as_ref().is_some_and(|(last, _)| last == mark) {
                    if let Some((_, all)) = mood.last.take() {
                        self.bury(all, &mut done);
                    }
                }
            }
            Deed::Hide(column) => {
                let mut hidden: Vec<usize> = mood.hidden.clone().unwrap_or_else(|| (0..self.width()).filter(|at| self.column(*at).hidden).collect());
                let title = self.column(*column).title.clone();
                match hidden.iter().position(|at| at == column) {
                    Some(at) => {
                        hidden.remove(at);
                        mood.said = format!("{title} is shown");
                    }
                    None if self.visible(mood).len() > 1 => {
                        hidden.push(*column);
                        mood.said = format!("{title} is hidden");
                    }
                    None => mood.said = "One column has to stay".into(),
                }
                mood.hidden = Some(hidden);
            }
            Deed::Pin(column, side) => {
                mood.pins.retain(|(at, _)| at != column);
                mood.pins.push((*column, *side));
                mood.said = format!("{} is {}", self.column(*column).title, if side.is_some() { "pinned" } else { "not pinned" });
            }
            Deed::Shift(column, right) => {
                let shown = self.visible(mood);
                let at = shown.iter().position(|seat| seat == column);
                let next = at.and_then(|at| if *right { at.checked_add(1) } else { at.checked_sub(1) }).and_then(|at| shown.get(at)).copied();
                if let Some(next) = next {
                    self.seat(mood, *column, next, *right);
                }
            }
            Deed::Dense(at) => {
                mood.dense = Some(*at);
                mood.said = ["Tight rows", "Normal rows", "Airy rows"].get(*at).copied().unwrap_or_default().into();
            }
            Deed::Reset => {
                (mood.hidden, mood.seats, mood.dense, mood.rows) = (None, None, None, None);
                mood.pins.clear();
                mood.wide.clear();
                mood.said = "The columns are as they were".into();
            }
            Deed::Grip(column) => mood.drag = Some(Drag::Size { column: *column, left: press.page.0 - press.offset.0 }),
            Deed::Wider(column, by) => {
                let now = self.wide(mood, *column).unwrap_or(USUAL);
                self.stretch(mood, *column, now + f64::from(*by));
                mood.said = format!("{} pixels wide", self.wide(mood, *column).unwrap_or(USUAL));
            }
            Deed::Carry(column) => mood.drag = Some(Drag::Column { from: *column, over: None }),
            Deed::Lift(id) => mood.drag = Some(Drag::Row { from: id.clone(), over: None }),
            Deed::Over(column) => {
                if let Some(Drag::Column { over, .. }) = &mut mood.drag {
                    *over = Some(*column);
                }
            }
            Deed::Above(id) => {
                if let Some(Drag::Row { over, .. }) = &mut mood.drag {
                    *over = Some(id.clone());
                }
            }
            Deed::Pull => match mood.drag.clone() {
                Some(_) if press.buttons == 0 => self.release(mood, query, &mut done),
                Some(Drag::Size { column, left }) => self.stretch(mood, column, press.page.0 - left),
                _ => {}
            },
            Deed::Let => self.release(mood, query, &mut done),
            Deed::RowKey(id) => {
                let down = match press.key.as_str() {
                    "ArrowDown" => true,
                    "ArrowUp" => false,
                    _ => return done,
                };
                let seen = self.see(mood, query);
                let order: Vec<&String> = seen.order.iter().map(|at| &seen.ids[*at]).collect();
                let at = order.iter().position(|one| *one == id);
                let next = at.and_then(|at| if down { at.checked_add(1) } else { at.checked_sub(1) }).and_then(|at| order.get(at)).map(|next| next.to_string());
                if let Some(next) = next {
                    self.drop_row(mood, query, id, &next, down, &mut done);
                    done.focus = Some(format!("{}-grip", self.row_id(id)));
                }
            }
            Deed::Copy(text) => {
                mood.mark = mood.mark.wrapping_add(1);
                mood.fresh = Some(text.clone());
                mood.said = format!("Copied {text}");
                done.asks = Some(Asks::Copy(text.clone()));
                done.later.push((COOL, Deed::Cool(mood.mark)));
            }
            Deed::Cool(mark) => {
                if *mark == mood.mark {
                    mood.fresh = None;
                }
            }
            Deed::Csv(save) => {
                let text = self.sheet_text(mood, query);
                mood.said = if *save { "The file is on its way" } else { "Copied" }.into();
                done.asks = Some(if *save { Asks::Save(self.p.file.clone().unwrap_or_else(|| "table.csv".into()), text) } else { Asks::Copy(text) });
            }
            Deed::Scroll => {
                let row = self.row_px(mood);
                mood.top = (press.delta.max(0.0) / row / 4.0) as usize * 4;
            }
            Deed::Add => {
                if let Some(tell) = self.p.onadd.clone() {
                    done.call(move || tell());
                }
            }
            Deed::Retry => {
                if let Some(tell) = self.p.retry.clone() {
                    done.call(move || tell());
                }
            }
            Deed::Row(id) => {
                if let Some(tell) = self.p.onrow.clone() {
                    let id = id.clone();
                    done.call(move || tell(id));
                }
            }
            Deed::Step(list, at, count) => {
                let next = match press.key.as_str() {
                    "ArrowDown" => (at + 1) % count,
                    "ArrowUp" => (at + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    _ => return done,
                };
                done.focus = Some(format!("{}-{list}-{next}", self.id));
            }
        }
        done
    }

    fn type_in(&self, mood: &mut Mood, column: usize, low: bool, text: &str) {
        let slot = column * 4 + if low { 1 } else { 2 };
        mood.typed.retain(|(at, _)| *at != slot);
        mood.typed.push((slot, text.into()));
    }

    fn searched(&self, new: String, done: &mut Done) {
        if let Some(tell) = self.p.onsearch.clone() {
            let text = new.clone();
            done.call(move || tell(text));
        }
        done.query = Some(new);
    }

    fn paged(&self, page: usize, done: &mut Done) {
        if let Some(tell) = self.p.onpage.clone() {
            done.call(move || tell(page));
        }
    }

    fn go(&self, mood: &mut Mood, query: &str, page: usize, done: &mut Done) {
        let pages = self.see(mood, query).leaf.pages;
        let page = page.clamp(1, pages);
        self.turn(mood, page);
        mood.said = self.says(&self.see(mood, query).leaf);
        if self.p.has("sticky") || self.size(mood).unwrap_or(0) > sums::TALL {
            done.jump = Some(format!("{}-table", self.id));
        }
        self.paged(page, done);
    }

    pub fn says(&self, leaf: &Leaf) -> String {
        if leaf.total == 0 {
            return "No rows".into();
        }
        format!("Rows {} to {} of {}", leaf.from + 1, leaf.to, leaf.total)
    }

    fn release(&self, mood: &mut Mood, query: &str, done: &mut Done) {
        match mood.drag.take() {
            Some(Drag::Column { from, over: Some(over) }) if from != over => {
                let seats = self.seats(mood);
                let place = |at: usize| seats.iter().position(|seat| *seat == at);
                let after = place(from) < place(over);
                self.seat(mood, from, over, after);
            }
            Some(Drag::Row { from, over: Some(over) }) => {
                let seen = self.see(mood, query);
                let place = |id: &str| seen.order.iter().position(|at| seen.ids[*at] == id);
                let after = place(&from) < place(&over);
                self.drop_row(mood, query, &from, &over, after, done);
            }
            _ => {}
        }
    }

    fn seat(&self, mood: &mut Mood, from: usize, to: usize, after: bool) {
        let side = self.pinned(mood, to);
        if self.pinned(mood, from) != side {
            mood.pins.retain(|(at, _)| *at != from);
            mood.pins.push((from, side));
        }
        mood.seats = Some(sums::moved(self.seats(mood), from, to, after));
        let place = self.visible(mood).iter().position(|at| *at == from).map_or(1, |at| at + 1);
        mood.said = format!("{} is now column {place}", self.column(from).title);
    }

    pub fn wide(&self, mood: &Mood, column: usize) -> Option<f64> {
        mood.wide.iter().find(|(at, _)| *at == column).map(|(_, px)| *px).or_else(|| self.column(column).width)
    }

    fn stretch(&self, mood: &mut Mood, column: usize, px: f64) {
        let least = self.column(column).min.unwrap_or(NARROW);
        mood.wide.retain(|(at, _)| *at != column);
        mood.wide.push((column, px.round().clamp(least, WIDE.max(least))));
    }

    pub fn row_px(&self, mood: &Mood) -> f64 {
        const TALLS: [f64; 5] = [34.0, 40.0, 48.0, 56.0, 64.0];
        let at = self.p.size_at();
        match mood.dense {
            Some(0) => TALLS[at] - 10.0,
            Some(2) => TALLS[at] + 14.0,
            _ => TALLS[at],
        }
    }

    pub fn save(&self, mood: &Mood) -> String {
        let title = |at: usize| self.column(at).title.clone();
        let mut out = Vec::new();
        let mut line = |name: &str, text: String| out.push(format!("{name}\t{text}"));
        if let Some(sorts) = &mood.sorts {
            line("sort", self.write_sorts(sorts));
        }
        for (at, rule) in mood.sifts.iter().filter(|(_, rule)| !rule.idle()) {
            line("filter", format!("{}\t{}", title(*at), rule.write()));
        }
        if let Some(view) = mood.view {
            line("view", view.to_string());
        }
        if let Some(hidden) = &mood.hidden {
            line("hidden", hidden.iter().map(|at| title(*at)).collect::<Vec<_>>().join("\t"));
        }
        if let Some(seats) = &mood.seats {
            line("order", seats.iter().map(|at| title(*at)).collect::<Vec<_>>().join("\t"));
        }
        for (at, side) in &mood.pins {
            line("pin", format!("{}\t{}", title(*at), side.map_or("none", |side| if side == Side::Left { "left" } else { "right" })));
        }
        for (at, px) in &mood.wide {
            line("width", format!("{}\t{px}", title(*at)));
        }
        if let Some(size) = mood.size {
            line("size", size.to_string());
        }
        if let Some(dense) = mood.dense {
            line("rows", dense.to_string());
        }
        if !mood.folded.is_empty() {
            line("folded", mood.folded.join("\t"));
        }
        out.join("\n")
    }

    pub fn load(&self, mood: &mut Mood, text: &str) {
        for line in text.lines() {
            let (name, rest) = line.split_once('\t').unwrap_or((line, ""));
            let mut words = rest.split('\t');
            let all = || rest.split('\t').filter_map(|title| self.named(title)).collect::<Vec<usize>>();
            match name {
                "sort" => mood.sorts = Some(self.read_sorts(rest)),
                "view" => mood.view = rest.parse().ok(),
                "hidden" => mood.hidden = Some(all()),
                "order" => mood.seats = Some(all()),
                "size" => mood.size = rest.parse().ok(),
                "rows" => mood.dense = rest.parse().ok(),
                "folded" => mood.folded = words.map(Into::into).collect(),
                "filter" | "pin" | "width" => {
                    let Some(at) = words.next().and_then(|title| self.named(title)) else { continue };
                    let given = words.next().unwrap_or_default();
                    match name {
                        "pin" => mood.pins.push((at, Side::named(given))),
                        "width" => mood.wide.extend(given.parse().ok().map(|px| (at, px))),
                        _ => {
                            if let Some(rule) = Rule::read(&self.column(at), given, self.p.now()) {
                                mood.sifts.push((at, rule));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub fn notice(&self, pulse: &mut Pulse, mood: &Mood, query: &str, seen: &Seen) {
        let place = format!("{query}\n{:?}{:?}{:?}{}", mood.sifts, mood.sorts, mood.size, self.page(mood));
        let same = pulse.place == place && !pulse.seen.is_empty();
        let mut next = HashMap::new();
        for at in seen.shown() {
            let id = &seen.ids[at];
            let row = &seen.rows[at];
            let beats = match pulse.seen.get(id) {
                Some((old, beats)) => row
                    .iter()
                    .enumerate()
                    .map(|(column, text)| {
                        let beat = beats.get(column).copied().unwrap_or(0);
                        match old.get(column) {
                            Some(old) if old != text => {
                                let own = self.column(column);
                                let today: Option<Date> = self.p.now();
                                let fell = sums::value(&own, text, today).zip(sums::value(&own, old, today)).is_some_and(|(new, old)| new < old);
                                let next = beat.abs() % 2 + 1;
                                if fell { -next } else { next }
                            }
                            _ => beat,
                        }
                    })
                    .collect(),
                None if same => vec![3; row.len().max(1)],
                None => Vec::new(),
            };
            next.insert(id.clone(), (row.clone(), beats));
        }
        *pulse = Pulse { seen: next, place };
    }
}
