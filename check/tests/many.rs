#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::many::{pieces, toggle_value};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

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
        handler(&node, name, wanted).unwrap_or_else(|| panic!("no {name} on {wanted}")).call(event);
        self.draw()
    }

    fn click(&self, wanted: &str) -> String {
        self.fire("click", wanted, Event { pointer_type: "mouse".into(), ..Event::default() })
    }

    fn pick(&self, value: &str) -> String {
        self.click(&format!("data-value=\"{value}\""))
    }

    fn typed(&self, text: &str) -> String {
        self.fire("input", "ot-ms-input", Event { value: text.into(), ..Event::default() })
    }

    fn key(&self, key: &str, wanted: &str) -> String {
        self.fire("keydown", wanted, Event { key: key.into(), ..Event::default() })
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

fn sent(page: &str) -> String {
    let input = page.split("type=\"hidden\"").nth(1).unwrap_or_default().split('>').next().unwrap_or_default();
    input.split(" value=\"").nth(1).unwrap_or_default().split('"').next().unwrap_or_default().to_string()
}

fn offered(page: &str) -> Vec<String> {
    page.split("data-value=\"").skip(1).map(|row| row.split('"').next().unwrap_or_default().to_string()).collect()
}

const FOOD: [&str; 5] = ["Cheese", "Olives", "Basil", "Tomato", "Onion"];

#[test]
fn picking_and_dropping_changes_what_the_form_sends() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", value: ["Olives"]));
    assert_eq!(sent(&live.pick("Basil")), "Olives,Basil");
    assert_eq!(sent(&live.pick("Olives")), "Basil");
    assert_eq!(sent(&live.click("aria-label=\"Remove Basil\"")), "");
}

#[test]
fn one_input_for_every_value_when_the_form_wants_them_apart() {
    let page = Live::new(|| multiselect!("Food", options: FOOD, name: "food", value: ["Olives", "Basil"], separate)).draw();
    assert_eq!(page.matches("name=\"food\"").count(), 2);
}

#[test]
fn both_callbacks_hear_a_change_in_their_own_shape() {
    let live = Live::new(|| {
        let (list, text) = (state(Vec::<String>::new()), state(String::new()));
        div![multiselect!("Food", options: FOOD, value: ["Olives"], change: move |all: Vec<String>| list.set(all), onchange: move |e: Event| text.set(e.value)), p![format!("{}/{}", list.get().len(), text.get())]]
    });
    assert!(live.pick("Basil").contains("2/Olives,Basil"));
}

#[test]
fn backspace_marks_first_and_removes_second() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", value: ["Olives", "Basil"]));
    let marked = live.key("Backspace", "ot-ms-open");
    assert!(marked.contains("data-marked") && sent(&marked) == "Olives,Basil");
    assert_eq!(sent(&live.key("Backspace", "ot-ms-open")), "Olives");
}

#[test]
fn search_finds_typos_and_select_all_takes_only_what_was_found() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", find, all));
    assert_eq!(offered(&live.typed("tomatto")), ["Tomato"]);
    assert_eq!(offered(&live.typed("on")), ["Onion"]);
    assert_eq!(sent(&live.click("data-all")), "Onion");
    assert_eq!(sent(&live.click("data-all")), "");
}

#[test]
fn a_full_list_refuses_more_and_says_why() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", max: 2, value: ["Olives", "Basil"]));
    let page = live.pick("Onion");
    assert_eq!(sent(&page), "Olives,Basil");
    assert!(page.contains("at most") && page.contains("2 of 2"));
}

#[test]
fn a_fixed_choice_stays_and_an_off_one_cannot_be_picked() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", fixed: ["Cheese"], off: ["Onion"], off_why: ["Sold out"], clear, all));
    assert_eq!(sent(&live.pick("Onion")), "Cheese");
    assert_eq!(sent(&live.click("data-all")), "Cheese,Olives,Basil,Tomato");
    let cleared = live.click("aria-label=\"Clear all\"");
    assert!(sent(&cleared) == "Cheese" && cleared.contains("Sold out"));
}

