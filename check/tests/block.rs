#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::block::diff::{changed, pairs, rows, words, Side};
use otttter_components::kit::block::draw::{finds, indent};
use otttter_components::kit::block::edit::{comment, offset, place, shift, smart, stand_in, typed, unit};
use otttter_components::kit::block::item::{CodeLines, CodeNotes};
use otttter_components::kit::block::morph::{merge, track};
use otttter_components::kit::block::{saver, Deed, Kit};
use otttter_components::kit::entry::teller;
use otttter_components::kit::ink::theme::THEMES;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Codeblock;
use otttter_components::{btn, codeblock, codefile, CodeFile};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const RUST: &str = "use std::fmt;\n\nfn main() {\n    let name = \"Ada\";\n    if name.len() > 2 {\n        println!(\"Hello {name}\");\n    }\n}\n\nfn other() -> usize {\n    42\n}\n";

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
    assert!(!page.contains("style="), "an inline style");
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

fn text(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for letter in bare(html).chars() {
        match letter {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(letter),
            _ => {}
        }
    }
    out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
    ask: Option<Ask>,
    focus: Option<String>,
}

impl Hand {
    fn new(p: Codeblock<()>) -> Hand {
        let now = p.first();
        Hand { kit: Kit::new(p, "t").0, mind: Mind::default(), now, ask: None, focus: None }
    }

    fn act(&mut self, deed: Deed, press: Press) {
        let deeds: Deeds<String> = self.kit.act(&mut self.mind, &self.now, &Act::Block(deed), &press);
        if let Some(value) = deeds.value {
            self.now = value;
        }
        deeds.calls.into_iter().for_each(|call| call());
        self.ask = deeds.ask;
        self.focus = deeds.hold.or(deeds.focus);
        let mut later = deeds.later;
        while let Some((_, act)) = later.pop() {
            if matches!(act, Act::Block(Deed::Land(_))) {
                later.extend(self.kit.act(&mut self.mind, &self.now, &act, &Press::default()).later);
            }
        }
        assert_eq!(self.mind.block.mend, None);
    }

    fn go(&mut self, deed: Deed) {
        self.act(deed, Press::default());
    }

    fn key(&mut self, key: &str) {
        self.act(Deed::Key, Press { key: key.into(), ..Press::default() });
    }

    fn shifted(&mut self, key: &str) {
        self.act(Deed::Key, Press { key: key.into(), shift: true, ..Press::default() });
    }

    fn command(&mut self, key: &str) {
        self.act(Deed::Key, Press { key: key.into(), command: true, ..Press::default() });
    }

    fn caret(&self) -> usize {
        offset(&self.now, self.mind.block.spot.row, self.mind.block.spot.col)
    }

    fn put(&mut self, text: &str) {
        let at = self.caret();
        let new = format!("{}{text}{}", &self.now[..at], &self.now[at..]);
        self.act(Deed::Type, Press { value: new, ..Press::default() });
    }

    fn back(&mut self) {
        let at = self.caret();
        let new = format!("{}{}", &self.now[..at - 1], &self.now[at..]);
        self.act(Deed::Type, Press { value: new, ..Press::default() });
    }
}

fn editor(code: &str) -> Hand {
    let mut p = Codeblock::<()> { code: Some(code.into()), lang: Some("rust".into()), ..Codeblock::default() };
    p.look.set_in("editable", Codeblock::<()>::WORDS);
    Hand::new(p)
}

#[test]
fn old_uses_keep_their_shape() {
    let plain = page(|| codeblock!("hello there"));
    assert!(plain.contains("bg-stone-950") && plain.contains("bg-rose-400/90") && plain.contains("Copy code"));
    assert!(!plain.contains("<style>") && plain.contains("<code class=\"block\">hello there</code>"));
    let full = page(|| codeblock!(RUST, lang: "rust", title: "main.rs", lines));
    assert!(full.contains("data-n=\"12\"") && !full.contains("data-n=\"13\"") && full.contains(">main.rs<") && full.contains(">rust<"));
    assert!(full.contains("ot-ik-w"));
    let other = page(|| codeblock!(code: "{\"a\": 1}", lang: "json", soft, violet, sm, wrap, head_class: "py-3", code_class: "max-h-40", class: "mt-4", id: "one", p!["Under"]));
    assert!(other.contains("py-3") && other.contains("max-h-40") && other.contains("mt-4") && other.contains("id=\"one\"") && other.contains("Under") && other.contains("whitespace-pre-wrap"));
    assert!(!page(|| codeblock!("a", nocopy)).contains("<button"));
    let code = page(|| {
        let own = RUST.to_string();
        div![codeblock!(own.clone()), codeblock!({ own }, glass), codeblock!(code: format!("{}", 1), title: "n")]
    });
    assert_eq!(code.matches("<pre").count(), 3);
}

