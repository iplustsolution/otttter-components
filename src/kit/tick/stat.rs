use std::collections::BTreeSet;

pub mod figure;
pub mod meter;
pub mod plot;
pub mod rich;
pub mod set;

use self::figure::{cells, letters, percent, Change, Format, NOTHING};
use self::meter::{fraction, Amount, Bullet, Dial, Goal, Mood, Share, Shares};
use self::plot::{Kind, Plot};
use self::set::Metrics;
use super::badge::count::clock;
use super::sect::Run;
use super::stat_css as css;
use super::{part, sign, Act, Kid, Part};
use crate::kit::chart::palette;
use crate::kit::display::{muted, panel_round, surface, tile_paint, PADDING, TILE, TILES};
use crate::kit::entry::Tell;
use crate::kit::{cx, fx, FOCUS_RING};
use crate::{icons, Color, Look, Num, Nums, Radius, Sets, Strs, Visual};

pub use self::rich::{Kit, Live, Mine};

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    At(usize),
    Slide,
    SlideKey,
    Leave,
    Period(usize),
    Tab(usize),
    TabKey(usize),
    Unit,
    Pin,
    Copy,
    Copied(u32),
    Goal,
    GoalType,
    GoalKey,
    GoalKeep,
    Refresh,
    Retry,
    Pick,
}

pub type Set = std::rc::Rc<dyn Fn(f64)>;

pub fn setter(set: impl Fn(f64) + 'static) -> Set {
    std::rc::Rc::new(set)
}

pub type Pinned = std::rc::Rc<dyn Fn(bool)>;

pub fn pinner(tell: impl Fn(bool) + 'static) -> Pinned {
    std::rc::Rc::new(tell)
}

macro_rules! stat_parts {
    (slots { $($slot:ident),* $(,)? } old { $($old:ident),* $(,)? } new { $($field:ident),* $(,)? }) => {
        impl<N> Stat<N> {
            fn extra(&self) -> bool {
                $(self.$field.is_some())||* || $(self.$slot.is_some())||* || self.look.words.iter().any(|word| !OLD.contains(word))
            }

            pub fn copy<M>(&self) -> Stat<M> {
                Stat { look: self.look.clone(), kids: Vec::new(), $($old: self.$old.clone(),)* $($field: self.$field.clone(),)* $($slot: None,)* }
            }

            pub fn wear(&mut self, other: &Stat<()>) {
                $(if other.$old.is_some() { self.$old = other.$old.clone(); })*
                $(if other.$field.is_some() { self.$field = other.$field.clone(); })*
                self.look.words.extend(other.look.words.iter().copied());
                self.look.color = other.look.color.or(self.look.color);
            }

            fn slots(&mut self) -> Vec<Option<N>> {
                vec![$(self.$slot.take()),*]
            }

            fn fill(&mut self, mut all: std::vec::IntoIter<Option<N>>) {
                $(self.$slot = all.next().flatten();)*
            }
        }
    };
}

const OLD: [&str; 5] = ["up", "down", "level", "inverse", "plain"];

props! {
    Stat [
        "up", "down", "level", "inverse", "plain", "inline", "compact", "split", "hero", "tile", "ticker", "center", "reverse", "accent", "versus", "roll", "still", "count_up", "live",
        "estimate", "stale", "loading", "mask", "alert", "flash", "scrub", "pin", "copy", "goal_edit", "announce", "marks", "quiet", "both", "faint", "beam", "shine", "spotlight", "tilt",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        label: String, value: String, change: String, hint: String, icon: Visual, href: String, label_class: String, value_class: String,
        aside: N, menu: N, footer: N, more: N,
        number: Num, format: String, currency: String, decimals: Num, locale: String, prefix: String, suffix: String, unit: String,
        from: Num, delta: Num, previous: String, good: Num, warn: Num, says: Strs,
        line: Nums, area: Nums, bars: Nums, steps: Nums, dots: Nums, winloss: Nums, heat: Nums, candles: Sets, compare: Nums, compare_text: String, target: Num, target_text: String, band: Nums, labels: Strs,
        place: String, chart_class: String,
        ring: Num, gauge: Num, min: Num, max: Num, zones: Nums, tones: Strs, progress: Num, goal: Num, pace: Num, segments: Shares, funnel: Shares, bullet: Num, people: Num, battery: Num, thermometer: Num,
        traffic: String, score: Num, quota: Num, limit: Num, streak: Nums, days: Strs, breakdown: Shares, top: Shares, timeline: Shares, a: Share, b: Share, until: String, left: i64,
        tip: String, badge: String, rank: Num, insight: String, updated: String, error: String, empty: String, loading: bool, busy: bool, alert: bool, live: bool, mask: bool,
        onrefresh: Run, onretry: Run, onpick: Run, select: String, picked: bool, beat: (i8, u32), fit: usize, more_text: String,
        periods: Metrics, period: String, units: Shares, remember: String, onperiod: Tell, ongoal: Set, onpin: Pinned,
    }
}

stat_parts! {
    slots { aside, menu, footer, more }
    old { label, value, change, hint, icon, href, label_class, value_class }
    new {
        number, format, currency, decimals, locale, prefix, suffix, unit, from, delta, previous, good, warn, says,
        line, area, bars, steps, dots, winloss, heat, candles, compare, compare_text, target, target_text, band, labels, place, chart_class,
        ring, gauge, min, max, zones, tones, progress, goal, pace, segments, funnel, bullet, people, battery, thermometer,
        traffic, score, quota, limit, streak, days, breakdown, top, timeline, a, b, until, left,
        tip, badge, rank, insight, updated, error, empty, loading, busy, alert, live, mask,
        onrefresh, onretry, onpick, select, picked, beat, fit, more_text,
        periods, period, units, remember, onperiod, ongoal, onpin,
    }
}

