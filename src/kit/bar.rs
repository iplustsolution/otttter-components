use crate::kit::button::Btns;
use crate::kit::cx;
use crate::{Num, Variant};

pub const MORE: &str = "relative inline-flex h-10 min-w-10 shrink-0 cursor-pointer items-center justify-center px-3 text-sm font-semibold tabular-nums text-stone-500 transition duration-200 hover:bg-stone-900/[0.06] hover:text-stone-900 active:scale-95 focus-visible:outline-2 focus-visible:outline-current dark:text-stone-400 dark:hover:bg-white/10 dark:hover:text-white";
const TRAY: &str = "bg-stone-900/[0.06] dark:bg-white/[0.08]";
const GLASS: &str = "border border-white/50 bg-white/45 shadow-[inset_0_1px_0_rgba(255,255,255,0.7),0_12px_32px_-12px_rgba(0,0,0,0.35)] backdrop-blur-xl backdrop-saturate-150 dark:border-white/15 dark:bg-white/[0.07] dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.18),0_16px_40px_-16px_rgba(0,0,0,0.9)]";
const RAISED: &str = "bg-gradient-to-b from-white to-stone-200 shadow-[inset_0_1px_0_#fff,0_1px_0_rgba(0,0,0,0.25),0_10px_24px_-10px_rgba(0,0,0,0.4)] dark:from-stone-700 dark:to-stone-900 dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.2),0_1px_0_#000,0_14px_30px_-12px_#000]";
const FLOATING: &str = "bg-white shadow-2xl ring-1 ring-stone-900/10 dark:bg-stone-900 dark:ring-white/10";
const GLOWING: &str = "border border-current bg-current/[0.06] shadow-[0_0_28px_-6px_currentColor]";

pub trait Chosen: Clone + PartialEq + 'static {
    fn has(&self, at: usize) -> bool;
    fn pressed(&self, at: usize) -> Self;
    fn moved(&self, at: usize) -> Option<Self>;
    fn only(&self) -> Option<usize>;
    fn save(&self) -> String;
    fn load(text: &str, count: usize) -> Option<Self>;
}

fn number(text: &str, count: usize) -> Option<usize> {
    text.parse().ok().filter(|at| *at < count)
}

impl Chosen for usize {
    fn has(&self, at: usize) -> bool {
        *self == at
    }

    fn pressed(&self, at: usize) -> usize {
        at
    }

    fn moved(&self, at: usize) -> Option<usize> {
        Some(at)
    }

    fn only(&self) -> Option<usize> {
        Some(*self)
    }

    fn save(&self) -> String {
        self.to_string()
    }

    fn load(text: &str, count: usize) -> Option<usize> {
        number(text, count)
    }
}

impl Chosen for Option<usize> {
    fn has(&self, at: usize) -> bool {
        *self == Some(at)
    }

    fn pressed(&self, at: usize) -> Option<usize> {
        (*self != Some(at)).then_some(at)
    }

    fn moved(&self, at: usize) -> Option<Option<usize>> {
        Some(Some(at))
    }

    fn only(&self) -> Option<usize> {
        *self
    }

    fn save(&self) -> String {
        self.map(|at| at.to_string()).unwrap_or_default()
    }

    fn load(text: &str, count: usize) -> Option<Option<usize>> {
        if text.is_empty() { Some(None) } else { number(text, count).map(Some) }
    }
}

impl Chosen for Vec<usize> {
    fn has(&self, at: usize) -> bool {
        self.contains(&at)
    }

    fn pressed(&self, at: usize) -> Vec<usize> {
        let mut all: Vec<usize> = self.iter().copied().filter(|one| *one != at).collect();
        if all.len() == self.len() {
            all.push(at);
            all.sort_unstable();
        }
        all
    }

    fn moved(&self, _: usize) -> Option<Vec<usize>> {
        None
    }

    fn only(&self) -> Option<usize> {
        None
    }

    fn save(&self) -> String {
        self.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
    }

    fn load(text: &str, count: usize) -> Option<Vec<usize>> {
        text.split(',').filter(|part| !part.is_empty()).map(|part| number(part, count)).collect()
    }
}

