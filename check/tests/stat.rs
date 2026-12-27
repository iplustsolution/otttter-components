#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::stat::figure::{cells, percent, read, Format};
use otttter_components::kit::stat::meter::{fraction, grade, letter, streak, Goal, Mood};
use otttter_components::kit::stat::plot::smooth;
use otttter_components::kit::stat::{beaten, pinner, set, setter, Deed, Kit, Mine};
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::{Stat, StatSet};
use otttter_components::{icons, metric, spark, stat, stats, Num};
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
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

fn show(kind: &str, currency: &str, locale: &str, value: f64) -> String {
    let [kind, currency, locale] = [kind, currency, locale].map(|text| Some(text).filter(|text| !text.is_empty()));
    Format::new(kind, currency, locale).write(value).replace(['\u{a0}', '\u{202f}'], " ").replace('\u{2212}', "-")
}

fn press(value: &str, key: &str) -> Press {
    Press { value: value.into(), key: key.into(), ..Press::default() }
}

struct Hand<K: Engine<Value = String>> {
    kit: K,
    mind: Mind,
    value: String,
}

impl<K: Engine<Value = String>> Hand<K> {
    fn does(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.value, &Act::Stat(deed), &press);
        if let Some(value) = &deeds.value {
            self.value = value.clone();
        }
        for call in std::mem::take(&mut deeds.calls) {
            call();
        }
        deeds
    }

    fn tap(&mut self, deed: Deed) -> Deeds<String> {
        self.does(deed, Press::default())
    }
}

#[test]
fn numbers_read_the_way_people_write_them() {
    for (value, want) in [(0.0, "0"), (999.0, "999"), (999.4, "999.4"), (999.95, "1K"), (1234.0, "1.2K"), (12_345.0, "12.3K"), (999_949.0, "999.9K"), (999_950.0, "1M"), (1_500_000.0, "1.5M"), (2.5e9, "2.5B"), (-1_250_000.0, "-1.3M")] {
        assert_eq!(show("compact", "", "", value), want, "{value}");
    }
    assert_eq!(show("", "", "", 1_234_567.0), "1,234,567");
    assert_eq!(show("", "", "", -0.0), "0");
    assert_eq!(show("", "", "", 1234.5), "1,234.5");
    assert_eq!(show("", "", "", 0.1 + 0.2), "0.3");
    assert_eq!(show("", "USD", "", 128_430.0), "$128,430");
    assert_eq!(show("", "USD", "", 1280.5), "$1,280.50");
    assert_eq!(show("", "USD", "", -42.0), "-$42");
    assert_eq!(show("", "INR", "", 12_345_678.0), "₹1,23,45,678");
    assert_eq!(show("compact", "INR", "", 12_500_000.0), "₹1.3Cr");
    assert_eq!(show("compact", "INR", "", 250_000.0), "₹2.5L");
    assert_eq!(show("", "EUR", "de", 1_234_567.5), "1.234.567,50 €");
    assert_eq!(show("", "JPY", "", 1200.4), "¥1,200");
    assert_eq!(show("percent", "", "", 12.5), "12.5%");
    assert_eq!(show("percent", "", "", 0.0), "0%");
    assert_eq!(show("percent", "", "de", 12.5), "12,5 %");
    assert_eq!(show("bytes", "", "", 0.0), "0 B");
    assert_eq!(show("bytes", "", "", 1536.0), "1.5 KB");
    assert_eq!(show("seconds", "", "", 3725.0), "1h 02m");
    assert_eq!(show("ms", "", "", 42.0), "42 ms");
    assert_eq!(show("clock", "", "", 125.0), "2:05");
    assert_eq!(show("ordinal", "", "", 22.0), "22nd");
    assert_eq!(show("ordinal", "", "", 112.0), "112th");
    assert_eq!(show("", "", "", f64::NAN), "—");
    assert_eq!(show("", "", "", f64::INFINITY), "—");
    assert_eq!(show("compact", "", "", 1e15), "1,000T");
}

