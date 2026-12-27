#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::tick::rule::art::{color, mirror, ornament, Shape, Tile, ORNAMENTS, PAINTS, SHAPES, TILES, WHOLE};
use otttter_components::kit::tick::rule::spoken;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in sheets(&page) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["CALM", " OUT", " SPRING", "ROOT", "NaN", "infp"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
    page
}

fn sheets(page: &str) -> Vec<&str> {
    page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()).collect()
}

#[test]
fn a_plain_divider_is_the_same_as_before() {
    assert_eq!(page(|| divider!()), "<hr class=\"w-full shrink-0 border-0 border-t border-stone-900/10 dark:border-white/10 my-6\">");
    assert_eq!(page(|| divider!("or")), concat!(
        "<div class=\"flex w-full min-w-0 items-center gap-3 text-xs font-medium uppercase tracking-[0.12em] my-6\" role=\"separator\">",
        "<span class=\"h-0 border-t border-stone-900/10 dark:border-white/10 min-w-4 flex-1\" aria-hidden=\"true\"></span>",
        "<span class=\"inline-flex shrink-0 items-center gap-1.5 text-center [&amp;_svg]:size-4 text-stone-500 dark:text-stone-400\">or</span>",
        "<span class=\"h-0 border-t border-stone-900/10 dark:border-white/10 min-w-4 flex-1\" aria-hidden=\"true\"></span></div>",
    ));
    assert_eq!(page(|| divider!(vertical)), "<div class=\"min-h-4 shrink-0 self-stretch border-0 border-l border-stone-900/10 dark:border-white/10 mx-3\" role=\"separator\" aria-orientation=\"vertical\"></div>");
    let views: [fn() -> Node; 7] = [
        || divider!(dashed, sm),
        || divider!(dotted, thick, strong, violet),
        || divider!("Today", fade, start, primary),
        || divider!("End", end, xl, id: "end"),
        || divider!(vertical, "or", fade, thick),
        || divider!("★", line_class: "border-red-500", label_class: "text-red-500"),
        || divider!("Mine", class: "max-w-md", data-x: "1"),
    ];
    for view in views {
        let page = page(view);
        assert!(!page.contains("<style>") && !page.contains("data-dv") && page.len() < 1000, "{page}");
    }
    let list = page(|| div![(0..200).map(|_| divider!()).collect::<Vec<Node>>()]);
    assert!(list.len() < 200 * 120);
}

#[test]
fn every_drawn_line_is_built_both_ways() {
    macro_rules! each {
        ($($word:ident)*) => {$(
            for page in [page(|| divider!($word)), page(|| divider!($word, vertical, thick, violet)), page(|| divider!("Label", $word, beam, flow, draw)), page(|| divider!($word, value: 30))] {
                assert!(page.contains("data-dv-line=\""), "{page}");
                assert!(sheets(&page).iter().all(|css| css.len() < 14_000), "{} {}", stringify!($word), sheets(&page)[0].len());
            }
        )*};
    }
    each!(wave zigzag scallop rope film barcode ruler pulse dots diamonds stars stitch cross chevrons brush sketch double groove inset hairline gradient glow crease ticket cut);
    for tile in TILES {
        assert_eq!(Tile::find(tile.name).map(|found| found.name), Some(tile.name));
        for (bold, up) in [(false, false), (true, false), (false, true), (true, true)] {
            let picture = tile.picture(bold, up);
            assert!(picture.starts_with("url(") && picture.ends_with(')') && !picture.contains('~') && !picture.contains('<'), "{picture}");
        }
    }
    assert_eq!(WHOLE.len(), 2);
    let small = page(|| divider!(wave));
    assert!(sheets(&small)[0].len() < 2600, "{}", sheets(&small)[0].len());
}

#[test]
fn ornaments_are_the_same_on_both_sides() {
    assert_eq!(mirror("M94 20C84 8 68 7 58 17z"), "M106 20C116 8 132 7 142 17z");
    for one in &ORNAMENTS {
        let art = ornament(one.name).unwrap();
        assert!(art.starts_with("<svg") && art.ends_with("</svg>") && art.contains("aria-hidden=\"true\""), "{art}");
        let name = one.name;
        let page = page(move || divider!(ornament: name));
        assert!(page.contains("ot-dv-art") && page.matches("role=\"separator\"").count() == 1);
    }
    assert!(ornament("nothing").is_none());
    assert!(page(|| divider!(ornament: "nothing")).contains("<svg"));
}

