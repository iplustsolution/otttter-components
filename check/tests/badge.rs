#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::badge::count::{changed, clock, compact, counted, plain, until};
use otttter_components::kit::badge::words;
use otttter_components::{badge, badges, icons, Color, Variant};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn node(view: impl Fn() -> Node + 'static) -> Node {
    otttter_reactivity::Scope::new().render(view)
}

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = node(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
    }
    page
}

fn all(node: &Node, run: &mut dyn FnMut(&Node)) {
    run(node);
    match node {
        Node::Element { children, .. } => children.iter().for_each(|child| all(child, run)),
        Node::Fragment(children) => children.iter().for_each(|child| all(child, run)),
        _ => {}
    }
}

#[test]
fn a_plain_badge_is_as_light_as_before() {
    let base = "inline-flex max-w-full shrink-0 items-center justify-center whitespace-nowrap font-semibold leading-none tracking-[0.01em] tabular-nums [&amp;_svg]:shrink-0 h-6 gap-1.5 px-2.5 text-xs [&amp;_svg]:size-3.5 rounded-full border border-stone-900/10 dark:border-white/10 bg-stone-900/[0.06] dark:bg-white/10 text-stone-900 dark:text-white";
    assert_eq!(page(|| badge!("New")), format!("<span class=\"{base}\"><span class=\"truncate leading-[round(1.5em,2px)]\">New</span></span>"));
    let dotted = page(|| badge!("Paid", success, dot, id: "paid", "title": "Paid today", data-row: "4", dot_class: "bg-pink-500", text_class: "underline"));
    for part in ["id=\"paid\"", "title=\"Paid today\"", "data-row=\"4\"", "size-1.5 bg-pink-500", "truncate leading-[round(1.5em,2px)] underline", "border-emerald-500/30"] {
        assert!(dotted.contains(part), "{part}\n{dotted}");
    }
    assert!(page(|| badge!("Live", red, solid, pulse)).contains("animate-ping"));
    assert!(!page(|| badge!("Beta", violet, outline, caps, icon: icons::star(), end: icons::arrow_right())).contains("<style"));
    let black = page(|| badge!("Black", class: "bg-black text-white border-black"));
    assert!(black.contains("bg-black text-white border-black") && !black.contains("bg-stone-900/[0.06]"));
}

#[test]
fn light_badges_work_in_loops_and_conditions_without_state() {
    let page = page(|| {
        let more = state(true);
        div![(0..200).map(|at| badge!(format!("Row {at}"), sky, dot)).collect::<Vec<_>>(), more.get().then(|| badge!(count: 3)), if more.get() { badge!(status: "paid") } else { badge!("Off") }]
    });
    assert_eq!(page.matches("Row ").count(), 200);
}

#[test]
fn numbers_are_written_short_and_said_in_full() {
    assert_eq!([999.0, 1000.0, 1234.0, 12_400.0, 99_950.0, 999_999.0, 3_400_000.0, 2.5e9, -1500.0].map(compact), ["999", "1k", "1.2k", "12.4k", "99.9k", "999k", "3.4M", "2.5B", "\u{2212}1.5k"]);
    assert_eq!([plain(1204.0), plain(-3.5), plain(0.0)], ["1,204", "\u{2212}3.5", "0"]);
    let big = counted(120.0, Some(99.0), false);
    assert_eq!((big.shown.as_str(), big.said.as_str()), ("99+", "120"));
    assert_eq!(counted(99.0, Some(99.0), false).shown, "99");
    assert_eq!(changed(12.0, "%").said, "up 12%");
    assert_eq!(changed(-3.0, " pts").shown, "\u{2212}3 pts");
    let page = page(|| badge!("unread", count: 1204));
    assert!(page.contains("sr-only\">1,204</span>") && page.contains("data-n=\"4\""), "{page}");
    let first = page.find("data-n=\"4\"").unwrap();
    assert!(first < page.find("data-n=\"1\"").unwrap());
}

