use crate::kit::picker::Date;
use crate::kit::when::{Time, Tongue, Word};

const DAY: i64 = 1440;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fine {
    Year,
    Month,
    Day,
    Minute,
    Clock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    pub at: i64,
    pub fine: Fine,
}

impl When {
    pub fn read(text: &str) -> Option<When> {
        let text = text.trim();
        let day = |date: Date, fine: Fine| When { at: date.days() * DAY, fine };
        if text.len() == 4 {
            if let Ok(year) = text.parse::<i32>() {
                return Some(day(Date::new(year, 1, 1), Fine::Year));
            }
        }
        if text.len() == 7 && text.contains('-') {
            return Date::parse_month(text).map(|month| day(Date::month_start(month), Fine::Month));
        }
        let head = text.get(..10).and_then(Date::parse);
        let Some(date) = head else {
            return Time::read(text).map(|time| When { at: i64::from(time.seconds() / 60), fine: Fine::Clock });
        };
        let clock: String = text.get(11..).unwrap_or_default().chars().take_while(|letter| letter.is_ascii_digit() || *letter == ':').collect();
        match Time::parse(&clock) {
            Some(time) => Some(When { at: date.days() * DAY + i64::from(time.seconds() / 60), fine: Fine::Minute }),
            None => Some(day(date, Fine::Day)),
        }
    }

    pub fn dated(&self) -> bool {
        self.fine != Fine::Clock
    }

    pub fn date(&self) -> Date {
        Date::from_days(self.at.div_euclid(DAY))
    }

    pub fn day(&self) -> i64 {
        self.at.div_euclid(DAY)
    }

    pub fn minute(&self) -> i64 {
        self.at.rem_euclid(DAY)
    }

    pub fn end(&self) -> i64 {
        let date = self.date();
        match self.fine {
            Fine::Year => Date::new(date.year + 1, 1, 1).days() * DAY,
            Fine::Month => date.add_months(1).days() * DAY,
            Fine::Day => self.at + DAY,
            Fine::Minute | Fine::Clock => self.at,
        }
    }

    pub fn clock(&self, tongue: &Tongue) -> String {
        Time::from_seconds(self.at.rem_euclid(DAY) * 60).write(tongue.half, false)
    }

    pub fn write(&self, tongue: &Tongue, pattern: Option<&str>) -> String {
        let date = self.date();
        match self.fine {
            Fine::Clock => self.clock(tongue),
            Fine::Year => date.year.to_string(),
            Fine::Month => tongue.title(date.month_index()),
            _ => {
                let usual = match tongue.order {
                    "mdy" => "mmm d, yyyy",
                    "ymd" => "yyyy-mm-dd",
                    _ => "d mmm yyyy",
                };
                let day = tongue.write(date, pattern.unwrap_or(usual));
                if self.fine == Fine::Minute { format!("{day}, {}", self.clock(tongue)) } else { day }
            }
        }
    }

    pub fn iso(&self) -> String {
        let date = self.date();
        match self.fine {
            Fine::Year => format!("{:04}", date.year),
            Fine::Month => format!("{:04}-{:02}", date.year, date.month),
            Fine::Day => format!("{:04}-{:02}-{:02}", date.year, date.month, date.day),
            Fine::Minute => format!("{:04}-{:02}-{:02}T{}", date.year, date.month, date.day, Time::from_seconds(self.minute() * 60)),
            Fine::Clock => Time::from_seconds(self.minute() * 60).to_string(),
        }
    }

    pub fn ago(&self, now: &When, tongue: &Tongue) -> Option<String> {
        if !self.dated() || !now.dated() || matches!(self.fine, Fine::Year | Fine::Month) {
            return None;
        }
        let days = self.day() - now.day();
        let close = self.fine == Fine::Minute && now.fine == Fine::Minute;
        let far = self.at - now.at;
        let english = tongue.code.starts_with("en");
        if close && far.abs() < DAY && english {
            if far.abs() < 1 {
                return Some("just now".into());
            }
            return Some(toward(&spell(far.abs()), far));
        }
        match days {
            0 => return Some(tongue.word(Word::Today).into()),
            -1 => return Some(tongue.word(Word::Yesterday).into()),
            1 => return Some(tongue.word(Word::Tomorrow).into()),
            _ => {}
        }
        english.then(|| toward(&spell(days.abs() * DAY), days))
    }
}

fn toward(text: &str, way: i64) -> String {
    if way < 0 { format!("{text} ago") } else { format!("in {text}") }
}

fn spell(minutes: i64) -> String {
    let days = minutes / DAY;
    let (count, unit) = match minutes {
        _ if minutes < 60 => (minutes.max(1), "minute"),
        _ if minutes < DAY => (minutes / 60, "hour"),
        _ if days < 14 => (days, "day"),
        _ if days < 60 => (days / 7, "week"),
        _ if days < 730 => (((days as f64) / 30.44).round() as i64, "month"),
        _ => (((days as f64) / 365.25).round() as i64, "year"),
    };
    format!("{count} {unit}{}", if count == 1 { "" } else { "s" })
}

