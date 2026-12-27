use std::rc::Rc;

use super::{Act, Kid, Part};
use crate::kit::entry::Tell;
use crate::kit::field::waits;
use crate::kit::many::Listed;
use crate::kit::picker::Date;
use crate::kit::sect::Run;
use crate::kit::{cx, FOCUS_RING, MUTED};
use crate::{Color, Num, Nums, Radius, Rows, Strs, Variant, Visual};

mod cell;
pub mod column;
mod head;
pub mod live;
mod panel;
pub mod sums;
mod view;

use column::Align;
pub use column::{column, tableview, Cols, Jobs, TableColumn, TableView, Views};
pub use live::{Asks, Deed, Done, Kit, Mood, Pulse};
pub use view::light;

pub type Shown<N> = Rc<dyn Fn(usize) -> N>;
pub type Drawn<N> = Rc<dyn Fn(usize, &str) -> Option<N>>;
pub type Edited = Rc<dyn Fn(String, String, String)>;
pub type Worked = Rc<dyn Fn(String, Vec<String>)>;
pub type Ordered = Rc<dyn Fn(String, bool)>;
pub type Paged = Rc<dyn Fn(usize)>;

pub fn shown<N>(show: impl Fn(usize) -> N + 'static) -> Shown<N> {
    Rc::new(show)
}

pub fn drawn<N>(draw: impl Fn(usize, &str) -> Option<N> + 'static) -> Drawn<N> {
    Rc::new(draw)
}

pub fn edited(tell: impl Fn(String, String, String) + 'static) -> Edited {
    Rc::new(tell)
}

pub fn worked(tell: impl Fn(String, Vec<String>) + 'static) -> Worked {
    Rc::new(tell)
}

pub fn ordered(tell: impl Fn(String, bool) + 'static) -> Ordered {
    Rc::new(tell)
}

pub fn paged(tell: impl Fn(usize) + 'static) -> Paged {
    Rc::new(tell)
}

#[derive(Clone)]
pub struct Taken {
    pub get: Rc<dyn Fn() -> Vec<String>>,
    pub set: Rc<dyn Fn(Vec<String>)>,
}

pub fn taken(get: impl Fn() -> Vec<String> + 'static, set: impl Fn(Vec<String>) + 'static) -> Taken {
    Taken { get: Rc::new(get), set: Rc::new(set) }
}

props! {
    DataTable [
        "striped", "hover", "compact", "sticky", "sortable", "search", "loading",
        "filters", "pick", "single", "editable", "columns", "resize", "movable", "reorder", "removable", "export", "stack", "cards", "rank", "live", "more", "fold",
        "terminal", "ledger", "neon", "aurora", "crystal", "paper",
        "haptic", "sound",
    ] {
        loading: bool,
        cols: Cols,
        rows: Rows,
        caption: String,
        empty: String,
        placeholder: String,
        label: String,
        page_size: Num,
        head_class: String,
        row_class: String,
        cell_class: String,
        box_class: String,
        title: String,
        text: String,
        icon: Visual,
        level: Num,
        key: String,
        sort: String,
        group: String,
        under: String,
        tint: String,
        href: String,
        today: String,
        total: Num,
        page: Num,
        sizes: Nums,
        long: Num,
        error: String,
        empty_text: String,
        empty_icon: Visual,
        menu: Jobs,
        actions: Jobs,
        views: Views,
        add: String,
        file: String,
        remember: String,
        name: String,
        value: Strs,
        picked: Taken,
        tools: N,
        footer: N,
        detail: Shown<N>,
        cell: Drawn<N>,
        change: Listed,
        onedit: Edited,
        onremove: Listed,
        onaction: Worked,
        onorder: Listed,
        onsort: Ordered,
        onpage: Paged,
        onsearch: Tell,
        onfilter: Tell,
        onrow: Tell,
        onadd: Run,
        retry: Run,
        awake: bool,
        calm: bool,
    }
}

pub const SKINS: [&str; 6] = ["terminal", "ledger", "neon", "aurora", "crystal", "paper"];
const PAD: [&str; 5] = ["px-2.5 py-1.5 text-xs", "px-3 py-2 text-xs sm:text-sm", "px-4 py-3 text-sm", "px-5 py-4 text-sm", "px-6 py-5 text-base"];
const HEAD_PAD: [&str; 5] = ["px-2.5 py-2", "px-3 py-2", "px-4 py-3", "px-5 py-3.5", "px-6 py-4"];
const LOUD: &str = "text-xs font-semibold uppercase tracking-[0.06em]";
const CALM: &str = "text-[0.8125rem] font-medium tracking-[-0.003em]";

