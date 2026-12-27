use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::face::{act, avatar, rank_look, Pose};
use super::flow::{figures, lane_sort, Aim, Scene};
use super::item::{quick, Deck, KanbanCard, KanbanLane};
use super::live::{cell_key, Deed, Draft, Kit, Mood, What};
use super::view::sized;
use super::{Extra, Seal};
use crate::kit::many_css::hue;
use crate::kit::tick::{button, part, plural, sign, Kid, Part};
use crate::kit::{number, short_hash};
use crate::{icons, Color};

const COPIES: usize = 12;

pub(super) struct Look<'a, N> {
    pub mood: &'a Mood,
    pub deck: Deck,
    pub scene: Scene,
    pub lanes: Vec<KanbanLane>,
    pub sort: Option<String>,
    pub needle: String,
    pub headed: bool,
    pub ways: bool,
    pub puts: RefCell<HashMap<String, N>>,
    pub seal: Seal<'a, N>,
}

fn cell<N>(class: &str) -> Part<N> {
    part("li", format!("ot-kb-cell {class}"))
}

fn fit<N>(card: Part<N>) -> Part<N> {
    part("div", "ot-kb-fit").add(card)
}

impl Kit {
    pub fn draw<N>(&self, mood: &Mood, extra: Extra<N>, seal: Seal<'_, N>) -> Part<N> {
        let deck = self.deck(mood);
        let scene = self.scene(mood, &deck);
        let lanes = self.shown_lanes(mood);
        let headed = self.p.title.is_some() || self.p.text.is_some() || extra.tools.is_some() || ["pro", "search", "filter", "people", "group", "sort", "views", "numbers", "bar"].iter().any(|word| self.has(word));
        let look = Look {
            mood,
            deck,
            scene,
            lanes,
            sort: self.sort(mood),
            needle: self.sieve(mood).find,
            headed,
            ways: !self.can("menu"),
            puts: RefCell::new(extra.puts.into_iter().collect()),
            seal,
        };
        self.root(look, extra.kids, extra.tools, extra.footer, extra.detail)
    }

    pub(super) fn pose<N>(&self, look: &Look<'_, N>, card: &KanbanCard, at: usize, total: usize, col: usize) -> Pose {
        let mood = look.mood;
        let name = |col: usize| look.lanes.get(col).map(|lane| lane.title.clone());
        Pose {
            needle: look.needle.clone(),
            first: at == 0,
            last: at + 1 >= total,
            before: col.checked_sub(1).and_then(name),
            after: name(col + 1),
            open: mood.opened.contains(&card.id),
            voted: mood.voted.contains(&card.id),
            chosen: mood.chosen.contains(&card.id),
            writing: mood.draft.as_ref().filter(|(draft, _)| matches!(draft, Draft::Title(id) if *id == card.id)).filter(|_| mood.panel.is_none()).map(|(_, text)| text.clone()),
            saving: card.has("saving") || self.p.saving.as_ref().is_some_and(|saving| saving.0.contains(&card.id)),
            done: look.lanes.get(col).is_some_and(|lane| lane.has("done")) || card.has("done"),
            bare: false,
            ways: look.ways,
        }
    }

    fn copies<N>(&self, look: &Look<'_, N>, ids: &[String]) -> Vec<Part<N>> {
        ids.iter()
            .take(COPIES)
            .filter_map(|id| look.deck.find(id))
            .map(|card| {
                let col = look.lanes.iter().position(|lane| lane.id == card.lane).unwrap_or(0);
                let pose = Pose { bare: true, writing: None, chosen: false, ..self.pose(look, card, 0, 1, col) };
                self.card(card, &pose, None)
            })
            .collect()
    }

    pub(super) fn pile<N>(&self, look: &Look<'_, N>, ids: &[String]) -> Part<N> {
        let lead: Vec<String> = ids.iter().take(1).cloned().collect();
        let mut out = part("div", "ot-kb-pile").when(ids.len() > 1, "data-many", if ids.len() > 2 { "3" } else { "2" }).all(self.copies(look, &lead));
        if ids.len() > 1 {
            out = out.add(part("span", "ot-kb-sum").say(ids.len().to_string()));
        }
        out
    }

