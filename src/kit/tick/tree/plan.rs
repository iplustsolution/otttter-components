use std::collections::HashSet;
use std::rc::Rc;

use super::moves::ending;
use super::twig::TreeData;

pub type Open = Rc<HashSet<Rc<str>>>;

const MANY: usize = 500;
const STICKY: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub at: usize,
    pub deep: usize,
    pub folder: bool,
    pub open: bool,
    pub place: usize,
    pub count: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub lines: Vec<Line>,
    pub found: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sieve {
    pub words: Vec<String>,
    pub kind: Vec<String>,
}

impl Sieve {
    pub fn new(find: &str, kind: Option<&str>) -> Sieve {
        let cut = |text: &str| text.split_whitespace().map(|word| word.trim_start_matches('.').to_lowercase()).filter(|word| !word.is_empty()).collect();
        Sieve { words: find.split_whitespace().map(str::to_lowercase).collect(), kind: kind.map(cut).unwrap_or_default() }
    }

    pub fn idle(&self) -> bool {
        self.words.is_empty() && self.kind.is_empty()
    }

    fn fits(&self, data: &TreeData, at: usize) -> bool {
        let leaf = &data.leaves()[at];
        let kind = self.kind.is_empty() || {
            let end = ending(&leaf.twig.name).to_lowercase();
            self.kind.iter().any(|kind| match kind.as_str() {
                "changed" => leaf.twig.git.is_some(),
                "folders" => leaf.folder,
                kind => !leaf.folder && kind == end,
            })
        };
        kind && (self.words.is_empty() || {
            let name = leaf.twig.name.to_lowercase();
            let path = if self.words.iter().any(|word| word.contains('/')) { data.path(at).to_lowercase() } else { String::new() };
            self.words.iter().all(|word| if word.contains('/') { path.contains(word.as_str()) } else { name.contains(word.as_str()) })
        })
    }
}

pub fn dawn(data: &TreeData, closed: bool, levels: Option<usize>) -> Open {
    let all = !closed && data.len() <= MANY;
    let folders = data.leaves().iter().filter(|leaf| leaf.folder && !leaf.twig.has("lazy"));
    Rc::new(folders.filter(|leaf| leaf.twig.open.unwrap_or_else(|| levels.map_or(all, |levels| leaf.deep < levels))).map(|leaf| Rc::clone(&leaf.id)).collect())
}

pub fn plan(data: &TreeData, open: &Open, sieve: &Sieve, peek: &[String]) -> Plan {
    let total = data.len();
    let idle = sieve.idle();
    let fits: Vec<bool> = if idle { Vec::new() } else { (0..total).map(|at| sieve.fits(data, at)).collect() };
    let mut holds = vec![false; if idle { 0 } else { total }];
    for at in (0..holds.len()).rev() {
        if fits[at] || holds[at] {
            if let Some(up) = data.up(at) {
                holds[up] = true;
            }
        }
    }
    let mut lines: Vec<Line> = Vec::new();
    let mut counts = vec![0usize; total + 1];
    let mut at = 0;
    let mut own = 0;
    while at < total {
        let leaf = &data.leaves()[at];
        own = if at >= own { 0 } else { own };
        if !idle && !fits[at] && !holds[at] && own == 0 {
            at = data.end(at);
            continue;
        }
        let wide = if idle { open.contains(&leaf.id) } else { holds[at] != peek.iter().any(|id| **id == *leaf.id) };
        let slot = data.up(at).map_or(0, |up| up + 1);
        counts[slot] += 1;
        lines.push(Line { at, deep: leaf.deep, folder: leaf.folder, open: leaf.folder && wide, place: counts[slot], count: 0 });
        if !idle && wide && !holds[at] {
            own = own.max(data.end(at));
        }
        at = if leaf.folder && !wide { data.end(at) } else { at + 1 };
    }
    for line in &mut lines {
        line.count = counts[data.up(line.at).map_or(0, |up| up + 1)];
    }
    Plan { lines, found: fits.iter().filter(|fit| **fit).count() }
}

impl Plan {
    pub fn spot(&self, data: &TreeData, id: &str) -> Option<usize> {
        self.lines.iter().position(|line| *data.leaves()[line.at].id == *id)
    }

