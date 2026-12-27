use crate::kit::picker::Date;
use crate::kit::when::{read, Rules, Tongue};
use crate::Strs;

pub type Span = (Date, Date);

const SPLITS: [&str; 9] = [" to ", " until ", " till ", " through ", " – ", " — ", " - ", " → ", ".."];

fn sorted(from: Date, to: Date) -> Span {
    if from <= to { (from, to) } else { (to, from) }
}

pub fn week(date: Date, first: u32) -> Span {
    let start = date.add_days(-i64::from((date.weekday() + 7 - first) % 7));
    (start, start.add_days(6))
}

pub fn month(date: Date) -> Span {
    let start = Date::month_start(date.month_index());
    (start, start.month_end())
}

fn quarter(date: Date) -> Span {
    let start = Date::month_start(date.month_index() - (date.month as i32 - 1) % 3);
    (start, start.add_months(2).month_end())
}

fn year(year: i32) -> Span {
    (Date::new(year, 1, 1), Date::new(year, 12, 31))
}

fn count(word: &str) -> Option<i32> {
    let small = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    small.iter().position(|name| *name == word).map(|at| at as i32 + 1).or_else(|| word.parse().ok()).filter(|count| (1..=3660).contains(count))
}

fn back(today: Date, count: i32, unit: &str) -> Option<Date> {
    Some(match unit.trim_end_matches('s') {
        "day" | "d" | "night" => today.add_days(1 - i64::from(count)),
        "week" | "w" => today.add_days(1 - i64::from(count) * 7),
        "month" | "m" => today.add_months(-count).add_days(1),
        "quarter" => today.add_months(count * -3).add_days(1),
        "year" | "y" => today.add_months(count * -12).add_days(1),
        _ => return None,
    })
}

fn ahead(today: Date, count: i32, unit: &str) -> Option<Date> {
    Some(match unit.trim_end_matches('s') {
        "day" | "d" => today.add_days(i64::from(count) - 1),
        "night" => today.add_days(i64::from(count)),
        "week" | "w" => today.add_days(i64::from(count) * 7 - 1),
        "month" | "m" => today.add_months(count).add_days(-1),
        "quarter" => today.add_months(count * 3).add_days(-1),
        "year" | "y" => today.add_months(count * 12).add_days(-1),
        _ => return None,
    })
}

fn named(words: &[&str], today: Date, first: u32) -> Option<Span> {
    let step = |unit: &str, by: i32| {
        Some(match unit {
            "week" => week(today.add_days(i64::from(by) * 7), first),
            "weekend" => {
                let saturday = today.add_days(5 - i64::from(today.weekday()) + i64::from(by) * 7);
                (saturday, saturday.add_days(1))
            }
            "month" => month(Date::month_start(today.month_index() + by)),
            "quarter" => quarter(Date::month_start(today.month_index() + by * 3)),
            "year" => year(today.year + by),
            _ => return None,
        })
    };
    match *words {
        ["today"] => Some((today, today)),
        ["yesterday"] => Some((today.add_days(-1), today.add_days(-1))),
        ["tomorrow"] => Some((today.add_days(1), today.add_days(1))),
        ["this", unit] => step(unit, 0),
        ["next", unit] => step(unit, 1),
        ["last" | "previous" | "past", unit] => step(unit, -1),
        ["weekend"] => step("weekend", 0),
        ["last" | "previous" | "past", many, unit] => Some((back(today, count(many)?, unit)?, today)),
        ["next", many, unit] => Some((today, ahead(today, count(many)?, unit)?)),
        ["week", "to", "date"] | ["wtd"] => Some((week(today, first).0, today)),
        ["month", "to", "date"] | ["mtd"] => Some((month(today).0, today)),
        ["quarter", "to", "date"] | ["qtd"] => Some((quarter(today).0, today)),
        ["year", "to", "date"] | ["ytd"] => Some((year(today.year).0, today)),
        ["q1" | "q2" | "q3" | "q4"] | ["q1" | "q2" | "q3" | "q4", _] => {
            let at = words[0][1..].parse::<i32>().ok()? - 1;
            let of = words.get(1).map_or(Some(today.year), |text| text.parse().ok().filter(|year| (1000..=9999).contains(year)))?;
            Some(quarter(Date::month_start(of * 12 + at * 3)))
        }
        [many, unit] => Some((today, ahead(today, count(many)?, unit)?)),
        _ => None,
    }
}

