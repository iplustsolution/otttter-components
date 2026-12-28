use std::collections::BTreeSet;

use super::draw::Seats;
use super::item::{SideItem, SideKind};
use super::live::Mood;
use super::words::{word, SideWord};
use super::Sidebar;
use crate::kit::menu::plan::{fits, fold};

pub const SMALLEST: f64 = 160.0;
pub const LARGEST: f64 = 640.0;
const USUAL: [f64; 5] = [208.0, 232.0, 256.0, 288.0, 320.0];
const MOST: usize = 40;

#[derive(Clone)]
pub struct Flat {
    pub item: SideItem,
    pub key: String,
    pub up: Option<usize>,
    pub kids: Vec<usize>,
    pub depth: usize,
}

pub struct Kit {
    pub p: Sidebar<()>,
    pub uid: String,
    pub id: String,
    pub live: bool,
    pub flat: Vec<Flat>,
    pub roots: Vec<usize>,
    pub last: Vec<usize>,
}

fn grow(rows: Vec<SideItem>, up: Option<usize>, depth: usize, path: &str, all: &mut Vec<Flat>) -> Vec<usize> {
    let mut used = BTreeSet::new();
    rows.into_iter()
        .map(|mut item| {
            let inside = std::mem::take(&mut item.rows);
            let name: String = item.id.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
            let plain = if path.is_empty() { name } else { format!("{path}/{name}") };
            let mut key = plain.clone();
            let mut turn = 2;
            while !used.insert(key.clone()) {
                key = format!("{plain}~{turn}");
                turn += 1;
            }
            let at = all.len();
            let deeper = if item.kind == SideKind::Group { depth } else { depth + 1 };
            all.push(Flat { item, key: key.clone(), up, kids: Vec::new(), depth });
            let kids = grow(inside, Some(at), deeper, &key, all);
            all[at].kids = kids;
            at
        })
        .collect()
}

pub fn bare(address: &str) -> &str {
    let path = address.split(['?', '#']).next().unwrap_or_default();
    path.trim_end_matches('/')
}

macro_rules! strip {
    ($from:ident: $($field:ident)*) => {
        Sidebar { look: $from.look, kids: Vec::new(), head: None, foot: None, $($field: $from.$field,)* }
    };
}

impl Kit {
    pub fn new<N>(mut p: Sidebar<N>, uid: &str, live: bool) -> (Kit, Seats<N>) {
        let seats = Seats { kids: std::mem::take(&mut p.kids), head: p.head.take(), foot: p.foot.take() };
        let mut p = strip!(p: title label list_class menu_class item_class items last brand brand_text logo home spaces space user user_text user_photo user_href user_menu current width min max recent pinned
            placeholder empty hotkey find_key remember lang loading onpick onaction onspace oncollapse onresize onpins);
        let mut flat = Vec::new();
        let roots = grow(p.items.take().unwrap_or_default().0, None, 0, "", &mut flat);
        let last = grow(p.last.take().unwrap_or_default().0, None, 0, "", &mut flat);
        let id = p.look.id.take().unwrap_or_else(|| format!("sidebar-{uid}"));
        (Kit { p, uid: uid.to_string(), id, live, flat, roots, last }, seats)
    }

