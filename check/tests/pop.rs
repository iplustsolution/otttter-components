#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::pop::live::{address, Ask, Deed, Done, Kind, Kit, Mood, Poke};
use otttter_components::kit::pop::row::Hold;
use otttter_components::kit::pop::words::{counts, Speech, Word};
use otttter_components::kit::tick::color::math::{parse, Rgba};
use otttter_components::kit::tick::pop_css::fill;
use otttter_components::*;
use otttter_components_check::html::{Element, Page};
use otttter_components_check::rules;

type Heard = Rc<RefCell<Vec<String>>>;

fn draw(view: fn() -> Node) -> String {
    otttter_reactivity::Scope::new().render(|| view().to_string())
}

fn page(view: fn() -> Node) -> Page {
    Page::parse(&draw(view))
}

fn panel(page: &Page) -> &Element {
    page.all().find(|(_, element)| element.attr("class").unwrap_or_default().split_whitespace().any(|name| name == "ot-po")).expect("a panel").1
}

fn ear(heard: &Heard) -> Rc<dyn Fn(String)> {
    let heard = Rc::clone(heard);
    Rc::new(move |text| heard.borrow_mut().push(text))
}

fn run(done: Done) -> Vec<Ask> {
    done.calls.into_iter().for_each(|call| call());
    done.asks
}

fn act(kit: &Kit, mood: &mut Mood, deed: Deed) -> Vec<Ask> {
    run(kit.act(mood, &deed, &Poke::default()))
}

fn say(kit: &Kit, mood: &mut Mood, text: &str) {
    run(kit.act(mood, &Deed::Type, &Poke { value: text.into(), ..Poke::default() }));
}

fn key(kit: &Kit, mood: &mut Mood, deed: Deed, key: &str) -> Vec<Ask> {
    run(kit.act(mood, &deed, &Poke { key: key.into(), ..Poke::default() }))
}

#[test]
fn a_plain_popover_opens_without_the_browser_code() {
    let page = page(|| pop!("Share", title: "Share it", "Copy the link."));
    let box_ = panel(&page);
    let id = box_.attr("id").expect("an id");
    assert_eq!((box_.attr("popover"), box_.role(), box_.attr("data-side")), (Some("auto"), "dialog", Some("bottom")));
    let button = page.all().find(|(_, element)| element.attr("popovertarget") == Some(id)).expect("a trigger").1;
    assert_eq!((button.tag.as_str(), button.attr("aria-haspopup")), ("button", Some("dialog")));
    assert_eq!(page.text(page.by_id(box_.attr("aria-labelledby").expect("a name")).expect("the title")).trim(), "Share it");
    assert!(!draw(|| pop!("Share", "Copy the link.")).contains("data-o="));
}

#[test]
fn every_place_and_word_is_drawn() {
    for (html, side, align) in [
        (draw(|| pop!("A", top, "x")), "top", None),
        (draw(|| pop!("A", left, start, "x")), "left", Some("start")),
        (draw(|| pop!("A", right, end, "x")), "right", Some("end")),
        (draw(|| pop!("A", end, "x")), "bottom", Some("end")),
        (draw(|| pop!("A", center, "x")), "bottom", None),
        (draw(|| pop!("A", auto, "x")), "auto", None),
    ] {
        let page = Page::parse(&html);
        assert_eq!((panel(&page).attr("data-side"), panel(&page).attr("data-align")), (Some(side), align));
        assert!(html.contains(&format!("[data-side={side}]")));
    }
    let marks = |html: &str| Page::parse(html).all().filter(|(_, element)| element.attr("class").unwrap_or_default().contains("ot-po-a")).count();
    assert_eq!((marks(&draw(|| pop!("A", "x"))), marks(&draw(|| pop!("A", no_arrow, "x")))), (2, 0));
    assert_eq!((marks(&draw(|| pop!(inline, "x"))), marks(&draw(|| pop!(trigger: btn!("A"), inline, "x")))), (0, 2));
}

