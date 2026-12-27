use super::{drawn, glyph, Dot, Glyph, Now, Part, SHAPES};
use crate::kit::tick::{part, Kid};
use crate::kit::{cx, number};
use crate::Color;

const BARS: [&str; 5] = ["h-2 w-2.5", "h-2.5 w-[12.5px]", "h-3 w-[15px]", "h-4 w-5", "h-5 w-[25px]"];
const ARCS: [&str; 5] = ["h-[9px] w-3", "h-[10.5px] w-3.5", "h-3 w-4", "h-[15px] w-5", "h-[18px] w-6"];
const CELL: [&str; 5] = ["h-2.5 w-[21px]", "h-[11px] w-[23px]", "h-3 w-[25px]", "h-4 w-[33px]", "h-5 w-[42px]"];
const RING: [&str; 5] = ["size-3.5", "size-4", "size-5", "size-6", "size-9"];
const LAMP: [&str; 5] = ["size-1.5", "size-2", "size-2.5", "size-3", "size-4"];
const LINK: [&str; 5] = ["w-1.5", "w-2", "w-2.5", "w-3", "w-4"];
const EASE: &str = "transition-all duration-500 ease-out motion-reduce:transition-none";
const BOLT: &str = "M12 1.5 7.4 6.7h3.1L9.6 10.6l4.7-5.3h-3.1Z";
const UP: &str = "M6 1.2 11 9.4c.3.6 0 1.1-.6 1.1H1.6C1 10.5.7 10 1 9.4Z";
const FLAT: &str = "M1.6 4.8h8.8a1.2 1.2 0 0 1 0 2.4H1.6a1.2 1.2 0 0 1 0-2.4Z";

fn frame<N>(class: &str, view: &str) -> Part<N> {
    part("svg", cx(&["overflow-visible", class])).set("viewBox", view).set("aria-hidden", "true")
}

fn block<N>(class: String, x: f64, y: f64, wide: f64, tall: f64, round: f64) -> Part<N> {
    let mut made = part("rect", class);
    for (name, value) in [("x", x), ("y", y), ("width", wide), ("height", tall), ("rx", round)] {
        made = made.set(name, number(value));
    }
    made
}

impl<N> Dot<N> {
    fn share(&self) -> f64 {
        let level = self.level.map_or(0.0, |level| level.get());
        let level = if level.is_nan() { 0.0 } else { level };
        if level > 1.0 { level / 100.0 } else { level }.clamp(0.0, 1.0)
    }

    fn charge(&self) -> f64 {
        let charge = self.battery.map_or(0.0, |charge| charge.get());
        if charge.is_nan() { 0.0 } else { charge.clamp(0.0, 100.0) }
    }

    fn bars(&self) -> usize {
        self.signal.map_or(0.0, |signal| signal.get()).clamp(0.0, 4.0).round() as usize
    }

    fn limits(&self) -> (f64, f64) {
        let limits = self.limits.as_ref();
        let at = |at: usize, usual| limits.and_then(|all| all.0.get(at).copied()).unwrap_or(usual);
        (at(0, 100.0), at(1, 300.0))
    }

    fn pace(&self) -> usize {
        let (good, fair) = self.limits();
        match self.latency.map_or(f64::NAN, |ms| ms.get()) {
            ms if ms <= good => 0,
            ms if ms <= fair => 1,
            _ => 2,
        }
    }

    pub(super) fn gauge_color(&self) -> Option<Color> {
        if self.signal.is_some() {
            return Some([Color::Stone, Color::Red, Color::Amber, Color::Emerald, Color::Emerald][self.bars()]);
        }
        if self.battery.is_some() {
            let charge = self.charge();
            return Some(if self.has("charging") || charge > 40.0 { Color::Emerald } else if charge > 20.0 { Color::Amber } else { Color::Red });
        }
        if self.latency.is_some() {
            return Some([Color::Emerald, Color::Amber, Color::Red][self.pace()]);
        }
        let trend = self.trend?.get();
        Some(match (trend > 0.0) != self.has("lower") {
            _ if trend == 0.0 || trend.is_nan() => Color::Stone,
            true => Color::Emerald,
            false => Color::Red,
        })
    }

