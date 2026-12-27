use crate::kit::cx;
use crate::kit::entry::{Check, Flag, Tell};
use crate::kit::picks::Picks;
use crate::{Look, Num, Radius, Strs, Variant, Visual};

const BOX: [&str; 5] = [
    "h-8 gap-1.5 px-2.5 text-xs [&_svg]:size-3.5",
    "h-9 gap-2 px-3 text-sm [&_svg]:size-4",
    "h-11 gap-2 px-3.5 text-sm [&_svg]:size-[1.125rem]",
    "h-12 gap-2.5 px-4 text-base [&_svg]:size-5",
    "h-14 gap-3 px-5 text-lg [&_svg]:size-6",
];
const LABEL: [&str; 5] = ["text-xs", "text-xs", "text-sm", "text-sm", "text-base"];
const SHELL: &str = "group/field relative flex w-full items-center transition duration-150 has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-60 has-[[aria-invalid=true]]:border-red-500 has-[[aria-invalid=true]]:ring-4 has-[[aria-invalid=true]]:ring-red-500/15 dark:has-[[aria-invalid=true]]:border-red-400";
pub const CONTROL: &str = "peer min-w-0 flex-1 self-stretch bg-transparent text-stone-900 outline-none placeholder:text-stone-500 disabled:cursor-not-allowed dark:text-white dark:placeholder:text-stone-400 [&::-webkit-search-cancel-button]:hidden [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none [appearance:textfield]";
pub const SLOT: &str = "flex shrink-0 items-center text-stone-500 transition group-focus-within/field:text-stone-600 dark:text-stone-400 dark:group-focus-within/field:text-stone-300";
pub const MESSAGE: &str = "text-xs leading-5 text-stone-500 dark:text-stone-400";
pub const ERROR: &str = "text-xs font-medium leading-5 text-red-600 dark:text-red-400";
pub const CLEAR: &str = "grid size-6 shrink-0 cursor-pointer place-items-center rounded-full text-stone-500 transition hover:bg-stone-900/10 hover:text-stone-700 dark:text-stone-400 group-has-[input:placeholder-shown]/field:hidden dark:hover:bg-white/10 dark:hover:text-white focus-visible:outline-2 [&_svg]:size-3.5";
pub const EYE: &str = "grid size-7 shrink-0 cursor-pointer place-items-center rounded-lg text-stone-500 transition hover:bg-stone-900/10 hover:text-stone-700 dark:text-stone-400 dark:hover:bg-white/10 dark:hover:text-white focus-visible:outline-2 [&_svg]:size-4";

props! {
    Field [
        "clear", "required", "disabled", "readonly", "underline", "autofocus", "eye", "loading",
        "float", "notch", "inset", "beside", "hide_label", "optional",
        "send", "joined", "copy", "paste", "voice", "undo", "lock", "generate", "steps",
        "upper", "lower", "titled", "trim", "digits", "letters", "no_spaces", "slug", "money", "grouped", "bare", "guide",
        "counter", "counter_ring", "counter_bar", "soft_max", "meter", "checklist", "tick", "complete", "domains", "units_first",
        "live", "select_all", "edit", "empties", "haptic", "sound",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "scan", "pulse", "lift", "appear", "expand",
        "raised", "terminal", "mono", "center", "big",
        "phone", "emoji", "palette", "chips", "math", "slider", "prompt",
        "holo", "cyber", "clay", "crystal", "orbit",
    ] {
        label: String,
        loading: bool,
        placeholder: String,
        hint: String,
        error: String,
        icon: Visual,
        end: Visual,
        kind: String,
        name: String,
        value: String,
        max: Num,
        keys: String,
        autocomplete: String,
        input_class: String,
        box_class: String,
        label_class: String,
        prefix: String,
        suffix: String,
        picture: String,
        corner: String,
        tip: String,
        good: String,
        warn: String,
        rules: Strs,
        check: Check,
        valid: Flag,
        enter: Tell,
        settle: Tell,
        wait: Num,
        button: String,
        button_icon: Visual,
        only: String,
        decimals: Num,
        mask: String,
        guide: String,
        from: Num,
        to: Num,
        step: Num,
        suggest: Picks,
        mentions: Picks,
        commands: Picks,
        empty: String,
        country: String,
        status: String,
        progress: Num,
        stop: Tell,
        domains: Strs,
        recent: String,
        remember: String,
        placeholders: Strs,
        units: Picks,
        unit: String,
        onunit: Tell,
        hotkey: String,
        motion: String,
        keyboard: String,
        enter_key: String,
        language: String,
    }
}

impl<N> Field<N> {
    pub fn id(&self, uid: &str) -> String {
        self.look.id_with("field", uid)
    }

    pub fn wrap_class(&self) -> String {
        self.look.finish("grid w-full min-w-0 gap-1.5")
    }

