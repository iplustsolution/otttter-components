#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::kanban::flow::{group_of, Aim};
use otttter_components::kit::kanban::item::{quick, CardLabel, CardPerson};
use otttter_components::kit::kanban::live::{cell_key, Draft, Field, Job, What, Way};
use otttter_components::kit::kanban::{both, carder, judge, laner, mover, Asks, Cache, Deed, Done, KanbanCards, KanbanLanes, Kit, Mood, Poke};
use otttter_components::kit::many::lister;
use otttter_components::kit::picker::Date;
use otttter_components::kit::Kanban;
use otttter_components::{icons, kanban, lane, taskcard, tasklane, Color, KanbanCard, KanbanMove, Num, Strs};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

type Heard = Rc<RefCell<Vec<String>>>;

fn page(view: fn() -> Node) -> String {
    let scope = otttter_reactivity::Scope::new();
    let mut last = String::new();
    for _ in 0..3 {
        last = scope.render(view).to_string();
        scope.run_effects();
        let problems = rules::problems(&Page::parse(&last));
        assert!(problems.is_empty(), "{}", problems.join("\n"));
        assert!(!last.contains(" style=\""));
        for css in last.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
            assert_eq!(css.matches('{').count(), css.matches('}').count());
            assert_eq!(css.matches('(').count(), css.matches(')').count());
        }
    }
    last
}

fn cards() -> Vec<KanbanCard> {
    vec![
        taskcard("Sign in").id("K-1").lane("Todo").priority("high").people(["Ada Moss"]).labels(["web"]).points(3).due("2026-12-01"),
        taskcard("Sign out").id("K-2").lane("Todo").priority("low").people(["Ben Ito"]).points(1).due("2026-12-04"),
        taskcard("Search").id("K-3").lane("Todo").labels(["web", "api"]).points(5).steps(["Index", "Query", "Rank"], 1),
        taskcard("Billing").id("K-4").lane("Doing").priority("urgent").people(["Ada Moss", "Ben Ito"]).points(8),
        taskcard("Emails").id("K-5").lane("Doing").locked(),
        taskcard("Logo").id("K-6").lane("Done").points(2),
    ]
}

struct Hand {
    deck: Rc<RefCell<Vec<KanbanCard>>>,
    heard: Heard,
    words: Vec<&'static str>,
    set: fn(&mut Kanban<()>),
    cache: Cache,
    mood: Mood,
}