    pub fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    pub fn say(&self, which: SideWord) -> &'static str {
        word(self.p.lang.as_deref(), which)
    }

    pub fn name(&self, which: SideWord, name: &str) -> String {
        self.say(which).replace("{name}", name)
    }

    pub fn count(&self, which: SideWord, count: usize) -> String {
        self.say(which).replace("{n}", &count.to_string())
    }

    pub fn find_id(&self) -> String {
        format!("{}-find", self.id)
    }

    pub fn door_id(&self) -> String {
        format!("{}-door", self.id)
    }

    pub fn row_id(&self, zone: &str, at: usize) -> String {
        format!("{}-{zone}{at}", self.id)
    }

    pub fn bounds(&self) -> (f64, f64) {
        let read = |number: Option<crate::Num>, usual: f64| number.map(|number| number.get()).filter(|number| number.is_finite()).unwrap_or(usual);
        let low = read(self.p.min, SMALLEST).clamp(96.0, 1200.0);
        (low, read(self.p.max, LARGEST).clamp(low, 1600.0))
    }

    pub fn usual(&self) -> f64 {
        let dual = if self.has("dual") { 72.0 } else { 0.0 };
        let asked = self.p.width.map(|width| width.get()).filter(|width| width.is_finite() && *width > 0.0);
        asked.unwrap_or(self.p.look.pick(USUAL) + dual).clamp(96.0, 1600.0)
    }

    pub fn wide(&self, mood: &Mood) -> f64 {
        let (low, high) = self.bounds();
        match mood.wide {
            Some(wide) => wide.clamp(low, high),
            None => self.usual(),
        }
    }

    pub fn at(&self, key: &str) -> Option<usize> {
        self.flat.iter().position(|flat| flat.key == key)
    }

    fn rows(&self) -> impl Iterator<Item = (usize, &Flat)> {
        self.flat.iter().enumerate().filter(|(_, flat)| flat.item.kind == SideKind::Row)
    }

    pub fn current(&self, mood: &Mood) -> Option<usize> {
        if let Some(asked) = self.p.current.as_deref() {
            let fits = |flat: &Flat| flat.key == asked || flat.item.id == asked || flat.item.href.as_deref() == Some(asked);
            return self.rows().find(|(_, flat)| fits(flat)).map(|(at, _)| at);
        }
        let now = mood.now.as_deref().and_then(|now| self.at(now));
        now.or_else(|| self.rows().find(|(_, flat)| flat.item.active).map(|(at, _)| at))
    }

    pub fn here(&self, mood: &Mood) -> Option<usize> {
        if let Some(at) = self.current(mood) {
            return Some(at);
        }
        let here = bare(&mood.here);
        if mood.here.is_empty() {
            return None;
        }
        let paths = || self.rows().filter_map(|(at, flat)| flat.item.href.as_deref().filter(|href| href.starts_with('/')).map(|href| (at, bare(href))));
        let within = |path: &str| !path.is_empty() && here.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'));
        paths().find(|(_, path)| *path == here).or_else(|| paths().filter(|(_, path)| within(path)).max_by_key(|(_, path)| path.len())).map(|(at, _)| at)
    }

    pub fn inside(&self, branch: usize, at: Option<usize>) -> bool {
        let mut up = at.and_then(|at| self.flat.get(at)).and_then(|flat| flat.up);
        while let Some(one) = up {
            if one == branch {
                return true;
            }
            up = self.flat[one].up;
        }
        false
    }

    pub fn opened(&self, mood: &Mood, at: usize) -> bool {
        let flat = &self.flat[at];
        let told = mood.folds.iter().find(|(key, _)| *key == flat.key).map(|(_, open)| *open);
        told.unwrap_or_else(|| flat.item.open || self.inside(at, self.here(mood)))
    }

    pub fn root_of(&self, at: usize) -> usize {
        let mut at = at;
        while let Some(up) = self.flat[at].up {
            at = up;
        }
        at
    }

    pub fn tab(&self, mood: &Mood) -> Option<usize> {
        let opens = |at: &usize| !self.flat[*at].kids.is_empty() && self.roots.contains(at);
        let told = mood.tab.filter(opens);
        told.or_else(|| self.here(mood).map(|at| self.root_of(at)).filter(opens)).or_else(|| self.roots.iter().copied().find(opens))
    }

    pub fn path(&self, at: usize) -> String {
        let mut names = Vec::new();
        let mut up = self.flat[at].up;
        while let Some(one) = up {
            names.push(self.flat[one].item.label.as_str());
            up = self.flat[one].up;
        }
        names.reverse();
        names.join(" / ")
    }

    pub fn asked<'a>(&self, mood: &'a Mood) -> Option<&'a str> {
        Some(mood.typed.trim()).filter(|asked| !asked.is_empty())
    }

    pub fn found(&self, asked: &str) -> Vec<usize> {
        let low = fold(asked);
        let mut all: Vec<(u8, usize)> = self
            .rows()
            .filter(|(_, flat)| flat.kids.is_empty() || flat.item.href.is_some())
            .filter(|(at, flat)| fits(&[&flat.item.label, flat.item.words.as_deref().unwrap_or_default(), flat.item.text.as_deref().unwrap_or_default(), &self.path(*at)].join(" "), asked))
            .map(|(at, flat)| {
                let name = fold(&flat.item.label);
                (if name.starts_with(&low) { 0 } else { u8::from(!name.contains(&low)) + 1 }, at)
            })
            .collect();
        all.sort_unstable();
        all.truncate(MOST);
        all.into_iter().map(|(_, at)| at).collect()
    }

    pub fn pinned(&self, mood: &Mood) -> Vec<String> {
        match &mood.pins {
            Some(pins) => pins.clone(),
            None => self.p.pinned.iter().flat_map(|names| names.0.iter()).filter_map(|name| self.rows().find(|(_, flat)| flat.key == *name || flat.item.id == *name)).map(|(_, flat)| flat.key.clone()).collect(),
        }
    }

    pub fn recent(&self, mood: &Mood) -> Vec<usize> {
        let most = self.p.recent.map_or(0, |most| most.get().clamp(0.0, 12.0) as usize);
        mood.recent.iter().filter_map(|key| self.at(key)).take(most).collect()
    }

    pub fn space(&self, mood: &Mood) -> Option<usize> {
        let all = &self.p.spaces.as_ref()?.0;
        let asked = mood.space.as_deref().or(self.p.space.as_deref());
        asked.and_then(|asked| all.iter().position(|one| one.id == asked)).or(if all.is_empty() { None } else { Some(0) })
    }
}
