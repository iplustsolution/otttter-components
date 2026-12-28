#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::navbar::live::{closers, Cue, Ride};
use otttter_components::kit::navbar::words::{word, BarWord};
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

#[test]
fn the_old_way_of_writing_draws_one_set_of_links_and_a_menu_button() {
    let page = body(&html(|| navbar!(brand: "Acme", home: "/start", navlink!("Docs", "/docs"), navlink!("Blog", "/blog", active), end: btn!("Sign in", sm))));
    for part in ["<header", "aria-label=\"Main\"", "href=\"/start\"", "aria-label=\"Menu\"", "data-close=\"true\"", "Sign in"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert_eq!(page.matches("href=\"/docs\"").count(), 1, "{page}");
    assert_eq!(page.matches("aria-current=\"page\"").count(), 1, "{page}");
    assert!(page.contains("data-nb-at=\"md\"") && page.contains("data-nb-mark=\"pill\"") && page.contains("data-nb-lay=\"start\""), "{page}");
}

#[test]
fn a_navlink_is_what_it_always_was() {
    let page = html(|| navlink!("Docs", "/docs", icon: icons::house(), badge: "4", external));
    for part in ["data-navlink=\"true\"", "data-icon=\"true\"", "data-badge=\"true\"", "target=\"_blank\"", "rel=\"noopener noreferrer\"", "min-w-0 truncate"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert!(!page.contains("data-note") && !page.contains("aria-current"), "{page}");
    assert!(!html(|| navlink!("Off", "/off", disabled)).contains("href="));
    assert!(html(|| navlink!("Docs")).contains("href=\"#\""));
    assert!(html(|| navlink!("Docs", "/docs", text: "Read them")).contains("Read them"));
}

#[test]
fn a_dangerous_address_is_refused_everywhere() {
    let page = html(|| {
        navbar!(brand: "Acme", home: "javascript:alert(1)", notice: "News", notice_href: "java\nscript:alert(2)",
        items: [
            navitem("A", "javascript:alert(3)"),
            navlist("B", [navitem("C", " data:text/html,x")]).promo(navpromo("D", "E", "vbscript:x").picture("javascript:y")).foot("F", "javascript:z"),
        ],
        navlink!("G", "JavaScript:alert(4)"))
    });
    for bad in ["alert(", "data:text", "vbscript", "javascript:"] {
        assert!(!page.to_lowercase().contains(bad), "{bad} in {page}");
    }
}

#[test]
fn items_make_links_panels_and_the_current_mark() {
    let page = body(&html(|| {
        navbar!(brand: "Acme", id: "bar", current: "price",
        items: [
            navlist("Products", [navset("Build", [("Editor", "/editor")]), navset("Run", [("Hosting", "/hosting")])]),
            navitem("Pricing", "/pricing").id("price"),
            navitem("Careers", "/careers").disabled(true),
        ])
    }));
    for part in ["name=\"ot-nb\"", "id=\"bar-s0\"", "data-cols=\"2\"", "data-nb-mega=\"true\"", "aria-label=\"Build\"", "href=\"/editor\"", "aria-disabled=\"true\""] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert_eq!(page.matches("aria-current=\"page\"").count(), 1, "{page}");
    assert!(!page.contains("href=\"/careers\""), "{page}");
}

#[test]
fn columns_come_from_the_rows() {
    assert_eq!(navlist("A", [("a", "/a"), ("b", "/b")]).columns(), 1);
    assert_eq!(navlist("A", (0..8).map(|at| (at.to_string(), "/a")).collect::<Vec<_>>()).columns(), 2);
    assert_eq!(navlist("A", [navset("x", [("a", "/a")]), navset("y", [("b", "/b")]), navset("z", [("c", "/c")])]).columns(), 3);
    assert_eq!(navlist("A", [("a", "/a")]).cols(9).columns(), 4);
}

#[test]
fn split_puts_half_the_links_on_each_side() {
    let page = body(&html(|| navbar!(brand: "Acme", split, items: [("A", "/a"), ("B", "/b"), ("C", "/c")])));
    let (first, second) = page.split_once("data-nb-second").expect("a second row");
    assert!(first.contains("/a") && first.contains("/b") && second.contains("/c"), "{page}");
}

#[test]
fn a_bar_without_links_has_no_menu() {
    let page = body(&html(|| navbar!(brand: "Acme", tools: "x")));
    assert!(!page.contains("<details") && page.contains("ot-nb-tools"), "{page}");
}

#[test]
fn a_page_of_its_own_scrolls_in_a_frame() {
    let page = html(|| navbar!(brand: "Acme", sticky, page: p!["Hello"], height: 900));
    assert!(page.contains("ot-nb-scroll") && page.contains("--nb-view:60rem") && page.contains("Hello"), "{page}");
}

#[test]
fn the_style_sheet_has_no_marks_left() {
    for page in [html(|| navbar!(brand: "A", drawer, hover, spy, navlink!("B", "/b"))), html(|| navbar!(brand: "A", full, neon, collapse: "always", navlink!("B", "/b"))), html(|| navbar!(brand: "A", collapse: "never", navlink!("B", "/b")))] {
        let css = page.split_once("<style>").and_then(|(_, rest)| rest.split_once("</style>")).map(|(css, _)| css).unwrap_or_default();
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert!(!css.contains("@ ") && !css.contains("@[") && !css.contains("@:"));
    }
}

#[test]
fn the_bar_leaves_on_the_way_down_and_returns_on_the_way_up() {
    let mut ride = Ride::default();
    for to in [10.0, 40.0, 70.0] {
        ride = ride.roll(to);
        assert!(!ride.seen.hidden);
    }
    ride = ride.roll(76.0);
    assert!(!ride.seen.hidden);
    ride = ride.roll(300.0);
    assert!(ride.seen.hidden);
    ride = ride.roll(297.0);
    assert!(ride.seen.hidden);
    ride = ride.roll(290.0);
    assert!(!ride.seen.hidden);
    ride = ride.roll(295.0);
    assert!(!ride.seen.hidden);
    ride = ride.roll(400.0).roll(f64::NAN);
    assert!(ride.seen.hidden && ride.last == 400.0);
    ride = ride.roll(-30.0);
    assert!(!ride.seen.hidden && ride.last == 0.0);
}

#[test]
fn a_closed_notice_stays_closed() {
    let ride = Ride::default().shut();
    assert!(ride.seen.gone && ride.roll(500.0).seen.gone);
}

#[test]
fn every_act_has_one_name() {
    assert_eq!(Cue::of("pick:a:b", "", 0.0), Some(Cue::Pick("a:b".into())));
    assert_eq!(Cue::of("leave:bar bar-s0", "Escape", 0.0), Some(Cue::Leave("bar".into(), "bar-s0".into())));
    assert_eq!(Cue::of("leave:bar bar-s0", "a", 0.0), None);
    assert_eq!(Cue::of("shut", "", 0.0), Some(Cue::Shut));
    assert_eq!(Cue::of("roll", "", 9.0), Some(Cue::Roll(9.0)));
    assert_eq!(closers("bar"), ["bar-rest".to_string(), "bar-away".to_string()]);
}

#[test]
fn it_speaks_fifteen_languages() {
    let words = [BarWord::Main, BarWord::Menu, BarWord::Skip, BarWord::Close, BarWord::Notice, BarWord::Outside, BarWord::Page];
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        assert!(words.iter().all(|which| !word(Some(lang), *which).is_empty()), "{lang}");
    }
    assert_eq!(word(Some("de-AT"), BarWord::Menu), "Menü");
    assert_eq!(word(Some("xx"), BarWord::Menu), "Menu");
}
