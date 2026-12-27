use std::collections::BTreeSet;

use crate::kit::{cx, grouped, number, MUTED};
use crate::{Color, Look, Num, Nums, Strs};

pub const SERIES: [Color; 8] = [Color::Orange, Color::Sky, Color::Emerald, Color::Violet, Color::Amber, Color::Indigo, Color::Rose, Color::Teal];
pub const SERIES_TEXT: [&str; 8] = [
    "text-orange-600",
    "text-sky-600 dark:text-sky-500",
    "text-emerald-600 dark:text-emerald-500",
    "text-violet-600 dark:text-violet-500",
    "text-amber-600",
    "text-indigo-600 dark:text-indigo-500",
    "text-rose-600 dark:text-rose-500",
    "text-teal-600",
];

pub fn palette(look: &Look, colors: Option<&Strs>) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    let wanted = colors.into_iter().flat_map(Strs::iter).map(|name| Color::from(name.as_str()));
    for color in wanted.chain(look.color) {
        let text = SERIES.iter().position(|c| *c == color).map_or(color.tone().text, |at| SERIES_TEXT[at]);
        if !out.contains(&text) {
            out.push(text);
        }
    }
    for text in SERIES_TEXT {
        if !out.contains(&text) {
            out.push(text);
        }
    }
    out
}

pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn fmt(value: f64, prefix: &str, suffix: &str) -> String {
    let size = value.abs();
    let body = if size.fract() == 0.0 || size >= 1000.0 { grouped(size) } else { number(size) };
    format!("{}{prefix}{body}{suffix}", if value < 0.0 { "-" } else { "" })
}

pub fn compact(value: f64, prefix: &str, suffix: &str) -> String {
    let size = value.abs();
    let short = |unit: f64, mark: &str| format!("{}{mark}", number((size / unit * 10.0).round() / 10.0));
    let body = if size >= 1e9 {
        short(1e9, "B")
    } else if size >= 1e6 {
        short(1e6, "M")
    } else if size >= 1e4 {
        short(1e3, "k")
    } else if size >= 1000.0 {
        grouped(size)
    } else {
        number(size)
    };
    let sign = if value < 0.0 && body != "0" { "-" } else { "" };
    format!("{sign}{prefix}{body}{suffix}")
}

pub fn nice_max(max: f64) -> f64 {
    if max <= 0.0 || !max.is_finite() {
        return 1.0;
    }
    let rough = max / 4.0;
    let power = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|m| m * power).find(|step| *step >= rough).unwrap_or(10.0 * power);
    step * 4.0
}

pub fn axis(low: f64, high: f64, max: Option<f64>) -> (f64, f64) {
    let (low, high) = (low.min(0.0), high.max(0.0));
    if low >= 0.0 {
        return (0.0, max.filter(|top| *top > 0.0).unwrap_or_else(|| nice_max(high)));
    }
    let mut step = nice_max(high - low) / 4.0;
    for _ in 0..16 {
        let bottom = (low / step).floor() * step;
        if bottom + 4.0 * step >= high - 1e-9 {
            return (bottom, max.filter(|top| *top > bottom).unwrap_or(bottom + 4.0 * step));
        }
        step = nice_max(step * 4.04) / 4.0;
    }
    (low, max.unwrap_or(high).max(low + 1.0))
}

pub(crate) fn clean(values: Option<&Nums>) -> Vec<f64> {
    values.map(|values| values.iter().map(|value| if value.is_finite() { *value } else { 0.0 }).collect()).unwrap_or_default()
}

fn range(values: &[f64]) -> (f64, f64) {
    values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)))
}

pub fn polyline(points: &[(f64, f64)]) -> String {
    points.iter().enumerate().map(|(i, (x, y))| format!("{}{x:.2} {y:.2}", if i == 0 { "M" } else { " L" })).collect()
}

pub fn curve(points: &[(f64, f64)]) -> String {
    let Some(first) = points.first() else { return String::new() };
    let mut path = format!("M{:.2} {:.2}", first.0, first.1);
    let (low, high) = points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), (_, y)| (low.min(*y), high.max(*y)));
    for i in 0..points.len().saturating_sub(1) {
        let p0 = points[i.saturating_sub(1)];
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = points[(i + 2).min(points.len() - 1)];
        let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, (p1.1 + (p2.1 - p0.1) / 6.0).clamp(low, high));
        let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, (p2.1 - (p3.1 - p1.1) / 6.0).clamp(low, high));
        path.push_str(&format!(" C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", c1.0, c1.1, c2.0, c2.1, p2.0, p2.1));
    }
    path
}

pub fn bar_path(x0: f64, x1: f64, end: f64, base: f64, rx: f64, ry: f64) -> String {
    let length = (base - end).abs();
    let ry = ry.min(length / 2.0);
    let rx = rx.min((x1 - x0) / 2.0);
    let turn = if end < base { end + ry } else { end - ry };
    format!("M{x0:.2} {base:.2} V{turn:.2} Q{x0:.2} {end:.2} {:.2} {end:.2} H{:.2} Q{x1:.2} {end:.2} {x1:.2} {turn:.2} V{base:.2} Z", x0 + rx, x1 - rx)
}

