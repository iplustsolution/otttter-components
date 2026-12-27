#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::photo::hash::{packed, preview};
use otttter_components::kit::photo::{aim, behind, Behind, Snap};
use otttter_components::kit::tick::photo_css::{mask, sheet, FILTERS, MASKS};
use otttter_components::photo;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        for token in ["STILL", "CALM", "PAPER", "ME ", "ME:", "ON ", "NaN"] {
            assert!(!css.contains(token), "{token} left over");
        }
    }
    assert!(!page.contains(" style=\""));
    page
}

fn has(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(html.contains(part), "{part} is not in {html}");
    }
}

#[test]
fn a_plain_one_has_no_style_and_no_state() {
    let html = page(|| photo!("/a.jpg", alt: "A lake", video, zoom, caption: "The lake"));
    assert!(!html.contains("<style>") && !html.contains("ot-ph"));
    has(&html, &["<figure", "aspect-video", "loading=\"lazy\"", "decoding=\"async\"", "<figcaption", "The lake", "alt=\"A lake\"", "after:content-[attr(alt)]"]);
    assert!(html.len() < 1500, "{}", html.len());
    has(&page(|| photo!("/a.jpg", alt: "A lake", width: 1200, height: 800, p!["More"])), &["width=\"1200\"", "height=\"800\"", "More", "h-auto"]);
}

#[test]
fn it_loads_soon_or_late() {
    has(&page(|| photo!("/a.jpg", alt: "A", eager)), &["loading=\"eager\""]);
    has(&page(|| photo!("/a.jpg", alt: "A", priority)), &["loading=\"eager\"", "fetchpriority=\"high\""]);
    has(&page(|| photo!("/a.jpg", alt: "A", double: "/a2.jpg")), &["/a.jpg 1x, /a2.jpg 2x"]);
    let html = page(|| photo!("/a.jpg", alt: "A", avif: "/a.avif", webp: "/a.webp", phone: "/small.jpg"));
    let at = |text: &str| html.find(text).unwrap();
    assert!(at("(max-width: 640px)") < at("image/avif") && at("image/avif") < at("image/webp") && at("image/webp") < at("<img"));
}

#[test]
fn a_dark_picture_takes_turns() {
    has(&page(|| photo!("/a.jpg", alt: "A", dark: "/night.jpg")), &["dark:hidden", "hidden dark:block", "/night.jpg"]);
}

#[test]
fn blur_reads_hashes_colors_and_addresses() {
    assert!(matches!(behind("#a3e635"), Some(Behind::Paint(paint)) if paint == "#a3e635"));
    assert!(matches!(behind("amber"), Some(Behind::Paint(paint)) if paint.starts_with('#')));
    assert!(matches!(behind("rgb(1 2 3 / 50%)"), Some(Behind::Paint(_))));
    assert!(matches!(behind("/tiny.webp"), Some(Behind::Picture(address)) if address == "/tiny.webp"));
    for hash in ["LIEy9y~pxtxtc7OmRiIo-.?GWVM|", "LDHARc=w9u9a%e}?I;M|-TENOXof", "1QcSHQRnh493V4dIh4eXh1h4kJUI"] {
        assert!(matches!(behind(hash), Some(Behind::Picture(address)) if address.starts_with("data:image/bmp;base64,Qk")), "{hash}");
    }
    for bad in ["", "red;}body{display:none", "rgb(1);}", "url(x)", "L", "LIEy9y~pxt", "é", "expression(1)"] {
        assert!(behind(bad).is_none(), "{bad}");
    }
    assert!(!page(|| photo!("/a.jpg", alt: "A", blur: "red;}body{display:none")).contains("body{"));
}

#[test]
fn a_flat_hash_gives_its_color() {
    let picture = preview("00K-qd").unwrap();
    assert_eq!(picture, preview("00K-qd").unwrap());
    assert!(picture.len() < 1200);
    assert_eq!(packed(b"Man"), "TWFu");
    assert_eq!(packed(b"Ma"), "TWE=");
    assert_eq!(packed(b"M"), "TQ==");
}

#[test]
fn the_focus_point_is_checked() {
    assert_eq!(aim("30% 20%").as_deref(), Some("30% 20%"));
    assert_eq!(aim("30 120").as_deref(), Some("30% 100%"));
    assert_eq!(aim("top left").as_deref(), Some("top left"));
    assert_eq!(aim("30%;}"), None);
    has(&page(|| photo!("/a.jpg", alt: "A", tile, focus: "30% 20%")), &["object-position:30% 20%"]);
    has(&page(|| photo!("/a.jpg", alt: "A", ratio: "5/7")), &["aspect-ratio:5/7"]);
    assert!(!page(|| photo!("/a.jpg", alt: "A", ratio: "5/7;}")).contains("aspect-ratio"));
}

