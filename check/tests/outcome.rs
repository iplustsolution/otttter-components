#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::Cell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::outcome::bars::{coded, stripes, svg};
use otttter_components::kit::outcome::digits::Face;
use otttter_components::kit::outcome::kinds::{Mark, KINDS};
use otttter_components::kit::outcome::near::{alike, near, score};
use otttter_components::kit::outcome::tongues::{say, TONGUES};
use otttter_components::kit::scenery::item::SceneItem;
use otttter_components::kit::scenery::live::{Ask, Deed, Kit, Mood, Poke, FOCUS, POINTER};
use otttter_components::kit::scenery::words::english;
use otttter_components::kit::sect::bell;
use otttter_components::kit::Status;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        for token in ["CALM", "MONO", "NOISE", " OUT", " SPRING", "DEEPBTN"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
    page
}

fn bare(html: &str) -> String {
    let mut out = String::new();
    for piece in html.split("<style>") {
        out.push_str(piece.split_once("</style>").map_or(piece, |(_, rest)| rest));
    }
    out
}

fn poke(now: f64) -> Poke {
    Poke { now, ..Poke::default() }
}

fn seen(code: &str) -> Rgba {
    Rgba::from_hex(code).unwrap()
}

fn pages(all: &[(&str, &str)]) -> Vec<SceneItem> {
    all.iter().map(|(title, address)| SceneItem::from((*title, *address))).collect()
}

#[test]
fn the_old_uses_keep_their_words() {
    for (view, title, text) in [
        ((|| result!()) as fn() -> Node, "Page not found", "Sorry, we couldn't find the page you're looking for. It may have moved, or the link may be wrong."),
        (|| result!(notfound), "Page not found", "Sorry, we"),
        (|| result!(error), "Something went wrong", "An error happened on our side. Please try again in a moment."),
        (|| result!(forbidden), "Access denied", "You don't have permission to see this page. Ask the owner for access."),
        (|| result!(success), "All done!", "Your changes have been saved."),
        (|| result!(empty), "Nothing here yet", "When there is something to show, it will appear here."),
        (|| result!(maintenance), "Down for maintenance", "We're making things better. We'll be back shortly."),
        (|| result!(offline), "You're offline", "Check your internet connection, then try again."),
    ] {
        let html = page(view).replace("&#39;", "'").replace("&#x27;", "'");
        assert!(html.contains(&format!("<h2 class=\"ot-sc-title\">{title}</h2>")) && html.contains(text), "{title}\n{}", bare(&html));
    }
    let html = page(|| result!(notfound, full, btn!("Go home", primary, href: "/"), btn!("Contact", href: "/contact")));
    assert!(html.contains("<h1") && html.contains("data-sc-tall") && html.contains("Go home") && html.contains("/contact"));
    let html = page(|| result!(code: "42", title: "Own", text: "Text", icon: icons::ghost(), icon_class: "one", title_class: "two", level: 3, plain));
    assert!(html.contains("<h3") && html.contains("Own") && html.contains("two\"") && !bare(&html).contains("ot-rs-stage"));
}

#[test]
fn a_plain_one_needs_nothing_that_runs() {
    let html = page(|| result!(btn!("Go home", primary, href: "/")));
    assert!(!html.contains("data-otttter"));
    assert!(html.len() < 24_000, "{}", html.len());
    let html = page(|| result!(paid, amount: "€ 48.20", receipt: [("Order", "#1042")], confetti));
    assert!(!html.contains("data-otttter") && bare(&html).contains("sr-only\">€ 48.20"));
}

