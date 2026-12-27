#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::facts::tells;
use otttter_components::kit::many::lister;
use otttter_components::kit::table::worked;
use otttter_components::kit::tree::live::Job;
use otttter_components::kit::tree::moves::Sorting;
use otttter_components::kit::tree::plan::{aim, dawn, plan, tick, ticks, Sieve};
use otttter_components::kit::tree::{changer, judge, mover, Asks, Cache, Deed, Done, Kit, Mood, Poke};
use otttter_components::kit::Tree;
use otttter_components::{btn, icons, tree, treedata, twig, TreeData, Twig};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

const SITE: &str = "src/\n  main.rs\n  kit/\n    button.rs\n    card.rs\n  lib.rs\nCargo.toml\nREADME.md";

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

fn ids(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| one.to_string()).collect()
}

fn moved(data: &TreeData, what: &[&str], into: Option<&str>, at: usize) -> TreeData {
    data.moved(&ids(what), into, at).unwrap().unwrap()
}

struct Hand {
    kit: Kit,
    mood: Mood,
}

impl Hand {
    fn new(data: impl Into<TreeData>, words: &[&'static str], change: impl FnOnce(&mut Tree<()>)) -> Hand {
        let mut p: Tree<()> = Tree { items: Some(data.into()), ..Tree::default() };
        for word in words {
            p.look.set_in(word, Tree::<()>::WORDS);
        }
        change(&mut p);
        Hand { kit: Kit::new(p, "one", Cache::default()).0, mood: Mood::default() }
    }

    fn act(&mut self, deed: Deed, poke: Poke) -> Done {
        let mut done = self.kit.act(&mut self.mood, &deed, &poke);
        for call in std::mem::take(&mut done.calls) {
            call();
        }
        done
    }

    fn key(&mut self, key: &str) -> Done {
        self.act(Deed::Key, Poke { key: key.into(), ..Poke::default() })
    }

    fn with(&mut self, key: &str, command: bool, shift: bool, alt: bool) -> Done {
        self.act(Deed::Key, Poke { key: key.into(), command, shift, alt, ..Poke::default() })
    }

    fn click(&mut self, id: &str, command: bool, shift: bool) -> Done {
        self.act(Deed::Row(id.into()), Poke { command, shift, ..Poke::default() })
    }

    fn write(&mut self, text: &str) -> Done {
        self.act(Deed::Draft, Poke { value: text.into(), ..Poke::default() });
        self.act(Deed::DraftKey, Poke { key: "Enter".into(), ..Poke::default() })
    }

    fn list(&self) -> Vec<String> {
        self.kit.raw(&self.mood).list()
    }

    fn seen(&self) -> Vec<String> {
        let data = self.kit.data(&self.mood);
        self.kit.plan(&self.mood, &data).lines.iter().map(|line| data.leaves()[line.at].id.to_string()).collect()
    }

    fn chosen(&self) -> Vec<String> {
        self.kit.chosen(&self.mood)
    }

    fn at(&self, y: f64, x: f64) -> Poke {
        Poke { page: (100.0 + x, 200.0 + y), at: (100.0 + x, 200.0 + y), buttons: 1, view: 900.0, ..Poke::default() }
    }

    fn grab(&mut self, id: &str) {
        let spot = self.seen().iter().position(|one| one == id).unwrap();
        let mut poke = self.at(spot as f64 * 30.0 + 15.0, 0.0);
        poke.inner = 15.0;
        self.act(Deed::Press(id.into(), false), poke);
    }

    fn drag(&mut self, y: f64, x: f64) -> Done {
        let poke = self.at(y, x);
        self.act(Deed::Move, poke)
    }

    fn drop(&mut self) -> Done {
        self.act(Deed::Drop, Poke::default())
    }
}

fn edit(data: impl Into<TreeData>) -> Hand {
    Hand::new(data, &["edit"], |p| {
        p.onmove = Some(mover(|ids, into, at| hear(format!("move {} > {into} {at}", ids.join(",")))));
        p.onrename = Some(tells(|id, name| hear(format!("rename {id} {name}"))));
        p.onadd = Some(tells(|id, path| hear(format!("add {id} {path}"))));
        p.ondelete = Some(lister(|ids| hear(format!("delete {}", ids.join(",")))));
        p.onselect = Some(lister(|ids| hear(format!("select {}", ids.join(",")))));
    })
}

fn large(folders: usize, files: usize) -> TreeData {
    treedata((0..folders).map(|at| twig(format!("folder-{at}")).kids((0..files).map(|file| twig(format!("file-{file}.rs"))))).collect::<Vec<Twig>>())
}

#[test]
fn text_paths_and_builders_make_the_same_tree() {
    let text = treedata(SITE);
    assert_eq!(text.list(), ["src/", "src/main.rs", "src/kit/", "src/kit/button.rs", "src/kit/card.rs", "src/lib.rs", "Cargo.toml", "README.md"]);
    let paths = TreeData::paths(["src/main.rs", "src/kit/button.rs", "src/kit/card.rs", "src/lib.rs", "Cargo.toml", "README.md"]);
    assert_eq!(paths, text);
    let made = treedata(vec![twig("src").kids([twig("main.rs"), twig("kit").kids(["button.rs", "card.rs"]), twig("lib.rs")]), twig("Cargo.toml"), twig("README.md")]);
    assert_eq!(made, text);
    assert_eq!(treedata(text.text().as_str()), text);
    let twins = treedata("a\n  x\na\n  x");
    let all: std::collections::HashSet<_> = twins.leaves().iter().map(|leaf| leaf.id.clone()).collect();
    assert_eq!(all.len(), 4);
    assert!(TreeData::paths(["empty/"]).leaves()[0].folder);
    assert!(treedata("").is_empty());
}

#[test]
fn json_is_read_and_faults_are_told_with_their_place() {
    let data = TreeData::json("{\"name\": \"otttter\", \"tags\": [1, true, null], \"deep\": {\"a\\u0041\": \"\\n\"}}").unwrap();
    assert_eq!(data.len(), 7);
    assert!(data.find("deep/aA").is_some());
    let why = TreeData::json("{\"a\": 1,\n \"b\": }").unwrap_err();
    assert!(why.contains("line 2"), "{why}");
    assert!(TreeData::json("[1, 2").is_err());
    assert!(TreeData::json("{} x").is_err());
    assert!(TreeData::json(&"[".repeat(100_000)).is_err());
    assert_eq!(TreeData::json("[]").unwrap().len(), 1);
}

#[test]
fn moves_keep_order_ids_and_names() {
    let data = treedata(SITE);
    let new = moved(&data, &["README.md"], Some("src/kit"), 1);
    assert_eq!(new.list(), ["src/", "src/main.rs", "src/kit/", "src/kit/button.rs", "src/kit/README.md", "src/kit/card.rs", "src/lib.rs", "Cargo.toml"]);
    assert!(new.find("README.md").is_some());
    assert_eq!(new.path_of("README.md").unwrap(), "src/kit/README.md");
    let new = moved(&data, &["src/lib.rs", "src/main.rs"], None, 0);
    assert_eq!(new.list()[..3], ["main.rs", "lib.rs", "src/"]);
    let new = moved(&data, &["src/kit"], None, 3);
    assert_eq!(new.list()[5..], ["kit/", "kit/button.rs", "kit/card.rs"]);
    let new = moved(&data, &["src/main.rs"], Some("src"), 3);
    assert_eq!(new.list()[..5], ["src/", "src/kit/", "src/kit/button.rs", "src/kit/card.rs", "src/lib.rs"]);
    assert_eq!(data.moved(&ids(&["src/main.rs"]), Some("src"), 0), Ok(None));
    assert_eq!(data.moved(&ids(&["src/main.rs"]), Some("src"), 1), Ok(None));
    let one = moved(&data, &["src", "src/kit"], None, 3);
    assert_eq!(one.len(), data.len());
}

#[test]
fn nothing_goes_into_itself_or_onto_a_twin() {
    let data = treedata("a/\n  b/\n    c\n  x\nx\nX2");
    assert_eq!(data.moved(&ids(&["a"]), Some("a/b"), 0).unwrap_err(), "a cannot go into itself");
    assert!(data.moved(&ids(&["a"]), Some("a"), 0).is_err());
    assert_eq!(data.moved(&ids(&["x"]), Some("a"), 0).unwrap_err(), "x is already in a");
    assert_eq!(data.moved(&ids(&["a/x"]), None, 0).unwrap_err(), "x is already in the top");
    assert!(data.moved(&ids(&["x"]), Some("gone"), 0).is_err());
    let locked = treedata(vec![twig("safe").folder().locked(), twig("free"), twig("key").locked()]);
    assert!(locked.moved(&ids(&["free"]), Some("safe"), 0).is_err());
    assert!(locked.moved(&ids(&["key"]), None, 0).is_err());
}

#[test]
fn names_follow_the_rules() {
    let data = treedata(SITE);
    let src = data.find("src");
    assert!(data.wrong(src, "  ", None, true, false).is_some());
    assert!(data.wrong(src, "MAIN.rs", None, true, false).unwrap().contains("already in src"));
    assert!(data.wrong(src, "a/b.rs", None, true, false).is_none());
    assert!(data.wrong(src, "a/b.rs", data.find("src/lib.rs"), false, false).is_some());
    assert!(data.wrong(src, "main.rs/x", None, true, false).unwrap().contains("is a file"));
    assert!(data.wrong(src, "what?.rs", None, true, false).is_none());
    assert!(data.wrong(src, "what?.rs", None, true, true).is_some());
    assert!(data.wrong(src, "..", None, true, false).is_some());
    assert!(data.wrong(src, "lib.rs", data.find("src/lib.rs"), false, false).is_none());
}

#[test]
fn adding_copying_and_filling() {
    let data = treedata(SITE);
    let (new, id) = data.create(Some("src"), "deep/er/file.rs", false);
    assert_eq!(new.path_of(&id).unwrap(), "src/deep/er/file.rs");
    assert_eq!(new.len(), data.len() + 3);
    let (new, id) = data.create(None, "assets", true);
    assert!(new.leaves()[new.find(&id).unwrap()].folder);
    let (new, fresh) = data.copied(&ids(&["src/kit", "README.md"]), None);
    assert_eq!(fresh.len(), 2);
    assert_eq!(new.len(), data.len() + 4);
    let all: std::collections::HashSet<_> = new.leaves().iter().map(|leaf| leaf.id.clone()).collect();
    assert_eq!(all.len(), new.len());
    let names = new.list();
    assert_eq!(names.iter().collect::<std::collections::HashSet<_>>().len(), names.len());
    let new = data.fill("src/kit", ["input.rs", "table.rs"]);
    assert_eq!(new.kids(new.find("src/kit")).len(), 2);
    let failed = data.fail("src/kit", "No network");
    assert_eq!(failed.leaves()[failed.find("src/kit").unwrap()].twig.failed.as_deref(), Some("No network"));
    assert_eq!(data.without(&ids(&["src"])).list(), ["Cargo.toml", "README.md"]);
}

#[test]
fn sorting_is_natural_with_folders_first() {
    let data = treedata(vec![twig("file10.txt").size(10), twig("file2.txt").size(300), twig("zoo").folder(), twig("Alpha").kids([twig("b").size(5), twig("a").size(1)])]);
    assert_eq!(data.sorted(Sorting::Name, false).list(), ["Alpha/", "Alpha/a", "Alpha/b", "zoo/", "file2.txt", "file10.txt"]);
    assert_eq!(data.sorted(Sorting::Name, true).list(), ["zoo/", "Alpha/", "Alpha/b", "Alpha/a", "file10.txt", "file2.txt"]);
    let sized = data.sorted(Sorting::Size, false).list();
    assert_eq!(sized[sized.len() - 2..], ["file2.txt", "file10.txt"]);
    assert_eq!(data.weight()[data.find("Alpha").unwrap()], Some(6.0));
}

#[test]
fn search_opens_parents_and_keeps_only_hits() {
    let data = treedata(SITE);
    let none = dawn(&data, true, None);
    assert!(none.is_empty());
    let all = plan(&data, &none, &Sieve::new("", None), &[]);
    assert_eq!(all.lines.len(), 3);
    let names = |plan: &otttter_components::kit::tree::plan::Plan| plan.lines.iter().map(|line| data.leaves()[line.at].id.to_string()).collect::<Vec<_>>();
    let hit = plan(&data, &none, &Sieve::new("CARD", None), &[]);
    assert_eq!(names(&hit), ["src", "src/kit", "src/kit/card.rs"]);
    assert_eq!(hit.found, 1);
    let kind = plan(&data, &none, &Sieve::new("", Some("toml md")), &[]);
    assert_eq!(names(&kind), ["Cargo.toml", "README.md"]);
    let path = plan(&data, &none, &Sieve::new("kit/but", None), &[]);
    assert_eq!(path.found, 1);
    assert_eq!(plan(&data, &none, &Sieve::new("nothing", None), &[]).lines.len(), 0);
    let shut = plan(&data, &none, &Sieve::new("card", None), &ids(&["src"]));
    assert_eq!(names(&shut), ["src"]);
    assert_eq!(dawn(&data, false, Some(1)).len(), 1);
}

#[test]
fn boxes_know_the_half_state() {
    let data = treedata(SITE);
    let at = |id: &str| data.find(id).unwrap();
    let one = tick(&data, &[], at("src/kit/card.rs"));
    let marks = ticks(&data, &one);
    assert_eq!((marks[at("src")], marks[at("src/kit")], marks[at("src/kit/card.rs")], marks[at("src/lib.rs")]), (1, 1, 2, 0));
    let all = tick(&data, &one, at("src/kit"));
    assert_eq!(ticks(&data, &all)[at("src/kit")], 2);
    assert!(tick(&data, &all, at("src/kit")).is_empty());
    let off = treedata(vec![twig("a").kids([twig("x"), twig("y").disabled()])]);
    assert_eq!(tick(&off, &[], 0), ["a/x"]);
}

#[test]
fn a_drop_place_follows_height_and_depth() {
    let data = treedata(SITE);
    let open = dawn(&data, false, None);
    let lines = plan(&data, &open, &Sieve::default(), &[]);
    let kit = data.find("src/kit");
    let into = aim(&data, &lines, 2.5, 0, false).unwrap();
    assert_eq!((into.into, into.at, into.line), (kit, 2, None));
    let first = aim(&data, &lines, 0.1, 5, false).unwrap();
    assert_eq!((first.into, first.at), (None, 0));
    let deep = aim(&data, &lines, 5.05, 9, false).unwrap();
    assert_eq!((deep.into, deep.at, deep.line), (kit, 2, Some((5, 2))));
    let flat = aim(&data, &lines, 5.05, 0, false).unwrap();
    assert_eq!((flat.into, flat.at, flat.line), (data.find("src"), 2, Some((5, 1))));
    let under = aim(&data, &lines, 6.05, 0, false).unwrap();
    assert_eq!((under.into, under.at), (None, 1));
    let last = aim(&data, &lines, 99.0, 0, false).unwrap();
    assert_eq!((last.into, last.at), (None, 3));
    let sorted = aim(&data, &lines, 3.2, 0, true).unwrap();
    assert_eq!((sorted.into, sorted.line), (kit, None));
}

#[test]
fn the_whole_keyboard_works() {
    let mut hand = edit(SITE);
    hand.key("ArrowDown");
    assert_eq!(hand.chosen(), ["src"]);
    hand.key("ArrowDown");
    assert_eq!(hand.chosen(), ["src/main.rs"]);
    hand.key("End");
    assert_eq!(hand.chosen(), ["README.md"]);
    hand.key("Home");
    hand.key("ArrowLeft");
    assert_eq!(hand.seen(), ["src", "Cargo.toml", "README.md"]);
    hand.key("ArrowRight");
    assert_eq!(hand.seen().len(), 8);
    hand.key("ArrowRight");
    assert_eq!(hand.chosen(), ["src/main.rs"]);
    hand.key("ArrowLeft");
    assert_eq!(hand.chosen(), ["src"]);
    hand.with("ArrowDown", false, true, false);
    hand.with("ArrowDown", false, true, false);
    assert_eq!(hand.chosen(), ["src", "src/main.rs", "src/kit"]);
    hand.with("a", true, false, false);
    assert_eq!(hand.chosen().len(), 8);
    hand.key("Escape");
    assert!(hand.chosen().is_empty());
    hand.act(Deed::Typed, Poke { value: "r".into(), ..Poke::default() });
    assert_eq!(hand.chosen(), ["README.md"]);
    let done = hand.key("Enter");
    assert!(done.asks.is_empty());
    hand.act(Deed::All(false), Poke::default());
    assert_eq!(hand.seen().len(), 3);
    hand.key("Home");
    hand.key("*");
    assert_eq!(hand.seen().len(), 6);
}

#[test]
fn typing_finds_the_next_name_and_starts_over() {
    let mut hand = Hand::new("apple\nbanana\nblueberry\ncherry", &["pick"], |_| {});
    let typed = |hand: &mut Hand, text: &str| hand.act(Deed::Typed, Poke { value: text.into(), ..Poke::default() });
    let done = typed(&mut hand, "b");
    assert_eq!(hand.chosen(), ["banana"]);
    typed(&mut hand, "bl");
    assert_eq!(hand.chosen(), ["blueberry"]);
    let (_, hush) = done.later[0].clone();
    hand.act(hush, Poke::default());
    assert_eq!(hand.mood.typed, "bl");
    let (_, hush) = typed(&mut hand, "blx").later[0].clone();
    hand.act(hush, Poke::default());
    assert_eq!(hand.mood.typed, "");
}

#[test]
fn clicks_choose_one_some_and_a_range() {
    let mut hand = edit(SITE);
    hand.click("src/main.rs", false, false);
    hand.click("Cargo.toml", true, false);
    assert_eq!(hand.chosen(), ["src/main.rs", "Cargo.toml"]);
    hand.click("src/main.rs", true, false);
    assert_eq!(hand.chosen(), ["Cargo.toml"]);
    hand.click("src/lib.rs", false, false);
    hand.click("README.md", false, true);
    assert_eq!(hand.chosen(), ["src/lib.rs", "Cargo.toml", "README.md"]);
    hand.click("src", false, false);
    assert_eq!(hand.seen().len(), 3);
    hand.act(Deed::Blank, Poke::default());
    assert!(hand.chosen().is_empty());
    let mut off = Hand::new(vec![twig("a").disabled(), twig("b")], &["pick"], |_| {});
    off.click("a", false, false);
    assert!(off.chosen().is_empty());
}

#[test]
fn a_row_is_renamed_in_place() {
    heard();
    let mut hand = edit(SITE);
    hand.click("src/lib.rs", false, false);
    let done = hand.key("F2");
    assert!(done.asks.contains(&Asks::Select("tree-one-edit".into())));
    hand.write("main.rs");
    assert!(hand.mood.edit.as_ref().unwrap().bad.is_some());
    hand.write("");
    assert!(hand.mood.edit.is_some());
    hand.write("app.rs");
    assert!(hand.mood.edit.is_none());
    assert_eq!(hand.list()[5], "src/app.rs");
    assert!(heard().contains(&"rename src/lib.rs app.rs".to_string()));
    hand.with("z", true, false, false);
    assert_eq!(hand.list(), treedata(SITE).list());
    hand.with("z", true, true, false);
    assert_eq!(hand.list()[5], "src/app.rs");
    hand.key("F2");
    hand.act(Deed::Draft, Poke { value: "gone.rs".into(), ..Poke::default() });
    hand.act(Deed::DraftKey, Poke { key: "Escape".into(), ..Poke::default() });
    assert_eq!(hand.list()[5], "src/app.rs");
    hand.key("F2");
    let mark = hand.mood.edit.as_ref().unwrap().mark;
    hand.act(Deed::Draft, Poke { value: "left.rs".into(), ..Poke::default() });
    hand.act(Deed::Leave(mark), Poke::default());
    assert_eq!(hand.list()[5], "src/left.rs");
}

#[test]
fn a_rule_of_your_own_is_asked() {
    let mut hand = Hand::new(SITE, &["edit"], |p| p.check = Some(judge(|name: &str, folder: &str| if folder == "src" && !name.ends_with(".rs") { "Only Rust here" } else { "" })));
    hand.click("src/lib.rs", false, false);
    hand.key("F2");
    hand.write("lib.js");
    assert_eq!(hand.mood.edit.as_ref().unwrap().bad.as_deref(), Some("Only Rust here"));
}

#[test]
fn new_files_and_folders_land_in_the_open_folder() {
    heard();
    let mut hand = edit(SITE);
    hand.click("src/kit/card.rs", false, false);
    hand.act(Deed::New(false), Poke::default());
    hand.write("input.rs");
    assert!(hand.list().contains(&"src/kit/input.rs".to_string()));
    assert_eq!(hand.chosen(), ["src/kit/input.rs"]);
    assert!(heard().contains(&"add src/kit/input.rs src/kit/input.rs".to_string()));
    hand.act(Deed::Blank, Poke::default());
    hand.act(Deed::New(true), Poke::default());
    hand.write("docs");
    assert!(hand.list().contains(&"docs/".to_string()));
    assert!(heard().iter().any(|one| one == "add docs docs/"));
    hand.act(Deed::New(false), Poke::default());
    hand.act(Deed::Leave(hand.mood.edit.as_ref().unwrap().mark), Poke::default());
    assert!(hand.mood.edit.is_none());
}

#[test]
fn delete_can_be_undone_exactly() {
    heard();
    let mut hand = edit(SITE);
    let before = hand.kit.raw(&hand.mood);
    hand.click("src/kit", false, false);
    hand.click("Cargo.toml", true, false);
    hand.key("Delete");
    assert_eq!(hand.list(), ["src/", "src/main.rs", "src/lib.rs", "README.md"]);
    assert!(heard().contains(&"delete src/kit,Cargo.toml".to_string()));
    assert_eq!(hand.mood.now.as_deref(), Some("src/lib.rs"));
    assert!(hand.mood.toast.is_some());
    hand.act(Deed::Undo, Poke::default());
    assert!(hand.kit.raw(&hand.mood).same(&before));
    assert_eq!(hand.chosen(), ["src/kit", "Cargo.toml"]);
    assert!(hand.mood.toast.is_none());
    let mut sure = Hand::new(SITE, &["edit", "confirm"], |_| {});
    sure.click("Cargo.toml", false, false);
    sure.key("Delete");
    assert_eq!(sure.list().len(), 8);
    sure.key("Escape");
    assert!(sure.mood.sure.is_none());
    sure.key("Delete");
    sure.key("Enter");
    assert_eq!(sure.list().len(), 7);
    let mut locked = Hand::new(vec![twig("a").locked()], &["edit"], |_| {});
    locked.click("a", false, false);
    locked.key("Delete");
    assert_eq!(locked.list(), ["a"]);
}

#[test]
fn cut_copy_and_paste() {
    heard();
    let mut hand = edit(SITE);
    hand.click("README.md", false, false);
    let done = hand.with("c", true, false, false);
    assert_eq!(done.asks, [Asks::Copy("README.md".into())]);
    hand.click("src", false, false);
    hand.click("src", false, false);
    hand.with("v", true, false, false);
    assert!(hand.list().contains(&"src/README.md".to_string()));
    hand.with("v", true, false, false);
    assert_eq!(hand.list().len(), 10);
    hand.click("Cargo.toml", false, false);
    hand.with("x", true, false, false);
    hand.click("src/kit/card.rs", false, false);
    hand.with("v", true, false, false);
    assert!(hand.list().contains(&"src/kit/Cargo.toml".to_string()));
    assert!(!hand.list().contains(&"Cargo.toml".to_string()));
    assert!(heard().contains(&"move Cargo.toml > src/kit 2".to_string()));
}

#[test]
fn dragging_moves_rows() {
    heard();
    let mut hand = edit(SITE);
    hand.grab("README.md");
    hand.drag(7.0 * 30.0 + 17.0, 0.0);
    assert!(!hand.mood.drag.as_ref().unwrap().live);
    hand.drag(2.0 * 30.0 + 15.0, 0.0);
    assert!(hand.mood.drag.as_ref().unwrap().live);
    hand.drop();
    assert_eq!(hand.list()[2..6], ["src/kit/", "src/kit/button.rs", "src/kit/card.rs", "src/kit/README.md"]);
    assert!(heard().contains(&"move README.md > src/kit 2".to_string()));
    assert!(hand.mood.skip);
    hand.click("src/main.rs", false, false);
    assert_eq!(hand.chosen(), ["README.md"]);
    hand.with("z", true, false, false);
    assert_eq!(hand.list(), treedata(SITE).list());
    hand.act(Deed::Settle, Poke::default());
    hand.grab("src");
    hand.drag(2.0 * 30.0 + 15.0, 0.0);
    assert_eq!(hand.mood.drag.as_ref().unwrap().why.as_deref(), Some("src cannot go into itself"));
    hand.drop();
    assert_eq!(hand.list(), treedata(SITE).list());
    hand.grab("Cargo.toml");
    hand.drag(0.0, 0.0);
    hand.key("Escape");
    assert!(hand.mood.drag.is_none());
    assert_eq!(hand.list(), treedata(SITE).list());
}

#[test]
fn a_flick_and_a_lost_button_still_end_the_drag() {
    let mut hand = edit(SITE);
    hand.grab("README.md");
    hand.drag(15.0, 400.0);
    let mut poke = hand.at(3.0, 900.0);
    poke.buttons = 0;
    hand.act(Deed::Move, poke);
    assert!(hand.mood.drag.is_none());
    assert_eq!(hand.list()[0], "src/");
    assert!(hand.list().contains(&"src/README.md".to_string()));
}

#[test]
fn many_rows_travel_together_and_a_held_folder_opens() {
    let mut hand = Hand::new(SITE, &["edit", "closed"], |_| {});
    hand.click("Cargo.toml", false, false);
    hand.click("README.md", true, false);
    hand.grab("Cargo.toml");
    let done = hand.drag(15.0, 0.0);
    let spring = done.later.iter().find(|(_, deed)| matches!(deed, Deed::Spring(_))).unwrap().1.clone();
    hand.act(spring, Poke::default());
    assert_eq!(hand.seen().len(), 6);
    hand.drop();
    assert_eq!(hand.list(), ["src/", "src/main.rs", "src/kit/", "src/kit/button.rs", "src/kit/card.rs", "src/lib.rs", "src/Cargo.toml", "src/README.md"]);
    assert_eq!(hand.chosen(), ["Cargo.toml", "README.md"]);
}

#[test]
fn the_edge_scrolls_while_dragging() {
    let mut hand = Hand::new(large(1, 200), &["edit"], |p| p.height = Some(300.into()));
    hand.grab("folder-0/file-3.rs");
    let done = hand.drag(295.0, 0.0);
    let edge = done.later.iter().find(|(_, deed)| matches!(deed, Deed::Edge(_))).unwrap().1.clone();
    let done = hand.act(edge.clone(), Poke { view: 900.0, ..Poke::default() });
    assert!(done.asks.iter().any(|ask| matches!(ask, Asks::Focus(_))));
    assert!(done.later.iter().any(|(_, deed)| *deed == edge));
    hand.act(Deed::Scroll, Poke { scroll: 600.0, ..Poke::default() });
    assert!(hand.mood.top > 0);
    hand.drop();
    let at = hand.list().iter().position(|one| one.ends_with("/file-3.rs")).unwrap();
    assert!(at > 25, "{at}");
}

#[test]
fn a_search_starts_at_the_top_again() {
    let mut hand = Hand::new(large(1, 200), &["edit", "search"], |p| p.height = Some(300.into()));
    hand.act(Deed::Find, Poke { value: "fi".into(), ..Poke::default() });
    assert_eq!((hand.mood.top, hand.mood.turn), (0, 0));
    hand.act(Deed::Scroll, Poke { scroll: 1600.0, ..Poke::default() });
    assert!(hand.mood.top > 0);
    hand.act(Deed::Find, Poke { value: "file".into(), ..Poke::default() });
    assert_eq!((hand.mood.top, hand.mood.turn), (0, 1));
}

#[test]
fn the_keyboard_moves_rows_and_says_so() {
    let mut hand = edit(SITE);
    hand.click("src/lib.rs", false, false);
    hand.with("ArrowUp", false, false, true);
    assert_eq!(hand.list()[..3], ["src/", "src/main.rs", "src/lib.rs"]);
    assert!(hand.mood.said.contains("moved to src"), "{}", hand.mood.said);
    hand.with("ArrowUp", false, false, true);
    hand.with("ArrowUp", false, false, true);
    assert_eq!(hand.list()[..2], ["lib.rs", "src/"]);
    hand.with("ArrowDown", false, false, true);
    hand.with("ArrowRight", false, true, true);
    assert!(hand.list().contains(&"src/lib.rs".to_string()));
    hand.with("ArrowLeft", false, true, true);
    assert!(hand.list().contains(&"lib.rs".to_string()));
}

#[test]
fn the_menu_takes_the_keyboard() {
    heard();
    let mut hand = Hand::new(SITE, &["edit"], |p| {
        p.actions = Some(["Share", "Archive"].into());
        p.onaction = Some(worked(|name, ids| hear(format!("{name} {}", ids.join(",")))));
    });
    hand.act(Deed::Menu(Some("README.md".into()), true), Poke { at: (40.0, 60.0), ..Poke::default() });
    assert_eq!(hand.mood.menu.as_ref().unwrap().hot, Some(0));
    assert_eq!(hand.chosen(), ["README.md"]);
    hand.key("a");
    hand.key("Enter");
    assert_eq!(heard(), ["Archive README.md"]);
    assert!(hand.mood.menu.is_none());
    hand.act(Deed::Menu(Some("README.md".into()), true), Poke::default());
    hand.key("End");
    let done = hand.key("Enter");
    assert_eq!(hand.list().len(), 7);
    assert!(done.asks.contains(&Asks::Focus("tree-one-hold".into())));
    hand.act(Deed::Orders, Poke::default());
    hand.act(Deed::Do(Job::Order(Sorting::Name)), Poke::default());
    assert_eq!(hand.list()[..3], ["src/", "src/kit/", "src/kit/button.rs"]);
    hand.act(Deed::Menu(None, false), Poke::default());
    hand.key("Escape");
    assert!(hand.mood.menu.is_none());
}

#[test]
fn letting_go_after_a_long_press_picks_nothing() {
    let mut hand = edit(SITE);
    let finger = Poke { finger: true, ..hand.at(15.0, 0.0) };
    let done = hand.act(Deed::Press("README.md".into(), false), finger.clone());
    let hold = done.later.iter().find(|(_, deed)| matches!(deed, Deed::Hold(..))).unwrap().1.clone();
    hand.act(hold.clone(), Poke::default());
    let first = hand.mood.menu.as_ref().unwrap().hot;
    hand.act(Deed::Do(Job::Delete), Poke::default());
    assert_eq!(hand.list(), treedata(SITE).list());
    assert!(hand.mood.menu.is_some() && first.is_none());
    hand.act(Deed::Do(Job::Delete), Poke::default());
    assert!(!hand.list().contains(&"README.md".to_string()));
    let mut slide = edit(SITE);
    let done = slide.act(Deed::Press("README.md".into(), false), finger.clone());
    let hold = done.later.iter().find(|(_, deed)| matches!(deed, Deed::Hold(..))).unwrap().1.clone();
    slide.act(Deed::Move, Poke { finger: true, ..slide.at(90.0, 0.0) });
    slide.act(hold, Poke::default());
    assert!(slide.mood.menu.is_none());
}

#[test]
fn branches_load_when_opened() {
    heard();
    let mut hand = Hand::new(vec![twig("cloud").lazy(), twig("near")], &["pick"], |p| p.onopen = Some(teller(hear)));
    assert_eq!(hand.seen(), ["cloud", "near"]);
    hand.click("cloud", false, false);
    assert_eq!(heard(), ["cloud"]);
    let raw = hand.kit.raw(&hand.mood);
    assert!(hand.kit.waits(&hand.mood, &raw.leaves()[0], &raw));
    let filled = raw.fill("cloud", ["a", "b"]);
    assert!(!hand.kit.waits(&hand.mood, &filled.leaves()[0], &filled));
    hand.kit = Kit::new(Tree::<()> { items: Some(raw.fail("cloud", "No network")), ..Tree::default() }, "one", Cache::default()).0;
    let html = format!("{:?}", hand.kit.raw(&hand.mood).leaves()[0].twig.failed);
    assert!(html.contains("No network"));
}

#[test]
fn only_one_branch_is_open_with_accordion() {
    let mut hand = Hand::new("a\n  1\nb\n  2", &["pick", "accordion", "closed"], |_| {});
    hand.click("a", false, false);
    assert_eq!(hand.seen(), ["a", "a/1", "b"]);
    hand.click("b", false, false);
    assert_eq!(hand.seen(), ["a", "b", "b/2"]);
}

#[test]
fn what_was_done_is_remembered() {
    let mut hand = Hand::new(SITE, &["many", "checks"], |_| {});
    hand.click("src", false, false);
    hand.act(Deed::Tick("Cargo.toml".into()), Poke::default());
    hand.act(Deed::Do(Job::Order(Sorting::Size)), Poke::default());
    let saved = hand.kit.save(&hand.mood);
    let mut next = Hand::new(SITE, &["many", "checks"], |_| {});
    next.act(Deed::Wake(false, Some(saved)), Poke::default());
    assert_eq!((next.seen(), next.chosen(), next.mood.ticked.clone(), next.mood.order), (hand.seen(), hand.chosen(), hand.mood.ticked.clone(), hand.mood.order));
    next.act(Deed::Wake(false, Some("open\nnonsense\t1\norder\tWhat".into())), Poke::default());
    assert!(next.mood.order.is_none());
}

#[test]
fn the_owner_hears_every_change() {
    heard();
    let mut hand = Hand::new(SITE, &["edit"], |p| p.onchange = Some(changer(|data| hear(data.len()))));
    hand.click("README.md", false, false);
    hand.key("Delete");
    hand.act(Deed::Undo, Poke::default());
    assert_eq!(heard(), ["7", "8"]);
    let store = Rc::new(RefCell::new(treedata(SITE)));
    let (get, set) = (Rc::clone(&store), Rc::clone(&store));
    let mut bound = Hand::new("", &["edit"], |p| p.data = Some(otttter_components::kit::tree::both(move || get.borrow().clone(), move |new| *set.borrow_mut() = new)));
    bound.click("README.md", false, false);
    bound.key("Delete");
    assert_eq!(store.borrow().len(), 7);
}

#[test]
fn ten_thousand_entries_stay_quick() {
    let data = large(100, 100);
    assert_eq!(data.len(), 10_100);
    let mut hand = Hand::new(data, &["edit", "search"], |_| {});
    let from = Instant::now();
    hand.act(Deed::All(true), Poke::default());
    assert_eq!(hand.seen().len(), 10_100);
    for _ in 0..50 {
        hand.key("PageDown");
    }
    hand.click("folder-50/file-3.rs", false, false);
    hand.with("ArrowUp", false, false, true);
    hand.act(Deed::Find, Poke { value: "file-99".into(), ..Poke::default() });
    assert_eq!(hand.seen().len(), 200);
    let took = from.elapsed().as_millis();
    assert!(took < 4000, "{took} ms");
    let html = page(|| tree!(items: large(100, 100), edit, depth: 9));
    assert!(bare(&html).matches("role=\"treeitem\"").count() < 60);
    assert!(html.contains("aria-setsize=\"100\""));
}

#[test]
fn every_look_draws_clean_pages() {
    let all = page(|| {
        div![
            tree!("src\n  main.rs\n  kit\n    button.rs\nCargo.toml", title: "Files", git: [("src/main.rs", "M"), ("Cargo.toml", "A")], badges: [("src", "3")], notes: [("Cargo.toml", "Package")]),
            tree!(paths: ["src/main.rs", "docs/start.md"], lines, label: "Lines"),
            tree!(items: [twig("Ada").person().text("CEO").kids([twig("Lin").person(), twig("Sam").person()])], org, label: "Team"),
            tree!(items: [twig("Ada").person().kids(["Lin", "Sam"])], org, vertical, label: "Team across"),
            tree!("Plan\n  Now\n    Ship\n  Next\n  Later", mind, label: "Plan"),
            tree!("Plan\n  Now\n  Next", mind, vertical, label: "Plan down"),
            tree!(items: [twig("Rosa").person().partner("Karl").kids([twig("Mia").person()])], family, label: "Family"),
            tree!("Fruit\n  Apple\nBread\n  Rye", cards, counts, label: "Food"),
            tree!(items: [twig("Guide").kids([twig("Install").href("/install"), twig("Deploy").href("/deploy").fresh()]), twig("Api").href("/api").kids([twig("Keys").href("/api/keys")])], menu, current: "/deploy", label: "Docs"),
            tree!(json: "{\"a\": [1, \"two\", null, true]}", label: "Data"),
            tree!(items: [twig("src").kids([twig("a.rs").git("M").lines(12, 3), twig("b.rs").git("D").lines(0, 40)])], diff, label: "Changes"),
            tree!(items: [twig("Pay").done(), twig("Ship").now().text("Today"), twig("Enjoy")], steps, label: "Order"),
            tree!("One\n  Two\n  Three\nFour", numbered, sizes, label: "Outline"),
            tree!("One\n  Two", layout: "outline", label: "Same"),
            tree!("One\n  Two", outline, sky, label: "Framed"),
        ]
    });
    assert_eq!(all.matches("data-lay=\"outline\"").count(), 2);
    assert_eq!(all.matches("data-paint=\"outline\"").count(), 1);
    for words in ["data-lay=\"org\"", "data-git=\"edit\"", "aria-current=\"page\"", "data-heart", "Changes inside", "<details"] {
        assert!(all.contains(words), "{words}");
    }
    assert!(!all.contains(" style=\""));
    let skins = page(|| {
        div![
            tree!("a\n  b", neon, label: "1"), tree!("a\n  b", aurora, label: "2"), tree!("a\n  b", clay, label: "3"), tree!("a\n  b", crystal, label: "4"), tree!("a\n  b", holo, label: "5"),
            tree!("a\n  b", terminal, label: "6"), tree!("a\n  b", sketch, label: "7"), tree!("a\n  b", metal, label: "8"), tree!("a\n  b", paper, label: "9"),
            tree!("a\n  b", glass, sm, label: "10"), tree!("a\n  b", solid, xl, blue, label: "11"), tree!("a\n  b", arrow: "plus", guides: "dots", rounded, label: "12"),
            tree!("a\n  b", title: "Wait", loading), tree!("a", error: "No network", label: "13"), tree!(json: "{", label: "14"), tree!("", title: "None", empty: "Nothing"),
        ]
    });
    assert!(skins.contains("role=\"alert\"") && skins.contains("aria-busy"));
}

#[test]
fn rich_trees_draw_clean_pages() {
    let html = page(|| {
        let files = state(treedata(SITE));
        let chosen = state(vec!["src/main.rs".to_string()]);
        let ticked = state(Vec::<String>::new());
        let one = state(String::new());
        div![
            tree!(data: files, bind: chosen, checked: ticked, edit, search, toolbar, foot, crumbs, sticky, title: "Files", kinds: [("Rust", "rs"), ("Changed", "changed")], preview: |id: String| p![id], put: ("src/lib.rs", btn!("Run", sm)), footer: "Saved", height: 300),
            tree!(SITE, bind: one, label: "One"),
            tree!(SITE, checks, name: "files", value: ["Cargo.toml"], label: "Form", tall),
            tree!(SITE, pick, error: "No network", onretry: || {}, label: "Broken"),
            tree!(SITE, pick, loading, label: "Wait"),
            tree!("", edit, label: "Empty"),
            tree!(items: [twig("x").icon(icons::star()).lazy().busy(), twig("y").tags(["new", "old"]).tip("Why")], onopen: |_| {}, label: "Lazy"),
        ]
    });
    let plain = bare(&html);
    for words in ["role=\"tree\"", "role=\"combobox\"", "aria-multiselectable=\"true\"", "aria-level=\"3\"", "aria-activedescendant", "New file", "2 folders", "Nothing here yet", "Try again", "aria-selected=\"true\""] {
        assert!(plain.contains(words), "{words}");
    }
    assert!(!html.contains(" style=\""));
}

#[test]
fn old_words_and_shapes_still_work() {
    let html = page(|| {
        let text = String::from("a\n  b");
        div![tree!(text.clone()), tree!(text: "a\n  b", label: "Named"), tree!(&text, closed, plain, sky, sm), tree!("a", class: "mt-2", item_class: "font-mono", id: "mine"), tree!("", empty: "Nothing")]
    });
    assert!(html.contains("id=\"mine\"") && html.contains("Nothing") && !html.contains("ot-tv"));
}

#[test]
fn rich_trees_live_in_loops_and_behind_conditions() {
    let html = page(|| div![(0..200).map(|at| tree!("a\n  b", pick, label: format!("Tree {at}"))).collect::<Vec<_>>()]);
    assert_eq!(bare(&html).matches("role=\"tree\"").count(), 200);
    let mut seen = std::collections::HashSet::new();
    for id in bare(&html).split(" id=\"").skip(1).filter_map(|rest| rest.split('"').next()) {
        assert!(seen.insert(id.to_string()), "{id}");
    }
    page(|| {
        let on = state(false);
        div![if on.get() { tree!("a\n  b", pick, label: "One") } else { tree!("a\n  b", edit, label: "Two") }]
    });
}
