#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::tick::{slide, solo, Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Segment, Slider};
use otttter_components::*;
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
    page
}

fn bar(set: impl FnOnce(&mut Segment<()>)) -> solo::Kit {
    let mut p = Segment { options: Some(["A", "B", "C"].into()), ..Segment::default() };
    set(&mut p);
    solo::Kit::new(p, "t").0
}

fn slider(set: impl FnOnce(&mut Slider<()>)) -> slide::Kit {
    let mut p = Slider::default();
    set(&mut p);
    slide::Kit::new(p, "t").0
}

fn word(p: &mut Slider<()>, word: &'static str) {
    p.look.words.push(word);
}

struct Hand<K: Engine> {
    kit: K,
    mind: Mind,
    now: K::Value,
}

impl<K: Engine> Hand<K> {
    fn new(kit: K, now: K::Value) -> Hand<K> {
        Hand { kit, mind: Mind::default(), now }
    }

    fn with(&mut self, act: Act, press: Press) -> Deeds<K::Value> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &act, &press);
        if let Some(value) = deeds.value.clone() {
            self.now = value;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, act: Act) -> Deeds<K::Value> {
        self.with(act, Press { checked: true, ..Press::default() })
    }

    fn put(&mut self, act: Act, value: &str) -> Deeds<K::Value> {
        self.with(act, Press { value: value.into(), ..Press::default() })
    }
}

fn balanced(page: &str) {
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    assert!(page.contains("<style>"));
}

#[test]
fn old_uses_stay_small_and_new_ones_get_the_engine() {
    for light in [
        page(|| segment!("View", full, soft, sm, pill, options: ["A", "B"], value: "B", name: "v", item_class: "p-2", disabled: true)),
        page(|| slider!("Volume", marks, novalue, primary, lg, hint: "Loud", min: 0, max: 10, step: 2, value: 4, suffix: "%", name: "v", input_class: "p-1", label_class: "p-1", value_class: "p-1", hint_class: "p-1")),
        page(|| {
            let size = state(5usize);
            slider!("Length", bind: size, min: 1, max: 9, sm, color: Color::Blue, suffix: " letters")
        }),
        page(|| range!("Price", min: 0, max: 100, value: [20, 60], prefix: "$")),
    ] {
        assert!(!light.contains("ot-ck"), "{light}");
    }
    assert!(page(|| segment!("View", shape: "tab", options: ["A", "B"])).contains("data-bar=\"tab\""));
    assert!(page(|| slider!("Volume", shape: "bar")).contains("data-shape=\"bar\""));
}

#[test]
fn every_segment_shape_and_motion_draws() {
    for view in [
        (|| segment!("V", shape: "underline", motion: "jelly", options: ["A", "B"])) as fn() -> Node,
        || segment!("V", shape: "ring", motion: "bounce", options: ["A", "B"], hint: "Pick"),
        || segment!("V", shape: "blocks", motion: "fade", options: ["A", "B"], tones: ["red", "green"]),
        || segment!("V", shape: "dots", motion: "slow", options: ["A", "B"], every: 4),
        || segment!("V", shape: "lamp", motion: "none", options: ["A", "B"], loading),
        || segment!("V", shape: "dock", icons_only, options: ["A", "B"], icons: ["a", "b"]),
        || segment!("V", vertical, stack, glow, violet, options: ["A", "B"], off: ["B"], off_why: ["", "Soon"]),
        || segment!("V", shape: "tab", heading, options: ["A", "B"], panels: [p!["a"], p!["b"]]),
        || segment!("V", expand, shrink, neon, clear, options: ["A", "B"], badges: ["", "3"], details: ["1", "2"]),
    ] {
        let page = page(view);
        assert!(page.contains("data-bar=") && page.contains("role=\"radiogroup\""), "{page}");
        balanced(&page);
    }
}

#[test]
fn a_segment_starts_on_its_first_option_unless_it_may_be_empty() {
    assert_eq!(Segment::<()> { options: Some(["A", "B"].into()), ..Segment::default() }.first(), "A");
    let mut p = Segment::<()> { options: Some(["A", "B"].into()), ..Segment::default() };
    p.look.words.push("clear");
    assert_eq!(p.first(), "");
    let page = page(|| segment!("V", fit, options: ["A", "B"]));
    assert_eq!(page.matches("data-on=\"true\"").count(), 1);
}