pub struct Extras<N> {
    pub kids: Vec<N>,
    pub tools: Option<N>,
    pub footer: Option<N>,
    pub detail: Option<Shown<N>>,
    pub cell: Option<Drawn<N>>,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        DataTable { look: $from.look, kids: Vec::new(), tools: None, footer: None, detail: None, cell: None, $($field: $from.$field,)* }
    };
}

fn act(deed: Deed) -> Act {
    Act::Table(deed)
}

fn icon<N>(class: &str, visual: impl Into<Visual>) -> Part<N> {
    super::sign(&cx(&["ot-tb-i", class]), visual)
}

fn button<N>(class: &str, deed: Deed) -> Part<N> {
    super::button(class, act(deed))
}

fn text<N>(class: &str, words: impl Into<String>) -> Part<N> {
    super::part("span", class).say(words)
}

fn drawing<N>(svg: impl Into<String>) -> Kid<N> {
    Kid::Draw(svg.into())
}

impl<N> DataTable<N> {
    pub fn split(mut self) -> (DataTable<()>, Extras<N>) {
        let extras = Extras { kids: std::mem::take(&mut self.kids), tools: self.tools.take(), footer: self.footer.take(), detail: self.detail.take(), cell: self.cell.take() };
        let p = bare!(self: loading cols rows caption empty placeholder label page_size head_class row_class cell_class box_class title text icon level key sort group under tint href today total page
            sizes long error empty_text empty_icon menu actions views add file remember name value picked change onedit onremove onaction onorder onsort onpage onsearch onfilter onrow onadd retry awake calm);
        (p, extras)
    }

    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn wants_today(&self) -> bool {
        self.today.as_deref().map_or(true, str::is_empty) && self.columns().iter().any(|column| matches!(column.hold, column::Hold::Date | column::Hold::Ago))
    }

    pub fn now(&self) -> Option<Date> {
        self.today.as_deref().and_then(Date::parse)
    }

    pub fn columns(&self) -> &[TableColumn] {
        self.cols.as_ref().map_or(&[], |cols| &cols.0)
    }

    pub fn count(&self) -> usize {
        self.rows.as_ref().map_or(0, Rows::len)
    }

    pub fn pages_later(&self) -> bool {
        self.page_size.is_none() && self.long.is_none() && self.count() > sums::MANY
    }

    pub fn first_picked(&self) -> Vec<String> {
        self.value.as_ref().map(|value| value.0.clone()).unwrap_or_default()
    }

    pub fn fine(&self) -> bool {
        self.columns().iter().any(|column| column.fine)
    }

    fn waits(&self) -> Option<bool> {
        waits(self.loading, &self.look)
    }

    fn size_at(&self) -> usize {
        let at = self.look.size as usize;
        if self.has("compact") {
            at.saturating_sub(1)
        } else {
            at
        }
    }

    fn bordered(&self) -> bool {
        self.look.variant == Some(Variant::Outline)
    }

    fn box_classes(&self) -> String {
        let radius = self.look.radius_or(Radius::Xl).class();
        let frame = match self.look.variant {
            _ if self.has("cards") => "",
            Some(Variant::Ghost | Variant::Link) => "",
            Some(Variant::Glass) => "border border-white/40 bg-white/50 backdrop-blur-md dark:border-white/10 dark:bg-white/5",
            Some(Variant::Dashed) => "border border-dashed border-stone-900/20 bg-white dark:border-white/20 dark:bg-stone-900",
            _ => "border border-stone-900/10 bg-white shadow-[0_1px_2px_rgba(28,25,23,0.04),0_12px_32px_-20px_rgba(28,25,23,0.25)] dark:border-white/10 dark:bg-stone-900 dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.04)]",
        };
        crate::tw(
            &cx(&[
                "relative w-full min-w-0 max-w-full overflow-x-auto overscroll-x-contain text-stone-700 [scrollbar-width:thin] dark:text-stone-300",
                frame,
                radius,
                self.look.tone_or(Color::Primary).focus,
                FOCUS_RING,
                if self.long.is_some() { "overflow-y-auto" } else if self.has("sticky") { "max-h-96 overflow-y-auto" } else { "" },
            ]),
            self.box_class.as_deref(),
        )
    }

