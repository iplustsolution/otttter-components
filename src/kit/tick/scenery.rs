pub mod book;
pub mod css;
pub mod draw;
pub mod ghosts;
pub mod item;
pub mod live;
pub mod pen;
pub mod tongues;
pub mod words;

use crate::kit::alert;
use crate::kit::many_css::{hex, hue};
use crate::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scene {
    pub name: &'static str,
    pub words: &'static str,
    pub layers: &'static str,
}

const fn low(letter: u8) -> u8 {
    letter.to_ascii_lowercase()
}

const fn letter(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte >= 128
}

const fn begins(text: &[u8], at: usize, stems: &[u8], from: usize, to: usize) -> bool {
    let mut step = 0;
    while from + step < to {
        if at + step >= text.len() || low(text[at + step]) != stems[from + step] {
            return false;
        }
        step += 1;
    }
    to > from
}

const fn holds(text: &[u8], stems: &[u8]) -> bool {
    let mut from = 0;
    while from < stems.len() {
        let mut to = from;
        while to < stems.len() && stems[to] != b' ' {
            to += 1;
        }
        let mut at = 0;
        while at < text.len() {
            if (at == 0 || !letter(text[at - 1])) && begins(text, at, stems, from, to) {
                return true;
            }
            at += 1;
        }
        from = to + 1;
    }
    false
}

const fn same(one: &[u8], two: &[u8]) -> bool {
    one.len() == two.len() && begins(one, 0, two, 0, two.len())
}

pub const fn guess(title: &str) -> Option<Scene> {
    let mut at = 0;
    while at < book::SCENES.len() {
        if holds(title.as_bytes(), book::SCENES[at].words.as_bytes()) {
            return Some(book::SCENES[at]);
        }
        at += 1;
    }
    None
}

pub const fn scene(name: &str) -> Option<Scene> {
    let mut at = 0;
    while at < book::SCENES.len() {
        if same(name.as_bytes(), book::SCENES[at].name.as_bytes()) {
            return Some(book::SCENES[at]);
        }
        at += 1;
    }
    guess(name)
}

pub const fn drawn(name: &str) -> Scene {
    match scene(name) {
        Some(scene) => scene,
        None => panic!("There is no drawing with this name. The docs of the empty state list them all."),
    }
}

impl From<&str> for Scene {
    fn from(name: &str) -> Scene {
        scene(name.trim()).unwrap_or(book::INBOX)
    }
}

impl From<String> for Scene {
    fn from(name: String) -> Scene {
        Scene::from(name.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Known {
    pub name: &'static str,
    pub code: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub cta: &'static str,
    pub color: Color,
    pub art: Scene,
}

pub const fn known(all: &[Known], name: &str) -> Option<Known> {
    let mut at = 0;
    while at < all.len() {
        if same(name.as_bytes(), all[at].name.as_bytes()) || (!all[at].code.is_empty() && same(name.as_bytes(), all[at].code.as_bytes())) {
            return Some(all[at]);
        }
        at += 1;
    }
    None
}

pub const fn sure(known: Option<Known>) -> Option<Known> {
    if known.is_none() {
        panic!("There is no kind with this name. The docs of the component list them all.");
    }
    known
}

#[derive(Clone, Copy)]
pub struct Speak(pub fn(&str, &str) -> Option<&'static str>);

pub struct Shade {
    pub name: String,
    pub light: String,
    pub dark: String,
    pub fill: String,
    pub on: &'static str,
}

fn inside(class: &str) -> String {
    class.split_once('#').map(|(_, rest)| format!("#{}", rest.split(']').next().unwrap_or_default())).unwrap_or_default()
}

pub fn shade(color: Option<Color>, tint: Option<&str>) -> Shade {
    if let Some((light, dark)) = tint.and_then(alert::item::own) {
        let fill = format!("color-mix(in oklab,{light} 72%,#0c0a09)");
        return Shade { name: light.trim_start_matches('#').to_string(), light, dark, fill, on: "#fff" };
    }
    let color = color.unwrap_or_default();
    let name = hue(color);
    if color == Color::Default {
        return Shade { name: "ink".into(), light: "#57534e".into(), dark: "#a8a29e".into(), fill: "#292524".into(), on: "#fff" };
    }
    let light = hex(name).to_string();
    let on = if alert::bright(color) { "#1c1917" } else { "#fff" };
    Shade { name: name.into(), dark: format!("color-mix(in oklab,{light} 84%,#fff)"), light, fill: inside(alert::deep(name)), on }
}
