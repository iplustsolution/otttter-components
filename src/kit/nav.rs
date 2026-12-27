use crate::kit::{cx, FOCUS_RING, MUTED};
use crate::{Color, Look, Num, Nums, Radius, Strs, Variant, Visual};

props! {
    Skiplink [] {
        text: String,
        to: String,
    }
}

impl<N> Skiplink<N> {
    pub fn class(&self) -> String {
        self.look.finish("fixed left-4 top-4 z-[100] -translate-y-24 rounded-lg bg-stone-950 px-4 py-2 text-sm font-semibold text-white opacity-0 shadow-lg transition focus:translate-y-0 focus:opacity-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 motion-reduce:transition-none dark:bg-white dark:text-stone-950")
    }

    pub fn target(&self) -> String {
        self.to.as_deref().map_or("main", |to| to.trim_start_matches('#')).to_string()
    }
}

#[macro_export]
macro_rules! skiplink {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        a![class: $p.class(), id: $p.look.id.take(), href: ::std::format!("#{}", $p.target()), $($a)* $p.text.take().unwrap_or_else(|| "Skip to content".into())]
    };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start skiplink Skiplink; text: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start skiplink Skiplink; $($t)*) };
}

macro_rules! accent {
    ($h:literal) => {
        concat!(
            "[--o-a:var(--color-", $h, "-500)] [--o-a-ink:var(--color-", $h, "-700)] dark:[--o-a-ink:var(--color-", $h, "-400)] ",
            "[--o-a-soft:color-mix(in_oklab,var(--color-", $h, "-500)_13%,transparent)] dark:[--o-a-soft:color-mix(in_oklab,var(--color-", $h, "-400)_17%,transparent)]"
        )
    };
}

const INK_ACCENT: &str = "[--o-a:var(--color-stone-900)] dark:[--o-a:var(--color-white)] [--o-a-ink:var(--color-stone-950)] dark:[--o-a-ink:var(--color-white)] [--o-a-soft:color-mix(in_oklab,var(--color-stone-900)_7%,transparent)] dark:[--o-a-soft:color-mix(in_oklab,var(--color-white)_10%,transparent)]";

pub fn accent(color: Option<Color>) -> &'static str {
    match color.unwrap_or_default() {
        Color::Default => INK_ACCENT,
        Color::Primary | Color::Orange => accent!("orange"),
        Color::Secondary | Color::Violet => accent!("violet"),
        Color::Success | Color::Emerald => accent!("emerald"),
        Color::Warning | Color::Amber => accent!("amber"),
        Color::Danger | Color::Red => accent!("red"),
        Color::Info | Color::Sky => accent!("sky"),
        Color::Slate => accent!("slate"),
        Color::Gray => accent!("gray"),
        Color::Zinc => accent!("zinc"),
        Color::Neutral => accent!("neutral"),
        Color::Stone => accent!("stone"),
        Color::Yellow => accent!("yellow"),
        Color::Lime => accent!("lime"),
        Color::Green => accent!("green"),
        Color::Teal => accent!("teal"),
        Color::Cyan => accent!("cyan"),
        Color::Blue => accent!("blue"),
        Color::Indigo => accent!("indigo"),
        Color::Purple => accent!("purple"),
        Color::Fuchsia => accent!("fuchsia"),
        Color::Pink => accent!("pink"),
        Color::Rose => accent!("rose"),
    }
}

pub fn accent_bank() -> String {
    let mut out: Vec<&str> = Color::ALL.iter().map(|color| accent(Some(*color))).collect();
    out.push(INK_ACCENT);
    out.join(" ")
}

fn own_accent(look: &Look) -> &'static str {
    if look.color.is_some() {
        accent(look.color)
    } else {
        ""
    }
}

const ACCENT_FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]";

pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

fn whole(value: Option<crate::Num>) -> Option<usize> {
    value.map(|number| number.get().max(0.0).round() as usize)
}

pub const PANEL_RULES: &str = "[&:has(>:first-child>label:nth-child(1)>input:checked)>:last-child>:nth-child(1)]:block [&:has(>:first-child>label:nth-child(2)>input:checked)>:last-child>:nth-child(2)]:block [&:has(>:first-child>label:nth-child(3)>input:checked)>:last-child>:nth-child(3)]:block [&:has(>:first-child>label:nth-child(4)>input:checked)>:last-child>:nth-child(4)]:block [&:has(>:first-child>label:nth-child(5)>input:checked)>:last-child>:nth-child(5)]:block [&:has(>:first-child>label:nth-child(6)>input:checked)>:last-child>:nth-child(6)]:block [&:has(>:first-child>label:nth-child(7)>input:checked)>:last-child>:nth-child(7)]:block [&:has(>:first-child>label:nth-child(8)>input:checked)>:last-child>:nth-child(8)]:block [&:has(>:first-child>label:nth-child(9)>input:checked)>:last-child>:nth-child(9)]:block [&:has(>:first-child>label:nth-child(10)>input:checked)>:last-child>:nth-child(10)]:block [&:has(>:first-child>label:nth-child(11)>input:checked)>:last-child>:nth-child(11)]:block [&:has(>:first-child>label:nth-child(12)>input:checked)>:last-child>:nth-child(12)]:block";
const TAB_BASE: &str = "group/tab relative inline-flex shrink-0 cursor-pointer select-none snap-start items-center justify-center gap-2 whitespace-nowrap font-medium text-stone-600 transition duration-200 hover:text-stone-950 dark:text-stone-400 dark:hover:text-white has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-current has-[:disabled]:pointer-events-none has-[:disabled]:opacity-40 [&_svg]:size-[1.1em]";
const TAB_SIZES: [&str; 5] = ["min-h-8 px-2.5 py-1 text-xs", "min-h-8 px-3 py-1.5 text-sm", "min-h-9 px-3.5 py-2 text-sm", "min-h-11 px-4 py-2.5 text-base", "min-h-12 px-5 py-3 text-lg"];
const TAB_LIST: &str = "flex min-w-0 max-w-full snap-x gap-1 overflow-x-auto overscroll-x-contain [scrollbar-width:none] [&::-webkit-scrollbar]:hidden";
const PILL_INK: &str = "has-[:checked]:bg-stone-900/[0.07] has-[:checked]:text-stone-950 dark:has-[:checked]:bg-white/10 dark:has-[:checked]:text-white";

#[derive(Clone, Copy, PartialEq, Eq)]
enum TabStyle {
    Line,
    Pills,
    Boxed,
    Outlined,
}

props! {
    Tabs ["line", "pills", "boxed", "vertical", "full"] {
        labels: Strs,
        value: Num,
        label: String,
        list_class: String,
        tab_class: String,
        panel_class: String,
    }
}

impl<N> Tabs<N> {
    fn style(&self) -> TabStyle {
        let look = &self.look;
        if look.has("pills") || look.variant == Some(Variant::Soft) {
            TabStyle::Pills
        } else if look.has("boxed") || look.variant == Some(Variant::Solid) {
            TabStyle::Boxed
        } else if look.variant == Some(Variant::Outline) || look.variant == Some(Variant::Dashed) {
            TabStyle::Outlined
        } else {
            TabStyle::Line
        }
    }

    fn vertical(&self) -> bool {
        self.look.has("vertical")
    }

