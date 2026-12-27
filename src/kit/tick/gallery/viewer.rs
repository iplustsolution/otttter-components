use super::live::{placed, Deed, Eye, Mood};
use super::view::{act, face, icon, picture};
use super::{math, Gallery, Pictured};
use crate::icons;
use crate::kit::tick::{button, part, Part};

pub const GROW: f64 = 1.35;
const BESIDE: usize = 14;
const FEW: usize = 4;
const REACH: usize = 3;
const TOOLS: [&str; 13] = ["like", "zoom", "play", "compare", "rotate", "flip", "fill", "share", "download", "original", "info", "all", "full"];

pub fn tools(p: &Gallery<()>, pops: bool) -> Vec<&'static str> {
    let many = p.items().len() > 1;
    let fits = |name: &str| match name {
        "all" | "compare" => pops && many,
        "play" => many,
        "fill" => pops,
        "full" => !pops,
        "info" => p.items().iter().any(Pictured::has_details),
        _ => true,
    };
    let usual = |name: &str| match name {
        "zoom" | "play" | "fill" | "info" | "all" | "full" => p.lay() != "story",
        "flip" => p.has("rotate"),
        "compare" => false,
        word => p.has(word),
    };
    let given = p.tools.as_ref();
    TOOLS.into_iter().filter(|name| fits(name) && given.map_or_else(|| usual(name), |given| given.iter().any(|one| one == name))).collect()
}

pub fn striped(p: &Gallery<()>) -> bool {
    p.items().len() > 1 && p.thumbs.as_deref().map(str::trim) != Some("none") && p.lay() != "story"
}

fn tool<N>(name: &'static str, label: &str, look: icons::Icon, deed: Deed) -> Part<N> {
    button("ot-gl-tool", act(deed)).key(format!("{name} {label}")).set("data-do", name).set("aria-label", label).add(icon(look)).add(tip(label))
}

fn tip<N>(label: &str) -> Part<N> {
    part("span", "ot-gl-tip").set("aria-hidden", "true").say(label)
}

pub(crate) fn safe(color: &str) -> String {
    color.chars().filter(|letter| letter.is_alphanumeric() || "#(),.%/ -".contains(*letter)).collect()
}

pub(crate) struct Scene<'a> {
    p: &'a Gallery<()>,
    eye: &'a Eye<'a>,
    pops: bool,
    pub at: usize,
    pub spot: usize,
    place: i64,
}

