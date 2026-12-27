pub mod draw;
pub mod formula;
pub mod live;

use crate::kit::alert::words::Kind;
use crate::kit::alert::{bright, deep, shade, worn, BRIGHT, DAY, DEEP, NIGHT, OWN_DEEP, OWN_SHADE, STEEL};
use crate::kit::cx;
use crate::kit::feedback::default_icon;
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::sect::Bell;
use crate::{Color, Num, Radius, Strs, Variant, Visual};
use live::Kit;

pub const KIND_WORDS: [&str; 19] = [
    "note", "tip", "important", "caution", "question", "example", "quote", "bug", "todo", "experiment", "deprecated", "new", "since", "security", "performance", "accessibility", "ai", "summary", "discovery",
];
pub const LAYOUTS: [&str; 6] = ["card", "tab", "corner", "big", "spot", "margin"];
pub const SKINS: [&str; 13] = ["paper", "tape", "sticky", "terminal", "blueprint", "chalk", "handwritten", "neon", "aurora", "crystal", "holo", "clay", "metal"];
pub const BARS: [&str; 6] = ["solid", "gradient", "dashed", "dotted", "double", "none"];

props! {
    Callout [
        "plain",
        "note", "tip", "important", "caution", "question", "example", "quote", "bug", "todo", "experiment", "deprecated", "new", "since", "security", "performance", "accessibility", "ai", "summary", "discovery",
        "card", "tab", "corner", "big", "spot", "margin", "left", "right",
        "paper", "tape", "sticky", "terminal", "blueprint", "chalk", "handwritten", "neon", "aurora", "crystal", "holo", "clay", "metal",
        "named", "numbered", "fold", "closed", "columns", "drawn", "copy", "helpful",
    ] {
        title: String,
        text: String,
        icon: Visual,
        title_class: String,
        text_class: String,
        icon_class: String,
        kind: String,
        tint: String,
        bar: String,
        lang: String,
        level: Num,
        name: String,
        badge: String,
        since: String,
        stamp: String,
        number: String,
        back: String,
        points: Strs,
        steps: Strs,
        checks: Strs,
        code: String,
        code_lang: String,
        dos: Strs,
        donts: Strs,
        dos_title: String,
        donts_title: String,
        compare: Texts,
        term: String,
        spoken: String,
        formula: String,
        image: String,
        alt: String,
        caption: String,
        media: N,
        by: String,
        role: String,
        avatar: String,
        more: String,
        link: String,
        see: Texts,
        see_title: String,
        anchor: String,
        footer: N,
        vote: String,
        thanks: String,
        onvote: Bell<bool>,
        oncheck: Bell<(usize, bool)>,
        remember: String,
        head_class: String,
        body_class: String,
        badge_class: String,
        name_class: String,
        code_class: String,
        media_class: String,
        link_class: String,
        footer_class: String,
    }
}

const TEXTS: [&str; 5] = ["text-xs leading-[1.65]", "text-[13px] leading-[1.65]", "text-[15px] leading-[1.7]", "text-base leading-[1.7]", "text-lg leading-[1.65]"];
const HAND_TEXTS: [&str; 5] = ["text-[13px] leading-[1.55]", "text-[15px] leading-[1.55]", "text-[17px] leading-[1.55]", "text-lg leading-[1.55]", "text-xl leading-[1.55]"];
const CODE_TEXTS: [&str; 5] = ["text-[11px] leading-[1.65]", "text-xs leading-[1.65]", "text-[13px] leading-[1.65]", "text-sm leading-[1.65]", "text-base leading-[1.65]"];
const PADS: [&str; 5] = ["py-2.5 pe-3.5", "py-3 pe-4", "pt-3.5 pb-[.9375rem] pe-5", "py-4 pe-6", "py-5 pe-7"];
const AFTER_BAR: [&str; 5] = ["ps-[1.375rem]", "ps-6", "ps-[1.625rem]", "ps-7", "ps-8"];
const NO_BAR: [&str; 5] = ["ps-3.5", "ps-4", "ps-5", "ps-6", "ps-7"];
const CORNERS: [(&str, &str); 5] = [
    ("rounded-[10px]", "[--as-r:10px]"),
    ("rounded-[12px]", "[--as-r:12px]"),
    ("rounded-[14px]", "[--as-r:14px]"),
    ("rounded-[16px]", "[--as-r:16px]"),
    ("rounded-[18px]", "[--as-r:18px]"),
];
const RADII: [&str; 6] = ["[--as-r:0px]", "[--as-r:.375rem]", "[--as-r:.5rem]", "[--as-r:.75rem]", "[--as-r:1rem]", "[--as-r:1.75rem]"];

