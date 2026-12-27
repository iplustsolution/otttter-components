#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::color::math::{parse, Rgba};
use otttter_components::kit::load::{stages, Stay, Terms};
use otttter_components::kit::pace::paint::Dye;
use otttter_components::kit::pace::read::{PaceStages, Phase};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\"") && !page.contains("NaN") && !page.contains("inf%"), "{page}");
    for css in page.split("<style").skip(1).filter_map(|rest| rest.split_once('>')).filter_map(|(_, rest)| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains(['~', '&']) && !css.contains("MOVE") && !css.contains("EXPO"), "{css}");
        let names = css.split("animation:ot-ld-").skip(1).chain(css.split("--a:ot-ld-").skip(1));
        for name in names.filter_map(|rest| rest.split([' ', ';', '}']).next()) {
            assert!(css.contains(&format!("@keyframes ot-ld-{name}{{")), "no motion named {name}");
        }
    }
    page
}

#[test]
fn old_calls_still_work() {
    let plain = page(|| loader!());
    assert!(plain.contains("Loading\u{2026}") && plain.contains("role=\"status\"") && plain.contains("aria-live=\"polite\""), "{plain}");
    assert!(!plain.contains("<style"), "{plain}");
    assert!(plain.len() < 1600, "{}", plain.len());
    let named = page(|| loader!(label: "Fetching orders", dots, primary));
    assert!(named.contains("Fetching orders") && named.contains("data-sp=\"dots\""), "{named}");
    let quiet = page(|| loader!(label: ""));
    assert!(quiet.contains("sr-only") && quiet.contains(">Loading<"), "{quiet}");
    let mine = page(|| loader!(label: "Custom", class: "rounded-2xl py-2", label_class: "uppercase", id: "wait"));
    assert!(mine.contains("py-2") && !mine.contains("py-8") && mine.contains("uppercase") && mine.contains("id=\"wait\""), "{mine}");
}

#[test]
fn it_opens_and_closes() {
    let open = page(|| {
        let busy = state(true);
        div![class: "relative", loader!(overlay, open: busy)]
    });
    assert!(!open.contains("hidden=\"\"") && open.contains("absolute inset-0"), "{open}");
    let shut = page(|| {
        let busy = state(false);
        div![class: "relative", loader!(overlay, open: busy), loader!(fixed, bind: busy)]
    });
    assert_eq!(shut.matches("hidden=\"\"").count(), 2, "{shut}");
    assert!(shut.contains("ot-ld-lock"), "{shut}");
}

#[test]
fn it_wraps_what_is_coming() {
    let busy = page(|| {
        let busy = state(true);
        loader!(open: busy, reveal: "iris", p!["Orders this week"], p!["128"])
    });
    assert!(busy.contains("inert=\"\"") && busy.contains("Orders this week") && busy.contains("aria-busy=\"true\"") && busy.contains("data-ld-out=\"iris\""), "{busy}");
    let calm = page(|| {
        let busy = state(false);
        loader!(open: busy, p!["Orders this week"])
    });
    assert!(!calm.contains("inert=\"\"") && !calm.contains("aria-busy=\"true\"") && calm.contains("hidden=\"\""), "{calm}");
}

#[test]
fn a_child_without_a_state_stands_in_the_loader() {
    let html = page(|| loader!(label: "Wait", p!["Have a tea"]));
    assert!(html.contains("Have a tea") && !html.contains("inert=\"\""), "{html}");
}

#[test]
fn time_needs_no_code() {
    let html = page(|| loader!(delay: 300, slow: 8, timeout: 20, retry: "/orders", text: "Two seconds, please"));
    for want in ["--ld-wait:0.3s", "--ld-t1:8.3s", "--ld-t2:20.3s", "--ld-t0:8.3s", "Still working\u{2026}", "This is taking longer than usual.", "href=\"/orders\"", "Try again", "Two seconds, please"] {
        assert!(html.contains(want), "{want}\n{html}");
    }
    let own = page(|| loader!(slow: 4, slow_text: "Nearly", timeout: 9, late_text: "Sorry", lang: "de", retry: "/"));
    assert!(own.contains("Nearly") && own.contains("Sorry") && own.contains("Erneut versuchen") && own.contains("Wird geladen\u{2026}"), "{own}");
}

