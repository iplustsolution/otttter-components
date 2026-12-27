#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::bar::{arrow, beside, way, Chosen};
use otttter_components::kit::press::{absolute, shown_keys, spoken_keys, Choice, Plan, Step};
use otttter_components::*;

const OFF: &str = "type=\"button\" disabled";

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn html(&self) -> String {
        self.scope.render(self.view).to_string()
    }

    fn send(&self, name: &str, event: Event) -> String {
        let node = self.scope.render(self.view);
        find(&node, name).expect("a handler").call(event);
        self.html()
    }

    fn click(&self) -> String {
        self.send("click", Event::default())
    }
}

fn find(node: &Node, name: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => attrs
            .iter()
            .find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == name => Some(found.clone()),
                _ => None,
            })
            .or_else(|| children.iter().find_map(|child| find(child, name))),
        Node::Fragment(children) => children.iter().find_map(|child| find(child, name)),
        _ => None,
    }
}

fn key(key: &str) -> Event {
    Event { key: key.into(), ..Event::default() }
}

fn html(view: fn() -> Node) -> String {
    Live::new(view).html()
}

#[test]
fn a_plain_button_carries_nothing_it_does_not_use() {
    let plain = html(|| btn!("Save", primary, onclick: move || ()));
    for extra in ["<style", "data-fx", "data-phase", "ot-", "aria-description", "role=\"status\""] {
        assert!(!plain.contains(extra), "{extra} in {plain}");
    }
}

#[test]
fn a_group_brings_a_style_only_when_it_needs_one() {
    let plain = html(|| btns!(btn!("A"), btn!("B")));
    assert!(plain.starts_with("<div") && !plain.contains("<style") && !plain.contains("data-bar"), "{plain}");
    let view = html(|| btns!(btn!("A"), btn!("B"), glide, appear, label: "Pages"));
    assert!(view.contains("data-bar=\"glide appear\"") && view.contains("ot-slide") && view.contains("aria-label=\"Pages\"") && !view.contains("~=dock"), "{view}");
    assert_eq!(html(|| btns!(btn!("A"), btn!("B"), disabled)).matches(" disabled").count() - html(|| btns!(btn!("A"), btn!("B"))).matches(" disabled").count(), 2);
}

#[test]
fn a_bound_group_remembers_the_chosen_button() {
    let live = Live::new(|| {
        let at = state(1usize);
        btns!(btn!("A"), btn!("B"), bind: at)
    });
    let order = |html: String| html.split("aria-pressed=\"").skip(1).map(|rest| rest.starts_with("true")).collect::<Vec<_>>();
    assert_eq!(order(live.html()), [false, true]);
    assert_eq!(order(live.click()), [true, false]);
}

#[test]
fn a_group_can_hold_one_choice_none_or_many() {
    assert_eq!((2usize.pressed(1), Some(1usize).pressed(1), None::<usize>.pressed(1)), (1, None, Some(1)));
    assert_eq!((vec![0usize, 2].pressed(1), vec![0usize, 2].pressed(2)), (vec![0, 1, 2], vec![0]));
    assert_eq!((usize::load("1", 3), usize::load("3", 3), usize::load("x", 3)), (Some(1), None, None));
    assert_eq!((Vec::<usize>::load("0,2", 3), Vec::<usize>::load("", 3), Option::<usize>::load("", 3)), (Some(vec![0, 2]), Some(vec![]), Some(None)));
    let many = html(|| {
        let on = state(vec![0usize, 2]);
        btns!(btn!("A"), btn!("B"), btn!("C"), bind: on)
    });
    assert_eq!(many.matches("aria-pressed=\"true\"").count(), 2);
}

