use std::fmt;

use super::super::{button, part, sign, Act, Ask, Deeds, Kid, Mind, Part, Press};
use super::{Deed, Mood, MAIN};
use crate::kit::cx;
use crate::kit::form::{Choice, POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::many_css::hue;
use crate::kit::picks::Picks;
use crate::kit::search::{parts, rank, Hit};
use crate::{icons, Choose, Color, Look, Radius, Strs, Visual};

const PANEL: &str = "ot-cp-panel w-60 origin-top-left overflow-hidden p-0 text-sm font-normal whitespace-normal cursor-default open:flex open:flex-col";
const SEGMENTS: [&str; 5] = ["h-6 text-xs", "h-7 text-xs", "h-8 text-sm", "h-10 text-sm", "h-12 text-base"];
const SHOWN: usize = 80;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clause {
    pub field: String,
    pub op: String,
    pub values: Vec<String>,
}

fn safe(text: &str) -> String {
    text.replace('%', "%25").replace(',', "%2C").replace(':', "%3A")
}

fn plain(text: &str) -> String {
    text.replace("%3A", ":").replace("%2C", ",").replace("%25", "%")
}

impl fmt::Display for Clause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let values: Vec<String> = self.values.iter().map(|value| safe(value)).collect();
        write!(f, "{}:{}:{}", safe(&self.field), safe(&self.op), values.join(","))
    }
}

pub fn clause(text: &str) -> Clause {
    let mut parts = text.splitn(3, ':');
    let (field, op) = (parts.next().map(plain).unwrap_or_default(), parts.next().map(plain).unwrap_or_default());
    let values = parts.next().unwrap_or_default().split(',').filter(|value| !value.is_empty()).map(plain).collect();
    Clause { field, op, values }
}

impl Clause {
    pub fn fits(&self, have: &str) -> bool {
        self.fits_any(&[have])
    }

