use super::super::css::Wants;
use super::super::{button, drop_css, message, part, samples, sign, spinner, undo_button, Act, Face, Kid, Part};
use super::{clock, left, size_text, Deed, Frame, Kind, Kit, Stage, Tray, Upfile, Upload};
use crate::kit::cx;
use crate::{icons, Radius, Variant, Visual};

const PRESS: &str = "relative inline-flex max-w-full shrink-0 cursor-pointer items-center justify-center whitespace-nowrap font-semibold transition duration-150 active:scale-[0.97] has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-current has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50 shadow-xs [&_svg]:shrink-0";
const PRESSES: [&str; 5] = [
    "h-7 gap-1 px-2.5 text-xs [&_svg]:size-3.5",
    "h-8 gap-1.5 px-3 text-sm [&_svg]:size-4",
    "h-10 gap-2 px-4 text-sm [&_svg]:size-[1.125rem]",
    "h-12 gap-2 px-6 text-base [&_svg]:size-5",
    "h-14 gap-2.5 px-8 text-lg [&_svg]:size-6",
];
const SKINS: [&str; 5] = ["glow", "neon", "aurora", "raised", "clay"];
const EDGE: &str = "<svg class=\"ot-up-edge\" aria-hidden=\"true\"><rect/></svg>";
const TICK: &str = "<svg class=\"ot-up-tick\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M7.4 12.4l3.1 3.1 6.1-6.7\"/></svg>";
const OOPS: &str = "<svg class=\"ot-up-oops\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M12 7.2v5.6M12 16.6v.1\"/></svg>";
const RING: &str = "<svg class=\"ot-up-ring\" viewBox=\"0 0 100 100\" aria-hidden=\"true\"><circle cx=\"50\" cy=\"50\" r=\"48\"/><circle cx=\"50\" cy=\"50\" r=\"48\"/></svg>";
const STAGE: f64 = 288.0;

pub(super) fn stage_size(ratio: f64) -> (f64, f64) {
    if ratio >= 1.0 {
        (STAGE, STAGE / ratio)
    } else {
        (STAGE * ratio, STAGE)
    }
}

fn small<N>(label: String, act: Act, icon: impl Into<Visual>) -> Part<N> {
    button("ot-up-act", act).set("aria-label", label.clone()).set("title", label).add(Kid::from(icon.into()))
}

fn safe(url: &str) -> bool {
    (url.starts_with('/') && !url.starts_with("//")) || url.starts_with("https://") || url.starts_with("http://")
}

impl Kit {
    fn label(&self) -> String {
        self.p.title.clone().unwrap_or_else(|| {
            match self.shape() {
                "avatar" | "cover" => "Upload a photo",
                _ if self.has("multiple") => "Upload files",
                _ => "Upload a file",
            }
            .into()
        })
    }

    fn said(&self) -> Option<(&'static str, String)> {
        let p = &self.p;
        [("bad", &p.error), ("lock", &p.lock), ("warn", &p.warn), ("good", &p.good)].into_iter().find_map(|(tone, text)| Some((tone, text.clone().filter(|text| !text.is_empty())?)))
    }

    fn hint(&self) -> Option<String> {
        self.p.hint.clone().or_else(|| self.rules()).filter(|_| self.said().is_none())
    }

    fn verdict(&self, tray: &Tray) -> Option<bool> {
        tray.over.as_ref().map(|kinds| kinds.is_empty() || kinds.iter().any(|kind| self.takes(None, kind)))
    }

    fn input<N>(&self, tray: &Tray) -> Part<N> {
        let told = self.hint().is_some() || self.said().is_some();
        let empty = !tray.files.iter().any(Upfile::counts);
        let input = part("input", "ot-up-in")
            .set("id", self.id.clone())
            .set("type", "file")
            .put("accept", self.accept())
            .when(self.many(), "multiple", "")
            .when(self.has("folder"), "webkitdirectory", "")
            .when(self.off(), "disabled", "")
            .when(self.has("required") && empty, "required", "")
            .put("name", self.p.name.clone().filter(|_| !self.sends()))
            .set("aria-label", self.label())
            .when(self.p.error.is_some(), "aria-invalid", "true")
            .put("aria-describedby", told.then(|| format!("{}-hint", self.id)));
        Part { main: true, ..input }
    }

