pub mod forms;
pub mod words;

use super::pace::draw::{curve, number, seconds};
use super::pace::paint::{fine, named, row, short, stops, Dye};
use super::pace::read::{percent, Phase};
use super::pace_css::MIXES;
use super::spin_css as css;
use super::{part, Kid, Part};
use crate::kit::cx;
use crate::kit::feedback::still;
use crate::look::short_hash;
use crate::{Color, Num, Radius, Strs, Variant, Visual};
use css::Sheet;
use forms::{form, Form, FORMS, MOVES};
use words::{say, Say};

props! {
    Spinner [
        "ring", "dots", "bars",
        "arc", "dual", "orbit", "comet", "segments", "petals", "ripple", "pulse", "radar",
        "typing", "chase", "cradle", "grid", "swap", "wave", "equalizer",
        "cube", "flip", "fold", "square", "triangle", "pixel", "stack",
        "morph", "bloom", "orb", "globe", "liquid", "heart", "ball", "infinity", "helix", "atom",
        "clock", "hourglass", "gears", "plane", "sparkle", "signal", "search", "download", "upload", "ascii", "braille",
        "thick", "thin", "flat", "bare", "slow", "fast", "calm", "reverse", "inline",
        "below", "top", "left", "inside", "ellipsis", "elapsed", "shimmer",
        "busy", "done", "failed", "paused", "waiting", "finish", "vivid", "ringed",
        "hold", "overlay", "dim",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "glass", "metal"
    ] {
        label: String,
        label_class: String,
        form: String,
        art_class: String,
        dye: Dye,
        colors: Strs,
        px: Num,
        stroke: Num,
        track: bool,
        every: Num,
        steps: Num,
        curve: String,
        phase: Num,
        delay: Num,
        shown: bool,
        busy: bool,
        value: Num,
        max: Num,
        state: String,
        done_text: String,
        failed_text: String,
        paused_text: String,
        waiting_text: String,
        words: Strs,
        each: Num,
        since: Num,
        icon: Visual,
        src: String,
        motion: String,
        say: String,
        lang: String,
    }
}

macro_rules! inks {
    ($($name:literal $light:literal $dark:literal),* $(,)?) => {
        const INKS: &[(&str, &str)] = &[$(($name, concat!("text-[", $light, "] dark:text-[", $dark, "]"))),*];
    };
}
inks!(
    "ink" "#292524" "#f5f5f4", "slate" "#64748b" "#94a3b8", "gray" "#6b7280" "#9ca3af", "zinc" "#71717a" "#a1a1aa", "neutral" "#737373" "#a3a3a3", "stone" "#78716c" "#a8a29e",
    "red" "#ef4444" "#f05252", "orange" "#e25e00" "#fb7c1c", "amber" "#c77300" "#f9a80f", "yellow" "#b27d00" "#f3c010", "lime" "#549800" "#8fd61d", "green" "#009d37" "#27cb63",
    "emerald" "#009b65" "#12bf86", "teal" "#009786" "#16c0ad", "cyan" "#0094b1" "#0abddb", "sky" "#008fd2" "#15abf0", "blue" "#3b82f6" "#4389f8", "indigo" "#6366f1" "#7175f5",
    "violet" "#8b5cf6" "#9468f8", "purple" "#a855f7" "#ae60f8", "fuchsia" "#d642ec" "#dd55f1", "pink" "#ea4697" "#ee539f", "rose" "#f43f5e" "#f64c69",
);

