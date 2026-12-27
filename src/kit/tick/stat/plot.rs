use super::figure::Format;
use super::Deed;
use crate::kit::chart::{level, monotone, runs, Scale};
use crate::kit::tick::{part, Act, Part};

pub const ZONES: usize = 90;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Line,
    Area,
    Bars,
    Steps,
    Dots,
    Wins,
}

#[derive(Clone, Debug, Default)]
pub struct Plot {
    pub kind: Kind,
    pub name: String,
    pub values: Vec<f64>,
    pub labels: Vec<String>,
    pub compare: Vec<f64>,
    pub compare_name: String,
    pub target: Option<f64>,
    pub target_name: String,
    pub band: Option<(f64, f64)>,
    pub marks: bool,
    pub live: bool,
    pub quiet: bool,
    pub secret: bool,
    pub grid: bool,
    pub parts: usize,
    pub scrub: Option<(String, Option<usize>)>,
    pub format: Format,
}

type Spot = (f64, f64);
type Bend = [Spot; 4];

pub fn pc(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{}%", if text == "-0" { "0" } else { text })
}

fn svg<N>(class: &str) -> Part<N> {
    part("svg", class).set("aria-hidden", "true")
}

fn stretched<N>(class: &str) -> Part<N> {
    svg(class).set("viewBox", "0 0 100 100").set("preserveAspectRatio", "none")
}

fn bends(points: &[Spot]) -> Vec<Bend> {
    if points.len() < 3 {
        return points.windows(2).map(|pair| {
            let ((x, y), (to, end)) = (pair[0], pair[1]);
            let near = |share: f64| (x + (to - x) * share, y + (end - y) * share);
            [(x, y), near(1.0 / 3.0), near(2.0 / 3.0), (to, end)]
        }).collect();
    }
    let numbers: Vec<f64> = monotone(points).split(['M', 'C', ' ']).filter_map(|text| text.parse().ok()).collect();
    let spots: Vec<Spot> = numbers.chunks(2).filter(|pair| pair.len() == 2).map(|pair| (pair[0], pair[1])).collect();
    let mut from = spots[0];
    spots[1..].chunks(3).map(|next| {
        let bend = [from, next[0], next[1], next[2]];
        from = next[2];
        bend
    }).collect()
}

fn halve([a, b, c, d]: Bend, at: f64) -> (Bend, Bend) {
    let mix = |p: Spot, q: Spot| (p.0 + (q.0 - p.0) * at, p.1 + (q.1 - p.1) * at);
    let (ab, bc, cd) = (mix(a, b), mix(b, c), mix(c, d));
    let (left, right) = (mix(ab, bc), mix(bc, cd));
    let middle = mix(left, right);
    ([a, ab, left, middle], [middle, right, cd, d])
}

pub fn smooth(points: &[Spot], parts: usize) -> String {
    let Some(first) = points.first() else { return String::new() };
    let whole = bends(points);
    let mut all = Vec::new();
    for (at, bend) in whole.iter().enumerate() {
        let mine = if parts > whole.len() { parts * (at + 1) / whole.len() - parts * at / whole.len() } else { 1 };
        let mut rest = *bend;
        for left in (2..=mine).rev() {
            let (cut, more) = halve(rest, 1.0 / left as f64);
            all.push(cut);
            rest = more;
        }
        all.push(rest);
    }
    let mut path = format!("M{:.2} {:.2}", first.0, first.1);
    for [_, b, c, d] in all {
        path.push_str(&format!(" C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", b.0, b.1, c.0, c.1, d.0, d.1));
    }
    path
}

impl Plot {
    pub fn empty(&self) -> bool {
        !self.values.iter().any(|value| value.is_finite())
    }

    fn barred(&self) -> bool {
        matches!(self.kind, Kind::Bars | Kind::Wins | Kind::Steps)
    }

    fn count(&self) -> usize {
        self.values.len()
    }

    fn right(&self) -> f64 {
        if (self.live || self.marks) && !self.barred() { 97.0 } else { 100.0 }
    }