#[test]
fn arrows_skip_what_is_off_and_go_around() {
    let can = [true, false, true];
    assert_eq!((arrow("ArrowRight", 0, &can), arrow("ArrowRight", 2, &can), arrow("ArrowLeft", 0, &can)), (Some(2), Some(0), Some(2)));
    assert_eq!((arrow("Home", 2, &can), arrow("End", 0, &can), arrow("a", 0, &can), beside(0, true, &[true])), (Some(0), Some(2), None, None));
    assert_eq!((way((Some(0), ""), Some(2)).1, way((Some(2), "on"), Some(1)).1, way((Some(1), "back"), Some(1)).1), ("on", "back", "back"));
    let live = Live::new(|| {
        let at = state(0usize);
        btns!(btn!("A"), btn!("B", disabled), btn!("C"), bind: at, label: "Letters")
    });
    let next = live.send("keydown", Event { key: "ArrowRight".into(), ..Event::default() });
    assert!(next.contains("data-way=\"on\"") && next.rsplit("aria-pressed=\"").next().is_some_and(|last| last.starts_with("true")), "{next}");
}

#[test]
fn a_long_group_hides_the_rest_until_asked() {
    let live = Live::new(|| btns!(btn!("A"), btn!("B"), btn!("C"), more: 1));
    let first = live.html();
    assert!(first.matches(" hidden").count() == 2 && first.contains("+2") && first.contains("aria-label=\"Show 2 more\""), "{first}");
    let open = live.click();
    assert!(!open.contains(" hidden") && open.contains("aria-expanded=\"true\""), "{open}");
}

#[test]
fn a_group_takes_its_frame_highlight_and_measures() {
    let view = html(|| btns!(btn!("A", ghost), btn!("B", ghost), glide, glass, violet, highlight: "glow", speed: 0.6, gap: 6, columns: 2));
    for wanted in ["backdrop-blur-xl", "data-slide=\"glow\"", "[--ot-speed:0.6s]", "gap-[6px]", "repeat(2,minmax(0,1fr))"] {
        assert!(view.contains(wanted), "{wanted} in {view}");
    }
    assert!(!view.contains("gap-1 "), "{view}");
}

#[test]
fn an_effect_brings_only_its_own_style_and_one_element() {
    let view = html(|| btn!("Go", ripple));
    assert!(view.starts_with("<button") && view.contains("data-fx=\"ripple\"") && view.contains("ot-wave") && !view.contains("ot-turn"), "{view}");
    assert_eq!(view.matches("<i>").count(), 15);
}

#[test]
fn the_shared_style_never_beats_the_style_of_an_effect_on_another_button() {
    for name in otttter_components::kit::fx::WORDS {
        let css = otttter_components::kit::fx::css(&[name]).expect("a style");
        assert!(css.contains(":where(.ot-l){") && !css.contains("}.ot-l{"), "{css}");
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{name}");
    }
}

#[test]
fn a_shine_that_would_cut_a_badge_is_drawn_as_a_layer() {
    assert!(html(|| btn!("Go", shine)).contains("overflow-hidden"));
    let both = html(|| btn!("Go", shine, badge: 2));
    assert!(both.contains("ot-glint") && !both.contains("overflow-hidden"), "{both}");
    assert!(html(|| btn!("Go", touch, shine)).contains("ot-glint"));
}

