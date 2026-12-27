#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::day::words::{age, away, feast, masked, split_time};
use otttter_components::kit::day::{Deed, Kit, Unit};
use otttter_components::kit::entry::teller;
use otttter_components::kit::picker::Date;
use otttter_components::kit::tag::judge;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::when::{tongue, Time};
use otttter_components::kit::Daypick;
use otttter_components::{datepick, icons};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

fn day(text: &str) -> Date {
    Date::parse(text).unwrap()
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
}

impl Hand {
    fn new(words: &[&'static str], value: &str, set: impl FnOnce(&mut Daypick<()>)) -> Hand {
        let mut p = Daypick::<()> { today: Some("2026-12-04".into()), ..Daypick::default() };
        words.iter().for_each(|word| p.look.set_in(word, Daypick::<()>::WORDS));
        set(&mut p);
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now: value.into() }
    }

    fn plain(words: &[&'static str], value: &str) -> Hand {
        Hand::new(words, value, |_| {})
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Day(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        for (wait, act) in std::mem::take(&mut deeds.later) {
            if wait == 0 {
                self.kit.act(&mut self.mind, &self.now, &act, &Press::default());
            } else {
                deeds.later.push((wait, act));
            }
        }
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<String> {
        self.with(deed, Press::default())
    }

    fn typed(&mut self, text: &str) {
        self.with(Deed::Type, Press { value: text.into(), ..Press::default() });
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<String> {
        self.with(deed, Press { key: key.into(), value: "x".into(), ..Press::default() })
    }

    fn bit(&mut self, bit: usize, text: &str) -> Deeds<String> {
        self.with(Deed::Bit(bit), Press { value: text.into(), ..Press::default() })
    }

    fn leave(&mut self) {
        let mark = self.act(Deed::Out).later.into_iter().find_map(|(_, act)| match act { Act::Day(Deed::Left(mark)) => Some(mark), _ => None }).unwrap();
        self.act(Deed::Left(mark));
    }

    fn note(&self) -> String {
        self.mind.day.note.as_ref().map(|note| note.text.clone()).unwrap_or_default()
    }
}

#[test]
fn a_day_is_picked_told_and_cleared() {
    let mut hand = Hand::new(&[], "", |p| p.change = Some(teller(hear)));
    hand.act(Deed::Day(day("2026-12-11")));
    assert_eq!((hand.now.as_str(), hand.mind.said.as_str()), ("2026-12-11", "Fri, 11 Dec 2026"));
    hand.act(Deed::Day(day("2026-12-11")));
    hand.act(Deed::Clear);
    assert_eq!(hand.now, "");
    assert_eq!(heard(), ["2026-12-11", ""]);
}

#[test]
fn blocked_days_say_why_and_offer_the_nearest() {
    let mut hand = Hand::new(&[], "", |p| {
        p.min = Some("2026-12-03".into());
        p.off = Some(["sun", "holidays"].into());
        p.reasons = Some(["sun=Closed on Sundays"].into());
        p.holidays = Some("us".into());
    });
    hand.act(Deed::Day(day("2026-12-06")));
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("", "Closed on Sundays"));
    assert_eq!(hand.mind.day.note.as_ref().unwrap().near, Some(day("2026-12-07")));
    hand.act(Deed::Day(day("2026-12-25")));
    assert_eq!(hand.note(), "Christmas Day");
    hand.act(Deed::Day(day("2026-12-02")));
    assert_eq!(hand.mind.day.note.as_ref().unwrap().near, Some(day("2026-12-03")));
    hand.act(Deed::Near(day("2026-12-03")));
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("2026-12-03", ""));
    let mut own = Hand::new(&[], "", |p| p.check = Some(judge(|day: String| day.ends_with("13").then_some("No 13th, sorry"))));
    own.act(Deed::Day(day("2026-12-13")));
    assert_eq!((own.now.as_str(), own.note().as_str()), ("", "No 13th, sorry"));
}

#[test]
fn typing_understands_and_guesses() {
    let mut hand = Hand::plain(&["typed"], "");
    hand.typed("next fri");
    assert_eq!(hand.now, "");
    assert_eq!(hand.mind.said, "Fri, 11 Dec 2026");
    hand.key(Deed::TypeKey, "Enter");
    assert_eq!(hand.now, "2026-12-11");
    hand.typed("15 jun 90");
    hand.leave();
    assert_eq!(hand.now, "1990-06-15");
    hand.typed("banana");
    hand.leave();
    assert_eq!(hand.now, "1990-06-15");
    assert!(hand.note().contains("could not read"));
    hand.typed("");
    hand.leave();
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("", ""));
    let kit = &hand.kit;
    let dates = |text: &str| kit.guesses(text).into_iter().map(|guess| guess.date.to_string()).collect::<Vec<_>>();
    assert_eq!(dates("fri")[..2], ["2026-12-04", "2026-12-11"]);
    assert_eq!(dates("4 d")[..2], ["2026-12-08", "2026-12-04"]);
    assert_eq!(dates("9")[..2], ["2026-12-09", "2027-01-09"]);
    assert_eq!(dates("tom")[0], "2026-12-05");
    assert_eq!(dates("3 jan")[0], "2027-01-03");
    assert_eq!(dates("3 jan 2026")[0], "2026-01-03");
    assert_eq!(dates("1 nov")[..2], ["2026-11-01", "2027-11-01"]);
    assert_eq!(dates("200 days ago")[0], "2026-05-18");
    assert_eq!(dates("").len(), 4);
    for odd in ["9999999999", "31 feb", "in 99999999 years", "é", "+", "-", "1 ", "日", "٤", "0", "32"] {
        kit.guesses(odd);
    }
}

#[test]
fn the_offered_day_keeps_the_typed_time() {
    let mut hand = Hand::new(&["typed", "time"], "", |p| p.off = Some(["weekends"].into()));
    hand.typed("sun 3pm");
    hand.key(Deed::TypeKey, "Enter");
    assert_eq!(hand.now, "");
    hand.act(Deed::Near(day("2026-12-07")));
    assert_eq!(hand.now, "2026-12-07T15:00");
}

#[test]
fn typing_a_blocked_day_offers_another() {
    let mut hand = Hand::new(&["typed"], "", |p| p.off = Some(["weekends"].into()));
    hand.typed("sunday");
    hand.key(Deed::TypeKey, "Enter");
    assert_eq!(hand.now, "");
    assert_eq!(hand.mind.day.note.as_ref().unwrap().near, Some(day("2026-12-07")));
    hand.act(Deed::Near(day("2026-12-07")));
    assert_eq!(hand.now, "2026-12-07");
    hand.typed("sun");
    hand.key(Deed::TypeKey, "ArrowDown");
    hand.key(Deed::TypeKey, "Enter");
    assert_eq!(hand.now, "2026-12-07");
}

#[test]
fn a_value_from_outside_wins_over_old_typing() {
    let mut hand = Hand::plain(&["typed"], "");
    hand.typed("tomorrow");
    hand.now = "2027-01-01".into();
    hand.leave();
    assert_eq!(hand.now, "2027-01-01");
    let mut parts = Hand::plain(&["parts"], "2026-12-04");
    parts.bit(0, "1");
    parts.now = "2027-05-06".into();
    parts.leave();
    assert_eq!(parts.now, "2027-05-06");
}

#[test]
fn the_mask_writes_the_slashes() {
    let run = |keys: &str, order: &str| {
        let mut now = String::new();
        for key in keys.chars() {
            now = masked(&now, &format!("{now}{key}"), order);
        }
        now
    };
    assert_eq!(run("04122026", "dmy"), "04/12/2026");
    assert_eq!(run("4122026", "dmy"), "04/12/2026");
    assert_eq!(run("4/2/2026", "dmy"), "04/02/2026");
    assert_eq!(run("1/2/2026", "mdy"), "01/02/2026");
    assert_eq!(run("20261204", "ymd"), "2026/12/04");
    assert_eq!(run("041220267", "dmy"), "04/12/2026");
    assert_eq!(masked("04/", "04", "dmy"), "04");
    assert_eq!(masked("04/12/2026", "04/1/2026", "dmy"), "04/01/2026");
    assert_eq!(masked("04", "0", "dmy"), "0");
    let mut hand = Hand::plain(&["mask"], "");
    hand.typed("04/12/202");
    assert_eq!(hand.now, "");
    hand.typed("04/12/2026");
    assert_eq!(hand.now, "2026-12-04");
    hand.typed("31/02/2026");
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("2026-12-04", "That day does not exist"));
}

