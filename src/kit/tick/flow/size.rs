const LETTER: f64 = 7.6;
const COLUMN: f64 = 280.0;
const LINE: f64 = 22.0;
const PICTURE: (f64, f64) = (160.0, 180.0);
const SCALES: [(&str, f64); 13] = [
    ("text-xs", 0.8),
    ("text-sm", 0.88),
    ("text-base", 1.0),
    ("text-lg", 1.12),
    ("text-xl", 1.25),
    ("text-2xl", 1.5),
    ("text-3xl", 1.88),
    ("text-4xl", 2.25),
    ("text-5xl", 3.0),
    ("text-6xl", 3.75),
    ("text-7xl", 4.5),
    ("text-8xl", 6.0),
    ("text-9xl", 8.0),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub wide: f64,
    pub tall: f64,
}

fn close(tag: &str) -> usize {
    let mut quoted = None;
    for (at, letter) in tag.char_indices() {
        match (quoted, letter) {
            (None, '>') => return at,
            (None, '"' | '\'') => quoted = Some(letter),
            (Some(open), _) if open == letter => quoted = None,
            _ => {}
        }
    }
    tag.len()
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    tag.get(from..)?.split('"').next()
}

fn length(text: &str) -> Option<f64> {
    match text.strip_prefix('[').and_then(|text| text.strip_suffix(']')) {
        Some(text) => {
            let number = |unit: &str| text.strip_suffix(unit).and_then(|text| text.parse::<f64>().ok());
            number("px").or_else(|| number("rem").map(|rem| rem * 16.0))
        }
        None => text.parse::<f64>().ok().map(|steps| steps * 4.0),
    }
}

pub fn given(class: &str, side: &str, inner: bool) -> Option<f64> {
    let sizes = class.split_whitespace().filter(|word| word.starts_with("[&") == inner && !word.contains("svg")).filter_map(|word| {
        let word = word.rsplit(':').next()?;
        length(word.strip_prefix(side).or_else(|| word.strip_prefix("size-"))?)
    });
    sizes.fold(None, |most: Option<f64>, size| Some(most.map_or(size, |most| most.max(size))))
}

pub fn scale(class: &str) -> Option<f64> {
    class.split_whitespace().rev().find_map(|word| SCALES.iter().find(|(name, _)| *name == word)).map(|(_, scale)| *scale)
}

fn past<'a>(rest: &'a str, name: &str) -> &'a str {
    let (open, shut) = (format!("<{name}"), format!("</{name}"));
    let (mut deep, mut rest) = (1, rest);
    while let Some(at) = rest.find(&shut) {
        deep += rest[..at].match_indices(&open).filter(|(from, _)| rest[from + open.len()..].starts_with([' ', '>'])).count();
        deep -= 1;
        rest = &rest[at + shut.len()..];
        rest = rest.find('>').map_or("", |end| &rest[end + 1..]);
        if deep == 0 {
            return rest;
        }
    }
    ""
}

fn letters(text: &str) -> f64 {
    let mut entity = false;
    let mut long = 0.0;
    for letter in text.chars() {
        match letter {
            '&' => entity = true,
            ';' if entity => {
                entity = false;
                long += 1.0;
            }
            _ if entity || letter.is_control() => {}
            _ if letter as u32 >= 0x2e80 => long += 1.9,
            _ => long += 1.0,
        }
    }
    long
}

pub fn measure(html: &str) -> Room {
    let (mut wide, mut tall, mut text) = (0.0, 0.0_f64, 0.0);
    let mut stacked = false;
    let mut grown = 1.0;
    let mut rest = html;
    while !rest.is_empty() {
        let Some(after) = rest.strip_prefix('<') else {
            let end = rest.find('<').unwrap_or(rest.len());
            text += letters(rest[..end].trim_matches('\n')) * LETTER * grown;
            rest = &rest[end..];
            continue;
        };
        let end = close(after);
        let tag = &after[..end];
        rest = after.get(end + 1..).unwrap_or_default();
        if tag.starts_with(['/', '!']) {
            continue;
        }
        let name = tag.split([' ', '/', '\n']).next().unwrap_or_default();
        let class = attr(tag, "class").unwrap_or_default();
        let (own, high) = (given(class, "w-", false), given(class, "h-", false));
        grown = scale(class).unwrap_or(grown);
        match name {
            "style" | "script" | "template" => rest = past(rest, name),
            "svg" => {
                wide += own.unwrap_or(20.0);
                tall = tall.max(high.unwrap_or(20.0));
                rest = past(rest, name);
            }
            "img" | "video" => {
                let number = |name: &str| attr(tag, name).and_then(|size| size.parse::<f64>().ok()).filter(|size| *size > 0.0);
                let ratio = number("width").zip(number("height")).map(|(wide, tall)| wide / tall);
                let shown = match (own, high, ratio) {
                    (Some(own), _, _) => own,
                    (None, Some(high), Some(ratio)) => high * ratio,
                    _ => PICTURE.0,
                };
                wide += shown;
                tall += high.unwrap_or_else(|| ratio.map_or(PICTURE.1, |ratio| shown / ratio));
            }
            _ if own.is_some() && !tag.ends_with('/') && name != "input" => {
                let own = own.unwrap_or_default();
                let inner = past(rest, name);
                let inside = measure(&rest[..rest.len() - inner.len()]);
                wide += own;
                tall = tall.max(high.unwrap_or_else(|| inside.tall * (inside.wide / own).max(1.0)));
                rest = inner;
            }
            _ => {
                stacked |= matches!(name, "p" | "h1" | "h2" | "h3" | "h4" | "figure" | "blockquote" | "article" | "ul" | "dl");
                if class.split_whitespace().any(|word| word.starts_with("px-") || word.starts_with("p-")) {
                    wide += 18.0;
                    tall += 18.0;
                }
            }
        }
    }
    let lines = (text / COLUMN).ceil();
    if stacked {
        Room { wide: (wide + text).clamp(1.0, COLUMN.max(wide)), tall: tall + lines * LINE + LINE }
    } else {
        Room { wide: (wide + text).max(1.0), tall: tall.max(18.0) + lines.max(1.0) * 4.0 }
    }
}
