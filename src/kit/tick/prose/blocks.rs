use super::link::{normal, place, title, Refs};

const DEEP: usize = 24;
const COLUMNS: usize = 64;
pub const KINDS: [(&str, &str, &str); 5] = [
    ("note", "Note", "info"),
    ("tip", "Tip", "hint success check done"),
    ("important", "Important", "abstract summary question example"),
    ("warning", "Warning", "attention"),
    ("caution", "Caution", "danger error bug failure"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    None,
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub task: Option<bool>,
    pub kids: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, text: String, id: Option<String> },
    Text(String),
    Code { info: String, text: String },
    Quote(Vec<Block>),
    Callout { kind: &'static str, title: String, fold: Option<bool>, kids: Vec<Block> },
    List { start: Option<u64>, loose: bool, items: Vec<Item> },
    Table { sides: Vec<Side>, head: Vec<String>, rows: Vec<Vec<String>> },
    Rule,
}

#[derive(Debug, Default)]
pub struct Doc {
    pub blocks: Vec<Block>,
    pub refs: Refs,
}

struct Point<'a> {
    kind: u8,
    number: Option<u64>,
    content: usize,
    rest: &'a str,
}

struct Reader {
    refs: Refs,
    live: bool,
}

fn even(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (row, line) in text.split('\n').enumerate() {
        if row > 0 {
            out.push('\n');
        }
        let line = line.strip_suffix('\r').unwrap_or(line);
        let lead = line.len() - line.trim_start_matches([' ', '\t', '>']).len();
        let mut column = 0;
        for c in line[..lead].chars() {
            let wide = if c == '\t' { 4 - column % 4 } else { 1 };
            if c == '\t' {
                out.push_str(&"    "[..wide]);
            } else {
                out.push(c);
            }
            column += wide;
        }
        let rest = &line[lead..];
        match point(rest).filter(|point| point.rest.starts_with('\t')) {
            Some(point) => {
                out.push_str(&rest[..rest.len() - point.rest.len()]);
                out.push(' ');
                out.push_str(point.rest.trim_start_matches('\t'));
            }
            None => out.push_str(rest),
        }
    }
    if out.contains('\0') {
        out = out.replace('\0', "\u{fffd}");
    }
    out
}

fn half(line: &str) -> bool {
    let line = line.trim_start_matches([' ', '>']).trim_end();
    let digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = digits.len() < line.len() && matches!(digits, "." | ")");
    let signs = !line.is_empty() && line.bytes().all(|byte| matches!(byte, b'-' | b'=' | b'*' | b'_' | b'+' | b'#' | b'~' | b'|' | b':' | b' ' | b'`'));
    number || (signs && !line.starts_with("```") && !line.starts_with("~~~"))
}

pub fn read(text: &str, live: bool) -> Doc {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let text = even(text);
    let mut lines: Vec<&str> = text.split('\n').collect();
    if live && lines.last().is_some_and(|line| line.is_empty() || half(line)) {
        lines.pop();
    }
    let from = front(&lines);
    let mut reader = Reader { refs: Refs::default(), live };
    let blocks = reader.read(&lines[from..], 0);
    Doc { blocks, refs: reader.refs }
}

fn front(lines: &[&str]) -> usize {
    let first = lines.first().map_or("", |line| line.trim_end());
    let named = |line: &str| line.split_once([':', '=']).is_some_and(|(name, _)| !name.trim().is_empty() && !name.contains(['#', '*']));
    if !matches!(first, "---" | "+++") || !lines.get(1).is_some_and(|line| named(line) || line.trim_end() == first) {
        return 0;
    }
    lines.iter().take(400).skip(1).position(|line| line.trim_end() == first || (first == "---" && line.trim_end() == "...")).map_or(0, |at| at + 2)
}

fn blank(line: &str) -> bool {
    line.trim_start().is_empty()
}

