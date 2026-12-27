use std::collections::HashMap;

use super::chart::{
    clean, csv_cell, esc, every, fold, limit_of, palette, pct, span_name, tip_side, trim, Column, Key, Label, Scale, Table, TipRow, Units, View, BAND, BASE_LINE, DOWN, GRID_LINE, HEIGHTS, KEY_DOT,
    KEY_LINE, LEGEND, PARTS, POINTS, REF_LINE, RING, SERIES_TEXT, SLOTS, TICK_TEXT, TIP, TIP_DOT, TIP_LINE, TIP_ROW, TIP_TOTAL, TIP_VALUE, TOGGLES, UP, VROW, XCELL, XROW,
};
use crate::kit::cx;
use crate::{Num, Nums, Sets, Strs};

fn units(prefix: &Option<String>, suffix: &Option<String>, format: &Option<String>, decimals: Option<Num>) -> Units {
    Units {
        prefix: prefix.clone().unwrap_or_default(),
        suffix: suffix.clone().unwrap_or_default(),
        format: format.clone().unwrap_or_default().to_ascii_lowercase(),
        decimals: decimals.map(|d| d.get().max(0.0) as usize),
    }
}

fn bounds(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    let (lo, hi) = values.filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    lo.is_finite().then_some((lo, hi))
}