const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const LAYERS: [&str; 2] = ["beam", "spotlight"];
const BLEEDS: [&str; 5] = ["-mx-3 -mb-3", "-mx-4 -mb-4", "-mx-5 -mb-5 sm:-mx-6 sm:-mb-6", "-mx-6 -mb-6 sm:-mx-8 sm:-mb-8", "-mx-8 -mb-8 sm:-mx-10 sm:-mb-10"];
const SIDES: [&str; 5] = ["-mx-3", "-mx-4", "-mx-5 sm:-mx-6", "-mx-6 sm:-mx-8", "-mx-8 sm:-mx-10"];
const MIXES: &str = "[--sa-m:#1c1917] [--sa-p:#fff] [--sa-good:#047857] [--sa-warn:#b45309] [--sa-bad:#b91c1c] dark:[--sa-m:#fff] dark:[--sa-p:#1c1917] dark:[--sa-good:#6ee7b7] dark:[--sa-warn:#fcd34d] dark:[--sa-bad:#fca5a5]";
const FILLED: &str = "[--sa-m:#fff] [--sa-p:#1c1917] [--sa-good:#fff] [--sa-warn:#fff] [--sa-bad:#fff]";
const TOOL: &str = "ot-sa-tool focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-current";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seat {
    #[default]
    Card,
    Cell,
    Tab,
}

pub fn get(number: Option<Num>) -> Option<f64> {
    number.map(Num::get)
}

fn finite(number: Option<Num>) -> Option<f64> {
    get(number).filter(|value| value.is_finite())
}

impl<N> Stat<N> {
    pub fn trend(&self) -> i8 {
        if self.look.has("up") {
            return 1;
        }
        if self.look.has("down") {
            return -1;
        }
        if self.look.has("level") {
            return 0;
        }
        match self.change.as_deref().map(str::trim_start) {
            Some(change) if change.starts_with(['+', '↑', '▲']) => 1,
            Some(change) if change.starts_with(['-', '−', '↓', '▼']) => -1,
            _ => 0,
        }
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn filled(&self) -> bool {
        self.has("terminal") || !self.has("plain") && self.skin().is_none() && surface(&self.look).1
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn class(&self, seat: Seat, body: &str) -> String {
        let look = &self.look;
        let free = seat != Seat::Card || self.has("plain") || self.has("inline") && look.variant.is_none();
        let slim = self.has("compact") || self.has("ticker") || self.has("inline");
        let padding = if slim { look.pick(["p-2.5", "p-3", "p-4", "p-5", "p-6"]) } else { look.pick(PADDING) };
        let paint = if self.skin().is_some() { String::new() } else { surface(look).0 };
        let round = if look.radius.is_none() && matches!(self.skin(), Some("sketch" | "paper")) { "" } else { panel_round(look.radius_or(Radius::Lg)) };
        let panel = if free { String::new() } else { cx(&[round, &paint, padding]) };
        let link = self.href.is_some() || self.picked.is_some();
        look.finish(&cx(&[
            "group/stat relative flex min-w-0",
            match (self.shape(), self.has("reverse")) {
                ("inline" | "compact" | "ticker" | "split" | "score" | "aside", false) => "flex-row flex-wrap items-center",
                ("inline" | "compact" | "ticker" | "split" | "score" | "aside", true) => "flex-row-reverse flex-wrap items-center",
                (_, false) => "flex-col",
                (_, true) => "flex-col-reverse",
            },
            "transition duration-200",
            look.pick(["gap-1", "gap-1.5", "gap-2", "gap-2.5", "gap-3"]),
            &panel,
            body,
            if link && !free { "hover:-translate-y-0.5 hover:shadow-lg" } else { "" },
            if link { FOCUS_RING } else { "" },
            if link { look.tone_or(Color::Primary).focus } else { "" },
        ]))
    }

    fn label_classes(&self) -> String {
        crate::tw(&cx(&["truncate text-sm font-medium", self.soft()]), self.label_class.as_deref())
    }

    fn soft(&self) -> &'static str {
        if self.skin().is_some() && !self.filled() { "text-stone-600 dark:text-stone-300" } else { muted(self.filled()) }
    }

    fn value_classes(&self, shape: &str) -> String {
        let sizes = match shape {
            "hero" => ["ot-sa-hero"; 5],
            "card" | "split" | "tile" | "score" | "aside" => [""; 5],
            "compact" => ["text-base", "text-lg", "text-xl", "text-2xl", "text-3xl"],
            "inline" | "ticker" => ["text-sm", "text-sm", "text-base", "text-lg", "text-xl"],
            _ => ["text-xl", "text-2xl", "text-3xl", "text-3xl sm:text-4xl", "text-4xl sm:text-5xl"],
        };
        crate::tw(
            &cx(&[
                "min-w-0 break-words font-semibold tabular-nums tracking-[-0.03em]",
                self.look.pick(sizes),
                if self.filled() { "" } else { "text-stone-950 dark:text-white" },
            ]),
            self.value_class.as_deref(),
        )
    }

    fn change_classes(&self, way: i8) -> String {
        let good = if self.has("inverse") { -way } else { way };
        let colors = match (self.filled(), good) {
            (true, _) => "bg-white/20 text-current",
            (false, 1) if self.skin().is_some() => "bg-emerald-500/12 text-emerald-800 dark:bg-emerald-400/15 dark:text-emerald-300",
            (false, -1) if self.skin().is_some() => "bg-red-500/12 text-red-800 dark:bg-red-400/15 dark:text-red-300",
            (false, 1) => "bg-emerald-500/12 text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300",
            (false, -1) => "bg-red-500/12 text-red-700 dark:bg-red-400/15 dark:text-red-300",
            _ => "bg-stone-900/[0.06] text-stone-600 dark:bg-white/10 dark:text-stone-300",
        };
        cx(&["inline-flex shrink-0 items-center gap-0.5 rounded-full px-2 py-0.5 text-xs font-semibold tabular-nums [&_svg]:size-3.5", colors])
    }

    fn pill(&self, change: Change) -> Part<N> {
        let (word, arrow) = match change.way {
            1 => ("Up", icons::trending_up()),
            -1 => ("Down", icons::trending_down()),
            _ => ("No change", icons::minus()),
        };
        let pill = part("span", self.change_classes(change.way)).set("title", word).add(sign("inline-flex", arrow)).add(part("span", "sr-only").say(word).say(" "));
        if change.said == change.text {
            return pill.say(change.text);
        }
        pill.add(part("span", "").set("aria-hidden", "true").say(change.text)).add(part("span", "sr-only").say(change.said))
    }

    fn tile_classes(&self) -> String {
        let paint = if self.filled() { "bg-white/20 text-current".to_string() } else { tile_paint(&Look { variant: None, ..self.look.clone() }, Color::Primary) };
        cx(&[TILE, self.look.pick(TILES), &paint])
    }

    fn told(&self) -> Option<Change> {
        let text = self.change.as_deref()?.trim().trim_start_matches(['↑', '↓', '▲', '▼']).trim().to_string();
        Some(Change { way: self.trend(), said: text.clone(), text })
    }

    pub fn easy(&self) -> bool {
        !self.extra()
    }

    fn simple(mut self) -> Part<N> {
        let mut kids = std::mem::take(&mut self.kids).into_iter();
        let value = self.value.take().map(Kid::Text).or_else(|| kids.next().map(Kid::Own));
        let pill = self.told().map(|change| self.pill(change));
        let tile = self.icon.take().map(|icon| sign(&self.tile_classes(), icon));
        let hint = self.hint.take().map(|hint| part("p", cx(&["text-xs", muted(self.filled())])).say(hint));
        let mut root = part(if self.href.is_some() { "a" } else { "div" }, self.class(Seat::Card, "")).put("href", self.href.clone()).put("id", self.look.id.clone())
            .add(part("div", "flex items-start justify-between gap-3").add(part("p", self.label_classes()).all(self.label.take().map(Kid::Text))).all(tile))
            .add(part("div", "flex flex-wrap items-baseline gap-x-2.5 gap-y-1").add(part("p", self.value_classes("")).all(value)).all(pill))
            .all(hint)
            .all(kids.map(Kid::Own));
        root.main = true;
        root
    }

    pub fn style(&self) -> Format {
        let mut format = Format::new(self.format.as_deref(), self.currency.as_deref(), self.locale.as_deref());
        format.decimals = get(self.decimals).map(|places| places.clamp(0.0, 12.0) as usize);
        format.prefix = self.prefix.clone().unwrap_or_default();
        format.suffix = self.suffix.clone().unwrap_or_default();
        format
    }

    fn series(&self) -> Option<(Kind, &Nums)> {
        [(Kind::Area, &self.area), (Kind::Line, &self.line), (Kind::Bars, &self.bars), (Kind::Steps, &self.steps), (Kind::Dots, &self.dots), (Kind::Wins, &self.winloss)]
            .into_iter()
            .find_map(|(kind, values)| values.as_ref().map(|values| (kind, values)))
    }

    pub fn points(&self) -> Option<&Nums> {
        self.series().map(|(_, values)| values)
    }

    pub fn main_number(&self) -> Option<f64> {
        if self.value.is_some() {
            return None;
        }
        let streak = || self.streak.as_ref().map(|days| meter::streak(&days.0) as f64);
        let end = || self.points().filter(|_| self.has("scrub")).and_then(|values| values.iter().rev().copied().find(|value| value.is_finite()));
        get(self.number)
            .or(get(self.progress))
            .or(get(self.quota))
            .or(get(self.bullet))
            .or(get(self.gauge))
            .or(get(self.score))
            .or_else(streak)
            .or(self.a.as_ref().map(Share::value).filter(|_| !self.has("versus")))
            .or(get(self.thermometer))
            .or_else(end)
    }

    fn shift(&self, format: &Format) -> Option<Change> {
        if self.change.is_some() {
            return self.told();
        }
        let now = self.main_number()?;
        if let Some(delta) = finite(self.delta) {
            return format.change(now, now - delta, true);
        }
        let past = finite(self.from).or(self.b.as_ref().filter(|_| !self.has("versus")).map(Share::value))?;
        format.change(now, past, self.has("both"))
    }

    fn mood(&self) -> Option<Mood> {
        if let Some(score) = finite(self.score) {
            return Some(meter::grade(score).1);
        }
        Mood::judge(self.main_number()?, finite(self.good), finite(self.warn))
    }

    pub fn ink(&self) -> &'static str {
        if self.filled() {
            return "text-current";
        }
        match self.mood().filter(|_| self.look.color.is_none()) {
            Some(mood) => mood.ink(),
            None => palette(&self.look, None)[0],
        }
    }

