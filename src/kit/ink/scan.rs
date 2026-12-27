use super::pen::Pen;
use super::Ink;

pub struct Quote {
    pub open: &'static str,
    pub close: &'static str,
    pub escape: bool,
    pub lines: bool,
    pub hole: &'static str,
}

pub struct Tongue {
    pub line: &'static [&'static str],
    pub block: Option<(&'static str, &'static str)>,
    pub nested: bool,
    pub quotes: &'static [Quote],
    pub words: &'static [&'static str],
    pub types: &'static [&'static str],
    pub fixed: &'static [&'static str],
    pub ways: u32,
}

pub const RUST: u32 = 1;
pub const SCRIPT: u32 = 1 << 1;
pub const TAGS: u32 = 1 << 2;
pub const CASELESS: u32 = 1 << 3;
pub const DOLLAR: u32 = 1 << 4;
pub const AT: u32 = 1 << 5;
pub const HASH: u32 = 1 << 6;
pub const KEYS: u32 = 1 << 7;
pub const COLON: u32 = 1 << 8;
pub const PREFIX: u32 = 1 << 9;
pub const RAW: u32 = 1 << 10;
pub const TAIL: u32 = 1 << 11;

const DEEP: usize = 400;
const MAKERS: [&str; 24] = [
    "class", "const", "def", "defmacro", "defmodule", "defp", "enum", "fn", "fragment", "fun", "func", "function", "interface", "macro_rules", "mod", "module", "namespace", "object", "package", "protocol", "struct", "trait", "type", "union",
];
pub const HTML: [&str; 100] = [
    "a", "abbr", "address", "article", "aside", "audio", "b", "blockquote", "body", "br", "button", "canvas", "caption", "cite", "code", "col", "colgroup", "data", "datalist", "dd", "del", "details", "dialog", "div", "dl", "dt", "em", "embed", "fieldset",
    "figcaption", "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hr", "html", "i", "iframe", "img", "input", "ins", "kbd", "label", "legend", "li", "link", "main", "map", "mark", "menu", "meta", "meter", "nav", "object", "ol",
    "optgroup", "option", "output", "p", "param", "picture", "pre", "progress", "q", "s", "samp", "script", "section", "select", "slot", "small", "source", "span", "strong", "style", "sub", "summary", "sup", "svg", "table", "tbody", "td", "template", "textarea",
    "tfoot", "th", "thead", "time", "title", "tr", "u", "ul", "video",
];

enum Frame {
    Code(u8, usize),
    Text(&'static Quote),
    Tag,
    Kids,
}

pub fn known(list: &[&str], word: &str) -> bool {
    list.binary_search(&word).is_ok()
}

impl Tongue {
    fn is(&self, way: u32) -> bool {
        self.ways & way != 0
    }
}

struct Scan<'p, 'a> {
    pen: &'p mut Pen<'a>,
    end: usize,
    tongue: &'static Tongue,
    frames: Vec<Frame>,
    value: bool,
    last: u8,
    naming: bool,
}

pub fn run(pen: &mut Pen, end: usize, tongue: &'static Tongue) {
    let mut scan = Scan { pen, end, tongue, frames: Vec::new(), value: false, last: b'\n', naming: false };
    while scan.pen.at < end {
        match scan.frames.last() {
            Some(Frame::Text(quote)) => {
                let quote = *quote;
                scan.text(quote);
            }
            Some(Frame::Tag) => scan.tag(),
            Some(Frame::Kids) => scan.kids(),
            _ => scan.code(),
        }
    }
}

impl Scan<'_, '_> {
    fn done(&mut self, ink: Ink, to: usize, value: bool) {
        self.pen.put(ink, to);
        self.value = value;
        self.last = b'a';
        self.naming = false;
    }

    fn enter(&mut self, frame: Frame) {
        if self.frames.len() < DEEP {
            self.frames.push(frame);
        }
    }

