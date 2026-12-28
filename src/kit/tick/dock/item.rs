use crate::kit::sect::{runner, Run};
use crate::{Color, Num, Visual};

#[derive(Clone, Default)]
pub struct TabItem {
    pub id: String,
    pub label: String,
    pub href: Option<String>,
    pub icon: Option<Visual>,
    pub on_icon: Option<Visual>,
    pub badge: Option<String>,
    pub dot: bool,
    pub says: Option<String>,
    pub hint: Option<String>,
    pub color: Option<Color>,
    pub avatar: Option<String>,
    pub photo: Option<String>,
    pub progress: Option<f64>,
    pub loading: bool,
    pub disabled: bool,
    pub why: Option<String>,
    pub active: bool,
    pub external: bool,
    pub hold: Vec<TabItem>,
    pub run: Option<Run>,
}

pub fn tabitem(label: impl Into<String>) -> TabItem {
    let label = label.into();
    TabItem { id: label.clone(), label, ..TabItem::default() }
}

impl TabItem {
    pub fn id(mut self, id: impl Into<String>) -> TabItem {
        self.id = id.into();
        self
    }
    pub fn href(mut self, address: impl Into<String>) -> TabItem {
        self.href = Some(address.into());
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> TabItem {
        self.icon = Some(icon.into());
        self
    }
    pub fn on_icon(mut self, icon: impl Into<Visual>) -> TabItem {
        self.on_icon = Some(icon.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> TabItem {
        self.badge = Some(text.to_string());
        self
    }
    pub fn dot(mut self, on: bool) -> TabItem {
        self.dot = on;
        self
    }
    pub fn says(mut self, words: impl Into<String>) -> TabItem {
        self.says = Some(words.into());
        self
    }
    pub fn hint(mut self, text: impl Into<String>) -> TabItem {
        self.hint = Some(text.into());
        self
    }
    pub fn color(mut self, color: impl Into<Color>) -> TabItem {
        self.color = Some(color.into());
        self
    }
    pub fn avatar(mut self, name: impl Into<String>) -> TabItem {
        self.avatar = Some(name.into());
        self
    }
    pub fn photo(mut self, address: impl Into<String>) -> TabItem {
        self.photo = Some(address.into());
        self
    }
    pub fn progress(mut self, percent: impl Into<Num>) -> TabItem {
        self.progress = Some(percent.into().get()).filter(|percent| percent.is_finite());
        self
    }
    pub fn loading(mut self, on: bool) -> TabItem {
        self.loading = on;
        self
    }
    pub fn disabled(mut self, off: bool) -> TabItem {
        self.disabled = off;
        self
    }
    pub fn why(mut self, reason: impl Into<String>) -> TabItem {
        self.why = Some(reason.into());
        self
    }
    pub fn active(mut self, on: bool) -> TabItem {
        self.active = on;
        self
    }
    pub fn external(mut self) -> TabItem {
        self.external = true;
        self
    }
    pub fn hold(mut self, rows: impl Into<TabItems>) -> TabItem {
        self.hold = rows.into().0;
        self
    }
    pub fn run(mut self, run: impl Fn() + 'static) -> TabItem {
        self.run = Some(runner(run));
        self
    }

    pub fn address(&self) -> Option<String> {
        self.href.as_deref().and_then(crate::kit::menu::address)
    }

    pub fn silent(&self) -> bool {
        self.disabled || self.loading || self.why.is_some() || (self.href.is_some() && self.address().is_none())
    }

    pub fn count(&self) -> Option<String> {
        let text = self.badge.as_deref().map(str::trim).filter(|text| !text.is_empty() && *text != "0")?;
        Some(if text.parse::<u64>().is_ok_and(|count| count > 99) { "99+".into() } else { text.into() })
    }

    pub fn told(&self, fresh: &str) -> Vec<String> {
        let news = self.says.clone().or_else(|| self.badge.clone().filter(|_| self.count().is_some())).or_else(|| self.dot.then(|| fresh.to_string()));
        news.into_iter().chain(self.progress.map(|percent| format!("{}%", percent.clamp(0.0, 100.0).round()))).chain(self.why.clone()).collect()
    }
}

impl From<&str> for TabItem {
    fn from(label: &str) -> TabItem {
        tabitem(label)
    }
}

impl From<String> for TabItem {
    fn from(label: String) -> TabItem {
        tabitem(label)
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for TabItem {
    fn from((label, href): (A, B)) -> TabItem {
        tabitem(label).href(href)
    }
}

impl<A: Into<String>, B: Into<String>, C: Into<Visual>> From<(A, B, C)> for TabItem {
    fn from((label, href, icon): (A, B, C)) -> TabItem {
        tabitem(label).href(href).icon(icon)
    }
}

#[derive(Clone, Default)]
pub struct TabItems(pub Vec<TabItem>);

impl<T: Into<TabItem>, const N: usize> From<[T; N]> for TabItems {
    fn from(items: [T; N]) -> TabItems {
        TabItems(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<TabItem>> From<Vec<T>> for TabItems {
    fn from(items: Vec<T>) -> TabItems {
        TabItems(items.into_iter().map(Into::into).collect())
    }
}

pub trait TabPick: Sized {
    fn place(&self, ids: &[String]) -> Option<usize>;
    fn pick(at: usize, id: &str) -> Self;
}

impl TabPick for usize {
    fn place(&self, _: &[String]) -> Option<usize> {
        Some(*self)
    }
    fn pick(at: usize, _: &str) -> usize {
        at
    }
}

impl TabPick for String {
    fn place(&self, ids: &[String]) -> Option<usize> {
        ids.iter().position(|id| id == self)
    }
    fn pick(_: usize, id: &str) -> String {
        id.into()
    }
}

impl<T: TabPick> TabPick for Option<T> {
    fn place(&self, ids: &[String]) -> Option<usize> {
        self.as_ref().and_then(|one| one.place(ids))
    }
    fn pick(at: usize, id: &str) -> Option<T> {
        Some(T::pick(at, id))
    }
}
