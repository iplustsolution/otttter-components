use std::rc::Rc;

use crate::kit::prose::link::safe;
use crate::{Strs, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CmdField {
    pub name: String,
    pub options: Vec<String>,
}

#[derive(Clone, Default)]
pub struct CmdRow {
    pub name: String,
    pub id: Option<String>,
    pub icon: Option<Visual>,
    pub text: Option<String>,
    pub group: Option<String>,
    pub keys: Option<String>,
    pub badge: Option<String>,
    pub value: Option<String>,
    pub face: Option<(String, Option<String>)>,
    pub picture: Option<String>,
    pub sign: Option<String>,
    pub color: Option<String>,
    pub to: Option<String>,
    pub off: Option<String>,
    pub on: Option<bool>,
    pub sure: Option<String>,
    pub mode: Option<String>,
    pub about: Option<String>,
    pub cover: Option<String>,
    pub also: Vec<String>,
    pub facts: Vec<(String, String)>,
    pub fields: Vec<CmdField>,
    pub rows: Vec<CmdRow>,
    pub acts: Vec<CmdRow>,
    pub danger: bool,
    pub stay: bool,
    pub pin: bool,
    pub global: bool,
    pub refused: bool,
    pub run: Option<Rc<dyn Fn()>>,
}

pub fn cmdrow(name: impl Into<String>) -> CmdRow {
    CmdRow { name: name.into(), ..CmdRow::default() }
}

fn picture(address: &str) -> Option<String> {
    safe(address).filter(|url| !url.is_empty())
}

fn shade(color: &str) -> Option<String> {
    let bare = color.trim();
    let digits = bare.strip_prefix('#')?;
    (matches!(digits.len(), 3 | 4 | 6 | 8) && digits.chars().all(|c| c.is_ascii_hexdigit())).then(|| bare.to_string())
}

impl CmdRow {
    pub fn id(self, id: impl Into<String>) -> CmdRow {
        CmdRow { id: Some(id.into()), ..self }
    }

    pub fn icon(self, icon: impl Into<Visual>) -> CmdRow {
        CmdRow { icon: Some(icon.into()), ..self }
    }

    pub fn text(self, text: impl Into<String>) -> CmdRow {
        CmdRow { text: Some(text.into()), ..self }
    }

    pub fn group(self, group: impl Into<String>) -> CmdRow {
        CmdRow { group: Some(group.into()), ..self }
    }

    pub fn keys(self, keys: impl Into<String>) -> CmdRow {
        CmdRow { keys: Some(keys.into()), ..self }
    }

    pub fn badge(self, badge: impl Into<String>) -> CmdRow {
        CmdRow { badge: Some(badge.into()), ..self }
    }

    pub fn value(self, value: impl Into<String>) -> CmdRow {
        CmdRow { value: Some(value.into()), ..self }
    }

    pub fn avatar(self, name: impl Into<String>) -> CmdRow {
        CmdRow { face: Some((name.into(), None)), ..self }
    }

    pub fn photo(mut self, address: impl AsRef<str>) -> CmdRow {
        let name = self.face.take().map_or_else(|| self.name.clone(), |(name, _)| name);
        self.face = Some((name, picture(address.as_ref())));
        self
    }

    pub fn picture(self, address: impl AsRef<str>) -> CmdRow {
        CmdRow { picture: picture(address.as_ref()), ..self }
    }

    pub fn sign(self, sign: impl Into<String>) -> CmdRow {
        CmdRow { sign: Some(sign.into()), ..self }
    }

    pub fn color(self, color: impl AsRef<str>) -> CmdRow {
        CmdRow { color: shade(color.as_ref()), ..self }
    }

    pub fn to(mut self, address: impl AsRef<str>) -> CmdRow {
        self.to = picture(address.as_ref());
        self.refused = self.to.is_none();
        self
    }

    pub fn off(self, why: impl Into<String>) -> CmdRow {
        CmdRow { off: Some(why.into()), ..self }
    }

    pub fn on(self, on: bool) -> CmdRow {
        CmdRow { on: Some(on), ..self }
    }

    pub fn danger(self) -> CmdRow {
        CmdRow { danger: true, ..self }
    }

    pub fn confirm(self, question: impl Into<String>) -> CmdRow {
        CmdRow { danger: true, sure: Some(question.into()), ..self }
    }

    pub fn also(mut self, names: impl Into<Strs>) -> CmdRow {
        self.also.extend(names.into().0);
        self
    }

    pub fn mode(self, sign: impl Into<String>) -> CmdRow {
        CmdRow { mode: Some(sign.into()), ..self }
    }

    pub fn rows(self, rows: impl Into<CmdRows>) -> CmdRow {
        CmdRow { rows: rows.into().0, ..self }
    }

    pub fn acts(self, acts: impl Into<CmdRows>) -> CmdRow {
        CmdRow { acts: acts.into().0, ..self }
    }

    pub fn field(mut self, name: impl Into<String>) -> CmdRow {
        self.fields.push(CmdField { name: name.into(), options: Vec::new() });
        self
    }

    pub fn choose(mut self, name: impl Into<String>, options: impl Into<Strs>) -> CmdRow {
        self.fields.push(CmdField { name: name.into(), options: options.into().0 });
        self
    }

    pub fn about(self, about: impl Into<String>) -> CmdRow {
        CmdRow { about: Some(about.into()), ..self }
    }

    pub fn cover(self, address: impl AsRef<str>) -> CmdRow {
        CmdRow { cover: picture(address.as_ref()), ..self }
    }

    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> CmdRow {
        self.facts.push((name.into(), value.into()));
        self
    }

    pub fn stay(self) -> CmdRow {
        CmdRow { stay: true, ..self }
    }

    pub fn pin(self) -> CmdRow {
        CmdRow { pin: true, ..self }
    }

    pub fn global(self) -> CmdRow {
        CmdRow { global: true, ..self }
    }

    pub fn run(self, run: impl Fn() + 'static) -> CmdRow {
        CmdRow { run: Some(Rc::new(run)), ..self }
    }

    pub fn key(&self) -> &str {
        self.id.as_deref().unwrap_or(&self.name)
    }

    pub fn drawn(&self) -> bool {
        self.icon.is_some() || self.face.is_some() || self.picture.is_some() || self.color.is_some() || self.sign.is_some()
    }

    pub fn deeper(&self) -> bool {
        !self.fields.is_empty()
    }
}

impl From<&str> for CmdRow {
    fn from(name: &str) -> CmdRow {
        cmdrow(name)
    }
}

impl From<&&str> for CmdRow {
    fn from(name: &&str) -> CmdRow {
        cmdrow(*name)
    }
}

impl From<String> for CmdRow {
    fn from(name: String) -> CmdRow {
        cmdrow(name)
    }
}

impl From<&String> for CmdRow {
    fn from(name: &String) -> CmdRow {
        cmdrow(name.as_str())
    }
}

impl From<&CmdRow> for CmdRow {
    fn from(row: &CmdRow) -> CmdRow {
        row.clone()
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for CmdRow {
    fn from((name, text): (A, B)) -> CmdRow {
        cmdrow(name).text(text)
    }
}

impl<V: Into<Visual>, A: Into<String>, B: Into<String>> From<(V, A, B)> for CmdRow {
    fn from((icon, name, text): (V, A, B)) -> CmdRow {
        cmdrow(name).text(text).icon(icon)
    }
}

#[derive(Clone, Default)]
pub struct CmdRows(pub Vec<CmdRow>);

impl<P: Into<CmdRow>, const N: usize> From<[P; N]> for CmdRows {
    fn from(rows: [P; N]) -> CmdRows {
        CmdRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<CmdRow>> From<Vec<P>> for CmdRows {
    fn from(rows: Vec<P>) -> CmdRows {
        CmdRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<'a, P> From<&'a [P]> for CmdRows
where
    &'a P: Into<CmdRow>,
{
    fn from(rows: &'a [P]) -> CmdRows {
        CmdRows(rows.iter().map(Into::into).collect())
    }
}

impl<'a, P, const N: usize> From<&'a [P; N]> for CmdRows
where
    &'a P: Into<CmdRow>,
{
    fn from(rows: &'a [P; N]) -> CmdRows {
        CmdRows::from(rows.as_slice())
    }
}

impl<'a, P> From<&'a Vec<P>> for CmdRows
where
    &'a P: Into<CmdRow>,
{
    fn from(rows: &'a Vec<P>) -> CmdRows {
        CmdRows::from(rows.as_slice())
    }
}

impl From<&str> for CmdRows {
    fn from(name: &str) -> CmdRows {
        CmdRows(vec![cmdrow(name)])
    }
}

impl From<Strs> for CmdRows {
    fn from(names: Strs) -> CmdRows {
        CmdRows::from(names.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CmdRun {
    pub id: String,
    pub name: String,
    pub page: Vec<String>,
    pub values: Vec<String>,
    pub action: String,
    pub text: String,
}

pub fn ran<R>(tell: impl Fn(CmdRun) -> R + 'static) -> Rc<dyn Fn(CmdRun)> {
    Rc::new(move |run| {
        tell(run);
    })
}

pub fn told<R>(tell: impl Fn(String) -> R + 'static) -> Rc<dyn Fn(String)> {
    Rc::new(move |text| {
        tell(text);
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CmdModes(pub Vec<(String, String)>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for CmdModes {
    fn from(modes: [(A, B); N]) -> CmdModes {
        CmdModes(modes.into_iter().map(|(sign, name)| (sign.into(), name.into())).collect())
    }
}

impl<A: Into<String>, B: Into<String>> From<Vec<(A, B)>> for CmdModes {
    fn from(modes: Vec<(A, B)>) -> CmdModes {
        CmdModes(modes.into_iter().map(|(sign, name)| (sign.into(), name.into())).collect())
    }
}