#[test]
fn one_per_group_and_alone_push_the_others_out() {
    let live = Live::new(|| multiselect!("Plan", options: ["S", "M", "Red", "Blue"], groups: ["Size", "Size", "Color", "Color"], name: "plan", one_per_group));
    live.pick("S");
    live.pick("Red");
    assert_eq!(sent(&live.pick("M")), "Red,M");
    let live = Live::new(|| multiselect!("Diet", options: ["Nuts", "Milk", "None"], name: "diet", alone: ["None"], value: ["Nuts", "Milk"]));
    assert_eq!(sent(&live.pick("None")), "None");
    assert_eq!(sent(&live.pick("Milk")), "Milk");
}

#[test]
fn apply_waits_and_cancel_forgets() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", apply, open, value: ["Olives"]));
    let page = live.pick("Basil");
    assert!(sent(&page) == "Olives" && page.contains("1 change"));
    assert_eq!(sent(&live.click(">Apply<")), "Olives,Basil");
    live.pick("Onion");
    assert_eq!(sent(&live.click(">Cancel<")), "Olives,Basil");
    assert_eq!(sent(&live.click(">Apply<")), "Olives,Basil");
}

#[test]
fn undo_brings_back_what_was_cleared() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", undo, clear, value: ["Olives", "Basil"]));
    let page = live.click("aria-label=\"Clear all\"");
    assert!(sent(&page).is_empty() && page.contains("Removed 2 choices"));
    assert_eq!(sent(&live.click("Undo")), "Olives,Basil");
}

#[test]
fn a_new_label_is_made_once_and_an_invite_must_be_an_address() {
    let live = Live::new(|| multiselect!("Labels", options: ["bug"], name: "labels", make));
    live.typed("perf");
    assert_eq!(sent(&live.key("Enter", "ot-ms-input")), "perf");
    live.typed("bug");
    assert_eq!(sent(&live.key("Enter", "ot-ms-input")), "perf,bug");
    let live = Live::new(|| multiselect!("To", options: ["ada@x.com"], name: "to", invite, make));
    live.typed("bad@");
    assert_eq!(sent(&live.key("Enter", "ot-ms-input")), "");
    live.typed("eve@x.com");
    assert_eq!(sent(&live.key("Enter", "ot-ms-input")), "eve@x.com");
}

#[test]
fn a_pasted_list_picks_the_known_names() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", paste));
    let page = live.typed("cheese, Onion; pizza");
    let page = if sent(&page).is_empty() { live.key("Enter", "ot-ms-input") } else { page };
    assert!(sent(&page) == "Cheese,Onion" && page.contains("pizza"), "{}", sent(&page));
    assert_eq!(pieces(" a, b;c\nd ,, "), ["a", "b", "c", "d"]);
}

#[test]
fn amounts_repeat_the_value() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", amounts, open, max: 3, up_to: 2, value: ["Cheese"]));
    let more = "aria-label=\"One more Cheese\"";
    assert_eq!(sent(&live.click(more)), "Cheese,Cheese");
    assert_eq!(sent(&live.click(more)), "Cheese,Cheese");
}

#[test]
fn a_branch_picks_its_leaves_and_shows_the_half_state() {
    let live = Live::new(|| multiselect!("Where", options: ["Europe/France/Paris", "Europe/France/Lyon", "Asia/Japan"], name: "where", tree, open, unfolded));
    let page = live.pick("Europe/France/Paris");
    assert!(page.contains("data-on=\"mixed\"") && sent(&page) == "Europe/France/Paris");
    let half = page.matches("data-on=\"mixed\"").count();
    assert_eq!(half, 2);
}

