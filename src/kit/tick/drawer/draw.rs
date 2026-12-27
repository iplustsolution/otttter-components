use super::level::Level;
use super::live::{Deed, Zone};
use super::words::{Speech, Word};
use super::{Drawer, Edge, SHADE};
use crate::kit::cx;
use crate::kit::press::spoken_keys;
use crate::kit::tick::drawer_css::{sheet, Wants};
use crate::kit::tick::{part, Act, Kid, Part};
use crate::{icons, Visual};

pub struct Slots<N> {
    pub kids: Vec<N>,
    pub foot: Option<N>,
    pub asks: bool,
}

pub struct Pieces<N> {
    pub kids: Vec<N>,
    pub foot: Option<N>,
    pub actions: Option<N>,
    pub bar: Option<N>,
    pub mini: Option<N>,
}

pub struct View {
    pub open: bool,
    pub at: f64,
    pub top: bool,
    pub pulls: bool,
    pub far: bool,
    pub lines: bool,
    pub back: bool,
    pub flung: bool,
    pub asks: bool,
    pub low: bool,
    pub nudge: u32,
    pub level: usize,
    pub wide: Option<f64>,
    pub rule: String,
    pub mark: String,
    pub clicks: bool,
}

pub struct Plan {
    pub id: String,
    pub edge: Edge,
    pub live: bool,
    pub auto: bool,
    pub floats: bool,
    pub inside: bool,
    pub in_page: bool,
    pub rail: bool,
    pub sheet: bool,
    pub modeless: bool,
    pub push: bool,
    pub persistent: bool,
    pub swipe: bool,
    pub resize: bool,
    pub answers: bool,
    pub back: bool,
    pub pager: bool,
    pub stops: Vec<f64>,
    pub peek: Option<f64>,
    pub wide: String,
    pub tall: String,
    pub back_to: Option<String>,
    guard: bool,
    folded: bool,
    expand: bool,
    center: bool,
    full: bool,
    floating: bool,
    blur: bool,
    closable: bool,
    newest: bool,
    loading: bool,
    grip: bool,
    skin: Option<&'static str>,
    round: Option<&'static str>,
    mark: String,
    title: Option<String>,
    text: Option<String>,
    eyebrow: Option<String>,
    badge: Option<String>,
    note: Option<String>,
    count: Option<String>,
    cover: Option<String>,
    icon: Option<Visual>,
    error: Option<String>,
    reset: Option<String>,
    no: Option<String>,
    yes: Option<String>,
    yes_busy: bool,
    yes_off: bool,
    pub yes_keys: Option<String>,
    prev_off: bool,
    next_off: bool,
    speech: Speech,
    root_class: String,
    panel_class: String,
    head_class: String,
    title_class: String,
    body_class: String,
    foot_class: String,
    icon_class: String,
    yes_class: String,
    no_class: String,
}

fn joined(own: &str, yours: Option<&str>) -> String {
    cx(&[own, yours.unwrap_or_default()])
}

