use crate::kit::picker::Date;
use crate::kit::when::{read, tongue, Time, Tongue, Word};

const AWAY: [(&str, &str, &str); 15] = [
    ("en", "in # days", "# days ago"),
    ("en-us", "in # days", "# days ago"),
    ("es", "en # días", "hace # días"),
    ("fr", "dans # jours", "il y a # jours"),
    ("de", "in # Tagen", "vor # Tagen"),
    ("it", "tra # giorni", "# giorni fa"),
    ("pt", "em # dias", "há # dias"),
    ("nl", "over # dagen", "# dagen geleden"),
    ("tr", "# gün sonra", "# gün önce"),
    ("ru", "через # дн.", "# дн. назад"),
    ("hi", "# दिन बाद", "# दिन पहले"),
    ("ar", "بعد # يوم", "قبل # يوم"),
    ("ja", "#日後", "#日前"),
    ("zh", "#天后", "#天前"),
    ("ko", "#일 후", "#일 전"),
];

type Feast = (u32, u32, i32, &'static str);

const FEASTS: [(&str, &[Feast]); 8] = [
    ("us", &[(1, 1, 0, "New Year's Day"), (6, 19, 2021, "Juneteenth"), (7, 4, 0, "Independence Day"), (11, 11, 0, "Veterans Day"), (12, 25, 0, "Christmas Day")]),
    ("gb", &[(1, 1, 0, "New Year's Day"), (12, 25, 0, "Christmas Day"), (12, 26, 0, "Boxing Day")]),
    ("de", &[(1, 1, 0, "Neujahr"), (5, 1, 0, "Tag der Arbeit"), (10, 3, 1990, "Tag der Deutschen Einheit"), (12, 25, 0, "1. Weihnachtstag"), (12, 26, 0, "2. Weihnachtstag")]),
    ("fr", &[(1, 1, 0, "Jour de l'an"), (5, 1, 0, "Fête du Travail"), (5, 8, 1982, "Victoire 1945"), (7, 14, 0, "Fête nationale"), (8, 15, 0, "Assomption"), (11, 1, 0, "Toussaint"), (11, 11, 0, "Armistice"), (12, 25, 0, "Noël")]),
    ("es", &[(1, 1, 0, "Año Nuevo"), (1, 6, 0, "Epifanía"), (5, 1, 0, "Fiesta del Trabajo"), (8, 15, 0, "Asunción"), (10, 12, 0, "Fiesta Nacional"), (11, 1, 0, "Todos los Santos"), (12, 6, 1986, "Día de la Constitución"), (12, 8, 0, "Inmaculada Concepción"), (12, 25, 0, "Navidad")]),
    ("it", &[(1, 1, 0, "Capodanno"), (1, 6, 1986, "Epifania"), (4, 25, 1946, "Liberazione"), (5, 1, 0, "Festa del Lavoro"), (6, 2, 2001, "Festa della Repubblica"), (8, 15, 0, "Ferragosto"), (11, 1, 0, "Ognissanti"), (12, 8, 0, "Immacolata"), (12, 25, 0, "Natale"), (12, 26, 0, "Santo Stefano")]),
    ("in", &[(1, 26, 1950, "Republic Day"), (8, 15, 1947, "Independence Day"), (10, 2, 0, "Gandhi Jayanti"), (12, 25, 0, "Christmas Day")]),
    ("br", &[(1, 1, 0, "Confraternização Universal"), (4, 21, 0, "Tiradentes"), (5, 1, 0, "Dia do Trabalho"), (9, 7, 0, "Independência"), (10, 12, 1980, "Nossa Senhora Aparecida"), (11, 2, 0, "Finados"), (11, 15, 0, "Proclamação da República"), (11, 20, 2024, "Consciência Negra"), (12, 25, 0, "Natal")]),
];

const PHRASES: [&str; 21] = [
    "today", "tomorrow", "yesterday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "next week", "next month", "next year",
    "next monday", "next friday", "in 3 days", "in 2 weeks", "end of week", "end of month", "end of year", "christmas",
];

const MOST: usize = 5;

pub fn sane(date: Date) -> Option<Date> {
    (1..=9999).contains(&date.year).then_some(date)
}

pub fn away(days: i64, tongue: &Tongue) -> String {
    let word = match days {
        0 => Word::Today,
        1 => Word::Tomorrow,
        -1 => Word::Yesterday,
        _ => {
            let (_, ahead, ago) = AWAY.iter().find(|(code, ..)| *code == tongue.code).unwrap_or(&AWAY[0]);
            return if days > 0 { ahead } else { ago }.replace('#', &days.abs().to_string());
        }
    };
    tongue.word(word).into()
}

pub fn feast(country: &str, date: Date) -> Option<&'static str> {
    let country = match country.trim().to_lowercase().as_str() {
        "uk" => "gb".to_string(),
        code => code.to_string(),
    };
    let (_, all) = FEASTS.iter().find(|(code, _)| *code == country)?;
    all.iter().find(|(month, day, since, _)| (*month, *day) == (date.month, date.day) && date.year >= *since).map(|(.., name)| *name)
}

pub fn age(born: Date, today: Date) -> Option<i32> {
    let years = today.year - born.year - i32::from((today.month, today.day) < (born.month, born.day));
    (0..=150).contains(&years).then_some(years)
}