const INK: &str = "[--al-m:#1c1917] [--al-d:#44403c] [--as-w:7%] dark:[--al-m:#fafaf9] dark:[--al-d:#d6d3d1] dark:[--as-w:12%]";
const SHARE: &str = "[--al-q:68%] dark:[--al-q:62%]";
const SHARE_LOW: &str = "[--al-q:63%] dark:[--al-q:61%]";
const NOTE: &str = "[--al-m:#1c1917] [--al-d:#44403c] [--al-p:#fbf6e8] [--al-k:88%] [--al-q:58%]";
const INK_MORE: &str = "[--al-p:#fff] [--al-k:90%] dark:[--al-p:#1c1917] dark:[--al-k:80%] dark:[--al-shine:.14]";
const SNOW: &str = "[--al-m:#fff] [--al-d:rgb(255_255_255/.88)] [--al-p:#0f172a] [--al-k:46%] [--al-q:46%]";

const TINT: &str = "bg-[color:color-mix(in_oklab,var(--al-h)_var(--as-w),transparent)]";
const LINE: &str = "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-h)_calc(var(--as-w,7%)*3.5),transparent)]";
const BAR: &str = "before:absolute before:w-[var(--as-bar,3px)] before:rounded-full";
const BAR_IN: &str = "before:inset-y-[.95em] before:start-2.5";
const BAR_EDGE: &str = "before:inset-y-0 before:start-0";
const BAR_HUE: &str = "before:bg-[var(--al-h)]";
const BAR_WHITE: &str = "before:bg-current/45";

const TITLE: &str = "m-0 flex items-start gap-2 font-semibold tracking-[-0.005em] text-[color:color-mix(in_oklab,var(--al-h)_var(--al-q),var(--al-m))]";
const SPOT_TITLE: &str = "flex-col items-center gap-1.5 text-center text-balance text-[1.22em] leading-[1.4]";
const ICON: &str = "inline-flex h-[1lh] shrink-0 items-center [&_svg]:size-[1.15em]";
const ICON_HUE: &str = "text-[color:color-mix(in_oklab,var(--al-h)_var(--al-q),var(--al-m))]";
const TEXT: &str = "m-0 [overflow-wrap:anywhere]";
const TEXT_MARKS: &str = "[&_a]:font-medium [&_a]:underline [&_a]:decoration-current/35 [&_a]:underline-offset-[.2em] [&_a:hover]:decoration-current [&_code]:rounded-[.35em] [&_code]:bg-current/10 [&_code]:px-1 [&_code]:text-[.9em] [:where(&>p+*)]:mt-2";

struct Paint {
    ink: &'static str,
    fill: &'static str,
    line: &'static str,
    bar: Option<&'static str>,
    edge: bool,
}

pub fn dusk(hue: &str) -> &'static str {
    match hue {
        "slate" => "dark:[--al-h:#94a3b8]",
        "ink" | "gray" | "zinc" | "neutral" | "stone" => "dark:[--al-h:#a8a29e]",
        _ => "",
    }
}

const FLAT: Paint = Paint { ink: INK, fill: TINT, line: "", bar: Some(BAR_HUE), edge: false };

