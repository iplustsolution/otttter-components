#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::pace::paint::{groove, paper, Dye, HUES};
use otttter_components::kit::ring::draw::dawn;
use otttter_components::kit::ring::shape::{breadth, fit, spot, steps, Dial, Row};
use otttter_components::kit::ring::turn;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

type Drawn = (fn() -> Node, &'static str);

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    assert!(!page.contains("NaN") && !page.contains("inf%") && !page.contains(":inf"), "{page}");
    for css in sheets(&page) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["CALM", "EXPO", "SPRING", "LEND", "SPAN", "BEATS", "STEP", "CHASE", "SURF", "HOVER", "WHEEL", "PARTY", "NUMERALS"] {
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

fn number(page: &str, name: &str) -> f64 {
    var(page, name).trim_end_matches("rem").parse().unwrap_or(f64::NAN)
}

#[test]
fn a_plain_ring_stays_light() {
    let views: [fn() -> Node; 8] = [
        || gauge!(value: 72),
        || gauge!(value: 42, label: "CPU", lg, thick),
        || gauge!(value: 3, max: 8, text: "3/8", label: "Steps", success),
        || gauge!(value: 60, xs),
        || gauge!(value: 60, bare, thin, id: "mine"),
        || gauge!(value: 0),
        || gauge!(value: 100, xl, violet),
        || gauge!(value: 80, class: "w-52", arc_class: "stroke-pink-500", track_class: "stroke-pink-100", text_class: "text-pink-600", label_class: "italic", label: "Own"),
    ];
    for view in views {
        let page = page(view);
        assert!(!page.contains("<style>") && !page.contains("data-gg") && page.len() < 3000, "{} {page}", page.len());
        assert_eq!(page.matches("role=\"progressbar\"").count(), 1);
    }
    let one = page(|| gauge!(value: 72));
    assert!(one.contains("aria-valuenow=\"72\"") && one.contains("aria-valuetext=\"72%\"") && one.contains("aria-label=\"Progress\""), "{one}");
    let own = page(|| gauge!(value: 80, arc_class: "stroke-pink-500", track_class: "stroke-pink-100"));
    assert!(own.contains("stroke-pink-500") && own.contains("stroke-pink-100") && !own.contains("stroke-stone-900/[0.09]"), "{own}");
    assert!(page(|| gauge!(value: 0)).contains("opacity=\"0\""));
}

#[test]
fn it_never_lies() {
    assert!(page(|| gauge!(value: 99.6)).contains("aria-valuetext=\"99%\""));
    assert!(page(|| gauge!(value: 0.2)).contains("&lt;1%"));
    for (value, max, now, share) in [(150.0, 100.0, "100", "100"), (-5.0, 100.0, "0", "0"), (5.0, 0.0, "0", "0"), (3.0, 12.0, "3", "25")] {
        let page = page(move || gauge!(value: value, max: max, soft));
        assert!(page.contains(&format!("aria-valuenow=\"{now}\"")) && var(&page, "--gg-v") == share, "{value} {} {page}", var(&page, "--gg-v"));
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let page = page(move || gauge!(value: value));
        assert!(page.contains("aria-busy=\"true\"") && !page.contains("aria-valuenow"), "{page}");
    }
    let unknown = page(|| gauge!());
    assert!(unknown.contains("aria-busy=\"true\"") && !unknown.contains("%<"), "{unknown}");
    let over = page(|| gauge!(value: 124, over));
    assert!(over.contains("aria-valuenow=\"124\"") && over.contains("ot-gg-dusk") && number(&over, "--gg-v") == 124.0, "{over}");
    let capped = page(|| gauge!(value: 124, soft));
    assert!(!capped.contains("class=\"ot-gg-dusk\"") && number(&capped, "--gg-v") == 100.0);
    let named = page(|| gauge!(value: 712, min: 300, max: 850, half, zones: [(580, "red", "Poor"), (740, "lime", "Good"), (850, "green", "Great")], label: "Credit"));
    assert!(named.contains("role=\"meter\"") && named.contains("aria-valuemin=\"300\"") && named.contains("Good") && !named.contains("Great"), "{named}");
}

#[test]
fn colors_can_be_seen_everywhere() {
    let mut all: Vec<Dye> = Color::ALL.iter().map(|color| Dye::of(*color)).collect();
    all.extend(HUES.iter().filter_map(|hue| Dye::read(hue.name)));
    all.extend(["#0f766e", "#ffff00", "#ffffff", "#000000", "oklch(0.9 0.1 200)", "hotpink"].iter().filter_map(|code| Dye::read(code)));
    assert!(all.len() > 50, "{}", all.len());
    for dye in all {
        for dark in [false, true] {
            let at = usize::from(dark);
            let seen = |one: Dye, behind: Rgba| one.pair()[at].contrast(behind);
            assert!(seen(dye, groove(dark)) >= 2.99, "head {dye:?} {}", seen(dye, groove(dark)));
            assert!(seen(dawn(dye), groove(dark)) >= 2.99, "start {dye:?} {}", seen(dawn(dye), groove(dark)));
            assert!(seen(dye.deep(), paper(dark)) >= 4.5, "word {dye:?}");
            assert!(seen(dye.base().on(), dye.base().pair()[at]) >= 4.3, "in the water {dye:?}");
        }
    }
}

#[test]
fn every_word_is_drawn_with_its_own_rules() {
    macro_rules! each {
        ($($word:ident $css:literal),* $(,)?) => {$(
            for page in [page(|| gauge!(value: 40, $word, label: "One")), page(|| gauge!(value: 100, $word, violet, xl)), page(|| gauge!($word, value: 0, half)), page(|| gauge!(value: 64, $word, segments: 8, sm))] {
                assert!(page.contains($css), "{} {page}", stringify!($word));
                assert!(sheets(&page).iter().map(|css| css.len()).sum::<usize>() < 15_000, "{} {}", stringify!($word), sheets(&page)[0].len());
            }
        )*};
    }
    each!(
        waiting "data-gg-phase=\"wait\"", paused "data-gg-phase=\"pause\"", failed "data-gg-phase=\"fail\"", done "data-gg-phase=\"done\"", busy "data-gg-phase=\"busy\"",
        reverse "[data-gg-reverse]", striped "[data-gg-striped]", grow "@keyframes ot-gg-seen", still "[data-gg-still]", flat "[data-gg-flat]", live "[data-gg-live]",
        speedometer ".ot-gg-needle{", needle ".ot-gg-needle{", numbers ".ot-gg-scale{", battery "ot-gg-num",
        soft "ot-gg-lane", outline "ot-gg-", ghost "ot-gg-lane", dashed "ot-gg-lane", glow ".ot-gg-glow{", shadow ".ot-gg-glow{", raised "[data-gg-paint=raised]", glass "[data-gg-paint=glass]", gradient "ot-gg-arc",
        neon "[data-gg-skin=neon]", aurora "[data-gg-skin=aurora]", clay "[data-gg-skin=clay]", crystal "[data-gg-skin=crystal]", holo "[data-gg-skin=holo]", terminal "[data-gg-skin=terminal]", paper "[data-gg-skin=paper]", metal "[data-gg-skin=metal]"
    );
    let forms: [Drawn; 23] = [
        (|| gauge!(value: 40, half, ends), ".ot-gg-ends>"),
        (|| gauge!(value: 40, pie), "[data-gg-form=pie]"),
        (|| gauge!(value: 40, liquid), "@keyframes ot-gg-surf"),
        (|| gauge!(value: 40, sphere), "[data-gg-form=sphere]"),
        (|| gauge!(value: 19, min: -10, max: 40, thermo, unit: "°C"), "[data-gg-form=thermo]"),
        (|| gauge!(value: 290, compass), ".ot-gg-rose{"),
        (|| gauge!(value: 40, sound), "@keyframes ot-gg-beat"),
        (|| gauge!(value: 40, square, btn!("Go")), ".ot-gg-frame"),
        (|| gauge!(value: 40, squircle), ".ot-gg-frame"),
        (|| gauge!(value: 40, segments: 5), "[data-gg-cells]"),
        (|| gauge!(value: 40, dots: 12), "data-gg-cells=\"dots\""),
        (|| gauge!(value: 40, ticks: 60), "data-gg-cells=\"ticks\""),
        (|| gauge!(value: 40, petals: 9), "data-gg-cells=\"petals\""),
        (|| gauge!(value: 40, buffer: 60), "[data-gg-under=buffer]"),
        (|| gauge!(value: 40, before: 20), "[data-gg-under=ghost]"),
        (|| gauge!(value: 40, target: 80), "--gg-goal:80"),
        (|| gauge!(value: 100, finish), ".ot-gg-tick{"),
        (|| gauge!(value: 100, confetti), ".ot-gg-party>"),
        (|| gauge!(value: 40, icon: icons::star()), ".ot-gg-icon{"),
        (|| gauge!(value: 40, trend: 4), ".ot-gg-trend{"),
        (|| gauge!(value: 40, bands, zones: [(50, "red"), (100, "green")]), ".ot-gg-bands>"),
        (|| gauge!(value: 40, stroke: 3, start: 90, glide: 0.4, curve: "spring"), "--gg-w:3"),
        (|| gauge!(value: 40, arc: 200, gap: "top"), "--gg-sw:200"),
    ];
    for (view, css) in forms {
        let page = page(view);
        assert!(page.contains(css), "{css} {page}");
    }
    for motion in ["spin", "comet", "orbit", "pulse", "chase", "swing", "radar", "dots"] {
        let page = page(move || gauge!(busy, motion: motion));
        assert!(page.contains("aria-busy=\"true\"") && page.contains("animation:ot-gg-"), "{motion} {page}");
    }
}

#[test]
fn text_always_fits_inside_the_ring() {
    for (wide, radius) in [(5.0, 44.0), (9.0, 40.0), (14.0, 35.0)] {
        for (value, max, currency, text) in [(100.0, 100.0, "", "100"), (1_200_000.0, 2_000_000.0, "USD", "1.2"), (9_200.0, 10_000.0, "", "9,200"), (72.4, 100.0, "", "72")] {
            for size in ["md", "lg", "xl"] {
                let page = page(move || gauge!(value: value, max: max, currency: currency, unit: if currency.is_empty() { "kg" } else { "" }, stroke: wide, size: size, soft));
                let big = number(&page, "--gg-fs");
                assert!(big > 8.0 && breadth(text) * big / 2.0 < radius, "{wide} {text} {size} {big}");
            }
        }
    }
    let row = |wide: f64| Row { wide, scale: 1.0, least: 0.0, tall: 1.0 };
    let mut last = f64::MAX;
    for wide in [0.6, 1.2, 1.8, 2.4, 3.6, 6.0] {
        let size = fit(&[row(wide)], 36.0, None, 60.0);
        assert!(size <= last && (wide * size / 2.0).hypot(size * 0.33) <= 36.5, "{wide} {size}");
        last = size;
    }
}

#[test]
fn a_scale_is_round_and_never_crowded() {
    assert_eq!(steps(0.0, 100.0, 5.0), [0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
    assert_eq!(steps(0.0, 8_000.0, 8.0).len(), 9);
    assert!(steps(5.0, 5.0, 5.0).is_empty());
    for (low, high) in [(0.0, 240.0), (0.0, 8_000.0), (-40.0, 60.0), (0.0, 1.0), (0.0, 1_000_000.0), (3.0, 17.0)] {
        for class in ["w-32", "w-56"] {
            let page = page(move || gauge!(value: low, min: low, max: high, speedometer, class: class));
            let marks: Vec<(f64, f64, String)> = page.split("<text ").skip(1).map(|rest| {
                let read = |name: &str| rest.split(&format!("{name}=\"")).nth(1).and_then(|rest| rest.split('"').next()).and_then(|one| one.parse().ok()).unwrap_or(f64::NAN);
                (read("x"), read("y"), rest.split('>').nth(1).and_then(|rest| rest.split('<').next()).unwrap_or_default().to_string())
            }).collect();
            assert!(marks.len() >= 3, "{low} {high} {page}");
            for two in marks.windows(2) {
                let apart = (two[0].0 - two[1].0).abs() > (breadth(&two[0].2) + breadth(&two[1].2)) * 3.0 || (two[0].1 - two[1].1).abs() > 6.0;
                assert!(apart, "{two:?}");
            }
            let tip = page.split("ot-gg-hand\" d=\"M49.3 ").nth(1).and_then(|rest| rest.split('Q').next()).and_then(|top| top.parse::<f64>().ok()).unwrap_or(f64::NAN);
            for (x, y, text) in &marks {
                let near = ((x - 50.0).abs() - breadth(text) * 3.0).max(0.0).hypot(((y - 2.1 - 50.0).abs() - 2.1).max(0.0));
                assert!(50.0 - tip <= near.max(21.5), "the needle runs over {text}: {tip} {near}");
            }
        }
    }
}

#[test]
fn shapes_are_exact() {
    let dial = Dial { start: 0.0, sweep: 360.0, wide: 10.0, edge: 1.0, round: true };
    assert!(dial.full() && (dial.radius() - 44.0).abs() < 1e-9 && (dial.inner() - 39.0).abs() < 1e-9);
    let (x, y) = spot(90.0, 40.0);
    assert!((x - 90.0).abs() < 1e-9 && (y - 50.0).abs() < 1e-9);
    assert!((dial.angle(25.0) - 90.0).abs() < 1e-9);
    for (from, to, shown) in [(350.0, 10.0, 370.0), (10.0, 350.0, -10.0), (0.0, 90.0, 90.0), (720.0, 90.0, 810.0), (0.0, 180.0, 180.0)] {
        assert!((turn(from, to) - shown).abs() < 1e-9 || (turn(from, to) - shown).abs() == 360.0, "{from} {to} {}", turn(from, to));
        assert!((turn(from, to) - from).abs() <= 180.0);
    }
}

#[test]
fn states_bring_their_words() {
    let run = |state: &'static str| page(move || gauge!(value: 62, state: state, label: "Backup"));
    for (state, word) in [("paused", "Paused"), ("waiting", "Waiting"), ("failed", "Failed"), ("done", "Done")] {
        assert!(run(state).contains(word) && run(state).contains("role=\"status\""), "{state} {}", run(state));
    }
    assert!(!run("run").contains("Paused") && run("run").contains("aria-valuenow=\"62\""));
    assert!(run("done").contains("aria-valuenow=\"100\""));
    let words = page(|| gauge!(value: 1, waiting, waiting_text: "Warten", label: "A"));
    assert!(words.contains("Warten") && !words.contains("Waiting"));
    assert!(page(|| gauge!(value: 100, finish)).contains("data-gg-phase=\"done\"") && page(|| gauge!(value: 100, soft)).contains("data-gg-phase=\"run\""));
    let held = page(|| gauge!(value: 62, square, state: "run", btn!("Publish")));
    assert!(held.contains("Publish") && !held.contains("class=\"ot-gg-num\"") && held.contains("<span role=\"progressbar\""), "{held}");
    let both = page(|| gauge!(value: 62, square, show: "percent", btn!("Publish")));
    assert!(both.contains("Publish") && both.contains("class=\"ot-gg-num\""), "{both}");
}

#[test]
fn rings_and_shares_are_read_out() {
    let rings = page(|| gauge!(label: "Today", legend, rings: [("Move", 116, "rose", icons::arrow_right()), ("Stand", 66, "cyan", icons::arrow_up())]));
    assert!(rings.contains("role=\"img\"") && rings.contains("aria-label=\"Today: Move 116%, Stand 66%\"") && rings.matches("<li").count() == 2, "{rings}");
    let parts = page(|| gauge!(label: "Plan", unit: "GB", max: 128, legend, parts: [("Photos", 46, "blue"), ("Apps", 28, "#ff00aa")], rest: "Free"));
    assert!(parts.contains("Photos 46\u{a0}GB") && parts.contains("54\u{a0}GB"), "{parts}");
    let bars = page(|| gauge!(bars, rings: [("Rust", 82, "orange"), ("Sales", 31, "teal")]));
    assert!(bars.contains("ot-gg-names") && bars.contains("Rust"));
    for odd in [page(|| gauge!(rings: Vec::<(&str, i32)>::new())), page(|| gauge!(parts: Vec::<(&str, i32)>::new())), page(|| gauge!(value: 3, segments: 0, dots: 0, ticks: 0, petals: 0, arc: 0, stroke: 900, colors: Vec::<&str>::new()))] {
        assert!(odd.contains("data-gg-k"), "{odd}");
    }
}

#[test]
fn time_is_kept_by_the_sheet() {
    let focus = page(|| gauge!(time: 25 * 60, controls, label: "Focus", onend: || {}));
    assert!(focus.contains("data-gg-halt=\"\"") && focus.contains("aria-label=\"Start Focus\"") && !focus.contains("aria-label=\"Pause Focus\"") && focus.contains("--gg-time:1500s"), "{focus}");
    assert!(focus.contains("role=\"timer\" aria-label=\"Focus, 25\u{a0}min\"") && !focus.contains("aria-valuenow"), "{focus}");
    let live = page(|| gauge!(time: 60, controls, live, label: "Tea"));
    assert!(!live.contains("data-gg-halt=\"\"") && live.contains("aria-label=\"Pause Tea\""), "{live}");
    let words = page(|| gauge!(time: 60, controls, start_text: "Los", reset_text: "Neu", label: "Tee"));
    assert!(words.contains("aria-label=\"Los Tee\"") && words.contains("aria-label=\"Neu Tee\""), "{words}");
    let water = page(|| gauge!(time: 60, liquid, controls));
    assert!(water.matches("<button").count() == 2 && water.matches("class=\"ot-gg-btn\"").count() == 4, "{water}");
    let fills = page(|| gauge!(time: 60, rise));
    assert!(fills.contains("--gg-a1:0;--gg-a2:100"), "{fills}");
}

#[test]
fn it_fits_into_loops_and_branches() {
    let list = page(|| div![(0..200).map(|_| gauge!(value: 40)).collect::<Vec<Node>>()]);
    assert!(list.len() < 200 * 1900, "{}", list.len() / 200);
    for on in [true, false] {
        let page = page(move || div![if on { gauge!(value: 1, finish, ondone: || {}) } else { gauge!(value: 2) }]);
        assert_eq!(page.contains("data-gg-k"), on);
    }
    let own = page(|| gauge!(value: 30, glow, needle, class: "mx-auto", middle_class: "gap-9", text_class: "text-lg", track_class: "opacity-50", label_class: "italic", needle_class: "text-red-500", dial_class: "p-1", caption_class: "mt-4", caption: "Below", label: "A", data-test: "x"));
    for class in ["mx-auto", "gap-9", "text-lg", "opacity-50", "italic", "text-red-500", "p-1", "mt-4", "Below"] {
        assert!(own.contains(class), "{class} {own}");
    }
    assert!(own.contains("data-test=\"x\""));
    for with in [page(|| gauge!(value: 40, liquid, btn!("Go"))), page(|| gauge!(rings: [("Move", 40)], btn!("Go"))), page(|| gauge!(busy, squircle, btn!("Go"))), page(|| gauge!(value: 40, pie, btn!("Go")))] {
        assert!(with.matches("<button").count() == 1 && with.contains(">Go<"), "{with}");
    }
    let bound = page(|| {
        let level = state(58);
        gauge!(bind: level, soft)
    });
    assert!(bound.contains("aria-valuenow=\"58\""));
}
