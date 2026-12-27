use std::collections::HashMap;

use super::sign;
use crate::kit::sect::Run;
use crate::{Rows, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weight {
    Hint,
    Warning,
    #[default]
    Error,
}

#[derive(Clone)]
pub struct Cure {
    pub label: String,
    pub run: Run,
}

#[derive(Clone, Default)]
pub struct ToFix {
    pub name: String,
    pub text: String,
    pub field: Option<String>,
    pub sort: Option<String>,
    pub how: Option<String>,
    pub value: Option<String>,
    pub section: Option<String>,
    pub step: Option<String>,
    pub row: Option<String>,
    pub column: Option<String>,
    pub file: Option<String>,
    pub code: Option<String>,
    pub icon: Option<Visual>,
    pub weight: Weight,
    pub cures: Vec<Cure>,
    pub rules: Vec<(String, bool)>,
    pub sides: Option<(String, String)>,
    pub times: usize,
    pub link: Option<(String, String)>,
    pub words: Vec<&'static str>,
}

pub fn tofix(name: impl Into<String>, text: impl Into<String>) -> ToFix {
    ToFix { name: name.into(), text: text.into(), times: 1, ..ToFix::default() }
}

fn kept(text: impl Into<String>) -> Option<String> {
    Some(text.into()).filter(|text| !text.trim().is_empty())
}

impl ToFix {
    pub fn field(mut self, id: impl Into<String>) -> ToFix {
        let id: String = id.into();
        self.field = kept(id.trim_start_matches('#'));
        self
    }

    pub fn how(mut self, text: impl Into<String>) -> ToFix {
        self.how = kept(text);
        self
    }

    pub fn value(mut self, text: impl Into<String>) -> ToFix {
        self.value = kept(text);
        self
    }

    pub fn kind(mut self, kind: impl Into<String>) -> ToFix {
        self.sort = kept(kind);
        self
    }

    pub fn section(mut self, name: impl Into<String>) -> ToFix {
        self.section = kept(name);
        self
    }

    pub fn step(mut self, step: impl ToString) -> ToFix {
        self.step = kept(step.to_string());
        self
    }

    pub fn row(mut self, row: impl ToString) -> ToFix {
        self.row = kept(row.to_string());
        self
    }

    pub fn column(mut self, name: impl Into<String>) -> ToFix {
        self.column = kept(name);
        self
    }

    pub fn file(mut self, name: impl Into<String>) -> ToFix {
        self.file = kept(name);
        self
    }

    pub fn code(mut self, code: impl Into<String>) -> ToFix {
        self.code = kept(code);
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> ToFix {
        self.icon = Some(icon.into());
        self
    }

    pub fn fix(mut self, label: impl Into<String>, run: impl Fn() + 'static) -> ToFix {
        self.cures.push(Cure { label: label.into(), run: std::rc::Rc::new(run) });
        self
    }

    pub fn rules<T: Into<String>>(mut self, rules: impl IntoIterator<Item = (T, bool)>) -> ToFix {
        self.rules = rules.into_iter().map(|(text, met)| (text.into(), met)).collect();
        self
    }

    pub fn sides(mut self, mine: impl Into<String>, theirs: impl Into<String>) -> ToFix {
        self.sides = Some((mine.into(), theirs.into()));
        self
    }

    pub fn times(mut self, count: usize) -> ToFix {
        self.times = count.max(1);
        self
    }

    pub fn more(mut self, label: impl Into<String>, href: impl Into<String>) -> ToFix {
        self.link = Some((label.into(), href.into()));
        self
    }

    pub fn warn(mut self) -> ToFix {
        self.weight = Weight::Warning;
        self
    }

    pub fn hint(mut self) -> ToFix {
        self.weight = Weight::Hint;
        self
    }

    pub fn skippable(self) -> ToFix {
        self.word("skippable")
    }

    pub fn busy(self) -> ToFix {
        self.word("busy")
    }

    pub fn secret(self) -> ToFix {
        self.word("secret")
    }

    fn word(mut self, word: &'static str) -> ToFix {
        self.words.push(word);
        self
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    pub fn counts(&self) -> bool {
        self.weight != Weight::Hint
    }

    pub fn sign(&self) -> &'static str {
        match (self.sort.as_deref().and_then(sign::known), self.weight) {
            (Some(known), _) => known,
            (_, Weight::Hint) => "bulb",
            (_, Weight::Warning) => "warn",
            _ => sign::guess(&self.name, &self.text, self.field.as_deref().unwrap_or_default()),
        }
    }

    fn names(&self) -> [&str; 3] {
        [&self.name, self.field.as_deref().unwrap_or_default(), self.column.as_deref().unwrap_or_default()]
    }

    pub fn private(&self) -> bool {
        self.has("secret") || self.names().into_iter().any(sign::private)
    }

    pub fn guarded(self) -> ToFix {
        if self.names().into_iter().any(sign::money) {
            self.secret()
        } else {
            self
        }
    }

    pub fn shown(&self) -> Option<String> {
        self.value.as_ref().map(|value| if self.private() { "\u{2022}".repeat(8) } else { value.clone() })
    }

    pub fn head(&self) -> String {
        match (self.name.is_empty(), self.text.is_empty()) {
            (true, _) => self.text.clone(),
            (_, true) => self.name.clone(),
            _ => format!("{}: {}", self.name, self.text),
        }
    }

    pub fn told(&self) -> String {
        let mut out = String::new();
        let mut place = |name: &str, text: &Option<String>| {
            if let Some(text) = text {
                out.push_str(&format!("{name} {text}, "));
            }
        };
        place("step", &self.step);
        place("row", &self.row);
        place("column", &self.column);
        if let Some(file) = &self.file {
            out.push_str(&format!("{file}, "));
        }
        out.push_str(&self.head());
        if let Some(value) = self.shown() {
            out.push_str(&format!(" ({value})"));
        }
        if let Some(code) = &self.code {
            out.push_str(&format!(" [{code}]"));
        }
        if self.times > 1 {
            out.push_str(&format!(" x{}", self.times));
        }
        out
    }

    pub fn hits(&self, needle: &str) -> bool {
        self.told().to_lowercase().contains(needle) || [&self.how, &self.section].into_iter().flatten().any(|text| text.to_lowercase().contains(needle))
    }

    fn cells(cells: Vec<String>) -> ToFix {
        let mut cells = cells.into_iter();
        let text = cells.next().unwrap_or_default();
        let made = tofix("", text).field(cells.next().unwrap_or_default());
        let made = ToFix { name: cells.next().unwrap_or_default(), ..made };
        match cells.next() {
            Some(how) => made.how(how),
            None => made,
        }
    }
}

impl From<&ToFix> for ToFix {
    fn from(one: &ToFix) -> ToFix {
        one.clone()
    }
}

impl From<Strs> for ToFix {
    fn from(cells: Strs) -> ToFix {
        ToFix::cells(cells.0)
    }
}

impl From<&str> for ToFix {
    fn from(text: &str) -> ToFix {
        tofix("", text)
    }
}

impl From<String> for ToFix {
    fn from(text: String) -> ToFix {
        tofix("", text)
    }
}

impl From<&String> for ToFix {
    fn from(text: &String) -> ToFix {
        tofix("", text.as_str())
    }
}

impl<S: ToString, const N: usize> From<[S; N]> for ToFix {
    fn from(cells: [S; N]) -> ToFix {
        ToFix::cells(cells.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString, const N: usize> From<&[S; N]> for ToFix {
    fn from(cells: &[S; N]) -> ToFix {
        ToFix::cells(cells.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString> From<Vec<S>> for ToFix {
    fn from(cells: Vec<S>) -> ToFix {
        ToFix::cells(cells.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString> From<&Vec<S>> for ToFix {
    fn from(cells: &Vec<S>) -> ToFix {
        ToFix::cells(cells.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString> From<&[S]> for ToFix {
    fn from(cells: &[S]) -> ToFix {
        ToFix::cells(cells.iter().map(ToString::to_string).collect())
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for ToFix {
    fn from((text, field): (A, B)) -> ToFix {
        ToFix::cells(vec![text.to_string(), field.to_string()])
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for ToFix {
    fn from((text, field, name): (A, B, C)) -> ToFix {
        ToFix::cells(vec![text.to_string(), field.to_string(), name.to_string()])
    }
}

#[derive(Clone, Default)]
pub struct ToFixes(pub Vec<ToFix>);

impl From<Rows> for ToFixes {
    fn from(rows: Rows) -> ToFixes {
        ToFixes(rows.0.into_iter().map(ToFix::from).collect())
    }
}

impl<T: Into<ToFix>> From<Vec<T>> for ToFixes {
    fn from(all: Vec<T>) -> ToFixes {
        ToFixes(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<ToFix>, const N: usize> From<[T; N]> for ToFixes {
    fn from(all: [T; N]) -> ToFixes {
        ToFixes(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Clone + Into<ToFix>> From<&Vec<T>> for ToFixes {
    fn from(all: &Vec<T>) -> ToFixes {
        ToFixes(all.iter().cloned().map(Into::into).collect())
    }
}

impl<T: Clone + Into<ToFix>> From<&[T]> for ToFixes {
    fn from(all: &[T]) -> ToFixes {
        ToFixes(all.iter().cloned().map(Into::into).collect())
    }
}

impl<T: Into<ToFix>> From<Option<T>> for ToFixes {
    fn from(one: Option<T>) -> ToFixes {
        ToFixes(one.into_iter().map(Into::into).collect())
    }
}

pub fn keyed(all: Vec<ToFix>) -> Vec<(String, ToFix)> {
    let mut seen: HashMap<String, usize> = HashMap::with_capacity(all.len());
    all.into_iter()
        .map(|one| {
            let place = [&one.row, &one.column, &one.file].into_iter().flatten().map(String::as_str).collect::<Vec<_>>().join("/");
            let base = one.field.clone().unwrap_or_else(|| if place.is_empty() { one.head() } else { format!("{place}/{}", one.name) });
            let count = seen.entry(base.clone()).or_insert(0);
            *count += 1;
            (if *count == 1 { base } else { format!("{base} {count}") }, one)
        })
        .collect()
}

pub fn alike(all: Vec<ToFix>) -> Vec<ToFix> {
    let mut first: HashMap<(String, String, Option<String>), usize> = HashMap::new();
    let mut out: Vec<ToFix> = Vec::new();
    for one in all {
        let same = (one.name.clone(), one.text.clone(), one.column.clone());
        match first.get(&same) {
            Some(at) if one.field.is_none() => {
                let known = &mut out[*at];
                known.times += one.times;
                if let (Some(rows), Some(row)) = (&mut known.row, &one.row) {
                    if rows.split(", ").count() < 4 {
                        rows.push_str(&format!(", {row}"));
                    } else if !rows.ends_with('\u{2026}') {
                        rows.push_str(", \u{2026}");
                    }
                }
            }
            _ => {
                first.insert(same, out.len());
                out.push(one);
            }
        }
    }
    out
}

fn quoted(text: &str, comma: bool) -> String {
    let risky = text.trim_start().starts_with(['=', '+', '-', '@', '\t', '\r']);
    let safe = if comma && risky { format!("'{text}") } else { text.to_string() };
    if comma && safe.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", safe.replace('"', "\"\""))
    } else {
        safe
    }
}

pub fn text_of(all: &[ToFix]) -> String {
    all.iter().enumerate().map(|(at, one)| format!("{}. {}", at + 1, one.told())).collect::<Vec<_>>().join("\n")
}

pub fn csv_of(all: &[ToFix]) -> String {
    type Pick = fn(&ToFix) -> Option<String>;
    let picks: [(&str, Pick); 9] = [
        ("Step", |one| one.step.clone()),
        ("Row", |one| one.row.clone()),
        ("Column", |one| one.column.clone()),
        ("File", |one| one.file.clone()),
        ("Field", |one| Some(one.name.clone()).filter(|name| !name.is_empty())),
        ("Value", ToFix::shown),
        ("Problem", |one| Some(one.text.clone())),
        ("How to fix", |one| one.how.clone()),
        ("Code", |one| one.code.clone()),
    ];
    let used: Vec<(&str, Pick)> = picks.into_iter().filter(|(name, pick)| *name == "Problem" || all.iter().any(|one| pick(one).is_some())).collect();
    let mut out = used.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(",");
    for one in all {
        out.push('\n');
        out.push_str(&used.iter().map(|(_, pick)| quoted(&pick(one).unwrap_or_default(), true)).collect::<Vec<_>>().join(","));
    }
    out
}

#[derive(Default)]
pub struct FormRead(Vec<ToFix>);

impl FormRead {
    pub fn add(&mut self, name: impl Into<String>, id: impl Into<String>, error: Option<String>, value: impl Into<String>) {
        if let Some(error) = error {
            self.0.push(tofix(name, error).field(id).value(value).guarded());
        }
    }

    pub fn done(self) -> ToFixes {
        ToFixes(self.0)
    }
}
