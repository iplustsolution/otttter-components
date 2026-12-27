#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::dot::Since;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::strip::live::Kit;
use otttter_components::kit::strip::paint::colors;
use otttter_components::kit::strip::{count, lay, Banner, BannerLines, CookieChoice, Deed, Mood, Pulse, RateScale, Seat, Uses};
use otttter_components::kit::tick::{Act, Press, Slots};
use otttter_components::{banner, bannerline, banners, btn, cookiegroup, icons, Color, Num, Variant};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["CALM", "SHUT", "ROLL", "SINK", "SPRING", "OUT", "NOISE", "STAR", "WAVE", "NaN"] {
            assert!(!css.contains(token), "{token}: {css}");
        }
    }
    page
}

fn sheets(page: &str) -> usize {
    page.matches("<style>").count()
}

fn kit(set: impl FnOnce(&mut Banner<()>)) -> Kit {
    let mut p: Banner<()> = Banner::default();
    set(&mut p);
    Kit::new(p, "b").0
}

fn seat(picks: &[&str]) -> Seat {
    Seat { open: true, picks: picks.iter().map(|one| one.to_string()).collect() }
}

fn press(key: &str) -> Press {
    Press { key: key.into(), ..Press::default() }
}

fn told<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone) {
    let all: Rc<RefCell<Vec<T>>> = Rc::default();
    let mine = Rc::clone(&all);
    (all, move |one| mine.borrow_mut().push(one))
}

#[test]
fn every_old_use_still_works() {
    let old = page(|| {
        let open = state(true);
        div![
            banner!("Version 2 is out", label: "New", href: "/blog", link: "Read the post"),
            banner!("Maintenance tonight at 2am", warning, soft, open: open),
            banner!("We use cookies", bottom, icon: icons::cookie(), action: btn!("Accept", sm)),
            banner!("Free shipping this week", gradient, sticky, close, name: "Offer"),
            banner!("Black Friday", class: "bg-black text-amber-300", text_class: "uppercase tracking-widest", close_class: "text-red-500", close),
            banner!({ format!("{} off", 40) }, color: "violet", size: "lg", radius: "lg", look: "outline", id: "sale"),
            banner!("Sticky low", sticky, bottom, success, "data-test": "yes"),
        ]
    });
    for piece in ["Version 2 is out", "Read the post", "href=\"/blog\"", "role=\"region\"", "aria-label=\"Announcement\"", "aria-label=\"Offer\"", "bg-black text-amber-300", "uppercase tracking-widest", "40% off", "id=\"sale\"", "data-test=\"yes\"", "sticky bottom-0 z-40", "fixed inset-x-0 bottom-0 z-50", "data-bn-x"] {
        assert!(old.contains(&piece.replace("40% off", "40 off")), "{piece}\n{old}");
    }
    assert!(!old.contains("bg-orange-700 text-white bg-black"));
}

#[test]
fn a_plain_banner_stays_small() {
    let plain = page(|| banner!("Version 2 is out", label: "New", href: "/blog", link: "Read the post"));
    assert_eq!(sheets(&plain), 0, "{plain}");
    assert!(!plain.contains("data-ot-on") && !plain.contains("style="), "{plain}");
    assert!(plain.len() < 2700, "{} {plain}", plain.len());
    let bare = page(|| banner!("Hello"));
    assert!(bare.len() < 1100, "{} {bare}", bare.len());
}

