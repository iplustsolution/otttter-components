use super::kinds::Mark;
use crate::kit::tick::{part, Kid, Part};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Window,
    Solid,
    Glass,
    Glitch,
    Liquid,
    Neon,
    Dots,
    Outline,
    Cut,
    Flap,
}

impl Face {
    pub fn named(name: &str) -> Face {
        match name.trim() {
            "glass" => Face::Glass,
            "glitch" => Face::Glitch,
            "liquid" | "water" => Face::Liquid,
            "neon" => Face::Neon,
            "dots" | "led" => Face::Dots,
            "outline" | "line" => Face::Outline,
            "cut" | "cutout" => Face::Cut,
            "flap" | "board" => Face::Flap,
            "solid" => Face::Solid,
            _ => Face::Window,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Face::Window => "window",
            Face::Solid => "solid",
            Face::Glass => "glass",
            Face::Glitch => "glitch",
            Face::Liquid => "liquid",
            Face::Neon => "neon",
            Face::Dots => "dots",
            Face::Outline => "outline",
            Face::Cut => "cut",
            Face::Flap => "flap",
        }
    }
}

pub fn row<N>(code: &str, face: Face, push: bool, mut worlds: Vec<Part<N>>, class: String) -> Part<N> {
    worlds.reverse();
    let zones = |part: Part<N>| if push { part.all((0..4).map(|_| crate::kit::tick::part::<N>("i", "ot-rs-push"))) } else { part };
    let all = code.chars().map(|letter| {
        let world = if letter == '0' { worlds.pop() } else { None };
        match world {
            Some(world) => zones(part("span", "ot-rs-d ot-rs-port").add(part("i", "").add(world))),
            None if letter.is_ascii_digit() => zones(part("span", "ot-rs-d").set("data-sc-d", letter.to_string()).add(part("i", ""))),
            None if letter == ' ' => part("span", "").say("\u{a0}"),
            None => part("b", "ot-rs-d ot-rs-letter").say(letter.to_string()),
        }
    });
    part("p", class).set("aria-hidden", "true").set("data-sc-code", face.name()).all(all.collect::<Vec<_>>())
}

const RAYS: &str = "M60 4v8M60 108v8M4 60h8M108 60h8M20.400 20.400l5.700 5.700M93.900 93.900l5.700 5.700M20.400 99.600l5.700-5.700M93.900 26.100l5.700-5.700";

pub fn mark<N>(mark: Mark, big: bool) -> Part<N> {
    let inside = match mark {
        Mark::Tick => "<path class=\"ot-rs-sign\" d=\"M44.500 61.500l10.500 10.500 21-23\"/>",
        Mark::Cross => "<path class=\"ot-rs-sign\" d=\"M49 49l22 22\"/><path class=\"ot-rs-sign\" d=\"M71 49l-22 22\"/>",
        Mark::Alert => "<path class=\"ot-rs-sign\" d=\"M60 45v18\"/><path class=\"ot-rs-sign\" d=\"M60 74.500v.1\"/>",
        Mark::Wait => "<g class=\"ot-rs-hand\"><path class=\"ot-rs-sign\" d=\"M60 60V44\"/></g><path class=\"ot-rs-sign\" d=\"M60 60l10 6\"/>",
    };
    let rays = if big && mark == Mark::Tick { format!("<path class=\"ot-rs-rays\" d=\"{RAYS}\"/>") } else { String::new() };
    let svg = format!("<svg viewBox=\"0 0 120 120\" fill=\"none\" aria-hidden=\"true\">{rays}<circle class=\"ot-rs-track\" cx=\"60\" cy=\"60\" r=\"42\"/><circle class=\"ot-rs-loop\" cx=\"60\" cy=\"60\" r=\"42\"/><circle class=\"ot-rs-disc\" cx=\"60\" cy=\"60\" r=\"33\"/>{inside}</svg>");
    part("span", "ot-rs-mark").set("aria-hidden", "true").set("data-sc-mark", mark.name()).when(!big, "data-sc-tiny", "").add(Kid::Draw(svg))
}

const FACES: [&str; 5] = ["M8 17.500q4-5 8 0", "M8.500 16.500q3.500-2.500 7 0", "M8.500 15.800h7", "M8.500 15q3.500 3 7 0", "M7.500 14q4.500 6 9 0z"];

pub fn mood(at: usize) -> String {
    let mouth = FACES.get(at).copied().unwrap_or(FACES[2]);
    format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9.500\"/><path d=\"M9 9.500v.6M15 9.500v.6{mouth}\"/></svg>")
}
