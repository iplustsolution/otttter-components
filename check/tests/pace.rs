#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::color::math::{parse, Rgba};
use otttter_components::kit::pace::draw::{curve, reading};
use otttter_components::kit::pace::paint::{groove, paper, stops, Dye, HUES};
use otttter_components::kit::pace::read::{lasting, percent, Phase, Pulse, Scale};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

type Drawn = (fn() -> Node, &'static str);

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in sheets(&page) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["CALM", "EXPO", "SPRING", "WHEEL", "PARTY", "HOVER", "WAVE", "FRONT", "NUMERALS", "PLACES", "NaN", "infp", "inf%"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
    page
}

fn sheets(page: &str) -> Vec<&str> {
    page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()).collect()
}

fn var(page: &str, name: &str) -> String {
    let own = sheets(page).last().copied().unwrap_or_default().to_string();
    own.split(&format!("{name}:")).nth(1).and_then(|rest| rest.split([';', '}']).next()).unwrap_or_default().to_string()
}

fn color(code: &str) -> Rgba {
    parse(code).unwrap().solid()
}

#[test]
fn a_plain_bar_stays_light() {
    let views: [fn() -> Node; 9] = [
        || progressbar!(value: 60),
        || progressbar!(value: 3, max: 5, label: "Uploading", show, success),
        || progressbar!(value: 45, striped, lg),
        || progressbar!(value: 70, striped, animated, lg, success),
        || progressbar!(indeterminate, label: "Preparing"),
        || progressbar!(value: 60, square, xs),
        || progressbar!(value: 75, label: "Custom", show, track_class: "h-4 bg-sky-100", bar_class: "bg-sky-500", label_class: "text-sky-700"),
        || progressbar!(value: 20, text: "1 of 5", id: "mine", class: "max-w-md", data-x: "1"),
        || progressbar!(),
    ];
    for view in views {
        let page = page(view);
        assert!(!page.contains("<style>") && !page.contains("data-pg") && page.len() < 3000, "{} {page}", page.len());
        assert_eq!(page.matches("role=\"progressbar\"").count(), 1);
    }
    let one = page(|| progressbar!(value: 60));
    assert!(one.contains("aria-valuenow=\"60\"") && one.contains("width=\"60%\"") && one.contains("aria-label=\"Progress\""), "{one}");
    let own = page(|| progressbar!(value: 75, bar_class: "bg-sky-500", track_class: "h-4"));
    assert!(own.contains("bg-sky-500") && !own.contains("bg-[#e25e00]") && own.contains("h-4") && !own.contains("h-2.5"), "{own}");
    let old = page(|| progressbar!(value: 75, bar_class: "[&::-webkit-progress-value]:bg-red-500 [&::-moz-progress-bar]:bg-red-500"));
    assert!(old.contains("bg-red-500") && !old.contains("::-moz"), "{old}");
}

#[test]
fn it_never_lies() {
    assert_eq!(percent(99.6, &Default::default()), "99%");
    assert_eq!(percent(0.2, &Default::default()), "<1%");
    assert_eq!(percent(100.0, &Default::default()), "100%");
    assert!(page(|| progressbar!(value: 99.97, show)).contains(">99%<"));
    for (value, max, now, width) in [(150.0, 100.0, "100", "100%"), (-5.0, 100.0, "0", "0%"), (5.0, 0.0, "0", "0%"), (3.0, 12.0, "3", "25%")] {
        let page = page(move || progressbar!(value: value, max: max, show));
        assert!(page.contains(&format!("aria-valuenow=\"{now}\"")) && page.contains(&format!("width=\"{width}\"")), "{value} {page}");
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let page = page(move || progressbar!(value: value, show));
        assert!(page.contains("aria-busy=\"true\"") && !page.contains("aria-valuenow"), "{page}");
    }
    let unknown = page(|| progressbar!(value: 72, busy: true, motion: "comet"));
    assert!(unknown.contains("aria-busy") && !unknown.contains("aria-valuenow") && var(&unknown, "--pg-v") == "0", "{unknown}");
    let known = page(|| progressbar!(value: 72, busy: false, motion: "comet"));
    assert!(known.contains("aria-valuenow=\"72\"") && known.contains("data-pg-rest"));
    let over = page(|| progressbar!(value: 1240, max: 1000, over, show));
    assert!(over.contains("124%") || over.contains("aria-valuetext=\"124%\""), "{over}");
    assert_eq!(var(&over, "--pg-v"), "124");
}

