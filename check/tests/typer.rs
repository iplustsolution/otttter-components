#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::tick::{Act, Kid};
use otttter_components::kit::typer::flow::Flow;
use otttter_components::kit::typer::plan::{shared, Track, Typist, Unit};
use otttter_components::kit::typer::Mood;
use otttter_components::typewriter;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains("NaN") && !css.contains("inf%"), "{css}");
    }
    page
}

fn said(page: &str) -> Vec<String> {
    page.split("ot-tw-said\">").skip(1).filter_map(|rest| rest.split("</span>").next()).map(str::to_string).collect()
}

fn typed(text: &str, set: fn(&mut Typist)) -> (Typist, Vec<Kid<()>>) {
    let mut typist = Typist::new(Unit::Letter, 60.0);
    set(&mut typist);
    let kids = typist.cut(text, "");
    (typist, kids)
}

#[test]
fn every_old_use_still_works() {
    let old = page(|| {
        div![
            typewriter!("Hello, world"),
            typewriter!("Build. Ship. Repeat.", loop, slow),
            typewriter!("Fast", fast, nocursor, violet),
            typewriter!({ "From a value".to_string() }, class: "font-mono", type_class: "text-lime-600"),
        ]
    });
    assert_eq!(said(&old), ["Hello, world", "Build. Ship. Repeat.", "Fast", "From a value"]);
    assert!(old.contains("text-lime-600") && old.contains("font-mono"), "{old}");
    assert!(!old.contains("data-ot-on") && !old.contains("style=\""), "{old}");
    let plain = page(|| typewriter!("Hello, world"));
    assert!(plain.len() < 3600, "{} {plain}", plain.len());
}

#[test]
fn letters_are_real_and_words_stay_whole() {
    let page = page(|| h1![typewriter!("Hi you,\nnew line")]);
    assert!(page.contains("<span class=\"w0\"><i>H</i><i>i</i></span> <span class=\"w2\"><i>y</i>"), "{page}");
    assert!(page.contains("<br"), "{page}");
    assert_eq!(said(&page), ["Hi you, new line"]);
}

#[test]
fn joined_scripts_and_emoji_are_never_cut_apart() {
    for text in ["مرحبا", "नमस्ते", "👨‍👩‍👧‍👦", "🇮🇳", "é"] {
        let (_, kids) = typed(text, |_| {});
        let whole: Vec<String> = kids.into_iter().filter_map(|kid| if let Kid::Part(part) = kid { Some(part) } else { None }).flat_map(|part| part.kids).filter_map(|kid| if let Kid::Part(part) = kid { Some(part) } else { None }).map(|part| part.kids.into_iter().map(|kid| if let Kid::Text(text) = kid { text } else { String::new() }).collect()).collect();
        assert_eq!(whole.concat(), text);
        assert!(whole.iter().all(|bit| !bit.starts_with(['\u{200d}', '\u{301}', '\u{94d}', '\u{947}'])), "{whole:?}");
    }
    assert_eq!(typed("مرحبا", |_| {}).0.len(), 1);
}

#[test]
fn the_rhythm_rests_after_commas_and_full_stops() {
    let rest = |text: &str| typed(text, |_| {}).0.beats.iter().map(|beat| beat.rest).sum::<f64>();
    assert!(rest("ab. c") > rest("ab, c") && rest("ab, c") > rest("ab c"));
    let (steady, _) = typed("abcdef", |typist| typist.steady = true);
    assert!(steady.beats.iter().all(|beat| beat.time == 60.0));
    let (human, _) = typed("abcdef", |_| {});
    assert!(human.beats.iter().any(|beat| beat.time != human.beats[0].time));
}

#[test]
fn cues_set_pause_and_speed_and_are_never_shown() {
    let (typist, _) = typed("ab^800 cd^x2 ef ^ 2^", |typist| typist.cues = true);
    assert_eq!(typist.said, "ab cd ef ^ 2^");
    assert!(typist.beats[1].rest >= 800.0);
    assert!(typist.beats[4].time < 60.0);
    assert_eq!(typed("2^10", |_| {}).0.said, "2^10");
}

#[test]
fn only_the_end_that_differs_is_erased() {
    assert_eq!(shared("Build faster", "Build better"), 5);
    assert_eq!(shared("one", "two"), 0);
    assert_eq!(shared("مرحبا", "مرحبا"), 0);
    let page = page(|| typewriter!(words: ["Build faster", "Build better"], before: "We ", after: "."));
    assert_eq!(said(&page), ["We Build faster, Build better."]);
    assert!(page.contains("infinite") && page.contains("ot-tw-stack"), "{page}");
}

#[test]
fn frames_climb_and_end_at_the_end() {
    let (typist, _) = typed("Hello there, you. Fine?", |typist| typist.slips = true);
    let mut track = Track::default();
    let time = track.write(&typist, 0.0, 0);
    let frames = track.frames("x", time, 1.0);
    let places: Vec<f64> = frames.split('%').filter_map(|bit| bit.rsplit(['{', '}']).next()).filter_map(|bit| bit.parse().ok()).collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{frames}");
    assert!(places.last().is_some_and(|last| *last > 99.0 && *last <= 100.0), "{frames}");
    assert!(frames.ends_with(&format!("--tw-n:{}}}}}", typist.len())) || frames.contains(&format!("--tw-n:{}", typist.len())), "{frames}");
}

