use super::pen::Pen;
use super::scan::{known, run, HTML};
use super::words::{PHP as PHP_WORDS, SCRIPT};
use super::{inside, shell, Ink};

const VALUES: [&str; 12] = ["False", "None", "True", "false", "no", "null", "off", "on", "true", "undefined", "yes", "~"];
const METHODS: [&str; 9] = ["CONNECT", "DELETE", "GET", "HEAD", "OPTIONS", "PATCH", "POST", "PUT", "TRACE"];
const DOCKER: [&str; 18] = [
    "ADD", "ARG", "CMD", "COPY", "ENTRYPOINT", "ENV", "EXPOSE", "FROM", "HEALTHCHECK", "LABEL", "MAINTAINER", "ONBUILD", "RUN", "SHELL", "STOPSIGNAL", "USER", "VOLUME", "WORKDIR",
];

pub fn html(pen: &mut Pen, end: usize) {
    while pen.at < end {
        if pen.here() != b'<' {
            let to = pen.seek("<", pen.at, end).unwrap_or(end);
            pen.put(Ink::Plain, to);
            continue;
        }
        if pen.sees("<!--") {
            let to = pen.seek("-->", pen.at, end).map_or(end, |to| to + 3);
            pen.put(Ink::Note, to);
        } else if pen.sees("<?php") || pen.sees("<?=") {
            let to = pen.seek("?>", pen.at, end).unwrap_or(end);
            let open = pen.at + if pen.sees("<?=") { 3 } else { 5 };
            pen.put(Ink::Flag, open);
            run(pen, to, &PHP_WORDS);
            pen.put(Ink::Flag, (to + 2).min(end));
        } else if pen.sees("<!") || pen.sees("<?") {
            let to = pen.seek(">", pen.at, end).map_or(end, |to| to + 1);
            pen.put(Ink::Flag, to);
        } else if pen.byte(pen.at + 1).is_ascii_alphabetic() || (pen.byte(pen.at + 1) == b'/' && pen.at + 1 < end) {
            tag(pen, end);
        } else {
            pen.step(Ink::Plain);
        }
    }
}

fn tag(pen: &mut Pen, end: usize) {
    let start = pen.at;
    let to = pen.word(pen.at + 1 + usize::from(pen.byte(pen.at + 1) == b'/'), end, b"-:.");
    let name = pen.code[start + 1..to].to_ascii_lowercase();
    pen.put(Ink::Tag, to);
    while pen.at < end {
        let byte = pen.here();
        match byte {
            b'>' => {
                pen.step(Ink::Tag);
                break;
            }
            b'/' if pen.byte(pen.at + 1) == b'>' => {
                pen.put(Ink::Tag, (pen.at + 2).min(end));
                return;
            }
            b'<' => return,
            b'"' | b'\'' => {
                let to = pen.seek(if byte == b'"' { "\"" } else { "'" }, pen.at + 1, end).map_or(end, |to| to + 1);
                pen.put(Ink::Text, to);
            }
            b'=' => {
                pen.step(Ink::Plain);
                if !matches!(pen.here(), b'"' | b'\'' | b' ' | b'\n' | b'>') {
                    let to = (pen.at..end).find(|at| matches!(pen.bytes[*at], b' ' | b'\t' | b'\n' | b'>')).unwrap_or(end);
                    pen.put(Ink::Text, to);
                }
            }
            b' ' | b'\t' | b'\r' | b'\n' => pen.step(Ink::Plain),
            _ => {
                let to = pen.word(pen.at, end, b"-:.@#*()[]$").max(pen.at + 1);
                pen.put(Ink::Key, to);
            }
        }
    }
    let close = match name.as_str() {
        "script" => "</script",
        "style" => "</style",
        _ => return,
    };
    let to = pen.seek(close, pen.at, end).unwrap_or(end);
    if name == "script" {
        run(pen, to, &SCRIPT);
    } else {
        css(pen, to);
    }
}

fn shape(pen: &Pen, end: usize) -> (bool, usize) {
    let mut at = pen.at;
    let mut deep = 0usize;
    while at < end {
        match pen.bytes[at] {
            b'"' | b'\'' => {
                let quote = pen.bytes[at];
                at += 1;
                while at < end && pen.bytes[at] != quote && pen.bytes[at] != b'\n' {
                    at += 1;
                }
            }
            b'(' => deep += 1,
            b')' => deep = deep.saturating_sub(1),
            b'#' if pen.byte(at + 1) == b'{' => deep += 1,
            b'{' if deep == 0 => return (true, at),
            b'}' if deep > 0 => deep -= 1,
            b';' | b'}' if deep == 0 => return (false, at),
            _ => {}
        }
        at += 1;
    }
    (false, end)
}