#[test]
fn it_asks_the_person() {
    let html = page(|| loader!(fixed, oncancel: || {}, onretry: || {}, state: "failed", failed_text: "The bank said no", text: "Your card was not charged."));
    assert!(html.contains("Cancel") && html.contains("Try again") && html.contains("The bank said no") && html.contains("Your card was not charged."), "{html}");
    let calm = page(|| loader!(onretry: || {}));
    assert!(!calm.contains("Try again"), "{calm}");
}

#[test]
fn steps_know_their_state() {
    let row = |steps: PaceStages, at: Option<f64>, whole: Phase| stages(&steps, at, whole).into_iter().map(|(step, phase)| format!("{} {} {}", step.name, phase.name(), step.time)).collect::<Vec<_>>();
    assert_eq!(row(["a", "b", "c"].into(), Some(1.0), Phase::Busy), ["a done ", "b run ", "c wait "]);
    assert_eq!(row([("a", "2 s"), ("b", "")].into(), Some(1.0), Phase::Fail), ["a done 2 s", "b fail "]);
    assert_eq!(row([("a", "done"), ("b", "failed")].into(), None, Phase::Busy), ["a done ", "b fail "]);
    assert_eq!(row(["a", "b"].into(), None, Phase::Done), ["a done ", "b done "]);
    let html = page(|| loader!(ai, steps: ["Read 4 files", ("Compare", "3 s"), "Write"], at: 1));
    assert!(html.contains("aria-current=\"step\"") && html.contains("data-sp=\"sparkle\"") && html.contains("Thinking") && html.contains("3 s"), "{html}");
    let folded = page(|| loader!(steps: ["One", "Two", "Three"], at: 2, fold));
    assert!(folded.contains("<details") && folded.contains("2 of 3"), "{folded}");
}

#[test]
fn numbers_are_told() {
    let html = page(|| loader!(label: "Uploading", bytes: 4_200_000, total: 8_400_000, eta: 12));
    assert!(html.contains("aria-valuenow=\"50\"") && html.contains("4.01 of 8.01")&& html.contains("12\u{a0}s left"), "{html}");
    let line = page(|| loader!(route, value: 40));
    assert!(line.contains("role=\"progressbar\"") && line.contains("aria-valuenow=\"40\"") && line.contains("fixed"), "{line}");
    let place = page(|| loader!(queue, place: 12));
    assert!(place.contains(">12<") && place.contains("Your place in the line"), "{place}");
}

#[test]
fn every_scene_is_drawn() {
    for name in ["chat", "map", "file", "image", "code", "payment", "queue", "chart", "travel", "video", "list"] {
        let scene = otttter_components::kit::load::scenes::scene(name).unwrap();
        assert!(scene.html.starts_with("<svg") && scene.html.ends_with("</svg>"), "{name}");
        assert_eq!(scene.html.matches("<g>").count(), scene.html.matches("</g>").count(), "{name}");
        assert_eq!(scene.html.matches("<svg").count(), scene.html.matches("</svg>").count(), "{name}");
        for part in scene.css.split("ot-ld-").skip(1) {
            let key: String = part.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            assert!(otttter_components::kit::load::scenes::KEYS.iter().any(|(name, _)| *name == key), "{name} {key}");
        }
    }
    let html = page(|| loader!(map, payment, label: "Looking for a driver"));
    assert_eq!(html.matches(" data-ld-s=\"").count(), 1, "{html}");
    let pay = page(|| loader!(payment, done));
    assert!(pay.contains("data-ld-now=\"done\"") && !pay.contains("Please keep"), "{pay}");
}

#[test]
fn leaving_waits_for_the_least_time() {
    let stay = Stay { on: true, ending: false, from: 1000.0 };
    let off = Stay { on: false, ending: false, from: 1000.0 };
    assert_eq!(stay.leave(1200.0, Terms { least: 600.0, ..Terms::default() }), [(400, off)]);
    assert_eq!(stay.leave(3000.0, Terms { least: 600.0, ..Terms::default() }), [(0, off)]);
    assert_eq!(stay.leave(1200.0, Terms { delay: 300.0, least: 600.0, finish: true }), [(0, off)]);
    assert_eq!(stay.leave(2000.0, Terms { finish: true, ..Terms::default() }), [(0, Stay { ending: true, ..stay }), (900, off)]);
}

