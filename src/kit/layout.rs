use crate::kit::{cx, FOCUS_RING};
use crate::{Color, Look, Num, Radius, Variant};

const STACK_GAP: [&str; 5] = ["gap-1", "gap-2", "gap-4", "gap-6 lg:gap-8", "gap-8 lg:gap-12"];
const ROW_GAP: [&str; 5] = ["gap-1", "gap-2", "gap-3", "gap-4 lg:gap-6", "gap-6 lg:gap-8"];
const GRID_GAP: [&str; 5] = ["gap-2", "gap-3", "gap-4 sm:gap-6", "gap-6 lg:gap-8", "gap-8 lg:gap-12"];

fn gap(look: &Look, table: [&'static str; 5]) -> &'static str {
    if look.has("flush") {
        "gap-0"
    } else {
        look.pick(table)
    }
}

pub fn aspect(look: &Look) -> &'static str {
    if look.radius == Some(Radius::None) {
        "aspect-square"
    } else if look.has("wide") {
        "aspect-[21/9]"
    } else if look.has("portrait") {
        "aspect-[3/4]"
    } else if look.has("golden") {
        "aspect-[1.618/1]"
    } else if look.has("photo") {
        "aspect-[4/3]"
    } else if look.has("tall") {
        "aspect-[9/16]"
    } else {
        "aspect-video"
    }
}

fn corners(look: &Look) -> &'static str {
    match look.radius {
        Some(Radius::None) | None => Radius::Xl.class(),
        Some(radius) => radius.class(),
    }
}

props! {
    Stack ["center", "start", "end", "between", "wrap", "full", "flush"] {}
}

impl<N> Stack<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        self.look.finish(&cx(&[
            "flex min-w-0 flex-col",
            gap(look, STACK_GAP),
            if look.has("center") {
                "items-center"
            } else if look.has("start") {
                "items-start"
            } else if look.has("end") {
                "items-end"
            } else {
                ""
            },
            if look.has("between") { "justify-between" } else { "" },
            if look.has("wrap") { "flex-wrap" } else { "" },
            if look.has("full") { "w-full" } else { "" },
        ]))
    }
}

#[macro_export]
macro_rules! stack {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start stack Stack; $($t)*) };
}

props! {
    Row ["center", "start", "end", "between", "around", "evenly", "top", "bottom", "baseline", "stretch", "wrap", "nowrap", "stack_sm", "full", "flush"] {}
}

impl<N> Row<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let column = look.has("stack_sm");
        let justify = if look.has("center") {
            if column { "sm:justify-center" } else { "justify-center" }
        } else if look.has("end") {
            if column { "sm:justify-end" } else { "justify-end" }
        } else if look.has("between") {
            if column { "sm:justify-between" } else { "justify-between" }
        } else if look.has("around") {
            if column { "sm:justify-around" } else { "justify-around" }
        } else if look.has("evenly") {
            if column { "sm:justify-evenly" } else { "justify-evenly" }
        } else {
            ""
        };
        let align = if look.has("top") {
            if column { "items-stretch sm:items-start" } else { "items-start" }
        } else if look.has("bottom") {
            if column { "items-stretch sm:items-end" } else { "items-end" }
        } else if look.has("baseline") {
            if column { "items-stretch sm:items-baseline" } else { "items-baseline" }
        } else if look.has("stretch") {
            "items-stretch"
        } else if column {
            "items-stretch sm:items-center"
        } else {
            "items-center"
        };
        let direction = if column {
            "flex-col sm:flex-row"
        } else if look.has("nowrap") {
            "flex-row flex-nowrap"
        } else {
            "flex-row flex-wrap"
        };
        look.finish(&cx(&["flex min-w-0", direction, gap(look, ROW_GAP), align, justify, if look.has("full") { "w-full" } else { "" }]))
    }
}

#[macro_export]
macro_rules! row {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start row Row; $($t)*) };
}