#[test]
fn every_kind_and_every_number_is_there() {
    for code in [400, 401, 402, 403, 404, 405, 408, 409, 410, 413, 418, 422, 429, 451, 500, 501, 502, 503, 504] {
        let known = Status::<()>::numbered(&code.to_string()).unwrap();
        assert_eq!(known.code, code.to_string());
        assert_eq!(Status::<()>::numbered(&format!("\"{code}\"")), Some(known));
        assert_eq!(Status::<()>::kind(&code.to_string()), Some(known));
    }
    assert_eq!(Status::<()>::numbered("4"), None);
    assert_eq!(Status::<()>::numbered(""), None);
    let mut names: Vec<&str> = KINDS.iter().map(|kind| kind.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), KINDS.len());
    for kind in KINDS {
        assert!(!kind.title.is_empty() && kind.text.ends_with('.') && !english(kind.cta).is_empty(), "{}", kind.name);
        assert_eq!(Status::<()>::kind(kind.name), Some(kind));
    }
    assert_eq!(Status::<()>::kind("denied").map(|kind| kind.title), Some("You cannot see this"));
    let html = page(|| result!(code: 503));
    assert!(html.contains("A lot is going on") && html.contains("data-sc-d=\"5\"") && html.contains("ot-rs-port"));
    let html = page(|| {
        let code = 418;
        result!(kind: code.to_string())
    });
    assert!(html.contains("teapot"));
    let html = page(|| result!(notfound, code: ""));
    assert!(!bare(&html).contains("ot-rs-code") && html.contains("Page not found"));
}

#[test]
fn all_languages_are_complete() {
    assert_eq!(TONGUES.len(), 13);
    for (code, (titles, texts)) in TONGUES {
        assert_eq!(titles.split('|').count(), KINDS.len(), "{code} titles");
        assert_eq!(texts.split('|').count(), KINDS.len(), "{code} texts");
        assert!(titles.split('|').chain(texts.split('|')).all(|text| !text.trim().is_empty() && text.trim() == text), "{code}");
        assert!(say(code, "setup.title").is_some() && say(code, "stay").is_some());
    }
    let html = page(|| result!(paid, lang: "ja", cta: "OK"));
    assert!(html.contains("lang=\"ja\"") && !html.contains("Payment received"));
    assert!(page(|| result!(paid, lang: "ar")).contains("dir=\"rtl\""));
    assert!(page(|| result!(paid, lang: "sv")).contains("Payment received"));
}

#[test]
fn a_wrong_address_finds_its_page() {
    let all = pages(&[("Pricing", "/pricing"), ("Blog", "/blog"), ("Print", "/print"), ("Shoes", "/shop/shoes"), ("Start", "/docs/getting-started")]);
    let first = |from: &str| near(from, &all).into_iter().next().map(|(title, _)| title);
    for (from, title) in [
        ("/prcing", "Pricing"),
        ("/PRICING/", "Pricing"),
        ("https://moss.test/pricing.html?from=mail#top", "Pricing"),
        ("/shoes", "Shoes"),
        ("/shop/sheos", "Shoes"),
        ("/docs/getting_started", "Start"),
        ("/docs/getting%20started", "Start"),
        ("/bolg", "Blog"),
    ] {
        assert_eq!(first(from).as_deref(), Some(title), "{from}");
    }
    for nothing in ["/", "", "/zzzzzzzzzz", "%%%", "/💥"] {
        assert!(near(nothing, &all).is_empty(), "{nothing}");
    }
    assert!(near("/pr", &all).len() <= 3);
    assert!(score("/blog", "/blog") > 0.99 && alike("", "") == 1.0 && alike("ab", "ba") == 0.5);
    let long = "a".repeat(5_000);
    assert!(near(&format!("/{long}"), &all).is_empty());
    let html = page(|| result!(from: "/prcing", pages: [("Pricing", "/pricing"), ("Blog", "/blog")]));
    assert!(html.contains("href=\"/pricing\"") && html.contains("Did you mean") && !bare(&html).contains("/blog"));
}

#[test]
fn the_bars_are_real_code_39() {
    assert_eq!(coded(" f12-ü1403* "), "F12-1403");
    let bars = stripes("A1");
    assert_eq!(bars.len(), 4 * 5);
    for letter in "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. ".chars() {
        let text = format!("X{letter}X");
        let all = stripes(&text);
        assert_eq!(all.len(), 25);
        let own = &all[10..15];
        let wide = own.iter().filter(|(_, width)| *width == 3).count();
        let gaps = own.windows(2).filter(|pair| pair[1].0 - pair[0].0 - pair[0].1 == 3).count();
        assert_eq!(wide + gaps, 3, "{letter}");
    }
    assert_eq!(stripes("AB").last().map(|(at, wide)| at + wide), Some(4 * 15 + 3));
    assert!(svg("M-1").contains("viewBox"));
}

