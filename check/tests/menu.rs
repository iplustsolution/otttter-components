#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::menu::plan::{fits, shown};
use otttter_components::kit::menu::words::{word, MenuWord};
use otttter_components::kit::menu::{address, apple, Chord, MenuPick, Route, Spot, Stroke, Travel};
use otttter_components::*;

fn html(view: fn() -> Node) -> String {
    otttter_reactivity::Scope::new().render(view).to_string()
}

fn body(page: &str) -> String {
    let mut out = String::new();
    let mut rest = page;
    while let Some((before, after)) = rest.split_once("<style>") {
        out.push_str(before);
        rest = after.split_once("</style>").map_or("", |(_, after)| after);
    }
    out + rest
}

fn spot(id: &str, word: &str) -> Spot {
    Spot { id: id.into(), word: word.into(), ..Spot::default() }
}

fn route(words: &[&str]) -> Route {
    let route = Route::default();
    for word in words {
        route.add(spot(&word.to_lowercase(), word));
    }
    route
}

#[test]
fn the_old_way_of_writing_still_draws_a_closing_menu() {
    let page = html(|| dropdown!("Options", id: "menu", item!("Edit", icon: icons::pencil(), keys: "⌘E", hint: "Change it"), sep!(), menulabel!("More"), item!("Help", href: "/help"), item!("Off", disabled), item!("Delete", red)));
    for part in ["popovertarget=\"menu\"", "aria-haspopup=\"menu\"", "id=\"menu\"", "popover=\"auto\"", "role=\"menu\"", "id=\"menu-item-0\"", "id=\"menu-item-1\"", "role=\"separator\"", "role=\"presentation\"", "href=\"/help\"", "⌘E", "Change it"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert_eq!(page.matches("popovertargetaction=\"hide\"").count(), 3, "{page}");
    assert!(!page.contains("id=\"menu-item-3\"") && !page.contains("data-close") && !page.contains("data-item"), "{page}");
}

#[test]
fn a_checked_item_says_so() {
    let page = html(|| dropdown!("View", item!("Grid", checked: true), item!("Fit", radio: false), item!("Sound", switch: true)));
    assert!(page.contains("role=\"menuitemcheckbox\" aria-checked=\"true\"") || page.contains("aria-checked=\"true\""), "{page}");
    assert!(page.contains("role=\"menuitemradio\"") && page.contains("aria-checked=\"false\""), "{page}");
    assert_eq!(body(&page).matches("popovertargetaction=\"hide\"").count(), 2, "a switch keeps the menu open: {page}");
}

#[test]
fn an_item_alone_needs_no_id_and_no_style() {
    let page = html(|| item!("Edit"));
    assert!(page.starts_with("<button") && !page.contains("<style") && !page.contains(" id=") && page.contains("data-item"), "{page}");
    assert!(html(|| item!("Go", class: "font-bold")).contains("font-bold"));
}

#[test]
fn a_menu_inside_a_menu_closes_the_whole_menu() {
    let page = html(|| dropdown!("File", id: "file", submenu!("Share", id: "share", item!("Link"), submenu!("Social", id: "social", item!("Forum")))));
    assert_eq!(page.matches("<style>").count(), 1, "{page}");
    let page = body(&page);
    assert!(page.contains("id=\"share-row\"") && page.contains("popovertarget=\"share\"") && page.contains("popovertarget=\"social\""), "{page}");
    assert_eq!(page.matches("popovertarget=\"file\" popovertargetaction=\"hide\"").count(), 2, "{page}");
    assert_eq!(page.matches("role=\"menu\"").count(), 3, "{page}");
}

#[test]
fn a_menu_inside_somebody_elses_menu_brings_what_it_needs() {
    let page = html(|| menubar!(barmenu!("File", id: "bar", item!("New"), submenu!("Recent", id: "recent", item!("a.rs")), item!("Close"))));
    assert!(page.contains(".ot-me-f") && page.contains(".ot-me-l"), "{page}");
    let page = body(&page);
    assert!(page.contains("id=\"recent-item-0\"") && page.contains("popovertarget=\"bar\" popovertargetaction=\"hide\""), "{page}");
    assert!(!page.contains("data-close"), "{page}");
}

#[test]
fn rows_from_data_look_like_written_ones() {
    let page = html(|| {
        let picked = state(vec![String::from("b")]);
        dropdown!("Pick", id: "pick", show, search, bind: picked, items: [menurow("Ada").id("a").avatar("Ada Moss"), menurow("Ben").id("b").hint("Code"), menuline(), menutitle("More"), menuset("Set", [menurow("Cleo")]), menurow("Deep").rows(["One", "Two"])])
    });
    let page = body(&page);
    assert!(page.contains(">Ben</span><span") && page.contains("type=\"search\"") && page.contains("role=\"group\"") && page.contains("id=\"pick-row-5\""), "{page}");
    assert_eq!(page.matches("aria-checked=\"true\"").count(), 1, "{page}");
}

#[test]
fn addresses_that_run_code_are_refused() {
    for bad in ["javascript:alert(1)", " JaVaScript:alert(1)", "java\nscript:alert(1)", "\u{1}javascript:x", "data:text/html,x", "vbscript:x", "java script:x"] {
        assert_eq!(address(bad), None, "{bad:?}");
    }
    for good in ["/a", "https://a.example/b?c=javascript:1", "mailto:a@b.example", "#top", "tel:+1", "page:2/x"] {
        assert_eq!(address(good).as_deref(), Some(good));
    }
    let page = html(|| item!("Bad", href: "javascript:alert(1)"));
    assert!(!page.contains("javascript") && page.starts_with("<button"), "{page}");
    assert!(html(|| item!("Out", href: "https://a.example", external)).contains("rel=\"noopener noreferrer\""));
}

#[test]
fn text_is_never_markup() {
    let page = html(|| dropdown!("<b>", item!("<img src=x onerror=alert(1)>", hint: "<i>", badge: "<u>")));
    assert!(!page.contains("<img") && !page.contains("<b>") && !page.contains("<u>"), "{page}");
}

#[test]
fn a_reason_is_said_and_the_row_does_nothing() {
    let page = html(|| dropdown!("Menu", item!("Export", why: "Not in your plan", onclick: || ()), item!("Wait", loading, onclick: || ())));
    let page = body(&page);
    assert!(page.contains("Not in your plan") && page.contains("aria-disabled=\"true\"") && page.contains("aria-busy=\"true\"") && !page.contains("popovertargetaction"), "{page}");
}

#[test]
fn a_dangerous_row_waits_for_a_second_press() {
    let page = body(&html(|| dropdown!("Menu", item!("Delete", red, ask: "Sure?", onclick: || ()))));
    assert!(page.contains("Delete") && !page.contains("Sure?") && !page.contains("popovertargetaction"), "{page}");
}

#[test]
fn arrows_go_round_and_letters_find_words() {
    let route = route(&["Copy", "Cut", "Élan", "Paste"]);
    let go = |at, key: &str, now| route.key(at, key, false, now);
    assert_eq!(go(0, "ArrowDown", 0.0).as_deref(), Some("cut"));
    assert_eq!(go(3, "ArrowDown", 0.0).as_deref(), Some("copy"));
    assert_eq!(go(0, "ArrowUp", 0.0).as_deref(), Some("paste"));
    assert_eq!(go(2, "Home", 0.0).as_deref(), Some("copy"));
    assert_eq!(go(0, "End", 0.0).as_deref(), Some("paste"));
    assert_eq!(go(0, "c", 1000.0).as_deref(), Some("cut"));
    assert_eq!(go(1, "c", 3000.0).as_deref(), Some("copy"));
    assert_eq!(go(0, "e", 5000.0).as_deref(), Some("élan"));
    assert_eq!(go(0, "c", 7000.0).as_deref(), Some("cut"));
    assert_eq!(go(1, "o", 7200.0).as_deref(), Some("copy"));
    assert_eq!(route.key(0, "c", true, 9000.0), None);
    assert_eq!(Route::default().key(0, "ArrowDown", false, 0.0), None);
}

#[test]
fn the_highlight_moves_only_when_the_pointer_does() {
    let route = Route::default();
    assert!(!route.moved(5.0, 5.0));
    assert!(!route.moved(5.0, 5.0));
    assert!(route.moved(6.0, 5.0));
}

#[test]
fn travelling_to_a_menu_keeps_it_and_turning_away_lets_go() {
    let toward = Travel::default();
    let kept = (0..40).all(|step| !toward.step(100.0 + f64::from(step) * 6.0, 50.0 + f64::from(step) * 5.0, true, 1000.0 + f64::from(step) * 16.0).0);
    assert!(kept);
    let down = Travel::default();
    let lost = (0..20).any(|step| down.step(100.0, 50.0 + f64::from(step) * 5.0, true, 1000.0 + f64::from(step) * 16.0).0);
    assert!(lost);
    let left = Travel::default();
    assert!((0..40).all(|step| !left.step(400.0 - f64::from(step) * 6.0, 50.0 + f64::from(step) * 5.0, false, 1000.0 + f64::from(step) * 16.0).0));
}

#[test]
fn shortcuts_are_read_and_never_catch_plain_letters() {
    let press = |key: &str, ctrl, shift, meta| Stroke { key: key.into(), code: format!("Key{}", key.to_uppercase()), ctrl, alt: false, shift, meta };
    let chord = Chord::read("mod+shift+u").unwrap();
    assert!(chord.hit(&press("U", true, true, false)) && chord.hit(&press("u", false, true, true)));
    assert!(!chord.hit(&press("u", false, true, false)) && !chord.hit(&press("u", true, false, false)));
    assert!(Chord::read("⌘E").unwrap().hit(&press("e", false, false, true)));
    for none in ["e", "?", "", "shift+a", "mod+"] {
        let chord = Chord::read(none);
        assert!(!chord.is_some_and(|chord| chord.hit(&press("a", false, true, false)) || chord.hit(&press("e", false, false, false))), "{none}");
    }
    assert!(Chord::read("F2").is_some());
    assert_eq!(shown("mod+shift+u", Some(true)), "⌘⇧U");
    assert_eq!(shown("mod+shift+u", Some(false)), "Ctrl Shift U");
    assert_eq!((apple("MacIntel"), apple("Win32"), apple("")), (Some(true), Some(false), None));
}

#[test]
fn a_choice_lives_in_many_kinds_of_state() {
    assert!(!true.pick("x") && false.pick("x"));
    assert_eq!(String::from("a").pick("b"), "b");
    assert_eq!(Some(String::from("a")).pick("a"), None);
    let many = vec![String::from("a")];
    assert_eq!(many.pick("b"), ["a", "b"]);
    assert!(many.pick("a").is_empty() && many.keeps() && !String::new().keeps());
}

#[test]
fn search_ignores_accents_and_order() {
    assert!(fits("Éva Müller Design", "design eva") && fits("Anything", "  ") && !fits("Ada", "adam"));
}

#[test]
fn it_speaks_fifteen_languages() {
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        for which in [MenuWord::Search, MenuWord::Nothing, MenuWord::Back, MenuWord::Again, MenuWord::New, MenuWord::Options, MenuWord::Chosen, MenuWord::Outside, MenuWord::Up] {
            assert!(!word(Some(lang), which).is_empty(), "{lang} {which:?}");
        }
        assert!(word(Some(lang), MenuWord::Chosen).contains("{n}"), "{lang}");
    }
    assert_eq!(word(Some("de-AT"), MenuWord::Back), "Zurück");
    assert_eq!(word(Some("xx"), MenuWord::Back), "Back");
}

#[test]
fn nothing_inside_and_very_much_inside() {
    assert!(html(|| dropdown!("Empty")).contains("role=\"menu\""));
    let page = html(|| dropdown!("Many", cols: 99, items: (0..600).map(|at| menurow(format!("Row {at}"))).collect::<Vec<_>>()));
    assert_eq!(body(&page).matches("role=\"menuitem\"").count(), 600);
}