    fn icon<N>(&self) -> Part<N> {
        let usual = || match self.shape() {
            "avatar" | "cover" => Visual::from(icons::camera()),
            "button" => icons::upload().into(),
            _ => icons::cloud_upload().into(),
        };
        part("span", crate::tw("ot-up-badge", self.p.icon_class.as_deref())).set("aria-hidden", "true").add(Kid::from(self.p.icon.clone().unwrap_or_else(usual)))
    }

    fn words<N>(&self, tray: &Tray) -> Part<N> {
        let title = match (self.verdict(tray), &tray.over) {
            (Some(true), Some(kinds)) => self.p.drop_text.clone().unwrap_or_else(|| match kinds.len() {
                0 | 1 => "Let go to add it".into(),
                more if self.many() => format!("Let go to add {more} files"),
                _ => "Only one file can be added".into(),
            }),
            (Some(false), _) => format!("Only {} can be added", self.taken()),
            _ => self.label(),
        };
        part("span", "ot-up-words")
            .add(part("span", crate::tw("ot-up-title", self.p.title_class.as_deref())).key(title.clone()).say(title).all(self.star()))
            .all(self.hint().map(|hint| part("span", crate::tw("ot-up-hint", self.p.hint_class.as_deref())).set("id", format!("{}-hint", self.id)).say(hint)))
    }

    fn star<N>(&self) -> Option<Part<N>> {
        self.has("required").then(|| part("span", "ot-up-star").set("aria-hidden", "true").say("*"))
    }

    fn camera<N>(&self) -> Option<Part<N>> {
        self.has("camera").then(|| {
            let shoot = button("ot-up-pill", Act::File(0, Deed::Camera)).when(self.off(), "disabled", "").add(Kid::from(Visual::from(icons::camera()))).say("Take a photo");
            let taken = part("input", "").set("type", "file").set("id", format!("{}-cam", self.id)).set("accept", "image/*").set("capture", "environment").set("hidden", "").set("tabindex", "-1").set("aria-hidden", "true");
            part("span", "ot-up-more").add(taken).add(shoot)
        })
    }

    fn zone<N>(&self, tray: &Tray, kids: Vec<N>) -> Part<N> {
        let mut zone = part("div", crate::tw("ot-up-zone", self.p.zone_class.as_deref())).add(Kid::Draw(EDGE.into())).add(self.input(tray));
        if self.p.lock.is_some() {
            zone = zone.on("click", Act::File(0, Deed::Locked));
        }
        let mut art = part("span", "ot-up-art").set("aria-hidden", "true");
        if self.shape() != "bar" {
            art = art.all(["image", "pdf", "audio"].map(|kind| part("span", "ot-up-leaf").set("data-kind", kind)));
        }
        let go = part("span", "ot-up-go").set("aria-hidden", "true").say(self.p.button.clone().unwrap_or_else(|| "Browse".into()));
        zone.add(art.add(if self.busy() { spinner() } else { self.icon() })).add(self.words(tray)).add(go).all(self.camera()).all(kids.into_iter().map(Kid::Own))
    }

    fn press<N>(&self, tray: &Tray, kids: Vec<N>) -> Part<N> {
        let look = &self.p.look;
        let paint = look.variant_or(Variant::Outline).paint(look.tone());
        let class = crate::tw(&cx(&[PRESS, look.pick(PRESSES), look.radius_or(Radius::Lg).class(), &paint]), self.p.zone_class.as_deref());
        let name = part("span", "truncate").say(self.p.button.clone().unwrap_or_else(|| self.label())).all(self.star());
        let art = if self.busy() { spinner() } else { self.icon() };
        let told = self.hint().map(|hint| part("span", crate::tw("ot-up-hint", self.p.hint_class.as_deref())).set("id", format!("{}-hint", self.id)).say(hint));
        part("div", "ot-up-line").add(part("div", class).add(self.input(tray)).add(art).add(name)).all(self.camera()).all(told).all(kids.into_iter().map(Kid::Own))
    }