#[test]
fn digits_have_ten_faces() {
    for name in ["window", "solid", "glass", "glitch", "liquid", "neon", "dots", "outline", "cut", "flap"] {
        assert_eq!(Face::named(name).name(), name);
    }
    for (view, name) in [
        ((|| result!(code: 404, code_look: "solid")) as fn() -> Node, "solid"),
        (|| result!(code: 404, code_look: "glass"), "glass"),
        (|| result!(code: 404, code_look: "flap", push), "flap"),
        (|| result!(code: 404), "window"),
    ] {
        let html = page(view);
        assert!(html.contains(&format!("data-sc-code=\"{name}\"")) && html.contains(&format!("[data-sc-code={name}]")), "{name}");
    }
    let html = page(|| result!(code: "BETA", title: "Not yet"));
    assert_eq!(bare(&html).matches("ot-rs-letter").count(), 4);
    assert_eq!(bare(&page(|| result!(code: 404, push))).matches("ot-rs-push").count(), 12);
}

#[test]
fn the_sign_says_how_it_ended() {
    assert_eq!(Mark::usual("paid"), Some((Mark::Tick, true)));
    assert_eq!(Mark::usual("declined"), Some((Mark::Cross, true)));
    assert_eq!(Mark::usual("notfound"), None);
    for (view, name) in [
        ((|| result!(paid)) as fn() -> Node, "tick"),
        (|| result!(declined), "cross"),
        (|| result!(pending), "wait"),
        (|| result!(expired), "alert"),
        (|| result!(booked, mark: "wait"), "wait"),
        (|| result!("Saved", mark: "tick"), "tick"),
    ] {
        assert!(bare(&page(view)).contains(&format!("data-sc-mark=\"{name}\"")), "{name}");
    }
}

#[test]
fn every_layout_ships_its_rules() {
    for (view, layout) in [
        ((|| result!(booked, ticket, barcode: "A1", receipt: [("Seat", "12")])) as fn() -> Node, "ticket"),
        (|| result!(paid, receipt, receipt: [("Order", "1")]), "receipt"),
        (|| result!(soon, poster), "poster"),
        (|| result!(success, inside), "inside"),
        (|| result!(notfound, mosaic, links: [("Shop", "New")]), "mosaic"),
        (|| result!(paid, card), "card"),
        (|| result!(paid, split), "split"),
        (|| result!(paid, left), "left"),
        (|| result!(paid, compact), "compact"),
        (|| result!(paid, banner), "banner"),
        (|| result!(paid, mini), "mini"),
        (|| result!(paid, inline), "inline"),
        (|| result!(paid, hero), "hero"),
    ] {
        let html = page(view);
        assert!(bare(&html).contains(&format!("data-sc=\"{layout}\"")) && html.contains(&format!("[data-sc={layout}]")), "{layout}");
    }
    let html = page(|| result!(notfound, terminal, full));
    assert!(html.contains("data-sc-skin=\"terminal\"") && html.contains("data-sc-tall"));
}

#[test]
fn a_receipt_can_be_copied_printed_saved_and_shared() {
    let mut status = Status::<Node> {
        receipt: Some([sceneitem("Order").value("#1042"), sceneitem("Total").value("€ 48.20").strong()].into()),
        save: Some("receipt.txt".into()),
        share: Some("https://moss.test/1042".into()),
        request: Some("req_1".into()),
        ..Status::default()
    };
    let kit = status.kit();
    let mut mood = Mood::default();
    let text = "Order: #1042\nTotal: € 48.20\n";
    assert_eq!(kit.act(&mut mood, &Deed::Copy("receipt"), &poke(0.0)).asks, vec![Ask::Copy("receipt", text.into())]);
    assert_eq!(kit.act(&mut mood, &Deed::Copy("request"), &poke(0.0)).asks, vec![Ask::Copy("request", "req_1".into())]);
    assert_eq!(kit.act(&mut mood, &Deed::Save, &poke(0.0)).asks, vec![Ask::Save("receipt.txt".into(), text.into())]);
    assert_eq!(kit.act(&mut mood, &Deed::Print, &poke(0.0)).asks, vec![Ask::Print]);
    assert!(matches!(&kit.act(&mut mood, &Deed::Share, &poke(0.0)).asks[..], [Ask::Share(_, url)] if url == "https://moss.test/1042"));
    let html = page(|| result!(paid, receipt: [("Order", "1")], copy, print, save: "a.txt", share: "/1"));
    for word in [">Copy<", ">Print<", ">Save<", ">Share<"] {
        assert!(html.contains(word), "{word}");
    }
}

