#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::toc::plan::{address, found, key, lines, parents, shown, Line, Mood, Teller};
use otttter_components::kit::toc::words::{say, Word, TONGUES};
use otttter_components::kit::toc::TocItems;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        assert!(!css.contains("CALM"));
    }
    page
}

fn book() -> Vec<Line> {
    lines(TocItems::from([("Start", "#start", 1), ("Install", "#install", 2), ("Cargo", "#cargo", 3), ("Run", "#run", 2), ("End", "#end", 1)]).0, None, None)
}

fn teller(folded: bool, local: bool) -> Teller {
    Teller { uid: "u".into(), lines: book(), folded, local, onpick: None }
}

#[test]
fn rows_know_their_parts_numbers_and_links() {
    let book = book();
    assert_eq!(book.iter().map(|line| line.number.as_str()).collect::<Vec<_>>(), ["1", "1.1", "1.1.1", "1.2", "2"]);
    assert_eq!(book.iter().map(|line| line.last).collect::<Vec<_>>(), [3, 2, 2, 3, 4]);
    assert_eq!(book.iter().map(|line| line.above).collect::<Vec<_>>(), [None, Some(0), Some(1), Some(0), None]);
    let made = lines(TocItems::from(["Every setting", "Bad", "Out"]).0, Some(&Strs::from(["", "javascript:alert(1)", "/guide"][1..].to_vec())), None);
    assert_eq!(made[0].href, None);
    assert_eq!((made[1].href.as_deref(), made[1].id.as_str()), (Some("/guide"), ""));
    assert_eq!((made[2].href.as_deref(), made[2].id.as_str()), (Some("#out"), "out"));
    let deep = lines(TocItems::from(["A", "B", "C"]).0, None, Some(&Nums::from([9, 0, 3])));
    assert_eq!(deep.iter().map(|line| line.level).collect::<Vec<_>>(), [6, 1, 3]);
    assert!(lines(vec![tocitem("Later").disabled()], None, None)[0].href.is_none());
}

#[test]
fn folding_and_finding_choose_the_rows() {
    let book = book();
    assert_eq!(shown(&book, &[], ""), [0, 1, 2, 3, 4]);
    assert_eq!(shown(&book, &[key(&book[1])], ""), [0, 1, 3, 4]);
    assert_eq!(shown(&book, &parents(&book), ""), [0, 4]);
    assert_eq!(shown(&book, &parents(&book), "CARGO"), [0, 1, 2]);
    assert_eq!(shown(&book, &[], "zebra"), Vec::<usize>::new());
    assert_eq!(found("Größe ändern", "ÄND"), Some((8, 12)));
    assert_eq!(found("Install", " "), None);
    assert_eq!(found("aab", "ab"), Some((1, 3)));
}

#[test]
fn a_press_changes_the_list() {
    let mood = Mood::default();
    let hear = |teller: &Teller, mood: &Mood, name: &str, key: &str, value: &str| teller.hear(mood, name, key, value).unwrap();
    let open = teller(false, false);
    let (one, _) = hear(&open, &mood, "fold:0", "", "");
    assert_eq!(one.shut, Some(vec!["1 Start".to_string()]));
    assert_eq!(hear(&open, &one, "fold:0", "", "").0.shut, Some(Vec::new()));
    assert_eq!(hear(&open, &one, "all", "", "").0.shut, Some(Vec::new()));
    assert_eq!(hear(&open, &mood, "all", "", "").0.shut.map(|shut| shut.len()), Some(2));
    assert_eq!(hear(&teller(true, false), &mood, "fold:0", "", "").0.shut, Some(vec!["1.1 Install".to_string()]));

    let (typed, _) = hear(&open, &mood, "find", "", "run");
    assert_eq!(typed.find, "run");
    assert_eq!(hear(&open, &typed, "enter", "Enter", "").1.go.as_deref(), Some("run"));
    assert_eq!(hear(&open, &typed, "enter", "Escape", "").0.find, "");
    assert_eq!(hear(&open, &typed, "wipe", "", "").1.focus.as_deref(), Some("u-find"));

    let (up, _) = hear(&open, &mood, "open", "", "");
    assert!(up.open);
    let (down, wish) = hear(&open, &up, "key", "Escape", "");
    assert_eq!((down.open, wish.focus.as_deref()), (false, Some("u-pill")));
    let (gone, wish) = hear(&open, &up, "pick:3", "", "");
    assert_eq!((gone.open, wish.pick, wish.go), (false, Some(3), None));
    assert_eq!(hear(&teller(false, true), &up, "pick:3", "", "").1.go.as_deref(), Some("run"));
    assert_eq!(hear(&open, &mood, "copy:4", "", "").1.copy.as_deref(), Some("#end"));
    assert!(["tell", "size:3", "far", "resume", "bye", "fold:99", "copy:x"].iter().all(|name| open.hear(&mood, name, "", "").is_none()));
}

#[test]
fn a_copied_link_is_a_whole_address() {
    assert_eq!(address("https://a.dev/guide?x=1#old", "#new"), "https://a.dev/guide?x=1#new");
    assert_eq!(address("https://a.dev/guide", "/docs#a"), "https://a.dev/docs#a");
    assert_eq!(address("https://a.dev/guide", "https://b.dev/#a"), "https://b.dev/#a");
}

