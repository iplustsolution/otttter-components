use std::collections::BTreeSet;

pub mod card;
pub mod deck;
pub mod note;
pub mod paint;
pub mod queue;
pub mod room;
pub mod words;

pub use deck::Toaster;

use self::card::{card, glyph, Classes, Face, Own};
use self::deck::{clock_of, paints, words_of};
use self::note::{ToastFiles, ToastNote};
use self::paint::{fill, inks};
use self::words::{Speech, ToastPairs, Word};
use super::{part, Kid, Part};
use crate::kit::feedback::{still, urgent};
use crate::kit::tick::color::math::parse;
use crate::kit::{cx, tick::toast_css::sheet};
use crate::{Color, Look, Num, Radius, Variant, Visual};

pub const SHADE: &str = "[--ts-d:0%] dark:[--ts-d:100%]";
const TOAST: &str = "pointer-events-auto relative flex w-full min-w-0 items-start gap-2.5 py-3.5 pr-3 pl-4 text-start text-[.8125rem]/5 tracking-[-.003em] transition-all transition-discrete duration-300 ease-[cubic-bezier(.22,1,.36,1)] starting:translate-y-2 starting:scale-95 starting:opacity-0 motion-reduce:translate-y-0! motion-reduce:scale-100! motion-reduce:transition-[opacity,display,overlay]";
const STATE: &str = "[&[hidden]]:translate-y-2 [&[hidden]]:scale-95 [&[hidden]]:opacity-0";
const SHUT: &str = "has-[>label>[data-close]:checked]:hidden has-[>label>[data-close]:checked]:scale-95 has-[>label>[data-close]:checked]:opacity-0";
const POPOVER: &str = "fixed z-[100] w-[calc(100%-2rem)] max-w-[22.25rem] not-open:hidden not-open:translate-y-2 not-open:scale-95 not-open:opacity-0";
const PLAIN: &str = "bg-white text-stone-900 shadow-[0_0_0_1px_rgb(28_25_23/.08),0_1px_2px_rgb(41_37_36/.06),0_4px_8px_-2px_rgb(41_37_36/.08),0_12px_22px_-8px_rgb(41_37_36/.08),0_26px_44px_-18px_rgb(41_37_36/.15)] dark:bg-[#232120] dark:text-stone-50 dark:shadow-[inset_0_1px_0_rgb(255_255_255/.08),0_0_0_1px_rgb(255_255_255/.1),0_1px_2px_rgb(0_0_0/.3),0_12px_22px_-8px_rgb(0_0_0/.34),0_26px_44px_-18px_rgb(0_0_0/.5)]";
const LIFT: &str = "shadow-[inset_0_1px_0_rgb(255_255_255/.22),0_1px_2px_rgb(41_37_36/.1),0_12px_22px_-8px_rgb(41_37_36/.22),0_26px_44px_-18px_rgb(41_37_36/.3)]";
const MARK: &str = "grid size-5 shrink-0 place-items-center [&_path]:transition-[stroke-dashoffset] [&_path]:delay-150 [&_path]:duration-500 [&_path]:starting:[stroke-dashoffset:13] motion-reduce:[&_path]:transition-none";
const CLOSE: &str = "relative -my-0.5 -mr-0.5 ml-auto grid size-6 shrink-0 cursor-pointer place-items-center rounded-[.45rem] opacity-60 transition hover:bg-current/10 hover:opacity-100 focus-visible:outline-2 focus-visible:outline-current has-[:focus-visible]:opacity-100 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-current [&_svg]:size-3.5";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Corner {
    pub fn of(look: &Look) -> Corner {
        match (look.has("top"), look.has("left"), look.has("center")) {
            (true, true, _) => Corner::TopLeft,
            (true, false, true) => Corner::Top,
            (true, false, false) => Corner::TopRight,
            (false, true, _) => Corner::BottomLeft,
            (false, false, true) => Corner::Bottom,
            (false, false, false) => Corner::BottomRight,
        }
    }

    pub fn popover(self) -> &'static str {
        match self {
            Corner::TopLeft => "top-[calc(1rem+env(safe-area-inset-top))] right-auto bottom-auto left-4 m-0 sm:top-6 sm:left-6",
            Corner::Top => "top-[calc(1rem+env(safe-area-inset-top))] right-0 bottom-auto left-0 mx-auto my-0 sm:top-6",
            Corner::TopRight => "top-[calc(1rem+env(safe-area-inset-top))] right-4 bottom-auto left-auto m-0 sm:top-6 sm:right-6",
            Corner::BottomLeft => "top-auto right-auto bottom-[calc(1rem+env(safe-area-inset-bottom))] left-4 m-0 sm:bottom-6 sm:left-6",
            Corner::Bottom => "top-auto right-0 bottom-[calc(1rem+env(safe-area-inset-bottom))] left-0 mx-auto my-0 sm:bottom-6",
            Corner::BottomRight => "top-auto right-4 bottom-[calc(1rem+env(safe-area-inset-bottom))] left-auto m-0 sm:right-6 sm:bottom-6",
        }
    }

    pub fn region(self) -> &'static str {
        match self {
            Corner::TopLeft => "top-0 left-0",
            Corner::Top => "inset-x-0 top-0 mx-auto",
            Corner::TopRight => "top-0 right-0",
            Corner::BottomLeft => "bottom-0 left-0",
            Corner::Bottom => "inset-x-0 bottom-0 mx-auto",
            Corner::BottomRight => "right-0 bottom-0",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastSteps(pub u32, pub u32);

impl<A: Into<Num>, B: Into<Num>> From<(A, B)> for ToastSteps {
    fn from((at, all): (A, B)) -> ToastSteps {
        ToastSteps(at.into().get().max(0.0) as u32, all.into().get().max(1.0) as u32)
    }
}

pub trait Dyed {
    fn dyed(self, look: &mut Look) -> Option<String>;
}

impl Dyed for Color {
    fn dyed(self, look: &mut Look) -> Option<String> {
        look.color = Some(self);
        None
    }
}

impl Dyed for &str {
    fn dyed(self, look: &mut Look) -> Option<String> {
        let name = self.trim();
        if name.is_empty() || name == "auto" {
            return None;
        }
        match Color::parse(name) {
            None if parse(name).is_some() => return Some(name.into()),
            found => look.color = Some(found.unwrap_or_default()),
        }
        None
    }
}

impl Dyed for String {
    fn dyed(self, look: &mut Look) -> Option<String> {
        self.as_str().dyed(look)
    }
}

impl Dyed for &String {
    fn dyed(self, look: &mut Look) -> Option<String> {
        self.as_str().dyed(look)
    }
}

impl<D: Dyed> Dyed for Option<D> {
    fn dyed(self, look: &mut Look) -> Option<String> {
        self.and_then(|own| own.dyed(look))
    }
}

pub trait Worn {
    fn worn(self, look: &mut Look) -> Option<String>;
}

impl Worn for Variant {
    fn worn(self, look: &mut Look) -> Option<String> {
        look.variant = Some(self);
        None
    }
}

impl Worn for &str {
    fn worn(self, look: &mut Look) -> Option<String> {
        let mut rest = Vec::new();
        for word in self.split_whitespace().filter(|word| *word != "auto") {
            match Variant::parse(word) {
                Some(variant) => look.variant = Some(variant),
                None => rest.push(word),
            }
        }
        (!rest.is_empty()).then(|| rest.join(" "))
    }
}

impl Worn for String {
    fn worn(self, look: &mut Look) -> Option<String> {
        self.as_str().worn(look)
    }
}

impl Worn for &String {
    fn worn(self, look: &mut Look) -> Option<String> {
        self.as_str().worn(look)
    }
}

impl<W: Worn> Worn for Option<W> {
    fn worn(self, look: &mut Look) -> Option<String> {
        self.and_then(|own| own.worn(look))
    }
}

props! {
    ToastCalls [] {
        queue: &'static str,
    }
}

props! {
    Toast [
        "top", "bottom", "left", "right", "center", "plain", "line", "ring", "border", "noclose", "pill", "island", "strip", "compact", "roomy", "rim", "aurora", "neon", "clay", "crystal", "holo", "terminal",
        "paper", "metal", "chat", "call", "music", "achievement", "update", "ai", "tip", "important", "caution", "discovery", "busy",
    ] {
        title: String,
        text: String,
        icon: Visual,
        action: N,
        trigger: N,
        time: Num,
        tint: String,
        looks: String,
        badge: String,
        from: String,
        stamp: String,
        avatar: String,
        image: String,
        amount: String,
        date: String,
        progress: Num,
        steps: ToastSteps,
        files: ToastFiles,
        rows: ToastPairs,
        lang: String,
        words: ToastPairs,
        title_class: String,
        text_class: String,
        icon_class: String,
        close_class: String,
        badge_class: String,
    }
}

impl<N> Toast<N> {
    fn solid(&self) -> bool {
        matches!(self.look.variant, Some(Variant::Solid | Variant::Gradient | Variant::Glow | Variant::Shadow | Variant::Raised))
    }

    fn color(&self) -> Color {
        self.look.color_or(Color::Default)
    }

    fn placed(&self, popover: bool, stateless_close: bool) -> String {
        cx(&[
            if popover { POPOVER } else { STATE },
            if popover { Corner::of(&self.look).popover() } else { "" },
            if stateless_close { SHUT } else { "" },
        ])
    }

    pub fn class(&self, popover: bool, stateless_close: bool) -> String {
        let tone = self.look.tone();
        let paint = match self.look.variant {
            Some(Variant::Gradient) => format!("{LIFT} {}", still(tone.gradient)),
            Some(Variant::Soft) => format!("{PLAIN} bg-[image:linear-gradient(var(--ts-soft),var(--ts-soft))] {}", soft(self.color())),
            _ if self.solid() => format!("{LIFT} {}", still(tone.solid)),
            _ => PLAIN.to_string(),
        };
        let corner = self.look.radius.map_or("rounded-[.875rem]", Radius::class);
        self.look.finish(&cx(&[TOAST, corner, &paint, &self.placed(popover, stateless_close)]))
    }

    pub fn kind(&self) -> String {
        let word = ["tip", "important", "caution", "discovery", "ai", "busy"].into_iter().find(|word| self.look.has(word));
        word.unwrap_or(match self.color() {
            _ if self.look.has("plain") => "say",
            Color::Success | Color::Emerald | Color::Green | Color::Teal | Color::Lime => "good",
            Color::Warning | Color::Amber | Color::Yellow | Color::Orange => "warn",
            Color::Danger | Color::Red | Color::Rose => "bad",
            Color::Primary => "tip",
            _ => "neutral",
        })
        .into()
    }

    pub fn role(&self) -> &'static str {
        if urgent(self.color()) || self.look.has("caution") {
            "alert"
        } else {
            "status"
        }
    }

    pub fn icon_now(&mut self) -> Option<Visual> {
        if self.look.has("plain") {
            return None;
        }
        let hue = crate::kit::many_css::hue(self.color());
        let ink = match self.color() {
            Color::Default => "var(--ts-on)".into(),
            _ if !self.solid() => "var(--ts-on)".into(),
            _ if self.look.tone().solid.contains("text-white") => fill(hue, false).0,
            _ => inks(hue, true).mark,
        };
        let draw = glyph(&self.kind()).unwrap_or_default();
        let draw = draw
            .replace("class=\"ot-ts-bg\"", "fill=\"currentColor\"")
            .replace("class=\"ot-ts-star\"", &format!("fill=\"{ink}\""))
            .replace("class=\"ot-ts-ink\"", &format!("fill=\"none\" stroke=\"{ink}\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-dasharray=\"13 26\""));
        Some(self.icon.take().unwrap_or_else(|| Visual::Svg(format!("<svg viewBox=\"0 0 20 20\" aria-hidden=\"true\">{draw}</svg>"))))
    }

    pub fn icon_classes(&self) -> String {
        let own = if self.icon.is_some() { "[&_svg]:size-[1.125rem]" } else { "[&_svg]:size-5" };
        let paint = match (self.solid(), self.color()) {
            (true, Color::Default) => "[--ts-on:#1c1917] dark:[--ts-on:#fff]",
            (true, _) => "",
            (_, color) => mark(color),
        };
        crate::tw(&cx(&[MARK, own, paint]), self.icon_class.as_deref())
    }

    pub fn title_classes(&self) -> String {
        crate::tw("font-[550] tracking-[-.008em] text-pretty", self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        let paint = match (self.solid(), self.look.variant) {
            (true, _) => "opacity-[.94]",
            (_, Some(Variant::Soft)) => "text-stone-700 dark:text-stone-300",
            _ => "text-stone-600 dark:text-stone-400",
        };
        crate::tw(&cx(&["text-pretty", paint]), self.text_class.as_deref())
    }

    pub fn close_classes(&self, card: &str) -> String {
        crate::tw(if card == "__toast" { CLOSE } else { "ot-ts-x" }, self.close_class.as_deref())
    }

    fn speech(&self) -> Speech {
        Speech { lang: self.lang.clone(), own: self.words.clone().unwrap_or_default() }
    }

    pub fn close_word(&self) -> String {
        self.speech().say(Word::Close)
    }

    pub fn time_ms(&self) -> u32 {
        self.time.map_or(0, |time| time.get().clamp(0.0, f64::from(u32::MAX)) as u32)
    }

    fn note(&mut self) -> ToastNote {
        let icon = self.icon.take().map(|icon| match icon {
            Visual::Svg(text) | Visual::Text(text) => text,
        });
        ToastNote {
            kind: self.kind(),
            title: self.title.take().unwrap_or_default(),
            text: self.text.take().unwrap_or_default(),
            color: self.tint.take().unwrap_or_else(|| if self.look.color.is_some() && self.color() != Color::Default { self.color().name().into() } else { String::new() }),
            icon: icon.unwrap_or_default(),
            badge: self.badge.take().unwrap_or_default(),
            from: self.from.take().unwrap_or_default(),
            stamp: self.stamp.take().unwrap_or_default(),
            avatar: self.avatar.take().unwrap_or_default(),
            image: self.image.take().unwrap_or_default(),
            amount: self.amount.take().unwrap_or_default(),
            date: self.date.take().unwrap_or_default(),
            progress: self.progress.map(|progress| progress.get().clamp(0.0, 100.0)),
            steps: self.steps.map(|ToastSteps(at, all)| (at.min(all), all)),
            files: self.files.take().unwrap_or_default().0,
            rows: self.rows.take().unwrap_or_default().0.to_vec(),
            time: (self.time_ms() > 0).then(|| self.time_ms()),
            count: 1,
            ..ToastNote::default()
        }
    }

    pub fn draw(&mut self, popover: bool, stateless_close: bool, close: N) -> Part<N> {
        let (role, placed) = (self.role(), self.placed(popover, stateless_close));
        let note = self.note();
        let mut look = words_of(&self.look);
        if let Some(more) = self.looks.take() {
            look = format!("{look} {more}");
        }
        let speech = self.speech();
        let classes = Classes {
            card: Some(self.look.finish(&cx(&["ot-ts-lone pointer-events-auto", SHADE, &placed]))),
            title: self.title_class.take(),
            text: self.text_class.take(),
            icon: self.icon_class.take(),
            badge: self.badge_class.take(),
            ..Classes::default()
        };
        let clock = clock_of(&self.look);
        let face = Face { speech: &speech, look: look.trim().into(), clock, classes: &classes, closable: false, seat: None, laps: 0, copied: false };
        let own = Own { actions: self.action.take().into_iter().collect(), kids: std::mem::take(&mut self.kids), close: (!self.look.has("noclose")).then_some(close), ..Own::default() };
        let mut want: BTreeSet<&str> = clock.into_iter().collect();
        let hues = paints(&[&note], &look, &mut want);
        let timed = note.time.filter(|_| clock.is_some());
        let length = timed.map(|time| format!(".ot-ts-lone[data-time=\"{time}\"]{{--ts-time:{time}ms}}")).unwrap_or_default();
        let mut root = card(&note, &face, own).set("role", role).put("id", self.look.id.take()).put("data-time", timed.map(|time| time.to_string()));
        root.main = true;
        root.add(part("style", "").add(Kid::Text(sheet(&want, &hues, &length))))
    }
}

impl<N> Toaster<N> {
    pub fn region(&self) -> String {
        let place = if self.look.has("inline") { "relative mx-auto" } else { Corner::of(&self.look).region() };
        self.look.finish(&cx(&[
            "pointer-events-none z-[100] flex w-full max-w-full flex-col gap-3 p-4 sm:max-w-[25.25rem] sm:p-6 empty:hidden",
            if self.look.has("inline") { "" } else { "fixed" },
            place,
        ]))
    }
}

fn mark(color: Color) -> &'static str {
    match crate::kit::many_css::hue(color) {
        "slate" => "text-slate-600 dark:text-slate-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "gray" => "text-gray-600 dark:text-gray-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "zinc" => "text-zinc-600 dark:text-zinc-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "neutral" => "text-neutral-600 dark:text-neutral-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "stone" => "text-stone-600 dark:text-stone-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "red" => "text-red-600 dark:text-red-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "orange" => "text-orange-600 dark:text-orange-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "amber" => "text-amber-600 dark:text-amber-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "yellow" => "text-yellow-700 dark:text-yellow-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "lime" => "text-lime-700 dark:text-lime-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "green" => "text-green-600 dark:text-green-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "emerald" => "text-emerald-600 dark:text-emerald-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "teal" => "text-teal-600 dark:text-teal-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "cyan" => "text-cyan-600 dark:text-cyan-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "sky" => "text-sky-600 dark:text-sky-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "blue" => "text-blue-600 dark:text-blue-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "indigo" => "text-indigo-600 dark:text-indigo-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "violet" => "text-violet-600 dark:text-violet-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "purple" => "text-purple-600 dark:text-purple-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "fuchsia" => "text-fuchsia-600 dark:text-fuchsia-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "pink" => "text-pink-600 dark:text-pink-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        "rose" => "text-rose-600 dark:text-rose-400 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
        _ => "text-stone-800 dark:text-stone-200 [--ts-on:#fff] dark:[--ts-on:#1c1917]",
    }
}

