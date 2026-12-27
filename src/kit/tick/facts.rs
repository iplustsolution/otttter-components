use super::facts_css as css;
use super::sect::Run;
use super::stat::figure;
use super::{part, Act, Kid, Part, Slots};
use crate::kit::data::{far, FACT_FAR};
use crate::kit::many::Listed;
use crate::kit::when::tongue;
use crate::kit::{cx, short_hash, BORDER, MUTED};
use crate::{Color, Look, Maybe, Num, Radius, Strs, Variant, Visual};
use std::rc::Rc;

pub mod item;
pub mod live;
pub mod value;
mod view;

pub use item::{term, FactRows, FactTerm};
pub use live::{Deed, Kit, Mood};

pub type FactTell = Rc<dyn Fn(String, String)>;
pub type FactCheck = Rc<dyn Fn(&str, &str) -> Option<String>>;
pub type FactSaver = Rc<dyn Fn(Vec<(String, String)>)>;
pub type FactHunt = Rc<dyn Fn(String)>;

pub fn hunts(hunt: impl Fn(String) + 'static) -> FactHunt {
    Rc::new(hunt)
}

pub fn tells(tell: impl Fn(String, String) + 'static) -> FactTell {
    Rc::new(tell)
}

pub fn checks<R: Maybe>(check: impl Fn(&str, &str) -> R + 'static) -> FactCheck {
    Rc::new(move |name, text| check(name, text).maybe())
}

