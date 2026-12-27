pub fn tw(base: &str, yours: Option<&str>) -> String {
    let yours = match yours.map(str::trim) {
        Some(yours) if !yours.is_empty() => yours,
        _ => return base.split_whitespace().collect::<Vec<_>>().join(" "),
    };
    let wanted: Vec<(String, Group)> = yours.split_whitespace().filter_map(|class| key(class).map(|(variants, group)| (variants.to_string(), group))).collect();
    let mut out: Vec<&str> = base
        .split_whitespace()
        .filter(|class| {
            let Some((variants, group)) = key(class) else { return true };
            !wanted.iter().any(|(theirs, over)| covers(over, &group) && (theirs == variants || (theirs.is_empty() && variants == "dark:")))
        })
        .collect();
    out.extend(yours.split_whitespace());
    out.join(" ")
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Group {
    name: &'static str,
    side: &'static str,
}

fn covers(over: &Group, under: &Group) -> bool {
    if over.name != under.name {
        return over.name == "size" && (under.name == "w" || under.name == "h");
    }
    over.side.is_empty() || over.side == under.side || (over.side.len() == 1 && under.side.contains(over.side)) || sides_of(over.side).contains(&under.side)
}

fn sides_of(side: &str) -> &'static [&'static str] {
    match side {
        "x" => &["l", "r", "s", "e", "tl", "tr", "bl", "br"],
        "y" => &["t", "b", "tl", "tr", "bl", "br"],
        "t" => &["tl", "tr"],
        "b" => &["bl", "br"],
        "l" => &["tl", "bl"],
        "r" => &["tr", "br"],
        _ => &[],
    }
}

fn key(class: &str) -> Option<(&str, Group)> {
    let mut depth = 0i32;
    let mut cut = 0;
    for (at, c) in class.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => cut = at + 1,
            _ => {}
        }
    }
    let (variants, utility) = class.split_at(cut);
    let utility = utility.trim_start_matches('!').trim_end_matches('!');
    let utility = utility.strip_prefix('-').unwrap_or(utility);
    group(utility).map(|group| (variants, group))
}

const COLORS: [&str; 26] = [
    "slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "blue",
    "indigo", "violet", "purple", "fuchsia", "pink", "rose", "black", "white", "transparent", "current",
];

fn is_color(value: &str) -> bool {
    let value = value.split('/').next().unwrap_or(value);
    if let Some(inner) = value.strip_prefix('[').and_then(|value| value.strip_suffix(']')) {
        return inner.starts_with('#') || inner.starts_with("rgb") || inner.starts_with("hsl") || inner.starts_with("oklch") || inner.starts_with("color:") || inner.starts_with("var(");
    }
    if let Some(inner) = value.strip_prefix('(') {
        return inner.starts_with("--") || inner.starts_with("color:");
    }
    value == "inherit" || COLORS.iter().any(|name| value == *name || value.strip_prefix(name).is_some_and(|rest| rest.starts_with('-')))
}

fn is_size_word(value: &str) -> bool {
    matches!(value, "xs" | "sm" | "base" | "md" | "lg" | "xl" | "2xl" | "3xl" | "4xl" | "5xl" | "6xl" | "7xl" | "8xl" | "9xl" | "2xs" | "none" | "inner")
}

fn is_length(value: &str) -> bool {
    value.is_empty()
        || value.chars().next().is_some_and(|c| c.is_ascii_digit())
        || value.starts_with("[length:")
        || value.starts_with('[') && value.ends_with(']') && (value.contains("px") || value.contains("rem") || value.contains("em") || value.chars().nth(1).is_some_and(|c| c.is_ascii_digit()))
}

fn g(name: &'static str) -> Option<Group> {
    Some(Group { name, side: "" })
}

fn sided(name: &'static str, side: &'static str) -> Option<Group> {
    Some(Group { name, side })
}

fn split<'a>(utility: &'a str, prefix: &str) -> Option<&'a str> {
    if utility == prefix {
        Some("")
    } else {
        utility.strip_prefix(prefix).and_then(|rest| rest.strip_prefix('-'))
    }
}

fn side(code: &str) -> Option<&'static str> {
    Some(match code {
        "" => "",
        "x" => "x",
        "y" => "y",
        "t" => "t",
        "r" => "r",
        "b" => "b",
        "l" => "l",
        "s" => "s",
        "e" => "e",
        "tl" => "tl",
        "tr" => "tr",
        "br" => "br",
        "bl" => "bl",
        "ss" => "ss",
        "se" => "se",
        "es" => "es",
        "ee" => "ee",
        _ => return None,
    })
}

