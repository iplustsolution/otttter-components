pub mod draw;
pub mod live;
pub mod measure;
pub mod words;

use super::pace::paint::Dye;
use super::sect::{Bell, Run};
use super::{part, Part};
use crate::kit::cx;
use crate::kit::nav::slug;
use crate::{Color, Num, Radius, Strs, Variant, Visual};
use live::Heard;

pub const FORMS: [&str; 13] = ["segments", "dots", "ticks", "border", "ring", "liquid", "pill", "map", "spine", "ribbon", "book", "wave", "number"];
pub const SKINS: [&str; 8] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"];

props! {
    Readbar [
        "bottom", "inside", "track", "top", "left", "right", "center", "inline", "attached", "sticky",
        "segments", "dots", "ticks", "border", "ring", "liquid", "pill", "map", "spine", "ribbon", "book", "wave", "number",
        "across", "pages", "each", "play", "percent", "shift", "comet", "shy", "idle", "leave", "stay",
        "finish", "confetti", "keys", "spoken", "everywhere", "over",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"
    ] {
        bar_class: String,
        track_class: String,
        tip_class: String,
        item_class: String,
        label_class: String,
        value_class: String,
        panel_class: String,
        next_class: String,
        of: String,
        scroller: String,
        parts: ReadParts,
        minutes: Num,
        words: Num,
        speed: Num,
        value: Num,
        play: Num,
        after: ReadAfter,
        below: String,
        offset: Num,
        line: Num,
        height: Num,
        tall: String,
        dye: Dye,
        colors: Strs,
        path: String,
        view: String,
        icon: Visual,
        title: String,
        text: String,
        written: String,
        next: ReadNext,
        next_node: N,
        label: String,
        lang: String,
        parts_text: String,
        left_text: String,
        done_text: String,
        top_text: String,
        resume_text: String,
        next_text: String,
        close_text: String,
        percent: Bell<f64>,
        now: Bell<usize>,
        onread: Bell<f64>,
        onpart: Bell<usize>,
        onend: Run,
        ondone: Run,
        remember: String,
        heard: Heard,
        uid: String,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadPart {
    pub id: String,
    pub name: String,
    pub minutes: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadParts(pub Vec<ReadPart>);

impl From<&str> for ReadPart {
    fn from(name: &str) -> ReadPart {
        ReadPart { id: slug(name), name: name.into(), minutes: None }
    }
}

impl From<String> for ReadPart {
    fn from(name: String) -> ReadPart {
        ReadPart::from(name.as_str())
    }
}

impl From<&String> for ReadPart {
    fn from(name: &String) -> ReadPart {
        ReadPart::from(name.as_str())
    }
}

impl<A: AsRef<str>, B: Into<String>> From<(A, B)> for ReadPart {
    fn from((id, name): (A, B)) -> ReadPart {
        ReadPart { id: measure::safe(id.as_ref()), name: name.into(), minutes: None }
    }
}

impl<A: AsRef<str>, B: Into<String>, C: Into<Num>> From<(A, B, C)> for ReadPart {
    fn from((id, name, minutes): (A, B, C)) -> ReadPart {
        let minutes = minutes.into().get();
        ReadPart { minutes: (minutes.is_finite() && minutes > 0.0).then_some(minutes), ..ReadPart::from((id, name)) }
    }
}

impl<T: Into<ReadPart>, const N: usize> From<[T; N]> for ReadParts {
    fn from(items: [T; N]) -> ReadParts {
        ReadParts(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<ReadPart>> From<Vec<T>> for ReadParts {
    fn from(items: Vec<T>) -> ReadParts {
        ReadParts(items.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadNext {
    pub title: String,
    pub href: String,
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for ReadNext {
    fn from((title, href): (A, B)) -> ReadNext {
        ReadNext { title: title.into(), href: href.into() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReadAfter(pub measure::Since);

impl From<&str> for ReadAfter {
    fn from(id: &str) -> ReadAfter {
        let id = measure::safe(id);
        ReadAfter(match id.trim_end_matches("px").parse::<f64>() {
            Ok(pixels) => ReadAfter::from(pixels).0,
            Err(_) if id.is_empty() => measure::Since::Always,
            Err(_) => measure::Since::Gone(id),
        })
    }
}

impl From<String> for ReadAfter {
    fn from(id: String) -> ReadAfter {
        ReadAfter::from(id.as_str())
    }
}

macro_rules! pixels {
    ($($ty:ty),*) => {$(
        impl From<$ty> for ReadAfter {
            fn from(pixels: $ty) -> ReadAfter {
                let pixels = Num::from(pixels).get();
                ReadAfter(if pixels.is_finite() { measure::Since::Pixels(pixels.max(0.0)) } else { measure::Since::Always })
            }
        }
    )*};
}
pixels!(i32, f64, u32, usize);

const SIZES: [&str; 5] = ["h-0.5", "h-[3px]", "h-1", "h-1.5", "h-2"];

impl<N> Readbar<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn light(&self) -> bool {
        let words = self.look.words.iter().all(|word| matches!(*word, "bottom" | "inside" | "track" | "top" | "spoken" | "everywhere"));
        let texts = [
            &self.track_class, &self.tip_class, &self.item_class, &self.label_class, &self.value_class, &self.panel_class, &self.next_class, &self.of, &self.scroller, &self.below, &self.tall, &self.path, &self.view, &self.title,
            &self.text, &self.written,
        ];
        let numbers = [&self.minutes, &self.words, &self.value, &self.play, &self.offset, &self.height];
        let sets = self.parts.is_some() || self.after.is_some() || self.colors.is_some() || self.dye.is_some() || self.icon.is_some() || self.next.is_some() || self.next_node.is_some() || self.heard.is_some();
        words && matches!(self.look.variant, None | Some(Variant::Solid | Variant::Soft | Variant::Gradient)) && texts.iter().all(|one| one.is_none()) && numbers.iter().all(|one| one.is_none()) && !sets && self.kids.is_empty()
    }

    fn plain(&self) -> Part<N> {
        let look = &self.look;
        let inside = look.has("inside");
        let tone = look.tone_or(Color::Primary);
        let gradient = look.variant == Some(Variant::Gradient);
        let place = match (inside, look.has("bottom")) {
            (true, true) => "sticky bottom-0",
            (true, false) => "sticky top-0",
            (false, true) => "fixed inset-x-0 bottom-0",
            (false, false) => "fixed inset-x-0 top-0",
        };
        let class = cx(&[
            "ot-rb-line pointer-events-none z-[60] hidden w-full supports-[animation-timeline:scroll()]:block print:hidden",
            place,
            look.pick(SIZES),
            look.radius.map_or("", |radius| radius.class()),
            if look.has("track") { "bg-stone-900/10 dark:bg-white/15" } else { "" },
        ]);
        let paint = if gradient { "bg-gradient-to-r from-orange-400 via-rose-500 to-violet-500" } else { tone.fill };
        let near = if inside { "ot-rb-near" } else { "" };
        let shape = if gradient { "ot-rb-hold" } else { "ot-rb-tick" };
        let bar = part("span", crate::tw(&cx(&[shape, near, "relative block h-full w-full", look.radius.map_or("", |radius| radius.class()), paint]), self.bar_class.as_deref()));
        let tip = gradient.then(|| part("i", cx(&["ot-rb-tick ot-rb-bare", near])));
        let style = part("style", "").add(super::Kid::Text(super::reader_css::plain(gradient, inside, look.has("bottom"))));
        let mut root = part("div", look.finish(&class)).put("id", look.id.clone()).set("aria-hidden", "true").add(style).add(bar).all(tip);
        root.main = true;
        root
    }

    pub fn draw(self) -> Vec<Part<N>> {
        vec![if self.light() { self.plain() } else { self.drawn() }]
    }

    fn corner(&self) -> Option<&'static str> {
        self.look.radius.map(|radius| radius.pick(["none", "sm", "md", "lg", "xl", "full"])).filter(|_| self.look.radius != Some(Radius::Sm))
    }
}

#[macro_export]
macro_rules! readbar {
    (@view $p:ident $a:tt [$($b:expr)?] $o:tt) => { $crate::__weigh_read!($o $p $a [$($b)?]) };
    ($($t:tt)*) => { $crate::__go!(@start readbar Readbar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_read {
    ([] $p:ident $a:tt []) => {
        $crate::__read_draw!($p.draw(), $a, |__name: &str, _: ::otttter::Event| $crate::__read_go!(__name))
    };
    ([$($o:tt)*] $p:ident $a:tt [$($b:expr)?]) => {{
        $(
            let __bound = $b;
            let __from = __bound.get();
            $p.now = ::core::option::Option::Some($crate::kit::sect::bell(move |__new: usize| if __bound.get() != __new { __bound.set(__new) }));
            $p.follow(__from);
        )?
        $crate::__read_live!($p $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __read_go {
    ($name:expr) => {
        if let ::core::option::Option::Some(__id) = $name.strip_prefix("go:") {
            let __still = window::scroll();
            page::scroll_into_view(__id, page::Scroll::Smooth);
            page::scroll_to(__still.x, __still.y, page::Scroll::Instant);
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __read_live {
    ($p:ident $a:tt) => {{
        let __mind = keep($crate::kit::reader::live::Heard::default());
        let __seen: State<$crate::kit::reader::live::Heard> = state($crate::kit::reader::live::Heard::default());
        let __uid = uid();
        let __desk = $p.desk(&__uid, __seen.get());
        let __bells = keep(::std::rc::Rc::clone(&__desk));
        __bells.set(::std::rc::Rc::clone(&__desk));
        let __run = move |__news: $crate::kit::reader::live::News| {
            let __now = __mind.get();
            let __desk = __bells.get();
            let (__next, __deeds) = __desk.hear(&__now, __news, window::scroll().y, window::size().height);
            let __new = __next.seen(__desk.spoken);
            __mind.set(__next);
            if __new != __seen.get() {
                __seen.set(__new);
            }
            for __call in __deeds.calls {
                __call();
            }
            if let ::core::option::Option::Some((__name, __text)) = __deeds.keep {
                storage::local::set(&__name, &__text);
            }
            if let ::core::option::Option::Some(__id) = __deeds.go {
                if __deeds.still {
                    $crate::__read_go!(::std::format!("go:{__id}"));
                } else {
                    page::scroll_into_view(&__id, page::Scroll::Smooth);
                }
            }
            if let ::core::option::Option::Some(__far) = __deeds.far {
                page::scroll_to(window::scroll().x, __far, page::Scroll::Smooth);
            }
        };
        let __name = __desk.remember.clone();
        effect_with_cleanup((), move || {
            __run($crate::kit::reader::live::News::Woke(__name.and_then(|__name| storage::local::get(&__name))));
            let __first = window::watch_scroll(move |_| __run($crate::kit::reader::live::News::Scrolled));
            let __second = window::watch_resize(move |_| __run($crate::kit::reader::live::News::Scrolled));
            move || {
                __first.stop();
                __second.stop();
            }
        });
        let __asked = __desk.asked;
        effect(__asked, move || __run($crate::kit::reader::live::News::Asked(__asked)));
        if __desk.keys {
            hotkey("j", move || __run($crate::kit::reader::live::News::Step(1)));
            hotkey("k", move || __run($crate::kit::reader::live::News::Step(-1)));
        }
        $crate::__read_draw!($p.draw(), $a, move |__name: &str, __e: ::otttter::Event| {
            if __name.starts_with("go:") {
                $crate::__read_go!(__name);
            } else {
                __run($crate::kit::reader::live::News::of(__name, __e.scroll_top, __e.scroll_left));
            }
        })
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __read_draw {
    ($parts:expr, [$($a:tt)*], $run:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<dyn ::core::ops::Fn(&str, ::otttter::Event)>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| if let $crate::kit::tick::Act::Down(__name) = &__act { __mine(__name, __e) })) });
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
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __run: ::std::rc::Rc<dyn ::core::ops::Fn(&str, ::otttter::Event)> = ::std::rc::Rc::new($run);
        let mut __nodes: ::std::vec::Vec<Node> = $parts.into_iter().map(|__part| __node(__part, &__run, &mut __own)).collect();
        if __nodes.len() == 1 { __nodes.remove(0) } else { Node::from(__nodes) }
    }};
}
