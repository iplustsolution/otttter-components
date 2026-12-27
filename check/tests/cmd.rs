use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use otttter_components::kit::cmd::board::{boost, learn, pack, unpack};
use otttter_components::kit::cmd::chord::{caps, Chord};
use otttter_components::kit::cmd::live::{claim, leads};
use otttter_components::kit::cmd::seek::{lit, rank, relaid, Entry, Query, Words};
use otttter_components::kit::cmd::sums::answer;
use otttter_components::kit::cmd::view::VARS;
use otttter_components::kit::cmd::{ran, told, Asks, Cache, Deed, Done, Given, Kit, Mood, Poke, Speech, Tap, What, Word};
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::{many, Palette};
use otttter_components::{cmdrow, CmdModes, CmdRow, CmdRows, CmdRun, Color};

fn entry(name: &str) -> Entry {
    Entry { title: Words::of(name), ..Entry::default() }
}

fn order<'a>(typed: &str, names: &[&'a str]) -> Vec<&'a str> {
    let query = Query::of(typed);
    let mut found: Vec<(i32, &str)> = names.iter().filter_map(|name| rank(&query, &entry(name)).map(|rank| (rank.score, *name))).collect();
    found.sort_by_key(|(score, _)| -score);
    found.into_iter().map(|(_, name)| name).collect()
}

fn marked(typed: &str, name: &str) -> String {
    let spots = rank(&Query::of(typed), &entry(name)).expect("a match").spots;
    lit(name, &spots).into_iter().map(|(on, text)| if on { format!("[{text}]") } else { text }).collect()
}

struct Hand {
    make: Box<dyn Fn() -> Palette<()>>,
    cache: Cache,
    mood: Mood,
    typed: String,
}

impl Hand {
    fn new(words: &'static [&'static str], make: impl Fn() -> Palette<()> + 'static) -> Hand {
        let make = move || {
            let mut p = make();
            for word in words {
                p.look.set_in(word, Palette::<()>::WORDS);
            }
            p
        };
        Hand { make: Box::new(make), cache: Cache::default(), mood: Mood::default(), typed: String::new() }
    }

    fn kit(&self) -> Kit {
        let given = Given { id: "cmd".into(), own: Vec::new(), hears: false, bound: false };
        Kit::new((self.make)(), given, &self.cache, &self.mood, &self.typed).0
    }

    fn act(&mut self, deed: Deed, poke: Poke) -> Done {
        let mut done = self.kit().act(&mut self.mood, &self.typed, &deed, &poke);
        if let Some(text) = done.text.take() {
            self.typed = text;
        }
        for call in std::mem::take(&mut done.calls) {
            call();
        }
        for (_, later) in done.later.iter().filter(|(wait, _)| *wait == 0).cloned().collect::<Vec<_>>() {
            self.act(later, Poke::default());
        }
        done
    }

    fn typed(&mut self, text: &str) -> Done {
        self.act(Deed::Typed, Poke { value: text.into(), ..Poke::default() })
    }

    fn tap(&mut self, tap: Tap) -> Done {
        self.act(Deed::Key, Poke { tap, ..Poke::default() })
    }

    fn key(&mut self, key: &str) -> Done {
        self.tap(Tap { key: key.into(), ..Tap::default() })
    }

    fn enter(&mut self) -> Done {
        self.act(Deed::Free(0), Poke::default());
        self.key("Enter")
    }

    fn names(&self) -> Vec<String> {
        let kit = self.kit();
        kit.board.finds.iter().map(|find| kit.row_of(find.what).map_or_else(|| format!("{:?}", find.what), |row| row.name.clone())).collect()
    }

    fn now(&self) -> String {
        let kit = self.kit();
        kit.spot(&self.mood).map_or_else(String::new, |at| self.names()[at].clone())
    }
}

type Log<T> = Rc<RefCell<Vec<T>>>;

