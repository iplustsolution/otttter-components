use super::column::{Hold, TableColumn};
use super::live::Deed;
use super::sums::{self, dots, first, list, parts, value, yes};
use super::{button, drawing, icon, text};
use crate::kit::chart::curve;
use crate::kit::form::found;
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::tick::badge::words;
use crate::kit::tick::face::flag_of;
use crate::kit::tick::{part, Kid, Part};
use crate::kit::{initials, number};
use crate::{icons, Color, Visual};

pub const TICK: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.4 8.6l3 3 6.2-7\"/></svg>";
const STAR: &str = "M8 1.6l1.95 4 4.4.62-3.2 3.08.78 4.38L8 11.6l-3.93 2.08.78-4.38-3.2-3.08 4.4-.62z";
const TAGS: usize = 3;

pub struct Ink<'a> {
    pub needle: &'a str,
    pub today: Option<Date>,
    pub peak: Option<f64>,
    pub fresh: Option<&'a str>,
    pub live: bool,
}

pub fn hits<N>(words: &str, needle: &str) -> Vec<Kid<N>> {
    let mut out = Vec::new();
    let mut rest = words;
    while let Some((from, to)) = found(rest, needle) {
        if from > 0 {
            out.push(Kid::Text(rest[..from].into()));
        }
        out.push(part("mark", "ot-tb-hit").say(&rest[from..to]).into());
        rest = &rest[to..];
    }
    if !rest.is_empty() || out.is_empty() {
        out.push(Kid::Text(rest.into()));
    }
    out
}

pub fn safe(url: &str) -> Option<String> {
    let url = url.trim();
    let low = url.to_lowercase();
    if url.is_empty() || url.chars().any(char::is_control) {
        return None;
    }
    if ["http://", "https://", "mailto:", "tel:", "/", "#", "?", "./", "../"].iter().any(|start| low.starts_with(start)) {
        return Some(url.into());
    }
    let head = low.split(['/', '?', '#']).next().unwrap_or_default();
    (head.contains('.') && !head.contains(':') && !head.contains(' ')).then(|| format!("https://{url}"))
}

fn color_of(column: &TableColumn, words: &str) -> Option<String> {
    column.tone(words).map(|name| hue(Color::from(name)).to_string())
}

pub fn status_hue(column: &TableColumn, words: &str) -> String {
    color_of(column, words).unwrap_or_else(|| hue(words::state(first(words)).color.unwrap_or_default()).into())
}

pub fn status<N>(column: &TableColumn, words: &str, needle: &str) -> Part<N> {
    let kind = words::state(words);
    let mark = kind.icon.filter(|_| column.tone(words).is_none());
    let lead = match mark {
        Some(mark) => icon("", mark),
        None => part("span", "ot-tb-dot").set("aria-hidden", "true"),
    };
    part("span", "ot-tb-flag").set("data-hue", status_hue(column, words)).when(kind.dashed, "data-dashed", "").when(kind.live, "data-live", "").add(lead).add(part("span", "").all(hits(&kind.text, needle)))
}

pub fn face<N>(name: &str, picture: Option<&str>) -> Part<N> {
    let round = part("span", "ot-tb-face").set("data-hue", hue(Color::from_text(name))).set("aria-hidden", "true").say(initials(name));
    match picture.and_then(safe) {
        Some(src) => round.add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async")),
        None => round,
    }
}

fn person<N>(words: &str, needle: &str) -> Part<N> {
    let all = parts(words);
    let name = all.first().copied().unwrap_or_default();
    let shot = |one: &str| one.starts_with(['/', '.']) || one.starts_with("http");
    let picture = all.iter().skip(1).copied().find(|one| shot(one));
    let below = all.iter().skip(1).copied().find(|one| !shot(one));
    let who = part("span", "ot-tb-who").add(part("span", "ot-tb-name").all(hits(name, needle))).all(below.map(|below| part("span", "ot-tb-sub").all(hits(below, needle))));
    part("span", "ot-tb-person").add(face(name, picture)).add(who)
}

