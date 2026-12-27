#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::tip::{aloud, caps, painted, Trigger};
use otttter_components::kit::Tip;
use otttter_components::{btn, icons, iconbtn, tip, tipgroup, Color, Num};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
            assert_eq!(css.matches(open).count(), css.matches(close).count(), "{css}");
        }
    }
    assert!(!page.contains(" style="), "{page}");
    page
}

fn attr(html: &str, tag: &str, name: &str) -> Option<String> {
    Page::parse(html).elements.iter().find(|element| element.tag == tag).and_then(|element| element.attr(name).map(String::from))
}

fn bubble(html: &str) -> (String, Vec<(String, String)>) {
    let page = Page::parse(html);
    let (at, found) = page.all().find(|(_, element)| element.attr("id").is_some_and(|id| id.starts_with("tip-")) && !element.attr("id").unwrap().ends_with("-at")).expect("a bubble");
    (page.text(at), found.attrs.clone())
}

fn has(attrs: &[(String, String)], name: &str) -> Option<String> {
    attrs.iter().find(|(known, _)| known == name).map(|(_, value)| value.clone())
}

#[test]
fn a_plain_tooltip_is_only_classes() {
    let html = page(|| tip!("Copy", iconbtn!(icons::copy(), label: "Copy it")));
    assert!(!html.contains("<style") && !html.contains("data-o"), "{html}");
    let (text, attrs) = bubble(&html);
    assert_eq!(text.trim(), "Copy");
    assert_eq!(has(&attrs, "role").as_deref(), Some("tooltip"));
    assert_eq!(has(&attrs, "popover").as_deref(), Some("hint"));
    let id = has(&attrs, "id");
    assert_eq!(attr(&html, "button", "aria-describedby"), id);
    assert_eq!(attr(&html, "button", "interestfor"), id);
    assert_eq!(attr(&html, "button", "popovertarget"), None);
    assert_eq!(attr(&html, "button", "aria-label").as_deref(), Some("Copy it"));
}

#[test]
fn the_text_is_never_html() {
    let html = page(|| tip!("<b onclick=x>hi</b>", title: "<i>t</i>", code: "<script>", more: "<u>m</u>", steps: ["<s>1</s>"], btn!("x")));
    for raw in ["<b onclick", "<script>", "<u>", "<s>", "<i>t"] {
        assert!(!html.contains(raw), "{raw} in {html}");
    }
}

#[test]
fn unsafe_addresses_are_not_drawn() {
    for bad in ["javascript:alert(1)", " JaVa\tScript:alert(1)", "data:text/html,x", "vbscript:x", "java\u{0}script:x"] {
        let mut tip = Tip::<()> { title: Some("T".into()), link: Some(("Go", bad).into()), image: Some(bad.into()), avatar: Some(bad.into()), ..Default::default() };
        let inside = tip.inside(None);
        let css = tip.css("t", &inside);
        assert!(!css.contains(".ot-tt-a{") && !css.contains("ot-tt-pic"), "{bad}: {css}");
    }
    let html = page(|| tip!("x", title: "T", link: ("Docs", "https://example.com/a"), btn!("x")));
    assert!(html.contains("rel=\"noopener noreferrer\"") && html.contains("https://example.com/a"), "{html}");
    let html = page(|| tip!(colors: ["url(//evil.example/x)", "red\"/><script>", "#ff7a18"], btn!("x")));
    assert!(!html.contains("evil") && !html.contains("<script") && html.contains("fill=\"#ff7a18\""), "{html}");
}

#[test]
fn what_it_stands_on_decides_how_it_opens() {
    let settled = |tag: &str, off, linked, own, held| {
        let mut tip = Tip::<()>::default();
        tip.settle(tag, off, linked, own, held);
        tip.trigger.unwrap()
    };
    assert_eq!(settled("button", false, false, false, false), Trigger::Native);
    assert_eq!(settled("a", false, true, false, false), Trigger::Native);
    assert_eq!(settled("a", false, false, false, false), Trigger::Thing);
    assert_eq!(settled("span", false, false, false, false), Trigger::Thing);
    assert_eq!(settled("button", true, false, false, false), Trigger::Off);
    assert_eq!(settled("button", false, false, true, false), Trigger::Pressed);
    assert_eq!(settled("button", false, false, false, true), Trigger::Held);
}