#[test]
fn everything_can_be_drawn() {
    let all = page(|| {
        let open = state(true);
        let grown = state(false);
        let at = state(0usize);
        let picks = state(Vec::<String>::new());
        div![
            banner!(kind: "incident"),
            banner!(kind: "update"),
            banner!(kind: "offline"),
            banner!("Sale", until: "2099-01-01 00:00", after: "Over", clock: "flip", kind: "sale", remember: "sale"),
            banner!("Sale", until: 4_070_908_800_000f64, clock: "boxes", gone),
            banner!(items: ["One", "Two", "Three"], arrows, every: 4, bind: at),
            banner!(items: [bannerline("One").label("New").href("/a"), bannerline("Two").icon(icons::star())], nodots),
            banner!(items: [("One", "/one"), ("Two", "/two")], marquee, close),
            banner!("Short on phones", short: "Short", start, close),
            banner!(cookies: [cookiegroup("Needed").always(), cookiegroup("Statistics").text("Counts visits.")], again: "Cookies", bind: picks, onchoose: |choice| { let _ = choice.has("Statistics"); }),
            banner!("Code", code: "SPRING24", success),
            banner!("Join us", field: "you@example.com", kind: "newsletter", onsend: |mail| { let _ = mail.len(); }),
            banner!("How was it?", rate: "faces", onrate: |_| {}),
            banner!("How likely?", rate: "0-10", ends: ["Never", "Always"], card, close),
            banner!("Shipping", value: 32, max: 50, kind: "shipping"),
            banner!("Live now", island, kind: "live", title: "Launch day", short: "Launch", cta: "Watch", cta_href: "/live", bind: grown),
            banner!("Folded", fold, mini: "Offer", close),
            banner!("Hides", sticky, hides),
            banner!(offline),
            banner!("App", kind: "app", image: "/examples/box/box.avif", rating: 4.8, count: 1284, count_text: "ratings", cta_href: "/app", title: "Box"),
            banner!("Card", card, title: "Card", cta: "Yes", cta2: "No", onaction: || {}, onsecond: || {}, close, onclose: || {}),
            banner!("Corner", corner, left, open: open, photo: "/art/one.avif"),
            banner!("Side", side, href: "/feedback"),
            banner!("Tab", tab),
            banner!("Staging", notch, kind: "staging"),
            div![class: "relative", banner!("Beta", ribbon, violet)],
            banner!("Inline", inline, soft, more: p!["More"], more_text: "Why?"),
            banner!("Float", float, time: 8, close),
            banner!("Resend", kind: "email", wait: 30, onaction: || {}),
            banner!("Art", art: "mesh", moving, noise, shine, beam, confetti, violet),
            banner!("Own", color: "#7c3aed", colors: ["#f97316", "#ec4899"], art: "mesh"),
            banner!("Under", sticky, under: 64),
            banners!(sticky, banner!("One"), banner!("Two", close)),
        ]
    });
    assert!(all.contains("role=\"timer\"") && all.contains("role=\"switch\"") && all.contains("inert"), "{all}");
}

#[test]
fn skins_and_looks_draw_in_every_place() {
    let places = ["", "sticky", "over", "bottom", "float", "island", "card", "corner", "side", "tab", "notch", "ribbon", "inline"];
    for skin in ["", "aurora", "neon", "clay", "crystal", "holo", "terminal", "paper", "metal"] {
        for place in places {
            for extra in ["", "low", "asks", "folds"] {
                let kit = kit(|p| {
                    p.look.words.extend([skin, place, "close", if extra == "low" { "bottom" } else { "" }, if extra == "folds" { "fold" } else { "" }]);
                    p.text = Some("Body".into());
                    p.title = Some("Title".into());
                    p.kind = Some("live".into());
                    p.cta = Some("Go".into());
                    if extra == "asks" {
                        p.field = Some("you@example.com".into());
                        p.rate = Some(RateScale::from("0-10"));
                    }
                });
                assert_eq!(kit.skin.unwrap_or(""), skin);
                assert_eq!(html(&kit, &Mood::default(), &seat(&[]), Vec::new()).contains(&format!("data-bn-skin=\"{skin}\"")), !skin.is_empty(), "{skin} {place}");
                for mood in [Mood::default(), Mood { small: true, wrong: true, ..Mood::default() }] {
                    let drawn = html(&kit, &mood, &seat(&[]), Vec::new());
                    let problems = rules::problems(&Page::parse(&drawn));
                    assert!(problems.is_empty(), "{skin} {place} {extra}\n{}\n{drawn}", problems.join("\n"));
                    assert!(drawn.contains("Body") || drawn.contains("Title"), "{skin} {place}");
                }
            }
        }
    }
}

#[test]
fn many_live_together_and_come_and_go() {
    let many = page(|| {
        let shown = state(true);
        div![
            (0..200).map(|at| banner!({ format!("Message {at}") }, close, kind: "info", id: format!("many-{at}"))).collect::<Vec<Node>>(),
            if shown.get() { banner!("Here", open: shown, time: 5) } else { banner!("There", inline, close) },
        ]
    });
    assert_eq!(many.matches("role=\"region\"").count(), 201);
    assert!(many.len() < 201 * 6200, "{}", many.len());
}

