#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::auth::read::{code, company, dial, inbox, mail, phone, typo};
use otttter_components::kit::auth::{sender, Auth, Deed, Kit, Land, News, Pulse, Slot};
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::AuthCard;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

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
    sent: Rc<RefCell<Vec<Auth>>>,
}

impl Hand {
    fn new(words: &[&'static str], at: &str, set: impl FnOnce(&mut AuthCard<()>)) -> Hand {
        let mut p = AuthCard::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, AuthCard::<()>::WORDS));
        set(&mut p);
        let sent: Rc<RefCell<Vec<Auth>>> = Rc::default();
        let heard = Rc::clone(&sent);
        p.look.id = Some("a".into());
        p.submit = Some(sender(move |auth: Auth| heard.borrow_mut().push(auth)));
        p.now = Some(p.page(at));
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), sent }
    }

    fn act(&mut self, deed: Deed, press: &Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &String::new(), &Act::Auth(deed), press);
        for call in std::mem::take(&mut deeds.calls) {
            call();
        }
        deeds
    }

    fn write(&mut self, slot: Slot, text: &str) -> Deeds<String> {
        self.act(Deed::Type(slot), &Press { value: text.into(), ..Press::default() })
    }

    fn press(&mut self, deed: Deed) -> Deeds<String> {
        self.act(deed, &Press::default())
    }

    fn last(&self) -> Auth {
        self.sent.borrow().last().cloned().unwrap()
    }

    fn count(&self) -> usize {
        self.sent.borrow().len()
    }
}

#[test]
fn an_email_is_read_with_a_clear_reason() {
    for good in ["ada@example.com", " ada.l+x@mail.example.co.uk ", "a@b.io", "ünï@exämple.de"] {
        assert_eq!(mail(good), None, "{good}");
    }
    for (bad, why) in [("ada", "Add the @"), ("ada@", "not finished"), ("ada@example", "not finished"), ("ada@example.", "not finished"), ("ada@.com", "not finished"), ("ada@ex..com", "not finished"), ("@example.com", "before the @"), ("a@b@c.com", "only one @"), ("ada l@example.com", "no spaces"), ("ada@example.c", "not finished"), ("ada@1.2.3.4", "not finished")] {
        assert!(mail(bad).unwrap_or_default().contains(why), "{bad}: {:?}", mail(bad));
    }
}

#[test]
fn a_slip_in_a_known_place_is_found_and_real_places_are_left_alone() {
    for (wrong, right) in [("ada@gmial.com", "ada@gmail.com"), ("ada@gmail.co", "ada@gmail.com"), ("ada@gamil.com", "ada@gmail.com"), ("ada@hotmial.com", "ada@hotmail.com"), ("ada@outlok.con", "ada@outlook.com"), ("ada@example.con", "ada@example.com"), ("ada@acme.ogr", "ada@acme.org"), ("ada@yaho.com", "ada@yahoo.com")] {
        assert_eq!(typo(wrong).as_deref(), Some(right), "{wrong}");
    }
    for fine in ["ada@gmail.com", "ada@mail.com", "ada@email.com", "ada@yahoo.co.jp", "ada@protonmail.ch", "ada@hotmail.fr", "ada@outlook.de", "ada@acme.io", "ada", "ada@", "@gmial.com", "ada@olive.com", "ada@yahoo.de"] {
        assert_eq!(typo(fine), None, "{fine}");
    }
}

#[test]
fn phones_codes_companies_and_inboxes() {
    assert_eq!(dial(Some("+44"), "07700 900 123"), "+447700900123");
    assert_eq!(dial(Some("+44"), "+1 555 0100 999"), "+15550100999");
    assert_eq!(dial(Some("+44 UK"), "0049 30 1234"), "+49301234");
    assert_eq!(dial(None, "555-010"), "555010");
    assert_eq!(dial(Some("+44"), ""), "");
    assert_eq!(phone(None, "555 010 9999"), None);
    assert!(phone(None, "555").unwrap().contains("short"));
    assert!(phone(None, "5550109999555010999").unwrap().contains("long"));
    assert!(phone(None, "call me").unwrap().contains("digits"));
    assert_eq!(code("", "123 456", 6), "123456");
    assert_eq!(code("", "Your code is 481920, valid 10 minutes", 6), "481920");
    assert_eq!(code("123456", "1234567", 6), "7");
    assert_eq!(code("12", "12a", 6), "12");
    let list = [("acme.com", "Acme"), ("beta.io", "")].into();
    assert_eq!(company(Some(&list), "ada@ACME.com"), Some(("acme.com".into(), "Acme".into())));
    assert_eq!(company(Some(&list), "ada@eu.beta.io"), Some(("beta.io".into(), "Beta".into())));
    assert_eq!(company(Some(&list), "ada@notacme.com"), None);
    assert_eq!(company(None, "ada@acme.com"), None);
    assert_eq!(inbox("ada@example.com"), None);
    assert_eq!(inbox("x@Gmail.com").map(|(name, _)| name), Some("Gmail"));
}

