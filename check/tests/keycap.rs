#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::keycap::live::{chord_of, speed};
use otttter_components::kit::keycap::names::{coded, joined, legend, reserved, same, KeyWords, Legend};
use otttter_components::kit::keycap::{board, kit, Deed, KeyCombo, KeyHit, KeyKid, KeyRows, KeySystem, Kit, Mood};
use otttter_components::kit::tick::{Act, Deeds};
use otttter_components::kit::Keys;
use otttter_components::{icons, keyrow, keys};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

use KeySystem::{Apple, Other, Unknown};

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

fn hit(key: &str, code: &str, flags: &str) -> KeyHit {
    let has = |letter: char| flags.contains(letter);
    KeyHit { key: key.into(), code: code.into(), meta: has('m'), ctrl: has('c'), alt: has('a'), shift: has('s'), ..KeyHit::default() }
}

fn letter(key: &str) -> KeyHit {
    hit(key, &format!("Key{}", key.to_uppercase()), "")
}

struct Hand {
    kit: Kit,
    mood: Mood,
    value: String,
    waits: Vec<(u32, Deed)>,
}

impl Hand {
    fn new(p: Keys<()>, texts: &[&str]) -> Hand {
        let (kit, _) = kit(p, texts.iter().map(|text| KeyKid::Text(text.to_string())).collect(), "k");
        let mut hand = Hand { kit, mood: Mood::default(), value: String::new(), waits: Vec::new() };
        hand.go(Deed::System("macOS".into()), KeyHit::default());
        hand
    }

    fn go(&mut self, deed: Deed, hit: KeyHit) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mood, &self.value, &deed, &hit);
        if let Some(value) = deeds.value.clone() {
            self.value = value;
        }
        for call in std::mem::take(&mut deeds.calls) {
            call();
        }
        for (wait, act) in std::mem::take(&mut deeds.later) {
            if let Act::Keys(deed) = act {
                self.waits.push((wait, deed));
            }
        }
        deeds
    }

    fn key(&mut self, hit: KeyHit) {
        self.go(Deed::Heard, hit);
    }

    fn time(&mut self) {
        while !self.waits.is_empty() {
            let mut all = std::mem::take(&mut self.waits);
            all.sort_by_key(|(wait, _)| *wait);
            for (_, deed) in all {
                self.go(deed, KeyHit::default());
            }
        }
    }
}

fn runs() -> Option<Rc<dyn Fn()>> {
    Some(Rc::new(|| hear("run")))
}

fn tells(name: &'static str) -> Option<Rc<dyn Fn(String)>> {
    Some(Rc::new(move |text: String| hear(format!("{name} {text}"))))
}

