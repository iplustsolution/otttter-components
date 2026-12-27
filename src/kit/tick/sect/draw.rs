use super::see::{tally, Found, Sight, Tally};
use super::{why_id, Deed, Entry, Kit, Now, Run, FACES};
use crate::kit::many_css::hue;
use crate::kit::tick::css::OUTER;
use crate::kit::tick::{part, sect_css, sign, whole, Act, Kid, Mind, Part, Slots};
use crate::kit::text::level_of;
use crate::kit::cx;
use crate::{icons, tw, Color, Num, Radius, Variant, Visual};

const TICK: &str = "<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\"><path d=\"M3.6 8.5l2.9 2.9 5.9-6.6\"/></svg>";
const RING: &str = "<svg viewBox=\"0 0 20 20\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"8\"/><circle cx=\"10\" cy=\"10\" r=\"8\"/></svg>";
const ARTS: [&str; 6] = ["aurora", "mesh", "grid", "dots", "waves", "beams"];
const MOST_WATCHED: usize = 60;

struct Shelf<N>(Vec<(&'static str, Option<N>)>);

impl<N> Shelf<N> {
    fn take(&mut self, name: &str) -> Option<N> {
        self.0.iter_mut().find(|(have, _)| *have == name).and_then(|(_, slot)| slot.take())
    }

    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|(have, slot)| *have == name && slot.is_some())
    }
}

fn act(deed: Deed) -> Act {
    Act::Sect(deed)
}

fn push<N>(class: &str, deed: Deed) -> Part<N> {
    part("button", class).set("type", "button").on("click", act(deed))
}

fn tick<N>(class: &str) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::Draw(TICK.into()))
}

fn turn<N>() -> Part<N> {
    sign("ot-fs-spin", icons::loader_circle())
}

fn heading(level: u8) -> &'static str {
    ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level.clamp(1, 6)) - 1]
}

fn safe(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric() || " .%(),-".contains(*c)).collect()
}

fn parity(count: usize) -> &'static str {
    if count % 2 == 0 { "even" } else { "odd" }
}

impl Kit {
    fn sorted(&self) -> bool {
        self.has("switch") || self.has("addable") || self.has("fold")
    }

    fn railed(&self) -> bool {
        self.has("rail") && !self.p.flow()
    }