#[test]
fn every_mask_frame_and_filter_is_drawn() {
    for (name, _) in MASKS {
        assert!(mask(name).is_some_and(|css| css.contains("border-radius") || css.contains("clip-path")), "{name}");
    }
    assert!(mask("nothing").is_none());
    assert_eq!(FILTERS.len(), 8);
    has(&page(|| photo!("/a.jpg", alt: "A", heart)), &["-webkit-mask:url", "aspect-square"]);
    has(&page(|| photo!("/a.jpg", alt: "A", polaroid, caption: "Hello")), &["data-f=\"polaroid\"", "Hello"]);
    has(&page(|| photo!("/a.jpg", alt: "A", frame: "phone")), &["data-f=\"phone\""]);
    has(&page(|| photo!("/a.jpg", alt: "A", browser, site: "a.example.com")), &["a.example.com"]);
    has(&page(|| photo!("/a.jpg", alt: "A", duotone, violet, hover: "color")), &["ot-ph-duo", "--ph-hue:#", "data-ph=\"undo\""]);
}

#[test]
fn an_effect_stays_on_its_own_picture() {
    for name in ["tilt", "lift", "grow", "blur", "drift", "parallax", "wipe", "curtain", "iris", "blinds", "pixels", "vintage", "night", "peek", "slide"] {
        let css = sheet(&[name], &[]);
        let rules = css.split("@layer components{").nth(1).unwrap();
        for class in [".ot-ph-out", ".ot-ph-main", ".ot-ph-show", ".ot-ph-tint", ".ot-ph-scrim"] {
            for (at, _) in rules.match_indices(class) {
                let from = rules[..at].rfind(['{', '}']).map_or(0, |at| at + 1);
                assert!(rules[from..at].contains(&format!("[data-ph~={name}]")), "{name}: {}", &rules[from..at + class.len()]);
            }
        }
    }
}

#[test]
fn words_go_where_you_say() {
    let html = page(|| photo!("/a.jpg", alt: "A", over, title: "Lake", caption: "At dawn", by: "Ada Moss", date: "May", spot: "Bled", price: "$9", tags: ["Water"], fig: 2));
    has(&html, &["data-over", "ot-ph-scrim", "Ada Moss", ">AM<", "Fig. 2", "$9", "Water", "Bled"]);
    has(&page(|| photo!("/a.jpg", alt: "A", tooltip, caption: "Hint")), &["data-tip"]);
    has(&page(|| photo!("/a.jpg", alt: "A", side, caption: "Beside")), &["data-ph=\"side\"", "<figcaption"]);
}

#[test]
fn links_buttons_and_pins_have_names() {
    let html = page(|| photo!("/a.jpg", alt: "A lake", href: "/lake", like, save, badge: "New", play, credit: "© Ada", describe));
    has(&html, &["href=\"/lake\"", "aria-label=\"A lake\"", "aria-label=\"Like\"", "download", "aria-label=\"Save the picture\"", ">New<", "© Ada", "<summary"]);
    let html = page(|| photo!("/a.jpg", alt: "A", pins: vec![vec!["40", "70", "Boat", "Red"], vec!["x", "1", "Bad"], vec!["250", "10", "Hut"]]));
    has(&html, &["left:40%;top:70%", "data-high", "Boat", "left:100%;top:10%", "data-end"]);
    assert!(!html.contains("Bad"));
    let html = page(|| {
        let liked = state(true);
        photo!("/a.jpg", alt: "A", like, bind: liked)
    });
    has(&html, &[" checked"]);
}

#[test]
fn copies_of_the_picture_are_hidden_from_readers() {
    let html = page(|| photo!("/a.jpg", alt: "A lake", aurora, reflect, swap: "/b.jpg", film: "/a.mp4"));
    assert_eq!(html.matches("alt=\"A lake\"").count(), 1);
    has(&html, &["ot-ph-aura", "ot-ph-pool", "ot-ph-swap", "muted", "playsinline"]);
}

#[test]
fn it_waits_fails_and_tries_again() {
    let mut snap = Snap::default();
    assert!(!snap.heard());
    snap.fail();
    assert!(snap.heard() && snap.lost == 1);
    snap.load();
    assert!(snap.seen && snap.lost == 1);
    snap.fail();
    snap.fail();
    assert_eq!((snap.lost, snap.seen), (2, false));
    snap.cut("30");
    snap.cut("what");
    snap.cut("NaN");
    snap.again();
    assert_eq!((snap.lost, snap.tries, snap.cut), (0, 1, 30.0));
    snap.cut("900");
    assert_eq!(snap.cut, 100.0);
}

#[test]
fn the_living_ones_draw_their_parts() {
    has(&page(|| photo!("/a.jpg", alt: "A", skeleton)), &["data-wait=\"skeleton\"", "ot-ph-shine"]);
    has(&page(|| photo!("/a.jpg", alt: "A", fade)), &["data-wait=\"fade\""]);
    has(&page(|| photo!("/a.jpg", alt: "A", before: "/b.jpg", sides: ["Old", "New"])), &["type=\"range\"", "aria-label=\"Old or New\"", "--ph-cut:50.0%"]);
    has(&page(|| photo!("/a.jpg", alt: "A", lens)), &["ot-ph-catch"]);
    let html = page(|| photo!("/a.jpg", alt: "A", fallback: "/b.jpg", retry));
    assert!(!html.contains("/b.jpg") && !html.contains("ot-ph-lost\""));
}

#[test]
fn a_picture_without_anything_is_fine() {
    page(|| photo!(src: "", alt: ""));
    page(|| photo!("/a.jpg", alt: "", tilt, pins: Vec::<Vec<String>>::new(), tags: Vec::<String>::new()));
}