fn lead(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn fence(line: &str) -> Option<(u8, usize, &str)> {
    let text = line.trim_start_matches(' ');
    let sign = *text.as_bytes().first().filter(|byte| matches!(byte, b'`' | b'~'))?;
    let size = text.bytes().take_while(|byte| *byte == sign).count();
    let info = text[size..].trim();
    (lead(line) < 4 && size > 2 && !(sign == b'`' && info.contains('`'))).then_some((sign, size, info))
}

fn shuts(line: &str, sign: u8, size: usize) -> bool {
    let text = line.trim();
    lead(line) < 4 && text.len() >= size && text.bytes().all(|byte| byte == sign)
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let text = line.trim_start_matches(' ');
    let level = text.bytes().take_while(|byte| *byte == b'#').count();
    let rest = &text[level..];
    if !(1..7).contains(&level) || lead(line) > 3 || !(rest.trim().is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let rest = rest.trim();
    let bare = rest.trim_end_matches('#');
    Some((level as u8, if bare.is_empty() || bare.ends_with([' ', '\t']) { bare.trim_end() } else { rest }))
}

fn rule(line: &str) -> bool {
    let mut signs = line.bytes().filter(|byte| !byte.is_ascii_whitespace());
    let Some(sign) = signs.next().filter(|byte| matches!(byte, b'-' | b'*' | b'_')) else { return false };
    let mut count = 1;
    for byte in signs {
        if byte != sign {
            return false;
        }
        count += 1;
    }
    count > 2 && lead(line) < 4
}

fn point(line: &str) -> Option<Point<'_>> {
    let start = lead(line);
    let text = &line[start..];
    let first = *text.as_bytes().first()?;
    let (kind, number, size) = match first {
        b'-' | b'*' | b'+' => (first, None, 1),
        b'0'..=b'9' => {
            let digits = text.bytes().take_while(u8::is_ascii_digit).count();
            let sign = *text.as_bytes().get(digits).filter(|byte| digits < 10 && matches!(byte, b'.' | b')'))?;
            (sign, text[..digits].parse().ok(), digits + 1)
        }
        _ => return None,
    };
    let rest = &text[size..];
    if start > 3 || !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let gap = lead(rest);
    let gap = if gap == rest.len() || gap > 4 { gap.min(1) } else { gap };
    Some(Point { kind, number, content: start + size + gap.max(1), rest: &rest[gap..] })
}

fn starts(line: &str) -> bool {
    let quoted = lead(line) < 4 && line.trim_start_matches(' ').starts_with('>');
    quoted || fence(line).is_some() || heading(line).is_some() || rule(line) || point(line).is_some_and(|point| !blank(point.rest) && point.number.map_or(true, |number| number == 1))
}

fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for c in line.chars() {
        match c {
            '|' if escaped => {
                cell.pop();
                cell.push('|');
            }
            '|' => out.push(std::mem::take(&mut cell).trim().to_string()),
            c => cell.push(c),
        }
        escaped = c == '\\' && !escaped;
    }
    if !cell.trim().is_empty() || out.is_empty() {
        out.push(cell.trim().to_string());
    }
    out
}

fn sides(line: &str) -> Option<Vec<Side>> {
    if !line.contains('-') || !line.contains(['|', ':']) || !line.bytes().all(|byte| matches!(byte, b'|' | b'-' | b':' | b' ')) {
        return None;
    }
    let all = cells(line);
    if all.len() > COLUMNS {
        return None;
    }
    all.iter()
        .map(|cell| {
            let bare = cell.trim_matches(':');
            let (left, right) = (cell.starts_with(':'), cell.len() > 1 && cell.ends_with(':'));
            (!bare.is_empty() && bare.bytes().all(|byte| byte == b'-')).then_some(match (left, right) {
                (true, true) => Side::Center,
                (true, false) => Side::Left,
                (false, true) => Side::Right,
                (false, false) => Side::None,
            })
        })
        .collect()
}

fn callout(line: &str) -> Option<(&'static str, String, Option<bool>)> {
    let (name, rest) = line.trim().strip_prefix("[!")?.split_once(']')?;
    let name = name.trim().to_ascii_lowercase();
    let (kind, label, _) = KINDS.iter().find(|(kind, _, also)| *kind == name || also.split(' ').any(|also| also == name))?;
    let (fold, rest) = match rest.as_bytes().first() {
        Some(b'+') => (Some(true), &rest[1..]),
        Some(b'-') => (Some(false), &rest[1..]),
        _ => (None, rest),
    };
    let title = rest.trim();
    Some((kind, if title.is_empty() { (*label).to_string() } else { title.to_string() }, fold))
}

impl Reader {
    fn define(&mut self, line: &str) -> bool {
        let Some((label, rest)) = line.trim_start().strip_prefix('[').and_then(|rest| rest.split_once("]:")) else { return false };
        if label.starts_with('^') || label.trim().is_empty() || label.contains(['[', ']']) || label.len() > 999 {
            return false;
        }
        let rest = rest.trim();
        let Some((to, size)) = place(rest).filter(|(_, size)| *size > 0) else { return false };
        let tail = rest[size..].trim();
        let named = title(tail);
        if !tail.is_empty() && named.as_ref().map_or(true, |(_, size)| *size < tail.len()) {
            return false;
        }
        self.refs.links.entry(normal(label)).or_insert((to, named.map(|(words, _)| words)));
        true
    }