    fn face(&self) -> Option<&'static str> {
        let all = ["boxed", "banner", "panel", "steps", "ask", "tabs", "spotlight"];
        if self.has("notch") {
            return None;
        }
        if all.iter().chain(&FACES).any(|word| self.has(word)) || (self.sorted() && self.has("card")) || (self.has("card") && self.p.look.color == Some(Color::Danger)) {
            return Some("all");
        }
        (self.has("card") || self.has("inset") || (self.has("table") && !self.has("numbered"))).then_some("body")
    }

    fn mine(&self) -> String {
        format!(".ot-fs-{}", self.uid)
    }

    fn need(&self) -> Tally {
        tally(self.sights().iter().flat_map(|sight| &sight.found))
    }

    fn body_id(&self) -> String {
        format!("{}-body", self.id)
    }

    fn title_id(&self) -> String {
        format!("{}-title", self.id)
    }

    fn text_id(&self) -> String {
        format!("{}-text", self.id)
    }

    fn collapses(&self, live: bool) -> bool {
        live && self.sorted()
    }

    fn sum<N>(&self) -> Option<Part<N>> {
        let given = self.p.progress.map(|share| share.get().clamp(0.0, 1.0));
        let done = self.p.done.unwrap_or(self.has("done"));
        let marked = self.p.icon.is_some() || self.p.step.is_some() || self.railed();
        if given.is_none() && !self.has("progress") && (!done || marked) {
            return None;
        }
        let need = self.need();
        let mut sum = part("span", "ot-fs-sum").key("sum").add(part("span", "ot-fs-ring").set("aria-hidden", "true").add(Kid::Draw(RING.into())).add(tick("ot-fs-ringed")));
        if let Some(share) = given {
            sum = sum.set("role", "img").set("aria-label", format!("{:.0}% done", share * 100.0)).add(part("span", "ot-fs-count").say(format!("{:.0}%", share * 100.0)));
        } else if done {
            sum = sum.add(part("span", "ot-fs-count").say("Done"));
        } else if need.total > 0 {
            sum = sum.add(part("span", "ot-fs-count").set("data-count", "true"));
        } else {
            return None;
        }
        Some(sum)
    }

    fn state<N>(&self) -> Option<Part<N>> {
        self.p.autosave?;
        let busy = self.mark(self.p.busy.as_ref(), "busy", "Saving\u{2026}");
        let saved = self.mark(self.p.saved.as_ref(), "saved", "Saved");
        let edits = self.p.changes.is_some_and(|count| count.get() > 0.0);
        let (tone, text) = match (busy, edits, saved) {
            (Some(text), ..) => ("busy", text),
            (_, true, _) => ("edit", "Editing\u{2026}".into()),
            (_, _, Some(text)) => ("good", text),
            _ => return None,
        };
        let mark = match tone {
            "busy" => turn(),
            "good" => tick("ot-fs-done"),
            _ => part("span", "ot-fs-dot"),
        };
        Some(part("span", "ot-fs-state").set("role", "status").set("data-tone", tone).key(tone).add(mark).say(text))
    }

    fn title<N>(&self, on: bool, live: bool) -> Option<Part<N>> {
        let title = self.p.title.clone()?;
        let class = tw("ot-fs-title", self.p.title_class.as_deref());
        let head = part(heading(level_of(self.p.level, 2)), class).set("id", self.title_id());
        if self.has("fold") && live {
            return Some(head.add(push("ot-fs-open", Deed::Flip).set("aria-expanded", on.to_string()).set("aria-controls", self.body_id()).say(title)));
        }
        Some(head.say(title))
    }

    fn head<N>(&self, now: &Now, live: bool, shelf: &mut Shelf<N>) -> Option<Part<N>> {
        let words = part("div", "ot-fs-words");
        let over = self.p.eyebrow.as_ref().map(|text| part("p", "ot-fs-eyebrow").say(text.clone()));
        let mut line = part("div", "ot-fs-line").all(self.title(now.on, live));
        if let Some(badge) = &self.p.badge {
            line = line.add(part("span", "ot-fs-badge").say(badge.clone()));
        }
        if self.has("required") {
            line = line.add(part("span", "ot-fs-must").set("title", "Required").say("Required"));
        } else if self.has("optional") {
            line = line.add(part("span", "ot-fs-maybe").say("Optional"));
        }
        let learn = self.p.learn.as_ref().map(|href| {
            part("a", "ot-fs-learn").set("href", href.clone()).say(self.p.learn_text.clone().unwrap_or_else(|| "Learn more".into())).add(sign("ot-fs-arrow", icons::arrow_right()))
        });
        let text = self.p.text.as_ref().map(|text| part("p", tw("ot-fs-text", self.p.text_class.as_deref())).set("id", self.text_id()).say(text.clone()));
        let help = self.p.help.as_ref().map(|help| {
            part("details", "ot-fs-help")
                .add(part("summary", "ot-fs-ask").add(sign("ot-fs-mark", icons::info())).say("How this works"))
                .add(part("p", "ot-fs-more").say(help.clone()))
        });
        let folded = self.has("fold").then(|| part("div", "ot-fs-gist").all(shelf.take("summary").map(Kid::Own)).all(self.gist()));
        let bare = line.kids.is_empty() && text.is_none() && over.is_none() && learn.is_none() && help.is_none() && !self.has("switch");
        let mut line = Some(line).filter(|line| !line.kids.is_empty());
        let words = words.all(over).all(line.take()).all(text).all(folded).all(learn).all(help);
        let mut side = part("div", "ot-fs-side").all(self.state()).all(self.sum()).all(shelf.take("tools").map(|tools| part("div", "ot-fs-slot").key("tools").add(Kid::Own(tools))));
        if self.has("switch") {
            let switch = part("input", "ot-fs-switch")
                .set("type", "checkbox")
                .set("role", "switch")
                .set("id", format!("{}-switch", self.id))
                .put("name", self.p.name.clone())
                .when(now.on, "checked", "")
                .when(self.has("disabled"), "disabled", "")
                .on("change", act(Deed::Flip));
            side = side.add(match self.p.title {
                Some(_) => switch.set("aria-labelledby", self.title_id()),
                None => switch.set("aria-label", "Turn this section on"),
            });
        }
        if self.has("addable") && now.on {
            side = side.add(push("ot-fs-tool", Deed::Shut).key("shut").add(sign("ot-fs-mark", icons::x())).say(self.p.remove.clone().unwrap_or_else(|| "Remove".into())));
        }
        if self.has("fold") {
            side = side.add(sign("ot-fs-chevron", icons::chevron_down()));
        }
        let mark = match (self.p.step, &self.p.icon) {
            (_, Some(icon)) => Some(sign("ot-fs-icon", icon.clone()).add(tick("ot-fs-over"))),
            (Some(step), None) => Some(part("span", "ot-fs-icon").set("data-step", "true").set("aria-hidden", "true").add(part("span", "ot-fs-digit").say(step.to_string())).add(tick("ot-fs-over"))),
            _ if self.railed() => Some(part("span", "ot-fs-icon").set("data-dot", "true").set("aria-hidden", "true").add(tick("ot-fs-over"))),
            _ => None,
        };
        let face = shelf.take("face").map(|face| part("span", "ot-fs-who").add(Kid::Own(face)));
        if bare && side.kids.is_empty() && mark.is_none() && face.is_none() {
            return None;
        }
        let side = Some(side).filter(|side| !side.kids.is_empty());
        Some(part("div", tw("ot-fs-head", self.p.head_class.as_deref())).key("head").all(face).all(mark).add(words).all(side))
    }

    fn gist<N>(&self) -> Option<Part<N>> {
        if !self.has("digest") {
            return None;
        }
        let all: Vec<String> = self.sights().iter().map(Sight::digest).filter(|text| !text.is_empty()).collect();
        (!all.is_empty()).then(|| part("span", "").say(all.join(" \u{b7} ")))
    }

    fn link<N>(&self, id: &str, live: bool) -> Part<N> {
        let link = part("a", "ot-fs-jump").set("href", format!("#{id}"));
        if live { link.on("click", act(Deed::Saw(id.into()))) } else { link }
    }

    fn reason<N>(&self, mind: &Mind, text: String) -> Part<N> {
        let told: Vec<String> = self.p.errors.iter().flat_map(|errors| &errors.0).filter_map(|(field, _)| self.p.aim(field)).collect();
        let fields = mind.sect.shown.iter().filter(|field| !told.contains(field));
        fields.fold(part("span", "").say(text), |inner, field| part("span", "").set("id", why_id(field)).add(inner))
    }

    fn alerts<N>(&self, mind: &Mind, live: bool) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let errors = self.p.errors.iter().flat_map(|errors| &errors.0).collect::<Vec<_>>();
        let noted = mind.note.clone().filter(|_| !self.p.flow() && mind.shaken == "step");
        if self.p.error.is_some() || !errors.is_empty() || noted.is_some() {
            let head = self.p.error.clone().or(noted).unwrap_or_else(|| if errors.len() == 1 { "One thing needs a look".into() } else { format!("{} things need a look", errors.len()) });
            let mut list = part("ul", "ot-fs-list");
            let mut told: Vec<String> = Vec::new();
            for (field, why) in &errors {
                let aim = self.p.aim(field);
                let first = aim.clone().filter(|id| !told.contains(id));
                told.extend(first.clone());
                let label = aim.as_ref().and_then(|id| self.sights().iter().flat_map(|sight| &sight.found).find(|found| found.id == *id)).map(|found| found.label.clone());
                let text = label.filter(|label| !label.is_empty()).map_or_else(|| why.clone(), |label| format!("{label}: {why}"));
                list = list.add(part("li", "").put("id", first.map(|id| why_id(&id))).add(match aim {
                    Some(id) => self.link(&id, live).say(text),
                    None => part("span", "").say(text),
                }));
            }
            let words = part("div", "").add(part("p", "ot-fs-alarmed").add(self.reason(mind, head))).all((!errors.is_empty()).then_some(list));
            out.push(part("div", "ot-fs-alarm").key("alarm").set("role", "alert").set("data-shake", parity(mind.shakes)).add(sign("ot-fs-mark", icons::circle_exclamation_point())).add(words));
        }
        if self.has("faults") {
            let mut row = part("div", "ot-fs-faults").key("faults").add(sign("ot-fs-mark", icons::circle_exclamation_point())).add(part("span", "").say("Needs a look:"));
            for (at, found) in self.checked().into_iter().enumerate() {
                row = row.add(self.link(&found.id, live).set("data-at", at.to_string()).say(if found.label.is_empty() { "A field".into() } else { found.label.clone() }));
            }
            out.push(row);
        }
        for (tone, text, icon) in [("good", &self.p.good, icons::circle_check()), ("warn", &self.p.warn, icons::triangle_exclamation_point()), ("note", &self.p.note, icons::info())] {
            if let Some(text) = text {
                out.push(part("p", "ot-fs-say").set("data-tone", tone).set("role", "status").key(format!("{tone} {text}")).add(sign("ot-fs-mark", icon)).add(part("span", "").say(text.clone())));
            }
        }
        out
    }

    fn checked(&self) -> Vec<&Found> {
        let mut out: Vec<&Found> = Vec::new();
        for found in self.sights().iter().flat_map(Sight::seen) {
            if !found.id.is_empty() && found.kind != "button" && !out.iter().any(|have| have.id == found.id || (have.kind == "radio" && found.kind == "radio" && have.name == found.name)) {
                out.push(found);
            }
        }
        out.truncate(MOST_WATCHED);
        out
    }

    fn grid<N>(&self, kids: Vec<N>) -> Part<N> {
        let count = self.p.columns();
        let cells: Vec<Kid<N>> = kids.into_iter().map(Kid::Own).collect();
        part("div", tw("ot-fs-grid", self.p.grid_class.as_deref())).key("grid").set("data-cols", if self.has("inset") || self.has("table") { "1".into() } else { count.to_string() }).all(cells)
    }

    fn bones<N>(&self, count: usize) -> Part<N> {
        let bones = (0..count.max(1)).map(|_| part("div", "ot-fs-bone").add(part("span", "")).add(part("span", "")));
        part("div", "ot-fs-grid").key("bones").set("data-cols", self.p.columns().to_string()).set("data-bones", "true").set("role", "status").set("aria-label", "Loading").all(bones)
    }

    fn veil<N>(&self, inner: Part<N>, reason: &str, shelf: &mut Shelf<N>) -> Part<N> {
        let card = part("div", "ot-fs-locked")
            .add(sign("ot-fs-key", icons::lock()))
            .add(part("p", "ot-fs-locked-title").say(self.p.lock_title.clone().unwrap_or_else(|| "This part is locked".into())))
            .all((!reason.is_empty()).then(|| part("p", "ot-fs-locked-text").say(reason)))
            .all(shelf.take("unlock").map(|unlock| part("div", "ot-fs-unlock").add(Kid::Own(unlock))));
        part("div", "ot-fs-veil").key("veil").add(part("div", "ot-fs-under").set("inert", "").add(inner)).add(card)
    }

    fn feet<N>(&self, shelf: &mut Shelf<N>) -> Option<Part<N>> {
        let actions = shelf.take("actions");
        if actions.is_none() && self.p.actions_text.is_none() {
            return None;
        }
        let align = self.p.align.as_deref().filter(|align| ["start", "center", "end", "between", "stretch"].contains(align)).unwrap_or("end");
        let mut foot = part("div", "ot-fs-foot").key("foot").set("data-align", align).when(self.has("sticky"), "data-stick", "true");
        if let Some(text) = &self.p.actions_text {
            foot = foot.add(part("p", "ot-fs-foot-text").say(text.clone()));
        }
        Some(foot.all(actions.map(|actions| part("div", "ot-fs-acts").add(Kid::Own(actions)))))
    }

    fn row<N>(&self, mind: &Mind, now: &Now, at: usize, entry: &Entry, kid: N) -> Part<N> {
        let (mood, id) = (&mind.sect, entry.id());
        let sorts = self.has("sortable") && !self.p.shut();
        let name = format!("{} {}", self.item(), at + 1);
        let mut row = part("div", "ot-fs-row").set("role", "group").set("aria-label", name.clone());
        if sorts || self.has("numbered") {
            let mut lead = part("div", "ot-fs-lead");
            if sorts {
                lead = lead.add(
                    push("ot-fs-grip", Deed::Tap(id))
                        .set("id", format!("{}-grip", self.row_id(id)))
                        .set("aria-label", format!("Move {name}. Use the up and down arrow keys"))
                        .on("pointerdown", act(Deed::Grab(id)))
                        .on("pointermove", act(Deed::Pull(id)))
                        .on("keydown", act(Deed::Key(id)))
                        .add(sign("", icons::grip_vertical())),
                );
            }
            if self.has("numbered") {
                lead = lead.add(part("span", "ot-fs-digit").set("aria-hidden", "true").say((at + 1).to_string()));
            }
            row = row.add(lead);
        }
        row = row.add(part("div", tw("ot-fs-grid", self.p.grid_class.as_deref())).set("data-cols", self.p.columns().to_string()).add(Kid::Own(kid)));
        let mut tools = part("div", "ot-fs-tools");
        if mood.lifted == Some(id) {
            let last = at + 1 == now.rows.len();
            tools = tools
                .add(push("ot-fs-mini", Deed::Shift(id, false)).key("up").set("aria-label", format!("Move {name} up")).when(at == 0, "disabled", "").add(sign("", icons::arrow_up())))
                .add(push("ot-fs-mini", Deed::Shift(id, true)).key("down").set("aria-label", format!("Move {name} down")).when(last, "disabled", "").add(sign("", icons::arrow_down())));
        }
        if self.has("copies") {
            tools = tools.add(push("ot-fs-mini", Deed::Twin(id)).key("twin").set("aria-label", format!("Copy {name}")).set("title", "Copy").add(sign("", icons::copy())));
        }
        let stuck = now.rows.len() <= self.least();
        tools = tools.add(
            push("ot-fs-mini", Deed::Take(id)).key("bin").set("aria-label", format!("Remove {name}")).set("title", "Remove").set("data-bin", "true").when(stuck, "aria-disabled", "true").add(sign("", icons::trash())),
        );
        let slid = mood.slid.as_ref().filter(|(who, ..)| *who == id).map(|(_, down, count)| format!("{}-{}", if *down { "up" } else { "down" }, parity(*count)));
        part("li", "ot-fs-item")
            .key(format!("r{id}"))
            .set("id", self.row_id(id))
            .set("tabindex", "-1")
            .when(mood.fresh.contains(&id), "data-fresh", "true")
            .when(mood.leaving.contains(&id), "data-leaving", "true")
            .when(mood.drag.as_ref().is_some_and(|drag| drag.id == id), "data-held", "true")
            .when(mood.lifted == Some(id), "data-lifted", "true")
            .put("data-slid", slid)
            .on("pointerover", act(Deed::Over(id)))
            .add(part("fieldset", "ot-fs-slip").set("role", "none").when(mood.leaving.contains(&id), "disabled", "").add(row.add(tools)))
    }

    fn rows<N>(&self, mind: &Mind, now: &Now, kids: Vec<N>) -> Part<N> {
        let mut all = part("div", "ot-fs-lines").key("lines").when(self.has("table"), "data-table", "true");
        if let Some(heads) = self.p.heads.as_ref().filter(|_| !now.rows.is_empty()) {
            all = all.add(part("div", "ot-fs-heads").key("heads").set("aria-hidden", "true").all(heads.iter().map(|head| part("span", "").say(head.clone()))));
        }
        let what = self.item().to_lowercase();
        if now.rows.is_empty() {
            all = all.add(
                part("div", "ot-fs-none")
                    .key("none")
                    .add(sign("ot-fs-none-mark", self.p.icon.clone().unwrap_or_else(|| Visual::from(icons::plus()))))
                    .add(part("p", "").say(self.p.empty.clone().unwrap_or_else(|| format!("No {what} yet")))),
            );
        }
        let items: Vec<Part<N>> = now.rows.iter().zip(kids).enumerate().map(|(at, (entry, kid))| self.row(mind, now, at, entry, kid)).collect();
        if !items.is_empty() {
            all = all.add(part("ol", "ot-fs-rows").key("rows").on("pointerup", act(Deed::Drop)).all(items));
        }
        let full = now.rows.len() >= self.most();
        let label = self.p.add.clone().unwrap_or_else(|| if now.rows.is_empty() { format!("Add {what}") } else { format!("Add another {what}") });
        let mut foot = part("div", "ot-fs-adds").key("adds").add(
            push("ot-fs-add", Deed::Add)
                .key("add")
                .set("id", self.add_id())
                .when(full, "aria-disabled", "true")
                .when(mind.shaken == "add", "data-shake", parity(mind.shakes))
                .add(sign("ot-fs-mark", icons::plus()))
                .say(label),
        );
        if mind.sect.gone.is_some() {
            foot = foot.add(self.regret(format!("{} removed", self.item())));
        }
        if let Some(note) = mind.note.clone().filter(|_| mind.shaken == "add") {
            foot = foot.add(part("p", "ot-fs-hush").set("role", "alert").key(format!("{note}{}", mind.shakes)).say(note));
        }
        if self.p.max.is_some() {
            foot = foot.add(part("span", "ot-fs-tot").key("tot").say(format!("{} of {}", now.rows.len(), self.most())));
        }
        all.add(foot)
    }

    fn regret<N>(&self, what: String) -> Part<N> {
        part("span", "ot-fs-regret").key("regret").add(part("span", "").say(what)).add(push("ot-fs-undo", Deed::Regret).add(sign("ot-fs-mark", icons::undo_2())).say("Undo"))
    }

    fn way<N>(&self, mind: &Mind, now: &Now) -> Part<N> {
        let count = self.steps();
        let look = ["dots", "segments", "bar", "rail", "numbers"].into_iter().find(|look| self.has(look)).unwrap_or(if self.has("ask") { "bar" } else { "numbers" });
        let nav = part("nav", "ot-fs-way").set("data-look", look).set("aria-label", "Steps");
        if look == "bar" {
            let bar = part("div", "ot-fs-bar")
                .set("role", "progressbar")
                .set("aria-label", format!("Step {} of {count}", now.at + 1))
                .set("aria-valuemin", "0")
                .set("aria-valuemax", count.to_string())
                .set("aria-valuenow", now.at.to_string())
                .add(part("span", ""));
            return nav.add(bar);
        }
        let mut list = part("ol", "ot-fs-stops");
        for at in 0..count {
            let title = self.title_of(at);
            let open = at <= mind.sect.seen.max(now.at) || self.has("free");
            let gone = mind.sect.skipped.contains(&at);
            let state = if at == now.at { "now" } else if gone { "skipped" } else if at < now.at || at < mind.sect.seen { "done" } else { "next" };
            let stop = push("ot-fs-stop", Deed::Go(at))
                .set("aria-label", format!("Step {} of {count}: {title}", at + 1))
                .when(at == now.at, "aria-current", "step")
                .when(!open, "aria-disabled", "true")
                .add(part("span", "ot-fs-ball").set("aria-hidden", "true").add(part("span", "ot-fs-digit").say((at + 1).to_string())).add(tick("ot-fs-over")))
                .add(part("span", "ot-fs-stop-title").say(title));
            list = list.add(part("li", "").set("data-state", state).add(stop));
        }
        let ahead = (now.at + 1 < count).then(|| part("span", "").say(format!("Next: {}", self.title_of(now.at + 1))));
        nav.add(list).add(part("p", "ot-fs-where").set("aria-hidden", "true").add(part("b", "").say(format!("Step {} of {count}", now.at + 1))).all(ahead))
    }

    fn review<N>(&self, mind: &Mind) -> Part<N> {
        let mut all = part("div", "ot-fs-review");
        for (at, sight) in self.sights().iter().enumerate() {
            let mut list = part("dl", "ot-fs-facts");
            let mut radios: Vec<&str> = Vec::new();
            for found in sight.seen().filter(|found| found.kind != "file" && !found.label.is_empty()) {
                if found.kind == "radio" && (!found.on || radios.contains(&found.name.as_str())) {
                    continue;
                }
                radios.push(&found.name);
                let text = found.text();
                let value = part("dd", "").when(text.is_empty(), "data-empty", "true").say(if text.is_empty() { "Not filled in".into() } else { text });
                list = list.add(part("div", "").add(part("dt", "").say(found.label.clone())).add(value));
            }
            let title = self.title_of(at);
            let head = part("div", "ot-fs-review-head")
                .add(part("p", "").say(title.clone()))
                .add(push("ot-fs-tool", Deed::Go(at)).set("aria-label", format!("Change {title}")).add(sign("ot-fs-mark", icons::pencil())).say("Change"));
            all = all.add(part("section", "ot-fs-part").when(mind.sect.skipped.contains(&at), "data-skipped", "true").add(head).add(if list.kids.is_empty() || mind.sect.skipped.contains(&at) { part("p", "ot-fs-text").say("Skipped") } else { list }));
        }
        all
    }

    fn flow<N>(&self, mind: &Mind, now: &Now, kids: Vec<N>, shelf: &mut Shelf<N>) -> Vec<Part<N>> {
        let (count, mood) = (self.steps(), &mind.sect);
        let last = now.at + 1 == count;
        if (mood.over || self.p.done == Some(true)) && shelf.has("thanks") {
            let mark = part("span", "ot-fs-cheer").set("aria-hidden", "true").add(tick("ot-fs-over"));
            let again = self.p.again.clone().filter(|_| mood.over).map(|text| push("ot-fs-tool", Deed::Again).say(text));
            return vec![part("div", "ot-fs-thanks").key("thanks").set("role", "status").add(mark).all(shelf.take("thanks").map(Kid::Own)).all(again)];
        }
        let mut stage = part("div", "ot-fs-stage").key("stage").set("data-way", if mood.back { "back" } else { "on" }).set("data-motion", self.p.motion.clone().unwrap_or_else(|| if self.has("ask") { "rise".into() } else { "slide".into() }));
        let mut cells: Vec<Kid<N>> = kids.into_iter().map(Kid::Own).collect();
        if self.has("review") {
            cells.push(self.review(mind).into());
        }
        for (at, kid) in cells.into_iter().enumerate() {
            let on = at == now.at;
            let panel = part("fieldset", "ot-fs-slip")
                .set("id", self.step_id(at))
                .set("tabindex", "-1")
                .set("aria-label", format!("Step {} of {count}: {}", at + 1, self.title_of(at)))
                .when(at > now.at || mood.skipped.contains(&at), "disabled", "")
                .add(part("div", "ot-fs-pane").add(kid));
            stage = stage.add(part("div", "ot-fs-step").key(format!("s{at}")).when(on, "data-on", "true").when(!on, "inert", "").add(panel));
        }
        let busy = self.mark(self.p.busy.as_ref(), "busy", "Working\u{2026}");
        let next = if last { self.p.send.clone().unwrap_or_else(|| "Finish".into()) } else { self.p.next.clone().unwrap_or_else(|| if self.has("ask") { "OK".into() } else { "Continue".into() }) };
        let mut go = part("button", "ot-fs-go").key("go").set("type", if self.has("bare") { "button" } else { "submit" }).when(busy.is_some(), "aria-disabled", "true").when(mind.shaken == "step", "data-shake", parity(mind.shakes));
        go = go.on("click", act(if self.has("bare") { Deed::Submit } else { Deed::Tried }));
        go = match busy {
            Some(text) => go.add(turn()).say(text),
            None => go.add(part("span", "").key(next.clone()).say(next)).add(if last || self.has("ask") { tick("ot-fs-over") } else { sign("ot-fs-arrow", icons::arrow_right()) }),
        };
        let mut feet = part("div", "ot-fs-turns").key("turns");
        let back = push("ot-fs-back", Deed::Back).key("back").when(now.at == 0, "hidden", "").add(sign("ot-fs-arrow", icons::arrow_left())).say(self.p.back.clone().unwrap_or_else(|| "Back".into()));
        let skip = (self.optional(now.at) && !last).then(|| push("ot-fs-back", Deed::Skip).key("skip").say(self.p.skip.clone().unwrap_or_else(|| "Skip".into())));
        if self.has("ask") {
            feet = feet.add(go).add(part("span", "ot-fs-enter").key("enter").set("aria-hidden", "true").say("press ").add(part("b", "").say("Enter \u{21b5}"))).all(skip).add(back);
        } else {
            feet = feet.add(back).add(part("span", "ot-fs-gap").key("gap")).all(skip).add(go);
        }
        let note = mind.note.clone().filter(|_| mind.shaken == "step").map(|note| {
            part("p", "ot-fs-note").set("role", "alert").key(format!("{note}{}", mind.shakes)).add(sign("ot-fs-mark", icons::circle_exclamation_point())).add(self.reason(mind, note))
        });
        let mut flow = part(if self.has("bare") { "div" } else { "form" }, "ot-fs-flow").key("flow").when(self.has("rail"), "data-rail", "true").when(self.has("ask"), "data-ask", "true");
        if !self.has("bare") {
            flow = flow.when(mood.heard, "novalidate", "").on("submit", act(Deed::Submit));
        }
        let main = part("div", "ot-fs-course").add(stage).all(note).add(feet).all(shelf.take("actions").map(|actions| part("div", "ot-fs-extra").add(Kid::Own(actions))));
        vec![flow.add(self.way(mind, now)).add(main)]
    }

    fn tabs<N>(&self, now: &Now, kids: Vec<N>, shelf: &mut Shelf<N>) -> Vec<Part<N>> {
        let mut list = part("div", "ot-fs-tabs").set("role", "tablist").set("aria-label", self.p.title.clone().unwrap_or_else(|| "Sections".into()));
        for at in 0..self.kids {
            let on = at == now.at;
            list = list.add(
                push("ot-fs-tab", Deed::Tab(at)).set("id", self.tab_id(at)).set("role", "tab").set("aria-selected", on.to_string()).set("aria-controls", self.step_id(at)).set("tabindex", if on { "0" } else { "-1" })
                    .on("keydown", act(Deed::Tab(at)))
                    .add(part("span", "").say(self.title_of(at)))
                    .add(part("i", "ot-fs-flag").set("aria-hidden", "true")),
            );
        }
        let mut stage = part("div", "ot-fs-stage").key("stage").set("data-motion", "fade");
        for (at, kid) in kids.into_iter().enumerate() {
            let on = at == now.at;
            let pane = part("div", "ot-fs-slip").set("id", self.step_id(at)).set("role", "tabpanel").set("aria-labelledby", self.tab_id(at)).add(part("div", "ot-fs-pane").set("data-named", "true").add(Kid::Own(kid)));
            stage = stage.add(part("div", "ot-fs-step").key(format!("s{at}")).when(on, "data-on", "true").when(!on, "inert", "").add(pane));
        }
        [part("div", "ot-fs-scroll").key("scroll").add(list), stage].into_iter().chain(self.feet(shelf)).collect()
    }

    fn accordion<N>(&self, mind: &Mind, now: &Now, kids: Vec<N>, shelf: &mut Shelf<N>) -> Vec<Part<N>> {
        let level = level_of(self.p.level, 2) + u8::from(self.p.title.is_some());
        let mut all = part("div", "ot-fs-stack").key("stack");
        for (at, kid) in kids.into_iter().enumerate() {
            let on = at == now.at && !mind.sect.shut;
            let gist = self.sights().get(at).map(Sight::digest).filter(|text| !text.is_empty() && self.has("digest"));
            let head = push("ot-fs-leaf-head", Deed::Fold(at)).set("id", self.tab_id(at)).set("aria-expanded", on.to_string()).set("aria-controls", self.step_id(at))
                .add(part("span", "ot-fs-ball").set("aria-hidden", "true").add(part("span", "ot-fs-digit").say((at + 1).to_string())).add(tick("ot-fs-over")))
                .add(part("span", "ot-fs-leaf-title").say(self.title_of(at)).all(gist.map(|text| part("small", "").say(text))))
                .add(part("i", "ot-fs-flag").set("aria-hidden", "true"))
                .add(sign("ot-fs-chevron", icons::chevron_down()));
            let pane = part("div", "ot-fs-slip").set("id", self.step_id(at)).set("role", "group").set("aria-labelledby", self.tab_id(at)).add(part("div", "ot-fs-pane").set("data-named", "true").add(Kid::Own(kid)));
            all = all.add(
                part("div", "ot-fs-leaf").key(format!("l{at}")).when(on, "data-on", "true").set("data-at", at.to_string())
                    .add(part(heading(level), "ot-fs-leaf-top").add(head))
                    .add(part("div", "ot-fs-step").when(on, "data-on", "true").when(!on, "inert", "").add(pane)),
            );
        }
        std::iter::once(all).chain(self.feet(shelf)).collect()
    }

    fn save_bar<N>(&self, mind: &Mind) -> Option<Part<N>> {
        if self.p.autosave.is_some() {
            return None;
        }
        let edits = self.p.changes.map_or(0, |count| count.get() as usize);
        let usual = match edits {
            0 => "You have unsaved changes".to_string(),
            1 => "1 unsaved change".into(),
            count => format!("{count} unsaved changes"),
        };
        let dirty = self.mark(self.p.dirty.as_ref(), "dirty", &usual).or_else(|| (edits > 0 && self.p.save.is_some()).then(|| usual.clone()));
        let busy = self.mark(self.p.busy.as_ref(), "busy", "Saving\u{2026}").filter(|_| self.p.save.is_some());
        let saved = self.mark(self.p.saved.as_ref(), "saved", "Saved just now");
        if self.p.dirty.is_none() && !self.has("dirty") && self.p.save.is_none() && self.p.saved.is_none() && !self.has("saved") {
            return None;
        }
        let (tone, text) = match (&busy, &dirty, &saved) {
            (Some(text), ..) => ("busy", text.clone()),
            (_, Some(text), _) => ("dirty", text.clone()),
            (_, _, Some(text)) => ("good", text.clone()),
            _ => ("", String::new()),
        };
        let shakes = whole(self.p.nudge).unwrap_or(0) + if mind.shaken == "step" { mind.shakes } else { 0 };
        let mut pill = part("div", "ot-fs-pill").set("data-tone", tone).when(shakes > 0, "data-shake", parity(shakes));
        pill = pill.add(match tone {
            "busy" => turn(),
            "good" => tick("ot-fs-done"),
            _ => part("span", "ot-fs-dot").set("aria-hidden", "true"),
        });
        pill = pill.add(part("span", "ot-fs-pill-text").set("role", "status").say(text));
        if tone == "dirty" || tone == "busy" {
            let can = |run: &Option<Run>| run.is_some();
            if can(&self.p.discard) || can(&self.p.revert) {
                pill = pill.add(push("ot-fs-drop", Deed::Discard).when(tone == "busy", "disabled", "").say("Undo"));
            }
            if can(&self.p.save) {
                pill = pill.add(push("ot-fs-keep", Deed::Save).when(tone == "busy", "disabled", "").say("Save"));
            }
        }
        Some(part("div", "ot-fs-float").key("float").when(!tone.is_empty(), "data-on", tone).when(tone.is_empty(), "inert", "").add(part("div", "ot-fs-slip").add(pill)))
    }

    fn cover<N>(&self) -> Option<Part<N>> {
        let art = self.p.cover.clone().or_else(|| self.has("banner").then(|| "aurora".into()))?;
        let cover = part("div", "ot-fs-cover").key("cover");
        Some(if ARTS.contains(&art.as_str()) { cover.set("data-art", art).set("aria-hidden", "true") } else { cover.add(part("img", "").set("src", art).set("alt", "")) })
    }

    fn probes<N>(&self, mind: &Mind, now: &Now) -> Option<Part<N>> {
        let watches = self.p.live == Some(true) && (self.p.flow() || self.p.save.is_some());
        watches.then(|| {
            let mut all = part("div", "ot-fs-probe").key("probe").set("aria-hidden", "true");
            for (at, found) in self.checked().into_iter().enumerate() {
                let place = self.sights().iter().position(|sight| sight.found.iter().any(|one| one.id == found.id)).unwrap_or(0);
                if self.p.flow() && (place > now.at || mind.sect.skipped.contains(&place)) {
                    continue;
                }
                all = all
                    .add(part("i", format!("ot-fs-b{at}")).key(format!("b{}", found.id)).on("animationstart", act(Deed::Bad(found.id.clone()))))
                    .add(part("i", format!("ot-fs-g{at}")).key(format!("g{}", found.id)).on("animationstart", act(Deed::Good(found.id.clone()))));
            }
            all
        })
    }

    fn rules(&self, now: &Now, live: bool) -> String {
        let mine = self.mine();
        let mut out = String::new();
        let mut rule = |select: String, body: String| out.push_str(&format!("{select}{{{body}}}"));
        if self.has("progress") || self.railed() || self.has("done") || self.p.progress.is_some() || self.p.done.is_some() {
            let need = self.need();
            let names: Vec<String> = (0..need.picks.len()).map(|at| format!("--fs-{}-{at}", self.uid)).collect();
            for (pick, name) in need.picks.iter().zip(&names) {
                rule(format!("{mine}:has({pick}:invalid)"), format!("{name}:1"));
            }
            let left = names.iter().fold(need.empty.to_string(), |sum, name| format!("{sum} + var({name},0)"));
            let total = need.total.max(1);
            let done = self.p.done.unwrap_or(self.has("done"));
            match (self.p.progress.map(Num::get), done) {
                (_, true) => rule(format!("{mine}>.ot-fs-hold"), "--fs-p:1".into()),
                (Some(share), _) => rule(format!("{mine}>.ot-fs-hold"), format!("--fs-p:{:.3}", share.clamp(0.0, 1.0))),
                _ => rule(format!("{mine}>.ot-fs-hold"), format!("--fs-n:calc({total} - ({left}));--fs-p:calc(({total} - ({left}))/{total});--fs-t:\"{total}\"")),
            }
            if need.total > 0 && need.empty == 0 && self.p.progress.is_none() {
                let all = need.picks.join(",");
                rule(format!("{mine}:not(:has(:is({all}):invalid))>.ot-fs-hold"), "--fs-tick:1;--fs-tock:0".into());
            }
            if done || self.p.progress.is_some_and(|share| share.get() >= 1.0) {
                rule(format!("{mine}>.ot-fs-hold"), "--fs-tick:1;--fs-tock:0".into());
            }
        }
        if self.has("faults") {
            for (at, found) in self.checked().into_iter().enumerate() {
                if let Some(pick) = found.pick() {
                    rule(format!("{mine}:has({pick}:user-invalid) .ot-fs-faults"), "display:flex".into());
                    rule(format!("{mine}:has({pick}:user-invalid) .ot-fs-jump[data-at=\"{at}\"]"), "display:inline".into());
                }
            }
        }
        if live && (self.p.flow() || self.p.save.is_some()) {
            for (at, found) in self.checked().into_iter().enumerate() {
                if let Some(pick) = found.pick() {
                    rule(format!("{mine}:has({pick}:invalid) .ot-fs-b{at},{mine}:not(:has({pick}:invalid)) .ot-fs-g{at}"), "display:block".into());
                }
            }
        }
        if self.has("tabs") || self.has("accordion") {
            for (at, sight) in self.sights().iter().enumerate() {
                let picks: Vec<String> = sight.seen().filter(|found| found.kind != "button").filter_map(Found::pick).collect();
                let need = tally(&sight.found);
                let spot = if self.has("tabs") { format!(" .ot-fs-tab:nth-child({})", at + 1) } else { format!(" .ot-fs-leaf[data-at=\"{at}\"]") };
                if !picks.is_empty() {
                    rule(format!("{mine}:has(:is({}):user-invalid){spot} .ot-fs-flag", picks.join(",")), "scale:1".into());
                }
                if self.has("accordion") && need.total > 0 && need.empty == 0 {
                    rule(format!("{mine}:not(:has(:is({}):invalid)){spot}", need.picks.join(",")), "--fs-tick:1;--fs-tock:0".into());
                }
            }
        }
        if self.p.flow() {
            let count = self.steps().max(1);
            rule(format!("{mine}>.ot-fs-hold"), format!("--fs-at:{};--fs-of:{count}", now.at));
        }
        let cols = self.p.columns();
        if let Some(spans) = &self.p.spans {
            let (wide, half) = sect_css::stages(cols);
            let (mut all, mut some) = (String::new(), String::new());
            for (at, span) in spans.0.iter().enumerate() {
                let full = *span == 0 || *span >= cols;
                let cell = format!("{mine} .ot-fs-grid[data-cols=\"{cols}\"]>:nth-child({})", at + 1);
                all.push_str(&format!("{cell}{{grid-column:{}}}", if full { "1/-1".into() } else { format!("span {span}") }));
                some.push_str(&format!("{cell}{{grid-column:{}}}", if *span == 0 || span * 2 > cols { "1/-1" } else { "auto" }));
            }
            out.push_str(&format!("@container ot-fs (min-width:{wide}rem){{{all}}}"));
            if half < wide {
                out.push_str(&format!("@container ot-fs (min-width:{half}rem) and (max-width:{wide}rem){{{some}}}"));
            }
        }
        if let Some(widths) = &self.p.widths {
            let widths = safe(widths);
            out.push_str(&format!("@container ot-fs (min-width:36rem){{{mine} .ot-fs-lines .ot-fs-grid,{mine} .ot-fs-heads{{grid-template-columns:{widths}}}}}"));
        }
        out
    }

    pub(super) fn view<N>(&self, mind: &Mind, now: &Now, slots: Slots<N>, live: bool) -> Part<N> {
        let look = &self.p.look;
        let (title, text) = (self.p.title.is_some(), self.p.text.is_some());
        let mut shelf = Shelf(self.held.iter().copied().zip(slots.panels.into_iter().map(Some)).collect());
        let coat: Vec<&str> = FACES.iter().copied().filter(|word| look.has(word)).collect();
        let paint = match look.variant {
            Some(Variant::Soft) => Some("soft"),
            Some(Variant::Outline | Variant::Dashed) => Some("outline"),
            Some(Variant::Ghost | Variant::Link) => Some("ghost"),
            Some(Variant::Gradient) => Some("gradient"),
            Some(Variant::Shadow) => Some("shadow"),
            _ => None,
        };
        let mut root = part("fieldset", look.finish(&cx(&["ot-fs", OUTER, sect_css::THEME, &format!("ot-fs-{}", self.uid)])))
            .set("id", self.id.clone())
            .set("data-fs", cx(&look.words))
            .set("data-hue", look.color.map_or("ink", hue))
            .set("data-size", look.pick(["xs", "sm", "md", "lg", "xl"]))
            .put("data-round", look.radius.map(|radius: Radius| radius.pick(["0", "sm", "md", "lg", "xl", "full"]).into()))
            .put("data-paint", paint.map(Into::into))
            .put("data-coat", (!coat.is_empty()).then(|| coat.join(" ")))
            .when(live && self.p.live == Some(true), "data-live", "true")
            .when(self.has("optional"), "data-optional", "true")
            .when(self.has("disabled"), "disabled", "");
        root.main = true;
        if self.mark(self.p.busy.as_ref(), "busy", "").is_some() {
            root = root.set("aria-busy", "true");
        }
        let away = self.has("addable") && !now.on;
        if title && !away {
            root = root.set("aria-labelledby", self.title_id());
        }
        if text && !away {
            root = root.set("aria-describedby", self.text_id());
        }
        let mut head = if away { None } else { self.head(now, live, &mut shelf) };
        if self.has("notch") {
            root = root.all(head.take().map(|head| part("legend", "ot-fs-legend").add(head)));
        }
        let css = sect_css::sheet(&sect_css::Wants {
            words: &look.words,
            hue: look.color.map(hue),
            paint,
            cover: self.p.cover.is_some() || self.has("banner") || shelf.has("face"),
            icon: self.p.icon.is_some() || self.p.step.is_some() || self.railed(),
            sum: self.has("progress") || self.has("done") || self.p.done.is_some() || self.p.progress.is_some(),
            help: self.p.help.is_some() || self.p.learn.is_some(),
            rows: self.p.landing.is_some() || !now.rows.is_empty(),
            locked: self.mark(self.p.lock.as_ref(), "locked", "").is_some(),
            bones: self.p.skeleton.unwrap_or(self.has("skeleton")),
            state: self.p.autosave.is_some(),
            float: self.p.dirty.is_some() || self.p.saved.is_some() || self.p.save.is_some() || self.has("dirty") || self.has("saved"),
            more: self.rules(now, live),
        });
        root = root.add(part("style", "").add(Kid::Text(css)));
        let face = self.face();
        let mut view = part("div", "ot-fs-view").key("view").when(face == Some("all") && !away, "data-face", "true").all(self.cover().filter(|_| !away));
        let mut body = part("div", tw("ot-fs-body", self.p.body_class.as_deref())).key("body").set("id", self.body_id()).when(face == Some("body"), "data-face", "true");
        let main: Vec<Part<N>> = if self.p.skeleton.unwrap_or(self.has("skeleton")) {
            vec![self.bones(slots.kids.len())]
        } else if self.p.flow() {
            self.flow(mind, now, slots.kids, &mut shelf)
        } else if self.has("tabs") {
            self.tabs(now, slots.kids, &mut shelf)
        } else if self.has("accordion") {
            self.accordion(mind, now, slots.kids, &mut shelf)
        } else {
            let inner = if self.p.landing.is_some() || !now.rows.is_empty() { self.rows(mind, now, slots.kids) } else { self.grid(slots.kids) };
            let inner = match self.mark(self.p.lock.as_ref(), "locked", "") {
                Some(reason) => self.veil(inner, &reason, &mut shelf),
                None => inner,
            };
            let foot = self.feet(&mut shelf);
            std::iter::once(inner).chain(foot).collect()
        };
        let end = shelf.take("footer").map(|footer| part("div", "ot-fs-end").key("end").add(Kid::Own(footer)));
        let (within, after) = if self.has("inset") && face == Some("body") { (None, end) } else { (end, None) };
        body = body.all(self.alerts(mind, live)).all(main).all(within);
        if self.collapses(live) {
            let off = !now.on && (self.has("switch") || self.has("addable"));
            let fold = part("div", "ot-fs-step").key("fold").when(now.on, "data-on", "true").when(!now.on, "inert", "");
            let fold = fold.add(part("fieldset", "ot-fs-slip").set("role", "none").when(off, "disabled", "").add(body));
            if self.has("addable") {
                let mut foot = part("div", "ot-fs-adds").key("adds").when(now.on, "hidden", "").add(
                    push("ot-fs-add", Deed::Open).set("id", self.add_id()).set("aria-expanded", now.on.to_string()).set("aria-controls", self.body_id()).when(self.has("disabled"), "disabled", "")
                        .add(sign("ot-fs-mark", self.p.icon.clone().unwrap_or_else(|| Visual::from(icons::plus()))))
                        .say(self.p.add.clone().unwrap_or_else(|| format!("Add {}", self.p.title.as_deref().unwrap_or("more").to_lowercase()))),
                );
                if mind.sect.regret {
                    foot = foot.add(self.regret(format!("{} removed", self.p.title.as_deref().unwrap_or("Section"))));
                }
                view = view.add(foot);
            }
            view = view.all(head).add(fold);
        } else if self.has("fold") {
            let details = part("details", "ot-fs-details").when(self.p.open == Some(true), "open", "").put("name", self.p.group.clone());
            view = view.add(details.add(part("summary", "ot-fs-summary").all(head)).add(body));
        } else {
            view = view.all(head).add(body).all(after);
        }
        let mut hold = part("div", "ot-fs-hold").add(view).all(self.save_bar(mind)).all(self.probes(mind, now));
        if live {
            hold = hold.add(part("span", "ot-fs-live").key("live").set("role", "status").say(mind.said.clone()));
        }
        root.add(hold)
    }
}
