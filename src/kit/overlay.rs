use crate::kit::button::classes as button_classes;
use crate::{Color, Look, Variant};

pub const PLAIN_TRIGGER: &str = "inline-flex max-w-full cursor-pointer appearance-none items-center rounded-lg border-0 bg-transparent p-0 text-inherit focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Center,
    Start,
    End,
}

pub fn place(look: &Look, side: Side, align: Align) -> (Side, Align) {
    let side = if look.has("top") {
        Side::Top
    } else if look.has("bottom") {
        Side::Bottom
    } else if look.has("left") {
        Side::Left
    } else if look.has("right") {
        Side::Right
    } else {
        side
    };
    let align = if look.has("start") {
        Align::Start
    } else if look.has("end") {
        Align::End
    } else if look.has("center") {
        Align::Center
    } else {
        align
    };
    (side, align)
}

pub fn anchored(side: Side, align: Align) -> &'static str {
    match (side, align) {
        (Side::Bottom, Align::Center) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mt-2 supports-[anchor-scope:all]:[position-area:bottom] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block] origin-top",
        (Side::Bottom, Align::Start) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mt-2 supports-[anchor-scope:all]:[position-area:bottom_span-right] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block,flip-inline] origin-top-left",
        (Side::Bottom, Align::End) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mt-2 supports-[anchor-scope:all]:[position-area:bottom_span-left] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block,flip-inline] origin-top-right",
        (Side::Top, Align::Center) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mb-2 supports-[anchor-scope:all]:[position-area:top] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block] origin-bottom",
        (Side::Top, Align::Start) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mb-2 supports-[anchor-scope:all]:[position-area:top_span-right] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block,flip-inline] origin-bottom-left",
        (Side::Top, Align::End) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mb-2 supports-[anchor-scope:all]:[position-area:top_span-left] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block,flip-inline] origin-bottom-right",
        (Side::Left, Align::Center) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mr-2 supports-[anchor-scope:all]:[position-area:left] supports-[anchor-scope:all]:[position-try-fallbacks:flip-inline] origin-right",
        (Side::Left, Align::Start) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mr-2 supports-[anchor-scope:all]:[position-area:left_span-bottom] supports-[anchor-scope:all]:[position-try-fallbacks:flip-inline] origin-top-right",
        (Side::Left, Align::End) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:mr-2 supports-[anchor-scope:all]:[position-area:left_span-top] supports-[anchor-scope:all]:[position-try-fallbacks:flip-inline] origin-bottom-right",
        (Side::Right, Align::Center) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:ml-2 supports-[anchor-scope:all]:[position-area:right] supports-[anchor-scope:all]:[position-try-fallbacks:flip-inline] origin-left",
        (Side::Right, Align::Start) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:ml-2 supports-[anchor-scope:all]:[position-area:right_span-bottom] supports-[anchor-scope:all]:[position-try-fallbacks:flip-inline] origin-top-left",
        (Side::Right, Align::End) => "supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:ml-2 supports-[anchor-scope:all]:[position-area:right_span-top] supports-[anchor-scope:all]:[position-try-fallbacks:flip-inline] origin-bottom-left",
    }
}

pub fn hanging(side: Side, align: Align) -> &'static str {
    match (side, align) {
        (Side::Bottom, Align::Center) => "top-full left-1/2 mt-2 -translate-x-1/2 origin-top",
        (Side::Bottom, Align::Start) => "top-full left-0 mt-2 origin-top-left",
        (Side::Bottom, Align::End) => "top-full right-0 mt-2 origin-top-right",
        (Side::Top, Align::Center) => "bottom-full left-1/2 mb-2 -translate-x-1/2 origin-bottom",
        (Side::Top, Align::Start) => "bottom-full left-0 mb-2 origin-bottom-left",
        (Side::Top, Align::End) => "bottom-full right-0 mb-2 origin-bottom-right",
        (Side::Left, Align::Center) => "right-full top-1/2 mr-2 -translate-y-1/2 origin-right",
        (Side::Left, Align::Start) => "right-full top-0 mr-2 origin-top-right",
        (Side::Left, Align::End) => "right-full bottom-0 mr-2 origin-bottom-right",
        (Side::Right, Align::Center) => "left-full top-1/2 ml-2 -translate-y-1/2 origin-left",
        (Side::Right, Align::Start) => "left-full top-0 ml-2 origin-top-left",
        (Side::Right, Align::End) => "left-full bottom-0 ml-2 origin-bottom-left",
    }
}