#[test]
fn parts_jump_turn_and_finish() {
    let mut hand = Hand::plain(&["parts"], "");
    let next = |deeds: Deeds<String>| match deeds.ask { Some(Ask::Select(id)) => id, _ => String::new() };
    assert_eq!(next(hand.bit(0, "2")), "");
    assert_eq!(next(hand.bit(0, "29")), "date-o1-b1");
    assert_eq!(next(hand.bit(1, "2")), "date-o1-b2");
    hand.bit(2, "2027");
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("", "That day does not exist"));
    hand.bit(2, "2028");
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("2028-02-29", ""));
    hand.key(Deed::BitKey(2), "ArrowUp");
    assert_eq!(hand.now, "2029-02-28");
    hand.key(Deed::BitKey(0), "ArrowUp");
    assert_eq!(hand.now, "2029-02-01");
    hand.key(Deed::BitKey(1), "ArrowDown");
    assert_eq!(hand.now, "2029-01-01");
    assert_eq!(next(hand.key(Deed::BitKey(1), "ArrowLeft")), "date-o1");
    assert_eq!(next(hand.with(Deed::BitKey(2), Press { key: "Backspace".into(), ..Press::default() })), "date-o1-b1");
    hand.bit(0, "9x");
    assert_eq!(hand.now, "2029-01-09");
    hand.bit(2, "31");
    hand.leave();
    assert_eq!(hand.now, "2031-01-09");
    hand.bit(0, "");
    hand.leave();
    assert_eq!((hand.now.as_str(), hand.note().as_str()), ("2031-01-09", "Finish the date"));
    for bit in 0..3 {
        hand.bit(bit, "");
    }
    hand.leave();
    assert_eq!(hand.now, "");
    let mut empty = Hand::plain(&["parts"], "");
    empty.key(Deed::BitKey(0), "ArrowUp");
    assert_eq!(empty.mind.day.bits.as_ref().unwrap().0[0], "04");
}

