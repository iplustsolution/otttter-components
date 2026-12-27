#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::scenery::book::SCENES;
use otttter_components::kit::scenery::item::{joined, quoted};
use otttter_components::kit::scenery::live::{good, Ask, Clock, Deed, Kit, Mood, Poke, What, HIDDEN, POINTER};
use otttter_components::kit::scenery::pen::{scene, Style};
use otttter_components::kit::scenery::tongues::counts;
use otttter_components::kit::scenery::words::{english, filled, ENGLISH, KEYS};
use otttter_components::kit::scenery::{drawn, guess, shade, Scene};
use otttter_components::kit::sect::{bell, runner};
use otttter_components::kit::void::kinds::KINDS;
use otttter_components::kit::void::tongues::TONGUES;
use otttter_components::kit::Empty;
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

fn seen(code: &str) -> Rgba {
    Rgba::from_hex(code).unwrap()
}

fn mixed(one: Rgba, share: f64, two: Rgba) -> Rgba {
    let (a, b) = (one.oklab(), two.oklab());
    let part = |one: f64, two: f64| one * share + two * (1.0 - share);
    let (l, x, y) = (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2));
    Rgba::from_oklch(l, x.hypot(y), y.atan2(x).to_degrees())
}

fn poke(now: f64) -> Poke {
    Poke { now, ..Poke::default() }
}

#[test]
fn every_color_can_be_read_in_every_look() {
    let mut weak: Vec<String> = Vec::new();
    let mut check = |what: String, found: f64, want: f64| {
        if found < want {
            weak.push(format!("{what}: {found:.2}"));
        }
    };
    let white = seen("#ffffff");
    for color in Color::ALL {
        let plain = shade(Some(color), None);
        let light = seen(if color == Color::Default { "#57534e" } else { hex(hue(color)) });
        let dark = if color == Color::Default { seen("#a8a29e") } else { mixed(light, 0.84, white) };
        for (name, tone, ink, dim, paper, share, washes) in [
            ("day", light, "#1c1917", "#57534e", "#ffffff", 0.66, &[0.0, 0.05, 0.09, 0.13][..]),
            ("night", dark, "#fafaf9", "#a8a29e", "#1c1917", 0.58, &[0.0, 0.05, 0.09, 0.13]),
            ("night card", dark, "#fafaf9", "#a8a29e", "#2a2624", 0.58, &[0.0]),
            ("neon", dark, "#fafaf9", "#b8b2ac", "#0b0a10", 0.58, &[0.0, 0.26]),
            ("paper", light, "#1c1917", "#57534e", "#fbf6e8", 0.66, &[0.0]),
            ("steel", light, "#1c1917", "#44403c", "#c9ccd1", 0.46, &[0.0]),
            ("dark steel", dark, "#fafaf9", "#c7c3bf", "#3f4247", 0.46, &[0.0]),
        ] {
            let (ink, dim, paper) = (seen(ink), seen(dim), seen(paper));
            for wash in washes {
                let ground = mixed(tone, *wash, paper);
                check(format!("{name} {wash} text {color:?}"), mixed(tone, share, ink).contrast(ground), 4.5);
                check(format!("{name} {wash} dim {color:?}"), dim.contrast(ground), 4.5);
            }
        }
        let fill = seen(&plain.fill);
        let on = seen(if plain.on == "#fff" { "#ffffff" } else { plain.on });
        check(format!("button {color:?}"), on.contrast(fill), 4.5);
        let bright = plain.on != "#fff";
        let (words, share, end) = if bright { (seen("#1c1917"), 0.84, "#fb923c") } else { (white, 0.92, "#1e1b4b") };
        for ground in [fill, fill.mix(seen("#000000"), 0.09), mixed(fill, 0.58, seen(end))] {
            check(format!("deep title {color:?}"), words.contrast(ground), 4.5);
            check(format!("deep text {color:?}"), ground.mix(words, share).contrast(ground), 4.5);
        }
    }
    assert!(weak.is_empty(), "{}", weak.join("\n"));
}