#[test]
fn changes_are_counted_right() {
    let plain = Format::default();
    let text = |now: f64, then: f64| plain.change(now, then, false).map(|change| (change.way, change.text.replace('\u{2212}', "-")));
    assert_eq!(text(112.0, 100.0), Some((1, "+12%".into())));
    assert_eq!(text(75.0, 100.0), Some((-1, "-25%".into())));
    assert_eq!(text(100.0, 100.0), Some((0, "0%".into())));
    assert_eq!(text(5.0, 0.0), Some((1, "+5".into())));
    assert_eq!(text(0.0, 0.0), Some((0, "0%".into())));
    assert_eq!(text(0.0, 50.0), Some((-1, "-100%".into())));
    assert_eq!(text(-50.0, -100.0), Some((1, "+50%".into())));
    assert_eq!(text(-150.0, -100.0), Some((-1, "-50%".into())));
    assert_eq!(text(10.0, -10.0), Some((1, "+200%".into())));
    assert_eq!(text(100_001.0, 100_000.0), Some((1, "<0.1%".into())));
    assert_eq!(text(f64::NAN, 1.0), None);
    let share = Format::new(Some("percent"), None, None);
    assert_eq!(share.change(4.2, 3.8, false).map(|change| change.text.replace('\u{a0}', " ")), Some("+0.4 pts".into()));
    assert_eq!(plain.change(5.0, 0.0, false).map(|change| change.said), Some("+5 from zero".into()));
    let place = plain.place;
    assert_eq!([0.0, 0.004, 0.0001, 0.5, 0.996, 1.0, 1.25].map(|value| percent(value, place)), ["0%", "0.4%", "0.1%", "50%", "99%", "100%", "125%"]);
    assert_eq!([0.5, 50.0, 100.0, 0.0, -3.0, f64::NAN].map(fraction), [0.5, 0.5, 1.0, 0.0, 0.0, 0.0]);
    assert_eq!([read("$1,250.50"), read("12k"), read("1.5M"), read("-3"), read("abc")], [Some(1250.5), Some(12_000.0), Some(1.5e6), Some(-3.0), None]);
    assert_eq!(beaten((f64::NAN, 0, 0), Some(4.0)), (4.0, 0, 0));
    assert_eq!(beaten((4.0, 0, 0), Some(5.0)), (5.0, 1, 1));
    assert_eq!(beaten((5.0, 1, 1), Some(5.0)), (5.0, 1, 1));
}

#[test]
fn goals_moods_and_streaks_are_judged() {
    let goal = |value: f64, goal: f64, pace: Option<f64>| Goal { value, goal, pace, ink: "" }.verdict();
    assert_eq!(goal(68.0, 100.0, Some(60.0)), ("good", "8% ahead of pace".into()));
    assert_eq!(goal(55.0, 100.0, Some(60.0)), ("warn", "5% behind pace".into()));
    assert_eq!(goal(30.0, 100.0, Some(0.6)), ("bad", "30% behind pace".into()));
    assert_eq!(goal(60.0, 100.0, Some(0.6)), ("good", "On pace".into()));
    assert_eq!(goal(120.0, 100.0, Some(0.6)), ("good", "Goal reached".into()));
    assert_eq!(goal(5.0, 0.0, None), ("", String::new()));
    assert_eq!(Mood::judge(1.2, Some(2.5), Some(4.0)), Some(Mood::Good));
    assert_eq!(Mood::judge(3.0, Some(2.5), Some(4.0)), Some(Mood::Watch));
    assert_eq!(Mood::judge(9.0, Some(2.5), Some(4.0)), Some(Mood::Poor));
    assert_eq!(Mood::judge(95.0, Some(90.0), Some(50.0)), Some(Mood::Good));
    assert_eq!(Mood::judge(1.0, None, None), None);
    assert_eq!([95.0, 80.0, 60.0, 10.0].map(|score| grade(score).0), ["Excellent", "Good", "Fair", "Poor"]);
    assert_eq!([95.0, 80.0, 60.0, 10.0].map(letter), ["A", "B", "D", "F"]);
    assert_eq!(streak(&[1.0, 0.0, 1.0, 1.0, 1.0]), 3);
    assert_eq!(streak(&[1.0, 1.0, 0.0]), 2);
    assert_eq!(streak(&[1.0, 0.0, 0.0]), 0);
    assert_eq!(streak(&[]), 0);
}

