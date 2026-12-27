use crate::kit::overlay::{anchored, hanging, place, Align, Side};
use crate::kit::{cx, BORDER};
use crate::{Color, Look, Radius, Visual};

const POP_MOTION: &str = "opacity-0 scale-95 transition-[opacity,scale,overlay,display] transition-discrete duration-150 ease-out open:opacity-100 open:scale-100 starting:open:opacity-0 starting:open:scale-95";
const HANG_MOTION: &str = "absolute z-50 transition-[opacity,scale,visibility] duration-150 ease-out data-[open=false]:invisible data-[open=false]:scale-95 data-[open=false]:opacity-0";
const MENU_PANEL: &str = "min-w-[13rem] max-w-[calc(100vw-1rem)] max-h-[min(26rem,calc(100dvh-2rem))] overflow-y-auto overscroll-contain border bg-white/95 p-1.5 text-stone-700 shadow-[0_24px_60px_-20px_rgba(0,0,0,0.35)] backdrop-blur-xl dark:bg-stone-900/95 dark:text-stone-200 dark:shadow-[0_24px_60px_-20px_rgba(0,0,0,0.9)]";
const BAR_TRIGGER: &str = "inline-flex h-8 shrink-0 cursor-pointer select-none items-center gap-1.5 rounded-lg px-2.5 text-sm font-medium text-stone-700 outline-none transition-colors hover:bg-stone-900/[0.06] hover:text-stone-950 focus-visible:outline-2 focus-visible:outline-offset-2 aria-expanded:bg-stone-900/[0.06] aria-expanded:text-stone-950 [&:has(+:popover-open)]:bg-stone-900/[0.06] [&:has(+:popover-open)]:text-stone-950 dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white dark:aria-expanded:bg-white/10 dark:aria-expanded:text-white dark:[&:has(+:popover-open)]:bg-white/10 dark:[&:has(+:popover-open)]:text-white [&_svg]:size-4 [&_svg]:shrink-0";

fn size_text(look: &Look) -> &'static str {
    look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"])
}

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

#[doc(hidden)]
#[macro_export]
macro_rules! __app_wire {
    ($node:expr, $base:expr, $back:expr, { $($esc:tt)* }, [$($t:tt)*]) => {{
        fn __count(node: &Node) -> usize {
            match node {
                Node::Element { attrs, children, .. } => {
                    usize::from(attrs.iter().any(|__a| __a.name == "data-item")) + children.iter().map(__count).sum::<usize>()
                }
                Node::Fragment(nodes) => nodes.iter().map(__count).sum(),
                _ => 0,
            }
        }
        fn __walk(node: Node, tpls: &mut ::std::vec::IntoIter<Node>) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if attrs.iter().any(|__a| __a.name == "data-item") {
                        if let ::core::option::Option::Some(Node::Element { attrs: __more, .. }) = tpls.next() {
                            $crate::__app_merge!(&mut attrs, __more);
                        }
                    }
                    let children = children.into_iter().map(|__c| __walk(__c, tpls)).collect();
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|__c| __walk(__c, tpls)).collect()),
                other => other,
            }
        }
        let __node: Node = Node::from($node);
        let __base: ::std::string::String = $base;
        let __n = __count(&__node);
        let __back_all: ::core::option::Option<::std::string::String> = $back;
        let mut __tpls: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for __i in 0..__n {
            let __next = ::std::format!("{}-{}", __base, if __i + 1 < __n { __i + 1 } else { 0 });
            let __prev = ::std::format!("{}-{}", __base, if __i == 0 { __n - 1 } else { __i - 1 });
            let __first = ::std::format!("{}-0", __base);
            let __last = ::std::format!("{}-{}", __base, __n - 1);
            let __bk = ::core::clone::Clone::clone(&__back_all);
            __tpls.push(span![
                id: ::std::format!("{}-{}", __base, __i),
                onkeydown: move |__e: Event| match __e.key.as_str() {
                    "ArrowDown" => page::focus(&__next),
                    "ArrowUp" => page::focus(&__prev),
                    "Home" => page::focus(&__first),
                    "End" => page::focus(&__last),
                    "Escape" | "Tab" => { $($esc)* if let ::core::option::Option::Some(__b) = &__bk { page::focus(__b) } }
                    _ => {}
                },
                $($t)*
            ]);
        }
        __walk(__node, &mut __tpls.into_iter())
    }};
}

props! {
    Menubar ["plain"] {
        label: String,
    }
}