fn dots(points: &[(f64, f64)], width: f64, class: &str) -> String {
    let d: String = points.iter().map(|(x, y)| format!("M{x:.2} {y:.2}h0")).collect();
    format!(r#"<path class="{class}" d="{d}" fill="none" stroke="currentColor" stroke-width="{width}" stroke-linecap="round" vector-effect="non-scaling-stroke"/>"#)
}

fn gradient(id: &str, top: f64) -> String {
    format!(
        r#"<defs><linearGradient id="{id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="currentColor" stop-opacity="{top}"/><stop offset="100%" stop-color="currentColor" stop-opacity="0"/></linearGradient></defs>"#
    )
}

const SPARK: [(f64, &str); 5] = [(24.0, "h-6"), (32.0, "h-8"), (40.0, "h-10"), (56.0, "h-14"), (80.0, "h-20")];
const SPARK_WIDTH: f64 = 300.0;

props! {
    Spark ["area", "bars", "dots", "sharp"] {
        values: Nums,
        label: String,
        limit: Num,
        svg_class: String,
    }
}

impl<N> Spark<N> {
    pub fn class(&self) -> String {
        let (_, height) = self.look.pick(SPARK);
        self.look.finish(&cx(&["block w-full min-w-0", height, self.look.tone_or(Color::Primary).text]))
    }

    pub fn summary(&self) -> String {
        let values = clean(self.values.as_ref());
        let label = self.label.clone().unwrap_or_else(|| "Trend".into());
        match (values.first(), values.last()) {
            (Some(first), Some(last)) => {
                let (low, high) = range(&values);
                format!("{label}: {} values from {} to {}, low {}, high {}", values.len(), fmt(*first, "", ""), fmt(*last, "", ""), fmt(low, "", ""), fmt(high, "", ""))
            }
            _ => format!("{label}: no data"),
        }
    }

    pub fn svg(&self, uid: &str) -> String {
        let (height, _) = self.look.pick(SPARK);
        let values = clean(self.values.as_ref());
        let label = esc(&self.summary());
        let class = crate::tw("block size-full overflow-visible", self.svg_class.as_deref());
        let mut svg = format!(r#"<svg class="{class}" viewBox="0 0 {SPARK_WIDTH} {}" preserveAspectRatio="none" role="img" aria-label="{label}"><title>{label}</title>"#, number(height));
        if values.is_empty() {
            svg.push_str("</svg>");
            return svg;
        }
        let (low, high) = range(&values);
        let values: Vec<f64> = thin(&[&values], values.len(), limit_of(self.limit, POINTS), &[]).into_iter().map(|at| values[at]).collect();
        let look = &self.look;
        if look.has("bars") {
            let low = low.min(0.0);
            let span = if high - low > 0.0 { high - low } else { 1.0 };
            let y = |value: f64| (high.max(low + span) - value) / span * height;
            let cell = SPARK_WIDTH / values.len() as f64;
            let width = cell * if values.len() > 24 { 0.8 } else { 0.68 };
            let base = y(0.0);
            for (i, value) in values.iter().enumerate() {
                let x0 = i as f64 * cell + (cell - width) / 2.0;
                let end = if (y(*value) - base).abs() < 1.0 { base - 1.0 } else { y(*value) };
                let fade = if look.has("dots") && i + 1 < values.len() { " opacity-40" } else { "" };
                svg.push_str(&format!(r#"<path class="fill-current{fade}" d="{}"/>"#, bar_path(x0, x0 + width, end, base, width * 0.2, 1.5)));
            }
        } else {
            let pad_x = if look.has("dots") { 4.0 } else { 1.0 };
            let pad_y = 3.0;
            let values = if values.len() == 1 { vec![values[0], values[0]] } else { values };
            let span = high - low;
            let steps = (values.len() - 1) as f64;
            let points: Vec<(f64, f64)> = values
                .iter()
                .enumerate()
                .map(|(i, value)| {
                    let x = pad_x + i as f64 * (SPARK_WIDTH - 2.0 * pad_x) / steps;
                    let y = if span.abs() < f64::EPSILON { height / 2.0 } else { pad_y + (high - value) / span * (height - 2.0 * pad_y) };
                    (x, y)
                })
                .collect();
            let line = if look.has("sharp") { polyline(&points) } else { curve(&points) };
            if look.has("area") {
                let id = format!("spark-{uid}-fill");
                svg.push_str(&gradient(&id, 0.3));
                let (first, last) = (points[0], points[points.len() - 1]);
                svg.push_str(&format!(r#"<path d="{line} L{:.2} {h} L{:.2} {h} Z" fill="url(#{id})" stroke="none"/>"#, last.0, first.0, h = number(height)));
            }
            svg.push_str(&format!(
                r#"<path d="{line}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" vector-effect="non-scaling-stroke"/>"#
            ));
            if look.has("dots") {
                let last = &points[points.len() - 1..];
                svg.push_str(&dots(last, 10.0, "opacity-25"));
                svg.push_str(&dots(last, 5.0, ""));
            }
        }
        svg.push_str("</svg>");
        svg
    }
}

#[macro_export]
macro_rules! spark {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __svg = $p.svg(&__uid);
        div![class: $p.class(), id: $p.look.id_with("spark", &__uid), $($a)* markup(__svg)]
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start spark Spark; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start spark Spark; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start spark Spark; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start spark Spark; $($t)*) };
}

pub(crate) const HEIGHTS: [&str; 5] = ["h-28", "h-40", "h-48 sm:h-56", "h-60 sm:h-72", "h-72 sm:h-96"];
pub fn side(labels: &[Label]) -> &'static str {
    match labels.iter().map(|l| l.text.chars().count()).max().unwrap_or(0) {
        0..=3 => "w-8 shrink-0 sm:w-9",
        4..=5 => "w-11 shrink-0 sm:w-12",
        6..=7 => "w-14 shrink-0 sm:w-16",
        _ => "w-[4.5rem] shrink-0 sm:w-20",
    }
}
pub(crate) const XROW: &str = "mt-2 flex min-w-0 flex-1 overflow-x-clip text-[11px] leading-4 text-stone-500 sm:text-xs dark:text-stone-400";
pub(crate) const VROW: &str = "mt-0.5 flex min-w-0 flex-1 overflow-x-clip text-[11px] font-semibold leading-4 tabular-nums text-stone-900 sm:text-xs dark:text-white";
pub(crate) const XCELL: &str = "flex w-0 min-w-0 flex-1 whitespace-nowrap px-0.5";
pub(crate) const LEGEND: &str = "flex min-w-0 flex-1 flex-wrap items-center gap-x-1 gap-y-1 text-xs text-stone-600 dark:text-stone-300";
pub const KEY: &str = "inline-flex min-w-0 cursor-pointer select-none items-center gap-1.5 rounded-md px-1.5 py-1 transition hover:bg-stone-900/[0.05] has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-1 has-[:focus-visible]:outline-stone-400 has-[input:not(:checked)]:opacity-45 has-[input:not(:checked)]:line-through dark:hover:bg-white/[0.06]";
pub const KEY_DOT: &str = "size-2.5 shrink-0 rounded-full bg-current";
pub(crate) const KEY_LINE: &str = "h-0.5 w-3.5 shrink-0 rounded-full bg-current";
pub(crate) const KEY_BOX: &str = "size-2.5 shrink-0 rounded-[3px] bg-current";
pub(crate) const TIP_DOT: &str = "size-2 shrink-0 rounded-full bg-current";
pub(crate) const TIP_LINE: &str = "h-0.5 w-3 shrink-0 rounded-full bg-current";
pub(crate) const TIP: &str = "pointer-events-none invisible absolute top-1 z-20 w-max min-w-32 max-w-64 rounded-xl border border-stone-900/10 bg-white/95 px-3 py-2.5 text-xs opacity-0 shadow-lg shadow-stone-900/10 backdrop-blur-sm transition duration-150 group-hover/pt:visible group-hover/pt:opacity-100 dark:border-white/10 dark:bg-stone-900/95 dark:shadow-black/40";
pub const TIP_TITLE: &str = "mb-1.5 truncate font-medium text-stone-900 dark:text-white";
pub const TIP_ROW: &str = "flex items-center gap-2 whitespace-nowrap py-px";
pub const TIP_NAME: &str = "text-stone-500 dark:text-stone-400";
pub const TIP_VALUE: &str = "ml-auto pl-4 font-semibold tabular-nums text-stone-900 dark:text-white";
const TIP_ALERT: &str = "ml-auto pl-4 font-semibold tabular-nums text-rose-600 dark:text-rose-400";
pub(crate) const TIP_TOTAL: &str = "mt-1.5 flex items-center gap-2 whitespace-nowrap border-t border-stone-900/10 pt-1.5 dark:border-white/10";
pub const OVERLAY: &str = "absolute inset-0 flex";
pub const COLUMN: &str = "group/pt relative h-full min-w-0 flex-1";
pub(crate) const GUIDE: &str = "pointer-events-none absolute inset-y-0 left-1/2 w-px -translate-x-1/2 bg-stone-900/20 opacity-0 transition group-hover/pt:opacity-100 dark:bg-white/25";
pub(crate) const BAND: &str = "pointer-events-none absolute inset-y-0 inset-x-[6%] rounded-md bg-stone-900/[0.04] opacity-0 transition group-hover/pt:opacity-100 dark:bg-white/[0.06]";
const HOVER_DOTS: &str = "pointer-events-none absolute inset-0 size-full overflow-visible opacity-0 transition group-hover/pt:opacity-100";
pub(crate) const GRID_LINE: &str = "stroke-stone-900/[0.07] dark:stroke-white/[0.07]";
pub(crate) const BASE_LINE: &str = "stroke-stone-900/20 dark:stroke-white/20";
pub(crate) const TICK_TEXT: &str = "fill-stone-400 text-[10px] tabular-nums sm:text-[11px] dark:fill-stone-500";
pub(crate) const NOTE_TEXT: &str = "fill-stone-500 text-[10px] font-medium sm:text-[11px] dark:fill-stone-400";
pub(crate) const HALO: &str = "stroke-white dark:stroke-stone-900";
pub(crate) const RING: &str = "stroke-white dark:stroke-stone-900";
pub(crate) const END_TEXT: &str = "fill-stone-700 text-[11px] font-semibold tabular-nums dark:fill-stone-200";
const ALERT: &str = "text-rose-600 dark:text-rose-500";
pub(crate) const UP: &str = "text-emerald-600 dark:text-emerald-500";
pub(crate) const DOWN: &str = "text-rose-600 dark:text-rose-500";
pub(crate) const TOTAL: &str = "text-stone-500 dark:text-stone-400";
pub(crate) const REF_LINE: &str = "stroke-stone-500/70 dark:stroke-stone-400/70";
const ALERT_TEXT: &str = "fill-rose-600 text-[10px] font-semibold sm:text-[11px] dark:fill-rose-400";
const PULSE: &str = "origin-center animate-ping motion-reduce:animate-none [transform-box:fill-box]";
pub const SUMMARY: &str = "inline-flex w-fit shrink-0 cursor-pointer list-none items-center gap-1 rounded-md px-2 py-1 text-xs font-medium text-stone-500 transition hover:bg-stone-900/[0.05] hover:text-stone-900 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-stone-400 dark:text-stone-400 dark:hover:bg-white/[0.06] dark:hover:text-white [&::-webkit-details-marker]:hidden [&_svg]:size-3.5";
const ZONE: &str = "fill-stone-900/[0.035] dark:fill-white/[0.045]";
pub const ACTION: &str = "inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-md px-2 py-1 text-xs font-medium text-stone-500 transition hover:bg-stone-900/[0.05] hover:text-stone-900 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-stone-400 dark:text-stone-400 dark:hover:bg-white/[0.06] dark:hover:text-white [&_svg]:size-3.5";
pub const TABLE: &str = "mt-2 w-full min-w-max border-collapse text-left text-xs tabular-nums [&_td]:border-t [&_td]:border-stone-900/[0.07] [&_td]:px-2 [&_td]:py-1.5 [&_th]:px-2 [&_th]:py-1.5 [&_th]:font-medium [&_th]:text-stone-500 dark:[&_td]:border-white/[0.07] dark:[&_th]:text-stone-400";
pub const EMPTY: &str = "absolute inset-0 grid place-items-center text-sm text-stone-500 dark:text-stone-400";
const TRACKS: [(&str, f64); 5] = [("h-1.5 px-[3px]", 6.0), ("h-2 px-1", 8.0), ("h-2.5 px-[5px]", 10.0), ("h-3 px-1.5", 12.0), ("h-4 px-2", 16.0)];
pub const ROW_NAME: &str = "min-w-0 max-w-[40vw] truncate text-sm text-stone-700 sm:max-w-64 dark:text-stone-300";
pub const ROW_VALUE: &str = "text-right text-sm font-semibold tabular-nums text-stone-900 dark:text-white";
pub const TOGGLES: [&str; 8] = [
    "[&:has([data-key=cs-s0]:not(:checked))_.cs-s0]:hidden",
    "[&:has([data-key=cs-s1]:not(:checked))_.cs-s1]:hidden",
    "[&:has([data-key=cs-s2]:not(:checked))_.cs-s2]:hidden",
    "[&:has([data-key=cs-s3]:not(:checked))_.cs-s3]:hidden",
    "[&:has([data-key=cs-s4]:not(:checked))_.cs-s4]:hidden",
    "[&:has([data-key=cs-s5]:not(:checked))_.cs-s5]:hidden",
    "[&:has([data-key=cs-s6]:not(:checked))_.cs-s6]:hidden",
    "[&:has([data-key=cs-s7]:not(:checked))_.cs-s7]:hidden",
];
pub(crate) const SLOTS: [&str; 8] = ["cs-s0", "cs-s1", "cs-s2", "cs-s3", "cs-s4", "cs-s5", "cs-s6", "cs-s7"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Line,
    Area,
    Bar,
    Dots,
}

impl Kind {
    pub fn parse(text: &str) -> Option<Kind> {
        match text.trim().to_ascii_lowercase().as_str() {
            "line" | "lines" => Some(Kind::Line),
            "area" | "areas" => Some(Kind::Area),
            "bar" | "bars" | "column" | "columns" => Some(Kind::Bar),
            "dot" | "dots" | "points" | "scatter" => Some(Kind::Dots),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Units {
    pub prefix: String,
    pub suffix: String,
    pub format: String,
    pub decimals: Option<usize>,
}

fn commas(value: f64, decimals: usize) -> String {
    let text = format!("{:.*}", decimals, value.abs());
    let (whole, part) = text.split_once('.').map_or((text.as_str(), ""), |(a, b)| (a, b));
    let mut out = String::new();
    for (at, c) in whole.chars().enumerate() {
        if at > 0 && (whole.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if !part.is_empty() {
        out.push('.');
        out.push_str(part);
    }
    out
}

pub(crate) fn trim(text: String) -> String {
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

impl Units {
    fn sign(value: f64, body: &str) -> &'static str {
        if value < 0.0 && body.chars().any(|c| c.is_ascii_digit() && c != '0') {
            "-"
        } else {
            ""
        }
    }

    fn plain(&self, size: f64, short: bool) -> String {
        if let Some(decimals) = self.decimals {
            return commas(size, decimals);
        }
        if short {
            let unit = |by: f64, mark: &str| format!("{}{mark}", trim(format!("{:.1}", size / by)));
            return if size >= 1e12 {
                unit(1e12, "T")
            } else if size >= 1e9 {
                unit(1e9, "B")
            } else if size >= 1e6 {
                unit(1e6, "M")
            } else if size >= 1e4 {
                unit(1e3, "K")
            } else if size >= 1000.0 {
                commas(size, 0)
            } else {
                trim(format!("{size:.2}"))
            };
        }
        if size.fract() == 0.0 || size >= 1000.0 {
            commas(size, if size >= 1000.0 || size.fract() == 0.0 { 0 } else { 2 })
        } else {
            trim(format!("{size:.2}"))
        }
    }

    fn unit_steps(&self, size: f64) -> Option<String> {
        let digits = self.decimals.unwrap_or(1);
        let pick = |steps: &[(f64, &str)]| {
            let (by, mark) = steps.iter().rev().find(|(by, _)| size >= *by).copied().unwrap_or(steps[0]);
            format!("{} {mark}", trim(format!("{:.*}", digits, size / by)))
        };
        match self.format.as_str() {
            "bytes" => Some(pick(&[(1.0, "B"), (1024.0, "KB"), (1_048_576.0, "MB"), (1_073_741_824.0, "GB"), (1_099_511_627_776.0, "TB"), (1_125_899_906_842_624.0, "PB")])),
            "ms" | "duration" => Some(pick(&[(1.0, "ms"), (1000.0, "s"), (60_000.0, "min"), (3_600_000.0, "h"), (86_400_000.0, "d")])),
            "s" | "seconds" => Some(pick(&[(1.0, "s"), (60.0, "min"), (3600.0, "h"), (86_400.0, "d")])),
            _ => None,
        }
    }

    fn render(&self, value: f64, short: bool) -> String {
        if !value.is_finite() {
            return "–".into();
        }
        let size = value.abs();
        if let Some(text) = self.unit_steps(size) {
            return format!("{}{}{}{}", Units::sign(value, &text), self.prefix, text, self.suffix);
        }
        let short = short || self.format == "compact";
        let body = self.plain(size, short);
        let suffix = if self.format == "percent" && self.suffix.is_empty() { "%" } else { self.suffix.as_str() };
        format!("{}{}{body}{suffix}", Units::sign(value, &body), self.prefix)
    }

    pub fn base(&self, size: f64) -> f64 {
        let steps: &[f64] = match self.format.as_str() {
            "bytes" => &[1.0, 1024.0, 1_048_576.0, 1_073_741_824.0, 1_099_511_627_776.0],
            "ms" | "duration" => &[1.0, 1000.0, 60_000.0, 3_600_000.0, 86_400_000.0],
            "s" | "seconds" => &[1.0, 60.0, 3600.0, 86_400.0],
            _ => &[1.0],
        };
        steps.iter().copied().rfind(|step| size >= *step).unwrap_or(1.0)
    }

    pub fn full(&self, value: f64) -> String {
        self.render(value, false)
    }

    pub fn short(&self, value: f64) -> String {
        self.render(value, true)
    }
}

pub fn nice_step(span: f64, count: usize) -> f64 {
    let raw = (span / count.max(1) as f64).abs();
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let power = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|m| m * power).find(|step| *step >= raw * 0.999).unwrap_or(10.0 * power)
}

#[derive(Clone, Debug)]
pub struct Scale {
    pub low: f64,
    pub high: f64,
    pub ticks: Vec<f64>,
    pub log: bool,
}

impl Scale {
    pub fn new(low: f64, high: f64, count: usize, min: Option<f64>, max: Option<f64>, log: bool) -> Scale {
        if log {
            let low = min.filter(|v| *v > 0.0).unwrap_or(if low > 0.0 { low } else { 1.0 });
            let high = max.filter(|v| *v > low).unwrap_or(high.max(low * 10.0));
            let (a, b) = (low.log10().floor() as i32, high.log10().ceil() as i32);
            let b = b.max(a + 1);
            return Scale { low: 10f64.powi(a), high: 10f64.powi(b), ticks: (a..=b).map(|k| 10f64.powi(k)).collect(), log: true };
        }
        let (mut low, mut high) = (min.unwrap_or(low), max.unwrap_or(high));
        if !low.is_finite() || !high.is_finite() {
            low = 0.0;
            high = 1.0;
        }
        if (high - low).abs() < 1e-12 {
            if high == 0.0 {
                high = 1.0;
            } else if min.is_none() && max.is_none() {
                let pad = (high.abs() * 0.1).max(1e-9);
                low -= pad;
                high += pad;
            } else if max.is_none() {
                high = low + 1.0;
            } else {
                low = high - 1.0;
            }
        }
        let step = nice_step(high - low, count);
        let lo = if min.is_some() { low } else { (low / step).floor() * step };
        let hi = if max.is_some() { high } else { (high / step).ceil() * step };
        let first = (lo / step).ceil() * step;
        let mut ticks = Vec::new();
        let mut at = first;
        while at <= hi + step * 1e-6 && ticks.len() < 40 {
            ticks.push(if at.abs() < step * 1e-9 { 0.0 } else { at });
            at += step;
        }
        Scale { low: lo, high: hi, ticks, log: false }
    }

    pub fn times(mut self, unit: f64) -> Scale {
        if unit != 1.0 && !self.log {
            self.low *= unit;
            self.high *= unit;
            self.ticks.iter_mut().for_each(|t| *t *= unit);
        }
        self
    }

    pub fn y(&self, value: f64) -> f64 {
        if self.log {
            if value <= 0.0 {
                return 100.0;
            }
            return (self.high.log10() - value.log10()) / (self.high.log10() - self.low.log10()) * 100.0;
        }
        (self.high - value) / (self.high - self.low) * 100.0
    }

    pub fn base(&self) -> f64 {
        if self.log {
            100.0
        } else {
            self.y(0.0f64.clamp(self.low, self.high))
        }
    }
}

pub const POINTS: usize = 600;
pub const PARTS: usize = 500;
const CELLS: usize = 5000;

pub fn limit_of(limit: Option<Num>, usual: usize) -> usize {
    limit.map_or(usual, |limit| match limit.get() as usize {
        0 => usize::MAX,
        limit => limit.max(3),
    })
}

fn farthest(values: &[f64], start: usize, end: usize) -> [Option<usize>; 3] {
    let (mut top, mut bottom, mut gap) = (None::<(usize, f64)>, None::<(usize, f64)>, None);
    let (mut sum, mut count) = (0.0, 0.0);
    for at in start..end {
        let Some(value) = values.get(at).copied().filter(|value| value.is_finite()) else {
            gap = gap.or(Some(at));
            continue;
        };
        if top.map_or(true, |(_, best)| value > best) {
            top = Some((at, value));
        }
        if bottom.map_or(true, |(_, best)| value < best) {
            bottom = Some((at, value));
        }
        sum += value;
        count += 1.0;
    }
    let (Some((top, high)), Some((bottom, low))) = (top, bottom) else { return [gap, None, None] };
    let middle = sum / count;
    if high - middle >= middle - low {
        [Some(top), Some(bottom), gap]
    } else {
        [Some(bottom), Some(top), gap]
    }
}

pub fn thin(series: &[&[f64]], total: usize, limit: usize, must: &[usize]) -> Vec<usize> {
    if total <= limit {
        return (0..total).collect();
    }
    let limit = limit.max(3);
    let mut kept: BTreeSet<usize> = BTreeSet::from([0, total - 1]);
    kept.extend(must.iter().copied().filter(|at| *at < total).take(limit / 4));
    let gaps = series.iter().any(|values| values.len() < total || values.iter().any(|value| !value.is_finite()));
    let room = limit.saturating_sub(kept.len()).max(1);
    let per = (series.len() * if gaps { 3 } else { 2 }).clamp(1, room);
    let buckets = room / per;
    let edge = |bucket: usize| (bucket as u64 * total as u64 / buckets as u64) as usize;
    for bucket in 0..buckets {
        let (start, end) = (edge(bucket), edge(bucket + 1));
        let found: Vec<[Option<usize>; 3]> = series.iter().map(|values| farthest(values, start, end)).collect();
        let first = (0..3).flat_map(|rank| found.iter().filter_map(move |marks| marks[rank]));
        let spread = (0..per).map(|part| start + (part as u64 * (end - start) as u64 / per as u64) as usize);
        let mut left = per;
        for at in first.chain(spread).chain(start..end) {
            if left == 0 {
                break;
            }
            if kept.insert(at) {
                left -= 1;
            }
        }
    }
    kept.into_iter().collect()
}

fn nearest(kept: &[usize], at: usize) -> usize {
    kept.binary_search(&at).unwrap_or_else(|next| next.min(kept.len().saturating_sub(1)))
}

fn stacks(raw: &[Vec<f64>], solid: &[bool], total: usize, percent: bool) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::with_capacity(total); if percent { raw.len() } else { 2 }];
    for at in 0..total {
        let parts = raw.iter().zip(solid).map(|(values, solid)| values.get(at).copied().filter(|value| *solid && value.is_finite()).unwrap_or(0.0));
        if percent {
            let whole: f64 = parts.clone().map(f64::abs).sum();
            for (share, part) in out.iter_mut().zip(parts) {
                share.push(if whole > 0.0 { part / whole } else { 0.0 });
            }
        } else {
            out[0].push(parts.clone().filter(|part| *part > 0.0).sum());
            out[1].push(parts.filter(|part| *part < 0.0).sum());
        }
    }
    out
}

pub fn fold(values: &mut Option<Nums>, labels: &mut Option<Strs>, colors: &mut Option<Strs>, limit: usize, usual: &str) {
    let Some(all) = values.as_ref().map(|values| clean(Some(values))).filter(|all| all.len() > limit) else { return };
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|a, b| all[*b].total_cmp(&all[*a]));
    let mut kept = order[..limit - 1].to_vec();
    kept.sort_unstable();
    let rest: f64 = order[limit - 1..].iter().map(|at| all[*at].max(0.0)).sum();
    let mut names: Vec<String> = kept.iter().map(|at| labels.as_ref().and_then(|labels| labels.get(*at)).map_or_else(|| format!("{usual} {}", at + 1), str::to_string)).collect();
    names.push(format!("Other ({})", all.len() - kept.len()));
    if let Some(own) = colors.as_mut().filter(|own| own.len() == all.len()) {
        own.0 = kept.iter().chain(&order[limit - 1..limit]).filter_map(|at| own.get(*at)).map(str::to_string).collect();
    }
    let mut shown: Vec<f64> = kept.iter().map(|at| all[*at]).collect();
    shown.push(rest);
    *values = Some(Nums(shown));
    *labels = Some(Strs(names));
}

pub fn monotone(points: &[(f64, f64)]) -> String {
    let n = points.len();
    if n < 3 {
        return polyline(points);
    }
    let dx: Vec<f64> = (0..n - 1).map(|i| points[i + 1].0 - points[i].0).collect();
    let slope: Vec<f64> = (0..n - 1).map(|i| (points[i + 1].1 - points[i].1) / dx[i]).collect();
    let mut tangent = vec![0.0; n];
    tangent[0] = slope[0];
    tangent[n - 1] = slope[n - 2];
    for i in 1..n - 1 {
        tangent[i] = if slope[i - 1] * slope[i] <= 0.0 {
            0.0
        } else {
            let (w1, w2) = (2.0 * dx[i] + dx[i - 1], dx[i] + 2.0 * dx[i - 1]);
            (w1 + w2) / (w1 / slope[i - 1] + w2 / slope[i])
        };
    }
    let mut path = format!("M{:.2} {:.2}", points[0].0, points[0].1);
    for i in 0..n - 1 {
        let h = dx[i] / 3.0;
        path.push_str(&format!(
            " C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
            points[i].0 + h,
            points[i].1 + tangent[i] * h,
            points[i + 1].0 - h,
            points[i + 1].1 - tangent[i + 1] * h,
            points[i + 1].0,
            points[i + 1].1
        ));
    }
    path
}

pub fn steps(points: &[(f64, f64)], half: f64) -> String {
    let mut path = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        if i == 0 {
            path.push_str(&format!("M{:.2} {y:.2}", x - half));
        } else {
            path.push_str(&format!(" H{:.2} V{y:.2}", x - half));
        }
    }
    if let Some((x, _)) = points.last() {
        path.push_str(&format!(" H{:.2}", x + half));
    }
    path
}

pub fn runs(points: &[(f64, f64)], connect: bool) -> Vec<Vec<(f64, f64)>> {
    let mut out: Vec<Vec<(f64, f64)>> = vec![Vec::new()];
    for &(x, y) in points {
        if y.is_finite() {
            out.last_mut().expect("run").push((x, y));
        } else if !connect && !out.last().expect("run").is_empty() {
            out.push(Vec::new());
        }
    }
    out.retain(|run| !run.is_empty());
    out
}

pub fn quantile(values: &[f64], q: f64) -> Option<f64> {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(f64::total_cmp);
    let at = (sorted.len() - 1) as f64 * q.clamp(0.0, 1.0);
    let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
    Some(sorted[lo] + (sorted[hi] - sorted[lo]) * (at - lo as f64))
}

pub fn stat(values: &[f64], word: &str) -> Option<f64> {
    let clean: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if clean.is_empty() {
        return None;
    }
    let word = word.trim().to_ascii_lowercase();
    match word.as_str() {
        "avg" | "mean" | "average" => Some(clean.iter().sum::<f64>() / clean.len() as f64),
        "min" => clean.iter().copied().reduce(f64::min),
        "max" => clean.iter().copied().reduce(f64::max),
        "median" => quantile(&clean, 0.5),
        "last" => clean.last().copied(),
        "first" => clean.first().copied(),
        _ => word.strip_prefix('p').and_then(|n| n.parse::<f64>().ok()).and_then(|n| quantile(&clean, n / 100.0)).or_else(|| word.parse().ok()),
    }
}

pub fn fit(values: &[f64]) -> Option<(f64, f64)> {
    let points: Vec<(f64, f64)> = values.iter().enumerate().filter(|(_, v)| v.is_finite()).map(|(i, v)| (i as f64, *v)).collect();
    let n = points.len() as f64;
    if n < 2.0 {
        return None;
    }
    let (sx, sy) = points.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    let (mx, my) = (sx / n, sy / n);
    let (num, den) = points.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + (x - mx) * (y - my), b + (x - mx).powi(2)));
    (den > 0.0).then(|| {
        let slope = num / den;
        (slope, my - slope * mx)
    })
}

pub fn csv_cell(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

fn bar(id: &str, (left, width, top, height): (f64, f64, f64, f64), up: bool, round: bool, ring: bool) -> String {
    let ring_attr = if ring { format!(r#" class="{RING}" stroke-width="1.5""#) } else { String::new() };
    let (x, w, y, h) = (pct(left), pct(width), pct(top), pct(height.max(0.3)));
    if !round || height <= 0.0 {
        return format!(r#"<rect x="{x}%" width="{w}%" y="{y}%" height="{h}%" fill="currentColor"{ring_attr}/>"#);
    }
    let edge = pct(if up { top + height } else { top });
    let seal = if ring { format!(r#"<line x1="{x}%" x2="{}%" y1="{edge}%" y2="{edge}%" class="{RING}" stroke-width="1.5"/>"#, pct(left + width)) } else { String::new() };
    format!(
        r#"<clipPath id="{id}"><rect x="{x}%" width="{w}%" y="{y}%" height="{h}%"/></clipPath><g clip-path="url(#{id})"><rect x="{x}%" width="{w}%" y="{y}%" height="{h}%" rx="3" fill="currentColor"{ring_attr}/><line x1="{x}%" x2="{}%" y1="{edge}%" y2="{edge}%" stroke="currentColor" stroke-width="6"/>{seal}</g>"#,
        pct(left + width)
    )
}

pub(crate) fn pct(value: f64) -> String {
    trim(format!("{value:.3}"))
}

pub struct Line {
    pub slot: &'static str,
    pub color: &'static str,
    pub name: String,
    pub kind: Kind,
    pub values: Vec<f64>,
    pub tops: Vec<f64>,
    pub bottoms: Vec<f64>,
}

pub struct Model {
    pub lines: Vec<Line>,
    pub labels: Vec<String>,
    pub scale: Scale,
    pub stacked: bool,
    pub low: Vec<f64>,
    pub high: Vec<f64>,
    pub floats: Vec<(f64, f64, &'static str)>,
    pub kept: Vec<usize>,
    pub full: Vec<Vec<f64>>,
    pub names: Vec<String>,
}

impl Model {
    fn series(&self, line: usize) -> &[f64] {
        self.full.get(line).or_else(|| self.lines.get(line).map(|line| &line.values)).map_or(&[], Vec::as_slice)
    }

    fn all_labels(&self) -> &[String] {
        if self.full.is_empty() {
            &self.labels
        } else {
            &self.names
        }
    }

    fn place(&self, at: usize) -> usize {
        if self.full.is_empty() {
            at
        } else {
            nearest(&self.kept, at)
        }
    }
}

pub struct Bar {
    pub name: String,
    pub value: String,
    pub title: String,
    pub track: String,
    pub svg: String,
}

pub struct Bars {
    pub root: String,
    pub summary: String,
    pub name: String,
    pub value: String,
    pub rows: Vec<Bar>,
    pub note: Option<(String, String)>,
}

props! {
    Chart ["horizontal", "show", "multi", "bare", "smooth", "dots", "area", "stacked", "percent", "step", "connect", "trend", "live", "end", "log", "table", "export", "zoom", "waterfall", "total", "nogrid", "nolegend", "zero"] {
        values: Nums,
        values2: Nums,
        data: crate::Sets,
        labels: Strs,
        names: Strs,
        kinds: Strs,
        colors: Strs,
        prefix: String,
        suffix: String,
        format: String,
        decimals: Num,
        min: Num,
        max: Num,
        ticks: Num,
        label: String,
        xtitle: String,
        ytitle: String,
        goal: Num,
        alert: Num,
        refs: crate::kit::Pairs,
        zones: crate::kit::Pairs,
        events: crate::kit::Pairs,
        low: Nums,
        high: Nums,
        window: Num,
        limit: Num,
        bins: Num,
        empty: String,
        plot_class: String,
        axis_class: String,
        legend_class: String,
        tip_class: String,
        track_class: String,
    }
}

pub(crate) fn tip_side(i: usize, n: usize) -> &'static str {
    if n == 1 {
        "left-1/2 -translate-x-1/2"
    } else if i * 3 < n {
        "left-0"
    } else if (i + 1) * 3 > 2 * n {
        "right-0"
    } else {
        "left-1/2 -translate-x-1/2"
    }
}

pub(crate) fn every(i: usize, n: usize, len: usize) -> &'static str {
    let wide = (110 / (len + 3)).clamp(2, 12);
    let narrow = (36 / (len + 3)).clamp(2, 6);
    if i % n.div_ceil(wide).max(1) != 0 {
        "invisible"
    } else if i % n.div_ceil(narrow).max(1) != 0 {
        "max-sm:invisible"
    } else {
        ""
    }
}

fn event_at(labels: &[String], at: &str) -> Option<usize> {
    labels.iter().position(|label| label == at).or_else(|| at.trim().parse::<usize>().ok().filter(|at| *at < labels.len()))
}

fn finite(values: &[f64]) -> impl Iterator<Item = f64> + '_ {
    values.iter().copied().filter(|v| v.is_finite())
}

impl<N> Chart<N> {
    pub fn units(&self) -> Units {
        Units {
            prefix: self.prefix.clone().unwrap_or_default(),
            suffix: self.suffix.clone().unwrap_or_default(),
            format: self.format.clone().unwrap_or_default().to_ascii_lowercase(),
            decimals: self.decimals.map(|d| d.get().max(0.0) as usize),
        }
    }

    pub fn counts(&self) -> Units {
        if self.bins.is_some() {
            Units::default()
        } else {
            self.units()
        }
    }

    pub fn show(&self, value: f64) -> String {
        self.counts().full(value)
    }

    pub fn name(&self, i: usize) -> String {
        self.labels.as_ref().and_then(|labels| labels.get(i)).map(str::to_string).unwrap_or_else(|| (i + 1).to_string())
    }

    pub fn series_name(&self, s: usize, count: usize) -> String {
        match self.names.as_ref().and_then(|names| names.get(s)) {
            Some(name) => name.to_string(),
            None if count == 1 => self.label.clone().unwrap_or_else(|| "Value".into()),
            None => format!("Series {}", s + 1),
        }
    }

    fn raw(&self) -> Vec<Vec<f64>> {
        if let Some(data) = self.data.as_ref().filter(|d| !d.is_empty()) {
            return data.0.clone();
        }
        let mut out = Vec::new();
        if let Some(values) = self.values.as_ref() {
            out.push(values.0.clone());
        }
        if let Some(values) = self.values2.as_ref().filter(|v| !v.is_empty()) {
            out.push(values.0.clone());
        }
        out
    }

    pub fn points(&self) -> usize {
        if self.bins.is_some() {
            return self.bins.map_or(0, |b| b.get().max(1.0) as usize);
        }
        self.raw().iter().map(Vec::len).max().unwrap_or(0)
    }

    fn palette(&self) -> Vec<&'static str> {
        palette(&self.look, self.colors.as_ref())
    }

    pub fn model(&self, default: Kind, range: Option<(usize, usize)>) -> Model {
        let mut raw = self.raw();
        let mut labels: Vec<String> = (0..raw.iter().map(Vec::len).max().unwrap_or(0)).map(|i| self.name(i)).collect();
        let mut low = self.low.as_ref().map(|v| v.0.clone()).unwrap_or_default();
        let mut high = self.high.as_ref().map(|v| v.0.clone()).unwrap_or_default();
        let units = self.units();
        if let Some(bins) = self.bins.map(|b| b.get().max(1.0) as usize) {
            let samples: Vec<f64> = raw.first().map(|v| finite(v).collect()).unwrap_or_default();
            let (lo, hi) = samples.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
            let mut counts = vec![0.0; bins];
            labels = Vec::new();
            if lo.is_finite() {
                let width = ((hi - lo) / bins as f64).max(1e-12);
                for v in &samples {
                    counts[(((v - lo) / width) as usize).min(bins - 1)] += 1.0;
                }
                labels = (0..bins).map(|b| format!("{} – {}", units.short(lo + width * b as f64), units.short(lo + width * (b + 1) as f64))).collect();
            }
            raw = vec![counts];
        }
        let n = labels.len();
        let (mut from, mut to) = (0, n);
        if let Some(window) = self.window.map(|w| w.get().max(1.0) as usize) {
            from = n.saturating_sub(window);
        }
        if let Some((a, b)) = range {
            from = a.min(n.saturating_sub(1));
            to = b.clamp(from + 1, n.max(1));
        }
        let cut = |v: &[f64]| -> Vec<f64> { (from..to).map(|i| v.get(i).copied().unwrap_or(f64::NAN)).collect() };
        raw = raw.iter().map(|v| cut(v)).collect();
        if !low.is_empty() {
            low = cut(&low);
        }
        if !high.is_empty() {
            high = cut(&high);
        }
        labels = labels.get(from..to.min(labels.len())).map(<[String]>::to_vec).unwrap_or_default();
        let kinds: Vec<Kind> = (0..raw.len())
            .map(|s| self.kinds.as_ref().and_then(|k| k.get(s)).and_then(Kind::parse).unwrap_or(if self.look.has("area") && default == Kind::Line { Kind::Area } else { default }))
            .collect();
        let percent = self.look.has("percent");
        let stacked = (self.look.has("stacked") || percent) && raw.len() > 1;
        let waterfall = self.look.has("waterfall");
        let limit = limit_of(self.limit, POINTS);
        let (mut kept, mut full, mut names) = (Vec::new(), Vec::new(), Vec::new());
        if labels.len() > limit {
            let mut sums: Vec<Vec<f64>> = Vec::new();
            if waterfall {
                let mut sum = 0.0;
                sums.extend(raw.first().map(|values| {
                    values
                        .iter()
                        .map(|value| {
                            sum += if value.is_finite() { *value } else { 0.0 };
                            sum
                        })
                        .collect()
                }));
            } else if stacked {
                let solid: Vec<bool> = kinds.iter().map(|kind| !matches!(kind, Kind::Line | Kind::Dots)).collect();
                sums = stacks(&raw, &solid, labels.len(), percent);
            }
            let must: Vec<usize> = self.events.iter().flat_map(|events| events.iter()).filter_map(|(_, at)| event_at(&labels, at)).collect();
            let series: Vec<&[f64]> = sums.iter().chain(raw.iter().filter(|_| !waterfall)).chain([&low, &high].into_iter().filter(|band| !band.is_empty())).map(Vec::as_slice).collect();
            kept = thin(&series, labels.len(), limit, &must);
            let pick = |v: &[f64]| -> Vec<f64> { kept.iter().map(|i| v.get(*i).copied().unwrap_or(f64::NAN)).collect() };
            full = raw;
            raw = full.iter().map(|v| pick(v)).collect();
            if let (true, Some(sums), Some(first)) = (waterfall, sums.first(), raw.first_mut()) {
                let mut before = 0.0;
                for (value, at) in first.iter_mut().zip(&kept) {
                    *value = sums[*at] - before;
                    before = sums[*at];
                }
            }
            if !low.is_empty() {
                low = pick(&low);
            }
            if !high.is_empty() {
                high = pick(&high);
            }
            names = labels;
            labels = kept.iter().map(|i| names[*i].clone()).collect();
        }
        let n = labels.len();
        let palette = self.palette();
        let count = raw.len();
        let mut lines: Vec<Line> = raw
            .into_iter()
            .enumerate()
            .map(|(s, values)| Line {
                slot: SLOTS[s % 8],
                color: palette[s % palette.len()],
                name: self.series_name(s, count),
                kind: kinds[s],
                tops: values.clone(),
                bottoms: vec![0.0; values.len()],
                values,
            })
            .collect();
        if stacked {
            for i in 0..n {
                let total: f64 = lines.iter().filter(|l| l.kind != Kind::Line && l.kind != Kind::Dots).map(|l| l.values.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0).abs()).sum();
                let (mut up, mut down) = (0.0, 0.0);
                for line in lines.iter_mut().filter(|l| l.kind != Kind::Line && l.kind != Kind::Dots) {
                    let mut v = line.values.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0);
                    if percent {
                        v = if total > 0.0 { v / total * 100.0 } else { 0.0 };
                    }
                    let base = if v >= 0.0 { up } else { down };
                    line.bottoms[i] = base;
                    line.tops[i] = base + v;
                    if v >= 0.0 {
                        up += v;
                    } else {
                        down += v;
                    }
                }
            }
        }
        let mut floats = Vec::new();
        if waterfall {
            if let Some(first) = lines.first() {
                let mut sum = 0.0;
                for v in &first.values {
                    let v = if v.is_finite() { *v } else { 0.0 };
                    floats.push((sum, sum + v, if v >= 0.0 { UP } else { DOWN }));
                    sum += v;
                }
                if self.look.has("total") {
                    floats.push((0.0, sum, TOTAL));
                    labels.push("Total".into());
                    for line in &mut lines {
                        line.values.push(sum);
                        line.tops.push(sum);
                        line.bottoms.push(0.0);
                    }
                    if !full.is_empty() {
                        kept.push(names.len());
                        names.push("Total".into());
                        for values in &mut full {
                            values.push(sum);
                        }
                    }
                }
            }
        }
        let mut all: Vec<f64> = Vec::new();
        for line in lines.iter().filter(|_| floats.is_empty()) {
            all.extend(finite(&line.tops));
            if stacked {
                all.extend(finite(&line.bottoms));
            }
        }
        for (a, b, _) in &floats {
            all.push(*a);
            all.push(*b);
        }
        all.extend(finite(&low));
        all.extend(finite(&high));
        let mut marks: Vec<f64> = self.goal.iter().chain(self.alert.iter()).map(|n| n.get()).collect();
        let series0: &[f64] = full.first().or_else(|| lines.first().map(|l| &l.values)).map_or(&[], Vec::as_slice);
        if let Some(refs) = self.refs.as_ref() {
            marks.extend(refs.iter().filter_map(|(_, w)| stat(series0, w)));
        }
        if let Some(zones) = self.zones.as_ref() {
            for (_, span) in zones.iter() {
                if let Some((a, b)) = span.split_once(',') {
                    marks.extend([a, b].iter().filter_map(|t| t.trim().parse::<f64>().ok()));
                }
            }
        }
        let log = self.look.has("log");
        let (mut lo, mut hi) = all.iter().chain(marks.iter()).filter(|v| !log || **v > 0.0).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        if !lo.is_finite() {
            lo = 0.0;
            hi = 1.0;
        }
        let zero = self.look.has("zero") || lines.iter().any(|l| matches!(l.kind, Kind::Bar | Kind::Area)) || !floats.is_empty();
        if zero && !log {
            lo = lo.min(0.0);
            hi = hi.max(0.0);
        }
        let count = self.ticks.map_or(4, |t| (t.get().max(2.0) as usize) - 1);
        let unit = if log { 1.0 } else { self.counts().base(lo.abs().max(hi.abs())) };
        let mut scale = Scale::new(lo / unit, hi / unit, count, self.min.map(|m| m.get() / unit), self.max.map(|m| m.get() / unit), log).times(unit);
        if percent && self.max.is_none() && !lines.iter().any(|l| l.kind == Kind::Line) {
            scale = Scale::new(lo.min(0.0), 100.0, 4, Some(lo.min(0.0)), Some(100.0), false);
        }
        Model { lines, labels, scale, stacked, low, high, floats, kept, full, names }
    }

    pub fn summary(&self) -> String {
        let model = self.model(Kind::Line, None);
        let units = self.counts();
        let label = self.label.clone().unwrap_or_else(|| "Chart".into());
        let n = model.labels.len();
        if n == 0 {
            return format!("{label}: no data");
        }
        let parts: Vec<String> = model
            .lines
            .iter()
            .enumerate()
            .map(|(s, line)| {
                let values = model.series(s);
                let (lo, hi) = finite(values).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
                let last = finite(values).last().unwrap_or(f64::NAN);
                format!("{} from {} to {}, latest {}", line.name, units.full(lo), units.full(hi), units.full(last))
            })
            .collect();
        format!("{label}, {} points from {} to {}: {}", self.points().max(n), model.labels[0], model.labels[n - 1], parts.join("; "))
    }

    fn keys(&self, model: &Model) -> Vec<Key> {
        if self.look.has("nolegend") || model.lines.len() < 2 {
            return Vec::new();
        }
        model
            .lines
            .iter()
            .map(|line| {
                let swatch = match line.kind {
                    Kind::Line => KEY_LINE,
                    Kind::Bar | Kind::Area => KEY_BOX,
                    Kind::Dots => KEY_DOT,
                };
                Key { slot: line.slot, swatch: cx(&[swatch, line.color]), name: line.name.clone() }
            })
            .collect()
    }

    fn csv(&self, model: &Model) -> String {
        let mut csv = csv_cell(self.xtitle.as_deref().unwrap_or("Label"));
        for line in &model.lines {
            csv.push(',');
            csv.push_str(&csv_cell(&line.name));
        }
        csv.push('\n');
        for (i, label) in model.all_labels().iter().enumerate() {
            csv.push_str(&csv_cell(label));
            for line in 0..model.lines.len() {
                csv.push(',');
                if let Some(v) = model.series(line).get(i).filter(|v| v.is_finite()) {
                    csv.push_str(&format!("{v}"));
                }
            }
            csv.push('\n');
        }
        csv
    }

    pub fn view(&self, uid: &str, default: Kind, range: Option<(usize, usize)>) -> View {
        let model = self.model(default, range);
        let units = self.counts();
        let n = model.labels.len();
        let scale = &model.scale;
        let bare = self.look.has("bare");
        let width = (n.max(1) * 100) as f64;
        let x = |i: usize| i as f64 * 100.0 + 50.0;
        let xp = |i: usize| (i as f64 + 0.5) / n.max(1) as f64 * 100.0;
        let base = scale.base();
        let mut paths = String::new();
        let mut marks = String::new();
        let mut gutter: Vec<Label> = Vec::new();
        let mut labels: Vec<Label> = Vec::new();
        let label = self.label.clone().unwrap_or_else(|| "Chart".into());
        if !bare && !self.look.has("nogrid") {
            for tick in &scale.ticks {
                let y = scale.y(*tick);
                if !(-0.5..=100.5).contains(&y) {
                    continue;
                }
                let class = if *tick == 0.0 && !scale.log { BASE_LINE } else { GRID_LINE };
                marks.push_str(&format!(r#"<line x1="0" x2="100%" y1="{0}%" y2="{0}%" class="{class}" stroke-width="1" shape-rendering="crispEdges"/>"#, pct(y)));
            }
        }
        if !bare {
            for tick in &scale.ticks {
                let y = scale.y(*tick);
                if !(-0.5..=100.5).contains(&y) {
                    continue;
                }
                gutter.push(Label::new("100%", format!("{}%", pct(y)), units.short(*tick), TICK_TEXT).dx("-8").end().middle());
            }
            if !scale.ticks.contains(&0.0) && base < 99.5 && base > 0.5 {
                marks.push_str(&format!(r#"<line x1="0" x2="100%" y1="{0}%" y2="{0}%" class="{BASE_LINE}" stroke-width="1"/>"#, pct(base)));
            }
        }
        if let Some(zones) = self.zones.as_ref() {
            for (name, span) in zones.iter() {
                let Some((a, b)) = span.split_once(',') else { continue };
                let (Ok(a), Ok(b)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) else { continue };
                let (top, bottom) = (scale.y(a.max(b)).clamp(0.0, 100.0), scale.y(a.min(b)).clamp(0.0, 100.0));
                marks.push_str(&format!(r#"<rect x="0" width="100%" y="{}%" height="{}%" class="{ZONE}"/>"#, pct(top), pct(bottom - top)));
                labels.push(Label::new("6", format!("{}%", pct(top)), name.clone(), cx(&[NOTE_TEXT, HALO])).dy("13").halo());
            }
        }
        let bar_lines: Vec<usize> = model.lines.iter().enumerate().filter(|(_, l)| l.kind == Kind::Bar).map(|(s, _)| s).collect();
        let group = if n <= 3 {
            0.42
        } else if n <= 8 {
            0.58
        } else if n <= 40 {
            0.7
        } else {
            0.84
        };
        let slot = 100.0 / n.max(1) as f64;
        if !model.floats.is_empty() {
            for (i, (a, b, color)) in model.floats.iter().enumerate() {
                let (top, bottom) = (scale.y(a.max(*b)), scale.y(a.min(*b)));
                let left = (i as f64 + (1.0 - group) / 2.0) * slot;
                marks.push_str(&format!(
                    r#"<rect class="{color}" x="{}%" width="{}%" y="{}%" height="{}%" rx="3" fill="currentColor"/>"#,
                    pct(left),
                    pct(group * slot),
                    pct(top),
                    pct((bottom - top).max(0.4))
                ));
                if i + 1 < model.floats.len() {
                    let y = scale.y(*b);
                    marks.push_str(&format!(
                        r#"<line x1="{}%" x2="{}%" y1="{2}%" y2="{2}%" class="{BASE_LINE}" stroke-width="1" stroke-dasharray="2 2"/>"#,
                        pct(left + group * slot),
                        pct((i as f64 + 1.0 + (1.0 - group) / 2.0) * slot),
                        pct(y)
                    ));
                }
                if self.look.has("show") {
                    labels.push(Label::new(format!("{}%", pct(xp(i))), format!("{}%", pct(top)), units.short(b - a), END_TEXT).dy("-6").center());
                }
            }
        } else if !bar_lines.is_empty() {
            let lanes = if model.stacked { 1 } else { bar_lines.len() };
            for (k, s) in bar_lines.iter().enumerate() {
                let line = &model.lines[*s];
                let lane = if model.stacked { 0 } else { k };
                let lane_width = group * slot / lanes as f64;
                let gap = if lanes > 1 { lane_width * 0.1 } else { 0.0 };
                let top_segment = |i: usize| bar_lines.iter().rev().find(|s| model.lines[**s].values.get(i).is_some_and(|v| v.is_finite() && *v != 0.0)) == Some(s);
                marks.push_str(&format!(r#"<g class="{} {}">"#, line.color, line.slot));
                for i in 0..n {
                    let (Some(t), Some(b)) = (line.tops.get(i), line.bottoms.get(i)) else { continue };
                    if !t.is_finite() || (t - b).abs() < 1e-12 {
                        continue;
                    }
                    let (y1, y0) = (scale.y(*t).clamp(0.0, 100.0), scale.y(*b).clamp(0.0, 100.0));
                    let (top, height) = (y1.min(y0), (y1 - y0).abs());
                    let left = (i as f64 + (1.0 - group) / 2.0) * slot + lane as f64 * lane_width + gap / 2.0;
                    let w = lane_width - gap;
                    let round = !model.stacked || top_segment(i);
                    marks.push_str(&bar(&format!("bar-{uid}-{s}-{i}"), (left, w, top, height), *t >= *b, round, model.stacked));
                    if self.look.has("show") && (!model.stacked || top_segment(i)) {
                        let shown = if model.stacked { model.lines.iter().filter(|l| l.kind == Kind::Bar).map(|l| l.values.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0)).sum() } else { line.values[i] };
                        let (anchor_y, dy) = if *t >= *b { (top, "-6") } else { (top + height, "14") };
                        labels.push(Label::new(format!("{}%", pct(left + w / 2.0)), format!("{}%", pct(anchor_y)), units.short(shown), cx(&[END_TEXT, line.slot])).dy(dy).center());
                    }
                }
                marks.push_str("</g>");
            }
        }
        let under = std::mem::take(&mut marks);
        let smooth = self.look.has("smooth");
        let step = self.look.has("step");
        let connect = self.look.has("connect");
        let shape = |points: &[(f64, f64)]| {
            if step {
                steps(points, 50.0)
            } else if smooth {
                monotone(points)
            } else {
                polyline(points)
            }
        };
        if !model.low.is_empty() && !model.high.is_empty() {
            let color = model.lines.first().map_or("", |l| l.color);
            let upper: Vec<(f64, f64)> = (0..n).filter_map(|i| model.high.get(i).filter(|v| v.is_finite()).map(|v| (x(i), scale.y(*v)))).collect();
            let lower: Vec<(f64, f64)> = (0..n).rev().filter_map(|i| model.low.get(i).filter(|v| v.is_finite()).map(|v| (x(i), scale.y(*v)))).collect();
            if upper.len() > 1 && lower.len() > 1 {
                let mut d = shape(&upper);
                d.push_str(&format!(" L{}", shape(&lower).trim_start_matches('M')));
                d.push_str(" Z");
                paths.push_str(&format!(r#"<path class="{color} cs-s0" d="{d}" fill="currentColor" fill-opacity="0.13" stroke="none"/>"#));
            }
        }
        for line in model.lines.iter().filter(|l| l.kind == Kind::Area) {
            let tops: Vec<(f64, f64)> = (0..n).map(|i| (x(i), line.tops.get(i).map_or(f64::NAN, |v| scale.y(*v)))).collect();
            for run in runs(&tops, connect || model.stacked) {
                if run.len() < 2 {
                    continue;
                }
                let first = ((run[0].0 - 50.0) / 100.0).round() as usize;
                let last = ((run[run.len() - 1].0 - 50.0) / 100.0).round() as usize;
                let floor: Vec<(f64, f64)> = (first..=last).rev().map(|i| (x(i), if model.stacked { scale.y(line.bottoms[i]) } else { base })).collect();
                let mut d = shape(&run);
                d.push_str(&format!(" L{}", shape(&floor).trim_start_matches('M')));
                d.push_str(" Z");
                let opacity = if model.stacked { "0.32" } else { "0.12" };
                paths.push_str(&format!(r#"<path class="{} {}" d="{d}" fill="currentColor" fill-opacity="{opacity}" stroke="none"/>"#, line.color, line.slot));
            }
        }
        let alert = self.alert.map(Num::get);
        let clip = format!("alert-{uid}");
        if let Some(a) = alert {
            paths.push_str(&format!(r#"<defs><clipPath id="{clip}"><rect x="0" y="-50" width="{width}" height="{}"/></clipPath></defs>"#, pct(scale.y(a) + 50.0)));
        }
        let dots_all = self.look.has("dots");
        for line in model.lines.iter().filter(|l| matches!(l.kind, Kind::Line | Kind::Area)) {
            let ys: Vec<(f64, f64)> = (0..n).map(|i| (x(i), line.tops.get(i).map_or(f64::NAN, |v| if v.is_finite() { scale.y(*v) } else { f64::NAN }))).collect();
            let mut d = String::new();
            for run in runs(&ys, connect) {
                if run.len() == 1 {
                    marks.push_str(&format!(r#"<circle class="{} {}" cx="{}%" cy="{}%" r="3.5" fill="currentColor"/>"#, line.color, line.slot, pct(run[0].0 / width * 100.0), pct(run[0].1)));
                    continue;
                }
                d.push_str(&shape(&run));
                d.push(' ');
            }
            if d.is_empty() {
                continue;
            }
            paths.push_str(&format!(
                r#"<path class="{} {}" d="{}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" vector-effect="non-scaling-stroke"/>"#,
                line.color,
                line.slot,
                d.trim_end()
            ));
            if alert.is_some() {
                paths.push_str(&format!(
                    r#"<path class="{ALERT} {}" d="{}" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" vector-effect="non-scaling-stroke" clip-path="url(#{clip})"/>"#,
                    line.slot,
                    d.trim_end()
                ));
            }
        }
        for line in model.lines.iter().filter(|l| l.kind == Kind::Dots || (dots_all && matches!(l.kind, Kind::Line | Kind::Area))) {
            marks.push_str(&format!(r#"<g class="{} {}">"#, line.color, line.slot));
            for i in 0..n {
                let Some(v) = line.tops.get(i).filter(|v| v.is_finite()) else { continue };
                let over = alert.is_some_and(|a| line.values[i] > a);
                marks.push_str(&format!(
                    r#"<circle cx="{}%" cy="{}%" r="{}" fill="currentColor" class="{} {RING}" stroke-width="2"/>"#,
                    pct(xp(i)),
                    pct(scale.y(*v)),
                    if line.kind == Kind::Dots { "4.5" } else { "3.5" },
                    if over { ALERT } else { "" }
                ));
            }
            marks.push_str("</g>");
        }
        if self.look.has("trend") {
            for (s, line) in model.lines.iter().enumerate().filter(|(_, l)| l.kind != Kind::Bar || model.lines.len() == 1) {
                let values = model.series(s);
                if let Some((slope, start)) = fit(values) {
                    let (a, b) = (start, start + slope * (values.len().saturating_sub(1)) as f64);
                    paths.push_str(&format!(
                        r#"<path class="{} {}" d="M{} {} L{} {}" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="5 4" stroke-opacity="0.85" vector-effect="non-scaling-stroke"/>"#,
                        line.color,
                        line.slot,
                        pct(x(0)),
                        pct(scale.y(a)),
                        pct(x(n.saturating_sub(1))),
                        pct(scale.y(b))
                    ));
                }
            }
        }
        let mut notes: Vec<(String, f64)> = Vec::new();
        if let Some(goal) = self.goal.map(Num::get) {
            notes.push((format!("Goal {}", units.short(goal)), goal));
        }
        if let Some(refs) = self.refs.as_ref() {
            for (name, what) in refs.iter() {
                if let Some(v) = stat(model.series(0), what) {
                    notes.push((format!("{} {}", name, units.short(v)), v));
                }
            }
        }
        let mut tags: Vec<(String, f64, &'static str)> = notes.into_iter().map(|(text, v)| (text, v, NOTE_TEXT)).collect();
        if let Some(a) = alert {
            tags.push((format!("▲ Alert {}", units.short(a)), a, ALERT_TEXT));
        }
        let mut spots: Vec<(bool, f64)> = Vec::new();
        for (text, v, tone) in tags {
            let y = scale.y(v);
            if !(0.0..=100.0).contains(&y) {
                continue;
            }
            let line_class = if tone == ALERT_TEXT { format!(r#"class="{ALERT}" stroke="currentColor" stroke-dasharray="4 3""#) } else { format!(r#"class="{REF_LINE}" stroke-dasharray="4 4""#) };
            marks.push_str(&format!(r#"<line x1="0" x2="100%" y1="{0}%" y2="{0}%" {line_class} stroke-width="1"/>"#, pct(y)));
            let options = [(true, y - 4.0), (true, y + 5.0), (false, y - 4.0), (false, y + 5.0)];
            let Some(&(right, at)) = options.iter().find(|(side, at)| *at > -2.0 && spots.iter().all(|(s, p)| s != side || (p - at).abs() > 8.0)) else { continue };
            spots.push((right, at));
            let label = Label::new(if right { "100%" } else { "0" }, format!("{}%", pct(y)), text, cx(&[tone, HALO])).dy(if at < y { "-5" } else { "12" }).halo();
            labels.push(if right { label.dx("-4").end() } else { label.dx("4") });
        }
        if let Some(events) = self.events.as_ref() {
            for (k, (name, at)) in events.iter().enumerate() {
                let Some(i) = event_at(model.all_labels(), at).map(|at| model.place(at)) else { continue };
                let xv = xp(i);
                marks.push_str(&format!(r#"<line x1="{0}%" x2="{0}%" y1="0" y2="100%" class="{REF_LINE}" stroke-width="1" stroke-dasharray="3 3"/>"#, pct(xv)));
                let label = Label::new(format!("{}%", pct(xv)), (12 + (k % 2) * 14).to_string(), name.clone(), cx(&[NOTE_TEXT, HALO])).halo();
                labels.push(if xv > 70.0 { label.dx("-5").end() } else { label.dx("5") });
            }
        }
        let live = self.look.has("live");
        let end = self.look.has("end") || live;
        let mut placed: Vec<f64> = Vec::new();
        if end {
            for line in model.lines.iter().filter(|l| l.kind != Kind::Bar) {
                let Some(i) = (0..n).rev().find(|i| line.tops.get(*i).is_some_and(|v| v.is_finite())) else { continue };
                let y = scale.y(line.tops[i]);
                if live && i + 1 == n {
                    marks.push_str(&format!(
                        r#"<g class="{} {}"><circle cx="{2}%" cy="{3}%" r="4" fill="currentColor" class="{PULSE}" opacity="0.6"/><circle cx="{2}%" cy="{3}%" r="3.5" fill="currentColor" class="{RING}" stroke-width="2"/></g>"#,
                        line.color,
                        line.slot,
                        pct(xp(i)),
                        pct(y)
                    ));
                }
                if !placed.iter().any(|p| (p - y).abs() < 7.0) {
                    placed.push(y);
                    labels.push(Label::new(format!("{}%", pct(xp(i))), format!("{}%", pct(y)), units.short(line.values[i]), cx(&[END_TEXT, line.slot])).dx("9").middle());
                }
            }
        }
        let empty = n == 0 || model.lines.iter().all(|l| l.values.iter().all(|v| !v.is_finite()));
        let bars_only = model.lines.iter().all(|l| l.kind == Kind::Bar);
        let mut columns = Vec::new();
        for i in 0..n {
            let mut rows = Vec::new();
            let mut dots = String::new();
            let mut sum = 0.0;
            let mut summed = 0;
            for line in &model.lines {
                let Some(v) = line.values.get(i).copied() else { continue };
                let over = alert.is_some_and(|a| v.is_finite() && v > a);
                let key = if matches!(line.kind, Kind::Line) { TIP_LINE } else { TIP_DOT };
                let mut shown = units.full(v);
                if self.look.has("percent") && model.stacked && line.kind != Kind::Line {
                    shown = format!("{} · {}%", shown, trim(format!("{:.1}", line.tops[i] - line.bottoms[i])));
                }
                if over {
                    shown = format!("▲ {shown}");
                }
                rows.push(TipRow { class: cx(&[TIP_ROW, line.slot]), key: cx(&[key, line.color]), name: line.name.clone(), value_class: if over { TIP_ALERT } else { TIP_VALUE }, value: shown });
                if v.is_finite() {
                    sum += v;
                    summed += 1;
                }
                if matches!(line.kind, Kind::Line | Kind::Area | Kind::Dots) && line.tops.get(i).is_some_and(|t| t.is_finite()) {
                    dots.push_str(&format!(
                        r#"<circle cx="50%" cy="{}%" r="4.5" fill="currentColor" class="{} {} {RING}" stroke-width="2"/>"#,
                        pct(scale.y(line.tops[i])),
                        if over { ALERT } else { line.color },
                        line.slot
                    ));
                }
            }
            if let (Some(a), Some(b)) = (model.low.get(i).copied(), model.high.get(i).copied()) {
                if a.is_finite() && b.is_finite() {
                    rows.push(TipRow { class: TIP_ROW.into(), key: String::new(), name: "Range".into(), value_class: TIP_VALUE, value: format!("{} – {}", units.full(a), units.full(b)) });
                }
            }
            if let Some((a, b, _)) = model.floats.get(i) {
                rows = vec![
                    TipRow { class: TIP_ROW.into(), key: String::new(), name: "Change".into(), value_class: TIP_VALUE, value: units.full(b - a) },
                    TipRow { class: TIP_ROW.into(), key: String::new(), name: "Running total".into(), value_class: TIP_VALUE, value: units.full(*b) },
                ];
            }
            if model.stacked && summed > 1 {
                rows.push(TipRow { class: TIP_TOTAL.into(), key: String::new(), name: "Total".into(), value_class: TIP_VALUE, value: units.full(sum) });
            }
            columns.push(Column {
                guide: if bars_only || !model.floats.is_empty() { BAND } else { GUIDE },
                dots: if dots.is_empty() { String::new() } else { format!(r#"<svg class="{HOVER_DOTS}">{dots}</svg>"#) },
                tip: crate::tw(&cx(&[TIP, tip_side(i, n)]), self.tip_class.as_deref()),
                title: model.labels[i].clone(),
                rows,
            });
        }
        let export = (self.look.has("export") && !empty).then(|| {
            let file = format!("{}.csv", label.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>());
            (self.csv(&model), file)
        });
        let right = if end { "mr-14 sm:mr-16" } else { "" };
        let has_labels = self.labels.as_ref().is_some_and(|l| !l.is_empty()) || self.bins.is_some() || self.look.has("total");
        let ticks: Vec<String> = model.labels.iter().map(|l| if self.bins.is_some() { l.split(" – ").next().unwrap_or(l).to_string() } else { l.clone() }).collect();
        let len = ticks.iter().map(|l| l.chars().count()).max().unwrap_or(1);
        let crowded = n * (len + 3) > 110;
        let xs = if has_labels && !empty {
            ticks
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    let edge = match i {
                        0 if crowded => "justify-start",
                        _ if crowded && i + 1 == n => "justify-end",
                        _ => "justify-center",
                    };
                    (cx(&[XCELL, every(i, n, len), edge]), l.clone())
                })
                .collect()
        } else {
            Vec::new()
        };
        let shown = if self.look.has("show") && bar_lines.is_empty() && model.floats.is_empty() && !empty {
            model.lines[0].values.iter().enumerate().map(|(i, v)| (cx(&[XCELL, every(i, n, 6), "justify-center"]), units.short(*v))).collect()
        } else {
            Vec::new()
        };
        let head = model.lines.iter().map(|l| l.name.clone()).collect();
        let rows = model.labels.iter().enumerate().map(|(i, l)| (l.clone(), model.lines.iter().map(|line| line.values.get(i).map_or("–".into(), |v| units.full(*v))).collect())).collect();
        View {
            side: side(&gutter),
            keys: self.keys(&model),
            ytitle: self.ytitle.clone(),
            export,
            head: !bare,
            gutter,
            area: crate::tw(&cx(&["relative min-w-0 flex-1", self.look.pick(HEIGHTS), right]), self.plot_class.as_deref()),
            empty: empty.then(|| self.empty.clone().unwrap_or_else(|| "No data yet".into())),
            paths: format!(r#"<svg class="absolute inset-0 size-full overflow-visible" viewBox="0 0 {width} 100" preserveAspectRatio="none" aria-hidden="true">{paths}</svg>"#),
            under,
            marks,
            labels,
            columns,
            xrow: cx(&[&crate::tw(XROW, self.axis_class.as_deref()), right]),
            xs,
            vrow: cx(&[VROW, right]),
            shown,
            xtitle: self.xtitle.clone(),
            table: Table { open: self.look.has("table") && !empty, corner: self.xtitle.clone().unwrap_or_default(), head, rows },
            legend: crate::tw(LEGEND, self.legend_class.as_deref()),
        }
    }

    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["block w-full min-w-0 [contain:inline-size]", &TOGGLES.join(" ")]))
    }

    pub fn navigator(&self, from: usize, to: usize) -> String {
        let model = self.model(Kind::Line, Some((0, usize::MAX)));
        let n = model.labels.len().max(1);
        let scale = &model.scale;
        let line = model.lines.first();
        let color = line.map_or("", |l| l.color);
        let points: Vec<(f64, f64)> = line.map(|l| (0..n).map(|i| (i as f64 * 100.0 + 50.0, l.tops.get(i).map_or(f64::NAN, |v| scale.y(*v)))).collect()).unwrap_or_default();
        let d: String = runs(&points, true).iter().map(|r| polyline(r)).collect::<Vec<_>>().join(" ");
        let whole = model.all_labels().len().max(1);
        let (a, b) = (from as f64 / whole as f64 * 100.0, to.min(whole) as f64 / whole as f64 * 100.0);
        format!(
            r#"<svg class="absolute inset-0 size-full overflow-visible" viewBox="0 0 {} 100" preserveAspectRatio="none" aria-hidden="true"><path class="{color}" d="{d}" fill="none" stroke="currentColor" stroke-width="1.25" vector-effect="non-scaling-stroke" opacity="0.7"/></svg><svg class="absolute inset-0 size-full" aria-hidden="true"><rect x="0" width="{}%" height="100%" class="fill-stone-900/[0.06] dark:fill-white/[0.06]"/><rect x="{}%" width="{}%" height="100%" class="fill-stone-900/[0.06] dark:fill-white/[0.06]"/><rect x="{}%" width="{}%" height="100%" class="{color}" fill="none" stroke="currentColor" stroke-width="1.5" rx="4"/></svg>"#,
            n * 100,
            pct(a),
            pct(b),
            pct(100.0 - b),
            pct(a),
            pct(b - a)
        )
    }

    pub fn rows(&self) -> Bars {
        let values = clean(self.values.as_ref());
        let palette = self.palette();
        let multi = self.look.has("multi");
        let (track, stroke) = self.look.pick(TRACKS);
        let top = self.max.map(Num::get).filter(|top| *top > 0.0).unwrap_or_else(|| values.iter().copied().fold(0.0, f64::max));
        let kept = thin(&[&values], values.len(), limit_of(self.limit, POINTS), &[]);
        let note = (kept.len() < values.len()).then(|| format!("Showing {} of {}", kept.len(), values.len()));
        let rows = kept
            .into_iter()
            .map(|i| (i, &values[i]))
            .map(|(i, value)| {
                let share = if top > 0.0 { (value / top).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
                let color = if multi { palette[i % palette.len()] } else { palette[0] };
                let line = if share > 0.0 {
                    format!(
                        r#"<line class="{color}" x1="0" y1="5" x2="{share:.2}" y2="5" stroke="currentColor" stroke-width="{}" stroke-linecap="round" vector-effect="non-scaling-stroke"/>"#,
                        number(stroke)
                    )
                } else {
                    String::new()
                };
                Bar {
                    name: self.name(i),
                    value: self.show(*value),
                    title: format!("{}: {}", self.name(i), self.show(*value)),
                    track: crate::tw(&cx(&["w-full rounded-full bg-stone-900/[0.06] dark:bg-white/[0.08]", track]), self.track_class.as_deref()),
                    svg: format!(r#"<svg class="block size-full overflow-visible" viewBox="0 0 100 10" preserveAspectRatio="none" aria-hidden="true">{line}</svg>"#),
                }
            })
            .collect();
        Bars {
            root: self.look.finish("grid w-full min-w-0 grid-cols-[minmax(0,max-content)_minmax(3rem,1fr)_auto] items-center gap-x-3 gap-y-2.5 sm:gap-x-4"),
            summary: self.summary(),
            name: crate::tw(ROW_NAME, self.axis_class.as_deref()),
            value: ROW_VALUE.into(),
            rows,
            note: note.map(|text| (cx(&["col-span-full text-xs tabular-nums", MUTED]), text)),
        }
    }
}

pub const ZOOM_INPUT: &str = "pointer-events-none absolute inset-0 h-full w-full cursor-ew-resize appearance-none bg-transparent outline-none [&::-moz-range-thumb]:pointer-events-auto [&::-moz-range-thumb]:h-full [&::-moz-range-thumb]:w-3 [&::-moz-range-thumb]:rounded-md [&::-moz-range-thumb]:border-0 [&::-moz-range-thumb]:bg-stone-500/80 [&::-webkit-slider-thumb]:pointer-events-auto [&::-webkit-slider-thumb]:h-10 [&::-webkit-slider-thumb]:w-3 [&::-webkit-slider-thumb]:cursor-ew-resize [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-md [&::-webkit-slider-thumb]:bg-stone-500/80 [&::-webkit-slider-thumb]:shadow focus-visible:[&::-webkit-slider-thumb]:outline-2 focus-visible:[&::-webkit-slider-thumb]:outline-offset-1 focus-visible:[&::-webkit-slider-thumb]:outline-stone-500 dark:[&::-webkit-slider-thumb]:bg-stone-300/80";
pub const ZOOM_TRACK: &str = "relative mt-3 h-10 w-full min-w-0 overflow-hidden rounded-lg bg-stone-900/[0.02] ring-1 ring-stone-900/10 dark:bg-white/[0.02] dark:ring-white/10";

pub struct Key {
    pub slot: &'static str,
    pub swatch: String,
    pub name: String,
}

pub struct Label {
    pub clip: Option<String>,
    pub x: String,
    pub y: String,
    pub dx: Option<&'static str>,
    pub dy: Option<&'static str>,
    pub anchor: Option<&'static str>,
    pub baseline: Option<&'static str>,
    pub halo: bool,
    pub class: String,
    pub text: String,
}

impl Label {
    pub fn new(x: impl Into<String>, y: impl Into<String>, text: impl Into<String>, class: impl Into<String>) -> Label {
        Label { clip: None, x: x.into(), y: y.into(), dx: None, dy: None, anchor: None, baseline: None, halo: false, class: class.into(), text: text.into() }
    }
    pub fn dx(mut self, value: &'static str) -> Label {
        self.dx = Some(value);
        self
    }
    pub fn dy(mut self, value: &'static str) -> Label {
        self.dy = Some(value);
        self
    }
    pub fn end(mut self) -> Label {
        self.anchor = Some("end");
        self
    }
    pub fn center(mut self) -> Label {
        self.anchor = Some("middle");
        self
    }
    pub fn middle(mut self) -> Label {
        self.baseline = Some("middle");
        self
    }
    pub fn clip(mut self, id: String) -> Label {
        self.clip = Some(format!("url(#{id})"));
        self
    }
    pub fn halo(mut self) -> Label {
        self.halo = true;
        self
    }
    pub fn paint(&self) -> Option<&'static str> {
        self.halo.then_some("stroke")
    }
    pub fn stroke(&self) -> Option<&'static str> {
        self.halo.then_some("3")
    }
}

pub struct TipRow {
    pub class: String,
    pub key: String,
    pub name: String,
    pub value_class: &'static str,
    pub value: String,
}

pub struct Column {
    pub guide: &'static str,
    pub dots: String,
    pub tip: String,
    pub title: String,
    pub rows: Vec<TipRow>,
}

pub struct Table {
    pub open: bool,
    pub corner: String,
    pub head: Vec<String>,
    pub rows: Vec<(String, Vec<String>)>,
}

pub struct View {
    pub side: &'static str,
    pub keys: Vec<Key>,
    pub ytitle: Option<String>,
    pub export: Option<(String, String)>,
    pub head: bool,
    pub gutter: Vec<Label>,
    pub area: String,
    pub empty: Option<String>,
    pub paths: String,
    pub under: String,
    pub marks: String,
    pub labels: Vec<Label>,
    pub columns: Vec<Column>,
    pub xrow: String,
    pub xs: Vec<(String, String)>,
    pub vrow: String,
    pub shown: Vec<(String, String)>,
    pub xtitle: Option<String>,
    pub table: Table,
    pub legend: String,
}

#[doc(hidden)]
#[macro_export]
macro_rules! __labels {
    ($list:expr) => {
        $list
            .into_iter()
            .map(|__l: $crate::kit::chart::Label| {
                let (__paint, __stroke) = (__l.paint(), __l.stroke());
                tag!("text", class: __l.class, x: __l.x, y: __l.y, dx: __l.dx, dy: __l.dy, "text-anchor": __l.anchor, "dominant-baseline": __l.baseline,
                    "paint-order": __paint, "stroke-width": __stroke, "clip-path": __l.clip, __l.text)
            })
            .collect::<::std::vec::Vec<Node>>()
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __table {
    ($t:expr) => {{
        let __t: $crate::kit::chart::Table = $t;
        table![class: $crate::kit::chart::TABLE,
            thead![tr![if __t.corner.is_empty() { td![] } else { th![scope: "col", __t.corner] }, __t.head.into_iter().map(|__h| th![scope: "col", __h]).collect::<::std::vec::Vec<Node>>()]],
            tbody![__t.rows.into_iter().map(|(__l, __v)| tr![th![scope: "row", class: "whitespace-nowrap font-medium", __l],
                __v.into_iter().map(|__c| td![__c]).collect::<::std::vec::Vec<Node>>()]).collect::<::std::vec::Vec<Node>>()],
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __view {
    ($view:expr) => {{
        let $crate::kit::chart::View { side: __side, keys: __keys, ytitle: __ytitle, export: __export, head: __head, gutter: __gutter, area: __area, empty: __empty, paths: __paths, under: __under, marks: __marks,
            labels: __labels, columns: __columns, xrow: __xrow, xs: __xs, vrow: __vrow, shown: __shown, xtitle: __xtitle, table: __table, legend: __legend } = $view;
        let __top = (__ytitle.is_some() || !__keys.is_empty() || __export.is_some()).then(|| div![class: "mb-2 flex min-w-0 flex-wrap items-center justify-end gap-2",
            __ytitle.map(|__t| span![class: "mr-auto truncate text-xs font-medium text-stone-500 dark:text-stone-400", __t]),
            (!__keys.is_empty()).then(|| div![class: __legend, role: "group", aria-label: "Series",
                __keys.into_iter().map(|__k| label![class: $crate::kit::chart::KEY,
                    input![class: "sr-only", "type": "checkbox", checked: true, data-key: __k.slot, aria-label: ::std::format!("Show {}", __k.name)],
                    span![class: __k.swatch, aria-hidden: "true"],
                    span![class: "truncate", __k.name],
                ]).collect::<::std::vec::Vec<Node>>()]),
            __export.map(|(__csv, __file)| button![class: $crate::kit::chart::ACTION, "type": "button", aria-label: "Download CSV", onclick: move |_| download::file(&__file, &__csv), markup($crate::icons::download().to_string()), "CSV"]),
        ]);
        let __plot = match __empty {
            ::core::option::Option::Some(__text) => div![class: __area, div![class: $crate::kit::chart::EMPTY, __text]],
            ::core::option::Option::None => div![class: __area,
                (!__under.is_empty()).then(|| svg![class: "absolute inset-0 size-full overflow-visible", aria-hidden: "true", markup(__under)]),
                markup(__paths),
                svg![class: "absolute inset-0 size-full overflow-visible", aria-hidden: "true", markup(__marks), $crate::__labels!(__labels)],
                (!__columns.is_empty()).then(|| div![class: $crate::kit::chart::OVERLAY, aria-hidden: "true",
                    __columns.into_iter().map(|__c| div![class: $crate::kit::chart::COLUMN,
                        div![class: __c.guide],
                        (!__c.dots.is_empty()).then(|| markup(__c.dots)),
                        div![class: __c.tip,
                            p![class: $crate::kit::chart::TIP_TITLE, __c.title],
                            __c.rows.into_iter().map(|__r| div![class: __r.class,
                                (!__r.key.is_empty()).then(|| span![class: __r.key]),
                                span![class: $crate::kit::chart::TIP_NAME, __r.name],
                                span![class: __r.value_class, __r.value],
                            ]).collect::<::std::vec::Vec<Node>>(),
                        ],
                    ]).collect::<::std::vec::Vec<Node>>()
                ]),
            ],
        };
        let __open = __table.open;
        let __has_rows = !__table.rows.is_empty();
        ::std::vec![
            __top.unwrap_or_else(|| Node::Fragment(::std::vec::Vec::new())),
            div![class: "flex w-full min-w-0 pt-2",
                __head.then(|| div![class: ::std::format!("relative {}", __side), aria-hidden: "true",
                    svg![class: "absolute inset-0 size-full overflow-visible", $crate::__labels!(__gutter)]]),
                __plot,
            ],
            (!__xs.is_empty()).then(|| div![class: "flex w-full min-w-0", aria-hidden: "true",
                __head.then(|| div![class: __side]),
                div![class: __xrow, __xs.into_iter().map(|(__c, __t)| div![class: __c, __t]).collect::<::std::vec::Vec<Node>>()],
            ]).unwrap_or_else(|| Node::Fragment(::std::vec::Vec::new())),
            (!__shown.is_empty()).then(|| div![class: "flex w-full min-w-0", aria-hidden: "true",
                __head.then(|| div![class: __side]),
                div![class: __vrow, __shown.into_iter().map(|(__c, __t)| div![class: __c, __t]).collect::<::std::vec::Vec<Node>>()],
            ]).unwrap_or_else(|| Node::Fragment(::std::vec::Vec::new())),
            __xtitle.map(|__t| p![class: "mt-1 text-center text-xs font-medium text-stone-500 dark:text-stone-400", __t]).unwrap_or_else(|| Node::Fragment(::std::vec::Vec::new())),
            if !__has_rows {
                Node::Fragment(::std::vec::Vec::new())
            } else if __open {
                details![class: "mt-3",
                    summary![class: $crate::kit::chart::SUMMARY, markup($crate::icons::table().to_string()), "Data table"],
                    div![class: "mt-1 max-h-72 overflow-auto rounded-lg", $crate::__table!(__table)],
                ]
            } else {
                div![class: "sr-only", $crate::__table!(__table)]
            },
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __chart {
    ($p:ident [$($a:tt)*] $kind:expr) => {{
        let __uid = uid();
        let __id = $p.look.id_with("chart", &__uid);
        let __label = $p.summary();
        let __root = $p.root_class();
        if $p.look.has("zoom") {
            let __n = $p.points();
            let __from: State<usize> = state(0usize);
            let __to: State<usize> = state(__n);
            let (__a, __b) = (__from.get().min(__n.saturating_sub(1)), __to.get().clamp(1, __n.max(1)));
            let (__a, __b) = if __b <= __a { (__a, (__a + 1).min(__n.max(1))) } else { (__a, __b) };
            let __view = $p.view(&__uid, $kind, ::core::option::Option::Some((__a, __b)));
            let __side = __view.side;
            let __nav = $p.navigator(__a, __b);
            let __last = __n.saturating_sub(1).to_string();
            let __bare = $p.look.has("bare");
            figure![class: __root, id: __id, role: "figure", aria-label: __label, $($a)*
                $crate::__view!(__view),
                div![class: "flex w-full min-w-0",
                    (!__bare).then(|| div![class: __side]),
                    div![class: $crate::kit::chart::ZOOM_TRACK,
                        markup(__nav),
                        input![class: $crate::kit::chart::ZOOM_INPUT, "type": "range", min: "0", max: __last.clone(), step: "1", value: __a.to_string(), aria-label: "Zoom start",
                            oninput: move |__e: Event| { let __v = __e.value.parse::<usize>().unwrap_or(0); __from.set(__v.min(__to.get().saturating_sub(2))); }],
                        input![class: $crate::kit::chart::ZOOM_INPUT, "type": "range", min: "0", max: __last, step: "1", value: __b.saturating_sub(1).to_string(), aria-label: "Zoom end",
                            oninput: move |__e: Event| { let __v = __e.value.parse::<usize>().unwrap_or(0) + 1; __to.set(__v.max(__from.get() + 2)); }],
                    ],
                ],
            ]
        } else {
            let __view = $p.view(&__uid, $kind, ::core::option::Option::None);
            figure![class: __root, id: __id, role: "figure", aria-label: __label, $($a)* $crate::__view!(__view)]
        }
    }};
}

#[macro_export]
macro_rules! barchart {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        if $p.look.has("horizontal") {
            let __uid = uid();
            let __id = $p.look.id_with("chart", &__uid);
            let $crate::kit::chart::Bars { root: __root, summary: __summary, name: __name, value: __value, rows: __rows, note: __note } = $p.rows();
            figure![class: __root, id: __id, aria-label: __summary, $($a)*
                __rows.into_iter().map(|__r| ::std::vec![
                    span![class: __name.clone(), "title": __r.name.clone(), __r.name],
                    div![class: __r.track, "title": __r.title, markup(__r.svg)],
                    span![class: __value.clone(), __r.value],
                ]).flatten().collect::<::std::vec::Vec<Node>>(),
                __note.map(|(__c, __t)| p![class: __c, __t]),
            ]
        } else {
            $crate::__chart!($p [$($a)*] $crate::kit::chart::Kind::Bar)
        }
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start barchart Chart; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start barchart Chart; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start barchart Chart; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start barchart Chart; $($t)*) };
}

#[macro_export]
macro_rules! linechart {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        $crate::__chart!($p [$($a)*] $crate::kit::chart::Kind::Line)
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start linechart Chart; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start linechart Chart; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start linechart Chart; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start linechart Chart; $($t)*) };
}

#[macro_export]
macro_rules! areachart {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        $p.look.set("area");
        $crate::__chart!($p [$($a)*] $crate::kit::chart::Kind::Area)
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start areachart Chart; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start areachart Chart; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start areachart Chart; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start areachart Chart; $($t)*) };
}

#[macro_export]
macro_rules! chart {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        $crate::__chart!($p [$($a)*] $crate::kit::chart::Kind::Line)
    }};
    ($($t:tt)*) => { $crate::__go!(@start chart Chart; $($t)*) };
}

const RING_SIZES: [&str; 5] = ["w-28", "w-36", "w-44", "w-56", "w-72"];
const CENTER_TEXT: [&str; 5] = ["text-base", "text-lg", "text-2xl", "text-3xl", "text-4xl"];
pub const CAPTION: &str = "mt-0.5 max-w-full truncate text-xs text-stone-500 dark:text-stone-400";
pub const LEGEND_ITEM: &str = "flex min-w-0 items-center gap-2.5 text-sm";
pub const LEGEND_NAME: &str = "min-w-0 flex-1 truncate text-stone-600 dark:text-stone-300";
pub const LEGEND_VALUE: &str = "font-semibold tabular-nums text-stone-900 dark:text-white";
pub const LEGEND_SHARE: &str = "w-12 text-right text-xs tabular-nums text-stone-500 dark:text-stone-400";

pub struct Slice {
    pub dot: String,
    pub name: String,
    pub value: String,
    pub share: String,
}

pub struct Center {
    pub wrap: String,
    pub class: String,
    pub text: String,
    pub caption: Option<String>,
}

pub struct Ring {
    pub root: String,
    pub ring: String,
    pub svg: String,
    pub center: Option<Center>,
    pub legend: String,
    pub slices: Vec<Slice>,
}

props! {
    Donut ["thin", "thick", "pie", "below", "bare"] {
        values: Nums,
        labels: Strs,
        colors: Strs,
        center: String,
        caption: String,
        prefix: String,
        suffix: String,
        label: String,
        limit: Num,
        ring_class: String,
        center_class: String,
        legend_class: String,
    }
}

impl<N> Donut<N> {
    pub fn fold(&mut self) {
        fold(&mut self.values, &mut self.labels, &mut self.colors, limit_of(self.limit, PARTS), "Part");
    }

    fn name(&self, i: usize) -> String {
        self.labels.as_ref().and_then(|labels| labels.get(i)).map(str::to_string).unwrap_or_else(|| format!("Part {}", i + 1))
    }

    fn show(&self, value: f64) -> String {
        fmt(value, self.prefix.as_deref().unwrap_or(""), self.suffix.as_deref().unwrap_or(""))
    }

    pub fn summary(&self) -> String {
        let values = clean(self.values.as_ref());
        let total: f64 = values.iter().map(|value| value.max(0.0)).sum();
        let label = self.label.clone().unwrap_or_else(|| "Chart".into());
        let parts: Vec<String> = values.iter().enumerate().map(|(i, value)| format!("{} {} ({})", self.name(i), self.show(*value), share(*value, total))).collect();
        format!("{label}: {}; total {}", parts.join(", "), self.show(total))
    }

    pub fn ring(&self) -> Ring {
        let look = &self.look;
        let values = clean(self.values.as_ref());
        let total: f64 = values.iter().map(|value| value.max(0.0)).sum();
        let palette = palette(look, self.colors.as_ref());
        let color = |i: usize| palette[i % palette.len()];
        let pie = look.has("pie");
        let label = esc(&self.summary());
        let mut svg = format!(r#"<svg class="block size-full" viewBox="0 0 100 100" role="img" aria-label="{label}"><title>{label}</title>"#);
        let parts = values.iter().filter(|value| **value > 0.0).count();
        if pie {
            if parts == 0 {
                svg.push_str(r#"<circle class="fill-stone-900/[0.06] dark:fill-white/[0.08]" cx="50" cy="50" r="48"/>"#);
            }
            let mut angle = -std::f64::consts::FRAC_PI_2;
            for (i, value) in values.iter().enumerate().filter(|(_, value)| **value > 0.0) {
                let part = value / total;
                let title = esc(&format!("{}: {} ({})", self.name(i), self.show(*value), share(*value, total)));
                let shape = if part >= 0.9999 {
                    r#"<circle cx="50" cy="50" r="48" fill="currentColor""#.to_string()
                } else {
                    let end = angle + part * std::f64::consts::TAU;
                    let (x0, y0, x1, y1) = (50.0 + 48.0 * angle.cos(), 50.0 + 48.0 * angle.sin(), 50.0 + 48.0 * end.cos(), 50.0 + 48.0 * end.sin());
                    angle = end;
                    format!(r#"<path d="M50 50 L{x0:.3} {y0:.3} A48 48 0 {} 1 {x1:.3} {y1:.3} Z" fill="currentColor" stroke-linejoin="round""#, u8::from(part > 0.5))
                };
                let tag = if shape.starts_with("<circle") { "circle" } else { "path" };
                svg.push_str(&format!(
                    r#"<g class="{}">{shape} class="stroke-white transition-opacity duration-150 hover:opacity-80 dark:stroke-stone-900" stroke-width="1"><title>{title}</title></{tag}></g>"#,
                    color(i)
                ));
            }
        } else {
            let thickness = if look.has("thin") {
                6.0
            } else if look.has("thick") {
                18.0
            } else {
                11.0
            };
            let radius = 50.0 - thickness / 2.0 - 1.0;
            let length = std::f64::consts::TAU * radius;
            let gap = if parts > 1 { 1.4 } else { 0.0 };
            svg.push_str(&format!(
                r#"<circle class="stroke-stone-900/[0.06] dark:stroke-white/[0.08]" cx="50" cy="50" r="{radius:.3}" fill="none" stroke-width="{thickness}"/>"#
            ));
            let mut start = 0.0;
            for (i, value) in values.iter().enumerate() {
                let size = if total > 0.0 { value.max(0.0) / total * length } else { 0.0 };
                if size > 0.0 {
                    let shown = (size - gap).max(0.01);
                    let title = esc(&format!("{}: {} ({})", self.name(i), self.show(*value), share(*value, total)));
                    svg.push_str(&format!(
                        r#"<g class="{}"><circle class="transition-opacity duration-150 hover:opacity-75" cx="50" cy="50" r="{radius:.3}" fill="none" stroke="currentColor" stroke-width="{thickness}" stroke-dasharray="{shown:.3} {:.3}" stroke-dashoffset="{:.3}" transform="rotate(-90 50 50)"><title>{title}</title></circle></g>"#,
                        color(i),
                        length - shown,
                        -(start + gap / 2.0)
                    ));
                }
                start += size;
            }
        }
        svg.push_str("</svg>");
        let center = (!pie).then(|| {
            let inset = if look.has("thin") {
                "inset-[10%]"
            } else if look.has("thick") {
                "inset-[22%]"
            } else {
                "inset-[15%]"
            };
            Center {
                wrap: cx(&["pointer-events-none absolute flex flex-col items-center justify-center text-center leading-tight", inset]),
                class: crate::tw(&cx(&["max-w-full truncate font-semibold tabular-nums tracking-tight text-stone-900 dark:text-white", look.pick(CENTER_TEXT)]), self.center_class.as_deref()),
                text: self.center.clone().unwrap_or_else(|| self.show(total)),
                caption: self.caption.clone().or_else(|| self.center.is_none().then(|| "Total".to_string())),
            }
        });
        let below = look.has("below");
        let slices = if look.has("bare") {
            Vec::new()
        } else {
            values.iter().enumerate().map(|(i, value)| Slice { dot: cx(&[KEY_DOT, color(i)]), name: self.name(i), value: self.show(*value), share: share(*value, total) }).collect()
        };
        Ring {
            root: look.finish(if below { "flex w-full min-w-0 flex-col items-center gap-5" } else { "flex w-full min-w-0 flex-col items-center gap-6 sm:flex-row sm:gap-8" }),
            ring: crate::tw(&cx(&["relative aspect-square max-w-full shrink-0", look.pick(RING_SIZES)]), self.ring_class.as_deref()),
            svg,
            center,
            legend: crate::tw(if below { "grid w-full min-w-0 grid-cols-1 gap-x-6 gap-y-2 sm:grid-cols-2" } else { "grid w-full min-w-0 max-w-sm gap-2.5" }, self.legend_class.as_deref()),
            slices,
        }
    }
}

pub fn share(value: f64, total: f64) -> String {
    let part = if total > 0.0 { value.max(0.0) / total * 100.0 } else { 0.0 };
    let part = if part >= 10.0 { part.round() } else { (part * 10.0).round() / 10.0 };
    format!("{}%", number(part))
}

#[macro_export]
macro_rules! donut {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("donut", &__uid);
        $p.fold();
        let $crate::kit::chart::Ring { root: __root, ring: __ring, svg: __svg, center: __center, legend: __legend, slices: __slices } = $p.ring();
        figure![class: __root, id: __id, $($a)*
            div![class: __ring,
                markup(__svg),
                __center.map(|__c| div![class: __c.wrap, aria-hidden: "true",
                    span![class: __c.class, __c.text],
                    __c.caption.map(|__t| span![class: $crate::kit::chart::CAPTION, __t])
                ])
            ],
            (!__slices.is_empty()).then(|| ul![class: __legend,
                __slices.into_iter().map(|__s| li![class: $crate::kit::chart::LEGEND_ITEM,
                    span![class: __s.dot, aria-hidden: "true"],
                    span![class: $crate::kit::chart::LEGEND_NAME, __s.name],
                    span![class: $crate::kit::chart::LEGEND_VALUE, __s.value],
                    span![class: $crate::kit::chart::LEGEND_SHARE, __s.share]
                ]).collect::<::std::vec::Vec<Node>>()
            ])
        ]
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start donut Donut; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start donut Donut; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start donut Donut; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start donut Donut; $($t)*) };
}

#[macro_export]
macro_rules! pie {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        $p.look.set("pie");
        $crate::donut!(@view $p [$($a)*] [$($b)*] [$($o)*])
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start pie Donut; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start pie Donut; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start pie Donut; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start pie Donut; $($t)*) };
}

pub const LEVELS: [&str; 5] = ["bg-stone-900/[0.06] dark:bg-white/[0.07]", "bg-current opacity-25", "bg-current opacity-50", "bg-current opacity-75", "bg-current"];
const CELL_SIZES: [&str; 5] = ["size-2", "size-2.5", "size-3", "size-3.5", "size-4"];
const HEAD_WIDTHS: [&str; 5] = ["w-2", "w-2.5", "w-3", "w-3.5", "w-4"];
const FULL_WIDTHS: [&str; 5] = ["max-w-xs", "max-w-sm", "max-w-md", "max-w-xl", "max-w-3xl"];
const AXIS_TEXT: &str = "text-[10px] leading-none text-stone-500 dark:text-stone-400";
pub const HEAT_KEY: &str = "mt-3 flex items-center justify-end gap-1 text-[11px] text-stone-500 dark:text-stone-400";
pub const HEAT_KEY_CELL: [&str; 5] = [
    "size-2.5 rounded-[3px] bg-stone-900/[0.06] dark:bg-white/[0.07]",
    "size-2.5 rounded-[3px] bg-current opacity-25",
    "size-2.5 rounded-[3px] bg-current opacity-50",
    "size-2.5 rounded-[3px] bg-current opacity-75",
    "size-2.5 rounded-[3px] bg-current",
];

pub struct HeatRow {
    pub name: Option<String>,
    pub cells: Vec<(String, String)>,
}

pub struct Grid {
    pub root: String,
    pub scroll: String,
    pub grid: String,
    pub row: String,
    pub side: Option<String>,
    pub head: Vec<(String, String)>,
    pub rows: Vec<HeatRow>,
    pub key: Option<String>,
    pub less: String,
    pub more: String,
}

props! {
    Heat ["full", "bare"] {
        values: Nums,
        cols: Num,
        labels: Strs,
        rows: Strs,
        names: Strs,
        max: Num,
        prefix: String,
        suffix: String,
        label: String,
        less: String,
        more: String,
        limit: Num,
        cell_class: String,
        legend_class: String,
    }
}

pub fn level(value: f64, max: f64) -> usize {
    if value <= 0.0 || max <= 0.0 {
        0
    } else {
        ((value / max * 4.0).ceil() as usize).clamp(1, 4)
    }
}

fn joined(names: Option<Strs>, count: usize, each: usize) -> Option<Strs> {
    names.filter(|names| !names.is_empty()).map(|names| {
        let name = |at: usize| names.get(at).unwrap_or("");
        Strs((0..count.div_ceil(each)).map(|part| span_name(name(part * each), name((part * each + each).min(count) - 1))).collect())
    })
}

pub(crate) fn span_name(first: &str, last: &str) -> String {
    if first == last || last.is_empty() {
        first.to_string()
    } else {
        format!("{first} – {last}")
    }
}

impl<N> Heat<N> {
    pub fn merge(&mut self) {
        let values = clean(self.values.as_ref());
        let limit = limit_of(self.limit, CELLS);
        if values.len() <= limit {
            return;
        }
        let cols = self.cols.map_or(7, |cols| cols.get().max(1.0) as usize);
        let count = values.len().div_ceil(cols);
        let tall = count >= cols;
        let each = if tall { count.div_ceil((limit / cols).max(1)) } else { cols.div_ceil((limit / count).max(1)) };
        let (wide, high) = if tall { (cols, count.div_ceil(each)) } else { (cols.div_ceil(each), count) };
        let mut cells: Vec<Option<(usize, usize)>> = vec![None; wide * high];
        for at in 0..values.len() {
            let (row, col) = if tall { (at / cols / each, at % cols) } else { (at / cols, at % cols / each) };
            let cell = &mut cells[row * wide + col];
            *cell = Some(cell.map_or((at, at), |(best, _)| (if values[at] > values[best] { at } else { best }, at)));
        }
        cells.truncate(cells.iter().rposition(Option::is_some).map_or(0, |last| last + 1));
        self.names = self.names.take().filter(|names| !names.is_empty()).map(|names| Strs(cells.iter().map(|cell| cell.and_then(|(best, _)| names.get(best)).unwrap_or("").to_string()).collect()));
        if tall {
            self.rows = joined(self.rows.take(), count, each);
        } else {
            self.labels = joined(self.labels.take(), cols, each);
        }
        self.cols = Some(Num(wide as f64));
        self.values = Some(Nums(cells.iter().map(|cell| cell.map_or(0.0, |(best, _)| values[best])).collect()));
    }

    fn show(&self, value: f64) -> String {
        fmt(value, self.prefix.as_deref().unwrap_or(""), self.suffix.as_deref().unwrap_or(""))
    }

    pub fn summary(&self) -> String {
        let values = clean(self.values.as_ref());
        let label = self.label.clone().unwrap_or_else(|| "Activity".into());
        let total: f64 = values.iter().sum();
        let top = values.iter().copied().fold(0.0, f64::max);
        let busy = values.iter().filter(|value| **value > 0.0).count();
        format!("{label}: {} of {} with activity, total {}, most {}", busy, values.len(), self.show(total), self.show(top))
    }

    pub fn grid(&self) -> Grid {
        let look = &self.look;
        let values = clean(self.values.as_ref());
        let cols = self.cols.map(|cols| cols.get().max(1.0) as usize).unwrap_or(7);
        let top = self.max.map(Num::get).filter(|top| *top > 0.0).unwrap_or_else(|| values.iter().copied().fold(0.0, f64::max));
        let full = look.has("full");
        let (cell, head) = if full {
            ("aspect-square min-w-0 flex-1 rounded-md", "min-w-0 flex-1 truncate text-center")
        } else {
            (look.pick(CELL_SIZES), look.pick(HEAD_WIDTHS))
        };
        let corner = if full { "" } else { "shrink-0 rounded-[3px]" };
        let gap = if full { "gap-1 sm:gap-1.5" } else { "gap-[3px]" };
        let has_sides = self.rows.as_ref().is_some_and(|rows| !rows.is_empty());
        let side = has_sides.then(|| cx(&["w-8 shrink-0 self-center truncate pr-1", AXIS_TEXT]));
        let col_name = |c: usize| self.labels.as_ref().and_then(|labels| labels.get(c)).unwrap_or("").to_string();
        let row_name = |r: usize| self.rows.as_ref().and_then(|rows| rows.get(r)).unwrap_or("").to_string();
        let head = match &self.labels {
            Some(labels) if !labels.is_empty() => (0..cols).map(|c| (cx(&[head, "overflow-visible whitespace-nowrap", AXIS_TEXT]), col_name(c))).collect(),
            _ => Vec::new(),
        };
        let count = values.len().div_ceil(cols);
        let rows = (0..count)
            .map(|r| HeatRow {
                name: has_sides.then(|| row_name(r)),
                cells: (0..cols)
                    .map(|c| {
                        let i = r * cols + c;
                        match values.get(i) {
                            Some(value) => {
                                let name = self.names.as_ref().and_then(|names| names.get(i)).map(str::to_string).unwrap_or_else(|| {
                                    let place = [row_name(r), col_name(c)].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
                                    if place.is_empty() {
                                        format!("#{}", i + 1)
                                    } else {
                                        place
                                    }
                                });
                                let class = crate::tw(&cx(&[cell, corner, LEVELS[level(*value, top)], "transition-transform duration-150 hover:scale-125"]), self.cell_class.as_deref());
                                (class, format!("{name}: {}", self.show(*value)))
                            }
                            None => (cx(&[cell, corner, "invisible"]), String::new()),
                        }
                    })
                    .collect(),
            })
            .collect();
        Grid {
            root: look.finish(&cx(&["w-full min-w-0", look.tone_or(Color::Emerald).text])),
            scroll: if full { "w-full".into() } else { "w-full overflow-x-auto pb-1".into() },
            grid: if full { cx(&["flex w-full flex-col", look.pick(FULL_WIDTHS), gap]) } else { cx(&["flex w-max flex-col", gap]) },
            row: cx(&["flex", if full { "w-full" } else { "" }, gap]),
            side,
            head,
            rows,
            key: (!look.has("bare")).then(|| crate::tw(HEAT_KEY, self.legend_class.as_deref())),
            less: self.less.clone().unwrap_or_else(|| "Less".into()),
            more: self.more.clone().unwrap_or_else(|| "More".into()),
        }
    }
}

#[macro_export]
macro_rules! heatmap {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("heatmap", &__uid);
        let __summary = $p.summary();
        $p.merge();
        let $crate::kit::chart::Grid { root: __root, scroll: __scroll, grid: __grid, row: __row, side: __side, head: __head, rows: __rows, key: __key, less: __less, more: __more } = $p.grid();
        figure![class: __root, id: __id, "role": "img", aria-label: __summary, $($a)*
            div![class: __scroll,
                div![class: __grid,
                    (!__head.is_empty()).then(|| div![class: __row.clone(),
                        __side.clone().map(|__s| span![class: __s]),
                        __head.into_iter().map(|(__c, __t)| span![class: __c, __t]).collect::<::std::vec::Vec<Node>>()
                    ]),
                    __rows.into_iter().map(|__r| div![class: __row.clone(),
                        __r.name.map(|__t| span![class: __side.clone(), __t]),
                        __r.cells.into_iter().map(|(__c, __t)| span![class: __c, "title": (!__t.is_empty()).then_some(__t)]).collect::<::std::vec::Vec<Node>>()
                    ]).collect::<::std::vec::Vec<Node>>()
                ]
            ],
            __key.map(|__k| div![class: __k, aria-hidden: "true",
                span![class: "mr-1", __less],
                $crate::kit::chart::HEAT_KEY_CELL.iter().map(|__c| span![class: *__c]).collect::<::std::vec::Vec<Node>>(),
                span![class: "ml-1", __more]
            ])
        ]
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start heatmap Heat; values: [$($v)*] $(, $($t)*)?) };
    ({$($v:tt)*} $(, $($t:tt)*)?) => { $crate::__go!(@start heatmap Heat; values: {$($v)*} $(, $($t)*)?) };
    (vec ! [$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start heatmap Heat; values: vec![$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start heatmap Heat; $($t)*) };
}