#[test]
fn moving_changes_the_order_that_is_sent() {
    let live = Live::new(|| multiselect!("Food", options: FOOD, name: "food", ranked, value: ["Olives", "Basil", "Onion"]));
    let page = live.fire("keydown", "aria-label=\"Remove Basil\"", Event { key: "ArrowUp".into(), alt: true, ..Event::default() });
    assert_eq!(sent(&page), "Basil,Olives,Onion");
}

#[test]
fn failure_and_loading_take_the_place_of_the_rows() {
    let page = Live::new(|| multiselect!("Food", options: FOOD, find, failed: "No answer", retry: |_: String| ())).draw();
    assert!(offered(&page).is_empty() && page.contains("No answer") && page.contains("Try again"));
    let page = Live::new(|| multiselect!("Food", options: Vec::<String>::new(), find, loading, search: |_: String| ())).draw();
    assert!(page.contains("ot-ms-bone"));
}

#[test]
fn locked_fields_do_not_change() {
    for live in [Live::new(|| multiselect!("Food", options: FOOD, name: "food", value: ["Olives"], readonly, open)), Live::new(|| multiselect!("Food", options: FOOD, name: "food", value: ["Olives"], disabled, open))] {
        assert_eq!(sent(&live.pick("Basil")), "Olives");
    }
}

#[test]
fn every_kind_and_shape_follows_the_page_rules() {
    let views: [fn() -> Node; 14] = [
        || multiselect!("People", kind: "people", options: ["Ada L", "Alan T"], value: ["Ada L"], stack),
        || multiselect!("Labels", kind: "label", options: FOOD, value: FOOD, one_line),
        || multiselect!("Countries", kind: "country", value: ["IN"], summary),
        || multiselect!("Languages", kind: "language", value: ["en"], recent: ["fr"], starred: ["de"]),
        || multiselect!("Days", kind: "weekday", value: ["mon"]),
        || multiselect!("Rights", kind: "permission", groups: ["Files", "Users"], value: ["files:read"]),
        || multiselect!("Move", transfer, options: FOOD, value: ["Basil"], find, all),
        || multiselect!("Cards", open, list: "cards", options: FOOD, hints: FOOD, badges: ["New"], details: ["$1"]),
        || multiselect!("Tiles", open, list: "tiles", options: FOOD, icons: ["1", "2", "3", "4", "5"]),
        || multiselect!("Colors", open, list: "swatches", options: ["Red", "Blue"], dots: ["red", "#00f"]),
        || multiselect!("Sheet", sheet, options: FOOD, groups: ["A", "A", "B", "B", "B"], fold, all, find, action: "Manage", foot: "Help"),
        || multiselect!("Bar", bar, options: FOOD, presets: [("Green", "Olives, Basil")], count),
        || multiselect!("About", options: FOOD, about: FOOD, float, optional, counter, prefix: "with", suffix: "please"),
        || multiselect!("Skins", options: FOOD, glow, beam, mark: "switch", only, below, sortable, value: ["Basil"], error: "Pick two"),
    ];
    for view in views {
        assert!(Live::new(view).draw().contains("ot-ms"));
    }
}

#[test]
fn every_drawing_of_its_own_can_be_drawn() {
    let views: [fn() -> Node; 6] = [
        || multiselect!("Box", open, all, options: FOOD, groups: ["A", "A", "B", "B", "B"], value: ["Olives"], min: 1, max: 4),
        || multiselect!("Tick", open, mark: "tick", options: FOOD, value: ["Olives"], fixed: ["Basil"]),
        || multiselect!("Switch", open, mark: "switch", tree, options: ["A/B", "A/C"], value: ["A/B"]),
        || multiselect!("None", open, mark: "none", amounts, options: FOOD, value: ["Olives", "Olives"], max: 9),
        || multiselect!("Order", ranked, clear, undo, make, invite, paste, options: FOOD, value: FOOD),
        || multiselect!("Failed", open, transfer, options: FOOD, failed: "No answer"),
    ];
    for view in views {
        assert!(Live::new(view).draw().contains("<svg"));
    }
}

