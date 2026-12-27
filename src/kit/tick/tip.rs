mod inside;
mod words;

use super::{part, tip_css, Kid, Part};
use crate::kit::display::calm;
use crate::kit::many_css::hue;
use crate::kit::overlay::{place, Align, Side};
use crate::kit::{cx, Pairs};
use crate::{Color, Num, Nums, Radius, Strs, Variant, Visual};

const WRAP: &str = "group/tip relative max-w-full [--tt:none] [--tt-o:0] hover:[--tt:block] hover:[--tt-o:1] has-focus-visible:[--tt:block] has-focus-visible:[--tt-o:1] pointer-coarse:active:[--tt:block] pointer-coarse:active:[--tt-o:1] pointer-coarse:active:[--tt-w:.35s]";
const NAMED: &str = "[anchor-name:--ot-tt] [anchor-scope:--ot-tt]";
const AROUND: &str = "[anchor-name:--ot-tt-w] [anchor-scope:--ot-tt,--ot-tt-w]";
const TAP: &str = "[@media(hover:none)]:[&:hover]:[--tt:block] [@media(hover:none)]:[&:hover]:[--tt-o:1]";
const REACHED: &str = "focus-visible:[--tt:block] focus-visible:[--tt-o:1] rounded-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600";
const CUT: &str = "[timeline-scope:--ot-tt-cut] [animation-name:ot-tt-cut] [animation-fill-mode:both] [animation-timeline:--ot-tt-cut] hover:[--tt:var(--tt-cut,none)] not-supports-[animation-timeline:scroll()]:[--tt-cut:block]";
const STEPS: [f64; 7] = [0.0, 70.0, 150.0, 300.0, 500.0, 800.0, 1200.0];
const WAIT: [&str; 7] = [
    "hover:[--tt-w:0s]",
    "hover:[--tt-w:var(--tt-g,70ms)]",
    "hover:[--tt-w:var(--tt-g,.15s)]",
    "hover:[--tt-w:var(--tt-g,.3s)]",
    "hover:[--tt-w:var(--tt-g,.5s)]",
    "hover:[--tt-w:var(--tt-g,.8s)]",
    "hover:[--tt-w:var(--tt-g,1.2s)]",
];
const INTEREST: [&str; 7] = [
    "[&>*]:[interest-delay:0s_var(--tt-e,.1s)]",
    "[&>*]:[interest-delay:var(--tt-g,70ms)_var(--tt-e,.1s)]",
    "[&>*]:[interest-delay:var(--tt-g,.15s)_var(--tt-e,.1s)]",
    "[&>*]:[interest-delay:var(--tt-g,.3s)_var(--tt-e,.1s)]",
    "[&>*]:[interest-delay:var(--tt-g,.5s)_var(--tt-e,.1s)]",
    "[&>*]:[interest-delay:var(--tt-g,.8s)_var(--tt-e,.1s)]",
    "[&>*]:[interest-delay:var(--tt-g,1.2s)_var(--tt-e,.1s)]",
];
const LINGER: [&str; 7] = ["", "", "[--tt-e:.15s]", "[--tt-e:.3s]", "[--tt-e:.5s]", "[--tt-e:.8s]", "[--tt-e:1.2s]"];
const LINGERS: &str = "[--tt-w:var(--tt-e)] [--tt-d:var(--tt-e)] hover:[--tt-d:0s] has-focus-visible:[--tt-d:0s] has-focus-visible:[--tt-w:0s]";
const AT_ONCE: &str = "[&>:focus-visible]:[interest-delay-start:0s]";
const SHELL: &str = "absolute inset-auto z-[95] m-0 w-max overflow-visible border-0 bg-transparent text-inherit [display:var(--tt)] [container-type:anchored] [position-anchor:--ot-tt] [transition:display_.11s_var(--tt-w,0s)_allow-discrete,overlay_.11s_var(--tt-w,0s)_allow-discrete] supports-[anchor-scope:all]:fixed supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:translate-none";
const NATIVE: &str = "supports-[interest-delay:0s]:not-open:[--tt:none] supports-[interest-delay:0s]:not-open:[--tt-o:0] open:[--tt:block] open:[--tt-o:1] open:[--tt-w:0s]";
const HELD: &str = "data-[open=true]:[--tt:block] data-[open=true]:[--tt-o:1] [position-visibility:anchors-visible]";
const BODY: &str = "relative max-w-full font-medium leading-snug opacity-(--tt-o) [scale:calc(.97+.03*var(--tt-o))] transition-[opacity,scale,translate] duration-[calc(110ms+60ms*var(--tt-o))] [transition-delay:var(--tt-d,0s)] forced-colors:outline ease-[cubic-bezier(.22,1,.36,1)] starting:[--tt-o:0] motion-reduce:[scale:none] motion-reduce:[translate:none]";
const CLIP: &str = "pointer-events-none absolute inset-0 opacity-(--tt-o) transition-opacity duration-[calc(110ms+60ms*var(--tt-o))] [transition-delay:var(--tt-d,0s)] ease-[cubic-bezier(.22,1,.36,1)] forced-colors:hidden starting:[--tt-o:0] [clip-path:inset(0)]";
const ALONG_Y: &str = "absolute w-3.5 [position-anchor:--ot-tt] supports-[anchor-scope:all]:fixed [clip-path:polygon(0_0,14px_0,14px_1px,8px_6.5px,7px_6.8px,7px_calc(100%-6.8px),8px_calc(100%-6.5px),14px_calc(100%-1px),14px_100%,0_100%,0_calc(100%-1px),6px_calc(100%-6.5px),7px_calc(100%-6.8px),7px_6.8px,6px_6.5px,0_1px)]";
const ALONG_X: &str = "absolute h-3.5 [position-anchor:--ot-tt] supports-[anchor-scope:all]:fixed [clip-path:polygon(0_0,0_14px,1px_14px,6.5px_8px,6.8px_7px,calc(100%-6.8px)_7px,calc(100%-6.5px)_8px,calc(100%-1px)_14px,100%_14px,100%_0,calc(100%-1px)_0,calc(100%-6.5px)_6px,calc(100%-6.8px)_7px,6.8px_7px,6.5px_6px,1px_0)]";
const OVER_Y: &str = "top-[calc(anchor(top)-9px)] bottom-[calc(anchor(bottom)-9px)]";
const OVER_X: &str = "left-[calc(anchor(left)-9px)] right-[calc(anchor(right)-9px)]";
const EDGE_Y: &str = "top-[calc(anchor(top)-8px)] bottom-[calc(anchor(bottom)-8px)]";
const EDGE_X: &str = "left-[calc(anchor(left)-8px)] right-[calc(anchor(right)-8px)]";
const INK: &str = "bg-stone-900 text-stone-50 [--tt-dim:.8] shadow-[inset_0_1px_0_rgb(255_255_255/.12),0_2px_6px_-2px_rgb(28_25_23/.3),0_12px_26px_-10px_rgb(28_25_23/.4)] dark:bg-stone-800 dark:shadow-[inset_0_1px_0_rgb(255_255_255/.08),0_0_0_1px_rgb(255_255_255/.14),0_12px_28px_-8px_rgb(0_0_0/.8)]";
const INVERT: &str = "bg-stone-900 text-white shadow-[0_2px_6px_-2px_rgb(28_25_23/.3),0_12px_26px_-10px_rgb(28_25_23/.4)] [--tt-dim:.8] dark:bg-white dark:text-stone-900";
const LIGHT: &str = "bg-white text-stone-800 [--tt-dim:.86] shadow-[0_0_0_1px_rgb(28_25_23/.1),0_2px_6px_-2px_rgb(28_25_23/.12),0_14px_30px_-10px_rgb(28_25_23/.28)] dark:bg-stone-800 dark:text-stone-100 dark:shadow-[inset_0_1px_0_rgb(255_255_255/.08),0_0_0_1px_rgb(255_255_255/.14),0_12px_28px_-8px_rgb(0_0_0/.8)]";
const GLASS: &str = "bg-white/94 text-stone-900 backdrop-blur-xl backdrop-saturate-150 [--tt-dim:.9] shadow-[inset_0_1px_0_#fff,0_0_0_1px_rgb(28_25_23/.09),0_14px_30px_-10px_rgb(28_25_23/.28)] dark:bg-stone-900/88 dark:text-white dark:shadow-[inset_0_1px_0_rgb(255_255_255/.14),0_0_0_1px_rgb(255_255_255/.16),0_12px_28px_-8px_rgb(0_0_0/.8)]";
const TINTED: &str = "shadow-[inset_0_1px_0_rgb(255_255_255/.22),0_2px_6px_-2px_rgb(28_25_23/.25),0_12px_26px_-10px_rgb(28_25_23/.35)]";
const FULL: &str = "[--tt-dim:1]";
const NEON: &str = "bg-stone-950 shadow-[0_0_0_1px_currentColor,0_0_22px_-3px_currentColor,inset_0_0_12px_-6px_currentColor]";
const AURORA: &str = "bg-stone-950 text-white [--tt-dim:.86] [background-image:radial-gradient(120%_140%_at_0%_0%,rgb(109_40_217/.8),transparent_60%),radial-gradient(120%_140%_at_100%_100%,rgb(14_116_144/.8),transparent_60%)] shadow-[inset_0_1px_0_rgb(255_255_255/.22),0_12px_30px_-10px_rgb(109_40_217/.6)]";
const CLAY: &str = "bg-stone-100 text-stone-800 shadow-[inset_0_-2px_4px_rgb(120_113_108/.16),inset_0_2px_3px_#fff,0_10px_20px_-8px_rgb(28_25_23/.35)] dark:bg-stone-700 dark:text-stone-50 dark:shadow-[inset_0_-3px_6px_rgb(12_10_9/.45),inset_0_2px_3px_rgb(255_255_255/.16),0_10px_22px_-8px_rgb(0_0_0/.8)]";
const TERMINAL: &str = "bg-[#07130c] font-mono text-green-400 shadow-[0_0_0_1px_rgb(74_222_128/.45),0_12px_26px_-10px_rgb(0_0_0/.6)]";
const PAPER: &str = "bg-[#fbf6e8] text-stone-800 shadow-[0_0_0_1px_rgb(120_90_40/.22),0_10px_20px_-10px_rgb(80_60_20/.45)]";
const INK_EDGE: &str = "ot-tt-ed hidden bg-white/14 dark:block";
const LIGHT_EDGE: &str = "ot-tt-ed bg-stone-900/12 dark:bg-white/14";
const ON: &str = "cursor-help appearance-none rounded-sm border-0 bg-transparent p-0 text-left text-inherit underline decoration-current/45 decoration-dotted decoration-[1.5px] underline-offset-[.22em] transition-[text-decoration-color] [font:inherit] hover:decoration-current focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600";
const HELP: &str = "relative inline-grid size-[1.35em] shrink-0 cursor-help appearance-none place-items-center rounded-full border-0 bg-stone-900/8 p-0 text-[.8em] font-semibold leading-none text-stone-600 transition-colors before:absolute before:-inset-2 before:content-[''] hover:bg-stone-900 hover:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:bg-white/12 dark:text-stone-300 dark:hover:bg-white dark:hover:text-stone-900";
const KBD: &str = "inline-flex h-[1.55em] min-w-[1.55em] shrink-0 items-center justify-center rounded-[.35em] bg-current/14 px-[.4em] font-sans text-[.92em] font-medium leading-none";
const APPLE: &str = "inline-flex items-center overflow-hidden [font-family:Zapfino,serif] max-w-[clamp(0px,calc((1ch-.85em)*999),4em)] supports-[-webkit-touch-callout:none]:max-w-[4em]";
const OTHER: &str = "inline-flex items-center overflow-hidden [font-family:Zapfino,serif] max-w-[clamp(0px,calc((.85em-1ch)*999),4em)] supports-[-webkit-touch-callout:none]:max-w-0";
const GROUP: &str = "contents [--tt-g:.4s] [transition:--tt-g_1ms_.3s_allow-discrete] hover:[--tt-g:0s] hover:[transition:--tt-g_1ms_.4s_allow-discrete]";