pub fn saves(save: impl Fn(Vec<(String, String)>) + 'static) -> FactSaver {
    Rc::new(save)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FactNotes(pub Vec<(String, String)>);

impl<A: ToString, B: ToString> From<(A, B)> for FactNotes {
    fn from((name, text): (A, B)) -> FactNotes {
        FactNotes(vec![(name.to_string(), text.to_string())])
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for FactNotes {
    fn from(all: Vec<(A, B)>) -> FactNotes {
        FactNotes(all.into_iter().map(|(name, text)| (name.to_string(), text.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for FactNotes {
    fn from(all: [(A, B); N]) -> FactNotes {
        FactNotes(all.into_iter().map(|(name, text)| (name.to_string(), text.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Option<(A, B)>> for FactNotes {
    fn from(one: Option<(A, B)>) -> FactNotes {
        one.map(FactNotes::from).unwrap_or_default()
    }
}

pub struct FactSlots<N>(pub Vec<(String, N)>);

impl<N> Default for FactSlots<N> {
    fn default() -> Self {
        FactSlots(Vec::new())
    }
}

impl<N> FactSlots<N> {
    pub fn hold(&mut self, name: impl ToString, node: N) {
        self.0.push((name.to_string(), node));
    }
}

props! {
    Facts [
        "inline", "grid", "striped", "stacked", "leaders", "receipt", "invoice", "spec", "table", "cards", "chips", "summary", "sidebar", "compare", "diff", "hero", "audit",
        "dense", "end", "reverse", "bare", "fold", "roll", "flash", "smart", "filled", "differences", "copy_all", "print", "loading",
        "copy", "edit", "form", "undo", "search", "pin", "reorder", "haptic", "sound",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        rows: FactRows,
        title: String,
        text: String,
        level: Num,
        empty: String,
        page_size: Num,
        row_class: String,
        label_class: String,
        value_class: String,
        title_class: String,
        layout: String,
        icon: Visual,
        actions: N,
        footer: N,
        put: FactSlots<N>,
        foot: FactSlots<N>,
        columns: Strs,
        pick: String,
        labels: Num,
        label: String,
        none: String,
        more: Num,
        lang: String,
        today: String,
        currency: String,
        locale: String,
        total: String,
        barcode: String,
        loading: bool,
        error: String,
        saving: Strs,
        failed: FactNotes,
        remember: String,
        onretry: Run,
        onact: FactTell,
        onedit: FactTell,
        onsave: FactSaver,
        onorder: Listed,
        check: FactCheck,
        hunt: FactHunt,
    }
}

pub(super) const LAYOUTS: [&str; 17] =
    ["inline", "grid", "striped", "stacked", "leaders", "receipt", "invoice", "spec", "table", "cards", "chips", "summary", "sidebar", "compare", "diff", "hero", "audit"];
pub(super) const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const OLD: [&str; 4] = ["inline", "grid", "striped", "stacked"];

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Facts { look: $from.look, kids: Vec::new(), actions: None, footer: None, put: None, foot: None, $($field: $from.$field,)* }
    };
}

pub(super) struct Extra<N> {
    pub kids: Vec<N>,
    pub actions: Option<N>,
    pub footer: Option<N>,
    pub puts: Vec<Option<N>>,
    pub foot: Vec<N>,
}

impl<N> Facts<N> {
    fn feet(&mut self) -> Vec<N> {
        self.foot.take().unwrap_or_default().0.into_iter().map(|(_, node)| node).collect()
    }

    pub(super) fn split(mut self) -> (Facts<()>, Extra<N>) {
        let foot = self.feet();
        let kids = std::mem::take(&mut self.kids);
        let (actions, footer) = (self.actions.take(), self.footer.take());
        let mut rows = self.rows.take().unwrap_or_default();
        let mut puts = Vec::new();
        for (name, node) in self.put.take().unwrap_or_default().0 {
            let slot = Some(puts.len());
            match rows.0.iter_mut().find(|row| row.name == name) {
                Some(row) => row.slot = slot,
                None => rows.0.push(FactTerm { slot, ..term(name, "") }),
            }
            puts.push(Some(node));
        }
        self.rows = Some(rows);
        let bare = bare!(self: rows title text level empty page_size row_class label_class value_class title_class layout icon columns pick labels label none more lang today
            currency locale total barcode loading error saving failed remember onretry onact onedit onsave onorder check hunt);
        (bare, Extra { kids, actions, footer, puts, foot })
    }

    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub(super) fn wait(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn bordered(&self) -> bool {
        self.look.variant == Some(Variant::Outline)
    }

    fn list(&self) -> &[FactTerm] {
        self.rows.as_ref().map_or(&[], |rows| &rows.0)
    }

    pub(super) fn lay(&self) -> &'static str {
        let named = self.layout.as_deref().and_then(|name| LAYOUTS.into_iter().find(|known| *known == name.trim()));
        let old = if self.has("grid") { Some("grid") } else if self.has("inline") { Some("inline") } else { None };
        named.or(old).or_else(|| LAYOUTS.into_iter().find(|name| self.has(name))).unwrap_or(if self.columns.is_some() { "compare" } else { "list" })
    }

    pub fn is_plain(&self) -> bool {
        let look = &self.look;
        matches!(look.variant, None | Some(Variant::Outline))
            && look.color.map_or(true, |color| color == Color::Default)
            && look.words.iter().all(|word| OLD.contains(word))
            && [&self.title_class, &self.layout, &self.label, &self.none, &self.currency, &self.total, &self.barcode, &self.error].into_iter().all(Option::is_none)
            && self.icon.is_none()
            && self.actions.is_none()
            && self.footer.is_none()
            && self.put.is_none()
            && self.columns.is_none()
            && self.labels.is_none()
            && self.more.is_none()
            && self.loading.is_none()
            && self.onretry.is_none()
            && self.list().iter().all(FactTerm::is_plain)
    }

    pub fn count(&self) -> usize {
        self.list().len()
    }

    pub fn window(&mut self, from: usize, to: usize) {
        if let Some(rows) = &mut self.rows {
            rows.0.truncate(to);
            rows.0.drain(..from.min(rows.0.len()));
        }
    }

    pub fn needs_today(&self) -> bool {
        let edits = self.has("edit") || self.has("form") || self.onedit.is_some() || self.onsave.is_some();
        self.today.is_none() && self.list().iter().any(|row| row.has("ago") || (edits && row.sense == item::Sense::Date))
    }

    fn turns(&self, past: &[(String, String, u32)]) -> Vec<(String, String, u32)> {
        live::keyed(self.list().to_vec())
            .into_iter()
            .map(|(key, row)| {
                let text = row.cells.join("\u{1f}");
                let turn = past.iter().find(|(known, ..)| *known == key).map_or(0, |(_, old, turn)| if *old == text { *turn } else { turn.wrapping_add(1).max(1) });
                (key, text, turn)
            })
            .collect()
    }

    pub fn beat(&mut self, past: &[(String, String, u32)]) -> Vec<(String, String, u32)> {
        let now = self.turns(past);
        for (row, (_, _, beat)) in self.rows.iter_mut().flat_map(|rows| &mut rows.0).zip(&now) {
            row.beat = *beat;
        }
        now
    }

    pub fn age(&mut self, past: &[(String, String, u32)]) -> Vec<(String, String, u32)> {
        let now = self.turns(past);
        for (row, (key, _, turn)) in self.rows.iter_mut().flat_map(|rows| &mut rows.0).zip(&now) {
            row.turn = *turn;
            if *key != row.name {
                row.id = Some(key.clone());
            }
        }
        now
    }

    pub fn hunts(&self) -> bool {
        self.has("search")
    }

    pub fn sift(&mut self, find: &str, edits: &[(String, String)]) {
        let needle = find.trim().to_lowercase();
        if needle.is_empty() {
            return;
        }
        let mut rows = self.rows.take().unwrap_or_default();
        let smart = self.has("smart");
        rows.0.retain(|row| {
            let mut row = row.clone();
            if smart {
                row.learn();
            }
            let key = row.id.as_ref().unwrap_or(&row.name);
            let edit = edits.iter().find(|(known, _)| known == key).map(|(_, text)| text.as_str());
            let eye = self.eye();
            eye.hits(&row, &row.text(), &needle) || edit.is_some_and(|text| eye.hits(&row, text, &needle))
        });
        self.rows = Some(rows);
    }

    pub fn copies(&self) -> bool {
        ["copy", "copy_all"].into_iter().any(|word| self.has(word)) || self.list().iter().any(|row| row.has("copy"))
    }

    pub fn site(&self, place: &str) -> Option<String> {
        self.copies().then(|| match &self.look.id {
            Some(id) => format!("{id}-copy"),
            None => {
                let rows: Vec<String> = self.list().iter().map(|row| format!("{}\u{1f}{}", row.name, row.cells.join("\u{1f}"))).collect();
                format!("copy-{}", short_hash(&format!("{place}{}{}", self.title.as_deref().unwrap_or_default(), rows.join("\u{1e}"))))
            }
        })
    }

    fn eye(&self) -> value::Eye<'_> {
        value::Eye {
            tongue: tongue(self.lang.as_deref()),
            today: self.today.as_deref().and_then(crate::kit::picker::Date::parse),
            currency: self.currency.as_deref(),
            locale: self.locale.as_deref(),
            none: self.none.as_deref().unwrap_or("Not set"),
            roll: self.has("roll"),
            flat: false,
            lay: self.lay(),
            find: "",
        }
    }

    fn root_class(&self) -> String {
        self.look.finish("w-full min-w-0")
    }

    fn list_class(&self) -> String {
        let radius = self.look.radius_or(Radius::Xl).class();
        if self.has("grid") {
            "grid gap-3 sm:grid-cols-2 lg:grid-cols-3".into()
        } else if self.has("inline") {
            "flex flex-wrap gap-x-8 gap-y-4".into()
        } else if self.bordered() {
            cx(&["divide-y divide-stone-900/[0.07] overflow-hidden border bg-white dark:divide-white/[0.07] dark:bg-stone-900", BORDER, radius])
        } else if self.has("striped") {
            "grid".into()
        } else {
            "divide-y divide-stone-900/[0.07] dark:divide-white/[0.07]".into()
        }
    }

    fn row_classes(&self) -> String {
        let pad = self.look.pick(["py-2", "py-2.5", "py-3.5", "py-4", "py-5"]);
        let base = if self.has("grid") {
            cx(&["min-w-0 rounded-2xl border bg-white p-4 shadow-xs dark:bg-white/[0.03]", BORDER])
        } else if self.has("inline") {
            "min-w-0".into()
        } else {
            cx(&[
                if self.has("stacked") { "grid min-w-0 gap-1" } else { "flex min-w-0 flex-wrap gap-x-6 gap-y-1" },
                pad,
                if self.bordered() { "px-4 sm:px-5" } else { "" },
                if self.has("striped") { "rounded-lg px-4 odd:bg-stone-900/[0.03] dark:odd:bg-white/[0.03]" } else { "" },
            ])
        };
        let far = if self.has("inline") { "" } else { far(self.page_size, self.count(), FACT_FAR) };
        crate::tw(&cx(&[&base, far]), self.row_class.as_deref())
    }

    fn sided(&self) -> bool {
        !["grid", "inline", "stacked"].into_iter().any(|word| self.has(word))
    }

    fn label_classes(&self) -> String {
        let size = self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"]);
        let small = self.has("grid") || self.has("inline");
        let side = if self.sided() { "min-w-0 flex-[1_1_7rem] break-words" } else { "" };
        crate::tw(&cx(&["font-medium", MUTED, if small { "text-xs uppercase tracking-[0.1em]" } else { size }, side]), self.label_class.as_deref())
    }

    fn value_classes(&self) -> String {
        let size = self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"]);
        let big = if self.has("grid") {
            "mt-1.5 text-xl font-semibold tracking-tight"
        } else if self.has("inline") {
            "mt-1 text-sm font-semibold"
        } else {
            size
        };
        let side = if self.sided() { "flex-[2_1_14rem]" } else { "" };
        crate::tw(&cx(&["min-w-0 break-words text-stone-900 dark:text-stone-100", big, side]), self.value_class.as_deref())
    }

    fn plain(mut self) -> Part<N> {
        let foot = self.feet();
        let (row_class, label_class, value_class) = (self.row_classes(), self.label_classes(), self.value_classes());
        let rows = self.rows.take().unwrap_or_default().0;
        let kids = std::mem::take(&mut self.kids);
        let titled = self.title.take().map(|title| part(heading(self.level), "text-base font-semibold text-stone-900 dark:text-white").say(title));
        let text = self.text.take().map(|text| part("p", cx(&["mt-1 text-sm", MUTED])).say(text));
        let head = (titled.is_some() || text.is_some()).then(|| part("div", "mb-4").all(titled).all(text));
        let none = self.empty.take().filter(|_| rows.is_empty() && kids.is_empty()).map(|text| part("p", cx(&["text-sm", MUTED])).say(text));
        let list = none.is_none().then(|| part("dl", self.list_class())
            .all(rows.into_iter().map(|row| {
                let value = row.cells.into_iter().next().unwrap_or_default();
                part("div", row_class.clone()).add(part("dt", label_class.clone()).say(row.name)).add(part("dd", value_class.clone()).all(value::soft(&value)))
            }))
            .all(kids.into_iter().map(Kid::Own)));
        let mut root = part("div", self.root_class()).put("id", self.look.id.take()).all(head).all(none).all(list).all(foot.into_iter().map(Kid::Own));
        root.main = true;
        root
    }

    pub fn calls(&self) -> Calls {
        Calls { retry: self.onretry.clone(), act: self.onact.clone() }
    }
}

pub(super) fn heading(level: Option<Num>) -> &'static str {
    ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(crate::kit::text::level_of(level, 3)) - 1]
}

pub fn light<N>(p: Facts<N>, site: Option<&str>) -> Part<N> {
    if p.is_plain() {
        return p.plain();
    }
    let (p, extra) = p.split();
    view::dress(view::draw(&p, None, site, extra))
}

pub fn twin(site: &str, key: &str) -> (String, String) {
    let id = format!("{site}-{}", short_hash(key));
    let done = format!("{id}-done");
    (id, done)
}

pub(super) struct Packed {
    actions: bool,
    footer: bool,
    foot: usize,
}

impl Packed {
    pub fn pack<N>(extra: Extra<N>) -> (Packed, Slots<N>) {
        let packed = Packed { actions: extra.actions.is_some(), footer: extra.footer.is_some(), foot: extra.foot.len() };
        let mut kids = extra.foot;
        kids.extend(extra.kids);
        let panels = extra.actions.into_iter().chain(extra.footer).chain(extra.puts.into_iter().flatten()).collect();
        (packed, Slots { kids, reveal: None, panels })
    }

    pub fn open<N>(&self, slots: Slots<N>) -> Extra<N> {
        let mut panels = slots.panels.into_iter();
        let actions = if self.actions { panels.next() } else { None };
        let footer = if self.footer { panels.next() } else { None };
        let mut foot = slots.kids;
        let kids = foot.split_off(self.foot.min(foot.len()));
        Extra { kids, actions, footer, puts: panels.map(Some).collect(), foot }
    }
}

#[derive(Clone, Default)]
pub struct Calls {
    retry: Option<Run>,
    act: Option<FactTell>,
}

impl Calls {
    pub fn run(&self, act: &Act) -> Option<(String, String)> {
        let Act::Facts(deed) = act else { return None };
        match deed {
            Deed::Copy(key, text) => return Some((key.clone(), text.clone())),
            Deed::Reload => self.retry.iter().for_each(|retry| retry()),
            Deed::Ask(name, what) => self.act.iter().for_each(|tell| tell(name.clone(), what.clone())),
            _ => {}
        }
        None
    }
}

const DARK: &str = "[--dl-good:#34d399] [--dl-bad:#fca5a5] [--dl-warn:#fcd34d]";
const PALE: &str = "[--dl-good:#047857] [--dl-bad:#b91c1c] [--dl-warn:#b45309]";
const VARS: &str = "[--dl-p:#fff] [--dl-m:#1c1917] [--dl-good:#047857] [--dl-bad:#b91c1c] [--dl-warn:#b45309] dark:[--dl-p:#1c1917] dark:[--dl-m:#fafaf9] dark:[--dl-good:#34d399] dark:[--dl-bad:#fca5a5] dark:[--dl-warn:#fcd34d]";
const NIGHT: [(&str, &str); 2] = [("neon", "[--dl-p:#0c0a12] [--dl-m:#fafaf9]"), ("terminal", "[--dl-p:#07130c] [--dl-m:#d1fae5]")];
const DAY: [(&str, &str); 2] = [("metal", "[--dl-p:#e7e5e4] [--dl-m:#1c1917]"), ("paper", "[--dl-p:#fdfaf3] [--dl-m:#292524]")];

impl Facts<()> {
    pub(super) fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.has(name))
    }

    pub(super) fn paint(&self) -> Option<&'static str> {
        let framed = matches!(self.lay(), "summary" | "sidebar" | "invoice") && self.skin().is_none() && !self.has("bare");
        match self.look.variant {
            Some(Variant::Ghost | Variant::Link) => None,
            Some(_) if self.lay() == "receipt" => None,
            Some(variant) => Some(variant.name()),
            None => framed.then_some("outline"),
        }
    }

    pub(super) fn vars(&self) -> String {
        let of = |list: &[(&str, &'static str)]| self.skin().and_then(|skin| list.iter().find(|(name, _)| *name == skin)).map(|(_, vars)| *vars);
        if let Some(vars) = of(&NIGHT) {
            return cx(&[vars, DARK]);
        }
        if let Some(vars) = of(&DAY) {
            return cx(&[vars, PALE]);
        }
        if self.paint() == Some("solid") {
            return cx(&["[--dl-p:#1c1917] [--dl-m:#fff]", DARK]);
        }
        VARS.into()
    }

    pub(super) fn room(&self, rows: &[FactTerm]) -> u32 {
        let eye = self.eye();
        let tight = |text: &str| if text.chars().count() < 13 { item::span(text) } else { text.split([' ', '\n', '-']).map(item::span).fold(0.0, f64::max) };
        let body = || rows.iter().filter(|row| !row.has("total"));
        let cell = |row: &FactTerm, text: &str| match row.sense {
            item::Sense::Text if item::on(text).is_some() => 1.5,
            item::Sense::Status | item::Sense::Tags => tight(text) + 2.4,
            _ => tight(&eye.written(row, text)) * 1.08,
        };
        let names = self.columns.iter().flat_map(|all| all.iter());
        let across = body().map(|row| row.cells.len()).chain([names.clone().count()]).max().unwrap_or(1).max(1);
        let long = body().flat_map(|row| row.cells.iter().map(move |text| cell(row, text))).chain(names.map(|name| tight(name) * 0.9)).fold(0.0, f64::max);
        if across > 9 {
            return 34;
        }
        ((long + 0.7) * across as f64 + 2.5).ceil().clamp(10.0, 34.0) as u32
    }

    pub(super) fn terms(&self) -> Vec<FactTerm> {
        let mut rows: Vec<FactTerm> = self.list().to_vec();
        if self.has("smart") {
            rows.iter_mut().for_each(FactTerm::learn);
        }
        if let Some(name) = &self.total {
            let counted = || rows.iter().filter(|row| !row.has("total") && !row.has("muted") && row.amount().is_some());
            let sum: f64 = counted().filter_map(FactTerm::amount).sum();
            let code = self.currency.clone().or_else(|| counted().find_map(FactTerm::coin));
            let cents = match &code {
                Some(code) => figure::coin(code).map_or(2, |(_, cents)| cents),
                None => counted().map(|row| row.text().split_once('.').map_or(0, |(_, rest)| rest.trim().len())).max().unwrap_or(0).min(6),
            };
            let made = term(name, format!("{:.*}", cents, figure::round(sum, cents))).total();
            rows.push(match code {
                Some(code) => made.money(code),
                None => made,
            });
        }
        rows
    }

    pub(super) fn wide(&self, rows: &[FactTerm]) -> u32 {
        let most = self.labels.map(|labels| labels.get().clamp(3.0, 40.0) * 4.0);
        let need = |row: &FactTerm| item::span(&row.name) + if row.icon.is_some() { 1.7 } else { 0.0 } + if row.has("required") { 1.1 } else { 0.0 } + if row.tip.is_some() { 1.6 } else { 0.0 };
        let long = rows.iter().map(need).fold(0.0, f64::max);
        most.unwrap_or_else(|| (long * 4.0 + 1.0).ceil().clamp(20.0, 60.0)) as u32
    }

    pub(super) fn fit(&self, rows: &[FactTerm]) -> u32 {
        let word = |row: &FactTerm| match row.sense {
            item::Sense::Secret => 11.0,
            _ => row.cells.iter().flat_map(|cell| cell.split([' ', '\n', '-'])).map(item::span).fold(0.0, f64::max),
        };
        let tools = |row: &FactTerm| if row.has("copy") || self.has("copy") { 2.2 } else { 0.0 } + if self.has("pin") { 2.0 } else { 0.0 } + if self.has("reorder") { 2.0 } else { 0.0 };
        let long = rows.iter().map(|row| word(row) + tools(row)).fold(0.0, f64::max);
        let frame = if self.paint().is_some() || self.skin().is_some() { 2.6 } else { 0.0 };
        (f64::from(self.wide(rows)) / 4.0 + 2.0 + long + frame).ceil().clamp(21.0, 30.0) as u32
    }

    pub(super) fn size(look: &Look) -> &'static str {
        look.size.name()
    }
}

pub(super) fn sheet(found: &[String]) -> String {
    css::sheet(found)
}

#[macro_export]
macro_rules! facts {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_facts!([$($o)*] [$($b)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start facts Facts; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_facts {
    ([] [] $p:ident $a:tt) => { $crate::__facts_light!($p $a) };
    ([] $b:tt $p:ident $a:tt) => { $crate::__facts_rich!($b $p $a) };
    ([(flash) $($o:tt)*] $b:tt $p:ident $a:tt) => {{
        $crate::__facts_beat!($p);
        $crate::__weigh_facts!([$($o)*] $b $p $a)
    }};
    ([(copy) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([(edit) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([(form) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([(pin) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([(reorder) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([onedit $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([onsave $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!([$($o)*] $($n)*) };
    (@live [] $b:tt $p:ident $a:tt) => { $crate::__facts_rich!($b $p $a) };
    (@live [(flash) $($o:tt)*] $b:tt $p:ident $a:tt) => {{
        $crate::__facts_beat!($p);
        $crate::__weigh_facts!(@live [$($o)*] $b $p $a)
    }};
    (@live [$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_facts!(@live [$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __facts_beat {
    ($p:ident) => {
        let __past = keep(::std::vec::Vec::<(::std::string::String, ::std::string::String, u32)>::new());
        __past.set($p.beat(&__past.get()));
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __facts_hunt {
    ($p:ident $paged:ident $edits:expr) => {
        let __past = keep(::std::vec::Vec::<(::std::string::String, ::std::string::String, u32)>::new());
        __past.set($p.age(&__past.get()));
        if let ::core::option::Option::Some((_, _, __turned)) = $paged.as_ref().filter(|_| $p.hunts()) {
            let (__words, __turned) = (state(::std::string::String::new()), *__turned);
            $p.hunt = ::core::option::Option::Some($crate::kit::facts::hunts(move |__text| {
                __words.set(__text);
                __turned.set(1);
            }));
            $p.sift(&__words.get(), &$edits);
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __facts_ready {
    ($p:ident $(, $edits:expr)?) => {{
        if $p.needs_today() {
            $crate::__today!($p);
        }
        let __paged = $crate::kit::data::asked($p.page_size).map(|__size| (__size, uid(), state(1usize)));
        $($crate::__facts_hunt!($p __paged $edits);)?
        let __total = $p.count();
        let __sheet = $crate::kit::data::Sheet::new(__total, __paged.as_ref().map(|__paged| __paged.0), __paged.as_ref().map_or(1, |__paged| __paged.2.get()));
        if __paged.is_some() {
            $p.window(__sheet.from, __sheet.to);
            if __sheet.page != __sheet.pages {
                $p.kids.clear();
            }
        }
        if let ::core::option::Option::Some((_, __name, __now)) = __paged {
            let __id = $p.look.id.get_or_insert_with(|| ::std::format!("{__name}-facts")).clone();
            let mut __foot = $crate::kit::facts::FactSlots::default();
            if let ::core::option::Option::Some(__pages) = $crate::__foot!($p __sheet __now, "mt-3", __id, "Rows", "Detail pages") {
                __foot.hold("", __pages);
            }
            if let ::core::option::Option::Some(__sample) = $crate::__foot_sample!($p __sheet) {
                __foot.hold("", __sample);
            }
            $p.foot = ::core::option::Option::Some(__foot);
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __facts_light {
    ($p:ident [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &$crate::kit::facts::Calls, site: &::core::option::Option<::std::string::String>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let (__mine, __site) = (calls.clone(), site.clone().unwrap_or_default());
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| {
                    if let ::core::option::Option::Some((__key, __text)) = __mine.run(&__act) {
                        clipboard::write(&__text);
                        let (__press, __done) = $crate::kit::facts::twin(&__site, &__key);
                        page::focus(&__press);
                        page::focus(&__done);
                    }
                })) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, site, own),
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
        $crate::__facts_ready!($p);
        let (__calls, __site) = ($p.calls(), $p.site(::core::concat!(::core::line!(), ":", ::core::column!())));
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($crate::kit::facts::light($p, __site.as_deref()), &__calls, &__site, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __facts_rich {
    ([] $p:ident $a:tt) => {{
        let __own: State<::std::vec::Vec<(::std::string::String, ::std::string::String)>> = state(::std::vec::Vec::new());
        $crate::__facts_rich!([__own] $p $a)
    }};
    ([$b:expr] $p:ident [$($a:tt)*]) => {{
        let __bound: State<::std::vec::Vec<(::std::string::String, ::std::string::String)>> = $b;
        $crate::__facts_ready!($p, __bound.get());
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::facts::Kit, $crate::kit::Facts<Node>, $p, move || __bound.get(), move |__new| __bound.set(__new), __attrs, __chip_ask)
    }};
}