impl Plan {
    pub fn of<N>(p: &mut Drawer<N>, id: &str) -> Plan {
        let (edge, tone) = (p.edge(), p.look.tone());
        let has = |word: &str| p.look.has(word);
        let class = p.look.class.clone().unwrap_or_default();
        let (outer, inner): (Vec<&str>, Vec<&str>) = class.split_whitespace().partition(|word| word.contains("backdrop:") || word.starts_with("z-"));
        let shaded = outer.iter().any(|word| word.contains("backdrop:bg-"));
        let stops = if edge.beside() && !has("sheet") { Vec::new() } else { p.stops() };
        let in_page = p.in_page();
        Plan {
            id: id.to_string(),
            edge,
            live: false,
            auto: !has("persistent"),
            floats: p.floats(),
            inside: has("inside"),
            in_page,
            rail: has("rail"),
            sheet: has("sheet") && edge.beside() && !in_page,
            modeless: has("modeless") || has("push"),
            push: has("push") && edge.beside(),
            persistent: has("persistent"),
            swipe: !has("no_swipe") && !in_page,
            resize: has("resize") && edge.beside(),
            answers: false,
            back: false,
            pager: false,
            peek: p.peek.map(|peek| peek.get().clamp(0.0, 600.0)).filter(|_| edge == Edge::Bottom),
            wide: p.width_text(),
            tall: p.height_text(),
            back_to: p.back_to.take(),
            guard: p.guard.unwrap_or(false),
            folded: has("folded"),
            expand: has("expand"),
            center: has("center"),
            full: has("full"),
            floating: has("floating"),
            blur: has("blur"),
            closable: !has("no_close") && !in_page,
            newest: has("newest"),
            loading: p.loading.unwrap_or(false),
            grip: edge == Edge::Bottom || has("sheet"),
            skin: p.skin_name(),
            round: p.round(),
            mark: p.mark(),
            root_class: cx(&["ot-dw", if shaded { "ot-dw-own" } else { "" }, SHADE, &outer.join(" ")]),
            panel_class: cx(&[&crate::tw(&joined("ot-dw-panel", None), Some(&inner.join(" "))), p.panel_class.as_deref().unwrap_or_default()]),
            head_class: joined("ot-dw-head", p.header_class.as_deref()),
            title_class: joined("ot-dw-title", p.title_class.as_deref()),
            body_class: joined("ot-dw-body", p.body_class.as_deref()),
            foot_class: joined("ot-dw-foot", p.footer_class.as_deref()),
            icon_class: cx(&["ot-dw-icon", tone.fill_soft, tone.text]),
            yes_class: cx(&["ot-dw-yes", &p.yes_classes()]),
            no_class: p.no_classes(),
            title: p.title.take(),
            text: p.text.take(),
            eyebrow: p.eyebrow.take(),
            badge: p.badge.take(),
            note: p.note.take(),
            count: p.count.take(),
            cover: p.cover.take().as_deref().and_then(super::harmless),
            icon: p.icon.take(),
            error: p.error.take(),
            reset: p.reset.take(),
            no: p.no.take(),
            yes: p.yes.take(),
            yes_busy: p.yes_busy.unwrap_or(false),
            yes_off: p.yes_off.unwrap_or(false),
            yes_keys: p.yes_keys.take(),
            prev_off: p.prev_off.unwrap_or(false),
            next_off: p.next_off.unwrap_or(false),
            speech: Speech { lang: p.lang.take(), own: p.words.take().unwrap_or_default() },
            stops,
        }
    }

    pub fn yes_still(&self) -> bool {
        self.yes_busy || self.yes_off || self.yes.is_none()
    }

    pub fn far(&self) -> bool {
        self.modeless && !self.push && !self.inside && !self.in_page && self.peek.is_none()
    }

    fn say(&self, word: Word) -> String {
        self.speech.say(word)
    }

    fn closes<N>(&self, button: Part<N>, why: &'static str) -> Part<N> {
        let native = self.floats && !self.guard;
        let button = if native { button.set("popovertarget", self.id.clone()).set("popovertargetaction", "hide") } else { button };
        if self.live {
            button.on("click", Act::Drawer(Deed::Shut(why)))
        } else {
            button
        }
    }
}

fn key<N>(class: &str, name: &str, icon: impl ToString) -> Part<N> {
    part("button", class).set("type", "button").set("aria-label", name).set("title", name).add(Kid::Draw(icon.to_string()))
}

pub fn light<N>(mut p: Drawer<N>, id: &str, slots: Slots<N>) -> Part<N> {
    let pieces = Pieces { kids: slots.kids, foot: slots.foot, actions: p.actions.take(), bar: p.bar.take(), mini: p.mini.take() };
    let plan = Plan::of(&mut p, id);
    let root = page(&plan, &[], None, pieces);
    if slots.asks || plan.in_page {
        root
    } else {
        root.set("autofocus", "").set("tabindex", "-1")
    }
}

