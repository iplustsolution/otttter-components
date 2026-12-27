use super::middle::Room;
use super::shape::{art, breadth, spot, squircle, steps, svg, Dial};
use super::{Gauge, MOVES, SKINS};
use crate::kit::color::math::Rgba;
use crate::kit::cx;
use crate::kit::tick::pace::draw::{blend, curve, number, seconds, Rules};
use crate::kit::tick::pace::paint::{self, short, Dye, PaceZone, PaceZones};
use crate::kit::tick::pace::read::{self, percent, Phase, Scale, PALETTE};
use crate::kit::tick::pace_css::CONFETTI;
use crate::kit::tick::shine::drawing;
use crate::kit::tick::stat::figure::Format;
use crate::kit::tick::{part, ring_css as css, Act, Kid, Part};
use crate::{Color, Num, Radius, Size, Variant};

const BOLT: &str = "<svg viewBox=\"0 0 16 16\" fill=\"currentColor\"><path d=\"M9.4 1.2L3.2 9.1h3.9l-.8 5.7 6.5-8.2H8.7z\"/></svg>";
pub const BEATS: usize = 60;

type Entry = (String, String, Option<Dye>);

pub struct Now {
    pub phase: Phase,
    pub scale: Scale,
    pub format: Format,
    pub value: Option<f64>,
    pub share: f64,
    pub dye: Dye,
    pub stops: Vec<Dye>,
    pub word: Option<String>,
}

pub fn dawn(dye: Dye) -> Dye {
    let deep = |color: Rgba, dark: bool| {
        let (light, chroma, turn) = color.oklch();
        let lean = match turn.rem_euclid(360.0) {
            _ if chroma < 0.04 => 0.0,
            turn if turn < 30.0 => -16.0,
            turn if turn < 100.0 => -20.0,
            turn if turn < 215.0 => 22.0,
            turn if turn < 280.0 => 14.0,
            _ => -18.0,
        };
        let start = Rgba::from_oklch(light - 0.085, chroma, (turn + lean).rem_euclid(360.0));
        start.fixed(paint::groove(dark), 3.0).unwrap_or(start)
    };
    Dye { light: deep(dye.light, false), dark: deep(dye.dark, true) }
}

fn quiet<N>(class: &str) -> Part<N> {
    part("span", class).set("aria-hidden", "true")
}

fn echo<N>(mut one: Part<N>) -> Part<N> {
    if one.tag == "button" {
        one.tag = "span";
        one.attrs.retain(|(name, _)| *name == "class");
        one.acts.clear();
    }
    let kids = std::mem::take(&mut one.kids);
    one.all(kids.into_iter().map(|kid| match kid {
        Kid::Part(inner) => Kid::Part(echo(inner)),
        other => other,
    }))
}