#[test]
fn a_plain_one_ships_only_the_styles_it_needs() {
    let plain = draw(|| pop!("A", "x"));
    assert!(plain.len() < 11_500, "{}", plain.len());
    for part in [".ot-po-sum", ".ot-po-key{", ".ot-po-hole", ".ot-po-star{","data-side=left]{--po-fx:5px", "data-skin"] {
        assert!(!plain.contains(part), "{part}");
    }
}

#[test]
fn old_ways_of_writing_still_work() {
    let html = draw(|| {
        let open = state(true);
        div![
            pop!("Rename", icon: icons::pencil(), title: "Rename board", div![field!("Name"), close!("Save", primary, full)]),
            pop!("Large", xl, square, "Wide."),
            pop!("Plain", success, plain, title: "Plain", "No tint."),
            pop!(trigger: avatar!("Ada Lovelace"), title: "Ada", "Signed in."),
            pop!("Help", open: open, sm, top, title: "Step 1", p!["Bound."], close!("Got it")),
            pop!("Dark", trigger_class: "bg-stone-950", panel_class: "border-white/10 bg-stone-950 p-6", "Yours win."),
        ]
    });
    let page = Page::parse(&html);
    assert_eq!(rules::problems(&page), Vec::<String>::new());
    assert!(html.contains("data-open=\"true\"") && html.contains("bg-stone-950") && html.contains("--po-pad:1.5rem"));
    assert_eq!(html.matches("data-tint").count() - html.matches("[data-tint]").count(), 0);
}

#[test]
fn unsafe_addresses_never_reach_the_page() {
    for bad in ["javascript:alert(1)", " JavaScript:alert(1)", "java\nscript:alert(1)", "data:text/html,x", "vbscript:x", "\u{1}javascript:x", "https://", ""] {
        assert_eq!(address(bad).filter(|text| !text.is_empty()), None, "{bad:?}");
    }
    assert_eq!(address("otttter.com/a").as_deref(), Some("https://otttter.com/a"));
    assert_eq!(address("/a").as_deref(), Some("/a"));
    let html = draw(|| div![pop!("A", share: "javascript:alert(1)"), pop!("B", link: "javascript:alert(1)"), pop!("C", rows: [poprow("Go").href("javascript:alert(1)"), poprow("<b>x</b>").image("javascript:alert(1)")])]);
    assert!(!html.contains("href=\"javascript") && !html.contains("src=\"javascript") && !html.contains("<b>"));
}

#[test]
fn a_link_is_saved_only_when_it_is_allowed() {
    let heard = Heard::default();
    let kit = Kit { id: "a".into(), kind: Kind::Link, onsave: Some(ear(&heard)), ..Kit::default() };
    let mut mood = Mood::default();
    say(&kit, &mut mood, "javascript:alert(1)");
    assert_eq!(act(&kit, &mut mood, Deed::Save), [Ask::Focus("a-field".into())]);
    assert_eq!((mood.wrong, heard.borrow().len()), (1, 0));
    say(&kit, &mut mood, "otttter.com");
    act(&kit, &mut mood, Deed::Save);
    assert_eq!((mood.wrong, heard.borrow().join(",")), (0, "https://otttter.com".into()));
    act(&kit, &mut mood, Deed::Drop);
    assert_eq!(heard.borrow().last().map(String::as_str), Some(""));
}

#[test]
fn a_name_is_not_saved_empty_and_enter_closes() {
    let heard = Heard::default();
    let kit = Kit { id: "a".into(), kind: Kind::Rename, given: "Plan".into(), back: "t".into(), onsave: Some(ear(&heard)), ..Kit::default() };
    let mut mood = Mood::default();
    say(&kit, &mut mood, "   ");
    key(&kit, &mut mood, Deed::Enter, "Enter");
    assert_eq!((mood.wrong, mood.away), (1, false));
    say(&kit, &mut mood, " Moon ");
    key(&kit, &mut mood, Deed::Enter, "Enter");
    assert!(mood.away && heard.borrow().as_slice() == ["Moon"]);
    let stamp = mood.stamp;
    assert_eq!(act(&kit, &mut mood, Deed::Reborn(stamp)), [Ask::Focus("t".into())]);
    assert!(!mood.away && kit.text(&mood) == "Plan");
}