    fn slot<N>(&self, look: &Look<'_, N>, aim: &Aim) -> Option<Part<N>> {
        let drag = look.mood.drag.as_ref().filter(|drag| drag.aim == *aim && !(drag.native && drag.aim == drag.home))?;
        let mut out = cell("ot-kb-slot").key(format!("slot-{}-{}", cell_key(&aim.lane, &aim.group), aim.before.clone().unwrap_or_default())).when(!drag.still, "data-open", "").when(drag.no.is_some(), "data-no", "").on("pointerover", act(Deed::Stay));
        out = if drag.keys {
            out.set("data-keys", "").set("id", format!("{}-slot", self.id)).set("tabindex", "-1")
        } else {
            out.set("aria-hidden", "true")
        };
        Some(out.add(part("div", "ot-kb-fit").all(self.copies(look, &drag.ids).into_iter().map(|card| part("div", "ot-kb-hole").add(card)))))
    }

    fn ghosts<N>(&self, look: &Look<'_, N>, aim: &Aim) -> Vec<Part<N>> {
        let mood = look.mood;
        let mut out: Vec<Part<N>> = Vec::new();
        for (_, stamp, ids) in mood.shut.iter().filter(|(old, ..)| old == aim) {
            out.push(cell("ot-kb-slot").key(format!("shut-{stamp}")).set("data-shut", "").set("aria-hidden", "true").on("pointerover", act(Deed::Stay)).add(part("div", "ot-kb-fit").all(self.copies(look, ids).into_iter().map(|card| part("div", "ot-kb-hole").add(card)))));
        }
        for (at, glider) in mood.glide.iter().enumerate().filter(|(_, glider)| glider.from == *aim) {
            let mark = format!("--{}-s{at}", self.mark());
            out.push(cell("ot-kb-slot").key(format!("glide-{}-{at}", mood.glided)).set("data-shut", "").set("data-from", mark).set("data-at", at.to_string()).set("aria-hidden", "true").add(part("div", "ot-kb-fit").all(self.copies(look, std::slice::from_ref(&glider.id)))));
        }
        out
    }

    pub(super) fn mark(&self) -> String {
        let id: String = self.uid.chars().map(|letter| if letter.is_ascii_alphanumeric() { letter } else { '_' }).collect();
        format!("kb-{id}")
    }

    fn item<N>(&self, look: &Look<'_, N>, card: &Rc<KanbanCard>, at: usize, total: usize, col: usize) -> Part<N> {
        let mood = look.mood;
        let is = |list: &[String]| list.contains(&card.id);
        let held = mood.drag.as_ref().is_some_and(|drag| drag.grip && is(&drag.ids));
        let pose = Pose { bare: held, ..self.pose(look, card, at, total, col) };
        let gliding = mood.glide.iter().any(|glider| glider.id == card.id);
        let away = mood.drag.as_ref().is_some_and(|drag| is(&drag.ids));
        let native = mood.drag.as_ref().is_some_and(|drag| drag.native);
        let own = look.puts.borrow_mut().remove(&card.id);
        let mut out = cell("")
            .key(format!("card-{}", card.id))
            .when(away, if native { "data-dim" } else { "data-away" }, "")
            .when(mood.land.as_ref().is_some_and(|land| is(&land.ids)), "data-land", "")
            .when(mood.land.as_ref().is_some_and(|land| land.ids.first() == Some(&card.id)), "data-goal", "")
            .when(gliding, "data-land", "")
            .when(gliding, "data-open", "")
            .when(is(&mood.shake.1), "data-shake", "")
            .when(is(&mood.flash), "data-flash", "")
            .when(mood.active.as_ref() == Some(&card.id), "data-active", "")
            .when(mood.live && card.has("new"), "data-new", "");
        if own.is_some() || !mood.warm {
            return out.add(fit(self.card(card, &pose, own)));
        }
        let face = format!("{pose:?}{:?}{}", self.p.card_class, self.frozen());
        let made = (look.seal)(format!("c-{}", card.id), face, vec![Rc::clone(card)], &|| self.card(card, &pose, None));
        out = match made {
            Some(node) => out.add(part("div", "ot-kb-fit").add(Kid::Own(node))),
            None => out,
        };
        out
    }

