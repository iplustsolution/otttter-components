#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::clock::hours::{far, too, Why};
use otttter_components::kit::clock::keys::{can_key, keyed};
use otttter_components::kit::clock::read::{length, offset, span, stamp, time as hear_time, unstamp, write, DAY};
use otttter_components::kit::clock::{beat, hands, near, Deed, Kit, Reel, Spot};
use otttter_components::kit::entry::teller;
use otttter_components::kit::tag::judge;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::when::tongue;
use otttter_components::kit::Clock;
use otttter_components::{icons, timepick};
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

fn hm(hour: u32, minute: u32) -> u32 {
    hour * 3600 + minute * 60
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
}

impl Hand {
    fn new(words: &[&'static str], value: &str, set: impl FnOnce(&mut Clock<()>)) -> Hand {
        let mut p = Clock::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Clock::<()>::WORDS));
        set(&mut p);
        let mut hand = Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now: value.into() };
        hand.act(Deed::Open);
        hand
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        self.run(&Act::Clock(deed), &press)
    }

    fn run(&mut self, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, act, press);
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

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<String> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn typed(&mut self, text: &str) {
        self.with(Deed::Type, Press { value: text.into(), ..Press::default() });
        self.key(Deed::TypeKey, "Enter");
    }

    fn seg(&mut self, place: usize, digits: &str) {
        self.act(Deed::SegFocus(place));
        for digit in digits.chars() {
            self.key(Deed::SegKey(place), &digit.to_string());
            self.with(Deed::Seg(place), Press { value: digit.to_string(), ..Press::default() });
        }
    }

    fn drag(&mut self, spot: Spot, start: (f64, f64), steps: &[(f64, f64)]) -> Vec<(u32, Act)> {
        self.with(Deed::Grip(spot), Press { page: start, offset: start, buttons: 1, ..Press::default() });
        let mut later = Vec::new();
        for page in steps {
            later = self.with(Deed::Move, Press { page: *page, buttons: 1, ..Press::default() }).later;
        }
        later
    }

    fn wheel(&mut self, spot: Spot, delta: f64) {
        let later = self.with(Deed::Roll(spot), Press { delta, ..Press::default() }).later;
        for (_, act) in later {
            self.run(&act, &Press::default());
        }
    }

    fn note(&self) -> &str {
        self.mind.clock.note.as_ref().map_or("", |note| &note.text)
    }

    fn offer(&self) -> Option<u32> {
        self.mind.clock.note.as_ref().and_then(|note| note.offer)
    }
}

#[test]
fn typed_times_are_read_the_way_people_write_them() {
    let en = tongue(None);
    let at = |text: &str| hear_time(text, Some(hm(10, 0)), en).map(|heard| stamp(heard.at, false));
    for (text, want) in [
        ("9", "09:00"), ("930", "09:30"), ("9.30", "09:30"), ("9:30", "09:30"), ("3pm", "15:00"), ("3 pm", "15:00"), ("3p", "15:00"), ("12am", "00:00"), ("12 am", "00:00"), ("12pm", "12:00"),
        ("noon", "12:00"), ("midnight", "00:00"), ("half past 4", "04:30"), ("quarter to 9", "08:45"), ("a quarter past nine", "09:15"), ("ten to five", "04:50"), ("8 in the evening", "20:00"),
        ("+45m", "10:45"), ("in 2 hours", "12:00"), ("in an hour", "11:00"), ("half an hour ago", "09:30"), ("now", "10:00"), ("17h30", "17:30"), ("17h", "17:00"), ("7 o'clock", "07:00"), ("at 6:15 p.m.", "18:15"),
    ] {
        assert_eq!(at(text).as_deref(), Some(want), "{text}");
    }
    for text in ["", "hello", "25:00", "9:75", "::", "half", "😀", "९"] {
        assert_eq!(at(text), None, "{text}");
    }
    let of = |code: &str, text: &str| hear_time(text, None, tongue(Some(code))).map(|heard| stamp(heard.at, false));
    assert_eq!(of("ko", "오후 3시 30분").as_deref(), Some("15:30"));
    assert_eq!(of("ja", "午後3時").as_deref(), Some("15:00"));
    assert_eq!(of("zh", "下午 3:05").as_deref(), Some("15:05"));
    assert_eq!(of("ar", "3:30 م").as_deref(), Some("15:30"));
}

