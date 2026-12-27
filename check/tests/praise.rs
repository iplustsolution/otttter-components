#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::praise::item::{age, average, cut, day, source, spread, voter, Praises};
use otttter_components::kit::praise::rich::{Deed, Kit, Mood};
use otttter_components::kit::praise::{score_text, Reel};
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Testimonial, Testimonials};
use otttter_components::{praise, testimonial, testimonials, Look, Praise};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: String) {
    HEARD.with(|all| all.borrow_mut().push(text));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

fn voices() -> Vec<Praise> {
    vec![
        praise("Quick to learn.").name("Ana Lund").stars(5).topic("Design").date("2026-03-01").helpful(4),
        praise("The search finds things.").name("Kai Doyle").stars(3).topic(["Design", "Speed"]).date("2026-05-20").helpful(9),
        praise("Support answered at two.").name("Ida Moss").stars(4.5).topic("Support").date("2025-12-31"),
    ]
}

fn set(words: Vec<&'static str>, items: Vec<Praise>) -> Testimonials<()> {
    Testimonials {
        items: Some(items.into()),
        onpick: Some(teller(hear)),
        onhelpful: Some(voter(|key, on| hear(format!("{key} {on}")))),
        look: Look { words, ..Look::default() },
        ..Testimonials::default()
    }
}

struct Hand {
    kit: Kit,
    mind: Mind,
    value: String,
}

impl Hand {
    fn new(words: Vec<&'static str>, items: Vec<Praise>) -> Hand {
        Hand { kit: Kit::new(set(words, items), "s").0, mind: Mind::default(), value: String::new() }
    }

    fn does(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.value, &Act::Praise(deed), &press);
        if let Some(value) = &deeds.value {
            self.value = value.clone();
        }
        for call in std::mem::take(&mut deeds.calls) {
            call();
        }
        deeds
    }

    fn tap(&mut self, deed: Deed) -> Deeds<String> {
        self.does(deed, Press::default())
    }

    fn key(&mut self, key: &str) -> Deeds<String> {
        self.does(Deed::Key, Press { key: key.into(), ..Press::default() })
    }

    fn at(&mut self, deed: Deed, x: f64, buttons: i32) {
        self.does(deed, Press { page: (x, 0.0), buttons, ..Press::default() });
    }
}

#[test]
fn a_plain_quote_stays_light() {
    let plain = page(|| testimonial!("It shipped in a day.", name: "Maya Chen", role: "CTO", stars: 5));
    assert!(plain.starts_with("<figure"));
    for heavy in ["<style", " id=", "<button", "data-qt", "ot-qt"] {
        assert!(!plain.contains(heavy), "{heavy}");
    }
    assert!(plain.contains("5 out of 5 stars") && plain.contains("Maya Chen") && plain.contains("CTO"));
    let old = page(|| testimonial!("Good.", name: "Theo", plain, center, text_class: "text-3xl", class: "p-1", span!["More"]));
    assert!(old.contains("text-3xl") && old.contains("p-1") && !old.contains(" p-6") && old.contains("More"));
}

#[test]
fn marks_are_cut_out_of_the_words() {
    let marks = |all: &[&str]| all.iter().map(|mark| mark.to_string()).collect::<Vec<_>>();
    let on = |text: &str, all: &[&str], every: bool| cut(text, &marks(all), every).into_iter().filter(|piece| piece.1).map(|piece| piece.0).collect::<Vec<_>>();
    assert_eq!(cut("In a day.", &marks(&["a day"]), false), [("In ".to_string(), false), ("a day".to_string(), true), (".".to_string(), false)]);
    assert_eq!(on("Fast, FAST", &["fast"], false), ["Fast"]);
    assert_eq!(on("Fast, FAST", &["fast"], true), ["Fast", "FAST"]);
    assert_eq!(on("abab", &["ab"], true), ["ab", "ab"]);
    assert_eq!(on("\u{dc}ber \u{1f469}\u{200d}\u{1f680} gut", &["\u{fc}BER", "gut"], false), ["\u{dc}ber", "gut"]);
    assert_eq!(on("short", &["", "  ", "much longer than that", "nothing"], true), [""; 0]);
    for text in ["", "one", "a b c"] {
        assert_eq!(cut(text, &marks(&["b", "e"]), true).into_iter().map(|piece| piece.0).collect::<String>(), text);
    }
}

