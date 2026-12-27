use std::rc::Rc;

use super::measure::{told, Journey, Place};
use super::Readbar;
use crate::kit::tick::sect::{Bell, Run};
use crate::Num;

const EARLY: f64 = 0.02;
const LATE: f64 = 0.97;
const PATIENCE: f64 = 0.12;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub live: bool,
    pub share: f64,
    pub now: usize,
    pub end: bool,
    pub done: bool,
    pub typing: bool,
    pub was: Option<f64>,
    pub was_at: usize,
    pub bye: bool,
    pub way: f64,
    pub ahead: f64,
    pub sizes: Vec<Option<f64>>,
    pub place: Option<Place>,
    pub aim: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Woke(Option<String>),
    Told(f64, f64),
    Far(f64, f64),
    Size(usize, f64),
    Scrolled,
    Asked(Option<usize>),
    Step(i32),
    Resume,
    Bye,
}

impl News {
    pub fn of(name: &str, top: f64, left: f64) -> News {
        match name {
            "tell" => News::Told(top, left),
            "far" => News::Far(top, left),
            "resume" => News::Resume,
            "bye" => News::Bye,
            other => other.strip_prefix("size:").and_then(|at| at.parse().ok()).map_or(News::Scrolled, |at| News::Size(at, top)),
        }
    }
}

#[derive(Default)]
pub struct Orders {
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub keep: Option<(String, String)>,
    pub go: Option<String>,
    pub still: bool,
    pub far: Option<f64>,
}

#[derive(Clone, Default)]
pub struct Desk {
    pub remember: Option<String>,
    pub asked: Option<usize>,
    pub keys: bool,
    pub fine: bool,
    pub spoken: bool,
    boxed: bool,
    ids: Vec<String>,
    offset: f64,
    line: Option<f64>,
    percent: Option<Bell<f64>>,
    now: Option<Bell<usize>>,
    onread: Option<Bell<f64>>,
    onpart: Option<Bell<usize>>,
    onend: Option<Run>,
    ondone: Option<Run>,
}

impl Heard {
    pub fn offers(&self) -> Option<f64> {
        self.was.filter(|_| self.live)
    }

    pub fn seen(&self, spoken: bool) -> Heard {
        let share = if spoken { (self.share * 100.0 + 0.000_001).floor() / 100.0 } else { 0.0 };
        Heard { share, end: false, done: false, typing: false, way: 0.0, ahead: 0.0, sizes: Vec::new(), ..self.clone() }
    }

    fn whole(&self) -> bool {
        !self.sizes.is_empty() && self.sizes.iter().all(Option::is_some)
    }
}

impl Desk {
    fn moved(&self, next: &mut Heard, share: f64, now: usize, end: bool, orders: &mut Orders) {
        if share != next.share {
            next.share = share;
            for bell in [&self.percent, &self.onread].into_iter().flatten() {
                let bell = Rc::clone(bell);
                orders.calls.push(Box::new(move || bell((share * 1_000.0).round() / 10.0)));
            }
        }
        if now != next.now {
            next.now = now;
            for bell in [&self.now, &self.onpart].into_iter().flatten() {
                let bell = Rc::clone(bell);
                orders.calls.push(Box::new(move || bell(now)));
            }
        }
        if end && !next.end {
            if let Some(run) = self.onend.clone() {
                orders.calls.push(Box::new(move || run()));
            }
            if let Some(run) = self.ondone.clone().filter(|_| !next.done) {
                orders.calls.push(Box::new(move || run()));
            }
            next.done = true;
        }
        next.end = end;
        if next.was.is_some_and(|was| share + EARLY >= was || share > PATIENCE) {
            next.bye = true;
        }
        if let Some(name) = self.remember.clone().filter(|_| next.live && (next.was.is_none() || next.bye)) {
            orders.keep = Some((name, format!("{share:.3} {now}")));
        }
    }

    fn journey(&self, heard: &Heard, view: f64) -> Option<Journey> {
        let sizes: Vec<f64> = heard.sizes.iter().copied().collect::<Option<_>>()?;
        let (top, height) = (*sizes.first()?, *sizes.get(1)?);
        Some(Journey { top, height, view, offset: self.offset, line: self.line, heads: sizes[2..].to_vec() })
    }