#[test]
fn text_is_never_lost() {
    for html in [
        page(|| codeblock!(RUST, lang: "rust", nocopy)),
        page(|| codeblock!(RUST, lang: "rust", lines, nocopy)),
        page(|| codeblock!(RUST, lang: "rust", nocopy, head: "none", theme: "moss")),
        page(|| codeblock!(RUST, lang: "rust", nocopy, head: "none", theme: "moss", lines, folds, guides)),
        page(|| codeblock!(RUST, lang: "rust", nocopy, head: "none", space, words: ["name", "main"])),
        page(|| codeblock!(RUST, lang: "rust", nocopy, head: "none", sticky, scroll, max: 5)),
    ] {
        let kept = text(&html).replace('\u{22ef}', "");
        assert!(kept.contains(RUST.trim_end()), "{kept}");
    }
}

#[test]
fn every_head_and_theme_is_sound() {
    for head in ["mac", "windows", "tab", "plain", "none", "terminal", "browser", "editor", "wrong"] {
        HEARD.with(|all| *all.borrow_mut() = vec![head.into()]);
        let html = page(|| {
            let head = HEARD.with(|all| all.borrow()[0].clone());
            codeblock!(RUST, title: "src/main.rs", lang: "rust", head: head, badge: "New", actions: btn!("Ask", sm))
        });
        assert!(html.contains("Ask") && html.contains(&format!("data-head=\"{}\"", if head == "wrong" { "mac" } else { head })) || head == "none");
    }
    heard();
    for theme in &THEMES {
        HEARD.with(|all| *all.borrow_mut() = vec![theme.name.into()]);
        let html = page(|| {
            let name = HEARD.with(|all| all.borrow()[0].clone());
            codeblock!("let a = 1;", lang: "rust", theme: name)
        });
        assert!(html.contains(&format!(".ot-cb[data-skin={}]{{--cb-p:{}", theme.name, theme.paper)));
    }
    heard();
    let auto = page(|| codeblock!("let a = 1;", theme: "auto"));
    assert!(auto.contains(":root.dark .ot-cb[data-skin=\"paper/night\"]"));
    let pair = page(|| codeblock!("let a = 1;", theme: "mint/abyss"));
    assert!(pair.contains("data-skin=\"mint/abyss\""));
}

#[test]
fn lines_marks_and_notes() {
    let html = page(|| codeblock!(RUST, title: "main.rs", start: 10, mark: "12-13", add: 14, remove: [16], error: 15..=15, warn: vec![17], info: "18", focus: "12-14", words: "name.len()", caption: "The start", foot: ["Rust", "2021"]));
    assert!(html.contains("data-n=\"10\"") && html.contains("data-k=\"mark\"") && html.contains("data-k=\"error\"") && html.contains("data-dim") && html.contains("ot-cb-word"));
    assert!(html.contains("The start") && html.contains("ot-cb-foot"));
    let notes = page(|| codeblock!(RUST, note: [(4, "A name"), (6, format!("Says {}", "hello"), "good")], call: [(3, "The start"), ("11", "The answer")]));
    assert_eq!(bare(&notes).matches("ot-cb-note\"").count(), 2, "{}", bare(&notes));
    assert_eq!(bare(&notes).matches("<li ").count(), 2);
    let margin = page(|| codeblock!(RUST, note: [(4, "A name"), (5, "Close by")], margin));
    assert!(bare(&margin).contains("ot-cb-aside") && margin.contains("Line 4"));
    let pops = page(|| codeblock!(RUST, lang: "rust", note: [(4, "A name", "warn")], pop, tips: [("println!", "Writes a line"), ("Ada", "The first")]));
    assert_eq!(bare(&pops).matches("popover=\"auto\"").count(), 3);
    let links = page(|| codeblock!(RUST, links, id: "start"));
    assert!(links.contains("href=\"#start-L3\"") && links.contains("id=\"start-L3\""));
}

