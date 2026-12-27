#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::tick::css::{sheet, Wants};
use otttter_components::kit::tick::{group, one, Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Check, CheckGroup};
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

fn picks(list: &[&str]) -> Vec<String> {
    list.iter().map(|one| one.to_string()).collect()
}

fn list(set: impl FnOnce(&mut CheckGroup<()>)) -> group::Kit {
    let mut p = CheckGroup { options: Some(["A", "B", "C", "D"].into()), ..CheckGroup::default() };
    set(&mut p);
    group::Kit::new(p, "t").0
}

fn single(set: impl FnOnce(&mut Check<()>)) -> one::Kit {
    let mut p = Check { label: Some("One".into()), ..Check::default() };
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

    fn with(&mut self, act: Act, press: Press) -> Deeds<K::Value> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &act, &press);
        if let Some(value) = deeds.value.clone() {
            self.now = value;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn tick(&mut self, value: &str, on: bool) -> Deeds<K::Value> {
        self.with(Act::Tick(value.into()), Press { checked: on, ..Press::default() })
    }

    fn act(&mut self, act: Act, on: bool) -> Deeds<K::Value> {
        self.with(act, Press { checked: on, ..Press::default() })
    }
}

#[test]
fn old_uses_stay_small_and_new_ones_get_the_engine() {
    let light = page(|| check!("Terms", card, blue, lg, pill, required, hint: "Read it"));
    assert!(!light.contains("ot-ck"));
    assert!(light.contains("stroke-dashoffset"));
    let light = page(|| checkgroup!("Pick", options: ["A"], cards, disabled: true));
    assert!(!light.contains("ot-ck"));
    assert!(page(|| check!("Terms", chip)).contains("ot-ck"));
    assert!(page(|| checkgroup!("Pick", options: ["A"], all)).contains("ot-ck"));
}

#[test]
fn a_tick_is_told_once() {
    let mut hand = Hand::new(single(|p| p.change = Some(kit::tick::ticker(|on| hear(on.to_string())))), false);
    hand.tick("", true);
    hand.tick("", true);
    assert!(hand.now);
    hand.tick("", false);
    assert_eq!(heard(), ["true", "false"]);
}

#[test]
fn a_locked_box_goes_back_and_says_why() {
    let mut hand = Hand::new(single(|p| p.lock = Some("Ask an owner".into())), false);
    let deeds = hand.tick("", true);
    assert!(!hand.now && hand.mind.ghost(""));
    assert_eq!(hand.mind.note.as_deref(), Some("Ask an owner"));
    assert!(deeds.later.contains(&(170, Act::Settle)));
    hand.act(Act::Settle, false);
    assert!(!hand.mind.ghost(""));
}

#[test]
fn a_question_comes_before_the_tick() {
    let mut hand = Hand::new(single(|p| p.confirm = Some("Sure?".into())), false);
    hand.tick("", true);
    assert!(!hand.now && hand.mind.asks);
    hand.act(Act::No, false);
    assert!(!hand.now && !hand.mind.asks);
    hand.tick("", true);
    hand.act(Act::Yes, false);
    assert!(hand.now);
    hand.tick("", false);
    assert!(!hand.now && !hand.mind.asks);
}

#[test]
fn a_held_box_ticks_only_after_the_hold() {
    let mut hand = Hand::new(single(|p| p.hold = Some(800.into())), false);
    let deeds = hand.act(Act::Down(String::new()), false);
    assert_eq!(deeds.later, [(800, Act::Held(1))]);
    hand.act(Act::Up, false);
    hand.act(Act::Held(1), false);
    hand.tick("", true);
    assert!(!hand.now);
    let stamp = match hand.act(Act::Down(String::new()), false).later.pop() {
        Some((_, Act::Held(stamp))) => stamp,
        other => panic!("{other:?}"),
    };
    hand.act(Act::Held(stamp), false);
    assert!(hand.now);
    hand.act(Act::Up, false);
    hand.tick("", false);
    assert!(hand.now);
}

#[test]
fn a_tick_can_be_undone_and_can_run_out() {
    let mut hand = Hand::new(
        single(|p| {
            p.look.words.push("undo");
            p.off_after = Some(5.into());
        }),
        false,
    );
    let later = hand.tick("", true).later;
    let stamp = hand.mind.stamp;
    assert!(later.contains(&(6000, Act::Hush(stamp))) && later.contains(&(5000, Act::Expire(stamp))));
    hand.act(Act::Undo, false);
    assert!(!hand.now && hand.mind.undo.is_none());
    hand.act(Act::Expire(stamp), false);
    assert!(!hand.now);
    hand.tick("", true);
    let stamp = hand.mind.stamp;
    hand.act(Act::Expire(stamp), false);
    assert!(!hand.now);
}

