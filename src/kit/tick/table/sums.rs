use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use super::column::{TableColumn, Hold};
use crate::kit::picker::Date;
use crate::kit::tick::stat::figure::round;
use crate::kit::when::{self, Time};

pub const MANY: usize = 500;
pub const PAGE: usize = 100;
pub const TALL: usize = 20;
const FEW: usize = 24;

pub type Sorts = Vec<(usize, bool)>;

pub fn amount(text: &str, comma: bool) -> Option<f64> {
    let text = text.trim();
    let below = text.starts_with('(') && text.ends_with(')') || text.trim_start_matches(|letter: char| !letter.is_ascii_digit() && !matches!(letter, '-' | '\u{2212}')).starts_with(['-', '\u{2212}']);
    let start = text.find(|letter: char| letter.is_ascii_digit())?;
    let start = if text[..start].ends_with('.') { start - 1 } else { start };
    let body = &text[start..];
    let end = body.find(|letter: char| !letter.is_ascii_digit() && !matches!(letter, '.' | ',' | '\'' | '\u{2019}' | ' ' | '\u{a0}' | '\u{202f}')).unwrap_or(body.len());
    let (digits, rest) = body.split_at(end);
    let digits: String = digits.trim_end().chars().filter(|letter| letter.is_ascii_digit() || matches!(letter, '.' | ',')).collect();
    let digits = digits.trim_end_matches(['.', ',']);
    let point = match (digits.rfind('.'), digits.rfind(',')) {
        (Some(dot), Some(mark)) => Some(dot.max(mark)),
        (Some(dot), None) if comma && digits.len() - dot == 4 || digits.matches('.').count() > 1 => None,
        (Some(dot), None) => Some(dot),
        (None, Some(mark)) if digits.matches(',').count() == 1 && (comma || digits.len() - mark != 4) => Some(mark),
        _ => None,
    };
    let clean: String = digits.char_indices().filter_map(|(at, letter)| if letter.is_ascii_digit() { Some(letter) } else if Some(at) == point { Some('.') } else { None }).collect();
    let unit = rest.trim_start();
    let scale = match unit.chars().next() {
        Some(letter) if !unit[letter.len_utf8()..].starts_with(char::is_alphabetic) => match letter {
            'k' | 'K' => 1e3,
            'M' => 1e6,
            'B' => 1e9,
            _ => 1.0,
        },
        _ => 1.0,
    };
    clean.parse::<f64>().ok().map(|value| if below { -value * scale } else { value * scale })
}

pub fn plain_number(text: &str) -> Option<f64> {
    let text = text.trim();
    let starts = text.chars().next().is_some_and(|letter| letter.is_ascii_digit() || matches!(letter, '-' | '+' | '$' | '€' | '£' | '¥' | '₹' | '.'));
    if !starts {
        return None;
    }
    text.chars().filter(|letter| letter.is_ascii_digit() || matches!(letter, '.' | '-')).collect::<String>().parse().ok()
}

pub fn natural(one: &str, two: &str) -> Ordering {
    let (mut a, mut b) = (one.chars().peekable(), two.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |side: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(digit) = side.peek().copied().filter(char::is_ascii_digit) {
                        digits.push(digit);
                        side.next();
                    }
                    digits
                };
                let (x, y) = (run(&mut a), run(&mut b));
                let (left, right) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                let way = left.len().cmp(&right.len()).then_with(|| left.cmp(right));
                if way != Ordering::Equal {
                    return way;
                }
            }
            (Some(x), Some(y)) if x == y => {
                a.next();
                b.next();
            }
            (Some(x), Some(y)) => return x.cmp(&y),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    Number(f64),
    Text(String),
    Nothing,
}

impl Key {
    fn against(&self, other: &Key, up: bool) -> Ordering {
        let turn = |way: Ordering| if up { way } else { way.reverse() };
        match (self, other) {
            (Key::Nothing, Key::Nothing) => Ordering::Equal,
            (Key::Nothing, _) => Ordering::Greater,
            (_, Key::Nothing) => Ordering::Less,
            (Key::Number(x), Key::Number(y)) => turn(x.total_cmp(y)),
            (Key::Number(_), Key::Text(_)) => turn(Ordering::Less),
            (Key::Text(_), Key::Number(_)) => turn(Ordering::Greater),
            (Key::Text(x), Key::Text(y)) => turn(natural(x, y)),
        }
    }
}

