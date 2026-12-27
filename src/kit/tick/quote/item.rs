#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saying {
    pub text: String,
    pub by: String,
    pub role: String,
    pub avatar: String,
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for Saying {
    fn from((text, by): (A, B)) -> Saying {
        Saying::from((text, by, "", ""))
    }
}

impl<A: Into<String>, B: Into<String>, C: Into<String>> From<(A, B, C)> for Saying {
    fn from((text, by, role): (A, B, C)) -> Saying {
        Saying::from((text, by, role, ""))
    }
}

impl<A: Into<String>, B: Into<String>, C: Into<String>, D: Into<String>> From<(A, B, C, D)> for Saying {
    fn from((text, by, role, avatar): (A, B, C, D)) -> Saying {
        Saying { text: text.into(), by: by.into(), role: role.into(), avatar: avatar.into() }
    }
}

impl From<&str> for Saying {
    fn from(text: &str) -> Saying {
        Saying { text: text.into(), ..Saying::default() }
    }
}

impl From<String> for Saying {
    fn from(text: String) -> Saying {
        Saying { text, ..Saying::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sayings(pub Vec<Saying>);

impl<S: Into<Saying>, const N: usize> From<[S; N]> for Sayings {
    fn from(all: [S; N]) -> Sayings {
        Sayings(all.into_iter().map(Into::into).collect())
    }
}

impl<S: Into<Saying>> From<Vec<S>> for Sayings {
    fn from(all: Vec<S>) -> Sayings {
        Sayings(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reply {
    pub depth: usize,
    pub by: String,
    pub date: String,
    pub text: String,
}

impl<A: Into<String>, B: Into<String>> From<(usize, A, B)> for Reply {
    fn from((depth, by, text): (usize, A, B)) -> Reply {
        Reply { depth, by: by.into(), text: text.into(), date: String::new() }
    }
}

impl<A: Into<String>, B: Into<String>, C: Into<String>> From<(usize, A, B, C)> for Reply {
    fn from((depth, by, date, text): (usize, A, B, C)) -> Reply {
        Reply { depth, by: by.into(), date: date.into(), text: text.into() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Replies(pub Vec<Reply>);

impl<R: Into<Reply>, const N: usize> From<[R; N]> for Replies {
    fn from(all: [R; N]) -> Replies {
        Replies(all.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<Reply>> From<Vec<R>> for Replies {
    fn from(all: Vec<R>) -> Replies {
        Replies(all.into_iter().map(Into::into).collect())
    }
}

pub fn glyphs(lang: Option<&str>) -> (&'static str, &'static str) {
    let code = lang.unwrap_or("").trim().to_lowercase();
    match code.split(['-', '_']).next().unwrap_or("") {
        "de" | "cs" | "sk" | "sl" | "bg" | "is" | "lt" | "et" => ("\u{201e}", "\u{201c}"),
        "pl" | "ro" | "hu" | "hr" | "sr" => ("\u{201e}", "\u{201d}"),
        "fr" => ("\u{ab}\u{a0}", "\u{a0}\u{bb}"),
        "es" | "it" | "ru" | "uk" | "be" | "el" | "ca" | "pt" | "no" | "nb" | "nn" | "ar" | "fa" | "hy" if code != "pt-br" => ("\u{ab}", "\u{bb}"),
        "da" => ("\u{bb}", "\u{ab}"),
        "sv" | "fi" => ("\u{201d}", "\u{201d}"),
        "ja" => ("\u{300c}", "\u{300d}"),
        "zh" if ["zh-tw", "zh-hk", "zh-hant"].iter().any(|place| code.starts_with(place)) => ("\u{300c}", "\u{300d}"),
        _ => ("\u{201c}", "\u{201d}"),
    }
}

pub fn rtl(lang: Option<&str>) -> bool {
    let code = lang.unwrap_or("").trim().to_lowercase();
    matches!(code.split(['-', '_']).next().unwrap_or(""), "ar" | "fa" | "he" | "ur" | "ps" | "yi" | "sd" | "ug" | "dv" | "ckb")
}

fn same(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

fn starts(text: &[(usize, char)], find: &[char]) -> bool {
    text.len() >= find.len() && text.iter().zip(find).all(|((_, a), b)| same(*a, *b))
}

pub fn pick(text: &str, finds: &[String]) -> Vec<(String, bool)> {
    let finds: Vec<Vec<char>> = finds.iter().map(|find| find.trim().chars().collect::<Vec<char>>()).filter(|find| !find.is_empty()).collect();
    let all: Vec<(usize, char)> = text.char_indices().collect();
    let place = |at: usize| all.get(at).map_or(text.len(), |(byte, _)| *byte);
    let (mut out, mut from, mut at) = (Vec::new(), 0, 0);
    while at < all.len() {
        match finds.iter().filter(|find| starts(&all[at..], find)).map(Vec::len).max() {
            Some(long) => {
                if at > from {
                    out.push((text[place(from)..place(at)].to_string(), false));
                }
                out.push((text[place(at)..place(at + long)].to_string(), true));
                at += long;
                from = at;
            }
            None => at += 1,
        }
    }
    if from < all.len() {
        out.push((text[place(from)..].to_string(), false));
    }
    out
}

fn square(letter: char) -> bool {
    matches!(letter as u32, 0x3040..=0x30ff | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x3ffff)
}

fn closes(letter: char) -> bool {
    "、。，．！？：；」』）】〉》…ー々ぁぃぅぇぉっゃゅょァィゥェォッャュョ,.!?:;)\u{201d}\u{2019}".contains(letter)
}

fn opens(letter: char) -> bool {
    "「『（【〈《(\u{201c}\u{2018}".contains(letter)
}

pub fn words(text: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for word in text.split_inclusive(char::is_whitespace) {
        let bare = word.trim_end();
        let gap = bare.len() < word.len();
        if bare.is_empty() {
            if let Some(last) = out.last_mut() {
                last.1 |= gap;
            }
            continue;
        }
        if !bare.chars().any(square) {
            out.push((bare.to_string(), gap));
            continue;
        }
        let mut piece = String::new();
        let mut before = ' ';
        for letter in bare.chars() {
            let splits = !piece.is_empty() && !closes(letter) && !opens(before) && (square(before) || square(letter) || closes(before));
            if splits {
                out.push((std::mem::take(&mut piece), false));
            }
            piece.push(letter);
            before = letter;
        }
        out.push((piece, gap));
    }
    out
}

fn escaped(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'~') { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

pub fn exact(link: &str, text: &str) -> String {
    let all: Vec<&str> = text.split_whitespace().collect();
    if all.is_empty() {
        return link.to_string();
    }
    let part = if all.len() > 10 { format!("{},{}", escaped(&all[..5].join(" ")), escaped(&all[all.len() - 5..].join(" "))) } else { escaped(&all.join(" ")) };
    let join = if link.contains(":~:") { "&" } else if link.contains('#') { ":~:" } else { "#:~:" };
    format!("{link}{join}text={part}")
}

pub fn told(text: &str, by: &str, place: &str) -> String {
    let who: Vec<&str> = [by, place].into_iter().filter(|part| !part.is_empty()).collect();
    if who.is_empty() {
        format!("\u{201c}{text}\u{201d}")
    } else {
        format!("\u{201c}{text}\u{201d} \u{2014} {}", who.join(", "))
    }
}

pub fn verses(text: &str) -> Vec<Vec<&str>> {
    let mut out: Vec<Vec<&str>> = vec![Vec::new()];
    for line in text.lines().map(str::trim) {
        match (line.is_empty(), out.last_mut()) {
            (true, Some(last)) if last.is_empty() => {}
            (true, _) => out.push(Vec::new()),
            (false, Some(last)) => last.push(line),
            (false, None) => {}
        }
    }
    out.retain(|stanza| !stanza.is_empty());
    out
}
