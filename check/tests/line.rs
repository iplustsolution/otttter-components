#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::line::draw::seconds;
use otttter_components::kit::line::graph::{graph, Track};
use otttter_components::kit::line::time::{columns, gap, heading, lasted, marks, window};
use otttter_components::kit::line::{Deed, Filled, Kit, Lines, Mine, When};
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::when::tongue;
use otttter_components::kit::Timeline;
use otttter_components::{badge, btn, icons, milestone, timeline, Milestone};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: String) {
    HEARD.with(|all| all.borrow_mut().push(text));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains("SPRING") && !css.contains(" OUT"));
    }
    assert!(!page.contains(" style="), "{page}");
    page
}

fn body(page: &str) -> String {
    page.split("<style>").next().unwrap_or_default().to_string()
}

fn when(text: &str) -> When {
    When::read(text).unwrap()
}

#[test]
fn plain_stays_plain() {
    let plain = page(|| timeline!(items: [["Order placed", "Mon 9:00"], ["Shipped", "Tue", "On its way", "red"]]));
    assert!(plain.starts_with("<ol class=\"relative w-full min-w-0\">"), "{plain}");
    for heavy in ["<style", "<input", "<button", "--tl", "ot-tl", "id="] {
        assert!(!plain.contains(heavy), "{heavy} in {plain}");
    }
    let done = page(|| timeline!(items: [("A", "1"), ("B", "2"), ("C", "3")], done: 2, green, icon: icons::check(), class: "mt-4", item_class: "px-2 pb-1"));
    assert_eq!(done.matches("data-on=\"true\"").count(), 2);
    assert_eq!(done.matches("(to come)").count(), 1);
    assert!(done.contains("mt-4") && done.contains("px-2") && done.contains("pb-1") && !done.contains("pb-8"));
    let sugar = page(|| timeline!([("A", "1"), ("B", "2")], horizontal));
    assert!(sugar.contains("data-across") && sugar.contains("md:-mr-6"));
    assert!(page(|| timeline!(items: Vec::<Milestone>::new(), empty: "No events")).contains("No events"));
    assert!(page(|| timeline!(items: [["A", "1"]], li!["Own"])).contains("Own"));
}

#[test]
fn every_layout_is_valid() {
    let items = || -> Vec<Milestone> {
        vec![
            milestone("First").time("Mon").text("Text").done().icon(icons::check()).tags(["a", "b"]).kind("Fix").group("One"),
            milestone("Second").by("Ada Moss").avatar("/a.jpg").now().comment(("Bo", "Nice", "2h")).file(("plan.pdf", "2 MB", "/plan.pdf")).details("More text").progress(40).group("One"),
            milestone("Third").next().diff(["+ new", "- old", "same"]).amount("+12").duration("2m 5s").place("Oslo").code("a1b2c3").href("/x").link("Open").group("Two"),
            milestone("Fourth").failed().image("/p.jpg").alt("A picture").step(milestone("Sub").now()).step("Other").added(["One thing"]).fixed(["A bug"]).version("1.2.0").badge("New").gap("3 days later"),
            milestone("Fifth").skipped(),
        ]
    };
    macro_rules! each {
        ($($word:ident)*) => {$(
            let made = otttter_reactivity::Scope::new().render(|| timeline!(items: items(), $word)).to_string();
            let problems = rules::problems(&Page::parse(&made));
            assert!(problems.is_empty(), "{}: {}\n{}", stringify!($word), problems.join("\n"), body(&made));
            for name in ["First", "Second", "Third", "Fourth", "Fifth"] {
                assert!(made.contains(name) || ["gantt", "loading"].contains(&stringify!($word)) || stringify!($word) == "agenda", "{name} missing in {}", stringify!($word));
            }
            assert!(!made.contains(" style="));
        )*};
    }
    each!(right alternate center compact rail cards roadmap gantt agenda chapters snake git changelog order career log deploy stepper story horizontal);
    each!(dotted dashed gradient glow grow pop rise flow scroll sticky gaps ago newest oldest enter hover zoom loading);
    each!(neon aurora clay crystal holo terminal sketch metal paper soft outline ghost raised glass shadow solid);
    each!(filter pick fresh sortable search xs sm lg xl red);
}

