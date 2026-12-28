#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::data::Turn;
use otttter_components::kit::pager::sums::{address, clean, encode, form, found, kept, marked, moved, pages, rows, run, same, slots, typed, Slot, MOST};
use otttter_components::kit::pager::words::{number, word, Word, TONGUES};
use otttter_components::kit::pager::{tied, Deed, Kit};
use otttter_components::kit::sect::{bell, runner};
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Pager;
use otttter_components::{pageitem, pager, Num, Nums};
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
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        assert!(!css.contains("NaN") && !css.contains("FIELD") && !css.contains("COVER"));
    }
    page
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: usize,
}

impl Hand {
    fn new(now: usize, words: &[&'static str], set: impl FnOnce(&mut Pager<()>)) -> Hand {
        let mut p = Pager::<()> { bound: Some(true), ..Default::default() };
        words.iter().for_each(|word| p.look.set_in(word, Pager::<()>::WORDS));
        set(&mut p);
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<usize> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Pager(deed), &press);
        self.now = deeds.value.unwrap_or(self.now);
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn tap(&mut self, deed: Deed) -> usize {
        self.with(deed, Press::default());
        self.now
    }

    fn enter(&mut self, text: &str) -> usize {
        self.with(Deed::Type, Press { value: text.into(), ..Press::default() });
        self.with(Deed::TypeKey, Press { key: "Enter".into(), value: text.into(), ..Press::default() });
        self.now
    }
}

fn shown(now: usize, total: usize, beside: usize, ends: usize) -> String {
    slots(now, total, beside, ends).into_iter().map(|slot| if let Slot::Page(page) = slot { page.to_string() } else { "…".into() }).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_row_of_numbers_keeps_its_width() {
    assert_eq!(shown(1, 7, 1, 1), "1 2 3 4 5 6 7");
    assert_eq!(shown(1, 20, 1, 1), "1 2 3 4 5 … 20");
    assert_eq!(shown(4, 20, 1, 1), "1 2 3 4 5 … 20");
    assert_eq!(shown(5, 20, 1, 1), "1 … 4 5 6 … 20");
    assert_eq!(shown(17, 20, 1, 1), "1 … 16 17 18 19 20");
    assert_eq!(shown(16, 20, 1, 1), "1 … 15 16 17 … 20");
    assert_eq!(shown(10, 20, 1, 0), "… 9 10 11 …");
    assert_eq!(shown(1, 0, 1, 1), "");
    for total in 1..40 {
        for beside in 0..4 {
            for ends in 0..3 {
                let wide = slots(1, total, beside, ends).len();
                for now in 1..=total {
                    let row = slots(now, total, beside, ends);
                    assert_eq!(row.len(), wide, "{now} of {total}, {beside}, {ends}");
                    assert_eq!(row.iter().filter(|slot| **slot == Slot::Page(now)).count(), 1);
                    let numbers: Vec<usize> = row.iter().filter_map(|slot| if let Slot::Page(page) = slot { Some(*page) } else { None }).collect();
                    assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]));
                    assert!(row.iter().all(|slot| matches!(slot, Slot::Page(at) | Slot::Gap(at) if (1..=total).contains(at))));
                }
            }
        }
    }
}

#[test]
fn huge_numbers_never_overflow() {
    assert_eq!(slots(usize::MAX, usize::MAX, usize::MAX, usize::MAX).len(), 50 * 2 + 10 * 2 + 3);
    assert!(!slots(usize::MAX, usize::MAX, 1, 0).is_empty());
    assert_eq!(pages(u64::MAX, 0), usize::try_from(u64::MAX).unwrap_or(usize::MAX));
    assert_eq!(pages(0, 20), 1);
    assert_eq!(pages(41, 20), 3);
    assert_eq!(rows(usize::MAX, usize::MAX, MOST), (MOST, MOST));
    assert_eq!(rows(2, 20, 300), (21, 40));
    assert_eq!(rows(15, 20, 290), (281, 290));
    assert_eq!(rows(1, 20, 0), (0, 0));
    assert!(moved(usize::MAX, usize::MAX, 1) > 1);
    assert_eq!(moved(3, 20, 50), 1);
    assert_eq!(moved(3, 50, 20), 6);
    assert_eq!(run(usize::MAX, usize::MAX, 9).count(), 9);
    assert_eq!(run(1, 3, 9), 1..=3);
    let mut hand = Hand::new(usize::MAX, &["keys", "back"], |p| p.total = Some(Num(f64::INFINITY)));
    hand.tap(Deed::Step(true));
    hand.tap(Deed::Edge(true));
    hand.tap(Deed::Edge(false));
    assert_eq!(hand.now, 1);
}