#[test]
fn lengths_are_read_and_written() {
    for (text, want) in [("90", 5400), ("1h30", 5400), ("1h 30m", 5400), ("1:30", 5400), ("1.5h", 5400), ("1,5 h", 5400), ("45 min", 2700), ("half an hour", 1800), ("two hours", 7200), ("99:59", 359_940), ("20s", 20)] {
        assert_eq!(span(text), Some(want), "{text}");
    }
    for text in ["", "h", "1x", "1:75", "100:00", "9999h", "-5"] {
        assert_eq!(span(text), None, "{text}");
    }
    assert_eq!((length(5400).as_str(), length(0).as_str(), length(3661).as_str()), ("1 h 30 min", "0 min", "1 h 1 min 1 s"));
    assert_eq!((unstamp("99:59", true), unstamp("9:30", false), unstamp("30:00", false)), (Some(359_940), Some(hm(9, 30)), None));
}

#[test]
fn patterns_zones_and_ticks_are_right() {
    let (en, ko) = (tongue(None), tongue(Some("ko")));
    assert_eq!(write(hm(0, 5), "h:mm a", en), "12:05 AM");
    assert_eq!(write(hm(12, 5), "hh:mm a", en), "12:05 PM");
    assert_eq!(write(hm(15, 5), "a h'시' m'분'", ko), "오후 3시 5분");
    assert_eq!((offset("+9"), offset("-3:30"), offset("+5.5"), offset("UTC+2"), offset("+15"), offset("x")), (Some(32_400), Some(-12_600), Some(19_800), Some(7200), None, None));
    assert_eq!((beat(59_000.0, false), beat(1_250.0, true)), (1020, 770));
    assert_eq!((near(58.0, 1.0, 60.0), near(-1.0, 59.0, 60.0), near(350.0, 10.0, 360.0)), (61.0, -1.0, 370.0));
}

#[test]
fn noon_and_midnight_hold_on_a_twelve_hour_clock() {
    let mut hand = Hand::new(&["ampm"], "", |_| {});
    hand.act(Deed::Pick(Reel::Hour, 12));
    assert_eq!((hand.now.as_str(), hand.kit.show(0).as_str()), ("00:00", "12:00 AM"));
    hand.act(Deed::Half(true));
    assert_eq!(hand.now, "12:00");
    hand.act(Deed::Pick(Reel::Hour, 11));
    hand.act(Deed::Pick(Reel::Minute, 59));
    assert_eq!(hand.now, "23:59");
    hand.act(Deed::Half(false));
    assert_eq!((hand.now.as_str(), hand.kit.show(hm(23, 59)).as_str()), ("11:59", "11:59 PM"));
    let mut field = Hand::new(&["ampm"], "23:55", |_| {});
    field.key(Deed::FieldKey, "ArrowRight");
    assert_eq!(field.now, "00:00");
    field.key(Deed::FieldKey, "ArrowLeft");
    assert_eq!(field.now, "23:55");
}

#[test]
fn an_hour_then_a_minute_and_the_old_step_rule() {
    let mut hand = Hand::new(&[], "", |p| p.change = Some(teller(hear)));
    hand.act(Deed::Pick(Reel::Hour, 9));
    hand.act(Deed::Pick(Reel::Minute, 5));
    assert_eq!((hand.now.as_str(), heard()), ("09:05", vec!["09:00".to_string(), "09:05".into()]));
    hand.act(Deed::Pick(Reel::Minute, 5));
    assert!(heard().is_empty());
    let slots = |step: f64| Hand::new(&[], "", |p| p.step = Some(step.into())).kit.hours.slots((if step < 300.0 { step * 60.0 } else { step }) as u32).len();
    assert_eq!((slots(30.0), slots(900.0)), (48, 96));
    let faces = |set: fn(&mut Clock<()>)| Hand::new(&[], "", set).kit.face();
    assert_eq!((faces(|_| {}), faces(|p| p.step = Some(30.into())), faces(|p| p.face = Some("wheel".into())), faces(|p| p.face = Some("moon".into()))), ("columns", "slots", "wheel", "columns"));
}

