use crate::kit::cx;
use crate::kit::menu::address;
use crate::kit::nav::accent;
use crate::Visual;

pub const NAVLINK: &str = "group/navlink relative flex min-w-0 items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium text-stone-600 transition duration-150 hover:bg-stone-900/[0.05] hover:text-stone-950 aria-[current]:bg-[color:var(--o-a-soft,color-mix(in_oklab,currentColor_9%,transparent))] aria-[current]:font-semibold aria-[current]:text-[color:var(--o-a-ink,currentColor)] aria-disabled:pointer-events-none aria-disabled:opacity-50 dark:text-stone-400 dark:hover:bg-white/[0.06] dark:hover:text-white [&_svg]:size-[1.125rem] [&_svg]:shrink-0";
const NAVLINK_SIZES: [&str; 5] = ["px-2 py-1 text-xs [&_svg]:size-3.5", "px-2.5 py-1.5 text-sm [&_svg]:size-4", "", "px-3.5 py-2.5 text-base [&_svg]:size-5", "px-4 py-3 text-lg [&_svg]:size-6"];
pub const NAVLINK_BADGE: &str = "ml-auto inline-flex min-w-5 shrink-0 items-center justify-center rounded-full bg-stone-900/[0.07] px-1.5 py-0.5 text-[0.6875rem] font-semibold leading-none tabular-nums text-stone-600 group-aria-[current]/navlink:bg-[color:var(--o-a)] group-aria-[current]/navlink:text-white dark:bg-white/10 dark:text-stone-300 dark:group-aria-[current]/navlink:text-stone-950";
pub const NAVLINK_ICON: &str = "inline-flex shrink-0 items-center justify-center opacity-80 transition group-hover/navlink:opacity-100 group-aria-[current]/navlink:opacity-100";
pub const NAVLINK_NOTE: &str = "mt-0.5 block whitespace-normal text-[0.8125rem] font-normal leading-5 text-stone-500 dark:text-stone-400";
pub const LINK_FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--o-a,currentColor)]";

props! {
    Navlink ["active", "disabled", "external"] {
        label: String,
        href: String,
        icon: Visual,
        badge: String,
        target: String,
        current: bool,
        text: String,
        text_class: String,
        icon_class: String,
    }
}

impl<N> Navlink<N> {
    pub fn class(&self) -> String {
        let own = if self.look.color.is_some() { accent(self.look.color) } else { "" };
        self.look.finish(&cx(&[NAVLINK, self.look.pick(NAVLINK_SIZES), own, LINK_FOCUS]))
    }

    pub fn text_classes(&self) -> String {
        crate::tw("min-w-0 truncate", self.text_class.as_deref())
    }

    pub fn icon_classes(&self) -> String {
        crate::tw(NAVLINK_ICON, self.icon_class.as_deref())
    }

    pub fn target_attr(&self) -> Option<String> {
        self.target.clone().or_else(|| self.look.has("external").then(|| "_blank".to_string()))
    }

    pub fn goes(&mut self) -> Option<String> {
        if self.look.has("disabled") {
            return None;
        }
        self.href.take().map_or_else(|| Some("#".to_string()), |href| address(&href))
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
        let __words = span![class: $p.text_classes(), __label];
        let __words = match $p.text.take() {
            ::core::option::Option::Some(__note) => span![class: "min-w-0", data-note: "true", __words, span![class: $crate::kit::navbar::link::NAVLINK_NOTE, __note]],
            ::core::option::Option::None => __words,
        };
        a![
            class: $p.class(), href: $p.goes(),
            aria-current: if $p.look.has("active") || $p.current == ::core::option::Option::Some(true) { ::core::option::Option::Some("page") } else { ::core::option::Option::None },
            aria-disabled: if __off { ::core::option::Option::Some("true") } else { ::core::option::Option::None },
            "rel": __target.as_ref().map(|_| "noopener noreferrer"), "target": __target,
            id: $p.look.id.take(), data-navlink: "true", $($a)*
            ::core::option::Option::map($p.icon.take(), |__v: $crate::Visual| span![class: $p.icon_classes(), data-icon: "true", aria-hidden: "true", $crate::__vis!(__v)]),
            __words,
            ::core::option::Option::map($p.badge.take(), |__b: ::std::string::String| span![class: $crate::kit::navbar::link::NAVLINK_BADGE, data-badge: "true", __b]),
        ]
    }};
    ($l:literal, $h:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navlink Navlink; label: $l, href: $h $(, $($t)*)?) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start navlink Navlink; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start navlink Navlink; $($t)*) };
}
