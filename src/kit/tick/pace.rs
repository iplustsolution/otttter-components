pub mod draw;
pub mod paint;
pub mod read;

use super::sect::Run;
use super::stat::meter::Amount;
use super::{part, Part};
use crate::kit::{cx, MUTED};
use crate::{Color, Num, Radius, Strs, Variant, Visual};
use paint::{named, Dye, PaceZones};
use read::{PaceMarks, PaceParts, PaceStages, Phase, Scale};

pub const SHAPES: [&str; 5] = ["tube", "liquid", "wavy", "slanted", "hatch"];
pub const SKINS: [&str; 8] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"];
pub const PLACES: [&str; 3] = ["inside", "beside", "below"];
pub const MOVES: [&str; 9] = ["duo", "slide", "comet", "pulse", "breathe", "dots", "scan", "zebra", "wave"];
pub const STATES: [(&str, Phase); 6] = [("failed", Phase::Fail), ("paused", Phase::Pause), ("waiting", Phase::Wait), ("done", Phase::Done), ("busy", Phase::Busy), ("indeterminate", Phase::Busy)];

props! {
    Progressbar [
        "show", "striped", "animated", "indeterminate",
        "waiting", "paused", "failed", "done", "busy",
        "inside", "bubble", "beside", "below",
        "tube", "liquid", "wavy", "slanted", "hatch", "pixels", "battery", "signal",
        "vertical", "reverse", "top", "scroll", "card", "poll", "over", "bands", "shift",
        "live", "grow", "finish", "confetti", "optimistic", "eta", "hold", "rise", "still",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"
    ] {
        value: Num,
        max: Num,
        min: Num,
        from: Num,
        label: String,
        text: String,
        track_class: String,
        bar_class: String,
        label_class: String,
        value_class: String,
        head_class: String,
        foot_class: String,
        rail_class: String,
        dye: Dye,
        colors: Strs,
        done_color: String,
        zones: PaceZones,
        state: String,
        busy: bool,
        motion: String,
        guess: Num,
        goal: Num,
        goal_text: String,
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
        segments: Num,
        dots: Num,
        ticks: Num,
        gap: Num,
        height: Num,
        tall: Num,
        parts: PaceParts,
        rest: String,
        rows: PaceParts,
        stages: PaceStages,
        step: Num,
        marks: PaceMarks,
        level: Num,
        rider: Visual,
        note: String,
        error: String,
        speed: Amount,
        eta: Amount,
        time: Num,
        until: String,
        left: f64,
        aside: Vec<N>,
        onend: Run,
        ondone: Run,
        onpause: Run,
        onresume: Run,
        oncancel: Run,
        onretry: Run,
        waiting_text: String,
        paused_text: String,
        failed_text: String,
        done_text: String,
        left_text: String,
        of_text: String,
        pause_text: String,
        resume_text: String,
        cancel_text: String,
        retry_text: String,
    }
}

const HEIGHTS: [&str; 5] = ["h-1", "h-1.5", "h-2.5", "h-3.5", "h-5"];
const DOTS: [&str; 5] = ["min-w-1", "min-w-1.5", "min-w-2.5", "min-w-3.5", "min-w-5"];
const WIDE: [&str; 5] = ["4", "6", "10", "14", "20"];
const HEAD: [&str; 5] = ["text-xs", "text-[0.8125rem] leading-5", "text-sm", "text-[0.9375rem] leading-5", "text-base"];
const TRACK: &str = "relative w-full overflow-hidden bg-stone-900/[0.08] shadow-[inset_0_1px_2px_rgb(0_0_0/0.05)] [print-color-adjust:exact] dark:bg-white/[0.12] forced-colors:border";
const FILL: &str = "block h-full max-w-full rounded-[inherit] shadow-[inset_0_1px_0_rgb(255_255_255/0.24)] transition-[width,min-width,background-color] duration-[900ms] ease-[cubic-bezier(.16,1,.3,1)] motion-reduce:transition-none forced-colors:bg-[Highlight]";
const STRIPED: &str = "bg-[repeating-linear-gradient(-55deg,rgb(255_255_255/0.26)_0_7px,transparent_7px_14px)]";
const RUNNING: &str = "motion-reduce:bg-[repeating-linear-gradient(-55deg,rgb(255_255_255/0.26)_0_7px,transparent_7px_14px)]";
const OLD_BAR: &str = "[&::-webkit-progress-value]:";
const OLD_FOX: &str = "[&::-moz-progress-bar]:";