#[test]
fn odd_colors_and_words_never_stop_the_page() {
    let live = Live::new(|| {
        multiselect!("Odd", open, find, value: ["\"><b>", "", "🙂"], options: ["\"><b>", "", "🙂", "<svg pathLength>", "a,b", "////"], tones: ["nope", "", "\"red"], images: ["\"x"],
            dots: ["\"/><script>", "url(#x)", "rgb(1,2,3)", "rgb(\"/><a>)", "#12", "blue"], kind: "unknown", list: "unknown", mark: "unknown", place: "unknown", animate: "unknown")
    });
    let page = live.typed("🙂 \u{301}ß\\");
    assert!(Page::parse(&page).all().all(|(_, element)| element.tag != "script" && element.tag != "a"));
    let tree = Live::new(|| multiselect!("Tree", tree, open, options: ["", "/", "a//b", "a", "a/b/c/d/e/f/g/h/i"], value: ["a"]));
    assert!(tree.draw().contains("treeitem"));
    let none = Live::new(|| multiselect!("None", kind: "permission", max: 0, min: 9, columns: 0, shown: 0, up_to: 0, list: "grid", amounts));
    assert!(none.draw().contains("ot-ms"));
}

#[test]
fn a_huge_list_draws_on_a_small_stack() {
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(|| {
        otttter_reactivity::Scope::new().render(|| multiselect!("City", options: (0..5_000).map(|at| format!("City {at}")).collect::<Vec<String>>(), value: (0..600).map(|at| format!("City {at}")).collect::<Vec<String>>(), all)).to_string()
    }).unwrap().join().unwrap();
    assert_eq!((offered(&page).len(), page.matches("aria-label=\"Remove City").count()), (400, 200));
    assert!(page.contains("aria-setsize=\"5000\"") && page.contains("and 400 more"));
}

#[test]
fn every_callback_is_told() {
    let live = Live::new(|| {
        let log = state(Vec::<String>::new());
        let note = move |name: &'static str| move |text: String| log.update(|all| all.push(format!("{name}[{text}]")));
        div![
            multiselect!("Food", options: FOOD, make, made: note("made"), opened: note("opened"), closed: note("closed"), more: note("more"), action: "Manage", act: note("act")),
            p![log.get().join(" ")],
        ]
    });
    live.fire("toggle", "popover=\"auto\"", Event::default());
    live.click("Load more");
    live.typed("Corn");
    live.key("Enter", "ot-ms-input");
    live.click(">Manage<");
    let page = live.fire("toggle", "popover=\"manual\"", Event::default());
    let log = page.rsplit("<p>").next().unwrap_or_default().split("</p>").next().unwrap_or_default().to_string();
    assert_eq!(log.split('[').map(|part| part.rsplit(' ').next().unwrap_or_default()).take(5).collect::<Vec<_>>(), ["opened", "more", "made", "act", "closed"], "{log}");
    assert_eq!(log.matches('[').count(), 5, "{log}");
}

#[test]
fn sizes_are_pixels_and_motions_end() {
    let page = Live::new(|| multiselect!("Food", options: FOOD, width: 200, tall: 120, animate: "blur")).draw();
    assert!(page.contains("--ms-w:200px;") && page.contains("--ms-tall:120px;"));
    for motion in ["slide", "fade", "blur"] {
        let rule = format!(".ot-ms-panel[data-animate={motion}]");
        assert!(page.contains(&rule));
        assert!(page.match_indices(&rule).all(|(at, _)| {
            let rest = &page[at + rule.len()..];
            rest.starts_with(":not(:popover-open,[data-raised])") || rest.starts_with(":popover-open")
        }), "{motion}");
    }
}

#[test]
fn toggling_respects_the_limit() {
    let mut list = vec![String::from("a")];
    toggle_value(&mut list, "b", Some(1));
    assert_eq!(list, ["a"]);
    toggle_value(&mut list, "a", Some(1));
    assert!(list.is_empty());
}
