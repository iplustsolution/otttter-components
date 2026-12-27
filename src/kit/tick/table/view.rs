use std::collections::HashSet;

use super::cell::{self, Ink};
use super::column::{Hold, Side};
use super::live::{Deed, Drag, Kit, Line, Mood, Pulse, Seen, USUAL};
use super::sums;
use super::{act, button, icon, text, DataTable, Extras, SKINS};
use crate::kit::data::GHOST;
use crate::kit::many_css::hue;
use crate::kit::tick::{part, plural, table_css, Kid, Part};
use crate::kit::{cx, number, short_hash, MUTED};
use crate::{icons, Color};

const ROOT: &str = "grid w-full min-w-0 gap-3";
const VARS: &str = "ot-tb [--tb-p:#fff] [--tb-ink:#1c1917] [--tb-mix:#1c1917] dark:[--tb-p:#1c1917] dark:[--tb-ink:#fafaf9] dark:[--tb-mix:#fff]";
const FIXED: [(&str, &str); 4] = [
    ("terminal", "ot-tb [--tb-p:#07130c] [--tb-ink:#d1fae5] [--tb-mix:#fff]"),
    ("neon", "ot-tb [--tb-p:#0c0a12] [--tb-ink:#f5f3ff] [--tb-mix:#fff]"),
    ("paper", "ot-tb [--tb-p:#fdfaf3] [--tb-ink:#292524] [--tb-mix:#1c1917]"),
    ("ledger", "ot-tb [--tb-p:#f4faf4] [--tb-ink:#1c2b22] [--tb-mix:#10231a] dark:[--tb-p:#101a14] dark:[--tb-ink:#e2f1e7] dark:[--tb-mix:#fff]"),
];
const TABLE: &str = "w-full min-w-max border-separate border-spacing-0";
const CAPTION: &str = "caption-bottom border-t border-stone-900/[0.06] px-4 py-3 text-left text-xs dark:border-white/[0.06]";
const LEADS: [(&str, f64); 4] = [("grip", 28.0), ("pick", 44.0), ("more", 40.0), ("rank", 44.0)];
const MENU: f64 = 48.0;
const SPARE: usize = 16;

pub struct Stage<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub query: &'a str,
    pub seen: Seen<'a>,
    pub picked: Vec<String>,
    pub shown: Vec<usize>,
    pub leads: Vec<&'static str>,
    pub footer: bool,
    pub hand: bool,
    pub headed: bool,
    pub own: bool,
    peaks: Vec<(usize, f64, f64)>,
    fit: String,
}

struct Slots<'a, N> {
    extras: &'a Extras<N>,
    pulse: &'a Pulse,
}

pub fn light<N>(p: DataTable<N>) -> Part<N> {
    let (kit, extras) = Kit::new(p, "");
    let mood = Mood::default();
    Stage::new(&kit, &mood, "", false, &extras).draw(extras, &Pulse::default())
}

impl Kit {
    pub fn draw<N>(&self, mood: &Mood, query: &str, pulse: &mut Pulse, extras: Extras<N>) -> Part<N> {
        let hand = self.p.calm != Some(true) || self.size(mood).is_some();
        let stage = Stage::new(self, mood, query, hand, &extras);
        if self.p.has("live") {
            self.notice(pulse, mood, query, &stage.seen);
        }
        stage.draw(extras, pulse)
    }

    fn decorated<N>(&self, extras: &Extras<N>) -> bool {
        let p = &self.p;
        p.fine()
            || p.title.is_some()
            || p.text.is_some()
            || p.icon.is_some()
            || p.group.is_some()
            || p.under.is_some()
            || p.tint.is_some()
            || p.href.is_some()
            || p.error.is_some()
            || p.empty_text.is_some()
            || p.empty_icon.is_some()
            || extras.tools.is_some()
            || extras.footer.is_some()
            || ["stack", "cards", "rank"].iter().chain(&SKINS).any(|word| p.has(word))
    }
}

fn dress<N>(root: Part<N>, more: &str) -> Part<N> {
    let mut found = HashSet::new();
    let mut hues = Vec::new();
    collect(&root, &mut found, &mut hues);
    let sheet = table_css::sheet(&found, &hues) + more;
    root.add(part("style", "").say(sheet))
}

fn collect<'a, N>(root: &'a Part<N>, found: &mut HashSet<&'a str>, hues: &mut Vec<&'a str>) {
    for (name, value) in &root.attrs {
        match *name {
            "class" if value.contains("ot-tb") => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-tb"))),
            "data-skin" | "data-look" => found.extend(value.split_whitespace()),
            "data-hue" if !hues.contains(&value.as_str()) => hues.push(value),
            "data-pin" => {
                found.insert("pin");
            }
            "data-heat" => {
                found.insert("heat");
            }
            _ => {}
        }
    }
    for kid in &root.kids {
        if let Kid::Part(kid) = kid {
            collect(kid, found, hues);
        }
    }
}

