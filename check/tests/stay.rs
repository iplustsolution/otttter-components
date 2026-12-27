#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::picker::Date;
use otttter_components::kit::stay::phrase::{amounts, money, moved, phrase, wide, year_back};
use otttter_components::kit::stay::{Deed, Kit, Names, Pair};
use otttter_components::kit::tag::judge;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::when::tongue;
use otttter_components::kit::Stay;
use otttter_components::{daterange, icons, Num, Strs};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn day(text: &str) -> Date {
    Date::parse(text).unwrap()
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

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Pair,
    waits: Vec<(u32, Act)>,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Stay<()>)) -> Hand {
        let mut p = Stay::<()> { today: Some("2026-12-04".into()), ..Default::default() };
        words.iter().for_each(|word| p.look.set_in(word, Stay::<()>::WORDS));
        set(&mut p);
        let now = p.first();
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now, waits: Vec::new() }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Pair> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Stay(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        self.waits.append(&mut deeds.later);
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Pair> {
        self.with(deed, Press::default())
    }

    fn click(&mut self, date: &str) -> String {
        self.act(Deed::Grab(day(date)));
        self.act(Deed::Up);
        self.act(Deed::Day(day(date)));
        self.value()
    }

    fn drag(&mut self, dates: &[&str]) -> String {
        let held = || Press { buttons: 1, ..Press::default() };
        self.with(Deed::Grab(day(dates[0])), held());
        for date in dates {
            self.with(Deed::Over(day(date)), held());
        }
        self.act(Deed::Up);
        self.act(Deed::Day(day(dates[dates.len() - 1])));
        self.act(Deed::Unskip);
        self.value()
    }

    fn typed(&mut self, late: bool, text: &str) -> String {
        self.with(Deed::Type(late), Press { value: text.into(), ..Press::default() });
        self.with(Deed::TypeKey(late), Press { key: "Enter".into(), ..Press::default() });
        self.value()
    }

    fn key(&mut self, date: &str, key: &str) -> Option<String> {
        self.with(Deed::DayKey(day(date)), Press { key: key.into(), ..Press::default() }).focus
    }

    fn value(&self) -> String {
        format!("{},{}", self.now.0, self.now.1)
    }

    fn why(&self) -> String {
        self.mind.stay.why.clone().or(self.mind.stay.slip.clone()).unwrap_or_default()
    }
}

#[test]
fn whole_phrases_become_ranges() {
    let (today, en) = (Some(day("2026-12-04")), tongue(None));
    let spans = [
        ("next week", "2026-12-07", "2026-12-13"), ("this week", "2026-11-30", "2026-12-06"), ("last week", "2026-11-23", "2026-11-29"),
        ("Last 7 days", "2026-11-28", "2026-12-04"), ("last 30 days", "2026-11-05", "2026-12-04"), ("past 2 weeks", "2026-11-21", "2026-12-04"), ("last 3 months", "2026-09-05", "2026-12-04"),
        ("last 12 months", "2025-12-05", "2026-12-04"), ("next 5 days", "2026-12-04", "2026-12-08"), ("3 nights", "2026-12-04", "2026-12-07"), ("two weeks", "2026-12-04", "2026-12-17"),
        ("this month", "2026-12-01", "2026-12-31"), ("next month", "2027-01-01", "2027-01-31"), ("last month", "2026-11-01", "2026-11-30"), ("next quarter", "2027-01-01", "2027-03-31"),
        ("quarter to date", "2026-10-01", "2026-12-04"), ("ytd", "2026-01-01", "2026-12-04"), ("q1 2028", "2028-01-01", "2028-03-31"), ("last year", "2025-01-01", "2025-12-31"),
        ("next weekend", "2026-12-12", "2026-12-13"), ("weekend", "2026-12-05", "2026-12-06"),
        ("dec 4 - dec 9", "2026-12-04", "2026-12-09"), ("dec 4 - 9", "2026-12-04", "2026-12-09"), ("4 - 9 jan", "2026-01-04", "2026-01-09"), ("28 dec to 3 jan", "2026-12-28", "2027-01-03"),
        ("28 dec 2026 – 3 jan 2027", "2026-12-28", "2027-01-03"), ("tomorrow until next fri", "2026-12-05", "2026-12-11"), ("2026-12-09,2026-12-04", "2026-12-04", "2026-12-09"), ("0,+6", "2026-12-04", "2026-12-10"),
        ("28 - 3 jan", "2025-12-28", "2026-01-03"),
    ];
    for (text, from, to) in spans {
        assert_eq!(phrase(text, today, en, 0), Some((day(from), day(to))), "{text}");
    }
    for text in ["", "4 dec", "Dec 4, 2026", "fri, 4 dec 2026", "last friday", "in 2 weeks", "hello to you", "last 0 days", "last 99999 days", "4 dec - soon", "next", "é - ü"] {
        assert_eq!(phrase(text, today, en, 0), None, "{text}");
    }
    assert_eq!(phrase("this week", today, en, 6), Some((day("2026-11-29"), day("2026-12-05"))));
    assert_eq!(phrase("last week", None, en, 0), None);
    assert_eq!(wide("+1", today, en, 0), Some((day("2026-12-05"), day("2026-12-05"))));
}

