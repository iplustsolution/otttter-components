use crate::kit::display::{calm, surface};
use crate::kit::{cx, initials, MUTED};
use crate::{Color, Look, Radius, Size, Variant, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visuals(pub Vec<Visual>);

impl Visuals {
    pub fn get(&self, at: usize) -> Option<&Visual> {
        self.0.get(at)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<T: Into<Visual>, const N: usize> From<[T; N]> for Visuals {
    fn from(items: [T; N]) -> Visuals {
        Visuals(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Visual>> From<Vec<T>> for Visuals {
    fn from(items: Vec<T>) -> Visuals {
        Visuals(items.into_iter().map(Into::into).collect())
    }
}

const HEAD_CENTER: &str = "mx-auto flex max-w-2xl flex-col items-center gap-4 text-center";
const HEAD_LEFT: &str = "flex max-w-2xl flex-col items-start gap-4 text-left";
const EYEBROW: &str = "text-sm font-semibold leading-6";
const TITLE: &str = "text-balance text-3xl font-semibold tracking-tight text-stone-950 @3xl:text-4xl @5xl:text-5xl dark:text-white";
const TEXT: &str = "text-pretty text-base leading-7 text-stone-600 @3xl:text-lg @3xl:leading-8 dark:text-stone-400";
pub const AFTER_HEAD: &str = "mt-10 @3xl:mt-14";

pub fn head_parts(look: &Look, center: bool, dark: bool, own: [Option<&str>; 4]) -> [String; 4] {
    let tone = look.tone_or(Color::Primary);
    let title = if dark { crate::tw(TITLE, Some("text-white dark:text-white")) } else { TITLE.to_string() };
    let text = if dark { crate::tw(TEXT, Some("text-stone-300 dark:text-stone-300")) } else { TEXT.to_string() };
    [
        crate::tw(if center { HEAD_CENTER } else { HEAD_LEFT }, own[0]),
        crate::tw(&cx(&[EYEBROW, tone.text]), own[1]),
        crate::tw(&title, own[2]),
        crate::tw(&text, own[3]),
    ]
}

macro_rules! headed {
    ($name:ident, $center:expr, $dark:expr) => {
        impl<N> $name<N> {
            pub fn heads(&self) -> [String; 4] {
                let center: fn(&Look) -> bool = $center;
                let dark: fn(&Look) -> bool = $dark;
                head_parts(
                    &self.look,
                    center(&self.look),
                    dark(&self.look),
                    [self.head_class.as_deref(), self.eyebrow_class.as_deref(), self.title_class.as_deref(), self.text_class.as_deref()],
                )
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __shead {
    ($classes:expr, $eyebrow:expr, $title:expr, $text:expr, $tid:expr, $h1:expr) => {{
        let [__hc, __ec, __tc, __xc]: [::std::string::String; 4] = $classes;
        let __e: ::core::option::Option<::std::string::String> = $eyebrow;
        let __t: ::core::option::Option<::std::string::String> = $title;
        let __x: ::core::option::Option<::std::string::String> = $text;
        if __e.is_none() && __t.is_none() && __x.is_none() {
            ::core::option::Option::<Node>::None
        } else {
            let __tid: ::std::string::String = $tid;
            let __title: ::core::option::Option<Node> = match __t {
                ::core::option::Option::Some(t) if $h1 => ::core::option::Option::Some(h1![class: __tc, id: __tid, t]),
                ::core::option::Option::Some(t) => ::core::option::Option::Some(h2![class: __tc, id: __tid, t]),
                ::core::option::Option::None => ::core::option::Option::None,
            };
            ::core::option::Option::Some(div![class: __hc, __e.map(|e| p![class: __ec, e]), __title, __x.map(|x| p![class: __xc, x])])
        }
    }};
}

fn round(radius: Radius) -> &'static str {
    radius.pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2.5rem]"])
}

pub fn social(name: &str) -> (Visual, String) {
    use crate::icons as i;
    let key: String = name.trim().to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let known: Option<(Visual, &str)> = match key.as_str() {
        "github" => Some((i::github().into(), "GitHub")),
        "gitlab" => Some((i::gitlab().into(), "GitLab")),
        "x" | "twitter" => Some((i::x_logo().into(), "X")),
        "youtube" => Some((i::youtube().into(), "YouTube")),
        "instagram" => Some((i::instagram().into(), "Instagram")),
        "facebook" => Some((i::facebook().into(), "Facebook")),
        "discord" => Some((i::discord().into(), "Discord")),
        "mastodon" => Some((i::mastodon().into(), "Mastodon")),
        "bluesky" => Some((i::bluesky().into(), "Bluesky")),
        "dribbble" => Some((i::dribbble().into(), "Dribbble")),
        "behance" => Some((i::behance().into(), "Behance")),
        "threads" => Some((i::threads().into(), "Threads")),
        "tiktok" => Some((i::tiktok().into(), "TikTok")),
        "reddit" => Some((i::reddit().into(), "Reddit")),
        "twitch" => Some((i::twitch().into(), "Twitch")),
        "medium" => Some((i::medium().into(), "Medium")),
        "substack" => Some((i::substack().into(), "Substack")),
        "telegram" => Some((i::telegram().into(), "Telegram")),
        "whatsapp" => Some((i::whatsapp().into(), "WhatsApp")),
        "pinterest" => Some((i::pinterest().into(), "Pinterest")),
        "spotify" => Some((i::spotify().into(), "Spotify")),
        "producthunt" => Some((i::product_hunt().into(), "Product Hunt")),
        "devto" | "dev" => Some((i::dev_to().into(), "DEV")),
        "stackoverflow" => Some((i::stack_overflow().into(), "Stack Overflow")),
        "rss" | "feed" => Some((i::rss().into(), "RSS feed")),
        "email" | "mail" => Some((i::mail().into(), "Email")),
        "website" | "web" | "site" => Some((i::globe().into(), "Website")),
        "linkedin" => Some((Visual::Text("in".into()), "LinkedIn")),
        _ => None,
    };
    match known {
        Some((icon, label)) => (icon, label.to_string()),
        None => (Visual::Text(initials(name)), name.trim().to_string()),
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __socials {
    ($pairs:expr, $who:expr, $class:expr) => {{
        let __pairs: ::core::option::Option<$crate::kit::Pairs> = $pairs;
        let __who: ::core::option::Option<::std::string::String> = $who;
        __pairs.filter(|pairs| !pairs.is_empty()).map(|pairs| {
            let __items: ::std::vec::Vec<Node> = pairs
                .iter()
                .map(|(name, href)| {
                    let (icon, label) = $crate::kit::sections::social(name);
                    let __label = match &__who {
                        ::core::option::Option::Some(who) => ::std::format!("{who} on {label}"),
                        ::core::option::Option::None => label,
                    };
                    li![a![class: $crate::kit::sections::SOCIAL, href: href.clone(), aria-label: __label.clone(), "title": __label, "target": "_blank", "rel": "noopener noreferrer",
                        span![aria-hidden: "true", class: "inline-flex", $crate::__vis!(icon)],
                    ]]
                })
                .collect();
            ul![class: $class, role: "list", __items]
        })
    }};
}

pub const SOCIAL: &str = "grid size-9 place-items-center rounded-full text-sm font-bold text-stone-500 transition hover:bg-stone-900/[0.06] hover:text-stone-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:text-stone-400 dark:hover:bg-white/10 dark:hover:text-white [&_svg]:size-[1.15rem]";

const BLOCK: &str = "relative isolate w-full min-w-0 overflow-hidden px-4 sm:px-6 lg:px-8";
const BLOCK_PAD: [&str; 5] = ["py-8 sm:py-10", "py-12 sm:py-16", "py-16 sm:py-24", "py-20 sm:py-32", "py-24 sm:py-40"];
const BLOCK_GRID: &str = "pointer-events-none absolute inset-0 -z-10 bg-[linear-gradient(to_right,rgb(28_25_23/0.07)_1px,transparent_1px),linear-gradient(to_bottom,rgb(28_25_23/0.07)_1px,transparent_1px)] bg-[size:3.5rem_3.5rem] [mask-image:radial-gradient(ellipse_80%_70%_at_50%_0%,black_40%,transparent_100%)] dark:bg-[linear-gradient(to_right,rgb(255_255_255/0.06)_1px,transparent_1px),linear-gradient(to_bottom,rgb(255_255_255/0.06)_1px,transparent_1px)]";
const BLOCK_GRID_DARK: &str = "pointer-events-none absolute inset-0 -z-10 bg-[linear-gradient(to_right,rgb(255_255_255/0.07)_1px,transparent_1px),linear-gradient(to_bottom,rgb(255_255_255/0.07)_1px,transparent_1px)] bg-[size:3.5rem_3.5rem] [mask-image:radial-gradient(ellipse_80%_70%_at_50%_0%,black_40%,transparent_100%)]";
const BLOCK_GLOW: &str = "pointer-events-none absolute left-1/2 top-0 -z-10 aspect-[1.7] w-[min(64rem,160%)] -translate-x-1/2 -translate-y-1/2 rounded-full opacity-25 blur-3xl dark:opacity-20";

props! {
    Block ["muted", "dark", "grid", "left", "narrow", "full", "flush", "h1"] {
        eyebrow: String,
        title: String,
        text: String,
        actions: N,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        body_class: String,
        inner_class: String,
    }
}

headed!(Block, |look| !look.has("left"), |look| look.has("dark"));

impl<N> Block<N> {
    fn gradient(&self) -> bool {
        self.look.variant == Some(Variant::Gradient)
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        let paint = if look.has("dark") {
            "bg-stone-950 text-stone-100 dark:bg-stone-900"
        } else if look.has("muted") {
            "bg-stone-50 dark:bg-white/[0.03]"
        } else if self.gradient() {
            "bg-gradient-to-b from-stone-50 to-white dark:from-white/[0.04] dark:to-transparent"
        } else {
            ""
        };
        look.finish(&cx(&[BLOCK, if look.has("flush") { "" } else { look.pick(BLOCK_PAD) }, paint]))
    }

    pub fn grid_layer(&self) -> Option<&'static str> {
        self.look.has("grid").then(|| if self.look.has("dark") { BLOCK_GRID_DARK } else { BLOCK_GRID })
    }

    pub fn glow_layer(&self) -> Option<String> {
        self.gradient().then(|| cx(&[BLOCK_GLOW, self.look.tone_or(Color::Primary).fill]))
    }

    pub fn inner_classes(&self) -> String {
        let width = if self.look.has("narrow") {
            "max-w-3xl"
        } else if self.look.has("full") {
            "max-w-none"
        } else {
            "max-w-7xl"
        };
        crate::tw(&cx(&["@container relative mx-auto w-full min-w-0", width]), self.inner_class.as_deref())
    }

    pub fn actions_class(&self) -> &'static str {
        if self.look.has("left") {
            "mt-8 flex flex-wrap items-center justify-start gap-3"
        } else {
            "mt-8 flex flex-wrap items-center justify-center gap-3"
        }
    }

    pub fn body_classes(&self, headed: bool) -> String {
        crate::tw(&cx(&["min-w-0", if headed { AFTER_HEAD } else { "" }]), self.body_class.as_deref())
    }
}

#[macro_export]
macro_rules! block {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("block", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, $p.look.has("h1"));
        let __actions = $p.actions.take().map(|actions| div![class: $p.actions_class(), actions]);
        let __kids = ::std::mem::take(&mut $p.kids);
        let __body = (!__kids.is_empty()).then(|| div![class: $p.body_classes(__head.is_some()), __kids]);
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            $p.grid_layer().map(|class| div![class: class, aria-hidden: "true"]),
            $p.glow_layer().map(|class| div![class: class, aria-hidden: "true"]),
            div![class: $p.inner_classes(), __head, __actions, __body],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start block Block; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start block Block; $($t)*) };
}

const CTA_BTN: &str = "inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-xl px-5 text-sm font-semibold shadow-sm transition focus-visible:outline-2 focus-visible:outline-offset-2";
const CTA_MAIN_STRONG: &str = "bg-white text-stone-900 hover:bg-white/90 focus-visible:outline-white";
const CTA_MORE: &str = "inline-flex h-11 shrink-0 items-center gap-1.5 rounded-xl px-4 text-sm font-semibold transition focus-visible:outline-2 focus-visible:outline-offset-2";
const CTA_MORE_STRONG: &str = "hover:bg-white/10 focus-visible:outline-white";
const CTA_MORE_LIGHT: &str = "text-stone-900 hover:bg-stone-900/5 focus-visible:outline-stone-900 dark:text-white dark:hover:bg-white/10 dark:focus-visible:outline-white";
const CTA_SHINE: &str = "pointer-events-none absolute left-1/2 top-0 -z-10 aspect-square w-[40rem] max-w-[200%] -translate-x-1/2 -translate-y-1/2 rounded-full bg-white/15 blur-3xl";

props! {
    Cta ["card", "banner", "split", "reverse", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        action: String,
        href: String,
        more: String,
        more_href: String,
        actions: N,
        image: String,
        alt: String,
        media: N,
        title_class: String,
        text_class: String,
        body_class: String,
        media_class: String,
        actions_class: String,
    }
}

impl<N> Cta<N> {
    pub fn paint(&self) -> (String, bool) {
        let look = &self.look;
        let color = look.color_or(Color::Default);
        let tone = color.tone();
        match look.variant_or(Variant::Solid) {
            Variant::Soft => (cx(&["border", tone.line_soft, tone.fill_soft, "text-stone-900 dark:text-stone-100"]), false),
            Variant::Outline | Variant::Dashed | Variant::Ghost | Variant::Link => (
                cx(&["border-2 bg-white text-stone-900 dark:bg-stone-950 dark:text-stone-100", if look.variant == Some(Variant::Dashed) { "border-dashed" } else { "" }, if color == Color::Default { "border-stone-900/10 dark:border-white/10" } else { tone.line }]),
                false,
            ),
            Variant::Glass => ("border border-white/50 bg-white/55 text-stone-900 shadow-xl backdrop-blur-xl dark:border-white/10 dark:bg-white/[0.06] dark:text-white".into(), false),
            Variant::Gradient if color == Color::Default => ("bg-gradient-to-br from-stone-800 via-stone-900 to-stone-950 text-white shadow-xl ring-1 ring-stone-900/10 dark:ring-white/10".into(), true),
            Variant::Gradient => (cx(&[&calm(tone.gradient), "shadow-xl", tone.shadow]), true),
            _ if color == Color::Default => ("bg-stone-900 text-white shadow-xl shadow-stone-900/20 ring-1 ring-stone-900/10 dark:ring-white/10".into(), true),
            _ => (cx(&[&calm(tone.solid), "shadow-xl", tone.shadow]), true),
        }
    }

    pub fn strong(&self) -> bool {
        self.paint().1
    }

    pub fn banner(&self) -> bool {
        self.look.has("banner")
    }

    pub fn split(&self) -> bool {
        self.look.has("split")
    }

    pub fn class(&self) -> String {
        let radius = if self.banner() { self.look.radius.map(round).unwrap_or("") } else { round(self.look.radius_or(Radius::Xl)) };
        self.look.finish(&cx(&["@container relative isolate w-full min-w-0 overflow-hidden", radius, &self.paint().0]))
    }

    pub fn shine(&self) -> Option<&'static str> {
        (self.strong() && !self.split()).then_some(CTA_SHINE)
    }

    pub fn inner_class(&self) -> &'static str {
        if self.split() {
            "grid min-w-0 @3xl:grid-cols-2"
        } else {
            "min-w-0"
        }
    }

    pub fn body_classes(&self) -> String {
        let base = if self.split() {
            "flex min-w-0 flex-col items-start justify-center gap-5 px-6 py-12 text-left @3xl:px-12 @3xl:py-16"
        } else if self.banner() {
            "flex min-w-0 flex-col gap-6 px-6 py-10 @3xl:flex-row @3xl:items-center @3xl:justify-between @3xl:gap-10 @3xl:px-12 @3xl:py-12"
        } else if self.look.has("left") {
            "flex min-w-0 flex-col items-start gap-5 px-6 py-14 text-left @2xl:px-12 @3xl:py-20"
        } else {
            "mx-auto flex min-w-0 max-w-2xl flex-col items-center gap-5 px-6 py-14 text-center @2xl:px-12 @3xl:py-20"
        };
        crate::tw(base, self.body_class.as_deref())
    }

    pub fn words_class(&self) -> &'static str {
        if self.banner() {
            "flex min-w-0 max-w-2xl flex-col gap-3"
        } else {
            "contents"
        }
    }

    pub fn eyebrow_classes(&self) -> String {
        if self.strong() {
            cx(&[EYEBROW, "opacity-80"])
        } else {
            cx(&[EYEBROW, self.look.tone_or(Color::Primary).text])
        }
    }

    pub fn title_classes(&self) -> String {
        let size = if self.banner() {
            self.look.pick(["text-lg", "text-xl", "text-2xl @3xl:text-3xl", "text-3xl @3xl:text-4xl", "text-4xl @3xl:text-5xl"])
        } else {
            self.look.pick(["text-xl", "text-2xl @3xl:text-3xl", "text-3xl @3xl:text-4xl", "text-4xl @3xl:text-5xl", "text-4xl @3xl:text-6xl"])
        };
        let color = if self.strong() { "" } else { "text-stone-950 dark:text-white" };
        crate::tw(&cx(&["text-balance font-semibold tracking-tight", size, color]), self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        let color = if self.strong() { "opacity-90" } else { "text-stone-600 dark:text-stone-400" };
        crate::tw(&cx(&["text-pretty text-base leading-7 @3xl:text-lg @3xl:leading-8", color]), self.text_class.as_deref())
    }

    pub fn actions_classes(&self) -> String {
        let place = if self.split() || self.look.has("left") {
            "justify-start pt-3"
        } else if self.banner() {
            "shrink-0 justify-start"
        } else {
            "justify-center pt-3"
        };
        crate::tw(&cx(&["flex flex-wrap items-center gap-3", place]), self.actions_class.as_deref())
    }

    pub fn main_class(&self) -> String {
        if self.strong() {
            cx(&[CTA_BTN, CTA_MAIN_STRONG])
        } else {
            let tone = self.look.tone_or(Color::Primary);
            cx(&[CTA_BTN, tone.solid, tone.focus])
        }
    }

    pub fn more_class(&self) -> String {
        cx(&[CTA_MORE, if self.strong() { CTA_MORE_STRONG } else { CTA_MORE_LIGHT }])
    }

    pub fn media_classes(&self) -> String {
        let place = if self.look.has("reverse") { "@3xl:order-first" } else { "" };
        crate::tw(
            &cx(&["relative min-h-56 min-w-0 overflow-hidden @3xl:min-h-80 [&>img]:absolute [&>img]:inset-0 [&>img]:size-full [&>img]:object-cover", place]),
            self.media_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! cta {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("cta", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __main: ::core::option::Option<Node> = match ($p.action.take(), $p.href.take()) {
            (::core::option::Option::Some(label), ::core::option::Option::Some(href)) => ::core::option::Option::Some(a![class: $p.main_class(), href: href, $($a)* label]),
            (::core::option::Option::Some(label), ::core::option::Option::None) => ::core::option::Option::Some(button![class: $p.main_class(), "type": "button", $($a)* label]),
            _ => ::core::option::Option::None,
        };
        let __more: ::core::option::Option<Node> = $p.more.take().map(|label| a![class: $p.more_class(), href: $p.more_href.take().unwrap_or_else(|| "#".into()),
            label, span![aria-hidden: "true", "→"],
        ]);
        let __actions: ::core::option::Option<Node> = match $p.actions.take() {
            ::core::option::Option::Some(own) => ::core::option::Option::Some(div![class: $p.actions_classes(), own]),
            ::core::option::Option::None if __main.is_some() || __more.is_some() => ::core::option::Option::Some(div![class: $p.actions_classes(), __main, __more]),
            ::core::option::Option::None => ::core::option::Option::None,
        };
        let __media: ::core::option::Option<Node> = if $p.split() {
            match ($p.media.take(), $p.image.take()) {
                (::core::option::Option::Some(media), _) => ::core::option::Option::Some(div![class: $p.media_classes(), media]),
                (::core::option::Option::None, ::core::option::Option::Some(src)) => ::core::option::Option::Some(div![class: $p.media_classes(),
                    img![src: src, alt: $p.alt.take().unwrap_or_default(), "loading": "lazy", "decoding": "async"],
                ]),
                _ => ::core::option::Option::None,
            }
        } else {
            ::core::option::Option::None
        };
        let __kids = ::std::mem::take(&mut $p.kids);
        section![class: $p.class(), id: __id, aria-labelledby: __labelled,
            $p.shine().map(|class| div![class: class, aria-hidden: "true"]),
            div![class: $p.inner_class(),
                div![class: $p.body_classes(),
                    div![class: $p.words_class(),
                        $p.eyebrow.take().map(|eyebrow| p![class: $p.eyebrow_classes(), eyebrow]),
                        $p.title.take().map(|title| h2![class: $p.title_classes(), id: __tid, title]),
                        $p.text.take().map(|text| p![class: $p.text_classes(), text]),
                    ],
                    __actions,
                    __kids,
                ],
                __media,
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start cta Cta; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start cta Cta; $($t)*) };
}

const LOGO_IMG: [&str; 5] = ["h-5", "h-6", "h-7 @3xl:h-8", "h-9 @3xl:h-10", "h-11 @3xl:h-12"];
const LOGO_WORD: [&str; 5] = ["text-sm", "text-base", "text-lg @3xl:text-xl", "text-xl @3xl:text-2xl", "text-2xl @3xl:text-3xl"];
const LOGO_ICON: [&str; 5] = ["[&_svg]:size-4", "[&_svg]:size-5", "[&_svg]:size-6", "[&_svg]:size-7", "[&_svg]:size-8"];
const LOGO_COLS: [&str; 5] = ["@3xl:grid-cols-2", "@3xl:grid-cols-3", "@3xl:grid-cols-4", "@3xl:grid-cols-5", "@3xl:grid-cols-6"];
const LOGO_RUNS: [&str; 3] = ["animate-[ot-marquee_40s_linear_infinite]", "animate-[ot-marquee_80s_linear_infinite]", "animate-[ot-marquee_18s_linear_infinite]"];

props! {
    Logos ["marquee", "mono", "boxed", "fade", "slow", "fast"] {
        title: String,
        names: crate::Strs,
        images: crate::Strs,
        icons: Visuals,
        hrefs: crate::Strs,
        cols: crate::Num,
        label: String,
        title_class: String,
        item_class: String,
        list_class: String,
    }
}

impl<N> Logos<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn title_classes(&self) -> String {
        crate::tw("mb-8 text-center text-sm font-semibold leading-6 text-stone-600 @3xl:mb-10 dark:text-stone-400", self.title_class.as_deref())
    }

    fn cols_for(&self, count: usize) -> usize {
        let wanted = match self.cols {
            Some(cols) => cols.get().round() as usize,
            None if count <= 6 => count,
            None if count % 4 == 0 => 4,
            None if count % 5 == 0 => 5,
            None if count % 3 == 0 => 3,
            None => 6,
        };
        wanted.clamp(2, 6)
    }

    pub fn list_classes(&self, count: usize) -> String {
        let look = &self.look;
        let base = if look.has("marquee") {
            cx(&["flex shrink-0 items-center gap-12 pr-12 @3xl:gap-16 @3xl:pr-16"])
        } else if look.has("boxed") {
            cx(&["grid grid-cols-2 gap-px overflow-hidden rounded-2xl border border-stone-900/10 bg-stone-900/10 @lg:grid-cols-3 dark:border-white/10 dark:bg-white/10", LOGO_COLS[self.cols_for(count) - 2]])
        } else {
            cx(&["grid grid-cols-2 items-center gap-x-8 gap-y-10 @lg:grid-cols-3", LOGO_COLS[self.cols_for(count) - 2]])
        };
        crate::tw(&base, self.list_class.as_deref())
    }

    pub fn item_classes(&self) -> String {
        let look = &self.look;
        let tint = if look.has("mono") {
            "text-stone-500 opacity-70 grayscale transition duration-300 hover:text-stone-900 hover:opacity-100 hover:grayscale-0 dark:text-stone-400 dark:hover:text-white"
        } else {
            "text-stone-700 dark:text-stone-300"
        };
        let cell = if look.has("boxed") { "bg-white px-6 py-8 dark:bg-stone-950" } else { "" };
        crate::tw(&cx(&["flex min-w-0 items-center justify-center gap-2", tint, cell, look.pick(LOGO_ICON)]), self.item_class.as_deref())
    }

    pub fn image_class(&self) -> String {
        cx(&["w-auto max-w-full object-contain", self.look.pick(LOGO_IMG)])
    }

    pub fn word_class(&self) -> String {
        cx(&["truncate font-bold tracking-tight", self.look.pick(LOGO_WORD)])
    }

    pub fn link_class(&self) -> &'static str {
        "inline-flex min-w-0 items-center gap-2 rounded-md focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-orange-600"
    }

    pub fn marquee_class(&self) -> &'static str {
        if self.look.has("fade") {
            "group/logos relative flex w-full min-w-0 overflow-hidden motion-reduce:overflow-x-auto [mask-image:linear-gradient(to_right,transparent,#000_12%,#000_88%,transparent)]"
        } else {
            "group/logos relative flex w-full min-w-0 overflow-hidden motion-reduce:overflow-x-auto"
        }
    }

    pub fn track_class(&self) -> String {
        let run = if self.look.has("slow") {
            LOGO_RUNS[1]
        } else if self.look.has("fast") {
            LOGO_RUNS[2]
        } else {
            LOGO_RUNS[0]
        };
        cx(&["flex w-max shrink-0 motion-reduce:animate-none group-hover/logos:[animation-play-state:paused]", run])
    }

    pub fn count(&self) -> usize {
        let names = self.names.as_ref().map_or(0, |names| names.len());
        let images = self.images.as_ref().map_or(0, |images| images.len());
        let icons = self.icons.as_ref().map_or(0, |icons| icons.len());
        names.max(images).max(icons)
    }
}

#[macro_export]
macro_rules! logos {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __count = $p.count();
        let __names = $p.names.take().unwrap_or_default();
        let __images = $p.images.take().unwrap_or_default();
        let __icons = $p.icons.take().unwrap_or_default();
        let __hrefs = $p.hrefs.take().unwrap_or_default();
        let __item = $p.item_classes();
        let mut __items: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for __i in 0..__count {
            let __name: ::core::option::Option<::std::string::String> = __names.get(__i).map(::std::string::ToString::to_string);
            let __inner: Node = match (__images.get(__i), __icons.get(__i)) {
                (::core::option::Option::Some(src), _) => img![class: $p.image_class(), src: src.to_string(), alt: __name.clone().unwrap_or_default(), "loading": "lazy", "decoding": "async"],
                (::core::option::Option::None, ::core::option::Option::Some(icon)) => Node::from(::std::vec![
                    span![class: "inline-flex shrink-0", aria-hidden: "true", $crate::__vis!(icon.clone())],
                    span![class: $p.word_class(), __name.clone()],
                ]),
                (::core::option::Option::None, ::core::option::Option::None) => span![class: $p.word_class(), __name.clone()],
            };
            let __cell: Node = match __hrefs.get(__i) {
                ::core::option::Option::Some(href) => a![class: $p.link_class(), href: href.to_string(), __inner],
                ::core::option::Option::None => __inner,
            };
            __items.push(li![class: __item.clone(), __cell]);
        }
        for __kid in ::std::mem::take(&mut $p.kids) {
            __items.push(li![class: __item.clone(), __kid]);
        }
        let __total = __items.len();
        let __title = $p.title.take();
        let __label = $p.label.take().or_else(|| __title.clone());
        let __list: Node = if $p.look.has("marquee") {
            let __copy = __items.clone();
            Node::from(::std::vec![
                tag!("style", $crate::kit::text::MARQUEE_CSS),
                div![class: $p.marquee_class(),
                    div![class: $p.track_class(),
                        ul![class: $p.list_classes(__total), role: "list", aria-label: __label, __items],
                        ul![class: $p.list_classes(__total), role: "list", aria-hidden: "true", inert: true, __copy],
                    ],
                ],
            ])
        } else {
            ul![class: $p.list_classes(__total), role: "list", aria-label: __label, __items]
        };
        div![class: $p.class(), id: $p.look.id.take(), $($a)*
            __title.map(|title| p![class: $p.title_classes(), title]),
            __list,
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start logos Logos; $($t)*) };
}

const FAQ_ITEM: &str = "group/faq min-w-0 [interpolate-size:allow-keywords] [&::details-content]:h-0 [&::details-content]:overflow-clip [&::details-content]:transition-all [&::details-content]:duration-300 [&::details-content]:ease-out [&::details-content]:[transition-behavior:allow-discrete] open:[&::details-content]:h-auto";
const FAQ_SUMMARY: &str = "flex w-full cursor-pointer list-none items-start justify-between gap-6 rounded-lg text-left text-base font-semibold leading-7 text-stone-950 select-none [&::-webkit-details-marker]:hidden focus-visible:outline-2 focus-visible:outline-offset-4 dark:text-white";
const FAQ_ICON: &str = "mt-0.5 grid size-6 shrink-0 place-items-center rounded-full text-stone-400 transition duration-300 group-open/faq:rotate-45 [&_svg]:size-4";

props! {
    Faq ["two", "split", "boxed", "single", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        items: crate::kit::Pairs,
        value: crate::Num,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        list_class: String,
        item_class: String,
        question_class: String,
        answer_class: String,
    }
}

headed!(Faq, |look| !look.has("left") && !look.has("split"), |_| false);

impl<N> Faq<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn layout_class(&self) -> &'static str {
        if self.look.has("split") {
            "grid min-w-0 gap-10 @4xl:grid-cols-12 @4xl:gap-16"
        } else {
            "min-w-0"
        }
    }

    pub fn side_class(&self) -> &'static str {
        if self.look.has("split") {
            "min-w-0 @4xl:col-span-5"
        } else {
            "contents"
        }
    }

    pub fn main_class(&self, headed: bool) -> &'static str {
        match (self.look.has("split"), headed) {
            (true, _) => "min-w-0 @4xl:col-span-7",
            (false, true) => "mt-10 min-w-0 @3xl:mt-14",
            (false, false) => "min-w-0",
        }
    }

    pub fn list_classes(&self) -> String {
        let width = if self.look.has("two") || self.look.has("split") { "" } else { "mx-auto max-w-3xl" };
        let cols = if self.look.has("two") { "grid gap-x-12 @3xl:grid-cols-2" } else { "" };
        crate::tw(&cx(&["min-w-0", width, cols]), self.list_class.as_deref())
    }

    pub fn column_class(&self) -> &'static str {
        if self.look.has("boxed") {
            "flex min-w-0 flex-col gap-3"
        } else {
            "min-w-0 divide-y divide-stone-900/10 border-y border-stone-900/10 dark:divide-white/10 dark:border-white/10"
        }
    }

    pub fn second_column_class(&self) -> &'static str {
        if self.look.has("boxed") {
            "mt-3 flex min-w-0 flex-col gap-3 @3xl:mt-0"
        } else {
            "min-w-0 divide-y divide-stone-900/10 border-b border-stone-900/10 @3xl:border-t dark:divide-white/10 dark:border-white/10"
        }
    }

    pub fn item_classes(&self) -> String {
        let shell = if self.look.has("boxed") {
            "rounded-2xl border border-stone-900/10 bg-white px-5 shadow-sm open:shadow-md dark:border-white/10 dark:bg-stone-900"
        } else {
            ""
        };
        crate::tw(&cx(&[FAQ_ITEM, shell]), self.item_class.as_deref())
    }

    pub fn question_classes(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        crate::tw(&cx(&[FAQ_SUMMARY, "py-5", tone.focus]), self.question_class.as_deref())
    }

    pub fn icon_class(&self) -> String {
        cx(&[FAQ_ICON, self.look.tone_or(Color::Primary).checked_text.replace("has-[:checked]:", "group-open/faq:").as_str()])
    }

    pub fn answer_classes(&self) -> String {
        crate::tw("pb-5 pr-10 text-base leading-7 text-stone-600 dark:text-stone-400", self.answer_class.as_deref())
    }

    pub fn open_at(&self) -> Option<usize> {
        self.value.map(|at| at.get().round().max(0.0) as usize)
    }
}