fn pair(left: &str, right: &str, today: Date, tongue: &Tongue) -> Option<Span> {
    let bare = |text: &str| !text.is_empty() && text.chars().all(|letter| letter.is_ascii_digit());
    if bare(left) && !bare(right) {
        let to = read(right, Some(today), tongue)?;
        let from = read(left, Some(to), tongue)?;
        return Some(sorted(if from > to { from.add_months(-1) } else { from }, to));
    }
    let from = read(left, Some(today), tongue)?;
    let mut to = read(right, Some(if bare(right) { from } else { today }), tongue)?;
    let told = |text: &str| text.split(|letter: char| !letter.is_ascii_digit()).any(|run| run.len() == 4);
    if to < from && !told(right) {
        to = if bare(right) { to.add_months(1) } else { to.add_months(12 * (from.year - to.year)) };
        if to < from {
            to = to.add_months(12);
        }
    }
    Some(sorted(from, to))
}

pub fn phrase(text: &str, today: Option<Date>, tongue: &Tongue, first: u32) -> Option<Span> {
    let text = text.trim().to_lowercase();
    if text.is_empty() || text.len() > 90 {
        return None;
    }
    if let Some(span) = Date::resolve_range(&text, today) {
        return Some(span);
    }
    let today = today?;
    let words: Vec<&str> = text.split_whitespace().collect();
    if let Some(span) = named(&words, today, first) {
        return Some(span);
    }
    SPLITS.iter().find_map(|split| {
        let (left, right) = text.split_once(split)?;
        pair(left.trim(), right.trim(), today, tongue)
    })
}

pub fn wide(text: &str, today: Option<Date>, tongue: &Tongue, first: u32) -> Option<Span> {
    phrase(text, today, tongue, first).or_else(|| read(text, today, tongue).map(|day| (day, day)))
}

pub fn moved((from, to): Span, by: i32, night: bool) -> Span {
    if from.day == 1 && to == to.month_end() {
        let months = to.month_index() - from.month_index() + 1;
        let start = Date::month_start(from.month_index() + months * by);
        return (start, start.add_months(months - 1).month_end());
    }
    let days = (to.days() - from.days() + i64::from(!night)).max(1) * i64::from(by);
    (from.add_days(days), to.add_days(days))
}

pub fn year_back((from, to): Span) -> Span {
    if from.day == 1 && to == to.month_end() {
        return (from.add_months(-12), Date::month_start(to.month_index() - 12).month_end());
    }
    (from.add_months(-12), to.add_months(-12))
}

pub struct Priced {
    when: Option<Rules>,
    pub amount: f64,
}

impl Priced {
    pub fn hits(&self, date: Date) -> bool {
        self.when.as_ref().map_or(true, |rules| rules.open(date))
    }
}

pub fn amounts(list: Option<&Strs>, today: Option<Date>) -> Vec<Priced> {
    let one = |line: &String| {
        let (when, amount) = line.split_once('=')?;
        let number: String = amount.chars().filter(|letter| letter.is_ascii_digit() || *letter == '.').collect();
        let when = when.trim();
        let every = when == "*" || when.eq_ignore_ascii_case("all");
        Some(Priced { when: (!every).then(|| Rules::new(today, None, None, None, Some(&Strs::from([when])))), amount: number.parse().ok()? })
    };
    list.map(|list| list.iter().filter_map(one).collect()).unwrap_or_default()
}

pub fn money(amount: f64, currency: &str) -> String {
    let cents = (amount * 100.0).round() as i64;
    let mut whole = (cents / 100).to_string();
    let mut at = whole.len();
    while at > 3 {
        at -= 3;
        whole.insert(at, ',');
    }
    if cents % 100 != 0 {
        whole.push_str(&format!(".{:02}", cents % 100));
    }
    if currency.starts_with(' ') { format!("{whole}{currency}") } else { format!("{currency}{whole}") }
}