#[test]
fn a_password_never_shows_in_debug_text() {
    let auth = Auth { password: "correct horse".into(), code: "123456".into(), email: "ada@example.com".into(), ..Auth::default() };
    let text = format!("{auth:?}");
    assert!(text.contains("ada@example.com") && !text.contains("horse") && !text.contains("123456"), "{text}");
    let mut hand = Hand::new(&[], "login", |_| {});
    hand.write(Slot::Password, "correct horse");
    assert!(!format!("{:?}", hand.mind).contains("horse"));
}

#[test]
fn sign_in_checks_first_and_sends_once() {
    let mut hand = Hand::new(&[], "login", |_| {});
    let deeds = hand.press(Deed::Submit);
    assert_eq!(deeds.focus.as_deref(), Some("a-email"));
    assert_eq!(hand.count(), 0);
    assert_eq!(hand.kit.shows(&hand.mind.auth, Slot::Email).as_deref(), Some("Write your email"));
    hand.write(Slot::Email, " ada@example.com ");
    assert_eq!(hand.kit.shows(&hand.mind.auth, Slot::Email), None);
    assert_eq!(hand.press(Deed::Submit).focus.as_deref(), Some("a-password"));
    hand.write(Slot::Password, " my pass ");
    hand.act(Deed::Remember, &Press { checked: true, ..Press::default() });
    let deeds = hand.press(Deed::Submit);
    assert_eq!((deeds.focus, deeds.value), (None, None));
    let auth = hand.last();
    assert_eq!((auth.screen.as_str(), auth.way.as_str(), auth.email.as_str(), auth.password.as_str(), auth.remember), ("login", "password", "ada@example.com", " my pass ", true));
    assert_eq!(hand.count(), 1);
}

#[test]
fn a_busy_or_locked_card_sends_nothing() {
    let mut hand = Hand::new(&[], "login", |p| p.loading = Some(true));
    hand.write(Slot::Email, "ada@example.com");
    hand.write(Slot::Password, "secret words");
    hand.press(Deed::Submit);
    hand.press(Deed::Way("google".into()));
    assert_eq!(hand.count(), 0);
    assert!(hand.press(Deed::Go("signup")).value.is_none());
    let mut hand = Hand::new(&[], "login", |p| p.tries = Some(0.into()));
    hand.write(Slot::Email, "ada@example.com");
    hand.write(Slot::Password, "secret words");
    hand.press(Deed::Submit);
    assert_eq!(hand.count(), 0);
    assert_eq!(hand.press(Deed::Go("forgot")).value.as_deref(), Some("forgot"));
    let hand = Hand::new(&[], "login", |p| p.pulse = Some(Pulse { free: 61_000.0, ..Pulse::default() }));
    assert_eq!(hand.kit.message(&hand.mind.auth), Some(("lock", "Too many tries. Try again in 1:01.".into())));
}

#[test]
fn a_password_typed_on_one_screen_is_not_sent_from_another() {
    let mut hand = Hand::new(&[], "login", |_| {});
    hand.write(Slot::Password, "secret words");
    let mind = std::mem::take(&mut hand.mind);
    let mut next = Hand::new(&[], "password", |_| {});
    next.mind = mind;
    next.press(Deed::Submit);
    assert_eq!(next.count(), 0);
    next.write(Slot::Password, "other words");
    next.press(Deed::Submit);
    assert_eq!(next.last().password, "other words");
}

#[test]
fn the_email_comes_first_when_asked() {
    let mut hand = Hand::new(&["email_first"], "login", |p| p.with = Some(["password", "magic"].into()));
    hand.write(Slot::Email, "ada@example.com");
    hand.press(Deed::Submit);
    assert_eq!((hand.last().way.as_str(), hand.last().after()), ("email", Some("password")));
}

