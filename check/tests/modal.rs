#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::modal::draw::{caps, measure};
use otttter_components::kit::modal::live::{Bound, Deed, Gate, Kit, Mood, Out, Placed, Poke};
use otttter_components::kit::modal::words::{counts, say};
use otttter_components::kit::modal::{ended, stepped};
use otttter_components::kit::sect::runner;
use otttter_components::{btn, close, confirm, drawer, field, icons, modal, modalstep, pop, ModalEnd};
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
        for token in ["REACH", "SPRING", "CALM", "OUT", "ot-mlON"] {
            assert!(!css.contains(token), "{token} left over");
        }
    }
    assert!(!page.contains(" style=\""));
    page
}

fn bare(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style>") {
        out += before;
        rest = after.split_once("</style>").map_or("", |(_, rest)| rest);
    }
    out + rest
}

fn run(kit: &Kit, mood: &mut Mood, deed: Deed, now: f64) -> Out {
    let mut out = kit.act(mood, &deed, &Poke { now, ..Poke::default() });
    for call in out.calls.drain(..) {
        call();
    }
    out
}

fn kit() -> Kit {
    Kit { id: "m".into(), focus: "m".into(), back: Some("m-trigger".into()), onclose: Some(ended(hear)), onconfirm: Some(runner(|| hear("sure"))), onstep: Some(stepped(hear)), ..Kit::default() }
}

fn opened(kit: &Kit) -> Mood {
    let mut mood = Mood::default();
    run(kit, &mut mood, Deed::Shown, 1000.0);
    heard();
    mood
}

