#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::numeric::{convert, grain, measure, wide,Act, Cell, Grip, Memo, Pace, Plan, Point, Rolls, Run, Step};
use otttter_components::kit::Stepper;
use otttter_components::*;

fn plan(props: Stepper<()>) -> Plan {
    let base = props.first_unit();
    props.plan((false, f64::INFINITY), &base, &base)
}

fn with(words: &[&'static str], props: Stepper<()>) -> Plan {
    let mut props = props;
    props.look.words.extend(words);
    plan(props)
}

fn span(low: i32, high: i32) -> Stepper<()> {
    Stepper { min: Some(low.into()), max: Some(high.into()), ..Stepper::default() }
}

fn run(plan: &Plan, memo: &mut Memo, now: f64, act: Act) -> f64 {
    plan.act(memo, now, act).value.unwrap_or(now)
}

fn typed(plan: &Plan, now: f64, text: &str) -> f64 {
    let mut memo = Memo::default();
    run(plan, &mut memo, now, Act::Type(text.into()));
    run(plan, &mut memo, now, Act::Keep)
}

#[test]
fn every_number_type_can_be_bound() {
    assert_eq!((3i8.to_f64(), 3u64.to_f64(), 2.5f32.to_f64()), (3.0, 3.0, 2.5));
    assert_eq!((i8::from_f64(400.0), u8::from_f64(-4.0), usize::from_f64(7.9)), (127, 0, 7));
    assert_eq!((Option::<i32>::from_f64(f64::NAN), Option::<i32>::from_f64(4.0)), (None, Some(4)));
    assert!(None::<u8>.to_f64().is_nan());
    assert_eq!(grain(1i32), (true, f64::from(i32::MAX)));
    assert_eq!(grain(1.0f64), (false, f64::INFINITY));
}

#[test]
fn steps_stay_inside_the_limits_and_say_when_they_hit_one() {
    let plan = plan(span(0, 12));
    let mut memo = Memo::default();
    assert_eq!(run(&plan, &mut memo, 11.0, Act::Step(true, Pace::One)), 12.0);
    let done = plan.act(&mut memo, 12.0, Act::Step(true, Pace::One));
    assert_eq!((done.value, done.hit, memo.bumps), (None, Some("max"), 1));
    assert_eq!(run(&plan, &mut memo, 5.0, Act::Step(true, Pace::Big)), 12.0);
    assert_eq!(plan.act(&mut memo, 0.0, Act::Click(false, Pace::One)).hit, Some("min"));
}

#[test]
fn big_and_small_steps_have_defaults_and_settings() {
    let free = plan(Stepper::default());
    assert_eq!((free.next(1.0, true, Pace::Big, None).0, free.next(1.0, true, Pace::Small, None).0), (11.0, 1.1));
    let set = plan(Stepper { step: Some(5.into()), big_step: Some(25.into()), small_step: Some(2.into()), ..Stepper::default() });
    assert_eq!((set.next(0.0, true, Pace::Big, None).0, set.next(0.0, false, Pace::Small, None).0), (25.0, -2.0));
    let whole = Stepper::<()>::default().plan((true, 127.0), "", "");
    assert_eq!(whole.next(1.0, true, Pace::Small, None).0, 2.0);
}

#[test]
fn snap_wrap_and_lists_choose_the_next_value() {
    let snap = with(&["snap"], Stepper { step: Some(5.into()), ..span(0, 23) });
    assert_eq!((snap.next(7.0, true, Pace::One, None).0, snap.next(7.0, false, Pace::One, None).0), (10.0, 5.0));
    assert_eq!((typed(&snap, 0.0, "12"), typed(&snap, 0.0, "23")), (10.0, 20.0));
    let wrap = with(&["wrap"], span(0, 5));
    assert_eq!((wrap.next(5.0, true, Pace::One, None), wrap.next(0.0, false, Pace::One, None)), ((0.0, false), (5.0, false)));
    let list = plan(Stepper { only: Some([1, 2, 5, 10].into()), ..Stepper::default() });
    assert_eq!((list.next(5.0, true, Pace::One, None).0, list.next(5.0, false, Pace::One, None).0), (10.0, 2.0));
    assert!(list.next(10.0, true, Pace::One, None).1);
    assert_eq!(typed(&list, 1.0, "8"), 10.0);
}

#[test]
fn empty_and_unlimited_are_values_too() {
    let empty = with(&["nullable"], span(1, 9));
    assert!(empty.next(1.0, false, Pace::One, None).0.is_nan());
    assert_eq!(empty.next(f64::NAN, true, Pace::One, None).0, 1.0);
    assert!(typed(&empty, 4.0, "").is_nan());
    assert_eq!(typed(&plan(span(1, 9)), 4.0, ""), 4.0);
    let endless = with(&["unlimited"], span(0, 9));
    assert_eq!(endless.next(9.0, true, Pace::One, None).0, f64::INFINITY);
    assert_eq!(endless.next(f64::INFINITY, false, Pace::One, None).0, 9.0);
    assert_eq!((typed(&endless, 1.0, "unlimited"), endless.spell(f64::INFINITY), endless.plain(f64::INFINITY)), (f64::INFINITY, "∞".into(), "unlimited".into()));
}

#[test]
fn typing_understands_sums_shares_and_short_forms() {
    let plan = plan(Stepper::default());
    for (text, wanted) in [("12*3", 36.0), ("(2+3)*4", 20.0), ("+10%", 220.0), ("-25%", 150.0), ("100+10%", 110.0), ("*2", 400.0), ("/4", 50.0), ("+5", 205.0), ("-5", -5.0), ("1.5k", 1500.0), ("2m", 2e6), ("1,234.5", 1234.5), ("2,5", 2.5), ("abc", 200.0), ("12abc3", 200.0), ("1/0", 200.0)] {
        assert_eq!(typed(&plan, 200.0, text), wanted, "{text}");
    }
    assert_eq!(plan.answer("12*3", 0.0).as_deref(), Some("= 36"));
    assert_eq!(plan.answer("123", 0.0), None);
    let share = with(&["percent"], span(0, 100));
    assert_eq!((typed(&share, 0.0, "50%"), typed(&share, 50.0, "+10%")), (50.0, 55.0));
}

#[test]
fn a_number_outside_the_limits_is_corrected_with_a_message() {
    let told = |plan: &Plan, text: &str| {
        let mut memo = Memo::default();
        plan.act(&mut memo, 1.0, Act::Type(text.into()));
        plan.act(&mut memo, 1.0, Act::Keep);
        memo.note.unwrap_or_default()
    };
    let limits = plan(span(1, 10));
    assert_eq!((told(&limits, "50"), told(&limits, "0"), told(&limits, "7")), ("10 is the most".into(), "1 is the least".into(), String::new()));
    assert_eq!(told(&plan(Stepper { stock: Some(4.into()), ..span(0, 10) }), "9"), "Only 4 left");
    assert_eq!(told(&plan(Stepper { only: Some([1, 5].into()), ..Stepper::default() }), "4"), "Changed to 5, the closest choice");
}

#[test]
fn numbers_are_written_the_way_people_write_them() {
    let price = |code: &str| plan(Stepper { currency: Some(code.into()), ..Stepper::default() });
    assert_eq!((price("USD").words(1234.5), price("JPY").words(1234.0), price("INR").words(1234567.0)), ("$1,234.50".into(), "¥1,234".into(), "₹12,34,567.00".into()));
    assert_eq!(with(&["comma"], Stepper { decimals: Some(2.into()), ..Stepper::default() }).spell(1234.5), "1.234,50");
    assert_eq!(typed(&with(&["comma"], Stepper::default()), 0.0, "1.234,5"), 1234.5);
    assert_eq!(with(&["signed"], Stepper::default()).spell(3.0), "+3");
    let short = with(&["compact"], Stepper::default());
    assert_eq!(["1.2K", "1.2M", "999", "-1.5K"].map(String::from), [1200.0, 1_234_567.0, 999.0, -1500.0].map(|one| short.short(one)));
    assert_eq!(with(&["compact", "indian"], Stepper::default()).short(250_000.0), "2.5L");
    assert_eq!(plan(Stepper { step: Some(0.001.into()), ..Stepper::default() }).spell(0.125), "0.125");
}

#[test]
fn units_convert_the_shown_number_and_keep_the_bound_one() {
    let unit = |name| measure(name).unwrap();
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} is not {b}");
    near(convert(1.0, unit("mi"), unit("km")), 1.609344);
    near(convert(100.0, unit("°C"), unit("°F")), 212.0);
    near(convert(1.0, unit("GB"), unit("MB")), 1000.0);
    near(convert(90.0, unit("min"), unit("h")), 1.5);
    let props = Stepper::<()> { units: Some(["kg", "lb"].into()), max: Some(100.into()), ..Stepper::default() };
    let pounds = props.plan((false, f64::INFINITY), "kg", "lb");
    assert_eq!((pounds.spell(70.0), pounds.words(70.0)), ("154.32".into(), "154.32 lb".into()));
    near(typed(&pounds, 70.0, "200"), 90.718474);
    near(typed(&pounds, 70.0, "80 kg"), 80.0);
    assert_eq!(typed(&pounds, 70.0, "500"), 100.0);
    let mut all = Stepper::<()> { measure: Some("temperature".into()), ..Stepper::default() };
    all.list_units();
    assert_eq!(all.units.map(|units| units.0.len()), Some(3));
}