const RESPONSIVE_COLS: [&str; 12] = [
    "grid-cols-1",
    "grid-cols-1 sm:grid-cols-2",
    "grid-cols-1 sm:grid-cols-2 lg:grid-cols-3",
    "grid-cols-1 sm:grid-cols-2 lg:grid-cols-4",
    "grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5",
    "grid-cols-2 md:grid-cols-3 xl:grid-cols-6",
    "grid-cols-2 md:grid-cols-4 xl:grid-cols-7",
    "grid-cols-2 md:grid-cols-4 xl:grid-cols-8",
    "grid-cols-3 md:grid-cols-5 xl:grid-cols-9",
    "grid-cols-3 md:grid-cols-5 xl:grid-cols-10",
    "grid-cols-3 md:grid-cols-6 xl:grid-cols-11",
    "grid-cols-3 md:grid-cols-6 xl:grid-cols-12",
];
const FIXED_COLS: [&str; 12] = [
    "grid-cols-1",
    "grid-cols-2",
    "grid-cols-3",
    "grid-cols-4",
    "grid-cols-5",
    "grid-cols-6",
    "grid-cols-7",
    "grid-cols-8",
    "grid-cols-9",
    "grid-cols-10",
    "grid-cols-11",
    "grid-cols-12",
];

fn fit_cols(min: Option<&str>) -> &'static str {
    match min.map(str::trim) {
        Some("8rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,8rem),1fr))]",
        Some("10rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,10rem),1fr))]",
        Some("12rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,12rem),1fr))]",
        Some("14rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,14rem),1fr))]",
        Some("18rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,18rem),1fr))]",
        Some("20rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,20rem),1fr))]",
        Some("24rem") => "grid-cols-[repeat(auto-fill,minmax(min(100%,24rem),1fr))]",
        _ => "grid-cols-[repeat(auto-fill,minmax(min(100%,16rem),1fr))]",
    }
}

props! {
    Grid ["auto", "fixed", "dense", "flush", "center"] {
        cols: Num,
        min: String,
    }
}

impl<N> Grid<N> {
    pub fn columns(&self) -> usize {
        self.cols.map_or(3, |cols| cols.get().round().clamp(1.0, 12.0) as usize)
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        let cols = if look.has("auto") || self.min.is_some() {
            fit_cols(self.min.as_deref())
        } else if look.has("fixed") {
            FIXED_COLS[self.columns() - 1]
        } else {
            RESPONSIVE_COLS[self.columns() - 1]
        };
        look.finish(&cx(&[
            "grid min-w-0",
            cols,
            gap(look, GRID_GAP),
            if look.has("dense") { "grid-flow-row-dense" } else { "" },
            if look.has("center") { "items-center" } else { "" },
        ]))
    }
}

#[macro_export]
macro_rules! grid {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start grid Grid; $($t)*) };
}

const WIDTHS: [&str; 5] = ["max-w-2xl", "max-w-4xl", "max-w-7xl", "max-w-[90rem]", "max-w-[110rem]"];
const PADDING: &str = "px-4 sm:px-6 lg:px-8 2xl:px-12";

props! {
    Container ["full", "flush", "prose"] {}
}

impl<N> Container<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let width = if look.has("full") {
            "max-w-none"
        } else if look.has("prose") {
            "max-w-[68ch]"
        } else {
            look.pick(WIDTHS)
        };
        look.finish(&cx(&["mx-auto w-full min-w-0", width, if look.has("flush") { "" } else { PADDING }]))
    }
}

#[macro_export]
macro_rules! container {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start container Container; $($t)*) };
}

props! {
    Center ["screen", "inline", "flush", "full"] {}
}

impl<N> Center<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        look.finish(&cx(&[
            "flex min-w-0 items-center justify-center text-center",
            if look.has("inline") { "flex-row flex-wrap" } else { "flex-col" },
            gap(look, STACK_GAP),
            if look.has("screen") { "min-h-dvh" } else { "" },
            if look.has("full") { "size-full" } else { "" },
        ]))
    }
}

#[macro_export]
macro_rules! center {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start center Center; $($t)*) };
}

const SPACES: [&str; 5] = ["basis-2", "basis-4", "basis-8", "basis-12 lg:basis-16", "basis-20 lg:basis-28"];

props! {
    Spacer ["fixed", "grow"] {}
}

impl<N> Spacer<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let grows = look.has("grow") || (look.size == crate::Size::Md && !look.has("fixed"));
        look.finish(&cx(&["pointer-events-none", if grows { "min-h-0 min-w-0 flex-1" } else { "shrink-0 grow-0" }, if grows { "" } else { look.pick(SPACES) }]))
    }
}

#[macro_export]
macro_rules! spacer {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), aria-hidden: "true", id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    (md $(, $($t:tt)*)?) => { $crate::__go!(@start spacer Spacer; fixed $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start spacer Spacer; $($t)*) };
}

