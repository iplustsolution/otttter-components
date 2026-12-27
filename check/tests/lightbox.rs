#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::gallery::live::Deed as Look;
use otttter_components::kit::film::{Deed as Playing, Tap, Want};
use otttter_components::kit::gallery::{likes, opens};
use otttter_components::kit::lightbox::live::{address, visited, whole};
use otttter_components::kit::lightbox::{BoxItems, BoxKind, Deed, Kit, Shown, Wish};
use otttter_components::kit::sect::runner;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use otttter_components::kit::Lightbox;
use otttter_components::{boxitem, btn, lightbox, pictured, BoxItem};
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
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        for token in ["ROOT", "BOX", "SPRING", "OPEN", "<div>", "<h2>"] {
            assert!(!css.contains(token), "{token} left over");
        }
    }
    assert!(!page.contains(" style=\""));
    page
}

fn bare(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style>") {
        out += before;
        rest = after.split_once("</style>").map_or("", |(_, rest)| rest);
    }
    out + rest
}

fn trip() -> Vec<BoxItem> {
    vec![
        boxitem("/a.jpg").title("Lake").size(1600, 900),
        boxitem("/film.mp4").title("Film").poster("/film.jpg"),
        boxitem("/c.jpg").title("Town").size(800, 1200),
        boxitem("").spin(["/s1.jpg", "/s2.jpg", "/s3.jpg", "/s4.jpg"]).title("Mug"),
    ]
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Shown,
    asked: Option<Wish>,
    wants: Vec<Want>,
    focus: Option<String>,
}

impl Hand {
    fn new(words: &[&'static str], items: Vec<BoxItem>, set: impl FnOnce(&mut Lightbox<()>)) -> Hand {
        let mut p = Lightbox::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Lightbox::<()>::WORDS));
        p.items = Some(BoxItems(items));
        p.screen = Some((1200.0, 800.0));
        p.onopen = Some(opens(|at| hear(format!("open {at}"))));
        p.onchange = Some(opens(|at| hear(format!("at {at}"))));
        p.onclose = Some(runner(|| hear("close")));
        p.onlike = Some(likes(|key, on| hear(format!("like {key} {on}"))));
        set(&mut p);
        Hand { kit: Kit::new(p, "u1").0, mind: Mind::default(), now: Shown::default(), asked: None, wants: Vec::new(), focus: None }
    }

    fn act(&mut self, act: Act, press: &Press) -> Vec<(u32, Act)> {
        let Deeds { value, calls, later, ask, focus, .. } = self.kit.act(&mut self.mind, &self.now, &act, press);
        self.now = value.unwrap_or_else(|| self.now.clone());
        (self.asked, self.wants) = match ask {
            Some(Ask::Box(wish)) => (Some(wish), Vec::new()),
            Some(Ask::Film(reel)) => (None, reel.wants),
            _ => (None, Vec::new()),
        };
        self.focus = focus;
        calls.into_iter().for_each(|call| call());
        later
    }

    fn does(&mut self, deed: Deed) -> Vec<(u32, Act)> {
        self.act(Act::Box(deed), &Press::default())
    }

    fn looks(&mut self, deed: Look) -> Vec<(u32, Act)> {
        self.act(Act::Gallery(deed), &Press::default())
    }

    fn plays(&mut self, deed: Playing, tap: Tap) {
        self.act(Act::Film(deed), &Press { key: tap.key.clone(), tap: Some(Box::new(tap)), ..Press::default() });
    }

    fn waits(&self) -> bool {
        self.kit.waits(&self.mind, &self.now)
    }

    fn key(&mut self, key: &str) {
        self.act(Act::Box(Deed::Key(true)), &Press { key: key.into(), ..Press::default() });
    }

    fn open(&mut self, at: usize) {
        self.does(Deed::Open(at));
        self.does(Deed::Toggled);
    }

    fn draw(&self) -> String {
        fn text(part: &Part<()>, out: &mut String) {
            out.push_str(&format!("<{}", part.tag));
            part.attrs.iter().for_each(|(name, value)| out.push_str(&format!(" {name}=\"{value}\"")));
            out.push('>');
            for kid in &part.kids {
                match kid {
                    otttter_components::kit::tick::Kid::Text(words) => out.push_str(words),
                    otttter_components::kit::tick::Kid::Part(kid) => text(kid, out),
                    _ => {}
                }
            }
            out.push_str(&format!("</{}>", part.tag));
        }
        let mut out = String::new();
        text(&self.kit.draw(&self.mind, &self.now, Slots { kids: Vec::new(), reveal: None, panels: Vec::new() }), &mut out);
        bare(&out)
    }
}

