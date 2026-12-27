use super::meter::Amount;
use super::plot::{Kind, Plot};
use super::{amount, css, Deed, Live, Seat, Stat};
use crate::kit::display::{panel_round, surface};
use crate::kit::entry::Tell;
use crate::kit::tick::{part, Act, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::cx;
use crate::{Color, Look, Maybe, Num, Nums, Radius, Strs, Visual};

#[derive(Clone)]
pub struct Metric(Box<Stat<()>>);

impl std::fmt::Debug for Metric {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Metric").field(&self.name()).finish()
    }
}

impl Clone for Stat<()> {
    fn clone(&self) -> Self {
        self.copy()
    }
}

pub fn metric(label: impl Into<String>) -> Metric {
    Metric(Box::new(Stat { label: Some(label.into()), ..Stat::default() }))
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl Maybe) -> Metric {
            self.0.$name = text.maybe();
            self
        }
    )*};
}

macro_rules! numbers {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, number: impl Into<Num>) -> Metric {
            self.0.$name = Some(number.into());
            self
        }
    )*};
}

macro_rules! series {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, values: impl Into<Nums>) -> Metric {
            self.0.$name = Some(values.into());
            self
        }
    )*};
}

macro_rules! words {
    ($($name:ident)*) => {$(
        pub fn $name(mut self) -> Metric {
            self.0.look.words.push(stringify!($name));
            self
        }
    )*};
}

impl Metric {
    texts!(value change hint href format currency locale prefix suffix unit previous tip badge updated compare_text target_text traffic insight error);
    numbers!(number decimals from delta good warn ring target progress goal pace battery rank score quota limit gauge min max);
    series!(line area bars steps dots winloss compare band);
    words!(up down level inverse live estimate stale marks both loading alert roll);