props! {
    Ratio ["video", "wide", "portrait", "golden", "photo", "tall", "contain", "bare", "circle"] {}
}

impl<N> Ratio<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        look.finish(&cx(&[
            "relative w-full min-w-0 overflow-hidden [&>*]:absolute [&>*]:inset-0 [&>*]:size-full",
            if look.has("contain") { "[&>img]:object-contain [&>video]:object-contain" } else { "[&>img]:object-cover [&>video]:object-cover" },
            if look.has("circle") { "aspect-square" } else { aspect(look) },
            if look.has("circle") { "rounded-full" } else { corners(look) },
            if look.has("bare") { "" } else { "bg-stone-900/5 dark:bg-white/5" },
        ]))
    }
}

#[macro_export]
macro_rules! ratio {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start ratio Ratio; $($t)*) };
}

const HERO: &str = "relative isolate w-full min-w-0 overflow-hidden px-4 py-16 sm:px-6 sm:py-24 lg:px-8 lg:py-32";
const HERO_TITLE: &str = "text-balance text-[clamp(2.25rem,1.4rem+3.8vw,4.75rem)] font-bold leading-[1.05] tracking-[-0.035em] text-stone-950 dark:text-white";
const HERO_TEXT: &str = "max-w-2xl text-pretty text-base leading-relaxed text-stone-600 sm:text-lg lg:text-xl lg:leading-relaxed dark:text-stone-300";
const HERO_KICKER: &str = "inline-flex max-w-full items-center gap-2 rounded-full border px-3 py-1 text-xs font-semibold tracking-wide sm:text-sm";
const HERO_MEDIA: &str = "relative min-w-0 overflow-hidden rounded-2xl border border-stone-900/10 bg-white shadow-2xl shadow-stone-900/10 ring-1 ring-stone-900/5 dark:border-white/10 dark:bg-stone-900 dark:shadow-black/40 dark:ring-white/5 [&>img]:block [&>img]:h-auto [&>img]:w-full";
const HERO_GRID: &str = "pointer-events-none absolute inset-0 -z-10 bg-[linear-gradient(to_right,rgb(28_25_23/0.07)_1px,transparent_1px),linear-gradient(to_bottom,rgb(28_25_23/0.07)_1px,transparent_1px)] bg-[size:4rem_4rem] [mask-image:radial-gradient(ellipse_75%_60%_at_50%_0%,black_35%,transparent_100%)] dark:bg-[linear-gradient(to_right,rgb(255_255_255/0.06)_1px,transparent_1px),linear-gradient(to_bottom,rgb(255_255_255/0.06)_1px,transparent_1px)]";
const HERO_GLOW: &str = "pointer-events-none absolute left-1/2 top-0 -z-10 aspect-[1.7] w-[min(72rem,170%)] -translate-x-1/2 -translate-y-1/2 rounded-full opacity-30 blur-3xl dark:opacity-25";
const HERO_GLOW_SIDE: &str = "pointer-events-none absolute right-0 top-1/3 -z-10 aspect-square w-[min(36rem,90%)] translate-x-1/3 rounded-full opacity-20 blur-3xl dark:opacity-15";

props! {
    Hero ["split", "grid", "left", "screen", "reverse", "h2"] {
        title: String,
        text: String,
        kicker: String,
        actions: N,
        image: String,
        alt: String,
        media: N,
        title_class: String,
        text_class: String,
        kicker_class: String,
        media_class: String,
        body_class: String,
    }
}