    fn text(&self, blocks: &mut Vec<Block>, lines: &mut Vec<&str>) {
        if lines.is_empty() {
            return;
        }
        let mut text = String::with_capacity(lines.iter().map(|line| line.len() + 1).sum());
        for line in lines.drain(..) {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(line);
        }
        text.truncate(text.trim_end().len());
        blocks.push(Block::Text(text));
    }

    fn quoted(&mut self, lines: &[&str], at: &mut usize, deep: usize) -> Block {
        let mut inner: Vec<&str> = Vec::new();
        let mut open: Option<(u8, usize)> = None;
        while let Some(line) = lines.get(*at) {
            let text = line.trim_start_matches(' ');
            if let Some(rest) = text.strip_prefix('>').filter(|_| lead(line) < 4) {
                let rest = rest.strip_prefix(' ').unwrap_or(rest);
                track(&mut open, rest);
                inner.push(rest);
            } else if open.is_none() && !blank(line) && !starts(line) && inner.last().is_some_and(|last| !blank(last) && heading(last).is_none() && !rule(last)) {
                inner.push(text);
            } else {
                break;
            }
            *at += 1;
        }
        match inner.first().and_then(|first| callout(first)) {
            Some((kind, title, fold)) => Block::Callout { kind, title, fold, kids: self.read(&inner[1..], deep + 1) },
            None => Block::Quote(self.read(&inner, deep + 1)),
        }
    }