impl Hand {
    fn new(words: &[&'static str], set: fn(&mut Kanban<()>)) -> Hand {
        let mut hand = Hand { deck: Rc::new(RefCell::new(cards())), heard: Heard::default(), words: words.to_vec(), set, cache: Cache::default(), mood: Mood::default() };
        hand.does(Deed::Wake(None));
        hand
    }

    fn kit(&self) -> Kit {
        let mut p = Kanban::<()>::default();
        self.words.iter().for_each(|word| p.look.set_in(word, Kanban::<()>::WORDS));
        let (read, write) = (Rc::clone(&self.deck), Rc::clone(&self.deck));
        p.lanes = Some(KanbanLanes::from(vec![tasklane("Todo"), tasklane("Doing"), tasklane("Done").done()]));
        p.data = Some(both(move || read.borrow().clone(), move |new| *write.borrow_mut() = new));
        p.today = Some("2026-12-04".into());
        let hear = || {
            let heard = Rc::clone(&self.heard);
            move |text: String| heard.borrow_mut().push(text)
        };
        let (moved, added, edited, gone, stored, chosen, lanes) = (hear(), hear(), hear(), hear(), hear(), hear(), hear());
        p.onmove = Some(mover(move |step: KanbanMove| moved(format!("move {} {}>{} {} {}", step.cards.join("+"), step.from, step.to, step.place, step.before))));
        p.onadd = Some(carder(move |card| added(format!("add {}", card.title))));
        p.onedit = Some(carder(move |card| edited(format!("edit {}", card.id))));
        p.ondelete = Some(lister(move |ids| gone(format!("gone {}", ids.join(" ")))));
        p.onarchive = Some(lister(move |ids| stored(format!("stored {}", ids.join(" ")))));
        p.onchoose = Some(lister(move |ids| chosen(format!("chosen {}", ids.join(" ")))));
        p.onlane = Some(laner(move |news| lanes(format!("lane {} {} {}", news.what, news.title, news.place))));
        (self.set)(&mut p);
        Kit::new(p, "u1", self.cache.clone()).0
    }

    fn act(&mut self, deed: Deed, poke: Poke) -> (Vec<Asks>, Vec<(u32, Deed)>) {
        let kit = self.kit();
        let Done { calls, asks, later, .. } = kit.act(&mut self.mood, &deed, &poke);
        calls.into_iter().for_each(|call| call());
        let kit = self.kit();
        if kit.late(&self.mood) {
            kit.act(&mut self.mood, &Deed::Outside, &Poke::default());
        }
        (asks, later)
    }

    fn does(&mut self, deed: Deed) {
        self.act(deed, Poke::default());
    }

    fn key(&mut self, keys: &str) {
        for key in keys.split(' ') {
            let mut poke = Poke::default();
            let mut name = key;
            while let Some((mark, rest)) = name.split_once('+').filter(|(mark, _)| !mark.is_empty()) {
                match mark {
                    "shift" => poke.shift = true,
                    "alt" => poke.alt = true,
                    _ => poke.command = true,
                }
                name = rest;
            }
            poke.key = if name == "space" { " ".into() } else { name.into() };
            self.act(Deed::Key, poke);
        }
    }

    fn at(&mut self, deed: Deed, x: f64, y: f64, buttons: i32) -> (Vec<Asks>, Vec<(u32, Deed)>) {
        self.act(deed, Poke { at: (x, y), inner: (10.0, 10.0), buttons, view: (1000.0, 800.0), ..Poke::default() })
    }

    fn grab(&mut self, id: &str) {
        self.at(Deed::Press(id.into(), false), 100.0, 100.0, 1);
        self.at(Deed::Move, 104.0, 106.0, 1);
    }

    fn drag(&mut self, id: &str, over: Deed) {
        self.grab(id);
        self.at(over, 300.0, 200.0, 1);
        self.at(Deed::Move, 301.0, 200.0, 1);
        self.at(Deed::Up, 301.0, 200.0, 0);
    }

    fn shown(&self) -> String {
        let kit = self.kit();
        let scene = kit.scene(&self.mood, &kit.deck(&self.mood));
        let rows = scene.cells.iter().map(|row| row.iter().map(|cell| cell.cards.iter().map(|card| card.id.trim_start_matches("K-").to_string()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | "));
        rows.collect::<Vec<_>>().join(" / ")
    }

    fn card(&self, id: &str) -> KanbanCard {
        self.deck.borrow().iter().find(|card| card.id == id).cloned().expect("the card")
    }

    fn heard(&self) -> Vec<String> {
        std::mem::take(&mut *self.heard.borrow_mut())
    }

    fn note(&self) -> String {
        self.mood.note.as_ref().map(|note| note.text.clone()).unwrap_or_default()
    }
}

fn over(lane: &str) -> Deed {
    Deed::Over(lane.into(), String::new(), false)
}

fn half(id: &str, low: bool) -> Deed {
    Deed::Half(id.into(), low)
}

#[test]
fn a_card_drops_between_lanes_on_top_at_the_end_and_in_an_empty_lane() {
    let mut hand = Hand::new(&[], |_| ());
    assert_eq!(hand.shown(), "1 2 3 | 4 5 | 6");
    hand.drag("K-1", half("K-4", false));
    assert_eq!((hand.shown(), hand.heard()), ("2 3 | 1 4 5 | 6".into(), vec!["move K-1 Todo>Doing 0 K-4".to_string()]));
    hand.drag("K-1", half("K-4", true));
    assert_eq!(hand.shown(), "2 3 | 4 1 5 | 6");
    hand.drag("K-6", over("Todo"));
    assert_eq!(hand.shown(), "2 3 6 | 4 1 5 | ");
    hand.drag("K-1", over("Done"));
    assert_eq!(hand.shown(), "2 3 6 | 4 5 | 1");
    hand.drag("K-6", half("K-2", false));
    assert_eq!(hand.shown(), "6 2 3 | 4 5 | 1");
    assert_eq!(hand.card("K-1").lane, "Done");
}

fn flick(hand: &mut Hand, press: Deed, over: Deed) {
    hand.at(press, 100.0, 100.0, 1);
    hand.at(over, 400.0, 200.0, 1);
    hand.at(Deed::Move, 400.0, 200.0, 1);
    hand.at(Deed::Up, 400.0, 200.0, 0);
}

#[test]
fn a_flick_with_one_move_lands_where_the_pointer_was_seen_last() {
    let mut hand = Hand::new(&["reorder"], |_| ());
    let press = |id: &str, grip: bool| Deed::Press(id.into(), grip);
    flick(&mut hand, press("K-1", false), over("Doing"));
    assert_eq!((hand.shown(), hand.heard()), ("2 3 | 4 5 1 | 6".into(), vec!["move K-1 Todo>Doing 2 ".to_string()]));
    flick(&mut hand, press("K-2", true), half("K-6", false));
    assert_eq!(hand.shown(), "3 | 4 5 1 | 2 6");
    flick(&mut hand, press("K-5", false), over("Done"));
    assert_eq!((hand.shown(), hand.note()), ("3 | 4 5 1 | 2 6".into(), "Emails is locked".into()));
    hand.at(press("K-3", false), 100.0, 100.0, 1);
    hand.at(over("Doing"), 400.0, 200.0, 1);
    hand.at(half("K-3", false), 100.0, 104.0, 1);
    hand.at(Deed::Move, 100.0, 106.0, 1);
    hand.at(Deed::Up, 100.0, 106.0, 0);
    assert_eq!(hand.shown(), "3 | 4 5 1 | 2 6");
    hand.at(press("K-3", false), 100.0, 100.0, 1);
    hand.at(over("Doing"), 400.0, 200.0, 1);
    hand.at(Deed::Net, 900.0, 700.0, 1);
    hand.at(Deed::Move, 900.0, 700.0, 1);
    hand.at(Deed::Up, 900.0, 700.0, 0);
    assert_eq!(hand.shown(), "3 | 4 5 1 | 2 6");
    hand.at(press("K-3", false), 100.0, 100.0, 1);
    hand.at(over("Doing"), 400.0, 200.0, 1);
    hand.does(Deed::Cancel);
    hand.grab("K-3");
    assert!(hand.mood.drag.as_ref().is_some_and(|drag| drag.aim == drag.home));
    hand.at(Deed::Up, 104.0, 106.0, 0);
    flick(&mut hand, Deed::Head("Todo".into()), over("Done"));
    assert_eq!(hand.shown(), "4 5 1 | 2 6 | 3");
    flick(&mut hand, Deed::Head("Todo".into()), half("K-4", true));
    assert_eq!(hand.shown(), "3 | 4 5 1 | 2 6");
}

#[test]
fn a_flick_still_obeys_strict_limits_and_reaches_the_zones() {
    let mut hand = Hand::new(&["archive", "remove"], |p| p.lanes = Some(KanbanLanes::from(vec![tasklane("Todo"), tasklane("Doing").limit(2).strict(), tasklane("Done")])));
    flick(&mut hand, Deed::Press("K-1".into(), false), over("Doing"));
    assert_eq!(hand.shown(), "1 2 3 | 4 5 | 6");
    assert!(!hand.note().is_empty());
    hand.at(Deed::Press("K-1".into(), false), 100.0, 100.0, 1);
    hand.at(over("Done"), 400.0, 200.0, 1);
    hand.at(Deed::Move, 400.0, 700.0, 1);
    hand.at(Deed::Zone("archive"), 400.0, 700.0, 1);
    hand.at(Deed::Up, 400.0, 700.0, 0);
    assert_eq!((hand.shown(), hand.heard()), ("2 3 | 4 5 | 6".into(), vec!["stored K-1".to_string()]));
}

fn panel(hand: &mut Hand, id: &str, field: Field) -> Vec<Asks> {
    hand.does(Deed::Show(id.into()));
    hand.act(Deed::Menu(What::Set(id.into(), field), true), Poke::default()).0
}

#[test]
fn the_panel_lists_choose_a_lane_and_a_priority_from_the_keyboard() {
    let mut hand = Hand::new(&["open", "edit"], |_| ());
    assert_eq!(panel(&mut hand, "K-2", Field::Lane), vec![Asks::Focus(hand.kit().host())]);
    let rows = |hand: &Hand| {
        let menu = hand.mood.menu.clone().expect("the list");
        hand.kit().rows(&hand.mood, &menu.what).into_iter().map(|row| (row.text, row.on == Some(true))).collect::<Vec<_>>()
    };
    assert_eq!(rows(&hand), vec![("Todo".into(), true), ("Doing".into(), false), ("Done".into(), false)]);
    assert_eq!(hand.mood.menu.as_ref().map(|menu| menu.hot), Some(0));
    hand.key("d");
    assert_eq!(hand.mood.menu.as_ref().map(|menu| menu.hot), Some(1));
    hand.key("d");
    assert_eq!(hand.mood.menu.as_ref().map(|menu| menu.hot), Some(2));
    hand.key("Home ArrowDown Enter");
    assert_eq!((hand.shown(), hand.mood.panel.clone(), hand.mood.menu.is_none()), ("1 3 | 4 5 2 | 6".into(), Some("K-2".into()), true));
    panel(&mut hand, "K-2", Field::Priority);
    assert_eq!(rows(&hand).iter().position(|(_, on)| *on), Some(3));
    hand.key("Escape");
    assert_eq!((hand.mood.menu.is_none(), hand.mood.panel.is_some()), (true, true));
    panel(&mut hand, "K-2", Field::Priority);
    hand.key("u Enter");
    assert_eq!(hand.card("K-2").priority.as_deref(), Some("urgent"));
    panel(&mut hand, "K-2", Field::Priority);
    hand.key("End space");
    assert_eq!(hand.card("K-2").priority, None);
    let back = hand.act(Deed::Shut, Poke::default()).0;
    assert!(back.is_empty());
    panel(&mut hand, "K-2", Field::Lane);
    assert_eq!(hand.act(Deed::Shut, Poke::default()).0, vec![Asks::Focus(hand.kit().pane_id(Field::Lane))]);
}

#[test]
fn the_due_date_opens_a_month_that_the_keyboard_walks() {
    let mut hand = Hand::new(&["open", "edit"], |_| ());
    let day = |hand: &Hand| hand.mood.menu.as_ref().and_then(|menu| menu.day).map(|day| (day.year, day.month, day.day));
    panel(&mut hand, "K-2", Field::Due);
    assert_eq!(day(&hand), Some((2026, 12, 4)));
    for (key, new) in [("ArrowLeft", (2026, 12, 3)), ("ArrowDown", (2026, 12, 10)), ("Home", (2026, 12, 7)), ("End", (2026, 12, 13)), ("ArrowUp", (2026, 12, 6)), ("PageDown", (2027, 1, 6)), ("shift+PageUp", (2026, 1, 6)), ("PageUp", (2025, 12, 6)), ("x", (2025, 12, 6))] {
        hand.key(key);
        assert_eq!(day(&hand), Some(new), "{key}");
    }
    hand.key("Enter");
    assert_eq!((hand.card("K-2").due.as_deref().map(str::to_string), hand.mood.panel.is_some(), day(&hand)), (Some("2025-12-06".into()), true, None));
    panel(&mut hand, "K-2", Field::Due);
    hand.does(Deed::Month(1));
    assert_eq!(day(&hand), Some((2026, 1, 6)));
    hand.key("t");
    assert_eq!(hand.card("K-2").due.as_deref(), Some("2026-12-04"));
    panel(&mut hand, "K-2", Field::Due);
    hand.key("Delete");
    assert_eq!(hand.card("K-2").due, None);
    panel(&mut hand, "K-2", Field::Due);
    assert_eq!(day(&hand), Some((2026, 12, 4)));
    hand.key("Escape");
    assert_eq!((hand.card("K-2").due, hand.mood.panel.is_some()), (None, true));
}

#[test]
fn points_count_up_and_down_and_take_only_numbers() {
    let mut hand = Hand::new(&["open", "edit"], |_| ());
    hand.does(Deed::Show("K-2".into()));
    let typed = |value: &str, key: &str| Poke { value: value.into(), key: key.into(), ..Poke::default() };
    hand.does(Deed::Step("K-2".into(), true));
    assert_eq!(hand.card("K-2").points, Some(2.0));
    for _ in 0..3 {
        hand.does(Deed::Step("K-2".into(), false));
    }
    assert_eq!(hand.card("K-2").points, Some(0.0));
    hand.act(Deed::FieldKey("K-2".into(), Field::Points), typed("7", "ArrowUp"));
    assert_eq!(hand.card("K-2").points, Some(8.0));
    hand.act(Deed::Save("K-2".into(), Field::Points), typed("0,5", ""));
    assert_eq!(hand.card("K-2").points, Some(0.5));
    let slips = hand.mood.slips;
    hand.act(Deed::Save("K-2".into(), Field::Points), typed("many", ""));
    assert_eq!((hand.card("K-2").points, hand.mood.slips), (Some(0.5), slips + 1));
    hand.act(Deed::Save("K-2".into(), Field::Points), typed("", ""));
    assert_eq!(hand.card("K-2").points, None);
    hand.act(Deed::FieldKey("K-2".into(), Field::Lane), typed("", "ArrowDown"));
    assert!(hand.mood.menu.is_some());
    hand.does(Deed::Shut);
    hand.act(Deed::FieldKey("K-2".into(), Field::Points), typed("", "Escape"));
    assert_eq!(hand.mood.panel, None);
}

#[test]
fn a_card_held_at_the_edge_scrolls_on_and_lands_in_the_lane_under_it() {
    let mut hand = Hand::new(&[], |_| ());
    hand.grab("K-1");
    hand.at(Deed::Move, 380.0, 200.0, 1);
    hand.does(Deed::Edge(String::new(), 1));
    hand.does(over("Done"));
    assert!(hand.mood.drag.as_ref().is_some_and(|drag| drag.edge.is_some() && drag.aim.lane == "Done"));
    hand.at(Deed::Move, 390.0, 200.0, 1);
    hand.at(Deed::Move, 382.0, 200.0, 1);
    assert!(hand.mood.drag.as_ref().is_some_and(|drag| drag.edge.is_some()));
    hand.at(Deed::Move, 370.0, 200.0, 1);
    assert!(hand.mood.drag.as_ref().is_some_and(|drag| drag.edge.is_none()));
    hand.does(Deed::Edge(String::new(), 1));
    for _ in 0..30 {
        let stamp = hand.mood.stamp;
        hand.does(Deed::Roll(stamp));
    }
    assert!(hand.mood.drag.as_ref().is_some_and(|drag| drag.edge.is_none()));
    hand.at(Deed::Up, 370.0, 200.0, 0);
    assert_eq!(hand.shown(), "2 3 | 4 5 | 6 1");
}

#[test]
fn a_finger_swipe_that_ends_on_the_edge_goes_to_the_next_lane() {
    let mut hand = Hand::new(&[], |_| ());
    let mut swipe = |x: f64, way: i8| {
        hand.at(Deed::Press("K-1".into(), true), 200.0, 200.0, 1);
        hand.at(Deed::Move, x, 200.0, 1);
        hand.at(Deed::Edge(String::new(), way), x, 200.0, 1);
        hand.at(Deed::Up, x, 200.0, 0);
        hand.shown()
    };
    assert_eq!(swipe(230.0, 1), "1 2 3 | 4 5 | 6");
    assert_eq!(swipe(60.0, -1), "1 2 3 | 4 5 | 6");
    assert_eq!(swipe(380.0, 1), "2 3 | 4 5 1 | 6");
}

#[test]
fn a_flick_too_small_a_move_and_a_drop_outside_change_nothing() {
    let mut hand = Hand::new(&[], |_| ());
    hand.at(Deed::Press("K-1".into(), false), 100.0, 100.0, 1);
    hand.at(Deed::Move, 102.0, 101.0, 1);
    assert!(hand.mood.drag.is_none());
    hand.at(Deed::Up, 102.0, 101.0, 0);
    hand.grab("K-1");
    hand.does(over("Done"));
    hand.does(Deed::Net);
    hand.at(Deed::Up, 5.0, 5.0, 0);
    assert_eq!((hand.shown(), hand.heard().len()), ("1 2 3 | 4 5 | 6".into(), 0));
    hand.grab("K-1");
    hand.does(over("Done"));
    hand.at(Deed::Move, 300.0, 300.0, 0);
    assert_eq!(hand.shown(), "2 3 | 4 5 | 6 1");
    hand.grab("K-2");
    hand.does(Deed::Cancel);
    assert!(hand.mood.drag.is_none() && hand.mood.press.is_none());
}

#[test]
fn several_chosen_cards_travel_together_in_their_own_order() {
    let mut hand = Hand::new(&["many"], |_| ());
    hand.does(Deed::Pick("K-3".into()));
    hand.does(Deed::Pick("K-1".into()));
    hand.heard();
    hand.drag("K-3", over("Done"));
    assert_eq!(hand.shown(), "2 | 4 5 | 6 3 1");
    assert_eq!(hand.heard(), ["move K-3+K-1 Todo>Done 1 "]);
    hand.does(Deed::Clear);
    hand.does(Deed::Pick("K-2".into()));
    hand.act(Deed::Pick("K-5".into()), Poke { shift: true, ..Poke::default() });
    assert_eq!(hand.mood.chosen, ["K-2", "K-4", "K-5"]);
}

#[test]
fn full_lanes_policies_locks_and_checks_refuse_with_a_reason() {
    fn rules(p: &mut Kanban<()>) {
        p.lanes = Some(KanbanLanes::from(vec![tasklane("Todo"), tasklane("Doing").limit(2).strict(), tasklane("Done").from(["Doing"]).why("Only finished work")]));
    }
    let mut hand = Hand::new(&[], rules);
    hand.drag("K-1", over("Doing"));
    assert_eq!((hand.shown().as_str(), hand.note().as_str()), ("1 2 3 | 4 5 | 6", "Doing is full: 2 cards at most"));
    hand.drag("K-1", over("Done"));
    assert_eq!(hand.note(), "Only finished work");
    hand.grab("K-5");
    assert_eq!((hand.mood.drag.is_none(), hand.note().as_str()), (true, "Emails is locked"));
    hand.drag("K-4", over("Done"));
    assert_eq!(hand.shown(), "1 2 3 | 5 | 6 4");
    let mut hand = Hand::new(&[], |p| p.check = Some(judge(|step: &KanbanMove| (step.to == "Done").then(|| format!("{} needs a review", step.card)))));
    hand.drag("K-2", over("Done"));
    assert_eq!((hand.shown().as_str(), hand.note().as_str()), ("1 2 3 | 4 5 | 6", "K-2 needs a review"));
    assert!(hand.heard().is_empty());
}

#[test]
fn undo_and_redo_go_back_and_forth_over_moves_edits_and_removals() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.drag("K-1", over("Done"));
    hand.does(Deed::Save("K-2".into(), Field::Title));
    assert_eq!(hand.card("K-2").title, "Sign out");
    hand.act(Deed::Save("K-2".into(), Field::Title), Poke { value: "Log out".into(), ..Poke::default() });
    hand.mood.active = Some("K-3".into());
    hand.key("Delete");
    assert_eq!((hand.shown().as_str(), hand.card("K-2").title.as_str()), ("2 | 4 5 | 6 1", "Log out"));
    assert_eq!(hand.heard(), ["move K-1 Todo>Done 1 ", "edit K-2", "gone K-3"]);
    hand.key("meta+z meta+z");
    assert_eq!((hand.shown().as_str(), hand.card("K-2").title.as_str()), ("2 3 | 4 5 | 6 1", "Sign out"));
    hand.key("meta+z meta+z");
    assert_eq!(hand.shown(), "1 2 3 | 4 5 | 6");
    hand.key("meta+shift+z meta+shift+z meta+shift+z");
    assert_eq!(hand.shown(), "2 | 4 5 | 6 1");
}

#[test]
fn the_keyboard_picks_up_moves_drops_and_leaves() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.key("ArrowDown ArrowDown space ArrowRight space");
    assert_eq!(hand.shown(), "1 3 | 4 2 5 | 6");
    hand.key("space ArrowLeft ArrowUp ArrowUp");
    assert!(hand.mood.said.starts_with("Todo, 1 of 3"), "{}", hand.mood.said);
    hand.key("Escape");
    assert_eq!(hand.shown(), "1 3 | 4 2 5 | 6");
    hand.key("alt+ArrowUp");
    assert_eq!(hand.shown(), "1 3 | 2 4 5 | 6");
    hand.key("alt+ArrowRight");
    assert_eq!(hand.shown(), "1 3 | 4 5 | 6 2");
    hand.key("1");
    assert_eq!(hand.card("K-2").priority.as_deref(), Some("urgent"));
    hand.key("0");
    assert_eq!(hand.card("K-2").priority, None);
}

#[test]
fn a_menu_takes_the_keyboard_and_does_what_it_says() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.key("ArrowDown m");
    let rows = |hand: &Hand| hand.kit().rows(&hand.mood, &What::Card("K-1".into())).into_iter().map(|row| row.text).collect::<Vec<_>>();
    assert!(["Open", "Rename", "Duplicate", "Copy key", "Doing", "Urgent", "Archive", "Delete"].iter().all(|name| rows(&hand).iter().any(|row| row == name)));
    hand.key("d");
    let at = hand.mood.menu.as_ref().expect("a menu").hot;
    assert_eq!(rows(&hand)[at], "Duplicate");
    hand.key("Enter");
    assert_eq!((hand.shown().as_str(), hand.mood.menu.is_none()), ("1 1 2 2 3 | 4 5 | 6", true));
    hand.key("m Escape");
    assert!(hand.mood.menu.is_none());
    hand.does(Deed::Menu(What::Lane("Todo".into()), true));
    hand.does(Deed::Do(Job::Fold("Todo".into())));
    assert_eq!(hand.mood.folded, Some(vec!["Todo".to_string()]));
}

#[test]
fn quick_add_reads_labels_people_priority_points_and_dates() {
    let people = [CardPerson::from("Ada Moss")];
    let labels = [CardLabel::from("Web")];
    let made = quick("Fix the login #web @ada !high ~3 ^2026-12-24", &people, &labels, Date::parse("2026-12-04"));
    let card = made.card;
    assert_eq!((card.title.as_str(), card.priority.as_deref(), card.points, card.due.as_deref()), ("Fix the login", Some("high"), Some(3.0), Some("2026-12-24")));
    assert_eq!((card.labels[0].name.as_str(), card.people[0].name.as_str(), made.marks.len()), ("Web", "Ada Moss", 5));
    let plain = quick("Cost is 5 ! and # stays @", &[], &[], None).card;
    assert_eq!((plain.title.as_str(), plain.labels.len(), plain.people.len()), ("Cost is 5 ! and # stays @", 0, 0));
}

#[test]
fn quick_add_stays_open_after_enter_and_closes_with_escape() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.does(Deed::Write(Draft::Add("Doing".into(), String::new(), false)));
    for text in ["First", "Second"] {
        hand.act(Deed::Typed, Poke { value: text.into(), ..Poke::default() });
        hand.act(Deed::TypeKey, Poke { key: "Enter".into(), ..Poke::default() });
    }
    assert_eq!((hand.shown().as_str(), hand.heard()), ("1 2 3 | 4 5 First Second | 6", vec!["add First".to_string(), "add Second".into()]));
    assert!(hand.mood.draft.is_some());
    hand.act(Deed::TypeKey, Poke { key: "Escape".into(), ..Poke::default() });
    assert!(hand.mood.draft.is_none());
}