fn corners(radius: Radius) -> &'static str {
    radius.pick(["rounded-none", "rounded-sm", "rounded-md", "rounded-lg", "rounded-xl", "rounded-full"])
}

pub fn renewed(class: Option<&str>) -> Option<String> {
    let class = class?;
    Some(class.split_whitespace().filter(|one| !one.contains(OLD_FOX)).map(|one| one.replace(OLD_BAR, "")).collect::<Vec<_>>().join(" "))
}

fn glide_line<N>(stroke: &str, wide: &str, begin: &str, x1: &str, x2: &str, curve: &str) -> Part<N> {
    let move_it = |name: &str, values: &str| {
        part("animate", "")
            .set("attributeName", name)
            .set("values", values)
            .set("keyTimes", "0;.6;1")
            .set("calcMode", "spline")
            .set("keySplines", format!("{curve};0 0 1 1"))
            .set("dur", "2.1s")
            .set("begin", begin)
            .set("repeatCount", "indefinite")
    };
    part("line", stroke)
        .set("x1", "-50%")
        .set("x2", "-50%")
        .set("y1", "50%")
        .set("y2", "50%")
        .set("stroke-width", wide)
        .set("stroke-linecap", "round")
        .add(move_it("x1", x1))
        .add(move_it("x2", x2))
}

impl<N> Progressbar<N> {
    pub fn scale(&self) -> Scale {
        Scale::new(self.min, self.max)
    }

    pub fn known(&self) -> Option<f64> {
        self.value.map(Num::get).filter(|value| value.is_finite())
    }

