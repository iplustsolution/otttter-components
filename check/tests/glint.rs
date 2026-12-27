#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::highlight;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::glint::find::{around, search, Found};
use otttter_components::kit::glint::{pen, penned, wash};
use otttter_components::kit::shine::paint::Paper;
use otttter_components::kit::shine::tint;
use otttter_components::kit::Highlight;
use otttter_components::Color;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
    }
    page
}

fn found<'a>(text: &'a str, terms: &[&str], whole: bool, exact: bool) -> Vec<(&'a str, usize)> {
    let terms: Vec<String> = terms.iter().map(|term| (*term).to_string()).collect();
    search(text, &terms, whole, exact).into_iter().map(|Found { place, term }| (&text[place], term)).collect()
}

#[test]
fn a_plain_mark_stays_a_plain_mark() {
    let plain = page(|| p!["This is ", highlight!("important"), "."]);
    assert_eq!(plain, "<p>This is <mark class=\"box-decoration-clone rounded-[0.25em] bg-amber-200/80 px-[0.2em] text-inherit dark:bg-amber-400/30\">important</mark>.</p>");
    let old = page(|| p![highlight!("a", underline, pink), highlight!("b", box, red), highlight!({ "c".to_string() }, green), highlight!("d", class: "bg-lime-300 font-semibold")]);
    assert!(!old.contains("<style>") && old.matches("<mark").count() == 4, "{old}");
    assert!(old.contains("bg-lime-300") && !old.contains("bg-amber-200/80"), "{old}");
}

#[test]
fn words_are_found_whatever_the_case_and_the_accents() {
    assert_eq!(found("Rust is fast. RUST is safe.", &["rust"], false, false), [("Rust", 0), ("RUST", 0)]);
    assert_eq!(found("Café, CAFE, cafe\u{301} and caf", &["cafe"], false, false), [("Café", 0), ("CAFE", 0), ("cafe\u{301}", 0)]);
    assert_eq!(found("Straße in Łódź", &["strasse", "lodz"], false, false), [("Straße", 0), ("Łódź", 1)]);
    assert_eq!(found("Tiếng Việt", &["viet"], false, false), [("Việt", 0)]);
    assert_eq!(found("Rust rust", &["rust"], false, true), [("rust", 0)]);
    assert_eq!(found("İstanbul", &["istanbul"], false, false), [("İstanbul", 0)]);
}

#[test]
fn whole_words_and_the_longest_term_win() {
    assert_eq!(found("cat, catalog, bobcat cat", &["cat"], true, false), [("cat", 0), ("cat", 0)]);
    assert_eq!(found("new york city", &["new", "new york"], false, false), [("new york", 1)]);
    assert_eq!(found("aaaa", &["aa"], false, false), [("aa", 0), ("aa", 0)]);
}

#[test]
fn special_and_empty_searches_never_break() {
    let text = "C++ (a.k.a. \"cpp\") costs $5 \\ 100% [ok]* 你好世界 हिन्दी مرحبا 👩‍💻 done 👍🏽";
    for term in ["", " ", "++", "(", "$5", "\\", "100%", "[ok]*", ".", "\"cpp\"", "\u{301}", "\u{200d}", "zzz", "<b>"] {
        for hit in found(text, &[term], false, false) {
            assert!(!hit.0.is_empty(), "{term}");
        }
    }
    assert_eq!(found(text, &["C++"], false, false), [("C++", 0)]);
    assert_eq!(found(text, &["世界"], false, false), [("世界", 0)]);
    assert_eq!(found(text, &["مرحبا"], false, false), [("مرحبا", 0)]);
    assert_eq!(found(text, &["👍"], false, false), [("👍🏽", 0)]);
    assert_eq!(found(text, &["हिन्द"], false, false), [("हिन्दी", 0)]);
    assert!(found("", &["a"], false, false).is_empty() && found("a", &[], false, false).is_empty() && found("ab", &["abc"], false, false).is_empty());
}

#[test]
fn the_part_around_the_first_hit_keeps_whole_words() {
    let text = "One two three four five six seven eight nine ten";
    let hits = search(text, &["five".to_string()], false, false);
    assert_eq!(&text[around(text, &hits, 11)], "three four five six seven");
    assert_eq!(&text[around(text, &[], 9)], "One two");
    let page = page(|| p![highlight!("One two three four five six seven eight nine ten", find: "five", around: 11, count)]);
    assert!(page.contains("\u{2026} three four <mark>five</mark> six seven \u{2026}") && page.contains("1 match"), "{page}");
}

#[test]
fn hits_have_colors_a_count_a_current_one_and_a_legend() {
    let page = page(|| p![highlight!("Rust and wasm. rust.", find: ["rust", "wasm"], at: 3, count, legend)]);
    assert_eq!(page.matches("<mark").count(), 3, "{page}");
    assert!(page.contains("<mark class=\"t1\">wasm</mark>") && page.contains("aria-current=\"true\"") && page.contains("3 matches"), "{page}");
    assert!(page.contains("ot-hl-legend") && page.contains("<b>2</b>"), "{page}");
    let none = self::page(|| p![highlight!("Rust", find: "zig", count), highlight!("Rust", find: "", count)]);
    assert!(none.contains("No matches") && none.matches("role=\"status\"").count() == 1 && !none.contains("<mark"), "{none}");
}

