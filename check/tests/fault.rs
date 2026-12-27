#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::fault::item::{alike, csv_of, keyed, text_of, ToFixes, Weight};
use otttter_components::kit::fault::{spot, tofix, Deed, FormRead, Kit, Past, ToFix};
use otttter_components::kit::tick::{fault_css as css, Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Errors;
use otttter_components::{btn, errors, field, icons, Color};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn sound(html: &str) {
    let problems = rules::problems(&Page::parse(html));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(!html.contains(" style=\""));
    for css in html.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        for token in ["SPRING", " OUT", "MOVES", "FILL"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
}

fn page(view: fn() -> Node) -> String {
    let html = otttter_reactivity::Scope::new().render(view).to_string();
    sound(&html);
    html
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

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn draw(&self) -> String {
        self.scope.render(self.view);
        self.scope.run_effects();
        let html = self.scope.render(self.view).to_string();
        sound(&html);
        bare(&html)
    }

    fn press(&self, wanted: &str) -> String {
        handler(&self.scope.render(self.view), "click", wanted).expect("something to press").call(Event::default());
        self.draw()
    }
}

fn handler(node: &Node, event: &str, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, event, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == event && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, event, wanted)),
        _ => None,
    }
}

fn answer(json: &str, names: &[[&str; 3]]) -> Errors<()> {
    let mut p = Errors::<()> { json: Some(json.into()), names: Some(names.iter().map(|row| row.to_vec()).collect::<Vec<_>>().into()), ..Errors::default() };
    p.waits();
    p
}

fn rows(json: &str) -> Vec<String> {
    let mut p = answer(json, &[]);
    p.trace(&Past::default(), 0, &[]).rows.into_iter().map(|seen| format!("{}|{}|{}", seen.one.name, seen.one.text, seen.one.field.unwrap_or_default())).collect()
}

struct Hand {
    items: Vec<ToFix>,
    set: fn(&mut Errors<()>),
    past: Past,
    mind: Mind,
    kept: Vec<String>,
    gone: u32,
}

impl Hand {
    fn new(items: Vec<ToFix>, set: fn(&mut Errors<()>)) -> Hand {
        Hand { items, set, past: Past::default(), mind: Mind::default(), kept: Vec::new(), gone: 0 }
    }

    fn props(&self) -> Errors<()> {
        let mut p = Errors::<()> { items: Some(ToFixes(self.items.clone())), ..Errors::default() };
        p.look.id = Some("box".into());
        (self.set)(&mut p);
        p
    }