fn soft(color: Color) -> &'static str {
    match crate::kit::many_css::hue(color) {
        "slate" => "[--ts-soft:rgb(100_116_139/.12)]",
        "gray" => "[--ts-soft:rgb(107_114_128/.12)]",
        "zinc" => "[--ts-soft:rgb(113_113_122/.12)]",
        "neutral" => "[--ts-soft:rgb(115_115_115/.12)]",
        "stone" => "[--ts-soft:rgb(120_113_108/.12)]",
        "red" => "[--ts-soft:rgb(239_68_68/.1)] dark:[--ts-soft:rgb(248_113_113/.14)]",
        "orange" => "[--ts-soft:rgb(249_115_22/.1)] dark:[--ts-soft:rgb(251_146_60/.14)]",
        "amber" => "[--ts-soft:rgb(245_158_11/.13)] dark:[--ts-soft:rgb(251_191_36/.13)]",
        "yellow" => "[--ts-soft:rgb(234_179_8/.14)] dark:[--ts-soft:rgb(250_204_21/.12)]",
        "lime" => "[--ts-soft:rgb(132_204_22/.14)] dark:[--ts-soft:rgb(163_230_53/.12)]",
        "green" => "[--ts-soft:rgb(34_197_94/.11)] dark:[--ts-soft:rgb(74_222_128/.12)]",
        "emerald" => "[--ts-soft:rgb(16_185_129/.11)] dark:[--ts-soft:rgb(52_211_153/.12)]",
        "teal" => "[--ts-soft:rgb(20_184_166/.11)] dark:[--ts-soft:rgb(45_212_191/.12)]",
        "cyan" => "[--ts-soft:rgb(6_182_212/.11)] dark:[--ts-soft:rgb(34_211_238/.12)]",
        "sky" => "[--ts-soft:rgb(14_165_233/.11)] dark:[--ts-soft:rgb(56_189_248/.13)]",
        "blue" => "[--ts-soft:rgb(59_130_246/.1)] dark:[--ts-soft:rgb(96_165_250/.15)]",
        "indigo" => "[--ts-soft:rgb(99_102_241/.1)] dark:[--ts-soft:rgb(129_140_248/.16)]",
        "violet" => "[--ts-soft:rgb(139_92_246/.1)] dark:[--ts-soft:rgb(167_139_250/.16)]",
        "purple" => "[--ts-soft:rgb(168_85_247/.1)] dark:[--ts-soft:rgb(192_132_252/.16)]",
        "fuchsia" => "[--ts-soft:rgb(217_70_239/.1)] dark:[--ts-soft:rgb(232_121_249/.15)]",
        "pink" => "[--ts-soft:rgb(236_72_153/.1)] dark:[--ts-soft:rgb(244_114_182/.15)]",
        "rose" => "[--ts-soft:rgb(244_63_94/.1)] dark:[--ts-soft:rgb(251_113_133/.14)]",
        _ => "[--ts-soft:rgb(28_25_23/.05)] dark:[--ts-soft:rgb(255_255_255/.07)]",
    }
}

