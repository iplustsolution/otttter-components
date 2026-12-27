pub mod draw;
pub mod middle;
pub mod shape;

use super::pace::paint::{named, short, Dye, PaceZones};
use super::pace::read::{percent, PaceParts, Phase, Scale};
use super::sect::Run;
use super::stat::meter::Amount;
use super::{part, Part};
use crate::kit::{cx, MUTED};
use crate::{Color, Num, Radius, Size, Strs, Variant, Visual};
use shape::{breadth, fit, Dial, Row};

pub const FORMS: [&str; 8] = ["pie", "liquid", "sphere", "thermo", "compass", "sound", "square", "squircle"];
pub const SKINS: [&str; 8] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"];
pub const MOVES: [&str; 6] = ["spin", "comet", "orbit", "pulse", "radar", "chase"];
pub const STATES: [(&str, Phase); 5] = [("failed", Phase::Fail), ("paused", Phase::Pause), ("waiting", Phase::Wait), ("done", Phase::Done), ("busy", Phase::Busy)];

props! {
    Gauge [
        "thick", "thin", "bare",
        "half", "speedometer", "needle", "bars", "score", "battery",
        "pie", "liquid", "sphere", "thermo", "compass", "sound", "square", "squircle",
        "flat", "reverse", "bands", "numbers", "ends", "legend", "beside", "over", "striped",
        "waiting", "paused", "failed", "done", "busy",
        "live", "grow", "finish", "confetti", "hold", "rise", "still", "controls",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"
    ] {
        value: Num,
        max: Num,
        min: Num,
        label: String,
        text: String,
        above: String,
        caption: String,
        text_class: String,
        arc_class: String,
        track_class: String,
        label_class: String,
        middle_class: String,
        caption_class: String,
        needle_class: String,
        dial_class: String,
        dye: Dye,
        colors: Strs,
        done_color: String,
        zones: PaceZones,
        state: String,
        busy: bool,
        motion: String,
        target: Num,
        target_text: String,
        before: Num,
        buffer: Num,
        unit: String,
        currency: String,
        locale: String,
        decimals: Num,
        show: String,
        trend: Amount,
        icon: Visual,
        glide: Num,
        curve: String,
        arc: Num,
        gap: String,
        start: Num,
        stroke: Num,
        segments: Num,
        dots: Num,
        ticks: Num,
        petals: Num,
        space: Num,
        rings: GaugeRings,
        parts: PaceParts,
        rest: String,
        needle: String,
        time: Num,
        until: String,
        left: f64,
        turned: f64,
        running: bool,
        round: i64,
        onend: Run,
        ondone: Run,
        waiting_text: String,
        paused_text: String,
        failed_text: String,
        done_text: String,
        left_text: String,
        of_text: String,
        start_text: String,
        pause_text: String,
        reset_text: String,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GaugeRing {
    pub name: String,
    pub value: f64,
    pub dye: Option<Dye>,
    pub icon: Option<Visual>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GaugeRings(pub Vec<GaugeRing>);

impl<A: Into<String>, B: Into<Num>> From<(A, B)> for GaugeRing {
    fn from((name, value): (A, B)) -> GaugeRing {
        GaugeRing { name: name.into(), value: value.into().get(), dye: None, icon: None }
    }
}

impl<A: Into<String>, B: Into<Num>, C: AsRef<str>> From<(A, B, C)> for GaugeRing {
    fn from((name, value, color): (A, B, C)) -> GaugeRing {
        let color = color.as_ref().trim();
        GaugeRing { dye: (!color.is_empty()).then(|| Dye::read(color)).flatten(), ..GaugeRing::from((name, value)) }
    }
}

impl<A: Into<String>, B: Into<Num>, C: AsRef<str>, D: Into<Visual>> From<(A, B, C, D)> for GaugeRing {
    fn from((name, value, color, icon): (A, B, C, D)) -> GaugeRing {
        GaugeRing { icon: Some(icon.into()), ..GaugeRing::from((name, value, color)) }
    }
}

impl<T: Into<GaugeRing>, const N: usize> From<[T; N]> for GaugeRings {
    fn from(items: [T; N]) -> GaugeRings {
        GaugeRings(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<GaugeRing>> From<Vec<T>> for GaugeRings {
    fn from(items: Vec<T>) -> GaugeRings {
        GaugeRings(items.into_iter().map(Into::into).collect())
    }
}

const SIZES: [&str; 5] = ["size-12", "size-16", "size-24", "size-32", "size-40"];
pub const PIXELS: [f64; 5] = [48.0, 64.0, 96.0, 128.0, 160.0];
const TEXTS: [(f64, &str); 16] = [
    (27.0, "text-[length:27cqi]"),
    (26.0, "text-[length:26cqi]"),
    (25.0, "text-[length:25cqi]"),
    (24.0, "text-[length:24cqi]"),
    (23.0, "text-[length:23cqi]"),
    (22.0, "text-[length:22cqi]"),
    (21.0, "text-[length:21cqi]"),
    (20.0, "text-[length:20cqi]"),
    (19.0, "text-[length:19cqi]"),
    (18.0, "text-[length:18cqi]"),
    (17.0, "text-[length:17cqi]"),
    (16.0, "text-[length:16cqi]"),
    (15.0, "text-[length:15cqi]"),
    (14.0, "text-[length:14cqi]"),
    (12.0, "text-[length:12cqi]"),
    (10.0, "text-[length:10cqi]"),
];
const LABELS: [&str; 5] = ["hidden", "hidden", "text-[0.6875rem]", "text-xs", "text-sm"];
const TRACK: &str = "stroke-stone-900/[0.09] dark:stroke-white/[0.13] forced-colors:stroke-[CanvasText] forced-colors:[stroke-width:1.2px]";
const GLIDE: &str = "transition-[stroke-dasharray,stroke-dashoffset,stroke,opacity] duration-[900ms] ease-[cubic-bezier(.16,1,.3,1)] motion-reduce:transition-none forced-colors:stroke-[Highlight]";

fn measured(one: &str) -> Option<f64> {
    let size = one.strip_prefix("size-").or_else(|| one.strip_prefix("w-"))?;
    let number = |size: &str| size.parse::<f64>().ok();
    let wide = match size.strip_prefix('[').and_then(|size| size.strip_suffix(']')) {
        Some(own) => own.strip_suffix("px").and_then(number).or_else(|| own.strip_suffix("rem").and_then(number).map(|size| size * 16.0))?,
        None => number(size)? * 4.0,
    };
    (16.0..=2000.0).contains(&wide).then_some(wide)
}

pub fn turn(from: f64, to: f64) -> f64 {
    from + (to - from + 540.0).rem_euclid(360.0) - 180.0
}

impl<N> Gauge<N> {
    pub fn scale(&self) -> Scale {
        match (self.look.has("compass"), self.max) {
            (true, None) => Scale { low: 0.0, high: 360.0 },
            _ => Scale::new(self.min, self.max),
        }
    }

    pub fn known(&self) -> Option<f64> {
        self.value.map(Num::get).filter(|value| value.is_finite())
    }

    pub fn percent(&self) -> f64 {
        self.known().map_or(0.0, |value| self.scale().share(value))
    }

    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn form(&self) -> &'static str {
        if self.rings.is_some() {
            return "rings";
        }
        if self.parts.is_some() {
            return "parts";
        }
        FORMS.into_iter().find(|form| self.has(form)).unwrap_or("ring")
    }

    fn closes(&self) -> bool {
        self.has("finish") || self.has("confetti") || self.ondone.is_some()
    }

    pub fn timed(&self) -> bool {
        self.time.is_some() || self.left.is_some() || self.until.is_some()
    }

    fn asked(&self) -> Option<Phase> {
        self.state.as_deref().and_then(Phase::named).or_else(|| STATES.iter().find(|(word, _)| self.has(word)).map(|(_, phase)| *phase))
    }

    pub fn phase(&self) -> Phase {
        let asked = self.asked();
        if let Some(phase) = asked.filter(|phase| *phase != Phase::Run) {
            return phase;
        }
        if self.busy == Some(true) {
            return Phase::Busy;
        }
        if self.timed() || self.rings.is_some() || self.parts.is_some() {
            return if self.closes() && self.left.is_some_and(|left| left <= 0.0) { Phase::Done } else { Phase::Run };
        }
        match self.known() {
            None => Phase::Busy,
            Some(value) if asked.is_none() && self.closes() && self.scale().free(value) >= 100.0 => Phase::Done,
            Some(_) => Phase::Run,
        }
    }

    pub fn finished(&self) -> bool {
        self.phase() == Phase::Done
    }

    fn light(&self) -> bool {
        let old_words = self.look.words.iter().all(|word| matches!(*word, "thick" | "thin" | "bare"));
        let plain_look = matches!(self.look.variant, None | Some(Variant::Solid)) && self.look.radius != Some(Radius::None);
        let numbers = [&self.min, &self.target, &self.before, &self.buffer, &self.decimals, &self.glide, &self.arc, &self.start, &self.stroke, &self.segments, &self.dots, &self.ticks, &self.petals, &self.space, &self.time];
        let words = [&self.above, &self.caption, &self.middle_class, &self.caption_class, &self.needle_class, &self.dial_class, &self.done_color, &self.state, &self.motion, &self.target_text, &self.unit, &self.currency, &self.locale, &self.show, &self.curve, &self.gap, &self.rest, &self.needle, &self.until];
        let sets = self.colors.is_some() || self.zones.is_some() || self.rings.is_some() || self.parts.is_some();
        let rest = self.dye.is_some() || self.busy.is_some() || self.trend.is_some() || self.icon.is_some() || self.onend.is_some() || self.ondone.is_some();
        self.known().is_some() && old_words && plain_look && numbers.iter().all(|one| one.is_none()) && words.iter().all(|one| one.is_none()) && !sets && !rest && self.kids.is_empty()
    }

    pub fn wide(&self) -> f64 {
        if self.has("thick") {
            14.0
        } else if self.has("thin") {
            5.0
        } else {
            9.0
        }
    }

    pub fn name(&self) -> String {
        self.label.clone().filter(|label| !label.trim().is_empty()).or_else(|| self.above.clone()).unwrap_or_else(|| "Progress".into())
    }

    pub fn role(&self, told: Part<N>, busy: bool, said: String) -> Part<N> {
        if self.time.is_some() && !busy {
            return told.set("role", "timer").set("aria-label", format!("{}, {said}", self.name()));
        }
        let scale = self.scale();
        let measures = !matches!(self.form(), "ring" | "square" | "squircle" | "pie") || self.has("speedometer") || self.has("needle") || self.has("score") || self.needle.is_some() || self.zones.is_some() || self.min.is_some();
        let told = told.set("role", if measures && !busy { "meter" } else { "progressbar" }).set("aria-label", self.name()).set("aria-valuemin", crate::kit::number(scale.low)).set("aria-valuemax", crate::kit::number(scale.high));
        if busy {
            return told.set("aria-busy", "true");
        }
        let value = self.known().unwrap_or(scale.low);
        let value = if self.finished() { scale.high.max(value) } else { value };
        let top = if self.has("over") { value.max(scale.high) } else { scale.high };
        told.set("aria-valuenow", crate::kit::number(value.clamp(scale.low.min(top), top))).set("aria-valuetext", said)
    }

    fn plain(&self) -> Part<N> {
        let look = &self.look;
        let share = self.percent();
        let shown = percent(share, &Default::default());
        let dial = Dial { start: 0.0, sweep: 360.0, wide: self.wide(), edge: 1.0, round: true };
        let hue = named(look.color_or(Color::Primary));
        let whole = 2.0 * std::f64::consts::PI * dial.radius();
        let shut = dial.cap() / 360.0 * whole * ((100.0 - share) * 1.6).clamp(0.0, 1.0);
        let run = (whole * share / 100.0 - 2.0 * shut).max(0.01);
        let circle = |class: String| part("circle", class).set("cx", "50").set("cy", "50").set("r", short(dial.radius())).set("fill", "none").set("stroke-width", short(dial.wide));
        let art = part("svg", "absolute inset-0 size-full -rotate-90 overflow-visible [print-color-adjust:exact]")
            .set("viewBox", "0 0 100 100")
            .set("aria-hidden", "true")
            .add(circle(crate::tw(TRACK, self.track_class.as_deref())))
            .add(
                circle(crate::tw(&cx(&[hue.stroke, GLIDE]), self.arc_class.as_deref()))
                    .set("stroke-linecap", "round")
                    .set("stroke-dasharray", format!("{} {}", short(run), short(whole)))
                    .set("stroke-dashoffset", short(-shut))
                    .set("opacity", if share > 0.0 { "1" } else { "0" }),
            );
        let small = LABELS[self.place()];
        let label = self.label.clone().filter(|label| !label.trim().is_empty() && small != "hidden");
        let wide = self.text.as_deref().map_or_else(|| breadth(shown.trim_end_matches('%')) + 0.5, breadth);
        let mut rows = vec![Row { wide, scale: 1.0, least: 0.0, tall: 1.0 }];
        if let Some(label) = &label {
            let least = [0.0, 0.0, 11.0, 12.0, 14.0][self.place()] / self.pixels() * 100.0;
            rows.push(Row { wide: breadth(label).min(4.4), scale: 0.0, least, tall: 1.5 });
        }
        let size = fit(&rows, dial.inner() - 4.5, None, if label.is_some() { 25.0 } else { 27.0 });
        let size = TEXTS.iter().find(|(step, _)| *step <= size).map_or("text-[length:10cqi]", |(_, class)| class);
        let middle = (!self.has("bare")).then(|| {
            let number = part("span", crate::tw(&cx(&["whitespace-nowrap font-semibold leading-none tabular-nums tracking-tight text-stone-900 dark:text-white", size]), self.text_class.as_deref()));
            let number = match &self.text {
                Some(text) => number.say(text.clone()),
                None => number.say(shown.trim_end_matches('%')).add(part("span", "ms-[.06em] text-[length:.58em] font-medium opacity-60").say("%")),
            };
            part("span", "relative flex max-w-[78%] flex-col items-center justify-center text-center leading-none").add(number).all(label.map(|label| part("span", crate::tw(&cx(&["mt-[.35em] max-w-full truncate font-medium leading-[1.15]", MUTED, small]), self.label_class.as_deref())).say(label)))
        });
        let mut root = part("div", look.finish(&cx(&["relative inline-grid shrink-0 place-items-center [container-type:inline-size]", look.pick(SIZES)]))).put("id", look.id.clone());
        root.main = true;
        self.role(root, false, self.text.clone().unwrap_or(shown)).add(art).all(middle)
    }

    pub fn step(&self) -> usize {
        match self.look.size {
            Size::Xs => 0,
            Size::Sm => 1,
            Size::Md => 2,
            Size::Lg => 3,
            Size::Xl => 4,
        }
    }

    fn asked_wide(&self) -> Option<f64> {
        self.look.class.as_deref()?.split_whitespace().filter_map(measured).next_back()
    }

    pub fn pixels(&self) -> f64 {
        self.asked_wide().unwrap_or(PIXELS[self.step()])
    }

    pub fn moved_wide(&mut self) -> Option<f64> {
        let wide = self.asked_wide()?;
        let rest = self.look.class.as_deref().unwrap_or_default().split_whitespace().filter(|one| measured(one).is_none()).collect::<Vec<_>>().join(" ");
        self.look.class = Some(rest);
        Some(wide)
    }

    pub fn place(&self) -> usize {
        let wide = self.pixels();
        PIXELS.iter().rposition(|size| *size <= wide + 0.5).unwrap_or(0)
    }

    pub fn draw(mut self) -> Vec<Part<N>> {
        vec![if self.light() { self.plain() } else { self.drawn() }]
    }
}

#[macro_export]
macro_rules! gauge {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        $p.value = ::core::option::Option::Some(::core::convert::Into::<$crate::Num>::into($b.get()));
        $crate::__weigh_ring!($o light $p $a)
    }};
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__weigh_ring!($o light $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start gauge Gauge; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_ring {
    ([] light $p:ident $a:tt) => { $crate::__shine_draw!($p.draw(), $a) };
    ([] told $p:ident $a:tt) => {{
        let __bell = $p.onend.clone();
        $crate::__glint_live!($p.draw(), $a, move |_: &$crate::kit::tick::Act| if let ::core::option::Option::Some(__bell) = &__bell { __bell() })
    }};
    ([] run $p:ident $a:tt) => {{
        let __run = state($p.look.has("live"));
        let __turn = state(0i64);
        let __over = state(false);
        $p.running = ::core::option::Option::Some(__run.get());
        $p.round = ::core::option::Option::Some(__turn.get());
        if __over.get() {
            $p.state = ::core::option::Option::Some("done".into());
        }
        let __bell = $p.onend.clone();
        $crate::__glint_live!($p.draw(), $a, move |__act: &$crate::kit::tick::Act| if let $crate::kit::tick::Act::Down(__name) = __act {
            match __name.as_str() {
                "start" => __run.set(true),
                "pause" => __run.set(false),
                "end" => {
                    __run.set(false);
                    __over.set(true);
                    if let ::core::option::Option::Some(__bell) = &__bell { __bell() }
                }
                _ => {
                    __run.set(false);
                    __over.set(false);
                    __turn.set(__turn.get() + 1);
                }
            }
        })
    }};
    ([until $($o:tt)*] $k:ident $p:ident $a:tt) => {{
        let __now = now();
        let __zone = ::core::option::Option::Some("sv-SE");
        let __left = $crate::kit::badge::count::until($p.until.as_deref().unwrap_or_default(), __now, &format::date(__now, format::Style::Short, __zone), &format::time(__now, format::Style::Medium, __zone)).max(0) as f64;
        let __all = keep(__left.max(1.0));
        $p.left = ::core::option::Option::Some(__left);
        $p.max = $p.max.or(::core::option::Option::Some($crate::Num(__all.get().max(__left))));
        let __late = __left <= 0.0;
        let __bell = $p.onend.clone();
        effect(__late, move || if let (true, ::core::option::Option::Some(__bell)) = (__late, __bell) { __bell() });
        $crate::__weigh_ring!([$($o)*] $k $p $a)
    }};
    ([(compass) $($o:tt)*] $k:ident $p:ident $a:tt) => {{
        let __way = $p.known().unwrap_or(0.0);
        let __last = keep(__way);
        let __next = $crate::kit::ring::turn(__last.get(), __way);
        if __next != __last.get() {
            __last.set(__next);
        }
        $p.turned = ::core::option::Option::Some(__next);
        $crate::__weigh_ring!([$($o)*] $k $p $a)
    }};
    ([(controls) $($o:tt)*] $k:ident $p:ident $a:tt) => { $crate::__weigh_ring!([$($o)*] run $p $a) };
    ([ondone $($o:tt)*] $k:ident $p:ident $a:tt) => {{
        let __full = $p.finished();
        let __before = keep(__full);
        let __bell = $p.ondone.clone();
        effect(__full, move || {
            if let (true, false, ::core::option::Option::Some(__bell)) = (__full, __before.get(), __bell) {
                __bell();
            }
            __before.set(__full);
        });
        $crate::__weigh_ring!([$($o)*] $k $p $a)
    }};
    ([onend $($o:tt)*] light $p:ident $a:tt) => { $crate::__weigh_ring!([$($o)*] told $p $a) };
    ([$x:tt $($o:tt)*] $k:ident $p:ident $a:tt) => { $crate::__weigh_ring!([$($o)*] $k $p $a) };
}