    fn text(&mut self, quote: &'static Quote) {
        let end = self.end;
        let mut to = self.pen.at;
        let (stop, hole) = (quote.close.as_bytes(), quote.hole.as_bytes());
        while to < end {
            let byte = self.pen.bytes[to];
            if byte == b'\\' && quote.escape && !(hole.first() == Some(&b'\\') && self.pen.byte(to + 1) == b'(') {
                to += 2;
                continue;
            }
            if byte == stop[0] && self.pen.bytes[to..].starts_with(stop) {
                self.frames.pop();
                self.done(Ink::Text, (to + stop.len()).min(end), true);
                return;
            }
            if byte == b'\n' && !quote.lines {
                self.frames.pop();
                self.done(Ink::Text, to, true);
                return;
            }
            if !hole.is_empty() && byte == hole[0] && self.pen.bytes[to..].starts_with(hole) && self.pen.byte(to + hole.len()) != b'{' && self.frames.len() < DEEP {
                self.pen.put(Ink::Text, to);
                self.done(Ink::Mark, to + if quote.hole == "{$" { 1 } else { hole.len() }, false);
                self.last = b'{';
                self.frames.push(Frame::Code(if hole.ends_with(b"(") { b')' } else { b'}' }, 0));
                return;
            }
            to += 1;
        }
        self.done(Ink::Text, end, true);
    }

    fn tag(&mut self) {
        let end = self.end;
        match self.pen.here() {
            b' ' | b'\t' | b'\r' | b'\n' => self.pen.step(Ink::Plain),
            b'"' | b'\'' => {
                let quote = self.pen.here() as char;
                let to = self.pen.seek(if quote == '"' { "\"" } else { "'" }, self.pen.at + 1, end).map_or(end, |to| to + 1);
                self.pen.put(Ink::Text, to);
            }
            b'{' => {
                self.pen.step(Ink::Plain);
                self.value = false;
                self.last = b'{';
                self.enter(Frame::Code(b'}', 0));
            }
            b'/' if self.pen.byte(self.pen.at + 1) == b'>' => {
                self.frames.pop();
                self.done(Ink::Tag, self.pen.at + 2, true);
            }
            b'>' => {
                self.pen.step(Ink::Tag);
                self.frames.pop();
                self.frames.push(Frame::Kids);
            }
            byte if byte.is_ascii_alphabetic() || byte == b'_' => {
                let to = self.pen.word(self.pen.at, end, b"-:.");
                self.pen.put(Ink::Key, to);
            }
            _ => self.pen.step(Ink::Plain),
        }
    }

    fn kids(&mut self) {
        let end = self.end;
        let mut to = self.pen.at;
        while to < end && !matches!(self.pen.bytes[to], b'<' | b'{') {
            to += 1;
        }
        self.pen.put(Ink::Plain, to);
        if self.pen.at >= end {
            return;
        }
        if self.pen.here() == b'{' {
            self.pen.step(Ink::Plain);
            self.value = false;
            self.last = b'{';
            if self.frames.len() < DEEP {
                self.frames.push(Frame::Code(b'}', 0));
            }
        } else if self.pen.sees("</") {
            let to = self.pen.seek(">", self.pen.at, end).map_or(end, |to| to + 1);
            self.frames.pop();
            self.done(Ink::Tag, to, true);
        } else {
            self.open();
        }
    }

    fn open(&mut self) {
        let to = self.pen.word(self.pen.at + 1, self.end, b"-:.");
        self.pen.put(Ink::Tag, to);
        self.enter(Frame::Tag);
    }

