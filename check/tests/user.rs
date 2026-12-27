#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::many::lister;
use otttter_components::kit::sect::runner;
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::user::live::{Deed, What};
use otttter_components::kit::user::{bell, crew, saver, Crew, Kit, Levels, Pairs};
use otttter_components::kit::{User, Users};
use otttter_components::{badge, btn, icons, item, member, person, user, users, Member};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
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

fn bare(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style>") {
        out += before;
        rest = after.split_once("</style>").map_or("", |(_, rest)| rest);
    }
    out + rest
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut User<()>)) -> Hand {
        let mut p = User::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, User::<()>::WORDS));
        p.name = Some("Ada Lovelace".into());
        p.text = Some("Engineer".into());
        p.change = Some(teller(|now| hear(format!("={now}"))));
        set(&mut p);
        Hand { kit: Kit::new(p, "u1").0, mind: Mind::default(), now: String::new() }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::User(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<String> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<String> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn type_in(&mut self, deed: Deed, text: &str) {
        self.with(deed, Press { value: text.into(), ..Press::default() });
    }
}

struct Many {
    kit: crew::Kit,
    mind: Mind,
    now: Vec<String>,
}

impl Many {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Users<()>)) -> Many {
        let mut p = Users::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Users::<()>::WORDS));
        p.people = Some(Crew(team()));
        p.change = Some(lister(|all: Vec<String>| hear(format!("={}", all.join(",")))));
        p.removed = Some(teller(|name| hear(format!("-{name}"))));
        p.roled = Some(saver(|name, role| hear(format!("{name}:{role}"))));
        set(&mut p);
        let now = crew::Kit::start(&p);
        Many { kit: crew::Kit::new(p, "c1").0, mind: Mind::default(), now }
    }

    fn with(&mut self, deed: crew::Deed, press: Press) -> Deeds<Vec<String>> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::User(Deed::Crew(deed)), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: crew::Deed) -> Deeds<Vec<String>> {
        self.with(deed, Press::default())
    }
}

fn team() -> Vec<Member> {
    vec![
        member("Ada Lovelace").role("Owner").group("Core").status("online").email("ada@example.com").score("980"),
        member("Alan Turing").role("Editor").group("Core").status("away").under("Ada Lovelace").score("1,240"),
        member("Grace Hopper").role("Viewer").group("Design").under("Ada Lovelace").score("77"),
        member("Linus Berg").role("Editor").group("Design").status("offline").under("Alan Turing").score("410"),
    ]
}

#[test]
fn a_plain_row_stays_light_and_looks_as_before() {
    let html = page(|| user!("Ada Lovelace", text: "Engineer"));
    assert!(!html.contains("<style") && !html.contains("data-o=") && !html.contains(" id=") && !html.contains("ot-us"));
    assert!(html.contains("group/user flex w-full min-w-0 max-w-full items-center gap-3"));
    assert!(html.contains("truncate font-semibold leading-tight text-stone-900"));
    assert!(html.contains(">Ada Lovelace</p>") && html.contains(">Engineer</p>") && html.contains("AL"));
    let end = page(|| user!("Ada Lovelace", btn!("Follow", sm)));
    assert!(end.contains("ml-auto flex shrink-0 items-center gap-2") && !end.contains("ot-us"));
    let link = page(|| user!("Ada", href: "/ada", class: "mt-9", name_class: "text-red-700", text: "Hi", text_class: "font-mono", id: "me"));
    assert!(link.starts_with("<a ") && link.contains("mt-9") && link.contains("text-red-700") && link.contains("font-mono") && link.contains("id=\"me\""));
    let split = page(|| user!("Ada", href: "/ada", btn!("Follow", sm)));
    assert!(split.starts_with("<div") && split.contains("after:inset-0"));
    let hook = page(|| user!("Ada", "data-test": "yes"));
    assert!(hook.contains("data-test=\"yes\""));
}

