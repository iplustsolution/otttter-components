use super::live::{Deed, Kit, ModalEnd, Mood};
use super::words::{rtl, say};
use super::{Modal, ModalStep, PLACES, SKINS, WAYS};
use crate::kit::area::safe;
use crate::kit::card::art::{art, ARTS};
use crate::kit::many_css::hue;
use crate::kit::overlay::button_look;
use crate::kit::scenery;
use crate::kit::tick::modal_css::{sheet, SHADE, STAGE};
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::{cx, FOCUS_RING};
use crate::{tw, Color, Look, Radius, Variant, Visual};

const TICK: &str = "<svg viewBox=\"0 0 52 52\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"3.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"26\" cy=\"26\" r=\"23\"/><path d=\"M16.5 27l6.8 6.8 12.6-14\"/></svg>";
const CLOCK: &str = "<svg viewBox=\"0 0 44 44\" fill=\"none\" aria-hidden=\"true\"><circle cx=\"22\" cy=\"22\" r=\"20\"/><circle cx=\"22\" cy=\"22\" r=\"20\"/></svg>";

fn act(deed: Deed) -> Act {
    Act::Modal(deed)
}

fn icon<N>(icon: crate::icons::Icon) -> Kid<N> {
    Kid::from(Visual::from(icon))
}

fn media_source(address: Option<String>) -> Option<String> {
    let clean: String = address?.trim().chars().filter(|c| !c.is_control()).collect();
    let low = clean.to_ascii_lowercase();
    let picture = low.starts_with("data:image/") && !low.starts_with("data:image/svg");
    let refused = ["javascript:", "vbscript:", "data:"].iter().any(|start| low.starts_with(start)) && !picture;
    (!clean.is_empty() && !refused).then_some(clean)
}

pub fn measure(text: &str) -> Option<String> {
    let text = text.trim().to_ascii_lowercase();
    let split = text.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let number: f64 = number.parse().ok()?;
    let unit = if unit.is_empty() { "px" } else { unit };
    (number > 0.0 && number < 10_000.0 && ["px", "rem", "em", "%", "vw", "ch"].contains(&unit)).then(|| format!("{number}{unit}"))
}

fn clock(left: i64) -> String {
    let left = left.max(0);
    if left < 60 {
        left.to_string()
    } else {
        format!("{}:{:02}", left / 60, left % 60)
    }
}

pub fn caps(keys: &str, apple: bool) -> Vec<String> {
    keys.split('+')
        .map(|key| match (key.trim(), apple) {
            ("mod" | "cmd" | "meta", true) => "⌘".into(),
            ("mod" | "ctrl" | "control", _) => if apple { "⌃".into() } else { "Ctrl".into() },
            ("shift", _) => "⇧".into(),
            ("alt" | "option", true) => "⌥".into(),
            ("alt" | "option", false) => "Alt".into(),
            ("enter" | "return", _) => "↵".into(),
            ("escape" | "esc", _) => "Esc".into(),
            (key, _) => key.chars().next().into_iter().flat_map(char::to_uppercase).chain(key.chars().skip(1)).collect(),
        })
        .collect()
}

fn still<N>(part: &mut Part<N>) {
    part.acts.clear();
    if matches!(part.tag, "button" | "a") {
        part.tag = "span";
        part.attrs.retain(|(name, _)| matches!(*name, "class" | "data-ml-spot"));
        part.attrs.push(("data-ml-still", String::new()));
    }
    for kid in &mut part.kids {
        if let Kid::Part(inner) = kid {
            still(inner);
        }
    }
}

struct Way<'a> {
    kit: &'a Kit,
    mood: &'a Mood,
    live: bool,
    bound: bool,
}

impl Way<'_> {
    fn shuts<N>(&self, part: Part<N>, end: ModalEnd) -> Part<N> {
        self.aims(if self.live { part.on("click", act(Deed::Leave(end))) } else { part })
    }

    fn aims<N>(&self, part: Part<N>) -> Part<N> {
        if self.bound || self.kit.guarded || self.kit.busy || (self.live && self.kit.done) {
            part
        } else {
            part.set("popovertarget", self.kit.id.clone()).set("popovertargetaction", "hide")
        }
    }
}