#[test]
fn the_old_uses_still_work() {
    let html = page(|| empty!("No results", text: "Try another search", icon: icons::search_x()));
    assert!(html.contains("<h3 class=\"ot-sc-title\">No results</h3>") && html.contains("Try another search") && html.contains("ot-sc-tile"));
    let html = page(|| empty!("No projects yet", dashed, action: btn!("New project", primary), icon_class: "one", title_class: "two", text_class: "three", text: "Text"));
    assert!(html.contains("data-sc-frame=\"dashed\"") && html.contains("New project"));
    for class in ["one", "two", "three"] {
        assert!(html.contains(&format!("{class}\"")), "{class}");
    }
    let html = page(|| empty!("Boxed", boxed, level: 2, class: "mine", id: "place", sm));
    assert!(html.contains("data-sc-frame=\"boxed\"") && html.contains("<h2") && html.contains("mine") && html.contains("id=\"place\"") && html.contains("data-sc-size=\"sm\""));
    assert!(page(|| empty!("Kids", p!["Below"])).contains("<p>Below</p>"));
}

#[test]
fn a_plain_one_needs_nothing_that_runs() {
    let html = page(|| empty!("No projects yet", text: "They show up here.", cta: "New project", href: "/new"));
    assert!(!html.contains("data-otttter") && !html.contains("data-o="));
    assert!(html.contains("href=\"/new\""));
    assert!(html.len() < 13_500, "{}", html.len());
}

#[test]
fn the_drawing_is_chosen_from_the_title() {
    for (title, name) in [
        ("Your cart is empty", "cart"),
        ("No projects yet", "folder"),
        ("No messages", "inbox"),
        ("No invoices this month", "invoice"),
        ("No matches for these filters", "filter"),
        ("Nobody has joined the team", "users"),
        ("No events today", "calendar"),
    ] {
        assert_eq!(guess(title).map(|scene| scene.name), Some(name), "{title}");
    }
    assert_eq!(guess("Zzz"), None);
    assert_eq!(Scene::from("robot").name, "robot");
    assert_eq!(Scene::from("no such thing").name, "inbox");
    let cart = page(|| empty!("Your cart is empty"));
    let named = page(|| empty!("Nothing", art: "cart"));
    let drawing = |html: &str| html.split("<svg").nth(1).unwrap_or_default().split("</svg>").next().unwrap_or_default().to_string();
    assert_eq!(drawing(&cart), drawing(&named));
    let own = page(|| {
        let name = String::from("moon");
        empty!("Nothing", art: name)
    });
    assert_eq!(drawing(&own), drawing(&page(|| empty!("Nothing", art: "moon"))));
}

#[test]
fn every_drawing_exists_in_every_style_and_stays_small() {
    let mut names: Vec<&str> = SCENES.iter().map(|scene| scene.name).collect();
    assert!(names.len() >= 60);
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), SCENES.len());
    for one in SCENES {
        assert_eq!(drawn(one.name), one);
        for style in [Style::Soft, Style::Duotone, Style::Line, Style::Iso] {
            let svg = scene(style, one.layers);
            assert!(svg.starts_with("<svg viewBox=\"0 0 160 120\"") && svg.contains("aria-hidden"));
            assert!(svg.len() < 6_000, "{} {} {}", one.name, style.name(), svg.len());
            assert!(!svg.contains("NaN") && !svg.contains("inf"),"{}", one.name);
            assert_eq!(svg.matches("<g").count(), svg.matches("</g>").count());
            assert_eq!(Style::named(style.name()), style);
        }
    }
}

#[test]
fn only_the_css_of_the_parts_in_use_is_sent() {
    let small = page(|| empty!("Nothing here"));
    for name in [".ot-sc-steps{", ".ot-sc-form{", ".ot-sc-drop{", ".ot-sc-wait{", "data-sc-skin=neon", ".ot-sc-units{"] {
        assert!(!small.contains(name), "{name}");
    }
    let big = page(|| empty!("Nothing here", field: "Name", neon, steps: ["One"]));
    for name in [".ot-sc-steps{", ".ot-sc-form{", "data-sc-skin=neon"] {
        assert!(big.contains(name), "{name}");
    }
}

