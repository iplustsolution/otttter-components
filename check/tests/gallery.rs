#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::film::Deed as Playing;
use otttter_components::kit::gallery::live::Axis;
use otttter_components::kit::gallery::math::{fit, glide, limit, middle, pan, pinch, roll, rubber, step, swipe, twice, zoom_at, Seen, View, MOST};
use otttter_components::kit::gallery::place::{bento, grid, honeycomb, justified, masonry, mosaic, nearest, sheet_at, sheets, spans, spiral, Piece, Plan, Rect};
use otttter_components::kit::gallery::{asks, bells, likes, opens, Album, Deed, GalleryShots, Kit};
use otttter_components::kit::many::lister;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Gallery;
use otttter_components::{btn, gallery, pictured, Pictured};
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
        assert!(!css.contains("ROOT") && !css.contains("BOX") && !css.contains("SPRING"));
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

fn count(html: &str, needle: &str) -> usize {
    bare(html).matches(needle).count()
}

fn shots() -> Vec<Pictured> {
    vec![
        pictured("/a.jpg").id("a").title("Lake").text("At dawn").size(1600, 900).tags(["water", "dawn"]).date("2026-05-02").likes(3).author("Ada").fact("Camera", "X100"),
        pictured("/b.jpg").id("b").title("Hills").size(800, 1200).tag("land").date("2026-04-20").likes(9),
        pictured("/c.jpg").id("c").title("Town").size(1000, 1000).tag("city").date("2026-05-09").likes(1),
        pictured("/d.jpg").id("d").title("Bay").size(1200, 800).tag("water").date("2025-12-01"),
        pictured("/e.jpg").id("e").alt("A quiet road").size(900, 900).tag("land"),
    ]
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Album,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Gallery<()>)) -> Hand {
        let mut p = Gallery::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Gallery::<()>::WORDS));
        p.images = Some(GalleryShots(shots()));
        p.screen = Some((1000.0, 800.0));
        p.onlike = Some(likes(|key, on| hear(format!("like {key} {on}"))));
        p.ondelete = Some(lister(|keys| hear(format!("gone {}", keys.join(" ")))));
        p.onorder = Some(lister(|keys| hear(format!("order {}", keys.join(" ")))));
        p.onselect = Some(lister(|keys| hear(format!("chosen {}", keys.join(" ")))));
        p.onopen = Some(opens(|at| hear(format!("open {at}"))));
        p.oncover = Some(bells(|key| hear(format!("cover {key}"))));
        p.onact = Some(asks(|name, keys| hear(format!("{name} {}", keys.join(" ")))));
        set(&mut p);
        Hand { kit: Kit::new(p, "u1").0, mind: Mind::default(), now: Album::default() }
    }

    fn act(&mut self, deed: Deed, press: &Press) -> Vec<(u32, Act)> {
        let Deeds { value, calls, later, .. } = self.kit.act(&mut self.mind, &self.now, &Act::Gallery(deed), press);
        self.now = value.unwrap_or_else(|| self.now.clone());
        calls.into_iter().for_each(|call| call());
        later
    }

    fn does(&mut self, deed: Deed) -> Vec<(u32, Act)> {
        self.act(deed, &Press::default())
    }

    fn runs(&mut self, later: Vec<(u32, Act)>) {
        for (_, act) in later {
            if let Act::Gallery(deed) = act {
                self.does(deed);
            }
        }
    }

    fn at(&mut self, deed: Deed, x: f64, y: f64) -> Vec<(u32, Act)> {
        self.act(deed, &Press { page: (x, y), buttons: 1, ..Press::default() })
    }

    fn key(&mut self, key: &str) -> Vec<(u32, Act)> {
        self.act(Deed::Key(true), &Press { key: key.into(), ..Press::default() })
    }

    fn drag(&mut self, path: &[(f64, f64)]) -> Vec<(u32, Act)> {
        self.at(Deed::Down, path[0].0, path[0].1);
        path[1..].iter().for_each(|(x, y)| {
            self.at(Deed::Move, *x, *y);
        });
        let (x, y) = path[path.len() - 1];
        self.at(Deed::Up, x, y)
    }

    fn open(&mut self, at: usize) {
        self.does(Deed::Open(at));
        self.does(Deed::Toggled);
        self.act(Deed::Corner, &Press { page: (0.0, 0.0), ..Press::default() });
    }

    fn shown(&self) -> String {
        self.kit.shown(&self.now, &self.mind.gallery).0.iter().map(|at| self.kit.keys[*at].clone()).collect()
    }

    fn draw(&self) -> String {
        fn text(part: &otttter_components::kit::tick::Part<()>, out: &mut String) {
            out.push_str(&format!("<{}", part.tag));
            part.attrs.iter().for_each(|(name, value)| out.push_str(&format!(" {name}=\"{value}\"")));
            out.push('>');
            for kid in &part.kids {
                match kid {
                    otttter_components::kit::tick::Kid::Text(words) => out.push_str(words),
                    otttter_components::kit::tick::Kid::Part(part) => text(part, out),
                    _ => {}
                }
            }
        }
        let slots = otttter_components::kit::tick::Slots { kids: Vec::new(), reveal: None, panels: Vec::new() };
        let mut out = String::new();
        text(&self.kit.draw::<()>(&self.mind, &self.now, slots), &mut out);
        out
    }
}

