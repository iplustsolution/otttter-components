use std::collections::HashSet;
use std::rc::Rc;

use super::color::math;
use super::css::Wants;
use super::{button, message, part, plural, samples, sign, spinner, tag_css, whole, Act, Ask, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::kit::entry::{verdict, Tell};
use crate::kit::form::Choice;
use crate::kit::many_css::hue;
use crate::kit::picks::swatch;
use crate::kit::search::{closest, parts, rank, Hit};
use crate::kit::{cx, initials, Tags};
use crate::{icons, Choose, Color, Maybe, Strs, Variant, Visual};

pub type Judge = Rc<dyn Fn(String) -> Option<String>>;

pub fn judge<R: Maybe>(check: impl Fn(String) -> R + 'static) -> Judge {
    Rc::new(move |tag| check(tag).maybe())
}

const SKINS: [&str; 6] = ["glow", "neon", "aurora", "clay", "raised", "crystal"];
const MOTIONS: [&str; 6] = ["slide", "drop", "flip", "blur", "stamp", "none"];
const LEAVE: u32 = 260;
const AWAY: u32 = 150;
const CALM: u32 = 900;
const REGRET: u32 = 6000;
const MOST_ROWS: usize = 60;
const MOST_PAST: usize = 30;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Focus,
    In,
    Out,
    Left(u32),
    Type,
    Key,
    Paste,
    Blank(String),
    Name(usize),
    NameKey(usize),
    Drop(usize),
    Pick(usize),
    Peek(usize),
    Quick(usize),
    Clear,
    Copy,
    Sort,
    Undo,
    Fold,
    Step(bool),
    Edit(usize),
    EditType,
    EditKey,
    EditDone,
    Grab(usize),
    Over(usize),
    Release,
    Bury(u32),
    Calm(u32),
    Copied(u32),
    Regret(u32),
    Act,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ghost {
    pub mark: u32,
    pub at: usize,
    pub tag: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub typed: String,
    pub open: bool,
    pub shut: bool,
    pub spot: Option<usize>,
    pub edit: Option<(usize, String)>,
    pub gone: Vec<Ghost>,
    pub seen: Vec<String>,
    pub twin: Option<String>,
    pub note: Option<String>,
    pub picked: Vec<usize>,
    pub armed: bool,
    pub all: bool,
    pub touched: bool,
    pub drag: Option<usize>,
    pub past: Vec<Vec<String>>,
    pub regret: Option<String>,
    pub copied: bool,
    pub shakes: u32,
    pub tick: u32,
    pub away: u32,
    pub mark: u32,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.tick = self.tick.wrapping_add(1);
        self.tick
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    One(Box<Choice>, Vec<usize>),
    Make(String),
    Mean(String),
}

struct No {
    why: String,
    twin: Option<String>,
}

struct Fed {
    next: Vec<String>,
    added: usize,
    refused: Vec<(String, No)>,
}

pub struct Kit {
    pub p: Tags<()>,
    uid: String,
    id: String,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Tags { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

fn same(a: &str, b: &str) -> bool {
    a == b || a.to_lowercase() == b.to_lowercase()
}

fn noted<'a>(list: &'a Option<Strs>, tag: &str) -> Option<&'a str> {
    list.iter().flat_map(Strs::iter).find_map(|one| one.strip_prefix(tag)?.strip_prefix(':')).map(str::trim)
}

fn joined(text: &str, with: &str) -> String {
    let words = text.split(|c: char| c.is_whitespace() || c == '-' || c == '_').filter(|word| !word.is_empty());
    words.map(str::to_lowercase).collect::<Vec<_>>().join(with)
}

fn titled(text: &str) -> String {
    let one = |word: &str| {
        let mut left = word.chars();
        left.next().map(|first| first.to_uppercase().chain(left.flat_map(char::to_lowercase)).collect::<String>()).unwrap_or_default()
    };
    text.split(' ').map(one).collect::<Vec<_>>().join(" ")
}

fn is_domain(text: &str) -> bool {
    let labels: Vec<&str> = text.split('.').collect();
    labels.len() > 1 && labels.iter().all(|label| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-') && label.chars().all(|c| c.is_alphanumeric() || c == '-'))
}

fn lost(from: &[String], to: &[String]) -> Vec<(usize, String)> {
    let mut left = to.to_vec();
    let mut out = Vec::new();
    for (at, tag) in from.iter().enumerate() {
        match left.iter().position(|have| have == tag) {
            Some(place) => {
                left.swap_remove(place);
            }
            None => out.push((at, tag.clone())),
        }
    }
    out
}

impl<N> Tags<N> {
    fn bare(self) -> Tags<()> {
        bare!(self: label kind placeholder hint error good warn lock min max shortest longest shown find_from value fixed suggest quick tones badges wrong pending
            split rules write prefix suffix icon name join remember hotkey place animate empty action loading change added removed refused search act check
            chip_class input_class box_class label_class list_class)
    }

    fn is(&self, kind: &str) -> bool {
        self.kind.as_deref() == Some(kind)
    }

    fn breaks(&self) -> Vec<char> {
        let mut out: Vec<char> = match &self.split {
            Some(split) => split.iter().filter_map(|one| if one == "space" { Some(' ') } else { one.chars().next().filter(|_| one != "none") }).collect(),
            None if ["email", "url", "domain", "hashtag", "mention", "number", "ip", "username", "slug"].iter().any(|kind| self.is(kind)) => vec![',', ';', ' '],
            None if self.is("color") => vec![';'],
            None => vec![','],
        };
        if !self.split.as_ref().is_some_and(|split| split.iter().any(|one| one == "none")) {
            out.extend(['\n', '\r', '\t']);
        }
        out
    }

    pub fn pieces(&self, text: &str) -> Vec<String> {
        let breaks = self.breaks();
        if self.is("email") && text.contains('<') {
            let ends: Vec<char> = breaks.into_iter().filter(|c| *c != ' ').collect();
            return text.split(&ends[..]).map(str::trim).filter(|piece| !piece.is_empty()).map(str::to_string).collect();
        }
        text.split(&breaks[..]).map(str::trim).filter(|piece| !piece.is_empty()).map(str::to_string).collect()
    }

    pub fn clean(&self, text: &str) -> String {
        let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        match self.kind.as_deref().unwrap_or_default() {
            "email" => {
                if let Some(inside) = text.rsplit_once('<').and_then(|(_, rest)| rest.split_once('>')) {
                    text = inside.0.trim().to_string();
                }
            }
            "hashtag" => text = text.trim_start_matches('#').to_string(),
            "mention" => text = text.trim_start_matches('@').to_string(),
            "color" => text = math::parse(&text).map_or(text, math::Rgba::hex),
            _ => {}
        }
        match self.write.as_deref().unwrap_or_default() {
            "lower" => text.to_lowercase(),
            "upper" => text.to_uppercase(),
            "title" => titled(&text),
            "slug" => joined(&text, "-"),
            "snake" => joined(&text, "_"),
            _ => text,
        }
    }

    fn twin(&self, list: &[String], tag: &str) -> Option<String> {
        let near = |have: &&String| if self.look.has("exact") { *have == tag } else { same(have, tag) };
        list.iter().find(near).filter(|_| !self.look.has("repeat")).cloned()
    }

    pub fn most(&self) -> Option<usize> {
        whole(self.max)
    }

    pub fn start(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for raw in self.fixed.iter().chain(&self.value).flat_map(Strs::iter) {
            let tag = self.clean(raw);
            if !tag.is_empty() && self.twin(&out, &tag).is_none() && self.most().map_or(true, |most| out.len() < most) {
                out.push(tag);
            }
        }
        out
    }
}

impl Kit {
    pub fn new<N>(mut p: Tags<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = p.bare();
        let id = p.look.id_with("tags", uid);
        (Kit { p, uid: uid.into(), id }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn busy(&self) -> bool {
        self.has("loading") || self.p.loading == Some(true)
    }

    fn frozen(&self) -> bool {
        self.has("disabled") || self.has("readonly") || self.p.lock.is_some()
    }

    fn paint(&self) -> Option<&'static str> {
        Some(match self.p.look.variant? {
            Variant::Solid => "solid",
            Variant::Outline => "outline",
            Variant::Dashed => "dashed",
            Variant::Ghost | Variant::Link => "ghost",
            Variant::Gradient => "gradient",
            Variant::Glass => "glass",
            _ => return None,
        })
    }

    fn full(&self, list: &[String]) -> bool {
        self.p.most().is_some_and(|most| list.len() >= most)
    }

    fn locked(&self, tag: &str) -> bool {
        self.p.fixed.iter().flat_map(Strs::iter).any(|one| same(one, tag))
    }

    fn items(&self) -> &[Choice] {
        self.p.suggest.as_ref().map_or(&[], |items| &items.0)
    }

    fn known(&self, text: &str) -> Option<&Choice> {
        let quick = self.p.quick.as_ref().map_or(&[][..], |items| &items.0);
        self.items().iter().chain(quick).find(|one| same(&one.value, text) || same(&one.text, text))
    }

    fn lists(&self) -> bool {
        self.p.suggest.is_some() || self.p.search.is_some()
    }

    fn shown(&self, tag: &str) -> String {
        match self.p.kind.as_deref() {
            Some("hashtag") => format!("#{tag}"),
            Some("mention") => format!("@{tag}"),
            _ => self.known(tag).filter(|one| one.value == tag && !one.text.is_empty()).map_or_else(|| tag.to_string(), |one| one.text.clone()),
        }
    }

    fn fault(&self, tag: &str) -> Option<String> {
        if let Some(why) = noted(&self.p.wrong, tag) {
            return Some(why.to_string());
        }
        let size = tag.chars().count();
        if let Some(least) = whole(self.p.shortest).filter(|least| size < *least) {
            return Some(format!("Use at least {}", plural(least, "letter", "letters")));
        }
        if let Some(most) = whole(self.p.longest).filter(|most| size > *most) {
            return Some(format!("Use at most {}", plural(most, "letter", "letters")));
        }
        let kind = self.p.kind.as_deref().unwrap_or_default();
        let bad = match kind {
            "email" | "url" | "phone" | "number" | "ip" | "username" | "slug" | "date" | "time" => Some(verdict(kind, tag)).filter(|(ok, _)| !ok).map(|(_, why)| why),
            "domain" => (!is_domain(tag)).then(|| "Type a domain, like example.com".into()),
            "color" => math::parse(tag).is_none().then(|| "Type a color, like tomato or #ff8800".into()),
            "hashtag" => (!tag.chars().all(|c| c.is_alphanumeric() || c == '_')).then(|| "Use letters, numbers and _ only".into()),
            "mention" => (!tag.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c))).then(|| "Use letters, numbers, dots and dashes".into()),
            "pair" => tag.split_once(':').map_or(true, |(key, value)| key.trim().is_empty() || value.trim().is_empty()).then(|| "Write it as name:value".into()),
            _ => None,
        };
        let ruled = || self.p.rules.iter().flat_map(Strs::iter).map(|rule| verdict(rule, tag)).find(|(ok, _)| !ok).map(|(_, why)| why);
        bad.or_else(ruled).or_else(|| self.p.check.as_ref().and_then(|check| check(tag.to_string())).filter(|why| !why.is_empty()))
    }

    fn admit(&self, list: &[String], raw: &str) -> Result<String, No> {
        let no = |why: String| Err(No { why, twin: None });
        let known = self.known(raw.trim());
        let tag = known.map_or_else(|| self.p.clean(raw), |one| one.value.clone());
        if tag.is_empty() {
            return no(String::new());
        }
        if let Some(twin) = self.p.twin(list, &tag) {
            return Err(No { why: format!("{} is already there", self.shown(&twin)), twin: Some(twin) });
        }
        if self.full(list) {
            return no(format!("You can add up to {}", self.p.most().unwrap_or_default()));
        }
        if self.has("only") && known.is_none() {
            let near = closest(&tag, self.items().iter().map(|one| one.text.as_str()));
            return no(near.map_or_else(|| "Pick one from the list".into(), |near| format!("Not in the list. Did you mean {near}?")));
        }
        match self.fault(&tag).filter(|_| !self.has("loose")) {
            Some(why) => no(why),
            None => Ok(tag),
        }
    }

    fn feed(&self, list: &[String], pieces: &[String]) -> Fed {
        let mut fed = Fed { next: list.to_vec(), added: 0, refused: Vec::new() };
        for piece in pieces {
            match self.admit(&fed.next, piece) {
                Ok(tag) => {
                    fed.next.push(tag);
                    fed.added += 1;
                }
                Err(no) => fed.refused.push((piece.clone(), no)),
            }
        }
        fed
    }

    pub fn lines(&self, mood: &Mood, list: &[String]) -> Vec<Line> {
        let typed = mood.typed.trim();
        if !self.lists() || self.full(list) || typed.chars().count() < whole(self.p.find_from).unwrap_or_default() {
            return Vec::new();
        }
        let free = self.items().iter().filter(|one| self.has("repeat") || !list.contains(&one.value));
        let mut lines: Vec<Line> = if typed.is_empty() {
            let mut order: Vec<&Option<String>> = Vec::new();
            let mut all: Vec<(usize, &Choice)> = Vec::new();
            for one in free {
                let place = order.iter().position(|group| **group == one.group).unwrap_or_else(|| {
                    order.push(&one.group);
                    order.len() - 1
                });
                all.push((place, one));
            }
            all.sort_by_key(|(place, _)| *place);
            all.into_iter().take(MOST_ROWS).map(|(_, one)| Line::One(Box::new(one.clone()), Vec::new())).collect()
        } else {
            let hit = |one: &Choice| Hit { value: one.value.clone(), text: one.text.clone(), note: one.hint.clone(), words: one.value.clone(), ..Hit::default() };
            let look_for = typed.trim_start_matches(['#', '@']);
            let mut found: Vec<(usize, &Choice, Vec<usize>)> = free.filter_map(|one| rank(&hit(one), look_for).map(|(cost, spots)| (cost, one, spots))).collect();
            found.sort_by_key(|(cost, ..)| *cost);
            found.into_iter().take(MOST_ROWS).map(|(_, one, spots)| Line::One(Box::new(Choice { group: None, ..one.clone() }), spots)).collect()
        };
        if !typed.is_empty() && self.known(typed).is_none() && !self.busy() {
            if self.has("only") {
                if lines.is_empty() {
                    lines.extend(closest(typed, self.items().iter().map(|one| one.text.as_str())).map(Line::Mean));
                }
            } else if self.admit(list, typed).is_ok() {
                lines.push(Line::Make(self.p.clean(typed)));
            }
        }
        lines
    }

    fn rest(&self, mood: &Mood, lines: &[Line]) -> Option<String> {
        let typed = &mood.typed;
        if typed.trim().is_empty() || self.has("noghost") || !mood.open {
            return None;
        }
        let full = |one: &Choice| {
            let mut left = one.text.chars();
            typed.chars().all(|c| left.next().is_some_and(|other| c.to_lowercase().eq(other.to_lowercase()))).then(|| left.as_str().to_string())
        };
        lines.iter().find_map(|line| if let Line::One(one, _) = line { full(one) } else { None }).filter(|rest| !rest.is_empty())
    }

    fn wipe(mood: &mut Mood, dom: &str, to: &str, deeds: &mut Deeds<Vec<String>>) {
        if mood.typed == to && dom != to {
            mood.typed = dom.into();
            deeds.later.push((0, Act::Tag(Deed::Blank(to.into()))));
        } else {
            mood.typed = to.into();
        }
    }

    fn tell(tell: Option<&Tell>, text: &str, deeds: &mut Deeds<Vec<String>>) {
        if let Some(tell) = tell {
            let (tell, text) = (Rc::clone(tell), text.to_string());
            deeds.call(move || tell(text));
        }
    }

    fn commit(&self, mind: &mut Mind, list: &[String], next: Vec<String>, deeds: &mut Deeds<Vec<String>>) {
        if next == list {
            return;
        }
        let (gone, come) = (lost(list, &next), lost(&next, list));
        let mood = &mut mind.tag;
        mood.note = None;
        mood.twin = None;
        mood.armed = false;
        mood.picked.clear();
        mood.spot = None;
        mood.seen = list.to_vec();
        mood.past.push(list.to_vec());
        if mood.past.len() > MOST_PAST {
            mood.past.remove(0);
        }
        mind.live = true;
        if !gone.is_empty() {
            let mark = mind.tag.next();
            mind.tag.gone.extend(gone.iter().map(|(at, tag)| Ghost { mark, at: *at, tag: tag.clone() }));
            deeds.later.push((LEAVE, Act::Tag(Deed::Bury(mark))));
        }
        let named = |all: &[(usize, String)]| if let [(_, one)] = all { self.shown(one) } else { plural(all.len(), "tag", "tags") };
        mind.said = match (come.is_empty(), gone.is_empty()) {
            (false, true) => format!("Added {}", named(&come)),
            (true, false) => format!("Removed {}", named(&gone)),
            (false, false) => format!("Changed to {}", named(&come)),
            _ => "Moved".into(),
        };
        if self.has("undo") && !gone.is_empty() && come.is_empty() {
            mind.tag.regret = Some(mind.said.clone());
            let mark = mind.tag.next();
            mind.tag.mark = mark;
            deeds.later.push((REGRET, Act::Tag(Deed::Regret(mark))));
        } else {
            mind.tag.regret = None;
        }
        deeds.tone = Some(if gone.is_empty() { 660.0 } else { 440.0 });
        for (_, tag) in &gone {
            Kit::tell(self.p.removed.as_ref(), tag, deeds);
        }
        for (_, tag) in &come {
            Kit::tell(self.p.added.as_ref(), tag, deeds);
        }
        if let Some(change) = &self.p.change {
            let (change, all) = (Rc::clone(change), next.clone());
            deeds.call(move || change(all));
        }
        deeds.value = Some(next);
    }

    fn refuse(&self, mind: &mut Mind, word: &str, no: No, deeds: &mut Deeds<Vec<String>>) {
        if no.why.is_empty() {
            return;
        }
        mind.live = true;
        mind.said.clone_from(&no.why);
        mind.tag.shakes += 1;
        mind.tag.twin = no.twin;
        mind.tag.note = Some(no.why);
        let mark = mind.tag.next();
        deeds.later.push((CALM, Act::Tag(Deed::Calm(mark))));
        deeds.tone = Some(220.0);
        Kit::tell(self.p.refused.as_ref(), word, deeds);
    }

    fn take(&self, mind: &mut Mind, list: &[String], pieces: &[String], dom: &str, deeds: &mut Deeds<Vec<String>>) {
        let fed = self.feed(list, pieces);
        let (added, count) = (fed.added, fed.refused.len());
        self.commit(mind, list, fed.next, deeds);
        let twins = fed.refused.iter().all(|(_, no)| no.twin.is_some());
        let left = if twins { String::new() } else { fed.refused.iter().filter(|(_, no)| no.twin.is_none()).map(|(word, _)| word.as_str()).collect::<Vec<_>>().join(", ") };
        Kit::wipe(&mut mind.tag, dom, &left, deeds);
        if let Some((word, mut no)) = fed.refused.into_iter().next() {
            if count > 1 || added > 0 {
                no.why = format!("Added {added}, skipped {count}. {}", no.why);
            }
            self.refuse(mind, &word, no, deeds);
        }
        mind.tag.shut = false;
        deeds.focus = Some(self.id.clone());
    }

    fn pick(&self, mind: &mut Mind, list: &[String], at: usize, deeds: &mut Deeds<Vec<String>>) {
        match self.lines(&mind.tag, list).into_iter().nth(at) {
            Some(Line::One(one, _)) => {
                let dom = mind.tag.typed.clone();
                self.take(mind, list, &[one.value], &dom, deeds);
            }
            Some(Line::Make(text)) => {
                let dom = mind.tag.typed.clone();
                self.take(mind, list, &[text], &dom, deeds);
            }
            Some(Line::Mean(text)) => {
                mind.tag.typed = text;
                deeds.focus = Some(self.id.clone());
            }
            None => {}
        }
    }

    fn drop_all(&self, mind: &mut Mind, list: &[String], places: &[usize], deeds: &mut Deeds<Vec<String>>) {
        let gone = |at: usize, tag: &str| places.contains(&at) && !self.locked(tag);
        let next = list.iter().enumerate().filter(|(at, tag)| !gone(*at, tag)).map(|(_, tag)| tag.clone()).collect();
        self.commit(mind, list, next, deeds);
    }

    fn shift(&self, mind: &mut Mind, list: &[String], from: usize, to: usize, deeds: &mut Deeds<Vec<String>>) -> bool {
        if from == to || from >= list.len() || to >= list.len() || self.locked(&list[from]) || self.locked(&list[to]) {
            return false;
        }
        let mut next = list.to_vec();
        let tag = next.remove(from);
        let said = format!("{} is now {} of {}", self.shown(&tag), to + 1, list.len());
        next.insert(to, tag);
        self.commit(mind, list, next, deeds);
        mind.said = said;
        true
    }

    fn back(&self, mind: &mut Mind, list: &[String], deeds: &mut Deeds<Vec<String>>) {
        if let Some(was) = mind.tag.past.pop() {
            let past = mind.tag.past.clone();
            self.commit(mind, list, was, deeds);
            mind.tag.past = past;
            mind.tag.regret = None;
            mind.said = "Undone".into();
        }
    }

    fn copy(&self, mind: &mut Mind, tags: Vec<String>, deeds: &mut Deeds<Vec<String>>) {
        if tags.is_empty() {
            return;
        }
        mind.said = format!("Copied {}", plural(tags.len(), "tag", "tags"));
        mind.tag.copied = true;
        let mark = mind.tag.next();
        deeds.later.push((1600, Act::Tag(Deed::Copied(mark))));
        deeds.ask = Some(Ask::Copy(tags.join(", ")));
    }

    fn name_id(&self, at: usize) -> String {
        format!("{}-t{at}", self.id)
    }

    fn picked(mood: &Mood, list: &[String]) -> Vec<String> {
        mood.picked.iter().filter_map(|&at| list.get(at).cloned()).collect()
    }

    fn key(&self, mind: &mut Mind, list: &[String], press: &Press, deeds: &mut Deeds<Vec<String>>) {
        let empty = mind.tag.typed.is_empty();
        let count = if mind.tag.open && !mind.tag.shut { self.lines(&mind.tag, list).len() } else { 0 };
        if press.command {
            match press.key.to_lowercase().as_str() {
                "a" if empty => mind.tag.picked = (0..list.len()).collect(),
                "z" if empty => self.back(mind, list, deeds),
                "c" if empty => self.copy(mind, Kit::picked(&mind.tag, list), deeds),
                "x" if empty && !mind.tag.picked.is_empty() => {
                    self.copy(mind, Kit::picked(&mind.tag, list), deeds);
                    let places = mind.tag.picked.clone();
                    self.drop_all(mind, list, &places, deeds);
                }
                _ => {}
            }
            return;
        }
        match press.key.as_str() {
            "Enter" => {
                if let Some(at) = mind.tag.spot.filter(|at| *at < count) {
                    self.pick(mind, list, at, deeds);
                } else if !empty {
                    let dom = mind.tag.typed.clone();
                    let pieces = if self.p.split.is_none() && self.p.kind.is_none() { vec![dom.clone()] } else { self.p.pieces(&dom) };
                    self.take(mind, list, &pieces, &dom, deeds);
                }
            }
            "ArrowDown" | "ArrowUp" if self.lists() => {
                mind.tag.shut = false;
                mind.tag.open = true;
                let count = self.lines(&mind.tag, list).len();
                if count > 0 {
                    let last = count - 1;
                    mind.tag.spot = Some(match (mind.tag.spot, press.key == "ArrowDown") {
                        (Some(at), true) if at < last => at + 1,
                        (Some(at), false) if at > 0 => at - 1,
                        (_, true) => 0,
                        (_, false) => last,
                    });
                }
            }
            "ArrowRight" | "End" => {
                let lines = self.lines(&mind.tag, list);
                if let Some(rest) = self.rest(&mind.tag, &lines) {
                    mind.tag.typed.push_str(&rest);
                }
            }
            "Escape" if !mind.tag.picked.is_empty() => mind.tag.picked.clear(),
            "Escape" => {
                mind.tag.shut = true;
                mind.tag.spot = None;
            }
            "Backspace" | "Delete" if empty && !mind.tag.picked.is_empty() => {
                let places = mind.tag.picked.clone();
                self.drop_all(mind, list, &places, deeds);
            }
            "Backspace" if empty => {
                let last = list.len().checked_sub(1).filter(|last| !self.locked(&list[*last]));
                match last {
                    Some(_) if self.has("careful") && !mind.tag.armed => mind.tag.armed = true,
                    Some(last) if self.has("pull") => {
                        let tag = list[last].clone();
                        self.drop_all(mind, list, &[last], deeds);
                        mind.tag.typed = tag;
                    }
                    Some(last) => self.drop_all(mind, list, &[last], deeds),
                    None => {}
                }
            }
            "ArrowLeft" if empty && !list.is_empty() => deeds.focus = Some(self.name_id(list.len() - 1)),
            _ => mind.tag.armed = false,
        }
    }

    fn name_key(&self, mind: &mut Mind, list: &[String], at: usize, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        let last = list.len().saturating_sub(1);
        if press.command {
            match press.key.to_lowercase().as_str() {
                "a" => mind.tag.picked = (0..list.len()).collect(),
                "z" => self.back(mind, list, deeds),
                "c" => {
                    let picked = Kit::picked(&mind.tag, list);
                    self.copy(mind, if picked.is_empty() { list.get(at).cloned().into_iter().collect() } else { picked }, deeds);
                }
                _ => {}
            }
            return;
        }
        let to = match press.key.as_str() {
            "ArrowLeft" => at.checked_sub(1),
            "ArrowRight" if at < last => Some(at + 1),
            "Home" => Some(0),
            "End" => Some(last),
            "ArrowRight" | "Escape" => {
                mind.tag.picked.clear();
                deeds.focus = Some(self.id.clone());
                None
            }
            "Backspace" | "Delete" => {
                let places = if mind.tag.picked.contains(&at) { mind.tag.picked.clone() } else { vec![at] };
                let before = places.iter().filter(|place| **place < at).count();
                self.drop_all(mind, list, &places, deeds);
                let left = deeds.value.as_ref().map_or(list.len(), Vec::len);
                let near = (at - before).saturating_sub(usize::from(press.key == "Backspace")).min(left.saturating_sub(1));
                deeds.focus = Some(if left == 0 { self.id.clone() } else { self.name_id(near) });
                None
            }
            "F2" if self.has("editable") => {
                self.edit(mind, list, at, deeds);
                None
            }
            _ => None,
        };
        if let Some(to) = to {
            if press.alt && self.has("sortable") {
                if self.shift(mind, list, at, to, deeds) {
                    deeds.focus = Some(self.name_id(to));
                }
                return;
            }
            if press.shift {
                for place in [at, to] {
                    if !mind.tag.picked.contains(&place) {
                        mind.tag.picked.push(place);
                    }
                }
            }
            deeds.focus = Some(self.name_id(to));
        }
    }

    fn edit(&self, mind: &mut Mind, list: &[String], at: usize, deeds: &mut Deeds<Vec<String>>) {
        if let Some(tag) = list.get(at).filter(|tag| self.has("editable") && !self.locked(tag)) {
            mind.tag.edit = Some((at, tag.clone()));
            mind.tag.picked.clear();
            mind.tag.drag = None;
            deeds.ask = Some(Ask::Select(format!("{}-edit", self.id)));
        }
    }

    fn edited(&self, mind: &mut Mind, list: &[String], stay: bool, deeds: &mut Deeds<Vec<String>>) {
        let Some((at, text)) = mind.tag.edit.take() else {
            return;
        };
        let mut rest = list.to_vec();
        if at >= rest.len() {
            return;
        }
        let was = rest.remove(at);
        if text.trim().is_empty() {
            self.drop_all(mind, list, &[at], deeds);
        } else if text != was {
            match self.admit(&rest, &text) {
                Ok(tag) => {
                    rest.insert(at, tag);
                    self.commit(mind, list, rest, deeds);
                    mind.tag.gone.clear();
                }
                Err(no) => {
                    if stay {
                        mind.tag.edit = Some((at, text.clone()));
                    }
                    self.refuse(mind, &text, no, deeds);
                    return;
                }
            }
        }
        if stay {
            deeds.focus = Some(self.id.clone());
        }
    }

    fn left(&self, mind: &mut Mind, list: &[String], deeds: &mut Deeds<Vec<String>>) {
        let mood = &mut mind.tag;
        mood.open = false;
        mood.shut = false;
        mood.touched = true;
        mood.armed = false;
        mood.spot = None;
        mood.drag = None;
        mood.picked.clear();
        if self.has("leave") && !mind.tag.typed.trim().is_empty() {
            let dom = mind.tag.typed.clone();
            self.take(mind, list, &self.p.pieces(&dom), &dom, deeds);
            deeds.focus = None;
        }
    }

    fn act_on(&self, mind: &mut Mind, list: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        match deed {
            Deed::Focus => deeds.focus = Some(self.id.clone()),
            Deed::In => {
                mind.tag.away = mind.tag.away.wrapping_add(1);
                if !mind.tag.open {
                    mind.live = true;
                    mind.tag.seen = list.to_vec();
                    mind.tag.open = true;
                    mind.tag.note = None;
                }
            }
            Deed::Out => {
                mind.tag.away = mind.tag.away.wrapping_add(1);
                deeds.later.push((AWAY, Act::Tag(Deed::Left(mind.tag.away))));
            }
            Deed::Left(mark) => if *mark == mind.tag.away {
                self.left(mind, list, deeds);
            },
            Deed::Type => {
                let breaks = self.p.breaks();
                mind.tag.shut = false;
                mind.tag.open = true;
                mind.tag.armed = false;
                mind.tag.note = None;
                mind.tag.spot = None;
                mind.tag.picked.clear();
                if press.value.contains(&breaks[..]) && !press.value.trim().is_empty() && !(self.p.is("email") && press.value.contains('<') && !press.value.contains('>')) {
                    let pieces = self.p.pieces(&press.value);
                    if pieces.is_empty() {
                        Kit::wipe(&mut mind.tag, &press.value, "", deeds);
                    } else {
                        self.take(mind, list, &pieces, &press.value, deeds);
                    }
                } else {
                    mind.tag.typed.clone_from(&press.value);
                    if self.has("only") && !press.value.trim().is_empty() && !self.lines(&mind.tag, list).is_empty() {
                        mind.tag.spot = Some(0);
                    }
                }
                let typed = mind.tag.typed.clone();
                Kit::tell(self.p.search.as_ref(), typed.trim(), deeds);
            }
            Deed::Paste => {
                let pieces = self.p.pieces(&press.data);
                if press.data.contains('\n') && pieces.len() > 1 && self.p.breaks().contains(&'\n') {
                    let before = mind.tag.typed.clone();
                    self.take(mind, list, &pieces, "", deeds);
                    let left = if before.is_empty() { mind.tag.typed.clone() } else { before };
                    mind.tag.typed = press.data.clone();
                    deeds.later.push((0, Act::Tag(Deed::Blank(left))));
                }
            }
            Deed::Blank(to) => mind.tag.typed.clone_from(to),
            Deed::Key => self.key(mind, list, press, deeds),
            Deed::Name(at) => {
                if press.shift || press.command {
                    match mind.tag.picked.iter().position(|have| have == at) {
                        Some(place) => {
                            mind.tag.picked.remove(place);
                        }
                        None => mind.tag.picked.push(*at),
                    }
                } else {
                    mind.tag.picked = if mind.tag.picked == [*at] { Vec::new() } else { vec![*at] };
                }
            }
            Deed::NameKey(at) => self.name_key(mind, list, *at, press, deeds),
            Deed::Drop(at) => {
                self.drop_all(mind, list, &[*at], deeds);
                deeds.focus = Some(self.id.clone());
            }
            Deed::Pick(at) => self.pick(mind, list, *at, deeds),
            Deed::Peek(at) => mind.tag.spot = Some(*at),
            Deed::Quick(at) => {
                if let Some(one) = self.p.quick.as_ref().and_then(|items| items.0.get(*at)) {
                    match list.iter().position(|have| same(have, &one.value)) {
                        Some(place) => self.drop_all(mind, list, &[place], deeds),
                        None => {
                            let typed = mind.tag.typed.clone();
                            self.take(mind, list, std::slice::from_ref(&one.value), &typed, deeds);
                            deeds.later.push((0, Act::Tag(Deed::Blank(typed))));
                            deeds.focus = None;
                        }
                    }
                }
            }
            Deed::Clear => {
                let all: Vec<usize> = (0..list.len()).collect();
                self.drop_all(mind, list, &all, deeds);
                deeds.focus = Some(self.id.clone());
            }
            Deed::Copy => self.copy(mind, list.to_vec(), deeds),
            Deed::Sort => {
                let mut next: Vec<String> = list.iter().filter(|tag| !self.locked(tag)).cloned().collect();
                next.sort_by_key(|tag| self.shown(tag).to_lowercase());
                let mut sorted: Vec<String> = list.iter().filter(|tag| self.locked(tag)).cloned().collect();
                sorted.append(&mut next);
                self.commit(mind, list, sorted, deeds);
                mind.said = "Sorted from A to Z".into();
            }
            Deed::Undo => {
                self.back(mind, list, deeds);
                deeds.focus = Some(self.id.clone());
            }
            Deed::Fold => mind.tag.all = !mind.tag.all,
            Deed::Step(on) => if let [at] = mind.tag.picked[..] {
                if let Some(to) = if *on { Some(at + 1) } else { at.checked_sub(1) } {
                    if self.shift(mind, list, at, to, deeds) {
                        mind.tag.picked = vec![to];
                    }
                }
            },
            Deed::Edit(at) => self.edit(mind, list, *at, deeds),
            Deed::EditType => if let Some((_, text)) = &mut mind.tag.edit {
                text.clone_from(&press.value);
            },
            Deed::EditKey => match press.key.as_str() {
                "Enter" => self.edited(mind, list, true, deeds),
                "Escape" => {
                    mind.tag.edit = None;
                    deeds.focus = Some(self.id.clone());
                }
                _ => {}
            },
            Deed::EditDone => {
                self.edited(mind, list, false, deeds);
                self.act_on(mind, list, &Deed::Out, press, deeds);
            }
            Deed::Grab(at) => if press.button == 0 && self.has("sortable") && !self.locked(&list[(*at).min(list.len() - 1)]) {
                mind.tag.drag = Some(*at);
                mind.tag.seen = list.to_vec();
            },
            Deed::Over(at) => if let Some(from) = mind.tag.drag {
                if press.buttons == 0 {
                    mind.tag.drag = None;
                } else if self.shift(mind, list, from, *at, deeds) {
                    mind.tag.drag = Some(*at);
                }
            },
            Deed::Release => mind.tag.drag = None,
            Deed::Bury(mark) => mind.tag.gone.retain(|ghost| ghost.mark != *mark),
            Deed::Calm(mark) => if *mark == mind.tag.tick {
                mind.tag.twin = None;
            },
            Deed::Copied(mark) => if *mark == mind.tag.tick {
                mind.tag.copied = false;
            },
            Deed::Regret(mark) => if *mark == mind.tag.mark {
                mind.tag.regret = None;
            },
            Deed::Act => Kit::tell(self.p.act.as_ref(), &list.join(","), deeds),
        }
    }

    fn face<N>(&self, tag: &str) -> Option<Part<N>> {
        if let Some(icon) = self.known(tag).filter(|one| one.value == tag).and_then(|one| one.icon.clone()) {
            return Some(sign("ot-tg-face", icon));
        }
        if self.p.is("color") {
            return swatch(tag).map(|dot| sign("ot-tg-face", dot));
        }
        if self.has("faces") {
            let name = if self.p.is("email") { tag.split('@').next().unwrap_or_default() } else { tag };
            return Some(part("span", "ot-tg-face ot-tg-who").set("aria-hidden", "true").say(initials(&name.replace(['.', '_', '-'], " "))));
        }
        match self.p.kind.as_deref()? {
            "url" | "domain" => Some(sign("ot-tg-face", icons::globe())),
            "phone" => Some(sign("ot-tg-face", icons::phone())),
            "date" => Some(sign("ot-tg-face", icons::calendar())),
            _ => None,
        }
    }

    fn tint(&self, tag: &str) -> Option<&'static str> {
        if let Some(color) = noted(&self.p.tones, tag).and_then(Choose::<Color>::choose) {
            return Some(hue(color));
        }
        let key = tag.split_once(':').filter(|_| self.p.is("pair")).map_or(tag, |(key, _)| key);
        (self.has("auto_tones") || self.has("faces")).then(|| hue(Color::from_text(&key.to_lowercase())))
    }

    fn words_of<N>(&self, tag: &str) -> Vec<Part<N>> {
        match tag.split_once(':').filter(|_| self.p.is("pair")) {
            Some((key, value)) => vec![part("span", "ot-tg-key").say(key.trim()), part("span", "ot-tg-text").say(value.trim())],
            None => vec![part("span", "ot-tg-text").say(self.shown(tag))],
        }
    }

    fn chip<N>(&self, mood: &Mood, list: &[String], at: usize, tag: &str) -> Part<N> {
        let fault = noted(&self.p.wrong, tag).map(str::to_string).or_else(|| self.has("loose").then(|| self.fault(tag)).flatten());
        let waits = self.p.pending.iter().flat_map(Strs::iter).any(|one| one == tag);
        let locked = self.locked(tag);
        let copies = list[..at].iter().filter(|have| *have == tag).count();
        let mut chip = part("span", crate::tw("ot-tg-chip", self.p.chip_class.as_deref()))
            .key(format!("t{copies} {tag}"))
            .put("data-hue", self.tint(tag).map(Into::into))
            .when(fault.is_some(), "data-bad", "true")
            .when(locked, "data-fixed", "true")
            .when(mood.seen.iter().any(|seen| seen == tag), "data-still", "true")
            .when(mood.picked.contains(&at) || (mood.armed && at + 1 == list.len()), "data-picked", "true")
            .when(mood.drag == Some(at), "data-drag", "true")
            .when(mood.twin.as_deref() == Some(tag), "data-twin", if mood.shakes % 2 == 0 { "even" } else { "odd" })
            .put("title", fault.clone());
        if let Some((_, text)) = mood.edit.as_ref().filter(|(edit, _)| *edit == at) {
            let size = text.chars().count().clamp(3, 40);
            let input = part("input", "ot-tg-edit")
                .set("id", format!("{}-edit", self.id)).set("type", "text").set("form", "").set("value", text.clone()).set("size", size.to_string())
                .set("aria-label", format!("Edit {tag}")).set("autocomplete", "off").set("spellcheck", "false")
                .on("input", Act::Tag(Deed::EditType)).on("keydown", Act::Tag(Deed::EditKey)).on("focusout", Act::Tag(Deed::EditDone)).on("click", Act::Tag(Deed::Blank(mood.typed.clone())));
            return chip.set("data-edit", "true").add(input);
        }
        if self.has("sortable") && !self.frozen() && !locked && self.p.place.as_deref() == Some("rows") {
            chip = chip.add(sign("ot-tg-grip", icons::grip_vertical()));
        }
        chip = chip.all(if waits { Some(spinner()) } else { self.face(tag) });
        let words = self.words_of(tag);
        let badge = noted(&self.p.badges, tag).map(|badge| part("span", "ot-tg-badge").say(badge));
        if self.frozen() {
            chip = chip.add(part("span", "ot-tg-name").all(words).all(badge));
        } else {
            let mut name = part("button", "ot-tg-name").set("id", self.name_id(at)).set("type", "button").set("tabindex", "-1")
                .set("aria-pressed", mood.picked.contains(&at).to_string())
                .on("click", Act::Tag(Deed::Name(at))).on("keydown", Act::Tag(Deed::NameKey(at)));
            if self.has("editable") && !locked {
                name = name.on("dblclick", Act::Tag(Deed::Edit(at)));
            }
            chip = chip.add(name.all(words).all(badge));
            if self.has("sortable") && !locked {
                chip = chip.set("data-sort", "true").on("pointerdown", Act::Tag(Deed::Grab(at))).on("pointerover", Act::Tag(Deed::Over(at)));
            }
        }
        if locked {
            return chip.add(sign("ot-tg-lock", icons::lock()));
        }
        if self.has("readonly") || self.p.lock.is_some() {
            return chip;
        }
        chip.add(button("ot-tg-x", Act::Tag(Deed::Drop(at))).set("aria-label", format!("Remove {}", self.shown(tag))).when(self.has("disabled"), "disabled", "").add(Kid::Draw(icons::x().to_string())))
    }

    fn chips<N>(&self, mood: &Mood, list: &[String]) -> Vec<Part<N>> {
        let most = whole(self.p.shown).filter(|_| !mood.all).unwrap_or(usize::MAX);
        let mut out: Vec<Part<N>> = list.iter().enumerate().take(most).map(|(at, tag)| self.chip(mood, list, at, tag)).collect();
        for ghost in mood.gone.iter().filter(|ghost| ghost.at < most) {
            let gone = part("span", crate::tw("ot-tg-chip", self.p.chip_class.as_deref())).key(format!("g{} {} {}", ghost.mark, ghost.at, ghost.tag)).set("data-gone", "true").set("aria-hidden", "true")
                .put("data-hue", self.tint(&ghost.tag).map(Into::into)).all(self.face(&ghost.tag)).add(part("span", "ot-tg-name").all(self.words_of(&ghost.tag)));
            out.insert(ghost.at.min(out.len()), gone);
        }
        if list.is_empty() {
            out.push(part("span", crate::tw("ot-tg-chip", self.p.chip_class.as_deref())).key("sample").set("hidden", "").set("aria-hidden", "true"));
        }
        if whole(self.p.shown).is_some_and(|most| list.len() > most) {
            let more = if mood.all { "Show less".into() } else { format!("+{} more", list.len() - most) };
            out.push(button("ot-tg-more", Act::Tag(Deed::Fold)).key("more").set("aria-expanded", mood.all.to_string()).say(more));
        }
        out
    }

    fn typing<N>(&self, mood: &Mood, list: &[String], lines: &[Line], told: bool, bad: bool) -> Part<N> {
        let full = self.full(list);
        let open = mood.open && !mood.shut && !lines.is_empty();
        let held = if !list.is_empty() && (self.p.lock.is_some() || self.has("readonly")) { String::new() } else if full { "Limit reached".to_string() } else { self.p.placeholder.clone().unwrap_or_else(|| "Add a tag…".into()) };
        let mode = match self.p.kind.as_deref() {
            Some("email") => Some("email"),
            Some("url" | "domain") => Some("url"),
            Some("phone") => Some("tel"),
            Some("number") => Some("decimal"),
            _ => None,
        };
        let mut input = part("input", crate::tw("ot-tg-in", self.p.input_class.as_deref()))
            .set("id", self.id.clone()).set("type", "text").set("form", "").set("value", mood.typed.clone()).set("placeholder", held)
            .when(self.has("disabled"), "disabled", "").when(full || self.has("readonly") || self.p.lock.is_some(), "readonly", "")
            .set("enterkeyhint", "done").set("autocomplete", "off").set("autocapitalize", "off").set("spellcheck", "false")
            .put("inputmode", mode.map(Into::into))
            .when(self.p.label.is_none(), "aria-label", "Add a tag")
            .when(told, "aria-describedby", &format!("{}-hint", self.id))
            .when(bad, "aria-invalid", "true");
        if self.lists() {
            input = input.set("role", "combobox").set("aria-autocomplete", "list").set("aria-expanded", open.to_string()).set("aria-controls", format!("{}-list", self.id))
                .put("aria-activedescendant", mood.spot.filter(|_| open).map(|at| format!("{}-o{at}", self.id)));
        }
        if !self.frozen() {
            input = input.on("input", Act::Tag(Deed::Type)).on("keydown", Act::Tag(Deed::Key)).on("paste", Act::Tag(Deed::Paste));
        }
        input.main = true;
        let ghost = self.rest(mood, lines).filter(|_| open || self.lists()).map(|rest| part("span", "ot-tg-ghost").set("aria-hidden", "true").add(part("span", "").say(mood.typed.clone())).say(rest));
        part("span", "ot-tg-type").key("type").all(ghost).add(input)
    }

    fn tools<N>(&self, mood: &Mood, list: &[String]) -> Option<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        let tool = |act: Deed, name: &str, icon: String| button("ot-tg-tool", Act::Tag(act)).set("aria-label", name).set("title", name).add(Kid::Draw(icon));
        let live = !self.frozen();
        if let ([at], true) = (&mood.picked[..], live && self.has("sortable")) {
            let (before, after) = if self.p.place.as_deref() == Some("rows") {
                (("Move up", icons::chevron_up()), ("Move down", icons::chevron_down()))
            } else {
                (("Move left", icons::chevron_left()), ("Move right", icons::chevron_right()))
            };
            out.push(tool(Deed::Step(false), before.0, before.1.to_string()).key("before").set("data-step", "true").when(*at == 0, "disabled", ""));
            out.push(tool(Deed::Step(true), after.0, after.1.to_string()).key("after").set("data-step", "true").when(at + 1 >= list.len(), "disabled", ""));
        }
        if live && self.has("sorts") && list.len() > 1 {
            out.push(tool(Deed::Sort, "Sort from A to Z", icons::arrow_down_a_z().to_string()).key("sort"));
        }
        if self.has("copy") && !list.is_empty() {
            let icon = if mood.copied { icons::check() } else { icons::copy() };
            out.push(tool(Deed::Copy, "Copy all tags", icon.to_string()).key("copy").when(mood.copied, "data-done", "true"));
        }
        if live && self.has("clear") && list.iter().any(|tag| !self.locked(tag)) {
            out.push(tool(Deed::Clear, "Remove all tags", icons::x().to_string()).key("clear"));
        }
        if self.busy() {
            out.push(spinner().key("busy"));
        }
        if let Some(text) = &self.p.action {
            out.push(button("ot-tg-action", Act::Tag(Deed::Act)).key("action").when(!live || list.is_empty(), "disabled", "").say(text.clone()));
        }
        (!out.is_empty()).then(|| part("span", "ot-tg-tools").key("tools").all(out))
    }

    fn line<N>(&self, mood: &Mood, at: usize, line: &Line) -> Part<N> {
        let on = mood.spot == Some(at);
        let row = part("div", "ot-tg-row").set("id", format!("{}-o{at}", self.id)).set("role", "option").set("aria-selected", on.to_string())
            .on("click", Act::Tag(Deed::Pick(at)));
        let row = if on { row } else { row.on("pointermove", Act::Tag(Deed::Peek(at))) };
        match line {
            Line::One(one, spots) => {
                let lit = |(lit, text): (bool, String)| if lit { part("mark", "").say(text) } else { part("span", "").say(text) };
                let words = part("span", "ot-tg-said").all(parts(&one.text, spots).into_iter().map(lit));
                row.key(format!("o {}", one.value))
                    .all(one.icon.clone().map(|icon| sign("ot-tg-face", icon)))
                    .add(words)
                    .all(one.hint.clone().map(|hint| part("span", "ot-tg-hint").say(hint)))
            }
            Line::Make(text) => row.key("make").set("data-make", "true").add(sign("ot-tg-face", icons::plus())).add(part("span", "ot-tg-said").say("Add ").add(part("b", "").say(self.shown(text)))).add(sign("ot-tg-hint", icons::corner_down_left())),
            Line::Mean(text) => row.key("mean").set("data-make", "true").add(part("span", "ot-tg-said").say("Did you mean ").add(part("b", "").say(text.clone())).say("?")),
        }
    }

    fn list<N>(&self, mood: &Mood, live: bool, lines: &[Line], full: bool) -> Part<N> {
        let empty = lines.is_empty() && !full && (self.busy() || (self.p.suggest.is_some() && !mood.typed.trim().is_empty() && (self.has("only") || self.p.empty.is_some())));
        let open = mood.open && !mood.shut && !self.frozen() && (!lines.is_empty() || empty);
        let mut list = part("div", crate::tw("ot-tg-list", self.p.list_class.as_deref())).key("list").set("id", format!("{}-list", self.id)).set("role", "listbox").set("aria-label", "Suggestions").when(open, "data-open", "true");
        if !live {
            return list;
        }
        let mut group: Option<&String> = None;
        for (at, line) in lines.iter().enumerate() {
            if let Line::One(one, _) = line {
                if one.group.is_some() && one.group.as_ref() != group {
                    group = one.group.as_ref();
                    list = list.all(group.map(|name| part("div", "ot-tg-group").key(format!("h {name}")).set("role", "presentation").say(name.clone())));
                }
            }
            list = list.add(self.line(mood, at, line));
        }
        if empty {
            let text = if self.busy() { "Searching…".into() } else { self.p.empty.clone().unwrap_or_else(|| "Nothing found".into()) };
            list = list.add(part("div", "ot-tg-none").key("none").set("role", "option").set("aria-disabled", "true").set("aria-selected", "false").say(text));
        }
        list
    }

    fn quick<N>(&self, list: &[String]) -> Option<Part<N>> {
        let items = self.p.quick.as_ref().filter(|items| !items.0.is_empty())?;
        let one = |(at, one): (usize, &Choice)| {
            let on = list.iter().any(|have| same(have, &one.value));
            let mark = if on { icons::check() } else { icons::plus() };
            button("ot-tg-quick", Act::Tag(Deed::Quick(at))).key(one.value.clone()).set("aria-pressed", on.to_string()).when(self.frozen() || (!on && self.full(list)), "disabled", "")
                .add(sign("ot-tg-face", one.icon.clone().filter(|_| !on).unwrap_or_else(|| Visual::Svg(mark.to_string())))).add(part("span", "").say(one.text.clone()))
        };
        Some(part("div", "ot-tg-quicks").set("role", "group").set("aria-label", "Quick picks").all(items.0.iter().enumerate().map(one)))
    }

    fn said(&self, mind: &Mind, list: &[String]) -> Option<(&'static str, String)> {
        let least = whole(self.p.min).unwrap_or_default();
        let wrong = || if self.has("loose") { list.iter().filter(|tag| self.fault(tag).is_some()).count() } else { 0 };
        if let Some(note) = &mind.tag.note {
            return Some(("bad", note.clone()));
        }
        let given = [("bad", &self.p.error), ("good", &self.p.good), ("warn", &self.p.warn), ("lock", &self.p.lock)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)));
        given.or_else(|| match wrong() {
            0 if mind.tag.touched && !mind.tag.open && list.len() < least => Some(("bad", format!("Add at least {least}"))),
            0 => self.p.hint.clone().map(|hint| ("hint", hint)),
            count => Some(("bad", format!("{} to fix", plural(count, "tag", "tags")))),
        })
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        let Act::Tag(deed) = act else {
            return deeds;
        };
        let free = matches!(deed, Deed::Focus | Deed::In | Deed::Out | Deed::Left(_) | Deed::Copy | Deed::Fold | Deed::Bury(_) | Deed::Calm(_) | Deed::Copied(_) | Deed::Regret(_));
        if !self.frozen() || free {
            self.act_on(mind, value, deed, press, &mut deeds);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.tag);
        let motion = p.animate.as_deref().filter(|name| MOTIONS.contains(name));
        let face = Face { look: &p.look, mark: None, motion, own: None, off: None, box_class: None, radio: false };
        let place = ["below", "above", "rows"].into_iter().find(|name| p.place.as_deref() == Some(name));
        let lines = self.lines(mood, value);
        let said = self.said(mind, value);
        let bad = matches!(said, Some(("bad", _)));
        let mut root = face.root(&self.uid, "ot-tg", mind)
            .put("data-chip", self.paint().map(Into::into))
            .put("data-place", place.map(Into::into))
            .when(self.has("one_line"), "data-line", "true")
            .when(self.has("disabled"), "data-off", "true")
            .when(mood.drag.is_some(), "data-hold", "true")
            .when(mood.shakes > 0 && mood.note.is_some(), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" })
            .on("focusin", Act::Tag(Deed::In)).on("focusout", Act::Tag(Deed::Out));
        if self.has("sortable") {
            root = root.on("pointerup", Act::Tag(Deed::Release));
        }
        let count = p.most().map(|most| format!("{}/{}", value.len(), most)).or_else(|| self.has("counter").then(|| value.len().to_string()));
        if p.label.is_some() || count.is_some() {
            let label = part("label", crate::tw("ot-tg-label", p.label_class.as_deref())).set("for", self.id.clone()).say(p.label.clone().unwrap_or_default())
                .all(self.has("required").then(|| part("span", "ot-tg-star").set("aria-hidden", "true").say("*")))
                .all(self.has("optional").then(|| part("span", "ot-tg-soft").say("Optional")));
            root = root.add(part("div", "ot-tg-top").add(label).all(count.map(|text| part("span", "ot-tg-count").set("aria-live", "polite").when(self.full(value), "data-full", "true").say(text))));
        }
        let chips = self.chips(mood, value);
        let ends = |class, text: &Option<String>| text.clone().map(|text| part("span", class).key(class).set("aria-hidden", "true").say(text));
        let mut well = part("div", crate::tw(&cx(&["ot-tg-box", p.look.radius.map_or("", |radius| radius.class())]), p.box_class.as_deref())).set("role", "group").set("aria-label", p.label.clone().unwrap_or_else(|| "Tags".into()))
            .when(bad, "data-bad", "true")
            .all(p.icon.clone().map(|icon| sign("ot-tg-icon", icon).key("icon")))
            .all(ends("ot-tg-pre", &p.prefix));
        if !self.frozen() {
            well = well.on("click", Act::Tag(Deed::Focus));
        }
        let typing = self.typing(mood, value, &lines, said.is_some(), bad);
        let tail = [ends("ot-tg-suf", &p.suffix), self.tools(mood, value)];
        if place.is_some() {
            let shelf = part("div", "ot-tg-shelf").set("role", "group").set("aria-label", "Added tags").key("shelf").when(value.is_empty() && mood.gone.is_empty(), "data-empty", "true").all(chips);
            well = well.add(typing).all(tail.into_iter().flatten());
            let hold = part("div", "ot-tg-hold").key("hold").add(well).all(self.lists().then(|| self.list(mood, mind.live, &lines, self.full(value))));
            root = if place == Some("above") { root.add(shelf).add(hold) } else { root.add(hold).add(shelf) };
        } else {
            well = well.add(part("span", "ot-tg-flow").key("flow").all(chips).add(typing)).all(tail.into_iter().flatten());
            root = root.add(part("div", "ot-tg-hold").key("hold").add(well).all(self.lists().then(|| self.list(mood, mind.live, &lines, self.full(value)))));
        }
        root = root.all(self.quick(value));
        if let Some(name) = &p.name {
            let hidden = |text: String| part("input", "").set("type", "hidden").set("name", name.clone()).set("value", text);
            root = if self.has("each") { root.all(value.iter().map(|tag| hidden(tag.clone()).key(format!("v {tag}")))) } else { root.add(hidden(value.join(p.join.as_deref().unwrap_or(",")))) };
        }
        if self.has("required") {
            let filled = if value.len() >= whole(p.min).unwrap_or(1).max(1) { "yes" } else { "" };
            root = root.add(part("input", "ot-tg-must").set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true").set("value", filled));
        }
        if let Some(text) = &mood.regret {
            root = root.add(part("div", "ot-tg-regret").key(format!("regret {}", mood.mark)).add(part("span", "").say(text.clone())).add(super::undo_button_for(Act::Tag(Deed::Undo))));
        }
        root = root.all(said.map(|(tone, text)| message(&self.id, tone, &text))).all(slots.kids.into_iter().map(Kid::Own));
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        if self.has("auto_tones") || self.has("faces") || p.tones.is_some() {
            wants.hues.extend(Color::ALL.map(hue));
        }
        let words: Vec<&str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        wants.shape = tag_css::sheet(&words, motion);
        root.add(part("span", "ot-tg-live").set("role", "status").say(mind.said.clone())).add(samples()).add(face.style(&wants, ""))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Tag(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &Vec<String>) -> String {
        value.join("\n")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<String> {
        let mut seen = HashSet::new();
        text.lines().filter(|tag| !tag.is_empty() && (self.has("repeat") || seen.insert(tag.to_string()))).map(str::to_string).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