#[test]
fn the_bar_of_a_site_is_moved_only_when_its_name_is_safe() {
    let sheet = |name: &str, words: &[&'static str]| {
        let kit = kit(|p| {
            p.look.words.extend(words);
            p.above = Some(name.into());
            p.text = Some("Body".into());
        });
        html(&kit, &Mood::default(), &seat(&[]), Vec::new())
    };
    for good in ["nav", "#nav", " site_nav-2 "] {
        assert!(sheet(good, &[]).contains("animation-range:exit 0% exit 100%"), "{good}");
    }
    for bad in ["", "2nav", "a b", "a}b", "a;b", "</style>", "a.b", "nav,html"] {
        assert!(!sheet(bad, &[]).contains("anchor-size("), "{bad}");
    }
    assert!(!sheet("nav", &["bottom"]).contains("anchor-size("));
    assert!(!sheet("nav", &["float"]).contains("anchor-size("));
    assert!(sheet("nav", &["sticky", "hides"]).contains(":root:has([data-bn-away]) #nav{top:0}"));
}

#[test]
fn only_what_can_appear_later_is_said_aloud() {
    let still = page(|| div![banner!(kind: "incident"), banner!("Hello", close)]);
    assert!(!still.contains("role=\"alert\"") && !still.contains("role=\"status\""), "{still}");
    let later = page(|| {
        let shown = state(false);
        div![banner!(kind: "incident", open: shown), banner!("Saved", card, open: shown)]
    });
    assert_eq!((later.matches("role=\"alert\"").count(), later.matches("role=\"status\"").count()), (1, 1), "{later}");
}

#[test]
fn closing_leads_to_the_button_that_opens_again() {
    let kit = kit(|p| {
        p.look.words.push("close");
        p.again = Some("Offer".into());
    });
    let mut mood = Mood::default();
    let mut go = |deed: Deed, open: bool| {
        let deeds = kit.perform(&mut mood, &Seat { open, picks: Vec::new() }, &deed, &press(""));
        (deeds.value.map(|seat| seat.open), deeds.focus)
    };
    assert_eq!(go(Deed::Close, true), (Some(false), Some("b-again".into())));
    assert_eq!(go(Deed::Shut, true), (Some(false), None));
    assert_eq!(go(Deed::Close, false), (None, None));
    assert_eq!(go(Deed::Again, false), (Some(true), Some("b-root".into())));
}

#[test]
fn the_server_counts_from_its_own_clock() {
    let here = |_: f64| String::from("1970-01-01 00:00:00");
    let today = 1_798_322_400_000.0;
    let at = |when: Since, behind: f64| count::settled(&when, &here, behind);
    assert_eq!(at(Since::from(34_287_000.0), today), Some(today + 34_287_000.0));
    assert_eq!(at(Since::from(-60_000.0), today), Some(today - 60_000.0));
    assert_eq!(at(Since::from(1_798_400_000i64), today), Some(1_798_400_000_000.0));
    assert_eq!(at(Since::from(today + 5000.0), today), Some(today + 5000.0));
    assert_eq!(at(Since::from(today + 5000.0), 0.0), Some(today + 5000.0));
    assert_eq!(at(Since::from("1970-01-02T02:00:00Z"), today), Some(93_600_000.0));
    let html = page(|| banner!("Sale", until: 34_287_000.0));
    assert!(html.contains("Time left: 9 hours, 31 minutes"), "{html}");
}

#[test]
fn a_countdown_is_exact() {
    let here = |ms: f64| {
        let all = (ms / 1000.0) as i64 + 7200;
        let (days, rest) = (all.div_euclid(86_400), all.rem_euclid(86_400));
        format!("1970-01-{:02} {:02}:{:02}:{:02}", days + 1, rest / 3600, rest / 60 % 60, rest % 60)
    };
    assert_eq!(count::moment(&Since::from("1970-01-02 02:00"), &here), Some(86_400_000.0));
    assert_eq!(count::moment(&Since::from("1970-01-02T02:00:00Z"), &here), Some(93_600_000.0));
    assert_eq!(count::moment(&Since::from("nonsense"), &here), None);
    assert_eq!([count::seconds(5000.0), count::seconds(4999.0), count::seconds(1.0), count::seconds(0.0), count::seconds(-5.0)], [5, 5, 1, 0, 0]);
    assert_eq!([count::wake(5000.0), count::wake(4250.0), count::wake(0.4), count::wake(0.0)], [Some(1000), Some(250), Some(1), None]);
    assert_eq!(count::parts(200_109), [2, 7, 35, 9]);
    assert_eq!(count::said(200_109, &|word| word.into()), "Time left: 2 days, 7 hours, 35 minutes");
    assert_eq!(count::said(61, &|word| word.into()), "Time left: 1 minute");
    assert_eq!(count::brief(29), "0:29");
}

