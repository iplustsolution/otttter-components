#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::fold::live::{cuts, tied, Deed, Kit, Mood, Outcome, Pane, Poke};
use otttter_components::kit::fold::words::{say, told, FoldWord};
use otttter_components::kit::fold::{clean, number, slug, SKINS};
use otttter_components::kit::many::lister;
use otttter_components::kit::sect::bell;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
    }
    page
}

fn pane(key: &str, title: &str, text: &str) -> Pane {
    Pane { key: key.into(), title: title.into(), text: text.into(), ..Pane::default() }
}

fn three() -> Kit {
    let panes = Vec::from([pane("pay", "Paying", "Any card works"), pane("ship", "Shipping", "Two days"), pane("stop", "Stopping", "Any time")]);
    Kit { uid: "u".into(), panes, live: true, ..Kit::default() }
}

fn poke(value: &str, key: &str) -> Poke {
    Poke { value: value.into(), key: key.into() }
}

fn run(kit: &Kit, mood: &mut Mood, deed: Deed) -> Outcome {
    let mut out = kit.act(mood, &deed, &Poke::default());
    std::mem::take(&mut out.calls).into_iter().for_each(|call| call());
    out
}

fn seen(key: &str, open: bool) -> Deed {
    Deed::Seen(key.into(), open)
}

#[test]
fn sections_open_and_close_as_the_browser_says() {
    let (kit, mut mood) = (three().settle(None), Mood::default());
    run(&kit, &mut mood, seen("pay", true));
    run(&kit, &mut mood, seen("ship", true));
    assert_eq!(kit.opened(&mood), [true, true, false]);
    let before = mood.clone();
    run(&kit, &mut mood, seen("ship", true));
    assert_eq!(mood, before);
    run(&kit, &mut mood, seen("pay", false));
    assert_eq!(kit.opened(&mood), [false, true, false]);
    run(&kit, &mut mood, seen("nobody", true));
    assert_eq!(kit.opened(&mood), [false, true, false]);
}

#[test]
fn single_keeps_one_open_for_each_parent() {
    let mut kit = three();
    kit.single = true;
    kit.panes.push(Pane { parent: Some(2), ..pane("deep", "Deep", "") });
    let (kit, mut mood) = (kit.settle(Some(0)), Mood::default());
    assert_eq!(kit.opened(&mood), [true, false, false, false]);
    run(&kit, &mut mood, seen("stop", true));
    run(&kit, &mut mood, seen("deep", true));
    assert_eq!(kit.opened(&mood), [false, false, true, true]);
    run(&kit, &mut mood, seen("pay", true));
    assert_eq!(kit.opened(&mood), [true, false, false, true]);
}

#[test]
fn a_closed_door_stays_closed() {
    let mut kit = three();
    kit.panes[1].off = true;
    kit.panes[1].open = true;
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    run(&kit, &mut mood, Deed::All);
    assert_eq!(kit.opened(&mood), [true, false, true]);
    assert!(kit.all_open(&mood));
    run(&kit, &mut mood, Deed::All);
    assert_eq!(kit.opened(&mood), [false; 3]);
}

#[test]
fn the_page_is_told_once() {
    let heard = Rc::new(RefCell::new(Vec::<String>::new()));
    let (one, two) = (Rc::clone(&heard), Rc::clone(&heard));
    let mut kit = three();
    kit.change = Some(lister(move |keys: Vec<String>| one.borrow_mut().push(keys.join("+"))));
    kit.onopen = Some(teller(move |key: String| two.borrow_mut().push(format!("open {key}"))));
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    run(&kit, &mut mood, seen("pay", true));
    run(&kit, &mut mood, seen("pay", true));
    run(&kit, &mut mood, seen("pay", false));
    assert_eq!(*heard.borrow(), ["pay", "open pay", ""]);
}

#[test]
fn a_bound_value_is_the_truth() {
    let store = Rc::new(RefCell::new(Vec::from(["ship".to_string()])));
    let (read, write) = (Rc::clone(&store), Rc::clone(&store));
    let mut kit = three();
    kit.tied = Some(tied(move || read.borrow().clone(), move |keys: Vec<String>| *write.borrow_mut() = keys));
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    assert_eq!(kit.opened(&mood), [false, true, false]);
    run(&kit, &mut mood, seen("stop", true));
    assert_eq!(*store.borrow(), ["ship", "stop"]);
    assert_eq!(mood.open, None);
}

#[test]
fn one_can_be_bound_by_its_place() {
    let store = Rc::new(RefCell::new(Some(9_usize)));
    let (read, write) = (Rc::clone(&store), Rc::clone(&store));
    let mut kit = three();
    kit.single = true;
    kit.tied = Some(tied(move || *read.borrow(), move |at: Option<usize>| *write.borrow_mut() = at));
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    assert_eq!(kit.opened(&mood), [false; 3]);
    run(&kit, &mut mood, seen("stop", true));
    assert_eq!(*store.borrow(), Some(2));
    run(&kit, &mut mood, seen("stop", false));
    assert_eq!(*store.borrow(), None);
}