    fn list<N>(&self, look: &Look<'_, N>, row: usize, col: usize) -> Part<N> {
        let mood = look.mood;
        let lane = &look.lanes[col];
        let group = look.scene.groups[row].clone();
        let key = cell_key(&lane.id, &group);
        let cards = &look.scene.cells[row][col].cards;
        let shown = self.shown(mood, &key, cards.len(), look.deck.0.len());
        let spot = |before: Option<String>| Aim { lane: lane.id.clone(), group: group.clone(), before };
        let mut items: Vec<Part<N>> = Vec::with_capacity(shown + 3);
        let mut seen: Vec<Option<String>> = Vec::new();
        let edge = |aim: &Aim| -> Vec<Part<N>> { self.ghosts(look, aim).into_iter().chain(self.slot(look, aim)).collect() };
        let busy = mood.drag.is_some() || !mood.shut.is_empty() || !mood.glide.is_empty();
        for (at, card) in cards.iter().enumerate().take(shown) {
            if busy {
                items.extend(edge(&spot(Some(card.id.clone()))));
                seen.push(Some(card.id.clone()));
            }
            items.push(self.item(look, card, at, cards.len(), col));
        }
        if busy {
            let lost = mood.drag.iter().map(|drag| &drag.aim).chain(mood.shut.iter().map(|(aim, ..)| aim)).chain(mood.glide.iter().map(|glider| &glider.from));
            let mut late: Vec<Aim> = Vec::new();
            for aim in lost.filter(|aim| aim.lane == lane.id && aim.group == group && !seen.contains(&aim.before)) {
                if !late.contains(aim) {
                    late.push(aim.clone());
                }
            }
            items.extend(late.iter().flat_map(edge));
        }
        let moving = mood.drag.as_ref().map_or(0, |drag| cards.iter().filter(|card| drag.ids.contains(&card.id)).count());
        let here = mood.drag.as_ref().is_some_and(|drag| drag.aim.lane == lane.id && drag.aim.group == group);
        if cards.len() == moving && !here {
            let words = lane.empty.clone().or_else(|| self.p.empty.clone()).unwrap_or_else(|| if self.frozen() { "Nothing here".into() } else { "Drop cards here".into() });
            items.push(cell("ot-kb-none").key("none").add(part("p", "").add(sign("ot-kb-ic", icons::inbox())).add(part("span", "").say(words))));
        }
        if shown < cards.len() {
            let step = self.step(cards.len(), look.deck.0.len(), mood.live).min(cards.len() - shown);
            let mut more = button("ot-kb-more", act(Deed::More(key.clone()))).say(format!("Show {step} more")).add(part("span", "sr-only").say(format!(" of {} in {}", cards.len(), lane.title)));
            if self.tall().is_some() && mood.live {
                more = more.set("data-near", "").on("animationstart", act(Deed::More(key.clone())));
            }
            items.push(cell("").key("more").add(more));
        }
        if let Some((draft, text)) = mood.draft.as_ref().filter(|(draft, _)| matches!(draft, Draft::Add(to, into, _) if *to == lane.id && *into == group)) {
            let top = matches!(draft, Draft::Add(_, _, true));
            let form = cell("ot-kb-new-card").key("add").add(self.quick_form(look, draft, text));
            if top {
                items.insert(0, form);
            } else {
                items.push(form);
            }
        }
        let name = if group.is_empty() { lane.title.clone() } else { format!("{}, {group}", lane.title) };
        part("ul", crate::tw("ot-kb-list", None)).set("aria-label", name).on("pointerover", act(Deed::Over(lane.id.clone(), group.clone(), false))).on("dragenter", act(Deed::Over(lane.id.clone(), group.clone(), false))).on("pointerdown", act(Deed::Field(lane.id.clone(), group))).all(items)
    }