#[test]
fn zones_and_stock_warn_before_the_limit() {
    let high = plan(Stepper { warn_at: Some(70.into()), danger_at: Some(90.into()), ..span(0, 100) });
    assert_eq!([50.0, 70.0, 95.0].map(|one| high.zone(one)), [None, Some("warn"), Some("bad")]);
    let low = plan(Stepper { warn_at: Some(30.into()), danger_at: Some(10.into()), ..span(0, 100) });
    assert_eq!([50.0, 30.0, 5.0].map(|one| low.zone(one)), [None, Some("warn"), Some("bad")]);
    let stock = plan(Stepper { stock: Some(8.into()), ..Stepper::default() });
    assert_eq!([1.0, 5.0, 8.0].map(|one| stock.left(one).map(|(_, says)| says).unwrap_or_default()), ["8 in stock", "Only 3 left", "That is all we have"]);
}

#[test]
fn holding_starts_slow_speeds_up_and_stops_at_the_limit() {
    let plan = plan(span(0, 1000));
    let mut memo = Memo::default();
    plan.act(&mut memo, 0.0, Act::Hold(true));
    let mut now = 0.0;
    let mut marks = Vec::new();
    for beat in 1..=160 {
        now = run(&plan, &mut memo, now, Act::Tick);
        if [9, 33, 60, 110].contains(&beat) {
            marks.push(now);
        }
    }
    assert!(marks[0] == 0.0 && marks[1] > 5.0 && marks[2] - marks[1] > 10.0 && marks[3] > 60.0 && now > 500.0, "{marks:?} {now}");
    assert_eq!(memo.past, [0.0]);
    plan.act(&mut memo, now, Act::Free(true));
    assert_eq!(run(&plan, &mut memo, now, Act::Click(true, Pace::One)), now);
    assert_eq!(run(&plan, &mut memo, now, Act::Click(true, Pace::One)), now + 1.0);
    let near = |memo: &mut Memo| (0..20).filter(|_| plan.act(memo, 1000.0, Act::Tick).hit.is_some()).count();
    plan.act(&mut memo, 1000.0, Act::Hold(true));
    assert_eq!((near(&mut memo), memo.run), (1, Run::Still));
}

