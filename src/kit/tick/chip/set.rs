use std::rc::Rc;

use otttter_icon::Icon;

use super::super::css::OUTER;
use super::super::{button, part, plural, sign, whole, Act, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use super::menu::{clause, Board, Field, Fields, Kind};
use super::{chip_css, level, shape, skins, Deed, Ghost, Mood, Snap, CHIP, MAIN, OFF, OFF_BAR, PRESS, QUIET, REGRET, RING, SIZES, SKINS, TICKED};
use crate::kit::display::label_paint;
use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::many_css::hue;
use crate::kit::{cx, number, Chip, FOCUS_RING};
use crate::{icons, Choose, Color, Look, Num, Radius, Strs, Variant, Visual};

const FONT: [f64; 5] = [12.0, 12.0, 14.0, 14.0, 16.0];
const GAPS: [f64; 5] = [4.0, 6.0, 6.0, 8.0, 8.0];
const ICONS: [f64; 5] = [12.0, 14.0, 16.0, 18.0, 20.0];
const CROSSES: [f64; 5] = [12.0, 14.0, 14.0, 16.0, 18.0];
const SPACE: f64 = 8.0;
const WIDEST: f64 = 1700.0;
const GHOST: &str = "border border-transparent text-stone-600 dark:text-stone-300";
const CARD: &str = "h-auto w-full items-start justify-start whitespace-normal rounded-2xl p-3.5 text-left gap-3";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChipItem {
    pub value: String,
    pub text: String,
    pub icon: Option<Visual>,
    pub image: Option<String>,
    pub avatar: Option<String>,
    pub status: Option<String>,
    pub swatch: Option<String>,
    pub hint: Option<String>,
    pub count: Option<f64>,
    pub color: Option<Color>,
    pub off: bool,
    pub fixed: bool,
}

pub fn chipitem(text: impl Into<String>) -> ChipItem {
    let text = text.into();
    ChipItem { value: text.clone(), text, ..ChipItem::default() }
}

impl ChipItem {
    pub fn value(self, value: impl Into<String>) -> ChipItem {
        ChipItem { value: value.into(), ..self }
    }

    pub fn icon(self, icon: impl Into<Visual>) -> ChipItem {
        ChipItem { icon: Some(icon.into()), ..self }
    }

    pub fn image(self, src: impl Into<String>) -> ChipItem {
        ChipItem { image: Some(src.into()), ..self }
    }

    pub fn avatar(self, who: impl Into<String>) -> ChipItem {
        ChipItem { avatar: Some(who.into()), ..self }
    }

    pub fn status(self, status: impl Into<String>) -> ChipItem {
        ChipItem { status: Some(status.into()), ..self }
    }

    pub fn swatch(self, code: impl Into<String>) -> ChipItem {
        ChipItem { swatch: Some(code.into()), ..self }
    }

    pub fn hint(self, hint: impl Into<String>) -> ChipItem {
        ChipItem { hint: Some(hint.into()), ..self }
    }

    pub fn count(self, count: impl Into<Num>) -> ChipItem {
        ChipItem { count: Some(count.into().get()), ..self }
    }

    pub fn color(self, color: impl Choose<Color>) -> ChipItem {
        ChipItem { color: color.choose(), ..self }
    }

    pub fn off(self) -> ChipItem {
        ChipItem { off: true, ..self }
    }

    pub fn fixed(self) -> ChipItem {
        ChipItem { fixed: true, ..self }
    }
}

pub trait Chipped {
    fn chipped(self) -> ChipItem;
}

impl Chipped for ChipItem {
    fn chipped(self) -> ChipItem {
        self
    }
}

impl Chipped for &str {
    fn chipped(self) -> ChipItem {
        chipitem(self)
    }
}

impl Chipped for String {
    fn chipped(self) -> ChipItem {
        chipitem(self)
    }
}

impl Chipped for &String {
    fn chipped(self) -> ChipItem {
        chipitem(self.as_str())
    }
}

impl<T: Into<String>> Chipped for (Icon, T) {
    fn chipped(self) -> ChipItem {
        chipitem(self.1).icon(self.0)
    }
}

macro_rules! counted {
    ($($n:ty),*) => {$(
        impl Chipped for (&str, $n) {
            fn chipped(self) -> ChipItem {
                chipitem(self.0).count(self.1)
            }
        }
        impl Chipped for (String, $n) {
            fn chipped(self) -> ChipItem {
                chipitem(self.0).count(self.1)
            }
        }
        impl<T: Into<String>> Chipped for (Icon, T, $n) {
            fn chipped(self) -> ChipItem {
                chipitem(self.1).icon(self.0).count(self.2)
            }
        }
    )*};
}
counted!(i32, i64, u32, u64, usize, f64);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChipItems(pub Vec<ChipItem>);

impl<C: Chipped, const N: usize> From<[C; N]> for ChipItems {
    fn from(items: [C; N]) -> ChipItems {
        ChipItems(items.into_iter().map(Chipped::chipped).collect())
    }
}

impl<C: Chipped> From<Vec<C>> for ChipItems {
    fn from(items: Vec<C>) -> ChipItems {
        ChipItems(items.into_iter().map(Chipped::chipped).collect())
    }
}

impl<C: Chipped + Clone> From<&[C]> for ChipItems {
    fn from(items: &[C]) -> ChipItems {
        ChipItems(items.iter().cloned().map(Chipped::chipped).collect())
    }
}

impl<C: Chipped + Clone> From<&Vec<C>> for ChipItems {
    fn from(items: &Vec<C>) -> ChipItems {
        items.as_slice().into()
    }
}

props! {
    Chips [
        "multiple", "clear", "scroll", "sortable", "suggest", "cards", "bar", "glide", "close", "undo", "required", "disabled", "readonly", "loading", "counter", "notick", "center",
        "haptic", "sound", "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal",
    ] {
        label: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        options: ChipItems,
        filters: Fields,
        value: Strs,
        name: String,
        all: String,
        add: String,
        min: Num,
        max: Num,
        show: Num,
        lines: Num,
        empty: String,
        remember: String,
        hotkey: String,
        loading: bool,
        many: bool,
        change: Listed,
        moved: Listed,
        added: Tell,
        removed: Tell,
        act: Tell,
        item_class: String,
        picked_class: String,
        label_class: String,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Chips { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Chips<N> {
    fn bare(self) -> Chips<()> {
        bare!(self: label hint error good warn options filters value name all add min max show lines empty remember hotkey loading many change moved added removed act item_class picked_class label_class)
    }

    pub fn start(&self) -> Vec<String> {
        self.value.clone().unwrap_or_default().0
    }
}

pub struct Kit {
    pub p: Chips<()>,
    uid: String,
    id: String,
}

fn letters(text: &str) -> f64 {
    let wide = |c: char| match c {
        'i' | 'l' | 'j' | 't' | 'f' | 'r' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | '(' | ')' | '[' | ']' | ' ' | '-' | '/' => 0.36,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.92,
        c if c.is_ascii_uppercase() || c == '&' => 0.7,
        c if (c as u32) > 0x1_F000 => 1.35,
        c if (c as u32) > 0x2E80 => 1.02,
        _ => 0.59,
    };
    text.chars().map(wide).sum()
}

fn rows_for(widths: &[f64], end: f64, wide: f64) -> usize {
    let (mut rows, mut used) = (1, 0.0);
    for width in widths.iter().copied().chain((end > 0.0).then_some(end)) {
        let next = if used == 0.0 { width } else { used + SPACE + width };
        if next > wide && used > 0.0 {
            rows += 1;
            used = width;
        } else {
            used = next;
        }
    }
    rows
}

pub fn need(widths: &[f64], end: f64, lines: usize) -> f64 {
    let (mut low, mut high) = (0.0, widths.iter().map(|width| width + SPACE).sum::<f64>() + end + 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        let fits = widths.iter().all(|width| *width <= middle) && rows_for(widths, end, middle) <= lines;
        if fits { high = middle } else { low = middle }
    }
    (high - 0.01).ceil()
}

impl Kit {
    pub fn new<N>(mut p: Chips<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = p.bare();
        let id = p.look.id_with("chips", uid);
        (Kit { p, uid: uid.into(), id }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn many(&self) -> bool {
        self.has("multiple") || self.p.many == Some(true)
    }

    fn own(&self) -> bool {
        self.p.options.is_none() && self.p.filters.is_none()
    }

    fn live(&self) -> bool {
        !self.has("disabled") && !self.has("readonly")
    }

    fn busy(&self) -> bool {
        self.has("loading") || self.p.loading == Some(true)
    }

    fn suggests(&self) -> bool {
        self.has("suggest") || self.has("cards")
    }

    fn fields(&self) -> &[Field] {
        self.p.filters.as_ref().map_or(&[], |fields| &fields.0)
    }

    fn board(&self) -> Board<'_> {
        Board { fields: self.fields(), id: &self.id, live: self.live(), hue: self.p.look.color.map(hue), empty: None }
    }

    fn least(&self) -> usize {
        whole(self.p.min).unwrap_or(usize::from(self.has("required")))
    }

    pub fn items(&self, mood: &Mood, value: &[String]) -> Vec<ChipItem> {
        let Some(options) = &self.p.options else {
            return value.iter().map(chipitem).collect();
        };
        let mut all: Vec<ChipItem> = options.0.clone();
        if self.p.add.is_some() {
            for text in mood.made.iter().chain(value) {
                if !all.iter().any(|item| item.value == *text) {
                    all.push(chipitem(text));
                }
            }
        }
        all.retain(|item| !mood.dropped.contains(&item.value));
        if !mood.order.is_empty() {
            all.sort_by_key(|item| mood.order.iter().position(|value| *value == item.value).unwrap_or(usize::MAX));
        }
        all
    }

    fn stop(&self, at: usize) -> String {
        format!("{}-c{at}", self.id)
    }

    fn commit(&self, mind: &mut Mind, value: &[String], next: Vec<String>, deeds: &mut Deeds<Vec<String>>) {
        mind.live = true;
        mind.chip.note = None;
        if next == value {
            return;
        }
        deeds.tone = Some(if next.len() < value.len() { 440.0 } else { 660.0 });
        if let Some(change) = &self.p.change {
            let (change, all) = (Rc::clone(change), next.clone());
            deeds.call(move || change(all));
        }
        deeds.value = Some(next);
    }

    fn tell(tell: Option<&Tell>, text: &str, deeds: &mut Deeds<Vec<String>>) {
        if let Some(tell) = tell {
            let (tell, text) = (Rc::clone(tell), text.to_string());
            deeds.call(move || tell(text));
        }
    }

    fn refuse(&self, mind: &mut Mind, why: String, deeds: &mut Deeds<Vec<String>>) {
        mind.live = true;
        mind.said.clone_from(&why);
        mind.chip.note = Some(why);
        mind.chip.shakes = mind.chip.shakes.wrapping_add(1);
        deeds.tone = Some(220.0);
    }

    fn press(&self, mind: &mut Mind, value: &[String], at: usize, deeds: &mut Deeds<Vec<String>>) {
        let items = self.items(&mind.chip, value);
        let Some(item) = items.get(at).filter(|item| !item.off) else { return };
        mind.chip.spot = at + usize::from(self.p.all.is_some());
        if self.suggests() {
            mind.said = item.text.clone();
            Kit::tell(self.p.act.as_ref(), &item.value, deeds);
            return;
        }
        if self.own() {
            return;
        }
        let on = value.contains(&item.value);
        let most = whole(self.p.max).unwrap_or(usize::MAX);
        let next = match (self.many(), on) {
            (_, true) if value.len() <= self.least() => {
                if self.many() {
                    self.refuse(mind, format!("Keep at least {}", self.least()), deeds);
                }
                return;
            }
            (true, false) if value.len() >= most => return self.refuse(mind, format!("You can pick up to {most}"), deeds),
            (true, true) => value.iter().filter(|one| **one != item.value).cloned().collect(),
            (true, false) => value.iter().cloned().chain([item.value.clone()]).collect(),
            (false, true) => Vec::new(),
            (false, false) => vec![item.value.clone()],
        };
        mind.said.clear();
        self.commit(mind, value, next, deeds);
    }

    fn snap(&self, mind: &mut Mind, value: &[String], said: String, deeds: &mut Deeds<Vec<String>>) {
        if self.has("undo") {
            let mood = &mut mind.chip;
            mood.before = Some(Snap { list: value.to_vec(), order: mood.order.clone(), dropped: mood.dropped.clone() });
            mood.regret = Some(said.clone());
            let mark = mood.next();
            deeds.later.push((REGRET, Act::Chip(Deed::Regret(mark))));
        }
        mind.said = said;
    }

    fn remove(&self, mind: &mut Mind, value: &[String], at: usize, deeds: &mut Deeds<Vec<String>>) {
        if self.p.filters.is_some() {
            let Some(gone) = value.get(at) else { return };
            self.snap(mind, value, format!("Removed {}", clause(gone).field), deeds);
            Kit::tell(self.p.removed.as_ref(), gone, deeds);
            let next: Vec<String> = value.iter().enumerate().filter(|(place, _)| *place != at).map(|(_, one)| one.clone()).collect();
            deeds.focus = Some(format!("{}-add", self.id));
            return self.commit(mind, value, next, deeds);
        }
        let items = self.items(&mind.chip, value);
        let Some(item) = items.get(at).filter(|item| !item.fixed && !item.off) else { return };
        self.snap(mind, value, format!("Removed {}", item.text), deeds);
        let next = value.iter().filter(|one| **one != item.value).cloned().collect();
        let mood = &mut mind.chip;
        if !self.own() {
            mood.dropped.push(item.value.clone());
        }
        mood.mark = mood.mark.wrapping_add(u32::from(!self.has("undo")));
        mood.ghosts.push(Ghost { mark: mood.mark, at, value: item.value.clone() });
        deeds.later.push((super::LEAVE, Act::Chip(Deed::Bury(mood.mark))));
        let left = items.len() - 1;
        mood.spot = at.min(left.saturating_sub(1)) + usize::from(self.p.all.is_some());
        deeds.focus = (left > 0).then(|| self.stop(mood.spot));
        Kit::tell(self.p.removed.as_ref(), &item.value, deeds);
        self.commit(mind, value, next, deeds);
    }

    fn shift(&self, mind: &mut Mind, value: &[String], from: usize, to: usize, deeds: &mut Deeds<Vec<String>>) -> bool {
        let mut items = self.items(&mind.chip, value);
        if from == to || from >= items.len() || to >= items.len() || items[from].fixed || items[to].fixed {
            return false;
        }
        let item = items.remove(from);
        mind.said = format!("{} is now {} of {}", item.text, to + 1, items.len() + 1);
        mind.chip.nudge = Some((item.value.clone(), to > from));
        items.insert(to, item);
        let order: Vec<String> = items.into_iter().map(|item| item.value).collect();
        if let Some(moved) = &self.p.moved {
            let (moved, order) = (Rc::clone(moved), order.clone());
            deeds.call(move || moved(order));
        }
        if self.own() {
            self.commit(mind, value, order, deeds);
        } else {
            mind.live = true;
            mind.chip.order = order;
        }
        true
    }

    fn key(&self, mind: &mut Mind, value: &[String], stop: usize, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        let lead = usize::from(self.p.all.is_some());
        let items = self.items(&mind.chip, value);
        let count = items.len() + lead;
        let free = |at: usize| at < lead || items.get(at - lead).is_some_and(|item| !item.off);
        let ahead = matches!(press.key.as_str(), "ArrowRight" | "ArrowDown" | "Home");
        let to = match press.key.as_str() {
            "ArrowRight" | "ArrowDown" => (stop + 1..count).find(|at| free(*at)),
            "ArrowLeft" | "ArrowUp" => (0..stop).rev().find(|at| free(*at)),
            "Home" => (0..count).find(|at| free(*at)),
            "End" => (0..count).rev().find(|at| free(*at)),
            "Backspace" | "Delete" if self.has("close") && stop >= lead => return self.remove(mind, value, stop - lead, deeds),
            "z" if press.command && mind.chip.before.is_some() => return self.undo(mind, value, deeds),
            _ => return,
        };
        let Some(to) = to else { return };
        if press.alt && self.has("sortable") {
            if stop >= lead && to >= lead && self.shift(mind, value, stop - lead, to - lead, deeds) {
                mind.chip.nudge = mind.chip.nudge.take().map(|(name, _)| (name, ahead));
                mind.chip.spot = to;
                deeds.focus = Some(self.stop(to));
            }
            return;
        }
        mind.chip.spot = to;
        deeds.focus = Some(self.stop(to));
    }

    fn undo(&self, mind: &mut Mind, value: &[String], deeds: &mut Deeds<Vec<String>>) {
        if let Some(before) = mind.chip.before.take() {
            mind.chip.regret = None;
            mind.chip.order = before.order;
            mind.chip.dropped = before.dropped;
            mind.chip.ghosts.clear();
            self.commit(mind, value, before.list, deeds);
            mind.said = "Put back".into();
            deeds.focus = Some(if self.p.filters.is_some() { format!("{}-add", self.id) } else { self.stop(mind.chip.spot) });
        }
    }

    fn write(&self, mind: &mut Mind, value: &[String], stay: bool, deeds: &mut Deeds<Vec<String>>) {
        let Some(typed) = mind.chip.text.take() else { return };
        let text = typed.trim().to_string();
        if stay {
            mind.chip.text = Some(String::new());
        }
        if text.is_empty() {
            return;
        }
        if self.items(&mind.chip, value).iter().any(|item| item.text.to_lowercase() == text.to_lowercase()) {
            if stay {
                mind.chip.text = Some(typed);
            }
            return self.refuse(mind, format!("{text} is already there"), deeds);
        }
        if (self.own() || self.many()) && value.len() >= whole(self.p.max).unwrap_or(usize::MAX) {
            return self.refuse(mind, format!("You can add up to {}", whole(self.p.max).unwrap_or_default()), deeds);
        }
        Kit::tell(self.p.added.as_ref(), &text, deeds);
        let next = if self.own() || self.many() { value.iter().cloned().chain([text.clone()]).collect() } else { vec![text.clone()] };
        if !self.own() {
            mind.chip.dropped.retain(|gone| *gone != text);
            mind.chip.made.push(text.clone());
        }
        mind.said = format!("Added {text}");
        self.commit(mind, value, next, deeds);
    }

    fn parts(&self, value: &[String]) -> Vec<String> {
        let one = |(at, text): (usize, &String)| {
            let held = clause(text);
            let field = self.fields().iter().find(|field| field.name == held.field);
            let mut out = Vec::new();
            if self.fields().len() > 1 {
                out.push(format!("f{at}"));
            }
            out.push(format!("o{at}"));
            if field.map_or(true, |field| field.kind != Kind::Flag) {
                out.push(format!("v{at}"));
            }
            out
        };
        value.iter().enumerate().flat_map(one).chain(["add".to_string()]).collect()
    }

    fn act_on(&self, mind: &mut Mind, value: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        match deed {
            Deed::Focus => deeds.focus = Some(if self.p.filters.is_some() { format!("{}-add", self.id) } else { self.stop(mind.chip.spot) }),
            Deed::Press(at) => {
                if !std::mem::take(&mut mind.chip.moved) {
                    self.press(mind, value, *at, deeds);
                }
            }
            Deed::Clear => {
                mind.chip.spot = 0;
                if self.own() || self.p.filters.is_some() {
                    self.snap(mind, value, "Cleared".into(), deeds);
                } else {
                    mind.said = "Cleared".into();
                }
                if self.p.filters.is_some() {
                    deeds.focus = Some(format!("{}-add", self.id));
                } else if self.p.all.is_none() {
                    deeds.focus = Some(self.stop(0));
                }
                self.commit(mind, value, Vec::new(), deeds);
            }
            Deed::Key(stop) => self.key(mind, value, *stop, press, deeds),
            Deed::Step(name) => {
                let all = self.parts(value);
                let at = all.iter().position(|one| one == name).unwrap_or_default();
                let to = match press.key.as_str() {
                    "ArrowRight" => all.get(at + 1),
                    "ArrowLeft" => at.checked_sub(1).and_then(|at| all.get(at)),
                    "Backspace" | "Delete" if name != "add" => {
                        let place = name.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or_default();
                        return self.remove(mind, value, place, deeds);
                    }
                    "Backspace" if !value.is_empty() => return self.remove(mind, value, value.len() - 1, deeds),
                    _ => None,
                };
                deeds.focus = to.map(|name| format!("{}-{name}", self.id));
            }
            Deed::Close(at) => self.remove(mind, value, *at, deeds),
            Deed::Undo => self.undo(mind, value, deeds),
            Deed::Regret(mark) => {
                if *mark == mind.chip.mark {
                    mind.chip.regret = None;
                    mind.chip.before = None;
                }
            }
            Deed::Bury(mark) => mind.chip.ghosts.retain(|ghost| ghost.mark != *mark),
            Deed::Grab(at) => {
                mind.chip.moved = false;
                if press.button == 0 && self.has("sortable") && self.live() {
                    mind.live = true;
                    mind.chip.drag = Some(*at);
                    mind.chip.over = None;
                    mind.chip.loose = false;
                    mind.chip.nudge = None;
                }
            }
            Deed::Over(at) => {
                let Some(from) = mind.chip.drag else { return };
                if press.buttons == 0 {
                    if *at != from && std::mem::replace(&mut mind.chip.loose, true) {
                        mind.chip.drag = None;
                    }
                    return;
                }
                mind.chip.loose = false;
                let name = self.items(&mind.chip, value).get(*at).map(|item| item.value.clone());
                if *at == from {
                    mind.chip.over = None;
                } else if name != mind.chip.over && self.shift(mind, value, from, *at, deeds) {
                    mind.chip.over = name;
                    mind.chip.drag = Some(*at);
                    mind.chip.moved = true;
                    mind.chip.spot = *at + usize::from(self.p.all.is_some());
                }
            }
            Deed::Release => {
                mind.chip.drag = None;
                mind.chip.over = None;
            }
            Deed::Write => {
                mind.live = true;
                mind.chip.text = Some(String::new());
                deeds.focus = Some(format!("{}-new", self.id));
            }
            Deed::Type => mind.chip.text = Some(press.value.clone()),
            Deed::TypeKey => match press.key.as_str() {
                "Enter" => {
                    let dom = mind.chip.text.clone().unwrap_or_default();
                    self.write(mind, value, true, deeds);
                    deeds.focus = Some(format!("{}-new", self.id));
                    if dom.is_empty() {
                        mind.chip.text = None;
                        deeds.focus = Some(format!("{}-write", self.id));
                    }
                }
                "Escape" => {
                    mind.chip.text = None;
                    mind.chip.note = None;
                    deeds.focus = Some(format!("{}-write", self.id));
                }
                _ => {}
            },
            Deed::TypeDone => self.write(mind, value, false, deeds),
            Deed::More => {
                mind.live = true;
                mind.chip.all = !mind.chip.all;
            }
            _ => {
                if let Some(next) = self.board().act(mind, value, deed, press, deeds) {
                    let said = std::mem::take(&mut mind.said);
                    mind.chip.regret = None;
                    self.commit(mind, value, next, deeds);
                    mind.said = said;
                }
            }
        }
    }

    fn dressed(&self, item: &ChipItem) -> Chip<()> {
        let look = Look { color: item.color.or(self.p.look.color), size: self.p.look.size, radius: self.p.look.radius, variant: self.p.look.variant, ..Look::default() };
        Chip {
            look,
            icon: item.icon.clone().or_else(|| (self.has("suggest") && item.image.is_none()).then(|| icons::sparkles().into())),
            image: item.image.clone(),
            avatar: item.avatar.clone(),
            status: item.status.clone(),
            swatch: item.swatch.clone(),
            count: item.count.map(Num),
            ..Chip::default()
        }
    }

    fn class_of(&self, look: &Look, on: bool, plain: bool, live: bool) -> String {
        let look = &Look { radius: look.radius.or(self.has("bar").then_some(Radius::Lg)), words: if on || plain { SKINS.into_iter().filter(|word| self.has(word)).collect() } else { Vec::new() }, ..look.clone() };
        let paint = if plain {
            label_paint(look, look.variant_or(Variant::Soft))
        } else if on && self.has("glide") && !self.many() {
            "border border-transparent ot-cp-lit".into()
        } else if on {
            level(label_paint(look, look.variant_or(Variant::Solid)))
        } else if self.has("bar") {
            OFF_BAR.into()
        } else if look.variant == Some(Variant::Ghost) {
            GHOST.into()
        } else {
            OFF.into()
        };
        let mut class = shape(look, &paint, live);
        if !plain && !self.suggests() && !self.has("notick") && !self.has("bar") {
            class = crate::tw(&class, Some(TICKED));
        }
        if self.has("cards") {
            class = crate::tw(&class, Some(CARD));
        }
        let class = crate::tw(&class, self.p.item_class.as_deref());
        if on { crate::tw(&class, self.p.picked_class.as_deref()) } else { class }
    }

    fn slot<N>(&self, mind: &Mind, value: &[String], at: usize, item: &ChipItem) -> Part<N> {
        let mood = &mind.chip;
        let stop = at + usize::from(self.p.all.is_some());
        let chip = self.dressed(item);
        let plain = self.own();
        let on = !plain && !self.suggests() && value.contains(&item.value);
        let crossed = self.has("close") && !item.fixed && self.live();
        let handles = !plain || self.has("sortable") || crossed;
        let class = self.class_of(&chip.look, on, plain, !crossed && handles && self.live() && !item.off);
        let ticks = !plain && !self.suggests() && !self.has("notick") && !self.has("bar");
        let tag = if handles { "button" } else { "span" };
        let dress = |main: Part<N>| {
            if !handles {
                return main;
            }
            let mut main = main.set("id", self.stop(stop)).set("type", "button").set("tabindex", if stop == mood.spot { "0" } else { "-1" })
                .when(!self.live() || item.off, "disabled", "")
                .when(!plain && !self.suggests(), "aria-pressed", if on { "true" } else { "false" })
                .on("click", Act::Chip(Deed::Press(at))).on("keydown", Act::Chip(Deed::Key(stop)));
            let help = match (self.has("sortable"), crossed) {
                (true, true) => "Alt and an arrow key moves it, Delete removes it",
                (true, false) => "Alt and an arrow key moves it",
                (false, true) => "Delete removes it",
                _ => "",
            };
            main = main.when(!help.is_empty() && self.live(), "aria-description", help);
            main
        };
        let words: Part<N> = if self.has("cards") {
            part("span", "grid min-w-0 gap-0.5").add(part("span", "").say(item.text.clone())).all(item.hint.clone().map(|hint| part("span", "text-[0.86em] font-normal leading-snug opacity-70").say(hint)))
        } else {
            part("span", "truncate").say(item.text.clone())
        };
        let tick = || part("span", "ot-cp-tick").set("aria-hidden", "true").add(Kid::Draw(super::CHECK.into()));
        let lead: Option<Part<N>> = chip.lead().or_else(|| item.color.filter(|_| !plain && !on).map(|color| part("span", super::dot(color)).set("aria-hidden", "true")));
        let mut inner: Vec<Part<N>> = Vec::new();
        let mut rest = vec![words];
        rest.extend(chip.after(!crossed));
        match (ticks, lead) {
            (true, Some(lead)) => {
                inner.push(part("span", "ot-cp-lead").add(lead).add(tick()));
                inner.extend(rest);
            }
            (true, None) => inner.extend([tick(), part("span", "ot-cp-shift").all(rest)]),
            (false, lead) => {
                inner.extend(lead);
                inner.extend(rest);
            }
        }
        let dressed = |main: Part<N>| {
            main.when(on, "data-on", "true").when(item.off, "aria-disabled", "true").put("title", item.hint.clone().filter(|_| !self.has("cards")))
                .put("data-skin", (on || plain).then(|| skins(&self.p.look)).flatten()).put("data-hue", chip.look.color.map(|color| hue(color).into()))
        };
        let pill = if crossed {
            let cross = button(&chip.cross_class(), Act::Chip(Deed::Close(at))).set("tabindex", "-1").set("aria-label", format!("Remove {}", item.text)).set("title", "Remove").add(sign("inline-flex", icons::x()));
            dressed(part("span", class)).add(dress(part(tag, MAIN)).all(inner)).add(cross)
        } else {
            dress(dressed(part(tag, class))).all(inner)
        };
        let nudged = mood.nudge.as_ref().filter(|(name, _)| *name != item.value);
        let mut slot = part("span", if self.has("cards") { "ot-cp-slot grid" } else { "ot-cp-slot" }).key(format!("c {}", item.value))
            .when(mood.drag == Some(at), "data-drag", "true")
            .when(nudged.is_some(), "data-ready", "true")
            .when(item.off, "data-off", "true");
        if self.has("sortable") && self.live() && !item.fixed {
            slot = slot.set("data-sort", "true").on("pointerdown", Act::Chip(Deed::Grab(at))).on("pointerover", Act::Chip(Deed::Over(at)));
        }
        slot.add(pill)
    }

    fn widths(&self, items: &[ChipItem]) -> Vec<f64> {
        let pick = |all: [f64; 5]| self.p.look.pick(all);
        let font = pick(FONT);
        let wide = |item: &ChipItem| {
            let lead = if item.icon.is_some() || item.image.is_some() || item.avatar.is_some() || item.status.is_some() || item.swatch.is_some() || item.color.is_some() { pick(ICONS) + pick(GAPS) } else { 0.0 };
            let count = item.count.map_or(0.0, |count| (letters(&number(count)) * 0.8 + 1.1).max(1.4) * font + pick(GAPS));
            let cross = if self.has("close") { pick(CROSSES) + pick(GAPS) } else { 0.0 };
            ((letters(&item.text) + 2.28) * font + lead + count + cross + 2.0) * 1.03
        };
        self.p.all.iter().map(chipitem).collect::<Vec<_>>().iter().chain(items).map(wide).collect()
    }

    fn fold(&self, items: &[ChipItem], value: &[String]) -> Option<(String, Vec<(usize, String)>)> {
        let lines = whole(self.p.lines).filter(|lines| *lines > 0)?;
        let widths = self.widths(items);
        let lead = usize::from(self.p.all.is_some());
        let more = (letters("+99 more") + 2.28) * self.p.look.pick(FONT) + 2.0;
        let scope = format!(".ot-ck-{}", self.uid);
        let mut css = String::new();
        let mut words = Vec::new();
        let last = (1..widths.len()).find(|count| need(&widths[..count + 1], more, lines) > WIDEST).unwrap_or(widths.len());
        for count in (1..last.min(widths.len())).rev() {
            let upto = if count + 1 == widths.len() { need(&widths, 0.0, lines) } else { need(&widths[..count + 1], more, lines) };
            let from = count + 1;
            css.push_str(&format!("@container ot-cp (max-width:{upto}px){{{scope} .ot-cp-slot:nth-child(n+{from}){{display:none}}{scope} .ot-cp-more{{display:inline-flex}}{scope} .ot-cp-more>[data-left]{{display:none}}{scope} .ot-cp-more>[data-left=\"{count}\"]{{display:inline}}}}"));
            let hidden = &items[count.saturating_sub(lead).min(items.len())..];
            let on = hidden.iter().filter(|item| value.contains(&item.value)).count();
            words.push((count, if on > 0 { format!("+{} more, {on} on", hidden.len()) } else { format!("+{} more", hidden.len()) }));
        }
        Some((css, words))
    }

    fn quiet(&self, more: &str) -> String {
        cx(&[CHIP, self.p.look.pick(SIZES), self.p.look.radius.unwrap_or(if self.has("bar") || self.p.filters.is_some() { Radius::Lg } else { Radius::Full }).class(), QUIET, more])
    }

    fn tool<N>(&self, name: &str, act: Deed, text: &str) -> Part<N> {
        let class = cx(&["ot-cp-tool inline-flex shrink-0 cursor-pointer items-center rounded-full font-medium", self.p.look.pick(["h-6 px-2 text-xs", "h-7 px-2 text-xs", "h-8 px-2.5 text-sm", "h-10 px-3 text-sm", "h-12 px-3.5 text-base"])]);
        button(&class, Act::Chip(act)).set("id", format!("{}-{name}", self.id)).key(name).say(text)
    }

    fn regret<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let undo = || button("ot-cp-small", Act::Chip(Deed::Undo)).set("id", format!("{}-undo", self.id)).say("Undo").add(Kid::Draw(RING.into()));
        mood.regret.as_ref().map(|text| part("span", self.quiet("ot-cp-regret")).key(format!("regret {}", mood.mark)).add(part("span", "truncate").say(text.clone())).add(undo()))
    }

    fn writer<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let text = self.p.add.clone().filter(|_| self.live())?;
        let plus = || sign("inline-flex", icons::plus());
        Some(match &mood.text {
            None => button(&crate::tw(&self.quiet(&cx(&[PRESS, FOCUS_RING, self.p.look.tone().focus])), None), Act::Chip(Deed::Write)).key("write").set("id", format!("{}-write", self.id)).add(plus()).add(part("span", "").say(text)),
            Some(typed) => {
                let input = part("input", "ot-cp-field").set("id", format!("{}-new", self.id)).set("type", "text").set("form", "").set("value", typed.clone()).set("aria-label", text.clone())
                    .set("placeholder", text).set("autocomplete", "off").set("spellcheck", "false").set("enterkeyhint", "done")
                    .on("input", Act::Chip(Deed::Type)).on("keydown", Act::Chip(Deed::TypeKey)).on("focusout", Act::Chip(Deed::TypeDone));
                part("span", self.quiet("ot-cp-writer")).key("writer").add(plus()).add(input)
            }
        })
    }

    fn choices<N>(&self, mind: &Mind, value: &[String]) -> (Part<N>, String) {
        let mood = &mind.chip;
        let items = self.items(mood, value);
        let fold = self.fold(&items, value);
        let folded = fold.is_some() && !mood.all;
        let show = whole(self.p.show).filter(|show| *show < items.len());
        let most = show.filter(|_| !mood.all).unwrap_or(usize::MAX);
        let mut out: Vec<Part<N>> = Vec::new();
        if let Some(all) = &self.p.all {
            let on = value.is_empty();
            let look = Look { color: self.p.look.color, size: self.p.look.size, radius: self.p.look.radius, variant: self.p.look.variant, ..Look::default() };
            let class = self.class_of(&look, on, false, self.live());
            let ticks = !self.has("notick") && !self.has("bar");
            let words = part("span", if ticks { "ot-cp-shift" } else { "" }).say(all.clone());
            let main = part("button", class).set("id", self.stop(0)).set("type", "button").set("tabindex", if mood.spot == 0 { "0" } else { "-1" }).set("aria-pressed", on.to_string())
                .when(!self.live(), "disabled", "").when(on, "data-on", "true").put("data-skin", on.then(|| skins(&self.p.look)).flatten()).put("data-hue", self.p.look.color.map(|color| hue(color).into()))
                .on("click", Act::Chip(Deed::Clear)).on("keydown", Act::Chip(Deed::Key(0)))
                .all(ticks.then(|| part("span", "ot-cp-tick").set("aria-hidden", "true").add(Kid::Draw(super::CHECK.into())))).add(words);
            out.push(part("span", "ot-cp-slot").key("all").add(main));
        }
        out.extend(items.iter().enumerate().take(most).map(|(at, item)| self.slot(mind, value, at, item)));
        let lead = usize::from(self.p.all.is_some());
        for ghost in &mood.ghosts {
            let text = self.p.options.as_ref().and_then(|options| options.0.iter().find(|item| item.value == ghost.value)).cloned().unwrap_or_else(|| chipitem(&ghost.value));
            let chip = self.dressed(&text);
            let class = self.class_of(&chip.look, false, self.own(), false);
            let gone = part("span", "ot-cp-slot").key(format!("g{} {}", ghost.mark, ghost.value)).set("data-gone", "true").set("aria-hidden", "true").add(part("span", class).all(chip.lead()).add(part("span", "").say(text.text)));
            out.insert((ghost.at + lead).min(out.len()), gone);
        }
        let more = |words: Vec<Part<N>>| self.tool("more", Deed::More, "").set("aria-expanded", mood.all.to_string()).all(words);
        let mut css = String::new();
        if let Some((rules, words)) = fold {
            if folded && !words.is_empty() {
                css = rules;
                let mut button = more(words.into_iter().map(|(count, text)| part("span", "").set("data-left", count.to_string()).say(text)).collect());
                button.attrs.iter_mut().filter(|(name, _)| *name == "class").for_each(|(_, class)| *class = class.replace("inline-flex", "ot-cp-more hidden"));
                out.push(button);
            } else if mood.all {
                out.push(more(vec![part("span", "").say("Show less")]));
            }
        } else if let Some(show) = show {
            let text = if mood.all { "Show less".to_string() } else { format!("+{} more", items.len() - show) };
            out.push(more(vec![part("span", "").say(text)]));
        }
        if items.is_empty() && mood.ghosts.is_empty() && !self.busy() {
            out.extend(self.p.empty.clone().map(|text| part("span", self.quiet("")).key("empty").say(text)));
        }
        out.extend(self.writer(mood));
        let flow = if self.has("cards") { "cards" } else if self.has("scroll") { "scroll" } else { "wrap" };
        let glides = self.has("glide") && !self.many() && (self.p.all.is_some() || !value.is_empty());
        let mut rail = part("div", "ot-cp-rail").key("rail").set("role", "group").set("aria-label", self.p.label.clone().unwrap_or_else(|| "Options".into())).set("data-flow", flow)
            .when(self.has("bar"), "data-bar", "true").when(self.has("center"), "data-center", "true").when(mood.drag.is_some(), "data-hold", "true")
            .when(mood.shakes > 0 && mood.note.is_some(), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" });
        if self.busy() && items.is_empty() {
            let bone = |at: usize| part("span", cx(&["inline-block animate-pulse rounded-full bg-stone-900/10 motion-reduce:animate-none dark:bg-white/10", self.p.look.pick(["h-6", "h-7", "h-8", "h-10", "h-12"]), ["w-16", "w-24", "w-20", "w-28", "w-16"][at % 5]]));
            rail = rail.set("aria-busy", "true").all((0..5).map(bone));
        }
        rail = rail.all(out).all(glides.then(|| part("span", "ot-cp-glide").key("glide").set("aria-hidden", "true")));
        (if flow == "scroll" { part("div", "ot-cp-view").key("view").add(rail) } else { rail }, css)
    }

    fn filtering<N>(&self, mind: &Mind, value: &[String]) -> Part<N> {
        let mut rail = part("div", "ot-cp-rail").key("rail").set("role", "group").set("aria-label", self.p.label.clone().unwrap_or_else(|| "Filters".into())).set("data-flow", "wrap");
        let look = Look { class: self.p.item_class.clone(), ..self.p.look.clone() };
        for (at, text) in value.iter().enumerate() {
            let name = clause(text).field;
            let cross = button("", Act::Chip(Deed::Close(at))).set("aria-label", format!("Remove {name}")).set("title", "Remove").add(Kid::Draw(icons::x().to_string()));
            rail = rail.add(part("span", "ot-cp-slot").key(format!("f{at}")).add(self.board().clause(mind, value, at, &look, self.live().then_some(cross))));
        }
        if self.live() && whole(self.p.max).map_or(true, |most| value.len() < most) {
            let text = self.p.add.as_deref().unwrap_or("Filter");
            let class = self.quiet(&cx(&[PRESS, FOCUS_RING, self.p.look.tone().focus]));
            rail = rail.add(self.board().adder(mind, value, class, value.is_empty().then_some(text)));
        }
        rail
    }

    fn note(&self, mind: &Mind) -> Option<(&'static str, String)> {
        if let Some(note) = &mind.chip.note {
            return Some(("bad", note.clone()));
        }
        [("bad", &self.p.error), ("good", &self.p.good), ("warn", &self.p.warn), ("hint", &self.p.hint)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)))
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        if let Act::Chip(deed) = act {
            if self.live() || matches!(deed, Deed::Regret(_) | Deed::Bury(_) | Deed::Shut | Deed::More) {
                self.act_on(mind, value, deed, press, &mut deeds);
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.chip);
        let filters = p.filters.is_some();
        let (rail, own) = if filters { (self.filtering(mind, value), String::new()) } else { self.choices(mind, value) };
        let clears = self.has("clear") && self.live() && !value.is_empty() && value.len() > self.least();
        let mut root = part("div", p.look.finish(&cx(&["ot-cp ot-cp-set", OUTER, &format!("ot-ck-{}", self.uid)]))).set("data-size", p.look.size.name())
            .put("data-hue", p.look.color.map(|color| hue(color).into())).when(mind.live, "data-live", "true").when(self.has("disabled"), "data-off", "true");
        root.main = true;
        if self.has("sortable") {
            root = root.on("pointerup", Act::Chip(Deed::Release));
        }
        if p.label.is_some() || self.has("counter") {
            let picked = match whole(p.max) {
                Some(most) => format!("{}/{most}", value.len()),
                None => value.len().to_string(),
            };
            root = root.add(part("div", "ot-cp-top").key("top").add(part("span", crate::tw("ot-cp-label", p.label_class.as_deref())).set("aria-hidden", "true").say(p.label.clone().unwrap_or_default())).all(self.has("counter").then(|| part("span", "ot-cp-count").add(part("span", "sr-only").say(plural(value.len(), "picked", "picked"))).add(part("span", "").set("aria-hidden", "true").say(picked)))));
        }
        let tail: Vec<Part<N>> = clears.then(|| self.tool("clear", Deed::Clear, "Clear")).into_iter().chain(self.regret(mood)).collect();
        root = root.add(if self.has("scroll") && !filters {
            part("div", "ot-cp-line").key("line").add(rail).all(tail)
        } else {
            rail.all(tail)
        });
        if let Some(name) = &p.name {
            root = root.all(value.iter().map(|one| part("input", "").key(format!("v {one}")).set("type", "hidden").set("name", name.clone()).set("value", one.clone())));
        }
        if self.least() > 0 {
            root = root.add(part("input", "ot-cp-must").key("must").set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true").set("value", if value.len() >= self.least() { "yes" } else { "" }));
        }
        root = root.all(self.note(mind).map(|(tone, text)| part("p", "ot-cp-note").key(format!("{tone} {text}")).set("data-tone", tone).when(tone == "bad", "role", "alert").say(text))).all(slots.kids.into_iter().map(Kid::Own));
        let words: Vec<&str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        let mut hues: Vec<&'static str> = p.look.color.map(hue).into_iter().collect();
        hues.extend(p.options.iter().flat_map(|options| options.0.iter()).filter_map(|item| item.color).map(hue));
        hues.extend(self.fields().iter().flat_map(Field::hues));
        let wants = ["rail", if filters { "menu" } else { "" }, if self.has("scroll") { "scroll" } else { "" }, if self.has("sortable") { "sort" } else { "" }, if self.has("glide") { "glide" } else { "" }];
        let css = chip_css::sheet(&wants, &words, hues) + &own;
        root.add(part("span", "ot-cp-say").key("say").set("role", "status").say(mind.said.clone())).add(part("style", "").key("style").add(Kid::Text(css)))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Chip(Deed::Focus))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &Vec<String>) -> String {
        let rows = |sign: char, all: &[String]| all.iter().map(|one| format!("{sign}{one}")).collect::<Vec<_>>();
        [rows('=', value), rows('>', &mind.chip.order), rows('-', &mind.chip.dropped), rows('+', &mind.chip.made)].concat().join("\n")
    }

    fn load(&self, mind: &mut Mind, text: &str) -> Vec<String> {
        let read = |sign: char| text.lines().filter_map(|line| line.strip_prefix(sign)).map(str::to_string).collect::<Vec<_>>();
        mind.chip.order = read('>');
        mind.chip.dropped = read('-');
        mind.chip.made = read('+');
        read('=')
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

#[macro_export]
macro_rules! chips {
    (@view $p:ident [$($a:tt)*] [$b:expr] $o:tt) => {{
        let __bound = $b;
        $p.many = ::core::option::Option::Some($crate::kit::chip::many(&__bound.get()));
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::chip::set::Kit, $crate::kit::Chips<Node>, $p, move || $crate::kit::chip::give(&__bound.get()), move |__new| __bound.set($crate::kit::chip::take(__new)), __attrs, __chip_ask)
    }};
    (@view $p:ident [$($a:tt)*] [] $o:tt) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state($p.start());
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::chip::set::Kit, $crate::kit::Chips<Node>, $p, move || __own.get(), move |__new| __own.set(__new), __attrs, __chip_ask)
    }};
    ([$($x:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start chips Chips; options: [$($x)*] $(, $($t)*)?) };
    ($l:literal, [$($x:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start chips Chips; label: $l, options: [$($x)*] $(, $($t)*)?) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start chips Chips; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start chips Chips; $($t)*) };
}