    pub fn start(&self) -> usize {
        whole(self.value).unwrap_or(0)
    }

    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["flex w-full min-w-0 flex-col gap-4", if self.vertical() { "md:flex-row md:items-start md:gap-8" } else { "" }, PANEL_RULES]))
    }

    pub fn list_classes(&self) -> String {
        let vertical = self.vertical();
        let track = match self.style() {
            TabStyle::Line => {
                if vertical {
                    "border-b border-stone-900/10 dark:border-white/10 md:border-b-0 md:border-l"
                } else {
                    "border-b border-stone-900/10 dark:border-white/10"
                }
            }
            TabStyle::Pills => "",
            TabStyle::Boxed => "rounded-xl bg-stone-900/[0.05] p-1 dark:bg-white/[0.06]",
            TabStyle::Outlined => "rounded-xl border border-stone-900/10 bg-white p-1 shadow-xs dark:border-white/10 dark:bg-white/[0.03]",
        };
        crate::tw(
            &cx(&[
                TAB_LIST,
                if self.look.has("full") { "w-full" } else { "w-fit" },
                if vertical { "md:w-56 md:shrink-0 md:flex-col md:overflow-visible" } else { "" },
                track,
            ]),
            self.list_class.as_deref(),
        )
    }

    pub fn tab_classes(&self) -> String {
        let tone = self.look.tone();
        let colored = self.look.color.is_some_and(|color| color != Color::Default);
        let paint = match self.style() {
            TabStyle::Line => cx(&["rounded-lg hover:bg-stone-900/[0.04] dark:hover:bg-white/[0.05]", tone.checked_text]),
            TabStyle::Pills => cx(&["rounded-full hover:bg-stone-900/[0.04] dark:hover:bg-white/[0.05]", if colored { tone.checked_soft } else { PILL_INK }]),
            TabStyle::Boxed | TabStyle::Outlined => cx(&["rounded-lg", if colored { tone.checked_solid } else { tone.checked_soft }]),
        };
        crate::tw(
            &cx(&[TAB_BASE, self.look.pick(TAB_SIZES), &paint, if self.look.has("full") { "flex-1" } else { "" }, if self.vertical() { "md:justify-start" } else { "" }]),
            self.tab_class.as_deref(),
        )
    }

    pub fn bar_class(&self) -> Option<String> {
        (self.style() == TabStyle::Line).then(|| {
            let fill = if self.look.color.is_some_and(|color| color != Color::Default) { self.look.tone().fill } else { "bg-stone-900 dark:bg-white" };
            let place = if self.vertical() {
                "inset-x-2 bottom-0 h-0.5 scale-x-0 group-has-[:checked]/tab:scale-x-100 md:inset-x-auto md:inset-y-1.5 md:bottom-auto md:left-0 md:h-auto md:w-0.5 md:scale-x-100 md:scale-y-0 md:group-has-[:checked]/tab:scale-y-100"
            } else {
                "inset-x-2 bottom-0 h-0.5 scale-x-0 group-has-[:checked]/tab:scale-x-100"
            };
            cx(&["pointer-events-none absolute rounded-full transition-transform duration-300 ease-out", place, fill])
        })
    }

    pub fn panel_classes(&self) -> String {
        crate::tw("hidden min-w-0 rounded-lg leading-7 text-stone-700 focus-visible:outline-2 focus-visible:outline-offset-4 dark:text-stone-300", self.panel_class.as_deref())
    }
}

