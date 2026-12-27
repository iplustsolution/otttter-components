#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::tag::{judge, Deed, Kit, Line};
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Tags;
use otttter_components::{icons, tags};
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

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Vec<String>,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Tags<()>)) -> Hand {
        let mut p = Tags::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Tags::<()>::WORDS));
        set(&mut p);
        let now = p.start();
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Vec<String>> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Tag(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        for (wait, act) in std::mem::take(&mut deeds.later) {
            if wait == 0 {
                self.kit.act(&mut self.mind, &self.now, &act, &Press::default());
            } else {
                deeds.later.push((wait, act));
            }
        }
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Vec<String>> {
        self.with(deed, Press::default())
    }

    fn typed(&mut self, text: &str) {
        self.with(Deed::Type, Press { value: text.into(), ..Press::default() });
    }

    fn key(&mut self, key: &str) -> Deeds<Vec<String>> {
        self.with(Deed::Key, Press { key: key.into(), ..Press::default() })
    }

    fn command(&mut self, key: &str) -> Deeds<Vec<String>> {
        self.with(Deed::Key, Press { key: key.into(), command: true, ..Press::default() })
    }

    fn enter(&mut self, text: &str) {
        self.typed(text);
        self.key("Enter");
    }

    fn all(&self) -> String {
        self.now.join("|")
    }

    fn note(&self) -> &str {
        self.mind.tag.note.as_deref().unwrap_or_default()
    }
}

#[test]
fn enter_a_comma_and_a_paste_add_tags() {
    let mut hand = Hand::new(&[], |_| {});
    hand.enter("  rust  ");
    hand.typed("wasm,");
    assert_eq!((hand.all().as_str(), hand.mind.tag.typed.as_str()), ("rust|wasm", ""));
    hand.typed("css, html , js");
    assert_eq!(hand.all(), "rust|wasm|css|html|js");
    hand.with(Deed::Paste, Press { data: "one\ntwo\r\n\nthree".into(), ..Press::default() });
    assert_eq!((hand.now.len(), hand.mind.tag.typed.as_str()), (8, ""));
    hand.typed("two words");
    assert_eq!(hand.mind.tag.typed, "two words");
    hand.typed(",");
    assert_eq!((hand.now.len(), hand.mind.tag.typed.as_str()), (8, ""));
}

#[test]
fn a_twin_and_a_full_box_say_why() {
    let mut hand = Hand::new(&[], |p| {
        p.value = Some(["Rust", "rust", "wasm"].into());
        p.max = Some(3.into());
        p.refused = Some(teller(hear));
    });
    assert_eq!(hand.all(), "Rust|wasm");
    hand.enter("RUST");
    assert_eq!((hand.note(), hand.mind.tag.twin.as_deref(), hand.mind.tag.typed.as_str()), ("Rust is already there", Some("Rust"), ""));
    hand.typed("css, html");
    hand.key("Enter");
    assert_eq!((hand.all().as_str(), hand.note()), ("Rust|wasm|css", "You can add up to 3"));
    assert_eq!(heard(), ["RUST", "html", "html"]);
    let mut twice = Hand::new(&["repeat"], |_| {});
    twice.enter("a");
    twice.enter("a");
    assert_eq!(twice.all(), "a|a");
    let mut exact = Hand::new(&["exact"], |p| p.value = Some(["a", "A"].into()));
    exact.enter("a");
    assert_eq!(exact.all(), "a|A");
}

