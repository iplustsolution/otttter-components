use crate::kit::when::{Time, Tongue};

pub const DAY: u32 = 86_400;
pub const MOST: u32 = 359_999;

const HALVES: [(&str, bool); 13] = [
    ("오전", false), ("오후", true), ("午前", false), ("午後", true), ("上午", false), ("下午", true), ("صباحًا", false), ("مساءً", true), ("ص", false), ("م", true),
    ("पूर्वाह्न", false), ("अपराह्न", true), ("tonight", true),
];
const PARTS: [(&str, bool); 5] = [("in the morning", false), ("in the afternoon", true), ("in the evening", true), ("at night", true), ("this evening", true)];
const SMALL: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard {
    pub at: u32,
    pub sure: bool,
}

pub fn halves(tongue: &Tongue) -> (&'static str, &'static str) {
    match tongue.code {
        "ko" => ("오전", "오후"),
        "ja" => ("午前", "午後"),
        "zh" => ("上午", "下午"),
        "ar" => ("ص", "م"),
        _ => ("AM", "PM"),
    }
}

pub fn half_first(tongue: &Tongue) -> bool {
    matches!(tongue.code, "ko" | "ja" | "zh")
}

fn number(word: &str) -> Option<f64> {
    match word {
        "a" | "an" => Some(1.0),
        "half" => Some(0.5),
        "quarter" => Some(15.0),
        "fifteen" => Some(15.0),
        "twenty" => Some(20.0),
        "thirty" => Some(30.0),
        _ => SMALL.iter().position(|name| *name == word).map(|at| at as f64 + 1.0).or_else(|| word.parse().ok().filter(|count: &f64| *count >= 0.0)),
    }
}

fn unit(word: &str) -> Option<f64> {
    Some(match word {
        "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
        "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
        "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
        _ => return None,
    })
}

pub fn span(text: &str) -> Option<u32> {
    let text = text.trim().to_lowercase().replace("half an hour", "30 min").replace("and a half hours", "h 30 min").replace(" and ", " ").replace(',', ".");
    if let Some((hours, rest)) = text.split_once(':') {
        let mut rest = rest.split(':').map(|part| part.trim().parse::<u32>().ok().filter(|part| *part < 60));
        let (hours, minutes) = (hours.trim().parse::<u32>().ok()?, rest.next()??);
        let seconds = rest.next().unwrap_or(Some(0))?;
        return hours.checked_mul(3600)?.checked_add(minutes * 60 + seconds).filter(|all| *all <= MOST);
    }
    let mut words: Vec<String> = Vec::new();
    let mut kind = ' ';
    for letter in text.chars() {
        let now = if letter.is_ascii_digit() || letter == '.' { '0' } else if letter.is_alphabetic() { 'a' } else { ' ' };
        if now != ' ' && now != kind {
            words.push(String::new());
        }
        if now != ' ' {
            words.last_mut()?.push(letter);
        } else if !letter.is_whitespace() {
            return None;
        }
        kind = now;
    }
    let (mut all, mut last) = (0.0, 3600.0);
    let mut words = words.iter();
    let mut some = false;
    while let Some(word) = words.next() {
        let count = number(word)?;
        let size = match words.next() {
            Some(name) => unit(name)?,
            None if some => last / 60.0,
            None => 60.0,
        };
        all += count * size;
        last = size;
        some = true;
    }
    (some && all <= f64::from(MOST)).then_some(all.round() as u32)
}

fn hour(word: &str) -> Option<u32> {
    let word = word.trim();
    SMALL.iter().position(|name| *name == word).map(|at| at as u32 + 1).or_else(|| word.parse().ok()).filter(|hour| *hour < 24)
}

