use crate::kit::button::{Bit, Btn};
use crate::kit::{app, cx};
use crate::{Num, Radius, Variant, Visual};

const SMOOTH: &str = "@media (prefers-reduced-motion:no-preference){html:has([data-backtop-smooth]){scroll-behavior:smooth}}";
const LAYER: &str = ":where(.ot-t){position:absolute;inset:0;border-radius:inherit;pointer-events:none;z-index:-1}";
const RING: &str = "@property --ot-read{syntax:\"<angle>\";inherits:false;initial-value:0deg}@keyframes ot-top-ring{to{--ot-read:360deg}}.ot-top-ring{inset:-6px;padding:3px;background:conic-gradient(currentColor var(--ot-read),color-mix(in oklab,currentColor 22%,transparent) 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}@supports(animation-timeline:scroll()){.ot-top-ring{animation:ot-top-ring 1ms linear both;animation-timeline:scroll(root)}}";
const LEVEL: &str = "@keyframes ot-top-level{from{clip-path:inset(100% 0 0 0)}to{clip-path:inset(0)}}.ot-top-level{background:color-mix(in oklab,currentColor 30%,transparent);clip-path:inset(100% 0 0 0)}@supports(animation-timeline:scroll()){.ot-top-level{animation:ot-top-level 1ms linear both;animation-timeline:scroll(root)}}";
const PERCENT: &str = "@property --ot-pc{syntax:\"<integer>\";inherits:false;initial-value:0}@keyframes ot-top-pc{to{--ot-pc:100}}.ot-top-pc{display:none;font-variant-numeric:tabular-nums}.ot-top-pc::after{counter-reset:ot-pc var(--ot-pc);content:counter(ot-pc) \"%\"}@supports(animation-timeline:scroll()){.ot-top-pc{display:inline}.ot-top-pc::after{animation:ot-top-pc 1ms linear both;animation-timeline:scroll(root)}}";
const INSIDE: &str = "@supports(animation-timeline:scroll()){[data-top~=inside]>.ot-top-pc{position:absolute;inset:0;display:grid;place-items:center;font-size:.72rem;transition:opacity .2s,scale .3s}[data-top~=inside]>.ot-icon{opacity:0;scale:.4;transition:opacity .2s,scale .3s}[data-top~=inside]:is(:hover,:focus-visible)>.ot-top-pc{opacity:0;scale:.4}[data-top~=inside]:is(:hover,:focus-visible)>.ot-icon{opacity:1;scale:1}}";
const HIDE: &str = "@keyframes ot-top-hide{to{opacity:0;visibility:hidden;transform:translateY(1rem) scale(.9)}}";
const ZOOM: &str = "@media(prefers-reduced-motion:no-preference){[data-top~=zoom]>.ot-icon{transition:translate .5s cubic-bezier(.3,.9,.3,1),opacity .3s}[data-top~=zoom]:active>.ot-icon{translate:0 -220%;opacity:0;transition-duration:.18s}}";

props! {
    Backtop [
        "left", "center", "wide", "smooth", "always", "edge", "ring", "percent", "level", "hide_end", "zoom", "inline", "phone_only", "desktop_only",
        "ripple", "spotlight", "tilt", "magnetic", "beam", "aurora", "pulse", "shimmer", "neon", "burst", "roll", "liquid", "sparkle", "jelly", "glitch",
        "expand", "caps", "lift", "shine", "touch",
    ] {
        label: String,
        icon: Visual,
        href: String,
        down: String,
        down_label: String,
        after: Num,
        offset: Num,
        raise: Num,
        tip: String,
        motion: String,
        text_class: String,
    }
}

impl<N> Backtop<N> {
    fn after(&self) -> f64 {
        self.after.map_or(200.0, |after| after.get().max(0.0))
    }

    fn reveal(&self) -> String {
        let (shows, hides) = (!self.look.has("always"), self.look.has("hide_end"));
        let when = "supports-[animation-timeline:scroll()]:";
        let show = format!("{}px_{}px", self.after(), self.after() + 200.0);
        let end = "calc(100%_-_220px)_calc(100%_-_90px)";
        let (names, fills, ranges) = match (shows, hides) {
            (false, false) => return String::new(),
            (true, false) => ("ot-backtop", "both", show),
            (false, true) => ("ot-top-hide", "forwards", end.to_string()),
            (true, true) => ("ot-backtop,ot-top-hide", "both,forwards", format!("{show},{end}")),
        };
        format!("{when}[animation-name:{names}] {when}[animation-duration:1ms] {when}[animation-timing-function:linear] {when}[animation-fill-mode:{fills}] {when}[animation-timeline:scroll(root)] {when}[animation-range:{ranges}]")
    }