    fn photo_box<N>(&self, tray: &Tray, kids: Vec<N>) -> Part<N> {
        let file = tray.files.iter().find(|file| file.counts());
        let mut face = part("div", crate::tw("ot-up-face", self.p.zone_class.as_deref())).add(Kid::Draw(EDGE.into())).add(self.input(tray));
        if self.p.lock.is_some() {
            face = face.on("click", Act::File(0, Deed::Locked));
        }
        if let Some(file) = file {
            face = face.set("data-stage", file.stage.name()).set("data-file", file.id.to_string());
            if !file.thumb.is_empty() {
                face = face.add(part("img", "ot-up-photo").key(format!("{}{}", file.id, file.thumb.len())).set("src", file.thumb.to_string()).set("alt", file.name.clone()));
            }
        }
        face = face.add(part("span", "ot-up-veil").set("aria-hidden", "true").add(if self.busy() || file.is_some_and(|file| file.stage == Stage::Preparing) { spinner() } else { self.icon() }));
        if self.shape() == "avatar" {
            face = face.add(Kid::Draw(RING.into()));
        } else {
            face = face.all(file.filter(|file| file.stage.moving()).map(|_| part("span", "ot-up-bar").set("aria-hidden", "true")));
        }
        let mut tools = part("span", "ot-up-acts");
        if let Some(file) = file.filter(|_| !self.off()) {
            tools = tools.all(self.edits(file)).all(self.steers(file)).add(self.remover(file));
        }
        let state = file.map(|file| part("span", "ot-up-meta").set("data-stage", file.stage.name()).say(self.meta(file)));
        let side = part("div", "ot-up-side").add(self.words(tray)).all(state).add(tools).all(self.camera()).all(kids.into_iter().map(Kid::Own));
        part("div", "ot-up-portrait").add(face).add(side)
    }

    fn meta(&self, file: &Upfile) -> String {
        match file.stage {
            Stage::Refused | Stage::Failed | Stage::Resting => file.why.clone(),
            Stage::Preparing => "Getting ready".into(),
            Stage::Waiting => "Waiting".into(),
            Stage::Paused => format!("Paused at {}%", file.percent()),
            Stage::Sending => format!("{} of {} · {}%", size_text(file.sent), size_text(file.size), file.percent()),
            Stage::Ready | Stage::Done => {
                let mut words = Vec::new();
                if file.was > file.size {
                    words.push(format!("{} → {}", size_text(file.was), size_text(file.size)));
                } else if file.size > 0 || !file.given {
                    words.push(size_text(file.size));
                }
                if file.width > 0 {
                    words.push(format!("{} × {}", file.width, file.height));
                }
                if file.seconds > 0.0 {
                    words.push(clock(file.seconds));
                }
                words.join(" · ")
            }
        }
    }

    fn remover<N>(&self, file: &Upfile) -> Part<N> {
        let word = if file.stage == Stage::Refused { "Dismiss" } else { "Remove" };
        small(format!("{word} {}", file.name), Act::File(file.id, Deed::Remove), icons::x())
    }

    fn edits<N>(&self, file: &Upfile) -> Vec<Part<N>> {
        let can = file.raster() && file.stage == Stage::Ready;
        let turn = (can && self.has("turn")).then(|| small(format!("Turn {}", file.name), Act::File(file.id, Deed::Turn), icons::rotate_cw()));
        let crop = (can && self.crops()).then(|| small(format!("Crop {}", file.name), Act::File(file.id, Deed::Crop), icons::crop()));
        turn.into_iter().chain(crop).collect()
    }

    fn steers<N>(&self, file: &Upfile) -> Option<Part<N>> {
        let (word, deed, icon): (_, _, Visual) = match file.stage {
            Stage::Sending if self.pauses(file) => ("Pause", Deed::Hold, icons::pause().into()),
            Stage::Paused => ("Resume", Deed::Go, icons::play().into()),
            Stage::Failed => ("Try again:", Deed::Again, icons::refresh_cw().into()),
            Stage::Ready if self.has("manual") && self.sends() && !file.given => ("Send", Deed::Go, icons::upload().into()),
            _ => return None,
        };
        Some(small(format!("{word} {}", file.name), Act::File(file.id, deed), icon))
    }