#[macro_export]
macro_rules! tabs {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __name = $p.look.id_with("tabs", &__uid);
        let __open: usize = $crate::__tabs!(@open $p [$($b)*]);
        let __labels = $p.labels.take().unwrap_or_default();
        let __tab = $p.tab_classes();
        let __bar = $p.bar_class();
        let __count = __labels.len().max($p.kids.len());
        let __tabs: ::std::vec::Vec<Node> = (0..__count)
            .map(|__i| {
                label![
                    class: __tab.clone(), id: ::std::format!("{}-tab-{}", __name, __i),
                    $crate::__tabs!(@radio __name __i __open [$($b)*]),
                    span![__labels.get(__i).map(::std::string::ToString::to_string).unwrap_or_else(|| ::std::format!("Tab {}", __i + 1))],
                    __bar.clone().map(|__bar| span![class: __bar, aria-hidden: "true"]),
                ]
            })
            .collect();
        let __panel = $p.panel_classes();
        let mut __kids = ::std::mem::take(&mut $p.kids).into_iter();
        let __panels: ::std::vec::Vec<Node> = (0..__count)
            .map(|__i| {
                div![
                    class: __panel.clone(), role: "group", "tabindex": "0",
                    id: ::std::format!("{}-panel-{}", __name, __i), aria-labelledby: ::std::format!("{}-tab-{}", __name, __i),
                    __kids.next(),
                ]
            })
            .collect();
        div![
            class: $p.root_class(), id: __name.clone(), $($a)*
            div![
                class: $p.list_classes(), role: "radiogroup", aria-label: $p.label.take().unwrap_or_else(|| "Tabs".into()),
                aria-orientation: if $p.look.has("vertical") { "vertical" } else { "horizontal" },
                __tabs,
            ],
            div![class: "min-w-0 flex-1", __panels],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start tabs Tabs; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tabs {
    (@open $p:ident [$b:expr]) => { $b.get() };
    (@open $p:ident []) => { $p.start() };
    (@radio $name:ident $i:ident $open:ident [$b:expr]) => {{
        let __bound = $b;
        input![class: "peer sr-only", "type": "radio", name: $name.clone(), "value": $i.to_string(), checked: $i == $open, aria-controls: ::std::format!("{}-panel-{}", $name, $i), onchange: move |_| __bound.set($i)]
    }};
    (@radio $name:ident $i:ident $open:ident []) => {
        input![class: "peer sr-only", "type": "radio", name: $name.clone(), "value": $i.to_string(), checked: $i == $open, aria-controls: ::std::format!("{}-panel-{}", $name, $i)]
    };
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pairs(pub Vec<(String, String)>);

impl Pairs {
    pub fn iter(&self) -> std::slice::Iter<'_, (String, String)> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for Pairs {
    fn from(items: [(A, B); N]) -> Pairs {
        Pairs(items.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }
}

impl<S: ToString, const N: usize> From<[[S; 2]; N]> for Pairs {
    fn from(items: [[S; 2]; N]) -> Pairs {
        Pairs(items.iter().map(|[a, b]| (a.to_string(), b.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for Pairs {
    fn from(items: Vec<(A, B)>) -> Pairs {
        Pairs(items.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }
}

impl<S: ToString> From<Vec<[S; 2]>> for Pairs {
    fn from(items: Vec<[S; 2]>) -> Pairs {
        Pairs(items.iter().map(|[a, b]| (a.to_string(), b.to_string())).collect())
    }
}

impl From<crate::Rows> for Pairs {
    fn from(rows: crate::Rows) -> Pairs {
        Pairs(rows.0.into_iter().map(|row| (row.first().cloned().unwrap_or_default(), row.get(1).cloned().unwrap_or_default())).collect())
    }
}

pub struct FoldParts {
    pub details: String,
    pub summary: String,
    pub title: String,
    pub note: String,
    pub icon: String,
    pub mark: String,
    pub body: String,
}

const FOLD: &str = "group/fold min-w-0 [interpolate-size:allow-keywords] [&::details-content]:h-0 [&::details-content]:overflow-clip [&::details-content]:transition-all [&::details-content]:duration-300 [&::details-content]:ease-out [&::details-content]:[transition-behavior:allow-discrete] open:[&::details-content]:h-auto";
const SUMMARY: &str = "flex w-full cursor-pointer list-none items-center gap-3 rounded-lg text-left outline-none transition select-none [&::-webkit-details-marker]:hidden focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[color:var(--o-a,currentColor)]";
const MARK: &str = "ml-auto inline-flex size-7 shrink-0 items-center justify-center rounded-full text-stone-400 transition duration-300 ease-out group-hover/fold:bg-stone-900/[0.05] group-hover/fold:text-stone-700 group-open/fold:rotate-180 group-open/fold:text-[color:var(--o-a-ink,currentColor)] dark:text-stone-500 dark:group-hover/fold:bg-white/10 dark:group-hover/fold:text-stone-200 [&_svg]:size-4";

pub fn fold_parts(look: &Look, summary_class: Option<&str>, body_class: Option<&str>, disabled: bool) -> FoldParts {
    let (pad, text, body) = look.pick([
        ("min-h-10 py-2.5", "text-sm", "pb-3 text-sm leading-6"),
        ("min-h-11 py-3", "text-sm", "pb-3.5 text-sm leading-6"),
        ("min-h-12 py-4", "text-[0.9375rem] sm:text-base", "pb-4 text-sm leading-7 sm:text-[0.9375rem]"),
        ("min-h-14 py-5", "text-lg", "pb-5 text-base leading-7"),
        ("min-h-16 py-6", "text-xl", "pb-6 text-lg leading-8"),
    ]);
    FoldParts {
        details: look.finish(&cx(&[FOLD, own_accent(look)])),
        summary: crate::tw(&cx(&[SUMMARY, pad, if disabled { "pointer-events-none opacity-50" } else { "" }]), summary_class),
        title: cx(&["min-w-0 font-semibold tracking-[-0.01em] text-stone-900 transition group-hover/fold:text-stone-950 dark:text-stone-100 dark:group-hover/fold:text-white", text]),
        note: cx(&["mt-0.5 block text-sm font-normal", MUTED]),
        icon: "inline-flex shrink-0 text-[color:var(--o-a-ink,currentColor)] [&_svg]:size-5".into(),
        mark: MARK.into(),
        body: crate::tw(&cx(&["min-w-0 pr-2 text-stone-600 sm:pr-10 dark:text-stone-300", body]), body_class),
    }
}

props! {
    Fold ["open", "disabled"] {
        title: String,
        note: String,
        icon: Visual,
        text: String,
        group: String,
        summary_class: String,
        body_class: String,
    }
}

#[macro_export]
macro_rules! fold {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$o:expr]) => {{
        let __shown = $o;
        $crate::__fold!(@view $p [$($a)*] [onclick: move |_| __shown.flip(),] __shown.get())
    }};
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] []) => {{
        let __start = $p.look.has("open");
        $crate::__fold!(@view $p [$($a)*] [] __start)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start fold Fold; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start fold Fold; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __fold {
    (@view $p:ident [$($a:tt)*] [$($s:tt)*] $open:expr) => {{
        let __off = $p.look.has("disabled");
        let __parts = $crate::kit::nav::fold_parts(&$p.look, $p.summary_class.as_deref(), $p.body_class.as_deref(), __off);
        let __body: Node = match $p.text.take() {
            ::core::option::Option::Some(text) => p![text],
            ::core::option::Option::None => Node::from(::std::mem::take(&mut $p.kids)),
        };
        let __title: Node = Node::from($p.title.take().unwrap_or_default());
        $crate::__fold!(@node __parts, __title, $p.note.take(), $crate::__icon!($p.icon.take(), __parts.icon.clone()), __body, $open && !__off, $p.group.take(), __off, $p.look.id.take(), [$($a)*] [$($s)*])
    }};
    (@node $parts:ident, $title:expr, $note:expr, $icon:expr, $body:expr, $open:expr, $name:expr, $off:expr, $id:expr, [$($a:tt)*] [$($s:tt)*]) => {
        details![
            class: $parts.details.clone(), name: $name, open: $open, id: $id, $($a)*
            summary![
                class: $parts.summary.clone(), aria-disabled: if $off { ::core::option::Option::Some("true") } else { ::core::option::Option::None },
                "tabindex": if $off { ::core::option::Option::Some("-1") } else { ::core::option::Option::None }, $($s)*
                $icon,
                span![class: "min-w-0 flex-1",
                    span![class: $parts.title.clone(), $title],
                    ::core::option::Option::map($note, |__note: ::std::string::String| span![class: $parts.note.clone(), __note]),
                ],
                span![class: $parts.mark.clone(), aria-hidden: "true", markup($crate::icons::chevron_down().to_string())],
            ],
            div![class: $parts.body.clone(), $body],
        ]
    };
}

props! {
    Accordion ["separate", "flush", "single"] {
        items: Pairs,
        value: Num,
        item_class: String,
    }
}

impl<N> Accordion<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let frame = if look.has("separate") {
            match look.variant_or(Variant::Outline) {
                Variant::Soft | Variant::Solid => "grid gap-2 [&>details]:rounded-2xl [&>details]:bg-stone-900/[0.04] [&>details]:px-4 [&>details]:transition [&>details]:open:bg-stone-900/[0.06] sm:[&>details]:px-5 dark:[&>details]:bg-white/[0.05] dark:[&>details]:open:bg-white/[0.08]",
                _ => "grid gap-3 [&>details]:rounded-2xl [&>details]:border [&>details]:border-stone-900/10 [&>details]:bg-white [&>details]:px-4 [&>details]:shadow-xs [&>details]:transition [&>details]:open:shadow-lg [&>details]:open:shadow-stone-900/[0.06] sm:[&>details]:px-5 dark:[&>details]:border-white/10 dark:[&>details]:bg-white/[0.03] dark:[&>details]:open:shadow-black/30",
            }
        } else if look.has("flush") || look.variant == Some(Variant::Ghost) {
            "divide-y divide-stone-900/10 border-y border-stone-900/10 dark:divide-white/10 dark:border-white/10"
        } else if look.variant == Some(Variant::Shadow) {
            "divide-y divide-stone-900/10 rounded-2xl bg-white px-4 shadow-[0_20px_50px_-24px_rgba(0,0,0,0.35)] ring-1 ring-stone-900/5 sm:px-6 dark:divide-white/10 dark:bg-stone-900 dark:ring-white/10"
        } else {
            "divide-y divide-stone-900/10 rounded-2xl border border-stone-900/10 bg-white px-4 shadow-xs sm:px-6 dark:divide-white/10 dark:border-white/10 dark:bg-white/[0.02]"
        };
        look.finish(&cx(&["w-full min-w-0", frame, accent(look.color)]))
    }

    pub fn group(&self, uid: &str) -> Option<String> {
        self.look.has("single").then(|| format!("{}-fold", self.look.id_with("accordion", uid)))
    }

    pub fn parts(&self) -> FoldParts {
        let look = Look { size: self.look.size, class: self.item_class.clone(), ..Look::default() };
        fold_parts(&look, None, None, false)
    }
}

#[macro_export]
macro_rules! accordion {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __group = $p.group(&__uid);
        let __parts = $p.parts();
        let __first = $p.value.map(|__n| __n.get().max(0.0).round() as usize);
        let __made: ::std::vec::Vec<Node> = $p.items.take().unwrap_or_default().0.into_iter().enumerate()
            .map(|(__i, (__q, __answer))| {
                $crate::__fold!(@node __parts, __q, ::core::option::Option::<::std::string::String>::None, ::core::option::Option::<Node>::None, p![__answer],
                    __first == ::core::option::Option::Some(__i), __group.clone(), false, ::core::option::Option::<::std::string::String>::None, [] [])
            })
            .collect();
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids), __made]
    }};
    ($($t:tt)*) => { $crate::__go!(@start accordion Accordion; $($t)*) };
}

props! {
    Crumbs ["chevron", "slash", "dot", "home", "boxed"] {
        items: Strs,
        hrefs: Strs,
        label: String,
        link_class: String,
        current_class: String,
    }
}

impl<N> Crumbs<N> {
    pub fn class(&self) -> String {
        self.look.finish(&cx(&["min-w-0 max-w-full", if self.look.has("boxed") { "inline-flex rounded-xl border border-stone-900/10 bg-stone-900/[0.03] px-3.5 py-2 dark:border-white/10 dark:bg-white/[0.04]" } else { "" }]))
    }
    pub fn list_class(&self) -> String {
        cx(&["flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1 text-stone-500 dark:text-stone-400", self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"])])
    }
    pub fn link_classes(&self) -> String {
        let tone = self.look.tone();
        crate::tw(&cx(&["inline-flex min-w-0 items-center gap-1.5 rounded-md transition hover:text-stone-950 dark:hover:text-white [&_svg]:size-[1.1em] [&_svg]:shrink-0", FOCUS_RING, tone.focus]), self.link_class.as_deref())
    }
    pub fn current_classes(&self) -> String {
        let ink = if self.look.color.is_some_and(|color| color != Color::Default) { self.look.tone().ink } else { "text-stone-950 dark:text-white" };
        crate::tw(&cx(&["inline-flex min-w-0 items-center gap-1.5 font-semibold", ink]), self.current_class.as_deref())
    }
    pub fn separator(&self) -> u8 {
        if self.look.has("slash") {
            1
        } else if self.look.has("dot") {
            2
        } else {
            0
        }
    }
}

#[macro_export]
macro_rules! crumbs {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __items = $p.items.take().unwrap_or_default();
        let __hrefs = $p.hrefs.take().unwrap_or_default();
        let __count = __items.len();
        let __link = $p.link_classes();
        let __now = $p.current_classes();
        let __kind = $p.separator();
        let __home = $p.look.has("home");
        let __mark = || -> Node {
            span![class: "inline-flex select-none items-center text-stone-300 dark:text-stone-600 [&_svg]:size-[1em]",
                match __kind {
                    1 => Node::from("/"),
                    2 => Node::from("•"),
                    _ => markup($crate::icons::chevron_right().to_string()),
                },
            ]
        };
        let __sep = |__hide: bool| -> Node {
            li![class: if __hide { "inline-flex items-center max-sm:hidden" } else { "inline-flex items-center" }, aria-hidden: "true", __mark()]
        };
        let mut __parts: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for (__i, __text) in __items.iter().enumerate() {
            let __last = __i + 1 == __count;
            let __middle = __i > 0 && !__last && __count > 3;
            let __inner: Node = if __home && __i == 0 {
                Node::from(::std::vec![markup($crate::icons::house().to_string()), span![class: "sr-only", __text.clone()]])
            } else {
                span![class: "truncate", __text.clone()]
            };
            let __item: Node = if __last {
                span![class: __now.clone(), aria-current: "page", __inner]
            } else {
                a![class: __link.clone(), href: __hrefs.get(__i).unwrap_or("#").to_string(), __inner]
            };
            __parts.push(li![
                class: if __middle { "inline-flex min-w-0 items-center max-sm:hidden" } else if __last { "inline-flex min-w-0 max-w-full items-center" } else { "inline-flex min-w-0 max-w-[40vw] items-center sm:max-w-none" },
                __item,
            ]);
            if __i == 0 && __count > 3 {
                __parts.push(li![class: "inline-flex items-center gap-1.5 sm:hidden", aria-hidden: "true", __mark(), span![class: "tracking-widest text-stone-400", "…"]]);
            }
            if !__last {
                __parts.push(__sep(__middle));
            }
        }
        nav![
            aria-label: $p.label.take().unwrap_or_else(|| "Breadcrumb".into()), class: $p.class(), id: $p.look.id.take(), $($a)*
            ol![class: $p.list_class(), __parts],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start crumbs Crumbs; $($t)*) };
}

pub fn page_range(current: usize, total: usize, siblings: usize) -> Vec<Option<usize>> {
    if total == 0 {
        return Vec::new();
    }
    let current = current.clamp(1, total);
    if total <= siblings * 2 + 5 {
        return (1..=total).map(Some).collect();
    }
    let left = current.saturating_sub(siblings).max(1);
    let right = (current + siblings).min(total);
    let shown = siblings * 2 + 3;
    match (left > 3, right + 2 < total) {
        (false, true) => (1..=shown).map(Some).chain([None, Some(total)]).collect(),
        (true, false) => [Some(1), None].into_iter().chain((total + 1 - shown..=total).map(Some)).collect(),
        _ => [Some(1), None].into_iter().chain((left..=right).map(Some)).chain([None, Some(total)]).collect(),
    }
}

pub fn page_href(pattern: &str, page: usize) -> String {
    if pattern.contains("{}") {
        pattern.replace("{}", &page.to_string())
    } else {
        format!("{pattern}{page}")
    }
}

props! {
    Pager ["simple", "edges", "spaced"] {
        page: Num,
        pages: Num,
        href: String,
        siblings: Num,
        label: String,
        item_class: String,
    }
}

impl<N> Pager<N> {
    pub fn total(&self) -> usize {
        whole(self.pages).unwrap_or(1).max(1)
    }
    pub fn start(&self) -> usize {
        whole(self.page).unwrap_or(1)
    }
    pub fn pattern(&mut self) -> String {
        self.href.take().unwrap_or_else(|| "?page=".into())
    }
    pub fn range(&self, current: usize) -> Vec<Option<usize>> {
        page_range(current, self.total(), whole(self.siblings).unwrap_or(1))
    }
    pub fn item_classes(&self) -> String {
        let look = &self.look;
        let tone = look.tone();
        let size = look.pick(["h-8 min-w-8 px-2 text-xs [&_svg]:size-3.5", "h-8 min-w-8 px-2 text-sm [&_svg]:size-4", "h-9 min-w-9 px-2.5 text-sm [&_svg]:size-4", "h-11 min-w-11 px-3 text-base [&_svg]:size-5", "h-12 min-w-12 px-3.5 text-lg [&_svg]:size-5"]);
        let (rest, on) = match look.variant_or(Variant::Solid) {
            Variant::Outline | Variant::Dashed => (
                "border border-stone-900/10 bg-white hover:bg-stone-900/[0.04] dark:border-white/10 dark:bg-white/[0.03] dark:hover:bg-white/10",
                cx(&[tone.on_solid, "data-[on=true]:border-transparent"]),
            ),
            Variant::Soft => ("hover:bg-stone-900/[0.05] dark:hover:bg-white/10", tone.on_soft.to_string()),
            Variant::Ghost | Variant::Link => ("hover:bg-stone-900/[0.05] dark:hover:bg-white/10", cx(&[tone.on_text, "data-[on=true]:font-bold"])),
            Variant::Glass => ("border border-white/40 bg-white/40 backdrop-blur hover:bg-white/60 dark:border-white/10 dark:bg-white/10", tone.on_solid.to_string()),
            Variant::Glow | Variant::Gradient | Variant::Shadow => (
                "bg-stone-900/[0.05] hover:bg-stone-900/10 dark:bg-white/[0.06] dark:hover:bg-white/10",
                cx(&[tone.on_solid, "data-[on=true]:shadow-lg", tone.shadow]),
            ),
            Variant::Solid | Variant::Raised => ("bg-stone-900/[0.04] hover:bg-stone-900/[0.09] dark:bg-white/[0.06] dark:hover:bg-white/10", tone.on_solid.to_string()),
        };
        crate::tw(
            &cx(&[
                "inline-flex shrink-0 cursor-pointer select-none items-center justify-center gap-1 font-medium tabular-nums text-stone-700 transition duration-150 active:scale-95 disabled:pointer-events-none disabled:opacity-40 aria-disabled:pointer-events-none aria-disabled:opacity-40 data-[on=true]:font-semibold dark:text-stone-300",
                size,
                look.radius_or(Radius::Md).class(),
                rest,
                &on,
                FOCUS_RING,
                tone.focus,
            ]),
            self.item_class.as_deref(),
        )
    }
    pub fn gap_class(&self) -> &'static str {
        self.look.pick([
            "inline-flex h-8 min-w-6 items-end justify-center pb-1.5 tracking-widest text-stone-500 dark:text-stone-400",
            "inline-flex h-8 min-w-6 items-end justify-center pb-1.5 tracking-widest text-stone-500 dark:text-stone-400",
            "inline-flex h-9 min-w-7 items-end justify-center pb-2 tracking-widest text-stone-500 dark:text-stone-400",
            "inline-flex h-11 min-w-8 items-end justify-center pb-2.5 tracking-widest text-stone-500 dark:text-stone-400",
            "inline-flex h-12 min-w-9 items-end justify-center pb-3 tracking-widest text-stone-500 dark:text-stone-400",
        ])
    }
    pub fn row_class(&self) -> &'static str {
        if self.look.has("spaced") {
            "flex items-center gap-2"
        } else {
            "flex items-center gap-1"
        }
    }
}

#[macro_export]
macro_rules! pager {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __total = $p.total();
        let __current: usize = $crate::__pager!(@current $p [$($b)*]).clamp(1, __total);
        let __pattern = $p.pattern();
        let __item = $p.item_classes();
        let __simple = $p.look.has("simple");
        let __edges = $p.look.has("edges");
        let __gap = $p.gap_class();
        let __numbers: ::std::vec::Vec<Node> = if __simple {
            ::std::vec::Vec::new()
        } else {
            $p.range(__current).into_iter().map(|__entry| match __entry {
                ::core::option::Option::Some(__n) => $crate::__pager!(@item [$($b)*] __pattern __item __n, Node::from(__n.to_string()), ::std::format!("Page {}", __n), __n == __current, false),
                ::core::option::Option::None => span![class: __gap, aria-hidden: "true", "…"],
            }).collect()
        };
        let __where = span![
            class: if __simple { "px-2 text-sm tabular-nums text-stone-500 dark:text-stone-400" } else { "px-2 text-sm tabular-nums text-stone-500 sm:hidden dark:text-stone-400" },
            aria-live: "polite",
            span![class: "font-semibold text-stone-950 dark:text-white", __current.to_string()], ::std::format!(" of {}", __total),
        ];
        let __prev_text = __simple.then(|| span![class: "hidden pr-1 sm:inline", "Previous"]);
        let __next_text = __simple.then(|| span![class: "hidden pl-1 sm:inline", "Next"]);
        nav![
            aria-label: $p.label.take().unwrap_or_else(|| "Pagination".into()), class: $p.look.finish("max-w-full"), id: $p.look.id.take(), $($a)*
            div![class: $p.row_class(),
                __edges.then(|| $crate::__pager!(@item [$($b)*] __pattern __item 1, markup($crate::icons::chevrons_left().to_string()), "First page".to_string(), false, __current == 1)),
                $crate::__pager!(@item [$($b)*] __pattern __item __current.saturating_sub(1).max(1), Node::from(::std::vec![markup($crate::icons::chevron_left().to_string()), Node::from(__prev_text)]), "Previous page".to_string(), false, __current == 1),
                (!__simple).then(|| div![class: "hidden items-center gap-1 sm:flex", __numbers]),
                __where,
                $crate::__pager!(@item [$($b)*] __pattern __item (__current + 1).min(__total), Node::from(::std::vec![Node::from(__next_text), markup($crate::icons::chevron_right().to_string())]), "Next page".to_string(), false, __current == __total),
                __edges.then(|| $crate::__pager!(@item [$($b)*] __pattern __item __total, markup($crate::icons::chevrons_right().to_string()), "Last page".to_string(), false, __current == __total)),
            ],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start pager Pager; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pager {
    (@current $p:ident [$b:expr]) => { $b.get() };
    (@current $p:ident []) => { $p.start() };
    (@item [$b:expr] $pattern:ident $class:ident $target:expr, $content:expr, $label:expr, $on:expr, $stopped:expr) => {{
        let __bound = $b;
        let __to: usize = $target;
        let __on: bool = $on;
        button![
            class: $class.clone(), "type": "button", aria-label: $label, aria-current: if __on { ::core::option::Option::Some("page") } else { ::core::option::Option::None },
            disabled: $stopped, data-on: __on.to_string(), onclick: move |_| __bound.set(__to),
            $content,
        ]
    }};
    (@item [] $pattern:ident $class:ident $target:expr, $content:expr, $label:expr, $on:expr, $stopped:expr) => {{
        let __on: bool = $on;
        let __stopped: bool = $stopped;
        a![
            class: $class.clone(), href: if __stopped { ::core::option::Option::None } else { ::core::option::Option::Some($crate::kit::nav::page_href(&$pattern, $target)) },
            aria-label: $label, aria-current: if __on { ::core::option::Option::Some("page") } else { ::core::option::Option::None },
            aria-disabled: if __stopped { ::core::option::Option::Some("true") } else { ::core::option::Option::None }, data-on: __on.to_string(),
            $content,
        ]
    }};
}

props! {
    Steps ["vertical", "dots"] {
        items: Strs,
        notes: Strs,
        current: Num,
        label: String,
        mark_class: String,
        title_class: String,
    }
}

impl<N> Steps<N> {
    pub fn now(&self) -> usize {
        whole(self.current).unwrap_or(0)
    }
    pub fn vertical(&self) -> bool {
        self.look.has("vertical")
    }
    pub fn dots(&self) -> bool {
        self.look.has("dots")
    }
    pub fn class(&self) -> String {
        let vars = self.look.pick(["[--mark:1.5rem] [--dot:0.5rem]", "[--mark:1.75rem] [--dot:0.625rem]", "[--mark:2rem] [--dot:0.75rem]", "[--mark:2.5rem] [--dot:0.875rem]", "[--mark:3rem] [--dot:1rem]"]);
        self.look.finish(&cx(&["flex w-full min-w-0", vars, accent(self.look.color), if self.vertical() { "flex-col" } else { "items-start" }]))
    }
    pub fn item_class(&self) -> &'static str {
        if self.vertical() {
            "group/step relative flex min-w-0 gap-4"
        } else {
            "group/step relative flex min-w-0 flex-1 flex-col items-center text-center"
        }
    }
    pub fn mark_classes(&self) -> String {
        let tone = self.look.tone();
        let size = if self.dots() {
            "size-[var(--dot)]"
        } else {
            self.look.pick(["size-6 text-[0.7rem] [&_svg]:size-3", "size-7 text-xs [&_svg]:size-3.5", "size-8 text-sm [&_svg]:size-4", "size-10 text-base [&_svg]:size-5", "size-12 text-lg [&_svg]:size-6"])
        };
        crate::tw(
            &cx(&[
                "relative z-10 inline-flex shrink-0 items-center justify-center rounded-full border-2 border-stone-300 bg-white font-semibold tabular-nums text-stone-500 transition duration-300 dark:border-white/15 dark:bg-stone-900 dark:text-stone-400",
                size,
                tone.on_solid,
                tone.on_line,
                "data-[current=true]:ring-4 data-[current=true]:ring-[color:var(--o-a-soft)]",
            ]),
            self.mark_class.as_deref(),
        )
    }
    pub fn line_class(&self) -> String {
        let place = match (self.vertical(), self.dots()) {
            (true, true) => "left-[calc(var(--dot)/2-1px)] top-[calc(var(--dot)+0.375rem)] bottom-1 w-0.5",
            (true, false) => "left-[calc(var(--mark)/2-1px)] top-[calc(var(--mark)+0.25rem)] bottom-1 w-0.5",
            (false, true) => "left-[calc(50%+0.75rem)] right-[calc(-50%+0.75rem)] top-[calc(var(--dot)/2-1px)] h-0.5",
            (false, false) => "left-[calc(50%+var(--mark)/2+0.375rem)] right-[calc(-50%+var(--mark)/2+0.375rem)] top-[calc(var(--mark)/2-1px)] h-0.5",
        };
        cx(&["absolute rounded-full bg-stone-200 transition-colors duration-500 dark:bg-white/10", self.look.tone().on_solid, place])
    }
    pub fn words_class(&self) -> &'static str {
        match (self.vertical(), self.dots()) {
            (true, true) => "-mt-[0.3rem] min-w-0 pb-8 group-last/step:pb-0",
            (true, false) => "min-w-0 pb-8 pt-[calc(var(--mark)/2-0.7rem)] group-last/step:pb-0",
            _ => "mt-2.5 w-full min-w-0 px-1 sm:mt-3",
        }
    }
    pub fn title_classes(&self) -> String {
        let text = self.look.pick(["text-xs", "text-xs sm:text-sm", "text-xs sm:text-sm", "text-sm sm:text-base", "text-base sm:text-lg"]);
        crate::tw(&cx(&["break-words font-semibold text-stone-500 transition data-[on=true]:text-stone-950 dark:text-stone-400 dark:data-[on=true]:text-white", text]), self.title_class.as_deref())
    }
    pub fn note_class(&self) -> &'static str {
        if self.vertical() {
            "mt-0.5 text-sm leading-6 text-stone-500 dark:text-stone-400"
        } else {
            "mt-0.5 text-sm leading-6 text-stone-500 max-sm:hidden dark:text-stone-400"
        }
    }
}

#[macro_export]
macro_rules! steps {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __now: usize = $crate::__steps!(@now $p [$($b)*]);
        let __items = $p.items.take().unwrap_or_default();
        let __notes = $p.notes.take().unwrap_or_default();
        let __count = __items.len();
        let __dots = $p.dots();
        let __mark = $p.mark_classes();
        let __line = $p.line_class();
        let __words = $p.words_class();
        let __title = $p.title_classes();
        let __note = $p.note_class();
        let __item = $p.item_class();
        let __steps: ::std::vec::Vec<Node> = __items.iter().enumerate().map(|(__i, __name)| {
            let __done = __i < __now;
            let __here = __i == __now;
            let __inside: Node = if __dots {
                Node::from(::std::vec::Vec::<Node>::new())
            } else if __done {
                markup($crate::icons::check().to_string())
            } else {
                Node::from((__i + 1).to_string())
            };
            li![
                class: __item, aria-current: if __here { ::core::option::Option::Some("step") } else { ::core::option::Option::None },
                (__i + 1 < __count).then(|| span![class: __line.clone(), data-on: __done.to_string(), aria-hidden: "true"]),
                span![class: __mark.clone(), data-on: (__done || __here).to_string(), data-current: __here.to_string(), aria-hidden: "true", __inside],
                div![class: __words,
                    p![class: __title.clone(), data-on: (__done || __here).to_string(), __name.clone()],
                    __notes.get(__i).filter(|__n| !__n.is_empty()).map(|__n| p![class: __note, __n.to_string()]),
                    span![class: "sr-only", if __done { " (done)" } else if __here { " (current)" } else { " (upcoming)" }],
                ],
            ]
        }).collect();
        ol![class: $p.class(), aria-label: $p.label.take().unwrap_or_else(|| "Progress".into()), id: $p.look.id.take(), $($a)* __steps]
    }};
    ($($t:tt)*) => { $crate::__go!(@start steps Steps; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __steps {
    (@now $p:ident [$b:expr]) => { $b.get() };
    (@now $p:ident []) => { $p.now() };
}

const NAVLINK: &str = "group/navlink relative flex min-w-0 items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium text-stone-600 transition duration-150 hover:bg-stone-900/[0.05] hover:text-stone-950 aria-[current]:bg-[color:var(--o-a-soft,color-mix(in_oklab,currentColor_9%,transparent))] aria-[current]:font-semibold aria-[current]:text-[color:var(--o-a-ink,currentColor)] aria-disabled:pointer-events-none aria-disabled:opacity-50 dark:text-stone-400 dark:hover:bg-white/[0.06] dark:hover:text-white [&_svg]:size-[1.125rem] [&_svg]:shrink-0";
const NAVLINK_SIZES: [&str; 5] = ["px-2 py-1 text-xs [&_svg]:size-3.5", "px-2.5 py-1.5 text-sm [&_svg]:size-4", "", "px-3.5 py-2.5 text-base [&_svg]:size-5", "px-4 py-3 text-lg [&_svg]:size-6"];
pub const NAVLINK_BADGE: &str = "ml-auto inline-flex min-w-5 shrink-0 items-center justify-center rounded-full bg-stone-900/[0.07] px-1.5 py-0.5 text-[0.6875rem] font-semibold leading-none tabular-nums text-stone-600 group-aria-[current]/navlink:bg-[color:var(--o-a)] group-aria-[current]/navlink:text-white dark:bg-white/10 dark:text-stone-300 dark:group-aria-[current]/navlink:text-stone-950";

props! {
    Navlink ["active", "disabled", "external"] {
        label: String,
        href: String,
        icon: Visual,
        badge: String,
        target: String,
        current: bool,
        text_class: String,
        icon_class: String,
    }
}

impl<N> Navlink<N> {
    pub fn class(&self) -> String {
        self.look.finish(&cx(&[NAVLINK, self.look.pick(NAVLINK_SIZES), own_accent(&self.look), ACCENT_FOCUS]))
    }
    pub fn text_classes(&self) -> String {
        crate::tw("min-w-0 truncate", self.text_class.as_deref())
    }
    pub fn icon_classes(&self) -> String {
        crate::tw("inline-flex shrink-0 items-center justify-center opacity-80 transition group-hover/navlink:opacity-100 group-aria-[current]/navlink:opacity-100", self.icon_class.as_deref())
    }
    pub fn target_attr(&self) -> Option<String> {
        self.target.clone().or_else(|| self.look.has("external").then(|| "_blank".to_string()))
    }
}

#[macro_export]
macro_rules! navlink {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __off = $p.look.has("disabled");
        let __target = $p.target_attr();
        let __label: Node = match $p.label.take() {
            ::core::option::Option::Some(text) => Node::from(text),
            ::core::option::Option::None => Node::from(::std::mem::take(&mut $p.kids)),
        };
        a![
            class: $p.class(), href: if __off { ::core::option::Option::None } else { ::core::option::Option::Some($p.href.take().unwrap_or_else(|| "#".into())) },
            aria-current: if $p.look.has("active") || $p.current == ::core::option::Option::Some(true) { ::core::option::Option::Some("page") } else { ::core::option::Option::None },
            aria-disabled: if __off { ::core::option::Option::Some("true") } else { ::core::option::Option::None },
            "rel": __target.as_ref().map(|_| "noopener noreferrer"), "target": __target,
            id: $p.look.id.take(), data-navlink: "true", $($a)*
            ::core::option::Option::map($p.icon.take(), |__v: $crate::Visual| span![class: $p.icon_classes(), data-icon: "true", aria-hidden: "true", $crate::__vis!(__v)]),
            span![class: $p.text_classes(), __label],
            ::core::option::Option::map($p.badge.take(), |__b: ::std::string::String| span![class: $crate::kit::nav::NAVLINK_BADGE, data-badge: "true", __b]),
        ]
    }};
    ($l:literal, $h:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navlink Navlink; label: $l, href: $h $(, $($t)*)?) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navlink Navlink; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start navlink Navlink; $($t)*) };
}

