#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::tick::{one, solo, Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Radios, Switch};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl Into<String>) {
    HEARD.with(|all| all.borrow_mut().push(text.into()));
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

fn radio(set: impl FnOnce(&mut Radios<()>)) -> solo::Kit {
    let mut p = Radios { options: Some(["A", "B", "C"].into()), ..Radios::default() };
    set(&mut p);
    solo::Kit::new(p, "t").0
}

fn flip(set: impl FnOnce(&mut Switch<()>)) -> one::Kit {
    let mut p = Switch { label: Some("One".into()), ..Switch::default() };
    set(&mut p);
    one::Kit::new(p, "t").0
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

    fn act(&mut self, act: Act, on: bool) -> Deeds<K::Value> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &act, &Press { checked: on, ..Press::default() });
        if let Some(value) = deeds.value.clone() {
            self.now = value;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn tick(&mut self, value: &str, on: bool) -> Deeds<K::Value> {
        self.act(Act::Tick(value.into()), on)
    }
}

fn balanced(page: &str) {
    let css = page.split("<style>").nth(1).and_then(|rest| rest.split("</style>").next()).unwrap_or_default();
    assert!(!css.is_empty());
    assert_eq!(css.matches('{').count(), css.matches('}').count());
    assert_eq!(css.matches('(').count(), css.matches(')').count());
}

#[test]
fn old_uses_stay_small_and_new_ones_get_the_engine() {
    let light = page(|| radios!("Plan", cards, primary, required, options: ["A", "B"], hints: ["a", "b"], value: "A", item_class: "p-2"));
    assert!(!light.contains("ot-ck"));
    let light = page(|| radios!("Plan", horizontal, options: ["A"], error: "No", disabled: true));
    assert!(!light.contains("ot-ck"));
    let light = page(|| switch!("Wi-Fi", icons, left, full, lg, hint: "Home", track_class: "bg-red-500", checked: true));
    assert!(!light.contains("ot-ck"));
    assert!(page(|| radios!("Plan", segments, options: ["A", "B"])).contains("data-list=\"segments\""));
    assert!(page(|| switch!("Wi-Fi", shape: "sky")).contains("data-track=\"sky\""));
}

#[test]
fn only_one_option_is_picked_and_it_is_told_once() {
    let mut hand = Hand::new(radio(|p| p.change = Some(kit::entry::teller(hear))), "A".to_string());
    hand.tick("B", true);
    assert_eq!(hand.now, "B");
    hand.tick("B", true);
    hand.tick("C", true);
    assert_eq!(hand.now, "C");
    assert_eq!(heard(), ["B", "C"]);
}

#[test]
fn a_pick_is_cleared_only_when_allowed() {
    let mut hand = Hand::new(radio(|_| {}), "A".to_string());
    hand.tick("A", false);
    assert_eq!(hand.now, "A");
    let mut hand = Hand::new(radio(|p| p.look.words.push("clear")), "A".to_string());
    hand.tick("A", false);
    assert_eq!(hand.now, "");
}

#[test]
fn a_locked_group_keeps_its_pick_and_says_why() {
    let mut hand = Hand::new(radio(|p| p.lock = Some("Ask an owner".into())), "A".to_string());
    let deeds = hand.tick("B", true);
    assert_eq!(hand.now, "A");
    assert_eq!(hand.mind.note.as_deref(), Some("Ask an owner"));
    assert!(deeds.later.iter().any(|(_, act)| *act == Act::Settle));
}

#[test]
fn an_option_that_is_off_cannot_be_picked() {
    let mut hand = Hand::new(radio(|p| p.off = Some(["B"].into())), "A".to_string());
    hand.tick("B", true);
    assert_eq!(hand.now, "A");
}

#[test]
fn only_risky_options_ask_first() {
    let mut hand = Hand::new(
        radio(|p| {
            p.confirm = Some("Sure?".into());
            p.risky = Some(["C"].into());
        }),
        "A".to_string(),
    );
    hand.tick("B", true);
    assert_eq!(hand.now, "B");
    hand.tick("C", true);
    assert!(hand.mind.asks);
    assert_eq!(hand.now, "B");
    hand.act(Act::No, false);
    assert!(!hand.mind.asks);
    assert_eq!(hand.now, "B");
    hand.tick("C", true);
    hand.act(Act::Yes, false);
    assert_eq!(hand.now, "C");
    assert!(!hand.mind.asks);
}

#[test]
fn a_pick_can_be_undone() {
    let mut hand = Hand::new(radio(|p| p.look.words.push("undo")), "A".to_string());
    hand.tick("B", true);
    hand.act(Act::Undo, false);
    assert_eq!(hand.now, "A");
}

#[test]
fn a_quiz_takes_one_answer_unless_it_may_be_tried_again() {
    let quiz = |again: bool| {
        radio(move |p| {
            p.answer = Some("B".into());
            if again {
                p.look.words.push("again");
            }
        })
    };
    let mut hand = Hand::new(quiz(false), String::new());
    hand.tick("A", true);
    hand.tick("B", true);
    assert_eq!(hand.now, "A");
    let mut hand = Hand::new(quiz(true), String::new());
    hand.tick("A", true);
    hand.tick("B", true);
    assert_eq!(hand.now, "B");
}

