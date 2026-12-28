use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::nav::accent;
use crate::{Look, Num, Radius, Variant};

pub mod draw;
pub mod item;
pub mod live;
pub mod words;

pub use draw::Slots;
pub use item::{tabitem, TabItem, TabItems, TabPick};
pub use live::{tie, Deed, Deeds, Lane, Mood, Tap, Tie};

use words::{word, DockWord};

pub const SKINS: [&str; 7] = ["glow", "neon", "aurora", "clay", "raised", "crystal", "terminal"];
const MARKS: [&str; 7] = ["pill", "fill", "line", "dot", "beam", "swell", "none"];
const MOVES: [&str; 5] = ["pop", "hop", "tilt", "flip", "none"];
const KIDS: &str = "[&_a]:min-h-14 [&_a]:min-w-0 [&_a]:flex-1 [&_a]:flex-col [&_a]:justify-center [&_a]:gap-1 [&_a]:rounded-xl [&_a]:px-1 [&_a]:py-1.5 [&_a]:text-[0.6875rem] [&_a]:leading-none [&_a]:font-medium [&_a]:hover:bg-transparent [&_a[aria-current]]:bg-transparent dark:[&_a]:hover:bg-transparent [&_a_svg]:size-6 [&_[data-icon]]:rounded-full [&_[data-icon]]:px-4 [&_[data-icon]]:py-1 [&_[data-icon]]:transition [&_a:hover_[data-icon]]:bg-stone-900/[0.05] dark:[&_a:hover_[data-icon]]:bg-white/[0.07] [&_a[aria-current]_[data-icon]]:bg-[color:var(--bt-kid,var(--o-a-soft))] [&_[data-badge]]:absolute [&_[data-badge]]:left-1/2 [&_[data-badge]]:top-1 [&_[data-badge]]:ml-2 [&_[data-badge]]:min-w-4 [&_[data-badge]]:bg-red-500 [&_[data-badge]]:px-1 [&_[data-badge]]:text-[0.625rem] [&_[data-badge]]:text-white [&_[data-badge]]:ring-2 [&_[data-badge]]:ring-white dark:[&_[data-badge]]:ring-stone-950";
const DARK_KIDS: &str = "[&_a]:text-stone-300 [&_a:hover]:text-white [&_a[aria-current]]:text-white";
const FLOAT: &str = "shadow-[0_20px_50px_-20px_rgba(0,0,0,0.4)]";
const RAIL: &str = "md:inset-y-0 md:left-0 md:right-auto md:bottom-0 md:mx-0 md:w-20 md:border-r md:border-t-0 md:pb-0";
const FLOAT_RAIL: &str = "md:inset-y-3 md:left-3 md:right-auto md:bottom-3 md:mx-0 md:w-20";

props! {
    Tabbar [
        "always", "floating", "dock", "rail", "hide", "shrink", "typing", "numbers", "hold", "haptic", "sound", "to_top",
        "glow", "neon", "aurora", "clay", "raised", "crystal", "terminal",
    ] {
        label: String,
        list_class: String,
        item_class: String,
        items: TabItems,
        action: TabItem,
        actions: TabItems,
        beside: TabItem,
        above: N,
        max: Num,
        more: String,
        mark: String,
        labels: String,
        animate: String,
        remember: String,
        away: bool,
        lang: String,
        onpick: Tell,
    }
}

pub struct Kit {
    pub uid: String,
    pub id: String,
    pub items: Vec<TabItem>,
    pub ids: Vec<String>,
    pub action: Option<TabItem>,
    pub actions: Vec<TabItem>,
    pub beside: Option<TabItem>,
    pub remember: Option<String>,
    tied: bool,
    live: bool,
    look: Look,
    max: usize,
    more: Option<String>,
    mark: Option<String>,
    labels: Option<String>,
    animate: Option<String>,
    label: Option<String>,
    list_class: Option<String>,
    item_class: Option<String>,
    away: bool,
    lang: Option<String>,
    onpick: Option<Tell>,
}

