#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::face::art::art;
use otttter_components::kit::folk::{mark, plus, sentence, Bit, Deed, Kit, People};
use otttter_components::kit::many::lister;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Avatars;
use otttter_components::{avatar, avatars, icons, person, Person};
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

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Vec<String>,
}

impl Hand {
    fn new(words: &[&'static str], names: &[&str], set: impl FnOnce(&mut Avatars<()>)) -> Hand {
        let mut p = Avatars::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Avatars::<()>::WORDS));
        p.names = Some(People::from(names));
        p.change = Some(lister(|all: Vec<String>| hear(format!("={}", all.join(",")))));
        p.added = Some(teller(|name| hear(format!("+{name}"))));
        p.removed = Some(teller(|name| hear(format!("-{name}"))));
        set(&mut p);
        let now = Kit::start(&p);
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Vec<String>> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Folk(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Vec<String>> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<Vec<String>> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn all(&self) -> String {
        self.now.join(",")
    }
}

const FOUR: [&str; 4] = ["Ada", "Alan", "Grace", "Linus"];

#[test]
fn a_plain_group_is_light() {
    let html = page(|| avatars!(["Ada Lovelace", "Alan Turing", "Grace Hopper"], max: 2));
    assert!(!html.contains("<style") && !html.contains("data-o=") && !html.contains(" id="));
    assert!(html.contains("+1") && html.contains("1 more") && !html.contains("Grace"));
    assert!(!html.contains("ring-white"));
    let own = page(|| avatars!(["Ada"], class: "-space-x-1 mt-2"));
    assert!(own.contains("-.25rem") && own.contains("mt-2") && !own.contains("-space-x-1"));
}

#[test]
fn light_layouts_keep_no_state() {
    let html = page(|| {
        let many: Vec<Node> = (0..3).map(|at| avatars!(FOUR.map(|name| format!("{name} {at}")).to_vec(), max: 2, tips, spread)).collect();
        div![many, avatars!(names: FOUR, orbit, spin), avatars!(names: FOUR, max: 1, everyone), avatars!(names: FOUR, fit), avatars!(names: FOUR, expand, max: 2)]
    });
    assert!(!html.contains("data-o="));
    assert!(html.contains("popovertarget") && html.contains("@container") && html.contains("type=\"checkbox\""));
}

#[test]
fn people_come_in_every_shape() {
    let owned = String::from("Ada");
    assert_eq!(Person::from(&owned), person("Ada"));
    assert_eq!(Person::from(("Ada", "/a.png")).src.as_deref(), Some("/a.png"));
    assert_eq!(Person::from(("Ada", None::<String>, "away")).presence().map(|one| one.key), Some("away"));
    assert_eq!(person("Ada").status("no such word").presence().map(|one| one.key), Some("offline"));
    assert!(person("Ada").status("in a meeting").here() && !person("Ada").status("away").here());
    assert_eq!(People::from(vec!["Ada", "Alan"]).0.len(), 2);
    assert_eq!(person("Ada").level(7).level, Some(1.0));
}

#[test]
fn numbers_stay_short() {
    assert_eq!([plus(3), plus(999), plus(1000), plus(1280), plus(2_400_000)], ["+3", "+999", "+1k", "+1.2k", "+2.4M"]);
}

#[test]
fn sentences_read_well() {
    let say = |names: &[&str], total: usize, spell: usize| {
        let names: Vec<String> = names.iter().map(ToString::to_string).collect();
        sentence(&names, total, spell, &|key| key.to_string()).into_iter().map(|bit| match bit { Bit::Text(text) | Bit::Name(text) | Bit::More(text) => text }).collect::<String>()
    };
    assert_eq!(say(&["Maya"], 1, 2), "Maya");
    assert_eq!(say(&["Maya", "Leo"], 2, 2), "Maya and Leo");
    assert_eq!(say(&["Maya", "Leo", "Ada"], 3, 2), "Maya, Leo and Ada");
    assert_eq!(say(&["Maya", "Leo", "Ada", "Alan"], 4, 2), "Maya, Leo and 2 others");
    assert_eq!(say(&["Maya", "Leo"], 3, 2), "Maya, Leo and 1 other");
    assert_eq!(say(&[], 1, 2), "1 person");
    assert_eq!(say(&[], 0, 2), "");
    let html = page(|| avatars!(["Maya", "Leo", "Ada", "Alan"], say: "liked this", texts: [("and", "et"), ("others", "autres")]));
    assert!(html.contains(" et ") && html.contains("2 autres"));
}

#[test]
fn marks_know_common_words() {
    assert_eq!((mark("Going").kind, mark("declined").kind, mark("leader").kind), ("ok", "no", "crown"));
    assert_eq!((mark("🔥").kind, mark("raised hand").say.as_str()), ("own", "Raised hand"));
}

#[test]
fn picking_keeps_the_order_and_the_limit() {
    let mut hand = Hand::new(&["pick"], &FOUR, |p| p.most = Some(2.into()));
    hand.act(Deed::Toggle(2));
    hand.act(Deed::Toggle(0));
    assert_eq!(hand.all(), "Ada,Grace");
    hand.act(Deed::Toggle(1));
    assert_eq!(hand.all(), "Ada,Grace");
    assert_eq!(hand.mind.folk.note.as_deref(), Some("You can pick up to 2"));
    hand.act(Deed::Toggle(0));
    assert_eq!(hand.all(), "Grace");
    assert_eq!(heard(), ["+Grace", "=Grace", "+Ada", "=Ada,Grace", "-Ada", "=Grace"]);
    hand.act(Deed::Toggle(9));
    assert_eq!(hand.all(), "Grace");
}

#[test]
fn one_can_be_the_only_choice() {
    let mut hand = Hand::new(&["single"], &FOUR, |_| {});
    hand.act(Deed::Toggle(1));
    hand.act(Deed::Toggle(3));
    assert_eq!(hand.all(), "Linus");
    hand.act(Deed::Toggle(3));
    assert_eq!(hand.all(), "");
}

#[test]
fn hidden_picks_come_into_view() {
    let hand = Hand::new(&["pick"], &FOUR, |p| p.max = Some(2.into()));
    assert_eq!(hand.kit.shown(&[]), (vec!["Ada".to_string(), "Alan".into()], 2));
    assert_eq!(hand.kit.shown(&["Linus".into()]), (vec!["Ada".to_string(), "Alan".into(), "Linus".into()], 1));
}

#[test]
fn search_finds_and_the_keyboard_picks() {
    let mut hand = Hand::new(&["pick"], &FOUR, |_| {});
    hand.with(Deed::Type, Press { value: "gra".into(), ..Press::default() });
    assert_eq!(hand.kit.found("gra").first().map(|(at, _)| *at), Some(2));
    hand.key(Deed::Key, "Enter");
    assert_eq!((hand.all().as_str(), hand.mind.folk.typed.as_str()), ("Grace", ""));
    hand.key(Deed::Key, "ArrowDown");
    hand.key(Deed::Key, "Enter");
    assert_eq!(hand.all(), "Grace,Linus");
    hand.key(Deed::Key, "ArrowDown");
    assert_eq!(hand.mind.folk.spot, Some(0));
    hand.key(Deed::Key, "ArrowUp");
    assert_eq!(hand.mind.folk.spot, Some(3));
    hand.act(Deed::Clear);
    assert_eq!(hand.all(), "");
}

#[test]
fn removing_can_be_undone() {
    let mut hand = Hand::new(&["removable"], &FOUR, |_| {});
    assert_eq!(hand.all(), "Ada,Alan,Grace,Linus");
    let deeds = hand.act(Deed::Drop("Alan".into()));
    assert!(deeds.focus.is_some());
    assert_eq!(hand.all(), "Ada,Grace,Linus");
    assert_eq!(hand.mind.folk.gone.len(), 1);
    hand.act(Deed::Drop("Alan".into()));
    assert_eq!(hand.all(), "Ada,Grace,Linus");
    let mark = hand.mind.folk.mark;
    hand.act(Deed::Undo);
    assert_eq!(hand.all(), "Ada,Alan,Grace,Linus");
    hand.act(Deed::Regret(mark));
    assert!(hand.mind.folk.regret.is_none() && hand.mind.folk.gone.is_empty());
}

#[test]
fn people_move_by_keys_and_by_drag() {
    let mut hand = Hand::new(&["sortable", "removable"], &FOUR, |_| {});
    hand.key(Deed::SeatKey("Ada".into()), "ArrowRight");
    assert_eq!(hand.all(), "Alan,Ada,Grace,Linus");
    hand.key(Deed::SeatKey("Ada".into()), "End");
    hand.key(Deed::SeatKey("Ada".into()), "ArrowRight");
    assert_eq!(hand.all(), "Alan,Grace,Linus,Ada");
    hand.act(Deed::Grab(0));
    hand.with(Deed::Over(2), Press { buttons: 1, ..Press::default() });
    assert_eq!(hand.all(), "Grace,Linus,Alan,Ada");
    hand.with(Deed::Over(1), Press { buttons: 0, ..Press::default() });
    assert_eq!((hand.all().as_str(), hand.mind.folk.drag), ("Grace,Linus,Alan,Ada", None));
    hand.key(Deed::SeatKey("Alan".into()), "Delete");
    assert_eq!(hand.all(), "Grace,Linus,Ada");
}

#[test]
fn a_disabled_group_does_nothing() {
    let mut hand = Hand::new(&["pick", "disabled"], &FOUR, |_| {});
    hand.act(Deed::Toggle(1));
    assert_eq!(hand.all(), "");
}

#[test]
fn ready_children_still_work() {
    let html = page(|| avatars!(avatar!("Ada Lovelace"), avatar!("Team", icon: icons::users()), avatar!("Grace Hopper"), max: 2, xl));
    assert!(html.contains("+1") && html.contains("size-full!") && !html.contains("Grace"));
}

fn people() -> [Person; 3] {
    [person("Ada"), person("Nova").art("bot"), person("Alan").art("none")]
}

#[test]
fn drawn_faces_reach_every_layout() {
    let ada = page(|| markup(art("animal", "Ada")));
    let bot = page(|| markup(art("bot", "Nova")));
    let all = [
        page(|| avatars!(names: people(), art: "animal")),
        page(|| avatars!(names: people(), art: "animal", tile)),
        page(|| avatars!(names: people(), art: "animal", pile)),
        page(|| avatars!(names: people(), art: "animal", honeycomb)),
        page(|| avatars!(names: people(), art: "animal", orbit)),
        page(|| avatars!(names: people(), art: "animal", cascade)),
        page(|| avatars!(names: people(), art: "animal", list)),
        page(|| avatars!(names: people(), art: "animal", ranked)),
        page(|| avatars!(names: people(), art: "animal", pick, search, max: 1)),
    ];
    for html in &all {
        assert!(html.contains(&ada) && html.contains(&bot) && !html.contains(">AD<"), "{html}");
    }
    assert!(all[0].contains(">AL<") || all[0].contains(">A<"));
    let photo = page(|| avatars!([("Ada", "/ada.jpg")], art: "animal"));
    assert!(photo.contains(&ada) && photo.contains("/ada.jpg"));
}

#[test]
fn an_assignee_field_opens_a_list() {
    let html = page(|| {
        let who = state(vec![String::from("Ada")]);
        avatars!([person("Ada").text("Math").group("Core"), person("Alan").status("busy").group("Core"), person("Grace")], assign, bind: who, name: "who", label: "Assignees")
    });
    assert!(html.contains("role=\"listbox\"") && html.contains("aria-selected=\"true\"") && html.contains("name=\"who\""));
    assert!(html.contains("Remove Ada") && !html.contains("Remove Alan"));
}