#[test]
fn headings_come_from_markdown_and_from_a_page() {
    let text = "# Title\n\n## Set up\n\n### Set up\n\n## Run `it`";
    let made = TocItems::markdown(text);
    assert_eq!(made.0.iter().map(|item| (item.text.as_str(), item.href.as_deref().unwrap(), item.level.unwrap())).collect::<Vec<_>>(), [
        ("Set up", "#set-up", 1),
        ("Set up", "#set-up-2", 2),
        ("Run it", "#run-it", 1)
    ]);
    assert!(TocItems::markdown("No headings").0.is_empty());
    let html = page(|| {
        let mut post = article![h2!["Pack ", em!["light"]], h3![id: "mine", "Shoes"]];
        let list = toc!(inline, from: &mut post);
        div![list, post]
    });
    assert!(html.contains("href=\"#pack-light\"") && html.contains("id=\"pack-light\""), "{html}");
    assert!(html.contains("href=\"#mine\"") && html.contains("id=\"mine\""), "{html}");
}

#[test]
fn a_plain_list_is_links_and_css() {
    let html = page(|| toc!(items: ["Intro", "Every setting"], hrefs: ["#start"]));
    assert!(html.starts_with("<nav") && html.contains("aria-label=\"On this page\"") && html.contains("lg:sticky"), "{html}");
    assert!(html.contains("href=\"#start\"") && html.contains("href=\"#every-setting\""), "{html}");
    assert!(html.contains("data-tc-native") && html.contains(":target-current") && !html.contains("aria-current=") && !html.contains("ot-rb"), "{html}");
    assert!(!page(|| toc!(inline, items: ["Intro"])).contains("lg:sticky"));
    assert!(!page(|| toc!(inline, title: "", items: ["Intro"])).contains("ot-tc-title\""));
    assert!(!page(|| toc!(inline, items: ["Intro"], link_class: "border-l")).contains("ot-tc-rail\""));
}

#[test]
fn the_current_heading_is_marked_once() {
    let html = page(|| toc!(inline, active: 1, progress, items: ["A", "B", "C"]));
    assert_eq!(html.matches("aria-current=\"location\"").count(), 1);
    assert!(html.contains("--tc-p:0.5") && !html.contains("data-tc-eye=") && !html.contains("ot-rb"), "{html}");
    assert_eq!(html.matches("data-tc-past=").count(), 1);
    let far = page(|| toc!(inline, active: 9, items: ["A", "B"]));
    assert!(!far.contains("aria-current="), "{far}");
    let shut = page(|| toc!(inline, folded, active: 1, items: [("A", "#a", 1), ("B", "#b", 2), ("C", "#c", 1)]));
    assert_eq!(shut.matches("data-tc-at=\"").count(), 2);
    assert_eq!(shut.matches("aria-current=\"location\"").count(), 1);
}

#[test]
fn spying_measures_every_heading() {
    let html = page(|| toc!(inline, spy, trail, collapse, percent, items: [("A", "#a", 1), ("B", "#b", 2), ("C", "#c", 1)], minutes: 5));
    assert!(html.contains("data-tc-eye") && html.contains("data-rb-k=") && html.contains("view-timeline"), "{html}");
    assert!(html.contains("--tc-t:clamp(0,var(--rb-now) - 2,1)") && html.contains("--tc-show:clamp(0,min(var(--rb-now) - 0 + 1,1 - var(--rb-now) + 1),1)"), "{html}");
    assert!(!html.contains("class=\"ot-rb-body\"") && html.contains("min left"), "{html}");
    let still = page(|| toc!(inline, progress, items: ["A", "B"]));
    assert!(still.contains("data-tc-eye") && !still.contains("ot-rb-tell\""), "{still}");
}

#[test]
fn an_awake_list_marks_the_first_heading() {
    let scope = otttter_reactivity::Scope::new();
    let view = || toc!(inline, spy, items: ["A", "B"]);
    scope.render(view);
    scope.run_effects();
    let html = scope.render(view).to_string();
    assert!(html.contains("class=\"ot-tc-a\" href=\"#a\" aria-current=\"location\""), "{html}");
    assert_eq!(html.matches("aria-current=\"location\"").count(), 1);
}

#[test]
fn every_shape_and_tool_follows_the_rules() {
    let html = page(|| div![
        toc!(inline, folds, search, share, top, items: [("A", "#a", 1), ("B", "#b", 2)], lang: "de"),
        toc!(inline, compact, phone: "bar", items: ["C", "D"], percent),
        toc!(phone: "button", items: ["E", "F"], bind: state(0usize)),
        toc!(minimap, items: ["G", "H"], active: 0),
        toc!(scroller: "box", items: ["I", "J"], keys, remember: "place"),
        div![id: "box"],
    ]);
    assert!(html.contains("Auf dieser Seite") && html.contains("Überschrift suchen") && html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("data-tc-phone=\"bar\"") && html.contains("data-tc-phone=\"button\"") && html.contains("max-width:1023.98px"), "{html}");
}

#[test]
fn it_speaks_fifteen_languages() {
    for (code, words) in TONGUES {
        assert_eq!(words.split('|').count(), 8, "{code}");
        assert!(say(Some(code), Word::Copy).contains("{x}") && say(Some(code), Word::Parts).contains("{x}"), "{code}");
    }
    assert_eq!(say(Some("pt-BR"), Word::Title), "Nesta página");
    assert_eq!(say(Some("xx"), Word::Title), "On this page");
}