impl Kit {
    pub fn new<N>(p: &mut Tabbar<N>, uid: &str, tied: bool, live: bool) -> Kit {
        let look = p.look.clone();
        let items = p.items.take().unwrap_or_default().0;
        let actions = p.actions.take().unwrap_or_default().0;
        let more = p.more.take();
        let named = || tabitem(more.clone().unwrap_or_else(|| word(p.lang.as_deref(), DockWord::More).to_string()));
        let action = p.action.take().or_else(|| (!actions.is_empty()).then(named));
        Kit {
            uid: uid.into(),
            id: look.id_with("tabbar", uid),
            ids: items.iter().map(|item| item.id.clone()).collect(),
            items,
            action,
            actions,
            beside: p.beside.take(),
            remember: p.remember.take().filter(|_| live),
            tied,
            live,
            max: p.max.take().map(Num::get).filter(|max| *max >= 2.0).map_or(usize::MAX, |max| max as usize),
            more,
            mark: p.mark.take(),
            labels: p.labels.take(),
            animate: p.animate.take(),
            label: p.label.take(),
            list_class: p.list_class.take(),
            item_class: p.item_class.take(),
            away: p.away == Some(true),
            lang: p.lang.take(),
            onpick: p.onpick.take(),
            look,
        }
    }

    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn folds(&self) -> bool {
        self.items.len() > self.max
    }

    pub fn shown(&self) -> usize {
        if self.folds() {
            self.max - 1
        } else {
            self.items.len()
        }
    }

    pub fn tab_id(&self, lane: Lane, at: usize) -> String {
        let lane = match lane {
            Lane::Row => "tab".to_string(),
            Lane::Side => "side".to_string(),
            Lane::Go => "go".to_string(),
            Lane::Fan => "act".to_string(),
            Lane::Hold(of) => format!("hold{of}"),
        };
        format!("{}-{lane}-{at}", self.id)
    }

    pub fn more_id(&self) -> String {
        format!("{}-more", self.id)
    }

    pub fn sheet_id(&self) -> String {
        format!("{}-sheet", self.id)
    }

    pub fn fan_id(&self) -> String {
        format!("{}-fan", self.id)
    }

    pub fn hold_id(&self, at: usize) -> String {
        format!("{}-held-{at}", self.id)
    }

    pub fn mirrored(&self) -> bool {
        crate::kit::menu::words::backward(self.lang.as_deref())
    }

    pub fn follows(&self) -> bool {
        self.live && (self.has("hide") || self.has("shrink"))
    }

    pub fn counts(&self) -> bool {
        self.live && self.has("numbers")
    }

