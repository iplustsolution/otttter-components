use crate::{Color, Look, Num, Visual};

pub fn still(classes: &str) -> String {
    classes.split_whitespace().filter(|class| !(class.contains("hover:") || class.contains("active:"))).collect::<Vec<_>>().join(" ")
}

pub fn default_icon(color: Color) -> Visual {
    Visual::from(match color {
        Color::Success | Color::Emerald | Color::Green | Color::Teal | Color::Lime => crate::icons::circle_check(),
        Color::Warning | Color::Amber | Color::Yellow | Color::Orange => crate::icons::triangle_exclamation_point(),
        Color::Danger | Color::Red | Color::Rose => crate::icons::circle_x(),
        Color::Primary => crate::icons::lightbulb(),
        _ => crate::icons::info(),
    })
}

pub fn urgent(color: Color) -> bool {
    matches!(color, Color::Danger | Color::Warning | Color::Red | Color::Amber | Color::Rose)
}

pub fn percent(value: Option<Num>, max: Option<Num>) -> f64 {
    let max = max.map_or(100.0, Num::get);
    if max <= 0.0 {
        return 0.0;
    }
    (value.map_or(0.0, Num::get) / max * 100.0).clamp(0.0, 100.0)
}

pub const CLOSE: &str = "relative -m-1 ml-auto grid size-8 shrink-0 cursor-pointer place-items-center rounded-lg opacity-60 transition hover:bg-current/10 hover:opacity-100 focus-visible:outline-2 focus-visible:outline-current has-[:focus-visible]:opacity-100 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-current [&_svg]:size-4";
pub const CLOSES: &str = "has-[>label>[data-close]:checked]:hidden";
pub const CLOSE_BOX: &str = "peer sr-only";

pub fn trigger_class() -> String {
    crate::kit::button::classes(&Look::default(), false, false)
}

#[doc(hidden)]
#[macro_export]
macro_rules! __arm {
    ($node:expr; $($attr:tt)*) => {{
        let mut __node: Node = $node;
        let __is_button = ::core::matches!(&__node, Node::Element { tag, .. } if tag.eq_ignore_ascii_case("button"));
        if __is_button {
            if let (Node::Element { attrs: __mine, .. }, Node::Element { attrs: __more, .. }) = (&mut __node, button![$($attr)*]) {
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
                        (_, __new) => __mine.push(__new),
                    }
                }
            }
            __node
        } else {
            button![class: $crate::kit::feedback::trigger_class(), "type": "button", $($attr)* __node]
        }
    }};
}