fn core(text: &str) -> Option<Heard> {
    let text = text.trim();
    let twist = |minutes: &str| match minutes.trim() {
        "half" => Some(30),
        other => number(other.trim_end_matches(" minutes").trim()).filter(|count| *count < 60.0).map(|count| count as u32),
    };
    for (word, back) in [(" past ", false), (" after ", false), (" to ", true), (" before ", true)] {
        if let Some((minutes, rest)) = text.split_once(word) {
            let (minutes, base) = (twist(minutes.trim_start_matches("a "))?, core(rest)?);
            let at = if back { base.at + DAY - minutes * 60 } else { base.at + minutes * 60 };
            return Some(Heard { at: at % DAY, sure: base.sure });
        }
    }
    let small = hour(text).filter(|_| !text.starts_with(|letter: char| letter.is_ascii_digit()));
    if let Some(small) = small {
        return Some(Heard { at: small * 3600, sure: false });
    }
    let time = Time::read(text)?;
    let named = text.ends_with(['m', 'p', 'a', 'n', 't', 'y']);
    Some(Heard { at: time.seconds(), sure: named || time.hour == 0 || time.hour > 12 || (text.starts_with('0') && text.len() > 3) })
}

fn joined(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();
    let digit = |at: Option<usize>| at.and_then(|at| letters.get(at)).is_some_and(char::is_ascii_digit);
    let mut out = String::with_capacity(text.len());
    for (at, letter) in letters.iter().enumerate() {
        let (before, after) = (digit(at.checked_sub(1)), digit(Some(at + 1)));
        match letter {
            '.' | 'h' if before && after => out.push(':'),
            'h' if before && at + 1 == letters.len() => out.push_str(":00"),
            '시' | '時' | '时' | '点' | '點' if before => out.push_str(if letters[at + 1..].iter().any(char::is_ascii_digit) { ":" } else { ":00" }),
            '분' | '分' | '初' | '秒' if before => {}
            _ => out.push(*letter),
        }
    }
    out.replace(": ", ":")
}

pub fn time(text: &str, now: Option<u32>, tongue: &Tongue) -> Option<Heard> {
    let text = text.trim().to_lowercase();
    if text.is_empty() || text.len() > 60 {
        return None;
    }
    let sure = |at: u32| Some(Heard { at, sure: true });
    let later = |count: u32| now.map(|now| (now + count) % DAY);
    if text == "now" || text == tongue.word(crate::kit::when::Word::Now).to_lowercase() {
        return sure(now? / 60 * 60);
    }
    if let Some(count) = text.strip_prefix('+').or_else(|| text.strip_prefix("in ").filter(|rest| !rest.starts_with("the "))).or_else(|| text.strip_suffix(" from now")) {
        return sure(later(span(count)?)?);
    }
    if let Some(count) = text.strip_suffix(" ago").or_else(|| text.strip_prefix('-')) {
        return sure(later(DAY - span(count)? % DAY)?);
    }
    let mut text = text.replace("a.m.", "am").replace("p.m.", "pm").replace("a.m", "am").replace("p.m", "pm").replace("o'clock", "").replace("oclock", "").replace(" uhr", "").replace("  ", " ");
    text = text.trim_start_matches("at ").to_string();
    let mut half = None;
    for (word, pm) in PARTS.iter().chain(&HALVES) {
        if half.is_none() && text.contains(word) {
            text = text.replacen(word, " ", 1);
            half = Some(*pm);
        }
    }
    let heard = core(joined(text.trim()).trim())?;
    match half {
        None => Some(heard),
        Some(pm) if heard.at / 3600 <= 12 => sure(heard.at % (DAY / 2) + if pm { DAY / 2 } else { 0 }),
        Some(_) => sure(heard.at),
    }
}

pub fn write(at: u32, pattern: &str, tongue: &Tongue) -> String {
    let (hour, minute, second) = (at / 3600, at / 60 % 60, at % 60);
    let half = if hour % 12 == 0 { 12 } else { hour % 12 };
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(letter) = rest.chars().next() {
        if letter == '\'' {
            let body = &rest[1..];
            let end = body.find('\'').unwrap_or(body.len());
            out.push_str(&body[..end]);
            rest = body.get(end + 1..).unwrap_or_default();
            continue;
        }
        let run = rest.chars().take_while(|next| *next == letter).count();
        let number = match letter {
            'H' => Some(hour),
            'h' => Some(half),
            'm' => Some(minute),
            's' => Some(second),
            _ => None,
        };
        match number {
            Some(number) if run > 1 => out.push_str(&format!("{number:02}")),
            Some(number) => out.push_str(&number.to_string()),
            None if letter == 'a' => out.push_str(if hour % 24 < 12 { halves(tongue).0 } else { halves(tongue).1 }),
            None => out.extend(std::iter::repeat(letter).take(run)),
        }
        rest = &rest[letter.len_utf8() * run..];
    }
    out
}

