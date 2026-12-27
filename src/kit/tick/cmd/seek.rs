const LONGEST: usize = 48;
const MOST_WORDS: usize = 8;
const FILLERS: [&str; 12] = ["the", "a", "an", "to", "of", "for", "in", "on", "my", "and", "is", "with"];
const RUSSIAN: &str = "йцукенгшщзхъфывапролджэячсмитьбю";
const LATIN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub letters: Vec<char>,
    heads: Vec<usize>,
    mask: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub title: Words,
    pub also: Vec<Words>,
    pub rest: Words,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    words: Vec<(Vec<char>, u64)>,
    phrase: Vec<char>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rank {
    pub score: i32,
    pub spots: Vec<usize>,
}

pub fn plain(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'à'..='æ' | 'ā' | 'ă' | 'ą' | 'ǎ' | 'ạ'..='ặ' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' | 'ð' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ẹ'..='ệ' => 'e',
        'ğ' | 'ĝ' | 'ġ' | 'ģ' => 'g',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ỉ' | 'ị' => 'i',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'œ' | 'ơ' | 'ọ'..='ợ' => 'o',
        'ŕ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' | 'ß' => 's',
        'ţ' | 'ť' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ư' | 'ụ'..='ự' => 'u',
        'ý' | 'ÿ' | 'ỳ'..='ỹ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        'ё' => 'е',
        'й' => 'и',
        'ά' => 'α',
        'έ' => 'ε',
        'ή' => 'η',
        'ί' | 'ϊ' => 'ι',
        'ό' => 'ο',
        'ύ' | 'ϋ' => 'υ',
        'ώ' => 'ω',
        'ς' => 'σ',
        'أ' | 'إ' | 'آ' => 'ا',
        'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        '\u{2010}'..='\u{2015}' => '-',
        '\u{2018}' | '\u{2019}' => '\'',
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).map_or(c, |c| c.to_ascii_lowercase()),
        c => c,
    }
}

fn joins(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{200b}'..='\u{200f}' | '\u{feff}') || c.is_control()
}

fn bit(c: char) -> u64 {
    match c {
        'a'..='z' => 1 << (c as u32 - 97),
        '0'..='9' => 1 << (26 + c as u32 - 48),
        c if c.is_whitespace() => 0,
        c => 1 << (36 + c as u32 % 28),
    }
}

impl Words {
    pub fn of(text: &str) -> Words {
        let mut out = Words::default();
        let mut before = ' ';
        for (at, c) in text.chars().enumerate() {
            let solid = c.is_alphanumeric();
            if solid && (!before.is_alphanumeric() || (before.is_lowercase() && c.is_uppercase()) || (before.is_alphabetic() && c.is_numeric())) {
                out.heads.push(at);
            }
            let bare = plain(c);
            out.mask |= bit(bare);
            out.letters.push(bare);
            before = c;
        }
        out
    }

    fn end(&self, head: usize) -> usize {
        self.letters[head..].iter().position(|c| !c.is_alphanumeric()).map_or(self.letters.len(), |far| head + far)
    }
}

