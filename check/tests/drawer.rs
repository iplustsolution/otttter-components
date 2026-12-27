#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::drawer::level::flat;
use otttter_components::kit::drawer::live::{Facts, Zone};
use otttter_components::kit::drawer::words::{Speech, Word};
use otttter_components::kit::drawer::{harmless, measure, pixels, Deed, DrawerLinks, DrawerWords, Kit, Mood, Now, Out, Touch};
use otttter_components::kit::entry::teller;
use otttter_components::kit::sect::{bell, runner};
use otttter_components::kit::Drawer;
use otttter_components::{btn, close, drawer, drawerlink, icons};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const ROOM: (f64, f64) = (1000.0, 1000.0);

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

fn bare(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style>") {
        out.push_str(before);
        rest = after.split_once("</style>").map_or("", |(_, after)| after);
    }
    out + rest
}

fn at(x: f64, y: f64, now: f64) -> Touch {
    Touch { x, y, buttons: 1, room: ROOM, now, ..Touch::default() }
}

fn press(key: &str) -> Touch {
    Touch { key: key.into(), room: ROOM, ..Touch::default() }
}

struct Lab {
    kit: Kit,
    mood: Mood,
    open: bool,
    at: Option<f64>,
    said: Rc<RefCell<Vec<String>>>,
}

