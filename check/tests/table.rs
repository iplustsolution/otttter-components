#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::many::lister;
use otttter_components::kit::picker::Date;
use otttter_components::kit::table::column::Side;
use otttter_components::kit::table::sums::{self, Ask, How, Rule};
use otttter_components::kit::table::{edited, ordered, paged, worked, Asks, Cols, Deed, Done, Kit, Mood, Pulse, Views};
use otttter_components::kit::tick::{Kid, Part, Press};
use otttter_components::kit::DataTable;
use otttter_components::{column, datatable, tableview, TableColumn};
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
    }
    page
}

fn today() -> Option<Date> {
    Date::parse("2026-12-26")
}

fn orders() -> DataTable<()> {
    DataTable {
        cols: Some(Cols(vec![
            "No".into(),
            column("Customer").kind("person"),
            column("Status").kind("status").edit().choices(["Draft", "Paid", "Failed"]),
            column("Total").kind("money").total("sum").edit(),
            column("Placed").kind("date").edit(),
            column("Paid").kind("bool").edit(),
        ])),
        rows: Some(
            [
                ["1", "Ada Reed | ada@example.com", "Paid", "$1,200.50", "2026-12-01", "yes"],
                ["2", "Omar Blunt | omar@example.com", "Failed", "80", "2026-11-20", "no"],
                ["3", "Zoe Hart | zoe@example.com", "Draft", "", "2026-12-24", "no"],
                ["4", "Ben Cole | ben@example.com", "Paid", "9.5", "2025-03-02", "yes"],
                ["5", "Ivy Lane | ivy@example.com", "Failed", "450", "2026-12-12", "no"],
            ]
            .into(),
        ),
        today: Some("2026-12-26".into()),
        ..DataTable::default()
    }
}