    pub fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }

    fn say(&self, which: DockWord) -> &'static str {
        word(self.lang.as_deref(), which)
    }

    fn holds(&self, item: &TabItem) -> bool {
        self.live && self.has("hold") && !item.hold.is_empty() && !item.silent()
    }

    fn docked(&self) -> bool {
        self.has("dock")
    }

    fn floats(&self) -> bool {
        self.has("floating") || self.beside.is_some()
    }

    pub fn labels(&self) -> &'static str {
        match self.labels.as_deref() {
            Some("none" | "never") => "none",
            _ if self.docked() => "none",
            Some("active") => "active",
            Some("beside") => "beside",
            _ => "all",
        }
    }

    pub fn mark(&self) -> &'static str {
        let known = self.mark.as_deref().and_then(|name| MARKS.into_iter().find(|mark| *mark == name));
        match known {
            Some("swell" | "beam" | "line") if self.has("rail") || self.docked() => "fill",
            Some("pill") if self.labels() == "beside" => "fill",
            Some(mark) => mark,
            None if self.docked() => "dot",
            None if self.labels() == "beside" => "fill",
            None => "pill",
        }
    }

    fn motion(&self) -> &'static str {
        self.animate.as_deref().and_then(|name| MOVES.into_iter().find(|known| *known == name)).unwrap_or("pop")
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn dark(&self) -> bool {
        matches!(self.skin(), Some("neon" | "terminal"))
    }

    fn paint(&self) -> &'static str {
        match self.look.variant {
            Some(Variant::Solid) => "solid",
            Some(Variant::Gradient) => "gradient",
            Some(Variant::Soft) => "soft",
            Some(Variant::Outline | Variant::Dashed) => "outline",
            Some(Variant::Ghost | Variant::Link) => "ghost",
            _ => "glass",
        }
    }

    fn corners(&self) -> &'static str {
        let Some(radius) = self.look.radius else { return if self.has("terminal") && (self.floats() || self.docked()) { "rounded" } else { "" } };
        if self.floats() || self.docked() {
            radius.pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-full"])
        } else {
            radius.pick(["rounded-t-none", "rounded-t-lg", "rounded-t-xl", "rounded-t-2xl", "rounded-t-3xl", "rounded-t-[2rem]"])
        }
    }

    fn class(&self) -> String {
        let low = "bottom-[calc(0.75rem+env(safe-area-inset-bottom))]";
        let floats = self.floats() || self.docked();
        let place = match (self.docked(), self.beside.is_some(), self.has("floating")) {
            (true, ..) => cx(&["fixed inset-x-3 z-40 mx-auto w-fit max-w-[calc(100%-1.5rem)] rounded-[1.375rem] border", low]),
            (_, true, _) => cx(&["fixed left-3 right-[4.75rem] z-40 mx-auto max-w-md rounded-3xl border", low]),
            (_, _, true) => cx(&["fixed inset-x-3 z-40 mx-auto max-w-md rounded-3xl border", low]),
            _ => "fixed inset-x-0 bottom-0 z-40 border-t pb-[env(safe-area-inset-bottom)]".to_string(),
        };
        let rail = match (self.has("rail") && !self.docked(), floats) {
            (true, true) => FLOAT_RAIL,
            (true, false) => RAIL,
            _ => "",
        };
        let line = "border-stone-900/10 dark:border-white/10";
        let paint = match (self.skin().is_some(), self.paint()) {
            (true, _) => String::new(),
            (_, "solid") => "border-transparent bg-[color:var(--o-a-ink)]".to_string(),
            (_, "gradient" | "ghost") => "border-transparent".to_string(),
            (_, "outline") => cx(&[line, "bg-white dark:bg-stone-950", if self.look.variant == Some(Variant::Dashed) { "border-dashed" } else { "" }]),
            _ if self.mark() == "swell" => cx(&[line, "bg-white dark:bg-stone-900"]),
            _ => cx(&[line, "bg-white/85 backdrop-blur-xl backdrop-saturate-150", if floats { "dark:bg-stone-900/85" } else { "dark:bg-stone-950/85" }]),
        };
        let shade = if floats && self.skin().is_none() && !matches!(self.paint(), "outline" | "ghost") { FLOAT } else { "" };
        let small = if floats && !self.docked() && self.has("shrink") { "data-[away=shrink]:max-w-[19rem]" } else { "" };
        let stays = self.has("always") || self.docked() || self.has("rail");
        let night = if self.dark() { "[--bt-d:100%]" } else { "[--bt-d:0%] dark:[--bt-d:100%]" };
        self.look.finish(&cx(&["ot-bt", &format!("ot-bt-{}", self.uid), night, &place, rail, &paint, shade, small, self.corners(), if stays { "" } else { "md:hidden" }, accent(self.look.color)]))
    }

    fn list_classes(&self, kids: bool) -> String {
        let flow = if self.docked() {
            "ot-bt-row flex items-end justify-center gap-1 p-2"
        } else if self.has("rail") {
            "ot-bt-row mx-auto flex max-w-lg items-stretch gap-1 px-2 py-1.5 md:h-full md:max-w-none md:flex-col md:justify-start md:gap-2 md:py-4"
        } else if self.mark() == "swell" && self.floats() && !matches!(self.look.radius, Some(Radius::None)) {
            "ot-bt-row mx-auto flex max-w-lg items-stretch gap-1 px-6 py-1.5"
        } else {
            "ot-bt-row mx-auto flex max-w-lg items-stretch gap-1 px-2 py-1.5"
        };
        let own = if kids { KIDS } else { "" };
        let night = if kids && self.dark() { DARK_KIDS } else { "" };
        crate::tw(&cx(&[flow, own, night]), self.list_class.as_deref())
    }
}