#[test]
fn every_layout_is_valid() {
    let html = page(|| {
        div![
            user!("Ada Lovelace", text: "Engineer", compact),
            user!("Ada Lovelace", text: "Engineer", reverse),
            user!("Ada Lovelace", text: "Engineer", stacked, handle: "ada"),
            user!("Ada Lovelace", text: "Engineer", profile, cover: "/art/1.avif", handle: "ada", bio: "Writes programs.", verified),
            user!("Ada Lovelace", text: "Engineer", banner, btn!("Hello", sm)),
            user!("Ada Lovelace", text: "Engineer", portrait, bio: "Writes programs.", status: "online"),
            user!("Ada Lovelace", role: "Engineer", business, company: "Analytical", email: "ada@example.com", phone: "+44 20 7946 0000", flip),
            user!("Ada Lovelace", role: "Engineer", id, company: "Analytical", number: "A-1815", since: "2021", holo),
            user!("Ada Lovelace", text: "Gold", member, number: "1815 1210", expires: "12/27", code),
            user!("Ada Lovelace", role: "Engineer", team, links: [("github", "https://example.com"), ("linkedin", "https://example.com")]),
            user!("Ada Lovelace", author, date: "4 May", read: "6 min read"),
            user!("Ada Lovelace", text: "Engineer", quote: "It weaves algebra."),
            user!("Ada Lovelace", contact, phone: "+44 20 7946 0000", email: "ada@example.com", address: "12 Park Row, London"),
            user!("Ada Lovelace", text: "Pro plan", mini, href: "/me"),
            user!("Ada Lovelace", text: "CEO", org, user!("Alan Turing", org), user!("Grace Hopper", org, reports: 4)),
            user!("Ada Lovelace", rank: 1, score: "1,240", moved: 2, share: 0.8),
        ]
    });
    for text in ["ada@example.com", "tel:+442079460000", "Turn over the card", "/art/1.avif", "algebra", "Place ", "up 2", "4 reports", "on LinkedIn"] {
        assert!(html.contains(text), "{text}");
    }
}

#[test]
fn every_fact_is_said() {
    let html = page(|| {
        user!("Ada Lovelace", profile, handle: "ada", role: "Engineer", company: "Analytical", pronouns: "she/her", location: "London", country: "GB",
            local_time: "09:41", timezone: "GMT", joined: "May 2021", languages: ["English", "French"], tags: ["Rust", "Maths"], badges: ["Founder"],
            skills: [("Rust", 0.9), ("Maths", 1.0)], facts: [("Team", "Core")], stats: [("Posts", "128")], links: [("github", "https://example.com/ada")],
            mutual: ["Maya Chen", "Theo Hart"], mutual_total: 12, match: 92, rating: 4.9, reviews: 1200, price: "$90 / hour", open,
            availability: [1.0, 0.5, 0.0, 1.0, 1.0, 0.0, 0.0], activity: [0, 2, 4, 1, 0, 3, 5], now: "Listening to Bach", playing, website: "example.com", last_seen: "Seen today",
            followers: 1200, you, new, bio: "x".repeat(200))
    });
    for text in ["@ada", "Engineer at Analytical", "she/her", "London", "🇬🇧", "09:41 GMT", "Joined May 2021", "English, French", "Founder", "90%", "Core", "128", "GitHub", "Maya Chen", "92% match", "4.9", "1,200", "$90", "Open to work", "Available on Monday, Tuesday, Thursday, Friday", "15 contributions in the last 7 days", "Listening to Bach", "https://example.com", "Seen today", ">You<", ">New<", ">More<"] {
        assert!(html.to_lowercase().contains(&text.to_lowercase()), "{text}");
    }
}

#[test]
fn follow_goes_there_and_back() {
    let mut hand = Hand::new(&["follow"], |p| p.change = Some(bell(|on: bool| hear(on))));
    let deeds = hand.act(Deed::Turn(What::Follow));
    assert!(hand.now == "yes" && hand.mind.user.fresh && deeds.tone.is_some());
    assert_eq!(hand.mind.said, "Following Ada Lovelace");
    hand.act(Deed::Calm);
    assert!(!hand.mind.user.fresh);
    hand.act(Deed::Turn(What::Follow));
    assert!(hand.now.is_empty());
    assert_eq!(heard(), ["true", "false"]);
    let html = page(|| {
        let on = state(true);
        user!("Ada Lovelace", profile, follow, followers: 1200, bind: on)
    });
    assert!(html.contains("aria-pressed=\"true\"") && html.contains("1,201") && html.contains("Unfollow"));
    let mut off = Hand::new(&["follow", "disabled"], |_| {});
    off.act(Deed::Turn(What::Follow));
    assert!(off.now.is_empty() && heard().is_empty());
}

#[test]
fn connect_invite_and_side_switches() {
    let mut hand = Hand::new(&["connect", "mute", "block"], |p| {
        p.onmute = Some(bell(|on: bool| hear(format!("mute {on}"))));
        p.onblock = Some(bell(|on: bool| hear(format!("block {on}"))));
    });
    hand.act(Deed::Turn(What::Connect));
    assert_eq!(hand.now, "pending");
    hand.act(Deed::Turn(What::Mute));
    hand.act(Deed::Turn(What::Block));
    assert_eq!(hand.now, "pending");
    hand.act(Deed::Turn(What::Connect));
    assert_eq!(hand.now, "");
    assert_eq!(heard(), ["=pending", "mute true", "block true", "="]);
    let mut invite = Hand::new(&["invite"], |p| {
        p.onaccept = Some(runner(|| hear("yes")));
        p.ondecline = Some(runner(|| hear("no")));
    });
    invite.act(Deed::Set(What::Invite, "accepted".into()));
    invite.act(Deed::Set(What::Invite, String::new()));
    invite.act(Deed::Set(What::Invite, "declined".into()));
    assert_eq!(heard(), ["yes", "=accepted", "=", "no", "=declined"]);
}

