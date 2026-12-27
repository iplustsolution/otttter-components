use crate::kit::field::{shell, Field};
use crate::kit::cx;
pub use crate::kit::numeric::Step;
use crate::{Look, Num, Strs, Visual};

pub fn label_classes(look: &Look, yours: Option<&str>) -> String {
    let field = Field::<()> { look: look.clone(), label_class: yours.map(Into::into), ..Field::default() };
    field.label_classes()
}

pub fn wrap_classes(look: &Look) -> String {
    look.finish("grid w-full min-w-0 gap-1.5")
}

pub fn box_classes(look: &Look, extra: &str, yours: Option<&str>) -> String {
    crate::tw(&crate::tw(&shell(look), Some(extra)), yours)
}

pub fn hint_id(id: &str, hint: &Option<String>, error: &Option<String>) -> Option<String> {
    (hint.is_some() || error.is_some()).then(|| format!("{id}-hint"))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visuals(pub Vec<Visual>);

impl<V: Into<Visual>, const N: usize> From<[V; N]> for Visuals {
    fn from(items: [V; N]) -> Visuals {
        Visuals(items.into_iter().map(Into::into).collect())
    }
}

impl<V: Into<Visual>> From<Vec<V>> for Visuals {
    fn from(items: Vec<V>) -> Visuals {
        Visuals(items.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub value: String,
    pub text: String,
    pub hint: Option<String>,
    pub icon: Option<Visual>,
    pub group: Option<String>,
}

pub fn choices(options: Option<&Strs>, values: Option<&Strs>, hints: Option<&Strs>, icons: Option<&Visuals>, groups: Option<&Strs>) -> Vec<Choice> {
    let options = options.map(|options| options.0.clone()).unwrap_or_default();
    options
        .into_iter()
        .enumerate()
        .map(|(at, text)| Choice {
            value: values.and_then(|values| values.get(at)).map_or_else(|| text.clone(), str::to_string),
            hint: hints.and_then(|hints| hints.get(at)).filter(|hint| !hint.is_empty()).map(str::to_string),
            icon: icons.and_then(|icons| icons.0.get(at).cloned()),
            group: groups.and_then(|groups| groups.get(at)).filter(|group| !group.is_empty()).map(str::to_string),
            text,
        })
        .collect()
}

pub fn found(text: &str, typed: &str) -> Option<(usize, usize)> {
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    'start: for (at, _) in text.char_indices() {
        let mut rest = text[at..].char_indices();
        let mut end = at;
        for want in typed.chars() {
            match rest.next() {
                Some((offset, have)) if have.to_lowercase().eq(want.to_lowercase()) => end = at + offset + have.len_utf8(),
                _ => continue 'start,
            }
        }
        return Some((at, end));
    }
    None
}

pub fn shown(items: &[Choice], typed: &str) -> Vec<bool> {
    let typed = typed.trim();
    let exact = items.iter().any(|item| item.text.eq_ignore_ascii_case(typed));
    items.iter().map(|item| typed.is_empty() || exact || found(&item.text, typed).is_some()).collect()
}

const MANY_CHOICES: usize = 500;
const DRAWN_CHOICES: usize = 200;

pub fn drawn(total: usize, page_size: Option<Num>) -> Option<usize> {
    match page_size {
        Some(size) => Some(size.get() as usize).filter(|size| *size > 0 && total > *size),
        None => (total > MANY_CHOICES).then_some(DRAWN_CHOICES),
    }
}

pub fn one_letter(key: &str) -> bool {
    let mut chars = key.chars();
    chars.next().is_some_and(char::is_alphanumeric) && chars.next().is_none()
}

pub fn step(texts: &[String], at: usize, key: &str) -> Option<Option<usize>> {
    let count = texts.len();
    if count == 0 {
        return None;
    }
    match key {
        "ArrowDown" => Some(Some((at + 1).min(count - 1))),
        "ArrowUp" => Some(at.checked_sub(1)),
        "Home" | "PageUp" => Some(Some(0)),
        "End" | "PageDown" => Some(Some(count - 1)),
        _ => {
            let mut chars = key.chars();
            let (Some(letter), None) = (chars.next(), chars.next()) else { return None };
            if !letter.is_alphanumeric() {
                return None;
            }
            let low = letter.to_lowercase().to_string();
            (1..=count).map(|offset| (at + offset) % count).find(|&next| texts[next].to_lowercase().starts_with(&low)).map(Some)
        }
    }
}

pub const POP_MOTION: &str = "opacity-0 scale-95 transition-[opacity,scale,overlay,display] transition-discrete duration-150 ease-out open:opacity-100 open:scale-100 starting:open:opacity-0 starting:open:scale-95";
pub const POP_UNDER: &str = "[position-anchor:--ot] m-auto w-[min(22rem,calc(100vw-2rem))] max-h-[min(24rem,calc(100dvh-2rem))] origin-top supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:my-1.5 supports-[anchor-scope:all]:w-[anchor-size(width)] supports-[anchor-scope:all]:min-w-48 supports-[anchor-scope:all]:max-h-[min(20rem,45dvh)] supports-[anchor-scope:all]:[position-area:bottom_span-right] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block]";
pub const POP_CARD: &str = "[position-anchor:--ot] m-auto max-h-[calc(100dvh-2rem)] max-w-[calc(100vw-1rem)] origin-top-left supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:my-1.5 supports-[anchor-scope:all]:[position-area:bottom_span-right] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block,flip-inline]";
pub const POP_SURFACE: &str = "overflow-y-auto overscroll-contain rounded-xl border-0 bg-white p-1 text-stone-700 shadow-[0_16px_48px_-12px_rgba(28,25,23,0.3)] ring-1 ring-stone-900/10 outline-none [scrollbar-width:thin] dark:bg-stone-900 dark:text-stone-200 dark:shadow-[0_16px_48px_-12px_rgba(0,0,0,0.85)] dark:ring-white/10";
const OPTION: &str = "group/opt relative flex w-full min-w-0 cursor-pointer select-none scroll-my-1 items-center gap-2.5 rounded-lg text-left text-stone-700 outline-none transition-colors duration-100 hover:bg-stone-900/[0.05] focus:bg-stone-900/[0.07] focus:text-stone-950 aria-selected:font-medium aria-selected:text-stone-950 dark:text-stone-300 dark:hover:bg-white/[0.06] dark:focus:bg-white/10 dark:focus:text-white dark:aria-selected:text-white";
const OPTION_SIZE: [&str; 5] = ["px-2 py-1.5 text-xs", "px-2 py-1.5 text-sm", "px-2.5 py-2 text-sm", "px-3 py-2.5 text-base", "px-3.5 py-3 text-lg"];

#[derive(Clone, Debug)]
pub struct ListLook {
    pub panel: String,
    pub option: String,
    pub check: String,
    pub icon: &'static str,
    pub hint: &'static str,
    pub head: &'static str,
    pub group: &'static str,
    pub empty: &'static str,
    pub mark: String,
}

impl ListLook {
    pub fn sample(&self) -> String {
        cx(&["grid min-w-0 flex-1 truncate", &self.option, &self.check, &self.mark, self.icon, self.hint, self.head, self.group])
    }
}

pub fn list_look(look: &Look, place: &str, panel_class: Option<&str>, option_class: Option<&str>) -> ListLook {
    let tone = look.tone_or(crate::Color::Primary);
    ListLook {
        panel: crate::tw(&cx(&[place, POP_SURFACE]), panel_class),
        option: crate::tw(&cx(&[OPTION, look.pick(OPTION_SIZE)]), option_class),
        check: cx(&["ml-auto grid shrink-0 place-items-center opacity-0 transition duration-150 [&_svg]:size-4 group-aria-selected/opt:opacity-100", tone.text]),
        icon: "grid size-5 shrink-0 place-items-center text-stone-400 transition group-hover/opt:text-stone-600 group-focus/opt:text-stone-600 group-aria-selected/opt:text-stone-700 dark:text-stone-500 dark:group-hover/opt:text-stone-300 dark:group-focus/opt:text-stone-300 dark:group-aria-selected/opt:text-stone-200 [&_svg]:size-4",
        hint: "truncate text-[0.85em] font-normal text-stone-500 dark:text-stone-400",
        head: "px-2.5 pb-1 pt-2 text-[0.7rem] font-semibold uppercase tracking-wider text-stone-500 dark:text-stone-400",
        group: "[&+&]:mt-1 [&+&]:border-t [&+&]:border-stone-900/[0.06] [&+&]:pt-1 dark:[&+&]:border-white/[0.07]",
        empty: "px-3 py-6 text-center text-sm text-stone-500 dark:text-stone-400",
        mark: cx(&["rounded-[3px] px-px font-semibold text-inherit", tone.fill_soft]),
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pk_split {
    ([$($a:tt)*], [$($ev:literal),*]) => {{
        let mut __keep: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::new();
        let mut __caught: ::std::vec::Vec<(&'static str, ::otttter::EventHandler)> = ::std::vec::Vec::new();
        if let Node::Element { attrs: __all, .. } = span![$($a)*] {
            for __attr in __all {
                match __attr.value {
                    ::otttter::Value::Handler(__handler) if [$($ev),*].contains(&__attr.name) => __caught.push((__attr.name, __handler)),
                    __value => __keep.push(::otttter::Attr { name: __attr.name, value: __value }),
                }
            }
        }
        (__keep, __caught)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pk_merge {
    ($node:expr, $attrs:expr) => {{
        let mut __node: Node = $node;
        if let Node::Element { attrs: __mine, .. } = &mut __node {
            for __new in $attrs {
                match __mine.iter_mut().find(|__old| __old.name == __new.name) {
                    ::core::option::Option::Some(__old) => match (__old.value.clone(), __new.value) {
                        (::otttter::Value::Handler(__first), ::otttter::Value::Handler(__second)) => {
                            __old.value = ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| {
                                __first.call(__event.clone());
                                __second.call(__event);
                            }));
                        }
                        (_, __value) => __old.value = __value,
                    },
                    ::core::option::Option::None => __mine.push(__new),
                }
            }
        }
        __node
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pk_fire {
    ($handlers:expr, $value:expr) => {
        $crate::__pk_fire!($handlers, "change", $value)
    };
    ($handlers:expr, $kind:literal, $value:expr) => {{
        let __value: ::std::string::String = ::std::string::String::from($value);
        for (__kind, __handler) in $handlers.iter() {
            if *__kind == $kind {
                __handler.call(::otttter::Event { kind: ::std::string::String::from(*__kind), value: __value.clone(), ..::core::default::Default::default() });
            }
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pk_options {
    ($list:expr, $items:expr, $on:expr, $pick:expr, $typed:expr, $auto:expr, $top:expr, $esc:expr, $ll:expr, [$($x:tt)*]) => {
        $crate::__pk_options!($list, $items, $on, $pick, $typed, $auto, $top, $esc, $ll, [$($x)*], ::core::option::Option::None)
    };
    ($list:expr, $items:expr, $on:expr, $pick:expr, $typed:expr, $auto:expr, $top:expr, $esc:expr, $ll:expr, [$($x:tt)*], $set:expr) => {{
        let __set: ::core::option::Option<(::std::vec::Vec<usize>, usize)> = $set;
        let __narrows = __set.is_some();
        let __list: ::std::string::String = $list;
        let __items: ::std::vec::Vec<$crate::kit::form::Choice> = $items;
        let __typed: &str = $typed;
        let __ll: &$crate::kit::form::ListLook = $ll;
        let __on = $on;
        let __pick = $pick;
        let __esc = $esc;
        let __top: ::core::option::Option<::std::string::String> = $top;
        let __shown: ::std::vec::Vec<bool> = $crate::kit::form::shown(&__items, __typed);
        let __ids: ::std::rc::Rc<::std::vec::Vec<::std::string::String>> = ::std::rc::Rc::new(
            (0..__items.len()).filter(|__at| __shown[*__at]).map(|__at| ::std::format!("{}-{}", __list, __at)).collect(),
        );
        let __texts: ::std::rc::Rc<::std::vec::Vec<::std::string::String>> = ::std::rc::Rc::new(
            __items.iter().enumerate().filter(|(__at, _)| __shown[*__at]).map(|(_, __c)| __c.text.clone()).collect(),
        );
        let __auto_at: ::core::option::Option<usize> = if $auto {
            __items.iter().enumerate().find(|(__at, __c)| __shown[*__at] && __on(&__c.value)).map(|(__at, _)| __at)
                .or_else(|| (0..__items.len()).find(|__at| __shown[*__at]))
        } else {
            ::core::option::Option::None
        };
        let mut __rows: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let mut __bucket: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let mut __bucket_shown = false;
        let mut __group: ::core::option::Option<::std::string::String> = ::core::option::Option::None;
        let mut __groups = 0usize;
        let mut __pos = 0usize;
        for (__at, __c) in __items.into_iter().enumerate() {
            if __c.group != __group {
                let __done = ::std::mem::take(&mut __bucket);
                if !__done.is_empty() {
                    match __group.take() {
                        ::core::option::Option::Some(__name) => {
                            let __head = ::std::format!("{}-g{}", __list, __groups);
                            __groups += 1;
                            __rows.push(div![class: __ll.group, role: "group", aria-labelledby: __head.clone(), hidden: !__bucket_shown,
                                div![class: __ll.head, id: __head, role: "presentation", __name], __done]);
                        }
                        ::core::option::Option::None => __rows.extend(__done),
                    }
                }
                __bucket_shown = false;
                __group = __c.group.clone();
            }
            let __show = __shown[__at];
            __bucket_shown |= __show;
            let __me = __pos;
            if __show {
                __pos += 1;
            }
            let __value = __c.value.clone();
            let __picked: bool = __on(&__c.value);
            let __click = __pick.clone();
            let __key_esc = __esc.clone();
            let (__key_ids, __key_texts, __key_top) = (__ids.clone(), __texts.clone(), __top.clone());
            let __text: Node = match $crate::kit::form::found(&__c.text, __typed) {
                ::core::option::Option::Some((__from, __to)) => Node::from(::std::vec![
                    Node::from(__c.text[..__from].to_string()),
                    mark![class: __ll.mark.clone(), __c.text[__from..__to].to_string()],
                    Node::from(__c.text[__to..].to_string()),
                ]),
                ::core::option::Option::None => Node::from(__c.text.clone()),
            };
            __bucket.push(button![
                class: __ll.option.clone(), "type": "button", id: ::std::format!("{}-{}", __list, __at), role: "option", "tabindex": "-1",
                aria-selected: __picked.to_string(), hidden: !__show, autofocus: __auto_at == ::core::option::Option::Some(__at), data-value: __c.value.clone(),
                aria-setsize: __set.as_ref().map(|(_, __size)| *__size), aria-posinset: __set.as_ref().map(|(__places, _)| __places[__at]),
                $($x)*
                onclick: move || __click(__value.clone()),
                onkeydown: move |__e: Event| {
                    if __e.key == "Escape" {
                        __key_esc();
                        return;
                    }
                    if __narrows && !__e.ctrl && !__e.meta && !__e.alt && $crate::kit::form::one_letter(&__e.key) {
                        if let ::core::option::Option::Some(__up) = &__key_top {
                            page::focus(__up)
                        }
                        return;
                    }
                    match $crate::kit::form::step(&__key_texts, __me, &__e.key) {
                        ::core::option::Option::Some(::core::option::Option::Some(__next)) => page::focus(&__key_ids[__next]),
                        ::core::option::Option::Some(::core::option::Option::None) => {
                            if let ::core::option::Option::Some(__up) = &__key_top {
                                page::focus(__up)
                            }
                        }
                        ::core::option::Option::None => {}
                    }
                },
                $crate::__icon!(__c.icon, __ll.icon),
                span![class: "grid min-w-0 flex-1", span![class: "truncate", __text], __c.hint.map(|__hint| span![class: __ll.hint, __hint])],
                span![class: __ll.check.clone(), aria-hidden: "true", markup($crate::icons::check().stroke_width(2.5).to_string())],
            ]);
        }
        let __done = ::std::mem::take(&mut __bucket);
        if !__done.is_empty() {
            match __group.take() {
                ::core::option::Option::Some(__name) => {
                    let __head = ::std::format!("{}-g{}", __list, __groups);
                    __rows.push(div![class: __ll.group, role: "group", aria-labelledby: __head.clone(), hidden: !__bucket_shown,
                        div![class: __ll.head, id: __head, role: "presentation", __name], __done]);
                }
                ::core::option::Option::None => __rows.extend(__done),
            }
        }
        (__rows, __pos)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pk_message {
    ($p:ident, $hint_id:expr) => {
        $crate::__message!($p, $hint_id, $crate::kit::field::MESSAGE)
    };
}

pub use crate::kit::choose::Selectbox;

pub use crate::kit::many::{toggle_value, Multiselect};

pub const CHIP_X_CLASS: &str = "grid size-5 shrink-0 cursor-pointer place-items-center rounded-[0.3rem] text-stone-500 transition hover:bg-stone-900/10 hover:text-stone-900 focus-visible:outline-2 focus-visible:outline-current disabled:cursor-not-allowed dark:text-stone-400 dark:hover:bg-white/15 dark:hover:text-white [&_svg]:size-3!";