pub fn yes(text: &str) -> bool {
    matches!(text.trim().to_lowercase().as_str(), "yes" | "true" | "1" | "on" | "y" | "✓" | "✔")
}

pub fn day(text: &str, today: Option<Date>) -> Option<Date> {
    let text = text.trim();
    let head = text.get(..10).unwrap_or(text);
    Date::parse(head).or_else(|| when::read(text, today, when::tongue(None)))
}

fn moment(text: &str, today: Option<Date>) -> Option<f64> {
    let date = day(text, today)?;
    let time = text.trim().get(11..).and_then(|rest| Time::parse(rest.trim_end_matches('Z').split(['+', '.']).next().unwrap_or(rest))).map_or(0, Time::seconds);
    Some(date.days() as f64 * 86_400.0 + f64::from(time))
}

pub fn list(text: &str) -> Vec<&str> {
    text.split([',', ';']).map(str::trim).filter(|one| !one.is_empty()).collect()
}

pub fn dots(text: &str) -> Vec<f64> {
    text.split(|letter: char| letter.is_whitespace() || matches!(letter, ',' | ';')).filter_map(|one| one.parse::<f64>().ok()).filter(|one| one.is_finite()).collect()
}

pub fn parts(text: &str) -> Vec<&str> {
    text.split(" | ").map(str::trim).filter(|one| !one.is_empty()).collect()
}

pub fn first(text: &str) -> &str {
    text.split(" | ").next().unwrap_or_default().trim()
}

pub fn value(column: &TableColumn, text: &str, today: Option<Date>) -> Option<f64> {
    if text.trim().is_empty() {
        return None;
    }
    match column.hold {
        Hold::Plain => plain_number(text),
        Hold::Date | Hold::Ago => moment(text, today),
        Hold::Bool => Some(f64::from(u8::from(yes(text)))),
        Hold::Spark => dots(text).last().copied(),
        hold if hold.counts() => amount(first(text), column.comma()),
        _ => None,
    }
}

pub fn key(column: &TableColumn, text: &str, today: Option<Date>) -> Key {
    let shown = first(text);
    if shown.is_empty() || matches!(shown, "—" | "–" | "-") {
        return Key::Nothing;
    }
    if !column.choices.is_empty() {
        if let Some(at) = column.choices.iter().position(|choice| choice.eq_ignore_ascii_case(shown)) {
            return Key::Number(at as f64);
        }
    }
    value(column, text, today).map_or_else(|| Key::Text(shown.to_lowercase()), Key::Number)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    Any(Vec<String>),
    Between(Option<f64>, Option<f64>),
    Days(Option<Date>, Option<Date>),
    Words(How, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Has,
    Lacks,
    Is,
    Starts,
    Ends,
    Empty,
    Filled,
}

impl How {
    pub const ALL: [(How, &'static str, &'static str); 7] = [
        (How::Has, "~", "contains"),
        (How::Lacks, "!~", "does not contain"),
        (How::Is, "=", "is"),
        (How::Starts, "^", "starts with"),
        (How::Ends, "$", "ends with"),
        (How::Empty, "!", "is empty"),
        (How::Filled, "*", "is not empty"),
    ];

    pub fn say(self) -> &'static str {
        How::ALL.iter().find(|(how, ..)| *how == self).map_or("", |(.., say)| say)
    }

    pub fn alone(self) -> bool {
        matches!(self, How::Empty | How::Filled)
    }
}

pub fn bare(number: f64) -> String {
    let near = round(number, 6);
    format!("{near}")
}