#[test]
fn search_filters_sorts_and_groups_change_what_is_shown() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.act(Deed::Find, Poke { value: "sign".into(), ..Poke::default() });
    assert_eq!(hand.shown(), "1 2 |  | ");
    hand.does(Deed::Wipe);
    hand.does(Deed::Only("label".into(), "web".into()));
    hand.does(Deed::Only("label".into(), "api".into()));
    assert_eq!(hand.shown(), "1 3 |  | ");
    hand.does(Deed::Only("person".into(), "Ada Moss".into()));
    assert_eq!(hand.shown(), "1 |  | ");
    hand.does(Deed::Wipe);
    hand.does(Deed::Do(Job::Sort(Some("points".into()))));
    assert!(hand.shown().starts_with("3 1 2") || hand.shown().starts_with("2 1 3"), "{}", hand.shown());
    hand.does(Deed::Do(Job::Sort(None)));
    hand.does(Deed::Do(Job::Group(Some("person".into()))));
    let kit = hand.kit();
    let scene = kit.scene(&hand.mood, &kit.deck(&hand.mood));
    assert!(scene.groups.contains(&"Ada Moss".to_string()) && scene.groups.contains(&String::new()));
    hand.drag("K-1", Deed::Over("Todo".into(), "Ben Ito".into(), false));
    assert_eq!(hand.card("K-1").people[0].name, "Ben Ito");
    assert_eq!(group_of(&hand.card("K-1"), Some("person")), "Ben Ito");
}

