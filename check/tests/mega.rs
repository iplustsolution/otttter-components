#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::mega::{neighbour, standing, MegaMood, MegaRoute, MegaSpot, MegaTravel, Standing};
use otttter_components::kit::mega::words::{mega_word, MegaWord};
use otttter_components::{icons, megacard, megaentry, megalink, megamenu, megarow, megaset, megatab};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let mut bare = String::new();
    let mut rest = page.as_str();
    while let Some((before, after)) = rest.split_once("<style>") {
        let (css, after) = after.split_once("</style>").expect("a closed style");
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        bare.push_str(before);
        rest = after;
    }
    bare + rest
}

fn count(html: &str, name: &str) -> usize {
    Page::parse(html).all().filter(|(_, element)| element.has(name)).count()
}

fn route(places: &[(usize, usize)]) -> MegaRoute {
    let route = MegaRoute::default();
    for (at, (set, page)) in places.iter().enumerate() {
        route.add(MegaSpot { id: at.to_string(), set: *set, page: *page });
    }
    route
}

#[test]
fn the_current_page_is_found_from_its_address() {
    assert_eq!(standing("/docs", "/docs/"), Standing::Page);
    assert_eq!(standing("/docs/", "/docs?tab=1#top"), Standing::Page);
    assert_eq!(standing("/docs", "/docs/cli"), Standing::Within);
    assert_eq!(standing("/doc", "/docs"), Standing::Apart);
    assert_eq!(standing("/", "/"), Standing::Page);
    assert_eq!(standing("/", "/docs"), Standing::Apart);
    for href in ["#docs", "/docs#a", "//evil.example/docs", "https://a.example/docs", ""] {
        assert_eq!(standing(href, "/docs"), Standing::Apart, "{href}");
    }
    assert_eq!(standing("/docs", ""), Standing::Apart);
}

#[test]
fn a_press_keeps_a_panel_open_and_a_second_press_closes_it() {
    let mut mood = MegaMood::default();
    mood.point(Some(1));
    assert!(mood.open == Some(1) && !mood.pinned && !mood.glide);
    mood.press(1);
    assert!(mood.open == Some(1) && mood.pinned);
    mood.leave();
    assert_eq!(mood.open, Some(1));
    mood.press(1);
    assert!(mood.open.is_none() && !mood.pinned);
}

#[test]
fn moving_between_entries_glides_in_the_right_direction() {
    let mut mood = MegaMood::default();
    mood.point(Some(2));
    mood.point(Some(0));
    assert!(mood.glide && mood.back && mood.seat == 0);
    mood.point(Some(1));
    assert!(mood.glide && !mood.back);
    mood.leave();
    assert!(mood.open.is_none() && !mood.glide && mood.seat == 1);
}

#[test]
fn every_entry_keeps_its_own_tab() {
    let mut mood = MegaMood::default();
    mood.turn_to(3, 2);
    mood.turn_to(1, 1);
    mood.turn_to(3, 0);
    assert_eq!((mood.tab(3), mood.tab(1), mood.tab(7)), (0, 1, 0));
}

#[test]
fn the_pointer_may_travel_to_the_panel() {
    let travel = MegaTravel::default();
    let (rest, turn) = travel.over(Some(0), None, 10.0, 10.0, 1000.0).expect("a wait before opening");
    assert!(travel.holds(turn));
    assert_eq!(travel.over(Some(0), None, 11.0, 10.0, 1010.0), None);
    assert!(travel.holds(turn));
    let (falls, _) = travel.over(Some(1), Some(0), 14.0, 20.0, 1020.0).expect("a wait on the way down");
    let (across, late) = travel.over(Some(1), Some(0), 40.0, 20.0, 1040.0).expect("a wait on the way across");
    assert!(falls > rest && across < rest);
    travel.hush();
    assert!(!travel.holds(late));
}

#[test]
fn escape_is_not_undone_by_a_resting_pointer() {
    let travel = MegaTravel::default();
    travel.refuse(Some(2));
    assert_eq!(travel.over(Some(2), None, 5.0, 5.0, 10.0), None);
    travel.away();
    assert!(travel.over(Some(2), None, 5.0, 5.0, 20.0).is_some());
}

