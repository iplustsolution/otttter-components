use super::link::{LINK_FOCUS, NAVLINK, NAVLINK_BADGE, NAVLINK_ICON};
use super::words::{word, BarWord};
use crate::kit::cx;
use crate::kit::menu::address;
use crate::kit::tick::{part, Act, Kid, Part};
use crate::{icons, Visual};

pub const GROUP: &str = "ot-nb";
const FOLD: &str = "ot-nb-t w-full cursor-pointer list-none text-left select-none [&::-webkit-details-marker]:hidden";
const MANY: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Kind {
    #[default]
    Link,
    List,
    Set,
}

#[derive(Clone, Default)]
pub struct NavItem {
    kind: Kind,
    id: String,
    label: String,
    href: String,
    icon: Option<Visual>,
    text: Option<String>,
    badge: Option<String>,
    off: bool,
    away: bool,
    here: bool,
    rows: Vec<NavItem>,
    cols: Option<usize>,
    promo: Option<NavPromo>,
    foot: Option<(String, String)>,
}

#[derive(Clone, Default)]
pub struct NavPromo {
    title: String,
    text: String,
    href: String,
    picture: Option<String>,
    tag: Option<String>,
}

#[derive(Clone, Default)]
pub struct NavItems(pub Vec<NavItem>);

pub fn navitem(label: impl Into<String>, href: impl Into<String>) -> NavItem {
    let label = label.into();
    NavItem { id: label.clone(), label, href: href.into(), ..NavItem::default() }
}

pub fn navlist(label: impl Into<String>, rows: impl Into<NavItems>) -> NavItem {
    NavItem { kind: Kind::List, rows: rows.into().0, ..navitem(label, "") }
}

pub fn navset(title: impl Into<String>, rows: impl Into<NavItems>) -> NavItem {
    NavItem { kind: Kind::Set, rows: rows.into().0, ..navitem(title, "") }
}

pub fn navpromo(title: impl Into<String>, text: impl Into<String>, href: impl Into<String>) -> NavPromo {
    NavPromo { title: title.into(), text: text.into(), href: href.into(), ..NavPromo::default() }
}

impl NavPromo {
    pub fn picture(mut self, address: impl Into<String>) -> NavPromo {
        self.picture = Some(address.into());
        self
    }
    pub fn tag(mut self, text: impl Into<String>) -> NavPromo {
        self.tag = Some(text.into());
        self
    }

    fn draw<N>(self) -> Part<N> {
        let picture = self.picture.and_then(|src| address(&src)).map(|src| part("img", "ot-nb-pic").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async"));
        part("a", cx(&["ot-nb-promo", LINK_FOCUS]))
            .put("href", address(&self.href))
            .all(picture)
            .all(self.tag.map(|tag| part("span", "ot-nb-tag").say(tag)))
            .add(part("span", "ot-nb-name").say(self.title))
            .add(part("span", "ot-nb-note").say(self.text))
    }
}

impl NavItem {
    pub fn id(mut self, id: impl Into<String>) -> NavItem {
        self.id = id.into();
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> NavItem {
        self.icon = Some(icon.into());
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> NavItem {
        self.text = Some(text.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> NavItem {
        self.badge = Some(text.to_string());
        self
    }
    pub fn disabled(mut self, off: bool) -> NavItem {
        self.off = off;
        self
    }
    pub fn external(mut self) -> NavItem {
        self.away = true;
        self
    }
    pub fn current(mut self, on: bool) -> NavItem {
        self.here = on;
        self
    }
    pub fn cols(mut self, cols: usize) -> NavItem {
        self.cols = Some(cols.clamp(1, 4));
        self
    }
    pub fn promo(mut self, promo: NavPromo) -> NavItem {
        self.promo = Some(promo);
        self
    }
    pub fn foot(mut self, label: impl Into<String>, href: impl Into<String>) -> NavItem {
        self.foot = Some((label.into(), href.into()));
        self
    }

    pub fn columns(&self) -> usize {
        let sets = self.rows.iter().filter(|row| row.kind == Kind::Set).count();
        let usual = if sets > 0 { sets.min(4) } else { 1 + usize::from(self.rows.len() > MANY) };
        self.cols.unwrap_or(usual)
    }

    fn is_here(&self, current: Option<&str>) -> bool {
        self.here || current.is_some_and(|current| current == self.id)
    }

    fn link<N>(self, class: String, current: Option<&str>, lang: Option<&str>) -> Part<N> {
        let here = self.is_here(current);
        let goes = if self.off { None } else { address(&self.href) };
        let mut made = part("a", class).put("href", goes).when(here, "aria-current", "page").when(self.off, "aria-disabled", "true");
        if self.away {
            made = made.set("target", "_blank").set("rel", "noopener noreferrer");
        }
        if self.off {
            made
        } else {
            made.on("click", Act::Down(format!("pick:{}", self.id)))
        }
        .all(self.away.then(|| part("span", "sr-only").say(format!("{}: ", word(lang, BarWord::Outside)))))
    }

    fn row<N>(mut self, current: Option<&str>, lang: Option<&str>) -> Part<N> {
        let icon = self.icon.take().map(|icon| part("span", "ot-nb-tile").set("aria-hidden", "true").add(Kid::from(icon)));
        let name = part("span", "ot-nb-name").say(self.label.clone()).all(self.badge.take().map(|badge| part("span", "ot-nb-tag").say(badge)));
        let note = self.text.take().map(|text| part("span", "ot-nb-note").say(text));
        self.link(cx(&["ot-nb-l", LINK_FOCUS]), current, lang).all(icon).add(part("span", "min-w-0").add(name).all(note))
    }

    fn set<N>(self, current: Option<&str>, lang: Option<&str>) -> Part<N> {
        if self.kind != Kind::Set {
            return self.row(current, lang);
        }
        part("div", "ot-nb-set")
            .set("role", "group")
            .set("aria-label", self.label.clone())
            .add(part("p", "ot-nb-title").say(self.label))
            .all(self.rows.into_iter().filter(|row| row.kind == Kind::Link).map(|row| row.row(current, lang)))
    }

    pub fn draw<N>(mut self, bar: &str, at: usize, current: Option<&str>, lang: Option<&str>) -> Part<N> {
        let icon = self.icon.take();
        let badge = self.badge.take();
        if self.kind != Kind::Link {
            let cols = self.columns();
            let side = self.promo.take().map(NavPromo::draw);
            let foot = self.foot.take().map(|(label, href)| {
                let arrow = part("span", "ot-nb-go").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::arrow_right())));
                part("a", LINK_FOCUS).put("href", address(&href)).say(label).add(arrow)
            });
            let rows: Vec<Part<N>> = self.rows.into_iter().filter(|row| row.kind != Kind::List).map(|row| row.set(current, lang)).collect();
            let id = format!("{bar}-s{at}");
            return Fold { id: &id, label: self.label, icon, badge, cols, wide: cols > 1 || side.is_some(), panel_class: None }.draw(rows, side, foot).on("keydown", Act::Down(format!("leave:{bar} {id}")));
        }
        let label = self.label.clone();
        let away = self.away;
        self.link(cx(&[NAVLINK, LINK_FOCUS]), current, lang)
            .set("data-navlink", "true")
            .all(icon.map(tab_icon))
            .add(part("span", "min-w-0 truncate").say(label))
            .all(badge.map(tab_badge))
            .all(away.then(|| part("span", "ot-nb-out").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::arrow_up_right())))))
    }
}