#[test]
fn a_range_moves_by_its_own_length() {
    let span = |from: &str, to: &str| (day(from), day(to));
    assert_eq!(moved(span("2026-12-04", "2026-12-10"), 1, false), span("2026-12-11", "2026-12-17"));
    assert_eq!(moved(span("2026-12-04", "2026-12-09"), -1, true), span("2026-11-29", "2026-12-04"));
    assert_eq!(moved(span("2026-03-01", "2026-03-31"), -1, false), span("2026-02-01", "2026-02-28"));
    assert_eq!(moved(span("2026-10-01", "2026-12-31"), 1, false), span("2027-01-01", "2027-03-31"));
    assert_eq!(moved(span("2026-12-04", "2026-12-04"), 1, true), span("2026-12-05", "2026-12-05"));
    assert_eq!(year_back(span("2028-02-01", "2028-02-29")), span("2027-02-01", "2027-02-28"));
    assert_eq!(year_back(span("2028-02-29", "2028-03-04")), span("2027-02-28", "2027-03-04"));
    let list = amounts(Some(&Strs::from(["*=90", "fri=$140.50", "2026-12-25=1200", "nonsense"])), Some(day("2026-12-04")));
    let of = |date: &str| list.iter().rev().find(|price| price.hits(day(date))).map(|price| price.amount);
    assert_eq!((of("2026-12-04"), of("2026-12-07"), of("2026-12-25")), (Some(140.5), Some(90.0), Some(1200.0)));
    assert_eq!((money(1234567.0, "$"), money(140.5, "€"), money(90.0, " kr")), ("$1,234,567".into(), "€140.50".into(), "90 kr".into()));
}

#[test]
fn clicks_pick_a_first_and_a_last_day() {
    let mut hand = Hand::new(&[], |p| p.change = Some(teller(hear)));
    assert_eq!(hand.click("2026-12-10"), "2026-12-10,");
    assert!(heard().is_empty());
    assert_eq!(hand.click("2026-12-14"), "2026-12-10,2026-12-14");
    assert_eq!(heard(), ["2026-12-10,2026-12-14"]);
    assert_eq!(hand.click("2026-12-20"), "2026-12-20,");
    assert_eq!(hand.click("2026-12-16"), "2026-12-16,");
    assert_eq!(hand.click("2026-12-16"), "2026-12-16,2026-12-16");
    hand.act(Deed::Open(true));
    assert_eq!(hand.click("2026-12-31"), "2026-12-16,2026-12-31");
    hand.with(Deed::Day(day("2026-12-10")), Press { shift: true, ..Press::default() });
    assert_eq!(hand.value(), "2026-12-10,2026-12-31");
    heard();
    hand.act(Deed::Clear);
    assert_eq!((hand.value(), heard()), (",".into(), vec![String::new()]));
    let mut late = Hand::new(&[], |p| p.end = Some("2026-12-09".into()));
    assert_eq!(late.click("2026-12-05"), "2026-12-05,2026-12-09");
}

