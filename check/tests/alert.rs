#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::Cell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::alert::item::{own, AlertItems, AsTint, Lasting, Tint};
use otttter_components::kit::alert::live::{Ask, Deed, Done, Kit, Mood, Poke, What, BUSY, FOCUS, HIDDEN, POINTER};
use otttter_components::kit::alert::sign::{disc, octagon, triangle, Sign, SIGNS};
use otttter_components::kit::alert::words::{counts, filled, say, Kind, KINDS};
use otttter_components::kit::alert::{art, bright, deep, told, LAYOUTS, SKINS};
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::sect::{bell, runner, Run};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        for token in ["CALM", "MONO", "NOISE", " OUT", " SPRING", ":DISC", ":TRIANGLE", ":OCTAGON"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
    page
}

fn seen(code: &str) -> Rgba {
    Rgba::from_hex(code).unwrap()
}

fn mixed(one: Rgba, share: f64, two: Rgba) -> Rgba {
    let (a, b) = (one.oklab(), two.oklab());
    let part = |one: f64, two: f64| one * share + two * (1.0 - share);
    let (l, x, y) = (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2));
    Rgba::from_oklch(l, x.hypot(y), y.atan2(x).to_degrees())
}

#[test]
fn every_color_can_be_read_in_every_look() {
    let mut weak: Vec<String> = Vec::new();
    let mut check = |what: String, found: f64, want: f64| {
        if found < want {
            weak.push(format!("{what}: {found:.2}"));
        }
    };
    for color in Color::ALL {
        let tone = seen(hex(hue(color)));
        for (name, ink, dim, paper, sign, text, washes) in [
            ("day", "#1c1917", "#57534e", "#ffffff", 0.90, 0.68, &[0.0, 0.09, 0.11, 0.15][..]),
            ("night", "#fafaf9", "#a8a29e", "#1c1917", 0.80, 0.58, &[0.0, 0.09, 0.11, 0.15]),
            ("neon", "#fafaf9", "#b8b2ac", "#0c0a09", 0.80, 0.58, &[0.0, 0.26]),
            ("paper", "#1c1917", "#57534e", "#fbf6e8", 0.88, 0.66, &[0.0]),
            ("steel", "#1c1917", "#44403c", "#c9ccd1", 0.70, 0.46, &[0.0]),
            ("dark steel", "#fafaf9", "#c7c9cc", "#3f4247", 0.56, 0.38, &[0.0]),
        ] {
            let (ink, dim, paper) = (seen(ink), seen(dim), seen(paper));
            for wash in washes {
                let ground = mixed(tone, *wash, paper);
                check(format!("{name} {wash} sign {color:?}"), mixed(tone, sign, ink).contrast(ground), 3.0);
                check(format!("{name} {wash} text {color:?}"), mixed(tone, text, ink).contrast(ground), 4.5);
                check(format!("{name} {wash} dim {color:?}"), dim.contrast(ground), 4.5);
            }
        }
        let class = deep(hue(color));
        assert_eq!(bright(color), class.contains("--al-ft:#1c1917"));
        let filled = seen(&class[class.find('#').unwrap()..][..7]);
        let (ink, dim, end) = if bright(color) { ("#1c1917", 0.16, "#fdba74") } else { ("#ffffff", 0.08, "#1e1b4b") };
        for ground in [filled, filled.mix(seen("#000000"), 0.09), mixed(tone, 0.52, seen(end))] {
            check(format!("solid {color:?}"), seen(ink).contrast(ground), 4.5);
            check(format!("dim on solid {color:?}"), seen(ink).mix(ground, dim).contrast(ground), 4.5);
        }
    }
    assert!(weak.is_empty(), "{}", weak.join("\n"));
}

#[test]
fn own_colors_can_be_read_too() {
    for code in ["#0f766e", "#fde047", "#111827", "#ffffff", "oklch(0.7 0.2 320)", "rgb(255 0 0)"] {
        let (light, dark) = own(code).unwrap();
        assert!(seen(&light).contrast(seen("#ffffff")) >= 3.3, "{code} {light}");
        assert!(seen(&dark).contrast(seen("#1c1917")) >= 3.3, "{code} {dark}");
    }
    assert_eq!(own("nothing"), None);
    let html = page(|| alert!("Own", color: "#0f766e"));
    assert!(html.contains("data-al-tint") && html.contains("--al-lh:#"));
}

