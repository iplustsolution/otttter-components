use super::kinds;
use crate::Size;

const LONGEST: usize = 4000;
const DEEPEST: usize = 7;
const MOST: usize = 60;

pub const BONES: [(&str, &[&str]); 43] = [
    ("line", &["l", "p"]),
    ("title", &["h", "h1", "h2", "h3"]),
    ("small", &["note", "caption", "label"]),
    ("number", &["price", "amount", "value"]),
    ("avatar", &["face", "circle"]),
    ("dot", &["bullet"]),
    ("icon", &["mark"]),
    ("tile", &["thumb"]),
    ("logo", &["brand"]),
    ("image", &["picture", "img", "photo", "media"]),
    ("video", &["film"]),
    ("map", &[]),
    ("block", &["box"]),
    ("btn", &["button"]),
    ("badge", &["tag", "chip", "pill"]),
    ("tab", &[]),
    ("key", &["kbd"]),
    ("input", &[]),
    ("field", &[]),
    ("notes", &["textarea"]),
    ("check", &["checkbox"]),
    ("radio", &[]),
    ("switch", &["toggle"]),
    ("slider", &["range"]),
    ("bar", &["progress"]),
    ("stars", &["rating"]),
    ("hr", &["rule", "divider"]),
    ("gap", &["space"]),
    ("fill", &["spring"]),
    ("table", &[]),
    ("bars", &["columns"]),
    ("wave", &["trend"]),
    ("spark", &[]),
    ("donut", &["ring", "pie"]),
    ("voice", &["sound"]),
    ("code", &[]),
    ("bubble", &[]),
    ("mine", &["reply"]),
    ("day", &["cell"]),
    ("qr", &[]),
    ("stack", &["avatars"]),
    ("play", &[]),
    ("pin", &[]),
];

pub const MARKS: [&str; 9] = ["end", "grow", "soft", "deep", "round", "center", "top", "wide", "tight"];

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Bone(&'static str),
    Group(Vec<Vec<Bit>>, bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bit {
    pub what: What,
    pub times: usize,
    pub plus: usize,
    pub share: Option<u32>,
    pub ratio: Option<(u32, u32)>,
    pub cols: Option<usize>,
    pub size: Option<Size>,
    pub marks: Vec<&'static str>,
}

impl Bit {
    pub fn new(what: What) -> Bit {
        Bit { what, times: 1, plus: 0, share: None, ratio: None, cols: None, size: None, marks: Vec::new() }
    }

    pub fn is(&self, mark: &str) -> bool {
        self.marks.contains(&mark)
    }
}

pub type Rows = Vec<Vec<Bit>>;

pub fn known(word: &str) -> Option<&'static str> {
    let word = word.to_ascii_lowercase();
    BONES.iter().find(|(name, others)| *name == word || others.contains(&word.as_str())).map(|(name, _)| *name)
}

struct Reader {
    text: Vec<char>,
    at: usize,
    deep: usize,
}

pub fn read(text: &str) -> Rows {
    read_in(text, 0)
}

fn read_in(text: &str, deep: usize) -> Rows {
    let mut reader = Reader { text: text.chars().take(LONGEST).collect(), at: 0, deep };
    let mut rows = Rows::new();
    while reader.at < reader.text.len() {
        rows.extend(reader.rows());
        reader.at += 1;
    }
    rows
}

impl Reader {
    fn now(&self) -> Option<char> {
        self.text.get(self.at).copied()
    }

    fn rows(&mut self) -> Rows {
        let mut rows = Rows::new();
        let mut row = Vec::new();
        while let Some(letter) = self.now() {
            match letter {
                ']' | '}' => break,
                '|' | '\n' => {
                    self.at += 1;
                    rows.push(std::mem::take(&mut row));
                }
                '[' | '{' => {
                    self.at += 1;
                    self.deep += 1;
                    let inner = self.rows();
                    self.deep -= 1;
                    self.at += 1;
                    let bit = self.marked(Bit::new(What::Group(inner, letter == '{')));
                    if self.deep < DEEPEST {
                        row.push(bit);
                    }
                }
                _ if letter.is_alphanumeric() => {
                    let word = self.word();
                    let what = self.named(&word);
                    row.push(self.marked(Bit::new(what)));
                }
                _ => self.at += 1,
            }
        }
        rows.push(row);
        rows.retain(|row| !row.is_empty());
        rows
    }

    fn named(&self, word: &str) -> What {
        match (known(word), kinds::find(word)) {
            (Some(bone), _) => What::Bone(bone),
            (None, Some(kind)) if self.deep < DEEPEST => What::Group(read_in(kind.shape, self.deep + 1), kind.framed),
            _ => What::Bone("line"),
        }
    }

    fn word(&mut self) -> String {
        let from = self.at;
        while self.now().is_some_and(|letter| letter.is_alphanumeric() || letter == '-' || letter == '_') {
            self.at += 1;
        }
        self.text[from..self.at].iter().collect()
    }

    fn number(&mut self) -> Option<u32> {
        let from = self.at;
        while self.now().is_some_and(|letter| letter.is_ascii_digit()) {
            self.at += 1;
        }
        let digits: String = self.text[from..self.at].iter().take(6).collect();
        digits.parse().ok()
    }

    fn marked(&mut self, mut bit: Bit) -> Bit {
        while let Some(sign) = self.now() {
            if !matches!(sign, '*' | '+' | '/' | ':') {
                break;
            }
            self.at += 1;
            match sign {
                '*' => bit.times = self.number().map_or(1, |times| (times as usize).clamp(1, MOST)),
                '+' => bit.plus = self.number().map_or(1, |plus| (plus as usize).clamp(1, 12)),
                '/' => {
                    let Some(first) = self.number() else { continue };
                    let pair = self.now() == Some(':') && self.text.get(self.at + 1).is_some_and(char::is_ascii_digit);
                    if pair {
                        self.at += 1;
                        let second = self.number().unwrap_or(1);
                        bit.ratio = Some((first.clamp(1, 100), second.clamp(1, 100)));
                    } else if matches!(bit.what, What::Group(..)) || bit.times > 1 {
                        bit.cols = Some((first as usize).clamp(1, 12));
                    } else {
                        bit.ratio = Some((first.clamp(1, 100), 1));
                    }
                }
                _ => {
                    if let Some(share) = self.number() {
                        bit.share = Some(share.clamp(2, 100));
                        continue;
                    }
                    let word = self.word().to_ascii_lowercase();
                    if let Some(size) = Size::parse(&word) {
                        bit.size = Some(size);
                    } else if let Some(mark) = MARKS.iter().find(|mark| **mark == word) {
                        bit.marks.push(mark);
                    }
                }
            }
        }
        bit
    }
}

pub fn count(rows: &Rows) -> usize {
    rows.iter()
        .flatten()
        .map(|bit| {
            let one = match &bit.what {
                What::Bone(_) => 1 + bit.plus,
                What::Group(inner, _) => count(inner),
            };
            one.saturating_mul(bit.times)
        })
        .fold(0, usize::saturating_add)
}