#[test]
fn a_drag_picks_a_range_and_moves_its_ends() {
    let mut hand = Hand::new(&["shift"], |_| {});
    assert_eq!(hand.drag(&["2026-12-28", "2026-12-30", "2027-01-03"]), "2026-12-28,2027-01-03");
    assert_eq!(hand.drag(&["2026-12-20", "2026-12-15"]), "2026-12-15,2026-12-20");
    assert_eq!(hand.drag(&["2026-12-20", "2026-12-24"]), "2026-12-15,2026-12-24");
    assert_eq!(hand.drag(&["2026-12-15", "2026-12-12"]), "2026-12-12,2026-12-24");
    assert_eq!(hand.drag(&["2026-12-12", "2026-12-28"]), "2026-12-24,2026-12-28");
    assert_eq!(hand.drag(&["2026-12-26", "2026-12-27"]), "2026-12-25,2026-12-29");
    assert_eq!(hand.drag(&["2026-12-02", "2026-12-04", "2026-12-02"]), "2026-12-02,2026-12-02");
    let mut outside = Hand::new(&[], |_| {});
    let held = || Press { buttons: 1, ..Press::default() };
    outside.with(Deed::Grab(day("2026-12-08")), held());
    outside.with(Deed::Over(day("2026-12-11")), held());
    outside.with(Deed::Over(day("2026-12-20")), Press::default());
    assert_eq!(outside.value(), "2026-12-08,2026-12-11");
    let mut flip = Hand::new(&[], |_| {});
    flip.with(Deed::Grab(day("2026-12-30")), held());
    flip.with(Deed::Over(day("2026-12-31")), held());
    flip.with(Deed::Edge(1), held());
    flip.act(Deed::Turn(1));
    assert_eq!(flip.kit.view(&flip.mind.stay, &flip.now).0, 2027 * 12);
    flip.with(Deed::Over(day("2027-02-02")), held());
    flip.act(Deed::Turn(1));
    assert_eq!(flip.kit.view(&flip.mind.stay, &flip.now).0, 2027 * 12);
    flip.act(Deed::Up);
    assert_eq!(flip.value(), "2026-12-30,2027-02-02");
}

#[test]
fn a_hotel_keeps_its_rules() {
    let mut hand = Hand::new(&[], |p| {
        p.count = Some("nights".into());
        p.across = Some(false);
        p.min = Some("0".into());
        p.shortest = Some(Num(2.0));
        p.longest = Some(Num(7.0));
        p.off = Some(Strs::from(["2026-12-15", "2026-12-16"]));
        p.least = Some(Strs::from(["fri=3"]));
        p.labels = Some(Names::from(("Check-in", "Check-out")));
        p.starts = Some(Strs::from(["fri", "sat", "sun", "mon"]));
    });
    assert_eq!(hand.click("2026-12-03"), ",");
    assert_eq!(hand.why(), "The earliest day is Fri, 4 Dec 2026");
    hand.click("2026-12-08");
    assert_eq!((hand.value(), hand.why()), (",".into(), "Check-in: not on this day".into()));
    hand.click("2026-12-12");
    assert_eq!(hand.click("2026-12-13"), "2026-12-12,");
    assert_eq!(hand.why(), "At least 2 nights");
    hand.click("2026-12-17");
    assert_eq!((hand.value(), hand.why()), ("2026-12-12,".into(), "That runs over days that are not free".into()));
    assert_eq!(hand.click("2026-12-15"), "2026-12-12,2026-12-15");
    assert_eq!(hand.why(), "");
    hand.click("2026-12-18");
    hand.click("2026-12-20");
    assert_eq!(hand.why(), "At least 3 nights");
    hand.click("2026-12-26");
    assert_eq!(hand.why(), "At most 7 nights");
    assert_eq!(hand.click("2026-12-25"), "2026-12-18,2026-12-25");
    assert_eq!(hand.drag(&["2026-12-18", "2026-12-24", "2026-12-20", "2026-12-24"]), "2026-12-20,2026-12-25");
    let mut one = Hand::new(&[], |p| p.count = Some("nights".into()));
    one.click("2026-12-10");
    one.click("2026-12-10");
    assert_eq!(one.why(), "Stay at least 1 night");
    let mut free = Hand::new(&["one_day"], |p| p.count = Some("nights".into()));
    free.click("2026-12-10");
    assert_eq!(free.click("2026-12-10"), "2026-12-10,2026-12-10");
    let mut asked = Hand::new(&[], |p| p.check = Some(judge(|range: String| if range.starts_with("2026-12-10") { "Fully booked" } else { "" })));
    asked.click("2026-12-10");
    asked.click("2026-12-12");
    assert_eq!((asked.value(), asked.why()), ("2026-12-10,".into(), "Fully booked".into()));
}