props! {
    Tip [
        "top", "bottom", "left", "right", "start", "end", "center", "auto", "light", "delay", "wrap", "no_arrow", "tap", "through", "as_label", "cut", "help", "invert", "neon",
        "aurora", "clay", "crystal", "terminal", "paper", "shown", "typed", "follow", "follow_x", "follow_y",
    ] {
        text: String,
        keys: String,
        kbd: String,
        tip_class: String,
        wait: Num,
        linger: Num,
        on: String,
        lang: String,
        title: String,
        icon: Visual,
        kind: String,
        image: String,
        alt: String,
        video: String,
        avatar: String,
        status: String,
        link: TipLink,
        foot: N,
        steps: Strs,
        code: String,
        colors: Strs,
        rating: Num,
        progress: Num,
        value: String,
        trend: Num,
        chart: Nums,
        rows: Pairs,
        more: String,
        timer: Num,
        copy: String,
        done: bool,
        said: String,
        at: (f64, f64),
        trigger: Trigger,
    }
}

props! {
    TipGroup ["glide", "light"] {
        wait: Num,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TipLink {
    pub words: String,
    pub href: String,
}

impl<A: ToString, B: ToString> From<(A, B)> for TipLink {
    fn from((words, href): (A, B)) -> TipLink {
        TipLink { words: words.to_string(), href: href.to_string() }
    }
}

impl From<&str> for TipLink {
    fn from(href: &str) -> TipLink {
        TipLink { words: String::new(), href: href.into() }
    }
}

impl From<String> for TipLink {
    fn from(href: String) -> TipLink {
        TipLink { words: String::new(), href }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trigger {
    #[default]
    Thing,
    Native,
    Pressed,
    Off,
    Held,
}

pub struct Own {
    pub tag: &'static str,
    pub class: &'static str,
    pub text: String,
    pub label: Option<String>,
}

pub struct Cap {
    pub apple: String,
    pub other: Option<String>,
}

fn capped(name: &str) -> (&str, Option<&'static str>) {
    match name.to_ascii_lowercase().as_str() {
        "mod" | "cmdorctrl" => ("\u{2318}", Some("Ctrl")),
        "shift" => ("\u{21e7}", Some("Shift")),
        "alt" | "option" => ("\u{2325}", Some("Alt")),
        "ctrl" | "control" => ("\u{2303}", Some("Ctrl")),
        "meta" | "cmd" | "command" => ("\u{2318}", Some("Win")),
        "enter" | "return" => ("\u{21b5}", None),
        "backspace" => ("\u{232b}", None),
        "tab" => ("\u{21e5}", None),
        "up" | "arrowup" => ("\u{2191}", None),
        "down" | "arrowdown" => ("\u{2193}", None),
        "left" | "arrowleft" => ("\u{2190}", None),
        "right" | "arrowright" => ("\u{2192}", None),
        "escape" | "esc" =>("Esc", None),
        _ => (name, None),
    }
}

pub fn caps(text: &str) -> Vec<Cap> {
    let text = text.trim();
    let parts: Vec<&str> = text.split('+').map(str::trim).filter(|part| !part.is_empty()).collect();
    let plus = text.ends_with("++");
    let several = parts.len() > 1 || (parts.len() == 1 && plus);
    let signs = "\u{2318}\u{21e7}\u{2325}\u{2303}";
    let held = text.chars().take_while(|letter| signs.contains(*letter)).count();
    if held > 0 && !several {
        let mut all: Vec<Cap> = text.chars().take(held).map(|sign| Cap { apple: sign.into(), other: None }).collect();
        let rest: String = text.chars().skip(held).collect();
        if !rest.trim().is_empty() {
            all.push(Cap { apple: rest.trim().into(), other: None });
        }
        return all;
    }
    if !several {
        let (apple, other) = if text.chars().count() > 1 && text.chars().all(|letter| letter.is_ascii_lowercase()) { capped(text) } else { (text, None) };
        return vec![Cap { apple: apple.into(), other: other.map(Into::into) }];
    }
    let mut all: Vec<Cap> = parts
        .iter()
        .map(|name| {
            let (apple, other) = capped(name);
            let apple = if apple.chars().count() == 1 { apple.to_uppercase() } else { apple.to_string() };
            Cap { apple, other: other.map(Into::into) }
        })
        .collect();
    if plus {
        all.push(Cap { apple: "+".into(), other: None });
    }
    all
}

pub fn cap_class() -> &'static str {
    KBD
}

pub fn apple_class() -> &'static str {
    APPLE
}

pub fn other_class() -> &'static str {
    OTHER
}

pub fn drawn_class() -> &'static str {
    "font-sans before:content-[attr(data-k)]"
}