fn paint(variant: Option<Variant>) -> Paint {
    match variant {
        Some(Variant::Outline | Variant::Ghost | Variant::Link) => Paint { fill: "bg-transparent", edge: true, ..FLAT },
        Some(Variant::Solid) => Paint { ink: DEEP, fill: "bg-[var(--al-f)]", bar: Some(BAR_WHITE), ..FLAT },
        Some(Variant::Raised | Variant::Shadow | Variant::Glow) => Paint {
            fill: "bg-[var(--al-p)]",
            line: match variant {
                Some(Variant::Glow) => "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-h)_36%,transparent),0_0_34px_-8px_var(--al-h)]",
                _ => "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-m)_9%,transparent),0_1px_2px_rgb(28_25_23/.05),0_12px_26px_-16px_rgb(28_25_23/.28)]",
            },
            ..FLAT
        },
        Some(Variant::Dashed) => Paint { fill: "bg-[color:color-mix(in_oklab,var(--al-h)_3%,transparent)]", line: "border border-dashed border-[color:color-mix(in_oklab,var(--al-h)_50%,transparent)]", bar: None, ..FLAT },
        Some(Variant::Gradient) => Paint {
            fill: "bg-[image:linear-gradient(to_right,color-mix(in_oklab,var(--al-h)_calc(var(--as-w)*1.7),transparent),color-mix(in_oklab,var(--al-h)_calc(var(--as-w)*.25),transparent)_85%)]",
            edge: true,
            ..FLAT
        },
        Some(Variant::Glass) => Paint {
            fill: "bg-[color:color-mix(in_oklab,color-mix(in_oklab,var(--al-h)_10%,var(--al-p))_58%,transparent)] backdrop-blur-xl backdrop-saturate-150",
            line: "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-m)_10%,transparent),inset_0_1px_0_rgb(255_255_255/.3)]",
            ..FLAT
        },
        _ => FLAT,
    }
}

