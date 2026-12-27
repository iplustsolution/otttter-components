use std::rc::Rc;

use crate::kit::cx;
use crate::kit::entry::{verdict, Check, Flag, Tell};
use crate::kit::field::Field;
use crate::kit::known::{COMMON, WORDS};
use crate::kit::picks::Picks;
use crate::{Num, Strs, Visual};

pub type Test = Rc<dyn Fn(&str) -> bool>;

#[derive(Clone, Default)]
pub struct Wants(pub Vec<(String, Test)>);

#[derive(Clone)]
pub struct Wire {
    read: Rc<dyn Fn() -> String>,
    tell: Rc<dyn Fn(String)>,
}

impl Wire {
    pub fn new(read: impl Fn() -> String + 'static, tell: impl Fn(String) + 'static) -> Wire {
        Wire { read: Rc::new(read), tell: Rc::new(tell) }
    }

    pub fn get(&self) -> String {
        (self.read)()
    }

    pub fn set(&self, text: String) {
        (self.tell)(text);
    }
}

props! {
    Password [
        "clear", "required", "disabled", "readonly", "underline", "autofocus", "eye", "loading",
        "float", "notch", "inset", "beside", "hide_label", "optional",
        "send", "joined", "copy", "paste", "voice", "undo", "lock", "generate", "steps",
        "upper", "lower", "titled", "trim", "digits", "letters", "no_spaces", "slug", "money", "grouped", "bare", "guide",
        "counter", "counter_ring", "counter_bar", "soft_max", "meter", "checklist", "tick", "complete", "domains", "units_first",
        "live", "select_all", "edit", "empties", "haptic", "sound",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "scan", "pulse", "lift", "appear", "expand",
        "raised", "terminal", "mono", "center", "big",
        "phone", "emoji", "palette", "chips", "math", "slider", "prompt",
        "holo", "cyber", "clay", "crystal", "orbit",
        "new", "pin", "passphrase", "confirm", "no_paste", "paste_note", "generator", "last_letter", "vault", "cipher",
    ] {
        label: String,
        loading: bool,
        placeholder: String,
        hint: String,
        error: String,
        icon: Visual,
        end: Visual,
        kind: String,
        name: String,
        value: String,
        max: Num,
        keys: String,
        autocomplete: String,
        input_class: String,
        box_class: String,
        label_class: String,
        prefix: String,
        suffix: String,
        picture: String,
        corner: String,
        tip: String,
        good: String,
        warn: String,
        rules: Strs,
        check: Check,
        valid: Flag,
        enter: Tell,
        settle: Tell,
        wait: Num,
        button: String,
        button_icon: Visual,
        only: String,
        decimals: Num,
        mask: String,
        guide: String,
        from: Num,
        to: Num,
        step: Num,
        suggest: Picks,
        mentions: Picks,
        commands: Picks,
        empty: String,
        country: String,
        status: String,
        progress: Num,
        stop: Tell,
        domains: Strs,
        recent: String,
        remember: String,
        placeholders: Strs,
        units: Picks,
        unit: String,
        onunit: Tell,
        hotkey: String,
        motion: String,
        keyboard: String,
        enter_key: String,
        language: String,
        meter: String,
        checklist: String,
        personal: Strs,
        rule: Wants,
        onstrength: Tell,
        confirm: String,
        reveal: String,
        reveal_for: Num,
        effect: String,
        copy_for: Num,
        length: Num,
        symbols: String,
        username: String,
        forgot: String,
        forgot_text: String,
        passkey: Tell,
        passkey_text: String,
        tries: Num,
        locked: Num,
        onunlock: Tell,
        unlocked: bool,
        changed: Num,
        expires: Num,
    }
}

macro_rules! hand_over {
    ($from:ident $($name:ident)*) => {
        Field { look: std::mem::take(&mut $from.look), kids: std::mem::take(&mut $from.kids), $($name: $from.$name.take(),)* }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Personal,
    Common,
    Word,
    Walk,
    Run,
    Repeat,
    Date,
    Gap,
}

struct Piece {
    from: usize,
    to: usize,
    cost: f64,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    pub level: usize,
    pub digits: f64,
    pub tip: &'static str,
    pub pin: bool,
}

const LONGEST: usize = 72;
const ROWS: [&str; 4] = ["`1234567890-=", "qwertyuiop[]\\", "asdfghjkl;'", "zxcvbnm,./"];
const SHIFTED: (&str, &str) = ("~!@#$%^&*()_+{}|:\"<>?", "`1234567890-=[]\\;',./");
const PINS: [&str; 24] = [
    "1234", "0000", "1111", "1212", "7777", "1004", "2000", "4444", "2222", "6969", "9999", "3333", "5555", "6666", "1122", "1313", "8888", "4321", "2001", "1010", "2580", "0852", "1478", "159753",
];

fn plain(c: char) -> char {
    let low = c.to_lowercase().next().unwrap_or(c);
    if low.is_ascii() { low } else { '\u{1}' }
}

fn leet(c: char, one: char) -> char {
    match c {
        '4' | '@' => 'a',
        '8' => 'b',
        '(' => 'c',
        '3' => 'e',
        '6' => 'g',
        '1' | '!' | '|' => one,
        '0' => 'o',
        '5' | '$' => 's',
        '7' | '+' => 't',
        '2' => 'z',
        other => other,
    }
}

fn key_at(c: char) -> Option<(i32, i32)> {
    let c = SHIFTED.0.chars().position(|one| one == c).and_then(|at| SHIFTED.1.chars().nth(at)).unwrap_or(c);
    ROWS.iter().enumerate().find_map(|(row, keys)| keys.chars().position(|one| one == c).map(|at| (row as i32, at as i32)))
}

fn near(a: char, b: char) -> Option<(i32, i32)> {
    let ((row, at), (next_row, next)) = (key_at(a)?, key_at(b)?);
    let step = (next_row - row, next - at);
    (step != (0, 0) && step.0.abs() <= 1 && step.1.abs() <= 1).then_some(step)
}

fn found(hay: &[u8], word: &str, mut tell: impl FnMut(usize)) {
    let word = word.as_bytes();
    if word.len() < 3 || word.len() > hay.len() {
        return;
    }
    (0..=hay.len() - word.len()).filter(|&at| hay[at] == word[0] && &hay[at..at + word.len()] == word).for_each(&mut tell);
}

fn extra(text: &[char], from: usize, to: usize, swapped: bool) -> f64 {
    let part = &text[from..to];
    let capitals = part.iter().filter(|c| c.is_uppercase()).count();
    let signs = if swapped { part.iter().filter(|c| !c.is_alphabetic()).count() } else { 0 };
    let case = match capitals {
        0 => 0.0,
        1 if part[0].is_uppercase() => 0.3,
        all if all == part.len() => 0.3,
        _ => 0.9,
    };
    case + (signs as f64 * 0.3).min(0.9)
}

fn day(text: &[char]) -> bool {
    let number = |from: usize, to: usize| text[from..to].iter().fold(0u32, |sum, c| sum * 10 + c.to_digit(10).unwrap_or(0));
    let fits = |day: u32, month: u32| (1..=31).contains(&day) && (1..=12).contains(&month) || (1..=12).contains(&day) && (1..=31).contains(&month);
    let year = |year: u32| (1900..=2099).contains(&year);
    match text.len() {
        6 => fits(number(0, 2), number(2, 4)) || fits(number(4, 6), number(2, 4)),
        8 => year(number(4, 8)) && fits(number(0, 2), number(2, 4)) || year(number(0, 4)) && fits(number(6, 8), number(4, 6)),
        _ => false,
    }
}

fn dates(text: &[char], out: &mut Vec<Piece>) {
    let digit = |c: &char| c.is_ascii_digit();
    for from in 0..text.len() {
        if text[from..].len() >= 4 && text[from..from + 4].iter().all(digit) && matches!((text[from], text[from + 1]), ('1', '9') | ('2', '0')) {
            out.push(Piece { from, to: from + 4, cost: 2.0, kind: Kind::Date });
        }
        for size in [6, 8, 10] {
            let Some(part) = text.get(from..from + size) else { continue };
            let bare: Vec<char> = part.iter().copied().filter(char::is_ascii_digit).collect();
            let marks: Vec<usize> = part.iter().enumerate().filter(|(_, c)| matches!(c, '/' | '-' | '.' | ' ' | '_')).map(|(at, _)| at).collect();
            let shaped = match size {
                10 => bare.len() == 8 && (marks == [2, 5] || marks == [4, 7]),
                _ => bare.len() == size || size == 8 && bare.len() == 6 && marks == [2, 5],
            };
            if shaped && day(&bare) {
                out.push(Piece { from, to: from + size, cost: if bare.len() == 6 { 4.0 } else { 4.4 }, kind: Kind::Date });
            }
        }
    }
}

fn runs(low: &[char], out: &mut Vec<Piece>) {
    let mut from = 0;
    while from + 2 < low.len() {
        let step = low[from + 1] as i32 - low[from] as i32;
        let joined = |a: char, b: char| b as i32 - a as i32 == step && (a.is_ascii_digit() && b.is_ascii_digit() || a.is_ascii_lowercase() && b.is_ascii_lowercase());
        let mut to = from + 1;
        while step.abs() == 1 && to < low.len() && joined(low[to - 1], low[to]) {
            to += 1;
        }
        if to - from >= 3 {
            let start = if matches!(low[from], 'a' | 'z' | '0' | '1' | '9') { 0.6 } else { 1.3 };
            out.push(Piece { from, to, cost: start + ((to - from) as f64).log10(), kind: Kind::Run });
            from = to - 1;
        } else {
            from += 1;
        }
    }
}

fn walks(low: &[char], out: &mut Vec<Piece>) {
    let mut from = 0;
    while from + 3 < low.len() {
        let (mut to, mut turns, mut last) = (from + 1, 0, None);
        while to < low.len() {
            let Some(step) = near(low[to - 1], low[to]) else { break };
            turns += usize::from(last.is_some_and(|last| last != step));
            last = Some(step);
            to += 1;
        }
        if to - from >= 4 {
            out.push(Piece { from, to, cost: 1.6 + 0.15 * (to - from) as f64 + 0.35 * turns as f64, kind: Kind::Walk });
            from = to - 1;
        } else {
            from += 1;
        }
    }
}

fn repeats(text: &[char], personal: &[String], out: &mut Vec<Piece>) {
    let mut covered = (0, 0);
    for from in 0..text.len() {
        for size in 1..=((text.len() - from) / 2).min(16) {
            let block = &text[from..from + size];
            let count = text[from..].chunks_exact(size).take_while(|one| *one == block).count();
            if count < if size == 1 { 3 } else { 2 } {
                continue;
            }
            let to = from + size * count;
            if covered.0 != size || to > covered.1 + size {
                let own = if size == 1 { 1.4 } else { guesses(&block.iter().collect::<String>(), personal) };
                out.push(Piece { from, to, cost: own + (count as f64).log10(), kind: Kind::Repeat });
                covered = (size, to);
            }
            break;
        }
    }
}

fn known(text: &[char], personal: &[String], out: &mut Vec<Piece>) {
    let low: Vec<char> = text.iter().copied().map(plain).collect();
    let bytes = |chars: &mut dyn Iterator<Item = char>| chars.map(|c| c as u8).collect::<Vec<u8>>();
    let size = text.len();
    let mut views = vec![(bytes(&mut low.iter().copied()), false, false), (bytes(&mut low.iter().rev().copied()), false, true)];
    for one in ['i', 'l'] {
        let swapped = bytes(&mut low.iter().map(|c| leet(*c, one)));
        if views.iter().all(|(known, ..)| *known != swapped) {
            views.push((swapped, true, false));
        }
    }
    let most = (WORDS.split(' ').count() as f64).log10();
    for (hay, swapped, back) in &views {
        let mut add = |word: &str, cost: f64, kind: Kind| {
            found(hay, word, |at| {
                let (from, to) = if *back { (size - at - word.len(), size - at) } else { (at, at + word.len()) };
                out.push(Piece { from, to, cost: cost + extra(text, from, to, *swapped) + if *back { 0.3 } else { 0.0 }, kind });
            });
        };
        personal.iter().for_each(|word| add(word, 0.5, Kind::Personal));
        COMMON.split(' ').enumerate().for_each(|(rank, word)| add(word, ((rank + 2) as f64).log10(), Kind::Common));
        WORDS.split(' ').for_each(|word| add(word, most, Kind::Word));
    }
}

fn letters(text: &[char]) -> Vec<f64> {
    let mut costs = vec![1.0; text.len()];
    let mut from = 0;
    while from < text.len() {
        let to = text[from..].iter().position(|c| !c.is_ascii_alphabetic()).map_or(text.len(), |at| from + at);
        let part = &text[from..to];
        let vowel = |c: &char| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
        let hardest = part.split(vowel).map(<[char]>::len).max().unwrap_or(0);
        let share = part.iter().filter(|c| vowel(c)).count() * 100 / part.len().max(1);
        let one_case = part.iter().skip(1).all(char::is_ascii_lowercase) || part.iter().all(char::is_ascii_uppercase);
        if part.len() >= 4 && one_case && hardest <= 3 && (25..=65).contains(&share) {
            costs[from..to].iter_mut().for_each(|cost| *cost = 0.65);
        }
        from = to + 1;
    }
    costs
}

fn pieces(text: &[char], personal: &[String]) -> Vec<Piece> {
    let low: Vec<char> = text.iter().copied().map(plain).collect();
    let mut all = Vec::new();
    known(text, personal, &mut all);
    runs(&low, &mut all);
    walks(&low, &mut all);
    dates(text, &mut all);
    repeats(text, personal, &mut all);
    all.extend(text.iter().enumerate().filter(|(_, c)| matches!(c, ' ' | '-' | '_' | '.')).map(|(from, _)| Piece { from, to: from + 1, cost: 0.2, kind: Kind::Gap }));
    all
}

fn cheapest(text: &[char], pieces: &[Piece]) -> f64 {
    let costs = letters(text);
    let mut best = vec![[f64::MAX; 2]; text.len() + 1];
    best[0] = [0.0; 2];
    for at in 0..text.len() {
        let now = best[at][0].min(best[at][1]);
        best[at + 1][1] = best[at + 1][1].min((best[at][1] + costs[at]).min(now + 0.1 + costs[at]));
        for piece in pieces.iter().filter(|piece| piece.from == at) {
            best[piece.to][0] = best[piece.to][0].min(now + 0.1 + piece.cost);
        }
    }
    best[text.len()][0].min(best[text.len()][1])
}

fn guesses(text: &str, personal: &[String]) -> f64 {
    let text: Vec<char> = text.chars().take(LONGEST).collect();
    if text.is_empty() { 0.0 } else { cheapest(&text, &pieces(&text, personal)) }
}

pub fn owned(personal: &[String]) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for word in personal.iter().flat_map(|text| std::iter::once(text.as_str()).chain(text.split(|c: char| !c.is_alphanumeric()))) {
        let word: String = word.chars().map(plain).collect();
        if word.len() >= 3 && !word.contains('\u{1}') && !matches!(word.as_str(), "com" | "org" | "net" | "www") && !all.contains(&word) {
            all.push(word);
        }
    }
    all
}

