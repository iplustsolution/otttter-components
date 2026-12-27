use std::cell::RefCell;
use std::rc::Rc;

use super::list_css as css;
use super::sect::Run;
use super::{Act, Part, Slots};
use crate::kit::data::{asked, pager_sample, LIST_ITEM_FAR, LONG_PAGE, MANY_ROWS};
use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::cx;
use crate::{Color, Num, Strs, Variant, Visual};

pub mod item;
pub mod live;
mod view;

pub use item::{listrow, merge, named, rowact, FromRows, Given, GroupNotes, ListMove, ListRow, ListRows, RowAct, RowActs};
pub use live::{Deed, Kit, Mood};

pub mod read {
    pub use super::item::{AsRow, AsRows, AsTitle, AsTitles};
}

pub type RowTell = Rc<dyn Fn(String, String)>;
pub type RowFlip = Rc<dyn Fn(String, bool)>;
pub type RowMoved = Rc<dyn Fn(ListMove)>;
pub type RowsTold = Rc<dyn Fn(Vec<ListRow>)>;

pub fn tells(tell: impl Fn(String, String) + 'static) -> RowTell {
    Rc::new(tell)
}

pub fn flips(tell: impl Fn(String, bool) + 'static) -> RowFlip {
    Rc::new(tell)
}

pub fn moved(tell: impl Fn(ListMove) + 'static) -> RowMoved {
    Rc::new(tell)
}

pub fn told(tell: impl Fn(Vec<ListRow>) + 'static) -> RowsTold {
    Rc::new(tell)
}

#[derive(Clone)]
pub struct RowsPicked {
    pub get: Rc<dyn Fn() -> Vec<String>>,
    pub set: Listed,
}

pub fn picks(get: impl Fn() -> Vec<String> + 'static, set: impl Fn(Vec<String>) + 'static) -> RowsPicked {
    RowsPicked { get: Rc::new(get), set: Rc::new(set) }
}

pub struct RowSlots<N>(pub Vec<(String, N)>);

impl<N> Default for RowSlots<N> {
    fn default() -> Self {
        RowSlots(Vec::new())
    }
}