#[test]
fn parts_hold_the_time_too() {
    let mut hand = Hand::plain(&["parts", "time", "ampm"], "2026-12-04T09:30");
    hand.act(Deed::Flip);
    assert_eq!(hand.now, "2026-12-04T21:30");
    hand.bit(3, "12");
    assert_eq!(hand.now, "2026-12-04T12:30");
    hand.key(Deed::BitKey(5), "a");
    assert_eq!(hand.now, "2026-12-04T00:30");
    hand.key(Deed::BitKey(4), "ArrowDown");
    assert_eq!(hand.now, "2026-12-04T00:29");
}

#[test]
fn the_keyboard_walks_the_panel() {
    let mut hand = Hand::new(&[], "2026-12-31", |p| p.max = Some("2027-02-28".into()));
    hand.act(Deed::Open);
    let deeds = hand.key(Deed::DayKey(day("2026-12-31")), "ArrowRight");
    assert_eq!(deeds.focus.as_deref(), Some("date-o1-2027-01-01"));
    assert_eq!((hand.mind.day.month, hand.mind.day.way), (Some(2027 * 12), "next"));
    let far = hand.with(Deed::DayKey(day("2027-01-01")), Press { key: "PageDown".into(), shift: true, ..Press::default() });
    assert_eq!(far.focus.as_deref(), Some("date-o1-2027-02-28"));
    assert_eq!(hand.key(Deed::DayKey(day("2027-02-28")), "t").focus.as_deref(), Some("date-o1-2026-12-04"));
    assert_eq!(hand.act(Deed::Up).focus.as_deref(), Some("date-o1-m24323"));
    assert_eq!(hand.key(Deed::MonthKey(24323), "ArrowRight").focus.as_deref(), Some("date-o1-m24324"));
    assert_eq!(hand.key(Deed::MonthKey(24325), "ArrowRight").focus, None);
    hand.act(Deed::Month(24324));
    assert_eq!(hand.mind.day.level, Some(0));
}

