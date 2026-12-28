use super::item::CrumbItem;
use super::route::{from_path, Stop};
use super::words::{about, word, TrailWord};
use super::Crumbs;
use crate::kit::menu::address;
use crate::kit::nav::accent;
use crate::kit::tick::trail_css::{sheet, Needs, SHAPES, SKIN_NAMES};
use crate::kit::tick::{part, sign, Kid, Part};
use crate::kit::{cx, initials};
use crate::{icons, Color, Variant, Visual};

const LONG: usize = 28;
const TAIL: usize = 8;

pub struct Sight<N> {
    pub uid: String,
    pub copied: Option<bool>,
    pub field: Option<N>,
    pub edits: bool,
    pub keys: bool,
}

struct Entry<N> {
    item: CrumbItem,
    own: Option<N>,
}

enum Goal {
    Link(String),
    Pick(String),
    Menu,
    Still,
}

struct Said {
    on: bool,
    seo: bool,
}

struct Pen {
    uid: String,
    keys: bool,
    stops: Vec<Stop>,
    panels: usize,
}

impl Pen {
    fn stop<N>(&mut self, part: Part<N>, group: usize, into: Option<usize>) -> Part<N> {
        if !self.keys {
            return part;
        }
        let at = self.stops.len();
        let id = format!("crumbs-{}-{at}", self.uid);
        self.stops.push(Stop { id: id.clone(), group, into });
        part.set("id", id).set("data-bc-walk", at.to_string())
    }

    fn panel(&mut self) -> (usize, String) {
        self.panels += 1;
        (self.panels, format!("crumbs-{}-p{}", self.uid, self.panels))
    }
}

fn cut_name<N>(name: &str, middle: bool) -> Part<N> {
    let whole = part("span", "ot-bc-t");
    let count = name.chars().count();
    if !middle || count <= TAIL * 2 {
        return whole.add(part("span", "ot-bc-h").say(name));
    }
    let head: String = name.chars().take(count - TAIL).collect();
    let tail: String = name.chars().skip(count - TAIL).collect();
    whole.add(part("span", "ot-bc-h").say(head)).add(part("span", "ot-bc-z").say(tail))
}

fn faces<N>(item: &CrumbItem) -> Vec<Part<N>> {
    let mut out = Vec::new();
    if let Some(photo) = item.photo.as_deref().and_then(address) {
        out.push(part("img", "ot-bc-f").set("src", photo).set("alt", "").set("loading", "lazy").set("decoding", "async"));
    } else if let Some(name) = &item.avatar {
        let name = if name.is_empty() { &item.label } else { name };
        out.push(part("span", cx(&["ot-bc-f", accent(Some(Color::from_text(name)))])).set("aria-hidden", "true").add(part("b", "").say(initials(name))));
    }
    if let Some(color) = item.dot {
        out.push(part("span", cx(&["ot-bc-d", accent(Some(color))])).set("aria-hidden", "true"));
    }
    if let Some(icon) = &item.icon {
        out.push(sign("ot-bc-g", icon.clone()));
    }
    out
}

fn badge<N>(item: &CrumbItem) -> Option<Part<N>> {
    item.badge.as_ref().map(|text| part("span", "ot-bc-b").say(text.clone()))
}

fn press<N>(class: String, goal: &Goal, picks: Option<&str>) -> Part<N> {
    let made = match goal {
        Goal::Link(to) => part("a", class).set("href", to.clone()),
        Goal::Pick(_) | Goal::Menu => part("button", class).set("type", "button"),
        Goal::Still => part("span", class),
    };
    match (goal, picks) {
        (Goal::Pick(id), _) => made.set("data-bc-pick", id.clone()),
        (Goal::Link(_), Some(id)) => made.set("data-bc-pick", id),
        _ => made,
    }
}

