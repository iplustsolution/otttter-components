use crate::kit::{cx, BORDER};
use crate::{Color, Look, Radius};

#[doc(hidden)]
#[macro_export]
macro_rules! __app_merge {
    ($mine:expr, $more:expr) => {{
        let __mine: &mut ::std::vec::Vec<::otttter::Attr> = $mine;
        for __new in $more {
            let __old = __mine.iter_mut().find(|__old| __old.name == __new.name);
            match (__old, __new) {
                (::core::option::Option::Some(__old), ::otttter::Attr { value: ::otttter::Value::Handler(__second), .. }) => {
                    if let ::otttter::Value::Handler(__first) = ::core::clone::Clone::clone(&__old.value) {
                        __old.value = ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| {
                            __first.call(::core::clone::Clone::clone(&__event));
                            __second.call(__event);
                        }));
                    }
                }
                (::core::option::Option::Some(__old), __new) => {
                    if ::core::matches!(__old.value, ::otttter::Value::Absent) { *__old = __new; }
                }
                (::core::option::Option::None, __new) => __mine.push(__new),
            }
        }
    }};
}

props! {
    Appshell [] {
        brand: N,
        sidebar: N,
        foot: N,
        title: String,
        search: N,
        actions: N,
        user: N,
        label: String,
        sidebar_class: String,
        bar_class: String,
        main_class: String,
    }
}

impl<N> Appshell<N> {
    pub fn class(&self) -> String {
        self.look.finish("flex h-dvh w-full min-w-0 overflow-hidden bg-stone-50 text-stone-900 dark:bg-stone-950 dark:text-stone-100")
    }
    pub fn sidebar_classes(&self) -> String {
        crate::tw(
            "m-0 h-dvh max-h-dvh w-[min(18rem,calc(100vw-3rem))] flex-col overflow-hidden border-0 border-r border-stone-900/10 bg-white p-0 text-stone-700 shadow-2xl -translate-x-full transition-[translate,overlay,display] transition-discrete duration-300 ease-out open:flex open:translate-x-0 starting:open:-translate-x-full backdrop:bg-stone-950/50 dark:border-white/10 dark:bg-stone-900 dark:text-stone-300 md:static md:flex md:h-auto md:max-h-none md:w-64 md:shrink-0 md:translate-x-0 md:bg-white/70 md:shadow-none md:transition-none dark:md:bg-stone-900/60",
            self.sidebar_class.as_deref(),
        )
    }
    pub fn bar_classes(&self) -> String {
        crate::tw(
            "sticky top-0 z-10 flex h-14 shrink-0 items-center gap-2 border-b border-stone-900/10 bg-white/80 px-3 backdrop-blur-md sm:gap-3 sm:px-5 dark:border-white/10 dark:bg-stone-900/70",
            self.bar_class.as_deref(),
        )
    }
    pub fn main_classes(&self) -> String {
        crate::tw("min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain p-4 sm:p-6 lg:p-8", self.main_class.as_deref())
    }
}

pub const SHELL_ICON: &str = "grid size-9 shrink-0 cursor-pointer place-items-center rounded-lg text-stone-600 transition hover:bg-stone-900/[0.06] hover:text-stone-950 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 md:hidden dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white [&_svg]:size-5";

#[macro_export]
macro_rules! appshell {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("appshell", &__uid);
        let __side = ::std::format!("{}-side", __id);
        let __kids = ::std::mem::take(&mut $p.kids);
        let __has_search = $p.search.is_some();
        div![
            class: $p.class(), id: __id,
            aside![
                id: ::core::clone::Clone::clone(&__side), "popover": "auto", aria-label: $p.label.take().unwrap_or_else(|| "Main".into()),
                class: $p.sidebar_classes(),
                div![class: "flex h-14 shrink-0 items-center gap-2 border-b border-stone-900/10 px-4 font-semibold text-stone-950 dark:border-white/10 dark:text-white",
                    div![class: "min-w-0 flex-1 truncate", $p.brand.take()],
                    button![class: $crate::kit::app::SHELL_ICON, "type": "button", "popovertarget": ::core::clone::Clone::clone(&__side), "popovertargetaction": "hide", aria-label: "Close menu", markup($crate::icons::x().to_string())],
                ],
                nav![class: "min-h-0 flex-1 overflow-y-auto overscroll-contain p-3", aria-label: "Sidebar", $p.sidebar.take()],
                $p.foot.take().map(|__f| div![class: "shrink-0 border-t border-stone-900/10 p-3 dark:border-white/10", __f]),
            ],
            div![class: "flex min-w-0 flex-1 flex-col",
                header![class: $p.bar_classes(),
                    button![class: $crate::kit::app::SHELL_ICON, "type": "button", "popovertarget": __side, aria-label: "Open menu", markup($crate::icons::menu().to_string())],
                    $p.title.take().map(|__t| span![class: "min-w-0 truncate text-base font-semibold text-stone-950 dark:text-white", __t]),
                    div![class: if __has_search { "min-w-0 flex-1 sm:max-w-md" } else { "min-w-0 flex-1" }, $p.search.take()],
                    $p.actions.take().map(|__x| div![class: "flex shrink-0 items-center gap-1", __x]),
                    $p.user.take().map(|__u| div![class: "flex shrink-0 items-center", __u]),
                ],
                main![class: $p.main_classes(), $($a)* __kids],
            ],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start appshell Appshell; $($t)*) };
}