#[macro_export]
macro_rules! faq {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("faq", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __group = $p.look.has("single").then(|| __id.clone());
        let __open = $p.open_at();
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let __pairs = $p.items.take().unwrap_or_default();
        let (__item, __question, __icon, __answer) = ($p.item_classes(), $p.question_classes(), $p.icon_class(), $p.answer_classes());
        let __rows: ::std::vec::Vec<Node> = __pairs
            .iter()
            .enumerate()
            .map(|(at, (question, answer))| details![class: __item.clone(), name: __group.clone(), open: __open == ::core::option::Option::Some(at),
                summary![class: __question.clone(),
                    span![class: "min-w-0", question.clone()],
                    span![class: __icon.clone(), aria-hidden: "true", markup($crate::icons::plus().to_string())],
                ],
                p![class: __answer.clone(), answer.clone()],
            ])
            .collect();
        let __list: Node = if $p.look.has("two") {
            let __half = __rows.len().div_ceil(2);
            let mut __first = __rows;
            let __second = __first.split_off(__half);
            div![class: $p.list_classes(), div![class: $p.column_class(), __first], div![class: $p.second_column_class(), __second]]
        } else {
            div![class: $p.list_classes(), div![class: $p.column_class(), __rows]]
        };
        let __kids = ::std::mem::take(&mut $p.kids);
        let __more = (!__kids.is_empty()).then(|| div![class: "mt-10 min-w-0", __kids]);
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            div![class: $p.layout_class(),
                div![class: $p.side_class(), __head],
                div![class: $p.main_class(__headed), __list, __more],
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start faq Faq; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start faq Faq; $($t)*) };
}