pub fn gap(before: &When, after: &When) -> Option<String> {
    let far = after.day() - before.day();
    (before.dated() && after.dated() && far.abs() > 1).then(|| format!("{} {}", spell(far.abs() * DAY), if far > 0 { "later" } else { "earlier" }))
}

pub fn lasted(from: &When, until: Option<&When>, now: Option<&When>) -> Option<String> {
    let end = until.map(When::end).or_else(|| now.map(|now| now.at))?;
    let minutes = end - from.at;
    if minutes <= 0 {
        return None;
    }
    let days = minutes / DAY;
    if days < 60 {
        return Some(spell(minutes));
    }
    let months = ((days as f64) / 30.44).round() as i64;
    let (years, months) = (months / 12, months % 12);
    let one = |count: i64, unit: &str| (count > 0).then(|| format!("{count} {unit}"));
    Some([one(years, "yr"), one(months, "mo")].into_iter().flatten().collect::<Vec<_>>().join(" "))
}

pub fn heading(by: &str, when: &When, now: Option<&When>, tongue: &Tongue) -> Option<String> {
    if !when.dated() {
        return None;
    }
    let date = when.date();
    Some(match by.trim().to_lowercase().as_str() {
        "year" => date.year.to_string(),
        "quarter" => format!("Q{} {}", date.month.div_ceil(3), date.year),
        "month" => tongue.title(date.month_index()),
        "week" => format!("{} {}, {}", tongue.word(Word::Week), date.week(), date.year),
        _ => match now.map(|now| when.day() - now.day()) {
            Some(0) => tongue.word(Word::Today).into(),
            Some(-1) => tongue.word(Word::Yesterday).into(),
            Some(1) => tongue.word(Word::Tomorrow).into(),
            _ => tongue.long(date),
        },
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub at: f64,
    pub wide: f64,
    pub text: String,
    pub sub: Option<String>,
}

pub const ZOOMS: [&str; 3] = ["Months", "Weeks", "Days"];

pub fn window(spans: &[(i64, i64)], now: Option<i64>) -> Option<(i64, i64)> {
    let first = spans.iter().map(|span| span.0).min()?;
    let last = spans.iter().map(|span| span.1).max()?;
    let near = now.filter(|now| *now >= first - 31 * DAY && *now <= last + 31 * DAY);
    let (first, last) = (first.min(near.unwrap_or(first)), last.max(near.map_or(last, |now| now + DAY)));
    let (from, to) = (first.div_euclid(DAY), (last + DAY - 1).div_euclid(DAY));
    if to - from > 45 {
        let start = Date::from_days(from);
        let end = Date::from_days(to - 1);
        return Some((Date::month_start(start.month_index()).days(), Date::month_start(end.month_index() + 1).days()));
    }
    let monday = |day: i64| day - i64::from(Date::from_days(day).weekday());
    Some((monday(from), monday(to - 1) + 7))
}

pub fn marks(level: usize, from: i64, to: i64, tongue: &Tongue) -> Vec<Mark> {
    let whole = (to - from).max(1) as f64;
    let mut out = Vec::new();
    let mut day = from;
    while day < to {
        let date = Date::from_days(day);
        let (next, text, sub) = match level {
            0 => {
                let next = Date::month_start(date.month_index() + 1).days();
                let year = (date.month == 1 || day == from).then(|| date.year.to_string());
                (next, tongue.short_month(date.month).to_string(), year)
            }
            1 => {
                let next = day + 7 - i64::from(date.weekday());
                (next, tongue.write(date, if tongue.order == "mdy" { "mmm d" } else { "d mmm" }), None)
            }
            _ => (day + 1, date.day.to_string(), Some(tongue.short_day(date.weekday()).chars().next().unwrap_or(' ').to_string())),
        };
        let next = next.min(to);
        out.push(Mark { at: (day - from) as f64 / whole * 100.0, wide: (next - day) as f64 / whole * 100.0, text, sub });
        day = next;
    }
    out
}

pub fn columns(spans: &[(i64, i64)]) -> Vec<(usize, usize)> {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.sort_by_key(|at| (spans[*at].0, -spans[*at].1));
    let mut out = vec![(0, 1); spans.len()];
    let mut bunch: Vec<usize> = Vec::new();
    let mut ends: Vec<i64> = Vec::new();
    let mut last = i64::MIN;
    let close = |bunch: &mut Vec<usize>, ends: &mut Vec<i64>, out: &mut Vec<(usize, usize)>| {
        for at in bunch.drain(..) {
            out[at].1 = ends.len().max(1);
        }
        ends.clear();
    };
    for at in order {
        let (start, end) = spans[at];
        if start >= last {
            close(&mut bunch, &mut ends, &mut out);
        }
        let free = ends.iter().position(|busy| *busy <= start);
        let column = free.unwrap_or(ends.len());
        match free {
            Some(column) => ends[column] = end,
            None => ends.push(end),
        }
        out[at].0 = column;
        bunch.push(at);
        last = last.max(end);
    }
    close(&mut bunch, &mut ends, &mut out);
    out
}
