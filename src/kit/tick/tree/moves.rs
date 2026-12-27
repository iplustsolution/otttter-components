use std::cmp::Ordering;
use std::collections::HashSet;
use std::rc::Rc;

use super::twig::{beside, flat, single, twig, Leaf, TreeData, Twig};
use crate::kit::picker::Date;
use crate::kit::table::sums::natural;

const LONGEST: usize = 255;
const BAD: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sorting {
    Name,
    Kind,
    Size,
    Date,
    Changed,
}

impl Sorting {
    pub const ALL: [(Sorting, &'static str); 5] = [(Sorting::Name, "Name"), (Sorting::Kind, "Kind"), (Sorting::Size, "Size"), (Sorting::Date, "Date"), (Sorting::Changed, "Changed first")];

    pub fn say(self) -> &'static str {
        Sorting::ALL.iter().find(|(one, _)| *one == self).map_or("", |(_, name)| *name)
    }
}

pub fn ending(name: &str) -> &str {
    name.rsplit_once('.').filter(|(stem, _)| !stem.is_empty()).map_or("", |(_, end)| end)
}

fn split(name: &str, folder: bool) -> (&str, String) {
    let end = if folder { "" } else { ending(name) };
    if end.is_empty() {
        (name, String::new())
    } else {
        (&name[..name.len() - end.len() - 1], format!(".{end}"))
    }
}

fn odd(name: &str, strict: bool) -> Option<String> {
    if name.is_empty() {
        return Some("Give it a name".into());
    }
    if let Some(bad) = name.chars().find(|letter| BAD[..if strict { BAD.len() } else { 2 }].contains(letter) || letter.is_control()) {
        return Some(if bad.is_control() { "A name cannot hold hidden letters".into() } else { format!("A name cannot hold {bad}") });
    }
    if name.chars().all(|letter| letter == '.') {
        return Some("A name needs more than dots".into());
    }
    (name.chars().count() > LONGEST).then(|| format!("At most {LONGEST} letters"))
}

impl TreeData {
    fn leaf(&self, at: usize) -> &Leaf {
        &self.leaves()[at]
    }

    pub fn taken(&self, under: Option<usize>, name: &str, but: &[usize]) -> bool {
        let low = name.to_lowercase();
        self.kids(under).into_iter().any(|kid| !but.contains(&kid) && self.leaf(kid).twig.name.to_lowercase() == low)
    }

    pub fn place(&self, under: Option<usize>) -> String {
        under.map_or_else(|| "the top".into(), |at| self.leaf(at).twig.name.clone())
    }

    pub fn wrong(&self, under: Option<usize>, name: &str, me: Option<usize>, deep: bool, strict: bool) -> Option<String> {
        let name = name.trim();
        let whole = if deep { name.strip_suffix('/').unwrap_or(name) } else { name };
        let names: Vec<&str> = if deep { whole.split('/').map(str::trim).collect() } else { vec![whole] };
        if let Some(why) = names.iter().find_map(|name| odd(name, strict)) {
            return Some(why);
        }
        let mut under = under;
        for one in &names[..names.len() - 1] {
            match self.kids(under).into_iter().find(|kid| self.leaf(*kid).twig.name == *one) {
                Some(at) if self.leaf(at).folder => under = Some(at),
                Some(_) => return Some(format!("{one} is a file")),
                None => return None,
            }
        }
        let last = names[names.len() - 1];
        self.taken(under, last, &me.into_iter().collect::<Vec<_>>()).then(|| format!("{last} is already in {}", self.place(under)))
    }

    pub fn tops(&self, ids: &[String]) -> Vec<usize> {
        let wanted: HashSet<&str> = ids.iter().map(String::as_str).collect();
        let mut out = Vec::new();
        let mut at = 0;
        while at < self.len() {
            if wanted.contains(&*self.leaf(at).id) {
                out.push(at);
                at = self.end(at);
            } else {
                at += 1;
            }
        }
        out
    }