#[test]
fn undo_and_reset_go_back() {
    let plan = plan(Stepper { default: Some(3.into()), ..span(0, 10) });
    let mut memo = Memo::default();
    let one = run(&plan, &mut memo, 3.0, Act::Step(true, Pace::One));
    let two = run(&plan, &mut memo, one, Act::Set(9.0));
    assert_eq!((one, two), (4.0, 9.0));
    assert_eq!(run(&plan, &mut memo, two, Act::Undo), 4.0);
    assert_eq!(run(&plan, &mut memo, 4.0, Act::Undo), 3.0);
    assert!(memo.past.is_empty());
    assert_eq!(run(&plan, &mut memo, 8.0, Act::Reset), 3.0);
}

#[test]
fn dragging_scrubs_turns_and_spins() {
    let at = |x: f64, y: f64, time: f64| Point { x, y, time };
    let plan = plan(span(0, 100));
    let mut memo = Memo::default();
    plan.act(&mut memo, 50.0, Act::Down(Grip::Scrub, at(0.0, 0.0, 0.0), 0.0, 0.0));
    assert_eq!(run(&plan, &mut memo, 50.0, Act::Move(at(60.0, 0.0, 16.0), Pace::One)), 60.0);
    assert_eq!(run(&plan, &mut memo, 60.0, Act::Move(at(0.0, -30.0, 32.0), Pace::One)), 55.0);
    assert!(!plan.act(&mut memo, 55.0, Act::Up(at(0.0, -30.0, 40.0))).focus);
    plan.act(&mut memo, 55.0, Act::Down(Grip::Scrub, at(0.0, 0.0, 0.0), 0.0, 0.0));
    assert!(plan.act(&mut memo, 55.0, Act::Up(at(0.0, 0.0, 90.0))).focus);
    let dial = |x: f64, y: f64| run(&plan, &mut Memo::default(), 50.0, Act::Down(Grip::Dial, at(x, y, 0.0), x, y));
    assert_eq!((dial(88.0, 2.0), dial(10.0, 174.0), dial(166.0, 174.0)), (50.0, 0.0, 100.0));
    plan.act(&mut memo, 50.0, Act::Down(Grip::Drum, at(0.0, 95.0, 0.0), 0.0, 95.0));
    assert_eq!(run(&plan, &mut memo, 50.0, Act::Move(at(0.0, 19.0, 16.0), Pace::One)), 52.0);
    plan.act(&mut memo, 52.0, Act::Up(at(0.0, 19.0, 20.0)));
    assert!(matches!(memo.run, Run::Coast(true, _)));
}