impl<N> Hero<N> {
    fn tone(&self) -> &'static crate::Tone {
        self.look.tone_or(Color::Primary)
    }

    pub fn class(&self) -> String {
        self.look.finish(&cx(&[HERO, if self.look.has("screen") { "flex min-h-[100svh] flex-col justify-center" } else { "" }]))
    }

    pub fn grid_layer(&self) -> Option<&'static str> {
        self.look.has("grid").then_some(HERO_GRID)
    }

    pub fn glow_layers(&self) -> Option<(String, String)> {
        (self.look.variant == Some(Variant::Glow)).then(|| (cx(&[HERO_GLOW, self.tone().fill]), cx(&[HERO_GLOW_SIDE, self.look.tone_or(Color::Secondary).fill])))
    }

    pub fn inner_class(&self, split: bool) -> &'static str {
        if split {
            "mx-auto grid w-full max-w-7xl items-center gap-12 lg:grid-cols-2 lg:gap-16"
        } else {
            "mx-auto w-full max-w-7xl"
        }
    }

    pub fn body_classes(&self, split: bool) -> String {
        let base = if split {
            "flex min-w-0 flex-col items-center gap-6 text-center lg:items-start lg:text-left"
        } else if self.look.has("left") {
            "flex min-w-0 max-w-3xl flex-col items-start gap-6 text-left"
        } else {
            "mx-auto flex min-w-0 max-w-3xl flex-col items-center gap-6 text-center"
        };
        crate::tw(base, self.body_class.as_deref())
    }

    pub fn title_classes(&self) -> String {
        let base = if self.look.variant == Some(Variant::Gradient) { crate::tw(HERO_TITLE, Some(self.tone().gradient_text)) } else { HERO_TITLE.to_string() };
        crate::tw(&base, self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        crate::tw(HERO_TEXT, self.text_class.as_deref())
    }

    pub fn kicker_classes(&self) -> String {
        let tone = self.tone();
        crate::tw(&cx(&[HERO_KICKER, tone.line_soft, tone.fill_soft, tone.ink]), self.kicker_class.as_deref())
    }

    pub fn actions_class(&self, split: bool) -> &'static str {
        if split {
            "flex w-full flex-wrap items-center justify-center gap-3 pt-2 lg:justify-start"
        } else if self.look.has("left") {
            "flex w-full flex-wrap items-center justify-start gap-3 pt-2"
        } else {
            "flex w-full flex-wrap items-center justify-center gap-3 pt-2"
        }
    }

    pub fn media_classes(&self, split: bool) -> String {
        let place = if split {
            if self.look.has("reverse") { "lg:order-first" } else { "" }
        } else {
            "mx-auto mt-14 max-w-5xl sm:mt-20"
        };
        crate::tw(&cx(&[HERO_MEDIA, place]), self.media_class.as_deref())
    }

    pub fn is_split(&self) -> bool {
        self.look.has("split")
    }
}

#[macro_export]
macro_rules! hero {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __media: ::core::option::Option<Node> = match ($p.media.take(), $p.image.take()) {
            (::core::option::Option::Some(media), _) => ::core::option::Option::Some(media),
            (::core::option::Option::None, ::core::option::Option::Some(src)) => ::core::option::Option::Some(
                img![src: src, alt: $p.alt.take().unwrap_or_default(), "decoding": "async", "fetchpriority": "high"],
            ),
            _ => ::core::option::Option::None,
        };
        let __split = $p.is_split() && __media.is_some();
        let __title: ::core::option::Option<Node> = match $p.title.take() {
            ::core::option::Option::Some(title) if $p.look.has("h2") => ::core::option::Option::Some(h2![class: $p.title_classes(), title]),
            ::core::option::Option::Some(title) => ::core::option::Option::Some(h1![class: $p.title_classes(), title]),
            ::core::option::Option::None => ::core::option::Option::None,
        };
        let __glow = $p.glow_layers();
        let __kids = ::std::mem::take(&mut $p.kids);
        let __more = (!__kids.is_empty()).then(|| div![class: "w-full pt-4", __kids]);
        section![class: $p.class(), id: $p.look.id.take(), $($a)*
            $p.grid_layer().map(|class| div![class: class, aria-hidden: "true"]),
            __glow.clone().map(|(one, _)| div![class: one, aria-hidden: "true"]),
            __glow.map(|(_, two)| div![class: two, aria-hidden: "true"]),
            div![class: $p.inner_class(__split),
                div![class: $p.body_classes(__split),
                    $p.kicker.take().map(|kicker| span![class: $p.kicker_classes(), kicker]),
                    __title,
                    $p.text.take().map(|text| p![class: $p.text_classes(), text]),
                    $p.actions.take().map(|actions| div![class: $p.actions_class(__split), actions]),
                    __more,
                ],
                __media.map(|media| div![class: $p.media_classes(__split), media]),
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start hero Hero; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start hero Hero; $($t)*) };
}