fn head<N>(plan: &Plan, view: Option<&View>, actions: Option<N>) -> Option<Part<N>> {
    let named = plan.title.is_some() || plan.text.is_some() || plan.eyebrow.is_some() || plan.badge.is_some();
    let tools = plan.closable || plan.expand || plan.pager || plan.back || plan.rail || actions.is_some();
    if !named && !tools && plan.icon.is_none() {
        return None;
    }
    let mut head = part("header", plan.head_class.clone());
    if plan.live && plan.swipe {
        head = head.on("pointerdown", Act::Drawer(Deed::Grab(Zone::Head)));
    }
    if plan.back {
        head = head.add(key("ot-dw-x ot-dw-prev", &plan.say(Word::Back), icons::arrow_left()).on("click", Act::Drawer(Deed::Back)));
    }
    if let Some(icon) = &plan.icon {
        head = head.add(part("span", plan.icon_class.clone()).set("aria-hidden", "true").add(Kid::from(icon.clone())));
    }
    let mut words = part("div", "ot-dw-words");
    if let Some(eyebrow) = &plan.eyebrow {
        words = words.add(part("p", "ot-dw-eyebrow").say(eyebrow));
    }
    if plan.title.is_some() || plan.badge.is_some() {
        let mut line = part("div", "ot-dw-line");
        if let Some(title) = &plan.title {
            line = line.add(part("h2", plan.title_class.clone()).set("id", format!("{}-title", plan.id)).say(title));
        }
        if let Some(badge) = &plan.badge {
            line = line.add(part("span", "ot-dw-badge").say(badge));
        }
        words = words.add(line);
    }
    if let Some(text) = &plan.text {
        words = words.add(part("p", "ot-dw-text").set("id", format!("{}-text", plan.id)).say(text));
    }
    head = head.add(words);
    let mut ends = part("div", "ot-dw-tools");
    if let Some(count) = &plan.count {
        ends = ends.add(part("span", "ot-dw-count").set("role", "status").say(count));
    }
    if plan.pager {
        let step = |word: Word, icon: &icons::Icon, deed: Deed, off: bool| key("ot-dw-x", &plan.say(word), icon).when(off, "disabled", "").on("click", Act::Drawer(deed));
        ends = ends.add(step(Word::Previous, &icons::chevron_up(), Deed::Previous, plan.prev_off)).add(step(Word::Next, &icons::chevron_down(), Deed::Next, plan.next_off));
    }
    if let Some(actions) = actions {
        ends = ends.add(Kid::Own(actions));
    }
    if plan.expand {
        let name = plan.say(Word::Larger);
        let input = part("input", "").set("type", "checkbox").set("role", "switch").set("aria-label", name.clone());
        ends = ends.add(part("label", "ot-dw-x ot-dw-big").set("title", name).add(input).add(Kid::Draw(icons::maximize_2().to_string())));
    }
    if plan.rail {
        ends = ends.add(fold(plan, view));
    }
    if plan.closable {
        ends = ends.add(plan.closes(key("ot-dw-x ot-dw-close", &plan.say(Word::Close), icons::x()), "close"));
    }
    if tools {
        head = head.add(ends);
    }
    Some(head)
}

fn fold<N>(plan: &Plan, view: Option<&View>) -> Part<N> {
    let name = plan.say(Word::Fold);
    let icon = Kid::Draw(if plan.edge == Edge::Left { icons::panel_left() } else { icons::panel_right() }.to_string());
    match view {
        Some(view) => part("button", "ot-dw-x ot-dw-fold").set("type", "button").set("aria-label", name.clone()).set("title", name).set("aria-pressed", (!view.open).to_string()).add(icon).on("click", Act::Drawer(Deed::Fold)),
        None => {
            let input = part("input", "").set("type", "checkbox").set("role", "switch").set("aria-label", name.clone()).when(plan.folded, "checked", "");
            part("label", "ot-dw-x ot-dw-fold").set("title", name).add(input).add(icon)
        }
    }
}

fn foot<N>(plan: &Plan, view: Option<&View>, own: Option<N>) -> Option<Part<N>> {
    if own.is_none() && plan.no.is_none() && plan.yes.is_none() && plan.note.is_none() && plan.reset.is_none() && plan.error.is_none() {
        return None;
    }
    let mut foot = part("footer", plan.foot_class.clone());
    if let Some(error) = &plan.error {
        foot = foot.add(part("p", "ot-dw-error").key(format!("e {error}")).set("role", "alert").add(Kid::Draw(icons::octagon_exclamation_point().to_string())).add(part("span", "").say(error)));
    }
    if let Some(note) = &plan.note {
        foot = foot.add(part("p", "ot-dw-note").say(note));
    }
    if let Some(reset) = &plan.reset {
        foot = foot.add(part("button", "ot-dw-reset").set("type", "button").say(reset).on("click", Act::Drawer(Deed::Reset)));
    }
    if let Some(own) = own {
        foot = foot.add(Kid::Own(own));
    }
    if let Some(no) = &plan.no {
        foot = foot.add(plan.closes(part("button", plan.no_class.clone()).set("type", "button").say(no), "no"));
    }
    if let Some(yes) = &plan.yes {
        let still = plan.yes_busy || plan.yes_off;
        let mut button = part("button", plan.yes_class.clone())
            .set("type", "button")
            .set("id", format!("{}-yes", plan.id))
            .set("data-yes", "")
            .when(still, "disabled", "")
            .when(plan.yes_busy, "aria-busy", "true");
        if plan.yes_busy {
            button = button.add(part("span", "ot-dw-spin").set("aria-hidden", "true"));
        }
        button = button.say(yes);
        if let Some(keys) = &plan.yes_keys {
            button = button.set("aria-keyshortcuts", spoken_keys(keys)).add(part("kbd", "ot-dw-kbd").set("aria-hidden", "true").say("↵"));
        }
        let mine = plan.answers && view.is_some_and(|view| view.clicks);
        foot = foot.add(if mine { button.on("click", Act::Drawer(Deed::Yes)) } else { plan.closes(button, "yes") });
    }
    Some(foot)
}