#[test]
fn a_plain_one_has_no_state_and_no_sheet() {
    let html = page(|| lightbox!("/lake.jpg", caption: "Lake", class: "w-40", wide));
    assert!(!html.contains("<style>") && !html.contains("ot-lb"));
    assert!(html.contains("popover=\"auto\"") && html.contains("popovertargetaction=\"hide\"") && html.contains("aspect-video"));
    assert!(html.contains("aria-label=\"Open Lake\""));
    let html = page(|| lightbox!("/lake.jpg", full: "/big.jpg", alt: "A lake", trigger: btn!("Look")));
    assert!(html.contains("/big.jpg") && !html.contains("cursor-zoom-in") && html.contains("Look"));
}

#[test]
fn every_kind_is_known_by_its_address() {
    for (address, kind) in [
        ("/a.jpg", BoxKind::Picture),
        ("/a.mp4?x=1.jpg", BoxKind::Video),
        ("/a.M4A", BoxKind::Sound),
        ("/terms.pdf#2", BoxKind::Pdf),
        ("https://www.youtube.com/watch?v=abc_-1&t=3", BoxKind::Web),
        ("https://vimeo.com/123", BoxKind::Web),
        ("https://cdn.example.com/v1/photo", BoxKind::Picture),
    ] {
        assert_eq!(BoxKind::of(address), kind, "{address}");
    }
    assert_eq!(BoxItem::from(("/a.jpg", "Lake")).says(), "Lake");
    assert_eq!(BoxItem::from(pictured("/a.jpg").video("/a.mp4")).kind, BoxKind::Video);
}

#[test]
fn an_item_comes_back_whole_after_packing() {
    let item = boxitem("/a.jpg").title("Lake\nBled").text("Dawn").size(1600, 900).tag("water").fact("Camera", "X100").price("$3").cta("Buy").href("/buy").deep("/huge.jpg").names("Old", "New").focus(20, 30);
    assert_eq!(BoxItem::unpack(&item.pack()), item);
    let spin = boxitem("").spin(["/1.jpg", "/2.jpg"]);
    assert_eq!(BoxItem::unpack(&spin.pack()), spin);
}

#[test]
fn it_opens_moves_and_closes_and_says_so() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.open(0);
    assert!(hand.now.open);
    hand.key("ArrowRight");
    assert_eq!(hand.now.at, 1);
    hand.key("End");
    assert_eq!(hand.now.at, 3);
    hand.key("Escape");
    assert!(!hand.now.open);
    hand.does(Deed::Toggled);
    assert!(!hand.now.open && !hand.mind.boxed.popped);
    assert_eq!(heard(), ["open 0", "at 1", "at 3", "close"]);
}

#[test]
fn the_browser_may_open_and_close_it_alone() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.does(Deed::Toggled);
    assert!(hand.now.open);
    hand.does(Deed::Toggled);
    assert!(!hand.now.open);
    assert_eq!(heard(), ["open 0", "close"]);
    hand.act(Act::Box(Deed::Corner), &Press::default());
    assert!(!hand.now.open, "a late event while it shuts must not open it again");
}

#[test]
fn an_app_opened_one_is_a_layer_and_gives_the_focus_back() {
    let mut hand = Hand::new(&[], trip(), |p| p.focus_back = Some("buy".into()));
    hand.now.open = true;
    let html = hand.draw();
    assert!(html.contains("data-app") && !html.contains("popover=\""));
    hand.does(Deed::Arrived);
    assert_eq!(hand.focus.as_deref(), Some("lightbox-u1-stage"));
    hand.does(Deed::Shut);
    assert_eq!(hand.focus.as_deref(), Some("buy"));
    heard();
}

