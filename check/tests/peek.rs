#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::collections::HashSet;

use otttter::prelude::*;
use otttter_components::kit::peek::card::{goes, short, Kind};
use otttter_components::kit::peek::{scene, words};
use otttter_components::{avatar, hovercard, icons, person, Peek};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl FnOnce() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{}", problems.join("\n"), bare(&page));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    assert!(!page.contains(" style="), "{}", bare(&page));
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

fn of(kind: Kind) -> Peek {
    let full = Peek::person("nordlys/Harbour-plan.pdf").text("Some words.").picture("/a.avif").href("/a").facts([("One", "1")]).items([("09:00", "Stand-up"), ("10:00", "Tides")]);
    let full = full.tags(["bug", "maps"]).colors(["#1c1917", "nonsense"]).languages([("Rust", 0.7), ("CSS", 0.3)]).points([1, 4, 2, 6]).people([person("Ada Moss"), person("Ben Ito")]);
    let full = full.more_people(9).act("", "").link("More", "/more").verified(true).status("online").price("$1").was("$2").badge("New").rating(4.5).reviews(12).change(-2.0).progress(140);
    let mut full = full.date("2026-06-12").time("18:30").author("Ada Moss").hash("9f2c1ab77e").files(3).added(10).removed(2).checks(4).passed(3).signature("fn a() -> u8").source("https://a.example/b").playing(true);
    full.kind = kind;
    full
}

#[test]
fn an_old_use_still_works() {
    let page = page(|| {
        div![
            hovercard!(trigger: a![href: "/ada", "@ada"], title: "Ada Lovelace", p!["First programmer."]),
            hovercard!(trigger: "Pricing", end, delay, "Free while in beta."),
            hovercard!(trigger: avatar!("Ada Lovelace"), top, start, xl, pill, class: "mine", card_class: "bg-black p-2", id: "own", "Text"),
        ]
    });
    let html = bare(&page);
    assert!(html.contains("First programmer.") && html.contains("Free while in beta."), "{html}");
    assert!(html.contains("<a href=\"/ada\" interestfor="), "{html}");
    assert!(html.contains("data-at=\"bottom-end\"") && html.contains("data-at=\"top-start\"") && html.contains("data-wait=\"slow\""), "{html}");
    assert!(html.contains("id=\"own\"") && html.contains("popovertarget=\"own\"") && html.contains("aria-describedby=\"own\""), "{html}");
    assert!(html.contains("bg-black") && html.contains("p-2") && !html.contains("p-4 w-96"), "{html}");
    assert!(html.contains("mine"), "{html}");
}

#[test]
fn every_kind_is_valid_in_every_state() {
    for kind in Kind::ALL {
        let html = bare(&page(|| hovercard!(trigger: "word", card: of(kind))));
        assert!(html.contains(&format!("data-kind=\"{}\"", format!("{kind:?}").to_lowercase())), "{html}");
        assert!(html.contains("role=\"dialog\""), "{kind:?} {html}");
        page(|| hovercard!(trigger: "word", card: of(kind), loading));
        page(|| hovercard!(inline, card: of(kind), lang: "ar", skin: "paper"));
        let mut empty = Peek::person("");
        empty.kind = kind;
        page(|| hovercard!(inline, card: empty));
    }
}

#[test]
fn a_card_to_read_is_a_tooltip_and_one_to_use_is_a_dialog() {
    let read = bare(&page(|| hovercard!(trigger: "word", card: Peek::term("ebb").text("Out to sea."))));
    assert!(read.contains("role=\"tooltip\"") && read.contains("aria-describedby"), "{read}");
    let used = bare(&page(|| hovercard!(trigger: "word", card: Peek::person("Mira Solberg").follow(false))));
    assert!(used.contains("role=\"dialog\"") && used.contains("aria-label=\"Mira Solberg\"") && used.contains("aria-haspopup=\"dialog\""), "{used}");
    let own = bare(&page(|| hovercard!(trigger: "word", title: "Own", button!["Press"])));
    assert!(own.contains("role=\"dialog\""), "{own}");
    let gone = bare(&page(|| hovercard!(trigger: "word", card: Peek::person("Mira Solberg").follow(false), private)));
    assert!(gone.contains("role=\"tooltip\"") && !gone.contains("Follow"), "{gone}");
}

#[test]
fn bad_addresses_never_become_links() {
    for bad in ["javascript:alert(1)", " JaVaScRiPt:alert(1)", "java\nscript:alert(1)", "data:text/html,x", "vbscript:x", "//evil.example", "\\\\evil", "javascript&colon;x", ""] {
        assert_eq!(goes(bad), None, "{bad}");
        let html = bare(&page(|| hovercard!(inline, card: Peek::page("Title").href(bad).link("More", bad).source(bad))));
        assert!(!html.contains("href="), "{bad} {html}");
    }
    for good in ["/a", "#a", "a/b", "https://a.example/b?c=d", "?q=1"] {
        assert_eq!(goes(good).as_deref(), Some(good));
    }
}

#[test]
fn text_is_always_text() {
    for kind in Kind::ALL {
        let mut card = of(kind).text("<b>x</b>").author("<i>y").badge("<u>").role("<u>").status_text("<u>");
        card.title = "<script>alert(1)</script>".into();
        let html = bare(&page(|| hovercard!(inline, card: card)));
        for bad in ["<script", "<b>x", "<i>y", "<u>"] {
            assert!(!html.contains(bad), "{kind:?} {html}");
        }
    }
}

