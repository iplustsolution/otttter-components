pub mod draw;
pub mod kinds;
pub mod tongues;

use super::scenery::item::{Marks, SceneItems};
use super::scenery::{known, Known, Scene, Speak};
use crate::kit::alert::item::Lasting;
use crate::kit::sect::{Bell, Run};
use crate::{Num, Strs, Visual};

props! {
    Empty [
        "dashed", "boxed", "dots", "spotlight", "corners",
        "first", "nomatch", "filtered", "done", "denied", "broken", "offline", "deleted", "archived", "soon", "limit", "connect", "waiting", "setup",
        "left", "split", "compact", "inline", "mini", "card", "banner", "hero", "full",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal",
        "follow", "copy", "auto", "noart",
    ] {
        level: Num,
        title: String,
        text: String,
        icon: Visual,
        action: N,
        icon_class: String,
        title_class: String,
        text_class: String,
        known: Known,
        guess: Scene,
        lang: String,
        speak: Speak,
        art: Scene,
        draw: String,
        drawing: String,
        art_class: String,
        image: String,
        alt: String,
        media: N,
        media_class: String,
        eyebrow: String,
        eyebrow_class: String,
        badge: String,
        body_class: String,
        cta: String,
        cta_icon: Visual,
        href: String,
        onaction: Run,
        cta2: String,
        href2: String,
        onsecond: Run,
        more: String,
        link: String,
        busy: bool,
        hotkey: String,
        button_class: String,
        actions_class: String,
        term: String,
        maybe: Strs,
        suggest: Strs,
        pick_href: String,
        onpick: Bell<String>,
        steps: SceneItems,
        step: Num,
        steps_class: String,
        onstep: Bell<(usize, bool)>,
        remember: String,
        starters: SceneItems,
        links: SceneItems,
        links_title: String,
        logos: Marks,
        people: Strs,
        people_text: String,
        field: String,
        field_hint: String,
        field_value: String,
        field_name: String,
        field_kind: String,
        field_button: String,
        field_to: String,
        field_class: String,
        onsend: Bell<String>,
        thanks: String,
        drop: String,
        drop_name: String,
        drop_hint: String,
        accept: String,
        onfiles: Bell<Vec<String>>,
        code: String,
        prompt: String,
        used: Num,
        of: Num,
        used_text: String,
        points: Strs,
        ghosts: String,
        ghosts_class: String,
        tip: String,
        note: String,
        footer: N,
        footer_class: String,
        colspan: Num,
        open: bool,
        tint: String,
        onretry: Run,
        retry_in: Lasting,
        tries: Num,
        until: String,
        ended: String,
        onend: Run,
        left: i64,
    }
}

impl<N> Empty<N> {
    pub const fn kind(name: &str) -> Option<Known> {
        known(&kinds::KINDS, name)
    }
}

