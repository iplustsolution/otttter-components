#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::choose::combo::{days, mails, times};
use otttter_components::kit::numeric::{conversions, rounded};
use otttter_components::kit::picker::Date;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl Into<String>) {
    HEARD.with(|all| all.borrow_mut().push(text.into()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

const INPUT: &str = "ot-cb-input";

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        heard();
        let live = Live { scope: otttter_reactivity::Scope::new(), view };
        live.draw();
        live
    }

    fn draw(&self) -> String {
        for _ in 0..5 {
            self.scope.render(self.view);
            self.scope.run_effects();
        }
        let page = self.scope.render(self.view).to_string();
        let problems = rules::problems(&Page::parse(&page));
        assert!(problems.is_empty(), "{}", problems.join("\n"));
        page
    }

    fn fire(&self, name: &str, wanted: &str, event: Event) -> String {
        let node = self.scope.render(self.view);
        handler(&node, name, wanted).expect("a handler").call(event);
        self.draw()
    }

    fn typed(&self, text: &str) -> String {
        self.fire("input", INPUT, Event { value: text.into(), ..Event::default() })
    }

    fn key(&self, key: &str) -> String {
        self.fire("keydown", INPUT, Event { key: key.into(), ..Event::default() })
    }

    fn open(&self) -> String {
        self.fire("click", INPUT, Event::default())
    }

    fn click(&self, wanted: &str) -> String {
        self.fire("click", wanted, Event::default())
    }
}

fn handler(node: &Node, name: &str, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, name, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == name && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, name, wanted)),
        _ => None,
    }
}

fn part(page: &str, wanted: impl Fn(&otttter_components_check::html::Element) -> bool, name: &str) -> String {
    Page::parse(page).all().find(|(_, element)| wanted(element)).and_then(|(_, element)| element.attr(name).map(str::to_string)).unwrap_or_default()
}

fn text(page: &str) -> String {
    part(page, |one| one.role() == "combobox", "value")
}

fn input(page: &str, name: &str) -> String {
    part(page, |one| one.role() == "combobox", name)
}

fn sent(page: &str) -> String {
    part(page, |one| one.attr("name") == Some("sent"), "value")
}

fn rows(page: &str) -> Vec<String> {
    Page::parse(page).all().filter(|(_, one)| one.role() == "option").map(|(_, one)| one.attr("data-value").unwrap_or_default().to_string()).collect()
}

fn values(all: Vec<otttter_components::kit::form::Choice>) -> Vec<String> {
    all.into_iter().map(|one| one.value).collect()
}

fn today() -> Date {
    Date::new(2026, 12, 25)
}

#[test]
fn typing_narrows_and_free_text_stays_the_value() {
    let live = Live::new(|| combo!("City", options: ["Paris", "Tokyo", "Toronto", "Lima"], name: "sent", oninput: |e: Event| hear(format!("in {}", e.value)), onchange: |e: Event| hear(format!("out {}", e.value))));
    let page = live.typed("to");
    assert_eq!((rows(&page), text(&page), sent(&page)), (vec!["Tokyo".into(), "Toronto".into()], "to".into(), "to".into()));
    assert!(page.contains("2 results") && page.contains("ot-sl-lit"));
    assert_eq!((input(&page, "aria-expanded"), input(&page, "aria-activedescendant")), ("true".into(), String::new()));
    let page = live.key("Enter");
    assert_eq!((sent(&page), input(&page, "aria-expanded")), ("to".into(), "false".into()));
    assert_eq!(heard(), ["in to", "out to"]);
}

#[test]
fn a_pick_by_mouse_fills_the_field_and_tells_once() {
    let live = Live::new(|| combo!("City", options: ["Paris", "Tokyo"], change: |text: String| hear(text), closed: |_| hear("closed")));
    live.typed("tok");
    let page = live.click("data-value=\"Tokyo\"");
    assert_eq!((text(&page), input(&page, "aria-expanded")), ("Tokyo".into(), "false".into()));
    assert_eq!(rows(&live.open()), ["Paris", "Tokyo"]);
    assert_eq!(heard(), ["Tokyo", "closed"]);
}

#[test]
fn arrows_move_a_mark_while_the_field_keeps_the_focus() {
    let live = Live::new(|| combo!("City", options: ["Paris", "Tokyo", "Lima"], off: ["Tokyo"], off_why: ["Full"]));
    let page = live.key("ArrowDown");
    assert!(input(&page, "aria-activedescendant").ends_with("-list-0") && page.contains("Full"));
    let page = live.key("ArrowDown");
    assert!(input(&page, "aria-activedescendant").ends_with("-list-2"));
    assert!(page.contains("form=\"\""));
    let page = live.key("Escape");
    assert_eq!((input(&page, "aria-expanded"), page.contains("form=\"\"")), ("false".into(), false));
}