#[test]
fn values_keep_the_order_of_the_options() {
    let mut hand = Hand::new(list(|_| {}), picks(&["C"]));
    hand.tick("A", true);
    assert_eq!(hand.now, ["A", "C"]);
}

#[test]
fn a_limit_stops_the_next_tick() {
    let mut hand = Hand::new(list(|p| p.max = Some(2.into())), picks(&["A", "B"]));
    hand.tick("C", true);
    assert_eq!(hand.now, ["A", "B"]);
    assert!(hand.mind.ghost("C"));
    assert_eq!(hand.mind.note.as_deref(), Some("You can choose up to 2"));
    hand.act(Act::Settle, false);
    hand.tick("A", false);
    assert_eq!(hand.now, ["B"]);
    assert_eq!(hand.mind.note, None);
}

#[test]
fn the_least_number_stays() {
    let mut hand = Hand::new(list(|p| p.min = Some(1.into())), picks(&["A", "B"]));
    hand.tick("A", false);
    hand.tick("B", false);
    assert_eq!(hand.now, ["B"]);
    hand.act(Act::Clear, false);
    assert_eq!(hand.now, ["B"]);
    assert_eq!(hand.mind.note.as_deref(), Some("Keep at least 1 choice"));
}

#[test]
fn select_all_leaves_out_what_cannot_move() {
    let mut hand = Hand::new(
        list(|p| {
            p.off = Some(["B"].into());
            p.fixed = Some(["D"].into());
            p.alone = Some(["C"].into());
        }),
        Vec::new(),
    );
    hand.act(Act::All, true);
    assert_eq!(hand.now, ["A", "D"]);
    assert!(hand.mind.ghosts.is_empty());
    hand.act(Act::All, false);
    assert_eq!(hand.now, ["D"]);
}

#[test]
fn a_lone_option_clears_the_rest() {
    let mut hand = Hand::new(list(|p| p.alone = Some(["D"].into())), picks(&["A", "B"]));
    hand.tick("D", true);
    assert_eq!(hand.now, ["D"]);
    hand.tick("B", true);
    assert_eq!(hand.now, ["B"]);
}

#[test]
fn shift_ticks_everything_between() {
    let mut hand = Hand::new(list(|_| {}), Vec::new());
    hand.tick("D", true);
    hand.with(Act::Tick("B".into()), Press { checked: true, shift: true, ..Press::default() });
    assert_eq!(hand.now, ["B", "C", "D"]);
}

#[test]
fn dragging_paints_and_the_click_after_it_does_nothing() {
    let mut hand = Hand::new(list(|p| p.look.words.push("paint")), Vec::new());
    hand.act(Act::Down("A".into()), false);
    for over in ["B", "C"] {
        hand.with(Act::Over(over.into()), Press { buttons: 1, ..Press::default() });
    }
    assert_eq!(hand.now, ["A", "B", "C"]);
    hand.tick("A", false);
    assert_eq!(hand.now, ["A", "B", "C"]);
    hand.with(Act::Over("D".into()), Press::default());
    assert_eq!(hand.now, ["A", "B", "C"]);
}

#[test]
fn a_fast_drag_fills_the_line_it_jumped_over() {
    let drag = |change: fn(&mut CheckGroup<()>), from: &str, to: &str| {
        let mut hand = Hand::new(list(change), Vec::new());
        hand.act(Act::Down(from.into()), false);
        hand.with(Act::Over(to.into()), Press { buttons: 1, ..Press::default() });
        hand.now
    };
    let six = |p: &mut CheckGroup<()>| p.options = Some(["1", "2", "3", "4", "5", "6"].into());
    assert_eq!(drag(six, "1", "4"), ["1", "2", "3", "4"]);
    assert_eq!(drag(six, "4", "2"), ["2", "3", "4"]);
    let grid = |p: &mut CheckGroup<()>| {
        p.options = Some(["1", "2", "3", "4", "5", "6"].into());
        p.columns = Some(3.into());
    };
    assert_eq!(drag(grid, "1", "4"), ["1", "4"]);
    let table = |p: &mut CheckGroup<()>| {
        p.options = Some(["A", "B", "C"].into());
        p.across = Some(["x", "y", "z"].into());
    };
    assert_eq!(drag(table, "A/x", "C/x"), ["A/x", "B/x", "C/x"]);
    assert_eq!(drag(table, "B/x", "B/z"), ["B/x", "B/y", "B/z"]);
    assert_eq!(drag(table, "A/x", "B/z"), ["A/x", "B/z"]);
}