#[test]
fn an_alert_only_grows_in_on_a_page_that_is_already_live() {
    let html = page(|| alert!("Saved", success));
    assert!(html.contains("[body:has([data-o])_&amp;]:motion-safe:starting:h-0") || html.contains("[body:has([data-o])_&]:motion-safe:starting:h-0"));
    assert!(!html.contains(" motion-safe:starting:h-0") && !html.contains("html:has("));
}

#[test]
fn a_plain_alert_is_light() {
    let html = page(|| alert!("Saved", success, text: "Your changes are live."));
    assert!(!html.contains("<style>") && !html.contains("data-otttter") && !html.contains("ot-al"));
    assert!(html.contains("role=\"status\"") && html.contains("Saved") && html.contains("Your changes are live."));
    assert!(html.len() < 3_600, "{}", html.len());
    for loud in [alert!("Bad", danger), alert!("Careful", warning), alert!("Red", red), alert!("Rose", rose), alert!("Amber", amber)] {
        assert!(loud.to_string().contains("role=\"alert\""));
    }
    for calm in [alert!("Fine", success), alert!("So", info), alert!("Hm"), alert!("Teal", teal)] {
        assert!(calm.to_string().contains("role=\"status\""));
    }
    assert!(!alert!("Quiet", danger, quiet).to_string().contains("role="));
}

#[test]
fn everything_the_old_alert_did_still_works() {
    let html = page(|| alert!("Cookies", warning, text: "Only what we need.", close, class: "mt-9", title_class: "uppercase", text_class: "italic", icon_class: "text-lime-500", close_class: "opacity-100"));
    for part in ["mt-9", "uppercase", "italic", "text-lime-500", "opacity-100", "type=\"checkbox\"", "data-close", "title=\"Dismiss\""] {
        assert!(html.contains(part), "{part}");
    }
    let html = page(|| alert!("No icon", plain, info));
    assert!(!html.contains("<svg"));
    let html = page(|| alert!("Party", icon: "🎉", id: "party", "data-test": "yes", action: btn!("Join", sm), p!["More words"]));
    for part in ["🎉", "id=\"party\"", "Join", "More words"] {
        assert!(html.contains(part), "{part}");
    }
    let html = otttter_reactivity::Scope::new().render(|| {
        let shown = state(false);
        alert!("Update", info, open: shown)
    });
    let html = html.to_string();
    assert!(html.contains(" hidden") && html.contains("aria-label=\"Dismiss\"") && !html.contains("<style>"));
    let html = page(|| {
        let (color, look, size, radius) = ("violet".to_string(), "auto".to_string(), "lg".to_string(), "none".to_string());
        alert!("Play", color: color, look: look, size: size, radius: radius)
    });
    assert!(html.contains("rounded-none") && html.contains("text-base"));
}