#[test]
fn a_company_email_turns_the_button_into_company_sign_in() {
    let mut hand = Hand::new(&[], "login", |p| p.sso = Some(["acme.com"].into()));
    hand.write(Slot::Email, "ada@acme.com");
    assert_eq!(hand.kit.main(&hand.mind.auth), "sso");
    hand.press(Deed::Submit);
    assert_eq!((hand.last().way.as_str(), hand.last().org.as_str()), ("sso", "acme.com"));
    hand.write(Slot::Email, "ada@example.com");
    assert_eq!(hand.kit.main(&hand.mind.auth), "password");
    let mut hand = Hand::new(&[], "sso", |p| p.sso = Some(["acme.com"].into()));
    hand.write(Slot::Email, "ada@example.com");
    hand.press(Deed::Submit);
    assert_eq!(hand.count(), 0);
    assert!(hand.kit.shows(&hand.mind.auth, Slot::Email).unwrap().contains("example.com is not set up"));
}

#[test]
fn other_ways_go_at_once_when_the_email_is_known() {
    let mut hand = Hand::new(&[], "login", |p| p.with = Some(["password", "magic", "passkey", "phone", "code"].into()));
    assert_eq!(hand.press(Deed::Way("magic".into())).value.as_deref(), Some("magic"));
    assert_eq!(hand.press(Deed::Way("code".into())).value.as_deref(), Some("mail"));
    assert_eq!(hand.press(Deed::Way("phone".into())).value.as_deref(), Some("phone"));
    hand.press(Deed::Way("passkey".into()));
    assert_eq!(hand.last().way, "passkey");
    hand.write(Slot::Email, "ada@example.com");
    hand.press(Deed::Way("magic".into()));
    assert_eq!((hand.last().way.as_str(), hand.last().after()), ("magic", Some("sent")));
    hand.press(Deed::Way("code".into()));
    assert_eq!(hand.last().after(), Some("code"));
    assert_eq!(hand.kit.save(&hand.mind, &String::new()), "code\n");
}

#[test]
fn a_full_code_sends_itself_and_a_new_one_replaces_it() {
    let mut hand = Hand::new(&[], "code", |_| {});
    hand.write(Slot::Code, "12345");
    assert_eq!(hand.count(), 0);
    hand.write(Slot::Code, "123456");
    assert_eq!((hand.count(), hand.last().code.as_str()), (1, "123456"));
    hand.write(Slot::Code, "123456");
    assert_eq!(hand.count(), 1);
    let deeds = hand.write(Slot::Code, "1234569");
    assert_eq!(hand.mind.auth.code, "1234569");
    let (wait, act) = deeds.later.into_iter().next().unwrap();
    assert_eq!((wait, act.clone()), (0, Act::Auth(Deed::Tidy("9".into()))));
    let Act::Auth(tidy) = act else { unreachable!() };
    hand.press(tidy);
    assert_eq!(hand.mind.auth.code, "9");
    hand.write(Slot::Code, "Your code: 654 321");
    assert_eq!((hand.count(), hand.last().code.as_str()), (2, "654321"));
}

#[test]
fn sign_up_checks_every_box_in_order() {
    let mut hand = Hand::new(&["confirm", "invited"], "signup", |p| p.extra = Some(["Company"].into()));
    assert_eq!(hand.kit.slots("password"), [Slot::Name, Slot::Email, Slot::Extra(0), Slot::Password, Slot::Again, Slot::Invite]);
    assert_eq!(hand.press(Deed::Submit).focus.as_deref(), Some("a-name"));
    hand.write(Slot::Name, "Ada Lovelace");
    hand.write(Slot::Email, "ada@example.com");
    hand.write(Slot::Extra(0), "Engines Ltd");
    hand.write(Slot::Password, "short");
    assert_eq!(hand.press(Deed::Submit).focus.as_deref(), Some("a-password"));
    assert_eq!(hand.kit.shows(&hand.mind.auth, Slot::Password).as_deref(), Some("At least 8 characters"));
    hand.write(Slot::Password, "quiet river lamp");
    hand.write(Slot::Again, "quiet river lamb");
    assert_eq!(hand.press(Deed::Submit).focus.as_deref(), Some("a-again"));
    hand.write(Slot::Again, "quiet river lamp");
    assert_eq!(hand.press(Deed::Submit).focus.as_deref(), Some("a-invite"));
    hand.write(Slot::Invite, "OTTER");
    hand.press(Deed::Submit);
    assert_eq!((hand.last().get("Company"), hand.last().get("Role"), hand.last().invite.as_str()), ("Engines Ltd", "", "OTTER"));
}