    pub fn labels(mut self, labels: impl Into<Strs>) -> Metric {
        self.0.labels = Some(labels.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Metric {
        self.0.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Metric {
        self.0.look.color = Some(color.into());
        self
    }

    pub fn money(self, code: &str) -> Metric {
        self.currency(code)
    }

    pub fn compact(self) -> Metric {
        self.format("compact")
    }

    pub fn percent(self) -> Metric {
        self.format("percent")
    }

    pub fn key(mut self, key: impl Into<String>) -> Metric {
        self.0.select = Some(key.into());
        self
    }

    pub fn name(&self) -> String {
        self.0.select.clone().or_else(|| self.0.label.clone()).unwrap_or_default()
    }

    pub fn stat(&self) -> &Stat<()> {
        &self.0
    }
}

impl From<&Metric> for Metric {
    fn from(one: &Metric) -> Metric {
        one.clone()
    }
}

impl<A: Into<String>, B: Into<Amount>> From<(A, B)> for Metric {
    fn from((label, value): (A, B)) -> Metric {
        let mut one = metric(label);
        (one.0.value, one.0.number) = amount(value.into());
        one
    }
}

impl<A: Into<String>, B: Into<Amount>, C: Into<Amount>> From<(A, B, C)> for Metric {
    fn from((label, value, change): (A, B, C)) -> Metric {
        let mut one = <Metric as From<(A, B)>>::from((label, value));
        (one.0.change, one.0.from) = amount(change.into());
        one
    }
}

impl<A: Into<String>, B: Into<Amount>, C: Into<Amount>, D: Into<Nums>> From<(A, B, C, D)> for Metric {
    fn from((label, value, change, values): (A, B, C, D)) -> Metric {
        <Metric as From<(A, B, C)>>::from((label, value, change)).area(values)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Metrics(pub Vec<Metric>);

impl<T: Into<Metric>, const N: usize> From<[T; N]> for Metrics {
    fn from(items: [T; N]) -> Metrics {
        Metrics(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Metric>> From<Vec<T>> for Metrics {
    fn from(items: Vec<T>) -> Metrics {
        Metrics(items.into_iter().map(Into::into).collect())
    }
}

impl<'a, T> From<&'a Vec<T>> for Metrics
where
    &'a T: Into<Metric>,
{
    fn from(items: &'a Vec<T>) -> Metrics {
        Metrics(items.iter().map(Into::into).collect())
    }
}

props! {
    StatSet ["row", "grid", "strip", "marquee", "bento", "tabs", "band", "table", "rise", "plain", "center", "count_up", "still"] {
        metrics: Metrics,
        label: String,
        columns: Num,
        value: String,
        format: String,
        currency: String,
        locale: String,
        labels: Strs,
        note: String,
        item_class: String,
        chart_class: String,
        change: Tell,
    }
}

const KINDS: [&str; 7] = ["grid", "strip", "marquee", "bento", "tabs", "band", "table"];

impl<N> StatSet<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn kind(&self) -> &'static str {
        KINDS.into_iter().find(|kind| self.has(kind)).unwrap_or("row")
    }

    pub fn first(&self) -> String {
        self.value.clone().or_else(|| self.metrics.as_ref().and_then(|all| all.0.first()).map(Metric::name)).unwrap_or_default()
    }

    fn all(&self) -> (Vec<Stat<()>>, usize) {
        let mut all = self.each();
        let long = all.iter().map(Stat::long).max().unwrap_or(0).clamp(5, 11);
        all.iter_mut().for_each(|stat| stat.fit = Some(long));
        (all, long)
    }

    fn each(&self) -> Vec<Stat<()>> {
        self.metrics.iter().flat_map(|all| all.0.iter()).map(|one| {
            let mut stat = one.stat().clone();
            stat.format = stat.format.or_else(|| self.format.clone());
            stat.currency = stat.currency.or_else(|| self.currency.clone());
            stat.locale = stat.locale.or_else(|| self.locale.clone());
            stat.labels = stat.labels.or_else(|| self.labels.clone());
            stat.look.size = self.look.size;
            stat.look.color = stat.look.color.or(self.look.color);
            for word in ["count_up", "still"] {
                if self.has(word) {
                    stat.look.words.push(word);
                }
            }
            stat
        }).collect()
    }

    fn panel(&self) -> String {
        if self.has("plain") { String::new() } else { cx(&[panel_round(self.look.radius_or(Radius::Lg)), &surface(&Look { color: None, ..self.look.clone() }).0]) }
    }

    fn root(&self, kind: &str, class: &str) -> Part<N> {
        let mut root = part("div", self.look.finish(&cx(&["ot-sa-set w-full min-w-0", super::MIXES, class])))
            .put("id", self.look.id.clone())
            .set("data-kind", kind)
            .set("data-size", self.look.size.name())
            .when(self.has("rise"), "data-rise", "")
            .when(self.has("center"), "data-center", "");
        root.main = true;
        root
    }

    fn name(&self) -> String {
        self.label.clone().unwrap_or_else(|| "Key numbers".into())
    }

    fn cell(&self, stat: Stat<()>, seat: Seat) -> Part<N> {
        let mut stat: Stat<N> = stat.copy();
        stat.look.class = self.item_class.clone();
        stat.seated(None, seat, false)
    }

    pub fn light(mut self) -> Part<N> {
        let kids = std::mem::take(&mut self.kids);
        let kind = self.kind();
        let (mut all, long) = self.all();
        let count = all.len();
        let columns = self.columns.map(|columns| columns.get().clamp(1.0, 8.0) as usize);
        let name = self.name();
        let list = |class: &str| part("ul", class).set("aria-label", name.clone()).set("data-count", count.min(12).to_string()).set("data-long", long.to_string()).put("data-columns", columns.map(|columns| columns.to_string()));
        let root = match kind {
            "table" => self.root(kind, &self.panel()).add(self.table(all)),
            "band" => {
                all.iter_mut().for_each(|stat| stat.look.words.push("center"));
                let cells = all.into_iter().map(|stat| part("li", "").add(self.cell(stat, Seat::Cell)));
                self.root(kind, "").add(list("ot-sa-list").all(cells))
            }
            "marquee" => {
                let run = |hidden: bool| {
                    let cells = all.iter().map(|stat| {
                        let mut stat = stat.clone();
                        stat.look.words.push("inline");
                        part("li", "").add(self.cell(stat, Seat::Cell))
                    });
                    list("ot-sa-run").when(hidden, "aria-hidden", "true").all(cells)
                };
                self.root(kind, &self.panel()).add(part("div", "ot-sa-belt").add(run(false)).add(run(true)))
            }
            "strip" | "grid" | "bento" => {
                let look = Look { size: self.look.size, variant: self.look.variant, radius: self.look.radius, ..Look::default() };
                let plain = self.has("plain");
                let cells = all.into_iter().enumerate().map(|(at, mut stat)| {
                    stat.look = Look { color: stat.look.color, words: stat.look.words.clone(), ..look.clone() };
                    if plain {
                        stat.look.words.push("plain");
                    }
                    if kind == "bento" && at == 0 {
                        stat.look.size = crate::Size::Lg;
                    }
                    part("li", "").add(self.cell(stat, Seat::Card))
                });
                let cells: Vec<Part<N>> = cells.collect();
                self.root(kind, "").add(list("ot-sa-list").when(kind == "strip", "tabindex", "0").all(cells))
            }
            _ => {
                let cells = all.into_iter().map(|stat| part("li", "").add(self.cell(stat, Seat::Cell)));
                let list = list("ot-sa-list").all(cells);
                self.root(kind, &self.panel()).add(part("div", "ot-sa-clip").add(list))
            }
        };
        let sheet = super::slim(&root, &[css::base(), css::plot(), css::meters(), css::layout(), css::set()].concat());
        root.all(kids.into_iter().map(crate::kit::tick::Kid::Own)).add(part("style", "").say(sheet))
    }

    fn table(&self, all: Vec<Stat<()>>) -> Part<N> {
        let charted = all.iter().any(|stat| stat.points().is_some());
        let changed = all.iter().any(|stat| stat.change.is_some() || stat.from.is_some() || stat.delta.is_some());
        let head = part("tr", "").add(part("th", "").set("scope", "col").say(self.note.clone().unwrap_or_else(|| "Metric".into())))
            .all(charted.then(|| part("th", "ot-sa-chart").set("scope", "col").say("Trend")))
            .add(part("th", "").set("scope", "col").say("Value"))
            .all(changed.then(|| part("th", "").set("scope", "col").say("Change")));
        let rows = all.into_iter().map(|stat| {
            let [name, chart, value, change] = stat.copy::<N>().pieces();
            part("tr", "").add(part("th", "").set("scope", "row").all(name)).all(charted.then(|| part("td", "ot-sa-chart").all(chart))).add(part("td", "").all(value)).all(changed.then(|| part("td", "").all(change)))
        });
        part("div", "ot-sa-sheet").set("tabindex", "0").set("role", "region").set("aria-label", self.name()).add(part("table", "").add(part("thead", "").add(head)).add(part("tbody", "").all(rows)))
    }
}

pub struct Kit {
    p: StatSet<()>,
    uid: String,
}

impl Kit {
    pub fn new<N>(p: StatSet<N>, uid: &str) -> (Kit, Slots<N>) {
        let StatSet { look, kids, metrics, label, columns, value, format, currency, locale, labels, note, item_class, chart_class, change } = p;
        let p = StatSet { look, kids: Vec::new(), metrics, label, columns, value, format, currency, locale, labels, note, item_class, chart_class, change };
        (Kit { p, uid: uid.into() }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn at(&self, value: &str) -> usize {
        self.p.metrics.as_ref().and_then(|all| all.0.iter().position(|one| one.name() == value)).unwrap_or(0)
    }

    fn choose(&self, mind: &mut Mind, deeds: &mut Deeds<String>, value: &str, at: usize) {
        mind.stat.at = None;
        let Some(name) = self.p.metrics.as_ref().and_then(|all| all.0.get(at)).map(Metric::name).filter(|name| name != value) else { return };
        if let Some(tell) = self.p.change.clone() {
            let name = name.clone();
            deeds.call(move || tell(name));
        }
        deeds.value = Some(name);
    }

    fn chart<N>(&self, mind: &Mind, stat: &Stat<()>, parts: usize) -> Option<Part<N>> {
        let values = stat.points()?;
        let kind = if stat.bars.is_some() { Kind::Bars } else if stat.steps.is_some() { Kind::Steps } else if stat.line.is_some() { Kind::Line } else { Kind::Area };
        let plot = Plot {
            kind,
            name: stat.label.clone().unwrap_or_default(),
            values: values.0.clone(),
            labels: stat.labels.clone().unwrap_or_default().0,
            compare: stat.compare.clone().unwrap_or_default().0,
            compare_name: stat.compare_text.clone().unwrap_or_default(),
            target: stat.target.map(Num::get).filter(|value| value.is_finite()),
            target_name: stat.target_text.clone().unwrap_or_default(),
            grid: true,
            parts,
            scrub: Some((self.uid.clone(), mind.stat.at)),
            format: stat.style(),
            ..Plot::default()
        };
        let class = crate::tw(&cx(&["ot-sa-plot ot-sa-large", stat.ink()]), self.p.chart_class.as_deref());
        let past = (!plot.compare.is_empty()).then(|| {
            let old = if plot.compare_name.is_empty() { "Before".to_string() } else { plot.compare_name.clone() };
            part("div", "ot-sa-past-key").add(part("i", stat.ink()).set("aria-hidden", "true")).add(part("span", "").say(plot.name.clone())).add(part("i", "ot-sa-dash").set("aria-hidden", "true")).add(part("span", "").say(old))
        });
        Some(part("div", "ot-sa-stage").all(past).add(plot.draw(&class)).all(plot.axis()))
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Stat(deed) = act else { return deeds };
        let all = self.p.metrics.as_ref().map_or(0, |all| all.0.len());
        let points = || self.p.metrics.as_ref().and_then(|all| all.0.get(self.at(value))).and_then(|one| one.stat().points()).map_or(0, Nums::len);
        match deed {
            Deed::Tab(at) => self.choose(mind, &mut deeds, value, *at),
            Deed::TabKey(at) if all > 0 => {
                let to = match press.key.as_str() {
                    "ArrowRight" | "ArrowDown" => (at + 1) % all,
                    "ArrowLeft" | "ArrowUp" => (at + all - 1) % all,
                    "Home" => 0,
                    "End" => all - 1,
                    _ => return deeds,
                };
                self.choose(mind, &mut deeds, value, to);
                deeds.focus = Some(format!("{}-tab{to}", self.uid));
            }
            Deed::At(at) if points() > 0 => mind.stat.at = Some((*at).min(points() - 1)),
            Deed::Slide if points() > 0 => {
                if let Some(at) = press.value.trim().parse::<f64>().ok().filter(|at| *at >= 0.0) {
                    mind.stat.at = Some((at.round() as usize).min(points() - 1));
                }
            }
            Deed::SlideKey if press.key == "Escape" => mind.stat.at = None,
            Deed::Leave => mind.stat.at = None,
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let now = self.at(value);
        let (all, long) = self.p.all();
        let parts = super::rich::parts(all.iter().filter_map(|stat| stat.points()));
        let count = all.len();
        let live = Live { uid: self.uid.clone(), parts, ..Live::default() };
        let mut chart = None;
        let tabs: Vec<Part<N>> = all.into_iter().enumerate().map(|(at, stat)| {
            let on = at == now;
            if on {
                chart = self.chart(mind, &stat, live.parts);
            }
            let mut cell: Stat<N> = stat.copy();
            cell.spanned();
            for values in [&mut cell.line, &mut cell.area, &mut cell.bars, &mut cell.steps] {
                *values = None;
            }
            cell.target = None;
            if on && mind.stat.at.is_some() {
                let mut shown = stat.clone();
                shown.steady();
                shown.scrubbed(mind.stat.at);
                (cell.number, cell.decimals, cell.value, cell.change, cell.delta, cell.from, cell.hint) = (shown.number, shown.decimals, None, None, None, shown.from, shown.hint);
            }
            cell.look.class = self.p.item_class.clone();
            let tab = cell.seated(None, Seat::Tab, false)
                .set("role", "tab")
                .set("id", format!("{}-tab{at}", self.uid))
                .set("aria-selected", on.to_string())
                .set("aria-controls", format!("{}-panel", self.uid))
                .set("tabindex", if on { "0" } else { "-1" })
                .on("click", Act::Stat(Deed::Tab(at)))
                .on("keydown", Act::Stat(Deed::TabKey(at)));
            let mut tab = super::phrased(tab);
            tab.main = false;
            tab
        }).collect();
        let row = part("div", "ot-sa-choice").set("role", "tablist").set("aria-label", self.p.name()).set("data-count", count.min(8).to_string()).set("data-long", long.to_string()).all(tabs);
        let panel = part("div", "ot-sa-panel").set("role", "tabpanel").set("id", format!("{}-panel", self.uid)).set("aria-labelledby", format!("{}-tab{now}", self.uid));
        let panel = if slots.kids.is_empty() { panel.all(chart) } else { panel.all(slots.kids.into_iter().map(crate::kit::tick::Kid::Own)) };
        let p: StatSet<N> = StatSet { look: self.p.look.clone(), ..StatSet::default() };
        p.root("tabs", &self.p.panel()).add(row).add(panel).add(part("style", "").say([css::base(), css::plot(), css::layout(), css::set(), css::rich()].concat()))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        None
    }

    fn save(&self, _: &Mind, value: &String) -> String {
        value.clone()
    }

    fn load(&self, _: &mut Mind, text: &str) -> String {
        text.into()
    }

    fn feels(&self) -> (bool, bool) {
        (false, false)
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stat_set {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__stat_set!(@weigh $o $p $a $b) };
    (@weigh [] $p:ident $a:tt []) => { $crate::__stat_node!($p.light(), <$crate::kit::stat::Calls as ::core::default::Default>::default(), $a) };
    (@weigh [] $p:ident $a:tt $b:tt) => { $crate::__stat_set!(@rich $p $a $b) };
    (@weigh [(tabs) $($r:tt)*] $p:ident $a:tt $b:tt) => { $crate::__stat_set!(@rich $p $a $b) };
    (@weigh [$k:tt $($r:tt)*] $($n:tt)*) => { $crate::__stat_set!(@weigh [$($r)*] $($n)*) };
    (@rich $p:ident $a:tt [$b:expr]) => {{
        let __bound: State<::std::string::String> = $b;
        $crate::__tick_run!($crate::kit::stat::set::Kit, $crate::kit::StatSet<Node>, $p, __bound, $a)
    }};
    (@rich $p:ident $a:tt []) => {{
        let __own: State<::std::string::String> = state($p.first());
        $crate::__tick_run!($crate::kit::stat::set::Kit, $crate::kit::StatSet<Node>, $p, __own, $a)
    }};
}
