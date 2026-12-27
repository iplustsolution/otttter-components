#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::list::item::{find, merge, named};
use otttter_components::kit::list::live::{natural, Lane, Side, STEP};
use otttter_components::kit::list::{flips, moved, tells, told, Deed, Flow, Kit, ListRows, RowActs, Track};
use otttter_components::kit::many::lister;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Listing;
use otttter_components::{icons, listing, listrow, rowact, ListRow};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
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

struct Hand {
    kit: Kit,
    mind: Mind,
    rows: Vec<ListRow>,
}

fn letters() -> Vec<ListRow> {
    ["A", "B", "C", "D", "E"].into_iter().map(ListRow::from).collect()
}

impl Hand {
    fn new(rows: Vec<ListRow>, words: &[&'static str], set: impl FnOnce(&mut Listing<()>)) -> Hand {
        let mut p = Listing::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Listing::<()>::WORDS));
        let rows = named(rows);
        p.items = Some(ListRows(rows.clone()));
        set(&mut p);
        Hand { kit: Kit::new(p, "u1").0, mind: Mind::default(), rows }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<ListRows> {
        let mut deeds = self.kit.act(&mut self.mind, &ListRows(self.rows.clone()), &Act::List(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.rows = new.0;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<ListRows> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, id: &str, key: &str) -> Deeds<ListRows> {
        self.with(Deed::Key(id.into()), Press { key: key.into(), ..Press::default() })
    }

    fn order(&self) -> String {
        self.rows.iter().map(|row| row.title.as_str()).collect::<Vec<_>>().join("")
    }

    fn shown(&self) -> String {
        self.kit.board(&self.mind.list, &self.rows).iter().flat_map(|lane: &Lane| &lane.rows).map(|row| row.title.as_str()).collect::<Vec<_>>().join("")
    }

    fn swipe(&mut self, id: &str, by: f64) -> Deeds<ListRows> {
        self.with(Deed::Hold(id.into()), Press { page: (200.0, 50.0), buttons: 1, ..Press::default() });
        self.with(Deed::Pull(id.into()), Press { page: (200.0 + by, 52.0), buttons: 1, ..Press::default() });
        self.act(Deed::Let(id.into()))
    }

    fn grab(&mut self, id: &str) {
        self.with(Deed::Grab(id.into()), Press { page: (10.0, 110.0), offset: (4.0, 10.0), buttons: 1, ..Press::default() });
    }
}

#[test]
fn an_old_use_stays_light() {
    let plain = page(|| listing!(items: ["One", "Two"], check));
    assert!(!plain.contains("<style>") && !plain.contains("ot-ls") && plain.contains("<ul") && plain.matches("<li").count() == 2);
    let drawn = page(|| listing!(items: [("One", "First"), ("Two", "Second")]));
    assert!(drawn.contains("ot-ls") && !drawn.contains("<button") && !drawn.contains("role=\"status\""));
}

#[test]
fn every_shape_of_items_is_read() {
    let list = vec!["One".to_string(), "Two".to_string()];
    let both = vec![("One".to_string(), "First".to_string())];
    let page = page(move || div![
        listing!(items: list.clone()),
        listing!(items: &list),
        listing!(items: ["One", "Two"].map(String::from)),
        listing!(items: both.clone()),
        listing!(items: [listrow("One"), "Two"]),
        listing!(items: [1, 2]),
        listing!(items: (0..200).map(|at| listrow(at).text("x")).collect::<Vec<_>>(), dense),
    ]);
    assert_eq!(page.matches("<li").count(), 2 + 2 + 2 + 1 + 2 + 2 + 200);
}

#[test]
fn a_rich_list_works_in_a_loop_and_behind_an_if() {
    let html = page(|| {
        let shown = state(true);
        div![(0..20).map(|at| listing!(checklist, id: format!("list{at}"), items: ["A", "B"])).collect::<Vec<_>>(), if shown.get() { listing!(pick, items: ["A"]) } else { p!["none"] }]
    });
    assert_eq!(html.matches("role=\"checkbox\"").count(), 40);
}

#[test]
fn a_bound_list_reads_its_state() {
    let html = page(|| {
        let rows = state(vec![listrow("Ada").done(), listrow("Bo")]);
        let words = state(vec!["Cy".to_string()]);
        div![listing!(bind: rows, checklist), listing!(bind: words, reorder, delete)]
    });
    assert!(html.contains("aria-checked=\"true\"") && html.contains("Move Cy, use the arrow keys"));
}

#[test]
fn names_stay_apart_and_changes_from_both_sides_survive() {
    let rows = named(vec!["A".into(), "A".into(), listrow("B").inside(["A"])]);
    assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["A", "A 2", "B"]);
    assert_eq!(rows[2].inside[0].id, "A 3");
    let seen = named(letters());
    let mut now = seen.clone();
    now.swap(0, 1);
    now[2].set("done", true);
    let mut given = seen.clone();
    given.remove(4);
    given.push(listrow("F").id("F"));
    let both = merge(&seen, &now, &given);
    assert_eq!(both.iter().map(|row| row.title.as_str()).collect::<String>(), "BACDF");
    assert!(find(&both, "C").is_some_and(|row| row.has("done")));
    now.push(listrow("G").id("G"));
    assert_eq!(merge(&seen, &now, &seen).len(), 6);
}

#[test]
fn ticking_counts_follows_the_rows_inside_and_celebrates() {
    let rows = vec![listrow("Pack").inside(["Boots", "Lamp"]), listrow("Go"), listrow("Key").locked().done()];
    let mut hand = Hand::new(rows, &["checklist", "sink"], |p| p.ontick = Some(flips(|id, on| hear(format!("{id} {on}")))));
    hand.act(Deed::Tick("Boots".into()));
    assert!(!hand.rows[0].has("done"));
    hand.act(Deed::Tick("Lamp".into()));
    assert!(hand.rows[0].has("done") && hand.mind.list.party.is_none());
    assert_eq!(hand.shown(), "GoPackKey");
    hand.act(Deed::Tick("Key".into()));
    assert!(hand.rows[2].has("done"));
    let deeds = hand.act(Deed::Tick("Go".into()));
    assert_eq!(hand.mind.said, "All done");
    assert!(hand.mind.list.party.is_some());
    for (_, act) in deeds.later {
        if let Act::List(deed) = act {
            hand.act(deed);
        }
    }
    assert!(hand.mind.list.party.is_none());
    assert_eq!(heard(), ["Boots true", "Lamp true", "Go true"]);
}

#[test]
fn picking_takes_ranges_and_keeps_the_limit() {
    let mut hand = Hand::new(letters(), &["many"], |p| {
        p.onpick = Some(lister(|all| hear(all.join(""))));
        p.max = Some(4.into());
    });
    hand.act(Deed::Pick("B".into()));
    hand.with(Deed::Pick("D".into()), Press { shift: true, ..Press::default() });
    assert_eq!(hand.mind.list.picked.join(""), "BCD");
    hand.act(Deed::Pick("C".into()));
    hand.act(Deed::Pick("A".into()));
    hand.act(Deed::Pick("C".into()));
    hand.act(Deed::Pick("E".into()));
    assert_eq!(hand.mind.said, "At most 4");
    assert_eq!(hand.mind.list.picked.len(), 4);
    hand.key("A", "Escape");
    assert!(hand.mind.list.picked.is_empty());
    assert_eq!(heard(), ["B", "BCD", "BD", "BDA", "BDAC", ""]);
    let mut one = Hand::new(letters(), &["pick"], |_| {});
    one.act(Deed::Pick("B".into()));
    one.act(Deed::Pick("C".into()));
    assert_eq!(one.mind.list.picked, ["C"]);
}

#[test]
fn a_letter_moves_the_list_and_not_the_page() {
    let names = ["Ada", "Bo", "Cy", "Di", "Ed"];
    let tall = page(move || listing!(contacts, search, tall: 22, id: "people", items: names));
    let rail = tall.split("ot-ls-letters\"").last().unwrap();
    assert!(rail.contains("<button") && !rail.contains("href=\"#people-"));
    let whole = page(move || listing!(contacts, id: "people", items: names));
    assert!(whole.contains("href=\"#people-"));
    let mut hand = Hand::new(letters(), &["contacts"], |_| {});
    assert_eq!(hand.act(Deed::Letter("people-a".into())).bring.as_deref(), Some("people-a"));
}

#[test]
fn editing_and_adding_change_the_rows() {
    let mut hand = Hand::new(letters(), &["edit", "add"], |p| {
        p.onedit = Some(tells(|id, text| hear(format!("{id}={text}"))));
        p.onadd = Some(teller(|text| hear(format!("+{text}"))));
        p.change = Some(told(|rows: Vec<ListRow>| hear(rows.len())));
    });
    let typed = |text: &str| Press { value: text.into(), ..Press::default() };
    let enter = || Press { key: "Enter".into(), ..Press::default() };
    let input = hand.act(Deed::Open("B".into())).focus;
    assert!(input.is_some_and(|id| id.ends_with("-in")));
    hand.with(Deed::Type, typed(" Bee "));
    hand.with(Deed::TypeKey("B".into()), enter());
    hand.act(Deed::Leave("B".into()));
    assert_eq!(hand.rows[1].title, "Bee");
    hand.act(Deed::Open("C".into()));
    hand.with(Deed::Type, typed("Sea"));
    hand.with(Deed::TypeKey("C".into()), Press { key: "Escape".into(), ..Press::default() });
    hand.act(Deed::Leave("C".into()));
    assert_eq!(hand.rows[2].title, "C");
    hand.with(Deed::Draft, typed("A"));
    let next = hand.with(Deed::DraftKey, enter()).focus;
    assert!(next.is_some_and(|id| id.ends_with("-add")));
    assert_eq!((hand.rows.len(), hand.rows[5].id.as_str(), hand.mind.list.draft.as_str()), (6, "A 2", ""));
    hand.with(Deed::DraftKey, enter());
    assert_eq!(hand.rows.len(), 6);
    assert_eq!(heard(), ["5", "B=Bee", "6", "+A"]);
}

#[test]
fn deleting_moves_the_focus_and_can_be_undone() {
    let mut rows = letters();
    rows[3] = rows[3].clone().locked();
    let mut hand = Hand::new(rows, &["delete", "many"], |p| p.ondelete = Some(lister(|ids| hear(ids.join("")))));
    let deeds = hand.key("B", "Delete");
    assert_eq!(hand.order(), "ACDE");
    assert_eq!(deeds.focus, Some(hand.kit.spot("C")));
    assert_eq!(hand.mind.list.ghosts.len(), 1);
    hand.act(Deed::Remove("D".into()));
    assert_eq!(hand.order(), "ACDE");
    hand.act(Deed::Undo);
    assert_eq!(hand.order(), "ABCDE");
    assert!(hand.mind.list.undo.is_none() && hand.mind.list.ghosts.is_empty());
    hand.act(Deed::Pick("A".into()));
    hand.act(Deed::Pick("E".into()));
    hand.act(Deed::BulkRemove);
    assert_eq!(hand.order(), "BCD");
    assert!(hand.mind.list.picked.is_empty());
    let old = hand.mind.list.undo.as_ref().map_or(0, |undo| undo.mark);
    hand.act(Deed::Remove("B".into()));
    hand.act(Deed::Calm(old));
    assert!(hand.mind.list.undo.is_some());
    assert_eq!(heard(), ["B", "AE", "B"]);
}

#[test]
fn dragging_lays_a_row_where_it_is_let_go() {
    let mut hand = Hand::new(letters(), &["reorder"], |p| p.onmove = Some(moved(|to| hear(format!("{} {}-{} before {}", to.id, to.from, to.to, to.before)))));
    let at = |y: f64| Press { page: (10.0, y), buttons: 1, ..Press::default() };
    hand.grab("B");
    hand.with(Deed::Edge, Press { offset: (0.0, 2.0), ..at(142.0) });
    assert_eq!(hand.mind.list.grab.as_ref().and_then(|grab| grab.tall), Some(40.0));
    hand.act(Deed::Over(0, 3));
    hand.with(Deed::Track, at(200.0));
    let deeds = hand.act(Deed::Drop);
    assert_eq!(hand.order(), "ACDBE");
    assert!(deeds.focus.is_some_and(|id| id.ends_with("-grip")) && hand.mind.list.still);
    hand.grab("E");
    hand.act(Deed::Over(0, 0));
    hand.act(Deed::Drop);
    assert_eq!(hand.order(), "EACDB");
    hand.grab("A");
    hand.act(Deed::Over(0, 4));
    hand.act(Deed::Quit);
    hand.act(Deed::Drop);
    hand.grab("A");
    hand.act(Deed::Drop);
    assert_eq!(hand.order(), "EACDB");
    hand.grab("A");
    hand.act(Deed::Over(0, 2));
    hand.with(Deed::Track, Press { buttons: 0, ..at(300.0) });
    assert_eq!(hand.order(), "ECADB");
    assert_eq!(heard(), ["B 1-3 before E", "E 4-0 before A", "A 1-2 before D"]);
}

#[test]
fn a_row_dropped_beside_sunk_or_pinned_rows_lands_where_it_shows() {
    let mut rows = letters();
    rows[0] = rows[0].clone().done();
    let mut hand = Hand::new(rows, &["reorder", "sink"], |_| {});
    assert_eq!(hand.shown(), "BCDEA");
    hand.grab("B");
    hand.act(Deed::Over(0, 5));
    hand.act(Deed::Drop);
    assert_eq!(hand.shown(), "CDEBA");
    assert_eq!(hand.mind.said, "B moved to 4 of 5");
    assert_eq!(hand.mind.list.land.as_ref().map(|land| land.2), Some(3));
}

#[test]
fn the_arrow_keys_move_the_focus_and_the_rows() {
    let mut hand = Hand::new(letters(), &["reorder", "edit"], |_| {});
    let next = hand.key("A", "ArrowDown").focus;
    assert_eq!(next, Some(hand.kit.spot("B")));
    assert_eq!(hand.key("A", "End").focus, Some(hand.kit.spot("E")));
    assert_eq!(hand.key("A", "d").focus, Some(hand.kit.spot("D")));
    hand.with(Deed::Key("A".into()), Press { key: "ArrowDown".into(), alt: true, ..Press::default() });
    assert_eq!(hand.order(), "BACDE");
    assert_eq!(hand.mind.said, "A moved to 2 of 5");
    hand.with(Deed::Shift("A".into()), Press { key: "End".into(), ..Press::default() });
    hand.with(Deed::Shift("A".into()), Press { key: "ArrowDown".into(), ..Press::default() });
    assert_eq!(hand.order(), "BCDEA");
    hand.act(Deed::Move("B".into(), true));
    assert_eq!(hand.order(), "BCDEA");
}

#[test]
fn a_board_moves_rows_between_lanes() {
    let rows = vec![listrow("A").status("Todo"), listrow("B").status("Todo"), listrow("C").status("Doing")];
    let mut hand = Hand::new(rows, &["board", "reorder"], |p| {
        p.group_by = Some("status".into());
        p.notes = Some([("Todo", ""), ("Doing", ""), ("Done", "")].into());
        p.onmove = Some(moved(|to| hear(format!("{} {}", to.id, to.group))));
    });
    assert_eq!(hand.kit.board(&hand.mind.list, &hand.rows).len(), 3);
    hand.grab("A");
    hand.act(Deed::Over(2, 0));
    hand.act(Deed::Drop);
    assert_eq!(find(&hand.rows, "A").and_then(|row| row.status.clone()).as_deref(), Some("Done"));
    hand.with(Deed::Shift("B".into()), Press { key: "ArrowRight".into(), ..Press::default() });
    assert_eq!(find(&hand.rows, "B").and_then(|row| row.status.clone()).as_deref(), Some("Doing"));
    assert_eq!(hand.kit.board(&hand.mind.list, &hand.rows).len(), 3);
    assert_eq!(heard(), ["A Done", "B Doing"]);
}

fn mail() -> Hand {
    let mut rows = letters();
    rows[0] = rows[0].clone().unread();
    Hand::new(rows, &["inbox"], |p| {
        p.left = Some(RowActs(vec![rowact("Unread").flips("unread")]));
        p.right = Some(RowActs(vec![rowact("Snooze"), rowact("Archive").away()]));
        p.onact = Some(tells(|id, name| hear(format!("{name} {id}"))));
        p.onopen = Some(teller(|id| hear(format!("open {id}"))));
    })
}

#[test]
fn a_swipe_opens_acts_or_springs_back() {
    let mut hand = mail();
    hand.swipe("B", -20.0);
    assert!(hand.mind.list.swung.is_none());
    hand.swipe("B", -60.0);
    assert_eq!(hand.mind.list.swung, Some(("B".into(), Side::Right)));
    hand.act(Deed::Do("B".into(), "Archive".into()));
    assert_eq!(hand.order(), "ACDE");
    hand.swipe("C", -(2.0 * STEP + 120.0));
    assert_eq!(hand.order(), "ADE");
    assert_eq!(hand.mind.list.ghosts.last().and_then(|ghost| ghost.side), Some(Side::Right));
    hand.swipe("A", STEP + 120.0);
    assert!(!hand.rows[0].has("unread"));
    assert_eq!(heard(), ["Archive B", "Archive C", "Unread A"]);
}

#[test]
fn a_scroll_or_a_lost_finger_never_acts() {
    let mut hand = mail();
    let down = Press { page: (200.0, 50.0), buttons: 1, ..Press::default() };
    hand.with(Deed::Hold("B".into()), down.clone());
    hand.with(Deed::Pull("B".into()), Press { page: (150.0, 180.0), ..down.clone() });
    assert_eq!(hand.mind.list.pull, 0.0);
    hand.act(Deed::Let("B".into()));
    hand.with(Deed::Hold("B".into()), down.clone());
    hand.with(Deed::Pull("B".into()), Press { page: (-300.0, 50.0), ..down.clone() });
    hand.act(Deed::Quit);
    hand.act(Deed::Let("B".into()));
    hand.with(Deed::Hold("B".into()), down.clone());
    hand.with(Deed::Pull("B".into()), Press { page: (-300.0, 50.0), buttons: 0, ..Press::default() });
    hand.act(Deed::Let("B".into()));
    assert_eq!(hand.order(), "ABCDE");
    assert!(hand.mind.list.swung.is_none() && heard().is_empty());
}

#[test]
fn opening_a_row_marks_it_read() {
    let mut hand = mail();
    hand.act(Deed::Press("A".into()));
    assert!(!hand.rows[0].has("unread"));
    assert_eq!(heard(), ["open A"]);
}

#[test]
fn search_filter_sort_and_pins_choose_what_is_shown() {
    let rows = vec![listrow("Item 10").kind("Work").amount(5, "USD"), listrow("item 9").kind("Home").amount(50, "USD"), listrow("Note").kind("Work").pinned().amount(7, "USD")];
    let mut hand = Hand::new(rows, &["search", "filter", "reorder"], |p| p.sort = Some(["Title", "Amount"].into()));
    assert_eq!(hand.shown(), "NoteItem 10item 9");
    hand.act(Deed::Sort("Title".into()));
    assert_eq!(hand.shown(), "Noteitem 9Item 10");
    assert!(!hand.kit.sorts(&hand.mind.list));
    hand.act(Deed::Sort("Amount".into()));
    hand.act(Deed::Sort("Amount".into()));
    assert_eq!(hand.shown(), "Noteitem 9Item 10");
    hand.act(Deed::Sort(String::new()));
    hand.act(Deed::Only("Home".into()));
    assert_eq!(hand.shown(), "item 9");
    hand.with(Deed::Find, Press { value: "note".into(), ..Press::default() });
    assert_eq!((hand.shown().as_str(), hand.mind.said.as_str()), ("", "0 found"));
    hand.act(Deed::Wipe);
    assert_eq!(hand.shown(), "NoteItem 10item 9");
    assert_eq!(natural("file 2", "file 10"), std::cmp::Ordering::Less);
}

#[test]
fn new_rows_wait_behind_a_pill() {
    let track = Track::default();
    let build = |rows: Vec<ListRow>| {
        let track = track.clone();
        Hand::new(rows, &["fresh"], move |p| p.track = Some(track))
    };
    let hand = build(letters());
    assert_eq!(hand.shown(), "ABCDE");
    let mut rows = letters();
    rows.insert(0, "New".into());
    let mut hand = build(rows);
    assert_eq!((hand.shown().as_str(), hand.kit.waiting(&hand.mind.list, &hand.rows)), ("ABCDE", 1));
    hand.act(Deed::See);
    assert_eq!(hand.shown(), "NewABCDE");
}

#[test]
fn more_rows_come_in_steps_and_ask_the_app_once() {
    let mut hand = Hand::new(letters(), &["endless"], |p| {
        p.more = Some(2.into());
        p.onmore = Some(otttter_components::kit::sect::runner(|| hear("more")));
    });
    assert_eq!(hand.kit.most(&hand.mind.list), 2);
    hand.act(Deed::Near);
    hand.act(Deed::Near);
    assert!(hand.kit.most(&hand.mind.list) >= 5 && heard().is_empty());
    hand.act(Deed::Near);
    hand.act(Deed::Near);
    assert_eq!(heard(), ["more"]);
}

#[test]
fn what_people_change_is_remembered() {
    let words = ["checklist", "edit", "add", "delete", "reorder"];
    let mut hand = Hand::new(letters(), &words, |p| p.remember = Some("trip".into()));
    hand.act(Deed::Tick("C".into()));
    hand.act(Deed::Remove("A".into()));
    hand.act(Deed::Open("B".into()));
    hand.with(Deed::Type, Press { value: "Bee".into(), ..Press::default() });
    hand.act(Deed::Leave("B".into()));
    hand.with(Deed::Draft, Press { value: "Own".into(), ..Press::default() });
    hand.act(Deed::Add);
    hand.act(Deed::Move("E".into(), true));
    let kept = hand.kit.save(&hand.mind, &ListRows(hand.rows.clone()));
    let next = Hand::new(letters(), &words, |p| p.remember = Some("trip".into()));
    let mut mind = Mind::default();
    let back = next.kit.load(&mut mind, &kept).0;
    assert_eq!(back.iter().map(|row| row.title.as_str()).collect::<Vec<_>>(), ["Bee", "C", "E", "D", "Own"]);
    assert!(back[1].has("done"));
    assert_eq!(next.kit.load(&mut mind, "broken").0.len(), 5);
}

#[test]
fn a_changed_order_tells_each_row_how_far_it_came() {
    let order = |text: &str| text.chars().map(String::from).collect::<Vec<_>>();
    let mut flow = Flow::default();
    flow.step(&order("ABC"), false);
    assert!(flow.moves.is_empty() && flow.fresh.is_empty());
    flow.step(&order("CABD"), false);
    assert_eq!(flow.moves, [("C".to_string(), 2), ("A".to_string(), -1), ("B".to_string(), -1)]);
    assert_eq!(flow.fresh, ["D"]);
    flow.step(&order("ACBD"), true);
    assert!(flow.moves.is_empty());
}

#[test]
fn numbers_come_in_every_style() {
    let marks = |mark: &'static str| {
        let html = bare(&page(move || listing!(mark: mark, items: ["A", "B", "C", "D"])));
        html.split("data-mark=\"").skip(1).filter_map(|rest| rest.split_once('>')?.1.split('<').next().map(String::from)).collect::<Vec<_>>().join(" ")
    };
    assert_eq!(marks("1"), "1. 2. 3. 4.");
    assert_eq!(marks("01"), "01 02 03 04");
    assert_eq!(marks("a"), "a. b. c. d.");
    assert_eq!(marks("I"), "I. II. III. IV.");
    let deep = bare(&page(|| listing!(mark: "1.1", items: [listrow("A").inside([listrow("B").inside(["C"])])])));
    assert!(deep.contains(">1.1<") && deep.contains(">1.1.1<") && deep.contains("<ol"));
}

#[test]
fn nested_boxes_menus_and_forms_are_told_right() {
    let html = bare(&page(|| listing!(checklist, name: "trip", reorder, edit, menu: ["Pin"], items: [listrow("Pack").inside([listrow("Boots").done(), listrow("Lamp")])])));
    assert!(html.contains("aria-checked=\"mixed\"") && html.contains("name=\"trip\"") && html.contains("value=\"Boots\""));
    assert!(html.contains("aria-haspopup=\"menu\"") && html.contains("role=\"status\""));
    let shown = bare(&page(|| listing!(items: ["A", "B", "C"], more: 1, title: "All")));
    assert!(shown.matches("data-late").count() == 2 && shown.contains("Show 2 more"));
    let put = bare(&page(|| listing!(cards, items: [listrow("A").icon(icons::star())], put: ("A", p!["Own words"]))));
    assert!(put.contains("Own words"));
}
