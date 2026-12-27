use std::rc::Rc;

use crate::{Color, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CtxKind {
    #[default]
    Row,
    Line,
    Title,
}

#[derive(Clone, Default)]
pub struct CtxItem {
    pub(super) kind: CtxKind,
    pub(super) label: String,
    pub(super) id: String,
    pub(super) icon: Option<Visual>,
    pub(super) hint: String,
    pub(super) keys: String,
    pub(super) badge: String,
    pub(super) image: String,
    pub(super) value: String,
    pub(super) href: String,
    pub(super) color: Option<Color>,
    pub(super) danger: bool,
    pub(super) off: Option<String>,
    pub(super) check: Option<bool>,
    pub(super) radio: bool,
    pub(super) under: Vec<CtxItem>,
    pub(super) only: Strs,
    pub(super) many: Option<bool>,
    pub(super) stay: bool,
    pub(super) sure: Option<String>,
    pub(super) loading: bool,
    pub(super) run: Option<Rc<dyn Fn()>>,
}

pub fn ctxitem(label: impl Into<String>) -> CtxItem {
    CtxItem { label: label.into(), ..CtxItem::default() }
}

pub fn ctxsep() -> CtxItem {
    CtxItem { kind: CtxKind::Line, ..CtxItem::default() }
}

pub fn ctxtitle(text: impl Into<String>) -> CtxItem {
    CtxItem { kind: CtxKind::Title, label: text.into(), ..CtxItem::default() }
}

impl CtxItem {
    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = keys.into();
        self
    }

    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = badge.to_string();
        self
    }

    pub fn image(mut self, address: impl Into<String>) -> Self {
        self.image = address.into();
        self
    }

    pub fn value(mut self, value: impl ToString) -> Self {
        self.value = value.to_string();
        self
    }

    pub fn href(mut self, address: impl Into<String>) -> Self {
        self.href = address.into();
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn off(mut self, why: impl Into<String>) -> Self {
        self.off = Some(why.into());
        self
    }

    pub fn off_if(self, off: bool, why: impl Into<String>) -> Self {
        if off {
            self.off(why)
        } else {
            self
        }
    }

    pub fn on(mut self, on: bool) -> Self {
        self.check = Some(on);
        self
    }

    pub fn radio(mut self, on: bool) -> Self {
        self.check = Some(on);
        self.radio = true;
        self
    }

    pub fn under(mut self, items: impl Into<CtxItems>) -> Self {
        self.under = items.into().0;
        self
    }

    pub fn only(mut self, kinds: impl Into<Strs>) -> Self {
        self.only = kinds.into();
        self
    }

    pub fn one(mut self) -> Self {
        self.many = Some(false);
        self
    }

    pub fn many(mut self) -> Self {
        self.many = Some(true);
        self
    }

    pub fn stay(mut self) -> Self {
        self.stay = true;
        self
    }

    pub fn sure(mut self, question: impl Into<String>) -> Self {
        self.sure = Some(question.into());
        self
    }

    pub fn loading(mut self, on: bool) -> Self {
        self.loading = on;
        self
    }

    pub fn run(mut self, run: impl Fn() + 'static) -> Self {
        self.run = Some(Rc::new(run));
        self
    }

    pub(super) fn name(&self) -> &str {
        if self.id.is_empty() {
            &self.label
        } else {
            &self.id
        }
    }

    pub(super) fn fits(&self, hit: &CtxHit) -> bool {
        let kinds = &self.only.0;
        let same = |kinds: &String| if kinds.trim().is_empty() { hit.kind.is_empty() } else { kinds.split_whitespace().any(|kind| kind == hit.kind) };
        (kinds.is_empty() || kinds.iter().any(same)) &&self.many.map_or(true, |many| many == (hit.ids.len() > 1))
    }
}

impl From<&str> for CtxItem {
    fn from(label: &str) -> CtxItem {
        if label == "-" {
            ctxsep()
        } else {
            ctxitem(label)
        }
    }
}

impl From<String> for CtxItem {
    fn from(label: String) -> CtxItem {
        CtxItem::from(label.as_str())
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for CtxItem {
    fn from((label, keys): (A, B)) -> CtxItem {
        ctxitem(label).keys(keys)
    }
}

#[derive(Clone, Default)]
pub struct CtxItems(pub Vec<CtxItem>);

impl<T: Into<CtxItem>> From<Vec<T>> for CtxItems {
    fn from(items: Vec<T>) -> CtxItems {
        CtxItems(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<CtxItem>, const N: usize> From<[T; N]> for CtxItems {
    fn from(items: [T; N]) -> CtxItems {
        CtxItems(items.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CtxHit {
    pub kind: String,
    pub id: String,
    pub label: String,
    pub text: String,
    pub image: String,
    pub ids: Vec<String>,
    pub x: f64,
    pub y: f64,
}

impl CtxHit {
    pub fn count(&self) -> usize {
        self.ids.len()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CtxPick {
    pub id: String,
    pub value: String,
    pub on: Option<bool>,
    pub hit: CtxHit,
}
