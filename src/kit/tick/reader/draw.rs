use super::live::Heard;
use super::measure::{line_name, plain, safe, telling, Course, Since, Track, RANGE};
use super::words::{around, say, Word};
use super::{ReadPart, Readbar, FORMS, SKINS};
use crate::kit::cx;
use crate::kit::nav::slug;
use crate::kit::tick::pace::draw::{blend, Rules, TICK, UP};
use crate::kit::tick::pace::paint::{along, fine, row, stops, Dye};
use crate::kit::tick::pace_css::{CONFETTI, MIXES};
use crate::kit::tick::{part, reader_css as css, Act, Kid, Part};
use crate::{icons, Color, Num, Size, Strs, Variant, Visual};

const PACE: f64 = 230.0;
const PLAY: f64 = 12.0;
const LISTS: [&str; 6] = ["segments", "dots", "ticks", "map", "spine", "pill"];
const CORNERS: [&str; 6] = ["ring", "liquid", "pill", "book", "number", "ribbon"];
const TALL: [&str; 4] = ["line", "segments", "dots", "written"];
const SHAPES: [(&str, &str, &str); 7] = [
    ("wave", "0 0 400 60", "M4 30C37 4 63 4 98 30S159 56 192 30S253 4 286 30S347 56 396 30"),
    ("hill", "0 0 400 120", "M4 112C60 112 84 84 116 62S168 20 200 12S262 34 284 62S340 112 396 112"),
    ("mountain", "0 0 400 130", "M4 124L74 70L104 92L178 14L226 74L254 48L318 110L346 92L396 124"),
    ("stairs", "0 0 400 130", "M4 124H64V100H128V76H192V52H256V28H320V8H396"),
    ("loop", "0 0 400 130", "M4 116C110 116 178 104 214 70C250 34 226 6 198 10C166 14 162 62 206 88C250 114 320 116 396 116"),
    ("heart", "0 0 200 170", "M100 158C36 112 12 80 12 50C12 26 30 12 52 12C74 12 90 24 100 44C110 24 126 12 148 12C170 12 188 26 188 50C188 80 164 112 100 158"),
    ("star", "0 0 200 190", "M100 10L126 70L190 76L142 120L156 182L100 150L44 182L58 120L10 76L74 70Z"),
];

fn length(text: &str) -> Option<String> {
    let text = text.trim();
    let digits = text.trim_end_matches(|one: char| one.is_ascii_alphabetic() || one == '%');
    let number: f64 = digits.parse().ok().filter(|one: &f64| one.is_finite() && *one > 0.0)?;
    let unit = &text[digits.len()..];
    match unit {
        "" => Some(format!("{}px", plain(number))),
        "px" | "rem" | "em" | "vh" | "dvh" | "svh" | "vw" | "%" | "ch" => Some(format!("{}{unit}", plain(number))),
        _ => None,
    }
}

fn route(text: &str) -> String {
    text.chars().filter(|one| one.is_ascii_alphanumeric() || " .,-+".contains(*one)).collect()
}

struct Room {
    form: &'static str,
    at: &'static str,
    side: Option<&'static str>,
    upright: bool,
    inside: bool,
}