impl<N> Callout<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn own_kind(&self) -> Option<Kind> {
        KIND_WORDS.into_iter().find(|word| self.has(word)).or(self.kind.as_deref()).and_then(Kind::of)
    }

    pub fn color(&self) -> Color {
        self.look.color.or(self.own_kind().map(|kind| kind.color)).unwrap_or(Color::Info)
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    pub fn layout(&self) -> Option<&'static str> {
        LAYOUTS.into_iter().find(|layout| self.has(layout))
    }

    pub fn bar_name(&self) -> Option<&'static str> {
        let asked = self.bar.as_deref()?.trim();
        BARS.into_iter().find(|bar| *bar == asked)
    }

    pub fn styled(&self) -> bool {
        let words = self.look.words.iter().any(|word| *word != "plain" && !KIND_WORDS.contains(word));
        let head = self.tint.is_some() || self.bar.is_some() || self.name.is_some() || self.badge.is_some() || self.since.is_some() || self.stamp.is_some() || self.number.is_some() || self.back.is_some() || self.anchor.is_some();
        let lists = self.points.is_some() || self.steps.is_some() || self.checks.is_some() || self.dos.is_some() || self.donts.is_some() || self.compare.is_some() || self.see.is_some();
        let parts = self.code.is_some() || self.term.is_some() || self.formula.is_some() || self.image.is_some() || self.media.is_some() || self.by.is_some() || self.avatar.is_some() || self.link.is_some();
        let ends = self.footer.is_some() || self.vote.is_some() || self.onvote.is_some() || self.remember.is_some() || self.head_class.is_some() || self.body_class.is_some();
        words || head || lists || parts || ends
    }

    pub fn icon_now(&mut self) -> Option<Visual> {
        let given = self.icon.take();
        let known = || match self.own_kind() {
            Some(kind) => kind.icon(),
            None if self.skin() == Some("terminal") => Visual::from("❯"),
            None => default_icon(self.color()),
        };
        (!self.has("plain")).then(|| given.unwrap_or_else(known))
    }

    fn barred(&self) -> Option<&'static str> {
        let theirs = self.look.class.as_deref();
        let bare = matches!(self.layout(), Some("card" | "tab" | "corner" | "big" | "spot" | "margin")) || worn(theirs, "border") || worn(theirs, "ring") || self.bar_name() == Some("none");
        let skin = matches!(self.skin(), None | Some("neon" | "aurora" | "holo"));
        paint(self.look.variant).bar.filter(|_| skin && (!bare || self.bar.is_some() && self.bar_name() != Some("none")))
    }

    pub fn filled(&self) -> Option<&'static str> {
        let solid = self.look.variant == Some(Variant::Solid) && self.skin().is_none() && self.layout() != Some("margin");
        solid.then(|| if self.tint.is_none() && bright(self.color()) { "bright" } else { "deep" })
    }

    pub fn root_class(&self, styled: bool) -> String {
        let look = &self.look;
        let (layout, skin, kind) = (self.layout(), self.skin(), hue(self.color()));
        let paint = paint(look.variant);
        let bar = self.barred();
        let own = self.tint.is_some();
        let ink = match skin {
            Some("neon" | "terminal") => NIGHT,
            Some("blueprint" | "chalk") => SNOW,
            Some("paper") => DAY,
            Some("sticky") => NOTE,
            Some("metal") => STEEL,
            _ if paint.ink == DEEP && !own && bright(self.color()) => BRIGHT,
            _ => paint.ink,
        };
        let theirs = look.class.as_deref();
        let surface = match (skin, layout) {
            (Some("handwritten"), _) | (None, Some("margin")) => "bg-transparent".to_string(),
            (Some(_), _) => String::new(),
            _ => {
                let framed = matches!(layout, Some("card" | "tab" | "corner" | "spot")) && paint.line.is_empty() && !worn(theirs, "border") && !worn(theirs, "ring");
                cx(&[paint.fill, if framed { LINE } else { paint.line }])
            }
        };
        let (corner, radius) = match look.radius {
            Some(radius) => (radius.class(), radius.pick(RADII)),
            None => look.pick(CORNERS),
        };
        let corner = match (look.radius, skin) {
            (Some(Radius::Full), _) => "rounded-[1.75rem]",
            (None, Some("sticky" | "tape" | "handwritten")) => "",
            (None, Some("blueprint" | "paper")) => "rounded-[4px]",
            (None, Some("chalk")) => "rounded-[9px]",
            (None, None) if paint.edge && layout.is_none() => match look.variant {
                Some(Variant::Gradient) => "rounded-e-[14px]",
                _ => "",
            },
            _ => corner,
        };
        let pads = match (layout, skin) {
            (Some("margin"), None) => "pt-3 pb-1",
            (Some("tab"), _) => "pt-6 pb-4 px-5",
            (Some("spot"), _) => "py-8 px-7 text-center",
            (_, Some("paper")) => "pt-[.72rem] pb-4 ps-[3.4rem] pe-5",
            (_, Some("terminal")) => "pt-[2.9rem] pb-4 px-5",
            (_, Some("metal")) => "py-5 px-8",
            (_, Some("blueprint" | "chalk" | "sticky" | "tape")) => "py-5 px-6",
            (_, Some("handwritten")) => "py-4 px-6",
            _ if paint.edge && skin.is_none() && layout.is_none() => match look.variant {
                Some(Variant::Gradient) => "py-3.5 ps-5 pe-5",
                _ => "py-0.5 ps-5",
            },
            _ => "",
        };
        let pads = if pads.is_empty() { cx(&[look.pick(PADS), look.pick(if bar.is_some() { AFTER_BAR } else { NO_BAR })]) } else { pads.to_string() };
        let place = match layout {
            Some("margin") => "mt-5 mb-4 w-full sm:float-end sm:clear-end sm:mt-1 sm:ms-7 sm:mb-3 sm:w-[min(15rem,40%)]",
            _ if self.has("left") => "my-4 w-full sm:float-start sm:clear-start sm:mt-1.5 sm:me-6 sm:w-[min(20rem,46%)]",
            _ if self.has("right") => "my-4 w-full sm:float-end sm:clear-end sm:mt-1.5 sm:ms-6 sm:w-[min(20rem,46%)]",
            Some("tab") => "mt-7 mb-4 w-full",
            _ => "my-4 w-full",
        };
        let drawn = match bar {
            Some(bar) if !styled => cx(&[BAR, if paint.edge { BAR_EDGE } else { BAR_IN }, bar]),
            Some(BAR_WHITE) => "[--as-b:color-mix(in_oklab,currentColor_45%,transparent)]".to_string(),
            _ => String::new(),
        };
        look.finish(&cx(&[
            if styled { "ot-as" } else { "" },
            "relative min-w-0 text-[color:var(--al-d)]",
            place,
            match (layout, skin) {
                (_, Some("sticky" | "chalk" | "handwritten")) => look.pick(HAND_TEXTS),
                (_, Some("terminal")) => look.pick(CODE_TEXTS),
                (Some("margin"), _) => look.pick(CODE_TEXTS),
                _ => look.pick(TEXTS),
            },
            &pads,
            corner,
            if own { OWN_SHADE } else { shade(kind) },
            if ink == INK && !own { dusk(kind) } else { "" },
            ink,
            match skin {
                _ if ink != INK => "",
                Some("crystal" | "aurora" | "clay") => SHARE_LOW,
                _ => SHARE,
            },
            if ink == INK && (styled || paint.fill.contains("--al-p")) { INK_MORE } else { "" },
            if styled || ink == DEEP || ink == BRIGHT {
                if own { OWN_DEEP } else { deep(kind) }
            } else {
                ""
            },
            if styled { radius } else { "" },
            &surface,
            &drawn,
            if self.anchor.is_some() || look.id.is_some() { "scroll-mt-24" } else { "" },
        ]))
    }

    pub fn icon_classes(&self) -> String {
        crate::tw(&cx(&[ICON, ICON_HUE]), self.icon_class.as_deref())
    }

    pub fn title_classes(&self) -> String {
        let spot = (self.layout() == Some("spot")).then_some(SPOT_TITLE);
        crate::tw(&crate::tw(TITLE, spot), self.title_class.as_deref())
    }

    pub fn text_classes(&self, marks: bool) -> String {
        crate::tw(&cx(&[TEXT, if marks { TEXT_MARKS } else { "" }]), self.text_class.as_deref())
    }

    pub fn kit(&mut self) -> Kit {
        let ticked = self.checks.iter().flat_map(|checks| checks.0.iter().enumerate()).filter(|(_, text)| draw::ticked(text).0).map(|(at, _)| at).collect();
        Kit { remember: self.remember.clone(), ticked, code: self.code.clone(), anchor: self.anchor.clone(), oncheck: self.oncheck.take(), onvote: self.onvote.take() }
    }
}