#[test]
fn a_segment_knows_which_way_it_moved() {
    let mut hand = Hand::new(bar(|_| {}), "A".to_string());
    hand.act(Act::Tick("C".into()));
    assert!(hand.mind.way && hand.mind.beat);
    hand.act(Act::Tick("B".into()));
    assert!(!hand.mind.way && !hand.mind.beat);
    assert_eq!(hand.now, "B");
}

#[test]
fn a_segment_moves_by_itself_and_skips_what_is_off() {
    let mut hand = Hand::new(bar(|p| p.off = Some(["B"].into())), "A".to_string());
    hand.act(Act::Next);
    assert_eq!(hand.now, "C");
    hand.act(Act::Next);
    assert_eq!(hand.now, "A");
    let mut hand = Hand::new(bar(|p| p.lock = Some("No".into())), "A".to_string());
    hand.act(Act::Next);
    assert_eq!(hand.now, "A");
}

#[test]
fn a_segment_can_be_dragged_across() {
    let mut hand = Hand::new(bar(|p| p.look.words.push("drag")), "A".to_string());
    let held = || Press { buttons: 1, ..Press::default() };
    hand.with(Act::Down("A".into()), held());
    hand.with(Act::Over("B".into()), held());
    assert_eq!(hand.now, "B");
    hand.with(Act::Over("C".into()), held());
    assert_eq!(hand.now, "C");
    hand.with(Act::Over("A".into()), Press::default());
    hand.with(Act::Over("B".into()), held());
    assert_eq!(hand.now, "C");
}

#[test]
fn every_slider_shape_draws_both_ways() {
    for view in [
        (|| slider!("V", shape: "bar", icon: "a", vertical, glow)) as fn() -> Node,
        || slider!("V", shape: "line", pinned, motion: "bounce", neon),
        || slider!("V", shape: "wave", play, repeat, aurora, buffer: 60),
        || slider!("V", shape: "blocks", max: 10, clay, motion: "slow"),
        || slider!("V", shape: "wedge", buttons, raised, motion: "snappy"),
        || slider!("V", shape: "ruler", field, look: Variant::Glass, motion: "none"),
        || slider!("V", shape: "pill", bubble, gradient, vertical, names: ["Low", "High"]),
        || slider!("V", shape: "arc", marks, faces: ["a", "b"], says: ["No", "Yes"], reset: 5),
        || slider!("V", shape: "dial", ends, soft, reverse, from: 50),
        || slider!("V", chart: [1, 4, 2], compare: 40, compare_text: "Usual", limit: 80, track: ["blue", "#f00"], ghost),
        || slider!("V", low_icon: "a", high_icon: "b", loading, error: "No", outline, hint: "Hint"),
    ] {
        let page = page(view);
        assert!(page.contains("type=\"range\""), "{page}");
        balanced(&page);
    }
}

#[test]
fn a_slider_tells_each_move_and_the_end_once() {
    let mut hand = Hand::new(
        slider(|p| {
            p.change = Some(slide::told(hear));
            p.done = Some(slide::told(|value| hear(format!("done {value}"))));
            word(p, "undo");
        }),
        10.0,
    );
    hand.put(Act::Slide, "20");
    hand.put(Act::Slide, "20");
    hand.put(Act::Slide, "31.4");
    let deeds = hand.act(Act::Drop);
    hand.act(Act::Drop);
    assert_eq!(heard(), ["20", "31", "done 31"]);
    assert!(deeds.later.iter().any(|(_, act)| matches!(act, Act::Hush(_))));
    hand.act(Act::Undo);
    assert_eq!(hand.now, 10.0);
    assert!(hand.mind.undo.is_none());
}