#[test]
fn scores_dates_and_sources_read_well() {
    assert_eq!([5.0, 4.5, 4.96, 0.0].map(score_text), ["5", "4.5", "5", "0"]);
    assert_eq!(average(&voices()).map(|score| (score * 100.0).round()), Some(417.0));
    assert_eq!(average(&[praise("No stars.")]), None);
    assert_eq!(average(&[praise("Odd.").stars(f64::NAN), praise("High.").stars(9)]), Some(5.0));
    assert_eq!(spread(&voices()), [2.0, 0.0, 1.0, 0.0, 0.0]);
    assert_eq!(day("2026-11-02"), "Nov 2, 2026");
    assert_eq!(day("2026-11-02T10:00:00Z"), "Nov 2, 2026");
    for odd in ["yesterday", "2026-13-02", "9:41", "", "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}"] {
        assert_eq!(day(odd), odd);
    }
    assert!(age("2026-01-01") > age("2025-12-31") && age("soon").is_none());
    assert_eq!(source("Product Hunt").1, "Product Hunt");
    assert!(source("x").0.is_some() && source("Our own store").0.is_none());
}

#[test]
fn items_take_words_and_tuples() {
    let all = [Praises::from(["One."]).0, Praises::from([("One.", "Ana")]).0, Praises::from([("One.", "Ana", "CTO")]).0, Praises::from(vec![("One.", "Ana", "CTO", "/a.avif")]).0];
    assert!(all.iter().all(|one| one[0].text == "One."));
    assert_eq!((all[3][0].name.as_deref(), all[3][0].role.as_deref(), all[3][0].src.as_deref()), (Some("Ana"), Some("CTO"), Some("/a.avif")));
    let twins = set(vec![], vec![praise("One.").name("Ana"), praise("Two.").name("Ana")]).frame();
    assert_ne!(twins.keys[0], twins.keys[1]);
}

#[test]
fn the_wall_finds_and_sorts() {
    let frame = set(vec!["wall"], voices()).frame();
    let shown = |topic: &str, query: &str, star: usize, sort: usize| frame.matches(topic, &Mood { query: query.into(), star, sort, ..Mood::default() });
    assert_eq!(frame.topics, ["Design", "Speed", "Support"]);
    assert_eq!(shown("", "", 0, 0), [0, 1, 2]);
    assert_eq!(shown("Design", "", 0, 0), [0, 1]);
    assert_eq!(shown("", "  MOSS two ", 0, 0), [2]);
    assert_eq!(shown("Design", "two", 0, 0), [0usize; 0]);
    assert_eq!(shown("", "", 5, 0), [0, 2]);
    assert_eq!([1, 2, 3, 4].map(|sort| shown("", "", 0, sort)), [vec![1, 0, 2], vec![0, 2, 1], vec![1, 2, 0], vec![1, 0, 2]]);
    assert_eq!(frame.sorts(), [0, 1, 2, 3, 4]);
    assert_eq!(set(vec![], vec![praise("Bare.")]).frame().sorts(), [0]);
}

#[test]
fn filters_follow_the_hand() {
    let mut hand = Hand::new(vec!["wall", "filter", "search", "sort"], voices());
    hand.tap(Deed::Topic("Speed".into()));
    assert_eq!((hand.value.as_str(), hand.mind.said.as_str()), ("Speed", "1 review"));
    hand.does(Deed::Seek, Press { value: "nothing like it".into(), ..Press::default() });
    assert_eq!(hand.mind.said, "No reviews match");
    assert_eq!(hand.tap(Deed::Wipe).focus.as_deref(), Some("quotes-s-seek"));
    hand.tap(Deed::Star(2));
    assert_eq!(hand.mind.praise.star, 0);
    hand.tap(Deed::Star(3));
    assert_eq!(hand.mind.praise.star, 3);
    hand.tap(Deed::Star(3));
    assert_eq!(hand.mind.praise.star, 0);
    hand.tap(Deed::Star(5));
    hand.tap(Deed::Clear);
    assert_eq!((hand.value.as_str(), hand.mind.praise.star, hand.mind.said.as_str()), ("", 0, "3 reviews"));
    hand.does(Deed::Vote("helpful", "Ana Lund".into()), Press { checked: true, ..Press::default() });
    hand.does(Deed::Vote("like", "Ana Lund".into()), Press { checked: true, ..Press::default() });
    assert_eq!(heard(), ["Ana Lund true"]);
}

