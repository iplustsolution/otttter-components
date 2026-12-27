#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::feature::scene::{known, scene, SCENES};
use otttter_components::kit::feature::set::spans;
use otttter_components::kit::{Feature, Features};
use otttter_components::{btn, feature, features, icons, perk, Perk};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn sound(page: &str) {
    let problems = rules::problems(&Page::parse(page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["SPRING", " OUT", "PLAY", "CALM"] {
            assert!(!css.contains(token), "{token}");
        }
    }
    assert!(!page.contains(" style="), "{page}");
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    sound(&page);
    page
}

fn handler(node: &Node, name: &str, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, name, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == name && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, name, wanted)),
        _ => None,
    }
}

fn chosen(page: &str) -> Vec<String> {
    Page::parse(page).all().filter(|(_, one)| one.attr("type") == Some("radio") && one.has("checked")).filter_map(|(_, one)| one.attr("value").map(str::to_string)).collect()
}

#[test]
fn plain_stays_plain() {
    let plain = page(|| feature!(icon: icons::zap(), title: "Fast", text: "At once", boxed, violet, lg, gradient));
    assert!(plain.starts_with("<div class=\"group/feature relative flex"));
    for heavy in ["<style", "data-", "--ft-", "ot-ft-"] {
        assert!(!plain.contains(heavy), "{heavy} in {plain}");
    }
    assert!(plain.contains("<h3") && plain.contains("At once"));
    let own = page(|| feature!(title: "A", level: 2, id: "me", class: "p-0", title_class: "text-rose-600", text_class: "italic", text: "B", p!["Inside"]));
    assert!(own.contains("<h2") && own.contains("id=\"me\"") && own.contains("p-0") && own.contains("text-rose-600") && own.contains("italic") && own.contains("Inside"));
    assert!(page(|| feature!(title: "Docs", href: "/docs", "target": "_blank")).starts_with("<a class="));
    let pressed = otttter_reactivity::Scope::new().render(|| feature!(title: "Pick", boxed, onclick: || hear("plain")));
    handler(&pressed, "click", "Pick").expect("a click").call(Event::default());
    assert_eq!(heard(), ["plain"]);
}

#[test]
fn every_scene_is_drawn_and_unknown_ones_fall_back() {
    for name in SCENES {
        let drawn = scene(name);
        assert!(drawn.contains(&format!("ot-ft-s-{name}")) && drawn.len() > 1_500, "{name} {}", drawn.len());
        assert!(!drawn.contains(" id=") && !drawn.contains(" style=") && !drawn.contains("url("), "{name}");
        assert_eq!(drawn.matches("<g").count(), drawn.matches("</g>").count(), "{name}");
    }
    assert_eq!((known(" Globe "), known("nothing")), ("globe", "speed"));
    page(|| {
        div![
            feature!(title: "1", scene: "speed"), feature!(title: "2", scene: "secure"), feature!(title: "3", scene: "globe", live), feature!(title: "4", scene: "graph"),
            feature!(title: "5", scene: "sync"), feature!(title: "6", scene: "edge"), feature!(title: "7", scene: "ai"), feature!(title: "8", scene: "code"),
            feature!(title: "9", scene: "team"), feature!(title: "10", scene: "deploy"), feature!(title: "11", scene: "search"), feature!(title: "12", scene: "notify"),
        ]
    });
}

#[test]
fn a_link_with_a_call_and_buttons_never_nests() {
    let link = page(|| feature!(title: "Edge", text: "Near", scene: "edge", href: "/edge", "target": "_blank", cta: "Read more", tip: "Forty places", btn!("Try")));
    assert_eq!(link.matches("<a ").count(), 1);
    let inside = link.split("<a ").nth(1).unwrap().split("</a>").next().unwrap();
    assert!(inside.contains("target=\"_blank\"") && inside.contains("href=\"/edge\"") && !inside.contains("<button"));
    assert!(link.contains("popovertarget"));
    let call = page(|| feature!(title: "Edge", cta: "Start", onclick: || hear("go")));
    assert!(call.contains("<button") && !call.contains("<a "));
    let other = page(|| feature!(title: "Edge", cta: "Start", cta_href: "/start"));
    assert!(other.contains("href=\"/start\""));
    assert!(!page(|| feature!(title: "Later", href: "/no", cta: "Soon", soon)).contains("href="));
}

#[test]
fn words_reach_the_page() {
    let all = page(|| feature!(icon: icons::zap(), title: "All", text: "Text", eyebrow: "Over", badge: "New", status: "beta", points: ["One", "~Two"], stat: "12 ms", stat_text: "median", tags: ["Edge"], logos: ["Northwind"], quote: "Good", by: "Mira", shortcut: "cmd+shift+k", number: "01", center));
    for word in ["Over", "New", "Beta", "One", "Not included: ", "12 ms", "median", "Edge", "Northwind", "Good", "Mira", "\u{2318}", "\u{21e7}", ">K<", "01"] {
        assert!(all.contains(word), "{word}");
    }
    let code = page(|| feature!(title: "Code", code: "let site = \"new\"; // ready\nserve(site)"));
    assert!(code.contains("data-ft-mock=\"editor\"") && code.contains("<i>&quot;new&quot;</i>") | code.contains("<i>\"new\"</i>") && code.contains("<u>// ready</u>") && code.contains("<b>serve</b>"));
    assert!(page(|| feature!(title: "Shell", code: "$ otttter dev\nready")).contains("data-ft-mock=\"terminal\""));
    let talk = page(|| feature!(title: "Chat", talk: [("You", "Hi"), ("Bot", "Hello"), ("Bot", "...")]));
    assert!(talk.contains("data-me") && talk.contains("Bot is typing"));
    assert!(page(|| feature!(title: "Phone", demo: p!["Inside"], mock: "phone")).contains("data-ft-mock=\"phone\""));
    assert!(page(|| feature!(title: "Hidden", scene: "ai", locked)).contains("Locked"));
}