#[test]
fn spans_and_notes_take_many_shapes() {
    assert_eq!(CodeLines::from("3-5, 9 L12").0, vec![(3, 5), (9, 9), (12, 12)]);
    assert_eq!(CodeLines::from("5-3").0, vec![(3, 5)]);
    assert_eq!(CodeLines::from("x, 2").0, vec![(2, 2)]);
    assert_eq!(CodeLines::from([1..=2, 4..=4]).0, vec![(1, 2), (4, 4)]);
    assert_eq!(CodeLines::from(-4).0, vec![(0, 0)]);
    assert_eq!(CodeLines::from(None::<usize>).0, Vec::new());
    assert_eq!(CodeNotes::from([(1, "a")]).0.len(), 1);
    let file: CodeFile = ("a.rs", "words", "let a = 1;\r\n").into();
    assert_eq!((file.name.as_str(), file.text.as_str(), file.code.as_str(), file.start, file.read()), ("a.rs", "words", "let a = 1;", 1, "rust"));
}

#[test]
fn folds_gaps_and_limits() {
    let folds = page(|| codeblock!(RUST, lang: "rust", lines, folds));
    assert_eq!(bare(&folds).matches("type=\"checkbox\"").count(), 3);
    assert_eq!(bare(&folds).matches("checked=\"\"").count(), 3);
    let shut = page(|| codeblock!(RUST, fold: "3-8", lines));
    assert!(shut.contains("Show lines 4 to 8") && !bare(&shut).contains("checked=\"\""));
    let sticky = page(|| codeblock!(RUST, lines, sticky, scroll, max: 5));
    assert!(sticky.contains("data-top=\"0\"") && sticky.contains("data-tall=\"5\""));
    let max = page(|| codeblock!(RUST, max: 6));
    assert!(max.contains("Show all 12 lines") && max.contains("--max:6"));
    assert!(!page(|| codeblock!("a\nb", max: 6)).contains("Show all"));
}

#[test]
fn a_diff_in_one_column_and_two() {
    let one = page(|| codeblock!(before: "let a = 1;\nlet b = 2;", after: "let a = 1;\nlet b = 3;\nlet c = 4;", lang: "rust", title: "a.rs"));
    let own = bare(&one);
    assert!(own.contains("2 added, 1 removed") && own.contains("ot-cb-ins") && own.contains("ot-cb-del"));
    assert_eq!(own.matches("data-k=\"remove\"").count(), 1);
    assert!(own.contains("data-n=\" 1  1\"") && own.contains("data-n=\" 2   \"") && own.contains("data-n=\"    2\""), "{own}");
    let two = page(|| codeblock!(before: "a\nb", after: "a\nc\nd", split));
    assert_eq!(bare(&two).matches("<pre").count(), 2);
    assert_eq!(bare(&two).matches("data-blank").count(), 1);
    let long = page(|| {
        let before: Vec<String> = (0..60).map(|at| format!("line {at}")).collect();
        let after = before.join("\n").replace("line 30", "line thirty");
        div![codeblock!(before: before.join("\n"), after: after.clone(), context: 2), codeblock!(before: before.join("\n"), after: after, split)]
    });
    assert!(long.contains("Show 28 unchanged lines") && long.contains("27 unchanged lines"), "{}", text(&long).split("unchanged").next().unwrap_or(""));
    let patch = page(|| codeblock!("@@ -1 +1 @@\n-a\n+b", lang: "diff", theme: "night"));
    assert!(patch.contains("data-k=\"hunk\"") && patch.contains("data-k=\"add\""));
    let empty = page(|| codeblock!(before: "", after: "a"));
    assert!(empty.contains("data-k=\"add\""));
}

