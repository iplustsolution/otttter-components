use crate::kit::prose::{Head, Outline, Prose};
use crate::kit::tick::{Kid, Part};
use crate::{Num, Strs, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TocItem {
    pub text: String,
    pub href: Option<String>,
    pub level: Option<u8>,
    pub icon: Option<Visual>,
    pub badge: Option<String>,
    pub minutes: Option<f64>,
    pub disabled: bool,
}

pub fn tocitem(text: impl Into<String>) -> TocItem {
    TocItem { text: text.into(), ..TocItem::default() }
}

pub fn deep(level: f64) -> u8 {
    if level.is_finite() { level.round().clamp(1.0, 6.0) as u8 } else { 1 }
}

impl TocItem {
    pub fn href(mut self, href: impl Into<String>) -> TocItem {
        self.href = Some(href.into());
        self
    }

    pub fn level(mut self, level: impl Into<Num>) -> TocItem {
        self.level = Some(deep(level.into().get()));
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> TocItem {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> TocItem {
        self.badge = Some(badge.into()).filter(|badge: &String| !badge.trim().is_empty());
        self
    }

    pub fn minutes(mut self, minutes: impl Into<Num>) -> TocItem {
        self.minutes = Some(minutes.into().get()).filter(|minutes| minutes.is_finite() && *minutes > 0.0);
        self
    }

    pub fn disabled(mut self) -> TocItem {
        self.disabled = true;
        self
    }
}

impl From<&str> for TocItem {
    fn from(text: &str) -> TocItem {
        tocitem(text)
    }
}

impl From<&&str> for TocItem {
    fn from(text: &&str) -> TocItem {
        tocitem(*text)
    }
}

impl From<String> for TocItem {
    fn from(text: String) -> TocItem {
        tocitem(text)
    }
}

impl From<&String> for TocItem {
    fn from(text: &String) -> TocItem {
        tocitem(text.as_str())
    }
}

impl From<&TocItem> for TocItem {
    fn from(item: &TocItem) -> TocItem {
        item.clone()
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for TocItem {
    fn from((text, href): (A, B)) -> TocItem {
        tocitem(text).href(href)
    }
}

impl<A: Into<String>, B: Into<String>, C: Into<Num>> From<(A, B, C)> for TocItem {
    fn from((text, href, level): (A, B, C)) -> TocItem {
        tocitem(text).href(href).level(level)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TocItems(pub Vec<TocItem>);

impl<T: Into<TocItem>, const N: usize> From<[T; N]> for TocItems {
    fn from(items: [T; N]) -> TocItems {
        TocItems(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<TocItem>> From<Vec<T>> for TocItems {
    fn from(items: Vec<T>) -> TocItems {
        TocItems(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Clone + Into<TocItem>> From<&[T]> for TocItems {
    fn from(items: &[T]) -> TocItems {
        TocItems(items.iter().cloned().map(Into::into).collect())
    }
}

impl<T: Clone + Into<TocItem>> From<&Vec<T>> for TocItems {
    fn from(items: &Vec<T>) -> TocItems {
        TocItems::from(items.as_slice())
    }
}

impl<T: Clone + Into<TocItem>, const N: usize> From<&[T; N]> for TocItems {
    fn from(items: &[T; N]) -> TocItems {
        TocItems::from(items.as_slice())
    }
}

impl From<Strs> for TocItems {
    fn from(items: Strs) -> TocItems {
        TocItems::from(items.0)
    }
}

impl From<&str> for TocItems {
    fn from(item: &str) -> TocItems {
        TocItems(vec![item.into()])
    }
}

impl From<String> for TocItems {
    fn from(item: String) -> TocItems {
        TocItems(vec![item.into()])
    }
}

impl From<TocItem> for TocItems {
    fn from(item: TocItem) -> TocItems {
        TocItems(vec![item])
    }
}

fn links<N>(part: &Part<N>, inside: bool, out: &mut Vec<TocItem>) {
    let said = |name: &str| part.attrs.iter().find(|(known, _)| *known == name).map(|(_, value)| value.as_str());
    let inside = inside || said("class").is_some_and(|class| class.split(' ').any(|class| class == "ot-ps-toc"));
    if inside && part.tag == "a" {
        let text: String = part.kids.iter().filter_map(|kid| if let Kid::Text(text) = kid { Some(text.as_str()) } else { None }).collect();
        let level = said("data-ps-in").and_then(|level| level.parse::<f64>().ok()).unwrap_or(0.0);
        out.push(tocitem(text).href(said("href").unwrap_or_default()).level(level + 1.0));
        return;
    }
    for kid in &part.kids {
        if let Kid::Part(kid) = kid {
            links(kid, inside, out);
        }
    }
}

impl TocItems {
    pub fn heads(heads: Vec<Head>) -> TocItems {
        let least = heads.iter().filter(|head| head.level > 1).map(|head| head.level).min().unwrap_or(1);
        let shown = heads.into_iter().filter(|head| head.level >= least && !head.text.is_empty());
        TocItems(shown.map(|head| tocitem(head.text).href(format!("#{}", head.id)).level(f64::from(head.level - least + 1))).collect())
    }

    pub fn markdown(text: impl Into<String>) -> TocItems {
        let prose: Prose<String> = Prose { markdown: Some(text.into()), toc: Some("right".into()), ..Prose::default() };
        let mut out = Vec::new();
        links(&prose.draw("", &[], Outline::default(), None), false, &mut out);
        TocItems(out)
    }
}
