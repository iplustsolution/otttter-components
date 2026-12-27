use crate::kit::entry::Tell;
use crate::kit::overlay::button_look;
use crate::kit::sect::{Bell, Run};
use crate::kit::short_hash;
use crate::{Color, Look, Num, Nums, Radius, Variant, Visual};

pub mod draw;
pub mod level;
pub mod live;
pub mod words;

pub use draw::{light, Slots};
pub use level::{drawerlink, DrawerLink, DrawerLinks};
pub use live::{Deed, Kit, Mood, Now, Out, Touch};
pub use words::DrawerWords;

pub const TRIGGER: &str = "inline-flex max-w-full cursor-pointer appearance-none items-center rounded-lg border-0 bg-transparent p-0 text-inherit focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600";
pub const SHADE: &str = "[--dw-d:0%] dark:[--dw-d:100%]";
const WIDTHS: [f64; 5] = [18.0, 22.0, 26.0, 34.0, 44.0];
const HEIGHTS: [f64; 5] = [30.0, 45.0, 60.0, 75.0, 90.0];
const SKINS: [&str; 3] = ["glass", "paper", "aurora"];

props! {
    Drawer [
        "left", "right", "top", "bottom", "floating", "blur", "persistent", "no_close",
        "sheet", "full", "center", "swipe", "no_swipe", "modeless", "push", "inline", "rail", "resize", "inside", "expand", "edge", "newest", "folded",
    ] {
        title: String,
        text: String,
        icon: Visual,
        trigger: N,
        footer: N,
        no: String,
        yes: String,
        trigger_class: String,
        panel_class: String,
        header_class: String,
        title_class: String,
        body_class: String,
        footer_class: String,
        eyebrow: String,
        badge: String,
        note: String,
        actions: N,
        bar: N,
        mini: N,
        cover: String,
        width: String,
        height: String,
        snaps: Nums,
        snap: Num,
        peek: Num,
        min: Num,
        max: Num,
        remember: String,
        guard: bool,
        words: DrawerWords,
        lang: String,
        yes_busy: bool,
        yes_off: bool,
        yes_keys: String,
        error: String,
        reset: String,
        count: String,
        prev_off: bool,
        next_off: bool,
        levels: DrawerLinks,
        skin: String,
        loading: bool,
        back_to: String,
        onopen: Run,
        onclose: Tell,
        onsnap: Bell<f64>,
        onreset: Run,
        onback: Run,
        onprev: Run,
        onnext: Run,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

impl Edge {
    pub fn of(look: &Look) -> Edge {
        if look.has("left") {
            Edge::Left
        } else if look.has("top") {
            Edge::Top
        } else if look.has("bottom") {
            Edge::Bottom
        } else {
            Edge::Right
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Edge::Right => "right",
            Edge::Left => "left",
            Edge::Top => "top",
            Edge::Bottom => "bottom",
        }
    }

    pub fn beside(self) -> bool {
        matches!(self, Edge::Left | Edge::Right)
    }

    pub fn toward(self, x: f64, y: f64) -> f64 {
        match self {
            Edge::Right => x,
            Edge::Left => -x,
            Edge::Top => -y,
            Edge::Bottom => y,
        }
    }
}

pub fn measure(text: &str) -> Option<(f64, &'static str)> {
    let text = text.trim();
    let cut = text.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(text.len());
    let number = text[..cut].parse::<f64>().ok().filter(|number| number.is_finite() && (0.0..=100_000.0).contains(number))?;
    let unit = match text[cut..].trim() {
        "" => "px",
        unit => ["px", "rem", "em", "%", "vw", "vh", "dvh", "svh", "dvw", "ch"].into_iter().find(|known| *known == unit)?,
    };
    Some((number, unit))
}

pub fn pixels(text: &str, across: f64) -> Option<f64> {
    let (number, unit) = measure(text)?;
    Some(match unit {
        "px" => number,
        "rem" | "em" => number * 16.0,
        "ch" => number * 8.0,
        _ => number * across / 100.0,
    })
}

pub fn harmless(address: &str) -> Option<String> {
    let address = address.trim();
    let bare: String = address.chars().filter(|c| !c.is_whitespace() && !c.is_control()).collect::<String>().to_ascii_lowercase();
    let scheme = bare.split([':', '/', '?', '#']).next().unwrap_or_default();
    let named = bare.get(scheme.len()..).is_some_and(|rest| rest.starts_with(':'));
    let hidden = address.chars().any(|c| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}'));
    let known = matches!(scheme, "http" | "https" | "mailto" | "tel" | "sms");
    (!address.is_empty() && !hidden && (!named || known)).then(|| address.to_string())
}

pub fn plain(number: f64) -> String {
    let text = format!("{:.2}", if number.is_finite() { number } else { 0.0 });
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".into() } else { text.into() }
}

impl<N> Drawer<N> {
    pub fn edge(&self) -> Edge {
        Edge::of(&self.look)
    }

    pub fn in_page(&self) -> bool {
        self.look.has("inline") || self.look.has("rail")
    }

    pub fn trigger_classes(&self) -> String {
        button_look(&self.look, None, Variant::Solid, self.trigger_class.as_deref())
    }

    pub fn yes_classes(&self) -> String {
        button_look(&self.look, None, Variant::Solid, None)
    }

    pub fn no_classes(&self) -> String {
        button_look(&Look { size: self.look.size, radius: self.look.radius, ..Look::default() }, Some(Color::Default), Variant::Outline, None)
    }

    pub fn width_text(&self) -> String {
        match self.width.as_deref().and_then(measure) {
            Some((number, unit)) => format!("{}{unit}", plain(number)),
            None => format!("{}rem", plain(self.look.pick(WIDTHS))),
        }
    }

    pub fn height_text(&self) -> String {
        match self.height.as_deref().and_then(measure) {
            Some((number, unit)) => format!("{}{unit}", plain(number)),
            None => format!("{}%", plain(self.look.pick(HEIGHTS))),
        }
    }

    pub fn stops(&self) -> Vec<f64> {
        let mut stops: Vec<f64> = self.snaps.iter().flat_map(|snaps| snaps.iter()).copied().filter(|stop| stop.is_finite()).map(|stop| if stop > 0.0 && stop <= 1.0 { stop * 100.0 } else { stop }).map(|stop| stop.clamp(8.0, 100.0)).collect();
        stops.sort_by(f64::total_cmp);
        stops.dedup();
        stops
    }

    pub fn skin_name(&self) -> Option<&'static str> {
        let skin = self.skin.as_deref()?.trim();
        SKINS.into_iter().find(|known| *known == skin)
    }

    pub fn mark(&self) -> String {
        format!("ot-dw-z{}", short_hash(&format!("{} {}", self.width_text(), self.height_text())))
    }

    pub fn round(&self) -> Option<&'static str> {
        match (self.look.has("floating"), self.look.radius) {
            (_, Some(Radius::None)) => Some("none"),
            (true, Some(radius)) => Some(radius.name()),
            (true, None) => Some("xl"),
            (false, Some(_)) => Some("in"),
            (false, None) => None,
        }
    }
}

