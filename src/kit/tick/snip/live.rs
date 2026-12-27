use super::{Held, Snippet, SnipWay};
use crate::kit::tick::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};

const COOL: u32 = 2000;
const GAP: char = '\u{1e}';
const PART: char = '\u{1d}';

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Copy(String),
    Wrote(String, String, bool),
    Cool(u32),
    Way(String),
    WayKey(usize),
    Fill(String),
    FillKey(String),
    Pick(String, String),
    PickKey(String, usize),
    Flag(String),
    Run,
    Next,
    Show(usize),
    Reset,
    Lift,
    Take(String),
    Share(String),
    Again,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Copy(String, String),
    Picked,
    Share(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub on: Option<String>,
    pub lost: Option<String>,
    pub bad: Option<String>,
    pub cool: u32,
    pub fills: Vec<(String, String)>,
    pub flags: Vec<(String, bool)>,
    pub ticks: Vec<String>,
    pub shown: bool,
    pub at: usize,
    pub beat: u32,
    pub still: bool,
    pub way: &'static str,
}

impl Mood {
    pub(super) fn held(&self) -> Held<'_> {
        Held { fills: &self.fills, flags: &self.flags }
    }
}

pub struct Kit {
    pub p: Snippet<()>,
    pub id: String,
}

fn put<T>(list: &mut Vec<(String, T)>, name: &str, value: T) {
    match list.iter_mut().find(|(known, _)| known == name) {
        Some((_, old)) => *old = value,
        None => list.push((name.into(), value)),
    }
}

fn step(key: &str, at: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "ArrowRight" | "ArrowDown" => if at >= last { 0 } else { at + 1 },
        "ArrowLeft" | "ArrowUp" => at.checked_sub(1).unwrap_or(last),
        "Home" => 0,
        "End" => last,
        _ => return None,
    })
}