#[test]
fn every_kind_draws_and_carries_only_its_own_rules() {
    type Kind = (fn() -> Node, &'static str);
    let kinds: [Kind; 25] = [
        (|| highlight!("gy", felt), "ot-hl-felt"),
        (|| highlight!("gy", strokes), "ot-hl-felt"),
        (|| highlight!("gy", low), "ot-hl-felt"),
        (|| highlight!("gy", sketch), "ot-hl-strip"),
        (|| highlight!("gy", double), "ot-hl-strip"),
        (|| highlight!("gy", wavy), "ot-hl-strip"),
        (|| highlight!("gy", dashed), "ot-hl-strip"),
        (|| highlight!("gy", dotted), "ot-hl-strip"),
        (|| highlight!("gy", strike), "ot-hl-struck"),
        (|| highlight!("gy", scribble), "ot-hl-struck"),
        (|| highlight!("gy", circle), "ot-hl-ring"),
        (|| highlight!("gy", frame), "ot-hl-crate"),
        (|| highlight!("gy", box, draw), "ot-hl-crate"),
        (|| highlight!("gy", bracket), "ot-hl-pinch"),
        (|| highlight!("gy", crossed), "ot-hl-sweep"),
        (|| highlight!("gy", arrow, note: "look"), "ot-hl-hand"),
        (|| highlight!("gy", spot), "ot-hl-spot"),
        (|| highlight!("gy", glow), "ot-hl-glow"),
        (|| highlight!("gy", gradient), "ot-hl-strip"),
        (|| highlight!("gy", neon), "ot-hl-neon"),
        (|| highlight!("gy", tape), "ot-hl-tape"),
        (|| highlight!("gy", selection), "ot-hl-select"),
        (|| highlight!("gy", spoiler), "ot-hl-veil"),
        (|| highlight!("gy", blur), "ot-hl-veil"),
        (|| highlight!("gy", draw), "ot-hl-draw"),
    ];
    for (view, class) in kinds {
        let page = page(view);
        assert!(page.contains(class) && page.contains("gy") && page.contains("<style>"), "{class} {page}");
        assert!(page.len() < 5200, "{class} {}", page.len());
    }
}

#[test]
fn hidden_words_are_not_in_the_page() {
    let page = page(|| p!["Agent ", highlight!("Jane Doe", redact)]);
    assert!(!page.contains("Jane") && page.contains("aria-label=\"Redacted\"") && page.contains("\u{2588}\u{2588}\u{2588}\u{2588} \u{2588}\u{2588}\u{2588}"), "{page}");
}

#[test]
fn edits_names_notes_and_fixes() {
    let edits = page(|| p![highlight!("new", added), highlight!("old", removed)]);
    assert!(edits.contains("<ins") && edits.contains("<del") && !edits.contains("<style>"), "{edits}");
    let name = page(|| p![highlight!("Oslo", kind: "place")]);
    assert!(name.contains("<small>place</small>"), "{name}");
    let note = page(|| p![highlight!("claim", note: "Says who?", by: "Mina Park", number: 2, href: "#n2")]);
    assert!(note.contains("tabindex=\"0\"") && note.contains(">MP</i>") && note.contains("href=\"#n2\"") && note.contains("Says who?"), "{note}");
    let bad = page(|| p![highlight!("x", number: 1, href: "javascript:alert(1)")]);
    assert!(!bad.contains("javascript"), "{bad}");
    let fix = page(|| p![highlight!("teh", fix: ["the", "ten"], onfix: |_word: String| {})]);
    assert!(fix.matches("<button").count() == 2 && fix.contains("ot-hl-strip"), "{fix}");
    let still = page(|| p![highlight!("teh", fix: ["the"])]);
    assert!(!still.contains("<button") && still.contains("<span>the</span>"), "{still}");
}

#[test]
fn tools_and_the_pen_are_live() {
    let tools = page(|| p![highlight!("a b a", find: "a", tools)]);
    assert!(tools.contains("Next match") && tools.contains("2 matches"), "{tools}");
    let pen = page(|| {
        let marks = state(vec!["b c".to_string()]);
        p![highlight!("a b c d", pen, bind: marks)]
    });
    assert!(pen.contains(">b c</mark>") && pen.contains("Click to remove"), "{pen}");
    assert_eq!(penned("a b c d", &["b".into()], " b c "), Some(vec!["b c".to_string()]));
    assert_eq!(penned("a b", &[], "z"), None);
    assert_eq!(penned("a b", &["a b".into()], "b"), None);
}

#[test]
fn text_on_every_marker_is_easy_to_read() {
    let text = |paper| if paper == Paper::Light { Rgba::from_hex("#44403c").unwrap() } else { Rgba::from_hex("#d6d3d1").unwrap() };
    let under = |paper| if paper == Paper::Light { Rgba::new(1.0, 1.0, 1.0) } else { Rgba::from_hex("#0c0a09").unwrap() };
    for color in Color::ALL {
        for paper in [Paper::Light, Paper::Dark] {
            let stop = tint(color).2[0];
            let fill = wash(stop, paper).over(under(paper));
            assert!(text(paper).contrast(fill) >= 4.5, "{color:?} {paper:?} {}", text(paper).contrast(fill));
            assert!(pen(stop, paper).contrast(under(paper)) >= 3.0, "{color:?} {paper:?}");
        }
    }
}

#[test]
fn a_mark_can_be_built_by_hand() {
    let mut own = Highlight::<Node>::default();
    own.look.set_in("underline", Highlight::<Node>::WORDS);
    assert!(own.class().contains("underline"));
}