#[test]
fn a_move_while_filtered_keeps_the_hidden_cards_in_place() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.does(Deed::Only("label".into(), "web".into()));
    hand.drag("K-3", half("K-1", false));
    hand.does(Deed::Wipe);
    assert_eq!(hand.shown(), "3 1 2 | 4 5 | 6");
}

#[test]
fn lanes_are_added_renamed_moved_and_removed() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.does(Deed::Write(Draft::NewLane));
    hand.act(Deed::Typed, Poke { value: "Later".into(), ..Poke::default() });
    hand.act(Deed::TypeKey, Poke { key: "Enter".into(), ..Poke::default() });
    hand.does(Deed::Do(Job::Shift("Later".into(), true)));
    let names = |hand: &Hand| hand.kit().shown_lanes(&hand.mood).into_iter().map(|lane| lane.title).collect::<Vec<_>>().join(" ");
    assert_eq!((names(&hand).as_str(), hand.shown().as_str()), ("Todo Doing Later Done", "1 2 3 | 4 5 |  | 6"));
    hand.at(Deed::Head("Done".into()), 500.0, 20.0, 1);
    hand.at(Deed::Move, 480.0, 20.0, 1);
    hand.does(Deed::Stop(0));
    hand.at(Deed::Up, 100.0, 20.0, 0);
    assert_eq!(names(&hand), "Done Todo Doing Later");
    hand.does(Deed::Do(Job::Drop("Later".into())));
    assert_eq!(names(&hand), "Done Todo Doing");
    hand.does(Deed::Undo);
    assert_eq!(names(&hand), "Done Todo Doing Later");
    assert_eq!(hand.heard(), ["lane added Later 3", "lane moved Later 2", "lane moved Done 0", "lane removed Later 0"]);
}