#[test]
fn a_strict_field_only_keeps_what_is_in_the_list() {
    let live = Live::new(|| combo!("Country", options: ["India", "Japan"], values: ["IN", "JP"], strict, value: "IN", name: "sent", change: |text: String| hear(text)));
    let page = live.draw();
    assert_eq!((text(&page), sent(&page)), ("India".into(), "IN".into()));
    let page = live.typed("Atlantis");
    assert_eq!((text(&page), sent(&page)), ("Atlantis".into(), "IN".into()));
    let page = live.key("Tab");
    assert_eq!((text(&page), sent(&page)), ("India".into(), "IN".into()));
    assert!(page.contains("Atlantis is not in the list"));
    live.typed("jap");
    let page = live.key("Tab");
    assert_eq!((text(&page), sent(&page)), ("Japan".into(), "JP".into()));
    live.typed("");
    assert_eq!(sent(&live.key("Tab")), "");
    assert_eq!(heard(), ["JP", ""]);
}

#[test]
fn the_rest_of_the_word_shows_in_grey_and_an_arrow_takes_it() {
    let live = Live::new(|| combo!("City", options: ["Paris", "Tokyo"], complete));
    let page = live.typed("tok");
    assert!(page.contains("ot-cb-ghost") && page.contains(">yo</span>"));
    assert_eq!(text(&live.key("ArrowRight")), "Tokyo");
    live.typed("pa");
    assert_eq!(text(&live.key("Tab")), "Paris");
}

#[test]
fn a_joined_field_completes_the_last_word_only() {
    let live = Live::new(|| combo!("Labels", options: ["bug", "docs", "feature"], join: ",", first, name: "sent"));
    let page = live.typed("bug, fe");
    assert_eq!(rows(&page), ["feature"]);
    live.click("data-value=\"feature\"");
    let page = live.open();
    assert_eq!((sent(&page), rows(&page)), ("bug, feature, ".into(), vec!["docs".to_string()]));
}

#[test]
fn groups_become_tabs() {
    let live = Live::new(|| combo!("Find", options: ["Home", "Ada", "Bob"], groups: ["Pages", "People", "People"], tabs));
    live.open();
    let page = live.key("ArrowRight");
    assert_eq!(rows(&page), ["Home"]);
    assert_eq!(rows(&live.key("ArrowRight")), ["Ada", "Bob"]);
    assert_eq!(rows(&live.key("ArrowRight")).len(), 3);
}

#[test]
fn suggestions_can_be_made_in_rust_while_typing() {
    let live = Live::new(|| combo!("Name", suggest: |text| if text.is_empty() { Vec::new() } else { vec![format!("{text}-app"), format!("{text}-hub")] }, first));
    assert_eq!(rows(&live.typed("otter")), ["otter-app", "otter-hub"]);
}

#[test]
fn a_new_name_can_be_made() {
    let live = Live::new(|| combo!("Label", options: ["Bug"], strict, make, made: |text: String| hear(format!("made {text}")), change: |text: String| hear(text), name: "sent"));
    live.typed("Docs");
    let page = live.key("Tab");
    assert_eq!((text(&page), sent(&page)), ("Docs".into(), "Docs".into()));
    assert_eq!(heard(), ["made Docs", "Docs"]);
}

#[test]
fn an_undo_brings_back_the_value_from_before_the_typing() {
    let live = Live::new(|| combo!("City", options: ["Paris", "Tokyo"], value: "Paris", undo));
    live.typed("tok");
    live.click("data-value=\"Tokyo\"");
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(text(&live.click("ot-sl-undo")), "Paris");
    let page = live.fire("focus", INPUT, Event::default());
    assert!(page.contains("aria-expanded=\"false\""));
}

#[test]
fn clearing_leaves_the_list_shut() {
    let live = Live::new(|| combo!("City", options: ["Paris", "Tokyo"], value: "Paris", clear));
    live.click("aria-label=\"Clear\"");
    let page = live.fire("focus", INPUT, Event::default());
    assert_eq!(text(&page), "");
    assert!(page.contains("aria-expanded=\"false\""));
}

#[test]
fn a_date_is_read_from_words() {
    let first = |typed: &str| values(days(typed, today())).into_iter().next().unwrap_or_default();
    for (typed, wanted) in [
        ("tom", "2026-12-26"), ("friday", "2027-01-01"), ("next mon", "2026-12-28"), ("last friday", "2026-12-18"), ("in 3 days", "2026-12-28"), ("3 days ago", "2026-12-22"), ("2w", "2027-01-08"), ("+1m", "2027-01-25"),
        ("12 mar", "2027-03-12"), ("March 12, 2028", "2028-03-12"), ("feb 29", "2028-02-29"), ("29 feb 2027", ""), ("2027-02-03", "2027-02-03"), ("3/4", "2027-03-04"), ("31/12/26", "2026-12-31"), ("28", "2026-12-28"),
        ("end of m", "2026-12-31"), ("zebra", ""), ("99999999999 days", ""), ("0", ""),
    ] {
        assert_eq!(first(typed), wanted, "{typed}");
    }
    assert_eq!(values(days("3/4", today())), ["2027-03-04", "2027-04-03"]);
    assert_eq!(days("", today())[0].hint.as_deref(), Some("Today"));
}