fn question<N>(plan: &Plan) -> Part<N> {
    let ask = plan.say(Word::Ask);
    part("div", "ot-dw-ask")
        .key("ask")
        .set("role", "alertdialog")
        .set("aria-label", ask.clone())
        .set("aria-describedby", format!("{}-lost", plan.id))
        .add(part("p", "ot-dw-asked").say(ask))
        .add(part("p", "ot-dw-lost").set("id", format!("{}-lost", plan.id)).say(plan.say(Word::Lost)))
        .add(
            part("div", "ot-dw-answers")
                .add(part("button", "ot-dw-keep").set("type", "button").set("id", format!("{}-keep", plan.id)).say(plan.say(Word::Keep)).on("click", Act::Drawer(Deed::Keep)))
                .add(part("button", "ot-dw-toss").set("type", "button").say(plan.say(Word::Discard)).on("click", Act::Drawer(Deed::Toss))),
        )
}

fn bones<N>(plan: &Plan) -> Part<N> {
    let row = || part("div", "ot-dw-bone").add(part("i", "")).add(part("span", "").add(part("b", "")).add(part("b", "")));
    part("div", "ot-dw-bones").set("role", "status").set("aria-label", plan.say(Word::Loading)).all((0..5).map(|_| row()))
}

fn menu<N>(plan: &Plan, levels: &[Level], now: usize, kids: Vec<N>) -> Part<N> {
    let mut rest = Some(kids);
    let ups = |level: usize| -> Vec<usize> {
        let mut found = Vec::new();
        let mut at = level;
        while let Some((up, _)) = levels.get(at).and_then(|level| level.up) {
            found.push(up);
            at = up;
        }
        found
    };
    let above = ups(now);
    let mut all = part("div", "ot-dw-levels");
    for (place, level) in levels.iter().enumerate() {
        let side = if place == now {
            "now"
        } else if above.contains(&place) {
            "past"
        } else {
            "next"
        };
        let mut page = part("div", "ot-dw-level").set("data-at", side).when(place != now, "inert", "");
        if level.up.is_some() {
            page = page.add(
                part("button", "ot-dw-up")
                    .set("type", "button")
                    .set("id", format!("{}-up-{place}", plan.id))
                    .set("aria-label", format!("{}: {}", plan.say(Word::Back), level.title))
                    .add(Kid::Draw(icons::chevron_left().to_string()))
                    .add(part("span", "").say(&level.title))
                    .on("click", Act::Drawer(Deed::Up)),
            );
        }
        let mut list = part("ul", "ot-dw-list").set("role", "list");
        for (line, row) in level.rows.iter().enumerate() {
            if let Some(group) = &row.link.group {
                list = list.add(part("li", "ot-dw-group").say(group));
            }
            list = list.add(part("li", "").add(link(plan, place, line, row.link.clone(), row.into)));
        }
        page = page.add(list);
        if place == 0 {
            page = page.all(rest.take().into_iter().flatten().map(Kid::Own));
        }
        all = all.add(page);
    }
    all
}

fn link<N>(plan: &Plan, level: usize, line: usize, row: super::DrawerLink, into: Option<usize>) -> Part<N> {
    let href = row.href.filter(|_| into.is_none() && !row.off);
    let deed = into.map_or(Deed::Row(level, line), Deed::Into);
    let mut link = match href {
        Some(href) => part("a", "ot-dw-link").set("href", href),
        None => part("button", "ot-dw-link").set("type", "button").when(row.off, "disabled", ""),
    };
    link = link.set("id", format!("{}-row-{level}-{line}", plan.id)).when(row.now, "aria-current", "page").put("title", plan.rail.then(|| row.title.clone())).when(row.danger, "data-danger", "").on("click", Act::Drawer(deed));
    if let Some(icon) = row.icon {
        link = link.add(part("span", "ot-dw-mark").set("aria-hidden", "true").add(Kid::from(icon)));
    }
    let mut words = part("span", "ot-dw-say").add(part("span", "").say(row.title));
    if let Some(text) = row.text {
        words = words.add(part("small", "").say(text));
    }
    link = link.add(words);
    if let Some(badge) = row.badge {
        link = link.add(part("span", "ot-dw-badge").say(badge));
    }
    if into.is_some() {
        link = link.add(part("span", "ot-dw-more").set("aria-hidden", "true").add(Kid::Draw(icons::chevron_right().to_string())));
    }
    link
}

