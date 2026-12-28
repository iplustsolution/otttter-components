#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::trail::route::{decoded, from_path, titled};
use otttter_components::kit::trail::words::{about, word, TrailWord};
use otttter_components::kit::trail::{destination, walk, Stop};
use otttter_components::{crumb, crumbs, icons, CrumbSet};
use otttter_components_check::html::{Element, Page};
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
            assert_eq!(css.matches(open).count(), css.matches(close).count(), "{css}");
        }
        assert!(!css.contains("@N") && !css.contains("@W"), "{css}");
    }
    assert!(!page.contains(" style=") && !page.contains("data-bc-"), "{page}");
    page
}

fn count(html: &str, wanted: impl Fn(&Element) -> bool) -> usize {
    Page::parse(html).elements.iter().filter(|element| wanted(element)).count()
}

fn links(html: &str) -> Vec<String> {
    Page::parse(html).elements.iter().filter(|element| element.tag == "a").filter_map(|element| element.attr("href").map(String::from)).collect()
}

#[test]
fn a_plain_trail_is_links_and_the_page_you_are_on() {
    let html = page(|| crumbs!(items: ["Home", "Docs", "Button"], hrefs: ["/", "/docs"]));
    assert_eq!(links(&html), ["/", "/docs"]);
    assert_eq!(count(&html, |element| element.tag == "span" && element.attr("aria-current") == Some("page")), 1);
    assert_eq!(count(&html, |element| element.tag == "nav" && element.attr("aria-label") == Some("Breadcrumb")), 1);
    assert_eq!(count(&html, |element| element.tag == "button"), 0);
}

#[test]
fn a_text_without_a_link_keeps_its_old_address() {
    assert_eq!(links(&page(|| crumbs!(items: ["Home", "Docs"]))), ["#"]);
    assert!(links(&page(|| crumbs!(items: [crumb("Home"), crumb("Docs")]))).is_empty());
}

#[test]
fn the_list_can_come_first() {
    assert_eq!(links(&page(|| crumbs!(["Work", "Plan"], hrefs: ["/work"]))), ["/work"]);
}

#[test]
fn a_dangerous_address_is_only_text() {
    let html = page(|| crumbs!(items: [crumb("A").href("javascript:alert(1)"), crumb("B").href(" java\nscript:x"), crumb("<b>C</b>")]));
    assert!(links(&html).is_empty() && !html.contains("<b>C"), "{html}");
}

#[test]
fn more_than_three_levels_fold_on_phones() {
    let html = page(|| crumbs!(items: ["A", "B", "C", "D"], hrefs: ["/a", "/b", "/c"]));
    assert_eq!(count(&html, |element| element.has("data-mid")), 2);
    assert_eq!(count(&html, |element| element.has("data-only")), 1);
    assert_eq!(count(&html, |element| element.has("popover")), 1);
    let html = page(|| crumbs!(items: ["A", "B", "C", "D"], hrefs: ["/a", "/b", "/c"], wrap));
    assert_eq!(count(&html, |element| element.has("popover")), 0);
}

#[test]
fn max_keeps_the_first_and_the_last_levels() {
    let html = page(|| crumbs!(items: ["A", "B", "C", "D", "E"], hrefs: ["/a", "/b", "/c", "/d"], max: 3, seo));
    assert_eq!(links(&html), ["/a", "/b", "/c", "/d", "/d"]);
    assert_eq!(count(&html, |element| element.has("data-wide")), 1);
    assert_eq!(count(&html, |element| element.attr("itemprop") == Some("position")), 5);
    assert_eq!(count(&html, |element| element.attr("itemprop") == Some("name")), 5);
    let html = page(|| crumbs!(items: ["A", "B", "C"], hrefs: ["/a", "/b"], max: 0));
    assert_eq!(links(&html), ["/a", "/b"]);
    assert_eq!(count(&html, |element| element.has("popover")), 1);
}

#[test]
fn a_level_can_open_its_neighbours() {
    let html = page(|| crumbs!(items: [crumb("Acme").menu([crumb("Acme"), crumb("Birch").href("/birch")]), crumb("Web").href("/web").menu(["Web", "App"]), crumb("Main")]));
    assert_eq!(count(&html, |element| element.has("popover")), 2);
    assert_eq!(count(&html, |element| element.has("popovertarget")), 2);
    assert_eq!(count(&html, |element| element.attr("aria-current") == Some("true")), 2);
    assert_eq!(links(&html), ["/birch", "/web"]);
}

#[test]
fn a_trail_with_a_callback_is_made_of_buttons() {
    let html = page(|| crumbs!(items: ["A", "B", "C"], onpick: |_id: String| {}));
    assert_eq!(count(&html, |element| element.tag == "button"), 2);
    assert!(links(&html).is_empty());
}

