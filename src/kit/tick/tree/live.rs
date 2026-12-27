use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::moves::Sorting;
use super::plan::{aim, dawn, plan, tick, Aim, Open, Plan, Sieve};
use super::twig::{Leaf, TreeData};
use super::{Extra, Tree};
use crate::kit::short_hash;
use crate::kit::tick::{plural, whole};

const REGRET: u32 = 7000;
const GLIDE: u32 = 420;
const TYPED: u32 = 800;
const SPRING: u32 = 650;
const HOLD: u32 = 480;
const EDGE: u32 = 45;
const LIFT: u32 = 40;
const MARGIN: f64 = 34.0;
const FAR: f64 = 5.0;
const PAGE: usize = 10;
const PAST: usize = 100;
const STEP: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Open,
    Rename,
    File,
    Folder,
    Cut,
    Copy,
    Paste,
    Double,
    Path,
    Several,
    Delete,
    Own(usize),
    Order(Sorting),
    Given,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(bool, Option<String>),
    Scroll,
    Row(String),
    Twice(String),
    Twist(String),
    Tick(String),
    Press(String, bool),
    Move,
    Drop,
    Cancel,
    Edge(u32),
    Spring(u32),
    Hold(u32, String),
    Settle,
    Plain(u32),
    Key,
    Typed,
    Hush(u32),
    Draft,
    DraftKey,
    Leave(u32),
    Menu(Option<String>, bool),
    Orders,
    Hot(usize),
    Do(Job),
    Shut,
    New(bool),
    Sure,
    Never,
    Undo,
    Redo,
    Calm(u32),
    Find,
    FindKey,
    Wipe,
    Kind(usize),
    All(bool),
    Blank,
    Clear,
    Go(String),
    Retry(String),
    Reload,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asks {
    Copy(String),
    Focus(String),
    Select(String),
    Roll(f64),
}

#[derive(Clone, Debug, Default)]
pub struct Poke {
    pub key: String,
    pub value: String,
    pub shift: bool,
    pub alt: bool,
    pub command: bool,
    pub button: i32,
    pub buttons: i32,
    pub page: (f64, f64),
    pub at: (f64, f64),
    pub inner: f64,
    pub scroll: f64,
    pub finger: bool,
    pub view: f64,
}

#[derive(Default)]
pub struct Done {
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub asks: Vec<Asks>,
    pub later: Vec<(u32, Deed)>,
    pub tone: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub id: Option<String>,
    pub into: Option<String>,
    pub folder: bool,
    pub text: String,
    pub bad: Option<String>,
    pub mark: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub orders: bool,
    pub at: (f64, f64),
    pub hot: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub ids: Vec<String>,
    pub from: (f64, f64),
    pub local: f64,
    pub deep: usize,
    pub live: bool,
    pub finger: bool,
    pub at: (f64, f64),
    pub page: (f64, f64),
    pub aim: Option<Aim>,
    pub why: Option<String>,
    pub mark: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Before {
    pub data: TreeData,
    pub chosen: Vec<String>,
    pub said: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Glide {
    pub mark: u32,
    pub spots: Rc<HashMap<Rc<str>, usize>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub coarse: bool,
    pub mine: Option<TreeData>,
    pub given: Option<TreeData>,
    pub open: Option<Open>,
    pub peek: Vec<String>,
    pub chosen: Option<Vec<String>>,
    pub ticked: Option<Vec<String>>,
    pub now: Option<String>,
    pub anchor: Option<String>,
    pub several: bool,
    pub find: String,
    pub kind: Option<usize>,
    pub typed: String,
    pub deaf: bool,
    pub keys: bool,
    pub edit: Option<Edit>,
    pub menu: Option<Menu>,
    pub drag: Option<Drag>,
    pub touch: Option<(u32, (f64, f64))>,
    pub skip: bool,
    pub clip: Option<(bool, Vec<String>)>,
    pub past: Vec<Before>,
    pub ahead: Vec<Before>,
    pub toast: Option<(u32, String)>,
    pub sure: Option<Vec<String>>,
    pub glide: Option<Glide>,
    pub fresh: Vec<String>,
    pub wait: Vec<(String, TreeData)>,
    pub top: usize,
    pub turn: u32,
    pub order: Option<(Sorting, bool)>,
    pub mark: u32,
    pub said: String,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.mark = self.mark.wrapping_add(1);
        self.mark
    }

    fn rewind(&mut self) {
        if self.top > 0 {
            self.top = 0;
            self.turn = self.turn.wrapping_add(1);
        }
    }
}

struct Laid {
    data: TreeData,
    open: Open,
    sieve: Sieve,
    peek: Vec<String>,
    plan: Rc<Plan>,
}

#[derive(Default)]
struct Stash {
    source: Option<(String, Result<TreeData, String>)>,
    order: Option<(TreeData, (Sorting, bool), TreeData)>,
    dawn: Option<(TreeData, Open)>,
    laid: Option<Laid>,
    scroll: f64,
}

#[derive(Clone, Default)]
pub struct Cache(Rc<RefCell<Stash>>);

pub struct Kit {
    pub p: Tree<()>,
    pub id: String,
    pub wrong: Option<String>,
    given: TreeData,
    cache: Cache,
}

fn told<T: 'static>(done: &mut Done, tell: &Option<Rc<dyn Fn(T)>>, what: T) {
    if let Some(tell) = tell.clone() {
        done.calls.push(Box::new(move || tell(what)));
    }
}