#[test]
fn lines_keep_their_parts_and_digits_keep_their_place() {
    let few = [(0.0, 10.0), (50.0, 90.0), (100.0, 20.0)];
    let many: Vec<(f64, f64)> = (0..30).map(|at| (at as f64 * 3.0, (at % 7) as f64 * 10.0)).collect();
    for points in [&few[..], &few[..2], &many[..]] {
        let path = smooth(points, 60);
        assert_eq!(path.matches('C').count(), 60);
        assert!(path.starts_with(&format!("M{:.2} {:.2}", points[0].0, points[0].1)));
        assert!(path.ends_with(&format!("{:.2} {:.2}", points[points.len() - 1].0, points[points.len() - 1].1)));
        assert!(!path.contains("NaN"));
    }
    let keys = |text: &str| cells::<()>(text, false).kids.len();
    assert_eq!(keys("$1,250.50"), 9);
}

#[test]
fn a_plain_stat_writes_what_it_always_wrote() {
    let page = page(|| stat!("Revenue", "$48,200", change: "+12%", hint: "vs last month"));
    assert_eq!(page.matches("<style").count(), 0);
    assert!(!page.contains("ot-sa"));
    assert!(page.starts_with("<div class=\"group/stat relative flex min-w-0 flex-col transition duration-200 gap-2 rounded-2xl"));
    assert!(page.contains("<p class=\"truncate text-sm font-medium"));
    assert!(page.contains(">Revenue</p></div><div class=\"flex flex-wrap items-baseline gap-x-2.5 gap-y-1\"><p class=\"min-w-0 break-words font-semibold tabular-nums tracking-[-0.03em] text-3xl text-stone-950 dark:text-white\">$48,200</p>"));
    assert!(page.contains("title=\"Up\"><span class=\"inline-flex\" aria-hidden=\"true\"><svg"));
    assert!(page.contains("</svg></span><span class=\"sr-only\">Up </span>+12%</span></div><p class=\"text-xs"));
    assert!(page.ends_with(">vs last month</p></div>"));
}

#[test]
fn old_words_children_and_links_still_work() {
    let page = page(|| div![
        stat!("Errors", "3", change: "-2", inverse, href: "/errors", id: "errors", class: "mt-4", solid, blue),
        stat!(label: "Users", change: "0", level, span!["1,204"], p!["Now"]),
        stat!("Card", "9", icon: icons::users(), outline, success, lg, rounded),
        stat!("Spark", "9", spark!([1, 5, 3])),
    ]);
    assert!(page.contains("<a class=") && page.contains("href=\"/errors\"") && page.contains("id=\"errors\"") && page.contains("mt-4"));
    assert!(page.contains("<span>1,204</span></p>") && page.contains("<p>Now</p>"));
    assert_eq!(page.matches("<style").count(), 0);
}

#[test]
fn loops_and_flips_are_safe() {
    let page = page(|| {
        let on = state(true);
        let list: Vec<Node> = (0..200).map(|at| if at % 2 == 0 { stat!(label: format!("Row {at}"), number: at, line: [at, at + 2, at + 1], from: 3) } else { stat!(label: format!("Row {at}"), value: "4") }).collect();
        div![if on.get() { stat!("One", number: 4) } else { stat!("One", number: 5, area: [1, 2]) }, list]
    });
    assert!(page.contains("Row 199"));
}

