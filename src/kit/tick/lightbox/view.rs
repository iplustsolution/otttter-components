use super::item::{framed, BoxItem, BoxKind};
use super::live::{Deed, Kit, Mood, Shown, LENS, MAP, NEARER};
use super::{icon, thumb, Extra};
use crate::kit::block;
use crate::kit::gallery::live::{Deed as Look, Eye, Mood as Looking};
use crate::kit::gallery::view::{face, picture};
use crate::kit::gallery::viewer::{safe, Scene};
use crate::icons;
use crate::kit::gallery::Pictured;
use crate::kit::tick::{button, gallery_css, lightbox_css as css, part, Act, Kid, Mind, Part};
use crate::kit::data::SR;
use crate::kit::Codeblock;

const LONG: usize = 130;

fn act(deed: Deed) -> Act {
    Act::Box(deed)
}

fn look(deed: Look) -> Act {
    Act::Gallery(deed)
}

fn tool<N>(name: &'static str, label: &str, face: icons::Icon, act: Act) -> Part<N> {
    button("ot-lb-tool", act).key(name).set("data-do", name).set("aria-label", label).add(icon(face)).add(tip(label))
}

fn tip<N>(label: &str) -> Part<N> {
    part("span", "ot-lb-tip").set("aria-hidden", "true").say(label)
}

fn way_out<N>(class: &str, name: &'static str, label: &str, face: icons::Icon, href: &str) -> Part<N> {
    part("a", class).key(name).set("data-do", name).set("href", href).set("aria-label", label).add(icon(face)).add(tip(label))
}

fn has_class<N>(part: &Part<N>, class: &str) -> bool {
    part.attrs.iter().any(|(name, value)| *name == "class" && value.split(' ').any(|one| one == class))
}

fn attr<'a, N>(part: &'a Part<N>, wanted: &str) -> Option<&'a str> {
    part.attrs.iter().find(|(name, _)| *name == wanted).map(|(_, value)| value.as_str())
}

fn inside<N>(part: &mut Part<N>, class: &str, run: &mut dyn FnMut(&mut Part<N>)) {
    for kid in &mut part.kids {
        if let Kid::Part(kid) = kid {
            if has_class(kid, class) {
                run(kid);
            } else {
                inside(kid, class, run);
            }
        }
    }
}

struct Room<'a> {
    kit: &'a Kit,
    now: &'a Shown,
    mood: &'a Mood,
    gal: &'a Looking,
    at: usize,
    play: bool,
    mind: &'a Mind,
}

