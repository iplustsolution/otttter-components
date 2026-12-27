use super::Part;
use crate::kit::entry::Tell;
use crate::kit::sect::Run;
use crate::{Num, Strs};

mod draw;
pub mod live;
pub mod rows;
pub mod sets;
pub mod words;

pub use draw::Seats;
pub use live::{changer, Changer, Deed, Kit, Mood, Out, Wish};
pub use rows::{kbdmap, kbdrow, KbdMap, KbdMaps, KbdRow, KbdRows, Kept};
pub use sets::kbdset;
pub use words::KbdWords;

use words::Voice;

pub const SOON: u32 = 16;
pub const SKINS: [&str; 6] = ["glass", "terminal", "neon", "paper", "mech", "clay"];

props! {
    Kbdhelp [
        "center", "top", "blur", "drawer", "left", "right", "popover", "inline", "bar", "float", "board", "tabs", "systems", "dense", "divided", "bare",
        "live", "search", "edit", "practice", "hold", "hints", "guide", "counts", "share", "print",
        "glass", "terminal", "neon", "paper", "mech", "clay",
    ] {
        title: String,
        text: String,
        keys: crate::Rows,
        rows: KbdRows,
        trigger: N,
        trigger_class: String,
        panel_class: String,
        key_class: String,
        hotkey: String,
        hold: String,
        scope: Strs,
        columns: Num,
        level: Num,
        timeout: Num,
        lang: String,
        words: KbdWords,
        system: String,
        board: String,
        layout: String,
        search: String,
        empty: String,
        maps: KbdMaps,
        remember: String,
        back: String,
        onrun: Tell,
        onchange: Changer,
        onopen: Run,
        onclose: Tell,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Dialog,
    Drawer,
    Popover,
    Inline,
    Bar,
}

impl Shape {
    pub fn hangs(self) -> bool {
        matches!(self, Shape::Dialog | Shape::Drawer | Shape::Popover)
    }

    pub fn name(self) -> &'static str {
        match self {
            Shape::Dialog => "dialog",
            Shape::Drawer => "drawer",
            Shape::Popover => "popover",
            Shape::Inline => "inline",
            Shape::Bar => "bar",
        }
    }
}

impl<N> Kbdhelp<N> {
    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn searches(&self) -> bool {
        self.has("search") || self.search.is_some()
    }

    pub fn board_name(&self) -> Option<&str> {
        self.board.as_deref().or(self.has("board").then_some("mac")).filter(|name| !name.trim().is_empty())
    }

    pub fn shape(&self) -> Shape {
        if self.has("inline") {
            Shape::Inline
        } else if self.has("bar") {
            Shape::Bar
        } else if self.has("drawer") {
            Shape::Drawer
        } else if self.has("popover") {
            Shape::Popover
        } else {
            Shape::Dialog
        }
    }

    pub fn wants_trigger(&self, bound: bool) -> bool {
        self.shape().hangs() && !bound
    }

    pub fn trigger_word(&self) -> String {
        Voice::new(self.lang.as_deref(), self.words.clone()).say(words::Word::Open)
    }

    pub fn trigger_key(&self, rich: bool) -> Option<String> {
        rich.then(|| self.hotkey.clone().unwrap_or_else(|| "?".into())).filter(|key| !key.trim().is_empty() && key.chars().count() < 3)
    }
}

pub fn kit<N>(p: Kbdhelp<N>, uid: &str, rich: bool) -> (Kit, Seats<N>) {
    let seats = Seats { trigger: p.trigger, kids: p.kids };
    let mut p: Kbdhelp<()> = Kbdhelp {
        look: p.look,
        kids: Vec::new(),
        trigger: None,
        title: p.title,
        text: p.text,
        keys: p.keys,
        rows: p.rows,
        trigger_class: p.trigger_class,
        panel_class: p.panel_class,
        key_class: p.key_class,
        hotkey: p.hotkey,
        hold: p.hold,
        scope: p.scope,
        columns: p.columns,
        level: p.level,
        timeout: p.timeout,
        lang: p.lang,
        words: p.words,
        system: p.system,
        board: p.board,
        layout: p.layout,
        search: p.search,
        empty: p.empty,
        maps: p.maps,
        remember: p.remember,
        back: p.back,
        onrun: p.onrun,
        onchange: p.onchange,
        onopen: p.onopen,
        onclose: p.onclose,
    };
    let rows = rows::gather(p.keys.take(), p.rows.take());
    let voice = Voice::new(p.lang.as_deref(), p.words.take());
    (Kit { shape: p.shape(), rows, voice, uid: format!("kbdhelp-{uid}"), rich, trigger: seats.trigger.is_some(), p }, seats)
}