#[macro_export]
macro_rules! empty {
    (@view $p:ident $a:tt $b:tt []) => { $crate::__scene!(@light Empty $p $a) };
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__scene!(@rich Empty $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start empty Empty; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start empty Empty; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __scenes {
    (@bell $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::sect::runner($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@tell $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::sect::bell($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@note $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $k:ident $v:expr; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@dye $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $v:expr; $($r:tt)*) => {{
        let mut __own = ::core::option::Option::None;
        $crate::kit::alert::item::dye(&mut $p.look.color, &mut __own, $v);
        $p.tint = __own;
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@rows $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $k:ident [$($v:expr),*]; $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($crate::kit::scenery::item::SceneItems(::std::vec![$(<$crate::SceneItem as ::core::convert::From<_>>::from($v)),*]));
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    (@word $cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt $w:ident; $($r:tt)*) => {{
        const _: () = $crate::must($crate::kit::$P::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::$P::<()>::WORDS);
        const __KNOWN: ::core::option::Option<$crate::kit::scenery::Known> = $crate::kit::$P::<()>::kind(::core::stringify!($w));
        $p.known = __KNOWN.or($p.known);
        $crate::__go!(@go $cb $P $p $a $b $o; $($r)*)
    }};
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; title : $v:literal $(, $($r:tt)*)?) => {{
        const __GUESS: ::core::option::Option<$crate::kit::scenery::Scene> = $crate::kit::scenery::guess($v);
        $p.guess = __GUESS;
        $crate::__scenes!(@note $cb $P $p $a $b $o title $v; $($($r)*)?)
    }};
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; art : $v:literal $(, $($r:tt)*)?) => {{
        const __DRAWN: $crate::kit::scenery::Scene = $crate::kit::scenery::drawn($v);
        $crate::__scenes!(@note $cb $P $p $a $b $o art __DRAWN; $($($r)*)?)
    }};
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; kind : $v:literal $(, $($r:tt)*)?) => {{
        const __KNOWN: ::core::option::Option<$crate::kit::scenery::Known> = $crate::kit::scenery::sure($crate::kit::$P::<()>::kind($v));
        $p.known = __KNOWN;
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; kind : $v:expr $(, $($r:tt)*)?) => {{
        $p.known = $crate::kit::$P::<()>::kind(::core::convert::AsRef::<str>::as_ref(&$v)).or($p.known);
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
    ($cb:ident Status $p:ident $a:tt $b:tt $o:tt; code : $v:literal $(, $($r:tt)*)?) => {{
        const __KNOWN: ::core::option::Option<$crate::kit::scenery::Known> = $crate::kit::Status::<()>::numbered(::core::stringify!($v));
        $p.known = $p.known.or(__KNOWN);
        $p.code = ::core::option::Option::Some(::std::string::ToString::to_string(&$v));
        $crate::__go!(@go $cb Status $p $a $b $o; $($($r)*)?)
    }};
    ($cb:ident Status $p:ident $a:tt $b:tt $o:tt; code : $v:expr $(, $($r:tt)*)?) => {{
        $p.code = ::core::option::Option::Some(::std::string::ToString::to_string(&$v));
        $crate::__go!(@go $cb Status $p $a $b $o; $($($r)*)?)
    }};
    ($cb:ident Status $p:ident $a:tt $b:tt $o:tt; snippet : $v:expr $(, $($r:tt)*)?) => {{
        $p.base.code = ::core::option::Option::Some(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Status $p $a $b $o; $($($r)*)?)
    }};
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; lang : $v:expr $(, $($r:tt)*)?) => {{
        $p.speak = ::core::option::Option::Some($crate::kit::scenery::Speak($crate::kit::$P::<()>::say));
        $crate::__scenes!(@note $cb $P $p $a $b $o lang $v; $($($r)*)?)
    }};
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; steps : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__scenes!(@rows $cb $P $p $a $b $o steps [$($v),*]; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; starters : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__scenes!(@rows $cb $P $p $a $b $o starters [$($v),*]; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; links : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__scenes!(@rows $cb $P $p $a $b $o links [$($v),*]; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; pages : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__scenes!(@rows $cb $P $p $a $b $o pages [$($v),*]; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; receipt : [$($v:expr),* $(,)?] $(, $($r:tt)*)?) => { $crate::__scenes!(@rows $cb $P $p $a $b $o receipt [$($v),*]; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onaction : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@bell $cb $P $p $a $b $o onaction $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onsecond : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@bell $cb $P $p $a $b $o onsecond $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onpick : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@tell $cb $P $p $a $b $o onpick $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onfiles : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@tell $cb $P $p $a $b $o onfiles $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onretry : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@bell $cb $P $p $a $b [rich] onretry $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onend : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@bell $cb $P $p $a $b [rich] onend $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onsend : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@tell $cb $P $p $a $b [rich] onsend $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onrate : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@tell $cb $P $p $a $b [rich] onrate $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; onstep : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@tell $cb $P $p $a $b [rich] onstep (move |(__at, __on): (usize, bool)| ($v)(__at, __on)); $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; remember : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] remember $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; hotkey : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] hotkey $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; retry_in : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] retry_in $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; until : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] until $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; after : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] after $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; request : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] request $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; rate : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] rate $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; save : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] save $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; share : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b [rich] share $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => { $crate::__scenes!(@note $cb $P $p $a $b $o $k $v; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; copy $(, $($r:tt)*)?) => { $crate::__scenes!(@word $cb $P $p $a $b [rich] copy; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; auto $(, $($r:tt)*)?) => { $crate::__scenes!(@word $cb $P $p $a $b [rich] auto; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; print $(, $($r:tt)*)?) => { $crate::__scenes!(@word $cb $P $p $a $b [rich] print; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; $w:ident $(, $($r:tt)*)?) => { $crate::__scenes!(@word $cb $P $p $a $b $o $w; $($($r)*)?) };
    ($cb:ident $P:ident $p:ident $a:tt $b:tt $o:tt; $v:expr $(, $($r:tt)*)?) => {{
        $p.kids.push(::core::convert::Into::into($v));
        $crate::__go!(@go $cb $P $p $a $b $o; $($($r)*)?)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __scene {
    (@raise $part:expr, $own:ident, $tell:ident) => {
        $crate::kit::alert::raise(
            $part,
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Scenery(__deed) = __act else { continue };
                    let __tell = ::core::clone::Clone::clone(&$tell);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __tell(&__deed, $crate::kit::scenery::live::Poke { now: time::now(), value: __e.value, files: __e.files })
                    })) });
                }
                let mut __node = Node::element(__bare.tag, __attrs, __bare.kids);
                if __bare.main {
                    __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut $own));
                }
                match __bare.key {
                    ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __node),
                    ::core::option::Option::None => __node,
                }
            },
            |__svg| markup(__svg),
        )
    };
    (@light $ty:ident $p:ident $a:tt) => {{
        let (mut __own, _) = $crate::__card!(@own $a);
        let __kit = $p.kit();
        let __part = $p.draw(&__kit, &::core::default::Default::default(), 0.0, false);
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::scenery::live::Deed, $crate::kit::scenery::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| {
            for __call in __kit.act(&mut ::core::default::Default::default(), __deed, &__poke).calls {
                __call();
            }
        });
        $crate::__scene!(@raise __part, __own, __tell)
    }};
    (@rich $ty:ident $p:ident $a:tt) => {{
        struct __Run {
            kit: $crate::kit::scenery::live::Kit,
            mood: State<$crate::kit::scenery::live::Mood>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        fn __poke() -> $crate::kit::scenery::live::Poke {
            $crate::kit::scenery::live::Poke { now: time::now(), ..::core::default::Default::default() }
        }
        fn __go(hub: &__Hub, deed: &$crate::kit::scenery::live::Deed, poke: &$crate::kit::scenery::live::Poke) {
            use $crate::kit::scenery::live::Ask as __Ask;
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            for __call in __done.calls {
                __call();
            }
            for __ask in __done.asks {
                match __ask {
                    __Ask::Copy(__name, __text) => {
                        let __hub = ::core::clone::Clone::clone(hub);
                        clipboard::write_then(&__text, move |__end| __go(&__hub, &$crate::kit::scenery::live::Deed::Copied(__name, __end.is_ok()), &__poke()));
                    }
                    __Ask::Keep(__name, __text) => storage::local::set(&__name, &__text),
                    __Ask::Go(__address) => navigate::to(&__address),
                    __Ask::Print => page::print(),
                    __Ask::Save(__name, __text) => download::text(&__name, &__text),
                    __Ask::Share(__title, __url) => {
                        let __content = share::Content { title: &__title, text: "", url: &__url };
                        if share::can(&__content) {
                            share::send(&__content, |_| {});
                        } else {
                            let __hub = ::core::clone::Clone::clone(hub);
                            clipboard::write_then(&__url, move |__end| __go(&__hub, &$crate::kit::scenery::live::Deed::Copied("share", __end.is_ok()), &__poke()));
                        }
                    }
                }
            }
            for (__wait, __next) in __done.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, &__poke()));
            }
        }
        fn __draw(mut p: $crate::kit::$ty<Node>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            use $crate::kit::scenery::live::{Deed as __Deed, HIDDEN as __HIDDEN};
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __mood: State<$crate::kit::scenery::live::Mood> = state($crate::kit::scenery::live::Mood::default());
            let __keys = p.hotkey.clone();
            let __until = p.until.clone();
            let __kit = p.kit();
            let __now = if __kit.retry.is_some() || __kit.after.is_some() || __until.is_some() { now() } else { 0.0 };
            if let ::core::option::Option::Some(__end) = __until {
                let __from = keep(0.0f64);
                if __from.get() <= 0.0 {
                    __from.set(__now);
                }
                let __zone = ::core::option::Option::Some("sv-SE");
                p.left = match $crate::kit::alert::item::Lasting::parse(&__end) {
                    ::core::option::Option::Some(__all) => ::core::option::Option::Some((__all.0 - (__now - __from.get()) / 1000.0).ceil() as i64),
                    ::core::option::Option::None if __now <= 0.0 => ::core::option::Option::None,
                    ::core::option::Option::None => ::core::option::Option::Some($crate::kit::badge::count::until(&__end, __now, &format::date(__now, format::Style::Short, __zone), &format::time(__now, format::Style::Medium, __zone))),
                };
                let (__over, __mine) = (p.left.is_some_and(|__left| __left <= 0), ::core::clone::Clone::clone(&__hub));
                effect(__over, move || if __over { __go(&__mine, &__Deed::Ended, &__poke()) });
            }
            if __kit.auto || __kit.retry.is_some() {
                let (__up, __mine) = (online(), ::core::clone::Clone::clone(&__hub));
                effect(__up, move || __go(&__mine, &__Deed::Net(__up), &__poke()));
            }
            if __kit.retry.is_some() || __kit.after.is_some() {
                let (__seen, __mine) = (visible(), ::core::clone::Clone::clone(&__hub));
                effect(__seen, move || __go(&__mine, &__Deed::Hold(__HIDDEN, !__seen), &__poke()));
            }
            if let ::core::option::Option::Some(__keys) = __keys {
                let __mine = ::core::clone::Clone::clone(&__hub);
                hotkey(&__keys, move || __go(&__mine, &__Deed::Main, &__poke()));
            }
            let __name = __kit.remember.clone();
            let __part = p.draw(&__kit, &__mood.get(), __now, true);
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood }));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect((), move || __go(&__mine, &__Deed::Wake(__name.as_deref().and_then(storage::local::get)), &__poke()));
            let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::scenery::live::Deed, $crate::kit::scenery::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| __go(&__hub, __deed, &__poke));
            $crate::__scene!(@raise __part, own, __tell)
        }
        let (__own, _) = $crate::__card!(@own $a);
        __draw($p, __own)
    }};
}
