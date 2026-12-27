#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::inbox::item::{named, pieces, sound, InboxPrefs, Past, When, KINDS};
use otttter_components::kit::inbox::room::{changed, later, prefer, spot, Bells, Bulk, Deed, Finger, Out, Room, Rules, Sheet, Tale, DAY};
use otttter_components::kit::inbox::shift;
use otttter_components::kit::inbox::words::{Speech, NAMES, TONGUES};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const NOON: f64 = 1_765_454_400_000.0;
const MINUTE: f64 = 60_000.0;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

struct Hand {
    rules: Rules,
    room: Room,
    rows: Vec<InboxRow>,
    now: f64,
    tales: Vec<Tale>,
}

impl Hand {
    fn new(rows: Vec<InboxRow>) -> Hand {
        let rules = Rules { uid: "o1".into(), tabs: ["all", "unread", "mentions", "snoozed", "archived"].map(String::from).to_vec(), ..Rules::default() };
        let mut hand = Hand { rules, room: Room::default(), rows: named(rows), now: NOON, tales: Vec::new() };
        hand.act(Deed::Tick);
        hand.act(Deed::Sync);
        hand
    }

    fn with(&mut self, deed: Deed, finger: Finger) -> Out {
        let mut out = Out::default();
        self.rules.act(&mut self.room, &mut self.rows, deed, &Finger { now: self.now, ..finger }, &mut out);
        self.tales.extend(out.tales.iter().cloned());
        out
    }

    fn act(&mut self, deed: Deed) -> Out {
        self.with(deed, Finger::default())
    }

    fn key(&mut self, id: &str, key: &str) -> Out {
        self.with(Deed::Key(id.into()), Finger { key: key.into(), ..Finger::default() })
    }

    fn pass(&mut self, minutes: f64) {
        self.now += minutes * MINUTE;
        self.act(Deed::Tick);
    }

    fn shown(&self) -> Vec<String> {
        self.rules.board(&self.room, &self.rows).into_iter().flat_map(|(_, list)| list).filter(|row| !self.room.leaving.iter().any(|(id, ..)| *id == row.id)).map(|row| row.id.clone()).collect()
    }

    fn unread(&self) -> usize {
        self.rules.unread(&self.room, &self.rows)
    }
}

fn three() -> Vec<InboxRow> {
    vec![
        inboxrow("mentioned you in **Plan**").id("a").from("Mira Holt").kind("mention").ago(4).unread().reply(),
        inboxrow("invited you").id("b").from("Jonas Weber").kind("invite").ago(30).unread().acts([inboxact("Accept").done("Accepted"), inboxact("Leave").danger().done("Left")]),
        inboxrow("Backup finished").id("c").kind("system").ago(1500),
    ]
}

#[test]
fn bold_words_are_found_and_nothing_is_lost() {
    assert_eq!(pieces("in **Plan** now"), [(false, "in "), (true, "Plan"), (false, " now")]);
    assert_eq!(pieces("**all**"), [(true, "all")]);
    assert_eq!(pieces("2 ** 3"), [(false, "2 ** 3")]);
    assert_eq!(pieces("**a** and **b"), [(true, "a"), (false, " and **b")]);
    assert_eq!(pieces(""), [(false, "")]);
}

#[test]
fn bad_addresses_are_dropped() {
    for bad in ["javascript:alert(1)", " JavaScript:alert(1)", "java\tscript:alert(1)", "data:text/html,x", "vbscript:x", "?a=\u{1}"] {
        assert_eq!(sound(bad), None, "{bad:?}");
        assert_eq!(inboxrow("x").href(bad).href, None);
        assert_eq!(inboxact("x").href(bad).href, None);
        assert_eq!(inboxrow("x").image(bad).image, None);
        assert_eq!(inboxrow("x").avatar(bad).avatar, None);
    }
    for good in ["/plan", "https://example.com/a?b=1", "#top", "?tab=2"] {
        assert_eq!(sound(good).as_deref(), Some(good));
    }
}

