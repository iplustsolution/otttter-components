use std::fmt;

use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::{Color, Strs};

#[derive(Debug, PartialEq, Eq)]
pub struct Tongue {
    pub code: &'static str,
    months: &'static str,
    short_months: &'static str,
    days: &'static str,
    short_days: &'static str,
    pub first: u32,
    pub order: &'static str,
    pub nice: &'static str,
    pub half: bool,
    words: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Today,
    Tomorrow,
    Yesterday,
    Clear,
    Week,
    From,
    To,
    Now,
    Apply,
    Cancel,
}

const TONGUES: [Tongue; 15] = [
    Tongue {
        code: "en", first: 0, order: "dmy", nice: "ddd, d mmm yyyy", half: false,
        months: "January|February|March|April|May|June|July|August|September|October|November|December",
        short_months: "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec",
        days: "Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday",
        short_days: "Mon|Tue|Wed|Thu|Fri|Sat|Sun",
        words: "Today|Tomorrow|Yesterday|Clear|Week|From|To|Now|Apply|Cancel",
    },
    Tongue {
        code: "en-us", first: 6, order: "mdy", nice: "ddd, mmm d, yyyy", half: true,
        months: "January|February|March|April|May|June|July|August|September|October|November|December",
        short_months: "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec",
        days: "Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday",
        short_days: "Mon|Tue|Wed|Thu|Fri|Sat|Sun",
        words: "Today|Tomorrow|Yesterday|Clear|Week|From|To|Now|Apply|Cancel",
    },
    Tongue {
        code: "es", first: 0, order: "dmy", nice: "ddd, d mmm yyyy", half: false,
        months: "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
        short_months: "ene|feb|mar|abr|may|jun|jul|ago|sep|oct|nov|dic",
        days: "lunes|martes|miércoles|jueves|viernes|sábado|domingo",
        short_days: "lun|mar|mié|jue|vie|sáb|dom",
        words: "Hoy|Mañana|Ayer|Borrar|Semana|Desde|Hasta|Ahora|Aplicar|Cancelar",
    },
    Tongue {
        code: "fr", first: 0, order: "dmy", nice: "ddd d mmm yyyy", half: false,
        months: "janvier|février|mars|avril|mai|juin|juillet|août|septembre|octobre|novembre|décembre",
        short_months: "janv.|févr.|mars|avr.|mai|juin|juil.|août|sept.|oct.|nov.|déc.",
        days: "lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche",
        short_days: "lun.|mar.|mer.|jeu.|ven.|sam.|dim.",
        words: "Aujourd'hui|Demain|Hier|Effacer|Semaine|Du|Au|Maintenant|Appliquer|Annuler",
    },
    Tongue {
        code: "de", first: 0, order: "dmy", nice: "ddd, d. mmm yyyy", half: false,
        months: "Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember",
        short_months: "Jan.|Feb.|März|Apr.|Mai|Juni|Juli|Aug.|Sept.|Okt.|Nov.|Dez.",
        days: "Montag|Dienstag|Mittwoch|Donnerstag|Freitag|Samstag|Sonntag",
        short_days: "Mo|Di|Mi|Do|Fr|Sa|So",
        words: "Heute|Morgen|Gestern|Löschen|Woche|Von|Bis|Jetzt|Übernehmen|Abbrechen",
    },
    Tongue {
        code: "it", first: 0, order: "dmy", nice: "ddd d mmm yyyy", half: false,
        months: "gennaio|febbraio|marzo|aprile|maggio|giugno|luglio|agosto|settembre|ottobre|novembre|dicembre",
        short_months: "gen|feb|mar|apr|mag|giu|lug|ago|set|ott|nov|dic",
        days: "lunedì|martedì|mercoledì|giovedì|venerdì|sabato|domenica",
        short_days: "lun|mar|mer|gio|ven|sab|dom",
        words: "Oggi|Domani|Ieri|Cancella|Settimana|Dal|Al|Adesso|Applica|Annulla",
    },
    Tongue {
        code: "pt", first: 6, order: "dmy", nice: "ddd, d mmm yyyy", half: false,
        months: "janeiro|fevereiro|março|abril|maio|junho|julho|agosto|setembro|outubro|novembro|dezembro",
        short_months: "jan|fev|mar|abr|mai|jun|jul|ago|set|out|nov|dez",
        days: "segunda-feira|terça-feira|quarta-feira|quinta-feira|sexta-feira|sábado|domingo",
        short_days: "seg|ter|qua|qui|sex|sáb|dom",
        words: "Hoje|Amanhã|Ontem|Limpar|Semana|De|Até|Agora|Aplicar|Cancelar",
    },
    Tongue {
        code: "nl", first: 0, order: "dmy", nice: "ddd d mmm yyyy", half: false,
        months: "januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december",
        short_months: "jan|feb|mrt|apr|mei|jun|jul|aug|sep|okt|nov|dec",
        days: "maandag|dinsdag|woensdag|donderdag|vrijdag|zaterdag|zondag",
        short_days: "ma|di|wo|do|vr|za|zo",
        words: "Vandaag|Morgen|Gisteren|Wissen|Week|Van|Tot|Nu|Toepassen|Annuleren",
    },
    Tongue {
        code: "tr", first: 0, order: "dmy", nice: "d mmm yyyy ddd", half: false,
        months: "Ocak|Şubat|Mart|Nisan|Mayıs|Haziran|Temmuz|Ağustos|Eylül|Ekim|Kasım|Aralık",
        short_months: "Oca|Şub|Mar|Nis|May|Haz|Tem|Ağu|Eyl|Eki|Kas|Ara",
        days: "Pazartesi|Salı|Çarşamba|Perşembe|Cuma|Cumartesi|Pazar",
        short_days: "Pzt|Sal|Çar|Per|Cum|Cmt|Paz",
        words: "Bugün|Yarın|Dün|Temizle|Hafta|Başlangıç|Bitiş|Şimdi|Uygula|İptal",
    },
    Tongue {
        code: "ru", first: 0, order: "dmy", nice: "ddd, d mmm yyyy", half: false,
        months: "январь|февраль|март|апрель|май|июнь|июль|август|сентябрь|октябрь|ноябрь|декабрь",
        short_months: "янв.|февр.|мар.|апр.|мая|июн.|июл.|авг.|сент.|окт.|нояб.|дек.",
        days: "понедельник|вторник|среда|четверг|пятница|суббота|воскресенье",
        short_days: "пн|вт|ср|чт|пт|сб|вс",
        words: "Сегодня|Завтра|Вчера|Очистить|Неделя|С|По|Сейчас|Применить|Отмена",
    },
    Tongue {
        code: "hi", first: 6, order: "dmy", nice: "ddd, d mmm yyyy", half: true,
        months: "जनवरी|फ़रवरी|मार्च|अप्रैल|मई|जून|जुलाई|अगस्त|सितंबर|अक्टूबर|नवंबर|दिसंबर",
        short_months: "जन॰|फ़र॰|मार्च|अप्रैल|मई|जून|जुल॰|अग॰|सित॰|अक्टू॰|नव॰|दिस॰",
        days: "सोमवार|मंगलवार|बुधवार|गुरुवार|शुक्रवार|शनिवार|रविवार",
        short_days: "सोम|मंगल|बुध|गुरु|शुक्र|शनि|रवि",
        words: "आज|कल|बीता कल|हटाएँ|सप्ताह|से|तक|अभी|लागू करें|रद्द करें",
    },
    Tongue {
        code: "ar", first: 5, order: "dmy", nice: "ddd، d mmm yyyy", half: true,
        months: "يناير|فبراير|مارس|أبريل|مايو|يونيو|يوليو|أغسطس|سبتمبر|أكتوبر|نوفمبر|ديسمبر",
        short_months: "يناير|فبراير|مارس|أبريل|مايو|يونيو|يوليو|أغسطس|سبتمبر|أكتوبر|نوفمبر|ديسمبر",
        days: "الاثنين|الثلاثاء|الأربعاء|الخميس|الجمعة|السبت|الأحد",
        short_days: "اثنين|ثلاثاء|أربعاء|خميس|جمعة|سبت|أحد",
        words: "اليوم|غدًا|أمس|مسح|أسبوع|من|إلى|الآن|تطبيق|إلغاء",
    },
    Tongue {
        code: "ja", first: 6, order: "ymd", nice: "yyyy年m月d日(ddd)", half: false,
        months: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
        short_months: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
        days: "月曜日|火曜日|水曜日|木曜日|金曜日|土曜日|日曜日",
        short_days: "月|火|水|木|金|土|日",
        words: "今日|明日|昨日|クリア|週|開始|終了|現在|適用|キャンセル",
    },
    Tongue {
        code: "zh", first: 0, order: "ymd", nice: "yyyy年m月d日 ddd", half: false,
        months: "一月|二月|三月|四月|五月|六月|七月|八月|九月|十月|十一月|十二月",
        short_months: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
        days: "星期一|星期二|星期三|星期四|星期五|星期六|星期日",
        short_days: "周一|周二|周三|周四|周五|周六|周日",
        words: "今天|明天|昨天|清除|周|开始|结束|现在|应用|取消",
    },
    Tongue {
        code: "ko", first: 6, order: "ymd", nice: "yyyy년 m월 d일 (ddd)", half: true,
        months: "1월|2월|3월|4월|5월|6월|7월|8월|9월|10월|11월|12월",
        short_months: "1월|2월|3월|4월|5월|6월|7월|8월|9월|10월|11월|12월",
        days: "월요일|화요일|수요일|목요일|금요일|토요일|일요일",
        short_days: "월|화|수|목|금|토|일",
        words: "오늘|내일|어제|지우기|주|시작|끝|지금|적용|취소",
    },
];

