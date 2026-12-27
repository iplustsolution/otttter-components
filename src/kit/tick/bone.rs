pub mod draw;
pub mod kinds;
pub mod shape;
pub mod words;
pub mod wrap;

use super::sect::Run;
use crate::kit::pace::paint::Dye;
use crate::{Num, Strs};

pub const MOVES: [&str; 13] = ["light", "shimmer", "sweep", "scan", "pulse", "wave", "breathe", "glow", "type", "draw", "stagger", "none", "still"];
pub const SKINS: [&str; 8] = ["aurora", "holo", "metal", "neon", "clay", "crystal", "paper", "terminal"];
pub const LOOKS: [&str; 3] = ["dots", "hatch", "blueprint"];

props! {
    Skeleton [
        "text", "circle", "card", "image", "row", "shimmer",
        "paragraph", "heading", "article", "avatar", "avatars", "badge", "button", "field", "form", "product", "profile", "user",
        "stat", "stats", "chart", "bars", "area", "donut", "table", "list", "post", "feed", "comment", "comments", "chat", "message", "mail",
        "calendar", "kanban", "gallery", "masonry", "video", "player", "song", "map", "sidebar", "navbar", "tabs", "dashboard", "code",
        "terminal", "invoice", "checkout", "pricing", "testimonial", "timeline", "tree", "settings", "file", "files", "search", "hero",
        "story", "reel", "banner", "toast", "menu", "dialog", "event", "steps", "faq", "team", "ticket", "answer", "job", "page",
        "light", "sweep", "scan", "pulse", "wave", "breathe", "type", "draw", "stagger", "none", "still",
        "aurora", "holo", "metal", "neon", "clay", "crystal", "paper", "dots", "hatch", "blueprint",
        "inline", "boxed", "plain", "fade", "refresh", "quiet"
    ] {
        lines: Num,
        rows: Num,
        cols: Num,
        times: Num,
        kind: String,
        shape: String,
        sample: N,
        open: bool,
        reveal: String,
        delay: BoneTime,
        least: BoneTime,
        slow: Num,
        slow_text: String,
        failed: BoneFail,
        failed_text: String,
        retry_text: String,
        message: N,
        onretry: Run,
        label: String,
        lang: String,
        motion: String,
        every: BoneTime,
        angle: Num,
        light: String,
        colors: Strs,
        blur: String,
        dye: Dye,
        on: String,
        seed: String,
        ratio: String,
        width: BoneSpan,
        height: BoneSpan,
        bone_class: String,
        line_class: String,
        media_class: String,
        round_class: String,
        frame_class: String,
        message_class: String,
        button_class: String,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoneTime(pub f64);

impl BoneTime {
    pub fn millis(self) -> f64 {
        if self.0.is_finite() { self.0.clamp(0.0, 600_000.0) } else { 0.0 }
    }
}

impl<T: Into<Num>> From<T> for BoneTime {
    fn from(millis: T) -> BoneTime {
        BoneTime(millis.into().get())
    }
}

impl From<&str> for BoneTime {
    fn from(text: &str) -> BoneTime {
        let text = text.trim();
        let (number, unit) = match text.strip_suffix("ms") {
            Some(number) => (number, 1.0),
            None => text.strip_suffix('s').map_or((text, 1.0), |number| (number, 1000.0)),
        };
        BoneTime(number.trim().parse::<f64>().unwrap_or(0.0) * unit)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneSpan(pub String);

impl<T: Into<Num>> From<T> for BoneSpan {
    fn from(pixels: T) -> BoneSpan {
        let pixels = pixels.into().get();
        BoneSpan(if pixels.is_finite() { format!("{}px", crate::kit::pace::paint::short(pixels.clamp(0.0, 10_000.0))) } else { String::new() })
    }
}

impl From<&str> for BoneSpan {
    fn from(text: &str) -> BoneSpan {
        const UNITS: [&str; 16] = ["px", "rem", "em", "ch", "%", "vw", "vh", "svh", "dvh", "cqw", "cqi", "lh", "ex", "cm", "mm", "pt"];
        let text = text.trim();
        let digits = text.find(|letter: char| !letter.is_ascii_digit() && letter != '.').unwrap_or(text.len());
        let known = text[..digits].parse::<f64>().is_ok() && UNITS.contains(&&text[digits..]);
        BoneSpan(if known { text.into() } else { String::new() })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneFail {
    pub on: bool,
    pub text: Option<String>,
}

impl From<bool> for BoneFail {
    fn from(on: bool) -> BoneFail {
        BoneFail { on, text: None }
    }
}

impl From<&str> for BoneFail {
    fn from(text: &str) -> BoneFail {
        let text = text.trim();
        BoneFail { on: !text.is_empty(), text: (!text.is_empty()).then(|| text.into()) }
    }
}

impl From<String> for BoneFail {
    fn from(text: String) -> BoneFail {
        BoneFail::from(text.as_str())
    }
}

impl<T: Into<BoneFail>> From<Option<T>> for BoneFail {
    fn from(maybe: Option<T>) -> BoneFail {
        maybe.map(Into::into).unwrap_or_default()
    }
}

impl<N> Skeleton<N> {
    pub fn wraps(&self) -> bool {
        self.sample.is_some() || !self.kids.is_empty()
    }

    pub fn is_open(&self) -> bool {
        self.open.unwrap_or(true)
    }

    pub fn failing(&self) -> bool {
        self.failed.as_ref().is_some_and(|failed| failed.on)
    }

    pub fn shows_bones(&self) -> bool {
        self.is_open() || self.failing()
    }

    pub fn inside(&mut self) -> Vec<N> {
        let sample = self.sample.take();
        let kids = std::mem::take(&mut self.kids);
        match sample {
            Some(sample) if self.shows_bones() || kids.is_empty() => vec![sample],
            _ => kids,
        }
    }
}

#[macro_export]
macro_rules! skeleton {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        $p.open = ::core::option::Option::Some($crate::__bone_on!($b));
        $crate::__bone!($o light $p $a)
    }};
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__bone!($o light $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start skeleton Skeleton; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bone_on {
    ($v:expr) => {{
        trait __Flag {
            fn __flag(self) -> bool;
        }
        impl __Flag for bool {
            fn __flag(self) -> bool {
                self
            }
        }
        impl __Flag for State<bool> {
            fn __flag(self) -> bool {
                self.get()
            }
        }
        __Flag::__flag($v)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bone {
    ([least $($o:tt)*] $k:ident $p:ident $a:tt) => {{
        let __asked = $p.is_open();
        let __since = keep(-1.0_f64);
        let __held = state(__asked);
        let __least = $p.least.map_or(0.0, $crate::kit::bone::BoneTime::millis);
        effect(__asked, move || {
            let __now = time::now();
            if __asked {
                __since.set(__now);
                __held.set(true);
                return;
            }
            let __stamp = __since.get();
            let __left = if __stamp < 0.0 { 0.0 } else { __least - (__now - __stamp) };
            __since.set(-1.0);
            if __left <= 0.0 {
                __held.set(false);
            } else {
                timer::after(__left as u32, move || if __since.get() < 0.0 { __held.set(false) });
            }
        });
        $p.open = ::core::option::Option::Some(__asked || __held.get());
        $crate::__bone!([$($o)*] $k $p $a)
    }};
    ([onretry $($o:tt)*] $k:ident $p:ident $a:tt) => { $crate::__bone!([$($o)*] told $p $a) };
    ([$x:tt $($o:tt)*] $k:ident $p:ident $a:tt) => { $crate::__bone!([$($o)*] $k $p $a) };
    ([] $k:ident $p:ident $a:tt) => {{
        let __wrapped = $p.wraps().then(|| {
            let __on = $p.shows_bones();
            let __take = |__node: Node| match __node {
                Node::Element { tag, attrs, children } => $crate::kit::bone::wrap::Taken::Thing { tag, attrs, kids: children },
                Node::Text(__text) => $crate::kit::bone::wrap::Taken::Words(__text),
                Node::Fragment(__kids) => $crate::kit::bone::wrap::Taken::Many(__kids),
                Node::Kept(__inner) => $crate::kit::bone::wrap::Taken::Many(::std::vec![(*__inner).clone()]),
                Node::Slot(__id, __inner) => $crate::kit::bone::wrap::Taken::Held(*__inner, ::std::boxed::Box::new(move |__new| Node::Slot(__id, ::std::boxed::Box::new(__new)))),
                Node::Part(__id, __inner) => $crate::kit::bone::wrap::Taken::Held(*__inner, ::std::boxed::Box::new(move |__new| Node::Part(__id, ::std::boxed::Box::new(__new)))),
                Node::Region(__id, __with, __inner) => $crate::kit::bone::wrap::Taken::Held(*__inner, ::std::boxed::Box::new(move |__new| Node::Region(__id, __with, ::std::boxed::Box::new(__new)))),
            };
            let __make = |__taken: $crate::kit::bone::wrap::Taken<Node, ::otttter::Attr>| match __taken {
                $crate::kit::bone::wrap::Taken::Thing { tag, attrs, kids } => Node::element(tag, attrs, kids),
                $crate::kit::bone::wrap::Taken::Words(__text) => Node::Text(__text),
                $crate::kit::bone::wrap::Taken::Many(__kids) => Node::Fragment(__kids),
                $crate::kit::bone::wrap::Taken::Held(__inner, __back) => __back(__inner),
            };
            let __hands = $crate::kit::bone::wrap::Hands {
                take: &__take,
                make: &__make,
                read: &|__attr: &::otttter::Attr| __attr.rendered(),
                note: &|__name, __text| ::otttter::Attr::new(__name, __text),
            };
            let mut __walk = $crate::kit::bone::wrap::Walk::new(&__hands, __on, $p.bone_class.clone());
            let __kids = __walk.all($p.inside());
            (__kids, __walk.seen)
        });
        $crate::__bone!(@$k $p $a __wrapped)
    }};
    (@light $p:ident $a:tt $w:ident) => { $crate::__shine_draw!($p.draw($w), $a) };
    (@told $p:ident $a:tt $w:ident) => {{
        let __bell = $p.onretry.clone();
        $crate::__glint_live!($p.draw($w), $a, move |__act: &$crate::kit::tick::Act| if let ($crate::kit::tick::Act::Retry, ::core::option::Option::Some(__bell)) = (__act, &__bell) { __bell() })
    }};
}