#[test]
fn a_change_from_outside_is_taken_over_and_a_failed_save_goes_back() {
    let mut hand = Hand::new(&["pro"], |_| ());
    hand.deck.borrow_mut()[0].lane = "Done".into();
    let kit = hand.kit();
    assert!(kit.late(&hand.mood));
    assert_eq!(hand.shown(), "1 2 3 | 4 5 | 6");
    hand.does(Deed::Outside);
    assert_eq!((hand.shown().as_str(), hand.mood.flash.clone()), ("2 3 | 4 5 | 1 6", vec!["K-1".to_string()]));
    hand.drag("K-2", over("Done"));
    hand.set = |p| p.failed = Some(Strs(vec!["K-2".into()]));
    assert!(hand.kit().lost(&hand.mood));
    hand.does(Deed::Lost);
    assert_eq!(hand.shown(), "2 3 | 4 5 | 1 6");
    assert!(hand.note().contains("could not be saved") && !hand.kit().lost(&hand.mood));
}

#[test]
fn a_frozen_board_opens_and_filters_but_never_changes() {
    let mut hand = Hand::new(&["pro", "readonly"], |_| ());
    hand.drag("K-1", over("Done"));
    hand.key("ArrowDown space ArrowRight space Delete n e 1 alt+ArrowRight");
    assert_eq!((hand.shown().as_str(), hand.heard().len()), ("1 2 3 | 4 5 | 6", 0));
    hand.act(Deed::Find, Poke { value: "logo".into(), ..Poke::default() });
    assert_eq!(hand.shown(), " |  | 6");
}