pub fn beside(at: usize, forward: bool, can: &[bool]) -> Option<usize> {
    let count = can.len();
    (1..count).map(|step| if forward { (at + step) % count } else { (at + count - step) % count }).find(|to| can[*to])
}

pub fn arrow(key: &str, at: usize, can: &[bool]) -> Option<usize> {
    match key {
        "ArrowRight" | "ArrowDown" => beside(at, true, can),
        "ArrowLeft" | "ArrowUp" => beside(at, false, can),
        "Home" => can.iter().position(|can| *can),
        "End" => can.iter().rposition(|can| *can),
        _ => None,
    }
}

pub type Went = (Option<usize>, &'static str);

pub fn way((from, way): Went, now: Option<usize>) -> Went {
    match (from, now) {
        (Some(from), Some(to)) if to > from => (now, "on"),
        (Some(from), Some(to)) if to < from => (now, "back"),
        _ => (now, way),
    }
}

fn whole(value: Option<Num>) -> Option<usize> {
    value.map(|value| value.get().max(0.0) as usize)
}

impl<N> Btns<N> {
    pub fn trayed(&self) -> bool {
        self.look.has("tray") || self.look.has("glide") || self.look.variant.is_some()
    }

    pub fn frame(&self) -> String {
        match self.look.variant {
            None | Some(Variant::Solid | Variant::Soft) => TRAY.into(),
            Some(Variant::Ghost | Variant::Link) => String::new(),
            Some(Variant::Outline) => "border border-stone-900/15 dark:border-white/15".into(),
            Some(Variant::Dashed) => "border border-dashed border-stone-900/30 dark:border-white/30".into(),
            Some(Variant::Glass) => GLASS.into(),
            Some(Variant::Raised) => RAISED.into(),
            Some(Variant::Shadow) => FLOATING.into(),
            Some(Variant::Glow) => cx(&[self.look.tone().text, GLOWING]),
            Some(Variant::Gradient) => cx(&[TRAY, "p-1.5"]),
        }
    }

    pub fn tuned(&self) -> String {
        let mut all = Vec::new();
        if let Some(gap) = self.gap {
            all.push(format!("gap-[{gap}px]"));
        }
        if let Some(columns) = whole(self.columns).filter(|columns| *columns > 0) {
            all.push(format!("grid grid-cols-[repeat({columns},minmax(0,1fr))]"));
        }
        if let Some(speed) = self.speed {
            all.push(format!("[--ot-speed:{speed}s]"));
        }
        if self.pace() > 0 {
            all.push(format!("[--ot-auto:{}ms]", self.pace()));
        }
        all.join(" ")
    }

    pub fn pace(&self) -> u32 {
        self.auto.map_or(0, |seconds| (seconds.get() * 1000.0) as u32)
    }

    pub fn shown(&self) -> usize {
        whole(self.more).unwrap_or(usize::MAX)
    }

    pub fn style(&self) -> &'static str {
        match self.highlight.as_deref() {
            Some("solid") => "solid",
            Some("soft") => "soft",
            Some("gradient") => "gradient",
            Some("glow") => "glow",
            Some("line") => "line",
            Some("ring") => "ring",
            Some("aurora") => "aurora",
            None if self.look.color.is_some() => "solid",
            _ => "paper",
        }
    }

    pub fn slide(&self) -> String {
        let tone = self.look.tone();
        match self.style() {
            "solid" => tone.solid.into(),
            "soft" => tone.soft.into(),
            "gradient" => tone.gradient.into(),
            "glow" => cx(&[tone.solid, tone.glow]),
            "line" | "ring" => tone.text.into(),
            _ => String::new(),
        }
    }

    pub fn ink(&self) -> String {
        if !self.look.has("glide") {
            return String::new();
        }
        let slide = if self.style() == "aurora" { "text-white".into() } else { self.slide() };
        slide
            .split(' ')
            .filter_map(|class| match class.strip_prefix("dark:") {
                Some(dark) if dark.starts_with("text-") => Some(("dark:", dark)),
                None if class.starts_with("text-") => Some(("", class)),
                _ => None,
            })
            .map(|(when, class)| format!("{when}supports-[anchor-name:--a]:[&>[aria-pressed=true]]:!{class} {when}supports-[anchor-name:--a]:[&:not(:has(>[aria-pressed=true]))>:hover]:!{class}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}