#[test]
fn every_kind_checks_and_tidies() {
    for (kind, good, kept, bad) in [
        ("email", "Ana Ray <ana@mail.com>", "ana@mail.com", "ana@"),
        ("url", "example.com", "example.com", "nope"),
        ("domain", "my-site.co.in", "my-site.co.in", "my_site"),
        ("phone", "+91 99999 99999", "+91 99999 99999", "12"),
        ("number", "42", "42", "many"),
        ("ip", "10.0.0.1", "10.0.0.1", "10.0.0"),
        ("hashtag", "#rustlang", "rustlang", "a-b"),
        ("mention", "@ana.ray", "ana.ray", "a/b"),
        ("color", "tomato", "#ff6347", "blurple"),
        ("pair", "type:bug", "type:bug", "type"),
        ("username", "ana_ray", "ana_ray", "a"),
    ] {
        let mut hand = Hand::new(&[], |p| p.kind = Some(kind.into()));
        hand.enter(good);
        assert_eq!(hand.all(), kept, "{kind}");
        hand.enter(bad);
        assert!(hand.now.len() == 1 && !hand.note().is_empty() && hand.mind.tag.typed == bad, "{kind} {:?}", hand.now);
    }
    let mut many = Hand::new(&[], |p| p.kind = Some("email".into()));
    many.typed("Ana Ray <ana@mail.com>, bo@mail.com;");
    assert_eq!(many.all(), "ana@mail.com|bo@mail.com");
}

#[test]
fn rules_lengths_and_your_own_check_run() {
    let mut hand = Hand::new(&[], |p| {
        p.rules = Some(["no_spaces: No spaces please"].into());
        p.shortest = Some(2.into());
        p.longest = Some(6.into());
        p.check = Some(judge(|tag: String| if tag == "admin" { "That name is taken" } else { "" }));
    });
    for (text, why) in [("a b", "No spaces please"), ("a", "Use at least 2 letters"), ("abcdefg", "Use at most 6 letters"), ("admin", "That name is taken")] {
        hand.enter(text);
        assert_eq!((hand.note(), hand.now.len()), (why, 0));
    }
    hand.enter("fine");
    assert_eq!((hand.all().as_str(), hand.note()), ("fine", ""));
}

#[test]
fn write_changes_how_tags_are_kept() {
    for (how, kept) in [("lower", "hello big world"), ("upper", "HELLO BIG WORLD"), ("title", "Hello Big World"), ("slug", "hello-big-world"), ("snake", "hello_big_world")] {
        let mut hand = Hand::new(&[], |p| p.write = Some(how.into()));
        hand.enter("Hello  big World");
        assert_eq!(hand.all(), kept);
    }
}

#[test]
fn suggestions_narrow_complete_and_add() {
    let mut hand = Hand::new(&[], |p| p.suggest = Some([("Rust", "Language"), ("Ruby", "Language"), ("React", "Library")].into()));
    hand.act(Deed::In);
    assert_eq!(hand.kit.lines(&hand.mind.tag, &hand.now).len(), 3);
    hand.typed("ru");
    let lines = hand.kit.lines(&hand.mind.tag, &hand.now);
    assert!(matches!(&lines[0], Line::One(one, spots) if one.text == "Rust" && *spots == [0, 1]) && lines.last() == Some(&Line::Make("ru".into())), "{lines:?}");
    hand.key("ArrowRight");
    assert_eq!(hand.mind.tag.typed, "rust");
    hand.key("Enter");
    assert_eq!(hand.all(), "Rust");
    hand.key("ArrowDown");
    hand.key("ArrowDown");
    hand.key("Enter");
    assert_eq!(hand.all(), "Rust|React");
    hand.key("ArrowUp");
    assert_eq!(hand.mind.tag.spot, Some(0));
    hand.key("Escape");
    assert!(hand.mind.tag.shut && hand.mind.tag.spot.is_none());
}

#[test]
fn only_keeps_to_the_list_and_guesses_slips() {
    let mut hand = Hand::new(&["only"], |p| p.suggest = Some(["Design", "Research"].into()));
    hand.enter("des");
    assert_eq!(hand.all(), "Design");
    hand.enter("rxsxaxch");
    assert_eq!((hand.now.len(), hand.mind.tag.typed.as_str()), (1, "Research"));
    hand.typed("rxsxaxch,");
    assert_eq!((hand.now.len(), hand.note()), (1, "Not in the list. Did you mean Research?"));
    assert_eq!(hand.kit.lines(&hand.mind.tag, &hand.now), [Line::Mean("Research".into())]);
    hand.act(Deed::Pick(0));
    hand.key("Enter");
    assert_eq!(hand.all(), "Design|Research");
}

