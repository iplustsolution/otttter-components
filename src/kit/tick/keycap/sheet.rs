use super::super::sect::Run;
use crate::Visual;
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct KeyRow {
    pub text: String,
    pub keys: String,
    pub group: String,
    pub hint: Option<String>,
    pub icon: Option<Visual>,
    pub badge: Option<String>,
    pub run: Option<Run>,
    pub off: bool,
}

pub fn keyrow(text: impl ToString, keys: impl ToString) -> KeyRow {
    KeyRow { text: text.to_string(), keys: keys.to_string(), ..KeyRow::default() }
}

impl KeyRow {
    pub fn group(mut self, name: impl ToString) -> KeyRow {
        self.group = name.to_string();
        self
    }

    pub fn hint(mut self, text: impl ToString) -> KeyRow {
        self.hint = Some(text.to_string());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> KeyRow {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, text: impl ToString) -> KeyRow {
        self.badge = Some(text.to_string());
        self
    }

    pub fn run(mut self, run: impl Fn() + 'static) -> KeyRow {
        self.run = Some(Rc::new(run));
        self
    }

    pub fn disabled(mut self) -> KeyRow {
        self.off = true;
        self
    }

    pub fn finds(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let combo = super::KeyCombo::read(&self.keys);
        let spoken = combo.spoken(super::KeySystem::Unknown).to_lowercase();
        let text = format!("{} {} {} {spoken}", self.text, self.group, self.hint.as_deref().unwrap_or_default()).to_lowercase();
        let keys = combo.text();
        keys == query || super::KeyCombo::read(&query).text() == keys || query.split_whitespace().all(|word| text.contains(word))
    }
}

#[derive(Clone, Default)]
pub struct KeyRows(pub Vec<KeyRow>);

impl<A: ToString, B: ToString> From<(A, B)> for KeyRow {
    fn from((text, keys): (A, B)) -> KeyRow {
        keyrow(text, keys)
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for KeyRow {
    fn from((text, keys, group): (A, B, C)) -> KeyRow {
        keyrow(text, keys).group(group)
    }
}

impl<R: Into<KeyRow>> From<Vec<R>> for KeyRows {
    fn from(all: Vec<R>) -> KeyRows {
        KeyRows(all.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<KeyRow>, const N: usize> From<[R; N]> for KeyRows {
    fn from(all: [R; N]) -> KeyRows {
        KeyRows(all.into_iter().map(Into::into).collect())
    }
}

impl KeyRows {
    pub fn groups<'a>(&'a self, query: &str) -> Vec<(&'a str, Vec<(usize, &'a KeyRow)>)> {
        let mut out: Vec<(&str, Vec<(usize, &KeyRow)>)> = Vec::new();
        for (at, row) in self.0.iter().enumerate().filter(|(_, row)| query.trim().is_empty() || row.finds(query)) {
            match out.iter_mut().find(|(name, _)| *name == row.group) {
                Some((_, list)) => list.push((at, row)),
                None => out.push((&row.group, vec![(at, row)])),
            }
        }
        out
    }
}
