use super::draw::Look;
use super::face::{act, avatar, stack};
use super::item::{level, level_name};
use super::live::{Deed, Draft, Field, Job, Kit, What};
use super::pane::{mark, pane_name};
use super::{Inside, SKINS};
use crate::kit::many_css::hue;
use crate::kit::tick::{button, kanban_css, part, plural, sign, Kid, Part};
use crate::kit::{number, short_hash};
use crate::{icons, Color, Size, Variant};

const VARS: &str = "[--kb-p:#fff] [--kb-m:#1c1917] [--kb-w0:#f5f5f4] [--kb-bad:#b91c1c] [--kb-warn:#b45309] [--kb-good:#047857] dark:[color-scheme:dark] dark:[--kb-p:#1c1917] dark:[--kb-m:#fafaf9] dark:[--kb-w0:#0f0d0c] dark:[--kb-bad:#fca5a5] dark:[--kb-warn:#fcd34d] dark:[--kb-good:#6ee7b7]";
const NIGHT: [(&str, &str); 2] = [("neon", "[color-scheme:dark] [--kb-p:#120f1c] [--kb-m:#fafaf9] [--kb-w0:#0a0812] [--kb-bad:#fca5a5] [--kb-warn:#fcd34d] [--kb-good:#6ee7b7]"), ("terminal", "[color-scheme:dark] [--kb-p:#0a1a10] [--kb-m:#d1fae5] [--kb-w0:#06110a] [--kb-bad:#fca5a5] [--kb-warn:#fcd34d] [--kb-good:#6ee7b7]")];
const DAY: (&str, &str) = ("paper", "[--kb-p:#fffdf7] [--kb-m:#292524] [--kb-w0:#f3ecdc] [--kb-bad:#b91c1c] [--kb-warn:#92400e] [--kb-good:#047857]");
const FAR: f64 = 2000.0;
const KEYS: [(&str, &str, &str); 14] = [
    ("Arrow keys", "Go from card to card", ""),
    ("Space", "Pick up, then arrows and space again", "live"),
    ("Alt + arrows", "Move the card at once", "live"),
    ("Enter", "Open the card", "open"),
    ("N", "Write a new card", "add"),
    ("E", "Rename", "edit"),
    ("1 to 4", "Priority, 0 for none", "edit"),
    ("M", "Every action", "menu"),
    ("X", "Select, with shift for a range", "many"),
    ("Ctrl or Cmd + A", "Select everything", "many"),
    ("Delete", "Delete", "remove"),
    ("Ctrl or Cmd + Z", "Undo, with shift to redo", "undo"),
    ("/", "Search", "search"),
    ("?", "This help", "help"),
];

fn style<N>(css: String) -> Part<N> {
    part("style", "").add(Kid::Text(css))
}

pub(super) fn sized<N>(class: &str, width: f64, height: f64) -> Part<N> {
    part("svg", class).set("aria-hidden", "true").set("width", format!("{:.0}", width.max(0.0))).set("height", format!("{:.0}", height.max(0.0)))
}

fn far<N>(at: (f64, f64)) -> Part<N> {
    sized("ot-kb-far", at.0 + FAR, at.1 + FAR)
}

fn field<N>(name: &str, id: &str, control: Part<N>) -> Part<N> {
    part("div", "ot-kb-field").add(part("label", "").set("for", id).say(name)).add(control.set("id", id))
}

