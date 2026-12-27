use crate::kit::press::{shown_keys, spoken_keys, Choice, Step};
use crate::kit::{cx, fx, FOCUS_RING};
use crate::{Look, Num, Radius, Variant, Visual};

const BASE: &str = "group/button relative isolate inline-flex shrink-0 cursor-pointer select-none items-center justify-center whitespace-nowrap font-semibold tracking-[-0.01em] transition duration-200 ease-[cubic-bezier(.34,1.56,.64,1)] active:scale-[0.96] motion-reduce:transition-none motion-reduce:active:scale-100 focus-visible:outline-2 focus-visible:outline-offset-2 disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&_svg]:shrink-0";
const SIZES: [&str; 5] = [
    "h-7 gap-1 px-2.5 text-xs [&_svg]:size-3.5",
    "h-8 gap-1.5 px-3 text-sm [&_svg]:size-4",
    "h-10 gap-2 px-4 text-sm [&_svg]:size-[1.125rem]",
    "h-12 gap-2 px-6 text-base [&_svg]:size-5",
    "h-14 gap-2.5 px-8 text-lg [&_svg]:size-6",
];
const SQUARE: [&str; 5] = ["size-7 [&_svg]:size-3.5", "size-8 [&_svg]:size-4", "size-10 [&_svg]:size-5", "size-12 [&_svg]:size-6", "size-14 [&_svg]:size-7"];
const LIVELY: &str = "[&_svg]:transition [&_svg]:duration-300 [&_svg]:ease-[cubic-bezier(.34,1.56,.64,1)] motion-safe:hover:[&_svg]:scale-115 motion-safe:active:[&_svg]:scale-90";
const LINK_SIZES: [&str; 5] = ["gap-1 text-xs [&_svg]:size-3.5", "gap-1.5 text-sm [&_svg]:size-4", "gap-1.5 text-sm [&_svg]:size-[1.125rem]", "gap-2 text-base [&_svg]:size-5", "gap-2 text-lg [&_svg]:size-6"];
const SHINE: &str = "overflow-hidden before:pointer-events-none before:absolute before:inset-y-0 before:left-0 before:-z-10 before:w-1/2 before:-translate-x-[150%] before:skew-x-[-20deg] before:bg-white/30 before:transition-transform before:duration-700 hover:before:translate-x-[250%]";
const LIFT: &str = "hover:-translate-y-0.5 hover:shadow-lg";
pub const SPINNER: &str = "inline-block size-[1.1em] shrink-0 animate-spin motion-reduce:[animation-duration:4s] rounded-full border-2 border-current border-r-transparent";

const TALL: [&str; 5] = [
    "min-h-7 py-1 gap-1 px-2.5 text-xs [&_svg]:size-3.5",
    "min-h-8 py-1 gap-1.5 px-3 text-sm [&_svg]:size-4",
    "min-h-10 py-2 gap-2 px-4 text-sm [&_svg]:size-[1.125rem]",
    "min-h-12 py-2.5 gap-2.5 px-6 text-base [&_svg]:size-5",
    "min-h-14 py-3 gap-3 px-8 text-lg [&_svg]:size-6",
];
const OPENING: [&str; 5] = [
    "h-7 px-[0.4375rem] text-xs [&_svg]:size-3.5",
    "h-8 px-2 text-sm [&_svg]:size-4",
    "h-10 px-[0.6875rem] text-sm [&_svg]:size-[1.125rem]",
    "h-12 px-3.5 text-base [&_svg]:size-5",
    "h-14 px-4 text-lg [&_svg]:size-6",
];
const AURORA: &str = "bg-stone-900 text-white hover:brightness-110";
pub const OPEN_OUTER: &str = "grid grid-cols-[0fr] transition-[grid-template-columns,padding] duration-300 ease-out group-hover/button:grid-cols-[1fr] group-hover/button:pl-2 group-focus-visible/button:grid-cols-[1fr] group-focus-visible/button:pl-2 [@media(hover:none)]:grid-cols-[1fr] [@media(hover:none)]:pl-2";
pub const PICTURE: &str = "-ml-1 size-[1.75em] shrink-0 rounded-full object-cover";
pub const SUB: &str = "max-w-full truncate text-[0.8em] font-medium opacity-90";
const COUNT: &str = "ot-count";
const KEYS: &str = "-mr-1 rounded-md border border-current/40 px-1.5 py-px font-sans text-[0.75em] font-medium";
pub const BADGE: &str = "absolute -right-1.5 -top-1.5 z-10 grid h-5 min-w-5 place-items-center rounded-full bg-red-700 px-1 text-[0.6875rem] font-bold leading-none text-white ring-2 ring-white dark:ring-stone-950";
const DOT: &str = "absolute -right-0.5 -top-0.5 z-10 size-2.5 rounded-full bg-red-600 ring-2 ring-white dark:ring-stone-950";
pub const TIP: &str = "pointer-events-none absolute bottom-full left-1/2 z-50 mb-2 hidden w-max max-w-56 -translate-x-1/2 origin-bottom scale-90 opacity-0 transition-all transition-discrete duration-200 ease-out motion-reduce:transition-none group-hover/button:scale-100 group-hover/button:opacity-100 group-focus-visible/button:scale-100 group-focus-visible/button:opacity-100 starting:group-hover/button:scale-90 starting:group-hover/button:opacity-0 starting:group-focus-visible/button:scale-90 starting:group-focus-visible/button:opacity-0 whitespace-normal rounded-lg bg-stone-900 px-2.5 py-1.5 text-center text-xs font-medium normal-case leading-4 tracking-normal text-white shadow-lg group-hover/button:block group-focus-visible/button:block dark:bg-white dark:text-stone-900";