pub fn painted(classes: &str) -> String {
    let fills = |class: &&str| {
        let name = class.strip_prefix("dark:").unwrap_or(class);
        ["bg-", "from-", "via-", "to-", "backdrop-"].iter().any(|start| name.starts_with(start))
    };
    classes.split_whitespace().filter(fills).collect::<Vec<_>>().join(" ")
}

pub fn bright(name: &str) -> &'static str {
    match name {
        "slate" | "gray" | "zinc" | "neutral" | "stone" => "text-stone-200",
        "red" => "text-red-300",
        "orange" => "text-orange-300",
        "amber" => "text-amber-300",
        "yellow" => "text-yellow-300",
        "lime" => "text-lime-300",
        "green" => "text-green-300",
        "emerald" => "text-emerald-300",
        "teal" => "text-teal-300",
        "cyan" => "text-cyan-300",
        "sky" => "text-sky-300",
        "blue" => "text-blue-300",
        "indigo" => "text-indigo-300",
        "violet" => "text-violet-300",
        "purple" => "text-purple-300",
        "fuchsia" => "text-fuchsia-300",
        "pink" => "text-pink-300",
        "rose" => "text-rose-300",
        _ => "text-lime-300",
    }
}

pub fn aloud(keys: &[Cap]) -> String {
    let one = |key: &Cap| match &key.other {
        Some(other) if key.apple == "\u{2318}" => format!("\u{2318}/{other}"),
        Some(other) => other.clone(),
        None => key.apple.clone(),
    };
    keys.iter().map(one).collect::<Vec<_>>().join(" + ")
}

