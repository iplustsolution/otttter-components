use super::mega_css::{mega_css, tabs_css, MEGA_SKINS};
use super::menu::words::{backward, word, MenuWord};
use super::menu::address;
use super::{part, Kid, Part};
use crate::kit::entry::Tell;
use crate::kit::overlay::{anchored, button_look, hanging, place, Align, Side};
use crate::kit::cx;
use crate::{Color, Num, Radius, Variant, Visual};

mod make;
pub mod plan;
mod row;
pub mod words;

pub use plan::{neighbour, standing, MegaMood, MegaRoute, MegaSpot, MegaTravel, Standing};
pub use row::{megacard, megarow, Megalink, MegaRow, MegaRows};

use words::{mega_word, MegaWord};

const SURFACE: &str = "border border-stone-900/[0.08] bg-white text-stone-700 shadow-[inset_0_1px_0_rgb(255_255_255/0.8),0_1px_2px_-1px_rgb(28_25_23/0.14),0_16px_32px_-16px_rgb(28_25_23/0.2),0_48px_88px_-32px_rgb(28_25_23/0.36)] dark:border-white/10 dark:bg-stone-900 dark:text-stone-300 dark:shadow-[inset_0_1px_0_rgb(255_255_255/0.06),0_2px_4px_-1px_rgb(0_0_0/0.5),0_18px_34px_-14px_rgb(0_0_0/0.7),0_48px_88px_-24px_rgb(0_0_0/0.9)]";
const TRIGGER: &str = "ot-mg-t relative inline-flex h-9 shrink-0 cursor-pointer select-none items-center gap-1.5 whitespace-nowrap rounded-lg px-3 text-sm font-medium text-stone-700 no-underline outline-none transition-colors hover:bg-stone-900/[0.06] hover:text-stone-950 focus-visible:outline-2 focus-visible:outline-offset-2 aria-expanded:bg-stone-900/[0.06] aria-expanded:text-stone-950 [&:has(+:popover-open)]:bg-stone-900/[0.06] [&:has(+:popover-open)]:text-stone-950 dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white dark:aria-expanded:bg-white/10 dark:aria-expanded:text-white dark:[&:has(+:popover-open)]:bg-white/10 dark:[&:has(+:popover-open)]:text-white [&_svg]:size-4 [&_svg]:shrink-0";
const SIDE: &str = "min-w-0 border-t border-stone-900/10 bg-stone-900/[0.025] p-4 @xl:border-l @xl:border-t-0 @xl:p-5 dark:border-white/10 dark:bg-white/[0.03]";
const FOOT: &str = "ot-mg-dim border-t border-stone-900/10 bg-stone-900/[0.025] px-4 py-3 text-sm dark:border-white/10 dark:bg-white/[0.03]";
const HEADING: &str = "ot-mg-dim flex items-center gap-2 px-3 pb-1.5 pt-2 text-[0.8em] font-semibold tracking-wide text-stone-500 no-underline dark:text-stone-400 [&_svg]:size-3.5 [&_svg]:shrink-0";
const FRESH: &str = "rounded-full bg-orange-500/12 px-2 py-px text-[0.6875rem] font-semibold leading-4 text-orange-700 dark:bg-orange-400/15 dark:text-orange-300";
const FIND_BOX: &str = "ot-mg-dim flex shrink-0 items-center gap-3 border-b border-stone-900/10 px-5 py-1.5 text-stone-500 dark:border-white/10 dark:text-stone-400 [&_svg]:size-4 [&_svg]:shrink-0";
const FIND: &str = "ot-mg-ink h-9 w-full min-w-0 flex-1 appearance-none border-0 bg-transparent p-0 text-base text-stone-900 outline-none placeholder:text-stone-500 sm:text-sm dark:text-white dark:placeholder:text-stone-400 [&::-webkit-search-cancel-button]:hidden";
const BUTTON: &str = "size-10 shrink-0 cursor-pointer place-items-center rounded-xl text-stone-700 outline-none transition-colors hover:bg-stone-900/[0.06] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:text-stone-200 dark:hover:bg-white/10 [&_svg]:size-5";