impl Room<'_> {
    fn item(&self) -> Option<&BoxItem> {
        self.kit.item(self.at)
    }

    fn many(&self) -> usize {
        self.kit.items.len()
    }

    fn solid<N>(&self, kind: BoxKind, frame: Part<N>) -> Part<N> {
        let frame = frame.set("data-kind", kind.name());
        if kind == BoxKind::Quote {
            return frame.on("click", act(Deed::Calm));
        }
        frame.set("data-solid", "").on("click", act(Deed::Calm)).on("keydown", act(Deed::Quiet)).on("pointerdown", act(Deed::Calm)).on("touchstart", act(Deed::Calm)).on("wheel", act(Deed::Calm))
    }

    fn poster<N>(&self, item: &BoxItem) -> Part<N> {
        if item.shot.src.is_empty() {
            part("span", "ot-lb-blank").set("aria-hidden", "true").add(icon(thumb::sign(item.kind)))
        } else {
            picture("ot-lb-poster", &item.shot.src, &Pictured::default())
        }
    }

    fn film<N>(&self) -> Option<Part<N>> {
        self.kit.show(self.now).map(|show| show.draw(self.mind))
    }

    fn tune<N>(&self, item: &BoxItem, live: bool) -> Vec<Part<N>> {
        let show = self.kit.show(self.now).filter(|_| live);
        let cover = part("div", "ot-lb-cover").when(show.is_some(), "data-on", "").when(show.as_ref().is_some_and(|show| !show.runs(self.mind)), "data-still", "").add(self.poster(item));
        let words = part("div", "ot-lb-tune").add(part("b", "").say(item.shot.title.clone().unwrap_or_else(|| "Recording".into()))).all(item.shot.author.clone().map(|name| part("span", "").say(name)));
        [cover, words].into_iter().chain(show.map(|show| show.draw(self.mind))).collect()
    }

    fn ways_out<N>(&self, item: &BoxItem) -> Vec<Part<N>> {
        let pdf = item.kind == BoxKind::Pdf;
        let open = part("a", "ot-lb-out").key("out").set("href", item.source.clone()).set("target", "_blank").set("rel", "noreferrer").add(icon(icons::external_link())).say(if pdf { "Open the document" } else { "Open in a new tab" });
        let save = pdf.then(|| part("a", "ot-lb-out").key("save").set("href", item.source.clone()).set("download", "").add(icon(icons::download())).say("Download"));
        [open].into_iter().chain(save).collect()
    }

    fn paper<N>(&self, item: &BoxItem) -> Vec<Part<N>> {
        let sheet = part("div", "ot-lb-paper").set("aria-hidden", "true");
        let sheet = if item.shot.src.is_empty() { sheet.set("data-lines", "").add(part("b", "").say("PDF")) } else { sheet.add(self.poster(item)) };
        let title = item.shot.title.clone().unwrap_or_else(|| thumb::host(&item.source));
        vec![sheet, part("b", "ot-lb-name").say(title), part("div", "ot-lb-outs").all(self.ways_out(item))]
    }

    fn page<N>(&self, at: usize, item: &BoxItem) -> Vec<Part<N>> {
        let address = framed(&item.source).unwrap_or_else(|| item.source.clone());
        let foreign = item.foreign();
        let ready = self.mood.ready.contains(&at);
        let pdf = item.kind == BoxKind::Pdf;
        let frame = part("iframe", "")
            .key(format!("page {at} {}", self.mood.tries))
            .set("src", address)
            .set("title", item.told())
            .set("referrerpolicy", "strict-origin-when-cross-origin")
            .set("allow", "autoplay; fullscreen; picture-in-picture; encrypted-media")
            .set("allowfullscreen", "")
            .when(foreign && !pdf, "sandbox", "allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox allow-presentation")
            .when(!ready, "data-wait", "")
            .on("load", act(Deed::Loaded(at)));
        let wait = (!ready).then(|| part("div", "ot-lb-wait").key("wait").set("role", "status").add(part("i", "")).add(part("span", "").say(if pdf { "Opening the document" } else { "Opening the page" })));
        let bar = part("div", "ot-lb-bar").key("bar").add(part("span", "").say(item.shot.title.clone().unwrap_or_else(|| thumb::host(&item.source)))).all(self.ways_out(item));
        vec![bar, part("div", "ot-lb-page").key("page").all(wait).add(frame)]
    }

    fn pair<N>(&self, item: &BoxItem, rules: &mut String) -> Vec<Part<N>> {
        let cut = self.mood.cut.unwrap_or(50.0);
        let (before, after) = item.names.clone().unwrap_or_else(|| ("Before".into(), "After".into()));
        rules.push_str(&format!("BOX .ot-lb-duo{{--lb-cut:{cut:.1}%}}"));
        let side = |src: &str, name: String| part("div", "ot-lb-half").add(picture("", src, &Pictured::default())).add(part("span", "").say(name));
        let slide = part("input", "")
            .key("cut")
            .set("type", "range")
            .set("min", "0")
            .set("max", "100")
            .set("step", "1")
            .set("form", "")
            .set("value", format!("{cut:.0}"))
            .set("aria-label", format!("Compare {before} and {after}"))
            .set("aria-valuetext", format!("{cut:.0}% {before}"))
            .on("input", act(Deed::Cut));
        vec![side(item.shot.big_src(), before), side(&item.other, after), slide, part("span", "ot-lb-cut").set("aria-hidden", "true")]
    }

    fn turning<N>(&self, item: &BoxItem, live: bool) -> Vec<Part<N>> {
        let many = item.frames.len().max(1);
        let here = self.mood.turn.rem_euclid(many as i64) as usize;
        let frames = item.frames.iter().enumerate().filter(|(at, _)| live || *at == here).map(|(at, src)| {
            part("img", "").key(format!("turn {at}")).set("src", src.clone()).set("alt", "").set("draggable", "false").set("decoding", "async").when(at == here, "data-on", "")
        });
        let hint = part("span", "ot-lb-hint").set("aria-hidden", "true").when(self.mood.turn != 0 || self.mood.hold.is_some(), "data-off", "").add(icon(icons::rotate_3d())).say("Drag to turn");
        let ring = part("div", "ot-lb-turn")
            .set("role", "slider")
            .set("tabindex", "0")
            .set("aria-label", format!("Turn {}", item.told()))
            .set("aria-valuemin", "1")
            .set("aria-valuemax", many.to_string())
            .set("aria-valuenow", (here + 1).to_string())
            .set("aria-valuetext", format!("{} degrees", here * 360 / many))
            .when(self.mood.hold.is_some(), "data-hold", "")
            .on("pointerdown", act(Deed::Spin("down")))
            .on("pointermove", act(Deed::Spin("move")))
            .on("pointerup", act(Deed::Spin("up")))
            .on("pointercancel", act(Deed::Spin("up")))
            .on("keydown", act(Deed::Spin("key")))
            .all(frames);
        vec![ring, hint]
    }

    fn other<N>(&self, at: usize, item: &BoxItem, mine: bool, place: &str, kids: &mut Vec<N>, rules: &mut String) -> Part<N> {
        let live = mine && self.now.open;
        let frame = part("div", "ot-lb-frame");
        let usual = match item.kind {
            BoxKind::Video | BoxKind::Web => Some((16.0, 9.0)),
            BoxKind::Spin | BoxKind::Pair => Some((1.0, 1.0)),
            _ => None,
        };
        if let Some((wide, tall)) = item.shot.size.or(usual).filter(|_| usual.is_some()) {
            rules.push_str(&format!("BOX [data-p=\"{place}\"] .ot-lb-frame{{--r:{:.4}}}", wide / tall));
        }
        let frame = match item.kind {
            BoxKind::Video if live => frame.all(self.film()),
            BoxKind::Video | BoxKind::Picture => frame.add(self.poster(item)),
            BoxKind::Sound => frame.all(self.tune(item, live)),
            BoxKind::Pdf if !item.foreign() => frame.set("data-paper", "").all(self.paper(item)),
            BoxKind::Web | BoxKind::Pdf if live => frame.all(self.page(at, item)),
            BoxKind::Web | BoxKind::Pdf => frame.add(self.poster(item)),
            BoxKind::Code => {
                let code = Codeblock::<N> { code: Some(item.source.clone()), lang: item.lang.clone(), title: item.shot.title.clone(), ..Codeblock::default() };
                frame.add(block::light(code, None))
            }
            BoxKind::Quote => {
                let by = item.by.clone().or_else(|| item.shot.author.clone());
                let shot = Pictured { author: by.clone(), avatar: item.shot.avatar.clone(), ..Pictured::default() };
                let foot = by.map(|by| part("footer", "").all(face(&shot)).add(part("span", "").say(by)));
                frame.add(part("blockquote", "").add(part("p", "").say(item.source.clone())).all(foot))
            }
            BoxKind::Pair => frame.add(part("div", "ot-lb-duo").all(self.pair(item, rules))),
            BoxKind::Spin => frame.all(self.turning(item, live)),
            BoxKind::Slot => {
                let all = self.kit.items.len() == 1;
                let before = self.kit.items[..at].iter().filter(|other| other.kind == BoxKind::Slot).count();
                let ready = mine && (self.now.open || self.kit.p.look_name() != "link");
                let own: Vec<N> = match (ready, all) {
                    (false, _) => Vec::new(),
                    (_, true) => std::mem::take(kids),
                    _ => if before < kids.len() { vec![kids.remove(before)] } else { Vec::new() },
                };
                frame.all(own.into_iter().map(Kid::Own))
            }
        };
        if mine { self.solid(item.kind, frame) } else { frame.set("data-kind", item.kind.name()) }
    }

    fn picture<N>(&self, frame: &mut Part<N>, at: usize, item: &BoxItem, mine: bool, rules: &mut String) {
        if self.gal.broken.contains(&at) {
            inside(frame, "ot-gl-lost", &mut |lost| lost.kids.push(Kid::Part(button("ot-lb-key", act(Deed::Retry(at))).add(icon(icons::refresh_cw())).say("Try again"))));
            frame.acts.push(("click", act(Deed::Calm)));
            return;
        }
        let ready = self.mood.ready.contains(&at);
        for kid in &mut frame.kids {
            if let Kid::Part(img) = kid {
                if has_class(img, "ot-gl-img") {
                    img.attrs.extend(item.srcset.clone().map(|text| ("srcset", text)));
                    img.attrs.extend(item.srcset.as_ref().map(|_| ("sizes", item.sizes.clone().unwrap_or_else(|| "100vw".into()))));
                    img.key = Some(format!("picture {at} {}", self.mood.tries));
                    if self.now.open {
                        img.acts.push(("load", act(Deed::Loaded(at))));
                    }
                }
            }
        }
        if !mine || !self.now.open {
            return;
        }
        if !ready {
            frame.kids.push(Kid::Part(part("span", "ot-lb-ring").key("ring").set("aria-hidden", "true")));
        }
        let near = self.gal.seen.zoom > 1.3;
        if let Some(deep) = item.deep.as_ref().filter(|_| near) {
            frame.kids.push(Kid::Part(part("img", "ot-lb-deep").key("deep").set("src", deep.clone()).set("alt", "").set("draggable", "false").set("decoding", "async")));
        }
        if let Some((x, y)) = self.mood.lens.filter(|_| self.kit.p.has("lens") && !self.gal.seen.near()) {
            let (_, fitted) = self.kit.inner.fitted(&self.kit.album(self.now), self.gal);
            let (wide, tall) = (fitted.0 * NEARER, fitted.1 * NEARER);
            rules.push_str(&format!(
                "BOX .ot-lb-lens{{left:{:.2}%;top:{:.2}%}}BOX .ot-lb-lens>img{{width:{wide:.0}px;height:{tall:.0}px;translate:{:.1}px {:.1}px}}",
                x * 100.0,
                y * 100.0,
                LENS / 2.0 - x * wide,
                LENS / 2.0 - y * tall
            ));
            let src = item.deep.as_deref().unwrap_or_else(|| item.shot.big_src());
            frame.kids.push(Kid::Part(part("span", "ot-lb-lens").key("lens").set("aria-hidden", "true").add(part("img", "").set("src", src).set("alt", "").set("draggable", "false"))));
        }
    }

    fn stage<N>(&self, scene: &Scene, kids: &mut Vec<N>, rules: &mut String) -> Part<N> {
        let mut stage: Part<N> = scene.stage(rules);
        let zooms = self.item().is_some_and(BoxItem::zooms);
        stage.acts.retain(|(event, _)| *event != "pointerenter" && (*event != "wheel" || zooms));
        for (event, deed) in &mut stage.acts {
            match *event {
                "keydown" => *deed = act(Deed::Key(true)),
                "pointermove" if self.kit.p.has("lens") => *deed = act(Deed::Point),
                _ => {}
            }
        }
        if self.kit.p.has("lens") {
            stage.acts.push(("pointerleave", act(Deed::Leave)));
        }
        for (name, value) in &mut stage.attrs {
            if *name == "aria-label" {
                *value = format!("{}{}", self.kit.name(self.at), if self.many() > 1 { ", use the arrow keys" } else { "" });
            }
        }
        inside(&mut stage, "ot-gl-slide", &mut |slide| {
            let Some(place) = attr(slide, "data-p").map(String::from) else { return };
            let at = scene.picture_at(place.parse().unwrap_or(0));
            let mine = attr(slide, "data-d") == Some("0");
            let Some(item) = self.kit.item(at) else { return };
            inside(slide, "ot-gl-frame", &mut |frame| {
                if item.zooms() {
                    self.picture(frame, at, item, mine, rules);
                } else {
                    *frame = self.other(at, item, mine, &place, kids, rules);
                }
            });
        });
        for kid in &mut stage.kids {
            if let (Kid::Part(grab), true) = (kid, self.kit.full()) {
                grab.attrs.push(("data-mover", String::new()));
            }
        }
        stage
    }

    fn chart<N>(&self, rules: &mut String) -> Option<Part<N>> {
        let item = self.item().filter(|item| item.zooms())?;
        let wanted = item.deep.is_some() || self.kit.p.has("map");
        if !wanted || !self.gal.seen.near() || !self.now.open {
            return None;
        }
        let (space, fitted) = self.kit.inner.fitted(&self.kit.album(self.now), self.gal);
        let seen = self.gal.seen;
        let (wide, tall) = (fitted.0 * seen.zoom, fitted.1 * seen.zoom);
        let (left, right) = (((-space.view.left - seen.x) / wide + 0.5).clamp(0.0, 1.0), ((space.view.right - seen.x) / wide + 0.5).clamp(0.0, 1.0));
        let (top, low) = (((-space.view.top - seen.y) / tall + 0.5).clamp(0.0, 1.0), ((space.view.bottom - seen.y) / tall + 0.5).clamp(0.0, 1.0));
        rules.push_str(&format!(
            "BOX .ot-lb-map{{width:{MAP}px;height:{:.0}px}}BOX .ot-lb-map>i{{left:{:.1}%;top:{:.1}%;width:{:.1}%;height:{:.1}%}}",
            MAP * fitted.1 / fitted.0.max(1.0),
            left * 100.0,
            top * 100.0,
            (right - left) * 100.0,
            (low - top) * 100.0
        ));
        let map = part("div", "ot-lb-map").key("map").set("aria-hidden", "true").on("pointerdown", act(Deed::Map)).on("pointermove", act(Deed::Map));
        Some(map.add(picture("", &item.shot.src, &Pictured::default())).add(part("i", "")))
    }

    fn keys<N>(&self) -> Vec<Part<N>> {
        let Some(item) = self.item() else { return Vec::new() };
        let pressed = |made: Part<N>, on: bool| made.set("aria-pressed", on.to_string());
        let gal = self.gal;
        let mut out = Vec::new();
        for name in self.kit.tools(self.at) {
            match name {
                "like" => {
                    let on = self.now.liked.iter().any(|key| self.kit.inner.keys.get(self.at) == Some(key));
                    out.push(pressed(tool(name, "Like", icons::heart(), look(Look::Like(self.at))), on));
                }
                "zoom" => {
                    out.push(tool("smaller", "Zoom out", icons::zoom_out(), look(Look::Zoom(-1))).set("data-wide", "").when(!gal.seen.near(), "aria-disabled", "true"));
                    out.push(tool("bigger", "Zoom in", icons::zoom_in(), look(Look::Zoom(1))).set("data-wide", ""));
                }
                "play" => out.push(if self.play { tool(name, "Pause the slideshow", icons::pause(), look(Look::Play)) } else { tool(name, "Play as a slideshow", icons::play(), look(Look::Play)) }),
                "rotate" => out.push(tool(name, "Rotate", icons::rotate_cw(), look(Look::Rotate))),
                "flip" => out.push(pressed(tool(name, "Flip", icons::move_horizontal(), look(Look::Mirror)), gal.mirror).set("data-wide", "")),
                "fill" => out.push(pressed(tool(name, "Fill the screen", icons::maximize(), look(Look::Fill)), gal.fill).set("data-wide", "")),
                "copy" => out.push(tool(name, "Copy the link", icons::link(), act(Deed::Copy))),
                "share" => out.push(tool(name, "Share", icons::share_2(), act(Deed::Share))),
                "download" => out.push(way_out("ot-lb-tool", name, "Download", icons::download(), item.file()).set("download", "")),
                "original" => out.push(way_out("ot-lb-tool", name, "Open the original", icons::external_link(), item.file()).set("target", "_blank").set("rel", "noreferrer").set("data-wide", "")),
                "info" => out.push(pressed(tool(name, "Details", icons::info(), look(Look::Info)), gal.info).set("aria-controls", format!("{}-side", self.kit.id))),
                "fullscreen" => out.push(pressed(tool(name, "Full screen", if self.mood.full { icons::minimize() } else { icons::expand() }, act(Deed::Full)), self.mood.full).set("data-wide", "")),
                _ => {}
            }
        }
        out
    }

    fn who<N>(&self) -> Option<Part<N>> {
        let shot = &self.item()?.shot;
        let name = shot.author.clone()?;
        let more = shot.place.clone().or_else(|| shot.date.clone()).map(|more| part("small", "").say(more));
        Some(part("div", "ot-lb-who").key("who").all(face(shot)).add(part("div", "").say(name).all(more)))
    }

    fn top<N>(&self) -> Part<N> {
        let story = self.kit.p.lay() == "story";
        let shut = tool("shut", "Close", icons::x(), act(Deed::Shut)).set("id", format!("{}-shut", self.kit.id));
        let shut = if self.now.open && !self.mood.popped { shut } else { shut.set("popovertarget", self.kit.id.clone()).set("popovertargetaction", "hide") };
        let count = || (self.many() > 1).then(|| part("span", "ot-lb-count").key("count").set("aria-hidden", "true").say(format!("{} / {}", self.at + 1, self.many())));
        let lead = if story { self.who() } else { None }.or_else(count);
        part("div", "ot-lb-top").key("top").all(lead).all(self.keys()).add(shut)
    }

    fn words<N>(&self) -> Option<Part<N>> {
        let item = self.item()?;
        let lay = self.kit.p.lay();
        let beside = !matches!(lay, "full" | "story") && self.kit.beside(self.at);
        let drawn = matches!(item.kind, BoxKind::Sound | BoxKind::Web | BoxKind::Pdf | BoxKind::Code | BoxKind::Slot);
        if !item.has_words() || beside || lay == "medium" || lay == "mini" || drawn && item.shot.text.is_none() {
            return None;
        }
        let long = item.shot.text.as_ref().is_some_and(|text| text.chars().count() > LONG);
        let open = self.mood.unfold;
        let more = long.then(|| button("ot-lb-more", act(Deed::Unfold)).set("aria-expanded", open.to_string()).say(if open { "Less" } else { "More" }));
        let text = item.shot.text.clone().map(|text| part("span", "").when(open, "data-open", "").say(text));
        Some(part("div", "ot-lb-words").key(format!("words {}", self.at)).all(item.shot.title.clone().filter(|_| !drawn).map(|title| part("b", "").say(title))).all(text).all(more))
    }

    fn dots<N>(&self) -> Option<Part<N>> {
        let lay = self.kit.p.lay();
        let wanted = self.kit.p.has("dots") || matches!(lay, "card" | "split" | "sheet");
        if !wanted || self.many() < 2 || self.many() > 12 || self.kit.p.thumbs.as_deref() == Some("none") {
            return None;
        }
        let dots = (0..self.many()).map(|at| button("", look(Look::Jump(at))).key(format!("dot {at}")).set("aria-label", format!("Show {}", self.kit.name(at))).when(at == self.at, "aria-current", "true"));
        Some(part("div", "ot-lb-dots").key("dots").set("role", "group").set("aria-label", "All of them").all(dots))
    }

    fn halted(&self) -> bool {
        let gal = self.gal;
        gal.info || gal.hold.is_some() || gal.seen.near() || !self.item().is_some_and(|item| matches!(item.kind, BoxKind::Picture | BoxKind::Quote))
    }

    fn hud<N>(&self, scene: &Scene, rules: &mut String) -> Part<N> {
        let lay = self.kit.p.lay();
        let hud = part("div", "ot-lb-hud").key("hud").when(lay == "mini", "data-quick", "");
        if lay == "medium" {
            return hud.add(self.top());
        }
        if !self.now.open {
            return hud.add(self.top()).all(self.words());
        }
        let mut strip: Option<Part<N>> = scene.strip(rules);
        if let Some(strip) = &mut strip {
            inside(strip, "ot-gl-thumb", &mut |small| {
                let spot = attr(small, "data-t").and_then(|spot| spot.parse::<usize>().ok()).unwrap_or(0);
                if let Some(item) = self.kit.item(spot) {
                    for (name, value) in &mut small.attrs {
                        if *name == "aria-label" {
                            *value = format!("Show {}", self.kit.name(spot));
                        }
                    }
                    if item.shot.src.is_empty() {
                        small.kids = vec![Kid::Part(part("span", "ot-lb-blank").add(icon(thumb::sign(item.kind))))];
                    } else if !item.zooms() {
                        small.kids.push(Kid::Part(part("span", "ot-lb-tiny").add(icon(thumb::sign(item.kind)))));
                    }
                }
            });
        }
        let story = lay == "story" && self.many() > 1;
        let bars = story.then(|| {
            let bar = |at: usize| {
                let state = match at.cmp(&self.at) {
                    std::cmp::Ordering::Less => "done",
                    std::cmp::Ordering::Equal => "now",
                    std::cmp::Ordering::Greater => "wait",
                };
                let run = state == "now" && self.play;
                let fill = part("i", "").key(if run { format!("now {}", self.gal.beat) } else { state.into() });
                part("span", "").set("data-bar", state).when(run, "data-run", "").add(if run { fill.on("animationend", look(Look::Next)) } else { fill })
            };
            part("div", "ot-lb-bars").key("bars").set("aria-hidden", "true").all((0..self.many()).map(bar))
        });
        let pace = (self.play && !story).then(|| part("div", "ot-lb-pace").key("pace").set("aria-hidden", "true").add(part("i", "").key(format!("beat {}", self.gal.beat)).on("animationend", look(Look::Next))));
        let word = self.item().map_or("item", |item| item.kind.word());
        let stay = self.item().is_some_and(|item| !matches!(item.kind, BoxKind::Picture | BoxKind::Quote));
        let ways = (self.many() > 1).then(|| {
            [(-1, "back", "Previous"), (1, "next", "Next")].map(|(by, side, label)| {
                let ends = self.kit.p.has("ends") || lay == "story";
                let over = ends && if by < 0 { self.at == 0 } else { self.at + 1 == self.many() };
                button("ot-lb-tool ot-lb-way", look(Look::Go(by))).key(side).set("data-way", side).when(stay, "data-stay", "").set("aria-label", format!("{label} {word}")).when(over, "aria-disabled", "true").add(icon(if by < 0 { icons::chevron_left() } else { icons::chevron_right() }))
            })
        });
        let say = self.mood.say.map(|say| say.0.to_string()).or_else(|| self.gal.say.as_ref().map(|say| say.0.clone()));
        let say = say.map(|say| part("span", "ot-lb-say").key("say").set("aria-hidden", "true").say(say));
        let (words, dots) = (self.words(), self.dots());
        let low = (words.is_some() || dots.is_some() || strip.is_some()).then(|| part("div", "ot-lb-low").key("low").all(words).all(dots).all(strip));
        hud.all(pace).all(bars).all(ways.into_iter().flatten()).add(self.top()).all(low).all(self.chart(rules)).all(say)
    }

    fn side<N>(&self, details: Option<N>, actions: Option<N>, comments: Option<N>) -> Option<Part<N>> {
        if matches!(self.kit.p.lay(), "story" | "mini" | "medium") || !self.kit.beside(self.at) {
            return None;
        }
        let item = self.item()?;
        let shot = &item.shot;
        let full = self.kit.p.lay() == "full";
        let row = |look: icons::Icon, name: String, value: String| part("div", "").add(part("dt", "").add(icon(look)).say(name)).add(part("dd", "").say(value));
        let more = [shot.place.clone(), shot.date.clone()].into_iter().flatten().collect::<Vec<String>>().join(" \u{b7} ");
        let who = shot.author.clone().map(|name| part("div", "ot-lb-who").all(face(shot)).add(part("div", "").say(name).all((!more.is_empty()).then(|| part("small", "").say(more.clone())))));
        let mut rows = Vec::new();
        if who.is_none() {
            rows.extend(shot.date.clone().map(|date| row(icons::calendar(), "Date".into(), date)));
            rows.extend(shot.place.clone().map(|place| row(icons::map_pin(), "Place".into(), place)));
        }
        rows.extend(shot.facts.iter().map(|(name, value)| {
            let look = match name.to_lowercase().as_str() {
                "camera" | "phone" => icons::camera(),
                "lens" | "aperture" | "f" => icons::aperture(),
                "size" | "dimensions" => icons::ruler(),
                "license" | "price" | "tag" => icons::tag(),
                _ => icons::info(),
            };
            row(look, name.clone(), value.clone())
        }));
        let facts = (!rows.is_empty()).then(|| part("dl", "ot-lb-facts").all(rows));
        let tags = (!shot.tags.is_empty()).then(|| part("div", "ot-lb-tags").all(shot.tags.iter().map(|tag| part("span", "").say(tag.clone()))));
        let buy = item.cta.clone().or_else(|| shot.href.as_ref().map(|_| "Open".into())).zip(shot.href.clone()).map(|(text, href)| part("a", "ot-lb-cta").set("href", href).say(text).add(icon(icons::arrow_right())));
        let acts = (buy.is_some() || actions.is_some()).then(|| part("div", "ot-lb-acts").all(buy).all(actions.map(Kid::Own)));
        let shut = full.then(|| button("ot-lb-tool", look(Look::Info)).set("aria-label", "Hide the details").add(icon(icons::x())));
        let shown = !full || self.gal.info;
        let title = shot.title.clone().or_else(|| details.is_none().then(|| item.told()));
        Some(
            part("aside", "ot-lb-side")
                .key("side")
                .set("id", format!("{}-side", self.kit.id))
                .set("aria-label", "Details")
                .when(!shown, "data-shut", "")
                .when(!shown, "inert", "")
                .on("keydown", act(Deed::Quiet))
                .all(who)
                .all(title.map(|title| part("h2", "").say(title)))
                .all(shot.price.clone().map(|price| part("p", "ot-lb-price").say(price)))
                .all(shot.text.clone().map(|text| part("p", "").say(text)))
                .all(tags)
                .all(facts)
                .all(details.map(|own| part("div", "ot-lb-own").add(Kid::Own(own))))
                .all(acts)
                .all(comments.map(|own| part("div", "ot-lb-notes").add(Kid::Own(own))))
                .all(shut),
        )
    }

    fn amb<N>(&self, rules: &mut String) -> Option<Part<N>> {
        let item = self.item()?;
        if let Some(tint) = &item.shot.tint {
            rules.push_str(&format!("BOX{{--lb-tint:{}}}", safe(tint)));
            return Some(part("div", "ot-lb-amb").key("amb").set("data-tint", ""));
        }
        let src = item.shot.blur.as_deref().unwrap_or(&item.shot.src);
        (self.now.open && !src.is_empty()).then(|| part("div", "ot-lb-amb").key("amb").add(picture("", src, &Pictured::default()).key(format!("amb {}", self.at))))
    }
}