impl Kit {
    pub fn new<N>(p: Snippet<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, kids) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("snip-{uid}"));
        (Kit { p, id }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    pub fn pace(&self) -> u32 {
        self.p.every.map_or(3, |every| every.get().round().clamp(1.0, 12.0) as u32)
    }

    pub fn text(&self, mood: &Mood, value: &str, key: &str) -> Result<String, String> {
        let way = self.p.way(value);
        let held = mood.held();
        let code = |code: &str| SnipWay { name: way.name.clone(), code: code.into(), prompt: way.prompt.clone() };
        if let Some(step) = key.strip_prefix('s').and_then(|at| at.parse::<usize>().ok()).and_then(|at| self.p.steps.as_ref()?.0.get(at)) {
            let plan = self.p.plan(&code(&step.code));
            return self.p.text(&plan, &plan.rows, &held);
        }
        let cycled = self.p.cycle.as_ref().filter(|cycle| !cycle.is_empty()).map(|cycle| cycle.0[mood.at % cycle.len()].clone());
        let plan = self.p.plan(&cycled.map_or(way.clone(), |text| code(&text)));
        match key.strip_prefix('l').and_then(|at| at.parse::<usize>().ok()).and_then(|at| Snippet::groups(&plan.rows).get(at).copied()) {
            Some((from, to)) => self.p.text(&plan, &plan.rows[from..to], &held),
            None => self.p.text(&plan, &plan.rows, &held),
        }
    }

    fn copy(&self, mind: &mut Mind, value: &str, key: &str, deeds: &mut Deeds<String>) {
        if self.p.off() {
            return;
        }
        match self.text(&mind.snip, value, key) {
            Ok(text) => {
                mind.snip.bad = None;
                deeds.ask = Some(Ask::Snip(Wish::Copy(key.into(), text)));
            }
            Err(name) => self.refuse(mind, &name, deeds),
        }
    }

    fn refuse(&self, mind: &mut Mind, name: &str, deeds: &mut Deeds<String>) {
        mind.shakes += 1;
        mind.said = String::new();
        mind.snip.bad = Some(name.into());
        deeds.focus = Some(format!("{}-in-{name}", self.id));
        deeds.tone = Some(220.0);
    }

    fn turn(&self, mind: &mut Mind, value: &str, name: &str, deeds: &mut Deeds<String>) {
        let ways = self.p.ways();
        let place = |name: &str| ways.iter().position(|way| way.name == name);
        let (from, to) = (place(value).unwrap_or(0), place(name).unwrap_or(0));
        if from == to {
            return;
        }
        mind.snip.way = if to > from { "next" } else { "prev" };
        mind.snip.on = None;
        mind.snip.lost = None;
        mind.snip.bad = None;
        deeds.value = Some(name.into());
        deeds.tone = Some(540.0);
        if let Some(tell) = self.p.onchange.clone() {
            let name = name.to_string();
            deeds.call(move || tell(name));
        }
    }

    fn fill(&self, mind: &mut Mind, name: &str, text: &str, deeds: &mut Deeds<String>) {
        put(&mut mind.snip.fills, name, text.into());
        mind.snip.on = None;
        if mind.snip.bad.as_deref() == Some(name) {
            mind.snip.bad = None;
        }
        if let Some(tell) = self.p.onfill.clone() {
            let (name, text) = (name.to_string(), text.to_string());
            deeds.call(move || tell(name, text));
        }
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Snip(deed) = act else { return deeds };
        match deed {
            Deed::Copy(key) => self.copy(mind, value, key, &mut deeds),
            Deed::Take(text) => deeds.ask = Some(Ask::Snip(Wish::Copy(String::new(), text.trim_end().into()))),
            Deed::Wrote(key, text, ok) => {
                let mood = &mut mind.snip;
                mood.cool = mood.cool.wrapping_add(1);
                deeds.later.push((COOL, Act::Snip(Deed::Cool(mood.cool))));
                if !ok {
                    mood.lost = Some(key.clone());
                    return deeds;
                }
                mood.lost = None;
                mood.on = Some(key.clone());
                if key.starts_with('s') && !mood.ticks.contains(key) {
                    mood.ticks.push(key.clone());
                }
                if self.p.output.is_some() && self.p.onrun.is_none() {
                    mood.shown = true;
                }
                mind.said = self.p.copied.clone().unwrap_or_else(|| "Copied".into());
                deeds.tone = Some(720.0);
                if let Some(tell) = self.p.oncopy.clone() {
                    let text = text.clone();
                    deeds.call(move || tell(text));
                }
            }
            Deed::Cool(mark) => {
                if *mark == mind.snip.cool {
                    mind.snip.on = None;
                    mind.snip.lost = None;
                    mind.said.clear();
                }
            }
            Deed::Way(name) => self.turn(mind, &self.p.way(value).name, name, &mut deeds),
            Deed::WayKey(at) => {
                let ways = self.p.ways();
                if let Some(to) = step(&press.key, *at, ways.len()) {
                    self.turn(mind, &self.p.way(value).name, &ways[to].name, &mut deeds);
                    deeds.focus = Some(format!("{}-tab-{to}", self.id));
                }
            }
            Deed::Fill(name) => self.fill(mind, name, &press.value, &mut deeds),
            Deed::FillKey(_) => {
                if press.key == "Enter" {
                    self.copy(mind, value, "", &mut deeds);
                }
            }
            Deed::Pick(name, one) => {
                self.fill(mind, name, one, &mut deeds);
                deeds.tone = Some(540.0);
                deeds.focus = Some(format!("{}-in-{name}", self.id));
            }
            Deed::PickKey(name, at) => {
                let count = self.p.blanks().into_iter().find(|blank| blank.name == *name).map_or(0, |blank| blank.choices.len());
                if let Some(to) = step(&press.key, *at, count) {
                    deeds.focus = Some(format!("{}-in-{name}-{to}", self.id));
                }
            }
            Deed::Flag(text) => {
                if let Some(flag) = self.p.flags().iter().find(|flag| flag.text == *text) {
                    let on = !self.p.flagged(&mind.snip.held(), flag);
                    put(&mut mind.snip.flags, text, on);
                    mind.snip.on = None;
                    deeds.tone = Some(if on { 660.0 } else { 440.0 });
                }
            }
            Deed::Run => match self.text(&mind.snip, value, "") {
                _ if self.p.off() => {}
                Ok(text) => {
                    mind.snip.bad = None;
                    mind.snip.shown = true;
                    mind.said = "Running".into();
                    deeds.tone = Some(600.0);
                    if let Some(tell) = self.p.onrun.clone() {
                        deeds.call(move || tell(text));
                    }
                }
                Err(name) => self.refuse(mind, &name, &mut deeds),
            },
            Deed::Next => {
                mind.snip.at = (mind.snip.at + 1) % self.p.cycle.as_ref().map_or(1, |cycle| cycle.len().max(1));
                mind.snip.beat = mind.snip.beat.wrapping_add(1);
            }
            Deed::Show(at) => {
                mind.snip.at = *at;
                mind.snip.still = true;
                mind.snip.on = None;
            }
            Deed::Reset => {
                mind.snip.ticks.clear();
                mind.snip.on = None;
                mind.said = "Started over".into();
            }
            Deed::Lift => deeds.ask = Some(Ask::Snip(Wish::Picked)),
            Deed::Share(url) => deeds.ask = Some(Ask::Snip(Wish::Share(url.clone()))),
            Deed::Again => {
                if let Some(retry) = self.p.onretry.clone() {
                    deeds.call(move || retry());
                }
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        super::lively(self, mind, value, slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        let named = |name: &Option<String>| name.clone().filter(|name| !name.trim().is_empty());
        named(&self.p.remember).or_else(|| named(&self.p.sync).map(|name| format!("snippet-{name}")))
    }

    fn save(&self, mind: &Mind, value: &String) -> String {
        let open: Vec<String> = self.p.blanks().into_iter().filter(|blank| !blank.secret).map(|blank| blank.name).collect();
        let fills: Vec<String> = mind.snip.fills.iter().filter(|(name, _)| open.contains(name)).map(|(name, text)| format!("{name}{GAP}{text}")).collect();
        let flags: Vec<String> = mind.snip.flags.iter().map(|(name, on)| format!("{name}{GAP}{on}")).collect();
        let line = |all: Vec<String>| all.join("\u{1f}");
        [value.clone(), line(fills), line(flags), line(mind.snip.ticks.clone())].join(&PART.to_string())
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        let mut parts = text.split(PART);
        let value = parts.next().unwrap_or_default().to_string();
        let mut list = || -> Vec<String> { parts.next().unwrap_or_default().split('\u{1f}').filter(|one| !one.is_empty()).map(String::from).collect() };
        let pairs = |all: Vec<String>| -> Vec<(String, String)> { all.iter().filter_map(|one| one.split_once(GAP)).map(|(name, text)| (name.to_string(), text.to_string())).collect() };
        let blanks = self.p.blanks();
        mind.snip.fills = pairs(list())
            .into_iter()
            .filter(|(name, text)| blanks.iter().any(|blank| blank.name == *name && !blank.secret && (blank.choices.is_empty() || blank.choices.contains(text))))
            .collect();
        mind.snip.flags = pairs(list()).into_iter().filter(|(name, _)| self.p.flags().iter().any(|flag| flag.text == *name)).map(|(name, on)| (name, on == "true")).collect();
        let steps = self.p.steps.as_ref().map_or(0, |steps| steps.0.len());
        mind.snip.ticks = list().into_iter().filter(|key| key.strip_prefix('s').and_then(|at| at.parse::<usize>().ok()).is_some_and(|at| at < steps)).collect();
        if value.is_empty() || self.p.ways().iter().any(|way| way.name == value) { value } else { String::new() }
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }
}