const THIN_BAR: &str = "[scrollbar-width:thin] [scrollbar-color:rgb(28_25_23/0.22)_transparent] dark:[scrollbar-color:rgb(255_255_255/0.22)_transparent] [&::-webkit-scrollbar]:size-2 [&::-webkit-scrollbar-track]:bg-transparent [&::-webkit-scrollbar-thumb]:rounded-full [&::-webkit-scrollbar-thumb]:bg-stone-900/20 dark:[&::-webkit-scrollbar-thumb]:bg-white/20";
const MAX_HEIGHTS: [&str; 5] = ["max-h-40", "max-h-60", "max-h-80", "max-h-[32rem]", "max-h-[48rem]"];
const FADE_Y: &str = "[mask-image:linear-gradient(to_bottom,transparent,black_1.25rem,black_calc(100%-1.25rem),transparent)]";
const FADE_X: &str = "[mask-image:linear-gradient(to_right,transparent,black_1.5rem,black_calc(100%-1.5rem),transparent)]";

props! {
    Scroller ["horizontal", "fade", "snap", "bare"] {
        max: String,
        label: String,
    }
}

impl<N> Scroller<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let horizontal = look.has("horizontal");
        let height = match self.max.as_deref().map(str::trim) {
            Some("xs") => "max-h-40",
            Some("sm") => "max-h-60",
            Some("md") => "max-h-80",
            Some("lg") => "max-h-[32rem]",
            Some("xl") => "max-h-[48rem]",
            Some("screen") => "max-h-dvh",
            Some("none") => "",
            _ if horizontal => "",
            _ => look.pick(MAX_HEIGHTS),
        };
        look.finish(&cx(&[
            "relative min-w-0 scroll-smooth motion-reduce:scroll-auto rounded-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600",
            if look.has("bare") { "[scrollbar-width:none] [&::-webkit-scrollbar]:hidden" } else { THIN_BAR },
            if horizontal {
                "flex w-full gap-4 overflow-x-auto overflow-y-hidden overscroll-x-contain pb-2 [&>*]:shrink-0"
            } else {
                "overflow-y-auto overflow-x-hidden overscroll-y-contain pr-1"
            },
            height,
            match (look.has("fade"), horizontal) {
                (false, _) => "",
                (true, false) => FADE_Y,
                (true, true) => FADE_X,
            },
            match (look.has("snap"), horizontal) {
                (false, _) => "",
                (true, false) => "snap-y snap-mandatory [&>*]:snap-start",
                (true, true) => "snap-x snap-mandatory [&>*]:snap-start",
            },
        ]))
    }
}

#[macro_export]
macro_rules! scroller {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), "tabindex": "0", role: $p.label.as_ref().map(|_| "region"), aria-label: $p.label.take(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start scroller Scroller; $($t)*) };
}