#[test]
fn an_error_from_the_app_goes_away_while_typing_and_comes_back_after_sending() {
    let mut hand = Hand::new(&[], "login", |p| {
        p.error = Some("Wrong password".into());
        p.tries = Some(2.into());
        p.wrong = Some([("email", "This account is closed")].into());
    });
    assert_eq!(hand.kit.message(&hand.mind.auth), Some(("bad", "Wrong password. 2 tries left.".into())));
    assert_eq!(hand.kit.shows(&hand.mind.auth, Slot::Email).as_deref(), Some("This account is closed"));
    hand.write(Slot::Email, "ada@example.com");
    assert_eq!(hand.kit.message(&hand.mind.auth), Some(("warn", "2 tries left".into())));
    assert_eq!(hand.kit.shows(&hand.mind.auth, Slot::Email), None);
    hand.write(Slot::Password, "secret words");
    hand.press(Deed::Submit);
    assert_eq!(hand.kit.message(&hand.mind.auth).map(|(tone, _)| tone), Some("bad"));
}

#[test]
fn saved_accounts_can_be_picked_and_removed() {
    let gone: Rc<RefCell<Vec<String>>> = Rc::default();
    let heard = Rc::clone(&gone);
    let mut hand = Hand::new(&[], "", |p| {
        p.accounts = Some([("ada@example.com", "Ada Lovelace"), ("bob@example.com", "Bob")].into());
        p.forget = Some(otttter_components::kit::entry::teller(move |email| heard.borrow_mut().push(email)));
    });
    assert_eq!(hand.press(Deed::Account(1)).value.as_deref(), Some("password"));
    assert_eq!(hand.mind.auth.email.as_deref(), Some("bob@example.com"));
    assert_eq!(hand.press(Deed::Forget(0)).value, None);
    assert_eq!(hand.press(Deed::Forget(1)).value.as_deref(), Some("login"));
    assert_eq!(*gone.borrow(), ["ada@example.com", "bob@example.com"]);
}

#[test]
fn caps_lock_is_noticed() {
    let mut hand = Hand::new(&[], "login", |_| {});
    hand.act(Deed::Keys, &Press { key: "A".into(), ..Press::default() });
    assert!(hand.mind.auth.caps);
    hand.press(Deed::Leave(Slot::Password));
    assert!(!hand.mind.auth.caps);
}

#[test]
fn only_the_way_is_kept_in_the_browser_unless_the_email_is_asked_for() {
    for (words, saved) in [(&[][..], "password\n"), (&["remember_email"][..], "password\nada@example.com")] {
        let mut hand = Hand::new(words, "login", |_| {});
        hand.write(Slot::Email, "ada@example.com");
        hand.write(Slot::Password, "secret words");
        assert_eq!(hand.kit.save(&hand.mind, &String::new()), "");
        hand.press(Deed::Submit);
        assert_eq!(hand.kit.save(&hand.mind, &String::new()), saved);
    }
    let hand = Hand::new(&["remember_email"], "login", |_| {});
    let mut mind = Mind::default();
    assert_eq!(hand.kit.load(&mut mind, "google\nada@example.com"), "login");
    assert_eq!((mind.auth.badge.as_str(), mind.auth.email.as_deref()), ("google", Some("ada@example.com")));
}

fn news(page: &str, turn: u32, busy: bool, error: Option<&str>) -> News {
    News { page: page.into(), turn, busy, error: error.map(Into::into), wait: 0, resend: 30 }
}

#[test]
fn the_next_screen_waits_for_the_app() {
    let auth = Auth { screen: "forgot".into(), way: "forgot".into(), ..Auth::default() };
    let (pulse, go, land) = Pulse::new("forgot").hear(&news("forgot", 0, false, None), 0.0);
    assert_eq!((go, land), (None, None));
    let sent = pulse.sent(&auth, None, 30, 0.0);
    assert_eq!(sent.next.as_deref(), Some("sent"));
    assert_eq!(sent.hear(&news("forgot", 1, false, None), 0.0).1.as_deref(), Some("sent"));
    let (busy, go, _) = sent.hear(&news("forgot", 1, true, None), 0.0);
    assert_eq!(go, None);
    assert_eq!(busy.hear(&news("forgot", 1, false, None), 0.0).1.as_deref(), Some("sent"));
    let (hurt, go, land) = busy.hear(&news("forgot", 1, false, Some("Down")), 0.0);
    assert_eq!((go, land, hurt.jolts, hurt.next.clone()), (None, Some(Land::Error), 1, None));
    assert_eq!(hurt.hear(&news("forgot", 1, false, None), 0.0).1, None);
    assert_eq!(pulse.sent(&auth, Some("done".into()), 30, 0.0).next.as_deref(), Some("done"));
}