impl<N> Menubar<N> {
    pub fn class(&self) -> String {
        let plain = self.look.has("plain");
        self.look.finish(&cx(&[
            "flex max-w-full min-w-0 items-center gap-0.5 overflow-x-auto [scrollbar-width:none]",
            if plain { "" } else { "w-fit rounded-xl border bg-white p-1 shadow-xs dark:bg-stone-900" },
            if plain { "" } else { BORDER },
        ]))
    }
}

props! {
    Barmenu ["start", "end", "center", "top", "bottom"] {
        label: String,
        icon: Visual,
        trigger_class: String,
        panel_class: String,
        trigger: N,
    }
}

impl<N> Barmenu<N> {
    pub fn place(&self) -> (Side, Align) {
        place(&self.look, Side::Bottom, Align::Start)
    }
    pub fn wrap_classes(&self) -> String {
        "relative inline-flex shrink-0 [anchor-scope:--ot] [anchor-name:--ot]".to_string()
    }
    fn panel(&self) -> String {
        cx(&[MENU_PANEL, BORDER, self.look.radius_or(Radius::Lg).class(), size_text(&self.look)])
    }
    pub fn float_classes(&self) -> String {
        let (side, align) = self.place();
        crate::tw(&cx(&["[position-anchor:--ot]", anchored(side, align), POP_MOTION, &self.panel()]), self.panel_class.as_deref())
    }
    pub fn hang_classes(&self) -> String {
        let (side, align) = self.place();
        crate::tw(&cx(&[HANG_MOTION, hanging(side, align), &self.panel()]), self.panel_class.as_deref())
    }
    pub fn trigger_classes(&self) -> String {
        crate::tw(&cx(&[BAR_TRIGGER, self.look.tone_or(Color::Primary).focus]), self.trigger_class.as_deref())
    }
    pub fn haspopup(&self) -> &'static str {
        "menu"
    }
    pub fn role(&self) -> &'static str {
        "menu"
    }
}

#[macro_export]
macro_rules! menubar {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        fn __find(node: &Node, out: &mut ::std::vec::Vec<::std::string::String>) {
            match node {
                Node::Element { attrs, children, .. } => {
                    for __attr in attrs.iter() {
                        if __attr.name == "data-bartrig" {
                            if let ::otttter::Value::Text(__v) = &__attr.value { out.push(::core::clone::Clone::clone(__v)); }
                        }
                    }
                    for __c in children.iter() { __find(__c, out); }
                }
                Node::Fragment(nodes) => for __c in nodes.iter() { __find(__c, out); },
                _ => {}
            }
        }
        fn __walk(node: Node, tpls: &mut ::std::vec::IntoIter<Node>) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if attrs.iter().any(|__a| __a.name == "data-bartrig") {
                        if let ::core::option::Option::Some(Node::Element { attrs: __more, .. }) = tpls.next() {
                            $crate::__app_merge!(&mut attrs, __more);
                        }
                    }
                    let children = children.into_iter().map(|__c| __walk(__c, tpls)).collect();
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|__c| __walk(__c, tpls)).collect()),
                other => other,
            }
        }
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("menubar", &__uid);
        let __kids: Node = Node::from(::std::mem::take(&mut $p.kids));
        let mut __menus: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        __find(&__kids, &mut __menus);
        let __n = __menus.len();
        let mut __tpls: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for (__i, __menu) in __menus.iter().enumerate() {
            let __next = ::std::format!("{}-t-{}", __id, if __i + 1 < __n { __i + 1 } else { 0 });
            let __prev = ::std::format!("{}-t-{}", __id, if __i == 0 { __n - 1 } else { __i - 1 });
            let __first = ::std::format!("{}-t-0", __id);
            let __last = ::std::format!("{}-t-{}", __id, __n - 1);
            let __into = ::std::format!("{}-item-0", __menu);
            __tpls.push(span![
                id: ::std::format!("{}-t-{}", __id, __i),
                onkeydown: move |__e: Event| match __e.key.as_str() {
                    "ArrowRight" => page::focus(&__next),
                    "ArrowLeft" => page::focus(&__prev),
                    "Home" => page::focus(&__first),
                    "End" => page::focus(&__last),
                    "ArrowDown" => page::focus(&__into),
                    _ => {}
                },
            ]);
        }
        let __kids = __walk(__kids, &mut __tpls.into_iter());
        div![role: "menubar", aria-orientation: "horizontal", aria-label: $p.label.take().unwrap_or_else(|| "Menu bar".into()), class: $p.class(), id: __id, $($a)* __kids]
    }};
    ($($t:tt)*) => { $crate::__go!(@start menubar Menubar; $($t)*) };
}

