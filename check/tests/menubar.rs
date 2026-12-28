#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::menu::Stroke;
use otttter_components::kit::menubar::live::{caps, chord, crowded, entered, letters, split};
use otttter_components::kit::menubar::{BarSpot, BarWay, Rail, Seat};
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
        assert!(!last.contains(" style=\"") && !last.contains("data-bar-by"), "{last}");
        for css in last.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
            assert_eq!(css.matches('{').count(), css.matches('}').count());
            assert_eq!(css.matches('(').count(), css.matches(')').count());
        }
    }
    last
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

fn rail(words: &[&str], off: &[usize], mirrored: bool) -> Rail {
    let names: Vec<(String, Option<char>)> = words.iter().map(|word| (word.to_string(), None)).collect();
    let spots = letters(&names, true).into_iter().zip(words).enumerate().map(|(at, (letter, word))| BarSpot { panel: format!("p{at}"), trigger: format!("t{at}"), word: word.to_string(), letter, off: off.contains(&at), ..BarSpot::default() });
    Rail { spots: spots.collect(), mirrored }
}

#[test]
fn the_old_way_of_writing_still_draws_a_bar() {
    let page = body(&page(|| menubar!(plain, label: "Notes menu", id: "notes", class: "rounded-full", barmenu!("File", id: "file", trigger_class: "text-white", panel_class: "min-w-[16rem]", item!("New", keys: "⌘N"), sep!(), item!("Off", disabled)), barmenu!("Format", end, item!("Bold")))));
    for part in ["role=\"menubar\"", "aria-label=\"Notes menu\"", "id=\"notes\"", "rounded-full", "popovertarget=\"file\"", "popover=\"auto\"", "id=\"file-item-0\"", "text-white", "min-w-[16rem]", "data-paint=\"ghost\"", "role=\"separator\""] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert!(!page.contains("ot-mb-burger") && !page.contains("ot-mb-eye"), "{page}");
}

#[test]
fn a_menu_the_page_opens_is_drawn_open() {
    let page = body(&page(|| {
        let open = state(true);
        menubar!(barmenu!("Held", id: "held", open: open, item!("One")), barmenu!("Go", href: "/go"), barmenu!("Bad", href: "javascript:alert(1)", item!("Two")))
    }));
    assert!(page.contains("data-open=\"true\"") && page.contains("aria-expanded=\"true\""), "{page}");
    assert!(page.contains("href=\"/go\"") && !page.contains("javascript:"), "{page}");
}