#[test]
fn the_users_classes_win() {
    let html = page(|| alert!("Mine", success, class: "border-2 rounded-none bg-pink-50 p-9"));
    let root = &html[..html.find('>').unwrap()];
    for gone in ["rounded-[14px]", "px-4", "py-3.5", "radial-gradient", "inset_0_0_0_1px"] {
        assert!(!root.contains(gone), "{gone} in {root}");
    }
    let html = page(|| alert!("Hooks", violet, by: "Nova", badge: "New", badge_class: "tracking-widest", cta: "Go", main_class: "rounded-full", cta2: "No", second_class: "underline", more: "Why", link: "#why", link_class: "no-underline",
        details: "log", details_class: "opacity-50", footer: "Foot", footer_class: "font-mono", body_class: "grow", media_class: "size-9", actions_class: "justify-end"));
    for part in ["tracking-widest", "rounded-full", "underline", "no-underline", "opacity-50", "font-mono", "grow", "size-9", "justify-end"] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn kinds_colors_and_states_agree() {
    for kind in KINDS {
        assert_eq!(Kind::of(kind.name), Some(kind));
        assert!(!say(None, kind.name).is_empty());
    }
    for (name, kind) in [("error", "danger"), ("ok", "success"), ("warn", "warning"), ("hint", "tip")] {
        assert_eq!(Kind::of(name).unwrap().name, kind);
    }
    assert_eq!((told("saving"), told("failed"), told("done"), told("what")), ("loading", "danger", "success", ""));
    assert_eq!(Sign::of(Color::Success), Sign::Done);
    assert_eq!(Sign::of(Color::Danger), Sign::Stop);
    for sign in SIGNS {
        let svg = sign.svg("red");
        assert!(svg.starts_with("<svg") && svg.contains("aria-hidden") && svg.contains("currentColor"));
    }
    let corners = |shape: String| shape.matches('%').count();
    assert!(corners(disc()) == corners(triangle()) && corners(disc()) == corners(octagon()));
    let html = page(|| alert!(title: "Working", state: "loading"));
    assert!(html.contains("data-al-state=\"loading\"") && html.contains("aria-busy=\"true\"") && html.contains("role=\"status\""));
    let html = page(|| alert!(title: "Broken", state: "danger"));
    assert!(html.contains("data-al-state=\"stop\"") && html.contains("role=\"alert\"") && !html.contains("aria-busy"));
}

#[test]
fn every_language_has_every_word() {
    let all = counts();
    assert!(all.iter().all(|(_, count)| *count == all[0].1), "{all:?}");
    assert_eq!(filled("{at} of {all}", &[("at", "2"), ("all", "5")]), "2 of 5");
    let html = page(|| alert!("مرحبا", lang: "ar", close, undo: 8));
    assert!(html.contains("dir=\"rtl\"") && html.contains("lang=\"ar\"") && !html.contains("Dismiss"));
    assert_ne!(say(Some("de"), "undo"), say(Some("en"), "undo"));
}

#[test]
fn times_are_read_the_way_people_write_them() {
    let read = |text: &str| Lasting::parse(text).map(|all| all.0);
    assert_eq!((read("45s"), read("2h 14m"), read("+1d"), read("90"), read("1.5h")), (Some(45.0), Some(8040.0), Some(86_400.0), Some(90.0), Some(5400.0)));
    assert_eq!((read("2026-12-31"), read(""), read("soon")), (None, None, None));
    assert_eq!(Lasting::from(8).millis(), 8_000.0);
    assert_eq!(Lasting::from("9999w").millis(), 2_000_000_000.0);
    assert_eq!("violet".tint(), Some(Tint::Named(Color::Violet)));
    assert_eq!("#123456".tint(), Some(Tint::Own("#123456".into())));
    assert_eq!(("auto".tint(), "".tint(), None::<Color>.tint()), (None, None, None));
}

fn act(kit: &Kit, mood: &mut Mood, deed: Deed, now: f64) -> Done {
    kit.act(mood, &deed, &Poke { now, ..Poke::default() })
}

fn counter() -> (Rc<Cell<u32>>, Run) {
    let count = Rc::new(Cell::new(0));
    let mine = count.clone();
    (count, runner(move || mine.set(mine.get() + 1)))
}

#[test]
fn time_waits_and_goes_on_from_where_it_was() {
    let (closed, onclose) = counter();
    let kit = Kit { time: Some(8_000.0), onclose: Some(onclose), ..Kit::default() };
    let mut mood = Mood::default();
    let first = act(&kit, &mut mood, Deed::Wake(None), 0.0).later;
    assert_eq!(first, [(8_000, Deed::Due(1))]);
    act(&kit, &mut mood, Deed::Hold(POINTER, true), 3_000.0);
    assert_eq!(mood.clock.as_ref().map(|clock| (clock.spent, clock.since)), Some((3_000.0, None)));
    act(&kit, &mut mood, Deed::Due(1), 8_000.0);
    assert!(!mood.gone);
    act(&kit, &mut mood, Deed::Hold(FOCUS, true), 9_000.0);
    assert!(act(&kit, &mut mood, Deed::Hold(POINTER, false), 10_000.0).later.is_empty());
    act(&kit, &mut mood, Deed::Hold(HIDDEN, true), 11_000.0);
    assert!(act(&kit, &mut mood, Deed::Hold(FOCUS, false), 12_000.0).later.is_empty());
    let last = act(&kit, &mut mood, Deed::Hold(HIDDEN, false), 60_000.0).later;
    assert_eq!(last, [(5_000, Deed::Due(2))]);
    let done = act(&kit, &mut mood, Deed::Due(2), 65_000.0);
    assert!(mood.gone && !kit.shown(&mood));
    done.after.iter().for_each(|(_, run)| run());
    assert_eq!(closed.get(), 1);
}

#[test]
fn undo_stays_and_remember_only_after_it() {
    let (undone, onundo) = counter();
    let kit = Kit { undo: Some(6_000.0), remember: Some("tour".into()), mark: Some("o1".into()), onundo: Some(onundo), ..Kit::default() };
    let mut mood = Mood::default();
    assert!(!kit.shown(&mood));
    act(&kit, &mut mood, Deed::Wake(None), 0.0);
    assert!(kit.shown(&mood));
    let done = act(&kit, &mut mood, Deed::Close, 10.0);
    assert!(mood.undoing && !mood.gone && done.asks == [Ask::Focus("o1-undo".into())]);
    act(&kit, &mut mood, Deed::Hold(FOCUS, true), 20.0);
    act(&kit, &mut mood, Deed::Hold(POINTER, true), 21.0);
    assert!(mood.clock.as_ref().is_some_and(|clock| clock.since.is_none()));
    assert_eq!(act(&kit, &mut mood, Deed::Hold(POINTER, false), 30.0).later.len(), 1);
    let done = act(&kit, &mut mood, Deed::Undo, 40.0);
    assert!(!mood.undoing && done.asks == [Ask::Focus("o1-close".into())]);
    done.calls.iter().for_each(|run| run());
    assert_eq!(undone.get(), 1);
    act(&kit, &mut mood, Deed::Close, 50.0);
    let stamp = mood.clock.as_ref().map(|clock| clock.stamp).unwrap();
    let done = act(&kit, &mut mood, Deed::Due(stamp), 9_000.0);
    assert!(mood.gone && done.asks.contains(&Ask::Keep("tour".into(), "closed".into())));
    let mut later = Mood::default();
    act(&kit, &mut later, Deed::Wake(Some("closed".into())), 0.0);
    assert!(!kit.shown(&later));
    let html = page(|| alert!("Gone", undo: 1));
    assert!(html.contains("Dismiss"));
    let asked = page(|| alert!("Read this once", close, remember: "asked", choice));
    assert!(asked.contains(" hidden") && !asked.contains("<button") && !asked.contains("<input"), "{asked}");
}

#[test]
fn choice_snooze_and_retry() {
    let kit = Kit { remember: Some("tips".into()), choice: true, snooze: Some(60_000.0), ..Kit::default() };
    let mut mood = Mood { live: true, ..Mood::default() };
    assert!(act(&kit, &mut mood, Deed::Close, 0.0).asks.is_empty());
    let mut mood = Mood { live: true, chosen: true, ..Mood::default() };
    assert_eq!(act(&kit, &mut mood, Deed::Close, 0.0).asks, [Ask::Keep("tips".into(), "closed".into())]);
    let mut mood = Mood { live: true, ..Mood::default() };
    let done = act(&kit, &mut mood, Deed::Snooze, 1_000.0);
    assert!(mood.gone && done.asks == [Ask::Keep("tips".into(), "later 61000".into())] && done.later == [(60_000, Deed::Due(1))]);
    act(&kit, &mut mood, Deed::Due(1), 61_000.0);
    assert!(kit.shown(&mood));
    let mut again = Mood::default();
    act(&kit, &mut again, Deed::Wake(Some("later 61000".into())), 31_000.0);
    assert!(again.gone && again.clock.is_some_and(|clock| clock.all == 30_000.0 && clock.what == What::Wake));
    let mut past = Mood::default();
    act(&kit, &mut past, Deed::Wake(Some("later 61000".into())), 90_000.0);
    assert!(kit.shown(&past));

    let (tried, onretry) = counter();
    let kit = Kit { retry: Some(5_000.0), tries: Some(3), onretry: Some(onretry), ..Kit::default() };
    assert_eq!([0, 1, 2, 3].map(|tries| kit.wait(tries)), [Some(5_000.0), Some(10_000.0), Some(20_000.0), None]);
    let mut mood = Mood::default();
    act(&kit, &mut mood, Deed::Wake(None), 0.0);
    act(&kit, &mut mood, Deed::Hold(BUSY, true), 1_000.0);
    assert!(mood.clock.as_ref().is_some_and(|clock| clock.since.is_none()));
    act(&kit, &mut mood, Deed::Hold(BUSY, false), 2_000.0);
    act(&kit, &mut mood, Deed::Main, 3_000.0).calls.iter().for_each(|run| run());
    assert_eq!((tried.get(), mood.tries), (1, 1));
}

#[test]
fn confirm_offline_and_copy() {
    let (gone, onaction) = counter();
    let kit = Kit { confirm: Some("otter-lake".into()), onaction: Some(onaction), copies: vec![("code", "PAY-51".into())], ..Kit::default() };
    let mut mood = Mood::default();
    assert!(act(&kit, &mut mood, Deed::Main, 0.0).calls.is_empty());
    assert_eq!(mood.refused, 1);
    kit.act(&mut mood, &Deed::Type, &Poke { value: "otter-lake ".into(), ..Poke::default() });
    assert!(kit.sure(&mood));
    assert!(kit.act(&mut mood, &Deed::Key, &Poke { key: "a".into(), ..Poke::default() }).calls.is_empty());
    kit.act(&mut mood, &Deed::Key, &Poke { key: "Enter".into(), ..Poke::default() }).calls.iter().for_each(|run| run());
    assert_eq!(gone.get(), 1);
    assert_eq!(act(&kit, &mut mood, Deed::Copy("code"), 0.0).asks, [Ask::Copy("code", "PAY-51".into())]);
    act(&kit, &mut mood, Deed::Copied("code", false), 0.0);
    assert!(mood.said.is_some_and(|(name, good, _)| name == "code" && !good));
    let stamp = mood.stamps;
    act(&kit, &mut mood, Deed::Hush(stamp - 1), 0.0);
    assert!(mood.said.is_some());
    act(&kit, &mut mood, Deed::Hush(stamp), 0.0);
    assert!(mood.said.is_none());

    let kit = Kit { offline: true, ..Kit::default() };
    let mut mood = Mood::default();
    act(&kit, &mut mood, Deed::Net(true), 0.0);
    assert!(!kit.shown(&mood));
    act(&kit, &mut mood, Deed::Net(false), 0.0);
    assert!(kit.shown(&mood));
    let done = act(&kit, &mut mood, Deed::Net(true), 10.0);
    assert!(kit.shown(&mood) && done.later.len() == 1);
    act(&kit, &mut mood, done.later[0].1.clone(), 3_000.0);
    assert!(!kit.shown(&mood));
}

#[test]
fn a_pile_turns_drops_and_ends() {
    let heard = Rc::new(std::cell::RefCell::new(Vec::new()));
    let mine = heard.clone();
    let kit = Kit { ids: ["a", "b", "c"].map(String::from).to_vec(), ondrop: Some(bell(move |id| mine.borrow_mut().push(id))), ..Kit::default() };
    let mut mood = Mood::default();
    act(&kit, &mut mood, Deed::Turn(-1), 0.0);
    assert_eq!(mood.at, 2);
    act(&kit, &mut mood, Deed::Turn(1), 0.0);
    assert_eq!(mood.at, 0);
    mood.at = 2;
    act(&kit, &mut mood, Deed::Drop("c".into()), 0.0).calls.iter().for_each(|run| run());
    assert_eq!((mood.at, mood.gone), (1, false));
    act(&kit, &mut mood, Deed::DropAll, 0.0).calls.iter().for_each(|run| run());
    assert!(mood.gone);
    assert_eq!(*heard.borrow(), ["c", "a", "b"]);

    let sorted = AlertItems::from([alertitem("Fine").success(), alertitem("News"), alertitem("Bad").danger(), alertitem("Hm").warning()]).sorted();
    assert_eq!(sorted.0.iter().map(|item| item.title.as_str()).collect::<Vec<_>>(), ["Bad", "Hm", "News", "Fine"]);
    let html = page(|| alert!(label: "Needs you", items: [("One", "First"), ("Two", "Second")]));
    assert!(html.contains("role=\"group\"") && html.contains("aria-label=\"Needs you\"") && html.contains("inert") && html.contains("1 of 2"));
    let html = page(|| alert!(items: ["Alone"]));
    assert!(html.contains("Alone") && !html.contains("class=\"ot-al-bar"));
    let html = page(|| alert!(items: ["One", "Two"], list));
    assert!(html.contains("data-al-open") && !html.contains("inert"));
}

#[test]
fn every_shape_and_skin_makes_a_good_page() {
    for layout in LAYOUTS.into_iter().chain(SKINS).chain(["beam", "compact", "shake", "still", "loading", "tip", "ai", "discovery", "glow", "glass", "dashed"]) {
        let Some(look) = Some(layout) else { continue };
        let html = alert!("Title", look: look, text: "Words", cta: "Go", cta2: "No", close).to_string();
        assert!(html.contains("Title") && html.contains("Words") && html.contains("Go"), "{layout}");
    }
    let shapes: [fn() -> Node; 21] = [
        || alert!("T", line, close, more: "More", link: "#a"),
        || alert!("T", stacked, cta: "Go"),
        || alert!("T", center, art: "mail", cta: "Go", close),
        || alert!("T", split, art: "map", facts: [("A", "B")]),
        || alert!("T", split, image: "/a.avif", alt: "A lamp"),
        || alert!("T", card, cta: "Go", cta2: "No"),
        || alert!("T", side, text: "W"),
        || alert!("T", top),
        || alert!("T", edge, close),
        || p!["Name ", alert!("taken", danger, inline), "."],
        || alert!("T", float),
        || alert!("T", corner, close),
        || alert!("T", neon, beam),
        || alert!("T", aurora),
        || alert!("T", clay),
        || alert!("T", crystal),
        || alert!("T", holo),
        || alert!("T", terminal),
        || alert!("T", paper),
        || alert!("T", metal),
        || alert!("T", ai, by: "Nova", was: "Old", now: "New", badge: "New", count: 4, stamp: "now", source: "Help"),
    ];
    for shape in shapes {
        page(shape);
    }
    let marks: [fn() -> Node; 7] = [
        || alert!("T", mark: "tile"), || alert!("T", mark: "ring"), || alert!("T", mark: "pulse"), || alert!("T", mark: "drawn"),
        || alert!("T", mark: "duotone"), || alert!("T", mark: "line"), || alert!("T", mark: "none"),
    ];
    for mark in marks {
        page(mark);
    }
    for name in ["card", "map", "update", "offline", "shield", "storage", "mail", "time"] {
        assert!(art::scene(name).is_some(), "{name}");
    }
    assert!(art::scene("nothing").is_none() && art::streets().contains("ot-al-ping"));
}

#[test]
fn every_part_is_there_and_the_sheet_is_small() {
    let full = page(|| alert!("Build failed", danger, copy, close, source: "main", code: "B-1", stamp: "now", text: "A picture is missing.", points: ["One"], steps: ["Do", "Push"], step: 2,
        facts: [("Where", "Oslo")], quote: "Hm", progress: 40, progress_text: "40%", people: ["Mia Sol"], people_text: "is here", details: "error", details_text: "Log", footer: "Foot", cta: "Again", more: "Why", link: "#why"));
    for part in ["<ol", "<ul", "<dl", "<blockquote", "<details", "<pre", "role=\"progressbar\"", "aria-valuenow=\"40\"", "MS", "Again", "Why", "Foot", "aria-current=\"step\""] {
        assert!(full.contains(part), "{part}");
    }
    let small = page(|| alert!("Trial", warning, cta: "Buy"));
    let css = |page: &str| page.split("<style>").nth(1).and_then(|rest| rest.split("</style>").next()).map_or(0, str::len);
    assert!(css(&small) < 7_000 && css(&small) * 2 < css(&full), "{} {}", css(&small), css(&full));
    assert!(!small.contains("ot-al-steps") && !small.contains("ot-al-diff"));
}

#[test]
fn counts_until_and_after() {
    let html = page(|| alert!("Starts in {left}", info, until: "2h 14m"));
    assert!(html.contains("ot-sa-n") && !html.contains("{left}"));
    let html = page(|| alert!("Starts in {left}", info, until: "0s", after: "We are back"));
    assert!(html.contains("We are back"));
}

#[test]
fn light_alerts_work_in_loops_and_ifs() {
    let html = page(|| {
        let shown = state(true);
        let run = Cell::new(0);
        run.set(run.get() + 1);
        div![(0..200).map(|each| alert!(title: format!("Row {each}"), info, open: shown, cta: "Go", onaction: || {})).collect::<Vec<_>>(), if shown.get() { alert!("A", danger) } else { alert!("B", success) }]
    });
    assert_eq!(html.matches("Row ").count(), 200);
}