#[test]
fn a_window_opens_and_ends() {
    let pulse = |now: f64| Pulse { now, start: Some(10_000.0), end: Some(20_000.0), ..Pulse::default() };
    assert!(pulse(9_999.0).early() && !pulse(10_000.0).early());
    assert!(pulse(20_000.0).over() && !pulse(19_999.0).over());
    assert_eq!([pulse(4_000.0).wake(), pulse(10_000.0).wake(), pulse(19_250.0).wake(), pulse(20_000.0).wake()], [Some(6000), Some(1000), Some(750), None]);
    let gone = |word: bool, now: f64| {
        kit(|p| {
            if word {
                p.look.words.push("gone");
            }
            p.pulse = Some(Pulse { net: Default::default(), ..pulse(now) });
        })
        .shows(&seat(&[]))
    };
    assert_eq!([gone(true, 5_000.0), gone(true, 15_000.0), gone(true, 20_000.0), gone(false, 20_000.0)], [false, true, false, true]);
}

#[test]
fn messages_take_turns() {
    let (all, tell) = told::<usize>();
    let kit = kit(|p| {
        p.items = Some(BannerLines::from(["One", "Two", "Three"]));
        p.onturn = Some(otttter_components::kit::strip::turner(tell.clone()));
    });
    let mut mood = Mood::default();
    let go = |mood: &mut Mood, at: &str, deed: Deed, press: Press| {
        let deeds = kit.perform(mood, &seat(&[at]), &deed, &press);
        for call in deeds.calls {
            call();
        }
        deeds.value.map(|seat| seat.picks.join(""))
    };
    assert_eq!(go(&mut mood, "0", Deed::Next, press("")), Some("1".into()));
    assert_eq!((mood.way, mood.from), (1, 0));
    assert_eq!(go(&mut mood, "2", Deed::Next, press("")), Some("0".into()));
    assert_eq!(go(&mut mood, "0", Deed::Back, press("")), Some("2".into()));
    assert_eq!(mood.way, -1);
    assert_eq!(go(&mut mood, "1", Deed::Turn(1), press("")), None);
    assert_eq!(go(&mut mood, "1", Deed::Key, press("ArrowRight")), Some("2".into()));
    go(&mut mood, "0", Deed::Hold, Press { page: (200.0, 10.0), ..Press::default() });
    assert_eq!(go(&mut mood, "0", Deed::Lift, Press { page: (120.0, 10.0), ..Press::default() }), Some("1".into()));
    go(&mut mood, "0", Deed::Hold, Press { page: (200.0, 10.0), ..Press::default() });
    assert_eq!(go(&mut mood, "0", Deed::Lift, Press { page: (190.0, 10.0), ..Press::default() }), None);
    assert_eq!(*all.borrow(), [1, 0, 2, 2, 1]);
}

#[test]
fn cookie_choices_are_honest() {
    let uses = || Uses::from([cookiegroup("Needed").always(), cookiegroup("Statistics"), cookiegroup("Ads")]);
    let (all, tell) = told::<CookieChoice>();
    let (kept, keep) = told::<String>();
    let kit = kit(|p| {
        p.cookies = Some(uses());
        p.again = Some("Cookies".into());
        p.onchoose = Some(otttter_components::kit::strip::chooser(tell.clone()));
        p.pulse = Some(Pulse { save: Some(Rc::new(keep.clone())), clock: Some(Rc::new(|| 1000.0)), ..Pulse::default() });
    });
    let mut mood = Mood::default();
    let mut go = |deed: Deed, picks: &[&str]| {
        let deeds = kit.perform(&mut mood, &seat(picks), &deed, &press(""));
        for call in deeds.calls {
            call();
        }
        (deeds.value, deeds.focus)
    };
    let (value, focus) = go(Deed::Reject, &[]);
    assert_eq!(value, Some(Seat { open: false, picks: vec!["Needed".into()] }));
    assert_eq!(focus.as_deref(), Some("b-again"));
    let (value, _) = go(Deed::Accept, &[]);
    assert_eq!(value.map(|seat| seat.picks), Some(vec!["Needed".into(), "Statistics".into(), "Ads".into()]));
    go(Deed::More, &["Needed"]);
    go(Deed::Flip("Ads".into()), &["Needed"]);
    let (value, _) = go(Deed::Save, &["Needed"]);
    assert_eq!(value.map(|seat| seat.picks), Some(vec!["Needed".into(), "Ads".into()]));
    let all = all.borrow();
    assert_eq!((all[0].accepted.len(), all[0].refused.len()), (1, 2));
    assert!(all[1].all() && all[2].has("Ads") && !all[2].has("Statistics"));
    let kept = kept.borrow();
    let memory = &kit.memory;
    let found = memory.read(Some(&kept[2]), 2000.0);
    assert!(found.closed);
    assert_eq!(found.picks, Some(vec!["Needed".to_string(), "Ads".into()]));
    let days = 86_400_000.0;
    assert!(memory.read(Some(&kept[2]), 179.0 * days).closed && !memory.read(Some(&kept[2]), 181.0 * days).closed);
    let more = Kit::new(Banner::<()> { cookies: Some(Uses::from(["Needed", "Statistics", "Ads", "Video"])), ..Banner::default() }, "c").0;
    assert!(!more.memory.read(Some(&kept[2]), 2000.0).closed);
}

