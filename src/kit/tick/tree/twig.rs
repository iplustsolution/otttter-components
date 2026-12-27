use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::json;
use crate::kit::data::outline;
use crate::{Color, Num, Visual};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Yes,
    Null,
    Object,
    Array,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Twig {
    pub name: String,
    pub id: Option<String>,
    pub kids: Vec<Twig>,
    pub folder: bool,
    pub icon: Option<Visual>,
    pub open: Option<bool>,
    pub color: Option<Color>,
    pub badge: Option<String>,
    pub count: Option<String>,
    pub note: Option<String>,
    pub text: Option<String>,
    pub size: Option<f64>,
    pub date: Option<String>,
    pub tip: Option<String>,
    pub href: Option<String>,
    pub git: Option<char>,
    pub lines: Option<(u32, u32)>,
    pub person: bool,
    pub image: Option<String>,
    pub partner: Option<String>,
    pub tags: Vec<String>,
    pub value: Option<(Kind, String)>,
    pub failed: Option<String>,
    pub words: Vec<&'static str>,
}

pub fn twig(name: impl Into<String>) -> Twig {
    let name = name.into();
    match name.strip_suffix('/').filter(|rest| !rest.is_empty()) {
        Some(rest) => Twig { name: rest.into(), folder: true, ..Twig::default() },
        None => Twig { name, ..Twig::default() },
    }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl Into<String>) -> Twig {
            self.$name = Some(text.into()).filter(|text: &String| !text.is_empty());
            self
        }
    )*};
}

macro_rules! words {
    ($($name:ident)*) => {$(
        pub fn $name(mut self) -> Twig {
            self.words.push(stringify!($name));
            self
        }
    )*};
}

impl Twig {
    texts!(id badge note text date tip href failed partner);
    words!(muted strong marked fresh locked disabled lazy busy ticked done now heading);

    pub fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    pub fn kids<T: Into<Twig>>(mut self, kids: impl IntoIterator<Item = T>) -> Twig {
        self.kids.extend(kids.into_iter().map(Into::into));
        self.folder = true;
        self
    }

