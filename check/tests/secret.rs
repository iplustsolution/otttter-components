#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::known::{COMMON, WORDS};
use otttter_components::kit::secret::{caps_now, changed, clock, common, due, echo, echoed, left, pasted, peeked, pin_score, score, scrambled, typed_at, words_in, Maker, News, FRAMES};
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
        handler(&node, name, wanted).unwrap_or_else(|| panic!("no {name} on {wanted}")).call(event);
        self.draw()
    }

    fn typed(&self, wanted: &str, text: &str) -> String {
        self.fire("input", wanted, Event { value: text.into(), ..Event::default() })
    }

    fn key(&self, wanted: &str, key: &str) -> String {
        self.fire("keydown", wanted, Event { key: key.into(), ..Event::default() })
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

fn plain(text: &str) -> usize {
    score(text, &[]).level
}

fn steady(count: usize) -> Vec<u8> {
    (0..count).map(|at| (at * 37 + 11) as u8).collect()
}

const MAIN: &str = "autocomplete=\"new-password\"";

#[test]
fn easy_passwords_are_called_easy() {
    for text in ["password", "P@ssw0rd", "Password1!", "qwertyuiop", "qazwsxedc", "aaaaaaaaaaaa", "abcdefgh", "12345678", "87654321", "abcabcabcabc", "iloveyou2024", "drowssap", "19901225", "Summer2024!", "zxcvbn123"] {
        assert!(plain(text) <= 2, "{text} is {:?}", score(text, &[]));
    }
}

#[test]
fn hard_passwords_are_called_hard() {
    for text in ["vK8#qT2!mZx9", "coral-tundra-pixel-wombat-quartz", "9fJ!w2Lq$7Rz", "xkqjzvbnwmpt"] {
        assert_eq!(plain(text), 4, "{text} is {:?}", score(text, &[]));
    }
    assert!(plain("coral-tundra-pixel") < 4);
    assert!(plain("tremulating") < 4);
}

#[test]
fn personal_words_weaken_a_password() {
    let own = ["Katherine Johnson".to_string(), "kat.j@orbital.space".to_string()];
    assert_eq!(score("Katherine1969!", &own).tip, "Leave out your own details.");
    assert!(score("K4therine#orbital", &own).level < score("K4therine#orbital", &[]).level);
}

#[test]
fn more_typing_never_scores_much_lower() {
    let mut before = 0.0;
    for size in 1..=16 {
        let now = score(&"vK8#qT2!mZx9wBfH"[..size], &[]).digits;
        assert!(now >= before - 0.01, "{size}");
        before = now;
    }
}

#[test]
fn long_and_odd_texts_are_safe() {
    for text in ["", " ", "é", "пароль", "密码密码密码", "👩‍💻👩‍💻👩‍💻", &"a".repeat(5000), &"abc123".repeat(900)] {
        let one = score(text, &["é".to_string()]);
        assert!(one.level <= 4 && one.digits.is_finite());
        pin_score(text);
        common(text);
    }
}

#[test]
fn the_time_reads_like_a_sentence() {
    assert_eq!(score("password", &[]).time(), "Less than a second to guess");
    assert_eq!(score("vK8#qT2!mZx9wBfH", &[]).time(), "Centuries to guess");
    assert_eq!(score("", &[]).says(), "");
    assert!(score("password", &[]).says().contains("well-known"));
    assert_eq!(pin_score("4826").time(), "1 of 10,000 PINs");
}

#[test]
fn pins_have_their_own_scale() {
    for (pin, level) in [("12", 1), ("1234", 1), ("0000", 1), ("1990", 1), ("121212", 1), ("4826", 2), ("482617", 3), ("48261793", 4)] {
        assert_eq!(pin_score(pin).level, level, "{pin}");
    }
}

#[test]
fn the_lists_are_clean() {
    let mut words: Vec<&str> = WORDS.split(' ').collect();
    let count = words.len();
    assert!(count >= 1024, "{count}");
    assert!(words.iter().all(|word| word.len() >= 3 && word.chars().all(|c| c.is_ascii_lowercase())));
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), count);
    assert!(COMMON.split(' ').all(|word| !word.is_empty() && word.to_lowercase() == word));
    for text in ["password", "P@ssw0rd", "dragon99", "QWERTY"] {
        assert!(common(text), "{text}");
    }
    assert!(!common("vK8#qT2!mZx9"));
}