#[test]
fn search_opens_what_matches_and_puts_it_back() {
    let (kit, mut mood) = (three().settle(Some(1)), Mood::default());
    kit.act(&mut mood, &Deed::Type, &poke("any", ""));
    assert_eq!(kit.shown(&mood), [true, false, true]);
    assert_eq!(kit.opened(&mood), [true, false, true]);
    assert_eq!(kit.found(&mood), 2);
    kit.act(&mut mood, &Deed::Type, &poke("shipping", ""));
    assert_eq!(kit.opened(&mood), [false; 3]);
    let out = kit.act(&mut mood, &Deed::Key, &poke("", "Escape"));
    assert_eq!(out.focus.as_deref(), Some("u-find"));
    assert_eq!(kit.opened(&mood), [false, true, false]);
    assert_eq!((mood.asked.as_str(), mood.before.is_none()), ("", true));
}

#[test]
fn show_hides_the_rest_until_more() {
    let mut kit = three();
    kit.show = Some(2);
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    assert_eq!(kit.shown(&mood), [true, true, false]);
    assert!(kit.hiding(&mood));
    let out = run(&kit, &mut mood, Deed::More);
    assert_eq!(out.focus.as_deref(), Some("u-s2"));
    assert!(!kit.hiding(&mood));
}

#[test]
fn a_done_step_closes_and_opens_the_next() {
    let heard = Rc::new(RefCell::new(Vec::new()));
    let tell = Rc::clone(&heard);
    let mut kit = three();
    kit.checklist = true;
    kit.ondone = Some(lister(move |keys: Vec<String>| *tell.borrow_mut() = keys));
    let (kit, mut mood) = (kit.settle(Some(0)), Mood::default());
    let out = run(&kit, &mut mood, Deed::Done("pay".into()));
    assert_eq!(out.focus.as_deref(), Some("u-s1"));
    assert_eq!(kit.opened(&mood), [false, true, false]);
    assert_eq!(kit.tally(&mood), (1, 3));
    run(&kit, &mut mood, Deed::Done("ship".into()));
    run(&kit, &mut mood, Deed::Done("stop".into()));
    assert_eq!(*heard.borrow(), ["pay", "ship", "stop"]);
    assert_eq!(kit.opened(&mood), [false; 3]);
    run(&kit, &mut mood, Deed::Done("ship".into()));
    assert_eq!(kit.tally(&mood), (2, 3));
}

#[test]
fn a_vote_is_told_and_can_change() {
    let heard = Rc::new(RefCell::new(Vec::new()));
    let tell = Rc::clone(&heard);
    let mut kit = three();
    kit.onvote = Some(bell(move |vote: (String, bool)| tell.borrow_mut().push(vote)));
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    for up in [true, true, false] {
        run(&kit, &mut mood, Deed::Vote("pay".into(), up));
    }
    assert_eq!(*heard.borrow(), [("pay".to_string(), true), ("pay".to_string(), false)]);
    assert_eq!(mood.votes.len(), 1);
}

#[test]
fn what_was_open_comes_back() {
    let mut kit = three();
    kit.remember = Some("faq".into());
    let kit = kit.settle(None);
    let mut mood = Mood::default();
    run(&kit, &mut mood, Deed::Done("pay".into()));
    let kept = run(&kit, &mut mood, seen("stop", true)).keep;
    let mut later = Mood::default();
    run(&kit, &mut later, Deed::Wake(kept, String::new()));
    assert_eq!(kit.opened(&later), kit.opened(&mood));
    assert_eq!(kit.finished(&later), [true, false, false]);
    for broken in ["", "\n", "\n\n\n", "gone away\nnobody", "\u{0}"] {
        run(&kit, &mut Mood::default(), Deed::Wake(Some(broken.into()), "#%%%".into()));
    }
}

#[test]
fn an_address_opens_the_way_down() {
    let mut kit = three();
    kit.anchors = true;
    kit.panes.push(Pane { parent: Some(2), ..pane("deep", "Deep", "") });
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    let out = run(&kit, &mut mood, Deed::Wake(None, "#deep".into()));
    assert_eq!(kit.opened(&mood), [false, false, true, true]);
    assert_eq!(out.bring.as_deref(), Some("deep"));
}

#[test]
fn arrows_go_round_the_titles() {
    let mut kit = three();
    kit.arrows = true;
    kit.panes[1].off = true;
    let (kit, mut mood) = (kit.settle(None), Mood::default());
    let mut go = |from: &str, key: &str| kit.act(&mut mood, &Deed::Step(from.into()), &poke("", key)).focus;
    assert_eq!(go("pay", "ArrowDown").as_deref(), Some("u-s2"));
    assert_eq!(go("pay", "ArrowUp").as_deref(), Some("u-s2"));
    assert_eq!(go("stop", "Home").as_deref(), Some("u-s0"));
    assert_eq!(go("pay", "End").as_deref(), Some("u-s2"));
    assert_eq!(go("pay", "x"), None);
    assert_eq!(go("ship", "ArrowDown"), None);
}

