use super::blocks::Block;
use std::collections::HashMap;

pub const REACH: usize = 2000;
const SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];
const ENTITIES: [(&str, &str); 36] = [
    ("amp", "&"),
    ("lt", "<"),
    ("gt", ">"),
    ("quot", "\""),
    ("apos", "'"),
    ("nbsp", "\u{a0}"),
    ("copy", "©"),
    ("reg", "®"),
    ("trade", "™"),
    ("hellip", "…"),
    ("mdash", "—"),
    ("ndash", "–"),
    ("lsquo", "‘"),
    ("rsquo", "’"),
    ("ldquo", "“"),
    ("rdquo", "”"),
    ("laquo", "«"),
    ("raquo", "»"),
    ("bull", "•"),
    ("middot", "·"),
    ("times", "×"),
    ("divide", "÷"),
    ("plusmn", "±"),
    ("deg", "°"),
    ("para", "¶"),
    ("sect", "§"),
    ("euro", "€"),
    ("pound", "£"),
    ("yen", "¥"),
    ("cent", "¢"),
    ("larr", "←"),
    ("rarr", "→"),
    ("uarr", "↑"),
    ("darr", "↓"),
    ("frac12", "½"),
    ("infin", "∞"),
];

#[derive(Debug, Default)]
pub struct Refs {
    pub links: HashMap<String, (String, Option<String>)>,
    pub notes: HashMap<String, Vec<Block>>,
}

pub fn normal(label: &str) -> String {
    label.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

pub fn safe(url: &str) -> Option<String> {
    let url: String = url.trim().chars().filter(|c| !c.is_control()).map(|c| if c == ' ' { "%20".to_string() } else { c.to_string() }).collect();
    let head = url.split(['/', '?', '#']).next().unwrap_or_default();
    match head.split_once(':') {
        Some((scheme, _)) if !SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) => None,
        _ => Some(url),
    }
}

pub fn entity(text: &str) -> Option<(String, usize)> {
    let end = text.bytes().take(34).position(|byte| byte == b';')?;
    let name = text.get(1..end)?;
    let said = match name.strip_prefix('#') {
        Some(code) => {
            let value = match code.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => code.parse().ok()?,
            };
            char::from_u32(value).filter(|c| !c.is_control() || c.is_whitespace()).unwrap_or('\u{fffd}').to_string()
        }
        None => ENTITIES.iter().find(|(known, _)| *known == name)?.1.to_string(),
    };
    Some((said, end + 1))
}

fn loose(text: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if c == '\\' && text[at + 1..].starts_with(|next: char| next.is_ascii_punctuation()) {
            out.push_str(&text[at + 1..at + 2]);
            at += 2;
        } else if let Some((said, size)) = (c == '&').then(|| entity(&text[at..])).flatten() {
            out.push_str(&said);
            at += size;
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

pub fn place(text: &str) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    if bytes.first() == Some(&b'<') {
        let size = bytes.iter().skip(1).take(REACH).position(|byte| matches!(byte, b'>' | b'<' | b'\n'))? + 1;
        return (bytes[size] == b'>').then(|| (loose(&text[1..size]), size + 1));
    }
    let mut deep = 0;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' if bytes.get(at + 1).is_some_and(u8::is_ascii_punctuation) => at += 1,
            b'(' => deep += 1,
            b')' if deep == 0 => break,
            b')' => deep -= 1,
            byte if byte.is_ascii_whitespace() => break,
            _ => {}
        }
        at += 1;
        if deep > 32 || at > REACH * 4 {
            return None;
        }
    }
    (deep == 0).then(|| (loose(&text[..at]), at))
}

pub fn title(text: &str) -> Option<(String, usize)> {
    let shut = match text.as_bytes().first()? {
        b'"' => b'"',
        b'\'' => b'\'',
        b'(' => b')',
        _ => return None,
    };
    let bytes = text.as_bytes();
    let mut at = 1;
    while at < bytes.len() && at < REACH {
        if bytes[at] == b'\\' {
            at += 1;
        } else if bytes[at] == shut {
            return Some((loose(&text[1..at]), at + 1));
        }
        at += 1;
    }
    None
}

pub fn target(text: &str) -> Option<(String, Option<String>, usize)> {
    let gap = |at: usize| text[at..].bytes().take_while(u8::is_ascii_whitespace).count();
    let mut at = 1 + gap(1);
    let (to, size) = place(&text[at..])?;
    at += size;
    let space = gap(at);
    at += space;
    let mut named = None;
    if space > 0 && !text[at..].starts_with(')') {
        let (words, size) = title(&text[at..])?;
        named = Some(words);
        at += size;
        at += gap(at);
    }
    text[at..].starts_with(')').then_some((to, named, at + 1))
}