#[test]
fn only_pictures_zoom() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.open(0);
    hand.looks(Look::Zoom(1));
    assert!(hand.mind.gallery.seen.near());
    hand.key("0");
    assert!(!hand.mind.gallery.seen.near());
    hand.key("ArrowRight");
    hand.looks(Look::Zoom(1));
    assert!(!hand.mind.gallery.seen.near());
    assert!(!hand.kit.tools(1).contains(&"zoom") && hand.kit.tools(0).contains(&"zoom"));
    heard();
}

#[test]
fn a_video_is_there_only_while_it_shows() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    assert!(!hand.draw().contains("<video"));
    hand.open(1);
    assert_eq!(hand.draw().matches("<video").count(), 1);
    hand.key("ArrowRight");
    assert!(!hand.draw().contains("<video"));
    hand.key("ArrowLeft");
    hand.does(Deed::Shut);
    assert!(!hand.draw().contains("<video"));
    heard();
}

#[test]
fn a_video_has_our_player_and_starts_by_itself() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.open(0);
    assert!(!hand.waits() && hand.mind.film.is_none() && !hand.draw().contains("ot-vp"));
    hand.key("ArrowRight");
    assert!(hand.waits());
    hand.plays(Playing::Wake, Tap::default());
    assert!(!hand.waits() && hand.wants.contains(&Want::Play));
    hand.plays(Playing::Wake, Tap::default());
    assert!(hand.wants.is_empty());
    let html = hand.draw();
    assert!(html.contains("ot-vp-bar") && html.contains("ot-vp-hop") && !html.contains(" controls") && !html.contains("Theater"));
    hand.plays(Playing::Key, Tap { key: "ArrowRight".into(), time: 2.0, length: 8.0, ..Tap::default() });
    assert!(hand.now.at == 1 && hand.wants.iter().any(|want| matches!(want, Want::Seek(_))));
    hand.plays(Playing::Key, Tap { key: "m".into(), ..Tap::default() });
    assert!(hand.wants.contains(&Want::Mute(true)));
    hand.plays(Playing::Panel("main"), Tap::default());
    hand.plays(Playing::Key, Tap { key: "Escape".into(), ..Tap::default() });
    assert!(hand.now.open);
    hand.plays(Playing::Key, Tap { key: "Escape".into(), ..Tap::default() });
    assert!(!hand.now.open && hand.mind.film.is_none());
    heard();
}

#[test]
fn a_video_that_ends_moves_a_slideshow_on() {
    let mut hand = Hand::new(&["autoplay"], trip(), |_| {});
    hand.open(1);
    hand.plays(Playing::Wake, Tap::default());
    hand.plays(Playing::Finish, Tap::default());
    assert_eq!(hand.now.at, 2);
    let mut hand = Hand::new(&["story"], vec![boxitem("/a.mp4"), boxitem("/b.mp4")], |_| {});
    hand.open(0);
    assert!(hand.draw().contains("data-style=\"minimal\""));
    let first = hand.mind.film.clone();
    hand.plays(Playing::Finish, Tap::default());
    assert!(hand.now.at == 1 && hand.mind.film.is_some() && hand.mind.film != first);
    hand.plays(Playing::Finish, Tap::default());
    assert!(!hand.now.open);
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.open(1);
    hand.plays(Playing::Finish, Tap::default());
    assert!(hand.now.at == 1 && hand.draw().contains("data-phase=\"over\""));
    heard();
}

#[test]
fn a_sound_is_a_card_with_our_player() {
    let song = || vec![boxitem("/note.mp3").title("Voice note").author("Ada").poster("/ada.jpg")];
    let mut hand = Hand::new(&[], song(), |_| {});
    assert!(!hand.draw().contains("<audio"));
    hand.open(0);
    let html = hand.draw();
    assert_eq!(html.matches("Voice note</b>").count(), 1);
    for part in ["ot-lb-cover", "<audio", "ot-vp-range", "Speed 1×", "aria-label=\"Volume\"", "Ada"] {
        assert!(html.contains(part), "{part}");
    }
    assert!(!html.contains(" controls"));
    hand.plays(Playing::Rested, Tap::default());
    assert!(hand.draw().contains("data-still"));
    let mut hand = Hand::new(&["mini"], vec![boxitem("/a.mp4")], |_| {});
    hand.open(0);
    let html = hand.draw();
    assert!(html.contains("rounded-none") && html.contains("data-style=\"minimal\"") && !html.contains("ot-vp-hop"));
    heard();
}