#[test]
fn every_kind_speaks_for_itself() {
    for kind in KINDS {
        assert!(!kind.title.is_empty() && kind.text.ends_with('.') && !english(kind.cta).is_empty(), "{}", kind.name);
    }
    let html = page(|| empty!(denied, onaction: || ()));
    assert!(html.contains("You cannot see this") && html.contains("Ask for access"));
    let html = page(|| empty!(kind: "broken", title: "Orders did not load"));
    assert!(html.contains("Orders did not load") && html.contains("Your data is safe"));
    let html = page(|| {
        let kind = String::from("offline");
        empty!(kind: kind)
    });
    assert!(html.contains("You are offline"));
}

#[test]
fn a_search_names_the_word_and_offers_others() {
    let html = page(|| empty!(nomatch, term: "blue lamp", maybe: ["blue lamps", "a&b"], pick_href: "/search?q="));
    assert!(html.contains("No results for “blue lamp”") && html.contains("Did you mean"));
    assert!(html.contains("href=\"/search?q=blue%20lamps\"") && html.contains("href=\"/search?q=a%26b\""));
    assert!(page(|| empty!("Nothing for {term}", term: "tea")).contains("Nothing for tea"));
    assert_eq!(quoted(" ü/ "), "%C3%BC%2F");
    assert_eq!(joined("/s/{}/all", "a b"), "/s/a%20b/all");
}

#[test]
fn all_languages_are_complete() {
    let many = KEYS.split('|').count();
    assert_eq!(ENGLISH.split('|').count(), many);
    for (code, count) in counts() {
        assert_eq!(count, many, "{code}");
    }
    assert_eq!(counts().len(), 15);
    for (code, (titles, texts)) in TONGUES {
        assert_eq!(titles.split('|').count(), KINDS.len(), "{code} titles");
        assert_eq!(texts.split('|').count(), KINDS.len(), "{code} texts");
        assert!(titles.split('|').chain(texts.split('|')).all(|text| !text.trim().is_empty() && text.trim() == text), "{code}");
        for key in ["retrying", "done", "used", "noterm", "next"] {
            let (ours, theirs) = (english(key), Empty::<()>::say(code, key).unwrap());
            for hole in ["{left}", "{n}", "{all}", "{term}"] {
                assert_eq!(ours.contains(hole), theirs.contains(hole), "{code} {key}");
            }
        }
    }
    assert_eq!(Empty::<()>::say("de-AT", "copy"), Some("Kopieren"));
    assert_eq!(Empty::<()>::say("xx", "copy"), None);
    let html = page(|| empty!(offline, lang: "ar"));
    assert!(html.contains("dir=\"rtl\"") && html.contains("lang=\"ar\"") && !html.contains("You are offline"));
    assert!(page(|| empty!(offline, lang: "xx")).contains("You are offline"));
    assert_eq!(filled("{n} of {all}", &[("n", "2"), ("all", "4")]), "2 of 4");
}

#[test]
fn steps_show_how_far_one_is() {
    let html = page(|| empty!("Start", steps: [sceneitem("One").done(true), sceneitem("Two").href("/two").at("2 min"), sceneitem("Three").text("Last")]));
    assert!(html.contains("1 of 3 done") && html.contains("aria-current=\"step\"") && html.contains("href=\"/two\""));
    assert!(html.contains("[data-sc-bar=\"33\"]{--sc-bar:33%}"));
    assert!(!html.contains("role=\"checkbox\""));
    let html = page(|| empty!("Start", steps: ["One", "Two", "Three"], step: 3));
    assert!(html.contains("2 of 3 done"));
    let html = page(|| empty!("Start", steps: ["One", "Two"], onstep: |_, _| ()));
    assert_eq!(html.matches("role=\"checkbox\"").count(), 2);
}

