#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::fab::{fills, Spot};
use otttter_components::*;

fn html(view: fn() -> Node) -> String {
    otttter_reactivity::Scope::new().render(view).to_string()
}

#[test]
fn a_plain_fab_is_a_round_named_button() {
    let page = html(|| fab!(label: "New post"));
    for part in ["<button", "aria-label=\"New post\"", "title=\"New post\"", "size-14", "rounded-full", "fixed", "right-4", "<svg"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    for extra in ["popovertarget", "data-dial=", "data-spot", "ot-fab-tip", "size-10"] {
        assert!(!page.contains(extra), "{extra} in {page}");
    }
}

#[test]
fn words_make_it_wide_and_your_classes_win() {
    let page = html(|| fab!("Compose", inline, class: "bg-black"));
    assert!(page.contains("px-6") && page.contains("Compose") && page.contains("bg-black") && !page.contains("bg-orange-700"), "{page}");
    assert!(html(|| fab!(label: "Help", href: "/support")).starts_with("<a "));
}

#[test]
fn actions_open_without_any_code() {
    let page = html(|| fab!(label: "Create", id: "make", fabitem!("Post"), fabitem!("Help", href: "/support")));
    assert!(page.contains("popovertarget=\"make\"") && page.contains("popover=\"auto\"") && page.contains("id=\"make\""), "{page}");
    assert!(page.contains("data-dial=\"column right\""), "{page}");
    assert_eq!(page.matches("popovertargetaction=\"hide\"").count(), 1);
    assert_eq!(page.matches("class=\"ot-item\"").count(), 2);
}

#[test]
fn the_shape_of_the_menu_brings_its_own_css() {
    let arc = html(|| fab!(label: "Fan", arc, left, spread: 120, icon: icons::share(), fabitem!("A"), fabitem!("B")));
    assert!(arc.contains("data-dial=\"arc left turns\"") && arc.contains("cos(") && arc.contains("[--ot-spread:120px]") && arc.contains("ot-fab-x"), "{arc}");
    let row = html(|| fab!(label: "Row", row, dim, fabitem!("A")));
    assert!(row.contains("data-dial=\"row right dim\"") && !row.contains("cos(") && row.contains("::before{content:\"\";position:fixed"), "{row}");
}

#[test]
fn other_content_becomes_a_panel() {
    let page = html(|| fab!("Chat", heading: "Talk to us", div![p!["Hello"], close!("Done")]));
    assert!(page.contains("data-dial=\"panel right\"") && page.contains("aria-label=\"Talk to us\"") && page.contains("rounded-2xl"), "{page}");
    assert!(page.contains("popovertargetaction=\"hide\""), "{page}");
    assert!(fills("div") && fills("form") && !fills("span") && !fills("strong"));
}

#[test]
fn places_follow_the_words() {
    assert!(html(|| fab!(label: "A", top, left)).contains("left-4"));
    assert!(html(|| fab!(label: "A", offset: 40)).contains("right-[40px]"));
    assert!(html(|| fab!(label: "A", raise: 60)).contains("bottom-[calc(84px+env(safe-area-inset-bottom))]"));
    let edge = html(|| fab!("Feedback", edge));
    assert!(edge.contains("right-0") && edge.contains("rounded-r-none") && edge.contains("top-1/2") && !edge.contains("<svg"), "{edge}");
}

#[test]
fn moving_parts_share_one_animation() {
    let page = html(|| fab!(label: "Top", on_scroll, hide_end, float));
    assert!(page.contains("animation:ot-f-show 1ms linear both,ot-f-hide 1ms linear forwards,ot-f-float 3.2s ease-in-out infinite"), "{page}");
    assert!(page.contains("animation-timeline:scroll(root),scroll(root),auto") && page.contains("prefers-reduced-motion:no-preference"), "{page}");
    assert!(page.contains("animation-play-state:running,running,paused"), "{page}");
    assert!(html(|| fab!("Top", on_scroll, shrink)).contains("animation:ot-f-show 1ms linear both,ot-f-tight 1ms linear both"));
    assert!(html(|| fab!(label: "More", blob, float, fabitem!("A"))).contains(">.ot-main{animation:ot-f-blob"));
}

#[test]
fn hints_are_descriptions() {
    let page = html(|| fab!(label: "Help", bubble: "Need a hand?"));
    assert!(page.contains("aria-description=\"Need a hand?\"") && page.contains("data-hello") && !page.contains("title="), "{page}");
    assert!(page.contains("data-side=\"right\""), "{page}");
    assert!(html(|| fab!(label: "Help", inline, tip: "Hi")).contains("data-side=\"center\""));
}

#[test]
fn the_button_engine_works_here() {
    let page = html(|| fab!(label: "Upload", progress: 40, badge: 3, ripple));
    assert!(page.contains("ot-round") && page.contains("ot-wave") && page.contains("Upload, 3") && page.contains("disabled"), "{page}");
    assert!(html(|| fab!(label: "Delete", hold: 1)).contains("ot-gauge"));
    assert!(html(|| fab!(theme: "toggle")).contains("data-theme-do"));
}

#[test]
fn a_dragged_button_snaps_to_the_near_side() {
    let start = Spot::default().grab((900.0, 700.0), (20.0, 20.0));
    assert!(!start.pull((903.0, 702.0)).moving());
    assert_eq!(start.pull((903.0, 702.0)).drop_in(1000.0, 800.0).rest, None);
    let moved = start.pull((200.0, 420.0));
    assert!(moved.moving() && moved.css("k").is_some_and(|css| css.contains("left:180px;top:400px")));
    let rest = moved.drop_in(1000.0, 800.0);
    assert_eq!(rest.rest, Some((true, 50.0)));
    assert_eq!(rest.save().as_deref(), Some("left 50.0"));
    assert_eq!(Spot::load("left 50.0"), Some(rest));
    assert!(Spot::load("left 500").is_none() && Spot::load("x").is_none() && Spot::default().css("k").is_none());
}