fn nth(list: &'static str, at: usize) -> &'static str {
    list.split('|').nth(at).unwrap_or_default()
}

pub fn tongue(code: Option<&str>) -> &'static Tongue {
    let code = code.unwrap_or("en").trim().to_lowercase().replace('_', "-");
    let known = |code: &str| TONGUES.iter().find(|tongue| tongue.code == code);
    known(&code).or_else(|| known(code.split('-').next().unwrap_or_default())).unwrap_or(&TONGUES[0])
}

impl Tongue {
    pub fn month(&self, month: u32) -> &'static str {
        nth(self.months, month.saturating_sub(1) as usize)
    }

    pub fn short_month(&self, month: u32) -> &'static str {
        nth(self.short_months, month.saturating_sub(1) as usize)
    }

    pub fn day(&self, weekday: u32) -> &'static str {
        nth(self.days, weekday as usize)
    }

    pub fn short_day(&self, weekday: u32) -> &'static str {
        nth(self.short_days, weekday as usize)
    }

    pub fn word(&self, word: Word) -> &'static str {
        nth(self.words, word as usize)
    }

    pub fn rtl(&self) -> bool {
        self.code == "ar"
    }

    pub fn write(&self, date: Date, pattern: &str) -> String {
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
            match (letter, run) {
                ('y', 2) => out.push_str(&format!("{:02}", date.year.rem_euclid(100))),
                ('y', _) => out.push_str(&format!("{:04}", date.year)),
                ('m', 1) => out.push_str(&date.month.to_string()),
                ('m', 2) => out.push_str(&format!("{:02}", date.month)),
                ('m', 3) => out.push_str(self.short_month(date.month)),
                ('m', _) => out.push_str(self.month(date.month)),
                ('d', 1) => out.push_str(&date.day.to_string()),
                ('d', 2) => out.push_str(&format!("{:02}", date.day)),
                ('d', 3) => out.push_str(self.short_day(date.weekday())),
                ('d', _) => out.push_str(self.day(date.weekday())),
                _ => out.extend(std::iter::repeat(letter).take(run)),
            }
            rest = &rest[letter.len_utf8() * run..];
        }
        out
    }

    pub fn title(&self, month: i32) -> String {
        let first = Date::month_start(month);
        match self.code {
            "ja" | "zh" => format!("{}年{}月", first.year, first.month),
            "ko" => format!("{}년 {}월", first.year, first.month),
            _ => {
                let mut name = self.month(first.month).chars();
                let head: String = name.next().map(|letter| letter.to_uppercase().collect()).unwrap_or_default();
                format!("{head}{} {}", name.as_str(), first.year)
            }
        }
    }

    pub fn long(&self, date: Date) -> String {
        match self.order {
            "mdy" => self.write(date, "dddd, mmmm d, yyyy"),
            "ymd" => self.write(date, self.nice),
            _ => self.write(date, "dddd, d mmmm yyyy"),
        }
    }

    fn find_month(&self, word: &str) -> Option<u32> {
        find(self.months, word).or_else(|| find(self.short_months, word)).map(|at| at as u32 + 1)
    }

    fn find_day(&self, word: &str) -> Option<u32> {
        find(self.days, word).or_else(|| find(self.short_days, word)).map(|at| at as u32)
    }
}

