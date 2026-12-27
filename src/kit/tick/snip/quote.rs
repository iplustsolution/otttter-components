#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tongue {
    #[default]
    Posix,
    Power,
    Batch,
    Plain,
}

impl Tongue {
    pub fn of(prompt: &str) -> Tongue {
        let prompt = prompt.trim();
        let upper = prompt.to_ascii_uppercase();
        let drive = upper.starts_with(|c: char| c.is_ascii_uppercase()) && upper[1..].starts_with(':');
        if upper.starts_with("PS>") || upper.starts_with("PS ") || upper == "PS" || upper == "PWSH>" {
            Tongue::Power
        } else if drive && prompt.ends_with('>') {
            Tongue::Batch
        } else {
            Tongue::Posix
        }
    }

    pub fn named(name: &str) -> Option<Tongue> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "sh" | "bash" | "zsh" | "fish" | "posix" | "shell" => Tongue::Posix,
            "powershell" | "pwsh" | "ps" => Tongue::Power,
            "cmd" | "batch" | "bat" => Tongue::Batch,
            "none" | "text" | "plain" => Tongue::Plain,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Bare,
    Double,
    Single,
    Ansi,
    Paper,
    Note,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Bit {
    Text(String),
    Slot { name: String, place: Place, first: bool, last: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Command,
    More,
    Note,
    Blank,
    Result,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub sort: Sort,
    pub bits: Vec<Bit>,
}

const SMART: [char; 4] = ['\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];
const CURLY: [char; 3] = ['\u{201c}', '\u{201d}', '\u{201e}'];
const SESSIONS: [&str; 3] = ["$ ", "❯ ", "PS> "];

pub fn tidy(value: &str) -> String {
    value
        .chars()
        .filter_map(|c| match c {
            '\n' | '\t' | '\u{2028}' | '\u{2029}' => Some(' '),
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}' => None,
            c if c.is_control() => None,
            c => Some(c),
        })
        .collect()
}

fn single(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn power(value: &str) -> String {
    let mut out = String::from("'");
    for c in value.chars() {
        if c == '\'' || SMART.contains(&c) {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

fn batch(value: &str) -> String {
    let mut out = String::new();
    let mut slashes = 0;
    for c in value.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes));
                slashes = 0;
                out.push('"');
            }
            '%' => {
                out.push_str(&"\\".repeat(slashes));
                slashes = 0;
                out.push_str("\"^%\"");
                continue;
            }
            _ => slashes = 0,
        }
        out.push(c);
    }
    out + &"\\".repeat(slashes)
}

fn safe(value: &str, tongue: Tongue, first: bool) -> bool {
    let extra = match tongue {
        Tongue::Posix => "_@%+=:,./-",
        Tongue::Power => "_./:\\+=-",
        _ => "_./:\\-",
    };
    !value.is_empty() && value.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(c)) && !value.starts_with('=') && !(first && value.starts_with('%'))
}

pub fn quote(value: &str, tongue: Tongue, place: Place, first: bool, last: bool) -> String {
    let value = tidy(value);
    match (tongue, place) {
        (Tongue::Plain, _) | (_, Place::Note) => value,
        (_, Place::Bare) if safe(&value, tongue, first) => value,
        (Tongue::Posix, Place::Bare) => single(&value),
        (Tongue::Posix, Place::Single) => value.replace('\'', "'\\''"),
        (Tongue::Posix, Place::Ansi) => value.replace('\\', "\\\\").replace('\'', "\\'"),
        (Tongue::Posix, Place::Double) => {
            if value.contains(['"', '$', '`', '\\', '!']) {
                format!("\"{}\"", single(&value))
            } else {
                value
            }
        }
        (Tongue::Posix, Place::Paper) => value.replace('\\', "\\\\").replace('$', "\\$").replace('`', "\\`"),
        (Tongue::Power, Place::Bare) if first && !last && !value.is_empty() => {
            value.chars().flat_map(|c| (!c.is_ascii_alphanumeric()).then_some('`').into_iter().chain([c])).collect()
        }
        (Tongue::Power, Place::Bare) => power(&value),
        (Tongue::Power, Place::Double | Place::Paper) => {
            value.chars().flat_map(|c| (matches!(c, '`' | '$' | '"') || CURLY.contains(&c)).then_some('`').into_iter().chain([c])).collect()
        }
        (Tongue::Power, Place::Single | Place::Ansi) => {
            let quoted = power(&value);
            quoted[1..quoted.len() - 1].to_string()
        }
        (Tongue::Batch, Place::Bare) => format!("\"{}\"", batch(&value)),
        (Tongue::Batch, _) => batch(&value),
    }
}