#[test]
fn edit_saves_and_goes_back() {
    let mut hand = Hand::new(&["edit"], |p| p.onsave = Some(saver(|name, text| hear(format!("{name}/{text}")))));
    assert_eq!(hand.act(Deed::Edit).focus.as_deref(), Some("user-u1-name"));
    hand.type_in(Deed::Name, "  ");
    hand.key(Deed::EditKey, "Enter");
    assert!(hand.mind.user.edit.is_some() && heard().is_empty());
    hand.type_in(Deed::Name, "Ada King");
    hand.type_in(Deed::Text, "Countess");
    hand.key(Deed::EditKey, "Enter");
    assert!(hand.mind.user.edit.is_none());
    assert_eq!(heard(), ["Ada King/Countess"]);
    hand.act(Deed::Edit);
    assert_eq!(hand.mind.user.edit, Some(("Ada King".into(), "Countess".into())));
    hand.type_in(Deed::Name, "Nope");
    hand.key(Deed::EditKey, "Escape");
    assert!(hand.mind.user.edit.is_none() && heard().is_empty());
}

#[test]
fn copy_wave_and_remove() {
    let mut hand = Hand::new(&["copy", "wave", "remove"], |p| {
        p.onremove = Some(runner(|| hear("gone")));
        p.onwave = Some(runner(|| hear("wave")));
    });
    let deeds = hand.act(Deed::Copy("email".into(), "ada@example.com".into()));
    assert_eq!(deeds.ask, Some(Ask::Copy("ada@example.com".into())));
    let first = hand.mind.user.mark;
    hand.act(Deed::Copy("email".into(), "ada@example.com".into()));
    hand.act(Deed::Cool(first));
    assert!(hand.mind.user.copied.is_some());
    hand.act(Deed::Wave);
    hand.act(Deed::Remove);
    let old = hand.mind.user.gone.expect("a mark");
    hand.act(Deed::Undo);
    hand.act(Deed::Bury(old));
    assert_eq!(heard(), ["wave"]);
    hand.act(Deed::Remove);
    let mark = hand.mind.user.gone.expect("a mark");
    hand.act(Deed::Bury(mark));
    assert!(hand.mind.user.buried);
    assert_eq!(heard(), ["gone"]);
}

#[test]
fn menus_and_the_hover_card_are_valid() {
    let html = page(|| {
        div![
            p!["Written with ", user!("Ada Lovelace", hover, handle: "ada", bio: "Writes programs.", stats: [("Posts", "128")], tags: ["Rust"]), " last week."],
            p!["Ask ", user!("Ada Lovelace", mention, handle: "ada", follow), "."],
            p![user!("Ada Lovelace", hover, on: "the first programmer")],
            user!("Ada Lovelace", hover, on: btn!("Who?")),
            user!("Ada Lovelace", text: "ada@example.com", role_menu: [("Owner", "Everything"), ("Viewer", "Can look")], role: "Viewer"),
            user!("Work", mini, accounts: [person("Ada Lovelace").text("Work"), person("Ada King").text("Home")], item!("Add account")),
            user!("Ada Lovelace", menu: [item!("Report", icon: icons::flag())], text: "Engineer"),
            user!("Ada Lovelace", pick, name: "x"),
        ]
    });
    assert!(html.contains("the first programmer") && html.contains(">@ada<") && html.contains("Role of Ada Lovelace: Viewer"));
    assert!(html.contains("aria-haspopup=\"menu\"") && html.contains("Switch account, now Ada Lovelace") && html.contains("More about Ada Lovelace"));
    let mut hand = Hand::new(&[], |p| p.role_menu = Some(Pairs::from(["Owner", "Editor", "Viewer"])));
    assert_eq!(hand.key(Deed::Step(What::Role, 2), "ArrowDown").focus.as_deref(), Some("user-u1-role-0"));
    assert_eq!(hand.key(Deed::Step(What::Role, 0), "End").focus.as_deref(), Some("user-u1-role-2"));
    hand.act(Deed::Set(What::Role, "Editor".into()));
    hand.act(Deed::Set(What::Role, "Editor".into()));
    assert_eq!(heard(), ["=Editor"]);
}

