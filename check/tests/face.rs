#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::collections::HashSet;

use otttter::prelude::*;
use otttter_components::kit::drop::Weight;
use otttter_components::kit::face::art::{art, ARTS};
use otttter_components::kit::face::shape::{Corner, SHAPES};
use otttter_components::kit::face::{flag_of, refuse, Scale, Seal, Seen};
use otttter_components::kit::tick::face_css::css;
use otttter_components::kit::presence::PRESENCES;
use otttter_components::{avatar, avatars, btn, icons, item, user, Look, Size};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{problems:#?}\n{page}");
    page
}

fn same(text: &str, part: &str) -> usize {
    text.matches(part).count()
}

#[test]
fn a_plain_avatar_stays_plain() {
    let plain = avatar!("Ada Lovelace").to_string();
    assert!(!plain.contains("<style") && !plain.contains("id=") && !plain.contains("mask"), "{plain}");
    assert!(plain.contains("role=\"img\"") && plain.contains("aria-label=\"Ada Lovelace\"") && plain.contains(">AL<"), "{plain}");
    assert!(plain.len() < 700, "{} {plain}", plain.len());
    let own = avatar!("Ada Lovelace", class: "size-9 bg-black").to_string();
    assert!(own.contains("size-9") && !own.contains("size-10"), "{own}");
    let loose: Vec<Node> = (0..200).map(|at| avatar!(name: format!("Person {at}"), status: "online", art: "beam")).collect();
    assert_eq!(same(&div![loose].to_string(), "role=\"img\""), 200);
}

#[test]
fn everything_is_said_out_loud() {
    let said = |node: Node, words: &str| {
        let html = node.to_string();
        assert!(html.contains(words), "{words}: {html}");
    };
    said(avatar!("Ada", status: "dnd"), "aria-label=\"Ada (do not disturb)\"");
    said(avatar!("Ada", status: "online", status_text: "En ligne"), "En ligne");
    said(avatar!("Ada", status: "no such word"), "offline");
    said(avatar!("Ada", count: 3, progress: 0.4), "40% done, 3 new");
    said(avatar!("Ada", count: 120), ">99+<");
    said(avatar!("Ada", segments: 5, seen: 2), "3 new stories");
    said(avatar!("Ada", segments: 5, seen), "story seen");
    said(avatar!("Ada", src: "/a.jpg", alt: "Ada at sea"), "aria-label=\"Ada at sea\"");
    assert!(!avatar!("Ada", count: 0).to_string().contains("new"));
    assert!(!avatar!("Ada", live: false, muted: false, typing: false, loading: false, locked: false).to_string().contains("<svg"));
    for one in PRESENCES {
        let html = avatar!("Ada", status: one.key).to_string();
        assert!(html.contains(one.path), "{}", one.key);
    }
}

#[test]
fn it_becomes_the_right_element() {
    assert!(avatar!("Ada", href: "/ada").to_string().starts_with("<a "));
    assert!(page(|| div![avatar!("Ada", onclick: |_| {})]).contains("<button"));
    assert!(!avatar!("Ada", href: "/ada", disabled).to_string().starts_with("<a "));
    let menu = page(|| div![avatar!("Ada", menu: [item!("Profile", icon: icons::user()), item!("Sign out", danger)])]);
    assert!(menu.contains("aria-haspopup=\"menu\"") && same(&menu, "role=\"menuitem\"") == 2, "{menu}");
    let card = page(|| div![avatar!("Ada", caption, card, bio: "Hello", href: "/ada", btn!("Message"))]);
    assert!(card.contains("About Ada") && card.contains("Message"), "{card}");
    let edit = page(|| div![avatar!("Ada", edit, field: "face"), avatar!("Alan", edit, src: "/a.jpg", caption)]);
    assert!(same(&edit, "type=\"file\"") == 2 && edit.contains("name=\"face\"") && same(&edit, "Remove the picture") == 1, "{edit}");
}

#[test]
fn every_mark_finds_its_own_corner() {
    let html = avatar!("Ada", status: "online", count: 4, badge: "+", verified, lg).to_string();
    for var in ["--sx", "--bx", "--vx", "--cx"] {
        assert!(html.contains(var), "{var} {html}");
    }
    let places: HashSet<(bool, bool)> = ["s", "b", "v", "c"]
        .iter()
        .map(|role| (html.contains(&format!("[--{role}x:calc(1_-_var(--k))]")), html.contains(&format!("[--{role}y:calc(1_-_var(--k))]"))))
        .collect();
    assert_eq!(places.len(), 4, "{html}");
    assert_eq!(Corner::read("Top Right"), Some(Corner::TopRight));
    assert_eq!(Corner::read("bottom_left"), Some(Corner::BottomLeft));
    assert_eq!(Corner::read("middle"), None);
}

