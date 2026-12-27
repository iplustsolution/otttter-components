#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::Cell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::entry::teller;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::sect::{runner, Run};
use otttter_components::kit::sure::live::{matched, Deed, Done, Form, Gate, Hushed, Kit, Mood, Phase, Poke};
use otttter_components::kit::sure::words::{Kind, Level, Voice, Word, KINDS, NAMES, TONGUES};
use otttter_components::kit::tick::sure_css::fill;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        assert!(!css.contains("LOCK"));
    }
    page
}

#[derive(Clone, Default)]
struct Tally {
    yes: Rc<Cell<u32>>,
    no: Rc<Cell<u32>>,
    why: Rc<std::cell::RefCell<Vec<String>>>,
    secret: Rc<std::cell::RefCell<Vec<String>>>,
}

fn add(to: &Rc<Cell<u32>>) -> Run {
    let to = Rc::clone(to);
    runner(move || to.set(to.get() + 1))
}

struct Hand {
    kit: Kit,
    mood: Mood,
    now: f64,
    tally: Tally,
    later: Vec<(f64, Deed)>,
    focus: Option<String>,
}

impl Hand {
    fn new(set: impl FnOnce(&mut Kit)) -> Hand {
        let tally = Tally::default();
        let (why, secret) = (Rc::clone(&tally.why), Rc::clone(&tally.secret));
        let mut kit = Kit {
            id: "q".into(),
            first: "q-no".into(),
            back: Some("q-trigger".into()),
            level: Level::Danger,
            onyes: vec![add(&tally.yes)],
            onno: Some(add(&tally.no)),
            onclose: Some(teller(move |text: String| why.borrow_mut().push(text))),
            onsecret: Some(teller(move |text: String| secret.borrow_mut().push(text))),
            ..Kit::default()
        };
        set(&mut kit);
        let mut hand = Hand { kit, mood: Mood::default(), now: 1_000.0, tally, later: Vec::new(), focus: None };
        hand.act(Deed::Wake(None), Poke::default());
        hand
    }

    fn act(&mut self, deed: Deed, poke: Poke) {
        let done: Done = self.kit.act(&mut self.mood, &deed, &Poke { now: self.now, ..poke });
        done.calls.iter().for_each(|call| call());
        if done.focus.is_some() {
            self.focus = done.focus;
        }
        self.later.extend(done.later.into_iter().map(|(wait, deed)| (self.now + f64::from(wait), deed)));
    }

    fn tap(&mut self, deed: Deed) {
        self.act(deed, Poke::default());
    }

    fn key(&mut self, deed: Deed, key: &str) {
        self.act(deed, Poke { key: key.into(), ..Poke::default() });
    }

    fn write(&mut self, deed: Deed, value: &str) {
        self.act(deed, Poke { value: value.into(), ..Poke::default() });
    }

    fn by_hand(&mut self, text: &str) {
        let mut so_far = String::new();
        for letter in text.chars() {
            so_far.push(letter);
            self.write(Deed::Type, &so_far);
        }
    }

    fn wait(&mut self, milliseconds: f64) {
        let end = self.now + milliseconds;
        loop {
            self.later.sort_by(|one, two| one.0.total_cmp(&two.0));
            if !matches!(self.later.first(), Some((at, _)) if *at <= end) {
                break;
            }
            let (at, deed) = self.later.remove(0);
            self.now = self.now.max(at);
            self.tap(deed);
        }
        self.now = end;
    }

    fn open(mut self) -> Hand {
        self.tap(Deed::Shown);
        self.wait(400.0);
        self
    }

    fn counts(&self) -> (u32, u32) {
        (self.tally.yes.get(), self.tally.no.get())
    }

    fn whys(&self) -> String {
        self.tally.why.borrow().join(" ")
    }
}

#[test]
fn a_click_right_after_opening_answers_nothing() {
    let mut hand = Hand::new(|_| {});
    hand.tap(Deed::Shown);
    hand.wait(150.0);
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (0, 0));
    assert!(hand.mood.open);
    hand.wait(300.0);
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (1, 0));
    assert!(!hand.mood.open);
}

#[test]
fn one_opening_gives_one_answer() {
    let mut hand = Hand::new(|_| {}).open();
    hand.tap(Deed::Yes);
    hand.tap(Deed::Yes);
    hand.tap(Deed::No("no"));
    hand.wait(1_000.0);
    assert_eq!(hand.counts(), (1, 0));
    assert_eq!(hand.whys(), "yes");
    assert_eq!(hand.focus.as_deref(), Some("q-trigger"));
}

