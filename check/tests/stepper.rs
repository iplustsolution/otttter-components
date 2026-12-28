#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::sect::{bell, judge, runner};
use otttter_components::kit::stepper::words::word;
use otttter_components::kit::stepper::{Deed, Kit, StepWord};
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Steps;
use otttter_components::{icons, stepitem, steps, StepItem, StepItems, StepState};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: String) {
    HEARD.with(|all| all.borrow_mut().push(text));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["%DONE", "%HERE", "%FULL", "%NARROW", "%ROLL", "%WIDE"] {
            assert!(!css.contains(token), "{token}");
        }
    }
    assert!(!page.contains(" style="), "{page}");
    page
}

fn states(page: &str) -> Vec<String> {
    page.split("class=\"ot-wz-step\"").skip(1).filter_map(|rest| rest.split("data-state=\"").nth(1)).filter_map(|rest| rest.split('"').next()).map(str::to_string).collect()
}

fn kit(items: Vec<StepItem>, words: &[&'static str], change: impl FnOnce(&mut Steps<()>)) -> Kit {
    let mut steps = Steps::<()> { items: Some(StepItems::from(items)), ..Default::default() };
    steps.look.words.extend(words);
    change(&mut steps);
    Kit::new(steps, "t").0
}

fn four() -> Vec<StepItem> {
    ["One", "Two", "Three", "Four"].into_iter().map(stepitem).collect()
}

fn go(kit: &Kit, mind: &mut Mind, at: &mut usize, deed: Deed) -> Deeds<usize> {
    let mut deeds = kit.act(mind, at, &Act::Steps(deed), &Press::default());
    if let Some(value) = deeds.value {
        *at = value;
    }
    for call in std::mem::take(&mut deeds.calls) {
        call();
    }
    deeds
}

fn rested(kit: &Kit, mind: &mut Mind, at: &mut usize, deeds: Deeds<usize>) {
    for (_, act) in deeds.later {
        kit.act(mind, at, &act, &Press::default());
    }
}

#[test]
fn old_calls_keep_their_meaning() {
    let shown = page(|| steps!(items: ["Cart", "Shipping", "Pay"], notes: ["Two things", ""], current: 1));
    assert_eq!(states(&shown), ["done", "now", "next"]);
    assert_eq!(shown.matches("aria-current=\"step\"").count(), 1);
    assert!(shown.contains("Two things") && shown.contains("aria-label=\"Progress\""));
    assert!(!shown.contains("<button"));
    let done = page(|| steps!(items: ["Cart", "Pay"], current: 2, dots, vertical));
    assert_eq!(states(&done), ["done", "done"]);
    let bound = page(|| {
        let step = state(1usize);
        steps!(items: ["Cart", "Pay"], bind: step, primary)
    });
    assert_eq!(states(&bound), ["done", "now"]);
}

#[test]
fn states_come_from_items_and_lists() {
    let shown = page(|| steps!(items: [stepitem("A").done(), stepitem("B").error("Broken"), stepitem("C")]));
    assert_eq!(states(&shown), ["done", "error", "next"]);
    assert!(shown.contains("Broken"));
    let listed = page(|| steps!(items: ["A", "B", "C", "D"], states: ["done", "skipped", "loading"]));
    assert_eq!(states(&listed), ["done", "skipped", "loading", "next"]);
    assert_eq!(StepState::named(" Completed "), Some(StepState::Done));
    assert_eq!(StepState::named("nonsense"), None);
}

#[test]
fn strange_numbers_are_harmless() {
    let far = page(|| steps!(items: ["A", "B"], current: 99));
    assert_eq!(states(&far), ["done", "done"]);
    let below = page(|| steps!(items: ["A", "B"], current: -4));
    assert_eq!(states(&below), ["now", "next"]);
    let none = page(|| steps!(items: Vec::<String>::new(), current: 1));
    assert!(states(&none).is_empty());
    page(|| steps!(wizard, items: Vec::<String>::new()));
    page(|| steps!(ring, percent, items: Vec::<String>::new()));
    assert_eq!(stepitem("A").progress(f64::NAN).progress, None);
    assert_eq!(stepitem("A").progress(400).progress, Some(100.0));
}

#[test]
fn links_are_checked_and_the_address_leads() {
    let bad = page(|| steps!(items: [stepitem("A").href("javascript:alert(1)"), stepitem("B").href("data:text/html,x")], current: 0));
    assert!(!bad.contains("javascript") && !bad.contains("<a "));
    let led = page(|| steps!(items: [stepitem("A").href("/new"), stepitem("B").href("/new/team"), stepitem("C").href("/new/pay")], path: "/new/team/edit?x=1"));
    assert_eq!(states(&led), ["done", "now", "next"]);
    let sought = page(|| steps!(items: [stepitem("A").href("/new"), stepitem("B").href("/new/team")]));
    assert_eq!(sought.matches("data-seek=\"true\"").count(), 2);
    assert!(!sought.contains("aria-current=\"step\""));
}

#[test]
fn text_stays_text() {
    let shown = page(|| steps!(items: [stepitem("<img src=x>").text("<b>x</b>").badge("<i>")], title: "<script>", error: "<u>"));
    for tag in ["<img", "<b>x", "<script", "<u>"] {
        assert!(!shown.contains(tag), "{tag}");
    }
}

#[test]
fn every_layout_is_sound() {
    for view in [
        (|| steps!(items: ["A", "B", "C"], current: 1, inline, count)) as fn() -> Node,
        || steps!(items: ["A", "B", "C"], current: 1, bar, percent),
        || steps!(items: ["A", "B", "C"], current: 1, arrows, violet),
        || steps!(items: ["A", "B", "C"], current: 1, cards, neon),
        || steps!(items: ["A", "B", "C"], current: 1, scroll),
        || steps!(items: ["A", "B", "C"], current: 1, phone: "ring"),
        || steps!(items: ["A", "B", "C"], current: 1, phone: "vertical", carrier: icons::truck()),
        || steps!(items: ["A", "B", "C", "D", "E", "F"], current: 1),
    ] {
        assert_eq!(states(&page(view))[..3], ["done", "now", "next"]);
    }
    let ring = page(|| steps!(items: ["A", "B", "C"], current: 1, ring));
    assert!(ring.contains("role=\"progressbar\"") && ring.contains("aria-valuenow=\"1\"") && !ring.contains("<ol"));
}

#[test]
fn small_steps_and_minutes() {
    let shown = page(|| steps!(vertical, current: 1, items: [stepitem("A").steps(["a1"]).minutes(5), stepitem("B").steps(["b1", "b2", "b3"]).steps_at(1).minutes(1.5)]));
    assert_eq!(shown.matches("class=\"ot-wz-sub\"").count(), 3);
    assert!(shown.contains(&word(None, StepWord::Left).replace("{n}", "2")));
    let all = page(|| steps!(vertical, unfold, current: 1, items: [stepitem("A").steps(["a1"]), stepitem("B").steps(["b1", "b2"])]));
    assert_eq!(all.matches("class=\"ot-wz-sub\"").count(), 3);
}

#[test]
fn a_wizard_shows_one_panel() {
    let shown = page(|| steps!(wizard, id: "w", items: [stepitem("A").body(p!["First"]), stepitem("B").body(p!["Second"])]));
    assert_eq!(shown.matches("class=\"ot-wz-panel\"").count(), 2);
    assert_eq!(shown.matches(" hidden=\"\"").count(), 1);
    assert!(shown.contains("id=\"w-next\"") && !shown.contains(word(None, StepWord::Back)));
    let ended = page(|| steps!(wizard, id: "w", current: 1, items: ["A"], again, thanks: p!["Welcome"]));
    assert!(ended.contains("Welcome") && ended.contains("id=\"w-end\"") && !ended.contains("id=\"w-next\""));
}

#[test]
fn right_to_left() {
    let shown = page(|| steps!(items: ["A", "B"], current: 1, lang: "ar"));
    assert!(shown.contains("dir=\"rtl\"") && shown.contains(word(Some("ar"), StepWord::Progress)));
    assert_ne!(word(Some("de"), StepWord::Next), word(None, StepWord::Next));
    assert_eq!(word(Some("xx"), StepWord::Next), word(None, StepWord::Next));
}

#[test]
fn next_goes_on_once_and_finishes_once() {
    let kit = kit(four(), &["wizard"], |steps| {
        steps.change = Some(bell(|at| hear(format!("change {at}"))));
        steps.onnext = Some(bell(|at| hear(format!("next {at}"))));
        steps.onfinish = Some(runner(|| hear("finish".into())));
    });
    let (mut mind, mut at) = (Mind::default(), 0);
    let first = go(&kit, &mut mind, &mut at, Deed::Next);
    assert_eq!(first.focus.as_deref(), Some("steps-t-next"));
    assert!(go(&kit, &mut mind, &mut at, Deed::Next).value.is_none());
    assert_eq!((at, heard()), (1, vec!["next 0".to_string(), "change 1".to_string()]));
    rested(&kit, &mut mind, &mut at, first);
    for _ in 0..3 {
        let deeds = go(&kit, &mut mind, &mut at, Deed::Next);
        rested(&kit, &mut mind, &mut at, deeds);
    }
    assert_eq!(at, 4);
    assert!(go(&kit, &mut mind, &mut at, Deed::Next).value.is_none());
    assert_eq!(heard().iter().filter(|told| *told == "finish").count(), 1);
}

#[test]
fn the_check_holds_people_back() {
    let kit = kit(four(), &["wizard", "clickable"], |steps| steps.check = Some(judge(|step| if step == 0 { "Write a name" } else { "" })));
    let (mut mind, mut at) = (Mind::default(), 0);
    go(&kit, &mut mind, &mut at, Deed::Next);
    assert_eq!((at, mind.shakes), (0, 1));
    assert_eq!(kit.why(&mind, 0).as_deref(), Some("Write a name"));
    go(&kit, &mut mind, &mut at, Deed::Go(1));
    assert_eq!((at, mind.shakes), (0, 2));
}

#[test]
fn a_step_that_is_not_ready() {
    let mut items = four();
    items[0] = stepitem("One").ready(false);
    let closed = kit(items.clone(), &["wizard"], |_| {});
    let (mut mind, mut at) = (Mind::default(), 0);
    go(&closed, &mut mind, &mut at, Deed::Next);
    assert_eq!(at, 0);
    assert!(closed.why(&mind, 0).is_some());
    items[0] = stepitem("One").ready(true);
    let open = kit(items, &["wizard"], |_| {});
    assert!(open.why(&mind, 0).is_none());
    go(&open, &mut mind, &mut at, Deed::Next);
    assert_eq!(at, 1);
}

#[test]
fn linear_opens_step_by_step() {
    let strict = kit(four(), &["linear"], |_| {});
    let (mut mind, mut at) = (Mind::default(), 0);
    go(&strict, &mut mind, &mut at, Deed::Go(2));
    assert_eq!(at, 0);
    go(&strict, &mut mind, &mut at, Deed::Go(1));
    go(&strict, &mut mind, &mut at, Deed::Go(2));
    go(&strict, &mut mind, &mut at, Deed::Go(0));
    go(&strict, &mut mind, &mut at, Deed::Go(2));
    assert_eq!(at, 2);
    let free = kit(four(), &["clickable"], |_| {});
    let (mut mind, mut at) = (Mind::default(), 0);
    go(&free, &mut mind, &mut at, Deed::Go(3));
    go(&free, &mut mind, &mut at, Deed::Go(99));
    assert_eq!(at, 3);
}

#[test]
fn skipping_only_where_allowed() {
    let mut items = four();
    items[1] = stepitem("Two").optional();
    items[2] = stepitem("Three").disabled(true);
    let kit = kit(items, &["wizard"], |steps| steps.onskip = Some(bell(|at| hear(format!("skip {at}")))));
    let (mut mind, mut at) = (Mind::default(), 0);
    go(&kit, &mut mind, &mut at, Deed::Skip);
    assert_eq!(at, 0);
    let deeds = go(&kit, &mut mind, &mut at, Deed::Next);
    rested(&kit, &mut mind, &mut at, deeds);
    go(&kit, &mut mind, &mut at, Deed::Skip);
    assert_eq!((at, heard()), (3, vec!["skip 1".to_string()]));
    assert_eq!(kit.flight.state(1, 3, &mind.steps), StepState::Skipped);
    go(&kit, &mut mind, &mut at, Deed::Back);
    assert_eq!(at, 1);
}

#[test]
fn waiting_leaves_the_step_to_the_page() {
    let kit = kit(four(), &["wizard", "wait"], |steps| steps.onnext = Some(bell(|at| hear(format!("next {at}")))));
    let (mut mind, mut at) = (Mind::default(), 0);
    go(&kit, &mut mind, &mut at, Deed::Next);
    go(&kit, &mut mind, &mut at, Deed::Next);
    assert_eq!((at, heard()), (0, vec!["next 0".to_string()]));
    let busy = self::kit(four(), &["wizard", "loading"], |_| {});
    go(&busy, &mut Mind::default(), &mut at, Deed::Next);
    go(&busy, &mut Mind::default(), &mut at, Deed::Back);
    assert_eq!(at, 0);
}

#[test]
fn arrows_move_the_focus() {
    let plain = kit(four(), &["clickable"], |_| {});
    let arabic = kit(four(), &["clickable"], |steps| steps.lang = Some("ar".into()));
    let right = Press { key: "ArrowRight".into(), ..Press::default() };
    let focus = |kit: &Kit, at: usize| kit.act(&mut Mind::default(), &0, &Act::Steps(Deed::Key(at)), &right).focus;
    assert_eq!(focus(&plain, 1).as_deref(), Some("steps-t-h2"));
    assert_eq!(focus(&arabic, 1).as_deref(), Some("steps-t-h0"));
    assert_eq!(focus(&plain, 3), None);
}

#[test]
fn memory_comes_back_whole_or_not_at_all() {
    let kit = kit(four(), &["wizard"], |steps| steps.remember = Some("x".into()));
    let mut mind = Mind::default();
    mind.steps.seen = 3;
    mind.steps.skipped = vec![1];
    let saved = kit.save(&mind, &2);
    let mut fresh = Mind::default();
    assert_eq!(kit.load(&mut fresh, &saved), 2);
    assert_eq!(fresh.steps, mind.steps);
    for junk in ["", "|||", "x|y|z", "99999999999999999999999|1|1"] {
        assert_eq!(kit.load(&mut Mind::default(), junk), 0, "{junk}");
    }
    let mut mind = Mind::default();
    assert_eq!(kit.load(&mut mind, "80|80|1,80"), 4);
    assert_eq!((mind.steps.seen, mind.steps.skipped), (4, vec![1]));
}

#[test]
fn starting_over_forgets() {
    let kit = kit(four(), &["wizard", "again"], |_| {});
    let (mut mind, mut at) = (Mind::default(), 4);
    mind.steps.seen = 4;
    mind.steps.skipped = vec![1];
    go(&kit, &mut mind, &mut at, Deed::Again);
    assert_eq!((at, mind.steps.seen, mind.steps.skipped.len()), (0, 0, 0));
}