pub fn light<N>(p: Kbdhelp<N>, uid: &str) -> Part<N> {
    let (kit, seats) = kit(p, uid, false);
    draw::draw(&kit, &Mood::default(), &Kept::default(), false, seats)
}

impl Kit {
    pub fn draw<N>(&self, mood: &Mood, kept: &Kept, open: bool, seats: Seats<N>) -> Part<N> {
        draw::draw(self, mood, kept, open, seats)
    }
}

#[macro_export]
macro_rules! kbdhelp {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_kbdhelp!([$($o)*] [$($o)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start kbdhelp Kbdhelp; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_kbdhelp {
    ([] $o:tt $p:ident $a:tt) => { $crate::__kbdhelp_light!($p $a) };
    ([{open $v:expr} $($r:tt)*] $o:tt $p:ident $a:tt) => { $crate::__kbdhelp_rich!([$v] $p $a) };
    ([($w:ident) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_kbdhelp!(@one $w; [$($r)*] $($n)*) };
    ([$k:ident $($r:tt)*] $($n:tt)*) => { $crate::__weigh_kbdhelp!(@one $k; [$($r)*] $($n)*) };
    (@one live; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one search; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one edit; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one practice; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one hold; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one hints; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one guide; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one counts; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one print; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one hotkey; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one remember; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one onrun; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one onopen; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one onclose; $r:tt $o:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!(@rich $o $($n)*) };
    (@one $x:ident; $r:tt $($n:tt)*) => { $crate::__weigh_kbdhelp!($r $($n)*) };
    (@rich [$($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_kbdhelp!(@seek [$($o)*] $p $a) };
    (@seek [] $p:ident $a:tt) => { $crate::__kbdhelp_rich!([] $p $a) };
    (@seek [{open $v:expr} $($r:tt)*] $p:ident $a:tt) => { $crate::__kbdhelp_rich!([$v] $p $a) };
    (@seek [$x:tt $($r:tt)*] $p:ident $a:tt) => { $crate::__weigh_kbdhelp!(@seek [$($r)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __kbdhelp_trigger {
    ($p:ident $rich:tt $bound:tt) => {
        $p.trigger.take().or_else(|| $p.wants_trigger($bound).then(|| {
            button![class: $crate::kit::overlay::button_look(&$p.look, ::core::option::Option::Some($crate::Color::Default), $crate::Variant::Outline, $p.trigger_class.as_deref()), "type": "button",
                span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::keyboard().to_string())],
                span![$p.trigger_word()],
                $p.trigger_key($rich).map(|__key| kbd![class: "ml-1 rounded border border-current/20 px-1 font-sans text-[0.75em] opacity-70", aria-hidden: "true", __key]),
            ]
        }))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __kbdhelp_light {
    ($p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("kbdhelp", &__uid);
        let __shuts = $p.shape().hangs();
        $p.trigger = $crate::__kbdhelp_trigger!($p false false).map(|__own: Node| if __shuts {
            $crate::__aim!(__own, $crate::kit::overlay::PLAIN_TRIGGER, ["popovertarget": __id, aria-haspopup: "dialog",])
        } else {
            __own
        });
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            $crate::kit::cheat::light($p, &__uid),
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, __own.to_vec()) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __kbdhelp_rich {
    ([] $p:ident $a:tt) => {{
        let __own: State<bool> = state(false);
        $crate::__kbdhelp_rich!(@run __own false $p $a)
    }};
    ([$b:expr] $p:ident $a:tt) => {{
        let __own = $b;
        $crate::__kbdhelp_rich!(@run __own true $p $a)
    }};
    (@run $open:ident $bound:tt $p:ident [$($a:tt)*]) => {{
        struct __Run {
            kit: $crate::kit::cheat::Kit,
            mood: State<$crate::kit::cheat::Mood>,
            kept: State<$crate::kit::cheat::Kept>,
            open: ::std::rc::Rc<dyn ::core::ops::Fn() -> bool>,
            turn: ::std::rc::Rc<dyn ::core::ops::Fn(bool)>,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::cheat::Deed, hit: &$crate::kit::keycap::KeyHit) {
            let (__before, __kept, __open) = (run.mood.get(), run.kept.get(), (run.open)());
            let mut __mood = __before.clone();
            let __out = run.kit.act(&mut __mood, &__kept, __open, deed, hit);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__new) = __out.kept.filter(|__new| *__new != __kept) {
                run.kept.set(__new);
            }
            if let ::core::option::Option::Some(__new) = __out.open.filter(|__new| *__new != __open) {
                (run.turn)(__new);
            }
            for __call in __out.calls {
                __call();
            }
            match __out.wish {
                ::core::option::Option::Some($crate::kit::cheat::Wish::Print) => page::print(),
                ::core::option::Option::Some($crate::kit::cheat::Wish::Copy(__text)) => {
                    let __mine = ::std::rc::Rc::clone(run);
                    clipboard::write_then(&__text, move |__done| __go(&__mine, &$crate::kit::cheat::Deed::Told(__done.is_ok()), &::core::default::Default::default()));
                }
                ::core::option::Option::None => {}
            }
            if let ::core::option::Option::Some(__bring) = __out.bring {
                timer::after(0, move || {
                    let __still = window::scroll();
                    page::scroll_into_view(&__bring, page::Scroll::Instant);
                    page::scroll_to(__still.x, __still.y, page::Scroll::Instant);
                });
            }
            if let ::core::option::Option::Some(__leave) = __out.leave {
                page::blur(&__leave);
            }
            if let ::core::option::Option::Some(__focus) = __out.focus {
                timer::after($crate::kit::cheat::SOON, move || page::focus(&__focus));
            }
            for (__wait, __deed) in __out.later {
                let __later = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || __go(&__later, &__deed, &::core::default::Default::default()));
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Cheat(__deed) = __act {
                    let __mine = ::std::rc::Rc::clone(run);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __go(&__mine, &__deed, &$crate::kit::keycap::KeyHit { key: __e.key, code: __e.code, alt: __e.alt, ctrl: __e.ctrl, meta: __e.meta, shift: __e.shift, again: __e.repeat, text: __e.value, now: 0.0 });
                    })) });
                }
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
        fn __draw(mut p: $crate::kit::Kbdhelp<Node>, bound: bool, open: ::std::rc::Rc<dyn ::core::ops::Fn() -> bool>, turn: ::std::rc::Rc<dyn ::core::ops::Fn(bool)>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood: State<$crate::kit::cheat::Mood> = state(::core::default::Default::default());
            let __kept: State<$crate::kit::cheat::Kept> = state(::core::default::Default::default());
            let __latest = keep(::core::option::Option::<::std::rc::Rc<__Run>>::None);
            let __store = p.remember.take();
            let __shown = open();
            let __toggle = move || if let ::core::option::Option::Some(__run) = __latest.get() {
                __go(&__run, &$crate::kit::cheat::Deed::Toggle, &::core::default::Default::default());
            };
            let __go_id = ::std::format!("kbdhelp-{__uid}-go");
            let __shuts = p.shape().hangs();
            p.trigger = $crate::__kbdhelp_trigger!(p true bound).map(|__own: Node| if __shuts {
                let __aimed = $crate::__aim!(__own, $crate::kit::overlay::PLAIN_TRIGGER, [aria-haspopup: "dialog", aria-expanded: __shown.to_string(),]);
                let __armed = $crate::__arm!(__aimed; onclick: move |_| __toggle(),);
                $crate::__fill!(__armed, [id: __go_id,])
            } else {
                __own
            });
            p.back = p.back.take().or_else(|| $crate::__id_in!(&p.trigger));
            let (__kit, __seats) = $crate::kit::cheat::kit(p, &__uid, true);
            let __part = __kit.draw(&__mood.get(), &__kept.get(), __shown, __seats);
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, kept: __kept, open, turn });
            __latest.set(::core::option::Option::Some(::std::rc::Rc::clone(&__run)));
            effect_with_cleanup((), move || {
                let __wake = $crate::kit::cheat::Deed::Wake(device::platform(), device::touch());
                timer::after(0, move || if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &__wake, &::core::default::Default::default());
                });
                let __watch = window::watch_keys(move |__key| if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &$crate::kit::cheat::Deed::Heard, &$crate::kit::keycap::KeyHit { key: __key.key, code: __key.code, alt: __key.alt, ctrl: __key.ctrl, meta: __key.meta, shift: __key.shift, again: __key.repeat, text: ::std::string::String::new(), now: 0.0 });
                });
                move || __watch.stop()
            });
            effect(__shown, move || {
                timer::after(0, move || if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &$crate::kit::cheat::Deed::Turn(__shown), &::core::default::Default::default());
                });
            });
            let (__now, __read) = (__kept.get().write(), keep(false));
            effect((__store.clone(), __now.clone()), move || if let ::core::option::Option::Some(__name) = __store {
                if __read.get() {
                    storage::local::set(&__name, &__now);
                } else {
                    __read.set(true);
                    if let (::core::option::Option::Some(__text), ::core::option::Option::Some(__run)) = (storage::local::get(&__name), __latest.get()) {
                        __kept.set($crate::kit::cheat::Kept::read(&__text, &__run.kit.rows));
                    }
                }
            });
            __node(__part, &__run, &mut own)
        }
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __turned = $open;
        __draw($p, $bound, ::std::rc::Rc::new(move || $open.get()), ::std::rc::Rc::new(move |__new| __turned.set(__new)), __attrs)
    }};
}
