use crate::Visual;

#[derive(Clone, Debug, Default)]
pub struct PageItem {
    pub title: String,
    pub href: Option<String>,
    pub text: Option<String>,
    pub badge: Option<String>,
    pub icon: Option<Visual>,
    pub off: bool,
}

pub fn pageitem(title: impl Into<String>, href: impl Into<String>) -> PageItem {
    PageItem { title: title.into(), href: Some(href.into()), ..PageItem::default() }
}

impl PageItem {
    pub fn text(mut self, text: impl Into<String>) -> PageItem {
        self.text = Some(text.into());
        self
    }

    pub fn badge(mut self, badge: impl ToString) -> PageItem {
        self.badge = Some(badge.to_string());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> PageItem {
        self.icon = Some(icon.into());
        self
    }

    pub fn off(mut self) -> PageItem {
        self.off = true;
        self
    }
}

impl From<&str> for PageItem {
    fn from(title: &str) -> PageItem {
        PageItem::from(title.to_string())
    }
}

impl From<String> for PageItem {
    fn from(title: String) -> PageItem {
        PageItem { title, ..PageItem::default() }
    }
}

impl From<char> for PageItem {
    fn from(title: char) -> PageItem {
        PageItem::from(title.to_string())
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for PageItem {
    fn from((title, href): (A, B)) -> PageItem {
        pageitem(title, href)
    }
}

#[derive(Clone, Debug, Default)]
pub struct PageItems(pub Vec<PageItem>);

impl<T: Into<PageItem>> From<Vec<T>> for PageItems {
    fn from(items: Vec<T>) -> PageItems {
        PageItems(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<PageItem> + Clone> From<&[T]> for PageItems {
    fn from(items: &[T]) -> PageItems {
        PageItems(items.iter().cloned().map(Into::into).collect())
    }
}

impl<T: Into<PageItem>, const N: usize> From<[T; N]> for PageItems {
    fn from(items: [T; N]) -> PageItems {
        PageItems(items.into_iter().map(Into::into).collect())
    }
}