props! {
    Btn [
        "full", "shine", "lift", "caps", "submit", "reset", "disabled", "loading", "square_icon",
        "ripple", "spotlight", "tilt", "magnetic", "beam", "aurora", "pulse", "shimmer", "neon", "burst", "roll",
        "expand", "wrap", "stacked", "start", "phone_full", "touch", "dot",
        "once", "repeat", "no_double", "haptic", "sound", "online",
        "liquid", "sparkle", "jelly", "glitch", "appear", "fill", "ring", "always",
    ] {
        icon: Visual,
        end: Visual,
        href: String,
        loading: bool,
        busy: String,
        disabled: bool,
        pressed: bool,
        label: String,
        title: String,
        kind: String,
        target: String,
        text_class: String,
        sub: String,
        picture: String,
        badge: Num,
        keys: String,
        tip: String,
        download: String,
        progress: Num,
        done: bool,
        done_text: String,
        failed: bool,
        failed_text: String,
        hotkey: String,
        hold: Num,
        confirm: String,
        undo: Num,
        undo_text: String,
        cooldown: Num,
        auto: Num,
        copy: String,
        share: String,
        say: String,
        motion: String,
        swap: Visual,
        theme: String,
        reveal: String,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Bit {
    pub class: String,
    pub pace: Option<String>,
    pub visual: Option<Visual>,
    pub text: Option<String>,
    pub cells: usize,
    pub hidden: bool,
    pub go: Option<&'static str>,
    pub open: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Show {
    pub stopped: bool,
    pub busy: bool,
    pub phase: Option<&'static str>,
    pub words: Option<String>,
    pub icon: Option<Visual>,
    pub count: Option<String>,
    pub gauge: Option<(f64, String)>,
    pub kind: String,
    pub status: Option<String>,
    pub tight: bool,
}

impl Bit {
    pub fn hidden(class: impl Into<String>) -> Bit {
        Bit { class: class.into(), hidden: true, ..Bit::default() }
    }

    fn says(class: &str, text: String) -> Bit {
        Bit { class: class.into(), text: Some(text), ..Bit::default() }
    }
}

fn gauge(level: f64, pace: &str) -> Option<(f64, String)> {
    Some((level, pace.to_string()))
}

impl<N> Btn<N> {
    fn percent(&self) -> Option<f64> {
        self.progress.map(Num::get).filter(|now| *now > 0.0 && *now < 100.0)
    }

    pub fn show(&self, step: Step, square: bool) -> Show {
        let mut show = self.at(step);
        if self.confirm.is_some() || self.hold.is_some() || self.undo.is_some() || self.copy.is_some() || self.share.is_some() {
            let news = matches!(step, Step::Asking | Step::Undoing(_) | Step::Copied | Step::Missed);
            show.status = Some(show.words.clone().filter(|_| news).unwrap_or_default());
        }
        if (square || self.look.has("square_icon")) && !self.look.has("expand") {
            show.tight = true;
            show.count = None;
            if !show.busy {
                show.words = None;
            }
            if step == Step::Asking {
                show.icon = Some(crate::icons::check().into());
            }
        }
        show
    }

    fn at(&self, step: Step) -> Show {
        let plan = self.plan();
        let mut show = Show { busy: self.busy_now(), stopped: self.stopped(), kind: self.kind_attr(), icon: self.icon.clone().or_else(|| self.choice().and_then(Choice::icon)), words: self.busy_text(), ..Show::default() };
        if plan.submit && !plan.sends(step) {
            show.kind = "button".into();
        }
        let part = |left: u32, all: u32| gauge(100.0 * f64::from(left.saturating_sub(1)) / f64::from(all.max(1)), "tick");
        if plan.hold > 0 {
            show.gauge = gauge(0.0, "fast");
        } else if plan.undo > 0 || plan.rest > 0 || plan.auto > 0 {
            show.gauge = gauge(100.0, "off");
        }
        let (check, cross) = (Visual::from(crate::icons::check()), Visual::from(crate::icons::x()));
        let done = |show: &mut Show, words: Option<String>| {
            show.phase = Some("done");
            show.icon = Some(check.clone());
            show.words = words;
        };
        match step {
            Step::Asking => {
                show.phase = Some("ask");
                show.words = Some(self.confirm.clone().unwrap_or_else(|| "Press again to confirm".into()));
            }
            Step::Holding => {
                show.phase = Some("hold");
                show.gauge = gauge(100.0, &format!("{}s", f64::from(plan.hold) / 1000.0));
            }
            Step::Ready => {
                show.phase = Some("ready");
                show.gauge = gauge(100.0, "fast");
            }
            Step::Undoing(left) => {
                show.phase = Some("undo");
                show.icon = Some(crate::icons::undo().into());
                show.words = Some(self.undo_text.clone().unwrap_or_else(|| "Undo".into()));
                show.count = Some(format!("{left}s"));
                show.gauge = part(left, plan.undo);
            }
            Step::Resting(left) => {
                show.phase = Some("rest");
                show.stopped = true;
                show.count = Some(format!("{left}s"));
                show.gauge = part(left, plan.rest);
            }
            Step::Ticking(left) => {
                show.phase = Some("auto");
                show.count = Some(format!("{left}s"));
                show.gauge = part(left, plan.auto);
            }
            Step::Copied => done(&mut show, Some(self.done_text.clone().unwrap_or_else(|| "Copied".into()))),
            Step::Missed => {
                show.phase = Some("failed");
                show.icon = Some(cross.clone());
                show.words = Some(self.failed_text.clone().unwrap_or_else(|| "Could not copy".into()));
            }
            Step::Spent => {
                show.stopped = true;
                done(&mut show, self.done_text.clone());
            }
            Step::Idle | Step::Repeating(_) => {}
        }
        if let Some(percent) = self.percent() {
            show.phase = Some("progress");
            show.stopped = true;
            show.count = Some(format!("{percent:.0}%"));
            show.gauge = gauge(percent, "fast");
        } else if self.progress.is_some() && show.gauge.is_none() {
            show.gauge = gauge(0.0, "fast");
        }
        if show.busy {
            show.phase = self.marked().then_some("busy");
        } else if self.failed == Some(true) {
            show.phase = Some("failed");
            show.icon = Some(cross);
            show.words = self.failed_text.clone();
        } else if self.done == Some(true) {
            done(&mut show, self.done_text.clone());
        }
        show
    }

    fn marked(&self) -> bool {
        self.done.is_some() || self.failed.is_some() || self.progress.is_some()
    }

    fn spreads(&self) -> bool {
        self.tip.is_some() || self.badge.is_some() || ["dot", "touch", "pulse", "beam", "burst", "tilt", "magnetic"].iter().any(|word| self.look.has(word))
    }

    fn effects(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = fx::WORDS.iter().copied().filter(|word| self.look.has(word)).collect();
        if self.look.has("shine") && self.spreads() {
            names.push("glint");
        }
        names
    }

    pub fn fx_attr(&self) -> Option<String> {
        let names = self.effects();
        (!names.is_empty()).then(|| names.join(" "))
    }

    fn moves(&self) -> Option<(&'static str, String)> {
        fx::motion(self.motion.as_deref()?, self.look.has("always"))
    }

    pub fn motion_attr(&self) -> Option<&'static str> {
        self.moves().map(|(name, _)| name)
    }

    fn choice(&self) -> Option<Choice> {
        self.theme.as_deref().map(Choice::of)
    }

    pub fn theme_does(&self) -> Option<&'static str> {
        self.choice().filter(|_| self.look.has("asleep") && !self.plan().gated()).map(Choice::name)
    }

    pub fn theme_reveal(&self) -> Option<String> {
        self.theme_does().and(self.reveal.clone())
    }

    fn stacked(&self) -> Option<&'static str> {
        match self.choice() {
            Some(Choice::Toggle) if self.icon.is_none() => Some("sky"),
            Some(Choice::Cycle) if self.icon.is_none() => Some("cycle"),
            _ => self.swap.as_ref().map(|_| "swap"),
        }
    }

    pub fn icons(&self, show: &mut Show) -> (String, Vec<(&'static str, Visual)>) {
        let still = !matches!(show.phase, Some("ask" | "undo" | "done" | "failed"));
        let (sun, moon) = (("ot-sun", crate::icons::sun().into()), ("ot-moon", crate::icons::moon().into()));
        match self.stacked() {
            Some(_) if !still => ("ot-icon ot-stack".into(), show.icon.take().map(|icon| ("ot-one", icon)).into_iter().collect()),
            Some("sky") => ("ot-icon ot-stack ot-sky".into(), vec![sun, moon]),
            Some("cycle") => ("ot-icon ot-stack ot-cycle".into(), vec![sun, moon, ("ot-auto", crate::icons::monitor().into())]),
            Some(_) => ("ot-icon ot-stack".into(), show.icon.take().map(|icon| ("ot-off", icon)).into_iter().chain(self.swap.clone().map(|icon| ("ot-on", icon))).collect()),
            None => ("ot-icon inline-flex".into(), show.icon.take().map(|icon| ("ot-one", icon)).into_iter().collect()),
        }
    }

    pub fn css(&self, show: &Show) -> Option<String> {
        let mut names = self.effects();
        names.extend(self.stacked());
        if self.badge.is_some() {
            names.push("bump");
        }
        if show.gauge.is_some() {
            names.push("gauge");
        }
        if self.marked() || self.copy.is_some() || self.share.is_some() || self.look.has("once") {
            names.push("phases");
        }
        let hold = self.plan().hold;
        let rule = if hold > 0 { fx::hold_rule(f64::from(hold) / 1000.0) } else { String::new() };
        let moves = self.moves().map(|(_, css)| css).unwrap_or_default();
        let all = fx::css(&names).unwrap_or_default() + &rule + &moves;
        (!all.is_empty()).then_some(all)
    }

    pub fn under(&self, show: &Show) -> Vec<Bit> {
        let names = self.effects();
        let mut bits: Vec<Bit> = names.iter().filter_map(|name| fx::layer(name).map(|class| Bit::hidden(if *name == "pulse" { cx(&[class, self.look.tone().text]) } else { class.to_string() }))).collect();
        if names.iter().any(|name| fx::aimed(name)) {
            bits.push(Bit { cells: 15, ..Bit::hidden("ot-zone") });
        }
        if let Some((level, pace)) = &show.gauge {
            let (class, drawn) = if self.look.has("ring") { (cx(&["ot-l ot-gauge ot-round", self.look.tone().text]), fx::ring(*level)) } else { ("ot-l ot-gauge".to_string(), fx::fill(*level)) };
            bits.push(Bit { pace: Some(pace.clone()), visual: Some(drawn), ..Bit::hidden(class) });
        }
        bits
    }

    pub fn beside(&self, show: &Show) -> Vec<Bit> {
        let mut bits = Vec::new();
        if let Some(count) = &show.count {
            bits.push(Bit::says(COUNT, count.clone()));
        }
        if let Some(keys) = self.keys.clone().or_else(|| self.hotkey.as_deref().map(shown_keys)).filter(|keys| !keys.is_empty() && !show.tight) {
            bits.push(Bit { hidden: true, ..Bit::says(KEYS, keys) });
        }
        bits
    }

    fn badge_text(&self) -> Option<String> {
        self.badge.map(Num::get).filter(|count| *count >= 1.0).map(|count| if count > 99.0 { "99+".into() } else { format!("{count:.0}") })
    }

    pub fn over(&self) -> Vec<Bit> {
        let mut bits = Vec::new();
        if let Some(count) = self.badge_text() {
            let odd = self.badge.is_some_and(|count| count.get() as i64 % 2 != 0);
            bits.push(Bit { pace: Some(if odd { "odd" } else { "even" }.into()), ..Bit::says(&cx(&["ot-bump", BADGE]), count) });
        } else if self.look.has("dot") {
            bits.push(Bit::hidden(DOT));
        }
        if let Some(tip) = &self.tip {
            bits.push(Bit { hidden: true, ..Bit::says(TIP, tip.clone()) });
        }
        bits
    }

    pub fn label_attr(&self) -> Option<String> {
        let label = self.label.clone()?;
        Some(match self.badge_text() {
            Some(count) => format!("{label}, {count}"),
            None => label,
        })
    }

    pub fn keys_attr(&self) -> Option<String> {
        self.hotkey.as_deref().map(spoken_keys)
    }

    pub fn column(&self) -> &'static str {
        if self.look.has("stacked") {
            "flex min-w-0 flex-col items-center leading-tight"
        } else {
            "flex min-w-0 flex-col items-start leading-tight"
        }
    }
}