#[test]
fn min_and_max_hold_also_over_midnight() {
    let mut hand = Hand::new(&[], "17:00", |p| {
        p.min = Some("09:00".into());
        p.max = Some("17:00".into());
        p.step = Some(30.into());
    });
    hand.key(Deed::FieldKey, "ArrowRight");
    assert_eq!((hand.now.as_str(), hand.note()), ("17:00", "The latest is 17:00"));
    hand.act(Deed::Slot(hm(8, 30)));
    assert_eq!((hand.now.as_str(), hand.note(), hand.offer()), ("17:00", "The earliest is 09:00", Some(hm(9, 0))));
    let night = Hand::new(&[], "", |p| {
        p.min = Some("22:00".into());
        p.max = Some("02:00".into());
        p.step = Some(60.into());
    });
    assert_eq!(night.kit.hours.slots(3600), [22, 23, 0, 1, 2].map(|hour| hm(hour, 0)));
    assert_eq!((night.kit.hours.why(hm(12, 0)), night.kit.hours.open(hm(23, 59))), (Some(Why::Outside(hm(22, 0), hm(2, 0))), true));
}

#[test]
fn a_blocked_lunch_says_why_and_offers_the_nearest() {
    let mut hand = Hand::new(&[], "", |p| {
        p.step = Some(30.into());
        p.off = Some(["12:00..13:00 Lunch"].into());
        p.busy = Some(["10:00..11:00"].into());
        p.left = Some(["09:00=2 left", "15:00=0 left"].into());
    });
    hand.act(Deed::Slot(hm(12, 30)));
    assert_eq!((hand.now.as_str(), hand.note(), hand.offer()), ("", "12:30 is not free: Lunch", Some(hm(13, 0))));
    hand.act(Deed::Offer(hm(13, 0)));
    assert_eq!((hand.now.as_str(), hand.note()), ("13:00", ""));
    hand.act(Deed::Slot(hm(10, 0)));
    assert_eq!(hand.note(), "10:00 is not free: Booked");
    hand.act(Deed::Slot(hm(15, 0)));
    assert_eq!(hand.note(), "15:00 is not free: Full");
    let mut long = Hand::new(&[], "", |p| {
        p.step = Some(30.into());
        p.length = Some(60.into());
        p.off = Some(["12:00..13:00 Lunch"].into());
    });
    long.act(Deed::Slot(hm(11, 30)));
    assert_eq!((long.now.as_str(), long.offer()), ("", Some(hm(11, 0))));
}

#[test]
fn a_range_goes_over_midnight_and_keeps_its_length() {
    let mut hand = Hand::new(&["range"], "", |p| {
        p.step = Some(30.into());
        p.shortest = Some("1h".into());
        p.longest = Some("8h".into());
    });
    hand.act(Deed::Slot(hm(22, 0)));
    assert_eq!((hand.now.as_str(), hand.mind.clock.side), ("22:00,", 1));
    hand.act(Deed::Slot(hm(22, 30)));
    assert_eq!((hand.now.as_str(), hand.note()), ("22:00,", "Pick at least 1 h"));
    hand.act(Deed::Slot(hm(7, 0)));
    assert_eq!(hand.note(), "Pick at most 8 h");
    hand.act(Deed::Slot(hm(6, 0)));
    assert_eq!((hand.now.as_str(), hand.kit.said(&hand.kit.times(&hand.now)).as_deref()), ("22:00,06:00", Some("22:00 – 06:00")));
    hand.act(Deed::Side(0));
    hand.act(Deed::Slot(hm(23, 30)));
    assert_eq!(hand.now, "23:30,06:00");
    hand.act(Deed::Side(0));
    hand.act(Deed::Slot(hm(9, 0)));
    assert_eq!(hand.now, "09:00,15:30");
    assert_eq!((far(hm(22, 0), hm(6, 0)), too(60, Some(3600), None).as_deref()), (hm(8, 0), Some("Pick at least 1 h")));
}

#[test]
fn a_range_cannot_cross_a_closed_block_or_the_opening_hours() {
    let mut hand = Hand::new(&["range"], "", |p| {
        p.min = Some("08:00".into());
        p.max = Some("18:00".into());
        p.off = Some(["12:00..13:00 Lunch"].into());
        p.step = Some(30.into());
    });
    hand.act(Deed::Slot(hm(11, 0)));
    hand.act(Deed::Slot(hm(14, 0)));
    assert_eq!((hand.now.as_str(), hand.note()), ("11:00,", "12:00 to 13:00 is Lunch"));
    hand.act(Deed::Slot(hm(12, 0)));
    assert_eq!(hand.now, "11:00,12:00");
    hand.act(Deed::Side(1));
    hand.act(Deed::Slot(hm(9, 0)));
    assert_eq!((hand.now.as_str(), hand.note()), ("11:00,12:00", "The end must be after 11:00"));
}

