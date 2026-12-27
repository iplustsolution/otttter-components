#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::facts::live::{FactEdits, How};
use otttter_components::kit::facts::{checks, hunts, saves, tells, Deed, FactRows, Kit};
use otttter_components::kit::many::lister;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Facts;
use otttter_components::{badge, btn, facts, icons, term, FactTerm};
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
    now: FactEdits,
}

fn rows() -> Vec<FactTerm> {
    vec![
        term("Name", "Ada").required(),
        term("Seats", 5).number().min(1).max(20).step(2),
        term("Plan", "Team").choices(["Starter", "Team", "Business"]),
        term("Labels", ["Web", "Core"]).tags(["Web", "Core", "Mobile"]),
        term("Due", "2026-12-18").date(),
        term("Open", true),
        term("Key", "abc").fixed(),
        term("Mail", "ada@example.com").email().id("mail"),
    ]
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Facts<()>)) -> Hand {
        let mut p = Facts::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Facts::<()>::WORDS));
        p.rows = Some(FactRows(rows()));
        p.onedit = Some(tells(|name, text| hear(format!("{name}={text}"))));
        set(&mut p);
        Hand { kit: Kit::new(p, "u1").0, mind: Mind::default(), now: Vec::new() }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<FactEdits> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Facts(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<FactEdits> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<FactEdits> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn type_in(&mut self, deed: Deed, text: &str) {
        self.with(deed, Press { value: text.into(), ..Press::default() });
    }

    fn edit(&mut self, name: &str, text: &str) -> Deeds<FactEdits> {
        self.act(Deed::Open(name.into()));
        self.type_in(Deed::Type(name.into()), text);
        self.key(Deed::Key(name.into()), "Enter")
    }

    fn shown(&self, name: &str) -> String {
        self.kit.shown(&self.mind.facts, &self.now, name)
    }

    fn order(&self) -> String {
        self.kit.order(&self.mind.facts).into_iter().map(|at| self.kit.rows[at].0.clone()).collect::<Vec<_>>().join(",")
    }
}

#[test]
fn a_plain_list_stays_light() {
    let html = page(|| facts!(rows: [["Name", "Ada"], ["Role", "Admin"]]));
    assert!(!html.contains("<style") && !html.contains("data-o=") && !html.contains(" id=") && !html.contains("ot-dl"));
    assert!(html.contains("<dl ") && html.contains(">Name</dt>") && html.contains(">Ada</dd>"));
    let html = page(|| facts!(rows: [["Name", "Ada"]], bordered, lg, title: "Account", text: "Yours", level: 2, class: "mt-9", id: "me", label_class: "text-red-700", value_class: "font-mono", row_class: "py-9", "data-test": "yes"));
    for text in ["<h2 ", ">Account</h2>", ">Yours</p>", "mt-9", "id=\"me\"", "text-red-700", "font-mono", "py-9", "data-test=\"yes\"", "bg-white"] {
        assert!(html.contains(text), "{text}");
    }
    let own = page(|| facts!(rows: [["Name", "Ada"]], div![dt!["Status"], dd![badge!("Active")]]));
    assert!(own.contains("<dt>Status</dt>") && !own.contains("ot-dl"));
    let none = page(|| facts!(rows: Vec::<FactTerm>::new(), empty: "Nothing yet"));
    assert!(none.contains("Nothing yet") && !none.contains("<dl"));
}

#[test]
fn a_static_rich_list_keeps_no_state() {
    let html = page(|| facts!(receipt, title: "Corner Coffee", barcode: "0412", total: "Total", currency: "USD", rows: [("Flat white", 4.5), ("Croissant", 5.25)], footer: "Thanks"));
    assert!(!html.contains("data-o=") && html.contains("$9.75") && html.contains("data-total") && html.contains("ot-dl-barcode") && html.contains("Thanks"));
}