    fn inks(&self) -> Vec<&'static str> {
        if self.filled() { vec!["text-current", "text-current opacity-75", "text-current opacity-55", "text-current opacity-40", "text-current opacity-25"] } else { palette(&self.look, self.tones.as_ref()) }
    }

    fn figure(&self, format: &Format) -> (Option<Part<N>>, usize) {
        if self.until.is_some() || self.left.is_some() {
            let left = self.left.unwrap_or(0);
            return (Some(if self.has("inline") || self.has("compact") { cells(&clock(left).shown, false) } else { meter::clock(left) }), 0);
        }
        let value = self.main_number();
        let shown = match (&self.value, value) {
            (Some(text), _) => text.clone(),
            (_, Some(value)) => format.write(value),
            _ => return (None, 0),
        };
        let real = value.is_some_and(f64::is_finite) || self.value.is_some();
        let said = match value {
            Some(value) if value.is_finite() => format.full(value),
            Some(_) => "No data".into(),
            None => shown.clone(),
        };
        let long = letters(&shown) + self.unit.as_ref().map_or(0, |unit| letters(unit) / 2);
        let rolls = real && !self.has("still") && (value.is_some() || self.has("roll") || self.has("count_up"));
        let mut seen = part("span", "ot-sa-fit").set("aria-hidden", "true");
        if self.has("estimate") {
            seen = seen.add(part("span", "ot-sa-near").say("~"));
        }
        seen = if rolls { seen.add(cells(&shown, self.has("count_up"))) } else { seen.say(shown) };
        if let Some(unit) = &self.unit {
            seen = seen.add(part("span", "ot-sa-unit").say(unit.clone()));
        }
        let unit = self.unit.as_ref().map_or(String::new(), |unit| format!(" {unit}"));
        let heard = part("span", "sr-only").when(self.has("announce"), "role", "status").say(format!("{}{said}{unit}", if self.has("estimate") { "about " } else { "" }));
        (Some(part("span", "ot-sa-open").add(seen).add(heard)), long)
    }

    pub fn long(&self) -> usize {
        self.figure(&self.style()).1
    }

    fn plot(&self, name: &str, format: &Format, live: Option<&Live>) -> Option<Plot> {
        let (kind, values) = self.series()?;
        let band = self.band.as_ref().filter(|band| band.len() > 1).map(|band| (band.0[0], band.0[1]));
        Some(Plot {
            kind,
            name: name.into(),
            values: values.0.clone(),
            labels: self.labels.clone().unwrap_or_default().0,
            compare: self.compare.clone().unwrap_or_default().0,
            compare_name: self.compare_text.clone().unwrap_or_default(),
            target: finite(self.target).filter(|_| self.bullet.is_none()),
            target_name: self.target_text.clone().unwrap_or_default(),
            band,
            marks: self.has("marks"),
            live: self.lives(),
            quiet: self.has("quiet") || self.has("inline"),
            secret: self.has("mask") || self.mask.is_some(),
            grid: false,
            parts: live.map_or(0, |live| live.parts),
            scrub: live.filter(|_| self.has("scrub")).map(|live| (live.uid.clone(), live.at)),
            format: format.clone(),
        })
    }

    fn lives(&self) -> bool {
        self.has("live") || self.live == Some(true)
    }

    fn shape(&self) -> &'static str {
        ["inline", "compact", "split", "hero", "tile", "ticker"].into_iter().find(|word| self.has(word)).unwrap_or(match self.place.as_deref() {
            Some("right") => "split",
            Some("behind") => "tile",
            Some("inline") => "aside",
            _ if self.score.is_some() => "score",
            _ => "card",
        })
    }

    fn art(&self, name: &str, format: &Format, live: Option<&Live>, last: bool) -> Option<Part<N>> {
        let bleed = last && matches!(self.shape(), "card" | "hero") && !self.has("plain") && self.place.as_deref() != Some("inside");
        let wide = !bleed && matches!(self.shape(), "card" | "hero") && !self.has("plain") && (self.periods.is_some() || self.has("scrub"));
        let class = cx(&["ot-sa-plot", if bleed { self.look.pick(BLEEDS) } else if wide { self.look.pick(SIDES) } else { "" }, if bleed { "ot-sa-bleed" } else { "" }, self.ink()]);
        let class = crate::tw(&class, self.chart_class.as_deref());
        if let Some(plot) = self.plot(name, format, live) {
            return Some(plot.draw(&class));
        }
        let labels = || self.labels.clone().unwrap_or_default().0;
        if let Some(rows) = &self.candles {
            return Some(plot::candles(&rows.0, &labels(), name, format, &class));
        }
        self.heat.as_ref().map(|heat| part("div", cx(&["ot-sa-heated", self.ink()])).add(plot::heat(&heat.0, &labels(), name, format)))
    }

    fn lower(&self) -> bool {
        let lists = [&self.segments, &self.funnel, &self.breakdown, &self.top, &self.timeline].iter().any(|parts| parts.is_some());
        let bars = [self.progress, self.quota, self.bullet, self.thermometer].iter().any(Option::is_some);
        lists || bars || self.streak.is_some() || self.insight.is_some() || self.footer.is_some() || self.more.is_some() || self.b.is_some() || self.periods.is_some() || self.has("goal_edit")
    }

    fn meters(&self, name: &str, format: &Format) -> Vec<Part<N>> {
        let ink = self.ink();
        let mut out = Vec::new();
        if let Some(value) = get(self.progress) {
            out.push(Goal { value, goal: finite(self.goal).unwrap_or(100.0), pace: finite(self.pace), ink }.draw(name, format));
        }
        if let Some(used) = get(self.quota) {
            out.push(meter::quota(name, used, finite(self.limit).unwrap_or(100.0), format, ink));
        }
        if let Some(value) = get(self.bullet) {
            let zones = self.zones.clone().unwrap_or_default().0;
            let target = finite(self.target);
            let high = finite(self.max).unwrap_or_else(|| zones.iter().copied().chain(target).chain([value]).fold(0.0, f64::max));
            out.push(Bullet { value, target, zones, high }.draw(name, format, ink));
        }
        if let Some(value) = finite(self.thermometer) {
            out.push(meter::heat_bar(value, finite(self.min).unwrap_or(0.0), finite(self.max).unwrap_or(100.0), name, format));
        }
        if let (Some(a), Some(b)) = (&self.a, &self.b) {
            let inks = self.inks();
            out.push(meter::versus(a, b, format, [inks[0], if self.has("versus") { inks[1] } else { inks[0] }], self.has("versus")));
        }
        if let Some(days) = &self.streak {
            out.push(part("div", cx(&["ot-sa-meter", ink])).add(meter::days(&days.0, &self.days.clone().unwrap_or_default().0, name)));
        }
        out.extend(self.segments.as_ref().map(|parts| meter::segments(parts, name, format, &self.inks())));
        out.extend(self.funnel.as_ref().map(|steps| meter::funnel(steps, name, format, ink)));
        out.extend(self.top.as_ref().map(|rows| meter::rows(rows, name, format, ink, true)));
        out.extend(self.breakdown.as_ref().map(|rows| meter::rows(rows, name, format, ink, false)));
        out.extend(self.timeline.as_ref().map(|steps| meter::timeline(steps, name, format)));
        out
    }

    fn dial(&self, name: &str, format: &Format, inside: Vec<Part<N>>) -> Option<Part<N>> {
        let value = get(self.gauge)?;
        let (low, high) = (finite(self.min).unwrap_or(0.0), finite(self.max).unwrap_or(100.0));
        let (good, warn) = (finite(self.good), finite(self.warn));
        let (mut ends, falls) = match (&self.zones, good, warn) {
            (Some(zones), ..) => (zones.0.clone(), self.has("inverse")),
            (None, Some(good), Some(warn)) => (vec![good.min(warn), good.max(warn)], good < warn),
            _ => (Vec::new(), false),
        };
        ends.retain(|end| *end < high);
        if !ends.is_empty() {
            ends.push(high);
        }
        let tones = meter::tones(self.tones.as_ref(), ends.len(), falls);
        let zones = ends.into_iter().zip(tones).collect();
        let said = format!("{name}: {} between {} and {}", format.full(value), format.full(low), format.full(high));
        Some(part("div", cx(&["ot-sa-dial", self.ink()])).add(Dial { value, low, high, zones }.draw(&said, inside)))
    }

    fn state(&self, mood: Mood) -> Part<N> {
        let at = match mood {
            Mood::Good => 0,
            Mood::Watch => 1,
            Mood::Poor => 2,
        };
        let word = self.says.as_ref().and_then(|says| says.get(at)).unwrap_or(mood.word()).to_string();
        let icon = [icons::circle_check(), icons::alert(), icons::octagon_x()].into_iter().nth(at);
        part("span", "ot-sa-verdict").set("data-tone", mood.name()).all(icon.map(|icon| sign("", icon))).say(word)
    }

    fn tool(&self, act: Deed, icon: impl Into<Visual>, name: String) -> Part<N> {
        part("button", TOOL).set("type", "button").set("aria-label", name).on("click", Act::Stat(act)).add(sign("", icon))
    }

    fn tools(&mut self, name: &str, live: Option<&Live>) -> Vec<Kid<N>> {
        let mut out: Vec<Kid<N>> = Vec::new();
        if let (Some(units), Some(live)) = (&self.units, live) {
            if let (Some(now), Some(next)) = (units.0.get(live.unit), units.0.get((live.unit + 1) % units.0.len().max(1))) {
                let button = part("button", cx(&[TOOL, "ot-sa-switch"])).set("type", "button").set("aria-label", format!("{}, show in {}", now.name, next.name)).on("click", Act::Stat(Deed::Unit));
                out.push(button.say(now.name.clone()).add(sign("", icons::repeat())).into());
            }
        }
        if self.onrefresh.is_some() {
            let busy = self.busy == Some(true);
            out.push(self.tool(Deed::Refresh, icons::refresh_cw(), format!("Refresh {name}")).when(busy, "data-busy", "").when(busy, "aria-disabled", "true").into());
        }
        if let (true, Some(live)) = (self.has("copy"), live) {
            let copied = live.copied;
            out.push(self.tool(Deed::Copy, if copied { icons::check() } else { icons::copy() }, if copied { "Copied".into() } else { format!("Copy {name}") }).when(copied, "data-on", "").into());
        }
        if let (true, Some(live)) = (self.has("pin"), live) {
            out.push(self.tool(Deed::Pin, icons::bookmark(), format!("Pin {name}")).set("aria-pressed", live.pinned.to_string()).when(live.pinned, "data-on", "").into());
        }
        if self.has("mask") || self.mask.is_some() {
            let eye = part("label", cx(&["ot-sa-tool ot-sa-eye", "has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-1 has-[:focus-visible]:outline-current"]))
                .add(part("input", "sr-only").set("type", "checkbox").set("form", "").set("aria-label", format!("Show {name}")).when(self.mask == Some(false), "checked", ""))
                .add(sign("ot-sa-seen", icons::eye()))
                .add(sign("ot-sa-hid", icons::eye_off()));
            out.push(eye.into());
        }
        out.extend(self.menu.take().map(Kid::Own));
        out.extend(self.aside.take().map(Kid::Own));
        out
    }

    fn head(&mut self, name: &str, live: Option<&Live>, seat: Seat, linked: bool, quiet: bool) -> Part<N> {
        let mut label = part("p", self.label_classes());
        label = match self.href.clone().filter(|_| linked) {
            Some(href) => {
                let mut link = part("a", cx(&["ot-sa-link", FOCUS_RING, self.look.tone_or(Color::Primary).focus])).set("href", href).say(self.label.take().unwrap_or_default());
                link.main = true;
                label.add(link)
            }
            None => label.all(self.label.take().map(Kid::Text)),
        };
        let mut row = part("div", "ot-sa-name-row");
        if let Some(rank) = get(self.rank) {
            row = row.add(part("span", "ot-sa-rank").say(format!("#{rank:.0}")));
        }
        if self.lives() {
            row = row.add(part("span", "ot-sa-live").set("aria-hidden", "true")).add(part("span", "sr-only").say("Live"));
        }
        if self.has("alert") || self.alert == Some(true) {
            row = row.add(sign("ot-sa-alarm", icons::alert())).add(part("span", "sr-only").say("Alert"));
        }
        row = row.add(label);
        if let Some(tip) = self.tip.take().filter(|_| seat != Seat::Tab) {
            let bubble = part("span", "ot-sa-hint").set("aria-hidden", "true").say(tip.clone());
            row = row.add(part("button", cx(&[TOOL, "ot-sa-info"])).set("type", "button").set("aria-label", format!("About {name}: {tip}")).add(sign("", icons::info())).add(bubble));
        }
        if let Some(badge) = self.badge.take() {
            row = row.add(part("span", "ot-sa-badge").say(badge));
        }
        if let Some(word) = &self.traffic {
            row = row.add(meter::lights(word, name));
        }
        let tools = if seat == Seat::Tab { Vec::new() } else { self.tools(name, live) };
        let tile = if quiet { None } else { self.icon.take().map(|icon| sign(&self.tile_classes(), icon)) };
        let mut head = part("div", "ot-sa-head").add(row);
        if !tools.is_empty() {
            head = head.add(part("div", "ot-sa-tools").all(tools));
        }
        head.all(tile)
    }

    fn below(&mut self) -> Option<Part<N>> {
        let class = cx(&["text-xs ot-sa-below", self.soft()]);
        let mut row = part("p", class);
        if let Some(previous) = self.previous.take() {
            row = row.add(part("span", "").say(format!("from {previous}")));
        }
        if let Some(hint) = self.hint.take() {
            row = row.add(part("span", "").say(hint));
        }
        if let Some(updated) = self.updated.take() {
            let stale = self.has("stale");
            row = row.add(part("span", "ot-sa-fresh").when(stale, "data-stale", "").all(stale.then(|| sign("", icons::clock()))).say(updated));
        }
        (!row.kids.is_empty()).then_some(row)
    }

    fn tabs(&self, live: &Live) -> Option<Part<N>> {
        let periods = self.periods.as_ref().filter(|periods| periods.0.len() > 1)?;
        let all = periods.0.iter().enumerate().map(|(at, period)| {
            let radio = part("input", "sr-only").set("type", "radio").set("form", "").set("name", format!("{}-period", live.uid)).set("value", at.to_string()).when(at == live.period, "checked", "").on("change", Act::Stat(Deed::Period(at)));
            part("label", "has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-1 has-[:focus-visible]:outline-current").when(at == live.period, "data-on", "").add(radio).add(part("span", "").say(period.name()))
        });
        let count = periods.0.len();
        Some(part("div", "ot-sa-tabs").set("role", "radiogroup").set("aria-label", "Period").set("data-at", live.period.to_string()).set("data-count", count.to_string()).all(all))
    }

    fn goal_box(&self, live: &Live, format: &Format) -> Option<Part<N>> {
        if !self.has("goal_edit") {
            return None;
        }
        let goal = finite(self.goal).unwrap_or(0.0);
        let Some(draft) = &live.draft else {
            return Some(part("button", "ot-sa-text focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-current").set("type", "button").set("id", format!("{}-edit", live.uid)).on("click", Act::Stat(Deed::Goal)).add(sign("", icons::pencil())).say(format!("Change the goal of {}", format.write(goal))));
        };
        let input = part("input", "ot-sa-field focus-visible:outline-2 focus-visible:outline-current").set("id", format!("{}-goal", live.uid)).set("form", "").set("inputmode", "decimal").set("autocomplete", "off").set("aria-label", "New goal").set("value", draft.clone()).on("input", Act::Stat(Deed::GoalType)).on("keydown", Act::Stat(Deed::GoalKey));
        Some(part("div", "ot-sa-edit").add(input).add(part("button", "ot-sa-text focus-visible:outline-2 focus-visible:outline-current").set("type", "button").on("click", Act::Stat(Deed::GoalKeep)).say("Save goal")))
    }

    pub fn pieces(mut self) -> [Option<Part<N>>; 4] {
        let name = self.name();
        let format = self.style();
        let change = self.shift(&format).map(|change| self.pill(change));
        self.look.words.push("quiet");
        let chart = self.plot(&name, &format, None).map(|plot| plot.draw(&cx(&["ot-sa-plot", self.ink()])));
        let value = self.figure(&format).0.map(|figure| part("span", "ot-sa-v").add(figure));
        let icon = self.icon.take().map(|icon| sign("ot-sa-mini", icon));
        let words = part("span", "ot-sa-cellname").all(icon).add(part("span", "").say(name)).all(self.hint.take().map(|hint| part("small", "").say(hint)));
        [Some(words), chart, value, change]
    }

    fn sheets(&self, shape: &str, live: bool, layers: &[&str]) -> String {
        let art = self.series().is_some() || self.candles.is_some();
        let meters = self.lower() || [self.gauge, self.ring, self.people, self.battery, self.score].iter().any(Option::is_some) || self.traffic.is_some() || self.left.is_some() || self.heat.is_some();
        let mut out = css::base();
        let mut add = |on: bool, sheet: fn() -> String| {
            if on {
                out.push_str(&sheet());
            }
        };
        add(art, css::plot);
        add(meters, css::meters);
        add(live, css::rich);
        if let Some(skin) = self.skin() {
            out.push_str(&css::hue(self.look.color.unwrap_or(Color::Primary)));
            out.push_str(&css::skin(skin));
        }
        if shape != "card" {
            out.push_str(&css::layout());
        }
        out.push_str(&fx::css(layers).unwrap_or_default());
        out
    }

    pub fn draw(self, live: Option<&Live>) -> Part<N> {
        let pressed = self.picked.is_some();
        let whole = self.seated(live, Seat::Card, true);
        if pressed { phrased(whole) } else { whole }
    }

    pub fn seated(mut self, live: Option<&Live>, seat: Seat, styled: bool) -> Part<N> {
        if live.is_none() && seat == Seat::Card && self.easy() {
            return self.simple();
        }
        let mut kids = std::mem::take(&mut self.kids).into_iter();
        let name = self.label.clone().filter(|label| !label.trim().is_empty()).unwrap_or_else(|| "Value".into());
        let format = self.style();
        let shape = self.shape();
        let mut layers: Vec<&str> = LAYERS.into_iter().filter(|name| self.has(name)).collect();
        if self.has("shine") {
            layers.push("glint");
        }
        if self.has("tilt") {
            layers.push("tilt");
        }
        let loading = self.has("loading") || self.loading == Some(true);
        let mood = self.mood();
        let change = self.shift(&format).filter(|_| !loading && self.error.is_none());
        let broken = self.error.take();
        let gone = !loading && broken.is_none() && self.main_number().is_some_and(|value| !value.is_finite());
        let (figure, long) = self.figure(&format);
        let own = if figure.is_none() { kids.next() } else { None };
        let has_figure = figure.is_some() || own.is_some();
        let mut figure: Option<Kid<N>> = figure.map(Kid::Part).or(own.map(Kid::Own));
        if loading {
            figure = Some(part("span", "ot-sa-bone").set("aria-hidden", "true").into());
        } else if broken.is_some() {
            figure = Some(part("span", "").set("aria-hidden", "true").say(NOTHING).into());
        }
        let extra: Vec<Kid<N>> = kids.map(Kid::Own).collect();
        let last = seat == Seat::Card && extra.is_empty() && !gone && !self.lower();
        let sheets = if styled { self.sheets(shape, live.is_some(), &layers) } else { String::new() };
        let masked = self.has("mask") || self.mask.is_some();
        let controls = masked || self.tip.is_some() || self.menu.is_some() || self.aside.is_some() || self.footer.is_some() || self.more.is_some() || self.onrefresh.is_some() || self.onretry.is_some() || live.is_some();
        let linked = self.href.is_some() && controls;
        let mut value = part("p", cx(&["ot-sa-v", &self.value_classes(shape)])).when(long > self.fit.unwrap_or(5), "data-long", &long.min(24).to_string()).all(figure);
        if masked {
            value = value.add(part("span", "ot-sa-shut").add(part("span", "").set("aria-hidden", "true").say("\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}")).add(part("span", "sr-only").say("Hidden")));
        }
        let ring = finite(self.ring).map(|share| {
            let share = fraction(share);
            let text = percent(share, format.place);
            meter::ring(share, &format!("{name}: {text}"), if has_figure { vec![part("span", "ot-sa-share").say(text)] } else { Vec::new() }, &cx(&["ot-sa-ring", self.ink()]))
        });
        let alone = ring.is_some() && !has_figure && !loading;
        if alone {
            value = value.say(percent(fraction(get(self.ring).unwrap_or(0.0)), format.place));
        }
        let pill = change.map(|change| {
            let pill = self.pill(change);
            match self.beat {
                Some((way, count)) if way != 0 => pill.set("data-flash", if way > 0 { "up" } else { "down" }).key(format!("flash{count}")),
                _ => pill,
            }
        });
        let state = mood.filter(|_| !loading && broken.is_none() && !gone).filter(|_| self.score.is_none() && (self.good.is_some() || self.warn.is_some())).map(|mood| self.state(mood));
        let tail: Vec<Part<N>> = pill.into_iter().chain(state).collect();
        let art = if loading && (self.series().is_some() || self.candles.is_some()) { Some(part("div", "ot-sa-plot ot-sa-bone").set("aria-hidden", "true")) } else { self.art(&name, &format, live, last).filter(|_| broken.is_none()) };
        let filled = self.filled();
        let flash = self.beat.filter(|(way, _)| *way != 0).map(|(way, count)| part("span", "ot-sa-flash").set("data-way", if way > 0 { "up" } else { "down" }).set("aria-hidden", "true").key(format!("beat{count}")));
        let tone = mood.map(Mood::name);
        let quiet = matches!(shape, "compact" | "ticker" | "inline");
        let faint = self.icon.clone().filter(|_| self.has("faint"));
        if faint.is_some() {
            self.icon = None;
        }
        let tile = if quiet { self.icon.take().map(|icon| sign(&self.tile_classes(), icon)) } else { None };
        let tabs = live.and_then(|live| self.tabs(live));
        let goal_box = live.and_then(|live| self.goal_box(live, &format));
        let head = self.head(&name, live, seat, linked, quiet);
        let below = self.below();
        let mut meters = if loading || broken.is_some() { Vec::new() } else { self.meters(&name, &format) };
        meters.extend(goal_box);
        let small = [self.battery.map(|level| meter::battery(level.get(), &name)), self.people.map(|share| meter::people(share.get(), &name, self.ink()))];
        let mut root = self.root(seat, linked, !layers.is_empty()).put("data-tone", tone.map(Into::into)).when(loading, "aria-busy", "true").when(masked, "data-mask", "");
        root = root.all(flash).all(layers.iter().filter_map(|name| fx::layer(name)).map(|class| part("span", class).set("aria-hidden", "true")));
        if self.has("spotlight") || self.has("tilt") {
            root = root.set("data-fx", layers.join(" ")).add(part("span", "ot-zone").set("aria-hidden", "true").all((0..15).map(|_| part("i", ""))));
        }
        root = root.all(faint.map(|icon| sign("ot-sa-big-mark", icon)));
        let row = |value: Option<Part<N>>, tail: Vec<Part<N>>| part("div", "ot-sa-number").all(value).all(tail);
        root = match shape {
            "inline" => root.all(tile).add(head).add(row(Some(value), tail)).all(below).all(art),
            "compact" => root.all(tile).add(part("div", "ot-sa-words").add(head).add(row(Some(value), tail)).all(below)).all(art).all(ring),
            "ticker" => root.all(tile).add(part("div", "ot-sa-words").add(head).all(below)).all(art).add(row(Some(value), tail)),
            _ if self.gauge.is_some() && !loading && broken.is_none() => {
                let dial = self.dial(&name, &format, vec![value]);
                let foot = (!tail.is_empty()).then(|| row(None, tail));
                root.add(head).all(dial).all(foot).all(below).all(art)
            }
            _ if self.score.is_some() && !loading && broken.is_none() => {
                let score = get(self.score).unwrap_or(0.0);
                let word = meter::grade(score).0;
                let circle = meter::ring((score / 100.0).clamp(0.0, 1.0), &format!("{name}: {score:.0} of 100, {word}"), vec![value], &cx(&["ot-sa-ring ot-sa-scored", self.ink()]));
                let grade = part("div", "ot-sa-number").add(part("span", "ot-sa-grade").say(word)).add(part("span", "ot-sa-badge").set("aria-hidden", "true").say(meter::letter(score))).all(tail);
                root.add(circle).add(part("div", "ot-sa-words").add(head).add(grade).all(below))
            }
            _ => {
                let words = part("div", "ot-sa-words").add(head).add(row(Some(value), tail)).all(below);
                let words = if let Some(ring) = ring { part("div", "ot-sa-row").add(words).add(ring) } else { words };
                let words = small.into_iter().flatten().fold(words, |words, piece| part("div", "ot-sa-row").add(words).add(piece));
                root.add(words).all(art)
            }
        };
        root = root.all(tabs);
        if let Some(text) = broken {
            let retry = self.onretry.is_some().then(|| part("button", "ot-sa-text focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-current").set("type", "button").on("click", Act::Stat(Deed::Retry)).add(sign("", icons::refresh_cw())).say("Try again"));
            root = root.add(part("div", "ot-sa-error").set("role", "alert").add(sign("", icons::alert())).add(part("span", "").say(text)).all(retry));
        }
        if gone {
            root = root.add(part("p", cx(&["text-xs", muted(filled)])).say(self.empty.take().unwrap_or_else(|| "No data yet".into())));
        }
        root = root.all(meters);
        if let Some(insight) = self.insight.take() {
            root = root.add(part("p", "ot-sa-insight").add(sign("", icons::sparkles())).add(part("span", "").say(insight)));
        }
        root = root.all(extra);
        if let Some(more) = self.more.take() {
            let title = self.more_text.take().unwrap_or_else(|| "Details".into());
            root = root.add(part("details", "ot-sa-more").add(part("summary", "focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-current").say(title).add(sign("", icons::chevron_down()))).add(part("div", "").add(Kid::Own(more))));
        }
        if let Some(footer) = self.footer.take() {
            root = root.add(part("div", cx(&["ot-sa-foot text-xs", muted(filled)])).add(Kid::Own(footer)));
        }
        if let Some(live) = live.filter(|live| !live.said.is_empty()) {
            root = root.add(part("span", "sr-only").set("role", "status").say(live.said.clone()));
        }
        if sheets.is_empty() {
            return root;
        }
        let sheets = if live.is_some() { sheets } else { slim(&root, &sheets) };
        root.add(part("style", "").say(sheets))
    }

    fn root(&mut self, seat: Seat, linked: bool, layered: bool) -> Part<N> {
        let (skin, shape, filled) = (self.skin(), self.shape(), self.filled());
        let mixes = if filled { FILLED } else { MIXES };
        let isolate = layered || skin.is_some() || self.has("faint");
        let class = self.class(seat, &cx(&["ot-sa", if seat == Seat::Tab { "" } else { mixes }, if isolate { "isolate" } else { "" }]));
        let pick = self.picked.is_some();
        let tag = if pick || seat == Seat::Tab { "button" } else if self.href.is_some() && !linked { "a" } else { "div" };
        let mut root = part(tag, class)
            .put("href", self.href.clone().filter(|_| tag == "a"))
            .put("id", self.look.id.take())
            .when(tag == "button", "type", "button")
            .put("aria-pressed", self.picked.map(|on| on.to_string()))
            .when(self.picked == Some(true), "data-picked", "")
            .set("data-lay", shape)
            .set("data-size", self.look.size.name())
            .put("data-sa-skin", skin.map(Into::into))
            .put("data-sa", skin.map(|_| crate::kit::many_css::hue(self.look.color.unwrap_or(Color::Primary)).into()))
            .when(filled, "data-filled", "")
            .when(self.has("center"), "data-center", "")
            .when(self.has("reverse"), "data-reverse", "")
            .when(self.has("accent"), "data-accent", "")
            .when(self.has("stale"), "data-stale", "")
            .when(self.has("alert") || self.alert == Some(true), "data-alert", "")
            .when(linked, "data-link", "");
        if pick {
            root = root.on("click", Act::Stat(Deed::Pick));
        }
        root.main = !linked;
        root
    }

    pub fn calls(&self) -> Calls {
        Calls { refresh: self.onrefresh.clone().filter(|_| self.busy != Some(true)), retry: self.onretry.clone(), pick: self.onpick.clone() }
    }
}