    fn thumb<N>(&self, file: &Upfile) -> Part<N> {
        let art = if file.thumb.is_empty() {
            let end = file.extension();
            part("span", "ot-up-sheet").set("aria-hidden", "true").say(if end.is_empty() || end.len() > 4 { "file".into() } else { end })
        } else {
            part("img", "ot-up-photo").set("src", file.thumb.to_string()).set("alt", "").set("draggable", "false")
        };
        let plays = file.kind() == Kind::Video && !file.thumb.is_empty();
        let mark = plays.then(|| sign("ot-up-plays", icons::play()));
        if self.has("preview") && self.sees(file) {
            button("ot-up-thumb", Act::File(file.id, Deed::View)).set("popovertarget", format!("{}-view", self.id)).set("aria-label", format!("Look at {}", file.name)).add(art).all(mark)
        } else {
            part("span", "ot-up-thumb").add(art).all(mark)
        }
    }

    fn name<N>(&self, file: &Upfile) -> Part<N> {
        let end = file.name.rfind('.').filter(|at| *at > 0 && file.name.len() - at <= 8).unwrap_or(file.name.len());
        let (stem, end) = file.name.split_at(end);
        let place = if file.path.is_empty() { None } else { file.path.rsplit_once('/').map(|(place, _)| format!("{place}/")) };
        let link = safe(&file.url) && file.is_done();
        part(if link { "a" } else { "span" }, "ot-up-name")
            .set("title", if file.path.is_empty() { file.name.clone() } else { file.path.clone() })
            .put("href", link.then(|| file.url.clone()))
            .when(link, "target", "_blank")
            .when(link, "rel", "noopener")
            .all(place.map(|place| part("span", "ot-up-place").say(place)))
            .add(part("span", "ot-up-stem").say(stem))
            .add(part("span", "ot-up-end").say(end))
    }

    fn row<N>(&self, tray: &Tray, file: &Upfile, movable: bool) -> Part<N> {
        let mark = match file.stage {
            Stage::Done => Some(Kid::Draw(TICK.into())),
            Stage::Failed | Stage::Refused => Some(Kid::Draw(OOPS.into())),
            Stage::Preparing | Stage::Waiting | Stage::Resting => Some(Kid::Part(spinner())),
            _ => None,
        };
        let mut acts = part("span", "ot-up-acts");
        if !self.off() {
            if movable && file.counts() {
                acts = acts.all([(-1, "up", icons::chevron_up()), (1, "down", icons::chevron_down())].map(|(way, word, icon)| {
                    let mut nudge = small(format!("Move {} {word}", file.name), Act::File(file.id, Deed::Shift(way)), icon);
                    nudge.attrs[0].1.push_str(" ot-up-nudge");
                    nudge
                }));
            }
            acts = acts.all(self.edits(file)).all(self.steers(file)).add(self.remover(file));
        }
        let main = part("span", "ot-up-main").add(self.name(file)).add(part("span", "ot-up-meta").say(self.meta(file))).all(file.stage.moving().then(|| {
            part("span", "ot-up-bar").set("role", "progressbar").set("aria-label", format!("Sending {}", file.name)).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", file.percent().to_string())
        }));
        let mut row = part("li", crate::tw("ot-up-row", self.p.file_class.as_deref()))
            .key(format!("file-{}", file.id))
            .set("data-file", file.id.to_string())
            .set("data-kind", file.kind().name())
            .set("data-stage", file.stage.name())
            .when(file.leaving, "data-leaving", "true")
            .when(tray.grip == Some(file.id), "data-held", "true");
        if movable && file.counts() && !self.off() {
            let label = format!("Move {}. Use the arrow keys", file.name);
            row = row.on("pointerenter", Act::File(file.id, Deed::Over)).add(
                button("ot-up-grip", Act::Yes).set("aria-label", label).on("pointerdown", Act::File(file.id, Deed::Grip)).on("keydown", Act::File(file.id, Deed::GripKey)).add(Kid::from(Visual::from(icons::grip_vertical()))),
            );
        }
        row.add(self.thumb(file)).add(main).add(part("span", "ot-up-mark").set("aria-hidden", "true").all(mark)).add(acts)
    }

