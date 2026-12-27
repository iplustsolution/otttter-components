use super::{Kid, Part, Slots};
use crate::kit::app::thumb_ratio;
use crate::kit::cx;
use crate::kit::folk::Texts;
use crate::kit::gallery::{GalleryLike, GalleryOpen, GalleryPin};
use crate::kit::many_css::{hex, hue};
use crate::kit::sect::Run;
use crate::{Num, Radius, Strs, Visual};

pub mod item;
pub mod live;
mod thumb;
mod view;

pub use item::{boxitem, BoxItem, BoxItems, BoxKind};
pub use live::{Deed, Kit, Mood, Shown, Wish};

pub struct BoxTie {
    pub read: Box<dyn Fn(&mut Shown)>,
    pub write: Box<dyn Fn(&Shown)>,
}

pub fn tie(read: impl Fn(&mut Shown) + 'static, write: impl Fn(&Shown) + 'static) -> BoxTie {
    BoxTie { read: Box::new(read), write: Box::new(write) }
}

pub type BoxScroll = std::rc::Rc<dyn Fn() -> (f64, f64)>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxSize(pub f64, pub f64);

impl<A: Into<Num>, B: Into<Num>> From<(A, B)> for BoxSize {
    fn from((wide, tall): (A, B)) -> BoxSize {
        BoxSize(wide.into().get(), tall.into().get())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoxNames(pub String, pub String);

impl<A: ToString, B: ToString> From<(A, B)> for BoxNames {
    fn from((before, after): (A, B)) -> BoxNames {
        BoxNames(before.to_string(), after.to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxPins(pub Vec<GalleryPin>);

impl<X: Into<Num>, Y: Into<Num>, T: ToString, const N: usize> From<[(X, Y, T); N]> for BoxPins {
    fn from(pins: [(X, Y, T); N]) -> BoxPins {
        BoxPins(pins.into_iter().map(|(x, y, text)| GalleryPin { x: x.into().get(), y: y.into().get(), text: text.to_string(), note: None, href: None }).collect())
    }
}

props! {
    Lightbox [
        "wide", "square", "tall",
        "card", "split", "story", "mini", "sheet", "medium",
        "stack", "row", "grid", "hidden",
        "zoom", "play", "like", "share", "copy", "download", "original", "rotate", "flip", "fill", "fullscreen", "info",
        "autoplay", "ends", "lens", "map", "dots", "address", "haptic", "sound",
    ] {
        src: String,
        alt: String,
        caption: String,
        full: String,
        trigger: N,
        thumb_class: String,
        image_class: String,
        text: String,
        title: String,
        about: String,
        author: String,
        avatar: String,
        date: String,
        place: String,
        price: String,
        badge: String,
        length: String,
        tags: Strs,
        facts: Texts,
        cta: String,
        href: String,
        link: String,
        tint: String,
        blur: String,
        pixels: BoxSize,
        poster: String,
        video: String,
        sound: String,
        web: String,
        pdf: String,
        code: String,
        lang: String,
        quote: String,
        by: String,
        after: String,
        names: BoxNames,
        spin: Strs,
        deep: String,
        srcset: String,
        sizes: String,
        subtitles: String,
        pins: BoxPins,
        items: BoxItems,
        layout: String,
        enter: String,
        shade: String,
        side: String,
        mark: String,
        show: String,
        hover: String,
        frame: String,
        ratio: String,
        most: Num,
        label: String,
        thumbs: String,
        tools: Strs,
        seconds: Num,
        group: String,
        focus_back: String,
        details: N,
        actions: N,
        comments: N,
        others: Vec<String>,
        mine: usize,
        screen: (f64, f64),
        scrolled: BoxScroll,
        onopen: GalleryOpen,
        onclose: Run,
        onchange: GalleryOpen,
        onlike: GalleryLike,
    }
}

const LAYOUTS: [&str; 7] = ["full", "card", "split", "story", "mini", "sheet", "medium"];
const ENTERS: [&str; 9] = ["grow", "fade", "zoom", "slide", "flip", "blur", "curtain", "sheet", "none"];
const SHADES: [&str; 7] = ["dark", "light", "blur", "color", "glass", "theater", "paper"];
const SHOWS: [&str; 4] = ["none", "under", "over", "hover"];
const HOVERS: [&str; 8] = ["zoom", "tilt", "shine", "lift", "glow", "dim", "color", "none"];
const FRAMES: [&str; 7] = ["mat", "polaroid", "black", "wood", "gold", "window", "film"];
const LOOKS: [&str; 4] = ["stack", "row", "grid", "hidden"];
const THUMB: &str = "group/thumb relative block w-full cursor-zoom-in overflow-hidden bg-stone-900/5 p-0 outline-none ring-1 ring-stone-900/10 transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:bg-white/5 dark:ring-white/10";
const FRAMED: &str = "group/thumb relative block w-full cursor-zoom-in focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-orange-600";
const THUMB_IMG: &str = "block size-full object-cover transition duration-300 group-hover/thumb:scale-105";
const THUMB_MARK: &str = "pointer-events-none absolute right-2 top-2 grid size-8 place-items-center rounded-full bg-stone-950/60 text-white opacity-0 backdrop-blur transition group-hover/thumb:opacity-100 group-focus-visible/thumb:opacity-100 [&_svg]:size-4";
const PLAIN: &str = "group/lb fixed inset-0 m-0 size-full max-h-none max-w-none overflow-hidden border-0 bg-transparent p-0 text-white opacity-0 transition-[opacity,overlay,display] transition-discrete duration-300 ease-out open:opacity-100 starting:open:opacity-0 backdrop:bg-stone-950/90 backdrop:opacity-0 backdrop:backdrop-blur-sm backdrop:transition-[opacity,overlay,display] backdrop:transition-discrete backdrop:duration-300 open:backdrop:opacity-100 starting:open:backdrop:opacity-0 [html:has(&:popover-open)]:overflow-hidden";
const PLAIN_HOLD: &str = "pointer-events-none absolute inset-x-2 inset-y-14 m-0 flex min-h-0 flex-col items-center justify-center gap-3 scale-90 transition duration-300 ease-[cubic-bezier(.2,.9,.25,1)] group-open/lb:scale-100 starting:group-open/lb:scale-90 motion-reduce:transition-none sm:inset-x-18";
const PLAIN_IMG: &str = "pointer-events-auto block min-h-0 w-auto max-w-[min(100%,80rem)] rounded-xl bg-stone-200 object-contain shadow-[0_40px_120px_-20px_rgba(0,0,0,0.8)]";
const PLAIN_BTN: &str = "fixed right-3 top-3 z-10 grid size-11 cursor-pointer place-items-center rounded-full bg-stone-950/60 text-white ring-1 ring-white/20 backdrop-blur-md transition hover:bg-stone-950/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white [&_svg]:size-5";
const VARS: &str = "ot-lb min-w-0 [--lb-p:#fff] [--lb-ink:#1c1917] [--lb-dim:#57534e] [--lb-line:rgb(28_25_23/0.12)] [--lb-wash:rgb(28_25_23/0.055)] dark:[--lb-p:#1c1917] dark:[--lb-ink:#fafaf9] dark:[--lb-dim:#a8a29e] dark:[--lb-line:rgb(255_255_255/0.14)] dark:[--lb-wash:rgb(255_255_255/0.07)]";

pub(super) struct Extra<N> {
    pub kids: Vec<N>,
    pub trigger: Option<N>,
    pub details: Option<N>,
    pub actions: Option<N>,
    pub comments: Option<N>,
}

pub(super) struct Packed([bool; 4]);

impl Packed {
    fn pack<N>(extra: Extra<N>) -> (Packed, Slots<N>) {
        let four = [extra.trigger, extra.details, extra.actions, extra.comments];
        let packed = Packed([four[0].is_some(), four[1].is_some(), four[2].is_some(), four[3].is_some()]);
        (packed, Slots { kids: extra.kids, reveal: None, panels: four.into_iter().flatten().collect() })
    }

    pub fn open<N>(&self, slots: Slots<N>) -> Extra<N> {
        let mut panels = slots.panels.into_iter();
        let [trigger, details, actions, comments] = self.0.map(|there| if there { panels.next() } else { None });
        Extra { kids: slots.kids, trigger, details, actions, comments }
    }

    pub fn beside(&self) -> bool {
        self.0[1] || self.0[2] || self.0[3]
    }

    pub fn own(&self) -> bool {
        self.0[0]
    }
}

fn known(given: Option<&String>, names: &[&'static str]) -> Option<&'static str> {
    given.map(|name| name.trim()).and_then(|name| names.iter().copied().find(|known| *known == name))
}

impl<N> Lightbox<N> {
    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn thumb_classes(&self) -> String {
        crate::tw(&cx(&[THUMB, self.look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"]), thumb_ratio(&self.look)]), self.thumb_class.as_deref())
    }

    pub(super) fn framed_classes(&self) -> String {
        crate::tw(&cx(&[FRAMED, thumb_ratio(&self.look)]), self.thumb_class.as_deref())
    }

    fn split(mut self) -> (Lightbox<()>, Extra<N>) {
        let kids = std::mem::take(&mut self.kids);
        let extra = Extra { kids, trigger: self.trigger.take(), details: self.details.take(), actions: self.actions.take(), comments: self.comments.take() };
        macro_rules! bare {
            ($($field:ident)*) => { Lightbox { look: self.look, kids: Vec::new(), trigger: None, details: None, actions: None, comments: None, $($field: self.$field,)* } };
        }
        let bare = bare!(src alt caption full thumb_class image_class text title about author avatar date place price badge length tags facts cta href link tint blur pixels poster video sound web pdf code lang
            quote by after names spin deep srcset sizes subtitles pins items layout enter shade side mark show hover frame ratio most label thumbs tools seconds group focus_back others mine screen
            scrolled onopen onclose onchange onlike);
        (bare, extra)
    }
}

impl Lightbox<()> {
    pub(super) fn lay(&self) -> &'static str {
        known(self.layout.as_ref(), &LAYOUTS).or_else(|| LAYOUTS.into_iter().find(|name| self.has(name))).unwrap_or("full")
    }

    pub(super) fn look_name(&self) -> &'static str {
        LOOKS.into_iter().find(|name| self.has(name)).unwrap_or(if self.text.is_some() { "link" } else { "one" })
    }

    pub(super) fn enter(&self, own: bool) -> &'static str {
        let usual = match (self.lay(), self.look_name()) {
            ("sheet", _) => "sheet",
            ("mini", _) => "slide",
            (_, "hidden") => "zoom",
            _ if own => "zoom",
            _ => "grow",
        };
        known(self.enter.as_ref(), &ENTERS).unwrap_or(usual)
    }

    pub(super) fn shade(&self) -> &'static str {
        known(self.shade.as_ref(), &SHADES).unwrap_or("dark")
    }

    pub(super) fn show(&self) -> &'static str {
        known(self.show.as_ref(), &SHOWS).unwrap_or(if self.frame.as_deref() == Some("polaroid") { "under" } else { "none" })
    }

    pub(super) fn hover(&self) -> &'static str {
        known(self.hover.as_ref(), &HOVERS).unwrap_or("zoom")
    }

    pub(super) fn frame(&self) -> Option<&'static str> {
        known(self.frame.as_ref(), &FRAMES)
    }

    pub(super) fn left(&self) -> bool {
        self.side.as_deref().map(str::trim) == Some("left")
    }

    pub(super) fn ratio(&self) -> Option<String> {
        let text = self.ratio.as_deref()?.replace(':', "/");
        let (wide, tall) = text.split_once('/').unwrap_or((&text, "1"));
        let (wide, tall) = (wide.trim().parse::<f64>().ok()?, tall.trim().parse::<f64>().ok()?);
        (wide.is_finite() && tall.is_finite() && wide > 0.0 && tall > 0.0).then(|| format!("{wide}/{tall}"))
    }

    pub(super) fn accent(&self) -> Option<&'static str> {
        self.look.color.map(|color| hex(hue(color)))
    }

    pub(super) fn vars(&self) -> String {
        self.look.finish(VARS)
    }
}

pub(super) fn icon<N>(icon: crate::icons::Icon) -> Kid<N> {
    Kid::from(Visual::from(icon))
}

pub fn light<N>(mut p: Lightbox<N>, id: String) -> Part<N> {
    let text = |part: Part<N>, name: &'static str, value: &str| part.set(name, value);
    let src = p.src.take().unwrap_or_default();
    let caption = p.caption.take();
    let alt = p.alt.take().or_else(|| caption.clone()).unwrap_or_default();
    let big = p.full.take().unwrap_or_else(|| src.clone());
    let picture = |class: &str, src: String, alt: &str| super::part("img", class).set("src", src).set("alt", alt).set("loading", "lazy").set("decoding", "async");
    let opener = p.trigger.take().map(Kid::Own).unwrap_or_else(|| {
        let mark = super::part("span", THUMB_MARK).set("aria-hidden", "true").add(icon(crate::icons::zoom_in()));
        let button = super::part("button", p.thumb_classes()).set("type", "button").set("popovertarget", id.clone()).set("aria-haspopup", "dialog");
        Kid::Part(button.set("aria-label", format!("Open {}", if alt.is_empty() { "picture" } else { alt.as_str() })).add(picture(THUMB_IMG, src, "")).add(mark))
    });
    let hide = |class: &str| super::part("button", class).set("type", "button").set("popovertarget", id.clone()).set("popovertargetaction", "hide");
    let veil = hide("absolute inset-0 size-full cursor-default border-0 bg-transparent p-0").set("tabindex", "-1").set("aria-hidden", "true");
    let figure = super::part("figure", PLAIN_HOLD)
        .add(picture(&crate::tw(PLAIN_IMG, p.image_class.as_deref()), big, &alt))
        .all(caption.clone().map(|caption| super::part("figcaption", "pointer-events-auto max-w-prose shrink-0 px-4 text-center text-sm text-white/85").say(caption)));
    let pop = super::part("div", PLAIN).set("id", id.clone()).set("popover", "auto").set("role", "dialog").set("aria-modal", "true");
    let mut pop = text(pop, "aria-label", caption.as_deref().filter(|caption| !caption.is_empty()).unwrap_or("Picture"))
        .add(veil)
        .add(figure)
        .add(hide(PLAIN_BTN).set("aria-label", "Close").add(icon(crate::icons::x())));
    pop.main = true;
    super::part("div", p.look.finish("min-w-0")).add(opener).add(pop)
}

#[macro_export]
macro_rules! lightbox {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_lightbox!([$($o)*] $b [$($o)*] $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start lightbox Lightbox; src: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start lightbox Lightbox; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_lightbox {
    ([] [] $o:tt $p:ident $a:tt) => { $crate::__lightbox_light!($p $a) };
    ([src $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([alt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([caption $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([full $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([trigger $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([thumb_class $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([image_class $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([(wide) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([(square) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([(tall) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([($(sharp)? $(rounded)? $(pill)? $(round)?) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_lightbox!([$($r)*] $($n)*) };
    ([$($x:tt)*] $b:tt $o:tt $p:ident $a:tt) => { $crate::__lightbox_rich!($b $o $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __lightbox_light {
    ($p:ident [$($a:tt)*]) => {{
        let __id: ::std::string::String = $p.look.id_with("lightbox", &uid());
        $p.trigger = $p.trigger.take().map(|__own| $crate::__aim!(__own, $crate::kit::overlay::PLAIN_TRIGGER, ["popovertarget": ::core::clone::Clone::clone(&__id), aria-haspopup: "dialog",]));
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            $crate::kit::lightbox::light($p, __id),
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
macro_rules! __lightbox_tie {
    ($ties:ident) => {};
    ($ties:ident {$field:ident $v:expr} $($r:tt)*) => {
        let __bound = $v;
        $ties.borrow_mut().push($crate::kit::lightbox::tie(
            move |__shown| __shown.$field = ::core::convert::Into::into(__bound.get()),
            move |__shown| {
                let __new = ::core::convert::Into::into(::core::clone::Clone::clone(&__shown.$field));
                if __bound.get() != __new {
                    __bound.set(__new);
                }
            },
        ));
        $crate::__lightbox_tie!($ties $($r)*);
    };
    ($ties:ident $x:tt $($r:tt)*) => { $crate::__lightbox_tie!($ties $($r)*); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __lightbox_hooks {
    ([] $p:ident $uid:ident $id:ident $read:ident $write:ident) => {};
    ([group $($r:tt)*] $p:ident $uid:ident $($n:tt)*) => {
        let __trip = share("ot-lightbox-groups", ::std::vec::Vec::<[::std::string::String; 3]>::new());
        let __line = [$p.group.take().unwrap_or_default(), $uid.clone(), $p.packed()];
        {
            let (__line, __name) = (__line.clone(), $uid.clone());
            effect(__line.clone(), move || {
                let mut __all = __trip.get();
                match __all.iter_mut().find(|__old| __old[1] == __name) {
                    ::core::option::Option::Some(__old) => *__old = __line,
                    ::core::option::Option::None => __all.push(__line),
                }
                __trip.set(__all);
            });
            let __name = $uid.clone();
            effect_with_cleanup((), move || move || {
                let __rest: ::std::vec::Vec<[::std::string::String; 3]> = __trip.get().into_iter().filter(|__old| __old[1] != __name).collect();
                __trip.set(__rest);
            });
        }
        $p.gather(&__trip.get(), &__line);
        $crate::__lightbox_hooks!([$($r)*] $p $uid $($n)*);
    };
    ([(address) $($r:tt)*] $p:ident $uid:ident $id:ident $read:ident $write:ident) => {
        {
            let (__many, __start) = ($p.count(), $id.clone());
            let (__see, __put) = (::std::rc::Rc::clone(&$read), ::std::rc::Rc::clone(&$write));
            effect_with_cleanup((), move || {
                let __visit = move |__hash: ::std::string::String| {
                    let mut __now = __see();
                    if $crate::kit::lightbox::live::visited(&mut __now, &__hash, &__start, __many) {
                        __put(__now);
                    }
                };
                __visit(navigate::hash());
                let __watch = navigate::follow(move |_| __visit(navigate::hash()));
                move || __watch.stop()
            });
            let (__now, __start, __ran) = ($read(), $id.clone(), keep(false));
            effect((__now.open, __now.at), move || {
                let __first = !__ran.get();
                __ran.set(true);
                if __first && !__now.open {
                    return;
                }
                if let ::core::option::Option::Some(__next) = $crate::kit::lightbox::live::address(&__now, &navigate::href(), &__start) {
                    navigate::replace(&__next);
                }
            });
        }
        $crate::__lightbox_hooks!([$($r)*] $p $uid $id $read $write);
    };
    ([$x:tt $($r:tt)*] $($n:tt)*) => { $crate::__lightbox_hooks!([$($r)*] $($n)*); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __lightbox_ask {
    ($run:ident $ask:expr) => {
        let __asked = $ask;
        if let ::core::option::Option::Some($crate::kit::tick::Ask::Film(__reel)) = __asked {
            $crate::__film_reel!($run __reel);
        } else if let ::core::option::Option::Some($crate::kit::tick::Ask::Box(__wish)) = __asked {
            let __mine = ::std::rc::Rc::clone($run);
            let __told = move |__good: bool, __yes: &'static str, __no: &'static str| {
                let __say = if __good { __yes } else { __no };
                __go(&__mine, &$crate::kit::tick::Act::Box($crate::kit::lightbox::Deed::Told(__say)), &::core::default::Default::default());
            };
            match __wish {
                $crate::kit::lightbox::Wish::Copy(__url) => clipboard::write_then(&$crate::kit::lightbox::live::whole(&__url, &navigate::href()), move |__done| __told(__done.is_ok(), "Link copied", "The browser did not allow copying")),
                $crate::kit::lightbox::Wish::Share(__title, __url) => {
                    let __url = $crate::kit::lightbox::live::whole(&__url, &navigate::href());
                    let __sent = share::Content { title: &__title, text: "", url: &__url };
                    if share::can(&__sent) {
                        share::send(&__sent, |_| {});
                    } else {
                        clipboard::write_then(&__url, move |__done| __told(__done.is_ok(), "Link copied, ready to share", "Sharing is not allowed here"));
                    }
                }
                $crate::kit::lightbox::Wish::Full(__id, true) => fullscreen::enter(&__id, move |__done| if __done.is_err() { __told(false, "", "Full screen is not allowed here") }),
                $crate::kit::lightbox::Wish::Full(_, false) => fullscreen::exit(),
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __lightbox_rich {
    ([$($b:expr)?] [$($o:tt)*] $p:ident [$($a:tt)*]) => {{
        let __own: State<$crate::kit::lightbox::Shown> = state($crate::kit::lightbox::Shown::default());
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("lightbox", &__uid);
        $p.look.id = ::core::option::Option::Some(__id.clone());
        let __ties = ::std::cell::RefCell::new(::std::vec::Vec::<$crate::kit::lightbox::BoxTie>::new());
        $crate::__lightbox_tie!(__ties $({open $b})? $($o)*);
        let __ties = ::std::rc::Rc::new(__ties.into_inner());
        let __told = ::std::rc::Rc::clone(&__ties);
        let __read: ::std::rc::Rc<dyn ::core::ops::Fn() -> $crate::kit::lightbox::Shown> = ::std::rc::Rc::new(move || {
            let mut __shown = __own.get();
            for __tie in __ties.iter() { (__tie.read)(&mut __shown); }
            __shown
        });
        let __write: ::std::rc::Rc<dyn ::core::ops::Fn($crate::kit::lightbox::Shown)> = ::std::rc::Rc::new(move |__new: $crate::kit::lightbox::Shown| {
            for __tie in __told.iter() { (__tie.write)(&__new); }
            __own.set(__new);
        });
        let __room = window::size();
        $p.screen = ::core::option::Option::Some((__room.width, __room.height));
        $p.scrolled = ::core::option::Option::Some(::std::rc::Rc::new(|| {
            let __at = window::scroll();
            (__at.x, __at.y)
        }));
        $crate::__lightbox_hooks!([$($o)*] $p __uid __id __read __write);
        $p.trigger = $p.trigger.take().map(|__own| $crate::__aim!(__own, $crate::kit::overlay::PLAIN_TRIGGER, ["popovertarget": ::core::clone::Clone::clone(&__id), aria-haspopup: "dialog",]));
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::lightbox::Kit, $crate::kit::Lightbox<Node>, $p, move || __read(), move |__new| __write(__new), __attrs, __lightbox_ask)
    }};
}