#[test]
fn colors_can_be_read_everywhere() {
    for hue in HUES {
        for (dark, code) in [(false, hue.light), (true, hue.dark)] {
            let color = color(code);
            assert!(color.contrast(groove(dark)) >= 2.99, "{} {dark} {}", hue.name, color.contrast(groove(dark)));
        }
    }
    let mut all: Vec<Dye> = Color::ALL.iter().map(|color| Dye::of(*color)).collect();
    all.extend(["#0f766e", "#ffff00", "#ffffff", "#000000", "oklch(0.9 0.1 200)", "hotpink", "#123456"].iter().filter_map(|code| Dye::read(code)));
    for blend in ["sunset", "ocean", "aurora", "candy", "fire", "mint", "traffic", "heat", "rainbow"] {
        let stops = stops(&blend.into());
        assert!(stops.len() >= 3, "{blend}");
        all.extend(stops);
    }
    for dye in all {
        for dark in [false, true] {
            let at = usize::from(dark);
            assert!(dye.pair()[at].contrast(groove(dark)) >= 2.99, "bar {dye:?} {}", dye.pair()[at].contrast(groove(dark)));
            assert!(dye.deep().pair()[at].contrast(paper(dark)) >= 4.5, "word {dye:?}");
            assert!(dye.base().on().pair()[at].contrast(dye.base().pair()[at]) >= 4.3, "inside {dye:?} {}", dye.base().on().pair()[at].contrast(dye.base().pair()[at]));
            assert!(dye.mark().pair()[at].contrast(dye.pair()[at]) >= 3.0, "tick {dye:?}");
        }
    }
}

#[test]
fn every_word_is_drawn_with_its_own_rules() {
    macro_rules! each {
        ($($word:ident $css:literal),* $(,)?) => {$(
            for page in [page(|| progressbar!(value: 40, $word, label: "One", show)), page(|| progressbar!(value: 100, $word, violet, xl)), page(|| progressbar!($word, vertical, value: 0))] {
                assert!(page.contains($css), "{} {page}", stringify!($word));
                assert!(sheets(&page).iter().map(|css| css.len()).sum::<usize>() < 16_000, "{} {}", stringify!($word), sheets(&page)[0].len());
            }
        )*};
    }
    each!(
        waiting "data-pg-phase=\"wait\"", paused "data-pg-phase=\"pause\"", failed "data-pg-phase=\"fail\"", done "data-pg-phase=\"done\"", busy "data-pg-phase=\"busy\"",
        inside ".ot-pg-in{", bubble ".ot-pg-bubble{", beside "[data-pg-place=beside]", below "[data-pg-place=below]", tube "[data-pg-shape=tube]", liquid "@keyframes ot-pg-slosh", wavy "@keyframes ot-pg-swim",
        slanted "[data-pg-shape=slanted]", hatch "[data-pg-shape=hatch]", pixels "[data-pg-pixels]", battery "[data-pg-battery]", signal "[data-pg-signal]", reverse "[data-pg-reverse]", top "[data-pg-top]",
        scroll "@keyframes ot-pg-read", card "[data-pg-card]", over ".ot-pg-extra{", live "@keyframes ot-pg-sheen", grow "@keyframes ot-pg-seen", optimistic "@keyframes ot-pg-creep", still "data-pg-still",
        neon "[data-pg-skin=neon]", aurora "@keyframes ot-pg-aurora", clay "[data-pg-skin=clay]", crystal "[data-pg-skin=crystal]", holo "@keyframes ot-pg-holo", terminal "@keyframes ot-pg-caret", paper "[data-pg-skin=paper]", metal "[data-pg-skin=metal]",
        soft "[data-pg-paint=soft]", outline "[data-pg-paint=outline]", ghost "[data-pg-paint=ghost]", dashed "[data-pg-paint=dashed]", glow "[data-pg-paint=glow]", glass "[data-pg-paint=glass]", raised "[data-pg-paint=raised]", shadow "[data-pg-paint=shadow]",
    );
    for motion in ["duo", "slide", "comet", "pulse", "breathe", "dots", "scan", "zebra", "wave"] {
        let page = page(move || progressbar!(motion: motion));
        assert!(page.contains(&format!("@keyframes ot-pg-{motion}{{")) && page.contains("aria-busy"), "{motion}");
    }
    let features: [Drawn; 14] = [
        (|| progressbar!(value: 100, confetti), ".ot-pg-party>"),
        (|| progressbar!(value: 100, finish, label: "One"), ".ot-pg-tick{"),
        (|| progressbar!(value: 40, segments: 5), ".ot-pg-cells>:nth-child(5){--pg-i:4}"),
        (|| progressbar!(value: 40, dots: 7), "[data-pg-cells=dots]"),
        (|| progressbar!(value: 40, ticks: 21), "[data-pg-cells=ticks]"),
        (|| progressbar!(value: 40, buffer: 60), "--pg-b:60"),
        (|| progressbar!(value: 40, before: 20, show: "percent change"), "--pg-b4:20"),
        (|| progressbar!(value: 40, goal: 80, goal_text: "Aim"), "--pg-goal:80"),
        (|| progressbar!(value: 40, level: 3), ".ot-pg-lvl{"),
        (|| progressbar!(value: 40, rider: "x"), ".ot-pg-rider{"),
        (|| progressbar!(value: -20, min: -100, max: 100), "--pg-zero:50"),
        (|| progressbar!(value: 40, zones: [(50, "red", "Low"), (100, "green", "High")], bands), ".ot-pg-bands{"),
        (|| progressbar!(value: 40, colors: ["red", "blue"]), "[data-pg-paint=gradient]"),
        (|| progressbar!(value: 40, height: 22, tall: 90, gap: 3, glide: 0.4, curve: "spring"), "--pg-h:22px"),
    ];
    for (view, css) in features {
        let page = page(view);
        assert!(sheets(&page).iter().any(|sheet| sheet.contains(css)), "{css} {page}");
    }
    let done = page(|| progressbar!(value: 100, finish, colors: ["red", "blue"], label: "A", show));
    assert!(done.contains("data-pg-wipe=\"\"") && !done.contains("data-pg-paint=\"gradient\"") && done.contains("--pg-old:linear-gradient"), "{done}");
    let same = page(|| progressbar!(value: 100, finish, colors: ["red", "blue"], done_color: "same"));
    assert!(same.contains("data-pg-paint=\"gradient\"") && !same.contains("data-pg-wipe=\"\"") && same.contains("--pg-stops:"), "{same}");
}