#[test]
fn many_times_are_sorted_unique_and_limited() {
    let mut hand = Hand::new(&["many"], "18:00,08:00,08:00", |p| {
        p.step = Some(60.into());
        p.most = Some(3.into());
    });
    hand.act(Deed::Slot(hm(12, 0)));
    assert_eq!(hand.now, "08:00,12:00,18:00");
    hand.act(Deed::Slot(hm(13, 0)));
    assert_eq!((hand.now.as_str(), hand.note()), ("08:00,12:00,18:00", "You can pick up to 3"));
    hand.act(Deed::Slot(hm(8, 0)));
    hand.act(Deed::Remove(1));
    assert_eq!(hand.now, "12:00");
    let mut wheel = Hand::new(&["many", "now"], "", |p| {
        p.face = Some("wheel".into());
        p.now = Some("07:10".into());
    });
    wheel.key(Deed::SpotKey(Spot::Reel(Reel::Hour)), "ArrowDown");
    assert_eq!(wheel.now, "");
    wheel.act(Deed::Add);
    wheel.act(Deed::Now);
    assert_eq!(wheel.now, "07:10,08:10");
}

#[test]
fn a_duration_goes_past_a_day() {
    let mut hand = Hand::new(&["duration", "quick", "typed"], "", |_| {});
    hand.act(Deed::Preset(2));
    assert_eq!((hand.now.as_str(), hand.kit.show(2700).as_str()), ("00:45", "45 min"));
    hand.typed("30h 15m");
    assert_eq!(hand.now, "30:15");
    hand.typed("100h");
    assert_eq!((hand.now.as_str(), hand.note()), ("30:15", "Write a length like 1h 30m or 45 min"));
    let mut pad = Hand::new(&["duration"], "", |p| {
        p.face = Some("keypad".into());
        p.max = Some("10:00".into());
    });
    for digit in [1, 3, 0] {
        pad.act(Deed::Digit(digit));
    }
    pad.act(Deed::Set);
    assert_eq!(pad.now, "01:30");
    let mut more = Hand::new(&["duration"], "01:00", |p| p.presets = Some(["+15m", "+1h"].into()));
    more.act(Deed::Preset(0));
    more.act(Deed::Preset(1));
    assert_eq!(more.now, "02:15");
}

#[test]
fn the_number_pad_reads_three_and_four_digits() {
    assert_eq!((keyed("930", true), keyed("1230", true), keyed("2359", false), keyed("2460", false)), (Some((9, Some(30))), Some((12, Some(30))), Some((23, Some(59))), None));
    assert_eq!((can_key("", 0, false), can_key("93", 0, false), can_key("9", 9, false), can_key("123", 9, true), can_key("2359", 1, false)), (true, true, false, true, false));
    let mut hand = Hand::new(&["ampm"], "", |p| p.face = Some("keypad".into()));
    for digit in [9, 3, 0] {
        hand.act(Deed::Digit(digit));
    }
    hand.act(Deed::Half(true));
    assert_eq!(hand.now, "");
    hand.act(Deed::Set);
    assert_eq!((hand.now.as_str(), hand.mind.clock.keys.as_str()), ("21:30", ""));
    let mut day = Hand::new(&[], "", |p| p.face = Some("keypad".into()));
    for key in ["1", "7", "4", "5"] {
        day.key(Deed::PadKey, key);
    }
    assert_eq!(day.now, "17:45");
    day.key(Deed::PadKey, "8");
    day.key(Deed::PadKey, "Backspace");
    assert_eq!((day.now.as_str(), day.mind.clock.keys.as_str()), ("17:45", ""));
}

