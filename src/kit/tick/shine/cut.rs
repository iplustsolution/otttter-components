fn within(c: char, ranges: &[(u32, u32)]) -> bool {
    ranges.iter().any(|(from, to)| (*from..=*to).contains(&u32::from(c)))
}

const HUNG: [(u32, u32); 26] = [
    (0x0300, 0x036f), (0x0483, 0x0489), (0x0591, 0x05bd), (0x05bf, 0x05bf), (0x05c1, 0x05c7), (0x0610, 0x061a), (0x064b, 0x065f), (0x0670, 0x0670),
    (0x06d6, 0x06dc), (0x06df, 0x06e4), (0x06e7, 0x06ed), (0x0900, 0x0903), (0x093a, 0x094f), (0x0e31, 0x0e31), (0x0e34, 0x0e3a), (0x0e47, 0x0e4e),
    (0x1ab0, 0x1aff), (0x1dc0, 0x1dff), (0x200c, 0x200d), (0x20d0, 0x20ff), (0x302a, 0x302f), (0x3099, 0x309a), (0xfe00, 0xfe0f), (0xfe20, 0xfe2f),
    (0x1f3fb, 0x1f3ff), (0xe0020, 0xe01ef),
];

const JOINED: [(u32, u32); 10] = [
    (0x0600, 0x08ff), (0x0900, 0x0dff), (0x0e80, 0x0fff), (0x1000, 0x109f), (0x1200, 0x139f), (0x1780, 0x17ff), (0x1800, 0x18af), (0xa840, 0xa87f),
    (0xfb50, 0xfdff), (0xfe70, 0xfefc),
];

const WIDE: [(u32, u32); 6] = [(0x2e80, 0x303e), (0x3041, 0x33ff), (0x3400, 0x4dbf), (0x4e00, 0x9fff), (0xf900, 0xfaff), (0xff00, 0xff60)];

pub fn hung(c: char) -> bool {
    within(c, &HUNG)
}

pub fn joined(text: &str) -> bool {
    text.chars().any(|c| within(c, &JOINED))
}

fn flag(c: char) -> bool {
    within(c, &[(0x1f1e6, 0x1f1ff)])
}

pub fn letters(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut from, mut last, mut flags) = (0, None, 0);
    for (at, c) in text.char_indices() {
        let holds = match last {
            None => true,
            Some(before) => hung(c) || before == '\u{200d}' || (before == '\r' && c == '\n') || (flag(before) && flag(c) && flags % 2 == 1),
        };
        if !holds {
            out.push(&text[from..at]);
            from = at;
            flags = 0;
        }
        flags += usize::from(flag(c));
        last = Some(c);
    }
    if from < text.len() {
        out.push(&text[from..]);
    }
    out
}

pub fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut from, mut spaced, mut wide) = (0, false, false);
    for (at, c) in text.char_indices() {
        let now = within(c, &WIDE);
        let space = c.is_whitespace() && c != '\u{a0}' && c != '\u{202f}';
        let starts = at > from && ((spaced && (!space || c == '\n')) || (!spaced && !space && !hung(c) && (wide && now) && !"、。，．！？：；）」』】〉》".contains(c)));
        if starts {
            out.push(&text[from..at]);
            from = at;
        }
        spaced = space;
        wide = now;
    }
    if from < text.len() {
        out.push(&text[from..]);
    }
    out
}

pub fn pieces(word: &str) -> Vec<&str> {
    if joined(word) {
        let bare = word.trim_end();
        return [bare, &word[bare.len()..]].into_iter().filter(|part| !part.is_empty()).collect();
    }
    letters(word)
}