#[test]
fn the_closed_field_steps_over_blocked_days() {
    let mut hand = Hand::new(&["stepper"], "2026-12-04", |p| p.off = Some(["weekends"].into()));
    hand.act(Deed::Step(1));
    assert_eq!(hand.now, "2026-12-07");
    hand.key(Deed::Key, "ArrowLeft");
    assert_eq!(hand.now, "2026-12-04");
    hand.key(Deed::Key, "ArrowDown");
    assert_eq!(hand.now, "2026-12-11");
    hand.key(Deed::Key, "PageDown");
    assert_eq!(hand.now, "2027-01-11");
    hand.key(Deed::Key, "Delete");
    assert_eq!(hand.now, "");
    hand.act(Deed::Step(1));
    assert_eq!(hand.now, "2026-12-04");
    let mut end = Hand::new(&[], "2026-12-04", |p| p.max = Some("0".into()));
    end.act(Deed::Step(1));
    assert_eq!((end.now.as_str(), end.note().as_str()), ("2026-12-04", "The latest day is Fri, 4 Dec 2026"));
    let mut edge = Hand::plain(&[], "9999-12-31");
    edge.act(Deed::Step(1));
    assert_eq!(edge.now, "9999-12-31");
}

#[test]
fn time_moves_and_stays_in_the_open_hours() {
    let mut hand = Hand::new(&["time"], "", |p| p.hours = Some("09:00-17:00".into()));
    hand.act(Deed::Nudge(0, 1));
    assert_eq!(hand.now, "");
    hand.act(Deed::Day(day("2026-12-04")));
    assert_eq!(hand.now, "2026-12-04T10:00");
    hand.act(Deed::Nudge(1, 1));
    assert_eq!(hand.now, "2026-12-04T10:05");
    hand.act(Deed::Nudge(1, -1));
    hand.act(Deed::Nudge(1, -1));
    assert_eq!(hand.now, "2026-12-04T09:55");
    hand.with(Deed::Clock(0), Press { value: "1".into(), ..Press::default() });
    hand.with(Deed::Clock(0), Press { value: "19".into(), ..Press::default() });
    assert_eq!(hand.now, "2026-12-04T17:00");
    hand.act(Deed::Day(day("2026-12-08")));
    assert_eq!(hand.now, "2026-12-08T17:00");
    let mut typed = Hand::plain(&["typed", "time"], "");
    typed.typed("fri 3pm");
    typed.key(Deed::TypeKey, "Enter");
    assert_eq!(typed.now, "2026-12-04T15:00");
    assert_eq!(split_time("4 dec at 9"), ("4 dec".into(), Time::new(9, 0, 0)));
    assert_eq!(split_time("4 dec 2026"), ("4 dec 2026".into(), None));
    let mut slots = Hand::new(&["slots"], "2026-12-04T09:00", |p| p.taken = Some(["2026-12-04T10:00"].into()));
    slots.act(Deed::Slot(Time::new(10, 0, 0).unwrap()));
    assert_eq!((slots.now.as_str(), slots.note().as_str()), ("2026-12-04T09:00", "10:00 is taken"));
}