pub fn word(value: &str, tongue: Tongue) -> String {
    quote(value, tongue, Place::Bare, true, true)
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Bare,
    Paren,
    Back,
    Double,
    Single,
    Ansi,
}

struct Reader {
    tongue: Tongue,
    stack: Vec<Mode>,
    papers: Vec<(String, bool, bool)>,
    joined: bool,
}

impl Reader {
    fn mode(&self) -> Mode {
        self.stack.last().copied().unwrap_or(Mode::Bare)
    }

    fn place(&self) -> Place {
        match self.mode() {
            Mode::Double => Place::Double,
            Mode::Single => Place::Single,
            Mode::Ansi => Place::Ansi,
            _ => Place::Bare,
        }
    }

    fn open(&self) -> bool {
        self.joined || !self.stack.is_empty() || !self.papers.is_empty()
    }

    fn paper(&mut self, rest: &str) {
        let (dash, rest) = rest.strip_prefix('-').map_or((false, rest), |rest| (true, rest));
        let rest = rest.trim_start_matches(' ');
        let wide = rest.find(|c: char| c.is_whitespace() || matches!(c, ';' | '|' | '&' | '>' | '<' | ')')).unwrap_or(rest.len());
        let raw = &rest[..wide];
        let end: String = raw.chars().filter(|c| !matches!(c, '\'' | '"' | '\\')).collect();
        if !end.is_empty() {
            self.papers.push((end.clone(), dash, end.len() == raw.len()));
        }
    }

    fn row(&mut self, line: &str, names: &[String]) -> Vec<Bit> {
        let mut bits: Vec<Bit> = Vec::new();
        let paper = self.papers.first().cloned();
        if let Some((end, dash, _)) = &paper {
            if (if *dash { line.trim_start_matches('\t') } else { line }) == end {
                self.papers.remove(0);
                return vec![Bit::Text(line.into())];
            }
        }
        self.joined = false;
        let (mut text, mut at, mut note) = (String::new(), 0, false);
        while let Some(c) = line[at..].chars().next() {
            let rest = &line[at..];
            let before = line[..at].chars().next_back();
            if c == '{' && before != Some('$') {
                if let Some(name) = rest.find('}').map(|end| &rest[1..end]).filter(|name| names.iter().any(|known| known == name)) {
                    let place = match &paper {
                        Some((.., true)) => Place::Paper,
                        Some(_) => Place::Note,
                        None if note => Place::Note,
                        None => self.place(),
                    };
                    let wide = name.len() + 2;
                    let edge = |c: Option<char>| c.map_or(true, |c| c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '<' | '>'));
                    if !text.is_empty() {
                        bits.push(Bit::Text(std::mem::take(&mut text)));
                    }
                    bits.push(Bit::Slot { name: name.into(), place, first: edge(before), last: edge(rest[wide..].chars().next()) });
                    at += wide;
                    continue;
                }
            }
            let mut wide = c.len_utf8();
            if paper.is_none() && !note && self.tongue != Tongue::Plain {
                wide = self.step(c, rest, before, &mut note);
            }
            text.push_str(&rest[..wide]);
            at += wide;
        }
        if !text.is_empty() {
            bits.push(Bit::Text(text));
        }
        if self.tongue != Tongue::Plain && paper.is_none() && !note && matches!(self.mode(), Mode::Bare | Mode::Paren | Mode::Back) {
            let tail = line.trim_end();
            let slash = match self.tongue {
                Tongue::Power => '`',
                Tongue::Batch => '^',
                _ => '\\',
            };
            self.joined = line.ends_with(slash) || (self.tongue != Tongue::Batch && (tail.ends_with('|') || tail.ends_with("&&")));
        }
        bits
    }

    fn step(&mut self, c: char, rest: &str, before: Option<char>, note: &mut bool) -> usize {
        let posix = self.tongue == Tongue::Posix;
        let slash = match self.tongue {
            Tongue::Power => '`',
            Tongue::Batch => '^',
            _ => '\\',
        };
        let two = || c.len_utf8() + rest[c.len_utf8()..].chars().next().map_or(0, char::len_utf8);
        match self.mode() {
            Mode::Single => {
                if c == '\'' {
                    self.stack.pop();
                }
            }
            Mode::Ansi => match c {
                '\\' => return two(),
                '\'' => {
                    self.stack.pop();
                }
                _ => {}
            },
            Mode::Double => match c {
                '"' => {
                    self.stack.pop();
                }
                _ if c == slash && self.tongue != Tongue::Batch => return two(),
                '$' if self.tongue != Tongue::Batch && rest.starts_with("$(") => {
                    self.stack.push(Mode::Paren);
                    return 2;
                }
                '`' if posix => self.stack.push(Mode::Back),
                _ => {}
            },
            mode => {
                let fresh = before.map_or(true, |c| c.is_whitespace() || matches!(c, ';' | '|' | '&' | '('));
                match c {
                    _ if c == slash => return two(),
                    '\'' if posix && before == Some('$') => self.stack.push(Mode::Ansi),
                    '\'' if self.tongue != Tongue::Batch => self.stack.push(Mode::Single),
                    '"' => self.stack.push(Mode::Double),
                    '`' if posix && mode == Mode::Back => {
                        self.stack.pop();
                    }
                    '`' if posix => self.stack.push(Mode::Back),
                    '(' if self.tongue != Tongue::Batch && (mode == Mode::Paren || before == Some('$')) => self.stack.push(Mode::Paren),
                    ')' if mode == Mode::Paren => {
                        self.stack.pop();
                    }
                    '#' if fresh && self.tongue != Tongue::Batch => *note = true,
                    '<' if posix && rest.starts_with("<<<") => return 3,
                    '<' if posix && rest.starts_with("<<") => {
                        self.paper(&rest[2..]);
                        return 2;
                    }
                    _ => {}
                }
            }
        }
        c.len_utf8()
    }
}

