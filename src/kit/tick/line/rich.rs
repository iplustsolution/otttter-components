use super::super::{button, part, plural, sign, Act, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use super::draw::{Live, Story};
use super::{Extra, Milestone, Phase, Road, Timeline};
use crate::kit::entry::Tell;
use crate::kit::{cx, FOCUS_RING};
use crate::{icons, Visual};

const FLICK: f64 = 40.0;
const SLIP: f64 = 4.0;
const SLIDE: f64 = 320.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Hold,
    Move,
    Release,
    Drop,
    Key,
    Step(isize),
    Go(usize),
    Play,
    Tick(u32),
    Pick(String),
    Tab(String),
    Find,
    Turn,
    Fresh,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub from: Option<f64>,
    pub pull: f64,
    pub play: bool,
    pub tab: String,
    pub find: String,
    pub turned: bool,
    pub news: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mine {
    pub at: String,
    pub known: Vec<String>,
}

pub struct Kit {
    road: Road,
    id: String,
    tabs: Vec<String>,
    all_text: String,
    fresh_text: String,
    change: Option<Tell>,
    remember: Option<String>,
    ends: (bool, bool),
}

impl Kit {
    pub fn new<N>(mut p: Timeline<N>, uid: &str) -> (Kit, Slots<N>) {
        let filters = p.filter.is_some() || p.look.has("filter");
        let given = p.filter.take().map(|tabs| tabs.0).unwrap_or_default();
        let (all_text, fresh_text) = (p.all_text.take().unwrap_or_else(|| "All".into()), p.fresh_text.take().unwrap_or_else(|| "{n} new".into()));
        let (change, remember) = (p.change.take(), p.remember.take());
        let id = p.look.id_with("timeline", uid);
        let (road, extra) = p.split();
        let mut tabs = given;
        if tabs.is_empty() && filters {
            let kinds = road.items.iter().filter_map(|item| item.kind.clone());
            let kinds: Vec<String> = kinds.collect();
            let all = if kinds.is_empty() { road.items.iter().flat_map(|item| item.tags.clone()).collect() } else { kinds };
            for tab in all {
                if !tabs.contains(&tab) {
                    tabs.push(tab);
                }
            }
        }
        let ends = (extra.aside.is_some(), extra.footer.is_some());
        let kids = extra.kids.into_iter().flatten().chain(extra.rest).collect();
        let panels = extra.aside.into_iter().chain(extra.footer).collect();
        (Kit { road, id, tabs, all_text, fresh_text, change, remember, ends }, Slots { kids, reveal: None, panels })
    }

    fn story(&self) -> bool {
        self.road.layout == "story"
    }

    fn fits(&self, item: &Milestone, tab: &str) -> bool {
        tab.is_empty() || item.kind.as_deref() == Some(tab) || item.tags.iter().any(|tag| tag == tab)
    }

    fn found(&self, item: &Milestone, find: &str) -> bool {
        let find = find.trim().to_lowercase();
        let near = |text: &Option<String>| text.as_deref().is_some_and(|text| text.to_lowercase().contains(&find));
        find.is_empty() || item.title.to_lowercase().contains(&find) || [&item.text, &item.by, &item.kind, &item.place, &item.version, &item.code].into_iter().any(near) || item.tags.iter().any(|tag| tag.to_lowercase().contains(&find))
    }

    pub fn news(&self, value: &Mine) -> Vec<String> {
        if !self.road.has("fresh") {
            return Vec::new();
        }
        self.road.keys.iter().filter(|key| !value.known.contains(key)).cloned().collect()
    }

    pub fn shown(&self, mood: &Mood, value: &Mine) -> Vec<usize> {
        let news = self.news(value);
        let tab = if self.tabs.contains(&mood.tab) { mood.tab.as_str() } else { "" };
        let fits = |at: &usize| {
            let item = &self.road.items[*at];
            self.fits(item, tab) && self.found(item, &mood.find) && !news.contains(&self.road.keys[*at])
        };
        self.road.order(mood.turned).into_iter().filter(fits).collect()
    }

    pub fn spot(&self, shown: &[usize], value: &Mine) -> usize {
        let named = shown.iter().position(|at| self.road.keys[*at] == value.at);
        named.or_else(|| shown.iter().position(|at| self.road.phase(*at) == Phase::Now)).unwrap_or(0)
    }

    fn go(&self, mind: &mut Mind, value: &Mine, to: usize, deeds: &mut Deeds<Mine>) {
        let shown = self.shown(&mind.line, value);
        let Some(at) = shown.get(to) else {
            return;
        };
        let key = self.road.keys[*at].clone();
        if key != value.at {
            mind.said = format!("{}, {} of {}", self.road.items[*at].title, to + 1, shown.len());
            deeds.tone = Some(560.0);
            self.choose(value, key, deeds);
        }
        if mind.line.play {
            self.wait(mind, deeds);
        }
    }

    fn choose(&self, value: &Mine, key: String, deeds: &mut Deeds<Mine>) {
        if let Some(tell) = &self.change {
            let (tell, key) = (std::rc::Rc::clone(tell), key.clone());
            deeds.call(move || tell(key));
        }
        deeds.value = Some(Mine { at: key, known: value.known.clone() });
    }

    fn wait(&self, mind: &mut Mind, deeds: &mut Deeds<Mine>) {
        let stamp = mind.renew();
        deeds.later.push(((self.road.seconds * 1000.0) as u32, Act::Line(Deed::Tick(stamp))));
    }

    fn let_go(&self, mind: &mut Mind, value: &Mine, at: usize, many: usize, deeds: &mut Deeds<Mine>) {
        let pull = std::mem::take(&mut mind.line.pull);
        let held = mind.line.from.take().is_some();
        if held && pull.abs() > FLICK {
            let steps = ((pull.abs() / SLIDE).round() as usize).max(1);
            let to = if pull > 0.0 { at.saturating_sub(steps) } else { (at + steps).min(many.saturating_sub(1)) };
            self.go(mind, value, to, deeds);
        }
    }

    fn act_on(&self, mind: &mut Mind, value: &Mine, deed: &Deed, press: &Press, deeds: &mut Deeds<Mine>) {
        let shown = self.shown(&mind.line, value);
        let (many, at) = (shown.len(), self.spot(&shown, value));
        match deed {
            Deed::Hold => {
                if press.button == 0 {
                    mind.line.from = Some(press.page.0);
                    mind.line.pull = 0.0;
                }
            }
            Deed::Move => {
                if let Some(from) = mind.line.from {
                    let raw = (press.page.0 - from).round();
                    if press.buttons == 0 {
                        self.let_go(mind, value, at, many, deeds);
                    } else if raw.abs() > SLIP || mind.line.pull != 0.0 {
                        let edge = (raw > 0.0 && at == 0) || (raw < 0.0 && at + 1 >= many);
                        mind.line.pull = if edge { (raw * 0.3).round() } else { raw };
                    }
                }
            }
            Deed::Release => self.let_go(mind, value, at, many, deeds),
            Deed::Drop => {
                mind.line.from = None;
                mind.line.pull = 0.0;
            }
            Deed::Key => match press.key.as_str() {
                "ArrowRight" => self.go(mind, value, at + 1, deeds),
                "ArrowLeft" => {
                    if at > 0 {
                        self.go(mind, value, at - 1, deeds);
                    }
                }
                "Home" => self.go(mind, value, 0, deeds),
                "End" => self.go(mind, value, many.saturating_sub(1), deeds),
                _ => {}
            },
            Deed::Step(by) => {
                if let Some(to) = at.checked_add_signed(*by) {
                    self.go(mind, value, to, deeds);
                }
            }
            Deed::Go(to) => self.go(mind, value, *to, deeds),
            Deed::Play => {
                mind.line.play = !mind.line.play;
                mind.said = if mind.line.play { "Playing" } else { "Paused" }.into();
                if mind.line.play {
                    if at + 1 >= many {
                        self.go(mind, value, 0, deeds);
                    } else {
                        self.wait(mind, deeds);
                    }
                } else {
                    mind.renew();
                }
            }
            Deed::Tick(stamp) => {
                if mind.line.play && *stamp == mind.stamp {
                    if mind.line.from.is_some() {
                        self.wait(mind, deeds);
                    } else if at + 1 < many {
                        self.go(mind, value, at + 1, deeds);
                    } else {
                        mind.line.play = false;
                    }
                }
            }
            Deed::Pick(key) => {
                let again = value.at == *key;
                deeds.tone = Some(if again { 420.0 } else { 560.0 });
                self.choose(value, if again { String::new() } else { key.clone() }, deeds);
            }
            Deed::Tab(tab) => {
                mind.line.tab = tab.clone();
                let count = self.shown(&mind.line, value).len();
                mind.said = format!("{}, {}", if tab.is_empty() { &self.all_text } else { tab }, plural(count, "event", "events"));
            }
            Deed::Find => {
                mind.line.find = press.value.clone();
                mind.said = plural(self.shown(&mind.line, value).len(), "event", "events");
            }
            Deed::Turn => {
                mind.line.turned = !mind.line.turned;
                mind.said = self.way(mind.line.turned).into();
            }
            Deed::Fresh => {
                let news = self.news(value);
                mind.said = plural(news.len(), "new event", "new events");
                mind.line.news = news;
                deeds.tone = Some(660.0);
                deeds.value = Some(Mine { at: value.at.clone(), known: self.road.keys.clone() });
            }
        }
    }

    fn way(&self, turned: bool) -> &'static str {
        let shown = self.road.order(turned);
        let when = |at: Option<&usize>| at.and_then(|at| self.road.when(&self.road.items[*at])).map(|when| when.at);
        match (when(shown.first()), when(shown.last())) {
            (Some(first), Some(last)) if first != last => if first > last { "Newest first" } else { "Oldest first" },
            _ => if turned { "Newest first" } else { "Oldest first" },
        }
    }

    fn tools<N>(&self, mind: &Mind, value: &Mine) -> Vec<Part<N>> {
        let (road, mood) = (&self.road, &mind.line);
        let mut row: Vec<Part<N>> = Vec::new();
        if !self.tabs.is_empty() {
            let one = |name: &str, text: &str| {
                let many = road.items.iter().filter(|item| self.fits(item, name)).count();
                button(&cx(&["ot-tl-tab", FOCUS_RING]), Act::Line(Deed::Tab(name.into()))).key(format!("tab {name}")).set("aria-pressed", (mood.tab == name).to_string()).say(text).add(part("small", "").say(many.to_string()))
            };
            row.push(part("div", "ot-tl-tabs").key("tabs").set("role", "group").set("aria-label", "Filter").add(one("", &self.all_text)).all(self.tabs.iter().map(|tab| one(tab, tab))));
        }
        if road.has("search") {
            let input = part("input", "").set("type", "search").set("placeholder", "Search").set("aria-label", "Search the timeline").set("value", mood.find.clone()).on("input", Act::Line(Deed::Find));
            row.push(part("label", "ot-tl-find").key("find").add(sign("contents", icons::search())).add(input));
        }
        if road.has("sortable") {
            row.push(button(&cx(&["ot-tl-tab ot-tl-turn", FOCUS_RING]), Act::Line(Deed::Turn)).key("turn").add(Kid::from(Visual::from(icons::arrow_down_up()))).say(self.way(mood.turned)));
        }
        let mut out: Vec<Part<N>> = Vec::new();
        out.extend((!row.is_empty()).then(|| part("div", "ot-tl-tools").key("tools").all(row)));
        let news = self.news(value).len();
        out.extend((news > 0).then(|| button(&cx(&["ot-tl-fresh", FOCUS_RING]), Act::Line(Deed::Fresh)).key("fresh").add(Kid::from(Visual::from(icons::arrow_up()))).say(self.fresh_text.replace("{n}", &news.to_string()))));
        out
    }
}