#[test]
fn finished_and_added_options_stay_in_sight() {
    let kit = list(|p| {
        p.look.words.extend(["sink", "other"]);
        p.show = Some(2.into());
    });
    let hand = Hand::new(kit, picks(&["A"]));
    let drawn = page(|| checkgroup!("Pick", options: ["A", "B", "C", "D"], value: ["A"], sink, show: 2));
    let place = |name: &str| drawn.find(&format!("value=\"{name}\"")).unwrap_or_default();
    assert!(place("A") > place("C") && place("D") == 0);
    let mut hand = hand;
    hand.with(Act::Write, Press { value: "New".into(), ..Press::default() });
    hand.act(Act::Make, false);
    assert!(hand.mind.more);
}

#[test]
fn invert_clear_and_undo() {
    let mut hand = Hand::new(list(|p| p.look.words.push("undo")), picks(&["A"]));
    hand.act(Act::Invert, false);
    assert_eq!(hand.now, ["B", "C", "D"]);
    hand.act(Act::Clear, false);
    assert!(hand.now.is_empty());
    hand.act(Act::Undo, false);
    assert_eq!(hand.now, ["B", "C", "D"]);
    assert!(hand.mind.undo.is_none());
}

#[test]
fn ready_made_sets() {
    let mut hand = Hand::new(
        list(|p| {
            p.presets = Some([("Two", "B, D"), ("Every", "*")].into());
            p.fixed = Some(["A"].into());
        }),
        picks(&["C"]),
    );
    hand.act(Act::Preset(0), false);
    assert_eq!(hand.now, ["A", "B", "D"]);
    hand.act(Act::Preset(1), false);
    assert_eq!(hand.now, ["A", "B", "C", "D"]);
}

#[test]
fn a_tree_ticks_its_branches() {
    let kit = list(|p| {
        p.options = Some(["Fruit/Red/Apple", "Fruit/Pear", "Bread"].into());
        p.look.words.push("tree");
    });
    let mut hand = Hand::new(kit, Vec::new());
    hand.act(Act::Branch("Fruit".into()), true);
    assert_eq!(hand.now, ["Fruit/Red/Apple", "Fruit/Pear"]);
    hand.act(Act::Branch("Fruit/Red".into()), false);
    assert_eq!(hand.now, ["Fruit/Pear"]);
    let drawn = page(|| checkgroup!("Food", options: ["Fruit/Apple", "Fruit/Pear", "Bread"], tree, value: ["Fruit/Pear"]));
    assert_eq!(drawn.matches("aria-checked=\"mixed\"").count(), 1);
}

#[test]
fn a_table_ticks_rows_and_columns() {
    let kit = list(|p| {
        p.options = Some(["Orders", "Users"].into());
        p.across = Some(["Read", "Write"].into());
        p.off = Some(["Users/Write"].into());
    });
    let mut hand = Hand::new(kit, Vec::new());
    hand.act(Act::Column(0), true);
    assert_eq!(hand.now, ["Orders/Read", "Users/Read"]);
    hand.act(Act::Branch("Orders".into()), true);
    assert_eq!(hand.now, ["Orders/Read", "Orders/Write", "Users/Read"]);
    hand.act(Act::Column(1), false);
    assert_eq!(hand.now, ["Orders/Read", "Users/Read"]);
    let deeds = hand.with(Act::Arrow("Orders/Read".into()), Press { key: "ArrowDown".into(), ..Press::default() });
    assert_eq!(deeds.focus.as_deref(), Some("checkgroup-t-2"));
}

#[test]
fn an_own_answer_is_added_and_ticked() {
    let kit = list(|p| {
        p.other = Some("Another".into());
        p.made = Some(kit::entry::teller(hear));
    });
    let mut hand = Hand::new(kit, Vec::new());
    hand.with(Act::Write, Press { value: "Kiwi, b".into(), ..Press::default() });
    hand.with(Act::WriteKey, Press { key: "Enter".into(), ..Press::default() });
    assert_eq!(hand.now, ["B", "Kiwi"]);
    assert_eq!(heard(), ["Kiwi"]);
    assert!(hand.mind.writing.is_empty());
    hand.tick("Kiwi", false);
    assert_eq!(hand.now, ["B"]);
}