#[test]
fn equal_rows_get_names_of_their_own() {
    let rows = named(vec![inboxrow("Same"), inboxrow("Same"), inboxrow("Same").id("x"), inboxrow("Other").id("x")]);
    let names: HashSet<&String> = rows.iter().map(|row| &row.id).collect();
    assert_eq!(names.len(), 4);
    assert_eq!(rows[3].id, "x-2");
}

#[test]
fn new_rows_from_the_app_keep_what_the_visitor_did() {
    let first = Past::default().settle(named(three()));
    let mut now = first.now.to_vec();
    now[0].unread = false;
    let mine = Past { now: Rc::new(now), ..first };
    let mut given = three();
    given.insert(0, inboxrow("New").id("n").unread());
    let next = mine.clone().settle(named(given));
    assert_eq!(next.now.len(), 4);
    assert!(!next.now[1].unread);
    let mut edited = three();
    edited[0].title = "changed".into();
    assert!(mine.settle(named(edited)).now[0].unread);
}

#[test]
fn reading_does_not_move_the_row_away() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Tab(1));
    assert_eq!(hand.shown(), ["a", "b"]);
    hand.act(Deed::Open("a".into()));
    assert_eq!(hand.shown(), ["a", "b"]);
    assert_eq!(hand.unread(), 1);
    assert_eq!(hand.tales, [Tale::Read(vec!["a".into()], true), Tale::Open("a".into())]);
    hand.act(Deed::Tab(0));
    hand.act(Deed::Tab(1));
    assert_eq!(hand.shown(), ["b"]);
}

#[test]
fn archive_is_told_at_once_and_undone() {
    let mut hand = Hand::new(three());
    let out = hand.act(Deed::Archive("a".into()));
    assert_eq!(out.focus, Some(spot("o1", "b")));
    assert_eq!(hand.shown(), ["b", "c"]);
    assert_eq!(hand.tales, [Tale::Archive(vec!["a".into()])]);
    let out = hand.act(Deed::Undo);
    assert_eq!(out.focus, Some(spot("o1", "a")));
    assert_eq!(hand.shown(), ["a", "b", "c"]);
    assert_eq!(hand.unread(), 2);
    assert_eq!(hand.tales.last(), Some(&Tale::Undo(vec!["a".into()])));
}

#[test]
fn delete_is_told_only_when_undo_is_over() {
    let mut hand = Hand::new(three());
    let out = hand.act(Deed::Delete("a".into()));
    assert!(hand.tales.is_empty());
    let forget = out.later.iter().find(|(_, deed)| matches!(deed, Deed::Forget(_))).cloned().expect("a clock");
    assert_eq!(forget.0, 8_000);
    hand.act(Deed::Rest(true));
    let again = hand.act(forget.1.clone());
    assert!(hand.tales.is_empty() && again.later.len() == 1);
    hand.act(Deed::Rest(false));
    hand.act(forget.1.clone());
    assert_eq!(hand.tales, [Tale::Delete(vec!["a".into()])]);
    assert_eq!(hand.rows.len(), 2);
    hand.act(forget.1);
    assert_eq!(hand.tales.len(), 1);
    hand.act(Deed::Delete("b".into()));
    hand.act(Deed::Undo);
    hand.act(Deed::Hidden(true));
    assert_eq!(hand.tales, [Tale::Delete(vec!["a".into()]), Tale::Undo(vec!["b".into()])]);
}

#[test]
fn a_second_deed_settles_the_first_delete() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Delete("a".into()));
    hand.act(Deed::Delete("a".into()));
    hand.act(Deed::Archive("c".into()));
    assert_eq!(hand.tales, [Tale::Delete(vec!["a".into()]), Tale::Archive(vec!["c".into()])]);
}

