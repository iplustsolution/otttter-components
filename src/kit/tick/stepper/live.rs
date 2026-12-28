use std::rc::Rc;

use super::super::{Act, Deeds, Engine, Mind, Part, Press, Slots};
use super::{Flight, StepWord, Steps};
use crate::kit::menu::words::backward;
use crate::kit::sect::{Bell, Judge, Run};

const REST: u32 = 300;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Go(usize),
    Key(usize),
    Back,
    Next,
    Skip,
    Again,
    Rest(u32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub ahead: Option<(usize, bool)>,
    pub seen: usize,
    pub skipped: Vec<usize>,
    pub why: Option<(usize, String)>,
    pub resting: bool,
}

pub struct Kit {
    pub flight: Flight,
    pub id: String,
    pub wizard: bool,
    pub strict: bool,
    pub clickable: bool,
    pub waits: bool,
    check: Option<Judge>,
    change: Option<Bell<usize>>,
    onnext: Option<Bell<usize>>,
    onskip: Option<Bell<usize>>,
    onfinish: Option<Run>,
    remember: Option<String>,
}

pub struct Live<'a> {
    pub kit: &'a Kit,
    pub mind: &'a Mind,
}

fn ring(bell: &Option<Bell<usize>>, at: usize, deeds: &mut Deeds<usize>) {
    if let Some(bell) = bell {
        let bell = Rc::clone(bell);
        deeds.call(move || bell(at));
    }
}

impl Kit {
    pub fn new<N>(mut p: Steps<N>, uid: &str) -> (Kit, Slots<N>) {
        let id = p.look.id.get_or_insert_with(|| format!("steps-{uid}")).clone();
        let (check, change, onnext, onskip, onfinish, remember) = (p.check.take(), p.change.take(), p.onnext.take(), p.onskip.take(), p.onfinish.take(), p.remember.take());
        let (mut flight, slots) = Flight::new(p);
        flight.seek = false;
        let has = |word: &str| flight.look.has(word);
        let (wizard, linear) = (has("wizard"), has("linear"));
        let kit = Kit { wizard, strict: wizard || linear, clickable: linear || has("clickable"), waits: has("wait"), id, check, change, onnext, onskip, onfinish, remember, flight };
        (kit, slots)
    }

    fn many(&self) -> usize {
        self.flight.items.len()
    }

    fn blocked(&self, at: usize) -> Option<String> {
        let item = self.flight.items.get(at)?;
        let first = || self.flight.word(StepWord::First).to_string();
        let told = item.why.clone().filter(|_| item.ready == Some(false));
        told.or_else(|| (item.ready == Some(false)).then(first)).or_else(|| self.check.as_ref().and_then(|check| check(at)))
    }

    pub fn open(&self, to: usize, at: usize, mood: &Mood) -> bool {
        let near = to == self.flight.after(at) && !(self.wizard && self.waits);
        !self.flight.items[to].disabled && (!self.strict || to <= at.max(mood.seen) || near)
    }

    pub fn why(&self, mind: &Mind, at: usize) -> Option<String> {
        let mended = self.flight.items.get(at).is_some_and(|item| item.ready == Some(true));
        mind.steps.why.as_ref().filter(|(step, _)| *step == at && !mended).map(|(_, why)| why.clone())
    }

    fn refuse(&self, mind: &mut Mind, at: usize, why: String, deeds: &mut Deeds<usize>) {
        mind.shakes += 1;
        mind.steps.why = Some((at, why));
        deeds.tone = Some(220.0);
    }

    fn shown_body(&self, at: usize) -> bool {
        self.flight.counts.get(at).is_some_and(|count| *count > 0)
    }

    fn turn(&self, mind: &mut Mind, at: usize, to: usize, deeds: &mut Deeds<usize>) {
        let many = self.many();
        mind.steps.ahead = Some((at, to > at));
        mind.steps.why = None;
        mind.said = if to < many { format!("{}, {}", self.flight.place(to), self.flight.items[to].title) } else { self.flight.word(StepWord::All).into() };
        deeds.tone = Some(if to >= many { 780.0 } else { 560.0 });
        deeds.value = Some(to);
        ring(&self.change, to, deeds);
        if self.wizard {
            deeds.focus = Some(match (to >= many, self.shown_body(to)) {
                (true, _) => format!("{}-end", self.id),
                (_, true) => format!("{}-p{to}", self.id),
                _ => format!("{}-next", self.id),
            });
        }
        if to < many && (self.flight.look.has("scroll") || self.flight.phone.as_deref() == Some("scroll")) {
            deeds.bring = Some(format!("{}-s{to}", self.id));
        }
    }

    fn rest(&self, mind: &mut Mind, deeds: &mut Deeds<usize>) {
        let stamp = mind.renew();
        mind.steps.resting = true;
        deeds.later.push((REST, Act::Steps(Deed::Rest(stamp))));
    }

