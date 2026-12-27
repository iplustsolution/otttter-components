#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::flow::plan::{split, stops};
use otttter_components::kit::flow::pull::Pull;
use otttter_components::kit::flow::size::{given, measure, scale};
use otttter_components::{badge, btn, icons, marquee, photo};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in styles(&page) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        for token in ["STILL", "CALM", "NaN", "infpx", "inf%", "infs", ":-inf"] {
            assert!(!css.contains(token), "{token} left over");
        }
    }
    assert!(!page.contains(" style=\""));
    page
}

fn styles(html: &str) -> Vec<&str> {
    html.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()).collect()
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

fn count(html: &str, what: &str) -> usize {
    html.matches(what).count()
}

fn shift(css: &str) -> (f64, f64) {
    let rule = css.split("{--mq-by:-").nth(1).unwrap();
    let read = |text: &str| text.split('%').next().and_then(|number| number.parse::<f64>().ok()).unwrap();
    (read(rule), read(rule.split("min-width:").nth(1).unwrap()))
}

#[test]
fn copies_are_hidden_from_everyone_but_the_eye() {
    let html = page(|| marquee!(span![id: "one", "One"], span!["Two"], label: "Words"));
    let body = bare(&html);
    assert!(count(&body, ">One<") >= 3);
    assert_eq!(count(&body, "id=\"one\""), 1);
    let copies = count(&body, "aria-hidden=\"true\"");
    assert_eq!(copies, count(&body, ">One<") - 1);
    assert_eq!(copies, count(&body, " inert"));
    assert!(body.contains("aria-label=\"Words\"") && body.contains("role=\"marquee\""));
}

#[test]
fn the_row_always_reaches_past_its_box() {
    for html in [page(|| marquee!(span!["A"])), page(|| marquee!((0..60).map(|at| span![at]).collect::<Vec<Node>>())), page(|| marquee!(span!["A"], rate: 2, slower)), page(|| marquee!(span!["A"], drag))] {
        let css = styles(&html).concat();
        let (by, least) = shift(&css);
        let rounds = (100.0 / by).round();
        let layers = 1.0 + if css.contains(".ot-mq-v{") { if css.contains("ot-mq-hover") { 4.0 } else { 3.0 } } else { 0.0 } + if css.contains(".ot-mq-hand{") { 1.0 } else { 0.0 };
        assert!(least * (1.0 - layers / rounds) >= 99.9, "{by} {least} {layers}");
    }
}

#[test]
fn links_and_buttons_in_copies_work_but_are_no_tab_stop() {
    let html = page(|| marquee!(a![href: "/x", "Link"], btn!("Go", onclick: move || {}), input![name: "q", aria-label: "Find"]));
    let body = bare(&html);
    assert_eq!(count(&body, " inert"), 0);
    let links = count(&body, "href=\"/x\"");
    assert!(links > 1);
    assert_eq!(count(&body, "tabindex=\"-1\""), (links - 1) * 3);
    assert_eq!(count(&body, "name=\"q\""), 1);
}

#[test]
fn the_speed_does_not_depend_on_how_much_there_is() {
    fn pace(html: &str) -> f64 {
        html.split("--mq-d:").nth(1).and_then(|rest| rest.split('s').next()).and_then(|number| number.parse().ok()).unwrap()
    }
    let short = pace(&page(|| marquee!((0..10).map(|_| span!["Same word"]).collect::<Vec<Node>>())));
    let long = pace(&page(|| marquee!((0..40).map(|_| span!["Same word"]).collect::<Vec<Node>>())));
    assert!((long / short - 4.0).abs() < 0.5, "{short} {long}");
    assert_eq!(pace(&page(|| marquee!(span!["A"], seconds: 9))), 9.0);
}

#[test]
fn words_news_and_prices_are_drawn() {
    let html = page(|| marquee!(text: ["Design", "Build"], band));
    assert!(html.contains("data-hollow") && html.contains("data-b=\"star\"") && html.contains("<filter"));
    assert!(!page(|| marquee!(text: ["Design", "Build"], band, filled)).contains("<filter"));
    assert!(page(|| marquee!(news: ["One", "Two"])).contains("data-b=\"dot\""));
    let html = page(|| marquee!(quotes: [["OTT", "128", "+2.4%"], ["RVR", "76", "-0.8%"], ["FSH", "240", "0.0%"], ["KLP", "1", "+0.0%"]], ticker, live: "Live", between: "line"));
    for said in ["data-up", "data-down", "data-flat", "up </span>2.4%", "down </span>0.8%", "ot-mq-live", "data-b=\"line\""] {
        assert!(html.contains(said), "{said}");
    }
    assert!(!page(|| marquee!(news: ["One"], between: "none")).contains("ot-mq-b\""));
    assert!(page(|| marquee!(span!["A"], between: icons::star())).contains("ot-mq-b"));
}