impl<N> RowSlots<N> {
    pub fn hold(&mut self, id: impl ToString, node: N) {
        self.0.push((id.to_string(), node));
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flow {
    pub started: bool,
    pub order: Vec<String>,
    pub moves: Vec<(String, i64)>,
    pub fresh: Vec<String>,
    pub known: Vec<String>,
    pub seen: u32,
    pub wave: u32,
}

impl Flow {
    pub fn step(&mut self, order: &[String], still: bool) {
        if self.started && self.order == order {
            return;
        }
        let old: std::collections::HashSet<&String> = self.order.iter().collect();
        let new: std::collections::HashSet<&String> = order.iter().collect();
        let mut moves = Vec::new();
        let mut fresh = Vec::new();
        if self.started && !still {
            let places: std::collections::HashMap<&String, usize> = self.order.iter().filter(|id| new.contains(id)).enumerate().map(|(at, id)| (id, at)).collect();
            for (at, id) in order.iter().filter(|id| old.contains(id)).enumerate() {
                let by = places.get(id).map_or(0, |was| *was as i64 - at as i64);
                if by != 0 {
                    moves.push((id.clone(), by.clamp(-12, 12)));
                }
            }
            fresh = order.iter().filter(|id| !old.contains(id)).cloned().collect();
        }
        self.wave = self.wave.wrapping_add(1);
        self.order = order.to_vec();
        self.moves = moves;
        self.fresh = fresh;
        self.started = true;
    }
}

pub type Track = Rc<RefCell<Flow>>;

#[derive(Clone, Default)]
pub struct Past {
    pub seen: Rc<Vec<ListRow>>,
    pub now: Rc<Vec<ListRow>>,
    pub track: Track,
}

props! {
    Listing [
        "check", "numbered", "divided",
        "lined", "cards", "inset", "inbox", "feed", "chat", "contacts", "settings", "menu", "files", "music", "ranking", "checklist", "features", "pros", "cons", "steps", "definition",
        "horizontal", "grid", "bento", "marquee", "masonry", "stack", "toc", "board", "rail",
        "dense", "glide", "dim", "stagger", "moves", "striped", "fold", "reverse", "loading",
        "pick", "many", "edit", "add", "delete", "reorder", "search", "filter", "sort", "sink", "fresh", "endless", "haptic", "sound",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        items: ListRows,
        icon: Visual,
        page_size: Num,
        empty: String,
        item_class: String,
        mark_class: String,
        title: String,
        text: String,
        level: Num,
        label: String,
        layout: String,
        mark: String,
        cols: Num,
        tall: Num,
        notes: GroupNotes,
        more: Num,
        max: Num,
        current: String,
        group_by: String,
        locale: String,
        actions: N,
        footer: N,
        start: N,
        put: RowSlots<N>,
        foot: RowSlots<N>,
        loading: bool,
        error: String,
        left: RowActs,
        right: RowActs,
        menu: RowActs,
        bulk: RowActs,
        sort: Strs,
        add: String,
        name: String,
        remember: String,
        picked: RowsPicked,
        change: RowsTold,
        onadd: Tell,
        onedit: RowTell,
        ondelete: Listed,
        onmove: RowMoved,
        ontick: RowFlip,
        onswitch: RowFlip,
        onpick: Listed,
        onopen: Tell,
        onact: RowTell,
        onmore: Run,
        onretry: Run,
        onsearch: Tell,
        track: Track,
    }
}

pub(super) const LAYOUTS: [&str; 26] = [
    "lined", "cards", "inset", "inbox", "feed", "chat", "contacts", "settings", "menu", "files", "music", "ranking", "checklist", "features", "pros", "cons", "steps", "definition", "horizontal", "grid", "bento",
    "marquee", "masonry", "stack", "toc", "board",
];
const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const OLD: [&str; 3] = ["check", "numbered", "divided"];

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Listing { look: $from.look, kids: Vec::new(), actions: None, footer: None, start: None, put: None, foot: None, $($field: $from.$field,)* }
    };
}

pub(super) struct Extra<N> {
    pub kids: Vec<N>,
    pub actions: Option<N>,
    pub footer: Option<N>,
    pub start: Option<N>,
    pub puts: Vec<Option<N>>,
    pub names: Vec<String>,
    pub foot: Vec<N>,
}

impl<N> Listing<N> {
    pub fn asked(&self) -> Option<usize> {
        asked(self.page_size)
    }

    pub fn jumps(&self, size: usize) -> bool {
        size > LONG_PAGE
    }

    pub fn pager_classes(&self) -> String {
        pager_sample(&self.look)
    }