    fn onward(&self, mind: &mut Mind, at: usize, skip: bool, deeds: &mut Deeds<usize>) {
        let to = self.flight.after(at);
        mind.steps.skipped.retain(|step| *step != at);
        if skip {
            mind.steps.skipped.push(at);
        }
        mind.steps.seen = mind.steps.seen.max(to);
        self.rest(mind, deeds);
        self.turn(mind, at, to, deeds);
        if to >= self.many() {
            if let Some(finish) = &self.onfinish {
                let finish = Rc::clone(finish);
                deeds.call(move || finish());
            }
        }
    }

    fn act_on(&self, mind: &mut Mind, value: usize, deed: &Deed, press: &Press, deeds: &mut Deeds<usize>) {
        let (many, at) = (self.many(), value.min(self.many()));
        if self.flight.busy && !matches!(deed, Deed::Rest(_) | Deed::Key(_)) {
            return;
        }
        match deed {
            Deed::Go(to) if *to < many && *to != at => {
                let (to, forward) = (*to, *to > at);
                let blocked = if forward { self.blocked(at) } else { None };
                if self.flight.items[to].disabled {
                    self.refuse(mind, at, self.flight.word(StepWord::Closed).into(), deeds);
                } else if let Some(why) = blocked {
                    self.refuse(mind, at, why, deeds);
                } else if !self.open(to, at, &mind.steps) {
                    self.refuse(mind, at, self.flight.word(StepWord::First).into(), deeds);
                } else {
                    if self.strict {
                        mind.steps.seen = mind.steps.seen.max(at).max(to);
                    }
                    if forward {
                        mind.steps.skipped.retain(|step| *step != at);
                    }
                    self.turn(mind, at, to, deeds);
                }
            }
            Deed::Key(from) => {
                let back = backward(self.flight.lang.as_deref());
                let to = match (press.key.as_str(), back) {
                    ("ArrowRight", false) | ("ArrowLeft", true) => (from + 1..many).find(|to| self.flight.items[*to].href.is_none()),
                    ("ArrowLeft", false) | ("ArrowRight", true) => (0..(*from).min(many)).rev().find(|to| self.flight.items[*to].href.is_none()),
                    _ => None,
                };
                deeds.focus = to.map(|to| format!("{}-h{to}", self.id));
            }
            Deed::Back => {
                if let Some(to) = self.flight.before(at) {
                    mind.steps.seen = mind.steps.seen.max(at);
                    self.turn(mind, at, to, deeds);
                }
            }
            Deed::Skip if at < many && self.flight.items[at].optional && !mind.steps.resting => {
                ring(&self.onskip, at, deeds);
                self.onward(mind, at, true, deeds);
            }
            Deed::Next if at < many && !mind.steps.resting => {
                if let Some(why) = self.blocked(at) {
                    return self.refuse(mind, at, why, deeds);
                }
                ring(&self.onnext, at, deeds);
                if self.waits {
                    mind.steps.ahead = Some((at, true));
                    mind.steps.why = None;
                    self.rest(mind, deeds);
                } else {
                    self.onward(mind, at, false, deeds);
                }
            }
            Deed::Again => {
                let first = if self.flight.items.first().is_some_and(|item| item.disabled) { self.flight.after(0) } else { 0 };
                self.turn(mind, at, first, deeds);
                mind.steps = Mood { ahead: Some((at, false)), ..Mood::default() };
            }
            Deed::Rest(stamp) if *stamp == mind.stamp => mind.steps.resting = false,
            _ => {}
        }
    }
}

impl Engine for Kit {
    type Value = usize;

    fn act(&self, mind: &mut Mind, value: &usize, act: &Act, press: &Press) -> Deeds<usize> {
        let mut deeds = Deeds::default();
        if let Act::Steps(deed) = act {
            self.act_on(mind, *value, deed, press, &mut deeds);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &usize, slots: Slots<N>) -> Part<N> {
        self.flight.draw(*value, Some(Live { kit: self, mind }), slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &usize) -> String {
        let skipped: Vec<String> = mind.steps.skipped.iter().map(ToString::to_string).collect();
        format!("{}|{}|{}", value.min(&self.many()), mind.steps.seen, skipped.join(","))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> usize {
        let many = self.many();
        let mut parts = text.split('|');
        let mut number = || parts.next().and_then(|part| part.parse::<usize>().ok()).map(|at| at.min(many));
        let (at, seen) = (number(), number());
        let Some(at) = at else {
            return self.flight.first;
        };
        mind.steps.seen = seen.unwrap_or(0);
        mind.steps.skipped = parts.next().unwrap_or_default().split(',').filter_map(|step| step.parse().ok()).filter(|step| *step < many).collect();
        at
    }

    fn feels(&self) -> (bool, bool) {
        (self.flight.look.has("haptic"), self.flight.look.has("sound"))
    }
}
