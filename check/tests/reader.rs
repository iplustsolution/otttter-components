#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::pace::paint::{groove, paper, Dye};
use otttter_components::kit::reader::live::{Heard, News};
use otttter_components::kit::reader::measure::{told, Course, Journey, Since, Track};
use otttter_components::kit::reader::words::{around, code, say, Word, CODES};
use otttter_components::kit::reader::{ReadAfter, ReadParts, FORMS, SKINS};
use otttter_components::kit::{sect, Readbar};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;
use std::cell::RefCell;
use std::rc::Rc;

const PARTS: [(&str, &str); 4] = [("start", "The start"), ("trade", "Trade"), ("winter", "Winter"), ("end", "What stayed")];

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in sheets(&page) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["CALM", "EXPO", "SPRING", "WHEEL", "PARTY", "HOVER", "WAVE", "FRONT", "STRIPES", "NaN", "infp", "inf%", ";;"] {
            assert!(!css.contains(token), "{token} is left in {css}");
        }
    }
    page
}

fn sheets(page: &str) -> Vec<&str> {
    page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()).collect()
}

#[test]
fn a_plain_line_stays_light() {
    let views: [fn() -> Node; 9] = [
        || readbar!(),
        || readbar!(inside),
        || readbar!(bottom),
        || readbar!(gradient),
        || readbar!(bottom, track, emerald),
        || readbar!(xs, violet),
        || readbar!(xl, radius: "full", inside, track),
        || readbar!(bar_class: "bg-emerald-600", class: "z-10"),
        || readbar!(id: "mine", data-x: "1"),
    ];
    for view in views {
        let page = page(view);
        assert!(page.len() < 3_600 && !page.contains("<svg") && !page.contains("data-rb"), "{} {page}", page.len());
        assert!(page.contains("aria-hidden=\"true\"") && page.contains("pointer-events-none") && page.contains("print:hidden"));
    }
    assert!(!page(|| readbar!(inside, gradient)).contains("--rb-"), "a rich bar on the same page registers these names as numbers");
    assert!(page(|| readbar!(inside, gradient)).contains(".ot-rb-hold.ot-rb-near{animation-timeline:scroll(nearest)}"));
    let old = page(|| readbar!(bar_class: "bg-emerald-600", class: "z-10"));
    assert!(old.contains("bg-emerald-600") && !old.contains("bg-[#e25e00]") && old.contains("z-10") && !old.contains("z-[60]"), "{old}");
    let own = page(|| readbar!(id: "mine", data-x: "1"));
    assert!(own.contains("id=\"mine\"") && own.contains("data-x=\"1\""));
    let sized: Vec<String> = [|| readbar!(xs), || readbar!(sm), || readbar!(), || readbar!(lg), || readbar!(xl)].map(page).into();
    for (page, height) in sized.iter().zip(["h-0.5", "h-[3px]", "h-1", "h-1.5", "h-2"]) {
        assert!(page.contains(&format!(" {height} ")) || page.contains(&format!(" {height}\"")), "{height} {page}");
    }
}

#[test]
fn every_form_and_every_skin_is_sound() {
    for form in FORMS {
        for skin in SKINS.iter().map(|skin| Some(*skin)).chain([None]) {
            for place in ["top", "bottom", "left", "right", "inline", "inside", "attached"] {
                let html = page(move || {
                    let mut bar: Readbar<Node> = Readbar::default();
                    bar.look.words = [Some(form), skin, Some(place)].into_iter().flatten().collect();
                    bar.parts = Some(ReadParts::from(PARTS));
                    readbar_of(bar)
                });
                assert!(html.contains(&format!("data-rb-form=\"{form}\"")), "{form} {place}");
            }
        }
    }
}