impl<N> Gauge<N> {
    pub fn first(&self, words: &[&'static str]) -> Option<&'static str> {
        words.iter().copied().find(|word| self.has(word))
    }

    fn paint(&self) -> Option<&'static str> {
        match self.look.variant {
            Some(Variant::Solid | Variant::Link) | None => None,
            Some(other) => Some(other.name()),
        }
    }

    fn areas(&self, scale: Scale) -> Option<PaceZones> {
        let band = |share: f64, color: Color, word: Option<&str>| PaceZone { end: scale.low + (scale.high - scale.low) * share, dye: Dye::of(color), word: word.map(Into::into) };
        if self.zones.is_some() {
            return self.zones.clone();
        }
        if self.has("score") {
            return Some(PaceZones(vec![band(0.499, Color::Red, None), band(0.899, Color::Amber, None), band(1.0, Color::Green, None)]));
        }
        (self.has("battery") && self.look.color.is_none() && self.dye.is_none()).then(|| PaceZones(vec![band(0.2, Color::Red, None), band(1.0, Color::Green, None)]))
    }

    fn now(&self) -> Now {
        let phase = self.phase();
        let scale = self.scale();
        let mut format = read::format(self.unit.as_deref(), self.currency.as_deref(), self.locale.as_deref(), self.decimals);
        if self.has("compass") && self.unit.is_none() {
            format.suffix = "\u{b0}".into();
        }
        let value = self.known();
        let free = match (self.left, value) {
            (Some(left), _) => scale.free(left),
            (None, Some(value)) => scale.free(value),
            _ => 0.0,
        };
        let top = if self.has("over") { 1000.0 } else { 100.0 };
        let share = match phase {
            Phase::Done if !self.timed() => free.clamp(100.0, top),
            Phase::Busy => 0.0,
            _ => free.clamp(0.0, top),
        };
        let own = self.dye.unwrap_or(Dye::of(self.look.color.unwrap_or(Color::Primary)));
        let zone = self.areas(scale).and_then(|zones| value.or(self.left).and_then(|value| zones.at(value).cloned()));
        let mut stops = self.colors.as_ref().map(paint::stops).unwrap_or_default();
        let skin = match self.first(&SKINS) {
            Some("aurora") => Some("aurora"),
            Some("holo") => Some("holo"),
            _ => None,
        };
        if stops.is_empty() {
            stops = match skin {
                Some("aurora") => ["#10b981", "#06b6d4", "#6366f1", "#d946ef"].iter().filter_map(|code| Dye::read(code)).collect(),
                Some(_) => ["#f472b6", "#a78bfa", "#60a5fa", "#22d3ee", "#818cf8", "#e879f9"].iter().filter_map(|code| Dye::read(code)).collect(),
                None if self.look.variant == Some(Variant::Gradient) => vec![own.turned(-42.0), own, own.turned(38.0)],
                None => stops,
            };
        }
        let done = self.done_color.as_deref().map(str::trim);
        let turns = done != Some("same") && !self.has("battery") && !self.timed();
        let running = zone.as_ref().map(|zone| zone.dye).or_else(|| blend(&stops, share)).unwrap_or(own);
        let dye = match phase {
            Phase::Fail => Dye::of(Color::Danger),
            Phase::Pause => Dye::of(Color::Stone),
            Phase::Done if turns => done.and_then(Dye::read).unwrap_or(Dye::of(Color::Success)),
            _ => running,
        };
        if zone.is_some() || matches!(phase, Phase::Pause | Phase::Fail) || phase == Phase::Done && turns {
            stops.clear();
        }
        Now { phase, scale, format, value, share, dye, stops, word: zone.and_then(|zone| zone.word).filter(|word| !word.is_empty() && value.is_some()) }
    }

    pub fn dial(&self) -> Dial {
        let count = |one: Option<Num>| number(one).is_some_and(|count| count >= 1.0);
        let arc = number(self.arc).map(|arc| arc.clamp(30.0, 360.0));
        let sweep = arc.unwrap_or(if self.has("half") {
            180.0
        } else if self.has("speedometer") {
            250.0
        } else if self.has("bars") {
            270.0
        } else {
            360.0
        });
        let gap = match self.gap.as_deref().map(str::trim) {
            Some("top") => 0.0,
            Some("left") => 270.0,
            Some("right") => 90.0,
            _ => 180.0,
        };
        let start = if sweep >= 360.0 || self.has("bars") { 0.0 } else { gap + (360.0 - sweep) / 2.0 };
        let wide = if self.has("sound") {
            16.0
        } else if self.form() == "pie" {
            47.0
        } else if count(self.petals) {
            24.0
        } else if count(self.ticks) || self.has("speedometer") {
            if self.has("thick") { 12.0 } else if self.has("thin") { 4.0 } else { 8.0 }
        } else {
            self.wide()
        };
        let wide = number(self.stroke).map_or(wide, |stroke| stroke.clamp(0.5, 46.0));
        let edge = if self.has("metal") { 8.0 } else { 1.0 };
        let round = !self.has("flat") && self.look.radius != Some(Radius::None) && self.form() != "pie";
        Dial { start: number(self.start).map_or(start, |start| start.rem_euclid(360.0)), sweep, wide: wide.min(49.0 - edge), edge, round }
    }

    fn cells(&self) -> Option<(&'static str, usize)> {
        let count = |value: Option<Num>, most: f64| number(value).filter(|count| *count >= 1.0).map(|count| count.min(most) as usize);
        count(self.segments, 60.0).map(|count| ("blocks", count)).or_else(|| count(self.dots, 72.0).map(|count| ("dots", count))).or_else(|| count(self.ticks, 180.0).map(|count| ("ticks", count))).or_else(|| count(self.petals, 24.0).map(|count| ("petals", count)))
    }

    fn pointer(&self) -> Option<&'static str> {
        let asked = self.needle.as_deref().map(|name| name.trim().to_ascii_lowercase());
        match asked.as_deref() {
            Some("none" | "off") => None,
            Some("thin" | "line") => Some("line"),
            Some("arrow" | "triangle") => Some("arrow"),
            Some("dot" | "marker") => Some("dot"),
            Some(_) => Some("classic"),
            None if self.has("needle") || self.has("speedometer") => Some("classic"),
            None => None,
        }
    }

    fn point(&self, kind: &str, now: &Now, dial: &Dial) -> Part<N> {
        let line = |tag: &'static str, class: &str| part(tag, class);
        let free = if self.scaled() {
            let near = |(x, y, text): &(f64, f64, String)| ((x - 50.0).abs() - breadth(text) * 3.0).max(0.0).hypot(((y - 50.0).abs() - 2.4).max(0.0));
            self.marks(now, dial).1.iter().map(near).fold(dial.inner() - 9.0, f64::min) - 0.8
        } else {
            dial.inner() - 3.0
        };
        let reach = free.max(dial.inner() * 0.52);
        let drawn = match kind {
            "dot" => vec![line("circle", "ot-gg-bead").set("cx", "50").set("cy", short(50.0 - dial.radius())).set("r", short(dial.wide / 2.0 + 1.6))],
            "arrow" => {
                let top = 50.0 - dial.inner() + 2.0;
                vec![line("path", "ot-gg-hand").set("d", format!("M50 {}l4.6 7.6q.6 1.4-.9 1.4h-7.4q-1.5 0-.9-1.4z", short(top)))]
            }
            "line" => vec![
                line("path", "ot-gg-hand").set("d", format!("M50 {}L50 58", short(50.0 - reach))).set("stroke", "currentColor").set("stroke-width", "1.7").set("stroke-linecap", "round"),
                line("circle", "ot-gg-hub").set("cx", "50").set("cy", "50").set("r", "3.6"),
            ],
            _ => vec![
                line("path", "ot-gg-hand").set("d", format!("M49.3 {0}Q50 {1} 50.7 {0}L52.9 51.4a2.9 2.9 0 0 1-5.8 0z", short(50.6 - reach), short(49.2 - reach))),
                line("circle", "ot-gg-hub").set("cx", "50").set("cy", "50").set("r", "4.6"),
            ],
        };
        part("span", crate::tw("ot-gg-needle", self.needle_class.as_deref())).set("aria-hidden", "true").add(svg("").all(drawn))
    }

    fn pointer_hub(&self, kind: &str) -> bool {
        matches!(kind, "classic" | "line")
    }

    fn scaled(&self) -> bool {
        self.has("speedometer") || self.has("numbers")
    }