    pub fn far_class(&self, total: usize) -> &'static str {
        if self.page_size.is_none() && self.kids.is_empty() && total > MANY_ROWS {
            LIST_ITEM_FAR
        } else {
            ""
        }
    }

    pub fn root_class(&self) -> String {
        let size = self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"]);
        let gap = if self.look.has("divided") { "divide-y divide-stone-900/[0.07] dark:divide-white/[0.07]" } else { self.look.pick(["gap-1.5", "gap-2", "gap-2.5", "gap-3", "gap-4"]) };
        self.look.finish(&cx(&["grid w-full min-w-0 list-none text-stone-700 dark:text-stone-300", size, gap]))
    }

    pub fn item_classes(&self) -> String {
        let far = self.far_class(self.count());
        crate::tw(&cx(&["flex min-w-0 items-start gap-3 leading-6", if self.look.has("divided") { "py-2.5" } else { "" }, far]), self.item_class.as_deref())
    }

    pub fn mark_classes(&self) -> String {
        let tone = self.look.tone_or(if self.look.has("check") { Color::Success } else { Color::Primary });
        let base = if self.icon.is_some() {
            cx(&["mt-[0.1875rem] inline-flex size-[1.125rem] shrink-0 items-center justify-center [&_svg]:size-[1.125rem]", tone.text])
        } else if self.look.has("check") {
            cx(&["mt-0.5 grid size-5 shrink-0 place-items-center rounded-full [&_svg]:size-3", tone.fill_soft, tone.text])
        } else if self.look.has("numbered") {
            cx(&["mt-0.5 grid size-5 shrink-0 place-items-center rounded-full text-[0.7rem] font-semibold tabular-nums", tone.fill_soft, tone.text])
        } else if self.look.color.is_some() {
            cx(&["mt-[0.5625rem] size-1.5 shrink-0 rounded-full", tone.fill])
        } else {
            "mt-[0.5625rem] size-1.5 shrink-0 rounded-full bg-stone-400 dark:bg-stone-500".to_string()
        };
        crate::tw(&base, self.mark_class.as_deref())
    }

    pub fn numbered(&self) -> bool {
        self.look.has("numbered")
    }

    pub fn titles(&mut self) -> Vec<String> {
        self.items.take().unwrap_or_default().0.into_iter().map(|row| row.title).collect()
    }

    pub fn is_plain(&self) -> bool {
        let look = &self.look;
        look.words.iter().all(|word| OLD.contains(word))
            && [&self.title, &self.text, &self.layout, &self.mark, &self.error, &self.current, &self.group_by, &self.label].into_iter().all(Option::is_none)
            && [&self.cols, &self.tall, &self.more].into_iter().all(Option::is_none)
            && self.look.variant.is_none()
            && self.loading.is_none()
            && self.actions.is_none()
            && self.footer.is_none()
            && self.put.is_none()
            && self.items.as_ref().map_or(true, |rows| rows.0.iter().all(ListRow::is_plain))
    }

    pub fn count(&self) -> usize {
        self.items.as_ref().map_or(0, |rows| rows.0.len())
    }

    pub fn window(&mut self, from: usize, to: usize) {
        if let Some(rows) = &mut self.items {
            rows.0.truncate(to);
            rows.0.drain(..from.min(rows.0.len()));
        }
    }

    pub fn settle(&mut self, past: Past) -> Past {
        let given = named(self.items.take().unwrap_or_default().0);
        let now = if past.track.borrow().started { merge(&past.seen, &past.now, &given) } else { given.clone() };
        self.track = Some(Rc::clone(&past.track));
        let now = Rc::new(now);
        self.items = Some(ListRows(given.clone()));
        Past { seen: Rc::new(given), now, track: past.track }
    }

    pub(super) fn split(mut self) -> (Listing<()>, Extra<N>) {
        let kids = std::mem::take(&mut self.kids);
        let (actions, footer, start) = (self.actions.take(), self.footer.take(), self.start.take());
        let (names, puts) = self.put.take().unwrap_or_default().0.into_iter().map(|(name, node)| (name, Some(node))).unzip();
        let foot = self.foot.take().unwrap_or_default().0.into_iter().map(|(_, node)| node).collect();
        let bare = bare!(self: items icon page_size empty item_class mark_class title text level label layout mark cols tall notes more max current group_by locale loading error left right menu bulk sort add
            name remember picked change onadd onedit ondelete onmove ontick onswitch onpick onopen onact onmore onretry onsearch track);
        (bare, Extra { kids, actions, footer, start, puts, names, foot })
    }

    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }
}

pub fn light<N>(p: Listing<N>) -> Part<N> {
    let (mut p, extra) = p.split();
    let rows = named(p.items.take().unwrap_or_default().0);
    view::dress(view::draw(&p, &rows, None, extra))
}

pub(super) struct Packed {
    actions: bool,
    footer: bool,
    start: bool,
    foot: usize,
    names: Vec<String>,
}

impl Packed {
    pub fn pack<N>(extra: Extra<N>) -> (Packed, Slots<N>) {
        let packed = Packed { actions: extra.actions.is_some(), footer: extra.footer.is_some(), start: extra.start.is_some(), foot: extra.foot.len(), names: extra.names };
        let mut kids = extra.foot;
        kids.extend(extra.kids);
        let panels = extra.actions.into_iter().chain(extra.footer).chain(extra.start).chain(extra.puts.into_iter().flatten()).collect();
        (packed, Slots { kids, reveal: None, panels })
    }