pub fn css(pen: &mut Pen, end: usize) {
    while pen.at < end {
        match pen.here() {
            b' ' | b'\t' | b'\r' | b'\n' | b';' | b'{' | b'}' => pen.step(Ink::Plain),
            b'/' if css_note(pen, end) => {}
            _ => {
                let (rule, to) = shape(pen, end);
                if rule && !pen.sees("--") {
                    selector(pen, to);
                } else {
                    declare(pen, to);
                }
            }
        }
    }
}

fn css_note(pen: &mut Pen, end: usize) -> bool {
    let to = if pen.sees("/*") {
        pen.seek("*/", pen.at + 2, end).map_or(end, |to| to + 2)
    } else if pen.sees("//") {
        pen.line(end)
    } else {
        return false;
    };
    pen.put(Ink::Note, to);
    true
}

fn selector(pen: &mut Pen, end: usize) {
    let rule = pen.here() == b'@';
    if rule {
        let to = pen.word(pen.at + 1, end, b"-");
        pen.put(Ink::Word, to);
        return value(pen, end);
    }
    while pen.at < end {
        let byte = pen.here();
        if byte == b'/' && css_note(pen, end) {
            continue;
        }
        let to = pen.word(pen.at + 1, end, b"-");
        match byte {
            b'.' => pen.put(Ink::Type, to),
            b'#' | b'%' => pen.put(Ink::Flag, to),
            b':' => pen.put(Ink::Word, if pen.byte(pen.at + 1) == b':' { pen.word(pen.at + 2, end, b"-") } else { to }),
            b'&' => pen.step(Ink::Word),
            b'[' => {
                let to = pen.seek("]", pen.at, end).map_or(end, |to| to + 1);
                pen.put(Ink::Key, to);
            }
            b'"' | b'\'' => {
                let to = pen.quoted(end);
                pen.put(Ink::Text, to);
            }
            _ if byte.is_ascii_alphabetic() => pen.put(Ink::Tag, to),
            _ => pen.step(Ink::Plain),
        }
    }
}

fn declare(pen: &mut Pen, end: usize) {
    if pen.here() == b'@' {
        let to = pen.word(pen.at + 1, end, b"-");
        pen.put(Ink::Word, to);
        return value(pen, end);
    }
    let to = pen.word(pen.at + usize::from(pen.here() == b'$'), end, b"-");
    if to > pen.at && pen.next(to, end) == b':' {
        let own = pen.sees("--") || pen.here() == b'$';
        pen.put(if own { Ink::Flag } else { Ink::Key }, to);
    } else if to == pen.at {
        pen.step(Ink::Plain);
    }
    value(pen, end);
}

fn value(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let byte = pen.here();
        if byte == b'/' && css_note(pen, end) {
            continue;
        }
        let next = pen.byte(pen.at + 1);
        match byte {
            b'"' | b'\'' => {
                let to = pen.quoted(end);
                pen.put(Ink::Text, to);
            }
            b'#' if next.is_ascii_hexdigit() => {
                let to = pen.word(pen.at + 1, end, b"");
                pen.put(Ink::Number, to);
            }
            b'$' | b'@' => {
                let to = pen.word(pen.at + 1, end, b"-");
                pen.put(Ink::Flag, to);
            }
            b'!' => {
                let to = pen.word(pen.at + 1, end, b"");
                pen.put(Ink::Word, to);
            }
            b'-' if next == b'-' => {
                let to = pen.word(pen.at, end, b"-");
                pen.put(Ink::Flag, to);
            }
            _ if byte.is_ascii_digit() || (matches!(byte, b'.' | b'-') && (next.is_ascii_digit() || (byte == b'-' && next == b'.'))) => {
                let mut to = pen.word(pen.at + 1, end, b".%");
                if pen.byte(to) == b'%' {
                    to += 1;
                }
                pen.put(Ink::Number, to.min(end));
            }
            _ if byte.is_ascii_alphabetic() || byte >= 0x80 => {
                let to = pen.word(pen.at, end, b"-");
                let link = pen.sees("url(");
                let ink = if pen.byte(to) == b'(' && to < end { Ink::Name } else { Ink::Plain };
                pen.put(ink, to);
                if link {
                    pen.step(Ink::Plain);
                    let to = pen.seek(")", pen.at, end).unwrap_or(end);
                    pen.put(Ink::Text, to);
                }
            }
            _ => pen.step(Ink::Plain),
        }
    }
}