fn noted(line: &str, tongue: Tongue) -> bool {
    let line = line.trim_start();
    match tongue {
        Tongue::Plain => false,
        Tongue::Batch => line.starts_with("::") || line.get(..4).is_some_and(|word| word.eq_ignore_ascii_case("rem ")),
        _ => line.starts_with('#'),
    }
}

pub fn read(code: &str, tongue: Tongue, names: &[String]) -> Vec<Row> {
    let lines: Vec<&str> = code.lines().collect();
    let first = lines.iter().copied().find(|line| !line.trim().is_empty() && !noted(line, tongue));
    let session = first.and_then(|line| SESSIONS.into_iter().find(|mark| tongue != Tongue::Plain && line.starts_with(*mark)));
    let script = lines.first().is_some_and(|line| line.starts_with("#!"));
    let mut reader = Reader { tongue, stack: Vec::new(), papers: Vec::new(), joined: false };
    let mut rows = Vec::with_capacity(lines.len());
    for line in lines {
        let going = reader.open();
        let (sort, line) = match session {
            _ if going => (Sort::More, session.and_then(|_| line.strip_prefix("> ")).unwrap_or(line)),
            _ if line.trim().is_empty() => (Sort::Blank, ""),
            _ if noted(line, tongue) => (if script { Sort::Command } else { Sort::Note }, line),
            Some(mark) => match line.strip_prefix(mark) {
                Some(line) => (Sort::Command, line),
                None => (Sort::Result, line),
            },
            None => (Sort::Command, line),
        };
        let bits = match sort {
            Sort::Result | Sort::Blank => vec![Bit::Text(line.into())],
            Sort::Note => match reader.row(line, names) {
                bits if reader.open() => {
                    reader.stack.clear();
                    reader.papers.clear();
                    reader.joined = false;
                    bits
                }
                bits => bits,
            },
            _ => reader.row(line, names),
        };
        rows.push(Row { sort, bits });
    }
    rows
}

pub enum Fill {
    Text(String),
    Raw(String),
    Skip,
    Lost,
}

pub fn write(row: &Row, tongue: Tongue, fill: &dyn Fn(&str) -> Fill) -> Result<String, String> {
    let mut out = String::new();
    let mut skipped = false;
    for bit in &row.bits {
        match bit {
            Bit::Text(text) => {
                let text = if skipped && (out.is_empty() || out.ends_with(' ')) { text.strip_prefix(' ').unwrap_or(text) } else { text };
                out.push_str(text);
                skipped = false;
            }
            Bit::Slot { name, place, first, last } => match fill(name) {
                Fill::Text(value) => out.push_str(&quote(&value, tongue, *place, *first, *last)),
                Fill::Raw(value) => out.push_str(&value),
                Fill::Skip => skipped = true,
                Fill::Lost if row.sort == Sort::Note => out.push_str(name),
                Fill::Lost => return Err(name.clone()),
            },
        }
    }
    Ok(if skipped { out.trim_end().to_string() } else { out })
}

pub fn clip(rows: &[Row], tongue: Tongue, notes: bool, fill: &dyn Fn(&str) -> Fill) -> Result<String, String> {
    let bare = rows.iter().any(|row| matches!(row.sort, Sort::Note | Sort::Result));
    let kept = rows.iter().filter(|row| match row.sort {
        Sort::Note => notes,
        Sort::Result => false,
        Sort::Blank => !bare || notes,
        _ => true,
    });
    let lines = kept.map(|row| write(row, tongue, fill)).collect::<Result<Vec<_>, _>>()?;
    Ok(lines.join("\n").trim_end_matches(['\n', '\r']).to_string())
}