props! {
    Navbar ["sticky", "floating", "wide", "center"] {
        brand: N,
        home: String,
        end: N,
        label: String,
        links_class: String,
        menu_class: String,
    }
}

impl<N> Navbar<N> {
    fn surface(&self) -> &'static str {
        match self.look.variant {
            Some(Variant::Glass) => "bg-white/70 backdrop-blur-xl backdrop-saturate-150 dark:bg-stone-950/60",
            Some(Variant::Ghost) | Some(Variant::Link) => "bg-transparent",
            _ => "bg-white dark:bg-stone-950",
        }
    }
    pub fn class(&self) -> String {
        let floating = self.look.has("floating");
        self.look.finish(&cx(&[
            "z-40 w-full text-stone-900 dark:text-white",
            if self.look.has("sticky") { "sticky top-0" } else { "relative" },
            if floating { "px-2 pt-2 sm:px-4 sm:pt-3" } else { self.surface() },
            if floating || matches!(self.look.variant, Some(Variant::Ghost) | Some(Variant::Link)) { "" } else { "border-b border-stone-900/10 dark:border-white/10" },
            accent(self.look.color),
        ]))
    }
    pub fn bar_class(&self) -> String {
        let floating = self.look.has("floating");
        cx(&[
            "relative mx-auto flex h-16 items-center gap-3 sm:gap-4",
            if self.look.has("wide") { "w-full" } else { "max-w-7xl" },
            if floating {
                "h-14 rounded-2xl border border-stone-900/10 pl-4 pr-2 shadow-[0_18px_50px_-24px_rgba(0,0,0,0.35)] sm:pr-3 dark:border-white/10"
            } else {
                "px-4 sm:px-6 lg:px-8"
            },
            if floating { self.surface() } else { "" },
        ])
    }
    pub fn brand_class(&self) -> String {
        cx(&["flex min-w-0 shrink items-center gap-2 truncate rounded-lg text-lg font-bold tracking-tight [&_img]:h-8 [&_svg]:size-7", ACCENT_FOCUS])
    }
    pub fn links_classes(&self) -> String {
        crate::tw(
            &cx(&[
                "hidden min-w-0 items-center gap-1 md:flex [&_a]:rounded-full [&_a]:px-3.5",
                if self.look.has("center") { "md:absolute md:left-1/2 md:-translate-x-1/2" } else { "md:ml-4" },
            ]),
            self.links_class.as_deref(),
        )
    }
    pub fn menu_classes(&self) -> String {
        crate::tw(
            "absolute inset-x-2 top-full z-50 mt-2 max-h-[calc(100dvh-5.5rem)] overflow-y-auto rounded-3xl border border-stone-900/10 bg-white p-2 text-stone-900 shadow-[0_30px_80px_-20px_rgba(0,0,0,0.45)] dark:border-white/10 dark:bg-stone-900 dark:text-white",
            self.menu_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! navbar {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __links = ::std::mem::take(&mut $p.kids);
        let __end: ::core::option::Option<Node> = $p.end.take();
        let __bar = $crate::kit::nav::BURGER;
        header![class: $p.class(), id: $p.look.id.take(), $($a)*
            nav![aria-label: $p.label.take().unwrap_or_else(|| "Main".into()), class: $p.bar_class(),
                a![class: $p.brand_class(), href: $p.home.take().unwrap_or_else(|| "/".into()), $p.brand.take()],
                div![class: $p.links_classes(), __links.clone()],
                div![class: "ml-auto hidden shrink-0 items-center gap-2 md:flex", __end.clone()],
                details![class: "group/menu ml-auto md:hidden", data-close: "true",
                    summary![class: "flex size-10 cursor-pointer list-none flex-col items-center justify-center gap-[5px] rounded-full transition hover:bg-current/10 [&::-webkit-details-marker]:hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]",
                        aria-label: "Menu",
                        span![class: __bar[0], aria-hidden: "true"],
                        span![class: __bar[1], aria-hidden: "true"],
                        span![class: __bar[2], aria-hidden: "true"],
                    ],
                    div![class: $p.menu_classes(),
                        div![class: "grid gap-0.5 [&_a]:rounded-xl [&_a]:px-4 [&_a]:py-3 [&_a]:text-base", __links],
                        __end.map(|__e| div![class: "mt-2 flex flex-wrap gap-2 border-t border-stone-900/10 p-2 pt-3 dark:border-white/10 [&>*]:flex-1", __e]),
                    ],
                ],
            ],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start navbar Navbar; $($t)*) };
}

pub const BURGER: [&str; 3] = [
    "h-0.5 w-5 rounded-full bg-current transition duration-200 ease-out group-open/menu:translate-y-[7px] group-open/menu:rotate-45",
    "h-0.5 w-5 rounded-full bg-current transition duration-200 ease-out group-open/menu:opacity-0",
    "h-0.5 w-5 rounded-full bg-current transition duration-200 ease-out group-open/menu:-translate-y-[7px] group-open/menu:-rotate-45",
];

const OWN_ACCENT: &str = "[--o-a:currentColor] [--o-a-ink:currentColor] [--o-a-soft:color-mix(in_oklab,currentColor_14%,transparent)]";

props! {
    Sidebar ["edge", "sticky"] {
        title: String,
        label: String,
        list_class: String,
        menu_class: String,
    }
}

impl<N> Sidebar<N> {
    pub fn class(&self) -> String {
        self.look.finish(&cx(&[
            "w-full min-w-0 md:w-64 md:shrink-0",
            if self.look.has("sticky") { "md:sticky md:top-20 md:max-h-[calc(100dvh-6rem)] md:overflow-y-auto md:overscroll-contain" } else { "" },
            if self.themed() && self.look.color.is_none() { OWN_ACCENT } else { accent(self.look.color) },
        ]))
    }
    pub fn themed(&self) -> bool {
        self.look.class.as_deref().is_some_and(|class| class.split_whitespace().any(|word| word.rsplit(':').next().is_some_and(|last| last.starts_with("bg-") || last.starts_with("!bg-"))))
    }
    pub fn list_classes(&self) -> String {
        let edge = "border-l border-stone-900/10 dark:border-white/10 [&_a]:-ml-px [&_a]:rounded-l-none [&_a]:border-l-2 [&_a]:border-transparent [&_a[aria-current]]:border-[color:var(--o-a)] [&_a[aria-current]]:bg-transparent";
        let size = self.look.pick(["[&_a]:px-2 [&_a]:py-1 [&_a]:text-xs", "[&_a]:px-2.5 [&_a]:py-1.5", "", "[&_a]:py-2.5 [&_a]:text-base", "[&_a]:px-4 [&_a]:py-3 [&_a]:text-lg"]);
        let own = "[&_a[aria-current]_[data-badge]]:bg-current/20 [&_a[aria-current]_[data-badge]]:text-inherit [&_a]:text-inherit [&_a]:opacity-75 [&_a:hover]:bg-current/10 [&_a:hover]:text-inherit [&_a:hover]:opacity-100 [&_a[aria-current]]:opacity-100 [&_[role=group]>p]:text-inherit [&_[role=group]>p]:opacity-60 [&_summary]:text-inherit [&_summary:hover]:bg-current/10 [&_summary_svg]:text-inherit";
        crate::tw(&cx(&["grid gap-0.5", if self.look.has("edge") { edge } else { "" }, size, if self.themed() { own } else { "" }]), self.list_class.as_deref())
    }
    pub fn menu_classes(&self) -> String {
        let paint = if self.themed() {
            "border-current/15 bg-current/5 text-inherit hover:bg-current/10"
        } else {
            "border-stone-900/10 bg-white text-stone-800 shadow-xs hover:bg-stone-50 dark:border-white/10 dark:bg-white/[0.04] dark:text-stone-100 dark:hover:bg-white/[0.07]"
        };
        crate::tw(
            &cx(&["flex min-h-11 cursor-pointer list-none items-center gap-2.5 rounded-xl border px-3.5 text-sm font-semibold transition [&::-webkit-details-marker]:hidden [&_svg]:size-[1.125rem] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]", paint]),
            self.menu_class.as_deref(),
        )
    }
    pub fn panel_classes(&self) -> String {
        let paint = if self.themed() { "border-current/15" } else { "border-stone-900/10 bg-white shadow-lg shadow-stone-900/5 dark:border-white/10 dark:bg-stone-900" };
        cx(&["mt-2 rounded-2xl border p-2", paint, &self.list_classes()])
    }
    pub fn title_class(&self) -> &'static str {
        if self.themed() {
            "mb-3 px-3 text-sm font-semibold text-inherit"
        } else {
            "mb-3 px-3 text-sm font-semibold text-stone-950 dark:text-white"
        }
    }
    pub fn mark_class(&self) -> &'static str {
        if self.themed() {
            "inline-flex opacity-60 transition-transform duration-200"
        } else {
            "inline-flex text-stone-500 transition-transform duration-200 dark:text-stone-400"
        }
    }
}

