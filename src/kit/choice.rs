use crate::kit::data::{far, CARD_FAR, OPTION_FAR};
use crate::kit::tick::flip::Switch;
use crate::kit::rate::Stars;
use crate::kit::slide::Slider;
use crate::kit::span::Range;
use crate::kit::tick::one::Check;
use crate::kit::tick::seg::Segment;
use crate::kit::tick::solo::Radios;
use crate::kit::{cx, BORDER, FOCUS_RING, MUTED};
use crate::{Color, Radius, Variant};

const TEXT: [&str; 5] = ["text-xs", "text-sm", "text-sm", "text-base", "text-lg"];
const SMALL: [&str; 5] = ["text-[0.7rem]", "text-xs", "text-[0.8125rem]", "text-sm", "text-base"];
const GAP: [&str; 5] = ["gap-2", "gap-2.5", "gap-3", "gap-3", "gap-3.5"];
const BOX: [&str; 5] = ["size-3.5", "size-4", "size-5", "size-6", "size-7"];
const MARK: [&str; 5] = ["[&_svg]:size-2.5", "[&_svg]:size-3", "[&_svg]:size-3.5", "[&_svg]:size-4", "[&_svg]:size-5"];
const NUDGE: [&str; 5] = ["mt-px", "mt-0.5", "", "", ""];
const CARD: &str = "w-full rounded-2xl border bg-white p-4 shadow-sm transition hover:border-stone-900/25 dark:bg-stone-900/60 dark:hover:border-white/25";
const ROOT: &str = "relative cursor-pointer select-none has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50";
const DRAWN: &str = "peer col-start-1 row-start-1 shrink-0 cursor-pointer appearance-none border-2 border-stone-300 bg-white shadow-sm transition duration-150 hover:border-stone-400 disabled:cursor-not-allowed dark:border-stone-600 dark:bg-stone-900 dark:hover:border-stone-500";
const MARKS: &str = "pointer-events-none col-start-1 row-start-1 grid scale-50 place-items-center opacity-0 transition duration-150";
#[doc(hidden)]
pub const STROKE: &str = "[&_svg]:[stroke-dasharray:24] [&_svg]:[stroke-dashoffset:24] peer-checked:[&_svg]:[stroke-dashoffset:0] motion-safe:[&_svg]:[transition:stroke-dashoffset_.32s_cubic-bezier(.4,0,.2,1)_.05s]";
#[doc(hidden)]
pub const PRESS: &str = "motion-safe:active:scale-85 motion-safe:ease-[cubic-bezier(.34,1.56,.64,1)]";
const CAPTION: &str = "font-medium leading-tight text-stone-900 dark:text-stone-100";

fn mark_color(color: Option<Color>) -> &'static str {
    match color {
        None | Some(Color::Default) => "text-white dark:text-stone-900",
        _ => "text-white",
    }
}

fn text_of(color: Option<Color>) -> &'static str {
    match color {
        None | Some(Color::Default) => "text-stone-900 dark:text-white",
        Some(color) => color.tone().text,
    }
}

#[doc(hidden)]
pub fn picked<const N: usize>(given: Option<String>, bound: [String; N]) -> Option<String> {
    bound.into_iter().next().or(given)
}

fn places(step: f64) -> usize {
    let text = crate::kit::number(step);
    text.split('.').nth(1).map_or(0, |decimals| decimals.len().min(3))
}

macro_rules! texts {
    ($($name:ident),*) => {$(
        impl<N> $name<N> {
            pub fn label_classes(&self) -> String {
                crate::tw(&cx(&[CAPTION, self.look.pick(TEXT)]), self.label_class.as_deref())
            }
            pub fn hint_classes(&self) -> String {
                crate::tw(&cx(&[MUTED, "leading-snug", self.look.pick(SMALL)]), self.hint_class.as_deref())
            }
        }
    )*};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __caption {
    ($p:ident, $hint_id:expr) => {{
        let __label = $p.label.take();
        let __error = $p.error.take();
        let __hint = $p.hint.take().filter(|_| __error.is_none());
        let __kids = ::std::mem::take(&mut $p.kids);
        if __label.is_none() && __hint.is_none() && __error.is_none() && __kids.is_empty() {
            ::core::option::Option::<Node>::None
        } else {
            ::core::option::Option::Some(span![class: "grid min-w-0 gap-0.5 text-left",
                (__label.is_some() || !__kids.is_empty()).then(|| span![class: $p.label_classes(), __label, __kids]),
                __hint.map(|hint| span![class: $p.hint_classes(), id: $hint_id, hint]),
                __error.map(|error| span![class: $crate::kit::field::ERROR, id: $hint_id, role: "alert", error]),
            ])
        }
    }};
}

texts!(Check);

impl<N> Check<N> {
    pub fn on(&self) -> bool {
        self.checked == Some(true) || self.look.has("checked")
    }
    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled")
    }
    pub fn mixed(&self) -> bool {
        self.indeterminate == Some(true) || self.look.has("indeterminate")
    }
    pub fn root_class(&self) -> String {
        let card = self.look.has("card");
        let tone = self.look.tone();
        self.look.finish(&cx(&[
            ROOT,
            "items-start",
            self.look.pick(GAP),
            if card { "flex" } else { "inline-flex max-w-full" },
            if card { CARD } else { "" },
            if card { BORDER } else { "" },
            if card { tone.checked_line } else { "" },
        ]))
    }
    pub fn box_classes(&self) -> String {
        let tone = self.look.tone();
        let radius = self.look.radius_or(Radius::Md).pick(["rounded-none", "rounded-[0.2rem]", "rounded-[0.3rem]", "rounded-md", "rounded-lg", "rounded-full"]);
        crate::tw(
            &cx(&[
                DRAWN,
                FOCUS_RING,
                tone.focus,
                self.look.pick(BOX),
                radius,
                tone.box_checked,
                PRESS,
                text_of(self.look.color),
                "aria-[checked=mixed]:border-current aria-[checked=mixed]:bg-current",
            ]),
            self.box_class.as_deref(),
        )
    }
    pub fn check_classes(&self) -> String {
        cx(&[MARKS, STROKE, mark_color(self.look.color), self.look.pick(MARK), "peer-checked:scale-100 peer-checked:opacity-100 peer-aria-[checked=mixed]:opacity-0!"])
    }
    pub fn dash_classes(&self) -> String {
        cx(&[MARKS, mark_color(self.look.color), self.look.pick(MARK), "peer-aria-[checked=mixed]:scale-100 peer-aria-[checked=mixed]:opacity-100"])
    }
    pub fn control_class(&self) -> String {
        cx(&["grid shrink-0 place-items-center", self.look.pick(NUDGE)])
    }
}

