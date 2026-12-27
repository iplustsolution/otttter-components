#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::ctx::words::{Speech, Word};
use otttter_components::kit::ctx::{closes, live, opens, picks, CtxWords, Deed, Deeds, Kit, Mood, Tap};
use otttter_components::kit::tick::color::math::parse;
use otttter_components::kit::tick::toast::paint::{fill, inks};
use otttter_components::kit::Ctxmenu;
use otttter_components::{ctxitem, ctxmenu, ctxsep, ctxtitle, icons, item, menulabel, sep, Color, CtxHit, CtxItem, CtxItems, CtxPick, Num, Strs};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let scope = otttter_reactivity::Scope::new();
    let mut last = String::new();
    for _ in 0..3 {
        last = scope.render(view).to_string();
        scope.run_effects();
        let problems = rules::problems(&Page::parse(&last));
        assert!(problems.is_empty(), "{}\n{last}", problems.join("\n"));
        assert!(!last.contains(" style=\""));
        for css in last.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
            assert_eq!(css.matches('{').count(), css.matches('}').count());
            assert_eq!(css.matches('(').count(), css.matches(')').count());
        }
    }
    last
}

struct Hand {
    items: CtxItems,
    set: fn(&mut Ctxmenu<()>),
    words: Vec<&'static str>,
    heard: Rc<RefCell<Vec<String>>>,
    mood: Mood,
    now: f64,
    deeds: Deeds,
}