impl Engine for Kit {
    type Value = Mine;

    fn act(&self, mind: &mut Mind, value: &Mine, act: &Act, press: &Press) -> Deeds<Mine> {
        let mut deeds = Deeds::default();
        if let Act::Line(deed) = act {
            self.act_on(mind, value, deed, press, &mut deeds);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Mine, slots: Slots<N>) -> Part<N> {
        let mut kids = slots.kids.into_iter();
        let own = self.road.counts.iter().map(|count| kids.by_ref().take(*count).collect()).collect();
        let mut panels = slots.panels.into_iter();
        let aside = if self.ends.0 { panels.next() } else { None };
        let footer = if self.ends.1 { panels.next() } else { None };
        let mood = &mind.line;
        let order = self.shown(mood, value);
        let at = self.spot(&order, value);
        let picked = if self.story() { order.get(at).map(|at| self.road.keys[*at].clone()) } else { Some(value.at.clone()).filter(|at| !at.is_empty()) };
        let story = self.story().then(|| Story { at, pull: mood.pull, pressed: mood.from.is_some(), play: mood.play });
        let live = Live { tools: self.tools(mind, value), order, picked, picks: self.road.has("pick"), news: mood.news.clone(), said: mind.said.clone(), story, id: format!("{}-stage", self.id) };
        self.road.draw(Extra { kids: own, aside, footer, rest: kids.collect() }, Some(live))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &Mine) -> String {
        format!("{}\n{}\n{}", value.at, mind.line.tab, mind.line.turned)
    }

    fn load(&self, mind: &mut Mind, text: &str) -> Mine {
        let mut lines = text.lines();
        let at = lines.next().unwrap_or_default().to_string();
        mind.line.tab = lines.next().unwrap_or_default().into();
        mind.line.turned = lines.next() == Some("true");
        Mine { at, known: self.road.keys.clone() }
    }

    fn feels(&self) -> (bool, bool) {
        (self.road.has("haptic"), self.road.has("sound"))
    }
}