    fn quick_form<N>(&self, look: &Look<'_, N>, draft: &Draft, text: &str) -> Part<N> {
        let home = self.draft_box(draft);
        let made = quick(text, &self.people(&look.deck), &self.labels(&look.deck), self.today);
        let marks = made.marks.iter().map(|(kind, name)| {
            let color = match *kind {
                "label" => made.card.labels.iter().find(|label| label.name == *name).map_or(Color::Stone, |label| self.paint(label)),
                "priority" => rank_look(name).1,
                "due" => Color::Sky,
                _ => Color::Stone,
            };
            let chip = part("span", "ot-kb-label").key(format!("{kind}-{name}")).set("data-hue", hue(color));
            match *kind {
                "person" => chip.add(sign("ot-kb-ic", icons::user())).say(name),
                "points" => chip.say(format!("{name} points")),
                "due" => chip.add(sign("ot-kb-ic", icons::calendar())).say(name),
                _ => chip.say(name),
            }
        });
        part("div", "ot-kb-quick")
            .on("pointerdown", act(Deed::Stay))
            .add(
                part("input", "ot-kb-type")
                    .set("id", &home)
                    .set("type", "text")
                    .set("value", text)
                    .set("placeholder", "What needs doing?")
                    .set("aria-label", "New card")
                    .set("aria-describedby", format!("{home}-help"))
                    .set("autocomplete", "off")
                    .set("enterkeyhint", "done")
                    .on("input", act(Deed::Typed))
                    .on("keydown", act(Deed::TypeKey))
                    .on("blur", act(Deed::TypeOut)),
            )
            .add(part("div", "ot-kb-labels").all(marks))
            .add(part("p", "ot-kb-hint").set("id", format!("{home}-help")).add(part("kbd", "").say("#label")).add(part("kbd", "").say("@person")).add(part("kbd", "").say("!high")).add(part("kbd", "").say("^friday")).add(part("kbd", "").say("~3")).add(part("span", "").say("Enter adds, Esc closes")))
    }

