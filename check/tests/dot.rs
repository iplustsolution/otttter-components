#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::dot::{minutes, saver, Day, Deed, Kit, Mine, Uptime};
use otttter_components::kit::entry::teller;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Dot;
use otttter_components::{dot, iconbtn, icons, service, Strs};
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

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Mine,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Dot<()>)) -> Hand {
        let mut p = Dot::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Dot::<()>::WORDS));
        p.change = Some(teller(hear));
        p.saved = Some(saver(|mine| hear(format!("{}/{}/{}", mine.status, mine.message, mine.minutes))));
        set(&mut p);
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now: Mine { status: "online".into(), ..Mine::default() } }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Mine> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Dot(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Mine> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, at: usize, key: &str) -> Option<String> {
        self.with(Deed::Key(at), Press { key: key.into(), ..Press::default() }).focus
    }
}

#[test]
fn a_plain_dot_stays_small_and_needs_no_page_code() {
    let one = page(|| dot!(green));
    assert!(one.len() < 170, "{} {one}", one.len());
    assert!(!one.contains("<style") && !one.contains("id="));
    let labelled = page(|| dot!(green, label: "Online"));
    assert!(labelled.len() < 420, "{} {labelled}", labelled.len());
    let many = page(|| div![(0..200).map(|at| if at % 2 == 0 { dot!(green) } else { dot!(red, label: "Busy") }).collect::<Vec<Node>>()]);
    assert_eq!(many.matches("bg-red-500").count(), 100);
}

#[test]
fn a_plain_dot_draws_without_a_component_around_it() {
    assert!(dot!(status: "away", shape).to_string().contains("aria-label=\"Away\""));
    assert!(dot!(uptime: [100, 100]).to_string().contains("100% uptime"));
}

#[test]
fn your_classes_and_clicks_win() {
    let mine = page(|| dot!(green, label: "Online", dot_class: "size-4", class: "gap-5", id: "me"));
    assert!(mine.contains("size-4") && !mine.contains("size-2.5") && mine.contains("gap-5") && !mine.contains("gap-2 ") && mine.contains("id=\"me\""));
    assert!(page(|| dot!(red, data-kind: "x")).contains("data-kind=\"x\""));
    assert!(page(|| dot!(red, label: "Read", href: "/a")).starts_with("<a "));
    assert!(page(|| dot!(red, label: "Read", button)).starts_with("<button "));
}

#[test]
fn counts_hide_at_zero_stop_at_the_limit_and_roll() {
    assert!(page(|| dot!(count: 0)).contains("hidden"));
    assert!(!page(|| dot!(count: 0, zero)).contains("hidden"));
    let over = page(|| dot!(count: 120, max: 99, corner));
    assert!(over.contains("99+") && over.contains("role=\"status\"") && over.contains("-top-1"));
    assert!(!over.contains("relative"));
    let rolling = page(|| dot!(count: 42, roll));
    assert!(rolling.contains("-translate-y-[4em]") && rolling.contains("-translate-y-[2em]") && rolling.contains("aria-label=\"42\""));
}

#[test]
fn a_status_brings_its_color_its_shape_and_its_word() {
    let away = page(|| dot!(status: "brb", shape));
    assert!(away.contains("fill-amber-500") && away.contains("aria-label=\"Away\""));
    assert!(page(|| dot!(status: "busy", say)).contains(">Busy<"));
    assert!(page(|| dot!(status: "busy", say, texts: [("busy", "Occupé")])).contains(">Occupé<"));
    let own = page(|| dot!(status: "Reviewing", say));
    assert!(own.contains(">Reviewing<") && own.contains("bg-stone-500"));
    let told = page(|| dot!(status: "busy", label: "Maya"));
    assert!(told.contains("sr-only") && told.contains("Busy"));
    assert!(page(|| dot!(status: "live", say, since: 0, now: 3.0 * 3_600_000.0)).contains("for 3 h"));
    assert!(page(|| dot!(status: "offline", say, since: 1.0, now: 61_000.0)).contains("1 min ago"));
    assert!(page(|| dot!(status: "live", say, since: 1.0, now: 126_000.0, timer)).contains("2:05"));
}