impl<N> Modal<N> {
    fn word(&self, given: &Option<String>, key: &str) -> String {
        given.clone().unwrap_or_else(|| say(self.lang.as_deref(), key).to_string())
    }

    fn place(&self) -> &'static str {
        PLACES.into_iter().find(|name| self.has(name)).unwrap_or("usual")
    }

    fn measure(&self) -> &'static str {
        ["full", "wide", "fit"].into_iter().find(|name| self.has(name)).unwrap_or(self.look.pick(["xs", "sm", "md", "lg", "xl"]))
    }

    fn dangerous(&self) -> bool {
        matches!(self.look.color, Some(Color::Danger | Color::Red | Color::Rose))
    }

    fn quiet_look(&self, variant: Variant) -> String {
        button_look(&Look { size: self.look.size, radius: self.look.radius, ..Look::default() }, Some(Color::Default), variant, None)
    }

    pub fn draw(mut self, kit: &Kit, mood: &Mood, live: bool) -> Part<N> {
        let bound = kit.bound.is_some();
        let framed = self.has("framed") && !bound;
        let live = live && !framed;
        let seen = self.title.clone().or_else(|| self.label.clone()).unwrap_or_else(|| self.word(&None, "dialog"));
        let way = Way { kit, mood, live, bound };
        let shown = kit.shown(mood);
        let (place, id) = (self.place(), kit.id.clone());
        let skin = SKINS.into_iter().find(|name| self.has(name));
        let round = self.look.radius.map(|radius: Radius| radius.pick(["none", "sm", "md", "lg", "xl", "full"]));
        let own = self.panel_class.as_deref().is_some_and(|class| class.split(' ').any(|word| word.starts_with("bg-")));
        let width = self.width.as_deref().and_then(measure);
        let titled = self.title.as_ref().map(|_| format!("{id}-title"));
        let told = self.text.as_ref().map(|_| format!("{id}-text"));
        let name = titled.is_none().then(|| self.word(&self.label, "dialog"));
        let takes = self.has("takes");
        let firm = kit.persistent || kit.busy;

        let steps = self.steps.take().map(|steps| steps.0).unwrap_or_default();
        let many = steps.len();
        let at = kit.at(mood);
        let kids = std::mem::take(&mut self.kids);
        let hollow = kids.is_empty() && steps.is_empty() && !self.is_loading();
        let gate = steps.get(at).map(|step| (step.yes.clone(), step.ready));
        let names: Vec<String> = steps.iter().map(|step| step.title.clone()).collect();
        let picture = self.media_part();
        let covered = picture.is_some();
        let head = self.head(&way, at, many);
        let line = if many > 1 { self.steps_line(&way, &names, at) } else { None };
        let body = self.body(&way, kids, steps, at, titled.is_some());
        let error = self.error.take().filter(|text| !text.is_empty()).or_else(|| mood.why.clone());
        let error = error.map(|text| {
            part("p", "ot-ml-err").set("role", "alert").key(format!("{}{text}", mood.shakes)).add(part("span", "").set("aria-hidden", "true").add(icon(crate::icons::alert()))).add(part("span", "").say(text))
        });
        let foot = self.foot(&way, gate, at, many);
        let done = kit.done.then(|| {
            let text = self.word(&self.done_text, "saved");
            part("div", "ot-ml-done").set("role", "status").add(part("span", "ot-ml-tick").add(Kid::Draw(TICK.into()))).add(part("b", "").say(text))
        });
        let ask = (kit.guard && live).then(|| self.ask(&way));
        let aside = self.aside.take().map(|aside| part("div", tw("ot-ml-aside", self.aside_class.as_deref())).add(Kid::Own(aside)));
        let split = aside.is_some();

        let main = part("div", "ot-ml-main").all(picture).add(head).all(line).all(body).all(error);
        let card = part("div", "ot-ml-card").when(mood.asks.is_some(), "inert", "").all(aside).add(main);
        let grip = if firm || matches!(place, "center" | "corner") {
            None
        } else {
            let word = self.word(&None, if live && self.has("swipe") { "drag" } else { "close" });
            Some(way.shuts(part("button", "ot-ml-grip").set("type", "button").set("tabindex", "-1").set("aria-label", word), ModalEnd::Close))
        };
        let trayed = foot.is_some() && !self.has("plain") && !own;
        let panel = part("div", tw("ot-ml-panel", self.panel_class.as_deref())).all(grip).add(card).all(foot).all(done).all(ask);
        let veil = if firm {
            part("div", "ot-ml-shade").set("aria-hidden", "true").set("data-ml-firm", "")
        } else {
            way.shuts(part("button", "ot-ml-shade").set("type", "button").set("tabindex", "-1").set("aria-hidden", "true"), ModalEnd::Outside)
        };
        let veil = (place != "corner" && !framed).then_some(veil);

        let mut root = part("div", self.look.finish(SHADE))
            .set("id", id.clone())
            .set("role", "dialog")
            .when(place != "corner" && !framed, "aria-modal", "true")
            .put("aria-labelledby", titled)
            .put("aria-label", name)
            .put("aria-describedby", told)
            .put("lang", self.lang.clone())
            .when(rtl(self.lang.as_deref()), "dir", "rtl")
            .set("data-ml", place)
            .set("data-ml-size", self.measure())
            .put("data-ml-round", round.map(Into::into))
            .put("data-ml-skin", skin.map(Into::into))
            .put("data-ml-w", width)
            .when(trayed, "data-ml-tray", "")
            .when(own, "data-ml-own", "")
            .when(split, "data-ml-split", "")
            .when(covered, "data-ml-cover", "")
            .when(hollow, "data-ml-hollow", "")
            .when(self.has("blur"), "data-ml-blur", "")
            .when(self.has("resize"), "data-ml-resize", "")
            .when(self.has("tall"), "data-ml-tall", "")
            .when(self.has("stacked"), "data-ml-stacked", "")
            .when(self.has("centered"), "data-ml-centered", "")
            .when(live && self.has("swipe") && !firm, "data-ml-swipe", "")
            .when(live && self.has("drag"), "data-ml-drag", "")
            .when(mood.grip.is_some(), "data-ml-held", "")
            .when(mood.asks.is_some(), "data-ml-asks", "")
            .when((takes || bound) && !framed, "tabindex", "-1");
        root = match bound {
            _ if framed => root.set("data-ml-framed", "").set("inert", ""),
            true => root.set("data-open", shown.to_string()).when(shown && mood.quiet, "hidden", ""),
            false => root.set("popover", if kit.manual() != mood.flip { "manual" } else { "auto" }).when(takes, "autofocus", ""),
        };
        if mood.moved != (0.0, 0.0) {
            root = root.set("data-ml-moved", format!("{:.0}:{:.0}", mood.moved.0, mood.moved.1));
        }
        if let Some(all) = kit.expires {
            root = root.set("data-ml-all", format!("{all:.0}"));
        }
        if live {
            root = root.on("keydown", act(Deed::Key));
            if self.has("drag") && !self.has("full") {
                root = root.on("pointermove", act(Deed::Move)).on("pointerup", act(Deed::Release)).on("pointercancel", act(Deed::Release));
            }
            if self.has("swipe") && !firm {
                root = root.on("scroll", act(Deed::Scroll)).on("touchstart", act(Deed::Finger(true))).on("touchend", act(Deed::Finger(false))).on("touchcancel", act(Deed::Finger(false)));
            }
        }
        root.main = true;
        let bells = live.then(|| {
            let bell = |name: &str, deed: Deed| part("i", "").set("data-ml-bell", name).on("animationstart", act(deed));
            part("span", "ot-ml-bells").set("aria-hidden", "true").add(bell("in", Deed::Shown)).add(bell("out", Deed::Hidden)).add(bell("nest", Deed::Nest(true))).add(bell("free", Deed::Nest(false)))
        });
        let gap = (live && self.has("swipe") && !firm).then(|| part("div", "ot-ml-gap"));
        let home = (!bound && !framed && place != "corner" && self.has("led")).then(|| part("i", "ot-ml-last-bell").set("aria-hidden", "true").on("animationstart", act(Deed::Return)));
        let end = bound.then(|| part("span", "ot-ml-sr").set("id", format!("{id}-end")).set("tabindex", "-1"));
        let mut root = root.all(veil).add(panel).all(gap).all(end).all(home).all(bells);
        if framed {
            still(&mut root);
        }
        let style = sheet(&root);
        root.kids.insert(0, part("style", "").say(style).into());
        if framed {
            return part("div", STAGE).set("role", "img").set("aria-label", seen).add(root);
        }
        if !bound {
            return root;
        }
        let turn = |last: bool| part("span", "ot-ml-sr ot-ml-turn").when(shown, "tabindex", "0").on("focus", act(Deed::Turn(last)));
        part("div", "ot-ml-hold contents").add(turn(false)).add(root).add(turn(true))
    }

    fn media_part(&mut self) -> Option<Part<N>> {
        let class = tw("ot-ml-media", self.media_class.as_deref());
        if let Some(own) = self.media.take() {
            return Some(part("div", class).add(Kid::Own(own)));
        }
        let alt = self.alt.clone().unwrap_or_default();
        if let Some(film) = media_source(self.video.take()) {
            let film = part("video", "").set("src", film).put("poster", media_source(self.poster.take())).set("controls", "").set("playsinline", "").set("preload", "none").set("aria-label", if alt.is_empty() { "Video".to_string() } else { alt });
            return Some(part("div", class).set("data-ml-film", "").add(film));
        }
        if let Some(src) = media_source(self.image.take()) {
            return Some(part("div", class).add(part("img", "").set("src", src).set("alt", alt).set("loading", "lazy").set("decoding", "async")));
        }
        let name = self.art.take()?;
        let name = name.trim();
        if ARTS.contains(&name) {
            let seed = self.title.clone().unwrap_or_default();
            return Some(part("div", class).set("aria-hidden", "true").add(Kid::Draw(art(name, &seed, self.look.color.map(hue)))));
        }
        let scene = scenery::Scene::from(name);
        let shade = scenery::shade(self.look.color, None);
        let drawn = part("div", cx(&["ot-sc", scenery::css::DAY_NIGHT])).set("data-sc-hue", shade.name.clone()).add(part("span", "ot-sc-art").add(Kid::Draw(scenery::pen::scene(scenery::pen::Style::named("soft"), scene.layers))));
        let style = scenery::css::sheet(&drawn, &shade, &[]);
        Some(part("div", class).set("aria-hidden", "true").set("data-ml-scene", "").add(part("style", "").say(style)).add(drawn))
    }

    fn head(&mut self, way: &Way<'_>, at: usize, many: usize) -> Part<N> {
        let id = &way.kit.id;
        let words = self.title.is_some() || self.text.is_some() || self.eyebrow.is_some();
        let back = (self.has("back") || way.kit.onback.is_some() || self.onback.is_some()) && (many == 0 || at == 0);
        let back = back.then(|| {
            let arrow = part("button", "ot-ml-tool ot-ml-back").set("type", "button").set("aria-label", self.word(&None, "back"));
            arrow.on("click", act(Deed::Home)).add(icon(crate::icons::arrow_left()))
        });
        let tone = self.look.tone();
        let tile = match (way.kit.expires, self.icon.take()) {
            (Some(all), _) => {
                let left = way.mood.left.unwrap_or(all.ceil() as i64);
                let told = say(self.lang.as_deref(), "left").replace("{left}", &clock(left));
                Some(part("span", cx(&["ot-ml-clock", tone.text])).set("role", "timer").set("aria-label", told).add(Kid::Draw(CLOCK.into())).add(part("b", "").set("aria-hidden", "true").say(clock(left))))
            }
            (None, Some(visual)) => Some(part("span", cx(&["ot-ml-tile", tone.text])).set("aria-hidden", "true").add(Kid::from(visual))),
            (None, None) => None,
        };
        let badge = self.badge.take().map(|text| part("span", cx(&["ot-ml-badge", tone.text])).say(text));
        let title = self.title.take().map(|text| part("h2", tw("ot-ml-title", self.title_class.as_deref())).set("id", format!("{id}-title")).say(text));
        let title = match badge {
            Some(badge) => Some(part("div", "ot-ml-named").all(title).add(badge)),
            None => title,
        };
        let expands = self.has("expand").then(|| {
            let word = self.word(&None, "grow");
            part("label", "ot-ml-tool ot-ml-grow").add(part("input", "").set("type", "checkbox").set("aria-label", word)).add(icon(crate::icons::maximize_2())).add(icon(crate::icons::minimize_2()))
        });
        let shut = (!self.has("no_close")).then(|| way.shuts(part("button", "ot-ml-tool ot-ml-x").set("type", "button").set("aria-label", self.word(&None, "close")).add(icon(crate::icons::x())), ModalEnd::Close));
        let actions = self.actions.take().map(Kid::Own);
        let tools = (expands.is_some() || shut.is_some() || actions.is_some()).then(|| part("div", "ot-ml-tools").all(actions).all(expands).all(shut));
        let block = words.then(|| {
            part("div", "ot-ml-words")
                .all(self.eyebrow.take().map(|text| part("p", cx(&["ot-ml-over", tone.text])).say(text)))
                .all(title)
                .all(self.text.take().map(|text| part("p", tw("ot-ml-text", self.text_class.as_deref())).set("id", format!("{id}-text")).say(text)))
        });
        let bare = block.is_none() && tile.is_none() && back.is_none();
        let empty = bare && tools.is_none();
        let head = part("header", tw("ot-ml-head", self.header_class.as_deref())).when(bare, "data-ml-bare", "").when(empty, "hidden", "").all(back).all(tile).all(block).all(tools);
        if way.live && self.has("drag") {
            head.on("pointerdown", act(Deed::Grab))
        } else {
            head
        }
    }

    fn steps_line(&self, way: &Way<'_>, names: &[String], at: usize) -> Option<Part<N>> {
        let look = self.progress.as_deref().map(str::trim).and_then(|given| WAYS.into_iter().find(|name| *name == given)).unwrap_or("bar");
        let many = names.len();
        let told = say(self.lang.as_deref(), "step").replace("{n}", &(at + 1).to_string()).replace("{all}", &many.to_string());
        if look == "none" {
            return Some(part("p", "ot-ml-sr").set("role", "status").say(told));
        }
        let state = |spot: usize| match spot.cmp(&at) {
            std::cmp::Ordering::Less => "past",
            std::cmp::Ordering::Equal => "here",
            std::cmp::Ordering::Greater => "next",
        };
        let marks = names.iter().enumerate().map(|(spot, name)| {
            let inner = if look == "names" {
                part("span", "").add(if spot < at { icon(crate::icons::check()) } else { Kid::Text((spot + 1).to_string()) })
            } else {
                part("span", "")
            };
            let label = format!("{}. {name}", spot + 1);
            let mark = part("button", "").set("type", "button").set("data-ml-spot", state(spot)).when(spot == at, "aria-current", "step");
            let mark = if look == "names" { mark.add(inner).add(part("b", "").say(name.clone())) } else { mark.set("aria-label", label).add(inner) };
            part("li", "").add(mark.on("click", act(Deed::Go(spot))).when(spot > at + 1 || !way.live, "disabled", ""))
        });
        let line = part("ol", "ot-ml-way").set("data-ml-look", look).all(marks);
        let said = part("p", "ot-ml-count").set("role", "status").add(part("span", "").say(told)).all((look != "names").then(|| part("b", "").say(names.get(at).cloned().unwrap_or_default())));
        Some(part("div", cx(&["ot-ml-line", self.look.tone_or(Color::Default).text])).when(look == "names", "data-ml-names", "").add(said).add(line))
    }

    fn body(&mut self, way: &Way<'_>, kids: Vec<N>, steps: Vec<ModalStep<N>>, at: usize, titled: bool) -> Option<Part<N>> {
        let class = tw("ot-ml-body", self.body_class.as_deref());
        let body = part("div", class);
        if self.is_loading() {
            let word = self.word(&None, "loading");
            let lines = part("div", "ot-ml-bones").set("aria-hidden", "true").all((0..5).map(|_| part::<N>("i", "")));
            return Some(body.set("aria-busy", "true").add(part("span", "ot-ml-sr").set("role", "status").say(word)).add(lines));
        }
        let top = part("i", "ot-ml-top").set("id", format!("{}-top", way.kit.id)).set("aria-hidden", "true");
        if !steps.is_empty() {
            let mut rest = kids.into_iter();
            let panes: Vec<Part<N>> = steps
                .into_iter()
                .enumerate()
                .map(|(spot, step)| {
                    let inner = part("div", "ot-ml-pane").all(step.text.map(|text| part("p", "ot-ml-lead").say(text))).all(step.body.or_else(|| rest.next()).map(Kid::Own));
                    let side = match spot.cmp(&at) {
                        std::cmp::Ordering::Less => "past",
                        std::cmp::Ordering::Equal => "here",
                        std::cmp::Ordering::Greater => "next",
                    };
                    part("div", "ot-ml-step")
                        .set("id", format!("{}-step-{spot}", way.kit.id))
                        .set("role", "group")
                        .set("aria-label", step.title)
                        .set("tabindex", "-1")
                        .set("data-ml-spot", side)
                        .when(spot != at, "inert", "")
                        .add(inner)
                })
                .collect();
            return Some(body.add(top).add(part("div", "ot-ml-steps").all(panes)));
        }
        if let Some(names) = self.tabs.take().filter(|names| !names.is_empty()) {
            let group = format!("{}-tab", way.kit.id);
            let picks = names.iter().take(8).enumerate().map(|(spot, name)| {
                part("label", "").add(part("input", "ot-ml-sr").set("type", "radio").set("name", group.clone()).set("form", "").when(spot == 0, "checked", "")).add(part("span", "").say(name.clone()))
            });
            let bar = part("div", "ot-ml-tabs").set("role", "radiogroup").put("aria-labelledby", titled.then(|| format!("{}-title", way.kit.id))).all(picks);
            let panes = kids.into_iter().take(8).map(|kid| part("div", "ot-ml-step").add(part("div", "ot-ml-pane").add(Kid::Own(kid))));
            return Some(body.set("data-ml-tabbed", "").add(bar).add(part("div", "ot-ml-steps").all(panes)));
        }
        if kids.is_empty() {
            return None;
        }
        let end = (way.live && way.kit.read).then(|| part("i", "ot-ml-last").set("aria-hidden", "true").on("animationstart", act(Deed::Read)));
        Some(body.when(end.is_some(), "tabindex", "0").all(kids.into_iter().map(Kid::Own)).all(end))
    }

    fn foot(&mut self, way: &Way<'_>, gate: Option<(Option<String>, bool)>, at: usize, many: usize) -> Option<Part<N>> {
        let lang = self.lang.clone();
        let last = at + 1 >= many;
        let waits = way.live && way.kit.read && !way.mood.read;
        let sleeping = way.kit.busy || waits || (way.live && way.kit.done);
        let yes = match gate {
            Some((_, _)) if !last => Some(gate.and_then(|(own, _)| own).unwrap_or_else(|| say(lang.as_deref(), "next").into())),
            Some((own, _)) => Some(own.or_else(|| self.yes.take()).unwrap_or_else(|| say(lang.as_deref(), "finish").into())),
            None => self.yes.take(),
        };
        let href = self.yes_href.take();
        let linked = href.is_some();
        let href = href.as_deref().and_then(safe);
        let yes = yes.map(|text| {
            let class = cx(&["ot-ml-yes", &button_look(&self.look, None, Variant::Solid, None)]);
            let mark = if way.kit.busy { Some(part("span", "ot-ml-spin").set("aria-hidden", "true")) } else { self.yes_icon.take().map(|visual| part("span", "ot-ml-ico").set("aria-hidden", "true").add(Kid::from(visual))) };
            let hint = self.keys().filter(|_| way.mood.awake || self.has("framed")).map(|keys| part("kbd", "ot-ml-kbd").set("aria-hidden", "true").all(caps(&keys, way.mood.apple).into_iter().map(|cap| part("span", "").say(cap))));
            let mut button = part(if linked { "a" } else { "button" }, class).when(self.dangerous(), "data-ml-arm", "").when(sleeping, "aria-disabled", "true").when(way.kit.busy, "aria-busy", "true").key(if last { "yes" } else { "next" });
            button = if linked { button.put("href", href.filter(|_| !sleeping)) } else { button.set("type", "button").when(way.kit.busy && !way.live, "disabled", "") };
            if !linked || way.live {
                button = button.on("click", act(Deed::Yes));
            }
            let closes = !sleeping && !linked && last && !way.kit.stays && !self.has("stay") && !(way.bound || way.kit.gates.len() > 1 || way.kit.read);
            let button = if closes { way.aims(button) } else { button };
            button.all(mark).add(part("span", "").say(text)).all(hint)
        });
        let quiet = self.quiet_look(Variant::Outline);
        let no = if many > 1 && at > 0 {
            Some(part("button", cx(&["ot-ml-no", &quiet])).set("type", "button").key("back").on("click", act(Deed::Back)).say(say(lang.as_deref(), "back")))
        } else {
            self.no.take().map(|text| way.shuts(part("button", cx(&["ot-ml-no", &quiet])).set("type", "button").key("no"), ModalEnd::No).say(text))
        };
        let ghost = self.quiet_look(Variant::Ghost);
        let other = self.other.take().map(|text| way.aims(part("button", cx(&["ot-ml-other", &ghost])).set("type", "button").on("click", act(Deed::Other))).say(text));
        let note = if waits { Some(self.word(&self.read_text, "read")) } else { self.note.take() };
        let note = note.map(|text| part("p", "ot-ml-note").say(text));
        let hush = self.remember.as_ref().filter(|_| way.live).map(|_| {
            let tick = part("input", cx(&["ot-ml-check", FOCUS_RING])).set("type", "checkbox").set("form", "").when(way.mood.hush, "checked", "").on("change", act(Deed::Hush));
            part("label", "ot-ml-note ot-ml-hush").add(tick).add(part("span", "").say(self.word(&self.remember_text, "hush")))
        });
        let hints = self.hints.take().filter(|hints| !hints.is_empty()).map(|hints| {
            part("span", "ot-ml-hints").set("aria-hidden", "true").all(hints.iter().map(|hint| {
                let (key, word) = hint.split_once(' ').unwrap_or((hint, ""));
                part("span", "").add(part("kbd", "").say(key)).say(word)
            }))
        });
        let own = self.footer.take().map(Kid::Own);
        if yes.is_none() && no.is_none() && other.is_none() && own.is_none() && note.is_none() && hush.is_none() && hints.is_none() {
            return None;
        }
        let two = yes.is_some() && no.is_some();
        let left = (other.is_some() || note.is_some() || hush.is_some() || hints.is_some()).then(|| part("div", "ot-ml-left").all(other).all(note).all(hush).all(hints));
        let foot = part("footer", tw("ot-ml-foot", self.footer_class.as_deref())).when(two, "data-ml-two", "");
        Some(foot.all(left).all(own).all(no).all(yes))
    }

    fn ask(&self, way: &Way<'_>) -> Part<N> {
        let on = way.mood.asks.is_some();
        let id = &way.kit.id;
        let stay = part("button", cx(&["ot-ml-no", &self.quiet_look(Variant::Outline)])).set("type", "button").set("id", format!("{id}-stay")).on("click", act(Deed::Stay)).say(self.word(&self.guard_stay, "stay"));
        let look = Look { size: self.look.size, radius: self.look.radius, color: Some(Color::Danger), ..Look::default() };
        let leave = part("button", cx(&["ot-ml-yes", &button_look(&look, None, Variant::Solid, None)])).set("type", "button").set("data-ml-arm", "").on("click", act(Deed::Drop)).say(self.word(&self.guard_leave, "leave"));
        let box_ = part("div", "ot-ml-askbox")
            .set("role", "alertdialog")
            .set("aria-labelledby", format!("{id}-ask"))
            .set("aria-describedby", format!("{id}-lost"))
            .add(part("b", "ot-ml-title").set("id", format!("{id}-ask")).say(self.word(&self.guard_title, "ask")))
            .add(part("p", "ot-ml-text").set("id", format!("{id}-lost")).say(self.word(&self.guard_text, "lost")))
            .add(part("div", "ot-ml-foot").set("data-ml-two", "").add(stay).add(leave));
        part("div", "ot-ml-ask").set("data-ml-on", on.to_string()).when(!on, "inert", "").add(box_)
    }
}
