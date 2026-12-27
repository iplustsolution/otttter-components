use crate::kit::color::math::{parse, Rgba};
use crate::kit::many_css::hue;
use crate::{Choose, Color, Num, Strs};

pub struct Hue {
    pub name: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub fill: &'static str,
    pub stroke: &'static str,
}

macro_rules! hues {
    ($($name:literal $light:literal $dark:literal),* $(,)?) => {
        pub const HUES: &[Hue] = &[$(Hue {
            name: $name,
            light: $light,
            dark: $dark,
            fill: concat!("bg-[", $light, "] dark:bg-[", $dark, "]"),
            stroke: concat!("stroke-[", $light, "] dark:stroke-[", $dark, "]"),
        }),*];
    };
}
hues!(
    "ink" "#292524" "#f5f5f4", "slate" "#64748b" "#94a3b8", "gray" "#6b7280" "#9ca3af", "zinc" "#71717a" "#a1a1aa", "neutral" "#737373" "#a3a3a3", "stone" "#78716c" "#a8a29e",
    "red" "#ef4444" "#f05252", "orange" "#e25e00" "#fb7c1c", "amber" "#c77300" "#f9a80f", "yellow" "#b27d00" "#f3c010", "lime" "#549800" "#8fd61d", "green" "#009d37" "#27cb63",
    "emerald" "#009b65" "#12bf86", "teal" "#009786" "#16c0ad", "cyan" "#0094b1" "#0abddb", "sky" "#008fd2" "#15abf0", "blue" "#3b82f6" "#4389f8", "indigo" "#6366f1" "#7175f5",
    "violet" "#8b5cf6" "#9468f8", "purple" "#a855f7" "#ae60f8", "fuchsia" "#d642ec" "#dd55f1", "pink" "#ea4697" "#ee539f", "rose" "#f43f5e" "#f64c69",
);

macro_rules! shades {
    ($($red:literal $green:literal $blue:literal $share:literal),* $(,)?) => {
        pub const SHADES: [(&str, &str); 6] = [$((
            concat!("rgb(", $red, " ", $green, " ", $blue, "/", $share, ")"),
            concat!(
                "bg-[linear-gradient(90deg,rgb(", $red, "_", $green, "_", $blue, "/", $share, "),transparent_min(80%,26rem))] ",
                "rtl:bg-[linear-gradient(-90deg,rgb(", $red, "_", $green, "_", $blue, "/", $share, "),transparent_min(80%,26rem))]"
            ),
        )),*];
    };
}
shades!("0" "0" "0" "0.16", "130" "0" "90" "0.2", "205" "10" "0" "0.24", "0" "70" "95" "0.24", "30" "10" "190" "0.2", "50" "0" "160" "0.2");

pub fn shade(color: Rgba) -> (&'static str, &'static str) {
    let (_, chroma, turn) = color.oklch();
    SHADES[match turn.rem_euclid(360.0) {
        _ if chroma < 0.05 => 0,
        turn if !(35.0..310.0).contains(&turn) => 1,
        turn if turn < 115.0 => 2,
        turn if turn < 200.0 => 3,
        turn if turn < 270.0 => 4,
        _ => 5,
    }]
}

pub const PAPER: [&str; 2] = ["#ffffff", "#1c1917"];
pub const INK: [&str; 2] = ["#1c1917", "#fafaf9"];
pub const GROOVE: [f64; 2] = [0.08, 0.12];

pub fn named(color: Color) -> &'static Hue {
    let name = hue(color);
    HUES.iter().find(|one| one.name == name).unwrap_or(&HUES[0])
}

fn solid(code: &str) -> Rgba {
    Rgba::from_hex(code).unwrap_or(Rgba::new(0.0, 0.0, 0.0))
}

pub fn paper(dark: bool) -> Rgba {
    solid(PAPER[usize::from(dark)])
}