fn words(all: &[&'static str]) -> Keys<()> {
    let mut p = Keys::default();
    p.look.words.extend(all.iter().copied());
    p
}

#[test]
fn reads_shortcuts() {
    let text = |from: &str| KeyCombo::read(from).text();
    assert_eq!(text("mod+shift+k"), "mod+shift+k");
    assert_eq!(text("Cmd + Option + I"), "meta+alt+i");
    assert_eq!(text("⌘+K"), "meta+k");
    assert_eq!(text("g then i"), "g i");
    assert_eq!(text("ctrl+k ctrl+s"), "ctrl+k ctrl+s");
    assert_eq!(text("esc / q"), "escape / q");
    assert_eq!(text("ctrl++"), "ctrl++");
    assert_eq!(text("+"), "plus");
    assert_eq!(text("/"), "/");
    assert_eq!(text("page up"), "pageup");
    assert_eq!(text(""), "");
    assert_eq!(text("  "), "");
    assert_eq!(text("ctrl+é"), "ctrl+é");
    for text in ["mod+shift+k", "g then i", "esc / q", "ctrl++", "arrowup"] {
        let once = KeyCombo::read(text);
        assert_eq!(KeyCombo::read(&once.text()), once, "{text}");
    }
    assert!(joined("ctrl+k") && joined("g then i") && joined("a / b") && !joined("+") && !joined("Esc") && !joined("⌘"));
    assert!(coded("esc") && coded("arrowup") && !coded("Esc") && !coded("a") && !coded("hello"));
}

#[test]
fn speaks_and_draws_by_system() {
    let keys = KeyCombo::read("mod+alt+k");
    assert_eq!(keys.spoken(Apple), "Command Option K");
    assert_eq!(keys.spoken(Other), "Control Alt K");
    assert_eq!(keys.spoken(Unknown), "Command Option K, or Control Alt K");
    assert_eq!(KeyCombo::read("g then ?").spoken(Apple), "G, then Question mark");
    assert_eq!(KeyCombo::read("mod+k").aria().as_deref(), Some("Meta+K Control+K"));
    assert_eq!(KeyCombo::read("g then i").aria(), None);
    assert_eq!(legend("mod", Apple, KeyWords::Auto), Legend::Icon("command"));
    assert_eq!(legend("mod", Other, KeyWords::Auto), Legend::Text("Ctrl".into()));
    assert_eq!(legend("mod", Apple, KeyWords::Words), Legend::Text("Cmd".into()));
    assert_eq!(legend("shift", Other, KeyWords::Symbols), Legend::Icon("shift"));
    for (name, system) in [("macOS", Apple), ("MacIntel", Apple), ("iPhone", Apple), ("Windows", Other), ("Linux x86_64", Other), ("", Unknown)] {
        assert_eq!(KeySystem::read(name), system, "{name}");
    }
}

#[test]
fn matches_real_presses() {
    let is = |hit: &KeyHit, keys: &str, system| hit.is(&KeyCombo::read(keys).ways[0][0], system);
    let meta = hit("k", "KeyK", "m");
    let ctrl = hit("k", "KeyK", "c");
    assert!(is(&meta, "mod+k", Apple) && !is(&meta, "mod+k", Other) && is(&ctrl, "mod+k", Other) && !is(&ctrl, "mod+k", Apple));
    assert!(is(&meta, "mod+k", Unknown) && is(&ctrl, "mod+k", Unknown));
    assert!(!is(&meta, "k", Apple) && !is(&hit("K", "KeyK", "ms"), "mod+k", Apple) && is(&hit("K", "KeyK", "ms"), "mod+shift+k", Apple));
    assert!(is(&hit("?", "Slash", "s"), "?", Other) && is(&hit("+", "Equal", "cs"), "ctrl++", Other));
    assert!(is(&hit("˚", "KeyK", "ma"), "mod+alt+k", Apple) && is(&hit("л", "KeyK", "c"), "ctrl+k", Other));
    assert!(is(&hit("z", "KeyY", "c"), "ctrl+z", Other) && !is(&hit("z", "KeyY", "c"), "ctrl+y", Other));
    assert!(is(&hit("Shift", "ShiftLeft", "s"), "shift", Other) && is(&hit("ArrowUp", "ArrowUp", ""), "up", Other));
    assert_eq!(chord_of(&hit("˚", "KeyK", "mas"), Apple), ["mod", "alt", "shift", "k"]);
    assert_eq!(chord_of(&hit("?", "Slash", "s"), Apple), ["?"]);
    assert_eq!(chord_of(&hit("F", "KeyF", "cs"), Other), ["mod", "shift", "f"]);
}

#[test]
fn a_shortcut_runs_once_and_never_while_typing() {
    let mut hand = Hand::new(Keys { onpress: runs(), ..Keys::default() }, &["mod+j"]);
    hand.key(hit("j", "KeyJ", "m"));
    assert_eq!(heard(), ["run"]);
    hand.key(KeyHit { again: true, ..hit("j", "KeyJ", "m") });
    hand.key(hit("j", "KeyJ", "c"));
    hand.key(letter("j"));
    assert!(heard().is_empty());
    hand.go(Deed::Typing(true), KeyHit::default());
    hand.key(hit("j", "KeyJ", "m"));
    assert!(heard().is_empty());
    hand.go(Deed::Typing(false), KeyHit::default());
    hand.go(Deed::Click, KeyHit::default());
    hand.key(hit("j", "KeyJ", "m"));
    assert_eq!(heard(), ["run", "run"]);

    let mut open = Hand::new(Keys { onpress: runs(), ..words(&["typing"]) }, &["mod+j"]);
    open.go(Deed::Typing(true), KeyHit::default());
    open.key(hit("j", "KeyJ", "m"));
    assert_eq!(heard(), ["run"]);
    open.go(Deed::Secret(true), KeyHit::default());
    open.key(hit("j", "KeyJ", "m"));
    assert!(heard().is_empty() && open.mood.down.iter().all(|(key, _)| key != "k"));

    let mut off = Hand::new(Keys { onpress: runs(), ..words(&["disabled"]) }, &["j"]);
    off.key(letter("j"));
    off.go(Deed::Click, KeyHit::default());
    assert!(heard().is_empty());
}

#[test]
fn keys_after_each_other_run_out_of_time() {
    let mut hand = Hand::new(Keys { onpress: runs(), ..Keys::default() }, &["g then i"]);
    hand.key(letter("g"));
    assert_eq!(hand.mood.trail.len(), 1);
    hand.key(letter("i"));
    assert_eq!(heard(), ["run"]);
    hand.key(letter("g"));
    hand.time();
    assert!(hand.mood.trail.is_empty());
    hand.key(letter("i"));
    assert!(heard().is_empty());
    hand.key(letter("g"));
    hand.key(letter("g"));
    hand.key(letter("i"));
    assert_eq!(heard(), ["run"]);

    let mut either = Hand::new(Keys { onpress: runs(), ..Keys::default() }, &["esc / q"]);
    either.key(hit("Escape", "Escape", ""));
    either.key(letter("q"));
    either.key(letter("x"));
    assert_eq!(heard(), ["run", "run"]);
}

#[test]
fn a_hold_needs_its_time() {
    let mut hand = Hand::new(Keys { onpress: runs(), hold: Some(1.0.into()), ..Keys::default() }, &["x"]);
    hand.go(Deed::Click, KeyHit::default());
    hand.go(Deed::Grab, KeyHit::default());
    hand.go(Deed::Drop, KeyHit::default());
    hand.time();
    assert!(heard().is_empty());
    hand.go(Deed::Grab, KeyHit::default());
    hand.time();
    assert_eq!(heard(), ["run"]);
    hand.key(letter("x"));
    hand.time();
    assert!(heard().is_empty(), "a short tap");
    hand.key(letter("x"));
    hand.key(KeyHit { again: true, ..letter("x") });
    let full = hand.waits.iter().find(|(_, deed)| matches!(deed, Deed::Full(_))).cloned();
    hand.go(full.expect("a hold").1, KeyHit::default());
    assert_eq!(heard(), ["run"]);
}

#[test]
fn live_keys_go_down_and_up() {
    let mut hand = Hand::new(words(&["live"]), &["mod+k"]);
    hand.key(hit("Meta", "MetaLeft", "m"));
    hand.key(hit("k", "KeyK", "m"));
    assert!(hand.mood.is_down("mod") && hand.mood.is_down("k") && hand.mood.is_down("metaleft") && hand.mood.is_down("keyk"));
    hand.time();
    assert!(hand.mood.down.is_empty());
    hand.go(Deed::In, KeyHit::default());
    hand.key(letter("k"));
    hand.time();
    assert!(hand.mood.is_down("k"), "held while focused");
    hand.go(Deed::Up, letter("k"));
    assert!(!hand.mood.is_down("k"));
    hand.key(letter("k"));
    hand.go(Deed::Out, KeyHit::default());
    assert!(hand.mood.down.is_empty());
}

fn recorder(p: Keys<()>) -> Hand {
    let mut hand = Hand::new(Keys { onchange: tells("set"), ..p }, &[]);
    hand.go(Deed::Listen, KeyHit::default());
    hand
}

#[test]
fn the_recorder_sets_clears_and_warns() {
    let taken = || Some([("mod+p", "Commands")].into());
    let mut hand = recorder(Keys { taken: taken(), reset: Some("mod+k".into()), ..words(&["record"]) });
    hand.go(Deed::Record, hit("Meta", "MetaLeft", "m"));
    assert_eq!(hand.mood.held, ["mod"]);
    hand.go(Deed::Record, hit("J", "KeyJ", "ms"));
    assert_eq!((hand.value.as_str(), heard()), ("mod+shift+j", vec!["set mod+shift+j".to_string()]));

    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Record, hit("p", "KeyP", "m"));
    assert_eq!((hand.value.as_str(), hand.mood.clash.as_deref(), heard().len()), ("mod+shift+j", Some("mod+p"), 0));
    hand.go(Deed::Cancel, KeyHit::default());
    assert!(hand.mood.clash.is_none() && hand.value == "mod+shift+j");
    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Record, hit("p", "KeyP", "m"));
    hand.go(Deed::Anyway, KeyHit::default());
    assert_eq!((hand.value.as_str(), heard()), ("mod+p", vec!["set mod+p".to_string()]));

    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Record, hit("Escape", "Escape", ""));
    assert!(!hand.mood.record && hand.value == "mod+p" && heard().is_empty());
    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Leave, KeyHit::default());
    assert!(!hand.mood.record && hand.value == "mod+p");
    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Record, hit("Tab", "Tab", ""));
    assert!(hand.mood.record && hand.value == "mod+p");
    hand.go(Deed::Record, hit("Backspace", "Backspace", ""));
    assert_eq!(hand.value, "");
    hand.go(Deed::Reset, KeyHit::default());
    assert_eq!(hand.value, "mod+k");
    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Record, hit("s", "KeyS", "m"));
    assert!(hand.mood.note.is_some() && hand.value == "mod+s");
    heard();
}