#[macro_export]
macro_rules! callout {
    (@view $p:ident $a:tt $b:tt []) => { $crate::__callout!(@light $p $a) };
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__callout!(@rich $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start callout Callout; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start callout Callout; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __callout {
    (@raise $part:expr, $own:ident, $tell:ident) => {
        $crate::kit::alert::raise(
            $part,
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Callout(__deed) = __act else { continue };
                    let __tell = ::core::clone::Clone::clone(&$tell);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __tell(&__deed, __e.checked))) });
                }
                let mut __node = Node::element(__bare.tag, __attrs, __bare.kids);
                if __bare.main {
                    __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut $own));
                }
                __node
            },
            |__svg| markup(__svg),
        )
    };
    (@light $p:ident $a:tt) => {{
        let (mut __own, _) = $crate::__card!(@own $a);
        let __kit = $p.kit();
        let __part = $p.draw(&__kit, &::core::default::Default::default(), false);
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::callout::live::Deed, bool)> = ::std::rc::Rc::new(move |__deed, __checked| {
            __kit.act(&mut ::core::default::Default::default(), __deed, __checked);
        });
        $crate::__callout!(@raise __part, __own, __tell)
    }};
    (@rich $p:ident $a:tt) => {{
        struct __Run {
            kit: $crate::kit::callout::live::Kit,
            mood: State<$crate::kit::callout::live::Mood>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        fn __go(hub: &__Hub, deed: &$crate::kit::callout::live::Deed, checked: bool) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, checked);
            if __mood != __before {
                run.mood.set(__mood);
            }
            for __ask in __done.asks {
                match __ask {
                    $crate::kit::callout::live::Ask::Copy(__name, __text) => {
                        let __text = if __name == "link" { $crate::kit::callout::live::address(&navigate::href(), &__text) } else { __text };
                        let __hub = ::core::clone::Clone::clone(hub);
                        clipboard::write_then(&__text, move |__end| __go(&__hub, &$crate::kit::callout::live::Deed::Copied(__name, __end.is_ok()), false));
                    }
                    $crate::kit::callout::live::Ask::Keep(__name, __text) => storage::local::set(&__name, &__text),
                }
            }
            if let ::core::option::Option::Some((__wait, __next)) = __done.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, false));
            }
        }
        fn __draw(mut p: $crate::kit::Callout<Node>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __mood: State<$crate::kit::callout::live::Mood> = state($crate::kit::callout::live::Mood::default());
            let __kit = p.kit();
            let __name = __kit.remember.clone();
            let __part = p.draw(&__kit, &__mood.get(), true);
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood }));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect((), move || __go(&__mine, &$crate::kit::callout::live::Deed::Wake(__name.as_deref().and_then(storage::local::get)), false));
            let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::callout::live::Deed, bool)> = ::std::rc::Rc::new(move |__deed, __checked| __go(&__hub, __deed, __checked));
            $crate::__callout!(@raise __part, own, __tell)
        }
        let (__own, _) = $crate::__card!(@own $a);
        __draw($p, __own)
    }};
}