#[test]
fn every_mode_and_caret_is_a_sound_page() {
    page(|| {
        div![
            typewriter!("Fade in", fade),
            typewriter!("Blur in", blur),
            typewriter!("Rise in", rise, words),
            typewriter!("Wave in", wave),
            typewriter!("Flip in", flip),
            typewriter!("Slot in", slot),
            typewriter!("Glitch in", glitch, loop),
            typewriter!("Scramble", scramble, emerald),
            typewriter!("Decode", decode),
            typewriter!("One\nTwo", lines),
            typewriter!("Mistakes are corrected here", mistakes),
            typewriter!("Block", block, glow, sky),
            typewriter!("Under", underscore, solid),
            typewriter!("Thin", thin, smooth, cyan),
            typewriter!("Sign", cursor: "🚀"),
            typewriter!("Name", name: "Maya \"x\" </style>", pink),
            typewriter!("Slowly", speed: 5, delay: 1.5, times: 3, hold: 2),
            typewriter!("Half", at: 0.5),
            typewriter!("Held", playing: false),
            typewriter!("Again", replay: 1),
            typewriter!("Hover", hover),
            typewriter!("Scroll", scroll),
            typewriter!("Load", load),
            typewriter!(words: ["One", "Two"], select, once),
            typewriter!(words: ["One", "Two"], clear, full),
            typewriter!(text: ""),
            typewriter!(words: Vec::<String>::new()),
        ]
    });
}

#[test]
fn styled_pieces_keep_their_tags() {
    let page = page(|| p![typewriter!["Read ", strong!["the bold"], " and ", a![href: "/docs", "a link"], br![], code!["x"], i!["y"]]]);
    assert!(page.contains("the bold</span><span aria-hidden=\"true\"><span class=\"w4\"><i>t</i>"), "{page}");
    assert!(page.contains("href=\"/docs\"") && page.contains("<code><span") && page.contains("<em><span"), "{page}");
    assert_eq!(said(&page).concat(), "Read the bold and a linkxy");
}

#[test]
fn scenes_say_their_whole_text_once() {
    let page = page(|| {
        div![
            typewriter!(terminal, title: "zsh", lines: ["$ otttter build", "\u{2713} built in 1.2s", "error: no", ""]),
            typewriter!(code, lang: "rust", title: "main.rs", text: "fn main() {\n    println!(\"hi\");\n}"),
            typewriter!(chat, lines: ["them: Hello", "me: Hi there"]),
            typewriter!(search, label: "Search docs", words: ["buttons", "forms"], id: "find"),
        ]
    });
    let heard = said(&page);
    assert_eq!(heard.len(), 3);
    assert!(heard[0].starts_with("$ otttter build\n"), "{heard:?}");
    assert!(heard[1].contains("fn main() {"), "{heard:?}");
    assert_eq!(heard[2], "Them: Hello\nMe: Hi there");
    assert!(page.contains("type=\"search\"") && page.contains("aria-label=\"Search docs\"") && page.contains("id=\"find\""), "{page}");
    assert!(page.contains("ot-tw-ok") && page.contains("ot-tw-bad") && page.contains("ot-ik-"), "{page}");
}

#[test]
fn a_stream_never_types_old_words_again() {
    let mut flow = Flow::default();
    assert!(flow.grow("One two three"));
    let first: Vec<usize> = (0..3).map(|word| flow.step(word)).collect();
    assert_eq!(first, [0, 1, 2]);
    assert!(!flow.grow("One two three"));
    assert!(flow.grow("One two three four five"));
    assert_eq!((0..5).map(|word| flow.step(word)).collect::<Vec<_>>(), [0, 1, 2, 0, 1]);
    assert!(flow.grow("Other"));
    assert_eq!(flow.step(0), 0);
    let long = "word ".repeat(400);
    flow.grow(&long);
    assert!((0..400).all(|word| flow.step(word) < 24));
    let wait = page(|| typewriter!(ai, value: "", streaming: true, thinking: "Reading files"));
    assert!(wait.contains("Reading files") && wait.contains("aria-busy=\"true\""), "{wait}");
    let done = page(|| typewriter!(ai, value: "All good. Really.", streaming: false));
    assert!(done.contains("aria-busy=\"false\"") && !done.contains("<b"), "{done}");
    assert!(done.contains("aria-live=\"polite\""), "{done}");
}

#[test]
fn rich_uses_have_handlers_and_light_ones_do_not() {
    let rich = page(|| typewriter!("Hello there", controls, onword: |_word: String| {}, onend: || {}));
    assert!(rich.contains("aria-label=\"Pause\"") && rich.contains("aria-label=\"Replay\"") && rich.contains("ot-tw-tick"), "{rich}");
    let told = page(|| typewriter!("Hello there", onstart: || {}, onloop: || {}, ontype: |_text: String| {}, loop));
    assert!(told.contains("ot-tw-tick") && told.contains("prefers-reduced-motion:reduce"), "{told}");
    let again = page(|| typewriter!("Hello there", onend: || {}, replay: 1));
    assert!(again.contains("animation:ot-tw-tock"), "{again}");
    page(|| div![typewriter!("Click to finish", skip), typewriter!("Tap tap", sound)]);
}

#[test]
fn pause_replay_and_skip_move_the_mood() {
    let mood = Mood::default().after(&Act::Flip);
    assert!(mood.held);
    assert!(!mood.after(&Act::Flip).held);
    let again = mood.after(&Act::Retry);
    assert!(!again.held && again.take == 1);
    assert!(again.after(&Act::Settle).done);
    assert!(!again.after(&Act::Settle).after(&Act::Retry).done);
}
