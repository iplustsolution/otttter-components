use otttter_components::kit::picker::Date;
use otttter_components::kit::when::{marks, notes, read, tongue, walk, Rules, Time, Why, Word};
use otttter_components::Strs;

fn day(text: &str) -> Date {
    Date::parse(text).unwrap()
}

#[test]
fn dates_are_read_the_way_people_write_them() {
    let today = Some(day("2026-12-04"));
    let en = tongue(None);
    for (typed, date) in [
        ("today", "2026-12-04"), ("Tomorrow", "2026-12-05"), ("yesterday", "2026-12-03"), ("+3", "2026-12-07"), ("+2w", "2026-12-18"), ("in 3 days", "2026-12-07"),
        ("two weeks ago", "2026-11-20"), ("next month", "2027-01-04"), ("fri", "2026-12-04"), ("monday", "2026-12-07"), ("next fri", "2026-12-11"), ("last friday", "2026-11-27"),
        ("4/12/2026", "2026-12-04"), ("04.12.26", "2026-12-04"), ("4-12", "2026-12-04"), ("04122026", "2026-12-04"), ("2026-12-04", "2026-12-04"), ("24", "2026-12-24"),
        ("4 dec 2026", "2026-12-04"), ("Dec 4, 2026", "2026-12-04"), ("4th of december", "2026-12-04"), ("fri, 4 dec 2026", "2026-12-04"), ("march 2027", "2027-03-01"),
        ("end of month", "2026-12-31"), ("15 jun 90", "1990-06-15"),
    ] {
        assert_eq!(read(typed, today, en), Some(day(date)), "{typed}");
    }
    for typed in ["", "hello", "31/2/2026", "99", "32 dec", "next", "fri dog", "٤/12", "0/0/0", "2147483648", "in 2147483647 years", "9999999999 dec"] {
        assert_eq!(read(typed, today, en), None, "{typed}");
    }
    assert_eq!(read("12/4/2026", today, tongue(Some("en-US"))), Some(day("2026-12-04")));
    assert_eq!(read("4 diciembre", today, tongue(Some("es-MX"))), Some(day("2026-12-04")));
    assert_eq!(read("2026年12月4日", today, tongue(Some("ja"))), Some(day("2026-12-04")));
    assert_eq!(read("morgen", today, tongue(Some("de"))), Some(day("2026-12-05")));
}

#[test]
fn every_language_is_whole() {
    for code in ["en", "en-us", "es", "fr", "de", "it", "pt", "nl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        let tongue = tongue(Some(code));
        assert_eq!(tongue.code, code);
        assert!((1..=12).all(|month| !tongue.month(month).is_empty() && !tongue.short_month(month).is_empty()), "{code}");
        assert!((0..7).all(|day| !tongue.day(day).is_empty() && !tongue.short_day(day).is_empty()), "{code}");
        assert!(!tongue.word(Word::Cancel).is_empty(), "{code}");
        for month in 1..=12 {
            let date = Date::new(2026, month, 14);
            assert_eq!(read(&tongue.write(date, tongue.nice), Some(date), tongue), Some(date), "{code} {}", tongue.write(date, tongue.nice));
        }
    }
    assert_eq!(tongue(None).write(day("2026-12-04"), tongue(None).nice), "Fri, 4 Dec 2026");
    assert_eq!(tongue(None).write(day("2026-12-04"), "dd/mm/yy 'day' d"), "04/12/26 day 4");
    assert_eq!(tongue(Some("es")).title(2026 * 12 + 11), "Diciembre 2026");
}

#[test]
fn rules_marks_and_times() {
    let today = Some(day("2026-12-04"));
    let off = Strs::from(["sun", "12-25", "2026-12-10..2026-12-12"]);
    let rules = Rules::new(today, Some("0"), Some("+2m"), Some(&off), None);
    assert_eq!(rules.why(day("2026-12-03")), Some(Why::Early(day("2026-12-04"))));
    assert_eq!(rules.why(day("2027-03-01")), Some(Why::Late(day("2027-02-04"))));
    assert!(["2026-12-06", "2026-12-25", "2026-12-11"].iter().all(|text| rules.why(day(text)) == Some(Why::Closed)));
    assert_eq!(rules.next_open(day("2026-12-10"), false), Some(day("2026-12-14")));
    let only = Rules::new(today, None, None, None, Some(&Strs::from(["fri"])));
    assert!(only.open(day("2026-12-11")) && !only.open(day("2026-12-12")));
    let found = marks(Some(&Strs::from(["2026-12-11", "+1 emerald Team lunch", "2026-12-20..2026-12-22 Holiday"])), today);
    assert_eq!((found[1].hue, found[1].text.as_str(), found[2].text.as_str(), found[2].to), (Some("emerald"), "Team lunch", "Holiday", day("2026-12-22")));
    assert_eq!(notes(Some(&Strs::from(["2026-12-11=$120"])), today), [(day("2026-12-11"), "$120".to_string())]);
    for (typed, time) in [("3pm", "15:00"), ("3:30 p.m.", "15:30"), ("1530", "15:30"), ("9", "09:00"), ("noon", "12:00"), ("12am", "00:00"), ("23:59:58", "23:59:58")] {
        assert_eq!(Time::read(typed).unwrap().to_string(), time);
    }
    assert!(["25", "13pm", "9:75", "abc", ""].iter().all(|text| Time::read(text).is_none()));
    assert_eq!(Time::read("15:05").unwrap().write(true, false), "3:05 PM");
    assert_eq!(walk(day("2026-12-04"), "Home", false, 6, false), Some(day("2026-11-29")));
    assert_eq!(walk(day("2026-12-04"), "ArrowLeft", false, 0, true), Some(day("2026-12-05")));
}
