use super::Scene;
use crate::kit::sect::{runner, Run};
use crate::{Maybe, Visual};

#[derive(Clone, Default)]
pub struct SceneItem {
    pub title: String,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub art: Option<Scene>,
    pub image: Option<String>,
    pub href: Option<String>,
    pub badge: Option<String>,
    pub at: Option<String>,
    pub value: Option<String>,
    pub done: bool,
    pub strong: bool,
    pub run: Option<Run>,
}

pub fn sceneitem(title: impl Into<String>) -> SceneItem {
    SceneItem { title: title.into(), ..SceneItem::default() }
}

impl SceneItem {
    pub fn text(mut self, text: impl Maybe) -> Self {
        self.text = text.maybe();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn art(mut self, name: &str) -> Self {
        self.art = Some(Scene::from(name));
        self
    }

    pub fn image(mut self, src: impl Maybe) -> Self {
        self.image = src.maybe();
        self
    }

    pub fn href(mut self, href: impl Maybe) -> Self {
        self.href = href.maybe();
        self
    }

    pub fn badge(mut self, badge: impl Maybe) -> Self {
        self.badge = badge.maybe();
        self
    }

    pub fn at(mut self, time: impl Maybe) -> Self {
        self.at = time.maybe();
        self
    }

    pub fn value(mut self, value: impl Maybe) -> Self {
        self.value = value.maybe();
        self
    }

    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    pub fn onpick(mut self, run: impl Fn() + 'static) -> Self {
        self.run = Some(runner(run));
        self
    }
}

impl From<&str> for SceneItem {
    fn from(title: &str) -> SceneItem {
        sceneitem(title)
    }
}

impl From<String> for SceneItem {
    fn from(title: String) -> SceneItem {
        sceneitem(title)
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for SceneItem {
    fn from((title, text): (A, B)) -> SceneItem {
        let text = text.into();
        SceneItem { text: (!text.is_empty()).then_some(text), ..sceneitem(title) }
    }
}

impl<I: Into<Visual>, A: Into<String>, B: Into<String>> From<(I, A, B)> for SceneItem {
    fn from((icon, title, text): (I, A, B)) -> SceneItem {
        SceneItem { icon: Some(icon.into()), ..SceneItem::from((title, text)) }
    }
}

#[derive(Clone, Default)]
pub struct SceneItems(pub Vec<SceneItem>);

impl<T: Into<SceneItem>> From<Vec<T>> for SceneItems {
    fn from(all: Vec<T>) -> SceneItems {
        SceneItems(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<SceneItem>, const N: usize> From<[T; N]> for SceneItems {
    fn from(all: [T; N]) -> SceneItems {
        SceneItems(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Default)]
pub struct Marks(pub Vec<Visual>);

impl<T: Into<Visual>> From<Vec<T>> for Marks {
    fn from(all: Vec<T>) -> Marks {
        Marks(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Visual>, const N: usize> From<[T; N]> for Marks {
    fn from(all: [T; N]) -> Marks {
        Marks(all.into_iter().map(Into::into).collect())
    }
}

pub fn quoted(text: &str) -> String {
    let mut out = String::new();
    for byte in text.trim().bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub fn joined(address: &str, text: &str) -> String {
    if address.contains("{}") {
        address.replace("{}", &quoted(text))
    } else {
        format!("{address}{}", quoted(text))
    }
}