#[test]
fn the_recorder_takes_steps_and_can_be_strict() {
    let mut hand = recorder(Keys { steps: Some(2.into()), ..words(&["record"]) });
    hand.go(Deed::Record, letter("g"));
    assert!(hand.mood.record);
    hand.go(Deed::Record, letter("a"));
    assert_eq!(hand.value, "g a");
    hand.go(Deed::Listen, KeyHit::default());
    hand.go(Deed::Record, letter("b"));
    hand.time();
    assert!(hand.value == "b" && !hand.mood.record);

    let mut strict = recorder(words(&["record", "strict"]));
    strict.go(Deed::Record, letter("j"));
    assert!(strict.mood.record && strict.mood.note.is_some() && strict.value.is_empty());
    strict.go(Deed::Record, hit("F5", "F5", ""));
    assert_eq!(strict.value, "f5");

    let mut off = recorder(words(&["record", "disabled"]));
    off.go(Deed::Record, letter("j"));
    assert!(!off.mood.record && off.value.is_empty());
    heard();
}

#[test]
fn knows_what_the_browser_keeps() {
    let why = |keys: &str, system| reserved(&KeyCombo::read(keys), system);
    assert!(why("mod+w", Apple).is_some_and(|text| text.contains("closes the tab")));
    assert!(why("ctrl+s", Other).is_some() && why("ctrl+s", Apple).is_none() && why("mod+j", Apple).is_none());
    assert!(same("mod+k", "meta+k", Apple) && same("shift+mod+k", "ctrl+shift+k", Other) && !same("mod+k", "ctrl+k", Apple) && !same("", "", Apple));
}