impl<N> Btn<N> {
    pub fn stopped(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled") || self.busy_now()
    }

    pub fn busy_now(&self) -> bool {
        self.loading == Some(true) || self.look.has("loading")
    }

    pub fn kind_attr(&self) -> String {
        if let Some(kind) = &self.kind {
            return kind.clone();
        }
        if self.look.has("submit") {
            "submit".into()
        } else if self.look.has("reset") {
            "reset".into()
        } else {
            "button".into()
        }
    }

    pub fn busy_text(&self) -> Option<String> {
        self.busy.clone().filter(|_| self.busy_now())
    }

    pub fn target_attr(&self) -> Option<String> {
        self.target.clone().or_else(|| self.href.as_deref().filter(|href| href.starts_with("http")).map(|_| "_blank".to_string()))
    }

    pub fn class(&self, square: bool) -> String {
        let mut look = self.look.clone();
        if self.sub.is_some() || look.has("stacked") || look.has("wrap") {
            look.words.push("tall");
        }
        if self.spreads() {
            look.words.retain(|word| *word != "shine");
        }
        if self.progress.is_some() || self.cooldown.is_some() || look.has("once") {
            look.words.push("clear");
        }
        let square = square || self.look.has("square_icon");
        if square && look.has("ring") && look.radius.is_none() {
            look.radius = Some(Radius::Full);
        }
        let switches = self.choice() == Some(Choice::Toggle) || self.swap.is_some() || look.has("fill") || look.has("toggled");
        classes(&look, square, self.pressed.is_some() && !switches)
    }
}