#[test]
fn backspace_undo_and_locked_tags() {
    let mut hand = Hand::new(&["undo", "careful"], |p| {
        p.fixed = Some("owner".into());
        p.value = Some(["a", "b"].into());
        p.removed = Some(teller(hear));
    });
    hand.key("Backspace");
    assert_eq!((hand.now.len(), hand.mind.tag.armed), (3, true));
    hand.key("Backspace");
    assert_eq!((hand.all().as_str(), hand.mind.tag.regret.as_deref()), ("owner|a", Some("Removed b")));
    hand.act(Deed::Undo);
    assert_eq!(hand.all(), "owner|a|b");
    hand.act(Deed::Clear);
    assert_eq!(hand.all(), "owner");
    hand.key("Backspace");
    hand.act(Deed::Drop(0));
    assert_eq!(hand.all(), "owner");
    hand.command("z");
    assert_eq!((hand.all().as_str(), heard().join(" ").as_str()), ("owner|a|b", "b a b"));
    let mut pull = Hand::new(&["pull"], |p| p.value = Some("rust".into()));
    pull.key("Backspace");
    assert_eq!((pull.now.len(), pull.mind.tag.typed.as_str()), (0, "rust"));
}

#[test]
fn keys_walk_pick_copy_and_move_tags() {
    let mut hand = Hand::new(&["sortable", "sorts"], |p| p.value = Some(["c", "a", "b"].into()));
    assert_eq!(hand.key("ArrowLeft").focus.as_deref(), Some("tags-o1-t2"));
    let press = |key: &str, shift, alt| Press { key: key.into(), shift, alt, ..Press::default() };
    assert_eq!(hand.with(Deed::NameKey(2), press("ArrowLeft", true, false)).focus.as_deref(), Some("tags-o1-t1"));
    assert_eq!(hand.mind.tag.picked, [2, 1]);
    assert_eq!(hand.with(Deed::NameKey(1), press("Delete", false, false)).focus.as_deref(), Some("tags-o1-t0"));
    assert_eq!(hand.all(), "c");
    hand.command("z");
    hand.with(Deed::NameKey(0), press("ArrowRight", false, true));
    assert_eq!((hand.all().as_str(), hand.mind.said.as_str()), ("a|c|b", "c is now 2 of 3"));
    hand.act(Deed::Name(0));
    hand.act(Deed::Step(true));
    assert_eq!(hand.all(), "c|a|b");
    hand.act(Deed::Grab(0));
    hand.with(Deed::Over(2), Press { buttons: 1, ..Press::default() });
    assert_eq!((hand.all().as_str(), hand.mind.tag.drag), ("a|b|c", Some(2)));
    hand.act(Deed::Release);
    hand.with(Deed::Over(0), Press { buttons: 1, ..Press::default() });
    assert_eq!(hand.all(), "a|b|c");
    hand.command("a");
    assert_eq!(hand.command("c").ask, Some(Ask::Copy("a, b, c".into())));
    hand.key("Backspace");
    assert!(hand.now.is_empty());
}

#[test]
fn only_a_new_tag_plays_its_arrival() {
    let mut hand = Hand::new(&["sortable", "editable"], |p| p.value = Some(["a", "b"].into()));
    hand.act(Deed::In);
    assert_eq!(hand.mind.tag.seen, ["a", "b"]);
    hand.enter("c");
    assert!(hand.all() == "a|b|c" && hand.mind.tag.seen == ["a", "b"]);
    hand.act(Deed::Grab(0));
    hand.act(Deed::Release);
    assert_eq!(hand.mind.tag.seen, ["a", "b", "c"]);
}

#[test]
fn a_tag_can_be_edited_in_place() {
    let mut hand = Hand::new(&["editable"], |p| p.value = Some(["rust", "wasn"].into()));
    assert_eq!(hand.act(Deed::Edit(1)).ask, Some(Ask::Select("tags-o1-edit".into())));
    let write = |hand: &mut Hand, text: &str, key: &str| {
        hand.with(Deed::EditType, Press { value: text.into(), ..Press::default() });
        hand.with(Deed::EditKey, Press { key: key.into(), ..Press::default() });
    };
    write(&mut hand, "rust", "Enter");
    assert!(hand.note() == "rust is already there" && hand.mind.tag.edit.is_some());
    write(&mut hand, "wasm", "Enter");
    assert_eq!((hand.all().as_str(), &hand.mind.tag.edit), ("rust|wasm", &None));
    hand.act(Deed::Edit(0));
    write(&mut hand, "nope", "Escape");
    assert_eq!(hand.all(), "rust|wasm");
    hand.act(Deed::Edit(0));
    write(&mut hand, "", "Enter");
    assert_eq!(hand.all(), "wasm");
}