    fn lane_head<N>(&self, look: &Look<'_, N>, col: usize) -> Part<N> {
        let mood = look.mood;
        let lane = &look.lanes[col];
        let mine: Vec<&Rc<KanbanCard>> = look.deck.0.iter().filter(|card| card.lane == lane.id).collect();
        let folded = self.is_folded(mood, lane, mine.is_empty());
        let seen: usize = look.scene.cells.iter().map(|row| row[col].cards.len()).sum();
        let base = format!("{}-lane-{}", self.id, short_hash(&lane.id));
        let state = lane.limit.map(|limit| {
            let limit = limit as usize;
            if mine.len() > limit { "over" } else if mine.len() == limit { "full" } else { "room" }
        });
        let mut head = part("div", "ot-kb-head").on("pointerover", act(Deed::Over(lane.id.clone(), look.scene.groups.first().cloned().unwrap_or_default(), true)));
        if self.can("reorder") {
            head = head.set("data-drag", "").all(mood.lane_drag.is_none().then(|| part("span", "ot-kb-hold").set("aria-hidden", "true").on("pointerdown", act(Deed::Head(lane.id.clone())))));
        }
        let dot = match &lane.icon {
            Some(icon) => sign("ot-kb-ic", icon.clone()),
            None => part("span", "ot-kb-dot").set("aria-hidden", "true"),
        };
        head = head.add(dot);
        let writing = mood.draft.as_ref().filter(|(draft, _)| matches!(draft, Draft::Lane(id) if *id == lane.id));
        head = match writing {
            Some((draft, text)) => head.add(
                part("input", "ot-kb-type")
                    .set("id", self.draft_box(draft))
                    .set("type", "text")
                    .set("value", text)
                    .set("aria-label", format!("New name for {}", lane.title))
                    .set("autocomplete", "off")
                    .on("input", act(Deed::Typed))
                    .on("keydown", act(Deed::TypeKey))
                    .on("blur", act(Deed::TypeOut)),
            ),
            None => {
                let title = part("h3", "ot-kb-title").say(&lane.title);
                head.add(if self.can("edit") { title.on("dblclick", act(Deed::Write(Draft::Lane(lane.id.clone())))) } else { title })
            }
        };
        let count = if seen < mine.len() { format!("{seen} of {}", mine.len()) } else { mine.len().to_string() };
        let text = lane.limit.map_or(count.clone(), |limit| format!("{count}/{limit}"));
        let says = match (lane.limit, state) {
            (Some(limit), Some("over")) => format!("{} cards, over the limit of {limit}", mine.len()),
            (Some(limit), _) => format!("{} cards of {limit} at most", mine.len()),
            _ => plural(mine.len(), "card", "cards"),
        };
        head = head.add(part("span", "ot-kb-count").put("data-room", state.map(str::to_string)).set("title", &says).add(part("span", "ot-kb-num").key(text.clone()).set("aria-hidden", "true").say(text)).add(part("span", "sr-only").say(says)));
        let points: f64 = mine.iter().filter_map(|card| card.points).sum();
        if points > 0.0 && seen == mine.len() && (self.has("points") || self.has("pro")) {
            head = head.add(part("span", "ot-kb-total").set("title", format!("{} points", number(points))).say(number(points)).add(part("span", "").say(" pts")));
        }
        let mut tools: Vec<Part<N>> = Vec::new();
        if let Some(sort) = lane_sort(lane, look.sort.as_deref()).filter(|_| lane.sort.is_some()) {
            tools.push(part("span", "ot-kb-sorted").set("title", format!("Sorted by {sort}")).add(sign("ot-kb-ic", icons::arrow_up_down())).add(part("span", "sr-only").say(format!("Sorted by {sort}"))));
        }
        if self.can("add") && !folded && !lane.has("locked") {
            tools.push(self.icon_button("ot-kb-tool", Deed::Write(Draft::Add(lane.id.clone(), look.scene.groups.first().cloned().unwrap_or_default(), true)), format!("Add a card to {}", lane.title), icons::plus()));
        }
        if self.can("menu") || self.can("reorder") {
            tools.push(self.icon_button("ot-kb-tool", Deed::Menu(What::Lane(lane.id.clone()), true), format!("Actions for {}", lane.title), icons::ellipsis()).set("id", format!("{base}-menu")).set("aria-haspopup", "menu"));
        }
        if lane.has("locked") {
            tools.push(part("span", "ot-kb-sorted").set("title", "Locked").add(sign("ot-kb-ic", icons::lock())).add(part("span", "sr-only").say("Locked")));
        }
        head = head.add(part("span", "ot-kb-ltools").on("pointerdown", act(Deed::Stay)).all(tools));
        if let Some((_, stamp)) = mood.party.as_ref().filter(|(id, _)| *id == lane.id) {
            head = head.add(part("span", "ot-kb-party").key(format!("party-{stamp}")).set("aria-hidden", "true").all((0..18).map(|_| part("i", ""))));
        }
        head
    }

    fn folded_lane<N>(&self, lane: &KanbanLane, count: usize) -> Part<N> {
        button("ot-kb-slim", act(Deed::Fold(lane.id.clone())))
            .set("aria-expanded", "false")
            .set("aria-label", format!("Unfold {}, {}", lane.title, plural(count, "card", "cards")))
            .on("pointerover", act(Deed::Over(lane.id.clone(), String::new(), true)))
            .add(part("span", "ot-kb-dot"))
            .add(part("span", "ot-kb-count").add(part("span", "ot-kb-num").say(count.to_string())))
            .add(part("span", "ot-kb-side").say(&lane.title))
    }