#[macro_export]
macro_rules! check {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_tick!($o __check_light __check_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start check Check; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start check Check; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __check {
    ($p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("check", &__uid);
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        let __input = $crate::__join!(input![
            class: $p.box_classes(), "type": "checkbox", id: __id.clone(), name: $p.name.take(), value: $p.value.take(), aria-invalid: $p.error.is_some().then_some("true"),
            disabled: $p.off(), required: $p.look.has("required"), aria-checked: $p.mixed().then_some("mixed"),
            aria-describedby: __hint_id.clone(),
        ]; $($a)*);
        let __control = span![class: $p.control_class(),
            __input,
            span![class: $p.check_classes(), aria-hidden: "true", markup($crate::icons::check().stroke_width(3.5).to_string())],
            span![class: $p.dash_classes(), aria-hidden: "true", markup($crate::icons::minus().stroke_width(3.5).to_string())],
        ];
        let __text = $crate::__caption!($p, __hint_id.clone());
        label![class: $p.root_class(), __control, __text]
    }};
}

impl<N> Radios<N> {
    fn far_class(&self) -> &'static str {
        if self.look.has("horizontal") && !self.look.has("cards") {
            return "";
        }
        far(self.page_size, self.options.as_ref().map_or(0, Strs::len), if self.look.has("cards") { CARD_FAR } else { OPTION_FAR })
    }
    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled")
    }
    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["grid min-w-0 gap-3", if self.look.has("cards") { "w-full" } else { "" }]))
    }
    pub fn legend_classes(&self) -> String {
        crate::tw(&cx(&["mb-3 font-semibold text-stone-900 dark:text-white", self.look.pick(TEXT)]), self.label_class.as_deref())
    }
    pub fn hint_classes(&self) -> String {
        crate::tw(&cx(&[MUTED, "leading-snug", self.look.pick(SMALL)]), self.hint_class.as_deref())
    }
    pub fn list_classes(&self) -> String {
        let list = if self.look.has("cards") {
            "grid grid-cols-[repeat(auto-fit,minmax(min(100%,14rem),1fr))] gap-3"
        } else if self.look.has("horizontal") {
            "flex flex-wrap gap-x-6 gap-y-3"
        } else {
            "grid gap-3"
        };
        crate::tw(list, self.list_class.as_deref())
    }
    pub fn item_classes(&self) -> String {
        let cards = self.look.has("cards");
        let tone = self.look.tone();
        crate::tw(
            &cx(&[ROOT, "flex items-start", self.look.pick(GAP), if cards { CARD } else { "" }, if cards { BORDER } else { "" }, if cards { tone.checked_line } else { "" }, self.far_class()]),
            self.item_class.as_deref(),
        )
    }
    pub fn control_class(&self) -> String {
        cx(&["grid shrink-0 place-items-center", self.look.pick(NUDGE), if self.look.has("cards") { "order-last ml-auto" } else { "" }])
    }
    pub fn input_classes(&self) -> String {
        let tone = self.look.tone();
        cx(&[DRAWN, "rounded-full", FOCUS_RING, tone.focus, self.look.pick(BOX), tone.box_checked])
    }
    pub fn dot_class(&self) -> &'static str {
        match self.look.color {
            None | Some(Color::Default) => "pointer-events-none col-start-1 row-start-1 size-[40%] scale-0 rounded-full bg-white transition duration-150 peer-checked:scale-100 dark:bg-stone-900",
            _ => "pointer-events-none col-start-1 row-start-1 size-[40%] scale-0 rounded-full bg-white transition duration-150 peer-checked:scale-100",
        }
    }
    pub fn option_class(&self) -> String {
        cx(&[CAPTION, self.look.pick(TEXT)])
    }
    pub fn option_hint_class(&self) -> String {
        cx(&[MUTED, "leading-snug", self.look.pick(SMALL)])
    }
}