    fn head_classes(&self, align: Align) -> String {
        crate::tw(
            &cx(&[
                HEAD_PAD[self.size_at()],
                "group/th whitespace-nowrap border-b border-stone-900/10 bg-stone-50 text-stone-500 dark:border-white/10 dark:bg-stone-900 dark:text-stone-400",
                leaning(align),
                if self.fine() { CALM } else { LOUD },
                if self.has("sticky") || self.long.is_some() { "sticky top-0 z-10 bg-stone-50/95 backdrop-blur-md dark:bg-stone-900/95" } else { "" },
                if self.bordered() { "border-r border-r-stone-900/[0.06] last:border-r-0 dark:border-r-white/[0.06]" } else { "" },
            ]),
            self.head_class.as_deref(),
        )
    }

    fn row_classes(&self, stripes: bool) -> String {
        crate::tw(
            &cx(&[
                "group/row transition-colors",
                if stripes && self.has("striped") { "even:bg-stone-900/[0.025] dark:even:bg-white/[0.025]" } else { "" },
                if self.has("hover") { "hover:bg-stone-900/[0.04] dark:hover:bg-white/[0.04]" } else { "" },
            ]),
            self.row_class.as_deref(),
        )
    }

    fn cell_classes(&self, first: bool, align: Align) -> String {
        crate::tw(
            &cx(&[
                PAD[self.size_at()],
                "border-t border-stone-900/[0.06] align-middle group-first/row:border-t-0 dark:border-white/[0.06]",
                leaning(align),
                if first { "font-medium text-stone-900 dark:text-white" } else { "text-stone-600 dark:text-stone-300" },
                if self.bordered() { "border-r border-r-stone-900/[0.06] last:border-r-0 dark:border-r-white/[0.06]" } else { "" },
            ]),
            self.cell_class.as_deref(),
        )
    }

    fn empty_class(&self) -> String {
        cx(&["px-4 py-12 text-center text-sm", MUTED])
    }

    fn region_label(&self) -> String {
        let titles = || self.columns().iter().map(|column| column.title.as_str()).collect::<Vec<_>>().join(", ");
        self.label.clone().or_else(|| self.title.clone()).or_else(|| self.caption.clone()).unwrap_or_else(titles)
    }
}

fn leaning(align: Align) -> &'static str {
    match align {
        Align::Start => "text-left",
        Align::Center => "text-center",
        Align::End => "text-right",
    }
}