#[test]
fn a_closed_message_stays_closed_until_its_words_change() {
    let made = |text: &str, version: Option<&str>| {
        kit(|p| {
            p.remember = Some("news".into());
            p.text = Some(text.into());
            p.version = version.map(Into::into);
        })
    };
    let first = made("Version 2 is out", None);
    let kept = first.memory.write(5.0, &[]);
    assert!(first.memory.read(Some(&kept), 1e15).closed);
    assert!(!made("Version 3 is out", None).memory.read(Some(&kept), 1e15).closed);
    let kept = made("A", Some("7")).memory.write(5.0, &[]);
    assert!(made("B", Some("7")).memory.read(Some(&kept), 9.0).closed);
    assert!(!made("B", Some("8")).memory.read(Some(&kept), 9.0).closed);
    assert!(!first.memory.read(None, 9.0).closed && !first.memory.read(Some(""), 9.0).closed && !first.memory.read(Some("junk"), 9.0).closed);
}

#[test]
fn an_address_is_checked_before_it_is_sent() {
    let (all, tell) = told::<String>();
    let kit = kit(|p| {
        p.field = Some("you@example.com".into());
        p.onsend = Some(otttter_components::kit::entry::teller(tell.clone()));
    });
    let mut mood = Mood::default();
    for bad in ["", "ada", "ada@", "@x.y", "a b@x.y", "ada@x", "ada@x.", "a@b@c.d"] {
        mood.typed = bad.into();
        let deeds = kit.perform(&mut mood, &seat(&[]), &Deed::Send, &press(""));
        assert!(mood.wrong && deeds.value.is_none() && deeds.focus.as_deref() == Some("b-field"), "{bad}");
    }
    kit.perform(&mut mood, &seat(&[]), &Deed::Type, &Press { value: " ada@example.com ".into(), ..Press::default() });
    assert!(!mood.wrong);
    assert!(kit.perform(&mut mood, &seat(&[]), &Deed::SendKey, &press("a")).value.is_none());
    let deeds = kit.perform(&mut mood, &seat(&[]), &Deed::SendKey, &press("Enter"));
    for call in deeds.calls {
        call();
    }
    assert!(mood.done);
    assert_eq!(*all.borrow(), ["ada@example.com"]);
}

#[test]
fn sending_again_has_to_wait() {
    let (all, tell) = told::<()>();
    let now = Rc::new(std::cell::Cell::new(1_000.0));
    let clock = Rc::clone(&now);
    let kit = kit(|p| {
        p.kind = Some("email".into());
        p.wait = Some(Num(30.0));
        p.onaction = Some(Rc::new(move || tell(())));
        p.pulse = Some(Pulse { clock: Some(Rc::new(move || clock.get())), ..Pulse::default() });
    });
    let mut mood = Mood::default();
    let mut go = |deed: Deed| {
        let deeds = kit.perform(&mut mood, &seat(&[]), &deed, &press(""));
        for call in deeds.calls {
            call();
        }
        (mood.left, mood.wait.is_some(), deeds.later)
    };
    assert_eq!(go(Deed::Do), (30, true, vec![(1000, Act::Strip(Deed::Wait))]));
    assert_eq!(go(Deed::Do).2, vec![]);
    now.set(20_400.0);
    assert_eq!(go(Deed::Wait), (11, true, vec![(600, Act::Strip(Deed::Wait))]));
    now.set(31_000.0);
    assert_eq!(go(Deed::Wait), (0, false, vec![]));
    assert_eq!(all.borrow().len(), 1);
}

#[test]
fn an_island_grows_and_escape_brings_it_back() {
    let kit = kit(|p| p.look.words.push("island"));
    let mut mood = Mood::default();
    let deeds = kit.perform(&mut mood, &seat(&[]), &Deed::Grow, &press(""));
    let grown = deeds.value.unwrap();
    assert!(kit.grown(&grown));
    assert_eq!(deeds.focus.as_deref(), Some("b-shrink"));
    let deeds = kit.perform(&mut mood, &grown, &Deed::Key, &press("Escape"));
    assert!(!kit.grown(&deeds.value.unwrap()));
    assert_eq!(deeds.focus.as_deref(), Some("b-pill"));
}

