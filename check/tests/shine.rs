#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::shine::cut::{letters, pieces, words};
use otttter_components::kit::shine::paint::{Paint, Paper, LARGE, NEAR, PRESETS};
use otttter_components::kit::shine::{address, drawing};
use otttter_components::kit::Gradient;
use otttter_components::{gradient, heading, icons, Color, Look, Size, Strs};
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

fn under(paper: Paper) -> Vec<Rgba> {
    match paper {
        Paper::Light => vec![Rgba::new(1.0, 1.0, 1.0), Rgba::from_hex("#fafaf9").unwrap()],
        Paper::Dark => vec![Rgba::from_hex("#1c1917").unwrap(), Rgba::from_hex("#0c0a09").unwrap(), Rgba::new(0.0, 0.0, 0.0)],
    }
}

fn worst(colors: &[Rgba], paper: Paper) -> f64 {
    let mut low = f64::MAX;
    for pair in colors.windows(2) {
        for step in 0..=8 {
            let here = pair[0].mix(pair[1], f64::from(step) / 8.0);
            low = under(paper).into_iter().map(|paper| here.contrast(paper)).fold(low, f64::min);
        }
    }
    low
}

#[test]
fn every_preset_is_readable_at_every_stop_in_both_themes() {
    for preset in &PRESETS {
        for (want, least) in [(NEAR, 4.5), (LARGE, 3.0)] {
            let paint = Paint { stops: preset.stops.to_vec(), metal: preset.metal, raw: false, want };
            for paper in [Paper::Light, Paper::Dark] {
                let found = worst(&paint.smooth(paper), paper);
                assert!(found >= least, "{} on {paper:?}: {found:.2} is under {least}", preset.name);
                let found = worst(&paint.fitted(paper, 14), paper);
                assert!(found >= least, "{} letters on {paper:?}: {found:.2}", preset.name);
            }
        }
    }
}

#[test]
fn every_color_word_is_readable_too() {
    for color in Color::ALL {
        for size in [Size::Md, Size::Xl] {
            let made: Gradient<()> = Gradient { look: Look { color: Some(color), size, ..Look::default() }, ..Gradient::default() };
            let least = if size == Size::Xl { 3.0 } else { 4.5 };
            for paper in [Paper::Light, Paper::Dark] {
                let found = worst(&made.paint().smooth(paper), paper);
                assert!(found >= least, "{color:?} {size:?} on {paper:?}: {found:.2}");
            }
        }
    }
}

const TAILWIND: [(&str, f64, f64, f64); 63] = [
    ("red-600", 0.577, 0.245, 27.325), ("red-500", 0.637, 0.237, 25.331), ("red-400", 0.704, 0.191, 22.216), ("rose-600", 0.586, 0.253, 17.585),
    ("rose-500", 0.645, 0.246, 16.439), ("rose-400", 0.712, 0.194, 13.428), ("orange-700", 0.553, 0.195, 38.402), ("orange-600", 0.646, 0.222, 41.116),
    ("orange-400", 0.75, 0.183, 55.934), ("amber-700", 0.555, 0.163, 48.998), ("amber-600", 0.666, 0.179, 58.318), ("amber-400", 0.828, 0.189, 84.429),
    ("amber-300", 0.879, 0.169, 91.605), ("yellow-700", 0.554, 0.135, 66.442), ("yellow-400", 0.852, 0.199, 91.936), ("yellow-300", 0.905, 0.182, 98.111),
    ("lime-700", 0.532, 0.157, 131.589), ("lime-600", 0.648, 0.2, 131.684), ("lime-400", 0.841, 0.238, 128.85), ("green-700", 0.527, 0.154, 150.069),
    ("green-600", 0.627, 0.194, 149.214), ("green-400", 0.792, 0.209, 151.711), ("emerald-700", 0.508, 0.118, 165.612), ("emerald-600", 0.596, 0.145, 163.225),
    ("emerald-400", 0.765, 0.177, 163.223), ("emerald-300", 0.845, 0.143, 164.978), ("teal-700", 0.511, 0.096, 186.391), ("teal-600", 0.6, 0.118, 184.704),
    ("teal-400", 0.777, 0.152, 181.912), ("cyan-700", 0.52, 0.105, 223.128), ("cyan-600", 0.609, 0.126, 221.723), ("cyan-400", 0.789, 0.154, 211.53),
    ("sky-700", 0.5, 0.134, 242.749), ("sky-600", 0.588, 0.158, 241.966), ("sky-400", 0.746, 0.16, 232.661), ("blue-600", 0.546, 0.245, 262.881),
    ("blue-500", 0.623, 0.214, 259.815), ("blue-400", 0.707, 0.165, 254.624), ("indigo-600", 0.511, 0.262, 276.966), ("indigo-500", 0.585, 0.233, 277.117),
    ("indigo-400", 0.673, 0.182, 276.935), ("violet-600", 0.541, 0.281, 293.009), ("violet-500", 0.606, 0.25, 292.717), ("violet-400", 0.702, 0.183, 293.541),
    ("purple-600", 0.558, 0.288, 302.321), ("purple-500", 0.627, 0.265, 303.9), ("purple-400", 0.714, 0.203, 305.504), ("fuchsia-600", 0.591, 0.293, 322.896),
    ("fuchsia-500", 0.667, 0.295, 322.15), ("fuchsia-400", 0.74, 0.238, 322.16), ("pink-600", 0.592, 0.249, 0.584), ("pink-500", 0.656, 0.241, 354.308),
    ("pink-400", 0.718, 0.202, 349.761), ("slate-500", 0.554, 0.046, 257.417), ("slate-400", 0.704, 0.04, 256.788), ("gray-500", 0.551, 0.027, 264.364),
    ("gray-400", 0.707, 0.022, 261.325), ("zinc-500", 0.552, 0.016, 285.938), ("zinc-400", 0.705, 0.015, 286.067), ("neutral-500", 0.556, 0.0, 0.0),
    ("neutral-400", 0.708, 0.0, 0.0), ("stone-500", 0.553, 0.013, 58.071), ("stone-400", 0.709, 0.01, 56.259),
];

