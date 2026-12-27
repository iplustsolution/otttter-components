use super::item::{mail, number, on, FactTerm, Sense};
use super::{view, Extra, Facts, Packed};
use crate::kit::picker::Date;
use crate::kit::short_hash;
use crate::kit::tick::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::when::{read, tongue, walk};

const REGRET: u32 = 6000;
const COOL: u32 = 1600;
const SHUT: u32 = 60;

pub type FactEdits = Vec<(String, String)>;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Copy(String, String),
    Cool(u32),
    Reload,
    Ask(String, String),
    Open(String),
    Type(String),
    Key(String),
    Leave(String),
    Set(String, String),
    Flip(String),
    Tag(String, String),
    Seek,
    SeekKey(String),
    Ready,
    Step(String, usize),
    Month(i32),
    DayKey(String, Date),
    Peek(String),
    Undo(String),
    Again(String),
    Revert(String),
    Calm(u32),
    Edit,
    Save,
    Cancel,
    Find,
    FindKey,
    Clear,
    Filled,
    Pin(String),
    Grab(String),
    Over(String),
    Drop,
    Shift(String),
    Move(String, bool),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub open: Option<(String, String)>,
    pub was: Vec<(String, String, Option<u32>)>,
    pub bad: Option<(String, String)>,
    pub fresh: Option<String>,
    pub undo: Option<(String, String)>,
    pub hushed: Option<String>,
    pub mark: u32,
    pub cool: u32,
    pub copied: Option<String>,
    pub all: Option<FactEdits>,
    pub find: String,
    pub seek: String,
    pub hot: Option<usize>,
    pub shut: bool,
    pub filled: bool,
    pub pins: Vec<String>,
    pub order: Vec<String>,
    pub grab: Option<String>,
    pub month: Option<i32>,
    pub way: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Line,
    Area,
    Choice,
    Tags,
    Switch,
    Stars,
    Day,
}

pub struct Kit {
    pub p: Facts<()>,
    pub rows: Vec<(String, FactTerm)>,
    pub id: String,
    packed: Packed,
}

pub(super) struct Live<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub said: &'a str,
    pub value: &'a FactEdits,
}

pub fn how(term: &FactTerm) -> Option<How> {
    if ["fixed", "total"].into_iter().any(|word| term.has(word)) || term.slot.is_some() || !term.inside.is_empty() || (term.cells.len() > 1 && term.sense != Sense::Tags) {
        return None;
    }
    Some(match term.sense {
        Sense::Toggle => How::Switch,
        Sense::Tags => How::Tags,
        _ if !term.choices.is_empty() => How::Choice,
        Sense::Rating => How::Stars,
        Sense::Date => How::Day,
        Sense::Place => How::Area,
        _ if term.has("long") => How::Area,
        _ => How::Line,
    })
}

pub(super) fn keyed(terms: Vec<FactTerm>) -> Vec<(String, FactTerm)> {
    let mut out: Vec<(String, FactTerm)> = Vec::with_capacity(terms.len());
    for term in terms {
        let base = term.id.clone().unwrap_or_else(|| term.name.clone());
        let same = out.iter().filter(|(_, known)| known.id.as_deref().unwrap_or(&known.name) == base).count();
        out.push((if same == 0 { base } else { format!("{base} {}", same + 1) }, term));
    }
    out
}

fn get<'a>(list: &'a FactEdits, key: &str) -> Option<&'a str> {
    list.iter().find(|(known, _)| known == key).map(|(_, text)| text.as_str())
}

fn put(list: &mut FactEdits, key: &str, text: String) {
    match list.iter_mut().find(|(known, _)| known == key) {
        Some((_, old)) => *old = text,
        None => list.push((key.into(), text)),
    }
}