#[test]
fn addresses_are_built_and_checked() {
    assert_eq!(address("?page=", "5", None).as_deref(), Some("?page=5"));
    assert_eq!(address("#page-{}", "5", Some(20)).as_deref(), Some("#page-5"));
    assert_eq!(address("/blog/{}", "5", Some(20)).as_deref(), Some("/blog/5?per=20"));
    assert_eq!(address("/a?page={}&rows={size}#top", "5", Some(20)).as_deref(), Some("/a?page=5&rows=20#top"));
    assert_eq!(address("/a?page={}#top", "5", Some(20)).as_deref(), Some("/a?page=5&per=20#top"));
    for bad in ["javascript:alert(1)//{}", " java\nscript:alert(1)", "JAVASCRIPT:{}", "data:text/html,{}", "vbscript:{}", "\u{1}javascript:{}"] {
        assert_eq!(address(bad, "1", None), None, "{bad}");
    }
    assert_eq!(clean("  /a\u{0}b "), Some("/ab".into()));
    assert_eq!(encode("a b&c=é"), "a%20b%26c%3D%C3%A9");
    let made = form("/blog?tag=a%20b&page=", None).unwrap();
    assert_eq!((made.action.as_str(), made.name.as_str(), made.fields), ("/blog", "page", vec![("tag".to_string(), "a b".to_string())]));
    assert!(form("/blog/{}", None).is_none() && form("#page-{}", None).is_none());
    assert_eq!(form("?p={}", Some(50)).unwrap().fields, vec![("per".to_string(), "50".to_string())]);
}

#[test]
fn the_page_is_found_in_an_address() {
    assert_eq!(found("/blog?page=", "https://a.b/blog?tag=x&page=7#top"), Some(7));
    assert_eq!(found("/blog/{}", "/blog/12?x=1"), Some(12));
    assert_eq!(found("/blog?page=", "/blog"), None);
    assert_eq!(found("/blog?page=", "/blog?page=0"), None);
    assert!(same("/docs/install/", "/docs/install?x=1") && !same("", ""));
    assert_eq!(marked("/a?page=3&q=1#x", "page", 4), "/a?q=1&page=4#x");
    assert_eq!(marked("/a?page=3", "page", 1), "/a");
}

#[test]
fn typed_and_kept_texts_are_read_with_care() {
    assert_eq!(typed(" 1,200 ", 5000), Some(1200));
    for bad in ["", "0", "-3", "abc", "3x", "99999999999999999999999999", "5001"] {
        assert_eq!(typed(bad, 5000), None, "{bad}");
    }
    assert_eq!(kept("3:50"), (Some(3), Some(50)));
    assert_eq!(kept("x:0"), (None, None));
    assert_eq!(kept(""), (None, None));
}

#[test]
fn every_language_says_every_word() {
    for (lang, all) in TONGUES {
        assert_eq!(all.split('|').count(), Word::Skip as usize + 1, "{lang}");
        assert!(all.split('|').all(|word| !word.is_empty()), "{lang}");
        assert!(word(Some(lang), Word::Of).contains("{n}") && word(Some(lang), Word::Of).contains("{m}"), "{lang}");
    }
    assert_eq!(word(Some("de-AT"), Word::Next), "Weiter");
    assert_eq!(word(Some("xx"), Word::Next), "Next");
    assert_eq!(number(None, 1_234_567), "1,234,567");
    assert_eq!(number(Some("de"), 1_234), "1.234");
}

#[test]
fn moving_stops_at_the_ends_and_skips_shut_pages() {
    let mut hand = Hand::new(1, &[], |p| {
        p.pages = Some(Num(5.0));
        p.off = Some(Nums(vec![2.0, 5.0]));
        p.change = Some(bell(hear));
    });
    assert_eq!(hand.tap(Deed::Step(false)), 1);
    assert_eq!(hand.tap(Deed::Step(true)), 3);
    assert_eq!(hand.tap(Deed::Go(2)), 3);
    assert_eq!(hand.tap(Deed::Go(4)), 4);
    assert_eq!(hand.tap(Deed::Step(true)), 4);
    assert_eq!(hand.tap(Deed::Go(99)), 4);
    assert_eq!(heard(), ["3", "4"]);
}

