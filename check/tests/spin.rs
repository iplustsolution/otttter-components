#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::pace::paint::{groove, paper, Dye};
use otttter_components::kit::pace::read::Phase;
use otttter_components::kit::spin::forms::{form, FORMS, KEYS, MOVES};
use otttter_components::kit::spin::words::{say, Say};
use otttter_components::kit::spin::{paint, weight};
use otttter_components::kit::Spinner;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\"") && !page.contains("NaN") && !page.contains("inf%"), "{page}");
    for css in sheets(&page) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains(['~', '&']) && !css.contains("MOVE") && !css.contains("EXPO"), "{css}");
        for name in css.split("--a:ot-sp-").skip(1).filter_map(|rest| rest.split([';', '}']).next()) {
            assert!(css.contains(&format!("@keyframes ot-sp-{name}{{")), "no motion named {name}");
        }
    }
    page
}

fn sheets(page: &str) -> Vec<&str> {
    page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()).collect()
}

#[test]
fn a_plain_ring_is_classes_only() {
    let views: [fn() -> Node; 7] = [
        || spinner!(),
        || spinner!(xs),
        || spinner!(ring, lg, primary),
        || spinner!(label: "Saving…"),
        || spinner!(sm, label: "Syncing", label_class: "text-stone-500"),
        || spinner!(lg, class: "text-fuchsia-500 opacity-80", id: "mine"),
        || spinner!(inline, label: "Checking"),
    ];
    for view in views {
        let page = page(view);
        assert!(!page.contains("<style>") && !page.contains("data-sp") && page.len() < 1250, "{} {page}", page.len());
        assert_eq!(page.matches("role=\"status\"").count(), 1);
    }
    let one = page(|| spinner!());
    assert!(one.contains(">Loading</span>") && one.contains("motion-reduce:animate-pulse"), "{one}");
    assert!(!page(|| spinner!(label: "Saving…")).contains(">Loading<"));
    assert!(page(|| spinner!(lg, class: "text-fuchsia-500", id: "mine")).contains("id=\"mine\""));
}

#[test]
fn the_ring_draws_without_a_component_around_it() {
    assert!(spinner!(dots, primary, label: "Loading posts").to_string().contains("Loading posts"));
    let many = page(|| div![(0..200).map(|at| if at % 2 == 0 { spinner!() } else { spinner!(sm) }).collect::<Vec<Node>>()]);
    assert_eq!(many.matches("<svg").count(), 200);
}

#[test]
fn every_form_ships_all_it_needs() {
    assert!(FORMS.len() >= 45);
    for one in FORMS {
        let page = page(move || spinner!(form: one.name, violet));
        assert!(page.contains(&format!("data-sp=\"{}\"", one.name)), "{page}");
        assert!(sheets(&page).iter().map(|css| css.len()).sum::<usize>() < 4_500, "{} {}", one.name, sheets(&page)[0].len());
        assert!(page.contains("prefers-reduced-motion"));
        assert!(Spinner::<()>::WORDS.contains(&one.name), "{} is no word", one.name);
    }
    for (name, body) in KEYS {
        assert!(!body.contains("width:") && !body.contains("height:") && !body.contains("top:") && !body.contains("box-shadow"), "{name} moves the page");
    }
    assert_eq!(form("wifi").map(|form| form.name), Some("signal"));
    assert!(form("nothing like it").is_none());
}

#[test]
fn a_state_ends_in_its_place() {
    let now = |state: &'static str| page(move || spinner!(state: state, value: 64, xl, done_text: "Live"));
    for (state, stage) in [("busy", "busy"), ("run", "run"), ("done", "done"), ("failed", "fail"), ("paused", "pause"), ("waiting", "wait"), ("nonsense", "run")] {
        let page = now(state);
        assert!(page.contains(&format!("data-sp-now=\"{stage}\"")), "{state} {page}");
        assert_eq!(page.contains("role=\"progressbar\""), stage == "run");
        assert_eq!(page.matches("ot-sp-end\"").count(), 1, "the same drawing in every state");
    }
    assert!(now("done").contains(">Live</span>"));
    assert!(page(|| spinner!(failed)).contains(">Failed<"));
    assert!(page(|| spinner!(failed, vivid)).contains("text-red-600"));
    let mut p = Spinner::<()> { value: Some(Num(100.0)), ..Default::default() };
    assert_eq!(p.stage(), Phase::Run);
    p.look.set_in("finish", Spinner::<()>::WORDS);
    assert_eq!(p.stage(), Phase::Done);
    let unknown: Option<i32> = None;
    assert!(page(move || spinner!(value: unknown)).contains("data-sp-now=\"busy\""));
    assert!(page(|| spinner!(value: 3, max: 4)).contains("aria-valuenow=\"75\""));
    assert!(page(|| spinner!(value: 900)).contains("aria-valuenow=\"100\""));
}

#[test]
fn it_swaps_with_what_it_holds() {
    let busy = page(|| spinner!(busy: true, "Save"));
    assert!(busy.contains("inert=\"\"") && busy.contains("aria-busy=\"true\"") && !busy.contains("data-sp-off=\"\""), "{busy}");
    let calm = page(|| spinner!(busy: false, "Save"));
    assert!(!calm.contains("inert=\"\"") && calm.contains("data-sp-off=\"\"") && calm.contains("Save"), "{calm}");
}