fn find(list: &str, word: &str) -> Option<usize> {
    let same = |have: &str, part: bool| {
        let have = have.to_lowercase();
        let have = have.trim_end_matches('.');
        have == word || (part && word.chars().count() >= 3 && have.starts_with(word))
    };
    list.split('|').position(|have| same(have, false)).or_else(|| list.split('|').position(|have| same(have, true)))
}

fn plus(from: Date, count: i32, unit: &str) -> Option<Date> {
    let days = |days: i64| from.add_days(i64::from(count) * days);
    Some(match unit.trim_end_matches('s') {
        "d" | "day" => days(1),
        "w" | "wk" | "week" => days(7),
        "fortnight" => days(14),
        "m" | "mo" | "month" => from.add_months(count),
        "quarter" => from.add_months(count.checked_mul(3)?),
        "y" | "yr" | "year" => from.add_months(count.checked_mul(12)?),
        _ => return None,
    })
}

fn made(year: i32, month: u32, day: u32) -> Option<Date> {
    let date = Date::new(year, month, day);
    (date.month == month && date.day == day && (1..=9999).contains(&year)).then_some(date)
}

fn full_year(year: i32, digits: usize, today: Option<Date>) -> i32 {
    if digits > 2 {
        return year;
    }
    let now = today.map_or(2026, |today| today.year);
    let guess = now - now.rem_euclid(100) + year;
    if guess > now + 20 { guess - 100 } else { guess }
}