    pub fn hear(&self, heard: &Heard, news: News, scroll: f64, view: f64) -> (Heard, Orders) {
        let (mut next, mut orders) = (heard.clone(), Orders::default());
        match news {
            News::Woke(kept) => {
                next.live = true;
                let kept = kept.unwrap_or_default();
                let mut words = kept.split_whitespace();
                next.was = words.next().and_then(|share| share.parse::<f64>().ok()).filter(|share| (EARLY..LATE).contains(share));
                next.was_at = words.next().and_then(|at| at.parse().ok()).unwrap_or(0);
                if self.boxed && self.ids.get(next.was_at).map_or(true, |id| id.is_empty()) {
                    next.was = None;
                }
            }
            News::Told(top, left) => {
                next.typing = left >= 5.0;
                let said = told(self.fine, top);
                self.moved(&mut next, said.share, said.now, said.end, &mut orders);
            }
            News::Far(top, left) => (next.way, next.ahead) = (top, left),
            News::Size(at, size) => {
                let count = self.ids.len() + 2;
                next.sizes.resize(count, None);
                if let Some(slot) = next.sizes.get_mut(at) {
                    *slot = Some(size);
                }
            }
            News::Scrolled => {}
            News::Asked(Some(at)) if at != next.now => {
                next.aim = Some(at);
                orders.go = self.ids.get(at).cloned();
            }
            News::Asked(_) => {}
            News::Step(by) if !next.typing => {
                let to = (next.now as i64 + i64::from(by)).clamp(0, self.ids.len().saturating_sub(1) as i64) as usize;
                next.aim = Some(to);
                orders.go = self.ids.get(to).cloned();
            }
            News::Step(_) => {}
            News::Resume => {
                if self.boxed {
                    orders.go = self.ids.get(next.was_at).cloned();
                } else if let Some(was) = next.was {
                    orders.far = Some(match self.journey(&next, view) {
                        Some(journey) => journey.scroll_for(was),
                        None => scroll + next.ahead + (was - next.share) * next.way,
                    });
                }
                next.bye = true;
            }
            News::Bye => next.bye = true,
        }
        if next.whole() {
            if let Some(place) = self.journey(&next, view).map(|journey| journey.at(scroll)) {
                let (share, now) = (place.share, place.now);
                next.place = Some(place);
                self.moved(&mut next, share, now, share >= 1.0, &mut orders);
            }
        }
        orders.go = orders.go.filter(|id| !id.is_empty());
        orders.still = self.boxed;
        (next, orders)
    }
}

impl<N> Readbar<N> {
    pub fn follow(&mut self, now: usize) {
        self.heard.get_or_insert_with(Heard::default).now = now;
    }

    pub fn desk(&mut self, uid: &str, heard: Heard) -> Rc<Desk> {
        let asked = self.heard.as_ref().map(|heard| heard.now);
        let ids: Vec<String> = self.parts.iter().flat_map(|parts| parts.0.iter().map(|part| part.id.clone())).collect();
        let fine = self.wants_share();
        self.uid = Some(uid.into());
        self.heard = Some(heard);
        Rc::new(Desk {
            remember: self.remember.clone(),
            asked: asked.filter(|_| !ids.is_empty()),
            keys: self.look.has("keys") && !ids.is_empty(),
            fine,
            spoken: self.look.has("spoken"),
            boxed: self.look.has("inside") || self.scroller.is_some(),
            ids,
            offset: self.offset.map_or(0.0, Num::get),
            line: self.line.map(Num::get),
            percent: self.percent.clone(),
            now: self.now.clone(),
            onread: self.onread.clone(),
            onpart: self.onpart.clone(),
            onend: self.onend.clone(),
            ondone: self.ondone.clone(),
        })
    }

    pub fn wants_share(&self) -> bool {
        self.percent.is_some() || self.onread.is_some() || self.remember.is_some() || self.look.has("spoken")
    }
}