#[test]
fn confirm_waits_for_apply() {
    let mut hand = Hand::plain(&["confirm"], "2026-12-04");
    hand.act(Deed::Day(day("2026-12-09")));
    assert_eq!(hand.now, "2026-12-04");
    hand.act(Deed::Cancel);
    hand.act(Deed::Apply);
    assert_eq!(hand.now, "2026-12-04");
    hand.act(Deed::Day(day("2026-12-09")));
    hand.act(Deed::Open);
    hand.act(Deed::Apply);
    assert_eq!(hand.now, "2026-12-04");
    hand.act(Deed::Day(day("2026-12-09")));
    hand.act(Deed::Apply);
    assert_eq!(hand.now, "2026-12-09");
}

#[test]
fn many_days_toggle_fill_and_stop_at_the_limit() {
    let mut hand = Hand::new(&["many"], "2026-12-04", |p| p.limit = Some(4.into()));
    hand.act(Deed::Day(day("2026-12-02")));
    assert_eq!(hand.now, "2026-12-02,2026-12-04");
    hand.act(Deed::Day(day("2026-12-04")));
    assert_eq!(hand.now, "2026-12-02");
    hand.with(Deed::Day(day("2026-12-06")), Press { shift: true, ..Press::default() });
    assert_eq!(hand.now, "2026-12-02,2026-12-04,2026-12-05,2026-12-06");
    hand.act(Deed::Day(day("2026-12-20")));
    assert_eq!(hand.note(), "You can pick up to 4 days");
    hand.act(Deed::Drop(day("2026-12-05")));
    assert_eq!(hand.now, "2026-12-02,2026-12-04,2026-12-06");
}

#[test]
fn weeks_months_quarters_and_years_have_their_own_values() {
    for (pick, date, value, text) in [
        ("week", "2027-01-02", "2026-W53", "Week 53 · 28 Dec – 3 Jan"), ("month", "2026-12-19", "2026-12", "December 2026"), ("quarter", "2026-12-19", "2026-Q4", "Q4 2026"), ("year", "2026-12-19", "2026", "2026"),
    ] {
        let mut hand = Hand::new(&[], "", |p| p.pick = Some(pick.into()));
        hand.act(Deed::Day(day(date)));
        assert_eq!(hand.now, value);
        assert_eq!(hand.kit.text(&hand.kit.read(value)), text);
        assert_eq!(hand.kit.write(&hand.kit.read(value)), value);
        hand.act(Deed::Step(1));
        hand.act(Deed::Step(-1));
        assert_eq!(hand.now, value);
    }
    for (unit, text) in [(Unit::Week, "2026-W49"), (Unit::Quarter, "Q4 2026")] {
        assert!(unit.read(text).is_some());
    }
    for bad in ["", "2026-W54", "2026-Q5", "2026-13", "x", "99999", "99999999999-01-01"] {
        for unit in [Unit::Day, Unit::Week, Unit::Month, Unit::Quarter, Unit::Year] {
            assert_eq!(unit.read(bad), None, "{bad}");
        }
    }
    let half = Hand::new(&[], "", |p| {
        p.pick = Some("month".into());
        p.min = Some("2026-12-15".into());
    });
    assert_eq!(half.kit.why(day("2026-12-01")), None);
    assert!(half.kit.why(day("2026-11-01")).is_some());
}

#[test]
fn words_for_days_ages_and_holidays() {
    assert_eq!(away(7, tongue(None)), "in 7 days");
    assert_eq!(away(-1, tongue(None)), "Yesterday");
    assert_eq!(away(-3, tongue(Some("fr"))), "il y a 3 jours");
    assert_eq!(away(3, tongue(Some("ja"))), "3日後");
    assert_eq!(age(day("1990-12-05"), day("2026-12-04")), Some(35));
    assert_eq!(age(day("1990-12-04"), day("2026-12-04")), Some(36));
    assert_eq!(age(day("2027-01-01"), day("2026-12-04")), None);
    assert_eq!(feast("US", day("2020-06-19")), None);
    assert_eq!(feast("us", day("2026-06-19")), Some("Juneteenth"));
    assert_eq!(feast("uk", day("2026-12-26")), Some("Boxing Day"));
    assert_eq!(feast("xx", day("2026-12-25")), None);
}