#[test]
fn spans_fill_every_row() {
    for count in 1..40 {
        let all = spans(count);
        assert_eq!(all.len(), count);
        let mut row = 0;
        for span in all {
            row += span;
            assert!(row <= 6, "{count}");
            row %= 6;
        }
        assert_eq!(row, 0, "{count}");
    }
}

#[test]
fn every_set_draws() {
    fn six() -> Vec<Perk> {
        ["speed", "secure", "globe", "graph", "sync", "ai"].into_iter().map(|name| perk(name).scene(name).text("Text").icon(icons::zap())).collect()
    }
    page(|| features!(items: six(), title: "Why", eyebrow: "Features", text: "Because", highlight, focus, stagger));
    page(|| features!(items: six(), bento, live));
    page(|| features!(items: six(), alternate));
    page(|| features!(items: six(), scroll));
    page(|| features!(items: six(), connected));
    page(|| features!(items: six(), carousel, min: 280));
    page(|| features!(items: six(), timeline));
    page(|| features!(items: six(), tabs, side));
    page(|| features!([], bento));
    let lined = page(|| features!([(icons::zap(), "Fast", "At once"), (icons::lock(), "Safe", "Always")], lined, cols: 2));
    assert!(lined.contains("data-ft-lined"));
    let twice = page(|| features!(items: six(), marquee, seconds: 20));
    assert!(twice.contains("inert") && twice.contains("aria-hidden=\"true\""));
    let sky = page(|| features!(items: (0..12).map(|at| perk(format!("App {at}")).icon(icons::zap()).text("Works")).collect::<Vec<_>>(), orbit, hub: icons::star()));
    assert!(sky.contains("data-ft-two") && sky.contains("App 11: Works"));
    let table = page(|| features!([perk("Sign in").cells(["yes", "no", "Extra"]), perk("Help")], compare, against: ["Acme", "Rivals", "By hand"]));
    assert!(table.matches("<td").count() == 6 && table.contains("Extra") && table.contains("scope=\"row\""));
    let level = page(|| features!(["One"], title: "Top", level: 1));
    assert!(level.contains("<h1") && level.contains("<h2"));
}

#[test]
fn tabs_need_no_state_until_they_run_alone() {
    let light = page(|| features!([perk("One").scene("ai"), perk("Two").scene("team")], tabs, open: 1));
    assert_eq!(chosen(&light), ["Two"]);
    assert!(!light.contains("data-ft-pace=") && !light.contains("class=\"ot-ft-hold"));
    let own = page(|| features!([perk("One"), perk("Two")], tabs, p!["First stage"], p!["Second stage"]));
    assert!(own.contains("First stage") && own.contains("Second stage"));

    fn view() -> Node {
        let now = state(String::from("Two"));
        features!([perk("One").scene("ai"), perk("Two").scene("team"), perk("Three").scene("code")], tabs, autoplay: 5, bind: now, change: hear)
    }
    let scope = otttter_reactivity::Scope::new();
    let see = || {
        let shown = scope.render(view).to_string();
        sound(&shown);
        chosen(&shown)
    };
    assert_eq!(see(), ["Two"]);
    let fire = |name: &str, wanted: &str, event: Event| handler(&scope.render(view), name, wanted).expect("a handler").call(event);
    fire("animationend", "next", Event::default());
    assert_eq!(see(), ["Three"]);
    fire("animationend", "next", Event::default());
    assert_eq!(see(), ["One"]);
    fire("change", "value=\"Two\"", Event { value: "Two".into(), checked: true, ..Event::default() });
    assert_eq!(see(), ["Two"]);
    assert_eq!(heard(), ["Three", "One", "Two"]);
}

#[test]
fn many_in_a_loop_and_one_in_an_if() {
    let scope = otttter_reactivity::Scope::new();
    for on in [true, false, true] {
        let shown = scope.render(|| div![(0..200).map(|at| feature!(title: format!("Feature {at}"), text: "Text")).collect::<Vec<_>>(), on.then(|| feature!(title: "Shown", scene: "sync", live))]);
        assert_eq!(shown.to_string().contains("Shown"), on);
    }
}

#[test]
fn a_skin_brings_its_own_ink() {
    for shown in [page(|| feature!(title: "Dark", text: "Text", terminal)), page(|| feature!(title: "Light", text: "Text", neon))] {
        let root = shown.split("ot-ft group/feature").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default();
        assert!(root.contains("--ft-m") && !root.contains("text-"), "{root}");
        sound(&shown);
    }
}

#[test]
fn the_order_goes_round() {
    let set: Features<()> = Features { items: Some(["a", "b"].into()), ..Features::default() };
    assert_eq!((set.first(), set.after("a"), set.after("b"), set.after("gone")), ("a".into(), "b".into(), "a".into(), "a".into()));
    assert_eq!(Features::<()>::default().after("x"), "");
    assert!(!Feature::<()>::default().staged());
}
