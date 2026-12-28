use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;

use crate::{icons, Color, Num, Strs, Visual};

pub(super) const TACK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path fill=\"currentColor\" fill-opacity=\".22\" d=\"M8.500 3.500h7l-1 6.500 3.500 3.500v2H6v-2l3.500-3.500z\"/><path d=\"M12 15.500v5\"/></svg>";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowAct {
    pub name: String,
    pub icon: Option<Visual>,
    pub color: Option<Color>,
    pub away: bool,
    pub flips: Option<String>,
}

pub fn rowact(name: impl ToString) -> RowAct {
    let name = name.to_string();
    let usual = |icon: icons::Icon, color: Color| (Some(Visual::from(icon)), Some(color));
    let (icon, color) = match name.to_lowercase().as_str() {
        "delete" | "remove" => usual(icons::trash(), Color::Red),
        "archive" => usual(icons::archive(), Color::Emerald),
        "pin" => (Some(Visual::Svg(TACK.into())), Some(Color::Amber)),
        "unread" | "read" => usual(icons::mail(), Color::Blue),
        "snooze" | "later" => usual(icons::clock(), Color::Amber),
        "done" => usual(icons::check(), Color::Emerald),
        "mute" => usual(icons::bell_off(), Color::Violet),
        "share" => usual(icons::share_2(), Color::Sky),
        "reply" => usual(icons::reply(), Color::Sky),
        "flag" => usual(icons::flag(), Color::Orange),
        "save" => usual(icons::bookmark(), Color::Violet),
        _ => (None, None),
    };
    RowAct { name, icon, color, away: false, flips: None }
}

impl RowAct {
    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn away(mut self) -> Self {
        self.away = true;
        self
    }

    pub fn flips(mut self, word: impl ToString) -> Self {
        self.flips = Some(word.to_string());
        self
    }
}

impl From<&str> for RowAct {
    fn from(name: &str) -> RowAct {
        rowact(name)
    }
}

impl From<String> for RowAct {
    fn from(name: String) -> RowAct {
        rowact(name)
    }
}

impl<A: ToString, B: Into<Visual>> From<(A, B)> for RowAct {
    fn from((name, icon): (A, B)) -> RowAct {
        rowact(name).icon(icon)
    }
}

