use crate::{Num, Visual};

const FIELD: char = '\u{1f}';
const ITEM: char = '\u{1e}';
pub const NOTE: char = '\u{1d}';

pub const UNDO_MS: u32 = 8_000;
const LEAST_MS: f64 = 4_000.0;
const MOST_MS: f64 = 14_000.0;
const LETTER_MS: f64 = 52.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastButton {
    pub name: String,
    pub href: String,
    pub undo: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastFile {
    pub name: String,
    pub size: String,
    pub progress: f64,
    pub failed: bool,
}

impl<A: Into<String>, B: Into<String>, C: Into<Num>> From<(A, B, C)> for ToastFile {
    fn from((name, size, progress): (A, B, C)) -> ToastFile {
        let progress = progress.into().get();
        ToastFile { name: name.into(), size: size.into(), progress: progress.clamp(0.0, 100.0), failed: progress < 0.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastFiles(pub Vec<ToastFile>);

impl<F: Into<ToastFile>, const N: usize> From<[F; N]> for ToastFiles {
    fn from(files: [F; N]) -> ToastFiles {
        ToastFiles(files.into_iter().map(Into::into).collect())
    }
}

impl<F: Into<ToastFile>> From<Vec<F>> for ToastFiles {
    fn from(files: Vec<F>) -> ToastFiles {
        ToastFiles(files.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastNote {
    pub id: u32,
    pub turn: u32,
    pub kind: String,
    pub title: String,
    pub text: String,
    pub color: String,
    pub icon: String,
    pub look: String,
    pub badge: String,
    pub from: String,
    pub stamp: String,
    pub avatar: String,
    pub image: String,
    pub code: String,
    pub amount: String,
    pub date: String,
    pub progress: Option<f64>,
    pub steps: Option<(u32, u32)>,
    pub buttons: Vec<ToastButton>,
    pub choices: Vec<String>,
    pub field: Option<String>,
    pub files: Vec<ToastFile>,
    pub rows: Vec<(String, String)>,
    pub time: Option<u32>,
    pub count: u32,
    pub born: f64,
    pub(crate) key: String,
    pub(crate) owner: String,
    pub(crate) hands: bool,
}

pub fn clean(text: &str) -> String {
    text.replace(['\u{0}', FIELD, ITEM, NOTE], "")
}

fn put(out: &mut String, mark: char, value: &str) {
    if !value.is_empty() {
        out.push(mark);
        out.push_str(&clean(value));
        out.push(FIELD);
    }
}

fn several(out: &mut String, mark: char, values: &[&str]) {
    out.push(mark);
    out.push_str(&values.iter().map(|value| clean(value)).collect::<Vec<_>>().join(&ITEM.to_string()));
    out.push(FIELD);
}

fn pieces(value: &str) -> (String, String, String) {
    let mut parts = value.split(ITEM).map(str::to_string);
    let mut next = || parts.next().unwrap_or_default();
    (next(), next(), next())
}

impl ToastNote {
    pub fn new(kind: &str, title: impl Into<String>) -> ToastNote {
        ToastNote { kind: kind.into(), title: title.into(), count: 1, ..ToastNote::default() }
    }

    pub fn write(&self) -> String {
        let mut out = String::with_capacity(96);
        let number = |number: u32| if number == 0 { String::new() } else { number.to_string() };
        for (mark, value) in [
            ('i', number(self.id)),
            ('u', number(self.turn)),
            ('n', number(self.count)),
            ('z', format!("{:.0}", self.born)),
            ('T', self.time.map(|time| time.to_string()).unwrap_or_default()),
            ('P', self.progress.map(|progress| progress.to_string()).unwrap_or_default()),
            ('S', self.steps.map(|(at, all)| format!("{at}/{all}")).unwrap_or_default()),
            ('H', if self.hands { "1".into() } else { String::new() }),
        ] {
            put(&mut out, mark, &value);
        }
        for (mark, value) in [
            ('K', &self.kind),
            ('t', &self.title),
            ('x', &self.text),
            ('c', &self.color),
            ('I', &self.icon),
            ('l', &self.look),
            ('b', &self.badge),
            ('f', &self.from),
            ('s', &self.stamp),
            ('a', &self.avatar),
            ('p', &self.image),
            ('C', &self.code),
            ('A', &self.amount),
            ('d', &self.date),
            ('k', &self.key),
            ('o', &self.owner),
        ] {
            put(&mut out, mark, value);
        }
        for button in &self.buttons {
            several(&mut out, 'B', &[&button.name, &button.href, if button.undo { "u" } else { "" }]);
        }
        for choice in &self.choices {
            several(&mut out, 'h', &[choice]);
        }
        if let Some(field) = &self.field {
            several(&mut out, 'q', &[field]);
        }
        for file in &self.files {
            several(&mut out, 'F', &[&file.name, &file.size, &if file.failed { "-1".into() } else { file.progress.to_string() }]);
        }
        for (name, value) in &self.rows {
            several(&mut out, 'r', &[name, value]);
        }
        out
    }

    pub fn read(text: &str) -> Option<ToastNote> {
        let mut note = ToastNote::default();
        for field in text.split(FIELD).filter(|field| !field.is_empty()) {
            let mark = field.chars().next()?;
            let value = &field[mark.len_utf8()..];
            let whole = || value.parse::<u32>().unwrap_or_default();
            match mark {
                'i' => note.id = whole(),
                'u' => note.turn = whole(),
                'n' => note.count = whole(),
                'z' => note.born = value.parse().unwrap_or_default(),
                'T' => note.time = value.parse().ok(),
                'P' => note.progress = value.parse().ok(),
                'S' => note.steps = value.split_once('/').and_then(|(at, all)| Some((at.parse().ok()?, all.parse().ok()?))),
                'H' => note.hands = true,
                'K' => note.kind = value.into(),
                't' => note.title = value.into(),
                'x' => note.text = value.into(),
                'c' => note.color = value.into(),
                'I' => note.icon = value.into(),
                'l' => note.look = value.into(),
                'b' => note.badge = value.into(),
                'f' => note.from = value.into(),
                's' => note.stamp = value.into(),
                'a' => note.avatar = value.into(),
                'p' => note.image = value.into(),
                'C' => note.code = value.into(),
                'A' => note.amount = value.into(),
                'd' => note.date = value.into(),
                'k' => note.key = value.into(),
                'o' => note.owner = value.into(),
                'B' => {
                    let (name, href, undo) = pieces(value);
                    note.buttons.push(ToastButton { name, href, undo: undo == "u" });
                }
                'h' => note.choices.push(value.into()),
                'q' => note.field = Some(value.into()),
                'F' => {
                    let (name, size, progress) = pieces(value);
                    note.files.push(ToastFile::from((name, size, progress.parse::<f64>().unwrap_or_default())));
                }
                'r' => {
                    let (name, value, _) = pieces(value);
                    note.rows.push((name, value));
                }
                _ => {}
            }
        }
        (note.id > 0).then_some(note)
    }

    pub fn has(&self, word: &str) -> bool {
        self.look.split_whitespace().any(|own| own == word)
    }

    pub fn busy(&self) -> bool {
        self.kind == "busy"
    }

    pub fn urgent(&self) -> bool {
        matches!(self.kind.as_str(), "bad" | "warn" | "danger" | "warning" | "error")
    }

    pub fn lasts(&self) -> u32 {
        if let Some(time) = self.time {
            return time;
        }
        let waits = self.busy() || self.progress.is_some_and(|progress| progress < 100.0) && self.kind != "good" || matches!(self.kind.as_str(), "bad" | "danger" | "error");
        let asks = self.field.is_some() || !self.choices.is_empty() || self.has("call") || self.has("ask") || self.has("cookie");
        if waits || asks {
            return 0;
        }
        let letters = self.title.chars().count() + self.text.chars().count() + self.rows.iter().map(|(name, value)| name.len() + value.len()).sum::<usize>();
        let read = (LEAST_MS + letters.saturating_sub(24) as f64 * LETTER_MS) * if self.urgent() { 1.4 } else { 1.0 };
        let read = read.clamp(LEAST_MS, MOST_MS) as u32;
        if self.buttons.is_empty() { read } else { read.max(UNDO_MS) }
    }

    pub fn same(&self, other: &ToastNote) -> bool {
        self.key.is_empty() && other.key.is_empty() && self.kind == other.kind && self.title == other.title && self.text == other.text && self.look == other.look && !self.busy() && !self.hands && !other.hands
    }

    pub fn told(&self, other: &ToastNote) -> bool {
        self.kind == other.kind && self.title == other.title && self.text == other.text && self.count == other.count && self.steps == other.steps
    }

    pub fn visual(&self) -> Option<Visual> {
        (!self.icon.is_empty()).then(|| Visual::from(self.icon.clone()))
    }
}
