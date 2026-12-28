use std::rc::Rc;

use super::Part;
use crate::kit::entry::Tell;
use crate::kit::facts::{FactNotes, FactSlots};
use crate::kit::list::RowActs;
use crate::kit::many::Listed;
use crate::kit::sect::Run;
use crate::kit::cx;
use crate::{Maybe, Num, Strs};

mod draw;
mod face;
pub mod flow;
pub mod item;
pub mod live;
mod menu;
mod pane;
mod view;

pub use item::{taskcard, tasklane, Deck, KanbanCard, KanbanCards, KanbanLane, KanbanLanes, KanbanMove, KanbanNews, KanbanStore};
pub use live::{Asks, Cache, Deed, Done, Kit, Mood, Poke};

pub type Moved = Rc<dyn Fn(KanbanMove)>;
pub type Carded = Rc<dyn Fn(KanbanCard)>;
pub type Laned = Rc<dyn Fn(KanbanNews)>;
pub type Worked = Rc<dyn Fn(String, Vec<String>)>;
pub type Judge = Rc<dyn Fn(&KanbanMove) -> Option<String>>;
pub type Inside<N> = Rc<dyn Fn(KanbanCard) -> N>;

pub fn mover(tell: impl Fn(KanbanMove) + 'static) -> Moved {
    Rc::new(tell)
}

pub fn carder(tell: impl Fn(KanbanCard) + 'static) -> Carded {
    Rc::new(tell)
}

pub fn laner(tell: impl Fn(KanbanNews) + 'static) -> Laned {
    Rc::new(tell)
}

pub fn worker(tell: impl Fn(String, Vec<String>) + 'static) -> Worked {
    Rc::new(tell)
}

pub fn judge<R: Maybe>(check: impl Fn(&KanbanMove) -> R + 'static) -> Judge {
    Rc::new(move |step| check(step).maybe())
}

pub fn inside<N>(show: impl Fn(KanbanCard) -> N + 'static) -> Inside<N> {
    Rc::new(show)
}

pub type Written = Rc<dyn Fn(&Deck, &[KanbanLane])>;
pub type Echoed = Rc<dyn Fn(&Deck, &[KanbanLane]) -> KanbanCards>;

#[derive(Clone)]
pub struct Both {
    pub get: Rc<dyn Fn() -> KanbanCards>,
    pub set: Written,
    pub echo: Echoed,
}

pub fn both<S: KanbanStore>(get: impl Fn() -> S + 'static, set: impl Fn(S) + 'static) -> Both {
    Both {
        get: Rc::new(move || get().read()),
        set: Rc::new(move |deck, lanes| set(S::write(deck, lanes))),
        echo: Rc::new(|deck, lanes| S::write(deck, lanes).read()),
    }
}

props! {
    Lane [] {
        title: String,
        count: Num,
        footer: N,
        head_class: String,
        list_class: String,
    }
}

impl<N> Lane<N> {
    pub fn class(&self) -> String {
        self.look.finish("flex w-[min(18rem,calc(100vw-4rem))] min-w-0 shrink-0 snap-start flex-col rounded-2xl border border-stone-900/10 bg-stone-100/80 p-2 transition-colors lg:w-auto lg:min-w-[15rem] lg:flex-1 dark:border-white/10 dark:bg-white/[0.03]")
    }
    pub fn dot_classes(&self) -> String {
        cx(&["size-2 shrink-0 rounded-full", self.look.color.map_or("bg-stone-400", |c| c.tone().fill)])
    }
    pub fn head_classes(&self) -> String {
        crate::tw("flex items-center gap-2 px-2 pb-2.5 pt-1.5", self.head_class.as_deref())
    }
    pub fn list_classes(&self) -> String {
        crate::tw("flex min-h-16 flex-1 flex-col gap-2", self.list_class.as_deref())
    }
}

