use super::figure::{coin, read, round, Format, Kind};
use super::{finite, Deed, Stat};
use crate::kit::tick::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use crate::{Num, Nums};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mine {
    pub at: Option<usize>,
    pub unit: usize,
    pub pinned: bool,
    pub copied: u32,
    pub stamp: u32,
    pub draft: Option<String>,
    pub goal: Option<f64>,
    pub said: String,
}

#[derive(Clone, Debug, Default)]
pub struct Live {
    pub uid: String,
    pub at: Option<usize>,
    pub period: usize,
    pub unit: usize,
    pub pinned: bool,
    pub copied: bool,
    pub draft: Option<String>,
    pub said: String,
    pub parts: usize,
}

pub struct Kit {
    p: Stat<()>,
    uid: String,
    held: Vec<bool>,
}

pub fn parts<'a>(all: impl Iterator<Item = &'a Nums>) -> usize {
    match all.map(Nums::len).max().unwrap_or(0) {
        0..=61 => 60,
        62..=121 => 120,
        _ => 0,
    }
}

impl<N> Stat<N> {
    pub fn name(&self) -> String {
        self.label.clone().unwrap_or_default()
    }

    pub fn start(&self) -> String {
        let named = self.period.clone().filter(|name| self.periods.as_ref().is_some_and(|all| all.0.iter().any(|period| period.name() == *name)));
        named.or_else(|| self.periods.as_ref().and_then(|all| all.0.first()).map(|period| period.name())).unwrap_or_default()
    }

    pub fn steady(&mut self) {
        let format = self.style();
        if self.decimals.is_some() || !matches!(format.kind, Kind::Number | Kind::Percent) {
            return;
        }
        let needs = |places: usize| self.points().is_some_and(|values| values.iter().any(|value| value.is_finite() && round(*value, places) != round(*value, 2)));
        let most = format.coin.map_or(2, |(_, cents)| cents);
        let places = if needs(1) { 2 } else { usize::from(needs(0)) };
        if places > 0 && most > 0 {
            self.decimals = Some(Num(if self.currency.is_some() { most } else { places } as f64));
        }
    }

    pub fn spanned(&mut self) {
        let Some(last) = self.points().and_then(|values| values.len().checked_sub(1)) else { return };
        if self.hint.is_none() && self.previous.is_none() {
            self.hint = self.labels.as_ref().and_then(|labels| Some(format!("{} \u{2013} {}", labels.get(0)?, labels.get(last)?)));
        }
    }

    pub fn scrubbed(&mut self, at: Option<usize>) {
        let Some(values) = self.points().cloned() else { return };
        let first = values.iter().copied().find(|value| value.is_finite());
        if self.look.has("scrub") && self.from.is_none() && self.delta.is_none() && self.change.is_none() {
            self.from = first.map(Num);
        }
        let Some(value) = at.and_then(|at| values.0.get(at)) else { return };
        self.number = Some(Num(*value));
        self.value = None;
        self.change = None;
        self.delta = None;
        self.from = first.map(Num);
        if let Some(label) = at.and_then(|at| self.labels.as_ref().and_then(|labels| labels.get(at)).map(str::to_string)) {
            self.hint = Some(label);
            self.previous = None;
        }
    }
}

impl Kit {
    pub fn new<N>(mut p: Stat<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let slots = p.slots();
        let held = slots.iter().map(Option::is_some).collect();
        (Kit { p: p.copy(), uid: uid.into(), held }, Slots { kids, reveal: None, panels: slots.into_iter().flatten().collect() })
    }

    fn chosen(&self, value: &str) -> usize {
        self.p.periods.as_ref().and_then(|all| all.0.iter().position(|period| period.name() == value)).unwrap_or(0)
    }

    pub fn worn(&self, mine: &Mine, value: &str) -> Stat<()> {
        let mut now: Stat<()> = self.p.copy();
        let label = now.label.clone();
        if let Some(period) = self.p.periods.as_ref().and_then(|all| all.0.get(self.chosen(value))) {
            now.wear(period.stat());
            now.label = label;
        }
        if let Some(goal) = mine.goal {
            now.goal = Some(Num(goal));
        }
        if now.look.has("scrub") {
            now.spanned();
            now.steady();
        }
        now.scrubbed(mine.at);
        if let Some(unit) = now.units.as_ref().and_then(|units| units.0.get(mine.unit)).cloned() {
            if coin(&unit.name).is_some() {
                now.currency = Some(unit.name.clone());
            } else {
                now.unit = Some(unit.name.clone());
            }
            now.scaled(unit.value());
        }
        now
    }

    fn save_goal(&self, mind: &mut Mind, deeds: &mut Deeds<String>) {
        let Some(draft) = mind.stat.draft.clone() else { return };
        match read(&draft).filter(|goal| *goal > 0.0) {
            Some(goal) => {
                mind.stat.goal = Some(goal);
                mind.stat.draft = None;
                mind.stat.said = "Goal saved".into();
                deeds.focus = Some(format!("{}-edit", self.uid));
                if let Some(tell) = self.p.ongoal.clone() {
                    deeds.call(move || tell(goal));
                }
            }
            None => mind.stat.said = "Type a number above zero".into(),
        }
    }

    fn slide(&self, mind: &mut Mind, value: &str, at: usize) {
        let count = self.worn(&Mine::default(), value).points().map_or(0, Nums::len);
        mind.stat.at = (count > 0).then(|| at.min(count - 1));
    }
}

