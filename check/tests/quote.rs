#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::Cell;

use otttter::prelude::*;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::tick::ticker;
use otttter_components::kit::tick::quote::item::{exact, glyphs, pick, rtl, told, verses, words, Replies, Sayings};
use otttter_components::kit::tick::quote::{host, Quote};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        for token in ["CALM", "SERIF", "HAND", "SCRIPT", "NOISE", "LOOP", "STROKE", "HOLES", " OUT", " SPRING"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
    page
}

fn owned(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| one.to_string()).collect()
}

fn linear(code: &str) -> [f64; 3] {
    let code = code.trim_start_matches('#');
    let full = if code.len() == 3 { code.chars().flat_map(|digit| [digit, digit]).collect() } else { code.to_string() };
    [0, 2, 4].map(|at| {
        let part = f64::from(u8::from_str_radix(&full[at..at + 2], 16).unwrap()) / 255.0;
        if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
    })
}

fn lab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_994_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s, 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s, 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s]
}

fn light([l, a, b]: [f64; 3]) -> f64 {
    let x = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let y = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let z = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    let red = 4.076_741_662_1 * x - 3.307_711_591_3 * y + 0.230_969_929_2 * z;
    let green = -1.268_438_004_6 * x + 2.609_757_401_1 * y - 0.341_319_396_5 * z;
    let blue = -0.004_196_086_3 * x - 0.703_418_614_7 * y + 1.707_614_701 * z;
    0.2126 * red.clamp(0.0, 1.0) + 0.7152 * green.clamp(0.0, 1.0) + 0.0722 * blue.clamp(0.0, 1.0)
}

fn mixed(one: &str, share: f64, two: &str) -> [f64; 3] {
    let (one, two) = (lab(linear(one)), lab(linear(two)));
    [0, 1, 2].map(|at| one[at] * share + two[at] * (1.0 - share))
}