fn level(at: usize) -> &'static str {
    match at {
        1 => "h1",
        2 => "h2",
        4 => "h4",
        5 => "h5",
        6 => "h6",
        _ => "h3",
    }
}

impl<'a> Stage<'a> {
    fn new<N>(kit: &'a Kit, mood: &'a Mood, query: &'a str, hand: bool, extras: &Extras<N>) -> Stage<'a> {
        let seen = kit.see(mood, query);
        let shown = kit.visible(mood);
        let leads: Vec<&'static str> = LEADS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| match *name {
                "grip" => hand && kit.p.has("reorder") && kit.grouped().is_none() && kit.under().is_none(),
                "pick" => hand && kit.picks(),
                "more" => hand && extras.detail.is_some(),
                _ => kit.p.has("rank"),
            })
            .collect();
        let peaks = shown
            .iter()
            .filter(|at| kit.column(**at).heat || kit.column(**at).hold == Hold::Bar)
            .filter_map(|at| {
                let own = kit.column(*at);
                let values = seen.order.iter().filter_map(|row| sums::value(&own, seen.cell(*row, *at), kit.p.now()));
                let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
                (low <= high).then_some((*at, low, high))
            })
            .collect();
        let headed = shown.iter().any(|at| kit.column(*at).heading.is_some());
        let picked = kit.picked(mood);
        let mut stage = Stage { kit, mood, query, seen, picked, shown, leads, footer: extras.footer.is_some(), hand, headed, own: hand || kit.decorated(extras), peaks, fit: String::new() };
        stage.fit = stage.fitted();
        stage
    }

    pub fn on(&self, id: &str) -> bool {
        self.picked.iter().any(|one| one == id)
    }

    pub fn sifted(&self, column: usize) -> bool {
        self.mood.sifts.iter().any(|(at, rule)| *at == column && !rule.idle())
    }

    pub fn counts(&self) -> bool {
        self.seen.leaf.size.is_some() || self.kit.p.long.is_some()
    }

    pub fn stays(&self) -> bool {
        self.kit.p.has("sticky") || self.kit.p.long.is_some()
    }

    pub fn role(&self, role: &str) -> Option<String> {
        self.kit.p.has("stack").then(|| role.into())
    }

    fn sided(&self, side: Side) -> bool {
        self.shown.iter().any(|at| self.kit.pinned(self.mood, *at) == Some(side))
    }

    pub fn lead_pin(&self) -> Option<String> {
        self.sided(Side::Left).then(|| "left".into())
    }

    pub fn menu_pin(&self) -> Option<String> {
        self.sided(Side::Right).then(|| "right".into())
    }

    fn edge(&self, side: Side) -> Option<usize> {
        let mut all = self.shown.iter().copied().filter(|at| self.kit.pinned(self.mood, *at) == Some(side));
        if side == Side::Left { all.next_back() } else { all.next() }
    }

    fn fitted(&self) -> String {
        let mut out = String::new();
        let mut rule = |at: usize, text: String| out.push_str(&format!("[data-c=\"{at}\"]{{{text}}}"));
        let left: Vec<usize> = self.shown.iter().copied().filter(|at| self.kit.pinned(self.mood, *at) == Some(Side::Left)).collect();
        let right: Vec<usize> = self.shown.iter().copied().filter(|at| self.kit.pinned(self.mood, *at) == Some(Side::Right)).rev().collect();
        for at in &self.shown {
            let own = self.kit.column(*at);
            let inner = [&left, &right].iter().any(|side| side.iter().rev().skip(1).any(|one| one == at));
            let wide = self.kit.wide(self.mood, *at).or(inner.then_some(USUAL));
            if let Some(wide) = wide {
                let wide = number(wide);
                rule(*at, format!("width:{wide}px;min-width:{wide}px;max-width:{wide}px"));
            } else if let Some(min) = own.min {
                rule(*at, format!("min-width:{}px", number(min)));
            }
            if own.grow {
                rule(*at, "width:100%".into());
            }
        }
        let wide = |at: usize| self.kit.wide(self.mood, at).unwrap_or(USUAL);
        let lead = |name: &str| LEADS.iter().find(|(known, _)| *known == name).map_or(0.0, |(_, wide)| *wide);
        let mut place: f64 = self.leads.iter().map(|name| lead(name)).sum();
        for at in left {
            rule(at, format!("left:{}px", number(place)));
            place += wide(at);
        }
        let mut place = if self.has_menu() { MENU } else { 0.0 };
        for at in right {
            rule(at, format!("right:{}px", number(place)));
            place += wide(at);
        }
        if self.sided(Side::Left) {
            let mut place = 0.0;
            for name in &self.leads {
                out.push_str(&format!("[data-lead={name}]{{left:{}px}}", number(place)));
                place += lead(name);
            }
        }
        if let Some(long) = self.kit.p.long {
            let tall = number(self.kit.row_px(self.mood));
            out.push_str(&format!(".ot-tb-boxed{{max-height:{}px}}.ot-tb-row>*{{height:{tall}px;max-height:{tall}px;padding-block:0}}", number(long.get().max(120.0))));
        }
        out
    }

    fn fit_hash(&self) -> Option<String> {
        (!self.fit.is_empty()).then(|| short_hash(&self.fit))
    }

    fn fit_css(&self) -> String {
        let Some(hash) = self.fit_hash() else { return String::new() };
        self.fit.split_inclusive('}').map(|rule| format!(".ot-tb[data-fit=\"{hash}\"] {rule}")).collect()
    }

    pub fn placed<N>(&self, cell: Part<N>, at: usize) -> Part<N> {
        if !self.own {
            return cell;
        }
        let pin = self.kit.pinned(self.mood, at);
        let edge = pin.filter(|side| self.edge(*side) == Some(at));
        cell.when(!self.fit.is_empty(), "data-c", &at.to_string()).put("data-pin", pin.map(|side| if side == Side::Left { "left" } else { "right" }.into())).when(edge.is_some(), "data-edge", "")
    }

    fn across(&self) -> usize {
        (self.leads.len() + self.shown.len() + usize::from(self.has_menu())).max(1)
    }

    fn draw<N>(self, mut extras: Extras<N>, pulse: &Pulse) -> Part<N> {
        let p = &self.kit.p;
        let skins: Vec<&str> = SKINS.into_iter().filter(|skin| p.has(skin)).collect();
        let vars = if self.own { FIXED.iter().find(|(name, _)| skins.contains(name)).map_or(VARS, |(_, vars)| vars) } else { "" };
        let mut root = part("div", p.look.finish(&cx(&[ROOT, vars])));
        root.main = true;
        if self.own {
            let looks: Vec<&str> = ["stack", "cards", "striped", "hover", "live"].into_iter().filter(|word| p.has(word)).collect();
            root = root.set("data-hue", hue(p.look.color_or(Color::Primary))).put("data-skin", (!skins.is_empty()).then(|| skins.join(" "))).put("data-look", (!looks.is_empty()).then(|| looks.join(" "))).put("data-fit", self.fit_hash());
        }
        if self.hand {
            root = root.put("data-dense", self.mood.dense.filter(|at| *at != 1).map(|at| at.to_string()));
            if let Some(drag) = &self.mood.drag {
                let kind = match drag {
                    Drag::Size { .. } => "size",
                    Drag::Column { .. } => "column",
                    Drag::Row { .. } => "row",
                };
                root = root.set("data-drag", kind).on("pointermove", act(Deed::Pull)).on("pointerup", act(Deed::Let)).on("pointercancel", act(Deed::Let));
            }
        }
        let tools = extras.tools.take();
        let (titled, tools) = if p.title.is_some() { (tools, None) } else { (None, tools) };
        root = root.all(self.title(titled));
        if self.hand {
            root = root.all(self.views()).all(self.tools(tools)).all(self.chips());
        } else {
            root = root.all(tools.map(|own| part("div", "ot-tb-own").add(Kid::Own(own))));
        }
        let failed = p.error.clone().filter(|text| !text.trim().is_empty());
        let full = !self.seen.lines.is_empty();
        root = root.all(failed.as_deref().filter(|_| full).map(|text| self.fault(text)));
        let footer = extras.footer.take();
        let kids = std::mem::take(&mut extras.kids);
        let slots = Slots { extras: &extras, pulse };
        root = root.add(self.boxed(&slots, kids, failed.as_deref()));
        if let Some(on) = p.waits() {
            root = root.add(part("span", "sr-only").set("role", "status").say(if on { "Loading…" } else { "" }));
        }
        if self.hand {
            let foot = self.pager().or_else(|| footer.is_some().then(|| part("div", "ot-tb-foot").key("foot")));
            root = root.all(foot.map(|foot| foot.all(footer.map(|own| part("div", "ot-tb-own").add(Kid::Own(own))))));
            root = root.all(self.float()).all(self.row_pop()).all(self.choice_pop()).all(self.head_pop());
            root = root.all(matches!(self.mood.drag, Some(Drag::Size { .. })).then(|| part("div", "ot-tb-catch").key("catch")));
            root = root.add(part("span", "sr-only").key("said").set("role", "status").say(self.mood.said.clone()));
            if let Some(name) = &p.name {
                root = root.all(self.picked.iter().map(|id| part("input", "").key(format!("value {id}")).set("type", "hidden").set("name", name.clone()).set("value", id.clone())));
            }
        } else {
            root = root.all(footer.map(|own| part("div", "ot-tb-foot").add(part("div", "ot-tb-own").add(Kid::Own(own)))));
        }
        if !full {
            let sample = |class: String| part("span", class);
            root = root.add(part("span", "").set("hidden", "").set("aria-hidden", "true").add(sample(p.cell_classes(true, super::Align::Start))).add(sample(p.cell_classes(false, super::Align::End))).add(sample(p.row_classes(false))));
        }
        if self.own {
            return dress(root, &self.fit_css());
        }
        let later = VARS.trim_start_matches("ot-tb ");
        root.all((p.calm == Some(true)).then(|| part("span", "").set("hidden", "").set("aria-hidden", "true").add(part("span", later)).add(part("span", "sr-only"))))
    }

    fn title<N>(&self, tools: Option<N>) -> Option<Part<N>> {
        let p = &self.kit.p;
        if p.title.is_none() && p.text.is_none() {
            return None;
        }
        let at = p.level.map_or(3, |level| level.get() as usize);
        let count = p.title.as_ref().filter(|_| self.hand && self.seen.leaf.total > 0).map(|_| text("ot-tb-count", self.seen.leaf.total.to_string()));
        let title = p.title.clone().map(|title| part(level(at), "ot-tb-named").say(title));
        let below = p.text.clone().map(|text| part("p", "ot-tb-dim").say(text));
        let words = part("div", "ot-tb-words").add(part("div", "ot-tb-name-line").all(title).all(count)).all(below);
        Some(part("div", "ot-tb-head").key("title").all(p.icon.clone().map(|mark| icon("ot-tb-mark", mark))).add(words).all(tools.map(|own| part("div", "ot-tb-own").add(Kid::Own(own)))))
    }

    fn fault<N>(&self, words: &str) -> Part<N> {
        let again = self.kit.p.retry.as_ref().filter(|_| self.hand).map(|_| button("ot-tb-pill", Deed::Retry).set("data-solid", "").add(icon("", icons::refresh_cw())).say("Try again"));
        part("div", "ot-tb-fault").key("fault").set("role", "alert").add(icon("", icons::alert())).add(text("ot-tb-grow", words)).all(again)
    }

    fn boxed<N>(&self, slots: &Slots<N>, kids: Vec<N>, failed: Option<&str>) -> Part<N> {
        let p = &self.kit.p;
        let leaf = self.seen.leaf;
        let waits = p.waits();
        let mut region = part("div", cx(&[&p.box_classes(), if self.own { "ot-tb-boxed" } else { "" }]));
        if self.hand || p.look.id.is_some() {
            region = region.set("id", self.kit.id.clone());
        }
        region = region.set("role", "region").set("tabindex", "0").set("aria-label", self.kit.p.region_label());
        if p.long.is_some() && self.hand {
            region = region.on("scroll", act(Deed::Scroll));
        }
        if self.hand {
            region = region.key("region");
        }
        let mut table = part("table", if waits.is_some() { cx(&[TABLE, "transition-opacity aria-busy:opacity-60"]) } else { TABLE.into() }).when(waits == Some(true), "aria-busy", "true").put("role", self.role("table"));
        if self.counts() {
            table = table.set("id", format!("{}-table", self.kit.id)).set("aria-rowcount", (leaf.total + 1 + usize::from(self.headed) + kids.len()).to_string());
        }
        table = table.all(p.caption.clone().map(|words| part("caption", cx(&[CAPTION, MUTED])).say(words)));
        table = table.add(part("thead", "").put("role", self.role("rowgroup")).all(self.heads()));
        let none = self.seen.lines.is_empty() && kids.is_empty();
        let last = if p.has("more") { leaf.to == leaf.total } else { leaf.page == leaf.pages };
        let mut body = part("tbody", "").put("role", self.role("rowgroup")).all(self.rows(slots));
        if last {
            body.kids.extend(kids.into_iter().map(Kid::Own));
        }
        if waits.is_some() {
            body = body.all((0..4).map(|row| self.ghost(row, none && waits == Some(true))));
        }
        body = body.add(self.nothing(none && waits != Some(true), failed));
        table = table.add(body).all(self.totals());
        region.add(table)
    }

    fn ghost<N>(&self, row: usize, shown: bool) -> Part<N> {
        let p = &self.kit.p;
        let class = |at: usize| p.cell_classes(false, self.kit.column(at).aligned());
        let leads = (0..self.leads.len()).map(|_| part("td", p.cell_classes(false, super::Align::Start)));
        let cells: Vec<Part<N>> = self
            .shown
            .iter()
            .map(|at| {
                let cell = part("td", class(*at));
                if self.own { cell.add(cell::bones(&self.kit.column(*at), row + at)) } else { cell.add(part("span", GHOST)) }
            })
            .collect();
        let tail = usize::from(self.has_menu());
        part("tr", "").when(!shown, "hidden", "").set("aria-hidden", "true").all(leads).all(cells).all((0..tail).map(|_| part("td", "")))
    }

    fn nothing<N>(&self, shown: bool, failed: Option<&str>) -> Part<N> {
        let p = &self.kit.p;
        let row = part("tr", "").when(!shown, "hidden", "").put("role", self.role("row"));
        let cell = part("td", p.empty_class()).set("colspan", self.across().to_string()).put("role", self.role("cell"));
        let message = p.empty.clone().unwrap_or_else(|| if p.count() == 0 { "Nothing to show yet." } else { "No rows match your search." }.into());
        if !shown || !self.own {
            return row.add(cell.say(if shown { message } else { String::new() }));
        }
        if let Some(words) = failed {
            return row.add(cell.add(self.fault(words)));
        }
        let asked = !self.query.trim().is_empty() || self.mood.sifts.iter().any(|(_, rule)| !rule.idle());
        let mark = p.empty_icon.clone().unwrap_or_else(|| if asked { icons::search_x().into() } else { icons::inbox().into() });
        let clear = (asked && self.hand).then(|| button("ot-tb-pill", Deed::Clear).set("data-solid", "").say("Clear the search and filters"));
        let inside = part("div", "ot-tb-empty").add(icon("ot-tb-mark", mark)).add(part("p", "ot-tb-named").say(message)).all(p.empty_text.clone().map(|words| part("p", "").say(words))).all(clear);
        row.add(cell.add(inside))
    }

    fn window(&self) -> (usize, usize, f64) {
        let count = self.seen.lines.len();
        let tall = self.kit.row_px(self.mood);
        match self.kit.p.long.filter(|_| self.hand) {
            Some(long) => {
                let room = (long.get().max(120.0) / tall).ceil() as usize + SPARE;
                let from = self.mood.top.saturating_sub(SPARE / 2).min(count.saturating_sub(room) / 4 * 4);
                (from, (from + room).min(count), tall)
            }
            None => (0, count, tall),
        }
    }

    fn spacer<N>(&self, rows: usize, tall: f64, name: &str) -> Part<N> {
        part("tr", "").key(name).set("aria-hidden", "true").add(part("td", "ot-tb-space").set("colspan", self.across().to_string()).set("height", number(rows as f64 * tall)))
    }

    fn rows<N>(&self, slots: &Slots<N>) -> Vec<Part<N>> {
        let (from, to, tall) = self.window();
        let long = self.hand && self.kit.p.long.is_some();
        let ink = Ink { needle: if self.kit.p.has("search") { self.query.trim() } else { "" }, today: self.kit.p.now(), peak: None, fresh: self.mood.fresh.as_deref(), live: self.hand };
        let mut out = Vec::new();
        if long {
            out.push(self.spacer(from, tall, "space above"));
        }
        for line in &self.seen.lines[from..to] {
            match line {
                Line::Group { name, rows, shut } => out.push(self.group(name, rows, *shut)),
                Line::Row { at, depth, kids, place } => {
                    out.push(self.row(*at, *depth, *kids, *place, slots, &ink));
                    out.extend(self.details(*at, slots));
                }
            }
        }
        if long {
            out.push(self.spacer(self.seen.lines.len() - to, tall, "space below"));
        }
        out
    }

    fn label(&self, at: usize) -> String {
        let column = self.shown.first().copied().unwrap_or(0);
        let words = self.kit.column(column).write(self.seen.cell(at, column), self.kit.p.now());
        if words.trim().is_empty() { format!("row {}", at + 1) } else { words }
    }

    fn uneven(&self) -> bool {
        self.own && (self.leads.contains(&"more") || self.kit.grouped().is_some() || self.fit.contains("left:") || self.fit.contains("right:"))
    }

    fn row<N>(&self, at: usize, depth: usize, kids: usize, place: usize, slots: &Slots<N>, ink: &Ink) -> Part<N> {
        let p = &self.kit.p;
        let id = &self.seen.ids[at];
        let uneven = self.uneven();
        let mut row = part("tr", cx(&[&p.row_classes(!uneven), if self.own { "ot-tb-row" } else { "" }])).put("role", self.role("row"));
        if self.counts() {
            let shift = if self.kit.server() { self.seen.leaf.from } else { 0 };
            row = row.set("aria-rowindex", (place + shift + 2 + usize::from(self.headed)).to_string());
        }
        if self.own {
            row = row.when(uneven && p.has("striped") && place % 2 == 1, "data-even", "");
            if let Some(by) = self.kit.tinted() {
                row = row.set("data-tint", "").set("data-hue", cell::status_hue(&self.kit.column(by), self.seen.cell(at, by)));
            }
        }
        let mut news: &[i32] = &[];
        if self.hand {
            row = row.key(format!("row {id}")).set("id", self.kit.row_id(id)).when(p.has("removable") || p.has("more"), "tabindex", "-1").when(self.on(id), "data-on", "");
            news = slots.pulse.news(id);
            row = row.when(news.first() == Some(&3), "data-new", "");
            if let Some(Drag::Row { from, over }) = &self.mood.drag {
                let seat = |id: &str| self.seen.order.iter().position(|at| self.seen.ids[*at] == id);
                let side = if seat(from) < seat(id) { "after" } else { "before" };
                row = row.when(from == id, "data-held", "").when(over.as_ref() == Some(id) && from != id, "data-over", side);
            }
            if p.has("reorder") {
                row = row.on("pointerover", act(Deed::Above(id.clone())));
            }
        }
        let leads = self.leads.iter().map(|lead| self.lead(lead, at, place));
        let cells: Vec<Part<N>> = self.shown.iter().map(|column| self.cell(at, *column, (depth, kids), news, slots, ink)).collect();
        row.all(leads).all(cells).all(self.dots(at))
    }

    fn lead<N>(&self, lead: &'static str, at: usize, place: usize) -> Part<N> {
        let p = &self.kit.p;
        let id = &self.seen.ids[at];
        let cell = part("td", cx(&[&p.cell_classes(false, super::Align::Start), "ot-tb-lead"])).set("data-lead", lead).put("data-pin", self.lead_pin()).put("role", self.role("cell"));
        let name = self.label(at);
        match lead {
            "pick" => {
                let single = p.has("single");
                let input = part("input", "ot-tb-box").set("type", if single { "radio" } else { "checkbox" }).when(single, "name", &format!("{}-pick", self.kit.id)).set("form", "").set("aria-label", format!("Pick {name}")).when(self.on(id), "checked", "").on("click", act(Deed::Pick(id.clone())));
                cell.add(input)
            }
            "more" => {
                let on = self.mood.open.contains(id) && !self.mood.shut.contains(id);
                cell.add(button("ot-tb-tiny ot-tb-turner", Deed::Open(id.clone())).set("aria-expanded", on.to_string()).set("aria-label", format!("Details of {name}")).add(icon("", icons::chevron_right())))
            }
            "rank" => {
                let rank = place + 1 + if self.kit.server() { self.seen.leaf.from } else { 0 };
                cell.add(text("ot-tb-rank ot-tb-n", rank.to_string()).when(rank <= 3, "data-top", &rank.to_string()))
            }
            _ => cell.add(
                part("button", "ot-tb-tiny ot-tb-grip")
                    .set("type", "button")
                    .set("id", format!("{}-grip", self.kit.row_id(id)))
                    .set("aria-label", format!("Move {name} with the up and down arrows"))
                    .on("pointerdown", act(Deed::Lift(id.clone())))
                    .on("keydown", act(Deed::RowKey(id.clone())))
                    .add(icon("", icons::grip_vertical())),
            ),
        }
    }

    fn dots<N>(&self, at: usize) -> Option<Part<N>> {
        self.has_menu().then(|| {
            let id = &self.seen.ids[at];
            let width = self.kit.width();
            let now = self.mood.spot.as_ref().is_some_and(|(row, column)| row == id && *column == width);
            let more = button("ot-tb-tiny ot-tb-dots", Deed::Spot(id.clone(), width))
                .set("aria-label", format!("Actions for {}", self.label(at)))
                .set("aria-haspopup", "menu")
                .set("popovertarget", format!("{}-menu", self.kit.id))
                .set("popovertargetaction", if now { "toggle" } else { "show" })
                .when(now, "data-now", "")
                .add(icon("", icons::ellipsis()));
            part("td", cx(&[&self.kit.p.cell_classes(false, super::Align::Start), "ot-tb-lead"])).set("data-lead", "menu").put("data-pin", self.menu_pin()).put("role", self.role("cell")).add(more)
        })
    }

    fn cell<N>(&self, at: usize, column: usize, tree: (usize, usize), news: &[i32], slots: &Slots<N>, ink: &Ink) -> Part<N> {
        let p = &self.kit.p;
        let first = self.shown.first() == Some(&column);
        let own = self.kit.column(column);
        let words = self.seen.cell(at, column);
        let id = &self.seen.ids[at];
        let mut class = p.cell_classes(first, own.aligned());
        if let Some(more) = own.class.as_deref() {
            class = crate::tw(&class, Some(more));
        }
        if own.strong || own.wrap {
            class = cx(&[&class, if own.strong { "ot-tb-strong" } else { "" }, if own.wrap { "ot-tb-wrap" } else { "" }]);
        }
        let mut cell = part(if first { "th" } else { "td" }, class).when(first, "scope", "row").put("role", self.role(if first { "rowheader" } else { "cell" }));
        if !self.own {
            return cell.say(words);
        }
        cell = self.placed(cell, column);
        if p.has("stack") {
            cell = cell.when(!first && !own.title.trim().is_empty(), "data-title", &own.title);
        }
        let peak = self.peaks.iter().find(|(known, ..)| *known == column);
        if let Some((_, low, high)) = peak.filter(|_| own.heat) {
            cell = cell.put("data-heat", sums::value(&own, words, ink.today).map(|value| cell::warmth(value, *low, *high).to_string()));
        }
        if let Some(beat) = news.get(column).filter(|beat| matches!(beat, -2..=2) && **beat != 0) {
            cell = cell.set("data-beat", beat.to_string());
        }
        let ink = Ink { needle: ink.needle, today: ink.today, peak: peak.map(|(_, _, high)| *high), fresh: ink.fresh, live: ink.live };
        let given = slots.extras.cell.as_ref().and_then(|draw| draw(at, &own.title));
        let mut inside: Vec<Kid<N>> = match given {
            Some(node) => vec![Kid::Own(node)],
            None if self.hand && self.kit.edits(column) => vec![self.editor(id, column, words, &ink).into()],
            None => cell::content(&own, words, &ink),
        };
        if first {
            inside = self.linked(at, id, inside);
            let (depth, kids) = tree;
            if self.kit.under().is_some() {
                let turner: Part<N> = if kids > 0 && self.hand {
                    let on = !self.mood.folded.contains(id);
                    button("ot-tb-tiny ot-tb-turner", Deed::Fold(id.clone())).set("aria-expanded", on.to_string()).set("aria-label", format!("Rows under {}", self.label(at))).add(icon("", icons::chevron_right()))
                } else {
                    part("span", "ot-tb-tiny").set("aria-hidden", "true")
                };
                let steps = (0..depth).map(|_| part("i", "ot-tb-step-in").set("aria-hidden", "true"));
                inside = vec![part("span", "ot-tb-branch").all(steps).add(turner).add(part("span", "ot-tb-grow").all(inside)).into()];
            }
        }
        cell.all(inside)
    }

    fn linked<N>(&self, at: usize, id: &str, inside: Vec<Kid<N>>) -> Vec<Kid<N>> {
        let href = self.kit.linked().and_then(|by| cell::safe(self.seen.cell(at, by)));
        if let Some(href) = href {
            return vec![part("a", "ot-tb-go").set("href", href).all(inside).into()];
        }
        if self.hand && self.kit.p.onrow.is_some() {
            return vec![button("ot-tb-go", Deed::Row(id.into())).all(inside).into()];
        }
        inside
    }

    fn editor<N>(&self, id: &str, column: usize, words: &str, ink: &Ink) -> Part<N> {
        let own = self.kit.column(column);
        let place = self.kit.cell_id(id, column);
        if let Some(edit) = self.mood.edit.as_ref().filter(|edit| edit.row == id && edit.column == column) {
            let input_id = format!("{}-input", self.kit.id);
            let wrong_id = format!("{}-wrong", self.kit.id);
            let input = part("input", "ot-tb-input")
                .key("input")
                .set("id", input_id)
                .set("type", "text")
                .set("form", "")
                .set("autocomplete", "off")
                .when(own.hold.counts(), "inputmode", "decimal")
                .set("aria-label", own.title.clone())
                .when(edit.wrong.is_some(), "aria-invalid", "true")
                .when(edit.wrong.is_some(), "aria-describedby", &wrong_id)
                .set("value", edit.draft.clone())
                .on("input", act(Deed::Draft))
                .on("keydown", act(Deed::DraftKey))
                .on("blur", act(Deed::Blur(id.into(), column)));
            let wrong = edit.wrong.clone().map(|wrong| part("span", "ot-tb-wrong").set("id", wrong_id).say(wrong));
            return part("span", "ot-tb-editing").add(input).all(wrong);
        }
        let saved = ink.fresh == Some(place.as_str());
        if own.hold == Hold::Bool {
            return button("ot-tb-switch", Deed::Flip(id.into(), column)).set("id", place).set("role", "switch").set("aria-checked", sums::yes(words).to_string()).set("aria-label", own.title.clone()).add(part("span", "ot-tb-knob"));
        }
        let kids: Vec<Kid<N>> = cell::plain(&own, words, ink);
        if own.choices.is_empty() {
            return button("ot-tb-edit", Deed::Edit(id.into(), column)).set("id", place).when(saved, "data-saved", "").add(text("sr-only", format!("Edit {}: ", own.title))).all(kids);
        }
        let now = self.mood.spot.as_ref().is_some_and(|(row, at)| row == id && *at == column);
        button("ot-tb-edit", Deed::Spot(id.into(), column))
            .set("id", place)
            .set("aria-haspopup", "menu")
            .set("popovertarget", format!("{}-choice", self.kit.id))
            .set("popovertargetaction", if now { "toggle" } else { "show" })
            .when(now, "data-now", "")
            .when(saved, "data-saved", "")
            .add(text("sr-only", format!("Change {}: ", own.title)))
            .all(kids)
            .add(icon("ot-tb-down", icons::chevron_down()))
    }

    fn details<N>(&self, at: usize, slots: &Slots<N>) -> Option<Part<N>> {
        let show = slots.extras.detail.as_ref().filter(|_| self.hand)?;
        let id = &self.seen.ids[at];
        self.mood.open.contains(id).then(|| {
            let inside = part("div", "ot-tb-fold").add(part("div", "ot-tb-inside").add(Kid::Own(show(at))));
            let cell = part("td", "ot-tb-detail").set("colspan", self.across().to_string()).put("role", self.role("cell")).add(inside);
            part("tr", "").key(format!("detail {id}")).when(self.mood.shut.contains(id), "data-shut", "").put("role", self.role("row")).add(cell)
        })
    }

    fn sum<N>(&self, column: usize, rows: &[usize]) -> Option<Kid<N>> {
        let own = self.kit.column(column);
        let how = own.total.as_deref()?.trim().to_lowercase();
        let texts: Vec<&str> = rows.iter().map(|at| self.seen.cell(*at, column)).collect();
        let value = sums::total(&own, &how, &texts, self.kit.p.now())?;
        let word = match how.as_str() {
            "avg" | "average" | "mean" => Some("avg"),
            "min" | "low" => Some("min"),
            "max" | "high" => Some("max"),
            "median" => Some("median"),
            "count" => Some("filled"),
            "distinct" | "unique" => Some("unique"),
            _ => None,
        };
        Some(part("span", "ot-tb-sum").all(word.map(|word| text("ot-tb-dim", word))).add(text("ot-tb-n", own.summed(&how, value))).into())
    }

    fn before(&self) -> usize {
        self.shown.iter().position(|at| self.kit.column(*at).total.is_some()).unwrap_or(self.shown.len()).max(1).min(self.shown.len().max(1))
    }

    fn group<N>(&self, name: &str, rows: &[usize], shut: bool) -> Part<N> {
        let by = self.kit.grouped().unwrap_or(0);
        let own = self.kit.column(by);
        let first = rows.first().map_or("", |at| self.seen.cell(*at, by));
        let shown: Vec<Kid<N>> = match own.hold {
            Hold::Status => vec![cell::status(&own, first, "").into()],
            Hold::Person => vec![part("span", "ot-tb-person").add(cell::face(sums::first(first), None)).add(text("", name)).into()],
            _ => vec![Kid::Text(if name.trim().is_empty() { "None".into() } else { name.into() })],
        };
        let count = text("ot-tb-count", rows.len().to_string()).add(text("sr-only", if rows.len() == 1 { " row" } else { " rows" }));
        let line = if self.hand && self.kit.p.has("fold") {
            button("ot-tb-grouped", Deed::Fold(name.into())).set("aria-expanded", (!shut).to_string()).add(icon("ot-tb-turner", icons::chevron_right())).all(shown).add(count)
        } else {
            part("span", "ot-tb-grouped").all(shown).add(count)
        };
        let before = self.before();
        let pad = super::PAD[self.kit.p.size_at()];
        let title = part("th", cx(&[pad, "ot-tb-group"])).set("scope", "rowgroup").set("colspan", (self.leads.len() + before).to_string()).put("role", self.role("rowheader")).add(line);
        let sums = self.shown.iter().skip(before).map(|at| part("td", cx(&[pad, "ot-tb-group", super::leaning(self.kit.column(*at).aligned())])).put("role", self.role("cell")).when(self.kit.p.has("stack"), "data-title", &self.kit.column(*at).title).all(self.sum(*at, rows)));
        let row = part("tr", "").put("role", self.role("row")).add(title).all(sums).all(self.has_menu().then(|| part("td", "ot-tb-group")));
        if self.hand { row.key(format!("group {name}")) } else { row }
    }

    fn totals<N>(&self) -> Option<Part<N>> {
        if self.seen.order.is_empty() || !self.shown.iter().any(|at| self.kit.column(*at).total.is_some()) {
            return None;
        }
        let before = self.before();
        let pad = super::PAD[self.kit.p.size_at()];
        let alone = self.shown.first().and_then(|at| self.sum::<N>(*at, &self.seen.order));
        let count = plural(self.seen.order.len(), "row", "rows");
        let title = part("th", cx(&[pad, "ot-tb-total text-left"])).set("scope", "row").set("colspan", (self.leads.len() + before).to_string()).put("role", self.role("rowheader")).when(self.sided(Side::Left) && before == 1, "data-pin", "left");
        let title = match alone {
            Some(sum) => title.add(sum),
            None => title.say("Total").add(text("ot-tb-dim ot-tb-of", count)),
        };
        let cells = self.shown.iter().skip(before).map(|at| {
            let own = self.kit.column(*at);
            self.placed(part("td", cx(&[pad, "ot-tb-total", super::leaning(own.aligned())])), *at).put("role", self.role("cell")).when(self.kit.p.has("stack"), "data-title", &own.title).all(self.sum(*at, &self.seen.order))
        });
        let row = part("tr", "").put("role", self.role("row")).add(title).all(cells).all(self.has_menu().then(|| part("td", "ot-tb-total").put("data-pin", self.menu_pin())));
        Some(part("tfoot", if self.stays() { "ot-tb-low" } else { "" }).put("role", self.role("rowgroup")).add(row))
    }
}
