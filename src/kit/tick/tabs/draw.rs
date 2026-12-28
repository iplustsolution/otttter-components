use super::super::tabs_css::{panels, tints, SHEET};
use super::super::{part, sign, themed, Act, Kid, Part};
use super::words::{word, TabWord};
use super::{Deed, Kit, Mood, TabItem};
use crate::kit::dock::words::{word as dock_word, DockWord};
use crate::kit::many_css::hue;
use crate::kit::{cx, initials};
use crate::{icons, Color, Variant};

pub struct Slots<N> {
    pub kids: Vec<N>,
    pub start: Option<N>,
    pub end: Option<N>,
}

fn act(deed: Deed) -> Act {
    Act::Tabs(deed)
}

fn glyph<N>(item: &TabItem, needed: bool) -> Option<Part<N>> {
    if item.loading {
        return Some(sign("ot-ix-i ot-ix-wait", icons::loader_circle()));
    }
    if item.avatar.is_some() || item.photo.is_some() {
        let name = item.avatar.clone().unwrap_or_else(|| item.label.clone());
        let tone = Color::from_text(&name).tone();
        let photo = item.photo.as_deref().and_then(crate::kit::menu::address);
        return Some(
            part("span", cx(&["ot-ix-i ot-ix-face", tone.fill_soft, tone.ink]))
                .set("aria-hidden", "true")
                .say(initials(&name))
                .all(photo.map(|src| part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async"))),
        );
    }
    match item.icon.clone() {
        Some(icon) => Some(
            part("span", "ot-ix-i")
                .set("aria-hidden", "true")
                .add(part("span", "").when(item.on_icon.is_some(), "data-rest", "").add(Kid::from(icon)))
                .all(item.on_icon.clone().map(|icon| part("span", "").set("data-full", "").add(Kid::from(icon)))),
        ),
        None => needed.then(|| part("span", "ot-ix-i ot-ix-first").set("aria-hidden", "true").say(initials(&item.label))),
    }
}

impl Kit {
    fn close_button<N>(&self, at: usize, item: &TabItem) -> Part<N> {
        part("button", "ot-ix-x")
            .set("type", "button")
            .set("aria-label", format!("{} {}", word(self.lang.as_deref(), TabWord::Close), item.label))
            .on("click", act(Deed::Close(at)))
            .add(sign("", icons::x()))
    }

    fn tab<N>(&self, mood: &Mood, open: Option<usize>, at: usize, item: &TabItem, has_panel: bool) -> Part<N> {
        let silent = item.silent();
        let link = item.href.is_some();
        let word_id = format!("{}-word-{at}", self.id);
        let told = item.told(dock_word(self.lang.as_deref(), DockWord::New));
        let mut tab = part(if link { "a" } else { "div" }, crate::tw("ot-ix-t", self.tab_class.as_deref()))
            .set("id", format!("{}-tab-{at}", self.id))
            .set("data-at", at.to_string())
            .key(format!("tab {}", item.id))
            .when(silent, "data-off", "")
            .put("title", item.why.clone().or_else(|| self.has("icons").then(|| item.label.clone())));
        if link {
            let known = self.tied || self.items.iter().any(|item| item.active);
            let on = if self.tied { open == Some(at) } else { item.active };
            tab = tab
                .put("href", item.address().filter(|_| !silent))
                .when(silent, "role", "link")
                .when(silent, "aria-disabled", "true")
                .when(silent, "tabindex", "-1")
                .when(item.external && !silent, "target", "_blank")
                .when(item.external && !silent, "rel", "noopener noreferrer")
                .put("aria-current", known.then(|| if on { "page" } else { "false" }.to_string()));
            if !silent && (self.live || item.run.is_some()) {
                tab = tab.on("click", act(Deed::Press(at)));
            }
        } else {
            let mut input = part("input", "ot-ix-in")
                .set("type", "radio")
                .set("id", self.input_id(at))
                .set("name", self.id.clone())
                .set("value", item.id.clone())
                .set("checked", (open == Some(at)).to_string())
                .set("aria-labelledby", word_id.clone())
                .when(silent, "disabled", "")
                .when(item.loading, "aria-busy", "true")
                .when(has_panel, "aria-controls", &self.panel_id(at));
            if self.live || item.run.is_some() {
                input = input.on("change", act(Deed::Press(at)));
            }
            if self.live {
                input = input.on("keydown", act(Deed::Key(at)));
            }
            tab = tab.add(input);
        }
        let words = part("span", "ot-ix-w")
            .set("id", word_id)
            .add(part("span", "ot-ix-l").say(item.label.clone()))
            .all(item.hint.clone().map(|hint| part("small", "").say(hint)))
            .all((!told.is_empty()).then(|| part("span", "sr-only").say(format!(", {}", told.join(", ")))));
        let news = match item.count() {
            Some(count) => Some(part("span", "ot-ix-n").set("aria-hidden", "true").key(format!("n{count}")).say(count)),
            None => item.dot.then(|| part("span", "ot-ix-n").set("aria-hidden", "true").set("data-dot", "").key("dot")),
        };
        let beats = self.every > 0.0 && !mood.still && open == Some(at) && !link;
        tab.all(glyph(item, self.has("icons")))
            .add(words)
            .all(news)
            .all((self.closes() && !link).then(|| self.close_button(at, item)))
            .all(item.progress.map(|percent| part("i", "ot-ix-done").set("aria-hidden", "true").set("style", format!("--ix-done:{}%", percent.clamp(0.0, 100.0).round()))))
            .all(beats.then(|| part("i", "ot-ix-beat").set("aria-hidden", "true").key(format!("beat{at}")).on("animationend", act(Deed::Next))))
    }

    pub fn draw<N>(&self, mood: &Mood, now: Option<usize>, slots: Slots<N>) -> Part<N> {
        let open = self.open(mood, now);
        let travels = self.travels();
        let count = slots.kids.len();
        let shown: Vec<usize> = (0..self.items.len()).filter(|at| !mood.shut.contains(&self.items[*at].id)).collect();
        let name = self.label.clone().unwrap_or_else(|| dock_word(self.lang.as_deref(), DockWord::Tabs).to_string());
        let upright = matches!(self.side(), "left" | "right");
        let row = part("div", crate::tw("ot-ix-row", self.list_class.as_deref()))
            .put("role", (!travels).then(|| "radiogroup".to_string()))
            .put("aria-label", (!travels).then(|| name.clone()))
            .put("aria-orientation", (!travels).then(|| if upright { "vertical" } else { "horizontal" }.to_string()))
            .all((self.mark() != "none").then(|| part("i", "ot-ix-m").set("aria-hidden", "true").key("mark")))
            .all(shown.iter().map(|at| self.tab(mood, open, *at, &self.items[*at], *at < count)));
        let adds = self.onadd.as_ref().map(|_| {
            part("button", "ot-ix-add")
                .set("type", "button")
                .set("aria-label", self.add.clone().unwrap_or_else(|| word(self.lang.as_deref(), TabWord::Add).to_string()))
                .on("click", act(Deed::Add))
                .add(sign("", icons::plus()))
        });
        let bar = part(if travels { "nav" } else { "div" }, "ot-ix-bar")
            .put("aria-label", travels.then_some(name))
            .all(slots.start.map(|start| part("div", "ot-ix-start").add(Kid::Own(start))))
            .add(row)
            .all(adds)
            .all(slots.end.map(|end| part("div", "ot-ix-end").add(Kid::Own(end))));
        let mut body = part("div", "ot-ix-body");
        if self.live && self.has("swipe") {
            body = body
                .set("data-swipe", "")
                .on("pointerdown", act(Deed::Down))
                .on("pointerup", act(Deed::Up))
                .on("pointercancel", act(Deed::Lost));
        }
        if travels {
            body = body.all(slots.kids.into_iter().map(Kid::Own));
        } else {
            body = body.all(slots.kids.into_iter().enumerate().filter(|(at, _)| shown.contains(at)).map(|(at, kid)| {
                part("div", crate::tw("ot-ix-p", self.panel_class.as_deref()))
                    .set("id", self.panel_id(at))
                    .set("data-at", at.to_string())
                    .set("role", "group")
                    .set("tabindex", "0")
                    .set("aria-labelledby", format!("{}-word-{at}", self.id))
                    .key(format!("panel {}", self.items[at].id))
                    .add(Kid::Own(kid))
            }));
        }
        let tinted: Vec<(usize, &str)> = self.items.iter().enumerate().filter_map(|(at, item)| item.color.map(|color| (at, hue(color)))).filter(|(_, name)| *name != "ink").collect();
        let rules = [
            themed(SHEET),
            if travels { String::new() } else { panels(&self.uid, count, self.has("steady")) },
            tints(&self.uid, &tinted),
        ];
        let paint = match self.look.variant {
            Some(Variant::Gradient) => Some("gradient"),
            Some(Variant::Dashed) => Some("dashed"),
            _ => None,
        };
        let mut root = part("div", self.class())
            .set("id", self.id.clone())
            .set("data-size", self.look.pick(["xs", "sm", "md", "lg", "xl"]))
            .set("data-style", self.style())
            .set("data-mark", self.mark())
            .set("data-side", self.side())
            .set("data-words", self.words())
            .set("data-move", self.motion())
            .put("data-round", self.look.radius.map(|radius| radius.pick(["0", "sm", "md", "lg", "xl", "full"]).to_string()))
            .put("data-paint", paint.map(Into::into))
            .put("data-skin", self.skin().map(Into::into))
            .put("data-align", self.align.clone())
            .put("dir", self.mirrored().then(|| "rtl".to_string()))
            .when(self.colored() || !tinted.is_empty(), "data-tint", "")
            .when(mood.back, "data-back", "")
            .put("style", (self.every > 0.0).then(|| format!("--ix-every:{}s", self.every)));
        for (word, name) in [("full", "data-full"), ("wrap", "data-wrap"), ("steady", "data-steady"), ("arrows", "data-arrows"), ("sticky", "data-sticky")] {
            root = root.when(self.has(word), name, "");
        }
        root.main = true;
        root.add(part("style", "").add(Kid::Text(rules.concat()))).add(bar).all((count > 0).then_some(body))
    }
}