pub const SPLIT_KEEP: &str = "data-[w=5]:w-[calc(5%+5.4px)] data-[w=10]:w-[calc(10%+4.8px)] data-[w=15]:w-[calc(15%+4.2px)] data-[w=20]:w-[calc(20%+3.6px)] data-[w=25]:w-[calc(25%+3px)] data-[w=30]:w-[calc(30%+2.4px)] data-[w=35]:w-[calc(35%+1.8px)] data-[w=40]:w-[calc(40%+1.2px)] data-[w=45]:w-[calc(45%+0.6px)] data-[w=50]:w-1/2 data-[w=55]:w-[calc(55%-0.6px)] data-[w=60]:w-[calc(60%-1.2px)] data-[w=65]:w-[calc(65%-1.8px)] data-[w=70]:w-[calc(70%-2.4px)] data-[w=75]:w-[calc(75%-3px)] data-[w=80]:w-[calc(80%-3.6px)] data-[w=85]:w-[calc(85%-4.2px)] data-[w=90]:w-[calc(90%-4.8px)] data-[w=95]:w-[calc(95%-5.4px)]";
pub const SPLIT_SM: &str = "w-full sm:data-[w=5]:w-[calc(5%+5.4px)] sm:data-[w=10]:w-[calc(10%+4.8px)] sm:data-[w=15]:w-[calc(15%+4.2px)] sm:data-[w=20]:w-[calc(20%+3.6px)] sm:data-[w=25]:w-[calc(25%+3px)] sm:data-[w=30]:w-[calc(30%+2.4px)] sm:data-[w=35]:w-[calc(35%+1.8px)] sm:data-[w=40]:w-[calc(40%+1.2px)] sm:data-[w=45]:w-[calc(45%+0.6px)] sm:data-[w=50]:w-1/2 sm:data-[w=55]:w-[calc(55%-0.6px)] sm:data-[w=60]:w-[calc(60%-1.2px)] sm:data-[w=65]:w-[calc(65%-1.8px)] sm:data-[w=70]:w-[calc(70%-2.4px)] sm:data-[w=75]:w-[calc(75%-3px)] sm:data-[w=80]:w-[calc(80%-3.6px)] sm:data-[w=85]:w-[calc(85%-4.2px)] sm:data-[w=90]:w-[calc(90%-4.8px)] sm:data-[w=95]:w-[calc(95%-5.4px)]";
const SPLIT_RANGE: &str = "pointer-events-none absolute inset-x-0 top-1/2 z-10 m-0 h-12 w-full -translate-y-1/2 cursor-col-resize appearance-none bg-transparent outline-none [&::-webkit-slider-runnable-track]:bg-transparent [&::-moz-range-track]:bg-transparent [&::-webkit-slider-thumb]:pointer-events-auto [&::-webkit-slider-thumb]:h-12 [&::-webkit-slider-thumb]:w-3 [&::-webkit-slider-thumb]:cursor-col-resize [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:border [&::-webkit-slider-thumb]:border-stone-900/15 [&::-webkit-slider-thumb]:bg-white [&::-webkit-slider-thumb]:shadow-md [&::-webkit-slider-thumb]:transition-[scale,background-color] [&::-webkit-slider-thumb]:hover:scale-x-125 [&::-moz-range-thumb]:pointer-events-auto [&::-moz-range-thumb]:h-12 [&::-moz-range-thumb]:w-3 [&::-moz-range-thumb]:cursor-col-resize [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border [&::-moz-range-thumb]:border-stone-900/15 [&::-moz-range-thumb]:bg-white [&::-moz-range-thumb]:shadow-md dark:[&::-webkit-slider-thumb]:border-white/20 dark:[&::-webkit-slider-thumb]:bg-stone-700 dark:[&::-moz-range-thumb]:border-white/20 dark:[&::-moz-range-thumb]:bg-stone-700";

props! {
    Split ["keep", "plain"] {
        at: crate::Num,
        min: crate::Num,
        max: crate::Num,
        label: String,
        start_class: String,
        end_class: String,
        handle_class: String,
    }
}

