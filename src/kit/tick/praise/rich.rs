use std::rc::Rc;

use super::super::{button, part, plural, Act, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use super::item::Voted;
use super::set::{icon, spoken, Cell, Frame};
use super::{brand, css};
use crate::kit::entry::Tell;
use crate::kit::{Avatar, Testimonials};
use crate::{icons, Look, Size};

const FAR: f64 = 48.0;
const SLIP: f64 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Vote(&'static str, String),
    Pick(usize),
    Next,
    Back,
    Halt,
    Turn,
    Key,
    Hold,
    Move,
    Release,
    Drop,
    Topic(String),
    Star(usize),
    Sort(usize),
    Seek,
    Wipe,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub card: usize,
    pub right: bool,
    pub from: f64,
    pub turn: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub query: String,
    pub star: usize,
    pub sort: usize,
    pub halt: bool,
    pub turn: usize,
    pub from: Option<f64>,
    pub pull: f64,
    pub flown: Vec<Flight>,
}

pub struct Kit {
    frame: Frame,
    id: String,
    onpick: Option<Tell>,
    onlike: Option<Voted>,
    onhelpful: Option<Voted>,
}

impl Kit {
    pub fn new<N>(mut p: Testimonials<N>, uid: &str) -> (Kit, Slots<N>) {
        let id = p.look.id_with("quotes", uid);
        p.look.id = Some(id.clone());
        let kids = std::mem::take(&mut p.kids);
        let (onpick, onlike, onhelpful) = (p.onpick.take(), p.onlike.take(), p.onhelpful.take());
        let mut frame = p.frame();
        if frame.layout == "marquee" {
            frame.layout = "grid";
        }
        (Kit { frame, id, onpick, onlike, onhelpful }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn turns(&self) -> bool {
        matches!(self.frame.layout, "stack" | "spotlight" | "orbit" | "logos")
    }

    fn spot(&self, value: &str) -> usize {
        value.parse::<usize>().unwrap_or(0) % self.frame.items.len().max(1)
    }

    fn topic<'a>(&self, value: &'a str) -> &'a str {
        if self.frame.topics.iter().any(|topic| topic == value) { value } else { "" }
    }

    fn go(&self, mind: &mut Mind, to: usize, aloud: bool, deeds: &mut Deeds<String>) {
        let Some(item) = self.frame.items.get(to) else {
            return;
        };
        mind.praise.turn = mind.praise.turn.wrapping_add(1);
        if aloud {
            mind.said = format!("{}, {} of {}", spoken(item), to + 1, self.frame.items.len());
        }
        deeds.value = Some(to.to_string());
        if let Some(tell) = &self.onpick {
            let (tell, key) = (Rc::clone(tell), self.frame.keys[to].clone());
            deeds.call(move || tell(key));
        }
    }

    fn throw(&self, mind: &mut Mind, at: usize, right: bool, from: f64, aloud: bool, deeds: &mut Deeds<String>) {
        let many = self.frame.items.len();
        if many < 2 {
            return;
        }
        self.go(mind, (at + 1) % many, aloud, deeds);
        let flight = Flight { card: at, right, from, turn: mind.praise.turn };
        mind.praise.flown.retain(|old| old.card != at);
        mind.praise.flown.push(flight);
        if mind.praise.flown.len() > 3 {
            mind.praise.flown.remove(0);
        }
    }

    fn tell_count(&self, mind: &mut Mind, topic: &str) {
        mind.said = self.counted(self.frame.matches(topic, &mind.praise).len());
    }

    fn counted(&self, many: usize) -> String {
        if many == 0 { self.frame.empty.clone() } else { plural(many, &self.frame.units.0, &self.frame.units.1) }
    }

    fn stage<N>(&self, at: usize) -> Part<N> {
        let more: &[&'static str] = &["plain", "center", "hero", "faceless"];
        part("div", "ot-qt-stage").key("stage").all((0..self.frame.items.len()).map(|place| {
            let mut card = self.frame.card::<N>(place, false, more, &[]);
            if self.frame.layout == "logos" {
                card.logo = None;
                card.look.words.retain(|word| *word != "faceless");
            }
            (card.date, card.helpful, card.likes) = (None, None, None);
            card.look.class = Some(crate::kit::cx(&["h-auto", card.look.class.as_deref().unwrap_or_default()]));
            part("div", "")
                .key(self.frame.keys[place].clone())
                .set("id", format!("{}-quote-{place}", self.id))
                .set("role", "tabpanel")
                .set("aria-labelledby", format!("{}-pick-{place}", self.id))
                .when(place == at, "data-on", "")
                .when(place < at, "data-past", "")
                .when(place != at, "inert", "")
                .add(card.draw())
        }))
    }

    fn ring<N>(&self, mood: &Mood) -> Part<N> {
        let run = part("span", "").key(format!("turn {}", mood.turn)).add(Kid::Draw(
            "<svg viewBox=\"0 0 100 100\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.5\" aria-hidden=\"true\"><circle cx=\"50\" cy=\"50\" r=\"48.5\" opacity=\".22\"/><circle class=\"ot-qt-run\" cx=\"50\" cy=\"50\" r=\"48.5\" stroke-linecap=\"round\"/></svg>".into(),
        ));
        part("span", "ot-qt-ring").key("ring").set("aria-hidden", "true").on("animationend", Act::Praise(Deed::Turn)).add(run)
    }

    fn picks<N>(&self, at: usize, mood: &Mood) -> Part<N> {
        let layout = self.frame.layout;
        let picks = self.frame.items.iter().enumerate().map(|(place, item)| {
            let on = place == at;
            let pick = button(if layout == "logos" { "ot-qt-pick" } else { "ot-qt-pick rounded-full" }, Act::Praise(Deed::Pick(place)))
                .key(self.frame.keys[place].clone())
                .set("id", format!("{}-pick-{place}", self.id))
                .set("role", "tab")
                .set("aria-selected", on.to_string())
                .set("aria-controls", format!("{}-quote-{place}", self.id))
                .set("tabindex", if on { "0" } else { "-1" });
            if layout == "logos" {
                let company = item.company.clone().unwrap_or_else(|| item.who());
                return pick.set("data-brand", "").all(brand(item.logo.clone(), Some(&company), "text-lg"));
            }
            let mut avatar: Avatar<N> = Avatar { look: Look { size: Size::Lg, ..Look::default() }, name: Some(item.who()), src: item.src.clone(), art: item.face.clone(), alt: Some(String::new()), ..Avatar::default() };
            let mut face = avatar.view();
            face.main = false;
            let pick = pick.set("data-face", "").set("aria-label", item.who()).add(part("span", "inline-flex").add(face));
            if on && layout == "orbit" { pick.add(self.ring(mood).set("data-in", "")) } else { pick }
        });
        let own = match layout {
            "orbit" => None,
            "logos" => Some(part("span", "ot-qt-ring").key("ring").set("aria-hidden", "true").set("data-line", "").on("animationend", Act::Praise(Deed::Turn)).add(part("i", "ot-qt-run").key(format!("turn {}", mood.turn)))),
            _ => Some(self.ring(mood)),
        };
        part("div", "ot-qt-picks")
            .key("picks")
            .set("role", "tablist")
            .set("aria-label", self.frame.label.clone().unwrap_or_else(|| "Choose a quote".into()))
            .set("data-qt-n", self.frame.items.len().to_string())
            .on("keydown", Act::Praise(Deed::Key))
            .all(picks)
            .all(own)
    }

    fn pause<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let auto = self.frame.has("autoplay") && self.frame.items.len() > 1;
        auto.then(|| button("ot-qt-pause", Act::Praise(Deed::Halt)).key("pause").set("aria-label", if mood.halt { "Play the quotes" } else { "Pause the quotes" }).add(Kid::Draw(if mood.halt { css::PLAY } else { css::PAUSE }.into())))
    }

    fn pile<N>(&self, at: usize, mood: &Mood) -> Part<N> {
        let many = self.frame.items.len();
        let leaves = (0..many).map(|place| {
            let deep = (place + many - at) % many;
            let flight = mood.flown.iter().find(|flight| flight.card == place && deep != 0);
            part("div", "ot-qt-leaf")
                .key(self.frame.keys[place].clone())
                .put("data-d", (deep < 4).then(|| deep.to_string()))
                .when(deep != 0, "inert", "")
                .when(deep == 0 && mood.pull != 0.0, "data-qt-pull", "")
                .put("data-qt-fly", flight.map(|flight| (flight.turn % 2).to_string()))
                .put("data-qt-side", flight.map(|flight| if flight.right { "right".into() } else { "left".into() }))
                .add(self.frame.card::<N>(place, false, &[], &[]).draw())
        });
        let pile = part("div", "ot-qt-pile")
            .key("pile")
            .set("id", format!("{}-pile", self.id))
            .set("role", "group")
            .set("aria-roledescription", "stack of quotes")
            .set("aria-label", self.frame.label.clone().unwrap_or_else(|| "What customers say".into()))
            .set("tabindex", "0")
            .when(mood.pull != 0.0, "data-hold", "")
            .on("pointerdown", Act::Praise(Deed::Hold))
            .on("pointermove", Act::Praise(Deed::Move))
            .on("pointerup", Act::Praise(Deed::Release))
            .on("pointercancel", Act::Praise(Deed::Drop))
            .on("keydown", Act::Praise(Deed::Key))
            .all(leaves);
        let key = |label: &str, look: icons::Icon, deed: Deed| button("ot-qt-key", Act::Praise(deed)).set("aria-label", label).add(icon(look));
        let pace = self.frame.has("autoplay").then(|| part("span", "ot-qt-pace").key("pace").set("aria-hidden", "true").on("animationend", Act::Praise(Deed::Turn)).add(part("i", "ot-qt-run").key(format!("turn {}", mood.turn))));
        let keys = part("div", "ot-qt-keys")
            .key("keys")
            .add(key("Previous quote", icons::arrow_left(), Deed::Back))
            .add(part("span", "ot-qt-tell").set("aria-hidden", "true").say(format!("{} of {many}", at + 1)))
            .add(key("Next quote", icons::arrow_right(), Deed::Next))
            .all(pace)
            .all(self.pause(mood));
        part("div", "ot-qt-deck").key("deck").add(pile).all((many > 1).then_some(keys))
    }

    fn tools<N>(&self, topic: &str, mood: &Mood) -> Option<Part<N>> {
        let frame = &self.frame;
        let chip = |name: &str, text: &str| {
            let many = frame.matches(name, &Mood { sort: 0, ..mood.clone() }).len();
            button("ot-qt-chip", Act::Praise(Deed::Topic(name.into()))).key(format!("topic {name}")).set("aria-pressed", (topic == name).to_string()).say(text).add(part("small", "").say(many.to_string()))
        };
        let chips = (frame.has("filter") || !frame.topics.is_empty()).then(|| part("div", "ot-qt-chips").key("topics").set("role", "group").set("aria-label", "Filter by topic").add(chip("", &frame.all_text)).all(frame.topics.iter().map(|topic| chip(topic, topic))));
        let seek = frame.has("search").then(|| {
            let input = part("input", "").key("box").set("id", format!("{}-seek", self.id)).set("type", "text").set("autocomplete", "off").set("enterkeyhint", "search").set("placeholder", frame.search_text.clone()).set("aria-label", frame.search_text.clone()).set("value", mood.query.clone()).on("input", Act::Praise(Deed::Seek));
            let wipe = (!mood.query.is_empty()).then(|| button("", Act::Praise(Deed::Wipe)).key("wipe").set("aria-label", "Clear the search").add(icon(icons::x())));
            part("div", "ot-qt-seek").key("seek").set("role", "search").add(icon(icons::search())).add(input).all(wipe)
        });
        let ways = frame.sorts();
        let sort = (frame.has("sort") && ways.len() > 1).then(|| {
            let all = ways.into_iter().map(|way| button("", Act::Praise(Deed::Sort(way))).key(format!("sort {way}")).set("aria-pressed", (mood.sort == way).to_string()).say(frame.sort_texts[way].clone()));
            part("div", "ot-qt-sort").key("sort").set("role", "group").set("aria-label", "Order").all(all).add(part("i", "").key("mark").set("aria-hidden", "true"))
        });
        let none = chips.is_none() && seek.is_none() && sort.is_none();
        (!none).then(|| part("div", "ot-qt-tools").key("tools").all(seek).all(sort).all(chips))
    }

    fn finder<N>(&self, value: &str, mood: &Mood, kids: Vec<N>) -> Part<N> {
        let topic = self.topic(value);
        let hits: Vec<String> = mood.query.split_whitespace().map(Into::into).collect();
        let shown = self.frame.matches(topic, mood);
        let busy = !topic.is_empty() || mood.star > 0 || !mood.query.trim().is_empty();
        let mut cells = self.frame.cells(&shown, false, &hits);
        if !busy {
            let many = self.frame.items.len();
            cells.extend(kids.into_iter().enumerate().map(|(at, kid)| Cell { key: format!("own {}", many + at), span: false, tall: false, card: Kid::Own(kid) }));
        }
        let many = cells.len();
        let clear = |name: &str| button("ot-qt-chip", Act::Praise(Deed::Clear)).key(name).add(icon(icons::x())).say(self.frame.clear_text.clone());
        let line = (busy && many > 0).then(|| {
            let star = (mood.star > 0).then(|| part("span", "").say(format!("\u{b7} {}", plural(mood.star, "star", "stars"))));
            part("div", "flex flex-wrap items-center gap-x-2 gap-y-2 text-sm text-stone-600 dark:text-stone-300").key("line").add(part("span", "").say(self.counted(many))).all(star).add(clear("clear"))
        });
        let body = if many == 0 {
            part("div", "ot-qt-none").key("none").add(part("p", "").say(self.frame.empty.clone())).all(busy.then(|| clear("again")))
        } else {
            self.frame.list(cells, true)
        };
        let main = part("div", "grid min-w-0 grid-cols-1 content-start gap-6").key("main").all(self.tools(topic, mood)).all(line).add(body);
        self.frame.room(self.frame.summary(Some(mood)), main)
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Praise(deed) = act else {
            return deeds;
        };
        let (at, many) = (self.spot(value), self.frame.items.len());
        let stack = self.frame.layout == "stack";
        match deed {
            Deed::Vote(name, key) => {
                if let Some(tell) = if *name == "like" { self.onlike.clone() } else { self.onhelpful.clone() } {
                    let (key, on) = (key.clone(), press.checked);
                    deeds.call(move || tell(key, on));
                }
            }
            Deed::Pick(place) => self.go(mind, *place, false, &mut deeds),
            Deed::Turn | Deed::Next if stack => self.throw(mind, at, false, 0.0, *deed == Deed::Next, &mut deeds),
            Deed::Turn | Deed::Next => self.go(mind, (at + 1) % many.max(1), false, &mut deeds),
            Deed::Back => {
                mind.praise.flown.clear();
                self.go(mind, (at + many.max(1) - 1) % many.max(1), true, &mut deeds);
            }
            Deed::Halt => mind.praise.halt = !mind.praise.halt,
            Deed::Key => {
                let last = many.saturating_sub(1);
                let to = match press.key.as_str() {
                    "ArrowRight" | "ArrowDown" => (at + 1) % many.max(1),
                    "ArrowLeft" | "ArrowUp" => (at + many.max(1) - 1) % many.max(1),
                    "Home" => 0,
                    "End" => last,
                    _ => return deeds,
                };
                if stack && press.key == "ArrowRight" {
                    self.throw(mind, at, true, 0.0, true, &mut deeds);
                } else {
                    mind.praise.flown.clear();
                    self.go(mind, to, stack, &mut deeds);
                    if !stack {
                        deeds.focus = Some(format!("{}-pick-{to}", self.id));
                    }
                }
            }
            Deed::Hold => {
                if press.button == 0 && many > 1 {
                    mind.praise.from = Some(press.page.0);
                    mind.praise.pull = 0.0;
                }
            }
            Deed::Move | Deed::Release => {
                let Some(from) = mind.praise.from else {
                    return deeds;
                };
                let pull = (press.page.0 - from).round();
                if *deed == Deed::Release || press.buttons == 0 {
                    mind.praise.from = None;
                    mind.praise.pull = 0.0;
                    if pull.abs() > FAR {
                        self.throw(mind, at, pull > 0.0, pull, true, &mut deeds);
                    }
                } else if pull.abs() > SLIP || mind.praise.pull != 0.0 {
                    mind.praise.pull = pull;
                }
            }
            Deed::Drop => {
                mind.praise.from = None;
                mind.praise.pull = 0.0;
            }
            Deed::Topic(topic) => {
                deeds.value = Some(topic.clone());
                self.tell_count(mind, topic);
            }
            Deed::Star(star) => {
                if mind.praise.star == *star {
                    mind.praise.star = 0;
                } else if self.frame.items.iter().any(|item| item.stars.map(super::item::step) == Some(*star)) {
                    mind.praise.star = *star;
                }
                self.tell_count(mind, self.topic(value));
            }
            Deed::Sort(way) => mind.praise.sort = *way,
            Deed::Seek => {
                mind.praise.query = press.value.clone();
                self.tell_count(mind, self.topic(value));
            }
            Deed::Wipe => {
                mind.praise.query.clear();
                self.tell_count(mind, self.topic(value));
                deeds.focus = Some(format!("{}-seek", self.id));
            }
            Deed::Clear => {
                mind.praise.query.clear();
                mind.praise.star = 0;
                deeds.value = Some(String::new());
                self.tell_count(mind, "");
                deeds.focus = self.frame.has("search").then(|| format!("{}-seek", self.id));
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let mood = &mind.praise;
        let at = self.spot(value);
        let mut root = self.frame.root().all(self.frame.head());
        let mut moving = String::new();
        if self.turns() {
            let pace = self.frame.seconds.unwrap_or(6.0);
            root = root.set("data-qt-pace", format!("{pace}")).when(self.frame.has("autoplay") && self.frame.items.len() > 1, "data-qt-auto", "").when(mood.halt || mood.from.is_some(), "data-halt", "");
            let main = match self.frame.layout {
                "stack" => self.pile(at, mood),
                "orbit" => part("div", "ot-qt-orbit grid gap-8").key("orbit").add(self.stage(at)).add(self.picks(at, mood)),
                _ => part("div", "grid gap-8").key("spot").add(self.stage(at)).add(self.picks(at, mood)),
            };
            let pause = if self.frame.layout == "stack" { None } else { self.pause(mood) };
            root = root.add(self.frame.room(self.frame.summary(None), main)).all(pause.map(|pause| part("div", "-mt-4 flex justify-center").key("pauses").add(pause)));
            if self.frame.layout == "stack" {
                if mood.pull != 0.0 {
                    moving = format!("#{} [data-qt-pull]{{translate:{}px {:.1}px;rotate:{:.2}deg;transition:none}}", self.id, mood.pull, mood.pull.abs() * 0.04, mood.pull * 0.04);
                }
                for flight in &mood.flown {
                    moving.push_str(&format!("#{} [data-qt-fly=\"{}\"][data-qt-side={}]{{--qt-from:{}px}}", self.id, flight.turn % 2, if flight.right { "right" } else { "left" }, flight.from));
                }
            }
        } else {
            root = root.add(self.finder(value, mood, slots.kids));
        }
        let sheet = self.frame.sheet(&root);
        let moves = (self.frame.layout == "stack").then(|| part("style", "").key("moves").say(moving));
        root.add(part("span", "sr-only").key("said").set("role", "status").say(mind.said.clone())).add(sheet).all(moves)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        None
    }

    fn save(&self, _: &Mind, value: &String) -> String {
        value.clone()
    }

    fn load(&self, _: &mut Mind, text: &str) -> String {
        text.into()
    }

    fn feels(&self) -> (bool, bool) {
        (false, false)
    }
}