#[test]
fn every_way_out_is_a_no_and_is_named() {
    for why in ["no", "closed", "outside"] {
        let mut hand = Hand::new(|_| {}).open();
        hand.tap(Deed::No(why));
        assert_eq!((hand.counts(), hand.whys().as_str()), ((0, 1), why));
    }
    let mut hand = Hand::new(|_| {}).open();
    hand.key(Deed::Key, "Escape");
    hand.tap(Deed::Toggle);
    assert_eq!((hand.counts(), hand.whys().as_str()), ((0, 1), "escape"));
    let mut hand = Hand::new(|kit| kit.form = Form::Bound);
    hand.tap(Deed::Opened(true));
    hand.key(Deed::YesKey, "Escape");
    assert_eq!((hand.counts(), hand.whys().as_str()), ((0, 1), "escape"));
}

#[test]
fn a_persistent_one_only_nudges() {
    let mut hand = Hand::new(|kit| kit.locked = true).open();
    hand.key(Deed::Key, "Escape");
    hand.tap(Deed::Nudge);
    assert!(hand.mood.open);
    assert_eq!((hand.mood.nudges, hand.counts()), (2, (0, 0)));
}

#[test]
fn enter_never_confirms_a_critical_one() {
    let mut hand = Hand::new(|kit| kit.level = Level::Critical).open();
    hand.key(Deed::YesKey, "Enter");
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (0, 0));
    assert!(hand.mood.why.is_some());
    hand.key(Deed::YesUp, "Enter");
    hand.key(Deed::YesKey, " ");
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (1, 0));
}

#[test]
fn a_key_held_down_never_confirms() {
    let mut hand = Hand::new(|_| {}).open();
    hand.act(Deed::YesKey, Poke { key: "Enter".into(), repeat: true, ..Poke::default() });
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (0, 0));
}

#[test]
fn the_word_must_be_typed_by_hand() {
    let mut hand = Hand::new(|kit| kit.phrase = Some("acme-prod".into())).open();
    hand.write(Deed::Type, "acme-prod");
    assert_eq!((hand.mood.typed.as_str(), hand.mood.refill), ("", 1));
    hand.tap(Deed::Paste);
    hand.write(Deed::Type, "acme-prod");
    assert_eq!(hand.mood.typed, "");
    hand.by_hand("acme-pro");
    hand.key(Deed::Enter, "Enter");
    assert_eq!(hand.counts(), (0, 0));
    assert_eq!(hand.kit.gate(&hand.mood), Some(Gate::Phrase));
    hand.by_hand("acme-prod");
    hand.key(Deed::Enter, "Enter");
    assert_eq!(hand.counts(), (1, 0));
}

#[test]
fn capitals_count_unless_it_is_loose() {
    assert_eq!((matched("RESET", "res", false), matched("RESET", "res", true), matched("ÄÖ", "äö", true)), (0, 3, 2));
    let mut hand = Hand::new(|kit| (kit.phrase, kit.paste, kit.loose) = (Some("RESET".into()), true, true)).open();
    hand.tap(Deed::Paste);
    hand.write(Deed::Type, " reset ");
    assert_eq!(hand.kit.gate(&hand.mood), None);
}

#[test]
fn enter_in_the_field_of_a_critical_one_only_moves_the_focus() {
    let mut hand = Hand::new(|kit| (kit.level, kit.phrase) = (Level::Critical, Some("ok".into()))).open();
    hand.by_hand("ok");
    hand.key(Deed::Enter, "Enter");
    assert_eq!((hand.counts(), hand.focus.as_deref()), ((0, 0), Some("q-yes")));
}

#[test]
fn letting_go_early_confirms_nothing() {
    let mut hand = Hand::new(|kit| kit.hold = Some(1_000)).open();
    hand.tap(Deed::Press);
    hand.wait(700.0);
    hand.tap(Deed::Let);
    hand.tap(Deed::Yes);
    hand.wait(2_000.0);
    assert_eq!(hand.counts(), (0, 0));
    hand.tap(Deed::Press);
    hand.wait(400.0);
    hand.tap(Deed::Let);
    hand.tap(Deed::Press);
    hand.wait(700.0);
    assert_eq!(hand.counts(), (0, 0));
    hand.wait(400.0);
    assert_eq!(hand.counts(), (1, 0));
}