#[macro_export]
macro_rules! barmenu {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("barmenu", &__uid);
        $p.look.id = ::core::option::Option::Some(::core::clone::Clone::clone(&__id));
        let __name = $p.label.clone();
        let __trigger: Node = match $p.trigger.take() {
            ::core::option::Option::Some(__t) => __t,
            ::core::option::Option::None => {
                let __icon = $crate::__icon!($p.icon.take(), "inline-flex");
                button![class: $p.trigger_classes(), "type": "button", __icon, span![class: "truncate", $p.label.take().unwrap_or_else(|| "Menu".into())]]
            }
        };
        $p.trigger = ::core::option::Option::Some($crate::__attach!(__trigger, [role: "menuitem", data-bartrig: ::core::clone::Clone::clone(&__id),]));
        let __kids = ::std::mem::take(&mut $p.kids);
        $crate::__anchor!($p "barmenu" [$($o)*] [aria-label: __name, $($a)*] { __kids })
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start barmenu Barmenu; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start barmenu Barmenu; $($t)*) };
}

props! {
    Megamenu ["start", "end", "center"] {
        label: String,
        icon: Visual,
        trigger: N,
        featured: N,
        footer: N,
        cols: crate::Num,
        trigger_class: String,
        panel_class: String,
        grid_class: String,
        featured_class: String,
    }
}

impl<N> Megamenu<N> {
    pub fn place(&self) -> (Side, Align) {
        place(&self.look, Side::Bottom, Align::Start)
    }
    pub fn wrap_classes(&self) -> String {
        "relative inline-flex shrink-0 [anchor-scope:--ot] [anchor-name:--ot]".to_string()
    }
    fn width(&self) -> &'static str {
        match (self.featured.is_some(), self.cols.map(|n| n.get() as i64).unwrap_or(2)) {
            (_, 1) => "w-[min(22rem,calc(100vw-1rem))]",
            (false, 2) => "w-[min(36rem,calc(100vw-1rem))]",
            (true, 2) => "w-[min(48rem,calc(100vw-1rem))]",
            (false, _) => "w-[min(52rem,calc(100vw-1rem))]",
            (true, _) => "w-[min(64rem,calc(100vw-1rem))]",
        }
    }
    fn panel(&self) -> String {
        cx(&[
            "max-h-[calc(100dvh-5rem)] overflow-y-auto overscroll-contain border bg-white/95 p-0 text-sm text-stone-700 shadow-[0_30px_80px_-24px_rgba(0,0,0,0.35)] backdrop-blur-xl dark:bg-stone-900/95 dark:text-stone-300 dark:shadow-[0_30px_80px_-24px_rgba(0,0,0,0.9)]",
            BORDER,
            self.width(),
            self.look.radius_or(Radius::Xl).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"]),
        ])
    }
    pub fn float_classes(&self) -> String {
        let (side, align) = self.place();
        crate::tw(&cx(&["[position-anchor:--ot]", anchored(side, align), POP_MOTION, &self.panel()]), self.panel_class.as_deref())
    }
    pub fn hang_classes(&self) -> String {
        let (side, align) = self.place();
        crate::tw(&cx(&[HANG_MOTION, hanging(side, align), &self.panel()]), self.panel_class.as_deref())
    }
    pub fn trigger_classes(&self) -> String {
        crate::tw(&cx(&[BAR_TRIGGER, "h-9 px-3", self.look.tone_or(Color::Primary).focus]), self.trigger_class.as_deref())
    }
    pub fn haspopup(&self) -> Option<&'static str> {
        None
    }
    pub fn role(&self) -> &'static str {
        "group"
    }
    pub fn layout_classes(&self) -> &'static str {
        if self.featured.is_some() { "grid md:grid-cols-[minmax(0,1fr)_16rem]" } else { "grid" }
    }
    pub fn grid_classes(&self) -> String {
        let cols = match self.cols.map(|n| n.get() as i64).unwrap_or(2) {
            1 => "grid-cols-1",
            2 => "grid-cols-1 sm:grid-cols-2",
            _ => "grid-cols-1 sm:grid-cols-2 lg:grid-cols-3",
        };
        crate::tw(&cx(&["grid content-start gap-1 p-2 sm:p-3", cols]), self.grid_class.as_deref())
    }
    pub fn featured_classes(&self) -> String {
        crate::tw(
            "border-t border-stone-900/10 bg-stone-900/[0.025] p-4 sm:p-5 md:border-t-0 md:border-l dark:border-white/10 dark:bg-white/[0.03]",
            self.featured_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! megamenu {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __name = $p.label.clone();
        if $p.trigger.is_none() {
            let __icon = $crate::__icon!($p.icon.take(), "inline-flex");
            $p.trigger = ::core::option::Option::Some(button![
                class: $p.trigger_classes(), "type": "button", __icon,
                span![class: "truncate", $p.label.take().unwrap_or_else(|| "Menu".into())],
                span![class: "inline-flex opacity-60 transition-transform duration-200 [button:has(+:popover-open)_&]:rotate-180 [[aria-expanded=true]_&]:rotate-180 [&_svg]:size-3.5", aria-hidden: "true", markup($crate::icons::chevron_down().to_string())],
            ]);
        }
        $crate::__anchor!($p "megamenu" [$($o)*] [aria-label: __name, $($a)*] {
            let __featured = $p.featured.take().map(|__f| div![class: $p.featured_classes(), __f]);
            let __footer = $p.footer.take().map(|__f| div![class: "border-t border-stone-900/10 bg-stone-900/[0.025] px-4 py-3 text-sm dark:border-white/10 dark:bg-white/[0.03]", __f]);
            let __kids = ::std::mem::take(&mut $p.kids);
            ::std::vec![div![class: $p.layout_classes(), div![class: $p.grid_classes(), __kids], __featured], Node::from(__footer)]
        })
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start megamenu Megamenu; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start megamenu Megamenu; $($t)*) };
}