#[test]
fn every_shape_is_drawn_once_per_item_for_readers() {
    for html in [
        page(|| marquee!(span!["One"], span!["Two"], wave)),
        page(|| marquee!(span!["One"], span!["Two"], arc)),
        page(|| marquee!(span!["One"], span!["Two"], bowl)),
        page(|| marquee!(span!["One"], span!["Two"], focus)),
        page(|| marquee!(span!["One"], span!["Two"], circle, rows: 2)),
        page(|| marquee!(span!["One"], span!["Two"], ring)),
        page(|| marquee!(span!["One"], span!["Two"], tilt, columns: 3)),
        page(|| marquee!(span!["One"], span!["Two"], recede, angle: 70)),
        page(|| marquee!(span!["One"], span!["Two"], cross)),
        page(|| marquee!(span!["One"], span!["Two"], diagonal, solid, green)),
        page(|| marquee!(span!["One"], span!["Two"], skew, angle: -12)),
        page(|| marquee!(span!["One"], span!["Two"], steps, up)),
        page(|| marquee!(span!["One"], span!["Two"], alternate)),
        page(|| marquee!(span!["One"], span!["Two"], scroll)),
        page(|| marquee!(span!["One"], span!["Two"], rows: 3)),
        page(|| marquee!(span!["One"], span!["Two"], up, height: 200)),
        page(|| marquee!(span!["One"], span!["Two"], shape: "ring", hover: "lift")),
    ] {
        let parsed = Page::parse(&html);
        let read = parsed.all().filter(|(at, item)| parsed.text(*at) == "One" && item.tag == "span" && !parsed.hidden(*at)).count();
        assert_eq!(read, 1, "{}", &bare(&html)[..200.min(bare(&html).len())]);
    }
}

#[test]
fn the_pause_button_is_light_and_can_be_bound() {
    let html = page(|| marquee!(span!["A"], control));
    assert!(html.contains("aria-label=\"Pause the motion\"") && html.contains("type=\"checkbox\"") && !html.contains(" checked"));
    assert!(page(|| marquee!(span!["A"], control, playing: false, pause_text: "Stop")).contains("aria-label=\"Stop\""));
    let html = page(|| {
        let playing = state(false);
        marquee!(span!["A"], control, bind: playing)
    });
    assert!(html.contains(" checked") && html.contains("data-mq=\"off keyed\""));
}

#[test]
fn a_plain_one_stays_small() {
    let html = page(|| marquee!(badge!("Rust"), badge!("WebAssembly"), badge!("Tailwind"), badge!("Server rendering"), badge!("One binary")));
    let css = styles(&html).concat();
    assert!(css.len() < 1700, "{}", css.len());
    assert!(bare(&html).len() < 9000, "{}", bare(&html).len());
    for heavy in ["ot-mq-hand", "ot-mq-ring", "ot-mq-key", "<filter"] {
        assert!(!html.contains(heavy), "{heavy}");
    }
}

#[test]
fn a_later_marquee_does_not_undo_an_earlier_one() {
    let html = page(|| marquee!(span!["A"], reverse, times: 3, delay: 2, rate: 1.0, faster));
    let css = styles(&html).concat();
    for change in ["animation-direction:reverse}", "animation-iteration-count:3}", "animation-delay:2.0s}", "animation-play-state:paused}"] {
        assert!(css.contains(change), "{change}");
        for (at, _) in css.match_indices(change) {
            let from = css[..at].rfind('}').map_or(0, |at| at + 1);
            let selector = css[from..at].trim_end_matches('{');
            assert!(selector.matches(['.', '[']).count() > 1, "{selector}");
        }
    }
}

#[test]
fn nothing_inside_is_fine() {
    page(|| marquee!(Vec::<Node>::new()));
    page(|| marquee!(text: Vec::<String>::new(), band));
    page(|| marquee!(Vec::<Node>::new(), ring));
    page(|| marquee!(Vec::<Node>::new(), steps));
    page(|| marquee!(span!["A"], speed: 0, seconds: -4, gap: -9, rows: 0, edge: 900, slot: 0, rate: -3));
}

#[test]
fn pictures_do_not_wait_to_be_seen() {
    let html = page(|| marquee!(photo!("/a.jpg", alt: "A lake")));
    let pictures = count(&html, "<img");
    assert!(pictures > 1);
    assert_eq!(count(&html, "loading=\"eager\""), pictures);
    assert_eq!(count(&html, "loading=\"lazy\""), 0);
}

#[test]
fn the_hand_pulls_throws_and_rests() {
    let mut pull = Pull::default();
    pull.follow(40.0);
    assert_eq!(pull.at(), 0.0);
    pull.press(100.0);
    pull.follow(103.0);
    assert!(pull.pressed() && !pull.pulled());
    pull.release();
    assert_eq!(pull.at(), 0.0);
    pull.press(100.0);
    pull.follow(150.0);
    assert!(pull.pulled());
    pull.rest();
    pull.release();
    assert_eq!(pull.at(), 50.0);
    pull.press(0.0);
    pull.follow(-2000.0);
    pull.release();
    assert_eq!(pull.at(), 50.0 - 2000.0 - 1600.0);
    pull.nudge(100.0);
    assert_eq!(pull.at(), -3450.0);
    assert!(!pull.pressed());
}

#[test]
fn items_are_dealt_to_rows() {
    assert_eq!(split(0, 3), vec![Vec::<usize>::new()]);
    assert_eq!(split(4, 1), vec![vec![0, 1, 2, 3]]);
    assert_eq!(split(6, 2), vec![vec![0, 2, 4], vec![1, 3, 5]]);
    assert_eq!(split(2, 2), vec![vec![0, 1], vec![1, 0]]);
    assert!(stops("a", true) && !stops("a", false) && stops("button", false) && !stops("div", false));
}

#[test]
fn sizes_are_read_from_classes() {
    assert_eq!(given("w-44 text-sm", "w-", false), Some(176.0));
    assert_eq!(given("w-[12rem] h-4", "w-", false), Some(192.0));
    assert_eq!(given("[&_svg]:size-4", "w-", false), None);
    assert_eq!(given("[&>figure]:w-72", "w-", true), Some(288.0));
    assert_eq!(scale("font-bold text-2xl"), Some(1.5));
    assert!(measure("<span>Hello there</span>").wide < measure("<span>Hello there my friend</span>").wide);
    assert_eq!(measure("<img class=\"w-44\" src=\"/a.jpg\">").wide, 176.0);
    assert!(measure("<style>.a{color:red}</style>").wide < 2.0);
}