pub const FOOT_LINK: &str = "rounded-sm text-sm leading-6 text-stone-600 transition hover:text-stone-950 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:text-stone-400 dark:hover:text-white";

props! {
    Links [] {
        title: String,
        items: crate::kit::Pairs,
        title_class: String,
        item_class: String,
    }
}

impl<N> Links<N> {
    pub fn class(&self) -> String {
        self.look.finish("min-w-0")
    }

    pub fn title_classes(&self) -> String {
        crate::tw("text-sm font-semibold leading-6 text-stone-950 dark:text-white", self.title_class.as_deref())
    }

    pub fn item_classes(&self) -> String {
        crate::tw(FOOT_LINK, self.item_class.as_deref())
    }
}

#[macro_export]
macro_rules! links {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __item = $p.item_classes();
        let __links: ::std::vec::Vec<Node> = $p.items.take().unwrap_or_default().iter()
            .map(|(label, href)| li![a![class: __item.clone(), href: href.clone(), label.clone()]])
            .collect();
        div![class: $p.class(), id: $p.look.id.take(), $($a)*
            $p.title.take().map(|title| h3![class: $p.title_classes(), title]),
            ul![class: "mt-4 space-y-3", role: "list", __links],
            ::std::mem::take(&mut $p.kids),
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start links Links; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start links Links; $($t)*) };
}

const FOOT_COLS: [&str; 5] = ["@4xl:grid-cols-1", "@4xl:grid-cols-2", "@4xl:grid-cols-3", "@4xl:grid-cols-4", "@4xl:grid-cols-5"];