    pub fn open<N>(&self, slots: Slots<N>) -> Extra<N> {
        let mut panels = slots.panels.into_iter();
        let actions = if self.actions { panels.next() } else { None };
        let footer = if self.footer { panels.next() } else { None };
        let start = if self.start { panels.next() } else { None };
        let mut foot = slots.kids;
        let kids = foot.split_off(self.foot.min(foot.len()));
        Extra { kids, actions, footer, start, puts: panels.map(Some).collect(), names: self.names.clone(), foot }
    }
}

const DARK: &str = "[--ls-good:#34d399] [--ls-bad:#fca5a5] [--ls-warn:#fcd34d]";
const PALE: &str = "[--ls-good:#047857] [--ls-bad:#b91c1c] [--ls-warn:#b45309]";
const VARS: &str = "[--ls-p:#fff] [--ls-m:#1c1917] [--ls-good:#047857] [--ls-bad:#b91c1c] [--ls-warn:#b45309] [--ls-mat:#f2f1ef] dark:[--ls-p:#1c1917] dark:[--ls-m:#fafaf9] dark:[--ls-good:#34d399] dark:[--ls-bad:#fca5a5] dark:[--ls-warn:#fcd34d] dark:[--ls-mat:#0f0d0c]";
const NIGHT: [(&str, &str); 2] = [("neon", "[--ls-p:#0c0a12] [--ls-m:#fafaf9] [--ls-mat:#0c0a12]"), ("terminal", "[--ls-p:#07130c] [--ls-m:#d1fae5] [--ls-mat:#07130c]")];
const DAY: [(&str, &str); 2] = [("metal", "[--ls-p:#e7e5e4] [--ls-m:#1c1917] [--ls-mat:#d6d3d1]"), ("paper", "[--ls-p:#fdfaf3] [--ls-m:#292524] [--ls-mat:#f3ecdc]")];

