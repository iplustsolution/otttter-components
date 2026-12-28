use crate::kit::cx;
use crate::kit::dock::{tabitem, TabItem, TabItems};
use crate::kit::entry::Tell;
use crate::kit::nav::accent;
use crate::kit::sect::Run;
use crate::{Color, Look, Num, Strs, Variant};

pub mod draw;
pub mod live;
pub mod words;

pub use draw::Slots;
pub use live::{Deed, Deeds, Mood, Tap};

pub const SKINS: [&str; 7] = ["glow", "neon", "aurora", "clay", "raised", "crystal", "terminal"];
const MARKS: [&str; 5] = ["fill", "line", "dot", "beam", "none"];
const MOVES: [&str; 8] = ["fade", "slide", "rise", "zoom", "blur", "flip", "wipe", "none"];

props! {
    Tabs [
        "line", "pills", "boxed", "folder", "vertical", "full", "wrap", "steady", "arrows", "sticky", "icons", "compact", "stacked",
        "closable", "swipe", "numbers", "haptic", "sound",
        "glow", "neon", "aurora", "clay", "raised", "crystal", "terminal",
    ] {
        labels: Strs,
        items: TabItems,
        value: Num,
        label: String,
        side: String,
        align: String,
        mark: String,
        animate: String,
        autoplay: Num,
        remember: String,
        address: String,
        add: String,
        start: N,
        end: N,
        lang: String,
        onpick: Tell,
        onclose: Tell,
        onadd: Run,
        list_class: String,
        tab_class: String,
        panel_class: String,
    }
}

pub struct Kit {
    pub uid: String,
    pub id: String,
    pub items: Vec<TabItem>,
    pub ids: Vec<String>,
    pub remember: Option<String>,
    pub address: Option<String>,
    tied: bool,
    live: bool,
    look: Look,
    value: usize,
    every: f64,
    label: Option<String>,
    side: Option<String>,
    align: Option<String>,
    mark: Option<String>,
    animate: Option<String>,
    add: Option<String>,
    lang: Option<String>,
    onpick: Option<Tell>,
    onclose: Option<Tell>,
    onadd: Option<Run>,
    list_class: Option<String>,
    tab_class: Option<String>,
    panel_class: Option<String>,
}

impl Kit {
    pub fn new<N>(p: &mut Tabs<N>, uid: &str, tied: bool, live: bool) -> Kit {
        let look = p.look.clone();
        let labels = p.labels.take().unwrap_or_default();
        let mut items = p.items.take().unwrap_or_default().0;
        if items.is_empty() {
            items = labels.iter().map(|label| tabitem(label.to_string())).collect();
        }
        for at in items.len()..p.kids.len() {
            items.push(tabitem(format!("Tab {}", at + 1)));
        }
        for at in 1..items.len() {
            if items[..at].iter().any(|item| item.id == items[at].id) {
                items[at].id = format!("{}-{}", items[at].id, at + 1);
            }
        }
        Kit {
            uid: uid.into(),
            id: look.id_with("tabs", uid),
            ids: items.iter().map(|item| item.id.clone()).collect(),
            items,
            remember: p.remember.take().filter(|_| live),
            address: p.address.take().filter(|name| live && !name.is_empty()),
            tied,
            live,
            value: p.value.take().map_or(0, |value| value.get().max(0.0).round() as usize),
            every: p.autoplay.take().map(Num::get).filter(|every| live && every.is_finite() && *every > 0.0).unwrap_or(0.0),
            label: p.label.take(),
            side: p.side.take(),
            align: p.align.take(),
            mark: p.mark.take(),
            animate: p.animate.take(),
            add: p.add.take(),
            lang: p.lang.take(),
            onpick: p.onpick.take(),
            onclose: p.onclose.take(),
            onadd: p.onadd.take(),
            list_class: p.list_class.take(),
            tab_class: p.tab_class.take(),
            panel_class: p.panel_class.take(),
            look,
        }
    }

    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn input_id(&self, at: usize) -> String {
        format!("{}-pick-{at}", self.id)
    }

    pub fn panel_id(&self, at: usize) -> String {
        format!("{}-panel-{at}", self.id)
    }

    pub fn counts(&self) -> bool {
        self.live && self.has("numbers")
    }

    pub fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }

    fn mirrored(&self) -> bool {
        crate::kit::menu::words::backward(self.lang.as_deref())
    }

    fn travels(&self) -> bool {
        !self.items.is_empty() && self.items.iter().all(|item| item.href.is_some())
    }

    fn closes(&self) -> bool {
        self.live && self.has("closable")
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn colored(&self) -> bool {
        self.look.color.is_some_and(|color| color != Color::Default)
    }

    fn style(&self) -> &'static str {
        if self.has("folder") {
            return "folder";
        }
        if self.has("pills") {
            return "pills";
        }
        if self.has("boxed") {
            return "boxed";
        }
        if self.has("line") {
            return "line";
        }
        match self.look.variant {
            Some(Variant::Soft) => "pills",
            Some(Variant::Solid | Variant::Gradient) => "boxed",
            Some(Variant::Outline | Variant::Dashed) => "outline",
            Some(Variant::Glass) => "glass",
            Some(Variant::Ghost | Variant::Link) => "ghost",
            _ if self.skin().is_some() => "boxed",
            _ => "line",
        }
    }

    fn mark(&self) -> &'static str {
        let known = self.mark.as_deref().and_then(|name| MARKS.into_iter().find(|mark| *mark == name));
        known.unwrap_or(match self.style() {
            "line" => "line",
            "ghost" => "none",
            _ => "fill",
        })
    }

    fn motion(&self) -> &'static str {
        self.animate.as_deref().and_then(|name| MOVES.into_iter().find(|known| *known == name)).unwrap_or("fade")
    }

    fn side(&self) -> &'static str {
        match self.side.as_deref() {
            Some("bottom") => "bottom",
            Some("right" | "end") => "right",
            Some("left" | "start") => "left",
            _ if self.has("vertical") => "left",
            _ => "top",
        }
    }

    fn words(&self) -> &'static str {
        if self.has("icons") {
            "icons"
        } else if self.has("compact") {
            "compact"
        } else if self.has("stacked") {
            "stacked"
        } else {
            "beside"
        }
    }

    fn class(&self) -> String {
        self.look.finish(&cx(&["ot-ix", &format!("ot-ix-{}", self.uid), accent(self.look.color)]))
    }
}