impl Hand {
    fn new(words: &[&'static str], items: impl Into<CtxItems>, set: fn(&mut Ctxmenu<()>)) -> Hand {
        Hand { items: items.into(), set, words: words.to_vec(), heard: Rc::default(), mood: Mood::default(), now: 1000.0, deeds: Deeds::default() }
    }

    fn kit(&self) -> Kit {
        let mut p = Ctxmenu::<()>::default();
        self.words.iter().for_each(|word| p.look.set_in(word, Ctxmenu::<()>::WORDS));
        p.items = Some(self.items.clone());
        let (one, two, three) = (Rc::clone(&self.heard), Rc::clone(&self.heard), Rc::clone(&self.heard));
        p.onopen = Some(opens(move |hit: CtxHit| one.borrow_mut().push(format!("open {}:{} x{}", hit.kind, hit.id, hit.count()))));
        p.onpick = Some(picks(move |pick: CtxPick| two.borrow_mut().push(format!("pick {} {} {:?} on {}", pick.id, pick.value, pick.on, pick.hit.ids.join("+")))));
        p.onclose = Some(closes(move |why| three.borrow_mut().push(format!("close {why}"))));
        (self.set)(&mut p);
        let mut kit = Kit::new(&mut p, "u");
        for (kind, id, label) in [("file", "a", "Plan"), ("file", "b", "Notes"), ("folder", "c", "Photos")] {
            kit.thing(kind, |name| match name {
                "data-ctx-id" => Some(id.into()),
                "data-ctx-label" => Some(label.into()),
                _ => None,
            });
        }
        kit
    }

    fn does(&mut self, deed: Deed, tap: Tap) -> &mut Hand {
        self.now += 10.0;
        let kit = self.kit();
        self.deeds = kit.act(&mut self.mood, &deed, &Tap { now: self.now, wide: 1200.0, high: 800.0, ..tap });
        for call in std::mem::take(&mut self.deeds.calls) {
            call();
        }
        self
    }

    fn wait(&mut self, time: f64) -> &mut Hand {
        self.now += time;
        self
    }

    fn later(&mut self) -> &mut Hand {
        for (wait, deed) in std::mem::take(&mut self.deeds.later) {
            self.now += f64::from(wait);
            self.does(deed, Tap::default());
        }
        self
    }

    fn right(&mut self, thing: Option<usize>) -> &mut Hand {
        self.does(Deed::Menu(thing), Tap { x: 300.0, y: 200.0, button: 2, ..Tap::default() })
    }

    fn key(&mut self, key: &str) -> &mut Hand {
        self.does(Deed::Key, Tap { key: key.into(), ..Tap::default() })
    }

    fn click(&mut self, key: &str) -> &mut Hand {
        self.does(Deed::Pick(key.into()), Tap::default())
    }

    fn labels(&self) -> Vec<String> {
        self.kit().stops(&self.mood, "").into_iter().map(|stop| stop.label).collect()
    }

    fn focus(&self) -> &str {
        self.deeds.focus.last().map_or("", String::as_str)
    }

    fn heard(&self) -> String {
        std::mem::take(&mut *self.heard.borrow_mut()).join(", ")
    }
}

fn files() -> Vec<CtxItem> {
    vec![
        ctxitem("Open {name}").only("file folder").one().keys("mod+o"),
        ctxitem("Zip {n} files").many().id("zip"),
        ctxitem("New folder").only(""),
        ctxsep(),
        ctxitem("Share").only("file").under(["Link", "Mail"]),
        ctxitem("Locked").off("Ask the owner"),
        ctxsep(),
        ctxitem("Delete").danger().sure("Delete {name}?").keys("delete"),
    ]
}

#[test]
fn the_rows_fit_what_was_hit() {
    let mut hand = Hand::new(&[], files(), |_| {});
    assert_eq!(hand.right(Some(0)).labels(), ["Open Plan", "Share", "Locked", "Delete"]);
    assert_eq!((hand.mood.x, hand.mood.y, hand.deeds.lift), (300.0, 200.0, Some(true)));
    assert_eq!(hand.heard(), "open file:a x1");
    assert_eq!(hand.right(Some(2)).labels(), ["Open Photos", "Locked", "Delete"]);
    assert_eq!(hand.right(None).labels(), ["New folder", "Locked", "Delete"]);
}

#[test]
fn a_right_click_on_a_selected_thing_speaks_for_all() {
    let set: fn(&mut Ctxmenu<()>) = |p| p.picked = Some(Strs::from(["a", "b"]));
    let mut hand = Hand::new(&[], files(), set);
    assert_eq!(hand.right(Some(1)).labels()[0], "Zip 2 files");
    hand.click("i1");
    assert_eq!(hand.heard(), "open file:b x2, pick zip  None on a+b, close pick");
    assert_eq!(hand.right(Some(2)).labels()[0], "Open Photos");
    assert_eq!(hand.heard(), "open folder:c x1");
}

#[test]
fn a_dangerous_row_asks_and_a_double_click_does_nothing() {
    let mut hand = Hand::new(&[], files(), |_| {});
    hand.right(Some(0)).heard();
    hand.click("i7").click("i7").click("i7");
    assert_eq!(hand.heard(), "");
    hand.wait(400.0).click("i7");
    assert_eq!(hand.heard(), "pick Delete  None on a, close pick");
    hand.wait(400.0).click("i7");
    assert_eq!(hand.heard(), "", "a closed menu takes no click");
    hand.right(Some(0)).key("Delete").wait(5000.0).later().wait(500.0).key("Delete");
    assert!(!hand.heard().contains("pick"), "the question runs out after five seconds");
}

#[test]
fn a_locked_row_stays_and_says_why() {
    let mut hand = Hand::new(&[], files(), |_| {});
    hand.right(Some(0)).heard();
    hand.click("i5");
    assert!(hand.mood.on && hand.heard().is_empty());
}

#[test]
fn an_empty_menu_does_not_open() {
    let mut hand = Hand::new(&[], [ctxitem("Only files").only("file")], |_| {});
    hand.right(Some(2));
    assert!(!hand.mood.on && hand.deeds.lift.is_none());
    assert_eq!(hand.heard(), "");
    assert!(hand.right(Some(0)).mood.on);
}

#[test]
fn the_keyboard_walks_round_and_into_submenus() {
    let mut hand = Hand::new(&[], files(), |_| {});
    hand.does(Deed::Near(Some(0)), Tap::default()).does(Deed::AreaKey, Tap { key: "ContextMenu".into(), ..Tap::default() });
    assert_eq!(hand.focus(), "ctxmenu-u-i-i0");
    assert_eq!(hand.key("ArrowUp").focus(), "ctxmenu-u-i-i7");
    assert_eq!(hand.key("ArrowDown").focus(), "ctxmenu-u-i-i0");
    assert_eq!(hand.key("s").focus(), "ctxmenu-u-i-i4");
    assert_eq!(hand.key("ArrowRight").focus(), "ctxmenu-u-i-i4-0");
    assert_eq!(hand.key("End").focus(), "ctxmenu-u-i-i4-1");
    assert_eq!(hand.key("ArrowLeft").focus(), "ctxmenu-u-i-i4");
    hand.heard();
    hand.key("ArrowRight").click("i4-1");
    assert_eq!(hand.heard(), "pick Mail  None on a, close pick");
    assert_eq!(hand.focus(), "ctxmenu-u-t-0", "the focus goes back to the file");
    hand.does(Deed::AreaKey, Tap { key: "F10".into(), ..Tap::default() });
    assert!(!hand.mood.on);
    assert!(hand.does(Deed::AreaKey, Tap { key: "F10".into(), shift: true, ..Tap::default() }).mood.on);
}

#[test]
fn shortcuts_work_while_the_menu_is_open_only() {
    let mut hand = Hand::new(&[], files(), |_| {});
    let command = || Tap { key: "o".into(), meta: true, ..Tap::default() };
    hand.does(Deed::Key, command());
    assert_eq!(hand.heard(), "");
    hand.right(Some(0)).does(Deed::Key, command());
    assert_eq!(hand.heard(), "open file:a x1, pick Open {name}  None on a, close pick");
    hand.right(Some(0)).key("o");
    assert!(hand.mood.on, "a plain letter only moves");
}

#[test]
fn search_finds_rows_in_every_submenu() {
    let mut hand = Hand::new(&["search"], [ctxitem("Math").under(["Add", "Multiply"]), ctxitem("Image").under(["Blur"])], |_| {});
    hand.right(None).does(Deed::Typed, Tap { value: "mul".into(), ..Tap::default() });
    assert_eq!(hand.labels(), ["Multiply"]);
    hand.heard();
    hand.key("Enter");
    assert_eq!(hand.heard(), "pick Multiply  None on , close pick");
    hand.right(None).does(Deed::Typed, Tap { value: "zzz".into(), ..Tap::default() }).key("Enter").key("ArrowDown");
    assert!(hand.mood.on && hand.labels().is_empty());
}

#[test]
fn a_long_press_opens_and_a_scroll_does_not() {
    let mut hand = Hand::new(&[], files(), |_| {});
    let finger = |x: f64, y: f64| Tap { x, y, touch: true, touches: 1, ..Tap::default() };
    hand.does(Deed::Touch(Some(0)), finger(50.0, 60.0));
    assert_eq!(hand.deeds.later[0].0, 480);
    hand.later();
    assert!(hand.mood.on);
    assert_eq!((hand.mood.x, hand.mood.y), (50.0, 60.0));
    hand.does(Deed::Away, Tap::default());
    assert!(hand.mood.on, "the finger that opened it does not close it");
    hand.does(Deed::Lift, Tap::default()).wait(500.0).does(Deed::Away, Tap::default());
    assert!(!hand.mood.on);
    hand.does(Deed::Touch(Some(0)), finger(50.0, 60.0));
    let later = std::mem::take(&mut hand.deeds.later);
    hand.does(Deed::Slide, finger(50.0, 90.0));
    hand.deeds.later = later;
    assert!(!hand.later().mood.on);
    hand.does(Deed::Touch(Some(0)), Tap { touches: 2, ..finger(1.0, 1.0) });
    assert!(hand.deeds.later.is_empty(), "two fingers zoom");
}

#[test]
fn the_pie_goes_by_direction() {
    let mut hand = Hand::new(&["radial"], ["Up", "Right", "Down", "Left"], |_| {});
    hand.right(None).heard();
    let at = |x: f64, y: f64| Tap { x, y, button: 2, ..Tap::default() };
    hand.wait(300.0).does(Deed::SpinUp, at(305.0, 203.0));
    assert_eq!(hand.heard(), "", "the middle chooses nothing");
    hand.does(Deed::SpinUp, at(900.0, 210.0));
    assert_eq!(hand.heard(), "pick Right  None on , close pick");
    hand.does(Deed::Menu(None), Tap { x: 2.0, y: 799.0, button: 2, ..Tap::default() });
    assert!(hand.mood.x > live::RING && hand.mood.y < 800.0 - live::RING, "the circle stays on the screen");
}

#[test]
fn the_last_action_is_offered_again_but_never_a_dangerous_one() {
    let mut hand = Hand::new(&["recent"], ["Cut".into(), ctxitem("Wipe").danger()], |_| {});
    hand.right(None).click("i0").right(None);
    assert_eq!(hand.labels(), ["Cut", "Cut", "Wipe"]);
    hand.click("i1").right(None);
    assert_eq!(hand.labels(), ["Cut", "Cut", "Wipe"]);
    hand.does(Deed::Recall("i99".into()), Tap::default());
    assert_eq!(hand.mood.recent.as_deref(), Some("i0"));
}

#[test]
fn a_check_tells_what_it_becomes_and_can_stay() {
    let mut hand = Hand::new(&[], [ctxitem("Grid").on(true).stay(), ctxitem("Name").radio(false).value(7)], |_| {});
    hand.right(None).heard();
    hand.click("i0");
    assert!(hand.mood.on);
    assert_eq!(hand.heard(), "pick Grid  Some(false) on ");
    hand.click("i1");
    assert_eq!(hand.heard(), "pick Name 7 Some(true) on , close pick");
}

#[test]
fn strange_numbers_and_words_never_panic() {
    let set: fn(&mut Ctxmenu<()>) = |p| {
        p.delay = Some(Num::from(-5));
        p.width = Some(Num::from(99999));
        p.reactions = Some(Strs::from(["", "👍"]));
    };
    let mut hand = Hand::new(&["search", "radial"], [ctxitem("").keys("+").under(Vec::<CtxItem>::new()), ctxtitle(""), ctxsep()], set);
    for key in ["i", "", "-", "i-", "r9", "ü", "i0-0-0", "a", "k3"] {
        hand.right(Some(9)).click(key).does(Deed::Over(key.into()), Tap::default()).does(Deed::Release(key.into()), Tap { button: 2, ..Tap::default() });
        hand.does(Deed::Unfold(key.into(), 0), Tap::default()).does(Deed::Recall(key.into()), Tap::default());
    }
    for key in ["+", "Enter", "ArrowRight", "ArrowLeft", "Home", "End", "", "é", "Escape"] {
        hand.right(None).key(key);
    }
}

#[test]
fn every_language_has_every_word() {
    let all = [Word::Name, Word::Hint, Word::Hold, Word::Sure, Word::Search, Word::None, Word::Many, Word::Back, Word::Again];
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        let speech = Speech { lang: lang.into(), own: CtxWords::default() };
        assert!(all.iter().all(|word| !speech.say(*word).is_empty()), "{lang}");
        assert!(speech.say(Word::Many).contains("{n}"), "{lang}");
    }
    let own = Speech { lang: "de-AT".into(), own: CtxWords::from([("sure", "Wirklich?")]) };
    assert_eq!((own.say(Word::Sure).as_str(), own.say(Word::Search).as_str()), ("Wirklich?", "Suchen"));
}