const TEXTS: [&str; 5] = ["text-xs", "text-xs", "text-sm", "text-base", "text-lg"];
const EMS: [&str; 5] = ["text-[1rem] [--sp-s:.125]", "text-[1.25rem] [--sp-s:.1125]", "text-[2rem] [--sp-s:.0938]", "text-[2.5rem] [--sp-s:.0875]", "text-[3.5rem] [--sp-s:.0804]"];
const REMS: [&str; 5] = ["text-[1rem]", "text-[1.25rem]", "text-[2rem]", "text-[2.5rem]", "text-[3.5rem]"];
const PIXELS: [f64; 5] = [16.0, 20.0, 32.0, 40.0, 56.0];
const SPANS: [&str; 5] = ["size-4", "size-5", "size-8", "size-10", "size-14"];
const PATHS: [(&str, &str, &str); 5] = [
    ("3", "10.5", "M12 1.5A10.5 10.5 0 0 1 21.44 7.4"),
    ("2.7", "10.65", "M12 1.35A10.65 10.65 0 0 1 21.57 7.33"),
    ("2.25", "10.88", "M12 1.12A10.88 10.88 0 0 1 21.77 7.23"),
    ("2.1", "10.95", "M12 1.05A10.95 10.95 0 0 1 21.84 7.2"),
    ("1.93", "11.04", "M12 .96A11.04 11.04 0 0 1 21.92 7.16"),
];
const RING: &str = "shrink-0 animate-spin [animation-duration:4.2s] motion-reduce:animate-pulse motion-reduce:[animation-duration:3s] [&>path]:origin-center [&>path]:animate-[spin_1.5s_cubic-bezier(.5,0,.5,1)_infinite] [&>path]:stroke-[rgb(from_currentColor_r_g_b)] [&>path:nth-of-type(2)]:[animation-delay:-.13s] [&>path:nth-of-type(3)]:[animation-delay:-.26s] motion-reduce:[&>path]:animate-none";
pub const VIVID: [(&str, &str); 2] = [("done", "text-emerald-600 dark:text-emerald-400"), ("fail", "text-red-600 dark:text-red-400")];
const BARE: [&str; 3] = ["neon", "aurora", "holo"];
const END: &str = "<svg class=\"ot-sp-end\" viewBox=\"0 0 24 24\"><circle class=\"ot-sp-rail\" cx=\"12\" cy=\"12\" r=\"10.5\"/></svg>";

pub fn paint(color: Color) -> &'static str {
    let name = named(color).name;
    INKS.iter().find(|(one, _)| *one == name).map_or("", |(_, class)| class)
}

pub fn weight(px: f64) -> f64 {
    0.0625 + 1.0 / px.max(6.0)
}

pub fn drawing<N>(html: &'static str) -> Vec<Kid<N>> {
    let mut open: Vec<Part<N>> = vec![part("svg", "")];
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        if at > 0 {
            if let Some(last) = open.last_mut() {
                last.kids.push(Kid::Text(rest[..at].into()));
            }
        }
        let end = rest.find('>').unwrap_or(rest.len() - 1);
        let tag = &rest[at + 1..end];
        rest = &rest[end + 1..];
        if tag.starts_with('/') {
            if let (Some(done), Some(last)) = (open.pop(), open.last_mut()) {
                last.kids.push(Kid::Part(done));
            }
            continue;
        }
        let shut = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let (name, mut attrs) = tag.split_once(' ').unwrap_or((tag, ""));
        let mut made = part(name, "");
        while let Some((key, after)) = attrs.split_once("=\"") {
            let (value, next) = after.split_once('"').unwrap_or((after, ""));
            made.attrs.push((key.trim(), value.into()));
            attrs = next;
        }
        if shut {
            if let Some(last) = open.last_mut() {
                last.kids.push(Kid::Part(made));
            }
        } else {
            open.push(made);
        }
    }
    open.into_iter().next().map(|all| all.kids).unwrap_or_default()
}

fn worn<N>(part: &mut Part<N>, class: &str) {
    match part.attrs.iter_mut().find(|(name, _)| *name == "class") {
        Some((_, own)) => *own = cx(&[own, class]),
        None => part.attrs.insert(0, ("class", class.into())),
    }
}

pub fn numbered<N>(kids: &mut [Kid<N>]) {
    for (at, kid) in kids.iter_mut().enumerate() {
        if let Kid::Part(part) = kid {
            if let Some(class) = css::INDEX.get(at).filter(|_| matches!(part.tag, "i" | "g")) {
                worn(part, class);
            }
            numbered(&mut part.kids);
        }
    }
}

impl<N> Spinner<N> {
    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn told(&self, what: Say) -> String {
        let own = match what {
            Say::Loading => self.say.clone(),
            Say::Done => self.done_text.clone(),
            Say::Failed => self.failed_text.clone(),
            Say::Paused => self.paused_text.clone(),
            Say::Waiting => self.waiting_text.clone(),
            _ => None,
        };
        own.unwrap_or_else(|| say(self.lang.as_deref(), what).into())
    }

    pub fn known(&self) -> Option<f64> {
        let top = number(self.max).filter(|max| *max > 0.0).unwrap_or(100.0);
        number(self.value).map(|value| (value / top * 100.0).clamp(0.0, 100.0))
    }

