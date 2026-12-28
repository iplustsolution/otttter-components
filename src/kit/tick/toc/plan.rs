use super::item::{deep, TocItem};
use crate::kit::drawer::harmless;
use crate::kit::nav::slug;
use crate::kit::press::absolute;
use crate::kit::sect::Bell;
use crate::{Nums, Strs};

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub item: TocItem,
    pub href: Option<String>,
    pub id: String,
    pub level: u8,
    pub last: usize,
    pub above: Option<usize>,
    pub number: String,
}

impl Line {
    pub fn opens(&self, at: usize) -> bool {
        self.last > at
    }
}

pub fn lines(items: Vec<TocItem>, hrefs: Option<&Strs>, levels: Option<&Nums>) -> Vec<Line> {
    let mut all: Vec<Line> = Vec::with_capacity(items.len());
    let mut path: Vec<usize> = Vec::new();
    let mut counts = [0usize; 6];
    for (at, item) in items.into_iter().enumerate() {
        let level = item.level.or_else(|| levels.and_then(|levels| levels.0.get(at)).map(|level| deep(*level))).unwrap_or(1);
        while path.last().is_some_and(|over| all[*over].level >= level) {
            path.pop();
        }
        for over in &path {
            all[*over].last = at;
        }
        let depth = path.len();
        counts[depth] += 1;
        counts[depth + 1..].fill(0);
        let number = counts[..=depth].iter().map(usize::to_string).collect::<Vec<_>>().join(".");
        let href = item.href.clone().or_else(|| hrefs.and_then(|hrefs| hrefs.0.get(at)).cloned()).unwrap_or_else(|| format!("#{}", slug(&item.text)));
        let href = harmless(&href).filter(|_| !item.disabled);
        let id = href.as_deref().and_then(|href| href.strip_prefix('#')).map(str::to_string).unwrap_or_default();
        all.push(Line { item, href, id, level, last: at, above: path.last().copied(), number });
        path.push(at);
    }
    all
}

pub fn found(text: &str, find: &str) -> Option<(usize, usize)> {
    let find: Vec<char> = find.trim().chars().flat_map(char::to_lowercase).collect();
    if find.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(from, _)| {
        let mut left = find.as_slice();
        for (at, one) in text[from..].char_indices() {
            for low in one.to_lowercase() {
                if left.is_empty() {
                    break;
                }
                if left[0] != low {
                    return None;
                }
                left = &left[1..];
            }
            if left.is_empty() {
                return Some((from, from + at + one.len_utf8()));
            }
        }
        None
    })
}

fn over(lines: &[Line], at: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(lines[at].above, |at| lines[*at].above)
}

pub fn shown(lines: &[Line], shut: &[String], find: &str) -> Vec<usize> {
    if find.trim().is_empty() {
        return (0..lines.len()).filter(|at| !over(lines, *at).any(|above| closed(&lines[above], shut))).collect();
    }
    let mut keep = vec![false; lines.len()];
    for at in 0..lines.len() {
        if found(&lines[at].item.text, find).is_some() {
            keep[at] = true;
            for above in over(lines, at) {
                keep[above] = true;
            }
        }
    }
    keep.iter().enumerate().filter(|(_, keep)| **keep).map(|(at, _)| at).collect()
}

pub fn key(line: &Line) -> String {
    format!("{} {}", line.number, line.item.text)
}

pub fn closed(line: &Line, shut: &[String]) -> bool {
    !shut.is_empty() && shut.contains(&key(line))
}

pub fn parents(lines: &[Line]) -> Vec<String> {
    lines.iter().enumerate().filter(|(at, line)| line.opens(*at)).map(|(_, line)| key(line)).collect()
}

pub fn address(now: &str, href: &str) -> String {
    match href.strip_prefix('#') {
        Some(_) => format!("{}{href}", now.split('#').next().unwrap_or_default()),
        None => absolute(now, href),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub shut: Option<Vec<String>>,
    pub find: String,
    pub open: bool,
    pub copied: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wish {
    pub focus: Option<String>,
    pub copy: Option<String>,
    pub pick: Option<usize>,
    pub go: Option<String>,
}

#[derive(Clone, Default)]
pub struct Teller {
    pub uid: String,
    pub lines: Vec<Line>,
    pub folded: bool,
    pub local: bool,
    pub onpick: Option<Bell<usize>>,
}

impl Teller {
    pub fn shut(&self, mood: &Mood) -> Vec<String> {
        mood.shut.clone().unwrap_or_else(|| if self.folded { parents(&self.lines) } else { Vec::new() })
    }

    fn pick(&self, mood: &mut Mood, wish: &mut Wish, at: usize) {
        if let Some(line) = self.lines.get(at).filter(|line| line.href.is_some()) {
            wish.pick = Some(at);
            wish.go = Some(line.id.clone()).filter(|id| self.local && !id.is_empty());
            mood.open = false;
        }
    }

    pub fn hear(&self, mood: &Mood, name: &str, key_name: &str, value: &str) -> Option<(Mood, Wish)> {
        let (mut next, mut wish) = (mood.clone(), Wish::default());
        let (word, at) = name.split_once(':').unwrap_or((name, ""));
        let at = at.parse::<usize>().unwrap_or(usize::MAX);
        match (word, key_name) {
            ("fold", _) => {
                let line = self.lines.get(at)?;
                let mut shut = self.shut(mood);
                if closed(line, &shut) {
                    shut.retain(|one| *one != key(line));
                } else {
                    shut.push(key(line));
                }
                next.shut = Some(shut);
            }
            ("all", _) => next.shut = Some(if self.shut(mood).is_empty() { parents(&self.lines) } else { Vec::new() }),
            ("find", _) => next.find = value.chars().take(120).collect(),
            ("wipe", _) => {
                next.find = String::new();
                wish.focus = Some(format!("{}-find", self.uid));
            }
            ("enter", "Enter") if !mood.find.trim().is_empty() => {
                let first = self.lines.iter().position(|line| line.href.is_some() && found(&line.item.text, &mood.find).is_some())?;
                self.pick(&mut next, &mut wish, first);
                wish.go = Some(self.lines[first].id.clone()).filter(|id| !id.is_empty());
            }
            ("enter" | "key", "Escape") if mood.open && mood.find.is_empty() => {
                next.open = false;
                wish.focus = Some(format!("{}-pill", self.uid));
            }
            ("enter" | "key", "Escape") => next.find = String::new(),
            ("open", _) => next.open = !mood.open,
            ("shut", _) => next.open = false,
            ("copy", _) => {
                wish.copy = Some(self.lines.get(at)?.href.clone()?);
                next.copied = Some(at);
            }
            ("pick", _) => self.pick(&mut next, &mut wish, at),
            ("enter" | "key", _) => {}
            _ => return None,
        }
        Some((next, wish))
    }
}