fn number(word: &str) -> Option<i32> {
    let small = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    match word {
        "a" | "an" => Some(1),
        _ => small.iter().position(|name| *name == word).map(|at| at as i32 + 1).or_else(|| word.parse().ok()),
    }
}

pub fn read(text: &str, today: Option<Date>, tongue: &Tongue) -> Option<Date> {
    let text = text.trim().to_lowercase();
    if text.is_empty() || text.len() > 60 {
        return None;
    }
    if let Some(date) = Date::parse(&text) {
        return made(date.year, date.month, date.day);
    }
    let english = &TONGUES[0];
    if let Some(today) = today {
        for (word, step) in [(Word::Today, 0), (Word::Tomorrow, 1), (Word::Yesterday, -1)] {
            if [tongue, english].iter().any(|tongue| tongue.word(word).to_lowercase() == text) {
                return Some(today.add_days(step));
            }
        }
        if text.starts_with(['+', '-']) {
            return text.len().le(&6).then(|| Date::resolve(&text, Some(today))).flatten();
        }
    }
    if text.chars().all(|letter| letter.is_ascii_digit()) {
        return digits(&text, today, tongue);
    }
    let mut spaced = String::with_capacity(text.len());
    for letter in text.chars() {
        let unit = "年月日년월일".contains(letter) && spaced.ends_with(|last: char| last.is_ascii_digit());
        spaced.push(if unit || ",،./-()".contains(letter) { ' ' } else { letter });
    }
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let bare: Vec<&str> = words.iter().copied().filter(|word| tongue.find_day(word).or_else(|| english.find_day(word)).is_none()).collect();
    if (bare.len() == 3 || bare.len() == words.len()) && bare.iter().all(|word| word.chars().all(|letter| letter.is_ascii_digit())) {
        return numbers(&bare, today, tongue);
    }
    today.and_then(|today| phrase(&words, today, tongue)).or_else(|| named(&words, today, tongue))
}

fn digits(text: &str, today: Option<Date>, tongue: &Tongue) -> Option<Date> {
    let part = |from: usize, to: usize| text.get(from..to);
    match text.len() {
        1 | 2 => {
            let (today, day) = (today?, text.parse().ok()?);
            made(today.year, today.month, day)
        }
        6 | 8 if tongue.order != "ymd" => numbers(&[part(0, 2)?, part(2, 4)?, part(4, text.len())?], today, tongue),
        8 => numbers(&[part(0, 4)?, part(4, 6)?, part(6, 8)?], today, tongue),
        _ => None,
    }
}