#[test]
fn the_spotlight_turns_and_stops() {
    let mut hand = Hand::new(vec!["spotlight", "autoplay"], voices());
    hand.tap(Deed::Turn);
    assert_eq!(hand.value, "1");
    assert_eq!(hand.mind.said, "");
    assert_eq!(hand.key("End").focus.as_deref(), Some("quotes-s-pick-2"));
    hand.key("ArrowRight");
    assert_eq!(hand.value, "0");
    hand.key("ArrowLeft");
    assert_eq!(hand.value, "2");
    assert!(hand.key("a").value.is_none());
    hand.tap(Deed::Pick(99));
    assert_eq!(hand.value, "2");
    hand.tap(Deed::Halt);
    assert!(hand.mind.praise.halt);
    assert_eq!(heard(), ["Kai Doyle", "Ida Moss", "Ana Lund", "Ida Moss"]);
    let mut none = Hand::new(vec!["spotlight"], Vec::new());
    for deed in [Deed::Turn, Deed::Next, Deed::Back, Deed::Key, Deed::Hold, Deed::Release] {
        none.tap(deed);
    }
    assert_eq!(none.value, "");
}

#[test]
fn a_quick_flick_is_caught() {
    let mut hand = Hand::new(vec!["stack"], voices());
    hand.at(Deed::Hold, 100.0, 1);
    hand.at(Deed::Release, 900.0, 0);
    assert_eq!((hand.value.as_str(), hand.mind.praise.flown.len(), hand.mind.praise.flown[0].right), ("1", 1, true));
    hand.at(Deed::Hold, 500.0, 1);
    hand.at(Deed::Move, 100.0, 0);
    assert_eq!((hand.value.as_str(), hand.mind.praise.flown[1].right, hand.mind.praise.flown[1].from), ("2", false, -400.0));
    hand.at(Deed::Release, 90.0, 0);
    assert_eq!(hand.value, "2");
    hand.at(Deed::Hold, 100.0, 1);
    hand.at(Deed::Move, 102.0, 1);
    assert_eq!(hand.mind.praise.pull, 0.0);
    hand.at(Deed::Move, 130.0, 1);
    assert_eq!(hand.mind.praise.pull, 30.0);
    hand.at(Deed::Release, 130.0, 0);
    assert_eq!((hand.value.as_str(), hand.mind.praise.pull), ("2", 0.0));
    hand.at(Deed::Hold, 0.0, 1);
    hand.at(Deed::Move, 200.0, 1);
    hand.tap(Deed::Drop);
    assert_eq!((hand.value.as_str(), hand.mind.praise.from), ("2", None));
    for _ in 0..9 {
        hand.tap(Deed::Next);
    }
    assert_eq!(hand.value, "2");
    assert!(hand.mind.praise.flown.len() <= 3);
    hand.tap(Deed::Back);
    assert_eq!((hand.value.as_str(), hand.mind.praise.flown.len(), hand.mind.said.as_str()), ("1", 0, "Kai Doyle, 3 stars, 2 of 3"));
    let mut one = Hand::new(vec!["stack"], vec![praise("Only one.")]);
    one.at(Deed::Hold, 0.0, 1);
    one.at(Deed::Release, 500.0, 0);
    one.tap(Deed::Next);
    assert_eq!(one.value, "");
}