#[test]
fn numbers_roll_like_a_real_counter() {
    let read = |text: &str| reading::<Node>(text, ["a", "b", "c"]).map(|one| (one.value, one.by));
    let is = |value: &str, by: &str| Some((value.to_string(), by.to_string()));
    assert_eq!(read("40%"), is("40", "1"));
    assert_eq!(read("$7,200 of $10,000"), is("7200", "1"));
    assert_eq!(read("31.2 of 82 MB"), is("31.2", "10"));
    assert_eq!(read("1.234,56 €"), is("1234.56", "100"));
    assert_eq!(read("0.125"), is("0.125", "1000"));
    assert_eq!(read("12\u{202f}400"), is("12400", "1"));
    assert_eq!(read("none"), None);
    assert_eq!(read("12345678901234567890"), None);
    let page = page(|| progressbar!(value: 7_200, max: 10_000, currency: "USD", show, blue, live));
    assert!(page.contains("--pg-q0:7200;--pg-by:1;") && page.contains("data-p=\"3\"") && page.contains("aria-valuetext=\"$7,200 of $10,000\""), "{page}");
}

#[test]
fn states_bring_their_words_and_buttons() {
    let run = |state: &'static str| page(move || progressbar!(value: 40, state: state, label: "film.mov", error: "No room", onpause: || {}, onresume: || {}, oncancel: || {}, onretry: || {}, pause_text: "Halt", show));
    let named = |page: &str| ["Halt film.mov", "Resume film.mov", "Try again film.mov", "Cancel film.mov"].map(|name| page.contains(&format!("aria-label=\"{name}\"")));
    assert_eq!(named(&run("run")), [true, false, false, true]);
    assert_eq!(named(&run("paused")), [false, true, false, true]);
    assert_eq!(named(&run("failed")), [false, false, true, true]);
    assert_eq!(named(&run("done")), [false; 4]);
    assert!(run("failed").contains("No room") && !run("run").contains("No room"));
    assert!(run("done").contains("role=\"status\"") && run("done").contains("film.mov Done"), "{}", run("done"));
    for (name, phase) in [("queued", Phase::Wait), ("error", Phase::Fail), ("completed", Phase::Done), ("held", Phase::Pause)] {
        assert_eq!(Phase::named(name), Some(phase));
    }
    let words = page(|| progressbar!(value: 1, waiting, waiting_text: "Warten", label: "A"));
    assert!(words.contains("Warten") && !words.contains("Waiting"));
}