#[test]
fn practice_and_quiz_count() {
    let mut hand = Hand::new(words(&["practice"]), &["shift+f"]);
    hand.key(letter("x"));
    assert_eq!((hand.mood.flash, hand.mood.right), (Some(false), 0));
    hand.key(hit("F", "KeyF", "s"));
    assert_eq!((hand.mood.flash, hand.mood.right), (Some(true), 1));

    let mut quiz = Hand::new(Keys { quiz: Some([("Save", "mod+s"), ("Home", "g then h"), ("Help", "?")].into()), ondone: tells("done"), ..Keys::default() }, &[]);
    quiz.key(letter("x"));
    assert!(!quiz.mood.missed && quiz.mood.flash.is_none(), "asleep until it starts");
    quiz.go(Deed::Again, KeyHit::default());
    quiz.key(hit("s", "KeyS", "m"));
    quiz.time();
    assert_eq!((quiz.mood.at, quiz.mood.right), (1, 1));
    quiz.key(letter("x"));
    quiz.time();
    quiz.key(letter("g"));
    quiz.key(letter("h"));
    quiz.time();
    assert_eq!((quiz.mood.at, quiz.mood.right), (2, 1));
    quiz.go(Deed::Skip, KeyHit::default());
    assert_eq!(heard(), ["done 1"]);
    quiz.go(Deed::Again, KeyHit::default());
    assert_eq!((quiz.mood.at, quiz.mood.right, quiz.mood.system), (0, 0, Apple));
}