    fn scale(&self) -> Scale {
        let all = self.values.iter().chain(&self.compare).copied().chain(self.target).chain(self.band.into_iter().flat_map(|(low, high)| [low, high])).filter(|value| value.is_finite());
        let (mut low, mut high) = all.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
        if matches!(self.kind, Kind::Bars) || self.grid && low >= 0.0 && low < high * 0.5 {
            low = low.min(0.0);
            high = high.max(0.0);
        }
        if self.grid {
            return Scale::new(low, high, 3, None, None, false);
        }
        if !low.is_finite() || !high.is_finite() {
            return Scale { low: 0.0, high: 1.0, ticks: Vec::new(), log: false };
        }
        if high - low < 1e-12 * high.abs().max(1e-300) || high == low {
            let pad = if high == 0.0 { 1.0 } else { high.abs() * 0.5 };
            if self.kind == Kind::Bars {
                return Scale { low: low.min(0.0), high: high.max(0.0).max(low + 1e-9), ticks: Vec::new(), log: false };
            }
            return Scale { low: low - pad, high: high + pad, ticks: Vec::new(), log: false };
        }
        Scale { low, high, ticks: Vec::new(), log: false }
    }

    fn y(&self, scale: &Scale, value: f64) -> f64 {
        let (top, bottom) = match self.kind {
            _ if self.grid => (0.0, 100.0),
            Kind::Bars => (if self.marks { 16.0 } else { 3.0 }, if scale.low < 0.0 { 97.0 } else { 100.0 }),
            _ if self.marks => (26.0, 70.0),
            _ => (7.0, 90.0),
        };
        top + (scale.y(value) / 100.0).clamp(0.0, 1.0) * (bottom - top)
    }

    fn x(&self, at: usize, count: usize) -> f64 {
        if self.barred() {
            (at as f64 + 0.5) / count.max(1) as f64 * 100.0
        } else if count < 2 {
            self.right() / 2.0
        } else {
            at as f64 / (count - 1) as f64 * self.right()
        }
    }

    fn spots(&self, scale: &Scale, values: &[f64]) -> Vec<Spot> {
        let count = self.count().max(values.len());
        values.iter().enumerate().map(|(at, value)| (self.x(at, count), if value.is_finite() { self.y(scale, *value) } else { f64::NAN })).collect()
    }

    fn path(&self, spots: &[Spot], base: Option<f64>) -> String {
        let close = |first: f64, last: f64| base.map_or(String::new(), |base| format!(" L{last:.2} {base:.2} L{first:.2} {base:.2} Z"));
        runs(spots, false).iter().map(|run| {
            if let [(x, y)] = run[..] {
                let (from, to) = if spots.len() == 1 { (0.0, self.right()) } else { ((x - 0.6).max(0.0), (x + 0.6).min(100.0)) };
                return format!("M{from:.2} {y:.2} L{to:.2} {y:.2}{}", close(from, to));
            }
            if self.kind == Kind::Steps {
                let half = 50.0 / spots.len() as f64;
                let line = crate::kit::chart::steps(run, half);
                return format!("{line}{}", close(run[0].0 - half, run[run.len() - 1].0 + half));
            }
            let parts = if run.len() == spots.len() { self.parts } else { 0 };
            format!("{}{}", smooth(run, parts), close(run[0].0, run[run.len() - 1].0))
        }).collect()
    }