#[test]
fn the_diff_itself() {
    assert_eq!(pairs(&[1, 2, 3, 4], &[1, 3, 4, 5]), vec![(0, 0), (2, 1), (3, 2)]);
    assert_eq!(pairs::<u8>(&[], &[]), vec![]);
    let all = rows(&["a", "b", "c"], &["a", "x", "c"]);
    assert_eq!(all.iter().map(|row| row.0).collect::<Vec<_>>(), vec![Side::Same, Side::Out, Side::In, Side::Same]);
    let big: Vec<String> = (0..4000).map(|at| at.to_string()).collect();
    let mut new = big.clone();
    new.remove(10);
    new.insert(3000, "new".into());
    let (old, new): (Vec<&str>, Vec<&str>) = (big.iter().map(String::as_str).collect(), new.iter().map(String::as_str).collect());
    assert_eq!(rows(&old, &new).iter().filter(|row| row.0 != Side::Same).count(), 2);
    let far: Vec<String> = (0..3000).map(|at| format!("x{at}")).collect();
    let far: Vec<&str> = far.iter().map(String::as_str).collect();
    assert_eq!(rows(&old, &far).len(), 7000);
    assert_eq!(words("a_b = é1;").len(), 6);
    assert_eq!(changed("let a = 1;", "let a = 2;"), Some((vec![(8, 9)], vec![(8, 9)])));
    assert_eq!(changed("one two", "x"), None);
    for (old, new) in [("", ""), ("é", "e"), ("a  b", "a b"), ("let é = 1", "let é = 22")] {
        changed(old, new);
    }
}

#[test]
fn files_tabs_and_trees() {
    let tabs = page(|| codeblock!(files: [("src/main.rs", "fn main() {}"), codefile("Cargo.toml", "[package]").mark(1).focus(1), ("run.sh", "ls")], sync: "lang", nocopy));
    assert!(tabs.contains("role=\"tablist\"") && tabs.contains("aria-selected=\"true\"") && tabs.contains(">main.rs<"));
    let tree = page(|| codeblock!(files: [("src/main.rs", "fn main() {}"), ("src/kit/a.rs", "mod a;"), ("Cargo.toml", "[package]")], tree));
    assert_eq!(bare(&tree).matches("ot-cb-dir").count(), 2);
    let beside = page(|| codeblock!(beside: [("a.js", "let a"), ("a.rs", "let b;")], title: "Two"));
    assert_eq!(bare(&beside).matches("<pre").count(), 2);
    let one = page(|| codeblock!(files: vec![("a.rs", "let b;")]));
    assert!(!one.contains("role=\"tab\""));
    let none = page(|| codeblock!(files: Vec::<CodeFile>::new()));
    assert!(none.contains("<pre"));
    let mut hand = Hand::new(Codeblock { files: Some([("a.rs", "one"), ("b.rs", "two")].into()), change: Some(teller(|name: String| hear(name))), ..Codeblock::default() });
    hand.act(Deed::TabKey(0), Press { key: "ArrowLeft".into(), ..Press::default() });
    assert_eq!((hand.now.as_str(), hand.focus.as_deref()), ("b.rs", Some("code-t-tab-1")));
    hand.go(Deed::Copy);
    assert_eq!(hand.ask, Some(Ask::Copy("two".into())));
    hand.go(Deed::Pick("a.rs".into()));
    assert_eq!(heard(), vec!["b.rs", "a.rs"]);
    hand.now = "not here".into();
    hand.go(Deed::Copy);
    assert_eq!(hand.ask, Some(Ask::Copy("one".into())));
    let pair = page(|| div![
        codeblock!(files: [("Rust", "let a;"), ("Go", "a := 1")], sync: "both"),
        { let own = share("both", String::new()); p![own.get()] },
        codeblock!(files: [("Rust", "let b;"), ("Go", "b := 1")], sync: "both", bind: { state("Go".to_string()) }),
    ]);
    assert!(text(&pair).contains("let a;") && text(&pair).contains("b := 1"));
}