pub fn score(text: &str, personal: &[String]) -> Score {
    let text: Vec<char> = text.chars().take(LONGEST).collect();
    if text.is_empty() {
        return Score::default();
    }
    let personal = owned(personal);
    let all = pieces(&text, &personal);
    let digits = cheapest(&text, &all);
    let level = match digits {
        cost if cost < 6.0 => 1,
        cost if cost < 8.0 => 2,
        cost if cost < 11.0 => 3,
        _ => 4,
    };
    let share = |kind: Kind| all.iter().any(|piece| piece.kind == kind && (piece.to - piece.from) * 3 >= text.len());
    let tip = if level == 4 {
        ""
    } else if share(Kind::Personal) {
        "Leave out your own details."
    } else if share(Kind::Common) {
        "This is close to a well-known password."
    } else if share(Kind::Repeat) {
        "Avoid repeats like aaa."
    } else if share(Kind::Run) {
        "Avoid runs like abc or 123."
    } else if share(Kind::Walk) {
        "Avoid keyboard rows like qwerty."
    } else if share(Kind::Date) {
        "Avoid years and dates."
    } else if text.len() < 12 {
        "Make it longer."
    } else {
        "Add one more word."
    };
    Score { level, digits, tip, pin: false }
}

pub fn pin_score(text: &str) -> Score {
    let all: Vec<char> = text.chars().filter(char::is_ascii_digit).collect();
    let digits = all.len() as f64;
    if all.is_empty() {
        return Score { pin: true, ..Score::default() };
    }
    let bare: String = all.iter().collect();
    let mut seen = all.clone();
    seen.sort_unstable();
    seen.dedup();
    let mut shapes = Vec::new();
    runs(&all, &mut shapes);
    dates(&all, &mut shapes);
    repeats(&all, &[], &mut shapes);
    let easy = seen.len() <= 2 || PINS.iter().any(|pin| bare.contains(pin)) || shapes.iter().any(|piece| (piece.to - piece.from) * 3 >= all.len() * 2);
    let (level, tip) = match all.len() {
        1..=3 => (1, "Too short."),
        _ if easy => (1, "Easy to guess: avoid 1234, repeats and dates."),
        4..=5 => (2, "Six digits are much harder to guess."),
        6..=7 => (3, "Two more digits make it strong."),
        _ => (4, ""),
    };
    Score { level, digits, tip, pin: true }
}

fn many(count: f64, name: &str) -> String {
    let count = count.max(1.0).round();
    format!("About {count} {name}{}", if count == 1.0 { "" } else { "s" })
}

impl Score {
    pub fn word(&self) -> &'static str {
        ["", "Very weak", "Weak", "Good", "Strong"][self.level.min(4)]
    }

    pub fn time(&self) -> String {
        if self.level == 0 {
            return String::new();
        }
        if self.pin {
            return format!("1 of {} PINs", crate::kit::grouped(10f64.powf(self.digits.min(12.0))));
        }
        let seconds = 10f64.powf(self.digits.min(30.0) - 4.0) / 2.0;
        let (minute, hour, day) = (60.0, 3600.0, 86400.0);
        let time = match seconds {
            time if time < 1.0 => "Less than a second".into(),
            time if time < minute => many(time, "second"),
            time if time < hour => many(time / minute, "minute"),
            time if time < day * 2.0 => many(time / hour, "hour"),
            time if time < day * 60.0 => many(time / day, "day"),
            time if time < day * 730.0 => many(time / day / 30.4, "month"),
            time if time < day * 36500.0 => many(time / day / 365.0, "year"),
            _ => "Centuries".into(),
        };
        format!("{time} to guess")
    }

    pub fn says(&self) -> String {
        match (self.level, self.tip) {
            (0, _) => String::new(),
            (_, "") => self.time(),
            (_, tip) => format!("{}. {tip}", self.time()),
        }
    }

    pub fn share(&self) -> f64 {
        if self.level == 0 {
            0.0
        } else if self.pin {
            self.level as f64 * 25.0
        } else {
            (self.digits / 13.0 * 100.0).clamp(6.0, 100.0)
        }
    }
}

pub fn common(text: &str) -> bool {
    let low: String = text.chars().map(plain).collect();
    let core = low.trim_matches(|c: char| !c.is_ascii_alphabetic());
    let read = |one: char| low.chars().map(|c| leet(c, one)).collect::<String>();
    let (i, l) = (read('i'), read('l'));
    COMMON.split(' ').any(|word| word == low || word == i || word == l || core.len() >= 4 && word == core)
}

pub fn words_in(text: &str) -> usize {
    text.split(|c: char| !c.is_alphanumeric()).filter(|word| word.chars().count() >= 3).count()
}

pub fn echo(text: &str, again: &str) -> &'static str {
    if again.is_empty() {
        "none"
    } else if text == again {
        "yes"
    } else if text.starts_with(again) {
        "going"
    } else {
        "no"
    }
}

pub fn echoed(text: &str, again: &str) -> f64 {
    let same = text.chars().zip(again.chars()).take_while(|(a, b)| a == b).count();
    same as f64 * 100.0 / text.chars().count().max(1) as f64
}

pub fn typed_at(old: &str, new: &str) -> Option<usize> {
    let (old, new): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    (new.len() == old.len() + 1).then(|| new.iter().zip(&old).take_while(|(a, b)| a == b).count())
}

pub fn peeked(text: &str, at: usize) -> [String; 3] {
    let dots = |count: usize| "\u{2022}".repeat(count);
    let size = text.chars().count();
    [dots(at.min(size)), text.chars().skip(at).take(1).collect(), dots(size.saturating_sub(at + 1))]
}

pub const FRAMES: u32 = 12;

pub fn scrambled(text: &str, frame: u32) -> String {
    const SIGNS: &[u8] = b"#%&$@*+=?<>/0123456789ABCDEFXZ";
    let size = text.chars().count().max(1);
    text.chars().enumerate().map(|(at, c)| {
        let settled = (at as u32 * 7 / size as u32) + 4 <= frame;
        if settled { c } else { char::from(SIGNS[(at * 11 + frame as usize * 17 + at * at) % SIGNS.len()]) }
    }).collect()
}

pub fn clock(seconds: u32) -> String {
    if seconds >= 3600 { format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60) } else { format!("{}:{:02}", seconds / 60, seconds % 60) }
}

fn span(days: f64) -> String {
    let (count, name) = if days < 60.0 { (days, "day") } else if days < 730.0 { (days / 30.4, "month") } else { (days / 365.0, "year") };
    let count = count.round();
    format!("{count} {name}{}", if count == 1.0 { "" } else { "s" })
}

pub fn changed(days: f64) -> String {
    match days {
        days if days < 1.0 => "Changed today".into(),
        days if days < 2.0 => "Changed yesterday".into(),
        days => format!("Changed {} ago", span(days)),
    }
}

pub fn due(days: f64) -> (&'static str, String) {
    match days {
        days if days < 0.0 => ("bad", "Expired. Choose a new one".into()),
        days if days < 1.0 => ("bad", "Expires today".into()),
        days if days < 2.0 => ("warn", "Expires tomorrow".into()),
        days => (if days <= 14.0 { "warn" } else { "calm" }, format!("Expires in {}", span(days))),
    }
}

pub fn left(count: u32) -> String {
    match count {
        0 => "No tries left".into(),
        1 => "Last try".into(),
        more => format!("{more} tries left"),
    }
}

pub fn pasted(text: &str) -> String {
    let count = text.chars().count();
    let spaced = text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace);
    format!("Pasted {count} character{}{}", if count == 1 { "" } else { "s" }, if spaced { ", with a space at the edge" } else { "" })
}

pub fn caps_now(before: bool, key: &str, shift: bool) -> bool {
    if key == "CapsLock" {
        return false;
    }
    let mut all = key.chars();
    match (all.next(), all.next()) {
        (Some(c), None) if c.is_uppercase() != c.is_lowercase() => c.is_uppercase() != shift,
        _ => before,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Maker {
    pub words: bool,
    pub size: usize,
    pub upper: bool,
    pub lower: bool,
    pub digits: bool,
    pub symbols: bool,
    pub clear: bool,
    pub signs: String,
    pub made: String,
    pub turn: u32,
}

impl Default for Maker {
    fn default() -> Maker {
        Maker { words: false, size: 20, upper: true, lower: true, digits: true, symbols: true, clear: true, signs: "!@#$%&*-_=+?".into(), made: String::new(), turn: 0 }
    }
}

struct Dice<'a> {
    more: &'a dyn Fn(usize) -> Vec<u8>,
    held: Vec<u8>,
    dry: bool,
}

impl Dice<'_> {
    fn roll(&mut self, sides: usize) -> usize {
        let limit = 65536 - 65536 % sides.max(1);
        for _ in 0..64 {
            if self.held.len() < 2 {
                self.held = (self.more)(128);
            }
            let (Some(high), Some(low)) = (self.held.pop(), self.held.pop()) else { break };
            let value = usize::from(high) << 8 | usize::from(low);
            if value < limit {
                return value % sides.max(1);
            }
        }
        self.dry = true;
        0
    }
}

impl Maker {
    pub fn bounds(&self) -> (usize, usize) {
        if self.words { (3, 10) } else { (8, 64) }
    }

    pub fn sets(&self) -> Vec<Vec<char>> {
        let signs: String = if self.signs.is_empty() { "!@#$%&*-_=+?".into() } else { self.signs.clone() };
        [(self.lower, "abcdefghijklmnopqrstuvwxyz"), (self.upper, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"), (self.digits, "0123456789"), (self.symbols, signs.as_str())]
            .into_iter()
            .filter(|(on, _)| *on)
            .map(|(_, all)| all.chars().filter(|c| !self.clear || !"Il1|O0o5S8B2Z".contains(*c)).collect::<Vec<char>>())
            .filter(|all| !all.is_empty())
            .collect()
    }

    pub fn flip(&mut self, name: &str) {
        let before = self.clone();
        let slot = match name {
            "upper" => &mut self.upper,
            "lower" => &mut self.lower,
            "digits" => &mut self.digits,
            "symbols" => &mut self.symbols,
            _ => &mut self.clear,
        };
        *slot = !*slot;
        if !self.words && self.sets().is_empty() {
            *self = before;
        }
    }

    pub fn has(&self, name: &str) -> bool {
        match name {
            "upper" => self.upper,
            "lower" => self.lower,
            "digits" => self.digits,
            "symbols" => self.symbols,
            _ => self.clear,
        }
    }

    pub fn switches(&self) -> &'static [(&'static str, &'static str, &'static str)] {
        if self.words {
            &[("upper", "Aa", "Capital letters"), ("digits", "0-9", "Add a number")]
        } else {
            &[("upper", "A-Z", "Capital letters"), ("lower", "a-z", "Small letters"), ("digits", "0-9", "Numbers"), ("symbols", "!@#", "Symbols"), ("clear", "Easy to read", "Leave out look-alikes such as l, 1, O and 0")]
        }
    }

    pub fn make(&self, more: &dyn Fn(usize) -> Vec<u8>) -> String {
        let mut dice = Dice { more, held: Vec::new(), dry: false };
        let made = if self.words { self.phrase(&mut dice) } else { self.jumble(&mut dice) };
        if dice.dry { String::new() } else { made }
    }

    fn phrase(&self, dice: &mut Dice) -> String {
        let all: Vec<&str> = WORDS.split(' ').collect();
        let count = self.size.clamp(3, 10);
        let numbered = if self.digits { dice.roll(count) } else { count };
        let words: Vec<String> = (0..count).map(|at| {
            let word = all[dice.roll(all.len())];
            let word = if self.upper { word[..1].to_uppercase() + &word[1..] } else { word.to_string() };
            if at == numbered { format!("{word}{}", dice.roll(10)) } else { word }
        }).collect();
        words.join("-")
    }

    fn jumble(&self, dice: &mut Dice) -> String {
        let sets = self.sets();
        let all: Vec<char> = sets.iter().flatten().copied().collect();
        if all.is_empty() {
            return String::new();
        }
        let size = self.size.clamp(8, 64);
        let mut made: Vec<char> = sets.iter().map(|set| set[dice.roll(set.len())]).collect();
        while made.len() < size {
            made.push(all[dice.roll(all.len())]);
        }
        for at in (1..made.len()).rev() {
            made.swap(at, dice.roll(at + 1));
        }
        made.into_iter().collect()
    }
}

pub fn sort_of(c: char) -> &'static str {
    if c.is_ascii_digit() { "digit" } else if c.is_alphabetic() { "letter" } else { "sign" }
}