    fn marks(&self, now: &Now, dial: &Dial) -> (Vec<f64>, Vec<(f64, f64, String)>) {
        let plain = Format { suffix: String::new(), ..read::format(if now.scale.high >= 1_000.0 { Some("compact") } else { None }, None, self.locale.as_deref(), None) };
        let written = |marks: &[f64]| -> Vec<(f64, f64, String)> {
            let last = marks.len().saturating_sub(usize::from(dial.full()));
            marks.iter().take(last).map(|value| {
                let text = plain.write(*value);
                let angle = dial.angle(now.scale.share(*value));
                let turn = angle.to_radians();
                let (x, y) = spot(angle, dial.inner() - 7.4 - breadth(&text) * 3.0 * turn.sin().abs() - 2.2 * turn.cos().abs());
                (x, y, text)
            }).collect()
        };
        let clear = |all: &[(f64, f64, String)]| all.windows(2).all(|two| (two[0].0 - two[1].0).abs() > (breadth(&two[0].2) + breadth(&two[1].2)) * 3.0 + 2.0 || (two[0].1 - two[1].1).abs() > 6.4);
        let most = if dial.sweep > 200.0 { 8 } else { 6 };
        let marks = (3..=most).rev().map(|about| steps(now.scale.low, now.scale.high, about as f64)).find(|marks| clear(&written(marks))).unwrap_or_else(|| steps(now.scale.low, now.scale.high, 2.0));
        let all = written(&marks);
        (marks, all)
    }

    fn numbers(&self, now: &Now, dial: &Dial) -> Part<N> {
        let (marks, written) = self.marks(now, dial);
        let out = dial.inner() - 2.0;
        let place = |value: f64| dial.angle(now.scale.share(value));
        let between = |one: f64, two: f64| (1..5).map(move |step| one + (two - one) * step as f64 / 5.0);
        let stroke = |angle: f64, long: f64| {
            let ((x, y), (a, b)) = (spot(angle, out), spot(angle, out - long));
            format!("M{} {}L{} {}", short(x), short(y), short(a), short(b))
        };
        let fine: String = marks.windows(2).flat_map(|two| between(two[0], two[1])).map(|value| stroke(place(value), 2.0)).collect();
        let main: String = marks.iter().map(|value| stroke(place(*value), 3.6)).collect();
        svg("ot-gg-scale").add(part("path", "").set("d", fine).set("stroke-width", ".7").set("opacity", ".55")).add(part("path", "").set("d", main).set("stroke-width", "1.1")).all(written.into_iter().map(|(x, y, text)| part("text", "").set("x", short(x)).set("y", short(y + 2.1)).set("text-anchor", "middle").say(text)))
    }

    fn base(&self, dial: &Dial, shapes: Option<&str>) -> Part<N> {
        let own = self.track_class.as_deref();
        match shapes {
            Some(shapes) => quiet(&crate::tw("ot-gg-cells", own)).add(Kid::Draw(art(&shapes.replace("#000", "currentColor")))),
            None if self.look.variant == Some(Variant::Outline) => svg("ot-gg-base").add(part("path", crate::tw("ot-gg-rim", own)).set("d", dial.rim())),
            None if self.form() == "pie" => svg("ot-gg-base").add(part("circle", crate::tw("ot-gg-disc", own)).set("cx", "50").set("cy", "50").set("r", short(50.0 - dial.edge))),
            None => svg("ot-gg-base").add(part("path", crate::tw("ot-gg-track", own)).set("d", dial.line()).set("pathLength", short(dial.sweep)).set("stroke-width", short(dial.wide)).set("stroke-linecap", if dial.round { "round" } else { "butt" })),
        }
    }

    fn lit(&self, class: &str, laps: bool) -> Part<N> {
        let caps = self.cells().is_none() && self.form() != "pie";
        let one = |class: &str| part("i", class);
        let mut all = vec![one("ot-gg-arc").key("arc")];
        if caps {
            all.push(one("ot-gg-tail").key("tail"));
            all.extend(laps.then(|| one("ot-gg-dusk").key("dusk")));
            all.push(one("ot-gg-tip").key("tip"));
        }
        part("i", class).all(all)
    }

    fn shown(&self, now: &Now, laps: bool) -> Part<N> {
        self.lit("ot-gg-lit", laps).when(now.phase == Phase::Busy, "data-gg-rest", "").key("lit")
    }

    fn moves(&self, now: &Now, dial: &Dial) -> Option<Part<N>> {
        let busy = now.phase == Phase::Busy;
        if !busy && self.busy.is_none() && self.motion.is_none() && self.state.is_none() {
            return None;
        }
        let asked = self.motion.as_deref().map(|name| name.trim().to_ascii_lowercase());
        let name = MOVES.into_iter().find(|name| asked.as_deref() == Some(*name)).unwrap_or(if self.cells().is_some() { "comet" } else { "spin" });
        let name = match name {
            "radar" => return None,
            "pulse" => "pulse",
            _ if !dial.full() => "swing",
            _ => name,
        };
        let kids: Vec<Part<N>> = match name {
            "spin" => ["ot-gg-arc", "ot-gg-tail", "ot-gg-tip"].map(|class| part("i", class)).into(),
            "orbit" => vec![part("i", "ot-gg-tip"), part("i", "ot-gg-tip")],
            "comet" => vec![part("i", ""), part("i", "ot-gg-tip")],
            "chase" => (0..8).map(|_| part("i", "ot-gg-tip")).collect(),
            _ => vec![part("i", "")],
        };
        Some(quiet("ot-gg-busy").set("data-gg-move", name).when(!busy, "data-gg-rest", "").key("busy").all(kids))
    }

