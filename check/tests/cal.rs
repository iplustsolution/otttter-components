#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::cal::plan::{lanes, pack, spots, DAY};
use otttter_components::kit::cal::{heard, saved, Card, Deed, Kit, When};
use otttter_components::kit::entry::teller;
use otttter_components::kit::picker::Date;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Cal;
use otttter_components::{calendar, calevent, icons, CalEvent};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn told() -> Vec<String> {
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
    Date::parse(text).unwrap_or_else(|| panic!("{text}"))
}

fn held(buttons: i32, page: (f64, f64), offset: (f64, f64)) -> Press {
    Press { buttons, page, offset, ..Press::default() }
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Cal<()>)) -> Hand {
        let mut p = Cal::<()> { today: Some("2026-12-04".into()), ..Cal::default() };
        words.iter().for_each(|word| p.look.set_in(word, Cal::<()>::WORDS));
        set(&mut p);
        let now = p.value.clone().unwrap_or_default();
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Cal(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<String> {
        self.with(deed, Press::default())
    }

    fn pick(&mut self, text: &str) -> &str {
        self.act(Deed::Pick(day(text)));
        &self.now
    }

    fn sweep(&mut self, from: &str, to: &str) -> &str {
        self.act(Deed::Press(day(from)));
        self.with(Deed::Over(day(to)), held(1, (90.0, 0.0), (0.0, 0.0)));
        self.act(Deed::Release);
        &self.now
    }

    fn key(&mut self, from: &str, key: &str, shift: bool) -> String {
        let deeds = self.with(Deed::Key(day(from)), Press { key: key.into(), shift, ..Press::default() });
        deeds.focus.unwrap_or_default().rsplit("calendar-").next().unwrap_or_default().to_string()
    }

    fn list(&self) -> String {
        self.kit.list(&self.mind.cal).iter().map(|event| format!("{} {}", event.title, event.when)).collect::<Vec<_>>().join(" | ")
    }

    fn drag(&mut self, id: &str, from: (&str, i64), to: (&str, Option<f64>), stretch: bool) {
        self.with(Deed::Grab(id.into(), (day(from.0), from.1), stretch), held(1, (0.0, 0.0), (0.0, 0.0)));
        let press = held(1, (40.0, 40.0), (0.0, to.1.unwrap_or_default()));
        self.with(if to.1.is_some() { Deed::Slide(day(to.0)) } else { Deed::Over(day(to.0)) }, press);
        self.act(Deed::Release);
    }

    fn write(&mut self, at: usize, text: &str) {
        self.with(Deed::Field(at), Press { value: text.into(), ..Press::default() });
    }
}

fn planned(words: &[&'static str], set: impl FnOnce(&mut Cal<()>)) -> Hand {
    Hand::new(words, |p| {
        p.events = Some(
            vec![
                calevent("Call", "2026-12-08 10:00..11:00").id("call"),
                calevent("Fair", "2026-12-10..2026-12-12").id("fair"),
                calevent("Fixed", "2026-12-09 09:00..10:00").id("fixed").locked(),
            ]
            .into(),
        );
        set(p);
    })
}

#[test]
fn one_day_is_picked_and_said() {
    let mut hand = Hand::new(&[], |p| p.change = Some(teller(hear)));
    assert_eq!(hand.pick("2026-12-10"), "2026-12-10");
    assert!(hand.mind.said.contains("10 Dec 2026"));
    hand.pick("2026-12-10");
    assert_eq!(told(), ["2026-12-10"]);
    hand.act(Deed::Clear);
    assert_eq!((hand.now.as_str(), hand.mind.said.as_str()), ("", "Cleared"));
}

#[test]
fn edges_and_blocked_days_say_why() {
    let mut hand = Hand::new(&[], |p| {
        p.min = Some("0".into());
        p.max = Some("+2m".into());
        p.off = Some(["2026-12-25", "sun"].into());
        p.why = Some(["2026-12-25=Closed for Christmas"].into());
    });
    assert_eq!(hand.pick("2026-12-03"), "");
    assert_eq!(hand.pick("2026-12-04"), "2026-12-04");
    assert_eq!(hand.pick("2027-02-04"), "2027-02-04");
    assert_eq!(hand.pick("2027-02-05"), "2027-02-04");
    hand.pick("2026-12-25");
    assert_eq!((hand.mind.said.as_str(), hand.mind.cal.shaken), ("Closed for Christmas", Some(day("2026-12-25"))));
    assert_eq!(hand.pick("2026-12-06"), "2027-02-04");
}

#[test]
fn the_keyboard_walks_over_months_and_leap_days() {
    let mut hand = Hand::new(&[], |_| {});
    assert!(hand.key("2026-12-31", "ArrowRight", false).ends_with("2027-01-01"));
    assert!(hand.key("2028-02-28", "ArrowRight", false).ends_with("2028-02-29"));
    assert!(hand.key("2028-02-29", "PageDown", true).ends_with("2029-02-28"));
    assert!(hand.key("2026-12-31", "PageUp", false).ends_with("2026-11-30"));
    assert!(hand.key("2026-12-09", "Home", false).ends_with("2026-12-07"));
    let mut arabic = Hand::new(&[], |p| p.lang = Some("ar".into()));
    assert!(arabic.key("2026-12-09", "ArrowRight", false).ends_with("2026-12-08"));
}

#[test]
fn many_days_keep_order_and_a_limit() {
    let mut hand = Hand::new(&["many"], |p| p.most = Some(3.into()));
    hand.pick("2026-12-09");
    hand.pick("2026-12-07");
    assert_eq!(hand.pick("2026-12-08"), "2026-12-07,2026-12-08,2026-12-09");
    hand.pick("2026-12-20");
    assert_eq!(hand.mind.said, "Pick up to 3 days");
    assert_eq!(hand.pick("2026-12-08"), "2026-12-07,2026-12-09");
    assert_eq!(hand.sweep("2026-12-07", "2026-12-09"), "");
}

#[test]
fn a_drag_does_not_count_as_a_click() {
    let mut hand = Hand::new(&["many"], |p| p.off = Some(["weekends"].into()));
    assert_eq!(hand.sweep("2026-12-11", "2026-12-14"), "2026-12-11,2026-12-14");
    hand.act(Deed::Pick(day("2026-12-14")));
    assert_eq!(hand.now, "2026-12-11,2026-12-14");
    assert_eq!(hand.pick("2026-12-14"), "2026-12-11");
}

#[test]
fn a_range_checks_its_length_and_its_days() {
    let mut hand = Hand::new(&["range"], |p| {
        p.least = Some(2.into());
        p.most = Some(5.into());
        p.off = Some(["2026-12-20"].into());
    });
    hand.pick("2026-12-10");
    assert_eq!(hand.now, "");
    hand.pick("2026-12-10");
    assert_eq!(hand.mind.said, "Pick at least 2 days");
    assert_eq!(hand.pick("2026-12-08"), "2026-12-08..2026-12-10");
    hand.pick("2026-12-01");
    hand.pick("2026-12-09");
    assert_eq!((hand.mind.said.as_str(), hand.mind.cal.from), ("Pick at most 5 days", Some(day("2026-12-09"))));
    hand.key("2026-12-09", "Escape", false);
    hand.pick("2026-12-18");
    hand.pick("2026-12-21");
    assert!(hand.mind.said.contains("20 Dec 2026"));
    hand.key("2026-12-21", "Escape", false);
    hand.pick("2026-12-01");
    assert_eq!(hand.sweep("2026-12-29", "2027-01-01"), "2026-12-29..2027-01-01");
    let mut open = Hand::new(&["range", "across"], |p| p.off = Some(["2026-12-20"].into()));
    open.pick("2026-12-18");
    assert_eq!(open.pick("2026-12-21"), "2026-12-18..2026-12-21");
}

#[test]
fn weeks_months_quarters_and_years() {
    let mut week = Hand::new(&["week"], |_| {});
    assert_eq!(week.pick("2026-12-31"), "2026-12-28..2027-01-03");
    let mut sunday = Hand::new(&["week", "sunday"], |_| {});
    assert_eq!(sunday.pick("2026-12-31"), "2026-12-27..2027-01-02");
    let unit = |name: &str| Hand::new(&[], |p| p.pick = Some(name.into()));
    assert_eq!(unit("month").pick("2027-02-01"), "2027-02");
    assert_eq!(unit("quarter").pick("2026-10-01"), "2026-Q4");
    assert_eq!(unit("year").pick("2024-01-01"), "2024");
    let mut quarters = Hand::new(&["range"], |p| {
        p.pick = Some("quarter".into());
        p.value = Some("2026-Q3..2026-Q2".into());
    });
    assert_eq!(quarters.kit.summary(&quarters.kit.picked(&quarters.now)), "Q2 2026 – Q3 2026 · 2 quarters");
    let deeds = quarters.act(Deed::Year(2027));
    assert!(deeds.focus.is_some_and(|id| id.ends_with(&format!("-m{}", 2027 * 4 + 1))));
}

#[test]
fn boards_presets_and_today() {
    let mut hand = Hand::new(&["range"], |p| p.presets = Some([("Soon", "+1..+3"), ("Past", "2026-11-28..2026-12-02")].into()));
    hand.act(Deed::Preset(1));
    assert_eq!(hand.now, "2026-11-28..2026-12-02");
    assert_eq!(hand.kit.month(&hand.mind.cal, &hand.kit.picked(&hand.now)), day("2026-11-01").month_index());
    hand.act(Deed::Preset(0));
    assert_eq!(hand.now, "2026-12-05..2026-12-07");
    let mut one = Hand::new(&[], |p| p.value = Some("2024-02-29".into()));
    one.act(Deed::Up);
    one.act(Deed::Up);
    one.act(Deed::Year(2030));
    one.act(Deed::Month(day("2030-05-01").month_index()));
    assert_eq!((one.mind.cal.level, one.kit.month(&one.mind.cal, &[day("2024-02-29")])), (0, day("2030-05-01").month_index()));
    one.act(Deed::Today);
    assert_eq!(one.now, "2026-12-04");
}

#[test]
fn bad_values_are_ignored() {
    let hand = Hand::new(&[], |_| {});
    for text in ["", "nonsense", "2026-13-40", ",,", ".."] {
        assert!(hand.kit.picked(text).is_empty(), "{text}");
    }
    let many = Hand::new(&["many"], |_| {});
    assert_eq!(many.kit.picked("2026-12-04, x, 2026-12-02,2026-12-04"), [day("2026-12-02"), day("2026-12-04")]);
}

#[test]
fn heat_has_five_levels() {
    let hand = Hand::new(&[], |p| p.heat = Some(["2026-12-01=100", "2026-12-02=1", "2026-12-03=50", "2026-12-05=0"].into()));
    let level = |text: &str| hand.kit.level_of(day(text));
    assert_eq!([level("2026-12-01"), level("2026-12-02"), level("2026-12-03"), level("2026-12-05"), level("2026-12-06")], [Some(5), Some(1), Some(3), None, None]);
}

#[test]
fn times_are_read_and_written() {
    let today = Some(day("2026-12-04"));
    for (text, out) in [
        ("2026-12-04", "2026-12-04"),
        ("2026-12-24..2026-12-26", "2026-12-24..2026-12-26"),
        ("2026-12-26..2026-12-24", "2026-12-24..2026-12-26"),
        ("2026-12-04 10:00", "2026-12-04 10:00..11:00"),
        ("2026-12-04T10:00..11:30", "2026-12-04 10:00..11:30"),
        ("2026-12-04 22:00..01:00", "2026-12-04 22:00..2026-12-05 01:00"),
        ("2026-12-31 22:00..2027-01-01 02:00", "2026-12-31 22:00..2027-01-01 02:00"),
        ("+1 9:00..9:30", "2026-12-05 09:00..09:30"),
    ] {
        assert_eq!(When::parse(text, today).map(When::write).as_deref(), Some(out), "{text}");
    }
    assert_eq!(When::parse("soon", today), None);
}

#[test]
fn repeats_know_the_calendar() {
    let count = |every: &str, when: &str, from: &str, to: &str| spots(&[calevent("a", when).every(every)], None, day(from), day(to)).len();
    assert_eq!(count("day", "2026-12-01", "2026-12-01", "2026-12-31"), 31);
    assert_eq!(count("weekday", "2026-12-01", "2026-12-01", "2026-12-31"), 23);
    assert_eq!(count("week", "2020-01-01", "2026-12-01", "2026-12-31"), 5);
    assert_eq!(count("2 weeks", "2026-12-01", "2026-12-01", "2026-12-31"), 3);
    assert_eq!(count("month", "2026-01-31", "2026-01-01", "2026-12-31"), 7);
    assert_eq!(count("year", "2024-02-29", "2024-01-01", "2032-12-31"), 3);
    let until = [calevent("a", "2026-12-01").every("day").until("2026-12-05")];
    assert_eq!(spots(&until, None, day("2026-12-01"), day("2026-12-31")).len(), 5);
}

#[test]
fn bars_never_share_a_lane() {
    let events = [
        calevent("a", "2026-12-05..2026-12-09"),
        calevent("b", "2026-12-09..2026-12-10"),
        calevent("c", "2026-12-11..2026-12-20"),
        calevent("d", "2026-12-08 09:00..10:00"),
    ];
    let week: Vec<Date> = (0..7).map(|step| day("2026-12-07").add_days(step)).collect();
    let found = lanes(&spots(&events, None, week[0], week[6]), &week);
    assert_eq!(found.len(), 4);
    for one in &found {
        for other in found.iter().filter(|other| *other != one && other.lane == one.lane) {
            assert!(one.col + one.span <= other.col || other.col + other.span <= one.col);
        }
    }
    assert!(found[0].before && !found[0].after && found[0].col == 0 && found[0].span == 3);
    assert!(found.iter().any(|lane| lane.after && lane.col == 4 && lane.span == 3));
}

#[test]
fn events_at_the_same_time_get_columns() {
    assert_eq!(pack(&[(0, 60), (30, 90), (60, 120), (200, 260)]), [(0, 1, 2), (1, 1, 2), (0, 1, 2), (0, 1, 1)]);
    assert_eq!(pack(&[(0, 100), (0, 30), (0, 30), (40, 60)]), [(0, 1, 3), (1, 1, 3), (2, 1, 3), (1, 2, 3)]);
    assert!(pack(&[]).is_empty());
}

#[test]
fn dragging_moves_stretches_and_undoes() {
    let mut hand = planned(&["movable"], |_| {});
    hand.drag("fair", ("2026-12-11", 0), ("2026-12-14", None), false);
    assert!(hand.list().contains("Fair 2026-12-13..2026-12-15"));
    hand.act(Deed::Undo);
    assert!(hand.list().contains("Fair 2026-12-10..2026-12-12") && hand.mind.said == "Undone");
    hand.drag("fair", ("2026-12-12", 0), ("2026-12-08", None), true);
    assert!(hand.list().contains("Fair 2026-12-10 |"));
    hand.drag("fixed", ("2026-12-09", 0), ("2026-12-14", None), false);
    assert!(hand.list().contains("Fixed 2026-12-09 09:00..10:00"));
    hand.mind.cal.view = Some("week");
    hand.drag("call", ("2026-12-08", 600), ("2026-12-09", Some(48.0 * 4.0 + 3.0)), false);
    assert!(hand.list().contains("Call 2026-12-09 12:00..13:00"), "{}", hand.list());
    hand.drag("call", ("2026-12-09", 780), ("2026-12-09", Some(0.0)), true);
    assert!(hand.list().contains("Call 2026-12-09 12:00..12:15"), "{}", hand.list());
}

#[test]
fn a_small_shake_is_still_a_click() {
    let mut hand = planned(&["movable"], |_| {});
    hand.with(Deed::Grab("call".into(), (day("2026-12-08"), 0), false), held(1, (5.0, 5.0), (0.0, 0.0)));
    hand.with(Deed::Shift, held(1, (7.0, 6.0), (0.0, 0.0)));
    hand.act(Deed::Release);
    hand.act(Deed::See("call".into(), 0, "x".into()));
    assert!(matches!(hand.mind.cal.card, Some(Card::See(..))));
    hand.act(Deed::Veil);
    assert!(hand.mind.cal.card.is_some());
    hand.act(Deed::Arm);
    assert_eq!(hand.act(Deed::Veil).focus.as_deref(), Some("x"));
    assert!(hand.mind.cal.card.is_none());
}

#[test]
fn events_move_with_alt_and_the_arrows() {
    let mut hand = planned(&["movable", "remove"], |_| {});
    let from = |hand: &Hand| hand.kit.list(&hand.mind.cal)[0].when(None).map_or(0, |when| when.from);
    let key = |hand: &mut Hand, key: &str, shift: bool| {
        let at = from(hand);
        hand.with(Deed::EventKey("call".into(), at), Press { key: key.into(), alt: true, shift, ..Press::default() })
    };
    key(&mut hand, "ArrowRight", false);
    key(&mut hand, "ArrowDown", false);
    assert!(hand.list().starts_with("Call 2026-12-16 10:00..11:00"));
    hand.mind.cal.view = Some("day");
    key(&mut hand, "ArrowDown", false);
    key(&mut hand, "ArrowDown", true);
    assert!(hand.list().starts_with("Call 2026-12-16 10:15..11:30"));
    let at = from(&hand);
    hand.with(Deed::EventKey("call".into(), at), Press { key: "Delete".into(), ..Press::default() });
    assert!(!hand.list().contains("Call"));
    hand.act(Deed::Undo);
    assert!(hand.list().contains("Call"));
}

#[test]
fn the_form_checks_what_is_typed() {
    let mut hand = planned(&["create"], |p| p.off = Some(["2026-12-25"].into()));
    hand.act(Deed::New(day("2026-12-25"), false));
    assert!(hand.mind.cal.card.is_none() && hand.mind.cal.note.is_some());
    hand.act(Deed::New(day("2026-12-17"), false));
    hand.write(0, "Lunch");
    hand.write(3, "25:99");
    hand.act(Deed::Save);
    assert!(hand.mind.said.starts_with("Type a time"));
    hand.write(3, "11pm");
    hand.write(4, "1am");
    hand.act(Deed::Save);
    assert!(hand.list().ends_with("Lunch 2026-12-17 23:00..2026-12-18 01:00"), "{}", hand.list());
    hand.act(Deed::New(day("2026-12-17"), false));
    hand.write(2, "2026-12-01");
    hand.act(Deed::Save);
    assert_eq!(hand.mind.said, "The last day is before the first");
    hand.write(2, "");
    hand.write(1, "2026-12-25");
    hand.act(Deed::Save);
    assert!(matches!(hand.mind.cal.card, Some(Card::Form(_))));
}

#[test]
fn your_code_owns_the_list_when_it_listens() {
    let mut hand = planned(&[], |p| {
        p.moved = Some(heard(|event: CalEvent| hear(event.when)));
        p.saved = Some(saved(|events: Vec<CalEvent>| hear(events.len())));
    });
    hand.drag("fair", ("2026-12-10", 0), ("2026-12-11", None), false);
    assert_eq!(told(), ["2026-12-11..2026-12-13", "3"]);
    assert!(hand.list().contains("Fair 2026-12-10..2026-12-12"));
}

#[test]
fn turning_tells_the_days_shown() {
    let mut hand = planned(&[], |p| p.turned = Some(teller(hear)));
    hand.act(Deed::Go(1));
    hand.act(Deed::View("week"));
    hand.act(Deed::Go(-1));
    assert_eq!(told(), ["2026-12-28..2027-01-31", "2027-01-04..2027-01-10", "2026-12-28..2027-01-03"]);
}

#[test]
fn a_locked_event_stays_and_says_so() {
    let mut plan = planned(&["movable"], |_| {});
    let before = plan.list();
    plan.drag("fixed", ("2026-12-09", 0), ("2026-12-14", None), false);
    assert_eq!(plan.list(), before);
    let html = page(|| calendar!("Plan", movable, today: "2026-12-04", events: [calevent("Fixed", "2026-12-09 09:00..10:00").locked(), calevent("Loose", "2026-12-10")]));
    assert_eq!(html.matches("class=\"ot-cal-lock").count(), 1);
    assert!(html.contains("Fixed, Wed, 9 Dec 2026, 09:00 – 10:00, Locked"));
    assert!(!page(|| calendar!("Plan", today: "2026-12-04", events: [calevent("Fixed", "2026-12-09").locked()])).contains("class=\"ot-cal-lock"));
}

#[test]
fn locked_calendars_change_nothing() {
    for word in ["disabled", "readonly"] {
        let mut hand = Hand::new(&[word], |p| p.value = Some("2026-12-10".into()));
        assert_eq!(hand.pick("2026-12-11"), "2026-12-10");
        hand.act(Deed::Clear);
        assert_eq!(hand.now, "2026-12-10");
    }
    let mut plan = planned(&["movable", "readonly"], |_| {});
    let before = plan.list();
    plan.drag("fair", ("2026-12-10", 0), ("2026-12-14", None), false);
    assert_eq!(plan.list(), before);
}

#[test]
fn the_value_and_the_view_are_remembered() {
    let mut hand = planned(&[], |p| p.remember = Some("plan".into()));
    hand.act(Deed::View("agenda"));
    let text = hand.kit.save(&hand.mind, &"2026-12-09".to_string());
    let mut fresh = Mind::default();
    assert_eq!((hand.kit.load(&mut fresh, &text).as_str(), hand.kit.view(&fresh.cal)), ("2026-12-09", "agenda"));
    assert_eq!(hand.kit.load(&mut Mind::default(), "junk"), "");
}

#[test]
fn twins_get_their_own_ids() {
    let hand = Hand::new(&[], |p| p.events = Some([("a", "2026-12-04"), ("a", "2026-12-04"), ("a", "2026-12-04")].into()));
    let mut ids: Vec<&str> = hand.kit.list(&hand.mind.cal).iter().map(|event| event.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 3);
    assert_eq!(DAY, 24 * 60);
}

#[test]
fn pages_are_sound() {
    let plain = page(|| calendar!("Day", value: "2026-12-10", today: "2026-12-04", name: "day", required, clear, today, hint: "Any day"));
    assert!(plain.contains("name=\"day\" value=\"2026-12-10\"") && plain.contains("aria-current=\"date\"") && plain.contains("Any day"));
    let many = page(|| calendar!(many, each, value: "2026-12-10,2026-12-11", today: "2026-12-04", name: "days", weeks, weekends, years, fixed, quick, neon, violet));
    assert_eq!(many.matches("name=\"days\"").count(), 2);
    page(|| calendar!(range, shown: 3, value: "2026-12-10..2027-01-11", today: "2026-12-04", presets: [("Soon", "+1..+3")], aurora, clay, glow, raised, crystal, animate: "none"));
    let inside = page(|| calendar!(weeks, fixed, inside, value: "2026-12-10", today: "2026-12-04"));
    assert!(inside.contains("Week 53") && !inside.contains("Week 1\""));
    page(|| calendar!("Quarter",pick: "quarter", value: "2026-Q4", today: "2026-12-04", error: Some("Pick another"), icon: icons::calendar()));
    let arabic = page(|| calendar!(lang: "ar", value: "2026-12-10", today: "2026-12-04", loading, lock: "Closed"));
    assert!(arabic.contains("dir=\"rtl\"") && arabic.contains("aria-busy=\"true\""));
    let plan = page(|| calendar!("Plan", today: "2026-12-04", now: "10:40", filters, search, movable, create, remove, groups: [("Work", "sky")],
        events: [calevent("Fair", "2026-12-10..2026-12-16").group("Work"), calevent("Night", "2026-12-04 22:00..2026-12-05 02:00")]));
    assert!(plan.contains("role=\"searchbox\"") && plan.matches("ot-cal-ev\"").count() >= 3);
    page(|| calendar!(view: "week", today: "2026-12-04", now: "10:40", work: "9-17", movable, create, events: [("Night", "2026-12-04 22:00..2026-12-05 02:00", "pink"), ("Fair", "2026-12-02..2026-12-03", "sky")]));
    page(|| calendar!(view: "agenda", today: "2026-12-04", empty: "Free", events: Vec::<CalEvent>::new()));
    page(|| calendar!(view: "year", today: "2026-12-04", loading, events: [calevent("Rent", "2026-01-01").every("month")]));
}