#[test]
fn the_voice_note_keeps_its_place() {
    let on = Reel::default().step("listen", 0.0, 0.0);
    assert!(on.hear && on.up);
    let later = on.step("time", 3.0, 14.0);
    let held = later.step("listen", 0.0, 0.0);
    assert_eq!((held.hear, held.up, held.at, held.long), (false, true, 3.0, 14.0));
    assert_eq!(held.step("time", 9.0, 14.0).at, 3.0);
    assert_eq!(later.step("time", 4.0, f64::NAN).long, 14.0);
    let done = later.step("end", 0.0, 0.0);
    assert_eq!((done.hear, done.up, done.at), (false, false, 0.0));
    let film = Reel::default().step("watch", 0.0, 0.0);
    assert_eq!([film.stage, film.step("sheet", 0.0, 0.0).stage, film.step("sheet", 0.0, 0.0).step("sheet", 0.0, 0.0).stage], [1, 2, 0]);
}

#[test]
fn every_layout_draws_a_sound_page() {
    let still = [
        page(|| testimonials!(items: voices(), wall, summary, height: 300, title: "Loved", stagger)),
        page(|| testimonials!(items: voices(), marquee, rows: 2, backwards)),
        page(|| testimonials!(items: voices(), marquee, vertical)),
        page(|| testimonials!(items: voices(), carousel)),
        page(|| testimonials!(items: voices(), coverflow)),
        page(|| testimonials!(items: voices(), bento, focus)),
        page(|| testimonials!(items: voices(), list, aside)),
        page(|| testimonials!([("One.", "Ana")], average: 4.8, total: 1284, spread: [900, 300, 60, 14, 10])),
        page(|| testimonials!(items: Vec::<Praise>::new(), marquee)),
        page(|| testimonials!(items: Vec::<Praise>::new(), summary)),
    ];
    assert!(still.iter().all(|page| !page.contains("role=\"tab\"") && !page.contains("role=\"status\"")));
    assert!(still[7].contains("4.8") && still[7].contains("1,284 reviews"));
    let live = [
        page(|| testimonials!(items: voices(), spotlight, autoplay)),
        page(|| testimonials!(items: voices(), orbit)),
        page(|| testimonials!(items: voices(), logos)),
        page(|| testimonials!(items: voices(), stack, autoplay)),
        page(|| testimonials!(items: voices(), wall, aside, filter, search, sort)),
        page(|| testimonials!(items: Vec::<Praise>::new(), spotlight)),
        page(|| testimonials!(items: Vec::<Praise>::new(), stack)),
    ];
    assert!(live.iter().all(|page| page.contains("role=\"status\"")));
}

#[test]
fn every_kind_draws_a_sound_page() {
    let pages = [
        page(|| testimonial!("Hero words.", hero, name: "Ana", mark: ["words"], stars: 4.5)),
        page(|| testimonial!("Split words.", split, name: "Ana", image: "/a.avif", alt: "A room")),
        page(|| testimonial!("Cover words.", cover, name: "Ana", image: "/a.avif")),
        page(|| testimonial!("Bubble words.", bubble, name: "Ana")),
        page(|| testimonial!("Post words.", post, name: "Ana", handle: "@ana", likes: 12_840, source: "x")),
        page(|| testimonial!("Strip words.", strip, name: "Ana")),
        page(|| testimonial!("Letter words.", letter, to: "Dear team,", sign: "Ana", name: "Ana")),
        page(|| testimonial!("Note words.", note, name: "Ana")),
        page(|| testimonial!("Stamp words.", stamp, name: "Ana")),
        page(|| testimonial!("Compact words.", compact, name: "Ana")),
        page(|| testimonial!("Case words.", case, company: "Oakline", result: [("4.6x", "faster")], before: "42 min", after: "9 min")),
        page(|| testimonial!("Film words.", film, name: "Ana", video: "/a.mp4", poster: "/a.avif")),
        page(|| testimonial!("Spoken words.", audio: "/a.m4a", length: "0:14", name: "Ana")),
        page(|| testimonial!("Typed words that arrive.", typed, name: "Ana", reply: "Thank you.", lines: 2)),
    ];
    for page in &pages {
        assert!(page.contains("words"), "{page}");
    }
    assert!(pages[4].contains("12.8k") && !pages[11].contains("<video") && !pages[12].contains("<audio"));
    let waits = page(|| testimonial!("", loading));
    assert!(waits.contains("aria-busy=\"true\""));
    assert!(Testimonial::<()>::default().text.is_none());
}
