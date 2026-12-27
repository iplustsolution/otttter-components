#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::chip::{flagged, set, teller, Deed, Kit};
use otttter_components::kit::many::lister;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Chip, Chips};
use otttter_components::{chip, chipitem, chips, clause, filterby, icons, Num};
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

struct Hand<K> {
    kit: K,
    mind: Mind,
    now: Vec<String>,
}

fn one(words: &[&'static str], fill: impl FnOnce(&mut Chip<()>)) -> Hand<Kit> {
    let mut p = Chip::<()>::default();
    words.iter().for_each(|word| p.look.set_in(word, Chip::<()>::WORDS));
    p.said = Some("Rust".into());
    fill(&mut p);
    let now = p.start();
    Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
}

fn many(words: &[&'static str], fill: impl FnOnce(&mut Chips<()>)) -> Hand<set::Kit> {
    let mut p = Chips::<()>::default();
    words.iter().for_each(|word| p.look.set_in(word, Chips::<()>::WORDS));
    fill(&mut p);
    let now = p.start();
    Hand { kit: set::Kit::new(p, "o1").0, mind: Mind::default(), now }
}

impl<K: Engine<Value = Vec<String>>> Hand<K> {
    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Vec<String>> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Chip(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Vec<String>> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<Vec<String>> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn typed(&mut self, deed: Deed, text: &str) {
        self.with(deed, Press { value: text.into(), ..Press::default() });
    }

    fn wait(&mut self, deeds: &Deeds<Vec<String>>) {
        for (_, act) in &deeds.later {
            if let Act::Chip(deed) = act {
                let next = self.act(deed.clone());
                self.wait(&next);
            }
        }
    }

    fn html(&self) -> String {
        format!("{:?}", self.now)
    }
}

#[test]
fn a_plain_chip_stays_light() {
    let plain = page(|| div![(0..3).map(|at| chip!(format!("{at} days"))).collect::<Vec<_>>()]);
    assert!(!plain.contains("<style") && !plain.contains(" id=") && !plain.contains("ot-cp"), "{plain}");
    assert!(plain.contains("2 days"));
    let trick = page(|| div![chip!("Rust", close, label: "Take out")]);
    assert!(trick.contains("data-dismiss=\"true\"") && trick.contains("aria-label=\"Take out\"") && trick.contains("has-[[data-dismiss]:checked]:hidden"), "{trick}");
    let link = page(|| div![chip!("Docs", href: "https://a.b", target: "_blank", count: 1200, max: 999)]);
    assert!(link.contains("<a ") && link.contains("noopener") && link.contains("999+") && !link.contains("<style"), "{link}");
    let rich = page(|| div![chip!("Save", onclick: move || {}, disabled), chip!("Go", onclick: move || {}, onclose: move || {})]);
    assert_eq!(rich.matches("<button").count(), 3, "{rich}");
    assert!(rich.contains(" disabled"));
    let skin = page(|| div![chip!("Neon", neon, violet)]);
    assert_eq!(skin.matches("<style>").count(), 1);
    assert!(skin.contains("data-skin=\"neon\"") && skin.contains("data-hue=\"violet\""), "{skin}");
}

#[test]
fn every_part_has_a_place() {
    let html = page(|| {
        div![
            chip!("Ada", key: "Owner", split, avatar: "Ada Byron", tip: "Joined in May"),
            chip!("Live", status: "online", badge: "New", shortcut: "L", end: icons::arrow_right()),
            chip!("Cup", image: "/cup.jpg", progress: 0.4, wrap), chip!("Accent", swatch: "#7c3aed", slide), chip!("Wait", loading, icon: icons::check())
        ]
    });
    for part in ["Owner", ">AB<", "Joined in May", "Online", "New", "<kbd", "/cup.jpg", "aria-valuenow=\"40\"", "aria-busy=\"true\"", "#7c3aed"] {
        assert!(html.contains(part), "{part}: {html}");
    }
}

#[test]
fn a_toggle_turns_and_tells() {
    let mut chip = one(&["toggle"], |p| p.change = Some(flagged(hear)));
    chip.act(Deed::Press(0));
    assert_eq!(chip.now, ["on"]);
    chip.act(Deed::Press(0));
    assert!(chip.now.is_empty());
    assert_eq!(heard(), ["true", "false"]);
    let html = page(|| {
        let on = state(true);
        div![chip!("Remote", toggle, bind: on, on_text: "Remote on"), chip!("Four stars", filter, change: move |_: bool| {})]
    });
    assert!(html.contains("aria-pressed=\"true\"") && html.contains("aria-pressed=\"false\""));
}

#[test]
fn picks_share_one_state() {
    let mut chip = one(&[], |p| p.pick = Some("b".into()));
    chip.now = vec!["a".into()];
    chip.act(Deed::Press(0));
    assert_eq!(chip.now, ["b"]);
    let mut chip = one(&["required"], |p| p.pick = Some("b".into()));
    chip.now = vec!["b".into()];
    chip.act(Deed::Press(0));
    assert_eq!(chip.now, ["b"]);
    let mut chip = one(&[], |p| (p.pick, p.many) = (Some("b".into()), Some(true)));
    chip.now = vec!["a".into()];
    chip.act(Deed::Press(0));
    assert_eq!(chip.now, ["a", "b"]);
}

#[test]
fn text_can_be_edited_and_put_back() {
    let mut chip = one(&["edit"], |p| p.change = Some(teller(hear)));
    let deeds = chip.key(Deed::Key(0), "Enter");
    assert_eq!(deeds.ask, Some(Ask::Select("chip-o1-edit".into())));
    chip.typed(Deed::EditType, " Go ");
    chip.key(Deed::EditKey, "Enter");
    assert_eq!(chip.now, ["Go"]);
    chip.act(Deed::Edit);
    chip.typed(Deed::EditType, "Zig");
    chip.key(Deed::EditKey, "Escape");
    chip.act(Deed::EditDone);
    assert_eq!(chip.now, ["Go"]);
    chip.act(Deed::Edit);
    chip.typed(Deed::EditType, "Zig");
    chip.act(Deed::EditDone);
    assert_eq!(heard(), ["Go", "Zig"]);
}

#[test]
fn removing_can_wait_ask_or_be_undone() {
    let gone = || Some(std::rc::Rc::new(|| hear("gone")) as std::rc::Rc<dyn Fn()>);
    let mut chip = one(&["undo"], |p| p.gone = gone());
    let deeds = chip.act(Deed::Close(0));
    chip.act(Deed::Undo);
    chip.wait(&deeds);
    assert!(heard().is_empty() && !chip.mind.chip.gone);
    let deeds = chip.act(Deed::Close(0));
    chip.wait(&deeds);
    assert_eq!(heard(), ["gone"]);
    let mut chip = one(&[], |p| (p.gone, p.confirm) = (gone(), Some("Sure?".into())));
    chip.act(Deed::Close(0));
    assert!(chip.mind.chip.ask && heard().is_empty());
    chip.act(Deed::No);
    chip.key(Deed::Key(0), "Delete");
    chip.act(Deed::Yes);
    assert_eq!(heard(), ["gone"]);
    let mut chip = one(&[], |p| (p.gone, p.hold) = (gone(), Some(Num(600.0))));
    let deeds = chip.act(Deed::Hold);
    chip.act(Deed::Loose);
    chip.wait(&deeds);
    chip.act(Deed::Close(0));
    assert!(heard().is_empty());
    let deeds = chip.act(Deed::Hold);
    assert_eq!(deeds.later[0].0, 600);
    chip.wait(&deeds);
    assert_eq!(heard(), ["gone"]);
    let mut chip = one(&["close"], |_| ());
    let deeds = chip.act(Deed::Close(0));
    chip.wait(&deeds);
    assert!(chip.mind.chip.buried);
}

#[test]
fn copy_says_so_for_a_moment() {
    let mut chip = one(&[], |p| p.copy = Some("sk-42".into()));
    let deeds = chip.act(Deed::Press(0));
    assert_eq!(deeds.ask, Some(Ask::Copy("sk-42".into())));
    let again = chip.act(Deed::Press(0));
    chip.wait(&deeds);
    assert!(chip.mind.chip.copied);
    chip.wait(&again);
    assert!(!chip.mind.chip.copied);
}

#[test]
fn clauses_read_write_and_match() {
    let hard = clause("Name:has:50%25%2C a%3Ab,plain");
    assert_eq!((hard.field.as_str(), hard.op.as_str(), &hard.values), ("Name", "has", &vec!["50%, a:b".to_string(), "plain".to_string()]));
    assert_eq!(clause(&hard.to_string()), hard);
    let fits = [("S:is:Open", "open"), ("S:is:Open,Done", "Done"), ("S:not:Open", "Done"), ("S:has:at", "Data"), ("S:lacks:x", "Data"), ("S:starts:da", "Data"), ("S:over:9", "10"), ("S:least:10", "10"), ("S:under:10", "9.5"), ("S:most:9", "9"), ("S:after:2026-01-31", "2026-02-01"), ("S:yes:", "true"), ("S:no:", "false"), ("S:is:", "anything")];
    for (text, have) in fits {
        assert!(clause(text).fits(have), "{text} {have}");
    }
    let misses = [("S:is:Open", "Done"), ("S:not:Open,Done", "Done"), ("S:lacks:at", "Data"), ("S:over:9", "9"), ("S:before:2026-01-31", "2026-02-01"), ("S:yes:", "no")];
    for (text, have) in misses {
        assert!(!clause(text).fits(have), "{text} {have}");
    }
    assert!(clause("T:is:rust").fits_any(&["go", "rust"]) && !clause("T:not:rust").fits_any(&["go", "rust"]));
}

fn bar() -> Hand<set::Kit> {
    many(&["undo"], |p| {
        p.filters = Some([filterby("Status").options(["Open", "Doing", "Done"]).many("states"), filterby("Price").number(), filterby("Paid").flag()].into());
        p.change = Some(lister(|all: Vec<String>| hear(all.join(" | "))));
    })
}

#[test]
fn a_filter_is_built_step_by_step() {
    let mut set = bar();
    let deeds = set.act(Deed::Open("add".into()));
    assert_eq!(deeds.focus.as_deref(), Some("chips-o1-find-add"));
    set.key(Deed::Seek, "Enter");
    set.act(Deed::Choose(0));
    set.act(Deed::Choose(1));
    assert_eq!(set.now, ["Status:is:Open,Doing"]);
    set.act(Deed::Choose(0));
    assert_eq!(set.now, ["Status:is:Doing"]);
    set.act(Deed::Open("o0".into()));
    let deeds = set.act(Deed::Choose(1));
    assert_eq!(set.now, ["Status:not:Doing"]);
    assert!(!set.mind.chip.shut && deeds.later.len() == 1);
    let left = set.act(Deed::Leave);
    assert!(set.mind.chip.shut && left.focus.as_deref() == Some("chips-o1-o0"));
    set.wait(&deeds);
    assert!(!set.mind.chip.shut);
    set.act(Deed::Open("add".into()));
    set.typed(Deed::Find, "price");
    set.key(Deed::Seek, "Enter");
    set.typed(Deed::Find, "25");
    set.key(Deed::Seek, "Enter");
    set.act(Deed::Open("add".into()));
    set.typed(Deed::Find, "paid");
    set.key(Deed::Seek, "Enter");
    assert_eq!(set.now, ["Status:not:Doing", "Price:is:25", "Paid:yes:"]);
    set.act(Deed::Open("f1".into()));
    set.act(Deed::Choose(0));
    assert_eq!(set.now[1], "Status:is:");
    set.act(Deed::Open("add".into()));
    set.typed(Deed::Find, "done");
    set.key(Deed::Seek, "Enter");
    assert_eq!(set.now.len(), 4);
    set.key(Deed::Step("add".into()), "Backspace");
    assert_eq!(set.now.len(), 3);
    set.act(Deed::Undo);
    assert_eq!(set.now.len(), 4);
    assert_eq!(set.key(Deed::Step("v0".into()), "ArrowRight").focus.as_deref(), Some("chips-o1-f1"));
    assert!(!heard().is_empty());
}

#[test]
fn one_chip_can_hold_a_whole_rule() {
    let mut chip = one(&["multiple"], |p| {
        (p.field, p.op) = (Some("Status".into()), Some("is".into()));
        p.value = Some(["Open"].into());
        p.menu = Some(["Open", "Done"].into());
    });
    assert_eq!(chip.now, ["Status:is:Open"]);
    chip.act(Deed::Open("v0".into()));
    chip.act(Deed::Choose(1));
    assert_eq!(chip.now, ["Status:is:Open,Done"]);
    let mut chip = one(&[], |p| p.menu = Some(["Newest", "Price"].into()));
    chip.act(Deed::Open("v0".into()));
    chip.key(Deed::Seek, "ArrowDown");
    chip.key(Deed::Seek, "Enter");
    assert_eq!(chip.now, ["Price"]);
}

#[test]
fn a_set_picks_within_its_limits() {
    let names = || Some(["a", "b", "c"].into());
    let mut set = many(&["multiple"], |p| (p.options, p.max, p.min) = (names(), Some(Num(2.0)), Some(Num(1.0))));
    set.act(Deed::Press(0));
    set.act(Deed::Press(2));
    set.act(Deed::Press(1));
    assert_eq!(set.now, ["a", "c"]);
    assert_eq!(set.mind.chip.note.as_deref(), Some("You can pick up to 2"));
    set.act(Deed::Press(0));
    set.act(Deed::Press(2));
    assert_eq!(set.now, ["c"], "{}", set.html());
    let mut set = many(&[], |p| p.options = names());
    set.act(Deed::Press(0));
    set.act(Deed::Press(1));
    assert_eq!(set.now, ["b"]);
    set.act(Deed::Press(1));
    assert!(set.now.is_empty());
    let mut set = many(&[], |p| p.options = Some([chipitem("a").off(), chipitem("b")].into()));
    set.act(Deed::Press(0));
    assert!(set.now.is_empty());
    assert_eq!(set.key(Deed::Key(1), "Home").focus.as_deref(), Some("chips-o1-c1"));
}

#[test]
fn chips_move_by_drag_and_by_keys() {
    let mut set = many(&["sortable", "multiple"], |p| {
        p.options = Some(["a", "b", "c"].into());
        p.moved = Some(lister(|all: Vec<String>| hear(all.concat())));
    });
    let held = || Press { buttons: 1, ..Press::default() };
    set.with(Deed::Grab(0), held());
    set.with(Deed::Over(1), held());
    set.with(Deed::Over(0), held());
    assert_eq!(heard(), ["bac"]);
    set.with(Deed::Over(1), held());
    set.with(Deed::Over(2), held());
    set.act(Deed::Release);
    set.act(Deed::Press(2));
    assert!(set.now.is_empty());
    assert_eq!(heard(), ["bca"]);
    set.with(Deed::Grab(0), held());
    set.act(Deed::Over(0));
    set.act(Deed::Over(1));
    assert_eq!(set.mind.chip.drag, Some(0));
    set.act(Deed::Over(2));
    assert_eq!(set.mind.chip.drag, None);
    let deeds = set.with(Deed::Key(2), Press { key: "ArrowLeft".into(), alt: true, ..Press::default() });
    assert_eq!((heard().concat().as_str(), deeds.focus.as_deref()), ("bac", Some("chips-o1-c1")));
    let kept = set.kit.save(&set.mind, &set.now);
    let mut mind = Mind::default();
    set.kit.load(&mut mind, &kept);
    assert_eq!(mind.chip.order, ["b", "a", "c"]);
}

#[test]
fn chips_are_added_removed_and_put_back() {
    let mut set = many(&["close", "undo"], |p| {
        p.add = Some("New".into());
        p.added = Some(teller(hear));
        p.removed = Some(teller(hear));
    });
    set.act(Deed::Write);
    for word in ["one", "two", "One"] {
        set.typed(Deed::Type, word);
        set.key(Deed::TypeKey, "Enter");
    }
    assert_eq!(set.now, ["one", "two"]);
    assert_eq!(set.mind.chip.note.as_deref(), Some("One is already there"));
    set.key(Deed::TypeKey, "Escape");
    set.key(Deed::Key(0), "Delete");
    assert_eq!(set.now, ["two"]);
    set.act(Deed::Undo);
    assert_eq!(set.now, ["one", "two"]);
    assert_eq!(heard(), ["one", "two", "one"]);
}

#[test]
fn lines_count_what_does_not_fit() {
    let widths = [100.0, 100.0, 100.0];
    assert_eq!(set::need(&widths, 0.0, 1), 316.0);
    assert_eq!(set::need(&widths, 0.0, 2), 208.0);
    let html = page(|| div![chips!(["Rust", "Design", "Music", "Travel"], lines: 1)]);
    assert!(html.contains("@container ot-cp") && html.contains("+3 more") && html.contains("+1 more"));
}

#[test]
fn sets_follow_the_rules() {
    let html = page(|| {
        let picks = state(vec!["Rust".to_string()]);
        let day = state("Day".to_string());
        let rules = state(vec!["Status:is:Open".to_string(), "Price:over:25".into()]);
        div![
            chips!("Topics", ["Rust", "Go"], bind: picks, all: "All", clear, counter, required, name: "topic", close, sortable, undo),
            chips!(["Day", "Week"], bind: day, glide, scroll, bar),
            chips!([chipitem("Write").hint("A draft").icon(icons::pencil())], cards, act: move |_| {}),
            chips!("Filters", bind: rules, filters: [filterby("Status").options(["Open"]).tones(["Open:emerald"]), filterby("Price").number()], clear),
            chips!(["Plan a trip"], suggest, holo, act: move |_| {}), chips!("Tags", bind: picks, close, add: "New tag", error: "Pick one")
        ]
    });
    for part in ["name=\"topic\"", "aria-pressed=\"true\"", "role=\"alert\"", "popovertarget=\"", "data-hue=\"emerald\"", "New tag"] {
        assert!(html.contains(part), "{part}");
    }
}
