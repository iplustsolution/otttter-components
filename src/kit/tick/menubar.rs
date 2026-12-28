use super::menu_css::panel_css;
use super::menubar_css::{alone, sheet, Wants, LOOK_NAMES};
use crate::kit::entry::Tell;
use crate::kit::many_css::hue;
use crate::kit::menu::{address, Dropdown, MenuRow, MenuRows};
use crate::kit::cx;
use crate::{Color, Look, Radius, Variant, Visual};

pub mod live;
pub mod words;

pub use live::{BarSpot, BarWay, Rail, Seat};

use words::{say, BarWord};

props! {
    Menubar [
        "plain", "full", "collapse", "scroll", "search", "letters", "live", "typing", "edited", "busy",
        "mac", "windows", "code", "neon", "terminal", "paper", "clay", "aurora",
    ] {
        label: String,
        items: BarSets,
        onpick: Tell,
        start: N,
        end: N,
        title: String,
        edited: bool,
        status: String,
        busy: bool,
        hotkey: String,
        keys: String,
        placeholder: String,
        remember: String,
        lang: String,
    }
}

props! {
    Barmenu ["start", "end", "center", "top", "bottom", "wide", "fit", "dense", "sheet", "stay", "disabled", "icon_only"] {
        label: String,
        icon: Visual,
        trigger_class: String,
        panel_class: String,
        trigger: N,
        header: N,
        footer: N,
        items: MenuRows,
        onpick: Tell,
        letter: String,
        badge: String,
        href: String,
        lang: String,
    }
}

#[derive(Clone, Default)]
pub struct BarSet {
    pub label: String,
    pub icon: Option<Visual>,
    pub letter: Option<String>,
    pub badge: Option<String>,
    pub href: Option<String>,
    pub words: Vec<&'static str>,
    pub rows: Vec<MenuRow>,
}

#[derive(Clone, Default)]
pub struct BarSets(pub Vec<BarSet>);

pub fn barset(label: impl Into<String>, rows: impl Into<MenuRows>) -> BarSet {
    BarSet { label: label.into(), rows: rows.into().0, ..BarSet::default() }
}

pub fn barlink(label: impl Into<String>, address: impl Into<String>) -> BarSet {
    BarSet { label: label.into(), href: Some(address.into()), ..BarSet::default() }
}

impl BarSet {
    pub fn icon(mut self, icon: impl Into<Visual>) -> BarSet {
        self.icon = Some(icon.into());
        self
    }
    pub fn icon_only(mut self, icon: impl Into<Visual>) -> BarSet {
        self.icon = Some(icon.into());
        self.words.push("icon_only");
        self
    }
    pub fn letter(mut self, letter: impl Into<String>) -> BarSet {
        self.letter = Some(letter.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> BarSet {
        self.badge = Some(text.to_string());
        self
    }
    pub fn disabled(mut self, off: bool) -> BarSet {
        self.words.extend(off.then_some("disabled"));
        self
    }
    pub fn wide(mut self) -> BarSet {
        self.words.push("wide");
        self
    }

    pub fn open<N>(self, lang: Option<&String>) -> (Barmenu<N>, Vec<MenuRow>) {
        let look = Look { words: self.words, ..Look::default() };
        (Barmenu { look, label: Some(self.label), icon: self.icon, letter: self.letter, badge: self.badge, href: self.href, lang: lang.cloned(), ..Barmenu::default() }, self.rows)
    }
}

impl<const N: usize> From<[BarSet; N]> for BarSets {
    fn from(sets: [BarSet; N]) -> BarSets {
        BarSets(sets.into_iter().collect())
    }
}

impl From<Vec<BarSet>> for BarSets {
    fn from(sets: Vec<BarSet>) -> BarSets {
        BarSets(sets)
    }
}

impl<N> Barmenu<N> {
    pub fn off(&self) -> bool {
        self.look.has("disabled") || self.href.as_deref().is_some_and(|href| address(href).is_none())
    }

    pub fn link(&self) -> Option<String> {
        self.href.as_deref().filter(|_| !self.off()).and_then(address)
    }

    pub fn only(&self) -> bool {
        self.look.has("icon_only") && self.icon.is_some()
    }

    pub fn named(&self) -> String {
        self.label.clone().unwrap_or_else(|| say(self.lang.as_deref(), BarWord::Menu).to_string())
    }

    pub fn wrap_classes(&self) -> &'static str {
        "ot-mb-e relative inline-flex shrink-0 [anchor-scope:--ot,--ot-me-p] [anchor-name:--ot]"
    }

    pub fn trigger_classes(&self) -> String {
        let tone = self.look.color.map(|color| color.tone().text).unwrap_or_default();
        let round = self.look.radius.map(Radius::class).unwrap_or_default();
        crate::tw(&cx(&["ot-mb-t", tone, round, self.look.tone_or(Color::Primary).focus]), self.trigger_class.as_deref())
    }

    pub fn menu(&mut self) -> Dropdown<N> {
        let from = &self.look;
        let words = from.words.iter().copied().filter(|word| Dropdown::<N>::WORDS.contains(word)).collect();
        let look = Look { words, size: from.size, sized: from.sized, radius: from.radius, ..Look::default() };
        Dropdown { look, panel_class: self.panel_class.take(), lang: self.lang.clone(), ..Dropdown::default() }
    }

    pub fn css(&self, menu: &Dropdown<N>, deep: bool) -> String {
        alone() + &menu.css(deep)
    }
}

impl<N> Menubar<N> {
    pub fn style(&self) -> Option<&'static str> {
        LOOK_NAMES.into_iter().find(|name| self.look.has(name))
    }