pub fn page<N>(plan: &Plan, levels: &[Level], view: Option<&View>, pieces: Pieces<N>) -> Part<N> {
    let deed = |part: Part<N>, event: &'static str, deed: Deed| if plan.live { part.on(event, Act::Drawer(deed)) } else { part };
    let Pieces { kids, foot: own, actions, bar, mini } = pieces;
    let head = head(plan, view, actions);
    let foot = foot(plan, view, own);
    let mut panel = part("div", plan.panel_class.clone());
    let mut inner = part("div", "ot-dw-in");
    if let Some(cover) = &plan.cover {
        inner = inner.add(part("div", "ot-dw-cover").add(part("img", "").set("src", cover).set("alt", "")));
    }
    if plan.grip && !plan.in_page {
        let grip = if plan.live && (plan.stops.len() > 1 || plan.peek.is_some()) {
            part("button", "ot-dw-grip")
                .put("aria-expanded", plan.peek.and(view).map(|view| view.open.to_string()))
                .set("type", "button")
                .set("aria-label", plan.say(Word::Height))
                .on("click", Act::Drawer(Deed::Step))
                .on("keydown", Act::Drawer(Deed::StepKey))
        } else {
            part("div", "ot-dw-grip").set("aria-hidden", "true")
        };
        inner = inner.add(if plan.live && plan.swipe { grip.on("pointerdown", Act::Drawer(Deed::Grab(Zone::Head))) } else { grip });
    }
    if let Some(mini) = mini {
        let hides = view.is_some_and(|view| view.open);
        let strip = part("div", "ot-dw-mini").when(hides, "inert", "").add(Kid::Own(mini));
        inner = inner.add(deed(deed(strip, "pointerdown", Deed::Grab(Zone::Head)), "click", Deed::Ask));
    }
    if let Some(head) = head {
        inner = inner.add(head);
    }
    if let Some(bar) = bar {
        inner = inner.add(part("div", "ot-dw-bar").add(Kid::Own(bar)));
    }
    let mut body = part("div", plan.body_class.clone()).when(plan.newest, "data-newest", "");
    body = if plan.loading {
        body.set("aria-busy", "true").add(bones(plan))
    } else if levels.is_empty() {
        let kids = kids.into_iter().map(Kid::Own);
        if plan.newest { body.add(part("div", "").all(kids)) } else { body.all(kids) }
    } else {
        body.add(menu(plan, levels, view.map_or(0, |view| view.level), kids))
    };
    inner = inner.add(deed(body, "scroll", Deed::Scroll));
    if let Some(foot) = foot {
        inner = inner.add(foot);
    }
    if view.is_some_and(|view| view.asks) {
        inner = inner.add(question(plan));
    }
    panel = panel.add(inner);
    if plan.live && plan.swipe {
        panel = panel.on("pointerdown", Act::Drawer(Deed::Grab(Zone::Body)));
    }
    if plan.live && !plan.in_page {
        panel = panel.set("id", format!("{}-panel", plan.id)).set("tabindex", "-1").add(part("i", "ot-dw-n1").on("animationstart", Act::Drawer(Deed::Nested(true)))).add(part("i", "ot-dw-n0").on("animationstart", Act::Drawer(Deed::Nested(false))));
    }
    if plan.resize {
        let mut line = part("div", "ot-dw-line-x")
            .set("role", "separator")
            .set("aria-orientation", "vertical")
            .set("aria-label", plan.say(Word::Resize))
            .set("tabindex", "0")
            .on("pointerdown", Act::Drawer(Deed::Grab(Zone::Line)))
            .on("keydown", Act::Drawer(Deed::LineKey))
            .on("dblclick", Act::Drawer(Deed::LineReset));
        if let Some(wide) = view.and_then(|view| view.wide) {
            line = line.set("aria-valuenow", super::plain(wide)).set("aria-valuemin", "80").set("aria-valuemax", "4000");
        }
        panel = panel.add(line);
    }
    dress(plan, view, levels, panel)
}