props! {
    Sitefooter ["dark", "muted", "center"] {
        brand: String,
        logo: Visual,
        href: String,
        tagline: String,
        socials: crate::kit::Pairs,
        legal: crate::kit::Pairs,
        copyright: String,
        newsletter: N,
        brand_class: String,
        cols_class: String,
        bottom_class: String,
        inner_class: String,
    }
}

impl<N> Sitefooter<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let paint = if look.has("dark") {
            "border-t border-white/10 bg-stone-950 text-stone-400 [&_h3]:text-white [&_ul_a]:text-stone-400 [&_ul_a:hover]:text-white dark:bg-black/40"
        } else if look.has("muted") {
            "border-t border-stone-900/10 bg-stone-50 dark:border-white/10 dark:bg-white/[0.03]"
        } else {
            "border-t border-stone-900/10 bg-white dark:border-white/10 dark:bg-stone-950"
        };
        look.finish(&cx(&["@container w-full min-w-0", paint]))
    }

    pub fn inner_classes(&self) -> String {
        crate::tw("mx-auto w-full max-w-7xl px-4 pb-8 pt-14 sm:px-6 lg:px-8 @3xl:pt-20", self.inner_class.as_deref())
    }

    pub fn top_class(&self, has_cols: bool) -> &'static str {
        match (self.look.has("center"), has_cols) {
            (true, _) => "flex flex-col items-center gap-10 text-center",
            (false, true) => "grid gap-12 @4xl:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] @4xl:gap-16",
            (false, false) => "grid gap-12",
        }
    }

    pub fn brand_classes(&self) -> String {
        let base = if self.look.has("center") { "flex min-w-0 max-w-md flex-col items-center gap-4" } else { "flex min-w-0 max-w-sm flex-col items-start gap-4" };
        crate::tw(base, self.brand_class.as_deref())
    }

    pub fn brand_link_class(&self) -> &'static str {
        if self.look.has("dark") {
            "inline-flex items-center gap-2 rounded-md text-lg font-bold tracking-tight text-white focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-orange-600 [&_svg]:size-7"
        } else {
            "inline-flex items-center gap-2 rounded-md text-lg font-bold tracking-tight text-stone-950 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-orange-600 dark:text-white [&_svg]:size-7"
        }
    }

    pub fn tagline_class(&self) -> &'static str {
        if self.look.has("dark") {
            "text-sm leading-6 text-stone-400"
        } else {
            "text-sm leading-6 text-stone-600 dark:text-stone-400"
        }
    }

    pub fn socials_class(&self) -> &'static str {
        if self.look.has("center") {
            "-mx-2 flex flex-wrap items-center justify-center gap-1"
        } else {
            "-mx-2 flex flex-wrap items-center gap-1"
        }
    }

    pub fn cols_classes(&self, count: usize) -> String {
        let base = if self.look.has("center") {
            "grid w-full grid-cols-2 gap-8 text-left @xl:flex @xl:flex-wrap @xl:justify-center @xl:gap-16"
        } else {
            "grid grid-cols-2 gap-8 @xl:grid-cols-3"
        };
        let wide = if self.look.has("center") { "" } else { FOOT_COLS[count.clamp(1, 5) - 1] };
        crate::tw(&cx(&[base, wide]), self.cols_class.as_deref())
    }

    pub fn line_class(&self) -> &'static str {
        if self.look.has("dark") {
            "mt-12 border-t border-white/10 pt-8"
        } else {
            "mt-12 border-t border-stone-900/10 pt-8 dark:border-white/10"
        }
    }

    pub fn bottom_classes(&self) -> String {
        let place = if self.look.has("center") {
            "flex flex-col-reverse items-center gap-4 text-center"
        } else {
            "flex flex-col-reverse gap-4 @2xl:flex-row @2xl:items-center @2xl:justify-between"
        };
        crate::tw(&cx(&[place, "text-sm leading-6"]), self.bottom_class.as_deref())
    }

    pub fn legal_class(&self) -> &'static str {
        if self.look.has("center") {
            "flex flex-wrap items-center justify-center gap-x-6 gap-y-2"
        } else {
            "flex flex-wrap items-center gap-x-6 gap-y-2"
        }
    }
}

#[macro_export]
macro_rules! sitefooter {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __cols = ::std::mem::take(&mut $p.kids);
        let __count = __cols.len();
        let __brand_name = $p.brand.take();
        let __logo = $crate::__icon!($p.logo.take(), "inline-flex shrink-0");
        let __brand: ::core::option::Option<Node> = if __brand_name.is_some() || __logo.is_some() {
            ::core::option::Option::Some(a![class: $p.brand_link_class(), href: $p.href.take().unwrap_or_else(|| "/".into()), __logo, __brand_name.clone()])
        } else {
            ::core::option::Option::None
        };
        let __socials = $crate::__socials!($p.socials.take(), __brand_name.clone(), $p.socials_class());
        let __legal: ::core::option::Option<Node> = $p.legal.take().filter(|legal| !legal.is_empty()).map(|legal| {
            let __items: ::std::vec::Vec<Node> = legal.iter().map(|(label, href)| li![a![class: $crate::kit::sections::FOOT_LINK, href: href.clone(), label.clone()]]).collect();
            ul![class: $p.legal_class(), role: "list", __items]
        });
        let __copyright = $p.copyright.take();
        let __bottom: ::core::option::Option<Node> = if __copyright.is_some() || __legal.is_some() {
            ::core::option::Option::Some(div![class: $p.line_class(),
                div![class: $p.bottom_classes(),
                    __copyright.map(|text| p![class: $p.tagline_class(), text]),
                    __legal.map(|legal| nav![aria-label: "Legal", legal]),
                ],
            ])
        } else {
            ::core::option::Option::None
        };
        let __news = $p.newsletter.take().map(|news| div![class: $p.line_class(), news]);
        let __has_cols = __count > 0;
        footer![class: $p.class(), id: $p.look.id.take(), $($a)*
            h2![class: "sr-only", "Footer"],
            div![class: $p.inner_classes(),
                div![class: $p.top_class(__has_cols),
                    div![class: $p.brand_classes(),
                        __brand,
                        $p.tagline.take().map(|text| p![class: $p.tagline_class(), text]),
                        __socials,
                    ],
                    __has_cols.then(|| nav![aria-label: "Footer", class: $p.cols_classes(__count), __cols]),
                ],
                __news,
                __bottom,
            ],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start sitefooter Sitefooter; $($t)*) };
}

props! {
    Newsletter ["stacked", "card", "center"] {
        title: String,
        text: String,
        placeholder: String,
        action: String,
        note: String,
        done: bool,
        thanks: String,
        name: String,
        to: String,
        label: String,
        title_class: String,
        text_class: String,
        form_class: String,
        input_class: String,
        button_class: String,
    }
}

impl<N> Newsletter<N> {
    fn headed(&self) -> bool {
        self.title.is_some() || self.text.is_some()
    }

    pub fn class(&self) -> String {
        let panel = if self.look.has("card") {
            "rounded-3xl border border-stone-900/10 bg-white p-6 shadow-sm sm:p-10 dark:border-white/10 dark:bg-stone-900"
        } else {
            ""
        };
        self.look.finish(&cx(&["@container w-full min-w-0", panel]))
    }

    pub fn inner_class(&self) -> &'static str {
        if self.look.has("center") {
            "mx-auto flex min-w-0 max-w-xl flex-col items-center gap-6 text-center"
        } else if self.headed() && !self.look.has("stacked") {
            "grid min-w-0 gap-6 @3xl:grid-cols-2 @3xl:items-center @3xl:gap-10"
        } else {
            "flex min-w-0 flex-col gap-6"
        }
    }

    pub fn title_classes(&self) -> String {
        crate::tw("text-balance text-2xl font-semibold tracking-tight text-stone-950 @3xl:text-3xl dark:text-white", self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        crate::tw("mt-3 text-pretty text-base leading-7 text-stone-600 dark:text-stone-400", self.text_class.as_deref())
    }

    pub fn form_classes(&self) -> String {
        let base = if self.look.has("stacked") {
            "flex w-full min-w-0 max-w-md flex-col gap-3"
        } else {
            "flex w-full min-w-0 max-w-lg flex-col gap-3 @md:flex-row @md:items-start"
        };
        let place = if self.look.has("center") { "mx-auto" } else { "" };
        crate::tw(&cx(&[base, place]), self.form_class.as_deref())
    }

    pub fn box_classes(&self) -> String {
        let mut look = self.look.clone();
        look.class = None;
        crate::tw(&cx(&[&crate::kit::field::shell(&look), "@md:flex-1"]), self.input_class.as_deref())
    }

    pub fn button_classes(&self) -> String {
        let look = Look { color: Some(self.look.color_or(Color::Primary)), size: self.look.size, sized: self.look.sized, radius: self.look.radius, ..Look::default() };
        let size = match self.look.size {
            Size::Xs => "h-8",
            Size::Sm => "h-9",
            Size::Md => "h-11",
            Size::Lg => "h-12",
            Size::Xl => "h-14",
        };
        crate::tw(&crate::tw(&crate::kit::button::classes(&look, false, false), Some(size)), self.button_class.as_deref())
    }

    pub fn note_class(&self) -> &'static str {
        "mt-3 text-xs leading-5 text-stone-500 dark:text-stone-400"
    }

    pub fn done_class(&self) -> String {
        let tone = self.look.tone_or(Color::Success);
        cx(&["flex w-full max-w-lg items-center gap-3 rounded-2xl border px-4 py-3 text-sm font-medium [&_svg]:size-5 [&_svg]:shrink-0", tone.line_soft, tone.fill_soft, tone.ink])
    }
}

#[macro_export]
macro_rules! newsletter {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        $crate::__newsletter!($p [$($a)*] [bind: $b,])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        $crate::__newsletter!($p [$($a)*] [])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start newsletter Newsletter; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start newsletter Newsletter; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __newsletter {
    ($p:ident [$($a:tt)*] [$($bind:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("newsletter", &__uid);
        let __input_id = ::std::format!("{__id}-email");
        let __done = $p.done.unwrap_or(false);
        let __to = $p.to.take();
        let __method = __to.as_ref().map(|_| "post");
        let __head: ::core::option::Option<Node> = if $p.title.is_some() || $p.text.is_some() {
            ::core::option::Option::Some(div![class: "min-w-0",
                $p.title.take().map(|title| h2![class: $p.title_classes(), title]),
                $p.text.take().map(|text| p![class: $p.text_classes(), text]),
            ])
        } else {
            ::core::option::Option::None
        };
        let __form = form![class: $p.form_classes(), action: __to, "method": __method, hidden: __done, $($a)*
            label![class: "sr-only", "for": __input_id.clone(), $p.label.take().unwrap_or_else(|| "Email address".into())],
            div![class: $p.box_classes(),
                input![class: $crate::kit::field::CONTROL, id: __input_id.clone(), "type": "email", name: $p.name.take().unwrap_or_else(|| "email".into()),
                    required: true, "autocomplete": "email", placeholder: $p.placeholder.take().unwrap_or_else(|| "Enter your email".into()), $($bind)*
                ],
            ],
            button![class: $p.button_classes(), "type": "submit", $p.action.take().unwrap_or_else(|| "Subscribe".into())],
        ];
        let __thanks = p![class: $p.done_class(), hidden: !__done,
            span![aria-hidden: "true", class: "inline-flex", markup($crate::icons::circle_check().to_string())],
            $p.thanks.take().unwrap_or_else(|| "Thanks! Please check your inbox.".into()),
        ];
        let __note = $p.note.take().map(|note| p![class: $p.note_class(), hidden: __done, note]);
        div![class: $p.class(), id: __id,
            div![class: $p.inner_class(),
                __head,
                div![class: "min-w-0 w-full", __form, div![aria-live: "polite", __thanks], __note, ::std::mem::take(&mut $p.kids)],
            ],
        ]
    }};
}

props! {
    Member ["row", "round", "center"] {
        level: crate::Num,
        name: String,
        role: String,
        src: String,
        text: String,
        href: String,
        socials: crate::kit::Pairs,
        photo_class: String,
        name_class: String,
        role_class: String,
    }
}

impl<N> Member<N> {
    fn row(&self) -> bool {
        self.look.has("row")
    }

    fn round(&self) -> bool {
        self.look.has("round")
    }

    pub fn class(&self) -> String {
        let base = if self.row() {
            "flex w-full min-w-0 items-center gap-4"
        } else if self.round() || self.look.has("center") {
            "flex w-full min-w-0 flex-col items-center gap-4 text-center"
        } else {
            "flex w-full min-w-0 flex-col gap-5"
        };
        self.look.finish(base)
    }

    pub fn photo_classes(&self, name: &str, picture: bool) -> String {
        let shape = if self.row() {
            "size-14 shrink-0 rounded-full text-lg"
        } else if self.round() {
            "size-24 rounded-full text-2xl @3xl:size-28"
        } else {
            "aspect-[4/5] w-full rounded-2xl text-5xl"
        };
        let fill = if picture {
            "bg-stone-100 object-cover dark:bg-stone-800".to_string()
        } else {
            let tone = Color::from_text(name).tone();
            cx(&["grid place-items-center font-semibold tracking-tight", tone.fill_soft, tone.ink])
        };
        crate::tw(&cx(&[shape, &fill]), self.photo_class.as_deref())
    }

    pub fn name_classes(&self) -> String {
        let size = if self.row() { "text-base" } else { "text-lg" };
        crate::tw(&cx(&["font-semibold leading-7 tracking-tight text-stone-950 dark:text-white", size]), self.name_class.as_deref())
    }

    pub fn role_classes(&self) -> String {
        crate::tw(&cx(&["text-sm leading-6", self.look.tone_or(Color::Default).text]), self.role_class.as_deref())
    }

    pub fn body_class(&self) -> &'static str {
        if self.row() {
            "min-w-0"
        } else {
            "flex min-w-0 flex-col gap-1"
        }
    }

    pub fn socials_class(&self) -> &'static str {
        if self.round() || self.look.has("center") {
            "-mx-1 mt-2 flex flex-wrap justify-center gap-0.5"
        } else {
            "-mx-2 mt-2 flex flex-wrap gap-0.5"
        }
    }
}