pub fn classes(look: &Look, square: bool, toggle: bool) -> String {
    let variant = look.variant_or(Variant::Solid);
    let is_link = variant == Variant::Link;
    let size = if is_link {
        look.pick(LINK_SIZES)
    } else if look.has("expand") {
        look.pick(OPENING)
    } else if look.has("tall") {
        look.pick(TALL)
    } else if square {
        look.pick(SQUARE)
    } else {
        look.pick(SIZES)
    };
    let radius = if is_link { "rounded-sm" } else { look.radius_or(Radius::Lg).class() };
    let tone = look.tone();
    let paint = if look.has("aurora") {
        AURORA.to_string()
    } else if look.has("neon") {
        cx(&["border border-current", tone.text])
    } else {
        variant.paint(tone)
    };
    let mut base = if look.has("wrap") { BASE.replace("whitespace-nowrap", "max-w-full whitespace-normal text-balance").replace("shrink-0 cursor", "cursor") } else { BASE.to_string() };
    if look.has("start") {
        base = base.replace("justify-center", "justify-start text-left");
    }
    look.finish(&cx(&[
        &base,
        size,
        radius,
        &paint,
        tone.focus,
        FOCUS_RING,
        if square { LIVELY } else { "" },
        if look.has("full") { "w-full" } else { "" },
        if look.has("shine") { SHINE } else { "" },
        if look.has("lift") { LIFT } else { "" },
        if look.has("caps") { "uppercase tracking-[0.12em]" } else { "" },
        if toggle { "aria-pressed:ring-2 aria-pressed:ring-current/30 aria-pressed:brightness-95" } else { "" },
        if look.has("stacked") { "flex-col" } else { "" },
        if look.has("clear") { "data-[phase]:!opacity-90" } else { "" },
        if look.has("phone_full") { "max-sm:w-full" } else { "" },
        if look.has("touch") { "after:absolute after:-inset-2 after:content-['']" } else { "" },
    ]))
}

