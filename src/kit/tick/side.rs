use std::rc::Rc;

use super::Part;
use crate::kit::cx;
use crate::kit::entry::{Flag, Tell};
use crate::kit::nav::accent;
use crate::kit::sect::Bell;
use crate::{Num, Strs, Variant, Visual};

mod draw;
pub mod item;
pub mod live;
pub mod plan;
pub mod words;

pub use draw::Seats;
pub use item::{sidegroup, sideitem, sideline, SideAct, SideItem, SideKind, SideRows};
pub use live::{Deed, Mood, Out, Poke};
pub use plan::Kit;

pub type Acted = Rc<dyn Fn(String, String)>;
pub type Listed = Bell<Vec<String>>;

pub fn acted(tell: impl Fn(String, String) + 'static) -> Acted {
    Rc::new(tell)
}

const SKINS: [&str; 5] = ["aurora", "neon", "clay", "paper", "terminal"];
const PAINT: &str = "[--sb-s:#fff] [--sb-ink:#1c1917] [--sb-rim:rgb(28_25_23/0.08)] [--sb-lit:rgb(255_255_255/0.8)] [--sb-far:rgb(28_25_23/0.2)] [--sb-mix:#1c1917] [--sb-page:#f5f5f4] dark:[--sb-s:#1c1917] dark:[--sb-ink:#fafaf9] dark:[--sb-rim:rgb(255_255_255/0.1)] dark:[--sb-lit:rgb(255_255_255/0.06)] dark:[--sb-far:rgb(0_0_0/0.7)] dark:[--sb-mix:#fff] dark:[--sb-page:#0c0a09]";
const OWN_ACCENT: &str = "[--o-a:currentColor] [--o-a-ink:currentColor] [--o-a-soft:color-mix(in_oklab,currentColor_14%,transparent)]";

props! {
    Sidebar [
        "edge", "sticky", "tall", "collapse", "mini", "rail", "peek", "resize", "search", "pins", "floating", "inset", "right", "drawer", "sheet", "dual", "loading",
        "aurora", "neon", "clay", "paper", "terminal",
    ] {
        title: String,
        label: String,
        list_class: String,
        menu_class: String,
        item_class: String,
        items: SideRows,
        last: SideRows,
        brand: String,
        brand_text: String,
        logo: Visual,
        home: String,
        spaces: SideRows,
        space: String,
        head: N,
        foot: N,
        user: String,
        user_text: String,
        user_photo: String,
        user_href: String,
        user_menu: SideRows,
        current: String,
        width: Num,
        min: Num,
        max: Num,
        recent: Num,
        pinned: Strs,
        placeholder: String,
        empty: String,
        hotkey: String,
        find_key: String,
        remember: String,
        lang: String,
        loading: bool,
        onpick: Tell,
        onaction: Acted,
        onspace: Tell,
        oncollapse: Flag,
        onresize: Bell<f64>,
        onpins: Listed,
    }
}