#[test]
fn an_empty_list_never_breaks() {
    let (kit, mut mood) = (Kit::default().settle(Some(4)), Mood::default());
    for deed in [Deed::All, Deed::Type, Deed::Key, Deed::Clear, Deed::More, Deed::Done("x".into()), Deed::Step("x".into()), seen("x", true), Deed::Wake(None, "#x".into())] {
        kit.act(&mut mood, &deed, &poke("x", "End"));
    }
    assert_eq!(kit.tally(&mood), (0, 0));
}

#[test]
fn the_same_title_twice_is_two_sections() {
    let kit = Kit { panes: Vec::from([pane("a", "", ""), pane("a", "", ""), pane("a-2", "", "")]), ..Kit::default() }.settle(None);
    assert_eq!(kit.keys(), ["a", "a-2", "a-2-2"]);
}

#[test]
fn names_and_numbers() {
    assert_eq!(slug("Can't I pay, by card?"), "cant-i-pay-by-card");
    assert_eq!(slug("?!"), "section");
    assert_eq!(clean(" two  words\n"), "two-words");
    let said: Vec<String> = ["1", "01", "a", "A", "I", "i"].iter().map(|style| number(style, &[4, 28])).collect();
    assert_eq!(said, ["4.28", "04.28", "d.ab", "D.AB", "IV.XXVIII", "iv.xxviii"]);
}

#[test]
fn found_words_are_cut_out_whole() {
    let piece = |text: &str, lit: bool| (text.to_string(), lit);
    assert_eq!(cuts("Pay by Card", "card"), [piece("Pay by ", false), piece("Card", true)]);
    assert_eq!(cuts("Café", "cafe"), [piece("Café", true)]);
    assert_eq!(cuts("Nothing", ""), [piece("Nothing", false)]);
    assert_eq!(cuts("<b>", "<b>"), [piece("<b>", true)]);
    assert!(cuts("", "x").is_empty());
}

#[test]
fn every_language_has_every_word() {
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        for word in [FoldWord::Search, FoldWord::Expand, FoldWord::Collapse, FoldWord::Mark, FoldWord::Thanks, FoldWord::Link, FoldWord::Loading] {
            assert!(!say(Some(lang), word).trim().is_empty(), "{lang} {word:?}");
        }
        let tally = told(Some(lang), FoldWord::Tally, 2, 7);
        assert!(tally.contains('2') && tally.contains('7') && !tally.contains('{'), "{lang}: {tally}");
    }
    assert_eq!(say(Some("xx"), FoldWord::Yes), "Yes");
}

#[test]
fn plain_sections_need_no_code() {
    let page = page(|| accordion!(single, value: 1, items: [("One", "First"), ("Two", "Second")]));
    assert_eq!(page.matches("<details").count(), 2);
    assert_eq!(page.matches(" open").count(), 1);
    assert_eq!(page.matches("<style").count(), 1);
    assert!(!page.contains("ot-ac-w\""));
}

#[test]
fn own_folds_and_rows_live_together() {
    let page = page(|| accordion!(schema, anchors, level: 3, fold!("Mine", id: "mine", p!["Body"]), items: [foldrow("Row").rows([("Deep", "Down")])]));
    for part in ["id=\"mine\"", "href=\"#row\"", "aria-level=\"4\"", "https://schema.org/FAQPage", "acceptedAnswer"] {
        assert!(page.contains(part), "{part}\n{page}");
    }
}

#[test]
fn text_stays_text_and_bad_addresses_are_dropped() {
    let page = page(|| accordion!(items: [foldrow("<b>x</b>").text("<script>x</script>").picture("javascript:x", "no")]));
    assert!(!page.contains("<b>x") && !page.contains("<script>") && !page.contains("javascript:"), "{page}");
}

#[test]
fn a_tool_makes_it_live() {
    let page = page(|| accordion!(search, expand, checklist, helpful, arrows, lang: "fr", items: [("Un", "Premier"), ("Deux", "Second")]));
    for part in ["type=\"search\"", "role=\"progressbar\"", "Rechercher", "Tout ouvrir", "Marquer comme fait", "data-ac-at=\"on\""] {
        assert!(page.contains(part), "{part}\n{page}");
    }
}

#[test]
fn every_skin_draws() {
    for skin in SKINS {
        assert!(kit::tick::fold_css::sheet(&kit::tick::fold_css::Wants { skin: Some(skin), ..Default::default() }).contains(&format!("[data-ac-skin={skin}]")));
    }
    page(|| accordion!(neon, separate, items: [("One", "First")]));
    page(|| accordion!(paper, lift, title: "Paper", items: [("One", "First")]));
}
