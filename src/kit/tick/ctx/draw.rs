use std::collections::BTreeSet;
use std::f64::consts::TAU;

use super::item::{CtxItem, CtxKind};
use super::live::{Deed, Mood, Spot, RING};
use super::words::Word;
use super::{Kit, BOX};
use crate::kit::many_css::hue;
use crate::kit::tick::toast::paint::{fill, inks};
use crate::kit::tick::{ctx_css, part, sign, Act, Kid, Part};
use crate::{icons, Color, Visual};

const HOLE: f64 = 42.0;

pub struct Slots<N> {
    pub area: Option<N>,
    pub header: Option<N>,
    pub foot: Option<N>,
    pub kids: Vec<N>,
}

fn act(deed: Deed) -> Act {
    Act::Ctx(deed)
}

fn mix(light: &str, dark: &str) -> String {
    format!("color-mix(in oklab,{light},{dark} var(--cx-d))")
}

fn spot_of(text: &str, query: &str) -> Option<(usize, usize)> {
    let word: Vec<char> = query.split_whitespace().next()?.to_lowercase().chars().collect();
    let letters: Vec<(usize, char)> = text.char_indices().collect();
    let same = |from: usize| word.iter().enumerate().all(|(at, wanted)| letters.get(from + at).is_some_and(|(_, letter)| letter.to_lowercase().eq(wanted.to_lowercase())));
    let from = (0..letters.len()).find(|from| same(*from))?;
    let end = letters.get(from + word.len()).map_or(text.len(), |(at, _)| *at);
    Some((letters[from].0, end))
}

fn lit<N>(class: &str, text: &str, query: &str) -> Part<N> {
    let whole = part("span", class);
    match spot_of(text, query) {
        Some((from, to)) => whole.say(&text[..from]).add(part("b", "ot-cx-lit").say(&text[from..to])).say(&text[to..]),
        None => whole.say(text),
    }
}

fn sector(at: usize, many: usize) -> String {
    let step = TAU / many as f64;
    let gap = if many > 1 { 0.022 } else { 0.0005 };
    let point = |angle: f64, far: f64| format!("{:.2} {:.2}", angle.sin() * far, -angle.cos() * far);
    let (from, to) = ((at as f64 - 0.5) * step, (at as f64 + 0.5) * step);
    let (outer, inner) = (RING - 1.0, HOLE);
    let wide = gap * outer / inner;
    let big = usize::from(to - from > TAU / 2.0);
    format!(
        "M{} A{outer} {outer} 0 {big} 1 {} L{} A{inner} {inner} 0 {big} 0 {} Z",
        point(from + gap, outer),
        point(to - gap, outer),
        point(to - wide, inner),
        point(from + wide, inner),
    )
}

