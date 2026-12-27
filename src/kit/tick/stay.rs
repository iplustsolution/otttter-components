mod draw;
pub mod phrase;

use std::rc::Rc;

use self::phrase::{amounts, money, month, moved, phrase, week, wide, year_back, Priced, Span};
use super::{whole, Act, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::entry::Tell;
use crate::kit::picker::{quick_ranges, Date};
use crate::kit::tag::Judge;
use crate::kit::when::{marks, notes, read, tongue, walk, Mark, Rules, Time, Tongue, Why};
use crate::{Num, Strs, Visual};

pub type Pair = (String, String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names(pub String, pub String);

impl<A: ToString, B: ToString> From<(A, B)> for Names {
    fn from((from, to): (A, B)) -> Names {
        Names(from.to_string(), to.to_string())
    }
}

impl<S: ToString> From<[S; 2]> for Names {
    fn from([from, to]: [S; 2]) -> Names {
        Names(from.to_string(), to.to_string())
    }
}

props! {
    Stay [
        "required", "optional", "disabled", "readonly", "loading", "underline", "autofocus", "sunday", "weekends", "single", "weeks", "fixed", "quick",
        "typed", "split", "inline", "scroll", "clear", "confirm", "keep", "time", "ampm", "compare", "flex", "stepper", "shift", "one_day",
        "analytics", "rolling", "cheapest", "haptic", "sound", "glow", "neon", "aurora", "clay", "raised", "crystal",
    ] {
        label: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        loading: bool,
        min: String,
        max: String,
        today: String,
        start: String,
        end: String,
        placeholder: String,
        name: String,
        names: Names,
        join: String,
        labels: Names,
        icon: Visual,
        trigger: String,
        lang: String,
        format: String,
        count: String,
        months: Num,
        length: Num,
        shortest: Num,
        longest: Num,
        least: Strs,
        snap: String,
        across: bool,
        starts: Strs,
        ends: Strs,
        presets: crate::kit::Pairs,
        ranges: Strs,
        off: Strs,
        only: Strs,
        marks: Strs,
        notes: Strs,
        prices: Strs,
        currency: String,
        compare: String,
        flex: Num,
        times: Names,
        step: Num,
        remember: String,
        hotkey: String,
        animate: String,
        change: Tell,
        compared: Tell,
        flexed: Tell,
        picked: Tell,
        check: Judge,
        input_class: String,
        box_class: String,
        label_class: String,
        panel_class: String,
        day_class: String,
        preset_class: String,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Stay { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Stay<N> {
    fn bare(self) -> Stay<()> {
        bare!(self: label hint error good warn lock loading min max today start end placeholder name names join labels icon trigger lang format count months
            length shortest longest least snap across starts ends presets ranges off only marks notes prices currency compare flex times step remember hotkey
            animate change compared flexed picked check input_class box_class label_class panel_class day_class preset_class)
    }

    pub fn first(&mut self) -> Pair {
        (self.start.take().unwrap_or_default(), self.end.take().unwrap_or_default())
    }
}

const CALM: u32 = 4000;
const SETTLE: u32 = 40;
const TURN: u32 = 650;
const FLEX: [i64; 4] = [0, 1, 3, 7];
const PAST: [&str; 2] = ["period", "year"];
const UNITS: [&str; 3] = ["days", "weeks", "months"];
const ANALYTICS: [&str; 11] = [
    "Today", "Yesterday", "Last 7 days", "Last 30 days", "Last 90 days", "This month", "Last month", "Quarter to date", "Year to date", "Last 12 months", "Last year",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Focus,
    Open(bool),
    Toggle,
    Half(bool),
    Type(bool),
    TypeKey(bool),
    TypeOut(bool),
    Day(Date),
    Grab(Date),
    Over(Date),
    Leave,
    Up,
    Unskip,
    Edge(i32),
    Turn(i32),
    DayKey(Date),
    Step(i32),
    Level(u8, usize),
    Month(i32),
    Year(i32),
    MonthKey(i32),
    YearKey(i32),
    Preset(usize),
    Best,
    Clear,
    Apply,
    Cancel,
    Shift(i32),
    Flex(usize),
    Compare(usize),
    Clock(bool),
    ClockKey(bool),
    ClockOut(bool),
    ClockStep(bool, i32),
    Roll,
    RollUnit(usize),
    RollKey,
    RollGo,
    Calm(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    New,
    From,
    To,
    Move,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pull {
    pub grip: Grip,
    pub grab: Date,
    pub at: Date,
    pub span: Option<Span>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub open: bool,
    pub fresh: bool,
    pub shut: bool,
    pub view: Option<i32>,
    pub lead: Option<usize>,
    pub way: &'static str,
    pub level: u8,
    pub board: i32,
    pub late: bool,
    pub hover: Option<Date>,
    pub focus: Option<Date>,
    pub draft: Option<Pair>,
    pub seen: Option<Pair>,
    pub press: Option<Date>,
    pub pull: Option<Pull>,
    pub skip: bool,
    pub hold: bool,
    pub done: Option<Date>,
    pub edge: i32,
    pub typed: Option<(bool, String)>,
    pub clock: Option<(bool, String)>,
    pub times: [Option<Time>; 2],
    pub slip: Option<String>,
    pub why: Option<String>,
    pub shakes: u32,
    pub tick: u32,
    pub flex: Option<usize>,
    pub compare: Option<usize>,
    pub roll: Option<String>,
    pub unit: usize,
}

pub struct Reach {
    pub from: Date,
    wall: Option<Date>,
    least: i64,
}

pub struct Preset {
    pub name: String,
    pub span: Span,
}

pub struct Kit {
    pub p: Stay<()>,
    uid: String,
    id: String,
    tongue: &'static Tongue,
    first: u32,
    rules: Rules,
    starts: Option<Rules>,
    ends: Option<Rules>,
    least: Vec<(Rules, i64)>,
    prices: Vec<Priced>,
    marks: Vec<Mark>,
    notes: Vec<(Date, String)>,
}

fn moment(text: &str) -> (Option<Date>, Option<Time>) {
    let (date, time) = text.trim().split_once(['T', ' ']).unwrap_or((text.trim(), ""));
    (Date::parse(date), Time::parse(time))
}

impl Kit {
    pub fn new<N>(mut p: Stay<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = p.bare();
        let id = p.look.id_with("daterange", uid);
        let tongue = tongue(p.lang.as_deref());
        let today = p.today.as_deref().and_then(Date::parse);
        let days = |list: Option<&Strs>| list.map(|list| Rules::new(today, None, None, None, Some(list)));
        let least = p.least.iter().flat_map(Strs::iter).filter_map(|line| {
            let (when, many) = line.split_once('=')?;
            Some((Rules::new(today, None, None, None, Some(&Strs::from([when.trim()]))), many.trim().parse().ok()?))
        }).collect();
        let kit = Kit {
            uid: uid.into(),
            id,
            tongue,
            first: if p.look.has("sunday") { 6 } else { tongue.first },
            rules: Rules::new(today, p.min.as_deref(), p.max.as_deref(), p.off.as_ref(), p.only.as_ref()),
            starts: days(p.starts.as_ref()),
            ends: days(p.ends.as_ref()),
            least,
            prices: amounts(p.prices.as_ref(), today),
            marks: marks(p.marks.as_ref(), today),
            notes: notes(p.notes.as_ref(), today),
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

    fn nights(&self) -> bool {
        self.p.count.as_deref() == Some("nights")
    }

    fn timed(&self) -> bool {
        self.has("time") || self.p.times.is_some()
    }

    fn compares(&self) -> bool {
        self.has("compare") || self.p.compare.is_some()
    }

    fn flexes(&self) -> bool {
        self.has("flex") || self.p.flex.is_some()
    }

    fn months(&self) -> i32 {
        let told = whole(self.p.months).map(|many| many as i32);
        match (self.has("scroll"), self.has("single")) {
            (true, _) => told.unwrap_or(12).clamp(1, 24),
            (_, true) => 1,
            _ => told.unwrap_or(2).clamp(1, 3),
        }
    }

    fn stays(&self) -> bool {
        self.has("keep") || self.has("confirm") || self.has("inline") || self.timed() || self.flexes()
    }

    fn day_id(&self, date: Date) -> String {
        super::month::day_id(&self.id, date)
    }

    fn held<'a>(&self, mood: &'a Mood, value: &'a Pair) -> &'a Pair {
        mood.draft.as_ref().unwrap_or(value)
    }

    pub fn ends(&self, pair: &Pair) -> (Option<Date>, Option<Date>) {
        match (moment(&pair.0).0, moment(&pair.1).0) {
            (Some(from), Some(to)) if from > to => (Some(to), Some(from)),
            ends => ends,
        }
    }

    fn span(&self, pair: &Pair) -> Option<Span> {
        let (from, to) = self.ends(pair);
        from.zip(to)
    }

    fn times(&self, mood: &Mood, pair: &Pair) -> [Time; 2] {
        let usual = |text: Option<&String>, hour: u32| text.and_then(|text| Time::read(text)).unwrap_or(Time { hour, minute: 0, second: 0 });
        let flipped = matches!((moment(&pair.0).0, moment(&pair.1).0), (Some(from), Some(to)) if from > to);
        let (one, two) = if flipped { (&pair.1, &pair.0) } else { (&pair.0, &pair.1) };
        [
            moment(one).1.or(mood.times[0]).unwrap_or_else(|| usual(self.p.times.as_ref().map(|times| &times.0), 9)),
            moment(two).1.or(mood.times[1]).unwrap_or_else(|| usual(self.p.times.as_ref().map(|times| &times.1), 17)),
        ]
    }

    fn known(&self, mood: &Mood, value: &Pair) -> bool {
        mood.seen.as_ref() == Some(value)
    }

    pub fn choosing(&self, mood: &Mood, value: &Pair) -> bool {
        let (from, to) = self.ends(self.held(mood, value));
        from.is_some() && (to.is_none() || (mood.late && self.known(mood, value)))
    }

    fn late(&self, mood: &Mood, value: &Pair) -> bool {
        self.choosing(mood, value)
    }

    pub fn view(&self, mood: &Mood, value: &Pair) -> (i32, usize) {
        let many = self.months();
        if let Some(view) = mood.view.filter(|_| self.known(mood, value)) {
            return (view, mood.lead.unwrap_or_default().min(many as usize - 1));
        }
        let (from, to) = self.ends(self.held(mood, value));
        let usual = self.rules.today.map(|today| self.rules.clamp(today)).or(self.rules.min).or(self.rules.max);
        let start = from.or(to).or(usual).map_or(2026 * 12, Date::month_index);
        let inside = self.rules.today.filter(|today| from.zip(to).is_some_and(|(from, to)| *today >= from && *today <= to));
        let look = to.filter(|_| mood.late).or(inside).map_or(start, Date::month_index);
        let view = self.fit(if look - start < many { start } else { look - many + 1 });
        (view, (look - view).clamp(0, many - 1) as usize)
    }

    fn fit(&self, view: i32) -> i32 {
        let view = self.rules.max.map_or(view, |max| view.min(max.month_index() - self.months() + 1));
        self.rules.min.map_or(view, |min| view.max(min.month_index()))
    }

    pub fn length(&self, from: Date, to: Date) -> i64 {
        match self.p.count.as_deref() {
            Some("nights") => to.days() - from.days(),
            Some("workdays") => (0..=(to.days() - from.days()).min(3660)).map(|step| from.add_days(step)).filter(|date| date.weekday() < 5 && self.rules.open(*date)).count() as i64,
            _ => to.days() - from.days() + 1,
        }
    }

    pub fn counted(&self, many: i64) -> String {
        let (one, more) = match self.p.count.as_deref() {
            Some("nights") => ("night", "nights"),
            Some("workdays") => ("workday", "workdays"),
            _ => ("day", "days"),
        };
        super::plural(many.max(0) as usize, one, more)
    }

    fn start_fault(&self, date: Date) -> Option<String> {
        if let Some(why) = self.rules.why(date) {
            return Some(why.text(self.tongue));
        }
        self.starts.as_ref().is_some_and(|starts| !starts.open(date)).then(|| match &self.p.labels {
            Some(labels) => format!("{}: not on this day", labels.0),
            None => "A range cannot start on this day".into(),
        })
    }

    fn end_fault(&self, date: Date) -> Option<String> {
        let leaves = self.nights() && self.p.across == Some(false);
        if let Some(why) = self.rules.why(date).filter(|why| !(leaves && *why == Why::Closed)) {
            return Some(why.text(self.tongue));
        }
        self.ends.as_ref().is_some_and(|ends| !ends.open(date)).then(|| match &self.p.labels {
            Some(labels) => format!("{}: not on this day", labels.1),
            None => "A range cannot end on this day".into(),
        })
    }

    pub fn reach(&self, from: Date, until: Date) -> Reach {
        let wall = if self.p.across == Some(false) {
            (0..=(until.days() - from.days()).clamp(0, 3660)).map(|step| from.add_days(step)).find(|date| self.rules.why(*date) == Some(Why::Closed))
        } else {
            None
        };
        let base = whole(self.p.shortest).map_or(0, |least| least as i64);
        let least = self.least.iter().filter(|(when, _)| when.open(from)).map(|(_, many)| *many).fold(base, i64::max);
        Reach { from, wall, least }
    }

    pub fn far(&self, reach: &Reach, to: Date) -> Option<String> {
        if let Some(why) = self.end_fault(to) {
            return Some(why);
        }
        let many = self.length(reach.from, to);
        if self.nights() && many == 0 && !self.has("one_day") {
            return Some("Stay at least 1 night".into());
        }
        if reach.wall.is_some_and(|wall| wall < to || (wall == to && !self.nights())) {
            return Some("That runs over days that are not free".into());
        }
        if many < reach.least {
            return Some(format!("At least {}", self.counted(reach.least)));
        }
        let most = whole(self.p.longest).map(|most| most as i64);
        most.filter(|most| many > *most).map(|most| format!("At most {}", self.counted(most)))
    }

    pub fn fault(&self, (from, to): Span) -> Option<String> {
        self.start_fault(from).or_else(|| self.far(&self.reach(from, to), to)).or_else(|| {
            let fixed = whole(self.p.length).map(|many| many as i64).filter(|many| *many > 0)?;
            (self.length(from, to) != fixed).then(|| format!("Pick exactly {}", self.counted(fixed)))
        }).or_else(|| self.p.check.as_ref().and_then(|check| check(format!("{from},{to}"))))
    }

    pub fn single(&self, date: Date) -> Option<Span> {
        if let Some(many) = whole(self.p.length).filter(|many| *many > 0) {
            let mut to = date.add_days(many as i64 - i64::from(!self.nights()));
            if self.p.count.as_deref() == Some("workdays") {
                to = (0..3660).map(|step| date.add_days(step)).find(|to| self.length(date, *to) >= many as i64).unwrap_or(to);
            }
            return Some((date, to));
        }
        let (from, to) = match self.p.snap.as_deref() {
            Some("week") => week(date, self.first),
            Some("month") => month(date),
            _ => return None,
        };
        Some((self.rules.clamp(from), self.rules.clamp(to)))
    }

    fn drawn(&self, one: Date, two: Date) -> Span {
        let (from, to) = (one.min(two), one.max(two));
        if self.p.length.is_some() {
            return self.single(two).unwrap_or((from, to));
        }
        match (self.single(from), self.single(to)) {
            (Some(from), Some(to)) => (from.0, to.1),
            _ => (from, to),
        }
    }

    fn pulled(&self, pull: &Pull, ends: (Option<Date>, Option<Date>), at: Date) -> Span {
        match (pull.grip, ends) {
            (Grip::From, (_, Some(to))) => self.drawn(to, at),
            (Grip::To, (Some(from), _)) => self.drawn(from, at),
            (Grip::Move, (Some(from), Some(to))) => {
                let by = at.days() - pull.grab.days();
                (from.add_days(by), to.add_days(by))
            }
            _ => self.drawn(pull.grab, at),
        }
    }

    pub fn price(&self, date: Date) -> Option<f64> {
        self.prices.iter().rev().find(|price| price.hits(date)).map(|price| price.amount).filter(|_| self.rules.open(date))
    }

    fn total(&self, (from, to): Span) -> Option<(f64, i64)> {
        if self.prices.is_empty() {
            return None;
        }
        let many = to.days() - from.days() + i64::from(!self.nights());
        let sum = (0..many.min(3660)).map(|step| self.price(from.add_days(step))).sum::<Option<f64>>()?;
        (many > 0).then_some((sum, many))
    }

    fn cash(&self, amount: f64) -> String {
        money(amount, self.p.currency.as_deref().unwrap_or("$"))
    }

    fn best(&self, view: i32, now: Option<Span>) -> Option<(Span, f64)> {
        if !self.has("cheapest") || self.prices.is_empty() {
            return None;
        }
        let many = whole(self.p.length).or(whole(self.p.shortest)).unwrap_or(1).max(1) as i64;
        let days = now.map_or(many - i64::from(!self.nights()), |(from, to)| to.days() - from.days()).max(i64::from(self.nights()));
        let first = Date::month_start(view);
        let last = Date::month_start(view + self.months() - 1).month_end();
        let mut best: Option<(Span, f64)> = None;
        for from in (0..=last.days() - first.days()).map(|step| first.add_days(step)).filter(|from| self.rules.today.map_or(true, |today| *from >= today)) {
            let span = (from, from.add_days(days));
            if let Some((sum, _)) = self.total(span).filter(|(sum, _)| best.map_or(true, |(_, least)| *sum < least)) {
                if self.fault(span).is_none() {
                    best = Some((span, sum));
                }
            }
        }
        best
    }

    pub fn presets(&self) -> Vec<Preset> {
        let today = self.rules.today;
        let known = |name: &str, text: &str| Some(Preset { name: name.into(), span: wide(text, today, self.tongue, self.first)? });
        let mut out: Vec<Preset> = match self.p.presets.as_ref().filter(|presets| !presets.is_empty()) {
            Some(presets) => presets.iter().filter_map(|(name, when)| known(name, when)).collect(),
            None if self.has("quick") => today.map(quick_ranges).unwrap_or_default().into_iter().map(|(name, from, to)| Preset { name, span: (from, to) }).collect(),
            None => Vec::new(),
        };
        out.extend(self.p.ranges.iter().flat_map(Strs::iter).filter_map(|name| known(name, name)));
        if self.has("analytics") {
            out.extend(ANALYTICS.iter().filter_map(|name| known(name, name)));
        }
        out
    }

    fn preset_fault(&self, (from, to): Span) -> Option<String> {
        [from, to].into_iter().filter_map(|date| self.rules.why(date)).find(|why| *why != Why::Closed).map(|why| why.text(self.tongue)).or_else(|| self.fault((from, to)))
    }

    fn comparing(&self, mood: &Mood) -> usize {
        let told = self.p.compare.as_deref().and_then(|name| PAST.iter().position(|past| *past == name)).map_or(0, |at| at + 1);
        mood.compare.unwrap_or(told)
    }

    pub fn other(&self, mood: &Mood, span: Option<Span>) -> Option<Span> {
        match (self.compares(), self.comparing(mood)) {
            (true, 1) => span.map(|span| moved(span, -1, false)),
            (true, 2) => span.map(year_back),
            _ => None,
        }
    }

    fn flexed(&self, mood: &Mood) -> i64 {
        if !self.flexes() {
            return 0;
        }
        let told = whole(self.p.flex).map_or(0, |many| many as i64);
        mood.flex.map_or(told, |at| FLEX[at.min(FLEX.len() - 1)])
    }

    fn pattern(&self) -> &str {
        self.p.format.as_deref().unwrap_or(match self.tongue.order {
            "mdy" => "mmm d, yyyy",
            "ymd" => self.tongue.nice,
            _ => "d mmm yyyy",
        })
    }

    fn clock(&self, time: Time) -> String {
        time.write(self.has("ampm") || self.tongue.half, false)
    }

    fn text(&self, date: Date) -> String {
        self.tongue.write(date, self.pattern())
    }

    fn brief(&self, date: Date) -> String {
        let near = self.rules.today.map_or(true, |today| today.year == date.year);
        self.tongue.write(date, match (self.tongue.order, near) {
            ("mdy", true) => "ddd, mmm d",
            ("mdy", false) => "ddd, mmm d, yyyy",
            ("ymd", _) => self.tongue.nice,
            (_, true) => "ddd d mmm",
            _ => "ddd d mmm yyyy",
        })
    }

    pub fn words(&self, (from, to): Span) -> String {
        let many = self.counted(self.length(from, to));
        if from == to {
            return format!("{}, {many}", self.brief(from));
        }
        let to_word = if self.tongue.code.starts_with("en") { "to" } else { "–" };
        format!("{} {to_word} {}, {many}", self.brief(from), self.brief(to))
    }

    fn calm(mood: &mut Mood, why: Option<String>, deeds: &mut Deeds<Pair>) {
        mood.why = why;
        if mood.why.is_some() {
            mood.tick = mood.tick.wrapping_add(1);
            deeds.later.push((CALM, Act::Stay(Deed::Calm(mood.tick))));
        }
    }

    fn refuse(&self, mind: &mut Mind, why: String, deeds: &mut Deeds<Pair>) {
        mind.live = true;
        mind.stay.shakes = mind.stay.shakes.wrapping_add(1);
        mind.said.clone_from(&why);
        Kit::calm(&mut mind.stay, Some(why), deeds);
        deeds.tone = Some(220.0);
    }

    fn tell(tell: Option<&Tell>, text: String, deeds: &mut Deeds<Pair>) {
        if let Some(tell) = tell.map(Rc::clone) {
            deeds.call(move || tell(text));
        }
    }

    fn stamp(&self, date: Option<Date>, time: Time) -> String {
        match date {
            Some(date) if self.timed() => format!("{date}T{time}"),
            Some(date) => date.to_string(),
            None => String::new(),
        }
    }

    fn send(&self, mood: &Mood, pair: &Pair, deeds: &mut Deeds<Pair>) {
        let (from, to) = self.ends(pair);
        if from.is_some() == to.is_some() {
            Kit::tell(self.p.change.as_ref(), if from.is_some() { format!("{},{}", pair.0, pair.1) } else { String::new() }, deeds);
            if self.compares() {
                self.tell_other(mood, pair, deeds);
            }
        }
    }

    fn tell_other(&self, mood: &Mood, pair: &Pair, deeds: &mut Deeds<Pair>) {
        let text = self.other(mood, self.span(pair)).map_or(String::new(), |(from, to)| format!("{from},{to}"));
        Kit::tell(self.p.compared.as_ref(), text, deeds);
    }

    fn put(&self, mind: &mut Mind, value: &Pair, from: Option<Date>, to: Option<Date>, deeds: &mut Deeds<Pair>) {
        let times = self.times(&mind.stay, self.held(&mind.stay, value));
        let (view, lead) = self.view(&mind.stay, value);
        mind.live = true;
        let mood = &mut mind.stay;
        mood.times = [Some(times[0]), Some(times[1])];
        mood.view = Some(view);
        mood.lead = Some(lead);
        mood.late = from.is_some() && to.is_none();
        mood.hover = None;
        mood.why = None;
        mood.slip = None;
        mood.typed = None;
        let next = (self.stamp(from, times[0]), self.stamp(to, times[1]));
        mind.said = match (from, to) {
            (Some(from), Some(to)) => self.words((from, to)),
            (Some(from), None) => format!("{}. {}", self.tongue.long(from), self.prompt(true)),
            (None, Some(to)) => self.tongue.long(to),
            (None, None) => "Dates cleared".into(),
        };
        deeds.tone = Some(if to.is_some() { 880.0 } else { 660.0 });
        if self.has("confirm") {
            mind.stay.draft = Some(next);
        } else {
            self.send(&mind.stay, &next, deeds);
            deeds.value = Some(next);
        }
    }

    fn finish(&self, mind: &mut Mind, value: &Pair, span: Span, deeds: &mut Deeds<Pair>) {
        match self.fault(span) {
            Some(why) => self.refuse(mind, why, deeds),
            None => self.put(mind, value, Some(span.0), Some(span.1), deeds),
        }
    }

    fn prompt(&self, late: bool) -> String {
        match (&self.p.labels, late) {
            (Some(labels), false) => format!("{}: pick a day", labels.0),
            (Some(labels), true) => format!("{}: pick a day", labels.1),
            (None, _) if self.p.length.is_some() => "Pick the first day".into(),
            (None, _) if self.p.snap.is_some() => format!("Pick a {}", self.p.snap.as_deref().unwrap_or("week")),
            (None, false) => "Pick the first day".into(),
            (None, true) => "Now pick the last day".into(),
        }
    }

    pub fn day_fault(&self, mood: &Mood, value: &Pair, reach: Option<&Reach>, date: Date) -> Option<String> {
        if let Some((from, to)) = self.single(date) {
            return if self.p.length.is_some() { self.fault((from, to)) } else { self.rules.why(date).map(|why| why.text(self.tongue)) };
        }
        match reach.filter(|reach| self.choosing(mood, value) && date >= reach.from) {
            Some(reach) => self.far(reach, date),
            None => self.start_fault(date),
        }
    }

    pub fn closes(&self, mood: &Mood, date: Date) -> bool {
        mood.done == Some(date) && !self.stays()
    }

    fn day(&self, mind: &mut Mind, value: &Pair, date: Date, shift: bool, deeds: &mut Deeds<Pair>) {
        let ends = self.ends(self.held(&mind.stay, value));
        mind.stay.focus = Some(date);
        if let Some(span) = self.single(date) {
            let span = match ends {
                (Some(from), Some(to)) if shift && self.p.length.is_none() => (from.min(span.0), to.max(span.1)),
                _ => span,
            };
            return self.finish(mind, value, span, deeds);
        }
        match ends {
            (Some(from), to) if shift && !self.choosing(&mind.stay, value) => self.finish(mind, value, if date < from { (date, to.unwrap_or(from)) } else { (from, date) }, deeds),
            (Some(from), _) if self.choosing(&mind.stay, value) && date >= from => self.finish(mind, value, (from, date), deeds),
            (None, Some(to)) if date <= to => self.finish(mind, value, (date, to), deeds),
            _ => match self.start_fault(date) {
                Some(why) => self.refuse(mind, why, deeds),
                None => self.put(mind, value, Some(date), None, deeds),
            },
        }
    }

    fn over(&self, mind: &mut Mind, value: &Pair, date: Date, press: &Press, deeds: &mut Deeds<Pair>) {
        if press.buttons & 1 == 0 {
            if mind.stay.pull.is_some() {
                return self.release(mind, value, deeds);
            }
            mind.stay.press = None;
            let asks = self.choosing(&mind.stay, value) || self.single(date).is_some();
            mind.stay.hover = asks.then_some(date);
            return;
        }
        let ends = self.ends(self.held(&mind.stay, value));
        let Some(grab) = mind.stay.press else { return };
        mind.stay.edge = 0;
        if mind.stay.pull.is_none() && date != grab {
            let grip = match ends {
                (Some(from), Some(to)) if from != to && self.p.length.is_none() && grab == from => Grip::From,
                (Some(from), Some(to)) if from != to && self.p.length.is_none() && grab == to => Grip::To,
                (Some(from), Some(to)) if self.has("shift") && grab >= from && grab <= to => Grip::Move,
                _ => Grip::New,
            };
            mind.stay.pull = Some(Pull { grip, grab, at: grab, span: None });
        }
        if let Some(pull) = mind.stay.pull.clone().filter(|pull| pull.at != date) {
            let span = self.pulled(&pull, ends, date);
            let fault = self.fault(span);
            mind.live = true;
            mind.stay.pull = Some(Pull { at: date, span: if fault.is_none() { Some(span) } else { pull.span }, ..pull });
            Kit::calm(&mut mind.stay, fault, deeds);
        }
    }

    fn release(&self, mind: &mut Mind, value: &Pair, deeds: &mut Deeds<Pair>) {
        mind.stay.press = None;
        mind.stay.edge = 0;
        if let Some(pull) = mind.stay.pull.take() {
            mind.stay.skip = true;
            deeds.later.push((SETTLE, Act::Stay(Deed::Unskip)));
            match pull.span {
                Some(span) => {
                    mind.stay.focus = Some(pull.at);
                    self.finish(mind, value, span, deeds);
                }
                None if pull.at == pull.grab => {}
                None => {
                    let why = mind.stay.why.clone().unwrap_or_else(|| "That range is not possible".into());
                    self.refuse(mind, why, deeds);
                }
            }
        }
    }

    pub fn turn(&self, mood: &Mood, value: &Pair, by: i32) -> (Option<i32>, Option<usize>) {
        let (view, lead) = self.view(mood, value);
        let next = view + by;
        let open = if by < 0 { self.rules.month_open(next) } else { self.rules.max.map_or(true, |max| next + self.months() - 1 <= max.month_index() || (self.months() == 1 && next <= max.month_index())) };
        let nudge = lead as i32 + by.signum();
        (open.then_some(next), (0..self.months()).contains(&nudge).then_some(nudge as usize))
    }

    fn step(&self, mind: &mut Mind, value: &Pair, by: i32) {
        let (view, lead) = self.view(&mind.stay, value);
        let mood = &mut mind.stay;
        mood.way = if by < 0 { "prev" } else { "next" };
        if mood.level > 0 {
            mood.board += by * if mood.level == 1 { 12 } else { 144 };
            return;
        }
        let (next, nudge) = self.turn(mood, value, by);
        mood.view = Some(next.unwrap_or(view));
        mood.lead = Some(if next.is_some() { lead } else { nudge.unwrap_or(lead) });
        mood.focus = None;
    }

    fn day_key(&self, mind: &mut Mind, value: &Pair, date: Date, press: &Press, deeds: &mut Deeds<Pair>) {
        if press.key == "Delete" || press.key == "Backspace" {
            return self.act_on(mind, value, &Deed::Clear, press, deeds);
        }
        let Some(next) = walk(date, &press.key, press.shift, self.first, self.tongue.rtl()) else { return };
        let next = self.rules.clamp(next);
        let (view, _) = self.view(&mind.stay, value);
        let (many, at) = (self.months(), next.month_index());
        let moved = if at < view { at } else if at >= view + many { at - many + 1 } else { view };
        let asks = self.choosing(&mind.stay, value) || self.single(next).is_some();
        let mood = &mut mind.stay;
        if moved != view {
            mood.way = if moved < view { "prev" } else { "next" };
        }
        mood.view = Some(moved);
        mood.lead = Some((at - moved) as usize);
        mood.focus = Some(next);
        mood.hover = asks.then_some(next);
        deeds.focus = Some(self.day_id(next));
    }

    fn typed(&self, mind: &mut Mind, value: &Pair, late: bool, deeds: &mut Deeds<Pair>) -> bool {
        let Some((_, text)) = mind.stay.typed.clone().filter(|(half, _)| *half == late) else { return true };
        let (from, to) = self.ends(self.held(&mind.stay, value));
        let slip = |mind: &mut Mind, why: String| {
            mind.live = true;
            mind.stay.slip = Some(why);
            false
        };
        if text.trim().is_empty() {
            self.put(mind, value, if late { from } else { None }, if late { None } else { to }, deeds);
            mind.stay.view = None;
            return true;
        }
        let span = match phrase(&text, self.rules.today, self.tongue, self.first) {
            Some(span) => Some(span),
            None => {
                let Some(day) = read(&text, self.rules.today, self.tongue) else {
                    return slip(mind, format!("\"{}\" is not a date. Try {}", text.trim(), self.text(self.rules.today.unwrap_or(Date::new(2026, 12, 4)))));
                };
                match (self.single(day), late) {
                    (Some(span), _) => Some(span),
                    (None, false) => to.map(|to| (day, to)).filter(|span| span.0 <= span.1 && self.fault(*span).is_none()),
                    (None, true) => from.map(|from| (from.min(day), from.max(day))),
                }.or_else(|| {
                    let fault = if late { self.end_fault(day) } else { self.start_fault(day) };
                    match fault {
                        Some(why) => {
                            slip(mind, why);
                        }
                        None => {
                            self.put(mind, value, (!late).then_some(day), late.then_some(day), deeds);
                            mind.stay.view = None;
                        }
                    }
                    None
                })
            }
        };
        let Some(span) = span else { return mind.stay.slip.is_none() };
        if let Some(why) = self.fault(span) {
            return slip(mind, why);
        }
        self.put(mind, value, Some(span.0), Some(span.1), deeds);
        mind.stay.view = None;
        true
    }

    fn type_key(&self, mind: &mut Mind, value: &Pair, late: bool, press: &Press, deeds: &mut Deeds<Pair>) {
        let ends = self.ends(self.held(&mind.stay, value));
        match press.key.as_str() {
            "Enter" => {
                let typed = mind.stay.typed.is_some();
                if self.typed(mind, value, late, deeds) && typed && !late && mind.stay.late {
                    deeds.focus = Some(self.half_id(true));
                }
            }
            "Escape" => {
                mind.stay.typed = None;
                mind.stay.slip = None;
            }
            "ArrowUp" | "ArrowDown" if mind.stay.typed.is_none() => {
                let by = if press.key == "ArrowUp" { 1 } else { -1 } * if press.shift { 7 } else { 1 };
                let next = |date: Option<Date>| date.map(|date| self.rules.next_open(date.add_days(by), by < 0).unwrap_or(date));
                let (from, to) = if late { (ends.0, next(ends.1)) } else { (next(ends.0), ends.1) };
                match (from, to) {
                    (Some(from), Some(to)) if from <= to && self.fault((from, to)).is_none() => self.put(mind, value, Some(from), Some(to), deeds),
                    (Some(from), None) if !late && self.start_fault(from).is_none() => self.put(mind, value, Some(from), None, deeds),
                    _ => return,
                }
                mind.stay.view = None;
            }
            _ => {}
        }
    }

    fn half_id(&self, late: bool) -> String {
        if late { format!("{}-to", self.id) } else { self.id.clone() }
    }

    fn set_time(&self, mind: &mut Mind, value: &Pair, late: bool, time: Time, deeds: &mut Deeds<Pair>) {
        let held = self.held(&mind.stay, value).clone();
        let mut times = self.times(&mind.stay, &held);
        times[usize::from(late)] = time;
        let (from, to) = self.ends(&held);
        if from.is_some() && from == to && times[1] <= times[0] {
            return self.refuse(mind, "The end has to be later than the start".into(), deeds);
        }
        mind.stay.times = [Some(times[0]), Some(times[1])];
        mind.stay.why = None;
        let next = (self.stamp(from, times[0]), self.stamp(to, times[1]));
        mind.said = self.clock(time);
        if next == held {
            return;
        }
        if self.has("confirm") {
            mind.stay.draft = Some(next);
        } else {
            self.send(&mind.stay, &next, deeds);
            deeds.value = Some(next);
        }
    }

    fn time_out(&self, mind: &mut Mind, value: &Pair, late: bool, deeds: &mut Deeds<Pair>) {
        if let Some((_, text)) = mind.stay.clock.take() {
            match Time::read(&text) {
                Some(time) => self.set_time(mind, value, late, time, deeds),
                None => self.refuse(mind, "Type a time, like 9:30 or 3pm".into(), deeds),
            }
        }
    }

    fn time_step(&self, mind: &mut Mind, value: &Pair, late: bool, by: i32, deeds: &mut Deeds<Pair>) {
        self.time_out(mind, value, late, deeds);
        let step = whole(self.p.step).unwrap_or(30).clamp(1, 720) as i64 * 60;
        let held = deeds.value.as_ref().unwrap_or_else(|| self.held(&mind.stay, value)).clone();
        let now = i64::from(self.times(&mind.stay, &held)[usize::from(late)].seconds());
        let next = if by > 0 { now.div_euclid(step) * step + step } else { (now - 1).div_euclid(step) * step };
        self.set_time(mind, &held, late, Time::from_seconds(next), deeds);
    }

    fn rolled(&self, mood: &Mood) -> Option<Span> {
        let many = mood.roll.as_deref().unwrap_or("14").trim().parse::<u32>().ok().filter(|many| (1..=3660).contains(many))?;
        phrase(&format!("last {many} {}", UNITS[mood.unit.min(2)]), self.rules.today, self.tongue, self.first)
    }

    fn name_of(&self, span: Span) -> String {
        self.presets().into_iter().find(|preset| preset.span == span).map_or(String::new(), |preset| preset.name)
    }

    fn jump(&self, mind: &mut Mind, value: &Pair, span: Span, name: String, deeds: &mut Deeds<Pair>) {
        self.finish(mind, value, span, deeds);
        if mind.stay.why.is_none() {
            mind.stay.view = None;
            mind.stay.focus = None;
            mind.stay.way = "in";
            mind.stay.level = 0;
            Kit::tell(self.p.picked.as_ref(), name, deeds);
        }
    }

    fn act_on(&self, mind: &mut Mind, value: &Pair, deed: &Deed, press: &Press, deeds: &mut Deeds<Pair>) {
        match deed {
            Deed::Focus => deeds.focus = Some(self.id.clone()),
            Deed::Open(late) => {
                let whole = self.span(self.held(&mind.stay, value)).is_some();
                let turns = *late != self.choosing(&mind.stay, value);
                let mood = &mut mind.stay;
                mood.hold = mood.open && turns;
                mood.late = *late && whole;
                mood.done = None;
                if !mood.open {
                    mood.open = true;
                    mood.fresh = true;
                    mood.view = None;
                    mood.focus = None;
                    mood.level = 0;
                    mood.way = "";
                }
                mood.hover = None;
                mood.why = None;
            }
            Deed::Toggle => {
                let mood = &mut mind.stay;
                if mood.fresh {
                    mood.fresh = false;
                } else {
                    mood.open = false;
                    mood.shut = true;
                    mood.draft = None;
                    mood.hover = None;
                    mood.pull = None;
                    mood.press = None;
                    mood.clock = None;
                    mood.why = None;
                }
            }
            Deed::Half(late) => {
                let whole = self.span(self.held(&mind.stay, value)).is_some();
                mind.stay.late = *late && whole;
            }
            Deed::Type(late) => {
                mind.stay.typed = Some((*late, press.value.clone()));
                mind.stay.slip = None;
            }
            Deed::TypeKey(late) => self.type_key(mind, value, *late, press, deeds),
            Deed::TypeOut(late) => {
                self.typed(mind, value, *late, deeds);
            }
            Deed::Day(date) => {
                mind.stay.press = None;
                if mind.stay.skip {
                    mind.stay.skip = false;
                } else {
                    self.day(mind, value, *date, press.shift, deeds);
                    let now = deeds.value.as_ref().or(mind.stay.draft.as_ref()).and_then(|pair| self.span(pair));
                    mind.stay.done = now.filter(|(from, to)| mind.stay.why.is_none() && (from < to || self.single(*date).is_some())).map(|_| *date);
                }
            }
            Deed::Grab(date) => {
                mind.stay.press = (press.button == 0 && !press.shift).then_some(*date);
                mind.stay.skip = false;
                mind.stay.done = None;
            }
            Deed::Over(date) => self.over(mind, value, *date, press, deeds),
            Deed::Leave => {
                mind.stay.edge = 0;
                if mind.stay.pull.is_none() {
                    mind.stay.hover = None;
                }
            }
            Deed::Up => self.release(mind, value, deeds),
            Deed::Unskip => mind.stay.skip = false,
            Deed::Edge(by) => if mind.stay.press.is_some() && press.buttons & 1 == 1 {
                mind.stay.edge = *by;
                deeds.later.push((TURN / 2, Act::Stay(Deed::Turn(*by))));
            },
            Deed::Turn(by) => if mind.stay.edge == *by {
                self.step(mind, value, *by);
                deeds.later.push((TURN, Act::Stay(Deed::Turn(*by))));
            },
            Deed::DayKey(date) => self.day_key(mind, value, *date, press, deeds),
            Deed::Step(by) => {
                mind.live = true;
                self.step(mind, value, *by);
            }
            Deed::Level(level, at) => {
                let (view, _) = self.view(&mind.stay, value);
                let mood = &mut mind.stay;
                if mood.level == 0 {
                    mood.board = view + *at as i32;
                    mood.lead = Some(*at);
                    mood.view = Some(view);
                }
                mood.level = if mood.level == *level { 0 } else { *level };
                mood.way = "in";
            }
            Deed::Month(at) => {
                let (_, lead) = self.view(&mind.stay, value);
                let view = self.fit(at - lead as i32);
                let mood = &mut mind.stay;
                mood.view = Some(view);
                mood.lead = Some((at - view).clamp(0, self.months() - 1) as usize);
                mood.level = 0;
                mood.way = "in";
                let day = self.rules.clamp(Date::month_start(*at));
                mood.focus = Some(day);
                deeds.focus = Some(self.day_id(day));
            }
            Deed::Year(year) => {
                let mood = &mut mind.stay;
                mood.board = year * 12 + mood.board.rem_euclid(12);
                mood.level = 1;
                mood.way = "in";
                deeds.focus = Some(format!("{}-m{}", self.id, mood.board));
            }
            Deed::MonthKey(at) | Deed::YearKey(at) => {
                let by = match press.key.as_str() {
                    "ArrowLeft" => -1,
                    "ArrowRight" => 1,
                    "ArrowUp" => -3,
                    "ArrowDown" => 3,
                    _ => return,
                };
                let next = at + if self.tongue.rtl() && by % 3 != 0 { -by } else { by };
                let years = matches!(deed, Deed::YearKey(_));
                if if years { self.rules.year_open(next) } else { self.rules.month_open(next) } {
                    let mood = &mut mind.stay;
                    let before = mood.board;
                    mood.board = if years { next * 12 + mood.board.rem_euclid(12) } else { next };
                    mood.way = if mood.board < before { "prev" } else { "next" };
                    deeds.focus = Some(format!("{}-{}{next}", self.id, if years { "y" } else { "m" }));
                }
            }
            Deed::Preset(at) => if let Some(preset) = self.presets().into_iter().nth(*at) {
                self.jump(mind, value, preset.span, preset.name, deeds);
            },
            Deed::Best => {
                let (view, _) = self.view(&mind.stay, value);
                let now = self.span(self.held(&mind.stay, value));
                if let Some((span, _)) = self.best(view, now) {
                    self.jump(mind, value, span, String::new(), deeds);
                }
            }
            Deed::Clear => {
                mind.stay.level = 0;
                self.put(mind, value, None, None, deeds);
                mind.stay.focus = None;
            }
            Deed::Apply => if let Some(next) = mind.stay.draft.take() {
                if self.span(&next).is_some() || next.0.is_empty() {
                    self.send(&mind.stay, &next, deeds);
                    if let Some(span) = self.span(&next) {
                        let name = self.name_of(span);
                        Kit::tell(self.p.picked.as_ref(), name, deeds);
                    }
                    deeds.value = Some(next);
                } else {
                    mind.stay.draft = Some(next);
                    self.refuse(mind, self.prompt(true), deeds);
                }
            },
            Deed::Cancel => {
                mind.stay.draft = None;
                mind.stay.hover = None;
                mind.stay.why = None;
            }
            Deed::Shift(by) => if let Some(span) = self.span(self.held(&mind.stay, value)) {
                let next = moved(span, *by, self.nights());
                self.finish(mind, value, next, deeds);
                mind.stay.view = None;
                mind.stay.way = if *by < 0 { "prev" } else { "next" };
                if let Some(next) = mind.stay.draft.take() {
                    self.send(&mind.stay, &next, deeds);
                    deeds.value = Some(next);
                }
            },
            Deed::Flex(at) => {
                mind.live = true;
                mind.stay.flex = Some(*at);
                Kit::tell(self.p.flexed.as_ref(), FLEX[(*at).min(3)].to_string(), deeds);
            }
            Deed::Compare(at) => {
                mind.live = true;
                mind.stay.compare = Some(*at);
                let held = self.held(&mind.stay, value).clone();
                self.tell_other(&mind.stay, &held, deeds);
            }
            Deed::Clock(late) => mind.stay.clock = Some((*late, press.value.clone())),
            Deed::ClockKey(late) => match press.key.as_str() {
                "Enter" => self.time_out(mind, value, *late, deeds),
                "ArrowUp" => self.time_step(mind, value, *late, 1, deeds),
                "ArrowDown" => self.time_step(mind, value, *late, -1, deeds),
                _ => {}
            },
            Deed::ClockOut(late) => self.time_out(mind, value, *late, deeds),
            Deed::ClockStep(late, by) => self.time_step(mind, value, *late, *by, deeds),
            Deed::Roll => mind.stay.roll = Some(press.value.clone()),
            Deed::RollUnit(at) => mind.stay.unit = *at,
            Deed::RollKey => if press.key == "Enter" {
                self.act_on(mind, value, &Deed::RollGo, press, deeds);
            },
            Deed::RollGo => match self.rolled(&mind.stay) {
                Some(span) => {
                    let name = format!("Last {} {}", mind.stay.roll.as_deref().unwrap_or("14").trim(), UNITS[mind.stay.unit.min(2)]);
                    self.jump(mind, value, span, name, deeds);
                }
                None => self.refuse(mind, "Type a number, like 14".into(), deeds),
            },
            Deed::Calm(tick) => if *tick == mind.stay.tick {
                mind.stay.why = None;
            },
        }
    }
}

impl Engine for Kit {
    type Value = Pair;

    fn act(&self, mind: &mut Mind, value: &Pair, act: &Act, press: &Press) -> Deeds<Pair> {
        let mut deeds = Deeds::default();
        let Act::Stay(deed) = act else {
            return deeds;
        };
        if !self.known(&mind.stay, value) {
            mind.stay.view = None;
            mind.stay.late = false;
            mind.stay.seen = Some(value.clone());
        }
        let free = matches!(deed, Deed::Focus | Deed::Open(_) | Deed::Toggle | Deed::Step(_) | Deed::Level(..) |Deed::Month(_) | Deed::Year(_) | Deed::MonthKey(_) | Deed::YearKey(_) | Deed::DayKey(_) | Deed::Unskip | Deed::Calm(_));
        if !self.frozen() || (free && press.key != "Delete" && press.key != "Backspace") {
            self.act_on(mind, value, deed, press, &mut deeds);
        }
        if let Some(next) = &deeds.value {
            mind.stay.seen = Some(next.clone());
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Pair, slots: Slots<N>) -> Part<N> {
        self.paint(mind, value, slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Stay(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &Pair) -> String {
        format!("{}\n{}", value.0, value.1)
    }

    fn load(&self, _: &mut Mind, text: &str) -> Pair {
        let (from, to) = text.split_once('\n').unwrap_or((text, ""));
        let known = |text: &str| if moment(text).0.is_some() { text.to_string() } else { String::new() };
        (known(from), known(to))
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

#[macro_export]
macro_rules! daterange {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let (__from, __to): (State<::std::string::String>, State<::std::string::String>) = $b;
        $crate::__daterange!($p __from __to [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let (__one, __two) = $p.first();
        let __from: State<::std::string::String> = state(__one);
        let __to: State<::std::string::String> = state(__two);
        $crate::__daterange!($p __from __to [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start daterange Stay; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start daterange Stay; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __daterange {
    ($p:ident $from:ident $to:ident [$($a:tt)*]) => {{
        $crate::__today!($p);
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["change"]);
        $crate::__tick_run!(@with $crate::kit::stay::Kit, $crate::kit::Stay<Node>, $p, move || ($from.get(), $to.get()), move |(__one, __two): (::std::string::String, ::std::string::String)| {
            if $from.get() != __one {
                $from.set(__one.clone());
            }
            if $to.get() != __two {
                $to.set(__two.clone());
            }
            if !__one.is_empty() && !__two.is_empty() {
                $crate::__pk_fire!(__caught, "change", ::std::format!("{},{}", __one, __two));
            }
        }, __attrs)
    }};
}