impl Rule {
    pub fn read(column: &TableColumn, text: &str, today: Option<Date>) -> Option<Rule> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        match column.sieve(&[]) {
            Sieve::Range => {
                if let Some((low, high)) = text.split_once("..") {
                    let (low, high) = (amount(low, column.comma()), amount(high, column.comma()));
                    return (low.is_some() || high.is_some()).then_some(Rule::Between(low, high));
                }
                let number = amount(text, column.comma())?;
                Some(match text.chars().next() {
                    Some('>') => Rule::Between(Some(number), None),
                    Some('<') => Rule::Between(None, Some(number)),
                    _ => Rule::Between(Some(number), Some(number)),
                })
            }
            Sieve::Days => {
                let (low, high) = text.split_once("..").unwrap_or((text, text));
                let (low, high) = (day(low, today), day(high, today));
                (low.is_some() || high.is_some()).then_some(Rule::Days(low, high))
            }
            _ => {
                let marked = [How::Lacks, How::Has, How::Is, How::Starts, How::Ends, How::Empty, How::Filled].into_iter().find_map(|how| {
                    let mark = How::ALL.iter().find(|(known, ..)| *known == how)?.1;
                    let rest = text.strip_prefix(mark)?;
                    (!how.alone() || rest.is_empty()).then(|| Rule::Words(how, rest.trim().to_string()))
                });
                marked.or_else(|| {
                    if column.hold == Hold::Plain && column.sift.as_deref() == Some("text") {
                        return Some(Rule::Words(How::Has, text.to_string()));
                    }
                    let cut = if text.contains('|') { '|' } else { ',' };
                    Some(Rule::Any(text.split(cut).map(|one| one.trim().to_string()).filter(|one| !one.is_empty()).collect()))
                })
            }
        }
    }

    pub fn write(&self) -> String {
        let date = |date: &Option<Date>| date.map(iso).unwrap_or_default();
        let number = |number: &Option<f64>| number.map(bare).unwrap_or_default();
        match self {
            Rule::Any(all) => all.join("|"),
            Rule::Between(low, high) => format!("{}..{}", number(low), number(high)),
            Rule::Days(low, high) => format!("{}..{}", date(low), date(high)),
            Rule::Words(how, text) => format!("{}{text}", How::ALL.iter().find(|(known, ..)| known == how).map_or("~", |(_, mark, _)| mark)),
        }
    }

    pub fn idle(&self) -> bool {
        match self {
            Rule::Any(all) => all.is_empty(),
            Rule::Between(low, high) => low.is_none() && high.is_none(),
            Rule::Days(low, high) => low.is_none() && high.is_none(),
            Rule::Words(how, text) => !how.alone() && text.trim().is_empty(),
        }
    }

    pub fn fits(&self, column: &TableColumn, text: &str, today: Option<Date>) -> bool {
        match self {
            Rule::Any(all) => {
                let own = facets(column, text);
                all.iter().any(|want| own.iter().any(|have| have.eq_ignore_ascii_case(want)))
            }
            Rule::Between(low, high) => value(column, text, today).is_some_and(|value| low.map_or(true, |low| value >= low) && high.map_or(true, |high| value <= high)),
            Rule::Days(low, high) => day(text, today).filter(|_| !text.trim().is_empty()).is_some_and(|date| low.map_or(true, |low| date >= low) && high.map_or(true, |high| date <= high)),
            Rule::Words(how, typed) => {
                let (have, typed) = (first(text).to_lowercase(), typed.trim().to_lowercase());
                if typed.is_empty() && !how.alone() {
                    return true;
                }
                match how {
                    How::Has => have.contains(&typed),
                    How::Lacks => !have.contains(&typed),
                    How::Is => have == typed,
                    How::Starts => have.starts_with(&typed),
                    How::Ends => have.ends_with(&typed),
                    How::Empty => have.is_empty(),
                    How::Filled => !have.is_empty(),
                }
            }
        }
    }
}

pub fn iso(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sieve {
    Pick,
    Range,
    Days,
    Words,
}

pub fn few(values: &[&str]) -> bool {
    let mut seen: Vec<&str> = Vec::new();
    for value in values.iter().filter(|value| !value.is_empty()) {
        if !seen.contains(value) {
            seen.push(value);
        }
        if seen.len() > FEW {
            return false;
        }
    }
    values.len() < 6 || seen.len() * 2 <= values.len() + 4
}

pub fn facets(column: &TableColumn, text: &str) -> Vec<String> {
    match column.hold {
        Hold::Tags => list(text).into_iter().map(Into::into).collect(),
        Hold::Bool => vec![if yes(text) { "Yes" } else { "No" }.into()],
        _ => Some(first(text)).filter(|text| !text.is_empty()).map(Into::into).into_iter().collect(),
    }
}

pub fn counted(column: &TableColumn, texts: &[&str]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = column.choices.iter().map(|choice| (choice.clone(), 0)).collect();
    let mut seats: HashMap<String, usize> = out.iter().enumerate().map(|(at, (name, _))| (name.to_lowercase(), at)).collect();
    for text in texts {
        for name in facets(column, text) {
            let at = *seats.entry(name.to_lowercase()).or_insert(out.len());
            match out.get_mut(at) {
                Some((_, count)) => *count += 1,
                None => out.push((name, 1)),
            }
        }
    }
    if column.choices.is_empty() {
        out.sort_by(|(one, a), (two, b)| b.cmp(a).then_with(|| natural(&one.to_lowercase(), &two.to_lowercase())));
    }
    out
}

pub struct Ask<'a> {
    pub columns: &'a [TableColumn],
    pub today: Option<Date>,
    pub query: &'a str,
    pub sifts: &'a [(usize, Rule)],
    pub sorts: &'a [(usize, bool)],
}