const TRACK: &str = "flex snap-x snap-mandatory gap-4 overflow-x-auto overflow-y-hidden overscroll-x-contain scroll-smooth motion-reduce:scroll-auto rounded-2xl focus-visible:outline-2 focus-visible:outline-offset-4 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden \
[scroll-marker-group:after] [&::scroll-marker-group]:mt-4 [&::scroll-marker-group]:flex [&::scroll-marker-group]:justify-center [&::scroll-marker-group]:gap-2 \
[&::scroll-button(left)]:content-['‹'_/_'Previous_slide'] [&::scroll-button(right)]:content-['›'_/_'Next_slide'] \
[&::scroll-button(left)]:absolute [&::scroll-button(right)]:absolute [&::scroll-button(left)]:z-10 [&::scroll-button(right)]:z-10 \
[&::scroll-button(left)]:top-[calc(50%-0.75rem)] [&::scroll-button(right)]:top-[calc(50%-0.75rem)] [&::scroll-button(left)]:-translate-y-1/2 [&::scroll-button(right)]:-translate-y-1/2 \
[&::scroll-button(left)]:left-2 [&::scroll-button(right)]:right-2 sm:[&::scroll-button(left)]:left-4 sm:[&::scroll-button(right)]:right-4 \
[&::scroll-button(left)]:grid [&::scroll-button(right)]:grid [&::scroll-button(left)]:size-10 [&::scroll-button(right)]:size-10 [&::scroll-button(left)]:place-items-center [&::scroll-button(right)]:place-items-center \
[&::scroll-button(left)]:cursor-pointer [&::scroll-button(right)]:cursor-pointer [&::scroll-button(left)]:rounded-full [&::scroll-button(right)]:rounded-full \
[&::scroll-button(left)]:border [&::scroll-button(right)]:border [&::scroll-button(left)]:border-white/50 [&::scroll-button(right)]:border-white/50 \
[&::scroll-button(left)]:bg-white/85 [&::scroll-button(right)]:bg-white/85 [&::scroll-button(left)]:pb-1 [&::scroll-button(right)]:pb-1 \
[&::scroll-button(left)]:text-3xl [&::scroll-button(right)]:text-3xl [&::scroll-button(left)]:leading-none [&::scroll-button(right)]:leading-none \
[&::scroll-button(left)]:text-stone-900 [&::scroll-button(right)]:text-stone-900 [&::scroll-button(left)]:shadow-lg [&::scroll-button(right)]:shadow-lg \
[&::scroll-button(left)]:backdrop-blur [&::scroll-button(right)]:backdrop-blur [&::scroll-button(left)]:transition [&::scroll-button(right)]:transition \
[&::scroll-button(left):hover]:bg-white [&::scroll-button(right):hover]:bg-white [&::scroll-button(left):hover]:scale-105 [&::scroll-button(right):hover]:scale-105 \
[&::scroll-button(left):disabled]:cursor-default [&::scroll-button(right):disabled]:cursor-default [&::scroll-button(left):disabled]:opacity-0 [&::scroll-button(right):disabled]:opacity-0 \
[&::scroll-button(left):focus-visible]:outline-2 [&::scroll-button(right):focus-visible]:outline-2 [&::scroll-button(left):focus-visible]:outline-offset-2 [&::scroll-button(right):focus-visible]:outline-offset-2 \
dark:[&::scroll-button(left)]:border-white/10 dark:[&::scroll-button(right)]:border-white/10 dark:[&::scroll-button(left)]:bg-stone-900/85 dark:[&::scroll-button(right)]:bg-stone-900/85 \
dark:[&::scroll-button(left)]:text-white dark:[&::scroll-button(right)]:text-white dark:[&::scroll-button(left):hover]:bg-stone-800 dark:[&::scroll-button(right):hover]:bg-stone-800";
const MARKER: &str = "[&::scroll-marker]:content-[''] [&::scroll-marker]:h-2 [&::scroll-marker]:w-2 [&::scroll-marker]:cursor-pointer [&::scroll-marker]:rounded-full [&::scroll-marker]:bg-stone-900/20 [&::scroll-marker]:transition-all [&::scroll-marker:hover]:bg-stone-900/40 [&::scroll-marker:target-current]:w-6 [&::scroll-marker:focus-visible]:outline-2 [&::scroll-marker:focus-visible]:outline-offset-2 dark:[&::scroll-marker]:bg-white/25 dark:[&::scroll-marker:hover]:bg-white/40";
const MARKER_INK: &str = "[&::scroll-marker:target-current]:bg-stone-900 dark:[&::scroll-marker:target-current]:bg-white";
fn marker_on(color: Option<Color>) -> String {
    match color {
        None | Some(Color::Default) => MARKER_INK.to_string(),
        Some(color) => color.tone().fill.split_whitespace().map(|class| format!("[&::scroll-marker:target-current]:{class}")).collect::<Vec<_>>().join(" "),
    }
}

const ARROW: &str = "absolute top-1/2 z-10 grid size-10 -translate-y-1/2 cursor-pointer place-items-center rounded-full border border-white/50 bg-white/85 text-stone-900 shadow-lg backdrop-blur transition hover:scale-105 hover:bg-white disabled:pointer-events-none disabled:opacity-0 dark:border-white/10 dark:bg-stone-900/85 dark:text-white dark:hover:bg-stone-800 [&_svg]:size-5";
const DOT: &str = "relative h-2 w-2 cursor-pointer rounded-full bg-stone-900/20 transition-all duration-300 before:absolute before:-inset-3 before:content-[''] hover:bg-stone-900/40 data-[on=true]:w-6 dark:bg-white/25 dark:hover:bg-white/40";

props! {
    Carousel ["peek"] {
        show: Num,
        label: String,
        track_class: String,
        item_class: String,
        arrow_class: String,
        dots_class: String,
    }
}

impl<N> Carousel<N> {
    pub fn per_view(&self) -> usize {
        self.show.map_or(1, |show| show.get().round().clamp(1.0, 4.0) as usize)
    }

    pub fn class(&self) -> String {
        self.look.finish("relative w-full min-w-0")
    }

    pub fn label_text(&mut self) -> String {
        self.label.take().unwrap_or_else(|| "Carousel".to_string())
    }

    pub fn track_classes(&self) -> String {
        crate::tw(&cx(&[TRACK, self.look.tone().focus]), self.track_class.as_deref())
    }