fn link<N>(words: &str, column: &TableColumn, needle: &str) -> Vec<Kid<N>> {
    let all = parts(words);
    let label = all.first().copied().unwrap_or_default();
    let target = all.last().copied().unwrap_or_default();
    let (href, shown) = match column.hold {
        Hold::Email => ((target.contains('@') && !target.contains(char::is_whitespace)).then(|| format!("mailto:{target}")), label.to_string()),
        Hold::Phone => (Some(format!("tel:{}", target.chars().filter(|letter| letter.is_ascii_digit() || *letter == '+').collect::<String>())), label.to_string()),
        _ => (safe(target), label.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches('/').to_string()),
    };
    let Some(href) = href else { return hits(label, needle) };
    let away = href.starts_with("http");
    let made = part("a", "ot-tb-link").set("href", href).when(away, "target", "_blank").when(away, "rel", "noopener").all(hits(&shown, needle));
    vec![if away { made.add(icon("ot-tb-out", icons::arrow_up_right())).add(text("sr-only", " (opens in a new tab)")) } else { made }.into()]
}

pub fn bar(share: f64) -> String {
    format!("<svg class=\"ot-tb-bar\" viewBox=\"0 0 100 6\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"100\" height=\"6\"/><rect width=\"{}\" height=\"6\"/></svg>", number(share.clamp(0.0, 1.0) * 100.0))
}

fn spark(words: &str) -> Option<(String, String, &'static str)> {
    let values = dots(words);
    let (low, high) = (values.iter().copied().reduce(f64::min)?, values.iter().copied().reduce(f64::max)?);
    let (first, last) = (values[0], values[values.len() - 1]);
    let values = if values.len() == 1 { vec![first, first] } else { values };
    let step = 96.0 / (values.len() - 1) as f64;
    let y = |value: f64| if high > low { 3.0 + (high - value) / (high - low) * 22.0 } else { 14.0 };
    let points: Vec<(f64, f64)> = values.iter().enumerate().map(|(at, value)| (2.0 + at as f64 * step, y(*value))).collect();
    let line = curve(&points);
    let way = if last > first { "emerald" } else if last < first { "red" } else { "stone" };
    let svg = format!("<svg class=\"ot-tb-spark\" viewBox=\"0 0 100 28\" preserveAspectRatio=\"none\" fill=\"none\" aria-hidden=\"true\"><path class=\"ot-tb-under\" d=\"{line} L98 28 L2 28 Z\"/><path class=\"ot-tb-over\" d=\"{line}\" vector-effect=\"non-scaling-stroke\"/></svg>");
    Some((svg, format!("From {} to {}, low {}, high {}", number(first), number(last), number(low), number(high)), way))
}

fn stars(value: f64) -> String {
    let row: String = (0..5).map(|at| format!("<path d=\"{STAR}\" transform=\"translate({} 0)\"/>", at * 17)).collect();
    let wide = (value.clamp(0.0, 5.0) * 17.0).min(84.0);
    format!("<svg class=\"ot-tb-stars\" viewBox=\"0 0 84 16\" fill=\"currentColor\" aria-hidden=\"true\"><g opacity=\".18\">{row}</g><svg width=\"{}\" height=\"16\" viewBox=\"0 0 {0} 16\" overflow=\"hidden\"><g class=\"ot-tb-gold\">{row}</g></svg></svg>", number(wide.max(0.01)))
}

fn copier<N>(column: &TableColumn, words: &str, ink: &Ink) -> Vec<Kid<N>> {
    let code = part("code", "ot-tb-code").all(hits(words, ink.needle)).into();
    if !ink.live || column.hold != Hold::Copy {
        return vec![code];
    }
    let done = ink.fresh == Some(words);
    let copy = button("ot-tb-tiny ot-tb-copy", Deed::Copy(words.into())).set("aria-label", format!("Copy {words}")).when(done, "data-on", "").add(icon("", icons::copy())).add(part("span", "ot-tb-i ot-tb-done").set("aria-hidden", "true").add(drawing(TICK)));
    vec![part("span", "ot-tb-pair").add(code).add(copy).into()]
}