    fn paint(&self) -> Option<&'static str> {
        if self.look.has("plain") {
            return Some("ghost");
        }
        self.look.variant.map(|variant| match variant {
            Variant::Link => "ghost",
            other => other.name(),
        })
    }

    pub fn skin(&self) -> Option<&'static str> {
        match (self.style(), self.look.variant) {
            (Some(name), _) => Some(name).filter(|name| !["mac", "windows", "code"].contains(name)),
            (None, Some(Variant::Glass)) => Some("glass"),
            _ => None,
        }
    }

    pub fn full(&self) -> bool {
        self.look.has("full") || self.title.is_some() || self.look.has("search") || self.style() == Some("mac")
    }

    pub fn folds(&self, names: &[String]) -> bool {
        let shared = names.len() > 2 && (self.title.is_some() || self.look.has("search"));
        self.look.has("collapse") || (!self.look.has("scroll") && (shared || live::crowded(names)))
    }

    pub fn hears(&self) -> bool {
        self.look.has("letters") || self.look.has("live") || self.hotkey.is_some()
    }

    pub fn is_edited(&self) -> bool {
        self.edited.unwrap_or_else(|| self.look.has("edited"))
    }

    pub fn is_busy(&self) -> bool {
        self.busy.unwrap_or_else(|| self.look.has("busy"))
    }

    pub fn mirrored(&self) -> bool {
        crate::kit::menu::words::backward(self.lang.as_deref())
    }

    pub fn say(&self, which: BarWord) -> &'static str {
        say(self.lang.as_deref(), which)
    }

    pub fn class(&self, uid: &str) -> String {
        self.look.finish(&format!("ot-mb ot-mb-{uid}"))
    }

    pub fn marks(&self) -> [(&'static str, Option<String>); 5] {
        let paint = self.paint().map(String::from);
        [
            ("data-hue", Some(self.look.color.map_or("ink", hue).to_string())),
            ("data-paint", paint),
            ("data-look", self.style().map(String::from)),
            ("data-tint", (self.look.color.is_some() && !matches!(self.paint(), Some("solid" | "gradient"))).then(String::new)),
            ("data-full", self.full().then(String::new)),
        ]
    }

    pub fn css(&self, uid: &str, fold: bool, sheets: bool, deep: bool) -> String {
        let wants = Wants {
            id: uid.to_string(),
            hue: self.look.color.map_or("ink", hue),
            paint: self.paint(),
            look: self.style(),
            size: self.look.sized.then_some(self.look.size as usize),
            round: self.look.radius.map(|radius| radius as usize),
            fold,
            hears: self.hears(),
            finds: self.look.has("search"),
        };
        panel_css(false, sheets || fold, deep, self.skin()) + &sheet(&wants)
    }
}

