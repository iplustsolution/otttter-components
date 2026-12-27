pub const MOST: usize = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seg {
    Text(String),
    Mark(String),
    Swap,
}

fn sticks(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05C7 | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x200C..=0x200D | 0x20D0..=0x20FF | 0x3099..=0x309A | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF
            | 0xE0020..=0xE007F
    )
}

fn joins(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x08FF | 0x0900..=0x0DFF | 0x0E00..=0x109F | 0x1780..=0x18AF | 0x1A20..=0x1AAF | 0x1B00..=0x1C7F | 0xA800..=0xABFF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF | 0x11000..=0x11FFF)
}

pub fn joined(text: &str) -> bool {
    text.chars().any(joins)
}

pub fn letters(word: &str) -> Vec<&str> {
    if joined(word) {
        return vec![word];
    }
    let flag = |c: char| matches!(c as u32, 0x1F1E6..=0x1F1FF);
    let mut cuts = Vec::new();
    let mut before: Option<char> = None;
    let mut flags = 0;
    for (at, c) in word.char_indices() {
        let glued = before.is_some_and(|last| sticks(c) || last == '\u{200D}' || (flag(c) && flag(last) && flags % 2 == 1));
        if !glued {
            cuts.push(at);
        }
        flags = if flag(c) { flags + 1 } else { 0 };
        before = Some(c);
    }
    let ends = cuts.iter().skip(1).copied().chain([word.len()]);
    cuts.iter().zip(ends).map(|(&from, to)| &word[from..to]).collect()
}

fn find(text: &str, wanted: &str) -> Option<(usize, usize)> {
    let edge = |at: usize| {
        let (before, after) = (text[..at].chars().next_back(), text[at..].chars().next());
        !(before.is_some_and(char::is_alphanumeric) && after.is_some_and(char::is_alphanumeric))
    };
    let all: Vec<usize> = text.match_indices(wanted).map(|(at, _)| at).collect();
    all.iter()
        .copied()
        .find(|&at| edge(at) && edge(at + wanted.len()))
        .or_else(|| all.first().copied())
        .map(|at| (at, at + wanted.len()))
        .or_else(|| {
            let (text, wanted) = (text.to_ascii_lowercase(), wanted.to_ascii_lowercase());
            text.find(&wanted).map(|at| (at, at + wanted.len()))
        })
}

pub fn segments(title: &str, marks: &[String], swaps: bool) -> Vec<Seg> {
    let mut places: Vec<(usize, usize, bool)> = Vec::new();
    if swaps {
        if let Some(at) = title.find("{}") {
            places.push((at, at + 2, true));
        }
    }
    for mark in marks.iter().map(|mark| mark.trim()).filter(|mark| !mark.is_empty()) {
        if let Some((from, to)) = find(title, mark) {
            if places.iter().all(|(start, end, _)| to <= *start || from >= *end) {
                places.push((from, to, false));
            }
        }
    }
    places.sort_unstable();
    let mut out = Vec::new();
    let mut at = 0;
    for (from, to, swap) in places {
        if from > at {
            out.push(Seg::Text(title[at..from].to_string()));
        }
        out.push(if swap { Seg::Swap } else { Seg::Mark(title[from..to].to_string()) });
        at = to;
    }
    if at < title.len() {
        out.push(Seg::Text(title[at..].to_string()));
    }
    if swaps && !out.contains(&Seg::Swap) {
        if !title.is_empty() && !title.ends_with(char::is_whitespace) {
            out.push(Seg::Text(" ".into()));
        }
        out.push(Seg::Swap);
    }
    out
}

pub fn spoken(title: &str, swaps: &[String]) -> String {
    let all = swaps.join(", ");
    let whole = if title.contains("{}") { title.replacen("{}", &all, 1) } else { format!("{title} {all}") };
    whole.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn address(url: &str) -> String {
    let mut out = String::new();
    for c in url.trim().chars() {
        match c {
            '"' => out.push_str("%22"),
            '\\' => out.push_str("%5C"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            '(' => out.push_str("%28"),
            ')' => out.push_str("%29"),
            '{' => out.push_str("%7B"),
            '}' => out.push_str("%7D"),
            c if c.is_whitespace() => out.push_str("%20"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}