#[test]
fn lists_stages_and_marks_are_read_out() {
    let parts = page(|| progressbar!(label: "Disk", unit: "GB", max: 128, parts: [("Photos", 46, "blue"), ("Apps", 28, "#ff00aa")], rest: "Free"));
    assert!(parts.contains("role=\"img\"") && parts.contains("aria-label=\"Disk: Photos 46\u{a0}GB, Apps 28\u{a0}GB\"") && parts.contains("54\u{a0}GB"), "{parts}");
    let poll = page(|| progressbar!(poll, rows: [("Sea", 30), ("City", 10)], label: "Where"));
    assert!(poll.contains("75%") && poll.contains("25%") && poll.matches("data-pg-win=\"\"").count() == 1 && poll.matches("role=\"progressbar\"").count() == 2, "{poll}");
    let empty = page(|| progressbar!(poll, rows: [("Sea", 0), ("City", 0)]));
    assert!(empty.contains("0%") && !empty.contains("data-pg-win=\"\""));
    let stages = page(|| progressbar!(step: 1, value: 50, stages: [("Build", "4 s"), ("Test", ""), ("Ship", "")]));
    assert!(stages.contains("aria-current=\"step\"") && stages.contains(", Done") && stages.contains(", In progress") && stages.contains(", Waiting"), "{stages}");
    assert!(page(|| progressbar!(step: 3, stages: ["A", "B", "C"])).contains("data-pg-phase=\"done\""));
    let marks = page(|| progressbar!(value: 60, marks: [(50, "Mug", icons::gift()), (100, "Trip", icons::star())]));
    assert!(marks.matches("<li ").count() == 2 && marks.contains(", reached"), "{marks}");
    for odd in [page(|| progressbar!(parts: Vec::<(&str, i32)>::new())), page(|| progressbar!(rows: Vec::<(&str, i32)>::new())), page(|| progressbar!(stages: Vec::<&str>::new())), page(|| progressbar!(value: 3, marks: Vec::<i32>::new(), segments: 0))] {
        assert!(odd.contains("data-pg-k"));
    }
}

#[test]
fn time_is_kept_by_the_sheet() {
    let story = page(|| progressbar!(time: 5, segments: 4, value: 1, onend: || {}));
    assert!(story.contains("--pg-time:5s") && story.contains("--pg-a1:25;--pg-a2:50") && story.contains("data-pg-clock=\"odd\""), "{story}");
    let short = page(|| progressbar!(time: 24, label: "Again in"));
    assert!(short.contains("--pg-a1:100;--pg-a2:0") && short.contains("ot-pg-left"));
    assert_eq!([lasting(9.0), lasting(95.0), lasting(600.0), lasting(7260.0), lasting(-1.0)], ["9\u{a0}s", "1\u{a0}min 35\u{a0}s", "10\u{a0}min", "2\u{a0}h 1\u{a0}min", ""]);
    let mut pulse = Pulse::default();
    for beat in 0..10 {
        pulse.beat(beat as f64 * 500.0, beat as f64 * 5.0);
    }
    assert_eq!(pulse.left(4500.0, 100.0).map(f64::round), Some(6.0));
    pulse.beat(5000.0, 0.0);
    assert_eq!(pulse.left(5000.0, 100.0), None);
    assert_eq!(Scale::new(None, None).share(40.0), 40.0);
    for (name, good) in [("spring", true), ("cubic-bezier(.2,0,0,1)", true), ("linear(0,1)", true), ("url(x)", false), ("linear(0;1)", false), ("ease}", false)] {
        assert_eq!(curve(name).is_some(), good, "{name}");
    }
}

#[test]
fn it_fits_into_loops_and_branches() {
    let list = page(|| div![(0..200).map(|_| progressbar!(value: 40)).collect::<Vec<Node>>()]);
    assert!(list.len() < 200 * 1500, "{}", list.len());
    for on in [true, false] {
        let page = page(move || div![if on { progressbar!(value: 1, eta, finish) } else { progressbar!(value: 2) }]);
        assert_eq!(page.contains("data-pg-k"), on);
    }
    let own = page(|| progressbar!(value: 30, glow, class: "max-w-xs", head_class: "gap-9", value_class: "text-lg", rail_class: "my-2", foot_class: "text-xs", track_class: "h-6", label: "A", note: "B", show, data-test: "x"));
    for class in ["max-w-xs", "gap-9", "text-lg", "my-2", "h-6"] {
        assert!(own.contains(class), "{class}");
    }
    assert!(own.contains("data-test=\"x\""));
    let with = page(|| progressbar!(value: 30, card, aside: badge!("New"), p!["Below"]));
    assert!(with.contains("New") && with.contains("Below"));
}