    pub fn above(&self, spot: usize) -> Option<usize> {
        let deep = self.lines[spot].deep;
        self.lines[..spot].iter().rposition(|line| line.deep < deep)
    }

    pub fn pinned(&self, data: &TreeData, top: usize) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        while out.len() < STICKY {
            let Some(line) = self.lines.get(top + out.len()) else { break };
            let above = data.above(line.at);
            let Some(next) = above.get(out.len()) else { break };
            if out.iter().zip(&above).any(|(one, two)| one != two) {
                break;
            }
            out.push(*next);
        }
        out
    }
}

pub fn ticks(data: &TreeData, ticked: &[String]) -> Vec<u8> {
    let have: HashSet<&str> = ticked.iter().map(String::as_str).collect();
    let mut sums = vec![(0usize, 0usize); data.len()];
    let mut out = vec![0; data.len()];
    for at in (0..data.len()).rev() {
        if data.end(at) == at + 1 {
            sums[at] = (1, usize::from(have.contains(&*data.leaves()[at].id)));
        }
        let (all, on) = sums[at];
        out[at] = if on == 0 { 0 } else if on == all { 2 } else { 1 };
        if let Some(up) = data.up(at) {
            sums[up] = (sums[up].0 + all, sums[up].1 + on);
        }
    }
    out
}

pub fn tick(data: &TreeData, ticked: &[String], at: usize) -> Vec<String> {
    let mut have: HashSet<&str> = ticked.iter().map(String::as_str).collect();
    let ends: Vec<&str> = (at..data.end(at)).filter(|one| data.end(*one) == one + 1 && (*one == at || !data.leaves()[*one].twig.has("disabled"))).map(|one| &*data.leaves()[one].id).collect();
    if ends.iter().all(|id| have.contains(id)) {
        ends.iter().for_each(|id| {
            have.remove(id);
        });
    } else {
        have.extend(ends);
    }
    data.leaves().iter().filter(|leaf| have.contains(&*leaf.id)).map(|leaf| leaf.id.to_string()).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Aim {
    pub into: Option<usize>,
    pub at: usize,
    pub line: Option<(usize, usize)>,
    pub hold: Option<usize>,
}

pub fn aim(data: &TreeData, plan: &Plan, y: f64, wish: i64, only_into: bool) -> Option<Aim> {
    let last = plan.lines.len();
    let spot = (y.max(0.0).floor() as usize).min(last);
    let part = y - spot as f64;
    let end = |into: Option<usize>| data.kids(into).len();
    let line = plan.lines.get(spot);
    if only_into {
        let into = line.and_then(|line| if line.folder { Some(line.at) } else { data.up(line.at) });
        return Some(Aim { into, at: end(into), line: None, hold: line.filter(|line| line.folder && !line.open).map(|line| line.at) });
    }
    if let Some(line) = line.filter(|line| line.folder && (0.28..0.72).contains(&part) && !data.leaves()[line.at].twig.has("locked")) {
        return Some(Aim { into: Some(line.at), at: end(Some(line.at)), line: None, hold: (!line.open).then_some(line.at) });
    }
    let edge = if spot < last && part >= 0.5 { spot + 1 } else { spot };
    let low = plan.lines.get(edge).map_or(0, |line| line.deep);
    let Some(before) = edge.checked_sub(1).map(|at| plan.lines[at]) else {
        return Some(Aim { into: None, at: 0, line: Some((0, 0)), hold: None });
    };
    let high = before.deep + usize::from(before.open && plan.lines.get(edge).is_some_and(|line| line.deep > before.deep));
    let deep = usize::try_from(wish.max(0)).unwrap_or(0).clamp(low.min(high), high);
    if deep > before.deep {
        return Some(Aim { into: Some(before.at), at: 0, line: Some((edge, deep)), hold: None });
    }
    let own = std::iter::successors(Some(before.at), |at| data.up(*at)).find(|at| data.leaves()[*at].deep == deep)?;
    let into = data.up(own);
    let at = data.kids(into).into_iter().position(|kid| kid == own)? + 1;
    Some(Aim { into, at, line: Some((edge, deep)), hold: None })
}
