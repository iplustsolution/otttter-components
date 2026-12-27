use super::item::Milestone;

pub const MAIN: &str = "main";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Above,
    Below,
    Through,
    Leaves,
    Joins,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rail {
    pub lane: usize,
    pub to: usize,
    pub track: Track,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub lane: usize,
    pub head: bool,
    pub rails: Vec<Rail>,
}

struct Branch<'a> {
    name: &'a str,
    first: usize,
    last: usize,
    merge: Option<usize>,
    fork: Option<usize>,
    lane: usize,
}

impl Branch<'_> {
    fn top(&self) -> usize {
        self.merge.unwrap_or(self.first)
    }

    fn end(&self) -> usize {
        self.fork.unwrap_or(self.last)
    }
}

pub fn trunk<'a>(items: &[&'a Milestone]) -> &'a str {
    let named = |name: &str| items.iter().find_map(|item| item.branch.as_deref().filter(|branch| *branch == name));
    named(MAIN).or_else(|| named("master")).or_else(|| items.iter().rev().find_map(|item| item.branch.as_deref())).unwrap_or(MAIN)
}

pub fn graph(items: &[&Milestone]) -> (Vec<Commit>, usize) {
    let trunk = trunk(items);
    let of = |at: usize| items[at].branch.as_deref().unwrap_or(trunk);
    let mut branches: Vec<Branch> = Vec::new();
    for at in 0..items.len() {
        let name = of(at);
        match branches.iter_mut().find(|branch| branch.name == name) {
            Some(branch) => branch.last = at,
            None => branches.push(Branch { name, first: at, last: at, merge: None, fork: None, lane: 0 }),
        }
    }
    for branch in &mut branches {
        if branch.name == trunk {
            continue;
        }
        let base = (branch.first..=branch.last).filter(|at| of(*at) == branch.name).find_map(|at| items[at].fork.as_deref()).unwrap_or(trunk);
        branch.fork = (branch.last + 1..items.len()).find(|at| of(*at) == base);
        branch.merge = (0..branch.first).rev().find(|at| items[*at].merge.as_deref() == Some(branch.name));
    }
    let mut order: Vec<usize> = (0..branches.len()).collect();
    order.sort_by_key(|at| (branches[*at].name != trunk, branches[*at].top()));
    let mut busy: Vec<usize> = Vec::new();
    for at in order {
        let (top, end) = (branches[at].top(), branches[at].end());
        let own = branches[at].name == trunk;
        let free = busy.iter().skip(1).position(|until| *until <= top).map(|lane| lane + 1).filter(|_| !own);
        let lane = free.unwrap_or(busy.len());
        if lane == busy.len() {
            busy.push(end);
        } else {
            busy[lane] = end;
        }
        branches[at].lane = lane;
    }
    let lane_of = |name: &str| branches.iter().find(|branch| branch.name == name).map_or(0, |branch| branch.lane);
    let rows = (0..items.len())
        .map(|at| {
            let lane = lane_of(of(at));
            let mut rails = Vec::new();
            for branch in &branches {
                let (top, end) = (branch.top(), branch.end());
                let straight = |track: Track| Rail { lane: branch.lane, to: branch.lane, track };
                if of(at) == branch.name {
                    if at > top {
                        rails.push(straight(Track::Above));
                    }
                    if at < end {
                        rails.push(straight(Track::Below));
                    }
                } else if at > top && at < end {
                    rails.push(straight(Track::Through));
                }
                if branch.merge == Some(at) {
                    rails.push(Rail { lane, to: branch.lane, track: Track::Leaves });
                }
                if branch.fork == Some(at) {
                    rails.push(Rail { lane, to: branch.lane, track: Track::Joins });
                }
            }
            Commit { lane, head: branches.iter().any(|branch| branch.first == at), rails }
        })
        .collect();
    (rows, busy.len().max(1))
}