#[test]
fn section_shapes_take_only_safe_colors() {
    for (name, _) in &SHAPES {
        let page = page(move || div![
            divider!(shape: *name, from: "#0f766e", to: "white / #0c0a09", layers: 3, live, height: 80),
            divider!(shape: *name, up, flip, from: "sky", to: "oklch(54% .2 293)"),
        ]);
        assert!(Shape::find(name).is_some() && page.matches("ot-dv-shape").count() > 2 && !page.contains("separator"));
        assert!(page.contains("--dv-from:#0f766e") && page.contains("--dv-from:oklch(58.8% .158 241.966)"));
    }
    for (name, _) in PAINTS {
        assert!(color(name).is_some());
    }
    assert_eq!(color("violet-600"), color("violet"));
    assert_eq!(color(" #fff "), Some("#fff".into()));
    assert_eq!(color("white / black").as_deref(), Some("color-mix(in srgb,black var(--dv-n,0%),white)"));
    for bad in ["", "#ggg", "#12345", "red;}", "url(x)", "rgb(0 0 0)}", "oklch(var(--x))", "white / nope", "\"]{}", "violet-700", "rgb()"] {
        assert_eq!(color(bad), None, "{bad}");
    }
    let bad = page(|| divider!(shape: "wave", from: "red;}</style><script>", to: "\"]{color:red}"));
    assert!(!bad.contains("<script") && !bad.contains("data-dv-from") && !bad.contains("data-dv-to"));
    assert!(page(|| divider!(shape: "nothing")).contains("role=\"separator\""));
}

#[test]
fn dates_are_spoken_in_every_language() {
    let say = |date: &str, lang: Option<&str>| spoken(date, Some("2026-12-26"), lang).0;
    assert_eq!(say("2026-12-26", None), "Today");
    assert_eq!(say("2026-12-25", None), "Yesterday");
    assert_eq!(say("2026-12-22", None), "Tuesday");
    assert_eq!(say("2026-12-27", Some("de")), "Sonntag, 27 Dezember");
    assert_eq!(say("2026-12-26", Some("de")), "Heute");
    assert!(say("2025-03-04", None).contains("2025"));
    assert!(!say("2026-03-04", None).contains("2026"));
    assert_eq!(spoken("soon", Some("2026-12-26"), None), ("soon".to_string(), None));
    assert_eq!(spoken("2026-02-31", None, None).1, None);
    for lang in ["es", "fr", "hi", "ar", "ja", "zh", "pt", "xx"] {
        assert!(!say("2026-12-20", Some(lang)).is_empty());
    }
    let drawn = page(|| divider!(date: "2026-12-25", today: "2026-12-26", pill, sticky));
    assert!(drawn.contains("<time datetime=\"2026-12-25\">Yesterday</time>"));
    assert!(page(|| divider!(date: "2026-12-25", pill)).contains("datetime=\"2026-12-25\""));
}

#[test]
fn roles_say_what_a_divider_is() {
    let one = page(|| divider!(wave, "or"));
    assert_eq!((one.matches("role=\"separator\"").count(), one.matches(">or<").count()), (1, 1));
    assert!(page(|| divider!(wave, vertical)).contains("aria-orientation=\"vertical\""));
    assert!(!page(|| divider!(wave, decorative)).contains("role="));
    let value = page(|| divider!(value: 64, label: "Upload"));
    assert!(value.contains("role=\"progressbar\" aria-label=\"Upload\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"64\""));
    assert_eq!(page(|| divider!("72%", value: 72)).matches("role=\"progressbar\"").count(), 1);
    let halves = page(|| divider!("72%", value: 72));
    assert!(halves.contains("data-dv-v=\"100\"") && halves.contains("data-dv-v=\"44\""));
    let ending = page(|| divider!("72%", value: 72, end));
    assert!(ending.contains("data-dv-v=\"72\"") && ending.contains("data-dv-v=\"0\""));
    let fold = page(|| divider!("More", body: ["One", "Two"], name: "a", open));
    assert!(fold.contains("<details") && fold.contains(" name=\"a\"") && fold.contains(" open=\"\"") && fold.contains("<summary") && !fold.contains("role=\"separator\""));
    let sides = page(|| divider!("or", between: [p!["Left"], p!["Right"]], class: "mine", id: "both"));
    assert!(sides.contains("Left") && sides.find("Left") < sides.find(">or<") && sides.find(">or<") < sides.find("Right"));
    assert_eq!((sides.matches("id=\"both\"").count(), sides.matches("mine").count()), (1, 1));
}

#[test]
fn odd_input_does_no_harm() {
    for number in [f64::NAN, f64::INFINITY, -5.0, 0.0, 1e12] {
        page(move || divider!(wave, value: number, height: number, thickness: number, above: number, below: number, out: number, top: number, sticky, count: number));
        page(move || divider!(shape: "wave", layers: number, height: number));
    }
    for text in ["", "a", "<b>&\"'", "नमस्ते दुनिया", "مرحبا بالعالم", "長い長い見出し"] {
        page(move || divider!({text}, box, wave));
        page(move || divider!(start_text: text, end_text: text, label: text, fade: text, lang: text, date: text, today: text));
    }
    let on = page(|| div![(1 > 0).then(|| divider!(unread, id: "new", data-x: "1", class: "mt-1"))]);
    assert!(on.contains("New messages") && on.contains("id=\"new\"") && on.contains("mt-1"));
    page(|| divider!(between: Vec::<Node>::new()));
    page(|| divider!("x", body: Vec::<Node>::new()));
}
