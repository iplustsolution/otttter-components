#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::code::{clock, dealt, under, weak, Edit, Phase, Plan, Run};
use otttter_components::kit::Otp;
use otttter_components::*;

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        let live = Live { scope: otttter_reactivity::Scope::new(), view };
        live.draw();
        live
    }

    fn draw(&self) -> String {
        for _ in 0..5 {
            self.scope.render(self.view);
            self.scope.run_effects();
        }
        self.scope.render(self.view).to_string()
    }

    fn fire(&self, name: &str, wanted: &str, event: Event) -> String {
        let node = self.scope.render(self.view);
        handler(&node, name, wanted).expect("a handler").call(event);
        self.draw()
    }

    fn typed(&self, text: &str) -> String {
        self.fire("input", "<input", Event { value: text.into(), ..Event::default() })
    }

    fn key(&self, key: &str) -> String {
        self.fire("keydown", "<input", Event { key: key.into(), ..Event::default() })
    }

    fn click(&self, wanted: &str) -> String {
        self.fire("click", wanted, Event::default())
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

fn plan(words: &[&'static str], length: usize) -> Plan {
    let mut otp = Otp::<()> { length: Some(length.into()), ..Otp::default() };
    words.iter().for_each(|word| otp.look.set_in(word, Otp::<()>::WORDS));
    otp.plan()
}

fn value(page: &str) -> &str {
    page.split("value=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default()
}

fn active(page: &str) -> usize {
    page.split("</style>").last().unwrap_or_default().split("data-i=\"").skip(1).position(|cell| cell.split("data-filled").next().unwrap_or_default().contains("data-on=\"true\"")).expect("an active box")
}

#[test]
fn each_kind_keeps_only_its_own_characters() {
    assert_eq!(plan(&[], 6).clean("1a2-3 4567"), "123456");
    assert_eq!(plan(&["letters"], 6).clean("a1-b2"), "A1B2");
    assert_eq!(plan(&["letters", "cased"], 6).clean("a1-B2"), "a1B2");
    assert_eq!(plan(&["alpha"], 6).clean("a1b2"), "AB");
    assert_eq!(plan(&["hex"], 6).clean("fg0x9"), "F09");
    assert_eq!(plan(&[], 4).clean("\u{0661}\u{06F2}\u{FF13}\u{096A}"), "1234");
    let only = Otp::<()> { only: Some("ACDz".into()), ..Otp::default() }.plan();
    assert_eq!(only.clean("abcdZ"), "ACDz");
    assert_eq!(Otp::<()>::clean(true, 3, "ab-c9"), "ABC");
    assert_eq!(Otp::<()>::clean(false, 3, "ab-1c9"), "19");
}

#[test]
fn a_pasted_message_gives_up_its_code() {
    let digits = plan(&[], 6);
    for text in ["123456", "123 456", "123-456", "Your code is 123 456", "Your code is 123456. It ends in 10 minutes.", "Order 4512: use 123 456 before 2030", "G-123456 is your code", "<#> 123456"] {
        let mine = Plan { prefix: if text.starts_with('G') { "G-".into() } else { String::new() }, ..digits.clone() };
        assert_eq!(mine.paste(text), "123456", "{text}");
    }
    assert_eq!(digits.paste("12"), "12");
    let letters = plan(&["letters"], 6);
    assert_eq!(letters.paste("Your invite is AB3-9KX"), "AB39KX");
    assert_eq!(letters.paste("please use ab39kx today"), "AB39KX");
    assert_eq!(Plan { prefix: "G-".into(), ..letters }.paste("g-ab39kx"), "AB39KX");
}

#[test]
fn typing_follows_the_active_box() {
    let plan = plan(&[], 6);
    let typed = |now: &str, at, was: &str, native: &str| {
        let edit = plan.edit(now, (at, false), was, native);
        (edit.text, edit.at)
    };
    assert_eq!(typed("12", None, "12", "123"), ("123".into(), None));
    assert_eq!(typed("123456", None, "123456", "1234567"), ("123456".into(), None));
    assert_eq!(typed("1234", Some(1), "1234", "12349"), ("1934".into(), Some(2)));
    assert_eq!(typed("1234", Some(3), "1234", "12349"), ("1239".into(), None));
    assert_eq!(typed("1234", None, "1234", "123"), ("123".into(), None));
    assert_eq!(typed("1234", Some(1), "1234", "123"), ("134".into(), Some(0)));
    assert_eq!(typed("12", None, "12", "12x"), ("12".into(), None));
    assert_eq!(typed("123456", None, "123456", "123456654321"), ("654321".into(), None));
    assert_eq!(typed("1234", None, "1234", ""), (String::new(), None));
    assert_eq!(plan.edit("1234", (None, true), "1234", "5"), Edit { text: "5".into(), ..Edit::default() });
    assert_eq!(plan.back("1234", Some(1), true), Edit { text: "134".into(), at: Some(1), burst: false, back: true });
    assert_eq!(plan.back("1234", None, true).text, "1234");
}

#[test]
fn the_arrows_never_leave_the_filled_boxes() {
    let plan = plan(&[], 4);
    assert_eq!(plan.step("12", None, "ArrowLeft"), Some(1));
    assert_eq!(plan.step("12", Some(0), "ArrowLeft"), Some(0));
    assert_eq!(plan.step("12", Some(1), "ArrowRight"), None);
    assert_eq!(plan.step("1234", None, "ArrowLeft"), Some(2));
    assert_eq!(plan.step("12", None, "Home"), Some(0));
    assert_eq!(plan.step("12", Some(0), "End"), None);
    assert_eq!(plan.step("", None, "ArrowLeft"), None);
    assert_eq!([plan.active("12", None), plan.active("1234", None), plan.active("1234", Some(1))], [2, 3, 1]);
}

#[test]
fn easy_pins_are_named_and_others_are_not() {
    for pin in ["1111", "1234", "4321", "1212", "2580", "1987", "123123", "777123"] {
        assert!(weak(pin).is_some(), "{pin}");
    }
    for pin in ["8305", "71", "940261"] {
        assert_eq!(weak(pin), None, "{pin}");
    }
}

#[test]
fn a_dealt_keypad_keeps_every_key() {
    let keys: Vec<char> = "1234567890".chars().collect();
    let mut mixed = dealt(keys.clone(), &[7, 200, 31, 4].repeat(10));
    assert_ne!(mixed, keys);
    mixed.sort_unstable();
    assert_eq!(mixed.iter().collect::<String>(), "0123456789");
    assert_eq!((under('2'), under('9'), under('1'), under('A')), (Some("ABC"), Some("WXYZ"), None, None));
}

#[test]
fn the_clocks_run_on_wall_time() {
    let plan = Plan { expires: 90.0, again: 30.0, attempts: 2, lock: 10.0, ..plan(&[], 4) };
    let mut run = Run::default();
    run.wind(&plan, 1_000.0);
    assert_eq!((run.left(run.ends), run.left(run.again), run.ticking()), (90, 30, true));
    assert_eq!(run.tick(1_000.0), None);
    let run = run.tick(61_500.0).expect("a new second");
    assert_eq!((run.left(run.ends), run.left(run.again)), (30, 0));
    let mut run = run;
    run.fall(&plan, None, true, 62_000.0);
    assert_eq!((run.phase, run.tries), (Phase::Wrong, 1));
    run.fall(&plan, None, true, 63_000.0);
    assert_eq!((run.phase, run.left(run.frees)), (Phase::Locked, 10));
    let run = run.tick(73_000.0).expect("freed");
    assert_eq!((run.phase, run.tries, run.frees), (Phase::Idle, 0, None));
    assert_eq!((clock(0), clock(9), clock(125)), ("0:00".into(), "0:09".into(), "2:05".into()));
}

#[test]
fn a_new_code_starts_everything_again() {
    let plan = Plan { expires: 60.0, attempts: 1, ..plan(&[], 4) };
    let mut run = Run::default();
    run.wind(&plan, 0.0);
    run.fall(&plan, None, true, 1_000.0);
    assert_eq!((run.phase, run.frees), (Phase::Locked, None));
    run.resend(&plan, 50_000.0);
    assert_eq!((run.phase, run.tries, run.left(run.ends), run.thanks), (Phase::Idle, 0, 60, true));
}

#[test]
fn groups_make_the_length_and_fill_the_row() {
    let otp = |groups: &str, length: Option<usize>| Otp::<()> { groups: Some(groups.into()), length: length.map(Into::into), ..Otp::default() };
    assert_eq!(otp("4-4-4", None).size(), 12);
    assert_eq!(otp("3-3", None).spots().groups, [3, 3]);
    assert_eq!(otp("2 4", Some(8)).spots().groups, [2, 4, 2]);
    assert_eq!(otp("9-9", Some(4)).spots().groups, [4]);
    assert_eq!(Otp::<()>::default().size(), 6);
    let spots = otp("3-3", None).spots();
    let last = spots.lefts().last().copied().unwrap_or_default() + 1.0;
    assert!((last - spots.total()).abs() < 1e-9);
}

#[test]
fn typing_moves_the_frame_and_calls_done_once_full() {
    let live = Live::new(|| {
        let (code, done) = (state(String::new()), state(String::new()));
        div![otp!("Code", length: 4, bind: code, done: move |text| done.set(text)), p!["done:", done]]
    });
    let page = live.draw();
    assert_eq!((value(&page), active(&page)), ("", 0));
    let page = live.typed("1");
    assert_eq!((value(&page), active(&page)), ("1", 1));
    let page = live.typed("1x");
    assert_eq!((value(&page), active(&page)), ("1", 1));
    live.typed("12");
    let page = live.key("ArrowLeft");
    assert_eq!(active(&page), 1);
    let page = live.typed("129");
    assert_eq!((value(&page), active(&page)), ("19", 2));
    assert!(page.contains("done:<"), "{page}");
    let page = live.typed("Your code is 4821");
    assert_eq!(value(&page), "4821");
    assert!(page.contains("done:4821") && page.contains("data-burst=\"true\""));
}

#[test]
fn a_filled_box_takes_a_click_and_the_next_digit_replaces_it() {
    let live = Live::new(|| otp!("Code", length: 4, value: "1234"));
    let page = live.click("data-i=\"1\"");
    assert_eq!(active(&page), 1);
    let page = live.typed("12347");
    assert_eq!((value(&page), active(&page)), ("1734", 2));
    let page = live.key("Delete");
    assert_eq!((value(&page), active(&page)), ("174", 2));
    let page = live.fire("blur", "<input", Event::default());
    assert_eq!(active(&page), 3);
}

#[test]
fn a_status_from_the_app_paints_and_shakes() {
    let live = Live::new(|| {
        let told = state(String::new());
        div![otp!("Code", length: 4, status: told.get(), attempts: 3, done: move |text| told.set(if text == "1234" { "good".into() } else { "wrong".into() }))]
    });
    let page = live.typed("9999");
    assert!(page.contains("data-phase=\"wrong\"") && page.contains("data-shake=\"odd\"") && page.contains("2 tries left") && page.contains("aria-invalid=\"true\""), "{page}");
    let page = live.typed("99998");
    assert!(page.contains("data-phase=\"wrong\""));
    live.key("ArrowLeft");
    let page = live.typed("99998");
    assert!(page.contains("data-shake=\"even\"") && page.contains("1 try left"), "{page}");
    let page = live.typed("1");
    assert!(page.contains("data-phase=\"idle\"") || value(&page).len() < 4, "{page}");
    let page = live.typed("1234");
    assert!(page.contains("data-phase=\"good\"") && page.contains("Code accepted"), "{page}");
}

#[test]
fn the_keypad_types_deletes_and_quiets_the_phone_keyboard() {
    let live = Live::new(|| otp!("PIN", length: 4, mask, keypad));
    let page = live.draw();
    assert!(page.contains("inputmode=\"none\"") && page.matches("ot-tp-key\"").count() == 12);
    live.click("aria-label=\"7\"");
    let page = live.click("aria-label=\"0\"");
    assert_eq!(value(&page), "70");
    assert!(page.contains("ot-tp-disc") && !page.contains(">7</b>"));
    let page = live.click("aria-label=\"Delete the last character\"");
    assert_eq!(value(&page), "7");
    let page = live.click("aria-label=\"Clear the code\"");
    assert_eq!(value(&page), "");
}

#[test]
fn a_new_pin_refuses_easy_ones() {
    let live = Live::new(|| otp!("New PIN", length: 4, confirm, strong));
    let page = live.typed("1234");
    assert!(page.contains("easy to guess") && page.contains("data-phase=\"wrong\""), "{page}");
}

#[test]
fn a_verify_button_waits_for_the_person() {
    let live = Live::new(|| {
        let done = state(String::new());
        div![otp!("Code", length: 4, button: "Verify", done: move |text| done.set(text)), p!["done:", done]]
    });
    live.typed("12");
    let page = live.click("Verify");
    assert!(page.contains("Enter all 4 characters") && page.contains("data-shake=\"odd\""), "{page}");
    let page = live.typed("1234");
    assert!(page.contains("done:<"));
    assert!(live.click("Verify").contains("done:1234"));
}

#[test]
fn every_way_and_route_is_named() {
    let page = Live::new(|| otp!("Code", channels: ["sms", "email", "app"], channel: "email", sent_to: "a••@mail.com", edit: |_| {}, resend: |_| {})).draw();
    for wanted in ["Text message", "Code sent by email to", "a••@mail.com", "Change", "Send a new code", "Authenticator app", "popover=\"auto\""] {
        assert!(page.contains(wanted), "{wanted}\n{page}");
    }
}

fn crowd() -> Node {
    let ten = || {
        div![
            otp!("A"), otp!("B", groups: "4-4-4", holo), otp!("C", joined, glow), otp!("D", mask, keypad, shuffle), otp!("E", ticket, letters), otp!("F", serial, clear, paste),
            otp!("G", expires: 60, resend: |_| {}, channels: ["sms", "email"]), otp!("H", confirm, strength), otp!("I", morph, check: |_| ""), otp!("J", button: "Verify", capsule),
        ]
    };
    div![ten(), ten(), ten()]
}

#[test]
fn thirty_rich_codes_fit_on_one_page() {
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(|| otttter_reactivity::Scope::new().render(crowd).to_string()).unwrap().join().unwrap();
    assert_eq!(page.matches("<input").count(), 30);
}