fn hearing(rows: impl Fn() -> CmdRows + 'static, words: &'static [&'static str]) -> (Hand, Log<CmdRun>) {
    let log: Log<CmdRun> = Rc::default();
    let heard = Rc::clone(&log);
    let hand = Hand::new(words, move || {
        let heard = Rc::clone(&heard);
        Palette { items: Some(rows()), onrun: Some(ran(move |run| heard.borrow_mut().push(run))), ..Palette::default() }
    });
    (hand, log)
}

#[test]
fn the_best_match_comes_first() {
    assert_eq!(order("set", &["Reset", "Open settings", "Settings", "Set"]), ["Set", "Settings", "Open settings", "Reset"]);
    assert_eq!(order("gc", &["Magic", "Git commit"])[0], "Git commit");
    assert_eq!(order("new f", &["Fresh news", "New file", "New folder"])[0], "New file");
    assert_eq!(order("file new", &["Close file", "New file"]), ["New file"]);
    assert_eq!(order("nf", &["Info", "New file"])[0], "New file");
    assert_eq!(order("getuser", &["get_user_name", "Forget it, user"])[0], "get_user_name");
    assert!(order("zebra", &["Open", "Close"]).is_empty());
}

#[test]
fn small_mistakes_accents_and_fillers_are_forgiven() {
    for (typed, name) in [
        ("settigns", "Settings"), ("invte", "Invite a teammate"), ("calender", "Calendar"), ("munoz", "José Muñoz"), ("ECOLE", "École"), ("go to the inbox", "Go inbox"), ("naive", "Naïve"), ("togle sidbar", "Toggle sidebar"), ("strasse", "Straße"),
    ] {
        assert_eq!(order(typed, &[name]), [name], "{typed}");
    }
    assert!(order("cat", &["Car"]).is_empty());
    assert!(order("house", &["Grouse"]).is_empty());
}

#[test]
fn matched_letters_light_up() {
    assert_eq!(marked("mo", "Dark mode"), "Dark [mo]de");
    assert_eq!(marked("gc", "Git commit"), "[G]it [c]ommit");
    assert_eq!(marked("munoz", "José Muñoz"), "José [Muñoz]");
    assert_eq!(marked("mode dark", "Dark mode"), "[Dark] [mode]");
}

#[test]
fn other_words_find_a_row_but_its_name_wins() {
    let also = Entry { title: Words::of("Dark mode"), also: vec![Words::of("night")], ..Entry::default() };
    let query = Query::of("night");
    let (named, other) = (rank(&query, &entry("Night")).unwrap(), rank(&query, &also).unwrap());
    assert!(named.score > other.score);
    assert!(other.spots.is_empty());
}

#[test]
fn the_wrong_keyboard_still_finds() {
    assert_eq!(relaid("руддщ").as_deref(), Some("hello"));
    let mut hand = Hand::new(&[], || Palette { items: Some(CmdRows::from(["Hello", "Open"])), ..Palette::default() });
    hand.typed("руддщ");
    assert_eq!(hand.names(), ["Hello"]);
}

#[test]
fn strange_text_never_breaks_it() {
    let long = "a".repeat(5000);
    for typed in ["", " ", "\u{0}", "\u{202e}abc", "👩‍💻", "((((((", "%%%", "?", "=", "=1/0", "\u{301}\u{301}", "İİİ", long.as_str(), "a b c d e f g h i j k l m"] {
        let mut hand = Hand::new(&["calc", "history"], || Palette { items: Some(CmdRows::from(["İstanbul", "👩‍💻 Team", "", "\u{301}", "Open"])), modes: Some([("?", "Help"), ("👩", "Team"), ("", "None")].into()), ..Palette::default() });
        hand.typed(typed);
        for key in ["ArrowDown", "ArrowUp", "End", "Home", "PageDown", "Enter", "Backspace", "ArrowLeft", "ArrowRight", "Escape"] {
            hand.key(key);
        }
    }
}

#[test]
fn sums_are_right() {
    for (typed, wanted) in [
        ("12 + 8 * 3", "36"), ("(12+8)*3", "60"), ("15% of 240", "36"), ("80 + 10%", "88"), ("2^10", "1,024"), ("1,000 / 8", "125"), ("sqrt(81)", "9"), ("5 km in m", "5,000 m"), ("32 f in c", "0 c"), ("1 gb in mb", "1,000 mb"), ("0.1 + 0.2", "0.3"), ("-3 * -3", "9"),
    ] {
        assert_eq!(answer(typed, false).as_deref(), Some(wanted), "{typed}");
    }
    for typed in ["", "42", "1/0", "abc", "2 +", "5 km in kg", "1+1; drop", &"(".repeat(500)] {
        assert_eq!(answer(typed, false), None, "{typed}");
    }
    assert_eq!(answer("42", true).as_deref(), Some("42"));
}

#[test]
fn shortcuts_are_read_on_both_systems() {
    let tap = |key: &str, ctrl, meta, shift| Tap { key: key.into(), ctrl, meta, shift, ..Tap::default() };
    let chord = Chord::read("mod+k").unwrap();
    assert!(chord.hit(&tap("k", true, false, false)) && chord.hit(&tap("k", false, true, false)));
    assert!(!chord.hit(&tap("k", false, false, false)) && !chord.hit(&tap("k", true, false, true)) && !chord.hit(&tap("k", true, true, false)));
    assert_eq!(Chord::read("⌘K"), Chord::read("mod+k"));
    assert_eq!((caps("mod+shift+p", true), caps("mod+shift+p", false)), (vec!["⇧".to_string(), "⌘".into(), "P".into()], vec!["Ctrl".to_string(), "Shift".into(), "P".into()]));
    assert!(chord.hit(&Tap { key: "л".into(), code: "KeyK".into(), ctrl: true, ..Tap::default() }));
    assert_eq!(Chord::read("shift"), None);
    assert!(!Chord::read("k").unwrap().quiet());
}

#[test]
fn the_hotkey_opens_it_and_a_letter_never_does() {
    let global = |hand: &mut Hand, tap: Tap| hand.act(Deed::Global, Poke { tap, ..Poke::default() }).asks;
    let mut hand = Hand::new(&[], || Palette { items: Some(CmdRows::from(["One"])), keys: Some("mod+k".into()), ..Palette::default() });
    let held = Tap { key: "k".into(), ctrl: true, ..Tap::default() };
    assert_eq!(global(&mut hand, held.clone()), [Asks::Click("cmd-show".into())]);
    assert!(global(&mut hand, Tap { again: true, ..held }).is_empty());
    let mut letter = Hand::new(&["global"], || Palette { items: Some(CmdRows::from([cmdrow("One").keys("k")])), keys: Some("k".into()), ..Palette::default() });
    assert!(global(&mut letter, Tap { key: "k".into(), ..Tap::default() }).is_empty());
}

#[test]
fn one_shortcut_reaches_one_palette() {
    assert!(claim("a", 1000.0));
    assert!(!claim("b", 1005.0));
    leads("a", true);
    assert!(!claim("b", 2000.0) && claim("a", 3000.0));
    leads("b", false);
    assert!(!claim("b", 4000.0));
    leads("a", false);
    assert!(claim("b", 5000.0));
}

#[test]
fn arrows_move_one_mark_and_go_round() {
    let (mut hand, _) = hearing(|| ["One", "Two", "Three"].into(), &[]);
    assert_eq!(hand.now(), "One");
    hand.key("ArrowUp");
    assert_eq!(hand.now(), "Three");
    hand.key("ArrowDown");
    hand.key("ArrowDown");
    assert_eq!(hand.now(), "Two");
    hand.tap(Tap { key: "p".into(), ctrl: true, ..Tap::default() });
    assert_eq!(hand.now(), "One");
    hand.typed("t");
    assert_eq!((hand.now().as_str(), hand.mood.at), ("Two", 0));
}

#[test]
fn text_typed_after_an_arrow_goes_to_the_end() {
    let (mut hand, _) = hearing(|| ["Invoice", "Invoke"].into(), &[]);
    hand.typed("inv");
    hand.key("ArrowUp");
    hand.typed("oinv");
    assert_eq!(hand.typed, "invo");
    hand.key("ArrowUp");
    hand.key("Backspace");
    assert_eq!(hand.typed, "inv");
    assert!(!hand.mood.blink);
}

#[test]
fn a_command_runs_once() {
    let (mut hand, log) = hearing(|| [cmdrow("Send").id("send")].into(), &[]);
    hand.typed("se");
    let done = hand.key("Enter");
    assert!(done.asks.contains(&Asks::Click("cmd-hide".into())));
    hand.key("Enter");
    hand.tap(Tap { key: "Enter".into(), again: true, ..Tap::default() });
    let log = log.borrow();
    assert_eq!((log.len(), log[0].id.as_str(), log[0].text.as_str()), (1, "send", "se"));
}

#[test]
fn danger_asks_and_a_double_press_does_not_count() {
    let (mut hand, log) = hearing(|| [cmdrow("Delete").confirm("Delete it?"), cmdrow("Keep")].into(), &[]);
    hand.enter();
    hand.enter();
    assert!(log.borrow().is_empty());
    let stamp = hand.mood.sure.as_ref().unwrap().stamp;
    hand.act(Deed::Armed(stamp), Poke::default());
    hand.key("ArrowDown");
    hand.key("ArrowUp");
    hand.enter();
    assert!(log.borrow().is_empty(), "moving away forgets the question");
    let stamp = hand.mood.sure.as_ref().unwrap().stamp;
    hand.act(Deed::Armed(stamp), Poke::default());
    hand.enter();
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn a_greyed_row_says_why_and_does_nothing() {
    let (mut hand, log) = hearing(|| [cmdrow("Transfer").off("Only owners"), cmdrow("Bad").to("javascript:alert(1)")].into(), &["global"]);
    hand.enter();
    assert_eq!((hand.mood.said.as_str(), hand.mood.nudge), ("Only owners", 1));
    hand.key("ArrowDown");
    assert!(hand.enter().asks.is_empty());
    assert_eq!(hand.mood.said, "This address is not allowed");
    assert!(log.borrow().is_empty());
}

#[test]
fn dangerous_addresses_are_refused() {
    for address in ["javascript:alert(1)", "JaVaScRiPt:alert(1)", " javascript:alert(1)", "java\nscript:alert(1)", "\u{1}javascript:alert(1)", "data:text/html,x", "vbscript:x"] {
        let row = cmdrow("Go").to(address);
        assert!(row.to.is_none() && row.refused, "{address:?}");
        assert!(cmdrow("Go").picture(address).picture.is_none() && cmdrow("Go").cover(address).cover.is_none(), "{address:?}");
    }
    for address in ["/docs", "#top", "https://example.com/a?b=c", "docs/install", "mailto:a@example.com"] {
        assert_eq!(cmdrow("Go").to(address).to.as_deref(), Some(address));
    }
    assert!(cmdrow("Dye").color("red;}</style>").color.is_none());
}

#[test]
fn pages_open_and_backspace_goes_back() {
    let (mut hand, log) = hearing(|| [cmdrow("Open"), cmdrow("Theme").rows([cmdrow("Light"), cmdrow("Dark").rows(["Midnight", "Dim"])])].into(), &[]);
    hand.typed("them");
    hand.enter();
    assert_eq!((hand.names(), hand.typed.as_str()), (vec!["Light".to_string(), "Dark".into()], ""));
    hand.key("ArrowDown");
    hand.enter();
    assert_eq!(hand.names(), ["Midnight", "Dim"]);
    hand.key("Backspace");
    assert_eq!(hand.now(), "Dark");
    hand.key("Backspace");
    assert_eq!(hand.typed, "them");
    hand.typed("midn");
    assert_eq!(hand.now(), "Midnight");
    hand.enter();
    assert_eq!(log.borrow()[0].page, ["Theme", "Dark"]);
}

#[test]
fn questions_collect_answers() {
    let (mut hand, log) = hearing(|| [cmdrow("Assign").choose("Person", ["Mira", "Jonas"]).field("Note")].into(), &[]);
    hand.typed("ass");
    hand.enter();
    hand.typed("jo");
    hand.enter();
    hand.enter();
    assert!(log.borrow().is_empty(), "an empty answer is not taken");
    hand.typed("wrong");
    hand.typed("");
    hand.key("Backspace");
    assert_eq!(hand.kit().board.finds.len(), 2);
    hand.typed("mi");
    hand.enter();
    hand.typed(" soon ");
    hand.enter();
    assert_eq!(log.borrow()[0].values, ["Mira", "soon"]);
    assert_eq!(hand.mood.uses[0].words, ["ass"], "answers are never remembered");
    assert!(!pack(&hand.mood.uses).contains("soon"));
}

#[test]
fn signs_choose_where_to_look() {
    let mut hand = Hand::new(&["calc"], || Palette { items: Some([cmdrow("Mira").mode("@"), cmdrow("Miraculous plan")].into()), modes: Some([("@", "People"), (">", "Commands")].into()), ..Palette::default() });
    hand.typed("@mi");
    assert_eq!(hand.names(), ["Mira"]);
    hand.typed("?");
    assert_eq!(hand.kit().board.finds.iter().map(|find| find.what).collect::<Vec<_>>(), [What::Sign(0), What::Sign(1)]);
    hand.enter();
    assert_eq!(hand.typed, "@");
    hand.typed("=6*7");
    assert_eq!(hand.enter().asks, [Asks::Copy("42".into())]);
    hand.act(Deed::Copied(true), Poke::default());
    assert_eq!(hand.mood.said, "Copied 42");
    hand.act(Deed::Copied(false), Poke::default());
    assert_eq!(hand.mood.said, "Copying is not allowed here");
}

#[test]
fn a_late_answer_never_wins() {
    let asked: Log<String> = Rc::default();
    let heard = Rc::clone(&asked);
    let mut hand = Hand::new(&[], move || {
        let heard = Rc::clone(&heard);
        Palette { results: Some(["Ada"].into()), results_for: Some("ad".into()), onsearch: Some(told(move |text| heard.borrow_mut().push(text))), ..Palette::default() }
    });
    let quiet = |done: Done| done.later.into_iter().find(|(_, deed)| matches!(deed, Deed::Quiet(_))).unwrap().1;
    let first = quiet(hand.typed("ad"));
    let second = quiet(hand.typed("adb"));
    hand.act(first, Poke::default());
    assert!(asked.borrow().is_empty());
    hand.act(second, Poke::default());
    assert_eq!(*asked.borrow(), ["adb"]);
    let kit = hand.kit();
    assert!(kit.stale && kit.waits(&hand.mood));
}

#[test]
fn it_learns_what_is_used() {
    let mut uses = Vec::new();
    learn(&mut uses, "a", "x");
    learn(&mut uses, "b", "");
    learn(&mut uses, "b", "pay\tnow\n");
    assert!(boost(&uses, "b", "") > boost(&uses, "a", ""));
    assert!(boost(&uses, "a", "x") > 400);
    let back = unpack(&pack(&uses));
    assert_eq!((back.len(), back[0].id.as_str(), back[0].times), (2, "b", 2));
    for broken in ["", "\t\t", "x\ty\tz", "99999999999\ta", "\n\n1\t\t"] {
        assert!(unpack(broken).is_empty(), "{broken:?}");
    }
    let (mut hand, _) = hearing(|| ["One", "Two", "Three"].into(), &[]);
    hand.act(Deed::Toggled, Poke::default());
    hand.typed("three");
    hand.enter();
    hand.act(Deed::Toggled, Poke::default());
    assert_eq!(hand.names(), ["Three", "One", "Two"]);
}

#[test]
fn many_are_picked_at_once() {
    let log: Log<Vec<String>> = Rc::default();
    let heard = Rc::clone(&log);
    let mut hand = Hand::new(&["multiple"], move || {
        let heard = Rc::clone(&heard);
        Palette { items: Some(["One", "Two", "Three"].into()), onpick: Some(many::lister(move |all| heard.borrow_mut().push(all))), ..Palette::default() }
    });
    hand.act(Deed::Pick(2), Poke::default());
    hand.act(Deed::Pick(0), Poke::default());
    hand.act(Deed::Pick(1), Poke::default());
    hand.act(Deed::Pick(1), Poke::default());
    hand.enter();
    assert_eq!(*log.borrow(), [["Three", "One"]]);
}

#[test]
fn actions_of_a_row_run_by_shortcut() {
    let (mut hand, log) = hearing(|| [cmdrow("Issue").id("ot-1").acts([cmdrow("Copy link").id("copy").keys("mod+shift+c").stay(), cmdrow("Delete").confirm("Sure?")])].into(), &[]);
    let more = hand.tap(Tap { key: "k".into(), meta: true, ..Tap::default() });
    assert_eq!(more.asks, [Asks::Click("cmd-more".into())]);
    hand.tap(Tap { key: "C".into(), meta: true, shift: true, ..Tap::default() });
    assert_eq!((log.borrow()[0].id.as_str(), log.borrow()[0].action.as_str()), ("ot-1", "copy"));
}

#[test]
fn ten_thousand_rows_stay_fast() {
    let rows = || CmdRows((0..10_000).map(|at| cmdrow(format!("{} report {at}", ["Open", "Move", "Share", "Print"][at % 4])).id(format!("r{at}"))).collect::<Vec<CmdRow>>());
    let (mut hand, _) = hearing(rows, &[]);
    hand.names();
    let start = Instant::now();
    for text in ["s", "sh", "sha", "shar", "share", "share r", "shaer rep", "print 9999", "zzzzzz"] {
        hand.typed(text);
        hand.kit();
    }
    let each = start.elapsed().as_millis() / 9;
    println!("{each} ms for one letter in a debug build");
    assert!(each < 1500, "{each} ms");
    hand.typed("print 9999");
    assert_eq!(hand.now(), "Print report 9999");
}

#[test]
fn it_says_everything_in_fifteen_languages() {
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        let speech = Speech { lang: Some(format!("{lang}-XX")), own: CmdModes::default() };
        assert_eq!(speech.code(), lang);
        for word in [Word::Trigger, Word::Chosen, Word::Forget, Word::Create, Word::Ask, Word::Refused, Word::Blocked] {
            assert!(!speech.say(word).is_empty(), "{lang} {word:?}");
        }
        assert!(speech.count(Word::Count, 12).contains("12") && speech.count(Word::Chosen, 3).contains('3'), "{lang}");
    }
    let speech = Speech { lang: Some("xx".into()), own: [("blocked", "No")].into() };
    assert_eq!((speech.say(Word::Close).as_str(), speech.say(Word::Blocked).as_str()), ("Close", "No"));
}

fn mixed(one: Rgba, share: f64, two: Rgba) -> Rgba {
    let (a, b) = (one.oklab(), two.oklab());
    let part = |one: f64, two: f64| one * share + two * (1.0 - share);
    let (l, x, y) = (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2));
    Rgba::from_oklch(l, x.hypot(y), y.atan2(x).to_degrees())
}