#[macro_export]
macro_rules! sidebar {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __links = ::std::mem::take(&mut $p.kids);
        let __title = $p.title.take();
        let __list = $p.list_classes();
        let __mark = $p.mark_class();
        nav![aria-label: $p.label.take().or_else(|| __title.clone()).unwrap_or_else(|| "Sidebar".into()), class: $p.class(), id: $p.look.id.take(), $($a)*
            details![class: "group/side md:hidden", data-close: "true",
                summary![class: $p.menu_classes(),
                    span![class: __mark, aria-hidden: "true", markup($crate::icons::menu().to_string())],
                    span![class: "min-w-0 flex-1 truncate", __title.clone().unwrap_or_else(|| "Menu".into())],
                    span![class: $crate::kit::cx(&[__mark, "group-open/side:rotate-180 [&_svg]:size-4"]), aria-hidden: "true", markup($crate::icons::chevron_down().to_string())],
                ],
                div![class: $p.panel_classes(), __links.clone()],
            ],
            div![class: "max-md:hidden",
                __title.map(|__t| p![class: $p.title_class(), __t]),
                div![class: __list, __links],
            ],
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start sidebar Sidebar; $($t)*) };
}

props! {
    Navgroup ["collapsible", "closed"] {
        title: String,
        icon: Visual,
        title_class: String,
    }
}