    pub fn fits_any<S: AsRef<str>>(&self, have: &[S]) -> bool {
        if self.values.is_empty() && !matches!(self.op.as_str(), "yes" | "no") {
            return true;
        }
        let low: Vec<String> = have.iter().map(|one| one.as_ref().trim().to_lowercase()).collect();
        let any = |test: &dyn Fn(&str, &str) -> bool| self.values.iter().any(|want| low.iter().any(|one| test(one, &want.trim().to_lowercase())));
        let sized = |test: fn(std::cmp::Ordering) -> bool| {
            any(&|one, want| {
                let numbers = one.parse::<f64>().ok().zip(want.parse::<f64>().ok());
                numbers.map_or_else(|| Some(one.cmp(want)), |(one, want)| one.partial_cmp(&want)).is_some_and(test)
            })
        };
        let truth = low.iter().any(|one| matches!(one.as_str(), "yes" | "true" | "1" | "on"));
        match self.op.as_str() {
            "yes" => truth,
            "no" => !truth,
            "not" => !any(&|one, want| one == want),
            "has" => any(&|one, want| one.contains(want)),
            "lacks" => !any(&|one, want| one.contains(want)),
            "starts" => any(&|one, want| one.starts_with(want)),
            "over" | "after" => sized(|order| order == std::cmp::Ordering::Greater),
            "under" | "before" => sized(|order| order == std::cmp::Ordering::Less),
            "least" => sized(|order| order != std::cmp::Ordering::Less),
            "most" => sized(|order| order != std::cmp::Ordering::Greater),
            _ => any(&|one, want| one == want),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kind {
    #[default]
    Pick,
    Text,
    Number,
    Date,
    Flag,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    pub name: String,
    pub icon: Option<Visual>,
    pub options: Vec<Choice>,
    pub ops: Vec<String>,
    pub tones: Vec<String>,
    pub kind: Kind,
    pub many: Option<String>,
    pub one: bool,
}

pub fn filterby(name: impl Into<String>) -> Field {
    Field { name: name.into(), ..Field::default() }
}

impl Field {
    pub fn icon(self, icon: impl Into<Visual>) -> Field {
        Field { icon: Some(icon.into()), ..self }
    }

    pub fn options(self, options: impl Into<Picks>) -> Field {
        Field { options: options.into().0, ..self }
    }

    pub fn ops(self, ops: impl Into<Strs>) -> Field {
        Field { ops: ops.into().0, ..self }
    }

    pub fn tones(self, tones: impl Into<Strs>) -> Field {
        Field { tones: tones.into().0, ..self }
    }

    pub fn many(self, words: impl Into<String>) -> Field {
        Field { many: Some(words.into()), ..self }
    }

    pub fn one(self) -> Field {
        Field { one: true, ..self }
    }

    pub fn text(self) -> Field {
        Field { kind: Kind::Text, one: true, ..self }
    }

    pub fn number(self) -> Field {
        Field { kind: Kind::Number, one: true, ..self }
    }

    pub fn date(self) -> Field {
        Field { kind: Kind::Date, one: true, ..self }
    }

    pub fn flag(self) -> Field {
        Field { kind: Kind::Flag, one: true, ..self }
    }

    fn codes(&self) -> Vec<String> {
        if !self.ops.is_empty() {
            return self.ops.clone();
        }
        let usual: &[&str] = match self.kind {
            Kind::Pick => &["is", "not"],
            Kind::Text => &["has", "lacks", "starts", "is", "not"],
            Kind::Number => &["is", "not", "over", "least", "under", "most"],
            Kind::Date => &["after", "before", "is"],
            Kind::Flag => &["yes", "no"],
        };
        usual.iter().map(ToString::to_string).collect()
    }

    fn say(&self, op: &str, count: usize) -> String {
        let number = self.kind == Kind::Number;
        match op {
            "is" if number => "=",
            "not" if number => "≠",
            "over" => ">",
            "least" => "≥",
            "under" => "<",
            "most" => "≤",
            "is" if count > 1 => "is any of",
            "not" if count > 1 => "is none of",
            "is" => "is",
            "not" => "is not",
            "has" => "contains",
            "lacks" => "does not contain",
            "starts" => "starts with",
            "after" => "after",
            "before" => "before",
            "yes" => "is on",
            "no" => "is off",
            other => return other.replace('_', " "),
        }
        .into()
    }

    fn name_of(op: &str) -> Option<&'static str> {
        Some(match op {
            "is" => "equal to",
            "not" => "not equal to",
            "over" => "more than",
            "least" => "at least",
            "under" => "less than",
            "most" => "at most",
            _ => return None,
        })
    }

    fn tone(&self, value: &str) -> Option<&'static str> {
        self.tones.iter().find_map(|one| one.strip_prefix(value)?.strip_prefix(':')).and_then(Choose::<Color>::choose).map(hue)
    }

    pub fn hues(&self) -> Vec<&'static str> {
        self.tones.iter().filter_map(|one| one.rsplit_once(':')).filter_map(|(_, tone)| Choose::<Color>::choose(tone)).map(hue).collect()
    }

    fn face<N>(&self, value: &str) -> Option<Part<N>> {
        let tone = self.tone(value);
        let icon = self.options.iter().find(|one| one.value == value).and_then(|one| one.icon.clone());
        let face = match icon {
            Some(icon) => sign("ot-cp-face", icon),
            None => part("span", "ot-cp-face ot-cp-dot").set("aria-hidden", "true").add(Kid::Draw(tone.map(|_| "<svg viewBox=\"0 0 12 12\" aria-hidden=\"true\"><circle cx=\"6\" cy=\"6\" r=\"4\" fill=\"currentColor\"/></svg>".to_string())?)),
        };
        Some(face.put("data-hue", tone.map(Into::into)))
    }