pub fn json(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let byte = pen.here();
        match byte {
            b'"' | b'\'' => {
                let to = pen.quoted(end);
                let key = pen.next(to, end) == b':';
                pen.put(if key { Ink::Key } else { Ink::Text }, to);
            }
            b'/' if css_note(pen, end) => {}
            b'-' | b'0'..=b'9' => {
                let from = pen.at;
                pen.at += usize::from(byte == b'-');
                let to = pen.number(end).max(from + 1);
                pen.at = from;
                pen.put(Ink::Number, to);
            }
            _ => word(pen, end, b":"),
        }
    }
}

fn word(pen: &mut Pen, end: usize, sign: &[u8]) {
    let to = pen.word(pen.at, end, b"$");
    if to == pen.at {
        return pen.step(Ink::Plain);
    }
    let ink = if known(&VALUES, &pen.code[pen.at..to]) {
        Ink::Number
    } else if sign.contains(&pen.next(to, end)) {
        Ink::Key
    } else {
        Ink::Plain
    };
    pen.put(ink, to);
}

pub fn toml(pen: &mut Pen, end: usize) {
    let mut fresh = true;
    while pen.at < end {
        let byte = pen.here();
        match byte {
            b'\n' => {
                pen.step(Ink::Plain);
                fresh = true;
                continue;
            }
            b' ' | b'\t' | b'\r' => {
                pen.blank(end);
                continue;
            }
            b'#' => {
                let to = pen.line(end);
                pen.put(Ink::Note, to);
            }
            b'[' if fresh => {
                let line = pen.line(end);
                let to = pen.seek("]", pen.at, line).map_or(line, |to| if pen.byte(to + 1) == b']' { to + 2 } else { to + 1 });
                pen.put(Ink::Type, to);
            }
            b'"' | b'\'' => {
                let triple = if byte == b'"' { "\"\"\"" } else { "'''" };
                let to = if pen.sees(triple) { pen.seek(triple, pen.at + 3, end).map_or(end, |to| to + 3) } else { pen.quoted(end) };
                let key = pen.next(to, end) == b'=';
                pen.put(if key { Ink::Key } else { Ink::Text }, to);
            }
            _ if fresh || byte.is_ascii_alphabetic() => {
                let to = pen.word(pen.at, end, b"-.").max(pen.at + 1);
                let key = pen.next(to, end) == b'=';
                let fixed = known(&VALUES, pen.code.get(pen.at..to).unwrap_or_default());
                pen.put(if key { Ink::Key } else if fixed { Ink::Number } else { Ink::Plain }, to);
            }
            b'0'..=b'9' | b'+' | b'-' => {
                let to = pen.word(pen.at + 1, end, b"-:.+");
                pen.put(Ink::Number, to);
            }
            _ => pen.step(Ink::Plain),
        }
        fresh = false;
    }
}

pub fn ini(pen: &mut Pen, end: usize) {
    while pen.at < end {
        pen.blank(end);
        let line = pen.line(end);
        match pen.here() {
            _ if pen.at >= line => {}
            b'#' | b';' | b'!' => pen.put(Ink::Note, line),
            b'[' => pen.put(Ink::Type, line),
            _ => {
                if pen.sees("export ") {
                    pen.put(Ink::Word, pen.at + 6);
                    pen.blank(line);
                }
                if let Some(to) = (pen.at..line).find(|at| matches!(pen.bytes[*at], b'=' | b':')) {
                    pen.put(Ink::Key, to);
                    pen.step(Ink::Plain);
                    scalar(pen, line, b"");
                }
            }
        }
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

fn scalar(pen: &mut Pen, line: usize, stops: &[u8]) {
    pen.blank(line);
    if pen.at >= line {
        return;
    }
    let byte = pen.here();
    if matches!(byte, b'"' | b'\'') {
        let to = pen.quoted(line);
        return pen.put(Ink::Text, to);
    }
    let to = (pen.at..line).find(|at| stops.contains(&pen.bytes[*at]) || (pen.bytes[*at] == b'#' && pen.bytes[*at - 1] == b' ')).unwrap_or(line);
    let text = pen.code[pen.at..to].trim_end();
    let numeric = byte.is_ascii_digit() || (matches!(byte, b'-' | b'+' | b'.') && text.len() > 1);
    let ink = if known(&VALUES, text) || (numeric && text.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'+' | b'_' | b':' | b'e' | b'E' | b'x' | b'T' | b'Z' | b'%'))) { Ink::Number } else { Ink::Text };
    let stop = pen.at + text.len();
    pen.put(ink, stop);
    pen.put(Ink::Plain, to);
}