pub fn content<N>(column: &TableColumn, words: &str, ink: &Ink) -> Vec<Kid<N>> {
    let words = words.trim();
    if !column.fine {
        return hits(words, ink.needle);
    }
    if words.is_empty() && column.hold != Hold::Bool {
        return vec![part("span", "ot-tb-none").set("aria-label", "Nothing").set("role", "img").say("–").into()];
    }
    let shown = || column.write(words, ink.today);
    let figure = || value(column, words, ink.today);
    match column.hold {
        Hold::Plain => hits(words, ink.needle),
        Hold::Number | Hold::Money | Hold::Percent | Hold::Bytes | Hold::Time => vec![part("span", "ot-tb-n").all(hits(&shown(), ink.needle)).into()],
        Hold::Change => {
            let way = figure().unwrap_or(0.0);
            let (tone, mark) = if way > 0.0 { ("emerald", icons::arrow_up_right()) } else if way < 0.0 { ("red", icons::arrow_down_right()) } else { ("stone", icons::arrow_right()) };
            vec![part("span", "ot-tb-change").set("data-hue", tone).add(icon("", mark)).add(text("ot-tb-n", shown())).into()]
        }
        Hold::Date => vec![part("time", "ot-tb-n").put("datetime", sums::day(words, ink.today).map(sums::iso)).all(hits(&shown(), ink.needle)).into()],
        Hold::Ago => vec![part("time", "ot-tb-n").put("datetime", sums::day(words, ink.today).map(sums::iso)).put("title", sums::day(words, ink.today).map(|date| crate::kit::when::tongue(None).long(date))).say(shown()).into()],
        Hold::Bool => {
            let on = yes(words);
            let mark: Kid<N> = if on { drawing(TICK) } else { drawing("<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M5 8h6\"/></svg>") };
            vec![part("span", "ot-tb-bool").when(on, "data-on", "").add(mark).into(), text("sr-only", if on { "Yes" } else { "No" }).into()]
        }
        Hold::Tags => {
            let all = list(words);
            let chips = all.iter().take(if all.len() == TAGS + 1 { TAGS + 1 } else { TAGS }).map(|one| part("span", "ot-tb-tag").set("data-hue", color_of(column, one).unwrap_or_else(|| hue(Color::from_text(one)).into())).all(hits(one, ink.needle)));
            let rest = (all.len() > TAGS + 1).then(|| part("span", "ot-tb-tag").set("title", all[TAGS..].join(", ")).say(format!("+{}", all.len() - TAGS)).add(text("sr-only", format!(": {}", all[TAGS..].join(", ")))));
            vec![part("span", "ot-tb-tags").all(chips).all(rest).into()]
        }
        Hold::Status => vec![status(column, words, ink.needle).into()],
        Hold::Person => vec![person(words, ink.needle).into()],
        Hold::Link | Hold::Email | Hold::Phone => link(words, column, ink.needle),
        Hold::Progress => {
            let share = figure().unwrap_or(0.0) / column.max.unwrap_or(100.0);
            let tone = color_of(column, words).or_else(|| (share >= 1.0).then(|| "emerald".into()));
            let shown = if column.max.is_some() { crate::kit::tick::stat::figure::percent(share, column.style().place) } else { shown() };
            vec![part("span", "ot-tb-meter").put("data-hue", tone).add(drawing(bar(share))).add(text("ot-tb-n", shown)).into()]
        }
        Hold::Bar => {
            let now = figure().unwrap_or(0.0);
            let peak = column.max.or(ink.peak).filter(|peak| *peak > 0.0).unwrap_or(1.0);
            vec![part("span", "ot-tb-meter").set("data-wide", "").add(drawing(bar(now / peak))).add(text("ot-tb-n", shown())).into()]
        }
        Hold::Spark => match spark(words) {
            Some((svg, says, way)) => vec![part("span", "ot-tb-line").set("data-hue", way).add(drawing(svg)).add(text("sr-only", says)).into()],
            None => vec![text("ot-tb-none", "–").into()],
        },
        Hold::Rating => {
            let score = figure().unwrap_or(0.0);
            vec![part("span", "ot-tb-rate").add(drawing(stars(score * 5.0 / column.max.unwrap_or(5.0)))).add(text("ot-tb-n", format!("{score:.1}"))).add(text("sr-only", format!(" out of {}", number(column.max.unwrap_or(5.0))))).into()]
        }
        Hold::Image => {
            let all = parts(words);
            let alt = all.get(1).copied().unwrap_or("Picture");
            let shot = all.first().copied().and_then(safe).map(|src| part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async"));
            vec![part("span", "ot-tb-shot").set("role", "img").set("aria-label", alt).add(icon("", icons::image())).all(shot).into()]
        }
        Hold::Flag => {
            let all = parts(words);
            let code = all.first().copied().unwrap_or_default();
            let name = all.get(1).copied().unwrap_or(code);
            vec![part("span", "ot-tb-land").add(part("span", "ot-tb-emoji").set("aria-hidden", "true").say(flag_of(code))).add(part("span", "").all(hits(name, ink.needle))).into()]
        }
        Hold::Code | Hold::Copy => copier(column, words, ink),
    }
}

pub fn plain<N>(column: &TableColumn, words: &str, ink: &Ink) -> Vec<Kid<N>> {
    match column.hold {
        Hold::Link | Hold::Email | Hold::Phone => hits(first(words), ink.needle),
        Hold::Copy => vec![part("code", "ot-tb-code").all(hits(words, ink.needle)).into()],
        _ => content(column, words, ink),
    }
}

pub fn warmth(value: f64, low: f64, high: f64) -> usize {
    if high <= low {
        return 0;
    }
    ((value - low) / (high - low) * 8.0).round().clamp(0.0, 8.0) as usize
}

pub fn bones<N>(column: &TableColumn, seed: usize) -> Part<N> {
    let wide = ["s", "m", "l", "m"][seed % 4];
    let bone = |shape: &'static str| part("span", "ot-tb-bone").set("data-as", shape);
    let line = || part("span", "ot-tb-bone").set("data-w", wide);
    let row = part("span", "ot-tb-bones").when(column.hold.ends(), "data-end", "");
    match column.hold {
        Hold::Person => row.add(bone("face")).add(line()),
        Hold::Status | Hold::Tags => row.add(bone("pill")),
        Hold::Image => row.add(bone("shot")),
        Hold::Bool | Hold::Flag => row.add(bone("dot")),
        hold if hold.ends() => row.add(part("span", "ot-tb-bone").set("data-w", "s")),
        _ => row.add(line()),
    }
}

pub fn job_icon(name: &str) -> Option<Visual> {
    let word = name.trim().to_lowercase();
    let word = word.split_whitespace().next().unwrap_or_default();
    Some(match word {
        "open" | "view" | "show" => icons::arrow_up_right().into(),
        "edit" | "rename" => icons::pencil().into(),
        "copy" | "duplicate" => icons::copy().into(),
        "archive" => icons::archive().into(),
        "delete" | "remove" => icons::trash().into(),
        "download" | "export" => icons::download().into(),
        "send" | "resend" | "email" | "remind" => icons::send().into(),
        "refund" => icons::undo_2().into(),
        "assign" => icons::user_plus().into(),
        "tag" | "label" => icons::tag().into(),
        "pay" | "mark" | "approve" => icons::circle_check().into(),
        "share" => icons::link().into(),
        "pin" => icons::pin().into(),
        "flag" => icons::flag().into(),
        "restart" | "retry" | "refresh" => icons::refresh_cw().into(),
        "pause" => icons::circle_pause().into(),
        "block" | "suspend" => icons::ban().into(),
        _ => return None,
    })
}

pub fn harsh(name: &str) -> bool {
    let word = name.trim().to_lowercase();
    ["delete", "remove", "block", "suspend", "cancel", "revoke"].iter().any(|bad| word.starts_with(bad))
}