    pub fn label_classes(&self) -> String {
        let ink = if self.look.has("crystal") { "text-inherit" } else { "text-stone-800 dark:text-stone-200" };
        crate::tw(&cx(&["inline-flex items-center gap-1 font-medium", ink, self.look.pick(LABEL)]), self.label_class.as_deref())
    }

    pub fn box_classes(&self) -> String {
        crate::tw(&shell(&self.look), self.box_class.as_deref())
    }

    pub fn input_classes(&self) -> String {
        crate::tw(CONTROL, self.input_class.as_deref())
    }

    pub fn required_now(&self) -> bool {
        self.look.has("required")
    }

    pub fn disabled_now(&self) -> bool {
        self.look.has("disabled")
    }

    pub fn placeholder_attr(&self) -> Option<String> {
        self.placeholder.clone().or_else(|| self.look.has("clear").then(|| " ".to_string()))
    }

    pub fn hint_id(&self, id: &str) -> Option<String> {
        (self.hint.is_some() || self.error.is_some()).then(|| format!("{id}-hint"))
    }
}

pub fn waits(loading: Option<bool>, look: &Look) -> Option<bool> {
    loading.or_else(|| look.has("loading").then_some(true))
}

pub fn shell(look: &Look) -> String {
    let tone = look.tone_or(crate::Color::Primary);
    let radius = look.radius_or(Radius::Lg).class();
    let fill = if look.has("underline") {
        "rounded-none border-0 border-b-2 border-stone-900/15 bg-transparent px-0 focus-within:border-current dark:border-white/15"
    } else {
        match look.variant_or(Variant::Outline) {
            Variant::Soft | Variant::Solid => "border border-transparent bg-stone-900/[0.05] hover:bg-stone-900/[0.08] focus-within:bg-white dark:bg-white/[0.07] dark:hover:bg-white/10 dark:focus-within:bg-stone-950",
            Variant::Ghost | Variant::Link => "border border-transparent bg-transparent hover:bg-stone-900/[0.04] dark:hover:bg-white/[0.05]",
            Variant::Glass => "border border-white/30 bg-white/40 backdrop-blur-md dark:border-white/10 dark:bg-white/5",
            Variant::Dashed => "border border-dashed border-stone-900/20 bg-white dark:border-white/20 dark:bg-stone-950",
            _ => "border border-stone-900/15 bg-white shadow-[inset_0_1px_0_#fff,inset_0_-12px_14px_-14px_rgba(28,25,23,0.14),0_1px_2px_rgba(28,25,23,0.06),0_12px_24px_-16px_rgba(28,25,23,0.4)] hover:border-stone-900/30 dark:border-white/15 dark:bg-stone-900 dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.12),inset_0_-14px_16px_-14px_rgba(0,0,0,0.6),0_16px_28px_-16px_#000] dark:hover:border-white/30",
        }
    };
    cx(&[SHELL, look.pick(BOX), if look.has("underline") { "" } else { radius }, fill, tone.focus_within])
}