#[test]
fn strange_numbers_and_long_lists_do_no_harm() {
    for number in [f64::NAN, f64::INFINITY, -5.0, 0.0, 1e300] {
        for kind in Kind::ALL {
            let card = of(kind).points(vec![number; 3]).rating(number).progress(number).change(number).added(number).removed(number).checks(number).more_people(number).stars(number).languages([("Rust", number), ("CSS", 0.0)]);
            let html = bare(&page(|| hovercard!(inline, card: card)));
            assert!(!html.contains("NaN") && !html.contains("inf\""), "{kind:?} {number} {html}");
        }
    }
    let many: Vec<(String, String)> = (0..5000).map(|at| (format!("n{at}"), "v".to_string())).collect();
    let html = bare(&page(move || hovercard!(inline, card: Peek::firm("Nordlys").facts(many.clone()).items(many))));
    assert!(html.contains("n0") && !html.contains("n100"), "{html}");
}

#[test]
fn numbers_are_short() {
    let all = [(0.0, "0"), (312.0, "312"), (1204.0, "1,204"), (12840.0, "12.8k"), (999_949.0, "1000k"), (999_950.0, "1M"), (2_400_000.0, "2.4M"), (3e9, "3B"), (-12840.0, "-12.8k")];
    for (value, text) in all {
        assert_eq!(short(value), text);
    }
}

#[test]
fn times_places_and_sizes_are_written_down() {
    let page = page(|| {
        div![
            hovercard!(trigger: "a", delay: 450, close: 9999999, gap: 16, width: "22rem", "x"),
            hovercard!(trigger: "b", instant, left, end, width: "1px;color:red", "x"),
            hovercard!(trigger: "c", scroll, no_arrow, mark, tap, "x"),
        ]
    });
    assert!(page.contains("[data-in=\"450\"]{--hc-in:450ms}") && page.contains("--hc-out:5000ms") && page.contains("--hc-gap:16px"), "{page}");
    assert!(page.contains("width:min(22rem,calc(100vw - 16px))") && !page.contains("color:red"), "{page}");
    let html = bare(&page);
    assert!(html.contains("data-wait=\"now\"") && html.contains("data-at=\"left-end\"") && html.contains("ot-hc-scroll") && html.contains("ot-hc-mark"), "{html}");
}

#[test]
fn states_say_what_is_wrong() {
    let html = bare(&page(|| {
        div![
            hovercard!(trigger: "a", failed, onretry: || {}, card: Peek::person("Mira")),
            hovercard!(trigger: "b", failed: Some("Own words"), card: Peek::person("Mira")),
            hovercard!(trigger: "c", missing),
            hovercard!(trigger: "d", private, lang: "de"),
            hovercard!(trigger: "e", failed: None::<&str>, card: Peek::person("Kept")),
            hovercard!(trigger: "f", loading: true, onopen: || {}, card: Peek::person("Later")),
        ]
    }));
    for text in ["This did not load", "Try again", "Own words", "There is nothing here any more", words::say(Some("de"), "locked"), "Kept", "Loading"] {
        assert!(html.contains(text), "{text} {html}");
    }
    assert_eq!(html.matches("ot-hc-retry").count(), 1, "{html}");
    assert!(!html.contains("Later<"), "{html}");
}

#[test]
fn a_bound_card_shows_while_it_is_true() {
    for on in [true, false] {
        let html = bare(&page(move || {
            let shown = state(on);
            hovercard!(trigger: "a", open: shown, pin, title: "Pinned", icon: icons::info(), text: "Line", footer: "Foot", "x")
        }));
        assert!(html.contains(&format!("data-open=\"{on}\"")) && html.contains("ot-hc-pin") && html.contains("Foot"), "{html}");
    }
}

#[test]
fn any_trigger_can_be_reached() {
    let html = bare(&page(|| {
        div![
            hovercard!(trigger: span!["flat"], "x"),
            hovercard!(trigger: div![class: "box", "block"], title: "About it", "x"),
            hovercard!(trigger: button!["Real"], "x"),
        ]
    }));
    assert!(html.contains("ot-hc-hold") && html.contains("ot-hc-over") && html.contains("aria-label=\"About About it\""), "{html}");
    assert_eq!(html.matches("interestfor=").count(), 3, "{html}");
    let alone = bare(&page(|| hovercard!(inline, card: Peek::person("Mira"))));
    assert!(!alone.contains("popover") && !alone.contains("interestfor"), "{alone}");
}

#[test]
fn a_card_in_a_card_is_valid() {
    let html = bare(&page(|| p!["In ", hovercard!(trigger: "outer", span!["by ", hovercard!(trigger: "inner", card: Peek::person("Ada Moss")), "."]), "."]));
    assert_eq!(html.matches("popover=\"hint\"").count(), 2, "{html}");
    let ids: Vec<&str> = html.split(" id=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len(), "{ids:?}");
}

#[test]
fn every_language_has_every_word() {
    let counts = words::counts();
    assert_eq!(counts.len(), 15);
    for (code, count) in &counts {
        assert_eq!(*count, counts[0].1, "{code}");
    }
    for code in ["es", "fr", "de", "it", "pt", "nl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        assert_ne!(words::say(Some(code), "retry"), words::say(None, "retry"), "{code}");
    }
    assert!(bare(&page(|| hovercard!(inline, lang: "ar", card: Peek::person("x")))).contains("dir=\"rtl\""));
}

#[test]
fn drawings_are_the_same_every_time() {
    assert_eq!(scene::map("Kaffe Havn"), scene::map("Kaffe Havn"));
    assert_ne!(scene::map("Kaffe Havn"), scene::map("Pier 4"));
    assert!(scene::spark(&[1.0], true).is_none() && scene::spark(&[], false).is_none());
    assert!(scene::spark(&[3.0, 3.0], false).is_some());
}