    pub fn stated(&self) -> bool {
        self.state.is_some() || self.value.is_some() || ["done", "failed", "paused", "waiting"].iter().any(|word| self.has(word))
    }

    pub fn stage(&self) -> Phase {
        let word = || [("failed", Phase::Fail), ("done", Phase::Done), ("paused", Phase::Pause), ("waiting", Phase::Wait)].into_iter().find(|(word, _)| self.has(word)).map(|(_, phase)| phase);
        match self.state.as_deref().and_then(Phase::named).or_else(word) {
            Some(phase) if !matches!(phase, Phase::Run | Phase::Busy) => phase,
            Some(Phase::Busy) => Phase::Busy,
            _ => match self.known() {
                Some(value) if value >= 100.0 && self.has("finish") => Phase::Done,
                Some(_) => Phase::Run,
                None => Phase::Busy,
            },
        }
    }

    pub fn skin(&self) -> Option<&'static str> {
        let glass = self.look.variant == Some(Variant::Glass) && self.look.color.is_none();
        css::SKINS.into_iter().map(|(name, _)| name).find(|skin| self.has(skin)).or(glass.then_some("glass"))
    }

    fn asked(&self) -> Option<&'static Form> {
        self.form.as_deref().and_then(form).or_else(|| FORMS.iter().find(|form| self.has(form.name)))
    }

    pub fn shape(&self) -> &'static Form {
        let plain = || {
            let wanted = match self.skin() {
                Some("aurora" | "holo") => "comet",
                Some("terminal") => "braille",
                _ if self.look.variant == Some(Variant::Gradient) => "comet",
                _ => "ring",
            };
            form(wanted).unwrap_or(&FORMS[0])
        };
        self.asked().unwrap_or_else(plain)
    }

    fn owned(&self) -> bool {
        self.icon.is_some() || self.src.is_some()
    }

    fn light(&self) -> bool {
        let words = self.look.words.iter().all(|word| matches!(*word, "ring" | "inline" | "below" | "top" | "left"));
        let strings = [&self.form, &self.art_class, &self.curve, &self.state, &self.src, &self.motion];
        let numbers = [&self.px, &self.stroke, &self.every, &self.steps, &self.phase, &self.delay, &self.value];
        words
            && matches!(self.look.variant, None | Some(Variant::Link))
            && strings.iter().all(|one| one.is_none())
            && numbers.iter().all(|one| one.is_none())
            && self.dye.is_none()
            && self.colors.is_none()
            && self.words.is_none()
            && self.icon.is_none()
            && self.track.is_none()
            && self.busy.is_none()
            && self.shown.is_none()
            && self.kids.is_empty()
    }

    fn step(&self) -> usize {
        self.look.pick([0, 1, 2, 3, 4])
    }

    fn frame(&self) -> String {
        let color = if self.skin().is_some_and(|skin| matches!(skin, "terminal" | "paper" | "metal")) && self.look.color.is_none() { "" } else { self.look.color.map_or("", paint) };
        let place = if self.has("inline") {
            "inline-flex items-center gap-[.4em] align-[-.18em]"
        } else if self.has("below") {
            "inline-flex flex-col items-center gap-2.5 text-center align-middle"
        } else if self.has("top") {
            "inline-flex flex-col-reverse items-center gap-2.5 text-center align-middle"
        } else if self.has("left") {
            "inline-flex flex-row-reverse items-center gap-2.5 align-middle"
        } else {
            "inline-flex items-center gap-2.5 align-middle"
        };
        cx(&[place, color])
    }

    fn ink(&self) -> &'static str {
        let own = self.look.class.as_deref().is_some_and(|class| class.contains("text-"));
        let plated = self.skin().is_some() || !matches!(self.look.variant, None | Some(Variant::Link | Variant::Gradient | Variant::Glow));
        if own || plated { "" } else { self.look.color.map_or("", |color| color.tone().text) }
    }

    pub fn label_classes(&self) -> String {
        let size = if self.has("inline") { "" } else { self.look.pick(TEXTS) };
        let own = self.look.class.as_deref().is_some_and(|class| class.contains("text-"));
        let color = if own { "" } else { self.look.color.map_or("", |color| color.tone().text) };
        crate::tw(&cx(&["font-medium", size, color]), self.label_class.as_deref())
    }

    pub fn ring(&self) -> Part<N> {
        let small = self.has("inline");
        let step = if small { 0 } else { self.step() };
        let (wide, radius, path) = PATHS[step];
        let span = if small { "size-[1.1em]" } else { SPANS[step] };
        let arc = || part("path", "").set("d", path);
        part("svg", cx(&[span, RING]))
            .set("viewBox", "0 0 24 24")
            .set("fill", "none")
            .set("stroke", "currentColor")
            .set("stroke-width", wide)
            .set("stroke-linecap", "round")
            .set("aria-hidden", "true")
            .add(part("circle", "opacity-[.17]").set("cx", "12").set("cy", "12").set("r", radius))
            .add(arc())
            .add(arc())
            .add(arc())
    }

    fn plain(&mut self) -> Part<N> {
        let class = self.look.finish(&self.frame());
        let mut root = part("span", class).set("role", "status").put("id", self.look.id.take()).add(self.ring());
        root.main = true;
        let words = match self.label.take() {
            Some(label) => part("span", self.label_classes()).say(label),
            None => part("span", "sr-only").say(self.told(Say::Loading)),
        };
        root.add(words)
    }

    fn dyes(&self) -> Vec<Dye> {
        match &self.colors {
            Some(list) => stops(list),
            None if self.look.variant == Some(Variant::Gradient) => {
                let base = self.dye.unwrap_or_else(|| Dye::of(self.look.color_or(Color::Indigo)));
                vec![base, base.turned(42.0), base.turned(84.0)]
            }
            None => Vec::new(),
        }
    }

    pub fn art(&mut self, sheet: &mut Sheet) -> Part<N> {
        let shape = self.shape();
        let owned = self.owned();
        let ringed = self.has("ringed") || owned && self.asked().is_some();
        let name = if owned && !ringed { "own" } else { shape.name };
        let me = format!(".ot-sp-a[data-sp={name}]");
        sheet.add(css::BASE);
        if name != "own" {
            if shape.html.contains("<g>") {
                sheet.add(css::DRAWS);
            }
            sheet.own(shape.css.replace('&', &me));
        }
        let small = self.has("inline");
        let px = number(self.px).filter(|px| *px > 0.0).map(|px| px.clamp(8.0, 1200.0));
        let mut vars = String::new();
        let mut var = |name: &str, value: String| vars.push_str(&format!("{name}:{value};"));
        let wide = px.unwrap_or(if small { 16.0 } else { PIXELS[self.step()] });
        let bold = if self.has("thick") { 1.5 } else if self.has("thin") { 0.62 } else { 1.0 };
        let stroke = number(self.stroke).filter(|stroke| *stroke > 0.0).map(|stroke| (stroke / wide).min(0.5));
        let tuned = stroke.is_some() || bold != 1.0 || px.is_some();
        if tuned {
            var("--sp-s", short(stroke.unwrap_or(weight(wide) * bold)));
        }
        if let Some(px) = px {
            var("font-size", format!("{}px", short(px)));
        }
        let size = match (px, small, tuned) {
            (Some(_), ..) => "",
            (_, true, true) => "text-[1.1em]",
            (_, true, false) => "text-[1.1em] [--sp-s:.125]",
            (_, _, true) => self.look.pick(REMS),
            _ => self.look.pick(EMS),
        };
        if let Some(every) = number(self.every).filter(|every| *every > 0.0) {
            var("--sp-t", format!("{}s", short(seconds(every))));
        }
        if let Some(phase) = number(self.phase) {
            var("--sp-h", short(-phase.rem_euclid(1.0)));
        }
        let bend = number(self.steps).filter(|steps| *steps >= 1.0).map(|steps| format!("steps({})", steps.min(120.0).round())).or_else(|| self.curve.as_deref().and_then(curve));
        if let Some(bend) = bend {
            var("--sp-bend", bend);
        }
        if self.has("reverse") {
            var("--sp-way", "reverse".into());
        }
        if self.has("flat") {
            var("--sp-cap", "butt".into());
        }
        if self.has("bare") || self.track == Some(false) {
            var("--sp-f", "transparent".into());
        }
        let dyes = self.dyes();
        let mut more = String::new();
        if let Some(first) = dyes.first() {
            var("--mt-t", "var(--mt-n)".into());
            var("color", first.css());
            if name == "comet" {
                let last = dyes.last().map(|dye| dye.css()).unwrap_or_default();
                var("--sp-mix", format!("transparent 3%,{}", row(&fine(&dyes), 24.0, 100.0)));
                var("--sp-tip", last);
            }
            if name == "orb" {
                for (at, dye) in dyes.iter().skip(1).take(3).enumerate() {
                    var(&format!("--sp-o{}", at + 1), dye.css());
                }
            }
        }
        let key = if vars.is_empty() { None } else { Some(short_hash(&format!("{vars}{name}{}", dyes.len()))) };
        if let Some(key) = &key {
            let mine = format!(".ot-sp-a.ot-sp-a[data-sp-k=\"{key}\"]");
            if dyes.len() > 1 && !matches!(name, "comet" | "orb") {
                let (kid, first) = match name {
                    "ring" => ("circle", 2),
                    "hourglass" | "search" => ("g g", 1),
                    _ if shape.html.contains("<i") => ("i", 1),
                    _ => ("g", 1),
                };
                more = dyes.iter().enumerate().skip(1).map(|(at, dye)| format!("{mine} {kid}:nth-child({}n+{}){{color:{}}}", dyes.len(), at + first, dye.css())).collect();
            }
            sheet.own(format!("{mine}{{{vars}}}{more}"));
        }
        let pace = ["slow", "fast", "calm"].into_iter().find(|word| self.has(word));
        if let Some((_, rule)) = css::PACES.iter().find(|(word, _)| Some(*word) == pace) {
            sheet.add(rule);
        }
        let skin = self.skin();
        let plated = skin.is_some_and(|skin| !BARE.contains(&skin));
        let look = match self.look.variant {
            None | Some(Variant::Link | Variant::Gradient | Variant::Glow) => None,
            Some(_) if skin.is_some() => None,
            Some(look) => Some(look),
        };
        let lit = if self.look.variant == Some(Variant::Glow) { "[filter:drop-shadow(0_0_.22em_currentColor)]" } else { "" };
        let mixes = if dyes.is_empty() && self.dye.is_none() && !matches!(skin, Some("clay" | "crystal")) { "" } else { MIXES };
        let outer = look.is_none() && !plated;
        let stated = self.stated();
        let stage = self.stage();
        let tint = if self.has("vivid") { VIVID.iter().find(|(name, _)| *name == stage.name()).map_or("", |(_, class)| class) } else { "" };
        let class = cx(&["ot-sp-a", if outer { size } else { "" }, if outer { mixes } else { "" }, lit, tint]);
        let mut art = part("span", if outer { crate::tw(&class, self.art_class.as_deref()) } else { class })
            .set("data-sp", name)
            .set("aria-hidden", "true")
            .put("data-sp-k", key.clone())
            .put("data-sp-q", pace.map(String::from))
            .when(ringed && owned, "data-sp-ringed", "")
            .put("data-sp-skin", skin.filter(|_| outer).map(String::from));
        if stated {
            art = art.set("data-sp-now", stage.name()).when(self.known().is_some() && stage == Phase::Pause, "data-sp-known", "");
        }
        if name != "own" {
            let mut parts = drawing(shape.html);
            if shape.css.contains("var(--i)") {
                numbered(&mut parts);
            }
            if stated {
                parts.iter_mut().for_each(|kid| if let Kid::Part(part) = kid { worn(part, "ot-sp-go") });
            }
            art = art.all(parts);
        }
        if owned {
            art = self.held(art, ringed, sheet);
        }
        if stated {
            sheet.key(css::END_KEY);
            sheet.add(css::END);
            art = self.ending(art, stage, wide);
        }
        if self.has("inside") {
            if let Some(label) = self.label.clone() {
                sheet.add(css::END);
                art = art.add(part("span", cx(&["ot-sp-no", self.ink()])).when(label.chars().count() > 2, "data-sp-long", "").say(label));
            }
        }
        if let Some((_, rule)) = css::SKINS.into_iter().find(|(name, _)| Some(*name) == skin) {
            sheet.add(css::PLATE);
            sheet.add(rule);
        }
        if outer {
            return art;
        }
        let round = self.look.radius.unwrap_or(Radius::Full).class();
        let coat = match (skin, look) {
            (Some(_), _) => cx(&["ot-sp-skin", if self.look.radius.is_some() { round } else { "" }, if skin == Some("terminal") { "font-mono" } else { "" }]),
            (_, Some(look)) => cx(&["inline-grid shrink-0 place-items-center p-[.42em]", round, &still(&look.paint(self.look.tone()))]),
            _ => String::new(),
        };
        let class = cx(&[&coat, size, mixes]);
        let scaled = px.map(|px| {
            let key = short_hash(&format!("plate{px}"));
            sheet.own(format!(".ot-sp-of[data-sp-k=\"{key}\"]{{font-size:{}px}}.ot-sp-of>.ot-sp-a.ot-sp-a{{font-size:1em}}", short(px)));
            key
        });
        let class = if scaled.is_some() { cx(&["ot-sp-of", &class]) } else { class };
        part("span", crate::tw(&class, self.art_class.as_deref())).put("data-sp-skin", skin.map(String::from)).put("data-sp-k", scaled).add(art)
    }

    fn held(&mut self, art: Part<N>, ringed: bool, sheet: &mut Sheet) -> Part<N> {
        sheet.add(css::OWN);
        let own = self.motion.as_deref().map(str::trim).map(str::to_ascii_lowercase);
        let motion = own.as_deref().and_then(|own| MOVES.into_iter().find(|one| *one == own)).or((!ringed && own.is_none()).then_some("spin"));
        let rule = match motion {
            Some("spin") => "--a:~spin;--n:1.5s;--e:cubic-bezier(.5,.1,.45,.95)",
            Some("beat") => "--a:~beat;--n:1.25s",
            Some("float") => "--a:~drift;--n:2.4s",
            Some("swing") => "--a:~swing;--n:1.7s;transform-origin:50% 0",
            Some("breathe") => "--a:~swell;--n:2.6s",
            Some("flip") => "--a:~tip;--n:1.9s",
            Some("bounce") => "--a:~jump;--n:.85s;transform-origin:50% 100%",
            _ => "",
        };
        if let (Some(motion), false) = (motion, rule.is_empty()) {
            sheet.own(format!(".ot-sp-a[data-sp-m={motion}] .ot-sp-own{{{rule}}}"));
        }
        if motion == Some("draw") {
            sheet.key(css::DRAW_KEY);
            sheet.add(css::DRAWN);
        }
        let art = art.put("data-sp-m", motion.map(String::from));
        let core = part("span", if self.stated() { "ot-sp-own ot-sp-go" } else { "ot-sp-own" });
        art.add(match (self.src.take(), self.icon.take()) {
            (Some(src), _) => core.add(part("img", "").set("src", src).set("alt", "").set("loading", "eager")),
            (_, Some(Visual::Text(text))) => core.add(part("span", "").say(text)),
            (_, Some(icon)) => core.add(Kid::from(icon)),
            _ => core,
        })
    }

    fn ending(&self, art: Part<N>, stage: Phase, wide: f64) -> Part<N> {
        let value = match stage {
            Phase::Done | Phase::Fail => 100.0,
            Phase::Wait | Phase::Busy => 0.0,
            _ => self.known().unwrap_or(0.0),
        };
        let mut end = drawing(END);
        if let Some(Kid::Part(svg)) = end.first_mut() {
            svg.kids.push(Kid::Part(
                part("circle", "").set("cx", "12").set("cy", "12").set("r", "10.5").set("pathLength", "100").set("stroke-dasharray", format!("{} 200", short(value.max(0.01)))).set("opacity", if value > 0.0 { "1" } else { "0" }),
            ));
            for (class, path) in [("ot-sp-ok", "M7.4 12.500l3.100 3.100l6.100-6.800"), ("ot-sp-bad", "M8.500 8.500l7 7M15.500 8.500l-7 7"), ("ot-sp-hold", "M9.600 8.600v6.800M14.400 8.600v6.800")] {
                svg.kids.push(Kid::Part(part("path", class).set("pathLength", "1").set("d", path)));
            }
        }
        let number = (self.value.is_some() && wide >= 28.0 && !self.has("inside")).then(|| part("span", cx(&["ot-sp-no", self.ink()])).say(percent(value, &Default::default()).trim_end_matches('%')));
        art.all(end).all(number)
    }

    pub fn text(&mut self, sheet: &mut Sheet) -> Part<N> {
        let stage = self.stage();
        let label = self.label.take();
        let (now, kind) = match stage {
            Phase::Done => (self.done_text.clone().or_else(|| label.clone()), Say::Done),
            Phase::Fail => (self.failed_text.clone().or_else(|| label.clone()), Say::Failed),
            Phase::Pause => (self.paused_text.clone().or_else(|| label.clone()), Say::Paused),
            Phase::Wait => (self.waiting_text.clone().or_else(|| label.clone()), Say::Waiting),
            _ => (label.clone(), Say::Loading),
        };
        let moving = matches!(stage, Phase::Busy | Phase::Run);
        let class = self.label_classes();
        let row = self.words.as_ref().filter(|row| moving && row.len() > 1);
        let shine = |sheet: &mut Sheet| {
            sheet.key(css::SHINE_KEY);
            sheet.add(css::SHINE);
        };
        let mut told = Vec::new();
        let seen = match (row, now) {
            (Some(row), _) => {
                let count = row.len().min(12);
                sheet.add(css::TURNS);
                sheet.own(css::turns(count));
                told.push(part("span", "sr-only").say(label.unwrap_or_else(|| self.told(Say::Loading))));
                let shines = self.has("shimmer");
                if shines {
                    shine(sheet);
                }
                let each = number(self.each).filter(|each| *each > 0.0).map(|each| {
                    let time = short(seconds(each).max(0.4));
                    let key = short_hash(&format!("each{time}"));
                    sheet.own(format!(".ot-sp-turns[data-sp-each=\"{key}\"]{{--sp-each:{time}s}}"));
                    key
                });
                Some(part("span", cx(&["ot-sp-turns", &class])).set("data-sp-n", count.to_string()).put("data-sp-each", each).set("aria-hidden", "true").all(row.iter().take(count).map(|word| {
                    let one = part("span", "");
                    if shines { one.add(part("span", "ot-sp-shine").say(word.as_str())) } else { one.say(word.as_str()) }
                })))
            }
            (None, Some(text)) if !text.trim().is_empty() && !self.has("inside") => {
                let dotted = moving && self.has("ellipsis");
                let text = if dotted { text.trim_end_matches(['…', '.', ' ']).to_string() } else { text };
                let class = if moving && self.has("shimmer") {
                    shine(sheet);
                    cx(&["ot-sp-shine", &class])
                } else {
                    class.clone()
                };
                let mut words = part("span", class).say(text);
                if dotted {
                    sheet.key(css::DOTTED_KEY);
                    sheet.add(css::DOTTED);
                    words = words.add(part("span", "ot-sp-el").set("aria-hidden", "true").all((0..3).map(|_| part::<N>("i", "").say("."))));
                }
                Some(words)
            }
            (None, text) => {
                told.push(part("span", "sr-only").say(text.filter(|text| !text.trim().is_empty()).unwrap_or_else(|| self.told(kind))));
                None
            }
        };
        let clock = (moving && self.has("elapsed")).then(|| {
            sheet.key(css::SECONDS_KEY);
            sheet.add(css::SECONDS);
            let from = number(self.since).filter(|since| *since > 0.0).map(|since| {
                let time = short(since);
                let key = short_hash(&format!("since{time}"));
                sheet.own(format!(".ot-sp-sec[data-sp-from=\"{key}\"]{{--sp-from:-{time}s}}"));
                key
            });
            part("span", crate::tw(&class, Some("ot-sp-sec font-normal"))).put("data-sp-from", from).set("aria-hidden", "true")
        });
        let all: Vec<Part<N>> = told.into_iter().chain(seen).chain(clock).collect();
        let mut all = all;
        if all.len() == 1 {
            all.remove(0)
        } else {
            part("span", "inline-flex items-baseline gap-2").all(all)
        }
    }

    pub fn tint(&self, sheet: &mut Sheet) -> Option<String> {
        let dye = self.dye.or_else(|| self.dyes().first().copied())?;
        let key = short_hash(&dye.css());
        sheet.own(format!(".ot-sp-dye[data-sp-k=\"{key}\"]{{--mt-t:var(--mt-n);color:{}}}.ot-sp-dye[data-sp-k=\"{key}\"]>:not(.ot-sp-a,.ot-sp-skin),.ot-sp-dye[data-sp-k=\"{key}\"]>.ot-sp-a .ot-sp-no{{color:{}}}", dye.css(), dye.deep().css()));
        Some(key)
    }

    fn waits(&self, sheet: &mut Sheet) -> Option<String> {
        let delay = number(self.delay).filter(|delay| *delay > 0.0)?;
        let key = short_hash(&format!("wait{delay}"));
        sheet.key(css::LATE_KEY);
        sheet.add(css::LATE);
        sheet.own(format!(".ot-sp-late[data-sp-wait=\"{key}\"]{{--sp-wait:{}s}}", short(delay / 1000.0)));
        Some(key)
    }

    fn drawn(&mut self) -> Part<N> {
        let mut sheet = Sheet::default();
        let stage = self.stage();
        let swaps = !self.kids.is_empty();
        if swaps && !self.look.sized && self.px.is_none() {
            self.look.words.push("inline");
        }
        let on = self.busy.unwrap_or(true) && self.shown.unwrap_or(true);
        let gated = !swaps && (self.shown.is_some() || self.busy.is_some());
        let late = self.waits(&mut sheet);
        let dye = self.tint(&mut sheet);
        let known = self.known().filter(|_| stage == Phase::Run);
        let name = self.label.clone().unwrap_or_else(|| self.told(Say::Loading));
        let art = self.art(&mut sheet);
        let words = self.text(&mut sheet);
        let cover = if self.has("overlay") { "absolute inset-0 z-10 flex items-center justify-center rounded-[inherit] bg-white/65 dark:bg-stone-950/60" } else { "" };
        let marks = |root: Part<N>| root.put("data-sp-k", dye.clone()).put("data-sp-wait", late.clone());
        let extra = cx(&[if dye.is_some() { "ot-sp-dye" } else { "" }, if dye.is_some() { MIXES } else { "" }, if late.is_some() { "ot-sp-late" } else { "" }]);
        let role = |root: Part<N>| match known {
            Some(value) => root.set("role", "progressbar").set("aria-label", name.clone()).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", value.round().to_string()),
            None => root.set("role", "status"),
        };
        let mut root = if swaps {
            sheet.add(css::SWAP);
            let kids = std::mem::take(&mut self.kids);
            let class = self.look.finish("ot-sp-swap relative inline-grid items-center align-middle");
            let front = part("span", "ot-sp-in").when(on, "inert", "").all(kids.into_iter().map(Kid::Own));
            let sign = role(marks(part("span", cx(&["ot-sp-up", &self.frame(), &extra])))).when(!on, "data-sp-off", "");
            let sign = if on { sign.add(art).add(words) } else { sign.add(art).add(words.set("aria-hidden", "true")) };
            part("span", class).set("aria-busy", if on { "true" } else { "false" }).when(self.has("dim"), "data-sp-dim", "").add(front).add(sign)
        } else {
            let gate = if gated {
                sheet.add(css::GATE);
                "ot-sp-gate"
            } else {
                ""
            };
            let class = self.look.finish(&cx(&[&crate::tw(&self.frame(), Some(cover)), &extra, gate]));
            let root = role(marks(part("span", class)));
            let root = match (gated && !on, self.has("hold")) {
                (true, true) => root.set("data-sp-off", "").set("aria-hidden", "true"),
                (true, false) => root.set("hidden", "").set("aria-hidden", "true"),
                _ => root,
            };
            root.add(art).add(words)
        };
        root = root.put("id", self.look.id.take());
        root.main = true;
        if sheet.empty() { root } else { root.add(part("style", "").say(sheet.text())) }
    }

    pub fn draw(mut self) -> Vec<Part<N>> {
        vec![if self.light() { self.plain() } else { self.drawn() }]
    }
}

#[macro_export]
macro_rules! spinner {
    (@view $p:ident $a:tt [] []) => { $crate::__shine_draw!($p.draw(), $a) };
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        $p.busy = ::core::option::Option::Some($b.get());
        $crate::spinner!(@view $p $a [] $o)
    }};
    (@view $p:ident $a:tt [] [$o:expr]) => {{
        $p.shown = ::core::option::Option::Some($o.get());
        $crate::spinner!(@view $p $a [] [])
    }};
    ($($t:tt)*) => { $crate::__go!(@start spinner Spinner; $($t)*) };
}