impl<N> Readbar<N> {
    fn form(&self) -> &'static str {
        if self.path.is_some() {
            return "path";
        }
        if self.written.is_some() {
            return "written";
        }
        if self.title.is_some() {
            return "title";
        }
        FORMS.iter().copied().find(|form| self.has(form)).unwrap_or(if self.count() > 0 && !self.has("each") { "segments" } else { "line" })
    }

    fn count(&self) -> usize {
        self.parts.as_ref().map_or(0, |parts| parts.0.len())
    }

    fn room(&self) -> Room {
        let form = self.form();
        let inside = self.has("inside");
        let flows = (self.has("inline") || self.has("sticky") || matches!(form, "path" | "spine") && !self.has("left") && !self.has("right")) && !inside;
        let corner = CORNERS.contains(&form);
        let side = corner.then(|| match (self.has("left"), self.has("right"), self.has("center"), form) {
            (true, ..) => "start",
            (_, true, ..) => "end",
            (_, _, true, _) | (.., "pill") => "center",
            _ => "end",
        });
        let at = match form {
            _ if self.has("attached") => "attached",
            _ if flows => "inline",
            _ if corner => "corner",
            _ if self.has("left") => "left",
            _ if self.has("right") || form == "map" => "right",
            "written" => "left",
            _ if self.has("bottom") => "bottom",
            _ => "top",
        };
        let upright = TALL.contains(&form) && (matches!(at, "left" | "right") || flows && (self.has("left") || self.has("right")));
        Room { form, at, side, upright, inside }
    }

    fn course(&self) -> Course {
        let parts: Vec<&ReadPart> = self.parts.iter().flat_map(|parts| parts.0.iter()).collect();
        let given = |text: &Option<String>| text.as_deref().map(safe).filter(|id| !id.is_empty());
        let track = match (self.value, self.play, given(&self.of), given(&self.scroller)) {
            (Some(value), ..) => Track::Value((value.get() / 100.0).clamp(0.0, 1.0)),
            (_, Some(play), ..) => Track::Play(play.get().clamp(1.0, 600.0)),
            _ if self.has("play") => Track::Play(PLAY),
            (.., Some(id), _) => Track::Article(id),
            (.., Some(id)) => Track::Scroller(id),
            _ if self.has("inside") => Track::Around,
            _ => Track::Page,
        };
        Course {
            track,
            weights: parts.iter().map(|part| part.minutes.unwrap_or(1.0)).collect(),
            parts: parts.iter().map(|part| part.id.clone()).collect(),
            across: self.has("across"),
            offset: self.offset.map_or(if self.below.is_some() { 64.0 } else { 0.0 }, Num::get),
            line: self.line.map(Num::get).filter(|line| line.is_finite() && *line >= 0.0),
            since: self.after.as_ref().map_or(Since::Always, |after| after.0.clone()),
            leave: self.has("leave"),
            pages: self.has("pages") && parts.len() > 1,
        }
    }

    fn total(&self) -> Option<f64> {
        let speed = self.speed.map_or(PACE, Num::get).max(1.0);
        let parts: f64 = self.parts.iter().flat_map(|parts| parts.0.iter()).filter_map(|part| part.minutes).sum();
        self.minutes.map(Num::get).or_else(|| self.words.map(|words| words.get() / speed)).or((parts > 0.0).then_some(parts)).filter(|all| all.is_finite() && *all > 0.0)
    }

    fn word(&self, own: &Option<String>, word: Word) -> String {
        own.clone().unwrap_or_else(|| say(self.lang.as_deref(), word).into())
    }

    fn name(&self) -> String {
        self.label.clone().filter(|label| !label.trim().is_empty()).unwrap_or_else(|| say(self.lang.as_deref(), Word::Name).into())
    }

    fn done_word(&self) -> String {
        self.word(&self.done_text, Word::Done)
    }

    fn percent_part(&self) -> Part<N> {
        part("span", crate::tw("ot-rb-value", self.value_class.as_deref())).set("aria-hidden", "true").add(part("span", "ot-rb-pc")).say("%")
    }

    fn left_part(&self) -> Part<N> {
        let text = self.word(&self.left_text, Word::Left);
        let (before, after) = around(&text);
        let mut left = part("span", "");
        for piece in [Kid::Text(before.into()), part("span", "ot-rb-min").into(), Kid::Text(after.into())] {
            if !matches!(&piece, Kid::Text(text) if text.is_empty()) {
                left = left.add(piece);
            }
        }
        part("span", crate::tw("ot-rb-value", self.value_class.as_deref())).set("aria-hidden", "true").add(part("span", "ot-rb-swap").add(left).add(part("span", "").say(self.done_word())))
    }

    fn figure(&self) -> Option<Part<N>> {
        if self.has("percent") {
            Some(self.percent_part())
        } else {
            self.total().map(|_| self.left_part())
        }
    }

    fn hit(&self, class: &str, part_of: &ReadPart, at: usize, local: bool) -> Part<N> {
        let here = self.heard.as_ref().is_some_and(|heard| heard.live && heard.now == at);
        let current = here.then(|| "location".to_string());
        if part_of.id.is_empty() || self.has("pages") && part_of.id == slug(&part_of.name) {
            return part("span", class);
        }
        let hit = if local {
            part("button", class).set("type", "button").on("click", Act::Down(format!("go:{}", part_of.id)))
        } else {
            part("a", class).set("href", format!("#{}", part_of.id))
        };
        hit.put("aria-current", current)
    }

    fn rows(&self, class: &str, local: bool, fill: impl Fn(usize, &ReadPart) -> Vec<Part<N>>) -> Part<N> {
        let items = self.parts.iter().flat_map(|parts| parts.0.iter()).enumerate().map(|(at, one)| {
            let hit = self.hit(class, one, at, local);
            let hit = if class == "ot-rb-row" || hit.tag == "span" { hit } else { hit.set("aria-label", one.name.clone()) };
            part("li", crate::tw("ot-rb-item", self.item_class.as_deref())).add(hit.all(fill(at, one)))
        });
        part("ol", "").all(items)
    }

    fn chip_name(&self, one: &ReadPart) -> Part<N> {
        let time = one.minutes.map(|minutes| part("b", "").say(format!("{}′", plain((minutes * 10.0).round() / 10.0))));
        part("span", crate::tw("ot-rb-name", self.label_class.as_deref())).set("aria-hidden", "true").say(one.name.clone()).all(time)
    }

    fn track_part(&self, groove: bool) -> Part<N> {
        part("div", crate::tw("ot-rb-track", self.track_class.as_deref()))
            .when(groove, "data-rb-groove", "")
            .add(part("i", crate::tw("ot-rb-bar", self.bar_class.as_deref())))
            .add(part("i", crate::tw("ot-rb-tip", self.tip_class.as_deref())))
    }

    fn cells(&self, local: bool) -> Part<N> {
        let rows = self.rows("ot-rb-hit", local, |_, one| {
            let mut all = vec![part("i", crate::tw("ot-rb-cell", self.bar_class.as_deref()))];
            if !one.name.is_empty() {
                all.push(self.chip_name(one));
            }
            all
        });
        part("div", "ot-rb-list ot-rb-cells").add(rows)
    }

    fn spine(&self, local: bool) -> Part<N> {
        let total = self.total();
        let timed = total.is_some() && self.parts.iter().flat_map(|parts| parts.0.iter()).all(|one| one.minutes.is_some());
        let rows = self.rows("ot-rb-row", local, |_, one| {
            let time = one.minutes.filter(|_| timed).map(|minutes| part("span", "ot-rb-mins").say(format!("{} min", plain(minutes.max(1.0).round()))));
            let word = part("span", crate::tw("ot-rb-word", self.label_class.as_deref())).say(one.name.clone());
            [Some(part("i", "ot-rb-rail").set("aria-hidden", "true")), Some(word), time].into_iter().flatten().collect()
        });
        part("div", "ot-rb-spine").add(rows)
    }

    fn ring(&self) -> Part<N> {
        let circle = || part("circle", "").set("cx", "24").set("cy", "24").set("r", "22").set("pathLength", "1");
        part("svg", "ot-rb-ring").set("viewBox", "0 0 48 48").set("aria-hidden", "true").add(circle()).add(circle())
    }

    fn glad(&self, class: &str) -> Part<N> {
        part("span", class).set("aria-hidden", "true").add(Kid::Draw(TICK.into()))
    }

    fn disc(&self, form: &str, links: bool) -> Part<N> {
        let glad = self.has("finish") || self.has("confetti") || !links;
        let number = match (self.has("percent"), self.total()) {
            (false, Some(_)) => {
                let text = self.word(&self.left_text, Word::Left);
                let (before, after) = around(&text);
                let unit = after.split_whitespace().next().or(before.split_whitespace().last()).unwrap_or("min").trim_end_matches('.').to_string();
                part("span", "ot-rb-num").add(part("span", "ot-rb-min")).add(part("small", "").say(unit.chars().take(5).collect::<String>()))
            }
            _ => part("span", "ot-rb-num").add(part("span", "").add(part("span", "ot-rb-pc")).add(part("sup", "").say("%"))),
        };
        let sign = if glad { self.glad("ot-rb-arrow ot-rb-glad") } else { part("span", "ot-rb-arrow").add(Kid::Draw(UP.into())) };
        let middle = part("span", crate::tw("ot-rb-mid", self.value_class.as_deref())).set("aria-hidden", "true").add(number).add(sign).all((links && glad).then(|| part("span", "ot-rb-back").add(Kid::Draw(UP.into()))));
        let tank = (form == "liquid").then(|| part("span", "ot-rb-tank").set("aria-hidden", "true").add(part("i", "")).add(part("i", "")));
        let face = if links { part("a", "ot-rb-disc").set("href", "#top").set("aria-label", self.word(&self.top_text, Word::Top)) } else { part("div", "ot-rb-disc") };
        face.all(tank).add(self.ring()).add(middle)
    }

    fn pill(&self, id: &str, local: bool) -> Vec<Part<N>> {
        let mini = part("span", "ot-rb-mini").set("aria-hidden", "true").add(self.ring()).add(self.glad("ot-rb-glad"));
        let names = (self.count() > 0).then(|| {
            let names = self.parts.iter().flat_map(|parts| parts.0.iter()).map(|one| part("span", "").add(part("b", "").say(one.name.clone())));
            part("span", crate::tw("ot-rb-reel", self.label_class.as_deref())).set("aria-hidden", "true").all(names)
        });
        let value = self.figure().or_else(|| (self.count() == 0).then(|| self.percent_part()));
        if self.count() == 0 {
            let face = if local { part("div", "ot-rb-pill") } else { part("a", "ot-rb-pill").set("href", "#top").set("aria-label", self.word(&self.top_text, Word::Top)) };
            return vec![face.add(mini).all(value)];
        }
        let title = self.word(&self.parts_text, Word::Parts);
        let chevron = part("span", "ot-rb-chev").set("aria-hidden", "true").add(Kid::Draw(icons::chevron_up().to_string()));
        let open = part("button", "ot-rb-pill").set("type", "button").set("popovertarget", id).set("aria-label", title.clone()).add(mini).all(names).all(value).add(chevron);
        let shut = part("button", "ot-rb-shut").set("type", "button").set("popovertarget", id).set("popovertargetaction", "hide").set("aria-label", self.word(&self.close_text, Word::Close)).add(Kid::Draw(icons::x().to_string()));
        let top = part("div", "ot-rb-top").add(part("span", "").say(title.clone())).add(self.percent_part()).add(shut);
        let panel = part("div", crate::tw("ot-rb-panel", self.panel_class.as_deref())).set("id", id).set("popover", "auto").set("role", "dialog").set("aria-label", title).add(top).add(self.spine(local));
        vec![open, panel]
    }

    fn drawing(&self, rules: &mut Rules) -> Part<N> {
        let wanted = self.path.as_deref().unwrap_or_default();
        let known = SHAPES.iter().find(|(name, ..)| *name == wanted.trim());
        let (view, way) = match known {
            Some((_, view, way)) => (view.to_string(), way.to_string()),
            None => (self.view.as_deref().map_or_else(|| "0 0 100 100".into(), route), route(wanted)),
        };
        let line = |class: &str| part("path", class).set("d", way.clone()).set("pathLength", "1");
        let wide = view.split([' ', ',']).filter(|one| !one.is_empty()).nth(2).and_then(|wide| wide.parse::<f64>().ok()).filter(|wide| wide.is_finite() && *wide > 0.0).unwrap_or(100.0);
        let picture = part("svg", "ot-rb-draw").set("viewBox", view).set("aria-hidden", "true").add(line("ot-rb-ghost")).add(line("ot-rb-lace"));
        rules.own("--rb-route", format!("path(\"{way}\")"));
        rules.own("--rb-wide", plain(wide));
        let walker = match &self.icon {
            Some(Visual::Svg(svg)) => part("g", "ot-rb-art").add(Kid::Draw(svg.clone())),
            Some(Visual::Text(text)) => part("g", "").add(part("text", "").set("text-anchor", "middle").set("y", "-6").set("font-size", "24").say(text.clone())),
            None => part("g", "").add(part("circle", "").set("r", "6.5")),
        };
        picture.add(part("g", "ot-rb-walker").add(walker))
    }

    fn head(&mut self, local: bool) -> Part<N> {
        let title = self.title.clone().unwrap_or_default();
        let text = self.text.clone().map(|text| part("span", "").say(text));
        let icon = self.icon.clone().map(|icon| part("span", "ot-rb-slot").set("aria-hidden", "true").add(Kid::from(icon)));
        let slots = std::mem::take(&mut self.kids);
        let slot = (!slots.is_empty()).then(|| part("div", "ot-rb-slot").all(slots.into_iter().map(Kid::Own)));
        let line = if self.count() > 0 { self.cells(local) } else { self.track_part(true) };
        part("div", crate::tw("ot-rb-head", self.panel_class.as_deref()))
            .all(icon)
            .add(part("div", crate::tw("ot-rb-headline", self.label_class.as_deref())).add(part("b", "").say(title)).all(text))
            .all(self.figure())
            .all(slot)
            .add(line)
    }

    fn paint(&self, form: &str, rules: &mut Rules) {
        let usual = match SKINS.iter().find(|skin| self.has(skin)) {
            Some(&("neon" | "aurora")) => Color::Violet,
            Some(&"holo") => Color::Fuchsia,
            Some(&"terminal") => Color::Emerald,
            Some(&"crystal") => Color::Sky,
            Some(&"paper") => Color::Amber,
            _ => Color::Primary,
        };
        let base = self.dye.unwrap_or_else(|| Dye::of(self.look.color_or(usual)));
        let list = self.colors.clone().or_else(|| (self.look.variant == Some(Variant::Gradient)).then(|| Strs(vec!["sunset".into()])));
        let stops = list.map(|list| stops(&list)).filter(|stops| stops.len() > 1);
        let main = stops.as_ref().and_then(|stops| stops.first().copied()).unwrap_or(base);
        rules.own("--rb-c", main.css());
        let mut deep = main.deep().css();
        if let Some(stops) = &stops {
            let here = along(stops, "var(--rb-p)*100");
            let turns = self.has("shift") || !matches!(form, "line" | "wave" | "title" | "segments");
            if turns {
                rules.own("--rb-c", here.clone());
                deep = along(&stops.iter().map(|stop| stop.deep()).collect::<Vec<_>>(), "var(--rb-p)*100");
            } else {
                rules.own("--rb-fill", format!("linear-gradient(var(--rb-dir),{})", row(&fine(stops), 0.0, 100.0)));
            }
            rules.own("--rb-tone", here);
            if self.count() > 0 && !turns {
                for at in 0..self.count() {
                    let share = 100.0 * at as f64 / (self.count() - 1).max(1) as f64;
                    if let Some(dye) = blend(stops, share) {
                        rules.on(&format!(".ot-rb-item:nth-child({})", at + 1), format!("--rb-paint:{0};--rb-c:{0}", dye.css()));
                    }
                }
            }
        }
        rules.own("--rb-deep", deep);
        rules.own("--rb-base", main.base().css());
        rules.own("--rb-lit", main.base().on().css());
        if let Some(height) = self.height.map(Num::get).filter(|height| height.is_finite()) {
            rules.own("--rb-size", format!("{}px", plain(height.clamp(1.0, 80.0))));
        }
        if let Some(tall) = self.tall.as_deref().and_then(length) {
            rules.own("--rb-tall", tall);
        }
        if let Some(offset) = self.offset.map(Num::get).filter(|offset| offset.is_finite()) {
            rules.own("--rb-off", format!("{}px", plain(offset)));
        }
        if let Some(total) = self.total() {
            rules.own("--rb-all", plain(total));
        }
    }

    fn swift(&self, room: &Room, course: &Course) -> bool {
        let still = ["percent", "comet", "shy", "idle", "leave", "each", "shift", "finish", "confetti", "aurora", "holo"].iter().all(|word| !self.has(word));
        room.form == "line" && still && !course.known() && self.count() == 0 && course.since == Since::Always && self.total().is_none() && self.colors.is_none() && self.look.variant != Some(Variant::Gradient) && self.icon.is_none() && self.next.is_none() && self.next_node.is_none() && self.heard.is_none()
    }

    fn done_chip(&self) -> Part<N> {
        part("span", "ot-rb-chip ot-rb-done").set("aria-hidden", "true").add(self.glad("ot-rb-check")).say(self.done_word()).all(self.has("confetti").then(|| self.party()))
    }

    fn next_card(&mut self) -> Option<Part<N>> {
        let class = crate::tw("ot-rb-next", self.next_class.as_deref());
        let own = self.next_node.take();
        let next = self.next.clone();
        let eyebrow = self.word(&self.next_text, Word::Next);
        let small = || part("small", "").add(self.glad("ot-rb-check")).say(eyebrow.clone());
        let card = match (own, next) {
            (Some(own), _) => Some(part("div", class).add(Kid::Own(own))),
            (_, Some(next)) => Some(part("a", class).set("href", next.href.clone()).add(small()).add(part("b", "").say(next.title.clone())).add(part("span", "ot-rb-go").set("aria-hidden", "true").add(Kid::Draw(icons::arrow_right().to_string())))),
            _ => None,
        };
        card.map(|card| card.all(self.has("confetti").then(|| self.party())))
    }

    fn party(&self) -> Part<N> {
        part("span", "ot-rb-party").set("aria-hidden", "true").all((0..CONFETTI).map(|_| part("i", "")))
    }

    fn resume(&self, heard: &Heard) -> Option<Part<N>> {
        let was = heard.offers()?;
        let text = self.word(&self.resume_text, Word::Resume).replace("{n}", &plain((was * 100.0).floor()));
        let bye = heard.bye;
        let go = part("button", "").set("type", "button").on("click", Act::Down("resume".into())).add(Kid::Draw(icons::bookmark().to_string())).say(text);
        let no = part("button", "").set("type", "button").set("aria-label", self.word(&self.close_text, Word::Close)).on("click", Act::Down("bye".into())).add(Kid::Draw(icons::x().to_string()));
        Some(part("div", "ot-rb-resume").key("resume").when(bye, "data-rb-bye", "").when(bye, "inert", "").add(go).add(no))
    }

    fn sentinels(&self, heard: &Heard, course: &Course, rules: &mut Rules, extra: &mut String) -> Vec<Part<N>> {
        if !heard.live || course.known() {
            return Vec::new();
        }
        let tell = |name: &str, class: &str| part("span", class).key(name.to_string()).set("aria-hidden", "true").on("scroll", Act::Down(name.into())).on("scrollend", Act::Down(name.into())).add(part("i", "")).add(part("b", ""));
        rules.on(".ot-rb-hear", format!("--rb-ty:{}", telling(self.wants_share())));
        let mut all = vec![tell("tell", "ot-rb-tell ot-rb-hear")];
        if self.has("keys") {
            extra.push_str("@layer components{:root:has(:is(input,textarea,select,[contenteditable]):focus) .ot-rb-hear{--rb-tx:10px}}");
        }
        if heard.was.is_some() && !heard.bye {
            rules.on(".ot-rb-far", "--rb-s:inherit;--rb-ty:calc(var(--rb-m)*1px);--rb-tx:calc(max(0,0 - var(--rb-s))*1px)");
            all.push(tell("far", "ot-rb-tell ot-rb-far"));
        }
        let whole = match &course.track {
            Track::Article(id) => Some(id.clone()),
            Track::Page => None,
            _ => return all,
        };
        let name = |id: &str| format!("{}-a", line_name(id));
        let subject = whole.as_deref().map_or("--rb-body".to_string(), name);
        let mut marks = String::from("body{anchor-name:--rb-body}");
        for id in whole.iter().chain(&course.parts).filter(|id| !id.is_empty()) {
            marks.push_str(&format!("[id=\"{id}\"]{{anchor-name:{}}}", name(id)));
        }
        let mut sizes = vec![("--rb-body".to_string(), "top", subject.clone(), "top"), (subject.clone(), "top", subject, "bottom")];
        sizes.extend(course.parts.iter().map(|id| ("--rb-body".to_string(), "top", if id.is_empty() { "--rb-body".into() } else { name(id) }, "top")));
        for (at, (from, start, to, end)) in sizes.into_iter().enumerate() {
            rules.on(&format!(".ot-rb-g{at}"), format!("top:anchor({from} {start});bottom:anchor({to} {end})"));
            rules.on(&format!(".ot-rb-g{at}>i"), format!("animation-delay:-{}ms", at * 40));
            all.push(tell(&format!("size:{at}"), &format!("ot-rb-gauge ot-rb-g{at}")));
        }
        extra.push_str(&format!("@supports not (animation-timeline:scroll()){{{marks}}}"));
        all
    }

    pub fn drawn(mut self) -> Part<N> {
        let room = self.room();
        let course = self.course();
        let count = self.count();
        let heard = self.heard.clone();
        let local = room.inside || matches!(course.track, Track::Scroller(_));
        let swift = self.swift(&room, &course);
        let mut rules = Rules::default();
        let mut extra = String::new();
        self.paint(room.form, &mut rules);
        let known = course.known() || heard.as_ref().is_some_and(|heard| heard.place.is_some());
        if swift {
            rules.own("--rb-tl", course.main_line());
            if matches!(course.track, Track::Article(_)) {
                rules.own("--rb-rg", RANGE);
                rules.own("--rb-rl", "contain 0% contain 4%");
            }
        } else {
            for (name, value) in course.numbers() {
                rules.own(&name, value);
            }
            let runs = course.animation();
            if let Some((_, rest)) = runs.split_once(':') {
                rules.own("animation", rest);
            }
            if matches!(course.track, Track::Play(_)) {
                rules.own("--rb-p", "0.62");
            }
            if let Some(aim) = heard.as_ref().and_then(|heard| heard.aim).and_then(|at| course.aim(at)) {
                rules.own("--rb-now", aim);
            }
            if let Some(place) = heard.as_ref().and_then(|heard| heard.place.as_ref()) {
                rules.own("--rb-m", "10000");
                rules.own("--rb-p", plain(place.share));
                for (at, mark) in place.marks.iter().enumerate().skip(1) {
                    rules.own(&format!("--rb-q{at}"), plain(*mark));
                }
            }
        }
        if course.pages {
            rules.on(".ot-rb-item", format!("--rb-f:clamp(0,var(--rb-p)*{} - var(--rb-at) + 1,1)", count - 1));
        }
        if self.has("each") && count > 0 {
            let fills = (0..count).map(|at| format!("clamp(0,(var(--rb-p) - var(--rb-q{at}))/max(.00001,var(--rb-q{}) - var(--rb-q{at})),1)", at + 1)).collect::<Vec<_>>().join(" + ");
            rules.on(".ot-rb-body", format!("--rb-x:max(0,{fills} - var(--rb-now))"));
        }
        if let Some(below) = self.below.as_deref().map(safe).filter(|id| !id.is_empty()) {
            let name = format!("{}-b", line_name(&below));
            extra.push_str(&format!("@layer components{{[id=\"{below}\"]{{anchor-name:{name}}}}}"));
            rules.own("position-anchor", name);
            rules.own("top", "anchor(bottom)");
        }
        if !course.known() && !course.pages && course.parts.iter().any(|id| !id.is_empty()) {
            let offset = course.offset;
            let marks = course.parts.iter().filter(|id| !id.is_empty()).map(|id| format!("[id=\"{id}\"]")).collect::<Vec<_>>().join(",");
            let marks = if offset > 0.0 { marks } else { format!(":where({marks})") };
            extra.push_str(&format!("@layer components{{{marks}{{scroll-margin-top:{}px}}}}", plain(offset + 24.0)));
        }
        let stays = LISTS.contains(&room.form) && count > 0;
        let fallback = (!known).then(|| {
            let marks: String = course.shares().iter().enumerate().skip(1).map(|(at, share)| format!("--rb-q{at}:{};", plain(*share))).collect();
            if stays { format!("{{{marks}--rb-m:10000;--rb-p:0;--rb-on:1}}") } else { ">.ot-rb-body{display:none}".to_string() }
        });
        let pop = self.look.id_or("ot-rb-list", &[self.uid.as_deref().unwrap_or_default(), self.of.as_deref().unwrap_or_default(), &course.parts.join(" ")].join("|"));
        let pop = if self.look.id.is_some() { format!("{pop}-list") } else { pop };
        let links = !local && !course.known();
        let mut face: Vec<Part<N>> = match room.form {
            "segments" => vec![self.cells(local)],
            "dots" => vec![self.track_part(true), {
                let rows = self.rows("ot-rb-hit", local, |_, one| vec![part("i", "ot-rb-dot"), self.chip_name(one)]);
                part("div", "ot-rb-list").add(rows)
            }],
            "ticks" => {
                let ruler = part("div", "ot-rb-ruler").set("aria-hidden", "true").add(part("i", "")).add(part("i", crate::tw("", self.bar_class.as_deref()))).add(part("span", "ot-rb-needle"));
                let list = (count > 0).then(|| part("div", "ot-rb-list").add(self.rows("ot-rb-hit", local, |_, one| vec![self.chip_name(one)])));
                [Some(ruler), list].into_iter().flatten().collect()
            }
            "border" => {
                let rect = |class: &str| part("rect", class.to_string()).set("pathLength", "1");
                vec![part("svg", "ot-rb-frame").set("aria-hidden", "true").add(rect("ot-rb-ghost")).add(rect(&crate::tw("ot-rb-lace", self.bar_class.as_deref()))).add(rect("ot-rb-spark"))]
            }
            "ring" | "liquid" => vec![self.disc(room.form, links)],
            "pill" => self.pill(&pop, local),
            "map" => {
                let rows = self.rows("ot-rb-hit", local, |_, one| vec![part("span", "ot-rb-lines").add(part("i", "")).add(part("i", "")), self.chip_name(one)]);
                vec![part("div", crate::tw("ot-rb-sheet", self.panel_class.as_deref())).add(part("div", "ot-rb-stack").add(rows).add(part("span", "ot-rb-view").set("aria-hidden", "true")))]
            }
            "spine" => vec![self.spine(local)],
            "ribbon" => vec![part("span", crate::tw("ot-rb-cloth", self.bar_class.as_deref())).add(match self.total() {
                Some(_) if !self.has("percent") => part("span", "ot-rb-min"),
                _ => part("span", "ot-rb-pc"),
            })],
            "book" => {
                let leaf = |side: &str| part("i", "ot-rb-leaf").set("data-rb-page", side);
                vec![part("span", "ot-rb-book").add(part("i", "ot-rb-cover")).add(leaf("l")).add(leaf("r")).add(part("i", "ot-rb-flip").add(leaf("r")).add(leaf("l")))]
            }
            "wave" => vec![part("div", crate::tw("ot-rb-sea", self.track_class.as_deref())).add(part("i", crate::tw("ot-rb-bar", self.bar_class.as_deref()))).add(part("i", "ot-rb-buoy"))],
            "number" => vec![part("span", crate::tw("ot-rb-huge ot-rb-pc", self.value_class.as_deref()))],
            "written" => vec![part("span", crate::tw("ot-rb-text", self.label_class.as_deref())).say(self.written.clone().unwrap_or_default())],
            "path" => vec![self.drawing(&mut rules)],
            "title" => vec![self.head(local)],
            _ => vec![self.track_part(self.has("track"))],
        };
        let lineish = matches!(room.form, "line" | "segments" | "dots" | "ticks" | "wave");
        if lineish {
            if let (Some(icon), true) = (self.icon.clone(), room.form != "path") {
                face.push(part("span", "ot-rb-rider").set("aria-hidden", "true").add(Kid::from(icon)));
            }
            if let Some(figure) = self.figure() {
                face.push(part("span", "ot-rb-chip ot-rb-bubble").add(figure));
            }
        }
        let coy = self.has("shy") || self.has("idle");
        let trails = coy || self.has("comet") || room.form == "ribbon" || lineish && (self.icon.is_some() || self.has("percent") || self.total().is_some());
        if trails {
            rules.own("--rb-late", ".3s");
        }
        let carded = self.next.is_some() || self.next_node.is_some();
        if carded {
            rules.own("--rb-fin", "1");
        } else if (self.has("finish") || self.has("confetti")) && (lineish || matches!(room.form, "border" | "title")) {
            rules.own("--rb-fin", "1");
            face.push(self.done_chip());
        } else if self.has("confetti") {
            face.push(self.party());
        }
        let listed = LISTS.contains(&room.form) && count > 0 || room.form == "title" && count > 0;
        let quiet = !listed && !matches!(room.form, "ring" | "liquid" | "pill" | "title");
        let kids = std::mem::take(&mut self.kids);
        let mut body = part("div", "ot-rb-body").when(quiet, "aria-hidden", "true");
        let duck = !coy && matches!(room.form, "ring" | "liquid") && room.at == "corner" && !room.inside && !course.known() && !self.has("stay");
        body = if coy || duck {
            let coat = part("div", if self.has("shy") || duck { "ot-rb-coy" } else { "" }).all(face);
            body.add(part("div", "ot-rb-see").add(part("div", "ot-rb-veil").add(coat)))
        } else {
            body.all(face)
        };
        body = body.all(kids.into_iter().map(Kid::Own));
        let told = heard.as_ref().map(|heard| self.sentinels(heard, &course, &mut rules, &mut extra)).unwrap_or_default();
        let offer = heard.as_ref().and_then(|heard| self.resume(heard));
        let spoken = heard.as_ref().filter(|_| self.has("spoken")).map(|heard| {
            let share = plain((heard.share * 100.0 + 0.000_001).floor());
            part("span", "ot-rb-sr").set("role", "progressbar").set("aria-label", self.name()).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", share)
        });
        let next = self.next_card();
        let look = &self.look;
        let paint = match look.variant {
            Some(Variant::Glass) => Some("glass"),
            Some(Variant::Solid) => Some("solid"),
            _ => None,
        };
        let raised = matches!(room.form, "segments" | "title") && (room.inside || matches!(room.at, "inline" | "attached") || self.look.radius.is_some());
        let mut root = part(if listed { "nav" } else { "div" }, "")
            .put("id", look.id.clone())
            .put("aria-label", listed.then(|| self.name()))
            .set("data-rb-form", room.form)
            .set("data-rb-at", room.at)
            .put("data-rb-side", room.side.map(Into::into))
            .when(room.upright, "data-rb-upright", "")
            .when(room.inside, "data-rb-in", "")
            .when(self.has("top") && (room.side.is_some() || room.at == "attached"), "data-rb-top", "")
            .when(self.has("sticky"), "data-rb-stick", "")
            .when(self.has("stay") || matches!(course.track, Track::Value(_)), "data-rb-stay", "")
            .when(course.since != Since::Always || course.leave, "data-rb-since", "")
            .when(matches!(course.track, Track::Play(_)) && matches!(room.at, "inline" | "attached"), "data-rb-rest", "")
            .when(swift, "data-rb-swift", "")
            .when(self.has("comet"), "data-rb-comet", "")
            .when(look.variant == Some(Variant::Glow), "data-rb-glow", "")
            .when(self.has("track"), "data-rb-groove", "")
            .when(raised, "data-rb-lift", "")
            .when(self.has("shy"), "data-rb-shy", "")
            .when(self.has("idle"), "data-rb-idle", "")
            .when(duck, "data-rb-duck", "")
            .when(self.has("over"), "data-rb-over", "")
            .put("data-rb-size", look.sized.then(|| look.size.name().to_string()).filter(|_| look.size != Size::Md))
            .put("data-rb-round", self.corner().map(Into::into))
            .put("data-rb-paint", paint.map(Into::into))
            .put("data-rb-skin", SKINS.iter().find(|skin| self.has(skin)).map(|skin| skin.to_string()));
        let bare = body.attrs.iter().any(|(name, _)| *name == "aria-hidden") && next.is_none() && offer.is_none() && spoken.is_none();
        root = root.when(bare, "aria-hidden", "true").add(body).all(spoken).all(offer).all(next).all(told);
        let keys = if swift { String::new() } else { course.keys() };
        let sheet = css::sheet(&root, &keys, count);
        let (key, own) = rules.sheet("ot-rb");
        for (at, id) in course.parts.iter().enumerate() {
            if let Some(aim) = course.aim(at) {
                extra.push_str(&format!("@layer components{{:root:has([id=\"{id}\"]:target) .ot-rb[data-rb-k=\"{key}\"]{{--rb-now:{aim}}}}}"));
            }
        }
        if matches!(course.track, Track::Play(_)) {
            extra.push_str(&format!("@media(prefers-reduced-motion:reduce){{.ot-rb.ot-rb[data-rb-k=\"{key}\"]{{animation:none}}}}"));
        }
        if let Some(fallback) = fallback {
            let me = format!(".ot-rb.ot-rb[data-rb-k=\"{key}\"]");
            extra.push_str(&format!("@supports not (animation-timeline:scroll()){{{me}{fallback}}}"));
            let marks = match &course.track {
                Track::Article(id) => Some((format!("{}-a", line_name(id)), format!("[id=\"{id}\"]"))),
                Track::Page => Some(("--rb-body".into(), "body".into())),
                _ => None,
            };
            if let Some((name, subject)) = marks.filter(|_| matches!(room.at, "top" | "bottom") && matches!(room.form, "line" | "segments") && !room.inside && !course.across) {
                let (strip, fill) = if room.form == "line" { ("track", "bar") } else { ("cell", "cell::before") };
                let more = format!("{subject}{{anchor-name:{name}}}{me}>.ot-rb-body{{display:block}}{me} :is(.ot-rb-tip,.ot-rb-bubble,.ot-rb-rider,.ot-rb-done){{display:none}}{me} .ot-rb-track{{container-type:normal}}{me} .ot-rb-bar::after{{display:none}}");
                extra.push_str(&css::chase(&format!("{me} .ot-rb-{strip}"), &format!("{me} .ot-rb-{fill}"), &name, room.at == "bottom", &more));
            }
        }
        let style = part("style", "").add(Kid::Text(format!("{}{sheet}{own}{extra}", course.lines())));
        root.kids.insert(0, style.into());
        root.attrs.insert(0, ("class", look.finish(&cx(&["ot-rb", MIXES]))));
        root = root.set("data-rb-k", key);
        root.main = true;
        root
    }
}
