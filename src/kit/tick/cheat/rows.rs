use std::rc::Rc;

use crate::kit::keycap::names::{same, KeyChord, KeyCombo, KeySystem};
use crate::kit::keycap::KeyRow;
use crate::kit::sect::Run;
use crate::{Rows, Visual};

pub const MOST: usize = 64;

#[derive(Clone, Default)]
pub struct KbdRow {
    pub keys: String,
    pub text: String,
    pub id: String,
    pub group: String,
    pub scope: String,
    pub at: String,
    pub hint: Option<String>,
    pub also: String,
    pub icon: Option<Visual>,
    pub badge: Option<String>,
    pub run: Option<Run>,
    pub off: bool,
    pub fixed: bool,
    pub always: bool,
}

pub fn kbdrow(keys: impl ToString, text: impl ToString) -> KbdRow {
    KbdRow { keys: keys.to_string(), text: text.to_string(), ..KbdRow::default() }
}

fn word(text: &str) -> String {
    text.chars().filter(|letter| letter.is_alphanumeric() || matches!(letter, '-' | '_')).collect()
}

impl KbdRow {
    pub fn id(mut self, id: impl ToString) -> KbdRow {
        self.id = id.to_string();
        self
    }

    pub fn group(mut self, name: impl ToString) -> KbdRow {
        self.group = name.to_string();
        self
    }

    pub fn scope(mut self, name: impl ToString) -> KbdRow {
        self.scope = word(&name.to_string());
        self
    }

    pub fn at(mut self, element: impl ToString) -> KbdRow {
        self.at = word(&element.to_string());
        self
    }

    pub fn hint(mut self, text: impl ToString) -> KbdRow {
        self.hint = Some(text.to_string());
        self
    }

