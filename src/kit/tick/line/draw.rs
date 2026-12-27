use super::super::card_css::{self, MIXES};
use super::super::line_css as css;
use super::super::{button, part, sign, Act, Kid, Part};
use super::rich::Deed;
use super::time::{gap, heading, lasted, When};
use super::{graph, open_ended, Attachment, Extra, Milestone, Phase, Remark, Road};
use crate::kit::display::{panel_round, surface};
use crate::kit::many_css::hue;
use crate::kit::stat::figure;
use crate::kit::text::level_of;
use crate::kit::{cx, initials, short_hash, Avatar, FOCUS_RING};
use crate::{icons, Color, Look, Radius, Size, Variant, Visual};

const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const CYCLE: [Color; 6] = [Color::Fuchsia, Color::Violet, Color::Sky, Color::Teal, Color::Lime, Color::Amber];
const LANES: [Color; 5] = [Color::Fuchsia, Color::Emerald, Color::Sky, Color::Amber, Color::Violet];

pub struct Ink {
    wants: Vec<&'static str>,
    skin: Option<&'static str>,
    rules: Vec<String>,
}

impl Ink {
    pub fn new(wants: &[&'static str]) -> Ink {
        Ink { wants: wants.to_vec(), skin: None, rules: Vec::new() }
    }

    pub fn want(&mut self, name: &'static str) {
        if !self.wants.contains(&name) {
            self.wants.push(name);
        }
    }

    fn rule(&mut self, rule: String) {
        if !self.rules.contains(&rule) {
            self.rules.push(rule);
        }
    }

    pub fn tint(&mut self, color: Color) -> String {
        self.rule(css::tint(color));
        hue(color).into()
    }

    pub fn vars(&mut self, vars: String) -> String {
        let key = short_hash(&vars);
        self.rule(format!("[data-tl-v=\"{key}\"]{{{vars}}}"));
        key
    }

    pub fn finish<N>(self) -> Part<N> {
        let mut text = css::sheet(&self.wants);
        if self.wants.contains(&"snake") {
            text.push_str(&css::snake());
        }
        if let Some(skin) = self.skin {
            text.push_str(&card_css::sheet(&[skin]));
        }
        text.push_str(&format!("@layer components{{{}}}", self.rules.concat()));
        part("style", "").key("style").add(Kid::Text(text))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Story {
    pub at: usize,
    pub pull: f64,
    pub pressed: bool,
    pub play: bool,
}

pub struct Live<N> {
    pub order: Vec<usize>,
    pub picked: Option<String>,
    pub picks: bool,
    pub news: Vec<String>,
    pub tools: Vec<Part<N>>,
    pub said: String,
    pub story: Option<Story>,
    pub id: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Lead {
    Above,
    Below,
    Far,
    Side,
}

enum Kind {
    Head(String),
    Item(usize),
    Today,
}

struct Line {
    kind: Kind,
    late: bool,
}

pub struct Stamp {
    pub text: String,
    pub iso: Option<String>,
    pub full: Option<String>,
}

pub fn seconds(text: &str) -> Option<f64> {
    let (mut total, mut number, mut unit, mut any) = (0.0, String::new(), String::new(), false);
    let mut close = |number: &mut String, unit: &mut String| {
        let scale = match unit.trim() {
            "" | "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
            "ms" => 0.001,
            "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
            "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
            "d" | "day" | "days" => 86400.0,
            _ => 0.0,
        };
        if let Ok(value) = number.parse::<f64>() {
            total += value * scale;
            any = any || scale > 0.0;
        }
        number.clear();
        unit.clear();
    };
    for letter in text.trim().to_lowercase().chars() {
        if letter.is_ascii_digit() || letter == '.' {
            if !unit.trim().is_empty() {
                close(&mut number, &mut unit);
            }
            number.push(letter);
        } else {
            unit.push(letter);
        }
    }
    close(&mut number, &mut unit);
    any.then_some(total)
}

pub fn face<N>(name: &str, src: Option<&String>) -> Part<N> {
    let look = Look { size: Size::Sm, ..Look::default() };
    Avatar { look, name: Some(name.into()), src: src.cloned(), alt: Some(String::new()), ..Avatar::default() }.view()
}

fn icon<N>(icon: icons::Icon) -> Kid<N> {
    Kid::from(Visual::from(icon))
}

impl Road {
    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn base(&self) -> Color {
        self.look.color.unwrap_or(if self.layout == "deploy" { Color::Emerald } else { Color::Primary })
    }

    pub fn when(&self, item: &Milestone) -> Option<When> {
        let clocked = |time: &String| When::read(time).filter(|when| when.dated() || time.contains(':'));
        item.on.as_deref().and_then(When::read).or_else(|| item.time.as_ref().and_then(clocked))
    }

    pub fn until(&self, item: &Milestone) -> Option<When> {
        let until = item.until.as_deref()?;
        if open_ended(until) { self.now } else { When::read(until) }
    }

    fn tracks(&self) -> bool {
        self.done.is_some() || self.told || self.phased
    }

    pub fn phase(&self, at: usize) -> Phase {
        let item = &self.items[at];
        let counted = || {
            self.done.map(|done| {
                let at = at as f64;
                match (at < done, at < done + 1.0 && self.layout == "stepper") {
                    (true, _) => Phase::Done,
                    (_, true) => Phase::Now,
                    _ => Phase::Next,
                }
            })
        };
        let dated = || {
            let now = self.now.filter(|_| self.told || matches!(self.layout, "gantt" | "agenda"))?;
            let from = self.when(item)?;
            let (from, now_at) = if from.dated() == now.dated() { (from.at, now.at) } else { (from.minute(), now.minute()) };
            let until = self.until(item).map(|until| if until.dated() == now.dated() { until.end() } else { until.minute() });
            Some(match until {
                _ if from > now_at => Phase::Next,
                Some(until) if until > now_at => Phase::Now,
                _ => Phase::Done,
            })
        };
        let waiting = || {
            let steps = matches!(self.layout, "order" | "stepper" | "deploy" | "snake");
            (steps && self.items[..at].iter().any(|before| matches!(before.phase, Some(Phase::Now | Phase::Next)))).then_some(Phase::Next)
        };
        item.phase.or_else(counted).or_else(dated).or_else(waiting).unwrap_or(Phase::Done)
    }

    pub fn color(&self, at: usize, place: usize) -> Color {
        let item = &self.items[at];
        let phase = item.phase;
        item.color.unwrap_or_else(|| match phase {
            Some(Phase::Failed) => Color::Red,
            Some(Phase::Skipped) => Color::Stone,
            Some(Phase::Now) if self.layout == "deploy" && self.look.color.is_none() => Color::Amber,
            _ if self.line() == Some("gradient") && place > 0 => CYCLE[(place - 1) % CYCLE.len()],
            _ => self.base(),
        })
    }

    fn line(&self) -> Option<&'static str> {
        match self.look.variant {
            _ if self.has("dotted") => Some("dotted"),
            Some(Variant::Dashed) => Some("dashed"),
            Some(Variant::Gradient) => Some("gradient"),
            Some(Variant::Glow) => Some("glow"),
            _ => None,
        }
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn boxed(&self) -> bool {
        self.has("cards") || matches!(self.layout, "alternate" | "story") || self.skin().is_some() || self.card_class.is_some()
    }

    fn lead(&self) -> Lead {
        match self.layout {
            "compact" | "deploy" | "git" => Lead::Far,
            "rail" | "changelog" | "alternate" => Lead::Side,
            "order" | "stepper" | "career" | "snake" => Lead::Below,
            _ => Lead::Above,
        }
    }

    pub fn stamp(&self, item: &Milestone) -> Option<Stamp> {
        let when = self.when(item);
        let pattern = self.pattern.as_deref();
        let near = when.as_ref().zip(self.now.as_ref()).filter(|_| self.has("ago")).and_then(|(when, now)| when.ago(now, self.tongue));
        let range = |from: &When| {
            let until = item.until.as_deref()?;
            if open_ended(until) {
                return Some(format!("{} – Now", from.write(self.tongue, pattern)));
            }
            let until = When::read(until)?;
            let end = if from.dated() && until.dated() && until.day() == from.day() { until.clock(self.tongue) } else { until.write(self.tongue, pattern) };
            Some(format!("{} – {end}", from.write(self.tongue, pattern)))
        };
        let written = when.as_ref().map(|when| range(when).unwrap_or_else(|| when.write(self.tongue, pattern)));
        let own = item.time.clone().filter(|_| item.on.is_some() || pattern.is_none() || when.is_none());
        let text = near.clone().or(own).or_else(|| written.clone())?;
        let full = written.filter(|full| *full != text);
        Some(Stamp { iso: when.map(|when| when.iso()), full, text })
    }

    fn time<N>(&self, item: &Milestone) -> Option<Part<N>> {
        let stamp = self.stamp(item)?;
        let tag = if stamp.iso.is_some() { "time" } else { "span" };
        Some(part(tag, crate::tw("ot-tl-time", self.time_class.as_deref())).put("datetime", stamp.iso).put("title", stamp.full.filter(|_| self.has("ago"))).say(stamp.text))
    }

    pub fn title<N>(&self, at: usize, live: Option<&Live<N>>) -> Part<N> {
        let item = &self.items[at];
        let tag = match self.level {
            None => "p",
            Some(_) => ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.level, 2)).clamp(1, 6) - 1 + usize::from(self.title.is_some() && level_of(self.level, 2) < 6)],
        };
        let title = part(tag, crate::tw("ot-tl-title", self.title_class.as_deref()));
        let inner = match (live.filter(|live| live.picks), &item.href) {
            (Some(live), _) => {
                let key = &self.keys[at];
                let on = live.picked.as_ref() == Some(key);
                button("", Act::Line(Deed::Pick(key.clone()))).set("aria-pressed", on.to_string()).say(item.title.clone())
            }
            (None, Some(href)) if item.link.is_none() => part("a", "").set("href", href.clone()).say(item.title.clone()),
            _ => return title.say(item.title.clone()),
        };
        title.add(inner)
    }

    fn money(&self, text: &str) -> (String, &'static str) {
        let way = if text.trim().starts_with(['-', '\u{2212}']) {
            "down"
        } else if text.trim().starts_with('+') {
            "up"
        } else {
            "flat"
        };
        let shown = self.money.as_ref().and_then(|money| figure::read(text).map(|value| format!("{}{}", if way == "up" { "+" } else { "" }, money.write(value))));
        (shown.unwrap_or_else(|| text.into()), way)
    }

    fn far<N>(&self, item: &Milestone, lead: Lead) -> Option<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        if lead == Lead::Far {
            out.extend(item.code.as_ref().map(|code| part("code", "ot-tl-code").say(code.clone())));
            out.extend(item.duration.as_ref().map(|time| part("span", "").say(time.clone())));
            out.extend(self.time(item));
        }
        out.extend(item.amount.as_ref().map(|amount| {
            let (text, way) = self.money(amount);
            part("span", "ot-tl-sum").set("data-way", way).say(text)
        }));
        (!out.is_empty()).then(|| part("span", "ot-tl-far").all(out))
    }