#[test]
fn the_line_knows_how_far_it_is() {
    let order = body(&page(|| timeline!(items: ["Ordered", "Packed", "On its way", "Delivered"], order, done: 3)));
    let on: Vec<&str> = order.split("ot-tl-z\"").skip(1).filter_map(|rest| rest.split("data-on=\"").nth(1)?.split('"').next()).collect();
    assert_eq!(on, ["full", "full", "flow"]);
    assert_eq!(order.matches("ot-tl-ride").count(), 1);
    let first = order.split("<li").nth(1).unwrap();
    let last = order.split("<li").nth(4).unwrap();
    assert!(!first.contains("ot-tl-a\"") && !last.contains("ot-tl-z\""));
    let part = page(|| timeline!(items: [milestone("A").done(), milestone("B").now().progress(40), milestone("C").next()], order));
    assert!(part.contains("--tl-go:0.400") && part.contains("ot-tl-trail"));
    let still = body(&page(|| timeline!(items: ["A", "B"], cards)));
    assert!(still.contains("data-on=\"rest\"") && !still.contains("data-on=\"flow\""));
    let steps = body(&page(|| timeline!(items: ["A", "B", "C"], stepper, done: 1)));
    assert_eq!(steps.matches("aria-current=\"step\"").count(), 1);
}

#[test]
fn today_falls_between() {
    let page = body(&page(|| timeline!(items: [("A", "2026-03-01"), ("B", "2026-03-10")], today: "2026-03-05", gaps, group_by: "month")));
    assert_eq!(page.matches("ot-tl-today").count(), 1);
    assert!(page.contains("9 days later") && page.contains("March 2026"));
    assert!(page.contains("(to come)"));
    let ago = body(&self::page(|| timeline!(items: [milestone("A").on("2026-03-04"), milestone("B").on("2026-03-05T09:00")], today: "2026-03-05T10:30", ago)));
    assert!(ago.contains("yesterday") || ago.contains("Yesterday"), "{ago}");
    assert!(ago.contains("1 hour ago") && ago.contains("datetime=\"2026-03-05T09:00"));
}

#[test]
fn dates_and_lengths() {
    let english = tongue(None);
    assert_eq!(when("2024").write(english, None), "2024");
    assert_eq!(when("2024-02").write(english, None), "February 2024");
    assert_eq!(when("2024-02-29T14:05").iso(), "2024-02-29T14:05");
    assert!(When::read("last week").is_none() && When::read("2024-13-40").is_none());
    assert_eq!(gap(&when("2026-01-01"), &when("2026-01-04")).as_deref(), Some("3 days later"));
    assert_eq!(gap(&when("2026-01-04"), &when("2026-01-01")).as_deref(), Some("3 days earlier"));
    assert_eq!(gap(&when("2026-01-04"), &when("2026-01-05")), None);
    assert_eq!(lasted(&when("2022-01"), Some(&when("2024-02")), None).as_deref(), Some("2 yr 2 mo"));
    assert_eq!(heading("quarter", &when("2026-05-02"), None, english).as_deref(), Some("Q2 2026"));
    assert_eq!(seconds("1m 12s"), Some(72.0));
    assert_eq!(seconds("850ms"), Some(0.85));
    assert_eq!(seconds("soon"), None);
}

#[test]
fn scales_fill_the_plan() {
    let day = |text: &str| when(text).day();
    let minutes = |text: &str| day(text) * 1440;
    let (from, to) = window(&[(minutes("2026-01-10"), minutes("2026-04-05"))], None).unwrap();
    assert_eq!((from, to), (day("2026-01-01"), day("2026-05-01")));
    for level in 0..3 {
        let all = marks(level, from, to, tongue(None));
        let wide: f64 = all.iter().map(|mark| mark.wide).sum();
        assert!((wide - 100.0).abs() < 1e-6 && all[0].at == 0.0);
    }
    assert_eq!(columns(&[(0, 10), (5, 15), (10, 20), (30, 40)]), [(0, 2), (1, 2), (0, 2), (0, 1)]);
}