    pub fn also(mut self, words: impl ToString) -> KbdRow {
        self.also = words.to_string();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> KbdRow {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, text: impl ToString) -> KbdRow {
        self.badge = Some(text.to_string());
        self
    }

    pub fn run(mut self, run: impl Fn() + 'static) -> KbdRow {
        self.run = Some(Rc::new(run));
        self
    }

    pub fn disabled(mut self) -> KbdRow {
        self.off = true;
        self
    }

    pub fn fixed(mut self) -> KbdRow {
        self.fixed = true;
        self
    }

    pub fn always(mut self) -> KbdRow {
        self.always = true;
        self
    }

    pub fn finds(&self, keys: &str, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let combo = KeyCombo::read(keys);
        let text = format!("{} {} {} {} {}", self.text, self.group, self.hint.as_deref().unwrap_or_default(), self.also, combo.spoken(KeySystem::Unknown)).to_lowercase();
        combo.text() == query || KeyCombo::read(&query).text() == combo.text() || query.split_whitespace().all(|word| text.contains(word))
    }
}

impl From<KeyRow> for KbdRow {
    fn from(row: KeyRow) -> KbdRow {
        KbdRow { keys: row.keys, text: row.text, group: row.group, hint: row.hint, icon: row.icon, badge: row.badge, run: row.run, off: row.off, ..KbdRow::default() }
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for KbdRow {
    fn from((keys, text): (A, B)) -> KbdRow {
        kbdrow(keys, text)
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for KbdRow {
    fn from((keys, text, group): (A, B, C)) -> KbdRow {
        kbdrow(keys, text).group(group)
    }
}

#[derive(Clone, Default)]
pub struct KbdRows(pub Vec<KbdRow>);

impl<R: Into<KbdRow>> From<Vec<R>> for KbdRows {
    fn from(all: Vec<R>) -> KbdRows {
        KbdRows(all.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<KbdRow>, const N: usize> From<[R; N]> for KbdRows {
    fn from(all: [R; N]) -> KbdRows {
        KbdRows(all.into_iter().map(Into::into).collect())
    }
}

pub fn gather(old: Option<Rows>, new: Option<KbdRows>) -> Vec<KbdRow> {
    let old = old.unwrap_or_default().0.into_iter().map(|row| {
        let at = |place: usize| row.get(place).cloned().unwrap_or_default();
        kbdrow(at(0).replace("⌘+", "mod+").replace("Cmd+", "mod+"), at(1)).group(at(2))
    });
    let mut all: Vec<KbdRow> = old.chain(new.unwrap_or_default().0).collect();
    for at in 0..all.len() {
        let wanted: String = if all[at].id.is_empty() { &all[at].text } else { &all[at].id }.to_lowercase().split_whitespace().collect::<Vec<_>>().join("-").replace('=', "-");
        let mut name = if wanted.is_empty() { format!("row-{at}") } else { wanted };
        if all[..at].iter().any(|row| row.id == name) {
            name = format!("{name}-{at}");
        }
        all[at].id = name;
    }
    all
}

pub fn clash(one: &KbdRow, two: &KbdRow) -> bool {
    one.scope.is_empty() || two.scope.is_empty() || one.scope == two.scope
}

pub fn starts(one: &str, two: &str, system: KeySystem) -> bool {
    let ways = |text: &str| KeyCombo::read(text).ways;
    let text = |way: &[KeyChord]| KeyCombo { ways: vec![way.to_vec()] }.text();
    ways(one).iter().any(|short| ways(two).iter().any(|long| {
        let least = short.len().min(long.len());
        least > 0 && same(&text(&short[..least]), &text(&long[..least]), system)
    }))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KbdMap {
    pub name: String,
    pub keys: Vec<(String, String)>,
}

pub fn kbdmap<A: ToString, B: ToString>(name: impl ToString, keys: impl IntoIterator<Item = (A, B)>) -> KbdMap {
    KbdMap { name: name.to_string(), keys: keys.into_iter().map(|(id, keys)| (id.to_string(), keys.to_string())).collect() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KbdMaps(pub Vec<KbdMap>);

impl From<Vec<KbdMap>> for KbdMaps {
    fn from(all: Vec<KbdMap>) -> KbdMaps {
        KbdMaps(all)
    }
}

impl<const N: usize> From<[KbdMap; N]> for KbdMaps {
    fn from(all: [KbdMap; N]) -> KbdMaps {
        KbdMaps(all.into())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub own: Vec<(String, String)>,
    pub used: Vec<(String, u32, u32)>,
    pub known: Vec<String>,
}

pub fn clean(keys: &str) -> Option<String> {
    let keys = keys.trim();
    if keys.chars().count() > MOST || keys.chars().any(char::is_control) {
        return None;
    }
    let combo = KeyCombo::read(keys);
    let small = combo.ways.len() <= 4 && combo.ways.iter().all(|way| way.len() <= 4 && way.iter().all(|chord| chord.len() <= 5 && chord.iter().all(|key| key.chars().count() <= 16)));
    small.then(|| combo.text())
}

impl Kept {
    pub fn write(&self) -> String {
        let own = self.own.iter().map(|(id, keys)| format!("k={id}={keys}"));
        let used = self.used.iter().map(|(id, keys, clicks)| format!("u={id}={keys},{clicks}"));
        let known = self.known.iter().map(|id| format!("l={id}="));
        own.chain(used).chain(known).collect::<Vec<_>>().join("\n")
    }

    pub fn read(text: &str, rows: &[KbdRow]) -> Kept {
        let mut kept = Kept::default();
        for line in text.lines().take(rows.len() * 3) {
            let mut parts = line.splitn(3, '=');
            let (kind, id, value) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
            let Some(row) = rows.iter().find(|row| row.id == id) else { continue };
            match kind {
                "k" if !row.fixed => {
                    if let Some(keys) = clean(value) {
                        kept.set(row, keys);
                    }
                }
                "u" => {
                    let mut counts = value.split(',').map(|count| count.parse::<u32>().unwrap_or(0));
                    kept.used.push((row.id.clone(), counts.next().unwrap_or(0), counts.next().unwrap_or(0)));
                }
                "l" if !kept.known.contains(&row.id) => kept.known.push(row.id.clone()),
                _ => {}
            }
        }
        kept
    }

    pub fn keys<'a>(&'a self, row: &'a KbdRow) -> &'a str {
        self.own.iter().find(|(id, _)| *id == row.id).map_or(&row.keys, |(_, keys)| keys)
    }

    pub fn is_own(&self, row: &KbdRow) -> bool {
        self.own.iter().any(|(id, _)| *id == row.id)
    }

    pub fn set(&mut self, row: &KbdRow, keys: String) {
        self.own.retain(|(id, _)| *id != row.id);
        if KeyCombo::read(&row.keys).text() != keys {
            self.own.push((row.id.clone(), keys));
        }
    }

    pub fn count(&mut self, id: &str, by_keys: bool) {
        let (keys, clicks) = (u32::from(by_keys), u32::from(!by_keys));
        match self.used.iter_mut().find(|(known, ..)| known == id) {
            Some(found) => (found.1, found.2) = (found.1.saturating_add(keys), found.2.saturating_add(clicks)),
            None => self.used.push((id.to_string(), keys, clicks)),
        }
    }

    pub fn share(&self, rows: &[KbdRow]) -> String {
        rows.iter().filter(|row| !row.fixed).map(|row| format!("{} = {}", row.id, KeyCombo::read(self.keys(row)).text())).collect::<Vec<_>>().join("\n")
    }

    pub fn take(&mut self, text: &str, rows: &[KbdRow]) -> usize {
        let before = self.own.clone();
        for line in text.lines().take(2000) {
            let Some((id, keys)) = line.split_once('=') else { continue };
            let Some(row) = rows.iter().find(|row| row.id == id.trim() && !row.fixed) else { continue };
            if let Some(keys) = clean(keys) {
                self.set(row, keys);
            }
        }
        rows.iter().filter(|row| before.iter().find(|(id, _)| *id == row.id) != self.own.iter().find(|(id, _)| *id == row.id)).count()
    }
}