#[test]
fn going_on_can_be_held_and_stopped() {
    let kit = Kit { next: Some("/home".into()), after: Some(5_000.0), ..Kit::default() };
    let mut mood = Mood::default();
    let due = kit.act(&mut mood, &Deed::Wake(None), &poke(0.0)).later[0].1.clone();
    kit.act(&mut mood, &Deed::Hold(POINTER, true), &poke(1_000.0));
    kit.act(&mut mood, &Deed::Hold(FOCUS, true), &poke(1_500.0));
    assert!(kit.act(&mut mood, &due, &poke(5_000.0)).asks.is_empty());
    assert!(kit.act(&mut mood, &Deed::Hold(POINTER, false), &poke(6_000.0)).later.is_empty());
    let (wait, due) = kit.act(&mut mood, &Deed::Hold(FOCUS, false), &poke(7_000.0)).later[0].clone();
    assert_eq!(wait, 4_000);
    assert_eq!(kit.act(&mut mood, &due, &poke(11_000.0)).asks, vec![Ask::Go("/home".into())]);
    assert!(kit.act(&mut mood, &due, &poke(11_001.0)).asks.is_empty());
    let mut mood = Mood::default();
    let due = kit.act(&mut mood, &Deed::Wake(None), &poke(0.0)).later[0].1.clone();
    kit.act(&mut mood, &Deed::Stop, &poke(100.0));
    assert!(mood.clock.is_none() && kit.act(&mut mood, &due, &poke(5_000.0)).asks.is_empty());
    let html = page(|| result!(success, next: "/home", after: 5));
    assert!(bare(&html).contains("href=\"/home\""));
}

#[test]
fn one_can_say_how_it_was() {
    let told = Rc::new(Cell::new(0));
    let mine = told.clone();
    let kit = Kit { onrate: Some(bell(move |value: u8| mine.set(value))), ..Kit::default() };
    let mut mood = Mood::default();
    kit.act(&mut mood, &Deed::Rate(4), &poke(0.0)).calls.iter().for_each(|call| call());
    assert_eq!((told.get(), mood.rated), (4, Some(4)));
    let html = page(|| result!(sent, rate: "How was it?", onrate: |_| ()));
    assert_eq!(bare(&html).matches("aria-pressed=\"false\"").count(), 5);
    assert!(html.contains("aria-label=\"Great\""));
}

#[test]
fn a_mistake_can_be_reported() {
    let html = page(|| result!(error, onretry: || (), retry_in: 5, auto, request: "req_8Fk2", details: "a < b\nsecond", more: "Status", link: "https://status.moss.test"));
    let html = bare(&html);
    assert!(html.contains("<details class=\"ot-rs-fold\"><summary>What happened") && html.contains("a &lt; b\nsecond"));
    assert!(html.contains("req_8Fk2") && html.contains("rel=\"noreferrer\"") && html.contains(">Try again<"));
    assert!(html.contains("data-sc-d=\"5\""));
}

#[test]
fn the_big_sign_can_be_read_in_every_color() {
    let mut weak: Vec<String> = Vec::new();
    for color in Color::ALL {
        let shade = otttter_components::kit::scenery::shade(Some(color), None);
        let fill = seen(&shade.fill);
        let on = seen(if shade.on == "#fff" { "#ffffff" } else { shade.on });
        if on.contrast(fill) < 4.5 {
            weak.push(format!("sign {color:?} {:.2}", on.contrast(fill)));
        }
    }
    assert!(weak.is_empty(), "{}", weak.join("\n"));
}

#[test]
fn bad_input_is_never_a_problem() {
    let html = page(|| result!("", text: "", code: " ", receipt: Vec::<(String, String)>::new(), pages: Vec::<String>::new(), from: "", amount: "", barcode: "üü", after: 0, rate: ""));
    assert!(!bare(&html).contains("ot-sc-title"));
    let html = page(|| result!("<i>x</i>", request: "<b>", details: "</pre>", from: "/<script>"));
    assert!(!html.contains("<script>") && !html.contains("</pre></pre>"));
}
