#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::link::{encode, site, Go, Trip};
use otttter_components::*;

fn html(view: fn() -> Node) -> String {
    otttter_reactivity::Scope::new().render(view).to_string()
}

#[test]
fn a_plain_link_stays_plain() {
    let page = html(|| linkto!("Docs", "/docs"));
    assert!(page.contains("href=\"/docs\"") && page.contains(">Docs</a>"), "{page}");
    for extra in ["<style", "<span", "data-link", "data-fx", "tabindex", "role="] {
        assert!(!page.contains(extra), "{extra} in {page}");
    }
}

#[test]
fn a_style_brings_only_its_own_css() {
    let page = html(|| linkto!("Docs", "/docs", slide));
    assert!(page.contains("data-link=\"slide\"") && page.contains("ot-k-slide"), "{page}");
    assert!(page.contains("prefers-reduced-motion:no-preference") && !page.contains("ot-k-wave"), "{page}");
    assert!(page.contains("[aria-current=page]"), "{page}");
}

#[test]
fn always_draws_the_line_without_a_pointer() {
    let page = html(|| linkto!("Docs", "/docs", marker, always));
    assert!(page.contains("[data-link~=marker]{background-size:100% 52%}"), "{page}");
}

#[test]
fn pace_and_thickness_become_classes() {
    let page = html(|| linkto!("Docs", "/docs", center, speed: 0.8, thick: 3));
    assert!(page.contains("[--ot-speed:0.8s]") && page.contains("[--ot-w:3px]"), "{page}");
}

#[test]
fn looks_turn_a_link_into_a_chip() {
    let page = html(|| linkto!("Docs", "/docs", soft, sky));
    assert!(page.contains("bg-sky-500/12") && page.contains("rounded-full"), "{page}");
}

#[test]
fn addresses_are_built_and_encoded() {
    let mail = html(|| linkto!("Write", email: "hi@example.com", subject: "Hi & bye", message: "a b"));
    assert!(mail.contains("mailto:hi@example.com?subject=Hi%20%26%20bye&amp;body=a%20b"), "{mail}");
    assert!(html(|| linkto!(phone: "+1 (555) 010-99")).contains("href=\"tel:+155501099\""));
    assert!(html(|| linkto!(phone: "+1 (555) 010-99")).contains("+1 (555) 010-99</a>"));
    assert!(html(|| linkto!("Text us", sms: "555 01", message: "Hello")).contains("sms:55501?body=Hello"));
    let chat = html(|| linkto!("Chat", whatsapp: "+44 20 1", message: "Hé"));
    assert!(chat.contains("https://wa.me/44201?text=H%C3%A9") && chat.contains("noopener noreferrer"), "{chat}");
    assert!(html(|| linkto!("Find us", map: "Lake Bled")).contains("query=Lake%20Bled"));
    assert_eq!(encode("a/b?c"), "a%2Fb%3Fc");
}

#[test]
fn rel_words_join_the_safe_ones() {
    assert!(html(|| linkto!("Ad", "https://example.com", rel: "sponsored")).contains("rel=\"noopener noreferrer sponsored\""));
    assert!(html(|| linkto!("Ad", "/ad", rel: "nofollow")).contains("rel=\"nofollow\""));
}

#[test]
fn a_disabled_link_goes_nowhere() {
    for page in [html(|| linkto!("Docs", "/docs", disabled)), html(|| linkto!("Docs", "/docs", disabled, arrow)), html(|| linkto!("Docs", "/docs", disabled, leave: "Bye"))] {
        assert!(!page.contains("href=") && page.contains("aria-disabled=\"true\""), "{page}");
    }
    assert!(html(|| linkto!("Docs", "/docs", disabled: false)).contains("href=\"/docs\""));
}

#[test]
fn a_preview_is_read_as_a_description() {
    let page = html(|| linkto!("Guide", "https://www.otttter.com/docs", preview: "The guide", preview_text: "Ten steps"));
    assert!(page.contains("aria-description=\"The guide. Ten steps\"") && page.contains(">otttter.com<"), "{page}");
    assert!(page.contains("data-link=\"peek\""), "{page}");
    assert_eq!(site("https://www.a.io/b?c"), "a.io");
}

#[test]
fn a_card_shows_its_parts() {
    let page = html(|| linkto!("Components", "/docs", card, sub: "170 parts", badge: "New", arrow, icon: icons::package()));
    for part in ["170 parts", ">New<", "data-go=\"side\"", "ot-icon", "rounded-2xl"] {
        assert!(page.contains(part), "{part} in {page}");
    }
}

#[test]
fn rolling_words_are_read_once() {
    let page = html(|| linkto!("Docs", "/docs", roll));
    assert_eq!(page.matches("Docs").count(), 2);
    assert!(page.contains("aria-hidden=\"true\">Docs") && page.contains(".ot-roll{"), "{page}");
}

#[test]
fn links_that_act_keep_their_address_until_the_page_is_awake() {
    let page = html(|| linkto!("crates.io", "https://crates.io", leave: "You are leaving."));
    assert!(page.contains("href=\"https://crates.io\"") && !page.contains("role=\"link\""), "{page}");
}

#[test]
fn leaving_asks_first() {
    let trip = Trip { asks: true, ..Trip::default() };
    assert!(trip.opens(Go::Asleep) && !trip.opens(Go::Idle) && trip.opens(Go::Asking));
    assert_eq!(trip.tick(Go::Asking), (Go::Idle, false));
    assert_eq!(trip.first(), Go::Idle);
}

#[test]
fn copying_never_navigates() {
    let trip = Trip { copies: true, ..Trip::default() };
    assert!([Go::Idle, Go::Copied, Go::Missed].iter().all(|step| !trip.opens(*step)));
}

#[test]
fn the_countdown_waits_for_the_pointer() {
    let trip = Trip { auto: 2, ..Trip::default() };
    assert_eq!(trip.first(), Go::Counting(2));
    assert_eq!(trip.tick(Go::Counting(2)), (Go::Counting(1), false));
    assert_eq!(trip.tick(Go::Counting(1)), (Go::Idle, true));
    assert_eq!(trip.rest(Go::Counting(2), true), Go::Paused(2));
    assert_eq!(trip.rest(Go::Paused(2), false), Go::Counting(2));
    assert_eq!(trip.wait(Go::Paused(2)), None);
}