props! {
    Megamenu [
        "start", "end", "center", "full", "sheet", "search", "inline", "dim", "plain",
        "glass", "neon", "terminal", "paper", "clay", "aurora",
    ] {
        label: String,
        icon: Visual,
        trigger: N,
        featured: N,
        footer: N,
        cols: Num,
        trigger_class: String,
        panel_class: String,
        grid_class: String,
        featured_class: String,
        items: MegaRows,
        sets: MegaSets,
        tabs: MegaTabs,
        cards: MegaRows,
        actions: MegaRows,
        menus: MegaEntries<N>,
        brand: N,
        end: N,
        by: String,
        here: String,
        placeholder: String,
        empty: String,
        onpick: Tell,
        onopen: Tell,
        lang: String,
    }
}

#[derive(Clone)]
pub struct MegaSet {
    pub label: String,
    pub icon: Option<Visual>,
    pub href: Option<String>,
    pub rows: Vec<MegaRow>,
}

pub fn megaset(label: impl Into<String>, rows: impl Into<MegaRows>) -> MegaSet {
    MegaSet { label: label.into(), icon: None, href: None, rows: rows.into().0 }
}

impl MegaSet {
    pub fn icon(mut self, icon: impl Into<Visual>) -> MegaSet {
        self.icon = Some(icon.into());
        self
    }
    pub fn href(mut self, address: impl Into<String>) -> MegaSet {
        self.href = Some(address.into());
        self
    }
}

#[derive(Clone, Default)]
pub struct MegaSets(pub Vec<MegaSet>);

impl<const N: usize> From<[MegaSet; N]> for MegaSets {
    fn from(sets: [MegaSet; N]) -> MegaSets {
        MegaSets(sets.into())
    }
}

impl From<Vec<MegaSet>> for MegaSets {
    fn from(sets: Vec<MegaSet>) -> MegaSets {
        MegaSets(sets)
    }
}

#[derive(Clone)]
pub struct MegaTab {
    pub label: String,
    pub icon: Option<Visual>,
    pub text: Option<String>,
    pub badge: Option<String>,
    pub items: Vec<MegaRow>,
    pub sets: Vec<MegaSet>,
    pub cards: Vec<MegaRow>,
    pub cols: Option<Num>,
}

pub fn megatab(label: impl Into<String>) -> MegaTab {
    MegaTab { label: label.into(), icon: None, text: None, badge: None, items: Vec::new(), sets: Vec::new(), cards: Vec::new(), cols: None }
}