    fn list<N>(&self, tray: &Tray) -> Part<N> {
        let shown: Vec<&Upfile> = tray.files.iter().filter(|file| !self.photo() || file.stage == Stage::Refused).filter(|_| !self.has("nolist")).collect();
        let movable = self.has("sort") && shown.iter().filter(|file| file.counts()).count() > 1;
        part("ul", "ot-up-list").set("aria-label", format!("{}: files", self.label())).when(shown.is_empty(), "hidden", "").all(shown.into_iter().map(|file| self.row(tray, file, movable)))
    }

    fn tools<N>(&self, tray: &Tray) -> Option<Part<N>> {
        let kept = tray.kept();
        let ready = kept.iter().filter(|file| !file.given && matches!(file.stage, Stage::Ready | Stage::Failed | Stage::Paused)).count();
        let sending = kept.iter().any(|file| matches!(file.stage, Stage::Sending | Stage::Waiting));
        let mut bar = part("div", "ot-up-tools");
        let mut any = false;
        if self.has("totals") && !kept.is_empty() {
            any = true;
            let (sent, all) = tray.weight();
            let count = match self.most().filter(|_| self.many()) {
                Some(most) => format!("{} of {most} files", kept.len()),
                None => format!("{} {}", kept.len(), if kept.len() == 1 { "file" } else { "files" }),
            };
            let mut words = vec![count];
            if sending {
                words.push(format!("{} of {}", size_text(sent), size_text(all)));
                if tray.speed > 1.0 {
                    words.push(format!("{}/s", size_text(tray.speed as u64)));
                    words.push(left((all - sent) as f64 / tray.speed));
                }
            } else {
                let whole = size_text(kept.iter().map(|file| file.size).sum());
                words.push(self.p.max_total.map_or(whole.clone(), |most| format!("{whole} of {}", size_text(most.0))));
            }
            let part_of = self.p.max_total.is_some() || sending;
            bar = bar.add(part("span", "ot-up-count").say(words.join(" · ")).all(part_of.then(|| part("span", "ot-up-bar ot-up-whole").set("aria-hidden", "true"))));
        }
        if !self.off() {
            if self.has("clear") && kept.len() > 1 {
                any = true;
                bar = bar.add(button("ot-ck-tool", Act::File(0, Deed::Clear)).say("Remove all"));
            }
            if !tray.undo.is_empty() {
                any = true;
                bar = bar.add(undo_button().key(format!("undo{}", tray.stamp)));
            }
            if self.has("manual") && self.sends() && ready > 0 {
                any = true;
                let word = self.p.send_text.clone().unwrap_or_else(|| if ready == 1 { "Send 1 file".into() } else { format!("Send {ready} files") });
                bar = bar.add(button("ot-up-send", Act::File(0, Deed::SendAll)).add(Kid::from(Visual::from(icons::upload()))).say(word));
            }
        }
        any.then_some(bar)
    }