fn clips() -> GalleryShots {
    GalleryShots(vec![pictured("/a.jpg").id("a"), pictured("/b.jpg").id("b").title("Waves").video("/b.mp4"), pictured("/c.jpg").id("c")])
}

#[test]
fn a_video_in_a_gallery_has_our_player() {
    let mut hand = Hand::new(&[], |p| p.images = Some(clips()));
    hand.open(0);
    assert!(hand.mind.film.is_none() && !hand.draw().contains("<video"));
    hand.does(Deed::Go(1));
    let html = hand.draw();
    assert!(html.contains("ot-vp-bar") && html.contains("ot-gl-frame") && !html.contains(" controls") && hand.kit.waits(&hand.mind, &hand.now));
    let film = |hand: &mut Hand, deed: Playing, press: Press| hand.now = hand.kit.act(&mut hand.mind, &hand.now, &Act::Film(deed), &press).value.unwrap_or_default();
    film(&mut hand, Playing::Wake, Press::default());
    assert!(!hand.kit.waits(&hand.mind, &hand.now));
    hand.drag(&[(500.0, 300.0), (300.0, 300.0)]);
    assert_eq!(hand.now.at, 2);
    hand.does(Deed::Go(-1));
    assert!(hand.now.at == 1 && hand.kit.waits(&hand.mind, &hand.now));
    hand.at(Deed::Down, 500.0, 300.0);
    film(&mut hand, Playing::Stir, Press { page: (420.0, 300.0), buttons: 1, ..Press::default() });
    assert!(hand.mind.gallery.pull.0 < -50.0);
    hand.does(Deed::Cancel);
    film(&mut hand, Playing::Face(0), Press::default());
    assert!(hand.mind.film.as_ref().is_some_and(|seat| !seat.mood.on));
    film(&mut hand, Playing::Key, Press { key: "Escape".into(), ..Press::default() });
    assert!(!hand.mind.gallery.open && hand.mind.film.is_none() && !hand.draw().contains("<video"));
    let mut hand = Hand::new(&["inline"], |p| p.images = Some(clips()));
    hand.now.at = 1;
    let html = hand.draw();
    assert!(html.contains(" controls") && html.contains("data-style=\"minimal\"") && hand.kit.waits(&hand.mind, &hand.now));
    film(&mut hand, Playing::Wake, Press::default());
    assert!(!hand.draw().contains(" controls"));
    hand.does(Deed::Play);
    film(&mut hand, Playing::Finish, Press::default());
    assert_eq!(hand.now.at, 2);
    heard();
}

const ROOM: (f64, f64) = (1000.0, 600.0);