#[test]
fn branches_leave_and_join() {
    let all = [
        milestone("Release").branch("main"),
        milestone("Merge").branch("main").merge("login"),
        milestone("Form").branch("login"),
        milestone("Fix").branch("main"),
        milestone("Fields").branch("login"),
        milestone("Start").branch("main"),
    ];
    let (rows, lanes) = graph(&all.iter().collect::<Vec<_>>());
    assert_eq!(lanes, 2);
    assert_eq!(rows.iter().map(|row| row.lane).collect::<Vec<_>>(), [0, 0, 1, 0, 1, 0]);
    assert!(rows[1].rails.iter().any(|rail| rail.track == Track::Leaves && rail.to == 1));
    assert!(rows[5].rails.iter().any(|rail| rail.track == Track::Joins && rail.to == 1));
    assert!(rows[3].rails.iter().any(|rail| rail.track == Track::Through && rail.lane == 1));
    assert!(!rows[0].rails.iter().any(|rail| rail.track == Track::Above));
}

fn kit(words: &[&'static str], items: Vec<Milestone>) -> Kit {
    let mut p: Timeline<()> = Timeline { items: Some(Lines(items.into_iter().map(Filled::from).collect())), change: Some(teller(hear)), ..Timeline::default() };
    for word in words {
        p.look.words.push(word);
    }
    Kit::new(p, "u").0
}

fn run(kit: &Kit, mind: &mut Mind, value: &mut Mine, deed: Deed, press: Press) -> Deeds<Mine> {
    let mut deeds = kit.act(mind, value, &Act::Line(deed), &press);
    if let Some(new) = deeds.value.take() {
        *value = new;
    }
    for call in deeds.calls.drain(..) {
        call();
    }
    deeds
}

fn at(x: f64) -> Press {
    Press { page: (x, 0.0), buttons: 1, ..Press::default() }
}

fn five() -> Vec<Milestone> {
    ["a", "b", "c", "d", "e"].map(milestone).to_vec()
}

#[test]
fn a_story_is_flicked_and_played() {
    let kit = kit(&["story", "play"], five());
    let (mut mind, mut value) = (Mind::default(), Mine::default());
    let flick = |mind: &mut Mind, value: &mut Mine, by: f64| {
        run(&kit, mind, value, Deed::Hold, at(500.0));
        run(&kit, mind, value, Deed::Move, at(500.0 + by));
        run(&kit, mind, value, Deed::Release, at(500.0 + by));
    };
    flick(&mut mind, &mut value, -60.0);
    assert_eq!(value.at, "b");
    flick(&mut mind, &mut value, -20.0);
    assert_eq!(value.at, "b");
    flick(&mut mind, &mut value, -700.0);
    assert_eq!(value.at, "d");
    flick(&mut mind, &mut value, 5000.0);
    assert_eq!(value.at, "a");
    for key in ["End", "ArrowLeft", "Home", "ArrowLeft"] {
        run(&kit, &mut mind, &mut value, Deed::Key, Press { key: key.into(), ..Press::default() });
    }
    assert_eq!(value.at, "a");
    assert_eq!(heard(), ["b", "d", "a", "e", "d", "a"]);
    let started = run(&kit, &mut mind, &mut value, Deed::Play, Press::default());
    let (wait, act) = started.later.into_iter().next().unwrap();
    assert!(wait == 5000 && mind.line.play);
    let mut next = Some(act);
    let mut count = 0;
    while let Some(Act::Line(deed)) = next.take() {
        count += 1;
        next = run(&kit, &mut mind, &mut value, deed, Press::default()).later.into_iter().next().map(|(_, act)| act);
    }
    assert_eq!((count, value.at.as_str(), mind.line.play), (5, "e", false));
    run(&kit, &mut mind, &mut value, Deed::Tick(0), Press::default());
    assert_eq!(value.at, "e");
}

#[test]
fn new_events_wait_until_asked_for() {
    let kit = kit(&["fresh"], five());
    let (mut mind, mut value) = (Mind::default(), Mine { at: String::new(), known: vec!["c".into(), "d".into(), "e".into()] });
    assert_eq!(kit.news(&value), ["a", "b"]);
    assert_eq!(kit.shown(&mind.line, &value), [2, 3, 4]);
    run(&kit, &mut mind, &mut value, Deed::Fresh, Press::default());
    assert_eq!(kit.shown(&mind.line, &value).len(), 5);
    assert_eq!(mind.line.news, ["a", "b"]);
}

#[test]
fn filters_search_and_turn() {
    let items = vec![milestone("Login fix").kind("Fix"), milestone("Dark mode").kind("Feature").tags(["design"]), milestone("Crash fix").kind("Fix")];
    let kit = kit(&["filter", "search", "sortable", "pick"], items);
    let (mut mind, mut value) = (Mind::default(), Mine::default());
    run(&kit, &mut mind, &mut value, Deed::Tab("Fix".into()), Press::default());
    assert_eq!(kit.shown(&mind.line, &value), [0, 2]);
    assert_eq!(mind.said, "Fix, 2 events");
    run(&kit, &mut mind, &mut value, Deed::Turn, Press::default());
    assert_eq!(kit.shown(&mind.line, &value), [2, 0]);
    run(&kit, &mut mind, &mut value, Deed::Tab(String::new()), Press::default());
    run(&kit, &mut mind, &mut value, Deed::Find, Press { value: "DESIGN".into(), ..Press::default() });
    assert_eq!(kit.shown(&mind.line, &value), [1]);
    run(&kit, &mut mind, &mut value, Deed::Pick("Dark mode".into()), Press::default());
    assert_eq!(value.at, "Dark mode");
    let saved = kit.save(&mind, &value);
    let mut other = Mind::default();
    assert_eq!(kit.load(&mut other, &saved).at, "Dark mode");
    run(&kit, &mut mind, &mut value, Deed::Pick("Dark mode".into()), Press::default());
    assert_eq!(value.at, "");
}

#[test]
fn rich_pages() {
    let bound = page(|| {
        let chosen = state(String::from("b"));
        timeline!(items: ["a", "b", "c"], pick, bind: chosen, change: |_key: String| {}, title: "Events", text: "All of them", aside: btn!("New"), footer: badge!("End"))
    });
    assert_eq!(bound.matches("aria-pressed=\"true\"").count(), 1);
    let story = page(|| timeline!(items: ["a", "b", "c"], story, play, label: "Our story"));
    assert!(story.contains("aria-roledescription=\"carousel\"") && story.matches("inert").count() == 2);
    let own = page(|| timeline!(items: [milestone("a").with(btn!("Track")), milestone("b"), "c"], more: 2));
    assert!(own.contains("Track") && own.contains("Show 1 more") && own.matches("data-late").count() >= 1);
    let twins = page(|| timeline!(items: ["Same", "Same"], pick));
    assert!(twins.contains("Same"));
    let plan = page(|| timeline!(items: [milestone("Design").on("2026-01-05").until("2026-02-10").progress(50), milestone("Launch").on("2026-03-02")], gantt, zoom, today: "2026-02-01"));
    assert!(plan.contains("ot-tl-gem") && plan.contains("ot-tl-here") && plan.matches("type=\"radio\"").count() == 3);
    let day = page(|| timeline!(items: [milestone("Standup").on("2026-02-01T09:00").until("2026-02-01T09:15"), milestone("Review").on("2026-02-01T10:00").duration("1h")], agenda, today: "2026-02-01T10:30"));
    assert!(day.contains("ot-tl-clock") && day.contains("9:00") && day.contains("11:00"), "{}", body(&day));
}