#[test]
fn numbers_shapes_and_meters_follow_the_rules() {
    let page = page(|| div![
        stat!("Revenue", number: 128_430, currency: "USD", from: 114_000, area: [3, 5, 4, 8, 9], labels: ["M", "T", "W", "T", "F"], count_up, live),
        stat!("Orders", number: 1204, format: "compact", bars: [3, -5, 4], marks, hint: "This week", compact, icon: icons::users()),
        stat!("Lag", number: 320, format: "ms", good: 200, warn: 500, line: [200, 300, 320], target: 250, target_text: "Limit", band: [100, 260], split),
        stat!("Goal", progress: 68_400, goal: 100_000, pace: 60, currency: "USD"),
        stat!("Goal in ring", ring: 72, number: 36, tip: "Half a day"),
        stat!("Ring", ring: 0.4), stat!("Load", gauge: 72, zones: [50, 80, 100], unit: "%"), stat!("Fill", gauge: 40),
        stat!("Disk", quota: 92, limit: 100, unit: "GB"), stat!("Speed", bullet: 70, target: 80, zones: [40, 75, 100]),
        stat!("Money", number: 100, segments: [("Rent", 60), ("Food", 30), ("Fun", 10)]),
        stat!("Signup", number: 3, funnel: [("Visit", 100), ("Join", 40), ("Pay", 12)]),
        stat!("Ten", number: 38, people: 0.38), stat!("Phone", number: 81, battery: 81, format: "percent"), stat!("Heat", thermometer: 21, min: 0, max: 40, unit: "°C"),
        stat!("Build", "Slow", traffic: "amber"), stat!("Health", score: 86, hint: "Better than most"),
        stat!("Days", streak: [1, 1, 0, 1, 1], days: ["M", "T", "W", "T", "F"], unit: "days"),
        stat!("Plan", number: 9, top: [("A", 5), ("B", 4)], breakdown: [("C", 1), ("D", 2)], timeline: [("Paid", "Mon"), ("Sent", "Tue")]),
        stat!("Now", a: ("This week", 420), b: ("Last week", 380)), stat!("Vote", a: ("Yes", 60), b: ("No", 40), versus),
        stat!("Year", number: 40, heat: [1, 0, 3, 4, 0, 1, 2, 5]), stat!("Coin", number: 4, candles: [[1, 5, 0, 4], [4, 6, 2, 3]]),
        stat!("Sale ends", until: "2099-01-01"), stat!("Wins", number: 3, winloss: [1, -1, 0, 1]),
        stat!("Bad", number: f64::NAN), stat!("Broken", number: 4, error: "Could not load", onretry: || {}), stat!("Wait", number: 4, loading: true, line: [1, 2]),
        stat!("Secret", number: 4, mask, line: [1, 2]), stat!("Go", number: 4, href: "/go", mask, footer: p!["Foot"], more: p!["More"], insight: "Up a lot"),
        stat!("Skins", number: 4, neon, blue), stat!("Skins", number: 4, terminal, green, area: [1, 4]), stat!("Fast", number: 4, ticker, icon: "a"), stat!("Tiny", number: 4, inline, line: [1, 2]),
        stat!("Hero", number: 4, hero, center), stat!("Tile", number: 4, tile, area: [1, 4, 2], faint, icon: icons::users(), accent, reverse, alert, stale, updated: "2 min ago", badge: "Pro", rank: 1),
    ]);
    assert!(page.contains("$128,430"));
    assert!(page.contains("+12.7%"));
    assert!(page.contains("8% ahead of pace"));
    assert!(page.contains("Almost full"));
    assert!(page.contains("No data yet"));
    assert!(!page.contains("style=\""));
}

#[test]
fn sets_follow_the_rules() {
    let page = page(|| div![
        stats!([("Revenue", 128_430, 114_000), ("Users", "12k", "+4%"), metric("Rate").number(4.2).percent().from(3.8)], label: "This month"),
        stats!([("Revenue", 1, 2, [1, 4, 2]), ("Users", 4, 3, [4, 1, 2])], tabs, label: "Traffic", labels: ["A", "B", "C"], change: hear),
        stats!([("A", 1), ("B", 2)], band, count_up), stats!([("A", 1), ("B", 2)], grid, rise, soft, blue), stats!([("A", 1), ("B", 2)], strip),
        stats!([("A", 1), ("B", 2)], marquee), stats!([metric("A").number(1).area([1, 2]), metric("B").number(2)], bento), stats!([metric("A").number(1).line([1, 2]).hint("x"), metric("B").value("2").change("+1%")], table),
        stats!(items: [("10k+", "Developers")]), stats!("Numbers", items: [("10k+", "Developers")]),
    ]);
    assert_eq!(page.matches("role=\"tab\"").count(), 2);
    assert_eq!(page.matches("aria-selected=\"true\"").count(), 1);
    assert!(page.contains("+0.4\u{a0}pts"));
    assert!(page.contains("<dt"));
}