#[test]
fn keys_rest_while_someone_types() {
    let mut hand = Hand::new(3, &["keys", "jump"], |p| {
        p.pages = Some(Num(9.0));
        p.hotkey = Some("g".into());
    });
    assert_eq!(hand.kit.hotkeys().len(), 5);
    assert_eq!(hand.tap(Deed::Key(true)), 4);
    hand.tap(Deed::Busy(true));
    assert_eq!(hand.tap(Deed::Key(true)), 4);
    assert_eq!(hand.tap(Deed::Edge(true)), 4);
    assert!(hand.with(Deed::Seek, Press::default()).focus.is_none());
    hand.tap(Deed::Busy(false));
    assert_eq!(hand.tap(Deed::Edge(true)), 9);
    assert_eq!(hand.with(Deed::Seek, Press::default()).focus.as_deref(), Some("o1-to"));
    let arabic = Hand::new(3, &["keys"], |p| p.lang = Some("ar".into()));
    assert_eq!(arabic.kit.hotkeys()[0], ("left".to_string(), Act::Pager(Deed::Key(true))));
}

#[test]
fn the_jump_box_goes_or_says_why_not() {
    let mut hand = Hand::new(3, &["jump", "back"], |p| p.pages = Some(Num(40.0)));
    assert_eq!(hand.enter("41"), 3);
    assert!(hand.mind.pager.bad && hand.mind.pager.typed == "41");
    assert_eq!(hand.enter("30"), 30);
    assert!(!hand.mind.pager.bad && hand.mind.pager.typed.is_empty());
    assert_eq!(hand.mind.pager.from, Some(3));
    assert_eq!(hand.tap(Deed::Back), 3);
    assert_eq!(hand.mind.pager.from, None);
    hand.tap(Deed::Go(20));
    let old = hand.mind.stamp;
    hand.tap(Deed::Go(30));
    hand.tap(Deed::Fade(old));
    assert_eq!(hand.mind.pager.from, Some(20));
    hand.tap(Deed::Fade(hand.mind.stamp));
    assert_eq!(hand.mind.pager.from, None);
}

#[test]
fn another_size_keeps_the_first_row() {
    let mut hand = Hand::new(3, &[], |p| {
        p.total = Some(Num(300.0));
        p.sizes = Some(Nums(vec![50.0, 20.0, 20.0, 0.0]));
        p.per = Some(Num(20.0));
        p.onsize = Some(bell(|size| hear(format!("size {size}"))));
        p.change = Some(bell(|page| hear(format!("page {page}"))));
    });
    assert_eq!(hand.tap(Deed::Size(50)), 1);
    assert_eq!(heard(), ["size 50", "page 1"]);
    assert_eq!(hand.kit.save(&hand.mind, &hand.now), "1:50");
    hand.tap(Deed::Size(50));
    assert!(heard().is_empty());
    let mut mind = Mind::default();
    assert_eq!(hand.kit.load(&mut mind, "9:50"), 6);
    assert_eq!(mind.pager.size, Some(50));
    assert_eq!(hand.kit.load(&mut Mind::default(), "9:33"), 9);
    let mut bound = Hand::new(3, &[], |p| {
        p.total = Some(Num(300.0));
        p.tie = Some(tied(20, |size| hear(format!("bound {size}"))));
    });
    bound.tap(Deed::Size(10));
    assert_eq!((bound.now, heard()), (5, vec!["bound 10".to_string()]));
}

#[test]
fn loading_more_never_runs_past_the_end() {
    let mut hand = Hand::new(1, &["infinite"], |p| {
        p.pages = Some(Num(4.0));
        p.auto = Some(Num(2.0));
        p.onmore = Some(runner(|| hear("more")));
    });
    assert_eq!(hand.tap(Deed::Near), 2);
    assert_eq!(hand.tap(Deed::Near), 3);
    assert_eq!(hand.tap(Deed::Near), 3);
    assert_eq!(hand.tap(Deed::More), 4);
    assert_eq!(hand.tap(Deed::More), 4);
    assert_eq!(heard().len(), 3);
    let mut busy = Hand::new(1, &["more"], |p| {
        p.pages = Some(Num(4.0));
        p.loading = Some(true);
    });
    assert_eq!(busy.tap(Deed::More), 1);
    let mut open = Hand::new(1, &["more", "cursor"], |p| p.after = Some("x".into()));
    assert_eq!(open.tap(Deed::More), 2);
}

