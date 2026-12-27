#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::cheat::rows::{clean, gather, Kept};
use otttter_components::kit::cheat::words::{Voice, Word, NAMES};
use otttter_components::kit::cheat::{kit, kbdmap, kbdrow, kbdset, Deed, KbdMaps, KbdRow, KbdRows, Kit, Mood, Seats, Wish, SKINS};
use otttter_components::kit::keycap::{KeyHit, KeySystem};
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::tick::{Act, Kid, Part};
use otttter_components::kit::Kbdhelp;
use otttter_components::{icons, kbdhelp, Color, Strs};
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
        sound(css);
    }
    page
}

fn sound(css: &str) {
    assert_eq!(css.matches('{').count(), css.matches('}').count());
    assert_eq!(css.matches('(').count(), css.matches(')').count());
    for rule in css.split(['{', '}']) {
        let mut open: Vec<bool> = Vec::new();
        for (at, sign) in rule.char_indices() {
            match sign {
                '(' => {
                    let has = rule[..at].ends_with(":has");
                    assert!(!(has && open.contains(&true)), "`:has` inside `:has` is refused by browsers: {rule}");
                    open.push(has);
                }
                ')' => {
                    open.pop();
                }
                _ => {}
            }
        }
    }
}

fn hit(key: &str, code: &str, flags: &str) -> KeyHit {
    let has = |letter: char| flags.contains(letter);
    KeyHit { key: key.into(), code: code.into(), meta: has('m'), ctrl: has('c'), alt: has('a'), shift: has('s'), ..KeyHit::default() }
}

fn letter(key: &str) -> KeyHit {
    hit(key, &format!("Key{}", key.to_uppercase()), "")
}

fn walk(part: &Part<()>, out: &mut String) {
    out.push_str(&part.attrs.iter().map(|(name, value)| format!("{name}={value} ")).collect::<String>());
    for kid in &part.kids {
        match kid {
            Kid::Text(text) if part.tag == "style" => sound(text),
            Kid::Text(text) => out.push_str(&format!("«{text}»")),
            Kid::Draw(svg) => drop(markup(svg)),
            Kid::Part(part) => walk(part, out),
            Kid::Own(()) => {}
        }
    }
}

struct Hand {
    kit: Kit,
    mood: Mood,
    kept: Kept,
    open: bool,
    waits: Vec<(u32, Deed)>,
    wish: Option<Wish>,
    focus: Option<String>,
}

