use super::read::{length, unstamp, DAY, MOST};
use crate::kit::many_css::hue;
use crate::{Color, Strs};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub from: u32,
    pub long: u32,
    pub why: String,
    pub hue: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why<'a> {
    Early(u32),
    Late(u32),
    Outside(u32, u32),
    Closed(&'a str),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hours {
    pub min: Option<u32>,
    pub max: Option<u32>,
    pub off: Vec<Block>,
    pub only: Option<Vec<Block>>,
    pub long: u32,
    pub duration: bool,
}

fn within(from: u32, long: u32, at: u32) -> bool {
    (at + DAY - from % DAY) % DAY < long
}

impl Block {
    fn new(when: &str, why: &str, lone: u32) -> Option<Block> {
        let (from, to) = match when.split_once("..") {
            Some((from, to)) => (unstamp(from, false)?, unstamp(to, false)?),
            None => unstamp(when, false).map(|at| (at, at + lone))?,
        };
        let long = if to > from { to - from } else { to + DAY - from };
        Some(Block { from: from % DAY, long, why: why.trim().into(), hue: None })
    }

    pub fn end(&self) -> u32 {
        self.from + self.long
    }

    fn meets(&self, at: u32, long: u32) -> bool {
        within(self.from, self.long, at) || within(at, long, self.from)
    }
}

pub fn blocks(list: Option<&Strs>, lone: u32, usual: &str) -> Vec<Block> {
    let one = |line: &String| {
        let (when, why) = line.trim().split_once(' ').unwrap_or((line.trim(), usual));
        Block::new(when, why, lone)
    };
    list.map(|list| list.0.iter().filter_map(one).collect()).unwrap_or_default()
}

pub fn marks(list: Option<&Strs>) -> Vec<Block> {
    let one = |block: Block| {
        let (first, after) = block.why.split_once(' ').unwrap_or((&block.why, ""));
        match Color::parse(first) {
            Some(color) => Block { hue: Some(hue(color)), why: after.trim().into(), ..block },
            None => block,
        }
    };
    blocks(list, 60, "").into_iter().map(one).collect()
}

pub fn notes(list: Option<&Strs>) -> Vec<(u32, String)> {
    let one = |line: &String| line.split_once('=').and_then(|(when, text)| Some((unstamp(when, false)?, text.trim().to_string())));
    list.map(|list| list.0.iter().filter_map(one).collect()).unwrap_or_default()
}

impl Hours {
    pub fn wraps(&self) -> bool {
        !self.duration && matches!((self.min, self.max), (Some(min), Some(max)) if min > max)
    }

    pub fn end(&self) -> u32 {
        if self.duration { self.max.unwrap_or(MOST).min(MOST) } else { DAY - 1 }
    }

    pub fn why(&self, at: u32) -> Option<Why<'_>> {
        match (self.min, self.max) {
            (Some(min), Some(max)) if self.wraps() => {
                if at < min && at > max {
                    return Some(Why::Outside(min, max));
                }
            }
            (min, max) => {
                if let Some(min) = min.filter(|min| at < *min) {
                    return Some(Why::Early(min));
                }
                if let Some(max) = max.filter(|max| at > *max) {
                    return Some(Why::Late(max));
                }
            }
        }
        if self.duration {
            return None;
        }
        if let Some(block) = self.off.iter().find(|block| block.meets(at, self.long)) {
            return Some(Why::Closed(&block.why));
        }
        let hit = |block: &Block| within(block.from, block.long + 1, at);
        self.only.as_ref().filter(|only| !only.iter().any(hit)).map(|_| Why::Closed(""))
    }

    pub fn open(&self, at: u32) -> bool {
        self.why(at).is_none()
    }

    pub fn any_open(&self, from: u32, long: u32, step: u32) -> bool {
        (0..long).step_by(step.max(1) as usize).any(|more| self.open(from + more))
    }

    pub fn nearest(&self, at: u32, step: u32) -> Option<u32> {
        let (step, size) = (step.clamp(1, DAY), if self.duration { self.end() + 1 } else { DAY });
        let at = at.min(size - 1);
        if self.open(at) && at % step == 0 {
            return Some(at);
        }
        let base = at / step * step;
        let wraps = self.wraps() || (self.min.is_none() && self.max.is_none() && !self.duration);
        let turn = |far: i64| {
            let place = i64::from(base) + far * i64::from(step);
            let size = i64::from(size);
            let place = if wraps { place.rem_euclid(size) } else { place };
            u32::try_from(place).ok().filter(|place| i64::from(*place) < size && self.open(*place))
        };
        (0..=i64::from(size / step) + 1).find_map(|far| {
            let (up, down) = (turn(far + i64::from(at % step > 0)), turn(-far));
            match (up, down) {
                (Some(up), Some(down)) => Some(if up.abs_diff(at) < down.abs_diff(at) { up } else { down }),
                (up, down) => up.or(down),
            }
        })
    }

    pub fn slots(&self, step: u32) -> Vec<u32> {
        if self.duration {
            let end = self.max.unwrap_or(8 * 3600).min(MOST);
            return (1..=end / step.max(60)).map(|count| count * step.max(60)).filter(|at| self.min.map_or(true, |min| *at >= min)).collect();
        }
        let shown = |at: &u32| !matches!(self.why(*at), Some(Why::Early(_) | Why::Late(_) | Why::Outside(..)));
        let mut all: Vec<u32> = (0..DAY).step_by(step.max(60) as usize).filter(shown).collect();
        if let Some(min) = self.min.filter(|_| self.wraps()) {
            let late = all.iter().position(|at| *at >= min).unwrap_or_default();
            all.rotate_left(late);
        }
        all
    }

    pub fn crossed(&self, from: u32, long: u32) -> Option<&Block> {
        self.off.iter().find(|block| block.meets(from, long))
    }

    pub fn fits(&self, from: u32, long: u32) -> bool {
        match (self.min, self.max) {
            (Some(min), Some(max)) => {
                let window = if max >= min { max - min } else { max + DAY - min };
                (from + DAY - min) % DAY + long <= window
            }
            (Some(min), None) => from >= min && (from + long <= DAY || (from + long) % DAY >= min),
            (None, Some(max)) => (from + long) % DAY <= max,
            _ => true,
        }
    }
}

impl Why<'_> {
    pub fn text(self, at: &str, show: impl Fn(u32) -> String) -> String {
        match self {
            Why::Early(min) => format!("The earliest is {}", show(min)),
            Why::Late(max) => format!("The latest is {}", show(max)),
            Why::Outside(min, max) => format!("Open from {} to {}", show(min), show(max)),
            Why::Closed("") => format!("{at} is not free"),
            Why::Closed(why) => format!("{at} is not free: {why}"),
        }
    }
}

pub fn far(from: u32, to: u32) -> u32 {
    if to > from { to - from } else { to + DAY - from }
}

pub fn too(long: u32, shortest: Option<u32>, longest: Option<u32>) -> Option<String> {
    if let Some(least) = shortest.filter(|least| long < *least) {
        return Some(format!("Pick at least {}", length(least)));
    }
    longest.filter(|most| long > *most).map(|most| format!("Pick at most {}", length(most)))
}