impl MegaTab {
    pub fn icon(mut self, icon: impl Into<Visual>) -> MegaTab {
        self.icon = Some(icon.into());
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> MegaTab {
        self.text = Some(text.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> MegaTab {
        self.badge = Some(text.to_string());
        self
    }
    pub fn items(mut self, rows: impl Into<MegaRows>) -> MegaTab {
        self.items = rows.into().0;
        self
    }
    pub fn sets(mut self, sets: impl Into<MegaSets>) -> MegaTab {
        self.sets = sets.into().0;
        self
    }
    pub fn cards(mut self, cards: impl Into<MegaRows>) -> MegaTab {
        self.cards = cards.into().0;
        self
    }
    pub fn cols(mut self, cols: impl Into<Num>) -> MegaTab {
        self.cols = Some(cols.into());
        self
    }
}

#[derive(Clone, Default)]
pub struct MegaTabs(pub Vec<MegaTab>);

impl<const N: usize> From<[MegaTab; N]> for MegaTabs {
    fn from(tabs: [MegaTab; N]) -> MegaTabs {
        MegaTabs(tabs.into())
    }
}

impl From<Vec<MegaTab>> for MegaTabs {
    fn from(tabs: Vec<MegaTab>) -> MegaTabs {
        MegaTabs(tabs)
    }
}

pub struct MegaPane<N> {
    pub items: Vec<MegaRow>,
    pub sets: Vec<MegaSet>,
    pub tabs: Vec<MegaTab>,
    pub cards: Vec<MegaRow>,
    pub actions: Vec<MegaRow>,
    pub own: Vec<N>,
    pub featured: Option<N>,
    pub footer: Option<N>,
    pub cols: Option<Num>,
}

impl<N> Default for MegaPane<N> {
    fn default() -> Self {
        MegaPane { items: Vec::new(), sets: Vec::new(), tabs: Vec::new(), cards: Vec::new(), actions: Vec::new(), own: Vec::new(), featured: None, footer: None, cols: None }
    }
}

pub struct MegaEntry<N> {
    pub label: String,
    pub icon: Option<Visual>,
    pub href: Option<String>,
    pub badge: Option<String>,
    pub full: bool,
    pub pane: MegaPane<N>,
}

pub fn megaentry<N>(label: impl Into<String>) -> MegaEntry<N> {
    MegaEntry { label: label.into(), icon: None, href: None, badge: None, full: false, pane: MegaPane::default() }
}

impl<N> MegaEntry<N> {
    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn href(mut self, address: impl Into<String>) -> Self {
        self.href = Some(address.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> Self {
        self.badge = Some(text.to_string());
        self
    }
    pub fn full(mut self) -> Self {
        self.full = true;
        self
    }
    pub fn items(mut self, rows: impl Into<MegaRows>) -> Self {
        self.pane.items = rows.into().0;
        self
    }
    pub fn sets(mut self, sets: impl Into<MegaSets>) -> Self {
        self.pane.sets = sets.into().0;
        self
    }
    pub fn tabs(mut self, tabs: impl Into<MegaTabs>) -> Self {
        self.pane.tabs = tabs.into().0;
        self
    }
    pub fn cards(mut self, cards: impl Into<MegaRows>) -> Self {
        self.pane.cards = cards.into().0;
        self
    }
    pub fn actions(mut self, rows: impl Into<MegaRows>) -> Self {
        self.pane.actions = rows.into().0;
        self
    }
    pub fn own(mut self, node: impl Into<N>) -> Self {
        self.pane.own.push(node.into());
        self
    }
    pub fn featured(mut self, node: impl Into<N>) -> Self {
        self.pane.featured = Some(node.into());
        self
    }
    pub fn footer(mut self, node: impl Into<N>) -> Self {
        self.pane.footer = Some(node.into());
        self
    }
    pub fn cols(mut self, cols: impl Into<Num>) -> Self {
        self.pane.cols = Some(cols.into());
        self
    }

    pub fn plain(&self) -> bool {
        self.pane.is_empty()
    }

    pub fn trigger<M>(mut self, menu: &Megamenu<N>, id: &str, at: usize, mood: &MegaMood, here: &str, panel: Option<bool>) -> Part<M> {
        let open = mood.open == Some(at);
        let plain = panel.is_none();
        let stands = panel == Some(true) || self.href.as_deref().is_some_and(|href| standing(href, here) != Standing::Apart);
        let mut made = part(if plain { "a" } else { "button" }, menu.trigger_classes()).set("id", format!("{id}-t-{at}")).when(stands, "data-here", "");
        made = if plain {
            let href = self.href.take().and_then(|href| address(&href));
            let page = href.as_deref().is_some_and(|href| standing(href, here) == Standing::Page);
            made.when(href.is_none(), "aria-disabled", "true").put("href", href).when(page, "aria-current", "page")
        } else {
            made.set("type", "button").set("aria-expanded", open.to_string()).set("aria-controls", format!("{id}-p-{at}"))
        };
        made.all(face(self.icon.take(), &self.label, self.badge.take(), !plain))
    }
}

impl<N> From<&str> for MegaEntry<N> {
    fn from(label: &str) -> Self {
        megaentry(label)
    }
}

pub struct MegaEntries<N>(pub Vec<MegaEntry<N>>);

impl<N> From<Vec<MegaEntry<N>>> for MegaEntries<N> {
    fn from(entries: Vec<MegaEntry<N>>) -> Self {
        MegaEntries(entries)
    }
}

pub struct MegaFrame<'a> {
    pub base: &'a str,
    pub tab: usize,
    pub all: bool,
    pub lang: Option<&'a str>,
    pub color: Option<Color>,
    pub grid_class: Option<&'a str>,
    pub featured_class: Option<&'a str>,
}

fn sign<N>(class: &str, visual: impl Into<Visual>) -> Part<N> {
    part("span", cx(&["inline-flex shrink-0", class])).set("aria-hidden", "true").add(Kid::from(visual.into()))
}

fn face<N>(icon: Option<Visual>, label: &str, badge: Option<String>, opens: bool) -> Vec<Part<N>> {
    let mut all = Vec::new();
    all.extend(icon.map(|icon| sign("", icon)));
    all.push(part("span", "truncate").say(label));
    all.extend(badge.map(|badge| part("span", FRESH).say(badge)));
    all.extend(opens.then(|| sign("ot-mg-v2 opacity-60 [&_svg]:size-3.5", crate::icons::chevron_down())));
    all
}

fn columns(asked: Option<Num>, sets: usize) -> usize {
    asked.map_or(if sets == 0 { 2 } else { sets }, |cols| cols.get() as usize).clamp(1, 4)
}

fn grid<N>(cols: usize, kids: Vec<Kid<N>>, yours: Option<&str>) -> Part<N> {
    let cols = match cols {
        1 => "grid-cols-1",
        2 => "grid-cols-1 @md:grid-cols-2",
        3 => "grid-cols-1 @md:grid-cols-2 @2xl:grid-cols-3",
        _ => "grid-cols-1 @md:grid-cols-2 @2xl:grid-cols-3 @4xl:grid-cols-4",
    };
    let class = crate::tw(&cx(&["ot-mg-g grid content-start gap-1 p-2 @md:p-3", cols]), yours);
    part("div", "@container min-w-0").add(part("div", class).all(kids).add(part("i", "ot-mg-h").set("aria-hidden", "true")))
}

fn set<N>(from: MegaSet, id: String, frame: &MegaFrame) -> Part<N> {
    let href = from.href.as_deref().and_then(address);
    let linked = href.is_some();
    let class = if linked { cx(&[HEADING, "ot-mg-l rounded-lg outline-none transition-colors hover:text-stone-950 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-orange-600 dark:hover:text-white"]) } else { HEADING.to_string() };
    let heading = part(if linked { "a" } else { "p" }, class)
        .set("id", id.clone())
        .put("href", href)
        .all(from.icon.map(|icon| sign("", icon)))
        .say(from.label)
        .all(linked.then(|| sign("ot-mg-go rtl:-scale-x-100", crate::icons::chevron_right())));
    part("div", "ot-mg-set min-w-0").set("role", "group").set("aria-labelledby", id).add(heading).all(from.rows.into_iter().map(|row| row.draw(frame.color, frame.lang)))
}

fn cells<N>(items: Vec<MegaRow>, sets: Vec<MegaSet>, id: &str, frame: &MegaFrame) -> Vec<Kid<N>> {
    let rows = items.into_iter().map(|row| row.draw(frame.color, frame.lang));
    let mut all: Vec<Kid<N>> = if sets.is_empty() {
        rows.map(Kid::Part).collect()
    } else {
        let loose: Vec<Part<N>> = rows.collect();
        (!loose.is_empty()).then(|| Kid::Part(part("div", "ot-mg-set min-w-0").all(loose))).into_iter().collect()
    };
    all.extend(sets.into_iter().enumerate().map(|(at, one)| Kid::Part(set(one, format!("{id}-set-{at}"), frame))));
    all
}

fn beside<N>(main: Part<N>, side: Option<Part<N>>) -> Part<N> {
    let class = if side.is_some() { "grid min-w-0 grid-cols-1 @xl:grid-cols-[minmax(0,1fr)_16rem]" } else { "grid min-w-0 grid-cols-1" };
    part("div", class).add(main).all(side)
}

fn shelf<N>(cards: Vec<MegaRow>, frame: &MegaFrame) -> Option<Part<N>> {
    (!cards.is_empty()).then(|| part("div", cx(&["ot-mg-shelf", SIDE, "grid content-start gap-3"])).all(cards.into_iter().map(|card| card.carded().draw(frame.color, frame.lang))))
}

impl MegaTab {
    fn page<N>(self, at: usize, frame: &MegaFrame) -> Part<N> {
        let cols = columns(self.cols, self.sets.len());
        let id = format!("{}-page-{at}", frame.base);
        let cells = cells(self.items, self.sets, &id, frame);
        let side = shelf(self.cards, frame);
        part("div", "ot-mg-page @container min-w-0").set("role", "group").set("aria-label", self.label).add(beside(grid(cols, cells, frame.grid_class), side))
    }

    fn handle<N>(&self, at: usize, frame: &MegaFrame) -> Part<N> {
        let input = part("input", "sr-only")
            .set("type", "radio")
            .set("id", format!("{}-tab-{at}", frame.base))
            .set("name", format!("{}-tab", frame.base))
            .set("value", at.to_string())
            .when(at == frame.tab, "checked", "");
        let words = part("span", "min-w-0 flex-1")
            .add(part("span", "ot-mg-ink block truncate font-semibold text-stone-900 dark:text-white").say(self.label.clone()))
            .all(self.text.clone().map(|text| part("span", "ot-mg-dim ot-mg-hint block text-[0.86em] leading-snug text-stone-500 dark:text-stone-400").say(text)));
        part("label", "ot-mg-tab")
            .add(input)
            .all(self.icon.clone().map(|icon| sign("ot-mg-dim text-stone-500 dark:text-stone-400 [&_svg]:size-[1.15em]", icon)))
            .add(words)
            .all(self.badge.clone().map(|badge| part("span", FRESH).say(badge)))
    }
}

impl<N> MegaPane<N> {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.sets.is_empty() && self.tabs.is_empty() && self.cards.is_empty() && self.actions.is_empty() && self.own.is_empty() && self.featured.is_none() && self.footer.is_none()
    }

    fn lone(&self) -> bool {
        self.items.is_empty() && self.sets.is_empty() && self.tabs.is_empty() && self.own.is_empty() && !self.cards.is_empty()
    }

    pub fn width(&self) -> usize {
        let count = if self.lone() { self.cards.len() } else { self.sets.len() };
        let cols = columns(self.cols, count);
        if !self.tabs.is_empty() {
            let most = self.tabs.iter().map(|tab| columns(tab.cols, tab.sets.len())).max().unwrap_or(1);
            let shelf = self.featured.is_some() || self.tabs.iter().any(|tab| !tab.cards.is_empty());
            return match (most, shelf) {
                (1, false) => 40,
                (1, true) | (2, false) => 52,
                (2, true) => 64,
                (3, false) => 68,
                _ => 80,
            };
        }
        let side = self.featured.is_some() || (!self.cards.is_empty() && !self.lone());
        match (cols, side) {
            (1, true) if !self.cards.is_empty() => 40,
            (1, _) => 22,
            (2, false) => 36,
            (2, true) => 48,
            (3, false) => 52,
            (3, true) => 64,
            (_, false) => 68,
            _ => 80,
        }
    }

    pub fn draw(self, frame: &MegaFrame) -> Part<N> {
        let lone = self.lone();
        let cols = columns(self.cols, if lone { self.cards.len() } else { self.sets.len() });
        let (cards, spare) = if lone { (self.cards, Vec::new()) } else { (Vec::new(), self.cards) };
        let mut kids = cells(self.items, self.sets, frame.base, frame);
        kids.extend(cards.into_iter().map(|card| Kid::Part(card.carded().draw(frame.color, frame.lang))));
        kids.extend(self.own.into_iter().map(Kid::Own));
        let mut main = part("div", "min-w-0");
        if !kids.is_empty() || self.tabs.is_empty() {
            main = main.add(grid(cols, kids, frame.grid_class));
        }
        if !self.tabs.is_empty() {
            let rail = part("div", "ot-mg-rail")
                .set("role", "radiogroup")
                .set("aria-label", mega_word(frame.lang, MegaWord::Sections))
                .all(self.tabs.iter().enumerate().map(|(at, tab)| tab.handle::<N>(at, frame)))
                .add(part("i", "ot-mg-k").set("aria-hidden", "true"));
            let pages = part("div", "ot-mg-pages").all(self.tabs.into_iter().enumerate().map(|(at, tab)| tab.page::<N>(at, frame)));
            main = main.add(part("div", "ot-mg-tabs").when(frame.all, "data-all", "").add(rail).add(pages));
        }
        let featured = self.featured.map(|own| part("div", crate::tw(SIDE, frame.featured_class)).add(Kid::Own(own)));
        let side = match (featured, shelf(spare, frame)) {
            (Some(one), Some(two)) => Some(part("div", "min-w-0").add(one).add(two)),
            (one, two) => one.or(two),
        };
        let quick = (!self.actions.is_empty()).then(|| part("div", "ot-mg-foot").all(self.actions.into_iter().map(|row| row.quick())));
        part("div", "ot-mg-in @container")
            .add(beside(main, side))
            .all(quick)
            .all(self.footer.map(|own| part("div", FOOT).add(Kid::Own(own))))
    }
}

impl<N> Megamenu<N> {
    pub fn place(&self) -> (Side, Align) {
        place(&self.look, Side::Bottom, Align::Start)
    }

    pub fn skin(&self) -> Option<&'static str> {
        MEGA_SKINS.into_iter().find(|name| self.look.has(name))
    }

    fn skinned(&self) -> String {
        self.skin().map(|name| format!("ot-mg-{name}")).unwrap_or_default()
    }

    pub fn flat(&self) -> bool {
        self.look.has("inline")
    }

    pub fn hovers(&self, usual: bool) -> bool {
        self.by.as_deref().map_or(usual, |by| by.trim() == "hover")
    }

    pub fn mirrored(&self) -> bool {
        backward(self.lang.as_deref())
    }

    pub fn pane(&mut self) -> MegaPane<N> {
        MegaPane {
            items: self.items.take().unwrap_or_default().0,
            sets: self.sets.take().unwrap_or_default().0,
            tabs: self.tabs.take().unwrap_or_default().0,
            cards: self.cards.take().unwrap_or_default().0,
            actions: self.actions.take().unwrap_or_default().0,
            own: std::mem::take(&mut self.kids),
            featured: self.featured.take(),
            footer: self.footer.take(),
            cols: self.cols,
        }
    }

    pub fn frame<'a>(&'a self, base: &'a str, tab: usize, all: bool) -> MegaFrame<'a> {
        MegaFrame { base, tab, all, lang: self.lang.as_deref(), color: self.look.color, grid_class: self.grid_class.as_deref(), featured_class: self.featured_class.as_deref() }
    }

    pub fn wrap_classes(&self) -> String {
        let hover = if self.hovers(false) && !self.flat() { "ot-mg-hover" } else { "" };
        let shape = if self.flat() { "ot-mg relative block w-full min-w-0" } else { "ot-mg relative inline-flex shrink-0 [anchor-scope:--ot] [anchor-name:--ot]" };
        self.look.finish(&cx(&[shape, hover, &self.skinned()]))
    }

    fn size(&self) -> &'static str {
        self.look.pick(["text-xs", "text-[0.8125rem]", "text-sm", "text-base", "text-lg"])
    }

    fn round(&self) -> &'static str {
        self.look.radius_or(Radius::Xl).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"])
    }