#[macro_export]
macro_rules! tabs {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_tabs!([$($o)*] $p $a $b) };
    ($($t:tt)*) => { $crate::__go!(@start tabs Tabs; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_tabs {
    ([] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) false) };
    ([$($o:tt)*] $p:ident $a:tt [$b:expr]) => {{
        let __bound = $b;
        $crate::__tabs_run!($p $a (::core::option::Option::Some($crate::kit::dock::tie(move || __bound.get(), move |__new| __bound.set(__new)))) true)
    }};
    ([onpick $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([onclose $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([onadd $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([remember $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([address $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([autoplay $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([(closable) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([(swipe) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([(numbers) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([(haptic) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([(sound) $($o:tt)*] $p:ident $a:tt []) => { $crate::__tabs_run!($p $a (::core::option::Option::None) true) };
    ([$x:tt $($o:tt)*] $p:ident $a:tt []) => { $crate::__weigh_tabs!([$($o)*] $p $a []) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tabs_run {
    ($p:ident [$($a:tt)*] ($tie:expr) $live:tt) => {{
        type __Deed = $crate::kit::tabs::Deed;
        type __Mood = $crate::kit::tabs::Mood;
        type __Tap = $crate::kit::tabs::Tap;
        struct __Run {
            kit: $crate::kit::tabs::Kit,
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
            for __call in __out.calls {
                __call();
            }
            if let (::core::option::Option::Some(__tie), ::core::option::Option::Some((__at, __id))) = (&run.tie, &__out.at) {
                (__tie.write)(*__at, __id);
            }
            if let ::core::option::Option::Some(__id) = &__out.keep {
                if let ::core::option::Option::Some(__name) = &run.kit.remember {
                    storage::local::set(__name, __id);
                }
                if let ::core::option::Option::Some(__name) = &run.kit.address {
                    navigate::replace(&$crate::kit::tabs::live::placed(&navigate::search(), &navigate::hash(), __name, __id));
                }
            }
            let (__haptic, __sound) = run.kit.feels();
            if __haptic && __out.tone.is_some() {
                vibrate::pulse(10);
            }
            if let ::core::option::Option::Some(__tone) = __out.tone.filter(|_| __sound) {
                audio::play(&audio::Tone { frequency: __tone, milliseconds: 40, volume: 0.06, ..::core::default::Default::default() });
            }
            if let ::core::option::Option::Some(__id) = __out.click {
                timer::after(0, move || {
                    page::focus(&__id);
                    ::otttter::functions::files::ask(&__id);
                });
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part
                .attrs
                .into_iter()
                .map(|(__name, __value)| ::otttter::Attr { name: __name, value: if ::core::matches!(__name, "checked" | "disabled") { ::otttter::Value::Bool(__value != "false") } else { ::otttter::Value::Text(__value) } })
                .collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Tabs(__deed) = __act {
                    let __mine = ::std::rc::Rc::clone(run);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __go(&__mine, &__deed, &__Tap { command: __e.ctrl || __e.meta || __e.shift, alt: __e.alt, repeat: __e.repeat, mouse: __e.pointer_type == "mouse", key: __e.key, code: __e.code, x: __e.x, y: __e.y });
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
        fn __show(mut p: $crate::kit::Tabs<Node>, tie: ::core::option::Option<$crate::kit::dock::Tie>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __kit = $crate::kit::tabs::Kit::new(&mut p, &__uid, tie.is_some(), $live);
            let __slots = $crate::kit::tabs::Slots { kids: ::std::mem::take(&mut p.kids), start: p.start.take(), end: p.end.take() };
            let __mood = $crate::__tabs_mood!($live);
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, tie });
            $crate::__tabs_wake!($live __run);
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
macro_rules! __tabs_mood {
    (false) => { ::core::option::Option::None };
    (true) => {{
        let __own: State<__Mood> = state(::core::default::Default::default());
        ::core::option::Option::Some(__own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tabs_wake {
    (false $run:ident) => {};
    (true $run:ident) => {
        let __newest = keep(::std::rc::Rc::clone(&$run));
        __newest.set(::std::rc::Rc::clone(&$run));
        let __counts = $run.kit.counts();
        effect_with_cleanup(__counts, move || {
            let __watch = __counts.then(|| window::watch_keys(move |__key| {
                __go(&__newest.get(), &__Deed::Digit, &__Tap { command: __key.ctrl || __key.meta || __key.shift, alt: __key.alt, repeat: __key.repeat, key: __key.key, code: __key.code, ..::core::default::Default::default() });
            }));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        let (__name, __query) = ($run.kit.remember.clone(), $run.kit.address.clone());
        effect((), move || {
            let __asked = __query.and_then(|__query| navigate::param(&__query)).filter(|__id| !__id.is_empty());
            if let ::core::option::Option::Some(__id) = __asked.or_else(|| __name.and_then(|__name| storage::local::get(&__name))) {
                __go(&__newest.get(), &__Deed::Recall(__id), &::core::default::Default::default());
            }
        });
    };
}