#[test]
fn a_slider_keeps_to_its_steps_stops_and_limit() {
    let kit = slider(|p| (p.min, p.max, p.step) = (Some(0.into()), Some(1.into()), Some(0.1.into())));
    assert_eq!(kit.fit(0.34), 0.3);
    assert_eq!(kit.fit(7.0), 1.0);
    let mut hand = Hand::new(slider(|p| p.stops = Some([10, 50, 100, 1000].into())), 50.0);
    assert!((hand.kit.place(100.0) - 2.0 / 3.0).abs() < 1e-9);
    hand.put(Act::Slide, "3");
    assert_eq!(hand.now, 1000.0);
    hand.act(Act::Nudge(-1.0));
    assert_eq!(hand.now, 100.0);
    let mut hand = Hand::new(slider(|p| (p.limit, p.limit_text) = (Some(60.into()), Some("Upgrade".into()))), 50.0);
    hand.put(Act::Slide, "90");
    assert_eq!(hand.now, 60.0);
    assert_eq!(hand.mind.note.as_deref(), Some("Upgrade"));
    let beat = hand.mind.beat;
    hand.put(Act::Slide, "95");
    assert_ne!(hand.mind.beat, beat);
    hand.put(Act::Slide, "40");
    assert_eq!((hand.now, hand.mind.note.as_deref()), (40.0, None));
}

#[test]
fn a_curved_slider_never_gets_stuck() {
    for curve in ["log", "square"] {
        let mut hand = Hand::new(slider(|p| (p.min, p.max, p.curve) = (Some(1.into()), Some(100_000.into()), Some(curve.into()))), 1.0);
        let mut last = 0.0;
        for _ in 0..20 {
            let raw = (hand.kit.place(hand.now) * 1000.0).round() + 1.0;
            hand.put(Act::Slide, &raw.to_string());
            assert!(hand.now > last, "{curve} stuck at {last}");
            last = hand.now;
        }
        hand.put(Act::Slide, "1000");
        assert_eq!(hand.now, 100_000.0);
        hand.put(Act::Slide, "0");
        assert_eq!(hand.now, 1.0);
    }
}

#[test]
fn a_slider_sticks_to_names_but_lets_go() {
    let mut hand = Hand::new(
        slider(|p| {
            (p.names, p.at) = (Some(["Half"].into()), Some([50].into()));
            word(p, "snap");
        }),
        40.0,
    );
    hand.put(Act::Slide, "48");
    assert_eq!(hand.now, 50.0);
    hand.put(Act::Slide, "51");
    assert_eq!(hand.now, 51.0);
}

#[test]
fn values_read_well_in_every_kind() {
    let shown = |kind: &str, step: f64, value: f64| {
        slider(|p| (p.kind, p.step, p.max) = (Some(kind.into()), Some(step.into()), Some(1e10.into()))).shown(value)
    };
    assert_eq!(shown("USD", 1.0, 12500.0), "$12,500");
    assert_eq!(shown("USD", 0.5, 12.5), "$12.50");
    assert_eq!(shown("percent", 1.0, 40.0), "40%");
    assert_eq!(shown("time", 1.0, 125.0), "2:05");
    assert_eq!(shown("time", 1.0, 3725.0), "1:02:05");
    assert_eq!(shown("clock", 15.0, 0.0), "12:00 AM");
    assert_eq!(shown("clock", 15.0, 810.0), "1:30 PM");
    assert_eq!(shown("size", 1.0, 1_500_000.0), "1.5 MB");
    assert_eq!(shown("size", 1.0, 12.0), "12 B");
    assert_eq!(shown("compact", 1.0, 12_300.0), "12.3K");
    assert_eq!(shown("number", 1.0, 1_234_567.0), "1,234,567");
    let own = slider(|p| (p.show, p.suffix) = (Some(slide::shows(|value| format!("{value} of 9"))), Some("!".into())));
    assert_eq!(own.shown(3.0), "3 of 9!");
}

#[test]
fn an_exact_value_can_be_typed() {
    let mut hand = Hand::new(slider(|p| (p.max, p.kind) = (Some(100_000.into()), Some("USD".into()))), 10.0);
    hand.put(Act::Write, "$2,500");
    assert_eq!(hand.now, 2500.0);
    hand.put(Act::Write, "12k");
    assert_eq!(hand.now, 12_000.0);
    hand.put(Act::Write, "+5");
    assert_eq!(hand.now, 12_005.0);
    let beat = hand.mind.beat;
    hand.put(Act::Write, "abc");
    assert_eq!((hand.now, hand.mind.note.as_deref()), (12_005.0, Some("Type a number")));
    assert_ne!(hand.mind.beat, beat);
    let mut hand = Hand::new(slider(|p| (p.max, p.kind) = (Some(1439.into()), Some("clock".into()))), 0.0);
    hand.put(Act::Write, "1:30 PM");
    assert_eq!(hand.now, 810.0);
    hand.put(Act::Write, "12:15 am");
    assert_eq!(hand.now, 15.0);
}