#[test]
fn a_double_click_is_one_answer_and_danger_asks_again() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Act("b".into(), 1));
    assert!(hand.tales.is_empty() && hand.room.armed.is_some());
    hand.now += 90.0;
    hand.act(Deed::Act("b".into(), 1));
    assert!(hand.tales.is_empty());
    hand.now += 3_500.0;
    hand.act(Deed::Disarm);
    assert!(hand.room.armed.is_none());
    hand.act(Deed::Act("b".into(), 0));
    hand.now += 80.0;
    hand.act(Deed::Act("b".into(), 0));
    hand.act(Deed::Act("b".into(), 1));
    assert_eq!(hand.tales, [Tale::Act("b".into(), "Accept".into())]);
    assert_eq!(hand.rows[1].answer.as_deref(), Some("Accepted"));
    hand.act(Deed::Act("nobody".into(), 7));
    hand.act(Deed::Act("a".into(), 7));
}

#[test]
fn danger_goes_through_on_a_calm_second_press() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Act("b".into(), 1));
    hand.now += 700.0;
    hand.act(Deed::Act("b".into(), 1));
    assert_eq!(hand.tales, [Tale::Act("b".into(), "Leave".into())]);
}

#[test]
fn replies_are_trimmed_limited_and_never_empty() {
    let mut hand = Hand::new(three());
    assert_eq!(hand.act(Deed::Reply("a".into())).focus.as_deref(), Some("o1-write"));
    hand.with(Deed::Write, Finger { value: "   ".into(), ..Finger::default() });
    hand.act(Deed::Send("a".into()));
    assert!(hand.tales.is_empty());
    hand.with(Deed::Write, Finger { value: format!(" {} ", "é".repeat(9_000)), ..Finger::default() });
    hand.with(Deed::WriteKey("a".into()), Finger { key: "Enter".into(), ..Finger::default() });
    assert!(hand.tales.is_empty());
    hand.with(Deed::WriteKey("a".into()), Finger { key: "Enter".into(), command: true, ..Finger::default() });
    let Some(Tale::Reply(_, text)) = hand.tales.first() else { panic!("no reply") };
    assert_eq!(text.chars().count(), 3_999);
    assert_eq!(hand.rows[0].answer.as_deref(), Some("You replied"));
}

#[test]
fn snoozed_rows_sleep_and_come_back() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Menu("a".into(), Sheet::Snooze));
    assert_eq!(hand.act(Deed::Snooze(0)).focus, Some(spot("o1", "b")));
    let Some(Tale::Snooze(_, until)) = hand.tales.first().cloned() else { panic!("not told") };
    assert_eq!(until, NOON + 60.0 * MINUTE);
    assert_eq!(hand.shown(), ["b", "c"]);
    hand.act(Deed::Tab(3));
    hand.act(Deed::Gone(hand.room.leaving[0].2));
    assert_eq!(hand.shown(), ["a"]);
    hand.act(Deed::Tab(0));
    let ring = hand.room.ring;
    hand.pass(60.2);
    assert_eq!(hand.room.ring, ring + 1);
    assert!(hand.shown().contains(&"a".to_string()));
    assert_eq!(hand.room.age(&hand.rows[0], &Speech::default()), "now");
}

#[test]
fn snooze_times_are_in_the_future_every_hour_of_a_week() {
    let mut room = Room { shift: 2.0 * 60.0 * MINUTE, ..Room::default() };
    for hour in 0..170 {
        room.now = NOON + f64::from(hour) * 60.0 * MINUTE;
        let times = room.sleeps_until();
        assert!(times.len() >= 2);
        for (name, until) in times {
            assert!(until > room.now, "{name} at hour {hour}");
            assert!(until - room.now < 8.0 * DAY);
        }
    }
}

#[test]
fn ages_grow_and_late_rows_start_at_their_own_time() {
    let mut hand = Hand::new(three());
    let speech = Speech::default();
    hand.pass(10.0);
    assert_eq!(hand.room.age(&hand.rows[0], &speech), "14m");
    hand.rows.insert(0, inboxrow("Fresh").id("n").ago(0).unread());
    hand.act(Deed::Sync);
    assert_eq!(hand.room.age(&hand.rows[0], &speech), "now");
    hand.pass(3.0);
    assert_eq!(hand.room.age(&hand.rows[0], &speech), "3m");
    assert_eq!(hand.room.age(&inboxrow("x").time("last May"), &speech), "last May");
    assert_eq!(hand.room.age(&inboxrow("x").at(NOON - 9.0 * DAY), &speech), "2 Dec");
    assert!(!hand.room.age(&inboxrow("x").at(f64::NAN), &speech).is_empty());
    assert_eq!(inboxrow("x").ago(-5).when, When::Ago(0.0));
}