#[test]
fn segments_take_digits_arrows_and_letters() {
    let mut hand = Hand::new(&["ampm"], "", |p| p.face = Some("parts".into()));
    hand.seg(0, "1");
    assert!(hand.now.is_empty());
    hand.seg(0, "12");
    hand.seg(1, "05");
    hand.seg(2, "a");
    assert_eq!(hand.now, "00:05");
    hand.key(Deed::SegKey(2), "ArrowUp");
    assert_eq!(hand.now, "12:05");
    hand.key(Deed::SegKey(1), "ArrowDown");
    hand.key(Deed::SegKey(0), "ArrowUp");
    assert_eq!(hand.now, "13:04");
    hand.key(Deed::SegKey(1), "Backspace");
    assert_eq!((hand.now.as_str(), hand.mind.clock.bits.clone()), ("13:04", vec![Some(1), None, Some(1)]));
    hand.seg(1, "7");
    assert_eq!(hand.now, "13:07");
    let mut range = Hand::new(&["range"], "", |p| p.face = Some("parts".into()));
    for (place, digits) in [(0, "22"), (1, "00"), (2, "6"), (3, "30")] {
        range.seg(place, digits);
    }
    assert_eq!(range.now, "22:00,06:30");
    let deeds = range.act(Deed::SegFocus(3));
    assert!(matches!(deeds.ask, Some(Ask::Select(id)) if id.ends_with("-p3")));
}

#[test]
fn a_drum_follows_the_finger_and_a_throw_rolls_on() {
    let wheel = |p: &mut Clock<()>| p.face = Some("wheel".into());
    let spot = Spot::Reel(Reel::Hour);
    let mut hand = Hand::new(&[], "10:00", wheel);
    let later = hand.drag(spot, (40.0, 100.0), &[(40.0, 60.0), (40.0, 20.0)]);
    assert_eq!(hand.now, "10:00");
    assert_eq!(hand.mind.clock.aim, Some(hm(12, 0)));
    for (_, act) in later {
        hand.run(&act, &Press::default());
    }
    hand.act(Deed::Drop);
    assert_eq!((hand.now.as_str(), hand.mind.clock.hold.is_none()), ("12:00", true));
    let mut throw = Hand::new(&[], "10:00", wheel);
    throw.drag(spot, (40.0, 100.0), &[(40.0, 80.0), (40.0, 60.0), (40.0, 40.0)]);
    throw.act(Deed::Drop);
    let hour: u32 = throw.now[..2].parse().unwrap_or_default();
    assert!(hour > 14, "{}", throw.now);
    let mut over = Hand::new(&[], "23:59", wheel);
    over.key(Deed::SpotKey(spot), "ArrowDown");
    over.key(Deed::SpotKey(Spot::Reel(Reel::Minute)), "ArrowDown");
    assert_eq!((over.now.as_str(), over.mind.clock.spin[0], over.mind.clock.spin[1]), ("00:00", 0.0, 0.0));
    over.key(Deed::SpotKey(spot), "ArrowUp");
    assert_eq!((over.now.as_str(), over.mind.clock.spin[0]), ("23:00", -1.0));
    over.now = "05:30".into();
    over.key(Deed::SpotKey(spot), "ArrowDown");
    assert_eq!(over.now, "06:30");
}

#[test]
fn a_tap_on_a_drum_row_and_the_wheel_turn_it() {
    let mut hand = Hand::new(&[], "10:00", |p| p.face = Some("wheel".into()));
    let spot = Spot::Reel(Reel::Hour);
    hand.drag(spot, (40.0, 140.0), &[]);
    hand.act(Deed::Drop);
    assert_eq!(hand.now, "11:00");
    hand.wheel(spot, 100.0);
    hand.wheel(spot, 100.0);
    hand.wheel(spot, -100.0);
    assert_eq!(hand.now, "12:00");
    hand.with(Deed::Move, Press { page: (0.0, 0.0), buttons: 1, ..Press::default() });
    assert_eq!(hand.now, "12:00");
}

#[test]
fn the_dial_goes_from_hours_to_minutes_and_knows_its_inner_ring() {
    let mut hand = Hand::new(&[], "", |p| p.face = Some("clock".into()));
    hand.drag(Spot::Dial, (128.0 + 100.0, 128.0), &[]);
    hand.act(Deed::Drop);
    assert_eq!((hand.now.as_str(), hand.mind.clock.stage), ("03:00", 1));
    hand.drag(Spot::Dial, (128.0, 228.0), &[(121.0, 228.0)]);
    hand.act(Deed::Drop);
    assert_eq!(hand.now, "03:31");
    hand.act(Deed::Stage(0));
    hand.drag(Spot::Dial, (128.0, 128.0 - 60.0), &[]);
    hand.act(Deed::Drop);
    assert_eq!(hand.now, "00:31");
    let mut half = Hand::new(&["ampm"], "15:00", |p| p.face = Some("clock".into()));
    half.drag(Spot::Dial, (128.0, 28.0), &[]);
    half.act(Deed::Drop);
    assert_eq!(half.now, "12:00");
}