fn nearest(wanted: f64) -> usize {
    (0..STEPS.len()).min_by(|one, two| (STEPS[*one] - wanted).abs().total_cmp(&(STEPS[*two] - wanted).abs())).unwrap_or(1)
}

impl<N> Tip<N> {
    pub fn spot(&self) -> (Side, Align) {
        place(&self.look, Side::Top, Align::Center)
    }

    pub fn own(&mut self) -> Option<Own> {
        let said = words::Words::of(self.lang.as_deref());
        if let Some(text) = self.on.take() {
            return Some(Own { tag: "button", class: ON, text, label: None });
        }
        if self.look.has("help") {
            return Some(Own { tag: "button", class: HELP, text: "?".into(), label: Some(said.help.into()) });
        }
        (self.look.has("cut") && self.kids.is_empty())
            .then(|| Own { tag: "span", class: "block min-w-0 truncate [scroll-timeline:--ot-tt-cut_inline]", text: self.text.clone().unwrap_or_default(), label: None })
    }

    pub fn settle(&mut self, tag: &str, off: bool, linked: bool, own: bool, held: bool) {
        let button = tag == "button" && !off;
        let bound = held || self.at.is_some() || self.look.has("cut") || self.look.has("shown");
        self.trigger = Some(match () {
            () if bound => Trigger::Held,
            () if tag == "button" && off => Trigger::Off,
            () if button && (own || self.look.has("tap")) => Trigger::Pressed,
            () if button || (tag == "a" && linked && !self.look.has("tap")) => Trigger::Native,
            () => Trigger::Thing,
        });
    }

    pub fn native(&self) -> bool {
        matches!(self.trigger, Some(Trigger::Native | Trigger::Pressed))
    }

    pub fn pressed(&self) -> bool {
        self.trigger == Some(Trigger::Pressed)
    }

    pub fn off(&self) -> bool {
        self.trigger == Some(Trigger::Off)
    }