#[test]
fn rolling_digits_turn_the_short_way_in_the_right_direction() {
    let mut rolls = Rolls::default();
    let texts = |cells: &[Cell]| cells.iter().map(|cell| cell.text.clone()).collect::<String>();
    let first = rolls.turn(9.0, "9", '.');
    assert!(!first[0].fresh);
    let next = rolls.turn(10.0, "10", '.');
    assert_eq!((texts(&next), next[0].fresh, next[1].fresh), ("10".into(), true, false));
    assert!(rolls.rules("x").contains("x [data-p=\"0\"]{--ot-nv:10}"));
    rolls.turn(9.0, "9", '.');
    assert_eq!(rolls.rules("x"), "x [data-p=\"0\"]{--ot-nv:9}");
    let parts = rolls.turn(1234.5, "1,234.5", '.');
    assert_eq!(parts.iter().filter_map(|cell| cell.place).collect::<Vec<_>>(), [3, 2, 1, 0, -1]);
}

struct Live<F: Fn() -> Node> {
    scope: otttter_reactivity::Scope,
    view: F,
}

impl<F: Fn() -> Node> Live<F> {
    fn new(view: F) -> Self {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn draw(&self) -> String {
        for _ in 0..3 {
            self.scope.render(&self.view);
            self.scope.run_effects();
        }
        self.scope.render(&self.view).to_string()
    }

    fn fire(&self, name: &str, wanted: &str, event: Event) -> String {
        let node = self.scope.render(&self.view);
        handler(&node, name, wanted).expect("a handler").call(event);
        self.draw()
    }

    fn click(&self, wanted: &str) -> String {
        self.fire("click", wanted, Event::default())
    }

    fn key(&self, key: &str, shift: bool) -> String {
        self.fire("keydown", "<input", Event { key: key.into(), shift, ..Event::default() })
    }
}

fn handler(node: &Node, name: &str, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, name, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == name && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, name, wanted)),
        _ => None,
    }
}