    pub fn moved(&self, ids: &[String], into: Option<&str>, at: usize) -> Result<Option<TreeData>, String> {
        let tops = self.tops(ids);
        let under = match into {
            Some(id) => Some(self.find(id).ok_or("That folder is gone")?),
            None => None,
        };
        if let Some(stuck) = tops.iter().find(|top| self.leaf(**top).twig.has("locked")) {
            return Err(format!("{} is locked", self.leaf(*stuck).twig.name));
        }
        if let Some(target) = under {
            if let Some(own) = tops.iter().find(|top| (**top..self.end(**top)).contains(&target)) {
                return Err(format!("{} cannot go into itself", self.leaf(*own).twig.name));
            }
            if self.leaf(target).twig.has("locked") {
                return Err(format!("{} is locked", self.leaf(target).twig.name));
            }
        }
        let mut names = HashSet::new();
        for top in &tops {
            let name = &self.leaf(*top).twig.name;
            if self.up(*top) != under && (self.taken(under, name, &tops) || !names.insert(name.to_lowercase())) {
                return Err(format!("{name} is already in {}", self.place(under)));
            }
        }
        let next = self.kids(under).into_iter().skip(at).find(|kid| !tops.contains(kid));
        let target = next.unwrap_or_else(|| under.map_or(self.len(), |under| self.end(under)));
        let deep = under.map_or(0, |under| self.leaf(under).deep + 1);
        let mut out = Vec::with_capacity(self.len());
        let carry = |out: &mut Vec<Leaf>| {
            for top in &tops {
                let was = self.leaf(*top).deep;
                out.extend((*top..self.end(*top)).map(|at| Leaf { deep: self.leaf(at).deep - was + deep, ..self.leaf(at).clone() }));
            }
        };
        let mut skip = 0;
        for at in 0..self.len() {
            if at == target {
                carry(&mut out);
            }
            if tops.contains(&at) {
                skip = self.end(at);
            }
            if at >= skip {
                out.push(self.leaf(at).clone());
            }
        }
        if target == self.len() {
            carry(&mut out);
        }
        let new = self.kept(out, under);
        Ok((new != *self).then_some(new))
    }

    fn kept(&self, mut leaves: Vec<Leaf>, under: Option<usize>) -> TreeData {
        if let Some(under) = under {
            let id = &self.leaf(under).id;
            if let Some(leaf) = leaves.iter_mut().find(|leaf| leaf.id == *id) {
                leaf.folder = true;
            }
        }
        TreeData::build(leaves)
    }

    pub fn set(&self, id: &str, change: impl FnOnce(&mut Twig)) -> TreeData {
        let Some(at) = self.find(id) else { return self.clone() };
        let mut leaves = self.leaves().to_vec();
        let mut new = (*leaves[at].twig).clone();
        change(&mut new);
        leaves[at].folder |= new.folder;
        leaves[at].twig = Rc::new(new);
        TreeData::build(leaves)
    }

    pub fn rename(&self, id: &str, name: &str) -> TreeData {
        self.set(id, |twig| twig.name = name.trim().into())
    }

    pub fn insert(&self, into: Option<&str>, at: usize, twigs: Vec<Twig>) -> TreeData {
        let under = into.and_then(|id| self.find(id));
        let spot = self.kids(under).get(at).copied().unwrap_or_else(|| under.map_or(self.len(), |under| self.end(under)));
        let deep = under.map_or(0, |under| self.leaf(under).deep + 1);
        let above = under.map_or("", |under| &*self.leaf(under).id);
        let mut used = self.used();
        let mut new = Vec::new();
        for one in twigs {
            flat(one, deep, above, &mut new, &mut used);
        }
        let mut leaves = self.leaves().to_vec();
        leaves.splice(spot..spot, new);
        self.kept(leaves, under)
    }

    pub fn create(&self, into: Option<&str>, name: &str, folder: bool) -> (TreeData, String) {
        let folder = folder || name.trim().ends_with('/');
        let names: Vec<&str> = name.trim().split('/').filter(|name| !name.is_empty()).collect();
        let mut under = into.and_then(|id| self.find(id));
        let mut from = 0;
        while from + 1 < names.len() {
            let Some(next) = self.kids(under).into_iter().find(|kid| self.leaf(*kid).folder && self.leaf(*kid).twig.name == names[from]) else { break };
            under = Some(next);
            from += 1;
        }
        let mut made: Option<Twig> = None;
        for (at, name) in names.iter().enumerate().skip(from).rev() {
            let one = twig(name.trim());
            made = Some(match made.take() {
                Some(kid) => one.kids([kid]),
                None if folder && at + 1 == names.len() => one.folder(),
                None => one,
            });
        }
        let above = under.map(|under| self.leaf(under).id.to_string());
        let before = self.used();
        let new = self.insert(above.as_deref(), 0, made.into_iter().collect());
        let id = new.leaves().iter().rev().find(|leaf| !before.contains(&leaf.id)).map(|leaf| leaf.id.to_string()).unwrap_or_default();
        (new, id)
    }

    pub fn without(&self, ids: &[String]) -> TreeData {
        let mut leaves = Vec::with_capacity(self.len());
        let mut skip = 0;
        let tops = self.tops(ids);
        let mut next = tops.iter().copied().peekable();
        for at in 0..self.len() {
            if next.peek() == Some(&at) {
                next.next();
                if !self.leaf(at).twig.has("locked") {
                    skip = self.end(at);
                }
            }
            if at >= skip {
                leaves.push(self.leaf(at).clone());
            }
        }
        TreeData::build(leaves)
    }

    pub fn free(&self, under: Option<usize>, name: &str, folder: bool) -> String {
        if !self.taken(under, name, &[]) {
            return name.into();
        }
        let (stem, end) = split(name, folder);
        let stem = stem.split(" copy").next().unwrap_or(stem);
        (1..).map(|turn| if turn == 1 { format!("{stem} copy{end}") } else { format!("{stem} copy {turn}{end}") }).find(|name| !self.taken(under, name, &[])).unwrap_or_default()
    }