    fn place(&self) -> String {
        let look = &self.look;
        if look.has("inline") {
            return "relative".into();
        }
        let side = match (look.has("edge"), look.has("left"), look.has("center")) {
            (true, true, _) => "left-0",
            (true, ..) => "right-0",
            (_, true, _) => "left-4 sm:left-6",
            (.., true) => "left-1/2 -translate-x-1/2",
            _ => "right-4 sm:right-6",
        };
        let shown = if look.has("phone_only") { "sm:hidden" } else if look.has("desktop_only") { "max-sm:hidden" } else { "" };
        let mut place = cx(&["fixed bottom-[max(1rem,env(safe-area-inset-bottom))] z-[70] sm:bottom-6", side, shown, &self.reveal()]);
        let gap = self.offset.map(Num::get);
        if let Some(gap) = gap.filter(|_| !look.has("center") && !look.has("edge")) {
            let side = if look.has("left") { "left" } else { "right" };
            place = crate::tw(&place, Some(&format!("{side}-[{gap}px] sm:{side}-[{gap}px]")));
        }
        if gap.is_some() || self.raise.is_some() {
            let up = gap.unwrap_or(24.0) + self.raise.map_or(0.0, Num::get);
            place = crate::tw(&place, Some(&format!("bottom-[calc({up}px+env(safe-area-inset-bottom))] sm:bottom-[calc({up}px+env(safe-area-inset-bottom))]")));
        }
        place
    }

    pub fn paired(&self) -> bool {
        self.down.is_some()
    }

    pub fn pair_class(&self) -> String {
        cx(&["flex flex-col gap-2", &self.place()])
    }

    fn wide(&self) -> bool {
        self.look.has("wide") || self.look.has("expand") || self.look.has("edge")
    }

    pub fn smooth(&self) -> Option<&'static str> {
        self.look.has("smooth").then_some("")
    }

    pub fn marks(&self) -> Option<String> {
        let names = cx(&[if self.look.has("percent") && !self.wide() { "inside" } else { "" }, if self.look.has("zoom") { "zoom" } else { "" }]);
        (!names.trim().is_empty()).then(|| names.trim().to_string())
    }

    pub fn css(&self) -> String {
        let mut all = String::from(app::SCROLL_CSS);
        let look = &self.look;
        if look.has("ring") || look.has("level") {
            all.push_str(LAYER);
        }
        for (word, style) in [("smooth", SMOOTH), ("ring", RING), ("level", LEVEL), ("percent", PERCENT), ("hide_end", HIDE), ("zoom", ZOOM)] {
            if look.has(word) {
                all.push_str(style);
            }
        }
        if look.has("percent") && !self.wide() {
            all.push_str(INSIDE);
        }
        all
    }

    pub fn layers(&self) -> Vec<Bit> {
        let mut bits = Vec::new();
        if self.look.has("ring") {
            bits.push(Bit::hidden(cx(&["ot-t ot-top-ring", self.look.tone().text])));
        }
        if self.look.has("level") {
            bits.push(Bit::hidden("ot-t ot-top-level"));
        }
        if self.look.has("percent") {
            bits.push(Bit::hidden("ot-top-pc"));
        }
        bits
    }

    pub fn button(&mut self, down: bool) -> Btn<N>
    where
        N: From<String>,
    {
        let (wide, paired) = (self.wide(), self.paired());
        let mut look = self.look.clone();
        look.variant = Some(look.variant_or(Variant::Solid));
        look.radius = Some(look.radius_or(if look.has("edge") { Radius::Lg } else { Radius::Full }));
        let edge = match (look.has("edge"), look.has("left")) {
            (false, _) => "",
            (_, true) => "h-auto w-auto rounded-l-none px-2 py-3.5 [writing-mode:vertical-rl]",
            _ => "h-auto w-auto rounded-r-none px-2 py-3.5 [writing-mode:vertical-rl]",
        };
        let place = if paired { "relative".to_string() } else { self.place() };
        look.class = Some(crate::tw(&cx(&["shadow-lg", edge, &place]), self.look.class.as_deref()));
        look.id = if down { None } else { self.look.id.take() };
        look.words.retain(|word| Btn::<N>::WORDS.contains(word) && !matches!(*word, "always" | "ring"));
        if !wide {
            look.words.push("square_icon");
        }
        let (label, icon, href) = if down {
            (self.down_label.take().unwrap_or_else(|| "Go to the end".into()), Some(crate::icons::arrow_down().into()), self.down.take())
        } else {
            (self.label.take().unwrap_or_else(|| "Back to top".into()), Some(self.icon.take().unwrap_or_else(|| crate::icons::arrow_up().into())), Some(self.href.take().unwrap_or_else(|| "#top".into())))
        };
        let tip = if down { None } else { self.tip.take() };
        Btn {
            look,
            kids: if wide { vec![N::from(label.clone())] } else { Vec::new() },
            title: (!wide && tip.is_none()).then(|| label.clone()),
            label: (!wide).then_some(label),
            icon,
            href,
            tip,
            motion: self.motion.clone(),
            text_class: self.text_class.clone(),
            ..Btn::default()
        }
    }
}

#[macro_export]
macro_rules! backtop {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let (__css, __smooth, __marks, __layers) = ($p.css(), $p.smooth(), $p.marks(), $p.layers());
        let (__paired, __class) = ($p.paired(), $p.pair_class());
        let mut __up = $p.button(false);
        let mut __node: Node = $crate::__btn!(__up false [data-backtop-smooth: __smooth, data-top: __marks, $($a)*] $crate::kit::press::Step::Idle);
        if let Node::Element { children: __inside, .. } = &mut __node {
            __inside.push(tag!("style", __css));
            __inside.extend($crate::__bits!(__layers));
        }
        if __paired {
            let mut __down = $p.button(true);
            let __other: Node = $crate::__btn!(__down false [] $crate::kit::press::Step::Idle);
            div![class: __class, __node, __other]
        } else {
            __node
        }
    }};
    ($($t:tt)*) => { $crate::__go!(@start backtop Backtop; $($t)*) };
}