#[test]
fn every_layout_is_valid() {
    let html = page(|| {
        let all = || vec![term("Price", 1200).money("USD").was(1000).icon(icons::star()).hint("Each month"), term("State", "Paid").status().group("More"), term("Who", "Ada Lovelace").person().tip("The owner"), term("Empty", "")];
        div![
            facts!(rows: all(), leaders), facts!(rows: all(), receipt, print), facts!(rows: all(), invoice), facts!(rows: all(), spec), facts!(rows: all(), cards, sky), facts!(rows: all(), chips),
            facts!(rows: all(), summary, roll), facts!(rows: all(), sidebar, title: "Side"), facts!(rows: all(), diff), facts!(rows: all(), hero), facts!(rows: all(), audit), facts!(rows: all(), layout: "grid"),
            facts!(rows: all(), inline), facts!(rows: all(), stacked), facts!(rows: all(), striped, dense), facts!(rows: all(), end), facts!(rows: all(), reverse), facts!(rows: all(), fold),
            facts!(rows: all(), more: 2), facts!(rows: all(), neon), facts!(rows: all(), aurora), facts!(rows: all(), clay), facts!(rows: all(), crystal), facts!(rows: all(), holo),
            facts!(rows: all(), terminal), facts!(rows: all(), sketch), facts!(rows: all(), metal), facts!(rows: all(), paper), facts!(rows: all(), loading), facts!(rows: all(), solid, rose),
            facts!(rows: all(), error: "No answer", onretry: || {}), facts!(rows: all(), actions: btn!("Go"), put: ("Empty", badge!("Mine"))),
        ]
    });
    for text in ["Mine", "No answer", "Try again", "Show 2 more", "<details", "aria-busy", "ot-dl-line", "+20%", "Not set"] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn values_are_drawn_as_what_they_are() {
    let html = page(|| facts!(today: "2026-12-10", rows: [
        term("Mail", "ada@example.com").email(), term("Call", "+1 (555) 010").phone(), term("Site", "northwind.example").link(""), term("Since", "2026-12-08").date().ago(),
        term("Key", "sk_test_4eC39HqLyjWD").secret(), term("Used", 190).of(200).unit("GB"), term("Rating", 4).rating(), term("Color", "#ea580c").swatch(), term("Wait", 5).number().unit("days"),
        term("From", "IN India").flag(), term("File", "a.pdf").file(), term("Yes", true), term("Tags", ["One", "Two"]).tags(["One"]), term("Inside", "").inside([("Left", "2")]),
    ]));
    for text in ["mailto:ada@example.com", "tel:+1555010", "https://northwind.example", "2 days ago", "Hidden", "Show Key", "190 of 200 GB", "almost full", "of 5 stars", "5 days", ">India<", ">PDF<", ">Yes<", ">Two<", ">Left<"] {
        assert!(bare(&html).contains(text), "{text}");
    }
    let smart = page(|| facts!(smart, rows: [("Mail", "ada@example.com"), ("On", "2026-12-04"), ("State", "Paid"), ("Words", "Just words")]));
    assert!(smart.contains("mailto:") && smart.contains("datetime=\"2026-12-04\"") && smart.contains("data-sort=\"status\""));
}

#[test]
fn a_total_uses_the_money_of_its_rows() {
    let html = page(|| div![facts!(total: "Sum", rows: [("A", "1.50"), ("B", "2.25")]), facts!(total: "Sum", rows: [("A", "\u{20ac}3"), ("B", "\u{20ac}4")]), facts!(total: "Sum", rows: [term("A", 3).money("INR"), term("B", 100).money("INR").muted()])]);
    assert!(html.contains(">3.75<") && html.contains("\u{20ac}7.00") && html.contains("\u{20b9}3.00"));
}

#[test]
fn a_comparison_marks_only_what_differs() {
    let html = page(|| facts!(differences, title: "Plans", columns: ["Free", "Pro"], pick: "Pro", rows: [term("Seats", ["1", "10"]), term("Updates", ["yes", "yes"])]));
    assert!(html.contains("<table") && html.contains("scope=\"col\"") && html.contains("scope=\"row\""));
    assert_eq!((bare(&html).matches("data-differs").count(), bare(&html).matches("data-other").count()), (1, 1));
    assert_eq!(bare(&html).matches("data-pick").count(), 3);
}

#[test]
fn a_value_is_edited_with_the_keyboard() {
    heard();
    let mut hand = Hand::new(&["edit"], |_| {});
    let deeds = hand.act(Deed::Open("Name".into()));
    assert!(matches!(deeds.ask, Some(Ask::Select(_))) && deeds.focus.is_some());
    hand.type_in(Deed::Type("Name".into()), "Grace");
    hand.key(Deed::Key("Name".into()), "Escape");
    assert_eq!((hand.shown("Name"), heard()), ("Ada".to_string(), Vec::new()));
    hand.edit("Name", "Grace");
    assert_eq!((hand.shown("Name"), heard()), ("Grace".to_string(), vec!["Name=Grace".to_string()]));
    hand.edit("Name", " ");
    assert_eq!(hand.mind.facts.bad, Some(("Name".into(), "Name is needed".into())));
    hand.key(Deed::Key("Name".into()), "Escape");
    hand.act(Deed::Open("Name".into()));
    hand.type_in(Deed::Type("Name".into()), "Joan");
    hand.key(Deed::Key("Name".into()), "Tab");
    assert_eq!(hand.mind.facts.open, Some(("Seats".into(), "5".into())));
    hand.key(Deed::Key("Seats".into()), "ArrowUp");
    hand.act(Deed::Leave("Seats".into()));
    assert_eq!(heard(), ["Name=Joan", "Seats=7"]);
    hand.edit("Seats", "50");
    assert_eq!(hand.mind.facts.bad, Some(("Seats".into(), "From 1 to 20".into())));
}

#[test]
fn each_kind_of_value_has_its_own_editor() {
    let mut hand = Hand::new(&["edit"], |_| {});
    let how = |hand: &Hand, name: &str| hand.kit.how(&hand.mind.facts, name);
    assert_eq!([how(&hand, "Plan"), how(&hand, "Labels"), how(&hand, "Due"), how(&hand, "Open"), how(&hand, "Key")], [Some(How::Choice), Some(How::Tags), Some(How::Day), Some(How::Switch), None]);
    heard();
    hand.act(Deed::Set("Plan".into(), "Business".into()));
    hand.act(Deed::Tag("Labels".into(), "Web".into()));
    hand.type_in(Deed::Seek, "Fast, new");
    hand.key(Deed::SeekKey("Labels".into()), "Enter");
    hand.act(Deed::Flip("Open".into()));
    hand.edit("Due", "4 jan 2027");
    hand.edit("mail", "nope");
    assert_eq!(heard(), ["Plan=Business", "Labels=Core", "Labels=Core, Fast  new", "Open=no", "Due=2027-01-04"]);
    assert!(hand.mind.facts.bad.is_some());
}

#[test]
fn enter_in_a_search_picks_the_marked_choice() {
    heard();
    let mut hand = Hand::new(&["edit"], |p| p.rows = Some(FactRows(vec![term("Zone", "Oslo").choices(["Oslo", "Paris", "Porto", "Rome"]), term("Labels", ["Web"]).tags(["Web", "Core"])])));
    hand.act(Deed::Peek("Zone".into()));
    hand.type_in(Deed::Seek, "p");
    let deeds = hand.key(Deed::SeekKey("Zone".into()), "ArrowDown");
    assert!(matches!(deeds.ask, Some(Ask::See(row, _)) if row.ends_with("-1")));
    hand.key(Deed::SeekKey("Zone".into()), "Enter");
    assert!(hand.mind.facts.shut && hand.shown("Zone") == "Porto");
    hand.act(Deed::Ready);
    hand.type_in(Deed::Seek, "r");
    hand.key(Deed::SeekKey("Zone".into()), "Enter");
    assert_eq!(hand.shown("Zone"), "Paris");
    hand.type_in(Deed::Seek, "nothing");
    hand.key(Deed::SeekKey("Zone".into()), "Enter");
    assert_eq!(hand.shown("Zone"), "Paris");
    hand.type_in(Deed::Seek, "co");
    hand.key(Deed::SeekKey("Labels".into()), "Enter");
    hand.type_in(Deed::Seek, "co");
    hand.key(Deed::SeekKey("Labels".into()), "ArrowUp");
    hand.key(Deed::SeekKey("Labels".into()), "Enter");
    hand.key(Deed::SeekKey("Labels".into()), "Enter");
    assert_eq!(heard(), ["Zone=Porto", "Zone=Paris", "Labels=Web, Core", "Labels=Web, Core, co"]);
}

#[test]
fn the_app_wins_over_an_older_edit() {
    let given = |hand: &mut Hand, past: &mut Vec<(String, String, u32)>, name: &str| {
        let mut p = Facts::<()>::default();
        p.look.set_in("edit", Facts::<()>::WORDS);
        p.rows = Some(FactRows(vec![term("Name", name), term("Phone", "1"), term("Phone", "2")]));
        *past = p.age(past);
        hand.kit = Kit::new(p, "u1").0;
    };
    let (mut hand, mut past) = (Hand::new(&["edit"], |_| {}), Vec::new());
    given(&mut hand, &mut past, "Ada");
    hand.edit("Name", "Grace");
    hand.edit("Phone 2", "3");
    given(&mut hand, &mut past, "Ada");
    assert_eq!(hand.shown("Name"), "Grace");
    given(&mut hand, &mut past, "Grace");
    given(&mut hand, &mut past, "Ada");
    assert_eq!((hand.shown("Name"), hand.shown("Phone"), hand.shown("Phone 2")), ("Ada".to_string(), "1".to_string(), "3".to_string()));
    let kept = hand.kit.save(&hand.mind, &hand.now);
    let mut next = Hand::new(&["edit"], |_| {});
    given(&mut next, &mut Vec::new(), "Ada");
    next.now = next.kit.load(&mut next.mind, &kept);
    assert_eq!((next.shown("Name"), next.shown("Phone 2")), ("Ada".to_string(), "3".to_string()));
    hand.edit("Name", "Joan");
    assert_eq!(hand.shown("Name"), "Joan");
}

#[test]
fn a_search_looks_through_every_page() {
    let all = FactRows((1..=50).map(|at| term(format!("Row {at}"), if at == 44 { 1234.0 } else { 0.0 }).money("USD")).collect());
    let mut p = Facts::<()> { rows: Some(all), ..Facts::default() };
    let edits = vec![("Row 30".to_string(), "1234".to_string())];
    p.sift(" $1,234 ", &edits);
    assert_eq!(p.count(), 2);
    p.sift("", &edits);
    assert_eq!(p.count(), 2);
    p.sift("row 44", &edits);
    assert_eq!(p.count(), 1);
    heard();
    let mut hand = Hand::new(&["search"], |p| p.hunt = Some(hunts(|words| hear(format!("find {words}")))));
    hand.type_in(Deed::Find, "ada");
    hand.key(Deed::FindKey, "Escape");
    hand.key(Deed::FindKey, "Escape");
    assert_eq!(heard(), ["find ada", "find "]);
    let html = page(|| facts!(search, page_size: 2, rows: rows()));
    assert!(html.contains("Search these details") && html.contains("Detail pages") && !html.contains(">Mail<"));
}

#[test]
fn a_light_copy_button_has_a_said_twin() {
    let html = page(|| div![facts!(rows: [term("Mail", "ada.lovelace@example.com").email().copy()]), facts!(rows: [term("Mail", "ada@example.com").email().copy()])]);
    assert_eq!((bare(&html).matches("Copy Mail").count(), bare(&html).matches("Copied Mail").count()), (2, 2));
    assert!(html.contains("ada.<wbr>lovelace@<wbr>example.<wbr>com") && !html.contains("role=\"status\""));
}

#[test]
fn an_edit_can_be_undone_checked_and_retried() {
    heard();
    let mut hand = Hand::new(&["edit", "undo"], |p| p.check = Some(checks(|_, text: &str| (text == "Bob").then_some("Taken"))));
    hand.edit("Name", "Grace");
    hand.act(Deed::Undo("Name".into()));
    assert_eq!((hand.shown("Name"), heard()), ("Ada".to_string(), vec!["Name=Grace".to_string(), "Name=Ada".to_string()]));
    hand.edit("Name", "Bob");
    assert_eq!(hand.mind.facts.bad, Some(("Name".into(), "Taken".into())));
    heard();
    let mut hand = Hand::new(&["edit"], |p| p.failed = Some(("Name", "No connection").into()));
    hand.now = vec![("Name".into(), "Grace".into())];
    assert_eq!(hand.kit.failure(&hand.mind.facts, "Name"), Some("No connection".into()));
    hand.act(Deed::Again("Name".into()));
    assert_eq!(heard(), ["Name=Grace"]);
    hand.act(Deed::Revert("Name".into()));
    assert_eq!((hand.shown("Name"), hand.kit.failure(&hand.mind.facts, "Name")), ("Ada".to_string(), None));
}

#[test]
fn a_form_saves_only_what_changed() {
    heard();
    let mut hand = Hand::new(&["form"], |p| {
        p.onedit = None;
        p.onsave = Some(saves(|all| hear(format!("{all:?}"))));
    });
    assert_eq!(hand.kit.how(&hand.mind.facts, "Name"), None);
    hand.act(Deed::Edit);
    hand.type_in(Deed::Type("Name".into()), "");
    hand.act(Deed::Save);
    assert!(hand.mind.facts.bad.is_some() && heard().is_empty());
    hand.type_in(Deed::Type("Name".into()), "Grace");
    hand.act(Deed::Set("Plan".into(), "Starter".into()));
    hand.act(Deed::Save);
    assert_eq!(heard(), ["[(\"Name\", \"Grace\"), (\"Plan\", \"Starter\")]"]);
    hand.act(Deed::Edit);
    hand.type_in(Deed::Type("Name".into()), "Joan");
    hand.act(Deed::Cancel);
    assert_eq!((hand.shown("Name"), heard()), ("Grace".to_string(), Vec::new()));
}

#[test]
fn rows_move_and_are_remembered() {
    heard();
    let mut hand = Hand::new(&["pin", "reorder"], |p| p.onorder = Some(lister(|all: Vec<String>| hear(all.join(",")))));
    hand.key(Deed::Shift("Open".into()), "Home");
    assert!(heard()[0].starts_with("Open,Name,"));
    hand.act(Deed::Grab("Open".into()));
    hand.with(Deed::Over("Plan".into()), Press { buttons: 1, ..Press::default() });
    hand.act(Deed::Over("Name".into()));
    assert!(hand.mind.facts.grab.is_none() && hand.order().starts_with("Name,Seats,Plan,Open"));
    hand.act(Deed::Pin("Key".into()));
    assert!(hand.order().starts_with("Key,Name"));
    hand.edit("Name", "Grace");
    let kept = hand.kit.save(&hand.mind, &hand.now);
    let mut next = Hand::new(&["pin", "reorder"], |_| {});
    next.now = next.kit.load(&mut next.mind, &kept);
    assert_eq!((next.order(), next.shown("Name")), (hand.order(), hand.shown("Name")));
}

#[test]
fn a_row_dropped_outside_is_let_go() {
    let mut hand = Hand::new(&["reorder"], |_| {});
    hand.act(Deed::Grab("Name".into()));
    hand.act(Deed::Drop);
    assert!(hand.mind.facts.grab.is_none() && hand.order().starts_with("Name,Seats"));
}

#[test]
fn copying_tells_and_puts_the_text_on_the_clipboard() {
    let mut hand = Hand::new(&["copy"], |_| {});
    let deeds = hand.act(Deed::Copy("Name".into(), "Ada".into()));
    assert!(matches!(deeds.ask, Some(Ask::Copy(text)) if text == "Ada") && hand.mind.said == "Copied Name");
}

#[test]
fn a_live_list_is_valid() {
    let html = page(|| {
        div![
            facts!(rows: rows(), edit, undo, sidebar, title: "Panel", today: "2026-12-10"),
            facts!(rows: rows(), form, title: "Form"),
            facts!(rows: rows(), search, pin, reorder, filled, copy, copy_all, bordered),
            facts!(rows: rows(), onedit: |_, _| {}, saving: ["Name"], failed: ("Plan", "No connection")),
        ]
    });
    for text in ["popover=\"auto\"", "role=\"switch\"", "Edit Name: Ada", "Saving", "No connection", "Search these details", "Move Name, use the arrow keys", "menuitemradio"] {
        assert!(html.contains(text), "{text}");
    }
}