    pub fn popover(&self) -> Option<&'static str> {
        self.native().then(|| if self.pressed() { "auto" } else { "hint" })
    }

    pub fn role(&self) -> &'static str {
        if self.link.is_some() || self.foot.is_some() {
            "group"
        } else {
            "tooltip"
        }
    }

    fn waits(&self) -> usize {
        let wanted = match self.wait {
            Some(wait) if wait.get().is_finite() => wait.get().max(0.0),
            _ if self.look.has("delay") => 500.0,
            _ => 70.0,
        };
        nearest(wanted)
    }

    fn lingers(&self) -> &'static str {
        self.linger.map(|linger| linger.get()).filter(|linger| linger.is_finite()).map_or("", |linger| LINGER[nearest(linger)])
    }

    pub fn wrap_classes(&self) -> String {
        let wait = self.waits();
        let look = &self.look;
        if look.has("shown") {
            return look.finish("group/tip relative inline-flex max-w-full [--tt:block] [--tt-o:1]");
        }
        let base = if look.has("cut") { WRAP.replace(" hover:[--tt:block]", "") } else { WRAP.to_string() };
        look.finish(&cx(&[
            &base,
            if look.has("cut") { "inline-grid min-w-0" } else if self.pressed() && !look.has("help") { "inline" } else { "inline-flex" },
            if self.at.is_some() { AROUND } else { NAMED },
            WAIT[wait],
            if self.native() { INTEREST[wait] } else { "" },
            if self.native() { AT_ONCE } else { "" },
            if self.native() { "" } else { TAP },
            self.lingers(),
            if self.native() || self.lingers().is_empty() { "" } else { LINGERS },
            if self.off() { REACHED } else { "" },
            if look.has("cut") { CUT } else { "" },
        ]))
    }

    pub fn shell_classes(&self) -> String {
        let look = &self.look;
        let spot = self.spot();
        let (away, area) = match spot {
            (Side::Top, Align::Center) => ("bottom-full left-1/2 -translate-x-1/2 p-2", "[position-area:top]"),
            (Side::Top, Align::Start) => ("bottom-full left-0 py-2", "[position-area:top_span-right]"),
            (Side::Top, Align::End) => ("bottom-full right-0 py-2", "[position-area:top_span-left]"),
            (Side::Bottom, Align::Center) => ("top-full left-1/2 -translate-x-1/2 p-2", "[position-area:bottom]"),
            (Side::Bottom, Align::Start) => ("top-full left-0 py-2", "[position-area:bottom_span-right]"),
            (Side::Bottom, Align::End) => ("top-full right-0 py-2", "[position-area:bottom_span-left]"),
            (Side::Left, Align::Center) => ("right-full top-1/2 -translate-y-1/2 p-2", "[position-area:left]"),
            (Side::Left, Align::Start) => ("right-full top-0 px-2", "[position-area:left_span-bottom]"),
            (Side::Left, Align::End) => ("right-full bottom-0 px-2", "[position-area:left_span-top]"),
            (Side::Right, Align::Center) => ("left-full top-1/2 -translate-y-1/2 p-2", "[position-area:right]"),
            (Side::Right, Align::Start) => ("left-full top-0 px-2", "[position-area:right_span-bottom]"),
            (Side::Right, Align::End) => ("left-full bottom-0 px-2", "[position-area:right_span-top]"),
        };
        let turns = match spot {
            _ if look.has("auto") => "[position-try-fallbacks:flip-block,right,left] [position-try-order:most-height]",
            (Side::Top | Side::Bottom, Align::Center) => "[position-try-fallbacks:flip-block]",
            (Side::Top | Side::Bottom, _) => "[position-try-fallbacks:flip-inline,flip-block,flip-block_flip-inline]",
            (_, Align::Center) => "[position-try-fallbacks:flip-inline,top,bottom]",
            _ => "[position-try-fallbacks:flip-inline,flip-block,flip-inline_flip-block,top,bottom]",
        };
        if look.has("shown") {
            return cx(&["absolute z-10 w-max", if look.has("wrap") { "max-w-[17rem]" } else { "" }, away]);
        }
        cx(&[
            SHELL,
            away,
            area,
            turns,
            if look.has("wrap") { "max-w-[min(17rem,calc(100vw-.5rem))]" } else { "max-w-[calc(100vw-.5rem)]" },
            if self.native() && self.done != Some(true) { NATIVE } else { "" },
            if self.trigger == Some(Trigger::Held) || self.done.is_some() { HELD } else { "" },
            if look.has("through") { "pointer-events-none" } else { "" },
        ])
    }

    fn paint(&self) -> (String, &'static str) {
        let look = &self.look;
        let plain = matches!(look.color, None | Some(Color::Default));
        let named = hue(look.color.unwrap_or_default());
        let ready = |body: &str, edge: &'static str| (body.to_string(), edge);
        if look.has("invert") {
            return ready(INVERT, "");
        }
        if look.has("neon") {
            return (cx(&[NEON, bright(named)]), "bg-current");
        }
        if look.has("aurora") {
            return ready(AURORA, "");
        }
        if look.has("clay") {
            return ready(CLAY, "");
        }
        if look.has("terminal") {
            return ready(TERMINAL, "bg-green-400/45");
        }
        if look.has("paper") {
            return ready(PAPER, "bg-[#cdb98f]");
        }
        if look.has("crystal") {
            return ready(GLASS, LIGHT_EDGE);
        }
        let tone = look.tone();
        match look.variant {
            _ if look.has("light") && plain => ready(LIGHT, LIGHT_EDGE),
            Some(Variant::Glass) if plain => ready(GLASS, LIGHT_EDGE),
            Some(Variant::Glass) => (cx(&[GLASS, tone.ink, FULL]), LIGHT_EDGE),
            Some(Variant::Soft | Variant::Outline | Variant::Ghost | Variant::Link | Variant::Dashed) if plain => ready(LIGHT, LIGHT_EDGE),
            Some(Variant::Soft | Variant::Outline | Variant::Ghost | Variant::Link | Variant::Dashed) => (cx(&[LIGHT, tone.ink, FULL]), LIGHT_EDGE),
            _ if look.has("light") => (cx(&[LIGHT, tone.ink, FULL]), LIGHT_EDGE),
            Some(Variant::Gradient) => (cx(&[&calm(tone.gradient), TINTED]), ""),
            Some(Variant::Glow) if !plain => (cx(&[&calm(tone.solid), &calm(tone.glow)]), ""),
            _ if plain => ready(INK, INK_EDGE),
            _ => (cx(&[&calm(tone.solid), TINTED]), ""),
        }
    }

    pub fn body_classes(&self) -> String {
        let look = &self.look;
        let (from, turned) = match self.spot().0 {
            Side::Top => ("[translate:0_calc((1-var(--tt-o))*var(--tt-y,5px))]", "[@container_anchored(fallback:flip-block)]:[--tt-y:-5px]"),
            Side::Bottom => ("[translate:0_calc((1-var(--tt-o))*var(--tt-y,-5px))]", "[@container_anchored(fallback:flip-block)]:[--tt-y:5px]"),
            Side::Left => ("[translate:calc((1-var(--tt-o))*var(--tt-x,5px))_0]", "[@container_anchored(fallback:flip-inline)]:[--tt-x:-5px]"),
            Side::Right => ("[translate:calc((1-var(--tt-o))*var(--tt-x,-5px))_0]", "[@container_anchored(fallback:flip-inline)]:[--tt-x:5px]"),
        };
        let shape = if self.is_card() {
            cx(&[
                look.pick(["w-48 text-[0.68rem]", "w-56 text-xs", "w-64 text-xs", "w-72 text-sm", "w-80 text-base"]),
                if self.image.is_some() || self.video.is_some() { "p-1.5" } else { "p-3" },
                "block text-left",
                look.radius_or(Radius::Lg).class(),
            ])
        } else {
            cx(&[
                "flex w-fit items-center gap-2",
                if look.has("wrap") { "text-center text-balance" } else { "" },
                look.pick(["px-2 py-1 text-[0.68rem]", "px-2.5 py-1 text-xs", "px-3 py-1.5 text-xs", "px-3.5 py-2 text-sm", "px-4 py-2.5 text-base"]),
                look.radius_or(Radius::Md).class(),
            ])
        };
        let motion = if look.has("shown") { "relative font-medium leading-snug".into() } else { cx(&[BODY, from, turned]) };
        crate::tw(&cx(&[&motion, &shape, &self.paint().0]), self.tip_class.as_deref())
    }

    pub fn clip_classes(&self) -> &'static str {
        if self.look.has("shown") {
            "pointer-events-none absolute inset-0 [clip-path:inset(0)]"
        } else {
            CLIP
        }
    }

    pub fn arrows(&self) -> Vec<String> {
        if self.look.has("no_arrow") {
            return Vec::new();
        }
        let (side, align) = self.spot();
        let edge = self.paint().1;
        let fill = painted(&self.body_classes());
        let ink = if self.look.has("neon") { bright(hue(self.look.color.unwrap_or_default())) } else { "" };
        let upright = matches!(side, Side::Top | Side::Bottom);
        let along = |upright: bool, own: bool| -> [&'static str; 4] {
            match (upright, align) {
                (true, Align::Start) if own => [ALONG_Y, OVER_Y, EDGE_Y, "left-3 left-[min(calc(anchor(center)-7px),calc(anchor(left)+12px))]"],
                (true, Align::End) if own => [ALONG_Y, OVER_Y, EDGE_Y, "right-3 right-[min(calc(anchor(center)-7px),calc(anchor(right)+12px))]"],
                (true, _) => [ALONG_Y, OVER_Y, EDGE_Y, "left-[calc(50%-7px)] left-[calc(anchor(center)-7px)]"],
                (false, Align::Start) if own => [ALONG_X, OVER_X, EDGE_X, "top-2 top-[min(calc(anchor(center)-7px),calc(anchor(top)+10px))]"],
                (false, Align::End) if own => [ALONG_X, OVER_X, EDGE_X, "bottom-2 bottom-[min(calc(anchor(center)-7px),calc(anchor(bottom)+10px))]"],
                (false, _) => [ALONG_X, OVER_X, EDGE_X, "top-[calc(50%-7px)] top-[calc(anchor(center)-7px)]"],
            }
        };
        let away = match side {
            Side::Top => ("top-[calc(100%-9px)] -bottom-20", "top-[calc(100%-8px)] -bottom-20"),
            Side::Bottom => ("-top-20 bottom-[calc(100%-9px)]", "-top-20 bottom-[calc(100%-8px)]"),
            Side::Left => ("left-[calc(100%-9px)] -right-20", "left-[calc(100%-8px)] -right-20"),
            Side::Right => ("-left-20 right-[calc(100%-9px)]", "-left-20 right-[calc(100%-8px)]"),
        };
        let mut all = Vec::new();
        let mut draw = |[shape, over, rim, across]: [&'static str; 4], away: (&str, &str)| {
            if !edge.is_empty() {
                all.push(cx(&[shape, rim, across, away.1, ink, edge]));
            }
            all.push(cx(&[shape, over, across, away.0, &fill]));
        };
        draw(along(upright, true), away);
        let still = self.look.has("shown");
        if !still && (!upright || self.look.has("auto")) {
            draw(along(!upright, false), ("not-supports-[anchor-scope:all]:hidden", "not-supports-[anchor-scope:all]:hidden"));
        }
        if still {
            return all.iter().map(|classes| classes.split(' ').filter(|class| !class.starts_with("supports-") && !class.starts_with("[position-") && !class.contains("anchor(")).collect::<Vec<_>>().join(" ")).collect();
        }
        all
    }

    pub fn spoken(&self) -> Option<String> {
        self.done.map(|done| if done { self.done_words() } else { String::new() })
    }

    pub fn done_words(&self) -> String {
        self.said.clone().unwrap_or_else(|| words::Words::of(self.lang.as_deref()).copied.into())
    }

    pub fn follows(&mut self, at: (f64, f64)) {
        self.at = Some(at);
    }

    pub fn finger(&self, id: &str) -> Option<Part<N>> {
        self.at?;
        Some(part("span", "pointer-events-none [anchor-name:--ot-tt] [position-anchor:--ot-tt-w]").set("id", format!("{id}-at")).set("aria-hidden", "true"))
    }
}