#[test]
fn colors_can_be_read() {
    let names = ["slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia", "pink", "rose"];
    for (night, paper) in [(false, "#ffffff"), (true, "#272422")] {
        let paper = parse(paper).unwrap();
        for hue in names {
            let ink = inks(hue, night);
            assert!(parse(&ink.text).unwrap().contrast(paper) >= 4.5, "{hue} {night}");
            assert!(parse(&ink.mark).unwrap().contrast(paper) >= 3.0, "{hue} {night}");
            let (back, front) = fill(hue, night);
            assert!(parse(&front).unwrap().contrast(parse(&back).unwrap()) >= 4.5, "{hue} {night}");
        }
        for (day, dark) in [("#292524", "#eeebe8"), ("#6b645f", "#aca49d"), ("#c81e1e", "#ff8a8a")] {
            assert!(parse(if night { dark } else { day }).unwrap().contrast(paper) >= 4.5, "{day} {night}");
        }
    }
}

fn closed() -> Node {
    ctxmenu!(hint: "Here", class: "w-full", item!("Copy", icon: icons::copy(), keys: "⌘C"), sep!(), menulabel!("More"), item!("Link", href: "/x"), item!("Off", disabled))
}

fn opened() -> Node {
    let open = state(true);
    ctxmenu!(id: "m", open: open, violet, lg, title: "Plan", text: "PDF", image: "/a.png", reactions: ["👍"], search,
        quick: [ctxitem("Cut").icon(icons::scissors()), ctxitem("Wipe").danger().sure("")],
        items: [
            ctxitem("<b>Bold</b>").hint("Small").badge(3).color(Color::Rose),
            ctxitem("Bad").href("javascript:alert(1)"),
            ctxitem("Worse").href(" \u{1}JaVaScRiPt:alert(1)"),
            ctxitem("Site").href("https://example.com"),
            ctxitem("Pick").radio(true),
            ctxitem("More").under(["One"]),
        ],
        item!("Off", disabled), item!("After"),
    )
}