impl<A: ToString, B: Into<Visual>, C: Into<Color>> From<(A, B, C)> for RowAct {
    fn from((name, icon, color): (A, B, C)) -> RowAct {
        rowact(name).icon(icon).color(color)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowActs(pub Vec<RowAct>);

impl From<&str> for RowActs {
    fn from(name: &str) -> RowActs {
        RowActs(vec![rowact(name)])
    }
}

impl From<RowAct> for RowActs {
    fn from(one: RowAct) -> RowActs {
        RowActs(vec![one])
    }
}

impl<A: Into<RowAct>, const N: usize> From<[A; N]> for RowActs {
    fn from(all: [A; N]) -> RowActs {
        RowActs(all.into_iter().map(Into::into).collect())
    }
}

impl<A: Into<RowAct>> From<Vec<A>> for RowActs {
    fn from(all: Vec<A>) -> RowActs {
        RowActs(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListRow {
    pub id: String,
    pub title: String,
    pub text: Option<String>,
    pub note: Option<String>,
    pub time: Option<String>,
    pub value: Option<String>,
    pub badge: Option<String>,
    pub kind: Option<String>,
    pub group: Option<String>,
    pub status: Option<String>,
    pub face: Option<String>,
    pub image: Option<String>,
    pub href: Option<String>,
    pub icon: Option<Visual>,
    pub color: Option<Color>,
    pub tags: Vec<String>,
    pub amount: Option<(f64, String)>,
    pub progress: Option<f64>,
    pub rating: Option<f64>,
    pub count: Option<u32>,
    pub was: Option<u32>,
    pub switch: Option<bool>,
    pub words: Vec<String>,
    pub inside: Vec<ListRow>,
    pub left: Vec<RowAct>,
    pub right: Vec<RowAct>,
    pub menu: Vec<RowAct>,
    pub slot: Option<usize>,
}

pub fn listrow(title: impl ToString) -> ListRow {
    ListRow { title: title.to_string(), ..ListRow::default() }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl crate::Maybe) -> Self {
            self.$name = $name.maybe();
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

macro_rules! acts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl Into<RowActs>) -> Self {
            self.$name = $name.into().0;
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

impl ListRow {
    texts!(text note time value badge kind group status image href);
    marks!(done unread pinned muted open locked wide playing online opens strong fixed);
    acts!(left right menu);
    counts!(count was);

    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn mark(mut self, word: &str, on: bool) -> Self {
        self.set(word, on);
        self
    }

    pub fn set(&mut self, word: &str, on: bool) {
        self.words.retain(|known| known != word);
        if on {
            self.words.push(word.into());
        }
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.iter().any(|known| known == word)
    }

    pub fn person(mut self) -> Self {
        self.face = Some(String::new());
        self
    }

    pub fn avatar(mut self, src: impl ToString) -> Self {
        self.face = Some(src.to_string());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn tags(mut self, tags: impl Into<Strs>) -> Self {
        self.tags = tags.into().0;
        self
    }

    pub fn amount(mut self, amount: impl Into<Num>, currency: impl ToString) -> Self {
        self.amount = Some((amount.into().get(), currency.to_string()));
        self
    }

    pub fn progress(mut self, share: impl Into<Num>) -> Self {
        self.progress = Some(share.into().get().clamp(0.0, 100.0));
        self
    }

    pub fn rating(mut self, score: impl Into<Num>) -> Self {
        self.rating = Some(score.into().get().clamp(0.0, 5.0));
        self
    }

    pub fn switch(mut self, on: bool) -> Self {
        self.switch = Some(on);
        self
    }

    pub fn inside(mut self, rows: impl Into<ListRows>) -> Self {
        self.inside = rows.into().0;
        self
    }

    pub fn is_plain(&self) -> bool {
        *self == ListRow { id: self.id.clone(), title: self.title.clone(), ..ListRow::default() }
    }

    pub fn hits(&self, needle: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(needle);
        let texts = [&self.text, &self.note, &self.kind, &self.status, &self.badge, &self.value];
        needle.is_empty() || has(&self.title) || texts.into_iter().flatten().any(|text| has(text)) || self.tags.iter().any(|tag| has(tag)) || self.inside.iter().any(|row| row.hits(needle))
    }

    pub fn initial(&self) -> String {
        let first = self.title.trim().chars().next().filter(|letter| letter.is_alphabetic());
        first.map_or_else(|| "#".to_string(), |letter| letter.to_uppercase().collect())
    }
}

macro_rules! plain {
    ($($ty:ty)*) => {$(
        impl From<$ty> for ListRow {
            fn from(title: $ty) -> ListRow {
                listrow(title)
            }
        }
    )*};
}
plain!(&str String &String char i32 i64 u32 u64 usize f64);

impl<A: ToString, B: crate::Maybe> From<(A, B)> for ListRow {
    fn from((title, text): (A, B)) -> ListRow {
        listrow(title).text(text)
    }
}

impl<A: Into<Visual>, B: ToString, C: crate::Maybe> From<(A, B, C)> for ListRow {
    fn from((icon, title, text): (A, B, C)) -> ListRow {
        listrow(title).icon(icon).text(text)
    }
}

impl From<&ListRow> for ListRow {
    fn from(row: &ListRow) -> ListRow {
        row.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListRows(pub Vec<ListRow>);

impl<R: Into<ListRow>, const N: usize> From<[R; N]> for ListRows {
    fn from(rows: [R; N]) -> ListRows {
        ListRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<ListRow> + Clone, const N: usize> From<&[R; N]> for ListRows {
    fn from(rows: &[R; N]) -> ListRows {
        ListRows(rows.iter().cloned().map(Into::into).collect())
    }
}

impl<R: Into<ListRow>> From<Vec<R>> for ListRows {
    fn from(rows: Vec<R>) -> ListRows {
        ListRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<ListRow> + Clone> From<&Vec<R>> for ListRows {
    fn from(rows: &Vec<R>) -> ListRows {
        ListRows(rows.iter().cloned().map(Into::into).collect())
    }
}

impl<R: Into<ListRow> + Clone> From<&[R]> for ListRows {
    fn from(rows: &[R]) -> ListRows {
        ListRows(rows.iter().cloned().map(Into::into).collect())
    }
}

impl From<ListRow> for ListRows {
    fn from(row: ListRow) -> ListRows {
        ListRows(vec![row])
    }
}

impl From<Strs> for ListRows {
    fn from(titles: Strs) -> ListRows {
        ListRows(titles.0.into_iter().map(listrow).collect())
    }
}

pub struct Given<T>(Cell<Option<T>>);

impl<T> Given<T> {
    pub fn new(given: T) -> Given<T> {
        Given(Cell::new(Some(given)))
    }
}

pub trait AsRows {
    fn rows(&self) -> ListRows;
}

impl<T: Into<ListRows>> AsRows for &Given<T> {
    fn rows(&self) -> ListRows {
        self.0.take().map(Into::into).unwrap_or_default()
    }
}

pub trait AsTitles {
    fn rows(&self) -> ListRows;
}

impl<T: Into<Strs>> AsTitles for &&Given<T> {
    fn rows(&self) -> ListRows {
        self.0.take().map(|given| ListRows::from(given.into())).unwrap_or_default()
    }
}

pub trait AsLazy {
    fn rows(&self) -> ListRows;
}

impl<T: Deref> AsLazy for Given<T>
where
    for<'a> ListRows: From<&'a T::Target>,
{
    fn rows(&self) -> ListRows {
        self.0.take().map(|given| ListRows::from(&*given)).unwrap_or_default()
    }
}

pub trait AsRow {
    fn row(&self) -> ListRow;
}

impl<T: Into<ListRow>> AsRow for Given<T> {
    fn row(&self) -> ListRow {
        self.0.take().map(Into::into).unwrap_or_default()
    }
}

pub trait AsTitle {
    fn row(&self) -> ListRow;
}

impl<T: ToString> AsTitle for &Given<T> {
    fn row(&self) -> ListRow {
        self.0.take().map(listrow).unwrap_or_default()
    }
}

pub trait FromRows {
    fn from_rows(rows: Vec<ListRow>) -> Self;
}

impl FromRows for ListRows {
    fn from_rows(rows: Vec<ListRow>) -> Self {
        ListRows(rows)
    }
}

impl FromRows for Vec<ListRow> {
    fn from_rows(rows: Vec<ListRow>) -> Self {
        rows
    }
}

impl FromRows for Vec<String> {
    fn from_rows(rows: Vec<ListRow>) -> Self {
        rows.into_iter().map(|row| row.title).collect()
    }
}

impl FromRows for Vec<(String, String)> {
    fn from_rows(rows: Vec<ListRow>) -> Self {
        rows.into_iter().map(|row| (row.title, row.text.unwrap_or_default())).collect()
    }
}

fn name_all(rows: &mut [ListRow], known: &mut HashSet<String>, turns: &mut HashMap<String, usize>) {
    for row in rows {
        let base = if row.id.is_empty() { row.title.clone() } else { row.id.clone() };
        let mut name = base.clone();
        let turn = turns.entry(base.clone()).or_insert(1);
        while !known.insert(name.clone()) {
            *turn += 1;
            name = format!("{base} {turn}");
        }
        row.id = name;
        name_all(&mut row.inside, known, turns);
    }
}

pub fn named(mut rows: Vec<ListRow>) -> Vec<ListRow> {
    name_all(&mut rows, &mut HashSet::new(), &mut HashMap::new());
    rows
}

pub fn find<'a>(rows: &'a [ListRow], id: &str) -> Option<&'a ListRow> {
    rows.iter().find_map(|row| if row.id == id { Some(row) } else { find(&row.inside, id) })
}

pub fn change(rows: &mut [ListRow], id: &str, edit: &mut dyn FnMut(&mut ListRow)) -> bool {
    for row in rows {
        if row.id == id {
            edit(row);
            return true;
        }
        if change(&mut row.inside, id, edit) {
            return true;
        }
    }
    false
}

pub fn drop_all(rows: &mut Vec<ListRow>, ids: &[String]) {
    rows.retain(|row| !ids.contains(&row.id));
    for row in rows {
        drop_all(&mut row.inside, ids);
    }
}

pub fn flat(rows: &[ListRow]) -> Vec<&ListRow> {
    rows.iter().flat_map(|row| std::iter::once(row).chain(flat(&row.inside))).collect()
}

pub fn merge(seen: &[ListRow], now: &[ListRow], given: &[ListRow]) -> Vec<ListRow> {
    if seen == given {
        return now.to_vec();
    }
    let index = |rows: &[ListRow]| -> HashMap<String, usize> { rows.iter().enumerate().map(|(at, row)| (row.id.clone(), at)).collect() };
    let (old, own, new) = (index(seen), index(now), index(given));
    let mut out: Vec<ListRow> = Vec::with_capacity(given.len());
    for row in given {
        let same = old.get(&row.id).is_some_and(|at| seen[*at] == *row);
        match (same, own.get(&row.id)) {
            (true, Some(at)) => out.push(now[*at].clone()),
            (true, None) => {}
            (false, _) => out.push(row.clone()),
        }
    }
    let shared = |rows: &[ListRow], other: &HashMap<String, usize>| -> Vec<String> { rows.iter().filter(|row| other.contains_key(&row.id)).map(|row| row.id.clone()).collect() };
    if shared(seen, &new) == shared(given, &old) {
        let mut ranked: Vec<ListRow> = out.iter().filter(|row| own.contains_key(&row.id)).cloned().collect();
        ranked.sort_by_key(|row| own.get(&row.id).copied());
        let mut ranked = ranked.into_iter();
        for spot in out.iter_mut().filter(|row| own.contains_key(&row.id)) {
            if let Some(row) = ranked.next() {
                *spot = row;
            }
        }
    }
    for (at, row) in now.iter().enumerate() {
        if old.contains_key(&row.id) || new.contains_key(&row.id) {
            continue;
        }
        let before = at.checked_sub(1).and_then(|at| now.get(at)).and_then(|before| out.iter().position(|one| one.id == before.id));
        match before {
            Some(place) => out.insert(place + 1, row.clone()),
            None if at == 0 => out.insert(0, row.clone()),
            None => out.push(row.clone()),
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListMove {
    pub id: String,
    pub from: usize,
    pub to: usize,
    pub group: String,
    pub before: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupNotes(pub Vec<(String, String)>);

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for GroupNotes {
    fn from(all: [(A, B); N]) -> GroupNotes {
        GroupNotes(all.into_iter().map(|(name, text)| (name.to_string(), text.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for GroupNotes {
    fn from(all: Vec<(A, B)>) -> GroupNotes {
        GroupNotes(all.into_iter().map(|(name, text)| (name.to_string(), text.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for GroupNotes {
    fn from((name, text): (A, B)) -> GroupNotes {
        GroupNotes(vec![(name.to_string(), text.to_string())])
    }
}