    fn lane(&self, rules: &mut Rules, at: Option<usize>, dial: &Dial, mask: &str) {
        let body = [
            ("--gg-a0", short(dial.start)),
            ("--gg-sw", short(dial.sweep)),
            ("--gg-w", short(dial.wide)),
            ("--gg-o", short(dial.edge)),
            ("--gg-cap", if dial.full() && at.is_none() && self.cells().is_none() && !self.has("over") { short(dial.cap()) } else { "0".into() }),
            ("--gg-open", if dial.full() { "0".into() } else { "1".into() }),
            ("--gg-turn", if dial.full() { "3.6".into() } else { "0".into() }),
            ("--gg-r1", format!("{}%", short(dial.inner() * 2.0))),
            ("--gg-r2", format!("{}%", short((50.0 - dial.edge) * 2.0))),
            ("--gg-lane", mask.to_string()),
        ];
        match at {
            Some(at) => rules.nth(".ot-gg-set", at, body.iter().map(|(name, value)| format!("{name}:{value};")).collect::<String>()),
            None => body.iter().for_each(|(name, value)| rules.own(name, value)),
        }
    }

    fn several(&mut self, now: &Now, dial: &Dial, rules: &mut Rules, face: &mut Vec<Part<N>>) -> (f64, Vec<Entry>) {
        let rings = self.rings.clone().unwrap_or_default().0;
        let count = rings.len().clamp(1, 12) as f64;
        let bars = self.has("bars");
        let (space, core) = (if bars { 2.4 } else { 1.5 }, if bars { 10.0 } else { 13.0 });
        let most = if self.has("thick") { 14.0 } else if self.has("thin") { 6.0 } else if bars { 7.0 } else { 11.0 };
        let wide = ((49.0 - dial.edge - core - space * (count - 1.0)) / count).clamp(1.0, number(self.stroke).unwrap_or(most));
        let mut tracks = svg("ot-gg-base");
        let mut lanes = quiet("ot-gg-set");
        let mut icons = Vec::new();
        let mut names = quiet("ot-gg-names");
        let mut legend = Vec::new();
        let mut inner = 0.0;
        for (at, ring) in rings.into_iter().take(12).enumerate() {
            let own = Dial { wide, edge: dial.edge + at as f64 * (wide + space), ..*dial };
            inner = own.inner();
            let share = now.scale.free(ring.value).clamp(0.0, 1000.0);
            let dye = ring.dye.unwrap_or(Dye::of(PALETTE[at % PALETTE.len()]));
            self.lane(rules, Some(at), &own, &drawing(&art(&own.band())));
            rules.nth(".ot-gg-set", at, format!("--gg-v:{};--gg-c:{};--gg-c0:{};--gg-ink:{}", short(if own.full() { share } else { share.min(100.0) }), dye.css(), dawn(dye).css(), dye.mark().css()));
            rules.nth(".ot-gg-base", at, format!("--gg-c:{}", dye.css()));
            tracks = tracks.add(part("path", crate::tw("ot-gg-track", self.track_class.as_deref())).set("d", own.line()).set("pathLength", short(own.sweep)).set("stroke-width", short(own.wide)).set("stroke-linecap", if own.round { "round" } else { "butt" }));
            lanes = lanes.add(part("span", "ot-gg-lane").add(self.shown(now, own.full())));
            if let Some(icon) = ring.icon.clone() {
                let (x, y) = spot(own.start, own.radius());
                rules.nth(".ot-gg-icons", icons.len(), format!("--gg-ix:{}%;--gg-iy:{}%;--gg-iw:{};color:{}", short(x), short(y), short(own.wide), dawn(dye).mark().css()));
                icons.push(part("span", "").add(Kid::from(icon)));
            }
            if bars {
                rules.nth(".ot-gg-names", at, format!("top:{}%;height:{}%;font-size:max(.5625rem,{}cqw)", short(own.edge), short(own.wide), short((own.wide * 0.82).min(5.2))));
                names = names.add(part("span", "").say(ring.name.clone()));
            }
            legend.push((ring.name, percent(share, &now.format), Some(dye)));
        }
        face.push(tracks.set("data-gg-tint", ""));
        face.push(lanes);
        face.extend((!icons.is_empty()).then(|| quiet("ot-gg-icons").all(icons)));
        face.extend(bars.then_some(names));
        (inner, legend)
    }

    fn shares(&mut self, now: &Now, dial: &Dial, rules: &mut Rules, face: &mut Vec<Part<N>>) -> Vec<Entry> {
        let parts = self.parts.as_ref().map(|parts| parts.0.clone()).unwrap_or_default();
        let sum: f64 = parts.iter().map(|part| part.value()).sum();
        let all = number(self.max).unwrap_or(sum).max(sum);
        let gap = if parts.len() > 1 { 1.5 / dial.radius() * 180.0 / std::f64::consts::PI } else { 0.0 };
        self.lane(rules, None, dial, &drawing(&art(&dial.band())));
        let mut from = 0.0;
        let mut legend = Vec::new();
        let lane = quiet("ot-gg-lane").all(parts.iter().enumerate().map(|(at, one)| {
            let dye = one.dye.unwrap_or(Dye::of(PALETTE[at % PALETTE.len()]));
            let wide = if all > 0.0 { one.value() / all * dial.sweep } else { 0.0 };
            rules.nth(".ot-gg-lane", at, format!("--gg-from:{};--gg-long:{};--gg-tone:{}", short(from + gap / 2.0), short((wide - gap).max(if wide > 0.0 { 1.0 } else { 0.0 })), dye.css()));
            from += wide;
            legend.push((one.name.clone(), one.shown(&now.format), Some(dye)));
            part("i", "ot-gg-part").set("data-gg-i", (at + 1).to_string())
        }));
        face.push(self.base(dial, None));
        face.push(lane);
        if let Some(rest) = self.rest.clone().filter(|_| all > sum) {
            legend.push((rest, now.format.write(all - sum), None));
        }
        legend
    }