impl<N> TipGroup<N> {
    pub fn class(&self) -> String {
        let wanted = self.wait.map_or(400.0, |wait| wait.get().max(0.0));
        let wait = match wanted {
            wait if wait < 1.0 => "[--tt-g:0s]",
            wait if wait < 200.0 => "[--tt-g:.15s]",
            wait if wait < 350.0 => "[--tt-g:.3s]",
            wait if wait < 600.0 => "",
            _ => "[--tt-g:.8s]",
        };
        let glide = match () {
            () if !self.look.has("glide") => "",
            () if self.look.has("light") => "ot-tt-gl [--tt-gp:#fff] [--tt-gi:#292524] [--tt-ge:rgb(28_25_23/.12)] [--tt-gs:0_0_0_1px_rgb(28_25_23/.1),0_2px_6px_-2px_rgb(28_25_23/.12),0_14px_30px_-10px_rgb(28_25_23/.28)] dark:[--tt-gp:#292524] dark:[--tt-gi:#fafaf9] dark:[--tt-ge:rgb(255_255_255/.14)] dark:[--tt-gs:0_0_0_1px_rgb(255_255_255/.14),0_12px_28px_-8px_rgb(0_0_0/.8)]",
            () => "ot-tt-gl [--tt-gp:#1c1917] [--tt-gi:#fafaf9] [--tt-ge:transparent] [--tt-gs:inset_0_1px_0_rgb(255_255_255/.13),0_2px_6px_-2px_rgb(28_25_23/.3),0_12px_26px_-10px_rgb(28_25_23/.4)] dark:[--tt-gp:#292524] dark:[--tt-ge:rgb(255_255_255/.14)] dark:[--tt-gs:0_0_0_1px_rgb(255_255_255/.14),0_12px_28px_-8px_rgb(0_0_0/.8)]",
        };
        self.look.finish(&cx(&[&crate::tw(GROUP, Some(wait)), glide]))
    }