pub fn feel(kind: &str) -> (&'static [u32], &'static [(u32, f64)]) {
    match kind {
        "good" | "success" => (&[14, 60, 22], &[(0, 660.0), (90, 990.0)]),
        "bad" | "danger" | "error" => (&[30, 50, 30, 50, 30], &[(0, 330.0), (110, 247.0)]),
        "warn" | "warning" | "caution" => (&[28, 60, 28], &[(0, 440.0), (120, 440.0)]),
        "busy" => (&[], &[]),
        _ => (&[12], &[(0, 740.0)]),
    }
}

#[macro_export]
macro_rules! toast {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_toast!($o $p $a $b $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start toast Toast; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start toast Toast; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_toast {
    ([] $p:ident $a:tt $b:tt $all:tt) => { $crate::__toast_wake!($all __toast $p $a $b) };
    ([time $($o:tt)*] $($n:tt)*) => { $crate::__weigh_toast!([$($o)*] $($n)*) };
    ([($(top)? $(bottom)? $(left)? $(right)? $(center)? $(plain)?
        $(solid)? $(soft)? $(gradient)? $(raised)? $(shadow)? $(glow)?
        $(md)? $(square)? $(sharp)? $(rounded)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_toast!([$($o)*] $($n)*) };
    ([$($o:tt)+] $p:ident $a:tt $b:tt $all:tt) => { $crate::__toast_wake!($all __toast_drawn $p $a $b) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toast_wake {
    ([time $($o:tt)*] $card:ident $p:ident $a:tt []) => {{
        let __own = state($p.trigger.is_none());
        $crate::__toast_show!($card $p $a [__own])
    }};
    ([$one:tt $($o:tt)*] $($n:tt)*) => { $crate::__toast_wake!([$($o)*] $($n)*) };
    ([] $card:ident $p:ident $a:tt $b:tt) => { $crate::__toast_show!($card $p $a $b) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toast_show {
    ($card:ident $p:ident [$($a:tt)*] [$o:expr]) => {{
        let __open = $o;
        let __ms = $p.time_ms();
        let __rests = state(false);
        let __left = keep((0.0, 0.0));
        effect_with_cleanup((__open.get(), __ms, __rests.get()), move || {
            let __now = ::otttter::functions::time::now();
            let __lives = __open.get() && __ms > 0;
            let __more = match __left.get().0 {
                _ if !__open.get() => 0.0,
                __more if __more > 0.0 => __more,
                _ => f64::from(__ms),
            };
            __left.set((__more, __now));
            let __waiting = (__lives && !__rests.get()).then(|| timer::after(__more.max(400.0) as u32, move || __open.set(false)));
            move || {
                if let ::core::option::Option::Some(waiting) = __waiting {
                    waiting.stop();
                    let (__more, __since) = __left.get();
                    __left.set(((__more - (::otttter::functions::time::now() - __since)).max(1.0), __since));
                }
            }
        });
        effect_with_cleanup((), move || {
            let __eyes = ::otttter::functions::visibility::watch(move |away| __rests.set(away));
            move || __eyes.stop()
        });
        let __trigger = $p.trigger.take().map(|node| $crate::__arm!(node; onclick: move || __open.set(true), aria-expanded: __open.get().to_string(),));
        let __x = button![class: $p.close_classes(stringify!($card)), "type": "button", aria-label: $p.close_word(), onclick: move || __open.set(false), markup($crate::icons::x().to_string())];
        let __card = $crate::$card!($p false false [hidden: !__open.get(), aria-live: "polite", data-rest: __rests.get().to_string(), onpointerenter: move || __rests.set(true), onpointerleave: move || __rests.set(false), onfocusin: move || __rests.set(true), onfocusout: move || __rests.set(false), $($a)*] __x);
        Node::Fragment(::std::vec![__trigger.unwrap_or(Node::Fragment(::std::vec::Vec::new())), __card])
    }};
    ($card:ident $p:ident [$($a:tt)*] []) => {
        match $p.trigger.take() {
            ::core::option::Option::Some(__node) => {
                let __uid = uid();
                let __id = $p.look.id_with("toast", &__uid);
                let __trigger = $crate::__arm!(__node; "popovertarget": __id.clone(), "popovertargetaction": "show",);
                let __x = button![class: $p.close_classes(stringify!($card)), "type": "button", aria-label: $p.close_word(), "popovertarget": __id.clone(), "popovertargetaction": "hide", markup($crate::icons::x().to_string())];
                $p.look.id = ::core::option::Option::Some(__id);
                let __card = $crate::$card!($p true false [popover: "manual", $($a)*] __x);
                Node::Fragment(::std::vec![__trigger, __card])
            }
            ::core::option::Option::None => {
                let __x = label![class: $p.close_classes(stringify!($card)), title: $p.close_word(),
                    input![class: $crate::kit::feedback::CLOSE_BOX, "type": "checkbox", data-close: "", aria-label: $p.close_word()],
                    markup($crate::icons::x().to_string()),
                ];
                $crate::$card!($p false true [$($a)*] __x)
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toast {
    ($p:ident $popover:tt $box:tt [$($a:tt)*] $close:expr) => {{
        let __icon_class = $p.icon_classes();
        let __class = $p.class($popover, $box);
        let __icon = $crate::__icon!($p.icon_now(), __icon_class);
        let __kids = ::std::mem::take(&mut $p.kids);
        div![class: __class, role: $p.role(), id: $p.look.id.take(), $($a)*
            __icon,
            div![class: "min-w-0 flex-1",
                $p.title.take().map(|title| p![class: $p.title_classes(), title]),
                $p.text.take().map(|text| p![class: $p.text_classes(), text]),
                __kids,
                $p.action.take().map(|action| div![class: "mt-2.5 flex flex-wrap gap-2", action]),
            ],
            $close,
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toast_drawn {
    ($p:ident $popover:tt $box:tt $a:tt $close:expr) => {{
        let (mut __own, _) = $crate::__pk_split!($a, ["-"]);
        $crate::kit::badge::build(
            $p.draw($popover, $box, $close),
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toast_wire {
    () => {
        $crate::kit::toast::queue::Wire {
            read: |__key, __seen| ::otttter::functions::__private::read(__key, __seen).map(|__held| (__held.version, __held.others, __held.text)),
            write: |__key, __text| ::otttter::functions::__private::write(__key, __text, ::core::option::Option::None),
            hear: |__key, __run| {
                let __watch = ::otttter::functions::__private::open(__key, move || __run());
                ::std::rc::Rc::new(move |__stop| {
                    if __stop {
                        __watch.stop();
                    }
                    __watch.active()
                })
            },
            now: ::otttter::functions::time::now,
        }
    };
}

#[macro_export]
macro_rules! toasts {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::kit::toast::queue::open($p.queue.unwrap_or_default(), $crate::__toast_wire!()) };
    () => { $crate::__go!(@start toasts ToastCalls;) };
    ($queue:expr) => { $crate::__go!(@start toasts ToastCalls; queue: $queue) };
}