    fn code(&mut self) {
        let (pen, end, tongue) = (&mut *self.pen, self.end, self.tongue);
        let (at, byte) = (pen.at, pen.here());
        match byte {
            b' ' | b'\t' | b'\r' => return pen.blank(end),
            b'\n' => {
                pen.step(Ink::Plain);
                if self.last != b'.' {
                    self.last = if matches!(self.last, b',' | b'(' | b'{' | b'[') { self.last } else { b'\n' };
                }
                if tongue.is(TAGS) && self.last == b'\n' {
                    self.value = false;
                }
                return;
            }
            _ => {}
        }
        if let Some((open, close)) = tongue.block.filter(|(open, _)| pen.sees(open)) {
            let mut to = at + open.len();
            let mut deep = 1;
            while to < end && deep > 0 {
                if pen.bytes[to..].starts_with(close.as_bytes()) {
                    deep -= 1;
                    to += close.len();
                } else if tongue.nested && pen.bytes[to..].starts_with(open.as_bytes()) {
                    deep += 1;
                    to += open.len();
                } else {
                    to += 1;
                }
            }
            return pen.put(Ink::Note, to.min(end));
        }
        if tongue.line.iter().any(|mark| pen.sees(mark)) {
            return pen.put(Ink::Note, pen.line(end));
        }
        if tongue.is(RUST) && byte == b'\'' {
            let to = pen.word(at + 1, end, b"");
            let one = pen.code.get(at + 1..).and_then(|rest| rest.chars().next()).map_or(0, char::len_utf8);
            if to > at + 1 && !(pen.byte(at + 1 + one) == b'\'') {
                return self.done(Ink::Flag, to, false);
            }
            let to = if pen.byte(at + 1) == b'\\' { pen.quoted(end) } else if pen.byte(at + 1 + one) == b'\'' { at + 2 + one } else { at + 1 };
            return self.done(Ink::Text, to, true);
        }
        if let Some(quote) = tongue.quotes.iter().find(|quote| pen.sees(quote.open)) {
            pen.put(Ink::Text, at + quote.open.len());
            return self.enter(Frame::Text(quote));
        }
        if byte.is_ascii_digit() || (byte == b'.' && !self.value && self.last != b'.' && pen.byte(at + 1).is_ascii_digit()) {
            let to = pen.number(end);
            return self.done(Ink::Number, to.max(at + 1), true);
        }
        if byte == b'#' && tongue.is(RUST) && (pen.byte(at + 1) == b'[' || pen.sees("#![")) {
            let mut deep = 0usize;
            let mut to = at;
            while to < end {
                match pen.bytes[to] {
                    b'[' => deep += 1,
                    b']' => {
                        deep = deep.saturating_sub(1);
                        if deep == 0 {
                            to += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                to += 1;
            }
            return pen.put(Ink::Flag, to);
        }
        if byte == b'#' && tongue.is(HASH) && self.last == b'\n' {
            let from = at + 1 + pen.bytes[at + 1..end].iter().take_while(|byte| **byte == b' ').count();
            let to = pen.word(from, end, b"");
            let include = matches!(&pen.code[from..to], "include" | "import");
            pen.put(Ink::Flag, to);
            pen.blank(end);
            if include && pen.here() == b'<' {
                let line = pen.line(end);
                let to = pen.seek(">", pen.at, line).map_or(line, |to| to + 1);
                pen.put(Ink::Text, to);
            }
            return;
        }
        if (byte == b'@' && tongue.is(AT)) || (byte == b'$' && tongue.is(DOLLAR)) {
            let to = pen.word(at + 1, end, b"");
            if to > at + 1 {
                return self.done(if byte == b'@' { Ink::Flag } else { Ink::Key }, to, byte == b'$');
            }
        }
        if byte == b':' && tongue.is(COLON) && self.last != b'a' && self.last != b':' && pen.byte(at + 1).is_ascii_alphabetic() {
            let to = pen.word(at + 1, end, b"?!");
            return self.done(Ink::Number, to, true);
        }
        if byte == b'/' && tongue.is(SCRIPT) && !self.value {
            if let Some(to) = regex(pen, end) {
                return self.done(Ink::Text, to, true);
            }
        }
        if byte == b'<' && tongue.is(TAGS) && !self.value {
            let next = pen.byte(at + 1);
            let to = pen.word(at + 1, end, b"-:.");
            let generic = pen.byte(to) == b',' || pen.code[to..end].starts_with(" extends");
            if (next.is_ascii_alphabetic() && !generic) || next == b'>' {
                return self.open();
            }
        }
        if byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$') || byte >= 0x80 {
            return self.name();
        }
        if let Some(Frame::Code(close, deep)) = self.frames.last_mut() {
            if byte == *close {
                if *deep == 0 {
                    self.frames.pop();
                    let ink = if matches!(self.frames.last(), Some(Frame::Text(_))) { Ink::Mark } else { Ink::Plain };
                    return self.pen.step(ink);
                }
                *deep -= 1;
            } else if (byte, *close) == (b'{', b'}') || (byte, *close) == (b'(', b')') {
                *deep += 1;
            }
        }
        self.value = matches!(byte, b')' | b']' | b'}') && !(byte == b'}' && tongue.is(TAGS));
        self.last = byte;
        if !matches!(byte, b'(' | b'<' | b'*' | b'&') {
            self.naming = false;
        }
        self.pen.step(Ink::Plain);
    }

    fn name(&mut self) {
        let (pen, end, tongue) = (&mut *self.pen, self.end, self.tongue);
        let at = pen.at;
        let more: &[u8] = if tongue.is(SCRIPT) { b"$" } else { b"" };
        let mut to = pen.word(at, end, more).max(at + 1);
        if tongue.is(TAIL) && matches!(pen.byte(to), b'?' | b'!') && pen.byte(to + 1) != b'=' {
            to += 1;
        }
        let to = to.min(end);
        let word = pen.code.get(at..to).unwrap_or_default();
        let next = if to < end { pen.byte(to) } else { 0 };
        if (tongue.is(RAW) || tongue.is(PREFIX)) && word.len() <= 3 && matches!(next, b'"' | b'\'' | b'#') {
            if let Some(stop) = self.prefixed(to) {
                return self.done(Ink::Text, stop, true);
            }
        }
        let (pen, last, naming) = (&mut *self.pen, self.last, self.naming);
        let dotted = last == b'.' && pen.byte(at.wrapping_sub(2)) != b'.';
        let lower;
        let word = if tongue.is(CASELESS) {
            lower = word.to_ascii_lowercase();
            lower.as_str()
        } else {
            word
        };
        if !dotted && known(tongue.words, word) && !(next == b':' && pen.byte(to + 1) != b':' && tongue.is(KEYS) && matches!(last, b',' | b'(' | b'{' | b'[')) {
            let makes = known(&MAKERS, word);
            self.done(Ink::Word, to, false);
            self.naming = makes;
            return;
        }
        if !dotted && known(tongue.fixed, word) {
            return self.done(Ink::Number, to, true);
        }
        if !dotted && known(tongue.types, word) {
            return self.done(Ink::Type, to, true);
        }
        let first = word.as_bytes().first().copied().unwrap_or(0);
        let upper = first.is_ascii_uppercase() && !tongue.is(CASELESS);
        if tongue.is(RUST) {
            let after = pen.byte(to + 1);
            if next == b'!' && after != b'=' {
                let tag = after == b'[' && known(&HTML, word);
                return self.done(if tag { Ink::Tag } else { Ink::Flag }, to + 1, false);
            }
            if next == b'[' && word.len() > 1 && !dotted && known(&HTML, word) && markup(pen, to + 1, end) {
                return self.done(Ink::Tag, to, false);
            }
        }
        if naming && !dotted {
            return self.done(if upper { Ink::Type } else { Ink::Name }, to, true);
        }
        if tongue.is(KEYS) && next == b':' && pen.byte(to + 1) != b':' && matches!(last, b',' | b'(' | b'{' | b'[' | b';') {
            return self.done(Ink::Key, to, true);
        }
        if upper {
            let shout = word.len() > 1 && !word.bytes().any(|byte| byte.is_ascii_lowercase());
            return self.done(if shout && next != b'(' { Ink::Number } else { Ink::Type }, to, true);
        }
        let called = next == b'(' || (tongue.is(RUST) && next == b':' && pen.sees_at(to, "::<"));
        self.done(if called { Ink::Name } else { Ink::Plain }, to, true);
        if called && self.tongue.is(TAGS) {
            self.value = true;
        }
    }

    fn prefixed(&mut self, from: usize) -> Option<usize> {
        let (pen, end) = (&*self.pen, self.end);
        let word = &pen.code[pen.at..from];
        let hashes = pen.bytes[from..end].iter().take_while(|byte| **byte == b'#').count();
        let start = from + hashes;
        if self.tongue.is(PREFIX) {
            let fits = word.bytes().all(|byte| matches!(byte | 32, b'r' | b'b' | b'f' | b'u' | b't'));
            let quote = pen.byte(start);
            if !fits || hashes > 0 || !matches!(quote, b'"' | b'\'') {
                return None;
            }
            let triple = if quote == b'"' { "\"\"\"" } else { "'''" };
            if pen.bytes[start..end].starts_with(triple.as_bytes()) {
                return Some(pen.seek(triple, start + 3, end).map_or(end, |to| to + 3));
            }
            let mut to = start + 1;
            while to < end && pen.bytes[to] != quote && pen.bytes[to] != b'\n' {
                to += if pen.bytes[to] == b'\\' { 2 } else { 1 };
            }
            return Some((to + usize::from(pen.byte(to) == quote)).min(end));
        }
        if pen.byte(start) != b'"' {
            return (word == "b" && hashes == 0 && pen.byte(start) == b'\'').then(|| (start + 1..end).find(|at| pen.bytes[*at] == b'\'' && pen.bytes[*at - 1] != b'\\').map_or(end, |to| to + 1));
        }
        if !self.tongue.is(RUST) {
            let open = (word == "R" || word.ends_with('R')).then(|| pen.seek("(", start, end))??;
            let close = format!("){}\"", &pen.code[start + 1..open]);
            return Some(pen.seek(&close, open, end).map_or(end, |to| to + close.len()));
        }
        match word {
            "r" | "br" | "cr" => {
                let close = format!("\"{}", "#".repeat(hashes));
                Some(pen.seek(&close, start + 1, end).map_or(end, |to| to + close.len()))
            }
            "b" | "c" if hashes == 0 => {
                let mut to = start + 1;
                while to < end && pen.bytes[to] != b'"' {
                    to += if pen.bytes[to] == b'\\' { 2 } else { 1 };
                }
                Some((to + 1).min(end))
            }
            _ => None,
        }
    }
}

impl Pen<'_> {
    fn sees_at(&self, at: usize, text: &str) -> bool {
        self.bytes[at..].starts_with(text.as_bytes())
    }
}

fn markup(pen: &Pen, from: usize, end: usize) -> bool {
    let at = from + pen.bytes[from..end].iter().take_while(|byte| byte.is_ascii_whitespace()).count();
    let word = pen.word(at, end, b"-");
    at > from || pen.byte(at) == b'"' || (word > at && ((pen.byte(word) == b':' && pen.byte(word + 1) != b':') || matches!(pen.byte(word), b'[' | b'!')))
}

fn regex(pen: &Pen, end: usize) -> Option<usize> {
    let mut to = pen.at + 1;
    let mut set = false;
    while to < end {
        match pen.bytes[to] {
            b'\n' => return None,
            b'\\' => to += 1,
            b'[' => set = true,
            b']' => set = false,
            b'/' if !set => return (to > pen.at + 1).then(|| pen.word(to + 1, end, b"")),
            _ => {}
        }
        to += 1;
    }
    None
}
