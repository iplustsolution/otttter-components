use std::fmt::Write;

pub const NEON: &str = "border border-current/70 bg-stone-950 shadow-[0_0_22px_-3px_currentColor,inset_0_0_12px_-6px_currentColor]";
pub const AURORA: &str = "bg-stone-950 text-white [background-image:radial-gradient(120%_140%_at_0%_0%,rgb(109_40_217/.85),transparent_60%),radial-gradient(120%_140%_at_100%_100%,rgb(14_116_144/.85),transparent_60%)] shadow-[inset_0_1px_0_rgb(255_255_255/.22),0_14px_34px_-10px_rgb(109_40_217/.6)]";
pub const CLAY: &str = "bg-stone-100 text-stone-800 shadow-[inset_0_-3px_6px_rgb(120_113_108/.18),inset_0_2px_3px_#fff,0_12px_24px_-8px_rgb(28_25_23/.35)] dark:bg-stone-700 dark:text-stone-50 dark:shadow-[inset_0_-3px_6px_rgb(12_10_9/.45),inset_0_2px_3px_rgb(255_255_255/.16),0_12px_24px_-8px_rgb(0_0_0/.8)]";
pub const CRYSTAL: &str = "border border-white/70 bg-white/90 text-stone-900 backdrop-blur-xl backdrop-saturate-150 [background-image:linear-gradient(115deg,rgb(255_255_255/.9),rgb(186_230_253/.35)_45%,rgb(245_208_254/.35)_70%,rgb(255_255_255/.6))] shadow-[inset_0_1px_0_#fff,0_16px_36px_-12px_rgb(28_25_23/.34)] dark:border-white/20 dark:bg-stone-900/90 dark:text-white dark:[background-image:linear-gradient(115deg,rgb(255_255_255/.12),rgb(56_189_248/.12)_45%,rgb(217_70_239/.12)_70%,transparent)] dark:shadow-[inset_0_1px_0_rgb(255_255_255/.2),0_16px_36px_-12px_rgb(0_0_0/.8)]";
pub const GLASS: &str = "border border-white/60 bg-white/85 text-stone-900 backdrop-blur-xl backdrop-saturate-150 shadow-[inset_0_1px_0_#fff,0_14px_30px_-10px_rgb(28_25_23/.28)] dark:border-white/15 dark:bg-stone-900/85 dark:text-white dark:shadow-[inset_0_1px_0_rgb(255_255_255/.14),0_14px_30px_-10px_rgb(0_0_0/.8)]";
pub const PLATE: &str = "border border-stone-900/[0.08] bg-white shadow-[inset_0_1px_0_rgb(255_255_255/.8),0_1px_2px_-1px_rgb(28_25_23/.14),0_14px_28px_-14px_rgb(28_25_23/.2),0_40px_72px_-28px_rgb(28_25_23/.34)] dark:border-white/10 dark:bg-stone-900 dark:shadow-[inset_0_1px_0_rgb(255_255_255/.06),0_2px_4px_-1px_rgb(0_0_0/.5),0_18px_34px_-14px_rgb(0_0_0/.7),0_48px_80px_-24px_rgb(0_0_0/.9)]";

const RING: &str = "{0%{outline:3px solid var(--ot-jp);outline-offset:8px}22%,70%{outline:3px solid var(--ot-jp);outline-offset:-3px}100%{outline:3px solid transparent;outline-offset:-3px}}";
const STILL: &str = "@keyframes ot-jp-still{0%,100%{outline:3px solid var(--ot-jp);outline-offset:-3px}}@keyframes ot-jp-calm{0%,100%{outline:3px solid var(--ot-jp);outline-offset:-3px}}";
const EASE: &str = "@media(prefers-reduced-motion:no-preference){:root:has([data-jp-ease]:is(:focus,:focus-within)){scroll-behavior:smooth}}";

pub fn escaped(id: &str) -> String {
    let mut safe = String::with_capacity(id.len());
    for (at, letter) in id.chars().enumerate() {
        if letter.is_ascii_alphabetic() || letter == '_' || (at > 0 && (letter == '-' || letter.is_ascii_digit())) || !(letter.is_ascii() || letter.is_control() || letter.is_whitespace()) {
            safe.push(letter);
        } else {
            let _ = write!(safe, "\\{:x} ", u32::from(letter));
        }
    }
    safe
}

pub fn landing(ids: &[String], hue: &str) -> String {
    let all = picked(ids);
    let (hit, again) = (format!("{all}:target"), format!("{all}[tabindex]:focus-visible"));
    let once = "1.7s cubic-bezier(.22,1,.36,1)";
    format!("@keyframes ot-jp-hit{RING}@keyframes ot-jp-again{RING}{STILL}{all}[tabindex=\"-1\"]:focus{{outline:none}}{hit},{again}{{--ot-jp:{hue}}}{hit}{{animation:ot-jp-hit {once}}}{again}{{animation:ot-jp-hit {once},ot-jp-again {once}}}@media(prefers-reduced-motion:reduce){{{hit}{{animation-name:ot-jp-still}}{again}{{animation-name:ot-jp-still,ot-jp-calm}}}}")
}

fn picked(ids: &[String]) -> String {
    format!(":is({})", ids.iter().map(|id| format!("#{id}")).collect::<Vec<_>>().join(","))
}

pub fn room(ids: &[String], pixels: f64) -> String {
    format!("{}{{scroll-margin-top:{pixels}px}}", picked(ids))
}

pub fn present(ids: &[String]) -> String {
    ids.iter().map(|id| format!(":root:not(:has(#{id})) [data-jp=\"{id}\"]{{display:none}}")).collect()
}

pub fn ease() -> &'static str {
    EASE
}