pub fn length(at: u32) -> String {
    let parts = [(at / 3600, "h"), (at / 60 % 60, "min"), (at % 60, "s")];
    let said: Vec<String> = parts.iter().filter(|(count, _)| *count > 0).map(|(count, unit)| format!("{count} {unit}")).collect();
    if said.is_empty() { "0 min".into() } else { said.join(" ") }
}

pub fn stamp(at: u32, seconds: bool) -> String {
    let tail = if seconds || at % 60 > 0 { format!(":{:02}", at % 60) } else { String::new() };
    format!("{:02}:{:02}{tail}", at / 3600, at / 60 % 60)
}

pub fn unstamp(text: &str, duration: bool) -> Option<u32> {
    if duration {
        return text.contains(':').then(|| span(text)).flatten();
    }
    if text.trim() == "24:00" {
        return Some(DAY);
    }
    Time::parse(text).map(Time::seconds)
}

pub fn offset(text: &str) -> Option<i32> {
    let text = text.trim().trim_start_matches("UTC").trim_start_matches("GMT").replace('−', "-");
    let (sign, body) = match text.strip_prefix('-') {
        Some(body) => (-1, body.to_string()),
        None => (1, text.trim_start_matches('+').to_string()),
    };
    let (hours, minutes) = match body.split_once([':', '.']) {
        Some((hours, "5")) => (hours, 30),
        Some((hours, minutes)) => (hours, minutes.parse::<i32>().ok()?),
        None => (body.as_str(), 0),
    };
    let hours: i32 = hours.parse().ok()?;
    (hours <= 14 && minutes < 60).then_some(sign * (hours * 3600 + minutes * 60))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Morning,
    Afternoon,
    Evening,
    Night,
    Hour,
    Minute,
    Second,
    Done,
}

const TERMS: [(&str, &str); 14] = [
    ("en", "Morning|Afternoon|Evening|Night|Hour|Minute|Second|Done"),
    ("es", "Mañana|Tarde|Atardecer|Noche|Hora|Minuto|Segundo|Listo"),
    ("fr", "Matin|Après-midi|Soir|Nuit|Heure|Minute|Seconde|Terminé"),
    ("de", "Morgen|Nachmittag|Abend|Nacht|Stunde|Minute|Sekunde|Fertig"),
    ("it", "Mattina|Pomeriggio|Sera|Notte|Ora|Minuto|Secondo|Fatto"),
    ("pt", "Manhã|Tarde|Noite|Madrugada|Hora|Minuto|Segundo|Pronto"),
    ("nl", "Ochtend|Middag|Avond|Nacht|Uur|Minuut|Seconde|Klaar"),
    ("tr", "Sabah|Öğleden sonra|Akşam|Gece|Saat|Dakika|Saniye|Tamam"),
    ("ru", "Утро|День|Вечер|Ночь|Часы|Минуты|Секунды|Готово"),
    ("hi", "सुबह|दोपहर|शाम|रात|घंटा|मिनट|सेकंड|हो गया"),
    ("ar", "الصباح|بعد الظهر|المساء|الليل|ساعة|دقيقة|ثانية|تم"),
    ("ja", "朝|午後|夕方|夜|時|分|秒|完了"),
    ("zh", "上午|下午|傍晚|夜间|时|分|秒|完成"),
    ("ko", "아침|오후|저녁|밤|시|분|초|완료"),
];

pub fn term(tongue: &Tongue, term: Term) -> &'static str {
    let list = TERMS.iter().find(|(code, _)| *code == tongue.code).map_or(TERMS[0].1, |(_, list)| list);
    list.split('|').nth(term as usize).unwrap_or_default()
}