#[test]
fn a_bar_from_data_has_every_menu() {
    let page = body(&page(|| menubar!(id: "bar", items: [barset("File", [menurow("New").keys("⌘N"), menuline(), menurow("Quit")]), barset("View", [menurow("Zoom")]).badge(2), barset("Tools", [menurow("Run")]).disabled(true), barlink("Help", "/help")], onpick: |_: String| {})));
    for part in ["id=\"bar-m0\"", "id=\"bar-m1\"", "id=\"bar-m2-trigger\"", "href=\"/help\"", "Quit", "Zoom", "ot-mb-n"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert_eq!(page.matches("role=\"menu\"").count(), 3, "{page}");
}

#[test]
fn the_app_parts_are_there_when_asked() {
    let page = body(&page(|| menubar!(barmenu!("File", item!("New")), barmenu!("Edit", item!("Undo")), mac, search, letters, title: "<b>Notes</b>", edited, status: "Saving", busy, start: "S", end: "E")));
    for part in ["ot-mb-dots", "ot-mb-title", "&lt;b&gt;Notes", "aria-label=\"Edited\"", "role=\"status\"", "ot-mb-spin", "role=\"search\"", "role=\"combobox\"", "data-look=\"mac\"", "data-full", "data-eye=\"on\"", "<u>F</u>"] {
        assert!(page.contains(part), "{part} in {page}");
    }
}

#[test]
fn a_long_bar_folds_and_scroll_keeps_it_whole() {
    let long = body(&page(|| menubar!(id: "long", barmenu!("Selection", item!("A")), barmenu!("Terminal", item!("B")), barmenu!("Preferences", item!("C")), barmenu!("Extensions", item!("D")), barmenu!("Window", item!("E")))));
    assert!(long.contains("popovertarget=\"long-row\"") && long.contains("id=\"long-row-hide\"") && long.contains("data-sheet"), "{long}");
    let kept = body(&page(|| menubar!(scroll, barmenu!("Selection", item!("A")), barmenu!("Terminal", item!("B")), barmenu!("Preferences", item!("C")), barmenu!("Extensions", item!("D")), barmenu!("Window", item!("E")))));
    assert!(!kept.contains("ot-mb-burger"), "{kept}");
    assert!(crowded(&vec!["Preferences".to_string(); 5]) && !crowded(&["File".to_string(), "Edit".to_string()]));
}

#[test]
fn arrows_walk_the_bar_and_skip_what_is_off() {
    let bar = rail(&["File", "Edit", "View", "Help"], &[1], false);
    assert_eq!((bar.on_bar(0, "ArrowRight", false), bar.on_bar(0, "ArrowLeft", false)), (Some(2), Some(3)));
    assert_eq!((bar.on_bar(2, "Home", false), bar.on_bar(0, "End", false)), (Some(0), Some(3)));
    assert_eq!((bar.on_bar(0, "h", false), bar.on_bar(0, "h", true), bar.on_bar(0, "e", false)), (Some(3), None, None));
    assert_eq!((bar.near(1), bar.near(9), bar.near(2)), (0, 0, 2));
    assert_eq!(rail(&["A", "B", "C"], &[], true).on_bar(0, "ArrowRight", false), Some(2));
    assert_eq!(rail(&["A", "B"], &[0, 1], false).on_bar(0, "ArrowRight", false), None);
    assert_eq!(Rail::default().on_bar(0, "ArrowRight", false), None);
}

#[test]
fn arrows_inside_a_menu_go_to_the_next_one() {
    let bar = rail(&["File", "Edit", "View"], &[], false);
    let row = Seat { first: true, last: true, ..Seat::default() };
    assert_eq!((bar.within(0, "ArrowRight", row), bar.within(0, "ArrowLeft", row)), (Some(BarWay::To(1)), Some(BarWay::To(2))));
    assert_eq!(bar.within(0, "ArrowRight", Seat { opens: true, ..row }), None);
    let deep = Seat { deep: true, ..row };
    assert_eq!((bar.within(0, "ArrowRight", deep), bar.within(0, "ArrowLeft", deep), bar.within(0, "Escape", deep)), (Some(BarWay::To(1)), None, None));
    assert_eq!((bar.within(0, "Escape", row), bar.within(0, "Tab", deep), bar.within(0, "ArrowDown", row)), (Some(BarWay::Out), Some(BarWay::Leave), None));
}

#[test]
fn alt_and_a_letter_open_a_menu() {
    let bar = rail(&["File", "Edit", "Format"], &[1], false);
    let press = |key: &str, code: &str, alt, ctrl| Stroke { key: key.into(), code: code.into(), alt, ctrl, ..Stroke::default() };
    assert_eq!(bar.summon(&press("f", "KeyF", true, false)), Some(0));
    assert_eq!(bar.summon(&press("ø", "KeyO", true, false)), Some(2));
    assert_eq!(bar.summon(&press("e", "KeyE", true, false)), None);
    assert_eq!(bar.summon(&press("f", "KeyF", false, false)), None);
    assert_eq!(bar.summon(&press("f", "KeyF", true, true)), None);
}

#[test]
fn letters_are_chosen_once_each() {
    let names = [("File".to_string(), None), ("Format".to_string(), Some('F')), ("Edit".to_string(), None)];
    assert_eq!(letters(&names, true), [Some('i'), Some('F'), Some('E')]);
    assert_eq!(letters(&names, false), [None, Some('F'), None]);
    assert_eq!(split("Édit", 'é'), Some((String::new(), "É".into(), "dit".into())));
    assert_eq!(split("File", 'z'), None);
}

#[test]
fn keys_read_right_on_every_machine() {
    assert_eq!((caps("⇧⌘Z", Some(false)), caps("⇧⌘Z", Some(true))), ("Ctrl+Shift+Z".into(), "⇧⌘Z".into()));
    assert_eq!((caps("mod+s", Some(true)), caps("mod+s", Some(false))), ("⌘S".into(), "Ctrl+S".into()));
    assert_eq!((caps("⌘+", Some(false)), caps("⌘+", None), caps("F5", Some(false))), ("Ctrl++".into(), "⌘+".into(), "F5".into()));
    let save = chord("⌘S").expect("a chord");
    assert!(save.hit(&Stroke { key: "s".into(), code: "KeyS".into(), ctrl: true, ..Stroke::default() }) || save.hit(&Stroke { key: "s".into(), code: "KeyS".into(), meta: true, ..Stroke::default() }));
    assert!(chord("").is_none());
}

#[test]
fn a_resting_mouse_does_not_open_twice() {
    assert!(entered((usize::MAX, 0.0), 0, 10.0) && entered((0, 10.0), 1, 20.0));
    assert!(!entered((1, 10.0), 1, 20.0) && entered((1, 10.0), 1, 500.0));
}