#[test]
fn it_can_be_closed_and_come_late() {
    let shut = page(|| {
        let on = state(false);
        spinner!(open: on)
    });
    assert!(shut.contains("hidden=\"\"") && shut.contains("aria-hidden=\"true\""), "{shut}");
    let held = page(|| spinner!(busy: false, hold));
    assert!(!held.contains("hidden=\"\"") && held.contains("data-sp-off=\"\""), "{held}");
    assert!(page(|| spinner!(delay: 400)).contains("--sp-wait:0.4s"));
}

#[test]
fn numbers_and_curves_are_safe() {
    let page_ = page(|| spinner!(px: 48, stroke: 6, every: 900, steps: 8, phase: 0.25));
    for part in ["font-size:48px", "--sp-s:0.125", "--sp-t:0.9s", "steps(8)", "--sp-h:-0.25"] {
        assert!(page_.contains(part), "{part} {page_}");
    }
    let wild = page(|| spinner!(px: f64::NAN, stroke: -4, every: 0, steps: f64::INFINITY, phase: f64::NAN, curve: "red;}body{display:none"));
    assert!(!wild.contains("display:none}") && !wild.contains("body{"), "{wild}");
    assert_eq!(weight(16.0), 0.125);
    assert_eq!(weight(32.0) * 32.0, 3.0);
}

#[test]
fn own_pictures_move() {
    for motion in MOVES {
        let page = page(move || spinner!(icon: icons::rocket(), motion: motion));
        assert!(page.contains(&format!("data-sp-m=\"{motion}\"")), "{page}");
    }
    let logo = page(|| spinner!(src: "/art/icon.png", ringed));
    assert!(logo.contains("alt=\"\"") && logo.contains("data-sp-ringed"), "{logo}");
}

#[test]
fn words_take_turns_and_are_read_once() {
    let page = page(|| spinner!(words: ["Reading", "Thinking", "Writing"], label: "Working"));
    assert!(page.contains("data-sp-n=\"3\"") && page.contains("ot-sp-turn-3") && page.contains(">Working</span>"), "{page}");
    assert!(!page.contains(">Loading<"));
}

#[test]
fn it_speaks_fourteen_languages() {
    for lang in ["en", "en-us", "es", "fr", "de", "it", "pt", "nl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        for what in Say::ALL {
            let text = say(Some(lang), what);
            assert!(!text.is_empty(), "{lang} {what:?}");
            assert_eq!(text.matches("{}").count(), say(None, what).matches("{}").count(), "{lang} {text}");
        }
    }
    assert!(page(|| spinner!(lang: "de")).contains("Wird geladen"));
    assert!(page(|| spinner!(lang: "de", say: "Moment")).contains(">Moment<"));
}

#[test]
fn colors_can_be_seen() {
    for color in Color::ALL {
        assert!(paint(color).contains("dark:text-["), "{color:?}");
        for dark in [false, true] {
            let at = usize::from(dark);
            assert!(Dye::of(color).pair()[at].contrast(groove(dark)) >= 2.99, "{color:?}");
        }
    }
    for code in ["#7c3aed", "#ffff00", "#ffffff", "#000000", "oklch(0.9 0.1 200)"] {
        let dye = Dye::read(code).expect("a color");
        for dark in [false, true] {
            assert!(dye.deep().pair()[usize::from(dark)].contrast(paper(dark)) >= 4.5, "{code}");
        }
        assert!(page(move || spinner!(color: code, label: "Own")).contains("ot-sp-dye"));
    }
    let words = page(|| spinner!(colors: ["#4285f4", "#ea4335", "#fbbc05"]));
    assert!(words.contains("circle:nth-child(3n+3)") && words.contains("circle:nth-child(3n+4)"), "{words}");
}

#[test]
fn every_look_and_skin_draws() {
    for look in Variant::ALL {
        let page = page(move || spinner!(look: look.name(), violet, sm, label: "One"));
        assert!(!page.contains("hover:"), "{page}");
    }
    macro_rules! each {
        ($($word:ident),* $(,)?) => {$(
            assert!(page(|| spinner!($word, label: "One")).contains(concat!("data-sp-skin=\"", stringify!($word), "\"")));
            assert!(page(|| spinner!($word, dots, blue, px: 90)).contains(concat!("[data-sp-skin=", stringify!($word), "]")), concat!(stringify!($word), " brings its own rule"));
        )*};
    }
    each!(neon, aurora, clay, crystal, holo, terminal, paper, glass, metal);
    macro_rules! words {
        ($($word:ident),* $(,)?) => {$( page(|| spinner!($word, label: "One")); page(|| spinner!($word, cube, value: 20, xl)); )*};
    }
    words!(thick, thin, flat, bare, slow, fast, calm, reverse, inline, below, top, left, inside, ellipsis, elapsed, shimmer, busy, done, failed, paused, waiting, finish, vivid, ringed, hold, overlay, dim);
}