    pub fn item_classes(&self) -> String {
        let basis = match (self.per_view(), self.look.has("peek")) {
            (1, false) => "basis-full",
            (1, true) => "basis-[85%] sm:basis-[80%]",
            (2, false) => "basis-full sm:basis-[calc(50%-0.5rem)]",
            (2, true) => "basis-[85%] sm:basis-[calc(46%-0.5rem)]",
            (3, false) => "basis-full sm:basis-[calc(50%-0.5rem)] lg:basis-[calc(33.333%-0.667rem)]",
            (3, true) => "basis-[85%] sm:basis-[calc(46%-0.5rem)] lg:basis-[calc(31%-0.667rem)]",
            (_, false) => "basis-full sm:basis-[calc(50%-0.5rem)] lg:basis-[calc(33.333%-0.667rem)] xl:basis-[calc(25%-0.75rem)]",
            (_, true) => "basis-[85%] sm:basis-[calc(46%-0.5rem)] lg:basis-[calc(31%-0.667rem)] xl:basis-[calc(23.5%-0.75rem)]",
        };
        crate::tw(&cx(&["min-w-0 shrink-0 snap-start", basis, MARKER, &marker_on(self.look.color)]), self.item_class.as_deref())
    }

    pub fn window_classes(&self) -> String {
        crate::tw("relative overflow-hidden rounded-2xl", self.track_class.as_deref())
    }

    pub fn bound_item_classes(&self) -> String {
        crate::tw("w-full transition duration-500 ease-out starting:translate-x-6 starting:opacity-0 motion-reduce:transition-none", self.item_class.as_deref())
    }

    pub fn arrow_classes(&self, back: bool) -> String {
        crate::tw(&cx(&[ARROW, FOCUS_RING, self.look.tone().focus, if back { "left-2 sm:left-4" } else { "right-2 sm:right-4" }]), self.arrow_class.as_deref())
    }

    pub fn dots_classes(&self) -> String {
        crate::tw("mt-4 flex flex-wrap justify-center gap-2", self.dots_class.as_deref())
    }

    pub fn dot_classes(&self) -> String {
        let tone = self.look.tone();
        cx(&[DOT, tone.on_solid, FOCUS_RING, tone.focus])
    }
}

#[macro_export]
macro_rules! carousel {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("carousel", &__uid);
        let __window = ::std::format!("{}-slides", __id);
        let __at = $b;
        let __slides = ::std::mem::take(&mut $p.kids);
        let __count = __slides.len();
        let __shown = __at.get().min(__count.saturating_sub(1));
        let __item = $p.bound_item_classes();
        let __items: ::std::vec::Vec<Node> = __slides.into_iter().enumerate().map(|(__i, __slide)| {
            div![class: __item.clone(), role: "group", aria-roledescription: "slide", aria-label: ::std::format!("{} of {}", __i + 1, __count), hidden: __i != __shown, __slide]
        }).collect();
        let __dot = $p.dot_classes();
        let __dots: ::std::vec::Vec<Node> = (0..__count).map(move |__i| {
            button![class: __dot.clone(), "type": "button", aria-label: ::std::format!("Show slide {}", __i + 1), aria-controls: __window.clone(),
                data-on: (__i == __shown).to_string(), aria-current: (__i == __shown).then_some("true"),
                onclick: move || __at.set(__i)]
        }).collect();
        let __window = ::std::format!("{}-slides", __id);
        section![class: $p.class(), id: __id, aria-roledescription: "carousel", aria-label: $p.label_text(), $($a)*
            div![class: $p.window_classes(), id: __window.clone(), aria-live: "polite",
                __items,
                button![class: $p.arrow_classes(true), "type": "button", aria-label: "Previous slide", aria-controls: __window.clone(), disabled: __shown == 0,
                    onclick: move || { let __now = __at.get(); if __now > 0 { __at.set(__now - 1); } },
                    markup($crate::icons::chevron_left().to_string())],
                button![class: $p.arrow_classes(false), "type": "button", aria-label: "Next slide", aria-controls: __window.clone(), disabled: __shown + 1 >= __count,
                    onclick: move || { let __now = __at.get(); if __now + 1 < __count { __at.set(__now + 1); } },
                    markup($crate::icons::chevron_right().to_string())],
            ],
            (__count > 1).then(|| div![class: $p.dots_classes(), __dots]),
        ]
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("carousel", &__uid);
        let __slides = ::std::mem::take(&mut $p.kids);
        let __count = __slides.len();
        let __item = $p.item_classes();
        let __items: ::std::vec::Vec<Node> = __slides.into_iter().enumerate().map(|(__i, __slide)| {
            div![class: __item.clone(), role: "group", aria-roledescription: "slide", aria-label: ::std::format!("{} of {}", __i + 1, __count), __slide]
        }).collect();
        section![class: $p.class(), id: __id.clone(), aria-roledescription: "carousel", aria-label: $p.label_text(), $($a)*
            div![class: $p.track_classes(), id: ::std::format!("{}-slides", __id), "tabindex": "0", __items],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start carousel Carousel; $($t)*) };
}

