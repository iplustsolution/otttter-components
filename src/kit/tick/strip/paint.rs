use crate::kit::color::math::{parse, Rgba};
use crate::kit::cx;
use crate::kit::feedback::still;
use crate::kit::shine::paint::{readable, Paper};
use crate::kit::Tone;
use crate::{Choose, Color, Variant};

pub const SKINS: [&str; 8] = ["aurora", "neon", "clay", "crystal", "holo", "terminal", "paper", "metal"];
pub const READ: f64 = 4.7;

const WHITE: Rgba = Rgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tint(pub Option<Color>, pub Option<Rgba>);

impl From<&str> for Tint {
    fn from(text: &str) -> Tint {
        let own = text.trim().starts_with('#') || text.contains('(');
        match parse(text).filter(|_| own) {
            Some(color) => Tint(None, Some(color.solid())),
            None => Tint(if own { None } else { Choose::<Color>::choose(text) }, None),
        }
    }
}

impl From<String> for Tint {
    fn from(text: String) -> Tint {
        Tint::from(text.as_str())
    }
}

impl From<&String> for Tint {
    fn from(text: &String) -> Tint {
        Tint::from(text.as_str())
    }
}

impl From<Color> for Tint {
    fn from(color: Color) -> Tint {
        Tint(Some(color), None)
    }
}

impl<T: Into<Tint>> From<Option<T>> for Tint {
    fn from(tint: Option<T>) -> Tint {
        tint.map_or(Tint::default(), Into::into)
    }
}

const OWN: Tone = Tone {
    solid: "bg-[var(--bn-h)] text-[color:var(--bn-on)]",
    gradient: "bg-gradient-to-r from-[var(--bn-a)] via-[var(--bn-b)] to-[var(--bn-c)] text-white",
    glow: "shadow-[0_8px_30px_-8px_var(--bn-h)]",
    glass: "border border-[color-mix(in_oklab,var(--bn-h)_24%,transparent)] bg-[color-mix(in_oklab,var(--bn-h)_12%,transparent)] text-[color:var(--bn-ld)] backdrop-blur-xl dark:text-[color:var(--bn-dd)]",
    text: "text-[color:var(--bn-ld)] dark:text-[color:var(--bn-dd)]",
    ink: "text-[color:var(--bn-ld)] dark:text-[color:var(--bn-dd)]",
    fill: "bg-[var(--bn-h)]",
    fill_soft: "bg-[color-mix(in_oklab,var(--bn-h)_12%,transparent)]",
    line: "border-[var(--bn-h)]",
    line_soft: "border-[color-mix(in_oklab,var(--bn-h)_24%,transparent)]",
    shadow: "shadow-[0_6px_20px_-8px_var(--bn-h)]",
    ..crate::kit::INK
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Deep,
    Bright,
    Ink,
    Tint,
    Quiet,
    Paper,
    Night,
    Day,
}

const EDGE: &str = "before:pointer-events-none before:absolute before:inset-0 before:-z-10 before:rounded-[inherit]";
const DEEP: &str = "before:bg-[radial-gradient(75%_260%_at_50%_-90%,transparent_50%,rgb(0_0_0/0.17))] before:shadow-[inset_0_1px_0_rgb(255_255_255/0.2),inset_0_-1px_0_rgb(0_0_0/0.16)]";
const BRIGHT: &str = "before:bg-[radial-gradient(60%_240%_at_50%_-70%,rgb(255_255_255/0.32),transparent)] before:shadow-[inset_0_-1px_0_rgb(0_0_0/0.09)]";
const INKED: &str = "before:bg-[radial-gradient(50%_260%_at_50%_-110%,rgb(255_255_255/0.2),transparent)] before:shadow-[inset_0_-1px_0_rgb(255_255_255/0.1)] dark:before:bg-none dark:before:shadow-[inset_0_-1px_0_rgb(0_0_0/0.12)]";
const TINTED: &str = "before:bg-[linear-gradient(rgb(255_255_255/0.55),transparent)] dark:before:bg-[linear-gradient(rgb(255_255_255/0.035),transparent)]";
pub const PAPER: &str = "bg-white text-stone-900 dark:bg-stone-900 dark:text-stone-100";
pub const SKINNED: &str = "[--bn-lit:80%] [--bn-p:#fff] [--bn-t:var(--bn-ld)] dark:[--bn-lit:12%] dark:[--bn-p:#1c1917] dark:[--bn-t:var(--bn-dd)]";
pub const RAISED: &str = "shadow-[0_0_0_1px_rgb(28_25_23/0.07),0_1px_2px_rgb(28_25_23/0.06),0_6px_16px_-4px_rgb(28_25_23/0.1),0_22px_48px_-16px_rgb(28_25_23/0.24)] dark:shadow-[inset_0_1px_0_rgb(255_255_255/0.09),0_0_0_1px_rgb(255_255_255/0.1),0_2px_4px_rgb(0_0_0/0.5),0_24px_56px_-14px_rgb(0_0_0/0.85)]";
const RESTING: &str = "shadow-[0_0_0_1px_rgb(28_25_23/0.08),0_1px_2px_rgb(28_25_23/0.05),0_4px_12px_-6px_rgb(28_25_23/0.1)] dark:shadow-[inset_0_1px_0_rgb(255_255_255/0.05),0_0_0_1px_rgb(255_255_255/0.09)]";
const LIFTED: &str = "shadow-[0_1px_2px_rgb(28_25_23/0.12),0_10px_28px_-10px_rgb(28_25_23/0.45)] dark:shadow-[0_1px_2px_rgb(0_0_0/0.5),0_14px_36px_-10px_rgb(0_0_0/0.8)]";