#[macro_export]
macro_rules! radios {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_tick!($o __radios_light __radios_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start radios Radios; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start radios Radios; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __radios_light {
    ($p:ident [$($b:expr)?] [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("radios", &__uid);
        let __name = $p.name.take().unwrap_or_else(|| __id.clone());
        let __paged = $crate::kit::data::asked($p.page_size).map(|__size| (__size, state(1usize), state(::core::option::Option::<::std::string::String>::None)));
        let __given = $p.value.take();
        let __picked = $crate::kit::choice::picked(__paged.and_then(|__paged| __paged.2.get()).or(__given), [$($b.get())?]);
        let __hints = $p.hints.take().unwrap_or_default();
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        let (__item, __control, __input, __dot, __text, __small) = ($p.item_classes(), $p.control_class(), $p.input_classes(), $p.dot_class(), $p.option_class(), $p.option_hint_class());
        let __list = $p.options.take().unwrap_or_default();
        let __sheet = $crate::kit::data::Sheet::new(__list.len(), __paged.map(|__paged| __paged.0), __paged.map_or(1, |__paged| __paged.1.get()));
        let __away = if __sheet.cut { __picked.clone().filter(|__v| __list.iter().position(|__o| __o == __v).is_some_and(|__at| !__sheet.has(__at))) } else { ::core::option::Option::None };
        let (__off, __required) = ($p.off(), $p.look.has("required") && __away.is_none());
        let __options: ::std::vec::Vec<Node> = __list.iter().enumerate().take(__sheet.to).skip(__sheet.from).map(|(__at, __o)| {
            let __checked = __picked.as_deref() == ::core::option::Option::Some(__o.as_str());
            let __v = __o.clone();
            let __sub = __hints.get(__at).map(|hint| span![class: __small.clone(), hint.to_string()]);
            let __radio = $crate::__join!(input![class: __input.clone(), "type": "radio", id: ::std::format!("{__id}-{__at}"), name: __name.clone(), value: __v.clone(),
                checked: __checked, disabled: __off, required: __required,
                $(onclick: move || $b.set(__v.clone()),)?
            ]; $($a)*);
            let __radio = match __paged {
                ::core::option::Option::Some((_, _, __own)) => $crate::__join!(__radio; onchange: move |__e: Event| __own.set(::core::option::Option::Some(__e.value))),
                ::core::option::Option::None => __radio,
            };
            label![class: __item.clone(),
                span![class: __control.clone(),
                    __radio,
                    span![class: __dot, aria-hidden: "true"],
                ],
                span![class: "grid min-w-0 gap-0.5 text-left", span![class: __text.clone(), __o.clone()], __sub],
            ]
        }).collect();
        let __none = $p.empty.take().filter(|_| __list.is_empty()).map(|__text| p![class: $p.hint_classes(), __text]);
        let __foot = __paged.map(|(_, __now, _)| ::std::vec![
            $crate::__foot!($p __sheet __now, "", __id.clone(), "Options", "Option pages"),
            $crate::__foot_sample!($p __sheet),
        ]);
        fieldset![class: $p.root_class(), id: __id.clone(), role: "radiogroup", aria-describedby: __hint_id.clone(), aria-invalid: $p.error.is_some().then_some("true"),
            $p.label.take().map(|text| legend![class: $p.legend_classes(), text]),
            __away.map(|__v| input!["type": "hidden", name: __name.clone(), value: __v, disabled: __off]),
            div![class: $p.list_classes(), __options],
            __none,
            __foot,
            $crate::__message!($p, __hint_id, $p.hint_classes()),
        ]
    }};
}

const TRACK: [&str; 5] = ["h-4 w-7", "h-5 w-9", "h-6 w-11", "h-7 w-[3.25rem]", "h-8 w-[3.75rem]"];
const KNOB: [&str; 5] = [
    "size-3 group-has-[:checked]/switch:translate-x-3",
    "size-4 group-has-[:checked]/switch:translate-x-4",
    "size-5 group-has-[:checked]/switch:translate-x-5",
    "size-6 group-has-[:checked]/switch:translate-x-6",
    "size-7 group-has-[:checked]/switch:translate-x-7",
];
const KNOB_ICON: [&str; 5] = ["[&_svg]:size-2", "[&_svg]:size-2.5", "[&_svg]:size-3", "[&_svg]:size-3.5", "[&_svg]:size-4"];

texts!(Switch);

impl<N> Switch<N> {
    pub fn on(&self) -> bool {
        self.checked == Some(true) || self.look.has("checked")
    }
    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled")
    }
    pub fn root_class(&self) -> String {
        let layout = if self.look.has("full") {
            "flex w-full flex-row-reverse justify-between"
        } else if self.look.has("left") {
            "inline-flex max-w-full flex-row-reverse"
        } else {
            "inline-flex max-w-full"
        };
        self.look.finish(&cx(&[ROOT, "group/switch items-center", self.look.pick(GAP), layout]))
    }
    pub fn track_classes(&self) -> String {
        let tone = self.look.tone();
        let radius = self.look.radius_or(Radius::Full);
        crate::tw(
            &cx(&[
                "relative inline-flex shrink-0 bg-stone-300 shadow-[inset_0_1px_2px_rgba(0,0,0,0.12)] transition-colors duration-200 dark:bg-stone-700 peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-current",
                text_of(self.look.color),
                self.look.pick(TRACK),
                radius.pick(["rounded-none", "rounded-sm", "rounded-md", "rounded-lg", "rounded-lg", "rounded-full"]),
                tone.peer_solid,
            ]),
            self.track_class.as_deref(),
        )
    }
    pub fn thumb_classes(&self) -> String {
        let radius = self.look.radius_or(Radius::Full);
        crate::tw(
            &cx(&[
                "pointer-events-none absolute left-0.5 top-0.5 grid place-items-center bg-white shadow-[0_1px_3px_rgba(0,0,0,0.3)] transition-transform duration-300 ease-[cubic-bezier(0.34,1.56,0.64,1)]",
                self.look.pick(KNOB),
                self.look.pick(KNOB_ICON),
                radius.pick(["rounded-none", "rounded-[2px]", "rounded-[0.25rem]", "rounded-md", "rounded-md", "rounded-full"]),
                match self.look.color {
                    None | Some(Color::Default) => "dark:group-has-[:checked]/switch:bg-stone-900",
                    _ => "",
                },
            ]),
            self.thumb_class.as_deref(),
        )
    }
    pub fn on_icon_class(&self) -> String {
        cx(&["absolute opacity-0 transition group-has-[:checked]/switch:opacity-100", text_of(self.look.color)])
    }
    pub fn off_icon_class(&self) -> &'static str {
        "absolute text-stone-400 transition group-has-[:checked]/switch:opacity-0"
    }
}

