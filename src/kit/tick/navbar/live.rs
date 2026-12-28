use super::Navbar;
use crate::kit::entry::Tell;
use crate::kit::sect::Run;

const TOP: f64 = 72.0;
const DOWN: f64 = 12.0;
const UP: f64 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub hidden: bool,
    pub gone: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ride {
    pub last: f64,
    pub turn: f64,
    pub seen: Seen,
}

impl Ride {
    pub fn roll(mut self, to: f64) -> Ride {
        let to = if to.is_finite() { to.max(0.0) } else { self.last };
        let falling = to > self.last;
        let fell = self.last > self.turn;
        if to != self.last && falling != fell {
            self.turn = self.last;
        }
        self.last = to;
        if to <= TOP {
            self.seen.hidden = false;
            self.turn = to;
        } else if to - self.turn > DOWN {
            self.seen.hidden = true;
        } else if self.turn - to > UP {
            self.seen.hidden = false;
        }
        self
    }

    pub fn shut(mut self) -> Ride {
        self.seen.gone = true;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    Pick(String),
    Leave(String, String),
    Shut,
    Roll(f64),
}

impl Cue {
    pub fn of(name: &str, key: &str, scroll: f64) -> Option<Cue> {
        match name.split_once(':') {
            Some(("pick", id)) => Some(Cue::Pick(id.to_string())),
            Some(("leave", ids)) if key == "Escape" => ids.split_once(' ').map(|(bar, back)| Cue::Leave(bar.to_string(), back.to_string())),
            _ if name == "shut" => Some(Cue::Shut),
            _ if name == "roll" => Some(Cue::Roll(scroll)),
            _ => None,
        }
    }
}

pub fn closers(bar: &str) -> [String; 2] {
    [format!("{bar}-rest"), format!("{bar}-away")]
}

#[derive(Clone, Default)]
pub struct Desk {
    pub pick: Option<Tell>,
    pub close: Option<Run>,
    pub remember: Option<String>,
    pub rides: bool,
    pub keys: bool,
}

impl<N> Navbar<N> {
    pub fn desk(&self) -> Desk {
        Desk {
            pick: self.onpick.clone(),
            close: self.onclose.clone(),
            remember: self.remember.clone().map(|name| name.trim().to_string()).filter(|name| !name.is_empty()),
            rides: self.look.has("hide") && self.page.is_none(),
            keys: self.look.has("keys"),
        }
    }
}
