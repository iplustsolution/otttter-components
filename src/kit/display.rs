use crate::kit::MUTED;
use crate::{Color, Look, Radius, Variant};

pub fn calm(classes: &str) -> String {
    classes.split_whitespace().filter(|class| !class.contains("hover:") && !class.contains("active:")).collect::<Vec<_>>().join(" ")
}

pub fn label_paint(look: &Look, variant: Variant) -> String {
    let tone = look.tone();
    match variant {
        Variant::Soft => format!("border {} {} {}", tone.line_soft, tone.fill_soft, tone.ink),
        Variant::Outline => format!("border {} {}", tone.line, tone.ink),
        Variant::Ghost => tone.ink.to_string(),
        Variant::Dashed => format!("border border-dashed {} {}", tone.line, tone.ink),
        Variant::Link => format!("{} underline underline-offset-2", tone.ink),
        Variant::Glass => calm(tone.glass),
        other => calm(&other.paint(tone)),
    }
}

const PLAIN: &str = "border border-stone-900/10 bg-white text-stone-900 dark:border-white/10 dark:bg-stone-900 dark:text-stone-100";
const PLAIN_SHADOW: &str = "shadow-[0_1px_2px_rgba(0,0,0,0.04),0_12px_32px_-16px_rgba(28,25,23,0.18)] dark:shadow-[0_12px_32px_-16px_rgba(0,0,0,0.8)]";

pub fn surface(look: &Look) -> (String, bool) {
    let tone = look.tone();
    let colored = look.color.is_some_and(|color| color != Color::Default);
    match look.variant {
        None => (format!("{PLAIN} {PLAIN_SHADOW}"), false),
        Some(Variant::Solid) if !colored => (format!("{PLAIN} {PLAIN_SHADOW}"), false),
        Some(Variant::Solid | Variant::Raised) => (format!("{} shadow-lg {}", calm(tone.solid), tone.shadow), true),
        Some(Variant::Gradient) => (format!("{} shadow-lg {}", calm(tone.gradient), tone.shadow), true),
        Some(Variant::Soft) => (format!("border {} {} text-stone-900 dark:text-stone-100", tone.line_soft, tone.fill_soft), false),
        Some(Variant::Outline) if colored => (format!("border {} bg-transparent text-stone-900 dark:text-stone-100", tone.line), false),
        Some(Variant::Outline) => ("border border-stone-900/15 bg-transparent text-stone-900 dark:border-white/15 dark:text-stone-100".into(), false),
        Some(Variant::Dashed) => ("border-2 border-dashed border-stone-900/15 bg-transparent text-stone-900 dark:border-white/15 dark:text-stone-100".into(), false),
        Some(Variant::Ghost | Variant::Link) => ("bg-transparent text-stone-900 dark:text-stone-100".into(), false),
        Some(Variant::Glow) => (format!("{PLAIN} shadow-xl {}", tone.shadow), false),
        Some(Variant::Glass) => (
            "border border-white/50 bg-white/55 text-stone-900 shadow-[0_8px_32px_-12px_rgba(0,0,0,0.25)] backdrop-blur-xl dark:border-white/10 dark:bg-white/[0.06] dark:text-white".into(),
            false,
        ),
        Some(Variant::Shadow) => (format!("{PLAIN} shadow-[0_30px_60px_-20px_rgba(28,25,23,0.35)] dark:shadow-[0_30px_60px_-20px_rgba(0,0,0,0.9)]"), false),
    }
}

pub fn panel_round(radius: Radius) -> &'static str {
    radius.pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"])
}

pub fn muted(filled: bool) -> &'static str {
    if filled {
        "text-current opacity-80"
    } else {
        MUTED
    }
}

pub fn tile_paint(look: &Look, default: Color) -> String {
    let tone = look.tone_or(default);
    match look.variant {
        Some(Variant::Solid | Variant::Raised | Variant::Glow | Variant::Shadow) => format!("{} shadow-md {}", calm(tone.solid), tone.shadow),
        Some(Variant::Gradient) => format!("{} shadow-md {}", calm(tone.gradient), tone.shadow),
        Some(Variant::Outline | Variant::Dashed) => format!("border {} bg-white dark:bg-stone-900 {}", tone.line_soft, tone.text),
        Some(Variant::Glass) => calm(tone.glass),
        _ => format!("{} {}", tone.fill_soft, tone.text),
    }
}

pub const TILES: [&str; 5] = [
    "size-8 rounded-lg [&_svg]:size-4",
    "size-9 rounded-lg [&_svg]:size-[1.125rem]",
    "size-11 rounded-xl [&_svg]:size-5",
    "size-12 rounded-xl [&_svg]:size-6",
    "size-14 rounded-2xl [&_svg]:size-7",
];
pub const TILE: &str = "inline-flex shrink-0 items-center justify-center";
pub const PADDING: [&str; 5] = ["p-3", "p-4", "p-5 sm:p-6", "p-6 sm:p-8", "p-8 sm:p-10"];