impl<N> Navgroup<N> {
    pub fn class(&self) -> String {
        self.look.finish(&cx(&["grid min-w-0 gap-0.5 [&:not(:first-child)]:mt-5", own_accent(&self.look)]))
    }
    pub fn title_classes(&self) -> String {
        crate::tw("px-3 pb-1 text-[0.6875rem] font-semibold uppercase tracking-[0.16em] text-stone-500 dark:text-stone-500", self.title_class.as_deref())
    }
    pub fn summary_classes(&self) -> String {
        crate::tw(
            "flex min-h-9 cursor-pointer list-none items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-semibold text-stone-800 transition hover:bg-stone-900/[0.05] dark:text-stone-200 dark:hover:bg-white/[0.06] [&::-webkit-details-marker]:hidden [&_svg]:size-[1.125rem] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]",
            self.title_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! navgroup {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __title = $p.title.take().unwrap_or_default();
        let __links = ::std::mem::take(&mut $p.kids);
        if $p.look.has("collapsible") || $p.look.has("closed") {
            details![class: $crate::tw("group/navgroup", ::core::option::Option::Some(&$p.class())), open: !$p.look.has("closed"), id: $p.look.id.take(), $($a)*
                summary![class: $p.summary_classes(),
                    $crate::__icon!($p.icon.take(), "inline-flex shrink-0 text-stone-500 dark:text-stone-400"),
                    span![class: "min-w-0 flex-1 truncate", __title],
                    span![class: "inline-flex text-stone-400 transition-transform duration-200 group-open/navgroup:rotate-90 [&_svg]:size-4", aria-hidden: "true", markup($crate::icons::chevron_right().to_string())],
                ],
                div![class: "ml-[1.15rem] mt-0.5 grid gap-0.5 border-l border-stone-900/10 pl-2 dark:border-white/10", __links],
            ]
        } else {
            div![class: $p.class(), role: "group", aria-label: __title.clone(), id: $p.look.id.take(), $($a)*
                p![class: $p.title_classes(), aria-hidden: "true", __title],
                __links,
            ]
        }
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navgroup Navgroup; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start navgroup Navgroup; $($t)*) };
}

const TABBAR_LINKS: &str = "[&_a]:min-h-14 [&_a]:min-w-0 [&_a]:flex-1 [&_a]:flex-col [&_a]:justify-center [&_a]:gap-1 [&_a]:rounded-xl [&_a]:px-1 [&_a]:py-1.5 [&_a]:text-[0.6875rem] [&_a]:leading-none [&_a]:font-medium [&_a]:hover:bg-transparent [&_a[aria-current]]:bg-transparent dark:[&_a]:hover:bg-transparent [&_a_svg]:size-6 [&_[data-icon]]:rounded-full [&_[data-icon]]:px-4 [&_[data-icon]]:py-1 [&_[data-icon]]:transition [&_a:hover_[data-icon]]:bg-stone-900/[0.05] dark:[&_a:hover_[data-icon]]:bg-white/[0.07] [&_a[aria-current]_[data-icon]]:bg-[color:var(--o-a-soft)] [&_[data-badge]]:absolute [&_[data-badge]]:left-1/2 [&_[data-badge]]:top-1 [&_[data-badge]]:ml-2 [&_[data-badge]]:min-w-4 [&_[data-badge]]:bg-red-500 [&_[data-badge]]:px-1 [&_[data-badge]]:text-[0.625rem] [&_[data-badge]]:text-white [&_[data-badge]]:ring-2 [&_[data-badge]]:ring-white dark:[&_[data-badge]]:ring-stone-950";

props! {
    Tabbar ["always", "floating"] {
        label: String,
        list_class: String,
    }
}

impl<N> Tabbar<N> {
    pub fn class(&self) -> String {
        let place = if self.look.has("floating") {
            "fixed inset-x-3 bottom-[calc(0.75rem+env(safe-area-inset-bottom))] z-40 mx-auto max-w-md rounded-3xl border border-stone-900/10 bg-white/85 shadow-[0_20px_50px_-20px_rgba(0,0,0,0.4)] backdrop-blur-xl backdrop-saturate-150 dark:border-white/10 dark:bg-stone-900/85"
        } else {
            "fixed inset-x-0 bottom-0 z-40 border-t border-stone-900/10 bg-white/85 pb-[env(safe-area-inset-bottom)] backdrop-blur-xl backdrop-saturate-150 dark:border-white/10 dark:bg-stone-950/85"
        };
        self.look.finish(&cx(&[place, if self.look.has("always") { "" } else { "md:hidden" }, accent(self.look.color)]))
    }
    pub fn list_classes(&self) -> String {
        crate::tw(&cx(&["mx-auto flex max-w-lg items-stretch gap-1 px-2 py-1.5", TABBAR_LINKS]), self.list_class.as_deref())
    }
}

#[macro_export]
macro_rules! tabbar {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        nav![aria-label: $p.label.take().unwrap_or_else(|| "Tabs".into()), class: $p.class(), id: $p.look.id.take(), $($a)*
            div![class: $p.list_classes(), ::std::mem::take(&mut $p.kids)],
        ]
    };
    ($($t:tt)*) => { $crate::__go!(@start tabbar Tabbar; $($t)*) };
}