pub fn button_look(look: &Look, color: Option<Color>, variant: Variant, yours: Option<&str>) -> String {
    let made = Look { color: color.or(look.color), variant: Some(look.variant.unwrap_or(variant)), size: look.size, sized: look.sized, radius: look.radius, class: yours.map(str::to_string), ..Look::default() };
    button_classes(&made, false, false)
}

pub fn matches(label: &str, query: &str) -> bool {
    let label = label.to_lowercase();
    query.split_whitespace().all(|word| label.contains(&word.to_lowercase()))
}

#[doc(hidden)]
#[macro_export]
macro_rules! __aim {
    ($node:expr, $class:expr, [$($t:tt)*]) => {{
        match $node {
            Node::Element { tag: "button", mut attrs, children } => {
                if let Node::Element { attrs: __more, .. } = button![$($t)*] {
                    for __attr in __more {
                        if !attrs.iter().any(|__have| __have.name == __attr.name) {
                            attrs.push(__attr);
                        }
                    }
                }
                Node::Element { tag: "button", attrs, children }
            }
            __other => button![class: $class, "type": "button", $($t)* __other],
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __attach {
    ($node:expr, [$($t:tt)*]) => {{
        match $node {
            Node::Element { tag, mut attrs, children } => {
                if let Node::Element { attrs: __more, .. } = span![$($t)*] {
                    for __attr in __more {
                        if !attrs.iter().any(|__have| __have.name == __attr.name) {
                            attrs.push(__attr);
                        }
                    }
                }
                Node::Element { tag, attrs, children }
            }
            __other => __other,
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __patch {
    ($node:expr, [$($t:tt)*]) => {{
        fn __walk(node: Node, tpl: &Node) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    let children = children.into_iter().map(|child| __walk(child, tpl)).collect();
                    if attrs.iter().any(|attr| attr.name == "data-close" || attr.name == "data-item") {
                        attrs.retain(|attr| attr.name != "data-close" && attr.name != "data-item");
                        if let Node::Element { attrs: more, .. } = tpl {
                            for attr in more {
                                if !attrs.iter().any(|have| have.name == attr.name) {
                                    attrs.push(::core::clone::Clone::clone(attr));
                                }
                            }
                        }
                    }
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __walk(child, tpl)).collect()),
                other => other,
            }
        }
        let __tpl: Node = span![$($t)*];
        __walk(Node::from($node), &__tpl)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __roving {
    ($node:expr, $base:expr, $before:expr, $esc:expr) => {{
        fn __usable(node: &Node, off: &Node) -> bool {
            match (node, off) {
                (Node::Element { attrs, .. }, Node::Element { attrs: off, .. }) => {
                    attrs.iter().any(|attr| attr.name == "data-item") && !attrs.iter().any(|attr| off.contains(attr))
                }
                _ => false,
            }
        }
        fn __own_id(node: &Node) -> ::core::option::Option<::std::string::String> {
            let Node::Element { attrs, .. } = node else { return ::core::option::Option::None };
            let attr = attrs.iter().find(|attr| attr.name == "id")?;
            let html = Node::Element { tag: "i", attrs: ::std::vec![::core::clone::Clone::clone(attr)], children: ::std::vec::Vec::new() }.to_string();
            let text = html.split_once("id=\"")?.1.split_once('"')?.0;
            (!text.is_empty()).then(|| text.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
        }
        fn __name(node: Node, base: &str, off: &Node, ids: &mut ::std::vec::Vec<::std::string::String>) -> Node {
            let usable = __usable(&node, off);
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if usable {
                        let id = __own_id(&Node::Element { tag, attrs: ::core::clone::Clone::clone(&attrs), children: ::std::vec::Vec::new() });
                        let id = match id {
                            ::core::option::Option::Some(id) => id,
                            ::core::option::Option::None => {
                                let id = ::std::format!("{}-item-{}", base, ids.len());
                                attrs.retain(|attr| attr.name != "id");
                                if let Node::Element { attrs: more, .. } = span![id: id.clone()] {
                                    attrs.extend(more);
                                }
                                id
                            }
                        };
                        ids.push(id);
                        return Node::Element { tag, attrs, children };
                    }
                    let children = children.into_iter().map(|child| __name(child, base, off, ids)).collect();
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __name(child, base, off, ids)).collect()),
                other => other,
            }
        }
        fn __keys<F: Fn() + ::core::marker::Copy + 'static>(node: Node, off: &Node, ids: &[::std::string::String], before: &::core::option::Option<::std::string::String>, at: &mut usize, esc: F) -> Node {
            let usable = __usable(&node, off);
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if usable {
                        let count = ids.len();
                        let next = ids[(*at + 1) % count].clone();
                        let prev = match (*at, before) {
                            (0, ::core::option::Option::Some(before)) => before.clone(),
                            (0, ::core::option::Option::None) => ids[count - 1].clone(),
                            (n, _) => ids[n - 1].clone(),
                        };
                        let first = ids[0].clone();
                        let last = ids[count - 1].clone();
                        *at += 1;
                        let keys = span![onkeydown: move |__e: Event| match __e.key.as_str() {
                            "ArrowDown" => page::focus(&next),
                            "ArrowUp" => page::focus(&prev),
                            "Home" => page::focus(&first),
                            "End" => page::focus(&last),
                            "Escape" => esc(),
                            _ => {}
                        }];
                        if let Node::Element { attrs: more, .. } = keys {
                            for attr in more {
                                if !attrs.iter().any(|have| have.name == attr.name) {
                                    attrs.push(attr);
                                }
                            }
                        }
                        return Node::Element { tag, attrs, children };
                    }
                    let children = children.into_iter().map(|child| __keys(child, off, ids, before, at, esc)).collect();
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __keys(child, off, ids, before, at, esc)).collect()),
                other => other,
            }
        }
        let __off: Node = span![disabled: true, aria-disabled: "true", hidden: true];
        let __base: &str = &$base;
        let mut __ids: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        let __named = __name(Node::from($node), __base, &__off, &mut __ids);
        let __before: ::core::option::Option<::std::string::String> = $before;
        let __done = if __ids.is_empty() { __named } else { __keys(__named, &__off, &__ids, &__before, &mut 0, $esc) };
        (__done, __ids)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __now {
    ([$o:expr]) => {
        ::core::option::Option::Some(($o).get())
    };
    ([]) => {
        ::core::option::Option::None
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __either {
    ([$b:expr] $d:expr) => {
        $b
    };
    ([] $d:expr) => {
        $d
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __fill {
    ($node:expr, [$($t:tt)*]) => {{
        let mut __node: Node = $node;
        if let (Node::Element { attrs: __have, .. }, Node::Element { attrs: __more, .. }) = (&mut __node, span![$($t)*]) {
            for __new in __more.into_iter().filter(|__new| __new.rendered().is_some()) {
                if !__have.iter().any(|__old| __old.name == __new.name && __old.rendered().is_some()) {
                    __have.retain(|__old| __old.name != __new.name);
                    __have.push(__new);
                }
            }
        }
        __node
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __id_in {
    ($node:expr) => {
        match $node {
            ::core::option::Option::Some(Node::Element { attrs, .. }) => attrs.iter().find(|attr| attr.name == "id").and_then(|attr| attr.rendered()).map(|(_, id)| id),
            _ => ::core::option::Option::None,
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __asks_for_focus {
    ($nodes:expr) => {{
        fn __asks(nodes: &[Node]) -> bool {
            nodes.iter().any(|node| match node {
                Node::Element { attrs, children, .. } => attrs.iter().any(|attr| attr.name == "autofocus" && attr.rendered().is_some()) || __asks(children),
                Node::Fragment(nodes) => __asks(nodes),
                _ => false,
            })
        }
        __asks($nodes)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __anchor {
    ($p:ident $prefix:literal [$o:expr] [$($root:tt)*] $inner:expr) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with($prefix, &__uid);
        let __open = $o;
        let __shown: bool = __open.get();
        let __trigger: Node = $p.trigger.take().unwrap_or_else(|| Node::from(::std::vec::Vec::<Node>::new()));
        let __class = if ::core::matches!(__trigger, Node::Text(_)) { $p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
        let __inner: ::std::vec::Vec<Node> = $inner;
        let (__inner, __ids) = $crate::__roving!(__inner, __id.clone(), ::core::option::Option::None, move || __open.set(false));
        let (__first, __last) = (__ids.first().cloned().unwrap_or_default(), __ids.last().cloned().unwrap_or_default());
        let __trigger = $crate::__aim!(__trigger, __class, [aria-haspopup: $p.haspopup(), aria-expanded: __shown.to_string(), aria-controls: __id.clone(), onclick: move |_| __open.set(!__open.get()),
            onkeydown: move |__e: Event| match __e.key.as_str() { "ArrowDown" if !__first.is_empty() => page::focus(&__first), "ArrowUp" if !__last.is_empty() => page::focus(&__last), _ => {} },]);
        let __trigger = ::core::option::Option::Some($crate::__fill!(__trigger, [id: ::std::format!("{__id}-trigger"),]));
        let __back = $crate::__id_in!(&__trigger).unwrap_or_default();
        let __after = __back.clone();
        let __inner = $crate::__patch!(__inner, [onclick: move |_| { __open.set(false); page::focus(&__after); },]);
        let __escaped = __back.clone();
        let __panel = div![
            id: __id.clone(), role: $p.role(), class: $p.hang_classes(), data-open: __shown.to_string(), inert: !__shown,
            onkeydown: move |__e: Event| if __e.key == "Escape" { __open.set(false); page::focus(&__escaped); },
            $($root)*
            __inner,
        ];
        let __labels = $crate::__is_named!(&__panel);
        span![
            class: $p.wrap_classes(),
            __trigger,
            $crate::__fill!(__panel, [aria-labelledby: (!__labels).then_some(__back),]),
        ]
    }};
    ($p:ident $prefix:literal [] [$($root:tt)*] $inner:expr) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with($prefix, &__uid);
        let __trigger: Node = $p.trigger.take().unwrap_or_else(|| Node::from(::std::vec::Vec::<Node>::new()));
        let __class = if ::core::matches!(__trigger, Node::Text(_)) { $p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
        let __inner: ::std::vec::Vec<Node> = $inner;
        let (__inner, __ids) = $crate::__roving!(__inner, __id.clone(), ::core::option::Option::None, || {});
        let (__first, __last) = (__ids.first().cloned().unwrap_or_default(), __ids.last().cloned().unwrap_or_default());
        let __trigger = $crate::__aim!(__trigger, __class, ["popovertarget": __id.clone(), aria-haspopup: $p.haspopup(),
            onkeydown: move |__e: Event| match __e.key.as_str() { "ArrowDown" if !__first.is_empty() => page::focus(&__first), "ArrowUp" if !__last.is_empty() => page::focus(&__last), _ => {} },]);
        let __inner = $crate::__patch!(__inner, ["popovertarget": __id.clone(), "popovertargetaction": "hide",]);
        let __panel = div![id: __id.clone(), "popover": "auto", role: $p.role(), class: $p.float_classes(), $($root)* __inner];
        let __labels = $crate::__is_named!(&__panel);
        let __trigger = if __labels { __trigger } else { $crate::__fill!(__trigger, [id: ::std::format!("{__id}-trigger"),]) };
        let __trigger = ::core::option::Option::Some(__trigger);
        let __back = $crate::__id_in!(&__trigger);
        span![
            class: $p.wrap_classes(),
            __trigger,
            $crate::__fill!(__panel, [aria-labelledby: __back.filter(|_| !__labels),]),
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __is_named {
    ($node:expr) => {
        match $node {
            Node::Element { attrs, .. } => attrs.iter().any(|attr| (attr.name == "aria-label" || attr.name == "aria-labelledby") && attr.rendered().is_some()),
            _ => true,
        }
    };
}