    pub fn percent(&self) -> f64 {
        self.known().map_or(0.0, |value| self.scale().share(value))
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn closes(&self) -> bool {
        self.has("finish") || self.has("confetti") || self.ondone.is_some() || self.managed()
    }

    pub fn managed(&self) -> bool {
        self.speed.is_some() || self.eta.is_some() || self.has("eta") || self.onpause.is_some() || self.oncancel.is_some() || self.onretry.is_some()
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
        if let Some(stages) = &self.stages {
            let step = self.step.map_or(0.0, Num::get);
            return if step >= stages.0.len() as f64 && asked.is_none() { Phase::Done } else { Phase::Run };
        }
        if self.time.is_some() || self.left.is_some() || self.until.is_some() || self.has("scroll") || self.parts.is_some() || self.rows.is_some() {
            return if self.closes() && self.left.is_some_and(|left| left <= 0.0) { Phase::Done } else { Phase::Run };
        }
        match self.known() {
            None if self.has("optimistic") => Phase::Run,
            None => Phase::Busy,
            Some(value) if asked.is_none() && self.closes() && self.scale().free(value) >= 100.0 => Phase::Done,
            Some(_) => Phase::Run,
        }
    }

    pub fn finished(&self) -> bool {
        self.phase() == Phase::Done
    }

    fn light(&self) -> bool {
        let new_words = self.look.words.iter().all(|word| matches!(*word, "show" | "striped" | "animated" | "indeterminate"));
        let plain_look = matches!(self.look.variant, None | Some(Variant::Solid));
        let numbers = [&self.min, &self.from, &self.guess, &self.goal, &self.before, &self.buffer, &self.decimals, &self.glide, &self.segments, &self.dots, &self.ticks, &self.gap, &self.height, &self.tall, &self.step, &self.level, &self.time];
        let words = [&self.value_class, &self.head_class, &self.foot_class, &self.rail_class, &self.done_color, &self.state, &self.motion, &self.goal_text, &self.unit, &self.currency, &self.locale, &self.show, &self.curve, &self.rest, &self.note, &self.error, &self.until];
        let calls = [&self.onend, &self.ondone, &self.onpause, &self.onresume, &self.oncancel, &self.onretry];
        let sets = self.colors.is_some() || self.zones.is_some() || self.parts.is_some() || self.rows.is_some() || self.stages.is_some() || self.marks.is_some();
        let rest = self.dye.is_some() || self.busy.is_some() || self.trend.is_some() || self.icon.is_some() || self.rider.is_some() || self.speed.is_some() || self.eta.is_some() || self.aside.is_some();
        new_words && plain_look && numbers.iter().all(|one| one.is_none()) && words.iter().all(|one| one.is_none()) && calls.iter().all(|one| one.is_none()) && !sets && !rest && self.kids.is_empty()
    }

    fn name(&self) -> String {
        self.label.clone().filter(|label| !label.trim().is_empty()).unwrap_or_else(|| "Progress".into())
    }

    fn role(&self, track: Part<N>, busy: bool, said: String) -> Part<N> {
        let scale = self.scale();
        if self.time.is_some() && self.value.is_none() && !busy {
            let mut track = track.put("id", self.look.id.clone()).set("role", "timer").set("aria-label", format!("{}, {said}", self.name()));
            track.main = true;
            return track;
        }
        let mut track = track.put("id", self.look.id.clone()).set("role", "progressbar").set("aria-label", self.name()).set("aria-valuemin", crate::kit::number(scale.low)).set("aria-valuemax", crate::kit::number(scale.high));
        if busy {
            track = track.set("aria-busy", "true");
        } else {
            let value = self.known().unwrap_or(scale.low);
            let value = if self.finished() { scale.high.max(value) } else { value };
            let top = if self.has("over") { value.max(scale.high) } else { scale.high };
            track = track.set("aria-valuenow", crate::kit::number(value.clamp(scale.low.min(top), top))).set("aria-valuetext", said);
        }
        track.main = true;
        track
    }

    fn plain(&self) -> Part<N> {
        let look = &self.look;
        let busy = self.phase() == Phase::Busy;
        let share = self.percent();
        let hue = named(look.color_or(Color::Primary));
        let said = self.text.clone().unwrap_or_else(|| read::percent(share, &Default::default()));
        let shade = paint::shade(paint::Dye::of(look.color_or(Color::Primary)).light).1;
        let painted = if look.has("animated") { cx(&[shade, RUNNING]) } else if look.has("striped") { STRIPED.into() } else { shade.into() };
        let fill = crate::tw(&cx(&[FILL, hue.fill, if share > 0.0 && !busy { look.pick(DOTS) } else { "min-w-0" }, &painted]), renewed(self.bar_class.as_deref()).as_deref());
        let runs = part("g", "motion-reduce:hidden").set("transform", "skewX(-35)").add(
            part("line", "")
                .set("x1", "-28")
                .set("x2", "110%")
                .set("y1", "50%")
                .set("y2", "50%")
                .set("stroke", "#fff")
                .set("stroke-opacity", ".26")
                .set("stroke-width", "40")
                .set("stroke-dasharray", "8 8")
                .add(part("animate", "").set("attributeName", "stroke-dashoffset").set("from", "16").set("to", "0").set("dur", ".8s").set("repeatCount", "indefinite")),
        );
        let bar = part("svg", fill).set("width", if busy { "0%".into() } else { format!("{}%", paint::short(share)) }).set("aria-hidden", "true").all((look.has("animated") && !busy).then_some(runs));
        let track = part("div", crate::tw(&cx(&[TRACK, look.pick(HEIGHTS), corners(look.radius_or(Radius::Full))]), self.track_class.as_deref()));
        let wide = look.pick(WIDE);
        let waits = [
            part("svg", "absolute inset-0 size-full motion-reduce:hidden")
                .set("aria-hidden", "true")
                .add(glide_line(hue.stroke, wide, "0s", "-40%;104%;104%", "-4%;190%;190%", ".65 .815 .735 .395"))
                .add(glide_line(hue.stroke, wide, "1.15s", "-210%;108%;108%", "-4%;112%;112%", ".165 .84 .44 1")),
            part("span", cx(&["absolute inset-0 hidden rounded-[inherit] opacity-40 motion-reduce:block", hue.fill])).set("aria-hidden", "true"),
        ];
        let track = self.role(track, busy, said).add(bar).all(waits.into_iter().filter(|_| busy));
        let shown = if busy { None } else { self.text.clone().or_else(|| look.has("show").then(|| read::percent(share, &Default::default()))) };
        let head = (self.label.is_some() || shown.is_some()).then(|| {
            part("div", cx(&["flex min-w-0 items-baseline justify-between gap-3", look.pick(HEAD)]))
                .add(part("span", crate::tw("truncate font-medium text-stone-800 dark:text-stone-200", self.label_class.as_deref())).all(self.label.clone().map(super::Kid::Text)))
                .all(shown.map(|text| part("span", cx(&["shrink-0 tabular-nums [unicode-bidi:plaintext]", MUTED])).set("aria-hidden", "true").say(text)))
        });
        part("div", look.finish(look.pick(["grid w-full min-w-0 content-start gap-1.5", "grid w-full min-w-0 content-start gap-1.5", "grid w-full min-w-0 content-start gap-2", "grid w-full min-w-0 content-start gap-2", "grid w-full min-w-0 content-start gap-2.5"]))).all(head).add(track)
    }

    pub fn draw(mut self) -> Vec<Part<N>> {
        vec![if self.light() { self.plain() } else { self.drawn() }]
    }

    pub fn bells(&self) -> Bells {
        Bells { end: self.onend.clone(), pause: self.onpause.clone(), resume: self.onresume.clone(), cancel: self.oncancel.clone(), retry: self.onretry.clone() }
    }
}

#[derive(Clone)]
pub struct Bells {
    end: Option<Run>,
    pause: Option<Run>,
    resume: Option<Run>,
    cancel: Option<Run>,
    retry: Option<Run>,
}

impl Bells {
    pub fn ring(&self, name: &str) {
        let bell = match name {
            "end" => &self.end,
            "pause" => &self.pause,
            "resume" => &self.resume,
            "cancel" => &self.cancel,
            _ => &self.retry,
        };
        if let Some(bell) = bell {
            bell();
        }
    }
}

#[macro_export]
macro_rules! progressbar {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        $p.value = ::core::option::Option::Some(::core::convert::Into::<$crate::Num>::into($b.get()));
        $crate::__weigh_pace!($o light $p $a)
    }};
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__weigh_pace!($o light $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start progressbar Progressbar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_pace {
    ([] light $p:ident $a:tt) => { $crate::__shine_draw!($p.draw(), $a) };
    ([] told $p:ident $a:tt) => {{
        let __bells = $p.bells();
        $crate::__glint_live!($p.draw(), $a, move |__act: &$crate::kit::tick::Act| if let $crate::kit::tick::Act::Down(__name) = __act { __bells.ring(__name) })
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
        $crate::__weigh_pace!([$($o)*] $k $p $a)
    }};
    ([(eta) $($o:tt)*] $k:ident $p:ident $a:tt) => {{
        let __pulse = keep($crate::kit::pace::read::Pulse::default());
        let __now = now();
        if let (true, ::core::option::Option::Some(__value)) = ($p.phase() == $crate::kit::pace::read::Phase::Run, $p.known()) {
            let mut __next = __pulse.with(::core::clone::Clone::clone);
            if __next.beat(__now, __value) {
                __pulse.set(::core::clone::Clone::clone(&__next));
            }
            $p.eta = __next.left(__now, $p.scale().high).map($crate::kit::stat::meter::Amount::Number);
        } else {
            __pulse.set($crate::kit::pace::read::Pulse::default());
        }
        $crate::__weigh_pace!([$($o)*] $k $p $a)
    }};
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
        $crate::__weigh_pace!([$($o)*] $k $p $a)
    }};
    ([$x:ident $($o:tt)*] $k:ident $p:ident $a:tt) => { $crate::__weigh_pace!([$($o)*] told $p $a) };
    ([$x:tt $($o:tt)*] $k:ident $p:ident $a:tt) => { $crate::__weigh_pace!([$($o)*] $k $p $a) };
}