#[test]
fn steps_move_their_words() {
    let files = [codefile("One", "let a = 1;").lang("rust"), codefile("Two", "let mut a = 1;\nlet b = 2;").lang("rust")];
    let all = track(&files);
    let id = |step: usize, word: &str| all[step].iter().find(|tok| tok.text == word).map(|tok| tok.id);
    assert_eq!(id(0, "a"), id(1, "a"));
    assert!(id(1, "mut").is_some() && id(0, "mut").is_none());
    let back = merge(&all[0], &all[1]);
    assert_eq!(back.iter().filter(|(_, gone)| *gone).count(), all[1].len() - all[0].len());
    assert_eq!(merge(&all[0], &[]).len(), all[0].len());
    let html = page(|| codeblock!(steps: [("One", "First", "let a = 1;"), codefile("Two", "let b = 2;").text("Next").mark(1).focus(1)], lang: "rust", auto: 2, lines));
    assert!(bare(&html).contains("ot-cb-t") && html.contains("aria-current=\"step\"") && html.contains("1 / 2"));
    let scroll = page(|| codeblock!(steps: [("One", "let a = 1;"), ("Two", "let b = 2;")], scroll, head: "none"));
    assert!(scroll.contains("data-as=\"scroll\""));
    let mut p = Codeblock::<()> { steps: Some([("a", "1"), ("b", "2"), ("c", "3")].into()), auto: Some(2.into()), ..Codeblock::default() };
    p.look.set_in("loop", Codeblock::<()>::WORDS);
    let mut hand = Hand::new(p);
    hand.go(Deed::Walk(false));
    assert_eq!(hand.now, "0");
    hand.go(Deed::Play);
    hand.go(Deed::Walk(true));
    hand.go(Deed::Walk(true));
    assert_eq!((hand.now.as_str(), hand.mind.block.from), ("2", Some(1)));
    hand.go(Deed::Walk(true));
    assert_eq!(hand.now, "0");
    hand.act(Deed::Scrolled, Press { scroll: 260.0, ..Press::default() });
    assert_eq!(hand.now, "1");
    hand.act(Deed::Scrolled, Press { scroll: 99999.0, ..Press::default() });
    assert_eq!(hand.now, "2");
    hand.act(Deed::StepKey, Press { key: "ArrowLeft".into(), ..Press::default() });
    assert_eq!(hand.now, "1");
    hand.go(Deed::Step(0));
    assert!(!hand.mind.block.play && hand.mind.said.starts_with("Step 1 of 3"));
}

#[test]
fn copying_knows_what_to_leave() {
    let copy = |p: Codeblock<()>, picks: &[usize]| {
        let mut hand = Hand::new(p);
        picks.iter().for_each(|line| hand.go(Deed::Line(*line)));
        hand.go(Deed::Copy);
        match hand.ask {
            Some(Ask::Copy(text)) => text,
            _ => String::new(),
        }
    };
    let own = |code: &str, lang: &str| Codeblock::<()> { code: Some(code.into()), lang: Some(lang.into()), ..Codeblock::default() };
    assert_eq!(copy(own("$ cargo run\nHello\n$ ls", "console"), &[]), "cargo run\nls");
    assert_eq!(copy(Codeblock { remove: Some(2.into()), ..own("a\nb\nc", "rust") }, &[]), "a\nc");
    assert_eq!(copy(own("a\nb\nc", "rust"), &[2]), "b");
    let mut hand = Hand::new(own("a\nb\nc\nd", "rust"));
    hand.go(Deed::Line(2));
    hand.act(Deed::Line(4), Press { shift: true, ..Press::default() });
    assert_eq!(hand.mind.block.picks, vec![2, 3, 4]);
    hand.act(Deed::Line(3), Press { command: true, ..Press::default() });
    assert_eq!(hand.mind.block.picks, vec![2, 4]);
    hand.go(Deed::Line(1));
    hand.go(Deed::Line(1));
    assert!(hand.mind.block.picks.is_empty());
}