#[test]
fn a_disabled_button_still_explains() {
    let html = page(|| tip!("Ask an owner", btn!("Delete", disabled)));
    let tab = Page::parse(&html);
    let wrap = &tab.elements.iter().find(|element| element.has("tabindex")).expect("a stop for the keyboard");
    assert_eq!(wrap.attr("tabindex"), Some("0"));
    assert_eq!(wrap.attr("aria-describedby").map(String::from), has(&bubble(&html).1, "id"));
    assert!(!page(|| tip!("Fine", btn!("Delete", disabled: false))).contains("tabindex"));
}

#[test]
fn a_word_and_a_help_mark_are_buttons_that_open_on_a_tap() {
    for view in [(|| tip!("Why", on: "word")) as fn() -> Node, || tip!("Why", help), || tip!("Why", tap, btn!("x"))] {
        let html = page(view);
        assert_eq!(attr(&html, "button", "popovertarget"), has(&bubble(&html).1, "id"));
        assert_eq!(attr(&html, "button", "popovertargetaction").as_deref(), Some("show"));
        assert_eq!(attr(&html, "button", "type").as_deref(), Some("button"));
    }
    assert_eq!(attr(&page(|| tip!("Warum", help, lang: "de")), "button", "aria-label").as_deref(), Some("Hilfe"));
}

#[test]
fn the_hint_can_be_the_name() {
    let html = page(|| tip!("Bold", as_label, btn!("B")));
    assert_eq!(attr(&html, "button", "aria-labelledby"), has(&bubble(&html).1, "id"));
    assert_eq!(attr(&html, "button", "aria-describedby"), None);
}

#[test]
fn a_card_with_a_link_is_a_group_and_not_a_tooltip() {
    let html = page(|| tip!("Text", link: ("More", "/a"), btn!("x")));
    assert_eq!(has(&bubble(&html).1, "role").as_deref(), Some("group"));
    assert!(html.contains("href=\"/a\"") && !html.contains("_blank"), "{html}");
}

#[test]
fn shortcuts_are_drawn_for_both_systems_and_read_once() {
    assert_eq!(aloud(&caps("mod+shift+n")), "\u{2318}/Ctrl + Shift + N");
    assert_eq!(aloud(&caps("⌘S")), "\u{2318} + S");
    assert_eq!(aloud(&caps("/")), "/");
    assert_eq!(aloud(&caps("ctrl++")), "Ctrl + +");
    assert_eq!(aloud(&caps("esc")), "Esc");
    assert_eq!(aloud(&caps("")), "");
    for view in [(|| tip!("New", keys: "mod+K", btn!("x"))) as fn() -> Node, || tip!("New", kbd: "mod+K", btn!("x"))] {
        let (text, _) = bubble(&page(view));
        assert_eq!(text.matches("Ctrl").count(), 1, "{text}");
        assert_eq!(text.matches('K').count(), 1, "{text}");
    }
}

#[test]
fn waits_go_to_the_nearest_step_and_odd_numbers_are_harmless() {
    let wrap = |wait: f64, linger: f64| Tip::<()> { wait: Some(Num::from(wait)), linger: Some(Num::from(linger)), ..Default::default() }.wrap_classes();
    assert!(wrap(290.0, 480.0).contains("hover:[--tt-w:var(--tt-g,.3s)]") && wrap(290.0, 480.0).contains("[--tt-e:.5s]"));
    assert!(wrap(-5.0, -5.0).contains("hover:[--tt-w:0s]") && !wrap(-5.0, -5.0).contains("[--tt-e:"));
    assert!(wrap(1e12, 1e12).contains("1.2s"));
    assert!(wrap(f64::NAN, f64::NAN).contains("70ms"));
    let html = page(|| tip!("x", progress: f64::NAN, rating: f64::INFINITY, chart: [f64::NAN, 1.0], trend: f64::NAN, timer: f64::NAN, value: "7", btn!("x")));
    assert!(!html.contains("NaN") && !html.contains("inf%"), "{html}");
    let html = page(|| tip!("x", progress: 400, rating: -3, chart: [5, 5, 5], steps: Vec::<String>::new(), btn!("x")));
    assert!(html.contains("100%") && !html.contains("NaN"), "{html}");
}