    fn wrap<N>(&self, look: &Look<'_, N>, col: usize, tag: &'static str) -> Part<N> {
        let mood = look.mood;
        let lane = &look.lanes[col];
        let count = look.deck.0.iter().filter(|card| card.lane == lane.id).count();
        let aimed = mood.drag.as_ref().filter(|drag| drag.aim.lane == lane.id && drag.zone.is_none());
        let shift = mood.lane_drag.as_ref().and_then(|drag| {
            if col == drag.from {
                Some("away")
            } else if drag.from < col && col <= drag.to {
                Some("back")
            } else if drag.to <= col && col < drag.from {
                Some("on")
            } else {
                None
            }
        });
        part(tag, crate::tw("ot-kb-lane", self.p.lane_class.as_deref()))
            .key(format!("lane-{}", lane.id))
            .set("data-hue", hue(self.tint(&look.lanes, lane)))
            .when(self.is_folded(mood, lane, count == 0), "data-folded", "")
            .when(lane.limit.is_some_and(|limit| count > limit as usize), "data-over", "")
            .when(aimed.is_some_and(|drag| drag.no.is_none()), "data-aim", "")
            .when(aimed.is_some_and(|drag| drag.no.is_some()), "data-no", "")
            .when(lane.has("fresh"), "data-fresh", "")
            .put("data-shift", shift.map(str::to_string))
    }

    fn lane<N>(&self, look: &Look<'_, N>, col: usize) -> Part<N> {
        let mood = look.mood;
        let lane = &look.lanes[col];
        let count = look.deck.0.iter().filter(|card| card.lane == lane.id).count();
        let base = format!("{}-lane-{}", self.id, short_hash(&lane.id));
        let mut out = self.wrap(look, col, "section").set("id", &base).set("aria-label", &lane.title);
        if self.is_folded(mood, lane, count == 0) {
            return out.add(self.folded_lane(lane, count));
        }
        out = out.add(self.lane_head(look, col));
        if let Some(text) = &lane.text {
            out = out.add(part("p", "ot-kb-about").say(text));
        }
        let no = mood.drag.as_ref().filter(|drag| drag.aim.lane == lane.id && drag.zone.is_none()).and_then(|drag| drag.no.clone());
        if let Some(why) = no {
            out = out.add(part("p", "ot-kb-refuse").add(sign("ot-kb-ic", icons::ban())).add(part("span", "").say(why)));
        }
        let mut well = part("div", "ot-kb-well").add(self.list(look, 0, col));
        if self.tall().is_some() {
            well = well.on("scroll", act(Deed::Scrolled(lane.id.clone())));
        }
        out = out.add(self.edged(look, well, &lane.id));
        let quick = mood.draft.as_ref().is_some_and(|(draft, _)| matches!(draft, Draft::Add(to, _, _) if *to == lane.id));
        if self.can("add") && !lane.has("locked") && !quick {
            out = out.add(button("ot-kb-add", act(Deed::Write(Draft::Add(lane.id.clone(), String::new(), false)))).add(sign("ot-kb-ic", icons::plus())).say("Add a card").add(part("span", "sr-only").say(format!(" to {}", lane.title))));
        }
        if let Some(foot) = &lane.foot {
            out = out.add(part("p", "ot-kb-lfoot").say(foot));
        }
        out
    }

    fn edged<N>(&self, look: &Look<'_, N>, well: Part<N>, lane: &str) -> Part<N> {
        let out = part("div", "ot-kb-pane").add(well.all(self.sentinel(look, lane)));
        if look.mood.drag.as_ref().is_some_and(|drag| !drag.keys) && self.tall().is_some() { out.add(self.edge(look.mood, lane, -1)).add(self.edge(look.mood, lane, 1)) } else { out }
    }

    fn sentinel<N>(&self, look: &Look<'_, N>, wanted: &str) -> Option<Part<N>> {
        let edge = look.mood.drag.as_ref()?.edge.as_ref().filter(|edge| edge.name == wanted)?;
        let side = wanted.is_empty();
        let far = if side { sized("", edge.to, 1.0) } else { sized("", 1.0, edge.to) };
        Some(part("span", "ot-kb-roll").key("roll").when(side && edge.way > 0, "data-end", "").set("aria-hidden", "true").add(far).add(part("i", "").set("id", format!("{}-roll", self.id))))
    }

    pub(super) fn edge<N>(&self, mood: &Mood, name: &str, way: i8) -> Part<N> {
        let runs = mood.drag.as_ref().and_then(|drag| drag.edge.as_ref()).is_some_and(|edge| edge.name == name && edge.way == way);
        part("span", "ot-kb-edge").key(format!("edge-{way}")).set("data-way", way.to_string()).when(runs, "data-runs", "").when(name.is_empty(), "data-side", "").set("aria-hidden", "true").on("pointerover", act(Deed::Edge(name.to_string(), way))).on("dragenter", act(Deed::Edge(name.to_string(), way)))
    }