#[test]
fn other_places() {
    let foot = page(|| loader!(foot, done, done_text: "That is all"));
    assert!(foot.contains("That is all") && foot.contains("ot-ld-foot"), "{foot}");
    let pull = page(|| loader!(pull, value: 60));
    assert!(pull.contains("Pull to refresh") && !pull.contains("data-ld-full=\"\""), "{pull}");
    let ready = page(|| loader!(pull, value: 100));
    assert!(ready.contains("Let go to refresh") && ready.contains("data-ld-full=\"\""), "{ready}");
    let splash = page(|| loader!(splash, icon: icons::leaf(), name: "Fernly", version: "4.2", ends: 2.4));
    assert!(splash.contains("Fernly") && splash.contains("--ld-ends:2.4s") && splash.contains("data-ld-out=\"curtain\"") && splash.contains("4.2"), "{splash}");
    let log = page(|| loader!(build, log: ["Compiling core", "warning: old lock file", "Done in 4 s"]));
    assert!(log.contains("data-ld-tone=\"warn\"") && log.contains("data-ld-tone=\"good\""), "{log}");
    let tips = page(|| loader!(card, bones, tips: ["Press K to search", "Drag to move"], each: 5));
    assert!(tips.contains("data-sp-n=\"2\"") && tips.contains("--sp-each:5s") && tips.contains("ot-ld-bones"), "{tips}");
}

const INKS: [(&str, f64, f64, f64); 87] = [
    ("stone-300", 0.869, 0.005, 56.366),
    ("stone-400", 0.709, 0.01, 56.259),
    ("stone-500", 0.553, 0.013, 58.071),
    ("stone-600", 0.444, 0.011, 73.639),
    ("slate-400", 0.704, 0.04, 256.788),
    ("slate-600", 0.446, 0.043, 257.281),
    ("gray-400", 0.707, 0.022, 261.325),
    ("gray-600", 0.446, 0.03, 256.802),
    ("zinc-400", 0.705, 0.015, 286.067),
    ("zinc-600", 0.442, 0.017, 285.786),
    ("neutral-400", 0.708, 0.0, 0.0),
    ("neutral-600", 0.439, 0.0, 0.0),
    ("red-400", 0.704, 0.191, 22.216),
    ("red-600", 0.577, 0.245, 27.325),
    ("red-700", 0.505, 0.213, 27.518),
    ("orange-400", 0.75, 0.183, 55.934),
    ("orange-700", 0.553, 0.195, 38.402),
    ("amber-400", 0.828, 0.189, 84.429),
    ("amber-700", 0.555, 0.163, 48.998),
    ("yellow-400", 0.852, 0.199, 91.936),
    ("yellow-700", 0.554, 0.135, 66.442),
    ("lime-400", 0.841, 0.238, 128.85),
    ("lime-700", 0.532, 0.157, 131.589),
    ("green-400", 0.792, 0.209, 151.711),
    ("green-700", 0.527, 0.154, 150.069),
    ("emerald-400", 0.765, 0.177, 163.223),
    ("emerald-700", 0.508, 0.118, 165.612),
    ("teal-400", 0.777, 0.152, 181.912),
    ("teal-700", 0.511, 0.096, 186.391),
    ("cyan-400", 0.789, 0.154, 211.53),
    ("cyan-700", 0.52, 0.105, 223.128),
    ("sky-400", 0.746, 0.16, 232.661),
    ("sky-700", 0.5, 0.134, 242.749),
    ("blue-400", 0.707, 0.165, 254.624),
    ("blue-600", 0.546, 0.245, 262.881),
    ("indigo-400", 0.673, 0.182, 276.935),
    ("indigo-600", 0.511, 0.262, 276.966),
    ("violet-400", 0.702, 0.183, 293.541),
    ("violet-600", 0.541, 0.281, 293.009),
    ("purple-400", 0.714, 0.203, 305.504),
    ("purple-600", 0.558, 0.288, 302.321),
    ("fuchsia-400", 0.74, 0.238, 322.16),
    ("fuchsia-600", 0.591, 0.293, 322.896),
    ("pink-400", 0.718, 0.202, 349.761),
    ("pink-600", 0.592, 0.249, 0.584),
    ("rose-400", 0.712, 0.194, 13.428),
    ("rose-600", 0.586, 0.253, 17.585),
    ("white", 1.0, 0.0, 0.0),
    ("stone-700", 0.374, 0.01, 67.558),
    ("stone-900", 0.216, 0.006, 56.043),
    ("slate-300", 0.869, 0.022, 252.894),
    ("slate-700", 0.372, 0.044, 257.287),
    ("gray-300", 0.872, 0.01, 258.338),
    ("gray-700", 0.373, 0.034, 259.733),
    ("zinc-300", 0.871, 0.006, 286.286),
    ("zinc-700", 0.37, 0.013, 285.805),
    ("neutral-300", 0.87, 0.0, 0.0),
    ("neutral-700", 0.371, 0.0, 0.0),
    ("red-300", 0.808, 0.114, 19.571),
    ("orange-300", 0.837, 0.128, 66.29),
    ("orange-800", 0.47, 0.157, 37.304),
    ("amber-300", 0.879, 0.169, 91.605),
    ("amber-800", 0.473, 0.137, 46.201),
    ("yellow-300", 0.905, 0.182, 98.111),
    ("yellow-800", 0.476, 0.114, 61.907),
    ("lime-300", 0.897, 0.196, 126.665),
    ("lime-800", 0.453, 0.124, 130.933),
    ("green-300", 0.871, 0.15, 154.449),
    ("green-800", 0.448, 0.119, 151.328),
    ("emerald-300", 0.845, 0.143, 164.978),
    ("teal-300", 0.855, 0.138, 181.071),
    ("cyan-300", 0.865, 0.127, 207.078),
    ("sky-300", 0.828, 0.111, 230.318),
    ("blue-300", 0.809, 0.105, 251.813),
    ("blue-700", 0.488, 0.243, 264.376),
    ("indigo-300", 0.785, 0.115, 274.713),
    ("indigo-700", 0.457, 0.24, 277.023),
    ("violet-300", 0.811, 0.111, 293.571),
    ("violet-700", 0.491, 0.27, 292.581),
    ("purple-300", 0.827, 0.119, 306.383),
    ("purple-700", 0.496, 0.265, 301.924),
    ("fuchsia-300", 0.833, 0.145, 321.434),
    ("fuchsia-700", 0.518, 0.253, 323.949),
    ("pink-300", 0.823, 0.12, 346.018),
    ("pink-700", 0.525, 0.223, 3.958),
    ("rose-300", 0.81, 0.117, 11.638),
    ("rose-700", 0.514, 0.222, 16.935),
];