#[test]
fn links_ask_for_the_address() {
    let mut hand = Hand::new(3, &["keys"], |p| {
        p.bound = None;
        p.pages = Some(Num(9.0));
        p.href = Some("/blog?page=".into());
    });
    let deeds = hand.with(Deed::Key(true), Press::default());
    assert_eq!((deeds.value, deeds.ask), (None, Some(Ask::See("go".into(), "/blog?page=4".into()))));
    let mut stopped = Hand::new(3, &["disabled"], |p| p.pages = Some(Num(9.0)));
    assert_eq!(stopped.tap(Deed::Go(5)), 3);
}

#[test]
fn plain_links_work_without_webassembly() {
    let html = page(|| pager!(page: 3, pages: 12, href: "/blog?page="));
    assert!(html.contains("href=\"/blog?page=4\"") && html.contains("rel=\"next\"") && html.contains("rel=\"prev\""));
    assert!(html.contains("aria-current=\"page\"") && html.contains("aria-label=\"Pagination\"") && html.contains("aria-label=\"Page 12\""));
    assert!(!html.contains("<button"));
    let first = page(|| pager!(page: 1, pages: 2, href: "/blog?page="));
    assert!(first.contains("aria-disabled=\"true\"") && !first.contains("page=0"));
    let jump = page(|| pager!(page: 3, pages: 12, href: "/blog?tag=x&page=", jump, sizes: [10, 20]));
    assert!(jump.contains("method=\"get\"") && jump.contains("name=\"tag\"") && jump.contains("name=\"page\"") && jump.contains("popover=\"auto\""));
    let unsafe_link = page(|| pager!(page: 1, pages: 3, href: "javascript:alert({})"));
    assert!(!unsafe_link.contains("javascript:"));
}

#[test]
fn items_name_the_pages_and_find_the_current_one() {
    let html = page(|| pager!(items: [pageitem("Install", "/docs/install"), pageitem("Usage", "/docs/usage"), pageitem("Themes", "/docs/themes").text("Colors")], here: "/docs/usage?x=1", cards));
    assert!(html.contains("href=\"/docs/install\"") && html.contains("href=\"/docs/themes\"") && html.contains("Colors") && !html.contains("href=\"/docs/usage\""));
    let bad = page(|| pager!(items: [("One", "javascript:alert(1)"), ("Two", "/two")], page: 2));
    assert!(!bad.contains("javascript:"));
}

#[test]
fn summaries_and_languages() {
    let html = page(|| pager!(page: 2, total: 300, per: 20, range, what: "orders"));
    assert!(html.contains("Showing 21–40 of 300 orders"));
    let none = page(|| pager!(total: 0, range));
    assert!(none.contains("Nothing to show"));
    let own = page(|| pager!(page: 2, total: 1300, per: 20, summary: "{from} to {to} of {total}, page {page} of {pages} {x}"));
    assert!(own.contains("21 to 40 of 1,300, page 2 of 65 {x}"));
    let arabic = page(|| pager!(page: 2, pages: 9, lang: "ar"));
    assert!(arabic.contains("dir=\"rtl\""));
}

#[test]
fn every_form_draws_clean_html() {
    let forms: [fn() -> Node; 12] = [
        || pager!(bind: state(2usize), pages: 9),
        || pager!(bind: state(2usize), pages: 9, simple, outline),
        || pager!(bind: state(2usize), pages: 30, dots),
        || pager!(bind: state(2usize), pages: 9, progress),
        || pager!(bind: state(2usize), pages: 90, progress, holo),
        || pager!(bind: state(2usize), pages: 90, compact),
        || pager!(bind: state(2usize), pages: 90, scrub),
        || pager!(bind: state(2usize), pages: 1, scrub),
        || pager!(bind: state(2usize), pages: 9, more, loading),
        || pager!(bind: state(9usize), pages: 9, infinite),
        || pager!(cursor, before: "", after: "abc", onturn: move |_| {}),
        || pager!(bind: state(2usize), pages: 90, jump, sizes: [10, 20], keys, leap, edges, back, sticky, split, remember: "x", address, top: "list"),
    ];
    for form in forms {
        page(form);
    }
}

#[test]
fn other_components_can_lend_their_page() {
    let html = page(|| {
        let turn = Turn::new(2, "", None, |_| {});
        pager!(bind: turn.clone(), pages: 4, simple, label: "Rows")
    });
    assert!(html.contains("aria-label=\"Rows\"") && html.contains("Previous"));
}
