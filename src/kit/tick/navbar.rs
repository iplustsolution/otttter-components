use super::{part, Act, Kid, Part, SKINS};
use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::menu::address;
use crate::kit::nav::accent;
use crate::kit::navbar_css::{sheet, Shape};
use crate::kit::sect::Run;
use crate::{icons, Color, Num, Radius, Variant, Visual};

pub mod item;
pub mod link;
pub mod live;
pub mod words;

pub use item::{navitem, navlist, navpromo, navset, NavItem, NavItems, NavPromo};
pub use link::Navlink;

use item::{Fold, GROUP};
use link::LINK_FOCUS;
use live::{closers, Seen};
use words::{word, BarWord};

const MARKS: [&str; 7] = ["pill", "box", "line", "top", "glow", "dot", "none"];
const POINTS: [&str; 6] = ["sm", "md", "lg", "xl", "always", "never"];
const DARK_SKINS: [&str; 4] = ["neon", "aurora", "cyber", "terminal"];
const LINE: &str = "border-stone-900/10 dark:border-white/10";
const FROST: &str = "before:pointer-events-none before:absolute before:inset-0 before:-z-10 before:rounded-[inherit] before:backdrop-blur-xl before:backdrop-saturate-150";
const BRAND: &str = "ot-nb-brand flex min-w-0 shrink items-center gap-2 truncate rounded-lg text-lg font-bold tracking-tight no-underline [&_img]:h-8 [&_svg]:size-7";
const MENU: &str = "ot-nb-menu border border-stone-900/10 bg-white p-2 text-stone-900 shadow-[0_30px_80px_-20px_rgba(0,0,0,0.45)] dark:border-white/10 dark:bg-stone-900 dark:text-white";
const NOTICE: &str = "bg-stone-950 text-white dark:bg-stone-900";

props! {
    Navbar [
        "sticky", "floating", "wide", "center", "split", "right", "tiers", "island", "over", "on_dark", "shrink", "hide", "progress",
        "hover", "drawer", "full", "closable", "keys", "spy", "beam",
        "glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch",
    ] {
        brand: N,
        home: String,
        end: N,
        search: N,
        tools: N,
        items: NavItems,
        current: String,
        label: String,
        mark: String,
        collapse: String,
        notice: N,
        notice_href: String,
        remember: String,
        skip: String,
        lang: String,
        page: N,
        height: Num,
        onpick: Tell,
        onclose: Run,
        links_class: String,
        menu_class: String,
        notice_class: String,
    }
}

props! {
    Navmenu [] {
        label: String,
        icon: Visual,
        badge: String,
        cols: Num,
        side: N,
        foot: N,
        panel_class: String,
    }
}

impl<N> Navmenu<N> {
    pub fn draw(mut self, uid: &str) -> Part<N> {
        let cols = self.cols.map_or(1, |cols| cols.get().clamp(1.0, 4.0) as usize);
        let id = self.look.id_with("navmenu", uid);
        let fold = Fold {
            id: &id,
            label: self.label.take().unwrap_or_else(|| word(None, BarWord::Menu).into()),
            icon: self.icon.take(),
            badge: self.badge.take(),
            cols,
            wide: cols > 1 || self.side.is_some(),
            panel_class: self.panel_class.as_deref(),
        };
        let mut made = fold.draw(self.kids.into_iter().map(Kid::Own).collect(), self.side.map(Kid::Own), self.foot.map(Kid::Own));
        made.attrs.retain(|(name, _)| *name != "class");
        made = made.set("class", self.look.finish("ot-nb-d"));
        made.main = true;
        made
    }
}