#[test]
fn stars_send_once() {
    let heard = Heard::default();
    let inner = Rc::clone(&heard);
    let kit = Kit { id: "a".into(), kind: Kind::Feedback, onsend: Some(Rc::new(move |note: PopNote| inner.borrow_mut().push(format!("{} {}", note.score, note.text)))), ..Kit::default() };
    let mut mood = Mood::default();
    act(&kit, &mut mood, Deed::Send);
    assert_eq!((heard.borrow().len(), mood.wrong), (0, 1));
    act(&kit, &mut mood, Deed::Star(9));
    say(&kit, &mut mood, "Nice");
    act(&kit, &mut mood, Deed::Send);
    act(&kit, &mut mood, Deed::Send);
    assert_eq!(heard.borrow().as_slice(), ["5 Nice"]);
}

#[test]
fn the_calculator_adds_and_survives_nonsense() {
    let kit = Kit { kind: Kind::Calc, ..Kit::default() };
    let mut mood = Mood::default();
    for sign in "12+-3=".chars() {
        act(&kit, &mut mood, Deed::Press(sign));
    }
    assert_eq!(kit.text(&mood), "9");
    act(&kit, &mut mood, Deed::Press('c'));
    for sign in "0.1+0.2=".chars() {
        act(&kit, &mut mood, Deed::Press(sign));
    }
    assert_eq!(kit.text(&mood), "0.3");
    for sign in "((/0==<<<<<<<<<<".chars() {
        act(&kit, &mut mood, Deed::Press(sign));
    }
    say(&kit, &mut mood, &"9".repeat(9_000));
    assert!(kit.text(&mood).len() <= 4_000);
    act(&kit, &mut mood, Deed::Press('='));
}

#[test]
fn a_tour_walks_forward_back_and_remembers() {
    let heard = Heard::default();
    let aims = vec![Some("one".to_string()), Some("two".into()), None];
    let kit = Kit { id: "a".into(), kind: Kind::Tour, aims, enters: Some("a-go".into()), remember: Some("welcome".into()), onclose: Some(ear(&heard)), ..Kit::default() };
    let mut mood = Mood::default();
    assert_eq!(act(&kit, &mut mood, Deed::Opened), [Ask::See("one".into()), Ask::Focus("a-go".into())]);
    assert_eq!(act(&kit, &mut mood, Deed::Turn(1)), [Ask::See("two".into())]);
    key(&kit, &mut mood, Deed::Key, "ArrowLeft");
    assert!(kit.step(&mood) == 0 && mood.back);
    act(&kit, &mut mood, Deed::Turn(-1));
    act(&kit, &mut mood, Deed::Goto(99));
    assert_eq!(kit.step(&mood), 2);
    assert_eq!(act(&kit, &mut mood, Deed::Turn(1)), [Ask::Keep("welcome".into(), "done".into())]);
    act(&kit, &mut mood, Deed::Closed);
    assert_eq!(heard.borrow().as_slice(), ["done"]);
}

#[test]
fn a_remembered_tour_stays_closed_and_an_escape_counts() {
    let shut = Rc::new(RefCell::new(0));
    let inner = Rc::clone(&shut);
    let kit = Kit { kind: Kind::Tour, aims: vec![None], remember: Some("w".into()), open: Some((true, Rc::new(move |_| *inner.borrow_mut() += 1))), ..Kit::default() };
    let mut mood = Mood::default();
    assert!(!kit.shown(&mood));
    act(&kit, &mut mood, Deed::Wake(Some("done".into())));
    assert_eq!(*shut.borrow(), 1);
    let asks = key(&kit, &mut mood, Deed::Key, "Escape");
    assert!(asks.contains(&Ask::Keep("w".into(), "skipped".into())));
}