fn dress<N>(plan: &Plan, view: Option<&View>, levels: &[Level], panel: Part<N>) -> Part<N> {
    let css = sheet(&plan.mark, &plan.wide, &plan.tall, &Wants {
        live: plan.live,
        page: plan.in_page,
        levels: !levels.is_empty(),
        snaps: !plan.stops.is_empty(),
        push: plan.push,
        sheet: plan.sheet,
        peek: plan.peek.is_some(),
        skin: plan.skin,
        edge: plan.edge,
        ask: plan.guard,
        bones: plan.loading,
        cover: plan.cover.is_some(),
        resize: plan.resize,
        inside: plan.inside,
    });
    let mark = view.map_or("", |view| view.mark.as_str());
    let modal = !plan.in_page && !plan.modeless;
    let mut root = part(if plan.in_page { "aside" } else { "div" }, cx(&[&plan.root_class, &plan.mark, mark]));
    root.main = true;
    root = root
        .set("id", plan.id.clone())
        .set("data-side", plan.edge.name())
        .put("data-round", plan.round.map(Into::into))
        .put("data-skin", plan.skin.map(Into::into))
        .when(plan.floating, "data-floating", "")
        .when(plan.full, "data-full", "")
        .when(plan.center, "data-center", "")
        .when(plan.sheet, "data-sheet", "")
        .when(plan.in_page, "data-page", "")
        .when(plan.inside, "data-inside", "")
        .when(plan.push, "data-push", "")
        .when(plan.persistent, "data-persistent", "")
        .when(plan.modeless, "data-modeless", "")
        .when(modal && !plan.inside, "data-lock", "")
        .when(!plan.stops.is_empty(), "data-snaps", "")
        .when(plan.peek.is_some(), "data-peek", "");
    root = match &plan.title {
        Some(_) => root.set("aria-labelledby", format!("{}-title", plan.id)),
        None => root.set("aria-label", plan.say(Word::Name)),
    };
    if plan.text.is_some() {
        root = root.set("aria-describedby", format!("{}-text", plan.id));
    }
    if !plan.in_page {
        root = root.set("role", "dialog").when(modal && !plan.inside, "aria-modal", "true");
    }
    if plan.floats {
        root = root.set("popover", if plan.auto { "auto" } else { "manual" });
    }
    if let Some(view) = view {
        root = root
            .set("data-open", view.open.to_string())
            .when(view.top, "data-top", "")
            .when(view.low, "data-low", "")
            .when(view.pulls, "data-held", if view.lines { "line" } else { "panel" })
            .when(view.far, "data-pull", "")
            .when(view.back, "data-back", "")
            .when(view.flung, "data-flung", "")
            .when(view.asks, "data-asks", "")
            .put("data-nudge", (view.nudge > 0).then(|| (view.nudge % 2).to_string()))
            .on("pointermove", Act::Drawer(Deed::Move))
            .on("pointerup", Act::Drawer(Deed::Let))
            .on("pointercancel", Act::Drawer(Deed::Lost))
            .on("keydown", Act::Drawer(Deed::Key));
    }
    root = root.add(part("style", "").add(Kid::Text(css)));
    if let Some(view) = view {
        root = root.add(part("style", "").add(Kid::Text(view.rule.clone())));
    }
    if plan.in_page {
        return root.add(panel);
    }
    let edge = |end: &'static str| part("span", "ot-dw-sr").set("tabindex", "0").on("focus", Act::Drawer(Deed::Wrap(end)));
    let traps = plan.live && modal && !plan.inside;
    if traps {
        root = root.add(edge("-end"));
    }
    if !plan.modeless {
        let shade = part("div", if plan.blur { "ot-dw-shade ot-dw-blur" } else { "ot-dw-shade" }).set("aria-hidden", "true");
        root = root.add(match (plan.live, plan.persistent) {
            (true, _) => shade.on("click", Act::Drawer(Deed::Shut("outside"))),
            (false, true) => shade,
            (false, false) => shade.add(part("button", "").set("type", "button").set("tabindex", "-1").set("popovertarget", plan.id.clone()).set("popovertargetaction", "hide")),
        });
    }
    root = root.add(panel);
    if traps {
        root = root.add(part("span", "ot-dw-sr").set("id", format!("{}-end", plan.id)).set("tabindex", "-1")).add(edge("-panel"));
    }
    root
}