fn group(u: &str) -> Option<Group> {
    const DISPLAY: [&str; 13] = ["block", "inline-block", "inline", "flex", "inline-flex", "grid", "inline-grid", "hidden", "table", "contents", "flow-root", "list-item", "table-cell"];
    const POSITION: [&str; 5] = ["static", "fixed", "absolute", "relative", "sticky"];
    if DISPLAY.contains(&u) {
        return g("display");
    }
    if POSITION.contains(&u) {
        return g("position");
    }
    match u {
        "visible" | "invisible" | "collapse" => return g("visibility"),
        "truncate" | "text-ellipsis" | "text-clip" => return g("text-overflow"),
        "uppercase" | "lowercase" | "capitalize" | "normal-case" => return g("text-transform"),
        "italic" | "not-italic" => return g("font-style"),
        "underline" | "overline" | "line-through" | "no-underline" => return g("text-decoration"),
        "sr-only" | "not-sr-only" => return g("sr"),
        "grow" | "grow-0" => return g("grow"),
        "shrink" | "shrink-0" => return g("shrink"),
        "border-solid" | "border-dashed" | "border-dotted" | "border-double" | "border-hidden" | "border-none" => return g("border-style"),
        "antialiased" | "subpixel-antialiased" => return g("smoothing"),
        _ => {}
    }
    for (letter, name) in [("p", "padding"), ("m", "margin")] {
        if let Some(rest) = u.strip_prefix(letter) {
            if let Some((code, _)) = rest.split_once('-') {
                if let Some(side) = side(code) {
                    if code.len() <= 1 {
                        return sided(name, side);
                    }
                }
            }
        }
    }
    if let Some(rest) = u.strip_prefix("rounded") {
        let rest = rest.strip_prefix('-').unwrap_or(rest);
        let (code, value) = rest.split_once('-').unwrap_or((rest, ""));
        return match side(code) {
            Some(side) if !code.is_empty() && (value.is_empty() || is_size_word(value) || value == "full" || value.starts_with('[')) => sided("rounded", side),
            _ => g("rounded"),
        };
    }
    if let Some(value) = split(u, "border") {
        if value.is_empty() || is_length(value) {
            return g("border-width");
        }
        let (code, rest) = value.split_once('-').unwrap_or((value, ""));
        if let Some(side) = side(code).filter(|side| !side.is_empty() && code.len() <= 1) {
            return if rest.is_empty() || is_length(rest) { sided("border-width", side) } else if is_color(rest) { sided("border-color", side) } else { None };
        }
        if is_color(value) {
            return g("border-color");
        }
        return match value {
            "collapse" | "separate" => g("border-collapse"),
            _ => None,
        };
    }
    if let Some(value) = split(u, "text") {
        return match value {
            "left" | "center" | "right" | "justify" | "start" | "end" => g("text-align"),
            "wrap" | "nowrap" | "balance" | "pretty" => g("text-wrap"),
            _ if is_size_word(value) || value.starts_with("[length:") || (value.starts_with('[') && is_length(value)) => g("font-size"),
            _ if is_color(value) => g("text-color"),
            _ => None,
        };
    }
    if let Some(value) = split(u, "bg") {
        if is_color(value) {
            return g("bg-color");
        }
        if value.starts_with("gradient") || value.starts_with("linear") || value.starts_with("radial") || value.starts_with("conic") || value == "none" || value.starts_with("[url") || value.starts_with("[image:") {
            return g("bg-image");
        }
        return match value {
            "cover" | "contain" | "auto" => g("bg-size"),
            "center" | "top" | "bottom" | "left" | "right" | "left-top" | "right-top" | "left-bottom" | "right-bottom" => g("bg-position"),
            "repeat" | "no-repeat" | "repeat-x" | "repeat-y" | "repeat-round" | "repeat-space" => g("bg-repeat"),
            "fixed" | "local" | "scroll" => g("bg-attachment"),
            _ if value.starts_with("clip") => g("bg-clip"),
            _ => None,
        };
    }
    for (prefix, color, position) in [("from", "from-color", "from-position"), ("via", "via-color", "via-position"), ("to", "to-color", "to-position")] {
        if let Some(value) = split(u, prefix) {
            if !value.is_empty() {
                return if is_color(value) { g(color) } else { g(position) };
            }
        }
    }
    if let Some(value) = split(u, "font") {
        return match value {
            "thin" | "extralight" | "light" | "normal" | "medium" | "semibold" | "bold" | "extrabold" | "black" => g("font-weight"),
            _ => g("font-family"),
        };
    }
    if let Some(value) = split(u, "ring") {
        if let Some(offset) = split(value, "offset") {
            return if is_color(offset) { g("ring-offset-color") } else { g("ring-offset-width") };
        }
        return if value.is_empty() || is_length(value) || value == "inset" { g("ring-width") } else if is_color(value) { g("ring-color") } else { None };
    }
    if let Some(value) = split(u, "outline") {
        if let Some(offset) = split(value, "offset") {
            let _ = offset;
            return g("outline-offset");
        }
        return match value {
            "" | "none" | "hidden" | "dashed" | "dotted" | "double" | "solid" => g("outline-style"),
            _ if is_length(value) => g("outline-width"),
            _ if is_color(value) => g("outline-color"),
            _ => None,
        };
    }
    for (prefix, width, color) in [("divide-x", "divide-x", "divide-color"), ("divide-y", "divide-y", "divide-color"), ("stroke", "stroke-width", "stroke"), ("decoration", "decoration-thickness", "decoration-color")] {
        if let Some(value) = split(u, prefix) {
            return if is_color(value) { g(color) } else if value.is_empty() || is_length(value) { g(width) } else { None };
        }
    }
    if let Some(value) = split(u, "divide") {
        return if is_color(value) { g("divide-color") } else { None };
    }
    for (prefix, size, color) in [("shadow", "shadow", "shadow-color"), ("inset-shadow", "inset-shadow", "inset-shadow-color"), ("drop-shadow", "drop-shadow", "drop-shadow-color"), ("text-shadow", "text-shadow", "text-shadow-color")] {
        if let Some(value) = split(u, prefix) {
            return if value.is_empty() || is_size_word(value) || value.starts_with('[') && !is_color(value) { g(size) } else if is_color(value) { g(color) } else { None };
        }
    }
    if let Some(value) = split(u, "flex") {
        return match value {
            "row" | "row-reverse" | "col" | "col-reverse" => g("flex-direction"),
            "wrap" | "wrap-reverse" | "nowrap" => g("flex-wrap"),
            _ => g("flex"),
        };
    }
    if let Some(value) = split(u, "gap") {
        return match value.split_once('-') {
            Some(("x", _)) => sided("gap", "x"),
            Some(("y", _)) => sided("gap", "y"),
            _ => g("gap"),
        };
    }
    if let Some(value) = split(u, "inset") {
        return match value.split_once('-') {
            Some(("x", _)) => sided("inset", "x"),
            Some(("y", _)) => sided("inset", "y"),
            _ => g("inset"),
        };
    }
    for (prefix, side) in [("top", "t"), ("bottom", "b"), ("left", "l"), ("right", "r"), ("start", "s"), ("end", "e")] {
        if split(u, prefix).is_some_and(|value| !value.is_empty()) {
            return sided("inset", side);
        }
    }
    for prefix in ["overflow-x", "overflow-y"] {
        if split(u, prefix).is_some() {
            return sided("overflow", if prefix.ends_with('x') { "x" } else { "y" });
        }
    }
    const ONE: [&str; 82] = [
        "min-w", "max-w", "min-h", "max-h", "size", "w", "h", "z", "opacity", "order", "basis", "grid-cols", "grid-rows", "col-span", "col-start", "col-end",
        "row-span", "row-start", "row-end", "col", "row", "justify-items", "justify-self", "justify", "items", "content", "self", "place-content", "place-items",
        "place-self", "leading", "tracking", "whitespace", "break", "line-clamp", "list", "cursor", "select", "pointer-events", "resize", "overflow", "overscroll",
        "object", "aspect", "columns", "transition", "duration", "ease", "delay", "animate", "scale-x", "scale-y", "scale", "rotate", "translate-x", "translate-y",
        "skew-x", "skew-y", "origin", "blur", "backdrop-blur", "brightness", "contrast", "grayscale", "saturate", "sepia", "invert", "hue-rotate", "fill", "accent",
        "caret", "space-x", "space-y", "float", "clear", "box", "isolation", "mix-blend", "will-change", "appearance", "underline-offset", "indent",
    ];
    for prefix in ONE {
        if split(u, prefix).is_some() {
            return Some(Group { name: prefix, side: "" });
        }
    }
    None
}