const SLIDE_PANEL: &str = "relative flex h-full min-h-48 w-full flex-col justify-end gap-2 overflow-hidden p-6 sm:min-h-64 sm:p-8";
const SLIDE_PLAIN: &str = "border border-stone-900/10 bg-white text-stone-900 shadow-sm dark:border-white/10 dark:bg-stone-900 dark:text-stone-100";
const SLIDE_PICTURE: &str = "group/slide relative block w-full overflow-hidden bg-stone-200 dark:bg-stone-800";
const SLIDE_IMG: &str = "absolute inset-0 size-full object-cover transition duration-700 ease-out group-hover/slide:scale-[1.03] motion-reduce:transition-none";
const SLIDE_OVERLAY: &str = "absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/75 via-black/30 to-transparent p-5 pt-16 text-white sm:p-7 sm:pt-20";

props! {
    Slide ["video", "wide", "portrait", "golden", "photo", "tall"] {
        image: String,
        alt: String,
        caption: String,
        text: String,
        href: String,
        caption_class: String,
        image_class: String,
    }
}

impl<N> Slide<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let corner = corners(look);
        if self.image.is_some() {
            look.finish(&cx(&[SLIDE_PICTURE, aspect(look), corner, FOCUS_RING, look.tone_or(Color::Primary).focus]))
        } else {
            let paint = match look.variant {
                Some(variant) => variant.paint(look.tone()),
                None if look.color.is_some() => cx(&[look.tone().fill_soft, look.tone().ink, "border", look.tone().line_soft]),
                None => SLIDE_PLAIN.to_string(),
            };
            look.finish(&cx(&[SLIDE_PANEL, corner, &paint, FOCUS_RING, look.tone_or(Color::Primary).focus]))
        }
    }

    pub fn image_classes(&self) -> String {
        crate::tw(SLIDE_IMG, self.image_class.as_deref())
    }

    pub fn caption_classes(&self) -> String {
        let base = if self.image.is_some() { SLIDE_OVERLAY } else { "flex flex-col gap-1" };
        crate::tw(base, self.caption_class.as_deref())
    }

    pub fn caption_text_class(&self) -> &'static str {
        "text-lg font-semibold tracking-tight text-balance sm:text-2xl"
    }

    pub fn sub_text_class(&self) -> &'static str {
        if self.image.is_some() {
            "mt-1 text-sm text-white/80 sm:text-base"
        } else {
            "text-sm opacity-75 sm:text-base"
        }
    }
}

#[macro_export]
macro_rules! slide {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __class = $p.class();
        let __picture: ::core::option::Option<Node> = $p.image.take().map(|src| {
            img![class: $p.image_classes(), src: src, alt: $p.alt.take().unwrap_or_default(), "loading": "lazy", "decoding": "async", "draggable": "false"]
        });
        let __caption = $p.caption.take();
        let __text = $p.text.take();
        let __words: ::core::option::Option<Node> = (__caption.is_some() || __text.is_some()).then(|| div![class: $p.caption_classes(),
            __caption.map(|caption| p![class: $p.caption_text_class(), caption]),
            __text.map(|text| p![class: $p.sub_text_class(), text]),
        ]);
        let __kids = ::std::mem::take(&mut $p.kids);
        match $p.href.take() {
            ::core::option::Option::Some(href) => a![class: __class, href: href, id: $p.look.id.take(), $($a)* __picture, __kids, __words],
            ::core::option::Option::None => div![class: __class, id: $p.look.id.take(), $($a)* __picture, __kids, __words],
        }
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start slide Slide; caption: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start slide Slide; $($t)*) };
}