fn axis(scale: &Scale, units: &Units, marks: &mut String, gutter: &mut Vec<Label>, grid: bool) {
    for tick in &scale.ticks {
        let y = scale.y(*tick);
        if !(-0.5..=100.5).contains(&y) {
            continue;
        }
        if grid {
            let class = if *tick == 0.0 { BASE_LINE } else { GRID_LINE };
            marks.push_str(&format!(r#"<line x1="0" x2="100%" y1="{0}%" y2="{0}%" class="{class}" stroke-width="1" shape-rendering="crispEdges"/>"#, pct(y)));
        }
        gutter.push(Label::new("100%", format!("{}%", pct(y)), units.short(*tick), TICK_TEXT).dx("-8").end().middle());
    }
}

fn root(look: &crate::Look) -> String {
    look.finish(&cx(&["block w-full min-w-0 [contain:inline-size]", &TOGGLES.join(" ")]))
}

fn export(name: &str, csv: String) -> (String, String) {
    let file = format!("{}.csv", name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>());
    (csv, file)
}

fn csv(head: &[String], rows: &[(String, Vec<String>)]) -> String {
    let mut out = head.iter().map(|h| csv_cell(h)).collect::<Vec<_>>().join(",");
    out.push('\n');
    for (name, cells) in rows {
        out.push_str(&csv_cell(name));
        for cell in cells {
            out.push(',');
            out.push_str(&csv_cell(cell));
        }
        out.push('\n');
    }
    out
}

props! {
    Scatter ["trend", "bare", "nolegend", "table", "export", "nogrid", "zero"] {
        x: Nums,
        y: Nums,
        sizes: Nums,
        groups: Strs,
        names: Strs,
        colors: Strs,
        prefix: String,
        suffix: String,
        format: String,
        decimals: Num,
        xprefix: String,
        xsuffix: String,
        xformat: String,
        min: Num,
        max: Num,
        xmin: Num,
        xmax: Num,
        ticks: Num,
        xref: Num,
        yref: Num,
        limit: Num,
        label: String,
        xtitle: String,
        ytitle: String,
        empty: String,
        plot_class: String,
        legend_class: String,
    }
}

pub struct Point {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub group: usize,
    pub name: String,
}

const SPOTS: usize = 2000;

pub fn spread_out(points: &[Point], limit: usize) -> Vec<bool> {
    if points.len() <= limit {
        return vec![true; points.len()];
    }
    let (xl, xh) = bounds(points.iter().map(|p| p.x)).unwrap_or((0.0, 1.0));
    let (yl, yh) = bounds(points.iter().map(|p| p.y)).unwrap_or((0.0, 1.0));
    let mut kept = vec![false; points.len()];
    let edges: [fn(&Point) -> f64; 5] = [|p| p.x, |p| -p.x, |p| p.y, |p| -p.y, |p| p.size];
    for far in edges {
        if let Some((at, _)) = points.iter().enumerate().max_by(|a, b| far(a.1).total_cmp(&far(b.1))) {
            kept[at] = true;
        }
    }
    let room = limit.saturating_sub(edges.len());
    let mut side = limit as f64;
    while side >= 1.0 {
        let place = |value: f64, low: f64, high: f64| if high > low { ((value - low) / (high - low) * side) as u32 } else { 0 };
        let mut cells: HashMap<(usize, u32, u32), usize> = HashMap::new();
        for (at, point) in points.iter().enumerate() {
            let best = cells.entry((point.group, place(point.x, xl, xh), place(point.y, yl, yh))).or_insert(at);
            if point.size > points[*best].size {
                *best = at;
            }
            if cells.len() > room {
                break;
            }
        }
        if cells.len() <= room {
            cells.into_values().for_each(|at| kept[at] = true);
            break;
        }
        side /= 1.25;
    }
    kept
}

impl<N> Scatter<N> {
    fn xunits(&self) -> Units {
        units(&self.xprefix, &self.xsuffix, &self.xformat, self.decimals)
    }

    fn yunits(&self) -> Units {
        units(&self.prefix, &self.suffix, &self.format, self.decimals)
    }

    pub fn groups(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for name in self.groups.iter().flat_map(Strs::iter) {
            if !out.contains(name) {
                out.push(name.clone());
            }
        }
        if out.len() > 8 {
            out.truncate(7);
            out.push("Other".into());
        }
        if out.is_empty() {
            out.push(self.label.clone().unwrap_or_else(|| "Points".into()));
        }
        out
    }

    pub fn points(&self) -> Vec<Point> {
        let xs = clean(self.x.as_ref());
        let ys = clean(self.y.as_ref());
        let sizes = clean(self.sizes.as_ref());
        let groups = self.groups();
        xs.iter()
            .zip(ys.iter())
            .enumerate()
            .filter(|(_, (x, y))| x.is_finite() && y.is_finite())
            .map(|(i, (x, y))| {
                let group = self.groups.as_ref().and_then(|g| g.get(i)).map_or(0, |name| groups.iter().position(|g| g == name).unwrap_or(groups.len() - 1));
                Point { x: *x, y: *y, size: sizes.get(i).copied().filter(|s| s.is_finite()).unwrap_or(0.0), group, name: self.names.as_ref().and_then(|n| n.get(i)).map_or_else(|| format!("#{}", i + 1), str::to_string) }
            })
            .collect()
    }

    pub fn summary(&self) -> String {
        let points = self.points();
        let label = self.label.clone().unwrap_or_else(|| "Scatter chart".into());
        if points.is_empty() {
            return format!("{label}: no data");
        }
        let (x, y) = (self.xunits(), self.yunits());
        let (xl, xh) = bounds(points.iter().map(|p| p.x)).unwrap_or((0.0, 0.0));
        let (yl, yh) = bounds(points.iter().map(|p| p.y)).unwrap_or((0.0, 0.0));
        format!("{label}: {} points, x from {} to {}, y from {} to {}", points.len(), x.full(xl), x.full(xh), y.full(yl), y.full(yh))
    }

    pub fn root_class(&self) -> String {
        root(&self.look)
    }

    pub fn view(&self, _uid: &str) -> View {
        let points = self.points();
        let kept = spread_out(&points, limit_of(self.limit, SPOTS));
        let groups = self.groups();
        let colors = palette(&self.look, self.colors.as_ref());
        let (xu, yu) = (self.xunits(), self.yunits());
        let bare = self.look.has("bare");
        let count = self.ticks.map_or(4, |t| (t.get().max(2.0) as usize) - 1);
        let zero = self.look.has("zero");
        let (mut yl, mut yh) = bounds(points.iter().map(|p| p.y).chain(self.yref.map(Num::get))).unwrap_or((0.0, 1.0));
        let (mut xl, mut xh) = bounds(points.iter().map(|p| p.x).chain(self.xref.map(Num::get))).unwrap_or((0.0, 1.0));
        let pad = |lo: f64, hi: f64| {
            let span = (hi - lo).abs().max(hi.abs() * 0.1).max(1e-9) * 0.04;
            (lo - span, hi + span)
        };
        (xl, xh) = pad(xl, xh);
        (yl, yh) = pad(yl, yh);
        if zero {
            (yl, yh, xl, xh) = (yl.min(0.0), yh.max(0.0), xl.min(0.0), xh.max(0.0));
        }
        let ys = Scale::new(yl, yh, count, self.min.map(Num::get), self.max.map(Num::get), false);
        let xs = Scale::new(xl, xh, count + 1, self.xmin.map(Num::get), self.xmax.map(Num::get), false);
        let px = |v: f64| 100.0 - xs.y(v);
        let mut marks = String::new();
        let mut gutter = Vec::new();
        let mut labels = Vec::new();
        if !bare {
            axis(&ys, &yu, &mut marks, &mut gutter, !self.look.has("nogrid"));
            for tick in &xs.ticks {
                let x = px(*tick);
                if !(-0.5..=100.5).contains(&x) {
                    continue;
                }
                if !self.look.has("nogrid") {
                    marks.push_str(&format!(r#"<line x1="{0}%" x2="{0}%" y1="0" y2="100%" class="{GRID_LINE}" stroke-width="1" shape-rendering="crispEdges"/>"#, pct(x)));
                }
                let label = Label::new(format!("{}%", pct(x)), "100%", xu.short(*tick), TICK_TEXT).dy("16");
                labels.push(if x > 97.0 { label.end() } else if x < 3.0 { label } else { label.center() });
            }
        }
        if let Some(v) = self.xref.map(Num::get) {
            marks.push_str(&format!(r#"<line x1="{0}%" x2="{0}%" y1="0" y2="100%" class="{REF_LINE}" stroke-width="1" stroke-dasharray="4 4"/>"#, pct(px(v))));
        }
        if let Some(v) = self.yref.map(Num::get) {
            marks.push_str(&format!(r#"<line x1="0" x2="100%" y1="{0}%" y2="{0}%" class="{REF_LINE}" stroke-width="1" stroke-dasharray="4 4"/>"#, pct(ys.y(v))));
        }
        let biggest = points.iter().map(|p| p.size).fold(0.0, f64::max);
        let bubble = biggest > 0.0;
        let xname = self.xtitle.clone().unwrap_or_else(|| "X".into());
        let yname = self.ytitle.clone().unwrap_or_else(|| "Y".into());
        for (g, name) in groups.iter().enumerate() {
            let color = colors[g % colors.len()];
            let slot = SLOTS[g];
            let mine: Vec<&Point> = points.iter().filter(|p| p.group == g).collect();
            marks.push_str(&format!(r#"<g class="{color} {slot}">"#));
            let mut order: Vec<&Point> = points.iter().zip(&kept).filter(|(p, kept)| **kept && p.group == g).map(|(p, _)| p).collect();
            order.sort_by(|a, b| b.size.total_cmp(&a.size));
            for p in order {
                let r = if bubble { 4.0 + 18.0 * (p.size.max(0.0) / biggest).sqrt() } else { 4.5 };
                let mut title = format!("{}\n{xname}: {}\n{yname}: {}", p.name, xu.full(p.x), yu.full(p.y));
                if groups.len() > 1 {
                    title = format!("{name} · {title}");
                }
                if bubble {
                    title.push_str(&format!("\nSize: {}", trim(format!("{:.2}", p.size))));
                }
                marks.push_str(&format!(
                    r#"<circle cx="{}%" cy="{}%" r="{r:.1}" fill="currentColor" fill-opacity="{}" class="{RING} transition-opacity hover:opacity-70" stroke-width="1.5"><title>{}</title></circle>"#,
                    pct(px(p.x)),
                    pct(ys.y(p.y)),
                    if bubble { "0.72" } else { "1" },
                    esc(&title)
                ));
            }
            marks.push_str("</g>");
            if self.look.has("trend") && mine.len() > 1 {
                let n = mine.len() as f64;
                let (mx, my) = (mine.iter().map(|p| p.x).sum::<f64>() / n, mine.iter().map(|p| p.y).sum::<f64>() / n);
                let (num, den) = mine.iter().fold((0.0, 0.0), |(a, b), p| (a + (p.x - mx) * (p.y - my), b + (p.x - mx).powi(2)));
                if den > 0.0 {
                    let slope = num / den;
                    let (a, b) = bounds(mine.iter().map(|p| p.x)).unwrap_or((mx, mx));
                    let at = |x: f64| my + slope * (x - mx);
                    marks.push_str(&format!(
                        r#"<line class="{color} {slot}" x1="{}%" x2="{}%" y1="{}%" y2="{}%" stroke="currentColor" stroke-width="1.5" stroke-dasharray="5 4"/>"#,
                        pct(px(a)),
                        pct(px(b)),
                        pct(ys.y(at(a))),
                        pct(ys.y(at(b)))
                    ));
                }
            }
        }
        let keys = if groups.len() > 1 && !self.look.has("nolegend") {
            groups.iter().enumerate().map(|(g, name)| Key { slot: SLOTS[g], swatch: cx(&[KEY_DOT, colors[g % colors.len()]]), name: name.clone() }).collect()
        } else {
            Vec::new()
        };
        let mut head = Vec::new();
        if groups.len() > 1 {
            head.push("Group".to_string());
        }
        head.extend([xname.clone(), yname.clone()]);
        if bubble {
            head.push("Size".into());
        }
        let rows: Vec<(String, Vec<String>)> = points
            .iter()
            .map(|p| {
                let mut cells = Vec::new();
                if groups.len() > 1 {
                    cells.push(groups[p.group].clone());
                }
                cells.extend([xu.full(p.x), yu.full(p.y)]);
                if bubble {
                    cells.push(trim(format!("{:.2}", p.size)));
                }
                (p.name.clone(), cells)
            })
            .collect();
        let empty = points.is_empty();
        let label = self.label.clone().unwrap_or_else(|| "Scatter".into());
        let mut all_head = vec!["Point".to_string()];
        all_head.extend(head.iter().cloned());
        let export = (self.look.has("export") && !empty).then(|| export(&label, csv(&all_head, &rows)));
        let rows = rows.into_iter().zip(kept).filter(|(_, kept)| *kept).map(|(row, _)| row).collect();
        View {
            side: super::chart::side(&gutter),
            keys,
            ytitle: self.ytitle.clone(),
            export,
            head: !bare,
            gutter,
            area: crate::tw(&cx(&["relative min-w-0 flex-1", self.look.pick(HEIGHTS)]), self.plot_class.as_deref()),
            empty: empty.then(|| self.empty.clone().unwrap_or_else(|| "No data yet".into())),
            paths: String::new(),
            under: String::new(),
            marks,
            labels,
            columns: Vec::new(),
            xrow: XROW.into(),
            xs: if bare { Vec::new() } else { vec![("h-4".into(), String::new())] },
            vrow: String::new(),
            shown: Vec::new(),
            xtitle: self.xtitle.clone(),
            table: Table { open: self.look.has("table") && !empty, corner: "Point".into(), head, rows },
            legend: crate::tw(LEGEND, self.legend_class.as_deref()),
        }
    }
}

#[macro_export]
macro_rules! scatter {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("scatter", &__uid);
        let __label = $p.summary();
        let __root = $p.root_class();
        let __view = $p.view(&__uid);
        figure![class: __root, id: __id, role: "figure", aria-label: __label, $($a)* $crate::__view!(__view)]
    }};
    ($($t:tt)*) => { $crate::__go!(@start scatter Scatter; $($t)*) };
}

props! {
    Candles ["bare", "table", "export", "nogrid"] {
        opens: Nums,
        highs: Nums,
        lows: Nums,
        closes: Nums,
        labels: Strs,
        average: Num,
        limit: Num,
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
        empty: String,
        plot_class: String,
        axis_class: String,
        tip_class: String,
        legend_class: String,
    }
}

pub struct Candle {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub label: String,
}

fn merged(candles: &[Candle], each: usize) -> Vec<Candle> {
    candles
        .chunks(each)
        .map(|part| {
            let (first, last) = (&part[0], &part[part.len() - 1]);
            let (low, high) = bounds(part.iter().flat_map(|c| [c.low, c.high])).unwrap_or((first.low, first.high));
            Candle { open: first.open, high, low, close: last.close, label: span_name(&first.label, &last.label) }
        })
        .collect()
}

impl<N> Candles<N> {
    fn units(&self) -> Units {
        units(&self.prefix, &self.suffix, &self.format, self.decimals)
    }

    pub fn candles(&self) -> Vec<Candle> {
        let (o, h, l, c) = (clean(self.opens.as_ref()), clean(self.highs.as_ref()), clean(self.lows.as_ref()), clean(self.closes.as_ref()));
        (0..c.len())
            .filter_map(|i| {
                let close = c[i];
                let open = o.get(i).copied().filter(|v| v.is_finite()).unwrap_or(close);
                if !close.is_finite() {
                    return None;
                }
                let high = h.get(i).copied().filter(|v| v.is_finite()).unwrap_or(open.max(close)).max(open.max(close));
                let low = l.get(i).copied().filter(|v| v.is_finite()).unwrap_or(open.min(close)).min(open.min(close));
                let label = self.labels.as_ref().and_then(|t| t.get(i)).map_or_else(|| (i + 1).to_string(), str::to_string);
                Some(Candle { open, high, low, close, label })
            })
            .collect()
    }

    pub fn averages(&self, candles: &[Candle]) -> Vec<f64> {
        let period = self.average.map_or(0, |a| a.get().max(0.0) as usize);
        if period < 2 {
            return Vec::new();
        }
        (0..candles.len()).map(|i| if i + 1 < period { f64::NAN } else { candles[i + 1 - period..=i].iter().map(|c| c.close).sum::<f64>() / period as f64 }).collect()
    }

    pub fn summary(&self) -> String {
        let candles = self.candles();
        let label = self.label.clone().unwrap_or_else(|| "Price chart".into());
        let (Some(first), Some(last)) = (candles.first(), candles.last()) else { return format!("{label}: no data") };
        let u = self.units();
        let (lo, hi) = bounds(candles.iter().flat_map(|c| [c.low, c.high])).unwrap_or((0.0, 0.0));
        format!("{label}: {} periods, opened {}, closed {}, low {}, high {}", candles.len(), u.full(first.open), u.full(last.close), u.full(lo), u.full(hi))
    }

    pub fn root_class(&self) -> String {
        root(&self.look)
    }

    pub fn view(&self, _uid: &str) -> View {
        let all = self.candles();
        let u = self.units();
        let each = all.len().div_ceil(limit_of(self.limit, POINTS)).max(1);
        let candles = merged(&all, each);
        let n = candles.len();
        let bare = self.look.has("bare");
        let avg: Vec<f64> = self.averages(&all).chunks(each).filter_map(|part| part.last().copied()).collect();
        let count = self.ticks.map_or(4, |t| (t.get().max(2.0) as usize) - 1);
        let (lo, hi) = bounds(candles.iter().flat_map(|c| [c.low, c.high])).unwrap_or((0.0, 1.0));
        let scale = Scale::new(lo, hi, count, self.min.map(Num::get), self.max.map(Num::get), false);
        let mut marks = String::new();
        let mut gutter = Vec::new();
        if !bare {
            axis(&scale, &u, &mut marks, &mut gutter, !self.look.has("nogrid"));
        }
        let slot = 100.0 / n.max(1) as f64;
        let body = slot * if n > 60 { 0.7 } else { 0.56 };
        for (i, c) in candles.iter().enumerate() {
            let x = (i as f64 + 0.5) * slot;
            let color = if c.close >= c.open { UP } else { DOWN };
            let (top, bottom) = (scale.y(c.open.max(c.close)), scale.y(c.open.min(c.close)));
            marks.push_str(&format!(
                r#"<g class="{color}"><line x1="{0}%" x2="{0}%" y1="{1}%" y2="{2}%" stroke="currentColor" stroke-width="1.25"/><rect x="{3}%" width="{4}%" y="{5}%" height="{6}%" rx="1" fill="currentColor"/></g>"#,
                pct(x),
                pct(scale.y(c.high)),
                pct(scale.y(c.low)),
                pct(x - body / 2.0),
                pct(body),
                pct(top),
                pct((bottom - top).max(0.35))
            ));
        }
        let ma_color = SERIES_TEXT[3];
        let mut paths = String::new();
        if !avg.is_empty() {
            let mut d = String::new();
            for (i, v) in avg.iter().enumerate().filter(|(_, v)| v.is_finite()) {
                d.push_str(&format!("{}{} {} ", if d.is_empty() { "M" } else { "L" }, i * 100 + 50, pct(scale.y(*v))));
            }
            if !d.is_empty() {
                paths = format!(
                    r#"<svg class="absolute inset-0 size-full overflow-visible" viewBox="0 0 {} 100" preserveAspectRatio="none" aria-hidden="true"><path class="{ma_color} cs-s0" d="{}" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" vector-effect="non-scaling-stroke"/></svg>"#,
                    n.max(1) * 100,
                    d.trim_end()
                );
            }
        }
        let period = self.average.map_or(0, |a| a.get() as usize);
        let ma_name = format!("{period}-period average");
        let columns = candles
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let change = c.close - c.open;
                let share = if c.open != 0.0 { format!(" ({}{}%)", if change >= 0.0 { "+" } else { "" }, trim(format!("{:.2}", change / c.open * 100.0))) } else { String::new() };
                let row = |name: &str, value: String| TipRow { class: TIP_ROW.into(), key: String::new(), name: name.into(), value_class: TIP_VALUE, value };
                let mut rows = vec![row("Open", u.full(c.open)), row("High", u.full(c.high)), row("Low", u.full(c.low)), row("Close", u.full(c.close))];
                if let Some(v) = avg.get(i).filter(|v| v.is_finite()) {
                    rows.push(TipRow { class: cx(&[TIP_ROW, "cs-s0"]), key: cx(&[TIP_LINE, ma_color]), name: ma_name.clone(), value_class: TIP_VALUE, value: u.full(*v) });
                }
                rows.push(TipRow {
                    class: TIP_TOTAL.into(),
                    key: cx(&[TIP_DOT, if change >= 0.0 { UP } else { DOWN }]),
                    name: "Change".into(),
                    value_class: TIP_VALUE,
                    value: format!("{}{}{share}", if change >= 0.0 { "+" } else { "" }, u.full(change)),
                });
                Column { guide: BAND, dots: String::new(), tip: crate::tw(&cx(&[TIP, tip_side(i, n)]), self.tip_class.as_deref()), title: c.label.clone(), rows }
            })
            .collect();
        let len = candles.iter().map(|c| c.label.chars().count()).max().unwrap_or(1);
        let xs = if self.labels.is_some() { candles.iter().enumerate().map(|(i, c)| (cx(&[XCELL, every(i, n, len), "justify-center"]), c.label.clone())).collect() } else { Vec::new() };
        let head: Vec<String> = ["Open", "High", "Low", "Close"].iter().map(|s| s.to_string()).collect();
        let rows_of = |candles: &[Candle]| -> Vec<(String, Vec<String>)> { candles.iter().map(|c| (c.label.clone(), vec![u.full(c.open), u.full(c.high), u.full(c.low), u.full(c.close)])).collect() };
        let label = self.label.clone().unwrap_or_else(|| "Prices".into());
        let empty = candles.is_empty();
        let mut all_head = vec![self.xtitle.clone().unwrap_or_else(|| "Period".into())];
        all_head.extend(head.iter().cloned());
        View {
            side: super::chart::side(&gutter),
            keys: if avg.is_empty() { Vec::new() } else { vec![Key { slot: "cs-s0", swatch: cx(&[KEY_LINE, ma_color]), name: ma_name }] },
            ytitle: self.ytitle.clone(),
            export: (self.look.has("export") && !empty).then(|| export(&label, csv(&all_head, &rows_of(&all)))),
            head: !bare,
            gutter,
            area: crate::tw(&cx(&["relative min-w-0 flex-1", self.look.pick(HEIGHTS)]), self.plot_class.as_deref()),
            empty: empty.then(|| self.empty.clone().unwrap_or_else(|| "No data yet".into())),
            paths,
            under: String::new(),
            marks,
            labels: Vec::new(),
            columns,
            xrow: crate::tw(XROW, self.axis_class.as_deref()),
            xs,
            vrow: VROW.into(),
            shown: Vec::new(),
            xtitle: self.xtitle.clone(),
            table: Table { open: self.look.has("table") && !empty, corner: self.xtitle.clone().unwrap_or_default(), head, rows: rows_of(&candles) },
            legend: crate::tw(LEGEND, self.legend_class.as_deref()),
        }
    }
}

#[macro_export]
macro_rules! candles {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("candles", &__uid);
        let __label = $p.summary();
        let __root = $p.root_class();
        let __view = $p.view(&__uid);
        figure![class: __root, id: __id, role: "figure", aria-label: __label, $($a)* $crate::__view!(__view)]
    }};
    ($($t:tt)*) => { $crate::__go!(@start candles Candles; $($t)*) };
}

props! {
    Radar ["bare", "nolegend", "table", "nodots"] {
        values: Nums,
        data: Sets,
        labels: Strs,
        names: Strs,
        colors: Strs,
        max: Num,
        ticks: Num,
        prefix: String,
        suffix: String,
        format: String,
        decimals: Num,
        label: String,
        plot_class: String,
        legend_class: String,
    }
}

const RADAR_TEXT: &str = "fill-stone-600 text-[11px] font-medium sm:text-xs dark:fill-stone-300";

impl<N> Radar<N> {
    fn units(&self) -> Units {
        units(&self.prefix, &self.suffix, &self.format, self.decimals)
    }

    pub fn series(&self) -> Vec<Vec<f64>> {
        let mut out: Vec<Vec<f64>> = self.data.as_ref().map(|d| d.0.clone()).unwrap_or_default();
        if out.is_empty() {
            out.push(clean(self.values.as_ref()));
        }
        out.retain(|s| !s.is_empty());
        out.truncate(8);
        out
    }

    fn name(&self, s: usize) -> String {
        self.names.as_ref().and_then(|n| n.get(s)).map_or_else(|| format!("Series {}", s + 1), str::to_string)
    }

    fn axes(&self, series: &[Vec<f64>]) -> Vec<String> {
        let m = self.labels.as_ref().map_or(0, Strs::len).max(series.iter().map(Vec::len).max().unwrap_or(0));
        (0..m).map(|i| self.labels.as_ref().and_then(|l| l.get(i)).map_or_else(|| format!("Axis {}", i + 1), str::to_string)).collect()
    }

    pub fn summary(&self) -> String {
        let series = self.series();
        let axes = self.axes(&series);
        let u = self.units();
        let label = self.label.clone().unwrap_or_else(|| "Radar chart".into());
        let parts: Vec<String> = series
            .iter()
            .enumerate()
            .map(|(s, v)| format!("{}: {}", self.name(s), axes.iter().enumerate().map(|(i, a)| format!("{a} {}", v.get(i).map_or("–".into(), |x| u.full(*x)))).collect::<Vec<_>>().join(", ")))
            .collect();
        format!("{label}. {}", parts.join("; "))
    }

    pub fn root_class(&self) -> String {
        root(&self.look)
    }

    pub fn view(&self, _uid: &str) -> View {
        let series = self.series();
        let axes = self.axes(&series);
        let m = axes.len().max(3);
        let u = self.units();
        let colors = palette(&self.look, self.colors.as_ref());
        let levels = self.ticks.map_or(4, |t| t.get().max(1.0) as usize);
        let top = bounds(series.iter().flatten().copied()).map_or(1.0, |(_, h)| h.max(0.0));
        let scale = Scale::new(0.0, top, levels, Some(0.0), self.max.map(Num::get), false);
        let high = scale.high.max(1e-9);
        let radius = 40.0;
        let at = |i: usize, r: f64| {
            let angle = -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::TAU / m as f64;
            (50.0 + r * angle.cos(), 50.0 + r * angle.sin())
        };
        let ring = |r: f64| (0..m).map(|i| at(i, r)).map(|(x, y)| format!("{},{}", pct(x), pct(y))).collect::<Vec<_>>().join(" ");
        let mut paths = String::new();
        let mut labels = Vec::new();
        let bare = self.look.has("bare");
        if !bare {
            for tick in scale.ticks.iter().filter(|t| **t > 0.0) {
                let r = tick / high * radius;
                paths.push_str(&format!(r#"<polygon points="{}" fill="none" class="{GRID_LINE}" stroke-width="1" vector-effect="non-scaling-stroke"/>"#, ring(r)));
                labels.push(Label::new("50%", format!("{}%", pct(50.0 - r)), u.short(*tick), TICK_TEXT).dx("4").dy("-3"));
            }
            for i in 0..m {
                let (x, y) = at(i, radius);
                paths.push_str(&format!(r#"<line x1="50" y1="50" x2="{}" y2="{}" class="{GRID_LINE}" stroke-width="1" vector-effect="non-scaling-stroke"/>"#, pct(x), pct(y)));
            }
            for (i, name) in axes.iter().enumerate().take(m) {
                let (x, y) = at(i, radius + 6.0);
                let dx = x - 50.0;
                let label = Label::new(format!("{}%", pct(x)), format!("{}%", pct(y)), name.clone(), RADAR_TEXT).middle();
                labels.push(if dx.abs() < 2.0 {
                    label.center()
                } else if dx < 0.0 {
                    label.end()
                } else {
                    label
                });
            }
        }
        let mut marks = String::new();
        for (s, values) in series.iter().enumerate() {
            let color = colors[s % colors.len()];
            let slot = SLOTS[s];
            let points: Vec<(f64, f64)> = (0..m).map(|i| at(i, values.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, high) / high * radius)).collect();
            let list = points.iter().map(|(x, y)| format!("{},{}", pct(*x), pct(*y))).collect::<Vec<_>>().join(" ");
            paths.push_str(&format!(
                r#"<polygon class="{color} {slot}" points="{list}" fill="currentColor" fill-opacity="{}" stroke="currentColor" stroke-width="2" stroke-linejoin="round" vector-effect="non-scaling-stroke"/>"#,
                if series.len() > 2 { "0.08" } else { "0.16" }
            ));
            if !self.look.has("nodots") {
                marks.push_str(&format!(r#"<g class="{color} {slot}">"#));
                for (i, (x, y)) in points.iter().enumerate() {
                    let title = esc(&format!("{} · {}: {}", self.name(s), axes.get(i).cloned().unwrap_or_default(), values.get(i).map_or("–".into(), |v| u.full(*v))));
                    marks.push_str(&format!(r#"<circle cx="{}%" cy="{}%" r="3.5" fill="currentColor" class="{RING}" stroke-width="1.5"><title>{title}</title></circle>"#, pct(*x), pct(*y)));
                }
                marks.push_str("</g>");
            }
        }
        let keys = if series.len() > 1 && !self.look.has("nolegend") {
            (0..series.len()).map(|s| Key { slot: SLOTS[s], swatch: cx(&[KEY_DOT, colors[s % colors.len()]]), name: self.name(s) }).collect()
        } else {
            Vec::new()
        };
        let head = (0..series.len()).map(|s| self.name(s)).collect();
        let rows = axes.iter().enumerate().map(|(i, a)| (a.clone(), series.iter().map(|v| v.get(i).map_or("–".into(), |x| u.full(*x))).collect())).collect();
        let empty = series.iter().all(|s| s.iter().all(|v| !v.is_finite()));
        View {
            side: "",
            keys,
            ytitle: None,
            export: None,
            head: false,
            gutter: Vec::new(),
            area: crate::tw("relative mx-auto my-6 aspect-square w-[72%] max-w-sm sm:w-[60%]", self.plot_class.as_deref()),
            empty: empty.then(|| "No data yet".into()),
            paths: format!(r#"<svg class="absolute inset-0 size-full overflow-visible" viewBox="0 0 100 100" aria-hidden="true">{paths}</svg>"#),
            under: String::new(),
            marks,
            labels,
            columns: Vec::new(),
            xrow: String::new(),
            xs: Vec::new(),
            vrow: String::new(),
            shown: Vec::new(),
            xtitle: None,
            table: Table { open: self.look.has("table") && !empty, corner: String::new(), head, rows },
            legend: crate::tw(LEGEND, self.legend_class.as_deref()),
        }
    }
}

#[macro_export]
macro_rules! radar {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("radar", &__uid);
        let __label = $p.summary();
        let __root = $p.root_class();
        let __view = $p.view(&__uid);
        figure![class: __root, id: __id, role: "figure", aria-label: __label, $($a)* $crate::__view!(__view)]
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start radar Radar; values: [$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start radar Radar; $($t)*) };
}

props! {
    Funnel ["bare"] {
        values: Nums,
        labels: Strs,
        prefix: String,
        suffix: String,
        format: String,
        decimals: Num,
        label: String,
        bar_class: String,
        name_class: String,
    }
}

pub struct Stage {
    pub name: String,
    pub value: String,
    pub share: String,
    pub svg: String,
    pub step: Option<String>,
}

pub struct Stages {
    pub root: String,
    pub name: String,
    pub track: String,
    pub stages: Vec<Stage>,
}

pub const STAGE_VALUE: &str = "text-right text-sm font-semibold tabular-nums text-stone-900 dark:text-white";
pub const STAGE_SHARE: &str = "block text-right text-xs font-normal text-stone-500 dark:text-stone-400";
pub const STAGE_STEP: &str = "col-start-2 col-end-3 -my-1 flex justify-center text-[11px] tabular-nums text-stone-500 dark:text-stone-400";

impl<N> Funnel<N> {
    fn units(&self) -> Units {
        units(&self.prefix, &self.suffix, &self.format, self.decimals)
    }

    fn name(&self, i: usize) -> String {
        self.labels.as_ref().and_then(|l| l.get(i)).map_or_else(|| format!("Stage {}", i + 1), str::to_string)
    }

    pub fn summary(&self) -> String {
        let values = clean(self.values.as_ref());
        let u = self.units();
        let label = self.label.clone().unwrap_or_else(|| "Funnel".into());
        let first = values.first().copied().unwrap_or(0.0);
        let parts: Vec<String> = values.iter().enumerate().map(|(i, v)| format!("{} {} ({})", self.name(i), u.full(*v), percent(*v, first))).collect();
        format!("{label}: {}", parts.join(", "))
    }

    pub fn stages(&self) -> Stages {
        let values = clean(self.values.as_ref());
        let u = self.units();
        let color = palette(&self.look, None)[0];
        let first = values.first().copied().filter(|v| *v > 0.0).unwrap_or(1.0);
        let top = values.iter().copied().fold(0.0, f64::max).max(1e-9);
        let stages = values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let w = (v.max(0.0) / top * 100.0).max(1.5);
                Stage {
                    name: self.name(i),
                    value: u.full(*v),
                    share: percent(*v, first),
                    svg: format!(r#"<svg class="block size-full {color}" aria-hidden="true"><rect x="{}%" width="{}%" y="0" height="100%" rx="6" fill="currentColor"/></svg>"#, pct((100.0 - w) / 2.0), pct(w)),
                    step: (i > 0).then(|| {
                        let prev = values[i - 1];
                        format!("↓ {} converted", percent(*v, prev))
                    }),
                }
            })
            .collect();
        Stages {
            root: self.look.finish("grid w-full min-w-0 grid-cols-[minmax(0,7rem)_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 sm:grid-cols-[minmax(0,10rem)_minmax(0,1fr)_auto] sm:gap-x-4"),
            name: crate::tw("col-start-1 truncate text-sm text-stone-700 dark:text-stone-300", self.name_class.as_deref()),
            track: crate::tw("h-9 min-w-0", self.bar_class.as_deref()),
            stages,
        }
    }
}

fn percent(value: f64, of: f64) -> String {
    if of <= 0.0 {
        return "–".into();
    }
    let p = value / of * 100.0;
    format!("{}%", trim(format!("{:.1}", p)))
}

#[macro_export]
macro_rules! funnel {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("funnel", &__uid);
        let __label = $p.summary();
        let $crate::kit::plot::Stages { root: __root, name: __name, track: __track, stages: __stages } = $p.stages();
        figure![class: __root, id: __id, role: "img", aria-label: __label, $($a)*
            __stages.into_iter().map(|__s| ::std::vec![
                __s.step.map(|__t| p![class: $crate::kit::plot::STAGE_STEP, aria-hidden: "true", __t]).unwrap_or_else(|| Node::Fragment(::std::vec::Vec::new())),
                span![class: __name.clone(), title: __s.name.clone(), __s.name],
                div![class: __track.clone(), markup(__s.svg)],
                span![class: $crate::kit::plot::STAGE_VALUE, __s.value, span![class: $crate::kit::plot::STAGE_SHARE, __s.share]],
            ]).flatten().collect::<::std::vec::Vec<Node>>()
        ]
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start funnel Funnel; values: [$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start funnel Funnel; $($t)*) };
}

props! {
    Treemap ["bare", "mono"] {
        values: Nums,
        labels: Strs,
        colors: Strs,
        prefix: String,
        suffix: String,
        format: String,
        decimals: Num,
        label: String,
        limit: Num,
        plot_class: String,
    }
}

const TILE_NAME: &str = "fill-white text-xs font-semibold";
const TILE_VALUE: &str = "fill-white/85 text-[11px] tabular-nums";

fn squarify(items: &[(usize, f64)], x: f64, y: f64, w: f64, h: f64, out: &mut Vec<(usize, f64, f64, f64, f64)>) {
    if items.is_empty() {
        return;
    }
    let total: f64 = items.iter().map(|(_, v)| v).sum();
    if items.len() == 1 || total <= 0.0 {
        let each = if total > 0.0 { 0.0 } else { 1.0 / items.len() as f64 };
        let mut at = 0.0;
        for (i, v) in items {
            let part = if total > 0.0 { v / total } else { each };
            if w >= h {
                out.push((*i, x + at * w, y, part * w, h));
            } else {
                out.push((*i, x, y + at * h, w, part * h));
            }
            at += part;
        }
        return;
    }
    let side = w.min(h);
    let area = w * h;
    let worst = |row: &[(usize, f64)]| {
        let sum: f64 = row.iter().map(|(_, v)| v / total * area).sum();
        let (lo, hi) = row.iter().map(|(_, v)| v / total * area).fold((f64::INFINITY, 0.0f64), |(a, b), s| (a.min(s), b.max(s)));
        (side * side * hi / (sum * sum)).max(sum * sum / (side * side * lo))
    };
    let mut take = 1;
    while take < items.len() && worst(&items[..take + 1]) <= worst(&items[..take]) {
        take += 1;
    }
    let row = &items[..take];
    let share: f64 = row.iter().map(|(_, v)| v).sum::<f64>() / total;
    let mut at = 0.0;
    let row_total: f64 = row.iter().map(|(_, v)| v).sum::<f64>().max(1e-12);
    if w >= h {
        let rw = w * share;
        for (i, v) in row {
            let part = v / row_total * h;
            out.push((*i, x, y + at, rw, part));
            at += part;
        }
        squarify(&items[take..], x + rw, y, w - rw, h, out);
    } else {
        let rh = h * share;
        for (i, v) in row {
            let part = v / row_total * w;
            out.push((*i, x + at, y, part, rh));
            at += part;
        }
        squarify(&items[take..], x, y + rh, w, h - rh, out);
    }
}

impl<N> Treemap<N> {
    pub fn fold(&mut self) {
        fold(&mut self.values, &mut self.labels, &mut self.colors, limit_of(self.limit, PARTS), "Item");
    }

    fn units(&self) -> Units {
        units(&self.prefix, &self.suffix, &self.format, self.decimals)
    }

    fn name(&self, i: usize) -> String {
        self.labels.as_ref().and_then(|l| l.get(i)).map_or_else(|| format!("Item {}", i + 1), str::to_string)
    }

    pub fn summary(&self) -> String {
        let values = clean(self.values.as_ref());
        let u = self.units();
        let total: f64 = values.iter().filter(|v| **v > 0.0).sum();
        let label = self.label.clone().unwrap_or_else(|| "Treemap".into());
        let parts: Vec<String> = values.iter().enumerate().map(|(i, v)| format!("{} {} ({})", self.name(i), u.full(*v), percent(*v, total))).collect();
        format!("{label}: {}", parts.join(", "))
    }

    pub fn root_class(&self) -> String {
        root(&self.look)
    }

    pub fn view(&self, uid: &str) -> View {
        let values = clean(self.values.as_ref());
        let u = self.units();
        let total: f64 = values.iter().filter(|v| v.is_finite() && **v > 0.0).sum();
        let mut items: Vec<(usize, f64)> = values.iter().copied().enumerate().filter(|(_, v)| v.is_finite() && *v > 0.0).collect();
        items.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut tiles = Vec::new();
        squarify(&items, 0.0, 0.0, 250.0, 100.0, &mut tiles);
        let colors = palette(&self.look, self.colors.as_ref());
        let mono = self.look.has("mono") || items.len() > 8;
        let mut marks = String::new();
        let mut labels = Vec::new();
        for (rank, (i, x, y, w, h)) in tiles.iter().enumerate() {
            let (x, w) = (x / 2.5, w / 2.5);
            let color = if mono { colors[0] } else { colors[rank % colors.len()] };
            let id = format!("tm-{uid}-{i}");
            let title = esc(&format!("{}: {} ({})", self.name(*i), u.full(values[*i]), percent(values[*i], total)));
            let opacity = if mono { trim(format!("{:.2}", 1.0 - 0.5 * rank as f64 / tiles.len().max(1) as f64)) } else { "1".into() };
            marks.push_str(&format!(
                r#"<clipPath id="{id}"><rect x="{0}%" y="{1}%" width="{2}%" height="{3}%"/></clipPath><g class="{color}"><rect x="{0}%" y="{1}%" width="{2}%" height="{3}%" rx="5" fill="currentColor" fill-opacity="{opacity}" class="{RING} transition-opacity hover:opacity-85" stroke-width="2"><title>{title}</title></rect></g>"#,
                pct(x),
                pct(*y),
                pct(w),
                pct(*h)
            ));
            if w > 6.0 && *h > 14.0 {
                labels.push(Label::new(format!("{}%", pct(x)), format!("{}%", pct(*y)), self.name(*i), cx(&[TILE_NAME, "pointer-events-none"])).dx("8").dy("18").clip(id.clone()));
                if *h > 26.0 {
                    labels.push(Label::new(format!("{}%", pct(x)), format!("{}%", pct(*y)), u.short(values[*i]), cx(&[TILE_VALUE, "pointer-events-none"])).dx("8").dy("33").clip(id));
                }
            }
        }
        let rows = items.iter().map(|(i, v)| (self.name(*i), vec![u.full(*v), percent(*v, total)])).collect();
        View {
            side: "",
            keys: Vec::new(),
            ytitle: None,
            export: None,
            head: false,
            gutter: Vec::new(),
            area: crate::tw(&cx(&["relative min-w-0 flex-1", self.look.pick(HEIGHTS)]), self.plot_class.as_deref()),
            empty: items.is_empty().then(|| "No data yet".into()),
            paths: String::new(),
            under: String::new(),
            marks,
            labels,
            columns: Vec::new(),
            xrow: String::new(),
            xs: Vec::new(),
            vrow: String::new(),
            shown: Vec::new(),
            xtitle: None,
            table: Table { open: false, corner: String::new(), head: vec!["Value".into(), "Share".into()], rows },
            legend: LEGEND.into(),
        }
    }
}

#[macro_export]
macro_rules! treemap {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("treemap", &__uid);
        $p.fold();
        let __label = $p.summary();
        let __root = $p.root_class();
        let __view = $p.view(&__uid);
        figure![class: __root, id: __id, role: "figure", aria-label: __label, $($a)* $crate::__view!(__view)]
    }};
    ([$($v:tt)*] $(, $($t:tt)*)?) => { $crate::__go!(@start treemap Treemap; values: [$($v)*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start treemap Treemap; $($t)*) };
}

props! {
    Bullet ["bare"] {
        value: Num,
        target: Num,
        ranges: Nums,
        max: Num,
        label: String,
        caption: String,
        prefix: String,
        suffix: String,
        format: String,
        decimals: Num,
        track_class: String,
    }
}

pub struct Meter {
    pub root: String,
    pub name: Option<String>,
    pub caption: Option<String>,
    pub value: String,
    pub track: String,
    pub svg: String,
    pub ticks: String,
    pub summary: String,
}

const BANDS: [&str; 4] = ["fill-stone-900/[0.13] dark:fill-white/[0.16]", "fill-stone-900/[0.08] dark:fill-white/[0.10]", "fill-stone-900/[0.045] dark:fill-white/[0.06]", "fill-stone-900/[0.025] dark:fill-white/[0.035]"];

impl<N> Bullet<N> {
    pub fn meter(&self) -> Meter {
        let u = units(&self.prefix, &self.suffix, &self.format, self.decimals);
        let value = self.value.map_or(0.0, Num::get);
        let target = self.target.map(Num::get);
        let mut ranges = clean(self.ranges.as_ref());
        ranges.retain(|v| v.is_finite() && *v > 0.0);
        ranges.sort_by(f64::total_cmp);
        let top = ranges.iter().copied().chain([value, target.unwrap_or(0.0)]).fold(0.0, f64::max);
        let scale = Scale::new(0.0, top.max(1e-9), 4, Some(0.0), self.max.map(Num::get), false);
        let x = |v: f64| v.clamp(0.0, scale.high) / scale.high.max(1e-9) * 100.0;
        let color = palette(&self.look, None)[0];
        let mut svg = String::from(r#"<svg class="absolute inset-0 size-full overflow-visible" aria-hidden="true">"#);
        let mut from = 0.0;
        let mut bands: Vec<f64> = ranges.clone();
        if bands.last().map_or(true, |v| *v < scale.high) {
            bands.push(scale.high);
        }
        for (k, upto) in bands.iter().enumerate() {
            svg.push_str(&format!(r#"<rect x="{}%" width="{}%" y="0" height="100%" class="{}"/>"#, pct(x(from)), pct((x(*upto) - x(from)).max(0.0)), BANDS[k.min(BANDS.len() - 1)]));
            from = *upto;
        }
        svg.push_str(&format!(r#"<rect x="0" width="{}%" y="30%" height="40%" rx="2" fill="currentColor" class="{color}"/>"#, pct(x(value))));
        if let Some(t) = target {
            svg.push_str(&format!(r#"<line x1="{0}%" x2="{0}%" y1="10%" y2="90%" class="stroke-stone-900 dark:stroke-white" stroke-width="2.5" stroke-linecap="round"/>"#, pct(x(t))));
        }
        svg.push_str("</svg>");
        let bare = self.look.has("bare");
        let even = scale.ticks.last().is_some_and(|t| (t - scale.high).abs() < 1e-9);
        let ticks: Vec<f64> = if even { scale.ticks.clone() } else { vec![0.0, scale.high] };
        let label = self.label.clone().unwrap_or_else(|| "Measure".into());
        let summary = match target {
            Some(t) => format!("{label}: {} of target {} ({})", u.full(value), u.full(t), percent(value, t)),
            None => format!("{label}: {}", u.full(value)),
        };
        Meter {
            root: self.look.finish("block w-full min-w-0"),
            name: self.label.clone(),
            caption: self.caption.clone().or_else(|| target.map(|t| format!("Target {}", u.full(t)))),
            value: u.full(value),
            track: crate::tw("relative h-6 w-full overflow-hidden rounded", self.track_class.as_deref()),
            svg,
            ticks: if bare { String::new() } else { ticks.iter().map(|t| u.short(*t)).collect::<Vec<_>>().join("\u{1f}") },
            summary,
        }
    }
}

#[macro_export]
macro_rules! bullet {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("bullet", &__uid);
        let $crate::kit::plot::Meter { root: __root, name: __name, caption: __caption, value: __value, track: __track, svg: __svg, ticks: __ticks, summary: __summary } = $p.meter();
        figure![class: __root, id: __id, role: "img", aria-label: __summary, $($a)*
            div![class: "mb-1.5 flex items-baseline justify-between gap-3",
                div![class: "min-w-0",
                    __name.map(|__n| p![class: "truncate text-sm font-medium text-stone-900 dark:text-white", __n]),
                    __caption.map(|__c| p![class: "truncate text-xs text-stone-500 dark:text-stone-400", __c]),
                ],
                span![class: "shrink-0 text-lg font-semibold tabular-nums tracking-tight text-stone-900 dark:text-white", __value],
            ],
            div![class: __track, markup(__svg)],
            (!__ticks.is_empty()).then(|| div![class: "mt-1 flex justify-between text-[10px] tabular-nums text-stone-500 dark:text-stone-400", aria-hidden: "true",
                __ticks.split('\u{1f}').map(|__t| span![__t.to_string()]).collect::<::std::vec::Vec<Node>>()]),
        ]
    }};
    ($($t:tt)*) => { $crate::__go!(@start bullet Bullet; $($t)*) };
}