fn contrast(one: f64, two: f64) -> f64 {
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

#[test]
fn colored_text_can_be_read_on_every_ground() {
    let colors = [Color::Default, Color::Primary, Color::Slate, Color::Red, Color::Orange, Color::Amber, Color::Yellow, Color::Lime, Color::Green, Color::Emerald, Color::Teal, Color::Cyan, Color::Sky, Color::Blue, Color::Indigo, Color::Violet, Color::Purple, Color::Fuchsia, Color::Pink, Color::Rose];
    for color in colors {
        let tone = hex(hue(color));
        for (share, ink, ground) in [(0.74, "#1c1917", "#ffffff"), (0.56, "#fafaf9", "#1c1917"), (0.50, "#fafaf9", "#1c1917")] {
            let found = contrast(light(mixed(tone, share, ink)), light(lab(linear(ground))));
            assert!(found >= 4.5, "{color:?} on {ground}: {found:.2}");
        }
        let round = contrast(light(mixed(tone, 0.82, "#000000")), 1.0);
        assert!(round >= 4.5, "{color:?} behind white letters: {round:.2}");
    }
}

#[test]
fn a_plain_quote_stays_light() {
    let plain = page(|| quote!("Simple beats clever.", by: "Ada Moreno", role: "Mathematician", cite: "https://example.com"));
    assert!(!plain.contains("<style>") && !plain.contains("data-bq"));
    assert_eq!(plain, concat!(
        "<figure class=\"relative w-full min-w-0 max-w-2xl border-l-4 pl-5 sm:pl-7 border-orange-500\">",
        "<span class=\"block select-none font-serif leading-none h-9 text-7xl text-orange-700 dark:text-orange-400\" aria-hidden=\"true\">\u{201c}</span>",
        "<blockquote class=\"text-pretty font-medium tracking-[-0.01em] text-stone-900 dark:text-stone-100 text-lg leading-8 sm:text-xl sm:leading-9\" cite=\"https://example.com\"><p>Simple beats clever.</p></blockquote>",
        "<figcaption class=\"mt-5 flex items-center gap-3 sm:mt-6\"><span class=\"flex size-11 shrink-0 items-center justify-center rounded-full text-sm font-bold text-white bg-rose-500\" aria-hidden=\"true\">AM</span>",
        "<div class=\"min-w-0\"><cite class=\"block font-semibold not-italic text-stone-900 dark:text-white\">Ada Moreno</cite><div class=\"text-sm text-stone-500 dark:text-stone-400\">Mathematician</div></div></figcaption></figure>",
    ));
    for view in [
        (|| quote!("Words", card, lg, center)) as fn() -> Node,
        || quote!("Words", soft, emerald),
        || quote!("Words", glass),
        || quote!("Words", plain, xs, by: "Leo", avatar: "/a.png"),
        || quote!("Words", text_class: "italic", by_class: "mt-1", mark_class: "text-sky-500", class: "p-1", id: "q"),
    ] {
        assert!(!page(view).contains("<style>"));
    }
    let list = page(|| div![(0..200).map(|at| quote!(format!("Number {at}"))).collect::<Vec<Node>>()]);
    assert!(!list.contains("<style>") && list.len() < 200 * 700);
}

#[test]
fn quotation_marks_follow_the_language() {
    assert_eq!(glyphs(None).0, "\u{201c}");
    assert_eq!(glyphs(Some("de-AT")), ("\u{201e}", "\u{201c}"));
    assert_eq!(glyphs(Some("fr")).0, "\u{ab}\u{a0}");
    assert_eq!(glyphs(Some("ja")).0, "\u{300c}");
    assert_eq!(glyphs(Some("pt-BR")).0, "\u{201c}");
    assert_eq!(glyphs(Some("pt")).0, "\u{ab}");
    assert_eq!(glyphs(Some("zh-TW")).0, "\u{300c}");
    assert!(rtl(Some("ar-EG")) && rtl(Some("ur")) && !rtl(Some("hi")) && !rtl(None));
    let arabic = page(|| quote!("من يزرع الصبر يحصد الطريق.", lang: "ar", translation: "Plant patience.", translation_lang: "en"));
    assert!(arabic.contains("dir=\"rtl\" data-bq=\"block\"") && arabic.contains("dir=\"ltr\" lang=\"en\">Plant patience."));
}

#[test]
fn words_are_picked_and_split_safely() {
    let found = pick("Make it Clear, not clever.", &owned(&["clear", "cle"]));
    assert_eq!(found.iter().filter(|(_, on)| *on).map(|(text, _)| text.as_str()).collect::<Vec<_>>(), ["Clear", "cle"]);
    assert_eq!(found.iter().map(|(text, _)| text.as_str()).collect::<String>(), "Make it Clear, not clever.");
    assert_eq!(pick("İstanbul नदी", &owned(&["नदी"])).last().map(|(_, on)| *on), Some(true));
    assert_eq!(pick("Words", &owned(&["", " "])), [("Words".to_string(), false)]);
    assert_eq!(words("one  two\nthree").len(), 3);
    let japanese = words("引用符も、「言語」に。");
    assert!(japanese.iter().all(|(piece, _)| !piece.starts_with(['、', '。', '」']) && !piece.ends_with('「')));
    assert_eq!(japanese.iter().map(|(piece, _)| piece.as_str()).collect::<String>(), "引用符も、「言語」に。");
    assert_eq!(verses("a\nb\n\n\n c \n"), [vec!["a", "b"], vec!["c"]]);
    assert!(verses("").is_empty());
}

#[test]
fn links_lead_to_the_exact_words() {
    assert_eq!(exact("https://a.b/c", "Hi, you"), "https://a.b/c#:~:text=Hi%2C%20you");
    assert_eq!(exact("https://a.b/c#top", "x-y"), "https://a.b/c#top:~:text=x%2Dy");
    assert_eq!(exact("https://a.b", "a b c d e f g h i j k l"), "https://a.b#:~:text=a%20b%20c%20d%20e,h%20i%20j%20k%20l");
    assert_eq!(exact("/x", " "), "/x");
    assert_eq!(host("https://www.example.com/a?b"), "example.com");
    assert_eq!(told("Hi", "", ""), "\u{201c}Hi\u{201d}");
    assert_eq!(told("Hi", "Ada", "Notes"), "\u{201c}Hi\u{201d} \u{2014} Ada, Notes");
    let linked = page(|| quote!("People decide there.", callout, href: "https://example.com/w", exact));
    assert!(linked.contains("href=\"https://example.com/w#:~:text=People%20decide%20there%2E\"") || linked.contains("#:~:text=People%20decide%20there."));
}

#[test]
fn split_words_keep_one_readable_copy() {
    let split = page(|| quote!("Quiet tools win the day.", hero, enter: "words", mark: "win", by: "Ina"));
    assert_eq!(split.matches("Quiet tools win the day.").count(), 1);
    assert!(split.contains("class=\"ot-bq-seen\" aria-hidden=\"true\""));
    let long = page(|| quote!("word ".repeat(300), enter: "light"));
    assert!(!long.contains("data-bq-i=\"40\""));
}

#[test]
fn every_kind_has_the_right_markup() {
    let verse = page(|| quote!("One\nTwo\n\nThree", verse, numbered, title: "Song"));
    assert_eq!(verse.matches("ot-bq-line\"").count(), 3);
    let talk = page(|| quote!(dialogue: [("Mira", "Hello?"), ("Jon", "Here.")]));
    assert!(talk.contains("<dl") && talk.matches("<dt").count() == 2 && !talk.contains("ot-bq-big"));
    assert!(page(|| quote!(interview: vec![("Why?", "Because.")], by: "Hana")).contains("ot-bq-asks"));
    let thread = page(|| quote!(thread: [(0, "A", "1:00", "a"), (1, "B", "2:00", "b"), (3, "C", "3:00", "c"), (0, "D", "4:00", "d")], closed));
    assert_eq!((thread.matches("<details").count(), thread.matches(" open=\"\"").count()), (4, 2));
    let legal = page(|| quote!("First.\nSecond.", legal, chapter: "4", first: 2));
    assert!(legal.contains(">4.2<") && legal.contains(">4.3<"));
    let word = page(|| quote!("One.\nTwo.", definition, title: "calmth", spoken: "/k/", sort: "noun"));
    assert!(word.contains("<dfn>calmth</dfn>") && word.contains("<ol"));
    assert!(page(|| quote!("Text", scripture, chapter: "3", first: 14)).contains("3:14"));
    assert!(page(|| quote!("Text", book, title: "Salt", by: "Ruth", page: "112")).contains("p. 112"));
    assert!(page(|| quote!("Text", stat, number: "72%")).contains("sr-only\">72%<"));
    let dated = page(|| quote!("Text", post, by: "Dev", date: "2026-12-04"));
    assert!(dated.contains("datetime=\"2026-12-04\""));
    assert!(page(|| quote!("Text", letter, date: "last spring", place: "Home")).contains("last spring"));
    page(|| div![quote!("Text", remark, source: "a.rs"), quote!("Text", epigraph), quote!("Text", pull, left), quote!("Text", photo: "/a.avif", alt: "A"), quote!("Text", image: "/b.avif")]);
    page(|| div![quote!("x", paper), quote!("x", tape), quote!("x", sticky, tilt), quote!("x", chalk), quote!("x", film), quote!("x", neon), quote!("x", aurora, live)]);
    page(|| div![["words", "lines", "rise", "blur", "wipe", "focus", "light"].map(|enter| quote!("A few words", enter: enter)).to_vec()]);
    page(|| div![["marker", "underline", "wavy", "circle", "box", "gradient", "serif", "bold"].map(|style| quote!("A few words", mark: "few", mark_style: style)).to_vec()]);
    page(|| div![["solid", "gradient", "dashed", "dotted", "double", "beam", "brush", "glow"].map(|bar| quote!("A few words", bar: bar)).to_vec()]);
    page(|| div![["big", "giant", "hung", "pair", "drawn", "corner", "badge", "none"].map(|marks| quote!("A few words", marks: marks, card, signature: "Ina", sign_path: "M0 0L9 9")).to_vec()]);
}

#[test]
fn empty_and_odd_input_does_not_break() {
    page(|| quote!("", verse));
    page(|| quote!("", enter: "words"));
    page(|| quote!(items: Sayings::default()));
    page(|| quote!(thread: Replies::default()));
    page(|| quote!("x", fold: 0, every: 0.0, first: 0));
    page(|| quote!(p!["A node of my own"], hero));
    let odd = page(|| quote!("x", sign_path: "M0 0\"/><script>", bar: "nothing", enter: "nothing", marks: "nothing"));
    assert!(!odd.contains("<script"));
}

#[test]
fn several_quotes_turn_with_an_overlap() {
    let turning = page(|| quote!(items: [("One.", "A", "x"), ("Two.", "B", "y"), ("Three.", "C", "z")], auto, every: 5));
    assert!(turning.contains("data-bq-many=\"3x5\"") && turning.matches("type=\"radio\"").count() == 4);
    assert!(turning.contains("3.67%,33.33%{opacity:1"), "{}", &turning[turning.find("ot-bq-turn3").unwrap()..][..200]);
    let single = page(|| quote!(items: [("One.", "A")], auto));
    assert!(!single.contains("radio"));
}

#[test]
fn likes_and_saves_tell_the_app() {
    thread_local!(static TOLD: Cell<u8> = const { Cell::new(0) });
    let mut quote: Quote<()> = Quote { onlike: Some(ticker(|on| TOLD.with(|told| told.set(u8::from(on))))), onsave: Some(ticker(|_| TOLD.with(|told| told.set(9)))), ..Quote::default() };
    let (liked, saved) = quote.votes();
    liked.unwrap()(true);
    assert_eq!(TOLD.with(Cell::get), 1);
    saved.unwrap()(true);
    assert_eq!(TOLD.with(Cell::get), 9);
    assert!(quote.look.has("like") && quote.look.has("save"));
    let shown = page(|| quote!("Text", onsave: move |_| {}));
    assert!(shown.contains("aria-label=\"Save\"") && !shown.contains("aria-label=\"Like\""));
}

#[test]
fn a_page_sends_only_the_rules_it_needs() {
    let small = page(|| quote!("Text", bar: "dashed"));
    assert!(small.len() < 6500, "{}", small.len());
    assert!(!small.contains("ot-bq-turner") && !small.contains("data-bq-skin"));
}