#[test]
fn new_ones_wait_behind_a_pill_while_one_reads() {
    let mut hand = Hand::new(three());
    hand.with(Deed::Scroll, Finger { scroll: 200.0, ..Finger::default() });
    hand.rows.insert(0, inboxrow("Fresh").id("n").unread());
    hand.act(Deed::Sync);
    assert_eq!(hand.room.held, ["n"]);
    assert!(!hand.shown().contains(&"n".to_string()));
    assert_eq!(hand.unread(), 3);
    assert_eq!(hand.act(Deed::Admit).focus.as_deref(), Some("o1-list"));
    assert!(hand.shown().contains(&"n".to_string()));
    hand.act(Deed::Say);
    assert_eq!(hand.room.said.1, "1 new");
}

#[test]
fn quiet_hours_and_pause_keep_the_bell_still() {
    let mut hand = Hand::new(three());
    hand.rules.quiet = Some((11 * 60, 13 * 60));
    hand.room.prefs.sound = true;
    hand.rows.push(inboxrow("One").id("1").unread());
    assert!(!hand.act(Deed::Sync).sound);
    assert_eq!(hand.room.ring, 0);
    hand.rules.quiet = Some((22 * 60, 7 * 60));
    hand.rows.push(inboxrow("Two").id("2").unread());
    assert!(hand.act(Deed::Sync).sound);
    hand.act(Deed::Pause);
    assert!(hand.room.paused());
    hand.rows.push(inboxrow("Three").id("3").unread());
    assert!(!hand.act(Deed::Sync).sound);
    assert_eq!(hand.room.ring, 1);
}

#[test]
fn older_rows_do_not_ring() {
    let mut hand = Hand::new(three());
    hand.rules.more = true;
    hand.act(Deed::More);
    hand.rows.push(inboxrow("Old").id("old").ago(9_000).unread());
    hand.act(Deed::Sync);
    assert_eq!(hand.room.ring, 0);
    hand.rules.busy = true;
    hand.tales.clear();
    hand.act(Deed::More);
    assert!(hand.tales.is_empty());
}

#[test]
fn keys_do_what_the_hints_say() {
    let mut hand = Hand::new(three());
    assert_eq!(hand.key("a", "j").focus, Some(spot("o1", "b")));
    assert_eq!(hand.key("b", "K").focus, Some(spot("o1", "a")));
    assert_eq!(hand.key("a", "End").focus, Some(spot("o1", "c")));
    assert_eq!(hand.key("c", "j").focus, Some(spot("o1", "c")));
    hand.key("a", "u");
    assert!(!hand.rows[0].unread);
    hand.key("a", "E");
    assert!(hand.rows[0].archived);
    hand.key("b", "z");
    assert!(!hand.rows[0].archived);
    let before = hand.rows.clone();
    hand.with(Deed::Key("a".into()), Finger { key: "e".into(), command: true, ..Finger::default() });
    hand.key("a", "q");
    hand.key("gone", "e");
    assert_eq!(hand.rows, before);
    assert!(hand.key("a", "Escape").shut);
}

#[test]
fn the_next_row_is_never_inside_the_one_that_leaves() {
    let mut hand = Hand::new(vec![inboxrow("Bundle").id("a").inside([inboxrow("in").id("a1").unread(), inboxrow("in").id("a2").unread()]).unread(), inboxrow("Next").id("b")]);
    hand.act(Deed::Fold("a".into()));
    assert_eq!(hand.key("a", "j").focus, Some(spot("o1", "a1")));
    hand.act(Deed::Read("a1".into()));
    assert!(hand.rows[0].unread);
    hand.act(Deed::Read("a2".into()));
    assert!(!hand.rows[0].unread);
    assert_eq!(hand.act(Deed::Archive("a".into())).focus, Some(spot("o1", "b")));
    assert_eq!(hand.act(Deed::Archive("b".into())).focus.as_deref(), Some("o1-list"));
}

