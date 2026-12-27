pub mod scenes;

use super::pace::draw::{number, seconds};
use super::pace::paint::short;
use super::pace::read::{format, lasting, out_of, percent, PaceStage, PaceStages, Phase};
use super::pace_css::MIXES;
use super::sect::Run;
use super::spin::words::{say, Say};
use super::spin::{drawing, Spinner, VIVID};
use super::spin_css::{self, Sheet};
use super::{button, load_css as css, part, sign, Act, Kid, Part};
use crate::kit::button::classes;
use crate::kit::{cx, MUTED};
use crate::look::short_hash;
use crate::{icons, Look, Num, Strs, Variant};
use scenes::{scene, Scene, END, KEYS, SCENE, SCENES};

props! {
    Loader [
        "overlay", "fixed", "ring", "dots", "bars",
        "route", "splash", "foot", "pull", "card", "bones", "fold", "bar",
        "frost", "blur", "dim", "tint", "clear", "offline",
        "ai", "build", "chat", "map", "file", "image", "code", "payment", "queue", "chart", "travel", "video", "list"
    ] {
        text: String,
        note: String,
        art: N,
        steps: PaceStages,
        at: Num,
        tips: Strs,
        quote: String,
        by: String,
        log: Strs,
        place: Num,
        bytes: Num,
        total: Num,
        eta: Num,
        name: String,
        version: String,
        reveal: String,
        least: Num,
        slow: Num,
        slow_text: String,
        timeout: Num,
        late_text: String,
        retry: String,
        retry_text: String,
        cancel_text: String,
        onretry: Run,
        oncancel: Run,
        ends: Num,
        focus: String,
        away: bool,
        turn: bool,
        box_class: String,
        text_class: String,
    } over Spinner
}