#[test]
fn a_dial_follows_the_pointer_and_never_jumps_over_the_gap() {
    let mut hand = Hand::new(slider(|p| p.shape = Some("dial".into())), 50.0);
    let at = |x: f64, y: f64| Press { page: (500.0 + x, 500.0 + y), offset: (80.0 + x, 80.0 + y), buttons: 1, ..Press::default() };
    hand.with(Act::Down(String::new()), at(60.0, 0.0));
    assert_eq!(hand.now, 83.0);
    hand.with(Act::Over(String::new()), at(0.0, -60.0));
    assert_eq!(hand.now, 50.0);
    hand.with(Act::Over(String::new()), at(60.0, 60.0));
    assert_eq!(hand.now, 100.0);
    hand.with(Act::Over(String::new()), at(-60.0, 60.0));
    assert_eq!(hand.now, 100.0);
    hand.act(Act::Up);
    assert!(!hand.mind.down);
}

#[test]
fn buttons_push_once_and_repeat_while_held() {
    let mut hand = Hand::new(slider(|p| word(p, "buttons")), 50.0);
    let deeds = hand.act(Act::Down("1".into()));
    assert_eq!(hand.now, 51.0);
    let again = deeds.later[0].1.clone();
    hand.act(again.clone());
    assert_eq!(hand.now, 52.0);
    hand.act(Act::Up);
    hand.act(Act::Nudge(1.0));
    assert_eq!(hand.now, 52.0);
    hand.act(again);
    assert_eq!(hand.now, 52.0);
    hand.act(Act::Nudge(1.0));
    assert_eq!(hand.now, 53.0);
}

#[test]
fn play_runs_to_the_end_and_stops() {
    let mut hand = Hand::new(slider(|p| (p.max, p.play) = (Some(3.into()), Some(3.into()))), 3.0);
    hand.act(Act::Play);
    assert_eq!(hand.now, 0.0);
    for _ in 0..3 {
        hand.act(Act::Next);
    }
    assert_eq!((hand.now, hand.mind.play), (3.0, true));
    hand.act(Act::Next);
    assert!(!hand.mind.play);
    let mut hand = Hand::new(
        slider(|p| {
            p.max = Some(3.into());
            word(p, "repeat");
        }),
        2.0,
    );
    hand.act(Act::Play);
    hand.act(Act::Next);
    hand.act(Act::Next);
    assert_eq!((hand.now, hand.mind.play), (0.0, true));
}

#[test]
fn a_locked_slider_stays_put_and_says_why() {
    let mut hand = Hand::new(slider(|p| p.lock = Some("Ask an owner".into())), 50.0);
    let beat = hand.mind.beat;
    hand.put(Act::Slide, "70");
    assert_eq!((hand.now, hand.mind.note.as_deref()), (50.0, Some("Ask an owner")));
    assert_ne!(hand.mind.beat, beat);
}

#[test]
fn zones_change_the_color_and_the_words() {
    let page = page(|| slider!("Heat", value: 90, zones: [30, 70, 100], tones: ["green", "amber", "red"], says: ["Cool", "Warm", "Hot"], reset: 20, undo, field));
    assert!(page.contains("data-hue=\"red\"") && page.contains(">Hot<") && page.contains("Reset to 20"), "{page}");
}

#[test]
fn any_number_can_be_bound_and_kept() {
    assert_eq!(slide::write::<u8>(3.6), Some(4));
    assert_eq!(slide::write::<f32>(3.5), Some(3.5));
    assert_eq!(slide::read(&7i64), 7.0);
    let shown = page(|| {
        let size = state(12u32);
        slider!("Size", bind: size, max: 24, bubble)
    });
    assert!(shown.contains("value=\"12\""), "{shown}");
    let kit = slider(|p| (p.stops, p.name) = (Some([1, 2, 4].into()), Some("n".into())));
    assert_eq!(kit.load(&mut Mind::default(), "3.4"), 4.0);
    assert_eq!(kit.save(&Mind::default(), &4.0), "4");
    let shown = page(|| slider!("Size", stops: [1, 2, 4], value: 4, name: "n"));
    assert!(shown.contains("type=\"hidden\"") && shown.contains("name=\"n\"") && shown.contains("value=\"4\""), "{shown}");
}
