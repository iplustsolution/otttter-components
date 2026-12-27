#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::card::art::{art, ARTS};
use otttter_components::kit::card::rich::{Deed, Kit};
use otttter_components::kit::entry::teller;
use otttter_components::kit::many::lister;
use otttter_components::kit::tick::{Act, Deeds, Engine, Kid, Mind, Part, Press};
use otttter_components::kit::Cards;
use otttter_components::{badge, btn, card, carditem, cards, icons, item, CardItem};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains("SPRING") && !css.contains(" OUT") && !css.contains("RING"));
    }
    assert!(!page.contains(" style="), "{page}");
    page
}

const PICS: [&str; 3] = ["/a.jpg", "/b.jpg", "/c.jpg"];

#[test]
fn plain_stays_plain() {
    let plain = page(|| card!(title: "Pro plan", text: "For growing teams"));
    assert!(plain.starts_with("<article class=\"ot-cd group/card relative"));
    for heavy in ["<style", "data-", "<input", "--cd-", "id="] {
        assert!(!plain.contains(heavy), "{heavy} in {plain}");
    }
    assert!(plain.contains("<h3"));
    let one = page(|| card!(title: "A", class: "p-0 w-80", body_class: "p-8", id: "me", p!["Inside"], footer: "Foot", aside: "Side", level: 2, icon: icons::star()));
    assert!(one.contains("id=\"me\"") && one.contains("w-80") && one.contains("p-8") && one.contains("<h2") && one.contains("Inside") && one.contains("Foot") && one.contains("Side"));
    assert!(!one.contains("overflow-hidden"));
    assert!(page(|| card!(class: "bg-red-500", p!["Only children"])).contains("bg-red-500"));
}

#[test]
fn links_and_presses() {
    let link = page(|| card!(title: "Read", text: "More", href: "/read", "target": "_blank", hover, actions: btn!("Buy")));
    assert!(link.starts_with("<article"));
    assert!(link.contains("href=\"/read\"") && link.contains("target=\"_blank\"") && link.contains("data-cd-go"));
    assert!(!link.split("<a ").nth(1).unwrap().split("</a>").next().unwrap().contains("<button"));
    let whole = page(|| card!(href: "/read", p!["No title"]));
    assert!(whole.starts_with("<a "));
    let press = page(|| card!(title: "Pick me", onclick: || hear("click")));
    assert!(press.contains("<button") && press.contains("type=\"button\""));
    assert!(page(|| card!(title: "Off", href: "/no", disabled)).contains("inert"));
}

#[test]
fn everything_draws() {
    page(|| {
        let liked = state(true);
        let saved = state(false);
        let turned = state(true);
        let choice = state(String::from("Team"));
        let at = state(30.0);
        div![
            card!(title: "Hill house", image: "/a.jpg", alt: "A house", like: liked, save: saved, likes: 1284, price: "$240", was: "$300", per: "night", rating: 4.9, reviews: 212, badge: "Guest favourite", meta: ["2 beds", "Lake"]),
            card!(title: "Lake house", images: PICS, alts: ["One", "Two", "Three"], save, href: "/lake", ratio: "20:19"),
            card!(title: "Compare", compare: ["/a.jpg", "/b.jpg"], labels: ["Old", "New"], bind: at),
            card!(title: "Compare alone", compare: ["/a.jpg", "/b.jpg"], cut: 20),
            card!(title: "Menu", text: "Three things", menu: vec![item!("Edit"), item!("Delete")]),
            card!(title: "Turn", back: p!["Behind"], bind: turned),
            card!(title: "Turn on hover", back: p!["Behind"], flip_hover),
            card!(title: "Team", pick: choice, name: "plan"),
            card!(title: "Solo", bind: choice, pick, name: "plan"),
            card!(title: "Chosen", select, bind: liked),
            card!(title: "More", more: p!["Hidden"], more_text: "Read more"),
            card!(title: "Folds", collapse, text: "Body", footer: "Foot"),
            card!(title: "Gone", dismiss, undo, onclose: || hear("gone")),
            card!(title: "Gone for good", dismiss, onclose: || hear("gone")),
            card!(title: "Opens", modal, image: "/a.jpg", alt: "Hills", more: p!["Everything"]),
            card!(title: "Swipe", swipe: btn!("Archive")),
            card!(title: "Locked", locked: btn!("Unlock"), text: "Secret text"),
            card!(title: "Tilts", tilt, glare, spotlight, halo, href: "/tilt", art: "mesh"),
            card!(title: "Magnet", magnetic, text: "Select this text"),
            card!(title: "Notch", notch, href: "/notch", image: "/a.jpg", alt: "", cover),
            card!(title: "Notch down", notch, action: btn!("Go"), corner: "bottom-left"),
            card!(title: "Fold", fold), card!(title: "Ticket", stub: badge!("A12")), card!(title: "Paper", stack), card!(title: "Folder", tab: "Files"),
            card!(title: "Window", window, address: "otttter.dev"), card!(title: "Phone", phone), card!(title: "Photo", polaroid, image: "/a.jpg", alt: "Us"),
            card!(title: "Clip", video: "/v.mp4", image: "/a.jpg", alt: "Clip", hover_image: "/b.jpg", caption: "By us", overlay: btn!("Look"), duotone, parallax, zoom),
        ]
    });
    page(|| {
        div![
            card!(title: "All", eyebrow: "News", text: "Text", lines: 9, author: "Maya Chen", meta: ["2 May"], tags: ["rust", "wasm"], list: ["One", "Two"], facts: [("Size", "2 MB")], sections: [("Why", "Because")], progress: 62, code: "cargo run", shortcut: "K", status: "online", edge: "left", bar, drag, ribbon: "New", flash: "1", busy, error: "Failed"),
            card!(title: "Quote", quote: "It just works", by: "Sam", number: 1, enter: "blur", view, position: "20% 30%", image: "/a.jpg", alt: ""),
            card!(loading, image: "/a.jpg"), card!(title: "Done", done), card!(title: "Nothing", empty),
            card!(title: "Neon", neon, cyan), card!(title: "Aurora", aurora), card!(title: "Clay", clay), card!(title: "Crystal", crystal), card!(title: "Holo", holo), card!(title: "Terminal", terminal),
            card!(title: "Sketch", sketch), card!(title: "Metal", metal), card!(title: "Paper", paper), card!(title: "Noise", noise), card!(title: "Grid", grid), card!(title: "Dots", dots),
            card!(title: "Rim", rim), card!(title: "Beam", beam), card!(title: "Draw", draw), card!(title: "Shine", shine, shimmer), card!(title: "Lift", lift, press),
        ]
    });
}

