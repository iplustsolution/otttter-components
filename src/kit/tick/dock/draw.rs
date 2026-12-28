use super::super::{part, sign, Act, Kid, Part};
use super::words::DockWord;
use super::{Deed, Kit, Lane, Mood, TabItem};
use crate::kit::dock_css::{tints, SHEET};
use crate::kit::many_css::hue;
use crate::kit::nav::accent;
use crate::kit::{cx, initials};
use crate::{icons, Color};

const ARC: usize = 5;

pub struct Slots<N> {
    pub kids: Vec<N>,
    pub above: Option<N>,
}

fn act(deed: Deed) -> Act {
    Act::Dock(deed)
}

fn ring<N>(percent: f64) -> Part<N> {
    let done = percent.clamp(0.0, 100.0).round();
    let circle = "cx=\"18\" cy=\"18\" r=\"15.9155\"";
    part("span", "ot-bt-ring").set("aria-hidden", "true").add(Kid::Draw(format!(
        "<svg viewBox=\"0 0 36 36\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.6\" aria-hidden=\"true\"><circle {circle} opacity=\".2\"/><circle {circle} stroke-linecap=\"round\" stroke-dasharray=\"{done} 100\" transform=\"rotate(-90 18 18)\"/></svg>"
    )))
}

fn face<N>(item: &TabItem) -> Part<N> {
    let name = item.avatar.clone().unwrap_or_else(|| item.label.clone());
    let tone = Color::from_text(&name).tone();
    let photo = item.photo.as_deref().and_then(crate::kit::menu::address);
    part("span", cx(&["ot-bt-face", tone.fill_soft, tone.ink]))
        .set("aria-hidden", "true")
        .say(initials(&name))
        .all(photo.map(|src| part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async")))
}

fn glyph<N>(item: &TabItem) -> Part<N> {
    let mut glyph = part("span", "ot-bt-g");
    if item.loading {
        glyph = glyph.add(sign("ot-bt-ic ot-bt-wait", icons::loader_circle()));
    } else if item.avatar.is_some() || item.photo.is_some() {
        glyph = glyph.add(face(item));
    } else if let Some(icon) = item.icon.clone() {
        glyph = glyph.add(sign("ot-bt-ic", icon).when(item.on_icon.is_some(), "data-rest", "")).all(item.on_icon.clone().map(|icon| sign("ot-bt-ic", icon).set("data-full", "")));
    } else {
        glyph = glyph.add(sign("ot-bt-ic ot-bt-word", initials(&item.label)));
    }
    glyph = glyph.all(item.progress.map(ring));
    match item.count() {
        Some(count) => glyph.add(part("span", "ot-bt-n").set("aria-hidden", "true").key(format!("n{count}")).say(count)),
        None if item.dot => glyph.add(part("span", "ot-bt-n").set("aria-hidden", "true").set("data-dot", "").key("dot")),
        None => glyph,
    }
}

impl Kit {
    fn tab<N>(&self, lane: Lane, at: usize, item: &TabItem, lit: Option<bool>, armed: bool) -> Part<N> {
        let silent = item.silent();
        let link = item.href.is_some();
        let href = item.address().filter(|_| !silent && !armed);
        let outside = link && item.external && !silent;
        let panel = match lane {
            Lane::Fan => Some(self.fan_id()),
            Lane::Hold(of) => Some(self.hold_id(of)),
            Lane::Row if at >= self.shown() => Some(self.sheet_id()),
            _ => None,
        };
        let rows = matches!(lane, Lane::Hold(_));
        let holds = lane == Lane::Row && panel.is_none() && self.holds(item);
        let tint = item.color.map_or("", |color| accent(Some(color)));
        let own = if lane == Lane::Row { self.item_class.as_deref() } else { None };
        let mut tab = part(if link { "a" } else { "button" }, crate::tw(&cx(&["ot-bt-i", tint]), own))
            .set("id", self.tab_id(lane, at))
            .when(!link, "type", "button")
            .put("href", href)
            .when(link && silent, "role", "link")
            .when(link && silent, "tabindex", "-1")
            .when(outside, "target", "_blank")
            .when(outside, "rel", "noopener noreferrer")
            .put("aria-current", lit.map(|on| if on { "page" } else { "false" }.to_string()))
            .when(silent, "aria-disabled", "true")
            .when(item.loading, "aria-busy", "true")
            .put("title", item.why.clone())
            .when(item.color.is_some(), "data-tint", "")
            .when(armed, "data-armed", "");
        if lane == Lane::Row {
            tab = tab.set("data-tab", at.to_string());
        }
        if let Some(panel) = panel.as_ref().filter(|_| !link && !silent) {
            tab = tab.set("popovertarget", panel.clone()).set("popovertargetaction", "hide");
        }
        if !silent && (self.live || item.run.is_some() || (panel.is_some() && link)) {
            tab = tab.on("click", act(Deed::Press(lane, at)));
        }
        if self.live && lane == Lane::Row && panel.is_none() {
            tab = tab.on("keydown", act(Deed::Key(at)));
        }
        if holds {
            tab = tab
                .set("data-hold", at.to_string())
                .set("aria-description", self.say(DockWord::Hold))
                .on("pointerdown", act(Deed::Down(at)))
                .on("pointerup", act(Deed::Up(at)))
                .on("pointercancel", act(Deed::Lost(true)))
                .on("pointerleave", act(Deed::Lost(false)))
                .on("contextmenu", act(Deed::Menu(at)));
        }
        let mut words = part("span", "ot-bt-t").add(part("span", "").say(item.label.clone()));
        if rows {
            words = words.all(item.hint.clone().map(|hint| part("small", "").say(hint)));
        }
        let told = item.told(self.say(DockWord::New));
        tab.when(rows && at == 0, "autofocus", "")
            .add(glyph(item))
            .add(words)
            .all((!told.is_empty()).then(|| part("span", "sr-only").say(format!(", {}", told.join(", ")))))
    }

    fn go<N>(&self, action: &TabItem) -> Part<N> {
        let opens = !self.actions.is_empty() && !action.silent();
        let link = action.href.is_some() && !opens;
        let icon = action.icon.clone().unwrap_or_else(|| icons::plus().into());
        let told = action.told(self.say(DockWord::New));
        let mut go = part(if link { "a" } else { "button" }, crate::tw("ot-bt-go", Some(action.color.map_or("", |color| accent(Some(color))))))
            .set("id", self.tab_id(Lane::Go, 0))
            .when(!link, "type", "button")
            .put("href", action.address().filter(|_| link && !action.silent()))
            .when(link && action.silent(), "role", "link")
            .when(link && action.silent(), "tabindex", "-1")
            .when(link && action.external, "target", "_blank")
            .when(link && action.external, "rel", "noopener noreferrer")
            .when(action.silent(), "aria-disabled", "true")
            .when(action.loading, "aria-busy", "true")
            .when(action.color.is_some(), "data-tint", "")
            .put("title", action.why.clone());
        if opens {
            go = go.set("popovertarget", self.fan_id()).set("aria-controls", self.fan_id());
        } else if !action.silent() && (self.live || action.run.is_some()) {
            go = go.on("click", act(Deed::Press(Lane::Go, 0)));
        }
        let face = if action.loading { sign("ot-bt-ic ot-bt-wait", icons::loader_circle()) } else { sign("ot-bt-ic", icon).when(opens, "data-shut", "") };
        go.add(face)
            .all(opens.then(|| sign("ot-bt-ic", icons::x()).set("data-open", "")))
            .all(action.count().map(|count| part("span", "ot-bt-n").set("aria-hidden", "true").say(count)))
            .add(part("span", "sr-only").say(std::iter::once(action.label.clone()).chain(told).collect::<Vec<_>>().join(", ")))
    }

    fn fan<N>(&self, name: &str) -> Part<N> {
        let count = self.actions.len();
        let arc = count <= ARC;
        part("div", if arc { "ot-bt-fan" } else { "ot-bt-sheet" })
            .set("id", self.fan_id())
            .set("popover", "auto")
            .set("role", "group")
            .set("aria-label", name)
            .set("data-count", count.to_string())
            .when(!arc, "data-from", "go")
            .key("fan")
            .all(self.actions.iter().enumerate().map(|(at, item)| self.tab(Lane::Fan, at, item, None, false).set("data-spot", at.to_string())))
    }

    fn sheet<N>(&self, mood: &Mood, now: Option<usize>, name: &str) -> Part<N> {
        part("div", "ot-bt-sheet")
            .set("id", self.sheet_id())
            .set("popover", "auto")
            .set("role", "group")
            .set("aria-label", name)
            .set("data-from", "more")
            .key("sheet")
            .all(self.items.iter().enumerate().skip(self.shown()).map(|(at, item)| self.tab(Lane::Row, at, item, self.lit(mood, now, at), false)))
    }

    fn more<N>(&self, name: &str, lit: bool) -> Part<N> {
        let news = self.items.iter().skip(self.shown()).any(|item| item.dot || item.count().is_some());
        let sign = TabItem { icon: Some(icons::ellipsis().into()), dot: news, ..super::tabitem(name) };
        let mut more = part("button", crate::tw("ot-bt-i ot-bt-more", self.item_class.as_deref()))
            .set("id", self.more_id())
            .set("type", "button")
            .set("popovertarget", self.sheet_id())
            .set("aria-controls", self.sheet_id())
            .when(lit, "aria-current", "true");
        if self.live {
            more = more.on("keydown", act(Deed::Key(self.shown())));
        }
        more.add(glyph(&sign))
            .add(part("span", "ot-bt-t").add(part("span", "").say(name)))
            .all(news.then(|| part("span", "sr-only").say(format!(", {}", self.say(DockWord::New)))))
    }

    fn held<N>(&self, of: usize, item: &TabItem) -> Part<N> {
        part("div", "ot-bt-menu")
            .set("id", self.hold_id(of))
            .set("popover", "auto")
            .set("role", "group")
            .set("aria-label", item.label.clone())
            .set("data-for", of.to_string())
            .key(format!("held{of}"))
            .all(item.hold.iter().enumerate().map(|(at, row)| self.tab(Lane::Hold(of), at, row, None, false)))
    }

    fn pull<N>(&self, panel: &str, open: bool) -> Part<N> {
        part("button", "")
            .set("type", "button")
            .set("id", format!("{panel}-{}", if open { "open" } else { "shut" }))
            .set("tabindex", "-1")
            .set("popovertarget", panel)
            .set("popovertargetaction", if open { "show" } else { "hide" })
    }

    pub fn draw<N>(&self, mood: &Mood, now: Option<usize>, slots: Slots<N>) -> Part<N> {
        let more = self.more.clone().unwrap_or_else(|| self.say(DockWord::More).to_string());
        let holds: Vec<usize> = (0..self.shown()).filter(|at| self.holds(&self.items[*at])).collect();
        let hidden = (self.shown()..self.items.len()).any(|at| self.lit(mood, now, at) == Some(true));
        let kids = !slots.kids.is_empty();
        let mut tabs: Vec<Kid<N>> = self.items.iter().enumerate().take(self.shown()).map(|(at, item)| self.tab(Lane::Row, at, item, self.lit(mood, now, at), mood.armed == Some(at)).into()).collect();
        tabs.extend(slots.kids.into_iter().map(Kid::Own));
        if self.folds() {
            tabs.push(self.more(&more, hidden).into());
        }
        if let Some(action) = &self.action {
            let middle = if self.docked() || self.has("rail") { tabs.len() } else { tabs.len().div_ceil(2) };
            tabs.insert(middle, self.go(action).into());
        }
        let mark = self.mark();
        let glides = mark != "none";
        let row = part("div", self.list_classes(kids))
            .all(glides.then(|| part("i", "ot-bt-m ot-bt-tail").set("aria-hidden", "true")))
            .all(glides.then(|| part("i", "ot-bt-m").set("aria-hidden", "true")))
            .all(tabs);
        let away = if !(mood.away || self.away) {
            None
        } else if self.has("shrink") {
            Some("shrink")
        } else {
            Some("hide")
        };
        let tinted: Vec<(usize, &str)> = self.items.iter().enumerate().take(self.shown()).filter_map(|(at, item)| item.color.map(|color| (at, hue(color)))).filter(|(_, name)| *name != "ink").collect();
        let mut nav = part("nav", self.class())
            .set("aria-label", self.label.clone().unwrap_or_else(|| self.say(DockWord::Tabs).to_string()))
            .set("id", self.id.clone())
            .set("data-hue", self.look.color.map_or("ink", hue))
            .set("data-size", self.look.pick(["xs", "sm", "md", "lg", "xl"]))
            .set("data-mark", mark)
            .set("data-labels", self.labels())
            .set("data-ease", self.motion())
            .put("data-paint", self.skin().is_none().then(|| self.paint().to_string()))
            .put("data-skin", self.skin().map(Into::into))
            .put("data-away", away.map(Into::into))
            .put("dir", self.mirrored().then(|| "rtl".to_string()))
            .when(self.docked(), "data-dock", "")
            .when(self.has("rail") && !self.docked(), "data-rail", "")
            .when(self.has("typing"), "data-typing", "");
        nav.main = true;
        let mut panels: Vec<Part<N>> = Vec::new();
        let mut pulls: Vec<Part<N>> = Vec::new();
        if self.folds() {
            panels.push(self.sheet(mood, now, &more));
            pulls.push(self.pull(&self.sheet_id(), false));
        }
        if let Some(action) = self.action.as_ref().filter(|action| !self.actions.is_empty() && !action.silent()) {
            panels.push(self.fan(&action.label));
            pulls.push(self.pull(&self.fan_id(), false));
        }
        for at in &holds {
            panels.push(self.held(*at, &self.items[*at]));
            pulls.push(self.pull(&self.hold_id(*at), true));
            pulls.push(self.pull(&self.hold_id(*at), false));
        }
        nav.add(part("style", "").add(Kid::Text([SHEET, &tints(&self.uid, &tinted, &holds)].concat())))
            .all(slots.above.map(|above| part("div", "ot-bt-above").add(Kid::Own(above))))
            .add(row)
            .all(self.beside.as_ref().map(|item| part("div", "ot-bt-side").add(self.tab(Lane::Side, 0, item, None, false))))
            .all(panels)
            .all((!pulls.is_empty()).then(|| part("span", "").set("hidden", "").key("pulls").all(pulls)))
    }
}