#[macro_export]
macro_rules! menubar {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_mb!($o [] [] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start menubar Menubar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_mb {
    ([(search) $($o:tt)*] $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_mb!([$($o)*] [find] $rows $($n)*) };
    ([items $($o:tt)*] $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_mb!([$($o)*] $find [rows] $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_mb!([$($o)*] $($n)*) };
    ([] $find:tt $rows:tt $p:ident $a:tt) => { $crate::__mb_make!($find $rows $p $a) };
}

#[macro_export]
macro_rules! barmenu {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_mb_entry!($o [::core::option::Option::<State<bool>>::None] [] $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start barmenu Barmenu; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start barmenu Barmenu; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_mb_entry {
    ([{open $v:expr} $($o:tt)*] $open:tt $rows:tt $($n:tt)*) => { $crate::__weigh_mb_entry!([$($o)*] [::core::option::Option::Some($v)] $rows $($n)*) };
    ([items $($o:tt)*] $open:tt $rows:tt $($n:tt)*) => { $crate::__weigh_mb_entry!([$($o)*] $open [rows] $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_mb_entry!([$($o)*] $($n)*) };
    ([] [$open:expr] $rows:tt $p:ident [$($a:tt)*] $b:tt) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("barmenu", &__uid);
        let mut __feed: $crate::kit::Dropdown<Node> = ::core::default::Default::default();
        __feed.items = $p.items.take();
        __feed.onpick = $p.onpick.take();
        let mut __kids: ::std::vec::Vec<Node> = $crate::__menu_rows!($rows __feed __id $b);
        __kids.append(&mut $p.kids);
        $crate::__mb_entry!($p, __id, $open, __kids, $crate::__me_own!(false, [$($a)*]))
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mb_entry {
    ($p:ident, $id:expr, $open:expr, $kids:expr, $own:expr) => {{
        let __id: ::std::string::String = $id;
        let __open: ::core::option::Option<State<bool>> = $open;
        let __own: ::std::vec::Vec<::otttter::Attr> = $own;
        let __kids: ::std::vec::Vec<Node> = $kids;
        let __shown = __open.is_some_and(|__open| __open.get());
        let (__off, __only, __name, __class) = ($p.off(), $p.only(), $p.named(), $p.trigger_classes());
        let __letter = $p.letter.take();
        let __quiet = __only.then(|| __name.clone());
        let __icon = $crate::__icon!($p.icon.take(), "ot-mb-i");
        let __badge = $p.badge.take().map(|__badge| span![class: "ot-mb-n", __badge]);
        let __said = __name.clone();
        let __word = (!__only).then(|| span![class: "ot-mb-w", __said]);
        let __by = ::std::format!("{__id}-trigger");
        if let ::core::option::Option::Some(__href) = $p.link() {
            let __link = a![class: __class, id: __by.clone(), href: __href, role: "menuitem", aria-label: __quiet, __icon, __word, __badge];
            span![
                class: $p.wrap_classes(), role: "none", data-bar: __id, data-bar-by: __by, data-bar-word: __name, data-bar-key: __letter, data-bar-plain: "",
                tag!("style", $crate::kit::menubar::alone_css()),
                $crate::__pk_merge!(__link, __own),
            ]
        } else {
            let __menu = $p.menu();
            let __route = ::std::rc::Rc::new($crate::kit::menu::Route { stay: __menu.stays(), mirrored: __menu.mirrored(), ..::core::default::Default::default() });
            let __more = span![class: "ot-mb-c", aria-hidden: "true", markup($crate::icons::chevron_right().to_string())];
            let __trigger: Node = $p.trigger.take().unwrap_or_else(|| button![class: __class.clone(), "type": "button", aria-label: __quiet, disabled: __off, __icon, __word, __badge, __more]);
            let __way = ::std::rc::Rc::clone(&__route);
            let __show = ::std::format!("{__id}-show");
            let __press = __show.clone();
            let __arrows = move |__e: Event| {
                let __to = match __e.key.as_str() {
                    "ArrowDown" => __way.first(),
                    "ArrowUp" => __way.last(),
                    _ => ::core::option::Option::None,
                };
                if let ::core::option::Option::Some(__to) = __to {
                    let __press = __press.clone();
                    timer::after(0, move || ::otttter::functions::files::ask(&__press));
                    timer::after(40, move || page::focus(&__to));
                }
            };
            let __trigger = match __open {
                ::core::option::Option::Some(__open) => $crate::__aim!(__trigger, __class, [role: "menuitem", aria-haspopup: "menu", aria-expanded: __shown.to_string(), aria-controls: __id.clone(), onkeydown: __arrows, onclick: move |_| __open.set(!__open.get()),]),
                ::core::option::Option::None => $crate::__aim!(__trigger, __class, [role: "menuitem", "popovertarget": __id.clone(), aria-haspopup: "menu", onkeydown: __arrows,]),
            };
            let __trigger = ::core::option::Option::Some($crate::__fill!(__trigger, [id: __by.clone(),]));
            let __by = $crate::__id_in!(&__trigger).unwrap_or(__by);
            let __back = __by.clone();
            let __close: ::core::option::Option<::std::rc::Rc<dyn Fn()>> = match __open {
                ::core::option::Option::Some(__open) => ::core::option::Option::Some(::std::rc::Rc::new(move || {
                    __open.set(false);
                    page::focus(&__back);
                })),
                ::core::option::Option::None => ::core::option::Option::None,
            };
            let __target = __close.is_none().then(|| __id.clone());
            let __head = $p.header.take().map(|__own| div![class: __menu.header_classes(), __own]);
            let __foot = $p.footer.take().map(|__own| div![class: __menu.footer_classes(), __own]);
            let __long = $crate::__me_count!(&Node::Fragment(__kids.clone())) > $crate::kit::menu::MANY;
            let __list = div![
                class: "ot-me-l", id: ::std::format!("{__id}-list"), role: "menu", "tabindex": "-1", aria-label: __name.clone(),
                __long.then(|| $crate::__me_node!($crate::kit::menu::edge(true), ::std::vec::Vec::new())),
                __kids,
                i![class: "ot-me-h", aria-hidden: "true"],
                __long.then(|| $crate::__me_node!($crate::kit::menu::edge(false), ::std::vec::Vec::new())),
            ];
            let __inner = ::std::vec![Node::from(__head), __list, Node::from(__foot)];
            let __inner = $crate::__me_wire!(__inner, &__route, &__id, __target, __close, false);
            let __sheet = __menu.look.has("sheet").then_some("");
            let __panel = match __open {
                ::core::option::Option::Some(_) => {
                    let __to = __route.start().unwrap_or_default();
                    effect(__shown, move || if __shown { timer::after(20, move || page::focus(&__to)); });
                    div![id: __id.clone(), data-side: __menu.side(), data-fit: __menu.look.has("fit").then_some(""), data-sheet: __sheet, class: __menu.hang_classes(), data-open: __shown.to_string()]
                }
                ::core::option::Option::None => div![id: __id.clone(), data-side: __menu.side(), data-fit: __menu.look.has("fit").then_some(""), data-sheet: __sheet, class: __menu.float_classes(), "popover": "auto"],
            };
            let __panel = match $crate::__pk_merge!(__panel, __own) {
                Node::Element { tag, attrs, .. } => Node::Element { tag, attrs, children: ::std::vec![Node::from(__inner)] },
                __other => __other,
            };
            let __switch = |__on: bool| {
                let __name = ::std::format!("{__id}-{}", if __on { "show" } else { "hide" });
                match __open {
                    ::core::option::Option::Some(__open) => button![id: __name, "type": "button", hidden: true, "tabindex": "-1", onclick: move |_| if __open.get() != __on { __open.set(__on) }],
                    ::core::option::Option::None => button![id: __name, "type": "button", hidden: true, "tabindex": "-1", "popovertarget": __id.clone(), "popovertargetaction": if __on { "show" } else { "hide" }],
                }
            };
            span![
                class: $p.wrap_classes(), role: "none", data-bar: __id.clone(), data-bar-by: __by, data-bar-word: __name, data-bar-key: __letter,
                data-bar-off: __off.then_some(""), data-bar-bound: __open.is_some().then_some(""),
                __trigger,
                __shown.then(|| span![class: "fixed inset-0 z-[79]", aria-hidden: "true", onclick: move |_| if let ::core::option::Option::Some(__open) = __open { __open.set(false) }]),
                tag!("style", $p.css(&__menu, __route.deep.get())),
                __panel,
                span![hidden: true, onclick: move |_: Event| {}, __switch(true), __switch(false)],
            ]
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mb_rows {
    ([] $p:ident $id:ident) => { ::std::vec::Vec::<Node>::new() };
    ([rows] $p:ident $id:ident) => {{
        let __lang = $p.lang.clone();
        let mut __sizes: ::std::vec::Vec<usize> = ::std::vec::Vec::new();
        let mut __rows: ::std::vec::Vec<$crate::MenuRow> = ::std::vec::Vec::new();
        let mut __menus: ::std::vec::Vec<$crate::kit::Barmenu<Node>> = ::std::vec::Vec::new();
        for __set in $p.items.take().unwrap_or_default().0 {
            let (__menu, mut __mine) = __set.open::<Node>(__lang.as_ref());
            __sizes.push(__mine.len());
            __rows.append(&mut __mine);
            __menus.push(__menu);
        }
        let mut __feed: $crate::kit::Dropdown<Node> = ::core::default::Default::default();
        __feed.items = ::core::option::Option::Some($crate::MenuRows(__rows));
        __feed.onpick = $p.onpick.take();
        let mut __made = $crate::__menu_rows!([rows] __feed $id []).into_iter();
        __menus.into_iter().zip(__sizes).enumerate().map(|(__at, (mut __menu, __size))| {
            let __kids: ::std::vec::Vec<Node> = __made.by_ref().take(__size).collect();
            $crate::__mb_entry!(__menu, ::std::format!("{}-m{__at}", $id), ::core::option::Option::<State<bool>>::None, __kids, ::std::vec::Vec::new())
        }).collect::<::std::vec::Vec<Node>>()
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mb_find {
    ([] $p:ident $id:ident $line:ident) => { ::core::option::Option::<Node>::None };
    ([find] $p:ident $id:ident $line:ident) => {{
        let mut __seek: $crate::kit::Palette<Node> = ::core::default::Default::default();
        __seek.look.id = ::core::option::Option::Some(::std::format!("{}-find", $id));
        __seek.look.words.extend(["bar", "dense"]);
        __seek.look.color = $p.look.color;
        let __says = $p.placeholder.take().unwrap_or_else(|| $p.say($crate::kit::menubar::words::BarWord::Search).to_string());
        __seek.title = ::core::option::Option::Some(__says.clone());
        __seek.placeholder = ::core::option::Option::Some(__says);
        __seek.keys = $p.keys.take();
        __seek.remember = $p.remember.take();
        __seek.lang = $p.lang.clone();
        __seek.items = ::core::option::Option::Some($crate::CmdRows(::std::mem::take(&mut $line.finds)));
        __seek.onrun = ::core::option::Option::Some($crate::kit::cmd::ran(|__run: $crate::CmdRun| {
            timer::after(0, move || ::otttter::functions::files::ask(&__run.id));
        }));
        ::core::option::Option::Some(div![class: "ot-mb-find", $crate::command!(@view __seek [] [] [])])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __mb_make {
    ($find:tt $rows:tt $p:ident [$($a:tt)*]) => {{
        use $crate::kit::menubar::{live as __live, BarSpot as __BarSpot, BarWay as __BarWay, Rail as __Rail, Seat as __Seat};
        struct __Line {
            rail: ::std::rc::Rc<__Rail>,
            at: State<usize>,
            over: ::otttter::Keep<(usize, f64)>,
            awake: bool,
            apple: ::core::option::Option<bool>,
            letters: bool,
            fold: ::core::option::Option<::std::string::String>,
            skin: ::core::option::Option<&'static str>,
            deep: bool,
            sheets: bool,
            count: usize,
            chords: ::std::vec::Vec<($crate::kit::menu::Chord, ::std::string::String)>,
            finds: ::std::vec::Vec<$crate::CmdRow>,
        }
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::core::option::Option<::std::string::String> {
            attrs.iter().find(|__attr| __attr.name == name).and_then(|__attr| __attr.rendered()).map(|(_, __text)| __text)
        }
        fn __classed(node: &Node, name: &str) -> bool {
            ::core::matches!(node, Node::Element { attrs, .. } if __said(attrs, "class").is_some_and(|__class| __class.split_whitespace().any(|__one| __one == name)))
        }
        fn __text(node: &Node) -> ::std::string::String {
            match node {
                Node::Text(__text) => __text.to_string(),
                Node::Element { children, .. } => children.iter().map(__text).find(|__one| !__one.trim().is_empty()).unwrap_or_default(),
                Node::Fragment(__all) => __all.iter().map(__text).find(|__one| !__one.trim().is_empty()).unwrap_or_default(),
                _ => ::std::string::String::new(),
            }
        }
        fn __spots(node: &Node, out: &mut ::std::vec::Vec<__BarSpot>) {
            match node {
                Node::Element { attrs, children, .. } => match __said(attrs, "data-bar") {
                    ::core::option::Option::Some(__panel) => out.push(__BarSpot {
                        panel: __panel,
                        trigger: __said(attrs, "data-bar-by").unwrap_or_default(),
                        word: __said(attrs, "data-bar-word").unwrap_or_default(),
                        letter: __said(attrs, "data-bar-key").and_then(|__key| __key.trim().chars().next()),
                        off: __said(attrs, "data-bar-off").is_some(),
                        bound: __said(attrs, "data-bar-bound").is_some(),
                        plain: __said(attrs, "data-bar-plain").is_some(),
                    }),
                    ::core::option::Option::None => children.iter().for_each(|__one| __spots(__one, out)),
                },
                Node::Fragment(__all) => __all.iter().for_each(|__one| __spots(__one, out)),
                _ => {}
            }
        }
        fn __hear(name: &'static str, run: impl Fn(::otttter::Event) + 'static) -> ::otttter::Attr {
            ::otttter::Attr { name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(run)) }
        }
        fn __move(rail: &__Rail, from: usize, to: usize, open: bool) {
            let (::core::option::Option::Some(__old), ::core::option::Option::Some(__new)) = (rail.spots.get(from).cloned(), rail.spots.get(to).cloned()) else { return };
            page::focus(&__new.trigger);
            timer::after(0, move || {
                if from != to && (__old.bound || __new.plain || !open) {
                    ::otttter::functions::files::ask(&::std::format!("{}-hide", __old.panel));
                }
                if open && !__new.plain {
                    ::otttter::functions::files::ask(&::std::format!("{}-show", __new.panel));
                }
            });
        }
        fn __caps(node: Node, line: &__Line) -> Node {
            match node {
                Node::Element { tag: "kbd", attrs, children } => {
                    let __keys = $crate::kit::menubar::live::caps(&children.iter().map(__text).collect::<::std::string::String>(), line.apple);
                    Node::Element { tag: "kbd", attrs, children: ::std::vec![Node::from(__keys)] }
                }
                Node::Element { tag, attrs, children } => Node::Element { tag, attrs, children: children.into_iter().map(|__one| __caps(__one, line)).collect() },
                Node::Fragment(__all) => Node::Fragment(__all.into_iter().map(|__one| __caps(__one, line)).collect()),
                __other => __other,
            }
        }
        fn __found(node: &Node, tag_name: &str, class: &str) -> ::core::option::Option<::std::string::String> {
            match node {
                Node::Element { tag, .. } if *tag == tag_name && (class.is_empty() || __classed(node, class)) => ::core::option::Option::Some(__text(node)),
                Node::Element { children, .. } => children.iter().find_map(|__one| __found(__one, tag_name, class)),
                Node::Fragment(__all) => __all.iter().find_map(|__one| __found(__one, tag_name, class)),
                _ => ::core::option::Option::None,
            }
        }
        fn __row(node: Node, line: &mut __Line, at: usize, seat: __Seat, trail: &str) -> Node {
            let __keys = __found(&node, "kbd", "");
            let __name = __found(&node, "span", "ot-me-t").unwrap_or_default();
            let __red = __classed(&node, "ot-me-d");
            let Node::Element { tag, mut attrs, children } = node else { return node };
            let __seat = __Seat { opens: __said(&attrs, "aria-haspopup").is_some(), ..seat };
            let __ready = __said(&attrs, "disabled").is_none() && __said(&attrs, "aria-disabled").is_none();
            if let (::core::option::Option::Some(__id), true, false) = (__said(&attrs, "id"), __ready, __seat.opens) {
                line.chords.extend(__keys.as_deref().and_then(__live::chord).map(|__chord| (__chord, __id.clone())));
                let mut __find = $crate::cmdrow(__name).id(__id).group(trail);
                __find.keys = __keys;
                line.finds.push(if __red { __find.danger() } else { __find });
            }
            if let ::core::option::Option::Some(__attr) = attrs.iter_mut().find(|__attr| __attr.name == "keydown") {
                if let ::otttter::Value::Handler(__first) = __attr.value.clone() {
                    let __rail = ::std::rc::Rc::clone(&line.rail);
                    *__attr = __hear("keydown", move |__e: ::otttter::Event| match (__rail.within(at, &__e.key, __seat), __rail.spots.get(at)) {
                        (::core::option::Option::Some(__BarWay::To(__to)), _) => __move(&__rail, at, __to, true),
                        (::core::option::Option::Some(__BarWay::Out), ::core::option::Option::Some(__spot)) if !__spot.bound => page::focus(&__spot.trigger),
                        (::core::option::Option::Some(__BarWay::Leave), ::core::option::Option::Some(__spot)) => {
                            page::focus(&__spot.trigger);
                            ::otttter::functions::files::ask(&::std::format!("{}-hide", __spot.panel));
                        }
                        _ => __first.call(__e),
                    });
                }
            }
            let __closes = __said(&attrs, "popovertargetaction").as_deref() == ::core::option::Option::Some("hide");
            let children = children.into_iter().map(|__one| __caps(__one, line)).collect();
            let __made = Node::Element { tag, attrs, children };
            match line.fold.clone().filter(|_| __closes) {
                ::core::option::Option::Some(__fold) => $crate::__pk_merge!(__made, ::std::vec![__hear("click", move |_| {
                    let __fold = __fold.clone();
                    timer::after(0, move || ::otttter::functions::files::ask(&__fold));
                })]),
                ::core::option::Option::None => __made,
            }
        }
        fn __is_row(node: &Node) -> bool {
            ::core::matches!(node, Node::Element { attrs, .. } if __said(attrs, "role").is_some_and(|__role| __role.starts_with("menuitem"))) && !__classed(node, "ot-me-k")
        }
        fn __panel(node: Node, line: &mut __Line, at: usize, seat: __Seat, trail: &str) -> Node {
            if __is_row(&node) {
                return __row(node, line, at, seat, trail);
            }
            let __fly = __classed(&node, "ot-me-f");
            match node {
                Node::Element { tag, mut attrs, children } => {
                    let __trail = match __said(&attrs, "aria-label").filter(|_| __fly) {
                        ::core::option::Option::Some(__name) => ::std::format!("{trail} › {__name}"),
                        ::core::option::Option::None => trail.to_string(),
                    };
                    line.deep |= __fly;
                    let __quick = __said(&attrs, "data-group").as_deref() == ::core::option::Option::Some("quick");
                    attrs.retain(|__attr| __attr.name != "data-group");
                    let __base = __Seat { deep: seat.deep || __fly, opens: false, first: true, last: true };
                    let __able = |__one: &Node| __is_row(__one) && ::core::matches!(__one, Node::Element { attrs, .. } if __said(attrs, "id").is_some());
                    let __count = children.iter().filter(|__one| __able(__one)).count();
                    let mut __place = 0;
                    let children = children.into_iter().map(|__one| {
                        let mut __seat = __base;
                        if __quick && __able(&__one) {
                            __place += 1;
                            __seat = __Seat { first: __place == 1, last: __place == __count, ..__base };
                        }
                        __panel(__one, line, at, __seat, &__trail)
                    }).collect();
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(__all) => Node::Fragment(__all.into_iter().map(|__one| __panel(__one, line, at, seat, trail)).collect()),
                __other => __other,
            }
        }
        fn __trigger(node: Node, line: &__Line, at: usize) -> Node {
            let __spot = line.rail.spots[at].clone();
            let (__rail, __seen, __here) = (::std::rc::Rc::clone(&line.rail), line.at, line.rail.near(line.at.get()));
            let mut __more = ::std::vec![
                __hear("focus", move |_| if __seen.get() != at { __seen.set(at) }),
                __hear("keydown", move |__e: ::otttter::Event| if let ::core::option::Option::Some(__to) = __rail.on_bar(at, &__e.key, __e.ctrl || __e.meta || __e.alt) {
                    __move(&__rail, at, __to, false);
                }),
            ];
            if line.awake && at != __here {
                __more.push(::otttter::Attr::new("tabindex", "-1"));
            }
            if let ::core::option::Option::Some(__letter) = __spot.letter.filter(|_| line.awake) {
                __more.push(::otttter::Attr::new("aria-keyshortcuts", ::std::format!("Alt+{}", __letter.to_uppercase())));
            }
            fn __mark(node: Node, letter: char) -> Node {
                if __classed(&node, "ot-mb-w") {
                    if let (::core::option::Option::Some((__before, __one, __after)), Node::Element { tag, attrs, .. }) = ($crate::kit::menubar::live::split(&__text(&node), letter), &node) {
                        return Node::Element { tag: *tag, attrs: attrs.clone(), children: ::std::vec![Node::from(__before), u![__one], Node::from(__after)] };
                    }
                }
                match node {
                    Node::Element { tag, attrs, children } => Node::Element { tag, attrs, children: children.into_iter().map(|__one| __mark(__one, letter)).collect() },
                    Node::Fragment(__all) => Node::Fragment(__all.into_iter().map(|__one| __mark(__one, letter)).collect()),
                    __other => __other,
                }
            }
            let __node = $crate::__pk_merge!(node, __more);
            let __node = match __spot.letter {
                ::core::option::Option::Some(__letter) => __mark(__node, __letter),
                ::core::option::Option::None => __node,
            };
            let (__rail, __over) = (::std::rc::Rc::clone(&line.rail), line.over);
            match __node {
                Node::Element { tag, attrs, mut children } => {
                    children.push(i![class: "ot-mb-o", aria-hidden: "true", onpointermove: move |__e: Event| {
                        let __now = time::now();
                        if __e.pointer_type != "touch" && __live::entered(__over.get(), at, __now) {
                            __over.set((at, __now));
                            for __spot in __rail.spots.iter().enumerate().filter(|(__one, __spot)| *__one != at && (__spot.bound || __rail.spots[at].plain)).map(|(_, __spot)| ::std::format!("{}-hide", __spot.panel)) {
                                timer::after(0, move || ::otttter::functions::files::ask(&__spot));
                            }
                            __move(&__rail, at, at, true);
                        }
                    }]);
                    Node::Element { tag, attrs, children }
                }
                __other => __other,
            }
        }
        fn __entry(node: Node, line: &mut __Line) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if __said(&attrs, "data-bar").is_none() {
                        return Node::Element { tag, attrs, children: children.into_iter().map(|__one| __entry(__one, line)).collect() };
                    }
                    attrs.retain(|__attr| !__attr.name.starts_with("data-bar"));
                    let __at = line.count;
                    line.count += 1;
                    let __spot = line.rail.spots[__at].clone();
                    let mut __kids = ::std::vec::Vec::new();
                    for __one in children {
                        let __id = match &__one {
                            Node::Element { tag: "style", .. } => continue,
                            Node::Element { attrs, .. } => __said(attrs, "id").unwrap_or_default(),
                            _ => ::std::string::String::new(),
                        };
                        __kids.push(if __id == __spot.trigger {
                            __trigger(__one, line, __at)
                        } else if __id == __spot.panel {
                            let mut __made = __panel(__one, line, __at, __Seat::default(), &__spot.word);
                            if let Node::Element { attrs, .. } = &mut __made {
                                line.sheets |= attrs.iter().any(|__attr| __attr.name == "data-sheet" && __attr.rendered().is_some());
                                if line.fold.is_some() {
                                    attrs.retain(|__attr| __attr.name != "data-sheet");
                                    attrs.push(::otttter::Attr::new("data-sheet", ""));
                                }
                                let __class = __said(attrs, "class").unwrap_or_default();
                                if let (::core::option::Option::Some(__skin), ::core::option::Option::Some(__attr)) = (line.skin, attrs.iter_mut().find(|__attr| __attr.name == "class")) {
                                    *__attr = ::otttter::Attr::new("class", ::std::format!("{__class} ot-me-{__skin}"));
                                }
                            }
                            __made
                        } else {
                            __one
                        });
                    }
                    Node::Element { tag, attrs, children: __kids }
                }
                Node::Fragment(__all) => Node::Fragment(__all.into_iter().map(|__one| __entry(__one, line)).collect()),
                __other => __other,
            }
        }
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("menubar", &__uid);
        let __at: State<usize> = state(0);
        let __woken: State<(bool, ::core::option::Option<bool>)> = state((false, ::core::option::Option::None));
        let __over: ::otttter::Keep<(usize, f64)> = keep((usize::MAX, 0.0));
        let mut __kids: ::std::vec::Vec<Node> = $crate::__mb_rows!($rows $p __id);
        __kids.append(&mut $p.kids);
        let __kids = Node::Fragment(__kids);
        let mut __all: ::std::vec::Vec<__BarSpot> = ::std::vec::Vec::new();
        __spots(&__kids, &mut __all);
        let __given: ::std::vec::Vec<(::std::string::String, ::core::option::Option<char>)> = __all.iter().map(|__spot| (__spot.word.clone(), __spot.letter)).collect();
        let __letters = $p.look.has("letters") || __given.iter().any(|(_, __letter)| __letter.is_some());
        if __letters {
            $p.look.words.push("letters");
        }
        for (__spot, __letter) in __all.iter_mut().zip(__live::letters(&__given, __letters)) {
            __spot.letter = __letter;
        }
        let __names: ::std::vec::Vec<::std::string::String> = __given.into_iter().map(|(__name, _)| __name).collect();
        let __fold = $p.folds(&__names);
        let __row = ::std::format!("{__id}-row");
        let __shut = ::std::format!("{__row}-hide");
        let (__awake, __apple) = __woken.get();
        effect((), move || __woken.set((true, $crate::kit::menu::apple(&device::platform()))));
        let __rail = ::std::rc::Rc::new(__Rail { spots: __all, mirrored: $p.mirrored() });
        let mut __line = __Line {
            rail: ::std::rc::Rc::clone(&__rail), at: __at, over: __over, awake: __awake, apple: __apple, letters: __letters, fold: __fold.then(|| __shut.clone()), skin: $p.skin(),
            deep: false, sheets: false, count: 0, chords: ::std::vec::Vec::new(), finds: ::std::vec::Vec::new(),
        };
        let __kids = __entry(__kids, &mut __line);
        let __hears = $p.hears();
        let __typing: ::otttter::Keep<bool> = keep(false);
        let __hot = $p.hotkey.take().as_deref().and_then(__live::chord);
        let __known: ::otttter::Keep<::core::option::Option<::std::rc::Rc<(::std::rc::Rc<__Rail>, ::core::option::Option<$crate::kit::menu::Chord>, ::std::vec::Vec<($crate::kit::menu::Chord, ::std::string::String)>, bool, bool)>>> = keep(::core::option::Option::None);
        let __works = if $p.look.has("live") { ::std::mem::take(&mut __line.chords) } else { ::std::vec::Vec::new() };
        __known.set(::core::option::Option::Some(::std::rc::Rc::new((__rail, __hot, __works, __line.letters, $p.look.has("typing")))));
        effect_with_cleanup(__hears, move || {
            let __watch = __hears.then(|| window::watch_keys(move |__key| {
                let ::core::option::Option::Some(__now) = __known.get() else { return };
                let (__rail, __hot, __works, __letters, __always) = &*__now;
                if __key.repeat || (__typing.get() && !(*__always && (__key.ctrl != __key.meta) && !__key.alt)) {
                    return;
                }
                let __stroke = $crate::kit::menu::Stroke { key: __key.key, code: __key.code, ctrl: __key.ctrl, alt: __key.alt, shift: __key.shift, meta: __key.meta };
                let __here = __rail.near(__at.get());
                if __hot.as_ref().is_some_and(|__hot| __hot.hit(&__stroke)) {
                    __move(__rail, __here, __here, false);
                } else if let ::core::option::Option::Some(__to) = __rail.summon(&__stroke).filter(|_| *__letters) {
                    __move(__rail, __here, __to, true);
                } else if let ::core::option::Option::Some((_, __id)) = __works.iter().find(|(__chord, _)| __chord.hit(&__stroke)) {
                    let __id = __id.clone();
                    timer::after(0, move || ::otttter::functions::files::ask(&__id));
                }
            }));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let __css = $p.css(&__uid, __fold, __line.sheets, __line.deep);
        let __search = $crate::__mb_find!($find $p __id __line);
        let __label = $p.label.take().unwrap_or_else(|| $p.say($crate::kit::menubar::words::BarWord::Bar).into());
        let __class = $p.class(&__uid);
        let __title = $p.title.take().map(|__title| {
            let __edited = $p.is_edited().then(|| $p.say($crate::kit::menubar::words::BarWord::Edited));
            div![class: "ot-mb-title", b![__title], __edited.map(|__said| span![class: "ot-mb-dot", role: "img", aria-label: __said])]
        });
        let __busy = $p.is_busy().then(|| i![class: "ot-mb-spin", aria-hidden: "true"]);
        let __status = $p.status.take().map(|__said| span![class: "ot-mb-status", role: "status", __busy, __said]);
        let mut __root = div![
            class: __class, id: __id,
            tag!("style", __css),
            __hears.then(|| span![
                aria-hidden: "true",
                i![class: "ot-mb-eye", data-eye: "on", onanimationstart: move |_: Event| __typing.set(true)],
                i![class: "ot-mb-eye", data-eye: "off", onanimationstart: move |_: Event| __typing.set(false)],
            ]),
            ($p.style() == ::core::option::Option::Some("mac")).then(|| span![class: "ot-mb-dots", aria-hidden: "true", i![], i![], i![]]),
            $p.start.take().map(|__own| span![class: "ot-mb-side", __own]),
            __fold.then(|| button![
                class: "ot-mb-t ot-mb-burger", "type": "button", "popovertarget": __row.clone(), aria-haspopup: "menu",
                markup($crate::icons::menu().to_string()), span![$p.say($crate::kit::menubar::words::BarWord::Menu)],
            ]),
            div![
                class: "ot-mb-row", id: __row.clone(), role: "menubar", aria-orientation: "horizontal", aria-label: __label, data-fold: __fold.then_some(""), "popover": __fold.then_some("auto"),
                __kids,
                i![class: "ot-mb-g", aria-hidden: "true"],
            ],
            __fold.then(|| span![hidden: true, onclick: move |_: Event| {}, button![id: __shut, "type": "button", hidden: true, "tabindex": "-1", "popovertarget": __row, "popovertargetaction": "hide"]]),
            __title,
            __search,
            __status,
            $p.end.take().map(|__own| span![class: "ot-mb-side", data-end: "", __own]),
        ];
        if let Node::Element { attrs, .. } = &mut __root {
            attrs.extend($p.marks().into_iter().filter_map(|(__name, __value)| __value.map(|__value| ::otttter::Attr::new(__name, __value))));
        }
        $crate::__pk_merge!(__root, $crate::__me_own!(false, [$($a)*]))
    }};
}

pub fn alone_css() -> String {
    alone()
}