#[test]
fn many_are_done_at_once() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Pick("a".into()));
    hand.act(Deed::Pick("c".into()));
    hand.act(Deed::Bulk(Bulk::Archive));
    assert_eq!(hand.shown(), ["b"]);
    assert!(hand.room.picked.is_empty());
    hand.act(Deed::Undo);
    assert_eq!(hand.shown().len(), 3);
    hand.act(Deed::ReadAll);
    assert_eq!(hand.unread(), 0);
    hand.act(Deed::ArchiveRead);
    assert_eq!(hand.shown().len(), 3);
    hand.now += 1_000.0;
    hand.act(Deed::ArchiveRead);
    assert_eq!(hand.shown(), ["b"]);
}

#[test]
fn a_swipe_needs_a_finger_and_a_way() {
    let mut hand = Hand::new(three());
    let at = |x: f64, y: f64, touch: bool| Finger { x, y, touch, ..Finger::default() };
    hand.with(Deed::Grab("a".into()), at(200.0, 10.0, false));
    assert!(hand.room.pull.is_none());
    hand.with(Deed::Grab("a".into()), at(200.0, 10.0, true));
    hand.with(Deed::Drag, at(198.0, 40.0, true));
    assert!(hand.room.pull.is_none());
    hand.with(Deed::Grab("a".into()), at(200.0, 10.0, true));
    hand.with(Deed::Drag, at(170.0, 12.0, true));
    hand.now += 900.0;
    hand.act(Deed::Let);
    assert!(!hand.rows[0].archived);
    hand.with(Deed::Grab("a".into()), at(200.0, 10.0, true));
    hand.with(Deed::Drag, at(100.0, 12.0, true));
    hand.now += 900.0;
    hand.act(Deed::Let);
    assert!(hand.rows[0].archived);
}

#[test]
fn the_sheet_follows_the_finger_down_and_closes() {
    let mut hand = Hand::new(three());
    let at = |y: f64| Finger { y, touch: true, ..Finger::default() };
    hand.with(Deed::Hold, at(10.0));
    hand.with(Deed::Slide, at(-50.0));
    assert_eq!(hand.room.slide.map(|(_, by, _)| by), Some(0.0));
    hand.with(Deed::Slide, at(50.0));
    hand.now += 900.0;
    assert_eq!(hand.act(Deed::Drop).click, None);
    hand.with(Deed::Hold, at(10.0));
    hand.with(Deed::Slide, at(160.0));
    hand.now += 900.0;
    assert_eq!(hand.act(Deed::Drop).click.as_deref(), Some("o1-shut"));
    assert!(hand.room.slide.is_none());
    hand.with(Deed::Hold, Finger::default());
    assert!(hand.room.slide.is_none());
}

#[test]
fn muting_hides_the_kind_and_can_be_undone() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Mute("mention".into()));
    assert_eq!(hand.shown(), ["b", "c"]);
    assert_eq!(hand.unread(), 1);
    hand.act(Deed::Undo);
    assert_eq!(hand.shown().len(), 3);
    assert_eq!(hand.room.prefs, InboxPrefs::default());
}

#[test]
fn what_is_remembered_holds_no_words_and_reads_back() {
    let mut hand = Hand::new(three());
    hand.act(Deed::Open("a".into()));
    hand.act(Deed::Archive("c".into()));
    hand.act(Deed::Switch("invite".into(), "email".into()));
    let text = hand.room.save(&hand.rows, "");
    for secret in ["Mira", "Plan", "Backup", "invited"] {
        assert!(!text.contains(secret), "{text}");
    }
    let mut rows = named(three());
    let mut room = Room::default();
    room.load(&mut rows, &text);
    assert!(!rows[0].unread && rows[1].unread && rows[2].archived);
    assert!(!room.prefs.allows("invite", "email") && room.prefs.allows("invite", "app"));
    assert_eq!(room.save(&rows, &text), text);
    let mut few = named(three());
    few.truncate(1);
    assert!(room.save(&few, &text).contains("row\tc\t"));
    for broken in ["", "2\nrow", "1\nrow", "1\nset\tx\ty\tinf", "1\nrow\ta\tzz\tNaN\t", "{\"a\":1}"] {
        room.load(&mut rows, broken);
    }
}