#[test]
fn answers_know_their_words() {
    assert_eq!(RateScale::from("0-10").answers().len(), 11);
    assert_eq!(RateScale::from("1-5"), RateScale::Numbers(1, 5));
    assert_eq!(RateScale::from("9-2"), RateScale::Faces);
    assert_eq!(RateScale::from("thumbs").answers()[0].1, "Yes");
    assert_eq!(RateScale::from(["Yes", "Not yet"]).answers()[1].1, "Not yet");
}

const SHADES: [&str; 11] = ["50", "100", "200", "300", "400", "500", "600", "700", "800", "900", "950"];
const PALETTE: [(&str, &str); 22] = [
    ("red", "fef2f2 ffe2e2 ffc9c9 ffa2a2 ff6467 fb2c36 e7000b c10007 9f0712 82181a 460809"),
    ("orange", "fff7ed ffedd4 ffd6a7 ffb86a ff8904 ff6900 f54900 ca3500 9f2d00 7e2a0c 441306"),
    ("amber", "fffbeb fef3c6 fee685 ffd230 ffb900 fe9a00 e17100 bb4d00 973c00 7b3306 461901"),
    ("yellow", "fefce8 fef9c2 fff085 ffdf20 fdc700 f0b100 d08700 a65f00 894b00 733e0a 432004"),
    ("lime", "f7fee7 ecfcca d8f999 bbf451 9ae600 7ccf00 5ea500 497d00 3c6300 35530e 192e03"),
    ("green", "f0fdf4 dcfce7 b9f8cf 7bf1a8 05df72 00c950 00a63e 008236 016630 0d542b 032e15"),
    ("emerald", "ecfdf5 d0fae5 a4f4cf 5ee9b5 00d492 00bc7d 009966 007a55 006045 004f3b 002c22"),
    ("teal", "f0fdfa cbfbf1 96f7e4 46ecd5 00d5be 00bba7 009689 00786f 005f5a 0b4f4a 022f2e"),
    ("cyan", "ecfeff cefafe a2f4fd 53eafd 00d3f2 00b8db 0092b8 007595 005f78 104e64 053345"),
    ("sky", "f0f9ff dff2fe b8e6fe 74d4ff 00bcff 00a6f4 0084d1 0069a8 00598a 024a70 052f4a"),
    ("blue", "eff6ff dbeafe bedbff 8ec5ff 51a2ff 2b7fff 155dfc 1447e6 193cb8 1c398e 162456"),
    ("indigo", "eef2ff e0e7ff c6d2ff a3b3ff 7c86ff 615fff 4f39f6 432dd7 372aac 312c85 1e1a4d"),
    ("violet", "f5f3ff ede9fe ddd6ff c4b4ff a684ff 8e51ff 7f22fe 7008e7 5d0ec0 4d179a 2f0d68"),
    ("purple", "faf5ff f3e8ff e9d4ff dab2ff c27aff ad46ff 9810fa 8200db 6e11b0 59168b 3c0366"),
    ("fuchsia", "fdf4ff fae8ff f6cfff f4a8ff ed6aff e12afb c800de a800b7 8a0194 721378 4b004f"),
    ("pink", "fdf2f8 fce7f3 fccee8 fda5d5 fb64b6 f6339a e60076 c6005c a3004c 861043 510424"),
    ("rose", "fff1f2 ffe4e6 ffccd3 ffa1ad ff637e ff2056 ec003f c70036 a50036 8b0836 4d0218"),
    ("slate", "f8fafc f1f5f9 e2e8f0 cad5e2 90a1b9 62748e 45556c 314158 1d293d 0f172b 020618"),
    ("gray", "f9fafb f3f4f6 e5e7eb d1d5dc 99a1af 6a7282 4a5565 364153 1e2939 101828 030712"),
    ("zinc", "fafafa f4f4f5 e4e4e7 d4d4d8 9f9fa9 71717b 52525c 3f3f46 27272a 18181b 09090b"),
    ("neutral", "fafafa f5f5f5 e5e5e5 d4d4d4 a1a1a1 737373 525252 404040 262626 171717 0a0a0a"),
    ("stone", "fafaf9 f5f5f4 e7e5e4 d6d3d1 a6a09b 79716b 57534d 44403b 292524 1c1917 0c0a09"),
];