    fn water(&self, now: &Now, rules: &mut Rules, face: &mut Vec<Part<N>>, middle: Option<Part<N>>, twin: Option<Part<N>>) {
        let ball = self.has("sphere");
        let dial = Dial { start: 0.0, sweep: 360.0, wide: 2.2, edge: 1.0, round: false };
        self.lane(rules, None, &dial, "none");
        face.extend((!ball).then(|| self.base(&dial, None)));
        let flat = now.phase == Phase::Done || now.phase == Phase::Pause;
        let open = middle.as_ref().is_some_and(|middle| middle.attrs.iter().all(|(name, _)| *name != "aria-hidden"));
        face.push(part("span", "ot-gg-ball").when(!open, "aria-hidden", "true").when(flat, "data-gg-calm", "").all(middle).add(part("i", "ot-gg-back")).add(part("i", "ot-gg-front").set("aria-hidden", "true").all(twin.map(echo))));
    }

    fn beats(&self, dial: &Dial, rules: &mut Rules) -> Part<N> {
        self.lane(rules, None, dial, "none");
        quiet("ot-gg-beats").all((0..BEATS).map(|_| part("i", "")))
    }

    fn rose(&self, now: &Now, rules: &mut Rules) -> Vec<Part<N>> {
        let stroke = |turn: usize, from: f64, to: f64| {
            let ((x, y), (a, b)) = (spot(turn as f64, from), spot(turn as f64, to));
            format!("M{} {}L{} {}", short(x), short(y), short(a), short(b))
        };
        let row = |step: usize, skip: usize, long: f64| (0..360 / step).map(|one| one * step).filter(|turn| turn % skip != 0).map(|turn| stroke(turn, 48.0, 48.0 - long)).collect::<String>();
        let main: String = (1..12).map(|one| stroke(one * 30, 48.0, 41.5)).collect();
        rules.own("--gg-way", short(self.turned.or(now.value).unwrap_or(0.0)));
        let letters = [("N", 0.0), ("E", 90.0), ("S", 180.0), ("W", 270.0)].map(|(letter, turn)| {
            let (x, y) = spot(turn, 34.0);
            part("text", "").set("x", short(x)).set("y", short(y)).set("dy", ".36em").set("text-anchor", "middle").set("transform", format!("rotate({} {} {})", short(turn), short(x), short(y))).when(turn == 0.0, "data-gg-north", "").say(letter)
        });
        let rose = svg("ot-gg-rose")
            .add(part("path", "").set("d", row(5, 30, 3.6)).set("stroke-width", ".55").set("opacity", ".5"))
            .add(part("path", "").set("d", main).set("stroke-width", "1.2"))
            .add(part("path", "ot-gg-hand").set("d", stroke(0, 48.6, 40.6)).set("stroke-width", "2"))
            .all(letters);
        vec![rose, quiet("ot-gg-lead").add(svg("").add(part("path", "").set("d", "M50 11.2l4.4-8.4q.5-1.3-.9-1.3h-7q-1.4 0-.9 1.3z")))]
    }

    fn tube(&self, now: &Now, rules: &mut Rules) -> Part<N> {
        let shape = "<svg viewBox=\"0 0 44 100\"><path d=\"M9 10a8 8 0 0 1 16 0V69.8a15 15 0 1 1-16 0z\"/></svg>";
        rules.own("--gg-lane", drawing(shape));
        let marks = steps(now.scale.low, now.scale.high, 5.0);
        let plain = Format { suffix: String::new(), ..now.format.clone() };
        let at = |value: f64| 66.0 - now.scale.share(value) * 0.58;
        let scale = part("svg", "ot-gg-scale").set("viewBox", "0 0 44 100").set("fill", "none").set("aria-hidden", "true").add(part("path", "").set("d", marks.iter().map(|value| format!("M29 {}h3.4", short(at(*value)))).collect::<String>()).set("stroke-width", "1")).all(marks.iter().map(|value| part("text", "").set("x", "35").set("y", short(at(*value) + 2.0)).say(plain.write(*value))));
        quiet("ot-gg-tube").add(part("span", "ot-gg-lane").add(part("i", "ot-gg-mercury"))).add(scale)
    }

    fn frame(&self, now: &Now, rules: &mut Rules) -> Part<N> {
        let wide = number(self.stroke).unwrap_or([2.0, 2.5, 3.0, 4.0, 5.0][self.place()] * if self.has("thick") { 1.7 } else if self.has("thin") { 0.6 } else { 1.0 }).clamp(0.5, 24.0);
        let soft = self.form() == "squircle";
        let ends = if self.has("flat") { "butt" } else { "round" };
        let shape = |class: &str, own: Option<&str>| {
            let one = part(if soft { "path" } else { "rect" }, crate::tw(class, own)).set("pathLength", "360").set("stroke-linecap", ends);
            if soft { one.set("d", squircle(wide / self.pixels() * 50.0 + 0.4)) } else { one }
        };
        rules.own("--gg-line", format!("{}px", short(wide)));
        rules.own("--gg-sw", "360");
        if soft {
            rules.own("--gg-w", short(wide / self.pixels() * 100.0));
            rules.own("--gg-cap", if ends == "round" { short(wide / self.pixels() * 50.0 / 330.0 * 360.0) } else { "0".into() });
        } else {
            let round = self.look.radius.unwrap_or(Radius::Lg).pick(["0px", "6px", "10px", "14px", "20px", "999px"]);
            rules.own("--gg-bend", round);
            rules.own("--gg-ends", if ends == "round" { "1" } else { "0" });
        }
        let base = part("svg", "").set("fill", "none").set("aria-hidden", "true");
        let base = if soft { base.set("viewBox", "0 0 100 100") } else { base };
        let track = shape("ot-gg-track", self.track_class.as_deref());
        let run = shape("ot-gg-run", self.arc_class.as_deref());
        let busy = now.phase == Phase::Busy;
        quiet("ot-gg-frame").when(busy, "data-gg-wait", "").add(base.add(track).add(run))
    }