fn flatten<N>(part: &mut Part<N>) {
    if css::BLOCKS.contains(&part.tag) {
        part.attrs.push(("data-b", part.tag.into()));
        part.tag = "span";
    }
    for kid in &mut part.kids {
        if let Kid::Part(kid) = kid {
            flatten(kid);
        }
    }
}

pub(super) fn root<N>(kit: &Kit, mind: &Mind, now: &Shown, extra: Extra<N>) -> Part<N> {
    let (p, mood) = (&kit.p, &mind.boxed);
    let gal = Looking { open: now.open, ..mind.gallery.clone() };
    let album = kit.album(now);
    let run = kit.inner.run(&album, &gal);
    let play = kit.playing(now, &gal);
    let eye = Eye { id: &kit.inner.id, keys: &kit.inner.keys, album: &album, mood: &gal, shown: &run, run: &run, rest: 0, said: "", play, film: None };
    let scene = Scene::new(&kit.inner.p, &eye, true);
    let room = Room { kit, now, mood, gal: &gal, at: album.at, play, mind };
    let Extra { mut kids, trigger, details, actions, comments } = extra;
    let (lay, shade, enter) = (p.lay(), p.shade(), p.enter(kit.packed.own()));
    let (layer, mini, id) = (now.open && !mood.popped, lay == "mini", kit.id.as_str());
    let mut rules = String::new();
    let stage = room.stage(&scene, &mut kids, &mut rules);
    let hud = room.hud(&scene, &mut rules);
    let own_glow = matches!(lay, "card" | "split" | "sheet" | "story");
    let mut glow = if own_glow || shade == "color" { room.amb(&mut rules) } else { None };
    let inner_glow = if own_glow { glow.take() } else { None };
    let view = part("div", "ot-lb-view ot-gl-view").key("view").when(gal.fill, "data-fill", "").all(inner_glow).add(stage).add(hud);
    let side = room.side(details, actions, comments);
    let beside = side.is_some();
    let panel = part("div", "ot-lb-panel").key("panel").when(!kit.full(), "data-mover", "").when(beside, "data-beside", "").add(view).all(side);
    let back = part("div", "ot-lb-shade").key("shade").set("aria-hidden", "true").all(glow);
    let veil = (!kit.full() && !mini).then(|| {
        let veil = button("ot-lb-veil", act(Deed::Shut)).key("veil").set("tabindex", "-1").set("aria-hidden", "true");
        if layer { veil } else { veil.set("popovertarget", id).set("popovertargetaction", "hide") }
    });
    let edge = |end: bool| (now.open && !mini).then(|| part("i", "ot-lb-edge").key(if end { "last" } else { "first" }).set("tabindex", "0").on("focus", act(Deed::Round(end))));
    let hall = part("div", "ot-lb-hall").key("hall").set("id", format!("{id}-hall")).on("pointerenter", act(Deed::Corner)).on("fullscreenchange", act(Deed::Filled)).add(back).all(veil).add(panel);
    let swap = !now.open && mood.popped;
    let mut pop = part("div", "ot-lb-pop")
        .key("pop")
        .set("id", id)
        .set("role", "dialog")
        .set("tabindex", "-1")
        .when(!mini, "aria-modal", "true")
        .set("aria-label", if now.open { kit.name(room.at) } else { room.item().map(BoxItem::told).unwrap_or_default() })
        .set("data-lay", lay)
        .set("data-shade", shade)
        .set("data-enter", enter)
        .when(p.left(), "data-side", "left")
        .when(gal.seen.near(), "data-near", "")
        .when(gal.quiet && lay == "full", "data-quiet", "")
        .when(gal.pull.1 != 0.0, "data-down", "")
        .when(gal.info && beside && lay == "full", "data-info", "")
        .when(room.halted(), "data-halt", "")
        .when(kit.inner.p.thumbs.as_deref() == Some("none") || room.many() < 2, "data-bare", "")
        .when(layer, "data-app", "")
        .put("popover", (!layer).then(|| if swap != mini { "manual" } else { "auto" }.into()))
        .on("toggle", act(Deed::Toggled))
        .on("keydown", act(Deed::Key(false)))
        .all(edge(false))
        .add(hall)
        .all(edge(true))
        .add(part("p", SR).key("said").set("aria-live", "polite").say(if now.open { mind.said.as_str() } else { "" }))
        .all(layer.then(|| part("i", "ot-lb-bell").key("bell").set("aria-hidden", "true").on("animationstart", act(Deed::Arrived))));
    pop.main = true;
    if let Some((x, y)) = mood.from {
        let (wide, tall) = p.screen.unwrap_or((1200.0, 800.0));
        rules.push_str(&format!("BOX{{--lb-ox:{:.0}px;--lb-oy:{:.0}px}}", x - wide / 2.0, y - tall / 2.0));
    }
    rules.push_str(&format!("BOX{{--lb-turn:{:.1}s}}", p.seconds.map_or(4.0, |seconds| seconds.get().clamp(1.0, 600.0))));
    let opener = thumb::opener(kit, now, trigger, &mut rules);
    let accent = p.accent().map(|hex| format!("ROOT{{--lb-h:{hex};--lb-hi:#fff}}")).unwrap_or_default();
    let kinds: Vec<&'static str> = kit.items.iter().map(|item| item.kind.name()).collect();
    let sheet = gallery_css::sheet(if room.many() > 1 { &["stage", "run"] } else { &["stage"] }) + &css::sheet(&css::Wants { lay, shade, enter, beside: kit.items.iter().enumerate().any(|(at, _)| kit.beside(at)), kinds: &kinds, frame: p.frame(), hover: p.hover(), many: room.many() > 1 });
    let near = format!("[id=\"{id}\"]");
    let own = (rules + &accent).replace("BOX", &near).replace("ROOT", &format!(".ot-lb:has(>{near})"));
    let sheets = [("sheet", sheet), ("rules", format!("@layer components{{{own}}}"))].map(|(key, css)| part("style", "").key(key).say(css));
    let mut whole = part("div", p.vars()).all(opener).add(pop).all(sheets);
    if p.look_name() == "link" {
        flatten(&mut whole);
    }
    whole
}