#[macro_export]
macro_rules! drawer {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_drawer!($o $o $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start drawer Drawer; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start drawer Drawer; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_drawer {
    ([] $o:tt $p:ident $a:tt) => { $crate::__drawer_split!(@go __drawer_light $p $o [] []; $a) };
    ([{$($x:tt)*} $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([($(swipe)? $(modeless)? $(push)? $(resize)? $(inside)? $(edge)?) $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([snaps $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([peek $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([remember $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([guard $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([yes_keys $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([reset $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([levels $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onopen $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onclose $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onsnap $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onreset $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onback $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onprev $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([onnext $($r:tt)*] $($n:tt)*) => { $crate::__drawer_live!($($n)*) };
    ([$x:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_drawer!([$($r)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __drawer_live {
    ($o:tt $p:ident $a:tt) => { $crate::__drawer_split!(@go __drawer_rich $p $o [] []; $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __drawer_split {
    (@go $cb:ident $p:ident $o:tt $root:tt $yes:tt; [$($a:tt)*]) => { $crate::__drawer_split!(@each $cb $p $o $root $yes; $($a)*) };
    (@each $cb:ident $p:ident $o:tt $root:tt $yes:tt;) => { $crate::$cb!($p $o $root $yes) };
    (@each $cb:ident $p:ident $o:tt $root:tt [$($yes:tt)*]; onclick : $($r:tt)*) => { $crate::__drawer_split!(@ev $cb $p $o $root [$($yes)* onclick :]; $($r)*) };
    (@each $cb:ident $p:ident $o:tt [$($root:tt)*] $yes:tt; $t:tt $($r:tt)*) => { $crate::__drawer_split!(@each $cb $p $o [$($root)* $t] $yes; $($r)*) };
    (@ev $cb:ident $p:ident $o:tt $root:tt [$($yes:tt)*]; , $($r:tt)*) => { $crate::__drawer_split!(@each $cb $p $o $root [$($yes)* ,]; $($r)*) };
    (@ev $cb:ident $p:ident $o:tt $root:tt [$($yes:tt)*];) => { $crate::$cb!($p $o $root [$($yes)* ,]) };
    (@ev $cb:ident $p:ident $o:tt $root:tt [$($yes:tt)*]; $t:tt $($r:tt)*) => { $crate::__drawer_split!(@ev $cb $p $o $root [$($yes)* $t]; $($r)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __drawer_trigger {
    ($own:expr, $class:expr) => {
        match $own {
            Node::Element { tag: "button", attrs, children } => Node::Element { tag: "button", attrs, children },
            __words => {
                let __class = if ::core::matches!(__words, Node::Text(_)) { $class } else { $crate::kit::drawer::TRIGGER.to_string() };
                button![class: __class, "type": "button", __words]
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __drawer_light {
    ($p:ident $o:tt [$($root:tt)*] [$($yes:tt)*]) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("drawer", &__uid);
        let __trigger = $p.trigger.take().map(|__own: Node| {
            let (__more, _) = $crate::__pk_split!(["popovertarget": __id.clone(), aria-haspopup: "dialog",], ["-"]);
            $crate::__pk_merge!($crate::__drawer_trigger!(__own, $p.trigger_classes()), __more)
        });
        let __kids = $crate::__patch!(::std::mem::take(&mut $p.kids), ["popovertarget": __id.clone(), "popovertargetaction": "hide",]);
        let __foot = $p.footer.take().map(|__own| $crate::__patch!(__own, ["popovertarget": __id.clone(), "popovertargetaction": "hide",]));
        let __asks = $crate::__asks_for_focus!(::core::slice::from_ref(&__kids));
        let (mut __own, _) = $crate::__pk_split!([$($root)*], ["-"]);
        let (mut __click, _) = $crate::__pk_split!([$($yes)*], ["-"]);
        let __slots = $crate::kit::drawer::Slots { kids: ::std::vec![__kids], foot: __foot, asks: __asks };
        let __pop = $crate::kit::badge::build(
            $crate::kit::drawer::light($p, &__id, __slots),
            &mut |__tag, __attrs, __kids, __main| {
                let __yes = __attrs.iter().any(|(__name, _)| *__name == "data-yes");
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main {
                    $crate::__pk_merge!(__node, ::std::mem::take(&mut __own))
                } else if __yes {
                    $crate::__pk_merge!(__node, ::std::mem::take(&mut __click))
                } else {
                    __node
                }
            },
            |__svg| markup(__svg),
        );
        Node::from(::std::vec![Node::from(__trigger), __pop])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __drawer_ties {
    ($open:ident $at:ident $p:ident []) => {};
    ($open:ident $at:ident $p:ident [{open $v:expr} $($r:tt)*]) => {
        let __bound = $v;
        $open = ::core::option::Option::Some($crate::kit::drawer::live::tie(move || __bound.get(), move |__new| if __bound.get() != __new { __bound.set(__new) }));
        $crate::__drawer_ties!($open $at $p [$($r)*]);
    };
    ($open:ident $at:ident $p:ident [{at $v:expr} $($r:tt)*]) => {
        let __bound = $v;
        $at = ::core::option::Option::Some($crate::kit::drawer::live::tie(
            move || $crate::kit::slide::read(&__bound.get()),
            move |__new| if let ::core::option::Option::Some(__new) = $crate::kit::slide::write(__new) { if __bound.get() != __new { __bound.set(__new) } },
        ));
        $crate::__drawer_ties!($open $at $p [$($r)*]);
    };
    ($open:ident $at:ident $p:ident [$x:tt $($r:tt)*]) => { $crate::__drawer_ties!($open $at $p [$($r)*]); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __drawer_rich {
    ($p:ident $o:tt [$($root:tt)*] [$($yes:tt)*]) => {{
        type __Kit = $crate::kit::drawer::Kit;
        type __Mood = $crate::kit::drawer::Mood;
        type __Deed = $crate::kit::drawer::Deed;
        type __Touch = $crate::kit::drawer::Touch;
        type __Attrs = ::std::vec::Vec<::otttter::Attr>;
        struct __Run {
            kit: __Kit,
            mood: State<__Mood>,
            open: $crate::kit::drawer::live::Tie<bool>,
            at: ::core::option::Option<$crate::kit::drawer::live::Tie<f64>>,
        }
        fn __touch(e: ::otttter::Event) -> __Touch {
            let __room = window::size();
            __Touch {
                x: e.x, y: e.y, touch: e.pointer_type == "touch" || e.pointer_type == "pen", button: e.button, buttons: e.buttons,
                key: e.key, shift: e.shift, command: e.ctrl || e.meta, scroll: e.scroll_top, room: (__room.width, __room.height), now: time::performance_now(),
            }
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &__Deed, mut touch: __Touch) {
            if touch.room.0 == 0.0 {
                let __room = window::size();
                touch.room = (__room.width, __room.height);
            }
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __now = run.kit.now((run.open.read)(), run.at.as_ref().map(|__at| (__at.read)()), &__mood);
            let __out = run.kit.act(&mut __mood, &__now, deed, &touch);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let (::core::option::Option::Some(__at), ::core::option::Option::Some(__new)) = (&run.at, __out.at) {
                (__at.write)(__new);
            }
            if let ::core::option::Option::Some(__new) = __out.open {
                (run.open.write)(__new);
            }
            for __id in &__out.click {
                ::otttter::functions::files::ask(__id);
            }
            if let ::core::option::Option::Some((__name, __text)) = &__out.keep {
                storage::local::set(__name, __text);
            }
            if let ::core::option::Option::Some(__id) = __out.focus {
                timer::after(0, move || page::focus(&__id));
            }
            for __call in __out.calls {
                __call();
            }
        }
        fn __listen(run: &::std::rc::Rc<__Run>, event: &'static str, deed: __Deed) -> ::otttter::Attr {
            let __mine = ::std::rc::Rc::clone(run);
            ::otttter::Attr { name: event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __go(&__mine, &deed, __touch(__e)))) }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut __Attrs, yes: &mut __Attrs) -> Node {
            let __sure = part.attrs.iter().any(|(__name, _)| *__name == "data-yes");
            let mut __attrs: __Attrs = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Drawer(__deed) = __act {
                    __attrs.push(__listen(run, __event, __deed));
                }
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own, yes),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, ::std::mem::take(own));
            } else if __sure {
                __made = $crate::__pk_merge!(__made, ::std::mem::take(yes));
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __shuts(node: Node, run: &::std::rc::Rc<__Run>, bound: bool) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    let children = children.into_iter().map(|__child| __shuts(__child, run, bound)).collect();
                    let __marked = attrs.iter().any(|__attr| __attr.name == "data-close" || __attr.name == "data-item");
                    if !__marked {
                        return Node::Element { tag, attrs, children };
                    }
                    attrs.retain(|__attr| __attr.name != "data-close" && __attr.name != "data-item");
                    let __busy = attrs.iter().any(|__attr| __attr.name == "click");
                    let __node = Node::Element { tag, attrs, children };
                    if bound && __busy {
                        return __node;
                    }
                    let __mine = ::std::rc::Rc::clone(run);
                    let __more = match span![onclick: move |_| __go(&__mine, &__Deed::Shut("close"), ::core::default::Default::default())] {
                        Node::Element { attrs, .. } => attrs,
                        _ => ::std::vec::Vec::new(),
                    };
                    $crate::__pk_merge!(__node, __more)
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|__child| __shuts(__child, run, bound)).collect()),
                __other => __other,
            }
        }
        fn __show(mut p: $crate::kit::Drawer<Node>, open: ::core::option::Option<$crate::kit::drawer::live::Tie<bool>>, at: ::core::option::Option<$crate::kit::drawer::live::Tie<f64>>, mut own: __Attrs, mut yes: __Attrs) -> Node {
            let __uid = uid();
            let __id: ::std::string::String = p.look.id_with("drawer", &__uid);
            let __bound = open.is_some();
            let __first = p.start();
            let __mine: State<bool> = state(__first);
            let __mood: State<__Mood> = state(::core::default::Default::default());
            let __open = open.unwrap_or_else(|| $crate::kit::drawer::live::tie(move || __mine.get(), move |__new| if __mine.get() != __new { __mine.set(__new) }));
            let __native = p.floats();
            let __trigger = p.trigger.take().map(|__own| $crate::__fill!($crate::__drawer_trigger!(__own, p.trigger_classes()), [id: ::std::format!("{__id}-trigger"),]));
            let (__mini, __foot, __actions, __bar) = (p.mini.take(), p.footer.take(), p.actions.take(), p.bar.take());
            let __kids = ::std::mem::take(&mut p.kids);
            let __gate = p.look.has("edge");
            let __from = $crate::__id_in!(&__trigger);
            let __asks = $crate::__asks_for_focus!(&__kids);
            let __kit = __Kit::new(p, &__id, &__uid, $crate::kit::drawer::live::Facts { bound: __bound, clicks: yes.iter().any(|__attr| __attr.name == "click"), asks: __asks, from: __from });
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, open: __open, at });
            let __now = __run.kit.now((__run.open.read)(), __run.at.as_ref().map(|__at| (__at.read)()), &__mood.get());
            let __trigger = __trigger.map(|__button| {
                let __mine = ::std::rc::Rc::clone(&__run);
                let __more = match button![aria-haspopup: "dialog", aria-expanded: __now.open.to_string(), aria-controls: __id.clone(), onclick: move |_| __go(&__mine, &__Deed::Ask, ::core::default::Default::default())] {
                    Node::Element { mut attrs, .. } => {
                        if __native {
                            attrs.push(::otttter::Attr { name: "popovertarget", value: ::otttter::Value::Text(__id.clone()) });
                            attrs.push(::otttter::Attr { name: "popovertargetaction", value: ::otttter::Value::Text("show".to_string()) });
                        }
                        attrs
                    }
                    _ => ::std::vec::Vec::new(),
                };
                $crate::__pk_merge!(__button, __more)
            });
            {
                let __mine = ::std::rc::Rc::clone(&__run);
                effect(__now.open, move || __go(&__mine, &__Deed::Turned, ::core::default::Default::default()));
                if __run.kit.plan.far() {
                    let __mine = ::std::rc::Rc::clone(&__run);
                    hotkey("Escape", move || __go(&__mine, &__Deed::Away, ::core::default::Default::default()));
                }
                if let ::core::option::Option::Some(__name) = __run.kit.keeps() {
                    let __mine = ::std::rc::Rc::clone(&__run);
                    effect((), move || if let ::core::option::Option::Some(__text) = storage::local::get(&__name) {
                        __go(&__mine, &__Deed::Recall(__text), ::core::default::Default::default());
                    });
                }
            }
            let __kids: ::std::vec::Vec<Node> = __kids.into_iter().map(|__kid| __shuts(__kid, &__run, __bound)).collect();
            let __foot = __foot.map(|__own| __shuts(__own, &__run, __bound));
            let __bar = __bar.map(|__own| __shuts(__own, &__run, __bound));
            let __actions = __actions.map(|__own| __shuts(__own, &__run, __bound));
            let __part = __run.kit.draw(&__mood.get(), &__now, $crate::kit::drawer::draw::Pieces { kids: __kids, foot: __foot, actions: __actions, bar: __bar, mini: __mini });
            let __root = __node(__part, &__run, &mut own, &mut yes);
            let __gate = __gate.then(|| __node(__run.kit.gate(), &__run, &mut own, &mut yes));
            let __opener = __native.then(|| __node(__run.kit.opener(), &__run, &mut own, &mut yes));
            Node::from(::std::vec![Node::from(__trigger), __root, Node::from(__opener), Node::from(__gate)])
        }
        let (mut __open, mut __at) = (::core::option::Option::None, ::core::option::Option::None);
        $crate::__drawer_ties!(__open __at $p $o);
        let (__own, _) = $crate::__pk_split!([$($root)*], ["-"]);
        let (__click, _) = $crate::__pk_split!([$($yes)*], ["-"]);
        __show($p, __open, __at, __own, __click)
    }};
}