    fn cropper<N>(&self, tray: &Tray, frame: &Frame) -> Part<N> {
        let name = tray.file(frame.id).map(|file| file.name.clone()).unwrap_or_default();
        let act = |deed| Act::File(frame.id, deed);
        let mut stage = part("div", "ot-up-stage")
            .set("tabindex", "0")
            .set("role", "group")
            .set("aria-label", format!("Crop {name}. Drag or use the arrow keys, plus and minus to zoom"))
            .when(self.shape() == "avatar", "data-circle", "true")
            .when(frame.grab.is_some(), "data-grab", "true")
            .on("pointerdown", act(Deed::Pan))
            .on("pointermove", act(Deed::PanMove))
            .on("pointerup", act(Deed::PanStop))
            .on("pointercancel", act(Deed::PanStop))
            .on("keydown", act(Deed::PanKey));
        if !frame.image.is_empty() {
            stage = stage.add(part("img", "").set("src", frame.image.to_string()).set("alt", "").set("draggable", "false"));
        }
        stage = stage.add(part("span", "ot-up-thirds").set("aria-hidden", "true"));
        if frame.busy {
            stage = stage.add(spinner());
        }
        let zoom = part("input", "ot-up-zoom").set("type", "range").set("min", "100").set("max", "400").set("value", format!("{:.0}", frame.zoom * 100.0)).set("aria-label", "Zoom").on("input", act(Deed::Zoom));
        let line = part("div", "ot-up-zooms").add(sign("", icons::minus())).add(zoom).add(sign("", icons::plus())).add(small("Turn".into(), act(Deed::Turn), icons::rotate_cw()));
        let ends = part("div", "ot-up-ends").add(button("ot-ck-tool", act(Deed::CropSkip)).say("Use it whole")).add(button("ot-up-send", act(Deed::CropDone)).when(frame.busy, "disabled", "").say("Crop"));
        part("div", "ot-up-crop").key(format!("crop{}", frame.id)).add(stage).add(line).add(ends)
    }

    fn viewer<N>(&self, tray: &Tray) -> Part<N> {
        let mut view = part("div", "ot-up-view").set("id", format!("{}-view", self.id)).set("popover", "auto").set("role", "dialog").set("aria-label", "Preview").on("toggle", Act::File(0, Deed::Toggled));
        let Some((file, large)) = tray.view.as_ref().and_then(|(id, large)| Some((tray.file(*id)?, large))) else { return view };
        let seen: Vec<u32> = tray.kept().iter().filter(|file| self.sees(file)).map(|file| file.id).collect();
        let body = match file.kind() {
            Kind::Video if !large.is_empty() => part("video", "").set("src", large.to_string()).set("controls", "").set("playsinline", ""),
            Kind::Audio if !large.is_empty() => part("audio", "").set("src", large.to_string()).set("controls", ""),
            _ if !file.text.is_empty() => part("pre", "").say(file.text.to_string()),
            Kind::Video | Kind::Audio => spinner(),
            _ => part("img", "").set("src", if large.is_empty() { file.thumb.to_string() } else { large.to_string() }).set("alt", file.name.clone()),
        };
        let close = small("Close".into(), Act::Yes, icons::x()).set("popovertarget", format!("{}-view", self.id)).set("popovertargetaction", "hide");
        view = view.add(part("div", "ot-up-top").add(part("span", "ot-up-name").add(part("span", "ot-up-stem").say(file.name.clone()))).add(part("span", "ot-up-meta").say(self.meta(file))).add(close));
        view = view.add(part("div", "ot-up-big").key(format!("big{}", file.id)).set("data-kind", file.kind().name()).add(body));
        if seen.len() > 1 {
            let step = |word: &str, way, icon: Visual| small(word.into(), Act::File(file.id, Deed::Step(way)), icon);
            let at = seen.iter().position(|id| *id == file.id).unwrap_or(0) + 1;
            view = view.add(part("div", "ot-up-steps").add(step("Previous file", -1, icons::chevron_left().into())).add(part("span", "").say(format!("{at} of {}", seen.len()))).add(step("Next file", 1, icons::chevron_right().into())));
        }
        view
    }

    fn sent<N>(&self, tray: &Tray) -> Vec<Part<N>> {
        let Some(name) = &self.p.name else { return Vec::new() };
        let hidden = |name: String, value: &str| part("input", "").set("type", "hidden").set("name", name).set("value", value);
        let mut out = Vec::new();
        for file in tray.files.iter().filter(|file| file.counts()) {
            if file.given {
                out.push(hidden(format!("{name}_kept"), if file.url.is_empty() { &file.name } else { &file.url }));
            } else if self.sends() && file.is_done() {
                out.push(hidden(name.clone(), if file.reply.is_empty() { &file.name } else { &file.reply }));
            }
        }
        out
    }