fn readbar_of(bar: Readbar<Node>) -> Node {
    fn node(part: otttter_components::kit::tick::Part<Node>) -> Node {
        use otttter_components::kit::tick::Kid;
        let attrs = part.attrs.into_iter().map(|(name, value)| otttter::Attr { name, value: otttter::Value::Text(value) }).collect();
        let kids = part
            .kids
            .into_iter()
            .map(|kid| match kid {
                Kid::Text(text) => Node::from(text),
                Kid::Draw(svg) => markup(svg),
                Kid::Own(own) => own,
                Kid::Part(inner) => node(inner),
            })
            .collect();
        Node::element(part.tag, attrs, kids)
    }
    bar.draw().into_iter().map(node).next().unwrap_or(Node::from(""))
}

#[test]
fn everything_together_is_sound() {
    let views: [fn() -> Node; 20] = [
        || readbar!(parts: PARTS),
        || readbar!(parts: PARTS, of: "article", minutes: 6, finish, confetti),
        || readbar!(parts: [("a", "One", 2), ("b", "Two", 3.5)], pill, next: ("The harbour", "/harbour")),
        || readbar!(colors: ["#f97316", "#a855f7"], comet, percent),
        || readbar!(colors: "sunset", shift, icon: "A"),
        || readbar!(title: "The lighthouse keeper", text: "By Mara Lind", parts: PARTS, btn!("Save", sm)),
        || readbar!(path: "mountain", icon: icons::bookmark(), value: 40),
        || readbar!(path: "M0 0L10 10", view: "0 0 10 10", play),
        || readbar!(written: "Keep reading", right, xl),
        || readbar!(ring, of: "article", minutes: 5, after: "hero"),
        || readbar!(remember: "story", parts: PARTS, keys, spoken),
        || readbar!(onend: || {}, inside, onpart: |_: usize| {}, onread: |_: f64| {}, ondone: || {}),
        || readbar!(shy, below: "nav", after: 300),
        || readbar!(idle, height: 12, offset: 64, glow),
        || readbar!(across, scroller: "shelf", dots, parts: PARTS),
        || readbar!(spine, inline, each, parts: ["One", "Two", "Three"], sticky),
        || readbar!(segments, value: 35, inline, parts: ["One", "Two", "Three"], lg),
        || readbar!(everywhere, of: "article", parts: PARTS),
        || readbar!(liquid, stay, attached, top, value: 60, color: "#7c3aed"),
        || readbar!(next_node: p!["Own card"], number, solid, words: 1_840, speed: 200),
    ];
    for view in views {
        let html = page(view);
        assert!(html.contains("data-rb-form"), "{html}");
    }
}

#[test]
fn two_drawings_are_the_same() {
    let draw = || page(|| readbar!(parts: PARTS, of: "article", pill, minutes: 6, colors: "ocean"));
    assert_eq!(draw(), draw());
}

#[test]
fn names_make_it_a_list_of_links() {
    let html = page(|| readbar!(parts: PARTS, label: "This story"));
    assert!(html.contains("<nav") && html.contains("aria-label=\"This story\"") && html.contains("href=\"#winter\"") && html.contains("aria-label=\"Winter\""), "{html}");
    let boxed = page(|| readbar!(parts: PARTS, inside));
    assert!(boxed.contains("<button") && !boxed.contains("href=\"#winter\""), "{boxed}");
    let line = page(|| readbar!(percent));
    assert!(line.contains("aria-hidden=\"true\"") && !line.contains("<nav"));
    let told = page(|| readbar!(spoken));
    assert!(told.contains("role=\"progressbar\"") && told.contains("aria-valuenow=\"0\"") && told.contains("aria-label=\"Reading progress\""), "{told}");
}

fn long() -> Journey {
    Journey { top: 200.0, height: 4_000.0, view: 800.0, offset: 0.0, line: None, heads: vec![200.0, 1_200.0, 2_600.0, 3_900.0, 4_100.0] }
}