#[test]
fn the_generator_follows_its_switches() {
    let all = Maker::default();
    let made = all.make(&steady);
    assert_eq!(made.chars().count(), 20);
    assert!(made.chars().any(char::is_uppercase) && made.chars().any(char::is_lowercase) && made.chars().any(|c| c.is_ascii_digit()) && made.chars().any(|c| !c.is_alphanumeric()));
    assert!(!made.chars().any(|c| "Il1|O0o5S8B2Z".contains(c)));
    let digits = Maker { upper: false, lower: false, symbols: false, clear: false, size: 12, ..Maker::default() };
    assert!(digits.make(&steady).chars().all(|c| c.is_ascii_digit()));
    let words = Maker { words: true, size: 5, ..Maker::default() }.make(&steady);
    assert_eq!((words_in(&words), words.matches('-').count()), (5, 4));
    assert!(Maker { signs: "€".into(), ..Maker::default() }.make(&steady).contains('€'));
}

#[test]
fn the_generator_never_uses_weak_randomness() {
    assert_eq!(Maker::default().make(&|_| Vec::new()), "");
    assert_eq!(Maker { words: true, ..Maker::default() }.make(&|_| Vec::new()), "");
    assert_eq!(Maker { size: 9, ..Maker::default() }.make(&|count| vec![255; count]), "");
}

#[test]
fn the_last_switch_stays_on() {
    let mut one = Maker { upper: false, digits: false, symbols: false, ..Maker::default() };
    one.flip("lower");
    assert!(one.lower);
    one.flip("upper");
    one.flip("lower");
    assert!(one.upper && !one.lower);
}

#[test]
fn small_helpers() {
    assert_eq!([echo("abc", ""), echo("abc", "ab"), echo("abc", "abd"), echo("abc", "abc"), echo("", "a")], ["none", "going", "no", "yes", "no"]);
    assert_eq!(echoed("abcd", "ab"), 50.0);
    assert_eq!((typed_at("ac", "abc"), typed_at("abc", "ab"), typed_at("", "a"), typed_at("", "abc")), (Some(1), None, Some(0), None));
    assert_eq!(peeked("abc", 1), ["\u{2022}".to_string(), "b".into(), "\u{2022}".into()]);
    assert_eq!((clock(9), clock(75), clock(3661)), ("0:09".into(), "1:15".into(), "1:01:01".into()));
    assert_eq!((changed(0.0), changed(1.0), changed(5.0), changed(94.0)), ("Changed today".into(), "Changed yesterday".into(), "Changed 5 days ago".into(), "Changed 3 months ago".into()));
    assert_eq!((due(-2.0).0, due(5.0).0, due(90.0).0), ("bad", "warn", "calm"));
    assert_eq!((left(0), left(1), left(3)), ("No tries left".into(), "Last try".into(), "3 tries left".into()));
    assert_eq!(pasted("abc "), "Pasted 4 characters, with a space at the edge");
    assert_eq!(scrambled("hello", FRAMES), "hello");
    assert_eq!(scrambled("hello", 1).chars().count(), 5);
}

#[test]
fn caps_lock_is_read_from_the_letters() {
    assert!(caps_now(false, "A", false));
    assert!(!caps_now(true, "A", true));
    assert!(caps_now(false, "a", true));
    assert!(caps_now(true, "7", false));
    assert!(!caps_now(true, "CapsLock", false));
    assert!(!caps_now(false, "Shift", true));
}

#[test]
fn news_that_hurts_shakes() {
    let calm = News::default();
    let bad = News { error: Some("Wrong".into()), ..News::default() };
    let busy = News { busy: true, ..bad.clone() };
    assert!(bad.hurts(&calm) && bad.hurts(&busy));
    assert!(!bad.hurts(&bad) && !busy.hurts(&calm) && !calm.hurts(&bad));
    assert!(News { tries: Some(1), ..News::default() }.hurts(&News { tries: Some(2), ..News::default() }));
}

#[test]
fn a_plain_password_stays_light_and_a_rich_one_does_not() {
    let light = html(|| password!("Password", hint: "Hi", lg, violet));
    assert!(!light.contains("<style") && light.contains("Show password") && light.contains("current-password"));
    let rich = html(|| password!("Password", meter));
    assert!(rich.contains("ot-pw-bars") && rich.contains("Strength shows as you type"));
}

