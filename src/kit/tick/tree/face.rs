use std::collections::{HashMap, HashSet};

use super::live::{Deed, Drag, Edit, Job, Kit, Mood};
use super::plan::{ticks, Line, Plan};
use super::twig::TreeData;
use super::view::{bones, drawn, head, icon, root, text, trouble, Eye};
use super::{sign, Extra};
use crate::kit::many_css::hue;
use crate::kit::tick::{button, part, plural, tree_css, Act, Kid, Part};
use crate::kit::{cx, grouped, short_hash};
use crate::{icons, Color, Visual};

const SPARE: usize = 12;
const SLIDE: f64 = 14.0;

struct Scene<'a> {
    kit: &'a Kit,
    mood: &'a Mood,
    data: &'a TreeData,
    raw: &'a TreeData,
    plan: &'a Plan,
    eye: Eye<'a>,
    chosen: HashSet<String>,
    ticks: Vec<u8>,
    now: Option<usize>,
    path: Vec<usize>,
    row: f64,
}

fn act(deed: Deed) -> Act {
    Act::Tree(deed)
}

fn tool<N>(visual: impl Into<Visual>, name: &str, deed: Deed) -> Part<N> {
    button("ot-tv-tool", act(deed)).set("aria-label", name).set("title", name).add(icon(visual))
}

fn field<N>(class: &str) -> Part<N> {
    part("input", class).set("form", "").set("autocomplete", "off").set("autocapitalize", "off").set("spellcheck", "false")
}

fn picture(job: Job) -> Option<Visual> {
    Some(match job {
        Job::Open => icons::arrow_up_right().into(),
        Job::Rename => icons::pencil().into(),
        Job::File => icons::file_plus().into(),
        Job::Folder => icons::folder_plus().into(),
        Job::Cut => icons::scissors().into(),
        Job::Copy => icons::copy().into(),
        Job::Paste => icons::clipboard_paste().into(),
        Job::Double => icons::files().into(),
        Job::Path => icons::link().into(),
        Job::Several => icons::list_checks().into(),
        Job::Delete => icons::trash().into(),
        Job::Own(_) | Job::Order(_) | Job::Given => return None,
    })
}

fn steady<N>(mut whole: Part<N>) -> Part<N> {
    let mut used: HashMap<String, usize> = HashMap::new();
    for kid in &mut whole.kids {
        if let Kid::Part(inner) = kid {
            let class = inner.attrs.iter().find(|(name, _)| *name == "class").and_then(|(_, value)| value.split(' ').next()).unwrap_or(inner.tag);
            let turn = used.entry(class.to_string()).or_default();
            *turn += 1;
            inner.key.get_or_insert_with(|| format!("{class} {turn}"));
        }
    }
    whole
}