fn light(hex: u32) -> f64 {
    let part = |shift: u32| {
        let value = f64::from((hex >> shift) & 255) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
}

fn contrast(one: u32, two: u32) -> f64 {
    let (one, two) = (light(one) + 0.05, light(two) + 0.05);
    if one > two { one / two } else { two / one }
}

#[test]
fn a_plain_modal_works_without_the_browser_starting() {
    let html = bare(&page(|| modal!("Invite people", id: "invite", trigger: "Invite", p!["Hello"], no: "Cancel", yes: "Send")));
    assert!(html.contains("popover=\"auto\"") && html.contains("popovertarget=\"invite\"") && html.contains("id=\"invite-trigger\""), "{html}");
    assert_eq!(html.matches("popovertargetaction=\"hide\"").count(), 5, "{html}");
    assert!(!html.contains("data-ml-bell"));
    assert!(html.len() < 5200, "{}", html.len());
}

#[test]
fn the_old_words_still_work() {
    let html = bare(&page(|| {
        modal!("Night", trigger: btn!("Open"), full, center, top, blur, persistent, no_close, text: "Dark", icon: icons::mail(), class: "backdrop:bg-black", trigger_class: "a1", panel_class: "bg-stone-950", header_class: "a2", title_class: "a3", body_class: "a4", footer_class: "a5", p!["x"], footer: close!("Done", onclick: move || {}), "data-mine": "1")
    }));
    for word in ["bg-stone-950", "a2", "a3", "a4", "a5", "backdrop:bg-black", "data-mine=\"1\"", "data-ml-own", "popover=\"manual\"", "Done"] {
        assert!(html.contains(word), "{word}\n{html}");
    }
    assert!(!html.contains("ot-ml-x"));
}

#[test]
fn a_close_button_inside_finds_its_modal_and_an_aimed_one_keeps_its_own() {
    let html = bare(&page(|| Node::from(vec![modal!("One", id: "one", trigger: "One", close!("Shut"), close!("Other", of: "two")), modal!("Two", id: "two", trigger: "Two")])));
    let shut = html.split("Shut").next().and_then(|before| before.rsplit("<button").next()).unwrap_or_default().to_string();
    let other = html.split("Other").next().and_then(|before| before.rsplit("<button").next()).unwrap_or_default().to_string();
    assert!(shut.contains("popovertarget=\"one\""), "{shut}");
    assert!(other.contains("popovertarget=\"two\"") && !other.contains("\"one\""), "{other}");
}

#[test]
fn a_close_button_works_inside_the_other_overlays() {
    let html = bare(&page(|| Node::from(vec![pop!(id: "p-one", trigger: "Pop", close!("Shut")), drawer!("Side", id: "d-one", trigger: "Drawer", close!(x)), confirm!("Sure?", id: "c-one", trigger: "Ask", footer: close!("Save", onclick: move || {}))])));
    for (id, word) in [("p-one", "Shut</button>"), ("d-one", "aria-label=\"Close\""), ("c-one", "Save</button>")] {
        let found = html.split("<button").any(|button| button.contains(word) && button.contains(&format!("popovertarget=\"{id}\"")) && button.contains("popovertargetaction=\"hide\""));
        assert!(found, "{id}\n{html}");
    }
}

#[test]
fn an_outer_modal_leaves_escape_to_one_that_holds() {
    let html = bare(&page(|| modal!("Outer", id: "out", trigger: "Outer", onclose: move |_| {}, modal!("Inner", trigger: "Inner", persistent, yes: "Ok"))));
    let outer = html.split("id=\"out\"").nth(1).and_then(|rest| rest.split('>').next()).unwrap_or_default().to_string();
    assert!(outer.contains("popover=\"manual\""), "{outer}");
}

#[test]
fn every_word_and_setting_draws_a_sound_page() {
    page(|| {
        Node::from(vec![
            modal!("Team", trigger: "Start", steps: [modalstep("Name").body(field!("Team")).ready(false).why("Say it"), modalstep("Rest").text("More").yes("Make")], yes: "Go", at: state(1)),
            modal!("Work", trigger: "Work", busy: true, error: "It broke", done: false, yes: "Save", yes_keys: "mod+enter"),
            modal!("Done", trigger: "Done", done: true, done_text: "Sent", yes: "Send"),
            modal!("Session", trigger: "Session", expires: 60, onexpire: move || {}, yes: "Stay"),
            modal!("Rules", trigger: "Rules", read, p!["Long"], yes: "Agree"),
            modal!("Art", framed, art: "mesh", centered, badge: "New", eyebrow: "Two", hints: ["↵ Go"], note: "Note"),
            modal!("Plan", trigger: "Plan", tabs: ["A", "B"], p!["a"], p!["b"], aside: p!["side"], wide, corner, expand, resize, drag, swipe, back),
            modal!("Skins", trigger: "Skins", clay, remember: "k", width: "30rem", other: "Later", yes: "Ok", yes_href: "/ok", yes_icon: icons::mail()),
        ])
    });
}

#[test]
fn unsafe_addresses_are_refused() {
    for address in ["javascript:alert(1)", " JaVaScRiPt:alert(1)", "java\u{0}script:alert(1)", "data:text/html,x", "vbscript:x"] {
        thread_local!(static BAD: RefCell<String> = const { RefCell::new(String::new()) });
        BAD.with(|bad| *bad.borrow_mut() = address.into());
        let html = otttter_reactivity::Scope::new().render(|| { let bad = BAD.with(|bad| bad.borrow().clone()); modal!("Go", trigger: "Go", yes: "Go", yes_href: bad.clone(), image: bad.clone(), video: "/a.mp4", poster: bad) }).to_string();
        let html = bare(&html).to_lowercase();
        assert!(!html.contains("alert(1)") && !html.contains("text/html") && !html.contains("vbscript"), "{address}");
    }
}

#[test]
fn text_is_text() {
    let html = bare(&page(|| modal!("<img src=x onerror=alert(1)>", trigger: "Go", text: "<script>", error: "<b>", yes: "<i>")));
    assert!(!html.contains("<img") && !html.contains("<script") && !html.contains("<b>&"), "{html}");
}

#[test]
fn yes_runs_once_for_two_fast_clicks() {
    let kit = Kit { stays: true, ..kit() };
    let mut mood = opened(&kit);
    assert!(run(&kit, &mut mood, Deed::Yes, 5000.0).sure);
    assert!(!run(&kit, &mut mood, Deed::Yes, 5120.0).sure);
    assert!(mood.open);
    assert_eq!(heard(), ["sure"]);
    assert!(run(&kit, &mut mood, Deed::Yes, 6000.0).sure);
    heard();
}

#[test]
fn yes_closes_and_gives_the_cursor_back() {
    let kit = kit();
    let mut mood = opened(&kit);
    let out = run(&kit, &mut mood, Deed::Yes, 5000.0);
    assert!(!mood.open && mood.flip);
    assert_eq!(out.focus.as_deref(), Some("m-trigger"));
    assert_eq!(heard(), ["sure", "yes"]);
    run(&kit, &mut mood, Deed::Hidden, 5010.0);
    assert!(heard().is_empty());
}

#[test]
fn a_guard_asks_and_only_its_own_button_throws_work_away() {
    let kit = Kit { guard: true, guarded: true, ..kit() };
    for end in [ModalEnd::Close, ModalEnd::No, ModalEnd::Outside, ModalEnd::Escape, ModalEnd::Swipe] {
        let mut mood = opened(&kit);
        let out = run(&kit, &mut mood, Deed::Leave(end), 2000.0);
        assert!(mood.open && mood.asks == Some(end));
        assert_eq!(out.focus.as_deref(), Some("m-stay"));
        run(&kit, &mut mood, Deed::Stay, 2100.0);
        assert!(mood.open && mood.asks.is_none() && heard().is_empty());
        run(&kit, &mut mood, Deed::Leave(end), 2200.0);
        run(&kit, &mut mood, Deed::Drop, 2300.0);
        assert!(!mood.open);
        assert_eq!(heard(), [end.name()]);
        run(&kit, &mut mood, Deed::Settle, 2700.0);
        assert!(mood.asks.is_none());
    }
}

#[test]
fn busy_holds_the_modal_shut_against_every_way_out() {
    let kit = Kit { works: true, busy: true, ..kit() };
    assert!(kit.manual());
    let mut mood = opened(&kit);
    for end in [ModalEnd::Close, ModalEnd::No, ModalEnd::Outside, ModalEnd::Escape, ModalEnd::Swipe] {
        run(&kit, &mut mood, Deed::Leave(end), 2000.0);
    }
    assert!(!run(&kit, &mut mood, Deed::Yes, 3000.0).sure);
    assert!(mood.open && heard().is_empty());
}

#[test]
fn persistent_lets_buttons_close_but_not_a_stray_click() {
    let kit = Kit { persistent: true, ..kit() };
    let mut mood = opened(&kit);
    run(&kit, &mut mood, Deed::Leave(ModalEnd::Outside), 2000.0);
    run(&kit, &mut mood, Deed::Leave(ModalEnd::Escape), 2000.0);
    assert!(mood.open);
    run(&kit, &mut mood, Deed::Leave(ModalEnd::Close), 2000.0);
    assert!(!mood.open);
    heard();
}

#[test]
fn escape_closes_only_the_top_one() {
    let kit = Kit { persistent: false, guard: true, ..kit() };
    let mut mood = opened(&kit);
    run(&kit, &mut mood, Deed::Nest(true), 2000.0);
    let key = Poke { key: "Escape".into(), ..Poke::default() };
    kit.act(&mut mood, &Deed::Key, &key);
    assert!(mood.open);
    run(&kit, &mut mood, Deed::Nest(false), 2100.0);
    kit.act(&mut mood, &Deed::Key, &key);
    assert!(!mood.open);
}

#[test]
fn steps_stop_at_a_gate_and_never_leave_the_list() {
    let gates = vec![Gate { ready: true, ..Gate::default() }, Gate { ready: false, why: Some("Add one".into()), focus: Some("who".into()) }, Gate { ready: true, ..Gate::default() }];
    let kit = Kit { gates, ..kit() };
    let mut mood = opened(&kit);
    run(&kit, &mut mood, Deed::Yes, 2000.0);
    assert_eq!(mood.at, 1);
    run(&kit, &mut mood, Deed::Yes, 2050.0);
    assert!(mood.why.is_none());
    let out = run(&kit, &mut mood, Deed::Yes, 3000.0);
    assert_eq!((mood.at, mood.why.as_deref(), out.focus.as_deref()), (1, Some("Add one"), Some("who")));
    run(&kit, &mut mood, Deed::Go(2), 4000.0);
    assert_eq!(mood.at, 1);
    run(&kit, &mut mood, Deed::Go(99), 4000.0);
    assert_eq!(mood.at, 1);
    run(&kit, &mut mood, Deed::Back, 5000.0);
    run(&kit, &mut mood, Deed::Back, 6000.0);
    assert_eq!(mood.at, 0);
    assert_eq!(heard(), ["1", "0"]);
}

#[test]
fn closing_by_hand_keeps_the_step_and_finishing_starts_again() {
    let kit = Kit { gates: vec![Gate { ready: true, ..Gate::default() }, Gate { ready: true, ..Gate::default() }], ..kit() };
    let mut mood = opened(&kit);
    run(&kit, &mut mood, Deed::Yes, 2000.0);
    run(&kit, &mut mood, Deed::Hidden, 3000.0);
    run(&kit, &mut mood, Deed::Settle, 3400.0);
    run(&kit, &mut mood, Deed::Shown, 4000.0);
    assert_eq!(mood.at, 1);
    run(&kit, &mut mood, Deed::Yes, 5000.0);
    run(&kit, &mut mood, Deed::Settle, 5400.0);
    run(&kit, &mut mood, Deed::Flip, 5400.0);
    run(&kit, &mut mood, Deed::Shown, 6000.0);
    assert_eq!(mood.at, 0);
    heard();
}

#[test]
fn a_step_kept_by_the_app_wins() {
    let kit = Kit { gates: vec![Gate { ready: true, ..Gate::default() }, Gate { ready: true, ..Gate::default() }], placed: Some(Placed { at: 40, set: Rc::new(|to| hear(format!("set {to}"))) }), ..kit() };
    let mut mood = opened(&kit);
    assert_eq!(kit.at(&mood), 1);
    run(&kit, &mut mood, Deed::Back, 2000.0);
    assert_eq!(heard(), ["set 0", "0"]);
}

#[test]
fn the_countdown_closes_once_and_an_old_one_is_ignored() {
    let kit = Kit { expires: Some(3.0), onexpire: Some(runner(|| hear("late"))), ..kit() };
    let mut mood = opened(&kit);
    let first = mood.round;
    run(&kit, &mut mood, Deed::Tick(first), 2500.0);
    assert_eq!(mood.left, Some(2));
    run(&kit, &mut mood, Deed::Tick(first), 4000.0);
    assert_eq!(heard(), ["late", "time"]);
    run(&kit, &mut mood, Deed::Flip, 4060.0);
    run(&kit, &mut mood, Deed::Shown, 9000.0);
    run(&kit, &mut mood, Deed::Tick(first), 90_000.0);
    assert!(mood.open && heard().is_empty());
}

#[test]
fn a_bound_modal_follows_the_app_and_respects_do_not_show_again() {
    let bound = || Some(Bound { on: true, set: Rc::new(|on| hear(format!("open {on}"))) });
    let kit = Kit { bound: bound(), remember: Some("tip".into()), ..kit() };
    let mut mood = Mood::default();
    let out = run(&kit, &mut mood, Deed::Wake(None, true), 1000.0);
    assert!(mood.open && mood.apple);
    assert_eq!(out.focus.as_deref(), Some("m"));
    mood.hush = true;
    let out = run(&kit, &mut mood, Deed::Leave(ModalEnd::Close), 2000.0);
    assert_eq!(out.keep, Some(("tip".to_string(), "1".to_string())));
    assert_eq!(heard(), ["open false", "close"]);
    let mut later = Mood::default();
    run(&kit, &mut later, Deed::Wake(Some("1".into()), false), 1000.0);
    assert!(!later.open);
    assert_eq!(heard(), ["open false"]);
}

#[test]
fn a_flick_down_closes_and_a_small_pull_does_not() {
    let kit = kit();
    let mut mood = opened(&kit);
    kit.act(&mut mood, &Deed::Scroll, &Poke { scroll: -20.0, ..Poke::default() });
    run(&kit, &mut mood, Deed::Rest, 2000.0);
    assert!(mood.open);
    kit.act(&mut mood, &Deed::Scroll, &Poke { scroll: -300.0, ..Poke::default() });
    run(&kit, &mut mood, Deed::Rest, 3000.0);
    assert!(!mood.open);
    assert_eq!(heard(), ["swipe"]);
}

#[test]
fn terms_must_be_read_first() {
    let kit = Kit { read: true, ..kit() };
    let mut mood = opened(&kit);
    assert!(!run(&kit, &mut mood, Deed::Yes, 2000.0).sure);
    run(&kit, &mut mood, Deed::Read, 2500.0);
    assert!(run(&kit, &mut mood, Deed::Yes, 3000.0).sure);
    heard();
}

#[test]
fn keys_and_widths_are_checked() {
    assert_eq!(caps("mod+enter", true), ["⌘", "↵"]);
    assert_eq!(caps("mod+shift+s", false), ["Ctrl", "⇧", "S"]);
    assert_eq!(measure("30rem").as_deref(), Some("30rem"));
    assert_eq!(measure("480").as_deref(), Some("480px"));
    for bad in ["", "wide", "-3px", "1px;}body{", "NaN", "9e9px"] {
        assert_eq!(measure(bad), None, "{bad}");
    }
    let html = page(|| modal!("Typing", trigger: "Go", yes: "Go", yes_keys: "a"));
    assert!(!bare(&html).contains("ot-ml-kbd"));
}

#[test]
fn fifteen_languages_say_everything() {
    let all = counts();
    assert_eq!(all.len(), 16);
    assert!(all.iter().all(|(_, count)| *count == all[0].1), "{all:?}");
    assert_eq!(say(Some("de-AT"), "close"), "Schließen");
    assert_eq!(say(Some("xx"), "close"), "Close");
}

#[test]
fn text_is_easy_to_read() {
    for (text, paper) in [(0x1c1917, 0xffffff), (0x57534e, 0xffffff), (0x57534e, 0xf3f2f1), (0xfafaf9, 0x201d1b), (0xb3ada8, 0x201d1b), (0xb3ada8, 0x141110), (0xb91c1c, 0xffffff), (0xfca5a5, 0x201d1b), (0xb9b4c9, 0x0d0b14), (0x93c9a4, 0x0b0f0c), (0x57534e, 0xefe7dd), (0xb3ada8, 0x362f2a), (0x57534e, 0xece9ff), (0xb3ada8, 0x3b3560)] {
        assert!(contrast(text, paper) >= 4.5, "{text:06x} on {paper:06x}: {}", contrast(text, paper));
    }
}
