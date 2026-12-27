const PAIRS: [(char, char); 6] = [('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\''), ('`', '`')];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    pub from: usize,
    pub row: usize,
    pub col: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub text: String,
    pub caret: usize,
    pub moved: bool,
}

pub fn typed<'a>(old: &str, new: &'a str, near: usize) -> (usize, usize, &'a str) {
    let common = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
    let tail = old.bytes().rev().zip(new.bytes().rev()).take_while(|(a, b)| a == b).count();
    let less = old.len().min(new.len());
    let low = less.saturating_sub(tail);
    let mut at = near.clamp(low.min(common), common);
    while !(new.is_char_boundary(at) && old.is_char_boundary(at)) {
        at -= 1;
    }
    let mut keep = tail.min(less - at);
    while !(new.is_char_boundary(new.len() - keep) && old.is_char_boundary(old.len() - keep)) {
        keep -= 1;
    }
    (at, old.len() - keep, &new[at..new.len() - keep])
}

pub fn stand_in(rest: &str, last: char) -> String {
    match rest.encode_utf16().count() {
        0 => String::new(),
        long => format!("{}{last}", " ".repeat(long - 1)),
    }
}

pub fn unit(text: &str) -> String {
    let step = text.lines().filter(|line| !line.trim().is_empty()).map(super::draw::indent).filter(|wide| *wide > 1).min();
    if text.lines().any(|line| line.starts_with('\t')) {
        return "\t".into();
    }
    " ".repeat(match step.unwrap_or(4) {
        wide if wide % 4 == 0 => 4,
        wide if wide % 2 == 0 => 2,
        wide => wide.min(5),
    })
}

fn margin(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

pub fn smart(old: &str, new: &str, near: usize, unit: &str) -> Change {
    let (at, gone, fresh) = typed(old, new, near);
    let caret = at + fresh.len();
    let as_is = Change { text: new.into(), caret, moved: false };
    let after = new[caret..].chars().next();
    if fresh.is_empty() && gone == at + 1 {
        let taken = old[at..gone].chars().next();
        if PAIRS.iter().any(|(open, close)| Some(*open) == taken && Some(*close) == after) && !old[..at].ends_with('\\') {
            let mut text = new.to_string();
            text.remove(caret);
            return Change { text, caret, moved: true };
        }
        return as_is;
    }
    if gone != at {
        return as_is;
    }
    if fresh == "\n" {
        let start = new[..at].rfind('\n').map_or(0, |at| at + 1);
        let line = &new[start..at];
        let mut pad = margin(line).to_string();
        let opens = line.trim_end().chars().last().filter(|last| matches!(last, '(' | '[' | '{' | ':' | '>'));
        let deep = matches!(opens, Some('(' | '[' | '{' | ':'));
        let base = pad.clone();
        if deep {
            pad.push_str(unit);
        }
        if pad.is_empty() {
            return as_is;
        }
        let closes = deep && after.is_some_and(|after| PAIRS[..3].iter().any(|(open, close)| Some(*open) == opens && *close == after));
        let mut text = format!("{}{pad}", &new[..caret]);
        let caret = text.len();
        if closes {
            text.push('\n');
            text.push_str(&base);
        }
        text.push_str(&new[caret - pad.len()..]);
        return Change { text, caret, moved: closes };
    }
    let mut letters = fresh.chars();
    let (Some(letter), None) = (letters.next(), letters.next()) else { return as_is };
    let before = new[..at].chars().last();
    if after == Some(letter) && PAIRS.iter().any(|(_, close)| *close == letter) && before != Some('\\') && twin(&new[..at], letter) {
        let mut text = new.to_string();
        text.remove(at);
        return Change { text, caret, moved: true };
    }
    let free = after.map_or(true, |after| after.is_whitespace() || matches!(after, ')' | ']' | '}' | ',' | ';' | ':'));
    let quote = matches!(letter, '"' | '\'' | '`');
    let inside = quote && before.is_some_and(|before| before.is_alphanumeric() || before == '\\' || before == letter || before == '&' || before == '<');
    match PAIRS.iter().find(|(open, _)| *open == letter) {
        Some((_, close)) if free && !inside => {
            let mut text = new.to_string();
            text.insert(caret, *close);
            Change { text, caret, moved: true }
        }
        _ => outdented(new, at, letter, unit).unwrap_or(as_is),
    }
}

fn twin(before: &str, close: char) -> bool {
    let line = before.rsplit('\n').next().unwrap_or_default();
    match PAIRS.iter().find(|(_, known)| *known == close) {
        Some((open, _)) if *open == close => line.matches(close).count() % 2 == 1,
        Some((open, _)) => before.matches(*open).count() > before.matches(close).count(),
        None => false,
    }
}

fn outdented(new: &str, at: usize, letter: char, unit: &str) -> Option<Change> {
    let start = new[..at].rfind('\n').map_or(0, |at| at + 1);
    let line = &new[start..at];
    if !matches!(letter, '}' | ')' | ']') || line.is_empty() || !line.trim().is_empty() || !line.ends_with(unit) {
        return None;
    }
    let text = format!("{}{}", &new[..at - unit.len()], &new[at..]);
    Some(Change { text, caret: at - unit.len() + 1, moved: false })
}

pub fn shift(text: &str, from: usize, to: usize, unit: &str, back: bool) -> String {
    let lines = text.split('\n').enumerate().map(|(at, line)| {
        if !(from..=to).contains(&at) || (line.is_empty() && from != to) {
            return line.to_string();
        }
        if !back {
            return format!("{unit}{line}");
        }
        let take = if line.starts_with('\t') { 1 } else { margin(line).len().min(unit.len()) };
        line[take..].to_string()
    });
    lines.collect::<Vec<String>>().join("\n")
}

pub fn comment(text: &str, from: usize, to: usize, mark: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let chosen = || lines.iter().enumerate().filter(|(at, line)| (from..=to).contains(at) && !line.trim().is_empty()).map(|(_, line)| *line);
    let off = chosen().all(|line| line.trim_start().starts_with(mark));
    let edge = chosen().map(|line| margin(line).len()).min().unwrap_or(0);
    let done = lines.iter().enumerate().map(|(at, line)| {
        if !(from..=to).contains(&at) || line.trim().is_empty() {
            return line.to_string();
        }
        if off {
            let pad = margin(line);
            let rest = &line[pad.len() + mark.len()..];
            return format!("{pad}{}", rest.strip_prefix(' ').unwrap_or(rest));
        }
        format!("{}{mark} {}", &line[..edge], &line[edge..])
    });
    done.collect::<Vec<String>>().join("\n")
}

pub fn place(text: &str, caret: usize) -> (usize, usize) {
    let before = &text[..caret.min(text.len())];
    (before.matches('\n').count(), before.rsplit('\n').next().map_or(0, |line| line.chars().count()))
}

pub fn offset(text: &str, row: usize, col: usize) -> usize {
    let mut at = 0;
    for (now, line) in text.split('\n').enumerate() {
        if now == row {
            return at + line.char_indices().nth(col).map_or(line.len(), |(at, _)| at);
        }
        at += line.len() + 1;
    }
    text.len()
}