#[test]
fn before_webassembly_an_open_video_has_the_browser_controls() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.now = Shown { open: true, at: 1, ..Shown::default() };
    assert!(hand.waits() && hand.draw().contains(" controls"));
    hand.plays(Playing::Wake, Tap::default());
    assert!(!hand.draw().contains(" controls"));
    heard();
}

#[test]
fn a_spin_turns_by_hand_and_by_key() {
    let mut hand = Hand::new(&[], trip(), |_| {});
    hand.open(3);
    let press = |x: f64, buttons: u16| Press { page: (x, 10.0), buttons: buttons as _, ..Press::default() };
    hand.act(Act::Box(Deed::Spin("down")), &press(100.0, 1));
    hand.act(Act::Box(Deed::Spin("move")), &press(230.0, 1));
    assert_eq!(hand.mind.boxed.turn, 1);
    hand.act(Act::Box(Deed::Spin("move")), &press(500.0, 0));
    assert_eq!(hand.mind.boxed.turn, 1, "a lost press must not keep turning");
    hand.act(Act::Box(Deed::Spin("key")), &Press { key: "ArrowLeft".into(), ..Press::default() });
    assert_eq!(hand.mind.boxed.turn, 0);
    assert_eq!(hand.now.at, 3);
    heard();
}

#[test]
fn likes_copies_and_shares() {
    let mut hand = Hand::new(&["like", "share", "copy", "fullscreen"], vec![boxitem("/a.jpg").id("a").title("Lake").link("/lake")], |_| {});
    hand.open(0);
    hand.key("l");
    assert_eq!(hand.now.liked, ["a"]);
    hand.does(Deed::Copy);
    assert_eq!(hand.asked, Some(Wish::Copy("/lake".into())));
    hand.does(Deed::Share);
    assert_eq!(hand.asked, Some(Wish::Share("Lake".into(), "/lake".into())));
    hand.does(Deed::Full);
    assert_eq!(hand.asked, Some(Wish::Full("lightbox-u1-hall".into(), true)));
    let later = hand.does(Deed::Told("Link copied"));
    assert!(hand.draw().contains("Link copied"));
    for (_, act) in later {
        hand.act(act, &Press::default());
    }
    assert!(!hand.draw().contains("ot-lb-say"));
    assert_eq!(heard(), ["open 0", "like a true"]);
}

#[test]
fn a_story_ends_by_closing() {
    let mut hand = Hand::new(&["story"], vec![boxitem("/a.jpg"), boxitem("/b.jpg")], |_| {});
    hand.open(0);
    hand.looks(Look::Next);
    assert_eq!((hand.now.open, hand.now.at), (true, 1));
    hand.looks(Look::Next);
    assert!(!hand.now.open);
    heard();
}

#[test]
fn a_tapped_story_goes_on_playing() {
    let mut hand = Hand::new(&["story"], vec![boxitem("/a.jpg"), boxitem("/b.jpg")], |_| {});
    let tap = |x: f64| Press { page: (x, 300.0), ..Press::default() };
    hand.open(0);
    hand.does(Deed::Corner);
    assert!(hand.kit.playing(&hand.now, &hand.mind.gallery));
    hand.act(Act::Gallery(Look::Tap), &tap(700.0));
    assert_eq!(hand.now.at, 1);
    assert!(hand.kit.playing(&hand.now, &hand.mind.gallery));
    hand.act(Act::Gallery(Look::Tap), &tap(380.0));
    assert_eq!(hand.now.at, 0);
    hand.act(Act::Gallery(Look::Tap), &tap(700.0));
    hand.act(Act::Gallery(Look::Tap), &tap(700.0));
    assert!(!hand.now.open);
    heard();
}

