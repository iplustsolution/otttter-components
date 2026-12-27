use super::figure::{percent, read, Format};
use super::plot::{pc, smooth};
use crate::kit::cx;
use crate::kit::tick::{part, sign, Kid, Part};
use crate::{icons, Color, Num, Strs};

#[derive(Clone, Debug, PartialEq)]
pub enum Amount {
    Number(f64),
    Text(String),
}

impl From<&str> for Amount {
    fn from(text: &str) -> Amount {
        Amount::Text(text.into())
    }
}

impl From<String> for Amount {
    fn from(text: String) -> Amount {
        Amount::Text(text)
    }
}

macro_rules! amounts {
    ($($ty:ty)*) => {$(
        impl From<$ty> for Amount {
            fn from(value: $ty) -> Amount {
                Amount::Number(Num::from(value).get())
            }
        }
    )*};
}
amounts!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 Option<f64>);

#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    pub name: String,
    pub amount: Amount,
}

impl Share {
    pub fn value(&self) -> f64 {
        match &self.amount {
            Amount::Number(value) if value.is_finite() => *value,
            Amount::Number(_) => 0.0,
            Amount::Text(text) => read(text).unwrap_or(0.0),
        }
    }

    pub fn shown(&self, format: &Format) -> String {
        match &self.amount {
            Amount::Number(value) => format.write(*value),
            Amount::Text(text) => text.clone(),
        }
    }
}