impl Scene<'_> {
    fn id(&self, at: usize) -> &str {
        &self.data.leaves()[at].id
    }

    fn guides<N>(&self, deep: usize, at: usize) -> Vec<Part<N>> {
        let above = self.data.above(at);
        (0..deep)
            .map(|level| {
                let lit = above.get(level).is_some_and(|up| self.path.get(level) == Some(up));
                part("i", "ot-tv-g").when(lit, "data-lit", "")
            })
            .collect()
    }

    fn row<N>(&self, spot: usize, line: Line, puts: &mut HashMap<String, N>) -> Part<N> {
        let (kit, mood) = (self.kit, self.mood);
        let leaf = &self.data.leaves()[line.at];
        let id = leaf.id.to_string();
        let own = kit.row_id(&id);
        let chosen = self.chosen.contains(&id);
        let off = leaf.twig.has("disabled");
        let editing = mood.edit.as_ref().filter(|edit| edit.id.as_deref() == Some(&*id));
        let twist = if line.folder && !leaf.twig.has("disabled") {
            self.eye.twist().on("click", act(Deed::Twist(id.clone()))).when(line.open, "data-open", "")
        } else {
            part("span", "ot-tv-tw").set("aria-hidden", "true")
        };
        let waits = kit.waits(mood, leaf, self.raw);
        let sign = if waits { Some(part("span", "ot-tv-ic ot-tv-spin").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::loader_circle())))) } else { self.eye.sign(line.at) };
        let mark = kit.checks().then(|| {
            let state = self.ticks[line.at];
            let shape = if state == 1 { "<path d=\"M4.500 8h7\"/>" } else { "<path d=\"M4 8.400l2.700 2.700L12 5.500\"/>" };
            part("span", "ot-tv-box").set("aria-hidden", "true").set("data-on", ["none", "some", "all"][usize::from(state)]).on("click", act(Deed::Tick(id.clone()))).add(Kid::Draw(sign::drawing(shape)))
        });
        let name = match editing {
            Some(edit) => self.editor(edit),
            None => self.eye.name(line.at),
        };
        let mut tail = self.eye.tail(line.at);
        if let Some(node) = puts.remove(&id) {
            tail.push(part("span", "ot-tv-put").add(Kid::Own(node)));
        }
        let drag = mood.drag.as_ref().filter(|drag| drag.live);
        let into = drag.filter(|drag| drag.why.is_none()).and_then(|drag| drag.aim.as_ref()).filter(|aim| aim.line.is_none()).and_then(|aim| aim.into);
        let within = into.is_some_and(|into| (into..self.data.end(into)).contains(&line.at));
        let carried = drag.is_some_and(|drag| drag.ids.iter().filter_map(|id| self.data.find(id)).any(|top| (top..self.data.end(top)).contains(&line.at)));
        let old = mood.glide.as_ref().map(|glide| (glide.mark % 2 == 0, glide.spots.get(&leaf.id).copied()));
        let moved = old.filter(|(_, was)| *was != Some(spot)).map(|(even, was)| match (was.is_some(), even) {
            (true, true) => "slide-a",
            (true, false) => "slide-b",
            (false, _) => "rise",
        });
        let cut = mood.clip.as_ref().is_some_and(|(cut, ids)| *cut && ids.contains(&id));
        let now = self.now == Some(spot);
        let mut row = self.eye.dress(part("div", crate::tw("ot-tv-row", kit.p.item_class.as_deref())), line.at)
            .key(own.clone())
            .set("id", own.clone())
            .set("role", "treeitem")
            .set("aria-label", leaf.twig.name.clone())
            .set("aria-level", (line.deep + 1).to_string())
            .set("aria-posinset", line.place.to_string())
            .set("aria-setsize", line.count.to_string())
            .set("tabindex", "-1")
            .put("aria-expanded", line.folder.then(|| line.open.to_string()))
            .put("aria-selected", kit.picks().then(|| chosen.to_string()))
            .put("aria-checked", kit.checks().then(|| ["false", "mixed", "true"][usize::from(self.ticks[line.at])].to_string()))
            .when(off, "aria-disabled", "true")
            .when(waits, "aria-busy", "true")
            .when(chosen, "data-on", "")
            .when(now, "data-now", "")
            .when(cut, "data-cut", "")
            .when(carried, "data-lift", "")
            .when(within, "data-into", "")
            .when(into == Some(line.at), "data-target", "")
            .when(mood.fresh.contains(&id), "data-fresh", "")
            .put("data-move", moved.map(Into::into))
            .on("click", act(Deed::Row(id.clone())))
            .on("dblclick", act(Deed::Twice(id.clone())));
        if kit.menus() && !off {
            row = row.on("contextmenu", act(Deed::Menu(Some(id.clone()), false)));
        }
        if (kit.drags() || kit.menus()) && editing.is_none() {
            row = row.on("pointerdown", act(Deed::Press(id.clone(), false)));
        }
        if kit.menus() && !off {
            tail.push(tool(icons::ellipsis(), &format!("Actions for {}", leaf.twig.name), Deed::Menu(Some(id.clone()), false)).set("tabindex", "-1").set("data-more", ""));
        }
        if kit.drags() && mood.coarse && !off && !leaf.twig.has("locked") {
            tail.push(part("span", "ot-tv-grip").set("aria-hidden", "true").on("pointerdown", act(Deed::Press(id, true))).add(icon(icons::grip_vertical())));
        }
        row.all(self.guides(line.deep, line.at)).add(twist).all(mark).all(sign).all(name).all((!tail.is_empty() && editing.is_none()).then(|| part("span", "ot-tv-end").all(tail)))
    }

    fn editor<N>(&self, edit: &Edit) -> Vec<Part<N>> {
        let id = format!("{}-edit", self.kit.id);
        let why = format!("{id}-why");
        let name = match (&edit.id, edit.folder) {
            (Some(_), _) => "New name",
            (None, true) => "Name of the new folder",
            (None, false) => "Name of the new file",
        };
        let field = field("ot-tv-edit")
            .set("id", id)
            .set("aria-label", name)
            .set("value", edit.text.clone())
            .when(edit.id.is_none(), "placeholder", if edit.folder { "Folder name" } else { "Name" })
            .when(edit.bad.is_some(), "aria-invalid", "true")
            .put("aria-describedby", edit.bad.as_ref().map(|_| why.clone()))
            .on("input", act(Deed::Draft))
            .on("keydown", act(Deed::DraftKey))
            .on("blur", act(Deed::Leave(edit.mark)))
            .on("click", act(Deed::Settle))
            .on("pointerdown", act(Deed::Settle));
        let told = edit.bad.as_ref().map(|bad| part("span", "ot-tv-why").set("id", why).set("role", "alert").say(bad.clone()));
        vec![part("span", "ot-tv-pen").add(field).all(told)]
    }

    fn draft<N>(&self, edit: &Edit) -> Part<N> {
        let under = edit.into.as_deref().and_then(|id| self.data.find(id));
        let deep = under.map_or(0, |at| self.data.leaves()[at].deep + 1);
        let tint = self.kit.p.look.color.filter(|color| *color != Color::Default).map(hue);
        part("div", "ot-tv-row")
            .key("draft")
            .set("role", "none")
            .set("data-draft", "")
            .all((0..deep).map(|_| part::<N>("i", "ot-tv-g")))
            .add(part("span", "ot-tv-tw"))
            .add(drawn(&edit.text, edit.folder, tint))
            .all(self.editor(edit))
    }

    fn failure<N>(&self, line: Line) -> Option<Part<N>> {
        let leaf = &self.data.leaves()[line.at];
        let why = leaf.twig.failed.as_ref().filter(|_| line.open && !self.kit.waits(self.mood, leaf, self.raw))?;
        Some(
            part("div", "ot-tv-row")
                .key(format!("{}-failed", self.kit.row_id(&leaf.id)))
                .set("role", "none")
                .set("data-failed", "")
                .all((0..=line.deep).map(|_| part::<N>("i", "ot-tv-g")))
                .add(part("span", "ot-tv-tw"))
                .add(icon(icons::circle_exclamation_point()))
                .add(text("ot-tv-nm", why.clone()))
                .add(button("ot-tv-again", act(Deed::Retry(leaf.id.to_string()))).say("Try again")),
        )
    }

    fn pinned<N>(&self) -> Option<Part<N>> {
        let pins = if self.kit.has("sticky") && self.mood.top > 0 { self.plan.pinned(self.data, self.mood.top) } else { Vec::new() };
        (!pins.is_empty()).then(|| {
            part("div", "ot-tv-pins").set("aria-hidden", "true").add(part("div", "ot-tv-pinned").all(pins.into_iter().map(|at| {
                let leaf = &self.data.leaves()[at];
                part("div", "ot-tv-row")
                    .set("data-folder", "")
                    .on("click", act(Deed::Go(leaf.id.to_string())))
                    .all(self.guides(leaf.deep, at))
                    .add(self.eye.twist().set("data-open", ""))
                    .all(self.eye.sign(at))
                    .all(self.eye.name(at))
            })))
        })
    }

    fn styles(&self, drawn: &[usize]) -> String {
        let scope = format!(".{}", self.kit.scope());
        let px = |value: f64| format!("{value:.1}px");
        let total = self.plan.lines.len();
        let mut out = format!("{scope}{{--tv-row:{}}}{scope} .ot-tv-hold{{top:{}}}", px(self.row), px(self.now.unwrap_or(0) as f64 * self.row));
        if let Some(height) = self.kit.height() {
            out.push_str(&format!("{scope} .ot-tv-view{{max-height:{}}}", px(height)));
        }
        let mut next = 0;
        for spot in drawn.iter().copied().chain([total]) {
            if spot > next {
                out.push_str(&format!("{scope} [data-gap=\"{next}\"]{{height:{}}}", px((spot - next) as f64 * self.row)));
            }
            next = spot + 1;
        }
        if let Some(glide) = &self.mood.glide {
            for spot in drawn {
                let id = &self.data.leaves()[self.plan.lines[*spot].at].id;
                if let Some(was) = glide.spots.get(id).filter(|was| *was != spot) {
                    let far = (*was as f64 - *spot as f64).clamp(-SLIDE, SLIDE) * self.row;
                    out.push_str(&format!("[id=\"{}\"]{{--tv-y:{}}}", self.kit.row_id(id), px(far)));
                }
            }
        }
        if let Some(menu) = &self.mood.menu {
            let jobs = self.kit.jobs(self.mood);
            let tall = jobs.len() * 34 + jobs.iter().filter(|(.., rule)| *rule).count() * 11 + 14;
            out.push_str(&format!("{scope} .ot-tv-menu{{left:min({},calc(100vw - 15rem));top:max(8px,min({},calc(100dvh - {tall}px)))}}", px(menu.at.0), px(menu.at.1)));
        }
        if let Some(drag) = self.mood.drag.as_ref().filter(|drag| drag.live) {
            out.push_str(&format!("{scope} .ot-tv-fly{{left:{};top:{}}}", px(drag.at.0), px(drag.at.1)));
            if let Some((edge, deep)) = drag.aim.as_ref().and_then(|aim| aim.line) {
                out.push_str(&format!("{scope} .ot-tv-line{{top:{};--tv-deep:{deep}}}", px((edge as f64 * self.row).max(4.0))));
            }
        }
        out
    }

    fn window(&self) -> Vec<usize> {
        let total = self.plan.lines.len();
        let Some(height) = self.kit.height() else { return (0..total).collect() };
        let fit = (height / self.row).ceil() as usize;
        let top = self.mood.top.min(total.saturating_sub(fit));
        let (from, to) = (top.saturating_sub(SPARE), (top + fit + SPARE + 6).min(total));
        let mut out: Vec<usize> = (from..to).collect();
        out.extend(self.now);
        out.extend(self.mood.drag.iter().flat_map(|drag| drag.ids.first()).filter_map(|id| self.plan.spot(self.data, id)));
        out.sort_unstable();
        out.dedup();
        out.retain(|spot| *spot < total);
        out
    }

    fn fly<N>(&self, drag: &Drag) -> Part<N> {
        let first = drag.ids.first().and_then(|id| self.data.find(id));
        let place = drag.aim.as_ref().map(|aim| self.data.place(aim.into));
        let more = drag.ids.len().saturating_sub(1);
        part("div", "ot-tv-fly")
            .set("aria-hidden", "true")
            .when(drag.why.is_some(), "data-no", "")
            .when(more > 0, "data-pile", "")
            .add(
                part("span", "ot-tv-card")
                    .all(first.and_then(|at| self.eye.sign(at)))
                    .all(first.map(|at| text("ot-tv-nm", self.data.leaves()[at].twig.name.clone())))
                    .all((more > 0).then(|| text("ot-tv-badge", format!("+{more}")))),
            )
            .all(drag.why.clone().or_else(|| place.map(|place| format!("To {place}"))).map(|say| text("ot-tv-to", say)))
    }

    fn menu<N>(&self) -> Vec<Part<N>> {
        let Some(menu) = &self.mood.menu else { return Vec::new() };
        let jobs = self.kit.jobs(self.mood);
        let order = self.kit.order(self.mood);
        let items = jobs.into_iter().enumerate().flat_map(|(at, (job, name, hint, rule))| {
            let on = match job {
                Job::Order(how) => order.is_some_and(|(now, _)| now == how),
                Job::Given => order.is_none(),
                _ => false,
            };
            let lead = match picture(job) {
                Some(visual) => icon(visual),
                None if on => icon(icons::check()),
                None => part("span", "ot-tv-i").set("aria-hidden", "true"),
            };
            let keys = match hint {
                "" => None,
                letter if letter.len() == 1 => Some(part("kbd", "ot-tv-kbd").set("aria-hidden", "true").say(format!("\u{2318} {letter}"))),
                word => Some(part("kbd", "ot-tv-kbd").set("aria-hidden", "true").say(word)),
            };
            let item = button("ot-tv-do", act(Deed::Do(job)))
                .set("id", format!("{}-do-{at}", self.kit.id))
                .set("role", if menu.orders { "menuitemradio" } else { "menuitem" })
                .when(menu.orders, "aria-checked", if on { "true" } else { "false" })
                .set("tabindex", "-1")
                .when(menu.hot == Some(at), "data-hot", "")
                .when(job == Job::Delete, "data-bad", "")
                .on("pointerenter", act(Deed::Hot(at)))
                .add(lead)
                .add(text("ot-tv-nm", name))
                .all(keys);
            rule.then(|| part("span", "ot-tv-rule").set("role", "separator")).into_iter().chain([item])
        });
        let many = self.chosen.len();
        let label = if menu.orders { "Sort by".into() } else { self.mood.now.as_deref().and_then(|id| self.data.name_of(id)).filter(|_| many < 2).unwrap_or_else(|| if many > 1 { plural(many, "item", "items") } else { "Actions".into() }) };
        vec![
            part("button", "ot-tv-veil").key("veil").set("type", "button").set("tabindex", "-1").set("aria-label", "Close the menu").on("click", act(Deed::Shut)).on("contextmenu", act(Deed::Shut)),
            part("div", "ot-tv-menu").key(format!("menu {:?}", menu.at)).set("id", format!("{}-menu", self.kit.id)).set("role", "menu").set("aria-label", label.clone()).add(text("ot-tv-name", label).set("aria-hidden", "true")).all(items),
        ]
    }

    fn tools<N>(&self) -> Vec<Part<N>> {
        let mut out = Vec::new();
        if self.kit.has("toolbar") {
            if self.kit.adds() {
                out.push(tool(icons::file_plus(), "New file", Deed::New(false)));
                out.push(tool(icons::folder_plus(), "New folder", Deed::New(true)));
            }
            out.push(tool(icons::arrow_up_down(), "Sort", Deed::Orders).set("aria-haspopup", "menu").when(self.kit.order(self.mood).is_some(), "data-on", ""));
            let open = self.plan.lines.iter().any(|line| line.open);
            out.push(if open { tool(icons::chevrons_down_up(), "Close all", Deed::All(false)) } else { tool(icons::chevrons_up_down(), "Open all", Deed::All(true)) });
        }
        out
    }

    fn finder<N>(&self) -> Vec<Part<N>> {
        let kit = self.kit;
        let mut out = Vec::new();
        if kit.has("search") {
            let find = kit.finding(self.mood);
            let count = (!find.trim().is_empty()).then(|| text("ot-tv-found", grouped(self.plan.found as f64)));
            let wipe = (!find.is_empty()).then(|| tool(icons::x(), "Clear the search", Deed::Wipe));
            out.push(
                part("div", "ot-tv-find").add(icon(icons::search())).add(field("ot-tv-seek").set("id", format!("{}-find", kit.id)).set("type", "text").set("enterkeyhint", "search").set("placeholder", "Search").set("aria-label", format!("Search {}", self.label())).set("value", find).on("input", act(Deed::Find)).on("keydown", act(Deed::FindKey))).all(count).all(wipe),
            );
        }
        if let Some(kinds) = &kit.p.kinds {
            let chips = kinds.0.iter().enumerate().map(|(at, (name, _))| {
                let on = self.mood.kind == Some(at);
                button("ot-tv-chip", act(Deed::Kind(at))).set("aria-pressed", on.to_string()).say(name.clone())
            });
            out.push(part("div", "ot-tv-chips").set("role", "group").set("aria-label", "Show only").all(chips));
        }
        out
    }

    fn crumbs<N>(&self) -> Option<Part<N>> {
        if !self.kit.has("crumbs") {
            return None;
        }
        let at = self.mood.now.as_deref().and_then(|id| self.data.find(id)).or_else(|| self.now.map(|spot| self.plan.lines[spot].at))?;
        let mut path = self.data.above(at);
        path.push(at);
        let last = path.len() - 1;
        let steps = path.into_iter().enumerate().map(|(turn, at)| {
            let name = self.data.leaves()[at].twig.name.clone();
            let sign = self.eye.sign(at).filter(|_| turn == last);
            let step = button("ot-tv-crumb", act(Deed::Go(self.id(at).to_string()))).when(turn == last, "aria-current", "true").all(sign).add(text("ot-tv-nm", name));
            part("li", "").all((turn > 0).then(|| icon(icons::chevron_right()))).add(step)
        });
        Some(part("nav", "ot-tv-crumbs").set("aria-label", "Where you are").add(part("ol", "").all(steps)))
    }

    fn label(&self) -> String {
        self.kit.p.label.clone().or_else(|| self.kit.p.title.clone()).unwrap_or_else(|| "Files".into())
    }

    fn foot<N>(&self, own: Option<N>) -> Option<Part<N>> {
        let own = own.map(|node| part("span", "ot-tv-own").add(Kid::Own(node)));
        if !self.kit.has("foot") {
            return own.map(|own| part("div", "ot-tv-foot").add(own));
        }
        let folders = self.data.leaves().iter().filter(|leaf| leaf.folder).count();
        let count = |count: usize, one: &str, many: &str| format!("{} {}", grouped(count as f64), if count == 1 { one } else { many });
        let changed = self.data.leaves().iter().filter(|leaf| leaf.twig.git.is_some_and(|mark| mark != 'I')).count();
        let ticked = if self.kit.checks() { self.kit.ticked(self.mood, self.data).len() } else { 0 };
        let mut words = vec![count(self.data.len() - folders, "file", "files"), count(folders, "folder", "folders")];
        if changed > 0 {
            words.push(format!("{changed} changed"));
        }
        if self.chosen.len() > 1 || ticked > 0 {
            words.push(format!("{} chosen", self.chosen.len().max(ticked)));
        }
        Some(part("div", "ot-tv-foot").add(text("ot-tv-sum", words.join("  \u{b7}  "))).all(own))
    }

    fn bar<N>(&self) -> Option<Part<N>> {
        if let Some(ids) = &self.mood.sure {
            let name = if ids.len() == 1 { self.data.name_of(&ids[0]).unwrap_or_default() } else { plural(ids.len(), "item", "items") };
            let ask = format!("Delete {name}?");
            return Some(part("div", "ot-tv-toast").key("sure").set("role", "alertdialog").set("aria-label", ask.clone()).add(text("ot-tv-nm", ask)).add(button("ot-tv-btn", act(Deed::Never)).say("Keep")).add(button("ot-tv-btn", act(Deed::Sure)).set("data-bad", "").say("Delete")));
        }
        if let Some((mark, said)) = &self.mood.toast {
            let ring = "<svg viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.500\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"7.500\" opacity=\".2\"/><circle class=\"ot-tv-ring\" cx=\"10\" cy=\"10\" r=\"7.500\" stroke-dasharray=\"47.200\" transform=\"rotate(-90 10 10)\"/></svg>";
            return Some(part("div", "ot-tv-toast").key(format!("toast {mark}")).add(part("span", "ot-tv-i").set("aria-hidden", "true").add(Kid::Draw(ring.into()))).add(text("ot-tv-nm", said.clone())).add(button("ot-tv-btn", act(Deed::Undo)).say("Undo")));
        }
        if self.mood.several {
            let count = self.chosen.len();
            return Some(
                part("div", "ot-tv-toast")
                    .key("several")
                    .set("role", "group")
                    .set("aria-label", "Chosen items")
                    .add(text("ot-tv-nm", format!("{count} chosen")))
                    .all((self.kit.removes() && count > 0).then(|| button("ot-tv-btn", act(Deed::Do(Job::Delete))).set("data-bad", "").say("Delete")))
                    .add(button("ot-tv-btn", act(Deed::Clear)).say("Done")),
            );
        }
        None
    }

    fn list<N>(&self, puts: &mut HashMap<String, N>) -> Vec<Part<N>> {
        let drawn = self.window();
        let total = self.plan.lines.len();
        let mut out = Vec::new();
        let draft = self.mood.edit.as_ref().filter(|edit| edit.id.is_none());
        let after = draft.map(|edit| edit.into.as_deref().and_then(|id| self.plan.spot(self.data, id)));
        if let (Some(edit), Some(None)) = (draft, after) {
            out.push(self.draft(edit));
        }
        let mut next = 0;
        for spot in drawn.into_iter().chain([total]) {
            if spot > next {
                out.push(part("div", "ot-tv-gap").key(format!("gap {next}")).set("role", "none").set("data-gap", next.to_string()));
            }
            next = spot + 1;
            if spot == total {
                break;
            }
            let line = self.plan.lines[spot];
            out.push(self.row(spot, line, puts));
            if let (Some(edit), Some(Some(after))) = (draft, after) {
                if after == spot {
                    out.push(self.draft(edit));
                }
            }
            out.extend(self.failure(line));
        }
        out
    }

    fn body<N>(&self, puts: &mut HashMap<String, N>) -> Part<N> {
        let kit = self.kit;
        let none = self.plan.lines.is_empty() && self.mood.edit.is_none();
        let current = self.now.map(|spot| kit.row_id(self.id(self.plan.lines[spot].at)));
        let hot = self.mood.menu.as_ref().and_then(|menu| menu.hot).map(|at| format!("{}-do-{at}", kit.id));
        let tree = format!("{}-tree", kit.id);
        let hold = field("ot-tv-hold")
            .key("hold")
            .set("id", kit.hold_id())
            .set("type", "text")
            .set("inputmode", "none")
            .set("role", "combobox")
            .set("aria-haspopup", "tree")
            .set("aria-expanded", "true")
            .set("aria-controls", tree.clone())
            .set("aria-label", format!("{}, use the arrow keys", self.label()))
            .put("aria-activedescendant", hot.or(current))
            .set("value", self.mood.typed.clone())
            .on("input", act(Deed::Typed));
        let hold = match self.now.filter(|_| kit.menus()) {
            Some(spot) => hold.on("contextmenu", act(Deed::Menu(Some(self.id(self.plan.lines[spot].at).to_string()), true))),
            None => hold,
        };
        let line = self.mood.drag.as_ref().filter(|drag| drag.live && drag.why.is_none()).and_then(|drag| drag.aim.as_ref()?.line).map(|_| part("div", "ot-tv-line").key("line").set("aria-hidden", "true"));
        let list = part("div", "ot-tv-tree")
            .set("id", tree)
            .set("role", "tree")
            .set("aria-label", self.label())
            .when(kit.many(), "aria-multiselectable", "true")
            .all(self.list(puts));
        let sieve = kit.sieve(self.mood);
        let empty = none.then(|| {
            let say = if sieve.idle() { kit.p.empty.clone().unwrap_or_else(|| "Nothing here yet".into()) } else { "Nothing found".into() };
            let help = if !sieve.idle() {
                Some(button("ot-tv-btn", act(if self.mood.kind.is_some() { Deed::Kind(self.mood.kind.unwrap_or(0)) } else { Deed::Wipe })).say("Show all"))
            } else if kit.adds() {
                Some(button("ot-tv-btn", act(Deed::New(false))).say("New file"))
            } else {
                None
            };
            part("div", "ot-tv-none").key("none").add(icon(if sieve.idle() { icons::folder_open() } else { icons::search() })).add(text("", say)).all(help)
        });
        let mut view = part("div", "ot-tv-view").key(format!("view {}", self.mood.turn)).set("tabindex", "-1").on("scroll", act(Deed::Scroll)).on("keydown", act(Deed::Key)).on("click", act(Deed::Blank));
        if kit.menus() {
            view = view.on("contextmenu", act(Deed::Menu(None, false)));
        }
        steady(view.add(hold).all(self.pinned()).add(list).all(empty).all(line))
    }
}