#[test]
fn the_address_follows() {
    let mut now = Shown::default();
    assert!(visited(&mut now, "#photo-3", "photo", 4));
    assert_eq!((now.open, now.at), (true, 2));
    assert!(!visited(&mut now, "#photo-3", "photo", 4));
    assert!(!visited(&mut now, "#photo-9", "photo", 4) && !visited(&mut now, "#photos", "photo", 4));
    assert_eq!(address(&now, "https://a.b/c?d=1#x", "photo").as_deref(), Some("https://a.b/c?d=1#photo-3"));
    now.open = false;
    assert_eq!(address(&now, "https://a.b/c#photo-3", "photo").as_deref(), Some("https://a.b/c"));
    assert_eq!(address(&now, "https://a.b/c#other", "photo"), None);
    assert_eq!(whole("/a.jpg", "https://a.b/c#x"), "https://a.b/a.jpg");
}

#[test]
fn one_group_is_one_set() {
    let mut first = Lightbox::<()> { src: Some("/a.jpg".into()), ..Lightbox::default() };
    let line = ["trip".to_string(), "u1".to_string(), first.packed()];
    let other = Lightbox::<()> { src: Some("/b.jpg".into()), ..Lightbox::default() };
    let all = [line.clone(), ["trip".into(), "u2".into(), other.packed()], ["else".into(), "u3".into(), other.packed()]];
    first.gather(&all, &line);
    let kit = Kit::new(first, "u1").0;
    assert_eq!((kit.items.len(), kit.mine, kit.thumbs), (2, 0, 1));
}

#[test]
fn rich_ones_are_sound_pages() {
    for view in [
        (|| lightbox!("/a.jpg", alt: "A lake", zoom, rotate, flip, fill, download, share, copy, fullscreen, lens, like, original, info, pins: [(30, 40, "The island")])) as fn() -> Node,
        || lightbox!(web: "https://example.com", title: "Example", split, details: p!["A page"], shade: "glass"),
        || lightbox!(text: "a note", sheet, p!["Anything at all."]),
        || lightbox!(stack, items: ["/a.jpg", "/b.mp4"], shade: "paper", dots),
        || lightbox!(grid, card, items: ["/a.jpg", "/b.jpg", "/c.jpg", "/d.jpg", "/e.jpg", "/f.jpg"], most: 5),
        || lightbox!("/a.jpg", after: "/b.jpg", names: ("Old", "New"), frame: "gold", hover: "tilt"),
        || {
            let open = state(true);
            let at = state(1usize);
            lightbox!(hidden, open: open, at: at, items: [("/a.jpg", "A"), ("/b.jpg", "B")], onclose: || {}, onchange: |_at| {}, onopen: |_at| {}, onlike: |_key, _on| {})
        },
        || {
            let open = state(false);
            lightbox!("/a.jpg", alt: "A", bind: open, address)
        },
    ] {
        page(view);
    }
}

#[test]
fn a_word_link_may_sit_in_a_sentence() {
    let html = bare(&page(|| p!["See ", lightbox!("/a.jpg", text: "the lake", alt: "A lake"), " now."]));
    assert!(html.contains("the lake"));
    for tag in ["<div", "<h2", "<aside", "<figure"] {
        assert!(!html.contains(tag), "{tag} may not sit in a paragraph");
    }
    let mut hand = Hand::new(&[], vec![boxitem("/a.mp4").title("Film")], |p| p.text = Some("the film".into()));
    hand.open(0);
    for step in [Playing::Wake, Playing::Panel("main"), Playing::Panel("keys")] {
        hand.plays(step, Tap::default());
        let html = bare(&hand.draw());
        assert!(html.contains("ot-vp-bar"));
        for tag in ["<div", "<p", "<figure", "<dl", "<ol"] {
            assert!(!html.contains(tag), "{tag} may not sit in a paragraph");
        }
    }
    heard();
}

#[test]
fn an_empty_one_does_not_fall_over() {
    let mut hand = Hand::new(&[], Vec::new(), |_| {});
    hand.open(0);
    hand.key("ArrowRight");
    hand.does(Deed::Loaded(0));
    hand.draw();
    hand.does(Deed::Shut);
    heard();
}