#[test]
fn another_tab_can_also_mark_unread_and_bring_back() {
    let mut hand = Hand::new(three());
    hand.act(Deed::ReadAll);
    hand.act(Deed::Archive("a".into()));
    let mut other = Hand::new(three());
    other.act(Deed::Heard(hand.room.save(&hand.rows, "")));
    assert!(other.rows[0].archived && other.unread() == 0);
    hand.act(Deed::Undo);
    hand.act(Deed::Read("a".into()));
    hand.act(Deed::Read("b".into()));
    other.act(Deed::Heard(hand.room.save(&hand.rows, "")));
    assert_eq!(other.rows.iter().map(|row| (row.unread, row.archived)).collect::<Vec<_>>(), hand.rows.iter().map(|row| (row.unread, row.archived)).collect::<Vec<_>>());
}

#[test]
fn every_call_back_is_told_the_right_thing() {
    let heard: Rc<RefCell<Vec<String>>> = Rc::default();
    let note = |name: &'static str| {
        let heard = heard.clone();
        move |more: String| heard.borrow_mut().push(format!("{name} {more}"))
    };
    let (snoozed, set, all) = (note("snooze"), note("set"), note("change"));
    let mut hand = Hand::new(three());
    hand.rules.bells = Bells {
        snooze: Some(later(move |ids, until| snoozed(format!("{ids:?} {until}")))),
        settings: Some(prefer(move |prefs| set(prefs.off.len().to_string()))),
        change: Some(changed(move |rows| all(rows.len().to_string()))),
        ..Bells::default()
    };
    for tale in [Tale::Snooze(vec!["a".into()], 5.0), Tale::Settings, Tale::Open("a".into()), Tale::Clear] {
        hand.rules.tell(&tale, &hand.room, &hand.rows);
    }
    assert_eq!(*heard.borrow(), ["snooze [\"a\"] 5", "change 3", "set 0"]);
}