#[test]
fn a_zero_count_hides_unless_it_is_wanted() {
    assert!(page(|| badge!(count: 0)).contains(" hidden"));
    assert!(!page(|| badge!(count: 0, zero)).contains(" hidden"));
    let on = page(|| badge!(count: 0, on: "Inbox"));
    assert!(on.contains("data-none") && on.contains("Inbox"), "{on}");
    assert!(!page(|| badge!(count: None::<i32>, "Inbox")).contains("ot-bd-n"));
}

#[test]
fn clocks_count_down_to_a_local_or_a_universal_moment() {
    assert_eq!([clock(5).shown, clock(65).shown, clock(3_725).shown, clock(180_000).shown, clock(-4).shown], ["0:05", "1:05", "1:02:05", "2d 02h", "0:00"]);
    assert_eq!([clock(5).said, clock(3_725).said, clock(180_000).said], ["less than a minute", "1 hour 2 minutes", "2 days 2 hours"]);
    let now = 1_798_185_600_000.0;
    assert_eq!(until("2026-12-25 10:00", now, "2026-12-25", "09:30:00"), 1800);
    assert_eq!(until("2026-12-26", now, "2026-12-25", "23:59:00"), 60);
    assert_eq!(until("2026-12-25T08:30:00Z", now, "", ""), 1800);
    assert_eq!(until("2026-12-25T13:30:00+05:30", now, "", ""), 0);
    assert_eq!(until("rubbish", now, "2026-12-25", "09:30:00"), 0);
}

#[test]
fn everyday_words_pick_their_own_color_and_icon() {
    for (word, color) in [("paid", Color::Emerald), ("In review", Color::Violet), ("past_due", Color::Red), ("draft", Color::Stone), ("LIVE", Color::Rose), ("in-transit", Color::Sky), ("no idea", Color::Default)] {
        assert_eq!(words::state(word).color, Some(color), "{word}");
    }
    assert_eq!([words::state("in_review").text, words::state("ai").text, words::state("payée").text], ["In review", "AI", "Payée"]);
    assert_eq!([words::code(404).text, words::code(299).text, words::method("post").text, words::version("2.1").text, words::language("ts").text], ["404 Not Found", "299", "POST", "v2.1", "TypeScript"]);
    assert_eq!([words::version("2.1").color, words::version("v3.0-rc.1").color], [Some(Color::Default), Some(Color::Amber)]);
    let own = page(|| badge!("Bezahlt", status: "paid", violet, solid));
    assert!(own.contains("Bezahlt") && own.contains("bg-violet-600") && !own.contains("Paid"), "{own}");
    let base = |word: &'static str| page(move || badge!(status: word)).split_once("\" data-bd").unwrap().0.to_string();
    assert_eq!(base("paid"), base("failed"));
    assert_eq!(base("paid"), base("live"));
}

#[test]
fn a_badge_sits_on_other_things() {
    let page_of = page(|| badge!(count: 24, cut, circle, corner: "bottom_right", on: "Mail"));
    for part in ["data-l=\"2\"", "data-bd-hole=\"h854854\"", "bottom-[14.6%]", "w-(--w)"] {
        assert!(page_of.contains(part), "{part}\n{page_of}");
    }
    assert!(!page_of.contains("ring-2"));
    assert!(page(|| badge!("Beta", on: "Tab")).contains("ring-2 ring-white"));
    let band = page(|| badge!("Sale", ribbon, on: "Card", corner: "top-left"));
    assert!(band.contains("-rotate-45") && band.contains("left-0 top-0"), "{band}");
    assert!(page(|| badge!("Sale", ribbon, corner: "top-right")).contains("pointer-events-none absolute"));
}

