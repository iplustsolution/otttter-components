#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::rate;
use otttter_components::kit::span;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Range, Stars};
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
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

struct Hand<K: Engine> {
    kit: K,
    mind: Mind,
    now: K::Value,
}

impl<K: Engine> Hand<K> {
    fn with(&mut self, act: Act, press: Press) -> Deeds<K::Value> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &act, &press);
        if let Some(value) = deeds.value.clone() {
            self.now = value;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, act: Act) -> Deeds<K::Value> {
        self.with(act, Press::default())
    }

    fn put(&mut self, act: Act, value: &str) -> Deeds<K::Value> {
        self.with(act, Press { value: value.into(), ..Press::default() })
    }

    fn drag(&mut self, places: &[&str]) {
        self.act(Act::Down(String::new()));
        places.iter().for_each(|place| drop(self.put(Act::Slide, place)));
        self.act(Act::Drop);
        self.act(Act::Up);
    }
}

fn range(now: &[f64], words: &[&'static str], set: impl FnOnce(&mut Range<()>)) -> Hand<span::Kit> {
    let mut p = Range { value: Some(now.to_vec().into()), ..Range::default() };
    p.look.words.extend(words);
    set(&mut p);
    let now = span::first(&p);
    Hand { kit: span::Kit::new(p, "t").0, mind: Mind::default(), now }
}

fn stars(words: &[&'static str], set: impl FnOnce(&mut Stars<()>)) -> Hand<rate::Kit> {
    let mut p = Stars::default();
    p.look.words.extend(words);
    set(&mut p);
    let now = p.first();
    Hand { kit: rate::Kit::new(p, "t").0, mind: Mind::default(), now }
}

#[test]
fn the_nearest_handle_moves_and_stops_at_the_other() {
    let mut hand = range(&[20.0, 60.0], &[], |p| p.gap = Some(5.into()));
    hand.drag(&["25", "30"]);
    assert_eq!(hand.now, [30.0, 60.0]);
    hand.drag(&["50", "90"]);
    assert_eq!(hand.now, [30.0, 90.0]);
    hand.drag(&["32", "99"]);
    assert_eq!(hand.now, [85.0, 90.0]);
    assert_eq!(hand.mind.note.as_deref(), Some("Keep at least 5 between"));
    hand.put(Act::Hand(1), "70");
    assert_eq!(hand.now, [85.0, 90.0]);
}

#[test]
fn handles_that_share_a_spot_come_apart_either_way() {
    let mut hand = range(&[50.0, 50.0], &[], |_| {});
    hand.drag(&["70"]);
    assert_eq!(hand.now, [50.0, 70.0]);
    let mut hand = range(&[50.0, 50.0], &[], |_| {});
    hand.drag(&["30"]);
    assert_eq!(hand.now, [30.0, 50.0]);
    let mut hand = range(&[100.0, 100.0], &[], |_| {});
    hand.drag(&["80"]);
    assert_eq!(hand.now, [80.0, 100.0]);
}

#[test]
fn push_swap_most_and_fixed_each_do_their_job() {
    let mut hand = range(&[20.0, 40.0], &["push"], |p| p.gap = Some(10.into()));
    hand.drag(&["20", "60"]);
    assert_eq!(hand.now, [60.0, 70.0]);
    let mut hand = range(&[20.0, 40.0], &["swap"], |_| {});
    hand.drag(&["20", "70"]);
    assert_eq!((hand.now.clone(), hand.mind.last), (vec![40.0, 70.0], 1));
    let mut hand = range(&[20.0, 40.0], &[], |p| p.most = Some(30.into()));
    hand.drag(&["40", "90"]);
    assert_eq!(hand.now, [20.0, 50.0]);
    assert_eq!(hand.mind.note.as_deref(), Some("At most 30"));
    let mut hand = range(&[0.0, 40.0], &[], |p| p.fixed = Some("low".into()));
    hand.drag(&["5"]);
    assert_eq!(hand.now, [0.0, 5.0]);
}

#[test]
fn the_middle_drags_the_whole_range() {
    let mut hand = range(&[20.0, 60.0], &["drag", "undo"], |p| p.done = Some(span::between(|low, high| hear(format!("{low}-{high}")))));
    heard();
    hand.drag(&["40", "50", "99"]);
    assert_eq!(hand.now, [60.0, 100.0]);
    assert_eq!(heard(), ["60-100"]);
    hand.act(Act::Undo);
    assert_eq!(hand.now, [20.0, 60.0]);
}

#[test]
fn a_ring_wraps_past_midnight() {
    let mut hand = range(&[1380.0, 420.0], &[], |p| {
        p.shape = Some("ring".into());
        p.max = Some(1440.into());
        p.step = Some(15.into());
        p.kind = Some("clock".into());
        p.gap = Some(60.into());
    });
    assert_eq!(hand.now, [1380.0, 420.0]);
    hand.put(Act::Type(0), "00:30");
    assert_eq!(hand.now, [30.0, 420.0]);
    hand.put(Act::Type(0), "6:45 am");
    assert_eq!(hand.now, [30.0, 420.0]);
    let page = page(|| range!("Sleep", shape: "ring", kind: "clock", max: 1440, step: 15, value: [1380, 420]));
    assert!(page.contains(">8h<") && page.contains("data-ring=\"true\""), "{page}");
}

#[test]
fn many_handles_presets_reset_and_clear() {
    let mut hand = range(&[20.0, 50.0, 80.0], &["clear"], |p| p.all = Some(span::points(|all| hear(all.len()))));
    heard();
    hand.drag(&["48", "60"]);
    assert_eq!(hand.now, [20.0, 60.0, 80.0]);
    assert_eq!(heard(), ["3", "3"]);
    let mut hand = range(&[20.0, 50.0], &["clear"], |p| {
        p.presets = Some(["Low", "High"].into());
        p.preset_at = Some([[0, 30], [70, 100]].into());
        p.reset = Some([20, 50].into());
    });
    hand.act(Act::Preset(1));
    assert_eq!(hand.now, [70.0, 100.0]);
    hand.act(Act::Wipe);
    assert_eq!(hand.now, [20.0, 50.0]);
    hand.act(Act::Clear);
    assert_eq!(hand.now, [0.0, 100.0]);
    assert_eq!(hand.kit.load(&mut Mind::default(), "80|10"), [10.0, 80.0]);
    assert_eq!(hand.kit.load(&mut Mind::default(), "nonsense"), [0.0, 100.0]);
}

#[test]
fn a_locked_range_shakes_and_stays() {
    let mut hand = range(&[20.0, 50.0], &[], |p| p.lock = Some("Ask an owner".into()));
    hand.drag(&["30"]);
    assert_eq!((hand.now.clone(), hand.mind.shakes), (vec![20.0, 50.0], 1));
}

#[test]
fn every_range_shape_draws_two_handles() {
    for view in [
        (|| range!("R", shape: "bar", value: [20, 60], bubble)) as fn() -> Node,
        || range!("R", shape: "line", value: [20, 60], pinned, violet),
        || range!("R", shape: "wave", value: [20, 60], drag),
        || range!("R", shape: "blocks", value: [20, 60], step: 10),
        || range!("R", shape: "wedge", value: [20, 60], ends),
        || range!("R", shape: "ruler", value: [20, 60], hint: "Pick"),
        || range!("R", shape: "pill", value: [20, 60]),
        || range!("R", shape: "arc", value: [20, 60], length: " days"),
        || range!("R", shape: "dial", value: [20, 60], neon),
        || range!("R", vertical, value: [20, 60], reverse, names: ["Low", "High"]),
        || range!("R", stops: [1, 5, 50], curve: "log", name: "r", field, chart: [1, 5, 2], play: 3, repeat),
    ] {
        let page = page(view);
        assert!(page.contains("aria-label=\"R minimum\"") && page.contains("aria-label=\"R maximum\"") && page.contains("ot-gd"), "{page}");
    }
}

#[test]
fn a_bound_pair_keeps_its_own_number_type() {
    let page = page(|| {
        let (low, high) = (state(3u32), state(7u32));
        range!("Nights", bind: (low, high), max: 14, drag, length: " nights", any: "Any")
    });
    assert!(page.contains("4 nights") && page.contains("3 – 7"), "{page}");
}

#[test]
fn old_ratings_stay_small_and_new_ones_get_the_engine() {
    for light in [
        page(|| stars!(max: 5, value: 4.5, readonly, text: "4.5", lg, amber)),
        page(|| {
            let score = state(3);
            stars!(bind: score, label: "Rate us", name: "score", star_class: "p-1", disabled: false)
        }),
    ] {
        assert!(!light.contains("ot-ck"), "{light}");
    }
    for view in [
        (|| stars!(shape: "heart", half, value: 2.5, rose)) as fn() -> Node,
        || stars!(shape: "flame", motion: "jump", burst, glow),
        || stars!(shape: "bolt", outline, motion: "spin"),
        || stars!(shape: "diamond", soft, neon, motion: "flip"),
        || stars!(shape: "bar", low_name: "Bad", high_name: "Good"),
        || stars!(shape: "faces", says: ["1", "2", "3", "4", "5"], motion: "tada"),
        || stars!(shape: "thumbs", heading: "Helpful?", thanks: "Thanks"),
        || stars!(shape: "numbers", min: 0, max: 10, tones: ["red", "amber", "green"]),
        || stars!(icons: ["a", "b", "c"], motion: "none"),
        || stars!(icon: icons::heart(), aurora, clay, raised, vertical),
        || stars!(value: 3.7, summary, chart: [5, 3, 2, 0, 0], filter: move |_| {}, count_word: "reviews"),
        || stars!(value: 4.8, compact, count: 12840),
        || stars!(tags: ["Fast"], low_tags: ["Slow"], ask: "What was good?", p!["More"], required, heading: "Rate", hint: "One tap"),
        || stars!(lock: "Buy it first", value: 3, name: "score"),
    ] {
        let page = page(view);
        assert!(page.contains("ot-rt") && page.contains("<style>"), "{page}");
    }
}

#[test]
fn a_click_rates_and_a_second_click_clears_when_allowed() {
    let mut hand = stars(&[], |_| {});
    hand.act(Act::Goto(4.0));
    hand.act(Act::Goto(4.0));
    assert_eq!(hand.now, 4.0);
    let mut hand = stars(&["clear", "undo"], |p| p.done = Some(otttter_components::kit::slide::told(hear)));
    heard();
    hand.act(Act::Goto(4.0));
    hand.act(Act::Down(String::new()));
    hand.act(Act::Up);
    hand.act(Act::Goto(4.0));
    assert_eq!(hand.now, 0.0);
    hand.act(Act::Undo);
    assert_eq!(hand.now, 4.0);
    assert_eq!(heard(), ["4", "0", "4"]);
}

#[test]
fn hover_previews_and_dragging_sets() {
    let mut hand = stars(&["half", "clear"], |_| {});
    hand.act(Act::Over("3.5".into()));
    assert_eq!((hand.now, hand.mind.hover), (0.0, Some(3.5)));
    hand.act(Act::Down(String::new()));
    for at in ["2", "4.5"] {
        hand.with(Act::Over(at.into()), Press { buttons: 1, ..Press::default() });
    }
    hand.act(Act::Up);
    hand.act(Act::Goto(4.5));
    assert_eq!((hand.now, hand.mind.hover), (4.5, None));
    hand.act(Act::Settle);
    hand.act(Act::Down(String::new()));
    hand.put(Act::Slide, "250");
    hand.act(Act::Drop);
    assert_eq!(hand.now, 1.5);
}

#[test]
fn numbers_start_empty_and_zero_is_an_answer() {
    let mut hand = stars(&[], |p| {
        p.shape = Some("numbers".into());
        p.min = Some(0.into());
        p.tones = Some(["red", "amber", "green"].into());
    });
    assert_eq!(hand.now, -1.0);
    hand.act(Act::Goto(0.0));
    assert_eq!(hand.now, 0.0);
    hand.with(Act::WriteKey, Press { key: "9".into(), ..Press::default() });
    assert_eq!(hand.now, 9.0);
    hand.put(Act::Slide, "1000");
    assert_eq!(hand.now, 10.0);
    assert_eq!(hand.kit.load(&mut Mind::default(), "junk"), -1.0);
}

#[test]
fn once_locks_after_a_moment_and_locked_ones_shake() {
    let mut hand = stars(&["once"], |_| {});
    let deeds = hand.act(Act::Goto(2.0));
    hand.act(Act::Goto(3.0));
    assert_eq!(hand.now, 3.0);
    let (_, stale) = deeds.later[0].clone();
    hand.act(stale);
    hand.act(Act::Goto(4.0));
    assert_eq!(hand.now, 4.0);
    let stamp = hand.mind.stamp;
    hand.act(Act::Expire(stamp));
    hand.act(Act::Goto(1.0));
    assert_eq!(hand.now, 4.0);
    let mut hand = stars(&[], |p| p.lock = Some("No".into()));
    hand.act(Act::No);
    hand.act(Act::Goto(1.0));
    assert_eq!((hand.now, hand.mind.shakes), (0.0, 1));
}

#[test]
fn follow_up_answers_change_with_the_score() {
    let mut hand = stars(&[], |p| {
        p.tags = Some(["Fast", "Kind"].into());
        p.low_tags = Some(["Slow"].into());
        p.picked = Some(otttter_components::kit::many::lister(|all| hear(all.join("+"))));
    });
    heard();
    hand.act(Act::Goto(5.0));
    hand.act(Act::Tick("Fast".into()));
    hand.act(Act::Tick("Kind".into()));
    assert_eq!(heard(), ["Fast", "Fast+Kind"]);
    hand.act(Act::Goto(2.0));
    assert!(hand.mind.made.is_empty());
}

#[test]
fn a_summary_works_out_its_own_average() {
    let page = page(|| stars!(summary, chart: [2, 1, 0, 0, 1]));
    assert!(page.contains(">3.8<") && page.contains(">50%<") && page.contains("(4)"), "{page}");
    assert!(page.contains("3.8 out of 5"), "{page}");
}