#[test]
fn the_typing_test_measures() {
    let mut hand = Hand::new(Keys { board: Some("60".into()), practice: Some("ab c".into()), ondone: tells("speed"), ..Keys::default() }, &[]);
    for (text, now) in [("a", 1000.0), ("ax", 1500.0), ("a", 1700.0), ("ab", 2000.0), ("ab ", 2500.0), ("ab cd", 4000.0)] {
        hand.go(Deed::Typed, KeyHit { text: text.into(), now, ..KeyHit::default() });
    }
    assert_eq!((hand.mood.slips, hand.mood.typed.as_str()), (1, "ab c"));
    assert_eq!(heard(), [format!("speed {}", speed(4, 3000.0))]);
    hand.go(Deed::Typed, KeyHit { text: "zzzz".into(), now: 9000.0, ..KeyHit::default() });
    assert_eq!(hand.mood.typed, "ab c");
    assert_eq!((speed(300, 60_000.0), speed(5, 0.0)), (60, 0));
}

#[test]
fn a_cheat_sheet_runs_and_finds() {
    let rows = || KeyRows::from(vec![
        keyrow("Inbox", "g then i").group("Go").run(|| hear("inbox")),
        keyrow("Archive", "shift+e").group("Work").run(|| hear("archive")),
        keyrow("Locked", "x").group("Work").run(|| hear("locked")).disabled(),
    ]);
    let mut hand = Hand::new(Keys { rows: Some(rows()), ..words(&["live"]) }, &[]);
    hand.key(letter("g"));
    hand.key(letter("i"));
    hand.key(hit("E", "KeyE", "s"));
    hand.key(letter("x"));
    hand.go(Deed::Choose(0), KeyHit::default());
    hand.go(Deed::Choose(2), KeyHit::default());
    hand.go(Deed::Choose(9), KeyHit::default());
    assert_eq!(heard(), ["inbox", "archive", "inbox"]);
    let found = |query: &str| rows().groups(query).iter().flat_map(|(_, list)| list.iter().map(|(at, _)| *at)).collect::<Vec<_>>();
    assert_eq!((found(""), found("arch"), found("shift e"), found("g then i"), found("work"), found("nope")), (vec![0, 1, 2], vec![1], vec![1], vec![0], vec![1, 2], vec![]));
}

#[test]
fn every_keyboard_row_has_the_same_width() {
    let letters = ["qwerty", "uk", "azerty", "qwertz", "dvorak", "colemak", "spanish", "italian", "portuguese", "swedish", "turkish", "russian", "greek"];
    for name in ["mac", "60", "65", "75", "tkl", "ansi", "iso", "numpad", "function"] {
        for set in letters {
            let plan = board::layout(name, set).expect(name);
            for (at, row) in plan.rows.iter().enumerate() {
                let wide: u32 = row.iter().map(|spots| spots[0].wide).sum();
                assert_eq!(wide, plan.units, "{name} {set} row {at}");
            }
            let mut ids: Vec<&str> = plan.spots().map(|spot| spot.id.as_str()).collect();
            let all = ids.len();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), all, "{name} {set}");
        }
    }
    assert!(board::layout("nope", "").is_none());
    let plan = board::layout("60", "qwertz").expect("60");
    assert_eq!(plan.keys('Z'), ["keyy", "shiftleft"]);
    assert_eq!((plan.typed("keyy", false), plan.typed("keyy", true), plan.typed("nope", false)), ("z".into(), "Z".into(), String::new()));
}