#[test]
fn the_strip_slides_in_steps_and_stops_at_the_ends() {
    let mut hand = Hand::new(&[], "12:00", |p| {
        p.face = Some("strip".into());
        p.step = Some(15.into());
    });
    let later = hand.drag(Spot::Rule, (200.0, 10.0), &[(150.0, 10.0), (128.0, 10.0)]);
    for (_, act) in later {
        hand.run(&act, &Press::default());
    }
    hand.act(Deed::Drop);
    assert_eq!(hand.now, "13:00");
    hand.wheel(Spot::Rule, 100.0);
    assert_eq!(hand.now, "13:15");
    hand.key(Deed::SpotKey(Spot::Rule), "ArrowLeft");
    assert_eq!(hand.now, "13:00");
    let later = hand.drag(Spot::Rule, (0.0, 0.0), &[(-9000.0, 0.0)]);
    for (_, act) in later {
        hand.run(&act, &Press::default());
    }
    hand.act(Deed::Drop);
    assert_eq!(hand.now, "23:45");
}

#[test]
fn a_wheel_over_lunch_lands_on_a_free_time() {
    let mut hand = Hand::new(&[], "11:00", |p| {
        p.face = Some("wheel".into());
        p.off = Some(["12:00..13:00 Lunch"].into());
    });
    hand.key(Deed::SpotKey(Spot::Reel(Reel::Hour)), "ArrowDown");
    assert_eq!((hand.now.as_str(), hand.note()), ("11:59", "12:00 is not free: Lunch. Moved to 11:59"));
}

#[test]
fn confirm_waits_and_cancel_forgets() {
    let mut hand = Hand::new(&["confirm"], "09:00", |p| p.change = Some(teller(hear)));
    hand.act(Deed::Pick(Reel::Hour, 14));
    assert_eq!((hand.now.as_str(), hand.mind.clock.draft.as_deref()), ("09:00", Some("14:00")));
    hand.act(Deed::Cancel);
    hand.act(Deed::Apply);
    assert_eq!((hand.now.as_str(), heard().len()), ("09:00", 0));
    hand.act(Deed::Pick(Reel::Hour, 14));
    hand.act(Deed::Apply);
    assert_eq!((hand.now.as_str(), heard()), ("14:00", vec!["14:00".to_string()]));
}

#[test]
fn presets_now_and_the_step_buttons_work() {
    let mut hand = Hand::new(&["quick", "now", "stepper"], "", |p| {
        p.now = Some("10:07".into());
        p.presets = Some(["+15m", "noon", "17:30"].into());
        p.step = Some(15.into());
    });
    hand.act(Deed::Preset(0));
    assert_eq!(hand.now, "10:30");
    hand.act(Deed::Preset(1));
    assert_eq!(hand.now, "12:00");
    hand.act(Deed::Now);
    assert_eq!(hand.now, "10:00");
    hand.act(Deed::Step(false));
    assert_eq!(hand.now, "10:15");
    let later = hand.act(Deed::Push(true)).later;
    let again = hand.run(&later[0].1, &Press::default()).later;
    assert_eq!((hand.now.as_str(), again.len()), ("10:00", 1));
    hand.act(Deed::Hush);
    hand.run(&again[0].1, &Press::default());
    hand.act(Deed::Step(true));
    assert_eq!(hand.now, "10:00");
    hand.act(Deed::Clear);
    assert_eq!(hand.now, "");
    let live = Hand::new(&["now"], "", |p| p.hands = Some(hands(|| ("08:05:09".into(), 0.0))));
    assert_eq!(live.kit.now(), Some(hm(8, 5) + 9));
}

