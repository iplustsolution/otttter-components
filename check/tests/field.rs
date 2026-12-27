#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::entry::{amount, brand, lit, masked, recall, secret, strength, verdict};
use otttter_components::kit::picks::{abroad, countries, country, flag, sum};
use otttter_components::*;

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn draw(&self) -> String {
        for _ in 0..4 {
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

    fn focus(&self) -> String {
        self.fire("focus", "<input", Event::default())
    }

    fn blur(&self) -> String {
        self.fire("blur", "<input", Event::default())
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

fn html(view: fn() -> Node) -> String {
    Live::new(view).draw()
}

fn value(page: &str) -> String {
    let input = page.split("<input").nth(1).unwrap_or_default().split('>').next().unwrap_or_default();
    input.split(" value=\"").nth(1).unwrap_or_default().split('"').next().unwrap_or_default().to_string()
}

fn ok(rule: &str, text: &str) -> bool {
    verdict(rule, text).0
}

#[test]
fn a_plain_field_stays_light() {
    for view in [(|| field!("Email", primary, pill, sm, clear, icon: icons::mail(), hint: "Hi")) as fn() -> Node, || password!("Password"), || searchbox!(keys: "⌘K")] {
        let page = html(view);
        for extra in ["<style", "ot-box", "ot-well", "data-entry"] {
            assert!(!page.contains(extra), "{extra} in {page}");
        }
    }
}

#[test]
fn masks_follow_the_typing_and_let_you_delete() {
    let phone: Vec<char> = "(999) 999-9999".chars().collect();
    assert_eq!(masked(&phone, "5551234567"), "(555) 123-4567");
    assert_eq!(masked(&phone, "555"), "(555");
    assert_eq!(masked(&phone, "(555) 1"), "(555) 1");
    assert_eq!(masked(&phone, "(55"), "(55");
    assert_eq!(masked(&phone, "abc"), "");
    let plate: Vec<char> = "aa-99".chars().collect();
    assert_eq!(masked(&plate, "x7y42"), "xy-42");
}

#[test]
fn amounts_are_grouped() {
    assert_eq!(amount("1234567.899", Some(2), true, true), "1,234,567.89");
    assert_eq!(amount("-0012", None, false, true), "-12");
    assert_eq!(amount("-5", None, false, false), "5");
    assert_eq!(amount("0", Some(2), true, true), "0");
    assert_eq!(amount("1.", Some(2), true, true), "1.");
    assert_eq!(amount(".5", Some(2), true, true), ".5");
    assert_eq!(amount("9.9", Some(0), true, true), "9");
    assert_eq!(amount("abc", None, true, true), "");
}

#[test]
fn rules_know_good_from_bad() {
    for (rule, good, bad) in [
        ("email", "ada@example.com", "ada@example"),
        ("url", "https://otttter.com/docs", "not a site"),
        ("phone", "+1 (555) 123-4567", "12"),
        ("card", "4242 4242 4242 4242", "4242 4242 4242 4241"),
        ("iban", "GB82 WEST 1234 5698 7654 32", "GB82 WEST 1234 5698 7654 33"),
        ("date", "02/29/2024", "02/29/2023"),
        ("date dmy", "31/12/2024", "12/31/2024"),
        ("date ymd", "2024-12-31", "2024-13-01"),
        ("time", "23:59", "24:00"),
        ("expiry", "12/29", "13/29"),
        ("hex", "#ff8800", "ff8800"),
        ("ip", "127.0.0.1", "300.1.1.1"),
        ("min 3", "abc", "ab"),
        ("max 3", "abc", "abcd"),
        ("from 18", "18", "17"),
        ("to 99", "99", "100"),
        ("starts @", "@ada", "ada"),
        ("not admin", "ada", "admin"),
        ("is red|blue", "red", "green"),
        ("upper", "aB", "ab"),
        ("symbol", "a!", "a b"),
        ("username", "ada_l", "a!"),
        ("no_spaces", "ab", "a b"),
    ] {
        assert!(ok(rule, good), "{rule} takes {good}");
        assert!(!ok(rule, bad), "{rule} refuses {bad}");
    }
    assert_eq!(verdict("min 8: Longer, please", "abc"), (false, "Longer, please".into()));
    assert_eq!(verdict("nope", "abc"), (false, "Unknown rule \"nope\"".into()));
    assert!(!ok("card", "é"));
    assert!(!ok("iban", "ééééééééééééééééé"));
}

#[test]
fn small_helpers() {
    assert_eq!(brand("4242"), Some("Visa"));
    assert_eq!(brand("5555 5"), Some("Mastercard"));
    assert_eq!(brand("37"), Some("Amex"));
    assert_eq!(brand("9"), None);
    assert_eq!(strength("abc").1, "Too short");
    assert_eq!(strength("aaaaaaaaaaaa").1, "Too simple");
    assert_eq!(strength("T7#kd9!mPq2x").1, "Strong");
    let made = secret(&[7; 20]);
    assert_eq!(made.len(), 20);
    assert!(["upper", "lower", "digit", "symbol"].iter().all(|rule| ok(rule, &made)));
    assert_eq!(lit("San Francisco", "fran"), ["San ".to_string(), "Fran".into(), "cisco".into()]);
    assert_eq!(recall(&["a".into(), "b".into()], "b"), ["b", "a"]);
}

#[test]
fn a_masked_field_cleans_what_is_typed() {
    let live = Live::new(|| field!("Phone", mask: "phone"));
    let page = live.typed("555a123");
    assert_eq!(value(&page), "(555) 123");
    assert!(page.contains("inputmode=\"tel\""), "{page}");
    let amex = Live::new(|| field!("Card", mask: "card"));
    let page = amex.typed("378282246310005");
    assert_eq!(value(&page), "3782 822463 10005");
    assert!(page.contains("Amex"));
}

#[test]
fn money_gives_your_state_a_plain_number() {
    let live = Live::new(|| {
        let price = state(1200.5f64);
        div![field!("Price", money, prefix: "$", bind: price), p![format!("state {}", price.get())], btn!("Set", onclick: move || price.set(9000.0))]
    });
    assert_eq!(value(&live.draw()), "1,200.5");
    let page = live.typed("1,200.");
    assert_eq!(value(&page), "1,200.");
    let page = live.typed("45000.25");
    assert_eq!(value(&page), "45,000.25");
    assert!(page.contains("state 45000.25"), "{page}");
    let page = live.click("Set");
    assert_eq!(value(&page), "9,000");
}

#[test]
fn problems_wait_until_you_leave() {
    let live = Live::new(|| field!("Email", rules: ["email"], good: "Looks good", tick));
    assert!(!live.typed("ada@").contains("role=\"alert\""));
    let page = live.blur();
    assert!(page.contains("role=\"alert\"") && page.contains("aria-invalid=\"true\""), "{page}");
    let page = live.typed("ada@example.com");
    assert!(page.contains("Looks good") && page.contains("data-state=\"good\"") && !page.contains("role=\"alert\""), "{page}");
}

#[test]
fn enter_sends_only_what_is_right() {
    let live = Live::new(|| {
        let sent = state(String::new());
        let ready = state(false);
        div![field!("Email", rules: ["email"], button: "Join", empties, valid: ready, enter: move |text| sent.set(text)), p!["sent:", sent.get()], p!["ready:", ready.get().to_string()]]
    });
    let page = live.typed("ada");
    assert!(page.contains("ready:false"));
    let page = live.key("Enter");
    assert!(page.contains("data-shake=\"odd\"") && page.contains("sent:</p>"), "{page}");
    assert!(live.typed("ada@example.com").contains("ready:true"));
    let page = live.click("Join");
    assert!(page.contains("sent:ada@example.com"), "{page}");
    assert_eq!(value(&page), "");
}

#[test]
fn your_own_check_joins_in() {
    let live = Live::new(|| field!("Name", live, check: |text| (text == "admin").then_some("That name is taken")));
    assert!(!live.typed("ada").contains("taken"));
    assert!(live.typed("admin").contains("That name is taken"));
}

#[test]
fn suggestions_can_be_picked_with_the_keys() {
    let live = Live::new(|| field!("City", suggest: ["Paris", "Parma", "San Francisco"], complete));
    live.focus();
    let page = live.typed("par");
    assert_eq!(page.matches("role=\"option\"").count(), 2);
    assert!(page.contains("aria-expanded=\"true\"") && page.contains("<span>is</span>"), "{page}");
    assert_eq!(value(&live.key("ArrowRight")), "paris");
    live.typed("par");
    live.key("ArrowDown");
    let page = live.key("ArrowDown");
    assert!(page.contains("aria-activedescendant"));
    let page = live.key("Enter");
    assert_eq!(value(&page), "Parma");
    assert!(!page.contains("role=\"option\""));
}

#[test]
fn email_domains_are_offered() {
    let live = Live::new(|| field!("Email", domains));
    live.focus();
    assert!(live.typed("ada@g").contains("mail.com"));
}

#[test]
fn numbers_step_within_their_limits() {
    let live = Live::new(|| field!("Guests", step: 1, from: 1, to: 3, value: "2"));
    assert_eq!(value(&live.key("ArrowUp")), "3");
    assert_eq!(value(&live.key("ArrowUp")), "3");
    assert_eq!(value(&live.click("aria-label=\"Less\"")), "2");
}

#[test]
fn edit_in_place_goes_back_with_escape() {
    let live = Live::new(|| field!(aria-label: "Title", edit, value: "My page"));
    live.focus();
    live.typed("Other");
    assert_eq!(value(&live.key("Escape")), "My page");
}

#[test]
fn every_part_draws() {
    let page = html(|| {
        field!("Password", float, required, eye, generate, meter, checklist, counter, tip: "Keep it secret", rules: ["min 8", "digit"], max: 40, glow, corners, motion: "pop", icon: icons::lock(), end: "end", prefix: "pre", suffix: "suf", units: ["kg", "lb"], unit: "lb", send, copy, paste, voice)
    });
    let locked = html(|| field!("Key", lock, paste, value: "abc"));
    assert!(locked.contains("Unlock") && locked.contains(" readonly") && !locked.contains("Paste"), "{locked}");
    for part in ["data-name=\"float\"", "ot-e-glow", "ot-e-corners", "At least 8 characters", "0/40", "Keep it secret", "pre", "suf", "popover=\"auto\"", "aria-label=\"Unit: lb\"", "aria-label=\"Send\"", "Paste", "Speak instead", "Make a strong password", "type=\"password\"", "data-motion=\"pop\""] {
        assert!(page.contains(part), "{part} in {page}");
    }
    let turning = html(|| field!("Find", placeholders: ["Shoes", "Hats"], hide_label));
    assert!(turning.contains("ot-turns") && turning.contains("animation-delay:3.0s"));
    assert!(!page.contains("<select"));
}

#[test]
fn sums_are_worked_out() {
    for (typed, wanted) in [("12*3", Some(36.0)), ("(1+2)*3-4/2", Some(7.0)), ("2×3", Some(6.0)), ("50%", Some(0.5)), ("-2+5", Some(3.0)), ("1/0", None), ("2+", None), ("", None)] {
        assert_eq!(sum(typed), wanted, "{typed}");
    }
    assert_eq!(sum(&"(".repeat(5000)), None);
    let live = Live::new(|| {
        let total = state(0.0);
        div![field!("Total", math, grouped, bind: total), p!["state ", total.get().to_string()]]
    });
    live.focus();
    assert!(live.typed("1200*3").contains("= 3,600"));
    let page = live.key("Enter");
    assert_eq!(value(&page), "3,600");
    assert!(page.contains("state 3600"), "{page}");
}

#[test]
fn phones_know_their_country() {
    assert_eq!(flag("IN"), "🇮🇳");
    assert_eq!(abroad("+447911123456", "US").map(|(there, rest)| (there.code, rest)), Some(("GB", "7911123456".to_string())));
    assert_eq!(abroad("+15550100", "CA").map(|(there, _)| there.code), Some("CA"));
    assert!(countries().iter().all(|one| !country(&one.value).shape.is_empty()));
    let live = Live::new(|| {
        let phone = state(String::from("+919876543210"));
        div![field!("Phone", phone, bind: phone), p!["state ", phone.get()]]
    });
    let page = live.draw();
    assert!(page.contains("value=\"98765 43210\"") && page.contains("Country: IN"), "{page}");
    let page = live.fire("input", "inputmode=\"tel\"", Event { value: "+14155550123".into(), ..Event::default() });
    assert!(page.contains("value=\"(415) 555-0123\"") && page.contains("Country: US") && page.contains("state +14155550123"), "{page}");
}

#[test]
fn chips_are_added_and_removed() {
    let live = Live::new(|| {
        let skills = state(String::from("Rust"));
        div![field!("Skills", chips, max: 3, bind: skills, suggest: ["Rust", "Web"]), p!["state ", skills.get(), "."]]
    });
    assert!(!live.focus().contains("-list-1"));
    assert!(live.typed("go, go,css").contains("state Rust,go."));
    assert!(live.key("Enter").contains("state Rust,go,css."));
    assert!(live.typed("more").contains("state Rust,go,css."));
    assert!(live.key("Backspace").contains("state Rust,go."));
    assert!(live.click("aria-label=\"Remove Rust\"").contains("state go."));
}

#[test]
fn commands_and_people_are_offered() {
    let live = Live::new(|| field!("Ask", prompt, commands: [("summarize", "Make it short")], mentions: [("🎨", "Grace", "Design"), ("🧪", "Marie", "Research")]));
    let area = |name: &str, event: Event| live.fire(name, "<textarea", event);
    area("focus", Event::default());
    let page = area("input", Event { value: "/su".into(), ..Event::default() });
    assert!(page.contains("Make it short"), "{page}");
    let page = area("input", Event { value: "hi @gr".into(), ..Event::default() });
    assert!(page.contains("Design") && !page.contains("Research"));
    area("keydown", Event { key: "ArrowDown".into(), ..Event::default() });
    assert!(area("keydown", Event { key: "Enter".into(), ..Event::default() }).contains("hi @Grace </textarea>"));
}

#[test]
fn choices_can_carry_pictures_and_groups() {
    let live = Live::new(|| field!("Who", suggest: [("👩", "Ada", "Engineering", "Team"), ("🧪", "Marie", "Research", "Guests")], empty: "Nobody by that name"));
    let page = live.focus();
    assert!(page.contains(">Team<") && page.contains(">Guests<") && page.contains("Engineering"), "{page}");
    assert!(live.typed("resea").contains("Marie"));
    assert!(live.typed("zz").contains("Nobody by that name"));
}

#[test]
fn a_list_inside_can_be_searched() {
    let live = Live::new(|| {
        let unit = state(String::from("USD"));
        div![field!("Price", money, units: [("US Dollar", "a"), ("Euro", "b"), ("Rupee", "c"), ("Pound", "d"), ("Yen", "e"), ("Franc", "f"), ("Real", "g"), ("Krone", "h")], onunit: move |one| unit.set(one)), p!["unit ", unit.get()]]
    });
    assert!(!live.draw().contains("Krone"));
    let search = |name: &str, event: Event| live.fire(name, "placeholder=\"Search…\"", event);
    assert!(search("focus", Event::default()).contains("Krone"));
    let page = search("input", Event { value: "ru".into(), ..Event::default() });
    assert!(page.contains("Rupee") && !page.contains("Krone"));
    assert!(search("keydown", Event { key: "Enter".into(), ..Event::default() }).contains("unit Rupee"));
}

#[test]
fn status_progress_and_a_slider_draw() {
    let page = html(|| field!("Name", status: "saving", progress: 40));
    assert!(page.contains("Saving…") && page.contains("ot-level"));
    let page = html(|| field!("Volume", slider, from: 0, to: 50, value: "20", violet));
    assert!(page.contains("type=\"range\"") && page.contains("max=\"50\""), "{page}");
}