#[macro_export]
macro_rules! field {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_field!($o $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start field Field; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start field Field; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __light_field {
    ($p:ident $a:tt $b:tt search) => {{
        let mut __lone = $p.lone();
        $crate::__light_field!(__lone $a $b)
    }};
    ($p:ident [$($a:tt)*] [$b:expr]) => {{
        $crate::__eye!($p);
        let __clear = $p.look.has("clear").then(|| {
            button![class: $crate::kit::field::CLEAR, "type": "button", aria-label: "Clear", onclick: move |_| $b.set(::core::default::Default::default()), markup($crate::icons::x().to_string())]
        });
        $crate::__field!($p [bind: $b,] [$($a)*] __clear)
    }};
    ($p:ident [$($a:tt)*] []) => {{
        $crate::__eye!($p);
        let __clear = if $p.look.has("clear") {
            let __text = state($p.value.take().unwrap_or_default());
            let __button = button![class: $crate::kit::field::CLEAR, "type": "button", aria-label: "Clear", onclick: move |_| __text.set(::std::string::String::new()), markup($crate::icons::x().to_string())];
            ::core::option::Option::Some((__text, __button))
        } else {
            ::core::option::Option::None
        };
        match __clear {
            ::core::option::Option::Some((__text, __button)) => $crate::__field!($p [bind: __text,] [$($a)*] ::core::option::Option::Some(__button)),
            ::core::option::Option::None => $crate::__field!($p [value: $p.value.take(),] [$($a)*] ::core::option::Option::<Node>::None),
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __eye {
    ($p:ident) => {
        if $p.look.has("eye") {
            let __shown = state(false);
            $p.kind = ::core::option::Option::Some(if __shown.get() { "text".into() } else { "password".into() });
            let __eye = button![
                class: $crate::kit::field::EYE, "type": "button",
                aria-label: if __shown.get() { "Hide password" } else { "Show password" },
                aria-pressed: __shown.get().to_string(),
                onclick: move |_| __shown.flip(),
                markup(if __shown.get() { $crate::icons::eye_off().to_string() } else { $crate::icons::eye().to_string() }),
            ];
            $p.kids.push(__eye);
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __field {
    ($p:ident [$($own:tt)*] [$($a:tt)*] $clear:expr) => {{
        let __uid = uid();
        let __id = $p.id(&__uid);
        let __hint_id = $p.hint_id(&__id);
        let __label = $p.label.take();
        let __invalid = $p.error.is_some();
        let __input = $crate::__join!(input![
            $($own)*
            class: $p.input_classes(), id: __id.clone(), "type": $p.kind.take().unwrap_or_else(|| "text".into()),
            name: $p.name.take(), placeholder: $p.placeholder_attr(), required: $p.required_now(), disabled: $p.disabled_now(),
            readonly: $p.look.has("readonly"), autofocus: $p.look.has("autofocus"), "maxlength": $p.max.map(|most| most.to_string()),
            "autocomplete": $p.autocomplete.take(), aria-invalid: __invalid.then_some("true"), aria-describedby: __hint_id.clone(), aria-busy: $crate::__busy!($p),
            aria-label: if __label.is_none() { $p.placeholder.clone() } else { ::core::option::Option::None },
        ]; $($a)*);
        let __extra = ::std::mem::take(&mut $p.kids);
        div![class: $p.wrap_class(),
            __label.map(|text| label![class: $p.label_classes(), "for": __id.clone(), text, $p.required_now().then(|| span![class: "text-red-500", aria-hidden: "true", "*"])]),
            div![class: $p.box_classes(),
                $crate::__icon!($p.icon.take(), $crate::kit::field::SLOT),
                __input,
                $crate::__wait!($p, ""),
                $clear,
                $crate::__icon!($p.end.take(), $crate::kit::field::SLOT),
                __extra,
                $p.keys.take().map(|keys| kbd![class: "hidden shrink-0 rounded-md border border-stone-900/10 bg-stone-900/[0.04] px-1.5 py-0.5 font-mono text-[0.7em] font-medium text-stone-600 sm:inline-block dark:border-white/10 dark:bg-white/[0.06] dark:text-stone-400", keys]),
            ],
            match ($p.error.take(), $p.hint.take()) {
                (::core::option::Option::Some(error), _) => ::core::option::Option::Some(p![class: $crate::kit::field::ERROR, id: __hint_id.clone(), role: "alert", error]),
                (::core::option::Option::None, ::core::option::Option::Some(hint)) => ::core::option::Option::Some(p![class: $crate::kit::field::MESSAGE, id: __hint_id.clone(), hint]),
                _ => ::core::option::Option::None,
            },
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __busy {
    ($p:ident) => {
        ($crate::kit::field::waits($p.loading, &$p.look) == ::core::option::Option::Some(true)).then_some("true")
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __wait {
    ($p:ident, $class:expr) => {
        $crate::kit::field::waits($p.loading, &$p.look).map(|__on| span![class: $crate::kit::cx(&["flex shrink-0 items-center text-stone-500 dark:text-stone-400", $class]), hidden: !__on,
            span![class: $crate::kit::button::SPINNER, aria-hidden: "true"],
            span![class: "sr-only", role: "status", if __on { "Loading…" } else { "" }],
        ])
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __message {
    ($p:ident, $id:expr, $class:expr) => {
        match ($p.error.take(), $p.hint.take()) {
            (::core::option::Option::Some(__error), _) => ::core::option::Option::Some(p![class: $crate::kit::field::ERROR, id: $id, role: "alert", __error]),
            (::core::option::Option::None, ::core::option::Option::Some(__hint)) => ::core::option::Option::Some(p![class: $class, id: $id, __hint]),
            _ => ::core::option::Option::None,
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __join {
    ($node:expr; $($attr:tt)*) => {{
        let mut __node: Node = $node;
        if let (Node::Element { attrs: __mine, .. }, Node::Element { attrs: __more, .. }) = (&mut __node, span![$($attr)*]) {
            for __new in __more {
                let __old = __mine.iter_mut().find(|__old| __old.name == __new.name && ::core::matches!(__old.value, ::otttter::Value::Handler(_)));
                match (__old, __new) {
                    (::core::option::Option::Some(__old), ::otttter::Attr { value: ::otttter::Value::Handler(__second), .. }) => {
                        if let ::otttter::Value::Handler(__first) = __old.value.clone() {
                            __old.value = ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| {
                                __first.call(__event.clone());
                                __second.call(__event);
                            }));
                        }
                    }
                    (_, __new) => {
                        if __new.rendered().is_some() {
                            __mine.retain(|__old| __old.name != __new.name);
                        }
                        __mine.push(__new);
                    }
                }
            }
        }
        __node
    }};
}