impl Hand {
    fn new(words: &[&'static str], rows: Vec<KbdRow>) -> Hand {
        let mut p: Kbdhelp<()> = Kbdhelp { rows: Some(KbdRows(rows)), onrun: Some(Rc::new(|id: String| hear(id))), onchange: Some(Rc::new(|id: String, keys: String| hear(format!("{id}={keys}")))), ..Kbdhelp::default() };
        p.look.words.extend(words.iter().copied());
        Hand::from(p)
    }

    fn from(p: Kbdhelp<()>) -> Hand {
        heard();
        let (kit, _) = kit(p, "k", true);
        let mut hand = Hand { kit, mood: Mood::default(), kept: Kept::default(), open: false, waits: Vec::new(), wish: None, focus: None };
        hand.go(Deed::Wake("macOS".into(), false));
        hand
    }

    fn act(&mut self, deed: Deed, hit: KeyHit) {
        let out = self.kit.act(&mut self.mood, &self.kept, self.open, &deed, &hit);
        if let Some(kept) = out.kept {
            self.kept = kept;
        }
        let was = self.open;
        self.open = out.open.unwrap_or(was);
        self.focus = out.focus;
        self.wish = out.wish;
        out.calls.into_iter().for_each(|call| call());
        self.waits.extend(out.later);
        if self.open != was {
            self.go(Deed::Turn(!was));
        }
    }

    fn go(&mut self, deed: Deed) {
        self.act(deed, KeyHit::default());
    }

    fn press(&mut self, hit: KeyHit) {
        self.act(Deed::Heard, hit);
        self.see();
    }

    fn see(&mut self) {
        let blocked = self.mood.typing || self.mood.veiled;
        for (stamp, _) in self.mood.asks.clone() {
            self.go(if blocked { Deed::Forget(stamp) } else { Deed::Clear(stamp) });
        }
    }

    fn time(&mut self) {
        while !self.waits.is_empty() {
            let mut all = std::mem::take(&mut self.waits);
            all.sort_by_key(|(wait, _)| *wait);
            for (_, deed) in all {
                self.go(deed);
                self.see();
            }
        }
    }

    fn draw(&self) -> String {
        let mut out = String::new();
        walk(&self.kit.draw(&self.mood, &self.kept, self.open, Seats { trigger: None::<()>, kids: Vec::new() }), &mut out);
        out
    }
}

fn mail() -> Vec<KbdRow> {
    vec![
        kbdrow("c", "Compose").id("new"),
        kbdrow("g then i", "Inbox").id("inbox").group("Go"),
        kbdrow("g then s", "Sent").id("sent").group("Go"),
        kbdrow("mod+enter", "Send").id("send").always(),
        kbdrow("e", "Archive").id("archive").scope("list"),
        kbdrow("enter", "Open").id("open"),
        kbdrow("q", "Quit").id("quit").disabled(),
        kbdrow("esc", "Close").id("close").fixed(),
    ]
}

#[test]
fn old_calls_stay_light_and_valid() {
    let html = page(|| kbdhelp!(keys: [["⌘+K", "Search", "General"], ["?", "Help", "General"], ["G H", "Home", "Go"]]));
    assert!(html.contains("popovertarget") && html.contains("popover=\"auto\"") && !html.contains("data-eye"));
    assert!(html.contains("Keyboard shortcuts") && html.contains(">General<") && html.contains(">then<"));
    assert!(!html.contains(">?</kbd></button>"));
    page(|| kbdhelp!(blur, center, md, title: "Keys", text: "Fast", trigger: "Open", key_class: "bg-red-100", panel_class: "border-2", trigger_class: "font-bold", id: "own", keys: [["Ctrl+C", "Copy"]]));
    let lists = vec![vec!["Space", "Play"]];
    assert_eq!(gather(Some(lists.into()), None)[0].text, "Play");
}

#[test]
fn every_form_is_valid_html() {
    page(|| div![
        kbdhelp!(drawer, left, tabs, rows: kbdset("text")),
        kbdhelp!(popover, trigger: "Keys", keys: [["J", "Next"]]),
        kbdhelp!(inline, systems, dense, divided, columns: 3, level: 2, rows: kbdset("vim")),
        kbdhelp!(bar, columns: 3, rows: kbdset("reader")),
        kbdhelp!(inline, bare, board: "mac", layout: "de", rows: kbdset("browser")),
        kbdhelp!(inline, empty: "Nothing yet", rows: Vec::<KbdRow>::new()),
    ]);
    page(|| div![
        kbdhelp!(live, search, edit, share, print, practice, counts, guide, hold, hints, tabs, board: "mac", maps: [kbdmap("One", [("a", "b")])], rows: [kbdrow("x", "Cut").icon(icons::play()).hint("Now").badge("New").at("cut"), kbdrow("y", "Copy").scope("list")]),
        kbdhelp!(inline, edit, search: "Find", remember: "keys", rows: [("mod+k", "Search")]),
        kbdhelp!(bar, float, guide, onrun: |_| {}, rows: [("g i", "Inbox", "Go")]),
    ]);
    page(|| {
        let open = state(true);
        kbdhelp!(open: open, back: "main", onopen: || {}, onclose: |_| {}, onchange: |_, _| {}, keys: [["a", "One"]])
    });
}

#[test]
fn nothing_runs_while_someone_types() {
    let mut hand = Hand::new(&["live"], mail());
    hand.go(Deed::Typing(true));
    hand.press(letter("c"));
    hand.press(letter("g"));
    hand.press(hit("?", "Slash", "s"));
    assert!(heard().is_empty() && !hand.open && hand.mood.trail.is_empty());
    hand.press(hit("Enter", "Enter", "m"));
    assert_eq!(heard(), ["send"]);
    hand.go(Deed::Secret(true));
    hand.press(hit("Enter", "Enter", "m"));
    assert!(heard().is_empty());
}

#[test]
fn a_shortcut_waits_for_a_fresh_look_at_the_page() {
    let mut hand = Hand::new(&[], mail());
    hand.act(Deed::Heard, letter("c"));
    assert!(heard().is_empty());
    let asked = hand.mood.asks[0].0;
    assert!(hand.draw().contains("data-eye=free") && hand.draw().contains("data-eye=shut"));
    hand.go(Deed::Clear(asked));
    hand.go(Deed::Clear(asked));
    assert_eq!(heard(), ["new"]);
    hand.act(Deed::Heard, letter("c"));
    hand.time();
    hand.act(Deed::Heard, letter("c"));
    let asked = hand.mood.asks[0].0;
    hand.go(Deed::Forget(asked));
    hand.go(Deed::Clear(asked));
    heard();
    assert!(hand.mood.asks.is_empty());
}

#[test]
fn dialogs_scopes_buttons_and_disabled_rows_are_respected() {
    let mut hand = Hand::new(&[], mail());
    hand.press(letter("e"));
    hand.press(letter("q"));
    hand.go(Deed::Control(true));
    hand.press(hit("Enter", "Enter", ""));
    assert!(heard().is_empty());
    hand.go(Deed::Control(false));
    hand.press(hit("Enter", "Enter", ""));
    hand.go(Deed::Near("list".into(), true));
    hand.press(letter("e"));
    hand.go(Deed::Near("list".into(), false));
    hand.press(letter("e"));
    assert_eq!(heard(), ["open", "archive"]);
    hand.go(Deed::Veiled(true));
    hand.press(letter("c"));
    hand.press(hit("?", "Slash", "s"));
    assert!(heard().is_empty() && !hand.open);
    hand.go(Deed::Veiled(false));
    let mut again = letter("c");
    again.again = true;
    hand.press(again);
    hand.press(hit("Process", "KeyC", ""));
    assert!(heard().is_empty());
}

#[test]
fn sequences_wait_and_let_go() {
    let mut rows = mail();
    rows.push(kbdrow("g", "Grid").id("grid"));
    let mut hand = Hand::new(&["guide"], rows);
    hand.press(letter("g"));
    assert!(heard().is_empty() && hand.draw().contains("ot-kh-guide"));
    hand.press(letter("i"));
    assert_eq!(heard(), ["inbox"]);
    hand.press(letter("g"));
    hand.time();
    assert_eq!(heard(), ["grid"]);
    hand.press(letter("g"));
    hand.press(letter("c"));
    assert_eq!(heard(), ["new"]);
}

#[test]
fn mod_is_command_on_a_mac_and_control_elsewhere() {
    let mut hand = Hand::new(&[], vec![kbdrow("mod+k", "Search").id("find")]);
    hand.press(hit("k", "KeyK", "c"));
    assert!(heard().is_empty());
    hand.press(hit("k", "KeyK", "m"));
    assert_eq!(heard(), ["find"]);
    hand.go(Deed::Wake("Windows".into(), false));
    hand.press(hit("k", "KeyK", "m"));
    assert!(heard().is_empty());
    hand.press(hit("k", "KeyK", "c"));
    assert_eq!(heard(), ["find"]);
}

#[test]
fn it_opens_finds_and_closes_with_a_reason() {
    let mut p: Kbdhelp<()> = Kbdhelp { rows: Some(KbdRows(mail())), onclose: Some(Rc::new(|why: String| hear(why))), onopen: Some(Rc::new(|| hear("open"))), ..Kbdhelp::default() };
    p.look.words.extend(["search", "live"]);
    let mut hand = Hand::from(p);
    hand.press(hit("?", "Slash", "s"));
    assert!(hand.open && hand.focus.as_deref() == Some("kbdhelp-k-find"));
    hand.act(Deed::Search, KeyHit { text: "comp".into(), ..KeyHit::default() });
    let drawn = hand.draw();
    assert!(drawn.contains("«Comp»") && !drawn.contains("«Sent»"));
    hand.press(hit("Escape", "Escape", ""));
    assert!(hand.open && hand.mood.query.is_empty());
    hand.press(letter("c"));
    assert_eq!(hand.mood.lit, Some(0));
    hand.go(Deed::Listen);
    hand.press(letter("g"));
    let drawn = hand.draw();
    assert!(drawn.contains("«Inbox»") && !drawn.contains("«Compose»"));
    hand.press(hit("Escape", "Escape", ""));
    hand.press(hit("Escape", "Escape", ""));
    assert!(!hand.open);
    hand.go(Deed::Toggle);
    hand.go(Deed::Close("outside"));
    assert_eq!(heard(), ["open", "escape", "open", "outside"]);
}

#[test]
fn new_keys_are_recorded_and_clashes_ask() {
    let mut hand = Hand::new(&["inline", "edit"], mail());
    hand.go(Deed::Edit);
    hand.go(Deed::Record(0));
    hand.press(hit("k", "KeyK", "as"));
    assert_eq!(heard(), ["new=alt+shift+k"]);
    hand.go(Deed::Record(0));
    hand.press(letter("e"));
    hand.time();
    assert!(hand.mood.take.as_ref().is_some_and(|take| take.clash.is_some()) && hand.draw().contains("role=alert"));
    hand.go(Deed::Cancel);
    assert!(hand.mood.take.is_none() && heard().is_empty());
    hand.go(Deed::Record(0));
    hand.press(letter("e"));
    hand.time();
    hand.go(Deed::Replace);
    assert_eq!(heard(), ["archive=", "new=e"]);
    hand.go(Deed::ResetAll);
    assert!(hand.kept.own.is_empty());
    hand.go(Deed::Undo);
    assert_eq!(hand.kept.own.len(), 2);
    hand.go(Deed::Reset(0));
    assert_eq!(hand.kept.keys(&hand.kit.rows[0]), "c");
    hand.go(Deed::Record(7));
    hand.go(Deed::Record(6));
    hand.go(Deed::Record(99));
    assert!(hand.mood.take.is_none());
    hand.go(Deed::Record(0));
    hand.press(hit("t", "KeyT", "m"));
    assert_eq!(hand.mood.warn, Some(0));
    hand.go(Deed::Record(0));
    hand.press(hit("Backspace", "Backspace", ""));
    assert_eq!(hand.kept.keys(&hand.kit.rows[0]), "");
}

#[test]
fn maps_and_text_go_in_and_out() {
    let mut p: Kbdhelp<()> = Kbdhelp { rows: Some(KbdRows(mail())), maps: Some(KbdMaps::from([kbdmap("Mine", [("new", "n"), ("close", "x"), ("none", "z")])])), ..Kbdhelp::default() };
    p.look.words.extend(["inline", "edit", "share"]);
    let mut hand = Hand::from(p);
    hand.go(Deed::Map(1));
    assert_eq!(hand.kept.own, [("new".to_string(), "n".to_string())]);
    hand.go(Deed::Map(9));
    assert!(hand.kept.own.is_empty());
    hand.go(Deed::Import);
    hand.act(Deed::Typed, KeyHit { text: "new = alt+n\nclose = x\n<script> = y\nsent = g then t\nnonsense".into(), ..KeyHit::default() });
    hand.go(Deed::Apply);
    assert_eq!(hand.kept.own.len(), 2);
    hand.go(Deed::Copy);
    assert!(matches!(&hand.wish, Some(Wish::Copy(text)) if text.starts_with("new = alt+n\n") && !text.contains("close")));
}

#[test]
fn what_the_browser_kept_is_never_trusted() {
    let rows = gather(None, Some(KbdRows(mail())));
    let mut kept = Kept::default();
    kept.set(&rows[0], "n".into());
    kept.count("new", true);
    kept.known.push("inbox".into());
    assert_eq!(Kept::read(&kept.write(), &rows), kept);
    let wild = format!("k=close=x\nk=ghost=x\nk=new={}\nk=inbox=a\u{7}\nu=new=-4,x\nz\n=\n===", "a+".repeat(500));
    let read = Kept::read(&wild, &rows);
    assert!(read.own.is_empty() && read.used == [("new".to_string(), 0, 0)]);
    assert_eq!(clean("mod+k").as_deref(), Some("mod+k"));
    assert_eq!(clean("a b c d e f g h"), None);
    let mut full = Kept { used: vec![("new".into(), u32::MAX, 0)], ..Kept::default() };
    full.count("new", true);
    assert_eq!(full.used[0].1, u32::MAX);
}

#[test]
fn practice_runs_to_the_score() {
    let rows = vec![kbdrow("shift+d", "Duplicate"), kbdrow("t then b", "Text"), kbdrow("p", "Pen"), kbdrow("mod+w", "Close the tab"), kbdrow("esc", "Leave")];
    let mut hand = Hand::new(&["inline", "practice"], rows);
    hand.go(Deed::Practice);
    assert_eq!(hand.mood.quiz.as_ref().map(|quiz| quiz.list.len()), Some(3));
    hand.press(letter("z"));
    assert!(hand.draw().contains("data-flash=bad"));
    hand.time();
    hand.press(hit("D", "KeyD", "s"));
    hand.time();
    hand.press(letter("t"));
    hand.press(letter("b"));
    hand.time();
    hand.go(Deed::Show);
    hand.draw();
    hand.go(Deed::Skip);
    let quiz = hand.mood.quiz.clone().unwrap();
    assert_eq!((quiz.at, quiz.right, quiz.weak.clone()), (3, 1, vec![0, 2]));
    assert!(hand.draw().contains("You know 1 of 3"));
    assert!(heard().is_empty());
    hand.go(Deed::Practice);
    assert_eq!(hand.mood.quiz.as_ref().map(|quiz| quiz.list[2]), Some(1));
}

#[test]
fn holding_shows_and_letting_go_hides() {
    let mut hand = Hand::new(&["hold", "hints"], vec![kbdrow("mod+e", "Export").at("export")]);
    hand.press(hit("Meta", "MetaLeft", "m"));
    assert_eq!(hand.focus.as_deref(), Some("kbdhelp-k-hold"));
    hand.time();
    assert!(hand.mood.peek && hand.draw().contains("data-at=export"));
    hand.go(Deed::Up);
    assert!(!hand.mood.peek);
    hand.press(hit("Meta", "MetaLeft", "m"));
    hand.press(hit("c", "KeyC", "m"));
    hand.time();
    assert!(!hand.mood.peek);
    hand.go(Deed::Typing(true));
    hand.press(hit("Meta", "MetaLeft", "m"));
    hand.time();
    assert!(!hand.mood.peek);
}

#[test]
fn clicks_count_and_teach() {
    let mut hand = Hand::new(&["inline", "counts"], mail());
    for _ in 0..3 {
        hand.go(Deed::Choose(0));
    }
    assert_eq!(heard().len(), 3);
    assert!(hand.draw().contains("ot-kh-tip"));
    hand.press(letter("c"));
    assert!(!hand.draw().contains("ot-kh-tip"));
}

#[test]
fn two_rows_with_the_same_keys_are_marked() {
    let twins = vec![kbdrow("mod+k", "Search"), kbdrow("mod+k", "Link"), kbdrow("x", "Cut").scope("a"), kbdrow("x", "Close").scope("b")];
    let hand = Hand::new(&["inline", "live"], twins);
    let system = KeySystem::Apple;
    assert_eq!(hand.kit.doubles(&hand.kept, 0, system), Some(1));
    assert_eq!(hand.kit.doubles(&hand.kept, 2, system), None);
}

#[test]
fn ids_are_unique_and_names_are_plain() {
    let rows = gather(None, Some(KbdRows(vec![kbdrow("a", "Same"), kbdrow("b", "Same"), kbdrow("c", ""), kbdrow("d", "x=y").scope("a\"]{}").at("b>c")])));
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["same", "same-1", "row-2", "x-y"]);
    assert_eq!((rows[3].scope.as_str(), rows[3].at.as_str()), ("a", "bc"));
}