impl<N> Crumbs<N> {
    fn say(&self, which: TrailWord) -> &'static str {
        word(self.lang.as_deref(), which)
    }

    pub fn is_loading(&self) -> bool {
        self.look.has("loading") || self.loading == Some(true)
    }

    fn entries(&mut self) -> Vec<Entry<N>> {
        let hrefs = self.hrefs.take().unwrap_or_default();
        let names = self.names.take().unwrap_or_default().0;
        let items = match (self.items.take(), &self.path) {
            (Some(items), _) => items.0,
            (None, Some(path)) => from_path(path, self.say(TrailWord::Home), &names),
            (None, None) => Vec::new(),
        };
        let mut out: Vec<Entry<N>> = items.into_iter().map(|item| Entry { item, own: None }).collect();
        for (at, entry) in out.iter_mut().enumerate() {
            if entry.item.href.is_none() {
                entry.item.href = hrefs.get(at).map(String::from);
            }
        }
        if let (Some(first), Some(icon)) = (out.first_mut(), self.first_icon()) {
            first.item.icon = Some(icon);
        }
        out.extend(self.kids.drain(..).map(|own| Entry { item: CrumbItem::default(), own: Some(own) }));
        out
    }

    fn first_icon(&self) -> Option<Visual> {
        self.icon.clone().or_else(|| self.look.has("home").then(|| icons::house().into()))
    }

    fn goal(&self, item: &CrumbItem, last: bool) -> Goal {
        let linked = item.href.as_deref().map(address);
        if item.disabled {
            return Goal::Still;
        }
        if !item.menu.is_empty() && (last || linked.is_none()) {
            return Goal::Menu;
        }
        if last && (!self.look.has("link_last") || linked.is_none()) {
            return Goal::Still;
        }
        match linked {
            Some(Some(to)) => Goal::Link(to),
            Some(None) => Goal::Still,
            None if self.onpick.is_some() => Goal::Pick(item.named()),
            None if item.built => Goal::Still,
            None => Goal::Link("#".into()),
        }
    }

    fn row(&self, pen: &mut Pen, item: &CrumbItem, panel: (usize, &str), said: Said) -> Part<N> {
        let goal = match item.href.as_deref().map(address) {
            _ if item.disabled => Goal::Still,
            Some(Some(to)) => Goal::Link(to),
            None if self.onpick.is_some() => Goal::Pick(item.named()),
            _ => Goal::Still,
        };
        let id = item.named();
        let words = part("span", "ot-bc-j").add(part("span", "").when(said.seo, "itemprop", "name").say(item.label.clone())).all(item.text.as_ref().map(|text| part("small", "").say(text.clone())));
        let made = press("ot-bc-r".into(), &goal, self.onpick.as_ref().map(|_| id.as_str()))
            .when(said.on, "aria-current", "true")
            .when(said.seo && matches!(goal, Goal::Link(_)), "itemprop", "item")
            .when(item.disabled, "data-off", "")
            .put("title", item.title.clone())
            .all(faces(item))
            .add(words)
            .all(badge(item))
            .all(said.on.then(|| sign("ot-bc-g ot-bc-y", icons::check())));
        match goal {
            Goal::Still => made,
            Goal::Pick(_) => {
                let made = made.set("popovertarget", panel.1).set("popovertargetaction", "hide");
                pen.stop(made, panel.0, None)
            }
            _ => pen.stop(made, panel.0, None),
        }
    }

    fn panel(&self, id: &str, label: String, rows: Vec<Part<N>>) -> Part<N> {
        part("div", crate::tw("ot-bc-p", self.panel_class.as_deref()))
            .set("popover", "auto")
            .set("id", id)
            .set("role", "group")
            .set("aria-label", label)
            .add(part("ul", "").set("role", "list").all(rows))
    }

    fn gap(&self) -> Option<Part<N>> {
        let class = crate::tw("ot-bc-s", self.sep_class.as_deref());
        let own = match self.shape() {
            Some("ribbon") => return None,
            Some("metro") => return Some(part("span", class).set("aria-hidden", "true")),
            _ => self.sep.clone(),
        };
        let has = |word| self.look.has(word);
        let mark: Visual = match own {
            Some(own) => own,
            None if has("slash") => "/".into(),
            None if has("dot") => "•".into(),
            None if has("pipe") => "|".into(),
            None if has("dash") => "–".into(),
            None if has("caret") => "▸".into(),
            None if has("arrow") => icons::arrow_right().into(),
            None if has("terminal") && !has("chevron") => "/".into(),
            None => icons::chevron_right().into(),
        };
        Some(sign(&class, mark))
    }

    fn crumb(&self, pen: &mut Pen, item: &CrumbItem, at: usize, last: bool) -> Vec<Part<N>> {
        let goal = self.goal(item, last);
        let opens = matches!(goal, Goal::Menu);
        let quiet = at == 0 && self.first_icon().is_some();
        let seo = self.look.has("seo");
        let id = item.named();
        let base = if last { crate::tw("ot-bc-a ot-bc-n", self.current_class.as_deref()) } else { crate::tw("ot-bc-a", self.link_class.as_deref()) };
        let limit = self.cut.map_or(LONG, |cut| (cut.get().max(1.0) as usize).min(LONG));
        let title = item.title.clone().or_else(|| (quiet || item.label.chars().count() > limit).then(|| item.label.clone()));
        let name = if quiet { part("span", "sr-only").say(item.label.clone()) } else { cut_name(&item.label, self.look.has("middle")) };
        let menu = (!item.menu.is_empty() && !item.disabled).then(|| pen.panel());
        let made = press(if opens { cx(&[&base, "ot-bc-o"]) } else { base }, &goal, self.onpick.as_ref().map(|_| id.as_str()))
            .when(last, "aria-current", "page")
            .when(item.disabled, "data-off", "")
            .put("title", title)
            .when(seo && matches!(goal, Goal::Link(_)), "itemprop", "item")
            .all(faces(item))
            .add(name.when(seo, "itemprop", "name"))
            .all(badge(item));
        let into = menu.as_ref().map(|(group, _)| *group);
        let made = match (&goal, &menu) {
            (Goal::Still, _) => made,
            (Goal::Menu, Some((_, panel))) => pen.stop(made.add(sign("ot-bc-c", icons::chevron_down())).set("popovertarget", panel.clone()), 0, into),
            _ => pen.stop(made, 0, None),
        };
        let mut out = vec![made];
        if let Some((group, panel)) = menu {
            let words = about(self.lang.as_deref(), TrailWord::Beside, &item.label);
            if !opens {
                let caret = part("button", "ot-bc-v ot-bc-o").set("type", "button").set("popovertarget", panel.clone()).set("aria-label", words.clone()).add(sign("ot-bc-g", icons::chevron_down()));
                out.push(pen.stop(caret, 0, into));
            }
            let marked = item.menu.iter().any(|row| row.on);
            let rows = item.menu.iter().map(|row| part("li", "").add(self.row(pen, row, (group, &panel), Said { on: if marked { row.on } else { row.named() == id }, seo: false }))).collect();
            out.push(self.panel(&panel, words, rows));
        }
        out
    }

    pub fn shape(&self) -> Option<&'static str> {
        SHAPES.into_iter().find(|name| self.look.has(name))
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKIN_NAMES.into_iter().find(|name| self.look.has(name))
    }

    fn paint(&self) -> Option<&'static str> {
        self.look.variant.filter(|variant| !matches!(variant, Variant::Ghost | Variant::Link)).map(Variant::name)
    }

    fn list(&self, pen: &mut Pen, entries: Vec<Entry<N>>, narrow: bool) -> Part<N> {
        let count = entries.len();
        let tail = self.max.map(|max| (max.get().max(2.0) as usize) - 1).filter(|tail| tail + 1 < count);
        let folded = tail.map_or(1..1, |tail| 1..count - tail);
        let seo = self.look.has("seo");
        let middle: Vec<(usize, CrumbItem)> = entries.iter().enumerate().skip(1).filter(|(at, entry)| at + 1 < count && entry.own.is_none()).map(|(at, entry)| (at, entry.item.clone())).collect();
        let hidden = middle.iter().any(|(at, _)| folded.contains(at));
        let mut more = (!middle.is_empty() && (hidden || narrow)).then_some(middle);
        let mut list = part("ol", "ot-bc-l").when(seo, "itemscope", "").when(seo, "itemtype", "https://schema.org/BreadcrumbList");
        let spot = |at: usize| part("meta", "").set("itemprop", "position").set("content", (at + 1).to_string());
        let listed = |li: Part<N>| li.when(seo, "itemprop", "itemListElement").when(seo, "itemscope", "").when(seo, "itemtype", "https://schema.org/ListItem");
        for (at, entry) in entries.into_iter().enumerate() {
            let last = at + 1 == count;
            let own = entry.own.is_some();
            if own || !folded.contains(&at) {
                let li = part("li", "ot-bc-i").when(last, "data-last", "").when(narrow && !own && at > 0 && !last, "data-mid", "");
                let li = match entry.own {
                    Some(own) => li.add(Kid::Own(own)),
                    None => listed(li).all(self.crumb(pen, &entry.item, at, last)).all(seo.then(|| spot(at))),
                };
                list = list.add(li.all((!last).then(|| self.gap()).flatten()));
            }
            if at > 0 {
                continue;
            }
            if let Some(middle) = more.take() {
                let words = self.say(TrailWord::More);
                let (group, panel) = pen.panel();
                let dots = part("button", "ot-bc-v ot-bc-o").set("type", "button").set("popovertarget", panel.clone()).set("aria-label", words).set("title", words).add(sign("ot-bc-g", icons::ellipsis()));
                let dots = pen.stop(dots, 0, Some(group));
                let rows = middle
                    .iter()
                    .map(|(at, item)| {
                        let away = folded.contains(at);
                        let row = self.row(pen, item, (group, &panel), Said { on: false, seo: seo && away });
                        if seo && away {
                            listed(part("li", "")).add(row).add(spot(*at))
                        } else {
                            part("li", "").when(!away, "data-wide", "").add(row)
                        }
                    })
                    .collect();
                list = list.add(part("li", "ot-bc-m").when(!hidden, "data-only", "").add(dots).add(self.panel(&panel, words.into(), rows)).all(self.gap()));
            }
        }
        list
    }

    fn bones(&self) -> Part<N> {
        part("ol", "ot-bc-l").set("aria-hidden", "true").all((0..3).map(|at| part("li", "ot-bc-i").add(part("span", "ot-bc-q")).all((at < 2).then(|| self.gap()).flatten())))
    }

    fn above(&self, pen: &mut Pen, entries: &[Entry<N>]) -> Option<Part<N>> {
        let parent = &entries.iter().rev().nth(1).filter(|entry| entry.own.is_none())?.item;
        let goal = match parent.href.as_deref().map(address) {
            _ if parent.disabled => return None,
            Some(to) => Goal::Link(to?),
            None if self.onpick.is_some() => Goal::Pick(parent.named()),
            None => return None,
        };
        let id = parent.named();
        let made = press("ot-bc-u".into(), &goal, self.onpick.as_ref().map(|_| id.as_str()))
            .when(!self.look.has("back_only"), "data-only", "")
            .set("aria-label", about(self.lang.as_deref(), TrailWord::Back, &parent.label))
            .add(sign("ot-bc-g", icons::chevron_left()))
            .add(cut_name(&parent.label, false));
        Some(pen.stop(made, 0, None))
    }

    fn tools(&mut self, sight: &Sight<N>, path: &str) -> Option<Part<N>> {
        if self.is_loading() || sight.field.is_some() || (sight.copied.is_none() && !sight.edits) {
            return None;
        }
        let mut tools = part("div", "ot-bc-w");
        if sight.edits {
            let words = self.say(TrailWord::Edit);
            let pencil = part("button", "ot-bc-k").set("type", "button").set("id", format!("crumbs-{}-edit", sight.uid)).set("aria-label", words).set("title", words);
            tools = tools.add(pencil.set("data-bc-edit", path).add(sign("ot-bc-g", icons::pencil())));
        }
        if let Some(copied) = sight.copied {
            let text = self.copy.take().unwrap_or_else(|| path.to_string());
            let words = self.say(if copied { TrailWord::Copied } else { TrailWord::Copy });
            let icon = if copied { icons::check() } else { icons::copy() };
            let copier = part("button", "ot-bc-k").set("type", "button").set("aria-label", words).set("title", words).set("data-copied", copied.to_string());
            tools = tools.add(copier.set("data-bc-copy", text).add(sign("ot-bc-g", icon)));
            tools = tools.add(part("span", "sr-only").set("role", "status").all(copied.then(|| Kid::Text(words.into()))));
        }
        Some(tools)
    }

    pub fn draw(&mut self, mut sight: Sight<N>) -> (Part<N>, Vec<Stop>) {
        let loading = self.is_loading();
        let entries = self.entries();
        let path = self.path.clone().unwrap_or_else(|| entries.iter().filter(|entry| entry.own.is_none()).map(|entry| entry.item.label.as_str()).collect::<Vec<_>>().join("/"));
        let mut pen = Pen { uid: sight.uid.clone(), keys: sight.keys, stops: Vec::new(), panels: 0 };
        let look = |word| self.look.has(word);
        let (only, scroll) = (look("back_only"), look("scroll"));
        let up = if (only || look("back")) && !loading { self.above(&mut pen, &entries) } else { None };
        let narrow = entries.len() > 3 && !scroll && !look("wrap") && up.is_none();
        let line = self.max.is_some() || self.cut.is_some() || look("middle") || matches!(self.shape(), Some("ribbon" | "bar"));
        let flow = if scroll { Some("scroll") } else { (line && !look("wrap")).then_some("line") };
        let needs = Needs {
            panel: false,
            narrow,
            back: up.is_some() && !only,
            fit: look("fit"),
            paint: self.paint().is_some() || look("boxed"),
            sticky: look("sticky"),
            scroll,
            shape: self.shape(),
            skin: self.skin(),
        };
        let tools = self.tools(&sight, &path);
        let (start, end) = (self.start.take(), self.end.take());
        let row = up.is_some() || tools.is_some() || start.is_some() || end.is_some() || sight.field.is_some();
        let alone = only && up.is_some();
        let body = match sight.field.take() {
            _ if loading => Some(self.bones()),
            Some(field) => Some(part("div", "contents").add(Kid::Own(field))),
            None if alone => None,
            None => Some(self.list(&mut pen, entries, narrow)),
        };
        let mut css = sheet(&Needs { panel: pen.panels > 0, ..needs });
        if let Some(cut) = self.cut {
            css.push_str(&format!("@layer components{{.ot-bc-{} .ot-bc-l>li>.ot-bc-a>.ot-bc-t{{max-width:{}ch}}}}", sight.uid, cut.get().clamp(4.0, 200.0) as usize));
        }
        let slot = |own: Option<N>| own.map(|own| part("div", "ot-bc-x").add(Kid::Own(own)));
        let ink = !self.look.color.is_some_and(|color| color != Color::Default);
        let size = self.look.pick(["xs", "sm", "md", "lg", "xl"]);
        let own = self.cut.map(|_| format!("ot-bc-{}", sight.uid)).unwrap_or_default();
        let mut root = part("nav", self.look.finish(&cx(&["ot-bc", &own, accent(self.look.color)])));
        root.main = true;
        let root = root
            .set("aria-label", self.label.take().unwrap_or_else(|| self.say(TrailWord::Name).into()))
            .put("id", self.look.id.take())
            .set("data-size", size)
            .put("data-round", self.look.radius.map(|radius| radius.name().into()))
            .put("data-paint", self.paint().map(Into::into))
            .put("data-shape", self.shape().map(Into::into))
            .put("data-skin", self.skin().map(Into::into))
            .put("data-flow", flow.map(Into::into))
            .when(ink, "data-ink", "")
            .when(self.look.has("boxed"), "data-box", "")
            .when(self.look.has("full") || self.shape() == Some("bar"), "data-full", "")
            .when(self.look.has("fit"), "data-fit", "")
            .when(self.look.has("sticky"), "data-sticky", "")
            .when(row, "data-row", "")
            .when(loading, "aria-busy", "true")
            .add(part("style", "").say(css))
            .all(loading.then(|| part("span", "sr-only").set("role", "status").say(self.say(TrailWord::Loading))))
            .all(slot(start))
            .all(up)
            .all(body)
            .all(slot(end))
            .all(tools);
        (root, pen.stops)
    }
}