pub fn yaml(pen: &mut Pen, end: usize) {
    let mut block: Option<usize> = None;
    while pen.at < end {
        let line = pen.line(end);
        let start = pen.at;
        pen.blank(line);
        let deep = pen.at - start;
        let empty = pen.at >= line;
        if let Some(over) = block {
            if empty || deep > over {
                pen.put(Ink::Text, line);
                pen.put(Ink::Plain, (line + 1).min(end));
                continue;
            }
            block = None;
        }
        if pen.sees("---") || pen.sees("...") {
            let to = (pen.at + 3).min(line);
            pen.put(Ink::Mark, to);
        }
        while pen.here() == b'-' && pen.byte(pen.at + 1) == b' ' && pen.at < line {
            pen.step(Ink::Mark);
            pen.blank(line);
        }
        let deep = pen.at - start;
        if let Some(to) = yaml_key(pen, line) {
            pen.put(Ink::Key, to);
            pen.step(Ink::Plain);
            pen.blank(line);
        }
        if matches!(pen.here(), b'|' | b'>') && pen.at < line {
            block = Some(deep);
            pen.put(Ink::Mark, line);
        }
        while pen.at < line {
            pen.blank(line);
            match pen.here() {
                _ if pen.at >= line => {}
                b'#' => pen.put(Ink::Note, line),
                b'&' | b'*' | b'!' => {
                    let to = pen.word(pen.at + 1, line, b"-./!");
                    pen.put(Ink::Flag, to);
                }
                b'[' | b'{' | b']' | b'}' | b',' => pen.step(Ink::Plain),
                _ => match yaml_key(pen, line) {
                    Some(to) if pen.byte(to + 1) == b' ' && flow(pen, start) => {
                        pen.put(Ink::Key, to);
                        pen.step(Ink::Plain);
                    }
                    _ => {
                        let stops: &[u8] = if flow(pen, start) { b",]}" } else { b"" };
                        let from = pen.at;
                        scalar(pen, line, stops);
                        if pen.at == from {
                            pen.step(Ink::Plain);
                        }
                    }
                },
            }
        }
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

fn flow(pen: &Pen, start: usize) -> bool {
    pen.bytes[start..pen.at].iter().any(|byte| matches!(byte, b'[' | b'{'))
}

fn yaml_key(pen: &Pen, line: usize) -> Option<usize> {
    let mut at = pen.at;
    if matches!(pen.here(), b'"' | b'\'') {
        at = pen.quoted(line);
        return (at < line && pen.bytes[at] == b':').then_some(at);
    }
    while at < line {
        match pen.bytes[at] {
            b':' if at + 1 >= line || matches!(pen.bytes[at + 1], b' ' | b'\r') => return (at > pen.at).then_some(at),
            b'#' | b'{' | b'[' | b',' | b'"' => return None,
            _ => at += 1,
        }
    }
    None
}

fn hand(pen: &mut Pen, line: usize) {
    let from = pen.at;
    let text = &pen.code[from..line];
    let pieces = shell::shell(text);
    if pieces.iter().map(|(_, piece)| *piece).collect::<String>() != text {
        return pen.put(Ink::Plain, line);
    }
    for (ink, piece) in pieces {
        let to = pen.at + piece.len();
        pen.put(ink, to);
    }
}

pub fn commands(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let line = pen.line(end);
        hand(pen, line);
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

pub fn prompt(line: &str) -> usize {
    let rest = line.trim_start();
    let lead = line.len() - rest.len();
    if let Some(end) = rest.strip_prefix("PS ").and_then(|path| path.find("> ")) {
        return lead + end + 5;
    }
    ["$ ", "% ", "❯ ", "> ", "# ", "➜ "].into_iter().find(|mark| rest.starts_with(mark)).map_or(0, |mark| lead + mark.len())
}

pub fn console(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let line = pen.line(end);
        let mark = prompt(&pen.code[pen.at..line]);
        if mark > 0 {
            pen.put(Ink::Note, pen.at + mark);
            hand(pen, line);
        }
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

pub fn docker(pen: &mut Pen, end: usize) {
    let mut more = false;
    while pen.at < end {
        let line = pen.line(end);
        pen.blank(line);
        let to = pen.word(pen.at, line, b"");
        let name = pen.code[pen.at..to].to_ascii_uppercase();
        let next = pen.code[pen.at..line].trim_end().ends_with('\\');
        if pen.here() == b'#' && pen.at < line {
            pen.put(Ink::Note, line);
        } else if !more && known(&DOCKER, &name) {
            pen.put(Ink::Word, to);
            pen.blank(line);
            match name.as_str() {
                "RUN" | "CMD" | "ENTRYPOINT" | "SHELL" | "HEALTHCHECK" if pen.here() == b'[' => json(pen, line),
                "RUN" | "CMD" | "ENTRYPOINT" | "HEALTHCHECK" => hand(pen, line),
                "ENV" | "ARG" | "LABEL" => {
                    let to = pen.word(pen.at, line, b"-.");
                    pen.put(Ink::Key, to);
                    pen.put(Ink::Plain, line);
                }
                _ => words(pen, line),
            }
        } else if more {
            hand(pen, line);
        }
        more = next;
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

fn words(pen: &mut Pen, line: usize) {
    while pen.at < line {
        pen.blank(line);
        let to = (pen.at..line).find(|at| pen.bytes[*at] == b' ').unwrap_or(line);
        let text = &pen.code[pen.at..to];
        let ink = if text.starts_with("--") {
            Ink::Flag
        } else if text.eq_ignore_ascii_case("as") {
            Ink::Word
        } else if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
            Ink::Number
        } else {
            Ink::Plain
        };
        pen.put(ink, to);
    }
}

pub fn make(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let line = pen.line(end);
        if pen.here() == b'\t' {
            pen.blank(line);
            hand(pen, line);
        } else if pen.here() == b'#' {
            pen.put(Ink::Note, line);
        } else if let Some(to) = (pen.at..line).find(|at| matches!(pen.bytes[*at], b':' | b'=')) {
            let sets = pen.bytes[to] == b'=' || pen.byte(to + 1) == b'=';
            pen.put(if sets { Ink::Key } else { Ink::Name }, to);
        }
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

pub fn nginx(pen: &mut Pen, end: usize) {
    let mut fresh = true;
    while pen.at < end {
        let byte = pen.here();
        match byte {
            b' ' | b'\t' | b'\r' | b'\n' => {
                pen.step(Ink::Plain);
                continue;
            }
            b'#' => {
                let to = pen.line(end);
                pen.put(Ink::Note, to);
                continue;
            }
            b';' | b'{' | b'}' => {
                pen.step(Ink::Plain);
                fresh = true;
                continue;
            }
            b'"' | b'\'' => {
                let to = pen.quoted(end);
                pen.put(Ink::Text, to);
            }
            b'$' => {
                let to = pen.word(pen.at + 1, end, b"");
                pen.put(Ink::Key, to);
            }
            _ => {
                let to = pen.word(pen.at, end, b"-./*").max(pen.at + 1);
                let ink = if fresh { Ink::Word } else if byte.is_ascii_digit() || known(&VALUES, pen.code.get(pen.at..to).unwrap_or_default()) { Ink::Number } else { Ink::Plain };
                pen.put(ink, to);
            }
        }
        fresh = false;
    }
}

pub fn diff(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let line = pen.line(end);
        let ink = match pen.here() {
            _ if pen.sees("+++") || pen.sees("---") => Ink::Key,
            b'+' | b'>' => Ink::Good,
            b'-' | b'<' => Ink::Bad,
            b'@' => Ink::Flag,
            _ if ["diff ", "index ", "new file", "deleted file", "rename ", "similarity "].into_iter().any(|start| pen.sees(start)) => Ink::Note,
            _ => Ink::Plain,
        };
        pen.put(ink, line);
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

pub fn http(pen: &mut Pen, end: usize) {
    let mut head = true;
    let mut first = true;
    while pen.at < end && head {
        let line = pen.line(end);
        let text = pen.code[pen.at..line].trim_end();
        if text.is_empty() {
            head = first;
        } else if pen.sees("HTTP/") {
            let to = pen.at + text.find(' ').map_or(text.len(), |at| at + 1);
            pen.put(Ink::Note, to);
            let ink = match pen.here() {
                b'2' | b'1' => Ink::Good,
                b'4' | b'5' => Ink::Bad,
                _ => Ink::Number,
            };
            pen.put(ink, line);
            first = false;
        } else if first {
            let to = pen.word(pen.at, line, b"");
            let method = known(&METHODS, &pen.code[pen.at..to]);
            pen.put(if method { Ink::Word } else { Ink::Plain }, to);
            pen.blank(line);
            let to = pen.seek(" HTTP/", pen.at, line).unwrap_or(line);
            pen.put(Ink::Text, to);
            pen.put(Ink::Note, line);
            first = false;
        } else if let Some(at) = text.find(':') {
            pen.put(Ink::Key, pen.at + at);
        }
        pen.put(Ink::Plain, (line + 1).min(end));
    }
    match pen.next(pen.at, end) {
        b'{' | b'[' => json(pen, end),
        b'<' => html(pen, end),
        _ => pen.put(Ink::Plain, end),
    }
}

fn level(word: &str) -> Option<Ink> {
    Some(match word.to_ascii_uppercase().as_str() {
        "ERROR" | "ERR" | "ERRO" | "FATAL" | "PANIC" | "CRITICAL" | "CRIT" | "FAIL" | "FAILED" => Ink::Bad,
        "WARN" | "WARNING" | "WRN" => Ink::Number,
        "INFO" | "INF" | "OK" | "SUCCESS" | "NOTICE" | "READY" | "DONE" => Ink::Good,
        "DEBUG" | "DBG" | "TRACE" | "TRC" | "VERBOSE" => Ink::Flag,
        _ => return None,
    })
}

pub fn log(pen: &mut Pen, end: usize) {
    while pen.at < end {
        let line = pen.line(end);
        if matches!(pen.here(), b'{') {
            json(pen, line);
        }
        let stamp = (pen.at..line).find(|at| !(pen.bytes[*at].is_ascii_digit() || matches!(pen.bytes[*at], b'-' | b':' | b'.' | b'/' | b',' | b'[' | b']' | b'T' | b'Z' | b'+' | b' '))).unwrap_or(line);
        if pen.bytes[pen.at..stamp].iter().filter(|byte| byte.is_ascii_digit()).count() > 5 {
            pen.put(Ink::Note, stamp);
        }
        let mut named = false;
        while pen.at < line {
            let byte = pen.here();
            match byte {
                b' ' | b'\t' | b'\r' => pen.blank(line),
                b'"' | b'\'' if byte == b'"' || pen.byte(pen.at.wrapping_sub(1)) == b' ' => {
                    let to = pen.quoted(line);
                    pen.put(Ink::Text, to);
                }
                b'0'..=b'9' => {
                    let to = pen.word(pen.at, line, b".:%-").max(pen.at + 1);
                    let text = &pen.code[pen.at..to];
                    let digits = text.bytes().filter(u8::is_ascii_digit).count();
                    let unit = text.trim_start_matches(|letter: char| letter.is_ascii_digit() || letter == '.');
                    pen.put(if digits * 2 >= text.len() || unit.len() < 3 { Ink::Number } else { Ink::Plain }, to);
                }
                b'h' if pen.sees("http://") || pen.sees("https://") => {
                    let to = (pen.at..line).find(|at| matches!(pen.bytes[*at], b' ' | b'"' | b')')).unwrap_or(line);
                    pen.put(Ink::Key, to);
                }
                b'/' if pen.byte(pen.at + 1).is_ascii_alphanumeric() => {
                    let to = pen.word(pen.at, line, b"/-.:?=&%[]");
                    pen.put(Ink::Text, to);
                }
                _ => {
                    let to = pen.word(pen.at, line, b"-.").max(pen.at + 1);
                    let text = pen.code.get(pen.at..to).unwrap_or_default();
                    let ink = if pen.byte(to) == b'=' && to < line && byte.is_ascii_alphabetic() {
                        Ink::Key
                    } else if known(&METHODS, text) {
                        Ink::Word
                    } else {
                        level(text).filter(|_| !named || text.bytes().all(|byte| byte.is_ascii_uppercase())).unwrap_or(Ink::Plain)
                    };
                    named |= byte.is_ascii_alphabetic();
                    pen.put(ink, to);
                }
            }
        }
        pen.put(Ink::Plain, (line + 1).min(end));
    }
}

pub fn markdown(pen: &mut Pen, end: usize, deep: bool) {
    if pen.sees("---\n") {
        let to = pen.seek("\n---", pen.at + 3, end).map_or(end, |to| to + 1);
        yaml(pen, to);
        let line = pen.line(end);
        pen.put(Ink::Mark, line);
    }
    while pen.at < end {
        pen.blank(end);
        let line = pen.line(end);
        let fence = if pen.sees("```") { "```" } else { "~~~" };
        if pen.sees(fence) {
            let named = pen.code[pen.at..line].trim_matches(['`', '~', ' ', '\r']).to_string();
            pen.put(Ink::Mark, (line + 1).min(end));
            let mut close = pen.at;
            while close < end && !pen.code[close..end].trim_start_matches(' ').starts_with(fence) {
                close = pen.seek("\n", close, end).map_or(end, |to| to + 1);
            }
            let name = named.split([' ', ',', '{']).next().unwrap_or_default();
            if deep {
                pen.put(Ink::Text, close);
            } else {
                inside(pen, close, name);
            }
            let line = pen.line(end);
            pen.put(Ink::Mark, line);
        } else if pen.here() == b'#' && pen.at < line {
            pen.put(Ink::Word, line);
        } else if pen.here() == b'>' && pen.at < line {
            pen.put(Ink::Note, line);
        } else if pen.sees("<!--") {
            let to = pen.seek("-->", pen.at, end).map_or(end, |to| to + 3);
            pen.put(Ink::Note, to);
            continue;
        } else {
            let digits = pen.bytes[pen.at..line].iter().take_while(|byte| byte.is_ascii_digit()).count();
            if digits > 0 && pen.byte(pen.at + digits) == b'.' {
                pen.put(Ink::Mark, pen.at + digits + 1);
            } else if matches!(pen.here(), b'-' | b'*' | b'+') && pen.byte(pen.at + 1) == b' ' && pen.at < line {
                pen.step(Ink::Mark);
                pen.blank(line);
                if pen.sees("[ ] ") || pen.sees("[x] ") {
                    pen.put(Ink::Flag, (pen.at + 3).min(line));
                }
            }
            prose(pen, line);
        }
        pen.put(Ink::Plain, (line.max(pen.at) + 1).min(end));
    }
}

fn prose(pen: &mut Pen, line: usize) {
    while pen.at < line {
        let byte = pen.here();
        match byte {
            b'`' => {
                let to = pen.seek("`", pen.at + 1, line).map_or(line, |to| to + 1);
                pen.put(Ink::Text, to);
            }
            b'*' | b'_' => {
                let run = pen.bytes[pen.at..line].iter().take_while(|next| **next == byte).count().min(3);
                let mark = &pen.code[pen.at..pen.at + run];
                let from = pen.at + run;
                match pen.seek(mark, from, line).filter(|to| *to > from && pen.bytes[from] != b' ') {
                    Some(to) => pen.put(Ink::Type, to + run),
                    None => pen.put(Ink::Plain, from),
                }
            }
            b'[' => match pen.seek("](", pen.at, line).and_then(|middle| Some((middle, pen.seek(")", middle, line)?))) {
                Some((middle, to)) => {
                    pen.put(Ink::Key, middle + 1);
                    pen.put(Ink::Note, to + 1);
                }
                None => pen.step(Ink::Plain),
            },
            b'<' if pen.byte(pen.at + 1) == b'/' || HTML.iter().any(|name| pen.code[pen.at + 1..line].starts_with(name)) => {
                let to = pen.seek(">", pen.at, line).map_or(line, |to| to + 1);
                pen.put(Ink::Tag, to);
            }
            _ => {
                let to = (pen.at + 1..line).find(|at| matches!(pen.bytes[*at], b'`' | b'*' | b'_' | b'[' | b'<')).unwrap_or(line);
                pen.put(Ink::Plain, to);
            }
        }
    }
}