#[test]
fn closing_says_why() {
    let heard = Heard::default();
    let kit = Kit { onclose: Some(ear(&heard)), back: "t".into(), ..Kit::default() };
    let mut mood = Mood::default();
    for (deed, why) in [(None, "outside"), (Some(Deed::Quit("button")), "button"), (Some(Deed::Yes), "yes"), (Some(Deed::No), "no"), (Some(Deed::Row("x".into())), "picked")] {
        act(&kit, &mut mood, Deed::Opened);
        if let Some(deed) = deed {
            act(&kit, &mut mood, deed);
        }
        act(&kit, &mut mood, Deed::Closed);
        act(&kit, &mut mood, Deed::Closed);
        assert_eq!(heard.borrow_mut().pop().as_deref(), Some(why));
        assert!(heard.borrow().is_empty());
    }
    act(&kit, &mut mood, Deed::Opened);
    assert_eq!(key(&kit, &mut mood, Deed::Key, "Escape"), [Ask::Focus("t".into())]);
    act(&kit, &mut mood, Deed::Closed);
    assert_eq!(heard.borrow().as_slice(), ["escape"]);
}

#[test]
fn filters_and_columns_keep_the_order_of_the_app() {
    let heard = Heard::default();
    let inner = Rc::clone(&heard);
    let kit = Kit { id: "a".into(), kind: Kind::Filter, options: ["A", "B", "C"].map(String::from).to_vec(), onfilter: Some(Rc::new(move |all: Vec<String>| inner.borrow_mut().push(all.join("")))), ..Kit::default() };
    let mut mood = Mood::default();
    for name in ["C", "A", "B", "B"] {
        act(&kit, &mut mood, Deed::Tick(name.into()));
    }
    act(&kit, &mut mood, Deed::Apply);
    assert_eq!(heard.borrow_mut().pop().as_deref(), Some("AC"));
    let kit = Kit { kind: Kind::Columns, chosen: kit.options.clone(), ..kit };
    let mut mood = Mood::default();
    assert_eq!(act(&kit, &mut mood, Deed::Shift(2, -1)), [Ask::Focus("a-up-1".into())]);
    assert_eq!(heard.borrow_mut().pop().as_deref(), Some("ACB"));
    assert!(act(&kit, &mut mood, Deed::Shift(0, -1)).is_empty() && act(&kit, &mut mood, Deed::Shift(9, 1)).is_empty());
    act(&kit, &mut mood, Deed::Reset);
    assert_eq!(kit.order(&mood).join(""), "ABC");
}

#[test]
fn rows_hold_their_value_until_the_app_gives_another() {
    let holds = |now: f64| vec![("Sound".to_string(), Some(Hold::Slide(now, 0.0, 100.0)), None), ("Guests".into(), Some(Hold::Count(1.0, 1.0, 2.0)), None)];
    let kit = Kit { holds: holds(40.0), ..Kit::default() };
    let mut mood = Mood::default();
    run(kit.act(&mut mood, &Deed::Slide("Sound".into()), &Poke { value: "900".into(), ..Poke::default() }));
    assert_eq!(kit.held(&mood, "Sound"), Some(Hold::Slide(100.0, 0.0, 100.0)));
    act(&kit, &mut mood, Deed::Count("Guests".into(), 5));
    act(&kit, &mut mood, Deed::Count("Guests".into(), 1));
    assert_eq!(kit.held(&mood, "Guests"), Some(Hold::Count(2.0, 1.0, 2.0)));
    let kit = Kit { holds: holds(10.0), ..Kit::default() };
    assert_eq!(kit.held(&mood, "Sound"), Some(Hold::Slide(10.0, 0.0, 100.0)));
    assert_eq!(poprow("x").slide(f64::NAN, 5, 1).hold, Some(Hold::Slide(1.0, 1.0, 5.0)));
}