fn code(text: &str) -> Rgba {
    Rgba::from_hex(text).unwrap()
}

fn shade(text: &str) -> Option<Rgba> {
    let (name, share) = text.split_once('/').unwrap_or((text, "100"));
    let alpha = match share.strip_prefix('[') {
        Some(own) => own.trim_end_matches(']').parse().ok()?,
        None => share.parse::<f64>().ok()? / 100.0,
    };
    let found = match name {
        "white" => "ffffff",
        "black" => "000000",
        _ => {
            let (family, step) = name.rsplit_once('-')?;
            let at = SHADES.iter().position(|known| *known == step)?;
            PALETTE.iter().find(|(known, _)| *known == family)?.1.split(' ').nth(at)?
        }
    };
    Some(Rgba { a: alpha, ..code(found) })
}

fn worn(classes: &str, start: &str, dark: bool) -> Option<Rgba> {
    let pick = |lead: &str| classes.split_whitespace().filter_map(|word| shade(word.strip_prefix(lead)?.strip_prefix(start)?)).next_back();
    dark.then(|| pick("dark:")).flatten().or_else(|| pick(""))
}

fn sunk(classes: &str, dark: bool) -> Option<Rgba> {
    let pick = |lead: &str| {
        let word = classes.split_whitespace().find_map(|word| word.strip_prefix(lead)?.strip_prefix("[--bn-well:rgb(")?.strip_suffix(")]"))?;
        let (parts, alpha) = word.split_once('/')?;
        let part: Vec<f64> = parts.split('_').filter_map(|part| part.parse().ok()).collect();
        Some(Rgba { a: alpha.parse().ok()?, ..Rgba::new(part[0] / 255.0, part[1] / 255.0, part[2] / 255.0) })
    };
    dark.then(|| pick("dark:")).flatten().or_else(|| pick(""))
}

fn grounds(classes: &str, dark: bool, under: &[Rgba]) -> Vec<Rgba> {
    let ends: Vec<Rgba> = ["from-", "via-", "to-"].iter().filter_map(|start| worn(classes, start, dark)).collect();
    let mut all = ends.clone();
    all.extend(ends.windows(2).map(|two| two[0].mix(two[1], 0.5)));
    if all.is_empty() {
        all.extend(worn(classes, "bg-", dark));
    }
    if all.is_empty() {
        return under.to_vec();
    }
    all.iter().flat_map(|color| under.iter().map(move |ground| color.over(*ground))).collect()
}

fn least(text: Rgba, grounds: &[Rgba]) -> f64 {
    grounds.iter().map(|ground| text.over(*ground).contrast(*ground)).fold(f64::INFINITY, f64::min)
}

fn class_with<'a>(page: &'a str, marker: &str) -> &'a str {
    page.split("class=\"").skip(1).filter_map(|rest| rest.split('"').next()).find(|class| class.contains(marker)).unwrap_or("")
}

fn class_before<'a>(page: &'a str, marker: &str) -> &'a str {
    let at = page.find(marker).unwrap_or_else(|| panic!("{marker} {page}"));
    page[..at].rsplit("class=\"").next().and_then(|rest| rest.split('"').next()).unwrap_or("")
}

fn html(kit: &Kit, mood: &Mood, seat: &Seat, kids: Vec<String>) -> String {
    let slots = Slots { kids, reveal: None, panels: Vec::new() };
    lay(
        kit.whole(seat, mood, true, slots),
        &mut |tag, attrs, _, kids: Vec<String>, _| {
            let attrs: String = attrs.iter().map(|(name, value)| format!(" {name}=\"{}\"", value.replace('&', "&amp;").replace('"', "&quot;"))).collect();
            if matches!(tag, "img" | "input") { format!("<{tag}{attrs}>") } else { format!("<{tag}{attrs}>{}</{tag}>", kids.concat()) }
        },
        |svg| svg,
    )
}

fn weak(what: &str, found: f64, want: f64, all: &mut Vec<String>) {
    if found < want {
        all.push(format!("{what}: {found:.2}"));
    }
}