#[test]
fn five_thousand_rows_stay_quick() {
    let mut hand = Hand::new((0..5_000).map(|at| inboxrow(format!("Row {at}")).id(at).ago(at).unread()).collect());
    let start = std::time::Instant::now();
    hand.act(Deed::Archive("2500".into()));
    hand.act(Deed::ReadAll);
    hand.with(Deed::Find, Finger { value: "row 49".into(), ..Finger::default() });
    assert_eq!(hand.shown().len(), 111);
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

#[test]
fn every_language_has_every_word() {
    for (code, words) in TONGUES {
        let words: Vec<&str> = words.split('|').collect();
        assert_eq!(words.len(), NAMES.len(), "{code}");
        assert!(words.iter().all(|word| !word.trim().is_empty()), "{code}");
        let speech = Speech { lang: Some(code.into()), ..Speech::default() };
        for (name, english) in NAMES.iter().zip(TONGUES[0].1.split('|')) {
            for mark in ["{n}", "{t}", "{k}"] {
                assert_eq!(speech.say(name).contains(mark), english.contains(mark), "{code} {name} {mark}");
            }
        }
        for kind in KINDS {
            assert!(!speech.kind(kind.name).is_empty());
        }
        assert_ne!(speech.kind("other"), "other");
    }
    assert_eq!(Speech { lang: Some("xx".into()), ..Speech::default() }.say("undo"), "Undo");
    assert_eq!(Speech::default().kind("own"), "Own");
}

#[test]
fn the_clock_of_the_visitor_is_worked_out() {
    assert_eq!(shift("2025-12-11", "14:00", NOON), 2.0 * 60.0 * MINUTE);
    assert_eq!(shift("2025-12-11", "17:30", NOON), 5.5 * 60.0 * MINUTE);
    assert_eq!(shift("no", "", NOON), 0.0);
}

#[test]
fn the_plain_ones_need_nothing() {
    let html = page(|| div![
        inbox!(count: 2, notif!("Ada commented", text: "Looks great!", time: "2m ago", unread), notif!("Deploy", href: "/x"), notif!("Bad", href: "javascript:alert(1)")),
        inbox!(empty: "No news yet."),
        inbox!(count: 120, title: "Updates", read: "Clear", solid, primary),
    ]);
    assert!(!html.contains("<style"));
    assert!(!html.contains("javascript:"));
    assert!(html.contains("popovertarget") && html.contains("Notifications, 2 unread") && html.contains("99+") && html.contains("No news yet.") && html.contains("Mark all read"));
    assert!(html.contains("<b>") || html.contains("Ada commented"));
}

#[test]
fn text_is_always_text() {
    let html = page(|| div![
        inbox!(inline, items: [inboxrow("<img src=x onerror=1> **<b>x</b>**").from("<script>").text("<i>").quote("<u>").code("</style>").reply().file("<a>", "1")]),
        inbox!(inline, notif!("<svg onload=1>", from: "\"><script>", quote: "</style><script>", people: ["<b>"])),
    ]);
    for bad in ["<img src=x", "<script>", "<svg onload", "<i>", "<u>"] {
        assert!(!html.contains(bad), "{bad}");
    }
}

#[test]
fn every_form_and_state_is_sound() {
    page(|| div![
        inbox!(inline, tabs, search, filter, settings, many, priority, summary, hints, height: 500, items: [
            inboxrow("mentioned you").from("Mira Holt").kind("mention").ago(3).unread().reply(),
            inboxrow("Export").kind("export").progress(40).ago(9).unread(),
            inboxrow("liked it").kind("like").ago(20).unread().inside([inboxrow("liked it").from("A B").unread(), inboxrow("liked it").from("C D")]),
            inboxrow("shared").from("Lea").kind("file").file("a.pdf", "2 MB").image("/a.png").href("/a").ago(90),
            inboxrow("joined").people(["A", "B", "C"]).ago(1500).pinned().urgent().acts([inboxact("Hi").href("/hi"), inboxact("No").danger()]),
        ]),
        inbox!(drawer, pill, outline, remember: "x", items: ["One", "Two"]),
        inbox!(corner, start, dot, items: vec![inboxrow("One")]),
    ]);
    page(|| {
        let open = state(false);
        let rows = state(vec![inboxrow("One").unread(), inboxrow("Two")]);
        div![
            inbox!(open: open, items: [inboxrow("One")]),
            inbox!(bind: rows, tabs: ["All", "Unread"], sound, haptic, desktop, tab_badge, quiet: "22:00-07:00", lang: "ar"),
            inbox!(inline, bind: rows, more: true, endless, loading: false, onmore: || {}),
            inbox!(open: open, notif!("Kid")),
        ]
    });
    page(|| div![
        inbox!(inline, loading), inbox!(inline, error: "No signal", items: [], onretry: || {}), inbox!(inline, offline, items: []), inbox!(inline, dense, neon, glass, items: ["A"]),
        inbox!(inline, onclick: || {}, count: 1, notif!("A", from: "B", ago: 2, unread)),
        inbox!(inline, notif!("A", kind: "payment", progress: f64::NAN, answer: "Done", urgent, onclick: || {}), notif!("B", kind: "nobody", href: "/b", code: "x")),
    ]);
}

#[test]
fn two_hundred_rich_rows_stay_small() {
    let one = page(|| notif!("mentioned you", from: "Mira Holt", kind: "mention", ago: 4, unread));
    assert!(one.len() < 9_000, "{}", one.len());
    let plain = page(|| notif!("Deploy finished", text: "Live", time: "now", unread));
    assert!(plain.len() < 1_800, "{}", plain.len());
    let many = page(|| {
        let rows: Vec<InboxRow> = (0..200).map(|at| inboxrow(format!("Row {at}")).ago(at)).collect();
        inbox!(inline, items: rows)
    });
    assert_eq!(many.matches("<style").count(), 2);
}