#[test]
fn finding_and_the_tools() {
    assert_eq!(finds("Let let LET", "let"), vec![(0, 3), (4, 7), (8, 11)]);
    assert_eq!(finds("ÄÖ äö", "äö"), vec![(0, 4), (5, 9)]);
    assert_eq!((finds("abc", ""), finds("aaa", "aa").len(), indent("\t  a")), (vec![], 1, 6));
    let html = page(|| codeblock!(RUST, lang: "rust", tools: "wrap numbers find theme download full", themes: ["night", "linen", "auto"], remember: "code"));
    assert_eq!(bare(&html).matches("class=\"ot-cb-tool\"").count(), 6);
    let mut hand = Hand::new(Codeblock { code: Some("a b\na c".into()), title: Some("x/y.txt".into()), save: Some(saver(|name, text| hear(format!("{name}={text}")))), full: Some(teller(|id: String| hear(id))), ..Codeblock::default() });
    hand.go(Deed::Find);
    assert_eq!(hand.focus.as_deref(), Some("code-t-seek"));
    hand.act(Deed::Seek, Press { value: "A".into(), ..Press::default() });
    assert_eq!(hand.kit.found(&hand.mind.block, &hand.now), (0, 2));
    hand.act(Deed::SeekKey, Press { key: "Enter".into(), ..Press::default() });
    assert_eq!(hand.kit.found(&hand.mind.block, &hand.now), (1, 2));
    hand.go(Deed::Next(false));
    hand.go(Deed::Next(true));
    assert_eq!(hand.kit.found(&hand.mind.block, &hand.now), (1, 2));
    hand.act(Deed::SeekKey, Press { key: "Escape".into(), ..Press::default() });
    assert_eq!((hand.mind.block.find.as_ref(), hand.focus.as_deref()), (None, Some("code-t-find")));
    hand.go(Deed::Wrap);
    hand.go(Deed::Numbers);
    hand.go(Deed::Theme);
    assert_eq!((hand.mind.block.wrap, hand.mind.block.numbers, hand.kit.skin(&hand.mind.block)), (Some(true), Some(true), Some("paper")));
    let kept = hand.kit.save(&hand.mind, &hand.now);
    let mut fresh = Mind::default();
    assert_eq!(hand.kit.load(&mut fresh, &kept), hand.now);
    assert_eq!((fresh.block.wrap, fresh.block.numbers, fresh.block.theme), (Some(true), Some(true), Some(1)));
    hand.go(Deed::Download);
    hand.go(Deed::Full);
    assert_eq!(heard(), vec!["y.txt=a b\na c\n", "code-t"]);
}

#[test]
fn output_and_running() {
    let html = page(|| codeblock!("ls", lang: "sh", output: "\u{1b}[32mok\u{1b}[0m done", exit: 0, took: "12 ms", onrun: |_code| {}));
    assert!(html.contains("ot-ik-y\">ok") && html.contains("12 ms") && html.contains("Done") && html.contains(">Run<") | html.contains("Run</button>"));
    let bad = page(|| codeblock!("ls", output: "no", exit: 2));
    assert!(bad.contains("Exit 2") && bad.contains("data-bad"));
    let busy = page(|| codeblock!("ls", onrun: |_code| {}, running: true));
    assert!(busy.contains("aria-disabled=\"true\"") && busy.contains("Running") && busy.contains("aria-busy"));
    assert!(page(|| codeblock!("", loading)).contains("Loading code"));
    assert!(!page(|| codeblock!("ls", output: None::<String>)).contains("Output"));
    let run = Codeblock { code: Some("go".into()), onrun: Some(teller(|code: String| hear(code))), ..Codeblock::default() };
    Hand::new(run).go(Deed::Run);
    assert_eq!(heard(), vec!["go"]);
}

#[test]
fn looks_and_modes() {
    let html = page(|| div![
        codeblock!(RUST, lang: "rust", beam, neon, float), codeblock!(RUST, shot, violet, caption: "A picture"), codeblock!(RUST, glass, theme: "auto", lines),
        codeblock!(RUST, soft, sky, theme: "auto", ruler: 40, guides), codeblock!(RUST, live, max: 6), codeblock!("let a;\nlet b;", type, speed: 40), codeblock!(RUST, raised, print, pill, xl, wrap, start: 1),
    ]);
    assert!(html.contains("data-wait=\"240\"") && html.contains("data-speed=\"25\""));
    assert!(html.contains("data-fx=\"beam neon float\"") && html.contains("ot-cb-shot") && html.contains("ot-cb-caret"));
}