#[test]
fn the_way_is_exact() {
    let long = long();
    assert_eq!(long.at(0.0).share, 0.0);
    assert_eq!(long.at(200.0).share, 0.0);
    assert_eq!(long.at(200.0 + 3_200.0).share, 1.0);
    assert_eq!(long.at(9_000.0).share, 1.0);
    assert!((long.at(200.0 + 1_600.0).share - 0.5).abs() < 1e-9);
    assert_eq!(long.at(long.scroll_for(0.5)).share, 0.5);
    let line = 112.0;
    assert_eq!((long.at(1_200.0 - line - 3.0).now, long.at(1_200.0 - line).now), (0, 1));
    assert_eq!((long.at(2_600.0 - line - 3.0).now, long.at(2_600.0 - line).now), (1, 2));
    assert_eq!(long.at(3_400.0).now, 4);
    let turns: Vec<usize> = (0..=3_400).map(|scroll| long.at(f64::from(scroll)).now).collect();
    assert!((0..5).all(|part| turns.contains(&part)) && turns.windows(2).all(|two| two[1] >= two[0]));
}

#[test]
fn a_short_article_is_read_when_its_last_line_is_seen() {
    let short = Journey { top: 900.0, height: 300.0, view: 800.0, heads: vec![900.0, 1_000.0], ..Journey::default() };
    assert_eq!((short.at(0.0).share, short.at(399.0).share, short.at(400.0).share), (0.0, 0.0, 1.0));
    let none = Journey { top: 0.0, height: 100.0, view: 800.0, ..Journey::default() };
    assert_eq!((none.at(0.0).share, none.at(0.0).now), (1.0, 0));
}

fn desk(set: impl Fn(&mut Readbar<()>)) -> Rc<otttter_components::kit::reader::live::Desk> {
    let mut bar: Readbar<()> = Readbar { parts: Some(ReadParts::from(PARTS)), ..Readbar::default() };
    set(&mut bar);
    bar.desk("u1", Heard::default())
}

#[test]
fn it_tells_once_and_exactly() {
    let said = Rc::new(RefCell::new(Vec::<String>::new()));
    let (one, two, three, four) = (said.clone(), said.clone(), said.clone(), said.clone());
    let desk = desk(move |bar| {
        let (one, two, three, four) = (one.clone(), two.clone(), three.clone(), four.clone());
        bar.onread = Some(sect::bell(move |now: f64| one.borrow_mut().push(format!("read {now}"))));
        bar.onpart = Some(sect::bell(move |now: usize| two.borrow_mut().push(format!("part {now}"))));
        bar.onend = Some(sect::runner(move || three.borrow_mut().push("end".into())));
        bar.ondone = Some(sect::runner(move || four.borrow_mut().push("done".into())));
    });
    let mut heard = Heard::default();
    for top in [0.0, 2_250.0, 2_250.0, 7_000.0, 2_900.0, 7_000.0] {
        let (next, orders) = desk.hear(&heard, News::Told(top, 0.0), 0.0, 800.0);
        orders.calls.into_iter().for_each(|call| call());
        heard = next;
    }
    assert_eq!(*said.borrow(), ["read 25", "part 1", "read 100", "part 3", "end", "done", "read 90", "part 1", "read 100", "part 3", "end"]);
    assert_eq!((told(true, 7_000.0).share, told(true, 999.0).end, told(false, 70.0).end, told(false, 70.0).now), (1.0, false, true, 3));
}

#[test]
fn it_remembers_the_place() {
    let desk = desk(|bar| bar.remember = Some("story".into()));
    let (woke, _) = desk.hear(&Heard::default(), News::Woke(Some("0.430".into())), 0.0, 800.0);
    assert_eq!(woke.offers(), Some(0.43));
    let (far, _) = desk.hear(&woke, News::Far(3_000.0, 200.0), 0.0, 800.0);
    let (gone, orders) = desk.hear(&far, News::Resume, 0.0, 800.0);
    assert_eq!((orders.far, gone.bye), (Some(200.0 + 0.43 * 3_000.0), true));
    let (_, orders) = desk.hear(&gone, News::Told(2_500.0, 0.0), 0.0, 800.0);
    assert_eq!(orders.keep, Some(("story".into(), "0.500 1".into())));
    let (_, early) = desk.hear(&woke, News::Told(10.0, 0.0), 0.0, 800.0);
    assert_eq!(early.keep, None);
    for bad in ["", "nan", "0.99", "0.001", "-3", "seven"] {
        assert_eq!(desk.hear(&Heard::default(), News::Woke(Some(bad.into())), 0.0, 800.0).0.offers(), None, "{bad}");
    }
}