impl<'a> Scene<'a> {
    pub fn new(p: &'a Gallery<()>, eye: &'a Eye<'a>, pops: bool) -> Scene<'a> {
        let spot = eye.run.iter().position(|at| *at == eye.album.at).unwrap_or(0);
        let at = eye.run.get(spot).copied().unwrap_or(0);
        Scene { p, eye, pops, at, spot, place: placed(eye.mood.spin, spot, eye.run.len()) }
    }

    fn mood(&self) -> &Mood {
        self.eye.mood
    }

    fn many(&self) -> usize {
        self.eye.run.len()
    }

    fn live(&self) -> bool {
        !self.pops || self.mood().open
    }

    fn item(&self) -> Option<&Pictured> {
        self.p.items().get(self.at)
    }

    pub fn picture_at(&self, place: i64) -> usize {
        self.eye.run.get(place.rem_euclid(self.many().max(1) as i64) as usize).copied().unwrap_or(0)
    }

    fn halted(&self) -> bool {
        let mood = self.mood();
        mood.info || mood.all || mood.hold.is_some() || mood.seen.near() || mood.pair.is_some() || self.item().is_some_and(|item| item.video.is_some())
    }

    fn frame<N>(&self, at: usize, mine: bool) -> Part<N> {
        let Some(item) = self.p.items().get(at) else { return part("div", "ot-gl-frame") };
        let frame = part("div", "ot-gl-frame").when(item.size.is_some(), "data-r", "");
        if self.mood().broken.contains(&at) {
            return part("div", "ot-gl-frame").add(part("div", "ot-gl-lost").set("role", "img").set("aria-label", format!("{} could not be loaded", self.eye.name(self.p, at))).add(icon(icons::image_off())).add(part("span", "").say("This picture could not be loaded")));
        }
        if let Some((show, mind)) = self.eye.film.filter(|_| mine) {
            return part("div", "ot-gl-frame").set("data-film", "").on("click", act(Deed::Calm)).add(show.draw(mind));
        }
        let eager = self.live() && self.many() > 1 || self.pops && self.mood().open;
        let low = item.blur.clone().or_else(|| item.full.as_ref().map(|_| item.src.clone())).map(|src| picture("ot-gl-under", &src, &Pictured::default()));
        let size = |of: f64| (of.round() as u64).to_string();
        let big = part("img", "")
            .set("class", crate::tw("ot-gl-img", self.p.image_class.as_deref()))
            .set("src", item.big_src())
            .set("alt", item.says())
            .put("width", item.size.map(|(wide, _)| size(wide)))
            .put("height", item.size.map(|(_, tall)| size(tall)))
            .set("loading", if eager { "eager" } else { "lazy" })
            .set("decoding", "async")
            .set("draggable", "false")
            .on("error", act(Deed::Broken(at)));
        let pins = item.pins.iter().filter(|_| mine).enumerate().map(|(turn, pin)| {
            let words = part("span", "").say(pin.text.clone()).all(pin.note.clone().map(|note| part("small", "").say(note)));
            let made = match &pin.href {
                Some(href) => part("a", "ot-gl-pin").set("href", href.clone()).on("click", act(Deed::Calm)),
                None => button("ot-gl-pin", act(Deed::Calm)),
            };
            made.set("data-pin", turn.to_string()).add(words)
        });
        frame.when(mine, "data-mine", "").on("click", act(Deed::Tap)).all(low).add(big).all(pins)
    }

    fn slide<N>(&self, place: i64, at: usize, side: &str, rules: &mut String) -> Part<N> {
        let mine = side == "0";
        let odd = mine && self.mood().turn % 2 != 0;
        if let Some((wide, tall)) = self.p.items().get(at).and_then(|item| item.size) {
            rules.push_str(&format!("BOX [data-p=\"{place}\"] .ot-gl-frame{{--r:{:.4};--w:{:.0}px}}", wide / tall, wide * GROW));
        }
        part("div", "ot-gl-slide")
            .key(format!("slide {place}"))
            .set("data-d", side)
            .set("data-p", place.to_string())
            .when(!mine && self.mood().pair.is_none(), "aria-hidden", "true")
            .when(!mine && self.mood().pair.is_none(), "inert", "")
            .add(part("div", "ot-gl-seen").add(part("div", "ot-gl-turn").when(odd, "data-odd", "").add(self.frame(at, mine))))
    }

    fn slides<N>(&self, rules: &mut String) -> Vec<Part<N>> {
        if self.many() == 0 {
            return Vec::new();
        }
        let mut all = Vec::new();
        if let Some(pair) = self.mood().pair {
            all.push(self.slide(self.place, self.at, "0", rules));
            all.push(self.slide(self.place + 1, pair, "1", rules));
            return all;
        }
        let round = !self.p.has("ends") && self.p.lay() != "story";
        if self.live() && self.many() > 1 {
            if let Some(left) = self.mood().left {
                all.push(self.slide(left, self.picture_at(left), "out", rules));
            }
            for (by, side) in [(-1, "-1"), (1, "1")] {
                if math::step(self.spot, by, self.many(), round).is_some() {
                    all.push(self.slide(self.place + by, self.picture_at(self.place + by), side, rules));
                }
            }
        }
        all.push(self.slide(self.place, self.at, "0", rules));
        all
    }

    pub fn stage<N>(&self, rules: &mut String) -> Part<N> {
        let mood = self.mood();
        let near = mood.seen.near();
        let held = mood.hold.is_some_and(|hold| hold.axis.is_some());
        let slides = self.slides(rules);
        if near {
            rules.push_str(&format!("BOX [data-d=\"0\"] .ot-gl-seen{{translate:{:.1}px {:.1}px;scale:{:.4}}}", mood.seen.x, mood.seen.y, mood.seen.zoom));
        }
        if mood.pull.1 != 0.0 {
            let gone = (mood.pull.1.abs() / 420.0).min(1.0);
            rules.push_str(&format!("BOX [data-d=\"0\"]{{translate:{:.0}px {:.0}px;scale:{:.3}}}BOX{{--gl-shade:{:.2}}}", mood.pull.0, mood.pull.1, 1.0 - gone * 0.3, 1.0 - gone * 0.85));
        } else if mood.pull.0 != 0.0 {
            rules.push_str(&format!("BOX .ot-gl-slide{{--gl-x:{:.0}px}}", mood.pull.0));
        }
        if mood.turn != 0 || mood.mirror {
            rules.push_str(&format!("BOX [data-d=\"0\"] .ot-gl-turn{{rotate:{}deg;transform:scaleX({})}}", mood.turn * 90, if mood.mirror { -1 } else { 1 }));
        }
        for (turn, pin) in self.item().map(|item| item.pins.iter().enumerate()).into_iter().flatten() {
            rules.push_str(&format!("BOX [data-pin=\"{turn}\"]{{left:{}%;top:{}%}}", pin.x, pin.y));
        }
        let mid = part("div", "ot-gl-mid").all(slides);
        let grab = part("div", "ot-gl-grab");
        let grab = if self.pops { grab.add(mid) } else { grab.on("pointerenter", act(Deed::Corner)).add(mid.on("pointerenter", act(Deed::Middle))) };
        let stage = part("div", "ot-gl-stage")
            .key("stage")
            .set("id", format!("{}-stage", self.eye.id))
            .set("tabindex", "0")
            .when(self.pops, "autofocus", "")
            .set("role", "group")
            .set("aria-label", if self.many() > 1 { "Picture, use the arrow keys" } else { "Picture" })
            .when(near, "data-near", "")
            .when(mood.hold.is_some() || mood.pinch.is_some(), "data-hold", "")
            .when(held || mood.pinch.is_some(), "data-press", "")
            .when(mood.rolling.is_some(), "data-roll", "")
            .on("keydown", act(Deed::Key(true)))
            .on("pointerdown", act(Deed::Down))
            .on("pointermove", act(Deed::Move))
            .on("pointerup", act(Deed::Up))
            .on("pointercancel", act(Deed::Cancel))
            .on("touchstart", act(Deed::Finger))
            .on("click", act(Deed::Out))
            .add(grab);
        let stage = if mood.pinch.is_some() { stage.on("touchmove", act(Deed::Touch)) } else { stage };
        if self.pops {
            stage.on("pointerenter", act(Deed::Corner)).on("wheel", act(Deed::Wheel))
        } else {
            stage
        }
    }

    fn keys<N>(&self) -> Vec<Part<N>> {
        let mood = self.mood();
        let pressed = |made: Part<N>, on: bool| made.set("aria-pressed", on.to_string());
        let Some(item) = self.item() else { return Vec::new() };
        let mut out = Vec::new();
        for name in tools(self.p, self.pops) {
            match name {
                "like" => out.push(pressed(tool(name, "Like", icons::heart(), Deed::Like(self.at)), self.eye.liked(self.at))),
                "zoom" if item.video.is_none() => {
                    out.push(tool(name, "Zoom out", icons::zoom_out(), Deed::Zoom(-1)).set("data-wide", "").when(!mood.seen.near(), "aria-disabled", "true"));
                    out.push(tool(name, "Zoom in", icons::zoom_in(), Deed::Zoom(1)).set("data-wide", "").when(mood.seen.zoom >= math::MOST, "aria-disabled", "true"));
                }
                "play" if self.many() > 1 => out.push(if self.eye.play { tool(name, "Pause the slideshow", icons::pause(), Deed::Play) } else { tool(name, "Play as a slideshow", icons::play(), Deed::Play) }),
                "compare" => out.push(pressed(tool(name, "Compare with the next", icons::columns_2(), Deed::Pair), mood.pair.is_some()).set("data-wide", "")),
                "rotate" => out.push(tool(name, "Rotate", icons::rotate_cw(), Deed::Rotate)),
                "flip" => out.push(pressed(tool(name, "Flip", icons::move_horizontal(), Deed::Mirror), mood.mirror).set("data-wide", "")),
                "fill" => out.push(pressed(tool(name, "Fill the screen", icons::maximize(), Deed::Fill), mood.fill).set("data-wide", "")),
                "share" => out.push(tool(name, "Share", icons::share_2(), Deed::Share)),
                "download" => {
                    let link = part("a", "ot-gl-tool").key("download").set("data-do", "download").set("href", item.big_src()).set("download", "").set("aria-label", "Download");
                    out.push(link.add(icon(icons::download())).add(tip("Download")));
                }
                "original" => {
                    let link = part("a", "ot-gl-tool").key("original").set("data-do", "original").set("data-wide", "").set("href", item.big_src()).set("target", "_blank").set("rel", "noreferrer").set("aria-label", "Open the original");
                    out.push(link.add(icon(icons::external_link())).add(tip("Open the original")));
                }
                "info" if item.has_details() => out.push(pressed(tool(name, "Details", icons::info(), Deed::Info), mood.info).put("aria-controls", self.live().then(|| format!("{}-info", self.eye.id)))),
                "all" => out.push(tool(name, "All pictures", icons::layout_grid(), Deed::All)),
                "full" => out.push(pressed(tool(name, "Full screen", icons::expand(), Deed::Full), mood.full)),
                _ => {}
            }
        }
        out
    }

    fn count<N>(&self) -> Part<N> {
        part("span", "ot-gl-count").key("count").set("aria-live", if self.eye.play { "off" } else { "polite" }).say(format!("{} / {}", self.spot + 1, self.many()))
    }

    fn who<N>(&self) -> Option<Part<N>> {
        let item = self.item()?;
        let name = item.author.clone()?;
        let more = item.place.clone().or_else(|| item.date.clone()).map(|more| part("small", "").say(more));
        Some(part("div", "ot-gl-who").key("who").all(face(item)).add(part("div", "").say(name).all(more)))
    }

    fn top<N>(&self) -> Part<N> {
        let shut = self.pops.then(|| {
            let made = tool("close", "Close", icons::x(), Deed::Shut);
            made.set("popovertarget", self.eye.pop()).set("popovertargetaction", "hide")
        });
        let story = self.p.lay() == "story";
        let who = if story { self.who() } else { None };
        let play = (story && self.p.tools.is_none()).then(|| if self.eye.play { tool("play", "Pause", icons::pause(), Deed::Play) } else { tool("play", "Play", icons::play(), Deed::Play) });
        let lead = who.or_else(|| (self.many() > 1).then(|| self.count()));
        part("div", "ot-gl-top").key("top").all(lead).all(self.keys()).all(play).all(shut)
    }

    fn words<N>(&self) -> Option<Part<N>> {
        let item = self.item()?;
        if item.title.is_none() && item.text.is_none() {
            return None;
        }
        let words = part("div", "ot-gl-words").key(format!("words {}", self.at));
        Some(words.all(item.title.clone().map(|title| part("b", "").say(title))).all(item.text.clone().map(|text| part("span", "").say(text))))
    }

    fn thumb<N>(&self, spot: usize, at: usize) -> Part<N> {
        let item = &self.p.items()[at];
        button("ot-gl-thumb", act(Deed::Jump(spot)))
            .key(self.eye.keys[at].clone())
            .set("aria-label", format!("Show {}", self.eye.name(self.p, at)))
            .when(spot == self.spot, "aria-current", "true")
            .add(picture("ot-gl-img", &item.src, item))
    }

    pub fn strip<N>(&self, rules: &mut String) -> Option<Part<N>> {
        if !striped(self.p) || !self.live() || self.many() < 2 {
            return None;
        }
        let (from, to) = (self.spot.saturating_sub(BESIDE), (self.spot + BESIDE + 1).min(self.many()));
        let middle = if self.many() <= FEW { (self.many() - 1) as f64 / 2.0 } else { self.spot as f64 };
        rules.push_str(&format!("BOX .ot-gl-run{{--n:{middle}}}"));
        let thumbs = (from..to).map(|spot| {
            rules.push_str(&format!("BOX [data-t=\"{spot}\"]{{--n:{spot}}}"));
            self.thumb(spot, self.eye.run[spot]).set("data-t", spot.to_string()).when(spot.abs_diff(self.spot) > REACH, "tabindex", "-1")
        });
        let run = part("div", "ot-gl-run").all(thumbs);
        Some(part("div", "ot-gl-strip").key("strip").set("role", "group").set("aria-label", "Small pictures").add(run))
    }

    fn ways<N>(&self) -> Vec<Part<N>> {
        if self.many() < 2 {
            return Vec::new();
        }
        let round = !self.p.has("ends") && self.p.lay() != "story";
        let story = self.p.lay() == "story";
        [(-1, "back", "Previous picture"), (1, "next", "Next picture")]
            .into_iter()
            .map(|(by, side, label)| {
                let over = math::step(self.spot, by, self.many(), round).is_none();
                let made = button(if story { "ot-gl-zone" } else { "ot-gl-tool ot-gl-way" }, act(Deed::Go(by))).key(side).set("data-way", side).set("aria-label", label).when(over, "aria-disabled", "true");
                if story {
                    made
                } else {
                    made.add(icon(if by < 0 { icons::chevron_left() } else { icons::chevron_right() }))
                }
            })
            .collect()
    }

    fn hud<N>(&self, strip: Option<Part<N>>) -> Part<N> {
        let mood = self.mood();
        let story = self.p.lay() == "story";
        let bars = story.then(|| {
            let bar = |spot: usize| {
                let state = match spot.cmp(&self.spot) {
                    std::cmp::Ordering::Less => "done",
                    std::cmp::Ordering::Equal => "now",
                    std::cmp::Ordering::Greater => "wait",
                };
                let fill = part("i", "").key(if state == "now" { format!("now {}", mood.beat) } else { state.into() });
                let run = state == "now" && self.eye.play;
                part("span", "").set("data-bar", state).when(run, "data-run", "").add(if run { fill.on("animationend", act(Deed::Next)) } else { fill })
            };
            part("div", "ot-gl-bars").key("bars").set("aria-hidden", "true").all((0..self.many()).map(bar))
        });
        let pace = (self.eye.play && !story && self.live()).then(|| part("div", "ot-gl-pace").key("pace").set("aria-hidden", "true").add(part("i", "").key(format!("beat {}", mood.beat)).on("animationend", act(Deed::Next))));
        let say = mood.say.as_ref().map(|say| part("span", "ot-gl-say").key("say").set("aria-hidden", "true").say(say.0.clone()));
        let words = self.words();
        let low = (words.is_some() || strip.is_some()).then(|| part("div", "ot-gl-low-bar").key("low").all(words).all(strip));
        part("div", "ot-gl-hud").key("hud").when(mood.all, "inert", "").all(pace).all(bars).all(self.ways()).add(self.top()).all(low).all(say)
    }

    fn panel<N>(&self) -> Option<Part<N>> {
        if !tools(self.p, self.pops).contains(&"info") || !self.live() {
            return None;
        }
        let item = self.item()?;
        let on = self.mood().info && item.has_details();
        let row = |look: icons::Icon, name: String, value: String| part("div", "").add(part("dt", "").add(icon(look)).say(name)).add(part("dd", "").say(value));
        let mut rows = Vec::new();
        rows.extend(item.date.clone().map(|date| row(icons::calendar(), "Date".into(), date)));
        rows.extend(item.place.clone().map(|place| row(icons::map_pin(), "Place".into(), place)));
        rows.extend(item.album.clone().map(|album| row(icons::images(), "Album".into(), album)));
        rows.extend(item.size.map(|(wide, tall)| row(icons::ruler(), "Size".into(), format!("{wide:.0} \u{d7} {tall:.0}"))));
        rows.extend(item.facts.iter().map(|(name, value)| {
            let look = match name.to_lowercase().as_str() {
                "camera" | "phone" => icons::camera(),
                "lens" | "aperture" | "f" => icons::aperture(),
                "license" | "price" | "tag" => icons::tag(),
                _ => icons::info(),
            };
            row(look, name.clone(), value.clone())
        }));
        let facts = (!rows.is_empty()).then(|| part("dl", "ot-gl-facts").all(rows));
        let tags = (!item.tags.is_empty()).then(|| part("div", "ot-gl-tags").all(item.tags.iter().map(|tag| part("span", "").say(tag.clone()))));
        let who = item.author.clone().map(|name| part("div", "ot-gl-who").all(face(item)).add(part("div", "").say(name)));
        let shut = button("ot-gl-tool", act(Deed::Info)).set("aria-label", "Hide the details").add(icon(icons::x()));
        Some(
            part("aside", "ot-gl-side-panel")
                .key("panel")
                .set("id", format!("{}-info", self.eye.id))
                .set("aria-label", "Details")
                .when(!on, "data-shut", "")
                .add(part("h2", "").say(item.title.clone().unwrap_or_else(|| self.eye.name(self.p, self.at))))
                .all(item.text.clone().map(|text| part("p", "").say(text)))
                .all(who)
                .all(facts)
                .all(tags)
                .add(shut),
        )
    }

    fn whole<N>(&self) -> Option<Part<N>> {
        if !self.mood().all {
            return None;
        }
        let shut = button("ot-gl-tool", act(Deed::All)).set("id", format!("{}-all", self.eye.id)).set("aria-label", "Back to the picture").add(icon(icons::x()));
        let thumbs = self.eye.run.iter().enumerate().map(|(spot, at)| self.thumb(spot, *at));
        Some(part("div", "ot-gl-all").key("all").set("role", "group").set("aria-label", "All pictures").add(part("h2", "").say(format!("{} pictures", self.many()))).add(shut).add(part("div", "").all(thumbs)))
    }

    fn glow<N>(&self, rules: &mut String) -> Part<N> {
        let tint = self.item().and_then(|item| item.tint.as_deref()).map(safe);
        let glow = self.item().filter(|_| self.live() && tint.is_none()).map(|item| picture("", item.blur.as_deref().unwrap_or(&item.src), &Pictured::default()).key(format!("glow {}", self.at)));
        if let Some(tint) = &tint {
            rules.push_str(&format!("BOX{{--gl-tint:{tint}}}"));
        }
        part("div", "ot-gl-amb").key("amb").set("aria-hidden", "true").when(tint.is_some(), "data-tint", "").all(glow)
    }

    fn dress<N>(&self, root: Part<N>, rules: &mut String) -> Part<N> {
        let mood = self.mood();
        let label = format!("Picture {} of {}", self.spot + 1, self.many());
        rules.push_str(&format!("BOX{{--gl-turn:{}s}}", self.p.turns()));
        root.set("id", self.eye.pop())
            .set("aria-label", label)
            .set("aria-roledescription", "carousel")
            .on("keydown", act(Deed::Key(false)))
            .when(self.live() && mood.info && self.item().is_some_and(Pictured::has_details), "data-info", "")
            .when(mood.fill, "data-fill", "")
            .when(mood.quiet, "data-quiet", "")
            .when(mood.seen.near(), "data-near", "")
            .when(mood.pull.1 != 0.0, "data-down", "")
            .when(mood.pair.is_some(), "data-pair", "")
            .when(self.halted(), "data-halt", "")
            .when(!striped(self.p), "data-bare", "")
    }
}

pub(super) fn popup<N>(p: &Gallery<()>, eye: &Eye) -> (Part<N>, String) {
    let scene = Scene::new(p, eye, true);
    let mut rules = String::new();
    let stage = scene.stage(&mut rules);
    let amb = scene.glow(&mut rules);
    let strip = scene.strip(&mut rules);
    let mut root = scene
        .dress(part("div", "ot-gl-view ot-gl-pop"), &mut rules)
        .set("popover", if eye.mood.shut { "manual" } else { "auto" })
        .set("role", "dialog")
        .set("aria-modal", "true")
        .on("toggle", act(Deed::Toggled))
        .add(amb)
        .add(stage)
        .add(scene.hud(strip))
        .all(scene.panel())
        .all(scene.whole());
    root.main = true;
    let anchor = eye.anchor();
    let from = format!("{{inset:anchor(--{anchor} top,var(--gl-t)) anchor(--{anchor} right,var(--gl-s)) anchor(--{anchor} bottom,var(--gl-b)) anchor(--{anchor} left,var(--gl-s))}}");
    rules.push_str(&format!("@supports(anchor-name:--a){{@media(prefers-reduced-motion:no-preference){{BOX:not(:popover-open) .ot-gl-grab{from}@starting-style{{BOX:popover-open .ot-gl-grab{from}}}}}}}"));
    (root, rules.replace("BOX", &format!("[id=\"{}\"]", eye.pop())))
}

pub(super) fn inline<N>(p: &Gallery<()>, eye: &Eye) -> (Part<N>, String) {
    let scene = Scene::new(p, eye, false);
    let mut rules = String::new();
    let stage = scene.stage(&mut rules);
    let story = p.lay() == "story";
    let amb = scene.glow(&mut rules);
    let mut more = String::new();
    let strip = scene.strip(&mut more);
    let root = scene.dress(part("div", "ot-gl-view ot-gl-inline"), &mut rules).key("view").set("role", "group").on("fullscreenchange", act(Deed::Filled)).when(story, "data-story", "").add(amb).add(stage).add(scene.hud(None)).all(scene.panel());
    let side = p.thumbs.as_deref().map(str::trim).and_then(|side| ["left", "right"].into_iter().find(|known| *known == side)).unwrap_or("below");
    let deck = part("div", "ot-gl-deck").set("data-thumbs", side).add(root).all(strip);
    let near = format!("[id=\"{}\"]", eye.pop());
    (deck, rules.replace("BOX", &near) + &more.replace("BOX", "ROOT .ot-gl-deck"))
}