#[test]
fn the_same_error_shakes_again_after_another_try() {
    let (pulse, ..) = Pulse::new("login").hear(&news("login", 0, false, None), 0.0);
    let (pulse, _, land) = pulse.hear(&news("login", 0, false, Some("No")), 0.0);
    assert_eq!((pulse.jolts, land), (1, Some(Land::Error)));
    let (pulse, ..) = pulse.hear(&news("login", 1, true, Some("No")), 0.0);
    let (pulse, _, land) = pulse.hear(&news("login", 1, false, Some("No")), 0.0);
    assert_eq!((pulse.jolts, land), (2, Some(Land::Error)));
}

#[test]
fn clocks_run_from_the_moment_a_code_goes_out() {
    let (pulse, ..) = Pulse::new("login").hear(&news("login", 0, false, None), 1000.0);
    assert_eq!((pulse.again(), pulse.beat()), (0, None));
    let (pulse, _, land) = pulse.hear(&news("code", 0, false, None), 5000.0);
    assert_eq!((pulse.again(), pulse.beat(), land), (30, Some(1000), Some(Land::Page)));
    let later = Pulse { now: 34_600.0, ..pulse.clone() };
    assert_eq!((later.again(), later.beat()), (1, Some(400)));
    let done = Pulse { now: 35_000.0, ..pulse };
    assert_eq!((done.again(), done.beat()), (0, None));
    let (held, ..) = done.hear(&News { wait: 60, ..news("code", 0, false, Some("No")) }, 40_000.0);
    assert_eq!(held.free(), 60);
}

#[test]
fn the_old_simple_form_stays_light() {
    let html = page(|| authcard!("Sign in", class: "max-w-xs", aria-label: "Door", field!("Email", kind: "email"), password!("Password"), social: ["Google"], onsubmit: move || {}));
    assert!(!html.contains("ot-au"), "{html}");
    assert!(html.contains("max-w-xs") && html.contains("<form") && html.contains("Continue with Google"));
    let form = html.split("<form").nth(1).unwrap().split('>').next().unwrap();
    assert!(form.contains("aria-label=\"Door\""), "{form}");
    let html = page(|| authcard!("Sign in", split, class: "max-w-xs", title: "Hello", aria-label: "Door", field!("Email")));
    let form = html.split("<form").nth(1).unwrap().split('>').next().unwrap();
    assert!(form.contains("aria-label=\"Door\"") && !form.contains("novalidate"), "{form}");
}

#[test]
fn every_screen_draws_well() {
    macro_rules! at {
        ($($name:literal)*) => {$({
            let html = page(|| authcard!(app: "Acme", screen: $name, mascot, confirm, invite, remember_me, email: "ada@example.com", with: ["password", "magic", "passkey", "phone", "code", "sso"],
                two: ["app", "text", "key", "backup"], accounts: [("ada@example.com", "Ada Lovelace")], orgs: [("Acme", "12 people")], org_new: "New workspace", terms: span!["I agree"], social: ["Google", "Okta"],
                status: "All good", secured: "Secured by Acme", extra: [("Company", "Acme Ltd")], rules: ["min 8", "digit"]));
            assert!(html.contains(&format!("data-page=\"{}\"", $name)), "{}", $name);
        })*};
    }
    at!("accounts" "login" "password" "magic" "mail" "phone" "sso" "signup" "forgot" "sent" "code" "reset" "org" "app" "text" "key" "backup" "done");
}

#[test]
fn every_layout_and_skin_draws_well() {
    macro_rules! look {
        ($($word:ident)*) => {$({
            page(|| authcard!("Hi", flow, $word, app: "Acme", logo: "A", beam, points: ["One"], quote: "Good", quote_by: "Ada Lovelace", stats: [("9k", "teams")], backdrop: "stars", error: "No", social: ["Google", "GitHub", "Apple"], social_look: "main"));
        })*};
    }
    look!(split cover glass float bento minimal compact drawer plain glow neon aurora clay raised crystal terminal vivid morph flip);
}