impl Listing<()> {
    pub(super) fn lay(&self) -> &'static str {
        let named = self.layout.as_deref().and_then(|name| LAYOUTS.into_iter().find(|known| *known == name.trim()));
        named.or_else(|| LAYOUTS.into_iter().find(|name| self.has(name))).unwrap_or("list")
    }

    pub(super) fn wait(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub(super) fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.has(name))
    }

    pub(super) fn paint(&self) -> Option<&'static str> {
        let framed = matches!(self.lay(), "inbox" | "chat" | "contacts" | "files" | "music" | "checklist" | "ranking" | "menu" | "feed") && self.skin().is_none();
        match self.look.variant {
            Some(Variant::Ghost | Variant::Link) => None,
            Some(variant) => Some(variant.name()),
            None => framed.then_some("outline"),
        }
    }

    pub(super) fn vars(&self) -> String {
        let of = |list: &[(&str, &'static str)]| self.skin().and_then(|skin| list.iter().find(|(name, _)| *name == skin)).map(|(_, vars)| *vars);
        if let Some(vars) = of(&NIGHT) {
            return cx(&[vars, DARK]);
        }
        if let Some(vars) = of(&DAY) {
            return cx(&[vars, PALE]);
        }
        if self.paint() == Some("solid") {
            return cx(&["[--ls-p:#1c1917] [--ls-m:#fff] [--ls-mat:#1c1917]", DARK]);
        }
        VARS.into()
    }
}

#[derive(Clone, Default)]
pub struct Calls {
    more: Option<Run>,
    retry: Option<Run>,
}

impl Calls {
    pub fn run(&self, act: &Act) {
        let run = match act {
            Act::List(Deed::More) => &self.more,
            Act::List(Deed::Retry) => &self.retry,
            _ => &None,
        };
        run.iter().for_each(|run| run());
    }
}

impl<N> Listing<N> {
    pub fn bells(&self) -> Calls {
        Calls { more: self.onmore.clone(), retry: self.onretry.clone() }
    }
}

pub(super) fn sheet(found: &[String]) -> String {
    css::sheet(found)
}

#[macro_export]
macro_rules! listing {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_listing!([$($o)*] [$($b)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start listing Listing; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_rows {
    () => { $crate::kit::list::ListRows(::std::vec::Vec::new()) };
    ($($v:expr),+) => {{
        use $crate::kit::list::read::*;
        $crate::kit::list::ListRows(::std::vec![$((&$crate::kit::list::Given::new($v)).row()),+])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_given {
    ($v:expr) => {{
        use $crate::kit::list::read::*;
        (&$crate::kit::list::Given::new($v)).rows()
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_listing {
    ([] [] $p:ident $a:tt) => { $crate::__listing_light!($p $a) };
    ([] $b:tt $p:ident $a:tt) => { $crate::__listing_rich!($b $p $a) };
    ([(moves) $($o:tt)*] [] $p:ident $a:tt) => {{
        $crate::__listing_flow!($p);
        $crate::__weigh_listing!([$($o)*] [] $p $a)
    }};
    ([(checklist) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(board) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(pick) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(many) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(edit) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(add) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(delete) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(reorder) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(filter) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(sort) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(sink) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(fresh) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([(endless) $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([left $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([right $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([menu $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([bulk $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([sort $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([add $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([picked $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([change $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onadd $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onedit $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([ondelete $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onmove $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([ontick $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onswitch $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onpick $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onopen $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onact $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([onsearch $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([remember $($o:tt)*] $($n:tt)*) => { $crate::__listing_rich!($($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_listing!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_flow {
    ($p:ident) => {
        let __flow = keep($crate::kit::list::Track::default());
        $p.track = ::core::option::Option::Some(__flow.get());
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_light {
    ($p:ident [$($a:tt)*]) => {{
        let __paged = $p.asked().map(|__size| (__size, uid(), state(1usize)));
        if $p.is_plain() {
            $crate::__listing_plain!($p __paged [$($a)*])
        } else {
            $crate::__listing_drawn!($p __paged [$($a)*])
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_plain {
    ($p:ident $paged:ident [$($a:tt)*]) => {{
        let __item_class = $p.item_classes();
        let __mark_class = $p.mark_classes();
        let __icon = $p.icon.take();
        let __check = $p.look.has("check");
        let __numbered = $p.numbered();
        let __items = $p.titles();
        let __kids = ::std::mem::take(&mut $p.kids);
        let __total = __items.len() + __kids.len();
        let __size = $paged.as_ref().map(|__paged| __paged.0).filter(|__size| __total > *__size);
        let __per = __size.unwrap_or(__total).max(1);
        let __pages = __total.div_ceil(__per).max(1);
        let __page = $paged.as_ref().map_or(1, |__paged| __paged.2.get()).clamp(1, __pages);
        let __from = (__page - 1) * __per;
        let __count = __size.map(|_| __total);
        let __contents = __items.into_iter().map(Node::from).chain(__kids).enumerate().skip(__from).take(__per);
        let __none = $p.empty.take().filter(|_| __total == 0).map(|__text| li![class: $crate::kit::MUTED, __text]);
        let __list: ::std::vec::Vec<Node> = __contents.map(|(at, content)| {
            let __mark: Node = match __icon.clone() {
                ::core::option::Option::Some(visual) => span![class: __mark_class.clone(), aria-hidden: "true", $crate::__vis!(visual)],
                ::core::option::Option::None if __check => span![class: __mark_class.clone(), aria-hidden: "true", markup($crate::icons::check().to_string())],
                ::core::option::Option::None if __numbered => span![class: __mark_class.clone(), aria-hidden: "true", (at + 1).to_string()],
                ::core::option::Option::None => span![class: __mark_class.clone(), aria-hidden: "true"],
            };
            li![class: __item_class.clone(), aria-setsize: __count, aria-posinset: __count.map(|_| at + 1), __mark, div![class: "min-w-0 flex-1", content]]
        }).collect();
        let __id = $p.look.id.take().or_else(|| $paged.as_ref().map(|__paged| ::std::format!("{}-list", __paged.1)));
        let __root_class = $p.root_class();
        let __root = if __numbered {
            ol![class: __root_class, id: __id.clone(), role: "list", $($a)* __list, __none]
        } else {
            ul![class: __root_class, id: __id.clone(), role: "list", $($a)* __list, __none]
        };
        match $paged {
            ::core::option::Option::None => __root,
            ::core::option::Option::Some((_, _, __now)) => {
                let __foot = __size.map(|_| {
                    let __jump = __id.filter(|_| $p.jumps(__per));
                    let __turn = $crate::kit::data::Turn::new(__page, "", ::core::option::Option::None, move |__next: $crate::kit::data::Turned| {
                        __now.set(__next.page("", ::core::option::Option::None, __pages));
                        if let ::core::option::Option::Some(__top) = &__jump {
                            page::scroll_into_view(__top, page::Scroll::Instant);
                        }
                    });
                    div![class: $crate::kit::data::FOOT,
                        span![class: $crate::kit::cx(&[$crate::kit::data::FOOT_TEXT, $crate::kit::MUTED]), aria-live: "polite", ::std::format!("Items {} to {} of {}", __from + 1, (__from + __per).min(__total), __total)],
                        $crate::pager!(bind: __turn.clone(), pages: __pages, color: $p.look.color_or($crate::Color::Primary), size: $p.look.size, label: "List pages"),
                    ]
                });
                let __sample = __foot.is_none().then(|| span![hidden: true, aria-hidden: "true", span![class: $p.pager_classes()]]);
                div![class: "grid w-full min-w-0 gap-3", __root, __foot, __sample]
            }
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_drawn {
    ($p:ident $paged:ident [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &$crate::kit::list::Calls, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = calls.clone();
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __mine.run(&__act))) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        if let ::core::option::Option::Some((__size, __name, __now)) = $paged {
            let __sheet = $crate::kit::data::Sheet::new($p.count(), ::core::option::Option::Some(__size), __now.get());
            $p.window(__sheet.from, __sheet.to);
            if __sheet.page != __sheet.pages {
                $p.kids.clear();
            }
            let __id = $p.look.id.get_or_insert_with(|| ::std::format!("{__name}-list")).clone();
            let mut __foot = $crate::kit::list::RowSlots::default();
            if let ::core::option::Option::Some(__pages) = $crate::__foot!($p __sheet __now, "mt-3", __id, "Items", "List pages") {
                __foot.hold("", __pages);
            }
            if let ::core::option::Option::Some(__sample) = $crate::__foot_sample!($p __sheet) {
                __foot.hold("", __sample);
            }
            $p.foot = ::core::option::Option::Some(__foot);
        }
        let __calls = $p.bells();
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($crate::kit::list::light($p), &__calls, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __listing_rich {
    ([] $p:ident [$($a:tt)*]) => {{
        let __past = keep($crate::kit::list::Past::default());
        let __beat: State<u32> = state(0u32);
        let _ = __beat.get();
        __past.set($p.settle(__past.get()));
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::list::Kit, $crate::kit::Listing<Node>, $p, move || $crate::kit::list::ListRows(__past.get().now.to_vec()), move |__new| {
            let mut __told = __past.get();
            __told.now = ::std::rc::Rc::new(__new.0);
            __past.set(__told);
            __beat.set(__beat.get().wrapping_add(1));
        }, __attrs, __chip_ask)
    }};
    ([$b:expr] $p:ident [$($a:tt)*]) => {{
        let __bound = $b;
        $crate::__listing_flow!($p);
        let __shown = move || $crate::kit::list::ListRows($crate::kit::list::named($crate::__listing_given!(__bound.get()).0));
        $p.items = ::core::option::Option::Some(__shown());
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::list::Kit, $crate::kit::Listing<Node>, $p, __shown, move |__new| __bound.set($crate::kit::list::FromRows::from_rows(__new.0)), __attrs, __chip_ask)
    }};
}