impl Kit {
    fn scope(&self) -> String {
        format!("ot-tv-{}", short_hash(&self.id))
    }

    pub fn draw<N>(&self, mood: &Mood, extra: Extra<N>) -> Part<N> {
        let base = root(&self.p, &cx(&["ot-tv-live", &self.scope()])).put("id", self.p.look.id.is_none().then(|| self.id.clone()));
        let why = self.wrong.clone().or_else(|| self.p.error.clone());
        if self.p.wait() || why.is_some() {
            let again = self.p.onretry.as_ref().filter(|_| why.is_some()).map(|_| button("ot-tv-btn", act(Deed::Reload)).say("Try again"));
            let inner = match why.filter(|_| !self.p.wait()) {
                Some(why) => trouble(&why).all(again),
                None => bones(),
            };
            return tree_css::dress(base.when(self.p.wait(), "aria-busy", "true").all(head(&self.p, Vec::new(), extra.tools)).add(inner));
        }
        let raw = self.raw(mood);
        let data = self.p.marked(raw.clone());
        let plan = self.plan(mood, &data);
        let now = self.now(mood, &data, &plan);
        let sieve = self.sieve(mood);
        let words = sieve.words.iter().map(|word| word.rsplit('/').next().unwrap_or_default().to_string()).filter(|word| !word.is_empty()).collect();
        let path = now.filter(|_| mood.now.is_some()).map(|spot| plan.lines[spot]).map(|line| {
            let mut path = data.above(line.at);
            path.extend(line.open.then_some(line.at));
            path
        });
        let scene = Scene {
            kit: self,
            mood,
            data: &data,
            raw: &raw,
            plan: &plan,
            eye: Eye::new(&self.p, &data, words, ""),
            chosen: self.chosen(mood).into_iter().collect(),
            ticks: if self.checks() { ticks(&data, &self.ticked(mood, &data)) } else { Vec::new() },
            now,
            path: path.unwrap_or_default(),
            row: self.tall_row(mood),
        };
        let mut puts: HashMap<String, N> = extra.puts.into_iter().collect();
        let peek = extra.preview.map(|show| {
            let known = mood.now.clone().filter(|id| data.find(id).is_some()).or_else(|| self.chosen(mood).into_iter().next());
            part("div", "ot-tv-peek").set("role", "region").set("aria-label", "Preview").add(match known {
                Some(id) => Kid::Part(part("div", "ot-tv-shown").key(id.clone()).add(Kid::Own(show(id)))),
                None => Kid::Part(part("p", "ot-tv-none").add(icon(icons::eye())).add(text("", "Choose something to see it here"))),
            })
        });
        let fields = self.p.name.as_ref().map(|name| {
            let all = if self.checks() { self.ticked(mood, &data) } else { self.chosen(mood) };
            part("span", "ot-tv-form").set("hidden", "").all(all.into_iter().map(|id| part::<N>("input", "").set("type", "hidden").set("name", name.clone()).set("value", id)))
        });
        let flying = mood.drag.as_ref().filter(|drag| drag.live);
        let mut made = base
            .when(mood.keys, "data-keys", "")
            .when(mood.coarse, "data-coarse", "")
            .when(mood.drag.is_some(), "data-press", "")
            .when(flying.is_some(), "data-drag", "")
            .when(mood.several, "data-several", "")
            .when(peek.is_some(), "data-two", "")
            .add(part("style", "").say(scene.styles(&scene.window())))
            .add(part("p", "sr-only").set("role", "status").say(mood.said.clone()))
            .all(head(&self.p, scene.tools(), extra.tools))
            .all(scene.finder())
            .all(scene.crumbs())
            .add(part("div", "ot-tv-panes").add(scene.body(&mut puts)).all(peek))
            .all(scene.foot(extra.footer))
            .all(scene.bar())
            .all(fields)
            .all(scene.menu())
            .all(flying.map(|drag| scene.fly(drag)))
            .all((!extra.kids.is_empty()).then(|| part("div", "ot-tv-extra").all(extra.kids.into_iter().map(Kid::Own))));
        if mood.drag.is_some() || mood.touch.is_some() || mood.skip {
            made = made.on("pointermove", act(Deed::Move)).on("pointerup", act(Deed::Drop)).on("pointercancel", act(Deed::Cancel));
        }
        steady(tree_css::dress(made))
    }
}