impl Lab {
    fn new(words: &[&'static str], bound: bool, change: impl FnOnce(&mut Drawer<String>)) -> Lab {
        let said = Rc::new(RefCell::new(Vec::new()));
        let (closed, snapped, opened) = (Rc::clone(&said), Rc::clone(&said), Rc::clone(&said));
        let mut p = Drawer::<String>::default();
        p.look.words.extend_from_slice(words);
        p.onclose = Some(teller(move |why: String| closed.borrow_mut().push(why)));
        p.onsnap = Some(bell(move |stop: f64| snapped.borrow_mut().push(format!("snap {stop}"))));
        p.onopen = Some(runner(move || opened.borrow_mut().push("open".into())));
        change(&mut p);
        let kit = Kit::new(p, "d", "7", Facts { bound, clicks: false, asks: false, from: Some("from".into()) });
        Lab { kit, mood: Mood::default(), open: false, at: None, said }
    }

    fn now(&self) -> Now {
        self.kit.now(self.open, self.at, &self.mood)
    }

    fn act(&mut self, deed: Deed, touch: &Touch) -> Out {
        let now = self.now();
        let mut out = self.kit.act(&mut self.mood, &now, &deed, touch);
        for call in std::mem::take(&mut out.calls) {
            call();
        }
        self.at = out.at.or(self.at);
        if let Some(open) = out.open.filter(|open| *open != self.open) {
            self.open = open;
            let turned = self.act(Deed::Turned, &Touch::default());
            out.focus = turned.focus.or(out.focus);
        }
        out
    }

    fn show(mut self) -> Lab {
        self.act(Deed::Turned, &Touch::default());
        self.act(Deed::Ask, &Touch::default());
        self.said.borrow_mut().clear();
        self
    }

    fn drag(&mut self, zone: Zone, from: (f64, f64), by: (f64, f64), long: f64, rest: f64) {
        self.act(Deed::Grab(zone), &at(from.0, from.1, 1000.0));
        for step in 1..=10 {
            let part = f64::from(step) / 10.0;
            self.act(Deed::Move, &at(from.0 + by.0 * part, from.1 + by.1 * part, 1000.0 + long * part));
        }
        self.act(Deed::Let, &at(from.0 + by.0, from.1 + by.1, 1000.0 + long + rest));
    }

    fn heard(&self) -> Vec<String> {
        self.said.borrow().clone()
    }
}

#[test]
fn a_plain_drawer_needs_no_browser_code() {
    let html = page(|| div![drawer!("Filters", trigger: "Filters", left, yes: "Apply", no: "Cancel", p!["Size"])]);
    assert!(!html.contains("data-o="), "{html}");
    for part in ["popover=\"auto\"", "popovertargetaction=\"hide\"", "role=\"dialog\"", "aria-modal=\"true\"", "data-side=\"left\""] {
        assert!(html.contains(part), "{part}");
    }
    let html = page(|| div![drawer!("Stay", trigger: "Open", persistent, no_close, footer: close!("Done", primary))]);
    let html = bare(&html);
    assert!(html.contains("popover=\"manual\"") && !html.contains("ot-dw-close"));
}

#[test]
fn everything_the_old_drawer_took_still_works() {
    let html = page(|| {
        let shown = state(false);
        let title = String::from("Named");
        div![
            drawer!("Cart", trigger: btn!("Cart", outline), right, floating, blur, icon: icons::check(), text: "Two", success, onclick: move || {}, yes: "Pay", id: "cart"),
            drawer!("Top", trigger: "Top", top, sm, class: "max-w-xl backdrop:bg-red-500", panel_class: "p-1", header_class: "p-2", title_class: "p-3", body_class: "p-4", footer_class: "p-5", trigger_class: "p-6", no: "No", p!["x"]),
            drawer!("Bottom", trigger: "Bottom", bottom, xl, rounded, "aria-label": "Mine"),
            drawer!({title}, open: shown, no: "No"),
        ]
    });
    for part in ["id=\"cart\"", "p-1", "p-2", "p-3", "p-4", "p-5", "p-6", "backdrop:bg-red-500", "Named", "aria-label=\"Mine\""] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn text_is_text_and_bad_addresses_are_dropped() {
    let html = page(|| div![drawer!("<b>Hi</b>", trigger: "Open", text: "<script>", note: "\"><i>", levels: [drawerlink("Bad").href("javascript:alert(1)"), drawerlink("Good").href("/shop")])]);
    assert!(!html.contains("<b>Hi") && !html.contains("<script>") && !html.contains("javascript:") && html.contains("href=\"/shop\""));
    for bad in ["javascript:alert(1)", " JaVaScript:x", "java\nscript:x", "data:text/html,x", "vbscript:x", "", "/a\u{202e}b", "file:///etc"] {
        assert_eq!(harmless(bad), None, "{bad:?}");
    }
    for good in ["/a:b", "https://otttter.dev", "mailto:a@b.co", "#top", "?a=1", "shop"] {
        assert_eq!(harmless(good).as_deref(), Some(good));
    }
}

#[test]
fn sizes_never_carry_code() {
    assert_eq!(measure("30rem"), Some((30.0, "rem")));
    assert_eq!(measure("320"), Some((320.0, "px")));
    for bad in ["1px;}body{display:none", "calc(1px)", "-4px", "NaN", "", "9999999px", "url(x)"] {
        assert_eq!(measure(bad), None, "{bad}");
    }
    assert_eq!(pixels("50%", 800.0), Some(400.0));
}

#[test]
fn a_flick_closes_and_a_short_pull_comes_back() {
    let mut lab = Lab::new(&["swipe"], false, |_| {}).show();
    lab.drag(Zone::Head, (700.0, 40.0), (60.0, 0.0), 700.0, 200.0);
    assert!(lab.open && lab.mood.back && lab.mood.pull.is_none());
    lab.drag(Zone::Head, (700.0, 40.0), (60.0, 0.0), 60.0, 5.0);
    assert!(!lab.open && lab.mood.flung.is_some());
    assert_eq!(lab.heard(), ["swipe"]);
    let mut lab = Lab::new(&["swipe"], false, |_| {}).show();
    lab.drag(Zone::Head, (700.0, 40.0), (-200.0, 0.0), 60.0, 5.0);
    assert!(lab.open);
    lab.drag(Zone::Head, (700.0, 40.0), (260.0, 0.0), 900.0, 200.0);
    assert!(!lab.open, "far enough counts without speed");
}

#[test]
fn a_flick_counts_on_a_slow_machine_and_a_click_does_not() {
    let mut lab = Lab::new(&["swipe"], false, |_| {}).show();
    lab.act(Deed::Grab(Zone::Head), &at(700.0, 40.0, 0.0));
    lab.act(Deed::Move, &at(820.0, 40.0, 20.0));
    lab.act(Deed::Let, &at(820.0, 40.0, 240.0));
    assert!(!lab.open);
    let mut lab = Lab::new(&["swipe"], false, |_| {}).show();
    lab.act(Deed::Grab(Zone::Head), &at(700.0, 40.0, 0.0));
    lab.act(Deed::Let, &at(800.0, 40.0, 30.0));
    assert!(!lab.open, "a flick no move was seen of");
    let mut lab = Lab::new(&["swipe"], false, |_| {}).show();
    lab.act(Deed::Grab(Zone::Head), &at(700.0, 40.0, 0.0));
    lab.act(Deed::Let, &at(712.0, 41.0, 30.0));
    assert!(lab.open, "a shaky click");
}

#[test]
fn a_sheet_rests_at_its_heights() {
    let sheet = || Lab::new(&["bottom"], false, |p| p.snaps = Some([95.0, 0.3, 60.0].into())).show();
    let mut lab = sheet();
    assert_eq!(lab.kit.plan.stops, [30.0, 60.0, 95.0]);
    assert_eq!(lab.now().at, 30.0);
    lab.drag(Zone::Head, (500.0, 700.0), (0.0, -60.0), 60.0, 5.0);
    assert_eq!((lab.now().at, lab.open), (60.0, true));
    lab.drag(Zone::Head, (500.0, 400.0), (0.0, -330.0), 900.0, 200.0);
    assert_eq!(lab.now().at, 95.0);
    lab.drag(Zone::Head, (500.0, 60.0), (0.0, 60.0), 60.0, 5.0);
    assert_eq!(lab.now().at, 60.0);
    lab.drag(Zone::Head, (500.0, 400.0), (0.0, 540.0), 900.0, 200.0);
    assert!(!lab.open);
    assert_eq!(lab.heard(), ["snap 60", "snap 95", "snap 60", "swipe"]);
}

#[test]
fn the_keyboard_moves_the_sheet_too() {
    let mut lab = Lab::new(&["bottom"], false, |p| p.snaps = Some([30.0, 60.0, 95.0].into())).show();
    for (key, height) in [("ArrowUp", 60.0), ("End", 95.0), ("ArrowUp", 95.0), ("ArrowDown", 60.0), ("Home", 30.0)] {
        lab.act(Deed::StepKey, &press(key));
        assert_eq!(lab.now().at, height, "{key}");
    }
    lab.act(Deed::Step, &Touch::default());
    assert_eq!(lab.now().at, 60.0);
}

#[test]
fn a_strip_that_stays_opens_and_goes_back() {
    let mut lab = Lab::new(&["bottom", "persistent"], true, |p| p.peek = Some(72.into())).show();
    lab.act(Deed::Step, &Touch::default());
    assert!(!lab.open);
    lab.act(Deed::Step, &Touch::default());
    assert!(lab.open);
    lab.drag(Zone::Head, (500.0, 400.0), (0.0, 90.0), 60.0, 5.0);
    assert!(!lab.open);
    lab.drag(Zone::Head, (500.0, 950.0), (0.0, -90.0), 60.0, 5.0);
    assert!(lab.open);
}

#[test]
fn a_low_top_drawer_can_be_pushed_away() {
    let mut lab = Lab::new(&["top", "swipe"], false, |_| {}).show();
    lab.drag(Zone::Head, (500.0, 30.0), (0.0, -26.0), 700.0, 200.0);
    assert!(!lab.open);
}

#[test]
fn the_body_scrolls_first_and_then_pulls() {
    let mut lab = Lab::new(&["bottom"], false, |p| p.snaps = Some([50.0, 95.0].into())).show();
    lab.at = Some(95.0);
    let finger = |y: f64, now: f64| Touch { touch: true, ..at(500.0, y, now) };
    lab.act(Deed::Scroll, &Touch { scroll: 80.0, ..Touch::default() });
    lab.act(Deed::Grab(Zone::Body), &finger(500.0, 0.0));
    lab.act(Deed::Move, &finger(560.0, 30.0));
    assert!(lab.mood.pull.is_none(), "the list scrolls back first");
    lab.act(Deed::Scroll, &Touch::default());
    lab.act(Deed::Grab(Zone::Body), &finger(500.0, 1000.0));
    lab.act(Deed::Move, &finger(560.0, 1030.0));
    assert!(lab.mood.pull.is_some_and(|pull| pull.far), "at the top it pulls the sheet");
}

#[test]
fn unsaved_changes_are_never_lost_without_asking() {
    for why in ["escape", "outside", "close", "no", "swipe"] {
        let mut lab = Lab::new(&[], true, |p| p.guard = Some(true)).show();
        let out = lab.act(Deed::Shut(why), &Touch::default());
        assert!(lab.open && lab.mood.asks, "{why}");
        assert_eq!(out.focus.as_deref(), Some("d-keep"));
        lab.act(Deed::Keep, &Touch::default());
        assert!(lab.open && !lab.mood.asks);
        lab.act(Deed::Shut(why), &Touch::default());
        lab.act(Deed::Toss, &Touch::default());
        assert!(!lab.open);
        assert_eq!(lab.heard(), ["discard"]);
    }
    let mut lab = Lab::new(&[], true, |p| p.guard = Some(true)).show();
    lab.act(Deed::Shut("yes"), &Touch::default());
    assert_eq!(lab.heard(), ["yes"]);
}

#[test]
fn escape_and_outside_follow_the_rules() {
    let mut lab = Lab::new(&["persistent"], true, |_| {}).show();
    lab.act(Deed::Key, &press("Escape"));
    lab.act(Deed::Shut("outside"), &Touch::default());
    assert!(lab.open);
    assert_eq!(lab.mood.nudge, 2);
    let mut lab = Lab::new(&[], true, |_| {}).show();
    lab.act(Deed::Nested(true), &Touch::default());
    lab.act(Deed::Key, &press("Escape"));
    assert!(lab.open, "the one on top closes first");
    lab.act(Deed::Nested(false), &Touch::default());
    let out = lab.act(Deed::Key, &press("Escape"));
    assert!(!lab.open);
    assert_eq!(out.focus.as_deref(), Some("from"));
    let mut lab = Lab::new(&[], false, |_| {}).show();
    assert!(lab.kit.plan.auto);
    lab.act(Deed::Key, &press("Escape"));
    assert!(lab.open, "the browser closes this one and says so");
    lab.act(Deed::Gone, &Touch::default());
    assert_eq!(lab.heard(), ["escape"]);
}

#[test]
fn the_edge_drags_within_its_limits_and_is_remembered() {
    let mut lab = Lab::new(&["resize"], false, |p| {
        p.min = Some(300.into());
        p.max = Some(600.into());
        p.remember = Some("notes".into());
    })
    .show();
    lab.act(Deed::Grab(Zone::Line), &at(584.0, 300.0, 0.0));
    lab.act(Deed::Move, &at(484.0, 300.0, 40.0));
    assert_eq!(lab.mood.wide, Some(516.0));
    lab.act(Deed::Move, &at(10.0, 300.0, 80.0));
    let out = lab.act(Deed::Let, &at(10.0, 300.0, 90.0));
    assert_eq!(out.keep, Some(("ot-drawer:notes".into(), "w=600;".into())));
    lab.act(Deed::LineKey, &press("Home"));
    assert_eq!(lab.mood.wide, Some(300.0));
    for broken in ["w=NaN;", "w=1e99", ";;=", "w", "w=-5;h=9"] {
        lab.act(Deed::Recall(broken.into()), &Touch::default());
        assert!(lab.mood.wide.is_some_and(|wide| (80.0..=4000.0).contains(&wide)), "{broken}");
    }
}

#[test]
fn the_yes_keys_press_only_a_ready_button() {
    let make = |off: bool| {
        Lab::new(&[], true, move |p| {
            p.yes = Some("Save".into());
            p.yes_off = Some(off);
            p.yes_keys = Some("Mod+Enter".into());
        })
        .show()
    };
    let both = Touch { command: true, ..press("Enter") };
    assert_eq!(make(false).act(Deed::Key, &both).click, ["d-yes"]);
    assert!(make(false).act(Deed::Key, &press("Enter")).click.is_empty());
    assert!(make(true).act(Deed::Key, &both).click.is_empty());
}

#[test]
fn levels_go_in_and_out() {
    let links: DrawerLinks = [drawerlink("Shoes").inside([drawerlink("Running").inside(["Trail", "Road"])]), drawerlink("Lamps")].into();
    let levels = flat(&links);
    assert_eq!(levels.iter().map(|level| level.rows.len()).collect::<Vec<_>>(), [2, 1, 2]);
    assert_eq!((levels[1].up, levels[2].up), (Some((0, 0)), Some((1, 0))));
    let mut lab = Lab::new(&["left"], false, |p| p.levels = Some(links)).show();
    assert_eq!(lab.act(Deed::Into(1), &Touch::default()).focus.as_deref(), Some("d-up-1"));
    assert_eq!(lab.act(Deed::Up, &Touch::default()).focus.as_deref(), Some("d-row-0-0"));
    lab.act(Deed::Into(99), &Touch::default());
    lab.act(Deed::Row(7, 7), &Touch::default());
    assert!(lab.open && lab.mood.level == 0);
    lab.act(Deed::Row(0, 1), &Touch::default());
    assert_eq!(lab.heard(), ["pick"]);
}

#[test]
fn it_speaks_fifteen_languages() {
    let words = [Word::Name, Word::Close, Word::Back, Word::Ask, Word::Lost, Word::Keep, Word::Discard, Word::Loading, Word::Fold];
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        let speech = Speech { lang: Some(lang.into()), own: DrawerWords::default() };
        for word in words {
            let said = speech.say(word);
            assert!(!said.is_empty(), "{lang} {word:?}");
            assert!(lang == "en" || word == Word::Name || said != Speech::default().say(word), "{lang} {word:?}");
        }
    }
    let own = Speech { lang: Some("de-AT".into()), own: [("close", "Zu")].into() };
    assert_eq!((own.say(Word::Close), own.say(Word::Back)), ("Zu".into(), "Zurück".into()));
}

#[test]
fn the_live_forms_are_sound() {
    let html = page(|| {
        let (open, height) = (state(true), state(60));
        div![
            drawer!("Sheet", trigger: "Sheet", bottom, snaps: [30, 60, 95], at: height, p!["x"]),
            drawer!("Map", inside, modeless, bottom, open: open, snaps: [20, 90], peek: 70, mini: p!["Mini"], p!["x"]),
            drawer!("Bar", rail, left, levels: [drawerlink("Home").icon(icons::house()).now(true)]),
            drawer!("Row", trigger: "Row", modeless, onprev: || {}, onnext: || {}, prev_off: true, count: "1 of 4"),
            drawer!("Edit", trigger: "Edit", sheet, guard: true, yes: "Save", yes_busy: true, error: Some("Oh"), reset: "Clear", onreset: || {}),
            drawer!("Wide", trigger: "Wide", resize, push, remember: "w"),
        ]
    });
    let html = bare(&html);
    assert_eq!(html.matches("aria-modal").count(), 2);
    assert!(html.contains("role=\"separator\"") && html.contains("role=\"alert\"") && html.contains("aria-current=\"page\""));
}