#[test]
fn the_box_is_a_named_spin_button_that_buttons_and_keys_change() {
    let page = Live::new(|| {
        let guests = state(2i32);
        div![stepper!("Guests", bind: guests, min: 0, max: 20, name: "guests"), b![guests]]
    });
    let first = page.draw();
    for wanted in ["role=\"spinbutton\"", "aria-valuenow=\"2\"", "aria-valuemin=\"0\"", "aria-valuemax=\"20\"", "type=\"hidden\" name=\"guests\" value=\"2\"", "Guests", "<b>2</b>"] {
        assert!(first.contains(wanted), "{wanted} in {first}");
    }
    assert!(page.click("aria-label=\"Increase\"").contains("<b>3</b>"));
    assert!(page.key("ArrowUp", true).contains("<b>13</b>"));
    assert!(page.key("Home", false).contains("<b>0</b>"));
    page.fire("input", "<input", Event { value: "4*3".into(), ..Event::default() });
    let done = page.fire("change", "<input", Event::default());
    assert!(done.contains("<b>12</b>") && done.contains("name=\"guests\" value=\"12\""));
}

#[test]
fn callbacks_hear_the_limit() {
    let page = Live::new(|| {
        let side = state(String::new());
        div![stepper!("Guests", value: 1, min: 0, max: 1, limit: move |edge| side.set(edge)), b![side]]
    });
    assert!(page.click("aria-label=\"Increase\"").contains("<b>max</b>"));
}

#[test]
fn a_disabled_busy_or_read_only_box_does_not_change() {
    let locked: [fn() -> Node; 3] = [|| stepper!("A", value: 5, disabled), || stepper!("A", value: 5, loading: true), || stepper!("A", value: 5, readonly)];
    for view in locked {
        assert!(Live::new(view).click("aria-label=\"Increase\"").contains("aria-valuenow=\"5\""));
    }
}

#[test]
fn a_pair_stays_in_order() {
    let blocked = Live::new(|| {
        let (low, high) = (state(4), state(5));
        div![steppair!("Range", bind: (low, high), min: 0, max: 10), b![low, "-", high]]
    });
    blocked.key("ArrowUp", false);
    assert!(blocked.key("ArrowUp", false).contains("<b>5-5</b>"));
    let pushed = Live::new(|| {
        let (low, high) = (state(4), state(5));
        div![steppair!("Range", bind: (low, high), min: 0, max: 10, push, gap: 1), b![low, "-", high]]
    });
    assert!(pushed.key("ArrowUp", false).contains("<b>5-6</b>"));
}

#[test]
fn a_group_shares_one_total() {
    let page = Live::new(|| {
        let party = state(vec![1, 1]);
        div![stepgroup!("Party", bind: party, total: 3, rows: [("Adults", "13 or above"), ("Children", "2 to 12")]), b![party.with(|all| format!("{all:?}"))]]
    });
    assert!(page.draw().contains("2 of 3"));
    page.key("ArrowUp", false);
    let full = page.key("ArrowUp", false);
    assert!(full.contains("<b>[2, 1]</b>") && full.contains("3 of 3") && full.contains("That is the limit"));
    let table = Live::new(|| stepgroup!("Shirts", columns: ["S", "M"], rows: ["Black", "White"])).draw();
    assert_eq!(table.matches("role=\"spinbutton\"").count(), 4);
    assert!(table.contains("White, M"));
}

