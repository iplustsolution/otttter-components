#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::choose::{jump, levels, matching, paint, ready, walk, One, Run, Sort};
use otttter_components::kit::Selectbox;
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

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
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

    fn shut(&self, key: &str) -> String {
        self.fire("keydown", "ot-sl-btn", Event { key: key.into(), ..Event::default() })
    }

    fn key(&self, key: &str) -> String {
        self.fire("keydown", "role=\"listbox\"", Event { key: key.into(), ..Event::default() })
    }

    fn typed(&self, text: &str) -> String {
        self.fire("input", "ot-sl-ask", Event { value: text.into(), ..Event::default() })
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

fn value(page: &str) -> String {
    let input = page.split("type=\"hidden\"").nth(1).unwrap_or_default().split('>').next().unwrap_or_default();
    input.split(" value=\"").nth(1).unwrap_or_default().split('"').next().unwrap_or_default().to_string()
}

fn rows(page: &str) -> usize {
    page.matches("role=\"option\"").count()
}

fn plain(view: fn() -> Node) -> String {
    otttter_reactivity::Scope::new().render(view).to_string()
}

fn some(names: &[&str]) -> Vec<Rc<One>> {
    names.iter().map(|name| Rc::new(One { value: name.to_lowercase(), text: name.to_string(), ..One::default() })).collect()
}

fn found(all: &[Rc<One>], typed: &str) -> Vec<String> {
    matching(all, typed).into_iter().map(|(one, _)| one.text.clone()).collect()
}

#[test]
fn keys_walk_past_what_cannot_be_picked() {
    let off = [false, true, false, false];
    assert_eq!(walk("ArrowDown", Some(0), &off, 1), Some(2));
    assert_eq!(walk("ArrowDown", Some(3), &off, 1), Some(0));
    assert_eq!(walk("ArrowUp", Some(2), &off, 1), Some(0));
    assert_eq!(walk("ArrowUp", None, &off, 1), Some(3));
    assert_eq!(walk("End", Some(0), &off, 1), Some(3));
    assert_eq!(walk("Home", Some(3), &off, 1), Some(0));
    assert_eq!(walk("PageDown", Some(0), &off, 1), Some(3));
    assert_eq!(walk("ArrowRight", Some(0), &off, 1), None);
    assert_eq!(walk("ArrowDown", None, &[], 1), None);
    assert_eq!(walk("ArrowDown", Some(0), &[true, true], 1), None);
}

#[test]
fn a_grid_walks_in_four_directions() {
    let off = [false; 7];
    assert_eq!(walk("ArrowRight", Some(0), &off, 3), Some(1));
    assert_eq!(walk("ArrowDown", Some(1), &off, 3), Some(4));
    assert_eq!(walk("ArrowUp", Some(4), &off, 3), Some(1));
    assert_eq!(walk("ArrowLeft", Some(0), &off, 3), Some(0));
    assert_eq!(walk("ArrowDown", Some(5), &off, 3), Some(5));
}

#[test]
fn letters_jump_and_the_same_letter_goes_on() {
    let texts: Vec<(String, bool)> = ["Peru", "Poland", "Portugal", "Panama"].iter().map(|text| (text.to_string(), *text == "Panama")).collect();
    assert_eq!(jump(&texts, None, "p"), Some(0));
    assert_eq!(jump(&texts, Some(0), "p"), Some(1));
    assert_eq!(jump(&texts, Some(2), "pp"), Some(0));
    assert_eq!(jump(&texts, Some(0), "por"), Some(2));
    assert_eq!(jump(&texts, Some(0), "pa"), None);
    assert_eq!(jump(&texts, Some(0), ""), None);
}

#[test]
fn the_search_puts_starts_first_and_forgives_a_typo() {
    let all = some(&["South Africa", "Afghanistan", "Japan", "Kenya"]);
    assert_eq!(found(&all, "af"), ["Afghanistan", "South Africa"]);
    assert_eq!(found(&all, "jpan"), ["Japan"]);
    assert_eq!(found(&all, "  "), ["South Africa", "Afghanistan", "Japan", "Kenya"]);
    assert!(found(&all, "zzzz").is_empty());
}

#[test]
fn ready_lists_have_values_and_names() {
    for kind in ["country", "currency", "language", "timezone", "theme", "priority", "status", "month", "weekday", "hour", "color", "size", "model"] {
        let all = ready(kind);
        assert!(all.len() >= 3, "{kind}");
        assert!(all.iter().all(|one| !one.text.is_empty() && !one.value.is_empty()), "{kind}");
        let mut values: Vec<&str> = all.iter().map(|one| one.value.as_str()).collect();
        values.sort_unstable();
        values.dedup();
        assert_eq!(values.len(), all.len(), "{kind}");
    }
    assert!(ready("nothing").is_empty());
}

#[test]
fn meters_and_colors_only_take_what_they_know() {
    assert_eq!(levels("Speed 5, Depth 12, Broken"), [("Speed".to_string(), 5), ("Depth".to_string(), 5)]);
    for good in ["#fff", "#8b5cf6", "tomato", "rgb(1, 2, 3)", "oklch(70% 0.1 200)"] {
        assert!(paint(good).is_some(), "{good}");
    }
    for bad in ["", "#12", "red;}", "url(x)", "rgb(1)\"/><script>", "var(--x)"] {
        assert!(paint(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_tree_shows_one_level_and_searches_all_of_them() {
    let p = Selectbox::<Node> { options: Some(vec!["Asia/India/Pune", "Asia/Japan", "Remote"].into()), look: Look { words: vec!["tree", "find"], ..Look::default() }, ..Selectbox::default() };
    let all = p.all();
    let sorts = |run: &Run| p.board(&all, run, "").stops.iter().map(|stop| (stop.sort, stop.one.text.clone())).collect::<Vec<_>>();
    assert_eq!(sorts(&Run::default()).iter().map(|(sort, _)| *sort).collect::<Vec<_>>(), [Sort::Branch, Sort::Row]);
    assert_eq!(sorts(&Run { path: Some(vec!["Asia".into()]), ..Run::default() }).len(), 2);
    assert_eq!(sorts(&Run { typed: "pune".into(), ..Run::default() }).len(), 1);
}

#[test]
fn the_shortest_call_opens_and_picks_with_keys() {
    let live = Live::new(|| selectbox!("Country", options: ["India", "Japan", "Peru"], name: "country"));
    assert_eq!(value(&live.draw()), "");
    assert!(live.shut("ArrowDown").contains("data-open=\"key\""));
    live.key("ArrowDown");
    let node = live.click("list-1\"");
    assert_eq!(value(&node), "Japan");
    assert!(!node.contains("data-open=\"key\""));
}

#[test]
fn letters_choose_while_the_list_is_closed() {
    let live = Live::new(|| selectbox!("Country", options: ["India", "Japan", "Peru"], name: "country"));
    assert_eq!(value(&live.shut("p")), "Peru");
    assert_eq!(value(&live.shut("ArrowLeft")), "Peru");
}

#[test]
fn a_locked_or_disabled_select_does_not_move() {
    let views: [fn() -> Node; 4] = [
        || selectbox!("A", options: ["One", "Two"], value: "One", name: "a", disabled),
        || selectbox!("A", options: ["One", "Two"], value: "One", name: "a", readonly),
        || selectbox!("A", options: ["One", "Two"], value: "One", name: "a", lock),
        || selectbox!("A", options: ["One", "Two"], value: "One", name: "a", lock: "Ask an owner"),
    ];
    for view in views {
        let live = Live::new(view);
        assert_eq!(value(&live.shut("t")), "One");
        assert!(!live.shut("ArrowDown").contains("data-open=\"key\""));
    }
}

#[test]
fn an_option_that_is_off_says_why() {
    let live = Live::new(|| selectbox!("Size", options: ["S", "M"], values: ["s", "m"], off: ["m"], off_why: ["Sold out"], name: "size", value: "s"));
    live.shut("ArrowDown");
    let page = live.click("list-1\"");
    assert_eq!(value(&page), "s");
    assert!(page.matches("Sold out").count() >= 2);
}

#[test]
fn a_risky_option_asks_first() {
    let view: fn() -> Node = || selectbox!("Role", options: ["Viewer", "Editor", "Owner"], value: "Viewer", name: "role", confirm: "Sure?", risky: ["Owner"]);
    let live = Live::new(view);
    live.shut("ArrowDown");
    let page = live.click("list-2\"");
    assert_eq!(value(&page), "Viewer");
    assert!(page.contains("Sure?"));
    assert_eq!(value(&live.click("ot-sl-no\"")), "Viewer");
    live.click("list-2\"");
    assert_eq!(value(&live.click("ot-sl-yes\"")), "Owner");
    live.shut("ArrowDown");
    assert_eq!(value(&live.click("list-1\"")), "Editor");
}

#[test]
fn undo_clear_reset_and_steps_change_the_value() {
    let live = Live::new(|| selectbox!("Month", kind: "month", value: "3", default: "1", steps, reset, clear, undo, name: "month"));
    assert_eq!(value(&live.click("aria-label=\"Next option\"")), "4");
    assert_eq!(value(&live.click("ot-sl-undo")), "3");
    assert_eq!(value(&live.click("aria-label=\"Back to default\"")), "1");
    assert_eq!(value(&live.click("aria-label=\"Clear\"")), "");
}

#[test]
fn picking_again_takes_it_back() {
    let live = Live::new(|| selectbox!("A", options: ["One", "Two"], value: "One", again, name: "a"));
    live.shut("ArrowDown");
    assert_eq!(value(&live.click("list-0\"")), "");
}

#[test]
fn what_was_typed_can_be_created() {
    heard();
    let live = Live::new(|| selectbox!("Label", options: ["Bug"], make, made: hear, change: |name| hear(format!("now {name}")), name: "label"));
    live.shut("ArrowDown");
    assert!(live.typed("Idea").contains("Create"));
    assert!(!live.typed("bug").contains("Create"));
    live.typed("Idea");
    assert_eq!(value(&live.key("Enter")), "Idea");
    assert_eq!(heard(), ["Idea", "now Idea"]);
}

#[test]
fn trying_opening_and_closing_are_told() {
    heard();
    let live = Live::new(|| selectbox!("A", options: ["One", "Two"], value: "One", trying: |now| hear(format!("try {now}")), opened: |_| hear("open"), closed: |now| hear(format!("closed {now}"))));
    live.shut("ArrowDown");
    live.key("ArrowDown");
    live.key("Escape");
    assert_eq!(heard(), ["open", "try Two", "try One", "closed One"]);
}

#[test]
fn a_group_folds_and_opens_again() {
    let live = Live::new(|| selectbox!("Food", options: ["Apple", "Leek"], groups: ["Fruit", "Vegetable"], fold));
    let before = rows(&live.draw());
    assert_eq!(rows(&live.click("ot-sl-headtext")), before - 1);
    assert_eq!(rows(&live.click("ot-sl-headtext")), before);
}

#[test]
fn a_failed_list_can_be_tried_again_and_empty_text_means_fine() {
    heard();
    let live = Live::new(|| selectbox!("A", options: ["One"], failed: "No answer", retry: |_| hear("retry")));
    assert!(live.draw().contains("No answer"));
    live.click("ot-sl-near");
    assert_eq!(heard(), ["retry"]);
    let fine = plain(|| selectbox!("A", options: ["One"], failed: "", retry: |_| hear("retry")));
    assert_eq!(rows(&fine), 1);
    assert!(!fine.contains("Try again"));
}

#[test]
fn a_server_search_waits_for_enough_letters() {
    let live = Live::new(|| selectbox!("A", options: ["Ada"], search: |_| {}, find_from: 2));
    assert!(live.draw().contains("Type 2 letters to search"));
    assert_eq!(rows(&live.typed("a")), 0);
    assert_eq!(rows(&live.typed("ad")), 1);
    let busy = plain(|| selectbox!("A", options: ["Ada"], search: |_| {}, loading));
    assert_eq!(rows(&busy), 0);
    assert!(busy.contains("ot-sl-bone") && !busy.contains("1 result"));
}

#[test]
fn a_required_select_speaks_up_after_it_was_left_empty() {
    let live = Live::new(|| selectbox!("Seat", options: ["Window"], required, missing: "Pick a seat"));
    assert!(!live.draw().contains("Pick a seat"));
    live.shut("ArrowDown");
    assert!(live.key("Escape").contains("Pick a seat"));
}

#[test]
fn a_short_plain_list_over_the_field_lines_up_with_the_choice() {
    let line = |page: String| page.split(" data-line=\"").nth(1).map(|rest| rest[..1].to_string());
    assert_eq!(line(plain(|| selectbox!("A", place: "over", options: ["One", "Two", "Three"], value: "Three"))).as_deref(), Some("2"));
    assert_eq!(line(plain(|| selectbox!("A", place: "over", options: ["One", "Two"]))).as_deref(), Some("0"));
    let views: [fn() -> Node; 5] = [
        || selectbox!("A", options: ["One", "Two"], value: "Two"),
        || selectbox!("A", place: "over", options: ["One", "Two"], value: "Two", find),
        || selectbox!("A", place: "over", options: ["One", "Two"], value: "Two", hints: ["", "Second line"]),
        || selectbox!("A", place: "over", options: ["One", "Two"], value: "Two", groups: ["G", "G"]),
        || selectbox!("A", place: "over", options: ["1", "2", "3", "4", "5", "6", "7", "8"], value: "2"),
    ];
    for view in views {
        assert_eq!(line(plain(view)), None);
    }
}

#[test]
fn closing_after_a_pick_tells_the_new_value() {
    heard();
    let live = Live::new(|| selectbox!("A", options: ["One", "Two"], value: "One", closed: hear));
    live.shut("ArrowDown");
    live.click("list-1\"");
    assert_eq!(heard(), ["Two"]);
}

#[test]
fn the_tab_key_reaches_the_buttons_in_the_list_before_it_closes() {
    let live = Live::new(|| selectbox!("A", options: ["One"], more: |_| {}, action: "Add", act: |_| {}, name: "a"));
    let tab = || Event { key: "Tab".into(), ..Event::default() };
    let open = |page: String| page.contains("data-open=\"key\"");
    assert!(open(live.shut("ArrowDown")));
    assert!(open(live.key("Tab")));
    assert!(open(live.fire("keydown", "ot-sl-more\"", tab())));
    let enter = live.fire("keydown", "ot-sl-more\"", Event { key: "Enter".into(), ..Event::default() });
    assert_eq!(value(&enter), "");
    assert!(!open(live.fire("keydown", "ot-sl-action\"", tab())));
    let bare = Live::new(|| selectbox!("A", options: ["One"]));
    bare.shut("ArrowDown");
    assert!(!open(bare.key("Tab")));
}

#[test]
fn a_dirty_text_stays_text() {
    let page = plain(|| selectbox!("A", options: ["<b>x</b>"], hints: ["<script>1</script>"], dots: ["red\"/><script>"], foot: "<i>", error: "<u>"));
    for bad in ["<b>x", "<script>", "<i>", "<u>"] {
        assert!(!page.contains(bad), "{bad}");
    }
}

#[test]
fn every_way_follows_the_rules() {
    let page = Live::new(|| {
        div![
            selectbox!("A", chip, clear, options: ["One"], value: "One"), selectbox!("B", chip, hide_label, options: ["One"], value: "One"), selectbox!("C", button, solid, options: ["One"]),
            p!["Go ", selectbox!("D", inline, options: ["One"], value: "One")], selectbox!("E", icon_only, kind: "theme"), selectbox!("F", card, kind: "model", about: ["One"]),
            selectbox!("G", segments, options: ["One", "Two"], value: "One"), selectbox!("H", wheel, kind: "hour", value: "07:00"), selectbox!("I", tree, find, options: ["A/B", "C"]),
            selectbox!("J", list: "grid", options: ["One"], images: ["/a.png"]), selectbox!("K", kind: "color", sheet), selectbox!("L", float, options: ["One"]), selectbox!(options: ["One"]),
        ]
    })
    .draw();
    assert!(!page.contains("<select"));
    assert!(!page.contains("onclick=\""));
    assert!(!page.contains(">B:<"));
}

macro_rules! ten {
    () => {
        div![
            selectbox!("A", kind: "country", chip, clear), selectbox!("B", kind: "model", card), selectbox!("C", tree, find, options: ["A/B", "C"]), selectbox!("D", options: ["One"], undo, steps),
            selectbox!("E", segments, options: ["One"]), selectbox!("F", wheel, kind: "hour"), selectbox!("G", options: ["One"], holo), selectbox!("H", options: ["One"], confirm: "Sure?"),
            selectbox!("I", options: ["One"], make), selectbox!("J", kind: "timezone", fold),
        ]
    };
}

fn crowd() -> Node {
    div![ten!(), ten!(), ten!(), ten!(), ten!(), ten!()]
}

#[test]
fn sixty_rich_selects_fit_on_one_page() {
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(|| otttter_reactivity::Scope::new().render(|| crowd().to_string())).unwrap().join().unwrap();
    assert!(page.matches("ot-sl-btn").count() >= 48);
}
