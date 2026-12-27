#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::sect::{
    bell, blend, changed, judge, packed, recalled, runner, settled, stiff, tally, unpacked, written, Deed, Entry, Found, Kit, Now, Pool, Sight, Typed,
};
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::Formset;
use otttter_components::{btn, check, entries, field, formset, icons, radios, selectbox, switch, textbox};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

fn bare(page: &str) -> String {
    page.split("<style>").enumerate().map(|(at, part)| if at == 0 { part } else { part.split_once("</style>").map_or("", |(_, rest)| rest) }).collect()
}

fn sight(title: &str, optional: bool, fields: &[(&str, bool)]) -> Sight {
    let mut sight = Sight::default();
    sight.title = title.into();
    sight.optional = optional;
    sight.found = fields.iter().map(|(name, must)| Found { id: format!("f-{name}"), name: (*name).into(), label: (*name).into(), kind: "text".into(), must: *must, live: *must, ..Found::default() }).collect();
    sight
}

fn three() -> Vec<Sight> {
    vec![sight("Contact", false, &[("Email", true)]), sight("Gift", true, &[("Note", false)]), sight("Pay", false, &[("Card", true)])]
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: Now,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Formset<()>)) -> Hand {
        let mut p = Formset::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Formset::<()>::WORDS));
        set(&mut p);
        let now = p.start();
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
    }

    fn flow(words: &[&'static str], set: impl FnOnce(&mut Formset<()>)) -> Hand {
        Hand::new(words, |p| {
            p.kids = vec![(); 3];
            p.sights = Some(three());
            set(p);
        })
    }

    fn rows(words: &[&'static str], names: &[&str], set: impl FnOnce(&mut Formset<()>)) -> Hand {
        let mut hand = Hand::new(words, set);
        hand.now.rows = entries(names.iter().map(|name| [("who", *name)]));
        hand
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<Now> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Sect(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<Now> {
        self.with(deed, Press::default())
    }

    fn step(&mut self, deed: Deed) -> Deeds<Now> {
        let deeds = self.act(deed);
        self.act(Deed::Settled);
        deeds
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<Now> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn all(&self) -> String {
        self.now.rows.iter().map(|row| row.get("who")).collect::<Vec<_>>().join("|")
    }

    fn id(&self, at: usize) -> u32 {
        self.now.rows[at].id()
    }

    fn note(&self) -> &str {
        self.mind.note.as_deref().unwrap_or_default()
    }

    fn take(&mut self, at: usize) {
        let id = self.id(at);
        self.act(Deed::Take(id));
        self.act(Deed::Gone(id));
    }
}

#[test]
fn a_plain_section_is_light() {
    let page = page(|| {
        formset!("Profile", card, disabled, class: "max-w-md", id: "me", text: "Yours", cols: 3, title_class: "text-xl",
            field!("Name", class: "sm:col-span-2"), actions: btn!("Save"))
    });
    assert!(!page.contains("<style>") && !page.contains("ot-fs"), "{page}");
    assert!(page.starts_with("<fieldset") && page.contains("id=\"me\"") && page.contains("max-w-md") && page.contains(" disabled"));
    assert!(page.contains("aria-labelledby=\"me-title\"") && page.contains("<h2") && page.contains("text-xl"));
}

#[test]
fn a_calm_section_has_no_live_parts() {
    let page = page(|| formset!("Address", boxed, progress, cols: 6, spans: ["full", "3", "3"], field!("Street", required), field!("City"), field!("State")));
    assert!(page.contains("<style>") && !bare(&page).contains("ot-fs-live") && !bare(&page).contains("ot-fs-probe"));
    assert!(page.contains("grid-column:1/-1") && page.contains("grid-column:span 3"));
    assert!(page.contains(":invalid)"));
}

#[test]
fn attributes_and_events_go_on_the_fieldset() {
    let page = page(|| formset!("One", glow, id: "one", class: "max-w-lg", data-kind: "x", onclick: || {}, field!("A")));
    let head = page.split('>').next().unwrap_or_default();
    assert!(head.contains("id=\"one\"") && head.contains("max-w-lg") && head.contains("data-kind=\"x\""), "{head}");
}

#[test]
fn every_word_draws_a_sound_page() {
    macro_rules! each {
        ($($word:ident)*) => {$(
            let made = page(|| formset!("Section", $word, text: "Text", icon: icons::star(), field!("Name", required), field!("City"), actions: btn!("Save"), footer: "End"));
            assert!(bare(&made).to_lowercase().contains("section"), "{}", stringify!($word));
        )*};
    }
    each!(card split disabled boxed right inset table notch rail banner panel bento compact wide tight roomy flow center progress required optional pinned faults done);
    each!(fold digest switch addable numbered sortable copies busy saved dirty skeleton readonly locked sticky track);
    each!(steps tabs accordion ask glow neon aurora clay raised crystal glass paper terminal spotlight appear haptic sound);
    each!(soft outline ghost gradient shadow danger violet sky xs sm lg xl);
}

#[test]
fn every_look_of_the_steps_draws() {
    macro_rules! each {
        ($($word:ident)*) => {$(
            let made = page(|| formset!("Steps", steps, $word, review, formset!("One", field!("A", required)), formset!("Two", optional, field!("B")), thanks: p!["Done"]));
            assert!(bare(&made).contains("Steps"), "{}", stringify!($word));
        )*};
    }
    each!(numbers dots segments bar rail free bare busy boxed);
    let rail = page(|| formset!("Steps", steps, rail, formset!("One", field!("A"))));
    assert!(!bare(&rail).contains("data-dot"));
    let own = page(|| form![formset!("Steps", steps, bare, formset!("One", field!("A")))]);
    assert_eq!(own.matches("<form").count(), 1);
}

#[test]
fn covers_and_header_parts_draw() {
    for art in ["aurora", "mesh", "grid", "dots", "waves", "beams"] {
        assert!(page(move || formset!("Cover", cover: art, field!("A"))).contains(&format!("data-art=\"{art}\"")));
    }
    let made = page(|| {
        formset!("Head", cover: "/a.png", eyebrow: "First", badge: "New", step: 2, tools: btn!("Go"), help: "Because", learn: "/docs", learn_text: "Guides", level: 4,
            progress: 0.6, actions_text: "Last", align: "between", actions: btn!("Save"), field!("A"))
    });
    for part in ["src=\"/a.png\"", "First", "New", "Because", "Guides", "<h4", "60% done", "data-align=\"between\"", "Last"] {
        assert!(made.contains(part), "{part}");
    }
}

#[test]
fn messages_find_their_fields() {
    let made = page(|| {
        formset!("Card", errors: [("Number", "was declined"), ("cvc", "is short"), ("Nothing", "is odd")], good: "Saved", warn: "Soon", note: "Note",
            field!("Number", id: "num"), field!("Code", name: "cvc", id: "cvc-field"))
    });
    assert!(made.contains("href=\"#num\"") && made.contains("Number: was declined") && made.contains("href=\"#cvc-field\"") && made.contains("Code: is short"));
    assert!(made.contains("3 things need a look") && made.contains("is odd"));
    assert_eq!(bare(&made).matches("aria-invalid=\"true\"").count(), 2);
    assert!(made.contains("aria-describedby=\"num-why\"") && made.contains("id=\"num-why\""));
}

#[test]
fn readonly_and_lock_reach_the_fields() {
    let made = bare(&page(|| formset!("Still", readonly, field!("Name", value: "Ana"), check!("Yes"), textbox!("About"))));
    assert!(made.matches(" readonly").count() >= 2 && made.contains(" disabled"));
    assert_eq!((stiff("input", Some("hidden")), stiff("input", Some("range")), stiff("input", None), stiff("p", None)), (None, Some("disabled"), Some("readonly"), None));
    let made = page(|| formset!("Domain", lock: "Pro only", lock_title: "Upgrade", unlock: btn!("Plans"), field!("Domain")));
    assert!(made.contains(" inert") && made.contains("Pro only") && made.contains("Upgrade") && made.contains("Plans"));
    assert!(!page(|| formset!("Domain", lock: false, field!("Domain"))).contains("ot-fs-veil\""));
}

#[test]
fn closed_sections_turn_their_fields_off() {
    let shut = bare(&page(|| formset!("Ship", switch, field!("Street", required))));
    assert!(shut.contains("role=\"switch\"") && shut.contains(" inert") && shut.contains(" disabled"));
    let open = bare(&page(|| formset!("Ship", switch, bind: state(true), field!("Street", required))));
    assert!(open.contains(" checked") && !open.contains(" inert"));
    let fold = bare(&page(|| formset!("Pay", fold, open: true, group: "pay", field!("Card"))));
    assert!(fold.contains("<details") && fold.contains(" open") && fold.contains("name=\"pay\""));
    let bound = bare(&page(|| formset!("Pay", fold, bind: state(false), field!("Card"))));
    assert!(bound.contains("aria-expanded=\"false\"") && !bound.contains("<details"));
}

#[test]
fn a_step_is_checked_before_the_next_one() {
    let mut hand = Hand::flow(&["steps"], |p| {
        p.moved = Some(bell(|at: usize| hear(format!("step {at}"))));
        p.finish = Some(runner(|| hear("finish")));
        p.mark = Some(bell(|all: Vec<String>| hear(format!("mark {}", all.join(",")))));
    });
    hand.act(Deed::Bad("f-Email".into()));
    assert!(heard().is_empty());
    let deeds = hand.act(Deed::Submit);
    assert_eq!((hand.now.at, hand.note(), deeds.focus.as_deref()), (0, "Email needs a look", Some("f-Email")));
    assert_eq!(heard(), ["mark f-Email"]);
    hand.act(Deed::Good("f-Email".into()));
    assert_eq!((hand.note(), heard()), ("", vec!["mark ".to_string()]));
    let deeds = hand.act(Deed::Submit);
    assert_eq!((hand.now.at, deeds.focus.as_deref()), (1, Some("f-Note")));
    hand.act(Deed::Submit);
    assert_eq!(hand.now.at, 1);
    hand.act(Deed::Settled);
    hand.step(Deed::Submit);
    hand.act(Deed::Bad("f-Card".into()));
    hand.step(Deed::Submit);
    assert_eq!((hand.now.at, hand.note()), (2, "Card needs a look"));
    hand.act(Deed::Good("f-Card".into()));
    hand.act(Deed::Submit);
    assert_eq!(heard(), ["step 1", "step 2", "mark f-Card", "mark ", "finish"]);
}

#[test]
fn back_skip_and_jumps_keep_the_way() {
    let mut hand = Hand::flow(&["steps", "review"], |_| {});
    hand.act(Deed::Go(2));
    assert_eq!(hand.now.at, 0);
    hand.step(Deed::Submit);
    hand.step(Deed::Skip);
    assert_eq!((hand.now.at, hand.mind.sect.skipped.clone()), (2, vec![1]));
    hand.step(Deed::Back);
    hand.step(Deed::Go(0));
    assert_eq!((hand.now.at, hand.mind.sect.back), (0, true));
    hand.step(Deed::Go(2));
    assert_eq!(hand.now.at, 2);
    hand.step(Deed::Submit);
    assert_eq!((hand.now.at, hand.mind.said.as_str()), (3, "Step 4 of 4: Review"));
    hand.act(Deed::Bad("f-Email".into()));
    hand.step(Deed::Submit);
    assert_eq!((hand.now.at, hand.note()), (0, "Email needs a look"));
    let mut free = Hand::flow(&["steps", "free"], |_| {});
    free.act(Deed::Go(2));
    assert_eq!(free.now.at, 2);
}

#[test]
fn your_own_check_can_stop_a_step() {
    let mut hand = Hand::flow(&["steps"], |p| p.check = Some(judge(|at| if at == 0 { Some("Not yet") } else { None })));
    hand.act(Deed::Submit);
    assert_eq!((hand.now.at, hand.note()), (0, "Not yet"));
    let mut busy = Hand::flow(&["steps", "busy"], |_| {});
    busy.act(Deed::Submit);
    assert_eq!(busy.now.at, 0);
}

#[test]
fn steps_and_rows_are_remembered() {
    let mut hand = Hand::flow(&["steps"], |p| p.remember = Some("k".into()));
    hand.step(Deed::Submit);
    let saved = hand.kit.save(&hand.mind, &hand.now);
    let mut mind = Mind::default();
    let back = hand.kit.load(&mut mind, &saved);
    assert_eq!((back.at, mind.sect.seen), (1, 1));
    assert_eq!(hand.kit.load(&mut mind, "0 99 99\n").at, 2);
    assert_eq!(hand.kit.load(&mut mind, "nonsense"), Now::default());
    let rows = entries([[("who", "Ana\tRay"), ("about", "one\ntwo \\n")]]);
    let again = recalled(&written(&rows));
    assert_eq!((again.len(), again[0].get("who"), again[0].get("about")), (1, "Ana\tRay", "one\ntwo \\n"));
}

#[test]
fn tabs_follow_the_keys_and_saving_finds_the_fault() {
    let mut hand = Hand::flow(&["tabs"], |p| p.save = Some(runner(|| hear("save"))));
    hand.key(Deed::Tab(0), "ArrowLeft");
    assert_eq!(hand.now.at, 2);
    hand.key(Deed::Tab(2), "ArrowRight");
    assert_eq!(hand.now.at, 0);
    let deeds = hand.key(Deed::Tab(0), "End");
    assert_eq!((hand.now.at, deeds.focus.as_deref()), (2, Some("formset-o1-t2")));
    hand.key(Deed::Tab(2), "x");
    assert_eq!(hand.now.at, 2);
    hand.act(Deed::Bad("f-Email".into()));
    let deeds = hand.act(Deed::Save);
    assert_eq!((hand.now.at, hand.note(), deeds.focus.as_deref()), (0, "Email needs a look", Some("f-Email")));
    assert!(heard().is_empty());
    hand.act(Deed::Good("f-Email".into()));
    hand.act(Deed::Save);
    assert_eq!(heard(), ["save"]);
}

#[test]
fn an_accordion_opens_one_and_can_close_it() {
    let mut hand = Hand::flow(&["accordion"], |_| {});
    hand.act(Deed::Fold(1));
    assert_eq!((hand.now.at, hand.mind.sect.shut), (1, false));
    hand.act(Deed::Fold(1));
    assert!(hand.mind.sect.shut);
    hand.act(Deed::Fold(2));
    assert_eq!((hand.now.at, hand.mind.sect.shut), (2, false));
}

#[test]
fn rows_are_added_removed_and_brought_back() {
    let mut hand = Hand::rows(&[], &["Ana", "Ben"], |p| {
        p.item = Some("Person".into());
        p.max = Some(3.into());
        p.min = Some(1.into());
        p.landing = Some("next".into());
    });
    let deeds = hand.act(Deed::Add);
    assert_eq!((hand.all().as_str(), deeds.focus.as_deref(), hand.mind.said.as_str()), ("Ana|Ben|", Some("next"), "Person 3 added"));
    hand.act(Deed::Add);
    assert_eq!((hand.now.rows.len(), hand.note()), (3, "3 is the most you can add"));
    hand.take(2);
    assert!(hand.mind.sect.gone.is_none());
    hand.take(0);
    assert_eq!(hand.all(), "Ben");
    let left = hand.id(0);
    hand.act(Deed::Take(left));
    assert_eq!((hand.all().as_str(), hand.note()), ("Ben", "Keep at least 1"));
    hand.act(Deed::Regret);
    assert_eq!((hand.all().as_str(), hand.mind.said.as_str()), ("Ana|Ben", "Person is back"));
    let first = hand.id(0);
    hand.act(Deed::Twin(first));
    assert_eq!(hand.all(), "Ana|Ana|Ben");
    assert_ne!(hand.id(0), hand.id(1));
}

#[test]
fn an_old_undo_is_forgotten_and_a_new_one_stays() {
    let mut hand = Hand::rows(&[], &["Ana", "Ben", "Cy"], |_| {});
    hand.take(0);
    let old = hand.mind.stamp;
    hand.take(0);
    hand.act(Deed::Forget(old));
    assert!(hand.mind.sect.gone.is_some());
    let new = hand.mind.stamp;
    hand.act(Deed::Forget(new));
    assert!(hand.mind.sect.gone.is_none());
}

#[test]
fn rows_move_by_key_button_and_pointer() {
    let mut hand = Hand::rows(&["sortable"], &["a", "b", "c"], |_| {});
    let a = hand.id(0);
    hand.key(Deed::Key(a), "ArrowDown");
    assert_eq!(hand.all(), "b|a|c");
    hand.key(Deed::Key(a), "End");
    assert_eq!(hand.all(), "b|c|a");
    hand.key(Deed::Key(a), "ArrowDown");
    assert_eq!(hand.all(), "b|c|a");
    hand.key(Deed::Key(a), "Home");
    assert_eq!(hand.all(), "a|b|c");
    hand.act(Deed::Tap(a));
    assert_eq!(hand.mind.sect.lifted, Some(a));
    hand.act(Deed::Shift(a, true));
    hand.act(Deed::Shift(a, false));
    hand.act(Deed::Shift(a, false));
    assert_eq!(hand.all(), "a|b|c");
    hand.key(Deed::Key(a), "Escape");
    assert_eq!(hand.mind.sect.lifted, None);
    let c = hand.id(2);
    hand.with(Deed::Grab(a), Press { buttons: 1, ..Press::default() });
    hand.with(Deed::Over(c), Press { buttons: 1, ..Press::default() });
    assert_eq!(hand.all(), "b|c|a");
    hand.act(Deed::Drop);
    hand.act(Deed::Tap(a));
    assert_eq!((hand.mind.sect.lifted, hand.mind.sect.drag.is_none()), (None, true));
    hand.with(Deed::Over(c), Press { buttons: 1, ..Press::default() });
    assert_eq!(hand.all(), "b|c|a");
}

#[test]
fn switches_and_added_sections_tell_and_undo() {
    let mut hand = Hand::new(&["addable"], |p| {
        p.title = Some("Tax".into());
        p.sights = Some(vec![sight("", false, &[("Number", false)])]);
        p.toggled = Some(bell(hear));
    });
    let deeds = hand.act(Deed::Open);
    assert_eq!((hand.now.on, deeds.focus.as_deref(), hand.mind.said.as_str()), (true, Some("f-Number"), "Tax added"));
    let deeds = hand.act(Deed::Shut);
    assert_eq!((hand.now.on, deeds.focus.as_deref(), hand.mind.sect.regret), (false, Some("formset-o1-add"), true));
    hand.act(Deed::Regret);
    assert_eq!((hand.now.on, hand.mind.sect.regret, heard()), (true, false, vec!["true".into(), "false".into(), "true".into()]));
    let mut off = Hand::new(&["switch", "disabled"], |_| {});
    off.act(Deed::Flip);
    assert!(!off.now.on);
}

#[test]
fn the_last_screen_can_start_again() {
    let mut p = Formset::<()> { kids: vec![(); 3], sights: Some(three()), thanks: Some(()), ..Formset::default() };
    p.look.set_in("steps", Formset::<()>::WORDS);
    let mut hand = Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now: Now { at: 2, ..Now::default() } };
    hand.act(Deed::Submit);
    assert!(hand.mind.sect.over);
    hand.act(Deed::Submit);
    let deeds = hand.act(Deed::Again);
    assert_eq!((hand.mind.sect.over, hand.now.at, deeds.focus.as_deref()), (false, 0, Some("f-Email")));
}

#[test]
fn entries_hold_every_kind_of_value() {
    let mut row = Entry::from([("name", "Ana"), ("age", " 41.5 "), ("on", "true"), ("tags", "a\nb")]);
    assert_eq!((row.get("name"), row.number("age"), row.on("on"), row.list("tags")), ("Ana", 41.5, true, vec!["a".to_string(), "b".into()]));
    assert_eq!((row.get("none"), row.number("name"), row.on("none"), row.list("none").len()), ("", 0.0, false, 0));
    row.set("name", "Ben");
    row = row.with("new", "x");
    assert_eq!((row.get("name"), row.pairs().len(), row.is_empty(), Entry::new().is_empty()), ("Ben", 5, false, true));
    let mut all = vec![row.clone(), row];
    assert!(settled(&mut all, 3) && all.len() == 3 && all[0].id() != all[1].id());
    assert!(!settled(&mut all, 3));
}

#[test]
fn typed_values_go_to_their_own_row() {
    let all = entries([[("who", "a")], [("who", "b")]]);
    let next = blend(&all, vec![(all[1].id(), "who".into(), "z".into()), (0, "who".into(), "lost".into())]);
    assert_eq!(next.map(|rows| rows.iter().map(|row| row.get("who").to_string()).collect::<String>()), Some("az".into()));
    assert!(blend(&all, vec![(all[0].id(), "who".into(), "a".into())]).is_none());
}

#[test]
fn seats_stay_with_their_rows() {
    let mut pool = Pool::new(3);
    let all = entries([[("n", "a")], [("n", "b")], [("n", "c")]]);
    pool.seat(&all[..2]);
    let kept = pool.at(all[1].id());
    pool.seat(&all[1..]);
    assert_eq!((pool.at(all[1].id()), pool.at(all[0].id())), (kept, None));
    assert_eq!(pool.next().map(|at| pool.who(at)), Some(0));
    assert_eq!((pool.len(), pool.is_empty()), (3, false));
}

#[test]
fn drafts_leave_out_secrets_and_come_back() {
    let found = |name: &str, kind: &str, value: &str, on: bool| Found { id: name.into(), name: name.into(), kind: kind.into(), value: value.into(), on, ..Found::default() };
    let mut card = found("card", "text", "4242", false);
    card.secret = true;
    let old = [found("name", "text", "", false), found("news", "checkbox", "on", false), card.clone()];
    let now = [found("name", "text", "Ana\tR\nx", false), found("news", "checkbox", "on", true), card];
    let text = packed(&now);
    assert!(!text.contains("4242"));
    let back = unpacked(&text, &old);
    assert_eq!((back.len(), back[0].value.as_str(), back[1].on), (2, "Ana\tR\nx", true));
    assert_eq!(changed(&old, &now).iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["name", "news"]);
    assert!(unpacked("junk", &old).is_empty());
}

#[test]
fn required_fields_are_counted_once() {
    let radio = |id: &str| Found { id: id.into(), name: "size".into(), kind: "radio".into(), must: true, live: true, ..Found::default() };
    let button = Found { id: "pick".into(), kind: "button".into(), must: true, ..Found::default() };
    let count = tally(&[radio("a"), radio("b"), button, Found::default()]);
    assert_eq!((count.total, count.empty, count.picks.len()), (2, 1, 1));
}

#[test]
fn typed_radios_replace_each_other() {
    let radio = |id: &str| Typed::new("input", "radio", id.into(), "size".into(), id.into()).expect("a radio with an id");
    let all = radio("a").heard(Vec::new(), "a".into(), true);
    let all = radio("b").heard(all, "b".into(), true);
    assert_eq!((all.len(), radio("a").told(&all).map(|one| one.on), radio("b").told(&all).map(|one| one.on)), (1, Some(false), Some(true)));
    assert!(Typed::new("input", "file", "x".into(), String::new(), String::new()).is_none());
    assert!(Typed::new("input", "text", String::new(), String::new(), String::new()).is_none());
}

#[test]
fn rows_draw_with_names_and_limits() {
    let made = bare(&page(|| {
        formset!("Guests", min: 2, name: "guest", item: "Guest", sortable, copies, numbered,
            row: |row| [field!("Name", bind: row.text("who"), name: row.name("who")), switch!("Vegan", bind: row.on("vegan"))])
    }));
    assert!(made.contains("name=\"guest[0][who]\"") && made.contains("name=\"guest[1][who]\"") && !made.contains("guest[2]"));
    assert!(made.contains("Remove Guest 1") && made.contains("Copy Guest 2") && made.contains("Move Guest 2"));
    let none = bare(&page(|| formset!("Guests", empty: "Nobody", row: |row| [field!("Name", bind: row.text("who"))])));
    assert!(none.contains("Nobody") && none.contains("Add row"));
}

#[test]
fn mixed_fields_and_two_on_a_page_do_not_clash() {
    let made = page(|| {
        div![
            formset!("One", steps, review, formset!("A", radios!("Size", options: ["S", "M"], value: "M"), selectbox!("Role", options: ["Owner"], value: "Owner")), formset!("B", check!("Agree", checked))),
            formset!("Two", steps, formset!("A", field!("Name"))),
        ]
    });
    let shown = bare(&made);
    assert!(shown.contains("<dt>Size</dt>") && shown.contains("<dd>M</dd>") && shown.contains("<dd>Yes</dd>"), "{shown}");
}