    fn moving(&self, tray: &Tray) -> String {
        let mine = format!(".ot-ck-{}", self.uid);
        let mut out = String::new();
        for file in tray.files.iter().filter(|file| file.stage.moving() || self.photo()) {
            out.push_str(&format!("{mine} [data-file=\"{}\"]{{--up-at:{}}}", file.id, f64::from(file.percent()) / 100.0));
        }
        if self.has("totals") {
            let (sent, all) = tray.weight();
            let whole: u64 = tray.kept().iter().map(|file| file.size).sum();
            let sending = tray.files.iter().any(|file| matches!(file.stage, Stage::Sending | Stage::Waiting));
            let (part, all) = if sending { (sent, all) } else { (whole, self.p.max_total.map_or(whole, |most| most.0)) };
            out.push_str(&format!("{mine} .ot-up-whole{{--up-at:{:.4}}}", if all > 0 { (part as f64 / all as f64).min(1.0) } else { 0.0 }));
        }
        if let Some(frame) = &tray.frame {
            let ratio = self.ratio();
            let (wide, tall) = frame.spread(ratio);
            out.push_str(&format!("{mine} .ot-up-stage{{width:{:.3}rem;aspect-ratio:{ratio}}}", stage_size(ratio).0 / 16.0));
            out.push_str(&format!("{mine} .ot-up-stage img{{width:{:.2}%;height:{:.2}%;left:{:.2}%;top:{:.2}%}}", wide * 100.0, tall * 100.0, -frame.x * 100.0, -frame.y * 100.0));
        }
        if self.shape() == "cover" {
            out.push_str(&format!("{mine} .ot-up-face{{aspect-ratio:{}}}", self.ratio()));
        }
        out
    }

    pub fn draw<N>(&self, tray: &Tray, kids: Vec<N>) -> Part<N> {
        let p: &Upload<()> = &self.p;
        let face = Face { look: &p.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let hued = p.look.color.is_some();
        let mut root = face.root(&self.uid, "ot-up", &tray.mind());
        if let Some((_, shown)) = root.attrs.iter_mut().find(|(name, _)| *name == "data-hue" && !hued) {
            *shown = "orange".into();
        }
        let words: Vec<&'static str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        let empty = !tray.files.iter().any(Upfile::counts);
        root = root
            .set("id", format!("{}-box", self.id))
            .set("data-drop", "true")
            .set("data-shape", self.shape().to_string())
            .put("data-motion", p.motion.clone().filter(|motion| motion == "none"))
            .when(self.off(), "data-off", "true")
            .when(self.busy(), "aria-busy", "true")
            .when(empty, "data-empty", "true")
            .when(p.error.is_some(), "data-bad", "true")
            .when(self.has("multiple"), "data-many", "true")
            .put("data-over", self.verdict(tray).map(|good| if good { "yes" } else { "no" }.into()))
            .when(tray.shakes > 0, "data-shake", if tray.shakes % 2 == 0 { "even" } else { "odd" })
            .on("pointerup", Act::File(0, Deed::Loose));
        let list = self.list(tray);
        let zone = match self.shape() {
            "button" => self.press(tray, kids),
            "avatar" | "cover" => self.photo_box(tray, kids),
            _ => self.zone(tray, kids),
        };
        root = root.add(part("div", "ot-up-body").add(zone).add(list)).all(tray.frame.as_ref().map(|frame| self.cropper(tray, frame))).all(self.tools(tray));
        root = root.all(self.said().map(|(tone, text)| message(&self.id, tone, &text)));
        root = root.add(part("span", "sr-only").set("role", "status").say(tray.said.clone())).all(self.sent(tray));
        if self.has("preview") {
            root = root.add(self.viewer(tray));
        }
        let mut wants = Wants::new(&p.look, p.motion.as_ref());
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues.push("orange");
        wants.shape = drop_css::sheet(&drop_css::Wear {
            shape: self.shape(),
            variant: p.look.variant,
            words: &words,
            crop: self.crops(),
            preview: self.has("preview"),
            sort: self.has("sort"),
        });
        root.add(samples()).add(face.style(&wants, "")).add(part("style", "").add(Kid::Text(self.moving(tray))))
    }
}