    fn see(&mut self, items: Vec<ToFix>) -> &Past {
        self.items = items;
        self.past = self.props().trace(&self.past, self.gone, &self.kept);
        &self.past
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Vec<String>> {
        if self.past.came == 0 {
            self.see(self.items.clone());
        }
        let mut p = self.props();
        p.past = Some(self.past.clone());
        let kit = Kit::new(p, "").0;
        let mut deeds = kit.act(&mut self.mind, &self.kept, &Act::Fault(deed), &press);
        if let Some(kept) = deeds.value.clone() {
            self.kept = kept;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Vec<String>> {
        self.with(deed, Press::default())
    }
}

fn three() -> Vec<ToFix> {
    vec![
        tofix("Name", "Type your name").field("name"),
        tofix("Email", "The @ is missing").field("email").value("maya").fix("Use maya@example.com", || hear("cure")),
        tofix("Price", "It is low").field("price").warn().skippable(),
    ]
}

#[test]
fn the_old_ways_still_work() {
    let html = page(|| errors!("There is a problem", items: [["Type your email", "email"], ["Choose a date", ""]], title_class: "text-xl", item_class: "font-bold", class: "mt-9", id: "mine", "data-test": "yes"));
    for text in ["role=\"alert\"", "<h2 ", ">There is a problem</h2>", "href=\"#email\"", "text-xl", "font-bold", "mt-9", "id=\"mine\"", "data-test=\"yes\"", "Choose a date"] {
        assert!(html.contains(text), "{text}");
    }
    assert!(!bare(&html).contains(" hidden=") && !html.contains("ot-er-host"));
    let none = page(|| errors!(items: Vec::<Vec<String>>::new()));
    assert!(bare(&none).contains(" hidden"));
    let texts = page(|| errors!("Sorry", items: ["One", "Two"]));
    assert!(texts.contains(">One<") && !bare(&texts).contains("<a "));
    assert!(page(|| errors!(items: [["One", "a"]], level: 4)).contains("<h4 "));
}

#[test]
fn a_plain_summary_stays_light() {
    let html = page(|| errors!("There is a problem", items: [["Type your email", "email"]]));
    let plain = bare(&html);
    assert!(plain.len() < 3600, "{} bytes", plain.len());
    assert!(html.len() < 13_000, "{} bytes", html.len());
    assert!(!plain.contains("ot-er-bar") && !plain.contains("role=\"status\""));
}

#[test]
fn every_kind_of_item_is_taken() {
    let html = page(|| {
        let mut given: Vec<ToFix> = vec!["Bare".into(), String::from("Owned").into(), ["Array", "a"].into(), ("Pair", "b").into(), ("Triple", "c", "Label").into()];
        given.push(vec!["Vec", "d", "Name", "Do this"].into());
        let maybe: Option<ToFix> = None;
        div![errors!(items: given), errors!(items: maybe), errors!(items: [tofix("Mixed", "One").field("#e")])]
    });
    for text in ["Bare", "Owned", "Array", "Pair", "Triple", ">Label<", ">Name<", "Do this", "href=\"#e\""] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn every_layout_and_look_is_valid() {
    let html = page(|| {
        let all = || vec![tofix("Name", "Type it").field("a").how("As in your passport").step(2).section("You"), tofix("Price", "Too low").row(4).column("B").value("1<2").code("E1").warn(), tofix("Alt", "Say it").hint().times(3).more("Read", "/help")];
        div![
            errors!(line, items: all()), errors!(inline, items: all()), errors!(rail, items: all()), errors!(float, items: all()), errors!(sheet, items: all()), errors!(banner, items: all()), errors!(card, items: all()),
            errors!(table, items: all()), errors!(terminal, items: all()), errors!(layout: "card", items: all()), errors!(layout: "nothing", items: all()),
            errors!(neon, items: all()), errors!(aurora, items: all()), errors!(clay, items: all()), errors!(crystal, items: all()), errors!(holo, items: all()), errors!(paper, items: all()), errors!(metal, items: all()),
            errors!(solid, items: all()), errors!(outline, items: all()), errors!(dashed, items: all()), errors!(ghost, items: all()), errors!(link, items: all()), errors!(glass, items: all()), errors!(gradient, items: all()),
            errors!(glow, items: all()), errors!(raised, items: all()), errors!(shadow, items: all()), errors!(xs, items: all()), errors!(xl, items: all()), errors!(pill, items: all()), errors!(center, items: all()),
        ]
    });
    assert_eq!(bare(&html).matches("role=\"alert\"").count(), 32);
    let live = page(|| {
        let all = || vec![tofix("Name", "Type it").field("a").how("As in your passport").step(2).section("You"), tofix("Price", "Too low").field("b").row(4).column("B").value("12").code("E1").warn().skippable()];
        div![
            errors!(line, live, walk, items: all()), errors!(inline, live, items: all()), errors!(rail, live, items: all()), errors!(float, live, folded, items: all()), errors!(sheet, live, inside, items: all()),
            errors!(banner, live, close, items: all()), errors!(card, live, items: all(), art: span!["Art"]), errors!(table, live, search, items: all()), errors!(terminal, live, items: all()), errors!(group, live, copy, items: all()),
            errors!(live, items: all(), actions: btn!("Go"), footer: span!["Foot"], icon: icons::star(), span!["Own"]), errors!(live, items: all(), loading: true, request: "r1", save: "a.csv", onretry: || (), wait: 9),
        ]
    });
    for text in ["Art", "Foot", "Own", ">Go<", "aria-busy=\"true\"", "Try again in", "Save as a file", "type=\"search\"", ">r1<", "Copy all"] {
        assert!(live.contains(text), "{text}");
    }
}

#[test]
fn text_from_people_cannot_break_out() {
    let html = page(|| errors!("<b>x</b>", items: [tofix("<img src=x onerror=y>", "\"><script>z()</script>").field("a\"b c}#d{*").value("<i>").how("</style><script>w()</script>").code("<u>").row("<s>")]));
    for text in ["<b>x", "<img", "<script", "<i>&", "<u>&", "<s>"] {
        assert!(!html.contains(text), "{text}");
    }
    assert_eq!(html.matches("</style>").count(), html.matches("<style>").count());
    assert_eq!(css::escaped("a.b"), "a\\.b");
    assert_eq!(css::escaped("1a"), "\\31 a");
    assert_eq!(css::escaped("-"), "\\-");
    assert_eq!(css::escaped("a\nb"), "a\\a b");
    assert!(!css::escaped("</style>").contains("</style"));
}

#[test]
fn a_loop_of_two_hundred_is_fine() {
    let html = page(|| div![(0..200).map(|at| errors!(line, id: format!("box-{at}"), items: [["One", "a"]])).collect::<Vec<Node>>()]);
    assert_eq!(bare(&html).matches("role=\"alert\"").count(), 200);
    let html = page(|| errors!(items: (0..200).map(|at| tofix(format!("Field {at}"), "Empty").field(format!("f{at}"))).collect::<Vec<_>>(), max: 40));
    assert!(html.contains("Show 160 more") && html.contains(">200<"));
}

#[test]
fn problems_tick_themselves_off() {
    let mut hand = Hand::new(three(), |_| {});
    let past = hand.see(three());
    assert_eq!((past.rows.len(), past.open, past.mended, past.cleared), (3, true, 0, 0));
    let past = hand.see(three().into_iter().skip(1).collect());
    assert_eq!((past.rows[0].fixed, past.last.as_str(), past.mended), (true, "Name", 1));
    let past = hand.see(three());
    assert!(!past.rows[0].fixed && past.rows.len() == 3);
    let past = hand.see(vec![three().remove(0), tofix("New", "Came later").field("new")]);
    assert_eq!(past.rows.iter().map(|seen| seen.one.name.as_str()).collect::<Vec<_>>(), ["Name", "New", "Email", "Price"]);
    let past = hand.see(Vec::new());
    assert_eq!((past.open, past.cleared, past.gone), (false, 1, false));
    hand.gone = 1;
    assert!(hand.see(Vec::new()).gone);
    let past = hand.see(three());
    assert_eq!((past.round, past.rows.len(), past.open, past.gone), (2, 3, true, false));
}

#[test]
fn sending_again_nudges_or_leaves() {
    let mut hand = Hand::new(three(), |p| p.tries = Some(HEARD.with(|all| all.borrow().len()).into()));
    heard();
    hear("send");
    hand.see(three());
    assert_eq!((hand.past.nudge, hand.past.came), (0, 1));
    hear("send");
    hand.see(three());
    assert_eq!((hand.past.nudge, hand.past.came, hand.past.late), (1, 2, true));
    hand.see(Vec::new());
    assert!(!hand.past.gone);
    hear("send");
    assert!(hand.see(Vec::new()).gone);
    heard();
}

#[test]
fn a_kept_warning_no_longer_counts() {
    let warn = || vec![tofix("Price", "It is low").warn().skippable(), tofix("Alt", "Describe it").hint()];
    let mut hand = Hand::new(warn(), |p| p.onskip = Some(Rc::new(|key, on| hear(format!("{key} {on}")))));
    heard();
    hand.act(Deed::Keep("Price: It is low".into()));
    assert_eq!((hand.kept.clone(), heard()), (vec!["Price: It is low".to_string()], vec!["Price: It is low true".to_string()]));
    let past = hand.see(warn());
    assert!(!past.open && past.cleared == 1);
    hand.act(Deed::Keep("Price: It is low".into()));
    assert!(hand.kept.is_empty() && hand.see(warn()).open);
}

#[test]
fn what_was_kept_before_stays_quiet() {
    let known = Live::new(|| {
        let kept = state(vec!["Price: It is low".to_string()]);
        errors!("Before you publish", bind: kept, items: [tofix("Price", "It is low").warn().skippable()])
    });
    let html = known.draw();
    assert!(html.contains(" hidden") && !html.contains("data-er-good") && !html.contains("All good."));
    let fresh = Live::new(|| errors!("Before you publish", live, items: [tofix("Price", "It is low").warn().skippable()]));
    fresh.draw();
    let html = fresh.press("Keep it");
    assert!(html.contains("data-er-good") && !html.contains("data-er-shut") && html.contains("aria-pressed=\"true\""));
    let html = fresh.press("Kept");
    assert!(!html.contains("data-er-good") && html.contains("Before you publish"));
}

#[test]
fn a_jump_reaches_the_field() {
    let mut hand = Hand::new(three(), |p| {
        p.onjump = Some(Rc::new(|field| hear(format!("to {field}"))));
        p.opener = Some(Rc::new(|field| hear(format!("open {field}"))));
    });
    heard();
    let deeds = hand.act(Deed::Jump("name".into()));
    assert_eq!((deeds.hold.as_deref(), deeds.later.len(), heard()), (Some("name"), 2, vec!["to name".to_string()]));
    let beat = hand.mind.fault.beat;
    let deeds = hand.act(Deed::Seek(beat, false));
    assert_eq!((deeds.focus.as_deref(), deeds.hold), (Some("name-0"), None));
    hand.act(Deed::Open(beat));
    assert_eq!(heard(), ["open name"]);
    hand.act(Deed::Jump("name".into()));
    hand.act(Deed::Here("name".into()));
    let beat = hand.mind.fault.beat;
    assert!(hand.act(Deed::Seek(beat, false)).focus.is_none());
    hand.act(Deed::Open(beat));
    assert!(hand.act(Deed::Open(beat.wrapping_sub(1))).focus.is_none());
    assert_eq!(heard(), ["to name"]);
    assert!(hand.act(Deed::Jump("nobody".into())).hold.is_none());
}

#[test]
fn a_jump_opens_the_right_step() {
    let mut hand = Hand::new(vec![tofix("Card", "Too short").field("card").step(2)], |p| p.at = Some(spot(1usize, |step| hear(format!("step {step}")))));
    heard();
    let deeds = hand.act(Deed::Jump("card".into()));
    assert_eq!((heard(), deeds.later.first().map(|(wait, _)| *wait)), (vec!["step 2".to_string()], Some(60)));
    let deeds = hand.act(Deed::Seek(hand.mind.fault.beat, true));
    assert_eq!(deeds.hold.as_deref(), Some("card"));
}

#[test]
fn walking_skips_what_is_done() {
    let mut hand = Hand::new(three(), |_| {});
    let mut go = |onward: bool| hand.act(Deed::Walk(onward)).hold.unwrap_or_default();
    assert_eq!([go(true), go(true), go(true), go(true)], ["name", "email", "price", "name"]);
    assert_eq!([go(false), go(false)], ["price", "email"]);
    hand.see(vec![three().remove(0)]);
    assert_eq!(hand.act(Deed::Walk(true)).hold.as_deref(), Some("name"));
    hand.see(Vec::new());
    assert!(hand.act(Deed::Walk(true)).hold.is_none());
    let mut none = Hand::new(vec!["No field".into()], |_| {});
    assert!(none.act(Deed::Walk(true)).hold.is_none() && none.act(Deed::Walk(false)).hold.is_none());
}

#[test]
fn cures_run_once_and_only_while_needed() {
    let mut hand = Hand::new(three(), |p| p.onfix = Some(Rc::new(hear)));
    heard();
    let next = hand.act(Deed::Cure("email".into(), 0)).focus;
    assert!(next.is_some_and(|id| id.ends_with("-line-2")));
    assert!(hand.act(Deed::Cure("email".into(), 7)).focus.is_none());
    let next = hand.act(Deed::CureAll).focus;
    assert!(next.is_some_and(|id| id.ends_with("-line-0")));
    assert_eq!(heard(), ["cure", "Use maya@example.com", "cure"]);
    hand.see(vec![three().remove(1)]);
    let next = hand.act(Deed::Cure("email".into(), 0)).focus;
    assert!(next.is_some_and(|id| !id.contains("-line-")));
    heard();
    hand.see(vec![three().remove(0)]);
    hand.act(Deed::Cure("email".into(), 0));
    hand.act(Deed::CureAll);
    assert!(heard().is_empty());
}

#[test]
fn waiting_keeps_the_button_but_not_its_work() {
    let mut hand = Hand::new(three(), |p| {
        p.left = Some(4);
        p.onretry = Some(Rc::new(|| hear("again")));
    });
    heard();
    assert!(hand.act(Deed::Retry).calls.is_empty());
    let html = page(|| errors!("Slow down", wait: 9, onretry: || (), items: ["Too many tries"]));
    assert!(html.contains("aria-disabled=\"true\"") && !html.contains(" disabled"));
}

#[test]
fn a_fold_waits_and_never_opens_again() {
    let html = page(|| errors!(live, items: [["Type it", "one"], ["Type it", "two"]]));
    let held = html.split("animation-play-state:paused").count();
    assert!(held > 3 && html.contains("@keyframes ot-er-fold") && html.matches("class=\"ot-er-fit\"").count() == 2);
    let light = page(|| errors!(items: [["Type it", "one"]]));
    assert!(!light.contains("ot-er-fit"));
}

#[test]
fn both_sides_of_a_conflict_are_told() {
    let mut hand = Hand::new(vec![tofix("Address", "Changed").field("addr").sides("Mine", "Theirs")], |p| p.onkeep = Some(Rc::new(|key, side| hear(format!("{key} {side}")))));
    heard();
    hand.act(Deed::Side("addr".into(), true));
    hand.act(Deed::Side("addr".into(), false));
    assert_eq!(heard(), ["addr mine", "addr theirs"]);
    let html = page(|| div![errors!(items: [tofix("Address", "Changed").sides("12 Rose Lane", "4 Mill Road")], onkeep: |_, _| ()), errors!(items: [tofix("Address", "Changed").sides("12 Rose Lane", "4 Mill Road")])]);
    assert!(html.contains("Keep mine") && html.contains("Take theirs") && html.contains("4 Mill Road"));
}

#[test]
fn a_list_can_be_copied_and_saved() {
    let mut hand = Hand::new(three(), |p| {
        p.save = Some("a.csv".into());
        p.request = Some("req-9".into());
        p.saver = Some(Rc::new(|file, text| hear(format!("{file}\n{text}"))));
    });
    heard();
    let copied = |deeds: Deeds<Vec<String>>| match deeds.ask {
        Some(Ask::Copy(text)) => text,
        _ => String::new(),
    };
    assert_eq!(copied(hand.act(Deed::Copy)), "1. Name: Type your name\n2. Email: The @ is missing (maya)\n3. Price: It is low");
    assert_eq!(hand.mind.fault.copied, Some("all"));
    assert_eq!(copied(hand.act(Deed::Request)), "req-9");
    let turn = hand.mind.fault.copies;
    hand.act(Deed::Quiet(turn - 1));
    assert_eq!(hand.mind.fault.copied, Some("request"));
    hand.act(Deed::Quiet(turn));
    assert_eq!(hand.mind.fault.copied, None);
    hand.act(Deed::Save);
    assert_eq!(heard(), ["a.csv\nField,Value,Problem\nName,,Type your name\nEmail,maya,The @ is missing\nPrice,,It is low"]);
    let risky = [tofix("A, \"b\"", "=1+1").row(3), tofix("-x", "@cmd\nnext")];
    assert_eq!(csv_of(&risky), "Row,Field,Problem\n3,\"A, \"\"b\"\"\",'=1+1\n,'-x,\"'@cmd\nnext\"");
    assert_eq!(text_of(&[]), "");
}

#[test]
fn secrets_never_leave_the_field() {
    for one in [
        tofix("Password", "Too short").value("hunter2"),
        tofix("Kennwort", "Zu kurz").value("hunter2"),
        tofix("Code", "Wrong").field("user_password").value("hunter2"),
        tofix("Security code", "Wrong").column("cvc").value("hunter2"),
        tofix("Key", "Wrong").value("hunter2").secret(),
        tofix("API token", "Wrong").value("hunter2"),
    ] {
        assert!(!one.told().contains("hunter2") && !csv_of(std::slice::from_ref(&one)).contains("hunter2") && !one.hits("hunter2"), "{}", one.name);
    }
    let open = tofix("Shipping", "Wrong").value("hunter2");
    assert!(open.told().contains("hunter2"));
    let mut form = FormRead::default();
    form.add("Card number", "card", Some("Too short".into()), "4242 4242");
    form.add("Password", "pass", Some("Too short".into()), "hunter2");
    form.add("City", "city", None, "Oslo");
    form.add("Town", "town", Some("Unknown".into()), "Osslo");
    let told = text_of(&form.done().0);
    assert!(!told.contains("4242") && !told.contains("hunter2") && !told.contains("City") && told.contains("Osslo"));
    let html = page(|| div![errors!(json: r#"{"errors":[{"field":"user.password","message":"Too short","value":"hunter2"}]}"#), errors!(terminal, items: [tofix("Password", "Too short").value("hunter2")]), errors!(table, items: [tofix("Password", "Too short").value("hunter2")])]);
    assert!(!html.contains("hunter2"));
}

#[test]
fn keys_stay_apart_and_alike_rows_join() {
    let all = keyed(vec![tofix("A", "x").field("f"), tofix("A", "y").field("f"), tofix("B", "z").row(1), tofix("B", "w").row(2), "Same".into(), "Same".into()]);
    let keys: Vec<&str> = all.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["f", "f 2", "1/B", "2/B", "Same", "Same 2"]);
    let many = alike((1..=9).map(|row| tofix("Price", "Not a number").row(row)).chain([tofix("Price", "Not a number").field("price")]).collect());
    assert_eq!((many.len(), many[0].times, many[0].row.as_deref()), (2, 9, Some("1, 2, 3, 4, \u{2026}")));
}

#[test]
fn the_sign_fits_the_problem() {
    let sign = |name: &str, text: &str| tofix(name, text).sign();
    assert_eq!([sign("Email", "Type it"), sign("Password", "Type it"), sign("Phone", "Type it"), sign("Nothing", "Nothing"), sign("", "Something is odd")], ["at", "lock", "phone", "warn", "warn"]);
    assert_eq!([sign("Password", "Use at least 8 letters"), sign("Title", "Use at least 8 letters"), sign("", "Tick the box"), sign("House rules", "Please agree"), sign("Account", "Please sign in")], ["lock", "short", "tick", "tick", "key"]);
    assert_eq!([tofix("", "Tick the box").field("town").sign(), tofix("", "Type it").field("town").sign()], ["tick", "place"]);
    assert_eq!((tofix("Email", "x").kind("lock").sign(), tofix("Email", "x").warn().sign(), tofix("Email", "x").hint().sign(), tofix("Email", "x").kind("no such").sign()), ("lock", "warn", "bulb", "at"));
    assert_eq!((tofix("a", "b").weight, tofix("a", "b").warn().weight > Weight::Hint, tofix("a", "b").hint().counts()), (Weight::Error, true, false));
}

#[test]
fn answers_of_many_servers_are_read() {
    assert_eq!(rows(r#"{"errors":{"email":["is taken","is long"],"first_name":["is empty"]}}"#), ["Email|is taken|email", "Email|is long|email", "First name|is empty|first_name"]);
    assert_eq!(rows(r#"{"errors":[{"field":"email","message":"Taken","code":"unique"}]}"#), ["Email|Taken|email"]);
    assert_eq!(rows(r#"{"detail":[{"loc":["body","user","age"],"msg":"Not a number","type":"int"}]}"#), ["Age|Not a number|user-age"]);
    assert_eq!(rows(r#"{"errors":[{"source":{"pointer":"/data/attributes/title"},"detail":"Too long","title":"Invalid"}]}"#), ["Title|Too long|title"]);
    assert_eq!(rows(r#"{"title":"Not valid","invalid-params":[{"name":"age","reason":"Must be positive"}]}"#), ["Age|Must be positive|age"]);
    assert_eq!(rows(r##"{"error":"Not found"}"##), ["|Not found|"]);
    assert_eq!(rows(r#"{"message":"Wrong","errors":{"items.0.price":["Too low"]}}"#), ["Price|Too low|items-0-price"]);
    assert_eq!(rows(r#"[{"path":["a","b"],"message":"Bad"}]"#), ["B|Bad|a-b"]);
    assert_eq!(rows(r#"{"username":["Taken"],"non_field_errors":["Try later"]}"#), ["Username|Taken|username", "|Try later|"]);
    assert_eq!(rows("The server is busy"), ["|The server is busy|"]);
    assert!(rows("").is_empty() && rows("{}").is_empty() && rows("[]").is_empty() && rows(r#"{"errors":[]}"#).is_empty() && rows(r#"{"errors":null}"#).is_empty() && rows(r#"{"ok":true}"#).is_empty());
}

#[test]
fn the_names_and_the_rest_of_an_answer_are_used() {
    let mut p = answer(r#"{"title":"Two problems","errors":{"email":["Taken"]},"request_id":"r-1","retry_after":12.2}"#, &[["email", "Work email", "my-email"]]);
    let seen = p.trace(&Past::default(), 0, &[]).rows.remove(0).one;
    assert_eq!((seen.name.as_str(), seen.field.as_deref()), ("Work email", Some("my-email")));
    assert_eq!((p.waits(), p.text.as_deref(), p.request.as_deref()), (13, Some("Two problems"), Some("r-1")));
    let mut own = Errors::<()> { json: Some(r#"{"errors":{"a":["b"]},"request_id":"r-1","retry_after":12}"#.into()), prefix: Some("form-".into()), request: Some("mine".into()), wait: Some(3.into()), ..Errors::default() };
    assert_eq!((own.waits(), own.request.as_deref()), (3, Some("mine")));
    assert_eq!(own.trace(&Past::default(), 0, &[]).rows[0].one.field.as_deref(), Some("form-a"));
}

#[test]
fn broken_answers_never_break_the_page() {
    let page_of = |json: &str| {
        let mut p = answer(json, &[]);
        p.trace(&Past::default(), 0, &[]).rows.len()
    };
    let deep = format!("{}1{}", "[".repeat(40_000), "]".repeat(40_000));
    let nested = format!("{}\"x\"{}", "{\"a\":".repeat(3000), "}".repeat(3000));
    let wide = format!("{{\"errors\":[{}]}}", vec![r#"{"field":"a","message":"b"}"#; 5000].join(","));
    for json in ["<html><body>502 Bad Gateway</body></html>", "{\"errors\":", "{\"errors\":{\"a\":", "\u{0}\u{1}", "null", "true", "12", "\"text\"", "{\"errors\":{\"\":[\"\"]}}", "{\"a\":{\"b\":{\"c\":[]}}}", &deep, &nested] {
        assert!(page_of(json) <= 1, "{}", json.chars().take(40).collect::<String>());
    }
    assert_eq!(page_of(&wide), 2000);
    assert!(page(|| errors!(json: "<html>502</html>")).contains("The server did not answer as it should."));
    assert!(page(|| errors!(json: "<html>502</html>", lang: "de")).contains("Der Server hat nicht richtig geantwortet."));
}

#[test]
fn it_speaks_the_language_it_is_given() {
    let html = page(|| div![errors!(lang: "fr-CA", items: [tofix("Nom", "Vide").field("a")]), errors!(lang: "ar", items: [tofix("a", "b").field("a")]), errors!(lang: "xx", items: [tofix("a", "b").field("a")]), errors!(items: [tofix("a", "b").field("a")], say: [["count", "{n} left to do"], ["fix", "Go"]])]);
    for text in ["V\u{e9}rifiez ces r\u{e9}ponses", "1 \u{e0} corriger", "dir=\"rtl\"", "Please check these answers", "1 left to do", ">Go<"] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn only_the_number_and_the_first_are_read_out() {
    let live = Live::new(|| {
        let left = state(3usize);
        div![btn!("Mend", onclick: move || left.update(|left| *left -= 1)), errors!("There is a problem", live, items: (3 - left.get()..3).map(|at| tofix(["Name", "Email", "City"][at], "Empty").field(["n", "e", "c"][at])).collect::<Vec<_>>(), onclear: || hear("clear"))]
    });
    let said = |html: &str| html.split("ot-er-said").nth(1).and_then(|rest| rest.split_once('>')).and_then(|(_, rest)| rest.split("</p>").next()).unwrap_or_default().to_string();
    heard();
    let html = live.draw();
    assert!(html.contains("role=\"group\"") && !html.contains("role=\"alert\"") && said(&html).is_empty());
    let html = live.press("Mend");
    assert_eq!(said(&html), "Fixed: Name. 2 of 3 left");
    assert!(html.contains("data-er-fixed") && html.contains("2 of 3 left"));
    live.press("Mend");
    let html = live.press("Mend");
    assert_eq!((said(&html).as_str(), heard()), ("All good. You can send it again.", vec!["clear".to_string()]));
    assert!(html.contains("data-er-good"));
}

#[test]
fn a_late_summary_says_what_comes_first() {
    let live = Live::new(|| {
        let sent = state(false);
        div![
            btn!("Send", onclick: move || sent.set(true)),
            errors!("There is a problem", live, items: if sent.get() { vec![["Type your name", "n"], ["Type your email", "e"]] } else { Vec::new() })
        ]
    });
    assert!(live.draw().contains(" hidden"));
    let html = live.press("Send");
    assert!(html.contains("There is a problem. 2 to fix. First: Type your name") && html.contains("data-er-late"));
}

#[test]
fn a_summary_reads_the_form_hooks() {
    let live = Live::new(|| {
        let name = otttter::hooks::field("").required().says("Type your name");
        let email = otttter::hooks::field("maya").required().email();
        div![
            errors!(live, form: [("Name", "name", name), ("Email", "email", email)]),
            field!("Name", id: "name", value: name.value(), error: name.error(), oninput: move |typed: Event| name.set(&typed.value)),
            btn!("Send", onclick: move || {
                otttter::hooks::valid([name, email]);
            }),
        ]
    });
    assert!(live.draw().contains(" hidden"));
    let html = live.press("Send");
    assert!(html.contains("href=\"#name\"") && html.contains("href=\"#email\"") && html.contains("2 to fix"));
    assert!(html.split("ot-er-val").nth(1).is_some_and(|rest| rest.starts_with("\">maya")));
}

fn linear(part: f64) -> f64 {
    if part <= 0.040_45 {
        part / 12.92
    } else {
        ((part + 0.055) / 1.055).powf(2.4)
    }
}

fn curved(part: f64) -> f64 {
    if part <= 0.003_130_8 {
        part * 12.92
    } else {
        1.055 * part.powf(1.0 / 2.4) - 0.055
    }
}

type Paint = [f64; 3];

fn ink(code: &str) -> Paint {
    let code = code.trim_start_matches('#');
    let full: String = if code.len() == 3 { code.chars().flat_map(|digit| [digit, digit]).collect() } else { code.into() };
    [0, 2, 4].map(|at| f64::from(u8::from_str_radix(&full[at..at + 2], 16).unwrap()) / 255.0)
}

fn over(top: Paint, share: f64, under: Paint) -> Paint {
    [0, 1, 2].map(|at| top[at] * share + under[at] * (1.0 - share))
}

fn oklab(color: Paint) -> Paint {
    let [r, g, b] = color.map(linear);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_994_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s, 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s, 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s]
}

fn mix(one: Paint, share: f64, two: Paint) -> Paint {
    let [l, a, b] = over(oklab(one), share, oklab(two));
    let x = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let y = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let z = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [4.076_741_662_1 * x - 3.307_711_591_3 * y + 0.230_969_929_2 * z, -1.268_438_004_6 * x + 2.609_757_401_1 * y - 0.341_319_396_5 * z, -0.004_196_086_3 * x - 0.703_418_614_7 * y + 1.707_614_701 * z]
        .map(|part| curved(part.clamp(0.0, 1.0)))
}

fn contrast(one: Paint, two: Paint) -> f64 {
    let bright = |color: Paint| {
        let [r, g, b] = color.map(linear);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (one, two) = (bright(one), bright(two));
    (one.max(two) + 0.05) / (one.min(two) + 0.05)
}

struct Set(&'static str, bool);

impl Set {
    fn text(&self, name: &str) -> &'static str {
        let find = |lead: &str| self.0.split_whitespace().find_map(|word| word.strip_prefix(lead)?.strip_prefix(name)?.strip_prefix(':')?.strip_suffix(']'));
        self.1.then(|| find("dark:[--er-")).flatten().or_else(|| find("[--er-")).expect(name)
    }

    fn ink(&self, name: &str) -> Paint {
        ink(self.text(name))
    }

    fn share(&self, rule: &str, name: &str) -> f64 {
        let text = self.text(name);
        match text.strip_prefix("var(--er-").and_then(|text| text.strip_suffix("%)")).and_then(|text| text.split_once(',')) {
            Some((own, most)) => depth(rule, own, most.parse().unwrap()),
            None => text.trim_end_matches('%').parse::<f64>().unwrap() / 100.0,
        }
    }
}

fn depth(rule: &str, name: &str, most: f64) -> f64 {
    let own = rule.split(';').find_map(|part| part.strip_prefix("--er-")?.strip_prefix(name)?.strip_prefix(':')?.trim_end_matches('}').strip_suffix('%'));
    own.map_or(most, |own| own.parse().unwrap()) / 100.0
}

#[test]
fn every_color_can_be_read_in_light_and_dark() {
    let mut poor = Vec::new();
    let mut need = |what: &str, color: &str, found: f64, least: f64| {
        if found < least {
            poor.push(format!("{what} {color} {found:.2}"));
        }
    };
    let own = ["#ffee00", "#fff", "#000000", "#1e1b4b", "#7c3aed", "#00ffcc", "#808080"];
    let known = Color::ALL.map(|color| (color, None)).into_iter();
    for (color, own) in known.chain(own.map(|code| (Color::Default, Some(code)))) {
        let (_, code, rule) = css::tone(color, own);
        let code = code.as_str();
        for (mode, set) in [("light", Set(css::MIXES, false)), ("dark", Set(css::MIXES, true)), ("day", Set(css::DAY, false)), ("night", Set(css::NIGHT, false))] {
            let (h, m, dim, p, b, ok) = (ink(code), set.ink("m"), set.ink("dim"), set.ink("p"), set.ink("b"), set.ink("ok"));
            let t = over(h, set.share(&rule, "k"), m);
            let grounds = if mode == "night" { vec![ink("#0c0a12"), ink("#110d1a")] } else if mode == "day" { vec![ink("#fffcf3"), ink("#f8f0db")] } else { vec![mix(h, set.share(&rule, "u"), b), mix(h, set.share(&rule, "tint"), b), b] };
            for ground in &grounds {
                need(&format!("{mode} title"), code, contrast(m, *ground), 4.5);
                need(&format!("{mode} sub"), code, contrast(dim, *ground), 4.5);
                need(&format!("{mode} number"), code, contrast(t, *ground), 4.5);
                need(&format!("{mode} ring"), code, contrast(over(h, set.share(&rule, "a"), m), *ground), 3.0);
            }
            need(&format!("{mode} words"), code, contrast(dim, p), 4.5);
            need(&format!("{mode} link"), code, contrast(t, p), 4.5);
            need(&format!("{mode} good"), code, contrast(ok, p), 4.5);
            need(&format!("{mode} icon"), code, contrast(t, over(h, set.share(&rule, "w"), p)), 3.0);
        }
        let solid = depth(&rule, "s", 72.0);
        for share in [solid, (solid - 0.12).max(0.0)] {
            let ground = over(ink(code), share, ink("#1c1917"));
            need("solid title", code, contrast([1.0; 3], ground), 4.5);
            need("solid sub", code, contrast(over([1.0; 3], 0.86, ground), ground), 4.5);
        }
        let sky = mix(ink(code), depth(&rule, "sky", 62.0), ink("#14101f"));
        need("aurora title", code, contrast(ink("#fafaf9"), sky), 4.5);
        need("aurora sub", code, contrast(ink("#c8c3be"), sky), 4.5);
    }
    assert!(poor.is_empty(), "{}", poor.join("\n"));
}