#[test]
fn a_page_opens_from_its_row_and_comes_back_to_it() {
    let kit = Kit { id: "a".into(), ..Kit::default() };
    let mut mood = Mood::default();
    assert_eq!(act(&kit, &mut mood, Deed::Page(Some("wifi".into()))), [Ask::Focus("a-back".into())]);
    assert_eq!(act(&kit, &mut mood, Deed::Page(None)), [Ask::Focus("a-to-wifi".into())]);
    assert!(mood.back && mood.page.is_none());
    let html = draw(|| pop!("A", id: "a", rows: [poprow("Wi-Fi").page("wifi")], pages: [poppage("wifi", "Wi-Fi").rows([poprow("Home")])]));
    assert!(html.contains("id=\"a-to-wifi\"") && !html.contains("Home"));
}

#[test]
fn a_modal_one_keeps_the_keyboard() {
    let page = page(|| pop!("Invite", id: "m", modal, title: "Invite", yes: "Send", no: "Cancel", "Three people."));
    let box_ = panel(&page);
    assert_eq!(box_.attr("aria-modal"), Some("true"));
    let inside = &page.elements[page.by_id("m-in").expect("the inside")];
    assert!(inside.has("autofocus") && page.by_id("m-last").is_some());
    assert_eq!(page.all().filter(|(_, element)| element.tag == "span" && element.attr("tabindex") == Some("0")).count(), 2);
}

#[test]
fn a_nested_one_gives_the_focus_back_to_its_button() {
    let html = draw(|| pop!("Outer", id: "o", pop!("Inner", id: "i", "Deep.")));
    let page = Page::parse(&html);
    let outer = &page.elements[page.by_id("o").expect("outer")];
    let inner = &page.elements[page.by_id("i").expect("inner")];
    assert!(outer.has("autofocus") && inner.has("popover"));
    assert_eq!(rules::problems(&page), Vec::<String>::new());
}

#[test]
fn a_tour_target_is_an_id_and_nothing_else() {
    assert_eq!(popstep("#new", "x").aim(), Some("new"));
    for bad in ["", "a\"]{}", "a b", "x</style>"] {
        assert_eq!(popstep(bad, "x").aim(), None, "{bad}");
    }
    let html = draw(|| pop!("A", width: "1px}</style><script>", height: "40rem", steps: [popstep("x</style><script>", "One")]));
    assert!(!html.contains("<script>") && html.contains("--po-tall:40rem"));
}

#[test]
fn every_tongue_has_every_word() {
    let all = counts();
    assert!(all.len() == 16 && all.iter().all(|(_, many)| *many == all[0].1), "{all:?}");
    let say = |lang: &str| Speech { lang: Some(lang.into()), own: [("copy", "Take it")].into() };
    assert_eq!((say("de-AT").say(Word::Next), say("xx").say(Word::Next), say("es").say(Word::Copy)), ("Weiter".into(), "Next".into(), "Take it".into()));
    assert_eq!(say("en").count(Word::Step, 2, 4), "2 of 4");
}

#[test]
fn colors_can_be_read_on_every_panel() {
    let read = |text: &str| parse(text).expect("a color");
    let mix = |one: Rgba, two: Rgba, share: f64| {
        let (one, two) = (one.oklab(), two.oklab());
        let part = |one: f64, two: f64| two + (one - two) * share;
        let (l, a, b) = (part(one.0, two.0), part(one.1, two.1), part(one.2, two.2));
        Rgba::from_oklch(l, a.hypot(b), b.atan2(a).to_degrees())
    };
    let (white, black) = (read("#ffffff"), read("#000000"));
    for color in Color::ALL {
        let name = hue(color);
        if name == "ink" {
            continue;
        }
        let full = read(hex(name));
        let solid = mix(full, black, f64::from(fill(name)) / 100.0);
        assert!(white.contrast(solid) >= 4.5, "{name}: {:.2} on its button", white.contrast(solid));
        for (paper, ink) in [("#ffffff", "#1c1917"), ("#211e1c", "#ffffff")] {
            let panel = mix(full, read(paper), 0.06);
            let deep = mix(full, read(ink), 0.6);
            let tint = panel.mix(full, 0.13);
            assert!(deep.contrast(tint) >= 4.5, "{name} on {paper}: {:.2}", deep.contrast(tint));
        }
    }
}