fn worn(classes: &str, dark: bool) -> Rgba {
    let lead = if dark { "dark:text-" } else { "text-" };
    let known = |word: &str| INKS.iter().find(|(name, ..)| word.strip_prefix(lead) == Some(*name)).map(|(_, l, c, h)| Rgba::from_oklch(*l, *c, *h));
    classes.split_whitespace().rev().find_map(known).unwrap_or_else(|| panic!("no ink in {classes}"))
}

fn classes_before<'a>(html: &'a str, start: &str) -> &'a str {
    let rest = html.split_once(start).unwrap_or_else(|| panic!("no {start} in {html}")).1;
    rest.split('"').next().unwrap_or(rest)
}

#[test]
fn every_color_can_be_read_on_every_ground() {
    let code = |text: &str| parse(text).expect("a color");
    let mut poor = Vec::new();
    let mut need = |what: &str, color: &str, dark: bool, found: f64, least: f64| {
        if found < least {
            poor.push(format!("{what} {color} {} {found:.2}", if dark { "dark" } else { "light" }));
        }
    };
    for color in Color::ALL {
        let name = color.name();
        let plain = page(move || loader!(color: name, sm, bar, value: 40, eta: 9, text: "One", label: "Two"));
        let tint = page(move || loader!(color: name, overlay, tint, text: "One", label: "Two"));
        let steps = page(move || loader!(color: name, card, state: "failed", at: 1, steps: ["One", "Two", "Three"]));
        for dark in [false, true] {
            let ink = worn(classes_before(&plain, "class=\"ot-ld "), dark);
            let quiet = worn(classes_before(&plain, "class=\"ot-ld-nums"), dark);
            let (sheet, card) = if dark { ("#0c0a09", "#1c1917") } else { ("#ffffff", "#ffffff") };
            for ground in [sheet, card].map(code) {
                need("title", name, dark, ink.contrast(ground), 4.5);
                need("text", name, dark, quiet.contrast(ground), 4.5);
                need("bar", name, dark, ink.contrast(ground), 3.0);
                need("mark", name, dark, Dye::of(color).pair()[usize::from(dark)].contrast(ground), 2.99);
            }
            let bad = classes_before(steps.split_once("data-ld-now=\"fail\"").expect("a failed step").1, "class=\"min-w-0 ");
            need("failed step", name, dark, worn(bad, dark).contrast(code(card)), 4.5);
            let ink = worn(classes_before(&tint, "class=\"ot-ld "), dark);
            let ground = ink.mix(code(sheet), if dark { 0.87 } else { 0.9 });
            need("title on tint", name, dark, ink.contrast(ground), 4.5);
            need("text on tint", name, dark, worn(classes_before(&tint, "class=\"max-w-[42ch]"), dark).contrast(ground), 4.5);
        }
    }
    let dim = page(|| loader!(overlay, dim, blue, state: "failed", at: 1, steps: ["One", "Two", "Three"], text: "One", label: "Two", oncancel: || {}));
    assert!(dim.matches("text-white/80").count() > 2 && !dim.contains("text-stone-") && !dim.contains("text-blue-"), "{dim}");
    let veil = code("#0c0a09").mix(code("#ffffff"), 0.3);
    assert!(dim.contains("text-red-200") && dim.contains("text-red-300"), "{dim}");
    for (what, ink, least) in [("dim title", "#ffffff", 4.5), ("dim step", "#fecaca", 4.5), ("dim cross", "#fca5a5", 3.0)] {
        need(what, ink, false, code(ink).contrast(veil), least);
    }
    need("dim text", "white/80", false, veil.mix(code("#ffffff"), 0.8).contrast(veil), 4.5);
    for (badge, ground) in [("#dc2626", "#ffffff"), ("#dc2626", "#1c1917"), ("#059669", "#ffffff"), ("#059669", "#1c1917")] {
        need("badge", badge, ground != "#ffffff", code(badge).contrast(code(ground)), 3.0);
    }
    assert!(poor.is_empty(), "{}", poor.join("\n"));
}