fn market() -> Hand<Kit> {
    let p: Stat<()> = Stat {
        label: Some("Price".into()),
        currency: Some("USD".into()),
        periods: Some([metric("Day").area([10, 12, 11]).labels(["9", "10", "11"]), metric("Week").area([8, 9, 12, 20])].into()),
        units: Some([("USD", 1), ("EUR", 2)].into()),
        goal: Some(Num(50.0)),
        onperiod: Some(teller(hear)),
        ongoal: Some(setter(|goal| hear(format!("goal {goal}")))),
        onpin: Some(pinner(|on| hear(format!("pin {on}")))),
        look: otttter_components::Look { words: vec!["scrub", "pin", "copy", "goal_edit"], ..Default::default() },
        ..Stat::default()
    };
    Hand { value: p.start(), kit: Kit::new(p, "s").0, mind: Mind::default() }
}

fn number(hand: &Hand<Kit>) -> Option<f64> {
    hand.kit.worn(&hand.mind.stat, &hand.value).main_number()
}

#[test]
fn the_hand_changes_the_number() {
    let mut hand = market();
    assert_eq!((hand.value.as_str(), number(&hand)), ("Day", Some(11.0)));
    hand.tap(Deed::At(1));
    assert_eq!(number(&hand), Some(12.0));
    assert_eq!(hand.kit.worn(&hand.mind.stat, &hand.value).hint.as_deref(), Some("10"));
    hand.tap(Deed::At(99));
    assert_eq!(number(&hand), Some(11.0));
    let mut cents: Stat<()> = Stat { currency: Some("USD".into()), area: Some([1.0, 2.5].into()), ..Stat::default() };
    cents.steady();
    assert_eq!([2.0, 2.5].map(|value| cents.style().write(value)), ["$2.00", "$2.50"]);
    hand.tap(Deed::Leave);
    assert_eq!(hand.mind.stat.at, None);
    hand.does(Deed::Slide, press("0", ""));
    assert_eq!(number(&hand), Some(10.0));
    hand.does(Deed::SlideKey, press("", "Escape"));
    assert_eq!(hand.mind.stat.at, None);
    hand.does(Deed::Slide, press("junk", ""));
    assert_eq!(hand.mind.stat.at, None);
    hand.tap(Deed::Period(1));
    assert_eq!((hand.value.as_str(), number(&hand)), ("Week", Some(20.0)));
    hand.tap(Deed::Period(1));
    hand.tap(Deed::Period(9));
    assert_eq!(heard(), ["Week"]);
    hand.tap(Deed::Unit);
    let now = hand.kit.worn(&hand.mind.stat, &hand.value);
    assert_eq!((now.main_number(), now.currency.as_deref()), (Some(40.0), Some("EUR")));
    hand.tap(Deed::Unit);
    assert_eq!(number(&hand), Some(20.0));
}

#[test]
fn tools_answer() {
    let mut hand = market();
    let deeds = hand.tap(Deed::Copy);
    assert!(matches!(deeds.ask, Some(Ask::Copy(text)) if text == "$11"));
    let first = hand.mind.stat.stamp;
    hand.tap(Deed::Copy);
    hand.tap(Deed::Copied(first));
    assert!(hand.mind.stat.copied > 0);
    hand.tap(Deed::Copied(hand.mind.stat.stamp));
    assert_eq!(hand.mind.stat.copied, 0);
    hand.tap(Deed::Pin);
    hand.tap(Deed::Pin);
    assert_eq!(heard(), ["pin true", "pin false"]);
    assert_eq!(hand.tap(Deed::Goal).focus.as_deref(), Some("s-goal"));
    hand.does(Deed::GoalType, press("nope", ""));
    hand.does(Deed::GoalKey, press("", "Enter"));
    assert!(hand.mind.stat.draft.is_some() && heard().is_empty());
    hand.does(Deed::GoalType, press("$80k", ""));
    assert_eq!(hand.does(Deed::GoalKey, press("", "Enter")).focus.as_deref(), Some("s-edit"));
    assert_eq!((hand.mind.stat.goal, heard()), (Some(80_000.0), vec!["goal 80000".to_string()]));
    hand.tap(Deed::Goal);
    hand.does(Deed::GoalKey, press("", "Escape"));
    assert_eq!((hand.mind.stat.draft.clone(), hand.mind.stat.goal), (None, Some(80_000.0)));
    hand.tap(Deed::Pin);
    hand.tap(Deed::Unit);
    let saved = hand.kit.save(&hand.mind, &"Week".to_string());
    let mut fresh = Mind::default();
    assert_eq!(hand.kit.load(&mut fresh, &saved), "Week");
    assert_eq!((fresh.stat.pinned, fresh.stat.unit, fresh.stat.goal), (true, 1, Some(80_000.0)));
    assert_eq!(hand.kit.load(&mut fresh, "broken"), "Day");
    assert_eq!(fresh.stat, Mine::default());
}

