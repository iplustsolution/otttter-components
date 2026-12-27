use super::super::css::Wants;
use super::super::{button, part, sign, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use super::css;
use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::{cx, short_hash, Cards};
use crate::{icons, Look, Num, Visual};

const FAR: f64 = 90.0;
const SLIP: f64 = 5.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Hold,
    Move,
    Release,
    Go(bool),
    Back,
    Again,
    Key,
    Tab(String),
    Grab(String),
    Over(String),
    Drop,
    Lift(String),
    Place(String),
    Shift(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub from: Option<f64>,
    pub pull: f64,
    pub past: Vec<(usize, bool)>,
    pub tab: String,
    pub drag: Option<String>,
    pub lifted: Option<String>,
    pub slid: bool,
}

pub struct Kit {
    look: Look,
    uid: String,
    id: String,
    keys: Vec<String>,
    groups: Vec<Vec<String>>,
    tabs: Vec<String>,
    space: (f64, f64),
    cols: usize,
    filters: bool,
    label: Option<String>,
    all_text: String,
    yes_text: String,
    no_text: String,
    empty: Option<String>,
    again_text: String,
    list_class: Option<String>,
    remember: Option<String>,
    change: Option<Listed>,
    yes: Option<Tell>,
    no: Option<Tell>,
}

impl Kit {
    pub fn new<N>(mut p: Cards<N>, uid: &str) -> (Kit, Slots<N>) {
        let (keys, groups) = p.names();
        let space = p.space();
        let filters = p.filter.is_some() || p.look.has("filter");
        let mut tabs = p.filter.take().map(|tabs| tabs.0).unwrap_or_default();
        if tabs.is_empty() {
            for group in groups.iter().flatten() {
                if !tabs.contains(group) {
                    tabs.push(group.clone());
                }
            }
        }
        let id = p.look.id_with("cards", uid);
        let kids = std::mem::take(&mut p.kids);
        let cols = p.cols.map(Num::get).filter(|cols| *cols >= 1.0).map_or(6, |cols| cols as usize).min(12);
        let or = |text: Option<String>, usual: &str| text.unwrap_or_else(|| usual.into());
        let kit = Kit {
            uid: uid.into(),
            id,
            keys,
            groups,
            tabs,
            space,
            cols,
            filters,
            label: p.label,
            all_text: or(p.all_text, "All"),
            yes_text: or(p.yes_text, "Yes"),
            no_text: or(p.no_text, "No"),
            empty: p.empty,
            again_text: or(p.again_text, "Start again"),
            list_class: p.list_class,
            remember: p.remember,
            change: p.change,
            yes: p.yes,
            no: p.no,
            look: p.look,
        };
        (kit, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn deck(&self) -> bool {
        self.has("stack")
    }

    fn sorts(&self) -> bool {
        self.has("sortable") && !self.deck()
    }

    pub fn spot(&self, value: &[String]) -> usize {
        let at = value.first().and_then(|at| at.parse::<usize>().ok()).unwrap_or(0);
        if self.has("loop") && !self.keys.is_empty() { at % self.keys.len() } else { at.min(self.keys.len()) }
    }

    pub fn order(&self, value: &[String]) -> Vec<String> {
        if !self.sorts() {
            return self.keys.clone();
        }
        let mut order: Vec<String> = Vec::new();
        for key in value.iter().chain(&self.keys) {
            if self.keys.contains(key) && !order.contains(key) {
                order.push(key.clone());
            }
        }
        order
    }

    fn tab(&self, mood: &Mood, value: &[String]) -> String {
        let tab = if self.sorts() { mood.tab.clone() } else { value.first().cloned().unwrap_or_default() };
        if self.filters && self.tabs.contains(&tab) { tab } else { String::new() }
    }

    fn fits(&self, key: &str, tab: &str) -> bool {
        tab.is_empty() || self.keys.iter().position(|known| known == key).and_then(|at| self.groups.get(at)).is_some_and(|groups| groups.iter().any(|group| group == tab))
    }

    fn grip_id(&self, key: &str) -> String {
        format!("{}-{}", self.id, short_hash(key))
    }

    fn go(&self, mind: &mut Mind, value: &[String], right: bool, deeds: &mut Deeds<Vec<String>>) {
        let (at, many) = (self.spot(value), self.keys.len());
        let Some(key) = self.keys.get(at) else {
            return;
        };
        let next = if self.has("loop") { (at + 1) % many } else { at + 1 };
        mind.card.past.push((at, right));
        deeds.value = Some(vec![next.to_string()]);
        deeds.tone = Some(if right { 660.0 } else { 440.0 });
        mind.said = match (self.has("vote"), self.keys.get(next)) {
            (true, Some(then)) => format!("{key}: {}. Next: {then}", if right { &self.yes_text } else { &self.no_text }),
            (true, None) => format!("{key}: {}. That was the last card", if right { &self.yes_text } else { &self.no_text }),
            (false, Some(then)) => format!("{then}, {} of {many}", next + 1),
            (false, None) => "That was the last card".into(),
        };
        if let Some(tell) = if right { &self.yes } else { &self.no } {
            let (tell, key) = (std::rc::Rc::clone(tell), key.clone());
            deeds.call(move || tell(key));
        }
    }

    fn back(&self, mind: &mut Mind, value: &[String], deeds: &mut Deeds<Vec<String>>) {
        let at = self.spot(value);
        let before = match mind.card.past.pop() {
            Some((before, _)) => before,
            None if at > 0 => at - 1,
            None if self.has("loop") => self.keys.len().saturating_sub(1),
            None => return,
        };
        mind.said = self.keys.get(before).map(|key| format!("Back to {key}, {} of {}", before + 1, self.keys.len())).unwrap_or_default();
        deeds.value = Some(vec![before.to_string()]);
    }

    fn shift(&self, mind: &mut Mind, value: &[String], key: &str, to: &str, deeds: &mut Deeds<Vec<String>>) -> bool {
        let mut order = self.order(value);
        let (Some(from), Some(target)) = (order.iter().position(|one| one == key), order.iter().position(|one| one == to)) else {
            return false;
        };
        if from == target {
            return false;
        }
        let moved = order.remove(from);
        order.insert(target, moved);
        mind.said = format!("{key} is now {} of {}", target + 1, order.len());
        if let Some(tell) = &self.change {
            let (tell, all) = (std::rc::Rc::clone(tell), order.clone());
            deeds.call(move || tell(all));
        }
        deeds.value = Some(order);
        true
    }

    fn act_on(&self, mind: &mut Mind, value: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        match deed {
            Deed::Hold => {
                if press.button == 0 && self.spot(value) < self.keys.len() {
                    mind.card.from = Some(press.page.0);
                    mind.card.pull = 0.0;
                }
            }
            Deed::Move => {
                if let Some(from) = mind.card.from {
                    let pull = (press.page.0 - from).round();
                    if press.buttons == 0 {
                        mind.card.from = None;
                        mind.card.pull = 0.0;
                    } else if pull.abs() > SLIP || mind.card.pull != 0.0 {
                        mind.card.pull = pull;
                    }
                }
            }
            Deed::Release => {
                let pull = mind.card.pull;
                if mind.card.from.take().is_some() && pull.abs() > FAR {
                    self.go(mind, value, pull > 0.0, deeds);
                }
                mind.card.pull = 0.0;
            }
            Deed::Go(right) => self.go(mind, value, *right, deeds),
            Deed::Back => self.back(mind, value, deeds),
            Deed::Again => {
                mind.card.past.clear();
                deeds.value = Some(vec!["0".into()]);
                deeds.focus = Some(format!("{}-room", self.id));
            }
            Deed::Key => match (press.key.as_str(), self.has("vote")) {
                ("ArrowRight", true) => self.go(mind, value, true, deeds),
                ("ArrowLeft", true) => self.go(mind, value, false, deeds),
                ("ArrowRight" | "ArrowDown", false) => self.go(mind, value, false, deeds),
                ("ArrowLeft" | "ArrowUp" | "Backspace", _) => self.back(mind, value, deeds),
                _ => {}
            },
            Deed::Tab(tab) => {
                let count = self.keys.iter().filter(|key| self.fits(key, tab)).count();
                mind.said = format!("{}, {}", if tab.is_empty() { &self.all_text } else { tab }, super::super::plural(count, "card", "cards"));
                mind.card.tab = tab.clone();
                if !self.sorts() {
                    deeds.value = Some(vec![tab.clone()]);
                }
            }
            Deed::Grab(key) => {
                if press.button == 0 {
                    mind.card.drag = Some(key.clone());
                    mind.card.slid = false;
                }
            }
            Deed::Over(key) => {
                if let Some(held) = mind.card.drag.clone() {
                    if press.buttons == 0 {
                        mind.card.drag = None;
                    } else if self.shift(mind, value, &held, key, deeds) {
                        mind.card.slid = true;
                    }
                }
            }
            Deed::Drop => mind.card.drag = None,
            Deed::Lift(key) => {
                let again = mind.card.lifted.as_deref() == Some(key);
                if !std::mem::take(&mut mind.card.slid) {
                    let other = mind.card.lifted.take();
                    if let Some(other) = other.filter(|_| !again) {
                        self.shift(mind, value, &other, key, deeds);
                    } else if !again {
                        mind.said = format!("{key} is picked up. Choose the card whose place it takes, or use the arrow keys");
                        mind.card.lifted = Some(key.clone());
                    }
                }
            }
            Deed::Place(key) => {
                if let Some(held) = mind.card.lifted.clone().filter(|held| held != key) {
                    self.shift(mind, value, &held, key, deeds);
                    mind.card.lifted = None;
                }
            }
            Deed::Shift(key) => {
                let tab = self.tab(&mind.card, value);
                let shown: Vec<String> = self.order(value).into_iter().filter(|key| self.fits(key, &tab)).collect();
                let Some(at) = shown.iter().position(|one| one == key) else {
                    return;
                };
                let to = match press.key.as_str() {
                    "ArrowLeft" | "ArrowUp" => at.checked_sub(1),
                    "ArrowRight" | "ArrowDown" => Some(at + 1),
                    "Home" => Some(0),
                    "End" => shown.len().checked_sub(1),
                    "Escape" => {
                        mind.card.lifted = None;
                        None
                    }
                    _ => None,
                };
                if let Some(to) = to.and_then(|to| shown.get(to)) {
                    if self.shift(mind, value, key, to, deeds) {
                        deeds.focus = Some(self.grip_id(key));
                    }
                }
            }
        }
    }

    fn draw_deck<N>(&self, mind: &Mind, value: &[String], kids: Vec<N>) -> (Vec<Part<N>>, String) {
        let (at, many, mood) = (self.spot(value), self.keys.len(), &mind.card);
        let over = at >= many;
        let held = mood.pull != 0.0;
        let (vote, round) = (self.has("vote"), self.has("loop"));
        let last = mood.past.last().map(|(at, _)| *at);
        let cards = kids.into_iter().enumerate().map(|(place, kid)| {
            let gone = if round { last == Some(place) && place != at } else { place < at };
            let deep = if round { (place + many - at) % many } else { place.wrapping_sub(at) };
            let way = mood.past.iter().rev().find(|(one, _)| *one == place).is_some_and(|(_, right)| *right);
            let top = !gone && deep == 0;
            let marks = (vote && top).then(|| [("right", &self.yes_text), ("left", &self.no_text)].map(|(way, text)| part("span", "ot-cd-mark").set("data-way", way).set("aria-hidden", "true").say(text.clone())));
            part("div", "ot-cd-card")
                .key(self.keys.get(place).cloned().unwrap_or_default())
                .when(gone, "data-out", if way { "right" } else { "left" })
                .put("data-d", (!gone && deep < 4).then(|| deep.to_string()))
                .when(!top, "inert", "")
                .add(Kid::Own(kid))
                .all(marks.into_iter().flatten())
        });
        let mut room = part("div", crate::tw("ot-cd-room", self.list_class.as_deref()))
            .key("room")
            .set("id", format!("{}-room", self.id))
            .set("role", "group")
            .set("aria-roledescription", "card deck")
            .set("aria-label", self.label.clone().unwrap_or_else(|| "Cards".into()))
            .set("tabindex", "0")
            .when(held, "data-hold", "true")
            .when(mood.from.is_some(), "data-press", "true")
            .on("pointerdown", Act::Card(Deed::Hold))
            .on("pointermove", Act::Card(Deed::Move))
            .on("pointerup", Act::Card(Deed::Release))
            .on("pointercancel", Act::Card(Deed::Release))
            .on("keydown", Act::Card(Deed::Key))
            .all(cards);
        if over {
            let text = self.empty.clone().unwrap_or_else(|| "That was the last card".into());
            room = room.add(part("div", "ot-cd-over").key("over").add(part("p", "").say(text)).add(button("", Act::Card(Deed::Again)).say(self.again_text.clone())));
        }
        let key = |way: &'static str, label: &str, icon: icons::Icon, off: bool, deed: Deed| {
            let key = button("ot-cd-key", Act::Card(deed)).set("data-way", way).set("aria-label", label);
            key.when(off, "aria-disabled", "true").add(Kid::from(Visual::from(icon)))
        };
        let first = !round && at == 0;
        let tell = part("span", "ot-cd-tell").set("aria-hidden", "true").say(format!("{} of {many}", (at + 1).min(many)));
        let keys = part("div", "ot-cd-keys").key("keys");
        let keys = if vote {
            keys.add(key("left", &self.no_text, icons::x(), over, Deed::Go(false))).add(key("back", "Undo", icons::undo_2(), first, Deed::Back)).add(key("right", &self.yes_text, icons::heart(), over, Deed::Go(true)))
        } else {
            keys.add(key("back", "Back", icons::arrow_left(), first, Deed::Back)).add(tell).add(key("next", "Next", icons::arrow_right(), over, Deed::Go(false)))
        };
        let mut rules = String::new();
        if held {
            let pull = mood.pull;
            let near = |right: bool| ((if right { pull } else { -pull }) / FAR).clamp(0.0, 1.0);
            rules = format!(
                ".ot-ck-{0} [data-d=\"0\"]{{translate:{pull}px {1:.1}px;rotate:{2:.2}deg;transition:none}}.ot-ck-{0} [data-d=\"0\"] .ot-cd-mark[data-way=right]{{opacity:{3:.2}}}.ot-ck-{0} [data-d=\"0\"] .ot-cd-mark[data-way=left]{{opacity:{4:.2}}}",
                self.uid,
                pull.abs() * 0.05,
                pull * 0.045,
                near(true),
                near(false)
            );
        }
        (vec![room, keys], rules)
    }

    fn draw_moves<N>(&self, mind: &Mind, value: &[String], kids: Vec<N>) -> (Vec<Part<N>>, String) {
        let mood = &mind.card;
        let tab = self.tab(mood, value);
        let shown: Vec<String> = self.order(value).into_iter().filter(|key| self.fits(key, &tab)).collect();
        let count = shown.len();
        let sorts = self.sorts() && !self.has("disabled");
        let mut out = Vec::new();
        if self.filters {
            let one = |name: &str, text: &str| {
                let many = self.keys.iter().filter(|key| self.fits(key, name)).count();
                button("", Act::Card(Deed::Tab(name.into()))).key(format!("tab {name}")).set("aria-pressed", (tab == name).to_string()).say(text).add(part("small", "").say(many.to_string()))
            };
            out.push(part("div", "ot-cd-tabs").key("tabs").set("role", "group").set("aria-label", "Filter").add(one("", &self.all_text)).all(self.tabs.iter().map(|tab| one(tab, tab))).add(part("i", "").key("mark").set("aria-hidden", "true")));
        }
        let rows = kids.into_iter().zip(&self.keys).map(|(kid, key)| {
            let place = shown.iter().position(|one| one == key);
            let held = mood.drag.as_ref() == Some(key) || mood.lifted.as_ref() == Some(key);
            let mut row = part("li", "").key(key.clone()).set("data-at", place.unwrap_or(0).to_string()).when(place.is_none(), "data-out", "true").when(place.is_none(), "inert", "").when(held, "data-held", "true").add(Kid::Own(kid));
            if sorts {
                let label = format!("Move {key}, {} of {count}", place.map_or(0, |at| at + 1));
                let grip = button("ot-cd-grip", Act::Card(Deed::Lift(key.clone()))).set("id", self.grip_id(key)).set("aria-label", label).set("aria-pressed", (mood.lifted.as_ref() == Some(key)).to_string());
                let grip = grip.on("pointerdown", Act::Card(Deed::Grab(key.clone()))).on("keydown", Act::Card(Deed::Shift(key.clone()))).add(sign("contents", icons::grip_vertical()));
                row = row.on("pointerover", Act::Card(Deed::Over(key.clone()))).on("pointerup", Act::Card(Deed::Drop)).add(grip);
                if mood.lifted.is_some() && !held {
                    row = row.on("click", Act::Card(Deed::Place(key.clone())));
                }
            }
            row
        });
        let list = part("ul", crate::tw("ot-cd-list", self.list_class.as_deref())).set("data-cd-set", "moves").set("data-cd-n", count.max(1).to_string()).put("aria-label", self.label.clone()).when(mood.drag.is_some(), "data-grab", "true").all(rows);
        let none = (count == 0).then(|| part("p", "ot-cd-none").key("none").say(self.empty.clone().unwrap_or_else(|| "Nothing here yet".into())));
        out.push(part("div", "ot-cd-room").key("room").when(count == 0, "hidden", "").add(list));
        out.extend(none);
        (out, css::sheet(&["set"]) + &css::columns(count, self.space.0, self.space.1, self.cols))
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        if let Act::Card(deed) = act {
            self.act_on(mind, value, deed, press, &mut deeds);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        let base = cx(&["w-full", if self.deck() { "ot-cd-deck" } else { "ot-cd-moves" }]);
        let face = Face { look: &self.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let mut root = face.root(&self.uid, &base, mind).put("id", self.look.id.clone());
        root.main = true;
        let (parts, rules) = if self.deck() { self.draw_deck(mind, value, slots.kids) } else { self.draw_moves(mind, value, slots.kids) };
        let mut wants = Wants::new(&self.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.shape = if self.deck() { css::DECK } else { css::MOVES }.into();
        let size = format!(".ot-ck-{}{{--cd-min:{}rem;--cd-gap:{}rem}}", self.uid, self.space.0, self.space.1);
        root.all(parts).add(part("span", "sr-only").key("said").set("role", "status").say(mind.said.clone())).add(face.style(&wants, &(size + &rules)).key("style"))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &Vec<String>) -> String {
        value.join("\n")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<String> {
        text.lines().map(Into::into).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