    fn new_lane<N>(&self, look: &Look<'_, N>) -> Part<N> {
        let writing = look.mood.draft.as_ref().filter(|(draft, _)| *draft == Draft::NewLane);
        let out = part("div", "ot-kb-plus").key("new-lane");
        match writing {
            Some((draft, text)) => out.add(
                part("input", "ot-kb-type")
                    .set("id", self.draft_box(draft))
                    .set("type", "text")
                    .set("value", text)
                    .set("placeholder", "Name of the lane")
                    .set("aria-label", "Name of the new lane")
                    .set("autocomplete", "off")
                    .on("input", act(Deed::Typed))
                    .on("keydown", act(Deed::TypeKey))
                    .on("blur", act(Deed::TypeOut)),
            ),
            None => out.add(button("ot-kb-addlane", act(Deed::Write(Draft::NewLane))).add(sign("ot-kb-ic", icons::plus())).add(part("span", "").say("Add a lane"))),
        }
    }

    pub(super) fn track<N>(&self, look: &Look<'_, N>) -> Part<N> {
        let mood = look.mood;
        let grouped = self.group(mood).is_some();
        let mut track = part("div", "ot-kb-track").when(grouped, "data-grouped", "");
        if grouped {
            let mut heads = part("div", "ot-kb-row").set("data-heads", "").all((0..look.lanes.len()).map(|col| {
                let lane = &look.lanes[col];
                let count = look.deck.0.iter().filter(|card| card.lane == lane.id).count();
                let shut = self.is_folded(mood, lane, count == 0);
                let out = self.wrap(look, col, "div");
                if shut { out.add(self.folded_lane(lane, count)) } else { out.add(self.lane_head(look, col)) }
            }));
            if self.can("reorder") && self.can("add") {
                heads = heads.add(self.new_lane(look));
            }
            track = track.add(heads);
            let field = self.group(mood).unwrap_or_default();
            let people = self.people(&look.deck);
            for (row, name) in look.scene.groups.iter().enumerate() {
                let shut = mood.shut_groups.contains(name);
                let cells = &look.scene.cells[row];
                let count: usize = cells.iter().map(|cell| cell.cards.len()).sum();
                let points: f64 = cells.iter().flat_map(|cell| cell.cards.iter()).filter_map(|card| card.points).sum();
                let done: usize = cells.iter().zip(&look.lanes).filter(|(_, lane)| lane.has("done")).map(|(cell, _)| cell.cards.len()).sum();
                let title = if name.is_empty() { format!("No {}", super::menu::field_name(&field).to_lowercase()) } else { name.clone() };
                let mut bar = button("ot-kb-swim", act(Deed::FoldGroup(name.clone()))).set("aria-expanded", (!shut).to_string()).add(sign("ot-kb-turn", icons::chevron_down()));
                if field == "person" {
                    bar = match people.iter().find(|person| person.name == *name) {
                        Some(person) => bar.add(part("span", "").set("aria-hidden", "true").add(avatar(person))),
                        None => bar.add(sign("ot-kb-ic", icons::circle_dashed())),
                    };
                } else if field == "priority" {
                    let (icon, color) = rank_look(name);
                    bar = bar.add(sign("ot-kb-rank", icon).set("data-hue", hue(color)));
                }
                bar = bar.add(part("b", "").say(title)).add(part("span", "ot-kb-count").add(part("span", "ot-kb-num").say(count.to_string())).add(part("span", "sr-only").say(if count == 1 { " card" } else { " cards" })));
                if points > 0.0 {
                    bar = bar.add(part("span", "ot-kb-total").say(format!("{} pts", number(points))));
                }
                if done > 0 {
                    bar = bar.add(part("span", "ot-kb-total").say(format!("{done} done")));
                }
                let mut group = part("div", "ot-kb-group").key(format!("group-{name}")).when(shut, "data-shut", "").add(part("div", "ot-kb-swimbar").add(bar));
                if !shut {
                    group = group.add(part("div", "ot-kb-row").all((0..look.lanes.len()).map(|col| {
                        let lane = &look.lanes[col];
                        let whole = look.deck.0.iter().filter(|card| card.lane == lane.id).count();
                        let out = self.wrap(look, col, "div");
                        if self.is_folded(mood, lane, whole == 0) { out } else { out.add(self.list(look, row, col)) }
                    })).all((self.can("reorder") && self.can("add")).then(|| part("span", "ot-kb-plus").set("aria-hidden", "true"))));
                }
                track = track.add(group);
            }
        } else {
            track = track.add(part("div", "ot-kb-row").all((0..look.lanes.len()).map(|col| self.lane(look, col))).all((self.can("reorder") && self.can("add")).then(|| self.new_lane(look))));
        }
        if mood.lane_drag.is_some() {
            track = track.add(part("div", "ot-kb-row").set("data-stops", "").set("aria-hidden", "true").all((0..look.lanes.len()).map(|col| {
                let lane = &look.lanes[col];
                let empty = !look.deck.0.iter().any(|card| card.lane == lane.id);
                part("span", "ot-kb-lane").when(self.is_folded(mood, lane, empty), "data-folded", "").on("pointerover", act(Deed::Stop(col)))
            })).all(self.can("add").then(|| part("span", "ot-kb-plus"))));
        }
        track = track.all(self.sentinel(look, ""));
        for (at, glider) in mood.glide.iter().enumerate() {
            track = track.add(part("div", "ot-kb-glide").key(format!("glider-{}-{at}", mood.glided)).set("data-at", at.to_string()).set("aria-hidden", "true").add(self.pile(look, std::slice::from_ref(&glider.id))));
        }
        track
    }

