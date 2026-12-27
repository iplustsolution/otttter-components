#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::head::words::{address, letters, segments, spoken, Seg};
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::tick::head_css as css;
use otttter_components::kit::Heading;
use otttter_components::{btn, gradient, heading, icons, Color};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for sheet in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
            assert_eq!(sheet.matches(open).count(), sheet.matches(close).count(), "{sheet}");
        }
        for token in ["SPRING", " OUT", "MOVES", "CLEAR"] {
            assert!(!sheet.contains(token), "{token} in {sheet}");
        }
    }
    assert!(!page.contains(" style="), "{page}");
    page
}

fn words(page: &str) -> String {
    let start = page.find("<h").unwrap();
    let start = if page[start..].starts_with("<hg") { start + 3 + page[start + 3..].find("<h").unwrap() } else { start };
    let mut out = String::new();
    let mut inside = false;
    for c in page[start..].split("</h").next().unwrap().chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

fn light(code: &str) -> [f64; 3] {
    let part = |at: usize| f64::from(u8::from_str_radix(&code[at..at + 2], 16).unwrap());
    [part(1), part(3), part(5)]
}

fn mixed(one: [f64; 3], two: [f64; 3], keep: f64) -> [f64; 3] {
    [0, 1, 2].map(|at| one[at] * keep + two[at] * (1.0 - keep))
}

fn contrast(one: [f64; 3], two: [f64; 3]) -> f64 {
    let bright = |color: [f64; 3]| {
        let [r, g, b] = color.map(|part| {
            let part = part / 255.0;
            if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (one, two) = (bright(one), bright(two));
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

fn number(name: &str, night: bool) -> f64 {
    let start = if night { format!("dark:[--{name}:") } else { format!(" [--{name}:") };
    css::MIXES.split(&start).nth(1).unwrap().split('%').next().unwrap().parse::<f64>().unwrap() / 100.0
}

#[test]
fn a_plain_heading_is_only_its_tag() {
    let html = page(|| heading!("Pricing"));
    assert!(html.starts_with("<h2 class=") && html.ends_with(">Pricing</h2>"), "{html}");
    let html = page(|| heading!("Ship faster", level: 1, kicker: "New", text: "Everything.", center, sm, sky, gradient));
    assert!(html.starts_with("<hgroup class="), "{html}");
    assert!(!html.contains("<style") && !html.contains("ot-hd"), "{html}");
}

#[test]
fn a_look_from_a_variable_keeps_an_old_heading() {
    let html = page(|| heading!("Pricing", color: "sky", look: "auto", size: "md", radius: "lg"));
    assert_eq!(words(&html), "Pricing");
    assert!(html.contains("text-3xl font-bold"), "{html}");
}

#[test]
fn the_words_stay_whole_for_search_and_are_read_once() {
    for (view, wanted) in [
        ((|| heading!("Ship faster, sleep better", reveal: "letters", load)) as fn() -> Node, "Ship faster, sleep better"),
        (|| heading!("Ship faster, sleep better", reveal: "words", mark: "sleep better"), "Ship faster, sleep better"),
        (|| heading!("Ship faster", reveal: "wave", mark: "faster", mark_look: "circle"), "Ship faster"),
    ] {
        let html = page(view);
        assert_eq!(words(&html), wanted);
        assert!(html.contains(&format!("aria-label=\"{wanted}\"")), "{html}");
        assert_eq!(html.matches("aria-hidden=\"true\" data-hd-of").count(), 1, "{html}");
    }
}

#[test]
fn turning_words_are_named_together_and_keep_their_place() {
    let html = page(|| heading!("Build {} apps", swap: ["fast", "small", "safe"], level: 1));
    assert!(html.contains("aria-label=\"Build fast, small, safe apps\""), "{html}");
    assert_eq!(html.matches("class=\"ot-hd-turn\"").count(), 3);
    assert!(words(&html).starts_with("Build fast"));
    let one = page(|| heading!("Build {} apps", swap: ["fast"]));
    assert_eq!(words(&one), "Build fast apps");
    assert!(!one.contains("ot-hd-turn"));
    let tail = page(|| heading!("We are", swap: ["here", "there"], swap_look: "flip", swap_every: 0));
    assert!(tail.contains("flip-2-1"), "{tail}");
}

#[test]
fn letters_of_joined_scripts_stay_together() {
    assert_eq!(letters("abc"), ["a", "b", "c"]);
    assert_eq!(letters("नमस्ते"), ["नमस्ते"]);
    assert_eq!(letters("سلام"), ["سلام"]);
    assert_eq!(letters("e\u{301}a"), ["e\u{301}", "a"]);
    assert_eq!(letters("👩‍👩‍👧x"), ["👩‍👩‍👧", "x"]);
    assert_eq!(letters("🇮🇳🇫🇷"), ["🇮🇳", "🇫🇷"]);
    assert_eq!(letters("👍🏽"), ["👍🏽"]);
    assert!(letters("").is_empty());
}

#[test]
fn marks_are_found_whole_first_and_never_overlap() {
    let marks = |title: &str, all: &[&str]| segments(title, &all.iter().map(|text| text.to_string()).collect::<Vec<_>>(), false);
    let text = |text: &str| Seg::Text(text.into());
    let mark = |text: &str| Seg::Mark(text.into());
    assert_eq!(marks("the other the", &["the"]), [mark("the"), text(" other the")]);
    assert_eq!(marks("other the", &["the"]), [text("other "), mark("the")]);
    assert_eq!(marks("Big Idea", &["big"]), [mark("Big"), text(" Idea")]);
    assert_eq!(marks("one two", &["one two", "two"]), [mark("one two")]);
    assert_eq!(marks("", &["x", ""]), []);
    assert_eq!(marks("Größe ß", &["größe"]), [mark("Größe"), text(" ß")]);
    assert_eq!(segments("a {} b", &[], true), [text("a "), Seg::Swap, text(" b")]);
    assert_eq!(segments("a", &[], true), [text("a"), text(" "), Seg::Swap]);
    assert_eq!(spoken("Go", &["now".into(), "then".into()]), "Go now, then");
}

#[test]
fn a_picture_address_cannot_leave_its_rule() {
    assert_eq!(address("/a b(1).avif"), "/a%20b%281%29.avif");
    let html = page(|| heading!("Hi", fill: "x\")}body{display:none}</style><script>"));
    assert!(!html.contains("<script>") && !html.contains("body{"), "{html}");
}

#[test]
fn a_link_to_itself_names_its_heading() {
    let html = page(|| heading!("Install the tool!", anchor));
    assert!(html.contains("id=\"install-the-tool\"") && html.contains("href=\"#install-the-tool\""), "{html}");
    assert_eq!(words(&html), "Install the tool!");
    let own = page(|| heading!("Install", copy, id: "go"));
    assert!(own.contains("href=\"#go\"") && own.contains("aria-live=\"polite\""), "{own}");
    let strange = page(|| heading!("🎉", anchor));
    assert!(strange.contains("id=\"part-"), "{strange}");
}

#[test]
fn everything_together_is_sound() {
    let all: [fn() -> Node; 9] = [
        || heading!("Members", bar, line, icon: icons::users(), count: 1200, badge: "New", tip: "Who", text: "Text", actions: [btn!("One"), btn!("Two")], sticky),
        || heading!("Autumn", page, cover: "/a.avif", image: "/b.avif", back: "Back", back_href: "/", crumbs: nav![aria_label: "Path", a![href: "/", "Home"]], tabs: p!["Tabs"], by: "Lena", face: "", date: "Today", minutes: 0, meta: ["12 files"]),
        || heading!("Hero", hero, center, cover: "/a.avif", kicker: "New", kicker_tag: "2", kicker_href: "/", reveal: "scramble", delay: 200, more: "More"),
        || heading!("Story", editorial, serif, number: "1", text: "Lead", by: "Iris", reveal: "typed", load, level: 9),
        || heading!("Side", side, number: "01", text: "Text", scroll),
        || heading!("Split", split, reverse, lg, subtitle: "Second", aside: p!["Beside"], clamp: 2, measure: 20),
        || heading!("Ribbon", ribbon, rose, lang: "en", dir: "ltr"),
        || heading!(gradient!("Node", candy), reveal: "letters", mark: "Node", anchor),
        || heading!("", text: "No title", icon: "\u{1f342}", clamp: 0, measure: -4, swap: Vec::<String>::new()),
    ];
    for (at, view) in all.into_iter().enumerate() {
        if at == 8 {
            let html = otttter_reactivity::Scope::new().render(view).to_string();
            assert!(html.contains("No title"));
            continue;
        }
        let html = page(view);
        assert!(html.contains("ot-hd"), "{html}");
    }
}

#[test]
fn every_effect_look_and_entrance_has_its_rules() {
    for name in ["rise", "blur", "focus", "wipe", "words", "letters", "mask", "wave", "typed", "scramble"] {
        assert!(css::known(name).is_some(), "{name}");
        assert!(css::reveal(name, "load", 0).contains(&format!("@keyframes ot-hd-{name}{{")), "{name}");
        assert!(css::reveal(name, "view", 0).contains("@supports(animation-timeline:view())"), "{name}");
    }
    assert!(css::known("nothing").is_none() && css::reveal("nothing", "load", 0).is_empty());
    let html = page(|| div![
        heading!("a", effect: "metal"), heading!("a", effect: "gold", reveal: "words"), heading!("a", effect: "extrude"), heading!("a", effect: "neon"), heading!("a", effect: "glass"),
        heading!("a", effect: "texture"), heading!("a", outline, sky), heading!("a", glow), heading!("a", shadow), heading!("a", effect: "duotone"), heading!("a", effect: "nothing"),
    ]);
    for name in ["metal", "gold", "extrude", "neon", "glass", "texture", "outline", "glow", "shadow", "duotone"] {
        assert!(html.contains(&format!("data-hd-fx=\"{name}\"")), "{name}");
    }
}

#[test]
fn colored_words_can_be_read_in_light_and_dark() {
    let (day, night) = (number("hd-k", false), number("hd-k", true));
    for color in Color::ALL {
        for code in [hex(hue(color)), css::second(color)] {
            let ink = light(code);
            assert!(contrast(mixed(ink, light("#1c1917"), day), light("#fafaf9")) >= 4.5, "{code} by day");
            assert!(contrast(mixed(ink, light("#ffffff"), night), light("#1c1917")) >= 4.5, "{code} by night");
            assert!(contrast(mixed(ink, light("#1c1917"), 0.74), light("#ffffff")) >= 4.5, "{code} under white");
        }
    }
    for code in ["#7a4d00", "#9a6206"] {
        assert!(contrast(light(code), light("#fafaf9")) >= 4.5, "{code}");
    }
}

#[test]
fn the_words_of_the_macro_are_known() {
    for word in ["hero", "sticky", "anchor", "copy", "night"] {
        assert!(Heading::<Node>::WORDS.contains(&word));
    }
}
