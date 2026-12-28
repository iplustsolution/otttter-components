#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::dock::words::{word, DockWord};
use otttter_components::kit::dock::{Deed, Deeds, Kit, Lane, Mood, Tap};
use otttter_components::kit::entry::teller;
use otttter_components::kit::Tabbar;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let scope = otttter_reactivity::Scope::new();
    let mut last = String::new();
    for _ in 0..3 {
        last = scope.render(view).to_string();
        scope.run_effects();
        let problems = rules::problems(&Page::parse(&last));
        assert!(problems.is_empty(), "{}\n{last}", problems.join("\n"));
        assert!(!last.contains(" style=\""));
        for css in last.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
            assert_eq!(css.matches('{').count(), css.matches('}').count());
            assert_eq!(css.matches('(').count(), css.matches(')').count());
        }
    }
    last.split("<style>").map(|rest| rest.split_once("</style>").map_or(rest, |(_, after)| after)).collect()
}

struct Hand {
    kit: Kit,
    mood: Mood,
    now: Option<usize>,
    heard: Rc<RefCell<Vec<String>>>,
}

impl Hand {
    fn new(words: &[&'static str], tied: bool, items: impl Into<TabItems>, set: fn(&mut Tabbar<()>)) -> Hand {
        let heard: Rc<RefCell<Vec<String>>> = Rc::default();
        let mine = Rc::clone(&heard);
        let mut props: Tabbar<()> = Tabbar { items: Some(items.into()), onpick: Some(teller(move |id| mine.borrow_mut().push(id))), ..Tabbar::default() };
        props.look.words = words.to_vec();
        props.look.id = Some("bar".into());
        set(&mut props);
        Hand { kit: Kit::new(&mut props, "u", tied, true), mood: Mood::default(), now: tied.then_some(0), heard }
    }

    fn tap(&mut self, deed: Deed, tap: Tap) -> Deeds {
        let mut out = self.kit.act(&mut self.mood, self.now, &deed, &tap);
        self.now = out.at.or(self.now);
        out.calls.drain(..).for_each(|call| call());
        out
    }

    fn go(&mut self, deed: Deed) -> Deeds {
        self.tap(deed, Tap::default())
    }

    fn heard(&self) -> Vec<String> {
        self.heard.borrow().clone()
    }
}

#[test]
fn the_old_way_of_writing_still_draws_the_same_bar() {
    let html = page(|| tabbar!(primary, floating, always, id: "mine", label: "Main", list_class: "max-w-xs", class: "absolute", navlink!("Inbox", "/inbox", icon: icons::inbox(), badge: "3", active)));
    for part in ["<nav", "id=\"mine\"", "aria-label=\"Main\"", "max-w-xs", "absolute", "rounded-3xl", "href=\"/inbox\"", "data-badge=\"true\"", "aria-current=\"page\""] {
        assert!(html.contains(part), "{part} in {html}");
    }
    assert!(!html.contains("md:hidden") && !html.contains("data-o=") && !html.contains("popover"), "{html}");
    assert!(page(|| tabbar!(navlink!("Home", "/"))).contains("md:hidden"));
}

#[test]
fn links_leave_the_current_tab_to_the_address() {
    let html = page(|| tabbar!(items: [("Home", "/", icons::house()), ("Search", "/search", icons::search())]));
    assert!(!html.contains("aria-current") && html.contains("href=\"/search\"") && !html.contains("<button"), "{html}");
}

#[test]
fn a_bound_bar_marks_one_tab_and_unmarks_the_rest() {
    let html = page(|| {
        let tab = state(1usize);
        tabbar!(bind: tab, items: ["Home", "Search", "Me"])
    });
    assert_eq!((html.matches("aria-current=\"page\"").count(), html.matches("aria-current=\"false\"").count()), (1, 2), "{html}");
    let named = page(|| {
        let tab = state("Me".to_string());
        tabbar!(bind: tab, items: ["Home", "Me"])
    });
    assert!(named.find("aria-current=\"false\"") < named.find("aria-current=\"page\""), "{named}");
}

#[test]
fn bad_addresses_never_reach_the_page() {
    let html = page(|| tabbar!(items: [("Bad", "java\nscript:alert(1)"), ("Worse", " DATA:text/html,x"), ("Good", "/ok")], action: tabitem("Go").href("javascript:x")));
    let low = html.to_lowercase();
    assert!(!low.contains("script:") && !low.contains("data:text") && html.contains("href=\"/ok\""), "{html}");
    assert_eq!(html.matches("aria-disabled=\"true\"").count(), 3, "{html}");
}

#[test]
fn badges_are_capped_and_a_zero_is_not_drawn() {
    assert_eq!(tabitem("A").badge(100).count().as_deref(), Some("99+"));
    assert_eq!(tabitem("A").badge(99).count().as_deref(), Some("99"));
    assert_eq!(tabitem("A").badge(0).count(), None);
    assert_eq!(tabitem("A").badge("New").count().as_deref(), Some("New"));
    assert_eq!(tabitem("A").badge(120).told("new"), ["120"]);
    assert_eq!(tabitem("A").badge(2).says("2 unread").progress(140).told("new"), ["2 unread", "100%"]);
    assert_eq!(tabitem("A").dot(true).told("new"), ["new"]);
}

#[test]
fn what_does_not_fit_goes_into_the_more_sheet() {
    let html = page(|| tabbar!(id: "bar", max: 3, more: "Rest", items: [("One", "/1"), ("Two", "/2"), ("Three", "/3"), ("Four", "/4")]));
    let sheet = html.find("id=\"bar-sheet\"").expect("the sheet");
    assert!(html.find("/2\"") < Some(sheet) && html.find("/3\"") > Some(sheet) && html.contains("popovertarget=\"bar-sheet\"") && html.contains("Rest"), "{html}");
    let fits = page(|| tabbar!(max: 4, items: ["One", "Two", "Three", "Four"]));
    assert!(!fits.contains("popover"), "{fits}");
    let kit = Hand::new(&[], true, ["a", "b", "c"], |p| p.max = Some(1.into())).kit;
    assert_eq!((kit.folds(), kit.shown()), (false, 3));
}

#[test]
fn the_action_opens_a_fan_or_a_grid() {
    let fan = page(|| tabbar!(id: "bar", items: ["Home", "Me"], action: tabitem("Create"), actions: ["Photo", "Video", "Note"]));
    assert!(fan.contains("popovertarget=\"bar-fan\"") && fan.contains("class=\"ot-bt-fan\"") && fan.contains("data-count=\"3\""), "{fan}");
    assert!(fan.find(">Home<") < fan.find("ot-bt-go") && fan.find("ot-bt-go") < fan.find(">Me<"), "{fan}");
    let grid = page(|| tabbar!(items: ["Home"], actions: ["1", "2", "3", "4", "5", "6"]));
    assert!(grid.contains("data-from=\"go\"") && !grid.contains("class=\"ot-bt-fan\""), "{grid}");
}

#[test]
fn a_press_picks_tells_and_remembers() {
    let mut hand = Hand::new(&[], true, ["Home", "Search"], |p| p.remember = Some("tab".into()));
    let out = hand.go(Deed::Press(Lane::Row, 1));
    assert_eq!((out.at, out.keep.as_deref()), (Some(1), Some("Search")));
    assert_eq!(hand.heard(), ["Search"]);
    let mut free = Hand::new(&[], false, ["Home", "Search"], |_| {});
    assert_eq!(free.kit.lit(&free.mood, None, 0), None);
    free.go(Deed::Press(Lane::Row, 1));
    assert_eq!((free.kit.lit(&free.mood, None, 0), free.kit.lit(&free.mood, None, 1)), (Some(false), Some(true)));
    assert_eq!(free.go(Deed::Recall("Home".into())).at, None);
    assert_eq!(free.mood.at, Some(0));
    free.go(Deed::Recall("Gone".into()));
    assert_eq!(free.mood.at, Some(0));
}

#[test]
fn a_tab_that_is_off_does_nothing() {
    let mut hand = Hand::new(&["numbers"], true, [tabitem("Home"), tabitem("Off").disabled(true), tabitem("Soon").why("Next week"), tabitem("Busy").loading(true)], |_| {});
    for at in 1..6 {
        assert_eq!(hand.go(Deed::Press(Lane::Row, at)).at, None);
    }
    assert!(hand.heard().is_empty());
    let digit = |hand: &mut Hand, code: &str, alt: bool| hand.tap(Deed::Digit, Tap { alt, code: code.into(), ..Tap::default() }).click;
    assert!(digit(&mut hand, "Digit2", true).is_empty() && digit(&mut hand, "Digit0", true).is_empty() && digit(&mut hand, "Digit9", true).is_empty());
    assert!(digit(&mut hand, "Digit1", false).is_empty());
    assert_eq!(digit(&mut hand, "Digit1", true), ["bar-tab-0"]);
}

#[test]
fn a_link_opened_in_a_new_window_does_not_move_the_mark() {
    let mut hand = Hand::new(&[], true, [("Home", "/"), ("Shop", "/shop")], |_| {});
    assert_eq!(hand.tap(Deed::Press(Lane::Row, 1), Tap { command: true, ..Tap::default() }).at, None);
    assert_eq!(hand.go(Deed::Press(Lane::Row, 1)).at, Some(1));
}

#[test]
fn a_second_press_goes_to_the_top() {
    let mut hand = Hand::new(&["to_top"], true, ["Home", "Me"], |_| {});
    assert!(!hand.go(Deed::Press(Lane::Row, 1)).top);
    assert!(hand.go(Deed::Press(Lane::Row, 1)).top);
}

#[test]
fn the_bar_leaves_on_the_way_down_and_comes_back_on_the_way_up() {
    let mut hand = Hand::new(&["hide"], true, ["Home"], |_| {});
    let mut to = |y: f64| {
        hand.tap(Deed::Scroll, Tap { y, ..Tap::default() });
        hand.mood.away
    };
    assert_eq!([to(30.0), to(200.0), to(203.0), to(190.0), to(400.0), to(-30.0), to(0.0)], [false, true, true, false, true, false, false]);
}

#[test]
fn a_long_press_opens_its_menu_and_does_not_pick() {
    let mut hand = Hand::new(&["hold"], true, [tabitem("Home"), tabitem("Mail").hold(["Compose", "Unread"])], |_| {});
    let (wait, held) = hand.go(Deed::Down(1)).later.remove(0);
    assert!(wait > 300);
    assert!(hand.go(held).buzz);
    let (_, open) = hand.go(Deed::Up(1)).later.remove(0);
    assert_eq!(hand.go(Deed::Press(Lane::Row, 1)).at, None);
    assert_eq!(hand.go(open).click, ["bar-held-1-open"]);
    assert_eq!(hand.mood.armed, None);
    hand.go(Deed::Press(Lane::Hold(1), 0));
    assert_eq!(hand.heard(), ["Compose"]);
    assert_eq!(hand.now, Some(0));
}

#[test]
fn a_short_press_or_a_finger_that_leaves_opens_nothing() {
    let mut hand = Hand::new(&["hold"], true, [tabitem("Mail").hold(["Compose"])], |_| {});
    let (_, held) = hand.go(Deed::Down(0)).later.remove(0);
    assert!(hand.go(Deed::Up(0)).later.is_empty());
    hand.go(held);
    assert_eq!(hand.mood.armed, None);
    let (_, held) = hand.go(Deed::Down(0)).later.remove(0);
    hand.go(held);
    assert_eq!(hand.mood.armed, Some(0));
    assert!(hand.go(Deed::Lost(false)).later.is_empty());
    assert_eq!(hand.mood.armed, None);
}

#[test]
fn the_right_button_and_the_menu_key_open_it_too() {
    let mut hand = Hand::new(&["hold"], true, [tabitem("Mail").hold(["Compose"])], |_| {});
    assert_eq!(hand.go(Deed::Menu(0)).later, [(60, Deed::Open(0))]);
    assert!(hand.tap(Deed::Down(0), Tap { button: 2, ..Tap::default() }).later.is_empty());
    assert!(hand.go(Deed::Menu(0)).later.is_empty());
    assert_eq!(hand.go(Deed::Up(0)).later, [(60, Deed::Open(0))]);
    let html = page(|| tabbar!(hold, items: [tabitem("Mail").hold([tabitem("Compose").hint("Write a letter")])]));
    assert!(html.contains("aria-description=\"Press and hold for more\"") && html.contains("Write a letter") && html.contains("popovertargetaction=\"show\""), "{html}");
}

#[test]
fn arrows_walk_round_and_turn_with_the_language() {
    let mut hand = Hand::new(&[], true, ["a", "b", "c", "d"], |p| p.max = Some(3.into()));
    let mut key = |at: usize, key: &str| hand.tap(Deed::Key(at), Tap { key: key.into(), ..Tap::default() }).focus;
    assert_eq!(key(0, "ArrowRight").as_deref(), Some("bar-tab-1"));
    assert_eq!(key(1, "ArrowRight").as_deref(), Some("bar-more"));
    assert_eq!(key(2, "ArrowRight").as_deref(), Some("bar-tab-0"));
    assert_eq!(key(0, "ArrowLeft").as_deref(), Some("bar-more"));
    assert_eq!(key(0, "Enter"), None);
    let mut other = Hand::new(&[], true, ["a", "b"], |p| p.lang = Some("ar".into()));
    assert_eq!(other.tap(Deed::Key(0), Tap { key: "ArrowLeft".into(), ..Tap::default() }).focus.as_deref(), Some("bar-tab-1"));
}

#[test]
fn a_link_in_a_panel_closes_it() {
    let mut hand = Hand::new(&[], false, [("a", "/a"), ("b", "/b"), ("c", "/c")], |p| {
        p.max = Some(2.into());
        p.actions = Some([("New", "/new")].into());
    });
    assert_eq!(hand.go(Deed::Press(Lane::Row, 2)).click, ["bar-sheet-shut"]);
    assert_eq!(hand.go(Deed::Press(Lane::Fan, 0)).click, ["bar-fan-shut"]);
    assert!(hand.go(Deed::Press(Lane::Row, 0)).click.is_empty());
}

#[test]
fn unknown_names_fall_back_and_the_words_follow_the_language() {
    let mark = |words: &[&'static str], set: fn(&mut Tabbar<()>)| Hand::new(words, true, ["a"], set).kit.mark();
    assert_eq!(mark(&[], |_| {}), "pill");
    assert_eq!(mark(&[], |p| p.mark = Some("nonsense".into())), "pill");
    assert_eq!(mark(&["dock"], |_| {}), "dot");
    assert_eq!(mark(&["rail"], |p| p.mark = Some("swell".into())), "fill");
    assert_eq!(mark(&[], |p| p.labels = Some("beside".into())), "fill");
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        for which in [DockWord::Tabs, DockWord::More, DockWord::New, DockWord::Hold] {
            assert!(!word(Some(lang), which).is_empty(), "{lang} {which:?}");
        }
    }
    assert_eq!(word(Some("de-AT"), DockWord::More), "Mehr");
    assert_eq!(word(Some("xx"), DockWord::More), "More");
}

#[test]
fn every_look_draws_a_sound_page() {
    page(|| {
        div![
            tabbar!(glow, items: ["One"]),
            tabbar!(neon, violet, navlink!("One", "/one", icon: icons::house())),
            tabbar!(aurora, floating, mark: "beam", items: ["One"]),
            tabbar!(clay, mark: "line", items: ["One"]),
            tabbar!(raised, mark: "dot", items: ["One"]),
            tabbar!(crystal, mark: "none", items: ["One"]),
            tabbar!(terminal, dock, items: ["One"]),
            tabbar!(solid, rose, items: ["One"]),
            tabbar!(gradient, sky, pill, floating, items: ["One"]),
            tabbar!(outline, rail, xl, typing, items: ["One"]),
            tabbar!(ghost, xs, shrink, away: true, floating, haptic, sound, items: ["One"]),
        ]
    });
}