#[test]
fn the_meter_follows_the_typing() {
    for look in ["segments", "bar", "ring", "glow", "words"] {
        assert!(html(match look {
            "segments" => || password!("New", meter: "segments", value: "vK8#qT2!mZx9wB"),
            "bar" => || password!("New", meter: "bar", value: "vK8#qT2!mZx9wB"),
            "ring" => || password!("New", meter: "ring", value: "vK8#qT2!mZx9wB"),
            "glow" => || password!("New", meter: "glow", value: "vK8#qT2!mZx9wB"),
            _ => || password!("New", meter: "words", value: "vK8#qT2!mZx9wB"),
        }).contains(&format!("data-meter=\"{look}\"")));
    }
    let live = Live::new(|| password!("New", new, meter));
    let page = live.typed(MAIN, "password");
    assert!(page.contains("data-level=\"1\"") && page.contains("data-lock=\"open\"") && page.contains("well-known"), "{page}");
    let page = live.typed(MAIN, "vK8#qT2!mZx9wB");
    assert!(page.contains("data-level=\"4\"") && page.contains("data-lock=\"shut\"") && page.contains("Centuries to guess"));
}

#[test]
fn rules_and_own_rules_make_the_list() {
    let live = Live::new(|| password!("New", new, checklist: "chips", rules: ["min 10", "not_common", "not_personal", "no_runs", "no_repeats", "good"], personal: ["Ada"], rule: ("Has a star", |text: &str| text.contains('*')), rule: ("Has a dot", |text: &str| text.contains('.'))));
    let page = live.draw();
    assert_eq!((page.matches("<li").count(), page.matches("data-ok=\"true\"").count()), (8, 0));
    let page = live.typed(MAIN, "zR*4k.tWq7");
    assert_eq!(page.matches("data-ok=\"true\"").count(), 8, "{page}");
    assert!(page.contains("data-lock=\"shut\"") && !page.contains("pattern="));
    let page = live.typed(MAIN, "ada*123.aaa");
    assert_eq!(page.matches("data-ok=\"true\"").count(), 4, "{page}");
    assert!(page.contains("pattern=\"(?!)\""));
}

#[test]
fn a_bare_checklist_has_sensible_rules() {
    assert_eq!(html(|| password!("New", checklist)).matches("<li").count(), 6);
    assert_eq!(html(|| password!("New", checklist: "panel", personal: ["Ada"])).matches("<li").count(), 7);
    assert_eq!(html(|| password!("PIN", pin, checklist)).matches("<li").count(), 2);
    assert_eq!(html(|| password!("Phrase", passphrase, checklist)).matches("<li").count(), 2);
}

#[test]
fn confirming_knows_match_and_mismatch() {
    let live = Live::new(|| {
        let ready = state(false);
        let sent = state(String::new());
        div![password!("New", id: "pw", confirm, valid: ready, enter: move |text| sent.set(text)), p!["ready ", ready, " sent ", sent]]
    });
    const AGAIN: &str = "id=\"pw-again\"";
    live.typed("id=\"pw\"", "vK8#qT2!");
    let page = live.typed(AGAIN, "vK8");
    assert!(page.contains("data-match=\"going\"") && page.contains("ready false"));
    let page = live.typed(AGAIN, "vK9");
    assert!(page.contains("data-match=\"no\"") && page.contains("They do not match"));
    assert!(live.key(AGAIN, "Enter").contains("data-shake=\"odd\""));
    let page = live.typed(AGAIN, "vK8#qT2!");
    assert!(page.contains("data-match=\"yes\"") && page.contains("ready true") && page.contains("sent <"), "{page}");
    assert!(live.key(AGAIN, "Enter").contains("sent vK8#qT2!"));
}

#[test]
fn showing_and_hiding() {
    let live = Live::new(|| password!("Password", value: "secret", effect: "blur"));
    assert!(live.draw().contains("type=\"password\""));
    let page = live.click("Show password");
    assert!(page.contains("Hide password") && !page.contains("type=\"password\"") && page.contains("data-shown=\"true\""));
    assert!(live.click("Hide password").contains("data-shown=\"false\""));
    let live = Live::new(|| password!("Password", value: "secret", reveal: "hold"));
    assert!(!live.fire("pointerdown", "Hold to show", Event::default()).contains("type=\"password\""));
    assert!(live.fire("pointerup", "Hold to show", Event::default()).contains("type=\"password\""));
    assert!(!live.key("Hold to show", " ").contains("type=\"password\""));
    assert!(live.fire("keyup", "Hold to show", Event::default()).contains("type=\"password\""));
}