    pub fn style(&self) -> Option<String> {
        self.look.has("glide").then(|| tip_css::GLIDE.to_string())
    }
}

#[macro_export]
macro_rules! tip {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__tip!(@weigh [$($o)*] [] plain $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start tip Tip; text: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start tip Tip; $($t)*) };
}

#[macro_export]
macro_rules! tipgroup {
    (@view $p:ident [$($a:tt)*] $b:tt $o:tt) => {
        div![class: $p.class(), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids), $p.style().map(|__css| Node::element("style", ::std::vec::Vec::<::otttter::Attr>::new(), ::std::vec![Node::from(__css)]))]
    };
    ($($t:tt)*) => { $crate::__go!(@start tipgroup TipGroup; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tip {
    (@weigh [] $n:tt $how:ident $p:ident $a:tt) => { $crate::__tip!(@draw $how $n $p $a) };
    (@weigh [{open $v:expr} $($o:tt)*] $n:tt $how:ident $p:ident $a:tt) => { $crate::__tip!(@weigh [$($o)*] [$v] $how $p $a) };
    (@weigh [copy $($o:tt)*] $n:tt $how:ident $p:ident [$($a:tt)*]) => {{
        let __copier = copier();
        $p.done = ::core::option::Option::Some(__copier.copied());
        let __clip = $p.copy.take().unwrap_or_default();
        $crate::__tip!(@weigh [$($o)*] $n rich $p [$($a)* onclick: move |_| __copier.copy(&__clip),])
    }};
    (@weigh [follow $($o:tt)*] $n:tt $how:ident $p:ident $a:tt) => { $crate::__tip!(@follow [$($o)*] $n $p $a) };
    (@weigh [follow_x $($o:tt)*] $n:tt $how:ident $p:ident $a:tt) => { $crate::__tip!(@follow [$($o)*] $n $p $a) };
    (@weigh [follow_y $($o:tt)*] $n:tt $how:ident $p:ident $a:tt) => { $crate::__tip!(@follow [$($o)*] $n $p $a) };
    (@weigh [$x:tt $($o:tt)*] $n:tt $how:ident $p:ident $a:tt) => { $crate::__tip!(@weigh [$($o)*] $n rich $p $a) };
    (@follow $o:tt $n:tt $p:ident [$($a:tt)*]) => {{
        let __at: State<(f64, f64)> = state((-1.0, -1.0));
        $p.follows(__at.get());
        $crate::__tip!(@weigh $o $n rich $p [$($a)* onpointermove: move |__e: Event| __at.set((__e.x.round(), __e.y.round())),])
    }};
    (@draw $how:ident [$($n:tt)*] $p:ident [$($a:tt)*]) => {{
        let __id: ::std::string::String = match $p.look.id.take() {
            ::core::option::Option::Some(__id) => __id,
            ::core::option::Option::None => ::std::format!("tip-{}", uid()),
        };
        let __open: ::core::option::Option<bool> = $crate::__now!([$($n)*]);
        let __own = $p.own();
        let __mine = __own.as_ref().is_some_and(|__own| __own.tag == "button");
        let mut __kids: ::std::vec::Vec<Node> = ::std::mem::take(&mut $p.kids);
        let __first: ::core::option::Option<Node> = match __own {
            ::core::option::Option::Some(__own) if __own.tag == "button" => ::core::option::Option::Some(button![class: __own.class, "type": "button", aria-label: __own.label, __own.text]),
            ::core::option::Option::Some(__own) => ::core::option::Option::Some(span![class: __own.class, __own.text]),
            ::core::option::Option::None if __kids.is_empty() => ::core::option::Option::None,
            ::core::option::Option::None => ::core::option::Option::Some(__kids.remove(0)),
        };
        if let ::core::option::Option::Some(Node::Element { tag, attrs, .. }) = &__first {
            let __has = |__name: &str| attrs.iter().any(|__attr| __attr.name == __name && __attr.rendered().is_some());
            $p.settle(tag, __has("disabled"), __has("href"), __mine, __open.is_some());
        }
        let (__name, __about) = if $p.look.has("cut") { (::core::option::Option::None, ::core::option::Option::None) } else if $p.look.has("as_label") { (::core::option::Option::Some(__id.clone()), ::core::option::Option::None) } else { (::core::option::Option::None, ::core::option::Option::Some(__id.clone())) };
        let __first = __first.map(|__first| {
            let __first = match __name {
                ::core::option::Option::Some(__name) => $crate::__attach!(__first, [aria-labelledby: __name,]),
                ::core::option::Option::None => $crate::__attach!(__first, [aria-describedby: __about.clone(),]),
            };
            if $p.native() {
                let __press = $p.pressed().then(|| __id.clone());
                $crate::__fill!(__first, ["interestfor": __id.clone(), "popovertarget": __press.clone(), "popovertargetaction": __press.map(|_| "show"),])
            } else {
                __first
            }
        });
        let __off = $p.off();
        let __held = match ($p.done, __open) {
            (::core::option::Option::Some(true), _) => ::core::option::Option::Some(true),
            (_, __open) => __open,
        };
        let __spoken = $p.spoken().map(|__said| span![class: "sr-only", role: "status", __said]);
        let __shell = $p.shell_classes();
        let __body = $p.body_classes();
        let __clip = $p.clip_classes();
        let __arrows = $p.arrows();
        let __role = $p.role();
        let __finger = $crate::__tip!(@finger $how $p __id);
        let (__inside, __css) = $crate::__tip!(@inside $how $p __id);
        span![
            class: $p.wrap_classes(), "tabindex": __off.then_some("0"), role: __off.then_some("group"), aria-describedby: __off.then(|| __id.clone()), $($a)*
            __first,
            __kids,
            __finger,
            span![id: __id.clone(), role: __role, class: __shell, "popover": $p.popover(), data-open: __held.map(|__on| __on.to_string()),
                span![class: __body, __inside],
                (!__arrows.is_empty()).then(|| i![class: __clip, aria-hidden: "true", __arrows.into_iter().map(|__class| b![class: __class]).collect::<::std::vec::Vec<Node>>()]),
            ],
            __spoken,
            __css,
        ]
    }};
    (@finger plain $p:ident $id:ident) => { ::core::option::Option::<Node>::None };
    (@finger rich $p:ident $id:ident) => { $p.finger(&$id).map(|__part| $crate::__tip!(@build __part)) };
    (@inside plain $p:ident $id:ident) => {{
        let __keys = $p.keys.take().or_else(|| $p.kbd.take()).map(|__k| $crate::__tip!(@keys __k));
        (::std::vec![Node::from($p.text.take()), Node::from(__keys)], ::core::option::Option::<Node>::None)
    }};
    (@inside rich $p:ident $id:ident) => {{
        let __keys: ::core::option::Option<Node> = $p.keys.take().or_else(|| $p.kbd.take()).map(|__k| $crate::__tip!(@keys __k));
        let __part = $p.inside(__keys);
        let __css = $p.css(&$id, &__part);
        ($crate::__tip!(@build __part), (!__css.is_empty()).then(|| Node::element("style", ::std::vec::Vec::<::otttter::Attr>::new(), ::std::vec![Node::from(__css)])))
    }};
    (@keys $k:ident) => {{
        let __caps = $crate::kit::tip::caps(&$k);
        let __aloud = $crate::kit::tip::aloud(&__caps);
        span![class: "relative inline-flex shrink-0 gap-[.2em]", span![class: "sr-only", __aloud], __caps.into_iter().map(|__cap| kbd![class: $crate::kit::tip::cap_class(), aria-hidden: "true", match __cap.other {
            ::core::option::Option::Some(__other) => ::std::vec![
                span![class: $crate::kit::tip::apple_class(), span![class: $crate::kit::tip::drawn_class(), "data-k": __cap.apple]],
                span![class: $crate::kit::tip::other_class(), span![class: $crate::kit::tip::drawn_class(), "data-k": __other]],
            ],
            ::core::option::Option::None => ::std::vec![span![class: $crate::kit::tip::drawn_class(), "data-k": __cap.apple]],
        }]).collect::<::std::vec::Vec<Node>>()]
    }};
    (@build $part:expr) => {
        $crate::kit::badge::build(
            $part,
            &mut |__tag, __attrs, __kids, _| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                Node::element(__tag, __attrs, __kids)
            },
            |__svg| markup(__svg),
        )
    };
}

fn own_part<N>(node: Option<N>) -> Option<Kid<N>> {
    node.map(Kid::Own)
}