#[test]
fn a_thousand_rows_and_odd_searches_are_fine() {
    let many = (0..1000).map(|at| kbdrow(format!("alt+{} then {}", at % 10, at / 10), format!("İstanbul ß {at}"))).collect();
    let mut hand = Hand::new(&["inline", "search"], many);
    for text in ["ß", "İ", "i̇stanbul 999", "((", "   ", "\u{0}", "then then then", &"x".repeat(5000)] {
        hand.act(Deed::Search, KeyHit { text: text.to_string(), ..KeyHit::default() });
        hand.draw();
    }
    assert_eq!(hand.mood.query.chars().count(), 80);
}

#[test]
fn every_language_says_everything() {
    for code in ["en", "es", "fr", "de", "it", "pt", "nl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        let voice = Voice::new(Some(code), None);
        assert_eq!(voice.code(), code);
        assert_eq!(NAMES.len(), Word::Keys as usize + 1);
        assert!(!voice.say(Word::Keys).is_empty() && !voice.say(Word::Keys).contains('|'), "{code}");
        for word in [Word::Nothing, Word::Used, Word::Wrong, Word::Clicked] {
            assert!(voice.say(word).contains("{x}"), "{code} {word:?}");
        }
        for word in [Word::Score, Word::Applied, Word::Clicked] {
            assert!(voice.say(word).contains("{n}"), "{code} {word:?}");
        }
        assert!(voice.say(Word::Score).contains("{m}"));
    }
    let own = Voice::new(Some("de-AT"), Some([("close", "Zu")].into()));
    assert_eq!((own.say(Word::Close), own.say(Word::Done)), ("Zu".to_string(), "Fertig".to_string()));
}