impl Kit {
    pub(super) fn root<N>(&self, look: Look<'_, N>, kids: Vec<N>, tools: Option<N>, footer: Option<N>, detail: Option<Inside<N>>) -> Part<N> {
        let mood = look.mood;
        let lay = self.lay(mood);
        let skin = self.skin();
        let vars = NIGHT.iter().chain([&DAY]).find(|(name, _)| Some(*name) == skin).map_or(VARS, |(_, vars)| *vars);
        let dragging = mood.drag.as_ref().is_some_and(|drag| !drag.keys);
        let variant = match self.p.look.variant {
            Some(Variant::Outline) => "outline",
            Some(Variant::Ghost | Variant::Link) => "ghost",
            Some(Variant::Solid) => "solid",
            _ => "soft",
        };
        let size = match self.p.look.size {
            Size::Xs => "xs",
            Size::Sm => "sm",
            Size::Md => "md",
            Size::Lg => "lg",
            Size::Xl => "xl",
        };
        let base = format!("ot-kb ot-{} relative min-w-0 {vars}", self.mark());
        let on_root = look.headed;
        let mut root = part("div", if on_root { self.p.look.finish(&base) } else { base })
            .set("data-size", size)
            .set("data-look", variant)
            .set("data-hue", hue(self.p.look.color.unwrap_or(Color::Primary)))
            .set("data-lay", &lay)
            .put("data-skin", skin.map(str::to_string))
            .put("data-round", self.p.look.radius.map(|radius| format!("{radius:?}").to_lowercase()))
            .when(dragging, "data-dragging", "")
            .when(mood.lane_drag.is_some(), "data-lanes", "")
            .when(self.p.width.is_none() && (self.can("add") || self.can("menu") || self.can("reorder")), "data-tools", "")
            .when(mood.keyed, "data-keyed", "")
            .when(!mood.chosen.is_empty(), "data-choosing", "")
            .when(mood.press.as_ref().is_some_and(|press| press.sweep.is_some()), "data-sweep", "");
        for word in ["heads", "stripe", "dense", "wide", "narrow", "quiet"] {
            root = root.when(self.has(word), kanban_css::flag(word), "");
        }
        root = root.when(lay == "lines" || lay == "list" || self.has("lines"), "data-lines", "").when(self.tall().is_some(), "data-tall", "");
        if on_root {
            root = root.set("id", &self.id);
            root.main = true;
        }
        if mood.press.is_some() || mood.drag.as_ref().is_some_and(|drag| !drag.keys) || mood.lane_drag.is_some() {
            root = root.on("pointermove", act(Deed::Move)).on("pointerup", act(Deed::Up)).on("pointercancel", act(Deed::Cancel));
            if mood.drag.as_ref().is_some_and(|drag| drag.native) {
                root = root.on("dragover", act(Deed::Move)).on("drop", act(Deed::Dropped));
            }
            root = root.add(part("div", "ot-kb-net").key("net").set("aria-hidden", "true").on("pointerover", act(Deed::Net)));
        }
        root = root.add(self.host_box(&look).key("host"));
        if look.headed {
            root = root.add(self.head(&look, tools).key("head"));
        }
        if let Some(why) = &self.p.error {
            let mut bad = part("div", "ot-kb-error").set("role", "alert").add(sign("ot-kb-ic", icons::circle_x())).add(part("p", "").say(why));
            if self.p.onretry.is_some() {
                bad = bad.add(button("ot-kb-btn", act(Deed::Retry)).add(sign("ot-kb-ic", icons::refresh_cw())).say("Try again"));
            }
            root = root.add(bad.key("error"));
        } else {
            root = root.add(self.stage(&look, on_root).key("stage"));
        }
        if !self.p.look.has("pro") && footer.is_none() && kids.is_empty() {
            root = root.add(self.live_region(&look).key("said"));
        } else {
            root = root.add(self.live_region(&look).key("said")).add(part("div", "ot-kb-under").key("foot").all(kids.into_iter().chain(footer).map(Kid::Own)));
        }
        root = root.add(self.overlays(&look, detail).key("over"));
        let moving = self.moving(&look);
        let kept = |name: &str, face: String, make: &dyn Fn() -> String| {
            let sealed = if mood.warm { (look.seal)(name.to_string(), face, Vec::new(), &|| style(make()).key(name)) } else { None };
            sealed.map_or_else(|| Kid::Part(style(make()).key(name)), Kid::Own)
        };
        let wants = self.wants(&look, &lay);
        root.kids.push(kept("sheet", String::new(), &kanban_css::base));
        root.kids.push(kept("extra", format!("{wants:?}"), &|| kanban_css::sheet(&wants)));
        root.add(style(moving).key("moving"))
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.p.skin.as_deref().map_or_else(|| self.has(skin), |wanted| wanted == *skin))
    }

    fn wants<N>(&self, look: &Look<'_, N>, lay: &str) -> kanban_css::Wants {
        let mut hues: Vec<&'static str> = vec![hue(self.p.look.color.unwrap_or(Color::Primary)), "red", "amber", "emerald", "sky", "orange", "ink", "stone"];
        hues.extend(look.lanes.iter().map(|lane| hue(self.tint(&look.lanes, lane))));
        for card in look.deck.0.iter() {
            hues.extend(card.labels.iter().map(|label| hue(self.paint(label))));
            hues.extend(card.people.iter().map(|person| hue(Color::from_text(&person.name))));
            hues.extend(card.color.map(hue));
            hues.extend(card.kind.as_ref().map(|kind| hue(super::face::kind_color(kind))));
            hues.extend(card.status.as_ref().and_then(|status| crate::kit::tick::badge::words::state(status).color).map(hue));
            hues.extend(card.request.as_ref().map(|state| hue(self.request(state).1)));
        }
        hues.sort_unstable();
        hues.dedup();
        kanban_css::Wants { hues, skin: self.skin(), headed: look.headed, tabs: self.has("pro") || self.has("map"), list: lay == "list", party: self.has("party") }
    }

    fn in_view<N>(&self, look: &Look<'_, N>, id: &str) -> bool {
        let Some((row, col, at)) = look.scene.find(id) else { return false };
        let shown = self.shown(look.mood, &super::live::cell_key(&look.lanes[col].id, &look.scene.groups[row]), look.scene.cells[row][col].cards.len(), look.deck.0.len());
        at < shown && !look.mood.shut_groups.contains(&look.scene.groups[row]) && !self.is_folded(look.mood, &look.lanes[col], false)
    }

    fn host_box<N>(&self, look: &Look<'_, N>) -> Part<N> {
        let mood = look.mood;
        let menu = self.hot_id(mood);
        let kind = match &mood.menu {
            Some(menu) if menu.day.is_some() => "dialog",
            Some(menu) if matches!(menu.what, What::Set(..)) => "listbox",
            _ => "menu",
        };
        let at = |id: &String| (mood.drag.is_none() && self.in_view(look, id)).then(|| self.card_id(id));
        let active = menu.or_else(|| mood.active.as_ref().and_then(at)).filter(|_| self.p.error.is_none() && !self.wait());
        part("input", "ot-kb-host")
            .set("id", self.host())
            .set("type", "text")
            .set("role", "combobox")
            .set("inputmode", "none")
            .set("maxlength", "0")
            .set("autocomplete", "off")
            .set("aria-expanded", mood.menu.is_some().to_string())
            .set("aria-haspopup", kind)
            .set("aria-label", format!("{}: arrow keys go from card to card{}", self.p.label.clone().or_else(|| self.p.title.clone()).unwrap_or_else(|| "Board".into()), if self.frozen() { "" } else { ", space picks a card up" }))
            .put("aria-activedescendant", active)
            .on("keydown", act(Deed::Key))
            .on("blur", act(Deed::Out))
    }

    fn stage<N>(&self, look: &Look<'_, N>, on_root: bool) -> Part<N> {
        let mood = look.mood;
        let label = self.p.label.clone().or_else(|| self.p.title.clone()).unwrap_or_else(|| "Board".into());
        let class = "ot-kb-scroll relative overflow-x-auto";
        let mut scroll = part("div", if on_root { class.to_string() } else { self.p.look.finish(class) }).set("role", "group").set("aria-label", label);
        if !on_root {
            scroll = scroll.set("id", &self.id);
            scroll.main = true;
        }
        if mood.warm || mood.live {
            scroll = scroll.on("scroll", act(Deed::Scrolled(String::new())));
        }
        let empty = !self.wait() && look.scene.count() == 0 && look.scene.hidden > 0;
        scroll = if self.wait() { scroll.add(self.bones()) } else { scroll.add(self.track(look)) };
        let mut stage = part("div", "ot-kb-stage").set("data-cols", look.lanes.len().min(9).to_string());
        if look.lanes.len() > 1 && !self.wait() && (self.has("pro") || self.has("map")) {
            stage = stage.add(part("div", "ot-kb-tabs").key("tabs").set("role", "group").set("aria-label", "Go to a lane").when(self.has("map"), "data-map", "").all(look.lanes.iter().enumerate().map(|(col, lane)| {
                let count = look.deck.0.iter().filter(|card| card.lane == lane.id).count();
                button("ot-kb-tab", act(Deed::Go(lane.id.clone()))).set("data-hue", hue(self.tint(&look.lanes, lane))).set("data-lane", col.to_string()).add(part("span", "ot-kb-dot").set("aria-hidden", "true")).add(part("span", "").say(&lane.title)).add(part("b", "").say(count.to_string()))
            })));
        }
        stage = stage.add(scroll.key("scroll"));
        if mood.drag.as_ref().is_some_and(|drag| !drag.keys) {
            stage = stage.add(self.edge(mood, "", -1)).add(self.edge(mood, "", 1));
        }
        if empty {
            stage = stage.add(part("div", "ot-kb-nothing").key("nothing").add(sign("ot-kb-ic", icons::search())).add(part("p", "").say("No card matches")).add(button("ot-kb-btn", act(Deed::Wipe)).say("Show everything")));
        }
        stage
    }

    fn live_region<N>(&self, look: &Look<'_, N>) -> Part<N> {
        part("p", "sr-only").set("aria-live", "polite").say(&look.mood.said)
    }

    fn pressed<N>(&self, id: &str, what: What, label: &str, value: Option<String>, icon: icons::Icon, open: bool) -> Part<N> {
        let mut out = button("ot-kb-btn", act(Deed::Menu(what, true))).set("id", format!("{}-{id}", self.id)).set("aria-haspopup", "menu").set("aria-expanded", open.to_string()).when(value.is_some(), "data-on", "").add(sign("ot-kb-ic", icon)).add(part("span", "ot-kb-word").say(label));
        if let Some(value) = value {
            out = out.add(part("b", "").say(value));
        }
        out
    }

    fn head<N>(&self, look: &Look<'_, N>, tools: Option<N>) -> Part<N> {
        let mood = look.mood;
        let sieve = self.sieve(mood);
        let open = |what: &What| mood.menu.as_ref().is_some_and(|menu| menu.what == *what);
        let mut head = part("div", "ot-kb-hat");
        let mut top = part("div", "ot-kb-crown");
        if self.p.title.is_some() || self.p.text.is_some() {
            top = top.add(part("div", "ot-kb-names").all(self.p.title.as_ref().map(|title| part("h2", "ot-kb-big").say(title))).all(self.p.text.as_ref().map(|text| part("p", "").say(text))));
        }
        let sums = self.sums(look);
        let (list, bar): (Vec<_>, Vec<_>) = sums.into_iter().partition(|sum| sum.tag == "dl");
        top = top.all(list);
        let mut row = part("div", "ot-kb-tools-row");
        if self.can("search") {
            let wipe = (!sieve.find.is_empty()).then(|| {
                let mut out = self.icon_button("ot-kb-tool", Deed::Wipe, "Clear the search", icons::x());
                out.key = Some("wipe".into());
                out
            });
            row = row.add(
                part("div", "ot-kb-find")
                    .set("role", "search")
                    .add(sign("ot-kb-ic", icons::search()))
                    .add(part("input", "").set("id", format!("{}-find", self.id)).set("type", "text").set("value", &sieve.find).set("placeholder", "Search cards").set("aria-label", "Search cards").set("autocomplete", "off").on("input", act(Deed::Find)))
                    .all(wipe),
            );
        }
        let people = self.people(&look.deck);
        if self.can("people") && !people.is_empty() {
            row = row.add(part("div", "ot-kb-crew").set("role", "group").set("aria-label", "Show only the cards of").all(people.iter().take(8).map(|person| {
                let on = sieve.picks.contains(&("person".to_string(), person.name.clone()));
                button("ot-kb-crewone", act(Deed::Only("person".into(), person.name.clone()))).set("aria-pressed", on.to_string()).set("aria-label", &person.name).set("title", &person.name).add(avatar(person))
            })));
        }
        if self.can("filter") && !self.filters(&look.deck).is_empty() {
            let picks = sieve.picks.len();
            row = row.add(self.pressed("filter", What::Filter, "Filter", (picks > 0).then(|| picks.to_string()), icons::list_filter(), open(&What::Filter)));
        }
        if self.can("group") && !self.fields(&look.deck).is_empty() {
            row = row.add(self.pressed("group", What::Group, "Group", self.group(mood).map(|field| super::menu::field_name(&field)), icons::layers(), open(&What::Group)));
        }
        if self.can("sort") {
            row = row.add(self.pressed("sort", What::Sort, "Sort", self.sort(mood).map(|field| super::menu::field_name(&field)), icons::arrow_up_down(), open(&What::Sort)));
        }
        if self.can("views") {
            row = row.add(self.pressed("view", What::View, "View", None, icons::layout_grid(), open(&What::View)));
        }
        let mut end = part("div", "ot-kb-end");
        if self.can("undo") {
            end = end.add(self.icon_button("ot-kb-tool", Deed::Undo, "Undo", icons::undo_2()).when(mood.past.is_empty(), "disabled", "")).add(self.icon_button("ot-kb-tool", Deed::Redo, "Redo", icons::redo_2()).when(mood.next.is_empty(), "disabled", ""));
        }
        if self.can("help") {
            end = end.add(self.icon_button("ot-kb-tool", Deed::Help, "Keyboard shortcuts", icons::keyboard()).set("aria-expanded", mood.help.to_string()));
        }
        end = end.all(tools.map(Kid::Own));
        if row.kids.is_empty() {
            head = head.add(top.add(end)).all(bar);
        } else {
            head = head.add(top).all(bar).add(row.add(end));
        }
        if !sieve.picks.is_empty() && self.can("filter") {
            head = head.add(
                part("div", "ot-kb-chips")
                    .all(sieve.picks.iter().map(|(name, value)| {
                        let shown = if value.is_empty() { "Nobody" } else { value };
                        button("ot-kb-chip", act(Deed::Only(name.clone(), value.clone()))).key(format!("{name}-{value}")).set("aria-label", format!("Remove the filter {shown}")).add(part("span", "").say(format!("{} ", super::menu::field_name(name)))).add(part("b", "").say(shown)).add(sign("ot-kb-ic", icons::x()))
                    }))
                    .add(part("span", "ot-kb-found").say(format!("{} of {}", look.scene.count(), plural(look.deck.0.len(), "card", "cards"))))
                    .add(button("ot-kb-clear", act(Deed::Wipe)).say("Clear")),
            );
        }
        head
    }

    fn overlays<N>(&self, look: &Look<'_, N>, detail: Option<Inside<N>>) -> Part<N> {
        let mood = look.mood;
        let mut out = part("div", "ot-kb-over");
        if let Some(drag) = mood.drag.as_ref().filter(|drag| !drag.keys && !drag.native) {
            let turn = (drag.tilt / 2.0).round() as i32 * 2;
            let hold = (drag.grab.0 / 40.0).round().clamp(0.0, 12.0) as i32;
            out = out.add(part("div", "ot-kb-fly").key("fly").set("aria-hidden", "true").when(drag.grip, "data-grip", "").when(drag.no.is_some(), "data-no", "").when(drag.zone.is_some(), "data-zone", "").set("data-tilt", turn.to_string()).set("data-hold", hold.to_string()).add(far(self.corner(drag))).add(self.pile(look, &drag.ids)));
        } else if let Some(land) = &mood.land {
            let ids: Vec<String> = land.ids.iter().filter(|id| look.deck.find(id).is_some()).cloned().collect();
            if !ids.is_empty() || land.gone {
                let home = !land.gone && ids.first().is_some_and(|id| self.in_view(look, id));
                out = out.add(part("div", "ot-kb-fly").key("fly").set("data-landing", if home { "home" } else { "off" }).when(land.gone, "data-gone", "").set("aria-hidden", "true").add(far(land.at)).add(self.pile(look, &ids)));
            }
        }
        if let Some(drag) = &mood.lane_drag {
            if let Some(lane) = look.lanes.iter().find(|lane| lane.id == drag.id) {
                let cards: Vec<String> = look.deck.0.iter().filter(|card| card.lane == lane.id).take(4).map(|card| card.id.clone()).collect();
                out = out.add(part("div", "ot-kb-fly").key("fly-lane").set("data-lane", "").set("aria-hidden", "true").add(far((drag.at.0 - drag.grab.0, drag.at.1 - drag.grab.1))).add(part("div", "ot-kb-lane").set("data-hue", hue(self.tint(&look.lanes, lane))).add(part("div", "ot-kb-head").add(part("span", "ot-kb-dot")).add(part("span", "ot-kb-title").say(&lane.title))).add(part("div", "ot-kb-list").all(cards.iter().map(|id| self.pile(look, std::slice::from_ref(id)))))));
            }
        }
        if let Some(press) = mood.press.as_ref().filter(|press| press.sweep.is_some()) {
            let ((a, b), (c, d)) = (press.at, press.grab);
            out = out.add(part("div", "ot-kb-fly").key("sweep").set("data-box", "").set("aria-hidden", "true").when(press.at == press.grab, "hidden", "").add(far((a.min(c), b.min(d)))).add(sized("ot-kb-sweep", (a - c).abs(), (b - d).abs())));
        }
        let dragging = mood.drag.as_ref().filter(|drag| !drag.keys);
        if let Some(drag) = dragging {
            let mut zones: Vec<Part<N>> = Vec::new();
            let mut zone = |name: &'static str, label: &str, icon: icons::Icon, color: &str| {
                zones.push(part("div", "ot-kb-zone").set("data-hue", color).when(drag.zone == Some(name), "data-on", "").on("pointerover", act(Deed::Zone(name))).on("dragenter", act(Deed::Zone(name))).add(sign("ot-kb-ic", icon)).add(part("span", "").say(label)));
            };
            let home = drag.ids.first().and_then(|id| look.deck.find(id)).map(|card| card.lane.clone()).unwrap_or_default();
            if let Some(lane) = look.lanes.iter().find(|lane| lane.has("done") && lane.id != home).filter(|_| self.has("pro")) {
                zone("done", &lane.title, icons::circle_check(), "emerald");
            }
            if self.can("archive") {
                zone("archive", "Archive", icons::archive(), "sky");
            }
            if self.can("remove") {
                zone("delete", "Delete", icons::trash(), "red");
            }
            if !zones.is_empty() {
                out = out.add(part("div", "ot-kb-dock").key("dock").set("aria-hidden", "true").all(zones));
            }
        }
        if !mood.chosen.is_empty() && dragging.is_none() && self.can("many") {
            let mut bar = part("div", "ot-kb-bulk").key("bulk").set("role", "group").set("aria-label", "Actions for the chosen cards").add(part("b", "").say(format!("{} selected", mood.chosen.len())));
            if !self.frozen() {
                bar = bar.add(button("ot-kb-btn", act(Deed::Menu(What::Move, true))).set("id", format!("{}-bulk-move", self.id)).set("aria-haspopup", "menu").add(sign("ot-kb-ic", icons::arrow_right())).add(part("span", "").say("Move")));
            }
            if self.can("archive") {
                bar = bar.add(self.job_button("ot-kb-btn", Job::Archive, "Archive", icons::archive()));
            }
            if self.can("remove") {
                bar = bar.add(self.job_button("ot-kb-btn", Job::Delete, "Delete", icons::trash()).set("data-danger", ""));
            }
            out = out.add(bar.add(self.icon_button("ot-kb-tool", Deed::Clear, "Unselect all", icons::x())));
        }
        if let Some(note) = &mood.note {
            let mut toast = part("div", "ot-kb-note").key(format!("note-{}", note.stamp)).when(note.bad, "data-bad", "").on("pointerenter", act(Deed::Hold(true))).on("pointerleave", act(Deed::Hold(false))).on("focusin", act(Deed::Hold(true))).on("focusout", act(Deed::Hold(false))).add(sign("ot-kb-ic", if note.bad { icons::ban() } else { icons::circle_check() })).add(part("span", "").say(&note.text));
            if note.undo && !mood.past.is_empty() {
                toast = toast.add(button("ot-kb-undo", act(Deed::Undo)).say("Undo"));
            }
            out = out.add(toast.add(self.icon_button("ot-kb-tool", Deed::Hush(note.stamp), "Close the message", icons::x())));
        }
        if let Some(id) = &mood.panel {
            out = out.add(part("div", "ot-kb-veil").key("veil").set("aria-hidden", "true").when(mood.opening, "data-opening", "").on("click", act(Deed::Close)));
            out = out.all(self.panel(look, id, detail).map(|panel| panel.when(mood.opening, "data-opening", "").key(format!("panel-{id}"))));
        }
        if mood.menu.is_some() {
            let pane = mood.menu.as_ref().is_some_and(|menu| matches!(menu.what, What::Set(..)));
            out = out.add(part("div", "ot-kb-shade").key("shade").set("aria-hidden", "true").on(if pane { "click" } else { "pointerdown" }, act(Deed::Shut)).on("contextmenu", act(Deed::Shut))).add(self.menu_box(look).key("menu"));
        }
        if mood.help {
            out = out.add(part("div", "ot-kb-shade").key("dim").set("data-dim", "").set("aria-hidden", "true").on("click", act(Deed::Shut))).add(self.help().key("help"));
        }
        out
    }

    fn help<N>(&self) -> Part<N> {
        let rows = KEYS.iter().filter(|(_, _, word)| word.is_empty() || if *word == "live" { !self.frozen() } else { self.can(word) });
        part("div", "ot-kb-help").set("role", "dialog").set("aria-label", "Keyboard shortcuts").add(part("div", "ot-kb-helptop").add(part("b", "").say("Keyboard")).add(self.icon_button("ot-kb-tool", Deed::Shut, "Close the help", icons::x()))).add(part("dl", "").all(rows.map(|(keys, text, _)| part("div", "").add(part("dt", "").add(part("kbd", "").say(*keys))).add(part("dd", "").say(*text)))))
    }

    fn menu_box<N>(&self, look: &Look<'_, N>) -> Part<N> {
        let mood = look.mood;
        let Some(menu) = &mood.menu else { return part("div", "") };
        let name = match &menu.what {
            What::Card(_) => "Card actions",
            What::Lane(_) => "Lane actions",
            What::Group => "Group by",
            What::Sort => "Sort by",
            What::View => "Show as",
            What::Filter => "Filter",
            What::Move => "Move to",
            What::Set(_, field) => pane_name(*field),
        };
        if let Some(day) = menu.day {
            return self.month_box(mood, menu, day);
        }
        let pane = matches!(menu.what, What::Set(..));
        part("div", "ot-kb-menu").set("role", if pane { "listbox" } else { "menu" }).when(pane, "data-pane", "").set("aria-label", name).when(menu.at.is_some(), "data-point", "").when(menu.up, "data-up", "").all(self.rows(mood, &menu.what).into_iter().enumerate().map(|(at, row)| {
            let Some(job) = row.job else { return part("div", "ot-kb-mhead").set("role", "presentation").say(row.text) };
            let mut out = button("ot-kb-mrow", act(Deed::Do(job)))
                .set("id", format!("{}-m-{at}", self.id))
                .set("role", if pane { "option" } else if row.on.is_some() { "menuitemcheckbox" } else { "menuitem" })
                .set("tabindex", "-1")
                .put(if pane { "aria-selected" } else { "aria-checked" }, row.on.map(|on| on.to_string()))
                .put("data-hue", row.color.map(|color| hue(color).to_string()))
                .when(row.danger, "data-danger", "")
                .when(menu.hot == at, "data-hot", "")
                .on("pointerenter", act(Deed::Hot(at)));
            out = if row.face {
                out.add(part("span", "").set("aria-hidden", "true").add(avatar(&super::item::CardPerson { name: row.text.clone(), image: match row.icon { Some(crate::Visual::Text(src)) if !src.is_empty() => Some(src), _ => None } })))
            } else {
                out.add(mark(row.icon))
            };
            out = out.add(part("span", "ot-kb-mtext").say(row.text));
            if row.on == Some(true) {
                out = out.add(sign("ot-kb-ic", icons::check()));
            } else if let Some(hint) = row.hint {
                out = out.add(part("kbd", "").set("aria-hidden", "true").say(hint));
            }
            out
        }))
    }

    fn panel<N>(&self, look: &Look<'_, N>, id: &str, detail: Option<Inside<N>>) -> Option<Part<N>> {
        let card = look.deck.find(id)?;
        let edit = self.can("edit") && !card.has("locked");
        let mood = look.mood;
        let save = |field: Field| act(Deed::Save(id.to_string(), field));
        let mut head = part("div", "ot-kb-ptop").add(part("span", "ot-kb-key").say(if card.id == card.title { "Card" } else { &card.id }));
        if let Some(href) = &card.href {
            head = head.add(part("a", "ot-kb-tool").set("href", href).set("aria-label", format!("Open the page of {}", card.title)).add(sign("ot-kb-ic", icons::external_link())));
        }
        if self.can("menu") {
            head = head.add(self.icon_button("ot-kb-tool", Deed::Do(Job::Copy), "Copy the key", icons::copy()));
        }
        head = head.add(self.icon_button("ot-kb-tool", Deed::Close, "Close the card", icons::x()));
        let mut out = part("div", "ot-kb-panel").set("id", format!("{}-panel", self.id)).set("role", "dialog").set("aria-label", &card.title).set("tabindex", "-1").on("keydown", act(Deed::PanelKey)).add(head);
        let mut body = part("div", "ot-kb-pbody");
        if let Some(cover) = &card.cover {
            body = body.add(part("img", "ot-kb-cover").set("src", cover).set("alt", ""));
        }
        if edit {
            body = body.add(part("textarea", "ot-kb-ptitle").key(format!("t-{}", short_hash(&card.title))).set("rows", "1").set("aria-label", "Title").on("change", save(Field::Title)).say(&card.title)).add(
                part("textarea", "ot-kb-ptext").key(format!("d-{}", short_hash(card.text.as_deref().unwrap_or_default()))).set("rows", "3").set("aria-label", "Description").set("placeholder", "Add a description").on("change", save(Field::Text)).say(card.text.clone().unwrap_or_default()),
            );
        } else {
            body = body.add(part("h3", "ot-kb-ptitle").say(&card.title)).all(card.text.as_ref().map(|text| part("p", "ot-kb-ptext").say(text)));
        }
        let mut fields = part("div", "ot-kb-pgrid");
        if self.frozen() || card.has("locked") {
            let lane = look.lanes.iter().find(|lane| lane.id == card.lane).map(|lane| lane.title.clone()).unwrap_or_default();
            fields = fields.add(part("div", "ot-kb-field").add(part("span", "").say("Lane")).add(part("b", "").say(lane)));
        } else {
            fields = fields.add(self.lane_field(look, card));
        }
        let rank = card.priority.as_deref().map_or(0, level);
        if edit {
            fields = fields
                .add(self.rank_field(mood, card))
                .add(self.due_field(mood, card))
                .add(self.points_field(mood, card))
                .add(field("Blocked by", &self.pane_id(Field::Blocked), part("input", "").set("type", "text").set("placeholder", "Nothing").set("value", card.blocked.clone().unwrap_or_default()).on("change", save(Field::Blocked))));
        } else {
            let mut fact = |name: &str, value: Option<String>| {
                let Some(value) = value else { return };
                let old = std::mem::replace(&mut fields, part("div", ""));
                fields = old.add(part("div", "ot-kb-field").add(part("span", "").say(name)).add(part("b", "").say(value)));
            };
            fact("Priority", (rank > 0).then(|| level_name(rank).to_string()));
            fact("Due date", card.due.as_deref().map(|due| super::face::due_text(due, self.today).0));
            fact("Points", card.points.map(number));
            fact("Blocked by", card.blocked.clone());
        }
        for (name, value) in &card.fields {
            fields = fields.add(part("div", "ot-kb-field").add(part("span", "").say(name)).add(part("b", "").say(value)));
        }
        body = body.add(fields);
        let people = self.people(&look.deck);
        if edit && !people.is_empty() {
            body = body.add(part("div", "ot-kb-pgroup").set("role", "group").set("aria-label", "People").add(part("p", "ot-kb-pname").say("People")).add(part("div", "ot-kb-labels").all(people.iter().map(|person| {
                let on = card.people.iter().any(|known| known.name == person.name);
                button("ot-kb-who", act(Deed::Do(Job::Person(person.name.clone())))).set("aria-pressed", on.to_string()).add(part("span", "").set("aria-hidden", "true").add(avatar(person))).add(part("span", "").say(&person.name))
            }))));
        } else if !card.people.is_empty() {
            body = body.add(part("div", "ot-kb-pgroup").add(part("p", "ot-kb-pname").say("People")).add(stack(&card.people, 8)));
        }
        let labels = self.labels(&look.deck);
        if edit && !labels.is_empty() {
            body = body.add(part("div", "ot-kb-pgroup").set("role", "group").set("aria-label", "Labels").add(part("p", "ot-kb-pname").say("Labels")).add(part("div", "ot-kb-labels").all(labels.iter().map(|label| {
                let on = card.labels.iter().any(|known| known.name == label.name);
                button("ot-kb-label", act(Deed::Do(Job::Label(label.name.clone())))).set("data-hue", hue(self.paint(label))).set("aria-pressed", on.to_string()).say(&label.name)
            }))));
        }
        if edit || !card.steps.is_empty() {
            let done = card.steps.iter().filter(|(_, done)| *done).count();
            let mut group = part("div", "ot-kb-pgroup").add(part("p", "ot-kb-pname").say("Checklist").all((!card.steps.is_empty()).then(|| part("span", "").say(format!("{done} of {}", card.steps.len())))));
            group = group.add(part("ul", "ot-kb-todo").all(card.steps.iter().enumerate().map(|(at, (name, done))| {
                let row = part("li", "").key(format!("{at}-{name}")).add(self.step_box(card, at, name, *done));
                if edit { row.add(self.icon_button("ot-kb-tool", Deed::Untick(card.id.clone(), at), format!("Remove {name}"), icons::x())) } else { row }
            })));
            if edit {
                let draft = Draft::Step(card.id.clone());
                group = match look.mood.draft.as_ref().filter(|(known, _)| *known == draft) {
                    Some((_, text)) => group.add(part("input", "ot-kb-type").set("id", self.draft_box(&draft)).set("type", "text").set("value", text).set("aria-label", "New step").set("placeholder", "Enter adds it").set("autocomplete", "off").on("input", act(Deed::Typed)).on("keydown", act(Deed::TypeKey)).on("blur", act(Deed::TypeOut))),
                    None => group.add(button("ot-kb-add", act(Deed::Write(draft))).add(sign("ot-kb-ic", icons::plus())).say("Add a step")),
                };
            }
            body = body.add(group);
        }
        if let Some(detail) = detail {
            body = body.add(part("div", "ot-kb-pgroup").add(Kid::Own(detail((**card).clone()))));
        }
        out = out.add(body);
        if self.can("archive") || self.can("remove") {
            let mut foot = part("div", "ot-kb-pfoot");
            if self.can("archive") {
                foot = foot.add(self.job_button("ot-kb-btn", Job::Archive, "Archive", icons::archive()));
            }
            if self.can("remove") {
                foot = foot.add(self.job_button("ot-kb-btn", Job::Delete, "Delete", icons::trash()).set("data-danger", ""));
            }
            out = out.add(foot);
        }
        Some(out)
    }

    fn moving<N>(&self, look: &Look<'_, N>) -> String {
        let mood = look.mood;
        let (root, mark) = (format!(".ot-{}", self.mark()), self.mark());
        let mut css = String::new();
        if let Some(width) = self.p.width {
            css += &format!("{root}{{--kb-w:{0}rem;--kb-least:{0}rem;--kb-grow:0}}", width.get().clamp(8.0, 60.0));
        }
        if let Some(tall) = self.tall() {
            css += &format!("{root}{{--kb-tall:{}rem}}", tall.clamp(8.0, 200.0));
        }
        if self.has("pro") || self.has("map") {
            let names: Vec<String> = (0..look.lanes.len()).map(|col| format!("--{mark}-v{col}")).collect();
            css += &format!("@supports(animation-timeline:view()){{{root}{{timeline-scope:{}}}", names.join(","));
            for (col, lane) in look.lanes.iter().enumerate() {
                css += &format!("{root} #{}-lane-{}{{view-timeline:{} inline}}{root} .ot-kb-tab[data-lane=\"{col}\"]{{animation:ot-kb-tab linear;animation-timeline:{};animation-range:entry 65% exit 35%}}", escape(&self.id), short_hash(&lane.id), names[col], names[col]);
            }
            css += "}";
        }
        if let Some(menu) = &mood.menu {
            match (&menu.what, menu.at) {
                (_, Some((x, y))) => css += &format!("{root} .ot-kb-menu{{--kb-x:{x:.0}px;--kb-y:{y:.0}px}}"),
                (what, None) => {
                    let home = match what {
                        What::Card(id) => self.card_id(id),
                        What::Lane(id) => format!("{}-lane-{}-menu", self.id, short_hash(id)),
                        What::Group => format!("{}-group", self.id),
                        What::Sort => format!("{}-sort", self.id),
                        What::View => format!("{}-view", self.id),
                        What::Filter => format!("{}-filter", self.id),
                        What::Move => format!("{}-bulk-move", self.id),
                        What::Set(_, field) => self.pane_id(*field),
                    };
                    css += &format!("#{}{{anchor-name:--{mark}-m}}{root} .ot-kb-menu{{position-anchor:--{mark}-m}}", escape(&home));
                }
            }
        }
        for (at, glider) in mood.glide.iter().enumerate() {
            let (from, to) = (format!("--{mark}-s{at}"), format!("--{mark}-g{at}"));
            css += &format!(
                "{root} .ot-kb-slot[data-at=\"{at}\"]{{anchor-name:{from}}}#{}{{anchor-name:{to}}}{root} .ot-kb-glide[data-at=\"{at}\"]{{position-anchor:{to};left:anchor(left);top:anchor(top);width:anchor-size(width);animation:ot-{mark}-{at} .36s var(--kb-spring) both}}@keyframes ot-{mark}-{at}{{from{{left:anchor({from} left);top:calc(anchor({from} top) - {:.0}px);rotate:0deg}}40%{{rotate:1.5deg}}}}",
                escape(&self.card_id(&glider.id)),
                glider.top
            );
        }
        css
    }
}

fn escape(id: &str) -> String {
    id.chars().map(|letter| if letter.is_ascii_alphanumeric() || letter == '-' || letter == '_' || !letter.is_ascii() { letter.to_string() } else { format!("\\{letter}") }).collect()
}