const OUTS: [&str; 7] = ["fade", "blur", "rise", "iris", "wipe", "curtain", "slide"];
const LINES: [&str; 5] = ["h-0.5", "h-0.5", "h-[3px]", "h-1", "h-1.5"];
const HEIGHTS: [&str; 5] = ["text-[3.5rem]", "text-[4.5rem]", "text-[6rem]", "text-[8rem]", "text-[11rem]"];
const TEXTS: [&str; 5] = ["text-xs", "text-xs", "text-sm", "text-sm", "text-base"];
const NAMES: [&str; 5] = ["text-xl", "text-2xl", "text-3xl", "text-4xl", "text-5xl"];
const PLACES: [&str; 5] = ["text-3xl", "text-4xl", "text-5xl", "text-6xl", "text-7xl"];
const PAPER: &str = "[--ld-p:#fff] dark:[--ld-p:#1c1917]";
const SLATE: &str = "[--ld-p:#57534e] dark:[--ld-p:#292524]";
const PLATE: &str = "rounded-2xl bg-white/90 p-3 shadow-lg shadow-stone-900/15 ring-1 ring-stone-900/5 dark:bg-stone-800/90 dark:shadow-black/40 dark:ring-white/10";
const CARD: &str = "w-full max-w-sm rounded-2xl border border-stone-900/10 bg-white p-6 shadow-xl shadow-stone-900/10 dark:border-white/10 dark:bg-stone-900 dark:shadow-black/40";
const SOFT: &str = "transition-[opacity,display] transition-discrete duration-200 [&[hidden]]:pointer-events-none [&[hidden]]:opacity-0 [body:has([data-o])_&]:starting:opacity-0";
const STEP: &str = "relative grid grid-cols-[1.25rem_minmax(0,1fr)_auto] items-baseline gap-x-[.7rem] py-2";
const JOIN: &str = "absolute start-[calc(.625rem-1px)] top-[1.95rem] bottom-[-.3rem] w-0.5 rounded-sm bg-current";
const FILL: &str = "origin-top transition-[scale] duration-500 ease-[cubic-bezier(.5,0,.2,1)] motion-reduce:transition-none";
const ROUND: &str = "absolute inset-0 block size-full overflow-visible transition-opacity duration-300 motion-reduce:transition-none";
const DISC: &str = "origin-[10px_10px] transition-[scale] duration-[450ms] ease-[cubic-bezier(.34,1.6,.5,1)] motion-reduce:transition-none";
const MARK: &str = "[stroke:var(--ld-p)] [stroke-dasharray:1] transition-[stroke-dashoffset] delay-[120ms] duration-[350ms] ease-out motion-reduce:transition-none";
const ARROW: &str = "<svg viewBox=\"0 0 20 20\"><path d=\"M10 3v14M4 11l6 6l6-6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.600\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></svg>";
const LOG_MOST: usize = 24;
const TIP_MOST: usize = 12;
const ENDING: f64 = 900.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stay {
    pub on: bool,
    pub ending: bool,
    pub from: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Terms {
    pub delay: f64,
    pub least: f64,
    pub finish: bool,
}

impl Stay {
    pub fn new(on: bool) -> Stay {
        Stay { on, ending: false, from: 0.0 }
    }

    pub fn leave(self, now: f64, terms: Terms) -> Vec<(u32, Stay)> {
        let shown = now - self.from - terms.delay;
        let off = Stay { on: false, ending: false, from: self.from };
        if shown < 0.0 {
            return vec![(0, off)];
        }
        let rest = (terms.least - shown).clamp(0.0, 60_000.0);
        if terms.finish {
            vec![(rest as u32, Stay { ending: true, ..self }), ((rest + ENDING) as u32, off)]
        } else {
            vec![(rest as u32, off)]
        }
    }
}

#[derive(Clone, Default)]
pub struct Calls {
    retry: Option<Run>,
    cancel: Option<Run>,
}

impl Calls {
    pub fn ring(&self, name: &str) {
        let one = if name == "retry" { &self.retry } else { &self.cancel };
        if let Some(run) = one {
            run();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Area,
    Over,
    Window,
    Row,
    Line,
    Foot,
    Pull,
}

fn filled(pattern: &str, parts: &[&str]) -> String {
    parts.iter().fold(pattern.to_string(), |text, part| text.replacen("{}", part, 1))
}

fn tone_of(line: &str) -> Option<&'static str> {
    let low = line.trim_start().to_ascii_lowercase();
    if ["\u{2713}", "\u{2714}", "ok", "done", "success", "finished"].iter().any(|start| low.starts_with(start)) {
        Some("good")
    } else if ["warn", "!", "\u{26a0}"].iter().any(|start| low.starts_with(start)) {
        Some("warn")
    } else if ["error", "\u{2717}", "\u{2715}", "failed", "panic"].iter().any(|start| low.starts_with(start)) {
        Some("bad")
    } else {
        None
    }
}

pub fn stages(steps: &PaceStages, at: Option<f64>, whole: Phase) -> Vec<(PaceStage, Phase)> {
    let told: Vec<Option<Phase>> = steps.0.iter().map(|step| Phase::named(&step.time)).collect();
    let near = at.unwrap_or(0.0).max(0.0) as usize;
    let all = steps.0.iter().zip(told).enumerate().map(|(index, (step, own))| {
        let phase = own.unwrap_or(match (whole, index.cmp(&near)) {
            (Phase::Done, _) | (_, std::cmp::Ordering::Less) => Phase::Done,
            (Phase::Fail, std::cmp::Ordering::Equal) => Phase::Fail,
            (Phase::Pause, std::cmp::Ordering::Equal) => Phase::Pause,
            (_, std::cmp::Ordering::Equal) => Phase::Run,
            _ => Phase::Wait,
        });
        let phase = if phase == Phase::Busy { Phase::Run } else { phase };
        let time = if own.is_some() { String::new() } else { step.time.clone() };
        (PaceStage { name: step.name.clone(), time }, phase)
    });
    all.collect()
}

fn step_dot<N>(now: Phase, bad: &str) -> Part<N> {
    let art = |class: &str| part("svg", class).set("viewBox", "0 0 20 20").set("fill", "none").set("stroke", "currentColor").set("stroke-width", "2").set("stroke-linecap", "round").set("stroke-linejoin", "round");
    let circle = |class: &str, radius: &str| part("circle", class).set("cx", "10").set("cy", "10").set("r", radius);
    let mark = |on: bool, path: &str| part("path", cx(&[MARK, if on { "[stroke-dashoffset:0]" } else { "[stroke-dashoffset:1]" }])).set("pathLength", "1").set("d", path);
    let arc = match now {
        Phase::Run => "opacity-100 animate-spin [animation-duration:.85s] motion-reduce:animate-pulse",
        Phase::Pause => "opacity-60",
        _ => "opacity-0",
    };
    let ends = matches!(now, Phase::Done | Phase::Fail);
    part("span", cx(&["relative size-5 self-start", if now == Phase::Fail { bad } else { "" }]))
        .set("aria-hidden", "true")
        .add(art("block size-full overflow-visible").add(circle("opacity-[.24]", "8")).add(circle(&cx(&[DISC, if ends { "scale-100" } else { "scale-0" }]), "9").set("fill", "currentColor").set("stroke", "none")).add(mark(now == Phase::Done, "M6 10.300l2.700 2.700l5.300-5.800")).add(mark(now == Phase::Fail, "M7 7l6 6M13 7l-6 6")))
        .add(art(&cx(&[ROUND, arc])).add(circle("", "8").set("stroke-dasharray", "15 100")))
}

impl<N> Loader<N> {
    pub fn terms(&self) -> Terms {
        let time = |value: Option<Num>| number(value).filter(|value| *value > 0.0).unwrap_or(0.0);
        Terms { delay: time(self.delay), least: time(self.least), finish: self.has("finish") }
    }

    pub fn calls(&self) -> Calls {
        Calls { retry: self.onretry.clone(), cancel: self.oncancel.clone() }
    }

    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn wraps(&self) -> bool {
        !self.kids.is_empty() && (self.shown.is_some() || self.busy.is_some())
    }

    fn on(&self) -> bool {
        self.busy.unwrap_or(true) && self.shown.unwrap_or(true)
    }

    fn gated(&self) -> bool {
        self.shown.is_some() || self.busy.is_some()
    }

    fn place(&self) -> Place {
        if self.has("route") || self.has("top") {
            Place::Line
        } else if self.has("fixed") || self.has("splash") {
            Place::Window
        } else if self.has("overlay") || self.wraps() {
            Place::Over
        } else if self.has("foot") {
            Place::Foot
        } else if self.has("pull") {
            Place::Pull
        } else if self.has("inline") {
            Place::Row
        } else {
            Place::Area
        }
    }

    fn part_known(&self) -> Option<f64> {
        match (number(self.bytes), number(self.total).filter(|total| *total > 0.0)) {
            (Some(bytes), Some(total)) => Some((bytes / total * 100.0).clamp(0.0, 100.0)),
            _ => self.known(),
        }
    }

    fn told_phase(&self) -> Phase {
        if self.away == Some(true) {
            return Phase::Pause;
        }
        match self.stage() {
            Phase::Run => Phase::Busy,
            other => other,
        }
    }

    fn drawn_scene(&self) -> Option<&'static Scene> {
        SCENES.iter().map(|scene| scene.name).find(|name| self.has(name)).and_then(scene)
    }

    fn light(&self) -> bool {
        let words = self.look.words.iter().all(|word| matches!(*word, "ring" | "overlay"));
        let base = &self.base;
        let own = [&self.text, &self.note, &self.quote, &self.name, &self.slow_text, &self.late_text, &self.retry, &self.reveal, &self.box_class, &base.form, &base.state, &base.src, &base.art_class, &base.curve, &base.motion];
        let numbers = [&self.at, &self.place, &self.bytes, &self.eta, &self.slow, &self.timeout, &self.ends, &base.px, &base.stroke, &base.every, &base.steps, &base.phase, &base.delay, &base.value];
        words
            && matches!(self.look.variant, None | Some(Variant::Link))
            && own.iter().all(|one| one.is_none())
            && numbers.iter().all(|one| one.is_none())
            && self.kids.is_empty()
            && self.art.is_none()
            && self.steps.is_none()
            && self.tips.is_none()
            && self.log.is_none()
            && self.onretry.is_none()
            && self.oncancel.is_none()
            && self.away.is_none()
            && base.words.is_none()
            && base.dye.is_none()
            && base.colors.is_none()
            && base.icon.is_none()
            && base.track.is_none()
    }

    fn veil(&self) -> String {
        let plain = "bg-white/75 backdrop-blur-[3px] dark:bg-stone-950/75";
        let color = if self.has("blur") {
            "bg-white/45 backdrop-blur-lg dark:bg-stone-950/50"
        } else if self.has("dim") {
            "bg-stone-950/70 backdrop-blur-[2px]"
        } else if self.has("clear") {
            ""
        } else if self.has("tint") {
            "bg-[color-mix(in_srgb,currentColor_10%,rgb(255_255_255/.74))] backdrop-blur-[3px] dark:bg-[color-mix(in_srgb,currentColor_13%,rgb(12_10_9/.74))]"
        } else {
            plain
        };
        color.into()
    }

    fn on_dim(&self) -> bool {
        self.has("dim") && !self.has("blur") && !self.has("card") && matches!(self.place(), Place::Over | Place::Window) && !self.has("splash")
    }

    fn quiet(&self) -> &'static str {
        if self.on_dim() {
            "text-white/80"
        } else if self.has("tint") {
            "text-stone-700 dark:text-stone-300"
        } else {
            MUTED
        }
    }

    fn strong(&self) -> &'static str {
        if self.on_dim() {
            "text-white"
        } else {
            "text-stone-900 dark:text-white"
        }
    }

    fn color(&self) -> &'static str {
        if self.on_dim() {
            "text-white"
        } else if self.has("tint") && self.look.color.is_some() {
            self.look.tone().ink
        } else if self.look.color.is_some() {
            self.look.tone().text
        } else {
            "text-stone-600 dark:text-stone-300"
        }
    }

    fn root_class(&self, place: Place) -> String {
        let step = |rest: &str| cx(&[rest, self.color()]);
        let column = "flex flex-col items-center justify-center text-center";
        match place {
            Place::Window if self.has("splash") => cx(&["fixed inset-0 z-[110] isolate p-6", column, &match self.look.variant {
                Some(look) => super::super::feedback::still(&look.paint(self.look.tone())),
                None => step("bg-white dark:bg-stone-950"),
            }]),
            Place::Window => step(&cx(&["fixed inset-0 z-[100] isolate p-6", column, &self.veil()])),
            Place::Over => step(&cx(&["absolute inset-0 z-10 rounded-[inherit] px-3", column, &self.veil()])),
            Place::Line => cx(&[if self.has("route") { "fixed z-[100]" } else { "absolute z-20" }, "inset-x-0 top-0", self.look.pick(LINES), if self.look.color.is_some() { super::spin::paint(self.look.color_or(crate::Color::Primary)) } else { super::spin::paint(crate::Color::Primary) }]),
            Place::Foot => step("flex items-center justify-center gap-4 py-6"),
            Place::Pull => step("flex w-full items-center justify-center py-3 text-center"),
            Place::Row => step("inline-flex items-center align-middle text-start"),
            Place::Area => step(&cx(&["relative isolate w-full min-w-0 px-4 py-8", column])),
        }
    }

    fn title(&self) -> Option<String> {
        let lang = self.lang.as_deref();
        match self.label.clone() {
            Some(label) => Some(label),
            None if self.stage() == Phase::Pause => Some(self.told(Say::Paused)),
            None if self.has("ai") => Some(say(lang, Say::Thinking).into()),
            None if self.has("queue") && self.place.is_some() => Some(say(lang, Say::Place).into()),
            None if self.has("pull") => match self.known() {
                Some(value) if value >= 100.0 => Some(say(lang, Say::Release).into()),
                Some(_) => Some(say(lang, Say::Pull).into()),
                None => Some(format!("{}\u{2026}", say(lang, Say::Loading))),
            },
            None if self.has("foot") && self.stage() == Phase::Done => Some(self.told(Say::Done)),
            None if self.name.is_some() => Some(String::new()),
            None => Some(format!("{}\u{2026}", say(lang, Say::Loading))),
        }
    }

    fn plain(mut self) -> Part<N> {
        let over = self.has("overlay");
        let gated = self.gated();
        let on = self.on();
        let place = if over { cx(&["absolute inset-0 z-10 flex-col justify-center rounded-[inherit]", &self.veil()]) } else { "w-full justify-center py-8".into() };
        let class = self.look.finish(&cx(&["flex items-center gap-3 print:hidden", &place, self.color(), if gated { SOFT } else { "" }]));
        let title = self.title().filter(|title| !title.is_empty());
        let words = match title {
            Some(title) => part("span", self.base.label_classes()).say(title),
            None => part("span", "sr-only").say(self.told(Say::Loading)),
        };
        let mut root = part("div", class).set("role", "status").set("aria-live", "polite").put("id", self.look.id.take()).add(self.base.ring()).add(words);
        if gated && !on {
            root = root.set("hidden", "").set("aria-hidden", "true");
        }
        root.main = true;
        root
    }

    fn scene_part(&self, scene: &'static Scene, phase: Phase, sheet: &mut Sheet) -> Part<N> {
        let me = format!(".ot-ld-s[data-ld-s={}]", scene.name);
        sheet.key(css::STILL);
        sheet.add(SCENE);
        let mut parts = drawing(scene.html);
        if scene.css.contains("var(--i)") {
            super::spin::numbered(&mut parts);
        }
        sheet.own(scene.css.replace('&', &me));
        for (name, body) in KEYS {
            let mark = format!("ot-ld-{name}");
            let used = scene.css.match_indices(&mark).any(|(at, _)| !scene.css[at + mark.len()..].starts_with(|next: char| next.is_ascii_alphanumeric() || next == '-'));
            if used {
                sheet.own(format!("@keyframes {mark}{{{body}}}"));
            }
        }
        let ink = self.look.color.map_or("", super::spin::paint);
        part("span", cx(&["ot-ld-s", self.look.pick(HEIGHTS), ink])).set("data-ld-s", scene.name).set("data-ld-now", phase.name()).when(self.has("vivid"), "data-ld-vivid", "").set("aria-hidden", "true").all(parts).all(drawing(END))
    }

    fn sign_part(&mut self, place: Place, phase: Phase, sheet: &mut Sheet) -> Option<Part<N>> {
        if let Some(art) = self.art.take() {
            return Some(part("div", "ot-ld-sign flex max-w-full justify-center").set("aria-hidden", "true").add(Kid::Own(art)));
        }
        let shell = |inner: Part<N>| part("span", "ot-ld-sign inline-flex").add(inner);
        if let Some(scene) = self.drawn_scene() {
            return Some(shell(self.scene_part(scene, phase, sheet)));
        }
        if self.has("splash") && self.icon.is_none() && self.src.is_none() && self.form.is_none() {
            return None;
        }
        if self.has("build") && self.log.is_some() {
            return None;
        }
        if self.has("splash") {
            let logo = if let Some(src) = self.src.take() {
                part("img", "size-full object-contain").set("src", src).set("alt", "").set("loading", "eager")
            } else if let Some(icon) = self.icon.take() {
                part("span", "contents").add(Kid::from(icon))
            } else {
                self.base.art(sheet)
            };
            return Some(part("span", cx(&["ot-ld-sign inline-grid place-items-center leading-none [&_svg]:size-full", self.look.pick(["size-12 text-[3rem]", "size-14 text-[3.5rem]", "size-20 text-[5rem]", "size-24 text-[6rem]", "size-32 text-[8rem]"])])).set("aria-hidden", "true").add(logo));
        }
        if self.has("ai") && self.base.form.is_none() && self.icon.is_none() && self.src.is_none() {
            self.base.form = Some("sparkle".into());
            if self.base.px.is_none() && matches!(place, Place::Area | Place::Over | Place::Window) {
                self.base.px = Some(Num(self.look.pick([24.0, 32.0, 44.0, 56.0, 76.0])));
            }
        }
        if phase == Phase::Pause && self.base.state.is_none() {
            self.base.state = Some("paused".into());
        }
        if self.shows_bar() {
            let kept = (self.base.value.take(), self.base.max.take());
            let art = self.base.art(sheet);
            (self.base.value, self.base.max) = kept;
            return Some(shell(art));
        }
        let mut one = shell(self.base.art(sheet));
        if place == Place::Pull && self.known().is_some() {
            one = one.add(part("span", "ot-ld-arrow").set("aria-hidden", "true").all(drawing(ARROW)));
        }
        Some(one)
    }

    fn shows_bar(&self) -> bool {
        self.has("bar") || self.bytes.is_some() || self.has("splash") && self.value.is_some()
    }

    fn bar_part(&self, name: &str, phase: Phase, sheet: &mut Sheet) -> Vec<Part<N>> {
        if !self.shows_bar() && !(self.has("splash") && self.name.is_some()) {
            return Vec::new();
        }
        sheet.key(css::BAR_KEY);
        sheet.add(css::BAR);
        let done = phase == Phase::Done;
        let known = if done { Some(100.0) } else { self.part_known() };
        let ink = VIVID.iter().find(|(stage, _)| self.has("vivid") && *stage == phase.name()).map_or("", |(_, class)| class);
        let rests = matches!(phase, Phase::Done | Phase::Fail | Phase::Pause);
        let mut bar = part("span", cx(&["ot-ld-bar ot-ld-soft", ink])).set("role", "progressbar").set("aria-label", name.to_string()).when(rests, "data-ld-rest", "");
        if let Some(known) = known {
            let near = short(known);
            let key = short_hash(&format!("bar{near}"));
            sheet.own(format!(".ot-ld-bar[data-ld-k=\"{key}\"]{{--ld-v:{near}}}"));
            bar = bar.set("data-ld-k", key).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", known.round().to_string());
        } else {
            bar = bar.set("data-ld-free", "");
        }
        let mut out = vec![bar.add(part("i", ""))];
        let lang = self.lang.as_deref();
        let count = match (number(self.bytes), number(self.total)) {
            (Some(bytes), Some(total)) => {
                let bytes = if done { total } else { bytes };
                let mark = "\u{1}";
                let both = out_of(bytes.clamp(0.0, total.max(0.0)), total, &format(Some("bytes"), None, lang, None), mark);
                let (one, all) = both.split_once(&format!(" {mark} ")).unwrap_or((both.as_str(), ""));
                Some(filled(say(lang, Say::Of), &[one, all]))
            }
            (Some(bytes), None) => Some(format(Some("bytes"), None, lang, None).write(bytes)),
            _ => known.filter(|_| !self.has("splash")).map(|known| percent(known, &Default::default())),
        };
        let left = number(self.eta).filter(|eta| *eta > 0.0 && !rests).map(|eta| filled(say(lang, Say::Left), &[&lasting(eta)]));
        if count.is_some() || left.is_some() {
            out.push(part("span", cx(&["ot-ld-nums", self.look.pick(TEXTS), self.quiet()])).set("aria-hidden", "true").all(count.into_iter().chain(left).map(|text| part("span", "").set("dir", "auto").say(text))));
        }
        out
    }

    fn steps_part(&mut self, phase: Phase, sheet: &mut Sheet) -> Option<Part<N>> {
        let steps = self.steps.take().filter(|steps| !steps.0.is_empty())?;
        let shines = self.has("ai") || self.has("shimmer");
        if shines {
            sheet.key(spin_css::SHINE_KEY);
            sheet.add(spin_css::SHINE);
        }
        let size = self.look.pick(TEXTS);
        let lang = self.lang.clone();
        let last = steps.0.len() - 1;
        let (quiet, strong) = (self.quiet(), self.strong());
        let bad = if self.on_dim() { ["text-red-200", "text-red-300"] } else { ["text-red-700 dark:text-red-400", "text-red-600 dark:text-red-400"] };
        let rows = stages(&steps, number(self.at), phase).into_iter().enumerate().map(|(at, (step, now))| {
            let live = now == Phase::Run;
            let ink = match now {
                Phase::Run | Phase::Pause => strong,
                Phase::Fail => bad[0],
                _ => quiet,
            };
            let heavy = if matches!(now, Phase::Run | Phase::Pause | Phase::Fail) { "font-medium" } else { "" };
            let state = match now {
                Phase::Done => Some(Say::Done),
                Phase::Fail => Some(Say::Failed),
                Phase::Pause => Some(Say::Paused),
                Phase::Wait => Some(Say::Waiting),
                _ => None,
            };
            let words = part("span", cx(&["min-w-0 break-words", size, heavy, ink])).add(part("span", if live && shines { "ot-sp-shine" } else { "" }).say(step.name)).all(state.map(|state| part("span", "sr-only").say(format!(", {}", say(lang.as_deref(), state)))));
            let join = |class: &str| part("i", cx(&[JOIN, class])).set("aria-hidden", "true");
            let joins = (at < last).then(|| [join("opacity-[.16]"), join(&cx(&[FILL, if now == Phase::Done { "scale-y-100" } else { "scale-y-0" }]))]);
            let time = part("span", cx(&["text-xs tabular-nums", quiet])).set("dir", "auto").say(step.time);
            part("li", STEP).set("data-ld-now", now.name()).when(live, "aria-current", "step").add(step_dot(now, bad[1])).add(words).add(time).all(joins.into_iter().flatten())
        });
        let list = part("ol", "ot-ld-more m-0 grid w-full max-w-[21rem] list-none p-0 text-start").set("aria-live", "off").all(rows);
        Some(list)
    }

    fn turns_part(&mut self, sheet: &mut Sheet) -> Option<Part<N>> {
        let class = cx(&["ot-ld-more max-w-[38ch]", self.look.pick(TEXTS), self.quiet()]);
        if let Some(quote) = self.quote.take() {
            return Some(part("figure", class).set("aria-live", "off").add(part("blockquote", "italic").say(format!("\u{201c}{quote}\u{201d}"))).all(self.by.take().map(|by| part("figcaption", "mt-1 text-xs").say(by))));
        }
        let tips = self.tips.as_ref()?;
        let count = tips.len().min(TIP_MOST);
        match count {
            0 => return None,
            1 => return Some(part("p", class).set("aria-live", "off").all(tips.iter().take(1).map(|tip| Kid::Text(tip.to_string())))),
            _ => {}
        }
        sheet.add(spin_css::TURNS);
        sheet.own(spin_css::turns(count));
        sheet.add(css::TIPS);
        let each = number(self.each).filter(|each| *each > 0.0).map(|each| {
            let time = short(seconds(each).max(1.0));
            let key = short_hash(&format!("tips{time}"));
            sheet.own(format!(".ot-ld-tips[data-sp-each=\"{key}\"]{{--sp-each:{time}s}}"));
            key
        });
        let rows: Vec<Part<N>> = tips.iter().take(count).map(|tip| part("p", "").say(tip.as_str())).collect();
        Some(part("div", cx(&["ot-sp-turns ot-ld-tips", &class])).set("data-sp-n", count.to_string()).put("data-sp-each", each).set("aria-live", "off").all(rows))
    }

    fn log_part(&self, phase: Phase, sheet: &mut Sheet) -> Option<Part<N>> {
        let log = self.log.as_ref()?;
        sheet.key(css::LOG_KEY);
        sheet.add(css::LOG);
        let skip = log.len().saturating_sub(LOG_MOST);
        let rows: Vec<Part<N>> = log.iter().skip(skip).map(|line| part("span", "").put("data-ld-tone", tone_of(line.as_str()).map(String::from)).say(line.as_str())).collect();
        Some(part("div", "ot-ld-log ot-ld-more").set("aria-live", "off").when(phase == Phase::Busy, "data-ld-live", "").all(rows))
    }

    fn acts_part(&self, phase: Phase, timed: bool) -> Option<Part<N>> {
        let lang = self.lang.as_deref();
        let light = self.on_dim().then_some("border-white/50 text-white hover:bg-white/15 dark:border-white/50 dark:text-white dark:hover:bg-white/15");
        let look = |variant| crate::tw(&classes(&Look { variant: Some(variant), size: crate::Size::Sm, ..Look::default() }, false, false), light);
        let again = self.retry_text.clone().unwrap_or_else(|| say(lang, Say::Again).into());
        let seen = phase == Phase::Fail || self.timeout.is_some();
        let retry = if !seen || phase == Phase::Done {
            None
        } else if self.onretry.is_some() {
            Some(button(&look(Variant::Outline), Act::Down("retry".into())).say(again))
        } else {
            self.retry.clone().map(|to| part("a", look(Variant::Outline)).set("href", to).say(again))
        };
        let retry = retry.map(|one| if timed && phase != Phase::Fail { part("span", "ot-ld-then").add(one) } else { one });
        let cancel = (self.oncancel.is_some() && phase != Phase::Done).then(|| button(&look(Variant::Ghost), Act::Down("cancel".into())).say(self.cancel_text.clone().unwrap_or_else(|| say(lang, Say::Cancel).into())));
        if retry.is_none() && cancel.is_none() {
            return None;
        }
        let alone = timed && cancel.is_none() && phase != Phase::Fail;
        Some(part("div", if alone { "ot-ld-acts ot-ld-room" } else { "ot-ld-acts" }).all(cancel).all(retry))
    }

    fn says(&mut self, phase: Phase, timed: bool, title: Part<N>) -> Part<N> {
        let lang = self.lang.clone();
        let class = crate::tw(&cx(&["max-w-[42ch]", self.look.pick(TEXTS), self.quiet()]), self.text_class.as_deref());
        let line = |text: String| part("p", class.clone()).say(text);
        let first = self.text.take();
        let mut words = part("div", "ot-ld-words").set("role", "status").set("aria-live", "polite").add(title);
        if self.away == Some(true) {
            return words.add(line(say(lang.as_deref(), Say::Offline).into()));
        }
        if !timed || matches!(phase, Phase::Done | Phase::Fail) {
            return words.all(first.map(line));
        }
        let slow = self.slow.is_some().then(|| self.slow_text.take().unwrap_or_else(|| say(lang.as_deref(), Say::Still).into()));
        let late = self.timeout.is_some().then(|| self.late_text.take().unwrap_or_else(|| say(lang.as_deref(), Say::Late).into()));
        let rows = [(first, "ot-ld-first"), (slow, "ot-ld-slow"), (late, "ot-ld-then")];
        let empty = rows[0].0.is_none();
        words = words.add(part("div", if empty { "ot-ld-msgs ot-ld-room" } else { "ot-ld-msgs" }).all(rows.into_iter().filter_map(|(text, own)| text.map(|text| part("div", own).add(line(text))))));
        words
    }

    fn drawn(mut self) -> Part<N> {
        let mut sheet = Sheet::default();
        let place = self.place();
        let phase = self.told_phase();
        let wraps = self.wraps();
        let gated = self.gated();
        let on = self.on();
        let splash = self.has("splash");
        let title = self.title();
        let name = title.clone().filter(|title| !title.is_empty()).unwrap_or_else(|| self.told(Say::Loading));
        sheet.add(css::BASE);
        let small = match place {
            Place::Foot | Place::Pull if !self.look.sized => Some(crate::Size::Sm),
            _ => None,
        };
        if let Some(small) = small {
            self.look.size = small;
        }
        self.base.look.size = self.look.size;
        self.base.done_text = Some(self.told(Say::Done));
        self.base.failed_text = Some(self.told(Say::Failed));
        if splash {
            self.base.look.variant = None;
        }
        if self.has("ai") {
            self.base.look.words.push("shimmer");
        }
        if place == Place::Row && !self.look.sized {
            self.base.look.words.push("inline");
        }
        let skin = self.has("aurora").then(|| "aurora".to_string()).filter(|_| matches!(place, Place::Window | Place::Over | Place::Area));
        if place == Place::Line {
            return self.line(sheet, name, on, gated);
        }
        let slow = number(self.slow).filter(|slow| *slow > 0.0).map(seconds_long);
        let late = number(self.timeout).filter(|late| *late > 0.0).map(seconds_long);
        let timed = (slow.is_some() || late.is_some()) && matches!(phase, Phase::Busy);
        let mut own = String::new();
        if timed {
            let wait = self.terms().delay / 1000.0;
            let never = 99_999.0;
            let (slow, late) = (slow.map_or(never, |slow| slow + wait), late.map_or(never, |late| late + wait));
            own.push_str(&format!("--ld-t0:{}s;--ld-t1:{}s;--ld-t2:{}s;", short(slow.min(late)), short(slow), short(late)));
            sheet.key(css::TIMES_KEY);
            sheet.add(css::TIMES);
        }
        let delay = self.terms().delay;
        if delay > 0.0 {
            own.push_str(&format!("--ld-wait:{}s;", short(delay / 1000.0)));
            sheet.key(css::LATE_KEY);
            sheet.add(css::LATE);
        }
        let ends = number(self.ends).filter(|ends| *ends > 0.0).map(seconds_long);
        if let Some(ends) = ends {
            own.push_str(&format!("--ld-ends:{}s;", short(ends)));
            sheet.key(css::ENDS_KEY);
            sheet.add(css::ENDS);
        }
        let out = self.reveal.as_deref().map(str::trim).map(str::to_ascii_lowercase);
        let out = OUTS.into_iter().find(|one| Some(*one) == out.as_deref()).unwrap_or(if splash { "curtain" } else { "fade" });
        let masked = css::MASKS.iter().find(|(name, _)| *name == out && place != Place::Row);
        if let Some((_, rule)) = masked {
            sheet.key(css::RADIUS);
            sheet.add(css::MASKED);
            sheet.add(rule);
        }
        if gated {
            sheet.add(css::GATE);
        }
        let window = place == Place::Window;
        let locks = window && ends.is_none();
        let sealed = window && splash && self.look.variant.is_none();
        if locks {
            sheet.add(css::LOCK);
            if on {
                sheet.add(css::INERT);
            }
            if sealed {
                sheet.add(css::SEALED);
            }
        }
        if place == Place::Over {
            sheet.add(css::SNUG);
        }
        if skin.is_some() {
            sheet.key(css::AURORA_KEY);
            sheet.add(css::AURORA);
        }
        if place == Place::Foot {
            sheet.add(css::FOOT);
        }
        if place == Place::Pull {
            sheet.add(css::PULL);
        }
        if splash {
            sheet.key(css::SPLASH_KEY);
            sheet.add(css::SPLASH);
        }
        let dye = self.base.tint(&mut sheet);
        let bar = self.bar_part(&name, phase, &mut sheet);
        let ready = self.steps.as_ref().map_or(0, |steps| stages(steps, number(self.at), phase).iter().filter(|(_, now)| *now == Phase::Done).count());
        let steps = self.steps_part(phase, &mut sheet);
        let turns = self.turns_part(&mut sheet);
        let log = self.log_part(phase, &mut sheet);
        let full = self.known().is_some_and(|known| known >= 100.0);
        let sign_now = self.sign_part(place, phase, &mut sheet);
        self.base.label = title.filter(|title| !(title.is_empty() && self.name.is_some()));
        if self.name.is_some() && self.base.label.is_none() {
            self.base.label = Some(String::new());
        }
        let (place_told, app_told) = (self.place.is_some(), self.name.is_some());
        let mut heading = self.base.text(&mut sheet);
        if let Some(spot) = number(self.place).filter(|_| phase != Phase::Done) {
            let count = part("span", cx(&["font-semibold leading-none tracking-tight tabular-nums", self.strong(), self.look.pick(PLACES)])).say(format(None, None, self.lang.as_deref(), None).write(spot.max(0.0).round()));
            heading = part("div", "grid justify-items-center gap-1.5").add(heading).add(count);
        }
        if let Some(app) = self.name.take() {
            let version = self.version.take().map(|version| part("span", cx(&["ot-ld-soft text-xs tabular-nums", if self.look.variant.is_none() { MUTED } else { "" }])).say(version));
            let app = part("span", cx(&["ot-ld-name font-semibold tracking-tight", if self.look.variant.is_none() { "text-stone-900 dark:text-white" } else { "" }, self.look.pick(NAMES)])).add(part("span", "").say(app));
            heading = part("div", "grid justify-items-center gap-1").add(app).all(version).add(heading);
        }
        let lines = [self.text.is_some(), self.away == Some(true), place_told, app_told].into_iter().filter(|told| *told).count();
        let timed_words = self.says(phase, timed, heading);
        let mut note = self.note.take();
        if note.is_none() && self.has("payment") && phase == Phase::Busy {
            note = Some(say(self.lang.as_deref(), Say::Keep).into());
        }
        let note = note.filter(|note| !note.is_empty()).map(|note| part("p", cx(&["ot-ld-more flex items-center gap-1.5 text-xs [&_svg]:size-4", self.quiet()])).all(self.has("payment").then(|| sign("inline-flex", icons::lock()))).say(note));
        let steps = steps.map(|steps| {
            if self.has("fold") {
                sheet.add(css::FOLD);
                part("details", "ot-ld-fold ot-ld-more").add(part("summary", self.look.pick(TEXTS)).say(filled(say(self.lang.as_deref(), Say::Of), &[&ready.to_string(), &steps.kids.len().to_string()]))).add(steps)
            } else {
                steps
            }
        });
        let acts = self.acts_part(phase, timed);
        let kids: Vec<Kid<N>> = std::mem::take(&mut self.kids).into_iter().map(Kid::Own).collect();
        let (inside, extra) = if wraps { (kids, Vec::new()) } else { (Vec::new(), kids) };
        let framed = self.has("card") && place != Place::Row;
        let plate = if framed {
            CARD
        } else if self.has("clear") && matches!(place, Place::Over | Place::Window) {
            PLATE
        } else {
            ""
        };
        let box_class = crate::tw(&cx(&["ot-ld-box", plate]), self.box_class.as_deref());
        let mut middle = part("div", box_class);
        let simple = place == Place::Area && !framed && self.drawn_scene().is_none() && !self.has("ai") && own.is_empty() && lines == 0 && bar.is_empty() && steps.is_none() && log.is_none() && turns.is_none() && note.is_none() && acts.is_none() && extra.is_empty();
        if place == Place::Row || simple {
            middle = middle.set("data-ld-row", "");
            sheet.own(".ot-ld-box[data-ld-row]{flex-direction:row;gap:.6em}.ot-ld-box[data-ld-row]>.ot-ld-words{justify-items:start}");
        }
        let tired = sign_now.map(|one| if timed && late.is_some() { part("span", "ot-ld-tired inline-flex").add(one) } else { one });
        middle = middle.all(tired).add(timed_words).all(bar).all(steps).all(log).all(turns).all(note).all(extra).all(acts);
        let key = (!own.is_empty()).then(|| {
            let key = short_hash(&own);
            sheet.own(format!(".ot-ld[data-ld-k=\"{key}\"]{{{own}}}"));
            if let Some(ends) = ends.filter(|_| window) {
                sheet.key(css::HOLD_KEY);
                sheet.add(css::HOLD);
                let name = if sealed { "seal" } else { "hold" };
                sheet.own(format!("@media not print{{:root:has(.ot-ld-held[data-ld-k=\"{key}\"]:not([hidden])){{animation:ot-ld-{name} {}s step-end}}}}", short(ends)));
            }
            key
        });
        let marks = cx(&[
            "ot-ld print:hidden",
            if self.on_dim() { SLATE } else { PAPER },
            &self.root_class(place),
            if gated { "ot-ld-gate" } else { "" },
            if delay > 0.0 { "ot-ld-late" } else { "" },
            if locks { "ot-ld-lock" } else { "" },
            if locks && sealed { "ot-ld-seal" } else { "" },
            if window && !locks { "ot-ld-held" } else { "" },
            if splash { "ot-ld-splash" } else { "" },
            if place == Place::Over { "ot-ld-snug" } else { "" },
            if place == Place::Foot { "ot-ld-foot" } else { "" },
            if place == Place::Pull { "ot-ld-pull" } else { "" },
            if dye.is_some() { "ot-sp-dye" } else { "" },
            if dye.is_some() { MIXES } else { "" },
        ]);
        let mut root = part("div", if wraps { marks.clone() } else { self.look.finish(&marks) })
            .put("data-ld-k", key)
            .put("data-sp-k", dye)
            .put("data-ld-out", masked.map(|(name, _)| name.to_string()))
            .put("data-ld-skin", skin)
            .when(ends.is_some(), "data-ld-ends", "")
            .when(late.is_some(), "data-ld-end", "")
            .when(self.turn == Some(true), "data-ld-turn", "b")
            .when(place == Place::Pull && full, "data-ld-full", "")
            .when(place == Place::Foot, "data-ld-now", phase.name());
        if !wraps {
            root = root.put("id", self.look.id.take());
        }
        if gated && !on {
            root = root.set("hidden", "").set("aria-hidden", "true");
        }
        if self.has("bones") {
            sheet.key(css::STILL);
            sheet.add(css::BONES);
            root = root.add(part("div", "ot-ld-bones").set("aria-hidden", "true").all((0..10).map(|_| part::<N>("i", ""))));
        }
        root = root.add(middle);
        if !wraps {
            root.main = true;
            return root.add(part("style", "").say(sheet.text()));
        }
        sheet.add(css::WRAP);
        let front = part("div", "ot-ld-in").when(on, "inert", "").when(on, "aria-busy", "true").all(inside);
        let mut shell = part("div", self.look.finish("ot-ld-wrap relative min-w-0")).put("id", self.look.id.take()).set("data-ld-out", out).add(front).add(root);
        shell.main = true;
        shell.add(part("style", "").say(sheet.text()))
    }

    fn line(self, mut sheet: Sheet, name: String, on: bool, gated: bool) -> Part<N> {
        sheet.key(css::LINE_KEY);
        sheet.add(css::LINE);
        if gated {
            sheet.add(css::GATE);
        }
        let known = self.part_known();
        let key = known.map(|known| {
            let near = short(known);
            let key = short_hash(&format!("line{near}"));
            sheet.own(format!(".ot-ld-line[data-ld-k=\"{key}\"]{{--ld-v:{near}}}"));
            key
        });
        let class = self.look.finish(&cx(&["ot-ld ot-ld-line print:hidden", if gated { "ot-ld-gate" } else { "" }, &self.root_class(Place::Line)]));
        let mut root = part("div", class).when(known.is_some(), "data-ld-known", "").put("data-ld-k", key).put("id", self.look.id.clone());
        root = match known {
            Some(known) => root.set("role", "progressbar").set("aria-label", name).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", known.round().to_string()),
            None => root.set("role", "status").set("aria-live", "polite").add(part("span", "sr-only").say(name)),
        };
        if gated && !on {
            root = root.set("hidden", "").set("aria-hidden", "true");
        }
        root.main = true;
        root.add(part("i", "").set("aria-hidden", "true")).add(part("style", "").say(sheet.text()))
    }

    pub fn draw(mut self) -> Vec<Part<N>> {
        if self.on_dim() {
            self.look.color = None;
        } else if self.has("tint") && self.look.color.is_some() {
            self.base.label_class = Some(cx(&[self.look.tone().ink, self.base.label_class.as_deref().unwrap_or("")]));
        }
        let words: Vec<&'static str> = self.look.words.iter().copied().filter(|word| !matches!(*word, "overlay" | "below" | "top" | "left" | "inside" | "dim" | "finish" | "inline")).collect();
        self.base.look = Look { color: self.look.color, variant: self.look.variant, size: self.look.size, sized: true, radius: self.look.radius, words, ..Look::default() };
        if self.light() {
            vec![self.plain()]
        } else {
            vec![self.drawn()]
        }
    }
}