fn cell(row: &[String], at: usize) -> &str {
    row.get(at).map_or("", String::as_str)
}

impl Ask<'_> {
    pub fn sifted(&self, rows: &[Vec<String>], but: Option<usize>) -> Vec<usize> {
        (0..rows.len())
            .filter(|at| {
                self.sifts.iter().all(|(column, rule)| Some(*column) == but || rule.idle() || self.columns.get(*column).map_or(true, |own| rule.fits(own, cell(&rows[*at], *column), self.today)))
            })
            .collect()
    }

    pub fn found(&self, rows: &[Vec<String>], mut left: Vec<usize>) -> Vec<usize> {
        let typed = self.query.trim().to_lowercase();
        if typed.is_empty() {
            return left;
        }
        let hay: Vec<(usize, Vec<String>)> = left
            .iter()
            .map(|at| {
                let cells = rows[*at].iter().enumerate().flat_map(|(place, text)| {
                    let own = self.columns.get(place);
                    let shown = own.filter(|column| column.hold.counts() || matches!(column.hold, Hold::Date)).map(|column| column.write(text, self.today).to_lowercase());
                    let hidden = own.is_some_and(|column| matches!(column.hold, Hold::Spark | Hold::Image));
                    [(!hidden).then(|| text.to_lowercase()), shown].into_iter().flatten()
                });
                (*at, cells.collect())
            })
            .collect();
        left = hay.iter().filter(|(_, cells)| cells.iter().any(|cell| cell.contains(&typed))).map(|(at, _)| *at).collect();
        if left.is_empty() {
            let words: Vec<&str> = typed.split_whitespace().collect();
            left = hay.iter().filter(|(_, cells)| words.iter().all(|word| cells.iter().any(|cell| cell.contains(word)))).map(|(at, _)| *at).collect();
        }
        left
    }

    pub fn sorted(&self, rows: &[Vec<String>], left: Vec<usize>) -> Vec<usize> {
        let sorts: Vec<(usize, bool)> = self.sorts.iter().copied().filter(|(column, _)| *column < self.columns.len()).collect();
        if sorts.is_empty() {
            return left;
        }
        let mut keyed: Vec<(Vec<Key>, usize)> = left.into_iter().map(|at| (sorts.iter().map(|(column, _)| key(&self.columns[*column], cell(&rows[at], *column), self.today)).collect(), at)).collect();
        keyed.sort_by(|(one, _), (two, _)| one.iter().zip(two).zip(&sorts).map(|((x, y), (_, up))| x.against(y, *up)).find(|way| *way != Ordering::Equal).unwrap_or(Ordering::Equal));
        keyed.into_iter().map(|(_, at)| at).collect()
    }

    pub fn order(&self, rows: &[Vec<String>]) -> Vec<usize> {
        self.sorted(rows, self.found(rows, self.sifted(rows, None)))
    }
}