#[test]
fn states_and_odd_values_hold() {
    let html = page(|| {
        div![
            user!(""),
            user!("", profile),
            user!("Ada", loading),
            user!("Ada", profile, loading),
            user!("Ada", portrait, loading),
            user!("Ada", banner, loading),
            user!("Ada", team, loading),
            user!("Ada", profile, invited, deactivated, selected),
            user!("Ada", disabled, href: "/x"),
            user!("<b>Ada</b> \"O'Neil\"", profile, bio: "</style><script>", handle: "a&b", tags: Vec::<String>::new()),
            user!("李小龙 مريم", profile, center, skills: [("Rust", 4.0), ("Go", -1.0)], match: 400, activity: [0, 0], availability: Vec::<f64>::new()),
            user!("Ada", rank: 0, moved: 0, share: 9),
            user!("Ada", profile, heading: 9, rating: 0, price: "", mutual: Vec::<String>::new()),
        ]
    });
    let bare = bare(&html);
    assert!(!bare.contains("<script>") && !bare.contains("NaN") && bare.contains("100% match") && bare.contains("Someone"));
    assert_eq!(Levels::from([("a", 2.0)]).0[0].1, 1.0);
}

#[test]
fn every_set_is_valid() {
    let html = page(|| {
        div![
            users!([("Ada Lovelace", "Engineer"), ("Alan Turing", "Writer")]),
            users!(["Ada", "Alan"], framed),
            users!(people: team(), grid),
            users!(people: team(), cards, focus),
            users!(people: team(), portrait, cols: 2),
            users!(people: team(), team),
            users!(people: team(), table, label: "Team"),
            users!(people: team(), table, sort, pick, removable, roles: ["Owner", "Editor", "Viewer"]),
            users!(people: team(), leaderboard, sort: "score"),
            users!(people: team(), podium, sort: "score"),
            users!(people: team(), org),
            users!(people: team(), strip),
            users!(people: team(), sections: "status"),
            users!(people: team(), search, filter: "role", show: 2, pick, btn!("Message", sm)),
            users!(people: team(), roles: [("Owner", "Everything"), ("Editor", "Can write"), ("Viewer", "Can look")], removable, follow),
            users!(people: Vec::<Member>::new(), empty: "No friends yet"),
            users!(people: team(), loading),
            users!(people: team(), cards, loading, show: 2),
        ]
    });
    for text in ["No friends yet", "Search people", "aria-sort", "Online", "Role of Ada Lovelace: Owner", "Show the 3 people under Ada Lovelace", "Top three", "Loading people"] {
        assert!(html.contains(text), "{text}");
    }
    let light = page(|| users!(["Ada", "Alan"], badge!("Two")));
    assert!(!light.contains("data-o="));
}

#[test]
fn a_loop_in_a_tree_ends() {
    let html = page(|| users!([member("Ada").under("Alan"), member("Alan").under("Ada"), member("Me").under("Me")], org));
    assert!(html.contains("Me"));
}

#[test]
fn a_set_finds_picks_and_removes() {
    let mut many = Many::new(&["search", "pick", "removable"], |p| p.filter = Some("role".into()));
    many.with(crew::Deed::Type, Press { value: "core ed".into(), ..Press::default() });
    assert_eq!(many.mind.said, "1 person found");
    many.act(crew::Deed::Clear);
    many.act(crew::Deed::Filter("Editor".into()));
    assert_eq!(many.mind.said, "2 people");
    many.act(crew::Deed::All);
    assert_eq!(heard(), ["=Alan Turing,Linus Berg"]);
    many.act(crew::Deed::Toggle("Ada Lovelace".into()));
    assert_eq!(heard(), ["=Ada Lovelace,Alan Turing,Linus Berg"]);
    many.act(crew::Deed::Remove("Alan Turing".into()));
    assert_eq!(heard(), ["=Ada Lovelace,Linus Berg"]);
    let old = many.mind.user.mark;
    many.act(crew::Deed::Undo);
    many.act(crew::Deed::Bury(old));
    assert!(heard().is_empty() && many.mind.user.crew.gone.is_empty());
    many.act(crew::Deed::Remove("Alan Turing".into()));
    many.act(crew::Deed::Remove("Linus Berg".into()));
    let mark = many.mind.user.mark;
    many.act(crew::Deed::Bury(mark));
    let said = heard();
    assert!(said.contains(&"-Alan Turing".to_string()) && said.contains(&"-Linus Berg".to_string()));
    many.act(crew::Deed::Role("Grace Hopper".into(), "Owner".into()));
    assert_eq!(heard(), ["Grace Hopper:Owner"]);
}

#[test]
fn a_set_shows_more_and_keeps_one() {
    let mut many = Many::new(&["single"], |p| p.show = Some(2.into()));
    let next = many.act(crew::Deed::More).focus;
    assert!(next.is_some() && many.mind.said == "4 of 4 shown");
    many.act(crew::Deed::Toggle("Ada Lovelace".into()));
    many.act(crew::Deed::Toggle("Grace Hopper".into()));
    assert_eq!(heard(), ["=Ada Lovelace", "=Grace Hopper"]);
}
