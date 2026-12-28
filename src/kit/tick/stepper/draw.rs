use super::super::stepper_css::{sheet, Wants, ROOT};
use super::super::{button, part, sign, whole, Act, Kid, Part, Slots};
use super::live::{Deed, Kit, Live, Mood};
use super::words::spoken;
use super::{Flight, StepItem, StepState, StepWord, SKINS};
use crate::kit::many_css::hue;
use crate::kit::menu::words::backward;
use crate::{icons, tw, Color, Num, Variant, Visual};

const TICK: &str = "M3.6 8.6l2.9 2.9 5.9-6.6";
const FAULT: &str = "M8 3.8v5M8 11.9v.1";
const PASSED: &str = "M4 4.4l3.6 3.6L4 11.6M8.4 4.4L12 8l-3.6 3.6";
const ARCS: usize = 12;

fn act(deed: Deed) -> Act {
    Act::Steps(deed)
}

fn canvas<N>(view: &str) -> Part<N> {
    part("svg", "").set("viewBox", view).set("fill", "none").set("stroke", "currentColor").set("aria-hidden", "true")
}

fn stroke<N>(path: &str) -> Part<N> {
    canvas("0 0 16 16").set("stroke-width", "2.3").set("stroke-linecap", "round").set("stroke-linejoin", "round").add(part("path", "").set("pathLength", "1").set("d", path))
}

fn arc<N>(kind: &str, from: f64, long: f64) -> Part<N> {
    part("circle", kind).set("cx", "24").set("cy", "24").set("r", "21").set("pathLength", "100").set("stroke-dasharray", format!("{long:.2} 100")).set("stroke-dashoffset", format!("{:.2}", -from))
}

fn dial<N>(arcs: Vec<Part<N>>) -> Part<N> {
    arcs.into_iter().fold(canvas("0 0 48 48"), |dial, arc| dial.add(arc))
}

fn quiet<N>(text: String) -> Part<N> {
    part("span", "ot-wz-sr").say(text)
}