#[test]
fn a_step_is_ticked_told_and_kept() {
    let told = Rc::new(RefCell::new(Vec::new()));
    let mine = told.clone();
    let kit = Kit { steps: 3, ready: vec![true, false, false], remember: Some("start".into()), onstep: Some(bell(move |one: (usize, bool)| mine.borrow_mut().push(one))), ..Kit::default() };
    let mut mood = Mood::default();
    let done = kit.act(&mut mood, &Deed::Step(1), &poke(0.0));
    done.calls.iter().for_each(|call| call());
    assert_eq!(done.asks, vec![Ask::Keep("start".into(), "110".into())]);
    assert_eq!(*told.borrow(), vec![(1, true)]);
    assert_eq!(kit.ticks(&mood), [true, true, false]);
    let mut again = Mood::default();
    kit.act(&mut again, &Deed::Wake(Some("101".into())), &poke(0.0));
    assert_eq!(kit.ticks(&again), [true, false, true]);
    kit.act(&mut again, &Deed::Step(9), &poke(0.0));
    assert_eq!(kit.ticks(&again), [true, false, true]);
    let quiet = Kit { onstep: None, ..kit };
    assert!(quiet.fixed(0) && !quiet.fixed(1));
}

#[test]
fn trying_again_waits_longer_each_time() {
    let count = Rc::new(Cell::new(0));
    let mine = count.clone();
    let kit = Kit { retry: Some(4_000.0), tries: Some(3), onretry: Some(runner(move || mine.set(mine.get() + 1))), ..Kit::default() };
    assert_eq!([0, 1, 2, 3].map(|tries| kit.wait(tries)), [Some(4_000.0), Some(8_000.0), Some(16_000.0), None]);
    let mut mood = Mood::default();
    let done = kit.act(&mut mood, &Deed::Wake(None), &poke(100.0));
    let (wait, due) = done.later[0].clone();
    assert_eq!(wait, 4_000);
    assert_eq!(mood.clock.as_ref().map(|clock| clock.left(1_100.0)), Some(3));
    let done = kit.act(&mut mood, &due, &poke(4_100.0));
    done.calls.iter().for_each(|call| call());
    assert!(mood.trying.is_some() && mood.clock.is_none() && mood.tries == 1);
    let tried = done.later[0].1.clone();
    let done = kit.act(&mut mood, &tried, &poke(5_000.0));
    assert_eq!(done.later[0].0, 8_000);
    assert!(kit.act(&mut mood, &due, &poke(5_100.0)).calls.is_empty());
    let done = kit.act(&mut mood, &Deed::Main, &poke(5_200.0));
    done.calls.iter().for_each(|call| call());
    assert!(kit.act(&mut mood, &Deed::Main, &poke(5_201.0)).calls.is_empty());
    assert_eq!(count.get(), 2);
}

#[test]
fn a_hidden_page_does_not_try_again_and_the_net_starts_it_at_once() {
    let kit = Kit { retry: Some(4_000.0), auto: true, onretry: Some(runner(|| ())), ..Kit::default() };
    let mut mood = Mood::default();
    kit.act(&mut mood, &Deed::Wake(None), &poke(0.0));
    kit.act(&mut mood, &Deed::Hold(HIDDEN, true), &poke(1_000.0));
    assert_eq!(mood.clock.as_ref().map(|clock| clock.gone(60_000.0)), Some(1_000.0));
    let done = kit.act(&mut mood, &Deed::Hold(HIDDEN, false), &poke(60_000.0));
    assert_eq!(done.later[0].0, 3_000);
    assert!(kit.act(&mut mood, &Deed::Hold(POINTER, true), &poke(60_100.0)).later.is_empty() && mood.clock.as_ref().is_some_and(|clock| clock.since.is_some()));
    kit.act(&mut mood, &Deed::Net(false), &poke(61_000.0));
    assert!(mood.clock.is_none());
    let done = kit.act(&mut mood, &Deed::Net(true), &poke(70_000.0));
    assert_eq!(done.calls.len(), 1);
    assert!(mood.back);
    let mut steady = Mood::default();
    kit.act(&mut steady, &Deed::Wake(None), &poke(0.0));
    kit.act(&mut steady, &Deed::Net(true), &poke(1.0));
    kit.act(&mut steady, &Deed::Again, &poke(5_000.0));
    assert!(steady.tries == 1 && !steady.back);
    let clock = Clock { what: What::Retry, all: 5_000.0, spent: 0.0, since: Some(9_000.0), stamp: 1 };
    assert_eq!((clock.gone(1_000.0), clock.left(99_000.0)), (0.0, 0));
}