impl Kit {
    pub fn new<N>(p: Tree<N>, uid: &str, cache: Cache) -> (Kit, Extra<N>) {
        let (p, extra) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("tree-{uid}"));
        let source = match (&p.items, &p.json, &p.paths) {
            (Some(_), ..) => None,
            (_, Some(json), _) => Some(json.clone()),
            (.., Some(paths)) => Some(paths.0.join("\n")),
            _ => p.text.clone(),
        };
        let read = match source {
            None => p.given(),
            Some(source) => {
                let known = cache.0.borrow().source.as_ref().filter(|(old, _)| *old == source).map(|(_, read)| read.clone());
                known.unwrap_or_else(|| {
                    let read = p.given();
                    cache.0.borrow_mut().source = Some((source, read.clone()));
                    read
                })
            }
        };
        let (given, wrong) = match read {
            Ok(data) => (data, None),
            Err(why) => (TreeData::default(), Some(why)),
        };
        (Kit { p, id, wrong, given, cache }, extra)
    }

    pub fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    pub fn renames(&self) -> bool {
        self.has("edit") || self.has("rename") || self.p.onrename.is_some()
    }

    pub fn adds(&self) -> bool {
        self.has("edit") || self.has("add") || self.p.onadd.is_some()
    }

    pub fn removes(&self) -> bool {
        self.has("edit") || self.has("remove") || self.p.ondelete.is_some()
    }

    pub fn drags(&self) -> bool {
        self.has("edit") || self.has("drag") || self.p.onmove.is_some()
    }

    pub fn many(&self) -> bool {
        self.has("many") || (self.has("edit") && !self.has("pick"))
    }

    pub fn picks(&self) -> bool {
        self.many() || self.has("pick") || self.p.chosen.is_some() || self.p.onselect.is_some() || self.p.value.is_some()
    }

    pub fn checks(&self) -> bool {
        self.has("checks") || self.p.checked.is_some() || self.p.oncheck.is_some()
    }

    pub fn menus(&self) -> bool {
        self.renames() || self.adds() || self.removes() || self.p.actions.is_some()
    }

    pub fn tall_row(&self, mood: &Mood) -> f64 {
        let size = self.p.look.pick([22.0, 26.0, 30.0, 36.0, 42.0]) - if self.has("compact") { 4.0 } else { 0.0 };
        if mood.coarse {
            f64::max(size, 40.0)
        } else {
            size
        }
    }

    pub fn height(&self) -> Option<f64> {
        if self.has("tall") {
            return None;
        }
        Some(self.p.height.map(|height| height.get()).filter(|height| *height > 0.0).unwrap_or(440.0))
    }

    pub fn order(&self, mood: &Mood) -> Option<(Sorting, bool)> {
        mood.order.or_else(|| self.has("sorted").then_some((Sorting::Name, false)))
    }

    pub fn raw(&self, mood: &Mood) -> TreeData {
        let data = match (&self.p.data, &mood.mine) {
            (Some(both), _) => (both.get)(),
            (None, Some(mine)) if mood.given.as_ref() == Some(&self.given) => mine.clone(),
            _ => self.given.clone(),
        };
        let Some(order) = self.order(mood) else { return data };
        if let Some((_, _, sorted)) = self.cache.0.borrow().order.as_ref().filter(|(old, how, sorted)| *how == order && (old.same(&data) || sorted.same(&data))) {
            return sorted.clone();
        }
        let sorted = data.sorted(order.0, order.1);
        self.cache.0.borrow_mut().order = Some((data, order, sorted.clone()));
        sorted
    }

    pub fn data(&self, mood: &Mood) -> TreeData {
        self.p.marked(self.raw(mood))
    }

    pub fn open(&self, mood: &Mood, data: &TreeData) -> Open {
        if let Some(opened) = &self.p.opened {
            return Rc::new((opened.get)().into_iter().map(Rc::from).collect());
        }
        if let Some(open) = &mood.open {
            return Rc::clone(open);
        }
        if let Some((_, open)) = self.cache.0.borrow().dawn.as_ref().filter(|(old, _)| old.same(data)) {
            return Rc::clone(open);
        }
        let open = dawn(data, self.has("closed"), whole(self.p.depth));
        self.cache.0.borrow_mut().dawn = Some((data.clone(), Rc::clone(&open)));
        open
    }

    pub fn finding(&self, mood: &Mood) -> String {
        self.p.find.as_ref().map_or_else(|| mood.find.clone(), |find| (find.get)().into_iter().next().unwrap_or_default())
    }

    pub fn sieve(&self, mood: &Mood) -> Sieve {
        let kind = mood.kind.and_then(|at| self.p.kinds.as_ref()?.0.get(at)).map(|(_, list)| list.as_str());
        Sieve::new(&self.finding(mood), kind)
    }

    pub fn plan(&self, mood: &Mood, data: &TreeData) -> Rc<Plan> {
        let (open, sieve) = (self.open(mood, data), self.sieve(mood));
        if let Some(laid) = self.cache.0.borrow().laid.as_ref().filter(|laid| laid.sieve == sieve && laid.peek == mood.peek && (Rc::ptr_eq(&laid.open, &open) || laid.open == open) && laid.data == *data) {
            return Rc::clone(&laid.plan);
        }
        let made = Rc::new(plan(data, &open, &sieve, &mood.peek));
        self.cache.0.borrow_mut().laid = Some(Laid { data: data.clone(), open, sieve, peek: mood.peek.clone(), plan: Rc::clone(&made) });
        made
    }

    pub fn chosen(&self, mood: &Mood) -> Vec<String> {
        match (&self.p.chosen, &mood.chosen, &self.p.value) {
            (Some(chosen), ..) => (chosen.get)(),
            (_, Some(chosen), _) => chosen.clone(),
            (.., Some(value)) => value.0.clone(),
            _ => Vec::new(),
        }
    }

    pub fn ticked(&self, mood: &Mood, data: &TreeData) -> Vec<String> {
        match (&self.p.checked, &mood.ticked) {
            (Some(checked), _) => (checked.get)(),
            (_, Some(ticked)) => ticked.clone(),
            _ => data.leaves().iter().filter(|leaf| leaf.twig.has("ticked")).map(|leaf| leaf.id.to_string()).collect(),
        }
    }

    pub fn row_id(&self, leaf: &str) -> String {
        format!("{}-{}{}", self.id, short_hash(leaf), short_hash(&format!("~{leaf}")))
    }

    pub fn hold_id(&self) -> String {
        format!("{}-hold", self.id)
    }

    pub fn now(&self, mood: &Mood, data: &TreeData, plan: &Plan) -> Option<usize> {
        let known = |id: &str| plan.spot(data, id);
        mood.now.as_deref().and_then(known).or_else(|| self.chosen(mood).first().and_then(|id| known(id))).or_else(|| (!plan.lines.is_empty()).then_some(0))
    }

    pub fn hand(&self, mood: &Mood) -> Vec<String> {
        let chosen = self.chosen(mood);
        match &mood.now {
            Some(now) if !chosen.contains(now) => vec![now.clone()],
            _ => chosen,
        }
    }

    pub fn waits(&self, mood: &Mood, leaf: &Leaf, raw: &TreeData) -> bool {
        leaf.twig.has("busy") || mood.wait.iter().any(|(id, was)| **id == *leaf.id && was.same(raw))
    }

    pub fn jobs(&self, mood: &Mood) -> Vec<(Job, String, &'static str, bool)> {
        let mut out: Vec<(Job, String, &'static str, bool)> = Vec::new();
        if mood.menu.as_ref().is_some_and(|menu| menu.orders) {
            out.push((Job::Given, "As it came".into(), "", false));
            out.extend(Sorting::ALL.into_iter().enumerate().map(|(at, (how, name))| (Job::Order(how), name.into(), "", at == 0)));
            return out;
        }
        let data = self.raw(mood);
        let now = mood.now.as_deref().and_then(|id| data.find(id)).map(|at| &data.leaves()[at]);
        let locked = now.is_some_and(|leaf| leaf.twig.has("locked"));
        let count = self.hand(mood).len();
        let mut add = |job: Job, name: String, hint: &'static str, rule: bool| {
            let rule = rule && !out.is_empty();
            out.push((job, name, hint, rule));
        };
        if self.adds() {
            add(Job::File, "New file".into(), "", false);
            add(Job::Folder, "New folder".into(), "", false);
        }
        if let Some(leaf) = now {
            if self.p.onopen.is_some() && !leaf.folder {
                add(Job::Open, "Open".into(), "Enter", true);
            }
            let mut rule = true;
            if self.renames() && !locked && count < 2 {
                add(Job::Rename, "Rename".into(), "F2", rule);
                rule = false;
            }
            if self.has("edit") {
                if !locked {
                    add(Job::Cut, "Cut".into(), "X", rule);
                    rule = false;
                }
                add(Job::Copy, "Copy".into(), "C", rule);
                add(Job::Paste, "Paste".into(), "V", false);
                add(Job::Double, "Duplicate".into(), "", false);
            }
            add(Job::Path, "Copy path".into(), "", rule);
            for (at, name) in self.p.actions.iter().flat_map(|all| all.iter()).enumerate() {
                add(Job::Own(at), name.clone(), "", at == 0);
            }
            if self.many() && mood.coarse && !mood.several {
                add(Job::Several, "Choose several".into(), "", true);
            }
            if self.removes() && !locked {
                add(Job::Delete, if count > 1 { format!("Delete {count} items") } else { "Delete".into() }, "Del", true);
            }
        } else if self.has("edit") {
            add(Job::Paste, "Paste".into(), "V", true);
        }
        if mood.clip.is_none() {
            out.retain(|(job, ..)| *job != Job::Paste);
        }
        out
    }

    fn choose(&self, mood: &mut Mood, done: &mut Done, ids: Vec<String>) {
        if !self.picks() || self.chosen(mood) == ids {
            return;
        }
        if let Some(chosen) = self.p.chosen.clone() {
            let ids = ids.clone();
            done.calls.push(Box::new(move || (chosen.set)(ids)));
        }
        mood.chosen = Some(ids.clone());
        told(done, &self.p.onselect, ids);
    }

    fn see(&self, mood: &Mood, done: &mut Done) {
        if let Some(now) = &mood.now {
            done.asks.push(Asks::Focus(self.row_id(now)));
        }
        done.asks.push(Asks::Focus(self.hold_id()));
    }

    fn trace(&self, mood: &mut Mood, done: &mut Done, data: &TreeData, plan: &Plan) {
        let spots = plan.lines.iter().enumerate().map(|(spot, line)| (Rc::clone(&data.leaves()[line.at].id), spot)).collect();
        let mark = mood.next();
        mood.glide = Some(Glide { mark, spots: Rc::new(spots) });
        done.later.push((GLIDE, Deed::Plain(mark)));
    }

    fn spread(&self, mood: &mut Mood, done: &mut Done, open: HashSet<Rc<str>>) {
        if let Some(opened) = self.p.opened.clone() {
            let mut ids: Vec<String> = open.iter().map(|id| id.to_string()).collect();
            ids.sort();
            done.calls.push(Box::new(move || (opened.set)(ids)));
        }
        mood.open = Some(Rc::new(open));
    }

    fn turn(&self, mood: &mut Mood, done: &mut Done, id: &str, want: Option<bool>) {
        let data = self.data(mood);
        let Some(at) = data.find(id).filter(|at| data.leaves()[*at].folder && !data.leaves()[*at].twig.has("disabled")) else { return };
        let plan = self.plan(mood, &data);
        let sieve = self.sieve(mood);
        let was = plan.spot(&data, id).map_or_else(|| self.open(mood, &data).contains(id), |spot| plan.lines[spot].open);
        if want == Some(was) {
            return;
        }
        self.trace(mood, done, &data, &plan);
        let leaf = &data.leaves()[at];
        if !sieve.idle() {
            match mood.peek.iter().position(|one| one == id) {
                Some(known) => {
                    mood.peek.remove(known);
                }
                None => mood.peek.push(id.into()),
            }
        } else {
            let mut open = (*self.open(mood, &data)).clone();
            if was {
                open.remove(id);
                if let Some(now) = mood.now.as_deref().and_then(|now| data.find(now)) {
                    if (at + 1..data.end(at)).contains(&now) {
                        mood.now = Some(id.into());
                    }
                }
            } else {
                if self.has("accordion") {
                    for other in data.kids(data.up(at)) {
                        open.remove(&data.leaves()[other].id);
                    }
                }
                open.insert(Rc::clone(&leaf.id));
            }
            self.spread(mood, done, open);
        }
        mood.said = format!("{} {}", leaf.twig.name, if was { "closed" } else { "opened" });
        if !was {
            if leaf.twig.has("lazy") {
                mood.wait.retain(|(one, _)| one != id);
                mood.wait.push((id.into(), self.raw(mood)));
            }
            told(done, &self.p.onopen, id.to_string());
        }
    }

    fn mark_tick(&self, mood: &mut Mood, done: &mut Done, id: &str) {
        let data = self.data(mood);
        let Some(at) = data.find(id).filter(|at| !data.leaves()[*at].twig.has("disabled")) else { return };
        let ticked = tick(&data, &self.ticked(mood, &data), at);
        mood.said = format!("{} chosen", plural(ticked.len(), "item", "items"));
        done.tone = Some(if ticked.is_empty() { 440.0 } else { 660.0 });
        if let Some(checked) = self.p.checked.clone() {
            let ids = ticked.clone();
            done.calls.push(Box::new(move || (checked.set)(ids)));
        }
        mood.ticked = Some(ticked.clone());
        told(done, &self.p.oncheck, ticked);
    }

    fn store(&self, mood: &mut Mood, done: &mut Done, new: TreeData) {
        let new = self.order(mood).map_or_else(|| new.clone(), |(how, down)| new.sorted(how, down));
        match self.p.data.clone() {
            Some(both) => {
                let new = new.clone();
                done.calls.push(Box::new(move || (both.set)(new)));
            }
            None => {
                mood.given = Some(self.given.clone());
                mood.mine = Some(new.clone());
            }
        }
        told(done, &self.p.onchange, new);
    }

    fn apply(&self, mood: &mut Mood, done: &mut Done, new: TreeData, said: String) {
        let old = self.raw(mood);
        let shown = self.data(mood);
        let plan = self.plan(mood, &shown);
        self.trace(mood, done, &shown, &plan);
        mood.past.push(Before { data: old, chosen: self.chosen(mood), said: said.clone() });
        if mood.past.len() > PAST {
            mood.past.remove(0);
        }
        mood.ahead.clear();
        mood.toast = None;
        mood.said = said;
        done.tone = Some(660.0);
        self.store(mood, done, new);
    }

    fn back(&self, mood: &mut Mood, done: &mut Done, ahead: bool) {
        let step = if ahead { mood.ahead.pop() } else { mood.past.pop() };
        let Some(step) = step else {
            mood.said = if ahead { "Nothing to do again" } else { "Nothing to undo" }.into();
            return;
        };
        let shown = self.data(mood);
        let plan = self.plan(mood, &shown);
        self.trace(mood, done, &shown, &plan);
        let now = Before { data: self.raw(mood), chosen: self.chosen(mood), said: step.said.clone() };
        if ahead {
            mood.past.push(now);
        } else {
            mood.ahead.push(now);
        }
        mood.toast = None;
        mood.said = format!("{}: {}", if ahead { "Done again" } else { "Undone" }, step.said);
        self.store(mood, done, step.data);
        self.choose(mood, done, step.chosen);
        done.tone = Some(520.0);
    }

    fn unfold(&self, mood: &mut Mood, done: &mut Done, data: &TreeData, id: &str) {
        let Some(at) = data.find(id) else { return };
        let open = self.open(mood, &self.data(mood));
        let mut next = (*open).clone();
        for above in data.above(at) {
            next.insert(Rc::clone(&data.leaves()[above].id));
        }
        if next.len() != open.len() {
            self.spread(mood, done, next);
        }
    }

    fn carry(&self, mood: &mut Mood, done: &mut Done, ids: &[String], into: Option<String>, at: usize) -> bool {
        let data = self.raw(mood);
        match data.moved(ids, into.as_deref(), at) {
            Ok(Some(new)) => {
                let count = data.tops(ids).len();
                let name = if count == 1 { data.name_of(&ids[0]).unwrap_or_default() } else { format!("{count} items") };
                let place = data.place(into.as_deref().and_then(|id| data.find(id)));
                self.apply(mood, done, new.clone(), format!("{name} moved to {place}"));
                mood.fresh = ids.to_vec();
                if let Some(first) = ids.first() {
                    self.unfold(mood, done, &new, first);
                    let spot = new.find(first).map_or(at, |one| new.kids(new.up(one)).iter().position(|kid| *kid == one).unwrap_or(at));
                    if let Some(tell) = self.p.onmove.clone() {
                        let (ids, into) = (ids.to_vec(), into.unwrap_or_default());
                        done.calls.push(Box::new(move || tell(ids, into, spot)));
                    }
                }
                true
            }
            Ok(None) => false,
            Err(why) => {
                mood.said = why;
                false
            }
        }
    }

    fn nudge(&self, mood: &mut Mood, done: &mut Done, key: &str, side: bool) {
        let Some(now) = mood.now.clone() else { return };
        let data = self.raw(mood);
        let Some(at) = data.find(&now) else { return };
        let up = data.up(at);
        let kids = data.kids(up);
        let place = kids.iter().position(|kid| *kid == at).unwrap_or(0);
        let id = |at: Option<usize>| at.map(|at| data.leaves()[at].id.to_string());
        if self.order(mood).is_some() && !side {
            mood.said = "The order is kept by itself here".into();
            return;
        }
        let outer = |up: usize| data.kids(data.up(up)).iter().position(|kid| *kid == up).unwrap_or(0);
        let ids = [now];
        match (key, side, up) {
            ("ArrowUp", false, _) if place > 0 => self.carry(mood, done, &ids, id(up), place - 1),
            ("ArrowUp", false, Some(up)) => self.carry(mood, done, &ids, id(data.up(up)), outer(up)),
            ("ArrowDown", false, _) if place + 1 < kids.len() => self.carry(mood, done, &ids, id(up), place + 2),
            ("ArrowDown", false, Some(up)) | ("ArrowLeft", true, Some(up)) => self.carry(mood, done, &ids, id(data.up(up)), outer(up) + 1),
            ("ArrowRight", true, _) => match kids[..place].iter().rev().find(|kid| data.leaves()[**kid].folder).copied() {
                Some(into) => self.carry(mood, done, &ids, id(Some(into)), data.kids(Some(into)).len()),
                None => {
                    mood.said = "There is no folder above to move into".into();
                    false
                }
            },
            _ => false,
        };
        self.see(mood, done);
    }

    fn rename(&self, mood: &mut Mood, done: &mut Done) {
        let data = self.raw(mood);
        let Some(leaf) = mood.now.as_deref().and_then(|id| data.find(id)).map(|at| &data.leaves()[at]) else { return };
        if leaf.twig.has("locked") {
            mood.said = format!("{} is locked", leaf.twig.name);
            return;
        }
        let mark = mood.next();
        mood.edit = Some(Edit { id: Some(leaf.id.to_string()), into: None, folder: leaf.folder, text: leaf.twig.name.clone(), bad: None, mark });
        self.enter(done);
    }

    fn enter(&self, done: &mut Done) {
        let field = format!("{}-edit", self.id);
        done.asks.push(Asks::Focus(field.clone()));
        done.asks.push(Asks::Select(field));
    }

    fn fresh(&self, mood: &mut Mood, done: &mut Done, folder: bool) {
        let data = self.raw(mood);
        let into = self.home(mood, &data);
        if let Some(id) = &into {
            self.turn(mood, done, id, Some(true));
        }
        mood.glide = None;
        let mark = mood.next();
        mood.edit = Some(Edit { id: None, into, folder, text: String::new(), bad: None, mark });
        self.enter(done);
    }

    fn home(&self, mood: &Mood, data: &TreeData) -> Option<String> {
        let at = mood.now.as_deref().and_then(|id| data.find(id))?;
        let at = if data.leaves()[at].folder { Some(at) } else { data.up(at) };
        at.map(|at| data.leaves()[at].id.to_string())
    }

    pub fn faulty(&self, data: &TreeData, edit: &Edit, text: &str) -> Option<String> {
        let me = edit.id.as_deref().and_then(|id| data.find(id));
        let under = me.map_or_else(|| edit.into.as_deref().and_then(|id| data.find(id)), |me| data.up(me));
        data.wrong(under, text, me, me.is_none(), self.has("strict")).or_else(|| {
            let folder = under.map(|at| data.path(at)).unwrap_or_default();
            self.p.check.as_ref().and_then(|check| check(text.trim(), &folder))
        })
    }

    fn commit(&self, mood: &mut Mood, done: &mut Done, gentle: bool) {
        let Some(edit) = mood.edit.clone() else { return };
        let data = self.raw(mood);
        let text = edit.text.trim().to_string();
        let same = edit.id.as_deref().and_then(|id| data.name_of(id)).is_some_and(|name| name == text);
        if same || (gentle && text.is_empty()) {
            mood.edit = None;
            if !gentle {
                self.see(mood, done);
            }
            return;
        }
        if let Some(why) = self.faulty(&data, &edit, &text) {
            if gentle {
                mood.edit = None;
                mood.said = why;
            } else if let Some(edit) = &mut mood.edit {
                edit.bad = Some(why);
                edit.mark = edit.mark.wrapping_add(1);
            }
            return;
        }
        mood.edit = None;
        match edit.id {
            Some(id) => {
                let was = data.name_of(&id).unwrap_or_default();
                self.apply(mood, done, data.rename(&id, &text), format!("{was} is now {text}"));
                mood.fresh = vec![id.clone()];
                if let Some(tell) = self.p.onrename.clone() {
                    done.calls.push(Box::new(move || tell(id, text)));
                }
            }
            None => {
                let (new, id) = data.create(edit.into.as_deref(), &text, edit.folder);
                self.apply(mood, done, new.clone(), format!("{} added", text.trim_end_matches('/')));
                self.unfold(mood, done, &new, &id);
                mood.fresh = vec![id.clone()];
                mood.now = Some(id.clone());
                mood.anchor = Some(id.clone());
                self.choose(mood, done, vec![id.clone()]);
                if let Some(tell) = self.p.onadd.clone() {
                    let path = new.path_of(&id).unwrap_or_default() + if edit.folder || text.ends_with('/') { "/" } else { "" };
                    done.calls.push(Box::new(move || tell(id, path)));
                }
            }
        }
        if !gentle {
            self.see(mood, done);
        }
    }

    fn delete(&self, mood: &mut Mood, done: &mut Done, ids: &[String], sure: bool) {
        if ids.is_empty() {
            return;
        }
        if self.has("confirm") && !sure {
            mood.sure = Some(ids.to_vec());
            return;
        }
        let data = self.raw(mood);
        let shown = self.data(mood);
        let plan = self.plan(mood, &shown);
        let gone: Vec<usize> = data.tops(ids).into_iter().filter(|at| !data.leaves()[*at].twig.has("locked")).collect();
        let Some(first) = gone.first().copied() else {
            mood.said = "This is locked".into();
            return;
        };
        let within = |at: usize| gone.iter().any(|top| (*top..data.end(*top)).contains(&at));
        let spot = plan.lines.iter().position(|line| line.at == first).unwrap_or(0);
        let next = plan.lines[spot.min(plan.lines.len())..].iter().chain(plan.lines[..spot.min(plan.lines.len())].iter().rev()).find(|line| !within(line.at)).map(|line| data.leaves()[line.at].id.to_string());
        let name = if gone.len() == 1 { data.leaves()[first].twig.name.clone() } else { format!("{} items", gone.len()) };
        let ids: Vec<String> = gone.iter().map(|at| data.leaves()[*at].id.to_string()).collect();
        self.apply(mood, done, data.without(&ids), format!("{name} deleted"));
        mood.now = next.clone();
        mood.anchor = next;
        mood.several = false;
        self.choose(mood, done, Vec::new());
        let mark = mood.next();
        mood.toast = Some((mark, mood.said.clone()));
        done.later.push((REGRET, Deed::Calm(mark)));
        done.tone = Some(330.0);
        told(done, &self.p.ondelete, ids);
        self.see(mood, done);
    }

    fn paste(&self, mood: &mut Mood, done: &mut Done) {
        let Some((cut, ids)) = mood.clip.clone() else { return };
        let data = self.raw(mood);
        let ids: Vec<String> = ids.into_iter().filter(|id| data.find(id).is_some()).collect();
        let into = self.home(mood, &data);
        if cut {
            let at = data.kids(into.as_deref().and_then(|id| data.find(id))).len();
            if self.carry(mood, done, &ids, into, at) {
                mood.clip = None;
                self.after(mood, done, ids);
            }
            return;
        }
        let (new, fresh) = data.copied(&ids, Some(into.as_deref()));
        self.arrive(mood, done, &data, new, fresh, "pasted");
    }

    fn arrive(&self, mood: &mut Mood, done: &mut Done, old: &TreeData, new: TreeData, fresh: Vec<String>, what: &str) {
        if fresh.is_empty() || new == *old {
            return;
        }
        self.apply(mood, done, new.clone(), format!("{} {what}", plural(fresh.len(), "item", "items")));
        if let Some(first) = fresh.first() {
            self.unfold(mood, done, &new, first);
        }
        if let Some(tell) = self.p.onadd.clone() {
            let all: Vec<(String, String)> = fresh.iter().map(|id| (id.clone(), new.path_of(id).unwrap_or_default())).collect();
            done.calls.push(Box::new(move || all.into_iter().for_each(|(id, path)| tell(id, path))));
        }
        self.after(mood, done, fresh);
    }

    fn after(&self, mood: &mut Mood, done: &mut Done, ids: Vec<String>) {
        mood.now = ids.first().cloned();
        mood.anchor = mood.now.clone();
        mood.fresh = ids.clone();
        self.choose(mood, done, ids);
        self.see(mood, done);
    }

    fn work(&self, mood: &mut Mood, done: &mut Done, job: Job) {
        let ids = self.hand(mood);
        let was = mood.menu.take();
        match job {
            Job::Open => told(done, &self.p.onopen, mood.now.clone().unwrap_or_default()),
            Job::Rename => return self.rename(mood, done),
            Job::File | Job::Folder => return self.fresh(mood, done, job == Job::Folder),
            Job::Cut | Job::Copy => {
                let data = self.raw(mood);
                mood.said = format!("{} {}", plural(ids.len(), "item", "items"), if job == Job::Cut { "cut" } else { "copied" });
                done.asks.push(Asks::Copy(ids.iter().filter_map(|id| data.path_of(id)).collect::<Vec<_>>().join("\n")));
                mood.clip = Some((job == Job::Cut, ids));
            }
            Job::Paste => self.paste(mood, done),
            Job::Double => {
                let data = self.raw(mood);
                let (new, fresh) = data.copied(&ids, None);
                self.arrive(mood, done, &data, new, fresh, "duplicated");
            }
            Job::Path => {
                let data = self.raw(mood);
                done.asks.push(Asks::Copy(ids.iter().filter_map(|id| data.path_of(id)).collect::<Vec<_>>().join("\n")));
                mood.said = "Path copied".into();
            }
            Job::Several => {
                mood.several = true;
                self.choose(mood, done, ids);
            }
            Job::Delete => return self.delete(mood, done, &ids, false),
            Job::Own(at) => {
                if let (Some(name), Some(tell)) = (self.p.actions.as_ref().and_then(|all| all.get(at)).map(String::from), self.p.onaction.clone()) {
                    done.calls.push(Box::new(move || tell(name, ids)));
                }
            }
            Job::Order(how) => {
                let shown = self.data(mood);
                let plan = self.plan(mood, &shown);
                self.trace(mood, done, &shown, &plan);
                let down = self.order(mood).is_some_and(|(old, down)| old == how && !down);
                mood.order = Some((how, down));
                mood.said = format!("Sorted by {}", how.say().to_lowercase());
            }
            Job::Given => {
                let shown = self.data(mood);
                let plan = self.plan(mood, &shown);
                self.trace(mood, done, &shown, &plan);
                mood.order = None;
                mood.said = "Order as it came".into();
            }
        }
        if was.is_some() {
            done.asks.push(Asks::Focus(self.hold_id()));
        }
    }

    fn walk(&self, mood: &mut Mood, done: &mut Done, data: &TreeData, plan: &Plan, to: usize, poke: &Poke) {
        let Some(line) = plan.lines.get(to) else { return };
        let id = data.leaves()[line.at].id.to_string();
        mood.now = Some(id.clone());
        if self.picks() && !poke.command {
            if poke.shift && self.many() {
                self.range(mood, done, data, plan, to);
            } else if !mood.several {
                mood.anchor = Some(id.clone());
                self.choose(mood, done, vec![id]);
            }
        }
        self.see(mood, done);
    }

    fn range(&self, mood: &mut Mood, done: &mut Done, data: &TreeData, plan: &Plan, to: usize) {
        let from = mood.anchor.as_deref().and_then(|id| plan.spot(data, id)).unwrap_or(to);
        if mood.anchor.is_none() {
            mood.anchor = plan.lines.get(from).map(|line| data.leaves()[line.at].id.to_string());
        }
        let ids = plan.lines[from.min(to)..=from.max(to)].iter().filter(|line| !data.leaves()[line.at].twig.has("disabled")).map(|line| data.leaves()[line.at].id.to_string()).collect();
        self.choose(mood, done, ids);
    }

    fn flip(&self, mood: &mut Mood, done: &mut Done, id: &str) {
        let mut chosen = self.chosen(mood);
        match chosen.iter().position(|one| one == id) {
            Some(at) => {
                chosen.remove(at);
            }
            None => chosen.push(id.into()),
        }
        mood.anchor = Some(id.into());
        self.choose(mood, done, chosen);
    }

    fn enter_row(&self, mood: &mut Mood, done: &mut Done, id: &str) {
        let data = self.raw(mood);
        let Some(leaf) = data.find(id).map(|at| data.leaves()[at].clone()) else { return };
        if leaf.twig.has("disabled") {
            return;
        }
        if leaf.folder {
            self.turn(mood, done, id, None);
        } else {
            told(done, &self.p.onopen, id.to_string());
        }
    }

    fn click(&self, mood: &mut Mood, done: &mut Done, id: &str, poke: &Poke) {
        mood.keys = false;
        if std::mem::take(&mut mood.skip) {
            return;
        }
        mood.menu = None;
        let data = self.data(mood);
        let Some(leaf) = data.find(id).map(|at| data.leaves()[at].clone()) else { return };
        if leaf.twig.has("disabled") {
            mood.said = format!("{} cannot be chosen", leaf.twig.name);
            return;
        }
        let plan = self.plan(mood, &data);
        mood.now = Some(id.into());
        if self.many() && poke.shift {
            if let Some(to) = plan.spot(&data, id) {
                self.range(mood, done, &data, &plan, to);
            }
        } else if self.many() && (poke.command || mood.several) {
            self.flip(mood, done, id);
        } else {
            mood.anchor = Some(id.into());
            self.choose(mood, done, vec![id.into()]);
            if leaf.folder && !self.has("double") {
                self.turn(mood, done, id, None);
            } else if !leaf.folder && self.checks() && !self.has("pick") && !self.many() {
                self.mark_tick(mood, done, id);
            }
        }
        done.asks.push(Asks::Focus(self.hold_id()));
    }

    fn menu_key(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        let jobs = self.jobs(mood);
        let Some(menu) = &mut mood.menu else { return };
        let last = jobs.len().saturating_sub(1);
        match poke.key.as_str() {
            "ArrowDown" => menu.hot = Some(menu.hot.map_or(0, |at| if at >= last { 0 } else { at + 1 })),
            "ArrowUp" => menu.hot = Some(menu.hot.map_or(last, |at| at.checked_sub(1).unwrap_or(last))),
            "Home" => menu.hot = Some(0),
            "End" => menu.hot = Some(last),
            "Enter" | " " => {
                if let Some((job, ..)) = menu.hot.and_then(|at| jobs.get(at)) {
                    self.work(mood, done, *job);
                }
            }
            "Escape" | "Tab" => mood.menu = None,
            letter if letter.chars().count() == 1 => {
                let from = menu.hot.map_or(0, |at| at + 1);
                let low = letter.to_lowercase();
                if let Some(at) = (from..=last).chain(0..from).find(|at| jobs.get(*at).is_some_and(|(_, name, ..)| name.to_lowercase().starts_with(&low))) {
                    menu.hot = Some(at);
                }
            }
            _ => {}
        }
    }

    fn key(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        mood.deaf = poke.command;
        if mood.menu.is_some() {
            mood.deaf = true;
            return self.menu_key(mood, done, poke);
        }
        if mood.sure.is_some() {
            match poke.key.as_str() {
                "Enter" => return self.sure(mood, done),
                "Escape" => mood.sure = None,
                _ => {}
            }
            return;
        }
        if ["Shift", "Control", "Meta", "Alt"].contains(&poke.key.as_str()) {
            return;
        }
        mood.keys = true;
        let data = self.data(mood);
        let plan = self.plan(mood, &data);
        if poke.command {
            let edits = self.has("edit");
            match poke.key.to_lowercase().as_str() {
                "a" if self.many() => {
                    let ids = plan.lines.iter().map(|line| data.leaves()[line.at].id.to_string()).collect();
                    self.choose(mood, done, ids);
                    mood.said = format!("{} chosen", plural(plan.lines.len(), "item", "items"));
                }
                "c" if edits => self.work(mood, done, Job::Copy),
                "x" if edits => self.work(mood, done, Job::Cut),
                "v" if edits => self.work(mood, done, Job::Paste),
                "z" => self.back(mood, done, poke.shift),
                "y" => self.back(mood, done, true),
                "backspace" if self.removes() => self.delete(mood, done, &self.hand(mood), false),
                _ => {}
            }
            return;
        }
        let Some(spot) = self.now(mood, &data, &plan) else { return };
        let line = plan.lines[spot];
        let id = data.leaves()[line.at].id.to_string();
        let first = mood.now.is_none();
        let last = plan.lines.len() - 1;
        if first {
            mood.now = Some(id.clone());
        }
        match poke.key.as_str() {
            "ArrowUp" | "ArrowDown" if poke.alt && self.drags() => self.nudge(mood, done, &poke.key, false),
            "ArrowLeft" | "ArrowRight" if poke.alt && poke.shift && self.drags() => self.nudge(mood, done, &poke.key, true),
            "ArrowDown" => self.walk(mood, done, &data, &plan, if first && self.chosen(mood).is_empty() { spot } else { (spot + 1).min(last) }, poke),
            "ArrowUp" => self.walk(mood, done, &data, &plan, spot.saturating_sub(1), poke),
            "PageDown" => self.walk(mood, done, &data, &plan, (spot + PAGE).min(last), poke),
            "PageUp" => self.walk(mood, done, &data, &plan, spot.saturating_sub(PAGE), poke),
            "Home" => self.walk(mood, done, &data, &plan, 0, poke),
            "End" => self.walk(mood, done, &data, &plan, last, poke),
            "ArrowRight" if line.folder && !line.open => self.turn(mood, done, &id, Some(true)),
            "ArrowRight" if line.open && plan.lines.get(spot + 1).is_some_and(|next| next.deep > line.deep) => self.walk(mood, done, &data, &plan, spot + 1, poke),
            "ArrowLeft" if line.open => self.turn(mood, done, &id, Some(false)),
            "ArrowLeft" => {
                if let Some(up) = plan.above(spot) {
                    self.walk(mood, done, &data, &plan, up, poke);
                }
            }
            "Enter" => self.enter_row(mood, done, &id),
            " " if mood.typed.is_empty() => {
                if self.checks() {
                    self.mark_tick(mood, done, &id);
                } else if self.many() {
                    self.flip(mood, done, &id);
                } else {
                    self.choose(mood, done, vec![id]);
                }
            }
            "*" => {
                mood.deaf = true;
                self.trace(mood, done, &data, &plan);
                let mut open = (*self.open(mood, &data)).clone();
                open.extend(data.kids(data.up(line.at)).into_iter().filter(|kid| data.leaves()[*kid].folder && !data.leaves()[*kid].twig.has("lazy")).map(|kid| Rc::clone(&data.leaves()[kid].id)));
                self.spread(mood, done, open);
            }
            "F2" if self.renames() => self.rename(mood, done),
            "Delete" | "Backspace" if self.removes() && mood.typed.is_empty() => self.delete(mood, done, &self.hand(mood), false),
            "Escape" => {
                if mood.drag.take().is_some() {
                    mood.said = "Not moved".into();
                    mood.skip = true;
                } else if mood.clip.take().is_none() {
                    mood.several = false;
                    self.choose(mood, done, Vec::new());
                }
            }
            _ => {}
        }
    }

    fn sure(&self, mood: &mut Mood, done: &mut Done) {
        if let Some(ids) = mood.sure.take() {
            self.delete(mood, done, &ids, true);
        }
    }

    fn seek(&self, mood: &mut Mood, done: &mut Done, text: &str) {
        let shown = std::mem::replace(&mut mood.typed, text.into());
        let mark = mood.next();
        if mood.deaf || text.trim().is_empty() {
            done.later.push((0, Deed::Hush(mark)));
            return;
        }
        done.later.push((TYPED, Deed::Hush(mark)));
        let data = self.data(mood);
        let plan = self.plan(mood, &data);
        let low = text.trim_start().to_lowercase();
        let Some(now) = self.now(mood, &data, &plan) else { return };
        let from = if shown.is_empty() { now + 1 } else { now };
        let hit = (from..plan.lines.len()).chain(0..from.min(plan.lines.len())).find(|spot| data.leaves()[plan.lines[*spot].at].twig.name.to_lowercase().starts_with(&low));
        if let Some(to) = hit {
            self.walk(mood, done, &data, &plan, to, &Poke::default());
        }
    }

    fn search(&self, mood: &mut Mood, done: &mut Done, text: &str) {
        if let Some(find) = self.p.find.clone() {
            let words = if text.is_empty() { Vec::new() } else { vec![text.to_string()] };
            done.calls.push(Box::new(move || (find.set)(words)));
        }
        mood.find = text.into();
        mood.peek.clear();
        mood.rewind();
        mood.glide = None;
        let mut next = mood.clone();
        next.find = text.into();
        if !text.trim().is_empty() && self.p.find.is_none() {
            let found = self.plan(&next, &self.data(&next)).found;
            mood.said = format!("{} found", plural(found, "item", "items"));
        }
    }

    fn follow(&self, mood: &mut Mood, done: &mut Done) {
        let Some(drag) = mood.drag.clone().filter(|drag| drag.live) else { return };
        let data = self.data(mood);
        let plan = self.plan(mood, &data);
        let row = self.tall_row(mood);
        let y = (drag.local + drag.page.1 - drag.from.1 + self.cache.0.borrow().scroll) / row;
        let step = self.p.look.pick([12.0, 14.0, 16.0, 20.0, 22.0]);
        let wish = drag.deep as i64 + ((drag.page.0 - drag.from.0) / step).round() as i64;
        let aimed = aim(&data, &plan, y, wish, self.order(mood).is_some());
        if aimed == drag.aim {
            return;
        }
        let raw = self.raw(mood);
        let why = aimed.as_ref().and_then(|aim| raw.moved(&drag.ids, aim.into.map(|at| raw.leaves()[at].id.to_string()).as_deref(), aim.at).err());
        let hold = aimed.as_ref().and_then(|aim| aim.hold).filter(|_| why.is_none());
        let old = drag.aim.as_ref().and_then(|aim| aim.hold);
        if hold.is_some() && hold != old {
            done.later.push((SPRING, Deed::Spring(hold.unwrap_or_default() as u32)));
        }
        mood.drag = Some(Drag { aim: aimed, why, ..drag });
    }

    fn edge(&self, mood: &mut Mood, done: &mut Done, poke: &Poke) {
        let Some(drag) = mood.drag.clone().filter(|drag| drag.live) else { return };
        let data = self.data(mood);
        let plan = self.plan(mood, &data);
        let row = self.tall_row(mood);
        let scroll = self.cache.0.borrow().scroll;
        let total = plan.lines.len() as f64 * row;
        let y = drag.at.1;
        let reach = |far: f64| 1.0 + (far / 14.0).clamp(0.0, 4.0).floor();
        match self.height() {
            Some(height) if total > height => {
                let top = drag.from.1 - drag.local - poke.page.1;
                let (high, low) = (top.max(0.0), (top + height).min(poke.view));
                let spot = if y < high + MARGIN && scroll > 0.0 {
                    Some(((scroll / row).ceil() - reach(high + MARGIN - y)).max(0.0) as usize)
                } else if y > low - MARGIN && scroll + height < total - 1.0 {
                    Some((((scroll + height) / row).floor() + reach(y - low + MARGIN) - 1.0) as usize)
                } else {
                    None
                };
                if let Some(line) = spot.and_then(|spot| plan.lines.get(spot.min(plan.lines.len() - 1))) {
                    done.asks.push(Asks::Focus(self.row_id(&data.leaves()[line.at].id)));
                }
            }
            _ => {
                if y < MARGIN {
                    done.asks.push(Asks::Roll(-10.0 * reach(MARGIN - y)));
                } else if poke.view > 0.0 && y > poke.view - MARGIN {
                    done.asks.push(Asks::Roll(10.0 * reach(y - poke.view + MARGIN)));
                }
            }
        }
        if let Some(drag) = &mut mood.drag {
            drag.page.1 = drag.at.1 + poke.page.1;
        }
        self.follow(mood, done);
        done.later.push((EDGE, Deed::Edge(drag.mark)));
    }

    fn drop(&self, mood: &mut Mood, done: &mut Done) {
        mood.touch = None;
        self.follow(mood, done);
        let drag = mood.drag.take().filter(|drag| drag.live);
        mood.skip |= drag.is_some();
        if mood.skip {
            done.later.push((LIFT, Deed::Settle));
        }
        let Some(drag) = drag else { return };
        let Some(aim) = drag.aim else { return };
        let data = self.raw(mood);
        let into = aim.into.map(|at| data.leaves()[at].id.to_string());
        if let Some(why) = drag.why {
            mood.said = why;
        } else if self.carry(mood, done, &drag.ids, into, aim.at) {
            self.after(mood, done, drag.ids);
        }
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, poke: &Poke) -> Done {
        let mut done = Done::default();
        let out = &mut done;
        match deed {
            Deed::Wake(coarse, text) => {
                mood.coarse = *coarse;
                if let Some(text) = text {
                    self.load(mood, text);
                }
            }
            Deed::Scroll => {
                self.cache.0.borrow_mut().scroll = poke.scroll;
                let spot = (poke.scroll / self.tall_row(mood)).max(0.0) as usize;
                mood.top = if self.has("sticky") { spot } else { spot / STEP * STEP };
                if mood.drag.is_some() {
                    self.follow(mood, out);
                }
            }
            Deed::Row(id) => self.click(mood, out, id, poke),
            Deed::Twice(id) => {
                let data = self.raw(mood);
                if data.find(id).is_some_and(|at| !data.leaves()[at].folder) || self.has("double") {
                    self.enter_row(mood, out, id);
                }
            }
            Deed::Twist(id) => {
                if !std::mem::take(&mut mood.skip) {
                    mood.keys = false;
                    self.turn(mood, out, id, None);
                    mood.now = Some(id.clone());
                    out.asks.push(Asks::Focus(self.hold_id()));
                }
            }
            Deed::Tick(id) => {
                mood.now = Some(id.clone());
                self.mark_tick(mood, out, id);
            }
            Deed::Press(id, grip) => {
                if poke.button != 0 || mood.edit.is_some() {
                    return done;
                }
                mood.skip = false;
                if poke.finger && !grip {
                    if self.menus() {
                        let mark = mood.next();
                        mood.touch = Some((mark, poke.page));
                        out.later.push((HOLD, Deed::Hold(mark, id.clone())));
                    }
                    return done;
                }
                let data = self.data(mood);
                let plan = self.plan(mood, &data);
                let Some(spot) = plan.spot(&data, id).filter(|_| self.drags()) else { return done };
                let leaf = &data.leaves()[plan.lines[spot].at];
                if leaf.twig.has("locked") || leaf.twig.has("disabled") {
                    return done;
                }
                let chosen = self.chosen(mood);
                let ids = if chosen.contains(id) { data.tops(&chosen).into_iter().map(|at| data.leaves()[at].id.to_string()).collect() } else { vec![id.clone()] };
                let row = self.tall_row(mood);
                let scroll = self.cache.0.borrow().scroll;
                let mark = mood.next();
                let local = (spot as f64).mul_add(row, poke.inner.clamp(0.0, row)) - scroll;
                mood.drag = Some(Drag { ids, from: poke.page, local, deep: leaf.deep, live: false, finger: poke.finger, at: poke.at, page: poke.page, aim: None, why: None, mark });
            }
            Deed::Move => {
                if mood.touch.is_some_and(|(_, from)| (from.0 - poke.page.0).hypot(from.1 - poke.page.1) > 2.0 * FAR) {
                    mood.touch = None;
                }
                let Some(drag) = &mut mood.drag else { return done };
                if poke.buttons == 0 && !drag.finger {
                    self.drop(mood, out);
                    return done;
                }
                drag.at = poke.at;
                drag.page = poke.page;
                if !drag.live {
                    if (drag.from.0 - poke.page.0).hypot(drag.from.1 - poke.page.1) < FAR {
                        return done;
                    }
                    drag.live = true;
                    out.later.push((EDGE, Deed::Edge(drag.mark)));
                    mood.menu = None;
                    out.tone = Some(480.0);
                }
                self.follow(mood, out);
            }
            Deed::Drop => self.drop(mood, out),
            Deed::Cancel => {
                mood.touch = None;
                mood.drag = None;
                mood.skip = false;
            }
            Deed::Edge(mark) => {
                if mood.drag.as_ref().is_some_and(|drag| drag.mark == *mark) {
                    self.edge(mood, out, poke);
                }
            }
            Deed::Spring(at) => {
                let data = self.data(mood);
                let same = mood.drag.as_ref().and_then(|drag| drag.aim.as_ref()?.hold).filter(|hold| *hold as u32 == *at);
                if let Some(leaf) = same.and_then(|at| data.leaves().get(at)) {
                    self.turn(mood, out, &leaf.id, Some(true));
                    if let Some(drag) = &mut mood.drag {
                        drag.aim = None;
                    }
                    self.follow(mood, out);
                }
            }
            Deed::Hold(mark, id) => {
                if let Some((_, from)) = mood.touch.filter(|(own, _)| own == mark) {
                    mood.touch = None;
                    mood.skip = true;
                    mood.now = Some(id.clone());
                    mood.menu = Some(Menu { orders: false, at: (from.0, from.1 - poke.page.1), hot: None });
                    out.tone = Some(600.0);
                }
            }
            Deed::Settle => mood.skip = false,
            Deed::Plain(mark) => {
                if mood.glide.as_ref().is_some_and(|glide| glide.mark == *mark) {
                    mood.glide = None;
                    mood.fresh.clear();
                }
            }
            Deed::Key => self.key(mood, out, poke),
            Deed::Typed => self.seek(mood, out, &poke.value),
            Deed::Hush(mark) => {
                if mood.mark == *mark || mood.typed.trim().is_empty() || mood.deaf {
                    mood.typed.clear();
                    mood.deaf = false;
                } else {
                    let mark = mood.mark;
                    out.later.push((TYPED, Deed::Hush(mark)));
                }
            }
            Deed::Draft => {
                let data = self.raw(mood);
                if let Some(mut edit) = mood.edit.take() {
                    edit.bad = Some(poke.value.trim()).filter(|text| !text.is_empty()).and_then(|text| self.faulty(&data, &edit, text));
                    edit.text = poke.value.clone();
                    mood.edit = Some(edit);
                }
            }
            Deed::DraftKey => match poke.key.as_str() {
                "Enter" => self.commit(mood, out, false),
                "Escape" => {
                    mood.edit = None;
                    self.see(mood, out);
                }
                _ => {}
            },
            Deed::Leave(mark) => {
                if mood.edit.as_ref().is_some_and(|edit| edit.mark == *mark) {
                    self.commit(mood, out, true);
                }
            }
            Deed::Menu(id, low) => {
                mood.touch = None;
                mood.drag = None;
                if let Some(id) = id {
                    mood.now = Some(id.clone());
                    if !self.chosen(mood).contains(id) {
                        self.choose(mood, out, vec![id.clone()]);
                    }
                } else {
                    mood.now = None;
                    self.choose(mood, out, Vec::new());
                }
                mood.menu = Some(Menu { orders: false, at: poke.at, hot: low.then_some(0) });
                if self.jobs(mood).is_empty() {
                    mood.menu = None;
                }
                out.asks.push(Asks::Focus(self.hold_id()));
            }
            Deed::Orders => {
                mood.menu = Some(Menu { orders: true, at: poke.at, hot: None });
                out.asks.push(Asks::Focus(self.hold_id()));
            }
            Deed::Hot(at) => {
                if let Some(menu) = &mut mood.menu {
                    menu.hot = Some(*at);
                }
            }
            Deed::Do(_) | Deed::Shut if mood.skip => mood.skip = false,
            Deed::Do(job) => self.work(mood, out, *job),
            Deed::Shut => {
                mood.menu = None;
                out.asks.push(Asks::Focus(self.hold_id()));
            }
            Deed::New(folder) => self.fresh(mood, out, *folder),
            Deed::Sure => self.sure(mood, out),
            Deed::Never => {
                mood.sure = None;
                self.see(mood, out);
            }
            Deed::Undo => {
                self.back(mood, out, false);
                self.see(mood, out);
            }
            Deed::Redo => self.back(mood, out, true),
            Deed::Calm(mark) => {
                if mood.toast.as_ref().is_some_and(|(own, _)| own == mark) {
                    mood.toast = None;
                }
            }
            Deed::Find => self.search(mood, out, &poke.value),
            Deed::FindKey => match poke.key.as_str() {
                "Escape" => self.search(mood, out, ""),
                "ArrowDown" | "Enter" => {
                    let data = self.data(mood);
                    let plan = self.plan(mood, &data);
                    let sieve = self.sieve(mood);
                    let first = plan.lines.iter().find(|line| sieve.idle() || !line.folder).or(plan.lines.first()).map(|line| data.leaves()[line.at].id.to_string());
                    if let Some(id) = first {
                        mood.keys = true;
                        mood.now = Some(id.clone());
                        mood.anchor = Some(id.clone());
                        self.choose(mood, out, vec![id.clone()]);
                        if poke.key == "Enter" {
                            told(out, &self.p.onopen, id);
                        }
                        self.see(mood, out);
                    }
                }
                _ => {}
            },
            Deed::Wipe => {
                self.search(mood, out, "");
                out.asks.push(Asks::Focus(format!("{}-find", self.id)));
            }
            Deed::Kind(at) => {
                mood.kind = if mood.kind == Some(*at) { None } else { Some(*at) };
                mood.peek.clear();
                mood.rewind();
            }
            Deed::All(wide) => {
                let data = self.data(mood);
                let plan = self.plan(mood, &data);
                self.trace(mood, out, &data, &plan);
                let open = if *wide { data.leaves().iter().filter(|leaf| leaf.folder && !leaf.twig.has("lazy")).map(|leaf| Rc::clone(&leaf.id)).collect() } else { HashSet::new() };
                if !*wide {
                    mood.now = mood.now.as_deref().and_then(|id| data.find(id)).map(|at| data.above(at).first().copied().unwrap_or(at)).map(|at| data.leaves()[at].id.to_string());
                }
                self.spread(mood, out, open);
                mood.said = if *wide { "All open" } else { "All closed" }.into();
            }
            Deed::Blank => {
                if !std::mem::take(&mut mood.skip) {
                    mood.now = None;
                    self.choose(mood, out, Vec::new());
                    out.asks.push(Asks::Focus(self.hold_id()));
                }
            }
            Deed::Clear => {
                mood.several = false;
                self.choose(mood, out, Vec::new());
                self.see(mood, out);
            }
            Deed::Go(id) => {
                let data = self.data(mood);
                self.unfold(mood, out, &data, id);
                mood.now = Some(id.clone());
                mood.anchor = Some(id.clone());
                self.choose(mood, out, vec![id.clone()]);
                self.see(mood, out);
            }
            Deed::Retry(id) => {
                mood.wait.retain(|(one, _)| one != id);
                mood.wait.push((id.clone(), self.raw(mood)));
                told(out, &self.p.onopen, id.clone());
            }
            Deed::Reload => {
                if let Some(retry) = self.p.onretry.clone() {
                    out.calls.push(Box::new(move || retry()));
                }
            }
        }
        done
    }

    pub fn save(&self, mood: &Mood) -> String {
        let mut out = Vec::new();
        if let Some(open) = &mood.open {
            let mut ids: Vec<&str> = open.iter().map(|id| &**id).collect();
            ids.sort_unstable();
            out.push(format!("open\t{}", ids.join("\t")));
        }
        if let Some(chosen) = &mood.chosen {
            out.push(format!("chosen\t{}", chosen.join("\t")));
        }
        if let Some(ticked) = &mood.ticked {
            out.push(format!("ticked\t{}", ticked.join("\t")));
        }
        if let Some((how, down)) = mood.order {
            out.push(format!("order\t{}\t{down}", how.say()));
        }
        out.join("\n")
    }

    pub fn load(&self, mood: &mut Mood, text: &str) {
        for line in text.lines() {
            let (name, rest) = line.split_once('\t').unwrap_or((line, ""));
            let words = || rest.split('\t').filter(|word| !word.is_empty());
            let all = || words().map(String::from).collect::<Vec<String>>();
            match name {
                "open" if self.p.opened.is_none() => mood.open = Some(Rc::new(words().map(Rc::from).collect())),
                "chosen" if self.p.chosen.is_none() => mood.chosen = Some(all()),
                "ticked" if self.p.checked.is_none() => mood.ticked = Some(all()),
                "order" => mood.order = Sorting::ALL.iter().find(|(_, name)| words().next() == Some(*name)).map(|(how, _)| (*how, words().nth(1) == Some("true"))),
                _ => {}
            }
        }
    }
}