impl<N> Sidebar<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        self.look.finish(&cx(&[
            "ot-sb min-w-0 md:shrink-0",
            if self.sized() { "" } else { "md:w-64" },
            if look.has("tall") {
                "md:sticky md:top-0 md:h-dvh"
            } else if look.has("sticky") {
                "md:sticky md:top-20 md:max-h-[calc(100dvh-6rem)]"
            } else {
                ""
            },
            PAINT,
            if self.themed() && look.color.is_none() { OWN_ACCENT } else { accent(look.color) },
        ]))
    }

    pub fn themed(&self) -> bool {
        let own = self.look.class.as_deref().is_some_and(|class| class.split_whitespace().any(|word| word.rsplit(':').next().is_some_and(|last| last.starts_with("bg-") || last.starts_with("!bg-"))));
        own || self.filled()
    }

    fn filled(&self) -> bool {
        matches!(self.look.variant, Some(Variant::Solid | Variant::Gradient)) || self.look.has("neon") || self.look.has("terminal")
    }

    pub fn folds(&self) -> bool {
        self.look.has("collapse") || self.look.has("mini")
    }

    pub fn sized(&self) -> bool {
        self.folds() || self.width.is_some() || ["rail", "resize", "dual"].iter().any(|word| self.look.has(word))
    }

    pub fn shrinks(&self) -> bool {
        self.folds() || self.look.has("rail")
    }

    pub fn list_classes(&self) -> String {
        let edge = "border-l border-stone-900/10 dark:border-white/10 [&_a]:-ml-px [&_a]:rounded-l-none [&_a]:border-l-2 [&_a]:border-transparent [&_a[aria-current]]:border-[color:var(--o-a)] [&_a[aria-current]]:bg-transparent";
        let size = self.look.pick(["[&_a]:px-2 [&_a]:py-1 [&_a]:text-xs", "[&_a]:px-2.5 [&_a]:py-1.5", "", "[&_a]:py-2.5 [&_a]:text-base", "[&_a]:px-4 [&_a]:py-3 [&_a]:text-lg"]);
        let own = "[&_a[aria-current]_[data-badge]]:bg-current/20 [&_a[aria-current]_[data-badge]]:text-inherit [&_a]:text-inherit [&_a]:opacity-75 [&_a:hover]:bg-current/10 [&_a:hover]:text-inherit [&_a:hover]:opacity-100 [&_a[aria-current]]:opacity-100 [&_[role=group]>p]:text-inherit [&_[role=group]>p]:opacity-60 [&_summary]:text-inherit [&_summary:hover]:bg-current/10 [&_summary_svg]:text-inherit";
        crate::tw(&cx(&["ot-sb-kin grid gap-0.5", if self.look.has("edge") { edge } else { "" }, size, if self.themed() { own } else { "" }]), self.list_class.as_deref())
    }

    pub fn menu_classes(&self) -> String {
        let paint = if self.themed() {
            "border-current/15 bg-current/5 text-inherit hover:bg-current/10"
        } else {
            "border-stone-900/10 bg-white text-stone-800 shadow-xs hover:bg-stone-50 dark:border-white/10 dark:bg-white/[0.04] dark:text-stone-100 dark:hover:bg-white/[0.07]"
        };
        crate::tw(
            &cx(&["flex min-h-11 cursor-pointer list-none items-center gap-2.5 rounded-xl border px-3.5 text-sm font-semibold transition [&::-webkit-details-marker]:hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]", paint]),
            self.menu_class.as_deref(),
        )
    }

    pub fn row_class(&self) -> String {
        crate::tw("ot-sb-row", self.item_class.as_deref())
    }

    pub fn paint(&self) -> Option<&'static str> {
        match self.look.variant {
            None | Some(Variant::Ghost | Variant::Link) => None,
            Some(Variant::Shadow | Variant::Glow) => Some("raised"),
            Some(Variant::Dashed) => Some("outline"),
            Some(variant) => Some(variant.name()),
        }
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.look.has(name))
    }

    pub fn waits(&self) -> bool {
        self.loading.unwrap_or_else(|| self.look.has("loading"))
    }
}

pub fn light<N>(p: Sidebar<N>, uid: &str) -> Part<N> {
    let mini = p.look.has("mini");
    let (kit, seats) = Kit::new(p, uid, false);
    kit.draw(&Mood::default(), mini, seats)
}

props! {
    Navgroup ["collapsible", "closed"] {
        title: String,
        icon: Visual,
        title_class: String,
        badge: String,
        action: N,
        limit: Num,
        more: String,
        less: String,
        lang: String,
    }
}

impl<N> Navgroup<N> {
    pub fn class(&self) -> String {
        let own = if self.look.color.is_some() { accent(self.look.color) } else { "" };
        self.look.finish(&cx(&["grid min-w-0 gap-0.5 [&:not(:first-child)]:mt-5", own]))
    }

    pub fn title_classes(&self) -> String {
        crate::tw("px-3 pb-1 text-[0.6875rem] font-semibold uppercase tracking-[0.16em] text-stone-500 dark:text-stone-400", self.title_class.as_deref())
    }

    pub fn summary_classes(&self) -> String {
        crate::tw(
            "flex min-h-9 cursor-pointer list-none items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-semibold text-stone-800 transition hover:bg-stone-900/[0.05] dark:text-stone-200 dark:hover:bg-white/[0.06] [&::-webkit-details-marker]:hidden [&_svg]:size-[1.125rem] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]",
            self.title_class.as_deref(),
        )
    }