#[test]
fn a_box_goes_back_to_the_chapter() {
    let boxed = desk(|bar| {
        bar.remember = Some("story".into());
        bar.scroller = Some("box".into());
    });
    let (woke, _) = boxed.hear(&Heard::default(), News::Woke(Some("0.430 2".into())), 0.0, 800.0);
    let (_, orders) = boxed.hear(&woke, News::Resume, 0.0, 800.0);
    assert_eq!((orders.go.as_deref(), orders.far, orders.still), (Some("winter"), None, true));
    assert_eq!(boxed.hear(&Heard::default(), News::Woke(Some("0.430 9".into())), 0.0, 800.0).0.offers(), None);
}

#[test]
fn a_pressed_chapter_stays_marked_at_the_end() {
    let page = page(|| readbar!(of: "story", parts: PARTS));
    assert!(page.contains(":root:has([id=\"trade\"]:target)") && page.contains("*(var(--rb-j) - 1))"), "{page}");
    let desk = desk(|_| {});
    let (asked, _) = desk.hear(&Heard { live: true, ..Heard::default() }, News::Asked(Some(2)), 0.0, 800.0);
    assert_eq!(asked.aim, Some(2));
}

#[test]
fn pages_count_and_link_only_where_there_is_something() {
    let view = page(|| readbar!(across, pages, scroller: "stories", parts: ["One", "Two", "Three"], over, color: "white"));
    assert!(!view.contains("<a ") && !view.contains("<button") && view.contains("--rb-p)*2") && view.contains("data-rb-over"), "{view}");
    let linked = page(|| readbar!(pages, parts: [("a1", "One"), ("a2", "Two")]));
    assert!(linked.contains("href=\"#a2\""));
}

#[test]
fn it_can_go_when_the_article_is_gone() {
    let view = page(|| readbar!(of: "story", leave));
    assert!(view.contains("data-rb-since") && !view.contains("data-rb-swift"));
}

#[test]
fn keys_walk_and_rest_while_typing() {
    let desk = desk(|bar| bar.look.words.push("keys"));
    let heard = Heard { live: true, now: 1, ..Heard::default() };
    let go = |heard: &Heard, by: i32| desk.hear(heard, News::Step(by), 0.0, 800.0).1.go;
    assert_eq!((go(&heard, 1).as_deref(), go(&heard, -1).as_deref()), (Some("winter"), Some("start")));
    assert_eq!(go(&Heard { typing: true, ..heard }, 1), None);
    let asked = |to: usize| desk.hear(&Heard { now: 1, ..Heard::default() }, News::Asked(Some(to)), 0.0, 800.0).1.go;
    assert_eq!((asked(3).as_deref(), asked(1)), (Some("end"), None));
}

#[test]
fn it_measures_without_scroll_timelines() {
    let desk = desk(|_| {});
    let mut heard = Heard { live: true, ..Heard::default() };
    for (at, size) in [200.0, 4_000.0, 200.0, 1_200.0, 2_600.0, 3_900.0].into_iter().enumerate() {
        heard = desk.hear(&heard, News::Size(at, size), 1_800.0, 800.0).0;
    }
    let place = heard.place.clone().unwrap();
    assert_eq!((place.share, place.now, heard.now), (0.5, 1, 1));
}

#[test]
fn only_what_is_drawn_draws_again() {
    let desk = desk(|bar| bar.remember = Some("story".into()));
    let live = Heard { live: true, ..Heard::default() };
    let (one, _) = desk.hear(&live, News::Told(2_301.0, 0.0), 0.0, 800.0);
    let (two, _) = desk.hear(&one, News::Told(2_309.0, 0.0), 0.0, 800.0);
    let (three, _) = desk.hear(&two, News::Told(4_309.0, 0.0), 0.0, 800.0);
    assert!(one != two && one.seen(false) == two.seen(false) && two.seen(false) != three.seen(false));
    assert!(one.seen(true) == two.seen(true) && one.seen(true).share == 0.3);
}