fn wears<N>(whole: &Part<N>, seen: &mut BTreeSet<String>) {
    for (_, class) in whole.attrs.iter().filter(|(name, _)| *name == "class") {
        seen.extend(css::worn(class).map(String::from));
    }
    for kid in &whole.kids {
        match kid {
            Kid::Part(inner) => wears(inner, seen),
            Kid::Draw(ink) => seen.extend(css::worn(ink).map(String::from)),
            Kid::Text(_) | Kid::Own(_) => {}
        }
    }
}

pub fn slim<N>(whole: &Part<N>, sheets: &str) -> String {
    let mut seen = BTreeSet::new();
    wears(whole, &mut seen);
    css::only(sheets, &seen)
}

pub fn phrased<N>(mut whole: Part<N>) -> Part<N> {
    whole.kids = whole.kids.into_iter().map(|kid| match kid {
        Kid::Part(inner) => Kid::Part(phrased(inner)),
        kid => kid,
    }).collect();
    if matches!(whole.tag, "p" | "div") {
        whole.tag = "span";
    }
    whole
}

#[derive(Clone, Default)]
pub struct Calls {
    refresh: Option<Run>,
    retry: Option<Run>,
    pick: Option<Run>,
}

impl Calls {
    pub fn run(&self, act: &Act) {
        let call = match act {
            Act::Stat(Deed::Refresh) => &self.refresh,
            Act::Stat(Deed::Retry) => &self.retry,
            Act::Stat(Deed::Pick) => &self.pick,
            _ => &None,
        };
        if let Some(call) = call {
            call();
        }
    }
}