#[test]
fn every_shape_skin_and_look_draws() {
    for word in ["ribbon", "flag", "notch", "tab", "ticket", "hex", "seal", "burst", "bookmark", "slant", "bubble", "fold", "neon", "clay", "crystal", "holo", "terminal", "sketch", "metal"] {
        for variant in Variant::ALL {
            let html = page(move || {
                let mut p = otttter_components::kit::Badge::<Node>::default();
                p.look.set_in(word, otttter_components::kit::Badge::<Node>::WORDS);
                p.look.variant = Some(variant);
                p.kids.push("Text".into());
                otttter_components::__badge!(@draw p [])
            });
            assert!(html.contains(word) && html.contains("<style>"), "{word} {variant:?}\n{html}");
        }
    }
}

#[test]
fn links_buttons_and_tips_are_real() {
    let link = page(|| badge!("Docs", href: "/docs", tip: "Read more"));
    assert!(link.starts_with("<a ") && link.contains("href=\"/docs\"") && link.contains("sr-only\">, Read more"), "{link}");
    assert!(page(|| badge!("Filter", onclick: move || {})).starts_with("<button "));
    let shaped = page(|| badge!("Docs", hex, href: "/docs", class: "bg-black"));
    assert!(shaped.starts_with("<a ") && shaped.contains("bg-black\" data-bd"), "{shaped}");
    let hinted = page(|| badge!("Docs", href: "/docs", tip: "Read more"));
    assert!(!hinted.split_once('>').unwrap().0.contains("brightness"), "{hinted}");
    let both = page(|| badge!("Docs", href: "/docs", close, "title": "Guide"));
    assert!(both.starts_with("<span ") && both.contains("href=\"/docs\"") && both.contains("type=\"checkbox\""), "{both}");
    assert!(page(|| badge!("Why", tip: "Because")).contains("tabindex=\"0\""));
}

#[test]
fn closing_tells_the_app_after_the_animation() {
    let drawn = node(|| badge!("Rust", onclose: move || hear("closed")));
    let mut calls = Vec::new();
    all(&drawn, &mut |node| {
        if let Node::Element { tag: "i", attrs, .. } = node {
            calls.extend(attrs.iter().filter(|attr| attr.name == "animationend").filter_map(|attr| if let otttter::Value::Handler(call) = &attr.value { Some(call.clone()) } else { None }));
        }
    });
    assert_eq!(calls.len(), 1);
    calls[0].call(Event::default());
    assert_eq!(HEARD.with(|heard| std::mem::take(&mut *heard.borrow_mut())), ["closed"]);
    assert!(page(|| badge!("Kept", close, remember: "kept")).contains(" hidden"));
    assert!(page(|| badge!("New", until_seen: "page")).contains(" hidden"));
}

#[test]
fn copying_and_waiting_keep_state() {
    let copy = page(|| badge!("npm i otttter", copy));
    assert!(copy.starts_with("<button ") && copy.contains("role=\"status\""), "{copy}");
    let left = page(|| badge!("Ends in", expires: 90));
    assert!(left.contains("sr-only\">1 minute</span>") && left.find("Ends in").unwrap() < left.find("data-n").unwrap(), "{left}");
    assert!(page(|| badge!("Sale", expires: 0)).contains(" hidden"));
    let ended = page(|| badge!("Sale", expires: 0, ended: "Ended"));
    assert!(ended.contains("Ended") && !ended.contains("Sale") && !ended.contains(" hidden"), "{ended}");
}

#[test]
fn a_row_folds_the_rest_into_one() {
    let row = page(|| badges!(["Rust", "Wasm", "CSS", "HTML"], max: 2, violet, label: "Skills"));
    assert!(row.contains("role=\"group\"") && row.contains("2 more") && row.contains("CSS, HTML"), "{row}");
    assert!(!page(|| badges!(["Rust", "Wasm", "CSS"], max: 2)).contains("more"));
}

#[test]
fn progress_and_two_parts() {
    let bar = page(|| badge!("Uploading", progress: 60));
    assert!(bar.contains("width=\"60\""), "{bar}");
    assert!(page(|| badge!(progress: 140)).contains("sr-only\">100%"));
    let two = page(|| badge!("passing", key: "build", success));
    assert!(two.find("build").unwrap() < two.find("passing").unwrap() && two.contains("self-stretch"), "{two}");
}