fn numbers(words: &[&str], today: Option<Date>, tongue: &Tongue) -> Option<Date> {
    let all: Vec<i32> = words.iter().map(|word| word.parse().ok()).collect::<Option<_>>()?;
    let unsigned = |number: i32| u32::try_from(number).ok();
    match all[..] {
        [year, month, day] if words[0].len() == 4 || tongue.order == "ymd" => made(full_year(year, words[0].len(), today), unsigned(month)?, unsigned(day)?),
        [one, two, year] => {
            let year = full_year(year, words[2].len(), today);
            let (day, month) = if tongue.order == "mdy" { (two, one) } else { (one, two) };
            made(year, unsigned(month)?, unsigned(day)?)
        }
        [one, two] => {
            let (day, month) = if tongue.order == "dmy" { (one, two) } else { (two, one) };
            made(today?.year, unsigned(month)?, unsigned(day)?)
        }
        _ => None,
    }
}

fn phrase(words: &[&str], today: Date, tongue: &Tongue) -> Option<Date> {
    let weekday = |word: &str| tongue.find_day(word).or_else(|| TONGUES[0].find_day(word));
    let ahead = |day: u32| i64::from((day + 7 - today.weekday()) % 7);
    let monday = today.add_days(-i64::from(today.weekday()));
    match words {
        ["in", count, unit] | [count, unit] | [count, unit, "from", "now" | "today"] if number(count).is_some() => plus(today, number(count)?, unit),
        [count, unit, "ago"] => plus(today, -number(count)?, unit),
        ["next", unit] => match weekday(unit) {
            Some(day) => Some(monday.add_days(7 + i64::from(day))),
            None => plus(today, 1, unit),
        },
        ["last" | "previous", unit] => match weekday(unit) {
            Some(day) => Some(today.add_days(match ahead(day) - 7 { 0 => -7, back => back })),
            None => plus(today, -1, unit),
        },
        ["this" | "on", day] | [day] if weekday(day).is_some() => Some(today.add_days(ahead(weekday(day)?))),
        ["eom"] | ["end", "of", "month"] | ["month", "end"] => Some(today.month_end()),
        ["start", "of", "month"] => Some(Date::month_start(today.month_index())),
        ["end", "of", "year"] | ["year", "end"] => made(today.year, 12, 31),
        ["start", "of", "year"] => made(today.year, 1, 1),
        ["end", "of", "week"] => Some(monday.add_days(6)),
        ["christmas"] => made(today.year, 12, 25),
        _ => None,
    }
}

fn named(words: &[&str], today: Option<Date>, tongue: &Tongue) -> Option<Date> {
    let month_of = |word: &str| tongue.find_month(word).or_else(|| TONGUES[0].find_month(word));
    let day_of = |word: &str| tongue.find_day(word).or_else(|| TONGUES[0].find_day(word));
    let sure = words.iter().any(|word| month_of(word).is_some() && day_of(word).is_none());
    let mut month = None;
    let mut found: Vec<(i32, usize)> = Vec::new();
    for word in words {
        let plain = ["st", "nd", "rd", "th"].iter().find_map(|end| word.strip_suffix(end).filter(|rest| rest.parse::<u32>().is_ok())).unwrap_or(word);
        if let Ok(count) = plain.parse() {
            found.push((count, plain.len()));
        } else if let Some(at) = month_of(word).filter(|_| month.is_none() && !(sure && day_of(word).is_some())) {
            month = Some(at);
        } else if day_of(word).is_none() && !["of", "de", "the"].contains(word) {
            return None;
        }
    }
    let month = month?;
    let (day, year) = match found[..] {
        [] => (1, None),
        [(year, 4)] => (1, Some((year, 4))),
        [(day, _)] => (day, None),
        [(year, 4), (day, _)] | [(day, _), (year, 4)] => (day, Some((year, 4))),
        [(day, _), year] => (day, Some(year)),
        _ => return None,
    };
    let year = match year {
        Some((year, digits)) => full_year(year, digits, today),
        None => today?.year,
    };
    made(year, month, u32::try_from(day).ok()?)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)?;
        if self.second > 0 {
            write!(f, ":{:02}", self.second)?;
        }
        Ok(())
    }
}