#[test]
fn gauges_say_what_they_draw() {
    assert!(page(|| dot!(battery: 15)).contains("Battery 15%"));
    assert!(page(|| dot!(battery: 15)).contains("fill-red-500"));
    assert!(page(|| dot!(battery: 15, charging)).contains("Battery 15%, charging"));
    assert!(page(|| dot!(signal: 1)).contains("Weak signal"));
    assert!(page(|| dot!(level: 0.7)).contains("70 100"));
    assert!(page(|| dot!(level: 70, percent)).contains(">70%<"));
    assert!(page(|| dot!(latency: 42)).contains(">42 ms<"));
    assert!(page(|| dot!(latency: 450)).contains("bg-red-500"));
    assert!(page(|| dot!(latency: 450, limits: [500, 900])).contains("bg-emerald-500"));
    assert!(page(|| dot!(trend: -3)).contains("fill-red-500"));
    assert!(page(|| dot!(trend: -3, lower)).contains("fill-emerald-500"));
    assert!(page(|| dot!(trend: f64::NAN)).contains("No change"));
    assert!(page(|| dot!(steps: [("Build", "passed"), ("Ship", "failed")])).contains("Build: Passed, Ship: Failed"));
    assert!(page(|| dot!(build: "failing")).contains(">Failing<"));
}

#[test]
fn days_know_how_good_they_were() {
    let days = Uptime::from([(100.0, ""), (99.5, "Slow for 9 min"), (50.0, "Down"), (-1.0, "")]);
    let keys: Vec<&str> = days.0.iter().map(|day| day.key).collect();
    assert_eq!(keys, ["ok", "slow", "down", "unknown"]);
    assert_eq!(days.average().map(|all| (all * 100.0).round()), Some(8317.0));
    assert_eq!(Uptime::from(["ok", "down"]).average(), None);
    assert_eq!(Day::from("maintenance").key, "repair");
    assert_eq!(Uptime::default().average(), None);
}

#[test]
fn every_day_has_its_own_words() {
    let line = page(|| dot!(label: "API", status: "ok", uptime: [100.0, 99.991, 80.0], today: "2026-03-01", events: [("2026-02-27", "Network work"), ("0", "Data center fire")]));
    assert!(line.contains("Fri, 27 Feb 2026\n100% up\nNetwork work"), "{line}");
    assert!(line.contains("Sun, 1 Mar 2026\n80% up\nData center fire"));
    assert!(line.contains("99.99% up") && line.contains("93.33% uptime"));
    assert_eq!(line.matches("data-tip=\"").count(), 3);
    assert!(page(|| dot!(uptime: vec![100; 90])).contains("89 days ago"));
}

#[test]
fn a_status_page_takes_the_worst_state() {
    let good = page(|| dot!(services: [("API", "ok"), ("Mail", "ok")]));
    assert!(good.contains("All systems normal") && !good.contains("ot-dt-days{"));
    let some = page(|| dot!(services: [("API", "ok"), ("Mail", "down"), ("Web", "slow")]));
    assert!(some.contains("Some systems are down"));
    assert!(page(|| dot!(services: [("API", "down")])).contains("Major outage"));
    assert!(page(|| dot!(services: [("API", "maintenance")])).contains("Maintenance in progress"));
    let groups = page(|| dot!(services: [service("API").group("Core"), service("Mail").group("Extra").status("slow"), service("SMS").group("Extra")]));
    assert!(groups.contains("1 of 1 normal") && groups.contains("1 of 2 normal"));
    assert_eq!(groups.matches(" open").count(), 1);
    assert!(page(|| dot!(pill, services: [("API", "ok"), ("Mail", "slow")])).contains("Some systems are slow"));
    page(|| dot!(services: Vec::<(String, String)>::new()));
}

#[test]
fn on_a_child_the_dot_cuts_its_place_out() {
    let cut = page(|| dot!(status: "online", bottom_right, on: iconbtn!(icons::bell(), label: "Alerts")));
    assert!(cut.contains("mask-image") && cut.contains("top-[85.4%]") && cut.contains("aria-label=\"Online\""));
    let count = page(|| dot!(count: 3, on: iconbtn!(icons::bell(), label: "Alerts")));
    assert!(count.contains("ot-dt-hole [--dt-x") && count.contains("[--dt-n:1]") && count.contains("top-[6%]") && !count.contains("ring-white"));
    let wide = page(|| dot!(count: 120, max: 99, round, on: iconbtn!(icons::bell(), label: "Alerts")));
    assert!(wide.contains("[--dt-n:3]") && wide.contains("top-[14.6%]"));
    let ringed = page(|| dot!(count: 3, ring, on: iconbtn!(icons::bell(), label: "Alerts")));
    assert!(ringed.contains("ring-white") && !ringed.contains("<style"));
    assert!(page(|| dot!(count: 123_456_789, on: iconbtn!(icons::bell(), label: "Alerts"))).contains("ring-white"));
    assert!(!page(|| dot!(count: 0, on: iconbtn!(icons::bell(), label: "Alerts"))).contains("ot-dt-hole [--dt-x"));
    assert!(!page(|| dot!(count: 0, on: iconbtn!(icons::bell(), label: "Alerts"))).contains("aria-label=\"0\""));
}