pub fn total(column: &TableColumn, how: &str, texts: &[&str], today: Option<Date>) -> Option<f64> {
    let filled = || texts.iter().filter(|text| !text.trim().is_empty());
    match how {
        "count" => return Some(filled().count() as f64),
        "distinct" | "unique" => return Some(filled().map(|text| first(text).to_lowercase()).collect::<HashSet<_>>().len() as f64),
        "yes" => return Some(filled().filter(|text| yes(text)).count() as f64),
        _ => {}
    }
    let mut values: Vec<f64> = texts.iter().filter_map(|text| value(column, text, today)).collect();
    if values.is_empty() {
        return None;
    }
    let sum = round(values.iter().sum::<f64>(), 9);
    match how {
        "avg" | "average" | "mean" => Some(sum / values.len() as f64),
        "min" | "low" => values.into_iter().reduce(f64::min),
        "max" | "high" => values.into_iter().reduce(f64::max),
        "median" => {
            values.sort_by(f64::total_cmp);
            let half = values.len() / 2;
            Some(if values.len() % 2 == 0 { (values[half - 1] + values[half]) / 2.0 } else { values[half] })
        }
        _ => Some(sum),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leaf {
    pub from: usize,
    pub to: usize,
    pub page: usize,
    pub pages: usize,
    pub total: usize,
    pub size: Option<usize>,
}

pub fn leaf(total: usize, size: Option<usize>, page: usize) -> Leaf {
    let size = size.filter(|size| *size > 0);
    let per = size.unwrap_or(total).max(1);
    let pages = (total / per + usize::from(total % per > 0)).max(1);
    let page = page.clamp(1, pages);
    let from = (page - 1) * per;
    Leaf { from, to: (from + per).min(total), page, pages, total, size }
}

pub fn steps(page: usize, pages: usize) -> Vec<Option<usize>> {
    if pages <= 7 {
        return (1..=pages).map(Some).collect();
    }
    let (low, high) = if page <= 4 { (2, 5) } else if page + 3 >= pages { (pages - 4, pages - 1) } else { (page - 1, page + 1) };
    let mut out = vec![Some(1)];
    if low > 2 {
        out.push(None);
    }
    out.extend((low..=high).map(Some));
    if high + 1 < pages {
        out.push(None);
    }
    out.push(Some(pages));
    out
}

pub fn tree(rows: &[Vec<String>], ids: &[String], under: usize, order: &[usize], folded: &[String]) -> Vec<(usize, usize, usize)> {
    let place: HashMap<&str, usize> = ids.iter().enumerate().map(|(at, id)| (id.as_str(), at)).collect();
    let mut below: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut tops = Vec::new();
    let there: HashSet<usize> = order.iter().copied().collect();
    let above = |at: usize| place.get(first(cell(&rows[at], under))).copied().filter(|above| there.contains(above));
    let circles = |at: usize| {
        let mut now = above(at);
        for _ in 0..order.len() {
            match now {
                Some(next) if next == at => return true,
                Some(next) => now = above(next),
                None => return false,
            }
        }
        true
    };
    for at in order {
        match above(*at).filter(|_| !circles(*at)) {
            Some(above) => below.entry(above).or_default().push(*at),
            None => tops.push(*at),
        }
    }
    let mut out = Vec::with_capacity(order.len());
    let mut stack: Vec<(usize, usize)> = tops.into_iter().rev().map(|at| (at, 0)).collect();
    while let Some((at, depth)) = stack.pop() {
        let kids = below.remove(&at).unwrap_or_default();
        out.push((at, depth, kids.len()));
        if !folded.contains(&ids[at]) {
            stack.extend(kids.into_iter().rev().map(|kid| (kid, depth + 1)));
        }
    }
    out
}

pub fn names(rows: &[Vec<String>], by: Option<usize>, free: bool) -> Vec<String> {
    let count = |at: usize| at.to_string();
    let Some(by) = by.or((!free).then_some(0)) else { return (0..rows.len()).map(count).collect() };
    let mut seen = HashSet::with_capacity(rows.len());
    let texts: Vec<String> = rows.iter().map(|row| first(cell(row, by)).to_string()).collect();
    if texts.iter().all(|text| !text.is_empty() && seen.insert(text.as_str())) {
        texts
    } else {
        (0..rows.len()).map(count).collect()
    }
}

pub fn histogram(values: &[f64], bars: usize) -> Option<(f64, f64, Vec<usize>)> {
    let low = values.iter().copied().reduce(f64::min)?;
    let high = values.iter().copied().reduce(f64::max)?;
    if high <= low {
        return None;
    }
    let mut out = vec![0; bars];
    for value in values {
        let at = ((value - low) / (high - low) * bars as f64) as usize;
        out[at.min(bars - 1)] += 1;
    }
    Some((low, high, out))
}

pub fn csv(head: &[String], rows: &[Vec<String>]) -> String {
    let guard = |text: &String| {
        let risky = text.starts_with(['=', '@', '\t', '\r']) || text.starts_with(['+', '-']) && amount(text, false).is_none();
        let text = if risky { format!("'{text}") } else { text.clone() };
        if text.contains([',', '"', '\n', '\r']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text }
    };
    let line = |cells: &[String]| cells.iter().map(guard).collect::<Vec<_>>().join(",");
    let mut out = line(head);
    for row in rows {
        out.push('\n');
        out.push_str(&line(row));
    }
    out
}

pub fn moved(mut seats: Vec<usize>, from: usize, to: usize, after: bool) -> Vec<usize> {
    if from == to {
        return seats;
    }
    seats.retain(|seat| *seat != from);
    let at = seats.iter().position(|seat| *seat == to).map_or(seats.len(), |at| at + usize::from(after));
    seats.insert(at, from);
    seats
}