#[test]
fn an_end_is_told_by_every_part() {
    let done = page(|| loader!(bar, value: 62, eta: 40, state: "done", vivid));
    assert!(done.contains("aria-valuenow=\"100\"") && done.contains("100%") && !done.contains("40 s"), "{done}");
    assert!(done.contains("data-ld-rest") && done.contains("text-emerald-600"), "{done}");
    let bytes = page(|| loader!(bytes: 10_000_000, total: 20_000_000, state: "done"));
    assert!(bytes.contains("aria-valuenow=\"100\"") && !bytes.contains("10 MB"), "{bytes}");
    let failed = page(|| loader!(bar, value: 62, eta: 40, state: "failed", vivid));
    assert!(failed.contains("aria-valuenow=\"62\"") && failed.contains("text-red-600") && !failed.contains("40 s"), "{failed}");
    assert!(page(|| loader!(chat, state: "paused")).contains(">Paused<"));
    assert!(page(|| loader!(ai, state: "paused")).contains(">Paused<"));
    assert!(page(|| loader!(build, log: ["one"])).contains("data-ld-live"));
    assert!(!page(|| loader!(build, state: "done", log: ["one"])).contains("data-ld-live=\"\""));
}

#[test]
fn a_covered_page_is_out_of_reach() {
    let open = page(|| loader!(fixed, open: state(true), label: "Saving"));
    assert!(open.contains("ot-ld-lock") && open.contains("interactivity:inert") && !open.contains("ot-ld-seal"), "{open}");
    assert!(!page(|| loader!(fixed, open: state(false), label: "Saving")).contains("interactivity"));
    let splash = page(|| loader!(splash, open: state(true), name: "Fernly"));
    assert!(splash.contains("ot-ld-seal") && splash.contains("visibility:hidden"), "{splash}");
    let timed = page(|| loader!(splash, ends: 2, name: "Fernly"));
    assert!(timed.contains("ot-ld-held") && timed.contains("animation:ot-ld-seal 2s step-end") && !timed.contains("ot-ld-lock"), "{timed}");
    assert!(!page(|| loader!(overlay, bar)).contains("interactivity"));
    for html in [open, splash, timed, page(|| loader!()), page(|| loader!(route))] {
        assert!(html.contains("print:hidden"), "{html}");
    }
}

#[test]
fn a_loader_fits_a_narrow_card_and_stands_out_on_clear() {
    assert!(page(|| loader!(file, bytes: 4, total: 8)).contains("w-full min-w-0"));
    assert!(page(|| loader!(overlay, clear)).contains("bg-white/90"));
    assert!(!page(|| loader!(overlay)).contains("bg-white/90"));
}

#[test]
fn colors_reach_every_part() {
    let html = page(|| loader!(color: "#7c3aed", label: "Mine", blur));
    assert!(html.contains("ot-sp-dye") && html.contains("#7c3aed"), "{html}");
}