    pub(super) fn value(&self) -> Option<String> {
        let unit = |usual: &str| self.suffix.clone().unwrap_or_else(|| usual.into());
        if let Some(ms) = self.latency {
            return Some(if ms.get().is_nan() { "–".into() } else { format!("{ms}{}", unit(" ms")) });
        }
        if let Some(trend) = self.trend {
            return Some(format!("{}{}{}", if trend.get() > 0.0 { "+" } else { "" }, trend, unit("%")).replace('-', "−"));
        }
        let percent = self.has("percent");
        if self.battery.is_some() {
            return percent.then(|| format!("{}%", number(self.charge().round())));
        }
        (percent && self.level.is_some()).then(|| format!("{}%", number((self.share() * 100.0).round())))
    }

    pub(super) fn gauge(&self) -> Option<(Part<N>, String)> {
        let (words, tone) = (self.words(), self.tone());
        if self.signal.is_some() {
            let have = self.bars();
            let name = [("signal 0", "No signal"), ("signal 1", "Weak signal"), ("signal 2", "Fair signal"), ("signal 3", "Good signal"), ("signal 4", "Full signal")][have];
            let drawn = if self.has("wifi") { self.arcs(have) } else { self.poles(have) };
            return Some((drawn, words.word(name.0, name.1)));
        }
        if self.battery.is_some() {
            let charge = self.charge();
            let mut say = words.fill("battery", "Battery {}%", number(charge.round()));
            if self.has("charging") {
                say = format!("{say}, {}", words.word("charging", "charging"));
            }
            return Some((self.cell(charge), say));
        }
        if self.level.is_some() {
            let share = number((self.share() * 1000.0).round() / 10.0);
            let circle = |class: String| part("circle", class).set("cx", "10").set("cy", "10").set("r", "8.4").set("fill", "none").set("stroke-width", "3.2");
            let arc = circle(cx(&[tone.stroke, EASE, if share == "0" { "opacity-0" } else { "" }])).set("pathLength", "100").set("stroke-dasharray", format!("{share} 100")).set("stroke-linecap", "round");
            let ring = frame(self.look.pick(RING), "0 0 20 20").add(circle("stroke-current opacity-15".into())).add(arc);
            return Some((part("span", "relative inline-flex shrink-0 -rotate-90").add(ring), words.fill("level", "{}%", number((self.share() * 100.0).round()))));
        }
        if self.trend.is_some() {
            let trend = self.trend.map_or(0.0, |trend| trend.get());
            let (path, turn, name) = match trend {
                trend if trend > 0.0 => (UP, "", ("rising", "Up")),
                trend if trend < 0.0 => (UP, "rotate-180", ("falling", "Down")),
                _ => (FLAT, "", ("steady", "No change")),
            };
            let arrow = drawn(path, cx(&["size-full transition duration-300", tone.svg_fill, turn]));
            return Some((part("span", cx(&["relative inline-flex shrink-0", self.look.pick(["size-2", "size-2.5", "size-2.5", "size-3", "size-3.5"])])).add(arrow), words.word(name.0, name.1)));
        }
        if self.has("traffic") {
            let state = self.state().unwrap_or_else(|| words.state("ok"));
            let lit = match super::health(state.key) {
                "ok" => 2,
                "slow" | "repair" => 1,
                "down" => 0,
                _ => 3,
            };
            let lamps = [Color::Red, Color::Amber, Color::Emerald].into_iter().enumerate().map(|(at, color)| {
                let tone = color.tone();
                let paint = if at == lit { cx(&[tone.fill, tone.text, "shadow-[0_0_0.45rem_currentColor,inset_0_1px_1px_rgb(255_255_255/0.55)]"]) } else { "bg-white/15".into() };
                part("i", cx(&["rounded-full transition-colors duration-300", self.look.pick(LAMP), &paint]))
            });
            let case = part("span", "inline-flex shrink-0 items-center gap-1 rounded-full bg-stone-900 p-1 ring-1 ring-white/15").all(lamps);
            return Some((case, state.say));
        }
        self.steps.as_ref().map(|steps| {
            let all: Vec<(String, Now)> = steps.0.iter().map(|step| (step.name.clone(), words.stage(&step.status))).collect();
            let told: Vec<String> = all.iter().map(|(name, now)| if name.is_empty() { now.say.clone() } else { format!("{name}: {}", now.say) }).collect();
            let mut line = part("span", "inline-flex shrink-0 items-center gap-0.5");
            for (at, (_, now)) in all.iter().enumerate() {
                if at > 0 {
                    let done = all[at - 1].1.key == "passing";
                    line = line.add(part("i", cx(&["h-0.5 rounded-full", self.look.pick(LINK), if done { "bg-emerald-500" } else { "bg-current opacity-20" }])));
                }
                line = line.add(glyph(now, now.color.tone(), self.look.pick(SHAPES)).set("title", told[at].clone()));
            }
            (line, told.join(", "))
        })
    }