    fn legend(&self, rules: &mut Rules, rows: Vec<Entry>) -> Option<Part<N>> {
        if !self.has("legend") && !self.has("beside") || rows.is_empty() {
            return None;
        }
        Some(part("ul", "ot-gg-legend").all(rows.into_iter().enumerate().map(|(at, (name, shown, dye))| {
            rules.nth(".ot-gg-legend", at, format!("--gg-tone:{}", dye.map_or_else(|| "color-mix(in srgb,var(--gg-m) 24%,transparent)".into(), |dye| dye.css())));
            part("li", "").set("data-gg-i", (at + 1).to_string()).add(part("i", "").set("aria-hidden", "true")).add(part("span", "").say(name)).add(part("b", "").say(shown))
        })))
    }

    fn clocked(&self, now: &Now, rules: &mut Rules) -> Option<&'static str> {
        let time = number(self.time)?.clamp(0.1, 604_800.0);
        rules.own("--gg-time", format!("{}s", short(time)));
        rules.own("--gg-all", short(time));
        let (from, to) = if self.has("rise") { ("0", "100") } else { ("100", "0") };
        rules.own("--gg-a1", from);
        rules.own("--gg-a2", to);
        let turn = self.round.unwrap_or(0) + now.value.map_or(0, |value| value as i64);
        Some(if turn % 2 == 0 { "even" } else { "odd" })
    }

    fn colors(&self, now: &Now, rules: &mut Rules) {
        let dye = now.dye;
        rules.own("--gg-c", dye.css());
        rules.own("--gg-c0", dawn(dye).css());
        rules.own("--gg-deep", dye.deep().css());
        rules.own("--gg-on", dye.base().on().css());
        rules.own("--gg-ink", dye.mark().css());
        rules.own("--gg-base", dye.base().css());
        if !now.stops.is_empty() && self.form() != "liquid" && self.form() != "sphere" {
            let fine = paint::fine(&now.stops);
            rules.own("--gg-row", paint::row(&fine, 0.0, self.dial().sweep / 3.6));
            for (place, share) in [(".ot-gg-lit>.ot-gg-tail", "var(--gg-tx)"), (".ot-gg-lit>.ot-gg-tip", "var(--gg-hx)")] {
                rules.on(place, format!("--gg-now:{}", paint::along(&fine, share)));
            }
        }
    }

    pub fn drawn(&mut self) -> Part<N> {
        let now = self.now();
        let form = self.form();
        let mut rules = Rules::default();
        rules.own("--gg-v", short(now.share));
        self.colors(&now, &mut rules);
        if self.left.is_some() {
            rules.own("--gg-g", "1s");
            rules.own("--gg-e", "linear");
        }
        if let Some(glide) = number(self.glide) {
            rules.own("--gg-g", format!("{}s", short(seconds(glide))));
        }
        if let Some(curve) = self.curve.as_deref().and_then(curve) {
            rules.own("--gg-e", curve);
        }
        let clock = self.clocked(&now, &mut rules);
        let dial = self.dial();
        let said = self.said(&now);
        let speaks = self.closes() || self.state.is_some();
        let apart = speaks || self.has("controls") || self.caption.is_some() || !self.kids.is_empty();
        let pointer = self.pointer().filter(|_| matches!(form, "ring"));
        let hub = pointer.is_some_and(|kind| self.pointer_hub(kind));
        let mut face: Vec<Part<N>> = Vec::new();
        let mut entries: Vec<Entry> = Vec::new();
        let mut low = dial.low();
        let mut room = Room::round(dial.inner() - 4.5, if self.label.is_some() || now.word.is_some() { 25.0 } else { 27.0 });
        if hub {
            let small = (dial.inner() / 40.0).min(1.0);
            let floor = if self.shows().is_empty() && self.text.is_none() { 16.0 } else if dial.sweep <= 200.0 { 31.0 } else { 38.0 };
            let beside = |(x, _, text): &(f64, f64, String)| (x - 50.0).abs() - breadth(text) * 3.0 - 1.2;
            let side = if self.scaled() { self.marks(&now, &dial).1.iter().filter(|(_, y, _)| *y > 58.0).map(beside).fold(19.0, f64::min).max(12.5) } else { 40.0 };
            room = Room { radius: dial.inner() + 2.0, floor: Some(floor), most: 14.0 * small, side };
            low = low.max(51.0 + floor);
        } else if dial.sweep <= 200.0 && low < 70.0 {
            room = Room { floor: Some(low - 51.0), ..Room::round(dial.inner() - 3.0, 27.0) };
        }
        let plate = self.first(&["metal", "clay", "crystal", "terminal", "neon"]).is_some() || matches!(self.look.variant, Some(Variant::Glass | Variant::Raised));
        face.extend(plate.then(|| quiet("ot-gg-plate")));
        let mut middle = None;
        let mut tight = false;
        match form {
            "rings" => {
                let (inner, rows) = self.several(&now, &dial, &mut rules, &mut face);
                room = Room::round((inner - 2.0).max(6.0), 22.0);
                tight = self.label.as_deref().is_some_and(|label| breadth(label).min(5.6) * self.least() > room.radius * 1.92);
                entries = rows;
            }
            "parts" => entries = self.shares(&now, &dial, &mut rules, &mut face),
            "liquid" | "sphere" => {
                room = Room::round(40.0, 30.0);
                let kids = std::mem::take(&mut self.kids);
                let front = self.middle(&now, room, &mut Rules::default());
                self.kids = kids;
                let back = self.middle(&now, room, &mut rules);
                self.water(&now, &mut rules, &mut face, back, front);
            }
            "sound" => {
                face.push(self.beats(&dial, &mut rules));
                room.radius = dial.inner() - 2.0;
            }
            "compass" => {
                face.extend(self.rose(&now, &mut rules));
                room = Room::round(25.0, 22.0);
            }
            "thermo" => face.push(self.tube(&now, &mut rules)),
            "square" | "squircle" => {
                face.push(self.frame(&now, &mut rules));
                room = Room::round(42.0, 28.0);
            }
            _ => self.around(&now, &dial, pointer, &mut rules, &mut face),
        }
        if !matches!(form, "liquid" | "sphere") {
            middle = self.middle(&now, room, &mut rules);
        }
        let inside = form != "thermo" && form != "pie";
        let (middle, outside) = if inside { (middle, None) } else { (None, middle) };
        let bolt = (self.has("battery") && self.has("live") && form == "ring").then(|| quiet("ot-gg-bolt").add(Kid::Draw(BOLT.into())));
        let party = (self.has("confetti") && now.phase == Phase::Done).then(|| quiet("ot-gg-party").all((0..CONFETTI).map(|_| part("i", ""))));
        let crop = (low < 99.0 && matches!(form, "ring" | "rings" | "parts")).then_some(low);
        if let Some(low) = crop {
            rules.own("--gg-low", short(low));
        }
        let ends = (self.has("ends") && !dial.full() && form == "ring").then(|| {
            let plain = Format { suffix: String::new(), ..now.format.clone() };
            let ends = [(now.scale.low, dial.start), (now.scale.high, dial.start + dial.sweep)];
            quiet("ot-gg-ends").all(ends.into_iter().enumerate().map(|(at, (value, angle))| {
                let (x, y) = spot(angle, dial.radius());
                rules.nth(".ot-gg-ends", at, format!("left:{}%;top:{}%", short(x), short(y + dial.wide / 2.0 + 2.0)));
                part("span", "").say(plain.write(value))
            }))
        });
        let caption = self.caption.clone().filter(|text| !text.trim().is_empty()).map(|text| part("span", crate::tw("ot-gg-cap", self.caption_class.as_deref())).say(text));
        let named = self.label.clone().filter(|_| (form == "pie" || tight && !self.has("beside")) && !self.has("bare")).map(|label| part("span", crate::tw("ot-gg-cap", self.label_class.as_deref())).set("aria-hidden", "true").say(label));
        let end = clock.filter(|_| self.onend.is_some() || self.has("controls")).map(|clock| quiet("ot-gg-end-of-time").set("data-gg-late", clock).on("animationend", Act::Down("end".into())));
        let status = speaks.then(|| part("span", "ot-gg-sr").set("role", "status").say(cx(&[self.label.as_deref().unwrap_or_default(), &self.state_text(now.phase)])));
        let grouped = matches!(form, "rings" | "parts");
        let all = entries.iter().map(|(name, shown, _)| format!("{name} {shown}")).collect::<Vec<_>>().join(", ");
        let legend = self.legend(&mut rules, entries);
        let halted = now.phase == Phase::Pause || self.has("controls") && self.running != Some(true);
        let wide = if form == "thermo" || self.has("beside") { self.moved_wide() } else { None };
        if let Some(wide) = wide {
            rules.own("--gg-wide", format!("{}rem", short(wide / 16.0)));
        }
        let (key, numbers) = rules.sheet("ot-gg");
        let mut root = part("div", self.look.finish(&cx(&["ot-gg", css::MIXES]))).put("id", self.look.id.clone());
        root.main = true;
        let tell = |one: Part<N>| {
            if !grouped {
                return self.role(one, now.phase == Phase::Busy, said);
            }
            let name = self.label.clone().or_else(|| self.above.clone()).filter(|label| !label.trim().is_empty());
            let name = [name, Some(all).filter(|all| !all.is_empty())].into_iter().flatten().collect::<Vec<_>>().join(": ");
            one.set("role", "img").set("aria-label", if name.is_empty() { "Progress".into() } else { name })
        };
        let (root, told) = if apart { (root, Some(tell(part("span", "")))) } else { (tell(root), None) };
        let count = self.cells().map(|(kind, _)| kind);
        let root = root
            .set("data-gg-k", key)
            .set("data-gg-phase", now.phase.name())
            .put("data-gg-form", (form != "ring").then(|| form.into()))
            .put("data-gg-size", (self.look.size != Size::Md).then(|| Size::name(self.look.size).into()))
            .put("data-gg-paint", self.paint().map(Into::into))
            .put("data-gg-skin", self.first(&SKINS).map(Into::into))
            .put("data-gg-cells", count.map(Into::into))
            .put("data-gg-clock", clock.map(Into::into))
            .when(clock.is_some() && halted, "data-gg-halt", "")
            .when(!dial.round, "data-gg-flat", "")
            .when(crop.is_some(), "data-gg-crop", "")
            .when(self.has("reverse"), "data-gg-reverse", "")
            .when(self.has("striped"), "data-gg-striped", "")
            .when(self.has("live"), "data-gg-live", "")
            .when(self.has("grow"), "data-gg-grow", "")
            .when(self.has("hold"), "data-gg-hold", "")
            .when(self.has("beside"), "data-gg-beside", "")
            .when(self.has("still"), "data-gg-still", "")
            .add(part("span", crate::tw("ot-gg-dial", self.dial_class.as_deref())).all(told).all(face).all(middle).all(bolt).all(ends).all(party))
            .all(outside)
            .all(named)
            .all(caption)
            .all(legend)
            .all(status)
            .all(end);
        let sheet = css::sheet(&root, self.parts.as_ref().map_or(0, |parts| parts.0.len()));
        root.add(part("style", "").say(sheet)).add(part("style", "").say(numbers))
    }

    fn around(&self, now: &Now, dial: &Dial, pointer: Option<&'static str>, rules: &mut Rules, face: &mut Vec<Part<N>>) {
        let zones = self.areas(now.scale).filter(|_| self.has("bands") || self.has("speedometer"));
        let space = number(self.space).unwrap_or(if self.look.radius == Some(Radius::None) { 1.2 } else { 2.0 }).clamp(0.0, 20.0);
        let bend = if dial.round { (dial.wide / 2.0).min(2.4) } else { 0.3 };
        let cells = self.cells();
        let shapes = match (&zones, cells) {
            (_, Some(("blocks", count))) => Some(dial.blocks(&(0..=count).map(|one| one as f64 / count as f64 * 100.0).collect::<Vec<_>>(), space, bend)),
            (_, Some(("dots", count))) => Some(dial.dots(count)),
            (_, Some(("ticks", count))) => Some(dial.ticks(count, if count >= 40 { 5 } else { 0 })),
            (_, Some((_, count))) => Some(dial.petals(count)),
            (Some(zones), None) => {
                let mut cuts = vec![0.0];
                cuts.extend(zones.0.iter().map(|zone| now.scale.share(zone.end)));
                cuts.dedup();
                Some(dial.blocks(&cuts, space.min(1.6), bend.min(1.2)))
            }
            (None, None) => None,
        };
        if let Some((kind, count)) = cells {
            let parts = if dial.full() || matches!(kind, "blocks" | "petals") { count } else { count.max(2) - 1 };
            rules.own("--gg-n", parts.to_string());
            rules.own("--gg-step", short(dial.sweep / parts as f64));
            rules.own("--gg-off", if matches!(kind, "dots" | "ticks") { short(dial.sweep / parts as f64 / 2.0) } else { "0".into() });
        }
        let mask = match (&shapes, self.form()) {
            (Some(shapes), _) => art(shapes),
            (None, "pie") => art(&format!("<circle cx=\"50\" cy=\"50\" r=\"{}\"/>", short(50.0 - dial.edge - 2.6))),
            _ => art(&dial.band()),
        };
        self.lane(rules, None, dial, &drawing(&mask));
        let needled = pointer.is_some_and(|kind| kind != "arrow");
        let radar = now.phase == Phase::Busy && self.motion.as_deref().is_some_and(|name| name.trim().eq_ignore_ascii_case("radar"));
        match (&zones, &shapes) {
            (Some(zones), Some(shapes)) if cells.is_none() => {
                for (at, zone) in zones.0.iter().enumerate() {
                    rules.nth(".ot-gg-bands>svg", at, format!("--gg-tone:{}", zone.dye.css()));
                }
                face.push(quiet("ot-gg-bands").when(needled, "data-gg-full", "").add(Kid::Draw(art(&shapes.replace("#000", "currentColor")))));
            }
            _ => face.extend((!radar).then(|| self.base(dial, shapes.as_deref()))),
        }
        face.extend(radar.then(|| quiet("ot-gg-radar").add(part("i", "")).all((0..3).map(|_| part("b", "")))));
        face.extend(self.scaled().then(|| self.numbers(now, dial)));
        if !(zones.is_some() && needled && cells.is_none()) {
            let glows = matches!(self.look.variant, Some(Variant::Glow | Variant::Shadow)) || self.has("neon") || self.has("aurora");
            let laps = self.has("over");
            if glows && now.phase != Phase::Busy {
                face.push(quiet("ot-gg-glow").add(part("span", "ot-gg-lane").add(self.lit("ot-gg-lit", false))));
            }
            let mut lane = quiet("ot-gg-lane");
            for (name, kind, value) in [("--gg-b", "buffer", self.buffer), ("--gg-b4", "ghost", self.before)] {
                if let Some(value) = number(value) {
                    rules.own(name, short(now.scale.share(value)));
                    lane = lane.add(self.lit("ot-gg-under", false).set("data-gg-under", kind).key(kind));
                }
            }
            lane = match (&self.arc_class, cells) {
                (Some(own), _) => lane.add(svg("ot-gg-strokes").add(part("path", crate::tw("ot-gg-run", Some(own))).set("d", dial.line()).set("pathLength", short(dial.sweep)).set("stroke-linecap", if dial.round && cells.is_none() { "round" } else { "butt" }))),
                _ => lane.add(self.shown(now, laps)),
            };
            face.push(lane.all(self.moves(now, dial)));
        }
        if number(self.before).is_some() && cells.is_none() {
            face.push(quiet("ot-gg-was"));
        }
        if let Some(target) = number(self.target) {
            rules.own("--gg-goal", short(now.scale.share(target)));
            face.push(quiet("ot-gg-target"));
        }
        face.extend(pointer.map(|kind| self.point(kind, now, dial)));
    }
}