pub fn split_time(text: &str) -> (String, Option<Time>) {
    let words: Vec<&str> = text.split_whitespace().collect();
    for at in 0..words.len() {
        let tail = words[at..].join(" ");
        let lower = tail.to_lowercase();
        let plain = lower.strip_prefix("at ");
        let told = plain.is_some() || lower.contains(':') || ["am", "pm", "noon", "midnight", "midday"].iter().any(|end| lower.ends_with(end));
        if let Some(time) = Time::read(plain.unwrap_or(&lower)).filter(|_| told) {
            return (words[..at].join(" "), Some(time));
        }
    }
    (words.join(" "), None)
}

pub fn coming(text: &str, today: Date, tongue: &Tongue) -> Option<Date> {
    let date = read(text, Some(today), tongue)?;
    let next = Date::new(date.year + 1, date.month, date.day);
    let still = || read(text, Some(today.add_days(1)), tongue) == Some(date);
    let floats = || read(text, Some(Date::new(today.year + 1, today.month, today.day)), tongue) == Some(next);
    Some(if today.days() - date.days() > 180 && still() && floats() { next } else { date })
}

pub fn guesses(text: &str, today: Date, tongue: &Tongue, only: impl Fn(&str) -> Option<Date>) -> Vec<(Date, String)> {
    let typed = text.trim().to_lowercase();
    let mut found: Vec<(Date, String)> = Vec::new();
    let mut put = |date: Option<Date>, name: String| {
        if let Some(date) = date.and_then(sane).filter(|date| found.len() < MOST && found.iter().all(|(have, _)| have != date)) {
            found.push((date, name));
        }
    };
    let said = |phrase: &str| {
        let mut left = phrase.chars();
        left.next().map(|first| first.to_uppercase().chain(left).collect::<String>()).unwrap_or_default()
    };
    if typed.is_empty() {
        for (word, step) in [(Word::Today, 0), (Word::Tomorrow, 1)] {
            put(Some(today.add_days(step)), tongue.word(word).into());
        }
        let monday = today.add_days(7 - i64::from(today.weekday()));
        put(Some(monday), said(tongue.day(0)));
        put(Some(today.add_days(7)), away(7, tongue));
        return found;
    }
    let main = only(&typed);
    put(main, String::new());
    if let Some(count) = typed.parse::<u32>().ok().filter(|count| (1..=31).contains(count)) {
        for step in 0..3 {
            let month = Date::month_start(today.month_index() + step);
            put(Some(Date::new(month.year, month.month, count)).filter(|date| date.day == count && *date >= today), String::new());
        }
        put(Some(today.add_days(i64::from(count))), away(i64::from(count), tongue));
        return found;
    }
    if let Some((count, start)) = typed.split_once(' ').filter(|(count, start)| count.parse::<u32>().is_ok() && !start.is_empty()) {
        for month in 1..=12 {
            if [tongue.month(month), self::tongue(None).month(month)].iter().any(|name| name.to_lowercase().starts_with(start)) {
                put(coming(&format!("{count} {}", tongue.month(month).to_lowercase()), today, tongue), String::new());
            }
        }
    }
    for word in [Word::Today, Word::Tomorrow, Word::Yesterday] {
        let name = tongue.word(word);
        if name.to_lowercase().starts_with(&typed) {
            put(read(name, Some(today), tongue), name.into());
        }
    }
    for day in 0..7 {
        let name = tongue.day(day);
        if name.to_lowercase().starts_with(&typed) {
            let ahead = i64::from((day + 7 - today.weekday()) % 7);
            put(Some(today.add_days(ahead)), said(name));
            put(Some(today.add_days(ahead + 7)), away(ahead + 7, tongue));
        }
    }
    for phrase in PHRASES {
        if phrase.starts_with(&typed) {
            put(read(phrase, Some(today), tongue), said(phrase));
        }
    }
    for month in 1..=12 {
        let name = tongue.month(month);
        if typed.chars().count() > 1 && name.to_lowercase().starts_with(&typed) {
            put(coming(&format!("1 {}", name.to_lowercase()), today, tongue), String::new());
        }
    }
    if let Some(date) = main.filter(|date| *date < today && !typed.split(|letter: char| !letter.is_ascii_digit()).any(|part| part.len() == 4)) {
        put(Some(date.add_months(12)).filter(|next| *next >= today), String::new());
    }
    found
}

pub fn sizes(order: &str) -> [usize; 3] {
    if order == "ymd" { [4, 2, 2] } else { [2, 2, 4] }
}

pub fn masked(before: &str, typed: &str, order: &str) -> String {
    let sizes = sizes(order);
    let grew = typed.chars().count() > before.chars().count();
    let mut parts = [String::new(), String::new(), String::new()];
    let mut at = 0;
    for letter in typed.chars() {
        if at > 2 {
            break;
        }
        if letter.is_ascii_digit() {
            let most = match order.as_bytes().get(at) {
                Some(b'd') => '3',
                Some(b'm') => '1',
                _ => '9',
            };
            if parts[at].is_empty() && letter > most && grew {
                parts[at].push('0');
            }
            parts[at].push(letter);
            if parts[at].len() == sizes[at] {
                at += 1;
            }
        } else if parts[at].len() == 1 && sizes[at] == 2 {
            parts[at].insert(0, '0');
            at += 1;
        }
    }
    let mut out = String::new();
    for (place, part) in parts.iter().enumerate() {
        out.push_str(part);
        let next = place < 2 && (!parts[place + 1].is_empty() || grew);
        if part.len() < sizes[place] || !next {
            break;
        }
        out.push('/');
    }
    out
}

pub fn hint_mask(order: &str) -> &'static str {
    match order {
        "mdy" => "mm/dd/yyyy",
        "ymd" => "yyyy/mm/dd",
        _ => "dd/mm/yyyy",
    }
}