impl<A: Into<String>, B: Into<Amount>> From<(A, B)> for Share {
    fn from((name, amount): (A, B)) -> Share {
        Share { name: name.into(), amount: amount.into() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shares(pub Vec<Share>);

impl<T: Into<Share>, const N: usize> From<[T; N]> for Shares {
    fn from(items: [T; N]) -> Shares {
        Shares(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Share>> From<Vec<T>> for Shares {
    fn from(items: Vec<T>) -> Shares {
        Shares(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Share> + Clone> From<&Vec<T>> for Shares {
    fn from(items: &Vec<T>) -> Shares {
        Shares(items.iter().cloned().map(Into::into).collect())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Good,
    Watch,
    Poor,
}

impl Mood {
    pub fn judge(value: f64, good: Option<f64>, warn: Option<f64>) -> Option<Mood> {
        if !value.is_finite() {
            return None;
        }
        Some(match (good, warn) {
            (Some(good), Some(warn)) if good >= warn => if value >= good { Mood::Good } else if value >= warn { Mood::Watch } else { Mood::Poor },
            (Some(good), Some(warn)) => if value <= good { Mood::Good } else if value <= warn { Mood::Watch } else { Mood::Poor },
            (Some(good), None) => if value >= good { Mood::Good } else { Mood::Poor },
            (None, Some(warn)) => if value >= warn { Mood::Watch } else { Mood::Good },
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Mood::Good => "good",
            Mood::Watch => "warn",
            Mood::Poor => "bad",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Mood::Good => "Good",
            Mood::Watch => "Watch",
            Mood::Poor => "Poor",
        }
    }

    pub fn ink(self) -> &'static str {
        match self {
            Mood::Good => "text-emerald-600 dark:text-emerald-500",
            Mood::Watch => "text-amber-600",
            Mood::Poor => "text-red-600 dark:text-red-500",
        }
    }
}

fn svg<N>(class: &str, view: &str) -> Part<N> {
    part("svg", class).set("viewBox", view).set("fill", "none").set("aria-hidden", "true")
}

pub fn fraction(value: f64) -> f64 {
    let value = if value.is_finite() { value } else { 0.0 };
    if value > 1.0 { value / 100.0 } else { value.max(0.0) }
}

pub fn ring<N>(share: f64, label: &str, inside: Vec<Part<N>>, class: &str) -> Part<N> {
    let lit = share.clamp(0.0, 1.0) * 100.0;
    let circle = |class: &'static str| part("circle", class).set("cx", "50").set("cy", "50").set("r", "43").set("pathLength", "100");
    let mut art = svg("", "0 0 100 100").add(circle("ot-sa-track"));
    if lit > 0.0 {
        art = art.add(circle("ot-sa-arc").set("stroke-dasharray", format!("{lit:.2} 100")).set("transform", "rotate(-90 50 50)"));
    }
    part("div", class).set("role", "img").set("aria-label", label).add(art).add(part("span", "ot-sa-core").set("aria-hidden", "true").all(inside))
}

fn around(place: f64, far: f64) -> (f64, f64) {
    let angle = std::f64::consts::PI * (1.0 - place);
    (100.0 + far * angle.cos(), 100.0 - far * angle.sin())
}

fn arc(from: f64, to: f64) -> String {
    let ((x, y), (end, low)) = (around(from, 84.0), around(to, 84.0));
    format!("M{x:.2} {y:.2}A84 84 0 0 1 {end:.2} {low:.2}")
}

pub struct Dial {
    pub value: f64,
    pub low: f64,
    pub high: f64,
    pub zones: Vec<(f64, &'static str)>,
}

impl Dial {
    pub fn place(&self, value: f64) -> f64 {
        if self.high > self.low && value.is_finite() { ((value - self.low) / (self.high - self.low)).clamp(0.0, 1.0) } else { 0.0 }
    }

    pub fn draw<N>(&self, label: &str, inside: Vec<Part<N>>) -> Part<N> {
        let here = self.place(self.value);
        let mut art = svg("", "0 0 200 116");
        if self.zones.is_empty() {
            art = art.add(part("path", "ot-sa-track").set("d", arc(0.0, 1.0)));
            if here > 0.0 {
                art = art.add(part("path", "ot-sa-arc").set("d", arc(0.0, 1.0)).set("pathLength", "100").set("stroke-dasharray", format!("{:.2} 200", here * 100.0)));
            }
        } else {
            let mut from = 0.0;
            let last = self.zones.len() - 1;
            for (at, (end, tone)) in self.zones.iter().enumerate() {
                let to = if at == last { 1.0 } else { self.place(*end).max(from) };
                let (start, stop) = (from + if at == 0 { 0.0 } else { 0.032 }, to - if at == last { 0.0 } else { 0.032 });
                let lit = (at == 0 && here <= to) || here > from && (here <= to || at == last);
                if to > from {
                    let middle = (from + to) / 2.0;
                    let (start, stop) = if start < stop { (start, stop) } else { (middle - 0.001, middle + 0.001) };
                    art = art.add(part("path", cx(&["ot-sa-zone", tone])).set("d", arc(start, stop)).when(lit, "data-lit", ""));
                }
                from = to;
            }
            let hand = part("g", "ot-sa-needle").set("transform", format!("rotate({:.1})", here * 180.0 - 90.0)).add(part("path", "").set("d", "M-3.4 0L-0.9 -64a.9 .9 0 0 1 1.8 0L3.4 0Z").set("fill", "currentColor"));
            art = art.add(part("g", "").set("transform", "translate(100 100)").add(hand).add(part("circle", "ot-sa-pin").set("r", "7")));
        }
        part("div", cx(&["ot-sa-gauge", if self.zones.is_empty() { "" } else { "ot-sa-needled" }])).add(art.set("role", "img").set("aria-label", label)).add(part("div", "ot-sa-core").all(inside))
    }
}

pub fn tones(names: Option<&Strs>, count: usize, falls: bool) -> Vec<&'static str> {
    let usual: &[Mood] = match (count, falls) {
        (0..=1, _) => &[Mood::Good],
        (2, true) => &[Mood::Good, Mood::Poor],
        (2, false) => &[Mood::Poor, Mood::Good],
        (_, true) => &[Mood::Good, Mood::Watch, Mood::Poor],
        _ => &[Mood::Poor, Mood::Watch, Mood::Good],
    };
    (0..count)
        .map(|at| match names.and_then(|names| names.get(at)) {
            Some(name) => Color::from(name).tone().text,
            None => usual[(at * usual.len() / count.max(1)).min(usual.len() - 1)].ink(),
        })
        .collect()
}

fn rail<N>(share: f64, class: &str) -> Part<N> {
    let share = share.clamp(0.0, 1.0) * 100.0;
    part("svg", "ot-sa-flat").set("aria-hidden", "true").add(part("rect", class).set("height", "100%").set("width", pc(share)).set("fill", "currentColor"))
}

fn meter<N>(label: &str, share: f64, said: String) -> Part<N> {
    part("div", "ot-sa-rail").set("role", "progressbar").set("aria-label", label).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", format!("{:.0}", share.clamp(0.0, 1.0) * 100.0)).set("aria-valuetext", said)
}

fn ends<N>(left: Part<N>, right: Part<N>) -> Part<N> {
    part("div", "ot-sa-ends").add(left).add(right)
}

pub struct Goal {
    pub value: f64,
    pub goal: f64,
    pub pace: Option<f64>,
    pub ink: &'static str,
}

impl Goal {
    pub fn share(&self) -> f64 {
        if self.goal > 0.0 && self.value.is_finite() { (self.value / self.goal).max(0.0) } else { 0.0 }
    }

    pub fn verdict(&self) -> (&'static str, String) {
        let share = self.share();
        if self.goal > 0.0 && share >= 1.0 {
            return ("good", "Goal reached".into());
        }
        let Some(pace) = self.pace.map(fraction) else { return ("", String::new()) };
        let gap = ((share - pace) * 100.0).round();
        if gap >= 1.0 {
            ("good", format!("{gap:.0}% ahead of pace"))
        } else if gap <= -1.0 {
            (if gap <= -10.0 { "bad" } else { "warn" }, format!("{:.0}% behind pace", -gap))
        } else {
            ("good", "On pace".into())
        }
    }

    pub fn draw<N>(&self, name: &str, format: &Format) -> Part<N> {
        let share = self.share();
        let (tone, verdict) = self.verdict();
        let left = self.goal - self.value;
        let said = format!("{} of {}, {}", format.full(self.value), format.full(self.goal), percent(share, format.place));
        let mut bar = meter(name, share, said).add(rail(share, "ot-sa-fill"));
        let mut under = part("span", "").say(if share >= 1.0 { if left < 0.0 { format!("{} over", format.write(-left)) } else { String::new() } } else { format!("{} to go", format.write(left)) });
        if let Some(pace) = self.pace.map(fraction).filter(|_| share < 1.0) {
            let pace = pace.clamp(0.0, 1.0);
            bar = bar.add(part("svg", "ot-sa-flat ot-sa-pace").set("aria-hidden", "true").add(part("rect", "").set("x", pc(pace * 100.0)).set("width", "2").set("height", "100%")));
            under = part("span", "").say(format!("{} expected today", format.write(self.goal * pace)));
        }
        let head = ends(part("span", "ot-sa-strong").say(percent(share, format.place)), part("span", "ot-sa-verdict").when(!tone.is_empty(), "data-tone", tone).say(verdict));
        let foot = ends(under, part("span", "").say(format!("Goal {}", format.write(self.goal))));
        part("div", cx(&["ot-sa-meter", self.ink])).add(head).add(bar).add(foot)
    }
}

pub fn quota<N>(name: &str, used: f64, limit: f64, format: &Format, ink: &'static str) -> Part<N> {
    let share = if limit > 0.0 && used.is_finite() { (used / limit).max(0.0) } else { 0.0 };
    let (tone, word) = if share >= 1.0 { ("bad", "Limit reached") } else if share >= 0.9 { ("bad", "Almost full") } else if share >= 0.75 { ("warn", "Filling up") } else { ("", "") };
    let ink = match tone {
        "bad" => Mood::Poor.ink(),
        "warn" => Mood::Watch.ink(),
        _ => ink,
    };
    let bar = meter(name, share, format!("{} of {} used", format.full(used), format.full(limit))).add(rail(share, "ot-sa-fill"));
    let free = if used >= limit { format!("{} over", format.write(used - limit)) } else { format!("{} left", format.write(limit - used)) };
    let word = (!word.is_empty()).then(|| part("span", "ot-sa-verdict").set("data-tone", tone).say(word));
    let head = part("div", "ot-sa-ends").add(part("span", "ot-sa-strong").say(format!("{} used", percent(share, format.place)))).all(word);
    part("div", cx(&["ot-sa-meter", ink])).add(head).add(bar).add(ends(part("span", "").say(free), part("span", "").say(format!("Limit {}", format.write(limit)))))
}

pub fn segments<N>(parts: &Shares, name: &str, format: &Format, inks: &[&'static str]) -> Part<N> {
    let total: f64 = parts.0.iter().map(|part| part.value().max(0.0)).sum();
    let gap = if parts.0.len() > 1 { 0.8 } else { 0.0 };
    let mut from = 0.0;
    let ink = |at: usize| inks[at % inks.len()];
    let bars: Vec<Part<N>> = parts.0.iter().enumerate().filter_map(|(at, share)| {
        let wide = if total > 0.0 { share.value().max(0.0) / total * 100.0 } else { 0.0 };
        let start = from;
        from += wide;
        (wide > 0.0).then(|| part("rect", ink(at)).set("x", pc(start + if start > 0.0 { gap / 2.0 } else { 0.0 })).set("width", pc((wide - if start > 0.0 { gap / 2.0 } else { 0.0 } - if from < 99.99 { gap / 2.0 } else { 0.0 }).max(0.3))).set("height", "100%").set("rx", "3").set("fill", "currentColor"))
    }).collect();
    let rows = parts.0.iter().enumerate().map(|(at, share)| {
        let of = if total > 0.0 { share.value().max(0.0) / total } else { 0.0 };
        part("li", "").add(part("i", cx(&["ot-sa-key", ink(at)])).set("aria-hidden", "true")).add(part("span", "ot-sa-name").say(share.name.clone())).add(part("span", "ot-sa-strong").say(share.shown(format))).add(part("span", "ot-sa-of").say(percent(of, format.place)))
    });
    part("div", "ot-sa-meter").add(part("svg", "ot-sa-flat ot-sa-split").set("aria-hidden", "true").all(bars)).add(part("ul", "ot-sa-legend").set("aria-label", format!("{name} by part")).all(rows))
}

pub fn funnel<N>(steps: &Shares, name: &str, format: &Format, ink: &'static str) -> Part<N> {
    let first = steps.0.first().map_or(0.0, Share::value);
    let share = |step: &Share| if first > 0.0 { (step.value() / first).clamp(0.0, 1.0) } else { 0.0 };
    let count = steps.0.len().max(1);
    let wide = 100.0 / count as f64;
    let mut top = Vec::new();
    let mut low = Vec::new();
    for (at, step) in steps.0.iter().enumerate() {
        let half = (share(step) * 46.0).max(1.5);
        let from = wide * at as f64;
        for x in [from, from + wide * 0.55] {
            top.push((x, 50.0 - half));
            low.push((x, 50.0 + half));
        }
    }
    if let Some((_, y)) = top.last().copied() {
        top.push((100.0, y));
        low.push((100.0, 100.0 - y));
    }
    low.reverse();
    let shape = format!("{} L{}Z", smooth(&top, 0), smooth(&low, 0).trim_start_matches('M'));
    let art = part("svg", "ot-sa-flow").set("viewBox", "0 0 100 100").set("preserveAspectRatio", "none").set("aria-hidden", "true").add(part("path", "").set("d", shape).set("fill", "currentColor"));
    let steps = steps.0.iter().enumerate().map(|(at, step)| {
        let kept = at.checked_sub(1).and_then(|before| steps.0.get(before)).map(|before| if before.value() > 0.0 { step.value() / before.value() } else { 0.0 });
        let text = kept.map(|kept| part("span", "ot-sa-kept").add(sign("", icons::arrow_right())).say(percent(kept, format.place)).add(part("span", "sr-only").say(" went on")));
        part("li", "")
            .add(part("span", "ot-sa-name").say(step.name.clone()))
            .add(part("span", "ot-sa-strong").say(step.shown(format)))
            .add(part("span", "ot-sa-of").say(percent(share(step), format.place)))
            .add(part("svg", "ot-sa-flat").set("aria-hidden", "true").add(part("rect", "").set("x", pc(50.0 - share(step) * 50.0)).set("width", pc(share(step) * 100.0)).set("height", "100%").set("rx", "4").set("fill", "currentColor")))
            .all(text)
    });
    part("div", cx(&["ot-sa-funnel", ink])).set("data-count", count.min(8).to_string()).add(art).add(part("ol", "").set("aria-label", format!("{name}, step by step")).all(steps))
}

pub struct Bullet {
    pub value: f64,
    pub target: Option<f64>,
    pub zones: Vec<f64>,
    pub high: f64,
}

impl Bullet {
    pub fn draw<N>(&self, name: &str, format: &Format, ink: &'static str) -> Part<N> {
        let place = |value: f64| if self.high > 0.0 { (value / self.high).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
        let mut from = 0.0;
        let bands = self.zones.iter().enumerate().map(|(at, end)| {
            let start = from;
            from = place(*end);
            part("rect", "ot-sa-shade").set("data-l", at.min(3).to_string()).set("x", pc(start)).set("width", pc((from - start).max(0.0))).set("height", "100%")
        });
        let mut art = part("svg", "ot-sa-flat ot-sa-bullet").set("role", "img").set("aria-label", match self.target {
            Some(target) => format!("{name}: {} against a target of {}", format.full(self.value), format.full(target)),
            None => format!("{name}: {} of {}", format.full(self.value), format.full(self.high)),
        }).all(bands).add(part("rect", "ot-sa-fill").set("y", "33%").set("height", "34%").set("width", pc(place(self.value))).set("rx", "2").set("fill", "currentColor"));
        if let Some(target) = self.target {
            art = art.add(part("rect", "ot-sa-mark").set("x", pc(place(target))).set("y", "14%").set("height", "72%").set("width", "3").set("rx", "1.5"));
        }
        let foot = self.target.map(|target| ends(part("span", "").say(if self.value >= target { "Target reached" } else { "Below target" }), part("span", "").say(format!("Target {}", format.write(target)))));
        part("div", cx(&["ot-sa-meter", ink])).add(art).all(foot)
    }
}

pub fn people<N>(share: f64, name: &str, ink: &'static str) -> Part<N> {
    let lit = (fraction(share) * 100.0).round().clamp(0.0, 100.0) as usize;
    let all = (0..100).map(|at| part("circle", "").when(at < lit, "data-lit", "").set("cx", (at % 10 * 10 + 5).to_string()).set("cy", (at / 10 * 10 + 5).to_string()).set("r", "3.5"));
    part("svg", cx(&["ot-sa-people", ink])).set("viewBox", "0 0 100 100").set("fill", "currentColor").set("role", "img").set("aria-label", format!("{name}: {lit} of 100")).all(all)
}

pub fn battery<N>(level: f64, name: &str) -> Part<N> {
    let share = fraction(level).min(1.0);
    let mood = if share <= 0.2 { Mood::Poor } else if share <= 0.5 { Mood::Watch } else { Mood::Good };
    svg(&cx(&["ot-sa-battery", mood.ink()]), "0 0 56 26").set("role", "img").set("aria-label", format!("{name}: {:.0}% charged", share * 100.0))
        .add(part("rect", "ot-sa-case").set("x", "1").set("y", "1").set("width", "49").set("height", "24").set("rx", "7.5").set("stroke-width", "2"))
        .add(part("rect", "ot-sa-cap").set("x", "52").set("y", "8.5").set("width", "3").set("height", "9").set("rx", "1.5"))
        .add(part("rect", "ot-sa-fill").set("x", "4").set("y", "4").set("width", format!("{:.1}", (share * 43.0).max(if share > 0.0 { 4.0 } else { 0.0 }))).set("height", "18").set("rx", "4.5").set("fill", "currentColor"))
}

pub fn heat_bar<N>(value: f64, low: f64, high: f64, name: &str, format: &Format) -> Part<N> {
    let place = if high > low && value.is_finite() { ((value - low) / (high - low)).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
    let bar = part("div", "ot-sa-thermo").set("role", "img").set("aria-label", format!("{name}: {} between {} and {}", format.full(value), format.full(low), format.full(high))).add(part("svg", "ot-sa-flat").set("aria-hidden", "true").add(part("circle", "").set("cx", pc(place)).set("cy", "50%").set("r", "8")));
    part("div", "ot-sa-meter").add(bar).add(ends(part("span", "").say(format.write(low)), part("span", "").say(format.write(high))))
}

pub fn lights<N>(word: &str, name: &str) -> Part<N> {
    let on = match word.trim().to_lowercase().as_str() {
        "red" | "stop" | "bad" | "down" => 0,
        "amber" | "yellow" | "slow" | "warn" | "watch" => 1,
        _ => 2,
    };
    let all = [Mood::Poor, Mood::Watch, Mood::Good].into_iter().enumerate().map(|(at, mood)| part("i", mood.ink()).when(at == on, "data-lit", ""));
    part("span", "ot-sa-lights").set("role", "img").set("aria-label", format!("{name}: {}", ["stop", "slow", "go"][on])).all(all)
}

pub fn rows<N>(rows: &Shares, name: &str, format: &Format, ink: &'static str, bars: bool) -> Part<N> {
    let top = rows.0.iter().map(Share::value).fold(0.0, f64::max);
    let all = rows.0.iter().map(|row| {
        let wide = if top > 0.0 { (row.value() / top).max(0.0) } else { 0.0 };
        let bar = bars.then(|| rail(wide, ""));
        part("li", "").all(bar).add(part("span", "ot-sa-name").say(row.name.clone())).add(part("span", "ot-sa-strong").say(row.shown(format)))
    });
    part("ul", cx(&["ot-sa-rows", if bars { ink } else { "" }])).when(bars, "data-bars", "").set("aria-label", format!("{name}, row by row")).all(all)
}

pub fn versus<N>(a: &Share, b: &Share, format: &Format, inks: [&'static str; 2], faced: bool) -> Part<N> {
    let (left, right) = (a.value().max(0.0), b.value().max(0.0));
    if faced {
        let share = if left + right > 0.0 { left / (left + right) * 100.0 } else { 50.0 };
        let side = |of: &Share, ink: &'static str| part("span", "ot-sa-side").add(part("span", "ot-sa-name").add(part("i", cx(&["ot-sa-key", ink])).set("aria-hidden", "true")).say(of.name.clone())).add(part("span", "ot-sa-big").say(of.shown(format)));
        let bar = part("svg", "ot-sa-flat ot-sa-split").set("aria-hidden", "true")
            .add(part("rect", inks[0]).set("width", pc((share - 0.4).max(0.0))).set("height", "100%").set("rx", "3").set("fill", "currentColor"))
            .add(part("rect", inks[1]).set("x", pc((share + 0.4).min(100.0))).set("width", pc((99.6 - share).max(0.0))).set("height", "100%").set("rx", "3").set("fill", "currentColor"));
        return part("div", "ot-sa-meter").add(ends(side(a, inks[0]), side(b, inks[1]))).add(bar).add(ends(part("span", "").say(percent(share / 100.0, format.place)), part("span", "").say(percent(1.0 - share / 100.0, format.place))));
    }
    let top = left.max(right);
    let row = |of: &Share, ink: &'static str, old: bool| {
        let wide = if top > 0.0 { of.value().max(0.0) / top } else { 0.0 };
        part("li", "").when(old, "data-old", "").add(part("span", "ot-sa-name").say(of.name.clone())).add(part("span", "ot-sa-strong").say(of.shown(format))).add(part("span", cx(&["ot-sa-rail", ink])).add(rail(wide, "ot-sa-fill")))
    };
    part("ul", "ot-sa-pair").add(row(a, inks[0], false)).add(row(b, inks[0], true))
}

pub fn streak(days: &[f64]) -> usize {
    let done = |day: &f64| *day > 0.0;
    let open = days.last().is_some_and(|today| !done(today));
    days.iter().rev().skip(usize::from(open)).take_while(|day| done(day)).count()
}

pub fn days<N>(days: &[f64], labels: &[String], name: &str) -> Part<N> {
    let count = days.iter().filter(|day| **day > 0.0).count();
    let all = days.iter().enumerate().map(|(at, day)| {
        let done = *day > 0.0;
        let tick = done.then(|| sign("", icons::check()));
        let label = labels.get(at).map(|label| part("small", "").say(label.clone()));
        part("span", "ot-sa-day").when(done, "data-lit", "").when(at + 1 == days.len(), "data-today", "").add(part("i", "").all(tick)).all(label)
    });
    part("div", "ot-sa-days").set("role", "img").set("aria-label", format!("{name}: {count} of {} days", days.len())).all(all)
}

pub fn timeline<N>(steps: &Shares, name: &str, format: &Format) -> Part<N> {
    let all = steps.0.iter().map(|step| part("li", "").add(part("span", "ot-sa-name").say(step.name.clone())).add(part("span", "").say(step.shown(format))));
    part("ol", "ot-sa-time").set("aria-label", format!("{name}, what happened")).all(all)
}

pub fn grade(score: f64) -> (&'static str, Mood) {
    match score {
        score if score >= 90.0 => ("Excellent", Mood::Good),
        score if score >= 75.0 => ("Good", Mood::Good),
        score if score >= 50.0 => ("Fair", Mood::Watch),
        _ => ("Poor", Mood::Poor),
    }
}

pub fn letter(score: f64) -> &'static str {
    match score {
        score if score >= 90.0 => "A",
        score if score >= 80.0 => "B",
        score if score >= 70.0 => "C",
        score if score >= 60.0 => "D",
        score if score >= 50.0 => "E",
        _ => "F",
    }
}

pub fn clock<N>(left: i64) -> Part<N> {
    let left = left.max(0);
    let parts = [(left / 86_400, "days", "day"), (left / 3600 % 24, "hours", "hour"), (left / 60 % 60, "min", "min"), (left % 60, "sec", "sec")];
    let skip = usize::from(parts[0].0 == 0);
    let boxes = parts.iter().skip(skip).map(|(value, many, one)| {
        part("span", "ot-sa-tile").set("aria-hidden", "true").add(super::figure::cells(&format!("{value:02}"), false)).add(part("small", "").say(if *value == 1 { *one } else { *many }))
    });
    let said = parts.iter().take(3).filter(|(value, ..)| *value > 0).map(|(value, many, _)| format!("{value} {many}")).collect::<Vec<_>>().join(" ");
    part("span", "ot-sa-clock").all(boxes).add(Kid::Part(part("span", "sr-only").say(if said.is_empty() { "Less than a minute".to_string() } else { format!("{said} left") })))
}