#[test]
fn what_was_folded_grouped_and_filtered_is_remembered() {
    let remember = |p: &mut Kanban<()>| p.remember = Some("board".into());
    let mut hand = Hand::new(&["pro"], remember);
    hand.does(Deed::Fold("Done".into()));
    hand.does(Deed::Only("priority".into(), "High".into()));
    hand.does(Deed::Do(Job::Group(Some("priority".into()))));
    let saved = hand.kit().save(&hand.mood);
    let mut again = Hand::new(&["pro"], remember);
    again.does(Deed::Wake(Some(saved)));
    assert_eq!((again.mood.folded.clone(), again.kit().group(&again.mood)), (Some(vec!["Done".to_string()]), Some("priority".into())));
    assert_eq!(again.shown(), "1 |  | ");
}

#[test]
fn long_lanes_page_on_their_own_and_a_moved_card_is_always_drawn() {
    let kit = Kit::new(
        Kanban::<()> {
            lanes: Some(KanbanLanes::from(["Long", "Short"])),
            cards: Some(KanbanCards::from(otttter_components::Rows::from(vec![(0..600).map(|at| at.to_string()).collect::<Vec<_>>(), vec!["x".to_string()]]))),
            ..Default::default()
        },
        "u2",
        Cache::default(),
    )
    .0;
    let mut mood = Mood::default();
    kit.act(&mut mood, &Deed::Wake(None), &Poke::default());
    let deck = kit.deck(&mood);
    let shown = |mood: &Mood| kit.shown(mood, &cell_key("Long", ""), 600, deck.0.len());
    assert_eq!(shown(&mood), 100);
    kit.act(&mut mood, &Deed::Shift("99".into(), Way::Down), &Poke::default());
    assert_eq!(shown(&mood), 200);
    let page = Kit::new(Kanban::<()> { page_size: Some(Num::from(20)), ..Kanban::default() }, "u3", Cache::default()).0;
    assert_eq!(page.step(60, 60, false), 20);
    assert_eq!(kit.home(&mood, "99"), Some(Aim { lane: "Long".into(), group: String::new(), before: Some("101".into()) }));
}