impl Query {
    pub fn of(text: &str) -> Query {
        let bare: Vec<char> = text.trim().chars().filter(|c| !joins(*c)).take(200).map(plain).collect();
        let all: Vec<Vec<char>> = bare.split(|c| c.is_whitespace()).filter(|word| !word.is_empty()).map(|word| word.iter().take(LONGEST).copied().collect()).take(MOST_WORDS).collect();
        let filler = |word: &[char]| FILLERS.iter().any(|known| known.chars().eq(word.iter().copied()));
        let last = all.len().saturating_sub(1);
        let kept: Vec<Vec<char>> = all.iter().enumerate().filter(|(at, word)| *at == last || !filler(word)).map(|(_, word)| word.clone()).collect();
        let words = kept.into_iter().map(|word| { let mask = word.iter().fold(0, |mask, c| mask | bit(*c)); (word, mask) }).collect();
        Query { words, phrase: bare }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

fn allowed(size: usize) -> usize {
    match size {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    }
}

fn slips(typed: &[char], text: &[char]) -> usize {
    const WIDE: usize = LONGEST + 4;
    let text = &text[..text.len().min(WIDE - 1)];
    let mut before = [0u8; WIDE];
    let mut row = [0u8; WIDE];
    for (at, cell) in row.iter_mut().enumerate() {
        *cell = at as u8;
    }
    for (at, letter) in typed.iter().enumerate() {
        let mut next = [0u8; WIDE];
        next[0] = at as u8 + 1;
        for (to, other) in text.iter().enumerate() {
            let mut least = (row[to] + u8::from(letter != other)).min(row[to + 1] + 1).min(next[to] + 1);
            if at > 0 && to > 0 && *letter == text[to - 1] && typed[at - 1] == *other {
                least = least.min(before[to - 1] + 1);
            }
            next[to + 1] = least;
        }
        before = row;
        row = next;
    }
    row[..=text.len()].iter().min().map_or(typed.len(), |least| *least as usize)
}

fn pieces(word: &[char], text: &Words) -> Option<(i32, Vec<usize>)> {
    let (size, many) = (word.len(), text.heads.len());
    if !(2..=24).contains(&many) || size > 24 {
        return None;
    }
    let mut best: Vec<Option<(i32, usize, usize)>> = vec![None; (size + 1) * (many + 1)];
    let spot = |at: usize, head: usize| at * (many + 1) + head;
    for head in 0..=many {
        best[spot(size, head)] = Some((0, 0, head));
    }
    for at in (0..size).rev() {
        for head in (0..many).rev() {
            let mut found = best[spot(at, head + 1)].map(|(cost, long, from)| (cost + 1, long, from));
            let start = text.heads[head];
            let next = text.heads.get(head + 1).copied().unwrap_or(text.letters.len());
            let same = word[at..].iter().zip(&text.letters[start..next]).take_while(|(a, b)| a == b).count();
            for long in 1..=same {
                if let Some((cost, ..)) = best[spot(at + long, head + 1)] {
                    let cost = cost + 2;
                    if found.map_or(true, |(least, ..)| cost < least) {
                        found = Some((cost, long, head));
                    }
                }
            }
            best[spot(at, head)] = found;
        }
    }
    let (cost, ..) = best[spot(0, 0)]?;
    let (mut at, mut head, mut spots) = (0, 0, Vec::with_capacity(size));
    while at < size {
        let (_, long, from) = best[spot(at, head)]?;
        spots.extend(text.heads[from]..text.heads[from] + long);
        at += long;
        head = from + 1;
    }
    Some((780 - cost * 8 - spots.first().map_or(0, |first| (*first).min(20) as i32), spots))
}

fn scattered(word: &[char], text: &Words) -> Option<(i32, Vec<usize>)> {
    let from = |start: usize| {
        let mut spots = vec![start];
        let mut at = start + 1;
        for letter in &word[1..] {
            let far = text.letters[at..].iter().position(|c| c == letter)?;
            spots.push(at + far);
            at += far + 1;
        }
        let span = at - start;
        let loose = span - word.len();
        (span <= word.len() * 4).then_some((470 - 9 * loose as i32 - start.min(20) as i32, spots))
    };
    text.heads.iter().filter(|head| text.letters[**head] == word[0]).filter_map(|head| from(*head)).max_by_key(|(score, _)| *score)
}

fn near(word: &[char], text: &Words) -> Option<(i32, Vec<usize>)> {
    let size = word.len();
    let most = allowed(size);
    if most == 0 {
        return None;
    }
    let one = |head: usize, end: usize| {
        if end - head + most < size {
            return None;
        }
        let end = end.min(head + size + most);
        let missed = slips(word, &text.letters[head..end]);
        let first = i32::from(text.letters[head] != word[0]);
        (missed <= most).then(|| (590 - 90 * missed as i32 - 40 * first - (head.min(30) as i32), (head..end.min(head + size)).collect::<Vec<usize>>()))
    };
    let whole = text.heads.first().and_then(|head| one(*head, text.letters.len())).map(|(score, spots)| (score - 5, spots));
    text.heads.iter().filter_map(|head| one(*head, text.end(*head))).chain(whole).max_by_key(|(score, _)| *score)
}

fn reach(word: &[char], mask: u64, text: &Words, loose: bool) -> Option<(i32, Vec<usize>)> {
    let size = word.len();
    let absent = (mask & !text.mask).count_ones() as usize;
    if text.letters.is_empty() || absent > if loose { allowed(size) } else { 0 } {
        return None;
    }
    let mut best: Option<(i32, Vec<usize>)> = None;
    let mut keep = |found: Option<(i32, Vec<usize>)>| {
        if let Some(found) = found {
            if best.as_ref().map_or(true, |old| found.0 > old.0) {
                best = Some(found);
            }
        }
    };
    if absent == 0 {
        for (nth, head) in text.heads.iter().enumerate().filter(|(_, head)| text.letters[**head..].starts_with(word)) {
            let whole = text.letters.get(head + size).map_or(true, |c| !c.is_alphanumeric());
            let long = ((text.letters.len() - size) / 4).min(24) as i32;
            let score = match (*head == 0, size == text.letters.len()) {
                (true, true) => 1000,
                (true, _) => 900 + 40 * i32::from(whole) - long,
                _ => 800 + 40 * i32::from(whole) - 6 * nth.min(8) as i32 - long / 2,
            };
            keep(Some((score, (*head..head + size).collect())));
        }
        if size > 1 {
            keep(pieces(word, text));
        }
        if let Some(at) = text.letters.windows(size).position(|here| here == word) {
            keep(Some((if size == 1 { 300 } else { 640 } - at.min(40) as i32, (at..at + size).collect())));
        }
        if size > 2 && loose {
            keep(scattered(word, text));
        }
    }
    if loose {
        keep(near(word, text));
    }
    best
}

pub fn rank(query: &Query, entry: &Entry) -> Option<Rank> {
    let mut total = 0;
    let mut spots = Vec::new();
    for (word, mask) in &query.words {
        let own = reach(word, *mask, &entry.title, true);
        let also = entry.also.iter().filter_map(|text| reach(word, *mask, text, true)).map(|(score, _)| score - 70).max();
        let rest = reach(word, *mask, &entry.rest, false).filter(|(score, _)| word.len() > 2 || *score > 600).map(|(score, _)| score / 2 - 40);
        let other = also.max(rest);
        match own {
            Some((score, here)) if other.map_or(true, |other| score >= other) => {
                total += score;
                spots.extend(here);
            }
            _ => total += other?,
        }
    }
    let many = query.words.len() as i32;
    if many == 0 {
        return Some(Rank { score: 0, spots });
    }
    let mut score = total / many;
    if many > 1 {
        let title = &entry.title.letters;
        if title.starts_with(&query.phrase) {
            score += 80;
        } else if title.windows(query.phrase.len()).any(|here| here == query.phrase.as_slice()) {
            score += 50;
        } else if spots.windows(2).all(|pair| pair[0] < pair[1]) {
            score += 15;
        }
    }
    spots.sort_unstable();
    spots.dedup();
    Some(Rank { score, spots })
}

pub fn lit(text: &str, spots: &[usize]) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    for (at, c) in text.chars().enumerate() {
        let on = spots.binary_search(&at).is_ok();
        match out.last_mut() {
            Some((same, part)) if *same == on => part.push(c),
            _ => out.push((on, c.to_string())),
        }
    }
    out
}

pub fn relaid(text: &str) -> Option<String> {
    let turn = |from: &str, to: &str| {
        let mut hit = false;
        let out: String = text
            .chars()
            .map(|c| {
                let low = c.to_lowercase().next().unwrap_or(c);
                let found = from.chars().position(|one| one == low).and_then(|at| to.chars().nth(at));
                hit |= found.is_some();
                found.unwrap_or(c)
            })
            .collect();
        hit.then_some(out)
    };
    if text.chars().any(|c| matches!(c, 'а'..='я' | 'А'..='Я')) {
        turn(RUSSIAN, LATIN)
    } else {
        turn(LATIN, RUSSIAN)
    }
}