#[test]
fn a_screen_reader_can_press_twice_instead_of_holding() {
    let mut hand = Hand::new(|kit| kit.hold = Some(1_000)).open();
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (0, 0));
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (1, 0));
}

#[test]
fn a_tap_at_the_end_of_the_slider_is_not_a_slide() {
    let mut hand = Hand::new(|kit| kit.slide = true).open();
    hand.tap(Deed::Grab);
    hand.write(Deed::Slide, "100");
    hand.write(Deed::Drop, "100");
    hand.wait(50.0);
    assert_eq!((hand.counts(), hand.mood.slide, hand.mood.raw), ((0, 0), 0.0, 0.0));
    hand.tap(Deed::Grab);
    for at in ["10", "40", "80"] {
        hand.write(Deed::Slide, at);
    }
    hand.tap(Deed::Drop);
    hand.wait(50.0);
    assert_eq!((hand.counts(), hand.mood.slide), ((0, 0), 0.0));
    hand.tap(Deed::Grab);
    for at in ["10", "50", "97", "100"] {
        hand.write(Deed::Slide, at);
    }
    hand.tap(Deed::Drop);
    assert_eq!(hand.counts(), (1, 0));
}

#[test]
fn every_gate_must_be_open() {
    let mut hand = Hand::new(|kit| (kit.ticks, kit.wait, kit.approver) = (2, 3, Some("Theo Brandt".into()))).open();
    hand.tap(Deed::Yes);
    assert_eq!(hand.focus.as_deref(), Some("q-tick-0"));
    for at in [1, 0] {
        hand.act(Deed::Tick(at), Poke { checked: true, ..Poke::default() });
    }
    assert_eq!(hand.kit.gate(&hand.mood), Some(Gate::Approval));
    hand.tap(Deed::Yes);
    hand.kit.approved = true;
    assert!(matches!(hand.kit.gate(&hand.mood), Some(Gate::Wait(_))));
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (0, 0));
    hand.wait(3_200.0);
    assert_eq!(hand.kit.gate(&hand.mood), None);
    hand.tap(Deed::Yes);
    assert_eq!(hand.counts(), (1, 0));
}

#[test]
fn the_right_word_ends_the_wait_when_it_is_eager() {
    let mut hand = Hand::new(|kit| (kit.phrase, kit.wait, kit.eager) = (Some("go".into()), 60, true)).open();
    assert_eq!(hand.kit.left(&hand.mood), 60);
    hand.by_hand("go");
    assert_eq!(hand.kit.gate(&hand.mood), None);
}

#[test]
fn a_secret_is_handed_over_once_and_forgotten() {
    let mut hand = Hand::new(|kit| kit.secret = true).open();
    hand.key(Deed::Enter, "Enter");
    assert_eq!(hand.counts(), (0, 0));
    hand.write(Deed::Secret, "hunter2");
    assert!(!format!("{:?}", hand.mood).contains("hunter2"));
    let before = hand.mood.refill;
    hand.key(Deed::Enter, "Enter");
    assert_eq!(*hand.tally.secret.borrow(), ["hunter2"]);
    assert!(hand.mood.secret == Hushed::default() && hand.mood.refill > before);
    let mut hand = Hand::new(|kit| kit.secret = true).open();
    hand.write(Deed::Secret, "hunter2");
    let before = hand.mood.refill;
    hand.tap(Deed::No("no"));
    assert!(hand.mood.secret == Hushed::default() && hand.mood.refill > before);
    assert!(hand.tally.secret.borrow().is_empty());
}

#[test]
fn a_code_takes_digits_only() {
    let mut hand = Hand::new(|kit| (kit.secret, kit.digits) = (true, Some(6))).open();
    hand.write(Deed::Secret, "12a456");
    assert!(hand.mood.odd);
    hand.write(Deed::Secret, "12a4567");
    assert_eq!(hand.kit.gate(&hand.mood), Some(Gate::Secret));
    hand.write(Deed::Secret, "123 456");
    hand.key(Deed::Enter, "Enter");
    assert_eq!(*hand.tally.secret.borrow(), ["123456"]);
}

