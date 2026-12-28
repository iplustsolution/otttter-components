use crate::{Color, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SideKind {
    #[default]
    Row,
    Group,
    Line,
}

#[derive(Clone)]
pub struct SideAct {
    pub name: String,
    pub icon: Visual,
    pub href: Option<String>,
}

#[derive(Clone, Default)]
pub struct SideItem {
    pub kind: SideKind,
    pub id: String,
    pub label: String,
    pub href: Option<String>,
    pub icon: Option<Visual>,
    pub photo: Option<String>,
    pub avatar: bool,
    pub text: Option<String>,
    pub badge: Option<String>,
    pub keys: Option<String>,
    pub words: Option<String>,
    pub why: Option<String>,
    pub color: Option<Color>,
    pub dot: Option<Color>,
    pub meter: Option<f64>,
    pub pulse: bool,
    pub fresh: bool,
    pub external: bool,
    pub disabled: bool,
    pub locked: bool,
    pub active: bool,
    pub folds: bool,
    pub open: bool,
    pub limit: Option<usize>,
    pub acts: Vec<SideAct>,
    pub rows: Vec<SideItem>,
}

#[derive(Clone, Default)]
pub struct SideRows(pub Vec<SideItem>);

pub fn sideitem(label: impl Into<String>) -> SideItem {
    let label = label.into();
    SideItem { id: label.clone(), label, ..SideItem::default() }
}

pub fn sidegroup(title: impl Into<String>, rows: impl Into<SideRows>) -> SideItem {
    SideItem { kind: SideKind::Group, open: true, rows: rows.into().0, ..sideitem(title) }
}

pub fn sideline() -> SideItem {
    SideItem { kind: SideKind::Line, ..SideItem::default() }
}

impl SideItem {
    pub fn id(mut self, id: impl Into<String>) -> SideItem {
        self.id = id.into();
        self
    }
    pub fn href(mut self, address: impl Into<String>) -> SideItem {
        self.href = Some(address.into());
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> SideItem {
        self.icon = Some(icon.into());
        self
    }
    pub fn photo(mut self, address: impl Into<String>) -> SideItem {
        self.photo = Some(address.into());
        self
    }
    pub fn avatar(mut self) -> SideItem {
        self.avatar = true;
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> SideItem {
        self.text = Some(text.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> SideItem {
        self.badge = Some(text.to_string()).filter(|text| !text.is_empty());
        self
    }
    pub fn count(mut self, count: usize) -> SideItem {
        self.badge = match count {
            0 => None,
            1..=99 => Some(count.to_string()),
            _ => Some("99+".into()),
        };
        self
    }
    pub fn keys(mut self, keys: impl Into<String>) -> SideItem {
        self.keys = Some(keys.into());
        self
    }
    pub fn words(mut self, words: impl Into<String>) -> SideItem {
        self.words = Some(words.into());
        self
    }
    pub fn color(mut self, color: impl Into<Color>) -> SideItem {
        self.color = Some(color.into());
        self
    }
    pub fn dot(mut self, color: impl Into<Color>) -> SideItem {
        self.dot = Some(color.into());
        self
    }
    pub fn pulse(mut self) -> SideItem {
        self.pulse = true;
        self
    }
    pub fn meter(mut self, share: f64) -> SideItem {
        self.meter = Some(if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 });
        self
    }
    pub fn fresh(mut self) -> SideItem {
        self.fresh = true;
        self
    }
    pub fn external(mut self) -> SideItem {
        self.external = true;
        self
    }
    pub fn disabled(mut self, off: bool) -> SideItem {
        self.disabled = off;
        self
    }
    pub fn locked(mut self, why: impl Into<String>) -> SideItem {
        self.locked = true;
        self.why = Some(why.into());
        self
    }
    pub fn active(mut self) -> SideItem {
        self.active = true;
        self
    }
    pub fn open(mut self) -> SideItem {
        self.open = true;
        self
    }
    pub fn collapsible(mut self) -> SideItem {
        self.folds = true;
        self
    }
    pub fn closed(mut self) -> SideItem {
        self.folds = true;
        self.open = false;
        self
    }
    pub fn limit(mut self, most: usize) -> SideItem {
        self.limit = Some(most.max(1));
        self
    }
    pub fn action(mut self, icon: impl Into<Visual>, name: impl Into<String>) -> SideItem {
        self.acts.push(SideAct { name: name.into(), icon: icon.into(), href: None });
        self
    }
    pub fn action_link(mut self, icon: impl Into<Visual>, name: impl Into<String>, address: impl Into<String>) -> SideItem {
        self.acts.push(SideAct { name: name.into(), icon: icon.into(), href: Some(address.into()) });
        self
    }
    pub fn rows(mut self, rows: impl Into<SideRows>) -> SideItem {
        self.rows = rows.into().0;
        self
    }

    pub fn off(&self) -> bool {
        self.disabled || self.locked
    }
}

impl From<&str> for SideItem {
    fn from(label: &str) -> SideItem {
        if label.trim() == "-" {
            sideline()
        } else {
            sideitem(label)
        }
    }
}

impl From<String> for SideItem {
    fn from(label: String) -> SideItem {
        SideItem::from(label.as_str())
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for SideItem {
    fn from((label, address): (A, B)) -> SideItem {
        sideitem(label).href(address)
    }
}

impl<R: Into<SideItem>, const N: usize> From<[R; N]> for SideRows {
    fn from(rows: [R; N]) -> SideRows {
        SideRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<SideItem>> From<Vec<R>> for SideRows {
    fn from(rows: Vec<R>) -> SideRows {
        SideRows(rows.into_iter().map(Into::into).collect())
    }
}