fn faults(look: Look, least: f64) -> Vec<String> {
    let made: Gradient<()> = Gradient { look, ..Gradient::default() };
    let class = made.class();
    let mut found = Vec::new();
    for word in class.split(' ') {
        let (paper, word) = word.strip_prefix("dark:").map_or((Paper::Light, word), |word| (Paper::Dark, word));
        let Some(name) = ["from-", "via-", "to-"].iter().find_map(|start| word.strip_prefix(start)) else { continue };
        let Some((_, l, c, h)) = TAILWIND.iter().find(|(known, ..)| *known == name) else {
            if !["950", "900", "200", "white"].iter().any(|end| name.ends_with(end)) {
                found.push(format!("{name} is not in the table"));
            }
            continue;
        };
        let got = Rgba::from_oklch(*l, *c, *h).contrast(paper.color());
        if got < least {
            found.push(format!("{name} {got:.2} under {least}"));
        }
    }
    found
}

#[test]
fn plain_gradients_written_in_classes_are_readable() {
    let mut all = Vec::new();
    for (size, least) in [(Size::Md, 4.5), (Size::Xl, 3.0)] {
        for color in Color::ALL {
            all.extend(faults(Look { color: Some(color), size, ..Look::default() }, least));
        }
        for name in ["", "sunset", "ocean", "forest", "candy", "fire", "aurora"] {
            all.extend(faults(Look { words: vec![name], size, ..Look::default() }, least));
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn a_plain_use_stays_as_light_as_before() {
    let plain = page(|| gradient!("Ship faster"));
    assert!(!plain.contains("<style>"), "{plain}");
    assert!(plain.len() < 260, "{} {plain}", plain.len());
    assert!(plain.contains(">Ship faster</span>"));
    let own = page(|| gradient!("Your own colors", class: "from-lime-400 to-sky-500 text-4xl font-black", id: "mine"));
    assert!(own.contains("from-lime-400 to-sky-500") && !own.contains("from-orange") && own.contains("id=\"mine\""), "{own}");
    let moving = page(|| gradient!("Always moving", aurora, animate, xl));
    assert!(moving.starts_with("<style>@keyframes ot-pan") && moving.contains("motion-reduce:animate-none"), "{moving}");
    let picked = page(|| gradient!({ String::from("Hi") }, color: "violet", size: "lg", look: "solid", radius: "lg"));
    assert!(picked.contains("from-violet-500 to-fuchsia-500") && !picked.contains("<style>"), "{picked}");
}

#[test]
fn new_words_send_one_small_sheet() {
    let gold = page(|| gradient!("Gold", gold));
    assert!(gold.matches("<style>").count() == 1 && gold.contains("--gr-a:linear-gradient(100deg,#"), "{gold}");
    assert!(gold.len() < 1400, "{}", gold.len());
    let moving = page(|| gradient!("All", rainbow, flow, slow));
    assert!(moving.contains("--gr-s:14s") && moving.contains("prefers-reduced-motion"), "{moving}");
    assert_eq!(page(|| gradient!("All", rainbow, flow)), page(|| gradient!("All", rainbow, flow)));
}

macro_rules! each {
    ($($word:ident)*) => { $( page(|| gradient!("Say Grüße, gypsy", $word)); page(|| gradient!("Say", violet, lg, $word, onclick: || {})); )* };
}

#[test]
fn every_word_draws_well() {
    each!(sunset ocean forest candy fire aurora sunrise dawn dusk midnight galaxy neon cyber electric acid ice mint lagoon tropic citrus peach flamingo);
    each!(blush lavender berry grape horizon lava autumn moss graphite rainbow holo gold silver platinum chrome steel bronze copper rosegold foil);
    each!(animate bold vivid raw radial conic mesh steps split down diagonal back whole flow spin shimmer thinking loading hover reveal scroll);
    each!(pointer letters words wave underline framed grain pulse slow fast outline glow raised shadow soft ghost glass dashed gradient);
    page(|| div![gradient!("One", outline, letters, wave), gradient!("Two", mesh, animate, glow, framed, icon: icons::zap()), gradient!("Three", image: "/art/a.avif", animate)]);
    page(|| heading!(gradient!("Build with joy", sunset), level: 1));
    page(|| p!["A ", gradient!(strong!["bold"], " word", glow), "."]);
}

#[test]
fn own_colors_are_read_and_made_readable() {
    let made = |colors: [&str; 2], raw: bool| -> Vec<Rgba> {
        let gradient: Gradient<()> = Gradient { colors: Some(Strs::from(colors)), look: Look { words: if raw { vec!["raw"] } else { Vec::new() }, ..Look::default() }, ..Gradient::default() };
        gradient.paint().smooth(Paper::Light)
    };
    assert!(worst(&made(["#ffee00", "oklch(0.9 0.1 200)"], false), Paper::Light) >= 4.5);
    assert_eq!(made(["#ffee00", "#00ffcc"], true)[0].hex(), "#ffee00");
    let odd = page(|| gradient!("Odd", colors: ["nope", "red;}</style><script>"], from: "x"));
    assert!(!odd.contains("script") && odd.contains("--gr-a:linear-gradient"), "{odd}");
    let both = page(|| gradient!("Both", from: "#7c3aed", via: "tomato", to: "rgb(0 120 255)", dark: ["#fff", "#aaf"], angle: 37));
    assert!(both.contains("linear-gradient(37deg,"), "{both}");
    let one = page(|| gradient!("One", colors: ["#7c3aed"], angle: f64::NAN));
    assert!(one.contains("linear-gradient(90deg,"), "{one}");
    page(|| gradient!("None", colors: Strs::default(), preset: "nothing", seconds: -3));
}

#[test]
fn pictures_are_safe() {
    assert_eq!(address("/a b.avif").as_deref(), Some("/a%20b.avif"));
    assert_eq!(address("javascript:alert(1)"), None);
    assert_eq!(address("data:text/html,x"), None);
    assert!(address("data:image/png;base64,AAAA").is_some());
    let bad = page(|| gradient!("P", image: "/x.png\")}</style><img src=x>"));
    assert_eq!(bad.matches("</style>").count(), 1, "{bad}");
    assert!(drawing("<svg viewBox=\"0 0 1 1\"><path fill=\"#f00\"/></svg>").starts_with("url(\"data:image/svg+xml,%3Csvg xmlns="));
}

#[test]
fn split_text_is_read_once_and_words_stay_whole() {
    let made = page(|| gradient!("Go big, go home", letters));
    assert!(made.contains("ot-gr-said\">Go big, go home</span>"), "{made}");
    assert_eq!(made.matches("aria-hidden").count(), 1);
    assert_eq!(letters("e\u{301}👩‍👩‍👧🇮🇳🇫🇷👍🏽a"), ["e\u{301}", "👩‍👩‍👧", "🇮🇳", "🇫🇷", "👍🏽", "a"]);
    assert_eq!(words("Go big,\ngo  home "), ["Go ", "big,\n", "go  ", "home "]);
    assert_eq!(words("a\n\nb"), ["a\n", "\n", "b"]);
    assert_eq!(words("你好，世界"), ["你", "好，", "世", "界"]);
    assert_eq!(pieces("नमस्ते "), ["नमस्ते", " "]);
    assert_eq!(pieces("مرحبا"), ["مرحبا"]);
    assert_eq!(pieces("hey"), ["h", "e", "y"]);
    for text in ["", " ", "\u{301}", "👩‍", "🇮", "\r\n\r\n", "a\u{200d}"] {
        assert_eq!(letters(text).concat(), text);
        assert_eq!(words(text).concat(), text);
    }
}
