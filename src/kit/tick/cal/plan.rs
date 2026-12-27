use std::rc::Rc;

use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::when::Time;
use crate::{Choose, Color, Visual};

pub const DAY: i64 = 1440;
const MOST_REPEATS: usize = 800;

pub type Planned = Rc<dyn Fn(CalEvent)>;
pub type Saved = Rc<dyn Fn(Vec<CalEvent>)>;

pub fn heard(tell: impl Fn(CalEvent) + 'static) -> Planned {
    Rc::new(tell)
}

pub fn saved(tell: impl Fn(Vec<CalEvent>) + 'static) -> Saved {
    Rc::new(tell)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalEvent {
    pub id: String,
    pub title: String,
    pub when: String,
    pub color: Option<Color>,
    pub group: String,
    pub place: String,
    pub note: String,
    pub person: String,
    pub link: String,
    pub icon: Option<Visual>,
    pub every: String,
    pub until: String,
    pub locked: bool,
}

pub fn calevent(title: impl Into<String>, when: impl Into<String>) -> CalEvent {
    CalEvent { title: title.into(), when: when.into(), ..CalEvent::default() }
}

macro_rules! texts {
    ($($name:ident)*) => {
        $(pub fn $name(mut self, text: impl Into<String>) -> CalEvent {
            self.$name = text.into();
            self
        })*
    };
}

impl CalEvent {
    texts!(id group place note person link every until);

    pub fn color(mut self, color: impl Choose<Color>) -> CalEvent {
        self.color = color.choose().or(self.color);
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> CalEvent {
        self.icon = Some(icon.into());
        self
    }

    pub fn locked(mut self) -> CalEvent {
        self.locked = true;
        self
    }

    pub fn hue(&self) -> Option<&'static str> {
        self.color.map(hue)
    }

    pub fn when(&self, today: Option<Date>) -> Option<When> {
        When::parse(&self.when, today)
    }
}

impl<T: Into<String>, W: Into<String>> From<(T, W)> for CalEvent {
    fn from((title, when): (T, W)) -> CalEvent {
        calevent(title, when)
    }
}

impl<T: Into<String>, W: Into<String>, C: AsRef<str>> From<(T, W, C)> for CalEvent {
    fn from((title, when, color): (T, W, C)) -> CalEvent {
        CalEvent { color: Color::parse(color.as_ref()), ..calevent(title, when) }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Events(pub Vec<CalEvent>);

impl<T: Into<CalEvent>, const N: usize> From<[T; N]> for Events {
    fn from(items: [T; N]) -> Events {
        Events(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<CalEvent>> From<Vec<T>> for Events {
    fn from(items: Vec<T>) -> Events {
        Events(items.into_iter().map(Into::into).collect())
    }
}

impl Events {
    pub fn named(mut self) -> Vec<CalEvent> {
        for at in 0..self.0.len() {
            if self.0[at].id.is_empty() {
                let base = format!("{}@{}", self.0[at].title, self.0[at].when);
                let twins = self.0[..at].iter().filter(|one| one.id == base || one.id.starts_with(&format!("{base}#"))).count();
                self.0[at].id = if twins == 0 { base } else { format!("{base}#{twins}") };
            }
        }
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    pub from: i64,
    pub to: i64,
    pub timed: bool,
}

fn minute(time: Time) -> i64 {
    i64::from(time.hour * 60 + time.minute)
}

pub fn clock(minute: i64) -> Time {
    Time::from_seconds(minute * 60)
}

impl When {
    pub fn days(from: Date, to: Date) -> When {
        let (from, to) = if from <= to { (from, to) } else { (to, from) };
        When { from: from.days() * DAY, to: (to.days() + 1) * DAY, timed: false }
    }

    pub fn timed(day: Date, start: i64, end: i64) -> When {
        let from = day.days() * DAY + start;
        When { from, to: (day.days() * DAY + end).max(from + 5), timed: true }
    }

    pub fn parse(text: &str, today: Option<Date>) -> Option<When> {
        let half = |text: &str| -> (Option<Date>, Option<Time>) {
            let text = text.trim().replace('T', " ");
            match text.split_once(' ') {
                Some((day, time)) => (Date::resolve(day, today), Time::read(time)),
                None if text.contains(':') => (None, Time::read(&text)),
                None => (Date::resolve(&text, today), None),
            }
        };
        let (first, last) = text.split_once("..").map_or((text, None), |(first, last)| (first, Some(last)));
        let (Some(day), start) = half(first) else {
            return None;
        };
        let (last_day, end) = last.map_or((None, None), half);
        let to_day = last_day.unwrap_or(day);
        Some(match (start, end) {
            (Some(start), Some(end)) => {
                let from = day.days() * DAY + minute(start);
                let mut to = to_day.days() * DAY + minute(end);
                if to <= from {
                    to += DAY;
                }
                When { from, to: to.max(from + 5), timed: true }
            }
            (Some(start), None) if last_day.is_none() => When::timed(day, minute(start), minute(start) + 60),
            _ => When::days(day, to_day),
        })
    }

    pub fn first(self) -> Date {
        Date::from_days(self.from.div_euclid(DAY))
    }

    pub fn last(self) -> Date {
        Date::from_days((self.to - 1).max(self.from).div_euclid(DAY))
    }

    pub fn start(self) -> i64 {
        self.from.rem_euclid(DAY)
    }

    pub fn long(self) -> bool {
        !self.timed || self.to - self.from >= DAY
    }

    pub fn bar(self) -> bool {
        self.long() || self.first() != self.last()
    }

    pub fn write(self) -> String {
        let (first, last) = (self.first(), self.last());
        if !self.timed {
            return if first == last { first.to_string() } else { format!("{first}..{last}") };
        }
        let end = Date::from_days(self.to.div_euclid(DAY));
        if first == last {
            return format!("{first} {}..{}", clock(self.from), clock(self.to));
        }
        format!("{first} {}..{end} {}", clock(self.from), clock(self.to))
    }

    pub fn shift(self, days: i64, minutes: i64) -> When {
        let by = days * DAY + if self.timed { minutes } else { 0 };
        When { from: self.from + by, to: self.to + by, ..self }
    }

    pub fn stretch(self, days: i64, minutes: i64, least: i64) -> When {
        let (by, least) = if self.timed { (days * DAY + minutes, least) } else { (days * DAY, DAY) };
        When { to: (self.to + by).max(self.from + least), ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub at: usize,
    pub when: When,
}

pub fn spots(events: &[CalEvent], today: Option<Date>, from: Date, to: Date) -> Vec<Spot> {
    let (low, high) = (from.days() * DAY, (to.days() + 1) * DAY);
    let mut out = Vec::new();
    for (at, event) in events.iter().enumerate() {
        let Some(when) = event.when(today) else {
            continue;
        };
        let every = event.every.trim();
        if every.is_empty() {
            if when.from < high && when.to > low {
                out.push(Spot { at, when });
            }
            continue;
        }
        let end = Date::resolve(event.until.trim(), None).map_or(high, |until| ((until.days() + 1) * DAY).min(high));
        let first = when.first();
        let skip = |unit: i64| ((low - when.to).max(0) / (unit * DAY)).max(0);
        let (unit, months, start) = match every {
            "week" => (7, 0, skip(7)),
            "2 weeks" => (14, 0, skip(14)),
            "month" => (0, 1, i64::from((from.month_index() - first.month_index() - 1).max(0))),
            "year" => (0, 12, i64::from((from.year - first.year - 1).max(0))),
            _ => (1, 0, skip(1)),
        };
        for step in (start..).take(MOST_REPEATS) {
            let day = if months == 0 { first.add_days(step * unit) } else { first.add_months(step as i32 * months) };
            let one = when.shift(day.days() - first.days(), 0);
            if one.from >= end {
                break;
            }
            let rest = every == "weekday" && day.weekday() >= 5;
            let missing = months != 0 && day.day != first.day;
            if one.to > low && !rest && !missing {
                out.push(Spot { at, when: one });
            }
        }
    }
    out.sort_by_key(|spot| (spot.when.first(), !spot.when.bar(), std::cmp::Reverse(spot.when.last()), spot.when.from, spot.at));
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    pub spot: Spot,
    pub lane: usize,
    pub col: usize,
    pub span: usize,
    pub before: bool,
    pub after: bool,
}

pub fn lanes(spots: &[Spot], week: &[Date]) -> Vec<Lane> {
    let (Some(&first), Some(&last)) = (week.first(), week.last()) else {
        return Vec::new();
    };
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let mut out = Vec::new();
    for spot in spots {
        let (from, to) = (spot.when.first(), spot.when.last());
        if from > last || to < first {
            continue;
        }
        let col = (from.max(first).days() - first.days()) as usize;
        let end = (to.min(last).days() - first.days()) as usize;
        let lane = taken.iter().position(|row| !row[col..=end].contains(&true)).unwrap_or_else(|| {
            taken.push(vec![false; week.len()]);
            taken.len() - 1
        });
        taken[lane][col..=end].fill(true);
        out.push(Lane { spot: *spot, lane, col, span: end - col + 1, before: from < first, after: to > last });
    }
    out
}

pub fn pack(items: &[(i64, i64)]) -> Vec<(usize, usize, usize)> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&at| (items[at].0, std::cmp::Reverse(items[at].1)));
    let mut out = vec![(0, 1, 1); items.len()];
    let mut group: Vec<usize> = Vec::new();
    let mut edge = i64::MIN;
    let close = |group: &mut Vec<usize>, out: &mut Vec<(usize, usize, usize)>| {
        let cols = group.iter().map(|&at| out[at].0 + 1).max().unwrap_or(1);
        for &at in group.iter() {
            let (mine, col) = (items[at], out[at].0);
            let next = group.iter().filter(|&&other| out[other].0 > col && items[other].0 < mine.1 && items[other].1 > mine.0).map(|&other| out[other].0).min().unwrap_or(cols);
            out[at] = (col, next - col, cols);
        }
        group.clear();
    };
    for at in order {
        let (from, to) = items[at];
        if from >= edge {
            close(&mut group, &mut out);
        }
        let col = (0..).find(|col| !group.iter().any(|&other| out[other].0 == *col && items[other].1 > from)).unwrap_or_default();
        out[at].0 = col;
        group.push(at);
        edge = edge.max(to);
    }
    close(&mut group, &mut out);
    out
}