#[test]
fn motion_brings_only_its_own_style() {
    assert!(!page(|| dot!(red, ping)).contains("<style"));
    let ripple = page(|| dot!(red, ripple));
    assert!(ripple.contains("ot-dt-rip{") && !ripple.contains("ot-dt-orbit") && !ripple.contains("ot-dt-page"));
}

#[test]
fn a_skin_dresses_the_bigger_forms_only() {
    let pill = page(|| dot!(status: "live", pill, neon));
    assert!(pill.contains("data-coat=\"neon\"") && pill.contains("[data-coat=neon]{") && !pill.contains("[data-coat=aurora]{") && !pill.contains("ot-dt-page{"));
    assert!(page(|| dot!(card, clay, status: "ok", label: "Room")).contains("data-coat=\"clay\""));
    assert!(page(|| dot!(island, aurora, status: "live", label: "Call")).contains("ot-dt-isle ot-dt-coat"));
    assert!(page(|| dot!(terminal, services: [("API", "ok")])).contains("data-coat=\"terminal\""));
    assert!(!page(|| dot!(green, neon)).contains("<style"));
    assert!(!page(|| dot!(status: "live", pill)).contains("data-coat"));
}

#[test]
fn values_keep_their_order_from_right_to_left() {
    assert!(page(|| dot!(latency: 42, label: "Oslo")).contains("[unicode-bidi:plaintext]"));
    assert!(page(|| dot!(count: 120, max: 99)).contains("dir=\"ltr\""));
    assert!(!page(|| dot!(green, label: "Online")).contains("unicode-bidi"));
}

#[test]
fn the_picker_chooses_writes_and_forgets() {
    heard();
    let mut hand = Hand::new(&["message", "timed"], |p| p.messages = Some(Strs::from(["At lunch"])));
    hand.act(Deed::Pick(1));
    assert_eq!(heard(), ["away", "away//0"]);
    assert_eq!(hand.mind.said, "Status set to Away");
    hand.act(Deed::Pick(1));
    assert_eq!(heard(), ["away//0"]);
    hand.with(Deed::Type, Press { value: "Gym".into(), ..Press::default() });
    assert_eq!((hand.now.message.as_str(), heard().len()), ("Gym", 0));
    hand.act(Deed::Kept);
    assert_eq!(heard(), ["away/Gym/0"]);
    hand.act(Deed::Ready(0));
    assert_eq!(hand.now.message, "At lunch");
    hand.act(Deed::Ready(0));
    assert_eq!(hand.now.message, "");
    hand.act(Deed::Time(2));
    assert_eq!((hand.now.minutes, hand.now.until), (60, 0.0));
    hand.act(Deed::Time(0));
    assert_eq!(hand.now.minutes, 0);
    hand.act(Deed::Pick(99));
    assert_eq!(hand.now.status, "away");
}

#[test]
fn the_picker_walks_with_the_keys() {
    let mut hand = Hand::new(&[], |_| {});
    assert_eq!(hand.key(0, "ArrowDown").as_deref(), Some("status-o1-1"));
    assert_eq!(hand.key(4, "ArrowDown").as_deref(), Some("status-o1-0"));
    assert_eq!(hand.key(0, "ArrowUp").as_deref(), Some("status-o1-4"));
    assert_eq!(hand.key(0, "End").as_deref(), Some("status-o1-4"));
    assert_eq!(hand.key(0, "o").as_deref(), Some("status-o1-4"));
    assert_eq!(hand.key(0, "Tab"), None);
    assert_eq!(hand.now.status, "online");
}

#[test]
fn the_picker_keeps_its_place_between_visits() {
    let hand = Hand::new(&[], |_| {});
    let mine = Mine { status: "busy".into(), message: "Line one\ntwo".into(), minutes: 30, until: 1234.0 };
    let text = hand.kit.save(&hand.mind, &mine);
    assert_eq!(hand.kit.load(&mut Mind::default(), &text), mine);
    assert_eq!(hand.kit.load(&mut Mind::default(), "nonsense").status, "online");
    assert_eq!([minutes("30 min"), minutes("1 hour"), minutes("1.5 h"), minutes("2 days"), minutes("45"), minutes("soon")], [30, 60, 90, 2880, 45, 0]);
}

#[test]
fn the_picker_page_is_sound() {
    let picker = page(|| dot!("", bind: state(String::from("away")), message, timed, messages: ["At lunch"], label: "Your status", name: "status"));
    assert!(picker.contains("aria-label=\"Your status: Away\"") && picker.contains("name=\"status\""));
    assert_eq!(picker.matches("aria-checked=\"true\"").count(), 1);
    assert_eq!(picker.matches("role=\"radio\"").count(), 5);
}
