#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::skip::{landed, words};
use otttter_components::kit::Skiplink;
use otttter_components::{icons, skiplink, skipto};
use otttter_components_check::html::{Element, Page};
use otttter_components_check::rules;

const TONGUES: [&str; 15] = ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"];

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
            assert_eq!(css.matches(open).count(), css.matches(close).count(), "{css}");
        }
    }
    assert!(!page.contains(" style="), "{page}");
    page
}

fn links(html: &str) -> Vec<Element> {
    Page::parse(html).elements.into_iter().filter(|element| element.tag == "a").collect()
}

fn hrefs(html: &str) -> Vec<String> {
    links(html).iter().map(|link| link.attr("href").unwrap_or_default().to_string()).collect()
}

fn classes(html: &str, tag: &str) -> Vec<String> {
    let page = Page::parse(html);
    let found = page.elements.iter().find(|element| element.tag == tag).expect("the element");
    found.attr("class").unwrap_or_default().split_whitespace().map(String::from).collect()
}

fn has(classes: &[String], class: &str) -> bool {
    classes.iter().any(|known| known == class)
}

#[test]
fn the_plain_link_is_one_hidden_link() {
    let html = page(|| skiplink!());
    assert_eq!(hrefs(&html), ["#main"]);
    assert!(html.contains("Skip to content"), "{html}");
    let all = classes(&html, "a");
    for class in ["fixed", "left-4", "top-4", "-translate-y-24", "opacity-0", "focus:translate-y-0", "focus:opacity-100", "bg-stone-950"] {
        assert!(has(&all, class), "{class} in {all:?}");
    }
    assert!(!has(&all, "pointer-events-none"));
    let bare = page(|| skiplink!(quiet));
    assert!(!bare.contains("<style") && bare.len() < 1000, "{} {bare}", bare.len());
}

#[test]
fn your_classes_still_win() {
    let all = classes(&page(|| skiplink!("Go", to: "settings", class: "static translate-y-0 opacity-100")), "a");
    for gone in ["fixed", "-translate-y-24", "opacity-0"] {
        assert!(!has(&all, gone), "{gone} in {all:?}");
    }
    let all = classes(&page(|| skiplink!("Go", class: "rounded-full bg-orange-600 text-white dark:bg-orange-400")), "a");
    assert!(!has(&all, "bg-stone-950") && !has(&all, "rounded-lg") && !has(&all, "dark:bg-white"), "{all:?}");
}

#[test]
fn a_target_is_an_id_or_an_address() {
    assert_eq!(hrefs(&page(|| skiplink!(to: "#posts"))), ["#posts"]);
    assert_eq!(hrefs(&page(|| skiplink!(to: ""))), ["#main"]);
    assert_eq!(hrefs(&page(|| skiplink!(to: "sign up"))), ["#sign%20up"]);
    assert_eq!(hrefs(&page(|| skiplink!(to: "/help#contact"))), ["/help#contact"]);
    assert_eq!(hrefs(&page(|| skiplink!(to: "javascript:alert(1)"))), ["#main"]);
    let bar = page(|| skiplink!(items: [("main", "Content"), (" JaVaScript:alert(1)", "Bad"), ("data:text/html,x", "Worse")]));
    assert_eq!(hrefs(&bar), ["#main"]);
    assert_eq!((landed("#sign%20up"), landed("/help")), ("sign up".into(), "/help".into()));
}

#[test]
fn text_is_never_html_and_ids_never_leave_the_style() {
    let html = page(|| skiplink!("<b onclick=x>hi</b>", to: "a</style><script>x"));
    assert!(!html.contains("<b onclick") && !html.contains("<script"), "{html}");
    let html = page(|| skiplink!(items: [skipto("#1:a{}").text("<i>x</i>").hint("<u>3</u>")], auto));
    assert!(!html.contains("<i>") && !html.contains("<u>") && html.contains("\\31 "), "{html}");
}

#[test]
fn several_targets_make_a_named_list() {
    let html = page(|| skiplink!(items: ["main", "search", "latest-posts"]));
    assert_eq!(hrefs(&html), ["#main", "#search", "#latest-posts"]);
    for text in ["Content", "Search", "Latest posts", "aria-label=\"Skip to\""] {
        assert!(html.contains(text), "{text} in {html}");
    }
    let nav = classes(&html, "nav");
    assert!(has(&nav, "focus-within:opacity-100") && has(&nav, "pointer-events-none") && has(&nav, "focus-within:pointer-events-auto"), "{nav:?}");
    let rich = page(|| skiplink!(items: vec![skipto("results").icon(icons::search()).hint(24)], label: "Jump", menu, a![href: "/help", "Help"]));
    assert_eq!(hrefs(&rich), ["#results", "/help"]);
    assert!(rich.contains("aria-label=\"Jump\"") && rich.contains("24") && rich.contains("<svg"), "{rich}");
}

#[test]
fn an_empty_list_keeps_the_usual_link() {
    let html = page(|| skiplink!(items: Vec::<String>::new()));
    assert_eq!(hrefs(&html), ["#main"]);
}

