use crate::{Color, Strs, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrumbItem {
    pub label: String,
    pub id: Option<String>,
    pub href: Option<String>,
    pub icon: Option<Visual>,
    pub avatar: Option<String>,
    pub photo: Option<String>,
    pub dot: Option<Color>,
    pub badge: Option<String>,
    pub text: Option<String>,
    pub title: Option<String>,
    pub disabled: bool,
    pub on: bool,
    pub built: bool,
    pub menu: Vec<CrumbItem>,
}

pub fn crumb(label: impl ToString) -> CrumbItem {
    CrumbItem { label: label.to_string(), built: true, ..CrumbItem::default() }
}

impl CrumbItem {
    pub fn id(mut self, id: impl ToString) -> CrumbItem {
        self.id = Some(id.to_string());
        self
    }
    pub fn href(mut self, address: impl ToString) -> CrumbItem {
        self.href = Some(address.to_string());
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> CrumbItem {
        self.icon = Some(icon.into());
        self
    }
    pub fn avatar(mut self, name: impl ToString) -> CrumbItem {
        self.avatar = Some(name.to_string());
        self
    }
    pub fn photo(mut self, address: impl ToString) -> CrumbItem {
        self.photo = Some(address.to_string());
        self
    }
    pub fn dot(mut self, color: impl Into<Color>) -> CrumbItem {
        self.dot = Some(color.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> CrumbItem {
        self.badge = Some(text.to_string());
        self
    }
    pub fn text(mut self, text: impl ToString) -> CrumbItem {
        self.text = Some(text.to_string());
        self
    }
    pub fn title(mut self, text: impl ToString) -> CrumbItem {
        self.title = Some(text.to_string());
        self
    }
    pub fn disabled(mut self, off: bool) -> CrumbItem {
        self.disabled = off;
        self
    }
    pub fn on(mut self, on: bool) -> CrumbItem {
        self.on = on;
        self
    }
    pub fn menu(mut self, items: impl Into<CrumbSet>) -> CrumbItem {
        self.menu = items.into().0;
        self
    }

    pub fn named(&self) -> String {
        self.id.clone().unwrap_or_else(|| self.label.clone())
    }
}

impl<S: ToString> From<S> for CrumbItem {
    fn from(label: S) -> CrumbItem {
        CrumbItem { label: label.to_string(), ..CrumbItem::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrumbSet(pub Vec<CrumbItem>);

impl<R: Into<CrumbItem>, const N: usize> From<[R; N]> for CrumbSet {
    fn from(items: [R; N]) -> CrumbSet {
        CrumbSet(items.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<CrumbItem> + Clone, const N: usize> From<&[R; N]> for CrumbSet {
    fn from(items: &[R; N]) -> CrumbSet {
        CrumbSet(items.iter().cloned().map(Into::into).collect())
    }
}

impl<R: Into<CrumbItem>> From<Vec<R>> for CrumbSet {
    fn from(items: Vec<R>) -> CrumbSet {
        CrumbSet(items.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<CrumbItem> + Clone> From<&Vec<R>> for CrumbSet {
    fn from(items: &Vec<R>) -> CrumbSet {
        CrumbSet(items.iter().cloned().map(Into::into).collect())
    }
}

impl<R: Into<CrumbItem> + Clone> From<&[R]> for CrumbSet {
    fn from(items: &[R]) -> CrumbSet {
        CrumbSet(items.iter().cloned().map(Into::into).collect())
    }
}

impl From<&str> for CrumbSet {
    fn from(label: &str) -> CrumbSet {
        CrumbSet(vec![label.into()])
    }
}

impl From<String> for CrumbSet {
    fn from(label: String) -> CrumbSet {
        CrumbSet(vec![label.into()])
    }
}

impl From<Strs> for CrumbSet {
    fn from(labels: Strs) -> CrumbSet {
        labels.0.into()
    }
}