fn tab_icon<N>(icon: Visual) -> Part<N> {
    part("span", NAVLINK_ICON).set("data-icon", "true").set("aria-hidden", "true").add(Kid::from(icon))
}

fn tab_badge<N>(badge: String) -> Part<N> {
    part("span", NAVLINK_BADGE).set("data-badge", "true").say(badge)
}

pub struct Fold<'a> {
    pub id: &'a str,
    pub label: String,
    pub icon: Option<Visual>,
    pub badge: Option<String>,
    pub cols: usize,
    pub wide: bool,
    pub panel_class: Option<&'a str>,
}

impl Fold<'_> {
    pub fn draw<N, K: Into<Kid<N>>>(self, rows: Vec<K>, side: Option<K>, foot: Option<K>) -> Part<N> {
        let head = part("summary", cx(&[NAVLINK, FOLD, LINK_FOCUS]))
            .set("id", self.id)
            .set("data-navlink", "true")
            .all(self.icon.map(tab_icon))
            .add(part("span", "min-w-0 truncate").say(self.label.clone()))
            .all(self.badge.map(tab_badge))
            .add(part("span", "ot-nb-v").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::chevron_down()))));
        let grid = part("div", "ot-nb-cols").set("data-cols", self.cols.clamp(1, 4).to_string()).all(rows);
        let body = part("div", "ot-nb-body").add(grid).all(side.map(|side| part("div", "ot-nb-side").add(side)));
        let card = crate::tw("ot-nb-q border border-stone-900/[0.08] bg-white text-stone-900 dark:border-white/10 dark:bg-stone-900 dark:text-white", self.panel_class);
        let card = part("div", card).add(body).all(foot.map(|foot| part("div", "ot-nb-foot").add(foot)));
        let panel = part("div", "ot-nb-p").set("role", "group").set("aria-label", self.label).add(card);
        part("div", "ot-nb-d")
            .when(self.wide, "data-nb-mega", "true")
            .add(part("details", "").set("name", GROUP).set("data-close", "true").add(head))
            .add(panel)
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for NavItem {
    fn from((label, href): (A, B)) -> NavItem {
        navitem(label, href)
    }
}

impl<R: Into<NavItem>, const N: usize> From<[R; N]> for NavItems {
    fn from(rows: [R; N]) -> NavItems {
        NavItems(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<NavItem>> From<Vec<R>> for NavItems {
    fn from(rows: Vec<R>) -> NavItems {
        NavItems(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<NavItem> + Clone> From<&[R]> for NavItems {
    fn from(rows: &[R]) -> NavItems {
        NavItems(rows.iter().cloned().map(Into::into).collect())
    }
}