#[test]
fn a_locked_field_does_not_change() {
    for words in [&["disabled"][..], &["readonly"][..]] {
        let mut hand = Hand::plain(words, "2026-12-04");
        for deed in [Deed::Day(day("2026-12-09")), Deed::Clear, Deed::Wipe, Deed::Step(1), Deed::Preset(0), Deed::Today] {
            hand.act(deed);
        }
        assert_eq!(hand.now, "2026-12-04");
    }
}

#[test]
fn a_birthday_starts_at_the_years() {
    let mut hand = Hand::plain(&["birthday"], "");
    hand.act(Deed::Year(1990));
    hand.act(Deed::Month(1990 * 12 + 5));
    hand.act(Deed::Day(day("1990-06-15")));
    assert_eq!(hand.now, "1990-06-15");
    hand.act(Deed::Day(day("2026-12-05")));
    assert_eq!(hand.now, "1990-06-15");
}

#[test]
fn every_shape_makes_a_sound_page() {
    for view in [
        (|| datepick!("Day", today: "2026-12-04")) as fn() -> Node,
        || datepick!("Day", value: "2026-12-04", quick, weeks, weekends, years, sunday, fixed, icon: icons::clock(), name: "day", hint: "Help"),
        || datepick!("Typed", typed, today: "2026-12-04", value: "2026-12-11", prefix: "On", suffix: "UTC", float, relative),
        || datepick!("Mask", mask, today: "2026-12-04", value: "2026-12-11", error: "No", required, name: "d", submit: "us"),
        || datepick!(parts, time, ampm, today: "2026-12-04", value: "2026-12-11T14:30", zone: "GMT+1"),
        || datepick!("Parts", parts, today: "2026-12-04", disabled, lang: "ja"),
        || datepick!("Book", slots, hours: "09:00-12:00", taken: ["10:00"], today: "2026-12-04", confirm, natural),
        || datepick!("Many", many, value: "2026-12-04,2026-12-08", today: "2026-12-04"),
        || datepick!("Many", many, inline, readonly, value: "2026-12-04,2026-12-08", today: "2026-12-04", months: 2),
        || datepick!("Born", birthday, today: "2026-12-04"),
        || datepick!("Born", birthday, value: "1990-06-15", today: "2026-12-04", stepper),
        || datepick!("Week", pick: "week", today: "2026-12-04", value: "2026-W49"),
        || datepick!("Month", pick: "month", today: "2026-12-04"),
        || datepick!("Quarter", pick: "quarter", today: "2026-12-04", value: "2026-Q4"),
        || datepick!("Year", pick: "year", today: "2026-12-04", inline),
        || datepick!("Due", trigger: "icon", today: "2026-12-04"),
        || datepick!("Due", trigger: "button", countdown, value: "2026-12-06", today: "2026-12-04"),
        || datepick!("Due", trigger: "text", place: "end", animate: "flip", today: "2026-12-04"),
        || datepick!("Days", lang: "ar", today: "2026-12-04", marks: ["2026-12-11 red Trip"], notes: ["2026-12-12=$90"], legend, holidays: "us", glow, neon, aurora, clay, raised, crystal),
    ] {
        page(view);
    }
    assert!(page(|| datepick!("Pay", name: "pay", value: "2026-12-04", submit: "unix")).contains("value=\"1796342400\""));
    assert!(page(|| datepick!("Pay", name: "pay", value: "2026-12-04", submit: "us")).contains("value=\"12/04/2026\""));
    let told = page(|| datepick!("Pay", error: None::<String>, lock: Some("Paid"), value: "2026-12-04"));
    assert!(told.contains("Paid") && told.contains("disabled"));
}
