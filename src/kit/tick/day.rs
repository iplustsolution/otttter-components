use std::rc::Rc;

use super::tag::Judge;
use super::{month, plural, Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::entry::Tell;
use crate::kit::picker::{quick_days, Date};
use crate::kit::when::{marks, notes, read, tongue, walk, Mark, Rules, Time, Tongue, Why, Word};
use crate::kit::Pairs;
use crate::{Num, Strs, Visual};

mod draw;
pub mod words;

props! {
    Daypick [
        "required", "optional", "disabled", "readonly", "loading", "underline", "autofocus", "sunday", "weekends", "years", "ampm", "weeks", "fixed", "quick",
        "typed", "parts", "mask", "natural", "birthday", "time", "slots", "confirm", "relative", "countdown", "many", "stepper", "inline", "float", "legend", "noclear",
        "haptic", "sound", "glow", "neon", "aurora", "clay", "raised", "crystal",
    ] {
        label: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        min: String,
        max: String,
        step: Num,
        today: String,
        placeholder: String,
        name: String,
        value: String,
        icon: Visual,
        presets: Pairs,
        off: Strs,
        only: Strs,
        reasons: Strs,
        marks: Strs,
        notes: Strs,
        holidays: String,
        hours: String,
        taken: Strs,
        lang: String,
        format: String,
        months: Num,
        limit: Num,
        pick: String,
        trigger: String,
        place: String,
        submit: String,
        zone: String,
        prefix: String,
        suffix: String,
        remember: String,
        hotkey: String,
        animate: String,
        loading: bool,
        change: Tell,
        check: Judge,
        input_class: String,
        box_class: String,
        label_class: String,
        panel_class: String,
        day_class: String,
        preset_class: String,
    }
}

const REST: u32 = 160;
const CALM: u32 = 6000;
const LOST: &str = "We could not read that date. Try \"4 dec\" or \"next friday\"";

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Focus,
    Open,
    Key,
    Step(i32),
    Clear,
    Day(Date),
    DayKey(Date),
    Go(i32),
    Up,
    Month(i32),
    MonthKey(i32),
    Year(i32),
    YearKey(i32),
    Preset(usize),
    Near(Date),
    Today,
    Apply,
    Cancel,
    Done,
    Drop(Date),
    In,
    TypeIn,
    Out,
    Left(u32),
    Type,
    TypeKey,
    Take(usize),
    Peek(usize),
    Ask,
    AskKey,
    AskTake,
    Bit(usize),
    BitKey(usize),
    BitIn(usize),
    Flip,
    Wipe,
    Half(bool),
    Clock(usize),
    ClockKey(usize),
    ClockIn(usize),
    ClockOut,
    Nudge(usize, i32),
    Slot(Time),
    Blank(Box<Mood>),
    Soon(Box<Deed>),
    Calm(u32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub month: Option<i32>,
    pub level: Option<u8>,
    pub way: &'static str,
    pub focus: Option<Date>,
    pub draft: Option<String>,
    pub time: Option<Time>,
    pub typed: Option<(String, String)>,
    pub open: bool,
    pub spot: usize,
    pub ask: String,
    pub bits: Option<([String; 6], String)>,
    pub clock: Option<(usize, String)>,
    pub note: Option<Note>,
    pub last: Option<Date>,
    pub shakes: u32,
    pub away: u32,
    pub mark: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub text: String,
    pub near: Option<Date>,
    pub time: Option<Time>,
    pub inside: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub days: Vec<Date>,
    pub time: Option<Time>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Guess {
    pub date: Date,
    pub time: Option<Time>,
    pub text: String,
    pub why: Option<String>,
}

impl Unit {
    pub fn start(self, date: Date) -> Date {
        match self {
            Unit::Day => date,
            Unit::Week => date.add_days(-i64::from(date.weekday())),
            Unit::Month => Date::new(date.year, date.month, 1),
            Unit::Quarter => Date::new(date.year, (date.month - 1) / 3 * 3 + 1, 1),
            Unit::Year => Date::new(date.year, 1, 1),
        }
    }

    pub fn end(self, date: Date) -> Date {
        let start = self.start(date);
        match self {
            Unit::Day => date,
            Unit::Week => start.add_days(6),
            Unit::Month => start.month_end(),
            Unit::Quarter => start.add_months(2).month_end(),
            Unit::Year => Date::new(date.year, 12, 31),
        }
    }

    pub fn shift(self, date: Date, count: i32) -> Date {
        match self {
            Unit::Day => date.add_days(i64::from(count)),
            Unit::Week => date.add_days(i64::from(count) * 7),
            Unit::Month => date.add_months(count),
            Unit::Quarter => date.add_months(count * 3),
            Unit::Year => date.add_months(count * 12),
        }
    }

    pub fn write(self, date: Date) -> String {
        match self {
            Unit::Day => date.to_string(),
            Unit::Week => format!("{:04}-W{:02}", date.add_days(3 - i64::from(date.weekday())).year, date.week()),
            Unit::Month => format!("{:04}-{:02}", date.year, date.month),
            Unit::Quarter => format!("{:04}-Q{}", date.year, (date.month - 1) / 3 + 1),
            Unit::Year => format!("{:04}", date.year),
        }
    }

    pub fn read(self, text: &str) -> Option<Date> {
        let text = text.trim();
        if let Some(date) = Date::parse(text).and_then(words::sane) {
            return Some(self.start(date));
        }
        let whole = text.to_uppercase().replace(' ', "-");
        let year = |text: &str| text.parse::<i32>().ok().filter(|year| (1..=9999).contains(year));
        let split = whole.split_once('-');
        match self {
            Unit::Day => None,
            Unit::Week => {
                let (left, right) = split?;
                let (left, right) = if left.starts_with('W') { (right, left) } else { (left, right) };
                let week: i64 = right.strip_prefix('W')?.parse().ok().filter(|week| (1..=53).contains(week))?;
                let first = self.start(Date::new(year(left)?, 1, 4)).add_days((week - 1) * 7);
                Some(first)
            }
            Unit::Month => {
                let (left, right) = split.filter(|(left, _)| left.len() == 4)?;
                let month: u32 = right.parse().ok().filter(|month| (1..=12).contains(month))?;
                Some(Date::new(year(left)?, month, 1))
            }
            Unit::Quarter => {
                let (left, right) = split?;
                let (left, right) = if left.starts_with('Q') { (right, left) } else { (left, right) };
                let quarter: u32 = right.strip_prefix('Q')?.parse().ok().filter(|quarter| (1..=4).contains(quarter))?;
                Some(Date::new(year(left)?, quarter * 3 - 2, 1))
            }
            Unit::Year => (whole.len() == 4).then(|| year(&whole)).flatten().map(|year| Date::new(year, 1, 1)),
        }
    }
}

pub struct Kit {
    pub p: Daypick<()>,
    uid: String,
    id: String,
    unit: Unit,
    today: Option<Date>,
    rules: Rules,
    marks: Vec<Mark>,
    notes: Vec<(Date, String)>,
    reasons: Vec<(Rules, String)>,
    feasts_off: bool,
    hours: (Time, Time),
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Daypick { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Daypick<N> {
    fn bare(self) -> Daypick<()> {
        bare!(self: label hint error good warn lock min max step today placeholder name value icon presets off only reasons marks notes holidays hours taken lang format months
            limit pick trigger place submit zone prefix suffix remember hotkey animate loading change check input_class box_class label_class panel_class day_class preset_class)
    }
}

fn digits(text: &str, most: usize) -> String {
    let all: Vec<char> = text.chars().filter(char::is_ascii_digit).collect();
    all[all.len().saturating_sub(most)..].iter().collect()
}

impl Kit {
    pub fn new<N>(mut p: Daypick<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = p.bare();
        let id = p.look.id_with("date", uid);
        let today = p.today.as_deref().and_then(Date::parse);
        let unit = match p.pick.as_deref() {
            Some("week") => Unit::Week,
            Some("month") => Unit::Month,
            Some("quarter") => Unit::Quarter,
            Some("year") => Unit::Year,
            _ => Unit::Day,
        };
        let max = p.max.as_deref().or_else(|| p.look.has("birthday").then_some("0"));
        let rules = Rules::new(today, p.min.as_deref(), max, p.off.as_ref(), p.only.as_ref());
        let reason = |line: &String| line.split_once('=').map(|(when, text)| (Rules::new(today, None, None, Some(&Strs(vec![when.trim().into()])), None), text.trim().to_string()));
        let reasons = p.reasons.iter().flat_map(Strs::iter).filter_map(reason).collect();
        let edge = |text: Option<&str>| text.and_then(Time::read);
        let span = p.hours.as_deref().and_then(|text| text.split_once('-'));
        let hours = (edge(span.map(|(from, _)| from)), edge(span.map(|(_, to)| to)));
        let kit = Kit {
            uid: uid.into(),
            id,
            unit,
            today,
            rules,
            marks: marks(p.marks.as_ref(), today),
            notes: notes(p.notes.as_ref(), today),
            reasons,
            feasts_off: p.off.iter().flat_map(Strs::iter).any(|one| one.trim().eq_ignore_ascii_case("holidays")),
            hours: (hours.0.unwrap_or_default(), hours.1.unwrap_or(Time { hour: 23, minute: 59, second: 0 })),
            p,
        };
        (kit, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn frozen(&self) -> bool {
        self.has("disabled") || self.has("readonly") || self.p.lock.is_some()
    }

    fn many(&self) -> bool {
        self.has("many") && self.unit == Unit::Day
    }

    fn timed(&self) -> bool {
        (self.has("time") || self.has("slots")) && self.unit == Unit::Day && !self.many()
    }

    fn writes(&self) -> bool {
        (self.has("typed") || self.masks()) && !self.many()
    }

    fn masks(&self) -> bool {
        self.has("mask") && self.unit == Unit::Day && !self.many()
    }

    fn splits(&self) -> bool {
        self.has("parts") && self.unit == Unit::Day && !self.many() && !self.writes()
    }

    fn tongue(&self) -> &'static Tongue {
        tongue(self.p.lang.as_deref())
    }

    fn half(&self) -> bool {
        self.has("ampm") || self.tongue().half
    }

    fn first(&self) -> u32 {
        match (self.unit, self.has("sunday")) {
            (Unit::Week, _) => 0,
            (_, true) => 6,
            _ => self.tongue().first,
        }
    }

    fn english(&self) -> bool {
        self.tongue().code.starts_with("en")
    }

    fn floor(&self) -> u8 {
        match self.unit {
            Unit::Day | Unit::Week => 0,
            Unit::Month | Unit::Quarter => 1,
            Unit::Year => 2,
        }
    }

    fn minutes(&self) -> u32 {
        let step = self.p.step.map(Num::get).filter(|step| *step >= 1.0).unwrap_or(if self.has("slots") { 30.0 } else { 5.0 });
        (step.round() as u32).clamp(1, 720)
    }

    pub fn read(&self, text: &str) -> Held {
        if self.many() {
            let mut days: Vec<Date> = text.split(',').filter_map(|one| self.unit.read(one)).collect();
            days.sort();
            days.dedup();
            return Held { days, time: None };
        }
        let (day, time) = text.split_once(['T', ' ']).filter(|_| self.unit == Unit::Day).unwrap_or((text, ""));
        Held { days: self.unit.read(day).into_iter().collect(), time: Time::parse(time).filter(|_| self.timed()) }
    }

    pub fn write(&self, held: &Held) -> String {
        let mut out = held.days.iter().map(|day| self.unit.write(*day)).collect::<Vec<_>>().join(",");
        if let Some(time) = held.time.filter(|_| self.timed() && !held.days.is_empty()) {
            out.push_str(&format!("T{:02}:{:02}", time.hour, time.minute));
        }
        out
    }

    fn sent(&self, held: &Held) -> String {
        let one = |day: &Date| match self.p.submit.as_deref() {
            Some("us") => {
                let time = held.time.map(|time| format!(" {:02}:{:02}", time.hour, time.minute)).unwrap_or_default();
                format!("{:02}/{:02}/{:04}{time}", day.month, day.day, day.year)
            }
            Some("unix") => (day.days() * 86_400 + held.time.map_or(0, |time| i64::from(time.seconds()))).to_string(),
            _ => self.write(&Held { days: vec![*day], time: held.time }),
        };
        held.days.iter().map(one).collect::<Vec<_>>().join(",")
    }

    fn held(&self, mood: &Mood, value: &str) -> Held {
        self.read(mood.draft.as_deref().unwrap_or(value))
    }

    fn feast(&self, date: Date) -> Option<&'static str> {
        self.p.holidays.as_deref().and_then(|country| words::feast(country, date))
    }

    fn closed(&self, date: Date) -> Option<String> {
        let reason = || self.reasons.iter().find(|(rules, _)| !rules.open(date)).map(|(_, text)| text.clone());
        if let Some(why) = self.rules.why(date) {
            return Some(match why {
                Why::Closed => reason().unwrap_or_else(|| why.text(self.tongue())),
                _ => why.text(self.tongue()),
            });
        }
        if let Some(name) = self.feast(date).filter(|_| self.feasts_off) {
            return Some(name.into());
        }
        self.p.check.as_ref().and_then(|check| check(date.to_string())).filter(|why| !why.is_empty())
    }

    pub fn why(&self, date: Date) -> Option<String> {
        if words::sane(date).is_none() {
            return Some("That year is out of reach".into());
        }
        let (from, to) = (self.unit.start(date), self.unit.end(date));
        let mut first = None;
        for step in 0..=to.days() - from.days() {
            match self.closed(from.add_days(step)) {
                None => return None,
                why => first = first.or(why),
            }
        }
        first
    }

    pub fn nearest(&self, date: Date) -> Option<Date> {
        let start = self.unit.start(self.rules.clamp(date));
        let reach = if self.unit == Unit::Day { 366 } else { 24 };
        (0..=reach).flat_map(|step| [self.unit.shift(start, step), self.unit.shift(start, -step)]).filter_map(words::sane).find(|date| self.why(*date).is_none())
    }

    fn default_time(&self) -> Time {
        let nine = Time { hour: 9, minute: 0, second: 0 };
        if self.p.hours.is_some() { self.hours.0 } else { nine }
    }

    fn fit(&self, time: Time) -> Time {
        time.clamp(self.hours.0, self.hours.1)
    }

    fn time(&self, mood: &Mood, held: &Held) -> Time {
        held.time.or(mood.time).unwrap_or_else(|| self.default_time())
    }

    fn is_taken(&self, date: Option<Date>, time: Time) -> bool {
        let at = format!("{:02}:{:02}", time.hour, time.minute);
        let full = date.map(|date| format!("{date}T{at}"));
        self.p.taken.iter().flat_map(Strs::iter).any(|one| *one == at || full.as_ref() == Some(one))
    }

    fn times(&self) -> Vec<Time> {
        let (from, to) = (self.hours.0.seconds() / 60, self.hours.1.seconds() / 60);
        (from..=to).step_by(self.minutes() as usize).map(|at| Time::from_seconds(i64::from(at) * 60)).collect()
    }

    fn day_text(&self, date: Date) -> String {
        let tongue = self.tongue();
        if let Some(format) = &self.p.format {
            return tongue.write(date, format);
        }
        match self.unit {
            Unit::Day => tongue.write(date, tongue.nice),
            Unit::Week => format!("{} {} · {} – {}", tongue.word(Word::Week), date.week(), self.short(date), self.short(date.add_days(6))),
            Unit::Month => tongue.title(date.month_index()),
            Unit::Quarter => format!("Q{} {}", (date.month - 1) / 3 + 1, date.year),
            Unit::Year => date.year.to_string(),
        }
    }

    fn short(&self, date: Date) -> String {
        let tongue = self.tongue();
        tongue.write(date, match tongue.order {
            "mdy" => "mmm d",
            "ymd" => "m/d",
            _ => "d mmm",
        })
    }

    pub fn text(&self, held: &Held) -> String {
        let days = held.days.iter().map(|day| if self.many() { self.short(*day) } else { self.day_text(*day) }).collect::<Vec<_>>().join(", ");
        match held.time {
            Some(time) => format!("{days} · {}", time.write(self.half(), false)),
            None => days,
        }
    }

    fn typing_text(&self, held: &Held) -> String {
        match held.days.first() {
            Some(day) if self.masks() && self.p.format.is_none() => self.tongue().write(*day, words::hint_mask(self.tongue().order)),
            Some(_) => self.text(held),
            None => String::new(),
        }
    }

    pub fn presets(&self) -> Vec<(String, Date)> {
        let list: Vec<(String, String)> = match &self.p.presets {
            Some(presets) if !presets.is_empty() => presets.0.clone(),
            _ if self.has("quick") => quick_days().iter().map(|(name, when)| (name.to_string(), when.to_string())).collect(),
            _ => return Vec::new(),
        };
        let own = self.p.presets.as_ref().is_some_and(|presets| !presets.is_empty()) || self.english();
        let name = |name: String, date: Date| match self.today {
            Some(today) if !own => words::away(date.days() - today.days(), self.tongue()),
            _ => name,
        };
        list.into_iter().filter_map(|(text, when)| Some((text, Date::resolve(&when, self.today)?))).map(|(text, date)| (name(text, date), self.unit.start(date))).collect()
    }

    fn work_days(&self, to: Date) -> Option<i64> {
        let today = self.today?;
        let far = to.days() - today.days();
        let works = |date: Date| date.weekday() < 5 && self.feast(date).is_none() && !matches!(self.rules.why(date), Some(Why::Closed));
        (2..=400).contains(&far).then(|| (1..=far).filter(|step| works(today.add_days(*step))).count() as i64)
    }

    fn away(&self, date: Date) -> Option<String> {
        let days = date.days() - self.today?.days();
        Some(words::away(days, self.tongue()))
    }

    fn age(&self, held: &Held) -> Option<String> {
        let age = words::age(*held.days.first()?, self.today?).filter(|_| self.has("birthday"))?;
        Some(if self.english() { plural(age as usize, "year old", "years old") } else { age.to_string() })
    }

    fn count(&self) -> i32 {
        self.p.months.map_or(1, |months| months.get().clamp(1.0, 12.0) as i32).max(1)
    }

    fn middle(&self, date: Date) -> Date {
        if self.unit == Unit::Week { date.add_days(3) } else { date }
    }

    fn start_date(&self, held: &Held) -> Date {
        if let Some(day) = held.days.first() {
            return self.middle(*day);
        }
        let fallback = Date::new(2026, 1, 1);
        match self.today {
            Some(today) if self.has("birthday") => self.rules.clamp(Date::new(today.year - 30, 1, 1)),
            Some(today) => self.rules.next_open(self.rules.clamp(today), false).unwrap_or(today),
            None => self.rules.min.or(self.rules.max).unwrap_or(fallback),
        }
    }

    fn month(&self, mood: &Mood, held: &Held) -> i32 {
        mood.month.unwrap_or_else(|| self.start_date(held).month_index())
    }

    fn level(&self, mood: &Mood, held: &Held) -> u8 {
        let usual = if self.has("birthday") && held.days.is_empty() { 2 } else { self.floor() };
        mood.level.unwrap_or(usual).max(self.floor())
    }

    fn focus(&self, mood: &Mood, held: &Held) -> Date {
        let month = self.month(mood, held);
        let shown = |date: &Date| (month..month + self.count()).contains(&date.month_index());
        let first = Date::month_start(month);
        let open = || self.rules.next_open(first, false).filter(shown).unwrap_or(first);
        let on = held.days.iter().map(|day| self.middle(*day)).find(shown);
        mood.focus.filter(shown).or(on).or(self.today.filter(shown)).unwrap_or_else(open)
    }

    fn day_id(&self, date: Date) -> String {
        month::day_id(&self.id, date)
    }

    fn closes(&self) -> bool {
        !self.has("inline") && !self.has("confirm") && !self.many()
    }

    pub fn guesses(&self, text: &str) -> Vec<Guess> {
        let Some(today) = self.today else {
            return self.meant(text).map(|date| Guess { date, time: None, text: String::new(), why: self.why(date) }).into_iter().collect();
        };
        let (body, time) = if self.timed() { words::split_time(text) } else { (text.trim().to_string(), None) };
        let dates = if self.masks() || self.unit != Unit::Day {
            self.meant(&body).filter(|_| !self.masks() || body.len() == 10).map(|date| (date, String::new())).into_iter().collect()
        } else {
            words::guesses(&body, today, self.tongue(), |text| self.meant(text))
        };
        let mut out: Vec<Guess> = dates.into_iter().map(|(date, text)| Guess { date, time, text, why: self.why(date) }).collect();
        if let Some(near) = out.first().filter(|guess| guess.why.is_some()).and_then(|guess| self.nearest(guess.date)) {
            out.retain(|guess| guess.date != near);
            out.insert(1, Guess { date: near, time, text: "Nearest free".into(), why: None });
        }
        out
    }

    fn meant(&self, text: &str) -> Option<Date> {
        let said = || match self.today.filter(|_| !self.has("birthday") && self.unit == Unit::Day) {
            Some(today) => words::coming(text, today, self.tongue()),
            None => read(text, self.today, self.tongue()),
        };
        self.unit.read(text).or_else(|| said().and_then(words::sane).map(|date| self.unit.start(date)))
    }

    fn typed<'a>(mood: &'a Mood, value: &str) -> Option<&'a str> {
        mood.typed.as_ref().filter(|(_, was)| was == value).map(|(text, _)| text.as_str())
    }

    fn order(&self) -> Vec<usize> {
        let mut out: Vec<usize> = self.tongue().order.chars().map(|letter| match letter { 'd' => 0, 'm' => 1, _ => 2 }).collect();
        if self.timed() {
            out.extend([3, 4]);
            if self.half() {
                out.push(5);
            }
        }
        out
    }

    fn bits(&self, mood: &Mood, value: &str) -> [String; 6] {
        if let Some((bits, _)) = mood.bits.as_ref().filter(|(_, was)| was == value) {
            return bits.clone();
        }
        self.full_bits(&self.read(value))
    }

    fn full_bits(&self, held: &Held) -> [String; 6] {
        let Some(day) = held.days.first() else {
            return Default::default();
        };
        let time = self.time(&Mood::default(), held);
        let hour = match (self.half(), time.hour % 12) {
            (true, 0) => 12,
            (true, hour) => hour,
            _ => time.hour,
        };
        [format!("{:02}", day.day), format!("{:02}", day.month), format!("{:04}", day.year), format!("{hour:02}"), format!("{:02}", time.minute), if time.hour < 12 { "AM" } else { "PM" }.into()]
    }

    fn bit_id(&self, bit: usize) -> String {
        if self.order().first() == Some(&bit) { self.id.clone() } else { format!("{}-b{bit}", self.id) }
    }

    fn put(&self, mind: &mut Mind, value: &str, held: &Held, deeds: &mut Deeds<String>) {
        let next = self.write(held);
        if self.has("confirm") {
            mind.day.draft = Some(next);
            mind.day.note = None;
            mind.said = self.text(held);
        } else {
            self.commit(mind, value, next, deeds);
        }
    }

    fn commit(&self, mind: &mut Mind, value: &str, next: String, deeds: &mut Deeds<String>) {
        mind.live = true;
        mind.day.note = None;
        mind.day.typed = None;
        mind.day.bits = None;
        mind.day.draft = None;
        if next == value {
            return;
        }
        let held = self.read(&next);
        mind.said = if held.days.is_empty() { "Cleared".into() } else { self.text(&held) };
        deeds.tone = Some(if held.days.is_empty() { 440.0 } else { 660.0 });
        if let Some(change) = &self.p.change {
            let (change, next) = (Rc::clone(change), next.clone());
            deeds.call(move || change(next));
        }
        deeds.value = Some(next);
    }

    fn refuse(&self, mind: &mut Mind, text: String, date: Option<Date>, inside: bool, deeds: &mut Deeds<String>) {
        let mood = &mut mind.day;
        mood.shakes = mood.shakes.wrapping_add(1);
        mood.mark = mood.mark.wrapping_add(1);
        let near = date.and_then(|date| self.nearest(date));
        mind.said = match near {
            Some(near) => format!("{text}. Nearest free: {}", self.day_text(near)),
            None => text.clone(),
        };
        mood.note = Some(Note { text, near, time: None, inside });
        mind.live = true;
        deeds.tone = Some(220.0);
        if inside {
            deeds.later.push((CALM, Act::Day(Deed::Calm(mood.mark))));
        }
    }

    fn show(&self, mood: &mut Mood, held: &Held, date: Date) {
        let month = self.month(mood, held);
        let at = date.month_index();
        mood.focus = Some(date);
        if at < month {
            mood.way = "prev";
            mood.month = Some(at);
        } else if at >= month + self.count() {
            mood.way = "next";
            mood.month = Some(at - self.count() + 1);
        } else {
            mood.month = Some(month);
        }
    }

    fn choose(&self, mind: &mut Mind, value: &str, date: Date, press: &Press, deeds: &mut Deeds<String>) {
        let date = self.unit.start(date);
        let held = self.held(&mind.day, value);
        if let Some(why) = self.why(date) {
            self.show(&mut mind.day, &held, date);
            return self.refuse(mind, why, Some(date), true, deeds);
        }
        self.show(&mut mind.day, &held, date);
        let mut next = Held { days: vec![date], time: None };
        if self.many() {
            next.days.clone_from(&held.days);
            match next.days.iter().position(|have| *have == date) {
                Some(at) => {
                    next.days.remove(at);
                }
                None => {
                    let (from, to) = match mind.day.last.filter(|_| press.shift) {
                        Some(last) => (last.min(date), last.max(date)),
                        None => (date, date),
                    };
                    next.days.extend((0..=(to.days() - from.days()).min(366)).map(|step| from.add_days(step)).filter(|day| self.why(*day).is_none()));
                    next.days.sort();
                    next.days.dedup();
                }
            }
            if let Some(most) = self.p.limit.map(|limit| limit.get().max(1.0) as usize).filter(|most| next.days.len() > *most) {
                return self.refuse(mind, format!("You can pick up to {}", plural(most, "day", "days")), None, true, deeds);
            }
            mind.day.last = Some(date);
        } else if self.timed() {
            next.time = Some(self.time(&mind.day, &held));
        }
        self.put(mind, value, &next, deeds);
    }

    fn set_time(&self, mind: &mut Mind, value: &str, time: Time, deeds: &mut Deeds<String>) {
        let time = self.fit(time);
        mind.day.time = Some(time);
        let held = self.held(&mind.day, value);
        let Some(day) = held.days.first() else {
            mind.said = time.write(self.half(), false);
            return;
        };
        if self.is_taken(Some(*day), time) {
            return self.refuse(mind, format!("{} is taken", time.write(self.half(), false)), None, true, deeds);
        }
        self.put(mind, value, &Held { days: held.days, time: Some(time) }, deeds);
    }

    fn step(&self, mind: &mut Mind, value: &str, unit: Unit, count: i32, deeds: &mut Deeds<String>) {
        let held = self.read(value);
        let Some(from) = held.days.first().copied() else {
            let start = self.nearest(self.start_date(&held));
            let next = Held { days: start.into_iter().collect(), time: self.timed().then(|| self.time(&mind.day, &held)) };
            return self.commit(mind, value, self.write(&next), deeds);
        };
        let to = unit.shift(from, count);
        let side = count.signum();
        let next = (0..400).map(|step| self.unit.shift(to, step * side)).map_while(words::sane).find(|date| self.why(*date).is_none());
        match next {
            Some(date) => {
                let next = Held { days: vec![date], time: held.time };
                mind.day.month = None;
                self.commit(mind, value, self.write(&next), deeds);
            }
            None => self.refuse(mind, self.why(to).unwrap_or_default(), None, false, deeds),
        }
    }

    fn take(&self, mind: &mut Mind, value: &str, guess: Guess, inside: bool, deeds: &mut Deeds<String>) {
        if let Some(why) = guess.why {
            self.refuse(mind, why, Some(guess.date), inside, deeds);
            return self.keep(mind, guess.time);
        }
        let held = self.held(&mind.day, value);
        let time = guess.time.map(|time| self.fit(time)).or(Some(self.time(&mind.day, &held))).filter(|_| self.timed());
        self.show(&mut mind.day, &held, guess.date);
        let days = vec![guess.date];
        if self.many() {
            return self.choose(mind, value, guess.date, &Press::default(), deeds);
        }
        let next = Held { days, time };
        if inside {
            self.put(mind, value, &next, deeds);
        } else {
            self.commit(mind, value, self.write(&next), deeds);
        }
    }

    fn keep(&self, mind: &mut Mind, time: Option<Time>) {
        if let Some(note) = &mut mind.day.note {
            note.time = time;
        }
    }

    fn settle(&self, mind: &mut Mind, value: &str, deeds: &mut Deeds<String>) {
        mind.day.open = false;
        if mind.day.note.as_ref().is_some_and(|note| !note.inside) {
            return;
        }
        if let Some(text) = Kit::typed(&mind.day, value).map(str::to_string) {
            if text.trim().is_empty() {
                return self.commit(mind, value, String::new(), deeds);
            }
            if text == self.typing_text(&self.read(value)) {
                mind.day.typed = None;
                return;
            }
            return match self.guesses(&text).into_iter().next() {
                Some(guess) => self.take(mind, value, guess, false, deeds),
                None => self.refuse(mind, self.lost(&text), None, false, deeds),
            };
        }
        if mind.day.bits.as_ref().is_some_and(|(_, was)| was == value) {
            let bits = self.bits(&mind.day, value);
            if bits[..3].iter().all(String::is_empty) {
                return self.commit(mind, value, String::new(), deeds);
            }
            self.gather(mind, value, bits, true, deeds);
        }
    }

    fn lost(&self, text: &str) -> String {
        let whole = text.chars().filter(char::is_ascii_digit).count() == 8;
        match (self.masks(), whole) {
            (true, true) => "That day does not exist".into(),
            (true, false) => format!("Write the whole date, like {}", words::hint_mask(self.tongue().order)),
            _ if self.unit != Unit::Day => "We could not read that. Try the name or the number".into(),
            _ => LOST.into(),
        }
    }

    fn gather(&self, mind: &mut Mind, value: &str, mut bits: [String; 6], done: bool, deeds: &mut Deeds<String>) {
        if done && bits[2].len() < 4 && !bits[2].is_empty() {
            bits[2] = read(&format!("1 jan {:0>2}", bits[2]), self.today, tongue(None)).map_or(String::new(), |date| {
                let ahead = self.has("birthday") && self.today.is_some_and(|today| date.year > today.year);
                format!("{:04}", if ahead { date.year - 100 } else { date.year })
            });
        }
        for bit in [0, 1, 3, 4] {
            if done && bits[bit].len() == 1 {
                bits[bit].insert(0, '0');
            }
        }
        let number = |bit: usize| bits[bit].parse::<u32>().ok();
        let whole = bits[0].len() == 2 && bits[1].len() == 2 && bits[2].len() == 4;
        mind.day.bits = Some((bits.clone(), value.into()));
        let (Some(day), Some(month), Some(year)) = (number(0), number(1), number(2)) else {
            if done {
                self.refuse(mind, "Finish the date".into(), None, false, deeds);
            }
            return;
        };
        if !whole {
            return;
        }
        let date = Date::new(year.max(1) as i32, month, day);
        if (date.day, date.month) != (day, month) || year == 0 {
            return self.refuse(mind, "That day does not exist".into(), None, false, deeds);
        }
        let time = self.timed().then(|| {
            let usual = self.time(&mind.day, &Held::default());
            let hour = number(3).map_or(usual.hour, |hour| if self.half() { hour % 12 + if bits[5] == "PM" { 12 } else { 0 } } else { hour });
            self.fit(Time { hour: hour.min(23), minute: number(4).unwrap_or(usual.minute).min(59), second: 0 })
        });
        if let Some(why) = self.why(date) {
            self.refuse(mind, why, Some(date), false, deeds);
            return self.keep(mind, time);
        }
        mind.day.month = None;
        self.commit(mind, value, self.write(&Held { days: vec![date], time }), deeds);
    }

    fn beside(&self, bit: usize, step: i32) -> Option<usize> {
        let order = self.order();
        let at = order.iter().position(|have| *have == bit)? as i32 + step;
        order.get(usize::try_from(at).ok()?).copied()
    }

    fn bit(&self, mind: &mut Mind, value: &str, bit: usize, press: &Press, deeds: &mut Deeds<String>) {
        let before = self.bits(&mind.day, value);
        let most = if bit == 2 { 4 } else { 2 };
        let mut text = digits(&press.value, most);
        let first = text.chars().next().unwrap_or('0');
        let large = match bit {
            0 => '3',
            1 => '1',
            3 if self.half() => '1',
            3 => '2',
            4 => '5',
            _ => '9',
        };
        if most == 2 && text.len() == 1 && first > large {
            text.insert(0, '0');
        }
        let ends = press.value.chars().any(|letter| !letter.is_ascii_digit()) && !text.is_empty();
        if ends && most == 2 && text.len() == 1 {
            text.insert(0, '0');
        }
        let mut bits = before.clone();
        bits[bit].clone_from(&text);
        if text != press.value && text == before[bit] {
            let mut after = mind.day.clone();
            after.bits = Some((bits, value.into()));
            let mut odd = before;
            odd[bit].clone_from(&press.value);
            mind.day.bits = Some((odd, value.into()));
            deeds.later.push((0, Act::Day(Deed::Blank(Box::new(after)))));
        } else {
            mind.day.note = None;
            self.gather(mind, value, bits, false, deeds);
        }
        if text.len() == most || ends {
            deeds.ask = self.beside(bit, 1).map(|next| Ask::Select(self.bit_id(next)));
        }
    }

    fn bit_key(&self, mind: &mut Mind, value: &str, bit: usize, press: &Press, deeds: &mut Deeds<String>) {
        let rtl = self.tongue().rtl();
        let side = match (press.key.as_str(), rtl) {
            ("ArrowLeft", false) | ("ArrowRight", true) => -1,
            ("ArrowRight", false) | ("ArrowLeft", true) => 1,
            ("Backspace", _) if press.value.is_empty() => -1,
            ("ArrowUp" | "ArrowDown" | "PageUp" | "PageDown", _) => {
                let count = match press.key.as_str() { "ArrowUp" => 1, "ArrowDown" => -1, "PageUp" => 5, _ => -5 };
                return self.turn(mind, value, bit, count, deeds);
            }
            ("a" | "A" | "p" | "P", _) if bit == 5 => {
                return self.turn(mind, value, bit, if press.key.eq_ignore_ascii_case("p") == (self.bits(&mind.day, value)[5] == "PM") { 0 } else { 1 }, deeds);
            }
            _ => return,
        };
        deeds.ask = self.beside(bit, side).map(|next| Ask::Select(self.bit_id(next)));
    }

    fn turn(&self, mind: &mut Mind, value: &str, bit: usize, count: i32, deeds: &mut Deeds<String>) {
        let mut bits = self.bits(&mind.day, value);
        let held = self.read(value);
        let usual = self.full_bits(&Held { days: vec![self.start_date(&held)], time: Some(self.time(&mind.day, &held)) });
        let was = bits[bit].parse::<i32>().ok();
        let now = was.map(|now| now + count).or_else(|| usual[bit].parse().ok()).unwrap_or(1);
        let round = |from: i32, to: i32| (now - from).rem_euclid(to - from + 1) + from;
        let last = bits[1].parse::<u32>().ok().map_or(31, |month| Date::new(bits[2].parse().unwrap_or(2024), month, 1).month_end().day as i32);
        bits[bit] = match bit {
            0 => format!("{:02}", round(1, last)),
            1 => format!("{:02}", round(1, 12)),
            2 => format!("{:04}", now.clamp(1, 9999)),
            3 if self.half() => format!("{:02}", round(1, 12)),
            3 => format!("{:02}", round(0, 23)),
            4 => format!("{:02}", round(0, 59)),
            _ if count == 0 => return,
            _ => if bits[5] == "PM" { "AM" } else { "PM" }.into(),
        };
        if let (Ok(year), Ok(month), Ok(day)) = (bits[2].parse(), bits[1].parse(), bits[0].parse::<u32>()) {
            bits[0] = format!("{:02}", Date::new(year, month, day).day);
        }
        mind.said.clone_from(&bits[bit]);
        mind.day.note = None;
        self.gather(mind, value, bits, false, deeds);
        deeds.ask = Some(Ask::Select(self.bit_id(bit)));
    }

    fn board_key(&self, mind: &mut Mind, at: i32, press: &Press, year: bool, deeds: &mut Deeds<String>) {
        let (wide, page) = match (year, self.unit) {
            (true, _) if self.has("birthday") => (5, 20),
            (true, _) => (3, 12),
            (false, Unit::Quarter) => (2, 4),
            _ => (3, 12),
        };
        let forth = if self.tongue().rtl() { -1 } else { 1 };
        let step = match press.key.as_str() {
            "ArrowLeft" => -forth,
            "ArrowRight" => forth,
            "ArrowUp" => -wide,
            "ArrowDown" => wide,
            "PageUp" => -page,
            "PageDown" => page,
            _ => return,
        };
        let size = if !year && self.unit == Unit::Quarter { 3 } else { 1 };
        let next = at + step * size;
        let (month, open) = if year { (next.saturating_mul(12), self.rules.year_open(next)) } else { (next, self.rules.month_open(next) || (size == 3 && self.rules.month_open(next + 2))) };
        if !open || !(12..120_000).contains(&month) {
            return;
        }
        mind.live = true;
        mind.day.way = "";
        mind.day.month = Some(month);
        deeds.focus = Some(if year { format!("{}-y{next}", self.id) } else { format!("{}-m{next}", self.id) });
    }

    fn spot_focus(&self, mind: &Mind, value: &str) -> String {
        let held = self.held(&mind.day, value);
        let month = self.month(&mind.day, &held);
        match self.level(&mind.day, &held) {
            0 => self.day_id(self.focus(&mind.day, &held)),
            1 if self.unit == Unit::Quarter => format!("{}-m{}", self.id, month - month.rem_euclid(3)),
            1 => format!("{}-m{month}", self.id),
            _ => format!("{}-y{}", self.id, month.div_euclid(12)),
        }
    }

    fn clock(&self, mind: &mut Mind, value: &str, place: usize, text: &str, done: bool, deeds: &mut Deeds<String>) {
        let text = digits(text, 2);
        let Ok(number) = text.parse::<u32>() else {
            mind.day.clock = (!done).then_some((place, text));
            return;
        };
        let large = match (place, self.half()) { (0, true) => 1, (0, false) => 2, _ => 5 };
        let whole = done || text.len() == 2 || number > large;
        mind.day.clock = (!whole).then_some((place, text));
        if !whole {
            return;
        }
        let now = self.time(&mind.day, &self.held(&mind.day, value));
        let next = match (place, self.half()) {
            (0, true) => Time { hour: number.min(12) % 12 + if now.hour >= 12 { 12 } else { 0 }, ..now },
            (0, false) => Time { hour: number.min(23), ..now },
            _ => Time { minute: number.min(59), ..now },
        };
        self.set_time(mind, value, next, deeds);
        if place == 0 && !done {
            deeds.ask = Some(Ask::Select(format!("{}-t1", self.id)));
        }
    }

    fn act_on(&self, mind: &mut Mind, value: &str, deed: &Deed, press: &Press, deeds: &mut Deeds<String>) {
        match deed {
            Deed::Focus => deeds.focus = Some(self.id.clone()),
            Deed::Open => {
                let kept = Mood { typed: mind.day.typed.clone(), bits: mind.day.bits.clone(), time: mind.day.time, shakes: mind.day.shakes, away: mind.day.away, mark: mind.day.mark, ..Mood::default() };
                mind.day = kept;
                mind.live = true;
            }
            Deed::Key => {
                let back = if self.tongue().rtl() { 1 } else { -1 };
                let (unit, count) = match press.key.as_str() {
                    "ArrowLeft" => (self.unit, back),
                    "ArrowRight" => (self.unit, -back),
                    "ArrowUp" => (if self.unit == Unit::Day { Unit::Week } else { self.unit }, -1),
                    "ArrowDown" => (if self.unit == Unit::Day { Unit::Week } else { self.unit }, 1),
                    "PageUp" => (if self.floor() == 0 { Unit::Month } else { Unit::Year }, -1),
                    "PageDown" => (if self.floor() == 0 { Unit::Month } else { Unit::Year }, 1),
                    "Backspace" | "Delete" if !self.has("required") => return self.commit(mind, value, String::new(), deeds),
                    _ => return,
                };
                if !self.many() && !press.command {
                    self.step(mind, value, unit, count, deeds);
                }
            }
            Deed::Step(count) => self.step(mind, value, self.unit, *count, deeds),
            Deed::Clear => {
                self.put(mind, value, &Held::default(), deeds);
                mind.day.month = None;
                mind.day.level = None;
                mind.day.focus = None;
                mind.day.last = None;
            }
            Deed::Wipe => {
                self.commit(mind, value, String::new(), deeds);
                mind.day.month = None;
                deeds.focus = Some(self.id.clone());
            }
            Deed::Day(date) => self.choose(mind, value, *date, press, deeds),
            Deed::Near(date) => {
                let (inside, time) = mind.day.note.as_ref().map_or((false, None), |note| (note.inside, note.time));
                self.take(mind, value, Guess { date: *date, time, text: String::new(), why: self.why(*date) }, inside, deeds);
                if !inside {
                    deeds.focus = Some(self.id.clone());
                } else if !self.closes() || self.timed() {
                    deeds.focus = Some(self.spot_focus(mind, value));
                }
            }
            Deed::DayKey(date) => {
                let next = match press.key.as_str() {
                    "t" | "T" if !press.command => self.today,
                    key => walk(*date, key, press.shift, self.first(), self.tongue().rtl()),
                };
                if let Some(next) = next.map(|next| self.rules.clamp(next)).and_then(words::sane) {
                    let held = self.held(&mind.day, value);
                    mind.live = true;
                    self.show(&mut mind.day, &held, next);
                    deeds.focus = Some(self.day_id(next));
                }
            }
            Deed::Go(step) => {
                let held = self.held(&mind.day, value);
                let month = self.month(&mind.day, &held) + step;
                mind.live = true;
                mind.day.way = if *step < 0 { "prev" } else { "next" };
                mind.day.month = Some(month.clamp(12, 119_999));
                mind.day.note = None;
            }
            Deed::Up => {
                let held = self.held(&mind.day, value);
                let level = self.level(&mind.day, &held);
                mind.live = true;
                mind.day.way = "in";
                mind.day.level = Some(if level < 2 { level + 1 } else { self.floor() });
                mind.day.note = None;
                deeds.focus = Some(self.spot_focus(mind, value));
            }
            Deed::Month(at) if self.floor() == 0 => {
                mind.day.month = Some(*at);
                mind.day.level = Some(0);
                mind.day.way = "in";
                deeds.focus = Some(self.spot_focus(mind, value));
            }
            Deed::Month(at) => self.choose(mind, value, Date::month_start(*at), press, deeds),
            Deed::Year(year) if self.floor() < 2 => {
                let held = self.held(&mind.day, value);
                let month = year * 12 + self.month(&mind.day, &held).rem_euclid(12);
                let edge = |date: Option<Date>| date.map(Date::month_index);
                mind.day.month = Some(month.max(edge(self.rules.min).unwrap_or(month)).min(edge(self.rules.max).unwrap_or(month)));
                mind.day.level = Some(1);
                mind.day.way = "in";
                deeds.focus = Some(self.spot_focus(mind, value));
            }
            Deed::Year(year) => self.choose(mind, value, Date::new(*year, 1, 1), press, deeds),
            Deed::MonthKey(at) => self.board_key(mind, *at, press, false, deeds),
            Deed::YearKey(at) => self.board_key(mind, *at, press, true, deeds),
            Deed::Preset(at) => if let Some((_, date)) = self.presets().get(*at) {
                mind.day.level = Some(self.floor());
                self.choose(mind, value, *date, &Press::default(), deeds);
            },
            Deed::Today => if let Some(today) = self.today {
                mind.day.level = Some(self.floor());
                self.choose(mind, value, today, &Press::default(), deeds);
            },
            Deed::Apply => if let Some(draft) = mind.day.draft.clone() {
                self.commit(mind, value, draft, deeds);
            },
            Deed::Cancel => {
                mind.day.draft = None;
                mind.day.month = None;
                mind.day.note = None;
                mind.day.level = None;
            }
            Deed::Done => mind.day.note = None,
            Deed::Drop(date) => {
                let days = self.read(value).days.into_iter().filter(|day| day != date).collect();
                self.commit(mind, value, self.write(&Held { days, time: None }), deeds);
                mind.said = format!("Removed {}", self.short(*date));
                deeds.focus = Some(self.id.clone());
            }
            Deed::In => mind.day.away = mind.day.away.wrapping_add(1),
            Deed::TypeIn => {
                mind.day.away = mind.day.away.wrapping_add(1);
                deeds.ask = Some(Ask::Select(self.id.clone()));
            }
            Deed::BitIn(bit) => {
                mind.day.away = mind.day.away.wrapping_add(1);
                deeds.ask = Some(Ask::Select(self.bit_id(*bit)));
            }
            Deed::Out => {
                mind.day.away = mind.day.away.wrapping_add(1);
                deeds.later.push((REST, Act::Day(Deed::Left(mind.day.away))));
            }
            Deed::Left(mark) => if *mark == mind.day.away {
                self.settle(mind, value, deeds);
            },
            Deed::Type => {
                let shown = Kit::typed(&mind.day, value).map_or_else(|| self.typing_text(&self.read(value)), str::to_string);
                let text = if self.masks() { words::masked(&shown, &press.value, self.tongue().order) } else { press.value.clone() };
                mind.day.note = None;
                mind.day.spot = 0;
                mind.day.open = true;
                mind.live = true;
                if text == shown && text != press.value {
                    let mut after = mind.day.clone();
                    after.typed = Some((text, value.into()));
                    mind.day.typed = Some((press.value.clone(), value.into()));
                    deeds.later.push((0, Act::Day(Deed::Blank(Box::new(after)))));
                    return;
                }
                let guess = self.guesses(&text).into_iter().next();
                if text.trim().is_empty() {
                    mind.day.open = false;
                }
                mind.said = guess.as_ref().map(|guess| guess.why.clone().unwrap_or_else(|| self.day_text(guess.date))).unwrap_or_default();
                mind.day.typed = Some((text.clone(), value.into()));
                if self.masks() && text.len() == 10 {
                    match guess {
                        Some(guess) if guess.why.is_none() => {
                            mind.day.open = false;
                            self.take(mind, value, guess, false, deeds);
                        }
                        Some(guess) => self.refuse(mind, guess.why.unwrap_or_default(), Some(guess.date), false, deeds),
                        None => self.refuse(mind, self.lost(&text), None, false, deeds),
                    }
                }
            }
            Deed::TypeKey => {
                let text = Kit::typed(&mind.day, value).unwrap_or_default().to_string();
                let count = self.guesses(&text).len();
                match press.key.as_str() {
                    "ArrowDown" if !mind.day.open => {
                        mind.day.open = true;
                        mind.day.spot = 0;
                        mind.live = true;
                    }
                    "ArrowDown" if count > 0 => mind.day.spot = (mind.day.spot + 1) % count,
                    "ArrowUp" if mind.day.open && count > 0 => mind.day.spot = (mind.day.spot + count - 1) % count,
                    "Escape" => mind.day.open = false,
                    "Enter" if text.trim().is_empty() && !mind.day.open => {}
                    "Enter" => match self.guesses(&text).into_iter().nth(mind.day.spot) {
                        Some(guess) => {
                            mind.day.open = false;
                            self.take(mind, value, guess, false, deeds);
                            deeds.ask = Some(Ask::Select(self.id.clone()));
                        }
                        None => {
                            mind.day.open = false;
                            self.refuse(mind, self.lost(&text), None, false, deeds);
                        }
                    },
                    _ => {}
                }
            }
            Deed::Peek(at) => mind.day.spot = *at,
            Deed::Take(at) => {
                let text = Kit::typed(&mind.day, value).unwrap_or_default().to_string();
                if let Some(guess) = self.guesses(&text).into_iter().nth(*at) {
                    mind.day.open = false;
                    self.take(mind, value, guess, false, deeds);
                }
                deeds.focus = Some(self.id.clone());
            }
            Deed::Ask => {
                mind.day.ask.clone_from(&press.value);
                mind.day.note = None;
                mind.live = true;
            }
            Deed::AskKey if press.key != "Enter" => {}
            Deed::AskKey | Deed::AskTake => {
                let text = mind.day.ask.clone();
                if let Some(guess) = self.guesses(&text).into_iter().find(|guess| guess.why.is_none()).filter(|_| !text.trim().is_empty()) {
                    mind.day.ask = String::new();
                    mind.day.level = Some(self.floor());
                    self.take(mind, value, guess, true, deeds);
                    deeds.focus = Some(self.spot_focus(mind, value));
                } else if !text.trim().is_empty() {
                    self.refuse(mind, self.lost(&text), None, true, deeds);
                }
            }
            Deed::Bit(bit) => self.bit(mind, value, *bit, press, deeds),
            Deed::BitKey(bit) => self.bit_key(mind, value, *bit, press, deeds),
            Deed::Flip => self.turn(mind, value, 5, 1, deeds),
            Deed::Half(pm) => {
                let now = self.time(&mind.day, &self.held(&mind.day, value));
                self.set_time(mind, value, Time { hour: now.hour % 12 + if *pm { 12 } else { 0 }, ..now }, deeds);
            }
            Deed::Clock(place) => self.clock(mind, value, *place, &press.value, false, deeds),
            Deed::ClockIn(place) => deeds.ask = Some(Ask::Select(format!("{}-t{place}", self.id))),
            Deed::ClockOut => if let Some((place, text)) = mind.day.clock.clone() {
                self.clock(mind, value, place, &text, true, deeds);
            },
            Deed::ClockKey(place) => {
                let count = match press.key.as_str() { "ArrowUp" => 1, "ArrowDown" => -1, _ => return };
                self.act_on(mind, value, &Deed::Nudge(*place, count), press, deeds);
            }
            Deed::Nudge(place, count) => {
                let now = self.time(&mind.day, &self.held(&mind.day, value));
                let size = i64::from(self.minutes());
                let at = i64::from(now.seconds() / 60);
                let next = match (*place, *count > 0) {
                    (0, _) => at + i64::from(*count) * 60,
                    (_, true) => (at.div_euclid(size) + 1) * size,
                    _ => (at - 1).div_euclid(size) * size,
                };
                mind.day.clock = None;
                self.set_time(mind, value, Time::from_seconds(next * 60), deeds);
            }
            Deed::Slot(time) => self.set_time(mind, value, *time, deeds),
            Deed::Blank(mood) => mind.day = (**mood).clone(),
            Deed::Soon(deed) => deeds.later.push((0, Act::Day((**deed).clone()))),
            Deed::Calm(mark) => if *mark == mind.day.mark {
                mind.day.note = None;
            },
        }
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Day(deed) = act else {
            return deeds;
        };
        let free = matches!(deed, Deed::Focus | Deed::Open | Deed::Go(_) | Deed::Up | Deed::Calm(_) | Deed::DayKey(_) | Deed::MonthKey(_) | Deed::YearKey(_) | Deed::In | Deed::Out);
        if !self.frozen() || free {
            self.act_on(mind, value, deed, press, &mut deeds);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        self.whole(mind, value, slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Day(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &String) -> String {
        value.clone()
    }

    fn load(&self, _: &mut Mind, text: &str) -> String {
        self.write(&self.read(text))
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

pub fn listed(marks: &[Mark], from: Date, to: Date) -> Vec<&Mark> {
    marks.iter().filter(|mark| !mark.text.is_empty() && mark.from <= to && mark.to >= from).collect()
}

#[macro_export]
macro_rules! datepick {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __day: State<::std::string::String> = $b;
        $crate::__datepick!($p __day [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __day: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        $crate::__datepick!($p __day [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start datepick Daypick; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start datepick Daypick; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __datepick {
    ($p:ident $day:ident [$($a:tt)*]) => {{
        $crate::__today!($p);
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["change"]);
        $crate::__tick_run!(@with $crate::kit::day::Kit, $crate::kit::Daypick<Node>, $p, move || $day.get(), move |__new: ::std::string::String| {
            $day.set(__new.clone());
            $crate::__pk_fire!(__caught, "change", __new);
        }, __attrs, __day_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __day_ask {
    ($run:ident $ask:expr) => {
        if let ::core::option::Option::Some($crate::kit::tick::Ask::Select(__box)) = $ask {
            timer::after(0, move || page::select(&__box));
        }
    };
}