#[test]
fn the_panel_closes_only_after_the_last_pick() {
    let over = |words: &[&'static str], face: Option<&str>, deeds: &[Deed]| {
        let mut hand = Hand::new(words, "", |p| {
            p.face = face.map(Into::into);
            p.off = Some(["12:00..13:00 Lunch"].into());
            p.presets = Some(["09:00", "+1h"].into());
            p.now = Some("10:00".into());
        });
        deeds.iter().cloned().for_each(|deed| drop(hand.act(deed)));
        hand.mind.clock.over
    };
    let (hour, minute, slot) = (Deed::Pick(Reel::Hour, 9), Deed::Pick(Reel::Minute, 5), |hour: u32| Deed::Slot(hm(hour, 0)));
    let both = [hour, minute];
    assert!(!over(&[], None, &both[..1]) && over(&[], None, &both));
    assert!(over(&[], Some("slots"), &[slot(9)]) && !over(&[], Some("slots"), &[slot(12)]));
    assert!(!over(&["range"], Some("slots"), &[slot(9)]) && over(&["range"], Some("slots"), &[slot(9), slot(11)]));
    for word in ["confirm", "stay", "inline", "many"] {
        assert!(!over(&[word], Some("slots"), &[slot(9)]), "{word}");
    }
    assert!(over(&[], None, &[Deed::Now]) && over(&[], None, &[Deed::Preset(0)]) && !over(&["duration"], None, &[Deed::Preset(1)]));
    assert!(over(&[], Some("keypad"), &[Deed::Digit(9), Deed::Set]) && !over(&[], Some("keypad"), &[Deed::Set]));
}

#[test]
fn typing_a_range_reads_office_hours() {
    let mut hand = Hand::new(&["range", "typed"], "", |_| {});
    for (text, want) in [("9 to 5", "09:00,17:00"), ("9:30 - 17:30", "09:30,17:30"), ("10pm to 6am", "22:00,06:00"), ("22-6", "22:00,06:00")] {
        hand.typed(text);
        assert_eq!(hand.now, want, "{text}");
    }
    let mut late = Hand::new(&["typed"], "", |p| {
        p.min = Some("13:00".into());
        p.max = Some("20:00".into());
    });
    late.typed("3:30");
    assert_eq!(late.now, "15:30");
    late.typed("9am");
    assert_eq!((late.now.as_str(), late.note(), late.offer()), ("15:30", "The earliest is 13:00", Some(hm(13, 0))));
    late.typed("");
    assert_eq!(late.now, "");
}

#[test]
fn check_locks_and_saved_text_are_safe() {
    let mut hand = Hand::new(&[], "", |p| p.check = Some(judge(|text: String| (text == "13:00").then(|| "Bad luck".to_string()))));
    hand.act(Deed::Pick(Reel::Hour, 13));
    assert_eq!((hand.now.as_str(), hand.note()), ("13:01", ""));
    for word in ["disabled", "readonly"] {
        let mut shut = Hand::new(&[word], "09:00", |_| {});
        shut.act(Deed::Pick(Reel::Hour, 13));
        shut.key(Deed::FieldKey, "ArrowRight");
        assert_eq!(shut.now, "09:00");
    }
    let mut odd = Hand::new(&[], "nonsense", |p| p.remember = Some("t".into()));
    assert_eq!(odd.kit.load(&mut odd.mind, "7:5x"), "");
    assert_eq!(odd.kit.load(&mut odd.mind, "07:05:30"), "07:05:30");
    assert_eq!(odd.kit.remember().as_deref(), Some("t"));
    odd.act(Deed::Pick(Reel::Hour, 6));
    assert_eq!(odd.now, "06:00");
}

#[test]
fn seconds_are_kept() {
    let mut hand = Hand::new(&["seconds"], "", |p| p.second_step = Some(15.into()));
    hand.act(Deed::Pick(Reel::Hour, 6));
    hand.act(Deed::Pick(Reel::Second, 3));
    assert_eq!(hand.now, "06:00:45");
    hand.act(Deed::Pick(Reel::Minute, 30));
    assert_eq!(hand.now, "06:30:45");
}