#[derive(Clone, Default)]
pub struct Guard {
    rules: Vec<String>,
    own: Wants,
    personal: Vec<String>,
    pin: bool,
    check: Option<Check>,
}

impl Guard {
    pub fn score(&self, text: &str) -> Score {
        if self.pin { pin_score(text) } else { score(text, &self.personal) }
    }

    fn judged(&self, rule: &str, text: &str) -> (bool, String) {
        let (name, own) = rule.split_once(": ").map_or((rule, None), |(name, own)| (name, Some(own)));
        let count = name.split_once(' ').and_then(|(_, count)| count.trim().parse::<usize>().ok()).unwrap_or(4);
        let shapes = |kind: Kind| {
            let low: Vec<char> = text.chars().take(LONGEST).map(plain).collect();
            let mut all = Vec::new();
            if kind == Kind::Run { runs(&low, &mut all) } else { repeats(&low, &[], &mut all) }
            all.iter().any(|piece| kind == Kind::Run || piece.to - piece.from >= 3 && low[piece.from..piece.to].iter().all(|c| *c == low[piece.from]))
        };
        let (ok, says) = match name.split(' ').next().unwrap_or_default() {
            "words" => (words_in(text) >= count, format!("{count} words or more")),
            "not_common" => (!if self.pin { pin_score(text).level < 2 } else { common(text) }, if self.pin { "Not an easy PIN".into() } else { "Not a well-known password".into() }),
            "not_personal" => {
                let low: String = text.chars().map(plain).collect();
                (!owned(&self.personal).iter().any(|word| low.contains(word)), "None of your own details".into())
            }
            "good" => (self.score(text).level >= 3, "Hard to guess".into()),
            "strong" => (self.score(text).level >= 4, "Very hard to guess".into()),
            "no_repeats" => (!shapes(Kind::Repeat), "No repeats like aaa".into()),
            "no_runs" => (!shapes(Kind::Run), "No runs like abc or 123".into()),
            _ => return verdict(rule, text),
        };
        (ok, own.map_or(says, str::to_string))
    }

    pub fn lines(&self, text: &str) -> Vec<(bool, String)> {
        let rules = self.rules.iter().map(|rule| self.judged(rule, text));
        rules.chain(self.own.0.iter().map(|(says, test)| (test(text), says.clone()))).map(|(ok, says)| (ok && !text.is_empty(), says)).collect()
    }

    pub fn complaint(&self, text: &str, seen: bool) -> Option<String> {
        let missing = seen && !text.is_empty() && self.lines(text).iter().any(|(ok, _)| !ok);
        if missing { Some("Finish the list below".into()) } else { self.problem(text) }
    }