    pub fn rest(&mut self) -> Option<(Vec<N>, String, String)> {
        let most = self.limit.take()?.get().max(1.0) as usize;
        if self.kids.len() <= most {
            return None;
        }
        let rest = self.kids.split_off(most);
        let say = |which| words::word(self.lang.as_deref(), which).to_string();
        let more = self.more.take().unwrap_or_else(|| say(words::SideWord::More)).replace("{n}", &rest.len().to_string());
        let less = self.less.take().unwrap_or_else(|| say(words::SideWord::Less));
        Some((rest, more, less))
    }
}

pub const GROUP_BADGE: &str = "inline-flex min-w-5 shrink-0 items-center justify-center rounded-full bg-current/10 px-1.5 py-0.5 text-[0.6875rem] font-semibold leading-none tracking-normal tabular-nums";
pub const GROUP_MORE: &str = "flex min-h-8 cursor-pointer list-none items-center rounded-lg px-3 text-[0.8125rem] font-medium text-stone-500 transition hover:text-stone-950 dark:text-stone-400 dark:hover:text-white [&::-webkit-details-marker]:hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]";

#[macro_export]
macro_rules! sidebar {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_sidebar!([$($o)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start sidebar Sidebar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_sidebar {
    ([] $p:ident $a:tt) => { $crate::__sidebar_light!($p $a) };
    ([{collapsed $v:expr} $($o:tt)*] $p:ident $a:tt) => {{
        let __bound = $v;
        $crate::__sidebar_rich!($p $a [::core::option::Option::Some($crate::kit::drawer::live::tie(move || __bound.get(), move |__new| if __bound.get() != __new { __bound.set(__new) }))])
    }};
    ([(resize) $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([(search) $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([(pins) $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([pinned $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([recent $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([remember $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([hotkey $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([find_key $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([onpick $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([onaction $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([onspace $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([oncollapse $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([onresize $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([onpins $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
    ([$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_sidebar!([$($o)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sidebar_tied {
    ([] $p:ident $a:tt) => { $crate::__sidebar_rich!($p $a [::core::option::Option::None]) };
    ([{collapsed $v:expr} $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_sidebar!([{collapsed $v}] $p $a) };
    ([$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__sidebar_tied!([$($o)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sidebar_light {
    ($p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            $crate::kit::side::light($p, &__uid),
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main {
                    $crate::__pk_merge!(__node, ::std::mem::take(&mut __own))
                } else {
                    __node
                }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sidebar_rich {
    ($p:ident [$($a:tt)*] [$tie:expr]) => {{
        type __Tie = $crate::kit::drawer::live::Tie<bool>;
        type __Attrs = ::std::vec::Vec<::otttter::Attr>;
        struct __Run {
            kit: $crate::kit::side::Kit,
            mood: State<$crate::kit::side::Mood>,
            mini: __Tie,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::side::Deed, mut poke: $crate::kit::side::Poke) {
            poke.wide = window::size().width;
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __out = run.kit.act(&mut __mood, (run.mini.read)(), deed, &poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__new) = __out.mini {
                (run.mini.write)(__new);
            }
            if let ::core::option::Option::Some((__name, __text)) = &__out.keep {
                storage::local::set(__name, __text);
            }
            if let ::core::option::Option::Some(__id) = __out.click {
                timer::after(0, move || ::otttter::functions::files::ask(&__id));
            }
            if let ::core::option::Option::Some(__id) = __out.focus {
                timer::after(0, move || page::focus(&__id));
            }
            for __call in __out.calls {
                __call();
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut __Attrs) -> Node {
            let mut __attrs: __Attrs = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let $crate::kit::tick::Act::Side(__deed) = __act else { continue };
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    __go(&__mine, &__deed, $crate::kit::side::Poke { key: __e.key, value: __e.value, checked: __e.checked, shift: __e.shift, button: __e.button, buttons: __e.buttons, x: __e.x, wide: 0.0 });
                })) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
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
        fn __show(p: $crate::kit::Sidebar<Node>, tie: ::core::option::Option<__Tie>, mut own: __Attrs) -> Node {
            let __uid = uid();
            let __first = p.look.has("mini");
            let __mine: State<bool> = state(__first);
            let __mood: State<$crate::kit::side::Mood> = state(::core::default::Default::default());
            let __mini = tie.unwrap_or_else(|| $crate::kit::drawer::live::tie(move || __mine.get(), move |__new| if __mine.get() != __new { __mine.set(__new) }));
            let (__kit, __seats) = $crate::kit::side::Kit::new(p, &__uid, true);
            let __part = __kit.draw(&__mood.get(), (__mini.read)(), __seats);
            let __keys = __kit.hotkeys();
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, mini: __mini });
            let __newest = keep(::std::rc::Rc::clone(&__run));
            __newest.set(::std::rc::Rc::clone(&__run));
            for (__combo, __deed) in __keys {
                hotkey(&__combo, move || __go(&__newest.get(), &__deed, ::core::default::Default::default()));
            }
            effect_with_cleanup((), move || {
                let __run = __newest.get();
                let __text = __run.kit.p.remember.as_deref().and_then(storage::local::get);
                __go(&__run, &$crate::kit::side::Deed::Wake(navigate::path(), __text), ::core::default::Default::default());
                let __watch = ::otttter::functions::navigate::follow(move |_| __go(&__newest.get(), &$crate::kit::side::Deed::Moved(navigate::path()), ::core::default::Default::default()));
                move || __watch.stop()
            });
            __node(__part, &__run, &mut own)
        }
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __show($p, $tie, __own)
    }};
}

#[macro_export]
macro_rules! navgroup {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __title = $p.title.take().unwrap_or_default();
        let __more = $p.rest().map(|(__rest, __more, __less): (::std::vec::Vec<Node>, ::std::string::String, ::std::string::String)| details![class: "group/more grid min-w-0 gap-0.5",
            summary![class: $crate::kit::side::GROUP_MORE,
                span![class: "group-open/more:hidden", __more],
                span![class: "hidden group-open/more:inline", __less],
            ],
            div![class: "grid gap-0.5", __rest],
        ]);
        let __links = ::std::mem::take(&mut $p.kids);
        let __badge = $p.badge.take().map(|__b: ::std::string::String| span![class: $crate::kit::side::GROUP_BADGE, data-badge: "true", __b]);
        let __action: ::core::option::Option<Node> = $p.action.take();
        if $p.look.has("collapsible") || $p.look.has("closed") {
            let __fold = details![class: $crate::tw("group/navgroup", ::core::option::Option::Some(&$p.class())), open: !$p.look.has("closed"), id: $p.look.id.take(), $($a)*
                summary![class: $p.summary_classes(),
                    $crate::__icon!($p.icon.take(), "inline-flex shrink-0 text-stone-500 dark:text-stone-400"),
                    span![class: "min-w-0 flex-1 truncate", __title],
                    __badge,
                    span![class: "inline-flex text-stone-400 transition-transform duration-200 group-open/navgroup:rotate-90 rtl:-scale-x-100 motion-reduce:transition-none [&_svg]:size-4", aria-hidden: "true", markup($crate::icons::chevron_right().to_string())],
                ],
                div![class: "ml-[1.15rem] mt-0.5 grid gap-0.5 border-l border-stone-900/10 pl-2 dark:border-white/10", __links, __more],
            ];
            match __action {
                ::core::option::Option::Some(__own) => div![class: "relative min-w-0 [&:not(:first-child)]:mt-5 [&>details]:mt-0 [&>details>summary]:pr-11", __fold, div![class: "absolute right-1 top-1 flex min-h-7 items-center", __own]],
                ::core::option::Option::None => __fold,
            }
        } else {
            let __plain = __badge.is_none() && __action.is_none() && $p.icon.is_none();
            let __name = __title.clone();
            let __head = if __plain {
                p![class: $p.title_classes(), aria-hidden: "true", __title]
            } else {
                div![class: $crate::tw(&$p.title_classes(), ::core::option::Option::Some("flex min-w-0 items-center gap-2 [&_svg]:size-3.5")),
                    $crate::__icon!($p.icon.take(), "inline-flex shrink-0"),
                    span![class: "min-w-0 flex-1 truncate", aria-hidden: "true", __title],
                    __badge,
                    __action,
                ]
            };
            div![class: $p.class(), role: "group", aria-label: __name, id: $p.look.id.take(), $($a)*
                __head,
                __links,
                __more,
            ]
        }
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navgroup Navgroup; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start navgroup Navgroup; $($t)*) };
}