#[test]
fn the_back_form_names_the_level_above() {
    let html = page(|| crumbs!(items: ["Home", "Shop", "Shoes"], hrefs: ["/", "/shop"], back_only));
    assert_eq!(links(&html), ["/shop"]);
    assert_eq!(count(&html, |element| element.attr("aria-label") == Some("Back to Shop")), 1);
    let html = page(|| crumbs!(items: ["Home"], back_only));
    assert_eq!(count(&html, |element| element.attr("aria-current") == Some("page")), 1);
}

#[test]
fn every_form_passes_the_rules() {
    page(|| crumbs!());
    page(|| crumbs!(loading, bar));
    page(|| crumbs!(path: "/a/b/c/d", home, copy, edit, keys, here, scroll, terminal, sticky));
    page(|| crumbs!(items: ["Home", "A very long name of a page that nobody can read"], cut: 12, middle, fit, neon, metro, xl));
    page(|| crumbs!(items: ["Home", "Now"], icon: icons::folder(), sep: "→", start: "Path", end: "3 files", glass, pill, lang: "ar"));
    page(|| crumbs!(items: ["Home"], p!["Own"], span!["Last"], ribbon, gradient, rose));
}

#[test]
fn many_kinds_of_lists_are_taken() {
    let words = vec![String::from("a"), String::from("b")];
    for set in [CrumbSet::from(&words), CrumbSet::from(words.as_slice()), CrumbSet::from(["a", "b"]), CrumbSet::from(&["a", "b"]), CrumbSet::from(words.clone())] {
        assert_eq!(set.0.iter().map(|item| item.label.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }
}

#[test]
fn an_address_becomes_a_trail() {
    let names = [("ui".to_string(), "Components".to_string()), ("en".to_string(), String::new())];
    let items = from_path("/en/ui/tab-bar/?q=1#top", "Home", &names);
    let seen: Vec<(&str, &str)> = items.iter().map(|item| (item.label.as_str(), item.href.as_deref().unwrap_or_default())).collect();
    assert_eq!(seen, [("Home", "/"), ("Components", "/en/ui"), ("Tab bar", "/en/ui/tab-bar")]);
    let odd = from_path("//evil.com/../%zz/%E4%BD%A0", "Home", &[]);
    assert_eq!(odd.iter().map(|item| item.label.as_str()).collect::<Vec<_>>(), ["Home", "Evil.com", "%zz", "你"]);
    assert_eq!(odd[1].href.as_deref(), Some("/evil.com"));
}

#[test]
fn names_are_read_from_segments() {
    assert_eq!(titled("getting-started_now"), "Getting started now");
    assert_eq!(titled("--"), "--");
    assert_eq!(decoded("a%20b%0Ac%"), "a bc%");
}

#[test]
fn a_typed_path_never_leaves_the_site() {
    assert_eq!(destination(" docs/ui ").as_deref(), Some("/docs/ui"));
    assert_eq!(destination("//evil.com").as_deref(), Some("/evil.com"));
    assert_eq!(destination("/\\evil.com").as_deref(), Some("/evil.com"));
    assert_eq!(destination("https://evil.com"), None);
    assert_eq!(destination("  "), None);
}

#[test]
fn arrows_walk_the_bar_and_the_menu() {
    let stop = |id: &str, group, into| Stop { id: id.into(), group, into };
    let stops = [stop("a", 0, None), stop("more", 0, Some(1)), stop("x", 1, None), stop("y", 1, None), stop("b", 0, None)];
    let go = |at, key| walk(&stops, at, key);
    assert_eq!(go(0, "ArrowRight").as_deref(), Some("more"));
    assert_eq!(go(1, "ArrowRight").as_deref(), Some("b"));
    assert_eq!(go(4, "ArrowRight"), None);
    assert_eq!(go(4, "Home").as_deref(), Some("a"));
    assert_eq!(go(1, "ArrowDown").as_deref(), Some("x"));
    assert_eq!(go(2, "ArrowUp").as_deref(), Some("y"));
    assert_eq!(go(3, "ArrowDown").as_deref(), Some("x"));
    assert_eq!(go(0, "ArrowDown"), None);
    assert_eq!(go(9, "Home"), None);
}

#[test]
fn it_speaks_fifteen_languages() {
    for lang in ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"] {
        assert!(!word(Some(lang), TrailWord::Loading).is_empty(), "{lang}");
        assert!(about(Some(lang), TrailWord::Back, "Shop").contains("Shop"), "{lang}");
    }
    assert_eq!(word(Some("pt-BR"), TrailWord::Home), "Início");
    assert_eq!(word(Some("xx"), TrailWord::Home), "Home");
}