    fn text_of(&self, value: &str) -> String {
        self.options.iter().find(|one| one.value == value).map_or_else(|| value.to_string(), |one| one.text.clone())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fields(pub Vec<Field>);

impl<const N: usize> From<[Field; N]> for Fields {
    fn from(fields: [Field; N]) -> Fields {
        Fields(fields.into())
    }
}

impl From<Vec<Field>> for Fields {
    fn from(fields: Vec<Field>) -> Fields {
        Fields(fields)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Field(usize),
    Value(usize, String),
    Both(usize, String),
    Op(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub go: Go,
    pub text: String,
    pub hint: Option<String>,
    pub on: Option<bool>,
    pub spots: Vec<usize>,
}

pub struct Board<'a> {
    pub fields: &'a [Field],
    pub id: &'a str,
    pub live: bool,
    pub hue: Option<&'static str>,
    pub empty: Option<&'a str>,
}

fn place(name: &str) -> (&str, usize) {
    let (kind, at) = name.split_at(name.find(|c: char| c.is_ascii_digit()).unwrap_or(name.len()));
    (kind, at.parse().unwrap_or_default())
}

fn found(text: &str, hint: Option<&String>, typed: &str) -> Option<(usize, Vec<usize>)> {
    if typed.is_empty() {
        return Some((0, Vec::new()));
    }
    rank(&Hit { value: text.into(), text: text.into(), note: hint.cloned(), ..Hit::default() }, typed)
}

impl Board<'_> {
    fn field_at(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|field| field.name == name)
    }

    fn target(&self, mood: &Mood, list: &[String]) -> (Option<usize>, Option<usize>) {
        let (kind, at) = place(&mood.at);
        let own = list.get(at).and_then(|text| self.field_at(&clause(text).field));
        match kind {
            "add" => (mood.field, mood.fresh.filter(|at| *at < list.len())),
            "f" => (mood.field, Some(at)),
            _ => (own, Some(at)),
        }
    }

    fn values(&self, at: usize, held: &[String], typed: &str) -> Vec<Row> {
        let field = &self.fields[at];
        let mut all: Vec<(usize, Row)> = field
            .options
            .iter()
            .filter_map(|one| {
                let (cost, spots) = found(&one.text, one.hint.as_ref(), typed)?;
                Some((cost, Row { go: Go::Value(at, one.value.clone()), text: one.text.clone(), hint: one.hint.clone(), on: Some(held.contains(&one.value)), spots }))
            })
            .collect();
        all.sort_by_key(|(cost, _)| *cost);
        let mut rows: Vec<Row> = all.into_iter().map(|(_, row)| row).take(SHOWN).collect();
        let free = match field.kind {
            Kind::Text => !typed.is_empty(),
            Kind::Number => typed.parse::<f64>().is_ok(),
            Kind::Date => crate::kit::picker::Date::parse(typed).is_some(),
            _ => false,
        };
        if free && !rows.iter().any(|row| row.text == typed) {
            rows.insert(0, Row { go: Go::Value(at, typed.into()), text: typed.into(), hint: Some("Use this".into()), on: None, spots: Vec::new() });
        }
        rows
    }

    pub fn rows(&self, mood: &Mood, list: &[String]) -> Vec<Row> {
        let (kind, at) = place(&mood.at);
        let typed = mood.typed.trim();
        let (field, target) = self.target(mood, list);
        let held = target.and_then(|at| list.get(at)).map(|text| clause(text)).unwrap_or_default();
        if kind == "o" {
            let Some(field) = field.map(|field| &self.fields[field]) else { return Vec::new() };
            let now = self.op(&held, field);
            let row = |op: String| {
                let text = field.say(&op, held.values.len());
                let hint = (field.kind == Kind::Number).then(|| Field::name_of(&op)).flatten().map(Into::into);
                found(&text, hint.as_ref(), typed).map(|(_, spots)| Row { on: Some(op == now), go: Go::Op(op), text, hint, spots })
            };
            return field.codes().into_iter().filter_map(row).collect();
        }
        if let Some(field) = field {
            return self.values(field, &held.values, typed);
        }
        let own = (kind == "f").then(|| clause(list.get(at).map_or("", String::as_str)).field);
        let mut rows: Vec<(usize, Row)> = Vec::new();
        for (at, field) in self.fields.iter().enumerate() {
            if let Some((cost, spots)) = found(&field.name, None, typed) {
                rows.push((cost, Row { go: Go::Field(at), text: field.name.clone(), hint: None, on: own.as_ref().map(|own| *own == field.name), spots }));
            }
            if typed.chars().count() > 1 && field.kind == Kind::Pick {
                rows.extend(field.options.iter().filter_map(|one| {
                    let (cost, spots) = found(&one.text, None, typed)?;
                    Some((cost + 1, Row { go: Go::Both(at, one.value.clone()), text: one.text.clone(), hint: Some(field.name.clone()), on: None, spots }))
                }));
            }
        }
        rows.sort_by_key(|(cost, _)| *cost);
        rows.into_iter().map(|(_, row)| row).take(SHOWN).collect()
    }

    fn op(&self, held: &Clause, field: &Field) -> String {
        if held.op.is_empty() { field.codes().into_iter().next().unwrap_or_default() } else { held.op.clone() }
    }

    fn leave(deeds: &mut Deeds<Vec<String>>) {
        deeds.later.push((40, Act::Chip(Deed::Leave)));
    }

    fn to(&self, mood: &mut Mood, field: Option<usize>, deeds: &mut Deeds<Vec<String>>) {
        mood.field = field;
        mood.typed.clear();
        mood.row = 0;
        deeds.focus = Some(format!("{}-find-{}", self.id, mood.at));
    }

    fn choose(&self, mind: &mut Mind, list: &[String], row: Row, deeds: &mut Deeds<Vec<String>>) -> Option<Vec<String>> {
        let mood = &mut mind.chip;
        let (kind, _) = place(&mood.at);
        let adds = kind == "add";
        let (_, target) = self.target(mood, list);
        let mut next = list.to_vec();
        let said;
        match row.go {
            Go::Op(op) => {
                let at = target.filter(|at| *at < next.len())?;
                said = self.fields.iter().find(|field| field.name == clause(&next[at]).field)?.say(&op, 1);
                next[at] = Clause { op, ..clause(&next[at]) }.to_string();
                Self::leave(deeds);
            }
            Go::Field(at) => {
                let field = &self.fields[at];
                said = field.name.clone();
                let fresh = Clause { field: field.name.clone(), op: self.op(&Clause::default(), field), values: Vec::new() }.to_string();
                let flag = field.kind == Kind::Flag;
                match target.filter(|at| !adds && *at < next.len()) {
                    Some(place) if clause(&next[place]).field != field.name => next[place] = fresh,
                    None if flag => next.push(fresh),
                    _ => {}
                }
                if flag {
                    Self::leave(deeds);
                } else {
                    self.to(mood, Some(at), deeds);
                }
            }
            Go::Both(at, value) => {
                let field = &self.fields[at];
                said = format!("{} {}", field.name, field.text_of(&value));
                next.push(Clause { field: field.name.clone(), op: self.op(&Clause::default(), field), values: vec![value] }.to_string());
                Self::leave(deeds);
            }
            Go::Value(at, value) => {
                let field = &self.fields[at];
                let mut held = target.and_then(|at| next.get(at)).map(|text| clause(text)).filter(|held| held.field == field.name)
                    .unwrap_or_else(|| Clause { field: field.name.clone(), op: self.op(&Clause::default(), field), values: Vec::new() });
                let had = held.values.iter().position(|one| *one == value);
                let text = field.text_of(&value);
                match (field.one, had) {
                    (true, _) => held.values = vec![value],
                    (false, Some(place)) => {
                        held.values.remove(place);
                    }
                    (false, None) => held.values.push(value),
                }
                said = format!("{text} {}", if !field.one && had.is_some() { "off" } else { "on" });
                match target {
                    Some(at) if at < next.len() => next[at] = held.to_string(),
                    _ => {
                        next.push(held.to_string());
                        mood.fresh = Some(next.len() - 1);
                    }
                }
                if field.one {
                    Self::leave(deeds);
                } else if !mood.typed.is_empty() {
                    mood.typed.clear();
                    mood.row = 0;
                }
            }
        }
        mind.said = said;
        (next != list).then_some(next)
    }

    pub fn act(&self, mind: &mut Mind, list: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) -> Option<Vec<String>> {
        match deed {
            Deed::Open(name) => {
                mind.live = true;
                let mood = &mut mind.chip;
                mood.at.clone_from(name);
                if !mood.drawn.contains(name) {
                    mood.drawn.push(name.clone());
                }
                mood.fresh = None;
                self.to(mood, None, deeds);
                mood.row = self.rows(mood, list).iter().position(|row| row.on == Some(true)).unwrap_or_default();
                None
            }
            Deed::Find => {
                mind.chip.typed.clone_from(&press.value);
                mind.chip.row = 0;
                None
            }
            Deed::Peek(at) => {
                mind.chip.row = *at;
                None
            }
            Deed::Back => {
                self.to(&mut mind.chip, None, deeds);
                None
            }
            Deed::Leave => {
                mind.chip.shut = true;
                deeds.later.push((60, Act::Chip(Deed::Shut)));
                deeds.focus = Some(format!("{}-{}", self.id, mind.chip.at));
                None
            }
            Deed::Shut => {
                mind.chip.shut = false;
                None
            }
            Deed::Choose(at) => {
                let row = self.rows(&mind.chip, list).into_iter().nth(*at)?;
                let next = self.choose(mind, list, row, deeds);
                if deeds.focus.is_none() {
                    deeds.focus = Some(format!("{}-find-{}", self.id, mind.chip.at));
                }
                next
            }
            Deed::Seek => {
                let rows = self.rows(&mind.chip, list);
                let last = rows.len().saturating_sub(1);
                let mood = &mut mind.chip;
                match press.key.as_str() {
                    "ArrowDown" => mood.row = if mood.row >= last { 0 } else { mood.row + 1 },
                    "ArrowUp" => mood.row = if mood.row == 0 { last } else { mood.row - 1 },
                    "Enter" => {
                        let at = mood.row;
                        return rows.into_iter().nth(at).and_then(|row| self.choose(mind, list, row, deeds));
                    }
                    "Backspace" if mood.typed.is_empty() && mood.field.is_some() => self.to(mood, None, deeds),
                    _ => {}
                }
                if matches!(press.key.as_str(), "ArrowDown" | "ArrowUp") && !rows.is_empty() {
                    deeds.ask = Some(Ask::See(format!("{}-row-{}", self.id, mood.row), format!("{}-find-{}", self.id, mood.at)));
                }
                None
            }
            _ => None,
        }
    }

    fn row<N>(&self, mood: &Mood, at: usize, row: &Row) -> Part<N> {
        let now = mood.row == at;
        let (field, value) = match &row.go {
            Go::Field(at) => (Some(&self.fields[*at]), None),
            Go::Value(at, value) | Go::Both(at, value) => (Some(&self.fields[*at]), Some(value)),
            Go::Op(_) => (None, None),
        };
        let many = field.is_some_and(|field| !field.one) && matches!(row.go, Go::Value(..));
        let mut line = part("div", "ot-cp-row").set("id", format!("{}-row-{at}", self.id)).set("role", "option").set("tabindex", "-1").set("aria-selected", (row.on == Some(true)).to_string())
            .when(now, "data-now", "true").on("click", Act::Chip(Deed::Choose(at)));
        if !now {
            line = line.on("pointermove", Act::Chip(Deed::Peek(at)));
        }
        if many {
            line = line.add(part("span", "ot-cp-box").set("aria-hidden", "true").add(Kid::Draw(super::CHECK.into())));
        }
        let face = match (field, value) {
            (Some(field), Some(value)) => field.face(value),
            (Some(field), None) => field.icon.clone().map(|icon| sign("ot-cp-face", icon)),
            _ => None,
        };
        let lit = |(lit, text): (bool, String)| part(if lit { "mark" } else { "span" }, "").say(text);
        let end = match (&row.go, many, row.on) {
            (Go::Field(_), _, None) => Some(sign("ot-cp-end", icons::chevron_right())),
            (_, false, Some(true)) => Some(sign("ot-cp-end", icons::check())),
            _ => None,
        };
        line.key(format!("{:?}", row.go)).all(face).add(part("span", "ot-cp-said").all(parts(&row.text, &row.spots).into_iter().map(lit))).all(row.hint.clone().map(|hint| part("span", "ot-cp-hint").say(hint))).all(end)
    }

    fn panel<N>(&self, mood: &Mood, list: &[String], name: &str) -> Part<N> {
        let here = mood.at == name;
        let class = crate::tw(&cx(&[POP_CARD, POP_SURFACE, POP_MOTION]), Some(PANEL));
        let (kind, at) = place(name);
        let title = match kind {
            "add" => "Add a filter".to_string(),
            "o" => "How to compare".into(),
            "f" => "Change the field".into(),
            _ => list.get(at).map(|text| clause(text).field).filter(|field| !field.is_empty()).unwrap_or_else(|| "Options".into()),
        };
        let mut panel = part("div", class).key(format!("panel {name}")).set("id", format!("{}-pop-{name}", self.id)).set("popover", if here && mood.shut { "manual" } else { "auto" }).set("role", "dialog").set("aria-label", title.clone());
        if !mood.drawn.iter().any(|drawn| drawn == name) || !here {
            return panel;
        }
        let rows = self.rows(mood, list);
        let step = mood.field.filter(|_| kind == "add" || kind == "f").map(|field| &self.fields[field]);
        let shown = step.or_else(|| self.target(mood, list).0.filter(|_| kind == "v").map(|field| &self.fields[field]));
        let hold = match shown.map(|field| field.kind) {
            Some(Kind::Text) => "Type a word…".to_string(),
            Some(Kind::Number) => "Type a number…".into(),
            Some(Kind::Date) => "2026-12-31".into(),
            _ if kind == "o" => "Compare…".into(),
            _ => match shown.map(|field| field.name.as_str()).filter(|name| !name.is_empty()) {
                Some(name) => format!("{name}…"),
                None if kind == "add" => "Filter by…".into(),
                None => "Find…".into(),
            },
        };
        let quiet = rows.len() < 7 && !matches!(shown.map(|field| field.kind), Some(Kind::Text | Kind::Number | Kind::Date)) && mood.typed.is_empty();
        let lines = format!("{}-list-{name}", self.id);
        let find = part("input", "ot-cp-find").set("id", format!("{}-find-{name}", self.id)).set("type", "text").set("form", "").set("role", "combobox").set("aria-expanded", "true")
            .set("aria-controls", lines.clone()).set("aria-autocomplete", "list").set("aria-label", title.clone()).set("autocomplete", "off").set("spellcheck", "false").set("placeholder", hold)
            .when(quiet, "inputmode", "none")
            .put("aria-activedescendant", (mood.row < rows.len()).then(|| format!("{}-row-{}", self.id, mood.row)))
            .set("value", mood.typed.clone()).on("input", Act::Chip(Deed::Find)).on("keydown", Act::Chip(Deed::Seek));
        let head = part("div", "ot-cp-head").all(step.map(|_| button("ot-cp-back", Act::Chip(Deed::Back)).key("back").set("aria-label", "Back to the fields").add(Kid::Draw(icons::chevron_left().to_string())))).add(find.key("find"));
        let none = rows.is_empty().then(|| {
            let text = match shown.map(|field| field.kind) {
                Some(Kind::Text | Kind::Number) => "Type and press Enter",
                Some(Kind::Date) => "Write a date like 2026-12-31",
                _ => "Nothing found",
            };
            part("div", "ot-cp-none").key("none").set("role", "option").set("aria-disabled", "true").set("aria-selected", "false").say(text)
        });
        let many = shown.is_some_and(|field| !field.one);
        panel = panel.add(head).add(part("div", "ot-cp-list").key(format!("list {:?}", mood.field)).set("id", lines).set("role", "listbox").set("aria-label", title).when(many, "aria-multiselectable", "true").all(rows.iter().enumerate().map(|(at, row)| self.row(mood, at, row))).all(none));
        panel
    }

    fn cell<N>(&self, mood: &Mood, list: &[String], name: &str, trigger: Part<N>) -> Part<N> {
        let trigger = trigger.set("id", format!("{}-{name}", self.id)).set("type", "button").when(!self.live, "disabled", "").set("popovertarget", format!("{}-pop-{name}", self.id)).set("aria-haspopup", "dialog").on("click", Act::Chip(Deed::Open(name.into()))).on("keydown", Act::Chip(Deed::Step(name.into())));
        part("span", "ot-cp-cell").key(name).add(trigger).add(self.panel(mood, list, name))
    }

    fn shown<N>(&self, field: &Field, held: &Clause) -> Vec<Part<N>> {
        let texts: Vec<String> = held.values.iter().map(|value| field.text_of(value)).collect();
        if texts.is_empty() {
            return vec![part("span", "ot-cp-hollow").say(self.empty.unwrap_or("choose…"))];
        }
        let faces: Vec<Part<N>> = held.values.iter().take(3).filter_map(|value| field.face(value)).collect();
        let words = if texts.len() > 2 { format!("{} {}", texts.len(), field.many.as_deref().unwrap_or("chosen")) } else { texts.join(", ") };
        let faces = (!faces.is_empty()).then(|| part("span", "ot-cp-faces").all(faces));
        faces.into_iter().chain([part("span", "truncate").key(words.clone()).say(words)]).collect()
    }

    pub fn clause<N>(&self, mind: &Mind, list: &[String], at: usize, look: &Look, cross: Option<Part<N>>) -> Part<N> {
        let mood = &mind.chip;
        let held = clause(&list[at]);
        let blank = Field { name: held.field.clone(), ..Field::default() };
        let field = self.field_at(&held.field).map_or(&blank, |at| &self.fields[at]);
        let op = self.op(&held, field);
        let said = field.say(&op, held.values.len());
        let class = crate::tw(&cx(&["ot-cp-clause inline-flex max-w-full min-w-0 select-none align-middle font-medium", look.pick(SEGMENTS), look.radius_or(Radius::Lg).class()]), look.class.as_deref());
        let segment = |kind: &str| part("button", format!("ot-cp-seg ot-cp-{kind}"));
        let texts: Vec<String> = held.values.iter().map(|value| field.text_of(value)).collect();
        let name: Vec<Part<N>> = field.icon.clone().map(|icon| sign("ot-cp-face", icon)).into_iter().chain([part("span", "truncate").say(field.name.clone())]).collect();
        let first = if self.fields.len() > 1 {
            self.cell(mood, list, &format!("f{at}"), segment("name").all(name))
        } else {
            part("span", "ot-cp-cell").key("name").add(part("span", "ot-cp-seg ot-cp-name").all(name))
        };
        let mut root = part("span", class).set("role", "group").set("aria-label", format!("{} {said} {}", field.name, texts.join(", "))).put("data-hue", self.hue.map(Into::into)).add(first);
        let middle = part("span", "truncate").say(said);
        root = root.add(if field.codes().len() > 1 {
            self.cell(mood, list, &format!("o{at}"), segment("op").add(middle))
        } else {
            part("span", "ot-cp-cell").key("op").add(part("span", "ot-cp-seg ot-cp-op").add(middle))
        });
        if field.kind != Kind::Flag {
            root = root.add(self.cell(mood, list, &format!("v{at}"), segment("value").all(self.shown(field, &held))));
        }
        root.all(cross.map(|mut cross| {
            cross.attrs.retain(|(name, _)| *name != "class");
            cross.set("class", "ot-cp-seg ot-cp-cut").key("cut")
        }))
    }

    pub fn single<N>(&self, mind: &Mind, list: &[String], class: String, title: Vec<Part<N>>, cross: Option<Part<N>>, lead: Option<Part<N>>) -> Part<N> {
        let field = &self.fields[0];
        let held = clause(&list[0]);
        let has_face = held.values.iter().any(|value| field.face::<N>(value).is_some());
        let named = !title.is_empty() && held.values.is_empty() && self.empty.is_none();
        let shown = if named { Vec::new() } else { self.shown(field, &held) };
        let inner = lead.filter(|_| !has_face).into_iter().chain(title).chain(shown).chain([sign("ot-cp-down inline-flex -mr-[0.25em] opacity-60", icons::chevron_down())]);
        match cross {
            None => self.cell(&mind.chip, list, "v0", part("button", class).all(inner)),
            Some(cross) => part("span", class).add(self.cell(&mind.chip, list, "v0", part("button", MAIN).all(inner))).add(cross),
        }
    }

    pub fn adder<N>(&self, mind: &Mind, list: &[String], class: String, text: Option<&str>) -> Part<N> {
        let trigger = part("button", class).add(sign("inline-flex", icons::list_filter())).all(text.map(|text| part("span", "").say(text))).when(text.is_none(), "aria-label", "Add a filter");
        self.cell(&mind.chip, list, "add", trigger)
    }
}