    pub fn folder(mut self) -> Twig {
        self.folder = true;
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Twig {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Twig {
        self.color = Some(color.into());
        self
    }

    pub fn open(mut self) -> Twig {
        self.open = Some(true);
        self
    }

    pub fn closed(mut self) -> Twig {
        self.open = Some(false);
        self
    }

    pub fn count(mut self, count: impl ToString) -> Twig {
        self.count = Some(count.to_string());
        self
    }

    pub fn size(mut self, bytes: impl Into<Num>) -> Twig {
        self.size = Some(bytes.into().get()).filter(|bytes| bytes.is_finite() && *bytes >= 0.0);
        self
    }

    pub fn git(mut self, mark: impl AsRef<str>) -> Twig {
        self.git = mark.as_ref().trim().chars().next().map(|letter| letter.to_ascii_uppercase());
        self
    }

    pub fn lines(mut self, plus: u32, minus: u32) -> Twig {
        self.lines = Some((plus, minus));
        self
    }

    pub fn person(mut self) -> Twig {
        self.person = true;
        self
    }

    pub fn image(mut self, src: impl Into<String>) -> Twig {
        self.image = Some(src.into());
        self.person = true;
        self
    }

    pub fn tags<S: ToString>(mut self, tags: impl IntoIterator<Item = S>) -> Twig {
        self.tags.extend(tags.into_iter().map(|tag| tag.to_string()));
        self
    }
}

impl From<&str> for Twig {
    fn from(name: &str) -> Twig {
        twig(name)
    }
}

impl From<String> for Twig {
    fn from(name: String) -> Twig {
        twig(name)
    }
}

impl From<&Twig> for Twig {
    fn from(one: &Twig) -> Twig {
        one.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    pub id: Rc<str>,
    pub deep: usize,
    pub folder: bool,
    pub twig: Rc<Twig>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Bed {
    pub leaves: Vec<Leaf>,
    pub up: Vec<Option<usize>>,
    pub end: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct TreeData(pub Rc<Bed>);

impl PartialEq for TreeData {
    fn eq(&self, other: &TreeData) -> bool {
        self.same(other) || self.0 == other.0
    }
}

pub fn treedata(from: impl Into<TreeData>) -> TreeData {
    from.into()
}

pub(super) fn single(base: &str, used: &mut HashSet<Rc<str>>) -> Rc<str> {
    let mut id: Rc<str> = base.into();
    let mut turn = 2;
    while used.contains(&id) {
        id = format!("{base}#{turn}").into();
        turn += 1;
    }
    used.insert(Rc::clone(&id));
    id
}

pub(super) fn beside(above: &str, name: &str) -> String {
    if above.is_empty() {
        name.into()
    } else {
        format!("{above}/{name}")
    }
}

pub(super) fn flat(mut twig: Twig, deep: usize, above: &str, out: &mut Vec<Leaf>, used: &mut HashSet<Rc<str>>) {
    let base = twig.id.take().unwrap_or_else(|| beside(above, &twig.name));
    let id = single(&base, used);
    let kids = std::mem::take(&mut twig.kids);
    let folder = twig.folder || !kids.is_empty() || twig.has("lazy");
    out.push(Leaf { id: Rc::clone(&id), deep, folder, twig: Rc::new(twig) });
    for kid in kids {
        flat(kid, deep + 1, &id, out, used);
    }
}

struct Step {
    twig: Twig,
    kids: Vec<usize>,
}

fn grow(at: usize, made: &[Step]) -> Twig {
    Twig { kids: made[at].kids.iter().map(|kid| grow(*kid, made)).collect(), ..made[at].twig.clone() }
}

impl TreeData {
    pub fn build(leaves: Vec<Leaf>) -> TreeData {
        let mut up = Vec::with_capacity(leaves.len());
        let mut end = vec![leaves.len(); leaves.len()];
        let mut above: Vec<usize> = Vec::new();
        for (at, leaf) in leaves.iter().enumerate() {
            while above.last().is_some_and(|last| leaves[*last].deep >= leaf.deep) {
                end[above.pop().unwrap_or_default()] = at;
            }
            up.push(above.last().copied());
            above.push(at);
        }
        TreeData(Rc::new(Bed { leaves, up, end }))
    }

    pub fn paths<S: AsRef<str>>(all: impl IntoIterator<Item = S>) -> TreeData {
        let mut made: Vec<Step> = Vec::new();
        let mut known: HashMap<String, usize> = HashMap::new();
        let mut roots = Vec::new();
        for path in all {
            let path = path.as_ref().trim();
            let names: Vec<&str> = path.split('/').filter(|name| !name.is_empty()).collect();
            let mut whole = String::new();
            let mut above: Option<usize> = None;
            for (at, name) in names.iter().enumerate() {
                whole = beside(&whole, name);
                let here = known.get(&whole).copied().unwrap_or_else(|| {
                    made.push(Step { twig: twig(*name), kids: Vec::new() });
                    let here = made.len() - 1;
                    known.insert(whole.clone(), here);
                    above.map_or(&mut roots, |above| &mut made[above].kids).push(here);
                    here
                });
                made[here].twig.folder |= at + 1 < names.len() || path.ends_with('/');
                above = Some(here);
            }
        }
        roots.into_iter().map(|at| grow(at, &made)).collect::<Vec<Twig>>().into()
    }

    pub fn json(text: &str) -> Result<TreeData, String> {
        json::read(text).map(TreeData::from)
    }

    pub fn same(&self, other: &TreeData) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn leaves(&self) -> &[Leaf] {
        &self.0.leaves
    }

    pub fn len(&self) -> usize {
        self.0.leaves.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.leaves.is_empty()
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.0.leaves.iter().position(|leaf| &*leaf.id == id)
    }

    pub fn up(&self, at: usize) -> Option<usize> {
        self.0.up[at]
    }

    pub fn end(&self, at: usize) -> usize {
        self.0.end[at]
    }

    pub fn above(&self, at: usize) -> Vec<usize> {
        let mut out: Vec<usize> = std::iter::successors(self.up(at), |at| self.up(*at)).collect();
        out.reverse();
        out
    }

    pub fn path(&self, at: usize) -> String {
        let mut names: Vec<&str> = self.above(at).into_iter().map(|at| self.0.leaves[at].twig.name.as_str()).collect();
        names.push(&self.0.leaves[at].twig.name);
        names.join("/")
    }

    pub fn path_of(&self, id: &str) -> Option<String> {
        self.find(id).map(|at| self.path(at))
    }

    pub fn name_of(&self, id: &str) -> Option<String> {
        self.find(id).map(|at| self.0.leaves[at].twig.name.clone())
    }

    pub fn list(&self) -> Vec<String> {
        (0..self.len()).map(|at| self.path(at) + if self.0.leaves[at].folder { "/" } else { "" }).collect()
    }

    pub fn text(&self) -> String {
        let lines: Vec<String> = self.0.leaves.iter().map(|leaf| format!("{}{}{}", "  ".repeat(leaf.deep), leaf.twig.name, if leaf.folder { "/" } else { "" })).collect();
        lines.join("\n")
    }

    pub fn kids(&self, under: Option<usize>) -> Vec<usize> {
        let (from, to) = under.map_or((0, self.len()), |at| (at + 1, self.end(at)));
        std::iter::successors(Some(from).filter(|at| *at < to), |at| Some(self.end(*at)).filter(|next| *next < to)).collect()
    }

    pub fn used(&self) -> HashSet<Rc<str>> {
        self.0.leaves.iter().map(|leaf| Rc::clone(&leaf.id)).collect()
    }
}

impl From<&str> for TreeData {
    fn from(text: &str) -> TreeData {
        let lines = outline(text);
        let mut used = HashSet::with_capacity(lines.len());
        let mut above: Vec<Rc<str>> = Vec::new();
        let mut out = Vec::with_capacity(lines.len());
        for (at, (deep, name)) in lines.iter().enumerate() {
            above.truncate(*deep);
            let twig = twig(name.as_str());
            let id = single(&beside(above.last().map_or("", |above| above), &twig.name), &mut used);
            let folder = twig.folder || lines.get(at + 1).is_some_and(|next| next.0 > *deep);
            above.push(Rc::clone(&id));
            out.push(Leaf { id, deep: *deep, folder, twig: Rc::new(twig) });
        }
        TreeData::build(out)
    }
}

impl From<String> for TreeData {
    fn from(text: String) -> TreeData {
        text.as_str().into()
    }
}

impl From<&String> for TreeData {
    fn from(text: &String) -> TreeData {
        text.as_str().into()
    }
}

impl From<Vec<Twig>> for TreeData {
    fn from(all: Vec<Twig>) -> TreeData {
        let mut out = Vec::new();
        let mut used = HashSet::new();
        for one in all {
            flat(one, 0, "", &mut out, &mut used);
        }
        TreeData::build(out)
    }
}

impl From<Twig> for TreeData {
    fn from(one: Twig) -> TreeData {
        vec![one].into()
    }
}

impl<const N: usize> From<[Twig; N]> for TreeData {
    fn from(all: [Twig; N]) -> TreeData {
        Vec::from(all).into()
    }
}

impl From<&TreeData> for TreeData {
    fn from(one: &TreeData) -> TreeData {
        one.clone()
    }
}