#[macro_export]
macro_rules! btn {
    (@view $p:ident [$($a:tt)*] [] []) => { $crate::__plain!($p false [$($a)*]) };
    (@view $p:ident [$($a:tt)*] [] [$(rich)+]) => { $crate::__btn!($p false [$($a)*] $crate::kit::press::Step::Idle) };
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => { $crate::__press!($p false [$($a)*] [$($b)*]) };
    ($($t:tt)*) => { $crate::__go!(@start btn Btn; $($t)*) };
}

#[macro_export]
macro_rules! iconbtn {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        if $p.icon.is_none() && $p.theme.is_none() {
            $p.icon = $p.kids.is_empty().then_some($crate::Visual::Text("•".into()));
        }
        $crate::iconbtn!(@draw $p [$($a)*] [$($b)*] [$($o)*])
    }};
    (@draw $p:ident [$($a:tt)*] [] []) => { $crate::__plain!($p true [$($a)*]) };
    (@draw $p:ident [$($a:tt)*] [] [$(rich)+]) => { $crate::__btn!($p true [$($a)*] $crate::kit::press::Step::Idle) };
    (@draw $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => { $crate::__press!($p true [$($a)*] [$($b)*]) };
    (theme : $($t:tt)*) => { $crate::__go!(@start iconbtn Btn; theme: $($t)*) };
    ($first:expr $(, $($t:tt)*)?) => { $crate::__go!(@start iconbtn Btn; icon: $first $(, $($t)*)?) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __plain {
    ($p:ident $square:literal [$($a:tt)*]) => {{
        let __class = $p.class($square);
        let __stopped = $p.stopped();
        let __busy = $p.busy_now();
        let __start: ::core::option::Option<Node> = if __busy {
            ::core::option::Option::Some(span![class: $crate::kit::button::SPINNER, aria-hidden: "true"])
        } else {
            $crate::__icon!($p.icon.take(), "inline-flex")
        };
        let __end = $crate::__icon!($p.end.take(), "inline-flex transition group-hover/button:translate-x-0.5");
        let __text: ::core::option::Option<Node> = match $p.busy_text() {
            ::core::option::Option::Some(text) => ::core::option::Option::Some(span![class: "truncate", text]),
            ::core::option::Option::None if !$p.kids.is_empty() => {
                ::core::option::Option::Some(span![class: $p.look_text(), ::std::mem::take(&mut $p.kids)])
            }
            ::core::option::Option::None => ::core::option::Option::None,
        };
        let __pressed = $p.pressed.map(|on| on.to_string());
        match $p.href.take() {
            ::core::option::Option::Some(href) => a![
                class: __class, href: href, "target": $p.target_attr(), "rel": $p.target_attr().map(|_| "noopener noreferrer"),
                aria-disabled: __stopped.then_some("true"), "tabindex": __stopped.then_some("-1"),
                aria-label: $p.label.take(), "title": $p.title.take(), id: $p.look.id.take(),
                $($a)*
                __start, __text, __end,
            ],
            ::core::option::Option::None => button![
                class: __class, "type": $p.kind_attr(), disabled: __stopped, aria-busy: __busy.then_some("true"),
                aria-pressed: __pressed, aria-label: $p.label.take(), "title": $p.title.take(), id: $p.look.id.take(),
                $($a)*
                __start, __text, __end,
            ],
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __btn {
    ($p:ident $square:literal [$($a:tt)*] $step:expr) => {{
        let __class = $p.class($square);
        let mut __show = $p.show($step, $square);
        let __draw = |__bits: ::std::vec::Vec<$crate::kit::button::Bit>| -> ::std::vec::Vec<Node> {
            __bits.into_iter().map(|__bit| {
                let __cells: ::std::vec::Vec<Node> = (0..__bit.cells).map(|_| tag!("i")).collect();
                let __drawn = __bit.visual.map(|__visual| $crate::__vis!(__visual));
                span![class: __bit.class, data-pace: __bit.pace, aria-hidden: __bit.hidden.then_some("true"), __cells, __drawn, __bit.text]
            }).collect()
        };
        let __css = $p.css(&__show).map(|__css| tag!("style", __css));
        let __under = __draw($p.under(&__show));
        let __picture = $p.picture.take().map(|__src| img![class: $crate::kit::button::PICTURE, src: __src, alt: ""]);
        let __start: ::core::option::Option<Node> = if __show.busy {
            ::core::option::Option::Some(span![class: $crate::kit::button::SPINNER, aria-hidden: "true"])
        } else {
            let (__class, __icons) = $p.icons(&mut __show);
            let __icons: ::std::vec::Vec<Node> = __icons.into_iter().map(|(__class, __icon)| span![class: __class, $crate::__vis!(__icon)]).collect();
            (!__icons.is_empty()).then(|| span![class: __class, aria-hidden: "true", __icons])
        };
        let __end = $crate::__icon!($p.end.take(), "inline-flex transition group-hover/button:translate-x-0.5");
        let __words: ::core::option::Option<Node> = match __show.words.take() {
            ::core::option::Option::Some(text) => ::core::option::Option::Some(span![class: "truncate", text]),
            _ if $p.kids.is_empty() => ::core::option::Option::None,
            _ if $p.look.has("roll") => {
                let __kids = ::std::mem::take(&mut $p.kids);
                ::core::option::Option::Some(span![class: "ot-roll", span![class: $p.look_text(), __kids.clone()], span![class: $p.look_text(), aria-hidden: "true", __kids]])
            }
            _ => ::core::option::Option::Some(span![class: $p.look_text(), ::std::mem::take(&mut $p.kids)]),
        };
        let __words = match $p.sub.take() {
            ::core::option::Option::Some(__sub) => ::core::option::Option::Some(span![class: $p.column(), __words, span![class: $crate::kit::button::SUB, __sub]]),
            ::core::option::Option::None => __words,
        };
        let __words = match __words {
            ::core::option::Option::Some(__inner) if $p.look.has("expand") => ::core::option::Option::Some(span![class: $crate::kit::button::OPEN_OUTER, span![class: "min-w-0 overflow-hidden", __inner]]),
            __words => __words,
        };
        let __live = __show.status.take().map(|__status| span![class: "sr-only", role: "status", aria-live: "polite", __status]);
        let (__beside, __over) = (__draw($p.beside(&__show)), __draw($p.over()));
        let __pressed = $p.pressed.map(|on| on.to_string());
        match $p.href.take() {
            ::core::option::Option::Some(href) => a![
                class: __class, href: href, "target": $p.target_attr(), "rel": $p.target_attr().map(|_| "noopener noreferrer"),
                aria-disabled: __show.stopped.then_some("true"), "tabindex": __show.stopped.then_some("-1"),
                aria-label: $p.label_attr(), "title": $p.title.take(), id: $p.look.id.take(), "download": $p.download.take(),
                data-motion: $p.motion_attr(), data-fx: $p.fx_attr(), data-phase: __show.phase, aria-description: $p.tip.take(), aria-keyshortcuts: $p.keys_attr(),
                $($a)*
                __css, __under, __picture, __start, __words, __beside, __end, __over, __live,
            ],
            ::core::option::Option::None => button![
                class: __class, "type": __show.kind, disabled: __show.stopped, aria-busy: __show.busy.then_some("true"),
                aria-pressed: __pressed, aria-label: $p.label_attr(), "title": $p.title.take(), id: $p.look.id.take(),
                data-theme-do: $p.theme_does(), data-theme-reveal: $p.theme_reveal(), data-motion: $p.motion_attr(), data-fx: $p.fx_attr(), data-phase: __show.phase, aria-description: $p.tip.take(), aria-keyshortcuts: $p.keys_attr(),
                $($a)*
                __css, __under, __picture, __start, __words, __beside, __end, __over, __live,
            ],
        }
    }};
}

impl<N> Btn<N> {
    pub fn look_text(&self) -> String {
        crate::tw(if self.look.has("wrap") { "min-w-0" } else { "truncate" }, self.text_class.as_deref())
    }
}

props! {
    Btns ["vertical", "spaced", "full", "tray", "glide", "dock", "grow", "dim", "appear", "divided", "phone_stack", "scroll", "disabled", "compact", "swipe"] {
        label: String,
        highlight: String,
        speed: Num,
        gap: Num,
        columns: Num,
        more: Num,
        auto: Num,
        keys: String,
        remember: String,
    }
}

impl<N> Btns<N> {
    pub fn bar(&self, picks: bool) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = fx::BARS.iter().map(|(name, _)| *name).filter(|name| self.look.has(name)).collect();
        if self.look.has("glide") {
            names.extend(self.look.has("vertical").then_some("vertical"));
        } else if picks {
            names.push("pick");
        }
        if self.look.variant == Some(Variant::Gradient) {
            names.push("frame");
        }
        names
    }

    pub fn class(&self) -> String {
        let (base, tuned) = (self.shape(), self.tuned());
        if tuned.is_empty() { base } else { crate::tw(&base, Some(&tuned)) }
    }

    fn shape(&self) -> String {
        let look = &self.look;
        let vertical = look.has("vertical");
        if self.trayed() {
            let radius = look.radius_or(Radius::Lg);
            let inner = match radius {
                Radius::None => "[&>*]:rounded-none",
                Radius::Full if !vertical => "[&>*]:rounded-full",
                Radius::Sm => "[&>*]:rounded-sm",
                _ => "[&>*]:rounded-lg",
            };
            return look.finish(&cx(&[
                "relative isolate inline-flex max-w-full gap-1 p-1",
                &self.frame(),
                &self.ink(),
                if vertical { "flex-col rounded-2xl" } else { radius.class() },
                inner,
                if look.has("full") || look.has("grow") { "w-full [&>*]:flex-1" } else { "" },
            ]));
        }
        if look.has("spaced") {
            return look.finish(&cx(&["flex flex-wrap gap-2", if vertical { "flex-col items-stretch" } else { "items-center" }, if look.has("full") { "w-full [&>*]:flex-1" } else { "" }]));
        }
        let radius = look.radius_or(Radius::Lg);
        let joined = match (vertical, radius) {
            (_, Radius::None) => "[&>*]:rounded-none",
            (false, Radius::Sm) => "[&>*]:rounded-none [&>*:first-child]:rounded-l-md [&>*:last-child]:rounded-r-md",
            (false, Radius::Md) => "[&>*]:rounded-none [&>*:first-child]:rounded-l-lg [&>*:last-child]:rounded-r-lg",
            (false, Radius::Lg) => "[&>*]:rounded-none [&>*:first-child]:rounded-l-xl [&>*:last-child]:rounded-r-xl",
            (false, Radius::Xl) => "[&>*]:rounded-none [&>*:first-child]:rounded-l-2xl [&>*:last-child]:rounded-r-2xl",
            (false, Radius::Full) => "[&>*]:rounded-none [&>*:first-child]:rounded-l-full [&>*:last-child]:rounded-r-full",
            (true, Radius::Sm) => "[&>*]:rounded-none [&>*:first-child]:rounded-t-md [&>*:last-child]:rounded-b-md",
            (true, Radius::Md) => "[&>*]:rounded-none [&>*:first-child]:rounded-t-lg [&>*:last-child]:rounded-b-lg",
            (true, Radius::Lg) => "[&>*]:rounded-none [&>*:first-child]:rounded-t-xl [&>*:last-child]:rounded-b-xl",
            (true, Radius::Xl) => "[&>*]:rounded-none [&>*:first-child]:rounded-t-2xl [&>*:last-child]:rounded-b-2xl",
            (true, Radius::Full) => "[&>*]:rounded-none [&>*:first-child]:rounded-t-3xl [&>*:last-child]:rounded-b-3xl",
        };
        look.finish(&cx(&[
            "isolate inline-flex",
            if vertical { "flex-col [&>*+*]:-mt-px" } else { "[&>*+*]:-ml-px" },
            "[&>*:focus-visible]:z-10 [&>*:hover]:z-10",
            joined,
            if look.has("full") || look.has("grow") { "w-full [&>*]:flex-1" } else { "" },
        ]))
    }
}

#[macro_export]
macro_rules! btns {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        use $crate::kit::bar::Chosen as _;
        let __chosen = $b;
        let __now = __chosen.get();
        let __uid = uid();
        let __over = state(false);
        let __from = keep(0.0f64);
        let __went = keep((__now.only(), ""));
        let __way = $crate::kit::bar::way(__went.get(), __now.only());
        __went.set(__way);
        let (__every, __swipe, __off) = ($p.pace(), $p.look.has("swipe"), $p.look.has("disabled"));
        let mut __ids: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        let mut __can: ::std::vec::Vec<bool> = ::std::vec::Vec::new();
        for __kid in &$p.kids {
            if let Node::Element { tag: "button" | "a", attrs, .. } = __kid {
                let __own = attrs.iter().find(|__attr| __attr.name == "id").and_then(|__attr| __attr.rendered()).map(|(_, __id)| __id);
                __ids.push(__own.unwrap_or_else(|| ::std::format!("{__uid}-{}", __ids.len())));
                __can.push(!__off && !attrs.iter().any(|__attr| __attr.name == "disabled" && __attr.rendered().is_some()));
            }
        }
        let (__ids, __can) = (::std::rc::Rc::new(__ids), ::std::rc::Rc::new(__can));
        let mut __at = 0;
        $p.kids = ::std::mem::take(&mut $p.kids).into_iter().map(|__kid: Node| {
            if !::core::matches!(&__kid, Node::Element { tag: "button" | "a", .. }) {
                return __kid;
            }
            let (__mine, __names, __open) = (__at, ::std::rc::Rc::clone(&__ids), ::std::rc::Rc::clone(&__can));
            __at += 1;
            $crate::__join!(__kid;
                id: __ids[__mine].clone(),
                aria-pressed: __now.has(__mine).to_string(),
                onclick: move || __chosen.set(__chosen.get().pressed(__mine)),
                onkeydown: move |__event: ::otttter::Event| if let ::core::option::Option::Some(__to) = $crate::kit::bar::arrow(&__event.key, __mine, &__open) {
                    page::focus(&__names[__to]);
                    if let ::core::option::Option::Some(__next) = __chosen.get().moved(__to) {
                        __chosen.set(__next);
                    }
                },
            )
        }).collect();
        let __turn = {
            let __can = ::std::rc::Rc::clone(&__can);
            move |__forward: bool| {
                let __here = __chosen.get();
                let __next = __here.only().and_then(|__at| $crate::kit::bar::beside(__at, __forward, &__can)).and_then(|__to| __here.moved(__to));
                if let ::core::option::Option::Some(__next) = __next {
                    __chosen.set(__next);
                }
            }
        };
        let __tick = __turn.clone();
        effect_with_cleanup((__now.only(), __over.get(), __every), move || {
            let __runs = __every > 0 && !__over.get() && !window::matches("(prefers-reduced-motion: reduce)");
            let __ticking = __runs.then(|| timer::every(__every, move || __tick(true)));
            move || {
                if let ::core::option::Option::Some(__ticking) = __ticking {
                    __ticking.stop();
                }
            }
        });
        if let ::core::option::Option::Some(__first) = $p.keys.take() {
            for __at in 0..9usize {
                let __can = ::std::rc::Rc::clone(&__can);
                hotkey(&::std::format!("{__first}+{}", __at + 1), move || if __can.get(__at) == ::core::option::Option::Some(&true) {
                    __chosen.set(__chosen.get().pressed(__at));
                });
            }
        }
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let (__read, __saved, __count) = (keep(false), __now.save(), __can.len());
            effect(__saved.clone(), move || {
                if __read.get() {
                    return storage::local::set(&__name, &__saved);
                }
                __read.set(true);
                let __kept = storage::local::get(&__name).and_then(|__text| $crate::kit::bar::Chosen::load(&__text, __count));
                if let ::core::option::Option::Some(__kept) = __kept {
                    if __kept != __chosen.get() {
                        __chosen.set(__kept);
                    }
                }
            });
        }
        let __pace = (__every > 0 && !__over.get()).then(|| if __now.only().unwrap_or_default() % 2 == 0 { "even" } else { "odd" });
        $crate::__more!($p [$($o)*]);
        $crate::__btns!($p true [$($a)* data-way: __way.1,] __pace;
            onpointerenter: move |_: ::otttter::Event| if __every > 0 { __over.set(true) },
            onpointerleave: move |_: ::otttter::Event| if __every > 0 { __over.set(false) },
            onpointerdown: move |__event: ::otttter::Event| if __swipe && __event.pointer_type == "touch" { __from.set(__event.x) },
            onpointerup: move |__event: ::otttter::Event| if __swipe && __event.pointer_type == "touch" {
                let __moved = __event.x - __from.get();
                if __moved.abs() > 36.0 {
                    __turn(__moved < 0.0);
                }
            },
        )
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        $crate::__more!($p [$($o)*]);
        $crate::__btns!($p false [$($a)*] ::core::option::Option::<&str>::None;)
    }};
    ($($t:tt)*) => { $crate::__go!(@start btns Btns; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __more {
    ($p:ident []) => {};
    ($p:ident [more]) => {
        let __all = state(false);
        let (__shown, __count) = ($p.shown(), $p.kids.len());
        if __count > __shown {
            let (__open, __rest) = (__all.get(), __count - __shown);
            $p.kids = ::std::mem::take(&mut $p.kids).into_iter().enumerate().map(|(__at, __kid): (usize, Node)| {
                if __at < __shown || __open { __kid } else { $crate::__join!(__kid; hidden: true) }
            }).collect();
            $p.kids.push(button![class: $crate::kit::bar::MORE, "type": "button", data-more: "", aria-expanded: __open.to_string(),
                aria-label: if __open { "Show fewer".to_string() } else { ::std::format!("Show {__rest} more") },
                onclick: move || __all.flip(), if __open { "−".to_string() } else { ::std::format!("+{__rest}") }]);
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __btns {
    ($p:ident $picks:literal [$($a:tt)*] $pace:expr; $($more:tt)*) => {{
        let __names = $p.bar($picks);
        let mut __kids: ::std::vec::Vec<Node> = ::std::mem::take(&mut $p.kids);
        if $p.look.has("disabled") {
            __kids = __kids.into_iter().map(|__kid| if ::core::matches!(&__kid, Node::Element { tag, .. } if *tag == "button") { $crate::__join!(__kid; disabled: true) } else { __kid }).collect();
        }
        let __pace: ::core::option::Option<&str> = $pace;
        let __slide = $p.look.has("glide").then(|| [
            tag!("i", class: "ot-near", aria-hidden: "true"),
            tag!("i", class: ::std::format!("ot-slide {}", $p.slide()), data-slide: $p.style(), data-pace: __pace, aria-hidden: "true"),
        ]);
        let __group = div![class: $p.class(), role: "group", id: $p.look.id.take(), aria-label: $p.label.take(), data-bar: (!__names.is_empty()).then(|| __names.join(" ")), $($a)* __slide, __kids];
        let __group = $crate::__join!(__group; $($more)*);
        match $crate::kit::fx::bar_css(&__names) {
            ::core::option::Option::Some(__css) => ::core::convert::Into::<Node>::into([tag!("style", __css), __group]),
            ::core::option::Option::None => __group,
        }
    }};
}