#[test]
fn lit_letters_and_badges_can_be_read_in_every_color() {
    let seen = |code: &str| Rgba::from_hex(code).unwrap();
    let css = otttter_components::kit::tick::cmd_css::sheet("inline", &|_| false);
    let share = |start: &str| css.split_once(start).and_then(|(_, rest)| rest.split_once('%')).and_then(|(text, _)| text.trim().parse::<f64>().ok()).unwrap() / 100.0;
    let part = |start: &str| VARS.split(' ').find_map(|word| word.strip_prefix(start)).and_then(|rest| rest.strip_suffix("%]")).unwrap().parse::<f64>().unwrap() / 100.0;
    let (light, dark) = (part("[--cm-k:"), part("dark:[--cm-k:"));
    let (soft, faint) = (share("--cm-dim:color-mix(in oklab,var(--cm-m)"), share("--cm-wash:color-mix(in oklab,var(--cm-m)"));
    let mut weak = Vec::new();
    for color in Color::ALL {
        let tone = seen(hex(hue(color)));
        if seen("#ffffff").contrast(mixed(tone, 0.88, seen("#000000"))) < 3.0 {
            weak.push(format!("{} tick", color.name()));
        }
        for (panel, ink, strong) in [("#ffffff", "#1c1917", light), ("#211e1c", "#fafaf9", dark)] {
            let (panel, ink) = (seen(panel), seen(ink));
            let deep = mixed(tone, strong, ink);
            let (wash, tint, dim) = (mixed(ink, faint, panel), mixed(tone, 0.13, panel), mixed(ink, soft, panel));
            for (what, found) in [("letters", deep.contrast(wash)), ("badge", deep.contrast(tint)), ("dim", dim.contrast(wash))] {
                if found < 4.5 {
                    weak.push(format!("{} {what} {found:.2}", color.name()));
                }
            }
        }
    }
    assert!(weak.is_empty(), "{}", weak.join(", "));
}