#[test]
fn the_right_boxes_can_be_filled_by_a_password_manager() {
    let html = page(|| authcard!("Hi", with: ["password", "passkey"]));
    assert!(html.contains("autocomplete=\"username webauthn\"") && html.contains("autocomplete=\"current-password\""));
    let html = page(|| authcard!("Hi", screen: "signup"));
    assert!(html.contains("autocomplete=\"new-password\"") && html.contains("autocomplete=\"name\""));
    let html = page(|| authcard!("Hi", screen: "code"));
    assert!(html.contains("autocomplete=\"one-time-code\""));
    let html = page(|| authcard!("Hi", screen: "password", email: "ada@example.com"));
    assert!(html.contains("autocomplete=\"username\""));
}

#[test]
fn words_can_be_changed_in_any_language() {
    let html = page(|| authcard!(app: "Acme", texts: [("login.title", "Willkommen bei {app}"), ("email", "E-Mail"), ("login.button", "Anmelden")]));
    assert!(html.contains("Willkommen bei Acme") && html.contains("E-Mail") && html.contains("Anmelden"));
}

#[test]
fn a_lock_stops_a_full_code_but_not_a_new_password() {
    let shut = |p: &mut AuthCard<()>| p.tries = Some(0.into());
    let mut hand = Hand::new(&[], "code", shut);
    hand.write(Slot::Code, "123456");
    assert_eq!((hand.count(), hand.kit.message(&hand.mind.auth).map(|(tone, _)| tone)), (0, Some("lock")));
    let mut hand = Hand::new(&[], "forgot", shut);
    hand.write(Slot::Email, "ada@example.com");
    hand.press(Deed::Submit);
    assert_eq!((hand.count(), hand.kit.message(&hand.mind.auth)), (1, None));
    assert_eq!(Hand::new(&[], "done", shut).kit.message(&Mind::default().auth), None);
    assert!(page(|| authcard!(screen: "code", tries: 0)).contains("Forgot password?"));
}

#[test]
fn a_password_is_forgotten_when_its_screen_is_left() {
    let mut hand = Hand::new(&[], "login", |p| p.pulse = Some(Pulse::new("login")));
    hand.write(Slot::Email, "ada@example.com");
    hand.write(Slot::Password, "secret words");
    let mut later = Hand::new(&[], "login", |p| p.pulse = Some(Pulse { visits: 2, ..Pulse::new("login") }));
    later.mind = hand.mind;
    later.press(Deed::Submit);
    assert_eq!((later.count(), later.kit.shows(&later.mind.auth, Slot::Password).as_deref()), (0, Some("Write your password")));
}

#[test]
fn messages_are_changed_by_their_english_words() {
    let mut hand = Hand::new(&[], "login", |p| p.texts = Some([("Write your email", "E-Mail fehlt"), ("Did you mean", "Meintest du"), ("Show the password", "Passwort zeigen")].into()));
    hand.press(Deed::Submit);
    assert_eq!(hand.kit.shows(&hand.mind.auth, Slot::Email).as_deref(), Some("E-Mail fehlt"));
    let html = page(|| authcard!(social: ["Google"], divider: "Oder", texts: [("Show the password", "Passwort zeigen"), ("Continue with {name}", "Weiter mit {name}")]));
    assert!(html.contains("Passwort zeigen") && html.contains("Weiter mit Google") && !html.contains("Show the password"));
}

#[test]
fn a_night_card_brings_its_own_colors_only_where_it_is_asked() {
    let night = "color-scheme:dark";
    assert!(page(|| authcard!("Hi", neon)).contains(night) && page(|| authcard!("Hi", glass, backdrop: "stars")).contains(night));
    assert!(!page(|| authcard!("Hi", glass)).contains(night) && !page(|| authcard!("Hi")).contains(night));
    assert!(page(|| authcard!("Hi", vivid, social: ["GitHub"])).contains("data-vivid=\"true\""));
}

#[test]
fn callbacks_and_bound_screens_compile() {
    let html = page(|| {
        let screen = state(String::from("code"));
        let error: State<Option<String>> = state(None);
        let busy = state(false);
        div![
            authcard!("One", bind: screen, loading: busy.get(), error: error.get(), submit: move |auth: Auth| if auth.screen == "code" { Some("done") } else { None }, change: move |_| {}, onsubmit: move || {}),
            authcard!("Two", flow, submit: move |_| busy.set(true), field!("Team", name: "team")),
        ]
    });
    assert!(html.contains("data-page=\"code\"") && html.contains("name=\"team\""));
}