#[test]
fn a_time_is_read_from_how_people_write_it() {
    let read = |typed: &str| values(times(typed, 30, false));
    assert_eq!(read("9"), ["09:00", "21:00", "09:30"]);
    assert_eq!(read("930p"), ["21:30"]);
    assert_eq!(read("2:15"), ["14:15", "02:15"]);
    assert_eq!((read("17"), read("noon"), read("12am"), read("0730")), (vec!["17:00".into(), "17:30".into()], vec!["12:00".into()], vec!["00:00".into(), "00:30".into()], vec!["07:30".into()]));
    assert!(read("25").is_empty() && read("9:75").is_empty() && read("é9").is_empty() && read("9é9").is_empty() && read("९००").is_empty());
    assert_eq!((read("").len(), times("", 0, true).len()), (48, 1440));
    assert_eq!(times("9p", 30, false)[0].text, "9:00 PM");
}

#[test]
fn a_typed_date_or_time_settles_when_people_leave() {
    let live = Live::new(|| combo!("Due", kind: "date", today: "2026-12-25", name: "sent"));
    live.typed("tomorrow");
    let page = live.key("Tab");
    assert_eq!((text(&page), sent(&page)), ("Sat, 26 Dec 2026".into(), "2026-12-26".into()));
    let page = plain(|| combo!("At", kind: "time", value: "21:30"));
    assert_eq!(text(&page), "9:30 PM");
}

fn plain(view: fn() -> Node) -> String {
    otttter_reactivity::Scope::new().render(view).to_string()
}

#[test]
fn mail_sums_and_units_answer_while_typing() {
    assert_eq!(values(mails("ana", None))[0], "ana@gmail.com");
    assert_eq!(values(mails("ana@p", None)), ["ana@proton.me"]);
    assert!(mails("ana b", None).is_empty() && mails("", None).is_empty());
    assert_eq!(values(mails("ana@", Some(&["acme.com"].into()))), ["ana@acme.com"]);
    assert_eq!((rounded(0.1 + 0.2), rounded(1234567.891), rounded(0.000123456)), ("0.3".into(), "1234567.89".into(), "0.00012346".into()));
    assert_eq!(conversions("5 km to mi")[0].0, "3.1069 mi");
    assert_eq!(conversions("32 f in c")[0].0, "0 °C");
    assert!(conversions("2 lbs").iter().any(|(text, _)| text == "0.90718 kg"));
    assert!(conversions("km").is_empty() && conversions("5 zebras").is_empty());
    let live = Live::new(|| combo!("Sum", kind: "math", first));
    live.typed("12*4");
    assert_eq!(text(&live.key("Tab")), "48");
}

#[test]
fn a_locked_field_does_not_open() {
    for view in [(|| combo!("City", options: ["Paris"], value: "Paris", readonly)) as fn() -> Node, || combo!("City", options: ["Paris"], value: "Paris", lock: "Ask an owner")] {
        let live = Live::new(view);
        live.open();
        let page = live.key("ArrowDown");
        assert_eq!((input(&page, "aria-expanded"), text(&page)), ("false".into(), "Paris".into()));
    }
}

#[test]
fn a_quiet_field_waits_for_a_letter_and_a_staying_list_never_closes() {
    let live = Live::new(|| combo!("City", options: ["Paris"], quiet));
    assert_eq!(input(&live.open(), "aria-expanded"), "false");
    assert_eq!(input(&live.typed("p"), "aria-expanded"), "true");
    let live = Live::new(|| combo!("City", options: ["Paris"], stay, closed: |_| hear("closed")));
    live.typed("p");
    let page = live.key("Escape");
    assert_eq!(input(&page, "aria-expanded"), "true");
    assert!(heard().is_empty());
}

#[test]
fn a_server_search_a_failure_and_a_guess() {
    let page = plain(|| combo!("Customer", options: ["Ada"], search: |_| {}, loading));
    assert!(page.contains("ot-sl-bone") && page.contains("Loading…"));
    let page = plain(|| combo!("Customer", options: ["Ada"], failed: "No answer", retry: |_| {}));
    assert!(page.contains("No answer") && page.contains("Try again") && rows(&page).is_empty());
    let live = Live::new(|| combo!("Fruit", options: ["Banana", "Apple"], find_from: 2));
    assert!(live.typed("b").contains("Type 2 letters to search"));
    assert_eq!(rows(&live.typed("bananna")), ["Banana"]);
}