pub struct Paint {
    pub tone: &'static Tone,
    pub ground: Ground,
    pub surface: String,
    pub veil: String,
}

pub struct Wish {
    pub color: Option<Color>,
    pub own: Option<Rgba>,
    pub variant: Option<Variant>,
    pub skin: Option<&'static str>,
    pub neutral: bool,
    pub pictured: bool,
    pub boxed: bool,
    pub over: bool,
    pub low: bool,
}

pub fn tone(color: Option<Color>, own: Option<Rgba>, neutral: bool) -> &'static Tone {
    match (color, own) {
        (_, Some(_)) => &OWN,
        (Some(color), None) => color.tone(),
        (None, None) if neutral => Color::Default.tone(),
        (None, None) => Color::Primary.tone(),
    }
}

fn reads(classes: &str) -> Ground {
    if !classes.contains("text-white") {
        Ground::Bright
    } else if classes.contains("dark:text-stone-9") {
        Ground::Ink
    } else {
        Ground::Deep
    }
}

pub fn ground(tone: &Tone, own: Option<Rgba>, variant: Option<Variant>) -> Ground {
    match own {
        _ if variant == Some(Variant::Gradient) => reads(tone.gradient),
        Some(color) if light_text(color) => Ground::Deep,
        Some(_) => Ground::Bright,
        None => reads(tone.solid),
    }
}

fn light_text(color: Rgba) -> bool {
    WHITE.contrast(color) >= 4.5
}

pub fn paint(wish: &Wish) -> Paint {
    let tone = tone(wish.color, wish.own, wish.neutral);
    let made = |ground: Ground, surface: String| Paint { tone, ground, surface, veil: String::new() };
    if let Some(skin) = wish.skin {
        let ground = match skin {
            "holo" | "paper" | "metal" => Ground::Day,
            "clay" | "crystal" => Ground::Quiet,
            _ => Ground::Night,
        };
        return made(ground, String::new());
    }
    if wish.pictured {
        return made(Ground::Night, "bg-stone-950 text-white".into());
    }
    let ground = ground(tone, wish.own, wish.variant);
    let light = match ground {
        Ground::Bright => cx(&[EDGE, BRIGHT]),
        Ground::Ink => cx(&[EDGE, INKED]),
        _ => cx(&[EDGE, DEEP]),
    };
    let lift = if wish.over && wish.boxed { LIFTED } else { "" };
    let usual = if wish.neutral && wish.color.is_none() && wish.own.is_none() { None } else { Some(Variant::Solid) };
    let side = if wish.low { "border-t" } else { "border-b" };
    match wish.variant.or(usual) {
        None if wish.boxed && wish.over => made(Ground::Paper, cx(&[PAPER, RAISED])),
        None if wish.boxed => made(Ground::Paper, cx(&[PAPER, RESTING])),
        None => made(Ground::Paper, cx(&[PAPER, side, "border-stone-200 dark:border-white/10"])),
        Some(Variant::Soft) => {
            let sheet = if wish.over { "bg-white dark:bg-stone-950" } else { tone.fill_soft };
            let edge = if wish.boxed { "ring-1 ring-inset ring-current/10" } else { side };
            let mut done = made(Ground::Tint, cx(&[edge, tone.line_soft, sheet, tone.ink, EDGE, TINTED, lift]));
            if wish.over {
                done.veil = tone.fill_soft.into();
            }
            done
        }
        Some(Variant::Outline) => made(Ground::Quiet, cx(&[if wish.boxed { "border" } else { "border-y" }, tone.line_soft, "bg-white dark:bg-stone-950", tone.ink, lift])),
        Some(Variant::Dashed) => made(Ground::Quiet, cx(&["border-dashed", if wish.boxed { "border" } else { "border-y" }, tone.line_soft, "bg-white dark:bg-stone-950", tone.ink, lift])),
        Some(Variant::Ghost | Variant::Link) => made(Ground::Quiet, cx(&[if wish.over { "bg-white dark:bg-stone-950" } else { "" }, tone.ink])),
        Some(Variant::Glass) => made(Ground::Tint, cx(&[&still(tone.glass), if wish.boxed { "backdrop-blur-xl" } else { "border-x-0 border-t-0 backdrop-blur-xl" }, lift])),
        Some(Variant::Gradient) => made(ground, cx(&[&still(tone.gradient).replace("bg-gradient-to-br", "bg-gradient-to-r"), &light, lift])),
        Some(variant) => made(ground, cx(&[&still(&variant.paint(tone)), &light, lift])),
    }
}