#[test]
fn every_word_and_setting_shows_when_it_is_the_only_one() {
    type Case = (&'static str, fn() -> Node);
    let alone: [Case; 12] = [
        ("Up to 10", || btn!("Go", sub: "Up to 10")),
        ("/ada.jpg", || btn!("Go", picture: "/ada.jpg")),
        (">7<", || btn!("Go", badge: 7)),
        (">S<", || btn!("Go", keys: "S")),
        ("A hint", || btn!("Go", tip: "A hint")),
        ("download=\"a.pdf\"", || btn!("Go", href: "/a", download: "a.pdf")),
        ("data-phase=\"done\"", || btn!("Go", done: true)),
        ("data-phase=\"failed\"", || btn!("Go", failed: true)),
        ("grid-cols-[0fr]", || btn!("Go", expand)),
        ("bg-red-600", || btn!("Go", dot)),
        ("aria-label=\"Mail, 7\"", || iconbtn!(icons::mail(), label: "Mail", badge: 7)),
        ("whitespace-normal", || btn!("Go", wrap)),
    ];
    for (wanted, view) in alone {
        assert!(html(view).contains(wanted), "{wanted}");
    }
    assert!(!html(|| btn!("Go", wrap)).contains("truncate"));
    for word in otttter_components::kit::fx::WORDS {
        assert!(otttter_components::kit::Btn::<()>::WORDS.contains(&word));
    }
}

#[test]
fn a_theme_button_marks_itself_and_names_what_it_does() {
    let toggle = html(|| iconbtn!(theme: "toggle"));
    assert!(toggle.contains("data-theme-switch=\"") && toggle.contains("aria-label=\"Dark mode\"") && toggle.contains("aria-pressed=\"false\""), "{toggle}");
    assert!(toggle.contains("ot-sun") && toggle.contains("ot-moon") && !toggle.contains("ot-auto") && !toggle.contains("•"), "{toggle}");
    let cycle = html(|| iconbtn!(theme: "cycle"));
    assert!(cycle.contains("ot-auto") && cycle.contains("aria-label=\"Theme: system\"") && !cycle.contains("aria-pressed"), "{cycle}");
    assert!(html(|| iconbtn!(theme: "system")).contains("aria-pressed=\"true\""));
    assert!(html(|| iconbtn!(icons::sun(), label: "Day", theme: "light")).contains("aria-label=\"Day\""));
    assert!(!html(|| btn!("Dark", theme: "dark")).contains("aria-label"));
    assert!(!html(|| btn!("Save", bind: state(true))).contains("data-theme-switch"));
}

#[test]
fn a_theme_button_works_where_no_code_of_the_page_runs() {
    let wipe = html(|| iconbtn!(theme: "cycle", reveal: "wipe"));
    assert!(wipe.contains("data-theme-do=\"cycle\"") && wipe.contains("data-theme-reveal=\"wipe\""), "{wipe}");
    assert!(html(|| btn!("Dark", theme: "dark")).contains("data-theme-do=\"dark\""));
    assert!(!html(|| btn!("Dark", theme: "dark", confirm: "Sure?")).contains("data-theme-do"));
    assert!(!html(|| btn!("Save", bind: state(true))).contains("data-theme-do"));
}

#[test]
fn a_theme_button_still_runs_the_click_and_every_guard() {
    let live = Live::new(|| {
        let ran = state(false);
        div![iconbtn!(theme: "toggle", confirm: "Sure?", onclick: move || ran.set(true)), ran.get().then_some("ran")]
    });
    assert!(!live.click().contains(">ran") && live.click().contains("ran</div>"));
}

#[test]
fn every_theme_choice_leads_to_the_right_theme() {
    let next = |name: &str, chosen: &str, dark: bool| Choice::of(name).next(chosen, dark);
    assert_eq!([next("toggle", "system", true), next("toggle", "light", false)], ["light", "dark"]);
    assert_eq!([next("cycle", "system", true), next("cycle", "light", false), next("cycle", "dark", true)], ["light", "dark", "system"]);
    assert_eq!([next("light", "dark", true), next("dark", "dark", true), next("system", "dark", true)], ["light", "dark", "system"]);
}

#[test]
fn an_icon_moves_as_asked_and_an_unknown_motion_does_nothing() {
    let spin = html(|| iconbtn!(icons::settings(), label: "Settings", motion: "spin"));
    assert!(spin.contains("data-motion=\"spin\"") && spin.contains("@keyframes ot-m-spin") && !spin.contains("infinite"), "{spin}");
    assert!(html(|| iconbtn!(icons::bell(), label: "Bell", motion: "swing", always)).contains("infinite"));
    let still = html(|| iconbtn!(icons::bell(), label: "Bell", motion: "fly"));
    assert!(!still.contains("data-motion") && !still.contains("<style"), "{still}");
}

#[test]
fn two_icons_change_places_and_a_ring_goes_around() {
    let swap = html(|| iconbtn!(icons::play(), label: "Play", swap: icons::pause(), pressed: false));
    assert!(swap.contains("ot-off") && swap.contains("ot-on") && !swap.contains("aria-pressed:ring-2"), "{swap}");
    let ring = html(|| iconbtn!(icons::upload(), label: "Upload", progress: 50, ring));
    assert!(ring.contains("stroke-dashoffset=\"59.1\"") && ring.contains("<circle") && ring.contains("rounded-full"), "{ring}");
}

#[test]
fn a_new_count_replays_the_bump() {
    assert!(html(|| btn!("Mail", badge: 3)).contains("data-pace=\"odd\"") && html(|| btn!("Mail", badge: 4)).contains("data-pace=\"even\""));
}

#[test]
fn progress_fills_the_button_and_stops_clicks_until_it_ends() {
    let half = html(|| btn!("Upload", progress: 40));
    assert!(half.contains("40%") && half.contains("stroke-dashoffset=\"60.0\"") && half.contains(OFF), "{half}");
    for idle in [html(|| btn!("Upload", progress: 0)), html(|| btn!("Upload", progress: 100))] {
        assert!(!idle.contains(OFF) && idle.contains("stroke-dashoffset=\"100.0\""), "{idle}");
    }
}

#[test]
fn a_question_needs_a_second_press() {
    let live = Live::new(|| {
        let left = state(false);
        div![btn!("Leave", confirm: "Really leave?", onclick: move || left.set(true)), left.get().then_some("gone")]
    });
    let asked = live.click();
    assert!(asked.contains("Really leave?") && !asked.contains("gone"), "{asked}");
    let left = live.click();
    assert!(left.contains("gone") && !left.contains("Really leave?"), "{left}");
}

#[test]
fn every_class_of_a_later_step_is_in_the_first_render() {
    let views: [fn() -> Node; 6] = [
        || iconbtn!(theme: "toggle", undo: 5),
        || btn!("Leave", confirm: "Sure?"),
        || btn!("Archive", undo: 5),
        || btn!("Send", cooldown: 9),
        || btn!("Vote", once),
        || iconbtn!(icons::trash(), label: "Delete", confirm: "Sure?"),
    ];
    let classes = |html: &str| -> std::collections::BTreeSet<String> {
        html.split("class=\"").skip(1).flat_map(|rest| rest.split('"').next().unwrap_or_default().split_whitespace().map(str::to_string).collect::<Vec<_>>()).collect()
    };
    for view in views {
        let live = Live::new(view);
        let first = classes(&live.html());
        let later: Vec<String> = classes(&live.click()).difference(&first).filter(|class| !class.starts_with("ot-")).cloned().collect();
        assert!(later.is_empty(), "{later:?}");
    }
}

#[test]
fn an_undo_window_can_be_taken_back() {
    let live = Live::new(|| {
        let done = state(false);
        div![btn!("Archive", undo: 5, onclick: move || done.set(true)), done.get().then_some("filed")]
    });
    let waiting = live.click();
    assert!(waiting.contains("Undo") && waiting.contains("5s") && !waiting.contains("filed"), "{waiting}");
    let back = live.click();
    assert!(!back.contains("Undo") && !back.contains("filed"), "{back}");
}

#[test]
fn a_cooldown_runs_the_click_and_then_rests() {
    let live = Live::new(|| {
        let sent = state(0);
        div![btn!("Send code", cooldown: 30, onclick: move || sent.up()), "sent ", sent]
    });
    let first = live.click();
    assert!(first.contains("sent 1") && first.contains("30s") && first.contains(OFF), "{first}");
    assert!(live.click().contains("sent 1"));
}

#[test]
fn a_button_for_one_press_stays_done() {
    let live = Live::new(|| {
        let votes = state(0);
        div![btn!("Vote", once, done_text: "Voted", onclick: move || votes.up()), "votes ", votes]
    });
    let voted = live.click();
    assert!(voted.contains("Voted") && voted.contains("votes 1") && voted.contains("data-phase=\"done\""), "{voted}");
    assert!(live.click().contains("votes 1"));
}

#[test]
fn a_held_button_ignores_a_tap_and_asks_a_click_from_a_screen_reader() {
    let live = Live::new(|| {
        let gone = state(false);
        div![btn!("Delete", hold: 1.5, onclick: move || gone.set(true)), gone.get().then_some("removed")]
    });
    assert!(live.send("pointerdown", Event::default()).contains("data-phase=\"hold\""));
    assert!(!live.send("pointerup", Event::default()).contains("data-phase"));
    let tapped = live.click();
    assert!(!tapped.contains("removed") && !tapped.contains("Press again"), "{tapped}");
    assert!(live.click().contains("Press again to confirm"));
    assert!(live.click().contains("removed"));
}

#[test]
fn a_hold_works_from_the_keyboard() {
    let live = Live::new(|| btn!("Delete", hold: 1));
    assert!(!live.send("keydown", key("a")).contains("data-phase"));
    assert!(live.send("keydown", key("Enter")).contains("data-phase=\"hold\""));
    assert!(!live.send("keyup", key("Enter")).contains("data-phase"));
}

#[test]
fn a_bound_button_flips_its_state_and_still_runs_the_click() {
    let live = Live::new(|| {
        let on = state(false);
        let times = state(0);
        div![btn!("Follow", bind: on, onclick: move || times.up()), "times ", times]
    });
    assert!(live.html().contains("aria-pressed=\"false\""));
    let pressed = live.click();
    assert!(pressed.contains("aria-pressed=\"true\"") && pressed.contains("times 1"), "{pressed}");
}

#[test]
fn a_link_that_must_wait_is_a_button_and_other_links_stay_links() {
    assert!(html(|| btn!("Leave", href: "/bye", confirm: "Sure?")).starts_with("<button"));
    assert!(html(|| btn!("Docs", href: "/docs", hotkey: "mod+d")).starts_with("<a"));
}

#[test]
fn a_form_is_sent_only_when_the_question_is_answered() {
    let plan = Plan { ask: true, submit: true, ..Plan::default() };
    assert!(!plan.sends(Step::Idle) && plan.sends(Step::Asking));
    assert!(html(|| btn!("Pay", submit, confirm: "Pay now?")).contains("type=\"button\""));
    assert!(html(|| btn!("Pay", submit, no_double)).contains("type=\"submit\""));
    let held = Plan { hold: 900, submit: true, ..Plan::default() };
    assert_eq!(held.tick(Step::Holding), (Step::Ready, false));
    assert_eq!(held.click(Step::Ready, true), (Step::Idle, true));
}

#[test]
fn every_countdown_ends_where_it_should() {
    let undo = Plan { undo: 2, rest: 3, ..Plan::default() };
    assert_eq!(undo.tick(Step::Undoing(2)), (Step::Undoing(1), false));
    assert_eq!(undo.tick(Step::Undoing(1)), (Step::Resting(3), true));
    assert_eq!(undo.tick(Step::Resting(1)), (Step::Idle, false));
    let next = Plan { auto: 1, once: true, ..Plan::default() };
    assert_eq!(next.first(), Step::Ticking(1));
    assert_eq!(next.tick(Step::Ticking(1)), (Step::Spent, true));
    let hold = Plan { hold: 500, undo: 4, ..Plan::default() };
    assert_eq!(hold.tick(Step::Holding), (Step::Undoing(4), false));
    assert_eq!(hold.click(Step::Undoing(4), true), (Step::Undoing(4), false));
    let more = Plan { repeat: true, ..Plan::default() };
    assert_eq!(more.down(Step::Idle), Some(Step::Repeating(0)));
    assert_eq!(more.tick(Step::Repeating(0)), (Step::Repeating(1), true));
    assert_eq!(more.tick(Step::Repeating(2)), (Step::Repeating(1), true));
    assert_eq!(more.up(Step::Repeating(1)), Some(Step::Idle));
}

#[test]
fn keys_and_addresses_read_well() {
    assert_eq!(shown_keys("mod+shift+k"), "⌘/Ctrl ⇧ K");
    assert_eq!(spoken_keys("mod+k"), "Meta+K Control+K");
    assert_eq!(spoken_keys("shift+n"), "Shift+N");
    assert_eq!(absolute("https://a.com/x?y=1", "/blog"), "https://a.com/blog");
    assert_eq!(absolute("https://a.com/x", ""), "https://a.com/x");
    assert_eq!(absolute("https://a.com/x", "https://b.com"), "https://b.com");
}
