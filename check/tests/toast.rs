#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::toast::note::{ToastButton, ToastFile, ToastNote};
use otttter_components::kit::toast::paint::{blend, fill, inks, DAY, NIGHT};
use otttter_components::kit::toast::queue::{self, Sheet, Toasts, Wire};
use otttter_components::kit::toast::room::{sentence, Deed, Finger, Mode, Out, Room, Rules, Way};
use otttter_components::kit::toast::words::{Speech, ToastPairs, Word};
use otttter_components::kit::tick::color::math::{parse, Rgba};
use otttter_components::{btn, icons, toast, toaster, Color};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

type Run = Rc<dyn Fn()>;
type Ear = (String, Run, Rc<Cell<bool>>);

thread_local! {
    static STORE: RefCell<HashMap<String, (u64, String)>> = RefCell::new(HashMap::new());
    static EARS: RefCell<Vec<Ear>> = const { RefCell::new(Vec::new()) };
    static CLOCK: Cell<f64> = const { Cell::new(1_000.0) };
    static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn wire() -> Wire {
    Wire {
        read: |key, seen| {
            let others = EARS.with(|ears| ears.borrow().iter().filter(|(own, _, on)| own == key && on.get()).count() > 1);
            STORE.with(|store| store.borrow().get(key).filter(|(version, _)| *version != seen).map(|(version, text)| (*version, others, text.clone())))
        },
        write: |key, text| {
            let version = STORE.with(|store| {
                let mut store = store.borrow_mut();
                let next = store.get(key).map_or(1, |(version, _)| version + 1);
                store.insert(key.into(), (next, text.into()));
                next
            });
            let runs: Vec<Run> = EARS.with(|ears| ears.borrow().iter().filter(|(own, _, on)| own == key && on.get()).map(|(_, run, _)| Rc::clone(run)).collect());
            runs.iter().for_each(|run| run());
            version
        },
        hear: |key, run| {
            let on = Rc::new(Cell::new(true));
            EARS.with(|ears| ears.borrow_mut().push((key.into(), run, Rc::clone(&on))));
            Rc::new(move |stop| {
                if stop {
                    on.set(false);
                }
                on.get()
            })
        },
        now: || CLOCK.with(Cell::get),
    }
}

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn calls(name: &'static str) -> Toasts {
    queue::open(name, wire())
}

fn notes(name: &'static str) -> Vec<ToastNote> {
    queue::sheet(name).1.notes
}

struct Hand {
    name: &'static str,
    room: Room,
    rules: Rules,
    now: f64,
    due: Vec<(f64, Deed)>,
    raised: usize,
}

impl Hand {
    fn new(name: &'static str, rules: Rules) -> Hand {
        let mut hand = Hand { name, room: Room::default(), rules, now: 1_000.0, due: Vec::new(), raised: 0 };
        hand.sync();
        hand
    }

    fn pile(name: &'static str) -> Hand {
        Hand::new(name, Rules { max: 3, ..Rules::default() })
    }

    fn follow(&mut self, out: Out) {
        self.raised += out.raise;
        self.due.extend(out.later.into_iter().map(|(wait, deed)| (self.now + f64::from(wait), deed)));
        for (id, count) in out.count {
            queue::count(self.name, id, count);
        }
        for (id, slot, value) in out.tell {
            queue::tell(self.name, id, &slot, &value);
        }
        for (id, why) in out.shut {
            queue::shut(self.name, id, why);
        }
    }

    fn sync(&mut self) {
        let out = self.room.sync(notes(self.name), self.now, &self.rules);
        self.follow(out);
    }

    fn act(&mut self, deed: Deed, finger: &Finger) {
        let out = self.room.act(deed, finger, self.now, &self.rules);
        self.follow(out);
        self.sync();
    }

    fn deed(&mut self, deed: Deed) {
        self.act(deed, &Finger::default());
    }

    fn at(&mut self, deed: Deed, x: f64, y: f64) {
        self.act(deed, &Finger { x, y, buttons: 1, ..Finger::default() });
    }

    fn wait(&mut self, ms: f64) {
        let end = self.now + ms;
        while let Some(at) = (0..self.due.len()).filter(|at| self.due[*at].0 <= end).min_by(|one, two| self.due[*one].0.total_cmp(&self.due[*two].0)) {
            let (when, deed) = self.due.remove(at);
            self.now = self.now.max(when);
            CLOCK.with(|clock| clock.set(self.now));
            self.deed(deed);
        }
        self.now = end;
        CLOCK.with(|clock| clock.set(end));
    }

    fn say(&mut self, title: &str) -> u32 {
        calls(self.name).say(title);
        self.sync();
        self.room.here().next().map_or(0, |seat| seat.key)
    }

    fn titles(&self) -> Vec<String> {
        self.room.here().map(|seat| seat.note.title.clone()).collect()
    }
}

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

#[test]
fn a_note_survives_the_store_with_every_part() {
    let mut note = ToastNote::new("good", "Ünïcode | \u{1f600}");
    (note.id, note.turn, note.count, note.time) = (7, 2, 3, Some(0));
    (note.text, note.look) = ("Two\nlines".into(), "glass rim".into());
    (note.progress, note.steps) = (Some(42.5), Some((2, 4)));
    note.buttons = vec![ToastButton { name: "Open".into(), href: "/a?b=c".into(), undo: false }, ToastButton { name: String::new(), href: String::new(), undo: true }];
    (note.choices, note.field) = (vec!["Yes".into(), String::new()], Some(String::new()));
    note.files = vec![ToastFile::from(("a.png", "2 MB", 30)), ToastFile::from(("b.png", "", -1))];
    note.rows = vec![("From".into(), "Ada".into())];
    assert_eq!(ToastNote::read(&note.write()).as_ref(), Some(&note));
    let mut other = note.clone();
    other.id = 8;
    let sheet = Sheet { last: 9, notes: vec![note, other] };
    assert_eq!(Sheet::read(&sheet.write()), sheet);
    assert_eq!(Sheet::read(""), Sheet::default());
    assert_eq!(Sheet::read("broken").notes.len(), 0);
    let mut sly = ToastNote::new("say", "a\u{1d}b\u{1e}c\u{1f}d\u{0}e");
    sly.id = 1;
    assert_eq!(ToastNote::read(&sly.write()).map(|note| note.title), Some("abcde".into()));
}

#[test]
fn one_line_calls_fill_the_queue() {
    let queue = calls("calls");
    queue.good("Saved").text("Live now").color("violet").stamp("now");
    queue.bad("Failed").copy("E1").time(3_000);
    let all = notes("calls");
    assert_eq!(all.iter().map(|note| (note.id, note.kind.as_str(), note.title.as_str())).collect::<Vec<_>>(), [(1, "good", "Saved"), (2, "bad", "Failed")]);
    assert_eq!((all[0].text.as_str(), all[0].color.as_str(), all[1].time), ("Live now", "violet", Some(3_000)));
    assert_eq!(queue.count(), 2);
    queue.clear();
    assert_eq!(queue.count(), 0);
    assert_eq!(queue.past().iter().map(|note| note.title.as_str()).collect::<Vec<_>>(), ["Failed", "Saved"]);
    assert!(queue.recall().is_some_and(|toast| toast.open()));
    assert_eq!(notes("calls")[0].title, "Failed");
    queue.forget();
    assert!(queue.recall().is_none());
}

#[test]
fn a_loading_toast_turns_into_its_answer_in_place() {
    let load = calls("turns").busy("Sending");
    assert_eq!(notes("turns")[0].lasts(), 0);
    load.progress(40);
    load.done("Sent").text("Ada has it");
    let all = notes("turns");
    assert_eq!((all.len(), all[0].kind.as_str(), all[0].title.as_str(), all[0].progress), (1, "good", "Sent", None));
    assert!(all[0].turn > 1 && all[0].lasts() >= 4_000);
    let next = calls("turns").busy("Again");
    next.settle::<&str, &str>(Err("No network"));
    assert_eq!((notes("turns")[1].kind.as_str(), notes("turns")[1].lasts()), ("bad", 0));
    next.close();
    assert_eq!(notes("turns").len(), 1);
    next.done("Came anyway");
    let titles: Vec<String> = notes("turns").into_iter().map(|note| note.title).collect();
    assert_eq!(titles, ["Sent", "Came anyway"]);
}

#[test]
fn a_key_takes_the_place_of_the_old_one_and_closes_it() {
    let queue = calls("keys");
    let first = queue.key("net").warn("Offline");
    queue.say("Other");
    let second = queue.key("net").good("Online");
    assert_eq!(first, second);
    assert_eq!(notes("keys").iter().map(|note| note.title.as_str()).collect::<Vec<_>>(), ["Online", "Other"]);
    queue.key("nothing").close();
    assert_eq!(queue.count(), 2);
    queue.key("net").close();
    assert_eq!(notes("keys")[0].title, "Other");
    queue.close();
    assert_eq!(queue.count(), 0);
}

#[test]
fn the_same_words_are_counted_and_not_piled_up() {
    let mut hand = Hand::pile("same");
    for _ in 0..3 {
        calls("same").bad("No connection");
        hand.sync();
    }
    assert_eq!(hand.titles(), ["No connection"]);
    assert_eq!(hand.room.seats[0].note.count, 3);
    hand.say("Something else");
    calls("same").bad("No connection");
    hand.sync();
    hand.wait(400.0);
    assert_eq!(hand.titles(), ["No connection", "Something else"]);
    assert_eq!(hand.room.seats[0].note.count, 4);
}

#[test]
fn time_runs_only_while_nobody_looks() {
    let mut hand = Hand::pile("time");
    hand.say("Saved");
    hand.wait(3_000.0);
    hand.deed(Deed::Enter);
    hand.wait(60_000.0);
    assert_eq!(hand.titles(), ["Saved"]);
    hand.deed(Deed::Leave);
    hand.wait(900.0);
    assert_eq!(hand.titles(), ["Saved"]);
    hand.wait(1_200.0);
    assert!(hand.titles().is_empty());
    hand.say("Hidden");
    hand.deed(Deed::Hidden(true));
    hand.wait(60_000.0);
    hand.deed(Deed::Hidden(false));
    assert_eq!(hand.titles(), ["Hidden"]);
    hand.deed(Deed::Elsewhere(true));
    hand.wait(60_000.0);
    assert_eq!(hand.titles(), ["Hidden"]);
    hand.deed(Deed::Elsewhere(false));
    hand.wait(6_000.0);
    assert!(hand.titles().is_empty());
}

#[test]
fn a_toast_that_is_leaving_comes_back_under_the_pointer() {
    let mut hand = Hand::pile("back");
    hand.say("Wait for me");
    hand.wait(4_100.0);
    assert!(hand.titles().is_empty() && hand.room.seats.len() == 1);
    hand.deed(Deed::Enter);
    hand.wait(5_000.0);
    assert_eq!(hand.titles(), ["Wait for me"]);
    assert_eq!(notes("back").len(), 1);
}

#[test]
fn news_wait_while_somebody_points_at_the_pile() {
    let mut hand = Hand::pile("hold");
    hand.say("One");
    hand.deed(Deed::Enter);
    calls("hold").say("Two");
    calls("hold").say("Two");
    calls("hold").say("Three");
    hand.sync();
    assert_eq!((hand.titles(), hand.room.waiting.len()), (vec!["One".to_string()], 2));
    hand.deed(Deed::Leave);
    hand.wait(300.0);
    assert_eq!(hand.titles(), ["Three", "Two", "One"]);
    assert_eq!(hand.room.seats[1].note.count, 2);
}

#[test]
fn leaving_and_clicking_elsewhere_at_once_lets_the_pile_go() {
    let mut hand = Hand::pile("both");
    hand.say("One");
    let key = hand.room.seats[0].key;
    hand.deed(Deed::Enter);
    hand.deed(Deed::Focus(key));
    hand.deed(Deed::Leave);
    hand.deed(Deed::Blur);
    hand.wait(300.0);
    assert!(!hand.room.open());
    hand.say("Two");
    assert_eq!((hand.titles().len(), hand.room.waiting.len()), (2, 0));
    hand.deed(Deed::Focus(key));
    hand.deed(Deed::Blur);
    hand.deed(Deed::Enter);
    hand.deed(Deed::Leave);
    hand.wait(300.0);
    assert!(!hand.room.open());
}

#[test]
fn errors_and_questions_stay_until_they_are_closed() {
    let mut hand = Hand::pile("stay");
    calls("stay").bad("Card declined");
    calls("stay").say("Happy?").choices(["Yes", "No"], hear);
    calls("stay").say("Note").reply("Write", hear);
    hand.sync();
    hand.wait(600_000.0);
    assert_eq!(hand.titles(), ["Note", "Happy?", "Card declined"]);
    let (note, ask) = (hand.room.seats[0].key, hand.room.seats[1].key);
    hand.deed(Deed::Choose(ask, 1));
    hand.act(Deed::Type(note), &Finger { value: " Hello ".into(), ..Finger::default() });
    hand.deed(Deed::Send(note));
    hand.deed(Deed::Send(note));
    hand.wait(1_000.0);
    assert_eq!(heard(), ["No", "Hello"]);
    assert_eq!(hand.titles(), ["Card declined"]);
}

#[test]
fn undo_runs_once_and_keeps_then_from_running() {
    let mut hand = Hand::pile("undo");
    calls("undo").undo("Deleted", || hear("undo")).then(|| hear("then")).onclose(hear);
    hand.sync();
    assert_eq!(hand.room.seats[0].note.lasts(), 8_000);
    let key = hand.room.seats[0].key;
    hand.at(Deed::Grab(key, Some(0)), 10.0, 10.0);
    hand.at(Deed::Let, 10.0, 10.0);
    hand.deed(Deed::Press(key, 0));
    hand.deed(Deed::Press(key, 0));
    hand.wait(1_000.0);
    assert_eq!(heard(), ["undo", "undo"]);
    calls("undo").undo("Deleted", || hear("undo")).then(|| hear("then"));
    hand.sync();
    hand.wait(9_000.0);
    assert_eq!(heard(), ["then"]);
}

#[test]
fn a_press_works_when_the_click_is_lost_on_a_moving_card() {
    let mut hand = Hand::pile("lost");
    calls("lost").say("Moving").action("Open", || hear("open"));
    hand.sync();
    let key = hand.room.seats[0].key;
    hand.at(Deed::Grab(key, Some(0)), 10.0, 10.0);
    hand.at(Deed::Let, 11.0, 10.0);
    hand.wait(500.0);
    assert_eq!(heard(), ["open"]);
}

#[test]
fn a_try_again_button_keeps_the_card_it_changes() {
    let mut hand = Hand::pile("again");
    let load = calls("again").busy("Sending");
    load.fail("Not sent").action("Try again", move || {
        load.busy("Sending");
    });
    hand.sync();
    let key = hand.room.seats[0].key;
    hand.deed(Deed::Press(key, 0));
    hand.wait(1_000.0);
    assert_eq!((hand.titles(), hand.room.seats[0].note.kind.as_str()), (vec!["Sending".to_string()], "busy"));
}

#[test]
fn swipes_throw_far_or_fast_and_spring_back_otherwise() {
    for (x, y, wait, way) in [(60.0, 4.0, 200.0, Some(Way::Right)), (-60.0, 4.0, 200.0, Some(Way::Left)), (2.0, 60.0, 200.0, Some(Way::Down)), (20.0, 0.0, 300.0, None), (18.0, 0.0, 30.0, Some(Way::Right))] {
        let mut hand = Hand::pile("swipe");
        calls("swipe").clear();
        hand.sync();
        hand.wait(500.0);
        let key = hand.say("Card");
        hand.at(Deed::Grab(key, None), 100.0, 100.0);
        hand.wait(wait / 2.0);
        hand.at(Deed::Drag, 100.0 + x / 2.0, 100.0 + y / 2.0);
        hand.wait(wait / 2.0);
        hand.at(Deed::Drag, 100.0 + x, 100.0 + y);
        let pulled = hand.room.pull.map(|pull| pull.shift);
        assert_eq!(pulled, Some(if x.abs() > y.abs() { x } else { y }));
        if way.is_none() {
            hand.wait(200.0);
            hand.at(Deed::Drag, 100.0 + x, 100.0 + y);
        }
        hand.at(Deed::Let, 100.0 + x, 100.0 + y);
        assert_eq!(hand.room.seats[0].gone, way, "{x} {y} {wait}");
        assert_eq!(notes("swipe").len(), usize::from(way.is_none()));
    }
}

#[test]
fn pulling_inward_opens_the_pile_and_it_closes_by_itself() {
    let mut hand = Hand::pile("inward");
    hand.say("One");
    let key = hand.say("Two");
    hand.at(Deed::Grab(key, None), 100.0, 100.0);
    hand.at(Deed::Drag, 100.0, 60.0);
    assert!(hand.room.pull.is_some_and(|pull| pull.shift > -34.0));
    hand.at(Deed::Let, 100.0, 60.0);
    assert!(hand.room.open());
    hand.wait(7_100.0);
    assert!(!hand.room.open());
}

#[test]
fn keys_walk_the_pile_close_and_give_the_focus_on() {
    let mut hand = Hand::pile("focus");
    let (one, two) = (hand.say("One"), hand.say("Two"));
    let jump = hand.room.act(Deed::Hotkey, &Finger::default(), hand.now, &hand.rules);
    assert_eq!(jump.focus, Some(two));
    hand.deed(Deed::Focus(two));
    let up = hand.room.act(Deed::Key(two), &Finger { key: "ArrowUp".into(), ..Finger::default() }, hand.now, &hand.rules);
    assert_eq!(up.focus, Some(one));
    let close = hand.room.act(Deed::Key(two), &Finger { key: "Escape".into(), ..Finger::default() }, hand.now, &hand.rules);
    assert_eq!((close.focus, close.shut.as_slice()), (Some(one), [(2, "escape")].as_slice()));
    let back = hand.room.act(Deed::Hotkey, &Finger::default(), hand.now, &hand.rules);
    assert_eq!(back.blur, Some(one));
    calls("focus").clear();
    hand.sync();
    hand.wait(1_000.0);
    assert!(hand.room.act(Deed::Hotkey, &Finger::default(), hand.now, &hand.rules).recall);
}

#[test]
fn a_hundred_calls_stay_in_order_and_run_out_one_after_the_other() {
    let mut hand = Hand::pile("crowd");
    for at in 0..100 {
        calls("crowd").say(format!("Row {at}"));
    }
    hand.sync();
    assert_eq!(hand.titles().len(), 100);
    assert_eq!(hand.titles()[0], "Row 99");
    assert_eq!(hand.raised, 1);
    hand.wait(4_050.0);
    assert!(hand.titles().len() < 4);
    hand.wait(1_000.0);
    assert!(hand.titles().is_empty() && notes("crowd").is_empty());
    assert_eq!(calls("crowd").past().len(), 50);
}

#[test]
fn one_at_a_time_waits_and_an_island_lets_the_newest_in() {
    let rules = Rules { mode: Mode::One, max: 3, ..Rules::default() };
    let mut hand = Hand::new("one", rules.clone());
    let first = hand.say("One");
    calls("one").say("Two");
    calls("one").bad("Urgent");
    hand.sync();
    assert_eq!(hand.room.shown(&hand.rules), [first]);
    hand.wait(4_500.0);
    let shown = hand.room.shown(&hand.rules);
    assert_eq!(hand.room.seats.iter().find(|seat| shown.contains(&seat.key)).map(|seat| seat.note.title.as_str()), Some("Urgent"));
    let mut isle = Hand::new("isle", Rules { newest: true, top: true, ..rules });
    let music = isle.say("Music");
    calls("isle").say("Call").time(2_000);
    isle.sync();
    assert_ne!(isle.room.shown(&isle.rules), [music]);
    isle.wait(2_400.0);
    assert_eq!(isle.room.shown(&isle.rules), [music]);
}

#[test]
fn a_page_that_is_left_takes_its_buttons_but_not_its_news() {
    let queue = calls("left");
    queue.say("Deleted").action("Undo", || {}).link("Open", "/x");
    queue.busy("Loading");
    let owner = queue::homes("left");
    assert_eq!(owner.len(), 1);
    assert!(queue::alive(&owner[0]));
    queue::strip("left", &owner[0]);
    let all = notes("left");
    assert_eq!((all.len(), all[0].buttons.len(), all[0].buttons[0].href.as_str()), (1, 1, "/x"));
    assert!(queue::homes("left").is_empty());
}

#[test]
fn two_toasters_of_one_queue_wait_together() {
    calls("pair");
    queue::rest("pair", "a", true);
    queue::rest("pair", "b", true);
    queue::rest("pair", "a", true);
    assert_eq!(queue::rests("pair"), ["a", "b"]);
    queue::rest("pair", "a", false);
    assert_eq!(queue::rests("pair"), ["b"]);
}

#[test]
fn a_toast_is_said_whole_and_in_the_right_tongue() {
    let mut note = ToastNote::new("bad", "Card declined");
    (note.text, note.count) = ("Your bank said no.".into(), 2);
    assert_eq!(sentence(&note, &Speech::default()), "Error: Card declined. Your bank said no., 2 times");
    let german = Speech { lang: Some("de-AT".into()), own: ToastPairs::default() };
    assert!(sentence(&note, &german).starts_with("Fehler: "));
    assert_eq!(Speech { lang: Some("xx".into()), own: ToastPairs::from([("undo", "Put back")]) }.say(Word::Undo), "Put back");
    for lang in ["en", "de", "fr", "es", "ar"] {
        let speech = Speech { lang: Some(lang.into()), own: ToastPairs::default() };
        assert!(!speech.say(Word::Name).is_empty() && !speech.say(Word::Many).is_empty(), "{lang}");
    }
}

fn read(color: &str) -> Rgba {
    parse(color).unwrap_or_else(|| panic!("{color}"))
}

#[test]
fn every_color_can_be_read_on_every_paper() {
    let names = ["slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia", "pink", "rose", "ink"];
    let own = ["#ffee00", "#00ffcc", "oklch(62% 0.2 330)", "#111111", "#fafafa"];
    for hue in names.into_iter().chain(own) {
        for night in [false, true] {
            let paper = read(if night { NIGHT } else { DAY });
            let ink = inks(hue, night);
            let (mark, on, text) = (read(&ink.mark), read(&ink.on), read(&ink.text));
            assert!(mark.contrast(paper) >= 3.0 && on.contrast(mark) >= 3.0, "{hue} {night}: mark {} on {}", mark.contrast(paper), on.contrast(mark));
            assert!(text.contrast(paper) >= 4.5, "{hue} {night}: text {}", text.contrast(paper));
            assert!(mark.contrast(paper.mix(mark, 0.09)) >= 2.8, "{hue} {night}: soft {}", mark.contrast(paper.mix(mark, 0.09)));
            let (full, on) = fill(hue, night);
            let (full, on) = (read(&full), read(&on));
            let (black, dim) = if night { ("#fafaf9", "#b7b0a9") } else { ("#1c1917", "#5f5953") };
            let soft = paper.mix(mark, 0.09);
            let clay = if night { read("#232120").mix(full, 0.26) } else { read("#ffffff").mix(full, 0.14) };
            for (look, back, words) in [("plain", paper, read(dim)), ("soft", soft, read(black).mix(text, 0.22)), ("clay", clay, read(black).mix(clay, 0.2))] {
                assert!(words.contrast(back) >= 4.5, "{hue} {night} {look}: {}", words.contrast(back));
                assert!(text.contrast(back) >= 3.0, "{hue} {night} {look}: mark {}", text.contrast(back));
            }
            assert!(on.mix(full, 0.08).contrast(full) >= 4.5, "{hue} {night}: solid {}", on.mix(full, 0.08).contrast(full));
        }
        let bright = read(&inks(hue, true).mark);
        for paper in ["#0b0a10", "#0c0f0d", "#0a0a0a"] {
            assert!(bright.contrast(read(paper)) >= 4.5, "{hue} on {paper}: {}", bright.contrast(read(paper)));
        }
        for stop in blend(hue) {
            let (stop, white) = (read(&stop), read("#ffffff"));
            assert!(white.mix(stop, 0.06).contrast(stop) >= 4.5, "{hue}: {}", white.mix(stop, 0.06).contrast(stop));
        }
    }
}

#[test]
fn a_plain_toast_has_no_style_no_handler_and_no_id() {
    let plain = page(|| toast!("Saved", success, text: "Live now"));
    assert!(!plain.contains("<style") && !plain.contains(" id=") && !plain.contains("ot-ts"));
    assert!(plain.contains("role=\"status\"") && plain.contains("Saved") && plain.contains("Live now"));
    let loud = page(|| toast!("Failed", danger));
    assert!(loud.contains("role=\"alert\""));
    let many = page(|| div![(0..200).map(|at| toast!({format!("Toast {at}")}, solid, red)).collect::<Vec<_>>()]);
    assert_eq!(many.matches("role=\"alert\"").count(), 200);
    assert!(!many.contains("<style"));
}

#[test]
fn a_drawn_toast_brings_only_the_rules_it_needs() {
    let glass = page(|| toast!("Glass", success, glass));
    assert!(glass.contains("[data-look~=glass]") && !glass.contains("[data-look~=neon]") && !glass.contains("ot-ts-lane"));
    let more = page(|| toast!("Paid", success, amount: "$12", rows: [("From", "Ada")], steps: (2, 4), files: [("a.png", "2 MB", 64)], badge: "New", avatar: "AR", action: btn!("Open")));
    for part in ["ot-ts-amount", "ot-ts-rows", "ot-ts-steps", "ot-ts-files", "ot-ts-badge", "ot-ts-face", "ot-ts-given"] {
        assert!(more.contains(&format!("class=\"{part}")) || more.contains(&format!(" {part}\"")), "{part}");
    }
}

#[test]
fn a_solid_mark_is_cut_out_of_its_card() {
    let red = page(|| toast!("Failed", danger, solid));
    assert!(red.contains(&format!("stroke=\"{}\"", fill("red", false).0)));
    let amber = page(|| toast!("Careful", warning, solid));
    assert!(amber.contains(&format!("stroke=\"{}\"", inks("amber", true).mark)));
    assert!(page(|| toast!("Plain", solid)).contains("var(--ts-on)"));
}

#[test]
fn old_ways_of_writing_still_work() {
    let html = page(|| {
        let open = state(true);
        div![
            toast!("Saved!", success, text: "Your changes are live.", trigger: btn!("Save", primary)),
            toaster!(toast!("Copied", open: open, time: 3000), toast!("Gone", open: open, icon: icons::trash(), action: btn!("Undo", xs)), top, left),
            toaster!(inline, name: "Messages", toast!("Here", open: open, soft, color: Color::Info)),
        ]
    });
    assert!(html.contains("popover") && html.contains("Copied") && html.contains("Messages") && html.contains("Undo"));
}

#[test]
fn a_closed_toast_is_in_the_page_but_hidden() {
    let shown = |on: bool| otttter_reactivity::Scope::new().render(move || toast!("Gone", open: state(on))).to_string();
    let hides = |html: String| {
        let page = Page::parse(&html);
        let found = page.all().any(|(_, element)| element.attr("role") == Some("status") && element.has("hidden"));
        found
    };
    assert!(hides(shown(false)) && !hides(shown(true)));
}

#[test]
fn a_toaster_draws_an_empty_deck_first() {
    let html = page(|| toaster!(top, center, max: 4, name: "News"));
    assert!(html.contains("aria-label=\"News\"") && html.contains("popover=\"manual\"") && html.contains("data-y=\"top\"") && html.contains("data-x=\"center\""));
    assert!(html.contains("aria-live=\"polite\"") && html.contains("aria-live=\"assertive\""));
    let stage = page(|| toaster!(framed, quiet, height: 200, queue: "stage"));
    assert!(stage.contains("height:200px") && !stage.contains("aria-live=") && !stage.contains("popover=\""));
}