fn seconds_long(value: f64) -> f64 {
    (if value >= 1000.0 { value / 1000.0 } else { value }).clamp(0.0, 3600.0)
}

#[macro_export]
macro_rules! loader {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        $p.shown = ::core::option::Option::Some($b.get());
        $crate::__weigh_load!($o free light $p $a)
    }};
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__weigh_load!($o free light $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start loader Loader; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_load {
    ([] $h:ident light $p:ident $a:tt) => { $crate::__shine_draw!($p.draw(), $a) };
    ([] $h:ident told $p:ident $a:tt) => {{
        let __turn = state(false);
        $p.turn = ::core::option::Option::Some(__turn.get());
        let __calls = $p.calls();
        $crate::__glint_live!($p.draw(), $a, move |__act: &$crate::kit::tick::Act| if let $crate::kit::tick::Act::Down(__name) = __act {
            if __name == "retry" {
                __turn.set(!__turn.get());
            }
            __calls.ring(__name);
        })
    }};
    ([{open $v:expr} $($o:tt)*] $h:ident $k:ident $p:ident $a:tt) => {{
        $p.shown = ::core::option::Option::Some($v.get());
        $crate::__weigh_load!([$($o)*] $h $k $p $a)
    }};
    ([(hold) $($o:tt)*] free $k:ident $p:ident $a:tt) => {{
        let __open = $p.shown.unwrap_or(true) && $p.busy.unwrap_or(true);
        let __stay = state($crate::kit::load::Stay::new(__open));
        let (__terms, __focus) = ($p.terms(), $p.focus.take());
        effect(__open, move || {
            let __now = time::now();
            let __was = __stay.get();
            if __open {
                __stay.set($crate::kit::load::Stay { from: __now, ..$crate::kit::load::Stay::new(true) });
            } else if __was.on {
                for (__wait, __next) in __was.leave(__now, __terms) {
                    let __focus = __focus.clone();
                    timer::after(__wait, move || if __stay.get().from == __was.from {
                        __stay.set(__next);
                        if let (false, ::core::option::Option::Some(__id)) = (__next.on, __focus) {
                            page::focus(&__id);
                        }
                    });
                }
            }
        });
        let __held = __stay.get();
        $p.shown = ::core::option::Option::Some(__open || __held.on);
        $p.busy = ::core::option::Option::None;
        if __held.ending && !__open {
            $p.state = ::core::option::Option::Some("done".into());
        }
        $crate::__weigh_load!([$($o)*] held $k $p $a)
    }};
    ([(hold) $($o:tt)*] held $k:ident $p:ident $a:tt) => { $crate::__weigh_load!([$($o)*] held $k $p $a) };
    ([(net) $($o:tt)*] $h:ident $k:ident $p:ident $a:tt) => {{
        $p.away = ::core::option::Option::Some(!online());
        $crate::__weigh_load!([$($o)*] $h $k $p $a)
    }};
    ([$x:ident $($o:tt)*] $h:ident $k:ident $p:ident $a:tt) => { $crate::__weigh_load!([$($o)*] $h told $p $a) };
}