#[test]
fn one_click_can_pick_a_whole_unit() {
    let mut week = Hand::new(&[], |p| p.snap = Some("week".into()));
    assert_eq!(week.click("2026-12-31"), "2026-12-28,2027-01-03");
    assert_eq!(week.drag(&["2026-12-16", "2026-12-08"]), "2026-12-07,2026-12-20");
    week.with(Deed::Day(day("2026-12-23")), Press { shift: true, ..Press::default() });
    assert_eq!(week.value(), "2026-12-07,2026-12-27");
    let mut month = Hand::new(&[], |p| p.snap = Some("month".into()));
    assert_eq!(month.click("2028-02-10"), "2028-02-01,2028-02-29");
    let mut fixed = Hand::new(&[], |p| p.length = Some(Num(7.0)));
    assert_eq!(fixed.click("2026-12-28"), "2026-12-28,2027-01-03");
    assert_eq!(fixed.typed(false, "4 dec - 6 dec"), "2026-12-28,2027-01-03");
    assert_eq!(fixed.why(), "Pick exactly 7 days");
    let mut work = Hand::new(&[], |p| {
        p.length = Some(Num(5.0));
        p.count = Some("workdays".into());
        p.off = Some(Strs::from(["12-25"]));
    });
    assert_eq!(work.click("2026-12-23"), "2026-12-23,2026-12-30");
}

#[test]
fn the_keyboard_walks_over_months_and_picks() {
    let mut hand = Hand::new(&[], |p| p.max = Some("2027-01-20".into()));
    assert_eq!(hand.key("2026-12-31", "ArrowRight").as_deref(), Some("daterange-o1-2027-01-01"));
    assert_eq!(hand.kit.view(&hand.mind.stay, &hand.now), (2026 * 12 + 11, 1));
    assert_eq!(hand.key("2027-01-15", "ArrowDown").as_deref(), Some("daterange-o1-2027-01-20"));
    assert_eq!(hand.key("2026-12-01", "ArrowLeft").as_deref(), Some("daterange-o1-2026-11-30"));
    assert_eq!(hand.kit.view(&hand.mind.stay, &hand.now), (2026 * 12 + 10, 0));
    assert_eq!(hand.key("2028-02-29", "a"), None);
    hand.click("2026-12-10");
    hand.key("2026-12-10", "ArrowDown");
    assert_eq!(hand.mind.stay.hover, Some(day("2026-12-17")));
    hand.key("2026-12-17", "Backspace");
    assert_eq!(hand.value(), ",");
}

#[test]
fn typing_fills_either_half_or_both() {
    let mut hand = Hand::new(&["typed"], |p| p.min = Some("0".into()));
    assert_eq!(hand.typed(false, "10 dec"), "2026-12-10,");
    assert_eq!(hand.typed(true, "14"), "2026-12-10,2026-12-14");
    assert_eq!(hand.typed(true, "6 dec"), "2026-12-06,2026-12-10");
    assert_eq!(hand.typed(false, "next week"), "2026-12-07,2026-12-13");
    assert_eq!(hand.typed(false, "1 jan 2020"), "2026-12-07,2026-12-13");
    assert!(hand.why().starts_with("The earliest day"));
    hand.typed(false, "blah");
    assert_eq!(hand.why(), "\"blah\" is not a date. Try 4 Dec 2026");
    assert_eq!(hand.typed(false, "20 dec"), "2026-12-20,");
    assert_eq!(hand.typed(false, ""), ",");
    let mut keys = Hand::new(&["typed"], |p| (p.start, p.end) = (Some("2026-12-30".into()), Some("2026-12-31".into())));
    keys.with(Deed::TypeKey(true), Press { key: "ArrowUp".into(), ..Press::default() });
    assert_eq!(keys.value(), "2026-12-30,2027-01-01");
}

#[test]
fn a_draft_waits_for_apply() {
    let mut hand = Hand::new(&["confirm"], |p| {
        p.presets = Some(vec![("Next week", "next week"), ("Odd", "nothing")].into());
        p.picked = Some(teller(hear));
    });
    hand.act(Deed::Open(false));
    hand.act(Deed::Toggle);
    hand.click("2026-12-10");
    hand.click("2026-12-12");
    assert_eq!(hand.value(), ",");
    hand.act(Deed::Cancel);
    assert_eq!(hand.mind.stay.draft, None);
    assert_eq!(hand.kit.presets().len(), 1);
    hand.act(Deed::Preset(0));
    hand.act(Deed::Apply);
    assert_eq!((hand.value(), heard().pop()), ("2026-12-07,2026-12-13".into(), Some("Next week".into())));
    hand.click("2026-12-20");
    hand.act(Deed::Toggle);
    assert_eq!((hand.mind.stay.draft.clone(), hand.mind.stay.open), (None, false));
}