impl Kit {
    fn hues(&self) -> BTreeSet<&'static str> {
        fn dig(items: &[CtxItem], out: &mut BTreeSet<&'static str>) {
            for item in items {
                out.extend(item.color.map(hue));
                dig(&item.under, out);
            }
        }
        let mut out = BTreeSet::new();
        dig(&self.items, &mut out);
        dig(&self.quick, &mut out);
        out
    }

    fn style(&self, mood: &Mood) -> String {
        let me = format!(".ot-cx-{}", self.uid);
        let mut out = format!("{me}{{--cx-x:{:.1}px;--cx-y:{:.1}px}}", mood.x, mood.y);
        if let Some(color) = self.look.color.filter(|color| *color != Color::Default) {
            let name = hue(color);
            let (day, night) = (fill(name, false), fill(name, true));
            out += &format!("{me}.ot-cx{{--cx-h:{};--cx-hf:{};--cx-ho:{}}}", mix(&inks(name, false).text, &inks(name, true).text), mix(&day.0, &night.0), mix(&day.1, &night.1));
        }
        for name in self.hues() {
            out += &format!("{me} .ot-cx-row[data-hue={name}]{{--cx-i:{}}}", mix(&inks(name, false).mark, &inks(name, true).mark));
        }
        if let Some(width) = self.width {
            out += &format!("{me} .ot-cx-panel.ot-cx-main{{width:{width}px;max-width:100%}}");
        }
        let aim = match mood.thing {
            Some(at) => format!("{me} [data-cx-t=\"{at}\"]"),
            None => format!("{me}>[data-cx-area]"),
        };
        if mood.holding {
            out += &format!("{aim}{{animation:ot-cx-sink {}ms cubic-bezier(.3,0,.6,1) both;-webkit-user-select:none;user-select:none}}", self.delay);
        }
        if mood.up {
            if mood.spot != Spot::Point {
                out += &format!("{aim}{{anchor-name:--cx-thing}}");
            }
            let ring = mood.thing.is_some() && !self.has("noring") && !mood.rise;
            if ring && mood.on {
                out += &format!("{aim}{{outline:2px solid var(--cx-ring);outline-offset:-1px}}");
            }
            if mood.rise {
                out += &format!("{me}.ot-cx{{position:relative;z-index:2147483000}}{aim}{{position:relative;z-index:2147483001;pointer-events:none;transition:scale .32s cubic-bezier(.22,1,.36,1),box-shadow .2s}}");
                if mood.on {
                    out += &format!("{aim}{{scale:1.03;border-radius:12px;box-shadow:0 18px 44px -14px rgb(0 0 0/.45)}}@layer components{{{aim}{{background:var(--cx-p)}}}}");
                }
            }
        }
        if self.radial() {
            let stops = self.stops(mood, mood.level());
            for at in 0..stops.len() {
                let angle = at as f64 / stops.len() as f64 * TAU;
                out += &format!("{me} [data-pie=\"{at}\"]{{left:{:.1}px;top:{:.1}px}}", RING + angle.sin() * 84.0, RING - angle.cos() * 84.0);
            }
        }
        out
    }

    fn icon<N>(&self, item: &CtxItem) -> Option<Part<N>> {
        if item.loading {
            return Some(part("span", "ot-cx-icon ot-cx-busy").set("aria-hidden", "true"));
        }
        if !item.image.is_empty() {
            return Some(part("span", "ot-cx-icon ot-cx-pic").set("aria-hidden", "true").add(part("img", "").set("src", &item.image).set("alt", "").set("draggable", "false")));
        }
        item.icon.clone().map(|icon| sign("ot-cx-icon", icon)).or_else(|| item.color.map(|_| part("span", "ot-cx-icon ot-cx-dye").set("aria-hidden", "true")))
    }

    fn row<N>(&self, mood: &Mood, key: &str, item: &CtxItem, trail: &str, lead: bool) -> Part<N> {
        let off = item.off.is_some() || item.loading;
        let asks = mood.sure.as_deref() == Some(key);
        let deep = !item.under.is_empty();
        let here = mood.at.as_deref() == Some(key);
        let address = (!off && !deep).then_some(item.href.as_str()).and_then(crate::kit::area::safe);
        let role = match (item.check, item.radio) {
            (Some(_), true) => "menuitemradio",
            (Some(_), false) => "menuitemcheckbox",
            _ => "menuitem",
        };
        let mut row = part(if address.is_some() { "a" } else { "button" }, crate::tw("ot-cx-row", self.row_class.as_deref()))
            .set("id", self.row_id(key))
            .set("role", role)
            .set("tabindex", "-1")
            .on("click", act(Deed::Pick(key.into())))
            .on("pointermove", act(Deed::Over(key.into())))
            .on("pointerup", act(Deed::Release(key.into())))
            .key(key);
        row = match address {
            Some(address) => {
                let away = address.contains("://");
                row.set("href", address).when(away, "target", "_blank").when(away, "rel", "noopener noreferrer")
            }
            None => row.set("type", "button"),
        };
        row = row
            .put("aria-checked", item.check.map(|on| on.to_string()))
            .put("data-hue", item.color.map(|color| hue(color).to_string()))
            .when(off, "aria-disabled", "true")
            .when(item.danger, "data-danger", "")
            .when(here, "data-at", "")
            .when(asks, "data-sure", "")
            .when(mood.shaken.as_deref() == Some(key), "data-shake", if mood.shakes % 2 == 0 { "a" } else { "b" });
        if deep {
            let open = mood.path.iter().any(|open| open == key);
            row = row.set("aria-haspopup", "menu").set("aria-expanded", open.to_string()).when(open, "data-open", "");
        }
        if lead {
            row = row.add(match item.check {
                Some(on) => part("span", "ot-cx-mark").set("aria-hidden", "true").set("data-on", on.to_string()).set("data-radio", item.radio.to_string()).add(Kid::Draw(if item.radio { "<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"8\" r=\"3\" fill=\"currentColor\"/></svg>".into() } else { icons::check().to_string() })),
                None => self.icon(item).unwrap_or_else(|| part("span", "ot-cx-icon")),
            });
        }
        let label = if asks { item.sure.clone().filter(|sure| !sure.is_empty()).unwrap_or_else(|| self.speech.say(Word::Sure)) } else { item.label.clone() };
        let hint = item.off.as_deref().filter(|why| !why.is_empty()).unwrap_or(&item.hint);
        let hint = if trail.is_empty() { hint } else { trail };
        let mut words = part("span", "ot-cx-words").add(lit::<N>("ot-cx-label", &self.told(&label, &mood.hit), if asks { "" } else { &mood.query }).key(if asks { "sure" } else { "label" }));
        if asks {
            words = words.add(part("span", "ot-cx-was").set("aria-hidden", "true").say(self.told(&item.label, &mood.hit)).all((!item.keys.is_empty() && !mood.finger).then(|| part::<N>("span", "ot-cx-keys").say(crate::kit::search::keycap(&item.keys, mood.apple)))));
        } else if !hint.is_empty() {
            words = words.add(part("span", "ot-cx-hint").say(self.told(hint, &mood.hit)));
        }
        row = row.add(words);
        if item.check.is_some() {
            row = row.all(self.icon(item));
        }
        if !item.badge.is_empty() {
            row = row.add(part("span", "ot-cx-badge").say(&item.badge));
        }
        if !item.keys.is_empty() && !mood.finger && !asks {
            row = row.add(part("kbd", "ot-cx-keys").set("aria-hidden", "true").say(crate::kit::search::keycap(&item.keys, mood.apple)));
        }
        if deep {
            row = row.add(sign("ot-cx-go", icons::chevron_right()));
        } else if row.tag == "a" && item.href.contains("://") {
            row = row.add(sign("ot-cx-go", icons::arrow_up_right()));
        }
        if asks {
            row = row.add(part("span", "ot-cx-fuse").set("aria-hidden", "true"));
        }
        row
    }

    fn rows<N>(&self, mood: &Mood, parent: &str) -> Vec<Part<N>> {
        let all = self.below(parent, &mood.hit);
        let lead = all.iter().any(|(_, item)| item.icon.is_some() || item.check.is_some() || item.color.is_some() || item.loading || !item.image.is_empty());
        all.into_iter()
            .map(|(key, item)| match item.kind {
                CtxKind::Line => part("div", "ot-cx-line").set("role", "separator").key(key),
                CtxKind::Title => part("div", "ot-cx-title").set("role", "presentation").say(self.told(&item.label, &mood.hit)).key(key),
                CtxKind::Row => self.row(mood, &key, item, "", lead),
            })
            .collect()
    }

    fn tiles<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let all = self.below("q", &mood.hit);
        (!all.is_empty()).then(|| {
            part("div", "ot-cx-quick").set("role", "group").set("aria-label", self.name()).key("quick").all(all.into_iter().filter(|(_, item)| item.kind == CtxKind::Row).map(|(key, item)| {
                let asks = mood.sure.as_deref() == Some(key.as_str());
                let label = if asks { item.sure.clone().filter(|sure| !sure.is_empty()).unwrap_or_else(|| self.speech.say(Word::Sure)) } else { self.told(&item.label, &mood.hit) };
                part::<N>("button", "ot-cx-tile")
                    .set("type", "button")
                    .set("id", self.row_id(&key))
                    .set("role", if item.check.is_some() { "menuitemcheckbox" } else { "menuitem" })
                    .set("tabindex", "-1")
                    .put("aria-checked", item.check.map(|on| on.to_string()))
                    .when(item.off.is_some() || item.loading, "aria-disabled", "true")
                    .when(item.danger, "data-danger", "")
                    .when(asks, "data-sure", "")
                    .when(mood.at.as_deref() == Some(key.as_str()), "data-at", "")
                    .on("click", act(Deed::Pick(key.clone())))
                    .on("pointermove", act(Deed::Over(key.clone())))
                    .on("pointerup", act(Deed::Release(key.clone())))
                    .key(key)
                    .all(self.icon(item))
                    .add(part("span", "ot-cx-under").say(label))
            }))
        })
    }

    fn faces<N>(&self, mood: &Mood) -> Option<Part<N>> {
        (!self.reactions.is_empty()).then(|| {
            part("div", "ot-cx-faces").set("role", "group").set("aria-label", self.name()).key("faces").all(self.reactions.iter().enumerate().map(|(at, face)| {
                let key = format!("r{at}");
                part::<N>("button", "ot-cx-face")
                    .set("type", "button")
                    .set("id", self.row_id(&key))
                    .set("role", "menuitem")
                    .set("tabindex", "-1")
                    .when(mood.at.as_deref() == Some(key.as_str()), "data-at", "")
                    .on("click", act(Deed::Pick(key.clone())))
                    .on("pointermove", act(Deed::Over(key.clone())))
                    .on("pointerup", act(Deed::Release(key.clone())))
                    .key(key)
                    .add(part("span", "").say(face))
            }))
        })
    }

    fn head<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let hit = &mood.hit;
        let many = hit.count() > 1;
        let title = if many { self.speech.say(Word::Many).replace("{n}", &hit.count().to_string()) } else { hit.label.clone() };
        if !self.has("head") && self.own.label.is_empty() || title.is_empty() {
            return None;
        }
        let picture = if many {
            Some(part("span", "ot-cx-stack").set("aria-hidden", "true").all((0..3).map(|_| part::<N>("i", ""))))
        } else if hit.image.is_empty() {
            None
        } else {
            Some(part("span", "ot-cx-photo").set("aria-hidden", "true").add(part("img", "").set("src", &hit.image).set("alt", "")))
        };
        let text = if many { String::new() } else { hit.text.clone() };
        Some(
            part("div", "ot-cx-head")
                .key("head")
                .all(picture)
                .add(part("span", "ot-cx-who").add(part("span", "ot-cx-name").say(title)).all((!text.is_empty()).then(|| part::<N>("span", "ot-cx-hint").say(text)))),
        )
    }

    fn find_box<N>(&self, mood: &Mood) -> Option<Part<N>> {
        if !self.has("search") || (mood.finger && !mood.path.is_empty()) {
            return None;
        }
        let words = self.speech.say(Word::Search);
        Some(
            part("label", "ot-cx-find").key("find").add(sign("ot-cx-icon", icons::search())).add(
                part("input", "ot-cx-field")
                    .set("id", format!("{}-find", self.id))
                    .set("type", "text")
                    .set("form", "")
                    .set("role", "combobox")
                    .set("aria-expanded", "true")
                    .set("aria-controls", self.id.clone())
                    .set("aria-label", words.clone())
                    .put("aria-activedescendant", mood.at.as_deref().map(|at| self.row_id(at)))
                    .set("placeholder", words)
                    .set("autocomplete", "off")
                    .set("spellcheck", "false")
                    .set("value", mood.query.clone())
                    .on("input", act(Deed::Typed))
                    .on("keydown", act(Deed::Key)),
            ),
        )
    }

    fn list<'a, N>(&self, id: String, name: String, kids: impl IntoIterator<Item = Part<N>> + 'a) -> Part<N> {
        part("div", "ot-cx-list").set("id", id).set("role", "menu").set("aria-label", name).set("tabindex", "-1").on("keydown", act(Deed::Key)).add(part("span", "ot-cx-glow").set("aria-hidden", "true").set("role", "presentation").key("glow")).all(kids)
    }

    fn main_list<N>(&self, mood: &Mood, kids: Vec<N>) -> Part<N> {
        let name = self.name();
        if !mood.query.trim().is_empty() {
            let found = self.found(mood);
            let lead = found.iter().any(|(_, item, _)| item.icon.is_some() || item.check.is_some());
            let none = found.is_empty().then(|| part("div", "ot-cx-none").set("role", "presentation").say(self.speech.say(Word::None)).key("none"));
            let rows: Vec<Part<N>> = found.into_iter().map(|(key, item, trail)| self.row(mood, &key, item, &trail, lead)).chain(none).collect();
            return self.list(self.id.clone(), name, rows);
        }
        if mood.finger && !mood.path.is_empty() {
            let level = mood.level().to_string();
            let back = part("button", "ot-cx-row ot-cx-back")
                .set("type", "button")
                .set("role", "menuitem")
                .set("tabindex", "-1")
                .on("click", act(Deed::Back))
                .key("back")
                .add(sign("ot-cx-icon", icons::chevron_left()))
                .add(part("span", "ot-cx-words").add(part("span", "ot-cx-label").say(self.find(&level).map_or_else(|| self.speech.say(Word::Back), |item| self.told(&item.label, &mood.hit)))));
            let rows: Vec<Part<N>> = std::iter::once(back).chain(std::iter::once(part("div", "ot-cx-line").set("role", "separator").key("line"))).chain(self.rows(mood, &level)).collect();
            return self.list(self.id.clone(), name, rows).set("data-page", "").key(format!("page-{level}"));
        }
        let again = self.again(mood).map(|item| {
            let row = self.row(mood, "a", item, "", true);
            vec![part("div", "ot-cx-title").set("role", "presentation").say(self.speech.say(Word::Again)).key("again"), row, part("div", "ot-cx-line").set("role", "separator").key("after")]
        });
        let rows: Vec<Part<N>> = self.faces(mood).into_iter().chain(self.tiles(mood)).chain(again.into_iter().flatten()).chain(self.rows(mood, "")).collect();
        let mut list = self.list(self.id.clone(), name, rows);
        for kid in kids {
            list = list.add(Kid::Own(kid));
        }
        list
    }

    fn pie<N>(&self, mood: &Mood) -> Part<N> {
        let level = mood.level();
        let stops = self.stops(mood, level);
        let mut shapes = format!("<svg viewBox=\"-{RING} -{RING} {0} {0}\" aria-hidden=\"true\">", RING * 2.0);
        for (at, stop) in stops.iter().enumerate() {
            let item = self.find(&stop.key);
            let on = if mood.at.as_ref() == Some(&stop.key) { " ot-cx-hot" } else { "" };
            let bad = if item.is_some_and(|item| item.danger) { " ot-cx-bad" } else { "" };
            shapes += &format!("<path class=\"ot-cx-slice{bad}{on}\" d=\"{}\"/>", sector(at, stops.len()));
        }
        shapes += "</svg>";
        let chosen = mood.at.as_deref().and_then(|at| stops.iter().find(|stop| stop.key == at));
        let asked = mood.sure.is_some();
        let middle = if asked { self.speech.say(Word::Sure) } else { chosen.map(|stop| stop.label.clone()).unwrap_or_default() };
        let mut list = part("div", "ot-cx-pie").set("id", self.id.clone()).set("role", "menu").set("aria-label", self.name()).set("tabindex", "-1").key(format!("pie-{level}")).on("keydown", act(Deed::Key)).add(Kid::Draw(shapes));
        for (at, stop) in stops.iter().enumerate() {
            let Some(item) = self.find(&stop.key) else { continue };
            list = list.add(
                part("button", "ot-cx-bite")
                    .set("type", "button")
                    .set("id", stop.id.clone())
                    .set("role", "menuitem")
                    .set("tabindex", "-1")
                    .set("data-pie", at.to_string())
                    .when(item.off.is_some() || item.loading, "aria-disabled", "true")
                    .when(item.danger, "data-danger", "")
                    .when(!item.under.is_empty(), "aria-haspopup", "menu")
                    .when(mood.at.as_ref() == Some(&stop.key), "data-at", "")
                    .on("click", act(Deed::Pick(stop.key.clone())))
                    .on("pointermove", act(Deed::Over(stop.key.clone())))
                    .key(stop.key.clone())
                    .all(self.icon(item).or_else(|| Some(sign("ot-cx-icon", Visual::Text(crate::kit::initials(&stop.label))))))
                    .add(part("span", "ot-cx-bite-name").say(stop.label.clone())),
            );
        }
        list.main = true;
        part("div", "ot-cx-wheel").key(format!("wheel-{}", mood.turn)).add(list).add(part("span", "ot-cx-heart").set("aria-hidden", "true").when(asked, "data-sure", "").say(middle))
    }

    fn sub<N>(&self, mood: &Mood, depth: usize, key: &str) -> Part<N> {
        let name = self.find(key).map(|item| self.told(&item.label, &mood.hit)).unwrap_or_default();
        part("div", crate::tw("ot-cx-panel ot-cx-sub", self.panel_class.as_deref()))
            .set("data-depth", depth.to_string())
            .key(format!("sub-{key}"))
            .add(self.list(format!("{}-m", self.row_id(key)), name, self.rows(mood, key)))
    }

    fn panel<N>(&self, mood: &Mood, header: Option<N>, foot: Option<N>, kids: Vec<N>) -> Part<N> {
        let mut list = self.main_list(mood, kids);
        list.main = true;
        let radius = self.look.radius.map_or("", crate::Radius::class);
        let mut panel = part("div", crate::tw(&format!("ot-cx-panel ot-cx-main {radius}"), self.panel_class.as_deref()))
            .set("data-ox", if mood.far { "end" } else { "start" })
            .set("data-oy", if mood.low { "end" } else { "start" })
            .on("pointerleave", act(Deed::Out))
            .key(format!("panel-{}", mood.turn));
        panel = match header {
            Some(own) => panel.add(part("div", "ot-cx-head").key("own").add(Kid::Own(own))),
            None => panel.all(self.head(mood)),
        };
        panel = panel.all(self.find_box(mood)).add(list);
        match foot {
            Some(own) => panel.add(part("div", "ot-cx-foot").key("foot").add(Kid::Own(own))),
            None => panel,
        }
    }

    fn top<N>(&self, mood: &Mood, header: Option<N>, foot: Option<N>, kids: Vec<N>) -> Part<N> {
        let radial = self.radial();
        let mut top = part("div", "ot-cx-top")
            .set("id", format!("{}-top", self.id))
            .set("popover", if mood.finger { "manual" } else { "auto" })
            .set("data-ctx-layer", "")
            .set("data-on", mood.on.to_string())
            .on("toggle", act(Deed::Toggled))
            .key("top");
        if !mood.up {
            return top.set("hidden", "");
        }
        top = top
            .when(self.speech.rtl(), "dir", "rtl")
            .set("tabindex", "-1")
            .set("data-spot", match mood.spot {
                Spot::Point => "point",
                Spot::Thing => "thing",
                Spot::Area => "area",
            })
            .when(mood.finger, "data-hand", "")
            .when(mood.keys, "data-keys", "")
            .set("data-size", self.look.pick(["xs", "sm", "md", "lg", "xl"]));
        for name in ["contextmenu", "click", "pointerdown", "mousedown", "touchstart", "keydown", "dblclick", "pointermove", "pointerup"] {
            top = top.on(name, act(Deed::Still));
        }
        let mut veil = part("div", "ot-cx-veil").set("aria-hidden", "true").key("veil").on("click", act(Deed::Away)).on("mousedown", act(Deed::AwayDown)).on("wheel", act(Deed::Roll));
        if radial {
            veil = veil.set("data-shade", "").on("pointermove", act(Deed::Spin)).on("pointerup", act(Deed::SpinUp));
        }
        let said = if mood.sure.is_some() {
            self.speech.say(Word::Sure)
        } else if !mood.query.trim().is_empty() && self.found(mood).is_empty() {
            self.speech.say(Word::None)
        } else {
            String::new()
        };
        top = top.add(veil).add(part("span", "ot-cx-dot").set("aria-hidden", "true").key("dot"));
        top = if radial { top.add(self.pie(mood)) } else { top.add(self.panel(mood, header, foot, kids)) };
        if !mood.finger && !radial {
            top = top.all(mood.path.iter().enumerate().map(|(depth, key)| self.sub(mood, depth, key)));
        }
        top.add(part("span", "ot-cx-said").set("role", "status").key("said").say(said))
    }

    fn root<N>(&self) -> Part<N> {
        part("div", self.look.finish(&format!("relative min-w-0 [anchor-scope:all] ot-cx ot-cx-{} [--cx-d:0%] dark:[--cx-d:100%]", self.uid))).set("data-ctx-root", "").put("data-skin", self.skins())
    }

    fn placed<N>(&self, mood: &Mood, slots: Slots<N>) -> Part<N> {
        let mut seen = mood.clone();
        if !mood.up {
            seen.hit = self.hit(None, 0.0, 0.0);
            (seen.on, seen.up) = (true, true);
        }
        let mut top = part("div", "ot-cx-top").set("data-inline", "").set("data-on", "true").set("data-ctx-layer", "").set("data-size", self.look.pick(["xs", "sm", "md", "lg", "xl"])).when(self.speech.rtl(), "dir", "rtl").key("top");
        top = if self.radial() { top.add(self.pie(&seen)) } else { top.add(self.panel(&seen, slots.header, slots.foot, slots.kids)) };
        if !self.radial() {
            top = top.all(seen.path.iter().enumerate().map(|(depth, key)| self.sub(&seen, depth, key)));
        }
        self.root().add(part("style", "").key("css").say(ctx_css::SHEET)).add(part("style", "").key("own").say(self.style(&seen))).add(top)
    }

    pub fn draw<N>(&self, mood: &Mood, slots: Slots<N>) -> Part<N> {
        if self.inline() {
            return self.placed(mood, slots);
        }
        let speech = &self.speech;
        let boxed = slots.area.is_none();
        let area = match slots.area {
            Some(own) => Kid::Own(own),
            None => {
                let both = part("div", BOX);
                Kid::Part(match &self.hint {
                    Some(hint) => both.say(hint),
                    None => both.add(part("span", "[@media(pointer:coarse)]:hidden").say(speech.say(Word::Hint))).add(part("span", "hidden [@media(pointer:coarse)]:inline").say(speech.say(Word::Hold))),
                })
            }
        };
        let mut holder = part("div", self.area_classes()).set("id", self.area_id()).set("data-cx-area", "").set("tabindex", if self.focusable && !self.off { "0" } else { "-1" });
        if self.focusable && !self.off {
            holder = holder.set("role", "group").set("aria-label", if boxed { self.hint.clone().unwrap_or_else(|| speech.say(Word::Hint)) } else { self.name() });
        }
        if !self.off {
            if !mood.free {
                holder = holder.on("contextmenu", act(Deed::Menu(None)));
            }
            holder = holder.on("touchstart", act(Deed::Touch(None)));
            if mood.holding || mood.finger {
                holder = holder.on("touchmove", act(Deed::Slide)).on("touchend", act(Deed::Lift)).on("touchcancel", act(Deed::Lift));
            }
            if self.focusable || !self.things.is_empty() {
                holder = holder.on("keydown", act(Deed::AreaKey)).on("focus", act(Deed::Near(None)));
            }
        }
        let button = |up: bool| {
            part::<N>("button", "")
                .set("type", "button")
                .set("id", self.lift_id(up))
                .set("tabindex", "-1")
                .set("aria-label", self.name())
                .set("popovertarget", format!("{}-top", self.id))
                .set("popovertargetaction", if up { "show" } else { "hide" })
        };
        let mut root = self.root().add(holder.key("area").add(area));
        if !self.off {
            root = root.add(part("span", "").set("hidden", "").key("lifts").on("click", act(Deed::Still)).add(button(true)).add(button(false)));
            if mood.up || mood.holding {
                root = root.add(part("style", "").key("css").say(ctx_css::SHEET)).add(part("style", "").key("own").say(self.style(mood)));
            }
            if mood.rise && mood.up {
                root = root.add(part("div", "ot-cx-dim").set("aria-hidden", "true").set("data-on", mood.on.to_string()).key("dim"));
            }
            root = root.add(self.top(mood, slots.header, slots.foot, slots.kids));
        }
        root
    }
}
