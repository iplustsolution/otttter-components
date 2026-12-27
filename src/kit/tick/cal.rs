use std::rc::Rc;

pub mod plan;
pub mod view;

use super::css::Wants;
use super::month::{self, bar, board, day_id, sheet, Bar, Cell, Sheet};
use super::month_css::{BOX, MONTH};
use super::{button, cal_css, message, part, plural, samples, sign, spinner, whole, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::kit::entry::Tell;
use crate::kit::many_css::hue;
use crate::kit::picker::{quick_days, quick_ranges, Date};
use crate::kit::when::{marks, notes, tongue, walk, Mark, Rules, Time, Tongue, Word};
use crate::kit::Pairs;
use crate::{icons, Color, Num, Strs, Variant, Visual};

pub use plan::{calevent, heard, saved, CalEvent, Events, Planned, Saved, When};

pub const VIEWS: [&str; 5] = ["month", "week", "day", "agenda", "year"];
const SKINS: [&str; 6] = ["glow", "neon", "aurora", "clay", "raised", "crystal"];
const MOTIONS: [&str; 5] = ["slide", "fade", "zoom", "flip", "none"];
const TERMS: [(&str, &str); 15] = [
    ("en", "Month|Week|Day|Agenda|Year|New|All day|Nothing planned|Search|more"),
    ("en-us", "Month|Week|Day|Agenda|Year|New|All day|Nothing planned|Search|more"),
    ("es", "Mes|Semana|Día|Agenda|Año|Nuevo|Todo el día|Nada previsto|Buscar|más"),
    ("fr", "Mois|Semaine|Jour|Agenda|Année|Nouveau|Journée|Rien de prévu|Rechercher|de plus"),
    ("de", "Monat|Woche|Tag|Agenda|Jahr|Neu|Ganztägig|Nichts geplant|Suchen|mehr"),
    ("it", "Mese|Settimana|Giorno|Agenda|Anno|Nuovo|Tutto il giorno|Niente in programma|Cerca|altri"),
    ("pt", "Mês|Semana|Dia|Agenda|Ano|Novo|Dia inteiro|Nada planejado|Buscar|mais"),
    ("nl", "Maand|Week|Dag|Agenda|Jaar|Nieuw|Hele dag|Niets gepland|Zoeken|meer"),
    ("tr", "Ay|Hafta|Gün|Ajanda|Yıl|Yeni|Tüm gün|Plan yok|Ara|daha"),
    ("ru", "Месяц|Неделя|День|Список|Год|Новое|Весь день|Ничего нет|Поиск|ещё"),
    ("hi", "महीना|सप्ताह|दिन|सूची|साल|नया|पूरा दिन|कुछ नहीं|खोजें|और"),
    ("ar", "شهر|أسبوع|يوم|جدول|سنة|جديد|طوال اليوم|لا شيء مخطط|بحث|المزيد"),
    ("ja", "月|週|日|予定|年|新規|終日|予定なし|検索|件"),
    ("zh", "月|周|日|日程|年|新建|全天|没有安排|搜索|更多"),
    ("ko", "월|주|일|일정|연도|새 일정|하루 종일|일정 없음|검색|더"),
];
const CALM: u32 = 900;
const REGRET: u32 = 6000;
const LOOSE: u32 = 60;
const LONGEST: i64 = 800;

props! {
    Cal [
        "sunday", "monday", "saturday", "plain", "weekends", "years", "weeks", "fixed", "quick", "today", "clear", "many", "range", "week", "across", "best", "inside",
        "required", "optional", "disabled", "readonly", "loading", "each", "create", "movable", "remove", "filters", "search", "workdays", "nocard",
        "haptic", "sound", "glow", "neon", "aurora", "clay", "raised", "crystal",
    ] {
        label: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        value: String,
        today: String,
        now: String,
        min: String,
        max: String,
        month: String,
        name: String,
        lang: String,
        format: String,
        first: String,
        pick: String,
        most: Num,
        least: Num,
        shown: Num,
        presets: Pairs,
        off: Strs,
        only: Strs,
        why: Strs,
        marks: Strs,
        notes: Strs,
        heat: Strs,
        events: Events,
        groups: Pairs,
        view: String,
        views: Strs,
        hours: String,
        work: String,
        step: Num,
        tall: Num,
        rows: Num,
        words: Pairs,
        empty: String,
        remember: String,
        hotkey: String,
        icon: Visual,
        animate: String,
        loading: bool,
        change: Tell,
        turned: Tell,
        opened: Planned,
        added: Planned,
        moved: Planned,
        removed: Planned,
        saved: Saved,
        label_class: String,
        day_class: String,
        head_class: String,
        grid_class: String,
        preset_class: String,
        event_class: String,
    }
}

#[macro_export]
macro_rules! calendar {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __held = $b;
        $crate::__calendar_run!($p [$($a)*] move || $crate::kit::cal::Held::text(&__held.get()), move |__new: ::std::string::String| __held.set($crate::kit::cal::Held::of(&__new)))
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __own: State<::std::string::String> = state($p.value.clone().unwrap_or_default());
        $crate::__calendar_run!($p [$($a)*] move || __own.get(), move |__new| __own.set(__new))
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start calendar Cal; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start calendar Cal; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __calendar_run {
    ($p:ident [$($a:tt)*] $read:expr, $write:expr) => {{
        let __beat: State<u32> = state(0u32);
        let __ticks = $p.ticks();
        effect_with_cleanup(__ticks, move || {
            let __watch = __ticks.then(|| timer::every(60_000, move || __beat.set(__beat.get().wrapping_add(1))));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let _ = __beat.get();
        $p.clock(|| format::date_time(time::now(), ::core::option::Option::Some(format::Style::Short), ::core::option::Option::Some(format::Style::Short), ::core::option::Option::Some("sv-SE")));
        $crate::__today!($p);
        $crate::__tick_run!($crate::kit::cal::Kit, $crate::kit::Cal<Node>, $p, $read, $write, [$($a)*])
    }};
}

pub trait Held {
    fn text(&self) -> String;
    fn of(text: &str) -> Self;
}

impl Held for String {
    fn text(&self) -> String {
        self.clone()
    }

    fn of(text: &str) -> String {
        text.into()
    }
}

impl Held for Vec<String> {
    fn text(&self) -> String {
        self.join(",")
    }

    fn of(text: &str) -> Vec<String> {
        pieces(text).map(str::to_string).collect()
    }
}

fn pieces(text: &str) -> impl Iterator<Item = &str> {
    text.split(',').flat_map(|piece| piece.split("..")).map(str::trim).filter(|piece| !piece.is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    One,
    Many,
    Range,
    Week,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Day,
    Month,
    Quarter,
    Year,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Go(i32),
    Up,
    Month(i32),
    Year(i32),
    MonthKey(i32),
    YearKey(i32),
    Pick(Date),
    Key(Date),
    Press(Date),
    Over(Date),
    Leave,
    Release,
    Loose(u32),
    Calm(u32),
    Regret(u32),
    Today,
    Clear,
    Preset(usize),
    Focus,
    View(&'static str),
    See(String, i64, String),
    Veil,
    Arm,
    Zoom(Date, &'static str),
    More(Date),
    New(Date, bool),
    Edit,
    Remove,
    Nudge(i64),
    Close,
    CardKey,
    Field(usize),
    FieldKey,
    Group(String),
    Hue(Color),
    Save,
    EventKey(String, i64),
    Grab(String, (Date, i64), bool),
    Sweep(Date),
    Slide(Date),
    Shift,
    Undo,
    Find,
    Filter(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub event: CalEvent,
    pub fresh: bool,
    pub texts: [String; 5],
    pub wrong: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    See(String, i64),
    Day(Date),
    Form(Box<Form>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hold {
    Event(String, bool),
    Slot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Grab {
    pub what: Hold,
    pub page: (f64, f64),
    pub lifted: bool,
    pub from: (Date, i64),
    pub now: (Date, i64),
}

pub type Swap = (Option<CalEvent>, Option<CalEvent>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub at: Option<(i32, Vec<Date>)>,
    pub focus: Option<Date>,
    pub level: u8,
    pub way: &'static str,
    pub hover: Option<Date>,
    pub from: Option<Date>,
    pub press: Option<(Date, Vec<Date>)>,
    pub slip: bool,
    pub note: Option<String>,
    pub shakes: u32,
    pub shaken: Option<Date>,
    pub tick: u32,
    pub mark: u32,
    pub view: Option<&'static str>,
    pub own: Option<(Vec<CalEvent>, Vec<CalEvent>)>,
    pub card: Option<Card>,
    pub raw: bool,
    pub back: Option<String>,
    pub typed: String,
    pub hide: Vec<String>,
    pub grab: Option<Grab>,
    pub regret: Option<(String, Swap)>,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.tick = self.tick.wrapping_add(1);
        self.tick
    }
}

pub struct Kit {
    pub p: Cal<()>,
    uid: String,
    id: String,
    tongue: &'static Tongue,
    first: u32,
    today: Option<Date>,
    now: Option<i64>,
    rules: Rules,
    marks: Vec<Mark>,
    notes: Vec<(Date, String)>,
    heat: Vec<(Date, f64)>,
    reasons: Vec<(Date, String)>,
    kind: Kind,
    unit: Unit,
    events: Vec<CalEvent>,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Cal { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Cal<N> {
    fn bare(self) -> Cal<()> {
        bare!(self: label hint error good warn lock value today now min max month name lang format first pick most least shown presets off only why marks notes heat
            events groups view views hours work step tall rows words empty remember hotkey icon animate loading change turned opened added moved removed saved
            label_class day_class head_class grid_class preset_class event_class)
    }

    pub fn plans(&self) -> bool {
        self.events.is_some() || self.saved.is_some() || self.view.is_some() || self.views.is_some()
    }

    pub fn ticks(&self) -> bool {
        self.now.is_none() && self.plans()
    }

    pub fn clock(&mut self, read: impl FnOnce() -> String) {
        let set = |text: &Option<String>| text.as_deref().is_some_and(|text| !text.is_empty());
        if set(&self.today) && (self.now.is_some() || !self.plans()) {
            return;
        }
        let text = read();
        let Some((day, time)) = text.trim().split_once(' ').filter(|(day, _)| Date::parse(day).is_some()) else {
            return;
        };
        if !set(&self.today) {
            self.today = Some(day.into());
        }
        if self.now.is_none() && self.today.as_deref() == Some(day) {
            self.now = Some(time.into());
        }
    }
}

fn quarter(date: Date) -> u32 {
    (date.month - 1) / 3 + 1
}

impl Unit {
    pub fn start(self, date: Date) -> Date {
        match self {
            Unit::Day => date,
            Unit::Month => Date::month_start(date.month_index()),
            Unit::Quarter => Date::new(date.year, quarter(date) * 3 - 2, 1),
            Unit::Year => Date::new(date.year, 1, 1),
        }
    }

    pub fn step(self, date: Date, by: i32) -> Date {
        match self {
            Unit::Day => date.add_days(i64::from(by)),
            Unit::Month => date.add_months(by),
            Unit::Quarter => date.add_months(by * 3),
            Unit::Year => date.add_months(by * 12),
        }
    }

    pub fn write(self, date: Date) -> String {
        match self {
            Unit::Day => date.to_string(),
            Unit::Month => format!("{:04}-{:02}", date.year, date.month),
            Unit::Quarter => format!("{:04}-Q{}", date.year, quarter(date)),
            Unit::Year => format!("{:04}", date.year),
        }
    }

    pub fn read(self, text: &str, today: Option<Date>) -> Option<Date> {
        let text = text.trim();
        let part = match self {
            Unit::Day => None,
            Unit::Month => Date::parse_month(text).map(Date::month_start),
            Unit::Quarter => text.split_once("-Q").and_then(|(year, quarter)| Some(Date::new(year.parse().ok()?, quarter.parse::<u32>().ok().filter(|quarter| (1..=4).contains(quarter))? * 3 - 2, 1))),
            Unit::Year => text.parse().ok().filter(|year| (1000..=9999).contains(year)).map(|year| Date::new(year, 1, 1)),
        };
        part.or_else(|| Date::resolve(text, today).filter(|_| !text.is_empty()).map(|date| self.start(date)))
    }

    fn between(self, from: Date, to: Date) -> i64 {
        let months = i64::from(to.month_index() - from.month_index());
        match self {
            Unit::Day => to.days() - from.days(),
            Unit::Month => months,
            Unit::Quarter => months / 3,
            Unit::Year => months / 12,
        }
    }

    fn count(self, count: usize) -> String {
        match self {
            Unit::Day => plural(count, "day", "days"),
            Unit::Month => plural(count, "month", "months"),
            Unit::Quarter => plural(count, "quarter", "quarters"),
            Unit::Year => plural(count, "year", "years"),
        }
    }
}

fn price(text: &str) -> Option<f64> {
    let digits: String = text.chars().filter(|letter| letter.is_ascii_digit() || *letter == '.').collect();
    digits.parse().ok()
}

fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

impl Kit {
    pub fn new<N>(mut p: Cal<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let mut p = p.bare();
        let tongue = tongue(p.lang.as_deref());
        let today = p.today.as_deref().and_then(Date::parse);
        let first = match p.first.as_deref().map(str::to_lowercase).as_deref().and_then(|text| text.get(..3)) {
            Some("sun") => 6,
            Some("sat") => 5,
            Some("mon") => 0,
            _ if p.look.has("sunday") => 6,
            _ if p.look.has("saturday") => 5,
            _ if p.look.has("monday") => 0,
            _ => tongue.first,
        };
        let kind = match () {
            () if p.look.has("many") => Kind::Many,
            () if p.look.has("range") => Kind::Range,
            () if p.look.has("week") => Kind::Week,
            () => Kind::One,
        };
        let unit = match p.pick.as_deref() {
            Some("month") => Unit::Month,
            Some("quarter") => Unit::Quarter,
            Some("year") => Unit::Year,
            _ => Unit::Day,
        };
        let kit = Kit {
            uid: uid.into(),
            id: p.look.id_with("calendar", uid),
            tongue,
            first,
            today,
            now: p.now.as_deref().and_then(|text| Time::read(text.rsplit(' ').next().unwrap_or(text))).map(|time| i64::from(time.hour * 60 + time.minute)),
            rules: Rules::new(today, p.min.as_deref(), p.max.as_deref(), p.off.as_ref(), p.only.as_ref()),
            marks: marks(p.marks.as_ref(), today),
            notes: notes(p.notes.as_ref(), today),
            heat: notes(p.heat.as_ref(), today).into_iter().filter_map(|(date, text)| Some((date, price(&text)?))).collect(),
            reasons: notes(p.why.as_ref(), today),
            kind,
            unit,
            events: p.events.take().unwrap_or_default().named(),
            p,
        };
        (kit, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn plans(&self) -> bool {
        self.p.plans() || !self.events.is_empty()
    }

    fn busy(&self) -> bool {
        self.has("loading") || self.p.loading == Some(true)
    }

    fn frozen(&self) -> bool {
        self.has("disabled") || self.has("readonly") || self.p.lock.is_some()
    }

    fn panes(&self) -> i32 {
        if self.plans() || self.unit != Unit::Day { 1 } else { whole(self.p.shown).unwrap_or(1).clamp(1, 12) as i32 }
    }

    fn base(&self) -> u8 {
        match self.unit {
            Unit::Day => 0,
            Unit::Month | Unit::Quarter => 1,
            Unit::Year => 2,
        }
    }

    fn level(&self, mood: &Mood) -> u8 {
        mood.level.max(self.base())
    }

    fn term(&self, word: &str) -> String {
        let own = self.p.words.as_ref().and_then(|words| words.iter().find(|(name, _)| name.eq_ignore_ascii_case(word)).map(|(_, text)| text.clone()));
        let place = TERMS[0].1.split('|').position(|name| name.eq_ignore_ascii_case(word));
        let known = || TERMS.iter().find(|(code, _)| *code == self.tongue.code).and_then(|(_, list)| list.split('|').nth(place?));
        own.or_else(|| known().map(str::to_string)).unwrap_or_else(|| word.to_string())
    }

    pub fn picked(&self, value: &str) -> Vec<Date> {
        let mut out: Vec<Date> = pieces(value).filter_map(|text| self.unit.read(text, self.today)).collect();
        match self.kind {
            Kind::One => out.truncate(1),
            Kind::Many => {
                out.sort_unstable();
                out.dedup();
            }
            Kind::Range | Kind::Week => {
                if self.kind == Kind::Week && !out.is_empty() {
                    let from = self.week_of(out[0]);
                    out = vec![from, from.add_days(6)];
                }
                out.truncate(2);
                if out.len() == 1 {
                    out.push(out[0]);
                }
                out.sort_unstable();
            }
        }
        out
    }

    fn write(&self, picked: &[Date]) -> String {
        let with = if matches!(self.kind, Kind::Range | Kind::Week) { ".." } else { "," };
        picked.iter().map(|&date| self.unit.write(date)).collect::<Vec<_>>().join(with)
    }

    fn week_of(&self, date: Date) -> Date {
        date.add_days(-i64::from((date.weekday() + 7 - self.first) % 7))
    }

    fn day_text(&self, date: Date) -> String {
        match (self.unit, &self.p.format) {
            (Unit::Day, Some(format)) => self.tongue.write(date, format),
            (Unit::Day, None) => self.tongue.write(date, self.tongue.nice),
            (Unit::Month, _) => self.tongue.title(date.month_index()),
            (Unit::Quarter, _) => format!("Q{} {}", quarter(date), date.year),
            (Unit::Year, _) => date.year.to_string(),
        }
    }

    fn span_text(&self, from: Date, to: Date) -> String {
        if from == to { self.day_text(from) } else { format!("{} – {}", self.day_text(from), self.day_text(to)) }
    }

    pub fn summary(&self, picked: &[Date]) -> String {
        match (self.kind, picked) {
            (_, []) => String::new(),
            (Kind::Many, [_, _, ..]) => self.unit.count(picked.len()),
            (Kind::Range | Kind::Week, [from, to]) => {
                let count = self.unit.between(*from, *to) as usize + 1;
                format!("{} · {}", self.span_text(*from, *to), self.unit.count(count))
            }
            (_, [one, ..]) => self.day_text(*one),
        }
    }

    pub fn closed(&self, date: Date) -> Option<String> {
        let open = match self.unit {
            Unit::Day => {
                let why = self.rules.why(date)?;
                return Some(self.reasons.iter().find(|(day, _)| *day == date).map_or_else(|| why.text(self.tongue), |(_, text)| text.clone()));
            }
            Unit::Month => self.rules.month_open(date.month_index()),
            Unit::Quarter => (0..3).any(|step| self.rules.month_open(date.month_index() + step)),
            Unit::Year => self.rules.year_open(date.year),
        };
        (!open).then(|| "That is not available".into())
    }

    pub fn fits(&self, from: Date, to: Date) -> Result<(), String> {
        let count = self.unit.between(from, to) + 1;
        if let Some(least) = whole(self.p.least).filter(|least| count < *least as i64) {
            return Err(format!("Pick at least {}", self.unit.count(least)));
        }
        if let Some(most) = whole(self.p.most).filter(|most| count > *most as i64) {
            return Err(format!("Pick at most {}", self.unit.count(most)));
        }
        if !self.has("across") && count <= LONGEST {
            let shut = (0..count as i32).map(|step| self.unit.step(from, step)).find(|date| self.closed(*date).is_some());
            if let Some(date) = shut {
                return Err(format!("{} is not available", self.day_text(date)));
            }
        }
        Ok(())
    }

    fn begin(&self, picked: &[Date]) -> i32 {
        let named = self.p.month.as_deref().and_then(Date::parse_month);
        let first = picked.first().or(self.today.as_ref()).copied().map(|date| self.rules.clamp(date));
        named.or_else(|| first.map(Date::month_index)).or_else(|| self.rules.min.or(self.rules.max).map(Date::month_index)).unwrap_or(2026 * 12)
    }

    pub fn month(&self, mood: &Mood, picked: &[Date]) -> i32 {
        match &mood.at {
            Some((at, seen)) if seen == picked => *at,
            Some((at, _)) => picked.first().map_or(*at, |date| date.month_index()),
            None => self.begin(picked),
        }
    }

    pub fn anchor(&self, mood: &Mood, picked: &[Date]) -> Date {
        let shown = self.month(mood, picked);
        let inside = |date: &Date| date.month_index() == shown;
        mood.focus.filter(inside).or(picked.first().copied().filter(inside)).or(self.today.filter(inside)).unwrap_or_else(|| Date::month_start(shown))
    }

    fn focus_day(&self, mood: &Mood, picked: &[Date]) -> Date {
        let from = self.month(mood, picked);
        let inside = |date: &Date| (from..from + self.panes()).contains(&date.month_index());
        mood.focus.filter(inside).or(picked.iter().copied().find(inside)).or(self.today.filter(inside)).unwrap_or_else(|| Date::month_start(from))
    }

    fn goto(&self, mood: &mut Mood, picked: &[Date], month: i32) {
        let was = self.month(mood, picked);
        if month != was {
            mood.way = if month > was { "next" } else { "prev" };
        }
        mood.at = Some((month, picked.to_vec()));
    }

    fn show(&self, mood: &mut Mood, picked: &[Date], date: Date) {
        let from = self.month(mood, picked);
        let last = from + self.panes() - 1;
        let to = date.month_index();
        let next = if to < from { to } else if to > last { to - self.panes() + 1 } else { from };
        self.goto(mood, picked, next);
        mood.focus = Some(date);
    }

    fn refuse(&self, mind: &mut Mind, date: Option<Date>, why: String, deeds: &mut Deeds<String>) {
        mind.live = true;
        mind.said.clone_from(&why);
        mind.cal.shakes += 1;
        mind.cal.shaken = date;
        mind.cal.note = Some(why);
        let mark = mind.cal.next();
        deeds.later.push((CALM, Act::Cal(Deed::Calm(mark))));
        deeds.tone = Some(220.0);
    }

    fn commit(&self, mind: &mut Mind, picked: &[Date], next: Vec<Date>, deeds: &mut Deeds<String>) {
        mind.cal.note = None;
        mind.cal.from = None;
        mind.live = true;
        if next == picked {
            return;
        }
        mind.said = match (self.kind, next.len() > picked.len()) {
            (_, false) if next.is_empty() => "Cleared".into(),
            (Kind::Many, more) => format!("{}, {}", if more { "Added" } else { "Removed" }, self.unit.count(next.len())),
            _ => format!("Picked {}", self.summary(&next)),
        };
        let month = self.month(&mind.cal, picked);
        mind.cal.at = Some((month, next.clone()));
        let text = self.write(&next);
        if let Some(change) = &self.p.change {
            let (change, text) = (Rc::clone(change), text.clone());
            deeds.call(move || change(text));
        }
        deeds.tone = Some(if next.len() < picked.len() { 440.0 } else { 660.0 });
        deeds.value = Some(text);
    }

    fn pick(&self, mind: &mut Mind, picked: &[Date], date: Date, deeds: &mut Deeds<String>) {
        if let Some(why) = self.closed(date) {
            mind.cal.focus = Some(date);
            return self.refuse(mind, Some(date), why, deeds);
        }
        if self.unit == Unit::Day {
            self.show(&mut mind.cal, picked, date);
        }
        match self.kind {
            Kind::One => self.commit(mind, picked, vec![date], deeds),
            Kind::Week => {
                let from = self.week_of(date);
                self.commit(mind, picked, vec![from, from.add_days(6)], deeds);
            }
            Kind::Many => {
                let mut next = picked.to_vec();
                match next.iter().position(|have| *have == date) {
                    Some(at) => {
                        next.remove(at);
                    }
                    None => next.push(date),
                }
                if let Some(most) = whole(self.p.most).filter(|most| next.len() > *most) {
                    return self.refuse(mind, Some(date), format!("Pick up to {}", self.unit.count(most)), deeds);
                }
                next.sort_unstable();
                self.commit(mind, picked, next, deeds);
            }
            Kind::Range => match mind.cal.from {
                None => {
                    mind.live = true;
                    mind.cal.from = Some(date);
                    mind.cal.hover = Some(date);
                    mind.cal.note = None;
                    mind.said = format!("From {}. Now pick the end", self.day_text(date));
                    deeds.tone = Some(560.0);
                }
                Some(from) => self.finish(mind, picked, from, date, deeds),
            },
        }
    }

    fn finish(&self, mind: &mut Mind, picked: &[Date], from: Date, to: Date, deeds: &mut Deeds<String>) {
        let (low, high) = if from <= to { (from, to) } else { (to, from) };
        match self.fits(low, high) {
            Ok(()) => {
                self.commit(mind, picked, vec![low, high], deeds);
                mind.cal.hover = None;
            }
            Err(why) => {
                let short = whole(self.p.least).is_some_and(|least| self.unit.between(low, high) + 1 < least as i64);
                mind.cal.from = Some(if short || self.closed(to).is_some() { from } else { to });
                mind.cal.hover = mind.cal.from;
                self.refuse(mind, Some(to), why, deeds);
            }
        }
    }

    fn paint(&self, mind: &mut Mind, picked: &[Date], date: Date, deeds: &mut Deeds<String>) {
        let Some((start, base)) = mind.cal.press.clone() else {
            return;
        };
        if date == start && !mind.cal.slip {
            return;
        }
        mind.cal.slip = true;
        if self.kind == Kind::Range {
            mind.cal.from = Some(start);
            return;
        }
        let (low, high) = if start <= date { (start, date) } else { (date, start) };
        let adding = !base.contains(&start);
        let mut next = base;
        let count = self.unit.between(low, high).min(LONGEST) as i32;
        let steps: Vec<Date> = (0..=count).map(|step| if start <= date { self.unit.step(start, step) } else { self.unit.step(start, -step) }).collect();
        let most = whole(self.p.most).unwrap_or(usize::MAX);
        for day in steps {
            if !adding {
                next.retain(|have| *have != day);
            } else if self.closed(day).is_none() && !next.contains(&day) && next.len() < most {
                next.push(day);
            }
        }
        next.sort_unstable();
        self.commit(mind, picked, next, deeds);
    }

    fn move_to(&self, mind: &mut Mind, picked: &[Date], date: Date, deeds: &mut Deeds<String>) {
        let date = self.rules.clamp(date);
        mind.live = true;
        self.show(&mut mind.cal, picked, date);
        if mind.cal.from.is_some() {
            mind.cal.hover = Some(date);
        }
        deeds.focus = Some(day_id(&self.id, date));
    }

    fn presets(&self) -> Vec<(String, Vec<Date>)> {
        let ranges = self.kind == Kind::Range;
        let resolved = |text: &str| {
            let dates = match text.split_once("..").or_else(|| text.split_once(',')) {
                Some((from, to)) if ranges => vec![Date::resolve(from, self.today)?, Date::resolve(to, self.today)?],
                _ => pieces(text).map(|piece| Date::resolve(piece, self.today)).collect::<Option<Vec<_>>>()?,
            };
            (!dates.is_empty()).then(|| self.picked(&dates.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")))
        };
        match &self.p.presets {
            Some(presets) if !presets.is_empty() => presets.iter().filter_map(|(name, when)| Some((name.clone(), resolved(when)?))).collect(),
            _ if !self.has("quick") => Vec::new(),
            _ if ranges => self.today.map(quick_ranges).unwrap_or_default().into_iter().map(|(name, from, to)| (name, vec![from, to])).collect(),
            _ => quick_days().iter().filter_map(|(name, when)| Some((name.to_string(), resolved(when)?))).collect(),
        }
    }

    fn preset_open(&self, dates: &[Date]) -> bool {
        match (self.kind, dates) {
            (Kind::Range, [from, to]) => self.fits(*from, *to).is_ok(),
            (Kind::Week, _) => true,
            _ => dates.iter().all(|date| self.closed(*date).is_none()),
        }
    }

    fn act_on(&self, mind: &mut Mind, picked: &[Date], deed: &Deed, press: &Press, deeds: &mut Deeds<String>) {
        match deed {
            Deed::Go(by) => {
                mind.live = true;
                mind.cal.press = None;
                if self.plans() && self.level(&mind.cal) == 0 {
                    self.turn(mind, picked, *by);
                } else {
                    let month = self.month(&mind.cal, picked) + by;
                    self.goto(&mut mind.cal, picked, month);
                }
            }
            Deed::Up => {
                mind.live = true;
                let level = self.level(&mind.cal);
                mind.cal.level = if level < 2 { level + 1 } else { 0 };
            }
            Deed::Month(at) => {
                mind.cal.level = 0;
                self.goto(&mut mind.cal, picked, *at);
                mind.cal.way = "in";
                mind.cal.focus = Some(self.rules.clamp(Date::month_start(*at)));
                deeds.focus = (!self.plans()).then(|| day_id(&self.id, self.focus_day(&mind.cal, picked)));
            }
            Deed::Year(year) => {
                let month = year * 12 + self.month(&mind.cal, picked).rem_euclid(12);
                self.goto(&mut mind.cal, picked, month);
                mind.cal.level = 1;
                deeds.focus = Some(format!("{}-m{}", self.id, if self.unit == Unit::Quarter { month.div_euclid(3) } else { month }));
            }
            Deed::MonthKey(at) | Deed::YearKey(at) => self.board_key(mind, picked, *at, matches!(deed, Deed::YearKey(_)), press, deeds),
            Deed::Pick(date) => {
                if !std::mem::take(&mut mind.cal.slip) {
                    self.pick(mind, picked, *date, deeds);
                }
            }
            Deed::Key(date) => match press.key.as_str() {
                "Escape" => {
                    mind.cal.from = None;
                    mind.cal.hover = None;
                    mind.cal.note = None;
                }
                key => {
                    if let Some(to) = walk(*date, key, press.shift, self.first, self.tongue.rtl()) {
                        self.move_to(mind, picked, to, deeds);
                    }
                }
            },
            Deed::Press(date) => {
                if press.button == 0 {
                    mind.cal.slip = false;
                    mind.cal.press = Some((*date, picked.to_vec()));
                }
            }
            Deed::Over(date) => {
                if mind.cal.grab.is_some() {
                    return self.drag(mind, *date, None, press);
                }
                if press.buttons & 1 == 0 {
                    mind.cal.press = None;
                }
                if mind.cal.press.is_some() {
                    self.paint(mind, picked, *date, deeds);
                }
                if self.kind == Kind::Range && mind.cal.from.is_some() {
                    mind.cal.hover = Some(*date);
                }
            }
            Deed::Leave => {
                if mind.cal.press.is_none() {
                    mind.cal.hover = mind.cal.from;
                }
            }
            Deed::Release => {
                if mind.cal.grab.is_some() {
                    self.drop_event(mind, deeds);
                }
                let press = mind.cal.press.take();
                if mind.cal.slip {
                    if let (Kind::Range, Some(_), Some(from), Some(to)) = (self.kind, press, mind.cal.from, mind.cal.hover) {
                        self.finish(mind, picked, from, to, deeds);
                    }
                    let mark = mind.cal.next();
                    deeds.later.push((LOOSE, Act::Cal(Deed::Loose(mark))));
                }
            }
            Deed::Loose(_) => mind.cal.slip = false,
            Deed::Calm(mark) => {
                if *mark == mind.cal.tick {
                    mind.cal.shaken = None;
                }
            }
            Deed::Regret(mark) => {
                if *mark == mind.cal.mark {
                    mind.cal.regret = None;
                }
            }
            Deed::Today => {
                if let Some(today) = self.today {
                    mind.live = true;
                    mind.cal.level = 0;
                    let was = self.anchor(&mind.cal, picked);
                    self.show(&mut mind.cal, picked, self.rules.clamp(today));
                    if self.plans() {
                        mind.cal.way = match today.cmp(&was) {
                            std::cmp::Ordering::Greater => "next",
                            std::cmp::Ordering::Less => "prev",
                            std::cmp::Ordering::Equal => mind.cal.way,
                        };
                    } else if self.kind == Kind::One && !self.frozen() {
                        self.pick(mind, picked, self.unit.start(today), deeds);
                    }
                }
            }
            Deed::Clear => {
                mind.cal.hover = None;
                self.commit(mind, picked, Vec::new(), deeds);
            }
            Deed::Preset(at) => {
                if let Some((_, dates)) = self.presets().into_iter().nth(*at).filter(|(_, dates)| self.preset_open(dates)) {
                    if let Some(first) = dates.first() {
                        mind.cal.level = 0;
                        self.show(&mut mind.cal, picked, *first);
                    }
                    self.commit(mind, picked, dates, deeds);
                }
            }
            Deed::Focus => deeds.focus = Some(day_id(&self.id, self.focus_day(&mind.cal, picked))),
            _ => self.plan_act(mind, picked, deed, press, deeds),
        }
    }

    fn board_key(&self, mind: &mut Mind, picked: &[Date], at: i32, years: bool, press: &Press, deeds: &mut Deeds<String>) {
        if press.key == "Escape" && mind.cal.level > 0 {
            mind.cal.level = 0;
            deeds.focus = Some(day_id(&self.id, self.focus_day(&mind.cal, picked)));
            return;
        }
        let across = if self.tongue.rtl() { -1 } else { 1 };
        let wide = if self.unit == Unit::Quarter && !years { 2 } else { 3 };
        let page = if self.unit == Unit::Quarter && !years { 4 } else { 12 };
        let by = match press.key.as_str() {
            "ArrowLeft" => -across,
            "ArrowRight" => across,
            "ArrowUp" => -wide,
            "ArrowDown" => wide,
            "PageUp" => -page,
            "PageDown" => page,
            "Home" => -at.rem_euclid(page),
            "End" => page - 1 - at.rem_euclid(page),
            _ => return,
        };
        let to = at + by;
        let month = match (years, self.unit) {
            (true, _) => to * 12 + self.month(&mind.cal, picked).rem_euclid(12),
            (false, Unit::Quarter) => to * 3,
            _ => to,
        };
        let open = match (years, self.unit) {
            (true, _) => self.rules.year_open(to),
            (false, Unit::Quarter) => self.closed(Date::month_start(month)).is_none(),
            _ => self.rules.month_open(month),
        };
        if open {
            mind.live = true;
            self.goto(&mut mind.cal, picked, month);
            deeds.focus = Some(format!("{}-{}{to}", self.id, if years { "y" } else { "m" }));
        }
    }

    fn cell(&self, mood: &Mood, picked: &[Date], date: Date) -> Cell {
        let marks: Vec<&Mark> = self.marks.iter().filter(|mark| (mark.from..=mark.to).contains(&date)).collect();
        let mut said: Vec<String> = marks.iter().filter(|mark| !mark.text.is_empty()).map(|mark| mark.text.clone()).collect();
        if let Some(level) = self.level_of(date) {
            said.push(format!("Level {level} of 5"));
        }
        let mut cell = Cell {
            why: self.closed(date),
            dots: marks.iter().map(|mark| mark.hue).collect(),
            note: self.notes.iter().find(|(day, _)| *day == date).map(|(_, text)| text.clone()),
            said: said.join(", "),
            ..Cell::default()
        };
        let band = |from: Date, to: Date| match () {
            () if date < from || date > to => "",
            () if from == to => "one",
            () if date == from => "from",
            () if date == to => "to",
            () => "mid",
        };
        match self.kind {
            Kind::One | Kind::Many => cell.on = picked.contains(&date),
            Kind::Week => {
                if let [from, to] = picked {
                    cell.band = band(*from, *to);
                    cell.on = !cell.band.is_empty();
                }
            }
            Kind::Range => {
                if let Some(from) = mood.from {
                    let to = mood.hover.unwrap_or(from);
                    let (low, high) = if from <= to { (from, to) } else { (to, from) };
                    let good = self.fits(low, high).is_ok();
                    cell.on = date == from;
                    if good || low == high {
                        cell.band = band(low, high);
                        cell.ghost = date != from && !cell.band.is_empty();
                    }
                } else if let [from, to] = picked {
                    cell.band = band(*from, *to);
                    cell.on = date == *from || date == *to;
                }
            }
        }
        cell
    }

    pub fn level_of(&self, date: Date) -> Option<u8> {
        let top = self.heat.iter().map(|(_, count)| *count).fold(0.0, f64::max);
        let (_, count) = self.heat.iter().find(|(day, _)| *day == date).filter(|(_, count)| *count > 0.0)?;
        Some(((count / top * 5.0).ceil() as u8).clamp(1, 5))
    }

    fn dress<N>(&self, mood: &Mood, date: Date, mut face: Part<N>, said: Option<String>) -> Part<N> {
        face.attrs.retain(|(name, _)| *name != "title");
        let best = || self.notes.iter().filter_map(|(day, text)| price(text).filter(|_| self.rules.open(*day))).fold(f64::MAX, f64::min);
        let cheap = self.has("best") && self.notes.iter().any(|(day, text)| *day == date && price(text) == Some(best()));
        face.put("data-heat", self.level_of(date).map(|level| level.to_string()))
            .when(cheap, "data-best", "true")
            .when(mood.shaken == Some(date), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" })
            .all(said.map(|text| part("span", "ot-cal-tip").set("aria-hidden", "true").say(text)))
    }

    fn head_bar<N>(&self, mood: &Mood, month: i32, title: String, unit: &str) -> Part<N> {
        let (level, base) = (self.level(mood), self.base());
        let go = |by: i32| {
            let open = match level {
                2 => self.rules.year_open((month + by).div_euclid(12)) || self.rules.year_open((month + by).div_euclid(12).div_euclid(12) * 12 + if by < 0 { 11 } else { 0 }),
                1 => self.rules.year_open((month + by).div_euclid(12)),
                _ => self.rules.month_open(month + by + if by > 0 { self.panes() - 1 } else { 0 }),
            };
            open.then_some(Act::Cal(Deed::Go(by)))
        };
        let step = [1, 12, 144][usize::from(level)];
        let shown = match level {
            2 => {
                let year = month.div_euclid(144) * 12;
                format!("{year} – {}", year + 11)
            }
            1 => month.div_euclid(12).to_string(),
            _ => title,
        };
        bar(Bar {
            title: shown,
            level: level - base,
            back: go(-step),
            next: go(step),
            far_back: go(-12),
            far_next: go(12),
            up: (base < 2).then_some(Act::Cal(Deed::Up)),
            years: self.has("years") && level == 0,
            unit: match level {
                2 => "years",
                1 => "year",
                _ => unit,
            },
            head_class: self.p.head_class.as_deref(),
        })
    }

    fn boards<N>(&self, mood: &Mood, picked: &[Date], month: i32) -> Part<N> {
        let on = picked.first().copied().filter(|_| self.kind != Kind::Range || mood.from.is_none());
        let (level, unit) = (self.level(mood), self.unit);
        let key = |years: bool| move |at: i32| Act::Cal(if years { Deed::YearKey(at) } else { Deed::MonthKey(at) });
        if level == self.base() && level > 0 {
            return self.unit_board(mood, picked, month);
        }
        if level == 2 {
            return board("Pick a year", "", month::years(&self.id, month, on, &self.rules, |year| Act::Cal(Deed::Year(year)), key(true)));
        }
        let on = on.filter(|_| unit == Unit::Day);
        board("Pick a month", "", month::months(&self.id, month, on, &self.rules, self.tongue, |at| Act::Cal(Deed::Month(at)), key(false)))
    }

    fn unit_board<N>(&self, mood: &Mood, picked: &[Date], month: i32) -> Part<N> {
        let year = month.div_euclid(12);
        let (starts, wide): (Vec<Date>, &str) = match self.unit {
            Unit::Year => ((0..12).map(|step| Date::new(year - year.rem_euclid(12) + step, 1, 1)).collect(), "3"),
            Unit::Quarter => ((0..4).map(|step| Date::new(year, step * 3 + 1, 1)).collect(), "2"),
            _ => ((1..=12).map(|month| Date::new(year, month, 1)).collect(), "3"),
        };
        let one = |date: Date| {
            let cell = self.cell(mood, picked, date);
            let short = |month: u32| self.tongue.short_month(month).trim_end_matches('.').to_string();
            let (text, id, key) = match self.unit {
                Unit::Year => (date.year.to_string(), format!("{}-y{}", self.id, date.year), Deed::YearKey(date.year)),
                Unit::Quarter => {
                    let at = date.month_index() / 3;
                    (format!("Q{}", quarter(date)), format!("{}-m{at}", self.id), Deed::MonthKey(at))
                }
                _ => (sentence(&short(date.month)), format!("{}-m{}", self.id, date.month_index()), Deed::MonthKey(date.month_index())),
            };
            let now = self.today.is_some_and(|today| self.unit.start(today) == date);
            let focus = self.unit.start(Date::month_start(month)) == date;
            let made = button("ot-mo-pick", Act::Cal(Deed::Pick(date))).set("id", id).set("aria-label", self.day_text(date)).set("aria-pressed", (cell.on || cell.band == "mid").to_string())
                .set("tabindex", if focus { "0" } else { "-1" }).when(cell.on, "data-on", "true").when(now, "data-now", "true")
                .when(!cell.on && !cell.band.is_empty(), "data-mid", "true").when(cell.why.is_some() || self.frozen(), "disabled", "")
                .on("keydown", Act::Cal(key)).on("pointerover", Act::Cal(Deed::Over(date))).add(part("span", "").say(text));
            if self.unit == Unit::Quarter {
                return made.add(part("span", "ot-mo-note").say(format!("{} – {}", sentence(&short(date.month)), sentence(&short(date.month + 2)))));
            }
            made
        };
        let label = match self.unit {
            Unit::Year => "Pick a year",
            Unit::Quarter => "Pick a quarter",
            _ => "Pick a month",
        };
        let key = if self.unit == Unit::Year { year.div_euclid(12) } else { year };
        part("div", "ot-mo-board").key(format!("u{key}")).set("role", "group").set("aria-label", label).set("data-wide", wide).put("data-way", (!mood.way.is_empty()).then(|| mood.way.into())).all(starts.into_iter().map(one))
    }

    fn pane<N>(&self, mood: &Mood, picked: &[Date], month: i32, focus: Date) -> Part<N> {
        let many = self.panes() > 1;
        let s = Sheet {
            id: &self.id,
            month,
            tongue: self.tongue,
            first: self.first,
            today: self.today,
            focus,
            weeks: self.has("weeks"),
            fixed: self.has("fixed") || many,
            outside: !many && !self.has("inside"),
            weekends: self.has("weekends"),
            many: self.kind != Kind::One,
            way: mood.way,
            day_class: self.p.day_class.as_deref(),
            grid_class: self.p.grid_class.as_deref(),
        };
        let acts = |date: Date| {
            let mut all = vec![("click", Act::Cal(Deed::Pick(date))), ("keydown", Act::Cal(Deed::Key(date)))];
            if matches!(self.kind, Kind::Many | Kind::Range) && !self.frozen() {
                all.push(("pointerdown", Act::Cal(Deed::Press(date))));
                all.push(("pointerover", Act::Cal(Deed::Over(date))));
            }
            all
        };
        let grid = sheet(&s, |date| self.cell(mood, picked, date), acts, |date, face| {
            let cell = self.cell(mood, picked, date);
            let tip = cell.why.or_else(|| (!cell.said.is_empty() && self.level_of(date).is_none()).then_some(cell.said));
            self.dress(mood, date, face, tip)
        });
        part("div", "ot-cal-pane").key(format!("p{month}")).all(many.then(|| part("div", "ot-cal-cap").set("aria-hidden", "true").say(self.tongue.title(month)))).add(grid)
    }

    fn picker<N>(&self, mood: &Mood, picked: &[Date]) -> Vec<Part<N>> {
        let month = self.month(mood, picked);
        let last = month + self.panes() - 1;
        let title = if last == month {
            self.tongue.title(month)
        } else {
            let (from, to) = (Date::month_start(month), Date::month_start(last));
            let short = |date: Date| sentence(self.tongue.short_month(date.month).trim_end_matches('.'));
            if from.year == to.year { format!("{} – {} {}", short(from), short(to), to.year) } else { format!("{} {} – {} {}", short(from), from.year, short(to), to.year) }
        };
        let head = self.head_bar(mood, month, title, "month");
        let body = if self.level(mood) > 0 {
            part("div", "ot-cal-body").key("board").add(self.boards(mood, picked, month))
        } else {
            let focus = self.focus_day(mood, picked);
            part("div", "ot-cal-body ot-cal-panes").key("days").on("pointerleave", Act::Cal(Deed::Leave)).all((month..=last).map(|month| self.pane(mood, picked, month, focus)))
        };
        let mut out = vec![head, body];
        out.extend(self.foot(mood, picked));
        out
    }

    fn foot<N>(&self, mood: &Mood, picked: &[Date]) -> Option<Part<N>> {
        let (today, clear) = (self.has("today"), self.has("clear"));
        if !today && !clear && (self.kind == Kind::One || self.p.most.is_none() && self.p.least.is_none() && !matches!(self.kind, Kind::Range | Kind::Many)) {
            return None;
        }
        let text = match (mood.from, whole(self.p.most)) {
            (Some(from), _) => format!("{} – …", self.day_text(from)),
            (None, Some(most)) if self.kind == Kind::Many => format!("{} of {}", picked.len(), self.unit.count(most)),
            (None, _) if picked.is_empty() => match self.kind {
                Kind::Range => "Pick the first day".into(),
                Kind::Many => "Pick any days".into(),
                _ => "Nothing picked".into(),
            },
            _ => self.summary(picked),
        };
        let off = self.frozen();
        Some(part("div", "ot-wh-foot").key("foot").add(part("span", "ot-cal-sum").say(text)).add(part("span", "ot-cal-ends")
            .all((clear && !off).then(|| button("ot-wh-word", Act::Cal(Deed::Clear)).when(picked.is_empty() && mood.from.is_none(), "disabled", "").say(self.tongue.word(Word::Clear))))
            .all(today.then(|| button("ot-wh-word", Act::Cal(Deed::Today)).set("data-go", "true").say(self.tongue.word(Word::Today))))))
    }

    fn side<N>(&self, picked: &[Date]) -> Option<Part<N>> {
        let presets = self.presets();
        (!presets.is_empty()).then(|| {
            part("div", "ot-cal-side").key("side").set("role", "group").set("aria-label", "Quick picks").all(presets.into_iter().enumerate().map(|(at, (name, dates))| {
                button(&crate::tw("ot-cal-preset", self.p.preset_class.as_deref()), Act::Cal(Deed::Preset(at))).set("aria-pressed", (dates == picked).to_string())
                    .when(self.frozen() || !self.preset_open(&dates), "disabled", "").say(name)
            }))
        })
    }

    fn said(&self, mood: &Mood) -> Option<(&'static str, String)> {
        if let Some(note) = &mood.note {
            return Some(("bad", note.clone()));
        }
        [("bad", &self.p.error), ("good", &self.p.good), ("warn", &self.p.warn), ("lock", &self.p.lock), ("hint", &self.p.hint)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)))
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Cal(deed) = act else {
            return deeds;
        };
        let picked = self.picked(value);
        let edits = matches!(deed, Deed::Pick(_) | Deed::Press(_) | Deed::Clear | Deed::Preset(_) | Deed::New(..) | Deed::Edit | Deed::Remove | Deed::Nudge(_) | Deed::Save | Deed::Grab(..) | Deed::Sweep(_));
        if self.has("disabled") || (edits && self.frozen()) {
            return deeds;
        }
        let before = self.plans().then(|| self.period(&mind.cal, &picked));
        self.act_on(mind, &picked, deed, press, &mut deeds);
        if let (Some(before), Some(turned)) = (before, &self.p.turned) {
            let picked = deeds.value.as_deref().map_or(picked, |value| self.picked(value));
            let now = self.period(&mind.cal, &picked);
            if now != before {
                let turned = Rc::clone(turned);
                deeds.call(move || turned(format!("{}..{}", now.0, now.1)));
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.cal);
        let motion = p.animate.as_deref().filter(|name| MOTIONS.contains(name));
        let picked = self.picked(value);
        let mut look = p.look.clone();
        let own_class = look.class.take();
        let face = Face { look: &look, mark: None, motion, own: None, off: None, box_class: None, radio: false };
        let plans = self.plans();
        let said = self.said(mood);
        let panes = self.panes().to_string();
        let mut root = face.root(&self.uid, "ot-wh ot-cal", mind)
            .set("id", self.id.clone())
            .set("role", "group")
            .set("aria-label", p.label.clone().unwrap_or_else(|| "Calendar".into()))
            .when(self.tongue.rtl(), "dir", "rtl")
            .when(look.variant == Some(Variant::Solid), "data-paint", "solid")
            .when(self.panes() > 1, "data-shown", &panes)
            .when(plans, "data-plan", "true")
            .when(self.has("plain"), "data-plain", "true")
            .when(self.has("disabled"), "data-off", "true")
            .when(self.busy(), "aria-busy", "true")
            .when(self.kind == Kind::Week, "data-week", "true")
            .when(mood.grab.as_ref().is_some_and(|grab| grab.lifted), "data-hold", "true")
            .when(mood.shakes > 0 && mood.note.is_some(), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" })
            .on("pointerup", Act::Cal(Deed::Release)).on("pointercancel", Act::Cal(Deed::Release));
        root.main = true;
        if mood.grab.is_some() {
            root = root.on("pointermove", Act::Cal(Deed::Shift));
        }
        if p.label.is_some() || self.has("optional") {
            let label = part("span", crate::tw("ot-wh-label", p.label_class.as_deref())).all(p.icon.clone().map(|icon| sign("ot-wh-icon", icon))).say(p.label.clone().unwrap_or_default())
                .all(self.has("required").then(|| part("span", "ot-wh-star").set("aria-hidden", "true").say("*")));
            root = root.add(part("div", "ot-wh-top").add(label).all(self.has("optional").then(|| part("span", "ot-wh-soft").say("Optional"))));
        }
        let side = self.side(&picked);
        let mut frame = part("div", crate::tw("ot-cal-card", own_class.as_deref())).key("card").when(side.is_some(), "data-side", "true").when(mood.card.is_some(), "inert", "");
        frame = if plans { frame.all(self.planner(mood, &picked)) } else { frame.all(side).add(part("div", "ot-cal-main").all(self.picker(mood, &picked))) };
        if self.busy() && !plans {
            frame = frame.add(part("span", "ot-cal-wait").key("wait").add(spinner()));
        }
        root = root.add(frame).all(self.card(mood, &picked));
        if let Some(name) = &p.name {
            let hidden = |text: String| part("input", "").set("type", "hidden").set("name", name.clone()).set("value", text);
            root = if self.has("each") { root.all(picked.iter().map(|&date| hidden(self.unit.write(date)).key(format!("v {date}")))) } else { root.add(hidden(self.write(&picked)).key("v")) };
        }
        if self.has("required") {
            root = root.add(part("input", "ot-cal-must").set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true").set("value", if picked.is_empty() { "" } else { "yes" }));
        }
        root = root.all(self.regret(mood)).all(said.map(|(tone, text)| message(&self.id, tone, &text))).all(slots.kids.into_iter().map(Kid::Own));
        let mut wants = Wants::new(&look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues.extend(self.marks.iter().filter_map(|mark| mark.hue));
        wants.hues.extend(self.hues(mood));
        wants.hues.push(hue(Color::Success));
        let words: Vec<&str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        wants.shape = [MONTH, BOX, &cal_css::sheet(&words, motion, plans)].concat();
        root.add(part("span", "ot-wh-live").set("role", "status").say(mind.said.clone())).add(samples()).add(face.style(&wants, &self.places(mood, &picked)))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Cal(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &String) -> String {
        if self.plans() { format!("{value}\n{}", self.view(&mind.cal)) } else { value.clone() }
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        let (value, view) = text.split_once('\n').unwrap_or((text, ""));
        if let Some(view) = self.views().into_iter().find(|known| *known == view) {
            mind.cal.view = Some(view);
        }
        self.write(&self.picked(value))
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

fn icon<N>(class: &str, draw: impl ToString) -> Part<N> {
    sign(class, Visual::Svg(draw.to_string()))
}

fn tool<N>(name: &str, draw: impl ToString, deed: Deed) -> Part<N> {
    button("ot-wh-tool", Act::Cal(deed)).set("aria-label", name).add(Kid::Draw(draw.to_string()))
}

fn closer<N>(id: &str) -> Part<N> {
    tool("Close", icons::x(), Deed::Close).set("id", format!("{id}-x"))
}