#[test]
fn times_compare_flex_and_custom_ranges() {
    let mut hand = Hand::new(&["time", "rolling"], |p| {
        p.times = Some(Names::from(["15:00", "11:00"]));
        p.compare = Some("period".into());
        p.compared = Some(teller(hear));
        p.flexed = Some(teller(hear));
    });
    hand.click("2026-12-10");
    assert_eq!(hand.click("2026-12-12"), "2026-12-10T15:00,2026-12-12T11:00");
    assert_eq!(heard(), ["2026-12-07,2026-12-09"]);
    hand.act(Deed::ClockStep(true, 1));
    assert_eq!(hand.now.1, "2026-12-12T11:30");
    hand.with(Deed::Clock(false), Press { value: "9pm".into(), ..Press::default() });
    hand.act(Deed::ClockOut(false));
    assert_eq!(hand.now.0, "2026-12-10T21:00");
    hand.with(Deed::Clock(false), Press { value: "soon".into(), ..Press::default() });
    hand.act(Deed::ClockOut(false));
    assert_eq!(hand.why(), "Type a time, like 9:30 or 3pm");
    heard();
    hand.act(Deed::Compare(2));
    hand.act(Deed::Flex(2));
    assert_eq!(heard(), ["2025-12-10,2025-12-12", "3"]);
    hand.with(Deed::Roll, Press { value: "6".into(), ..Press::default() });
    hand.act(Deed::RollUnit(1));
    hand.act(Deed::RollGo);
    assert_eq!(hand.value(), "2026-10-24T21:00,2026-12-04T11:30");
    hand.act(Deed::Shift(-1));
    assert_eq!(hand.now.0, "2026-09-12T21:00");
}

#[test]
fn the_view_follows_a_range_from_outside() {
    let mut hand = Hand::new(&[], |_| {});
    hand.act(Deed::Step(1));
    assert_eq!(hand.kit.view(&hand.mind.stay, &hand.now).0, 2027 * 12);
    hand.now = ("2024-02-29".into(), "2024-02-01".into());
    assert_eq!(hand.kit.view(&hand.mind.stay, &hand.now).0, 2024 * 12 + 1);
    assert_eq!(hand.kit.ends(&hand.now), (Some(day("2024-02-01")), Some(day("2024-02-29"))));
    let past = Hand::new(&[], |p| p.max = Some("0".into()));
    assert_eq!(past.kit.view(&past.mind.stay, &past.now), (2026 * 12 + 10, 1));
    let mut still = Hand::new(&["readonly"], |p| p.start = Some("2026-12-10".into()));
    still.click("2026-12-12");
    still.key("2026-12-12", "Delete");
    assert_eq!(still.value(), "2026-12-10,");
    assert_eq!(hand.kit.load(&mut Mind::default(), "2026-12-04\nx"), ("2026-12-04".to_string(), String::new()));
}

#[test]
fn every_shape_is_sound() {
    let old = page(|| daterange!("Stay", start: "2026-12-14", end: "2026-12-10", today: "2026-12-04", name: "stay", hint: "Any day", quick, weeks, sunday, weekends, fixed));
    for text in ["name=\"stay_start\" value=\"2026-12-10\"", "name=\"stay_end\" value=\"2026-12-14\"", "10 Dec 2026", "Last 30 days", "5 days"] {
        assert!(old.contains(text), "{text}");
    }
    let hotel = page(|| daterange!("Hotel", labels: ("Check-in", "Check-out"), count: "nights", start: "2026-12-10", end: "2026-12-14", today: "2026-12-04", prices: ["*=120", "fri=180"], cheapest, clear, across: false, months: 3, required, names: ("in", "out")));
    for text in ["$540 total, $135 a night", "4 nights", "name=\"in\"", "Cheapest 4 nights"] {
        assert!(hotel.contains(text), "{text}");
    }
    let tools = page(|| daterange!("Report", analytics, rolling, compare, flex, time, confirm, stepper, today: "2026-12-04", name: "r", join: "/", start: "2026-12-01", end: "2026-12-04", lang: "de"));
    assert!(tools.contains("value=\"2026-12-01/2026-12-04\"") && tools.contains("Dezember 2026"));
    page(|| div![
        daterange!("Typed", typed, split, error: "Pick your dates", today: "2026-12-04", marks: ["2026-12-19 rose Party"], glow),
        daterange!("Chip", trigger: "chip", icon: icons::plane(), neon, today: "2026-12-04"), daterange!("Icon", trigger: "icon", today: "2026-12-04"), daterange!(trigger: "text", today: "2026-12-04"),
        daterange!("Card", inline, today: "2026-12-04", length: 7, clay), daterange!("Long", inline, scroll, months: 6, today: "2026-12-04"), daterange!("Off", disabled, lock: "Not now", placeholder: "Later"),
        daterange!("Arabic", lang: "ar", today: "2026-12-04", animate: "flip", underline, loading, optional),
    ]);
}
