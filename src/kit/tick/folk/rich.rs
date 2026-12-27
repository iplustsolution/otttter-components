use super::super::css::Wants;
use super::super::{button, part, plural, sign, undo_button_for, whole, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use super::light::{badge, capital, cut, groups, state, tip, Cut, SEAT};
use super::{person, plus, Avatars, Person};
use crate::kit::face::art::art;
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::many_css::hue;
use crate::kit::search::{closest, parts, rank, Hit};
use crate::kit::tick::folk_css as css;
use crate::kit::{cx, initials, short_hash};
use crate::{icons, Look, Num, Visual};

const LEAVE: u32 = 260;
const REGRET: u32 = 6000;
const TICK: &str = "<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\"><path d=\"M3.6 8.5l2.9 2.9 5.9-6.6\"/></svg>";

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Toggle(usize),
    Type,
    Key,
    Clear,
    Drop(String),
    SeatKey(String),
    Grab(usize),
    Over(usize),
    Release,
    Undo,
    Bury(u32),
    Regret(u32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ghost {
    pub mark: u32,
    pub at: usize,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub typed: String,
    pub spot: Option<usize>,
    pub gone: Vec<Ghost>,
    pub fresh: Vec<String>,
    pub moved: Vec<(String, bool)>,
    pub turn: u32,
    pub drag: Option<usize>,
    pub past: Option<Vec<String>>,
    pub regret: Option<String>,
    pub note: Option<String>,
    pub tick: u32,
    pub mark: u32,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.tick = self.tick.wrapping_add(1);
        self.tick
    }
}

pub struct Kit {
    pub p: Avatars<()>,
    people: Vec<Person>,
    uid: String,
    id: String,
}

impl Kit {
    pub fn start<N>(p: &Avatars<N>) -> Vec<String> {
        let edits = (p.has("removable") || p.has("sortable")) && !p.has("assign");
        match &p.value {
            Some(value) => value.0.clone(),
            None if edits => p.names.iter().flat_map(|names| &names.0).map(|person| person.name.clone()).collect(),
            None => Vec::new(),
        }
    }

    pub fn new<N>(mut p: Avatars<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let mut p = p.bare();
        let people = p.people();
        let id = p.look.id_with("people", uid);
        (Kit { p, people, uid: uid.into(), id }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn crew(&self) -> bool {
        self.has("assign") || self.has("removable") || self.has("sortable")
    }

    fn picks(&self) -> bool {
        self.has("pick") || self.has("single") || self.has("assign")
    }

    fn pop(&self) -> String {
        format!("{}-list", self.id)
    }

    fn find(&self) -> String {
        format!("{}-find", self.id)
    }

    fn seat_id(&self, name: &str) -> String {
        format!("{}-{}", self.id, short_hash(name))
    }

    fn known(&self, name: &str) -> Person {
        self.people.iter().find(|one| one.name == name).cloned().unwrap_or_else(|| person(name))
    }

    pub fn found(&self, typed: &str) -> Vec<(usize, Vec<usize>)> {
        if typed.trim().is_empty() {
            return groups(&self.people).into_iter().flat_map(|(_, some)| some).filter_map(|one| self.people.iter().position(|other| std::ptr::eq(one, other))).map(|at| (at, Vec::new())).collect();
        }
        let hit = |one: &Person| Hit { text: one.name.clone(), note: one.text.clone(), group: one.group.clone(), ..Hit::default() };
        let mut found: Vec<(usize, usize, Vec<usize>)> = self.people.iter().enumerate().filter_map(|(at, one)| rank(&hit(one), typed).map(|(cost, spots)| (cost, at, spots))).collect();
        found.sort_by_key(|(cost, ..)| *cost);
        found.into_iter().map(|(_, at, spots)| (at, spots)).collect()
    }

    pub fn shown(&self, value: &[String]) -> (Vec<String>, usize) {
        let all: Vec<String> = if self.crew() { value.to_vec() } else { self.people.iter().map(|one| one.name.clone()).collect() };
        let most = whole(self.p.max).unwrap_or(all.len()).min(all.len());
        let (first, late) = all.split_at(most);
        let mut out = first.to_vec();
        if !self.crew() {
            out.extend(late.iter().filter(|name| value.contains(name)).cloned());
        }
        let total = whole(self.p.total).unwrap_or(all.len()).max(all.len());
        let rest = total - out.len();
        (out, rest)
    }

    fn commit(&self, mind: &mut Mind, old: &[String], new: Vec<String>, sorry: bool, deeds: &mut Deeds<Vec<String>>) {
        if new == old {
            return;
        }
        let gone: Vec<(usize, String)> = old.iter().enumerate().filter(|(_, name)| !new.contains(name)).map(|(at, name)| (at, name.clone())).collect();
        let come: Vec<String> = new.iter().filter(|name| !old.contains(name)).cloned().collect();
        let mood = &mut mind.folk;
        mood.note = None;
        mood.moved.clear();
        mood.regret = None;
        let before = self.shown(old).0;
        mood.fresh = self.shown(&new).0.into_iter().filter(|name| !before.contains(name)).collect();
        if self.crew() && !gone.is_empty() {
            let mark = mood.next();
            mood.gone.extend(gone.iter().filter(|(_, name)| before.contains(name)).map(|(at, name)| Ghost { mark, at: *at, name: name.clone() }));
            deeds.later.push((LEAVE, Act::Folk(Deed::Bury(mark))));
        }
        mind.live = true;
        let named = |some: &[String]| if let [one] = some { one.clone() } else { plural(some.len(), "person", "people") };
        let left: Vec<String> = gone.iter().map(|(_, name)| name.clone()).collect();
        let (more, less) = if self.crew() { ("Added", "Removed") } else { ("Picked", "Unpicked") };
        mind.said = match (come.is_empty(), left.is_empty()) {
            (false, true) => format!("{more} {}", named(&come)),
            (true, false) => format!("{less} {}", named(&left)),
            (false, false) => format!("Changed to {}", named(&come)),
            _ => "Moved".into(),
        };
        if sorry && !left.is_empty() {
            let mood = &mut mind.folk;
            mood.past = Some(old.to_vec());
            mood.regret = Some(format!("Removed {}", named(&left)));
            let mark = mood.next();
            mood.mark = mark;
            deeds.later.push((REGRET, Act::Folk(Deed::Regret(mark))));
        }
        deeds.tone = Some(if left.is_empty() { 660.0 } else { 440.0 });
        for (tell, names) in [(&self.p.added, come), (&self.p.removed, left)] {
            if let Some(tell) = tell {
                for name in names {
                    let tell = std::rc::Rc::clone(tell);
                    deeds.call(move || tell(name));
                }
            }
        }
        if let Some(tell) = &self.p.change {
            let (tell, all) = (std::rc::Rc::clone(tell), new.clone());
            deeds.call(move || tell(all));
        }
        deeds.value = Some(new);
    }

    fn toggle(&self, mind: &mut Mind, value: &[String], at: usize, deeds: &mut Deeds<Vec<String>>) {
        let Some(name) = self.people.get(at).map(|one| one.name.clone()) else {
            return;
        };
        let on = value.contains(&name);
        let most = whole(self.p.most).unwrap_or(usize::MAX);
        if !on && !self.has("single") && value.len() >= most {
            mind.folk.note = Some(format!("You can pick up to {most}"));
            mind.said = format!("You can pick up to {most}");
            return;
        }
        let new = match (on, self.has("single")) {
            (true, _) => value.iter().filter(|other| **other != name).cloned().collect(),
            (false, true) => vec![name],
            (false, false) if self.crew() => value.iter().cloned().chain([name]).collect(),
            (false, false) => self.people.iter().map(|one| &one.name).filter(|other| **other == name || value.contains(other)).cloned().collect(),
        };
        self.commit(mind, value, new, false, deeds);
    }

    fn drop(&self, mind: &mut Mind, value: &[String], name: &str, deeds: &mut Deeds<Vec<String>>) {
        let Some(at) = value.iter().position(|other| other == name) else {
            return;
        };
        let new: Vec<String> = value.iter().filter(|other| *other != name).cloned().collect();
        let next = new.get(at).or_else(|| new.last()).map(|next| self.seat_id(next));
        deeds.focus = next.or_else(|| self.has("assign").then(|| format!("{}-open", self.id)));
        self.commit(mind, value, new, true, deeds);
    }

    fn shift(&self, mind: &mut Mind, value: &[String], from: usize, to: usize, own: bool, deeds: &mut Deeds<Vec<String>>) -> bool {
        if from == to || from >= value.len() || to >= value.len() {
            return false;
        }
        let mut new = value.to_vec();
        let name = new.remove(from);
        new.insert(to, name.clone());
        self.commit(mind, value, new, false, deeds);
        let ahead = to > from;
        let passed = if ahead { &value[from + 1..=to] } else { &value[to..from] };
        let mood = &mut mind.folk;
        mood.turn = mood.turn.wrapping_add(1);
        mood.moved = passed.iter().map(|other| (other.clone(), !ahead)).chain(own.then(|| (name.clone(), ahead))).collect();
        mind.said = format!("{name} is now {} of {}", to + 1, value.len());
        true
    }

    fn face<N>(&self, one: &Person) -> Part<N> {
        let mut face = part("span", "ot-fk-face").set("data-hue", hue(one.color.or(self.p.look.color).unwrap_or_else(|| one.tint())));
        face = match (&one.icon, one.drawn(self.p.art.as_deref())) {
            (Some(icon), _) => face.add(Kid::from(icon.clone())),
            (None, Some(kind)) => face.add(Kid::Draw(art(&kind, &one.name))),
            _ => face.say(initials(&one.name)),
        };
        face.all(one.src.as_ref().map(|src| part("img", "").set("src", src.clone()).set("alt", "").set("loading", "lazy").set("draggable", "false")))
    }

    fn cover<N>(&self, one: &Person) -> Part<N> {
        part("span", "ot-fk-cover").add(self.face(one).set("aria-hidden", "true"))
    }

    fn tip<N>(&self, one: &Person) -> Part<N> {
        tip(one, false, one.count.map(|count| Num(count).to_string()))
    }

    fn seat<N>(&self, mind: &Mind, value: &[String], at: usize, name: &str) -> Part<N> {
        let mood = &mind.folk;
        let one = self.known(name);
        let class = crate::tw(&cx(&[SEAT, "ot-fk-seat"]), self.p.item_class.as_deref());
        let off = self.has("disabled");
        let mut seat = if self.crew() {
            let mut seat = part("span", class);
            if self.has("sortable") {
                let cover = self.cover(&one);
                let label = format!("{name}, {} of {}", at + 1, value.len());
                let cover = Part { tag: "button", ..cover }.set("type", "button").set("id", self.seat_id(name)).set("aria-label", label).set("aria-roledescription", "sortable person").when(off, "disabled", "").on("keydown", Act::Folk(Deed::SeatKey(name.into())));
                seat = seat.add(cover);
                if !off {
                    seat = seat.set("data-sort", "true").on("pointerdown", Act::Folk(Deed::Grab(at))).on("pointerover", Act::Folk(Deed::Over(at)));
                }
                seat = seat.when(mood.drag == Some(at), "data-held", "true");
            } else {
                seat = seat.set("role", "img").set("aria-label", name).add(self.cover(&one));
            }
            seat = seat.when(one.mark.is_some(), "data-hole", "mark").all(one.mark.as_deref().map(badge)).add(self.tip(&one));
            if !off && (self.has("removable") || self.has("assign")) {
                let label = format!("Remove {name}");
                let cross = button("ot-fk-x", Act::Folk(Deed::Drop(name.into()))).set("aria-label", label).add(Kid::from(Visual::from(icons::x().stroke_width(3.0))));
                seat = if self.has("sortable") {
                    seat.add(cross)
                } else {
                    Part { attrs: seat.attrs.into_iter().filter(|(key, _)| *key != "role" && *key != "aria-label").collect(), ..seat }.add(cross.set("id", self.seat_id(name)))
                };
            }
            seat
        } else {
            let on = value.contains(&one.name);
            let place = self.people.iter().position(|other| other.name == name).unwrap_or_default();
            let mut seat = part("button", class).set("type", "button").set("id", self.seat_id(name)).when(off, "disabled", "");
            if self.picks() {
                seat = seat.set("aria-pressed", on.to_string()).on("click", Act::Folk(Deed::Toggle(place)));
            } else {
                seat = Part { tag: if one.href.is_some() { "a" } else { "span" }, attrs: seat.attrs.into_iter().filter(|(key, _)| *key != "type").collect(), ..seat }.put("href", one.href.clone()).when(one.href.is_none(), "role", "img");
            }
            let hole = on || one.mark.is_some();
            seat = seat.set("aria-label", one.presence().map_or_else(|| name.to_string(), |state| format!("{name}, {}", state.say))).when(hole, "data-hole", "mark").add(self.cover(&one));
            seat.all(if on { Some(part("span", "ot-fk-tick").set("aria-hidden", "true").add(Kid::Draw(TICK.into()))) } else { one.mark.as_deref().map(badge) }).add(self.tip(&one))
        };
        if let Some((_, ahead)) = mood.moved.iter().find(|(other, _)| other == name) {
            seat = seat.set("data-way", if *ahead { "on" } else { "back" }).set("data-turn", if mood.turn % 2 == 0 { "a" } else { "b" });
        }
        seat.when(mood.fresh.iter().any(|other| other == name), "data-new", "true").key(name)
    }

    fn door<N>(&self, value: &[String], rest: usize) -> (Option<Part<N>>, Option<Part<N>>) {
        let opens = |class: &str, label: String| {
            part("button", cx(&[class, "[anchor-name:--ot]"])).set("type", "button").set("id", format!("{}-open", self.id)).set("popovertarget", self.pop()).set("aria-haspopup", "dialog").set("aria-label", label).when(self.has("disabled"), "disabled", "").key("door")
        };
        let bubble = || {
            part("span", crate::tw("inline-flex size-(--fk-s) shrink-0 select-none items-center justify-center rounded-(--fk-c,99px) bg-stone-200 text-[calc(var(--fk-s)*.34)] font-semibold tabular-nums text-stone-700 dark:bg-stone-700 dark:text-stone-100", self.p.more_class.as_deref())).set("dir", "ltr").say(plus(rest))
        };
        let round = |icon: icons::Icon| part("span", "ot-fk-plus").set("aria-hidden", "true").add(Kid::from(Visual::from(icon)));
        if self.has("assign") {
            let say = self.p.placeholder.clone().unwrap_or_else(|| "Assign people".into());
            let empty = value.is_empty().then(|| part("span", "").say(self.p.empty.clone().unwrap_or_else(|| say.clone())));
            let more = (rest > 0).then(|| part("span", SEAT).set("role", "img").set("aria-label", format!("{rest} more")).key("rest").add(bubble()));
            return (more, Some(opens(if empty.is_some() { "ot-fk-door ot-fk-wide" } else { "ot-fk-door" }, say).add(round(icons::user_plus())).all(empty)));
        }
        if self.crew() {
            return ((rest > 0).then(|| part("span", SEAT).set("role", "img").set("aria-label", format!("{rest} more")).key("rest").add(bubble())), None);
        }
        if rest > 0 {
            return (Some(opens(&cx(&[SEAT, "ot-fk-door"]), format!("Show all {} people", self.people.len())).add(bubble())), None);
        }
        (None, self.has("search").then(|| opens("ot-fk-door", "Search people".into()).add(round(icons::search()))))
    }

    fn option<N>(&self, mood: &Mood, value: &[String], place: usize, at: usize, spots: &[usize]) -> Part<N> {
        let one = &self.people[at];
        let name = parts(&one.name, spots).into_iter().map(|(lit, text)| if lit { Kid::Part(part("mark", "").say(text)) } else { Kid::Text(text) });
        let who = part("span", "ot-fk-who").add(part("b", "").all(name)).all(one.text.as_ref().map(|text| part("small", "").say(text.clone())));
        let spot = mood.spot.unwrap_or(usize::MAX) == place;
        let end = state(one).filter(|_| one.count.is_none()).map(|line| Part { tag: "span", ..line }.set("class", "ot-fk-end")).or_else(|| one.count.map(|count| part("span", "ot-fk-end").say(Num(count).to_string())));
        if !self.picks() {
            let row = match &one.href {
                Some(href) => part("a", "ot-fk-opt").set("href", href.clone()),
                None => part("span", "ot-fk-opt"),
            };
            return part("li", "").key(one.name.clone()).add(row.set("id", format!("{}-o{at}", self.id)).when(spot, "data-spot", "true").add(self.cover(one)).add(who).all(end));
        }
        let on = value.contains(&one.name);
        let row = button("ot-fk-opt", Act::Folk(Deed::Toggle(at))).key(one.name.clone()).set("id", format!("{}-o{at}", self.id)).set("role", "option").set("tabindex", "-1").set("aria-selected", on.to_string()).when(spot, "data-spot", "true");
        let row = if self.has("single") { row.set("popovertarget", self.pop()).set("popovertargetaction", "hide") } else { row };
        row.add(self.cover(one)).add(who).all(end).add(part("span", "ot-fk-check").set("aria-hidden", "true").when(self.has("single"), "data-round", "true").add(Kid::Draw(TICK.into())))
    }

    fn panel<N>(&self, mind: &Mind, value: &[String]) -> Part<N> {
        let mood = &mind.folk;
        let title = self.p.label.clone().unwrap_or_else(|| "People".into());
        let lines = self.found(&mood.typed);
        let list = format!("{}-options", self.id);
        let active = mood.spot.and_then(|spot| lines.get(spot)).map(|(at, _)| format!("{}-o{at}", self.id));
        let hint = self.p.placeholder.clone().filter(|_| !self.has("assign")).unwrap_or_else(|| "Find someone…".into());
        let mut input = part("input", "").set("id", self.find()).set("type", "text").set("form", "").set("value", mood.typed.clone()).set("placeholder", hint.clone()).set("aria-label", hint)
            .set("autocomplete", "off").set("spellcheck", "false").set("enterkeyhint", "done").set("autofocus", "")
            .on("input", Act::Folk(Deed::Type)).on("keydown", Act::Folk(Deed::Key));
        if self.picks() {
            input = input.set("role", "combobox").set("aria-expanded", "true").set("aria-autocomplete", "list").set("aria-controls", list.clone()).put("aria-activedescendant", active);
        }
        let find = part("div", "ot-fk-find").add(sign("contents", icons::search())).add(input);
        let mut body = if self.picks() {
            part("div", "ot-fk-options").set("role", "listbox").set("aria-label", title.clone()).when(!self.has("single"), "aria-multiselectable", "true")
        } else {
            part("ul", "ot-fk-options ot-fk-list").set("aria-label", title.clone())
        }
        .set("id", list);
        let spotted = |place: usize, at: usize, spots: &[usize]| self.option(mood, value, place, at, spots);
        let grouped = self.picks() && mood.typed.trim().is_empty() && self.people.iter().any(|one| one.group.is_some());
        if grouped {
            let mut place = 0;
            for (name, some) in groups(&self.people) {
                let rows: Vec<Part<N>> = lines[place..place + some.len()].iter().enumerate().map(|(step, (at, spots))| spotted(place + step, *at, spots)).collect();
                place += some.len();
                body = body.add(part("div", "grid gap-px").set("role", "group").set("aria-label", name.clone().unwrap_or_else(|| "Others".into())).key(format!("group {}", name.clone().unwrap_or_default())).all(name.map(|name| part("div", "ot-fk-head").set("aria-hidden", "true").say(name))).all(rows));
            }
        } else {
            body = body.all(lines.iter().enumerate().map(|(place, (at, spots))| spotted(place, *at, spots)));
        }
        let none = lines.is_empty().then(|| {
            let near = closest(&mood.typed, self.people.iter().map(|one| one.name.as_str()));
            part("p", "ot-fk-none").set("role", "status").say(match near {
                Some(near) => format!("No one called “{}”. Did you mean {near}?", mood.typed.trim()),
                None => format!("No one called “{}”", mood.typed.trim()),
            })
        });
        let foot = self.picks().then(|| {
            let text = match (&mood.note, value.len()) {
                (Some(note), _) => part("span", "ot-fk-note").say(note.clone()),
                (None, 0) => part("span", "").say("No one picked"),
                (None, count) => part("span", "").say(match whole(self.p.most) {
                    Some(most) if !self.has("single") => format!("{count} of {most} picked"),
                    _ => format!("{count} picked"),
                }),
            };
            part("div", "ot-fk-foot").add(text).add(button("ot-ck-tool", Act::Folk(Deed::Clear)).when(value.is_empty(), "disabled", "").say("Clear"))
        });
        part("div", crate::tw(&cx(&["ot-fk-panel", POP_CARD, POP_MOTION, POP_SURFACE]), self.p.panel_class.as_deref()))
            .set("id", self.pop()).set("popover", "auto").set("role", "dialog").set("aria-label", title)
            .add(find).add(body).all(none).all(foot)
    }

    fn act_on(&self, mind: &mut Mind, value: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        match deed {
            Deed::Toggle(at) => self.toggle(mind, value, *at, deeds),
            Deed::Type => {
                mind.folk.typed = press.value.clone();
                mind.folk.note = None;
                mind.folk.spot = (!press.value.trim().is_empty()).then_some(0);
            }
            Deed::Key => {
                let lines = self.found(&mind.folk.typed);
                let last = lines.len().saturating_sub(1);
                match press.key.as_str() {
                    "ArrowDown" if !lines.is_empty() => mind.folk.spot = Some(mind.folk.spot.map_or(0, |spot| if spot >= last { 0 } else { spot + 1 })),
                    "ArrowUp" if !lines.is_empty() => mind.folk.spot = Some(mind.folk.spot.filter(|spot| *spot > 0).map_or(last, |spot| spot - 1)),
                    "Enter" if self.picks() => {
                        if let Some((at, _)) = mind.folk.spot.and_then(|spot| lines.get(spot)) {
                            self.toggle(mind, value, *at, deeds);
                            mind.folk.typed.clear();
                            mind.folk.spot = self.found("").iter().position(|(other, _)| other == at);
                        }
                    }
                    _ => {}
                }
                if let Some((at, _)) = mind.folk.spot.and_then(|spot| lines.get(spot)).filter(|_| press.key.starts_with("Arrow")) {
                    mind.said = self.people[*at].name.clone();
                }
            }
            Deed::Clear => {
                self.commit(mind, value, Vec::new(), self.crew(), deeds);
                deeds.focus = Some(self.find());
            }
            Deed::Drop(name) => self.drop(mind, value, name, deeds),
            Deed::SeatKey(name) => {
                let Some(at) = value.iter().position(|other| other == name) else {
                    return;
                };
                let to = match press.key.as_str() {
                    "ArrowLeft" | "ArrowUp" => at.saturating_sub(1),
                    "ArrowRight" | "ArrowDown" => at + 1,
                    "Home" => 0,
                    "End" => value.len() - 1,
                    "Delete" | "Backspace" if self.has("removable") || self.has("assign") => return self.drop(mind, value, name, deeds),
                    _ => return,
                };
                if self.shift(mind, value, at, to, true, deeds) {
                    deeds.focus = Some(self.seat_id(name));
                }
            }
            Deed::Grab(at) => {
                if press.button == 0 {
                    mind.folk.drag = Some(*at);
                }
            }
            Deed::Over(at) => {
                if let Some(from) = mind.folk.drag {
                    if press.buttons == 0 {
                        mind.folk.drag = None;
                    } else if self.shift(mind, value, from, *at, false, deeds) {
                        mind.folk.drag = Some(*at);
                    }
                }
            }
            Deed::Release => mind.folk.drag = None,
            Deed::Undo => {
                if let Some(past) = mind.folk.past.take() {
                    self.commit(mind, value, past, false, deeds);
                    mind.folk.gone.clear();
                    mind.said = "Back again".into();
                }
            }
            Deed::Bury(mark) => mind.folk.gone.retain(|ghost| ghost.mark != *mark),
            Deed::Regret(mark) => {
                if *mark == mind.folk.mark {
                    mind.folk.regret = None;
                }
            }
        }
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        if let Act::Folk(deed) = act {
            if !self.has("disabled") || matches!(deed, Deed::Type | Deed::Bury(_) | Deed::Regret(_) | Deed::Release) {
                self.act_on(mind, value, deed, press, &mut deeds);
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.folk);
        let (class, mine) = cut(&p.look, p.look.size, &Cut { first: true, spread: p.has("spread"), lift: p.has("lift"), stacked: true });
        let look = Look { class: mine, ..p.look.clone() };
        let face = Face { look: &look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let side = class.split_whitespace().filter(|word| word.starts_with("[--fk-s:") || word.starts_with("[--fk-c:")).collect::<Vec<_>>().join(" ");
        let mut root = face.root(&self.uid, &cx(&["ot-fk ot-fk-rich isolate", &side]), mind)
            .set("role", "group").set("aria-label", p.label.clone().unwrap_or_else(|| capital(p.word("people")))).put("id", p.look.id.clone())
            .when(self.has("below"), "data-below", "true")
            .when(self.has("disabled"), "data-off", "true");
        if self.has("sortable") {
            root = root.on("pointerup", Act::Folk(Deed::Release));
        }
        let (names, rest) = self.shown(value);
        let some = !self.crew() && self.picks() && !value.is_empty();
        let mut flow = part("div", cx(&[&class, "ot-fk-flow"])).key("flow").when(some, "data-some", "true").when(mood.drag.is_some(), "data-hold", "true").when(p.busy(), "aria-busy", "true");
        if self.has("sortable") {
            flow = flow.set("data-grab", "true");
        }
        if p.busy() {
            let count = whole(p.max).unwrap_or(4).clamp(1, 12);
            flow = flow.all((0..count).map(|at| part("span", SEAT).key(format!("wait {at}")).add(part("span", "ot-fk-cover").add(part("span", "block size-full animate-pulse rounded-[inherit] bg-stone-300 motion-reduce:animate-none dark:bg-stone-700")))));
            return root.add(flow).add(self.sheet(&face));
        }
        let mut seats: Vec<Part<N>> = names.iter().enumerate().map(|(at, name)| self.seat(mind, value, at, name)).collect();
        for ghost in &mood.gone {
            let one = self.known(&ghost.name);
            let seat = part("span", SEAT).key(format!("gone {} {}", ghost.mark, ghost.name)).set("data-gone", "true").set("aria-hidden", "true").add(self.cover(&one));
            seats.insert(ghost.at.min(seats.len()), seat);
        }
        let (more, door) = self.door(value, rest);
        let empty = seats.is_empty() && more.is_none();
        flow = flow.when(empty, "hidden", "").all(seats).all(more);
        root = root.add(flow).all(door);
        if !self.has("assign") && self.crew() && value.is_empty() && mood.gone.is_empty() {
            root = root.add(part("span", "ot-fk-regret").key("empty").say(p.empty.clone().unwrap_or_else(|| "No one yet".into())));
        }
        if let Some(text) = &mood.regret {
            root = root.add(part("span", "ot-fk-regret").key(format!("regret {}", mood.mark)).add(part("span", "").say(text.clone())).add(undo_button_for(Act::Folk(Deed::Undo))));
        }
        root = root.all(slots.kids.into_iter().map(Kid::Own));
        if self.has("assign") || !self.crew() {
            root = root.add(self.panel(mind, value).key("panel"));
        }
        if let Some(name) = &p.name {
            root = root.add(part("input", "").key("value").set("type", "hidden").set("name", name.clone()).set("value", value.join(",")));
        }
        root.add(part("span", "ot-fk-pill").key("pill").set("aria-hidden", "true"))
            .add(part("span", "ot-fk-live").key("live").set("role", "status").say(mind.said.clone()))
            .add(self.sheet(&face))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &Vec<String>) -> String {
        value.join("\n")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<String> {
        let known = |name: &str| self.people.is_empty() || self.people.iter().any(|one| one.name == name);
        text.lines().filter(|name| !name.is_empty() && known(name)).map(str::to_string).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

impl Kit {
    fn sheet<N>(&self, face: &Face<'_>) -> Part<N> {
        let mut wants = Wants::new(&self.p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues.extend(self.people.iter().map(|one| hue(one.color.or(self.p.look.color).unwrap_or_else(|| one.tint()))));
        if self.crew() {
            wants.hues.extend(crate::Color::ALL.map(hue));
        }
        wants.hues.sort_unstable();
        wants.hues.dedup();
        let marks = self.people.iter().any(|one| one.mark.is_some());
        wants.shape = [css::TIP, css::LIST, css::PANEL, css::RICH, if marks { css::MARK } else { "" }].concat();
        face.style(&wants, "")
    }
}
