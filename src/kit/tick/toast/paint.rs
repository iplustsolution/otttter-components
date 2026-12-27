use super::note::ToastNote;
use crate::kit::many_css::{hex, hue as named};
use crate::kit::tick::color::math::{parse, Rgba};
use crate::Color;

pub const DAY: &str = "#ffffff";
pub const NIGHT: &str = "#232120";
const DARK_ON: &str = "#1c1917";

#[derive(Clone, Debug, PartialEq)]
pub struct Inks {
    pub mark: String,
    pub on: String,
    pub text: String,
}

pub fn hue(note: &ToastNote) -> String {
    let own = note.color.trim();
    if !own.is_empty() {
        return match Color::parse(own) {
            Some(color) => named(color).into(),
            None if parse(own).is_some() => own.into(),
            None => "ink".into(),
        };
    }
    match note.kind.as_str() {
        "good" | "success" => "emerald",
        "bad" | "danger" | "error" => "red",
        "warn" | "warning" => "amber",
        "info" => "sky",
        "tip" => "teal",
        "important" | "ai" => "violet",
        "discovery" => "purple",
        "caution" => "orange",
        kind => Color::parse(kind).map_or("ink", named),
    }
    .into()
}

pub fn slug(hue: &str) -> String {
    if hue.chars().all(|letter| letter.is_ascii_alphabetic()) {
        hue.into()
    } else {
        format!("c{}", crate::look::short_hash(hue))
    }
}

fn read(color: &str) -> Rgba {
    parse(color).unwrap_or(Rgba::new(0.34, 0.325, 0.306)).solid()
}

fn strong(color: Rgba, paper: Rgba, want: f64) -> Rgba {
    color.fixed(paper, want).unwrap_or(color)
}

pub fn inks(hue: &str, night: bool) -> Inks {
    let (white, ink) = (read("#ffffff"), read(DARK_ON));
    if hue == "ink" {
        let (mark, on) = if night { ("#e7e5e4", DARK_ON) } else { ("#292524", "#ffffff") };
        return Inks { mark: mark.into(), on: on.into(), text: mark.into() };
    }
    let own = read(hex(hue));
    let paper = read(if night { NIGHT } else { DAY });
    let (light, chroma, turn) = own.oklch();
    let glow = 0.7 + 0.13 * (-((turn - 100.0) / 58.0).powi(2)).exp();
    let mark = strong(if night { Rgba::from_oklch(light.max(glow), (chroma * 1.22).min(0.19), turn) } else { own }, paper, 3.2);
    let on = if mark.contrast(white) >= 3.0 { white } else { ink };
    Inks { mark: mark.hex(), on: on.hex(), text: strong(mark, paper, 5.2).hex() }
}

pub fn fill(hue: &str, night: bool) -> (String, String) {
    if hue == "ink" {
        return if night { ("#fafaf9".into(), DARK_ON.into()) } else { (DARK_ON.into(), "#ffffff".into()) };
    }
    let white = read("#ffffff");
    (strong(read(hex(hue)), white, 5.2).hex(), "#ffffff".into())
}

pub fn blend(hue: &str) -> [String; 2] {
    if hue == "ink" {
        return ["#57534e".into(), "#1c1917".into()];
    }
    let (light, chroma, turn) = read(hex(hue)).oklch();
    let bend = if (20.0..112.0).contains(&turn) { -30.0 } else { 34.0 };
    let white = read("#ffffff");
    let made = |light: f64, turn: f64, want: f64| strong(Rgba::from_oklch(light, chroma.min(0.24), turn.rem_euclid(360.0)), white, want).hex();
    [made(light, turn, 5.0), made((light - 0.1).min(0.5), turn + bend, 5.4)]
}

fn mix(light: &str, dark: &str) -> String {
    if light == dark { light.into() } else { format!("color-mix(in oklab,{light},{dark} var(--ts-d))") }
}

pub fn rule(hue: &str) -> String {
    let (day, night) = (inks(hue, false), inks(hue, true));
    let ((full, on), (dark_full, dark_on)) = (fill(hue, false), fill(hue, true));
    let [one, two] = blend(hue);
    format!(
        ".ot-ts-card[data-hue={}]{{--ts-m:{};--ts-on:{};--ts-t:{};--ts-f:{};--ts-fo:{};--ts-f1:{one};--ts-f2:{two};--ts-k:{}}}",
        slug(hue),
        mix(&day.mark, &night.mark),
        mix(&day.on, &night.on),
        mix(&day.text, &night.text),
        mix(&full, &dark_full),
        mix(&on, &dark_on),
        night.mark,
    )
}