    fn poles(&self, have: usize) -> Part<N> {
        let tone = self.tone();
        let bars = (0..4).map(|at| {
            let tall = 3.0 * (at as f64 + 1.0);
            block(cx(&[if at < have { tone.svg_fill } else { "fill-current opacity-20" }, EASE]), 4.0 * at as f64, 12.0 - tall, 3.0, tall, 1.0)
        });
        part("span", "relative inline-flex shrink-0").add(frame(self.look.pick(BARS), "0 0 15 12").all(bars))
    }

    fn arcs(&self, have: usize) -> Part<N> {
        let tone = self.tone();
        let paint = |at: usize, on: &str, off: &str| cx(&[if at < have { on } else { off }, EASE]);
        let point = part("circle", paint(0, tone.svg_fill, "fill-current opacity-20")).set("cx", "8").set("cy", "10.6").set("r", "1.4");
        let arcs = ["M5.2 7.9a4 4 0 0 1 5.6 0", "M3 5.6a7.1 7.1 0 0 1 10 0", "M.9 3.4a10.1 10.1 0 0 1 14.2 0"]
            .into_iter()
            .enumerate()
            .map(|(at, path)| part("path", paint(at + 1, tone.stroke, "stroke-current opacity-20")).set("d", path).set("fill", "none").set("stroke-width", "1.7").set("stroke-linecap", "round"));
        part("span", "relative inline-flex shrink-0").add(frame(self.look.pick(ARCS), "0 0 16 12").add(point).all(arcs))
    }

    fn cell(&self, charge: f64) -> Part<N> {
        let case = block("fill-none stroke-current opacity-40".into(), 0.5, 0.5, 21.0, 11.0, 3.4);
        let cap = part("path", "fill-current opacity-40").set("d", "M23 4.2v3.6a2 2 0 0 0 0-3.6Z");
        let charging = self.has("charging");
        let fill = block(cx(&[self.tone().svg_fill, EASE, if charging { "ot-dt-charge" } else { "" }]), 2.0, 2.0, if charge > 0.0 { (charge * 0.18).max(1.5) } else { 0.0 }, 8.0, 2.0);
        let mut drawing = frame(self.look.pick(CELL), "0 0 25 12").add(case).add(cap).add(fill);
        if charging {
            drawing = drawing.add(part("path", "fill-stone-950 stroke-white [stroke-width:1.4] [paint-order:stroke] dark:fill-white dark:stroke-stone-900").set("stroke-linejoin", "round").set("d", BOLT));
        }
        part("span", "relative inline-flex shrink-0").add(drawing)
    }

    pub(super) fn beat(&self) -> Option<Part<N>> {
        let tone = self.tone();
        let bits = |count: usize| (0..count).map(|_| part("i", tone.fill)).collect::<Vec<Part<N>>>();
        let size = self.look.pick(["text-[0.625rem]", "text-xs", "text-sm", "text-base", "text-xl"]);
        if self.has("typing") {
            return Some(part("span", cx(&["ot-dt-type", size])).all(bits(3)));
        }
        if self.has("wave") || self.has("bars") {
            let kind = if self.has("bars") { ("bars", 4) } else { ("wave", 5) };
            return Some(part("span", cx(&["ot-dt-wave", size])).set("data-kind", kind.0).all(bits(kind.1)));
        }
        self.has("spin").then(|| glyph(&Now { key: "live", say: String::new(), color: Color::Default, glyph: Glyph::Spin }, tone, self.look.pick(SHAPES)))
    }

    pub(super) fn own_icon(&mut self) -> Option<Part<N>> {
        let icon = self.icon.take()?;
        Some(part("span", cx(&["relative inline-flex shrink-0 [&_svg]:size-full", self.look.pick(["size-3", "size-3.5", "size-4", "size-[1.125rem]", "size-5"]), self.tone().text])).add(Kid::from(icon)))
    }
}