impl Time {
    pub fn new(hour: u32, minute: u32, second: u32) -> Option<Time> {
        (hour < 24 && minute < 60 && second < 60).then_some(Time { hour, minute, second })
    }

    pub fn parse(text: &str) -> Option<Time> {
        let mut parts = text.trim().splitn(3, ':');
        let hour = parts.next()?.parse().ok()?;
        let minute = parts.next()?.parse().ok()?;
        let second = parts.next().map_or(Some(0), |text| text.split('.').next().and_then(|text| text.parse().ok()))?;
        Time::new(hour, minute, second)
    }

    pub fn seconds(self) -> u32 {
        self.hour * 3600 + self.minute * 60 + self.second
    }

    pub fn from_seconds(seconds: i64) -> Time {
        let seconds = seconds.rem_euclid(86_400) as u32;
        Time { hour: seconds / 3600, minute: seconds / 60 % 60, second: seconds % 60 }
    }

    pub fn write(self, half: bool, seconds: bool) -> String {
        let tail = if seconds { format!(":{:02}", self.second) } else { String::new() };
        if half {
            let hour = if self.hour % 12 == 0 { 12 } else { self.hour % 12 };
            format!("{hour}:{:02}{tail} {}", self.minute, if self.hour < 12 { "AM" } else { "PM" })
        } else {
            format!("{:02}:{:02}{tail}", self.hour, self.minute)
        }
    }