#[test]
fn work_keeps_it_open_and_a_failure_can_be_tried_again() {
    let mut hand = Hand::new(|kit| (kit.works, kit.ends) = (true, true)).open();
    hand.tap(Deed::Yes);
    hand.tap(Deed::Work(true, None));
    assert_eq!(hand.mood.phase, Phase::Busy);
    hand.key(Deed::Key, "Escape");
    hand.tap(Deed::No("no"));
    hand.tap(Deed::Yes);
    assert_eq!((hand.counts(), hand.mood.open), ((1, 0), true));
    hand.tap(Deed::Work(false, Some("No answer".into())));
    assert_eq!((hand.mood.phase, hand.focus.as_deref()), (Phase::Failed, Some("q-yes")));
    hand.tap(Deed::Yes);
    hand.tap(Deed::Work(true, None));
    hand.tap(Deed::Work(false, None));
    assert_eq!((hand.counts(), hand.mood.phase), ((2, 0), Phase::Done));
    hand.wait(1_500.0);
    assert_eq!((hand.mood.open, hand.whys().as_str()), (false, "yes"));
}

#[test]
fn time_running_out_is_a_no() {
    let mut hand = Hand::new(|kit| kit.expires = Some(3)).open();
    hand.wait(4_000.0);
    assert_eq!((hand.counts(), hand.whys().as_str()), ((0, 1), "expired"));
}

#[test]
fn undo_runs_it_only_after_the_time() {
    let set = |kit: &mut Kit| (kit.form, kit.undo) = (Form::Undo, Some(5));
    let mut hand = Hand::new(set);
    hand.tap(Deed::Go);
    hand.wait(3_000.0);
    hand.tap(Deed::Undo);
    hand.wait(9_000.0);
    assert_eq!((hand.counts(), hand.whys().as_str()), ((0, 0), "undo"));
    hand.tap(Deed::Go);
    hand.wait(4_500.0);
    assert_eq!(hand.counts(), (0, 0));
    hand.wait(1_000.0);
    hand.tap(Deed::Undo);
    assert_eq!((hand.counts(), hand.whys().as_str()), ((1, 0), "undo yes"));
}

#[test]
fn a_remembered_yes_runs_once_for_a_double_click() {
    let mut hand = Hand::new(|kit| kit.remember = Some("tidy".into())).open();
    hand.act(Deed::Again, Poke { checked: true, ..Poke::default() });
    let done = hand.kit.act(&mut hand.mood, &Deed::Yes, &Poke::default());
    assert_eq!(done.keep, Some(("tidy".into(), "yes".into())));
    assert!(hand.mood.known);
    hand.wait(500.0);
    hand.tap(Deed::Go);
    hand.tap(Deed::Go);
    assert_eq!((hand.counts(), hand.whys().as_str()), ((1, 0), "remembered"));
}

#[test]
fn a_field_keeps_its_focus_when_it_opens_for_the_first_time() {
    let mut hand = Hand::new(|kit| kit.phrase = Some("ok".into())).open();
    assert_eq!((hand.mood.turn, hand.focus.clone()), (0, None));
    hand.by_hand("o");
    hand.tap(Deed::No("no"));
    hand.wait(500.0);
    assert_eq!((hand.mood.turn, hand.mood.typed.as_str()), (1, ""));
}

#[test]
fn all_words_exist_in_all_languages() {
    for (code, words) in TONGUES {
        assert_eq!(words.split('|').count(), NAMES.len(), "{code}");
        assert!(words.split('|').all(|word| !word.trim().is_empty()), "{code}");
        let voice = Voice { lang: Some(code.into()), ..Voice::default() };
        for (word, slot) in [(Word::Type, "{word}"), (Word::Needs, "{name}"), (Word::Request, "{name}"), (Word::Asked, "{name}"), (Word::Approved, "{name}"), (Word::Wait, "{n}"), (Word::Ends, "{n}"), (Word::More, "{n}")] {
            assert!(voice.say(word).contains(slot), "{code} {slot}");
        }
        for (name, _) in KINDS {
            let said = voice.kind(Kind::named(name).unwrap(), Some("{n} & Co"), 1_284);
            assert!(![&said.title, &said.text, &said.yes, &said.no].iter().any(|text| text.is_empty() || text.contains("{name}") || text.contains('|')), "{code} {name}");
            assert!(!said.yes.contains("{n}") && !said.text.contains("{n}"));
        }
    }
    assert_eq!(Voice { lang: Some("DE-at".into()), ..Voice::default() }.code(), "de");
    assert_eq!(Voice { lang: Some("xx".into()), ..Voice::default() }.code(), "en");
}

fn seen(code: &str) -> Rgba {
    Rgba::from_hex(code).unwrap()
}