#[macro_export]
macro_rules! member {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __name = $p.name.take().unwrap_or_default();
        let __photo: Node = match $p.src.take() {
            ::core::option::Option::Some(src) => img![class: $p.photo_classes(&__name, true), src: src, alt: __name.clone(), "loading": "lazy", "decoding": "async"],
            ::core::option::Option::None => div![class: $p.photo_classes(&__name, false), aria-hidden: "true", $crate::kit::initials(&__name)],
        };
        let __title: Node = match $p.href.take() {
            ::core::option::Option::Some(href) => a![class: "rounded-sm hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600", href: href, __name.clone()],
            ::core::option::Option::None => Node::from(__name.clone()),
        };
        let __socials = $crate::__socials!($p.socials.take(), ::core::option::Option::Some(__name.clone()), $p.socials_class());
        div![class: $p.class(), id: $p.look.id.take(), $($a)*
            __photo,
            div![class: $p.body_class(),
                $crate::__titled!($p 3; class: $p.name_classes(), __title),
                $p.role.take().map(|role| p![class: $p.role_classes(), role]),
                $p.text.take().map(|text| p![class: "mt-2 text-sm leading-6 text-stone-600 dark:text-stone-400", text]),
                __socials,
                ::std::mem::take(&mut $p.kids),
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start member Member; name: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start member Member; $($t)*) };
}

props! {
    Team ["round", "row", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        items: crate::Rows,
        cols: crate::Num,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        grid_class: String,
    }
}

headed!(Team, |look| !look.has("left"), |_| false);

impl<N> Team<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn grid_classes(&self, headed: bool) -> String {
        let small = self.look.has("round");
        let cols = self.cols.map(|cols| cols.get().round() as usize).unwrap_or(if self.look.has("row") { 3 } else { 4 }).clamp(1, 6);
        let layout = match (cols, small) {
            (1, _) => "grid-cols-1",
            (2, true) => "grid-cols-2",
            (2, false) => "grid-cols-1 @md:grid-cols-2",
            (3, true) => "grid-cols-2 @2xl:grid-cols-3",
            (3, false) => "grid-cols-1 @md:grid-cols-2 @3xl:grid-cols-3",
            (4, true) => "grid-cols-2 @2xl:grid-cols-3 @4xl:grid-cols-4",
            (4, false) => "grid-cols-1 @md:grid-cols-2 @3xl:grid-cols-3 @5xl:grid-cols-4",
            (5, _) => "grid-cols-2 @2xl:grid-cols-3 @4xl:grid-cols-5",
            _ => "grid-cols-2 @2xl:grid-cols-4 @5xl:grid-cols-6",
        };
        crate::tw(&cx(&["grid min-w-0 gap-x-8 gap-y-12", layout, if headed { AFTER_HEAD } else { "" }]), self.grid_class.as_deref())
    }
}

#[macro_export]
macro_rules! team {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("team", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let mut __cells: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for __row in $p.items.take().unwrap_or_default().iter() {
            let mut __mp: $crate::kit::Member<Node> = ::core::default::Default::default();
            __mp.name = __row.first().cloned();
            __mp.role = __row.get(1).cloned().filter(|role| !role.is_empty());
            __mp.src = __row.get(2).cloned().filter(|src| !src.is_empty());
            if $p.look.has("round") { __mp.look.set_in("round", $crate::kit::Member::<()>::WORDS); }
            if $p.look.has("row") { __mp.look.set_in("row", $crate::kit::Member::<()>::WORDS); }
            __cells.push(li![class: "min-w-0", $crate::member!(@view __mp [] [] [])]);
        }
        for __kid in ::std::mem::take(&mut $p.kids) {
            __cells.push(li![class: "min-w-0", __kid]);
        }
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            __head,
            ul![class: $p.grid_classes(__headed), role: "list", __cells],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start team Team; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start team Team; $($t)*) };
}

props! {
    Bento ["left"] {
        eyebrow: String,
        title: String,
        text: String,
        cols: crate::Num,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        grid_class: String,
    }
}

headed!(Bento, |look| !look.has("left"), |_| false);

impl<N> Bento<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn grid_classes(&self, headed: bool) -> String {
        let cols = match self.cols.map(|cols| cols.get().round() as usize).unwrap_or(3) {
            0..=2 => "",
            3 => "@4xl:grid-cols-3",
            _ => "@4xl:grid-cols-4",
        };
        let gap = self.look.pick(["gap-2", "gap-3", "gap-4", "gap-5", "gap-6"]);
        crate::tw(
            &cx(&["grid min-w-0 grid-cols-1 @2xl:grid-cols-2 @2xl:auto-rows-[minmax(12rem,auto)]", cols, gap, if headed { AFTER_HEAD } else { "" }]),
            self.grid_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! bento {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("bento", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            __head,
            div![class: $p.grid_classes(__headed), ::std::mem::take(&mut $p.kids)],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start bento Bento; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start bento Bento; $($t)*) };
}

props! {
    Tile ["wide", "tall", "big", "full", "cover", "center"] {
        level: crate::Num,
        eyebrow: String,
        title: String,
        text: String,
        icon: Visual,
        image: String,
        alt: String,
        media: N,
        href: String,
        cols: crate::Num,
        rows: crate::Num,
        title_class: String,
        text_class: String,
        media_class: String,
        body_class: String,
        icon_class: String,
    }
}

impl<N> Tile<N> {
    fn cover(&self) -> bool {
        self.look.has("cover") && self.image.is_some()
    }

    pub fn strong(&self) -> bool {
        self.cover() || surface(&self.look).1
    }

    pub fn spans(&self) -> String {
        let look = &self.look;
        let cols = match self.cols.map(|cols| cols.get().round() as usize) {
            Some(2) => "@2xl:col-span-2",
            Some(3) => "@2xl:col-span-2 @4xl:col-span-3",
            Some(n) if n >= 4 => "@2xl:col-span-2 @4xl:col-span-4",
            _ if look.has("full") => "col-span-full",
            _ if look.has("wide") || look.has("big") => "@2xl:col-span-2",
            _ => "",
        };
        let rows = match self.rows.map(|rows| rows.get().round() as usize) {
            Some(2) => "@2xl:row-span-2",
            Some(n) if n >= 3 => "@2xl:row-span-3",
            _ if look.has("tall") || look.has("big") => "@2xl:row-span-2",
            _ => "",
        };
        cx(&[cols, rows])
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        let paint = if self.cover() { "bg-stone-900 text-white shadow-sm".to_string() } else { surface(look).0 };
        let hover = if self.href.is_some() { "transition duration-200 hover:-translate-y-0.5 hover:shadow-lg focus-within:ring-2 focus-within:ring-orange-600" } else { "" };
        look.finish(&cx(&[
            "group/tile relative isolate flex min-h-48 min-w-0 flex-col overflow-hidden",
            round(look.radius_or(Radius::Xl)),
            &paint,
            hover,
            &self.spans(),
            if look.has("center") { "items-center text-center" } else { "" },
        ]))
    }

    pub fn media_classes(&self) -> String {
        crate::tw(
            "relative min-h-40 min-w-0 flex-1 overflow-hidden [&>img]:absolute [&>img]:inset-0 [&>img]:size-full [&>img]:object-cover [&>img]:transition [&>img]:duration-500 group-hover/tile:[&>img]:scale-105",
            self.media_class.as_deref(),
        )
    }

    pub fn body_classes(&self, media: bool) -> String {
        let place = if self.cover() {
            "mt-auto bg-gradient-to-t from-black/80 via-black/40 to-transparent pt-16"
        } else if media {
            ""
        } else {
            "flex-1"
        };
        let center = if self.look.has("center") { "items-center justify-center" } else { "" };
        crate::tw(&cx(&["relative flex min-w-0 flex-col gap-2 p-6", place, center]), self.body_class.as_deref())
    }

    pub fn icon_classes(&self) -> String {
        let paint = if self.strong() {
            "bg-white/15 text-current".to_string()
        } else {
            let tone = self.look.tone_or(Color::Primary);
            cx(&[tone.fill_soft, tone.text])
        };
        crate::tw(&cx(&["mb-2 grid size-10 shrink-0 place-items-center rounded-xl text-lg [&_svg]:size-5", &paint]), self.icon_class.as_deref())
    }

    pub fn eyebrow_class(&self) -> String {
        if self.strong() {
            "text-xs font-semibold uppercase tracking-wider opacity-80".into()
        } else {
            cx(&["text-xs font-semibold uppercase tracking-wider", self.look.tone_or(Color::Primary).text])
        }
    }