#[test]
fn the_last_letter_shows_for_a_moment() {
    let live = Live::new(|| password!("Password", new, last_letter));
    live.typed(MAIN, "a");
    let page = live.typed(MAIN, "ab");
    assert!(page.contains("ot-pw-over") && page.contains(">b</b>"), "{page}");
    assert!(!live.typed(MAIN, "").contains("ot-pw-over\""));
}

#[test]
fn the_generator_fills_both_fields() {
    let live = Live::new(|| password!("New", id: "pw", generator, confirm));
    let page = live.click("Open the password generator");
    assert!(page.contains("popover=\"auto\"") && page.contains("data-sort=\"letter\""));
    live.click("Words");
    let page = live.click("Use these words");
    assert!(page.contains("data-match=\"yes\"") && page.contains("Hide password"), "{page}");
}

#[test]
fn one_click_makes_a_password() {
    let live = Live::new(|| password!("New", new, generate, meter));
    assert!(live.click("Make a strong password").contains("data-level=\"4\""));
}

#[test]
fn caps_lock_tells() {
    let live = Live::new(|| password!("Password", vault, onkeydown: move |_| {}));
    let page = live.key("<input", "Q");
    assert!(page.contains("class=\"ot-pw-pill\"") && page.contains("Lock is on"));
    assert!(!live.key("<input", "q").contains("class=\"ot-pw-pill\""));
}

#[test]
fn the_sign_in_parts() {
    let page = html(|| password!("Password", username: "ada@example.com", forgot: "/reset", passkey: move |_| {}, tries: 2, changed: 94, expires: 5));
    for part in ["autocomplete=\"username\"", "value=\"ada@example.com\"", "href=\"/reset\"", "Forgot password?", "Use a passkey", "2 tries left", "Changed 3 months ago", "Expires in 5 days"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    let page = html(|| password!("Password", tries: 2, unlocked: true));
    for part in ["data-lock=\"done\"", "Password accepted"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert!(!page.contains("tries left"));
    let page = html(|| password!("PIN", pin, max: 6, locked: 75, error: "Wrong"));
    for part in ["Locked. Try again in 1:15", "disabled", "inputmode=\"numeric\"", "data-lock=\"jammed\"", "ot-pw-empty 75s"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert!(!page.contains("role=\"alert\""));
}

#[test]
fn every_field_setting_still_works() {
    let live = Live::new(|| {
        let seen = state(String::new());
        div![
            password!("Key", id: "a", bind: seen, float, glow, prefix: "sk_", counter, max: 12, no_spaces, copy, clear, tip: "Keep it secret", corner: "Required", rules: ["min 4"], check: |text| text.contains('x').then_some("No x"), good: "Fine", hotkey: "ctrl+k", meter, remember: "never"),
            p!["seen ", seen],
        ]
    });
    let page = live.typed("id=\"a\"", "ab cd ef");
    for part in ["seen abcdef", "6/12", "sk_", "Fine", "ot-e-glow", "data-name=\"float\"", "Keep it secret", "aria-label=\"Copy\""] {
        assert!(page.contains(part), "{part} in {page}");
    }
    live.typed("id=\"a\"", "abxdef");
    assert!(live.key("id=\"a\"", "Enter").contains("No x"));
    for word in Field::<()>::WORDS {
        assert!(Password::<()>::WORDS.contains(word), "{word}");
    }
}

use otttter_components::kit::{Field, Password};

#[test]
fn strength_is_told() {
    let live = Live::new(|| {
        let word = state(String::new());
        div![password!("New", new, onstrength: move |one| word.set(one)), p!["it is ", word]]
    });
    assert!(live.typed(MAIN, "password").contains("it is very weak"));
    assert!(live.typed(MAIN, "vK8#qT2!mZx9wB").contains("it is strong"));
}

macro_rules! ten {
    () => {
        div![
            password!("A", meter, checklist), password!("B", vault, meter: "ring"), password!("C", generator, confirm), password!("D", reveal: "hold", effect: "blur"), password!("E", pin, max: 6),
            password!("F", passkey: move |_| {}, forgot: "/f"), password!("G", tries: 3), password!("H", locked: 9), password!("I", cipher, loading), password!("J", checklist: "panel", copy_for: 20),
        ]
    };
}

#[test]
fn forty_rich_passwords_fit_on_one_page() {
    let draw = || otttter_reactivity::Scope::new().render(|| div![ten!(), ten!(), ten!(), ten!()].to_string());
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(draw).unwrap().join().unwrap();
    assert_eq!(page.matches(" data-pw=").count(), 40);
}