#[test]
fn tabs_pick_the_chart() {
    let p: StatSet<()> = StatSet { metrics: Some([metric("A").area([1, 2, 3]), metric("B").bars([4, 5])].into()), change: Some(teller(hear)), ..StatSet::default() };
    let mut hand = Hand { value: p.first(), kit: set::Kit::new(p, "t").0, mind: Mind::default() };
    hand.tap(Deed::At(2));
    assert_eq!(hand.mind.stat.at, Some(2));
    hand.tap(Deed::Tab(1));
    assert_eq!((hand.value.as_str(), hand.mind.stat.at), ("B", None));
    assert_eq!(hand.does(Deed::TabKey(1), press("", "ArrowRight")).focus.as_deref(), Some("t-tab0"));
    assert_eq!(hand.value, "A");
    hand.does(Deed::TabKey(0), press("", "End"));
    hand.does(Deed::TabKey(1), press("", "Home"));
    hand.does(Deed::TabKey(0), press("", "x"));
    assert_eq!(heard(), ["B", "A", "B", "A"]);
}

fn sheet(page: &str) -> &str {
    page.split("<style>").nth(1).and_then(|rest| rest.split("</style>").next()).unwrap_or("")
}

#[test]
fn a_stat_carries_only_the_rules_it_wears() {
    let number = page(|| stat!("Users", number: 42));
    let (own, size) = (sheet(&number), sheet(&number).len());
    assert!(own.contains(".ot-sa-d") && own.contains("@keyframes ot-sa-up"));
    assert!([".ot-sa-hint", ".ot-sa-plot", ".ot-sa-ring", ".ot-sa-more", ".ot-sa-bone"].iter().all(|class| !own.contains(class)));
    assert!(size < 5_500, "{size}");
    let ring = page(|| stat!("Disk", ring: 82));
    assert!(sheet(&ring).contains(".ot-sa-ring") && !sheet(&ring).contains(".ot-sa-funnel"));
    let chart = page(|| stat!("Sales", number: 42, area: [1, 4, 2]));
    assert!(sheet(&chart).contains(".ot-sa-plot") && sheet(&chart).contains(".ot-sa-tip"));
    let old = page(|| stat!("Users", "42"));
    assert!(!old.contains("<style>"));
}

#[test]
fn rich_stats_follow_the_rules() {
    let page = page(|| {
        let period = state(String::from("Week"));
        let plan = state(String::from("b"));
        div![
            stat!("Price", currency: "USD", periods: [metric("Day").area([10, 12, 11]), metric("Week").area([8, 9, 12, 20])], bind: period, scrub, pin, copy, units: [("USD", 1), ("EUR", 0.9)], remember: "price", onperiod: hear),
            stat!("Orders", periods: [("Day", 4, 3), ("Week", 40, 50)], period: "Week"),
            stat!("Goal", progress: 40, goal: 100, goal_edit, ongoal: |_| {}),
            stat!("Load", number: 4, onrefresh: || {}, menu: span!["m"], aside: span!["a"], flash),
            stat!("A", number: 4, bind: plan, select: "a"), stat!("B", number: 5, bind: plan, select: "b"),
        ]
    });
    assert_eq!(page.matches("aria-pressed=\"true\"").count(), 1);
    assert!(page.contains("$20"));
    assert!(page.contains("−20%"));
    assert_eq!(page.matches("type=\"range\"").count(), 1);
}