#[macro_export]
macro_rules! tabbar {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_tabbar!([$($o)*] $p $a $b) };
    ($($t:tt)*) => { $crate::__go!(@start tabbar Tabbar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_tabbar {
    ([] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) false) };
    ([$($o:tt)*] $p:ident $a:tt [$b:expr]) => {{
        let __bound = $b;
        $crate::__tabbar_run!($p $a (::core::option::Option::Some($crate::kit::dock::tie(move || __bound.get(), move |__new| __bound.set(__new)))) true)
    }};
    ([onpick $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([remember $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(hide) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(shrink) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(numbers) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(hold) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(haptic) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(sound) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([(to_top) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabbar_run!($p $a (::core::option::Option::None) true) };
    ([$x:tt $($o:tt)*] $p:ident $a:tt []) => { $crate::__weigh_tabbar!([$($o)*] $p $a []) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tabbar_run {
    ($p:ident [$($a:tt)*] ($tie:expr) $live:tt) => {{
        type __Deed = $crate::kit::dock::Deed;
        type __Mood = $crate::kit::dock::Mood;
        type __Tap = $crate::kit::dock::Tap;
        struct __Run {
            kit: $crate::kit::dock::Kit,
            mood: ::core::option::Option<State<__Mood>>,
            tie: ::core::option::Option<$crate::kit::dock::Tie>,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &__Deed, tap: &__Tap) {
            let __before = run.mood.map(|__mood| __mood.get()).unwrap_or_default();
            let mut __mood = __before.clone();
            let __now = run.tie.as_ref().and_then(|__tie| (__tie.read)(&run.kit.ids));
            let __out = run.kit.act(&mut __mood, __now, deed, tap);
            if let ::core::option::Option::Some(__held) = run.mood.filter(|_| __mood != __before) {
                __held.set(__mood);
            }
            if let (::core::option::Option::Some(__tie), ::core::option::Option::Some(__at)) = (&run.tie, __out.at.filter(|__at| __now != ::core::option::Option::Some(*__at))) {
                (__tie.write)(__at, &run.kit.ids[__at]);
            }
            if let (::core::option::Option::Some(__name), ::core::option::Option::Some(__id)) = (&run.kit.remember, &__out.keep) {
                storage::local::set(__name, __id);
            }
            let (__haptic, __sound) = run.kit.feels();
            if __haptic && __out.buzz {
                vibrate::pulse(10);
            }
            if let ::core::option::Option::Some(__tone) = __out.tone.filter(|_| __sound) {
                audio::play(&audio::Tone { frequency: __tone, milliseconds: 40, volume: 0.06, ..::core::default::Default::default() });
            }
            if __out.top {
                page::scroll_to_top(page::Scroll::Smooth);
            }
            if let ::core::option::Option::Some(__id) = __out.focus {
                page::focus(&__id);
            }
            for __id in __out.click {
                timer::after(0, move || ::otttter::functions::files::ask(&__id));
            }
            for (__wait, __next) in __out.later {
                let __mine = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || __go(&__mine, &__next, &::core::default::Default::default()));
            }
            for __call in __out.calls {
                __call();
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part
                .attrs
                .into_iter()
                .map(|(__name, __value)| ::otttter::Attr { name: __name, value: if ::core::matches!(__name, "hidden" | "autofocus") { ::otttter::Value::Bool(true) } else { ::otttter::Value::Text(__value) } })
                .collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Dock(__deed) = __act {
                    let __mine = ::std::rc::Rc::clone(run);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __go(&__mine, &__deed, &__Tap { button: __e.button, command: __e.ctrl || __e.meta || __e.shift, alt: __e.alt, repeat: __e.repeat, key: __e.key, code: __e.code, y: __e.scroll_top });
                    })) });
                }
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, ::std::mem::take(own));
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __show(mut p: $crate::kit::Tabbar<Node>, tie: ::core::option::Option<$crate::kit::dock::Tie>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __slots = $crate::kit::dock::Slots { kids: ::std::mem::take(&mut p.kids), above: p.above.take() };
            let __kit = $crate::kit::dock::Kit::new(&mut p, &__uid, tie.is_some(), $live);
            let __mood = $crate::__tabbar_mood!($live);
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, tie });
            $crate::__tabbar_wake!($live __run);
            let __now = __run.tie.as_ref().and_then(|__tie| (__tie.read)(&__run.kit.ids));
            let __seen = __run.mood.map(|__mood| __mood.get()).unwrap_or_default();
            let __part = __run.kit.draw(&__seen, __now, __slots);
            __node(__part, &__run, &mut own)
        }
        let __tie: ::core::option::Option<$crate::kit::dock::Tie> = $tie;
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __show($p, __tie, __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tabbar_mood {
    (false) => { ::core::option::Option::None };
    (true) => {{
        let __own: State<__Mood> = state(::core::default::Default::default());
        ::core::option::Option::Some(__own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tabbar_wake {
    (false $run:ident) => {};
    (true $run:ident) => {
        let __newest = keep(::std::rc::Rc::clone(&$run));
        __newest.set(::std::rc::Rc::clone(&$run));
        let (__follows, __counts) = ($run.kit.follows(), $run.kit.counts());
        effect_with_cleanup(__follows, move || {
            let __watch = __follows.then(|| window::watch_scroll(move |__at| __go(&__newest.get(), &__Deed::Scroll, &__Tap { y: __at.y, ..::core::default::Default::default() })));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        effect_with_cleanup(__counts, move || {
            let __watch = __counts.then(|| window::watch_keys(move |__key| {
                __go(&__newest.get(), &__Deed::Digit, &__Tap { command: __key.ctrl || __key.meta || __key.shift, alt: __key.alt, repeat: __key.repeat, key: __key.key, code: __key.code, ..::core::default::Default::default() });
            }));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let __name = $run.kit.remember.clone();
        effect((), move || if let ::core::option::Option::Some(__id) = __name.and_then(|__name| storage::local::get(&__name)) {
            __go(&__newest.get(), &__Deed::Recall(__id), &::core::default::Default::default());
        });
    };
}