#[macro_export]
macro_rules! lane {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __kids = ::std::mem::take(&mut $p.kids);
        let __count = $p.count.map_or(__kids.len() as f64, |__n| __n.get());
        let __title = $p.title.take().unwrap_or_default();
        section![class: $p.class(), id: $p.look.id.take(), aria-label: ::core::clone::Clone::clone(&__title), $($a)*
            div![class: $p.head_classes(),
                span![class: $p.dot_classes(), aria-hidden: "true"],
                (!__title.is_empty()).then(|| h3![class: "min-w-0 flex-1 truncate text-sm font-semibold text-stone-950 dark:text-white", __title]),
                span![class: "ml-auto rounded-full bg-stone-900/[0.06] px-2 py-px text-xs font-semibold tabular-nums text-stone-600 dark:bg-white/10 dark:text-stone-300", $crate::kit::number(__count)],
            ],
            div![class: $p.list_classes(), __kids],
            $p.footer.take().map(|__f| div![class: "mt-2", __f]),
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start lane Lane; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start lane Lane; $($t)*) };
}

props! {
    Kanban [
        "pro", "readonly", "loading",
        "search", "filter", "people", "group", "sort", "views", "add", "edit", "remove", "archive", "many", "undo", "menu", "help", "reorder", "open",
        "numbers", "bar", "map", "party", "points", "fade", "haptic", "sound", "quiet",
        "dense", "lines", "heads", "stripe", "wide", "narrow", "tall",
        "glass", "neon", "aurora", "clay", "holo", "terminal", "sketch", "paper",
    ] {
        lanes: KanbanLanes,
        cards: KanbanCards,
        data: Both,
        title: String,
        text: String,
        empty: String,
        label: String,
        page_size: Num,
        lane_class: String,
        card_class: String,
        width: Num,
        height: Num,
        today: String,
        layout: String,
        skin: String,
        group: String,
        groups: Strs,
        sort: String,
        find: String,
        only: FactNotes,
        labels: FactNotes,
        team: Strs,
        actions: RowActs,
        saving: Strs,
        failed: Strs,
        remember: String,
        loading: bool,
        readonly: bool,
        error: String,
        check: Judge,
        put: FactSlots<N>,
        tools: N,
        footer: N,
        detail: Inside<N>,
        onmove: Moved,
        onadd: Carded,
        onedit: Carded,
        ondelete: Listed,
        onarchive: Listed,
        onopen: Tell,
        onchoose: Listed,
        onlane: Laned,
        onaction: Worked,
        onretry: Run,
    }
}

pub(super) const SKINS: [&str; 8] = ["glass", "neon", "aurora", "clay", "holo", "terminal", "sketch", "paper"];

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Kanban { look: $from.look, kids: Vec::new(), put: None, tools: None, footer: None, detail: None, $($field: $from.$field,)* }
    };
}

pub struct Extra<N> {
    pub kids: Vec<N>,
    pub puts: Vec<(String, N)>,
    pub tools: Option<N>,
    pub footer: Option<N>,
    pub detail: Option<Inside<N>>,
}

impl<N> Extra<N> {
    pub fn is_empty(&self) -> bool {
        self.kids.is_empty() && self.puts.is_empty() && self.tools.is_none() && self.footer.is_none() && self.detail.is_none()
    }
}

macro_rules! faces {
    ($from:ident: $($field:ident)*; $($on:ident)*) => {
        format!("{:?}", (($(&$from.$field,)*), [$($from.$on.is_some(),)*]))
    };
}

impl Kanban<()> {
    pub(super) fn face(&self) -> String {
        let words = faces!(self: look title text empty label page_size lane_class card_class width height; onmove onadd onedit ondelete onarchive onopen onchoose onlane onaction onretry check);
        let state = faces!(self: today layout skin group groups sort find only labels team actions; data);
        words + &state + &faces!(self: saving failed loading readonly error; data)
    }
}

impl<N> Kanban<N> {
    pub(super) fn split(mut self) -> (Kanban<()>, Extra<N>) {
        let extra = Extra {
            kids: std::mem::take(&mut self.kids),
            puts: self.put.take().unwrap_or_default().0,
            tools: self.tools.take(),
            footer: self.footer.take(),
            detail: self.detail.take(),
        };
        let bare = bare!(self: lanes cards data title text empty label page_size lane_class card_class width height today layout skin group groups sort find only labels team actions
            saving failed remember loading readonly error check onmove onadd onedit ondelete onarchive onopen onchoose onlane onaction onretry);
        (bare, extra)
    }
}