struct Hand {
    kit: Kit,
    mood: Mood,
    query: String,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut DataTable<()>)) -> Hand {
        let mut p = orders();
        words.iter().for_each(|word| p.look.set_in(word, DataTable::<()>::WORDS));
        set(&mut p);
        let picked = p.first_picked();
        Hand { kit: Kit::new(p, "t").0, mood: Mood { picked, ..Mood::default() }, query: String::new() }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Done {
        let mut done = self.kit.act(&mut self.mood, &self.query, &deed, &press);
        if let Some(query) = done.query.take() {
            self.query = query;
        }
        std::mem::take(&mut done.calls).into_iter().for_each(|call| call());
        done
    }

    fn act(&mut self, deed: Deed) -> Done {
        self.with(deed, Press::default())
    }

    fn type_in(&mut self, deed: Deed, text: &str) -> Done {
        self.with(deed, Press { value: text.into(), ..Press::default() })
    }

    fn key(&mut self, deed: Deed, key: &str) -> Done {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn shift(&mut self, deed: Deed) -> Done {
        self.with(deed, Press { shift: true, ..Press::default() })
    }

    fn ids(&self) -> Vec<String> {
        let seen = self.kit.see(&self.mood, &self.query);
        seen.shown().map(|at| seen.ids[at].clone()).collect()
    }

    fn order(&self) -> String {
        self.ids().join(" ")
    }

    fn cell(&self, id: &str, column: usize) -> String {
        let seen = self.kit.see(&self.mood, &self.query);
        let at = seen.ids.iter().position(|one| one == id).unwrap_or_default();
        seen.cell(at, column).to_string()
    }
}

fn people(count: usize) -> Vec<Vec<String>> {
    (0..count).map(|at| vec![format!("Person {at:04}"), (count - at).to_string(), ["Red", "Blue", "Green"][at % 3].to_string()]).collect()
}

#[test]
fn amounts_are_read_the_way_people_write_them() {
    let us = [("$1,200.50", 1200.5), ("(80)", -80.0), ("-€4.2", -4.2), ("1.2M", 1_200_000.0), ("3k", 3000.0), ("12%", 12.0), ("1,234", 1234.0), ("0,5", 0.5), ("$.75", 0.75), ("\u{2212}7", -7.0), ("5 MB", 5.0)];
    for (text, want) in us {
        assert_eq!(sums::amount(text, false), Some(want), "{text}");
    }
    assert_eq!(sums::amount("1.234,5", true), Some(1234.5));
    assert_eq!(sums::amount("1.234", true), Some(1234.0));
    assert_eq!((sums::amount("none", false), sums::amount("", false)), (None, None));
}

#[test]
fn sorting_knows_numbers_dates_versions_and_choices() {
    let sort = |kind: &str, texts: &[&str], up: bool| {
        let columns = [column("A").kind(kind)];
        let rows: Vec<Vec<String>> = texts.iter().map(|text| vec![text.to_string()]).collect();
        let sorts = [(0, up)];
        let ask = Ask { columns: &columns, today: today(), query: "", sifts: &[], sorts: &sorts };
        ask.order(&rows).into_iter().map(|at| texts[at].to_string()).collect::<Vec<_>>().join("  ")
    };
    assert_eq!(sort("money", &["$12,400", "$9,200", "", "$80.5"], true), "$80.5  $9,200  $12,400  ");
    assert_eq!(sort("money", &["$12,400", "$9,200", "", "$80.5"], false), "$12,400  $9,200  $80.5  ");
    assert_eq!(sort("text", &["v1.10", "v1.9", "v1.2", "V2.0"], true), "v1.2  v1.9  v1.10  V2.0");
    assert_eq!(sort("date", &["2026-12-01", "1 Mar 2025", "2026-02-10"], true), "1 Mar 2025  2026-02-10  2026-12-01");
    assert_eq!(sort("text", &["10", "9", "100"], true), "9  10  100");
    assert_eq!(sort("bool", &["yes", "no", "true"], false), "yes  true  no");
    let mut hand = Hand::new(&["sortable"], |_| ());
    hand.act(Deed::SortTo(2, true));
    assert_eq!(hand.order(), "3 1 4 2 5");
}

#[test]
fn several_columns_sort_together_and_keep_equal_rows_in_place() {
    let mut hand = Hand::new(&["sortable"], |p| p.onsort = Some(ordered(|name, down| hear(format!("{name} {down}")))));
    hand.act(Deed::Sort(2));
    hand.shift(Deed::Sort(3));
    assert_eq!(hand.order(), "3 4 1 2 5");
    hand.shift(Deed::Sort(3));
    assert_eq!(hand.order(), "3 1 4 5 2");
    hand.shift(Deed::Sort(3));
    assert_eq!(hand.order(), "3 1 4 2 5");
    hand.act(Deed::Sort(2));
    assert_eq!(hand.order(), "2 5 1 4 3");
    assert_eq!(heard().last().map(String::as_str), Some("Status true"));
    hand.act(Deed::Unsort(2));
    assert_eq!(hand.order(), "1 2 3 4 5");
    let start = Hand::new(&["sortable"], |p| p.sort = Some("-Total".into()));
    assert_eq!(start.order(), "1 5 2 4 3");
}

#[test]
fn filters_of_every_kind_fit_together() {
    let mut hand = Hand::new(&["filters", "search"], |p| p.onfilter = Some(teller(hear)));
    hand.act(Deed::Any(2, "Paid".into()));
    assert_eq!(hand.order(), "1 4");
    hand.act(Deed::Any(2, "Failed".into()));
    assert_eq!(hand.order(), "1 2 4 5");
    hand.type_in(Deed::Low(3), "80");
    assert_eq!(hand.order(), "1 2 5");
    hand.type_in(Deed::High(3), "$500");
    assert_eq!(hand.order(), "2 5");
    hand.act(Deed::Within(4, -29, 0));
    assert_eq!(hand.order(), "5");
    assert_eq!(heard().last().map(String::as_str), Some("Status: Paid|Failed; Total: 80..500; Placed: 2026-11-27..2026-12-26"));
    hand.act(Deed::Drop(4));
    hand.act(Deed::Drop(3));
    hand.act(Deed::Any(2, "Paid".into()));
    assert_eq!(hand.order(), "2 5");
    hand.act(Deed::Clear);
    assert_eq!(hand.order(), "1 2 3 4 5");
    hand.act(Deed::How(1, How::Starts));
    hand.type_in(Deed::Word(1), "be");
    assert_eq!(hand.order(), "4");
    hand.act(Deed::How(1, How::Lacks));
    assert_eq!(hand.order(), "1 2 3 5");
}

#[test]
fn rules_survive_being_written_down() {
    let columns = [column("A").kind("money"), column("B").kind("date"), column("C").kind("status"), column("D").filter("text")];
    let rules = [Rule::Between(Some(2.5), None), Rule::Days(Date::parse("2026-01-02"), Date::parse("2026-03-04")), Rule::Any(vec!["Paid".into(), "Not sent".into()]), Rule::Words(How::Ends, "ton".into())];
    for (own, rule) in columns.iter().zip(rules) {
        assert_eq!(Rule::read(own, &rule.write(), today()), Some(rule));
    }
    assert_eq!(Rule::read(&columns[0], "> 100", today()), Some(Rule::Between(Some(100.0), None)));
    assert_eq!(Rule::read(&columns[0], "", today()), None);
}

#[test]
fn search_finds_phrases_first_and_words_after() {
    let mut hand = Hand::new(&["search"], |_| ());
    hand.type_in(Deed::Find, "ada reed");
    assert_eq!((hand.order().as_str(), hand.query.as_str()), ("1", "ada reed"));
    hand.type_in(Deed::Find, "failed omar");
    assert_eq!(hand.order(), "2");
    hand.type_in(Deed::Find, "nobody");
    assert_eq!(hand.order(), "");
    assert_eq!(hand.mood.said, "0 rows found");
    let done = hand.act(Deed::Wipe);
    assert_eq!((hand.ids().len(), done.focus.as_deref()), (5, Some("table-t-search")));
}

#[test]
fn choices_count_what_the_other_filters_leave() {
    let own = column("Tags").kind("tags");
    let counted = sums::counted(&own, &["red, blue", "blue", "", "Blue, green"]);
    assert_eq!(counted.iter().find(|(name, _)| name.eq_ignore_ascii_case("blue")).map(|(_, count)| *count), Some(3));
    let (low, high, bars) = sums::histogram(&[1.0, 2.0, 2.0, 10.0], 3).unwrap_or_default();
    assert_eq!((low, high, bars), (1.0, 10.0, vec![3, 0, 1]));
}

#[test]
fn pages_cut_the_rows_and_come_back_to_the_first() {
    let mut hand = Hand::new(&["sortable", "search"], |p| {
        p.cols = Some(["Name", "Rank", "Team"].into());
        p.rows = Some(people(95).into());
        p.page_size = Some(10.into());
        p.sizes = Some([10, 50].into());
        p.onpage = Some(paged(hear));
    });
    let leaf = hand.kit.see(&hand.mood, "").leaf;
    assert_eq!((leaf.from, leaf.to, leaf.pages, leaf.total), (0, 10, 10, 95));
    hand.act(Deed::Page(10));
    assert_eq!((hand.ids().len(), hand.ids()[0].as_str()), (5, "Person 0090"));
    hand.type_in(Deed::Goto, "4");
    assert_eq!(hand.ids()[0], "Person 0030");
    hand.type_in(Deed::Goto, "999");
    assert_eq!(hand.kit.page(&hand.mood), 10);
    hand.act(Deed::Page(4));
    hand.act(Deed::Size(50));
    assert_eq!((hand.ids().len(), hand.ids()[0].as_str()), (50, "Person 0000"));
    assert_eq!(heard(), ["10", "4", "10", "4", "1"]);
    hand.act(Deed::Page(2));
    hand.act(Deed::Sort(1));
    assert_eq!(hand.ids()[0], "Person 0094");
    hand.act(Deed::Page(2));
    hand.type_in(Deed::Find, "Person 000");
    assert_eq!((hand.kit.page(&hand.mood), hand.ids().len()), (1, 10));
    let flat = |page, pages| sums::steps(page, pages).into_iter().map(|page| page.map_or("…".into(), |page| page.to_string())).collect::<Vec<_>>().join(" ");
    assert_eq!((flat(1, 5), flat(1, 20), flat(10, 20), flat(19, 20)), ("1 2 3 4 5".into(), "1 2 3 4 5 … 20".into(), "1 … 9 10 11 … 20".into(), "1 … 16 17 18 19 20".into()));
}

#[test]
fn more_adds_rows_below() {
    let mut hand = Hand::new(&["more"], |p| {
        p.rows = Some(people(45).into());
        p.cols = Some(["Name", "Rank"].into());
        p.page_size = Some(20.into());
    });
    assert_eq!(hand.ids().len(), 20);
    let done = hand.act(Deed::More);
    assert_eq!((hand.ids().len(), done.focus), (40, Some(hand.kit.row_id("Person 0020"))));
    hand.act(Deed::More);
    assert_eq!((hand.ids().len(), hand.mood.said.as_str()), (45, "45 of 45 shown"));
}

#[test]
fn totals_skip_what_is_empty() {
    let money = column("A").kind("money");
    let texts = ["$10", "", "30", "20", "20"];
    let all = |how: &str| sums::total(&money, how, &texts, today());
    assert_eq!((all("sum"), all("avg"), all("min"), all("max"), all("median"), all("count"), all("distinct")), (Some(80.0), Some(20.0), Some(10.0), Some(30.0), Some(20.0), Some(4.0), Some(3.0)));
    assert_eq!(sums::total(&money, "sum", &["", ""], today()), None);
    assert_eq!(sums::total(&money, "sum", &["0.1", "0.2"], today()), Some(0.3));
    assert_eq!(sums::total(&column("B").kind("bool"), "yes", &["yes", "no", "true"], today()), Some(2.0));
    assert_eq!(money.summed("sum", 1234.5), "$1,234.50");
}

#[test]
fn picking_takes_ranges_pages_and_everything() {
    let mut hand = Hand::new(&["pick", "sortable"], |p| {
        p.page_size = Some(4.into());
        p.change = Some(lister(|all| hear(all.join(" "))));
    });
    hand.act(Deed::Pick("2".into()));
    hand.shift(Deed::Pick("4".into()));
    assert_eq!(hand.mood.picked.join(" "), "2 3 4");
    hand.shift(Deed::Pick("3".into()));
    assert_eq!(hand.mood.picked.join(" "), "2");
    hand.act(Deed::Whole);
    assert_eq!(hand.mood.picked.len(), 4);
    hand.act(Deed::Whole);
    assert!(hand.mood.picked.is_empty());
    hand.act(Deed::Every);
    assert_eq!(hand.mood.picked.join(" "), "1 2 3 4 5");
    hand.act(Deed::Nobody);
    assert_eq!(heard(), ["2", "2 3 4", "2", "2 1 3 4", "", "1 2 3 4 5", ""]);
    let mut one = Hand::new(&["single"], |_| ());
    one.act(Deed::Pick("2".into()));
    one.shift(Deed::Pick("5".into()));
    assert_eq!(one.mood.picked.join(" "), "5");
}

#[test]
fn editing_follows_enter_escape_and_tab() {
    let mut hand = Hand::new(&["editable"], |p| p.onedit = Some(edited(|row, title, new| hear(format!("{row} {title} {new}")))));
    let done = hand.act(Deed::Edit("2".into(), 3));
    assert_eq!((done.focus.as_deref(), hand.mood.edit.as_ref().map(|edit| edit.draft.as_str())), (Some("table-t-input"), Some("80")));
    hand.type_in(Deed::Draft, "abc");
    hand.key(Deed::DraftKey, "Enter");
    assert_eq!(hand.mood.edit.as_ref().and_then(|edit| edit.wrong.as_deref()), Some("Type a number"));
    hand.type_in(Deed::Draft, "$95.50");
    let done = hand.key(Deed::DraftKey, "Enter");
    assert_eq!((hand.cell("2", 3).as_str(), done.focus), ("95.5", Some(hand.kit.cell_id("2", 3))));
    hand.act(Deed::Edit("2".into(), 3));
    hand.type_in(Deed::Draft, "1");
    hand.key(Deed::DraftKey, "Escape");
    assert_eq!((hand.cell("2", 3).as_str(), hand.mood.edit.is_none()), ("95.5", true));
    hand.act(Deed::Edit("2".into(), 3));
    hand.type_in(Deed::Draft, "70");
    hand.key(Deed::DraftKey, "Tab");
    assert_eq!(hand.mood.edit.as_ref().map(|edit| (edit.row.as_str(), edit.column)), Some(("2", 4)));
    hand.act(Deed::Blur("2".into(), 3));
    assert!(hand.mood.edit.is_some());
    hand.type_in(Deed::Draft, "4 dec 2026");
    hand.act(Deed::Blur("2".into(), 4));
    assert_eq!((hand.cell("2", 3).as_str(), hand.cell("2", 4).as_str()), ("70", "2026-12-04"));
    hand.act(Deed::Spot("3".into(), 2));
    hand.act(Deed::Choose("Paid".into()));
    hand.act(Deed::Flip("1".into(), 5));
    assert_eq!((hand.cell("3", 2).as_str(), hand.cell("1", 5).as_str()), ("Paid", "no"));
    assert_eq!(heard(), ["2 Total 95.5", "2 Total 70", "2 Placed 2026-12-04", "3 Status Paid", "1 Paid no"]);
}

#[test]
fn an_edit_gives_way_once_the_app_has_saved_it() {
    let mut hand = Hand::new(&["editable"], |_| ());
    hand.act(Deed::Edit("2".into(), 3));
    hand.type_in(Deed::Draft, "99");
    hand.key(Deed::DraftKey, "Enter");
    if let Some(rows) = &mut hand.kit.p.rows {
        rows.0[1][3] = "120".into();
    }
    assert_eq!(hand.cell("2", 3), "120");
}

#[test]
fn removed_rows_can_come_back_until_the_time_is_up() {
    let mut hand = Hand::new(&["removable", "pick"], |p| {
        p.onremove = Some(lister(|all| hear(all.join(" "))));
        p.onaction = Some(worked(|job, all| hear(format!("{job} {}", all.join(" ")))));
    });
    let done = hand.act(Deed::Remove("2".into()));
    assert_eq!((hand.order().as_str(), done.focus.as_deref()), ("1 3 4 5", Some("table-t-undo")));
    let bury = done.later[0].1.clone();
    hand.act(Deed::Undo);
    hand.act(bury);
    assert_eq!((hand.ids().len(), heard().len()), (5, 0));
    hand.act(Deed::Pick("1".into()));
    hand.act(Deed::Pick("4".into()));
    hand.act(Deed::Bulk("Archive".into()));
    let done = hand.act(Deed::RemoveAll);
    assert!(hand.mood.picked.is_empty());
    hand.act(done.later[0].1.clone());
    assert_eq!((hand.order().as_str(), heard()), ("2 3 5", vec!["Archive 1 4".to_string(), "1 4".to_string()]));
}

#[test]
fn groups_hold_their_rows_and_fold() {
    let mut hand = Hand::new(&["fold"], |p| p.group = Some("Status".into()));
    assert_eq!(hand.order(), "3 1 4 2 5");
    hand.act(Deed::Fold("Paid".into()));
    assert_eq!(hand.order(), "3 2 5");
    hand.act(Deed::Fold("Paid".into()));
    assert_eq!(hand.ids().len(), 5);
}

#[test]
fn trees_hang_children_under_parents_and_survive_circles() {
    let tree = |rows: &[[&str; 2]], folded: &[&str]| {
        let mut hand = Hand::new(&["fold"], |p| {
            p.cols = Some(["Task", "Parent"].into());
            p.rows = Some(rows.iter().map(|row| row.iter().map(|text| text.to_string()).collect::<Vec<_>>()).collect::<Vec<_>>().into());
            p.under = Some("Parent".into());
        });
        folded.iter().for_each(|name| {
            hand.act(Deed::Fold(name.to_string()));
        });
        hand.order()
    };
    let rows = [["Build", ""], ["Draw", "Plan"], ["Plan", ""], ["Sketch", "Draw"], ["Ship", "Lost"]];
    assert_eq!(tree(&rows, &[]), "Build Plan Draw Sketch Ship");
    assert_eq!(tree(&rows, &["Draw"]), "Build Plan Draw Ship");
    assert_eq!(tree(&[["A", "B"], ["B", "A"], ["C", ""]], &[]).split(' ').count(), 3);
}

#[test]
fn columns_hide_move_pin_and_stretch() {
    let mut hand = Hand::new(&["columns", "movable", "resize"], |_| ());
    let shown = |hand: &Hand| hand.kit.visible(&hand.mood).iter().map(ToString::to_string).collect::<String>();
    assert_eq!(shown(&hand), "012345");
    hand.act(Deed::Hide(1));
    hand.act(Deed::Shift(3, false));
    assert_eq!(shown(&hand), "03245");
    hand.act(Deed::Pin(5, Some(Side::Left)));
    assert_eq!(shown(&hand), "50324");
    hand.act(Deed::Carry(4));
    hand.act(Deed::Over(3));
    hand.act(Deed::Let);
    assert_eq!(shown(&hand), "50432");
    hand.with(Deed::Grip(3), Press { page: (300.0, 0.0), offset: (140.0, 0.0), ..Press::default() });
    hand.with(Deed::Pull, Press { page: (360.0, 0.0), buttons: 1, ..Press::default() });
    hand.with(Deed::Pull, Press { page: (900.0, 0.0), buttons: 0, ..Press::default() });
    assert_eq!((hand.kit.wide(&hand.mood, 3), hand.mood.drag.is_none()), (Some(200.0), true));
    hand.act(Deed::Reset);
    assert_eq!(shown(&hand), "012345");
    for at in 0..6 {
        hand.act(Deed::Hide(at));
    }
    assert_eq!(shown(&hand), "5");
}

#[test]
fn rows_move_by_hand_and_by_keys() {
    let mut hand = Hand::new(&["reorder", "sortable"], |p| p.onorder = Some(lister(|all| hear(all.join(" ")))));
    hand.act(Deed::Lift("1".into()));
    hand.act(Deed::Above("3".into()));
    hand.act(Deed::Let);
    assert_eq!(hand.order(), "2 3 1 4 5");
    let done = hand.key(Deed::RowKey("5".into()), "ArrowUp");
    assert_eq!((hand.order().as_str(), done.focus), ("2 3 1 5 4", Some(format!("{}-grip", hand.kit.row_id("5")))));
    assert_eq!(heard(), ["2 3 1 4 5", "2 3 1 5 4"]);
}

#[test]
fn choices_are_kept_and_read_back() {
    let mut hand = Hand::new(&["columns", "filters", "sortable"], |_| ());
    hand.act(Deed::SortTo(3, false));
    hand.act(Deed::Any(2, "Paid".into()));
    hand.act(Deed::Hide(5));
    hand.act(Deed::Pin(0, Some(Side::Left)));
    hand.act(Deed::Wider(3, 40));
    hand.act(Deed::Dense(0));
    let text = hand.kit.save(&hand.mood);
    let mut next = Mood::default();
    hand.kit.load(&mut next, &text);
    assert_eq!(hand.kit.save(&next), text);
    assert_eq!((next.sorts, next.hidden, next.dense), (Some(vec![(3, false)]), Some(vec![5]), Some(0)));
    let mut odd = Mood::default();
    hand.kit.load(&mut odd, "filter\nwidth\tNo\tx\nsort\tGone\nrows\t-4\n\t\t");
    assert_eq!(odd.sifts, Vec::new());
}

#[test]
fn views_set_filters_and_order_at_once() {
    let mut hand = Hand::new(&[], |p| p.views = Some(Views(vec![tableview("All"), tableview("Unpaid").filter("Status", "Failed, Draft").sort("-Total"), tableview("Big").filter("Total", ">100")])));
    hand.act(Deed::View(1));
    assert_eq!(hand.order(), "5 2 3");
    hand.act(Deed::View(2));
    assert_eq!(hand.order(), "1 5");
    hand.act(Deed::View(0));
    assert_eq!(hand.ids().len(), 5);
}

#[test]
fn csv_quotes_and_disarms() {
    let row = |cells: &[&str]| cells.iter().map(|cell| cell.to_string()).collect::<Vec<_>>();
    let text = sums::csv(&row(&["Name", "Note"]), &[row(&["Ada, Reed", "say \"hi\""]), row(&["=1+1", "-5"])]);
    assert!(text.contains("\"Ada, Reed\"") && text.contains("\"say \"\"hi\"\"\"") && !text.contains("\n=1+1") && text.contains("-5"), "{text}");
    let mut hand = Hand::new(&["export", "pick"], |_| ());
    hand.act(Deed::Pick("2".into()));
    let done = hand.act(Deed::Csv(true));
    let Some(Asks::Save(file, text)) = done.asks else { panic!("no file") };
    assert_eq!((file.as_str(), text.trim().lines().count()), ("table.csv", 2));
    assert!(text.contains("Omar Blunt"));
}

#[test]
fn a_server_table_shows_what_it_is_given() {
    let mut hand = Hand::new(&["sortable", "search"], |p| {
        p.total = Some(240.into());
        p.page = Some(3.into());
        p.page_size = Some(5.into());
        p.onsearch = Some(teller(hear));
        p.onsort = Some(ordered(|name, down| hear(format!("{name} {down}"))));
    });
    let leaf = hand.kit.see(&hand.mood, "").leaf;
    assert_eq!(hand.kit.says(&leaf), "Rows 11 to 15 of 240");
    hand.act(Deed::Sort(3));
    hand.type_in(Deed::Find, "zzz");
    assert_eq!((hand.order().as_str(), heard()), ("1 2 3 4 5", vec!["Total false".to_string(), "zzz".to_string()]));
}

#[test]
fn news_marks_changed_and_new_rows() {
    let mut hand = Hand::new(&["live"], |_| ());
    let mut pulse = Pulse::default();
    let look = |hand: &Hand, pulse: &mut Pulse| {
        let seen = hand.kit.see(&hand.mood, "");
        hand.kit.notice(pulse, &hand.mood, "", &seen);
    };
    look(&hand, &mut pulse);
    assert!(pulse.news("2").iter().all(|beat| *beat == 0));
    if let Some(rows) = &mut hand.kit.p.rows {
        rows.0[1][3] = "60".into();
        rows.0[4][3] = "900".into();
        rows.0.push(["6", "Kim", "Paid", "1", "", ""].map(String::from).to_vec());
    }
    look(&hand, &mut pulse);
    assert_eq!((pulse.news("2")[3], pulse.news("5")[3], pulse.news("6")[0]), (-1, 1, 3));
}

#[test]
fn old_tables_carry_no_script_and_no_style() {
    let plain = page(|| datatable!(cols: ["Plan", "Price"], rows: [["Hobby", "$0"], ["Pro", "$12"]], striped));
    assert!(!plain.contains("<style") && !plain.contains("ot-tb") && !plain.contains(" id="), "{plain}");
    assert!(plain.contains(">Plan</th>") && plain.contains("scope=\"row\"") && plain.contains("even:bg-"));
    let shapes: [fn() -> Node; 6] = [
        || datatable!(cols: ["Plan", "Price"], rows: [["Hobby", "$0"]], bordered, class: "mt-4"),
        || datatable!(cols: ["Plan", "Price"], rows: [["Hobby", "$0"]], glass, square, id: "mine"),
        || datatable!(cols: ["#", "City"], rows: [["1", "Tokyo"]], sticky, box_class: "max-h-64"),
        || datatable!(cols: ["File", "Size"], rows: Vec::<Vec<String>>::new(), empty: "No files yet."),
        || datatable!(cols: vec!["Task".to_string()], rows: vec![vec!["Write".to_string()]], tr![th!["Total"], td!["2"]]),
        || datatable!(cols: ["Plan"], rows: [["Pro"]], caption: "Prices", head_class: "bg-orange-50", cell_class: "font-mono", row_class: "italic", box_class: "border-orange-200", label: "Plans"),
    ];
    for shape in shapes {
        assert!(!page(shape).contains("<style"));
    }
    let bound = page(|| {
        let query = state(String::from("ada"));
        datatable!(cols: ["Name", "Team"], rows: [["Ada", "Red"], ["Bo", "Blue"]], search, bind: query)
    });
    assert!(bound.contains("value=\"ada\"") && !bound.contains(">Bo<"));
}

#[test]
fn a_loop_of_plain_tables_and_a_flipping_one_draw() {
    let many = page(|| div![(0..200).map(|at| datatable!(cols: ["A", "B"], rows: [[at.to_string(), "x".to_string()]])).collect::<Vec<_>>()]);
    assert_eq!(many.matches("<table").count(), 200);
    for on in [true, false] {
        let made = otttter_reactivity::Scope::new().render(move || div![if on { datatable!(cols: ["A"], rows: [["1"]]) } else { p!["none"] }]).to_string();
        assert_eq!(made.contains("<table"), on);
    }
}

const OWN_BOX: &str = "rounded-none border-0 bg-transparent shadow-none";
const OWN_HEAD: &str = "bg-[#faf4ec] px-3 py-2.5 first:pl-5 last:pr-5";
const OWN_CELL: &str = "px-3 py-3 first:pl-5 last:pr-5";
const OWN_ROW: &str = "hover:bg-[#fdf8f2]";
const HOSTS: [(&str, &str); 2] = [("acme.dev", "Live"), ("acme.test", "Off")];

type Shape = (&'static str, fn() -> Node);

fn helper(label: &str, head: &str, columns: &[&str], rows: Vec<Node>) -> Node {
    div![
        datatable!(cols: [head, "Visitors", "Share"], label: head, box_class: OWN_BOX, head_class: OWN_HEAD, tr![td![label]]),
        datatable!(cols: columns, label: label, class: "mt-4", box_class: format!("{OWN_BOX} [&_table]:min-w-[54rem]"), head_class: OWN_HEAD, { rows }),
    ]
}

#[test]
fn tables_with_their_own_rows_keep_every_class_and_stay_light() {
    let shapes: [Shape; 8] = [
        ("acme.test", || {
            datatable!(cols: ["Host", "State", ""], hover, label: "Hosts",
                box_class: OWN_BOX, head_class: OWN_HEAD, cell_class: OWN_CELL, row_class: OWN_ROW,
                { HOSTS.iter().map(|(host, state)| tr![class: "border-t", hidden: *state == "Gone", td![class: "px-3", *host], td![*state], td![button!["type": "button", "Open"]]]).collect::<Vec<Node>>() })
        }),
        ("No rules yet.", || datatable!(cols: ["Rule", ""], hover, empty: "No rules yet.", box_class: OWN_BOX, head_class: OWN_HEAD, { Vec::<Node>::new() })),
        ("acme.dev", || datatable!(cols: ["Rule", ""], empty: "No rules yet.", box_class: OWN_BOX, head_class: OWN_HEAD, HOSTS.iter().map(|(host, _)| tr![td![*host], td![""]]).collect::<Vec<Node>>())),
        ("colspan=\"3\"", || {
            datatable!(cols: ["Event", "Email", "Web"], box_class: OWN_BOX, head_class: OWN_HEAD, cell_class: OWN_CELL, row_class: OWN_ROW,
                { HOSTS.iter().flat_map(|(host, state)| [tr![td![colspan: 3, *host]], tr![td![*state], td!["on"], td!["off"]]]).collect::<Vec<Node>>() })
        }),
        ("min-w-[54rem]", || helper("Routes", "Source", &["Path", "Target"], vec![tr![td!["/a"], td!["/b"]]])),
        ("Visitors", || div![HOSTS.iter().map(|(host, _)| helper(host, "Page", &["One"], Vec::new())).collect::<Vec<Node>>()]),
        ("acme.dev", || div![if HOSTS.len() == 2 { datatable!(cols: ["Host"], box_class: OWN_BOX, head_class: OWN_HEAD, tr![td![HOSTS[0].0]]) } else { p!["none"] }]),
        ("acme.test", || {
            div![HOSTS.iter().map(|(host, state)| match *state {
                "Off" => datatable!(cols: ["Host"], box_class: OWN_BOX, head_class: OWN_HEAD, tr![td![*host]]),
                _ => p!["live"],
            }).collect::<Vec<Node>>()]
        }),
    ];
    for (wanted, shape) in shapes {
        let html = page(shape);
        assert!(html.contains(wanted), "{wanted}: {html}");
        assert!(!html.contains("<style") && !html.contains("ot-tb") && !html.contains(" id="), "{html}");
        for word in OWN_BOX.split(' ').chain(OWN_HEAD.split(' ')) {
            assert!(html.contains(word), "{word}");
        }
        assert!(html.split("<th ").skip(1).filter_map(|rest| rest.split('>').next()).all(|head| !head.contains("px-4") && !head.contains("bg-stone-50")), "{html}");
    }
}

#[test]
fn rows_from_a_variable_stay_light_until_there_are_more_than_five_hundred() {
    let small = page(|| {
        let rows = people(500);
        datatable!(cols: ["Name", "Rank"], rows: rows, hover)
    });
    assert!(!small.contains("<style") && !small.contains("ot-tb"));
    assert_eq!(small.matches("scope=\"row\"").count(), 500);
    let scope = otttter_reactivity::Scope::new();
    let long = || datatable!(cols: ["Name", "Rank"], rows: people(2_000), hover);
    assert_eq!(scope.render(long).to_string().matches("scope=\"row\"").count(), 2_000);
    scope.run_effects();
    let awake = scope.render(long).to_string();
    assert_eq!(awake.matches("scope=\"row\"").count(), 100);
    assert!(awake.contains("aria-label=\"Next page\"") && awake.contains("<style"));
}

#[test]
fn rich_tables_draw_what_they_were_asked_for() {
    let html = page(|| {
        datatable!(
            cols: [column("Site").kind("link"), column("Owner").kind("person").pin("left"), column("Spend").kind("money").total("sum").group("Money"), column("Tax").kind("percent").group("Money")],
            rows: [["javascript:alert(1)", "Ada Reed", "10", "5"], ["example.com", "Omar Blunt", "32.5", "7"]],
            sortable, search, filters, pick, columns, menu: ["Open"], actions: ["Archive"], stack, sticky,
        )
    });
    assert!(!html.contains("href=\"javascript"));
    for want in ["$42.50", "href=\"https://example.com\"", "data-pin=\"left\"", "scope=\"colgroup\"", "role=\"row\"", "aria-label=\"Pick every row here\"", "data-title=\"Spend\""] {
        assert!(html.contains(want), "{want}");
    }
    assert!(html.contains(">Money<"));
}

fn node(part: Part<Node>) -> Node {
    let attrs = part.attrs.into_iter().map(|(name, value)| otttter::Attr { name, value: otttter::Value::Text(value) }).collect();
    let kids = part.kids.into_iter().map(|kid| match kid {
        Kid::Text(words) => Node::from(words),
        Kid::Draw(svg) => markup(svg),
        Kid::Own(own) => own,
        Kid::Part(part) => node(part),
    });
    Node::element(part.tag, attrs, kids.collect())
}

fn drawn(deeds: &[Deed]) -> String {
    let kinds = ["number", "money", "percent", "bytes", "time", "change", "date", "ago", "bool", "tags", "status", "person", "link", "email", "phone", "progress", "bar", "spark", "rating", "image", "flag", "code", "copy", "text"];
    let mut p: DataTable<Node> = DataTable {
        cols: Some(Cols(kinds.iter().map(|kind| column(*kind).kind(kind).edit()).collect())),
        rows: Some((1..=9).map(|at| kinds.iter().map(|kind| if *kind == "date" || *kind == "ago" { format!("2026-12-0{at}") } else { at.to_string() }).collect::<Vec<_>>()).collect::<Vec<_>>().into()),
        today: Some("2026-12-26".into()),
        page_size: Some(3usize.into()),
        ..DataTable::default()
    };
    for word in ["sortable", "search", "filters", "pick", "columns", "resize", "movable", "reorder", "removable", "export", "stack", "live", "rank"] {
        p.look.set_in(word, DataTable::<Node>::WORDS);
    }
    let (kit, extras) = Kit::new(p, "t");
    let mut mood = Mood::default();
    for deed in deeds {
        kit.act(&mut mood, "", deed, &Press::default());
    }
    let html = node(kit.draw(&mood, "", &mut Pulse::default(), extras)).to_string();
    let problems = rules::problems(&Page::parse(&html));
    assert!(problems.is_empty(), "{deeds:?}: {}", problems.join("\n"));
    html
}

#[test]
fn every_menu_filter_and_editor_draws_for_every_kind() {
    for at in 0..24 {
        assert!(drawn(&[Deed::Tray(at)]).contains("ot-tb-end"));
        assert!(drawn(&[Deed::Head(at)]).contains("Pin to the left"));
        drawn(&[Deed::Edit("1".into(), at)]);
        drawn(&[Deed::Sort(at)]);
    }
    assert!(drawn(&[Deed::Tray(1), Deed::Span(1, Some(2.0), Some(5.0))]).contains("ot-tb-in"));
    assert!(drawn(&[Deed::Tray(6), Deed::Within(6, -20, 0)]).contains("ot-tb-chip"));
    assert!(drawn(&[Deed::Spot("2".into(), 24)]).contains("Remove"));
    assert!(drawn(&[Deed::Every]).contains("ot-tb-float"));
}

#[test]
fn given_cells_and_details_are_your_own_nodes() {
    let html = page(|| {
        datatable!(cols: ["Name", "Do"], rows: [["Ada", ""], ["Bo", ""]], cell: |row: usize, title: &str| (title == "Do").then(|| button!["type": "button", format!("Call {row}")]), detail: |row: usize| p![format!("More {row}")])
    });
    assert!(html.contains("Call 1") && html.contains("Details of Ada") && !html.contains("More 0"));
}

#[test]
fn columns_come_from_words_or_builders() {
    let mixed = Cols(vec![TableColumn::from("A"), column("B").kind("money")]);
    assert!(!mixed.0[0].fine && mixed.0[1].fine);
    assert_eq!(column("B").kind("money").write("1234.5", None), "$1,234.50");
    assert_eq!(column("B").kind("percent").write("12", None), "12%");
    assert_eq!(column("B").kind("change").write("4.2", None), "+4.2%");
    assert_eq!(column("B").kind("ago").write("2026-12-20", today()), "6 days ago");
    assert_eq!(column("B").kind("date").write("2026-12-20", today()), "20 Dec 2026");
}