#[test]
fn typing_in_the_editor() {
    assert_eq!(typed("abc", "abXc", 2), (2, 2, "X"));
    assert_eq!(typed("aaa", "aaaa", 1), (1, 1, "a"));
    assert_eq!(typed("aéa", "aéèa", 3), (3, 3, "è"));
    let mut hand = editor("");
    for letter in ["f", "n", " ", "a", "("] {
        hand.put(letter);
    }
    assert_eq!((hand.now.as_str(), hand.caret()), ("fn a()", 5));
    hand.put(")");
    assert_eq!((hand.now.as_str(), hand.caret()), ("fn a()", 6));
    hand.put(" ");
    hand.put("{");
    hand.put("\n");
    assert_eq!((hand.now.as_str(), hand.caret()), ("fn a() {\n    \n}", 13));
    hand.put("\"");
    assert_eq!(hand.now, "fn a() {\n    \"\"\n}");
    hand.back();
    assert_eq!(hand.now, "fn a() {\n    \n}");
    hand.put("x");
    hand.key("Tab");
    assert_eq!((hand.now.as_str(), hand.focus.as_deref()), ("fn a() {\n        x\n}", Some("code-t-text")));
    hand.shifted("Tab");
    assert_eq!(hand.now, "fn a() {\n    x\n}");
    hand.command("/");
    assert_eq!(hand.now, "fn a() {\n    // x\n}");
    hand.command("/");
    assert_eq!(hand.now, "fn a() {\n    x\n}");
    hand.command("a");
    hand.key("Tab");
    assert_eq!(hand.now, "    fn a() {\n        x\n    }");
    hand.command("z");
    assert_eq!(hand.now, "fn a() {\n    x\n}");
    hand.act(Deed::Key, Press { key: "z".into(), command: true, shift: true, ..Press::default() });
    assert_eq!(hand.now, "    fn a() {\n        x\n    }");
    let before = hand.now.clone();
    hand.key("Escape");
    hand.key("Tab");
    assert_eq!((&hand.now, hand.focus.as_ref()), (&before, None));
    for _ in 0..40 {
        hand.command("z");
    }
    assert_eq!(hand.now, "");
}

#[test]
fn small_editor_rules() {
    assert_eq!(unit("a {\n  b\n}"), "  ");
    assert_eq!(unit("a\n\tb"), "\t");
    assert_eq!(unit(""), "    ");
    assert_eq!(smart("it", "it'", 2, "    ").text, "it'");
    assert_eq!(smart("a b", "a (b", 2, "    ").text, "a (b");
    assert_eq!(smart("    ", "    }", 4, "    ").text, "}");
    assert_eq!(smart("  a", "  a\n", 3, "  ").text, "  a\n  ");
    assert_eq!(shift("a\n\nb", 0, 2, "  ", false), "  a\n\n  b");
    assert_eq!(shift(" a\n\tb", 0, 1, "    ", true), "a\nb");
    assert_eq!(comment("a\n  b", 0, 1, "#"), "# a\n#   b");
    assert_eq!((stand_in("", '\r'), stand_in("\n😀}", '\r')), (String::new(), "   \r".to_string()));
    assert_eq!((place("aé\nb", 5), offset("aé\nb", 1, 1), offset("a", 9, 9)), ((1, 1), 5, 1));
}

#[test]
fn an_editor_is_a_field() {
    let html = page(|| {
        let code = state(RUST.to_string());
        codeblock!(bind: code, editable, lang: "rust", lines, title: "main.rs", name: "code", tab: 2, change: move |_code: String| {})
    });
    assert!(html.contains("<textarea") && html.contains("name=\"code\"") && html.contains("aria-label=\"Code editor\"") && html.contains("data-n=\"12\""));
    let empty = page(|| codeblock!("", editable, placeholder: "Write here", label: "Your query", lang: "sql"));
    assert!(empty.contains("Write here") && empty.contains("Your query"));
}

#[test]
fn many_blocks_and_flips() {
    let many = page(|| div![(0..200).map(|at| codeblock!(format!("let a = {at};"), lang: "rust", theme: "auto", mark: 1)).collect::<Vec<Node>>()]);
    assert_eq!(bare(&many).matches("<pre").count(), 200);
    let scope = otttter_reactivity::Scope::new();
    for at in 0..6 {
        scope.render(|| div![(at % 2 == 0).then(|| codeblock!("a", theme: "moss", mark: 1, nocopy)), codeblock!("b")]);
    }
}

#[test]
fn html_stays_small() {
    let small = page(|| codeblock!("let a = 1;", lang: "rust", theme: "night"));
    let rich = page(|| codeblock!(RUST, lang: "rust", theme: "auto", lines, mark: 3));
    assert!(bare(&small).len() < 2800 && small.len() < 9000, "{} {}", bare(&small).len(), small.len());
    assert!(bare(&rich).len() < 4200 && rich.len() < 16000, "{} {}", bare(&rich).len(), rich.len());
}