pub fn beaten(before: (f64, i8, u32), now: Option<f64>) -> (f64, i8, u32) {
    match now {
        Some(now) if now.is_finite() && before.0.is_finite() && now != before.0 => (now, if now > before.0 { 1 } else { -1 }, before.2.wrapping_add(1)),
        Some(now) if now.is_finite() => (now, before.1, before.2),
        _ => before,
    }
}

pub fn amount(amount: Amount) -> (Option<String>, Option<Num>) {
    match amount {
        Amount::Text(text) => (Some(text), None),
        Amount::Number(value) => (None, Some(Num(value))),
    }
}

#[macro_export]
macro_rules! stat {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_stat!($o $p $a $b $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start stat Stat; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start stat Stat; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_stat {
    ([] $p:ident $a:tt [] $o:tt) => { $crate::__stat_light!($p $a) };
    ([] $p:ident $a:tt $b:tt $o:tt) => { $crate::__stat_rich!($p $a $b) };
    ([(flash) $($r:tt)*] $p:ident $($n:tt)*) => {{
        let __past = keep((f64::NAN, 0i8, 0u32));
        let __now = $crate::kit::stat::beaten(__past.get(), $p.main_number());
        __past.set(__now);
        $p.beat = ::core::option::Option::Some((__now.1, __now.2));
        $crate::__weigh_stat!([$($r)*] $p $($n)*)
    }};
    ([until $($r:tt)*] $p:ident $($n:tt)*) => {{
        let __now = now();
        let __zone = ::core::option::Option::Some("sv-SE");
        $p.left = ::core::option::Option::Some($crate::kit::badge::count::until($p.until.as_deref().unwrap_or_default(), __now, &format::date(__now, format::Style::Short, __zone), &format::time(__now, format::Style::Medium, __zone)));
        $crate::__weigh_stat!([$($r)*] $p $($n)*)
    }};
    ([select $($r:tt)*] $p:ident $a:tt [$b:expr] $o:tt) => {{
        let __bound: State<::std::string::String> = $b;
        let __mine = $p.select.clone().unwrap_or_default();
        $p.picked = ::core::option::Option::Some(__bound.get() == __mine);
        $p.onpick = ::core::option::Option::Some($crate::kit::sect::runner(move || __bound.set(__mine.clone())));
        $crate::__weigh_stat!([$($r)*] $p $a [] $o)
    }};
    ([(scrub) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([(pin) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([(copy) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([(goal_edit) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([periods $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([units $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([remember $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
    ([$k:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!([$($r)*] $($n)*) };
    (@rich [] $p:ident $a:tt $b:tt $o:tt) => { $crate::__stat_rich!($p $a $b) };
    (@rich [(flash) $($r:tt)*] $p:ident $($n:tt)*) => {{
        let __past = keep((f64::NAN, 0i8, 0u32));
        let __now = $crate::kit::stat::beaten(__past.get(), $p.main_number());
        __past.set(__now);
        $p.beat = ::core::option::Option::Some((__now.1, __now.2));
        $crate::__weigh_stat!(@rich [$($r)*] $p $($n)*)
    }};
    (@rich [$k:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_stat!(@rich [$($r)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stat_light {
    ($p:ident $a:tt) => {{
        let __calls = $p.calls();
        $crate::__stat_node!($p.draw(::core::option::Option::None), __calls, $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stat_node {
    ($part:expr, $calls:expr, [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &$crate::kit::stat::Calls, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = calls.clone();
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __mine.run(&__act))) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($part, &$calls, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stat_rich {
    ($p:ident $a:tt [$b:expr]) => {{
        let __bound: State<::std::string::String> = $b;
        $crate::__stat_rich!(@run $p $a move || __bound.get(), move |__new| __bound.set(__new))
    }};
    ($p:ident $a:tt []) => {{
        let __own: State<::std::string::String> = state($p.start());
        $crate::__stat_rich!(@run $p $a move || __own.get(), move |__new| __own.set(__new))
    }};
    (@run $p:ident [$($a:tt)*] $read:expr, $write:expr) => {{
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::stat::Kit, $crate::kit::Stat<Node>, $p, $read, $write, __attrs, __chip_ask)
    }};
}