pub fn kanban_focus(pressed: &'static str, at: (usize, usize), lanes: usize, cards: usize) -> &'static str {
    match pressed {
        "up" if at.1 == 0 => "down",
        "down" if at.1 + 1 >= cards => "up",
        "left" if at.0 == 0 => "right",
        "right" if at.0 + 1 >= lanes => "left",
        other => other,
    }
}

pub type Seal<'a, N> = &'a dyn Fn(String, String, Vec<Rc<KanbanCard>>, &dyn Fn() -> Part<N>) -> Option<N>;

#[doc(hidden)]
#[macro_export]
macro_rules! __kanban_given {
    ($v:expr) => {{
        use $crate::kit::kanban::item::{AsCards as _, AsLazy as _, AsRows as _};
        (&&$crate::kit::kanban::item::Given::new($v)).cards()
    }};
}

#[macro_export]
macro_rules! kanban {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        let __board = $b;
        $p.data = ::core::option::Option::Some($crate::kit::kanban::both(move || __board.get(), move |__new| __board.set(__new)));
        $crate::__kanban!($p $a)
    }};
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__kanban!($p $a) };
    ($($t:tt)*) => { $crate::__go!(@start kanban Kanban; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __kanban {
    ($p:ident [$($a:tt)*]) => {{
        struct __Run {
            kit: $crate::kit::kanban::Kit,
            mood: State<$crate::kit::kanban::Mood>,
            seen: $crate::kit::kanban::Mood,
            made: ::core::option::Option<::std::rc::Rc<Node>>,
            quiet: u8,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        type __Shelf = ::std::rc::Rc<::std::cell::RefCell<::std::collections::HashMap<::std::string::String, (::std::string::String, ::std::vec::Vec<::std::rc::Rc<$crate::KanbanCard>>, ::std::rc::Rc<Node>)>>>;
        fn __poke() -> $crate::kit::kanban::Poke {
            let (__view, __roll) = (window::size(), window::scroll());
            $crate::kit::kanban::Poke { view: (__view.width, __view.height), roll: (__roll.x, __roll.y), ..::core::default::Default::default() }
        }
        fn __still(id: &str) {
            let __now = window::scroll();
            page::scroll_into_view(id, page::Scroll::Instant);
            page::scroll_to(__now.x, __now.y, page::Scroll::Instant);
        }
        fn __go(hub: &__Hub, deed: &$crate::kit::kanban::Deed, poke: &$crate::kit::kanban::Poke) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__tone) = __done.tone {
                if run.kit.p.look.has("haptic") {
                    vibrate::pulse(12);
                }
                if run.kit.p.look.has("sound") {
                    audio::play(&audio::Tone { frequency: __tone, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
                }
            }
            for __call in __done.calls {
                __call();
            }
            for __ask in __done.asks {
                match __ask {
                    $crate::kit::kanban::Asks::Copy(__text, __said) => {
                        let __hub = ::core::clone::Clone::clone(hub);
                        clipboard::write_then(&__text, move |__end| __go(&__hub, &$crate::kit::kanban::Deed::Copied(__end.is_ok(), __said), &__poke()));
                    }
                    $crate::kit::kanban::Asks::Focus(__id) => {
                        timer::after(0, move || page::focus(&__id));
                    }
                    $crate::kit::kanban::Asks::Select(__id) => {
                        timer::after(0, move || page::select(&__id));
                    }
                    $crate::kit::kanban::Asks::See(__id, __back) => {
                        timer::after(0, move || {
                            page::focus(&__id);
                            page::focus(&__back);
                        });
                    }
                    $crate::kit::kanban::Asks::Still(__id) => {
                        timer::after(0, move || __still(&__id));
                    }
                    $crate::kit::kanban::Asks::Roll(__by) => {
                        let __now = window::scroll();
                        page::scroll_to(__now.x, __now.y + __by, page::Scroll::Instant);
                    }
                }
            }
            for (__wait, __next) in __done.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, &__poke()));
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, hub: &__Hub, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let $crate::kit::tick::Act::Kanban(__deed) = __act else { continue };
                let __hub = ::core::clone::Clone::clone(hub);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    __go(&__hub, &__deed, &$crate::kit::kanban::Poke {
                        key: __e.key, value: __e.value, shift: __e.shift, alt: __e.alt, command: __e.ctrl || __e.meta, button: __e.button, buttons: __e.buttons,
                        at: (__e.x, __e.y), inner: (__e.offset_x, __e.offset_y), scroll: (__e.scroll_left, __e.scroll_top), finger: __e.pointer_type == "touch" || __e.pointer_type == "pen", ..__poke()
                    });
                })) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, hub, own),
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
        fn __draw(p: $crate::kit::Kanban<Node>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood: State<$crate::kit::kanban::Mood> = state($crate::kit::kanban::Mood::default());
            let __cache: ::otttter::Keep<$crate::kit::kanban::Cache> = keep(::core::default::Default::default());
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __shelf: __Shelf = ::otttter::keep::<__Shelf>(::core::default::Default::default()).get();
            let __told = keep(false);
            let (__kit, __extra) = $crate::kit::kanban::Kit::new(p, &__uid, __cache.get());
            let __now = __mood.get();
            let __seal = |__key: ::std::string::String, __face: ::std::string::String, __cards: ::std::vec::Vec<::std::rc::Rc<$crate::KanbanCard>>, __build: &dyn Fn() -> $crate::kit::tick::Part<Node>| -> ::core::option::Option<Node> {
                let __known = __shelf.borrow().get(&__key).filter(|(__old, __had, _)| *__old == __face && __had.len() == __cards.len() && __had.iter().zip(&__cards).all(|(__a, __b)| ::std::rc::Rc::ptr_eq(__a, __b))).map(|(.., __node)| ::std::rc::Rc::clone(__node));
                let __node = __known.unwrap_or_else(|| {
                    let __made = ::std::rc::Rc::new(__node(__build(), &__hub, &mut ::std::vec::Vec::new()));
                    __shelf.borrow_mut().insert(__key, (__face, __cards, ::std::rc::Rc::clone(&__made)));
                    __made
                });
                ::core::option::Option::Some(Node::Kept(__node))
            };
            let __plain = __now.live && own.is_empty() && __extra.is_empty();
            let __known = __hub.borrow().clone().filter(|__run| __plain && __run.seen == __now && __run.kit.same(&__kit));
            let __quiet = __known.as_ref().map_or(0, |__run| __run.quiet + 1).min(2);
            let __made = match __known.and_then(|__run| __run.made.clone()) {
                ::core::option::Option::Some(__made) => __made,
                ::core::option::Option::None => ::std::rc::Rc::new(__node(__kit.draw(&__now, __extra, &__seal), &__hub, &mut own)),
            };
            let (__name, __saved, __late, __lost) = (__kit.p.remember.clone(), __kit.save(&__now), __kit.late(&__now), __kit.lost(&__now));
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, made: (__quiet > 1).then(|| ::std::rc::Rc::clone(&__made)), quiet: __quiet, seen: __now }));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect((__name.clone(), __saved.clone(), __late, __lost), move || {
                if !__told.get() {
                    __told.set(true);
                    let __text = __name.as_deref().and_then(storage::local::get);
                    __go(&__mine, &$crate::kit::kanban::Deed::Wake(__text), &__poke());
                    return;
                }
                if __late {
                    __go(&__mine, &$crate::kit::kanban::Deed::Outside, &__poke());
                }
                if __lost {
                    __go(&__mine, &$crate::kit::kanban::Deed::Lost, &__poke());
                }
                if let ::core::option::Option::Some(__name) = __name {
                    storage::local::set(&__name, &__saved);
                }
            });
            ::std::rc::Rc::try_unwrap(__made).unwrap_or_else(Node::Kept)
        }
        $crate::__today!($p);
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __draw($p, __own)
    }};
}