    pub fn copied(&self, ids: &[String], into: Option<Option<&str>>) -> (TreeData, Vec<String>) {
        let mut now = self.clone();
        let mut fresh = Vec::new();
        for top in self.tops(ids) {
            let under = match into {
                Some(into) => into.map(String::from),
                None => self.up(top).map(|at| self.leaf(at).id.to_string()),
            };
            let here = under.as_deref().and_then(|id| now.find(id));
            let name = now.free(here, &self.leaf(top).twig.name, self.leaf(top).folder);
            let mut used = now.used();
            let deep = here.map_or(0, |at| now.leaf(at).deep + 1);
            let was = self.leaf(top).deep;
            let mut above: Vec<Rc<str>> = Vec::new();
            let mut block = Vec::new();
            for at in top..self.end(top) {
                let leaf = self.leaf(at);
                let level = leaf.deep - was;
                above.truncate(level);
                let name = if at == top { name.as_str() } else { leaf.twig.name.as_str() };
                let base = above.last().map_or_else(|| under.as_deref().unwrap_or(""), |above| above);
                let id = single(&beside(base, name), &mut used);
                above.push(Rc::clone(&id));
                block.push(Leaf { id, deep: deep + level, folder: leaf.folder, twig: if at == top { Rc::new(Twig { name: name.into(), ..(*leaf.twig).clone() }) } else { Rc::clone(&leaf.twig) } });
            }
            fresh.extend(block.first().map(|leaf| leaf.id.to_string()));
            let after = into.is_none().then(|| now.find(&self.leaf(top).id)).flatten();
            let spot = after.map_or_else(|| here.map_or(now.len(), |at| now.end(at)), |at| now.end(at));
            let mut leaves = now.leaves().to_vec();
            leaves.splice(spot..spot, block);
            now = now.kept(leaves, here);
        }
        (now, fresh)
    }

    pub fn weight(&self) -> Vec<Option<f64>> {
        let mut out: Vec<Option<f64>> = self.leaves().iter().map(|leaf| leaf.twig.size).collect();
        for at in (0..self.len()).rev() {
            if self.leaf(at).folder && self.leaf(at).twig.size.is_none() {
                out[at] = self.kids(Some(at)).into_iter().filter_map(|kid| out[kid]).reduce(|sum, one| sum + one);
            }
        }
        out
    }

    pub fn sorted(&self, how: Sorting, down: bool) -> TreeData {
        let weight = if how == Sorting::Size { self.weight() } else { Vec::new() };
        let names: Vec<String> = self.leaves().iter().map(|leaf| leaf.twig.name.to_lowercase()).collect();
        let day = |at: usize| self.leaf(at).twig.date.as_deref().and_then(Date::parse).map(|date| date.days());
        let rank = |one: usize, two: usize| {
            let (left, right) = (self.leaf(one), self.leaf(two));
            let by_name = natural(&names[one], &names[two]);
            let own = match how {
                Sorting::Name => by_name,
                Sorting::Kind => ending(&names[one]).cmp(ending(&names[two])),
                Sorting::Size => weight[two].partial_cmp(&weight[one]).unwrap_or(Ordering::Equal),
                Sorting::Date => day(two).cmp(&day(one)).then_with(|| right.twig.date.cmp(&left.twig.date)),
                Sorting::Changed => right.twig.git.is_some().cmp(&left.twig.git.is_some()),
            };
            let own = if down { own.reverse() } else { own };
            right.folder.cmp(&left.folder).then(own).then(by_name)
        };
        let mut out = Vec::with_capacity(self.len());
        let mut wait = Vec::new();
        let push = |under: Option<usize>, wait: &mut Vec<usize>| {
            let mut kids = self.kids(under);
            kids.sort_by(|one, two| rank(*one, *two));
            wait.extend(kids.into_iter().rev());
        };
        push(None, &mut wait);
        while let Some(at) = wait.pop() {
            out.push(self.leaf(at).clone());
            push(Some(at), &mut wait);
        }
        let new = TreeData::build(out);
        if new == *self {
            self.clone()
        } else {
            new
        }
    }

    pub fn fill(&self, id: &str, twigs: impl IntoIterator<Item = impl Into<Twig>>) -> TreeData {
        let Some(at) = self.find(id) else { return self.clone() };
        let mut leaves = self.leaves().to_vec();
        leaves.truncate(at + 1);
        leaves.extend_from_slice(&self.leaves()[self.end(at)..]);
        TreeData::build(leaves)
            .set(id, |twig| {
                twig.words.retain(|word| !["lazy", "busy"].contains(word));
                twig.failed = None;
                twig.folder = true;
            })
            .insert(Some(id), 0, twigs.into_iter().map(Into::into).collect())
    }

    pub fn fail(&self, id: &str, why: &str) -> TreeData {
        self.set(id, |twig| {
            twig.words.retain(|word| *word != "busy");
            twig.failed = Some(why.into());
        })
    }
}