    pub fn title_classes(&self) -> String {
        let color = if self.strong() { "" } else { "text-stone-950 dark:text-white" };
        let size = self.look.pick(["text-sm", "text-base", "text-lg", "text-xl", "text-2xl"]);
        crate::tw(&cx(&["font-semibold leading-snug tracking-tight", size, color]), self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        let color = if self.strong() { "opacity-90" } else { MUTED };
        crate::tw(&cx(&["text-pretty text-sm leading-6", color]), self.text_class.as_deref())
    }
}

#[macro_export]
macro_rules! tile {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __cover = $p.look.has("cover") && $p.image.is_some();
        let __class = $p.class();
        let __behind: ::core::option::Option<Node> = if __cover {
            $p.image.take().map(|src| img![class: "absolute inset-0 -z-10 size-full object-cover transition duration-500 group-hover/tile:scale-105", src: src, alt: $p.alt.take().unwrap_or_default(), "loading": "lazy", "decoding": "async"])
        } else {
            ::core::option::Option::None
        };
        let __media: ::core::option::Option<Node> = match ($p.media.take(), $p.image.take()) {
            (::core::option::Option::Some(media), _) => ::core::option::Option::Some(div![class: $p.media_classes(), media]),
            (::core::option::Option::None, ::core::option::Option::Some(src)) => ::core::option::Option::Some(div![class: $p.media_classes(),
                img![src: src, alt: $p.alt.take().unwrap_or_default(), "loading": "lazy", "decoding": "async"],
            ]),
            _ => ::core::option::Option::None,
        };
        let __body_class = $p.body_classes(__media.is_some());
        let __title: ::core::option::Option<Node> = $p.title.take().map(|title| match $p.href.take() {
            ::core::option::Option::Some(href) => $crate::__titled!($p 3; class: $p.title_classes(), a![class: "outline-none after:absolute after:inset-0 after:z-10", href: href, title]),
            ::core::option::Option::None => $crate::__titled!($p 3; class: $p.title_classes(), title),
        });
        div![class: __class, id: $p.look.id.take(), $($a)*
            __behind,
            __media,
            div![class: __body_class,
                $crate::__icon!($p.icon.take(), $p.icon_classes()),
                $p.eyebrow.take().map(|eyebrow| p![class: $p.eyebrow_class(), eyebrow]),
                __title,
                $p.text.take().map(|text| p![class: $p.text_classes(), text]),
                ::std::mem::take(&mut $p.kids),
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start tile Tile; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start tile Tile; $($t)*) };
}

pub enum Mark {
    Yes,
    No,
    Text(String),
}

pub fn mark(cell: &str) -> Mark {
    match cell.trim().to_ascii_lowercase().as_str() {
        "yes" | "y" | "true" | "✓" | "✔" | "✔️" | "included" | "x" => Mark::Yes,
        "no" | "n" | "false" | "-" | "—" | "–" | "✗" | "✕" | "" => Mark::No,
        _ => Mark::Text(cell.trim().to_string()),
    }
}

const STICKY_BG: &str = "bg-white dark:bg-stone-950";

props! {
    Compare ["striped", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        plans: crate::Strs,
        rows: crate::Rows,
        best: String,
        prices: crate::Strs,
        per: String,
        hrefs: crate::Strs,
        action: String,
        badge: String,
        empty: String,
        page_size: crate::Num,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        table_class: String,
        plan_class: String,
        cell_class: String,
    }
}

headed!(Compare, |look| !look.has("left"), |_| false);

impl<N> Compare<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn best_at(&self) -> Option<usize> {
        let best = self.best.as_deref()?.trim().to_lowercase();
        self.plans.as_ref()?.iter().position(|plan| plan.trim().to_lowercase() == best)
    }

    pub fn scroll_class(&self, headed: bool) -> String {
        cx(&["relative min-w-0 overflow-x-auto rounded-sm @4xl:overflow-x-visible focus-visible:outline-2 focus-visible:outline-orange-600", if headed { AFTER_HEAD } else { "" }])
    }

    pub fn table_classes(&self) -> String {
        crate::tw("w-full min-w-[36rem] border-separate border-spacing-0 text-left text-sm", self.table_class.as_deref())
    }

    pub fn corner_class(&self) -> String {
        cx(&["sticky left-0 top-0 z-20 w-32 border-b @xl:w-44 @4xl:w-[30%] border-stone-900/10 p-4 align-bottom dark:border-white/10", STICKY_BG])
    }

    pub fn plan_classes(&self, best: bool) -> String {
        let _ = best;
        crate::tw(&cx(&["sticky top-0 z-10 border-b border-stone-900/10 px-4 pb-5 pt-4 align-bottom dark:border-white/10", STICKY_BG]), self.plan_class.as_deref())
    }

    pub fn best_bar(&self) -> String {
        cx(&["absolute inset-x-0 top-0 h-0.5", self.look.tone_or(Color::Primary).fill])
    }

    pub fn badge_class(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        cx(&["mb-2 inline-flex w-fit rounded-full px-2.5 py-0.5 text-xs font-semibold", &calm(tone.soft)])
    }

    pub fn button_class(&self, best: bool) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let paint = if best { tone.solid } else { Color::Default.tone().outline };
        cx(&["mt-4 inline-flex h-9 w-full items-center justify-center rounded-lg px-3 text-sm font-semibold transition focus-visible:outline-2 focus-visible:outline-offset-2", paint, tone.focus])
    }

    pub fn label_class(&self, striped: bool) -> String {
        cx(&["sticky left-0 z-10 border-b border-stone-900/10 px-3 py-3.5 font-medium @xl:px-4 text-stone-900 dark:border-white/10 dark:text-stone-100", if striped { "bg-stone-50 dark:bg-stone-900" } else { STICKY_BG }])
    }

    pub fn cell_classes(&self, best: bool, striped: bool) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let fill = if best { tone.fill_soft } else if striped { "bg-stone-50 dark:bg-stone-900" } else { "" };
        crate::tw(&cx(&["border-b border-stone-900/10 px-4 py-3.5 text-center text-stone-700 dark:border-white/10 dark:text-stone-300", fill]), self.cell_class.as_deref())
    }

    pub fn group_class(&self) -> &'static str {
        "border-b border-stone-900/10 px-4 pb-3 pt-8 text-left text-sm font-semibold text-stone-950 dark:border-white/10 dark:text-white"
    }

    pub fn yes_class(&self) -> String {
        cx(&["mx-auto inline-flex [&_svg]:size-5", self.look.tone_or(Color::Primary).text])
    }
}

pub fn is_group(row: &[String]) -> bool {
    row.len() == 1 || (row.len() > 1 && row[1..].iter().all(|cell| cell.trim().is_empty()))
}

pub fn group_before(rows: &[Vec<String>], from: usize) -> (Option<&Vec<String>>, usize) {
    let from = from.min(rows.len());
    if from == 0 || !rows.get(from).is_some_and(|row| !is_group(row)) {
        return (None, 0);
    }
    match rows[..from].iter().rposition(|row| is_group(row)) {
        Some(at) => (Some(&rows[at]), from - at - 1),
        None => (None, from),
    }
}

#[macro_export]
macro_rules! compare {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("compare", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __caption = $p.title.clone().unwrap_or_else(|| "Plan comparison".into());
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __best = $p.best_at();
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let __plans = $p.plans.take().unwrap_or_default();
        let __prices = $p.prices.take().unwrap_or_default();
        let __hrefs = $p.hrefs.take().unwrap_or_default();
        let __per = $p.per.take();
        let __action = $p.action.take().unwrap_or_else(|| "Get started".into());
        let __badge = $p.badge.take().unwrap_or_else(|| "Most popular".into());
        let __width = __plans.len();
        let __striped = $p.look.has("striped");
        let mut __heads: ::std::vec::Vec<Node> = ::std::vec![th![class: $p.corner_class(), "scope": "col", span![class: "sr-only", "Feature"]]];
        for (__at, __plan) in __plans.iter().enumerate() {
            let __is_best = __best == ::core::option::Option::Some(__at);
            __heads.push(th![class: $p.plan_classes(__is_best), "scope": "col",
                __is_best.then(|| span![class: $p.best_bar(), aria-hidden: "true"]),
                div![class: "flex flex-col",
                    __is_best.then(|| span![class: $p.badge_class(), __badge.clone()]),
                    span![class: "text-base font-semibold text-stone-950 dark:text-white", __plan.clone()],
                    __prices.get(__at).map(|price| p![class: "mt-1 flex items-baseline gap-1",
                        span![class: "text-2xl font-semibold tracking-tight text-stone-950 dark:text-white", price.to_string()],
                        __per.clone().map(|per| span![class: "text-sm font-normal text-stone-500 dark:text-stone-400", per]),
                    ]),
                    __hrefs.get(__at).map(|href| a![class: $p.button_class(__is_best), href: href.to_string(), aria-label: ::std::format!("{} – {}", __action, __plan), __action.clone()]),
                ],
            ]);
        }
        let mut __body: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let __rows = $p.rows.take().unwrap_or_default().0;
        let __awake = $crate::__awake!($crate::kit::data::too_many($p.page_size, __rows.len()));
        let __turned = state(1usize);
        let __sheet = $crate::kit::data::Sheet::new(__rows.len(), $crate::kit::data::page_when($p.page_size, __rows.len(), __awake), __turned.get());
        let __foot = $crate::__foot!($p __sheet __turned, "mt-4", ::core::clone::Clone::clone(&__id), "Rows", "Comparison pages");
        let __foot_sample = if $crate::kit::data::turned_off($p.page_size) { ::core::option::Option::None } else { $crate::__foot_sample!($p __sheet) };
        if let ::core::option::Option::Some(__none) = $p.empty.take().filter(|_| __rows.is_empty()) {
            __body.push(tr![td![class: "px-4 py-10 text-center text-sm text-stone-500 dark:text-stone-400", "colspan": (__width + 1).to_string(), __none]]);
        }
        let (__group, __passed) = $crate::kit::sections::group_before(&__rows, __sheet.from);
        let mut __line = __passed;
        for __row in __group.into_iter().chain(&__rows[__sheet.from..__sheet.to]) {
            if $crate::kit::sections::is_group(__row) {
                __body.push(tr![th![class: $p.group_class(), "scope": "colgroup", "colspan": (__width + 1).to_string(), __row[0].clone()]]);
                __line = 0;
                continue;
            }
            let __odd = __striped && __line % 2 == 1;
            __line += 1;
            let mut __cells: ::std::vec::Vec<Node> = ::std::vec![th![class: $p.label_class(__odd), "scope": "row", __row.first().cloned().unwrap_or_default()]];
            for __at in 0..__width {
                let __is_best = __best == ::core::option::Option::Some(__at);
                let __value: Node = match $crate::kit::sections::mark(__row.get(__at + 1).map(::std::string::String::as_str).unwrap_or("")) {
                    $crate::kit::sections::Mark::Yes => Node::from(::std::vec![
                        span![class: $p.yes_class(), aria-hidden: "true", markup($crate::icons::check().to_string())],
                        span![class: "sr-only", "Included"],
                    ]),
                    $crate::kit::sections::Mark::No => Node::from(::std::vec![
                        span![class: "mx-auto inline-flex text-stone-300 dark:text-stone-600 [&_svg]:size-5", aria-hidden: "true", markup($crate::icons::minus().to_string())],
                        span![class: "sr-only", "Not included"],
                    ]),
                    $crate::kit::sections::Mark::Text(text) => Node::from(text),
                };
                __cells.push(td![class: $p.cell_classes(__is_best, __odd), __value]);
            }
            __body.push(tr![__cells]);
        }
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            __head,
            div![class: $p.scroll_class(__headed), role: "region", aria-label: __caption.clone(), "tabindex": "0",
                table![class: $p.table_classes(),
                    caption![class: "sr-only", __caption],
                    thead![tr![__heads]],
                    tbody![__body],
                ],
            ],
            __foot,
            __foot_sample,
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start compare Compare; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start compare Compare; $($t)*) };
}

props! {
    Post ["row", "plain"] {
        level: crate::Num,
        title: String,
        href: String,
        image: String,
        alt: String,
        category: String,
        text: String,
        author: String,
        avatar: String,
        role: String,
        date: String,
        datetime: String,
        read: String,
        image_class: String,
        title_class: String,
        text_class: String,
        body_class: String,
    }
}

impl<N> Post<N> {
    fn row(&self) -> bool {
        self.look.has("row")
    }

    fn plain(&self) -> bool {
        self.look.has("plain")
    }

    pub fn class(&self) -> String {
        let panel = if self.plain() {
            "rounded-2xl has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-4 has-[:focus-visible]:outline-orange-600"
        } else {
            "overflow-hidden rounded-2xl border border-stone-900/10 bg-white shadow-sm transition duration-200 hover:-translate-y-0.5 hover:shadow-lg focus-within:ring-2 focus-within:ring-orange-600 dark:border-white/10 dark:bg-stone-900"
        };
        self.look.finish(&cx(&["@container group/post relative isolate flex w-full min-w-0 flex-col", panel]))
    }