pub fn groove(dark: bool) -> Rgba {
    paper(dark).mix(solid(INK[usize::from(dark)]), GROOVE[usize::from(dark)])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dye {
    pub light: Rgba,
    pub dark: Rgba,
}

impl Dye {
    pub fn of(color: Color) -> Dye {
        let one = named(color);
        Dye { light: solid(one.light), dark: solid(one.dark) }
    }

    pub fn read(text: &str) -> Option<Dye> {
        let text = text.trim();
        let plain = Color::from(text);
        if plain != Color::Default || matches!(text, "default" | "ink") {
            return Some(Dye::of(plain));
        }
        let color = parse(text)?.solid();
        let fit = |dark: bool| color.fixed(groove(dark), 3.0).unwrap_or(color);
        Some(Dye { light: fit(false), dark: fit(true) })
    }

    pub fn pair(self) -> [Rgba; 2] {
        [self.light, self.dark]
    }

    pub fn css(self) -> String {
        both(self.light, self.dark)
    }

    pub fn deep(self) -> Dye {
        let fit = |color: Rgba, dark: bool| color.fixed(paper(dark), 4.6).unwrap_or(color);
        Dye { light: fit(self.light, false), dark: fit(self.dark, true) }
    }

    pub fn base(self) -> Dye {
        let white = Rgba::new(1.0, 1.0, 1.0);
        let fit = |color: Rgba| if color.glow() < 0.27 { color.fixed(white, 4.6).filter(|deep| (deep.oklab().0 - color.oklab().0).abs() < 0.14).unwrap_or(color) } else { color };
        Dye { light: fit(self.light), dark: fit(self.dark) }
    }

    pub fn on(self) -> Dye {
        let read = |color: Rgba| {
            let (white, ink) = (Rgba::new(1.0, 1.0, 1.0), solid(INK[0]));
            if color.contrast(white) >= 4.5 || color.contrast(white) > color.contrast(ink) { white } else { ink }
        };
        Dye { light: read(self.light), dark: read(self.dark) }
    }

    pub fn mark(self) -> Dye {
        let white = Rgba::new(1.0, 1.0, 1.0);
        let read = |color: Rgba| if color.contrast(white) >= 3.0 { white } else { solid(INK[0]) };
        Dye { light: read(self.light), dark: read(self.dark) }
    }

    pub fn turned(self, by: f64) -> Dye {
        let fit = |color: Rgba, dark: bool| { let color = color.turned(by); color.fixed(groove(dark), 3.0).unwrap_or(color) };
        Dye { light: fit(self.light, false), dark: fit(self.dark, true) }
    }

    pub fn mix(self, other: Dye, share: f64) -> Dye {
        let blend = |one: Rgba, two: Rgba| {
            let (a, b) = (one.oklch(), two.oklch());
            let turn = (b.2 - a.2 + 540.0).rem_euclid(360.0) - 180.0;
            Rgba::from_oklch(a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share, (a.2 + turn * share).rem_euclid(360.0))
        };
        Dye { light: blend(self.light, other.light), dark: blend(self.dark, other.dark) }
    }
}

pub fn both(light: Rgba, dark: Rgba) -> String {
    let (light, dark) = (light.hex(), dark.hex());
    if light == dark { light } else { format!("color-mix(in srgb,{dark} var(--mt-t),{light})") }
}

pub trait Dyes {
    fn dyes(self) -> (Option<Color>, Option<Dye>);
}

impl Dyes for Color {
    fn dyes(self) -> (Option<Color>, Option<Dye>) {
        (Some(self), None)
    }
}

impl Dyes for &str {
    fn dyes(self) -> (Option<Color>, Option<Dye>) {
        let own = self.trim();
        let color = Choose::<Color>::choose(own);
        let mine = if color == Some(Color::Default) && !matches!(own, "default" | "ink") { Dye::read(own) } else { None };
        (if mine.is_some() { None } else { color }, mine)
    }
}

impl Dyes for String {
    fn dyes(self) -> (Option<Color>, Option<Dye>) {
        self.as_str().dyes()
    }
}

impl Dyes for &String {
    fn dyes(self) -> (Option<Color>, Option<Dye>) {
        self.as_str().dyes()
    }
}

impl<T: Dyes> Dyes for Option<T> {
    fn dyes(self) -> (Option<Color>, Option<Dye>) {
        self.map_or((None, None), Dyes::dyes)
    }
}

const BLENDS: [(&str, &[&str]); 9] = [
    ("sunset", &["#f97316", "#f43f5e", "#a855f7"]),
    ("ocean", &["#22d3ee", "#3b82f6", "#6366f1"]),
    ("aurora", &["#10b981", "#06b6d4", "#8b5cf6"]),
    ("candy", &["#fb7185", "#d946ef", "#8b5cf6"]),
    ("fire", &["#fb923c", "#f43f2e", "#be123c"]),
    ("mint", &["#a3e635", "#10b981", "#0891b2"]),
    ("traffic", &["#ef4444", "#f59e0b", "#22c55e"]),
    ("heat", &["#22c55e", "#f59e0b", "#ef4444"]),
    ("rainbow", &["#ef4444", "#f59e0b", "#22c55e", "#06b6d4", "#6366f1", "#d946ef"]),
];

pub fn stops(list: &Strs) -> Vec<Dye> {
    let known = match list.0.as_slice() {
        [one] => BLENDS.iter().find(|(name, _)| *name == one.trim()),
        _ => None,
    };
    let found: Vec<Dye> = match known {
        Some((_, codes)) => codes.iter().filter_map(|code| Dye::read(code)).collect(),
        None => list.iter().filter_map(|text| Dye::read(text)).collect(),
    };
    found.into_iter().take(8).collect()
}

pub fn fine(stops: &[Dye]) -> Vec<Dye> {
    let steps = stops.windows(2).flat_map(|two| [0.0, 1.0, 2.0].map(|part| two[0].mix(two[1], part / 3.0)));
    steps.chain(stops.last().copied()).collect()
}

pub fn row(stops: &[Dye], from: f64, to: f64) -> String {
    let last = stops.len().saturating_sub(1).max(1) as f64;
    stops.iter().enumerate().map(|(at, stop)| format!("{} {}%", stop.css(), short(from + (to - from) * at as f64 / last))).collect::<Vec<_>>().join(",")
}

pub fn along(stops: &[Dye], share: &str) -> String {
    let last = stops.len().saturating_sub(1).max(1) as f64;
    let mut rest = stops.iter().enumerate();
    let Some((_, first)) = rest.next() else { return "currentColor".into() };
    rest.fold(first.css(), |before, (at, stop)| {
        let from = (at as f64 - 1.0) / last * 100.0;
        format!("color-mix(in oklab,{} clamp(0%,({share} - {})*{}%,100%),{before})", stop.css(), short(from), short(last))
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaceZone {
    pub end: f64,
    pub dye: Dye,
    pub word: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaceZones(pub Vec<PaceZone>);

impl<A: Into<Num>, B: AsRef<str>> From<(A, B)> for PaceZone {
    fn from((end, color): (A, B)) -> PaceZone {
        PaceZone { end: end.into().get(), dye: Dye::read(color.as_ref()).unwrap_or(Dye::of(Color::Primary)), word: None }
    }
}

impl<A: Into<Num>, B: AsRef<str>, C: Into<String>> From<(A, B, C)> for PaceZone {
    fn from((end, color, word): (A, B, C)) -> PaceZone {
        PaceZone { word: Some(word.into()), ..PaceZone::from((end, color)) }
    }
}

impl<T: Into<PaceZone>, const N: usize> From<[T; N]> for PaceZones {
    fn from(items: [T; N]) -> PaceZones {
        PaceZones(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<PaceZone>> From<Vec<T>> for PaceZones {
    fn from(items: Vec<T>) -> PaceZones {
        PaceZones(items.into_iter().map(Into::into).collect())
    }
}

impl PaceZones {
    pub fn at(&self, value: f64) -> Option<&PaceZone> {
        self.0.iter().find(|zone| value <= zone.end).or(self.0.last())
    }
}

pub fn short(value: f64) -> String {
    let near = (value * 1000.0).round() / 1000.0;
    if !near.is_finite() || near == 0.0 { "0".into() } else { near.to_string() }
}