pub fn label(paint: &Paint) -> &'static str {
    match paint.ground {
        Ground::Deep => "bg-black/15 ring-white/30",
        Ground::Bright => "bg-white/45 ring-black/10",
        Ground::Ink => "bg-white/15 ring-white/25 dark:bg-stone-900/10 dark:ring-stone-900/15",
        Ground::Night => "bg-white/10 text-white ring-white/20",
        Ground::Day => "bg-black/80 text-white ring-transparent",
        Ground::Tint | Ground::Quiet | Ground::Paper => "",
    }
}

pub fn main_button(paint: &Paint) -> String {
    match paint.ground {
        Ground::Deep | Ground::Night => "bg-white text-stone-900 shadow-[0_1px_2px_rgb(0_0_0/0.2)] hover:bg-stone-100".into(),
        Ground::Bright | Ground::Day => "bg-stone-950 text-white shadow-[0_1px_2px_rgb(0_0_0/0.2)] hover:bg-stone-800".into(),
        Ground::Ink => "bg-white text-stone-900 hover:bg-stone-100 dark:bg-stone-900 dark:text-white dark:hover:bg-stone-700".into(),
        _ => cx(&[paint.tone.solid, "shadow-[inset_0_1px_0_rgb(255_255_255/0.18),0_1px_2px_rgb(0_0_0/0.16)]"]),
    }
}

pub fn tile(paint: &Paint) -> &'static str {
    match paint.ground {
        Ground::Deep => "bg-black/20 ring-white/20",
        Ground::Night => "bg-white/10 ring-white/15",
        Ground::Bright => "bg-white/50 ring-black/10",
        Ground::Day => "bg-white/60 ring-black/10",
        Ground::Ink => "bg-white/10 ring-white/20 dark:bg-stone-900/[0.06] dark:ring-stone-900/10",
        _ => "bg-white shadow-[0_1px_2px_rgb(28_25_23/0.08)] ring-stone-900/10 dark:bg-white/[0.07] dark:ring-white/10",
    }
}

pub fn well(paint: &Paint) -> &'static str {
    match paint.ground {
        Ground::Deep => "[--bn-well:rgb(0_0_0/0.18)]",
        Ground::Night => "[--bn-well:rgb(0_0_0/0.3)]",
        Ground::Bright | Ground::Day => "[--bn-well:rgb(255_255_255/0.45)]",
        Ground::Ink => "[--bn-well:rgb(255_255_255/0.13)] dark:[--bn-well:rgb(28_25_23/0.08)]",
        Ground::Tint => "[--bn-well:rgb(255_255_255/0.6)] dark:[--bn-well:rgb(255_255_255/0.08)]",
        Ground::Quiet => "[--bn-well:rgb(28_25_23/0.05)] dark:[--bn-well:rgb(255_255_255/0.08)]",
        Ground::Paper => "[--bn-line:48%] [--bn-well:rgb(28_25_23/0.05)] dark:[--bn-well:rgb(255_255_255/0.08)]",
    }
}

pub fn dim(paint: &Paint) -> &'static str {
    match paint.ground {
        Ground::Paper => "text-stone-600 dark:text-stone-400",
        Ground::Night => "text-white/80",
        _ => "",
    }
}

pub fn capped(color: Rgba, by: f64) -> Rgba {
    let (l, c, h) = color.oklch();
    readable((l.min(0.62), c, (h + by).rem_euclid(360.0)), Paper::Light, READ)
}

pub fn night(color: Rgba) -> Rgba {
    let (_, c, h) = color.oklch();
    Rgba::from_oklch(0.17, (c * 0.28).min(0.05), h)
}

pub fn colors(color: Rgba) -> String {
    let (l, c, h) = color.oklch();
    let light = readable((l.min(0.5), c, h), Paper::Light, 6.0);
    let dark = readable((l.max(0.78), c.min(0.16), h), Paper::Dark, 6.0);
    let on = if light_text(color) { "#fff" } else { "#0c0a09" };
    let muddy = (48.0..130.0).contains(&(h + 52.0).rem_euclid(360.0));
    format!(
        "--bn-h:{};--bn-on:{on};--bn-a:{};--bn-b:{};--bn-c:{};--bn-n:{};--bn-ld:{};--bn-dd:{}",
        color.hex(),
        capped(color, -28.0).hex(),
        capped(color, 12.0).hex(),
        capped(color, if muddy { -56.0 } else { 52.0 }).hex(),
        night(color).hex(),
        light.hex(),
        dark.hex(),
    )
}