    pub fn inner_class(&self) -> &'static str {
        if self.row() {
            "flex h-full min-w-0 flex-col @xl:flex-row"
        } else {
            "flex h-full min-w-0 flex-col"
        }
    }

    pub fn image_classes(&self) -> String {
        let shape = if self.row() { "aspect-[16/9] @xl:aspect-auto @xl:w-2/5 @xl:shrink-0 @xl:min-h-56" } else { "aspect-[16/9]" };
        let corner = if self.plain() { "rounded-2xl" } else { "" };
        crate::tw(
            &cx(&["relative min-w-0 overflow-hidden bg-stone-100 dark:bg-stone-800 [&>img]:absolute [&>img]:inset-0 [&>img]:size-full [&>img]:object-cover [&>img]:transition [&>img]:duration-500 group-hover/post:[&>img]:scale-105", shape, corner]),
            self.image_class.as_deref(),
        )
    }

    pub fn body_classes(&self) -> String {
        let pad = if self.plain() { "pt-5" } else { "p-5 @xl:p-6" };
        crate::tw(&cx(&["flex min-w-0 flex-1 flex-col gap-3", pad]), self.body_class.as_deref())
    }

    pub fn category_class(&self) -> String {
        cx(&["relative z-20 rounded-full px-2.5 py-0.5 font-medium", &calm(self.look.tone_or(Color::Primary).soft)])
    }

    pub fn title_classes(&self) -> String {
        let size = if self.row() { "text-lg @xl:text-xl" } else { "text-lg" };
        crate::tw(&cx(&["text-balance font-semibold leading-snug tracking-tight text-stone-950 dark:text-white", size]), self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        crate::tw("line-clamp-3 text-sm leading-6 text-stone-600 dark:text-stone-400", self.text_class.as_deref())
    }

    pub fn face_class(&self, name: &str, picture: bool) -> String {
        if picture {
            "size-9 shrink-0 rounded-full bg-stone-100 object-cover dark:bg-stone-800".into()
        } else {
            let tone = Color::from_text(name).tone();
            cx(&["grid size-9 shrink-0 place-items-center rounded-full text-xs font-semibold", tone.fill_soft, tone.ink])
        }
    }
}

#[macro_export]
macro_rules! post {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __cover = $p.image.take().map(|src| div![class: $p.image_classes(),
            img![src: src, alt: $p.alt.take().unwrap_or_default(), "loading": "lazy", "decoding": "async"],
        ]);
        let __date = $p.date.take();
        let __read = $p.read.take();
        let __category = $p.category.take();
        let __meta: ::core::option::Option<Node> = if __date.is_some() || __read.is_some() || __category.is_some() {
            ::core::option::Option::Some(div![class: "flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-stone-500 dark:text-stone-400",
                __category.map(|category| span![class: $p.category_class(), category]),
                __date.map(|date| time![datetime: $p.datetime.take(), date]),
                __read.map(|read| span![read]),
            ])
        } else {
            ::core::option::Option::None
        };
        let __title: ::core::option::Option<Node> = $p.title.take().map(|title| $crate::__titled!($p 3; class: $p.title_classes(), match $p.href.take() {
            ::core::option::Option::Some(href) => a![class: "outline-none after:absolute after:inset-0 after:z-10", href: href, title],
            ::core::option::Option::None => Node::from(title),
        }));
        let __author: ::core::option::Option<Node> = $p.author.take().map(|name| {
            let __face: Node = match $p.avatar.take() {
                ::core::option::Option::Some(src) => img![class: $p.face_class(&name, true), src: src, alt: "", "loading": "lazy"],
                ::core::option::Option::None => span![class: $p.face_class(&name, false), aria-hidden: "true", $crate::kit::initials(&name)],
            };
            div![class: "mt-auto flex items-center gap-3 pt-2",
                __face,
                div![class: "min-w-0 text-sm leading-5",
                    p![class: "truncate font-semibold text-stone-900 dark:text-white", name],
                    $p.role.take().map(|role| p![class: "truncate text-stone-500 dark:text-stone-400", role]),
                ],
            ]
        });
        article![class: $p.class(), id: $p.look.id.take(), $($a)*
            div![class: $p.inner_class(),
                __cover,
                div![class: $p.body_classes(),
                    __meta,
                    __title,
                    $p.text.take().map(|text| p![class: $p.text_classes(), text]),
                    ::std::mem::take(&mut $p.kids),
                    __author,
                ],
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start post Post; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start post Post; $($t)*) };
}

pub fn epoch_ms(text: &str) -> Option<f64> {
    let text = text.trim();
    let split = text.find(['T', ' ']).unwrap_or(text.len());
    let (date, rest) = text.split_at(split);
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let rest = rest.trim_start_matches(['T', ' ']);
    let (clock, offset) = if let Some(clock) = rest.strip_suffix('Z') {
        (clock, 0)
    } else if let Some(at) = rest.rfind(['+', '-']).filter(|at| *at > 0) {
        let sign = if rest[at..].starts_with('-') { -1 } else { 1 };
        let mut zone = rest[at + 1..].split(':');
        let hours: i64 = zone.next()?.parse().ok()?;
        let minutes: i64 = zone.next().unwrap_or("0").parse().ok()?;
        (&rest[..at], sign * (hours * 60 + minutes))
    } else {
        (rest, 0)
    };
    let mut clock = clock.split(':');
    let hours: i64 = clock.next().filter(|part| !part.is_empty()).unwrap_or("0").parse().ok()?;
    let minutes: i64 = clock.next().unwrap_or("0").parse().ok()?;
    let seconds: f64 = clock.next().unwrap_or("0").parse().ok()?;
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(((days * 86_400 + hours * 3_600 + minutes * 60 - offset * 60) as f64 + seconds) * 1000.0)
}

pub fn clock(browser: f64) -> f64 {
    if browser > 0.0 {
        return browser;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|since| since.as_millis() as f64).unwrap_or(0.0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        0.0
    }
}

pub fn split_ms(left: f64) -> [u64; 4] {
    let total = (left.max(0.0) / 1000.0).floor() as u64;
    [total / 86_400, total / 3_600 % 24, total / 60 % 60, total % 60]
}

const COUNT_DIGITS: [&str; 5] = ["text-lg", "text-xl @sm:text-2xl", "text-2xl @sm:text-4xl", "text-3xl @sm:text-5xl", "text-4xl @sm:text-6xl"];

props! {
    Countdown ["plain", "nodays", "center"] {
        to: String,
        at: crate::Num,
        done: String,
        labels: crate::Strs,
        unit_class: String,
        digit_class: String,
        label_class: String,
    }
}

impl<N> Countdown<N> {
    pub fn target(&self) -> Option<f64> {
        self.at.map(|at| at.get()).or_else(|| self.to.as_deref().and_then(epoch_ms))
    }

    pub fn class(&self) -> String {
        let width = self.look.pick(["max-w-xs", "max-w-sm", "max-w-lg", "max-w-xl", "max-w-3xl"]);
        self.look.finish(&cx(&["@container w-full min-w-0", width, if self.look.has("center") { "mx-auto text-center" } else { "" }]))
    }

    pub fn units_class(&self) -> &'static str {
        match (self.look.has("plain"), self.look.has("nodays")) {
            (true, _) => "flex flex-wrap items-end gap-x-5 gap-y-2",
            (false, true) => "grid grid-cols-3 gap-2 @sm:gap-3",
            (false, false) => "grid grid-cols-4 gap-2 @sm:gap-3",
        }
    }

    pub fn unit_classes(&self) -> String {
        let base = if self.look.has("plain") {
            "flex min-w-0 flex-col".to_string()
        } else {
            let paint = match self.look.variant {
                None if self.look.color.is_some() => {
                    let tone = self.look.tone();
                    cx(&["border", tone.line_soft, tone.fill_soft, tone.ink])
                }
                _ => surface(&self.look).0,
            };
            cx(&["flex min-w-0 flex-col items-center gap-1 px-1 py-3 @sm:py-4", round(self.look.radius_or(Radius::Lg)), &paint])
        };
        crate::tw(&base, self.unit_class.as_deref())
    }

    pub fn digit_classes(&self) -> String {
        crate::tw(&cx(&["font-semibold leading-none tracking-tight tabular-nums", self.look.pick(COUNT_DIGITS)]), self.digit_class.as_deref())
    }

    pub fn label_classes(&self) -> String {
        crate::tw("truncate text-[0.65rem] font-medium uppercase tracking-wider opacity-70 @sm:text-xs", self.label_class.as_deref())
    }

    pub fn done_class(&self) -> String {
        cx(&["text-2xl font-semibold tracking-tight @sm:text-3xl", self.look.tone_or(Color::Primary).text])
    }

    pub fn label_for(&self, at: usize) -> String {
        const NAMES: [&str; 4] = ["Days", "Hours", "Minutes", "Seconds"];
        self.labels.as_ref().and_then(|labels| labels.get(at).map(str::to_string)).unwrap_or_else(|| NAMES[at].to_string())
    }
}

#[macro_export]
macro_rules! countdown {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __now = $crate::kit::sections::clock(now());
        let __target = $p.target();
        let __left = __target.map(|target| (target - __now).max(0.0)).unwrap_or(0.0);
        let mut __parts = $crate::kit::sections::split_ms(__left);
        let __nodays = $p.look.has("nodays");
        if __nodays { __parts[1] += __parts[0] * 24; }
        let __done = $p.done.take();
        let __finished = __target.is_some() && __left <= 0.0 && __done.is_some();
        let __summary = ::std::format!("{} days, {} hours, {} minutes and {} seconds left", __parts[0], __parts[1], __parts[2], __parts[3]);
        let (__unit, __digit, __label) = ($p.unit_classes(), $p.digit_classes(), $p.label_classes());
        let __units: ::std::vec::Vec<Node> = (if __nodays { 1usize } else { 0usize }..4)
            .map(|at| div![class: __unit.clone(),
                span![class: __digit.clone(), ::std::format!("{:02}", __parts[at])],
                span![class: __label.clone(), $p.label_for(at)],
            ])
            .collect();
        div![class: $p.class(), id: $p.look.id.take(), role: "timer", aria-label: __summary, $($a)*
            div![class: $p.units_class(), hidden: __finished, aria-hidden: "true", __units],
            __done.map(|done| p![class: $p.done_class(), hidden: !__finished, done]),
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start countdown Countdown; $($t)*) };
}

const HOWTO_COLS: [&str; 3] = ["@3xl:grid-cols-2", "@3xl:grid-cols-3", "@3xl:grid-cols-4"];

props! {
    Howto ["vertical", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        items: crate::kit::Pairs,
        icons: Visuals,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        step_class: String,
        number_class: String,
    }
}

headed!(Howto, |look| !look.has("left"), |_| false);

impl<N> Howto<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn list_class(&self, count: usize, headed: bool) -> String {
        let layout = if self.look.has("vertical") {
            "mx-auto flex max-w-2xl flex-col gap-10".to_string()
        } else {
            cx(&["grid gap-10 @3xl:gap-8", HOWTO_COLS[count.clamp(2, 4) - 2]])
        };
        cx(&["min-w-0", &layout, if headed { AFTER_HEAD } else { "" }])
    }

    pub fn step_classes(&self) -> String {
        let base = if self.look.has("vertical") {
            cx(&[
                "relative flex min-w-0 gap-5 before:absolute before:bottom-[-2.5rem] before:border-l-2 before:border-dashed before:border-stone-900/15 last:before:hidden dark:before:border-white/15",
                self.look.pick(["before:left-4 before:top-10", "before:left-5 before:top-12", "before:left-6 before:top-14", "before:left-7 before:top-16", "before:left-8 before:top-18"]),
            ])
        } else {
            cx(&[
                "relative flex min-w-0 flex-col gap-4 @3xl:after:absolute @3xl:after:-right-4 @3xl:after:border-t-2 @3xl:after:border-dashed @3xl:after:border-stone-900/15 @3xl:last:after:hidden dark:@3xl:after:border-white/15",
                self.look.pick(["@3xl:after:left-12 @3xl:after:top-4", "@3xl:after:left-14 @3xl:after:top-5", "@3xl:after:left-16 @3xl:after:top-6", "@3xl:after:left-18 @3xl:after:top-7", "@3xl:after:left-20 @3xl:after:top-8"]),
            ])
        };
        crate::tw(&base, self.step_class.as_deref())
    }

    pub fn number_classes(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let paint = match self.look.variant {
            Some(Variant::Soft) => cx(&[tone.fill_soft, tone.ink]),
            Some(Variant::Outline | Variant::Dashed) => cx(&["border-2 bg-white dark:bg-stone-950", tone.line, tone.ink]),
            Some(Variant::Gradient) => calm(tone.gradient),
            _ => calm(tone.solid),
        };
        let size = self.look.pick(["size-8 text-xs [&_svg]:size-4", "size-10 text-sm [&_svg]:size-4", "size-12 text-base [&_svg]:size-5", "size-14 text-lg [&_svg]:size-6", "size-16 text-xl [&_svg]:size-7"]);
        crate::tw(&cx(&["relative z-10 grid shrink-0 place-items-center rounded-full font-semibold shadow-sm", size, &paint]), self.number_class.as_deref())
    }
}