    pub fn said(&self) -> String {
        if self.secret {
            return format!("{}: chart without numbers", self.name);
        }
        let real: Vec<f64> = self.values.iter().copied().filter(|value| value.is_finite()).collect();
        let (Some(first), Some(last)) = (real.first(), real.last()) else { return format!("{}: no data", self.name) };
        if self.kind == Kind::Wins {
            let (won, lost) = (real.iter().filter(|value| **value > 0.0).count(), real.iter().filter(|value| **value < 0.0).count());
            return format!("{}: {won} up and {lost} down of {}", self.name, real.len());
        }
        let (low, high) = real.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)));
        let show = |value: f64| self.format.full(value);
        format!("{}: {} points from {} to {}, lowest {}, highest {}", self.name, real.len(), show(*first), show(*last), show(low), show(high))
    }

    pub fn tip(&self, at: usize) -> String {
        let value = self.values.get(at).map_or(super::figure::NOTHING.into(), |value| self.format.write(*value));
        match self.labels.get(at) {
            Some(label) if !label.is_empty() => format!("{label}: {value}"),
            _ => value,
        }
    }

    fn bar<N>(&self, scale: &Scale, value: f64, x: f64, wide: f64) -> Option<Part<N>> {
        if !value.is_finite() {
            return None;
        }
        let (top, tall) = if self.kind == Kind::Wins {
            if value > 0.0 { (6.0, 40.0) } else if value < 0.0 { (54.0, 40.0) } else { (47.0, 6.0) }
        } else {
            let (base, end) = (self.y(scale, 0.0), self.y(scale, value));
            let tall = (base - end).abs().max(1.5);
            (if value < 0.0 { base } else { base - tall }, tall)
        };
        let tone = if value < 0.0 { "ot-sa-bar ot-sa-neg" } else if self.kind == Kind::Wins && value > 0.0 { "ot-sa-bar ot-sa-pos" } else { "ot-sa-bar" };
        Some(part("rect", tone).set("x", pc(x)).set("y", pc(top)).set("width", pc(wide)).set("height", pc(tall)).set("rx", "2").set("fill", "currentColor"))
    }

    fn ink<N>(&self, scale: &Scale) -> Vec<Part<N>> {
        let count = self.count();
        let mut out = Vec::new();
        if self.grid {
            let lines = scale.ticks.iter().map(|tick| part("rect", "ot-sa-rule").set("x", "0").set("width", "100%").set("height", "1").set("y", pc(self.y(scale, *tick))));
            out.push(svg("ot-sa-flat").all(lines));
        }
        if let Some((low, high)) = self.band {
            let (top, end) = (self.y(scale, low.max(high)), self.y(scale, low.min(high)));
            out.push(svg("ot-sa-flat").add(part("rect", "ot-sa-band").set("x", "0").set("width", "100%").set("y", pc(top)).set("height", pc(end - top))));
        }
        if !self.compare.is_empty() {
            let spots = self.spots(scale, &self.compare);
            out.push(stretched("ot-sa-line ot-sa-past").add(part("path", "").set("d", self.path(&spots, None))));
        }
        let spots = self.spots(scale, &self.values);
        match self.kind {
            Kind::Bars | Kind::Wins => {
                let wide = 100.0 / count.max(1) as f64;
                let part_of = if count > 40 { 0.8 } else { 0.7 };
                let thick = (wide * part_of).min(14.0);
                let last = self.values.iter().rposition(|value| value.is_finite());
                let bars = self.values.iter().enumerate().filter_map(|(at, value)| {
                    let lit = self.scrub.as_ref().and_then(|(_, at)| *at).or(last) == Some(at);
                    self.bar(scale, *value, wide * at as f64 + (wide - thick) / 2.0, thick).map(|bar: Part<N>| bar.when(lit, "data-lit", ""))
                });
                out.push(svg("ot-sa-flat ot-sa-bars").all(bars));
            }
            Kind::Dots => {
                let dots = spots.iter().filter(|(_, y)| y.is_finite()).map(|(x, y)| part("circle", "").set("cx", pc(*x)).set("cy", pc(*y)).set("r", "2.5").set("fill", "currentColor"));
                out.push(svg("ot-sa-flat").all(dots));
            }
            _ => {
                if self.kind != Kind::Line {
                    out.push(stretched(if self.right() < 100.0 { "ot-sa-fade ot-sa-soft" } else { "ot-sa-fade" }).add(part("path", "").set("d", self.path(&spots, Some(100.0))).set("fill", "currentColor")));
                }
                let line = part("path", "").set("d", self.path(&spots, None));
                match &self.scrub {
                    Some((uid, Some(at))) => {
                        let edge = spots.get(*at).map_or(100.0, |(x, _)| if *at + 1 == count { 101.0 } else { *x });
                        out.push(stretched("ot-sa-line ot-sa-rest").add(line));
                        let clip = part("clipPath", "").set("id", format!("{uid}-cut")).add(part("rect", "").set("x", "-1").set("y", "-10").set("width", format!("{:.2}", edge + 1.0)).set("height", "120"));
                        out.push(stretched("ot-sa-line").add(clip).add(part("path", "").set("d", self.path(&spots, None)).set("clip-path", format!("url(#{uid}-cut)"))));
                    }
                    _ => out.push(stretched("ot-sa-line").add(line)),
                }
            }
        }
        if let Some(target) = self.target {
            let y = pc(self.y(scale, target));
            out.push(svg("ot-sa-flat").add(part("line", "ot-sa-aim").set("x1", "0").set("x2", "100%").set("y1", y.clone()).set("y2", y)));
        }
        out
    }

    fn points<N>(&self, scale: &Scale, spots: &[Spot]) -> Option<Part<N>> {
        let mut all = Vec::new();
        let real = || spots.iter().enumerate().filter(|(_, (_, y))| y.is_finite());
        let write = |at: usize, up: bool| {
            let (x, y) = spots[at];
            let side = if x < 12.0 { "start" } else if x > 88.0 { "end" } else { "middle" };
            let y = if self.barred() && up { self.y(scale, self.values[at]) } else { y };
            let class = if up { "ot-sa-note" } else { "ot-sa-note ot-sa-low" };
            part("text", class).set("x", pc(x)).set("dx", if side == "start" { "6" } else { "0" }).set("y", pc(y)).set("text-anchor", side).set("dy", if up { "-8" } else { "14" }).say(self.format.short(self.values[at]))
        };
        let dot = |at: usize, class: &'static str, wide: &'static str| part("circle", class).set("cx", pc(spots[at].0)).set("cy", pc(spots[at].1)).set("r", wide);
        if self.marks {
            let high = real().min_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).map(|(at, _)| at);
            let low = real().rev().max_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).map(|(at, _)| at);
            if let Some(high) = high {
                if !self.barred() {
                    all.push(dot(high, "ot-sa-spot", "3"));
                }
                all.push(write(high, true));
            }
            if let (Some(low), false) = (low.filter(|low| Some(*low) != high), self.barred()) {
                all.push(dot(low, "ot-sa-spot", "3"));
                all.push(write(low, false));
            }
        }
        if let (true, Some((last, _))) = ((self.live || self.marks) && !self.barred(), real().next_back()) {
            if self.live {
                all.push(dot(last, "ot-sa-ping", "4"));
            }
            all.push(dot(last, "ot-sa-tail", "4"));
        }
        (!all.is_empty()).then(|| svg("ot-sa-flat ot-sa-spots").all(all))
    }

    fn picks(&self) -> Vec<usize> {
        let count = self.count();
        if count <= ZONES { (0..count).collect() } else { (0..ZONES).map(|at| (at * (count - 1) + (ZONES - 1) / 2) / (ZONES - 1)).collect() }
    }

    pub fn axis<N>(&self) -> Option<Part<N>> {
        let count = self.count();
        if self.labels.is_empty() || count == 0 {
            return None;
        }
        let wide = self.labels.iter().map(|label| super::letters(label)).max().unwrap_or(1).max(3);
        let most = (42 / (wide + 2)).max(2);
        let step = (count - 1) / most + 1;
        let texts = (0..count).step_by(step).filter_map(|at| self.labels.get(at).map(|label| (at, label))).map(|(at, label)| {
            let x = self.x(at, count);
            let side = if self.barred() || x > 2.0 && x < 98.0 { "middle" } else if x <= 2.0 { "start" } else { "end" };
            part("text", "").set("x", pc(x)).set("y", "14").set("text-anchor", side).say(label.clone())
        });
        Some(svg("ot-sa-axis").all(texts))
    }

    fn zones<N>(&self, scale: &Scale) -> Part<N> {
        let picks = self.picks();
        let count = picks.len();
        let row = part("span", "ot-sa-zones").set("aria-hidden", "true").when(!self.barred() && count > 1, "data-edge", "").when(self.right() < 100.0, "data-cut", "");
        let scrub = self.scrub.is_some();
        let all = picks.into_iter().enumerate().map(|(place, at)| {
            let zone = part("span", "ot-sa-z");
            if scrub {
                return zone.on("pointermove", Act::Stat(Deed::At(at))).on("pointerdown", Act::Stat(Deed::At(at)));
            }
            let value = self.values[at];
            let first = !self.barred() && count > 1 && place == 0;
            let last = !self.barred() && count > 1 && place + 1 == count;
            let x = if first { 0.0 } else if last { 100.0 } else { 50.0 };
            let mut mark = svg("ot-sa-flat").add(part("rect", "ot-sa-hair").set("x", pc(x)).set("width", "1").set("height", "100%"));
            if value.is_finite() {
                if matches!(self.kind, Kind::Bars | Kind::Wins) {
                    mark = svg("ot-sa-flat").all(self.bar::<N>(scale, value, if count > 40 { 10.0 } else { 15.0 }, if count > 40 { 80.0 } else { 70.0 }).map(|bar| bar.set("data-lit", "")).filter(|_| count > 6));
                } else {
                    mark = mark.add(part("circle", "ot-sa-tail").set("cx", pc(x)).set("cy", pc(self.y(scale, value))).set("r", "4"));
                }
            }
            let near = place as f64 / count.max(1) as f64;
            let mut tip = part("span", "ot-sa-tip").set("data-side", if near < 0.28 { "start" } else if near > 0.7 { "end" } else { "mid" });
            if let Some(label) = self.labels.get(at).filter(|label| !label.is_empty()) {
                tip = tip.add(part("span", "ot-sa-when").say(label.clone()));
            }
            tip = tip.add(part("b", "").say(if self.kind == Kind::Wins { (if value > 0.0 { "Up" } else if value < 0.0 { "Down" } else { "Level" }).to_string() } else { self.format.write(value) }));
            if let Some(past) = self.compare.get(at) {
                tip = tip.add(part("span", "ot-sa-when").say(format!("{} {}", if self.compare_name.is_empty() { "before" } else { &self.compare_name }, self.format.write(*past))));
            }
            zone.add(mark).add(tip)
        });
        row.all(all)
    }

    fn cursor<N>(&self, scale: &Scale, at: Option<usize>) -> Part<N> {
        let spots = self.spots(scale, &self.values);
        let place = at.unwrap_or(self.count().saturating_sub(1));
        let (x, y) = spots.get(place).copied().unwrap_or((100.0, 50.0));
        let y = if y.is_finite() { y } else { 50.0 };
        let mut all = svg("ot-sa-flat ot-sa-spots ot-sa-cursor").when(at.is_some(), "data-on", "").add(part("rect", "ot-sa-hair").set("x", pc(x)).set("width", "1").set("height", "100%"));
        if !self.barred() {
            if let Some(past) = self.compare.get(place).filter(|past| past.is_finite()) {
                all = all.add(part("circle", "ot-sa-ghost").set("cx", pc(x)).set("cy", pc(self.y(scale, *past))).set("r", "3"));
            }
            all = all.add(part("circle", "ot-sa-tail").set("cx", pc(x)).set("cy", pc(y)).set("r", "5"));
        }
        all
    }

    pub fn draw<N>(&self, class: &str) -> Part<N> {
        let scale = self.scale();
        let art = part("span", "ot-sa-ink").set("role", "img").set("aria-label", self.said()).all(self.ink(&scale));
        let mut root = part("div", class).add(art).all(self.points(&scale, &self.spots(&scale, &self.values)));
        if self.grid {
            let texts = scale.ticks.iter().map(|tick| part("text", "ot-sa-tick").set("x", "100%").set("dx", "8").set("y", pc(self.y(&scale, *tick))).set("dy", "4").say(self.format.short(*tick)));
            root = root.add(svg("ot-sa-flat ot-sa-spots").all(texts));
        }
        if let (Some(target), false) = (self.target, self.target_name.is_empty()) {
            let y = self.y(&scale, target);
            let far = |value: Option<&f64>| value.filter(|value| value.is_finite()).map_or(100.0, |value| (self.y(&scale, *value) - y).abs());
            let (x, dx, side) = if far(self.values.first()) > far(self.values.last()) { ("0", "8", "start") } else { ("100%", "-8", "end") };
            root = root.add(svg("ot-sa-flat ot-sa-spots").add(part("text", "ot-sa-goal").set("x", x).set("dx", dx).set("y", pc(y)).set("dy", if y > 18.0 { "-6" } else { "14" }).set("text-anchor", side).say(self.target_name.clone())));
        }
        if self.quiet || self.empty() {
            return root;
        }
        let Some((uid, at)) = &self.scrub else { return root.add(self.zones(&scale)) };
        let last = self.count().saturating_sub(1);
        let now = at.unwrap_or(last);
        let hand = part("input", "ot-sa-hand")
            .set("id", format!("{uid}-hand"))
            .set("type", "range")
            .set("form", "")
            .set("min", "0")
            .set("max", last.to_string())
            .set("value", now.to_string())
            .set("aria-label", format!("Move along {}", self.name))
            .set("aria-valuetext", self.tip(now))
            .on("input", Act::Stat(Deed::Slide))
            .on("pointerup", Act::Stat(Deed::Leave))
            .on("pointercancel", Act::Stat(Deed::Leave))
            .on("blur", Act::Stat(Deed::Leave))
            .on("keydown", Act::Stat(Deed::SlideKey));
        let pad = part("div", "ot-sa-pad").on("pointerleave", Act::Stat(Deed::Leave)).add(self.zones(&scale)).add(hand);
        root.add(self.cursor(&scale, *at)).add(pad)
    }
}