impl<N> Split<N> {
    fn bound(value: f64, fallback: i32) -> i32 {
        let value = if value.is_finite() { value } else { f64::from(fallback) };
        ((value / 5.0).round() as i32 * 5).clamp(5, 95)
    }
    pub fn limits(&self) -> (i32, i32) {
        let low = Self::bound(self.min.map_or(15.0, |n| n.get()), 15);
        let high = Self::bound(self.max.map_or(85.0, |n| n.get()), 85).max(low);
        (low, high)
    }
    pub fn start(&self) -> i32 {
        Self::bound(self.at.map_or(50.0, |n| n.get()), 50)
    }
    pub fn class(&self) -> String {
        let plain = self.look.has("plain");
        self.look.finish(&cx(&[
            "relative flex min-h-64 w-full min-w-0",
            if self.look.has("keep") { "" } else { "max-sm:flex-col" },
            if plain { "" } else { "overflow-hidden border bg-white shadow-xs dark:bg-stone-900" },
            if plain { "" } else { BORDER },
            if plain { "" } else { self.look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"]) },
        ]))
    }
    pub fn start_classes(&self) -> String {
        let steps = if self.look.has("keep") { SPLIT_KEEP } else { SPLIT_SM };
        crate::tw(&cx(&["min-w-0 shrink-0 overflow-auto p-4 sm:p-5", steps]), self.start_class.as_deref())
    }
    pub fn end_classes(&self) -> String {
        let line = if self.look.has("keep") {
            "border-l border-stone-900/10 dark:border-white/10"
        } else {
            "max-sm:border-t sm:border-l border-stone-900/10 dark:border-white/10"
        };
        crate::tw(&cx(&["min-w-0 flex-1 overflow-auto p-4 sm:p-5", line]), self.end_class.as_deref())
    }
    pub fn handle_classes(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let focus = match tone.focus {
            "focus-visible:outline-orange-600" => "focus-visible:[&::-webkit-slider-thumb]:bg-orange-500 focus-visible:[&::-moz-range-thumb]:bg-orange-500",
            _ => "focus-visible:[&::-webkit-slider-thumb]:ring-4 focus-visible:[&::-webkit-slider-thumb]:ring-stone-900/20",
        };
        crate::tw(&cx(&[SPLIT_RANGE, focus, if self.look.has("keep") { "" } else { "max-sm:hidden" }]), self.handle_class.as_deref())
    }
}

pub fn split_step(value: &str, low: i32, high: i32) -> Option<i32> {
    let value: f64 = value.trim().parse().ok()?;
    Some((((value / 5.0).round() as i32) * 5).clamp(low, high))
}

#[macro_export]
macro_rules! split {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __w = $b;
        $crate::__split!($p __w [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __w = state($p.start());
        $crate::__split!($p __w [$($a)*])
    }};
    ($($t:tt)*) => { $crate::__go!(@start split Split; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __split {
    ($p:ident $w:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("split", &__uid);
        let (__low, __high) = $p.limits();
        let __now: i32 = (((::core::convert::Into::<f64>::into($w.get()) / 5.0).round() as i32) * 5).clamp(__low, __high);
        let mut __kids = ::std::mem::take(&mut $p.kids).into_iter();
        let __one = __kids.next();
        let __two: ::std::vec::Vec<Node> = __kids.collect();
        div![
            class: $p.class(), id: ::core::clone::Clone::clone(&__id),
            div![class: $p.start_classes(), data-w: __now.to_string(), id: ::std::format!("{}-start", __id), __one],
            div![class: $p.end_classes(), __two],
            input![
                "type": "range", class: $p.handle_classes(), min: "0", max: "100", step: "5", value: __now.to_string(),
                aria-label: $p.label.take().unwrap_or_else(|| "Resize panes".into()), aria-valuetext: ::std::format!("{}%", __now),
                aria-controls: ::std::format!("{}-start", __id),
                oninput: move |__e: Event| if let ::core::option::Option::Some(__v) = $crate::kit::app::split_step(&__e.value, __low, __high) { $w.set(::core::convert::From::from(__v)) },
                $($a)*
            ],
        ]
    }};
}

pub const SCROLL_CSS: &str = "@keyframes ot-read{from{transform:scaleX(0)}to{transform:scaleX(1)}}@keyframes ot-backtop{from{opacity:0;visibility:hidden;transform:translateY(1rem) scale(.9)}to{opacity:1;visibility:visible;transform:none}}";

pub fn thumb_ratio(look: &Look) -> &'static str {
    if look.has("wide") {
        "aspect-video"
    } else if look.has("tall") {
        "aspect-[3/4]"
    } else if look.has("square") {
        "aspect-square"
    } else {
        ""
    }
}