#[macro_export]
macro_rules! howto {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("howto", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let __items = $p.items.take().unwrap_or_default();
        let __icons = $p.icons.take().unwrap_or_default();
        let (__step, __number) = ($p.step_classes(), $p.number_classes());
        let __steps: ::std::vec::Vec<Node> = __items.iter().enumerate().map(|(at, (title, text))| li![class: __step.clone(),
            span![class: __number.clone(), aria-hidden: "true", match __icons.get(at) {
                ::core::option::Option::Some(icon) => $crate::__vis!(icon.clone()),
                ::core::option::Option::None => Node::from((at + 1).to_string()),
            }],
            div![class: "min-w-0",
                h3![class: "text-lg font-semibold leading-7 tracking-tight text-stone-950 dark:text-white", span![class: "sr-only", ::std::format!("Step {}: ", at + 1)], title.clone()],
                p![class: "mt-1 text-pretty text-sm leading-6 text-stone-600 dark:text-stone-400", text.clone()],
            ],
        ]).collect();
        let __count = __steps.len();
        let __kids = ::std::mem::take(&mut $p.kids);
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            __head,
            ol![class: $p.list_class(__count, __headed), role: "list", __steps],
            (!__kids.is_empty()).then(|| div![class: "mt-12 flex flex-wrap justify-center gap-3", __kids]),
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start howto Howto; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start howto Howto; $($t)*) };
}

props! {
    Contact ["card", "reverse"] {
        eyebrow: String,
        title: String,
        text: String,
        email: String,
        phone: String,
        address: String,
        hours: String,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        details_class: String,
        form_class: String,
    }
}

headed!(Contact, |_| false, |_| false);

impl<N> Contact<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn grid_class(&self, form: bool) -> &'static str {
        if form {
            "grid min-w-0 gap-12 @4xl:grid-cols-2 @4xl:gap-16"
        } else {
            "grid min-w-0 gap-12"
        }
    }

    pub fn details_classes(&self, headed: bool) -> String {
        crate::tw(&cx(&["flex flex-col gap-6", if headed { "mt-10" } else { "" }]), self.details_class.as_deref())
    }

    pub fn icon_class(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        cx(&["grid size-11 shrink-0 place-items-center rounded-xl [&_svg]:size-5", tone.fill_soft, tone.text])
    }

    pub fn form_classes(&self) -> String {
        let panel = if self.look.has("card") {
            "rounded-3xl border border-stone-900/10 bg-white p-6 shadow-sm @xl:p-8 dark:border-white/10 dark:bg-stone-900"
        } else {
            ""
        };
        crate::tw(&cx(&["min-w-0", panel, if self.look.has("reverse") { "@4xl:order-first" } else { "" }]), self.form_class.as_deref())
    }

    pub fn link_class(&self) -> &'static str {
        "rounded-sm font-medium text-stone-950 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:text-white"
    }
}

#[macro_export]
macro_rules! contact {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("contact", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let __icon = $p.icon_class();
        let __link = $p.link_class();
        let mut __rows: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if let ::core::option::Option::Some(email) = $p.email.take() {
            __rows.push(div![class: "flex gap-4",
                dt![span![class: __icon.clone(), aria-hidden: "true", markup($crate::icons::mail().to_string())], span![class: "sr-only", "Email"]],
                dd![class: "self-center", a![class: __link, href: ::std::format!("mailto:{email}"), email]],
            ]);
        }
        if let ::core::option::Option::Some(phone) = $p.phone.take() {
            let __tel: ::std::string::String = phone.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
            __rows.push(div![class: "flex gap-4",
                dt![span![class: __icon.clone(), aria-hidden: "true", markup($crate::icons::phone().to_string())], span![class: "sr-only", "Phone"]],
                dd![class: "self-center", a![class: __link, href: ::std::format!("tel:{__tel}"), phone]],
            ]);
        }
        if let ::core::option::Option::Some(address) = $p.address.take() {
            let __lines: ::std::vec::Vec<Node> = address.lines().map(|line| span![class: "block", line.to_string()]).collect();
            __rows.push(div![class: "flex gap-4",
                dt![span![class: __icon.clone(), aria-hidden: "true", markup($crate::icons::map_pin().to_string())], span![class: "sr-only", "Address"]],
                dd![class: "self-center text-stone-700 dark:text-stone-300", address![class: "not-italic", __lines]],
            ]);
        }
        if let ::core::option::Option::Some(hours) = $p.hours.take() {
            __rows.push(div![class: "flex gap-4",
                dt![span![class: __icon.clone(), aria-hidden: "true", markup($crate::icons::clock().to_string())], span![class: "sr-only", "Opening hours"]],
                dd![class: "self-center text-stone-700 dark:text-stone-300", hours],
            ]);
        }
        let __details = (!__rows.is_empty()).then(|| dl![class: $p.details_classes(__headed), __rows]);
        let __kids = ::std::mem::take(&mut $p.kids);
        let __form = !__kids.is_empty();
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            div![class: $p.grid_class(__form),
                div![class: "min-w-0", __head, __details],
                __form.then(|| div![class: $p.form_classes(), __kids]),
            ],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start contact Contact; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start contact Contact; $($t)*) };
}

const STAT_VALUE: [&str; 5] = ["text-2xl", "text-3xl", "text-4xl @3xl:text-5xl", "text-5xl @3xl:text-6xl", "text-6xl @3xl:text-7xl"];

props! {
    Stats ["lined", "boxed", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        items: crate::kit::Pairs,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        list_class: String,
        item_class: String,
        value_class: String,
        label_class: String,
    }
}

headed!(Stats, |look| !look.has("left"), |_| false);

impl<N> Stats<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn list_classes(&self, count: usize, headed: bool) -> String {
        let cols = match count {
            0 | 1 => "grid-cols-1",
            2 => "grid-cols-1 @md:grid-cols-2",
            3 => "grid-cols-1 @md:grid-cols-3",
            4 => "grid-cols-2 @3xl:grid-cols-4",
            5 => "grid-cols-2 @2xl:grid-cols-3 @4xl:grid-cols-5",
            _ => "grid-cols-2 @2xl:grid-cols-3 @4xl:grid-cols-6",
        };
        crate::tw(&cx(&["grid min-w-0 gap-x-8 gap-y-10", cols, if headed { AFTER_HEAD } else { "" }]), self.list_class.as_deref())
    }

    pub fn item_classes(&self) -> String {
        let look = &self.look;
        let shape = if look.has("lined") {
            cx(&["border-l-2 pl-6 text-left", look.tone_or(Color::Primary).line])
        } else if look.has("boxed") {
            cx(&[&surface(&Look::default()).0, "rounded-2xl p-6", if look.has("left") { "text-left" } else { "items-center text-center" }])
        } else if look.has("left") {
            "text-left".to_string()
        } else {
            "items-center text-center".to_string()
        };
        crate::tw(&cx(&["flex min-w-0 flex-col-reverse gap-1", &shape]), self.item_class.as_deref())
    }

    pub fn value_classes(&self) -> String {
        let look = &self.look;
        let color = match (look.variant, look.color) {
            (Some(Variant::Gradient), _) => look.tone_or(Color::Primary).gradient_text,
            (_, Some(color)) => color.tone().text,
            _ => "text-stone-950 dark:text-white",
        };
        crate::tw(&cx(&["font-semibold tracking-tight tabular-nums", look.pick(STAT_VALUE), color]), self.value_class.as_deref())
    }

    pub fn label_classes(&self) -> String {
        crate::tw("text-sm leading-6 text-stone-600 @3xl:text-base dark:text-stone-400", self.label_class.as_deref())
    }
}

#[macro_export]
macro_rules! stats {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("stats", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let (__item, __value, __label) = ($p.item_classes(), $p.value_classes(), $p.label_classes());
        let __rows: ::std::vec::Vec<Node> = $p.items.take().unwrap_or_default().iter()
            .map(|(value, label)| div![class: __item.clone(), dt![class: __label.clone(), label.clone()], dd![class: __value.clone(), value.clone()]])
            .collect();
        let __count = __rows.len();
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            __head,
            dl![class: $p.list_classes(__count, __headed), __rows],
            ::std::mem::take(&mut $p.kids),
        ]
    }};
    ([$($m:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start __stat_set StatSet; metrics: [$($m),*] $(, $($t)*)?) };
    (metrics : $($t:tt)*) => { $crate::__go!(@start __stat_set StatSet; metrics: $($t)*) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start stats Stats; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start stats Stats; $($t)*) };
}

props! {
    Quotes ["grid", "left"] {
        eyebrow: String,
        title: String,
        text: String,
        items: crate::Rows,
        cols: crate::Num,
        head_class: String,
        eyebrow_class: String,
        title_class: String,
        text_class: String,
        list_class: String,
    }
}

headed!(Quotes, |look| !look.has("left"), |_| false);

impl<N> Quotes<N> {
    pub fn class(&self) -> String {
        self.look.finish("@container w-full min-w-0")
    }

    pub fn list_classes(&self, headed: bool) -> String {
        let three = self.cols.map(|cols| cols.get().round() as usize).unwrap_or(3) >= 3;
        let layout = match (self.look.has("grid"), three) {
            (true, true) => "grid gap-6 @2xl:grid-cols-2 @4xl:grid-cols-3",
            (true, false) => "grid gap-6 @2xl:grid-cols-2",
            (false, true) => "columns-1 gap-6 @2xl:columns-2 @4xl:columns-3 [&>*]:mb-6 [&>*]:break-inside-avoid",
            (false, false) => "columns-1 gap-6 @2xl:columns-2 [&>*]:mb-6 [&>*]:break-inside-avoid",
        };
        crate::tw(&cx(&["min-w-0", layout, if headed { AFTER_HEAD } else { "" }]), self.list_class.as_deref())
    }
}

#[macro_export]
macro_rules! quotes {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("quotes", &__uid);
        let __tid = ::std::format!("{__id}-title");
        let __labelled = $p.title.is_some().then(|| __tid.clone());
        let __head = $crate::__shead!($p.heads(), $p.eyebrow.take(), $p.title.take(), $p.text.take(), __tid, false);
        let __headed = __head.is_some();
        let mut __cards: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for __row in $p.items.take().unwrap_or_default().iter() {
            let mut __tp: $crate::kit::Testimonial<Node> = ::core::default::Default::default();
            __tp.look.color = $p.look.color;
            __tp.text = __row.first().cloned();
            __tp.name = __row.get(1).cloned().filter(|name| !name.is_empty());
            __tp.role = __row.get(2).cloned().filter(|role| !role.is_empty());
            __tp.src = __row.get(3).cloned().filter(|src| !src.is_empty());
            __cards.push($crate::testimonial!(@view __tp [] [] []));
        }
        __cards.extend(::std::mem::take(&mut $p.kids));
        section![class: $p.class(), id: __id, aria-labelledby: __labelled, $($a)*
            __head,
            div![class: $p.list_classes(__headed), __cards],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start quotes Quotes; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start quotes Quotes; $($t)*) };
}