fn mixed(one: Rgba, share: f64, two: Rgba) -> Rgba {
    let (a, b) = (one.oklab(), two.oklab());
    let part = |one: f64, two: f64| one * share + two * (1.0 - share);
    let (l, x, y) = (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2));
    Rgba::from_oklch(l, x.hypot(y), y.atan2(x).to_degrees())
}

#[test]
fn every_color_can_be_read_by_day_and_by_night() {
    let mut weak: Vec<String> = Vec::new();
    for color in Color::ALL {
        let name = hue(color);
        let tone = seen(hex(name));
        let (ground, on) = fill(name);
        let mut check = |what: &str, found: f64, want: f64| {
            if found < want {
                weak.push(format!("{what} {color:?}: {found:.2}"));
            }
        };
        check("fill", seen(on).contrast(seen(ground)), 4.5);
        for (time, paper, share, end, tint) in [("day", "#ffffff", 0.74, "#1c1917", 0.10), ("night", "#211f1d", 0.62, "#ffffff", 0.19)] {
            let ink = mixed(tone, share, seen(end));
            check(&format!("{time} text"), ink.contrast(seen(paper)), 4.5);
            check(&format!("{time} sign"), ink.contrast(mixed(tone, tint, seen(paper))), 3.0);
        }
    }
    assert!(weak.is_empty(), "{}", weak.join("\n"));
}

#[test]
fn a_plain_one_needs_no_browser() {
    let page = page(|| confirm!("Delete file?", text: "Gone for good.", trigger: "Delete", yes: "Delete", onclick: || {}));
    assert!(page.contains("popovertarget=") && page.contains("command=\"show-modal\"") && page.contains("role=\"alertdialog\""));
    assert!(page.contains("closedby=\"closerequest\"") && page.contains("Gone for good."));
    assert_eq!(page.matches("autofocus").count(), 1);
    let no = page.split("<button").find(|button| button.contains("autofocus")).unwrap();
    assert!(no.contains(">Cancel<"));
    assert!(page.len() < 16_000, "{}", page.len());
}

#[test]
fn old_calls_still_work() {
    let page = page(|| {
        div![
            confirm!(title: "A", persistent, no_close, trigger: "Open", footer: close!("Later")),
            confirm!("B", trigger: btn!("Go"), amber, xl, blur, center, panel_class: "ring-4", body_class: "p-9", p!["Inside"]),
            confirm!("C", id: "mine", trigger: "Open", icon: icons::archive(), no: "Keep", yes: "Go", header_class: "gap-9", title_class: "text-xl", footer_class: "p-1", trigger_class: "underline"),
        ]
    });
    for text in ["ring-4", "p-9", "Inside", "id=\"mine\"", "gap-9", "underline", ">Keep<", ">Later<", "popover=\"manual\""] {
        assert!(page.contains(text), "{text}");
    }
}

#[test]
fn text_stays_text() {
    let page = page(|| confirm!("<b>x</b>", trigger: "Go", text: "<script>1</script>", kind: "delete", name: "<i>", lost: ["<u>"], type: "<em>", files: ["<img>|<s>"], people: ["<q> <a>"], onyes: || {}));
    for tag in ["<b>x", "<script>1", "<u>", "<em>", "<img>", "<s>", "<q>"] {
        assert!(!page.contains(tag), "{tag}");
    }
}

#[test]
fn odd_numbers_and_nothing_at_all_never_panic() {
    page(|| {
        div![
            confirm!(trigger: "Go"),
            confirm!("", card, text: "", lost: Vec::<String>::new(), changes: Vec::<(String, String, String)>::new()),
            confirm!(kind: "nothing like it", trigger: "Go", count: f64::NAN, risk: f64::INFINITY),
            confirm!(kind: "delete many", trigger: "Go", count: -4, risk: -9, more: -3, people: ["A"]),
            confirm!("Q", trigger: "Go", hold: 0, wait: -5, expires: f64::NAN, code: 99, onyes: || {}),
            confirm!("Q", trigger: "Go", type: "   ", undo: 1e30),
        ]
    });
}

#[test]
fn do_not_ask_again_is_never_offered_for_danger() {
    let page = page(|| div![confirm!("Drop it?", trigger: "Go", remember: "a"), confirm!("Read it?", ask, trigger: "Go", remember: "b")]);
    assert_eq!(page.matches("Do not ask again").count(), 1);
}

#[test]
fn arabic_runs_from_the_right() {
    let page = page(|| confirm!(kind: "delete", trigger: "Go", lang: "ar"));
    assert!(page.contains("dir=\"rtl\"") && page.contains("lang=\"ar\""));
}