props! {
    Toc ["inline"] {
        items: Strs,
        hrefs: Strs,
        levels: Nums,
        active: Num,
        title: String,
        page_size: Num,
        link_class: String,
    }
}

impl<N> Toc<N> {
    pub fn class(&self) -> String {
        self.look.finish(&cx(&[
            "w-full min-w-0 text-sm",
            if self.look.has("inline") { "" } else { "lg:sticky lg:top-20 lg:max-h-[calc(100dvh-6rem)] lg:overflow-y-auto lg:overscroll-contain" },
            accent(self.look.color),
        ]))
    }
    pub fn href(&self, at: usize, text: &str) -> String {
        self.hrefs.as_ref().and_then(|hrefs| hrefs.get(at)).map(str::to_string).unwrap_or_else(|| format!("#{}", slug(text)))
    }
    pub fn link_classes(&self, at: usize) -> String {
        let level = self.levels.as_ref().and_then(|levels| levels.0.get(at).copied()).unwrap_or(1.0).round() as i64;
        let indent = match level {
            i64::MIN..=1 => "pl-3.5",
            2 => "pl-6",
            3 => "pl-9 text-[0.8125rem]",
            _ => "pl-12 text-[0.8125rem]",
        };
        crate::tw(
            &cx(&[
                "-ml-px block border-l-2 border-transparent py-1.5 pr-2 leading-5 text-stone-500 transition hover:border-stone-400 hover:text-stone-900 aria-[current]:border-[color:var(--o-a)] aria-[current]:font-medium aria-[current]:text-[color:var(--o-a-ink)] dark:text-stone-400 dark:hover:border-stone-500 dark:hover:text-white",
                indent,
                ACCENT_FOCUS,
            ]),
            self.link_class.as_deref(),
        )
    }
    pub fn current(&self) -> Option<usize> {
        whole(self.active)
    }
}