#[test]
fn the_field_is_checked_before_it_is_sent() {
    for (kind, text, fine) in [
        (Some("email"), "ada@moss.test", true),
        (Some("email"), "ada@moss", false),
        (Some("email"), "@moss.test", false),
        (Some("email"), "a da@moss.test", false),
        (Some("email"), "ada@.test", false),
        (None, "x", true),
        (None, "  ", false),
    ] {
        assert_eq!(good(kind, text), fine, "{text}");
    }
    let told = Rc::new(RefCell::new(String::new()));
    let mine = told.clone();
    let kit = Kit { kind: Some("email".into()), onsend: Some(bell(move |text: String| *mine.borrow_mut() = text)), ..Kit::default() };
    let mut mood = Mood::default();
    kit.act(&mut mood, &Deed::Send, &poke(0.0));
    assert!(mood.wrong && mood.sent.is_none());
    kit.act(&mut mood, &Deed::Type, &Poke { value: " ada@moss.test ".into(), ..Poke::default() });
    assert!(!mood.wrong);
    kit.act(&mut mood, &Deed::Send, &poke(0.0)).calls.iter().for_each(|call| call());
    assert_eq!(*told.borrow(), "ada@moss.test");
    let html = page(|| empty!("Nobody here", field: "Email", field_kind: "email", field_button: "Invite", onsend: |_| ()));
    assert!(html.contains("type=\"email\"") && html.contains("aria-label=\"Email\"") && html.contains("autocomplete=\"email\"") && html.contains(">Invite</button>"));
    let html = page(|| empty!("Nobody here", field: "Find a file", field_to: "/files", field_name: "name"));
    assert!(html.contains("role=\"search\"") && html.contains("action=\"/files\"") && html.contains("name=\"name\"") && !html.contains("data-otttter"));
}

#[test]
fn copying_says_what_happened_and_forgets_it() {
    let kit = Kit { copies: vec![("code", "npm run moss".into())], ..Kit::default() };
    let mut mood = Mood::default();
    assert_eq!(kit.act(&mut mood, &Deed::Copy("code"), &poke(0.0)).asks, vec![Ask::Copy("code", "npm run moss".into())]);
    let first = kit.act(&mut mood, &Deed::Copied("code", false), &poke(0.0)).later[0].1.clone();
    let second = kit.act(&mut mood, &Deed::Copied("code", true), &poke(0.0)).later[0].1.clone();
    kit.act(&mut mood, &first, &poke(0.0));
    assert!(mood.said.is_some());
    kit.act(&mut mood, &second, &poke(0.0));
    assert!(mood.said.is_none());
    let html = page(|| empty!("No keys", code: "npm run moss", prompt: "$", copy));
    assert!(html.contains("npm run moss") && html.contains(">Copy</span>"));
    assert!(!bare(&page(|| empty!("No keys", code: "npm run moss"))).contains("ot-sc-copy"));
}

#[test]
fn cards_chips_files_and_links_are_real_controls() {
    let html = page(|| {
        empty!("Start",
            starters: [sceneitem("Roadmap").art("flag").text("Plan").badge("New"), sceneitem("Blank").href("/blank")],
            suggest: ["Red", "Blue"], onpick: |_| (),
            drop: "Drop files", accept: "image/*", onfiles: |_| (),
            links: [("Help", "Answers")], logos: [icons::mail()], people: ["Ada Moss", "Ben Ito"],
        )
    });
    assert!(html.contains("href=\"/blank\"") && html.contains("type=\"file\"") && html.contains("accept=\"image/*\"") && html.contains("Places to go"));
    assert_eq!(html.matches("<button class=\"ot-sc-chip\"").count(), 2);
    assert_eq!(html.matches("<button class=\"ot-sc-card\"").count(), 1);
    assert!(html.contains("sr-only\">Ada Moss, Ben Ito"));
}