#[test]
fn every_color_and_look_can_be_read() {
    let mut bad = Vec::new();
    let looks: Vec<Option<Variant>> = std::iter::once(None).chain(Variant::ALL.map(Some)).collect();
    for color in std::iter::once(None).chain(Color::ALL.map(Some)) {
        for look in &looks {
            for place in ["", "over", "float", "card", "inline"] {
                let kit = kit(|p| {
                    p.look.color = color;
                    p.look.variant = *look;
                    p.look.words.push(place);
                    p.text = Some("Body".into());
                    p.label = Some("New".into());
                    p.cta = Some("Go".into());
                    p.value = Some(Num(40.0));
                });
                let page = html(&kit, &Mood::default(), &seat(&[]), Vec::new());
                let (surface, veil) = (class_with(&page, "isolate flex min-w-0"), class_with(&page, "-z-20 rounded-[inherit]"));
                for dark in [false, true] {
                    let name = format!("{color:?} {look:?} {place} {}", if dark { "dark" } else { "light" });
                    let mut under = vec![code(if dark { "0c0a09" } else { "ffffff" })];
                    under = grounds(surface, dark, &under);
                    under = grounds(veil, dark, &under);
                    let shine = if surface.contains("0.32),transparent") || dark { 0.035 } else { 0.1 };
                    if !surface.contains("rgb(0_0_0/0.17)") {
                        under.extend(under.clone().iter().map(|ground| ground.mix(code("ffffff"), shine)));
                    }
                    let text = worn(surface, "text-", dark).unwrap_or_else(|| panic!("{name}: no text color in {surface}"));
                    weak(&format!("{name} text"), least(text, &under), 4.5, &mut bad);
                    let line = if surface.contains("[--bn-line:48%]") { 0.48 } else { 0.8 };
                    weak(&format!("{name} marks"), least(Rgba { a: line, ..text }, &under), 3.0, &mut bad);
                    let well = sunk(surface, dark).unwrap_or_else(|| panic!("{name}: no well in {surface}"));
                    let wells: Vec<Rgba> = under.iter().map(|ground| well.over(*ground)).collect();
                    weak(&format!("{name} on the well"), least(text, &wells), 4.5, &mut bad);
                    let pill = class_before(&page, ">New<");
                    assert!(pill.contains("rounded-full") && surface.contains("text-"), "{name} {page}");
                    weak(&format!("{name} pill"), least(worn(pill, "text-", dark).unwrap_or(text), &grounds(pill, dark, &under)), 4.5, &mut bad);
                    let button = class_before(&page, ">Go<");
                    weak(&format!("{name} button"), least(worn(button, "text-", dark).unwrap_or(text), &grounds(button, dark, &under)), 4.5, &mut bad);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}

fn lab(one: Rgba, two: Rgba, share: f64) -> Rgba {
    let (one, two) = (one.oklab(), two.oklab());
    let part = |one: f64, two: f64| one * share + two * (1.0 - share);
    let (a, b) = (part(one.1, two.1), part(one.2, two.2));
    Rgba::from_oklch(part(one.0, two.0), a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0))
}

#[test]
fn every_skin_can_be_read_in_every_color() {
    let mut bad = Vec::new();
    let own = ["#0f766e", "#fde047", "#111827", "#ffffff", "#7c3aed", "#ff0000"].map(|text| (text.to_string(), code(text)));
    let named = Color::ALL.map(|color| (format!("{color:?}"), code(hex(hue(color)))));
    for (name, color) in own.into_iter().chain(named) {
        let set = colors(color);
        let read = |key: &str| code(set.split(';').find_map(|pair| pair.strip_prefix(key)?.strip_prefix(':')).unwrap());
        let (h, white, ink) = (read("--bn-h"), code("ffffff"), code("1c1917"));
        weak(&format!("{name} own"), read("--bn-on").contrast(h), 4.5, &mut bad);
        for key in ["--bn-a", "--bn-b", "--bn-c", "--bn-n"] {
            weak(&format!("{name} aurora {key}"), white.contrast(read(key)), 4.5, &mut bad);
        }
        weak(&format!("{name} neon"), white.contrast(lab(h, code("08070b"), 0.26)), 4.5, &mut bad);
        weak(&format!("{name} terminal"), read("--bn-dd").contrast(code("0b0e0c").mix(white, 0.025)), 4.5, &mut bad);
        for (paper, text) in [(white, read("--bn-ld")), (ink, read("--bn-dd"))] {
            for (skin, share) in [("clay", 0.16), ("crystal", 0.14)] {
                weak(&format!("{name} {skin}"), text.contrast(lab(h, paper, share)), 4.5, &mut bad);
            }
        }
    }
    for (skin, text, ground) in [("paper", "2b2118", "faf3e2"), ("holo", "1c1917", "d3e2ff"), ("holo", "1c1917", "ffd3f3"), ("metal", "1c1917", "cbc6c1")] {
        weak(skin, code(text).contrast(code(ground)), 7.0, &mut bad);
    }
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}
