use crate::kit::sect::{runner, Run};
use crate::{Strs, Visual};

#[derive(Clone, Default)]
pub struct DrawerLink {
    pub title: String,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub badge: Option<String>,
    pub group: Option<String>,
    pub href: Option<String>,
    pub now: bool,
    pub danger: bool,
    pub off: bool,
    pub stay: bool,
    pub run: Option<Run>,
    pub inside: Vec<DrawerLink>,
}

pub fn drawerlink(title: impl Into<String>) -> DrawerLink {
    DrawerLink { title: title.into(), ..DrawerLink::default() }
}

impl DrawerLink {
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = Some(badge.to_string());
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = super::harmless(&href.into());
        self
    }

    pub fn now(mut self, now: bool) -> Self {
        self.now = now;
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn off(mut self, off: bool) -> Self {
        self.off = off;
        self
    }

    pub fn stay(mut self) -> Self {
        self.stay = true;
        self
    }

    pub fn run(mut self, run: impl Fn() + 'static) -> Self {
        self.run = Some(runner(run));
        self
    }

    pub fn inside(mut self, links: impl Into<DrawerLinks>) -> Self {
        self.inside = links.into().0;
        self
    }
}

impl From<&str> for DrawerLink {
    fn from(title: &str) -> DrawerLink {
        drawerlink(title)
    }
}

#[derive(Clone, Default)]
pub struct DrawerLinks(pub Vec<DrawerLink>);

impl<T: Into<DrawerLink>, const N: usize> From<[T; N]> for DrawerLinks {
    fn from(links: [T; N]) -> DrawerLinks {
        DrawerLinks(links.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<DrawerLink>> From<Vec<T>> for DrawerLinks {
    fn from(links: Vec<T>) -> DrawerLinks {
        DrawerLinks(links.into_iter().map(Into::into).collect())
    }
}

impl From<Strs> for DrawerLinks {
    fn from(links: Strs) -> DrawerLinks {
        DrawerLinks(links.0.into_iter().map(drawerlink).collect())
    }
}

#[derive(Clone)]
pub struct Row {
    pub link: DrawerLink,
    pub into: Option<usize>,
}

#[derive(Clone)]
pub struct Level {
    pub title: String,
    pub up: Option<(usize, usize)>,
    pub rows: Vec<Row>,
}

const DEEPEST: usize = 6;

pub fn flat(links: &DrawerLinks) -> Vec<Level> {
    let mut levels = Vec::new();
    lay(&links.0, String::new(), None, 0, &mut levels);
    levels
}

fn lay(links: &[DrawerLink], title: String, up: Option<(usize, usize)>, deep: usize, levels: &mut Vec<Level>) {
    let own = levels.len();
    levels.push(Level { title, up, rows: Vec::new() });
    for (place, link) in links.iter().enumerate() {
        let into = (!link.inside.is_empty() && !link.off && deep < DEEPEST).then(|| {
            let next = levels.len();
            lay(&link.inside, link.title.clone(), Some((own, place)), deep + 1, levels);
            next
        });
        let mut link = link.clone();
        link.inside = Vec::new();
        levels[own].rows.push(Row { link, into });
    }
}