#[test]
fn a_quiz_marks_the_answers() {
    let asked = page(|| radios!("Capital of Peru?", options: ["Lima", "Quito"], answer: "Lima"));
    assert!(!asked.contains("data-verdict=\""));
    let wrong = page(|| radios!("Capital of Peru?", options: ["Lima", "Quito"], answer: "Lima", why: "Quito is in Ecuador.", value: "Quito"));
    assert!(wrong.contains("data-verdict=\"bad\"") && wrong.contains("data-verdict=\"shown\""));
    assert!(wrong.contains("The answer is Lima. Quito is in Ecuador."));
    let right = page(|| radios!("Capital of Peru?", options: ["Lima", "Quito"], answer: "Lima", value: "Lima"));
    assert!(right.contains("data-verdict=\"good\"") && right.contains("That is right."));
}

#[test]
fn a_poll_counts_the_new_vote_and_shows_shares_after_it() {
    let before = page(|| radios!("Season", options: ["Spring", "Autumn"], votes: [1, 2]));
    assert!(!before.contains("--rd-share:3"));
    let after = page(|| radios!("Season", options: ["Spring", "Autumn"], votes: [1, 2], value: "Spring"));
    assert!(after.contains("--rd-share:50%") && after.contains("50%"));
    let shown = page(|| radios!("Season", options: ["Spring", "Autumn"], votes: [1, 3], results));
    assert!(shown.contains("--rd-share:25%") && shown.contains("--rd-share:75%"));
}

#[test]
fn a_panel_opens_under_its_option() {
    let card = page(|| radios!("Pay", options: ["Card", "Bank"], panels: [p!["Card number"], p!["IBAN"]], value: "Bank"));
    assert!(card.contains("IBAN"));
    assert_eq!(card.matches("type=\"radio\"").count(), 2);
}

#[test]
fn every_layout_and_shape_has_whole_styles() {
    for view in [
        (|| radios!("A", segments, options: ["A", "B"], value: "B")) as fn() -> Node,
        || radios!("A", scale, options: ["1", "2"], ends: ["Bad", "Good"]),
        || radios!("A", track, options: ["A", "B"], value: "B"),
        || radios!("A", cards, glide, best: "B", options: ["A", "B"]),
        || radios!("A", options: ["A", "B"], answer: "A", votes: [1, 2], value: "B"),
        || switch!("A", shape: "slim", motion: "stretch"),
        || switch!("A", shape: "line", motion: "jelly"),
        || switch!("A", shape: "block", motion: "jump"),
        || switch!("A", shape: "inset", motion: "roll"),
        || switch!("A", shape: "rocker", motion: "none"),
        || switch!("A", shape: "power", motion: "bounce"),
        || switch!("A", shape: "sky", motion: "slow"),
        || switch!("A", shape: "words", sides: ["A", "B"], off_color: "red"),
    ] {
        balanced(&page(view));
    }
}

#[test]
fn a_theme_group_brings_its_own_options() {
    let group = page(|| radios!("Theme", theme, segments));
    assert!(group.contains(" data-theme-switch=\""));
    assert_eq!(group.matches("type=\"radio\"").count(), 3);
    assert!(page(|| switch!("Dark", theme)).contains(" data-theme-switch=\""));
}

#[test]
fn a_switch_is_told_once_and_is_a_switch() {
    let mut hand = Hand::new(flip(|p| p.change = Some(kit::tick::ticker(|on| hear(on.to_string())))), false);
    hand.tick("", true);
    hand.tick("", true);
    hand.tick("", false);
    assert_eq!(heard(), ["true", "false"]);
    assert!(page(|| switch!("Wi-Fi", shape: "slim")).contains("role=\"switch\""));
}

#[test]
fn turning_off_can_ask_too() {
    let mut hand = Hand::new(flip(|p| p.confirm_off = Some("Links will stop.".into())), false);
    hand.tick("", true);
    assert!(hand.now && !hand.mind.asks);
    hand.tick("", false);
    assert!(hand.now && hand.mind.asks);
    hand.act(Act::No, false);
    assert!(hand.now && !hand.mind.asks);
    hand.tick("", false);
    hand.act(Act::Yes, false);
    assert!(!hand.now);
}

#[test]
fn a_switch_can_turn_itself_off() {
    let mut hand = Hand::new(flip(|p| p.off_after = Some(5.into())), false);
    let later = hand.tick("", true).later;
    let stamp = hand.mind.stamp;
    assert!(later.contains(&(5000, Act::Expire(stamp))));
    hand.act(Act::Expire(stamp), false);
    assert!(!hand.now);
}

#[test]
fn a_switch_without_a_label_is_named_by_its_words() {
    let named = page(|| switch!(sides: ["Annual", "Lifetime"]));
    assert!(named.contains("aria-label=\"Lifetime\""));
    let named = page(|| switch!(shape: "words", inside: ["Monthly", "Yearly"]));
    assert!(named.contains("aria-label=\"Yearly\""));
}