#[test]
fn the_landing_place_is_lit_with_room_above_it() {
    let html = page(|| skiplink!(to: "posts", offset: 72, smooth, blue));
    for css in [":is(#posts):target{animation:ot-jp-hit", "scroll-margin-top:72px", "scroll-behavior:smooth", "#2563eb", "prefers-reduced-motion:reduce"] {
        assert!(html.contains(css), "{css} in {html}");
    }
    let quiet = page(|| skiplink!(quiet, offset: 72));
    assert!(!quiet.contains("@keyframes") && quiet.contains("scroll-margin-top:72px"), "{quiet}");
    assert!(!page(|| skiplink!(to: "/help")).contains("<style"));
}

#[test]
fn auto_hides_what_the_page_does_not_have() {
    let html = page(|| skiplink!(items: ["main", "toc"], auto));
    assert!(html.contains(":root:not(:has(#toc)) [data-jp=\"toc\"]{display:none}"), "{html}");
    assert_eq!(html.matches("data-jp=\"toc\"").count(), 2, "{html}");
}

#[test]
fn places_and_ways_to_appear() {
    let at = |view: fn() -> Node, wanted: &[&str]| {
        let all = classes(&page(view), "a");
        for class in wanted {
            assert!(has(&all, class), "{class} in {all:?}");
        }
    };
    at(|| skiplink!(right), &["right-4", "top-4"]);
    at(|| skiplink!(center), &["inset-x-0", "mx-auto", "w-fit"]);
    at(|| skiplink!(bottom), &["translate-y-24", "focus:translate-y-0"]);
    at(|| skiplink!(wide), &["inset-x-0", "top-0", "rounded-none"]);
    at(|| skiplink!(inline), &["relative", "not-focus:not-active:sr-only"]);
    at(|| skiplink!(motion: "pop"), &["scale-90", "pointer-events-none"]);
    at(|| skiplink!(lang: "ar"), &["right-4"]);
    at(|| skiplink!(lang: "ar", left), &["left-4"]);
    let shown = classes(&page(|| skiplink!(shown)), "a");
    assert!(has(&shown, "relative") && !has(&shown, "opacity-0") && !has(&shown, "fixed"), "{shown:?}");
}

#[test]
fn every_look_is_solid_enough_to_read() {
    for look in ["solid", "soft", "outline", "ghost", "link", "gradient", "glow", "glass", "raised", "dashed", "shadow"] {
        let one = Skiplink::<()> { look: otttter_components::Look { variant: Some(look.into()), ..Default::default() }, ..Default::default() };
        assert!(one.class().contains("bg-"), "{look}");
    }
    for html in [page(|| skiplink!(neon, cyan)), page(|| skiplink!(aurora)), page(|| skiplink!(clay)), page(|| skiplink!(crystal))] {
        assert!(html.contains("shadow-["), "{html}");
    }
}

#[test]
fn it_speaks_fifteen_languages() {
    for lang in TONGUES {
        for which in [words::SkipWord::Jump, words::SkipWord::Title, words::SkipWord::Help] {
            assert!(!words::word(Some(lang), which).is_empty(), "{lang}");
        }
        assert_eq!(words::spoken(Some(lang)), Some(lang));
    }
    let html = page(|| skiplink!(lang: "de-AT"));
    assert!(html.contains("Zum Inhalt springen") && html.contains("lang=\"de\""), "{html}");
    let html = page(|| skiplink!(items: ["main", "footer"], lang: "ar"));
    assert!(html.contains("dir=\"rtl\"") && html.contains("المحتوى"), "{html}");
    let html = page(|| skiplink!(lang: "xx"));
    assert!(html.contains("Skip to content") && !html.contains("lang="), "{html}");
}

#[test]
fn a_hotkey_needs_a_held_key() {
    let mut one = Skiplink::<()> { hotkey: Some("s, alt+0".into()), ..Default::default() };
    let (keys, id) = one.hot().expect("a key");
    assert_eq!(keys, "alt+0");
    assert_eq!(one.draw().attrs.iter().find(|(name, _)| *name == "id").map(|(_, id)| id.clone()), Some(id));
    let mut bare = Skiplink::<()> { hotkey: Some("s".into()), ..Default::default() };
    assert!(bare.hot().is_none() && bare.hotkey.is_none());
    let html = page(|| skiplink!(items: ["main", "search"], hotkey: "alt+0", id: "jump", onskip: move |_: String| {}));
    assert_eq!(links(&html)[0].attr("id"), Some("jump-first"));
    assert_eq!(links(&html)[0].attr("aria-keyshortcuts"), Some("Alt+0"));
}

#[test]
fn your_own_attributes_stay() {
    let html = page(|| skiplink!(id: "skip", data-track: "skip"));
    let link = links(&html).remove(0);
    assert_eq!((link.attr("id"), link.attr("data-track")), (Some("skip"), Some("skip")));
}