#[test]
fn leaving_adds_or_asks_for_more() {
    let mut hand = Hand::new(&["leave"], |p| p.min = Some(2.into()));
    hand.act(Deed::In);
    hand.typed("last");
    let out = hand.act(Deed::Out);
    let Some((_, Act::Tag(left))) = out.later.first().cloned() else { panic!("no later") };
    hand.act(Deed::In);
    hand.act(left);
    assert!(hand.now.is_empty() && hand.mind.tag.open);
    let Some((_, Act::Tag(left))) = hand.act(Deed::Out).later.first().cloned() else { panic!("no later") };
    hand.act(left);
    assert!(hand.all() == "last" && !hand.mind.tag.open);
}

#[test]
fn quick_picks_turn_on_and_off() {
    let mut hand = Hand::new(&[], |p| p.quick = Some(["Rust", "Go"].into()));
    hand.typed("half");
    hand.act(Deed::Quick(0));
    assert_eq!((hand.all().as_str(), hand.mind.tag.typed.as_str()), ("Rust", "half"));
    hand.act(Deed::Quick(0));
    assert!(hand.now.is_empty());
}

#[test]
fn a_locked_box_changes_nothing() {
    for word in ["disabled", "readonly"] {
        let mut hand = Hand::new(&[word], |p| p.value = Some("a".into()));
        hand.enter("b");
        hand.act(Deed::Drop(0));
        hand.key("Backspace");
        assert_eq!(hand.all(), "a");
    }
}

#[test]
fn tags_are_saved_and_loaded() {
    let hand = Hand::new(&[], |p| {
        p.value = Some(["a, b", "c"].into());
        p.remember = Some("skills".into());
    });
    let text = hand.kit.save(&hand.mind, &hand.now);
    assert_eq!((hand.kit.remember().as_deref(), hand.kit.load(&mut Mind::default(), &text)), (Some("skills"), hand.now.clone()));
}

#[test]
fn pages_are_sound() {
    let plain = page(|| tags!("Skills", value: ["rust", "wasm"], name: "skills", max: 3, hint: "Up to three"));
    assert!(plain.contains("value=\"rust,wasm\"") && plain.contains("2/3") && plain.contains("Remove rust") && !plain.contains("role=\"combobox\""));
    let rich = page(|| tags!("Team", kind: "email", value: ["ana@mail.com", "bad"], suggest: [("bo@mail.com", "Bo")], loose, faces, sortable, editable, clear, copy, sorts, undo, each, required, name: "to", action: "Invite", act: |_| {}, neon, violet, solid));
    assert!(rich.contains("1 tag to fix") && rich.contains("role=\"combobox\"") && rich.contains("data-chip=\"solid\"") && rich.matches("name=\"to\"").count() == 2);
    page(|| tags!("Labels", place: "rows", value: ["bug", "help"], tones: ["bug:red"], badges: ["bug:12"], fixed: "bug", sortable, shown: 1, quick: ["docs"], icon: icons::tag(), prefix: "Add", suffix: "tags", animate: "flip"));
    page(|| tags!("Kept", value: ["a"], lock: "Only the owner can change this", pending: ["a"], wrong: ["a:No such name"], optional, counter));
    page(|| tags!("Colors", kind: "color", value: ["tomato", "#22c55e"], place: "below", loading: true, suggest: ["red"], only, empty: "Nothing here", aurora, clay, glow, raised, crystal));
    let error = page(|| tags!("Skills", error: Some("Add one")));
    assert!(error.contains("aria-invalid=\"true\"") && error.contains("Add one"));
}