    fn listed(&mut self, lines: &[&str], at: &mut usize, deep: usize) -> Option<Block> {
        let first = point(lines[*at])?;
        let mut items = Vec::new();
        let mut loose = false;
        let mut gap = false;
        while let Some(line) = lines.get(*at) {
            let Some(here) = point(line).filter(|here| here.kind == first.kind && !rule(line)) else { break };
            loose |= gap;
            let mut rest = here.rest;
            let mut task = None;
            for (sign, done) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
                if let Some(after) = rest.strip_prefix(sign).filter(|after| after.is_empty() || after.starts_with(' ')) {
                    (task, rest) = (Some(done), after.trim_start());
                    break;
                }
            }
            let mut inner = vec![rest];
            let mut open = None;
            track(&mut open, rest);
            gap = false;
            *at += 1;
            while let Some(line) = lines.get(*at) {
                if blank(line) {
                    gap = true;
                    inner.push("");
                } else if lead(line) >= here.content {
                    let line = &line[here.content..];
                    loose |= gap && open.is_none() && lead(line) < 2;
                    gap = false;
                    track(&mut open, line);
                    inner.push(line);
                } else if !gap && open.is_none() && !starts(line) && point(line).is_none() && inner.last().is_some_and(|last| !blank(last)) {
                    inner.push(line.trim_start());
                } else {
                    break;
                }
                *at += 1;
            }
            while inner.last().is_some_and(|line| line.is_empty()) {
                inner.pop();
            }
            items.push(Item { task, kids: self.read(&inner, deep + 1) });
        }
        Some(Block::List { start: first.number, loose, items })
    }

    fn table(&mut self, lines: &[&str], at: &mut usize) -> Option<Block> {
        let line = lines[*at];
        if !line.contains('|') {
            return None;
        }
        let next = lines.get(*at + 1);
        if next.is_none() && self.live && line.trim_start().starts_with('|') {
            *at += 1;
            let head = cells(line);
            return Some(Block::Table { sides: vec![Side::None; head.len()], head, rows: Vec::new() });
        }
        let sides = sides(next?)?;
        let head = cells(line);
        if head.len() != sides.len() {
            return None;
        }
        *at += 2;
        let mut rows = Vec::new();
        while let Some(line) = lines.get(*at).filter(|line| !blank(line) && lead(line) < 4 && !starts(line)) {
            let mut row = cells(line);
            row.truncate(sides.len());
            rows.push(row);
            *at += 1;
        }
        Some(Block::Table { sides, head, rows })
    }

    fn note(&mut self, lines: &[&str], at: &mut usize, deep: usize) -> bool {
        let Some((label, rest)) = lines[*at].trim_start().strip_prefix("[^").and_then(|rest| rest.split_once("]:")) else { return false };
        if label.is_empty() || label.len() > 100 || label.contains([' ', '[', ']']) {
            return false;
        }
        let mut inner = vec![rest.trim_start()];
        *at += 1;
        let mut gap = false;
        while let Some(line) = lines.get(*at) {
            if blank(line) {
                gap = true;
                inner.push("");
            } else if lead(line) >= 4 || (!gap && !starts(line) && !line.trim_start().starts_with("[^")) {
                gap = false;
                inner.push(&line[lead(line).min(4)..]);
            } else {
                break;
            }
            *at += 1;
        }
        let kids = self.read(&inner, deep + 1);
        self.refs.notes.entry(normal(label)).or_insert(kids);
        true
    }

    fn read(&mut self, lines: &[&str], deep: usize) -> Vec<Block> {
        let mut out = Vec::new();
        let mut words: Vec<&str> = Vec::new();
        if deep > DEEP {
            words.extend(lines.iter().map(|line| line.trim_start()));
            self.text(&mut out, &mut words);
            return out;
        }
        let mut last = lines.iter().rposition(|line| line.contains("-->"));
        let mut at = 0;
        while let Some(line) = lines.get(at) {
            if blank(line) {
                self.text(&mut out, &mut words);
                at += 1;
                continue;
            }
            let text = line.trim_start_matches(' ');
            if lead(line) > 3 {
                if !words.is_empty() {
                    words.push(text);
                    at += 1;
                    continue;
                }
                let from = at;
                while lines.get(at).is_some_and(|line| blank(line) || lead(line) > 3) {
                    at += 1;
                }
                let code: Vec<&str> = lines[from..at].iter().map(|line| line.get(4..).unwrap_or_default()).collect();
                out.push(Block::Code { info: String::new(), text: code.join("\n").trim_end().to_string() });
                continue;
            }
            if let Some((sign, size, info)) = fence(line) {
                self.text(&mut out, &mut words);
                let pad = lead(line);
                let from = at + 1;
                at = from;
                while lines.get(at).is_some_and(|line| !shuts(line, sign, size)) {
                    at += 1;
                }
                let code: Vec<&str> = lines[from..at].iter().map(|line| &line[lead(line).min(pad)..]).collect();
                out.push(Block::Code { info: info.to_string(), text: code.join("\n") });
                at += 1;
                continue;
            }
            if let Some((level, words_in)) = heading(line) {
                self.text(&mut out, &mut words);
                out.push(titled(level, words_in));
                at += 1;
                continue;
            }
            let signs = text.trim_end();
            if !words.is_empty() && (signs.bytes().all(|byte| byte == b'=') || signs.bytes().all(|byte| byte == b'-')) {
                self.text(&mut out, &mut words);
                if let Some(Block::Text(title)) = out.pop() {
                    out.push(titled(if signs.starts_with('=') { 1 } else { 2 }, &title));
                }
                at += 1;
                continue;
            }
            if rule(line) {
                self.text(&mut out, &mut words);
                out.push(Block::Rule);
                at += 1;
                continue;
            }
            if text.starts_with('>') {
                self.text(&mut out, &mut words);
                let quote = self.quoted(lines, &mut at, deep);
                out.push(quote);
                continue;
            }
            if point(line).is_some() && (words.is_empty() || starts(line)) {
                self.text(&mut out, &mut words);
                out.extend(self.listed(lines, &mut at, deep));
                continue;
            }
            if text.starts_with("<!--") {
                if let Some(end) = last.filter(|last| *last >= at) {
                    let end = lines[at..=end].iter().position(|line| line.contains("-->")).map_or(end, |end| at + end);
                    if blank(lines[end].rsplit("-->").next().unwrap_or_default()) {
                        self.text(&mut out, &mut words);
                        at = end + 1;
                        continue;
                    }
                    last = None;
                }
            }
            if text.starts_with('[') && words.is_empty() {
                if self.note(lines, &mut at, deep) {
                    continue;
                }
                if self.define(line) {
                    at += 1;
                    continue;
                }
            }
            if let Some(table) = self.table(lines, &mut at) {
                self.text(&mut out, &mut words);
                out.push(table);
                continue;
            }
            at += 1;
            words.push(text);
        }
        self.text(&mut out, &mut words);
        out
    }
}

fn track(open: &mut Option<(u8, usize)>, line: &str) {
    match *open {
        Some((sign, size)) if shuts(line, sign, size) => *open = None,
        Some(_) => {}
        None => *open = fence(line).map(|(sign, size, _)| (sign, size)),
    }
}

fn titled(level: u8, text: &str) -> Block {
    let named = text.strip_suffix('}').and_then(|rest| rest.rsplit_once("{#")).filter(|(_, id)| !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')));
    match named {
        Some((text, id)) => Block::Heading { level, text: text.trim_end().to_string(), id: Some(id.to_string()) },
        None => Block::Heading { level, text: text.to_string(), id: None },
    }
}
