#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::copy::mask;
use otttter_components::kit::toggle::{kept, short, Rule};
use otttter_components::*;

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn draw(&self) -> String {
        self.scope.render(self.view).to_string()
    }

    fn click(&self, wanted: &str) -> String {
        let node = self.scope.render(self.view);
        handler(&node, wanted).expect("a click handler").call(Event::default());
        self.draw()
    }
}

fn handler(node: &Node, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == "click" && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, wanted)),
        _ => None,
    }
}

fn html(view: fn() -> Node) -> String {
    Live::new(view).draw()
}

fn picked(page: &str) -> usize {
    page.matches("aria-pressed=\"true\"").count()
}

fn all(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_plain_toggle_stays_light() {
    let page = html(|| toggle!("Bold", primary));
    for extra in ["<style", "data-toggle", "data-fx", "ot-"] {
        assert!(!page.contains(extra), "{extra} in {page}");
    }
}

#[test]
fn every_way_of_drawing_a_toggle_flips_it() {
    let views: [fn() -> Node; 4] = [
        || toggle!("Save"),
        || toggle!("Save", tick, sweep, primary),
        || toggle!("Save", hotkey: "s", halo),
        || toggle!("Save", online, look: "gradient"),
    ];
    for view in views {
        let live = Live::new(view);
        assert!(live.draw().contains("data-on=\"false\""));
        let on = live.click("Save");
        assert!(on.contains("data-on=\"true\"") && picked(&on) == 1, "{on}");
        assert_eq!(picked(&live.click("Save")), 0);
    }
}

#[test]
fn your_click_runs_after_the_flip() {
    let views: [fn() -> Node; 3] = [
        || { let (on, seen) = (state(false), state(false)); div![data-seen: seen.get().to_string(), toggle!("Go", bind: on, onclick: move || seen.set(on.get()))] },
        || { let (on, seen) = (state(false), state(false)); div![data-seen: seen.get().to_string(), toggle!("Go", party, bind: on, onclick: move || seen.set(on.get()))] },
        || { let (on, seen) = (state(false), state(false)); div![data-seen: seen.get().to_string(), toggle!("Go", haptic, bind: on, onclick: move || seen.set(on.get()))] },
    ];
    for view in views {
        assert!(Live::new(view).click("Go").contains("data-seen=\"true\""));
    }
}

#[test]
fn a_question_comes_before_the_flip() {
    let live = Live::new(|| toggle!("Delete mode", confirm: "Sure?", danger));
    let asked = live.click("Delete mode");
    assert!(asked.contains("Sure?") && asked.contains("data-on=\"false\""), "{asked}");
    assert!(live.click("Sure?").contains("data-on=\"true\""));
}

#[test]
fn words_and_counts_change_with_the_state() {
    let live = Live::new(|| toggle!("Follow", on_text: "Following", count: 1_200));
    let page = live.draw();
    assert!(page.contains("ot-duo") && page.contains("Following") && page.contains("1.2K"), "{page}");
    assert_eq!([short(7.0), short(999.0), short(1_000.0), short(12_340.0), short(999_999.0), short(2_500_000.0)], ["7", "999", "1K", "12.3K", "1M", "2.5M"]);
    assert!(Live::new(|| toggle!("Like", count: 128)).click("Like").contains("<span class=\"sr-only\">129</span>"));
}

#[test]
fn a_toggle_goes_with_the_form_only_while_on() {
    let live = Live::new(|| toggle!("Wifi", switch, name: "wifi", value: "yes"));
    assert!(!live.draw().contains("type=\"hidden\""));
    let on = live.click("Wifi");
    assert!(on.contains("name=\"wifi\"") && on.contains("value=\"yes\""), "{on}");
}

#[test]
fn a_group_keeps_its_limits() {
    let options = Strs::from(["a", "b", "c"]);
    let rule = Rule { one: false, min: 1, max: 2 };
    assert_eq!(rule.press(&options, &all(&["b"]), "a"), Ok(all(&["a", "b"])));
    assert!(rule.press(&options, &all(&["b"]), "b").is_err());
    assert!(rule.press(&options, &all(&["a", "b"]), "c").is_err());
    assert_eq!(rule.paint(&options, &all(&["a"]), "a", true), Ok(all(&["a"])));
    assert_eq!(rule.every(&options, &[true, true, true], &all(&["c"])), all(&["a", "b"]));
    assert_eq!(rule.none(&options, &[true, true, true], &all(&["a", "b"])), all(&["a"]));
    let one = Rule { one: true, min: 1, max: usize::MAX };
    assert_eq!(one.press(&options, &all(&["a"]), "c"), Ok(all(&["c"])));
    assert_eq!(one.press(&options, &all(&["a"]), "a"), Ok(all(&["a"])));
    let free = Rule { one: false, min: 0, max: usize::MAX };
    assert_eq!(free.every(&options, &[true, false, true], &all(&["b"])), all(&["a", "b", "c"]));
    assert_eq!(free.none(&options, &[true, false, true], &all(&["a", "b", "c"])), all(&["b"]));
    assert_eq!(kept(&options, "c\nx\na"), all(&["a", "c"]));
}

#[test]
fn a_group_says_why_it_refuses() {
    let live = Live::new(|| toggles!(label: "Days", options: ["Mon", "Tue", "Wed"], value: ["Mon"], max: 2, min: 1));
    assert_eq!(picked(&live.click(">Tue<")), 2);
    let full = live.click(">Wed<");
    assert!(full.contains("You can pick up to 2") && full.contains("data-no=\"odd\"") && picked(&full) == 2, "{full}");
    let fine = live.click(">Tue<");
    assert!(!fine.contains("You can pick up to 2") && picked(&fine) == 1);
    assert!(live.click(">Mon<").contains("Keep at least 1"));
}

#[test]
fn a_gliding_group_holds_one_and_the_extras_work() {
    let live = Live::new(|| toggles!(label: "Plan", options: ["Day", "Week"], value: ["Day"], glide, primary, solid));
    let page = live.draw();
    assert!(page.contains("ot-slide") && page.contains("data-bar=\"glide\""), "{page}");
    assert_eq!(picked(&live.click(">Week<")), 1);
    let many = Live::new(|| toggles!(label: "Days", options: ["Mon", "Tue"], all: "All", clear, counter));
    assert!(many.draw().contains(">0/2<"));
    assert_eq!(picked(&many.click(">All<")), 3);
    assert_eq!(picked(&many.click("aria-label=\"Clear\"")), 0);
}

#[test]
fn copy_boxes_hide_secrets_and_switch_texts() {
    assert_eq!(mask("key_demo_123456", 4), "•••••••••••3456");
    assert_eq!(mask("abc", 4), "•••");
    let live = Live::new(|| copybtn!("key_demo_123456", secret, tail: 4));
    assert!(!live.draw().contains("key_demo"));
    assert!(live.click("Show the text").contains("key_demo_123456"));
    let tabs = Live::new(|| copybtn!(names: ["npm", "cargo"], texts: ["npm i x", "cargo add x"], prompt: "$"));
    assert!(tabs.draw().contains("npm i x") && !tabs.draw().contains("cargo add x"));
    assert!(tabs.click(">cargo<").contains("cargo add x"));
    let file = html(|| copybtn!("a b\nc", block, numbers, download: "a.txt"));
    assert!(file.contains("aria-label=\"Download a.txt\"") && file.contains(">2</span>"), "{file}");
}

#[test]
fn copy_buttons_take_every_button_effect() {
    let page = html(|| copybtn!("hello", party, ripple, tip: "Copy it", hotkey: "mod+k"));
    for part in ["data-toggle=\"party\"", "data-fx=\"ripple\"", "Copy it", "aria-keyshortcuts"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    let plain = html(|| copybtn!("hello"));
    assert!(!plain.contains("<style") && plain.contains("data-copied=\"false\""), "{plain}");
    assert!(html(|| copybtn!(link: "")).contains("Copy link"));
}

#[test]
fn back_to_top_is_a_link_without_state() {
    let page = html(|| backtop!());
    for part in ["<a ", "href=\"#top\"", "aria-label=\"Back to top\"", "[animation-range:200px_400px]", "fixed"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    let rich = html(|| backtop!(ring, percent, level, hide_end, after: 500, raise: 60));
    for part in ["ot-top-ring", "ot-top-pc", "ot-top-level", "500px_700px,calc(100%", "bottom-[calc(84px"] {
        assert!(rich.contains(part), "{part} in {rich}");
    }
    let pair = html(|| backtop!(down: "#end", smooth));
    assert!(pair.starts_with("<div") && pair.contains("href=\"#end\"") && pair.contains("aria-label=\"Go to the end\"") && pair.contains("scroll-behavior:smooth"), "{pair}");
    assert!(html(|| backtop!(always, wide, label: "Top")).contains(">Top<"));
}