#[test]
fn focus_lost_to_a_press_is_not_a_reason_to_close() {
    let travel = MegaTravel::default();
    travel.pressed(1000.0);
    assert_eq!(travel.lost(1100.0), None);
    let turn = travel.lost(2000.0).expect("the keyboard left");
    assert!(travel.holds(turn));
}

#[test]
fn arrows_walk_down_and_across_the_columns() {
    let route = route(&[(1, 0), (1, 0), (1, 0), (2, 0), (2, 0)]);
    let to = |at: usize, key: &str| route.key(at, key);
    assert_eq!(to(0, "ArrowDown").as_deref(), Some("1"));
    assert_eq!(to(4, "ArrowDown").as_deref(), Some("0"));
    assert_eq!(to(0, "ArrowUp").as_deref(), Some("4"));
    assert_eq!(to(1, "ArrowRight").as_deref(), Some("4"));
    assert_eq!(to(2, "ArrowRight").as_deref(), Some("4"));
    assert_eq!(to(3, "ArrowRight"), None);
    assert_eq!(to(4, "ArrowLeft").as_deref(), Some("1"));
    assert_eq!((to(2, "Home").as_deref(), to(2, "End").as_deref()), (Some("0"), Some("4")));
    assert_eq!(to(2, "a"), None);
}

#[test]
fn arrows_skip_the_tabs_that_are_not_shown() {
    let route = MegaRoute { shown: 1, top: Some("top".into()), ..route(&[(0, 1), (0, 1), (0, 2), (0, 0)]) };
    assert_eq!((route.first().as_deref(), route.last().as_deref()), (Some("2"), Some("3")));
    assert_eq!(route.key(2, "ArrowUp").as_deref(), Some("top"));
    assert_eq!(route.key(0, "ArrowDown"), None);
}

#[test]
fn entries_go_round_and_turn_with_the_language() {
    assert_eq!(neighbour(2, 3, "ArrowRight", false), Some(0));
    assert_eq!(neighbour(0, 3, "ArrowLeft", false), Some(2));
    assert_eq!(neighbour(0, 3, "ArrowRight", true), Some(2));
    assert_eq!(neighbour(1, 3, "End", false), Some(2));
    assert_eq!(neighbour(0, 0, "End", false), None);
    assert_eq!(neighbour(0, 3, "Tab", false), None);
}

#[test]
fn it_speaks_the_language_of_the_page() {
    assert_eq!(mega_word(Some("de-AT"), MegaWord::Close), "Menü schließen");
    assert_eq!(mega_word(Some("xx"), MegaWord::Menu), "Menu");
    assert_eq!(mega_word(None, MegaWord::Sections), "Sections");
}

#[test]
fn a_plain_menu_is_a_button_and_a_popover() {
    fn view() -> Node {
        megamenu!("Products", megalink!("Analytics", "/analytics", icon: icons::chart_bar(), text: "See your traffic"), items: [("Pricing", "/pricing")])
    }
    let html = page(view);
    let tree = Page::parse(&html);
    let (_, button) = tree.all().find(|(_, element)| element.has("popovertarget")).expect("the button");
    let panel = tree.by_id(button.attr("popovertarget").unwrap_or_default()).expect("the panel");
    let (_, element) = tree.all().find(|(at, _)| *at == panel).expect("the panel");
    assert_eq!((element.attr("popover"), element.attr("aria-label")), (Some("auto"), Some("Products")));
    assert!(html.contains("href=\"/analytics\"") && html.contains("href=\"/pricing\"") && html.contains("See your traffic"));
}

#[test]
fn unsafe_addresses_are_never_written() {
    fn view() -> Node {
        megamenu!("Menu", megalink!("One", " JavaScript:alert(1)"), items: [("Two", "data:text/html,x")], cards: [megacard("Three", "/three").picture("vbscript:x")], sets: [megaset("Four", [("Five", "java\nscript:alert(1)")]).href("javascript:alert(2)")])
    }
    let html = page(view).to_lowercase();
    assert!(!html.contains("script:") && !html.contains("data:text"), "{html}");
}