pub fn heat<N>(values: &[f64], labels: &[String], name: &str, format: &Format) -> Part<N> {
    let top = values.iter().copied().filter(|value| value.is_finite()).fold(0.0, f64::max);
    let total: f64 = values.iter().filter(|value| value.is_finite()).sum();
    let cells = values.iter().enumerate().map(|(at, value)| {
        let text = match labels.get(at) {
            Some(label) => format!("{label}: {}", format.write(*value)),
            None => format.write(*value),
        };
        part("i", "").set("data-l", level(*value, top).to_string()).set("title", text)
    });
    part("div", "ot-sa-heat").set("role", "img").set("aria-label", format!("{name}: {} in {} days, busiest {}", format.write(total), values.len(), format.write(top))).all(cells)
}

pub fn candles<N>(rows: &[Vec<f64>], labels: &[String], name: &str, format: &Format, class: &str) -> Part<N> {
    let rows: Vec<[f64; 4]> = rows.iter().filter(|row| row.len() >= 4 && row.iter().all(|value| value.is_finite())).map(|row| [row[0], row[1], row[2], row[3]]).collect();
    let (low, high) = rows.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)));
    let y = |value: f64| if high > low { 4.0 + (high - value) / (high - low) * 92.0 } else { 50.0 };
    let wide = 100.0 / rows.len().max(1) as f64;
    let show = |value: f64| format.write(value);
    let sticks = rows.iter().enumerate().flat_map(|(at, [open, top, bottom, close])| {
        let class = if close >= open { "ot-sa-pos" } else { "ot-sa-neg" };
        let (start, end) = (y(open.max(*close)), y(open.min(*close)));
        let x = wide * at as f64;
        [
            part("rect", format!("{class} ot-sa-wick")).set("x", pc(x + wide / 2.0)).set("width", "1").set("y", pc(y(*top))).set("height", pc(y(*bottom) - y(*top))).set("fill", "currentColor"),
            part("rect", class).set("x", pc(x + wide * 0.18)).set("width", pc(wide * 0.64)).set("y", pc(start)).set("height", pc((end - start).max(1.2))).set("rx", "1").set("fill", "currentColor"),
        ]
    });
    let said = match (rows.first(), rows.last()) {
        (Some(first), Some(last)) => format!("{name}: {} candles, opened at {}, closed at {}, lowest {}, highest {}", rows.len(), show(first[0]), show(last[3]), show(low), show(high)),
        _ => format!("{name}: no data"),
    };
    let zones = rows.iter().enumerate().map(|(at, [open, top, bottom, close])| {
        let near = at as f64 / rows.len() as f64;
        let label = labels.get(at).map(|label| part("span", "ot-sa-when").say(label.clone()));
        let tip = part("span", "ot-sa-tip").set("data-side", if near < 0.28 { "start" } else if near > 0.7 { "end" } else { "mid" }).all(label).add(part("b", "").say(show(*close))).add(part("span", "ot-sa-when").say(format!("O {} H {} L {}", show(*open), show(*top), show(*bottom))));
        part("span", "ot-sa-z").add(svg("ot-sa-flat").add(part("rect", "ot-sa-hair").set("x", "50%").set("width", "1").set("height", "100%"))).add(tip)
    });
    part("div", class)
        .add(part("span", "ot-sa-ink").set("role", "img").set("aria-label", said).add(svg("ot-sa-flat").all(sticks)))
        .add(part("span", "ot-sa-zones").set("aria-hidden", "true").all(zones))
}
