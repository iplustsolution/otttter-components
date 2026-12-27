use super::link::{entity, normal, safe, target, Refs, REACH};
use std::collections::HashMap;

const DEEP: usize = 24;
const ALT: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Strong,
    Em,
    Del,
    High,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Span {
    Text(String),
    Break,
    Code(String),
    Small(&'static str, String),
    Mark(Mark, Vec<Span>),
    Link { to: Option<String>, title: Option<String>, kids: Vec<Span> },
    Image { src: String, alt: String, title: Option<String> },
    Note(String),
}

struct Run {
    sign: u8,
    left: usize,
    total: usize,
    open: bool,
    shut: bool,
    opens: Vec<Mark>,
    shuts: Vec<Mark>,
}

enum Tok {
    Done(Span),
    Run(Run),
    Bracket(bool),
    Link(Option<String>, Option<String>),
    End,
}

struct Bracket {
    tok: usize,
    image: bool,
    from: usize,
    nests: bool,
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    refs: &'a Refs,
    live: bool,
    toks: Vec<Tok>,
    words: String,
    runs: Vec<usize>,
    brackets: Vec<Bracket>,
    dead: usize,
    ticks: Option<HashMap<usize, usize>>,
    comment: Option<usize>,
}

pub fn plain(spans: &[Span]) -> String {
    fn read(spans: &[Span], out: &mut String) {
        for span in spans {
            match span {
                Span::Text(text) | Span::Code(text) | Span::Small(_, text) => out.push_str(text),
                Span::Break => out.push(' '),
                Span::Mark(_, kids) | Span::Link { kids, .. } => read(kids, out),
                Span::Image { alt, .. } => out.push_str(alt),
                Span::Note(_) => {}
            }
        }
    }
    let mut out = String::new();
    read(spans, &mut out);
    out
}

fn say(out: &mut Vec<Span>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(Span::Text(last)) = out.last_mut() {
        last.push_str(text);
    } else {
        out.push(Span::Text(text.to_string()));
    }
}

fn wide(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
}

fn unfinished(text: &str) -> &str {
    let mut text = text.trim_end();
    for sign in ['*', '_', '~', '=', '`'] {
        let bare = text.trim_end_matches(sign);
        let count = text.len() - bare.len();
        if count == 0 {
            continue;
        }
        let opens = bare.is_empty() || bare.ends_with(char::is_whitespace);
        let half = count == 1 && matches!(sign, '*' | '~' | '=' | '_') && bare.matches(&sign.to_string().repeat(2)).count() % 2 == 1;
        if (opens && count < 4) || half {
            text = bare.trim_end();
        }
        break;
    }
    text
}

pub fn read(text: &str, refs: &Refs, live: bool) -> Vec<Span> {
    let text = if live { unfinished(text) } else { text.trim_end() };
    let mut reader =
        Reader { text, at: 0, refs, live, toks: Vec::new(), words: String::new(), runs: Vec::new(), brackets: Vec::new(), dead: 0, ticks: None, comment: None };
    reader.all();
    reader.flush();
    let runs = reader.pair(0);
    if live {
        reader.settle(runs);
    }
    build(reader.toks)
}

fn build(toks: Vec<Tok>) -> Vec<Span> {
    enum Kind {
        Mark(Mark),
        Link(Option<String>, Option<String>),
    }
    let mut outs: Vec<Vec<Span>> = vec![Vec::new()];
    let mut kinds: Vec<Option<Kind>> = Vec::new();
    let open = |outs: &mut Vec<Vec<Span>>, kinds: &mut Vec<Option<Kind>>, kind: Kind| {
        let fits = outs.len() <= DEEP;
        if fits {
            outs.push(Vec::new());
        }
        kinds.push(fits.then_some(kind));
    };
    let shut = |outs: &mut Vec<Vec<Span>>, kinds: &mut Vec<Option<Kind>>| {
        let Some(Some(kind)) = kinds.pop() else { return };
        let kids = outs.pop().unwrap_or_default();
        let Some(out) = outs.last_mut() else { return };
        out.push(match kind {
            Kind::Mark(mark) => Span::Mark(mark, kids),
            Kind::Link(to, title) => Span::Link { to, title, kids },
        });
    };
    let add = |outs: &mut Vec<Vec<Span>>, span: Span| {
        if let Some(out) = outs.last_mut() {
            match span {
                Span::Text(text) => say(out, &text),
                span => out.push(span),
            }
        }
    };
    for tok in toks {
        match tok {
            Tok::Done(span) => add(&mut outs, span),
            Tok::Bracket(image) => add(&mut outs, Span::Text(if image { "![" } else { "[" }.into())),
            Tok::Link(to, title) => open(&mut outs, &mut kinds, Kind::Link(to, title)),
            Tok::End => shut(&mut outs, &mut kinds),
            Tok::Run(run) => {
                run.shuts.iter().for_each(|_| shut(&mut outs, &mut kinds));
                add(&mut outs, Span::Text(char::from(run.sign).to_string().repeat(run.left)));
                run.opens.into_iter().rev().for_each(|mark| open(&mut outs, &mut kinds, Kind::Mark(mark)));
            }
        }
    }
    while !kinds.is_empty() {
        shut(&mut outs, &mut kinds);
    }
    outs.swap_remove(0)
}

impl Reader<'_> {
    fn flush(&mut self) {
        if !self.words.is_empty() {
            let words = std::mem::take(&mut self.words);
            self.toks.push(Tok::Done(Span::Text(words)));
        }
    }

    fn put(&mut self, span: Span) {
        self.flush();
        self.toks.push(Tok::Done(span));
    }

    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn all(&mut self) {
        while self.at < self.text.len() {
            let bytes = self.text.as_bytes();
            let from = self.at;
            let web = |at: usize| matches!(bytes[at], b'h' | b'w') && (at == 0 || !(bytes[at - 1].is_ascii_alphanumeric() || matches!(bytes[at - 1], b'/' | b'.' | b'@'))) && bare(&self.text[at..]);
            while self.at < bytes.len() && !matches!(bytes[self.at], b'\\' | b'`' | b'*' | b'_' | b'~' | b'=' | b'[' | b']' | b'!' | b'<' | b'&' | b'\n') && !web(self.at) {
                self.at += 1;
            }
            if self.at > from {
                self.words.push_str(&self.text[from..self.at]);
                continue;
            }
            match bytes[from] {
                b'\\' => self.escape(),
                b'`' => self.code(),
                b'*' | b'_' | b'~' | b'=' => self.run(),
                b'[' => self.bracket(false),
                b'!' if self.rest().starts_with("![") => self.bracket(true),
                b']' => self.shut(),
                b'<' => self.angle(),
                b'&' => match entity(self.rest()) {
                    Some((said, size)) => {
                        self.words.push_str(&said);
                        self.at += size;
                    }
                    None => self.one(),
                },
                b'\n' => {
                    let hard = self.words.ends_with("  ");
                    self.words.truncate(self.words.trim_end_matches(' ').len());
                    self.at += 1;
                    if hard {
                        self.put(Span::Break);
                    } else {
                        self.words.push('\n');
                    }
                }
                b'h' | b'w' => self.address(),
                _ => self.one(),
            }
        }
    }

    fn one(&mut self) {
        let size = self.rest().chars().next().map_or(1, char::len_utf8);
        self.words.push_str(&self.text[self.at..self.at + size]);
        self.at += size;
    }

    fn escape(&mut self) {
        match self.text.as_bytes().get(self.at + 1) {
            Some(b'\n') => {
                self.at += 2;
                self.put(Span::Break);
            }
            Some(next) if next.is_ascii_punctuation() => {
                self.words.push(char::from(*next));
                self.at += 2;
            }
            _ => self.one(),
        }
    }

    fn code(&mut self) {
        let bytes = self.text.as_bytes();
        let size = bytes[self.at..].iter().take_while(|byte| **byte == b'`').count();
        let from = self.at + size;
        let text = self.text;
        let ticks = self.ticks.get_or_insert_with(|| {
            let mut all = HashMap::new();
            let mut at = 0;
            let bytes = text.as_bytes();
            while at < bytes.len() {
                let size = bytes[at..].iter().take_while(|byte| **byte == b'`').count();
                if size > 0 {
                    all.insert(size, at);
                }
                at += size.max(1);
            }
            all
        });
        let shuts = ticks.get(&size).is_some_and(|last| *last >= from);
        let mut end = from;
        while shuts && end < bytes.len() {
            let run = bytes[end..].iter().take_while(|byte| **byte == b'`').count();
            if run == size {
                break;
            }
            end += run.max(1);
        }
        if shuts && end < bytes.len() {
            self.at = end + size;
        } else if self.live && size < 3 && !self.text[from..].trim().is_empty() {
            end = bytes.len();
            self.at = end;
        } else {
            self.words.push_str(&self.text[self.at..from]);
            self.at = from;
            return;
        }
        let code = self.text[from..end].replace('\n', " ");
        let padded = code.len() > 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty();
        self.put(Span::Code(if padded { code[1..code.len() - 1].to_string() } else { code }));
    }

    fn run(&mut self) {
        let sign = self.text.as_bytes()[self.at];
        let total = self.text.as_bytes()[self.at..].iter().take_while(|byte| **byte == sign).count();
        let before = self.text[..self.at].chars().next_back();
        let after = self.text[self.at + total..].chars().next();
        let space = |c: Option<char>| c.map_or(true, char::is_whitespace);
        let point = |c: Option<char>| c.is_some_and(|c| !c.is_alphanumeric() && !c.is_whitespace());
        let easy = |c: Option<char>| c.is_some_and(wide);
        let left = !space(after) && (!point(after) || space(before) || point(before) || easy(before));
        let right = !space(before) && (!point(before) || space(after) || point(after) || easy(after));
        let (open, shut) = match sign {
            b'_' => (left && (!right || point(before)), right && (!left || point(after))),
            b'~' => (left && total < 3, right && total < 3),
            b'=' => (left && total == 2, right && total == 2),
            _ => (left, right),
        };
        self.at += total;
        if !open && !shut {
            self.words.push_str(&self.text[self.at - total..self.at]);
            return;
        }
        self.flush();
        self.runs.push(self.toks.len());
        self.toks.push(Tok::Run(Run { sign, left: total, total, open, shut, opens: Vec::new(), shuts: Vec::new() }));
    }

    fn get(&mut self, at: usize) -> Option<&mut Run> {
        match self.toks.get_mut(at) {
            Some(Tok::Run(run)) => Some(run),
            _ => None,
        }
    }

    fn facts(&mut self, at: usize) -> (u8, usize, usize, bool, bool) {
        self.get(at).map_or((0, 0, 0, false, false), |run| (run.sign, run.left, run.total, run.open, run.shut))
    }

    fn pair(&mut self, from: usize) -> Vec<usize> {
        let first = self.runs.partition_point(|at| *at < from);
        let runs = self.runs.split_off(first);
        let mut before: Vec<Option<usize>> = vec![None; runs.len()];
        let mut floor: HashMap<(u8, usize, bool), usize> = HashMap::new();
        for here in 0..runs.len() {
            loop {
                let (sign, left, total, open, shut) = self.facts(runs[here]);
                if !shut || left == 0 {
                    break;
                }
                let key = (sign, total % 3, open);
                let least = floor.get(&key).copied().unwrap_or(0);
                let mut look = before[here];
                let mut found = None;
                while let Some(at) = look.filter(|at| *at >= least) {
                    let (its, _, size, _, both) = self.facts(runs[at]);
                    let fits = match sign {
                        b'~' | b'=' => size == total,
                        _ => !((both || open) && (size + total) % 3 == 0 && !(size % 3 == 0 && total % 3 == 0)),
                    };
                    if its == sign && fits {
                        found = Some(at);
                        break;
                    }
                    look = before[at];
                }
                let Some(at) = found else {
                    floor.insert(key, here);
                    break;
                };
                let mut between = before[here];
                while let Some(lost) = between.filter(|lost| *lost > at) {
                    if let Some(run) = self.get(runs[lost]) {
                        run.open = false;
                    }
                    between = before[lost];
                }
                let there = self.facts(runs[at]).1;
                let (size, mark) = match sign {
                    b'~' => (total, Mark::Del),
                    b'=' => (2, Mark::High),
                    _ if left >= 2 && there >= 2 => (2, Mark::Strong),
                    _ => (1, Mark::Em),
                };
                if let Some(run) = self.get(runs[at]) {
                    run.left -= size.min(run.left);
                    run.opens.push(mark);
                }
                if let Some(run) = self.get(runs[here]) {
                    run.left -= size.min(run.left);
                    run.shuts.push(mark);
                }
                before[here] = if there > size { Some(at) } else { before[at] };
            }
            if here + 1 < runs.len() {
                let (_, left, _, open, _) = self.facts(runs[here]);
                before[here + 1] = if open && left > 0 { Some(here) } else { before[here] };
            }
        }
        runs
    }

    fn settle(&mut self, runs: Vec<usize>) {
        if let Some(bracket) = self.brackets.last() {
            let (tok, image, from) = (bracket.tok, bracket.image, bracket.from);
            let tail = &self.text[from..];
            if tail.len() < 300 && !tail.contains(['\n', ']']) {
                if image {
                    self.toks.truncate(tok);
                } else {
                    self.toks[tok] = Tok::Done(Span::Text(String::new()));
                }
            }
        }
        let last = self.toks.len().saturating_sub(1);
        for at in runs {
            if let Some(run) = self.get(at).filter(|run| run.open && run.left > 0) {
                if at == last && run.shuts.is_empty() {
                    run.left = 0;
                    continue;
                }
                match run.sign {
                    b'~' if run.left == 2 => run.opens.push(Mark::Del),
                    b'=' => run.opens.push(Mark::High),
                    b'*' | b'_' => {
                        if run.left != 2 {
                            run.opens.push(Mark::Em);
                        }
                        if run.left > 1 {
                            run.opens.push(Mark::Strong);
                        }
                    }
                    _ => continue,
                }
                run.left = 0;
            }
        }
    }

    fn bracket(&mut self, image: bool) {
        if !image && self.rest().starts_with("[^") {
            let label = self.text[self.at + 2..].bytes().take(100).take_while(|byte| !matches!(byte, b']' | b'[' | b' ' | b'\n')).count();
            let end = self.at + 2 + label;
            if label > 0 && self.text.as_bytes().get(end) == Some(&b']') {
                let name = normal(&self.text[self.at + 2..end]);
                let known = self.refs.notes.contains_key(&name);
                if known || self.live {
                    if known {
                        self.put(Span::Note(name));
                    }
                    self.at = end + 1;
                    return;
                }
            }
        }
        self.flush();
        if let Some(last) = self.brackets.last_mut() {
            last.nests = true;
        }
        self.at += if image { 2 } else { 1 };
        self.brackets.push(Bracket { tok: self.toks.len(), image, from: self.at, nests: false });
        self.toks.push(Tok::Bracket(image));
    }

    fn shut(&mut self) {
        let Some(bracket) = self.brackets.pop() else { return self.one() };
        let live = bracket.image || self.brackets.len() >= self.dead;
        self.dead = self.dead.min(self.brackets.len());
        if !live {
            return self.one();
        }
        let after = self.at + 1;
        let label = &self.text[bracket.from..self.at];
        let next = self.text.as_bytes().get(after);
        let mut found = (next == Some(&b'(')).then(|| target(&self.text[after..])).flatten().map(|(to, title, size)| (to, title, after + size));
        if found.is_none() && self.live && next == Some(&b'(') && self.text.len() - after < REACH && !self.text[after..].contains([')', '\n']) {
            found = Some((String::from("\u{0}:"), None, self.text.len()));
            if bracket.image {
                self.flush();
                self.toks.truncate(bracket.tok);
                self.runs.retain(|at| *at < bracket.tok);
                self.at = self.text.len();
                return;
            }
        }
        if found.is_none() && !self.refs.links.is_empty() {
            let named = (next == Some(&b'[')).then(|| self.text[after + 1..].bytes().take(REACH).position(|byte| matches!(byte, b']' | b'['))).flatten();
            let named = named.map(|size| (after + 1, after + 1 + size)).filter(|(_, end)| self.text.as_bytes()[*end] == b']');
            let (name, end) = match named {
                Some((from, end)) if end > from => (Some(&self.text[from..end]), end + 1),
                Some((_, end)) => ((!bracket.nests).then_some(label), end + 1),
                None => ((!bracket.nests).then_some(label), after),
            };
            found = name.filter(|name| name.len() < 1000).and_then(|name| self.refs.links.get(&normal(name))).map(|(to, title)| (to.clone(), title.clone(), end));
        }
        let Some((to, title, end)) = found else { return self.one() };
        self.flush();
        if bracket.image {
            let mut alt = String::new();
            for tok in &self.toks[bracket.tok + 1..] {
                match tok {
                    Tok::Done(span) => alt.push_str(&plain(std::slice::from_ref(span))),
                    Tok::Bracket(_) => alt.push('['),
                    _ => {}
                }
                if alt.len() > ALT {
                    break;
                }
            }
            self.toks.truncate(bracket.tok);
            let keep = self.runs.partition_point(|at| *at < bracket.tok);
            self.runs.truncate(keep);
            self.put(match safe(&to) {
                Some(src) => Span::Image { src, alt, title },
                None => Span::Text(alt),
            });
        } else {
            self.pair(bracket.tok);
            for tok in &mut self.toks[bracket.tok + 1..] {
                if let Tok::Done(Span::Link { kids, .. }) = tok {
                    *tok = Tok::Done(Span::Text(plain(kids)));
                }
            }
            self.toks[bracket.tok] = Tok::Link(safe(&to), title);
            self.toks.push(Tok::End);
            self.dead = self.brackets.len();
        }
        self.at = end;
    }

    fn angle(&mut self) {
        let rest = &self.text[self.at..];
        if let Some(note) = rest.strip_prefix("<!--") {
            let last = *self.comment.get_or_insert_with(|| self.text.rfind("-->").unwrap_or(0));
            if last > self.at + 1 {
                if let Some(end) = note.find("-->") {
                    self.at += end + 7;
                    return;
                }
            }
            return self.one();
        }
        let size = rest[1..].bytes().take(REACH).take_while(|byte| !matches!(byte, b'<' | b'>' | b'\n')).count() + 1;
        if rest.as_bytes().get(size) != Some(&b'>') {
            return self.one();
        }
        let inner = &rest[1..size];
        let lower = inner.to_ascii_lowercase();
        if matches!(lower.trim_end_matches([' ', '/']), "br") {
            self.at += size + 1;
            return self.put(Span::Break);
        }
        if let Some(tag) = ["kbd", "sub", "sup"].into_iter().find(|tag| *tag == lower) {
            let body = &rest[size + 1..];
            let long = body.bytes().take(200).take_while(|byte| *byte != b'<').count();
            let end = body.get(long..long + tag.len() + 3).is_some_and(|end| end.to_ascii_lowercase() == format!("</{tag}>"));
            if end && long > 0 {
                let words = body[..long].to_string();
                self.at += size + 1 + long + tag.len() + 3;
                return self.put(Span::Small(tag, words));
            }
            return self.one();
        }
        let spaced = inner.contains(char::is_whitespace);
        let scheme = inner.split_once(':').is_some_and(|(scheme, rest)| scheme.len() > 1 && !rest.is_empty() && scheme.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        let mail = !scheme && inner.split_once('@').is_some_and(|(name, home)| !name.is_empty() && home.contains('.') && !home.contains(['@', '/']) && !name.contains(['/', '"', '=']));
        if spaced || !(scheme || mail) {
            return self.one();
        }
        let label = inner.to_string();
        let to = if mail { format!("mailto:{inner}") } else { inner.to_string() };
        self.at += size + 1;
        self.put(match safe(&to) {
            Some(to) => Span::Link { to: Some(to), title: None, kids: vec![Span::Text(label)] },
            None => Span::Text(label),
        });
    }

    fn address(&mut self) {
        let mut size = self.rest().bytes().take(REACH).take_while(|byte| !byte.is_ascii_whitespace() && !matches!(byte, b'<' | b'`' | b'"')).count();
        while !self.rest().is_char_boundary(size) {
            size -= 1;
        }
        let found = &self.rest()[..size];
        let (mut opens, mut shuts) = (found.matches('(').count(), found.matches(')').count());
        let bytes = found.as_bytes();
        while size > 0 {
            match bytes[size - 1] {
                b')' if shuts > opens => shuts -= 1,
                b'?' | b'!' | b'.' | b',' | b':' | b'*' | b'_' | b'~' | b'\'' | b';' | b']' | b'[' => {}
                b'(' => opens -= 1,
                _ => break,
            }
            size -= 1;
        }
        let size = found[..size].find(|c: char| matches!(c, ']' | '[') || wide(c)).unwrap_or(size);
        let label = found[..size].to_string();
        if label.is_empty() {
            return self.one();
        }
        self.at += size;
        let to = if label.starts_with('w') { format!("https://{label}") } else { label.clone() };
        self.put(match safe(&to) {
            Some(to) => Span::Link { to: Some(to), title: None, kids: vec![Span::Text(label)] },
            None => Span::Text(label),
        });
    }
}

fn bare(text: &str) -> bool {
    ["https://", "http://", "www."].iter().any(|start| text.strip_prefix(start).is_some_and(|rest| rest.starts_with(char::is_alphanumeric)))
}