#[test]
fn skins_and_scopes_draw_sound_css() {
    for skin in SKINS {
        Hand::new(&["inline", "edit", "practice", "guide", "tabs", skin], mail()).draw();
    }
    let mut p: Kbdhelp<()> = Kbdhelp { rows: Some(KbdRows(mail())), scope: Some(Strs(vec!["list".into()])), ..Kbdhelp::default() };
    p.look.words.push("bar");
    let mut hand = Hand::from(p);
    hand.press(letter("e"));
    assert_eq!(hand.mood.lit, Some(4));
}

type Paint = [f64; 3];

fn read(hex: &str) -> Paint {
    let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap() as f64 / 255.0;
    [part(1), part(3), part(5)].map(|part| if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) })
}

fn turn(color: Paint, first: [[f64; 3]; 3], bend: fn(f64) -> f64, last: [[f64; 3]; 3]) -> Paint {
    let times = |grid: [[f64; 3]; 3], one: Paint| grid.map(|row| row[0] * one[0] + row[1] * one[1] + row[2] * one[2]);
    times(last, times(first, color).map(bend))
}

fn oklab(color: Paint) -> Paint {
    turn(color, [[0.4122214708, 0.5363325363, 0.0514459929], [0.2119034982, 0.6806995451, 0.1073969566], [0.0883024619, 0.2817188376, 0.6299787005]], f64::cbrt, [[0.2104542553, 0.793617785, -0.0040720468], [1.9779984951, -2.428592205, 0.4505937099], [0.0259040371, 0.7827717662, -0.808675766]])
}