#[test]
fn it_follows_in_css_where_timelines_are_missing() {
    let chase = "(not (animation-timeline:scroll())) and (anchor-name:--a)";
    for view in [page(|| readbar!()), page(|| readbar!(bottom, gradient)), page(|| readbar!(of: "story", parts: PARTS)), page(|| readbar!(percent))] {
        assert!(view.contains(chase) && !view.contains(" on") && !view.contains("ot-rb-gauge\""), "{view}");
    }
    for view in [page(|| readbar!(inside)), page(|| readbar!(ring)), page(|| readbar!(inline, value: 40))] {
        assert!(!view.contains("position-visibility"), "{view}");
    }
}

#[test]
fn a_ring_makes_room_on_a_phone() {
    assert!(page(|| readbar!(ring)).contains("data-rb-duck"));
    for view in [page(|| readbar!(ring, stay)), page(|| readbar!(ring, inline)), page(|| readbar!(ring, shy)), page(|| readbar!(pill))] {
        assert!(!view.contains("data-rb-duck=\""), "{view}");
    }
}

#[test]
fn it_speaks_fifteen_languages() {
    let words = [Word::Name, Word::Parts, Word::Left, Word::Done, Word::Top, Word::Resume, Word::Next, Word::Close];
    assert_eq!(CODES, 15);
    for code in (0..CODES).map(code) {
        for word in words {
            assert!(!say(Some(code), word).trim().is_empty(), "{code}");
        }
        assert!(say(Some(code), Word::Left).contains("{n}") && say(Some(code), Word::Resume).contains("{n}"), "{code}");
    }
    assert_eq!(around("noch {n} Min."), ("noch ", " Min."));
    assert_eq!(say(Some("pt-BR"), Word::Next), say(Some("pt"), Word::Next));
    assert_eq!(say(Some("xx"), Word::Next), say(None, Word::Next));
}

#[test]
fn every_color_can_be_read() {
    let over = |color: Rgba, other: Rgba, least: f64, what: &str| assert!(color.contrast(other) >= least, "{what} {} {}", color.hex(), color.contrast(other));
    for color in Color::ALL {
        let dye = Dye::of(color);
        for (at, dark) in [false, true].into_iter().enumerate() {
            over(dye.pair()[at], groove(dark), 3.0, color.name());
            over(dye.deep().pair()[at], paper(dark), 4.5, color.name());
            over(dye.base().on().pair()[at], dye.base().pair()[at], 4.5, color.name());
        }
    }
}

#[test]
fn anything_reasonable_is_a_part() {
    assert_eq!(ReadPart::from("What stayed"), ReadPart { id: "what-stayed".into(), name: "What stayed".into(), minutes: None });
    assert_eq!(ReadPart::from(("#winter", "Winter", 3)).minutes, Some(3.0));
    assert_eq!(ReadPart::from(("a\"]{}", "Bad", f64::NAN)), ReadPart { id: "a]".into(), name: "Bad".into(), minutes: None });
    assert_eq!(ReadAfter::from("300px").0, Since::Pixels(300.0));
    assert_eq!(ReadAfter::from(300).0, Since::Pixels(300.0));
    assert_eq!(ReadAfter::from("#hero").0, Since::Gone("hero".into()));
}

#[test]
fn a_course_names_every_line_once() {
    let course = Course { track: Track::Article("story".into()), parts: vec!["a".into(), "b".into(), "a".into()], weights: vec![1.0; 3], across: false, offset: 0.0, line: None, since: Since::Gone("story".into()), leave: false, pages: false };
    let lines = course.lines();
    assert_eq!((lines.matches("[id=\"story\"]").count(), lines.matches("[id=\"a\"]").count(), lines.matches("[id=\"b\"]").count()), (1, 1, 1));
    assert_eq!(course.animation().matches("linear both").count(), 6);
    assert!(Course { track: Track::Value(0.4), since: Since::Always, ..course }.lines().is_empty());
}
