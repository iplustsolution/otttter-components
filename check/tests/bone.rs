#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::bone::draw::natural;
use otttter_components::kit::bone::shape::{self, What};
use otttter_components::kit::bone::words::{say, Word, TONGUES};
use otttter_components::kit::bone::{kinds, BoneFail, BoneSpan, BoneTime, LOOKS, MOVES, SKINS};
use otttter_components::{avatar, btn, card, chip, field, skeleton, stat, user};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains("NaN") && !css.contains("inf%"), "{css}");
        for token in ["CALM", "BEAM", "SPRING", "TRAVEL", "NOTHING", "LIGHT", " INK", "REST", " ALL"] {
            assert!(!css.contains(token), "{token} left in {css}");
        }
    }
    assert!(!page.contains(" style=\""), "{page}");
    page
}

fn body(page: &str) -> String {
    let mut out = String::new();
    let mut rest = page;
    while let Some((before, after)) = rest.split_once("<style>") {
        out.push_str(before);
        rest = after.split_once("</style>").map_or("", |(_, tail)| tail);
    }
    out + rest
}

fn bones(page: &str) -> usize {
    body(page).split([' ', '"']).filter(|word| *word == "ot-sk-b").count()
}

fn light(hex: &str) -> f64 {
    let part = |at: usize| {
        let value = u8::from_str_radix(&hex[at..at + 2], 16).unwrap() as f64 / 255.0;
        if value <= 0.03928 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
}

fn contrast(one: &str, two: &str) -> f64 {
    let (one, two) = (light(one), light(two));
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

#[test]
fn old_calls_keep_working() {
    let plain = page(|| skeleton!());
    assert_eq!(bones(&plain), 1, "{plain}");
    assert_eq!(bones(&page(|| skeleton!(text))), 3);
    assert_eq!(bones(&page(|| skeleton!(lines: 5, sm))), 5);
    assert_eq!(bones(&page(|| skeleton!(circle, lg))), 1);
    assert_eq!(bones(&page(|| skeleton!(image, class: "h-40"))), 1);
    assert_eq!(bones(&page(|| skeleton!(row))), 3);
    assert!(bones(&page(|| skeleton!(card, shimmer))) >= 5);
    let own = page(|| skeleton!(card, bone_class: "bg-sky-200", class: "max-w-sm"));
    assert!(body(&own).matches("bg-sky-200").count() >= 5 && own.contains("max-w-sm"), "{own}");
    assert!(page(|| skeleton!(text, square)).contains("--sk-r:0px"));
}

#[test]
fn server_and_browser_draw_the_same() {
    for name in ["article", "table", "chat", "kanban", "code"] {
        let one = page(move || skeleton!(kind: name));
        assert_eq!(one, page(move || skeleton!(kind: name)), "{name}");
    }
}

#[test]
fn line_lengths_look_like_language() {
    let all: Vec<u32> = (0..6).map(|at| natural(7, at, 6, false)).collect();
    assert_eq!(all, (0..6).map(|at| natural(7, at, 6, false)).collect::<Vec<u32>>());
    assert!(all[..5].iter().all(|wide| (70..=100).contains(wide)), "{all:?}");
    assert!(all[5] < all[..5].iter().copied().min().unwrap(), "{all:?}");
    assert_ne!(all[..5], (0..5).map(|at| natural(8, at, 6, false)).collect::<Vec<u32>>()[..]);
}

#[test]
fn every_kind_draws() {
    assert_eq!(kinds::KINDS.len(), 71);
    for kind in &kinds::KINDS {
        let name = kind.name;
        let page = page(move || skeleton!(kind: name));
        assert!(bones(&page) >= 1, "{name}: {page}");
        assert!(page.len() < 40_000, "{name} is {} bytes", page.len());
        assert!(shape::count(&shape::read(kind.shape)) > 0, "{name}");
    }
    assert!(kinds::find("no such thing").is_none());
    assert!(bones(&page(|| skeleton!(kind: "no such thing"))) >= 1);
}

#[test]
fn every_motion_material_and_look_draws() {
    for name in MOVES.iter().chain(&SKINS) {
        let page = page(move || skeleton!(card, motion: *name));
        assert!(bones(&page) >= 5, "{name}");
    }
    assert!(page(|| skeleton!(card, aurora)).contains("data-sk-skin=\"aurora\""));
    assert!(page(|| skeleton!(card, hatch)).contains("data-sk-look=\"hatch\""));
    assert!(page(|| skeleton!(card, wave)).contains("data-sk-move=\"wave\""));
    assert_eq!(LOOKS, ["dots", "hatch", "blueprint"]);
    assert!(page(|| skeleton!(card, violet)).contains("--sk-"));
    assert!(page(|| skeleton!(card, color: "#0ea5e9", every: "3s", angle: 90)).contains("--sk-t:3000ms"));
}

#[test]
fn shapes_are_read_safely() {
    let rows = shape::read("avatar+2 btn:end | image/16:9 | line*3 | [badge*3]");
    assert_eq!(rows.len(), 4);
    assert!(matches!(rows[0][0].what, What::Bone("avatar")) && rows[0][0].plus == 2);
    assert!(rows[0][1].is("end"));
    assert_eq!(rows[2][0].times, 3);
    assert_eq!(shape::read("line:40")[0][0].share, Some(40));
    for odd in ["", " ", "|||", "[", "]", "{{{{", "]]]]", "line*999999999999", "line:-4", "line:4000", "*3", "/3", "nothing at all", "[line", "é ü 漢字", "line*60 | line*60 | [line*60 line*60]*60", "[[[[[[[[[[[[[[line]]]]]]]]]]]]]]", "image/0:0", "image/99999:1", "+++", ":::"] {
        let page = page(move || skeleton!(shape: odd));
        assert!(page.contains("ot-sk"), "{odd}");
        assert!(bones(&page) <= 1300, "{odd} draws {}", bones(&page));
        assert!(!body(&page).contains("nothing at all"), "{odd}");
    }
    let evil = page(|| skeleton!(shape: "</style><script>alert(1)</script>", bone_class: "a", seed: "</style>", light: "red;}</style>", blur: "</style>", width: "1px;}</style>"));
    assert!(!evil.contains("<script"), "{evil}");
    assert_eq!(evil.matches("</style>").count(), 1, "{evil}");
}

#[test]
fn counts_are_kept_in_hand() {
    assert_eq!(bones(&page(|| skeleton!(lines: 100_000))), 50);
    assert!(bones(&page(|| skeleton!(product, times: 100_000, cols: 3))) <= 1300);
    assert!(bones(&page(|| skeleton!(lines: 0))) >= 1);
    let grid = page(|| skeleton!(product, times: 3, cols: 3));
    assert!(grid.contains("data-sk-k=\"3\"") && grid.matches("ot-sk-card").count() >= 3, "{grid}");
    assert!(page(|| skeleton!(list, rows: 6, fade)).contains("ot-sk-fade"));
}

#[test]
fn content_becomes_its_own_skeleton() {
    let draw = |on: bool| {
        page(move || {
            skeleton!(open: on,
                h2!["A title"], p!["Some ", b!["bold"], " words"], img![src: "/a.png", alt: "A", width: 40, height: 40],
                user!("Ada Lovelace", text: "Engineer"), btn!("Follow"), field!("Email"), chip!("Rust"), stat!("Users", "12"),
                p![data-bone: "keep", "Stays"], p![data-bone: "hide", "Goes"])
        })
    };
    let (on, off) = (body(&draw(true)), body(&draw(false)));
    assert!(on.contains("data-on") && on.contains("inert") && on.contains("aria-busy=\"true\""), "{on}");
    assert!(on.contains("ot-sk-t") && on.contains("data-sk=\"a\"") && on.contains("data-sk=\"k\"") && on.contains("data-sk=\"h\""), "{on}");
    assert!(!off.contains("data-on") && !off.contains(" inert") && !off.contains("aria-busy") && !off.contains("role=\"status\""), "{off}");
    let bare = |page: &str| {
        let page = page.replace(" data-on=\"\"", "").replace(" data-on", "").replace(" aria-busy=\"true\"", "").replace(" inert=\"\"", "").replace(" inert", "");
        page.replace("<span class=\"sr-only\" role=\"status\">Loading</span>", "")
    };
    assert_eq!(bare(&on), bare(&off));
}

#[test]
fn empty_words_get_a_believable_bar() {
    let page = page(|| skeleton!(open: true, p![class: "text-2xl", String::new()], p![String::new()]));
    assert!(body(&page).matches("data-sk-e=").count() == 2, "{page}");
}

#[test]
fn a_component_lends_its_shape() {
    let lent = page(|| skeleton!(as: card!(title: "Weekend hikes", text: "For teams")));
    assert!(lent.contains("ot-sk-t") && lent.contains("data-on") && lent.contains("Weekend hikes"), "{lent}");
    let two = body(&page(|| skeleton!(open: false, as: avatar!("Ada Lovelace"), p!["real"])));
    assert!(two.contains("real") && !two.contains("Ada Lovelace"), "{two}");
}

#[test]
fn answers_and_failures_are_told() {
    let silent = page(|| skeleton!(card));
    assert!(silent.contains("aria-hidden=\"true\"") && !silent.contains("role=\"status\""), "twelve loose cards must not say Loading twelve times: {silent}");
    let busy = page(|| skeleton!(open: true, p!["a"]));
    assert_eq!(busy.matches("role=\"status\"").count(), 1, "{busy}");
    assert!(busy.contains(">Loading<") && busy.contains("aria-busy=\"true\""), "{busy}");
    assert!(!page(|| skeleton!(open: true, quiet, p!["a"])).contains("role=\"status\""));
    assert!(page(|| skeleton!(card, label: "Fetching mail")).contains(">Fetching mail<"));
    let failed = page(|| skeleton!(card, failed: true, onretry: || {}));
    assert!(failed.contains("role=\"alert\"") && failed.contains("Try again") && failed.contains("This could not be loaded."), "{failed}");
    assert!(!failed.contains("role=\"status\""), "{failed}");
    assert!(page(|| skeleton!(card, failed: Some("No network"))).contains("No network"));
    assert!(!page(|| skeleton!(card, failed: None::<String>)).contains("role=\"alert\""));
    assert!(!page(|| skeleton!(card, failed: true)).contains("Try again"));
    assert!(page(|| skeleton!(list, slow: 2, slow_text: "Nearly")).contains("Nearly"));
    assert!(page(|| skeleton!(open: true, lang: "de", p!["a"])).contains("Wird geladen"));
}

#[test]
fn closed_without_content_draws_nothing() {
    let shut = body(&page(|| skeleton!(card, open: false)));
    assert!(shut.contains("hidden") || bones(&shut) == 0, "{shut}");
    assert!(!shut.contains("role=\"status\""), "{shut}");
}

#[test]
fn fifteen_languages() {
    assert_eq!(TONGUES.len(), 15);
    for (lang, words) in TONGUES {
        assert!(words.iter().all(|word| !word.trim().is_empty()), "{lang}");
        assert_eq!(say(Some(lang), Word::Busy), say(Some(&format!("{lang}-XX")), Word::Busy));
    }
    assert_eq!(say(Some("xx"), Word::Busy), say(None, Word::Busy));
}

#[test]
fn values_from_people() {
    assert_eq!(BoneTime::from("1.8s").millis(), 1800.0);
    assert_eq!(BoneTime::from("300ms").millis(), 300.0);
    assert_eq!(BoneTime::from(250).millis(), 250.0);
    assert_eq!(BoneTime::from("soon").millis(), 0.0);
    assert_eq!(BoneTime::from(f64::NAN).millis(), 0.0);
    assert_eq!(BoneSpan::from(40).0, "40px");
    assert_eq!(BoneSpan::from("12ch").0, "12ch");
    assert_eq!(BoneSpan::from("12ch;}").0, "");
    assert!(!BoneFail::from("").on && BoneFail::from("x").on && !BoneFail::from(None::<bool>).on);
}

#[test]
fn motion_is_cheap_and_kind() {
    let all = page(|| skeleton!(card));
    assert!(all.contains("@keyframes ot-sk-go") && all.contains("background-position-x"), "{all}");
    assert!(!all.contains("@property"), "an inherited light restyles every bone in every frame");
    assert!(all.contains("prefers-reduced-motion:reduce") && all.contains("ot-sk-rest"), "{all}");
    assert!(all.contains("forced-colors:active") && all.contains("@media print"), "{all}");
    let (soft, wiped) = (page(|| skeleton!(open: false, reveal: "blur", p!["a"])), page(|| skeleton!(open: false, reveal: "wipe", p!["a"])));
    assert!(soft.contains("@keyframes ot-sk-mist") && !soft.contains("@keyframes ot-sk-word"), "{soft}");
    assert!(wiped.contains("@keyframes ot-sk-wipe") && !wiped.contains("@keyframes ot-sk-word"), "{wiped}");
    assert!(body(&page(|| skeleton!(open: true, delay: 200, p!["a"]))).contains("data-sk-late"));
}

#[test]
fn messages_can_be_read() {
    let css = page(|| skeleton!(card, failed: true, onretry: || {})) + &page(|| skeleton!(card, slow: 1));
    for (ink, ground, least) in [
        ("#292524", "#ffffff", 4.5),
        ("#f5f5f4", "#292524", 4.5),
        ("#57534e", "#ffffff", 4.5),
        ("#d6d3d1", "#292524", 4.5),
        ("#fafaf9", "#1c1917", 4.5),
        ("#ffffff", "#44403c", 4.5),
        ("#1c1917", "#d6d3d1", 4.5),
        ("#dc2626", "#ffffff", 3.0),
        ("#f87171", "#292524", 3.0),
    ] {
        assert!(contrast(ink, ground) >= least, "{ink} on {ground} is {:.2}", contrast(ink, ground));
        assert!(css.contains(ink) || ink == "#ffffff", "{ink} is not in the sheet");
    }
}

#[test]
fn inside_a_sentence_and_in_a_loop() {
    let line = page(|| p!["You have ", skeleton!(inline, width: "3ch"), " letters"]);
    assert!(line.contains("<span") && line.contains("--sk-wide:3ch") && !body(&line).contains("<div"), "{line}");
    let many = page(|| div![(0..200).map(|at| div![key: at, skeleton!(row)]).collect::<Vec<Node>>()]);
    assert_eq!(bones(&many), 600);
    let each = many.len() / 200;
    assert!(each < 6_500, "{each} bytes each");
}