fn back(color: Paint) -> Paint {
    turn(color, [[1.0, 0.3963377774, 0.2158037573], [1.0, -0.1055613458, -0.0638541728], [1.0, -0.0894841775, -1.291485548]], |part| part.powi(3), [[4.0767416621, -3.3077115913, 0.2309699292], [-1.2684380046, 2.6097574011, -0.3413193965], [-0.0041960863, -0.7034186147, 1.707614701]]).map(|part| part.clamp(0.0, 1.0))
}

fn mix(one: Paint, share: f64, two: Paint) -> Paint {
    let (one, two) = (oklab(one), oklab(two));
    back([0, 1, 2].map(|at| one[at] * share + two[at] * (1.0 - share)))
}

fn contrast(one: Paint, two: Paint) -> f64 {
    let light = |color: Paint| 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2] + 0.05;
    let (one, two) = (light(one), light(two));
    one.max(two) / one.min(two)
}

#[test]
fn colored_words_can_be_read_in_every_color() {
    let mut weak = Vec::new();
    for name in Color::ALL.map(hue).into_iter().filter(|name| *name != "ink") {
        for (ground, ink) in [("#ffffff", "#1c1917"), ("#211e1c", "#ffffff"), ("#fbf7ec", "#1c1917"), ("#0a0f0b", "#ffffff"), ("#0d0a16", "#ffffff")] {
            let (color, ground) = (read(hex(name)), read(ground));
            let share = if ink == "#ffffff" { 0.56 } else { 0.58 };
            let ratio = contrast(mix(color, share, read(ink)), mix(color, 0.16, ground));
            if ratio < 4.5 {
                weak.push(format!("{name} {ratio:.2} on {ink}"));
            }
        }
    }
    assert!(weak.is_empty(), "{weak:?}");
}

#[test]
fn classes_stand_apart() {
    let html = page(|| kbdhelp!(inline, keys: [["a", "One"]]));
    assert!(!html.contains("][") && !html.contains("]dark:"));
    assert!(html.contains("[--kh-part:58%]") && html.contains("dark:[--kh-part:56%]"));
}

#[test]
fn acts_are_all_ours() {
    let hand = Hand::new(&["live", "hold"], mail());
    fn count(part: &Part<()>) -> usize {
        let own = part.acts.iter().filter(|(_, act)| matches!(act, Act::Cheat(_))).count();
        assert_eq!(own, part.acts.len());
        own + part.kids.iter().map(|kid| if let Kid::Part(part) = kid { count(part) } else { 0 }).sum::<usize>()
    }
    assert!(count(&hand.kit.draw(&hand.mood, &hand.kept, true, Seats { trigger: None::<()>, kids: Vec::new() })) > 10);
}