impl<N> Navbar<N> {
    fn say(&self, which: BarWord) -> &'static str {
        word(self.lang.as_deref(), which)
    }

    fn skin(&self) -> Option<&'static str> {
        let looked = match self.look.variant {
            Some(Variant::Glow) => Some("glow"),
            Some(Variant::Raised) => Some("raised"),
            _ => None,
        };
        SKINS.into_iter().find(|name| self.look.has(name)).or(looked)
    }

    fn color(&self) -> Option<Color> {
        self.look.color.or_else(|| {
            Some(match self.skin()? {
                "neon" => Color::Fuchsia,
                "aurora" | "holo" => Color::Violet,
                "cyber" => Color::Cyan,
                "terminal" => Color::Green,
                "crystal" => Color::Sky,
                "clay" | "glow" => Color::Orange,
                _ => return None,
            })
        })
    }

    fn clear(&self) -> bool {
        matches!(self.look.variant, Some(Variant::Ghost | Variant::Link))
    }

    fn sticks(&self) -> bool {
        ["sticky", "over", "island", "shrink", "hide"].iter().any(|word| self.look.has(word))
    }

    fn lifted(&self) -> bool {
        self.look.has("floating") || self.look.has("island")
    }

    fn surface(&self) -> String {
        let plain = "bg-white dark:bg-stone-950";
        match self.look.variant {
            _ if self.look.has("over") => String::new(),
            Some(Variant::Glass) => cx(&["bg-white/70 dark:bg-stone-950/60", FROST]),
            Some(Variant::Ghost | Variant::Link) => "bg-transparent".into(),
            Some(Variant::Soft) => "bg-[color:color-mix(in_oklab,var(--o-a)_9%,white)] dark:bg-[color:color-mix(in_oklab,var(--o-a)_14%,var(--color-stone-950))]".into(),
            Some(Variant::Gradient) => cx(&[plain, "bg-[linear-gradient(100deg,color-mix(in_oklab,var(--o-a)_24%,transparent),transparent_45%,color-mix(in_oklab,var(--o-a)_16%,transparent))]"]),
            Some(Variant::Shadow) => cx(&[plain, "shadow-[0_1px_2px_rgb(28_25_23/0.06),0_18px_40px_-22px_rgb(28_25_23/0.35)] dark:shadow-[0_18px_40px_-22px_rgb(0_0_0/0.9)]"]),
            _ => plain.into(),
        }
    }

    fn edge(&self) -> &'static str {
        match self.look.variant {
            _ if self.look.has("over") => "",
            Some(Variant::Ghost | Variant::Link | Variant::Shadow) => "",
            Some(Variant::Dashed) => "border-b border-dashed",
            Some(Variant::Outline) => "border-y",
            _ => "border-b",
        }
    }

    pub fn class(&self) -> String {
        let floating = self.look.has("floating");
        let surface = if self.lifted() { String::new() } else { self.surface() };
        let edge = if self.lifted() { "" } else { self.edge() };
        self.look.finish(&cx(&[
            "ot-nb z-40 w-full text-stone-900 dark:text-white",
            if self.sticks() { "sticky top-0" } else { "relative" },
            if floating { "px-2 pt-2 sm:px-4 sm:pt-3" } else { "" },
            &surface,
            edge,
            if edge.is_empty() { "" } else { LINE },
            accent(self.color()),
        ]))
    }

    fn bar_class(&self) -> String {
        let width = if self.look.has("wide") { "w-full" } else { "max-w-7xl" };
        let round = self.look.radius.unwrap_or(Radius::Xl).class();
        if self.look.has("floating") {
            let edge = if self.look.has("over") { "" } else { "border shadow-[0_18px_50px_-24px_rgba(0,0,0,0.35)]" };
            return cx(&["ot-nb-bar pl-4 pr-2 sm:pr-3", width, round, edge, LINE, &self.surface()]);
        }
        cx(&["ot-nb-bar px-4 sm:px-6 lg:px-8", width, if self.look.has("island") { "border" } else { "" }, &if self.look.has("island") { self.surface() } else { String::new() }])
    }

    fn mark(&self) -> &'static str {
        let asked = self.mark.as_deref().unwrap_or_default().trim();
        MARKS.into_iter().find(|name| *name == asked).unwrap_or("pill")
    }

    fn point(&self) -> &'static str {
        let asked = self.collapse.as_deref().unwrap_or_default().trim();
        POINTS.into_iter().find(|name| *name == asked).unwrap_or("md")
    }

    fn lay(&self) -> &'static str {
        ["center", "split", "right", "tiers"].into_iter().find(|name| self.look.has(name)).unwrap_or("start")
    }

    fn form(&self) -> &'static str {
        ["drawer", "full"].into_iter().find(|name| self.look.has(name)).unwrap_or("drop")
    }

    fn flags(&self) -> Option<String> {
        let found: Vec<&str> = ["over", "shrink", "island", "hover", "spy", "floating", "hide"].into_iter().filter(|name| self.look.has(name)).collect();
        (!found.is_empty()).then(|| found.join(" "))
    }

    fn row(&self, second: bool, rows: Vec<Kid<N>>) -> Part<N> {
        let marks = if self.mark() == "none" { Vec::new() } else { vec![part("span", "ot-nb-hot").set("aria-hidden", "true"), part("span", "ot-nb-now").set("aria-hidden", "true")] };
        part("div", crate::tw("ot-nb-row gap-1", self.links_class.as_deref())).when(second, "data-nb-second", "true").all(rows).all(marks)
    }

    fn rows(&mut self, bar: &str) -> Vec<Part<N>> {
        let current = self.current.take();
        let lang = self.lang.clone();
        let items = self.items.take().unwrap_or_default().0;
        let mut rows: Vec<Kid<N>> = items.into_iter().enumerate().map(|(at, item)| Kid::Part(item.draw(bar, at, current.as_deref(), lang.as_deref()))).collect();
        rows.extend(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        if rows.is_empty() {
            return Vec::new();
        }
        if self.lay() != "split" || rows.len() < 2 {
            return vec![self.row(false, rows)];
        }
        let rest = rows.split_off(rows.len().div_ceil(2));
        vec![self.row(false, rows), self.row(true, rest)]
    }

    fn gate(&self, bar: &str) -> Part<N> {
        let lines = part("i", "ot-nb-x").set("aria-hidden", "true").all((0..3).map(|_| part("b", "")));
        let burger = part("summary", cx(&["ot-nb-burger cursor-pointer list-none [&::-webkit-details-marker]:hidden", LINK_FOCUS])).set("id", format!("{bar}-open")).set("aria-label", self.say(BarWord::Menu)).add(lines);
        part("details", "ot-nb-gate").set("name", format!("{GROUP}-{bar}")).set("data-close", "true").add(burger)
    }

    fn rests(&self, bar: &str) -> Vec<Part<N>> {
        if !self.look.has("keys") {
            return Vec::new();
        }
        let groups = [GROUP.to_string(), format!("{GROUP}-{bar}")];
        closers(bar).into_iter().zip(groups).map(|(id, group)| part("details", "").set("name", group).set("hidden", "").add(part("summary", "").set("id", id).set("hidden", ""))).collect()
    }

    fn notice(&mut self, seen: &Seen) -> Option<Part<N>> {
        let words = self.notice.take()?;
        let class = crate::tw(NOTICE, self.notice_class.as_deref());
        let text = match self.notice_href.take().and_then(|href| address(&href)) {
            Some(href) => part("a", cx(&["ot-nb-say", LINK_FOCUS])).set("href", href).add(Kid::Own(words)).add(part("span", "ot-nb-go").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::arrow_right())))),
            None => part("span", "ot-nb-say").add(Kid::Own(words)),
        };
        let close = self.look.has("closable").then(|| {
            part("button", cx(&["ot-nb-shut", LINK_FOCUS])).set("type", "button").set("aria-label", self.say(BarWord::Close)).on("click", Act::Down("shut".into())).add(Kid::from(Visual::from(icons::x())))
        });
        let inner = part("div", cx(&["ot-nb-strip", &class])).add(text).all(close);
        Some(
            part("div", cx(&["ot-nb-n", accent(self.color())]))
                .set("role", "region")
                .set("aria-label", self.say(BarWord::Notice))
                .when(seen.gone, "data-gone", "true")
                .when(seen.gone, "aria-hidden", "true")
                .add(part("div", "ot-nb-clip").add(inner)),
        )
    }

    fn shape(&self, uid: &str) -> Shape {
        Shape {
            point: self.point(),
            form: self.form(),
            skin: self.skin(),
            scrolls: self.look.has("over") || self.look.has("shrink") || self.look.has("island"),
            hover: self.look.has("hover"),
            beam: self.look.has("beam"),
            progress: self.look.has("progress"),
            spy: self.look.has("spy"),
            hide: self.look.has("hide"),
            view: self.page.is_some().then(|| (uid.to_string(), self.height.map_or(24.0, |height| if height.get().is_finite() { height.get().clamp(12.0, 60.0) } else { 24.0 }))),
        }
    }

    pub fn draw(mut self, uid: &str, seen: &Seen) -> Vec<Part<N>> {
        let bar_id = self.look.id_with("navbar", uid);
        let shape = self.shape(uid);
        let style = part("style", "").add(Kid::Text(sheet(&shape)));
        let class = self.class();
        let bar_class = self.bar_class();
        let label = self.label.take().unwrap_or_else(|| self.say(BarWord::Main).into());
        let notice = self.notice(seen);
        let rows = self.rows(&bar_id);
        let lay = if rows.is_empty() { "right" } else { self.lay() };
        let end = self.end.take();
        let search = self.search.take();
        let tools = self.tools.take();
        let menu = (!rows.is_empty() || end.is_some() || search.is_some()).then(|| {
            let head = (self.form() != "drop").then(|| part("p", "ot-nb-top").say(self.say(BarWord::Menu)));
            part("div", crate::tw(MENU, self.menu_class.as_deref()))
                .all(head)
                .all(rows)
                .all(search.map(|own| part("div", "ot-nb-find").add(Kid::Own(own))))
                .all(end.map(|own| part("div", "ot-nb-end").add(Kid::Own(own))))
        });
        let brand = self.brand.take().map(|own| {
            let home = self.home.take().unwrap_or_else(|| "/".into());
            part("a", cx(&[BRAND, LINK_FOCUS])).put("href", address(&home)).add(Kid::Own(own))
        });
        let gate = menu.is_some().then(|| self.gate(&bar_id));
        let nav = part("nav", bar_class)
            .set("aria-label", label)
            .on("keydown", Act::Down(format!("leave:{bar_id} {bar_id}-open")))
            .all(self.look.has("beam").then(|| part("span", "ot-nb-beam").set("aria-hidden", "true")))
            .all(brand)
            .all(gate)
            .all(menu)
            .all(tools.map(|own| part("div", "ot-nb-tools").add(Kid::Own(own))))
            .all(self.rests(&bar_id));
        let skip = self.skip.take().map(|to| part("a", cx(&["ot-nb-skip", LINK_FOCUS])).set("href", format!("#{}", to.trim().trim_start_matches('#'))).say(self.say(BarWord::Skip)));
        let dark = self.skin().is_some_and(|skin| DARK_SKINS.contains(&skin));
        let mut root = part("header", class)
            .put("id", self.look.id.clone())
            .set("data-nb-at", self.point())
            .set("data-nb-lay", lay)
            .set("data-nb-form", self.form())
            .set("data-nb-mark", self.mark())
            .when(self.look.sized, "data-nb-size", self.look.size.name())
            .put("data-nb-on", self.flags())
            .put("data-nb-skin", self.skin().map(Into::into))
            .when(dark, "data-nb-dark", "true")
            .when(self.look.has("on_dark"), "data-nb-ink", "true")
            .when(self.clear(), "data-nb-clear", "true")
            .when(seen.hidden, "data-nb-hid", "true")
            .add(style)
            .all(skip)
            .add(nav)
            .all(self.look.has("progress").then(|| part("span", "ot-nb-read").set("aria-hidden", "true")));
        root.main = true;
        let mut made: Vec<Part<N>> = notice.into_iter().collect();
        made.push(root);
        let Some(page) = self.page.take() else { return made };
        let mut scroll = part("div", cx(&["ot-nb-scroll", LINK_FOCUS])).set("role", "region").set("aria-label", self.say(BarWord::Page)).set("tabindex", "0");
        if self.look.has("hide") {
            scroll = scroll.on("scroll", Act::Down("roll".into()));
        }
        let scroll = scroll
            .all(made)
            .add(part("div", "").add(Kid::Own(page)));
        vec![part("div", format!("ot-nb-view ot-nb-u{uid}")).add(scroll)]
    }
}