#[test]
fn art_is_the_same_every_time_and_has_no_ids() {
    let animals = ["otter", "cat", "fox", "bear", "panda", "rabbit", "koala", "owl", "frog", "penguin"];
    for kind in ARTS.iter().chain(animals.iter()) {
        let mut seen = HashSet::new();
        for name in ["Ada Lovelace", "Alan Turing", "Grace Hopper", "Linus Torvalds", "", "李小龙", "😀", "a"] {
            let svg = art(kind, name);
            assert_eq!(svg, art(kind, name));
            assert_eq!(svg, art(kind, &format!(" {} ", name.to_uppercase())), "{kind} {name}");
            assert!(!svg.contains(" id=") && !svg.contains("url(#") && !svg.contains("NaN"), "{kind}");
            markup(&svg);
            seen.insert(svg);
        }
        assert!(seen.len() > 5, "{kind} {}", seen.len());
    }
    assert_eq!(art("no such art", "Ada"), art("beam", "Ada"));
}

#[test]
fn props_are_forgiving() {
    assert_eq!((Seen::from(true).0, Seen::from(false).0, Seen::from(3).0), (usize::MAX, 0, 3));
    assert!(Seal::from(true).0.is_some() && Seal::from(false).0.is_none() && Seal::from("").0.is_none() && Seal::from("gold").0 != Seal::from(true).0);
    let mut look = Look::default();
    assert_eq!(72.scale(&mut look), Some(72.0));
    assert_eq!("40px".scale(&mut look), Some(40.0));
    assert_eq!("lg".scale(&mut look), None);
    assert!(look.size == Size::Lg);
    assert_eq!(refuse("text/plain", 1, None).as_deref(), Some("Choose a picture file"));
    assert_eq!(refuse("image/png", 10, None), None);
    assert!(refuse("image/png", 3000, Some(Weight::from("1KB"))).is_some_and(|why| why.contains("1 KB")));
    assert_eq!((flag_of("jp"), flag_of("🏴")), ("🇯🇵".to_string(), "🏴".to_string()));
    for size in [0, 1, 7, 33, 5000, -4] {
        avatar!("Ada", size: size, status: "online", ring).to_string();
    }
    for progress in [-1.0, 0.0, 0.5, 1.0, 9.0, f64::NAN] {
        assert!(!avatar!("Ada", progress: progress).to_string().contains("NaN"), "{progress}");
    }
    for segments in [0, 1, 2, 40, 100_000] {
        assert!(avatar!("Ada", segments: segments, seen: 1).to_string().len() < 60_000, "{segments}");
    }
}

#[test]
fn styles_are_shared_and_balanced() {
    for shape in SHAPES {
        let sheet = css(Some(&shape), true, true).unwrap();
        assert_eq!(same(&sheet, "{"), same(&sheet, "}"), "{sheet}");
        let one = avatar!("Ada", shape: shape.name).to_string();
        let two = avatar!("Alan", shape: shape.name, status: "away").to_string();
        let cut = |html: &str| html.split("<style>").nth(1).and_then(|rest| rest.split("</style>").next()).map(str::to_string);
        assert!(cut(&one).is_some() && cut(&one) == cut(&two), "{}", shape.name);
    }
    assert!(css(None, false, false).is_none());
}

#[test]
fn every_look_passes_the_rules() {
    page(|| {
        div![
            ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal"].into_iter().map(|_| avatar!("Ada", neon, aurora, status: "slow")).collect::<Vec<Node>>(),
            ["gold", "silver", "bronze", "platinum", "diamond", "pride", "crown", "laurel", "winter", "birthday", "halloween", "spring", "love"].into_iter().map(|frame| avatar!("Ada", frame: frame, rank: 2, below)).collect::<Vec<Node>>(),
            avatar!("Ada", clay), avatar!("Ada", crystal), avatar!("Ada", holo), avatar!("Ada", terminal), avatar!("Ada", sketch), avatar!("Ada", metal),
            avatar!("Ada", story, live, speaking, typing, muted, verified, count: 4, level: 3, badge: "+", status: "ok", tip: "Hi", tilt, shine, lift, zoom, src: "/a.jpg"),
            avatar!("Ada", src: "/a.jpg", dark: "/b.jpg", hover: "/c.jpg", logo), avatar!("Ada", badge_src: "/b.png"), avatar!("Ada", flag: "jp"),
            avatar!(anonymous), avatar!("Ada", invited), avatar!("Ada", locked, src: "/a.jpg"), avatar!("Ada", loading), avatar!("Ada", loading, caption), avatar!("Ada", bot), avatar!("Ada", offline),
            avatars!(avatar!("Ada"), avatar!("Alan", status: "online")), avatars!(["Ada", "Alan"]), user!("Ada", text: "Engineer", status: "online"),
        ]
    });
}
