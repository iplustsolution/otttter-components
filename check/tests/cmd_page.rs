#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn draw(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

#[test]
fn the_old_shapes_are_sound_html() {
    let page = draw(|| {
        let (text, open) = (state(String::new()), state(false));
        div![
            command!("Search", items: ["New", "Open"], keys: "mod+k", bind: text),
            command!(items: vec!["a", "b"], hrefs: ["/a", "javascript:x"], open: open, footer: span!["Foot"], trigger: btn!("Go")),
        ]
    });
    for wanted in ["role=\"combobox\"", "aria-activedescendant=", "role=\"listbox\"", "popovertarget=", "id=\"command-", "aria-keyshortcuts=\"Meta+k Control+k\""] {
        assert!(page.contains(wanted), "{wanted}");
    }
    assert!(!page.contains("javascript:"));
}

#[test]
fn a_palette_in_the_page_is_sound_html() {
    let page = draw(|| command!(inline, preview, calc, aurora, title: "One", items: [cmdrow("A").icon(icons::plus()).about("x").fact("a", "b").acts(["Copy"]), cmdrow("B").avatar("Mira O").on(true), cmdrow("C").color("#ff0000").off("No")]));
    assert!(page.contains("ot-cm-side") && page.contains("ot-cm-acts"));
}

#[test]
fn a_bar_and_a_grid_are_sound_html() {
    draw(|| command!(bar, dense, sky, title: "Two", items: [("Name", "Text")], onrun: drop));
    draw(|| command!(grid, columns: 4, neon, items: [cmdrow("Wave").sign("👋")], onsearch: |_| {}, onask: |_| {}, oncreate: |_| {}, results: Vec::<CmdRow>::new()));
}

#[test]
fn looks_and_children_are_sound_html() {
    draw(|| command!(spotlight, glass, blur, persistent, lang: "ar", voice, history, global, multiple, onpick: |_| {}, items: Vec::<String>::new()));
    draw(|| command!(terminal, no_foot, no_close, items: ["x"], item!("Child", icon: icons::moon(), onclick: || {})));
}

#[test]
fn text_is_always_text() {
    let page = draw(|| command!("<b>x</b>", inline, title: "\"><script>", items: [cmdrow("<img src=x onerror=alert(1)>").text("</style><script>alert(1)</script>").group("<i>")]));
    assert!(!page.contains("<script>") && !page.contains("<img src=x") && !page.contains("<i>"));
}