props! {
    Megalink [] {
        label: String,
        href: String,
        icon: Visual,
        text: String,
        badge: String,
        target: String,
        icon_class: String,
    }
}

impl<N> Megalink<N> {
    pub fn class(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        self.look.finish(&cx(&[
            "group/ml flex min-w-0 items-start gap-3 rounded-xl p-3 text-left no-underline outline-none transition-colors hover:bg-stone-900/[0.04] focus-visible:bg-stone-900/[0.04] focus-visible:outline-2 focus-visible:-outline-offset-2 dark:hover:bg-white/[0.06] dark:focus-visible:bg-white/[0.06]",
            tone.focus,
        ]))
    }
    pub fn icon_classes(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        crate::tw(
            &cx(&[
                "grid size-10 shrink-0 place-items-center rounded-lg border border-stone-900/10 bg-white text-stone-600 shadow-xs transition-colors dark:border-white/10 dark:bg-white/[0.04] dark:text-stone-300 [&_svg]:size-5",
                match tone.text {
                    "text-orange-600 dark:text-orange-400" => "group-hover/ml:text-orange-600 dark:group-hover/ml:text-orange-400",
                    _ => "",
                },
            ]),
            self.icon_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! megalink {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __icon = $p.icon.take().map(|__v: $crate::Visual| span![class: $p.icon_classes(), aria-hidden: "true", $crate::__vis!(__v)]);
        let __target = $p.target.take();
        let __kids = ::std::mem::take(&mut $p.kids);
        a![
            class: $p.class(), href: $p.href.take().unwrap_or_else(|| "#".into()), id: $p.look.id.take(),
            "rel": __target.as_ref().map(|_| "noopener noreferrer"), "target": __target,
            $($a)*
            __icon,
            span![class: "min-w-0 flex-1",
                span![class: "flex items-center gap-2 font-semibold leading-6 text-stone-950 dark:text-white",
                    span![class: "truncate", $p.label.take()],
                    $p.badge.take().map(|__b| span![class: "rounded-full bg-orange-500/12 px-2 py-px text-[0.6875rem] font-semibold text-orange-700 dark:bg-orange-400/15 dark:text-orange-300", __b]),
                ],
                $p.text.take().map(|__t| span![class: "mt-0.5 block text-[0.8125rem] leading-5 text-stone-500 dark:text-stone-400", __t]),
                __kids,
            ],
        ]
    }};
    ($l:literal, $h:literal $(, $($t:tt)*)?) => { $crate::__go!(@start megalink Megalink; label: $l, href: $h $(, $($t)*)?) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start megalink Megalink; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start megalink Megalink; $($t)*) };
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