    fn panel(&self, layer: &str, width: usize) -> String {
        let width = match width {
            _ if self.flat() => "w-full",
            _ if self.look.has("full") => "",
            22 => "w-[min(22rem,calc(100vw-1rem))]",
            36 => "w-[min(36rem,calc(100vw-1rem))]",
            40 => "w-[min(40rem,calc(100vw-1rem))]",
            48 => "w-[min(48rem,calc(100vw-1rem))]",
            52 => "w-[min(52rem,calc(100vw-1rem))]",
            64 => "w-[min(64rem,calc(100vw-1rem))]",
            68 => "w-[min(68rem,calc(100vw-1rem))]",
            _ => "w-[min(80rem,calc(100vw-1rem))]",
        };
        crate::tw(&cx(&["ot-mg-p p-0", layer, SURFACE, width, self.round(), self.size()]), self.panel_class.as_deref())
    }

    pub fn float_classes(&self, width: usize) -> String {
        let (side, align) = self.place();
        if self.flat() {
            return self.panel("relative", width);
        }
        self.panel(&cx(&["max-h-[calc(100dvh-5rem)] [position-anchor:--ot]", anchored(side, align)]), width)
    }

    pub fn hang_classes(&self, width: usize) -> String {
        let (side, align) = self.place();
        self.panel(&cx(&["max-h-[calc(100dvh-5rem)] absolute z-[80] supports-[anchor-scope:all]:fixed supports-[anchor-scope:all]:translate-none [position-anchor:--ot]", hanging(side, align), anchored(side, align)]), width)
    }