    pub(super) fn bones<N>(&self) -> Part<N> {
        let lanes = self.lanes.len().clamp(3, 5);
        part("div", "ot-kb-track").set("role", "status").set("aria-label", "Loading the board").add(part("div", "ot-kb-row").set("aria-hidden", "true").all((0..lanes).map(|lane| part("div", "ot-kb-lane").add(part("span", "ot-kb-bone").set("data-head", "")).all((0..4 - lane % 3).map(|_| part("span", "ot-kb-bone"))))))
    }

    pub(super) fn sums<N>(&self, look: &Look<'_, N>) -> Vec<Part<N>> {
        let all = figures(&look.deck, &look.lanes, self.today);
        let mut out: Vec<Part<N>> = Vec::new();
        if self.has("numbers") || self.has("pro") {
            let one = |name: &str, value: String, hue: Option<&str>| part("div", "ot-kb-figure").put("data-hue", hue.map(str::to_string)).add(part("dt", "").say(name)).add(part("dd", "").key(value.clone()).say(value));
            let mut list = vec![one("Cards", all.cards.to_string(), None), one("In progress", all.busy.to_string(), None)];
            if all.points > 0.0 {
                list.push(one("Points left", number(all.points - all.done_points), None));
            }
            if all.blocked > 0 {
                list.push(one("Blocked", all.blocked.to_string(), Some("red")));
            }
            if all.late > 0 {
                list.push(one("Overdue", all.late.to_string(), Some("amber")));
            }
            list.push(one("Done", format!("{}%", number(all.share().round())), Some("emerald")));
            out.push(part("dl", "ot-kb-figures").all(list));
        }
        if self.has("bar") || self.has("pro") {
            let parts = look.lanes.iter().filter_map(|lane| {
                let count = look.deck.0.iter().filter(|card| card.lane == lane.id).count();
                (count > 0).then(|| part("svg", "").set("aria-hidden", "true").key(format!("bar-{}", lane.id)).set("data-hue", hue(self.tint(&look.lanes, lane))).set("width", format!("{:.2}%", count as f64 * 100.0 / all.cards.max(1) as f64)))
            });
            out.push(part("div", "ot-kb-split").set("role", "img").set("aria-label", format!("{} of {} done", all.done, all.cards)).all(parts));
        }
        out
    }
}