    pub fn problem(&self, text: &str) -> Option<String> {
        if text.is_empty() {
            return None;
        }
        self.lines(text).into_iter().find(|(ok, _)| !ok).map(|(_, says)| says).or_else(|| self.check.as_ref().and_then(|check| check(text)))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Safe {
    pub shown: bool,
    pub used: bool,
    pub caps: bool,
    pub again: String,
    pub shakes: u32,
    pub flash: Option<usize>,
    pub frame: u32,
    pub note: Option<String>,
    pub clip: u32,
    pub stuck: bool,
    pub wait: Option<(u32, u32)>,
    pub barred: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct News {
    pub error: Option<String>,
    pub tries: Option<u32>,
    pub busy: bool,
}

impl News {
    pub fn hurts(&self, before: &News) -> bool {
        let fewer = matches!((self.tries, before.tries), (Some(now), Some(then)) if now < then);
        fewer || !self.busy && self.error.is_some() && (self.error != before.error || before.busy)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    pub meter: Option<&'static str>,
    pub list: Option<&'static str>,
    pub hold: bool,
    pub hide_after: u32,
    pub effect: &'static str,
    pub last: bool,
    pub quick: bool,
    pub copy_for: u32,
    pub paste_note: bool,
    pub no_paste: bool,
    pub cipher: bool,
    pub vault: bool,
    pub tries: Option<u32>,
    pub locked: u32,
    pub jam: u32,
    pub done: bool,
    pub busy: bool,
    pub off: bool,
    pub measured: bool,
    pub own_icon: bool,
}

const METERS: [&str; 5] = ["segments", "bar", "ring", "glow", "words"];
const LISTS: [&str; 4] = ["list", "grid", "chips", "panel"];
const EFFECTS: [&str; 4] = ["none", "blur", "scramble", "wipe"];

fn one_of(all: &[&'static str], name: Option<&str>, on: bool) -> Option<&'static str> {
    name.map_or(on.then_some(all[0]), |name| Some(all.iter().find(|one| **one == name).copied().unwrap_or(all[0])))
}

fn whole(number: Option<Num>) -> u32 {
    number.map_or(0, |number| number.get().clamp(0.0, 1e9) as u32)
}

impl<N> Password<N> {
    pub fn plain(&mut self) -> Field<N> {
        if self.autocomplete.is_none() {
            self.autocomplete = Some("current-password".into());
        }
        if self.placeholder.is_none() && self.label.is_some() {
            self.placeholder = Some(" ".into());
        }
        if self.icon.is_none() {
            self.icon = Some(Visual::Svg(LIGHT_LOCK.into()));
        }
        self.look.words.push("eye");
        self.inner()
    }

    pub fn inner(&mut self) -> Field<N> {
        hand_over!(self label loading placeholder hint error icon end kind name value max keys autocomplete input_class box_class label_class
            prefix suffix picture corner tip good warn rules check valid enter settle wait button button_icon only decimals mask guide from to step
            suggest mentions commands empty country status progress stop domains recent remember placeholders units unit onunit hotkey motion
            keyboard enter_key language)
    }

    pub fn add_rule(&mut self, (says, test): (impl Into<String>, impl Fn(&str) -> bool + 'static)) {
        self.rule.get_or_insert_with(Wants::default).0.push((says.into(), Rc::new(test)));
    }

    pub fn guard(&mut self) -> Guard {
        let listed = self.look.has("checklist") || self.checklist.is_some();
        let personal = self.personal.take().unwrap_or_default().0.into_iter().chain(self.username.clone()).collect::<Vec<String>>();
        let (pin, words) = (self.look.has("pin"), self.look.has("passphrase"));
        let own = self.rule.take().unwrap_or_default();
        let mut rules = self.rules.take().unwrap_or_default().0;
        if listed && rules.is_empty() {
            let start: &[&str] = if pin { &["min 4: At least 4 digits", "not_common"] } else if words { &["words 4", "not_common"] } else { &["min 8", "upper", "lower", "digit", "symbol", "not_common"] };
            rules = start.iter().map(ToString::to_string).collect();
            if !personal.is_empty() && !pin {
                rules.push("not_personal".into());
            }
        }
        Guard { rules, own, personal, pin, check: self.check.take() }
    }

    pub fn lock_time(&self) -> u32 {
        whole(self.locked)
    }

    pub fn way(&mut self, locked: u32) -> Way {
        if locked > 0 {
            self.look.words.push("disabled");
            self.error = None;
        }
        let has = |word: &str| self.look.has(word);
        let done = self.unlocked == Some(true);
        let busy = crate::kit::field::waits(self.loading, &self.look) == Some(true);
        let way = Way {
            meter: one_of(&METERS, self.meter.as_deref(), has("meter")),
            list: one_of(&LISTS, self.checklist.as_deref(), has("checklist")),
            hold: self.reveal.as_deref() == Some("hold"),
            hide_after: whole(self.reveal_for),
            effect: one_of(&EFFECTS, self.effect.as_deref(), true).unwrap_or("none"),
            last: has("last_letter"),
            quick: has("generate"),
            copy_for: whole(self.copy_for),
            paste_note: has("paste_note"),
            no_paste: has("no_paste"),
            cipher: has("cipher"),
            vault: has("vault"),
            tries: self.tries.map(|tries| whole(Some(tries))),
            locked,
            jam: self.lock_time(),
            done,
            busy,
            off: has("disabled") || has("readonly") || locked > 0,
            measured: has("meter") || self.meter.is_some() || has("vault") || self.onstrength.is_some(),
            own_icon: self.icon.is_some(),
        };
        let fresh = ["new", "confirm", "generator"].iter().any(|word| has(word)) || self.confirm.is_some();
        let (pin, mono) = (has("pin"), has("pin") || way.last);
        if self.autocomplete.is_none() {
            self.autocomplete = Some(if fresh { "new-password" } else { "current-password" }.into());
        }
        if self.confirm.is_none() && has("confirm") {
            self.confirm = Some(if pin { "Repeat the PIN" } else { "Confirm password" }.into());
        }
        if !way.own_icon {
            self.icon = Some(Visual::Svg(if way.vault { DIAL } else { LOCK }.into()));
        }
        if pin {
            self.look.words.push("digits");
        }
        if mono {
            let extra = if pin { "font-mono tracking-[0.45em] placeholder:tracking-normal" } else { "font-mono" };
            self.input_class = Some(cx(&[extra, self.input_class.as_deref().unwrap_or_default()]));
        }
        self.look.words.retain(|word| !matches!(*word, "eye" | "generate" | "meter" | "checklist"));
        self.look.class = Some(cx(&["ot-pw", COLORS, self.look.class.as_deref().unwrap_or_default()]));
        way
    }

    pub fn start(&self) -> Maker {
        let base = Maker { words: self.look.has("passphrase"), signs: self.symbols.clone().unwrap_or_default(), ..Maker::default() };
        let (low, high) = base.bounds();
        let size = self.length.map_or(if base.words { 5 } else { 20 }, |size| whole(Some(size)) as usize);
        Maker { size: size.clamp(low, high), ..base }
    }

    pub fn tint(&self) -> &'static str {
        self.look.tone_or(crate::Color::Primary).text
    }

    pub fn corner_free(&self) -> bool {
        self.label.is_some() && !self.look.has("hide_label") && !["float", "notch", "inset"].iter().any(|word| self.look.has(word))
    }
}

impl Way {
    pub fn lock(&self, text: &str, score: &Score, fine: bool) -> &'static str {
        if self.locked > 0 {
            "jammed"
        } else if self.done {
            "done"
        } else if self.busy {
            "busy"
        } else if text.is_empty() || self.measured && score.level < 4 || !fine {
            "open"
        } else if self.measured || self.list.is_some() {
            "shut"
        } else {
            "kept"
        }
    }

    pub fn sheet(&self, uid: &str, confirm: bool, panel: bool) -> String {
        let mut all = String::from(CORE);
        let parts = [
            (self.meter.is_some() || panel, METER),
            (self.list.is_some(), LIST),
            (confirm, AGAIN),
            (panel, PANEL),
            (self.vault, VAULT),
            (self.cipher, CIPHER),
            (self.effect != "none" || self.last, REVEAL),
            (self.copy_for > 0 || panel, CLIP),
        ];
        parts.iter().filter(|(on, _)| *on).for_each(|(_, css)| all.push_str(css));
        if self.hide_after > 0 {
            all.push_str(&format!("[data-pw=\"{uid}\"] .ot-pw-eye[aria-pressed=true] .ot-pw-hoop circle{{animation:ot-pw-drain {}s linear forwards}}", self.hide_after));
        }
        if self.locked > 0 {
            all.push_str(&format!("[data-pw=\"{uid}\"] .ot-pw-jam{{animation:ot-pw-empty {}s linear forwards}}", self.jam));
        }
        all
    }
}

pub const LIGHT_LOCK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect x=\"4\" y=\"11\" width=\"16\" height=\"10\" rx=\"2.5\"/><path class=\"origin-[16px_11px] transition-transform duration-300 ease-out motion-reduce:transition-none group-has-[input:placeholder-shown]/field:-translate-y-0.5 group-has-[input:placeholder-shown]/field:rotate-[14deg]\" d=\"M8 11V7.5a4 4 0 0 1 8 0V11\"/><path d=\"M12 15v2\"/></svg>";
const LOCK: &str = "<svg class=\"ot-pw-lock\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><rect class=\"ot-pw-body\" x=\"4\" y=\"11\" width=\"16\" height=\"10\" rx=\"2.5\"/><path class=\"ot-pw-arm\" d=\"M8 11V7.5a4 4 0 0 1 8 0V11\"/><path class=\"ot-pw-hole\" d=\"M12 15v2\"/></svg>";
const DIAL: &str = "<svg class=\"ot-pw-dial\" viewBox=\"0 0 48 48\" fill=\"none\" stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle class=\"ot-pw-rim\" cx=\"24\" cy=\"24\" r=\"21\" stroke-width=\"2.5\"/><g class=\"ot-pw-notches\" stroke-width=\"1.6\"><circle cx=\"24\" cy=\"24\" r=\"16.5\" stroke-dasharray=\"1.2 7.44\" stroke-linecap=\"butt\" stroke-width=\"3.2\"/></g><g class=\"ot-pw-bolts\" stroke-width=\"4\"><path d=\"M24 5.5v-3\"/><path d=\"M42.5 24h3\"/><path d=\"M24 42.5v3\"/><path d=\"M5.500 24h-3\"/></g><g stroke-width=\"2.6\"><rect class=\"ot-pw-body\" x=\"17\" y=\"23\" width=\"14\" height=\"10\" rx=\"2.4\"/><path class=\"ot-pw-arm\" d=\"M20 23v-3a4 4 0 0 1 8 0v3\"/></g></svg>";
pub const EYE: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><g class=\"ot-pw-lid\"><path d=\"M2 12s3.600-7 10-7 10 7 10 7-3.600 7-10 7S2 12 2 12Z\"/><circle class=\"ot-pw-iris\" cx=\"12\" cy=\"12\" r=\"3\"/></g><path class=\"ot-pw-slash\" d=\"M4 3.500l16 17\"/></svg>";
pub const HOOP: &str = "<svg viewBox=\"0 0 32 32\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" aria-hidden=\"true\"><circle cx=\"16\" cy=\"16\" r=\"14.500\" transform=\"rotate(-90 16 16)\"/></svg>";
pub const TICK: &str = "<svg viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle class=\"ot-pw-disc\" cx=\"10\" cy=\"10\" r=\"8\" stroke-width=\"1.6\"/><path class=\"ot-pw-yes\" d=\"M6.200 10.300l2.600 2.600 5-5.600\" stroke-width=\"2.200\"/><path class=\"ot-pw-no\" d=\"M7 7l6 6M13 7l-6 6\" stroke-width=\"2.200\"/></svg>";
pub const CHAIN: &str = "<svg class=\"ot-pw-chain\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path class=\"ot-pw-link-a\" d=\"M10 13a5 5 0 0 0 7.500.500l3-3a5 5 0 0 0-7-7l-1.700 1.700\"/><path class=\"ot-pw-link-b\" d=\"M14 11a5 5 0 0 0-7.500-.500l-3 3a5 5 0 0 0 7 7l1.700-1.700\"/></svg>";
pub const FINGER: &str = "<svg class=\"ot-pw-finger\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.900\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M5.500 6.200A9 9 0 0 1 19 7\"/><path d=\"M4 15.500V12a8 8 0 0 1 1-3.900\"/><path d=\"M20 11v3.500c0 1.200-.100 2.300-.400 3.500\"/><path d=\"M8 18.500c.300-1.200.400-2.400.400-3.700V12a3.700 3.700 0 0 1 7.300-.700v3.200c0 2.200-.300 4.300-1.100 6.200\"/><path d=\"M12 12v3c0 2.100-.300 4.100-1 6\"/></svg>";
pub const DRIFT: &str = "9F 3A C7 1E 5B D2 08 E4 6C A1 77 F0 2D 94 BE 43 E9 1B 60 CA 35 8F D6 0C 52 AD F8 21 7E B3 49 90 9F 3A C7 1E 5B D2 08 E4 6C A1 77 F0 2D 94 BE 43 E9 1B 60 CA 35 8F D6 0C 52 AD F8 21 7E B3 49 90";

const COLORS: &str = "[--pw-1:#dc2626] [--pw-2:#b45309] [--pw-3:#4d7c0f] [--pw-4:#047857] [--pw-m:#57534e] [--pw-k:#1c1917] [--pw-r:rgb(28_25_23/0.1)] [--pw-s:#fff] [--pw-d:#0369a1] [--pw-g:#be185d] dark:[--pw-d:#7dd3fc] dark:[--pw-g:#f9a8d4] dark:[--pw-1:#f87171] dark:[--pw-2:#fbbf24] dark:[--pw-3:#a3e635] dark:[--pw-4:#34d399] dark:[--pw-m:#a8a29e] dark:[--pw-k:#f5f5f4] dark:[--pw-r:rgb(255_255_255/0.14)] dark:[--pw-s:#1c1917]";

const CORE: &str = "\
:where(.ot-pw){--pw-c:var(--pw-m)}:where(.ot-pw,.ot-pw-meter)[data-level=\"1\"]{--pw-c:var(--pw-1)}:where(.ot-pw,.ot-pw-meter)[data-level=\"2\"]{--pw-c:var(--pw-2)}:where(.ot-pw,.ot-pw-meter)[data-level=\"3\"]{--pw-c:var(--pw-3)}:where(.ot-pw,.ot-pw-meter)[data-level=\"4\"]{--pw-c:var(--pw-4)}\
@keyframes ot-pw-odd{15%,55%{translate:-7px 0}35%,75%{translate:7px 0}}@keyframes ot-pw-even{15%,55%{translate:-7px 0}35%,75%{translate:7px 0}}\
@keyframes ot-pw-drain{from{stroke-dashoffset:0}to{stroke-dashoffset:-92}}@keyframes ot-pw-empty{from{scale:1 1}to{scale:0 1}}@keyframes ot-pw-in{from{opacity:0;translate:0 -.35em}}@keyframes ot-pw-pop{from{opacity:0;scale:.5}70%{scale:1.12}}\
@keyframes ot-pw-clunk{0%{scale:1}40%{scale:1.22}70%{scale:.94}}@keyframes ot-pw-seal{from{translate:-110% 0}to{translate:330% 0}}@keyframes ot-pw-beam{0%{left:-16%}50%{left:100%}100%{left:-16%}}@keyframes ot-pw-hum{50%{opacity:.35}}@keyframes ot-pw-blink{40%{scale:1 .1}}@keyframes ot-pw-wake{40%{scale:1 .1}}\
.ot-pw .ot-icon{color:var(--pw-m)}.ot-pw-arm{transform-box:view-box;transform-origin:67% 46%}.ot-pw[data-lock=open] .ot-pw-arm{transform:translateY(-2px) rotate(16deg)}.ot-pw-body{fill:transparent}.ot-pw :is(.ot-pw-lock,.ot-pw-chain){overflow:visible}.ot-pw :is(.ot-pw-eye,.ot-pw-clip):has(.ot-pw-hoop){border-radius:999px}\
.ot-pw:is([data-lock=shut],[data-lock=done]) .ot-icon{color:var(--pw-4)}.ot-pw:is([data-lock=shut],[data-lock=done]) .ot-pw-body{fill:color-mix(in oklab,currentColor 22%,transparent)}.ot-pw[data-lock=done] .ot-pw-arm{transform:translateY(-3px) rotate(24deg)}\
.ot-pw[data-lock=jammed] .ot-icon{color:var(--pw-1)}.ot-pw[data-lock=done]>.ot-box{border-color:var(--pw-4);box-shadow:0 0 0 4px color-mix(in oklab,var(--pw-4) 16%,transparent)}\
.ot-pw-seal,.ot-pw-scan{overflow:hidden}.ot-pw-seal::after{content:\"\";position:absolute;inset:0 auto 0 0;width:32%;translate:-110% 0;background:linear-gradient(100deg,transparent,color-mix(in oklab,var(--pw-4) 34%,transparent),transparent)}\
.ot-pw-scan{opacity:0;background:repeating-linear-gradient(90deg,transparent 0 11px,color-mix(in oklab,currentColor 9%,transparent) 11px 12px);transition:opacity .3s}.ot-pw-scan::after{content:\"\";position:absolute;inset:0 auto 0 -16%;width:16%;background:linear-gradient(90deg,transparent,color-mix(in oklab,currentColor 30%,transparent));border-right:2px solid currentColor}.ot-pw[data-lock=busy] .ot-pw-scan{opacity:1}\
.ot-pw-jam{position:absolute;inset:auto .9rem 0;height:3px;border-radius:9px;background:var(--pw-1);transform-origin:0 50%}\
.ot-pw-eye{position:relative}.ot-pw-slash{stroke-dasharray:24 40;stroke-dashoffset:26}.ot-pw-eye[aria-pressed=true] .ot-pw-slash{stroke-dashoffset:0}.ot-pw-lid{transform-box:view-box;transform-origin:50% 50%}.ot-pw-iris{fill:currentColor;fill-opacity:0}.ot-pw-eye[aria-pressed=true] .ot-pw-iris{fill-opacity:.3}\
.ot-pw-eye[data-hold=true]{touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none}.ot-pw-hoop{position:absolute;inset:-1px;opacity:0;pointer-events:none;color:var(--pw-c)}.ot-pw-hoop svg{width:100%!important;height:100%!important}.ot-pw-eye .ot-pw-hoop circle{stroke-dasharray:92}.ot-pw-eye[aria-pressed=true] .ot-pw-hoop{opacity:1}\
.ot-pw-pill{display:inline-flex;flex-shrink:0;align-items:center;gap:.25em;max-width:9rem;border-radius:.5rem;padding:.2em .5em;font-size:.75rem;line-height:1.25;font-weight:600;color:var(--pw-2);background:color-mix(in oklab,var(--pw-2) 14%,transparent)}.ot-pw .ot-pw-pill svg{width:.95em;height:.95em}\
.ot-pw-note{display:inline-flex;align-items:center;gap:.4em;color:var(--pw-m)}.ot-pw-note[data-tone=warn]{color:var(--pw-2)}.ot-pw-note[data-tone=bad]{color:var(--pw-1)}.ot-pw-note svg{width:1.1em;height:1.1em}.ot-pw-foot{display:flex;flex-wrap:wrap;align-items:center;gap:.25rem 1rem;min-width:0;font-size:.75rem;line-height:1.25rem;font-weight:500}\
.ot-pw-pips{display:inline-flex;gap:.25em}.ot-pw-pips>*{width:.5em;height:.5em;border-radius:50%;background:currentColor;transition:scale .35s,opacity .35s}.ot-pw-pips>[data-on=false]{opacity:.25;scale:.7}\
.ot-pw-or{display:flex;align-items:center;gap:.75rem;color:var(--pw-m);font-size:.75rem}.ot-pw-or::before,.ot-pw-or::after{content:\"\";flex:1;height:1px;background:var(--pw-r)}\
.ot-pw-key{position:relative;overflow:hidden}.ot-pw-key::after{content:\"\";position:absolute;inset:-40% 0 auto;height:40%;pointer-events:none;background:linear-gradient(transparent,color-mix(in oklab,currentColor 14%,transparent));border-bottom:1px solid color-mix(in oklab,currentColor 45%,transparent);opacity:0}@keyframes ot-pw-read{0%{inset-block-start:-40%;opacity:1}100%{inset-block-start:100%;opacity:1}}\
@media(pointer:coarse){.ot-pw .ot-pw-tap{position:relative}.ot-pw .ot-pw-tap::before{content:\"\";position:absolute;inset:-.55rem -.3rem}}\
@media(prefers-reduced-motion:no-preference){.ot-pw-arm{transition:transform .45s cubic-bezier(.3,1.7,.5,1)}.ot-pw-body{transition:fill .4s}.ot-pw .ot-icon{transition:color .4s}.ot-pw:is([data-lock=shut],[data-lock=done]) .ot-icon svg{animation:ot-pw-clunk .45s ease-out}.ot-pw:is([data-lock=shut],[data-lock=done]) .ot-pw-seal::after{animation:ot-pw-seal .9s ease-out}\
.ot-pw[data-lock=busy] .ot-pw-scan::after{animation:ot-pw-beam 2.2s ease-in-out infinite}.ot-pw[data-lock=busy] .ot-pw-hole{animation:ot-pw-hum .9s ease-in-out infinite}\
.ot-pw[data-shake=odd]>.ot-box{animation:ot-pw-odd .42s}.ot-pw[data-shake=even]>.ot-box{animation:ot-pw-even .42s}.ot-pw-slash,.ot-pw-iris{transition:stroke-dashoffset .3s ease-out,fill-opacity .3s}.ot-pw-eye[aria-pressed=true] .ot-pw-lid{animation:ot-pw-blink .32s}.ot-pw-eye[data-used=true][aria-pressed=false] .ot-pw-lid{animation:ot-pw-wake .32s}\
.ot-pw-pill{animation:ot-pw-pop .3s ease-out}.ot-pw-note{animation:ot-pw-in .3s ease-out}.ot-pw-key:is(:hover,:focus-visible)::after{animation:ot-pw-read 1.1s ease-in-out}}";

const METER: &str = "\
@keyframes ot-pw-w1{from{opacity:0;translate:0 .5em}}@keyframes ot-pw-w2{from{opacity:0;translate:0 .5em}}@keyframes ot-pw-w3{from{opacity:0;translate:0 .5em}}@keyframes ot-pw-w4{from{opacity:0;translate:0 .5em}}\
.ot-pw-meter{display:grid;gap:.375rem;min-width:0}.ot-pw-line{display:flex;align-items:baseline;justify-content:space-between;gap:.75rem;min-height:1.25rem;font-size:.75rem;line-height:1.25rem;color:var(--pw-m)}.ot-pw-line>b{flex-shrink:0;font-weight:600;color:var(--pw-c)}\
.ot-pw-bars{display:flex;gap:.25rem}.ot-pw-bars>*{position:relative;height:.3rem;flex:1;overflow:hidden;border-radius:9px;background:var(--pw-r)}.ot-pw-bars>*::after{content:\"\";position:absolute;inset:0;border-radius:inherit;background:var(--pw-c);transform:translateX(-101%)}.ot-pw-bars>[data-on=true]::after{transform:none}\
.ot-pw-bar{height:.4rem;overflow:hidden;border-radius:9px;background:var(--pw-r);color:var(--pw-c)}.ot-pw-bar svg{display:block;width:100%;height:100%;stroke:currentColor}\
.ot-pw-gauge{position:relative;display:grid;flex-shrink:0;place-items:center;width:1.75rem;height:1.75rem;border-radius:50%;box-shadow:inset 0 0 0 2px var(--pw-r);color:var(--pw-c);font-size:.7rem;font-weight:700}.ot-pw .ot-pw-gauge svg{position:absolute;inset:0;width:100%;height:100%;stroke:currentColor;stroke-width:4}.ot-pw .ot-pw-gauge circle{stroke-width:3.4}\
.ot-pw[data-meter=glow]:not([data-level=\"0\"])>.ot-box{border-color:var(--pw-c);box-shadow:0 0 0 4px color-mix(in oklab,var(--pw-c) 14%,transparent),0 10px 34px -12px var(--pw-c)}.ot-pw[data-meter=glow][data-level=\"4\"]>.ot-box{box-shadow:0 0 0 4px color-mix(in oklab,var(--pw-c) 20%,transparent),0 12px 44px -8px var(--pw-c)}\
.ot-pw-big{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 .6rem;min-height:1.75rem;color:var(--pw-m);font-size:.8rem;line-height:1.25rem}.ot-pw-big>b{font-size:1.15rem;line-height:1.75rem;font-weight:700;letter-spacing:-.01em;color:var(--pw-c)}\
@media(prefers-reduced-motion:no-preference){.ot-pw-bars>*::after{transition:transform .5s cubic-bezier(.3,.9,.3,1),background-color .4s}.ot-pw-bars>:nth-child(2)::after{transition-delay:60ms}.ot-pw-bars>:nth-child(3)::after{transition-delay:.12s}.ot-pw-bars>:nth-child(4)::after{transition-delay:.18s}.ot-pw-bar,.ot-pw-gauge{transition:color .4s}.ot-pw-bar path,.ot-pw-gauge circle{transition:stroke-dashoffset .5s cubic-bezier(.3,.9,.3,1)}.ot-pw[data-meter=glow]>.ot-box{transition:box-shadow .5s,border-color .5s}\
.ot-pw[data-level=\"1\"] .ot-pw-word{animation:ot-pw-w1 .3s ease-out}.ot-pw[data-level=\"2\"] .ot-pw-word{animation:ot-pw-w2 .3s ease-out}.ot-pw[data-level=\"3\"] .ot-pw-word{animation:ot-pw-w3 .3s ease-out}.ot-pw[data-level=\"4\"] .ot-pw-word{animation:ot-pw-w4 .3s ease-out}}";

const LIST: &str = "\
.ot-pw-wants{display:grid;gap:.3rem 1rem;margin:0;padding:0;list-style:none;font-size:.75rem;line-height:1.25rem;color:var(--pw-m)}.ot-pw-wants>li{display:flex;align-items:center;gap:.5rem;min-width:0}.ot-pw-wants>[data-ok=true]{color:var(--pw-4)}\
.ot-pw-wants svg,.ot-pw-mark svg{width:1.05rem;height:1.05rem;flex-shrink:0;display:block}.ot-pw-disc{stroke-opacity:.45;fill:currentColor;fill-opacity:0}.ot-pw-yes,.ot-pw-no{stroke-dasharray:17;stroke-dashoffset:17;stroke-opacity:0}[data-ok=true]>*>svg>.ot-pw-yes{stroke-dashoffset:0;stroke-opacity:1}[data-ok=true]>*>svg>.ot-pw-disc{stroke-opacity:1;fill-opacity:.14}\
.ot-pw-wants[data-look=chips]{display:flex;flex-wrap:wrap;gap:.375rem}.ot-pw-wants[data-look=chips]>li{gap:.35rem;border-radius:99px;padding:.15rem .65rem .15rem .35rem;background:color-mix(in oklab,var(--pw-k) 6%,transparent)}.ot-pw-wants[data-look=chips]>[data-ok=true]{background:color-mix(in oklab,var(--pw-4) 13%,transparent)}\
@media(min-width:30rem){.ot-pw-wants[data-look=grid]{grid-template-columns:1fr 1fr}}\
.ot-pw-float{position:absolute;inset:100% 0 auto;z-index:40;margin-top:.5rem;padding:.85rem 1rem 1rem;border-radius:1rem;color:var(--pw-k);background:var(--pw-s);border:1px solid var(--pw-r);box-shadow:0 24px 60px -16px rgb(0 0 0/.4);opacity:0;visibility:hidden;translate:0 -.5rem;scale:.98;transform-origin:50% 0}.ot-pw .ot-box:has(input:focus)>.ot-pw-float{opacity:1;visibility:visible;translate:0 0;scale:1}\
.ot-pw-float>p{display:flex;justify-content:space-between;margin:0 0 .5rem;font-size:.8rem;line-height:1.25rem;font-weight:600}.ot-pw-float>p>span{font-weight:500;color:var(--pw-m);font-variant-numeric:tabular-nums}.ot-pw-way{height:.25rem;margin-bottom:.7rem;overflow:hidden;border-radius:9px;background:var(--pw-r);color:var(--pw-4)}.ot-pw .ot-pw-way svg{display:block;width:100%;height:100%;stroke:currentColor}\
@media(prefers-reduced-motion:no-preference){.ot-pw-wants>li{transition:color .3s,background-color .3s}.ot-pw-yes{transition:stroke-dashoffset .35s ease-out .05s,stroke-opacity .1s}.ot-pw-disc{transition:fill-opacity .3s,stroke-opacity .3s}@keyframes ot-pw-tick{50%{scale:1.3}}.ot-pw-wants>[data-ok=true] svg{animation:ot-pw-tick .35s ease-out}.ot-pw-way path{transition:stroke-dashoffset .4s cubic-bezier(.3,.9,.3,1)}.ot-pw-float{transition:opacity .2s,translate .3s cubic-bezier(.3,1.3,.5,1),scale .3s cubic-bezier(.3,1.3,.5,1),visibility .2s}}";

const AGAIN: &str = "\
.ot-pw-again{display:grid;gap:.375rem;min-width:0;margin-top:.5rem}.ot-pw-again .ot-pw-rail{position:absolute;inset:auto .9rem 0;height:3px;overflow:hidden;border-radius:9px;color:var(--pw-m);opacity:0}.ot-pw .ot-pw-rail svg{display:block;width:100%;height:100%;stroke:currentColor}\
.ot-pw-again:is([data-match=going],[data-match=no]) .ot-pw-rail{opacity:1}.ot-pw-again[data-match=no] .ot-pw-rail{color:var(--pw-1)}.ot-pw-again[data-match=yes] .ot-pw-twin{border-color:var(--pw-4);box-shadow:0 0 0 4px color-mix(in oklab,var(--pw-4) 14%,transparent)}\
.ot-pw-mate{display:inline-flex;flex-shrink:0;color:var(--pw-m)}.ot-pw-link-a{transform:translate(1.6px,-1.6px)}.ot-pw-link-b{transform:translate(-1.6px,1.6px)}.ot-pw-again[data-match=yes] .ot-pw-mate{color:var(--pw-4)}.ot-pw-again[data-match=no] .ot-pw-mate{color:var(--pw-1)}.ot-pw-again[data-match=yes] :is(.ot-pw-link-a,.ot-pw-link-b){transform:none}.ot-pw-again[data-match=no] .ot-pw-link-a{transform:translate(3px,-3px)}.ot-pw-again[data-match=no] .ot-pw-link-b{transform:translate(-3px,3px)}\
.ot-pw-mark{display:inline-flex;flex-shrink:0;color:var(--pw-4)}.ot-pw-mark .ot-pw-disc{stroke-opacity:0;fill:currentColor;fill-opacity:0}.ot-pw-mark :is(.ot-pw-yes,.ot-pw-no){stroke-dasharray:17;stroke-dashoffset:17;stroke-opacity:0}[data-match=yes] .ot-pw-mark .ot-pw-yes,[data-match=no] .ot-pw-mark .ot-pw-no{stroke-dashoffset:0;stroke-opacity:1}[data-match=no] .ot-pw-mark{color:var(--pw-1)}:is([data-match=yes],[data-match=no]) .ot-pw-mark .ot-pw-disc{fill-opacity:.15}\
.ot-pw-same{min-height:1.25rem;margin:0;font-size:.75rem;line-height:1.25rem;font-weight:500;color:var(--pw-m)}[data-match=yes]>.ot-pw-same{color:var(--pw-4)}[data-match=no]>.ot-pw-same{color:var(--pw-1)}\
@keyframes ot-pw-meet{40%{scale:1.3;rotate:-10deg}}@media(prefers-reduced-motion:no-preference){.ot-pw-link-a,.ot-pw-link-b{transition:transform .4s cubic-bezier(.3,1.7,.5,1)}.ot-pw-again[data-match=yes] .ot-pw-chain{animation:ot-pw-meet .45s ease-out .1s}.ot-pw-rail path{transition:stroke-dashoffset .3s cubic-bezier(.3,.9,.3,1)}.ot-pw-rail{transition:opacity .3s}.ot-pw-mark :is(.ot-pw-yes,.ot-pw-no){transition:stroke-dashoffset .35s ease-out,stroke-opacity .1s}\
.ot-pw-again[data-match=no] .ot-pw-twin{animation:ot-pw-odd .42s}.ot-pw-again[data-match=no][data-shake=even] .ot-pw-twin{animation-name:ot-pw-even}}";

const PANEL: &str = "\
@keyframes ot-pw-even-in{from{opacity:0;translate:0 -.7em;filter:blur(3px)}}@keyframes ot-pw-odd-in{from{opacity:0;translate:0 .7em;filter:blur(3px)}}@keyframes ot-pw-spin-odd{to{rotate:360deg}}@keyframes ot-pw-spin-even{to{rotate:360deg}}\
.ot-pw-made{position:relative;display:grid;align-content:center;min-height:5.25rem;padding:.75rem 2.9rem .75rem .9rem;border-radius:.9rem;background:color-mix(in oklab,var(--pw-k) 5%,transparent);font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:1.02rem;line-height:1.5rem;overflow-wrap:anywhere;color:var(--pw-k)}.ot-pw-made code{font:inherit;user-select:all}.ot-pw-made code>*{display:inline-block}.ot-pw-made [data-sort=digit]{color:var(--pw-d)}.ot-pw-made [data-sort=sign]{color:var(--pw-g)}\
.ot-pw-sets{display:flex;flex-wrap:wrap;gap:.4rem}.ot-pw-set{display:inline-flex;align-items:center;min-height:2rem;padding:0 .75rem;border-radius:99px;border:1px solid var(--pw-r);font-size:.78rem;font-weight:600;color:var(--pw-m);cursor:pointer}.ot-pw-set[aria-pressed=true]{color:var(--pw-s);background:var(--pw-k);border-color:transparent}.ot-pw-set:focus-visible,.ot-pw-half:focus-visible{outline:2px solid currentColor;outline-offset:2px}\
.ot-pw-halves{position:relative;display:grid;grid-template-columns:1fr 1fr;padding:3px;border-radius:.75rem;background:color-mix(in oklab,var(--pw-k) 7%,transparent)}.ot-pw-halves::before{content:\"\";position:absolute;inset:3px 50% 3px 3px;border-radius:.6rem;background:var(--pw-s);box-shadow:0 1px 3px rgb(0 0 0/.2)}.ot-pw-halves[data-words=true]::before{translate:100% 0}.ot-pw-half{position:relative;min-height:1.9rem;padding:0 .7rem;border-radius:.6rem;font-size:.78rem;font-weight:600;color:var(--pw-m);cursor:pointer}.ot-pw-half[aria-pressed=true]{color:var(--pw-k)}\
@media(pointer:coarse){.ot-pw-set,.ot-pw-half,.ot-pw .ot-pw-act{min-height:2.75rem}}\
@media(prefers-reduced-motion:no-preference){.ot-pw-halves::before{transition:translate .3s cubic-bezier(.3,1.3,.5,1)}.ot-pw-set{transition:background-color .2s,color .2s,scale .2s}.ot-pw-set:active{scale:.94}.ot-pw-made[data-turn=even] code>*{animation:ot-pw-even-in .35s cubic-bezier(.3,1.3,.5,1) backwards}.ot-pw-made[data-turn=odd] code>*{animation:ot-pw-odd-in .35s cubic-bezier(.3,1.3,.5,1) backwards}\
.ot-pw-made code>:nth-child(4n+2){animation-delay:40ms}.ot-pw-made code>:nth-child(4n+3){animation-delay:80ms}.ot-pw-made code>:nth-child(4n){animation-delay:.12s}.ot-pw-made code>:nth-child(n+9){animation-delay:.14s}.ot-pw-made code>:nth-child(n+17){animation-delay:.2s}.ot-pw-made code>:nth-child(n+25){animation-delay:.26s}.ot-pw-made[data-turn=even] .ot-pw-roll svg{animation:ot-pw-spin-even .5s cubic-bezier(.3,1.2,.5,1)}.ot-pw-made[data-turn=odd] .ot-pw-roll svg{animation:ot-pw-spin-odd .5s cubic-bezier(.3,1.2,.5,1)}}";

const VAULT: &str = "\
.ot-pw .ot-icon .ot-pw-dial{width:2.1em!important;height:2.1em!important;margin-block:-.4em;margin-inline-start:-.25em;overflow:visible}.ot-pw-rim{stroke-opacity:.28}.ot-pw-notches,.ot-pw-bolts>*{transform-box:view-box;transform-origin:50% 50%}.ot-pw-notches{stroke-opacity:.6}.ot-pw-bolts{color:var(--pw-c)}.ot-pw-bolts>*{stroke:var(--pw-c);transform:scale(.6);opacity:0}\
.ot-pw[data-level=\"1\"] .ot-pw-bolts>:nth-child(-n+1),.ot-pw[data-level=\"2\"] .ot-pw-bolts>:nth-child(-n+2),.ot-pw[data-level=\"3\"] .ot-pw-bolts>:nth-child(-n+3),.ot-pw[data-level=\"4\"] .ot-pw-bolts>*{transform:none;opacity:1}.ot-pw .ot-pw-dial .ot-pw-arm{transform-origin:58% 48%}\
.ot-pw[data-turn=\"1\"] .ot-pw-notches{transform:rotate(47deg)}.ot-pw[data-turn=\"2\"] .ot-pw-notches{transform:rotate(-28deg)}.ot-pw[data-turn=\"3\"] .ot-pw-notches{transform:rotate(95deg)}.ot-pw[data-turn=\"4\"] .ot-pw-notches{transform:rotate(12deg)}.ot-pw[data-turn=\"5\"] .ot-pw-notches{transform:rotate(-70deg)}\
@media(prefers-reduced-motion:no-preference){.ot-pw-notches{transition:transform .55s cubic-bezier(.3,1.4,.5,1)}.ot-pw-bolts>*{transition:transform .4s cubic-bezier(.3,1.8,.5,1),opacity .2s,stroke .4s}@keyframes ot-pw-turn{to{rotate:360deg}}.ot-pw[data-lock=busy] .ot-pw-notches{transform-box:view-box;animation:ot-pw-turn 2.4s linear infinite}}";

const CIPHER: &str = "\
@keyframes ot-pw-drift{to{translate:-50% 0}}.ot-pw-cipher{overflow:hidden;display:flex;align-items:center;mask:linear-gradient(90deg,transparent 25%,#000 55%,#000 65%,transparent 84%);opacity:.18}.ot-pw-cipher>span{flex-shrink:0;white-space:nowrap;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.8em;letter-spacing:.14em}.ot-pw .ot-box:focus-within>.ot-pw-cipher,.ot-pw[data-lock=busy] .ot-pw-cipher{opacity:.3}\
@media(prefers-reduced-motion:no-preference){.ot-pw-cipher{transition:opacity .4s}.ot-pw-cipher>span{animation:ot-pw-drift 60s linear infinite}.ot-pw .ot-box:focus-within>.ot-pw-cipher>span{animation-duration:24s}.ot-pw[data-lock=busy] .ot-pw-cipher>span{animation-duration:7s}}";

const REVEAL: &str = "\
.ot-pw-over{position:absolute;inset:0;display:flex;align-items:center;justify-content:flex-end;overflow:hidden;white-space:pre;pointer-events:none}.ot-pw .ot-pw-over>span{flex:none;align-self:auto;margin-right:auto}\
@media(prefers-reduced-motion:reduce){.ot-pw-over[data-for=scramble]{display:none}}@keyframes ot-pw-fog{from{filter:blur(9px);opacity:.2}}@keyframes ot-pw-mist{from{filter:blur(9px);opacity:.2}}@keyframes ot-pw-wipe{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}@keyframes ot-pw-wipe-back{from{clip-path:inset(0 0 0 100%)}to{clip-path:inset(0)}}@keyframes ot-pw-letter{from{scale:1.5}}\
@media(prefers-reduced-motion:no-preference){.ot-pw:has(.ot-pw-over) .ot-well>input{color:transparent!important;caret-color:var(--pw-k)}.ot-pw-over b{display:inline-block;animation:ot-pw-letter .2s ease-out}\
.ot-pw[data-effect=blur][data-shown=true] .ot-well>input{animation:ot-pw-fog .4s ease-out}.ot-pw[data-effect=blur][data-shown=false] .ot-well>input{animation:ot-pw-mist .4s ease-out}.ot-pw[data-effect=wipe][data-shown=true] .ot-well>input{animation:ot-pw-wipe .45s cubic-bezier(.3,.9,.3,1)}.ot-pw[data-effect=wipe][data-shown=false] .ot-well>input{animation:ot-pw-wipe-back .45s cubic-bezier(.3,.9,.3,1)}}\
@media(prefers-reduced-motion:reduce){.ot-pw:has(.ot-pw-over[data-for=letter]) .ot-well>input{color:transparent!important;caret-color:var(--pw-k)}}";

const CLIP: &str = "\
.ot-pw-clip{position:relative;font-size:.68rem;font-weight:700;font-variant-numeric:tabular-nums}.ot-pw-clip .ot-pw-hoop{opacity:1;inset:0;color:var(--pw-4)}.ot-pw-clip .ot-pw-hoop svg{stroke:currentColor}@media(prefers-reduced-motion:no-preference){.ot-pw-clip .ot-pw-hoop circle{transition:stroke-dashoffset 1s linear}}";

pub const PANEL_BOX: &str = "w-[min(23rem,calc(100vw-1.5rem))] rounded-2xl p-4";
pub const FORGOT: &str = "ot-pw-tap ml-auto shrink-0 rounded text-xs font-medium underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2";
pub const KEY: &str = "ot-pw-key flex min-h-11 w-full cursor-pointer items-center justify-center gap-2.5 border border-stone-900/15 bg-white px-4 text-sm font-semibold text-stone-800 shadow-sm transition hover:border-stone-900/30 hover:bg-stone-50 active:scale-[0.99] focus-visible:outline-2 focus-visible:outline-offset-2 disabled:cursor-not-allowed disabled:opacity-60 dark:border-white/15 dark:bg-white/[0.06] dark:text-stone-100 dark:hover:border-white/30 dark:hover:bg-white/10 [&_svg]:size-5";

#[macro_export]
macro_rules! password {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => { $crate::__pw_weigh!([$($o)*] $p [$($a)*] [$($b)*] [$($o)*]) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start password Password; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start password Password; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_go {
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; check : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o check ($crate::kit::entry::checker($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; enter : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o enter ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; settle : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o settle ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; onunit : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o onunit ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; stop : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o stop ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; onstrength : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o onstrength ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; onunlock : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o onunlock ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; passkey : $v:expr $(, $($r:tt)*)?) => { $crate::__pw_go!(@give $cb $p $a $b $o passkey ($crate::kit::entry::teller($v)); $($($r)*)?) };
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; valid : $v:expr $(, $($r:tt)*)?) => {{
        let __valid: State<bool> = $v;
        $crate::__pw_go!(@give $cb $p $a $b $o valid (::std::rc::Rc::new(move |__ok: bool| __valid.set(__ok)) as $crate::kit::entry::Flag); $($($r)*)?)
    }};
    ($cb:ident $p:ident $a:tt $b:tt [$($o:tt)*]; rule : $v:expr $(, $($r:tt)*)?) => {{
        $p.add_rule($v);
        $crate::__go!(@go $cb Password $p $a $b [$($o)* rule]; $($($r)*)?)
    }};
    (@give $cb:ident $p:ident $a:tt $b:tt [$($o:tt)*] $k:ident ($v:expr); $($r:tt)*) => {{
        $p.$k = ::core::option::Option::Some($v);
        $crate::__go!(@go $cb Password $p $a $b [$($o)* $k]; $($r)*)
    }};
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; $k:ident : $v:expr $(, $($r:tt)*)?) => {
        $crate::__pw_go!(@give $cb $p $a $b $o $k (::core::convert::Into::into($v)); $($($r)*)?)
    };
    ($cb:ident $p:ident $a:tt $b:tt [$($o:tt)*]; $w:ident $(, $($r:tt)*)?) => {{
        const _: () = $crate::must($crate::kit::Password::<()>::WORDS, ::core::stringify!($w));
        $p.look.set_in(::core::stringify!($w), $crate::kit::Password::<()>::WORDS);
        $crate::__go!(@go $cb Password $p $a $b [$($o)* ($w)]; $($($r)*)?)
    }};
    ($cb:ident $p:ident $a:tt $b:tt $o:tt; $v:expr $(, $($r:tt)*)?) => {{
        $p.kids.push(::core::convert::Into::into($v));
        $crate::__go!(@go $cb Password $p $a $b $o; $($($r)*)?)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_weigh {
    ([] $p:ident $a:tt $b:tt $o:tt) => {{
        let mut __field = $p.plain();
        $crate::__light_field!(__field $a $b)
    }};
    ([label $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([loading $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([placeholder $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([hint $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([icon $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([end $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([kind $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([max $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([keys $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([autocomplete $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([input_class $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([box_class $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([label_class $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([($(clear)? $(required)? $(disabled)? $(readonly)? $(underline)? $(autofocus)? $(eye)? $(loading)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(gradient)? $(glass)? $(dashed)? $(shadow)? $(flat)? $(bordered)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__pw_weigh!([$($o)*] $($n)*) };
    ([$rich:tt $($o:tt)*] $p:ident $a:tt [$b:expr] $all:tt) => { $crate::kit::entry::stage(|| {
        let __wire = $crate::kit::secret::Wire::new(
            move || ::std::string::ToString::to_string(&$b.get()),
            move |__text: ::std::string::String| if let ::core::result::Result::Ok(__new) = __text.parse() { $b.set(__new) },
        );
        $crate::__pw_rich!($p $a __wire $all)
    }) };
    ([$rich:tt $($o:tt)*] $p:ident $a:tt [] $all:tt) => { $crate::kit::entry::stage(|| {
        let __own: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        let __wire = $crate::kit::secret::Wire::new(move || __own.get(), move |__text: ::std::string::String| __own.set(__text));
        $crate::__pw_rich!($p $a __wire $all)
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_has {
    (generator [] $yes:tt {$($no:tt)*}) => { $($no)* };
    (generator [(generator) $($o:tt)*] {$($yes:tt)*} $no:tt) => { $($yes)* };
    (confirm [] $yes:tt {$($no:tt)*}) => { $($no)* };
    (confirm [(confirm) $($o:tt)*] {$($yes:tt)*} $no:tt) => { $($yes)* };
    (confirm [confirm $($o:tt)*] {$($yes:tt)*} $no:tt) => { $($yes)* };
    ($what:ident [$other:tt $($o:tt)*] $yes:tt $no:tt) => { $crate::__pw_has!($what [$($o)*] $yes $no) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_is {
    ($node:expr, $class:literal) => {
        ::core::matches!($node, Node::Element { attrs, .. } if attrs.iter().any(|__attr| __attr.name == "class" && ::core::matches!(&__attr.value, ::otttter::Value::Text(__text) if __text.split(' ').any(|__one| __one == $class))))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_wants {
    ($lines:expr, $look:expr) => {
        ul![class: "ot-pw-wants", data-look: $look, $lines.into_iter().map(|(__ok, __words)| li![data-ok: __ok.to_string(),
            span![class: "inline-flex", aria-hidden: "true", markup($crate::kit::secret::TICK)], span![class: "min-w-0", __words], __ok.then(|| span![class: "sr-only", " (done)"]),
        ]).collect::<::std::vec::Vec<Node>>()]
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_clip {
    ($now:ident $left:ident) => {
        ($now.clip > 0).then(|| span![class: "ot-pw-hoop", aria-hidden: "true", $crate::__vis!($crate::kit::fx::ring(f64::from($now.clip) * 100.0 / f64::from($left)))])
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_panel {
    ($p:ident $id:ident $way:ident $now:ident $start:ident $fill:ident $copy:ident $wipe:ident $left:ident) => {{
        let __maker: State<$crate::kit::secret::Maker> = state($start.clone());
        let __size: State<usize> = state($start.size);
        let __remake: ::std::rc::Rc<dyn Fn()> = ::std::rc::Rc::new(move || {
            let mut __next = __maker.get();
            __next.size = __size.get();
            __next.made = __next.make(&|__count| crypto::random_bytes(__count));
            __next.turn = __next.turn.wrapping_add(1);
            __maker.set(__next);
        });
        {
            let __remake = ::std::rc::Rc::clone(&__remake);
            effect(__size.get(), move || if __maker.with(|__maker| !__maker.made.is_empty() && __maker.size != __size.get()) { __remake() });
        }
        let __one = __maker.get();
        let (__low, __high) = __one.bounds();
        let __panel_id = ::std::format!("{}-maker", $id);
        let __grade = $crate::kit::secret::score(&__one.made, &[]);
        let (__tone, __size_now) = ($p.look.tone_or($crate::Color::Primary), __one.size);
        let __trigger: Node = {
            let __remake = ::std::rc::Rc::clone(&__remake);
            button![class: $crate::kit::cx(&[$crate::kit::entry::TOOL, "ot-pw-tap"]), "type": "button", aria-label: "Open the password generator", "title": "Password generator", aria-haspopup: "dialog", "popovertarget": __panel_id.clone(), disabled: $way.off,
                onclick: move |_| if __maker.with(|__maker| __maker.made.is_empty()) { __remake() }, markup($crate::icons::wand().to_string())]
        };
        let __half = |__name: &'static str, __words: bool| -> Node {
            let __remake = ::std::rc::Rc::clone(&__remake);
            button![class: "ot-pw-half", "type": "button", aria-pressed: (__one.words == __words).to_string(), onclick: move |_| if __maker.with(|__maker| __maker.words != __words) {
                __maker.update(|__maker| {
                    __maker.words = __words;
                    __maker.size = if __words { 5 } else { 20 };
                });
                __size.set(if __words { 5 } else { 20 });
                __remake();
            }, __name]
        };
        let __halves = div![class: "ot-pw-halves", data-words: __one.words.to_string(), role: "group", aria-label: "Kind of password", __half("Characters", false), __half("Words", true)];
        let __sets: ::std::vec::Vec<Node> = __one.switches().iter().map(|&(__key, __name, __about)| {
            let __remake = ::std::rc::Rc::clone(&__remake);
            button![class: "ot-pw-set", "type": "button", "title": __about, aria-label: __about, aria-pressed: __one.has(__key).to_string(), onclick: move |_| {
                __maker.update(|__maker| __maker.flip(__key));
                __remake();
            }, __name]
        }).collect();
        let __made = {
            let (__letters, __remake) = (__one.made.chars().map(|__c| span![data-sort: $crate::kit::secret::sort_of(__c), __c.to_string()]).collect::<::std::vec::Vec<Node>>(), ::std::rc::Rc::clone(&__remake));
            div![class: "ot-pw-made", data-turn: if __one.turn % 2 == 0 { "even" } else { "odd" },
                if __one.made.is_empty() && __one.turn > 0 { p![class: "m-0 font-sans text-sm", role: "alert", "This browser gave no safe random numbers, so no password was made."] } else { code![__letters] },
                button![class: "ot-pw-roll ot-pw-tap absolute right-2 top-2 grid size-9 cursor-pointer place-items-center rounded-xl transition hover:bg-stone-900/10 focus-visible:outline-2 dark:hover:bg-white/10 [&_svg]:size-4", "type": "button", aria-label: "Make another one", "title": "Make another one", onclick: move |_| __remake(), markup($crate::icons::refresh_cw().to_string())],
            ]
        };
        let __copy_made = { let (__copy, __wipe, __made, __left) = (::std::rc::Rc::clone(&$copy), ::std::rc::Rc::clone(&$wipe), __one.made.clone(), $now.clip > 0); move |_: Event| if __left { __wipe() } else { __copy(__made.clone()) } };
        let __use = { let (__fill, __made) = (::std::rc::Rc::clone(&$fill), __one.made.clone()); move |_: Event| {
            __fill(__made.clone());
            __maker.update(|__maker| __maker.made.clear());
        } };
        let __row = "ot-pw-act inline-flex min-h-10 cursor-pointer items-center justify-center gap-2 rounded-xl px-3 text-sm font-semibold transition active:scale-[0.98] focus-visible:outline-2 focus-visible:outline-offset-2 [&_svg]:size-4";
        let __panel: Node = div![id: __panel_id.clone(), "popover": "auto", role: "dialog", aria-label: "Password generator", class: $crate::tw(&$crate::kit::cx(&[$crate::kit::form::POP_CARD, $crate::kit::form::POP_SURFACE, $crate::kit::form::POP_MOTION]), ::core::option::Option::Some($crate::kit::secret::PANEL_BOX)),
            div![class: "grid gap-3.5",
                __halves,
                __made,
                div![class: "ot-pw-meter", data-level: __grade.level.to_string(), div![class: "ot-pw-bar", aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__grade.share()))], div![class: "ot-pw-line", span![role: "status", __grade.time()], b![__grade.word()]]],
                $crate::slider!("Length", bind: __size, min: __low, max: __high, sm, color: $p.look.color, suffix: if __one.words { " words" } else { "" }),
                div![class: "ot-pw-sets", role: "group", aria-label: "What to use", __sets],
                div![class: "grid grid-cols-[auto_minmax(0,1fr)] gap-2",
                    button![class: $crate::kit::cx(&[__row, "bg-stone-900/[0.06] text-stone-800 hover:bg-stone-900/10 dark:bg-white/10 dark:text-stone-100 dark:hover:bg-white/15"]), "type": "button", onclick: __copy_made, markup(if $now.clip > 0 { $crate::icons::clipboard_check().to_string() } else { $crate::icons::copy().to_string() }), if $now.clip > 0 { ::std::format!("Clears in {} s", $now.clip) } else { "Copy".to_string() }],
                    button![class: $crate::kit::cx(&[__row, __tone.solid]), "type": "button", "popovertarget": __panel_id, "popovertargetaction": "hide", onclick: __use, if __one.words { "Use these words" } else { "Use password" }],
                ],
                $now.stuck.then(|| p![class: "m-0 text-xs", role: "status", "The browser did not let us empty the clipboard. Copy something else to replace it."]),
                span![class: "sr-only", ::std::format!("{__size_now} long")],
            ],
        ];
        (::core::option::Option::Some(__trigger), ::core::option::Option::Some(__panel))
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_again {
    ($p:ident $name:ident $id:ident $way:ident $now:ident $safe:ident $text:ident $same:ident $kind:ident $box:ident $input:ident $label:ident $go:ident) => { $crate::kit::entry::stage(|| {
        let __again_id = ::std::format!("{}-again", $id);
        let __pasting = keep(false);
        let __enter = $go.clone();
        let __stay = $way.no_paste;
        let __line = input![value: $now.again.clone(), class: $input, id: __again_id.clone(), "type": $kind.clone(), "autocomplete": "new-password", "spellcheck": "false", "autocapitalize": "none", placeholder: " ",
            disabled: $way.off, "inputmode": $p.look.has("digits").then_some("numeric"), "maxlength": $p.max.map(|__most| __most.to_string()), aria-invalid: ($same == "no").then_some("true"), aria-describedby: ::std::format!("{__again_id}-same"),
            "pattern": ($same == "no" || $same == "going").then_some("(?!)"),
            onpaste: move |_| __pasting.set(__stay),
            oninput: move |__e: Event| {
                if __pasting.get() {
                    __pasting.set(false);
                    let __kept = $safe.with(|__safe| __safe.again.clone());
                    $safe.update(|__safe| {
                        __safe.again = __e.value;
                        __safe.barred = true;
                    });
                    timer::after(0, move || $safe.update(|__safe| __safe.again = __kept));
                    return;
                }
                $safe.update(|__safe| {
                    __safe.again = __e.value;
                    __safe.barred = false;
                });
            },
            onkeydown: move |__e: Event| if let ::core::option::Option::Some(__enter) = __enter.as_ref().filter(|_| __e.key == "Enter") { __enter() },
        ];
        div![class: "ot-pw-again", data-match: $same, data-shake: if $now.shakes % 2 == 0 { "even" } else { "odd" },
            label![class: $label, "for": __again_id.clone(), $name],
            div![class: $crate::kit::cx(&["ot-pw-twin", &$box]),
                span![class: "ot-pw-mate", aria-hidden: "true", markup($crate::kit::secret::CHAIN)],
                __line,
                span![class: "ot-pw-mark [&_svg]:size-5", aria-hidden: "true", markup($crate::kit::secret::TICK)],
                span![class: "ot-pw-rail", aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill($crate::kit::secret::echoed(&$text, &$now.again)))],
            ],
            p![class: "ot-pw-same", id: ::std::format!("{__again_id}-same"), role: "status", if $now.barred { "Pasting is off here. Please type it." } else { match $same { "yes" => "They match", "no" => "They do not match", "going" => "Keep going…", _ => "Type it once more" } }],
        ]
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pw_rich {
    ($p:ident [] $wire:ident $o:tt) => {{
        #[allow(unused_mut)]
        fn __draw(mut __p: $crate::kit::Password<Node>, __wire: $crate::kit::secret::Wire) -> Node {
            $crate::__pw_rich!(@draw __p [] __wire $o)
        }
        __draw($p, $wire)
    }};
    ($p:ident $a:tt $wire:ident $o:tt) => { $crate::__pw_rich!(@draw $p $a $wire $o) };
    (@draw $p:ident [$($a:tt)*] $wire:ident [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("field", &__uid);
        $p.look.id = ::core::option::Option::Some(__id.clone());
        let __held = keep($wire.clone());
        __held.set($wire.clone());
        let __safe: State<$crate::kit::secret::Safe> = state($crate::kit::secret::Safe::default());
        let (__ticks, __flashes, __notes, __peak) = (keep(0u32), keep(0u32), keep(0u32), keep(0u32));
        let __before = keep(::core::option::Option::<$crate::kit::secret::News>::None);
        let __text = $wire.get();
        let __now = __safe.get();
        let __username = $p.username.clone();
        let __guard = ::std::rc::Rc::new($p.guard());
        let __start = $p.start();
        let __wait_for = $p.lock_time();
        let __way = $p.way(__now.wait.filter(|(__all, _)| *__all == __wait_for).map_or(__wait_for, |(_, __left)| __left));
        let __noun = if $p.look.has("pin") { "PIN" } else { "password" };
        let __score = if __way.measured { __guard.score(&__text) } else { ::core::default::Default::default() };
        let __lines = __way.list.map(|_| __guard.lines(&__text));
        let __fine = __guard.problem(&__text).is_none();
        let __lock = __way.lock(&__text, &__score, __fine);
        if let ::core::option::Option::Some(__tell) = $p.onstrength.take() {
            let __word = __score.word().to_lowercase();
            effect(__score.level, move || __tell(__word));
        }
        {
            let __news = $crate::kit::secret::News { error: $p.error.clone(), tries: __way.tries, busy: __way.busy };
            effect(__news.clone(), move || {
                if __before.get().is_some_and(|__old| __news.hurts(&__old)) {
                    __safe.update(|__safe| __safe.shakes += 1);
                }
                __before.set(::core::option::Option::Some(__news));
            });
        }
        {
            let __free = $p.onunlock.take();
            effect_with_cleanup(__wait_for, move || {
                let __end = time::now() + f64::from(__wait_for) * 1000.0;
                if __wait_for > 0 || __safe.with(|__safe| __safe.wait.is_some()) {
                    __safe.update(|__safe| __safe.wait = (__wait_for > 0).then_some((__wait_for, __wait_for)));
                }
                let __ticking = (__wait_for > 0).then(|| timer::every(250, move || {
                    let __left = ((__end - time::now()) / 1000.0).ceil().max(0.0) as u32;
                    if __safe.with(|__safe| __safe.wait) == ::core::option::Option::Some((__wait_for, __left)) {
                        return;
                    }
                    __safe.update(|__safe| __safe.wait = ::core::option::Option::Some((__wait_for, __left)));
                    if let ::core::option::Option::Some(__free) = __free.as_ref().filter(|_| __left == 0) {
                        __free(::std::string::String::new());
                    }
                }));
                move || if let ::core::option::Option::Some(__ticking) = __ticking { __ticking.stop() }
            });
        }
        effect_with_cleanup(__now.frame > 0, move || {
            let __ticking = __safe.with(|__safe| __safe.frame > 0).then(|| timer::every(45, move || __safe.update(|__safe| {
                __safe.frame = if __safe.frame == 0 || __safe.frame >= $crate::kit::secret::FRAMES { 0 } else { __safe.frame + 1 };
            })));
            move || if let ::core::option::Option::Some(__ticking) = __ticking { __ticking.stop() }
        });
        let __wipe: ::std::rc::Rc<dyn Fn()> = ::std::rc::Rc::new(move || {
            __safe.update(|__safe| __safe.clip = 0);
            clipboard::write_then("", move |__done| if __done.is_err() { __safe.update(|__safe| __safe.stuck = true) });
        });
        {
            let __wipe = ::std::rc::Rc::clone(&__wipe);
            effect_with_cleanup(__now.clip > 0, move || {
                let __ticking = __safe.with(|__safe| __safe.clip > 0).then(|| timer::every(1000, move || match __safe.with(|__safe| __safe.clip) {
                    0 => {}
                    1 => __wipe(),
                    _ => __safe.update(|__safe| __safe.clip -= 1),
                }));
                move || if let ::core::option::Option::Some(__ticking) = __ticking { __ticking.stop() }
            });
        }
        let __clip_for = if __way.copy_for > 0 { __way.copy_for } else { 30 };
        let __copy: ::std::rc::Rc<dyn Fn(::std::string::String)> = ::std::rc::Rc::new(move |__made| if !__made.is_empty() {
            clipboard::write_then(&__made, move |__done| if __done.is_ok() {
                __safe.update(|__safe| {
                    __safe.clip = __clip_for;
                    __safe.stuck = false;
                });
            });
        });
        let __show: ::std::rc::Rc<dyn Fn(bool)> = {
            let (__after, __mixes) = (__way.hide_after, u32::from(__way.effect == "scramble"));
            ::std::rc::Rc::new(move |__on| {
                if __safe.with(|__safe| __safe.shown) == __on {
                    return;
                }
                let __turn = move |__on: bool| __safe.update(|__safe| {
                    __safe.shown = __on;
                    __safe.used = true;
                    __safe.frame = __mixes;
                    __safe.flash = ::core::option::Option::None;
                });
                let __mine = __ticks.get().wrapping_add(1);
                __ticks.set(__mine);
                __turn(__on);
                if __on && __after > 0 {
                    timer::after(__after.saturating_mul(1000), move || if __ticks.get() == __mine { __turn(false) });
                }
            })
        };
        let __fill: ::std::rc::Rc<dyn Fn(::std::string::String)> = {
            let (__show, __id) = (::std::rc::Rc::clone(&__show), __id.clone());
            ::std::rc::Rc::new(move |__made| if !__made.is_empty() {
                __held.get().set(__made.clone());
                __safe.update(|__safe| {
                    __safe.again = __made;
                    __safe.barred = false;
                });
                __show(true);
                let __id = __id.clone();
                timer::after(60, move || page::focus(&__id));
            })
        };
        let __same = $crate::kit::secret::echo(&__text, &__now.again);
        let __kind = ::std::string::String::from(if __now.shown { "text" } else { "password" });
        $p.kind = ::core::option::Option::Some(__kind.clone());
        let __go: ::core::option::Option<::std::rc::Rc<dyn Fn()>> = $crate::__pw_has!(confirm [$($o)*] {{
            let (__user, __id, __word) = ($p.enter.take(), __id.clone(), __text.clone());
            let __ready = __fine && __same == "yes";
            let __enter = __user.clone();
            let __next = ::std::format!("{__id}-again");
            $p.enter = ::core::option::Option::Some(::std::rc::Rc::new(move |__typed: ::std::string::String| match &__enter {
                ::core::option::Option::Some(__enter) if __ready => __enter(__typed),
                _ => page::focus(&__next),
            }));
            ::core::option::Option::Some(::std::rc::Rc::new(move || if !__ready {
                __safe.update(|__safe| __safe.shakes += 1);
                if !__fine || __word.is_empty() {
                    page::focus(&__id);
                }
            } else if let ::core::option::Option::Some(__user) = &__user {
                __user(__word.clone());
            }))
        }} { ::core::option::Option::None });
        if let ::core::option::Option::Some(__valid) = $p.valid.take() {
            let __twice = $crate::__pw_has!(confirm [$($o)*] { __same == "yes" } { true });
            let __all = __fine && __twice && (!__text.is_empty() || !["required", "new", "generator"].iter().any(|__word| $p.look.has(__word)));
            effect(__all, move || __valid(__all));
        }
        $p.check = ::core::option::Option::Some({
            let __guard = ::std::rc::Rc::clone(&__guard);
            let __seen = ::core::matches!(__way.list, ::core::option::Option::Some(__look) if __look != "panel");
            ::std::rc::Rc::new(move |__text: &str| __guard.complaint(__text, __seen))
        });
        let __watched = {
            let (__last, __wire) = (__way.last && !__now.shown, $wire.clone());
            $crate::kit::secret::Wire::new(move || $wire.get(), move |__new: ::std::string::String| {
                let __at = $crate::kit::secret::typed_at(&__wire.get(), &__new).filter(|_| __last);
                __wire.set(__new);
                if __at.is_some() || __safe.with(|__safe| __safe.flash.is_some()) {
                    __safe.update(|__safe| __safe.flash = __at);
                }
                if __at.is_some() {
                    let __mine = __flashes.get().wrapping_add(1);
                    __flashes.set(__mine);
                    timer::after(900, move || if __flashes.get() == __mine { __safe.update(|__safe| __safe.flash = ::core::option::Option::None) });
                }
            })
        };
        let __watch = keep(__watched.clone());
        __watch.set(__watched);
        let mut __bits: ::std::vec::Vec<Node> = ::std::mem::take(&mut $p.kids);
        let __tint = $p.tint();
        if __way.cipher {
            __bits.push(span![class: $crate::kit::cx(&["ot-e ot-pw-cipher", __tint]), aria-hidden: "true", span![$crate::kit::secret::DRIFT]]);
        }
        if __way.measured || __way.list.is_some() || __way.done {
            __bits.push(span![class: "ot-e ot-pw-seal", aria-hidden: "true"]);
        }
        if __way.busy {
            __bits.push(span![class: $crate::kit::cx(&["ot-e ot-pw-scan", __tint]), aria-hidden: "true"]);
        }
        if __way.locked > 0 {
            __bits.push(span![class: "ot-pw-jam", aria-hidden: "true"]);
        }
        let __tool = |__name: ::std::string::String, __icon: ::std::string::String, __run: ::std::rc::Rc<dyn Fn()>| -> Node {
            button![class: $crate::kit::cx(&[$crate::kit::entry::TOOL, "ot-pw-tap"]), "type": "button", aria-label: __name.clone(), "title": __name, disabled: __way.off, onclick: move |_| __run(), markup(__icon)]
        };
        if __now.caps {
            __bits.push(span![class: "ot-pw-pill", role: "status", "title": "Caps Lock is on", span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::arrow_big_up().to_string())], span!["Caps", span![class: "sr-only", " Lock is on"]]]);
        }
        if __way.copy_for > 0 && !__text.is_empty() {
            let (__copy, __wipe, __word, __running) = (::std::rc::Rc::clone(&__copy), ::std::rc::Rc::clone(&__wipe), __text.clone(), __now.clip > 0);
            __bits.push(button![class: $crate::kit::cx(&[$crate::kit::entry::TOOL, "ot-pw-tap ot-pw-clip"]), "type": "button", disabled: __way.off,
                aria-label: if __running { "Copied. Empty the clipboard now".to_string() } else { ::std::format!("Copy the {__noun}") }, "title": if __running { "Empty the clipboard now" } else { "Copy" },
                onclick: move |_| if __running { __wipe() } else { __copy(__word.clone()) },
                if __running { span![__now.clip.to_string()] } else { markup($crate::icons::copy().to_string()) }, $crate::__pw_clip!(__now __clip_for),
            ]);
        }
        if __way.quick && !__way.off {
            let (__fill, __start) = (::std::rc::Rc::clone(&__fill), __start.clone());
            __bits.push(__tool("Make a strong password".into(), $crate::icons::sparkles().to_string(), ::std::rc::Rc::new(move || __fill(__start.make(&|__count| crypto::random_bytes(__count))))));
        }
        let (__trigger, __panel): (::core::option::Option<Node>, ::core::option::Option<Node>) = $crate::__pw_has!(generator [$($o)*] {
            $crate::__pw_panel!($p __id __way __now __start __fill __copy __wipe __clip_for)
        } { (::core::option::Option::None, ::core::option::Option::None) });
        __bits.extend(__trigger);
        if __way.meter == ::core::option::Option::Some("ring") {
            __bits.push(span![class: "ot-pw-gauge", aria-hidden: "true", $crate::__vis!($crate::kit::fx::ring(__score.share())), if __score.level > 0 { __score.level.to_string() } else { ::std::string::String::new() }]);
        }
        __bits.push({
            let (__on, __off, __out, __gone, __blur, __keys, __up) = (::std::rc::Rc::clone(&__show), ::std::rc::Rc::clone(&__show), ::std::rc::Rc::clone(&__show), ::std::rc::Rc::clone(&__show), ::std::rc::Rc::clone(&__show), ::std::rc::Rc::clone(&__show), ::std::rc::Rc::clone(&__show));
            let (__class, __hold, __shown) = ($crate::kit::cx(&[$crate::kit::entry::TOOL, "ot-pw-eye ot-pw-tap"]), __way.hold, __now.shown);
            let __name = if __hold { ::std::format!("Hold to show the {__noun}") } else if __shown { ::std::format!("Hide {__noun}") } else { ::std::format!("Show {__noun}") };
            let mut __eye: Node = button![class: __class, "type": "button", aria-label: __name.clone(), "title": __name, aria-pressed: __shown.to_string(), data-hold: __hold.then_some("true"), data-used: __now.used.then_some("true"), disabled: __way.off,
                markup($crate::kit::secret::EYE), (__way.hide_after > 0).then(|| span![class: "ot-pw-hoop", aria-hidden: "true", markup($crate::kit::secret::HOOP)])];
            let __more = if __hold {
                span![onpointerdown: move |_| __on(true), onpointerup: move |_| __off(false), onpointerleave: move |_| __out(false), onpointercancel: move |_| __gone(false), onblur: move |_| __blur(false),
                    onkeydown: move |__e: Event| if ::core::matches!(__e.key.as_str(), " " | "Enter") { __keys(true) }, onkeyup: move |_| __up(false)]
            } else {
                span![onclick: move |_| __on(!__shown)]
            };
            if let (Node::Element { attrs: __mine, .. }, Node::Element { attrs: __more, .. }) = (&mut __eye, __more) {
                __mine.extend(__more);
            }
            __eye
        });
        if let (::core::option::Option::Some("panel"), ::core::option::Option::Some(__lines)) = (__way.list, &__lines) {
            let (__good, __all) = (__lines.iter().filter(|(__ok, _)| *__ok).count(), __lines.len().max(1));
            __bits.push(div![class: "ot-pw-float",
                p![if __good == __all { "All set" } else { "Your password needs" }, span![::std::format!("{__good} of {__all}")]],
                div![class: "ot-pw-way", aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__good as f64 * 100.0 / __all as f64))],
                $crate::__pw_wants!(__lines.clone(), "panel"),
            ]);
        }
        $p.kids = __bits;
        let __corner = $p.corner_free();
        let __forgot = $p.forgot.take().map(|__href| a![class: $crate::kit::cx(&[$crate::kit::secret::FORGOT, __tint]), href: __href, $p.forgot_text.take().unwrap_or_else(|| ::std::format!("Forgot {__noun}?"))]);
        let __ages: ::std::vec::Vec<(&'static str, ::std::string::String)> = $p.changed.take().map(|__days| ("calm", $crate::kit::secret::changed(__days.get()))).into_iter().chain($p.expires.take().map(|__days| $crate::kit::secret::due(__days.get()))).collect();
        let (__passkey, __who) = ($p.passkey.take(), __username.clone().unwrap_or_default());
        let (__key_text, __key_class) = ($p.passkey_text.take().unwrap_or_else(|| "Use a passkey".into()), $crate::tw($crate::kit::secret::KEY, ::core::option::Option::Some($p.look.radius_or($crate::Radius::Lg).class())));
        let __confirm = $p.confirm.take();
        let __sheet = __way.sheet(&__uid, __confirm.is_some(), __panel.is_some());
        let mut __field = $p.inner();
        let __typed_class = __field.text_class();
        let __again: ::core::option::Option<Node> = $crate::__pw_has!(confirm [$($o)*] {{
            let (__box, __input, __label) = (__field.box_classes(), __field.input_classes(), __field.label_classes());
            __confirm.map(|__name| $crate::__pw_again!(__field __name __id __way __now __safe __text __same __kind __box __input __label __go))
        }} { ::core::option::Option::None });
        let __over: ::core::option::Option<Node> = if __now.frame > 0 {
            let __mixed = if __now.shown { $crate::kit::secret::scrambled(&__text, __now.frame) } else { $crate::kit::secret::scrambled(&"\u{2022}".repeat(__text.chars().count()), __now.frame) };
            ::core::option::Option::Some(span![class: "ot-pw-over", data-for: "scramble", aria-hidden: "true", span![class: __typed_class, __mixed]])
        } else {
            __now.flash.filter(|_| !__now.shown).map(|__at| {
                let [__dots, __letter, __rest] = $crate::kit::secret::peeked(&__text, __at);
                span![class: "ot-pw-over", data-for: "letter", aria-hidden: "true", span![class: __typed_class, __dots, b![class: "font-normal", __letter], __rest]]
            })
        };
        let __view: Node = {
            let __note = __way.paste_note;
            $crate::__menu_field!([$($o)*] __field [$($a)* "spellcheck": "false", "autocapitalize": "none", "autocorrect": "off", "pattern": (!__fine).then_some("(?!)"),
                onkeydown: move |__e: Event| {
                    let __caps = __safe.with(|__safe| __safe.caps);
                    let __next = $crate::kit::secret::caps_now(__caps, &__e.key, __e.shift);
                    if __next != __caps {
                        __safe.update(|__safe| __safe.caps = __next);
                    }
                },
                onpaste: move |__e: Event| if __note {
                    __safe.update(|__safe| __safe.note = ::core::option::Option::Some($crate::kit::secret::pasted(&__e.data)));
                    let __mine = __notes.get().wrapping_add(1);
                    __notes.set(__mine);
                    timer::after(4000, move || if __notes.get() == __mine { __safe.update(|__safe| __safe.note = ::core::option::Option::None) });
                },
            ] [__watch.get()])
        };
        $crate::kit::entry::stage(move || {
            let mut __view = $crate::__join!(__view; data-pw: __uid, data-level: __score.level.to_string(), data-lock: __lock, data-meter: __way.meter, data-effect: (__way.effect != "none").then_some(__way.effect),
                data-shown: __now.used.then(|| __now.shown.to_string()), data-shake: (__now.shakes > 0).then(|| if __now.shakes % 2 == 0 { "even" } else { "odd" }), data-turn: __way.vault.then(|| (__text.chars().count() % 6).to_string()));
            let mut __foot: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
            if __way.locked > 0 {
                __foot.push(span![class: "ot-pw-note", data-tone: "bad", span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::timer().to_string())], span![class: "tabular-nums", aria-hidden: "true", ::std::format!("Locked. Try again in {}", $crate::kit::secret::clock(__way.locked))], span![class: "sr-only", role: "status", ::std::format!("Locked for {__wait_for} seconds")]]);
            }
            if let ::core::option::Option::Some(__tries) = __way.tries.filter(|_| __way.locked == 0 && !__way.done) {
                let __most = __peak.get().max(__tries).min(8);
                __peak.set(__most);
                __foot.push(span![class: "ot-pw-note", data-tone: if __tries <= 1 { "bad" } else if __tries <= 2 { "warn" } else { "calm" },
                    span![class: "ot-pw-pips", aria-hidden: "true", (0..__most).map(|__at| span![data-on: (__at < __tries).to_string()]).collect::<::std::vec::Vec<Node>>()], span![role: "status", $crate::kit::secret::left(__tries)]]);            }
            for (__tone, __words) in __ages {
                __foot.push(span![class: "ot-pw-note", data-tone: __tone, span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::clock().to_string())], __words]);
            }
            if let ::core::option::Option::Some(__note) = __now.note.clone() {
                __foot.push(span![class: "ot-pw-note", role: "status", span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::clipboard_check().to_string())], __note]);
            }
            let __meter: ::core::option::Option<Node> = __way.meter.map(|__look| {
                let __says = if __score.level == 0 { "Strength shows as you type".to_string() } else { __score.says() };
                let __line = |__words: ::std::string::String| div![class: "ot-pw-line", span![class: "min-w-0", __words], b![class: "ot-pw-word", role: "status", __score.word()]];
                match __look {
                    "bar" => div![class: "ot-pw-meter", div![class: "ot-pw-bar", aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__score.share()))], __line(__says)],
                    "words" => div![class: "ot-pw-big", b![class: "ot-pw-word", role: "status", if __score.level == 0 { "How strong is it?".to_string() } else { __score.time() }], span![__score.tip]],
                    "ring" | "glow" => div![class: "ot-pw-meter", __line(__says)],
                    _ => div![class: "ot-pw-meter", div![class: "ot-pw-bars", aria-hidden: "true", (1..=4).map(|__at| span![data-on: (__at <= __score.level).to_string()]).collect::<::std::vec::Vec<Node>>()], __line(__says)],
                }
            });
            if let Node::Element { children: __parts, .. } = &mut __view {
                let __at = __parts.iter().position(|__part| $crate::__pw_is!(__part, "ot-box")).unwrap_or(0);
                if let (::core::option::Option::Some(__over), ::core::option::Option::Some(Node::Element { children: __inside, .. })) = (__over, __parts.get_mut(__at)) {
                    if let ::core::option::Option::Some(Node::Element { children: __well, .. }) = __inside.iter_mut().find(|__part| $crate::__pw_is!(__part, "ot-well")) {
                        __well.push(__over);
                    }
                }
                match __parts.first_mut() {
                    ::core::option::Option::Some(Node::Element { children: __head, .. }) if __corner => __head.extend(__forgot),
                    _ => __foot.extend(__forgot),
                }
                if let ::core::option::Option::Some(__meter) = __meter {
                    __parts.insert(__at + 1, __meter);
                }
                if let ::core::option::Option::Some(__name) = __username {
                    __parts.insert(__at, input![class: "sr-only", "type": "text", name: "username", "autocomplete": "username", value: __name, readonly: true, "tabindex": "-1", aria-hidden: "true"]);
                }
                if let (::core::option::Option::Some(__look), ::core::option::Option::Some(__lines)) = (__way.list.filter(|__look| *__look != "panel"), __lines) {
                    __parts.push($crate::__pw_wants!(__lines, __look));
                }
                __parts.extend(__again);
                if !__foot.is_empty() {
                    __parts.push(div![class: "ot-pw-foot", __foot]);
                }
                if let ::core::option::Option::Some(__passkey) = __passkey {
                    __parts.push(div![class: "ot-pw-or mt-1", "or"]);
                    __parts.push(button![class: __key_class, "type": "button", disabled: __way.busy, onclick: move |_| __passkey(__who.clone()), markup($crate::kit::secret::FINGER), span![__key_text]]);
                }
                __parts.extend(__panel);
                __parts.push(span![class: "sr-only", role: "status", if __way.done { "Password accepted" } else { "" }]);
                __parts.push(tag!("style", __sheet));
            }
            __view
        })
    }};
}