    fn trigger_look(&self) -> String {
        if self.look.variant.is_some() || self.look.color.is_some() {
            let look = button_look(&self.look, None, Variant::Ghost, None);
            return cx(&["ot-mg-t relative", &look]);
        }
        let size = self.look.pick(["h-7 px-2 text-xs", "h-8 px-2.5 text-[0.8125rem]", "", "h-10 px-3.5 text-base", "h-12 px-4 text-lg"]);
        let radius = self.look.radius.map_or("", |radius| radius.pick(["rounded-none", "rounded-md", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-full"]));
        crate::tw(&cx(&[TRIGGER, self.look.tone_or(Color::Primary).focus]), Some(&cx(&[size, radius])))
    }

    pub fn trigger_classes(&self) -> String {
        crate::tw(&self.trigger_look(), self.trigger_class.as_deref())
    }

    pub fn opener(&mut self, stands: bool) -> Part<N> {
        let label = self.label.take().unwrap_or_else(|| mega_word(self.lang.as_deref(), MegaWord::Menu).into());
        part("button", self.trigger_classes()).set("type", "button").when(stands, "data-here", "").all(face(self.icon.take(), &label, None, true))
    }

    pub fn css(&self, tabs: usize, bar: bool) -> String {
        mega_css(bar, self.look.has("sheet"), self.skin()) + &tabs_css(tabs)
    }

    pub fn find_classes(&self) -> (&'static str, &'static str) {
        (FIND_BOX, FIND)
    }

    pub fn say(&self, which: MenuWord) -> &'static str {
        word(self.lang.as_deref(), which)
    }

    pub fn tell(&self, which: MegaWord) -> &'static str {
        mega_word(self.lang.as_deref(), which)
    }

    pub fn row_classes(&self) -> String {
        let shell = if self.look.has("plain") { "" } else { "rounded-2xl border border-stone-900/10 bg-white p-1.5 shadow-xs dark:border-white/10 dark:bg-stone-900" };
        self.look.finish(&cx(&["ot-mg-row flex w-full min-w-0 items-center gap-2", shell]))
    }

    pub fn bar_classes(&self) -> String {
        cx(&["ot-mg ot-mg-bar", &self.skinned()])
    }

    pub fn list_classes(&self) -> &'static str {
        "ot-mg-n bg-white text-stone-700 dark:bg-stone-900 dark:text-stone-300"
    }