    fn says<N>(&self, phase: Phase) -> Option<Part<N>> {
        (self.tracks() && phase != Phase::Done).then(|| part("span", "sr-only").say(format!(" ({})", phase.says().to_lowercase())))
    }

    fn meta<N>(&self, item: &Milestone, lead: Lead, faced: bool) -> Option<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        if let Some(by) = item.by.as_ref().filter(|_| !faced) {
            out.push(part("span", "").add(face(by, item.avatar.as_ref())).say(by.clone()));
        } else if let Some(by) = &item.by {
            out.push(part("span", "").say(by.clone()));
        }
        let with = |visual: icons::Icon, text: &String| part("span", "").add(sign("ot-tl-ic", visual)).say(text.clone());
        if self.layout == "career" {
            out.extend(self.time(item));
        } else {
            out.extend(item.place.as_ref().map(|place| with(icons::map_pin(), place)));
        }
        if lead != Lead::Far {
            let long = item.duration.clone().or_else(|| (self.layout == "career").then(|| self.when(item).and_then(|from| lasted(&from, self.until(item).as_ref(), None))).flatten());
            out.extend(long.map(|time| with(icons::clock(), &time)));
            out.extend(item.code.as_ref().map(|code| part("span", "").add(part("code", "ot-tl-code").say(code.clone()))));
        }
        (!out.is_empty()).then(|| part("div", "ot-tl-meta").all(out))
    }

    fn talk<N>(remarks: &[Remark]) -> Option<Part<N>> {
        (!remarks.is_empty()).then(|| {
            part("ul", "ot-tl-talk").set("aria-label", "Comments").all(remarks.iter().map(|one| {
                let head = part("div", "").add(part("b", "").say(one.who.clone())).all(one.time.as_ref().map(|time| part("small", "").say(time.clone()))).add(part("p", "").say(one.text.clone()));
                part("li", "").add(face(&one.who, one.src.as_ref())).add(head)
            }))
        })
    }

    fn files<N>(files: &[Attachment]) -> Option<Part<N>> {
        (!files.is_empty()).then(|| {
            part("div", "ot-tl-files").all(files.iter().map(|file| {
                let shell = match &file.href {
                    Some(href) => part("a", "").set("href", href.clone()),
                    None => part("span", ""),
                };
                shell.add(sign("ot-tl-ic", icons::paperclip())).add(part("b", "").say(file.name.clone())).all(file.note.as_ref().map(|note| part("small", "").say(note.clone())))
            }))
        })
    }

    pub fn bar<N>(share: f64, label: &str) -> Part<N> {
        let text = format!("{}%", share.round());
        part("div", "ot-tl-bar").add(part("progress", "").set("max", "100").set("value", share.round().to_string()).set("aria-label", format!("{label}, progress"))).add(part("span", "").set("aria-hidden", "true").say(text))
    }

    fn sub<N>(&self, item: &Milestone, ink: &mut Ink) -> Option<Part<N>> {
        if item.steps.is_empty() {
            return None;
        }
        ink.want("sub");
        let phase = |step: &Milestone| step.phase.unwrap_or(Phase::Done);
        let last = item.steps.len() - 1;
        let rows: Vec<Part<N>> = item
            .steps
            .iter()
            .enumerate()
            .map(|(at, step)| {
                let now = phase(step);
                let mut row = part("li", "ot-tl-i").set("data-at", now.key()).set("data-m", "sub");
                if let Some(color) = step.color.or((now == Phase::Failed).then_some(Color::Red)) {
                    row = row.set("data-tl-hue", ink.tint(color));
                }
                if at > 0 {
                    row = row.add(half("a", joined(phase(&item.steps[at - 1]).reached(), now.reached()), false));
                }
                if at < last {
                    row = row.add(half("z", joined(now.reached(), phase(&item.steps[at + 1]).reached()), false));
                }
                let far = [step.duration.as_ref(), step.time.as_ref()].into_iter().flatten().map(|text| part("span", "").say(text.clone()));
                let far: Vec<Part<N>> = far.collect();
                let top = part("div", "ot-tl-top").add(part("p", "ot-tl-title").say(step.title.clone()).all((now != Phase::Done).then(|| part("span", "sr-only").say(format!(" ({})", now.says().to_lowercase()))))).all((!far.is_empty()).then(|| part("span", "ot-tl-far").all(far)));
                row.add(part("span", "ot-tl-dot").set("data-k", "dot").set("aria-hidden", "true")).add(part("div", "ot-tl-body").add(top).all(step.text.as_ref().map(|text| part("p", "ot-tl-text").say(text.clone()))))
            })
            .collect();
        Some(part("ol", "ot-tl-list ot-tl-sub").all(rows))
    }

    pub fn body<N>(&self, at: usize, kids: Vec<N>, ink: &mut Ink, live: Option<&Live<N>>, near: Option<String>) -> Vec<Part<N>> {
        let item = &self.items[at];
        let (lead, phase) = (self.lead(), self.phase(at));
        let faced = self.kind(at) == "face";
        let mut out: Vec<Part<N>> = Vec::new();
        let marks = |ink: &mut Ink| -> Vec<Part<N>> {
            let mut marks: Vec<Part<N>> = Vec::new();
            if let Some(version) = &item.version {
                ink.want("changelog");
                marks.push(part("span", "ot-tl-version").say(version.clone()));
            }
            marks
        };
        let mut first = marks(ink);
        match lead {
            Lead::Above => {
                out.extend(self.time(item));
                out.extend((!first.is_empty()).then(|| part("div", "ot-tl-meta").all(std::mem::take(&mut first))));
            }
            Lead::Side => {
                let all: Vec<Part<N>> = std::mem::take(&mut first).into_iter().chain(self.time(item)).collect();
                out.extend((!all.is_empty()).then(|| part("div", "ot-tl-only").all(all)));
            }
            _ => {}
        }
        let mut top = part("div", "ot-tl-top").all(first);
        if self.layout == "git" && item.branch.is_some() {
            let shown: Vec<&Milestone> = self.items.iter().collect();
            let head = self.items.iter().position(|one| one.branch == item.branch) == Some(at);
            if head || graph::trunk(&shown) == item.branch.as_deref().unwrap_or_default() && at == 0 {
                top = top.add(part("span", "ot-tl-branch").add(sign("contents", icons::git_branch())).say(item.branch.clone().unwrap_or_default()));
            }
        }
        top = top.add(self.title(at, live).all(self.says(phase)));
        top = top.all(item.badge.as_ref().map(|badge| part("span", "ot-tl-badge").say(badge.clone()))).all(self.far(item, lead));
        out.push(top);
        let words = item.text.as_ref().map(|text| part("p", crate::tw("ot-tl-text", self.text_class.as_deref())).say(text.clone()));
        if self.layout == "career" {
            out.extend(item.place.as_ref().map(|place| part("p", "ot-tl-firm").say(place.clone())));
            out.extend(self.meta(item, lead, faced));
            out.extend(words);
        } else {
            out.extend(words);
            if lead == Lead::Below {
                out.extend(self.time(item));
            }
            out.extend(self.meta(item, lead, faced));
        }
        if let Some(share) = item.progress.filter(|_| self.layout != "order") {
            ink.want("bits");
            out.push(Road::bar(share, &item.title));
        }
        if !item.images.is_empty() {
            ink.want("bits");
            out.push(part("div", "ot-tl-pics").all(item.images.iter().enumerate().map(|(at, src)| {
                let alt = item.alt.clone().filter(|_| at == 0).unwrap_or_default();
                part("span", "").add(part("img", "").set("src", src.clone()).set("alt", alt).set("loading", "lazy").set("decoding", "async").set("draggable", "false"))
            })));
        }
        if !item.diff.is_empty() {
            ink.want("bits");
            out.push(part("div", "ot-tl-diff").set("role", "group").set("tabindex", "0").set("aria-label", format!("Code changes in {}", item.title)).all(item.diff.iter().map(|line| {
                let way = match line.chars().next() {
                    Some('+') => Some("plus"),
                    Some('-') => Some("minus"),
                    _ => None,
                };
                part("span", "").put("data-way", way.map(Into::into)).say(line.clone())
            })));
        }
        if !item.notes.is_empty() {
            ink.want("notes");
            out.push(part("div", "ot-tl-notes").all(item.notes.iter().map(|(word, lines)| {
                let color = match *word {
                    "Added" => Color::Emerald,
                    "Fixed" => Color::Sky,
                    "Removed" => Color::Red,
                    "Security" => Color::Violet,
                    "Deprecated" => Color::Amber,
                    _ => Color::Orange,
                };
                part("div", "").set("data-tl-hue", ink.tint(color)).add(part("b", "").say(*word)).add(part("ul", "").all(lines.iter().map(|line| part("li", "").say(line.clone()))))
            })));
        }
        if !item.tags.is_empty() {
            ink.want("bits");
            out.push(part("div", "ot-tl-tags").all(item.tags.iter().map(|tag| part("span", "").say(tag.clone()))));
        }
        out.extend((!kids.is_empty()).then(|| part("div", "ot-tl-own").all(kids.into_iter().map(Kid::Own))));
        if !item.files.is_empty() || !item.comments.is_empty() || item.code.is_some() {
            ink.want("bits");
        }
        out.extend(Road::files(&item.files));
        out.extend(Road::talk(&item.comments));
        if let Some(text) = &item.details {
            ink.want("fold");
            let summary = part("summary", "").add(icon(icons::chevron_right())).say(item.more.clone().unwrap_or_else(|| "Details".into())).add(part("span", "sr-only").say(format!(" about {}", item.title)));
            out.push(part("details", "ot-tl-fold").add(summary).add(part("div", "").say(text.clone())));
        }
        out.extend(self.sub(item, ink));
        if let (Some(href), Some(text)) = (&item.href, &item.link) {
            out.push(part("a", "ot-tl-link").set("href", href.clone()).say(text.clone()).add(part("span", "sr-only").say(format!(": {}", item.title))).add(icon(icons::arrow_right())));
        }
        out.extend(near.map(|near| part("p", "ot-tl-gap").add(icon(icons::clock())).say(near)));
        out
    }

    pub fn kind(&self, at: usize) -> &'static str {
        let item = &self.items[at];
        let named = item.avatar.is_some() || (item.by.is_some() && item.icon.is_none() && self.layout == "compact");
        match self.layout {
            "git" => "dot",
            _ if named => "face",
            "order" | "stepper" | "snake" => "tile",
            _ if item.icon.is_some() || self.icon.is_some() => "tile",
            "career" if item.place.is_some() => "tile",
            "deploy" | "roadmap" => "glyph",
            _ if self.phased => "glyph",
            _ => "dot",
        }
    }

    fn rail(&self) -> &'static str {
        let kinds: Vec<&str> = (0..self.items.len()).map(|at| self.kind(at)).collect();
        ["face", "tile", "glyph"].into_iter().find(|kind| kinds.contains(kind)).unwrap_or("dot")
    }

    fn marker<N>(&self, at: usize) -> Part<N> {
        let (item, phase, kind) = (&self.items[at], self.phase(at), self.kind(at));
        let dot = part("span", crate::tw("ot-tl-dot", self.dot_class.as_deref())).set("data-k", kind).set("aria-hidden", "true");
        let own = item.icon.clone().or_else(|| self.icon.clone());
        let sign_of = match phase {
            Phase::Done => Some(icons::check()),
            Phase::Failed => Some(icons::x()),
            Phase::Skipped => Some(icons::minus()),
            Phase::Now | Phase::Next => None,
        };
        match kind {
            "face" => {
                let name = item.by.as_ref().unwrap_or(&item.title);
                dot.add(face(name, item.avatar.as_ref())).all(item.icon.clone().map(|icon| part("span", "ot-tl-pin").add(Kid::from(icon))))
            }
            "tile" => match (own, sign_of) {
                (Some(own), _) => dot.add(Kid::from(own)),
                (None, _) if self.layout == "career" => dot.say(initials(item.place.as_deref().unwrap_or(&item.title))),
                (None, Some(mark)) => dot.add(icon(mark)),
                (None, None) => dot.say((at + 1).to_string()),
            },
            "glyph" => dot.all(sign_of.map(icon)),
            _ => dot.when(self.layout == "git" && item.merge.is_some(), "data-merge", ""),
        }
    }

    pub fn order(&self, turned: bool) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        let at = |at: &usize| self.when(&self.items[*at]).map(|when| when.at);
        if self.has("newest") {
            order.sort_by_key(|one| std::cmp::Reverse(at(one)));
        } else if self.has("oldest") {
            order.sort_by_key(|one| at(one).unwrap_or(i64::MAX));
        }
        if turned {
            order.reverse();
        }
        order
    }

    fn lines(&self, order: &[usize]) -> Vec<Line> {
        let mut out: Vec<Line> = Vec::new();
        let steady = matches!(self.layout, "order" | "stepper" | "snake" | "story" | "horizontal" | "log" | "git");
        let now = self.now.filter(|_| self.told && !steady && self.look.variant != Some(Variant::Ghost));
        let dates: Vec<Option<When>> = order.iter().map(|at| self.when(&self.items[*at])).collect();
        let passed = |when: &Option<When>| when.zip(now).map(|(when, now)| if when.dated() == now.dated() { when.at <= now.at } else { when.minute() <= now.minute() });
        let sides: Vec<bool> = dates.iter().filter_map(passed).collect();
        let mut waits = sides.contains(&true) && sides.contains(&false);
        let (mut last, mut before) = (None::<String>, None::<bool>);
        for (place, at) in order.iter().enumerate() {
            let late = self.more.is_some_and(|more| place >= more);
            let side = passed(&dates[place]);
            if waits && before.is_some() && side.is_some() && side != before {
                out.push(Line { kind: Kind::Today, late });
                waits = false;
            }
            before = side.or(before);
            let item = &self.items[*at];
            let head = item.group.clone().or_else(|| self.group_by.as_deref().zip(dates[place].as_ref()).and_then(|(by, when)| heading(by, when, self.now.as_ref(), self.tongue)));
            if !steady && self.layout != "chapters" && head.is_some() && head != last {
                out.extend(head.clone().map(|text| Line { kind: Kind::Head(text), late }));
                last = head;
            }
            out.push(Line { kind: Kind::Item(*at), late });
        }
        out
    }

    fn near(&self, at: usize, next: Option<usize>) -> Option<String> {
        if let Some(own) = &self.items[at].gap {
            return Some(own.clone());
        }
        let next = self.items.get(next.filter(|_| self.has("gaps"))?)?;
        gap(&self.when(&self.items[at])?, &self.when(next)?)
    }

    pub fn seams(&self, reached: &[bool], edges: &[bool]) -> Vec<&'static str> {
        let lit = self.has("grow") || matches!(self.look.variant, Some(Variant::Gradient | Variant::Glow));
        (1..reached.len())
            .map(|at| match (self.tracks(), reached[at - 1], reached[at]) {
                (false, ..) => if lit { "full" } else { "rest" },
                (_, true, true) => "full",
                (_, false, false) => "rest",
                _ => if edges[at - 1] || edges[at] { "flow" } else { "rest" },
            })
            .collect()
    }

    pub fn paint_card(&self, ink: &mut Ink) -> (String, Option<&'static str>, bool) {
        ink.want("card");
        let skin = self.skin();
        let radius = panel_round(self.look.radius_or(Radius::Lg));
        if let Some(skin) = skin {
            ink.skin = Some(skin);
            let paint = if matches!(skin, "metal" | "paper") { "text-stone-900 [--cd-m:#1c1917] dark:[--cd-m:#1c1917]" } else { "" };
            return (crate::tw(&cx(&["ot-tl-card", radius, paint]), self.card_class.as_deref()), Some(skin), true);
        }
        let lined = matches!(self.look.variant, Some(Variant::Dashed | Variant::Gradient | Variant::Glow));
        let look = Look { color: self.look.color.filter(|_| !lined), variant: self.look.variant.filter(|_| !lined), ..Look::default() };
        let (paint, filled) = surface(&look);
        (crate::tw(&cx(&["ot-tl-card", radius, &paint]), self.card_class.as_deref()), None, filled)
    }

    fn head<N>(&self, aside: Option<N>) -> Option<Part<N>> {
        if self.title.is_none() && self.text.is_none() && aside.is_none() && !(self.layout == "gantt" && self.has("zoom")) {
            return None;
        }
        let level = level_of(self.level, 2);
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level).clamp(1, 6) - 1];
        let words = part("div", "").all(self.title.as_ref().map(|title| part(tag, "ot-tl-name").say(title.clone()))).all(self.text.as_ref().map(|text| part("p", "ot-tl-text").say(text.clone())));
        Some(part("div", "ot-tl-head").key("head").add(words).all(aside.map(Kid::Own)))
    }

    fn ghosts<N>(&self) -> Part<N> {
        let row = |at: usize| {
            let mut row = part("li", "ot-tl-i ot-tl-ghost").set("data-at", "done");
            if at > 0 {
                row = row.add(half("a", "rest", false));
            }
            if at < 2 {
                row = row.add(half("z", "rest", false));
            }
            let bones = [["w-2/5", "w-4/5"], ["w-1/3", "w-3/5"], ["w-1/2", "w-2/3"]][at];
            row.add(part("span", "ot-tl-dot").set("data-k", "dot")).add(part("div", "ot-tl-body").all(bones.map(|wide| part("span", cx(&["ot-tl-bone", wide])))))
        };
        part("ol", "ot-tl-list").set("aria-hidden", "true").all((0..3).map(row))
    }

    pub fn draw<N>(&self, extra: Extra<N>, live: Option<Live<N>>) -> Part<N> {
        let layout = self.layout;
        let mut ink = Ink::new(&["base", "today", "group", "looks"]);
        let color = self.base();
        let (own, held) = (extra.kids, extra.rest);
        let size = self.look.pick(["xs", "sm", "md", "lg", "xl"]);
        let line = self.line();
        let base = cx(&["ot-tl relative w-full min-w-0", MIXES]);
        let look = match self.look.variant {
            Some(Variant::Soft) => "soft",
            Some(Variant::Outline) => "outline",
            Some(Variant::Ghost | Variant::Link) => "ghost",
            Some(Variant::Glow) => "glow",
            Some(Variant::Raised) => "raised",
            Some(Variant::Glass) => "glass",
            Some(Variant::Shadow) => "shadow",
            _ => "solid",
        };
        let rail = match layout {
            "roadmap" => "glyph",
            _ => self.rail(),
        };
        let flows = self.has("flow") || layout == "order";
        let across = layout == "horizontal" || layout == "order" || (layout == "stepper" && self.has("horizontal"));
        let scrolls = self.has("scroll") && across;
        let hued = ink.tint(color);
        let mut root = part("div", self.look.finish(&base))
            .put("id", self.look.id.clone())
            .set("data-size", size)
            .set("data-as", layout)
            .set("data-rail", rail)
            .set("data-look", look)
            .set("data-tl-hue", hued)
            .put("data-line", line.map(Into::into))
            .when(self.boxed(), "data-boxed", "")
            .when(self.waits, "aria-busy", "true");
        for (word, name) in [("grow", "data-grow"), ("pop", "data-pop"), ("rise", "data-rise"), ("sticky", "data-sticky"), ("hover", "data-hover"), ("enter", "data-enter")] {
            root = root.when(self.has(word), name, "");
        }
        root = root.when(flows, "data-flow", "").when(scrolls, "data-scroll", "").when(live.as_ref().is_some_and(|live| live.picks), "data-pick", "").when(live.as_ref().and_then(|live| live.story.as_ref()).is_some_and(|story| story.play), "data-play", "");
        root.main = true;
        if line.is_some() {
            ink.want("lines");
        }
        for (on, name) in [(self.has("grow") || self.has("pop") || self.has("rise"), "grow"), (flows || self.tracks(), "flow"), (across, "across"), (scrolls, "scroll"), (self.has("enter") || live.is_some(), "enter"), (live.is_some(), "tools"), (layout == "right", "right")] {
            if on {
                ink.want(name);
            }
        }
        for name in ["compact", "alternate", "center", "chapters", "career", "log", "deploy", "changelog", "git", "gantt", "agenda", "story", "snake"] {
            if name == layout {
                ink.want(name);
            }
        }
        if self.lead() == Lead::Side || layout == "log" {
            ink.want("rail");
        }
        if layout == "deploy" {
            ink.want("compact");
        }
        let mut live = live;
        root = root.all(self.head(extra.aside)).all(live.as_mut().map(|live| std::mem::take(&mut live.tools)).unwrap_or_default());
        let order: Vec<usize> = match &live {
            Some(live) => live.order.clone(),
            None => {
                let (from, to, _) = self.cut;
                self.order(false).into_iter().take(to).skip(from).collect()
            }
        };
        if self.waits {
            ink.want("bones");
            root = root.add(self.ghosts::<N>()).add(part("span", "sr-only").set("role", "status").say("Loading"));
        } else if order.is_empty() && held.is_empty() {
            let text = self.empty.clone().unwrap_or_else(|| "Nothing here yet".into());
            root = root.add(part("p", "ot-tl-none").key("none").say(text));
        } else {
            root = match layout {
                "roadmap" => root.add(self.roadmap(&order, own, &mut ink)),
                "gantt" => root.all(self.gantt(&order, &mut ink)),
                "agenda" => root.add(self.agenda(&order, &mut ink)),
                "log" => root.add(self.log(&order, own, held, &mut ink, live.as_ref())),
                "chapters" => root.add(self.chapters(&order, own, held, &mut ink, live.as_ref())),
                "git" => root.add(self.git(&order, own, held, &mut ink, live.as_ref())),
                _ => {
                    let list = self.list(&order, own, held, &mut ink, live.as_ref());
                    match live.as_ref().and_then(|live| live.story.as_ref()) {
                        Some(story) => root.all(self.stage(list, story, order.len(), &mut ink, live.as_ref())),
                        None => root.add(list),
                    }
                }
            };
        }
        root = root.all(extra.footer.map(Kid::Own));
        if let Some(live) = &live {
            root = root.add(part("span", "sr-only").key("said").set("role", "status").say(live.said.clone()));
        }
        root.add(ink.finish())
    }

    fn shell<N>(&self, list: Part<N>) -> Part<N> {
        list.set("aria-label", self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "Timeline".into()))
    }

    fn list<N>(&self, order: &[usize], own: Vec<Vec<N>>, held: Vec<N>, ink: &mut Ink, live: Option<&Live<N>>) -> Part<N> {
        let layout = self.layout;
        let flat = match layout {
            "horizontal" => Some("start"),
            "order" => Some("center"),
            "stepper" if self.has("horizontal") => Some("center"),
            _ => None,
        };
        let scrolls = self.has("scroll") && flat.is_some();
        let mut list = self.shell(part("ol", crate::tw("ot-tl-list", self.list_class.as_deref()))).put("data-flat", flat.map(Into::into)).when(scrolls, "data-row", "").when(scrolls, "tabindex", "0");
        list.key = Some("list".into());
        let lines = self.lines(order);
        let more = self.more.filter(|more| order.len() > *more && !matches!(layout, "horizontal" | "order" | "snake" | "story"));
        let tail = more.is_some() || !held.is_empty();
        list = list.all(self.rows(&lines, own, tail, ink, live));
        if let Some(more) = more {
            ink.want("more");
            let text = self.more_text.clone().unwrap_or_else(|| "Show {n} more".into()).replace("{n}", &(order.len() - more).to_string());
            let label = part("label", "").add(part("input", "sr-only").set("type", "checkbox")).add(part("span", "").say(text)).add(part("span", "").say(self.less_text.clone()));
            list = list.add(part("li", "ot-tl-i ot-tl-more").key("more").set("data-m", "glyph").add(half("a", "rest", false)).add(part("span", "ot-tl-dot").set("data-k", "glyph").set("aria-hidden", "true").add(icon(icons::plus()))).add(part("div", "ot-tl-body").add(label)));
        }
        list.all(held.into_iter().map(Kid::Own))
    }

    fn rows<N>(&self, lines: &[Line], mut own: Vec<Vec<N>>, tail: bool, ink: &mut Ink, live: Option<&Live<N>>) -> Vec<Part<N>> {
        let layout = self.layout;
        let ahead = |from: usize| lines[from..].iter().find_map(|line| if let Kind::Item(at) = line.kind { Some(at) } else { None });
        let states: Vec<(bool, bool)> = lines
            .iter()
            .enumerate()
            .map(|(place, line)| match line.kind {
                Kind::Item(at) => {
                    let phase = self.phase(at);
                    (phase.reached(), phase == Phase::Now || self.has("flow") || layout == "order")
                }
                Kind::Head(_) => (ahead(place).is_some_and(|at| self.phase(at).reached()), false),
                Kind::Today => (true, false),
            })
            .collect();
        let reached: Vec<bool> = states.iter().map(|state| state.0).collect();
        let edges: Vec<bool> = states.iter().map(|state| state.0 && state.1).collect();
        let seams = self.seams(&reached, &edges);
        let grows = self.has("grow");
        let rail = self.rail();
        let boxed = self.boxed().then(|| self.paint_card(ink));
        let (_, _, paged) = self.cut;
        let last = lines.len().saturating_sub(1);
        let total: f64 = self.items.iter().filter_map(|item| item.duration.as_deref().and_then(seconds)).sum();
        let mut spent = 0.0;
        let mut turns = 0;
        let mut current = false;
        let mut out = Vec::with_capacity(lines.len());
        for (place, line) in lines.iter().enumerate() {
            let before = place.checked_sub(1).map(|at| seams[at]);
            let after = seams.get(place).copied().or((tail && place == last).then_some("rest"));
            let halves = |row: Part<N>| row.all(before.map(|on| half("a", on, grows))).all(after.map(|on| half("z", on, grows)));
            let at = match &line.kind {
                Kind::Item(at) => *at,
                Kind::Head(text) => {
                    let row = part("li", "ot-tl-i ot-tl-mark").key(format!("group {text}")).set("data-m", "mark").when(line.late, "data-late", "");
                    out.push(halves(row).add(part("span", "ot-tl-dot").set("data-k", "mark").set("aria-hidden", "true")).add(part("div", "ot-tl-body").add(part("p", "ot-tl-when").say(text.clone()))));
                    continue;
                }
                Kind::Today => {
                    let text = self.tongue.word(crate::kit::when::Word::Today);
                    let row = part("li", "ot-tl-i ot-tl-today").key("today").set("data-m", "dot").when(line.late, "data-late", "");
                    out.push(halves(row).add(part("span", "ot-tl-dot").set("data-k", "now").set("aria-hidden", "true")).add(part("div", "ot-tl-body").add(part("span", "ot-tl-pill").say(text))));
                    continue;
                }
            };
            let (item, phase, kind) = (&self.items[at], self.phase(at), self.kind(at));
            let key = &self.keys[at];
            let mut row = part("li", crate::tw("ot-tl-i group/item", self.item_class.as_deref())).key(key.clone()).set("data-at", phase.key()).set("data-on", phase.reached().to_string());
            if live.is_none() && self.has("enter") {
                row = row.set("data-tl-key", key.clone());
            }
            let mine = self.color(at, place);
            if mine != self.base() || line_is(self, "gradient") {
                row = row.set("data-tl-hue", ink.tint(mine));
            }
            if line_is(self, "gradient") {
                let next = lines.get(place + 1).and_then(|line| if let Kind::Item(at) = line.kind { Some(self.color(at, place + 1)) } else { None }).unwrap_or(mine);
                ink.rule(css::toward(next));
                row = row.set("data-tl-to", hue(next));
            }
            if kind != rail {
                row = row.set("data-m", kind);
            }
            let lead = self.lead();
            if matches!(lead, Lead::Above | Lead::Side) && (self.stamp(item).is_some() || item.version.is_some()) {
                row = row.set("data-lead", "time");
            }
            if lead == Lead::Side {
                if layout == "alternate" {
                    row = row.set("data-turn", if turns % 2 == 0 { "right" } else { "left" });
                } else {
                    row = row.set("data-side", "");
                }
            }
            turns += 1;
            if phase == Phase::Now && !current {
                current = true;
                row = row.set("aria-current", "step");
            }
            if paged > 0 {
                row = row.set("aria-setsize", paged.to_string()).set("aria-posinset", (self.cut.0 + turns).to_string());
            }
            row = row.when(line.late, "data-late", "");
            if let Some(live) = live {
                let on = live.picked.as_ref() == Some(key);
                row = row.when(live.picks, "data-picks", "").when(on, "data-picked", "").when(live.news.contains(key), "data-new", "");
                if live.story.is_some() && !on {
                    row = row.on("click", Act::Line(Deed::Go(place)));
                }
            }
            row = halves(row);
            if after == Some("flow") && layout == "order" {
                row = row.all(self.ride(item, ink));
            }
            if layout == "snake" && place < last {
                row = row.add(part("span", "ot-tl-bend").set("data-on", after.unwrap_or("rest")).set("aria-hidden", "true"));
            }
            if lead == Lead::Side {
                let version = item.version.as_ref().map(|version| part("span", "ot-tl-version").say(version.clone()));
                row = row.add(part("div", "ot-tl-side").all(version).all(self.time(item)));
            }
            let next = lines.get(place + 1..).unwrap_or_default().iter().find_map(|line| if let Kind::Item(at) = line.kind { Some(at) } else { None });
            let mut kids = self.body(at, std::mem::take(&mut own[at]), ink, live, self.near(at, next));
            if layout == "deploy" && total > 0.0 {
                if let Some(long) = item.duration.as_deref().and_then(seconds) {
                    let vars = ink.vars(format!("--tl-x:{:.2};--tl-y:{:.2}", spent / total * 100.0, long / total * 100.0));
                    kids.insert(1.min(kids.len()), part("div", "ot-tl-took").set("aria-hidden", "true").set("data-tl-v", vars).add(part("b", "")));
                    spent += long;
                }
            }
            row = row.add(self.marker(at));
            let shut = live.is_some_and(|live| live.story.is_some() && live.picked.as_ref() != Some(key));
            let body = match &boxed {
                Some((class, skin, filled)) => part("div", cx(&["ot-tl-body", class])).put("data-cd-skin", skin.map(Into::into)).when(*filled, "data-own", ""),
                None => part("div", "ot-tl-body"),
            };
            if boxed.is_some() && !matches!(layout, "center" | "horizontal" | "order" | "snake") {
                row = row.add(part("span", "ot-tl-stem").set("aria-hidden", "true"));
            }
            out.push(row.add(body.when(shut, "inert", "").all(kids)));
        }
        out
    }

    fn ride<N>(&self, item: &Milestone, ink: &mut Ink) -> Vec<Part<N>> {
        let carrier = self.carrier.clone().unwrap_or_else(|| Visual::from(icons::truck()));
        let ride = part("span", "ot-tl-ride").set("aria-hidden", "true").add(Kid::from(carrier));
        let Some(share) = item.progress else {
            return vec![ride.set("data-loop", "")];
        };
        let key = ink.vars(format!("--tl-go:{:.3}", share / 100.0));
        vec![part("span", "ot-tl-trail").set("aria-hidden", "true").set("data-tl-v", key.clone()), ride.set("data-tl-v", key)]
    }

    fn log<N>(&self, order: &[usize], own: Vec<Vec<N>>, held: Vec<N>, ink: &mut Ink, live: Option<&Live<N>>) -> Part<N> {
        ink.want("bits");
        let mut own = own;
        let mut out: Vec<Part<N>> = Vec::new();
        let mut last = None::<String>;
        for at in order {
            let item = &self.items[*at];
            let head = item.group.clone().or_else(|| self.group_by.as_deref().zip(self.when(item).as_ref()).and_then(|(by, when)| heading(by, when, self.now.as_ref(), self.tongue)));
            if head.is_some() && head != last {
                out.extend(head.clone().map(|text| part("li", "ot-tl-note").key(format!("group {text}")).say(text)));
                last = head;
            }
            let key = self.keys[*at].clone();
            let new = live.is_some_and(|live| live.news.contains(&key));
            if !item.mine && item.by.is_none() && item.avatar.is_none() {
                out.push(part("li", "ot-tl-note").key(key).when(new, "data-new", "").say(item.title.clone()).all(self.stamp(item).map(|stamp| part("span", "").say(format!(" · {}", stamp.text)))));
                continue;
            }
            let who = item.by.clone().unwrap_or_else(|| "You".into());
            let bubble = part("div", cx(&["ot-tl-bubble", self.card_class.as_deref().unwrap_or_default()]))
                .add(part("span", "sr-only").say(format!("{who}: ")))
                .add(part("p", crate::tw("ot-tl-text", self.text_class.as_deref())).say(item.title.clone()))
                .all(item.text.as_ref().map(|text| part("p", "ot-tl-text").say(text.clone())))
                .all(Road::files(&item.files))
                .all(std::mem::take(&mut own[*at]).into_iter().map(Kid::Own));
            let mut row = part("li", crate::tw("ot-tl-say", self.item_class.as_deref())).key(key.clone()).when(item.mine, "data-mine", "").when(new, "data-new", "");
            if live.is_none() && self.has("enter") {
                row = row.set("data-tl-key", key);
            }
            if !item.mine {
                row = row.add(part("span", "ot-tl-dot").set("data-k", "face").set("aria-hidden", "true").add(face(&who, item.avatar.as_ref())));
            }
            let under = self.stamp(item).map(|stamp| part("span", "ot-tl-time").say(if item.mine { stamp.text } else { format!("{who} · {}", stamp.text) }));
            out.push(row.add(bubble).all(under));
        }
        self.shell(part("ol", crate::tw("ot-tl-list", self.list_class.as_deref()))).all(out).all(held.into_iter().map(Kid::Own))
    }

    fn chapters<N>(&self, order: &[usize], own: Vec<Vec<N>>, held: Vec<N>, ink: &mut Ink, live: Option<&Live<N>>) -> Part<N> {
        let mut own = own;
        let by = self.group_by.as_deref().unwrap_or("year");
        let mut bunches: Vec<(String, Vec<usize>)> = Vec::new();
        for at in order {
            let item = &self.items[*at];
            let head = item.group.clone().or_else(|| self.when(item).and_then(|when| heading(by, &when, self.now.as_ref(), self.tongue))).or_else(|| bunches.last().map(|bunch| bunch.0.clone())).unwrap_or_default();
            match bunches.last_mut().filter(|bunch| bunch.0 == head) {
                Some(bunch) => bunch.1.push(*at),
                None => bunches.push((head, vec![*at])),
            }
        }
        let rows: Vec<Part<N>> = bunches
            .into_iter()
            .map(|(head, all)| {
                let mine: Vec<Vec<N>> = own.iter_mut().enumerate().map(|(at, kids)| if all.contains(&at) { std::mem::take(kids) } else { Vec::new() }).collect();
                let lines = self.lines(&all);
                let count = super::super::plural(all.len(), "event", "events");
                let big = part("p", "ot-tl-big").say(head.clone()).add(part("small", "").say(count));
                part("li", "ot-tl-chapter").key(format!("chapter {head}")).add(big).add(part("ol", "ot-tl-list").set("aria-label", head).all(self.rows(&lines, mine, false, ink, live)))
            })
            .collect();
        self.shell(part("ol", crate::tw("ot-tl-list", self.list_class.as_deref()))).all(rows).all(held.into_iter().map(Kid::Own))
    }

    fn git<N>(&self, order: &[usize], own: Vec<Vec<N>>, held: Vec<N>, ink: &mut Ink, live: Option<&Live<N>>) -> Part<N> {
        let mut own = own;
        ink.want("bits");
        let shown: Vec<&Milestone> = order.iter().map(|at| &self.items[*at]).collect();
        let (commits, lanes) = graph::graph(&shown);
        let paint = |lane: usize| if lane == 0 { self.base() } else { LANES[(lane - 1) % LANES.len()] };
        let wide = ink.vars(format!("--tl-n:{lanes}"));
        let rows: Vec<Part<N>> = order
            .iter()
            .zip(commits)
            .map(|(at, commit)| {
                let (item, phase) = (&self.items[*at], self.phase(*at));
                let key = self.keys[*at].clone();
                let place = ink.vars(format!("--tl-x:{}", commit.lane));
                let mut row = part("li", crate::tw("ot-tl-i group/item", self.item_class.as_deref()))
                    .key(key.clone())
                    .set("data-at", phase.key())
                    .set("data-tl-v", place)
                    .set("data-tl-hue", ink.tint(item.color.unwrap_or(paint(commit.lane))));
                if let Some(live) = live {
                    row = row.when(live.picks, "data-picks", "").when(live.picked.as_ref() == Some(&key), "data-picked", "").when(live.news.contains(&key), "data-new", "");
                } else if self.has("enter") {
                    row = row.set("data-tl-key", key);
                }
                for rail in commit.rails {
                    let go = match rail.track {
                        graph::Track::Above => "above",
                        graph::Track::Below => "below",
                        graph::Track::Through => "through",
                        graph::Track::Leaves => "leaves",
                        graph::Track::Joins => "joins",
                    };
                    let vars = ink.vars(format!("--tl-x:{};--tl-y:{}", rail.to, rail.lane));
                    row = row.add(part("span", "ot-tl-rail").set("aria-hidden", "true").set("data-go", go).when(rail.to < rail.lane, "data-back", "").set("data-tl-v", vars).set("data-tl-hue", ink.tint(paint(rail.to))));
                }
                let kids = self.body(*at, std::mem::take(&mut own[*at]), ink, live, self.items[*at].gap.clone());
                row.add(self.marker(*at)).add(part("div", "ot-tl-body").all(kids))
            })
            .collect();
        self.shell(part("ol", crate::tw("ot-tl-list", self.list_class.as_deref()))).set("data-tl-v", wide).all(rows).all(held.into_iter().map(Kid::Own))
    }

    fn stage<N>(&self, list: Part<N>, story: &Story, many: usize, ink: &mut Ink, live: Option<&Live<N>>) -> Vec<Part<N>> {
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "Timeline".into());
        let vars = ink.vars(format!("--tl-n:{many};--tl-spot:{};--tl-pull:{}px;--tl-sec:{}s", story.at, story.pull, self.seconds));
        let stage = part("div", cx(&["ot-tl-stage", FOCUS_RING]))
            .key("stage")
            .put("id", live.map(|live| live.id.clone()))
            .set("role", "group")
            .set("aria-roledescription", "carousel")
            .set("aria-label", label)
            .set("tabindex", "0")
            .set("data-tl-v", vars.clone())
            .when(story.pressed, "data-press", "")
            .when(story.pull != 0.0, "data-hold", "")
            .on("pointerdown", Act::Line(Deed::Hold))
            .on("pointermove", Act::Line(Deed::Move))
            .on("pointerup", Act::Line(Deed::Release))
            .on("pointercancel", Act::Line(Deed::Drop))
            .on("keydown", Act::Line(Deed::Key))
            .add(part("div", "ot-tl-pane").add(list));
        let order: &[usize] = live.map(|live| live.order.as_slice()).unwrap_or_default();
        let dots = order.iter().enumerate().map(|(place, at)| {
            let on = place == story.at;
            let name = format!("{}, {} of {many}", self.items[*at].title, place + 1);
            button("", Act::Line(Deed::Go(place))).set("aria-label", name).when(on, "aria-current", "step").add(part("i", "").set("aria-hidden", "true"))
        });
        let arrow = |label: &str, visual: icons::Icon, off: bool, deed: Deed| button(&cx(&["ot-tl-arrow", FOCUS_RING]), Act::Line(deed)).set("aria-label", label).when(off, "aria-disabled", "true").add(icon(visual));
        let play = self.has("play").then(|| if story.play { arrow("Pause", icons::pause(), false, Deed::Play) } else { arrow("Play", icons::play(), false, Deed::Play) });
        let arrows = part("div", "ot-tl-arrows").all(play).add(arrow("Earlier", icons::arrow_left(), story.at == 0, Deed::Step(-1))).add(arrow("Later", icons::arrow_right(), story.at + 1 >= many, Deed::Step(1)));
        vec![stage, part("div", "ot-tl-keys").key("keys").set("data-tl-v", vars).add(part("div", "ot-tl-dots").all(dots)).add(arrows)]
    }
}

fn line_is(road: &Road, name: &str) -> bool {
    road.line() == Some(name)
}

fn joined(before: bool, after: bool) -> &'static str {
    match (before, after) {
        (true, true) => "full",
        _ => "rest",
    }
}

pub fn half<N>(end: &str, on: &'static str, grows: bool) -> Part<N> {
    let class = if end == "a" { "ot-tl-a" } else { "ot-tl-z" };
    part("span", class).set("aria-hidden", "true").set("data-on", on).all((grows && on != "rest").then(|| part("b", "")))
}