impl Stat<()> {
    fn scaled(&mut self, by: f64) {
        if by == 1.0 {
            return;
        }
        for number in [&mut self.number, &mut self.from, &mut self.delta, &mut self.progress, &mut self.goal, &mut self.quota, &mut self.limit, &mut self.target, &mut self.good, &mut self.warn, &mut self.gauge, &mut self.min, &mut self.max, &mut self.bullet] {
            *number = number.map(|number| Num(number.get() * by));
        }
        for values in [&mut self.line, &mut self.area, &mut self.bars, &mut self.steps, &mut self.dots, &mut self.compare, &mut self.band, &mut self.zones].into_iter().flatten() {
            values.0.iter_mut().for_each(|value| *value *= by);
        }
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Stat(deed) = act else { return deeds };
        let names = || self.p.periods.as_ref().map(|all| all.0.iter().map(|period| period.name()).collect::<Vec<_>>()).unwrap_or_default();
        match deed {
            Deed::At(at) => self.slide(mind, value, *at),
            Deed::Slide => {
                if let Some(at) = press.value.trim().parse::<f64>().ok().filter(|at| *at >= 0.0) {
                    self.slide(mind, value, at.round() as usize);
                }
            }
            Deed::SlideKey if press.key == "Escape" => mind.stat.at = None,
            Deed::Leave => mind.stat.at = None,
            Deed::Period(at) => {
                mind.stat.at = None;
                if let Some(name) = names().get(*at).filter(|name| *name != value).cloned() {
                    let now = self.worn(&Mine { at: None, ..mind.stat.clone() }, &name);
                    if let Some(number) = now.main_number() {
                        mind.stat.said = format!("{name}: {}", now.style().full(number));
                    }
                    if let Some(tell) = self.p.onperiod.clone() {
                        let name = name.clone();
                        deeds.call(move || tell(name));
                    }
                    deeds.value = Some(name);
                }
            }
            Deed::Unit => {
                let units = self.p.units.as_ref().map_or(1, |units| units.0.len()).max(1);
                mind.stat.unit = (mind.stat.unit + 1) % units;
                mind.stat.draft = None;
                mind.stat.said = self.p.units.as_ref().and_then(|units| units.0.get(mind.stat.unit)).map(|unit| format!("Now in {}", unit.name)).unwrap_or_default();
            }
            Deed::Pin => {
                mind.stat.pinned = !mind.stat.pinned;
                let on = mind.stat.pinned;
                mind.stat.said = if on { "Pinned".into() } else { "Not pinned".into() };
                if let Some(tell) = self.p.onpin.clone() {
                    deeds.call(move || tell(on));
                }
            }
            Deed::Copy => {
                let now = self.worn(&mind.stat, value);
                let text = now.value.clone().or_else(|| now.main_number().map(|number| now.style().write(number))).unwrap_or_default();
                mind.stat.stamp = mind.stat.stamp.wrapping_add(1).max(1);
                mind.stat.copied = mind.stat.stamp;
                mind.stat.said = format!("Copied {text}");
                deeds.later.push((1600, Act::Stat(Deed::Copied(mind.stat.stamp))));
                deeds.ask = Some(Ask::Copy(text));
            }
            Deed::Copied(stamp) if *stamp == mind.stat.stamp => mind.stat.copied = 0,
            Deed::Goal => {
                let goal = mind.stat.goal.or(finite(self.p.goal)).unwrap_or(0.0);
                mind.stat.draft = Some(Format { kind: Kind::Plain, ..Format::default() }.write(goal));
                deeds.focus = Some(format!("{}-goal", self.uid));
            }
            Deed::GoalType => mind.stat.draft = Some(press.value.clone()),
            Deed::GoalKey if press.key == "Enter" => self.save_goal(mind, &mut deeds),
            Deed::GoalKey if press.key == "Escape" => {
                mind.stat.draft = None;
                deeds.focus = Some(format!("{}-edit", self.uid));
            }
            Deed::GoalKeep => self.save_goal(mind, &mut deeds),
            Deed::Refresh | Deed::Retry | Deed::Pick => {
                let (calls, act) = (self.p.calls(), act.clone());
                deeds.call(move || calls.run(&act));
            }
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let mine = &mind.stat;
        let mut now: Stat<N> = self.worn(mine, value).copy();
        now.kids = slots.kids;
        let mut given = slots.panels.into_iter();
        now.fill(self.held.iter().map(|on| if *on { given.next() } else { None }).collect::<Vec<_>>().into_iter());
        let all = self.p.periods.iter().flat_map(|all| all.0.iter().filter_map(|period| period.stat().points())).chain(self.p.points());
        let live = Live {
            uid: self.uid.clone(),
            at: mine.at,
            period: self.chosen(value),
            unit: mine.unit,
            pinned: mine.pinned,
            copied: mine.copied > 0,
            draft: mine.draft.clone(),
            said: mine.said.clone(),
            parts: parts(all),
        };
        now.draw(Some(&live))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone()
    }

    fn save(&self, mind: &Mind, value: &String) -> String {
        let mine = &mind.stat;
        format!("{value}\u{1f}{}\u{1f}{}\u{1f}{}", mine.unit, u8::from(mine.pinned), mine.goal.map_or(String::new(), |goal| goal.to_string()))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        let mut parts = text.split('\u{1f}');
        let name = parts.next().unwrap_or_default().to_string();
        let known = self.p.periods.as_ref().is_some_and(|all| all.0.iter().any(|period| period.name() == name));
        let units = self.p.units.as_ref().map_or(0, |units| units.0.len());
        mind.stat.unit = parts.next().and_then(|unit| unit.parse().ok()).filter(|unit| *unit < units).unwrap_or(0);
        mind.stat.pinned = parts.next() == Some("1") && self.p.look.has("pin");
        mind.stat.goal = parts.next().and_then(|goal| goal.parse().ok()).filter(|_| self.p.look.has("goal_edit"));
        if known { name } else { self.p.start() }
    }

    fn feels(&self) -> (bool, bool) {
        (false, false)
    }
}