fn classes(html: &str) -> std::collections::BTreeSet<String> {
    html.split("class=\"").skip(1).filter_map(|rest| rest.split('"').next()).flat_map(|all| all.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|one| !one.starts_with("ot-")).collect()
}

#[test]
fn classes_that_show_up_later_are_already_in_the_first_render() {
    let page = Live::new(|| {
        let (busy, bad, good) = (state(false), state(false), state(false));
        div![
            stepper!("Speed", value: 8, min: 0, max: 10, warn_at: 9, danger_at: 10, warn: "Fast", undo, reset, unlimited, before: 8, presets: [1, 5], tick, loading: busy.get(), error: if bad.get() { "No" } else { "" }, good: if good.get() { "Yes" } else { "" }),
            stepper!("Weight", value: 70, unit: "kg", units: ["kg", "lb"]),
            stepgroup!("Party", total: 2, rows: ["Adults"]),
            button!["Busy", onclick: move || busy.set(true)], button!["Bad", onclick: move || bad.set(true)], button!["Good", onclick: move || good.set(true)],
        ]
    });
    let first = classes(&page.scope.render(page.view).to_string());
    let check = |html: &str, what: &str| {
        let extra: Vec<_> = classes(html).difference(&first).cloned().collect();
        assert!(extra.is_empty(), "{what}: {extra:?}");
    };
    for (wanted, sign) in [("aria-label=\"Increase\"", "Fast"), (">Good<", "ot-tick"), ("aria-label=\"Increase\"", "Undo"), ("aria-label=\"Increase\"", "∞"), (">5<", "aria-pressed=\"true\""), (">Bad<", "No"), (">Busy<", "animate-spin")] {
        let html = page.click(wanted);
        assert!(html.contains(sign), "{sign} after {wanted}");
        check(&html, wanted);
    }
}

#[test]
fn numbers_reserve_room_for_every_character() {
    let digits = |many: usize| wide(&"8".repeat(many));
    assert!((1..=15).all(|many| digits(many) >= many as f64 * 0.65 && digits(many) < digits(many + 1)));
    assert!(wide("∞") > wide("8") && wide("1,234.50") > digits(6) && wide("") == 0.0);
    let page = Live::new(|| stepper!("Total", value: 1250000, hero, currency: "USD")).draw();
    assert!(page.contains(&format!("--ot-nw:{:.2}", wide("1,250,000.00"))));
}

#[test]
fn very_long_numbers_keep_their_last_digits_clean() {
    let free = plan(Stepper::default());
    assert_eq!(free.next(888_888_888_888.0, true, Pace::One, None).0, 888_888_888_889.0);
    assert_eq!(free.spell(888_888_888_889.0), "888888888889");
    assert_eq!(free.next(0.1, true, Pace::Small, None).0, 0.2);
}

macro_rules! ten {
    () => {
        div![
            stepper!("A", value: 1), stepper!("B", dial, percent), stepper!("C", drum, min: 0, max: 9), stepper!("D", cart), stepper!("E", hero, grouped, presets: [1, 2], adds: [5]),
            stepper!("F", measure: "weight"), stepper!("G", unlimited, undo, reset), stepper!("H", neon, float, slider), stepper!("I", row, note: "x", stock: 4), stepper!("J", price: 2, before: 1, value: 3),
        ]
    };
}

#[test]
fn sixty_number_inputs_fit_on_one_page() {
    let crowd = || div![ten!(), ten!(), ten!(), ten!(), ten!(), ten!()];
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(move || otttter_reactivity::Scope::new().render(|| crowd().to_string())).unwrap().join().unwrap();
    assert_eq!(page.matches("role=\"spinbutton\"").count(), 60);
}