#[test]
fn every_place_has_its_own_spot_and_a_way_out() {
    let mut seen = std::collections::HashSet::new();
    for side in ["top", "bottom", "left", "right"] {
        for align in ["start", "center", "end"] {
            let mut tip = Tip::<()>::default();
            for word in [side, align] {
                tip.look.set_in(word, Tip::<()>::WORDS);
            }
            let shell = tip.shell_classes();
            let area = shell.split(' ').find(|class| class.starts_with("[position-area:")).expect("an area").to_string();
            assert!(area.contains(side) && shell.contains("[position-try-fallbacks:flip-"), "{shell}");
            assert!(seen.insert(area), "{shell}");
            assert!(!tip.arrows().is_empty());
        }
    }
    let mut none = Tip::<()>::default();
    none.look.set_in("no_arrow", Tip::<()>::WORDS);
    assert!(none.arrows().is_empty());
}

#[test]
fn the_arrow_wears_what_the_bubble_wears() {
    for color in Color::ALL {
        let mut tip = Tip::<()>::default();
        tip.look.color = Some(color);
        let fill = painted(&tip.body_classes());
        assert!(!fill.is_empty() && tip.arrows().last().unwrap().ends_with(&fill), "{color:?} {fill}");
    }
    let tip = Tip::<()> { tip_class: Some("bg-pink-500".into()), ..Default::default() };
    assert!(tip.arrows().last().unwrap().contains("bg-pink-500") && !tip.arrows().last().unwrap().contains(" bg-stone-900"), "{:?}", tip.arrows());
}

#[test]
fn old_ways_of_writing_keep_working() {
    let html = page(|| tip!("Fancy", span!["word"], class: "underline", tip_class: "text-xl"));
    assert!(html.contains("underline") && html.contains("text-xl"), "{html}");
    let html = page(|| {
        let shown = state(true);
        tip!(text: String::from("Open"), open: shown, btn!("x"), light, delay, wrap, no_arrow, square)
    });
    let (_, attrs) = bubble(&html);
    assert_eq!(has(&attrs, "data-open").as_deref(), Some("true"));
    let html = page(|| tip!("Mine", id: "mine", btn!("x")));
    assert_eq!(attr(&html, "button", "aria-describedby").as_deref(), Some("mine"));
}

#[test]
fn only_what_is_used_is_sent() {
    let html = page(|| tip!("2 of 3", progress: 70, btn!("x")));
    assert!(html.contains(".ot-tt-bar{") && !html.contains(".ot-tt-ch{") && !html.contains(".ot-tt-pic{"), "{html}");
    let html = page(|| tip!("x", timer: 5, btn!("x")));
    assert!(html.contains("[data-s=\"5\"]{animation-duration:5s}"), "{html}");
    let html = page(|| tip!("Copy", copy: "secret-text", btn!("x")));
    assert!(!html.contains("secret-text") && html.contains("role=\"status\""), "{html}");
}

#[test]
fn two_hundred_stay_small() {
    let html = page(|| div![(0..200).map(|at| tip!(text: format!("Row {at}"), span!["x"])).collect::<Vec<Node>>()]);
    assert_eq!(html.matches("role=\"tooltip\"").count(), 200);
    assert!(html.len() < 200 * 3300, "{} each", html.len() / 200);
}

#[test]
fn a_group_waits_once_and_glides_when_told() {
    let html = page(|| tipgroup!(tip!("One", btn!("1")), tip!("Two", btn!("2"))));
    assert!(html.contains("[--tt-g:.4s]") && !html.contains("<style"), "{html}");
    let html = page(|| tipgroup!(glide, wait: 0, tip!("One", btn!("1")), tip!("Two", btn!("2"))));
    assert!(html.contains("ot-tt-gl") && html.contains("[--tt-g:0s]") && html.matches("<style").count() == 1, "{html}");
}