fn view() -> View {
    View::even(ROOM)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_picture_fits_the_room_whole_filled_and_turned() {
    assert_eq!(fit(ROOM, Some((2000.0, 1000.0)), false, false), (1000.0, 500.0));
    assert_eq!(fit(ROOM, Some((2000.0, 1000.0)), false, true), (1200.0, 600.0));
    assert_eq!(fit(ROOM, Some((2000.0, 1000.0)), true, false), (300.0, 600.0));
    assert_eq!(fit(ROOM, None, false, false), ROOM);
    assert_eq!(fit(ROOM, Some((0.0, 10.0)), false, false), ROOM);
}

#[test]
fn zoom_keeps_the_point_under_the_pointer_and_stays_inside_its_limits() {
    let fitted = (1000.0, 600.0);
    let seen = zoom_at(Seen::default(), 2.0, (200.0, 100.0), view(), fitted);
    assert_eq!(seen, Seen { zoom: 2.0, x: -200.0, y: -100.0 });
    let point = |seen: Seen, at: (f64, f64)| ((at.0 - seen.x) / seen.zoom, (at.1 - seen.y) / seen.zoom);
    let more = zoom_at(seen, 3.0, (200.0, 100.0), view(), fitted);
    let (a, b) = (point(seen, (200.0, 100.0)), point(more, (200.0, 100.0)));
    assert!(near(a.0, b.0) && near(a.1, b.1));
    assert_eq!(zoom_at(seen, 99.0, (0.0, 0.0), view(), fitted).zoom, MOST);
    assert_eq!(zoom_at(seen, 0.2, (300.0, 0.0), view(), fitted), Seen::default());
    let far = limit(Seen { zoom: 2.0, x: 9999.0, y: -9999.0 }, view(), fitted);
    assert_eq!((far.x, far.y), (500.0, -300.0));
    let thin = limit(Seen { zoom: 2.0, x: 400.0, y: 50.0 }, view(), (300.0, 600.0));
    assert_eq!((thin.x, thin.y), (0.0, 50.0));
    assert_eq!(limit(Seen { zoom: f64::NAN, x: 4.0, y: 4.0 }, view(), fitted), Seen::default());
}

#[test]
fn limits_follow_a_view_that_is_not_even() {
    let view = View { left: 500.0, right: 500.0, top: 300.0, bottom: 400.0 };
    let low = limit(Seen { zoom: 2.0, x: 0.0, y: -9999.0 }, view, (1000.0, 600.0));
    let high = limit(Seen { zoom: 2.0, x: 0.0, y: 9999.0 }, view, (1000.0, 600.0));
    assert_eq!((low.y, high.y), (-200.0, 300.0));
}

#[test]
fn dragging_past_an_edge_pulls_back_like_rubber_and_a_flick_glides_inside() {
    assert_eq!(rubber(50.0, (-100.0, 100.0)), 50.0);
    assert!(near(rubber(200.0, (-100.0, 100.0)), 135.0));
    assert!(near(rubber(-200.0, (-100.0, 100.0)), -135.0));
    let start = Seen { zoom: 2.0, x: 0.0, y: 0.0 };
    let past = pan(start, (700.0, 0.0), view(), (1000.0, 600.0));
    assert!(past.x > 500.0 && past.x < 700.0);
    assert_eq!(limit(past, view(), (1000.0, 600.0)).x, 500.0);
    assert_eq!(glide(start, (20.0, 0.0), view(), (1000.0, 600.0)).x, 140.0);
    assert_eq!(glide(start, (400.0, 0.0), view(), (1000.0, 600.0)).x, 500.0);
}

#[test]
fn a_swipe_needs_way_or_speed_and_can_be_taken_back() {
    assert_eq!(swipe(-300.0, 0.0, 1000.0), 1);
    assert_eq!(swipe(300.0, 0.0, 1000.0), -1);
    assert_eq!(swipe(-60.0, 0.0, 1000.0), 0);
    assert_eq!(swipe(-60.0, -30.0, 1000.0), 1);
    assert_eq!(swipe(-300.0, 25.0, 1000.0), 0);
    assert_eq!(swipe(-12.0, -40.0, 1000.0), 0);
}

#[test]
fn two_fingers_zoom_around_their_middle_and_move_the_picture() {
    let fitted = (1000.0, 600.0);
    let from = ((-50.0, 0.0), (50.0, 0.0));
    let apart = pinch(Seen::default(), from, ((-100.0, 0.0), (100.0, 0.0)), view(), fitted);
    assert_eq!(apart, Seen { zoom: 2.0, x: 0.0, y: 0.0 });
    let moved = pinch(Seen::default(), from, ((0.0, 20.0), (200.0, 20.0)), view(), fitted);
    assert_eq!((moved.zoom, moved.x, moved.y), (2.0, 100.0, 20.0));
    assert_eq!(pinch(apart, from, ((-5.0, 0.0), (5.0, 0.0)), view(), fitted), Seen::default());
    assert_eq!(middle((0.0, 0.0), (10.0, 20.0)), (5.0, 10.0));
}

#[test]
fn a_double_tap_goes_to_real_size_or_back() {
    assert_eq!(twice(Seen { zoom: 2.0, x: 0.0, y: 0.0 }, view(), None, ROOM), 1.0);
    assert_eq!(twice(Seen::default(), view(), Some((3000.0, 1800.0)), ROOM), 3.0);
    assert_eq!(twice(Seen::default(), view(), Some((9000.0, 1800.0)), ROOM), 4.0);
    assert_eq!(twice(Seen::default(), view(), None, ROOM), 2.0);
    assert!(roll(-100.0) > 1.0 && roll(100.0) < 1.0 && near(roll(-100.0) * roll(100.0), 1.0));
}

#[test]
fn steps_go_round_or_stop_at_the_ends() {
    assert_eq!(step(4, 1, 5, true), Some(0));
    assert_eq!(step(0, -1, 5, true), Some(4));
    assert_eq!(step(4, 1, 5, false), None);
    assert_eq!(step(0, -1, 5, false), None);
    assert_eq!(step(0, 1, 1, true), None);
    assert_eq!(step(0, 1, 0, true), None);
}

fn pieces(ratios: &[f64]) -> Vec<Piece> {
    ratios.iter().map(|ratio| Piece { ratio: *ratio, span: (1, 1) }).collect()
}

fn overlap(rects: &[Rect], wide: f64) -> bool {
    let edge = |rect: &Rect| (rect.x.at(wide), rect.y.at(wide), rect.x.at(wide) + rect.w.at(wide), rect.y.at(wide) + rect.h.at(wide));
    rects.iter().enumerate().any(|(at, a)| {
        rects[at + 1..].iter().any(|b| {
            let (a, b) = (edge(a), edge(b));
            a.0 < b.2 - 0.5 && b.0 < a.2 - 0.5 && a.1 < b.3 - 0.5 && b.1 < a.3 - 0.5
        })
    })
}

#[test]
fn masonry_keeps_the_order_across_and_balances_the_columns() {
    let ratios = [1.0, 0.5, 2.0, 1.5, 0.8, 1.0, 0.7, 1.3, 1.0, 0.6, 1.8, 1.0];
    let (rects, tall) = masonry(&pieces(&ratios), 3, 10.0, 0.0, 1000.0);
    assert_eq!(rects[..3].iter().map(|rect| rect.col).collect::<Vec<_>>(), [0, 1, 2]);
    assert!(!overlap(&rects, 1000.0));
    let mut ends = [0.0f64; 3];
    rects.iter().for_each(|rect| ends[rect.col] = ends[rect.col].max(rect.y.at(1000.0) + rect.h.at(1000.0)));
    let (low, high) = (ends.iter().copied().fold(f64::MAX, f64::min), ends.iter().copied().fold(0.0, f64::max));
    assert!(high - low < 700.0 && near(tall.at(1000.0), high));
    rects.windows(2).for_each(|pair| assert!(pair[1].y.at(1000.0) + 700.0 > pair[0].y.at(1000.0)));
}

#[test]
fn justified_rows_fill_the_width_and_the_last_one_is_not_blown_up() {
    let ratios = [1.5, 0.7, 1.0, 1.8, 1.2, 0.8, 1.5, 1.0, 0.7, 1.4, 1.0];
    let (rects, _) = justified(&pieces(&ratios), 200.0, 8.0, 0.0, 1000.0);
    assert!(!overlap(&rects, 1000.0));
    let mut rows: Vec<(f64, f64, f64)> = Vec::new();
    for rect in &rects {
        let (y, end, tall) = (rect.y.at(1000.0), rect.x.at(1000.0) + rect.w.at(1000.0), rect.h.at(1000.0));
        match rows.last_mut().filter(|row| near(row.0, y)) {
            Some(row) => row.1 = end,
            None => rows.push((y, end, tall)),
        }
    }
    let last = rows.len() - 1;
    assert!(rows.len() > 1);
    rows[..last].iter().for_each(|row| assert!(near(row.1, 1000.0) && row.2 > 120.0 && row.2 < 320.0, "{row:?}"));
    assert!(rows[last].2 <= 250.0);
    let (one, _) = justified(&pieces(&[1.0]), 200.0, 8.0, 0.0, 1000.0);
    assert_eq!(one[0].h.at(1000.0), 200.0);
}

#[test]
fn bento_mosaic_and_spiral_leave_no_holes() {
    let area = |rects: &[Rect]| rects.iter().map(|rect| rect.w.at(1000.0) * rect.h.at(1000.0)).sum::<f64>();
    for many in 1..24 {
        for cols in [2, 3, 4] {
            let pieces: Vec<Piece> = spans(many).into_iter().map(|span| Piece { ratio: 1.0, span }).collect();
            let (rects, tall) = bento(&pieces, cols, 0.0, 1.0);
            assert_eq!(rects.len(), many);
            assert!(!overlap(&rects, 1000.0), "{many} {cols}");
            let full = area(&rects) / (tall.at(1000.0) * 1000.0);
            assert!(full > 0.99, "{many} pictures in {cols} columns fill {full}");
        }
    }
    for many in 1..=9 {
        let (rects, tall) = spiral(many, 0.0, false);
        assert!(!overlap(&rects, 1000.0) && near(area(&rects) / 1000.0, tall.at(1000.0)), "{many}");
        let (rects, _) = mosaic(many, 6.0, many % 2 == 0);
        assert!(rects.len() == many && !overlap(&rects, 1000.0));
    }
}

#[test]
fn grids_and_honeycombs_sit_in_rows() {
    let (rects, tall) = grid(5, 2, 10.0, 1.0, 20.0);
    assert_eq!((rects[4].x.at(210.0), rects[4].y.at(210.0), tall.at(210.0)), (0.0, 260.0, 380.0));
    assert_eq!(grid(0, 2, 10.0, 1.0, 0.0).1.at(400.0), 0.0);
    let (rects, _) = honeycomb(5, 3, 0.0);
    assert_eq!(rects.iter().map(|rect| rect.x.at(300.0).round()).collect::<Vec<_>>(), [0.0, 100.0, 200.0, 50.0, 150.0]);
}

#[test]
fn every_width_has_its_own_sheet_and_a_point_finds_its_tile() {
    let plan = Plan { lay: "grid", cols: 4, min: 150.0, gap: 10.0, ratio: 1.0, row: 200.0, foot: 0.0 };
    let all = sheets(&plan, &pieces(&[1.0; 8]));
    let across = |wide: f64| sheet_at(&all, wide).map(|sheet| sheet.rects.iter().filter(|rect| rect.y.at(wide) == 0.0).count());
    assert_eq!([across(200.0), across(320.0), across(480.0), across(2000.0)], [Some(1), Some(2), Some(3), Some(4)]);
    let sheet = sheet_at(&all, 630.0).expect("a sheet");
    assert_eq!(nearest(sheet, 630.0, (10.0, 10.0)), Some(0));
    assert_eq!(nearest(sheet, 630.0, (600.0, 200.0)), Some(7));
    assert_eq!(nearest(sheet, 630.0, (-900.0, 9000.0)), Some(4));
}

#[test]
fn the_viewer_steps_round_jumps_and_tells() {
    let mut hand = Hand::new(&[], |_| {});
    hand.open(1);
    assert_eq!((hand.now.at, hand.mind.gallery.open), (1, true));
    assert_eq!(heard(), ["open 1"]);
    hand.key("ArrowRight");
    hand.key("ArrowRight");
    hand.key("ArrowRight");
    hand.key("ArrowRight");
    assert_eq!((hand.now.at, hand.mind.gallery.spin), (0, 5));
    hand.key("End");
    assert_eq!(hand.now.at, 4);
    hand.key("Home");
    assert_eq!(hand.now.at, 0);
    hand.does(Deed::Jump(3));
    assert_eq!((hand.now.at, hand.mind.gallery.left.is_some()), (3, true));
    hand.key("Escape");
    assert!(!hand.mind.gallery.open);
    heard();
    let mut ends = Hand::new(&["ends"], |_| {});
    ends.open(4);
    ends.key("ArrowRight");
    assert_eq!(ends.now.at, 4);
    ends.does(Deed::Go(1));
    assert_eq!(ends.mind.said, "That was the last picture");
    heard();
}

#[test]
fn a_flick_turns_the_page_and_a_slow_short_pull_does_not() {
    let mut hand = Hand::new(&[], |_| {});
    hand.open(0);
    let later = hand.drag(&[(500.0, 300.0), (470.0, 302.0), (430.0, 303.0)]);
    assert_eq!(hand.now.at, 1);
    assert!(hand.mind.gallery.slid);
    hand.runs(later);
    assert!(!hand.mind.gallery.slid);
    hand.drag(&[(500.0, 300.0), (490.0, 300.0), (480.0, 300.0), (475.0, 300.0), (474.5, 300.0)]);
    assert_eq!(hand.now.at, 1);
    hand.drag(&[(300.0, 300.0), (500.0, 300.0), (640.0, 300.0)]);
    assert_eq!(hand.now.at, 0);
    hand.at(Deed::Down, 300.0, 300.0);
    hand.at(Deed::Move, 330.0, 300.0);
    assert_eq!(hand.mind.gallery.hold.and_then(|hold| hold.axis), Some(Axis::Side));
    hand.act(Deed::Move, &Press { page: (400.0, 300.0), buttons: 0, ..Press::default() });
    assert_eq!((hand.mind.gallery.hold, hand.mind.gallery.pull), (None, (0.0, 0.0)));
    heard();
}

#[test]
fn a_pull_down_closes_and_opens_again_later() {
    let mut hand = Hand::new(&[], |_| {});
    hand.open(0);
    let later = hand.drag(&[(500.0, 200.0), (500.0, 260.0), (502.0, 390.0)]);
    assert!(hand.mind.gallery.shut && !hand.mind.gallery.open);
    assert!(hand.draw().contains("popover=\"manual\""));
    hand.runs(later);
    assert!(!hand.mind.gallery.shut);
    assert!(hand.draw().contains("popover=\"auto\""));
    heard();
}

#[test]
fn taps_double_taps_wheel_and_keys_zoom() {
    let mut hand = Hand::new(&[], |_| {});
    hand.open(0);
    let later = hand.at(Deed::Tap, 500.0, 300.0);
    hand.runs(later);
    assert!(hand.mind.gallery.quiet);
    hand.at(Deed::Tap, 500.0, 300.0);
    hand.at(Deed::Tap, 500.0, 300.0);
    assert!(hand.mind.gallery.seen.zoom >= 2.0);
    hand.drag(&[(500.0, 300.0), (400.0, 300.0), (400.0, 300.0)]);
    assert!(hand.mind.gallery.seen.x < -50.0 && hand.now.at == 0);
    let before = hand.mind.gallery.seen.x;
    hand.key("ArrowLeft");
    assert!(hand.mind.gallery.seen.x > before && hand.now.at == 0);
    hand.key("0");
    assert_eq!(hand.mind.gallery.seen, Seen::default());
    hand.act(Deed::Wheel, &Press { page: (500.0, 300.0), delta: -100.0, ..Press::default() });
    assert!(hand.mind.gallery.seen.zoom > 1.3);
    hand.act(Deed::Wheel, &Press { page: (500.0, 300.0), delta: -100.0, command: true, ..Press::default() });
    assert!(hand.mind.gallery.seen.zoom < 1.5);
    hand.key("-");
    hand.key("+");
    assert!(hand.mind.gallery.seen.zoom > 1.5);
    hand.act(Deed::Key(true), &Press { key: "f".into(), command: true, ..Press::default() });
    assert!(!hand.mind.gallery.fill);
    hand.key("f");
    assert!(hand.mind.gallery.fill);
    heard();
}

#[test]
fn the_overview_takes_the_keyboard_and_gives_it_back() {
    let mut hand = Hand::new(&[], |_| {});
    hand.open(0);
    let mut focus = |deed: Deed, key: &str| {
        let Deeds { value, focus, .. } = hand.kit.act(&mut hand.mind, &hand.now, &Act::Gallery(deed), &Press { key: key.into(), ..Press::default() });
        hand.now = value.unwrap_or_else(|| hand.now.clone());
        (focus.unwrap_or_default(), hand.mind.gallery.all, hand.now.at)
    };
    let (id, on, _) = focus(Deed::Key(true), "g");
    assert!(on && id.ends_with("-all"));
    let (id, on, at) = focus(Deed::Jump(2), "");
    assert!(!on && at == 2 && id.ends_with("-stage"));
    assert_eq!(focus(Deed::Jump(1), "").0, "");
    heard();
}

#[test]
fn a_pan_let_go_outside_the_window_settles_inside_its_limits() {
    let mut hand = Hand::new(&["inline"], |_| {});
    hand.at(Deed::Corner, 100.0, 100.0);
    hand.at(Deed::Middle, 400.0, 300.0);
    hand.does(Deed::Zoom(1));
    let still = hand.mind.gallery.seen;
    hand.at(Deed::Down, 400.0, 300.0);
    hand.at(Deed::Move, 1400.0, 300.0);
    let far = hand.mind.gallery.seen.x;
    hand.act(Deed::Move, &Press { page: (500.0, 300.0), buttons: 0, ..Press::default() });
    let back = hand.mind.gallery.seen;
    assert!(back.zoom == still.zoom && back.x < far && back.x > 0.0 && hand.mind.gallery.hold.is_none());
    hand.does(Deed::Filled);
    assert!(hand.mind.gallery.full && !hand.mind.gallery.seen.near() && hand.mind.gallery.mid.is_none());
    hand.does(Deed::Filled);
    assert!(!hand.mind.gallery.full);
    heard();
}

#[test]
fn two_fingers_pinch() {
    let mut hand = Hand::new(&[], |_| {});
    hand.open(0);
    hand.at(Deed::Down, 450.0, 300.0);
    hand.does(Deed::Finger);
    hand.at(Deed::Down, 550.0, 300.0);
    assert!(hand.mind.gallery.pinch.is_some());
    hand.at(Deed::Touch, 400.0, 300.0);
    hand.at(Deed::Move, 600.0, 300.0);
    assert!(near(hand.mind.gallery.seen.zoom, 2.0));
    hand.at(Deed::Up, 600.0, 300.0);
    assert!(hand.mind.gallery.pinch.is_none() && hand.mind.gallery.hold.is_none());
    heard();
}

#[test]
fn the_slideshow_plays_pauses_and_ends() {
    let mut hand = Hand::new(&["ends"], |_| {});
    hand.open(3);
    assert!(!hand.draw().contains("ot-gl-pace\""));
    hand.key(" ");
    assert!(hand.draw().contains("ot-gl-pace\""));
    hand.does(Deed::Next);
    assert_eq!(hand.now.at, 4);
    hand.does(Deed::Next);
    assert_eq!((hand.now.at, hand.mind.gallery.play), (4, Some(false)));
    heard();
}

#[test]
fn filter_search_and_sort_choose_what_shows() {
    let mut hand = Hand::new(&["filter", "search", "sort", "like"], |_| {});
    assert_eq!(hand.shown(), "abcde");
    hand.does(Deed::Tag("water".into()));
    assert_eq!((hand.shown().as_str(), hand.mind.said.as_str()), ("ad", "2 pictures"));
    hand.does(Deed::Tag("water".into()));
    hand.act(Deed::Seek, &Press { value: "quiet road".into(), ..Press::default() });
    assert_eq!(hand.shown(), "e");
    hand.does(Deed::Wipe);
    hand.does(Deed::Sort(2));
    assert_eq!(hand.shown(), "edbac");
    hand.does(Deed::Sort(1));
    assert_eq!(hand.shown(), "cabde");
    hand.does(Deed::Sort(0));
    hand.does(Deed::Like(2));
    hand.does(Deed::Tag("\u{2665}".into()));
    assert_eq!(hand.shown(), "c");
    assert_eq!(heard(), ["like c true"]);
    hand.act(Deed::Seek, &Press { value: "zzz".into(), ..Press::default() });
    assert!(hand.draw().contains("No picture fits"));
}

#[test]
fn choosing_deleting_and_undo() {
    let mut hand = Hand::new(&["select", "delete"], |_| {});
    hand.does(Deed::Pick(0));
    hand.act(Deed::Pick(2), &Press { shift: true, ..Press::default() });
    assert_eq!(hand.now.chosen, ["a", "b", "c"]);
    hand.does(Deed::Pick(1));
    assert_eq!(hand.now.chosen, ["a", "c"]);
    hand.does(Deed::Ask("Send".into()));
    assert_eq!(heard(), ["chosen a", "chosen a b c", "chosen a c", "Send a c"]);
    let later = hand.does(Deed::KillAll);
    assert_eq!((hand.shown().as_str(), hand.now.chosen.len()), ("bde", 0));
    hand.does(Deed::Undo);
    assert_eq!(hand.shown(), "abcde");
    hand.runs(later);
    assert!(heard().is_empty());
    let later = hand.does(Deed::Kill(3));
    hand.runs(later);
    assert_eq!(heard(), ["gone d"]);
    assert_eq!(hand.shown(), "abce");
    hand.does(Deed::Kill(0));
    hand.does(Deed::Kill(1));
    assert_eq!(heard(), ["gone a"]);
}

#[test]
fn a_tile_is_dragged_to_a_new_place_and_moved_by_keys() {
    let mut hand = Hand::new(&["reorder"], |p| p.cols = Some(5.into()));
    hand.act(Deed::Start, &Press { page: (0.0, 0.0), ..Press::default() });
    hand.act(Deed::Edge, &Press { page: (1000.0, 0.0), ..Press::default() });
    hand.at(Deed::Grab(0), 50.0, 50.0);
    hand.at(Deed::Drag, 52.0, 50.0);
    assert!(hand.mind.gallery.drag.is_none());
    hand.at(Deed::Drag, 500.0, 60.0);
    assert_eq!(hand.shown(), "bcade");
    assert!(hand.draw().contains("data-held"));
    let later = hand.at(Deed::Drop, 500.0, 60.0);
    assert_eq!((hand.shown().as_str(), hand.now.order.join("")), ("bcade", "bcade".to_string()));
    hand.runs(later);
    hand.act(Deed::Step(0), &Press { key: "ArrowRight".into(), ..Press::default() });
    assert_eq!((hand.shown().as_str(), hand.mind.said.as_str()), ("bcdae", "Moved to place 4 of 5"));
    assert_eq!(heard(), ["order b c a d e", "order b c d a e"]);
    hand.at(Deed::Grab(0), 50.0, 50.0);
    hand.at(Deed::Drag, 900.0, 60.0);
    hand.does(Deed::Abort);
    assert_eq!(hand.shown(), "bcdae");
}

#[test]
fn more_pictures_covers_and_the_stack() {
    let mut hand = Hand::new(&["cover"], |p| p.more = Some(2.into()));
    assert_eq!(hand.shown(), "ab");
    hand.does(Deed::More);
    assert_eq!(hand.shown(), "abcd");
    hand.does(Deed::Cover(1));
    assert_eq!(heard(), ["cover b"]);
    let mut stack = Hand::new(&["stack"], |_| {});
    let throw = |hand: &mut Hand, to: f64| {
        let at = |x: f64| Press { page: (x, 10.0), buttons: 1, ..Press::default() };
        hand.act(Deed::Deck("down"), &at(200.0));
        hand.act(Deed::Deck("move"), &at((200.0 + to) / 2.0));
        hand.act(Deed::Deck("up"), &at(to))
    };
    let later = throw(&mut stack, 420.0);
    assert_eq!((stack.now.at, stack.mind.gallery.flown.len()), (1, 1));
    stack.runs(later);
    assert!(stack.mind.gallery.flown.is_empty());
    throw(&mut stack, 206.0);
    assert_eq!(stack.now.at, 1);
    stack.does(Deed::Throw(false));
    assert_eq!(stack.now.at, 0);
    heard();
}

#[test]
fn choices_are_remembered() {
    let mut hand = Hand::new(&["like"], |p| p.remember = Some("album".into()));
    hand.does(Deed::Like(1));
    hand.does(Deed::Sort(2));
    hand.does(Deed::Tag("land".into()));
    let text = hand.kit.save(&hand.mind, &hand.now);
    let mut mind = Mind::default();
    let back = hand.kit.load(&mut mind, &text);
    assert_eq!((back.liked, back.tag, mind.gallery.sort), (vec!["b".to_string()], "land".to_string(), 2));
    assert_eq!(hand.kit.load(&mut Mind::default(), "???\n\nsx"), Album::default());
    heard();
}

#[test]
fn an_old_use_is_the_same_grid_of_buttons() {
    let html = page(|| gallery!(images: ["/a.jpg", "/b.jpg", "/c.jpg"], captions: ["Lake", "Hills", "Town"], id: "pics"));
    assert_eq!(count(&html, "aria-haspopup=\"dialog\""), 3);
    assert!(html.contains("class=\"w-full min-w-0 grid grid-cols-2 gap-2 sm:grid-cols-3 sm:gap-3 lg:grid-cols-4\""));
    assert!(html.contains("aria-label=\"Open picture 1 of 3: Lake\"") && html.contains("aria-label=\"Picture 1 of 3\""));
    assert_eq!(count(&html, "loading=\"lazy\""), count(&html, "<img"));
}

#[test]
fn every_layout_draws_clean_html() {
    const LAYS: [&str; 22] = [
        "grid", "masonry", "justified", "bento", "mosaic", "carousel", "coverflow", "stack", "strip", "marquee", "accordion", "honeycomb", "polaroid", "spiral", "orbit", "story", "timeline", "map", "compare", "collage", "parallax", "inline",
    ];
    thread_local!(static LAY: RefCell<&'static str> = const { RefCell::new("grid") });
    for lay in LAYS {
        LAY.with(|now| *now.borrow_mut() = lay);
        let html = page(|| gallery!(images: shots(), layout: LAY.with(|now| *now.borrow()), caption: "over"));
        assert!(html.contains(&format!("data-lay=\"{lay}\"")), "{lay}");
        assert_eq!(count(&html, "aria-haspopup=\"dialog\"") > 0, !matches!(lay, "story" | "compare" | "inline"), "{lay}");
        let still = page(|| gallery!(images: shots(), layout: LAY.with(|now| *now.borrow()), still));
        assert!(still.contains("data-gl-key"), "{lay}");
        assert_eq!(count(&still, "aria-haspopup"), 0, "{lay}");
    }
}

#[test]
fn the_rich_page_has_its_tools_and_every_look() {
    let html = page(|| {
        let (at, chosen, order, tag, liked) = (state(0usize), state(Vec::<String>::new()), state(Vec::<String>::new()), state(String::new()), state(vec!["a".to_string()]));
        gallery!(images: shots(), title: "Trips", text: "Spring", bind: at, chosen: chosen, order: order, tag: tag, liked: liked, filter, search, sort, select, like, reorder, delete, cover, share, download, original, rotate,
            acts: ["Send"], more: 2, hover: "zoom lift tilt", frame: "mat", caption: "card", stagger, arrive, violet, actions: btn!("Upload"), onlike: |_, _| {}, ondelete: |_| {}, onorder: |_| {}, onselect: |_| {}, onopen: |_| {}, oncover: |_| {}, onact: |_, _| {}, onmore: || {})
    });
    for part in ["Filter pictures", "Search pictures", "Order of the pictures", "Choose Lake", "Like Lake", "Move Lake", "Delete Lake", "Show more", "Upload", "aria-label=\"Download\"", "Favourites"] {
        assert!(bare(&html).contains(part), "{part}");
    }
    page(|| div![["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"].map(|skin| match skin {
        "neon" => gallery!(images: shots(), neon),
        "aurora" => gallery!(images: shots(), aurora),
        "clay" => gallery!(images: shots(), clay),
        "crystal" => gallery!(images: shots(), crystal),
        "holo" => gallery!(images: shots(), holo),
        "terminal" => gallery!(images: shots(), terminal),
        "sketch" => gallery!(images: shots(), sketch),
        "metal" => gallery!(images: shots(), metal),
        _ => gallery!(images: shots(), paper),
    })]);
}

#[test]
fn waiting_failing_and_empty_states() {
    let bones = page(|| gallery!(images: Vec::<String>::new(), loading, masonry));
    assert!(bones.contains("aria-busy=\"true\""));
    let bad = page(|| gallery!(images: ["/a.jpg"], error: "No connection", onretry: || {}));
    assert!(bad.contains("Try again") && bad.contains("role=\"alert\""));
    let none = page(|| gallery!(images: Vec::<String>::new(), title: "Album", empty: "Add your first picture", add: btn!("Add")));
    assert!(none.contains("Add your first picture") && none.contains(">Add<"));
    assert_eq!(count(&none, "role=\"dialog\""), 0);
    for html in [page(|| gallery!(images: Vec::<String>::new(), empty: "Nothing here", add: btn!("Add one"))), page(|| gallery!(images: Vec::<String>::new(), actions: btn!("Add one"), empty: "Nothing here"))] {
        assert!(html.contains("Nothing here") && html.contains(">Add one<") && html.contains("ot-gl-none"));
    }
    assert!(page(|| gallery!(images: ["/a.jpg"], onmore: || {})).contains("Show more"));
}

#[test]
fn a_still_gallery_works_in_a_loop_and_behind_an_if() {
    let html = page(|| {
        let on = state(true);
        div![(0..200).map(|at| gallery!(images: [("/a.jpg", format!("Picture {at}")), ("/b.jpg", "Two".to_string())], mosaic, still)).collect::<Vec<_>>(), on.get().then(|| gallery!(images: ["/x.jpg"], still))]
    });
    assert_eq!(count(&html, "data-gl-key"), 201);
    assert_eq!(count(&html, "data-o="), 0);
}

#[test]
fn a_bad_color_or_address_cannot_leave_its_place() {
    let html = page(|| gallery!(images: [pictured("/a.jpg\"><script>").tint("red}body{display:none").title("<b>x</b>").size(-4, 0)], title: "x"));
    assert!(!html.contains("<script>") && !html.contains("<b>x</b>") && !html.contains("red}"));
}