#[test]
fn text_stays_text() {
    fn view() -> Node {
        megamenu!("<b>Menu</b>", items: [megarow("<img src=x>", "/a").text("<script>").badge("<i>")])
    }
    let html = page(view);
    assert!(!html.contains("<img") && !html.contains("<script") && !html.contains("<b>"), "{html}");
}

#[test]
fn a_locked_link_says_why_and_leads_nowhere() {
    fn view() -> Node {
        megamenu!("Menu", inline, items: [megarow("Audit", "/audit").why("Part of the Business plan"), megarow("Off", "/off").disabled(true)])
    }
    let html = page(view);
    assert!(!html.contains("href=") && html.contains("Part of the Business plan"));
    assert_eq!(count(&html, "aria-disabled"), 2);
}

#[test]
fn the_server_marks_the_current_page() {
    fn view() -> Node {
        megamenu!("Menu", here: "/team", items: [("Team", "/team"), ("Reports", "/reports")])
    }
    let html = page(view);
    assert_eq!(count(&html, "aria-current"), 1);
    assert_eq!(count(&html, "data-here"), 1);
}

#[test]
fn tabs_are_radios_and_the_first_is_chosen() {
    fn view() -> Node {
        megamenu!("Menu", tabs: [megatab("One").items([("A", "/a")]), megatab("Two").items([("B", "/b")]), megatab("Three").items([("C", "/c")])])
    }
    let html = page(view);
    let tree = Page::parse(&html);
    let radios: Vec<bool> = tree.all().filter(|(_, element)| element.attr("type") == Some("radio")).map(|(_, element)| element.has("checked")).collect();
    assert_eq!(radios, [true, false, false]);
}

#[test]
fn an_inline_menu_has_no_button() {
    fn view() -> Node {
        megamenu!("Menu", inline, items: [("A", "/a")])
    }
    let html = page(view);
    assert!(!html.contains("<button") && count(&html, "popover") == 0 && count(&html, "data-flat") == 1);
}

#[test]
fn search_adds_a_named_field() {
    fn view() -> Node {
        megamenu!("Menu", search, placeholder: "Find a page", items: [("A", "/a")])
    }
    let html = page(view);
    let tree = Page::parse(&html);
    let (_, field) = tree.all().find(|(_, element)| element.attr("type") == Some("search")).expect("the field");
    assert_eq!(field.attr("aria-label"), Some("Find a page"));
}

#[test]
fn an_open_state_is_drawn_open() {
    fn view() -> Node {
        let open = state(true);
        megamenu!("Menu", open: open, items: [("A", "/a")], onopen: |_| {})
    }
    let html = page(view);
    assert!(html.contains("data-open=\"true\"") && html.contains("aria-expanded=\"true\"") && count(&html, "popover") == 0);
}

#[test]
fn a_bar_names_every_panel_after_its_entry() {
    fn view() -> Node {
        megamenu!("Acme", id: "bar", here: "/guides/first", menus: [megaentry("Products").items([("A", "/a")]), megaentry("Docs").items([("Guides", "/guides")]), megaentry("Pricing").href("/pricing")])
    }
    let html = page(view);
    let tree = Page::parse(&html);
    for (trigger, panel) in [("bar-t-0", "bar-p-0"), ("bar-t-1", "bar-p-1")] {
        assert!(tree.by_id(trigger).is_some() && tree.by_id(panel).is_some());
        assert!(html.contains(&format!("aria-controls=\"{panel}\"")) && html.contains(&format!("aria-labelledby=\"{trigger}\"")));
    }
    assert!(tree.by_id("bar-p-2").is_none() && html.contains("href=\"/pricing\""));
    assert_eq!(count(&html, "data-here"), 1);
    assert!(html.contains("<nav") && !html.contains("data-live"));
}