fn tidy(value: f64) -> String {
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Kit {
    pub fn new<N>(p: Facts<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, extra) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("facts-{uid}"));
        let rows = keyed(p.terms());
        let (packed, slots) = Packed::pack(extra);
        (Kit { p, rows, id, packed }, slots)
    }

    pub fn term(&self, key: &str) -> Option<&FactTerm> {
        self.rows.iter().find(|(known, _)| known == key).map(|(_, term)| term)
    }

    pub fn spot(&self, key: &str) -> String {
        format!("{}-{}", self.id, short_hash(key))
    }

    pub fn edits(&self) -> bool {
        self.p.has("edit") || self.p.onedit.is_some() || self.forms()
    }

    pub fn forms(&self) -> bool {
        self.p.has("form") || self.p.onsave.is_some()
    }

    pub fn how(&self, mood: &Mood, key: &str) -> Option<How> {
        if !self.edits() || (self.forms() && mood.all.is_none()) || self.p.wait() {
            return None;
        }
        self.term(key).and_then(how)
    }

    pub fn stored(&self, mood: &Mood, value: &FactEdits, key: &str) -> String {
        let (given, turn) = self.given(key);
        let kept = mood.was.iter().find(|(known, ..)| known == key).map_or(true, |(_, was, seen)| *was == given && seen.map_or(true, |seen| seen == turn));
        match get(value, key) {
            Some(new) if kept => new.into(),
            _ => given,
        }
    }

    fn given(&self, key: &str) -> (String, u32) {
        self.term(key).map(|term| (term.text(), term.turn)).unwrap_or_default()
    }

    fn stamp(&self, mood: &mut Mood, key: &str) {
        let (given, turn) = self.given(key);
        mood.was.retain(|(known, ..)| known != key);
        mood.was.push((key.into(), given, Some(turn)));
    }

    fn over(&self, mood: &Mood, key: &str) -> bool {
        self.term(key).is_some_and(|term| mood.was.iter().any(|(known, _, seen)| known == key && seen.is_some_and(|seen| seen != term.turn)))
    }

    fn hunt(&self, deeds: &mut Deeds<FactEdits>, words: &str) {
        if let Some(hunt) = self.p.hunt.clone() {
            let words = words.to_string();
            deeds.call(move || hunt(words));
        }
    }

    pub fn novel(&self, mood: &Mood, offers: &[String], key: &str) -> Option<String> {
        let typed = mood.seek.trim();
        let tags = self.term(key).is_some_and(|term| term.sense == Sense::Tags);
        (tags && !typed.is_empty() && !offers.iter().any(|one| one.to_lowercase() == typed.to_lowercase())).then(|| typed.replace(',', " "))
    }

    pub fn hot(&self, mood: &Mood, value: &FactEdits, offers: &[String], key: &str) -> Option<usize> {
        let last = (offers.len() + usize::from(self.novel(mood, offers, key).is_some())).checked_sub(1)?;
        if let Some(at) = mood.hot {
            return Some(at.min(last));
        }
        if !mood.seek.trim().is_empty() {
            return Some(0);
        }
        self.term(key).filter(|term| term.sense != Sense::Tags)?;
        let shown = self.shown(mood, value, key);
        Some(offers.iter().position(|one| *one == shown).unwrap_or(0))
    }

    fn set(&self, mind: &mut Mind, value: &FactEdits, key: &str, new: &str, deeds: &mut Deeds<FactEdits>) {
        mind.facts.seek.clear();
        mind.facts.hot = None;
        mind.facts.open = None;
        match self.judge(key, new) {
            Ok(clean) => self.write(mind, value, key, clean, deeds),
            Err(why) => mind.facts.bad = Some((key.into(), why)),
        }
    }

    pub fn shown(&self, mood: &Mood, value: &FactEdits, key: &str) -> String {
        match mood.all.as_ref().and_then(|all| get(all, key)) {
            Some(draft) => draft.into(),
            None => self.stored(mood, value, key),
        }
    }

    pub fn failure(&self, mood: &Mood, key: &str) -> Option<String> {
        let told = get(&self.p.failed.as_ref()?.0, key)?;
        (mood.hushed.as_deref() != Some(key)).then(|| if told.trim().is_empty() { "Could not save".into() } else { told.into() })
    }

    pub fn saving(&self, key: &str) -> bool {
        self.p.saving.iter().flat_map(|all| all.iter()).any(|one| one == key)
    }

    fn today(&self) -> Option<Date> {
        self.p.today.as_deref().and_then(Date::parse)
    }

    pub fn judge(&self, key: &str, text: &str) -> Result<String, String> {
        let Some(term) = self.term(key) else { return Ok(text.into()) };
        let text = text.trim();
        let name = &term.name;
        if text.is_empty() {
            return if term.has("required") { Err(format!("{name} is needed")) } else { Ok(String::new()) };
        }
        let clean = match term.sense {
            Sense::Number | Sense::Money | Sense::Percent | Sense::Meter | Sense::Rating => {
                let value = number(text).ok_or_else(|| format!("{name} must be a number"))?;
                match (term.min, term.max) {
                    (Some(min), Some(max)) if value < min || value > max => return Err(format!("From {} to {}", tidy(min), tidy(max))),
                    (Some(min), _) if value < min => return Err(format!("At least {}", tidy(min))),
                    (_, Some(max)) if value > max => return Err(format!("At most {}", tidy(max))),
                    _ => tidy(value),
                }
            }
            Sense::Date => match Date::parse(text).or_else(|| read(text, self.today(), tongue(self.p.lang.as_deref()))) {
                Some(date) => date.to_string(),
                None => return Err("Not a date yet. Try 4 Dec 2026".into()),
            },
            Sense::Email if !mail(text) => return Err("That is not an email address".into()),
            Sense::Phone if text.chars().filter(char::is_ascii_digit).count() < 5 => return Err("That is not a phone number".into()),
            _ => text.to_string(),
        };
        match self.p.check.as_ref().and_then(|check| check(key, &clean)) {
            Some(why) => Err(why),
            None => Ok(clean),
        }
    }

    fn write(&self, mind: &mut Mind, value: &FactEdits, key: &str, new: String, deeds: &mut Deeds<FactEdits>) {
        let mood = &mut mind.facts;
        mood.bad = None;
        if let Some(all) = &mut mood.all {
            put(all, key, new);
            return;
        }
        let old = self.stored(mood, value, key);
        if old == new {
            return;
        }
        let name = self.term(key).map(|term| term.name.clone()).unwrap_or_default();
        let mut next = value.clone();
        put(&mut next, key, new.clone());
        self.stamp(mood, key);
        mood.fresh = Some(key.into());
        mood.hushed = None;
        mood.mark = mood.mark.wrapping_add(1);
        if self.p.has("undo") {
            mood.undo = Some((key.into(), old));
            deeds.later.push((REGRET, Act::Facts(Deed::Calm(mood.mark))));
        }
        mind.said = if self.p.onedit.is_some() { String::new() } else { format!("{name} changed") };
        deeds.value = Some(next);
        deeds.tone = Some(660.0);
        if let Some(tell) = self.p.onedit.clone() {
            let key = key.to_string();
            deeds.call(move || tell(key, new));
        }
    }

    fn commit(&self, mind: &mut Mind, value: &FactEdits, deeds: &mut Deeds<FactEdits>) -> bool {
        let Some((key, text)) = mind.facts.open.clone() else { return true };
        match self.judge(&key, &text) {
            Ok(clean) => {
                mind.facts.open = None;
                self.write(mind, value, &key, clean, deeds);
                true
            }
            Err(why) => {
                mind.facts.bad = Some((key, why));
                mind.shakes += 1;
                false
            }
        }
    }

    fn open(&self, mind: &mut Mind, value: &FactEdits, key: &str, deeds: &mut Deeds<FactEdits>) {
        let spot = self.spot(key);
        if self.how(&mind.facts, key).is_some_and(|how| matches!(how, How::Line | How::Area | How::Day)) {
            if mind.facts.all.is_none() {
                let shown = self.shown(&mind.facts, value, key);
                let term = self.term(key);
                let start = match term.map(|term| term.sense) {
                    Some(Sense::Date) => term.map(|term| self.p.eye().written(term, &shown)).unwrap_or_default(),
                    _ => shown,
                };
                mind.facts.open = Some((key.into(), start));
                mind.facts.bad = None;
            }
            deeds.focus = Some(format!("{spot}-in"));
            deeds.ask = Some(Ask::Select(format!("{spot}-in")));
        } else {
            deeds.focus = Some(spot);
        }
    }

    pub fn order(&self, mood: &Mood) -> Vec<usize> {
        let mut all: Vec<usize> = (0..self.rows.len()).collect();
        let place = |list: &[String], at: usize| list.iter().position(|key| *key == self.rows[at].0).unwrap_or(usize::MAX);
        if !mood.order.is_empty() {
            all.sort_by_key(|at| place(&mood.order, *at));
        }
        if !mood.pins.is_empty() {
            all.sort_by_key(|at| place(&mood.pins, *at));
        }
        all
    }

    fn names(&self, mood: &Mood) -> Vec<String> {
        self.order(mood).into_iter().map(|at| self.rows[at].0.clone()).collect()
    }

    fn next(&self, mood: &Mood, key: &str, back: bool) -> Option<String> {
        let mut names: Vec<String> = self.names(mood).into_iter().filter(|name| self.how(mood, name).is_some()).collect();
        if back {
            names.reverse();
        }
        let at = names.iter().position(|name| name == key)?;
        names.get(at + 1).cloned()
    }

    fn shift(&self, mind: &mut Mind, key: &str, to: usize) {
        let mut names = self.names(&mind.facts);
        let Some(from) = names.iter().position(|name| name == key) else { return };
        let to = to.min(names.len().saturating_sub(1));
        if from != to {
            let one = names.remove(from);
            names.insert(to, one);
            mind.said = format!("{key} moved to {} of {}", to + 1, names.len());
            mind.facts.order = names;
        }
    }

    fn told(&self, mind: &Mind, deeds: &mut Deeds<FactEdits>) {
        if let Some(tell) = self.p.onorder.clone() {
            let names = self.names(&mind.facts);
            deeds.call(move || tell(names));
        }
    }

    fn typing(&self, mind: &mut Mind, value: &FactEdits, key: &str, press: &Press, deeds: &mut Deeds<FactEdits>) {
        let form = mind.facts.all.is_some();
        let tall = self.how(&mind.facts, key) == Some(How::Area);
        match press.key.as_str() {
            "Enter" if tall && press.shift => {}
            "Enter" if form => {
                if !tall || press.command {
                    self.save_all(mind, value, deeds);
                }
            }
            "Enter" => {
                if self.commit(mind, value, deeds) {
                    deeds.focus = Some(self.spot(key));
                }
            }
            "Escape" if form => self.cancel(mind, deeds),
            "Escape" => {
                mind.facts.open = None;
                mind.facts.bad = None;
                deeds.focus = Some(self.spot(key));
            }
            "Tab" if !form => {
                let next = self.next(&mind.facts, key, press.shift);
                if !self.commit(mind, value, deeds) {
                    deeds.focus = Some(format!("{}-in", self.spot(key)));
                } else if let Some(next) = next {
                    self.open(mind, value, &next, deeds);
                }
            }
            "ArrowUp" | "ArrowDown" => {
                let Some(term) = self.term(key).filter(|term| matches!(term.sense, Sense::Number | Sense::Money | Sense::Percent | Sense::Meter)) else { return };
                let step = term.step.unwrap_or(1.0) * if press.shift { 10.0 } else { 1.0 } * if press.key == "ArrowUp" { 1.0 } else { -1.0 };
                let now = if form { self.shown(&mind.facts, value, key) } else { mind.facts.open.as_ref().map(|(_, text)| text.clone()).unwrap_or_default() };
                let new = tidy((number(&now).unwrap_or(0.0) + step).max(term.min.unwrap_or(f64::MIN)).min(term.max.unwrap_or(f64::MAX)));
                match (&mut mind.facts.all, &mut mind.facts.open) {
                    (Some(all), _) => put(all, key, new),
                    (None, Some((_, text))) => *text = new,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn save_all(&self, mind: &mut Mind, value: &FactEdits, deeds: &mut Deeds<FactEdits>) {
        let Some(all) = mind.facts.all.clone() else { return };
        let mut clean = Vec::new();
        for (key, text) in &all {
            match self.judge(key, text) {
                Ok(new) => clean.push((key.clone(), new)),
                Err(why) => {
                    mind.facts.bad = Some((key.clone(), why));
                    mind.shakes += 1;
                    deeds.focus = Some(match self.how(&mind.facts, key) {
                        Some(How::Line | How::Area | How::Day) => format!("{}-in", self.spot(key)),
                        _ => self.spot(key),
                    });
                    return;
                }
            }
        }
        mind.facts.all = None;
        mind.facts.bad = None;
        let changed: FactEdits = clean.into_iter().filter(|(key, new)| self.stored(&mind.facts, value, key) != *new).collect();
        mind.said = if changed.is_empty() { "Nothing changed".into() } else { format!("Saved {}", super::view::plural(changed.len(), "change")) };
        deeds.focus = Some(format!("{}-edit", self.id));
        if changed.is_empty() {
            return;
        }
        let mut next = value.clone();
        for (key, new) in &changed {
            put(&mut next, key, new.clone());
            self.stamp(&mut mind.facts, key);
        }
        deeds.value = Some(next);
        deeds.tone = Some(660.0);
        if let Some(tell) = self.p.onedit.clone() {
            for (key, new) in changed.clone() {
                let tell = tell.clone();
                deeds.call(move || tell(key, new));
            }
        }
        if let Some(save) = self.p.onsave.clone() {
            deeds.call(move || save(changed));
        }
    }

    fn cancel(&self, mind: &mut Mind, deeds: &mut Deeds<FactEdits>) {
        mind.facts.all = None;
        mind.facts.bad = None;
        mind.said = "Changes dropped".into();
        deeds.focus = Some(format!("{}-edit", self.id));
    }

    pub fn offers(&self, mood: &Mood, value: &FactEdits, key: &str) -> Vec<String> {
        let Some(term) = self.term(key) else { return Vec::new() };
        let mut all = term.choices.clone();
        if term.sense == Sense::Tags {
            for tag in self.shown(mood, value, key).split(',').map(str::trim).filter(|tag| !tag.is_empty()) {
                if !all.iter().any(|known| known == tag) {
                    all.push(tag.into());
                }
            }
        }
        let find = mood.seek.trim().to_lowercase();
        all.into_iter().filter(|one| find.is_empty() || one.to_lowercase().contains(&find)).collect()
    }

    fn tag(&self, mind: &mut Mind, value: &FactEdits, key: &str, tag: &str, deeds: &mut Deeds<FactEdits>) {
        let now = self.shown(&mind.facts, value, key);
        let mut tags: Vec<String> = now.split(',').map(|tag| tag.trim().to_string()).filter(|tag| !tag.is_empty()).collect();
        match tags.iter().position(|known| known == tag) {
            Some(at) => {
                tags.remove(at);
            }
            None => tags.push(tag.into()),
        }
        self.write(mind, value, key, tags.join(", "), deeds);
    }
}

impl Engine for Kit {
    type Value = FactEdits;

    fn act(&self, mind: &mut Mind, value: &FactEdits, act: &Act, press: &Press) -> Deeds<FactEdits> {
        let mut deeds = Deeds::default();
        let Act::Facts(deed) = act else { return deeds };
        mind.live = true;
        match deed {
            Deed::Copy(name, text) => {
                mind.facts.copied = Some(name.clone());
                mind.facts.cool = mind.facts.cool.wrapping_add(1);
                mind.said = format!("Copied {name}");
                deeds.later.push((COOL, Act::Facts(Deed::Cool(mind.facts.cool))));
                deeds.ask = Some(Ask::Copy(text.clone()));
                deeds.tone = Some(720.0);
            }
            Deed::Cool(mark) => {
                if *mark == mind.facts.cool {
                    mind.facts.copied = None;
                }
            }
            Deed::Reload | Deed::Ask(..) => {
                let (calls, act) = (self.p.calls(), act.clone());
                deeds.call(move || {
                    calls.run(&act);
                });
            }
            Deed::Open(key) => {
                if self.commit(mind, value, &mut deeds) {
                    self.open(mind, value, key, &mut deeds);
                }
            }
            Deed::Type(key) => {
                mind.facts.bad = None;
                match (&mut mind.facts.all, &mut mind.facts.open) {
                    (Some(all), _) => put(all, key, press.value.clone()),
                    (None, Some((open, text))) if open == key => *text = press.value.clone(),
                    _ => {}
                }
            }
            Deed::Key(key) => self.typing(mind, value, key, press, &mut deeds),
            Deed::Leave(key) => {
                if mind.facts.open.as_ref().is_some_and(|(open, _)| open == key) {
                    self.commit(mind, value, &mut deeds);
                }
            }
            Deed::Set(key, new) => {
                self.set(mind, value, key, new, &mut deeds);
            }
            Deed::Flip(key) => {
                let now = on(&self.shown(&mind.facts, value, key)).unwrap_or(false);
                self.write(mind, value, key, if now { "no" } else { "yes" }.into(), &mut deeds);
            }
            Deed::Tag(key, tag) => self.tag(mind, value, key, tag, &mut deeds),
            Deed::Seek => {
                mind.facts.seek = press.value.clone();
                mind.facts.hot = None;
            }
            Deed::Ready => mind.facts.shut = false,
            Deed::SeekKey(key) => {
                let spot = self.spot(key);
                let mut offers = self.offers(&mind.facts, value, key);
                let hot = self.hot(&mind.facts, value, &offers, key);
                offers.extend(self.novel(&mind.facts, &offers, key));
                let tags = self.term(key).is_some_and(|term| term.sense == Sense::Tags);
                match press.key.as_str() {
                    "ArrowDown" | "ArrowUp" if !offers.is_empty() => {
                        let last = offers.len() - 1;
                        let to = match hot {
                            Some(at) if press.key == "ArrowDown" => if at >= last { 0 } else { at + 1 },
                            Some(at) => at.checked_sub(1).unwrap_or(last),
                            None => if press.key == "ArrowDown" { 0 } else { last },
                        };
                        mind.facts.hot = Some(to);
                        deeds.ask = Some(Ask::See(format!("{spot}-{to}"), format!("{spot}-seek")));
                    }
                    "Enter" => {
                        let Some(one) = hot.and_then(|at| offers.get(at)).cloned() else { return deeds };
                        if tags {
                            self.tag(mind, value, key, &one, &mut deeds);
                            mind.facts.seek.clear();
                            mind.facts.hot = None;
                        } else {
                            self.set(mind, value, key, &one, &mut deeds);
                            mind.facts.shut = true;
                            deeds.later.push((SHUT, Act::Facts(Deed::Ready)));
                            deeds.focus = Some(spot);
                        }
                    }
                    "Backspace" if tags && mind.facts.seek.is_empty() => {
                        if let Some(last) = self.shown(&mind.facts, value, key).split(',').map(str::trim).rfind(|tag| !tag.is_empty()) {
                            let last = last.to_string();
                            self.tag(mind, value, key, &last, &mut deeds);
                        }
                    }
                    _ => {}
                }
            }
            Deed::Step(key, at) => {
                let last = self.offers(&mind.facts, value, key).len().saturating_sub(1);
                let to = match press.key.as_str() {
                    "ArrowDown" | "ArrowRight" => if *at >= last { 0 } else { at + 1 },
                    "ArrowUp" | "ArrowLeft" => if *at == 0 { last } else { at - 1 },
                    "Home" => 0,
                    "End" => last,
                    _ => return deeds,
                };
                deeds.focus = Some(format!("{}-{to}", self.spot(key)));
            }
            Deed::Peek(key) => {
                mind.facts.seek.clear();
                mind.facts.hot = None;
                mind.facts.month = Date::parse(&self.shown(&mind.facts, value, key)).or_else(|| self.today()).map(Date::month_index);
                mind.facts.way = "";
            }
            Deed::Month(to) => {
                mind.facts.way = if mind.facts.month.is_some_and(|month| *to < month) { "prev" } else { "next" };
                mind.facts.month = Some(*to);
            }
            Deed::DayKey(key, date) => {
                let tongue = tongue(self.p.lang.as_deref());
                if let Some(to) = walk(*date, &press.key, press.shift, tongue.first, tongue.rtl()) {
                    let month = to.month_index();
                    mind.facts.way = if month < date.month_index() { "prev" } else if month > date.month_index() { "next" } else { "" };
                    mind.facts.month = Some(month);
                    deeds.focus = Some(format!("{}-cal-{to}", self.spot(key)));
                }
            }
            Deed::Undo(key) => {
                if let Some((_, old)) = mind.facts.undo.take().filter(|(known, _)| known == key) {
                    self.write(mind, value, key, old, &mut deeds);
                    mind.facts.undo = None;
                    mind.said = format!("{key} is back");
                    deeds.focus = Some(self.spot(key));
                }
            }
            Deed::Again(key) => {
                mind.facts.hushed = None;
                mind.facts.fresh = Some(key.clone());
                if let Some(tell) = self.p.onedit.clone() {
                    let (key, now) = (key.clone(), get(value, key).map_or_else(|| self.stored(&mind.facts, value, key), String::from));
                    deeds.call(move || tell(key, now));
                }
                deeds.focus = Some(self.spot(key));
            }
            Deed::Revert(key) => {
                mind.facts.hushed = Some(key.clone());
                mind.facts.fresh = None;
                mind.facts.undo = None;
                mind.facts.was.retain(|(known, ..)| known != key);
                deeds.value = Some(value.iter().filter(|(known, _)| known != key).cloned().collect());
                mind.said = format!("{key} is back");
                deeds.focus = Some(self.spot(key));
            }
            Deed::Calm(mark) => {
                if *mark == mind.facts.mark {
                    mind.facts.undo = None;
                }
            }
            Deed::Edit => {
                mind.facts.all = Some(self.rows.iter().filter(|(_, term)| how(term).is_some()).map(|(key, _)| (key.clone(), self.stored(&mind.facts, value, key))).collect());
                mind.facts.fresh = None;
                let first = self.names(&mind.facts).into_iter().find(|name| self.how(&mind.facts, name).is_some());
                if let Some(first) = first {
                    self.open(mind, value, &first, &mut deeds);
                    deeds.ask = None;
                }
            }
            Deed::Save => self.save_all(mind, value, &mut deeds),
            Deed::Cancel => self.cancel(mind, &mut deeds),
            Deed::Find => {
                mind.facts.find = press.value.clone();
                self.hunt(&mut deeds, &press.value);
            }
            Deed::FindKey => {
                if press.key == "Escape" && !mind.facts.find.is_empty() {
                    mind.facts.find.clear();
                    self.hunt(&mut deeds, "");
                }
            }
            Deed::Clear => {
                mind.facts.find.clear();
                self.hunt(&mut deeds, "");
                deeds.focus = Some(format!("{}-find", self.id));
            }
            Deed::Filled => mind.facts.filled = press.checked,
            Deed::Pin(key) => {
                let pinned = mind.facts.pins.iter().any(|pin| pin == key);
                if pinned {
                    mind.facts.pins.retain(|pin| pin != key);
                } else {
                    mind.facts.pins.push(key.clone());
                }
                mind.said = if pinned { format!("{key} is not pinned any more") } else { format!("{key} pinned to the top") };
                deeds.tone = Some(if pinned { 440.0 } else { 660.0 });
                deeds.focus = Some(format!("{}-pin", self.spot(key)));
            }
            Deed::Grab(key) => mind.facts.grab = Some(key.clone()),
            Deed::Over(key) => {
                let Some(grab) = mind.facts.grab.clone() else { return deeds };
                if press.buttons == 0 {
                    mind.facts.grab = None;
                    self.told(mind, &mut deeds);
                } else if grab != *key {
                    if let Some(to) = self.names(&mind.facts).iter().position(|name| name == key) {
                        self.shift(mind, &grab, to);
                    }
                }
            }
            Deed::Drop => {
                if mind.facts.grab.take().is_some() {
                    self.told(mind, &mut deeds);
                }
            }
            Deed::Shift(key) => {
                let names = self.names(&mind.facts);
                let at = names.iter().position(|name| name == key).unwrap_or(0);
                let to = match press.key.as_str() {
                    "ArrowUp" => at.saturating_sub(1),
                    "ArrowDown" => at + 1,
                    "Home" => 0,
                    "End" => names.len(),
                    _ => return deeds,
                };
                self.shift(mind, key, to);
                self.told(mind, &mut deeds);
                deeds.focus = Some(format!("{}-grip", self.spot(key)));
            }
            Deed::Move(key, up) => {
                let at = self.names(&mind.facts).iter().position(|name| name == key).unwrap_or(0);
                self.shift(mind, key, if *up { at.saturating_sub(1) } else { at + 1 });
                self.told(mind, &mut deeds);
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &FactEdits, slots: Slots<N>) -> Part<N> {
        let extra: Extra<N> = self.packed.open(slots);
        let live = Live { kit: self, mood: &mind.facts, said: &mind.said, value };
        view::dress(view::draw(&self.p, Some(&live), None, extra))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.trim().is_empty())
    }

    fn save(&self, mind: &Mind, value: &FactEdits) -> String {
        let list = |list: &[String]| list.join("\u{1f}");
        let pairs = |list: &FactEdits| list.iter().map(|(key, text)| format!("{key}\u{1e}{text}")).collect::<Vec<_>>().join("\u{1f}");
        let kept: FactEdits = value.iter().filter(|(key, _)| !self.over(&mind.facts, key)).cloned().collect();
        let was: FactEdits = mind.facts.was.iter().filter(|(key, ..)| !self.over(&mind.facts, key)).map(|(key, text, _)| (key.clone(), text.clone())).collect();
        [mind.facts.filled.to_string(), list(&mind.facts.pins), list(&mind.facts.order), pairs(&kept), pairs(&was)].join("\u{1d}")
    }

    fn load(&self, mind: &mut Mind, text: &str) -> FactEdits {
        let mut parts = text.split('\u{1d}');
        let mut list = || -> Vec<String> { parts.next().unwrap_or_default().split('\u{1f}').filter(|name| !name.is_empty()).map(String::from).collect() };
        mind.facts.filled = list().first().is_some_and(|on| on == "true");
        let known = |names: Vec<String>| names.into_iter().filter(|name| self.term(name).is_some()).collect::<Vec<_>>();
        let pairs = |lines: Vec<String>| lines.iter().filter_map(|line| line.split_once('\u{1e}')).map(|(key, text)| (key.to_string(), text.to_string())).collect::<FactEdits>();
        mind.facts.pins = known(list());
        mind.facts.order = known(list());
        let value = pairs(list());
        mind.facts.was = pairs(list())
            .into_iter()
            .map(|(key, was)| {
                let (given, turn) = self.given(&key);
                let seen = (given == was).then_some(turn);
                (key, was, seen)
            })
            .collect();
        value
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }
}