#[macro_export]
macro_rules! toc {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __now: ::core::option::Option<usize> = $crate::__toc!(@now $p [$($b)*]);
        let __items = $p.items.take().unwrap_or_default();
        let __title = $p.title.take().unwrap_or_else(|| "On this page".into());
        let __far = $crate::kit::data::far($p.page_size, __items.len(), $crate::kit::data::OPTION_FAR);
        let __far = (!__far.is_empty()).then_some(__far);
        let __paged = $crate::kit::data::asked($p.page_size).map(|__size| (__size, uid(), state((0usize, __now))));
        let __page = __paged.as_ref().map_or(1, |__paged| match __paged.2.get() {
            (__page, __seen) if __page > 0 && __seen == __now => __page,
            _ => __now.unwrap_or(0) / __paged.0 + 1,
        });
        let __sheet = $crate::kit::data::Sheet::new(__items.len(), __paged.as_ref().map(|__paged| __paged.0), __page);
        let __id = $p.look.id.take().or_else(|| __paged.as_ref().map(|__paged| ::std::format!("{}-toc", __paged.1)));
        let __foot = __paged.map(|(_, _, __kept)| {
            let __turn = $crate::kit::data::Turn::new(__sheet.page, "", ::core::option::Option::None, move |__next: $crate::kit::data::Turned| {
                __kept.set((__next.page("", ::core::option::Option::None, __sheet.pages), __now));
            });
            ::std::vec![
                $crate::__foot!($p __sheet __turn, "mt-3", __id.clone().unwrap_or_default(), "Links", "Pages of links", simple),
                $crate::__foot_sample!($p __sheet),
            ]
        });
        let __links: ::std::vec::Vec<Node> = __items.iter().enumerate().take(__sheet.to).skip(__sheet.from).map(|(__i, __text)| {
            li![class: __far, aria-setsize: __sheet.count(), aria-posinset: __sheet.place(__i), $crate::__toc!(@link [$($b)*] __i, $p.link_classes(__i), $p.href(__i, __text), __now == ::core::option::Option::Some(__i), __text.clone())]
        }).collect();
        nav![aria-label: if __title.is_empty() { "On this page".to_string() } else { __title.clone() }, class: $p.class(), id: __id, $($a)*
            (!__title.is_empty()).then(|| p![class: "mb-3 text-xs font-semibold uppercase tracking-[0.14em] text-stone-900 dark:text-white", __title]),
            ul![class: "grid border-l border-stone-900/10 dark:border-white/10", __links],
            __foot,
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start toc Toc; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toc {
    (@now $p:ident [$b:expr]) => { ::core::option::Option::Some($b.get()) };
    (@now $p:ident []) => { $p.current() };
    (@link [$b:expr] $i:ident, $class:expr, $href:expr, $on:expr, $text:expr) => {{
        let __bound = $b;
        a![class: $class, href: $href, aria-current: if $on { ::core::option::Option::Some("location") } else { ::core::option::Option::None }, onclick: move |_| __bound.set($i), $text]
    }};
    (@link [] $i:ident, $class:expr, $href:expr, $on:expr, $text:expr) => {
        a![class: $class, href: $href, aria-current: if $on { ::core::option::Option::Some("location") } else { ::core::option::Option::None }, $text]
    };
}
