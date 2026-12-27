use super::Part;
use crate::kit::picker::Date;
use crate::kit::tick::part;
use crate::kit::when::Time;
use crate::kit::{grouped, number};

pub struct Figure {
    pub shown: String,
    pub said: String,
}

pub fn compact(value: f64) -> String {
    const UNITS: [(f64, &str); 4] = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "k")];
    let far = value.abs();
    let Some((size, unit)) = UNITS.iter().find(|(size, _)| far >= *size) else { return plain(value) };
    let part = far / size;
    let part = if part < 100.0 { (part * 10.0).floor() / 10.0 } else { part.floor() };
    format!("{}{}{unit}", if value < 0.0 { "\u{2212}" } else { "" }, number(part))
}

pub fn plain(value: f64) -> String {
    let far = value.abs();
    let text = if far.fract() == 0.0 { grouped(far) } else { number(far) };
    if value < 0.0 { format!("\u{2212}{text}") } else { text }
}

pub fn counted(value: f64, max: Option<f64>, short: bool) -> Figure {
    let shown = match max {
        Some(max) if value > max => format!("{}+", if short { compact(max) } else { plain(max) }),
        _ if short => compact(value),
        _ => plain(value),
    };
    Figure { shown, said: plain(value) }
}

pub fn changed(value: f64, unit: &str) -> Figure {
    let (sign, word) = if value > 0.0 { ("+", "up ") } else if value < 0.0 { ("\u{2212}", "down ") } else { ("", "no change, ") };
    let far = plain(value.abs());
    Figure { shown: format!("{sign}{far}{unit}"), said: format!("{word}{far}{unit}") }
}

pub fn clock(left: i64) -> Figure {
    let left = left.max(0);
    let (days, hours, minutes, seconds) = (left / 86_400, left / 3600 % 24, left / 60 % 60, left % 60);
    let shown = match (days, hours) {
        (0, 0) => format!("{minutes}:{seconds:02}"),
        (0, _) => format!("{hours}:{minutes:02}:{seconds:02}"),
        _ => format!("{days}d {hours:02}h"),
    };
    let unit = |count: i64, name: &str| (count > 0).then(|| format!("{count} {name}{}", if count == 1 { "" } else { "s" }));
    let said: Vec<String> = [unit(days, "day"), unit(hours, "hour"), unit(minutes, "minute").filter(|_| days == 0)].into_iter().flatten().collect();
    Figure { shown, said: if said.is_empty() { "less than a minute".into() } else { said.join(" ") } }
}

fn moment(text: &str) -> Option<i64> {
    let (day, time) = text.trim().split_once(['T', ' ']).unwrap_or((text.trim(), "00:00"));
    Some(Date::parse(day)?.days() * 86_400 + i64::from(Time::parse(time)?.seconds()))
}

fn shifted(text: &str) -> Option<(&str, i64)> {
    let text = text.trim();
    if let Some(text) = text.strip_suffix(['Z', 'z']) {
        return Some((text, 0));
    }
    let at = text.rfind(['+', '-']).filter(|at| *at > 10)?;
    let shift = Time::parse(&text[at + 1..])?;
    let seconds = i64::from(shift.seconds());
    Some((&text[..at], if text[at..].starts_with('-') { -seconds } else { seconds }))
}

pub fn until(text: &str, now: f64, day: &str, time: &str) -> i64 {
    let universal = (now / 1000.0).floor() as i64;
    match shifted(text) {
        Some((text, shift)) => moment(text).map_or(0, |at| at - shift - universal),
        None => moment(text).map_or(0, |at| at - moment(&format!("{day} {time}")).unwrap_or(universal)),
    }
}

pub fn cells<N>(shown: &str) -> Part<N> {
    let all = shown.chars().rev().map(|letter| match letter.to_digit(10) {
        Some(digit) => part("span", "ot-bd-d").set("data-n", digit.to_string()),
        None => part("span", "").say(if letter == ' ' { "\u{a0}".to_string() } else { letter.to_string() }),
    });
    part("span", "ot-bd-n").set("aria-hidden", "true").all(all)
}