#[macro_export]
macro_rules! navmenu {
    (@view $p:ident [$($a:tt)*] $b:tt $o:tt) => {{
        let __uid = uid();
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__nb_still!($p.draw(&__uid), __own)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navmenu Navmenu; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start navmenu Navmenu; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __nb_still {
    ($part:expr, $own:expr) => {{
        let mut __own: ::std::vec::Vec<::otttter::Attr> = $own;
        $crate::kit::badge::build(
            $part,
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[macro_export]
macro_rules! navbar {
    (@view $p:ident [$($a:tt)*] [] []) => {{
        let __uid = uid();
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __own = ::core::cell::RefCell::new(__own);
        let mut __nodes: ::std::vec::Vec<Node> = $p
            .draw(&__uid, &::core::default::Default::default())
            .into_iter()
            .map(|__part| $crate::__nb_still!(__part, __own.take()))
            .collect();
        if __nodes.len() == 1 { __nodes.remove(0) } else { Node::from(__nodes) }
    }};
    (@view $p:ident $a:tt [$($b:expr)?] $o:tt) => { $crate::__navbar_live!($p $a [$($b)?]) };
    ($($t:tt)*) => { $crate::__go!(@start navbar Navbar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __navbar_live {
    ($p:ident $a:tt [$($b:expr)?]) => {{
        fn __near(node: Node, run: &::std::rc::Rc<dyn ::core::ops::Fn()>) -> Node {
            match node {
                Node::Element { tag, attrs, children } => {
                    let children = children.into_iter().map(|__child| __near(__child, run)).collect();
                    let __goes = tag == "a" && attrs.iter().any(|__attr| __attr.name == "href" && __attr.rendered().is_some());
                    let __node = Node::Element { tag, attrs, children };
                    if !__goes {
                        return __node;
                    }
                    let __mine = ::std::rc::Rc::clone(run);
                    let (__more, _) = $crate::__pk_split!([onclick: move |_| __mine(),], ["-"]);
                    $crate::__pk_merge!(__node, __more)
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|__child| __near(__child, run)).collect()),
                __other => __other,
            }
        }
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("navbar", &__uid);
        $(
            let __bound = $b;
            $p.current = ::core::option::Option::Some(::std::string::ToString::to_string(&__bound.get()));
            let __told = $p.onpick.take();
            $p.onpick = ::core::option::Option::Some($crate::kit::entry::teller(move |__new: ::std::string::String| {
                __bound.set(::core::convert::From::from(__new.clone()));
                if let ::core::option::Option::Some(__told) = &__told {
                    __told(__new);
                }
            }));
        )?
        let __desk = $p.desk();
        let __kept = keep(__desk.clone());
        __kept.set(__desk.clone());
        let __ride = keep($crate::kit::navbar::live::Ride::default());
        let __seen: State<$crate::kit::navbar::live::Seen> = state($crate::kit::navbar::live::Seen::default());
        let __move = move |__next: $crate::kit::navbar::live::Ride| {
            __ride.set(__next);
            if __next.seen != __seen.get() {
                __seen.set(__next.seen);
            }
        };
        effect_with_cleanup((), move || {
            let __desk = __kept.get();
            if __desk.remember.as_ref().and_then(|__name| storage::local::get(__name)).is_some() {
                __move(__ride.get().shut());
            }
            let __watch = __desk.rides.then(|| window::watch_scroll(move |__at| __move(__ride.get().roll(__at.y))));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let __leave = |__bar: &str| {
            for __one in $crate::kit::navbar::live::closers(__bar) {
                ::otttter::functions::files::ask(&__one);
            }
        };
        if __desk.keys {
            let __bar = __id.clone();
            let __run: ::std::rc::Rc<dyn ::core::ops::Fn()> = ::std::rc::Rc::new(move || __leave(&__bar));
            $p.kids = ::std::mem::take(&mut $p.kids).into_iter().map(|__kid| __near(__kid, &__run)).collect();
            $p.end = $p.end.take().map(|__own| __near(__own, &__run));
        }
        let __now = __seen.get();
        $crate::__read_draw!($p.draw(&__uid, &__now), $a, move |__name: &str, __e: ::otttter::Event| {
            use $crate::kit::navbar::live::Cue;
            let __desk = __kept.get();
            match Cue::of(__name, &__e.key, __e.scroll_top) {
                ::core::option::Option::Some(Cue::Pick(__picked)) => {
                    if __desk.keys {
                        __leave(&__id);
                    }
                    if let ::core::option::Option::Some(__pick) = &__desk.pick {
                        __pick(__picked);
                    }
                }
                ::core::option::Option::Some(Cue::Leave(__bar, __back)) if __desk.keys => {
                    __leave(&__bar);
                    page::focus(&__back);
                }
                ::core::option::Option::Some(Cue::Shut) => {
                    __move(__ride.get().shut());
                    if let ::core::option::Option::Some(__name) = &__desk.remember {
                        storage::local::set(__name, "1");
                    }
                    if let ::core::option::Option::Some(__run) = &__desk.close {
                        __run();
                    }
                }
                ::core::option::Option::Some(Cue::Roll(__at)) => __move(__ride.get().roll(__at)),
                _ => {}
            }
        })
    }};
}