    pub fn cell_classes(&self) -> String {
        crate::tw(&cx(&["ot-mg-p", SURFACE, self.round(), self.size()]), self.panel_class.as_deref())
    }

    pub fn sheet_classes(&self) -> String {
        crate::tw(&cx(&["ot-mg-s", SURFACE, self.round()]), self.panel_class.as_deref())
    }

    pub fn line(&self) -> Option<&'static str> {
        ["start", "center", "end"].into_iter().find(|word| self.look.has(word))
    }

    pub fn burger(&self, list: &str) -> Part<N> {
        part("button", cx(&["ot-mg-b grid", BUTTON]))
            .set("type", "button")
            .set("popovertarget", list)
            .set("aria-label", mega_word(self.lang.as_deref(), MegaWord::Menu))
            .add(sign("", crate::icons::menu()))
    }

    pub fn crown(&self, list: &str) -> Part<N> {
        part("div", "ot-mg-x")
            .add(part("span", "ot-mg-ink truncate font-semibold text-stone-950 dark:text-white").say(self.label.clone().unwrap_or_else(|| mega_word(self.lang.as_deref(), MegaWord::Menu).into())))
            .add(
                part("button", cx(&["grid", BUTTON]))
                    .set("type", "button")
                    .set("popovertarget", list)
                    .set("popovertargetaction", "hide")
                    .set("aria-label", mega_word(self.lang.as_deref(), MegaWord::Close))
                    .add(sign("", crate::icons::x())),
            )
    }
}
