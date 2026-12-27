use std::ops::Range;

use crate::kit::shine::cut::hung;

const FAMILIES: [&str; 40] = [
    "aàáâãäåāăąǎǟǡǻȁȃȧạảấầẩẫậắằẳẵặḁ", "bḃḅḇ", "cçćĉċčḉ", "dďđḋḍḏḑḓð", "eèéêëēĕėęěȅȇȩẹẻẽếềểễệḕḗḙḛḝ", "fḟ", "gĝğġģǧǵḡ", "hĥħḣḥḧḩḫẖ",
    "iìíîïĩīĭįıǐȉȋịỉḭḯ", "jĵǰ", "kķǩḱḳḵ", "lĺļľŀłḷḹḻḽ", "mḿṁṃ", "nñńņňŉǹṅṇṉṋ", "oòóôõöøōŏőơǒǫǭǿȍȏȫȭȯȱọỏốồổỗộớờởỡợṍṏṑṓ", "pṕṗ", "rŕŗřȑȓṙṛṝṟ",
    "sśŝşšșṡṣṥṧṩ", "tţťŧțṫṭṯṱẗ", "uùúûüũūŭůűųưǔǖǘǚǜȕȗụủứừửữựṳṵṷṹṻ", "vṽṿ", "wŵẁẃẅẇẉẘ", "xẋẍ", "yýÿŷȳẏẙỳỵỷỹ", "zźżžẑẓẕ", "αάἀἁὰᾶ", "εέὲ", "ηήὴ", "ιίϊΐὶ",
    "οόὸ", "υύϋΰὺ", "ωώὼ", "σς", "еёѐ", "иѝ", "'’‘‛′`´", "\"“”„‟″«»", "-‐‑‒–—―−", " \u{a0}\u{202f}\u{2009}\t\n\r", ".․",
];

fn base(c: char) -> char {
    if c.is_ascii_alphanumeric() {
        return c;
    }
    let c = match u32::from(c) {
        wide @ 0xff01..=0xff5e => char::from_u32(wide - 0xfee0).unwrap_or(c),
        _ => c,
    };
    FAMILIES.iter().find(|family| family.contains(c)).and_then(|family| family.chars().next()).unwrap_or(c)
}

fn silent(c: char) -> bool {
    matches!(u32::from(c), 0x0300..=0x036f | 0x0591..=0x05bd | 0x05bf | 0x05c1..=0x05c7 | 0x064b..=0x065f | 0x0670 | 0x00ad | 0x200b | 0xfeff)
}

fn folded(text: &str, exact: bool) -> Vec<(char, usize, usize)> {
    let mut out = Vec::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if exact {
            out.push((c, at, end));
        } else if !silent(c) {
            for low in c.to_lowercase() {
                let pair = match low {
                    'ß' => ['s', 's'],
                    'æ' | 'ǽ' => ['a', 'e'],
                    'œ' => ['o', 'e'],
                    'þ' => ['t', 'h'],
                    _ => ['\0', '\0'],
                };
                if pair[0] == '\0' {
                    if !silent(low) {
                        out.push((base(low), at, end));
                    }
                } else {
                    out.extend(pair.map(|part| (part, at, end)));
                }
            }
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub place: Range<usize>,
    pub term: usize,
}

pub fn search(text: &str, terms: &[String], whole: bool, exact: bool) -> Vec<Found> {
    let terms: Vec<(usize, Vec<char>)> = terms
        .iter()
        .enumerate()
        .map(|(at, term)| (at, folded(term.trim(), exact).into_iter().map(|(c, ..)| c).collect::<Vec<char>>()))
        .filter(|(_, term)| !term.is_empty())
        .collect();
    let mut out: Vec<Found> = Vec::new();
    if terms.is_empty() {
        return out;
    }
    let letters = folded(text, exact);
    let edge = |c: Option<&(char, usize, usize)>| c.map_or(true, |(c, ..)| !c.is_alphanumeric());
    let mut at = 0;
    while at < letters.len() {
        let best = terms
            .iter()
            .filter(|(_, term)| letters.len() - at >= term.len() && term.iter().zip(&letters[at..]).all(|(want, (have, ..))| want == have))
            .filter(|(_, term)| !whole || (edge(at.checked_sub(1).and_then(|before| letters.get(before))) && edge(letters.get(at + term.len()))))
            .max_by_key(|(name, term)| (term.len(), usize::MAX - name));
        let Some((name, term)) = best else {
            at += 1;
            continue;
        };
        let start = letters[at].1;
        let last = letters[at + term.len() - 1].2;
        let end = last + text[last..].chars().take_while(|c| hung(*c)).map(char::len_utf8).sum::<usize>();
        out.push(Found { place: start..end, term: *name });
        at += term.len();
        while letters.get(at).is_some_and(|(_, from, _)| *from < end) {
            at += 1;
        }
    }
    out
}

pub fn around(text: &str, found: &[Found], room: usize) -> Range<usize> {
    let from = found.first().map_or(0, |hit| hit.place.start);
    let to = found.first().map_or(0, |hit| hit.place.end);
    let left: usize = text[..from].chars().rev().take(room).map(char::len_utf8).sum();
    let right: usize = text[to..].chars().take(room).map(char::len_utf8).sum();
    let mut span = from - left..to + right;
    let spaced = |c: Option<char>| c.map_or(true, char::is_whitespace);
    if !spaced(text[..span.start].chars().next_back()) {
        if let Some(space) = text[span.start..from].find(char::is_whitespace) {
            span.start += space + text[span.start + space..].chars().next().map_or(0, char::len_utf8);
        }
    }
    if !spaced(text[span.end..].chars().next()) {
        if let Some(space) = text[to..span.end].rfind(char::is_whitespace) {
            span.end = to + space;
        }
    }
    span
}