#[macro_export]
macro_rules! switch {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_new!($o __switch_light __switch_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start switch Switch; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start switch Switch; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __switch_light {
    ($p:ident [$b:expr] [$($a:tt)*]) => { $crate::__switch!($p [checked: $b.get(), onclick: move |__e: Event| $b.set(__e.checked), $($a)*]) };
    ($p:ident [] [$($a:tt)*]) => { $crate::__switch!($p [checked: $p.on(), $($a)*]) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __switch {
    ($p:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("switch", &__uid);
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        let __input = $crate::__join!(input![class: "peer sr-only", "type": "checkbox", role: "switch", id: __id.clone(), name: $p.name.take(), value: $p.value.take(),
            aria-invalid: $p.error.is_some().then_some("true"), disabled: $p.off(), aria-describedby: __hint_id.clone()]; $($a)*);
        let __icons = $p.look.has("icons").then(|| ::std::vec![
            span![class: $p.on_icon_class(), aria-hidden: "true", markup($crate::icons::check().stroke_width(3.0).to_string())],
            span![class: $p.off_icon_class(), aria-hidden: "true", markup($crate::icons::x().stroke_width(3.0).to_string())],
        ]);
        let __track = span![class: $p.track_classes(), aria-hidden: "true", span![class: $p.thumb_classes(), __icons]];
        let __text = $crate::__caption!($p, __hint_id.clone());
        label![class: $p.root_class(), __input, __track, __text]
    }};
}

const SEGMENT: [&str; 5] = ["h-6 px-2 text-xs", "h-7 px-2.5 text-xs", "h-8 px-3 text-sm", "h-10 px-4 text-sm", "h-12 px-5 text-base"];

impl<N> Segment<N> {
    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled")
    }
    pub fn root_class(&self) -> String {
        let radius = self.look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-xl", "rounded-[1.25rem]", "rounded-full"]);
        self.look.finish(&cx(&[
            "max-w-full items-center gap-1 overflow-x-auto bg-stone-900/[0.06] p-1 [scrollbar-width:none] dark:bg-white/10 has-[:disabled]:opacity-50",
            if self.look.has("full") { "flex w-full" } else { "inline-flex" },
            radius,
        ]))
    }
    pub fn item_classes(&self) -> String {
        let tone = self.look.tone();
        let default = if matches!(self.look.color, None | Some(Color::Default)) { Variant::Soft } else { Variant::Solid };
        let picked = match self.look.variant_or(default) {
            Variant::Soft | Variant::Glass => tone.checked_soft.to_string(),
            Variant::Outline | Variant::Dashed => cx(&[tone.checked_line, tone.checked_text, "has-[:checked]:bg-white dark:has-[:checked]:bg-stone-900"]),
            Variant::Ghost | Variant::Link => tone.checked_text.to_string(),
            _ => tone.checked_solid.to_string(),
        };
        let radius = self.look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-[0.25rem]", "rounded-md", "rounded-lg", "rounded-xl", "rounded-full"]);
        crate::tw(
            &cx(&[
                "relative inline-flex min-w-0 shrink-0 cursor-pointer select-none items-center justify-center gap-1.5 whitespace-nowrap font-medium text-stone-600 transition-all duration-200 ease-out hover:text-stone-950 dark:text-stone-400 dark:hover:text-white has-[:checked]:shadow-sm has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-1 has-[:focus-visible]:outline-current has-[:disabled]:pointer-events-none [&_svg]:size-4",
                self.look.pick(SEGMENT),
                radius,
                &picked,
                if self.look.has("full") { "grow" } else { "" },
            ]),
            self.item_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! segment {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_bar!($o segment __segment_light __segment_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start segment Segment; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start segment Segment; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __segment_light {
    ($p:ident [$($b:expr)?] [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("segment", &__uid);
        let __name = $p.name.take().unwrap_or_else(|| __id.clone());
        let __list = $p.options.take().unwrap_or_default();
        let __first = __list.get(0).map(::std::string::ToString::to_string);
        let __picked = $crate::kit::choice::picked($p.value.take(), [$($b.get())?]).or(__first);
        let (__item, __off) = ($p.item_classes(), $p.off());
        let __options: ::std::vec::Vec<Node> = __list.iter().enumerate().map(|(__at, __o)| {
            let __checked = __picked.as_deref() == ::core::option::Option::Some(__o.as_str());
            let __v = __o.clone();
            label![class: __item.clone(),
                $crate::__join!(input![class: "sr-only", "type": "radio", id: ::std::format!("{__id}-{__at}"), name: __name.clone(), value: __v.clone(),
                    checked: __checked, disabled: __off,
                    $(onclick: move || $b.set(__v.clone()),)?
                ]; $($a)*),
                span![class: "truncate", __o.clone()],
            ]
        }).collect();
        div![class: $p.root_class(), id: __id.clone(), role: "radiogroup", aria-label: $p.label.take(), __options]
    }};
}

const RANGE_H: [&str; 5] = ["h-3.5", "h-4", "h-5", "h-6", "h-7"];
const THUMB: [&str; 5] = [
    "[&::-webkit-slider-thumb]:size-3.5 [&::-moz-range-thumb]:size-3.5",
    "[&::-webkit-slider-thumb]:size-4 [&::-moz-range-thumb]:size-4",
    "[&::-webkit-slider-thumb]:size-5 [&::-moz-range-thumb]:size-5",
    "[&::-webkit-slider-thumb]:size-6 [&::-moz-range-thumb]:size-6",
    "[&::-webkit-slider-thumb]:size-7 [&::-moz-range-thumb]:size-7",
];
const RAIL_H: [&str; 5] = ["h-1", "h-1", "h-1.5", "h-2", "h-2.5"];
const TRAVEL: [&str; 5] = ["left-[7px] w-[calc(100%-14px)]", "left-2 w-[calc(100%-16px)]", "left-2.5 w-[calc(100%-20px)]", "left-3 w-[calc(100%-24px)]", "left-3.5 w-[calc(100%-28px)]"];
const CAP: [&str; 5] = ["w-[7px]", "w-2", "w-2.5", "w-3", "w-3.5"];
const RANGE_INPUT: &str = "relative z-10 m-0 block w-full min-w-0 cursor-pointer appearance-none bg-transparent outline-none disabled:cursor-not-allowed \
[&::-webkit-slider-runnable-track]:h-full [&::-webkit-slider-runnable-track]:bg-transparent [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:border-2 [&::-webkit-slider-thumb]:border-solid [&::-webkit-slider-thumb]:border-current [&::-webkit-slider-thumb]:bg-white [&::-webkit-slider-thumb]:shadow-[0_1px_4px_rgba(0,0,0,0.25)] [&::-webkit-slider-thumb]:transition-[scale,box-shadow] [&::-webkit-slider-thumb]:duration-150 hover:[&::-webkit-slider-thumb]:scale-110 active:[&::-webkit-slider-thumb]:scale-110 focus-visible:[&::-webkit-slider-thumb]:ring-4 focus-visible:[&::-webkit-slider-thumb]:ring-current/25 \
[&::-moz-range-track]:h-full [&::-moz-range-track]:bg-transparent [&::-moz-range-progress]:bg-transparent [&::-moz-range-thumb]:box-border [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-2 [&::-moz-range-thumb]:border-solid [&::-moz-range-thumb]:border-current [&::-moz-range-thumb]:bg-white [&::-moz-range-thumb]:shadow-[0_1px_4px_rgba(0,0,0,0.25)] [&::-moz-range-thumb]:transition-[scale,box-shadow] hover:[&::-moz-range-thumb]:scale-110 focus-visible:[&::-moz-range-thumb]:ring-4 focus-visible:[&::-moz-range-thumb]:ring-current/25 \
dark:[&::-webkit-slider-thumb]:bg-stone-100 dark:[&::-moz-range-thumb]:bg-stone-100";
const RANGE_TWIN: &str = "pointer-events-none absolute inset-0 [&::-webkit-slider-thumb]:pointer-events-auto [&::-moz-range-thumb]:pointer-events-auto";
const RAIL: &str = "pointer-events-none absolute inset-x-0 top-1/2 -translate-y-1/2 overflow-hidden rounded-full bg-stone-200 dark:bg-stone-700";
const FILL: &str = "absolute inset-y-0 block h-full appearance-none overflow-hidden border-0 bg-transparent [&::-webkit-progress-bar]:bg-transparent";
const UNFILL: &str = "absolute inset-y-0 block h-full appearance-none overflow-hidden border-0 bg-transparent [&::-webkit-progress-bar]:bg-transparent [&::-webkit-progress-value]:bg-stone-200 [&::-moz-progress-bar]:bg-stone-200 dark:[&::-webkit-progress-value]:bg-stone-700 dark:[&::-moz-progress-bar]:bg-stone-700";

macro_rules! slides {
    ($($name:ident),*) => {$(
        impl<N> $name<N> {
            pub fn low(&self) -> f64 {
                self.min.map_or(0.0, Num::get)
            }
            pub fn high(&self) -> f64 {
                self.max.map_or(100.0, Num::get)
            }
            pub fn notch(&self) -> f64 {
                self.step.map_or(1.0, Num::get).abs().max(f64::MIN_POSITIVE)
            }
            pub fn off(&self) -> bool {
                self.disabled == Some(true) || self.look.has("disabled")
            }
            pub fn shown(&self, value: &str) -> String {
                let suffix = self.suffix.as_deref().unwrap_or("");
                match value.trim().parse::<f64>() {
                    Ok(number) => format!("{number:.places$}{suffix}", places = places(self.notch())),
                    Err(_) => format!("{value}{suffix}"),
                }
            }
            pub fn marks(&self) -> Vec<f64> {
                let (low, high) = (self.low(), self.high());
                let count = ((high - low) / self.notch()).round();
                if count.is_finite() && (1.0..=20.0).contains(&count) {
                    (0..=count as usize).map(|at| low + at as f64 * self.notch()).collect()
                } else {
                    (0..=4).map(|at| low + (high - low) * at as f64 / 4.0).collect()
                }
            }
            pub fn root_class(&self) -> String {
                self.look.finish("grid w-full min-w-0 gap-2 has-[:disabled]:opacity-50")
            }
            pub fn track_class(&self) -> String {
                cx(&["relative flex w-full min-w-0 items-center", self.look.pick(RANGE_H)])
            }
            pub fn input_classes(&self) -> String {
                let tone = self.look.tone_or(Color::Primary);
                crate::tw(&cx(&[RANGE_INPUT, tone.text, self.look.pick(RANGE_H), self.look.pick(THUMB)]), self.input_class.as_deref())
            }
            pub fn rail_class(&self) -> String {
                cx(&[RAIL, self.look.pick(RAIL_H)])
            }
            pub fn fill_class(&self) -> String {
                cx(&[FILL, self.look.pick(TRAVEL), self.look.tone_or(Color::Primary).progress])
            }
            pub fn unfill_class(&self) -> String {
                cx(&[UNFILL, self.look.pick(TRAVEL)])
            }
            pub fn cap_class(&self) -> String {
                cx(&["absolute inset-y-0 left-0", self.look.pick(CAP), self.look.tone_or(Color::Primary).fill])
            }
            pub fn ticks_class(&self) -> String {
                cx(&["pointer-events-none absolute inset-y-0 flex items-center justify-between", self.look.pick(TRAVEL)])
            }
            pub fn label_classes(&self) -> String {
                crate::tw(&cx(&["min-w-0 truncate font-medium text-stone-800 dark:text-stone-200", self.look.pick(TEXT)]), self.label_class.as_deref())
            }
            pub fn value_classes(&self) -> String {
                crate::tw(&cx(&["shrink-0 font-mono tabular-nums", MUTED, self.look.pick(TEXT)]), self.value_class.as_deref())
            }
            pub fn hint_classes(&self) -> String {
                crate::tw(&cx(&[MUTED, "text-xs leading-5"]), self.hint_class.as_deref())
            }
        }
    )*};
}

slides!(Slider, Range);

impl<N> Slider<N> {
    pub fn start(&self) -> f64 {
        let (low, high) = (self.low().min(self.high()), self.high().max(self.low()));
        self.value.map_or((low + high) / 2.0, Num::get).clamp(low, high)
    }
}

impl<N> Range<N> {
    pub fn start(&self) -> (f64, f64) {
        let (low, high) = (self.low().min(self.high()), self.high().max(self.low()));
        let given = self.value.as_ref().map(|value| value.0.clone()).unwrap_or_default();
        let first = given.first().copied().unwrap_or(low + (high - low) / 4.0).clamp(low, high);
        let second = given.get(1).copied().unwrap_or(low + (high - low) * 3.0 / 4.0).clamp(low, high);
        (first.min(second), first.max(second))
    }
    pub fn least_gap(&self) -> f64 {
        self.gap.map_or(0.0, Num::get).max(0.0)
    }
    pub fn both(&self, low: f64, high: f64) -> String {
        let prefix = self.prefix.as_deref().unwrap_or("");
        format!("{prefix}{} – {prefix}{}", self.shown(&crate::kit::number(low)), self.shown(&crate::kit::number(high)))
    }
}

pub fn nudged(value: f64, nudge: bool) -> String {
    let text = crate::kit::number(value);
    match (nudge, text.contains('.')) {
        (false, _) => text,
        (true, true) => format!("{text}0"),
        (true, false) => format!("{text}.0"),
    }
}

#[macro_export]
macro_rules! slider {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_bar!($o slider __slider_light __slider_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start slider Slider; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start slider Slider; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __slider_light {
    ($p:ident [$b:expr] $a:tt) => { $crate::__slider!($p $a $b) };
    ($p:ident [] $a:tt) => {{
        let __number = state($p.start());
        $crate::__slider!($p $a __number)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __slide_marks {
    ($p:ident, $prefix:expr) => {
        $p.look.has("marks").then(|| {
            let __prefix: ::std::string::String = $prefix;
            div![class: ::std::format!("flex justify-between font-mono text-xs tabular-nums {}", $crate::kit::MUTED), aria-hidden: "true",
                span![::std::format!("{}{}", __prefix, $p.shown(&$crate::kit::number($p.low())))],
                span![::std::format!("{}{}", __prefix, $p.shown(&$crate::kit::number(($p.low() + $p.high()) / 2.0)))],
                span![::std::format!("{}{}", __prefix, $p.shown(&$crate::kit::number($p.high())))],
            ]
        })
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __slide_ticks {
    ($p:ident) => {
        $p.look.has("marks").then(|| span![class: $p.ticks_class(), aria-hidden: "true",
            $p.marks().iter().map(|_| span![class: "size-1 rounded-full bg-white/80 dark:bg-stone-900/70"]).collect::<::std::vec::Vec<Node>>()])
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __slider {
    ($p:ident [$($a:tt)*] $s:expr) => {{
        let __uid = uid();
        let __id = $p.look.id_with("slider", &__uid);
        let __hint_id = $p.hint.as_ref().map(|_| ::std::format!("{__id}-hint"));
        let __raw = ::std::string::ToString::to_string(&$s.get());
        let __value: f64 = __raw.trim().parse().unwrap_or(0.0);
        let __now = $p.shown(&__raw);
        let __label = $p.label.take();
        let (__low, __high) = ($p.low(), $p.high());
        let __head = (__label.is_some() || !$p.look.has("novalue")).then(|| div![class: "flex items-center justify-between gap-3",
            __label.clone().map(|text| label![class: $p.label_classes(), "for": __id.clone(), text]),
            (!$p.look.has("novalue")).then(|| output![class: $p.value_classes(), "for": __id.clone(), aria-live: "polite", __now.clone()]),
        ]);
        let __input = $crate::__join!(input![class: $p.input_classes(), "type": "range", id: __id.clone(), name: $p.name.take(),
            min: $crate::kit::number(__low), max: $crate::kit::number(__high), step: $crate::kit::number($p.notch()),
            disabled: $p.off(), aria-label: if __label.is_none() { ::core::option::Option::Some("Value") } else { ::core::option::Option::None },
            aria-valuetext: __now.clone(), aria-describedby: __hint_id.clone(),
            bind: $s,
        ]; $($a)*);
        let __track = div![class: $p.track_class(),
            div![class: $p.rail_class(), aria-hidden: "true",
                span![class: $p.cap_class()],
                progress![class: $p.fill_class(), "max": $crate::kit::number((__high - __low).max(f64::MIN_POSITIVE)), value: $crate::kit::number((__value - __low).max(0.0))],
                $crate::__slide_ticks!($p),
            ],
            __input,
        ];
        div![class: $p.root_class(), __head, __track, $crate::__slide_marks!($p, ::std::string::String::new()),
            $p.hint.take().map(|hint| p![class: $p.hint_classes(), id: __hint_id.clone(), hint]),
        ]
    }};
}

#[macro_export]
macro_rules! range {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_bar!($o range __range_light __range_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start range Range; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start range Range; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __range_light {
    ($p:ident [$b:expr] $a:tt) => {{
        let (__lo, __hi) = $b;
        $crate::__range!($p $a __lo __hi)
    }};
    ($p:ident [] $a:tt) => {{
        let __start = $p.start();
        let __lo: State<f64> = state(__start.0);
        let __hi: State<f64> = state(__start.1);
        $crate::__range!($p $a __lo __hi)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __range {
    ($p:ident [$($a:tt)*] $lo:ident $hi:ident) => {{
        let __uid = uid();
        let __nudge: State<bool> = state(false);
        let __id = $p.look.id_with("range", &__uid);
        let __hint_id = $p.hint.as_ref().map(|_| ::std::format!("{__id}-hint"));
        let (__low, __high, __gap) = ($p.low(), $p.high(), $p.least_gap());
        let __a: f64 = $crate::kit::form::Step::to_f64($lo.get());
        let __b: f64 = $crate::kit::form::Step::to_f64($hi.get());
        let __flip = __nudge.get();
        let __label = $p.label.take();
        let __now = $p.both(__a, __b);
        let __prefix = $p.prefix.clone().unwrap_or_default();
        let __head = (__label.is_some() || !$p.look.has("novalue")).then(|| div![class: "flex items-center justify-between gap-3",
            __label.clone().map(|text| label![class: $p.label_classes(), "for": ::std::format!("{__id}-low"), text]),
            (!$p.look.has("novalue")).then(|| output![class: $p.value_classes(), aria-live: "polite", __now.clone()]),
        ]);
        let __class = $crate::tw(&$p.input_classes(), ::core::option::Option::Some($crate::kit::choice::RANGE_TWIN_CLASS));
        let __name = $p.name.take();
        let (__min, __max, __step) = ($crate::kit::number(__low), $crate::kit::number(__high), $crate::kit::number($p.notch()));
        let __first = $crate::__join!(input![class: __class.clone(), "type": "range", id: ::std::format!("{__id}-low"), name: __name.clone(),
            min: __min.clone(), max: __max.clone(), step: __step.clone(), value: $crate::kit::choice::nudged(__a, __flip),
            disabled: $p.off(), aria-label: ::std::format!("{} minimum", __label.clone().unwrap_or_else(|| "Range".into())),
            aria-valuetext: ::std::format!("{}{}", __prefix, $p.shown(&$crate::kit::number(__a))), aria-describedby: __hint_id.clone(),
            oninput: move |__e: Event| {
                let __want: f64 = __e.value.trim().parse().unwrap_or(__a);
                let __top = $crate::kit::form::Step::to_f64($hi.get()) - __gap;
                if __want > __top { __nudge.set(!__nudge.get()); }
                $lo.set($crate::kit::form::Step::from_f64(__want.min(__top).max(__low)));
            },
        ]; $($a)*);
        let __second = $crate::__join!(input![class: __class, "type": "range", id: ::std::format!("{__id}-high"), name: __name,
            min: __min, max: __max, step: __step, value: $crate::kit::choice::nudged(__b, __flip),
            disabled: $p.off(), aria-label: ::std::format!("{} maximum", __label.clone().unwrap_or_else(|| "Range".into())),
            aria-valuetext: ::std::format!("{}{}", __prefix, $p.shown(&$crate::kit::number(__b))), aria-describedby: __hint_id.clone(),
            oninput: move |__e: Event| {
                let __want: f64 = __e.value.trim().parse().unwrap_or(__b);
                let __bottom = $crate::kit::form::Step::to_f64($lo.get()) + __gap;
                if __want < __bottom { __nudge.set(!__nudge.get()); }
                $hi.set($crate::kit::form::Step::from_f64(__want.max(__bottom).min(__high)));
            },
        ]; $($a)*);
        let __span = $crate::kit::number((__high - __low).max(f64::MIN_POSITIVE));
        let __track = div![class: $p.track_class(), role: "group", aria-label: __label.clone(),
            div![class: $p.rail_class(), aria-hidden: "true",
                progress![class: $p.fill_class(), "max": __span.clone(), value: $crate::kit::number((__b - __low).max(0.0))],
                progress![class: $p.unfill_class(), "max": __span, value: $crate::kit::number((__a - __low).max(0.0))],
                $crate::__slide_ticks!($p),
            ],
            __first,
            __second,
        ];
        div![class: $p.root_class(), id: __id.clone(), __head, __track, $crate::__slide_marks!($p, __prefix.clone()),
            $p.hint.take().map(|hint| p![class: $p.hint_classes(), id: __hint_id.clone(), hint]),
        ]
    }};
}

pub const RANGE_TWIN_CLASS: &str = RANGE_TWIN;

const STAR: [&str; 5] = ["[&_svg]:size-4", "[&_svg]:size-5", "[&_svg]:size-6", "[&_svg]:size-7", "[&_svg]:size-8"];
const STAR_ITEM: &str = "inline-flex cursor-pointer rounded-sm p-0.5 text-stone-300 transition duration-150 hover:scale-110 active:scale-95 dark:text-stone-600 [&_svg_path]:fill-current \
hover:text-inherit [&:has(~label:hover)]:text-inherit \
[[data-stars]:not(:has(label:hover))_:checked+&]:text-inherit [[data-stars]:not(:has(label:hover))_&:has(~:checked)]:text-inherit \
[:focus-visible+&]:outline-2 [:focus-visible+&]:outline-offset-1 [:focus-visible+&]:outline-current [:disabled+&]:pointer-events-none [:disabled+&]:cursor-not-allowed";

impl<N> Stars<N> {
    pub fn count(&self) -> usize {
        self.max.map_or(5.0, Num::get).round().clamp(1.0, 20.0) as usize
    }
    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled")
    }
    pub fn score<const K: usize>(&self, bound: [String; K]) -> f64 {
        let given = bound.into_iter().next().and_then(|text| text.trim().parse::<f64>().ok()).or(self.value.map(Num::get)).unwrap_or(0.0);
        ((given * 2.0).round() / 2.0).clamp(0.0, self.count() as f64)
    }
    pub fn root_class(&self) -> String {
        let color = match self.look.color {
            None => "text-amber-400",
            Some(color) => color.tone().text,
        };
        self.look.finish(&cx(&["inline-flex max-w-full flex-wrap items-center gap-0.5 has-[:disabled]:opacity-50", color]))
    }
    pub fn star_classes(&self) -> String {
        crate::tw(&cx(&[STAR_ITEM, self.look.pick(STAR)]), self.star_class.as_deref())
    }
    pub fn still_classes(&self) -> String {
        crate::tw(&cx(&["relative inline-flex p-0.5 [&_svg_path]:fill-current", self.look.pick(STAR)]), self.star_class.as_deref())
    }
    pub fn text_class(&self) -> String {
        cx(&["ml-2 font-medium", MUTED, self.look.pick(TEXT)])
    }
}

#[macro_export]
macro_rules! stars {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_bar!($o stars __stars_light __stars_rich $p $b $a) };
    ($($t:tt)*) => { $crate::__go!(@start stars Stars; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stars_light {
    ($p:ident [$($b:expr)?] [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("stars", &__uid);
        let __max = $p.count();
        let __score = $p.score([$(::std::string::ToString::to_string(&$b.get()))?]);
        let __label = $p.label.take().unwrap_or_else(|| "Rating".to_string());
        let __text = $p.text.take().map(|text| span![class: $p.text_class(), text]);
        if $p.look.has("readonly") {
            let __still = $p.still_classes();
            let __items: ::std::vec::Vec<Node> = (1..=__max).map(|__at| {
                let __fill = __score - (__at as f64 - 1.0);
                let __star = || markup($crate::icons::star().to_string());
                span![class: __still.clone(),
                    span![class: if __fill >= 1.0 { "inline-flex" } else { "inline-flex text-stone-300 dark:text-stone-600" }, __star()],
                    (__fill > 0.0 && __fill < 1.0).then(|| span![class: "absolute inset-y-0 left-0 w-1/2 overflow-hidden p-0.5 [&_svg]:max-w-none", __star()]),
                ]
            }).collect();
            div![class: $p.root_class(), id: __id.clone(), role: "img",
                aria-label: ::std::format!("{__label}: {} out of {__max}", $crate::kit::number(__score)), __items, __text]
        } else {
            let __name = $p.name.take().unwrap_or_else(|| __id.clone());
            let (__star, __off) = ($p.star_classes(), $p.off());
            let __items: ::std::vec::Vec<Node> = (1..=__max).flat_map(|__at| {
                let __s = __at.to_string();
                let __item = ::std::format!("{__id}-{__at}");
                ::std::vec![
                    $crate::__join!(input![class: "peer sr-only", "type": "radio", id: __item.clone(), name: __name.clone(), value: __s.clone(),
                        checked: (__score - __at as f64).abs() < 0.25, disabled: __off,
                        $(onclick: move || if let ::core::result::Result::Ok(__n) = __s.parse() { $b.set(__n) },)?
                    ]; $($a)*),
                    label![class: __star.clone(), "for": __item,
                        span![class: "sr-only", ::std::format!("{__at} of {__max}")],
                        span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::star().to_string())],
                    ],
                ]
            }).collect();
            div![class: $p.root_class(), id: __id.clone(), role: "radiogroup", data-stars: "", aria-label: __label, __items, __text]
        }
    }};
}

pub use crate::kit::choose::combo::Combo;

use crate::{Num, Strs};