    pub fn read(text: &str) -> Option<Time> {
        let text = text.trim().to_lowercase().replace([' ', '.'], "");
        match text.as_str() {
            "noon" | "midday" => return Time::new(12, 0, 0),
            "midnight" => return Time::new(0, 0, 0),
            _ => {}
        }
        let (body, half) = ["am", "pm", "a", "p"].iter().find_map(|end| text.strip_suffix(end).map(|body| (body, Some(end.starts_with('p'))))).unwrap_or((&text, None));
        let time = if body.contains(':') {
            Time::parse(body)?
        } else if body.is_empty() || !body.chars().all(|letter| letter.is_ascii_digit()) {
            return None;
        } else {
            let whole: u32 = body.parse().ok()?;
            match body.len() {
                1 | 2 => Time::new(whole, 0, 0)?,
                3 | 4 => Time::new(whole / 100, whole % 100, 0)?,
                _ => return None,
            }
        };
        match half {
            None => Some(time),
            Some(pm) if (1..=12).contains(&time.hour) => Some(Time { hour: time.hour % 12 + if pm { 12 } else { 0 }, ..time }),
            Some(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Rule {
    Weekday(u32),
    Weekend,
    Workday,
    Past,
    Future,
    Yearly(u32, u32),
    Span(Date, Date),
}

impl Rule {
    fn new(text: &str, today: Option<Date>) -> Option<Rule> {
        let text = text.trim().to_lowercase();
        match text.as_str() {
            "weekends" => return Some(Rule::Weekend),
            "weekdays" => return Some(Rule::Workday),
            "past" => return Some(Rule::Past),
            "future" => return Some(Rule::Future),
            _ => {}
        }
        if let Some(day) = TONGUES[0].find_day(&text) {
            return Some(Rule::Weekday(day));
        }
        if let Some((from, to)) = text.split_once("..") {
            return Some(Rule::Span(Date::resolve(from, today)?, Date::resolve(to, today)?));
        }
        if let Some((month, day)) = text.split_once('-').filter(|(month, day)| month.len() == 2 && day.len() == 2) {
            return Some(Rule::Yearly(month.parse().ok()?, day.parse().ok()?));
        }
        Date::resolve(&text, today).map(|date| Rule::Span(date, date))
    }

    fn hits(&self, date: Date, today: Option<Date>) -> bool {
        match *self {
            Rule::Weekday(day) => date.weekday() == day,
            Rule::Weekend => date.weekday() >= 5,
            Rule::Workday => date.weekday() < 5,
            Rule::Past => today.is_some_and(|today| date < today),
            Rule::Future => today.is_some_and(|today| date > today),
            Rule::Yearly(month, day) => (date.month, date.day) == (month, day),
            Rule::Span(from, to) => date >= from && date <= to,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Early(Date),
    Late(Date),
    Closed,
}

impl Why {
    pub fn text(self, tongue: &Tongue) -> String {
        match self {
            Why::Early(min) => format!("The earliest day is {}", tongue.write(min, tongue.nice)),
            Why::Late(max) => format!("The latest day is {}", tongue.write(max, tongue.nice)),
            Why::Closed => "That day is not available".into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    pub today: Option<Date>,
    pub min: Option<Date>,
    pub max: Option<Date>,
    off: Vec<Rule>,
    only: Option<Vec<Rule>>,
}

impl Rules {
    pub fn new(today: Option<Date>, min: Option<&str>, max: Option<&str>, off: Option<&Strs>, only: Option<&Strs>) -> Rules {
        let edge = |text: Option<&str>| text.and_then(|text| Date::resolve(text, today));
        let rules = |list: &Strs| list.0.iter().filter_map(|text| Rule::new(text, today)).collect::<Vec<_>>();
        Rules { today, min: edge(min), max: edge(max), off: off.map(rules).unwrap_or_default(), only: only.map(rules) }
    }

    pub fn why(&self, date: Date) -> Option<Why> {
        if let Some(min) = self.min.filter(|min| date < *min) {
            return Some(Why::Early(min));
        }
        if let Some(max) = self.max.filter(|max| date > *max) {
            return Some(Why::Late(max));
        }
        let hit = |rules: &[Rule]| rules.iter().any(|rule| rule.hits(date, self.today));
        (hit(&self.off) || self.only.as_deref().is_some_and(|only| !hit(only))).then_some(Why::Closed)
    }

    pub fn open(&self, date: Date) -> bool {
        self.why(date).is_none()
    }

    pub fn clamp(&self, date: Date) -> Date {
        let date = self.min.map_or(date, |min| date.max(min));
        self.max.map_or(date, |max| date.min(max))
    }

    pub fn month_open(&self, month: i32) -> bool {
        let first = Date::month_start(month);
        self.min.map_or(true, |min| min <= first.month_end()) && self.max.map_or(true, |max| max >= first)
    }

    pub fn year_open(&self, year: i32) -> bool {
        self.min.map_or(true, |min| min.year <= year) && self.max.map_or(true, |max| max.year >= year)
    }

    pub fn next_open(&self, from: Date, back: bool) -> Option<Date> {
        let step = if back { -1 } else { 1 };
        (0..732).map(|count| from.add_days(count * step)).find(|date| self.open(*date))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub from: Date,
    pub to: Date,
    pub hue: Option<&'static str>,
    pub text: String,
}

pub fn marks(list: Option<&Strs>, today: Option<Date>) -> Vec<Mark> {
    let one = |line: &String| {
        let (when, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        let (from, to) = match when.split_once("..") {
            Some((from, to)) => (Date::resolve(from, today)?, Date::resolve(to, today)?),
            None => Date::resolve(when, today).map(|date| (date, date))?,
        };
        let (first, after) = rest.trim().split_once(' ').unwrap_or((rest.trim(), ""));
        let color = Color::parse(first);
        let text = if color.is_some() { after } else { rest };
        Some(Mark { from, to, hue: color.map(hue), text: text.trim().into() })
    };
    list.map(|list| list.0.iter().filter_map(one).collect()).unwrap_or_default()
}

pub fn notes(list: Option<&Strs>, today: Option<Date>) -> Vec<(Date, String)> {
    let one = |line: &String| {
        let (when, text) = line.split_once('=')?;
        Some((Date::resolve(when, today)?, text.trim().to_string()))
    };
    list.map(|list| list.0.iter().filter_map(one).collect()).unwrap_or_default()
}

pub fn walk(date: Date, key: &str, shift: bool, first: u32, rtl: bool) -> Option<Date> {
    let lead = i64::from((date.weekday() + 7 - first) % 7);
    Some(match (key, rtl) {
        ("ArrowLeft", false) | ("ArrowRight", true) => date.add_days(-1),
        ("ArrowRight", false) | ("ArrowLeft", true) => date.add_days(1),
        ("ArrowUp", _) => date.add_days(-7),
        ("ArrowDown", _) => date.add_days(7),
        ("Home", _) => date.add_days(-lead),
        ("End", _) => date.add_days(6 - lead),
        ("PageUp", _) => date.add_months(if shift { -12 } else { -1 }),
        ("PageDown", _) => date.add_months(if shift { 12 } else { 1 }),
        _ => return None,
    })
}