#[test]
fn no_press_can_break_it() {
    let keys = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End", "PageUp", "PageDown", "Enter", "Escape", "Backspace", "a", "p", "7", ":"];
    for face in ["wheel", "clock", "columns", "slots", "strip", "keypad", "parts"] {
        for words in [&["ampm"][..], &["range"], &["many", "ampm"], &["duration", "seconds"], &["seconds", "confirm"]] {
            for value in ["", "00:00", "23:59", "23:00,01:00", "junk"] {
                let mut hand = Hand::new(words, value, |p| {
                    p.face = Some(face.into());
                    p.off = Some(["00:00..00:30 Night", "12:00..12:30"].into());
                });
                let place = 1;
                for key in keys {
                    for deed in [Deed::SpotKey(Spot::Reel(Reel::Hour)), Deed::SpotKey(Spot::Dial), Deed::SpotKey(Spot::Rule), Deed::PickKey(Reel::Minute, 0), Deed::SlotKey(0), Deed::PadKey, Deed::TypeKey, Deed::SegKey(place), Deed::FieldKey] {
                        hand.key(deed, key);
                    }
                }
                for deed in [Deed::Digit(2), Deed::Digit(9), Deed::Set, Deed::Back, Deed::Add, Deed::Now, Deed::Remove(9), Deed::Preset(9), Deed::Apply, Deed::Cancel, Deed::Leave, Deed::Drop, Deed::Settle(0), Deed::Step(true), Deed::Side(1), Deed::Stage(2), Deed::Clear] {
                    hand.act(deed);
                    let times = hand.kit.times(&hand.now);
                    assert!(times.iter().flatten().all(|at| *at < DAY || words.contains(&"duration")), "{face} {words:?} {value} {}", hand.now);
                }
            }
        }
    }
}

#[test]
fn a_closed_day_never_hangs() {
    let mut hand = Hand::new(&[], "10:00", |p| p.off = Some(["00:00..24:00 Closed"].into()));
    hand.key(Deed::FieldKey, "ArrowRight");
    hand.act(Deed::Pick(Reel::Hour, 4));
    assert_eq!((hand.now.as_str(), hand.offer()), ("10:00", None));
}

#[test]
fn every_face_draws_a_clean_page() {
    let html = page(|| {
        div![
            timepick!("Plain", value: "09:30"),
            timepick!("Wheel", value: "09:30", face: "wheel", ampm, now: "10:00", quick, presets: ["+15m"]),
            timepick!("Dial", value: "13:05", face: "clock", live, now: "10:00", inline),
            timepick!("Dial twelve", value: "13:05", face: "clock", ampm, seconds),
            timepick!("Chips", step: 30, min: "08:00", max: "18:00", chips, off: ["12:00..13:00 Lunch"], left: ["09:00=2 left"], marks: ["15:00..16:00 green Quiet"], notes: ["17:00=Last one"]),
            timepick!("Strip", value: "22:00,06:00", range, face: "strip", daylight, marks: ["09:00..10:00 rose Standup"]),
            timepick!("Pad", face: "keypad", ampm, confirm),
            timepick!("Pad now", face: "keypad", duration, inline, icon: icons::timer()),
            timepick!("Parts", value: "09:30,11:00", face: "parts", range, ampm, clear),
            timepick!("Many", value: "08:00,20:00", many, face: "wheel", name: "dose", each),
        ]
    });
    for piece in ["ot-clk-drum", "ot-clk-dial", "ot-clk-strip", "ot-clk-pad", "ot-clk-seg", "ot-clk-grid", "2 left", "Lunch", "value=\"20:00\"", "data-face=\"strip\""] {
        assert!(html.contains(piece), "{piece}");
    }
}

#[test]
fn every_way_to_open_it_draws_a_clean_page() {
    let html = page(|| {
        let at = state(String::from("07:15"));
        div![
            timepick!("Icon", bind: at, trigger: "icon"),
            timepick!("Text", bind: at, trigger: "text", ampm),
            timepick!("Big", bind: at, trigger: "big"),
            timepick!("Typed", bind: at, typed, clear, stepper, hint: "Type it", required),
            timepick!("Places", bind: at, zones: ["London +0", "Tokyo +9", "Delhi +5:30", "New York -5"], home: "+0"),
            timepick!("Wrong", bind: at, error: "No", underline, optional),
            timepick!("Shut", bind: at, lock: "Closed today", neon, pill),
            timepick!("시간", bind: at, lang: "ko"),
            timepick!("الوقت", bind: at, lang: "ar", typed),
            timepick!("Busy", bind: at, loading, aurora, soft),
            timepick!("Sky", bind: at, sky, animate: "flip", format: "HH.mm"),
        ]
    });
    for piece in ["16:15", "12:45", "02:15", "오전 7:15", "dir=\"rtl\"", "07.15", "Closed today", "role=\"alert\""] {
        assert!(html.contains(piece), "{piece}");
    }
}