#[test]
fn ticks_out_of_sight_are_still_sent() {
    let drawn = page(|| checkgroup!("Pick", options: ["A", "B", "C"], value: ["B", "C"], show: 1, name: "pick", fixed: ["A"]));
    let hidden = Page::parse(&drawn).all().filter(|(_, one)| one.attr("type") == Some("hidden")).filter_map(|(_, one)| one.attr("value").map(str::to_string)).collect::<Vec<_>>();
    assert_eq!(hidden, ["A", "B", "C"]);
    let none = page(|| checkgroup!("Pick", options: ["A", "B"], value: ["B"], show: 1, disabled));
    assert!(!none.contains("type=\"hidden\""));
}

#[test]
fn a_locked_group_does_not_move() {
    let mut hand = Hand::new(list(|p| p.lock = Some("Plan is full".into())), picks(&["A"]));
    for act in [Act::All, Act::Clear, Act::Invert, Act::Tick("B".into())] {
        hand.act(act, true);
        assert_eq!(hand.now, ["A"]);
    }
    assert_eq!(hand.mind.note.as_deref(), Some("Plan is full"));
}

#[test]
fn a_locked_group_refuses_its_shortcuts_and_painting() {
    let kit = list(|p| {
        p.look.words.push("readonly");
        p.look.words.push("paint");
        p.presets = Some([("Two", "B, D")].into());
    });
    let mut hand = Hand::new(kit, picks(&["A"]));
    hand.act(Act::Place(1), true);
    hand.act(Act::Preset(0), true);
    hand.act(Act::Down("B".into()), false);
    hand.with(Act::Over("C".into()), Press { buttons: 1, ..Press::default() });
    assert_eq!(hand.now, ["A"]);
}

#[test]
fn prices_add_up() {
    let drawn = page(|| checkgroup!("Extras", options: ["A", "B", "C"], prices: [12.0, 8.5, 1200.0], value: ["A", "C"], total: "Total"));
    assert!(drawn.contains("$1,212"));
    assert!(drawn.contains("$8.50"));
    let after = page(|| checkgroup!("Parts", options: ["A"], prices: [3.0], unit: " kg", value: ["A"], total: "Weight"));
    assert!(after.contains("3\u{a0}kg"));
}

#[test]
fn a_required_group_blocks_the_form_until_enough_are_ticked() {
    let count = |page: String| Page::parse(&page).all().filter(|(_, one)| one.attr("required").is_some()).count();
    assert_eq!(count(page(|| checkgroup!("Pick", options: ["A", "B"], required))), 1);
    assert_eq!(count(page(|| checkgroup!("Pick", options: ["A", "B"], required, value: ["A"]))), 0);
    assert_eq!(count(page(|| checkgroup!("Pick", options: ["A", "B", "C"], required, min: 2, value: ["A"]))), 1);
}

#[test]
fn a_saved_list_comes_back() {
    let kit = list(|_| {});
    let kept = picks(&["A", "C"]);
    let mut mind = Mind::default();
    assert_eq!(kit.load(&mut mind, &kit.save(&Mind::default(), &kept)), kept);
    assert_eq!(kit.load(&mut mind, ""), Vec::<String>::new());
}

#[test]
fn a_to_do_starts_open_and_is_remembered() {
    let kit = || {
        list(|p| {
            p.look.words.push("strike");
            p.other = Some("Add".into());
        })
    };
    let mut hand = Hand::new(kit(), picks(&["A"]));
    for text in ["Figs", "a"] {
        hand.with(Act::Write, Press { value: text.into(), ..Press::default() });
        hand.act(Act::Make, false);
    }
    assert_eq!(hand.now, Vec::<String>::new());
    assert_eq!(hand.mind.made, ["Figs"]);
    hand.tick("B", true);
    let saved = kit().save(&hand.mind, &hand.now);
    let mut fresh = Mind::default();
    assert_eq!(kit().load(&mut fresh, &saved), ["B"]);
    assert_eq!(fresh.made, ["Figs"]);
}

#[test]
fn only_what_is_used_is_styled() {
    let plain = sheet(&Wants::new(&Look::default(), None));
    assert!(plain.len() < 9_000, "{}", plain.len());
    for word in ["ot-ck-grid", "data-skin~=neon", "ot-ck-burst", "ot-ck-ask", "data-as=tile"] {
        assert!(!plain.contains(word), "{word}");
    }
    let all = [
        page(|| check!("A", neon, burst, motion: "jelly")),
        page(|| checkgroup!("A", options: ["A/B"], tree, tiles)),
        page(|| checkgroup!("A", options: ["A"], across: ["B"])),
    ];
    for page in all {
        let css = page.split("<style>").nth(1).and_then(|rest| rest.split("</style>").next()).unwrap_or_default();
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
}