#[test]
fn it_sits_in_a_table_a_menu_and_a_row() {
    let html = page(|| table![tbody![empty!("No payments yet", colspan: 4, sm)]]);
    assert!(html.contains("<tr><td class=\"p-0\" colspan=\"4\">"));
    for (view, layout) in [
        ((|| empty!("A", mini)) as fn() -> Node, "mini"),
        (|| empty!("A", inline), "inline"),
        (|| empty!("A", compact), "compact"),
        (|| empty!("A", banner), "banner"),
        (|| empty!("A", card), "card"),
        (|| empty!("A", split), "split"),
        (|| empty!("A", left), "left"),
        (|| empty!("A", hero), "hero"),
        (|| empty!("A", full), "full"),
        (|| empty!("A"), "center"),
    ] {
        let html = page(view);
        assert!(html.contains(&format!("data-sc=\"{layout}\"")), "{layout}");
        assert!(layout == "center" || html.contains(&format!("[data-sc={layout}]")), "{layout}");
    }
}

#[test]
fn it_can_be_closed_and_the_skins_have_their_own_ground() {
    let html = page(|| {
        let open = false;
        empty!("Gone", open: open)
    });
    assert!(html.contains("data-sc-gate") && html.contains(" hidden"));
    for (view, skin) in [
        ((|| empty!("A", neon)) as fn() -> Node, "neon"),
        (|| empty!("A", aurora), "aurora"),
        (|| empty!("A", clay), "clay"),
        (|| empty!("A", crystal), "crystal"),
        (|| empty!("A", holo), "holo"),
        (|| empty!("A", terminal), "terminal"),
        (|| empty!("A", paper), "paper"),
        (|| empty!("A", metal), "metal"),
    ] {
        assert!(page(view).contains(&format!("data-sc-skin=\"{skin}\"")), "{skin}");
    }
    assert!(page(|| empty!("A", tint: "#0f766e")).contains("data-sc-hue=\"") && page(|| empty!("A", color: "#0f766e")).contains("data-sc-lit"));
}

#[test]
fn nothing_moves_on_a_page_that_was_drawn_by_the_server() {
    let html = page(|| empty!("Your cart is empty", cta: "Shop", href: "/"));
    for rule in html.split("@starting-style{").skip(1) {
        assert!(rule.len() > 1);
    }
    let css = html.split("<style>").nth(1).unwrap();
    let before = css.split("@starting-style{").next().unwrap();
    assert!(before.contains("body:has([data-o])"));
    assert!(css.contains("prefers-reduced-motion"));
    assert!(css.contains("forced-colors:active") && css.contains("@media print"));
}

#[test]
fn numbers_and_times_are_shown() {
    let html = page(|| empty!(limit, used: 48, of: 50));
    assert!(html.contains("48 of 50 used") && html.contains("--sc-bar:96%"));
    assert!(page(|| empty!(limit, used: 80, of: 0)).contains("--sc-bar:100%"));
    let html = page(|| empty!(soon, until: "3d 4h"));
    assert!(html.contains("role=\"timer\"") && html.contains("days") && html.contains("seconds"));
}

#[test]
fn ghosts_stay_without_a_picture() {
    let html = bare(&page(|| empty!("No boards yet", ghosts: "board", noart)));
    assert!(html.contains("ot-sc-ghosts") && html.contains("data-sc-behind") && !html.contains("ot-sc-art"));
    let html = bare(&page(|| empty!("No boards yet", noart)));
    assert!(!html.contains("ot-sc-lead"));
}

#[test]
fn bad_input_is_never_a_problem() {
    let html = page(|| empty!("", text: "", steps: Vec::<String>::new(), suggest: Vec::<String>::new(), term: " ", ghosts: "nothing", art: "bank", until: "sometime", retry_in: 0));
    assert!(!html.contains("<h3") && !bare(&html).contains("ot-sc-steps"));
    let long = page(|| {
        let title = "A very long title that never ends ".repeat(20);
        empty!(title: title, step: 99, steps: ["One"], used: f64::NAN)
    });
    assert!(long.contains("--sc-bar:0%"));
    assert!(page(|| empty!("<b>Bold</b> & \"quoted\"", code: "<script>")).contains("&lt;b&gt;Bold"));
}
