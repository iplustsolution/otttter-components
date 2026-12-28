use std::rc::Rc;

use super::Kit;
use crate::kit::link::encode;

const FAR: f64 = 48.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Press(usize),
    Close(usize),
    Key(usize),
    Add,
    Next,
    Digit,
    Down,
    Up,
    Lost,
    Recall(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub at: Option<usize>,
    pub shut: Vec<String>,
    pub back: bool,
    pub still: bool,
    pub from: Option<(f64, f64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Tap {
    pub command: bool,
    pub alt: bool,
    pub repeat: bool,
    pub mouse: bool,
    pub key: String,
    pub code: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Default)]
pub struct Deeds {
    pub at: Option<(usize, String)>,
    pub keep: Option<String>,
    pub click: Option<String>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub tone: Option<f64>,
}

pub fn placed(search: &str, hash: &str, name: &str, id: &str) -> String {
    let name = encode(name);
    let mut pairs: Vec<String> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty() && pair.split('=').next() != Some(name.as_str()))
        .map(Into::into)
        .collect();
    pairs.push(format!("{name}={}", encode(id)));
    format!("?{}{hash}", pairs.join("&"))
}

impl Kit {
    fn usable(&self, mood: &Mood, at: usize) -> bool {
        self.items.get(at).is_some_and(|item| !item.silent() && item.href.is_none() && !mood.shut.contains(&item.id))
    }

    fn around(&self, mood: &Mood, at: usize) -> Option<usize> {
        (at..self.items.len()).chain((0..at.min(self.items.len())).rev()).find(|at| self.usable(mood, *at))
    }

    pub fn open(&self, mood: &Mood, now: Option<usize>) -> Option<usize> {
        if self.tied {
            return now.filter(|at| self.items.get(*at).is_some_and(|item| !mood.shut.contains(&item.id)));
        }
        let at = mood.at.or_else(|| self.items.iter().position(|item| item.active && item.href.is_none())).unwrap_or(self.value);
        self.around(mood, at)
    }

    fn beside(&self, mood: &Mood, at: usize, ahead: bool, round: bool) -> Option<usize> {
        let count = self.items.len();
        (1..count)
            .filter(|step| round || if ahead { at + step < count } else { *step <= at })
            .map(|step| if ahead { (at + step) % count } else { (at + count - step) % count })
            .find(|at| self.usable(mood, *at))
    }

    pub fn act(&self, mood: &mut Mood, now: Option<usize>, deed: &Deed, tap: &Tap) -> Deeds {
        let mut out = Deeds::default();
        let open = self.open(mood, now);
        match deed {
            Deed::Press(at) => self.press(mood, open, *at, tap, &mut out),
            Deed::Close(at) => self.close(mood, open, *at, &mut out),
            Deed::Key(at) => match tap.key.as_str() {
                "Delete" if self.closes() => self.close(mood, open, *at, &mut out),
                "Home" => out.click = (0..self.items.len()).find(|at| self.usable(mood, *at)).map(|at| self.input_id(at)),
                "End" => out.click = (0..self.items.len()).rev().find(|at| self.usable(mood, *at)).map(|at| self.input_id(at)),
                _ => {}
            },
            Deed::Add => {
                if let Some(add) = self.onadd.clone() {
                    out.calls.push(Box::new(move || add()));
                    out.tone = Some(760.0);
                }
            }
            Deed::Next => {
                if let Some(at) = open.and_then(|open| self.beside(mood, open, true, true)).filter(|_| !mood.still) {
                    self.choose(mood, open, at, &mut out);
                }
            }
            Deed::Digit => {
                let digit = tap.code.strip_prefix("Digit").and_then(|digit| digit.parse::<usize>().ok()).filter(|_| tap.alt && !tap.command && !tap.repeat);
                if let Some(at) = digit.and_then(|digit| digit.checked_sub(1)).filter(|at| self.usable(mood, *at)) {
                    out.click = Some(self.input_id(at));
                }
            }
            Deed::Down => mood.from = (!tap.mouse).then_some((tap.x, tap.y)),
            Deed::Lost => mood.from = None,
            Deed::Up => {
                let Some((x, y)) = mood.from.take() else { return out };
                let (far, off) = (tap.x - x, (tap.y - y).abs());
                if far.abs() < FAR || off > far.abs() * 0.6 {
                    return out;
                }
                let ahead = (far < 0.0) != self.mirrored();
                if let Some(at) = open.and_then(|open| self.beside(mood, open, ahead, false)) {
                    mood.still = true;
                    self.choose(mood, open, at, &mut out);
                    self.told(at, &mut out);
                }
            }
            Deed::Recall(id) => {
                if let Some(at) = self.items.iter().position(|item| item.id == *id).filter(|at| self.usable(mood, *at) && Some(*at) != open) {
                    self.choose(mood, open, at, &mut out);
                    out.keep = None;
                    out.tone = None;
                }
            }
        }
        out
    }

    fn choose(&self, mood: &mut Mood, open: Option<usize>, at: usize, out: &mut Deeds) {
        let id = self.items[at].id.clone();
        mood.back = open.is_some_and(|open| at < open);
        if self.tied {
            out.at = Some((at, id.clone()));
        } else {
            mood.at = Some(at);
        }
        out.keep = Some(id);
    }

    fn told(&self, at: usize, out: &mut Deeds) {
        let item = &self.items[at];
        out.tone = Some(520.0 + 40.0 * at.min(8) as f64);
        if let Some(run) = item.run.clone() {
            out.calls.push(Box::new(move || run()));
        }
        if let Some(tell) = self.onpick.as_ref().map(Rc::clone) {
            let id = item.id.clone();
            out.calls.push(Box::new(move || tell(id)));
        }
    }

    fn press(&self, mood: &mut Mood, open: Option<usize>, at: usize, tap: &Tap, out: &mut Deeds) {
        let Some(item) = self.items.get(at).filter(|item| !item.silent()) else { return };
        if item.href.is_none() {
            mood.still = true;
            self.choose(mood, open, at, out);
        } else if tap.command {
            return;
        } else if self.tied {
            out.at = Some((at, item.id.clone()));
        }
        self.told(at, out);
    }

    fn close(&self, mood: &mut Mood, open: Option<usize>, at: usize, out: &mut Deeds) {
        let Some(item) = self.items.get(at).filter(|item| !mood.shut.contains(&item.id)) else { return };
        let mut after = mood.clone();
        after.shut.push(item.id.clone());
        let next = open.and_then(|open| if open == at { self.around(&after, at) } else { Some(open) });
        let leaves = self.onclose.is_some();
        let place = |next: usize| if leaves && next > at { next - 1 } else { next };
        if let Some(next) = next {
            let id = self.items[next].id.clone();
            if self.tied {
                if open == Some(at) || place(next) != next {
                    out.at = Some((place(next), id.clone()));
                }
            } else {
                mood.at = Some(place(next));
            }
            if open == Some(at) {
                out.keep = Some(id);
            }
            if !leaves {
                out.click = (open == Some(at)).then(|| self.input_id(next));
            }
        }
        out.tone = Some(380.0);
        match self.onclose.as_ref().map(Rc::clone) {
            Some(tell) => {
                let id = item.id.clone();
                out.calls.push(Box::new(move || tell(id)));
            }
            None => mood.shut = after.shut,
        }
    }
}
