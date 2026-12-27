use crate::kit::ink::Ink;

const DOTS: usize = 12;
const HUSH: [&str; 11] = ["SECRET", "TOKEN", "PASSWORD", "PASSWD", "PASS", "PWD", "PRIVATE", "API_KEY", "APIKEY", "ACCESS_KEY", "CREDENTIAL"];

pub const KINDS: [&str; 10] = ["key", "hash", "uuid", "address", "coupon", "color", "link", "env", "connection", "text"];

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub ink: Ink,
    pub text: String,
    pub secret: bool,
}

fn piece(ink: Ink, text: &str) -> Piece {
    Piece { ink, text: text.into(), secret: false }
}

pub fn dots(text: &str) -> String {
    "•".repeat(text.chars().count().clamp(4, DOTS))
}

pub fn heart(text: &str) -> Option<(usize, usize)> {
    let count = text.chars().count();
    if count < 6 {
        return (count > 0).then_some((0, text.len()));
    }
    let far = text.char_indices().nth(count - 4).map_or(text.len(), |(at, _)| at);
    let near = text.char_indices().take(12).filter(|(_, c)| matches!(c, '_' | '-' | '.')).last().map_or(0, |(at, c)| at + c.len_utf8());
    if count < 12 || near >= far {
        return Some((near.min(far), text.len()));
    }
    Some((near, far))
}

pub fn password(url: &str) -> Option<(usize, usize)> {
    let start = url.find("://")? + 3;
    let end = url[start..].find(['/', '?', '#']).map_or(url.len(), |at| start + at);
    let at = start + url[start..end].rfind('@')?;
    let colon = start + url[start..at].find(':')? + 1;
    (colon < at).then_some((colon, at))
}

pub fn hushed(name: &str) -> bool {
    let name = name.trim().trim_start_matches("export ").to_ascii_uppercase();
    HUSH.iter().any(|word| name.contains(word)) || name.ends_with("_KEY") || name == "KEY"
}

pub fn cut(text: &str, keep: usize) -> Option<(String, String)> {
    let all: Vec<char> = text.chars().collect();
    let tail = keep.saturating_sub(keep / 3).clamp(2, 24);
    let keep = keep.max(2);
    if all.len() <= keep + tail + 2 {
        return None;
    }
    Some((all[..keep].iter().collect(), all[all.len() - tail..].iter().collect()))
}

pub fn paint(text: &str) -> Option<String> {
    let text = text.trim();
    let known = text.len() < 80 && text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | '(' | ')' | ',' | '.' | '%' | ' ' | '/' | '-'));
    let shape = text.starts_with('#') || ["rgb", "hsl", "oklch", "oklab", "lab(", "lch(", "color("].iter().any(|start| text.starts_with(start));
    (known && shape).then(|| text.to_string())
}

pub fn spots(line: &str, kind: &str, secrets: &[String]) -> Vec<(usize, usize)> {
    let mut all: Vec<(usize, usize)> = secrets
        .iter()
        .flat_map(|secret| secret.lines())
        .filter(|secret| !secret.trim().is_empty())
        .flat_map(|secret| line.match_indices(secret).map(|(at, found)| (at, at + found.len())))
        .collect();
    all.extend(match kind {
        "key" => heart(line),
        "connection" => password(line),
        "env" => match line.split_once('=') {
            Some((name, value)) if !name.trim_start().starts_with('#') && !value.is_empty() => {
                let from = name.len() + 1;
                if hushed(name) { Some((from, line.len())) } else { password(value).map(|(start, end)| (from + start, from + end)) }
            }
            _ => None,
        },
        _ => None,
    });
    all.sort_unstable();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (start, end) in all {
        match out.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => out.push((start, end)),
        }
    }
    out
}

pub fn blot(line: &str, spots: &[(usize, usize)]) -> String {
    let (mut out, mut at) = (String::new(), 0);
    for (start, end) in spots {
        out.push_str(&line[at..*start]);
        out.push_str(&dots(&line[*start..*end]));
        at = *end;
    }
    out + &line[at..]
}

pub fn hide(pieces: Vec<Piece>, spots: &[(usize, usize)]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut from = 0;
    for piece in pieces {
        let to = from + piece.text.len();
        let mut at = from;
        for (start, end) in spots.iter().copied().filter(|(start, end)| *start < to && *end > from) {
            let going = start < from;
            let (start, end) = (start.max(from), end.min(to));
            if start > at {
                out.push(Piece { text: piece.text[at - from..start - from].into(), ..piece.clone() });
            }
            let text = &piece.text[start - from..end - from];
            match out.last_mut().filter(|last| going && last.secret) {
                Some(last) => last.text.push_str(text),
                None => out.push(Piece { ink: Ink::Note, text: text.into(), secret: true }),
            }
            at = end;
        }
        if at < to {
            out.push(Piece { text: piece.text[at - from..].into(), ..piece });
        }
        from = to;
    }
    out
}

pub fn env(line: &str) -> Vec<Piece> {
    let start = line.trim_start();
    if start.starts_with('#') || !line.contains('=') {
        return vec![piece(if start.starts_with('#') { Ink::Note } else { Ink::Plain }, line)];
    }
    let (name, value) = line.split_once('=').unwrap_or((line, ""));
    let ink = if !value.is_empty() && value.chars().all(|c| c.is_ascii_digit() || c == '.') { Ink::Number } else { Ink::Text };
    let mut out = match name.strip_prefix("export ") {
        Some(name) => vec![piece(Ink::Name, "export "), piece(Ink::Key, name)],
        None => vec![piece(Ink::Key, name)],
    };
    out.push(piece(Ink::Mark, "="));
    if !value.is_empty() {
        out.push(piece(ink, value));
    }
    out
}

pub fn address(text: &str) -> Vec<Piece> {
    let Some((scheme, rest)) = text.split_once("://") else { return vec![piece(Ink::Plain, text)] };
    let mut out = vec![piece(Ink::Word, scheme), piece(Ink::Mark, "://")];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (front, path) = rest.split_at(end);
    let host = match front.rsplit_once('@') {
        Some((who, host)) => {
            match who.split_once(':') {
                Some((user, pass)) => out.extend([piece(Ink::Key, user), piece(Ink::Mark, ":"), piece(Ink::Text, pass)]),
                None => out.push(piece(Ink::Key, who)),
            }
            out.push(piece(Ink::Mark, "@"));
            host
        }
        None => front,
    };
    match host.rsplit_once(':').filter(|(_, port)| !port.is_empty() && port.chars().all(|c| c.is_ascii_digit())) {
        Some((host, port)) => out.extend([piece(Ink::Type, host), piece(Ink::Mark, ":"), piece(Ink::Number, port)]),
        None => out.push(piece(Ink::Type, host)),
    }
    out.push(piece(Ink::Plain, path));
    out.retain(|piece| !piece.text.is_empty());
    out
}