#[test]
fn an_on_screen_keyboard_tells_each_key() {
    let mut hand = Hand::new(Keys { board: Some("60".into()), onkey: tells("key"), ..Keys::default() }, &[]);
    hand.go(Deed::Tap("keya".into()), KeyHit::default());
    hand.go(Deed::Tap("enter".into()), KeyHit::default());
    hand.key(hit("B", "KeyB", "s"));
    assert_eq!(heard(), ["key a", "key enter", "key B"]);
}

#[test]
fn plain_keys_stay_plain() {
    let html = page(|| div![keys!("⌘", "K"), keys!("Ctrl", "Shift", "P", plus), keys!("A", xs, soft, primary, key_class: "min-w-9", class: "gap-2", id: "one")]);
    assert!(!html.contains("<style") && !html.contains("ot-kc") && !html.contains("<span class=\"sr-only\""));
    assert_eq!(html.matches("<kbd").count(), 9);
    assert!(html.contains(">⌘</kbd>") && html.contains(">Ctrl</kbd>") && html.contains("min-w-9") && html.contains("id=\"one\""));
}

#[test]
fn every_kind_draws_right() {
    for view in [
        (|| div![keys!("mod+shift+k"), keys!("g then i", mac), keys!("esc / q", neon, violet), keys!("shift", wide, bump), keys!("1", top: "!")]) as fn() -> Node,
        || div![keys!("A", mech, giant, press, rgb), keys!("space", clay, rose), keys!("tab", typewriter), keys!("fn", metal), keys!("K", pudding), keys!("~", terminal), keys!("enter", crystal)],
        || p!["Press ", keys!("mod+k", inline), " or ", keys!("x", minimal), "."],
        || div![keys!("mod+k", label: "Search", hint: "Everywhere", tip: "Opens the search", side: "right", hover), keys!("mod+k", system: "windows", words), keys!("ctrl+k", colors: [("ctrl", "sky")], width: 3)],
        || div![keys!("mod+j", onpress: || {}), keys!("x", onpress: || {}, hold: 1, label: "Delete"), keys!("g then i", live), keys!("shift+f", practice)],
        || div![keys!(record, value: "mod+k", label: "Search", reset: "mod+j", taken: [("mod+p", "Print")], hint: "Any keys", name: "search"), keys!(record), keys!(record, error: "Choose one", disabled)],
        || div![keys!(rows: [("Search", "mod+k"), ("Help", "?")]), keys!(rows: [("Search", "mod+k", "Go")], search, dots, columns: 2, title: "Shortcuts", level: 2), keys!(rows: Vec::<(String, String)>::new(), empty: "None")],
        || div![keys!(rows: [keyrow("One", "a").group("Go").icon(icons::star()).hint("First").badge("New").run(|| {}), keyrow("Two", "").disabled()], live, divided)],
        || div![keys!(board: "mac", live), keys!(board: "ansi", layout: "qwertz", mech), keys!(board: "60", lit: ["mod+k"], label: "Search keys"), keys!(board: "numpad", onkey: |_key| {})],
        || div![keys!(board: "60", heat: [("e", 40), ("a", 12)]), keys!(board: "75", colors: [("Tools", "sky", "v b")], notes: [("v", "Move")]), keys!(board: "tkl", fingers, glow, violet), keys!(board: "nope")],
        || div![keys!(board: "60", practice: "Hello", title: "Type"), keys!(quiz: [("Save", "mod+s")], title: "Quiz"), keys!(board: "gamepad", lit: ["a"], notes: [("a", "Jump")]), keys!(board: "gamepad", layout: "shapes"), keys!(board: "mouse", lit: ["left"])],
    ] {
        let html = page(view);
        assert!(!html.contains("style=\"") && !html.contains("undefined"));
    }
}

#[test]
fn settings_can_be_values() {
    let html = page(|| {
        let (skin, key, off) = (String::from("mac"), String::from("mod+k"), false);
        let shortcut = state(String::from("mod+shift+p"));
        div![keys!({key.clone()}, skin: skin, disabled: off), keys!(record, bind: shortcut, label: "Palette"), keys!(value: shortcut.get()), key]
    });
    assert!(html.contains("data-skin=\"mac\"") && html.contains("value=\"Command Shift P, or Control Shift P\""));
}