#[test]
fn kinds_set_defaults() {
    for kind in ["product", "article", "event", "place", "job", "recipe", "course", "song", "file", "link", "notification", "integration", "plan", "task", "other"] {
        thread_local!(static KIND: RefCell<&'static str> = const { RefCell::new("") });
        KIND.with(|now| *now.borrow_mut() = kind);
        page(|| card!(title: "One", kind: KIND.with(|now| *now.borrow()), image: "/a.jpg", alt: "One"));
    }
}

#[test]
fn drawings() {
    for kind in ARTS {
        let one = art(kind, "seed", None);
        assert_eq!(one, art(kind, "seed", None));
        assert!(one.starts_with("<svg") && one.contains("aria-hidden"), "{kind}");
    }
}

#[test]
fn sets_draw() {
    let shapes = page(|| {
        div![
            cards!([("One", "First"), ("Two", "Second")], label: "Things"),
            cards!([("One", "First", "/a.jpg")], tilt, glare, highlight, focus, stagger, min: 240, cols: 3),
            cards!([carditem("Wide").art("mesh").span(2).rows(2), CardItem::from("Small")], bento, cover),
            cards!(card!(title: "A"), card!(title: "B", text: "Text", footer: "Foot")),
            cards!([("One", "First")], masonry), cards!([("One", "First")], rail, label: "Row"), cards!([("One", "First")], fan), cards!([("One", "First")], coverflow, label: "Flow"),
            cards!([("One", "First")], marquee, seconds: 20, backwards), cards!([("One", "First", "/a.jpg"), ("Two", "Second", "/b.jpg")], accordion, open: 1), cards!([("One", "First")], pile), cards!([("One", "First")], list),
        ]
    });
    assert!(shapes.contains("data-cd-lined"));
    page(|| {
        let many = state(vec![String::from("One")]);
        let one = state(String::from("Two"));
        let at = state(0usize);
        let tab = state(String::from("Work"));
        div![
            cards!(["One", "Two"], bind: many), cards!(["One", "Two"], pick, bind: one), cards!(["One", "Two"], select, name: "pets"),
            cards!([("One", "First"), ("Two", "Second"), ("Three", "Third")], stack, bind: at, vote, yes: hear, no: hear),
            cards!(card!(title: "A"), card!(title: "B"), stack, loop, label: "Deck"),
            cards!([carditem("One").group("Work"), carditem("Two").group("Home")], filter, bind: tab),
            cards!(card!(title: "A"), card!(title: "B"), filter: ["Work"], groups: ["Work", "Home, Work"], keys: ["a", "b"]),
            cards!([("One", "First"), ("Two", "Second")], sortable, change: |all| hear(all.len())),
            cards!([carditem("One").group("Work"), carditem("Two").group("Home")], sortable, filter, bind: many),
        ]
    });
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Vec<String>,
}

impl Hand {
    fn new(words: &[&'static str], names: &[(&str, &str)], now: &[&str]) -> Hand {
        let mut p = Cards::<()>::default();
        words.iter().for_each(|word| if *word == "loop" { p.look.words.push("loop") } else { p.look.set_in(word, Cards::<()>::WORDS) });
        p.items = Some(names.iter().map(|(name, group)| carditem(*name).group(*group)).collect::<Vec<_>>().into());
        p.change = Some(lister(|all: Vec<String>| hear(all.join(","))));
        p.yes = Some(teller(|key| hear(format!("+{key}"))));
        p.no = Some(teller(|key| hear(format!("-{key}"))));
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now: now.iter().map(|one| one.to_string()).collect() }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Vec<String>> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Card(deed), &press);
        if let Some(new) = deeds.value.take() {
            self.now = new;
        }
        deeds.calls.drain(..).for_each(|call| call());
        deeds
    }

    fn key(&mut self, deed: Deed, key: &str) {
        self.with(deed, Press { key: key.into(), ..Press::default() });
    }

    fn drag(&mut self, by: f64) {
        self.with(Deed::Hold, Press { page: (200.0, 0.0), ..Press::default() });
        self.with(Deed::Move, Press { page: (200.0 + by, 0.0), buttons: 1, ..Press::default() });
        self.with(Deed::Release, Press::default());
    }
}