#[test]
fn old_text_boards_still_bind_to_rows_of_texts() {
    let made = page(|| {
        let board = state(vec![vec!["Write".to_string(), "Write".to_string()], vec!["Test".to_string()]]);
        kanban!(bind: board, lanes: ["To do", "Done"], card_class: "bg-amber-50", class: "p-4", id: "old")
    });
    assert!(made.contains("id=\"old\"") && made.contains("bg-amber-50") && made.contains("Move Write down"));
    let plain = page(|| kanban!(cards: [vec!["A"], vec!["B"]]));
    assert!(plain.contains("Column 1") && plain.contains("Column 2"));
}

#[test]
fn every_look_word_and_state_draws_a_sound_page() {
    page(|| kanban!(lanes: ["Todo", "Doing", "Done"], cards: cards(), title: "Sprint 12", text: "Two weeks", pro, today: "2026-12-04", group: "person"));
    page(|| kanban!(lanes: [tasklane("Todo").text("Next up").limit(2), tasklane("Doing").icon(icons::zap()).color(Color::Sky).folded(), tasklane("Done").done().foot("Well done")], cards: cards(), pro, layout: "list", neon));
    page(|| kanban!(lanes: ["Todo", "Doing", "Done"], cards: cards(), loading));
    page(|| kanban!(lanes: ["Todo", "Doing", "Done"], cards: cards(), error: "The server is away", onretry: || ()));
    page(|| kanban!(lanes: ["Todo", "Doing", "Done"], cards: cards(), pro, readonly, tall, heads, party, map, glass));
    page(|| kanban!(lanes: Vec::<String>::new(), cards: Vec::<KanbanCard>::new()));
    let own = page(|| kanban!(lanes: ["Todo"], cards: [taskcard("Chart").id("c")], put: ("c", p!["My own chart"]), tools: button!["Share"], footer: p!["The end"], detail: |card| p![card.title]));
    assert!(own.contains("My own chart") && own.contains("Share") && own.contains("The end"));
    let alone = page(|| lane!("Backlog", count: 12, sky, p!["Card"], footer: "More"));
    assert!(alone.contains(">12<") && alone.contains("Backlog"));
}
