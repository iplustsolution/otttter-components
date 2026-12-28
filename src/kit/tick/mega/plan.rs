use std::cell::{Cell, RefCell};

const REST: u32 = 110;
const SWITCH: u32 = 40;
const FALL: u32 = 220;
const FRESH: f64 = 300.0;
const PRESSED: f64 = 500.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Standing {
    Page,
    Within,
    Apart,
}

pub fn standing(href: &str, here: &str) -> Standing {
    if !href.starts_with('/') || href.starts_with("//") || href.contains(['#', '?']) || here.is_empty() {
        return Standing::Apart;
    }
    let to = href.trim_end_matches('/');
    let at = here.split(['?', '#']).next().unwrap_or_default().trim_end_matches('/');
    match at.strip_prefix(to) {
        Some("") => Standing::Page,
        Some(rest) if !to.is_empty() && rest.starts_with('/') => Standing::Within,
        _ => Standing::Apart,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MegaMood {
    pub live: bool,
    pub open: Option<usize>,
    pub seat: usize,
    pub glide: bool,
    pub back: bool,
    pub pinned: bool,
    pub turn: u32,
    pub tabs: Vec<(usize, usize)>,
    pub here: String,
}

impl MegaMood {
    pub fn show(&mut self, at: usize, pin: bool) {
        if self.open == Some(at) {
            self.pinned |= pin;
            return;
        }
        self.glide = self.open.is_some();
        self.back = at < self.seat;
        self.pinned = pin || (self.glide && self.pinned);
        self.seat = at;
        self.open = Some(at);
    }

    pub fn shut(&mut self) {
        self.open = None;
        self.glide = false;
        self.pinned = false;
    }

    pub fn press(&mut self, at: usize) {
        if self.open == Some(at) && self.pinned {
            self.shut();
        } else {
            self.show(at, true);
        }
    }

    pub fn point(&mut self, to: Option<usize>) {
        match to {
            Some(at) => self.show(at, false),
            None => self.shut(),
        }
    }

    pub fn leave(&mut self) {
        if !self.pinned {
            self.shut();
        }
    }

    pub fn renew(&mut self) {
        self.turn = self.turn.wrapping_add(1);
    }

    pub fn tab(&self, of: usize) -> usize {
        self.tabs.iter().find(|(entry, _)| *entry == of).map_or(0, |(_, tab)| *tab)
    }

    pub fn turn_to(&mut self, of: usize, tab: usize) {
        self.tabs.retain(|(entry, _)| *entry != of);
        self.tabs.push((of, tab));
    }
}

#[derive(Debug, Default)]
pub struct MegaTravel {
    at: Cell<(f64, f64)>,
    seen: Cell<f64>,
    turn: Cell<u32>,
    want: Cell<Option<Option<usize>>>,
    veto: Cell<Option<usize>>,
    pressed: Cell<f64>,
}

impl MegaTravel {
    fn next(&self) -> u32 {
        self.turn.set(self.turn.get().wrapping_add(1));
        self.turn.get()
    }

    pub fn over(&self, to: Option<usize>, open: Option<usize>, x: f64, y: f64, now: f64) -> Option<(u32, u32)> {
        let (then_x, then_y) = self.at.replace((x, y));
        let fresh = now - self.seen.replace(now) > FRESH;
        if to.is_some() && self.veto.get() == to {
            return None;
        }
        self.veto.set(None);
        if to == open {
            self.hush();
            return None;
        }
        let first = self.want.replace(Some(to)) != Some(to);
        if open.is_none() {
            return first.then(|| (REST, self.next()));
        }
        let down = y - then_y;
        let falling = !fresh && down > 0.0 && down * 1.4 > (x - then_x).abs();
        Some((if falling { FALL } else { SWITCH }, self.next()))
    }

    pub fn hush(&self) {
        self.want.set(None);
        self.next();
    }

    pub fn away(&self) -> u32 {
        self.veto.set(None);
        self.want.set(None);
        self.next()
    }

    pub fn refuse(&self, at: Option<usize>) {
        self.hush();
        self.veto.set(at);
    }

    pub fn holds(&self, turn: u32) -> bool {
        self.turn.get() == turn
    }

    pub fn pressed(&self, now: f64) {
        self.pressed.set(now);
        self.hush();
    }

    pub fn lost(&self, now: f64) -> Option<u32> {
        (now - self.pressed.get() > PRESSED).then(|| self.next())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MegaSpot {
    pub id: String,
    pub set: usize,
    pub page: usize,
}

#[derive(Debug, Default)]
pub struct MegaRoute {
    pub top: Option<String>,
    pub mirrored: bool,
    pub shown: usize,
    pub stands: Cell<bool>,
    pub spots: RefCell<Vec<MegaSpot>>,
}

impl MegaRoute {
    pub fn add(&self, spot: MegaSpot) -> usize {
        let mut spots = self.spots.borrow_mut();
        spots.push(spot);
        spots.len() - 1
    }

    pub fn len(&self) -> usize {
        self.spots.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn seen(&self) -> Vec<(usize, MegaSpot)> {
        self.spots.borrow().iter().cloned().enumerate().filter(|(_, spot)| spot.page == 0 || spot.page == self.shown + 1).collect()
    }

    pub fn first(&self) -> Option<String> {
        self.seen().first().map(|(_, spot)| spot.id.clone())
    }

    pub fn last(&self) -> Option<String> {
        self.seen().last().map(|(_, spot)| spot.id.clone())
    }

    fn step(&self, at: usize, on: bool) -> Option<String> {
        let seen = self.seen();
        let here = seen.iter().position(|(one, _)| *one == at)?;
        let next = if on { seen.get(here + 1) } else { here.checked_sub(1).and_then(|to| seen.get(to)) };
        match next {
            Some((_, spot)) => Some(spot.id.clone()),
            None if on => self.first(),
            None => self.top.clone().or_else(|| self.last()),
        }
    }

    fn side(&self, at: usize, on: bool) -> Option<String> {
        let seen = self.seen();
        let (_, here) = seen.iter().find(|(one, _)| *one == at)?;
        let mut sets: Vec<usize> = Vec::new();
        for (_, spot) in &seen {
            if !sets.contains(&spot.set) {
                sets.push(spot.set);
            }
        }
        if sets.len() < 2 {
            return self.step(at, on);
        }
        let mine = sets.iter().position(|set| *set == here.set)?;
        let to = if on { sets.get(mine + 1)? } else { sets.get(mine.checked_sub(1)?)? };
        let place = seen.iter().filter(|(_, spot)| spot.set == here.set).position(|(one, _)| *one == at)?;
        let near: Vec<&(usize, MegaSpot)> = seen.iter().filter(|(_, spot)| spot.set == *to).collect();
        near.get(place).or_else(|| near.last()).map(|(_, spot)| spot.id.clone())
    }

    pub fn key(&self, at: usize, key: &str) -> Option<String> {
        match key {
            "ArrowDown" => self.step(at, true),
            "ArrowUp" => self.step(at, false),
            "ArrowRight" => self.side(at, !self.mirrored),
            "ArrowLeft" => self.side(at, self.mirrored),
            "Home" => self.first(),
            "End" => self.last(),
            _ => None,
        }
    }
}

pub fn neighbour(at: usize, count: usize, key: &str, mirrored: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, mirrored) {
        ("ArrowRight", false) | ("ArrowLeft", true) => Some(if at >= last { 0 } else { at + 1 }),
        ("ArrowLeft", false) | ("ArrowRight", true) => Some(if at == 0 { last } else { at - 1 }),
        ("Home", _) => Some(0),
        ("End", _) => Some(last),
        _ => None,
    }
}