const THREE: [(&str, &str); 3] = [("One", "Work"), ("Two", "Home"), ("Three", "Work")];

#[test]
fn deck_moves() {
    let mut deck = Hand::new(&["stack", "vote"], &THREE, &[]);
    deck.drag(40.0);
    assert_eq!(deck.kit.spot(&deck.now), 0);
    deck.drag(140.0);
    deck.drag(-140.0);
    assert_eq!((deck.kit.spot(&deck.now), heard().join(" ").as_str()), (2, "+One -Two"));
    deck.key(Deed::Key, "ArrowUp");
    assert_eq!(deck.kit.spot(&deck.now), 1);
    deck.key(Deed::Key, "ArrowRight");
    deck.with(Deed::Go(true), Press::default());
    deck.with(Deed::Go(true), Press::default());
    assert_eq!(deck.kit.spot(&deck.now), 3);
    deck.with(Deed::Again, Press::default());
    assert_eq!(deck.kit.spot(&deck.now), 0);
    deck.with(Deed::Back, Press::default());
    assert_eq!(deck.kit.spot(&deck.now), 0);
    let mut round = Hand::new(&["stack", "loop"], &THREE, &["2"]);
    round.key(Deed::Key, "ArrowRight");
    assert_eq!(round.now, ["0"]);
    round.key(Deed::Key, "ArrowLeft");
    assert_eq!(round.now, ["2"]);
    heard();
}

fn marked(part: &Part<()>, name: &str) -> bool {
    part.attrs.iter().any(|(one, _)| *one == name) || part.kids.iter().any(|kid| matches!(kid, Kid::Part(kid) if marked(kid, name)))
}

#[test]
fn a_press_already_catches_a_quick_flick() {
    let mut deck = Hand::new(&["stack", "vote"], &THREE, &[]);
    let drawn = |deck: &Hand| marked(&deck.kit.draw(&deck.mind, &deck.now, Kit::new(Cards::<()>::default(), "o2").1), "data-press");
    assert!(!drawn(&deck));
    deck.with(Deed::Hold, Press::default());
    assert!(drawn(&deck));
    deck.with(Deed::Release, Press::default());
    assert!(!drawn(&deck));
}

#[test]
fn sorting_and_tabs() {
    let mut set = Hand::new(&["sortable", "filter"], &THREE, &[]);
    assert_eq!(set.kit.order(&set.now), ["One", "Two", "Three"]);
    set.with(Deed::Grab("One".into()), Press::default());
    set.with(Deed::Over("Three".into()), Press { buttons: 1, ..Press::default() });
    set.with(Deed::Drop, Press::default());
    set.with(Deed::Lift("One".into()), Press::default());
    assert_eq!(set.mind.card.lifted, None);
    assert_eq!(set.now, ["Two", "Three", "One"]);
    set.key(Deed::Shift("One".into()), "Home");
    assert_eq!(set.now, ["One", "Two", "Three"]);
    set.with(Deed::Tab("Work".into()), Press::default());
    set.key(Deed::Shift("One".into()), "ArrowRight");
    assert_eq!(set.now, ["Two", "Three", "One"]);
    set.with(Deed::Lift("Two".into()), Press::default());
    set.with(Deed::Place("One".into()), Press::default());
    assert_eq!(set.now, ["Three", "One", "Two"]);
    assert_eq!(heard().len(), 4);
    let mut tabs = Hand::new(&["filter"], &THREE, &[]);
    tabs.with(Deed::Tab("Home".into()), Press::default());
    assert_eq!(tabs.now, ["Home"]);
}