fn standing() -> Node {
    div![ctxmenu!(inline, neon, items: ["One", "-", "Two"]), ctxmenu!(inline, radial, lang: "ar", items: ["One", "Two"])]
}

fn native() -> Node {
    ctxmenu!(id: "n", area: div![div![data-ctx: "row", data-ctx-label: "First", "First"], input![type: "text", aria-label: "Name"], a![data-native: "", href: "/x", "Link"]], items: ["One"])
}

fn switched_off() -> Node {
    ctxmenu!(id: "o", disabled: true, items: ["One"])
}

#[test]
fn closed_it_is_small_and_has_no_sheet() {
    let html = page(closed);
    assert!(!html.contains("<style>") && html.len() < 3000, "{}", html.len());
    assert!(!html.contains("role=\"menu\""));
}

#[test]
fn open_it_is_a_named_menu_with_safe_links() {
    let html = page(opened);
    assert!(html.contains("role=\"menu\"") && html.contains("&lt;b&gt;Bold&lt;/b&gt;"));
    assert!(!html.to_lowercase().contains("javascript:"));
    assert!(html.contains("href=\"https://example.com\"") && html.contains("rel=\"noopener noreferrer\""));
    assert!(html.contains("role=\"menuitemradio\"") && html.contains("aria-checked=\"true\""));
    let page = Page::parse(&html);
    let mut ids: Vec<String> = page.all().filter_map(|(_, element)| element.attr("id").map(String::from)).collect();
    let many = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), many, "every id once");
}

#[test]
fn it_can_stand_in_the_page() {
    let html = page(standing);
    assert_eq!(html.matches("role=\"menu\"").count(), 2);
    assert!(html.contains("dir=\"rtl\"") && !html.contains("popovertarget"));
}

#[test]
fn things_and_fields_are_found_in_the_area() {
    let html = page(native);
    assert!(html.contains("data-cx-t=\"0\"") && html.contains("id=\"n-t-0\""));
    assert!(live::writes("input", None, Some("email")) && !live::writes("input", None, Some("checkbox")) && live::writes("div", Some("true"), None));
    assert!(!page(switched_off).contains("popovertarget"));
}