impl Flight {
    fn paint(&self) -> Option<&'static str> {
        Some(match self.look.variant? {
            Variant::Solid => return None,
            Variant::Shadow => "raised",
            other => other.name(),
        })
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.look.has(skin))
    }

    fn phone(&self) -> &'static str {
        let many = self.items.len();
        if matches!(self.lay, "vertical" | "cards" | "ring") {
            return "same";
        }
        match self.phone.as_deref().map(str::trim) {
            Some("vertical") if matches!(self.lay, "row" | "inline") => "vertical",
            Some("scroll") => "scroll",
            Some("ring") if !self.seek => "ring",
            Some("short") if !self.seek => "short",
            Some("same") => "same",
            _ if self.look.has("scroll") => "scroll",
            _ if self.seek => "same",
            _ => match self.lay {
                "row" | "bar" if many > 4 => "short",
                "inline" | "arrows" if many > 2 => "short",
                _ => "same",
            },
        }
    }

    fn tally(&self, item: &StepItem, state: StepState) -> usize {
        match (item.steps_at, state) {
            (Some(at), _) => at.min(item.steps.len()),
            (None, StepState::Done) => item.steps.len(),
            _ => item.steps.iter().filter(|step| matches!(step.state, Some(StepState::Done | StepState::Skipped))).count(),
        }
    }

    fn inner<N>(&self, at: usize, state: StepState) -> Part<N> {
        let item = &self.items[at];
        let kid = match (state, &item.icon) {
            (StepState::Busy, _) => Kid::from(Visual::from(icons::loader_circle())),
            (StepState::Done, _) => Kid::from(stroke(TICK)),
            (StepState::Wrong | StepState::Careful, _) => Kid::from(stroke(FAULT)),
            (StepState::Skipped, _) => Kid::from(stroke(PASSED)),
            (_, Some(icon)) => Kid::from(icon.clone()),
            _ => Kid::Text((at + 1).to_string()),
        };
        part("span", "ot-wz-i").key(state.name()).add(kid)
    }

    fn mark<N>(&self, at: usize, state: StepState) -> Part<N> {
        let mut mark = part("span", tw("ot-wz-mark", self.mark_class.as_deref())).set("aria-hidden", "true");
        if let Some(progress) = self.items[at].progress.filter(|_| state != StepState::Done) {
            mark = mark.add(part("span", "ot-wz-dial").add(dial(vec![arc("ot-wz-rest", 0.0, 100.0), arc("ot-wz-gone", 0.0, progress)])));
        }
        if self.look.has("dots") {
            return mark;
        }
        mark = mark.add(self.inner(at, state));
        if self.seek {
            mark = mark.add(part("span", "ot-wz-i ot-wz-late").add(stroke(TICK)));
        }
        mark
    }

    fn words<N>(&self, at: usize, state: StepState) -> Part<N> {
        let item = &self.items[at];
        let mut name = part("span", "ot-wz-name").add(part("span", tw("ot-wz-title", self.title_class.as_deref())).say(item.title.clone()));
        if let Some(badge) = &item.badge {
            name = name.add(part("span", "ot-wz-badge").say(badge.clone()));
        }
        if item.optional {
            name = name.add(part("span", "ot-wz-mute").say(self.word(StepWord::Optional)));
        }
        let mut words = part("span", "ot-wz-words").add(name);
        if let Some(time) = &item.time {
            words = words.add(part("span", "ot-wz-time").say(time.clone()));
        }
        let trouble = matches!(state, StepState::Wrong | StepState::Careful);
        if let Some(text) = item.why.as_ref().filter(|_| trouble).or(item.text.as_ref()) {
            words = words.add(part("span", tw("ot-wz-text", self.text_class.as_deref())).when(trouble && item.why.is_some(), "data-bad", "true").say(text.clone()));
        }
        if !item.steps.is_empty() && self.lay != "vertical" {
            let done = self.tally(item, state);
            let bits = item.steps.iter().enumerate().map(|(step, _)| part("i", "").when(step < done, "data-on", "true"));
            words = words.add(part("span", "ot-wz-bits").add(part("span", "").set("aria-hidden", "true").all(bits)).add(part("small", "").say(format!("{done}/{}", item.steps.len()))));
        }
        if !self.seek {
            words = words.add(quiet(format!(" ({})", self.word(spoken(state)))));
        }
        words
    }

    fn reach(&self, at: usize, now: usize, state: StepState) -> usize {
        let item = &self.items[at];
        match (at < now || state == StepState::Done, at == now) {
            (true, _) => 10,
            (_, true) => match item.progress {
                Some(progress) => (progress / 10.0).round() as usize,
                None if self.lay == "bar" || self.carrier.is_some() => 5,
                None => 0,
            },
            _ => 0,
        }
    }

    fn line<N>(&self, at: usize, now: usize, state: StepState) -> Option<Part<N>> {
        let last = at + 1 == self.items.len();
        let drawn = match self.lay {
            "bar" => true,
            "arrows" | "cards" => false,
            _ => !last,
        };
        if !drawn {
            return None;
        }
        let reach = self.reach(at, now, state);
        let mut line = part("span", tw("ot-wz-line", self.line_class.as_deref())).key("line").set("aria-hidden", "true").set("data-go", reach.to_string()).when(state == StepState::Skipped, "data-thin", "true");
        if let Some(carrier) = self.carrier.as_ref().filter(|_| at == now && matches!(self.lay, "row" | "vertical")) {
            line = line.add(sign("ot-wz-ride", carrier.clone()));
        }
        Some(line)
    }

    fn inside<N>(&self, at: usize, now: usize, state: StepState) -> Option<Part<N>> {
        let item = &self.items[at];
        if self.lay != "vertical" || item.steps.is_empty() || (at != now && !self.look.has("unfold")) {
            return None;
        }
        let done = self.tally(item, state);
        let rows = item.steps.iter().enumerate().map(|(step, one)| {
            let own = one.state.unwrap_or(if step < done {
                StepState::Done
            } else if step == done && at == now {
                StepState::Now
            } else {
                StepState::Next
            });
            let mark = part("span", "ot-wz-dot").set("aria-hidden", "true").all((own == StepState::Done).then(|| stroke(TICK)));
            part("li", "ot-wz-sub")
                .set("data-state", own.name())
                .add(mark)
                .add(part("span", "ot-wz-subname").say(one.title.clone()).all(one.text.clone().map(|text| part("small", "").say(text))))
                .all(one.time.clone().map(|time| part("span", "ot-wz-time").say(time)))
                .add(quiet(format!(" ({})", self.word(spoken(own)))))
        });
        Some(part("ol", "ot-wz-subs").key("subs").set("role", "list").set("aria-label", item.title.clone()).all(rows))
    }

    fn panel<N>(&self, at: usize, now: usize, live: Option<&Live>, body: Vec<N>) -> Option<Part<N>> {
        if body.is_empty() {
            return None;
        }
        Some(
            part("div", tw("ot-wz-panel", self.panel_class.as_deref()))
                .key(format!("panel {}", self.keys[at]))
                .put("id", live.map(|live| format!("{}-p{at}", live.kit.id)))
                .set("role", "group")
                .set("aria-label", self.items[at].title.clone())
                .set("tabindex", "-1")
                .put("data-way", live.and_then(|live| live.mind.steps.ahead).filter(|(from, _)| *from != at).map(|(_, ahead)| if ahead { "next" } else { "back" }.to_string()))
                .when(at != now, "hidden", "")
                .all(body.into_iter().map(Kid::Own)),
        )
    }

    fn step<N>(&self, at: usize, now: usize, live: Option<&Live>, mood: &Mood, body: Vec<N>) -> Part<N> {
        let (item, state, here) = (&self.items[at], self.state(at, now, mood), at == now && !self.seek);
        let press = live.filter(|live| live.kit.clickable && item.href.is_none());
        let mut hit = if let Some(live) = press {
            button("ot-wz-hit", act(Deed::Go(at)))
                .set("id", format!("{}-h{at}", live.kit.id))
                .on("keydown", act(Deed::Key(at)))
                .when(!here && !live.kit.open(at, now.min(self.items.len()), mood), "aria-disabled", "true")
        } else if let Some(href) = item.href.as_ref().filter(|_| !item.disabled) {
            part("a", "ot-wz-hit").set("href", href.clone())
        } else {
            part("div", "ot-wz-hit")
        };
        hit = hit.key("hit").when(here && press.is_some(), "aria-current", "step").add(self.mark(at, state)).add(self.words(at, state));
        let mut step = part("li", tw("ot-wz-step", self.item_class.as_deref()))
            .key(self.keys[at].clone())
            .put("id", live.map(|live| format!("{}-s{at}", live.kit.id)))
            .set("data-state", state.name())
            .put("data-hue", item.color.map(|color| hue(color).to_string()))
            .when(here, "data-now", "true")
            .when(self.seek, "data-seek", "true")
            .when(item.disabled, "data-off", "true")
            .when(here && press.is_none(), "aria-current", "step")
            .add(hit)
            .all(self.line(at, now, state))
            .all(self.inside(at, now, state));
        if self.lay == "vertical" {
            step = step.all(self.panel(at, now, live, body));
            if at == now {
                step = step.all(live.and_then(|live| self.trouble(live, now))).all(live.filter(|live| live.kit.wizard).map(|live| self.buttons(live, now)));
            }
        }
        step
    }

    fn trouble<N>(&self, live: &Live, now: usize) -> Option<Part<N>> {
        let why = self.error.clone().or_else(|| live.kit.why(live.mind, now))?;
        Some(part("p", "ot-wz-why").key(format!("why {} {why}", live.mind.shakes)).set("role", "alert").add(stroke(FAULT)).add(part("span", "").say(why)))
    }

    fn buttons<N>(&self, live: &Live, now: usize) -> Part<N> {
        let (kit, item) = (live.kit, &self.items[now]);
        let last = self.after(now) >= self.items.len();
        let forward = match (&item.next, last) {
            (Some(next), _) => next.clone(),
            (None, true) => self.finish.clone().unwrap_or_else(|| self.word(StepWord::Finish).into()),
            (None, false) => self.next.clone().unwrap_or_else(|| self.word(StepWord::Next).into()),
        };
        let shake = kit.why(live.mind, now).map(|_| if live.mind.shakes % 2 == 0 { "even" } else { "odd" });
        let next = button("ot-wz-btn ot-wz-go", act(Deed::Next))
            .key("next")
            .set("id", format!("{}-next", kit.id))
            .put("data-shake", shake.map(Into::into))
            .when(self.busy, "aria-busy", "true")
            .when(self.busy, "aria-disabled", "true")
            .add(part("span", "").say(forward))
            .add(sign("ot-wz-arrow", if self.busy { icons::loader_circle() } else if last { icons::check() } else { icons::arrow_right() }));
        let back = self.before(now).map(|_| {
            button("ot-wz-btn ot-wz-back", act(Deed::Back)).key("back").when(self.busy, "aria-disabled", "true").add(sign("ot-wz-arrow", icons::arrow_left())).add(part("span", "").say(self.back.clone().unwrap_or_else(|| self.word(StepWord::Back).into())))
        });
        let skip = item.optional.then(|| button("ot-wz-btn ot-wz-back", act(Deed::Skip)).key("skip").when(self.busy, "aria-disabled", "true").say(self.skip.clone().unwrap_or_else(|| self.word(StepWord::Skip).into())));
        part("div", "ot-wz-nav").key("nav").all(back).add(part("span", "ot-wz-gap").key("gap")).all(skip).add(next)
    }

    fn end<N>(&self, kit: &Kit, thanks: Option<N>) -> Part<N> {
        let mut end = part("div", "ot-wz-end").key("end").set("id", format!("{}-end", kit.id)).set("role", "group").set("aria-label", self.word(StepWord::All)).set("tabindex", "-1");
        end = match thanks {
            Some(thanks) => end.add(Kid::Own(thanks)),
            None => end.add(part("span", "ot-wz-seal").set("aria-hidden", "true").add(stroke(TICK))).add(part("p", "ot-wz-head").say(self.word(StepWord::All))),
        };
        let again = self.again.clone().or_else(|| self.look.has("again").then(|| self.word(StepWord::Again).into()));
        end.all(again.map(|again| button("ot-wz-btn ot-wz-back", act(Deed::Again)).add(sign("ot-wz-arrow", icons::rotate_ccw())).add(part("span", "").say(again))))
    }

    fn wheel<N>(&self, now: usize, mood: &Mood) -> Part<N> {
        let (many, at) = (self.items.len(), now.min(self.items.len()));
        let each = 100.0 / many.max(1) as f64;
        let gap = if many > 1 { 2.4 } else { 0.0 };
        let arcs: Vec<Part<N>> = if many > ARCS {
            vec![arc("ot-wz-rest", 0.0, 100.0), arc("ot-wz-gone", 0.0, each * at as f64)]
        } else {
            let kind = |step: usize| match self.state(step, now, mood) {
                StepState::Done => "ot-wz-gone",
                StepState::Now | StepState::Busy => "ot-wz-near",
                StepState::Wrong | StepState::Careful => "ot-wz-bad",
                _ => "ot-wz-rest",
            };
            (0..many).map(|step| arc(kind(step), each * step as f64 + gap / 2.0, each - gap)).collect()
        };
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| self.word(StepWord::Progress).into());
        let middle = part("span", "ot-wz-middle").set("aria-hidden", "true");
        let middle = if at >= many { middle.set("data-all", "true").add(stroke(TICK)) } else { middle.say((at + 1).to_string()).add(part("small", "").say(format!("/{many}"))) };
        let wheel = part("span", "ot-wz-wheel")
            .set("role", "progressbar")
            .set("aria-label", label)
            .set("aria-valuemin", "0")
            .set("aria-valuemax", many.max(1).to_string())
            .set("aria-valuenow", at.to_string())
            .set("aria-valuetext", if at >= many { self.word(StepWord::All).into() } else { self.place(at) })
            .add(dial(arcs))
            .add(middle);
        let (head, under) = match self.items.get(at) {
            Some(item) => (item.title.clone(), self.items.get(self.after(at)).map(|next| self.word(StepWord::Then).replace("{t}", &next.title)).or_else(|| item.text.clone())),
            None => (self.word(StepWord::All).to_string(), None),
        };
        let mut words = part("span", "ot-wz-words").add(part("span", "ot-wz-title").say(head));
        words = words.all(under.map(|under| part("span", "ot-wz-text").say(under)));
        words = words.all(self.left(now, mood).map(|left| part("span", "ot-wz-mute").say(left)));
        part("div", "ot-wz-ring").key("ring").add(wheel).add(words)
    }

    fn left(&self, now: usize, mood: &Mood) -> Option<String> {
        self.minutes(now, mood).map(|left| self.word(StepWord::Left).replace("{n}", &whole(Some(Num(left))).unwrap_or(0).to_string()))
    }

    fn top<N>(&self, now: usize, mood: &Mood) -> Option<Part<N>> {
        let (many, at) = (self.items.len(), now.min(self.items.len()));
        let ring = self.lay == "ring";
        let head = self.title.clone().map(|title| part("p", "ot-wz-head").say(title));
        let text = self.text.clone().map(|text| part("p", "ot-wz-text").say(text));
        let mut facts: Vec<String> = Vec::new();
        if self.look.has("count") && !ring {
            facts.push(if at >= many { self.word(StepWord::All).into() } else { self.place(at) });
        }
        if self.look.has("percent") {
            facts.push(format!("{}%", (at * 100).checked_div(many).unwrap_or(0)));
        }
        if !ring {
            facts.extend(self.left(now, mood));
        }
        if head.is_none() && text.is_none() && facts.is_empty() {
            return None;
        }
        let words = part("div", "ot-wz-lead").all(head).all(text);
        let facts = (!facts.is_empty()).then(|| part("p", "ot-wz-facts").all(facts.into_iter().map(|fact| part("span", "").say(fact))));
        Some(part("div", "ot-wz-top").key("top").add(words).all(facts))
    }

    pub fn draw<N>(&self, now: usize, live: Option<Live>, slots: Slots<N>) -> Part<N> {
        let (live, calm) = (live.as_ref(), Mood::default());
        let mood = live.map_or(&calm, |live| &live.mind.steps);
        let many = self.items.len();
        let now = now.min(many);
        let (ring, tall, phone) = (self.lay == "ring", self.lay == "vertical", self.phone());
        let mut kids = slots.kids.into_iter();
        let mut bodies: Vec<Vec<N>> = self.counts.iter().map(|count| kids.by_ref().take(*count).collect()).collect();
        let mut list: Option<Part<N>> = None;
        if !ring {
            let rows: Vec<Part<N>> = (0..many).map(|at| self.step(at, now, live, mood, if tall { std::mem::take(&mut bodies[at]) } else { Vec::new() })).collect();
            list = Some(part("ol", tw("ot-wz-list", self.list_class.as_deref())).key("list").set("role", "list").all(rows));
        }
        let mut room: Vec<Part<N>> = Vec::new();
        if !tall {
            for (at, body) in bodies.into_iter().enumerate() {
                room.extend(self.panel(at, now, live, body));
            }
        }
        if let Some(live) = live {
            let ended = now >= many && many > 0;
            if !tall || ended {
                room.extend(self.trouble(live, now));
            }
            if live.kit.wizard && ended {
                room.push(self.end(live.kit, slots.reveal));
            } else if live.kit.wizard && !tall && many > 0 {
                room.push(self.buttons(live, now));
            }
            if !live.kit.wizard {
                room.push(part("p", "ot-wz-sr").key("said").set("role", "status").say(live.mind.said.clone()));
            }
        } else if let Some(error) = &self.error {
            room.push(part("p", "ot-wz-why").key("why").set("role", "alert").add(stroke(FAULT)).add(part("span", "").say(error.clone())));
        }
        let here = (phone == "short" && !ring && now < many).then(|| {
            part("p", "ot-wz-here").key("here").set("aria-hidden", "true").add(part("b", "").say(self.items[now].title.clone())).add(part("span", "").say(self.place(now)))
        });
        let wheel = (ring || phone == "ring").then(|| self.wheel(now, mood));
        let mut hues: Vec<&str> = self.items.iter().filter_map(|item| item.color).chain(self.look.color).map(hue).collect();
        hues.sort_unstable();
        hues.dedup();
        let css = sheet(&Wants { lay: self.lay, phone, paint: self.paint(), skin: self.skin(), hues, wizard: live.is_some_and(|live| live.kit.wizard), ride: self.carrier.is_some(), wheel: wheel.is_some(), rolls: phone == "scroll" || self.look.has("scroll") });
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| self.word(StepWord::Progress).into());
        let mut root = part("div", self.look.finish(ROOT))
            .put("id", self.look.id.clone())
            .set("role", "group")
            .set("aria-label", label)
            .set("data-lay", self.lay)
            .set("data-phone", phone)
            .set("data-size", self.look.size.name())
            .set("data-hue", hue(self.look.color.unwrap_or(Color::Default)))
            .put("data-round", self.look.radius.map(|radius| radius.name().to_string()))
            .put("data-paint", self.paint().map(Into::into))
            .put("data-skin", self.skin().map(Into::into))
            .put("dir", backward(self.lang.as_deref()).then(|| "rtl".to_string()))
            .when(self.look.has("dots"), "data-dots", "true")
            .when(self.look.has("boxed"), "data-boxed", "true")
            .when(self.look.has("pulse"), "data-pulse", "true")
            .when(self.look.has("scroll"), "data-scroll", "true");
        root.main = true;
        root.add(part("style", "").add(Kid::Text(css))).all(self.top(now, mood)).all(wheel).all(list).all(here).all((!room.is_empty()).then(|| part("div", "ot-wz-room").key("room").all(room)))
    }
}