#[macro_export]
macro_rules! datatable {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => {{
        $p.kids.retain(|__kid| !::core::matches!(__kid, Node::Fragment(__all) if __all.is_empty()));
        $crate::__weigh_table!([$($o)*] [$($b)*] $p $a)
    }};
    ($($t:tt)*) => { $crate::__go!(@start datatable DataTable; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_table {
    ([] [] $p:ident [$($a:tt)*]) => {{
        if $p.wants_today() {
            $crate::__today!($p);
        }
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__avatar_node!($crate::kit::table::light($p), &__own, |__none: ()| ::otttter::EventHandler::new(|_: ::otttter::Event| ()), &())
    }};
    ([] [=] $p:ident $a:tt) => {{
        $p.calm = ::core::option::Option::Some(true);
        $crate::__table_rich!([] $p $a)
    }};
    ([] $b:tt $p:ident $a:tt) => { $crate::__table_rich!($b $p $a) };
    ([rows $($o:tt)*] [] $($n:tt)*) => { $crate::__weigh_table!([$($o)*] [=] $($n)*) };
    ([(sortable) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(filters) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(pick) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(single) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(editable) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(columns) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(resize) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(movable) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(reorder) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(removable) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(export) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(more) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(fold) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([(live) $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([page_size $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([total $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([long $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([menu $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([actions $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([views $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([detail $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([picked $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([onedit $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([onrow $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([onadd $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([retry $($o:tt)*] $($n:tt)*) => { $crate::__table_rich!($($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_table!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __table_rich {
    ([=] $p:ident $a:tt) => { $crate::__table_rich!([] $p $a) };
    ([] $p:ident $a:tt) => {{
        let __query = state(::std::string::String::new());
        $crate::__table_rich!([__query] $p $a)
    }};
    ([$b:expr] $p:ident [$($a:tt)*]) => {{
        $p.awake = ::core::option::Option::Some($crate::__awake!($p.pages_later()));
        if $p.wants_today() {
            $crate::__today!($p);
        }
        let __query = $b;
        let __first = $p.first_picked();
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__table_run!($p, move || ::std::string::ToString::to_string(&__query.get()), move |__new: ::std::string::String| __query.set(__new), __first, __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __table_run {
    ($p:expr, $read:expr, $write:expr, $first:expr, $own:expr) => {{
        struct __Run {
            kit: $crate::kit::table::Kit,
            mood: State<$crate::kit::table::Mood>,
            read: ::std::boxed::Box<dyn ::core::ops::Fn() -> ::std::string::String>,
            write: ::std::boxed::Box<dyn ::core::ops::Fn(::std::string::String)>,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::table::Deed, press: &$crate::kit::tick::Press) {
            let (__before, __query) = (run.mood.get(), (run.read)());
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, &__query, deed, press);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__new) = __done.query.filter(|__new| *__new != __query) {
                (run.write)(__new);
            }
            if let ::core::option::Option::Some(__tone) = __done.tone {
                if run.kit.p.has("haptic") {
                    vibrate::pulse(12);
                }
                if run.kit.p.has("sound") {
                    audio::play(&audio::Tone { frequency: __tone, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
                }
            }
            for __call in __done.calls {
                __call();
            }
            match __done.asks {
                ::core::option::Option::Some($crate::kit::table::Asks::Copy(__text)) => clipboard::write(&__text),
                ::core::option::Option::Some($crate::kit::table::Asks::Save(__file, __text)) => download::file(&__file, &__text),
                ::core::option::Option::None => {}
            }
            if let ::core::option::Option::Some(__top) = __done.jump {
                page::scroll_into_view(&__top, page::Scroll::Instant);
            }
            if let ::core::option::Option::Some(__focus) = __done.focus {
                timer::after(0, move || page::focus(&__focus));
            }
            for (__wait, __next) in __done.later {
                let __later = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || __go(&__later, &__next, &::core::default::Default::default()));
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &[::otttter::Attr]) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let $crate::kit::tick::Act::Table(__deed) = __act else { continue };
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    __go(&__mine, &__deed, &$crate::kit::tick::Press { key: __e.key, value: __e.value, data: __e.data, checked: __e.checked, shift: __e.shift, alt: __e.alt, command: __e.ctrl || __e.meta, button: __e.button, buttons: __e.buttons, page: (__e.page_x, __e.page_y), offset: (__e.offset_x, __e.offset_y), delta: __e.scroll_top, scroll: __e.scroll_top, tap: ::core::option::Option::None });
                })) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, own.to_vec());
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(p: $crate::kit::DataTable<Node>, read: ::std::boxed::Box<dyn ::core::ops::Fn() -> ::std::string::String>, write: ::std::boxed::Box<dyn ::core::ops::Fn(::std::string::String)>, first: ::std::vec::Vec<::std::string::String>, own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood: State<$crate::kit::table::Mood> = state($crate::kit::table::Mood { picked: first, ..::core::default::Default::default() });
            let __pulse: ::otttter::Keep<$crate::kit::table::Pulse> = keep(::core::default::Default::default());
            let __told = keep(false);
            let (__kit, __extras) = $crate::kit::table::Kit::new(p, &__uid);
            let (__now, __query) = (__mood.get(), read());
            let mut __beat = __pulse.get();
            let __part = __kit.draw(&__now, &__query, &mut __beat, __extras);
            __pulse.set(__beat);
            let (__name, __saved) = (__kit.p.remember.clone(), __kit.save(&__now));
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, read, write });
            let __mine = ::std::rc::Rc::clone(&__run);
            effect((__name.clone(), __saved.clone()), move || {
                let ::core::option::Option::Some(__name) = __name else { return };
                if __told.get() {
                    return storage::local::set(&__name, &__saved);
                }
                __told.set(true);
                if let ::core::option::Option::Some(__text) = storage::local::get(&__name) {
                    let __before = __mine.mood.get();
                    let mut __next = __before.clone();
                    __mine.kit.load(&mut __next, &__text);
                    if __next != __before {
                        __mine.mood.set(__next);
                    }
                }
            });
            __node(__part, &__run, &own)
        }
        __draw($p, ::std::boxed::Box::new($read), ::std::boxed::Box::new($write), $first, $own)
    }};
}
