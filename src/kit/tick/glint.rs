use super::glint_css as css;
use super::{part, plural, Act, Kid, Part};
use crate::kit::color::math::{parse, short, Rgba};
use crate::kit::entry::Tell;
use crate::kit::shine::cut::letters;
use crate::kit::shine::paint::{readable, Paper, Stop, LARGE};
use crate::kit::shine::{address, tint};
use crate::kit::{cx, short_hash};
use crate::look::initials;
use crate::{Color, Num, Strs, Variant, Visual};

pub mod find;
pub mod pens;

use find::{around, search, Found};
use pens::Strip;

const KINDS: [&str; 33] = [
    "marker", "underline", "box", "felt", "strokes", "low", "sketch", "double", "wavy", "dashed", "dotted", "strike", "scribble", "circle", "frame", "bracket", "crossed", "arrow", "spot", "glow",
    "gradient", "pill", "code", "invert", "outline", "added", "removed", "selection", "neon", "tape", "redact", "spoiler", "blur",
];
const MOVING: [&str; 13] = ["felt", "strokes", "low", "sketch", "double", "wavy", "strike", "scribble", "circle", "frame", "bracket", "crossed", "arrow"];
const PLAIN: [&str; 9] = ["marker", "underline", "box", "pill", "code", "invert", "outline", "added", "removed"];
const NAMES: [(&str, &str); 10] = [
    ("person", "sky"),
    ("place", "emerald"),
    ("date", "amber"),
    ("time", "amber"),
    ("company", "violet"),
    ("org", "violet"),
    ("money", "green"),
    ("product", "pink"),
    ("event", "orange"),
    ("law", "red"),
];
const TERMS: [&str; 7] = ["yellow", "sky", "pink", "lime", "violet", "orange", "teal"];
const SIZES: [&str; 5] = ["text-xs", "text-sm", "", "text-lg", "text-2xl"];
const FLAG: &str = "[--hl-d:0%] dark:[--hl-d:100%]";
const LINES: &str = "[--hl-u:var(--hl-ua)] dark:[--hl-u:var(--hl-ub)]";
const CAPS: &str = "[--hl-v:var(--hl-va)] dark:[--hl-v:var(--hl-vb)]";
const UP: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 10l4-4 4 4\"/></svg>";
const DOWN: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 6l4 4 4-4\"/></svg>";

props! {
    Highlight [
        "marker", "underline", "box", "felt", "strokes", "low", "sketch", "double", "wavy", "dashed", "dotted", "strike", "scribble", "circle", "frame", "bracket", "crossed", "arrow", "spot",
        "glow", "gradient", "pill", "code", "invert", "outline", "added", "removed", "selection", "neon", "tape", "redact", "spoiler", "blur", "draw", "load", "hover", "still", "each", "buzz",
        "back", "whole", "exact", "count", "legend", "tools", "pen"
    ] {
        text: String,
        find: Strs,
        colors: Strs,
        at: Num,
        around: Num,
        tint: String,
        delay: Num,
        step: Num,
        seconds: Num,
        note: String,
        by: String,
        number: Num,
        href: String,
        label: String,
        kind: String,
        icon: Visual,
        fix: Strs,
        onfix: Tell,
        marks: Strs,
    }
}

#[derive(Default)]
struct Sheet {
    outside: String,
    inside: String,
}

impl Sheet {
    fn add(&mut self, rules: &str) {
        self.inside.push_str(rules);
    }

    fn pair(&mut self, (keys, rules): (&str, &str)) {
        self.outside.push_str(keys);
        self.inside.push_str(rules);
    }

    fn done<N>(self, name: &str, vars: &str) -> Part<N> {
        part("style", "").say(format!("{}@layer components{{{}.{name}{{{}}}}}", self.outside, self.inside, vars.trim_end_matches(';')))
    }
}

pub fn wash((_, c, h): Stop, paper: Paper) -> Rgba {
    match paper {
        Paper::Light => Rgba { a: 0.82, ..Rgba::from_oklch(0.89, c.min(0.17), h) },
        Paper::Dark => Rgba { a: 0.78, ..Rgba::from_oklch(0.5, (c * 0.72).min(0.13), if (80.0..118.0).contains(&h) { 84.0 } else { h }) },
    }
}

pub fn pen(stop: Stop, paper: Paper) -> Rgba {
    readable(stop, paper, LARGE)
}

fn both(paint: fn(Stop, Paper) -> Rgba, stop: Stop) -> String {
    format!("color-mix(in srgb,{} var(--hl-d),{})", paint(stop, Paper::Dark).hex(), paint(stop, Paper::Light).hex())
}

fn named(name: &str) -> Option<Stop> {
    match Color::parse(name) {
        Some(Color::Default) => Some((0.6, 0.012, 60.0)),
        Some(color) => Some(tint(color).2[0]),
        None => parse(name).map(Rgba::oklch),
    }
}

fn blocks(text: Option<&str>) -> String {
    text.map_or_else(|| "\u{2588}".repeat(8), |text| letters(text).into_iter().map(|letter| if letter.trim().is_empty() { " " } else { "\u{2588}" }).collect())
}

pub fn penned(text: &str, marks: &[String], picked: &str) -> Option<Vec<String>> {
    let picked = picked.trim();
    if picked.is_empty() || !text.contains(picked) || marks.iter().any(|mark| mark.contains(picked)) {
        return None;
    }
    Some(marks.iter().filter(|mark| !picked.contains(mark.as_str())).cloned().chain([picked.to_string()]).collect())
}

fn placed(text: &str, marks: &Strs) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    for (term, mark) in marks.iter().enumerate().filter(|(_, mark)| !mark.is_empty()) {
        let free = text.match_indices(mark.as_str()).map(|(at, _)| at..at + mark.len()).find(|place| out.iter().all(|one| one.place.end <= place.start || one.place.start >= place.end));
        out.extend(free.map(|place| Found { place, term }));
    }
    out.sort_by_key(|one| one.place.start);
    out
}

impl<N> Highlight<N> {
    fn mode(&self) -> &'static str {
        let own = self.look.words.iter().rev().find_map(|word| KINDS.iter().find(|kind| *kind == word));
        own.copied().unwrap_or(match self.look.variant {
            _ if self.fix.is_some() => "wavy",
            Some(Variant::Outline) => "outline",
            Some(Variant::Glow) => "glow",
            Some(Variant::Gradient) => "gradient",
            Some(Variant::Dashed) => "dashed",
            _ => "marker",
        })
    }

    fn stop(&self) -> Stop {
        let kind = self.kind.as_deref().map(|kind| NAMES.iter().find(|(name, _)| name.eq_ignore_ascii_case(kind.trim())).map_or("violet", |(_, color)| color));
        let usual = match self.mode() {
            _ if self.fix.is_some() => "red",
            "marker" | "felt" | "strokes" | "low" | "spot" | "tape" => "yellow",
            "strike" | "crossed" | "scribble" => "red",
            "neon" => "pink",
            "spoiler" | "blur" => "stone",
            _ => "orange",
        };
        let own = self.look.color.filter(|color| *color != Color::Default).map(|color| tint(color).2[0]);
        self.tint.as_deref().and_then(named).or(own).or_else(|| named(kind.unwrap_or(usual))).unwrap_or((0.86, 0.17, 90.0))
    }

    fn moves(&self) -> bool {
        let look = &self.look;
        !look.has("still") && (look.has("draw") || look.has("load") || look.has("hover") || (MOVING.contains(&self.mode()) && self.fix.is_none()))
    }

    fn bare(&self) -> bool {
        PLAIN.contains(&self.mode()) && !self.moves()
    }

    fn simple(&self) -> bool {
        self.bare()
            && self.tint.is_none()
            && self.label.is_none()
            && self.kind.is_none()
            && self.note.is_none()
            && self.by.is_none()
            && self.number.is_none()
            && self.href.is_none()
            && self.fix.is_none()
    }

    fn paint(&self) -> String {
        let look = &self.look;
        let color = look.color.filter(|color| *color != Color::Default);
        let ink = color.unwrap_or(Color::Primary).tone();
        let paint = match self.mode() {
            "underline" => cx(&["bg-transparent underline decoration-current/50 decoration-[0.14em] underline-offset-[0.2em] [text-decoration-skip-ink:none]", ink.ink]),
            "box" => cx(&["rounded-md border-2 bg-transparent px-1 text-inherit", ink.line]),
            "outline" => cx(&["rounded-[0.35em] border bg-transparent px-[0.35em] py-[0.05em]", ink.line, ink.ink]),
            "pill" => cx(&["rounded-full px-[0.6em] py-[0.1em] text-inherit", color.unwrap_or(Color::Warning).tone().fill_soft]),
            "code" => cx(&[
                "rounded-[0.35em] border border-stone-900/10 bg-stone-900/[0.06] px-[0.35em] py-[0.08em] font-mono text-[0.9em] dark:border-white/15 dark:bg-white/10",
                color.map_or("text-inherit", |color| color.tone().ink),
            ]),
            "invert" => "bg-stone-900 px-[0.3em] py-[0.05em] text-white dark:bg-stone-100 dark:text-stone-900".to_string(),
            "added" => "rounded-[0.2em] bg-emerald-500/20 px-[0.15em] text-emerald-900 no-underline dark:text-emerald-200".to_string(),
            "removed" => "rounded-[0.2em] bg-red-500/15 px-[0.15em] text-red-900 line-through decoration-red-500/70 dark:text-red-200".to_string(),
            _ => match color {
                Some(color) => cx(&["rounded-[0.25em] px-[0.2em] text-inherit", color.tone().fill_soft]),
                None => "rounded-[0.25em] bg-amber-200/80 px-[0.2em] text-inherit dark:bg-amber-400/30".to_string(),
            },
        };
        let dyed = match (self.tint.is_some(), self.mode()) {
            (true, "underline") => "[text-decoration-color:var(--hl-c)] text-inherit",
            (true, "box" | "outline") => "border-[color:var(--hl-c)] text-inherit",
            (true, "marker" | "pill") => "bg-[var(--hl-f)] dark:bg-[var(--hl-f)]",
            _ => "",
        };
        let corner = look.radius.map_or("", |radius| radius.pick(["rounded-none", "rounded-[0.12em]", "", "", "rounded-[0.45em]", "rounded-full px-[0.55em]"]));
        crate::tw(&cx(&["box-decoration-clone", &paint]), Some(&cx(&[dyed, corner, look.pick(SIZES)])))
    }

    pub fn class(&self) -> String {
        self.look.finish(&self.paint())
    }

    fn tag(&self) -> &'static str {
        match self.mode() {
            "added" => "ins",
            "removed" => "del",
            "code" => "code",
            _ => "mark",
        }
    }

    fn vars(&self) -> String {
        let stop = self.stop();
        let mut out = format!("--hl-c:{};--hl-m:{};", both(pen, stop), Rgba::from_oklch(stop.0, stop.1, stop.2).hex());
        let time = |name: &str, value: f64| if value.is_finite() && value > 0.0 { format!("--hl-{name}:{}s;", short(value, 2)) } else { String::new() };
        if let Some(seconds) = self.seconds {
            out.push_str(&time("s", seconds.get()));
        }
        if self.delay.is_some() || self.step.is_some() {
            out.push_str(&time("z", 0.25 + self.delay.map_or(0.0, Num::get) + self.step.map_or(0.0, Num::get) * 0.45));
        }
        match self.mode() {
            "marker" | "pill" => out.push_str(&format!("--hl-f:{};", both(wash, stop))),
            "gradient" => {
                let next = (stop.0, stop.1, stop.2 - 55.0);
                out.push_str(&format!("--hl-f:{};--hl-g:{};", both(wash, stop), both(wash, (next.0, next.1, next.2.rem_euclid(360.0)))));
            }
            "neon" => out.push_str(&format!("--hl-n:{};", Rgba::from_oklch(0.72, stop.1.max(0.2), stop.2).hex())),
            "tape" => out.push_str(&format!("--hl-t:{};", Rgba { a: 0.9, ..Rgba::from_oklch(0.9, stop.1.min(0.1), stop.2) }.hex())),
            _ => {}
        }
        if self.note.is_some() || self.by.is_some() || self.fix.is_some() {
            out.push_str("--hl-ink:color-mix(in srgb,#fafaf9 var(--hl-d),#1c1917);--hl-paper:color-mix(in srgb,#292524 var(--hl-d),#fff);");
        }
        out
    }

    fn wear(&self, sheet: &mut Sheet, vars: &mut String) -> (String, Option<&'static Strip>) {
        let mode = self.mode();
        if self.kind.is_some() {
            sheet.add(css::KIND);
            return ("ot-hl-kind".to_string(), None);
        }
        if self.bare() {
            return (self.paint(), None);
        }
        if let Some(strip) = pens::strip(mode) {
            let stop = self.stop();
            let color = |paper| if strip.inked { pen(stop, paper) } else { wash(stop, paper) }.hex();
            vars.push_str(&format!("--hl-h:{};--hl-y:{};--hl-ua:{};--hl-ub:{};", strip.height, strip.place, strip.picture(&color(Paper::Light)), strip.picture(&color(Paper::Dark))));
            if !strip.inked {
                vars.push_str(&format!("--hl-va:{};--hl-vb:{};", strip.cap(&color(Paper::Light)), strip.cap(&color(Paper::Dark))));
            }
            let (rules, class) = match (strip.inked, mode) {
                (_, "strike" | "scribble") => (css::STRUCK, "ot-hl-struck"),
                (true, _) => (css::STRIP, "ot-hl-strip"),
                (false, _) => (css::FELT, "ot-hl-felt"),
            };
            sheet.add(rules);
            let each = self.look.has("each") || (!strip.inked && !self.moves());
            if each {
                sheet.add(css::EACH);
            }
            return (cx(&[class, if each { "ot-hl-each" } else { "" }]), Some(strip));
        }
        let flat = match mode {
            "marker" => Some(("--hl-u:linear-gradient(var(--hl-f) 0 0);--hl-h:100%;--hl-y:0;", "rounded-[0.25em]")),
            "pill" => Some(("--hl-u:linear-gradient(var(--hl-f) 0 0);--hl-h:100%;--hl-y:0;", "rounded-full px-[0.6em]")),
            "gradient" => Some(("--hl-u:linear-gradient(100deg,var(--hl-f),var(--hl-g));--hl-h:100%;--hl-y:0;", "rounded-[0.3em] px-[0.2em]")),
            "underline" => Some(("--hl-u:linear-gradient(var(--hl-c) 0 0);--hl-h:.12em;--hl-y:96%;", "")),
            _ => None,
        };
        if let Some((own, more)) = flat {
            vars.push_str(own);
            sheet.add(css::STRIP);
            let each = self.look.has("each") || (mode == "gradient" && !self.moves());
            if each {
                sheet.add(css::EACH);
            }
            return (cx(&["ot-hl-strip", more, if each { "ot-hl-each" } else { "" }]), None);
        }
        let known = match mode {
            "circle" | "frame" | "box" | "bracket" | "crossed" | "arrow" => {
                sheet.add(css::DRAWN);
                sheet.add(match mode {
                    "circle" => css::RING,
                    "frame" | "box" => css::CRATE,
                    "bracket" => css::PINCH,
                    "arrow" => css::ARROW,
                    _ => css::SWEEP,
                });
                match (mode, self.look.has("back")) {
                    ("arrow", true) => "ot-hl-drawn ot-hl-point ot-hl-back",
                    ("arrow", false) => "ot-hl-drawn ot-hl-point",
                    _ => "ot-hl-drawn",
                }
            }
            "spot" => {
                sheet.add(css::SPOT);
                "ot-hl-spot"
            }
            "glow" => {
                sheet.add(css::GLOW);
                "ot-hl-glow"
            }
            "neon" => {
                sheet.pair(css::NEON);
                "ot-hl-neon"
            }
            "tape" => {
                sheet.add(css::TAPE);
                "ot-hl-tape"
            }
            "selection" => {
                sheet.add(css::SELECT);
                "ot-hl-select"
            }
            "redact" => {
                sheet.add(css::REDACT);
                "ot-hl-redact"
            }
            "spoiler" | "blur" => {
                sheet.pair(css::SPOILER);
                "ot-hl-veil"
            }
            _ => return (self.paint(), None),
        };
        (known.to_string(), None)
    }

    fn overlay(&mut self, core: Part<N>) -> Part<N> {
        let over = |class: &str| part("span", format!("ot-hl-pen {class}")).set("aria-hidden", "true");
        match self.mode() {
            "circle" => core.add(over("ot-hl-ring").add(Kid::Draw(pens::sheet(pens::RING)))),
            "frame" => core.add(over("ot-hl-crate").add(Kid::Draw(pens::sheet(pens::CRATE)))),
            "box" if self.moves() => core.add(over("ot-hl-crate").add(Kid::Draw(pens::sheet(pens::CRATE)))),
            "crossed" => core.add(over("ot-hl-sweep").add(Kid::Draw(pens::sheet(pens::CROSS)))),
            "bracket" => core.add(over("ot-hl-pinch")),
            "arrow" => {
                let core = core.add(over("ot-hl-arrow").add(Kid::Draw(pens::ARROW.to_string())));
                match self.note.take() {
                    Some(note) => core.add(part("span", "ot-hl-hand").say(note)),
                    None => core,
                }
            }
            _ => core,
        }
    }

    fn bubble(&mut self, sheet: &mut Sheet) -> Option<Part<N>> {
        if self.mode() == "arrow" || (self.note.is_none() && self.by.is_none() && self.fix.is_none()) {
            return None;
        }
        sheet.add(css::NOTE);
        let mut card = part("span", "ot-hl-bubble").set("role", if self.fix.is_some() { "group" } else { "note" });
        if let Some(by) = self.by.take() {
            card = card.add(part("span", "ot-hl-who").add(part("i", "").set("aria-hidden", "true").say(initials(&by))).say(by));
        }
        if let Some(note) = self.note.take() {
            card = card.add(part("span", if self.fix.is_some() { "ot-hl-dim" } else { "" }).say(note));
        }
        if let Some(fixes) = self.fix.take() {
            let live = self.onfix.is_some();
            card = card.set("aria-label", "Suggestions").add(part("span", "ot-hl-fixes").all(fixes.0.into_iter().map(|fix| {
                if live {
                    part("button", "").set("type", "button").on("click", Act::Say(fix.clone())).say(fix)
                } else {
                    part("span", "").say(fix)
                }
            })));
        }
        Some(card)
    }

    fn pin(&mut self, sheet: &mut Sheet) -> Option<Part<N>> {
        let number = self.number.map(|number| short(number.get(), 0));
        let href = self.href.take().as_deref().and_then(address);
        if number.is_none() && href.is_none() {
            return None;
        }
        sheet.add(css::PIN);
        let shown = number.unwrap_or_else(|| "\u{2197}".to_string());
        Some(match href {
            Some(href) => part("a", "ot-hl-pin").set("aria-label", format!("Note {shown}")).set("href", href).say(shown),
            None => part("span", "ot-hl-pin").say(shown),
        })
    }

    pub fn draw(mut self, uid: &str) -> Vec<Part<N>> {
        if self.look.has("pen") || self.find.is_some() {
            return self.hits(uid);
        }
        let kids = std::mem::take(&mut self.kids);
        let text = self.text.take();
        let said = text.clone();
        let fill = |piece: Part<N>| match text {
            Some(text) => piece.say(text),
            None => piece.all(kids.into_iter().map(Kid::Own)),
        };
        let icon = self.icon.take().map(|icon| part("span", "me-[.3em] inline-block align-[-.125em] [&_svg]:size-[1em]").set("aria-hidden", "true").add(Kid::from(icon)));
        if self.simple() {
            let mut main = fill(part(self.tag(), self.class()).put("id", self.look.id.take()).all(icon));
            main.main = true;
            return vec![main];
        }
        let mode = self.mode();
        let painted = self.bare() && self.kind.is_none();
        let mut sheet = Sheet::default();
        let mut vars = self.vars();
        if !painted {
            sheet.add(css::BASE);
            sheet.outside.push_str(css::COUNT);
        }
        let (worn, strip) = self.wear(&mut sheet, &mut vars);
        let themes = match strip.map(|strip| strip.inked) {
            Some(true) => cx(&[FLAG, LINES]),
            Some(false) => cx(&[FLAG, LINES, CAPS]),
            None => FLAG.to_string(),
        };
        let front = cx(&[&format!("ot-hl-{}", short_hash(&vars)), &themes]);
        let mut outer: Vec<&str> = Vec::new();
        let mut motion = "";
        if self.moves() {
            if self.look.has("hover") {
                sheet.add(css::HOVER);
                motion = "ot-hl-hover";
            } else {
                sheet.pair(css::EYE);
                motion = "ot-hl-draw";
                if !self.look.has("load") {
                    outer.push("ot-hl-eye");
                }
            }
        }
        let label = self.label.take();
        if label.is_some() {
            sheet.add(css::LABEL);
            outer.push("ot-hl-over");
        }
        let bubble = self.bubble(&mut sheet);
        if bubble.is_some() {
            outer.push("ot-hl-tip");
        }
        let pin = self.pin(&mut sheet);
        let wrapped = !outer.is_empty() || pin.is_some();
        let veil = matches!(mode, "spoiler" | "blur");
        let class = cx(&[if wrapped { "" } else { &front }, if painted { "" } else { "ot-hl" }, &worn, motion, self.look.pick(SIZES)]);
        let mut core = part(if veil { "label" } else { self.tag() }, self.look.finish(&class)).put("id", self.look.id.take()).when(self.look.has("buzz"), "data-buzz", "").all(icon);
        core.main = true;
        core = match mode {
            "spoiler" | "blur" => core
                .set("data-veil", if mode == "blur" { "blur" } else { "dust" })
                .add(part("input", "").set("type", "checkbox").set("aria-label", "Show the hidden text"))
                .add(fill(part("span", ""))),
            "redact" => core.set("role", "img").set("aria-label", "Redacted").say(blocks(said.as_deref())),
            _ => fill(core),
        };
        if let Some(kind) = self.kind.take() {
            core = core.add(part("small", "").say(kind));
        }
        core = self.overlay(core);
        let name = front.split(' ').next().unwrap_or_default().to_string();
        if !wrapped {
            return vec![sheet.done(&name, &vars), core];
        }
        let mut root = part("span", cx(&[&front, &outer.join(" ")])).all(label.map(|label| part("span", "ot-hl-label").say(label))).add(core);
        if let Some(bubble) = bubble {
            root = root.set("tabindex", "0").add(bubble);
        }
        vec![sheet.done(&name, &vars), root.all(pin)]
    }

    fn hue(&self, term: usize) -> Stop {
        let own = self.colors.as_ref().filter(|colors| !colors.is_empty()).and_then(|colors| colors.get(term % colors.len()));
        let alone = self.look.color.is_some() || self.tint.is_some() || self.look.has("pen");
        own.and_then(named).unwrap_or_else(|| if alone { self.stop() } else { named(TERMS[term % TERMS.len()]).unwrap_or_else(|| self.stop()) })
    }

    fn hits(mut self, uid: &str) -> Vec<Part<N>> {
        let look = self.look.clone();
        let text = self.text.take().unwrap_or_default();
        let writes = look.has("pen");
        let marks = self.marks.take().unwrap_or_default();
        let terms = self.find.take().unwrap_or_default();
        let found = if writes { placed(&text, &marks) } else { search(&text, &terms.0, look.has("whole"), look.has("exact")) };
        let now = self.at.map_or(0, |at| (at.get().max(0.0) as usize).min(found.len()));
        let mut sheet = Sheet::default();
        let mut vars = self.vars();
        let flat = self.mode() == "marker";
        let (worn, strip) = if flat {
            sheet.add(css::HITS);
            (String::new(), None)
        } else {
            sheet.add(css::BASE);
            sheet.outside.push_str(css::COUNT);
            self.look.words.push("still");
            self.wear(&mut sheet, &mut vars)
        };
        let shades = if writes { 1 } else { terms.len() };
        let name = format!("ot-hl-{}", short_hash(&format!("{vars}{terms:?}{:?}", self.colors)));
        for term in (0..shades).filter(|_| flat) {
            let stop = self.hue(term);
            if term == 0 {
                vars.push_str(&format!("--hl-f:{};", both(wash, stop)));
            } else {
                sheet.add(&format!(".{name} .t{term}{{--hl-f:{};--hl-c:{}}}", both(wash, stop), both(pen, stop)));
            }
        }
        if now > 0 && !writes {
            sheet.add(css::NOW);
        }
        let mark = |at: usize, hit: &Found| {
            let term = if hit.term > 0 && !writes && flat { format!("t{}", hit.term) } else { String::new() };
            let current = at + 1 == now && !writes;
            let quote = &text[hit.place.clone()];
            let piece = part("mark", cx(&[&term, &worn, if worn.is_empty() || PLAIN.contains(&self.mode()) { "" } else { "ot-hl" }])).when(current, "data-now", "").when(current, "aria-current", "true");
            let piece = if look.has("tools") { piece.set("id", format!("{uid}-{}", at + 1)) } else { piece };
            let piece = if writes {
                let act = || Act::Say(marks.get(hit.term).unwrap_or_default().to_string());
                piece.set("tabindex", "0").set("title", "Click to remove").on("click", act()).on("keydown", act())
            } else {
                piece
            };
            piece.say(quote)
        };
        let shown = match self.around.map(|room| room.get().max(0.0) as usize) {
            Some(room) => around(&text, &found, room),
            None => 0..text.len(),
        };
        let mut body: Vec<Kid<N>> = Vec::new();
        let mut last = shown.start;
        if shown.start > 0 {
            body.push(Kid::Text("\u{2026} ".into()));
        }
        for (at, hit) in found.iter().enumerate().filter(|(_, hit)| hit.place.start >= shown.start && hit.place.end <= shown.end) {
            if hit.place.start > last {
                body.push(Kid::Text(text[last..hit.place.start].to_string()));
            }
            body.push(Kid::Part(mark(at, hit)));
            last = hit.place.end;
        }
        if last < shown.end {
            body.push(Kid::Text(text[last..shown.end].to_string()));
        }
        if shown.end < text.len() {
            body.push(Kid::Text(" \u{2026}".into()));
        }
        let asked = terms.iter().any(|term| !term.trim().is_empty());
        let class = cx(&[&name, FLAG, if strip.is_some() { LINES } else { "" }, if strip.is_some_and(|strip| !strip.inked) { CAPS } else { "" }, "ot-hl-hits", if writes { "ot-hl-penned" } else { "" }, look.pick(SIZES)]);
        let mut root = part("span", look.finish(&class)).put("id", look.id.clone());
        root.main = true;
        if look.has("legend") {
            sheet.add(css::LEGEND);
            root = root.add(part("span", "ot-hl-legend").all(terms.iter().enumerate().filter(|(_, term)| !term.trim().is_empty()).map(|(at, term)| {
                let count = found.iter().filter(|hit| hit.term == at).count();
                part("span", if at > 0 { format!("t{at}") } else { String::new() }).add(part("i", "").set("aria-hidden", "true")).say(term.clone()).add(part("b", "").say(count.to_string()))
            })));
        }
        if look.has("tools") {
            sheet.add(css::TOOLS);
            let total = found.len();
            let step = |label: &str, to: usize, svg: &str| {
                part("button", "").set("type", "button").set("aria-label", label).when(total == 0, "disabled", "").on("click", Act::Place(to)).add(Kid::Draw(svg.to_string()))
            };
            let told = match (total, now) {
                (0, _) if asked => "No matches".to_string(),
                (0, _) => "Type to search".to_string(),
                (total, 0) => plural(total, "match", "matches"),
                (total, now) => format!("{now} of {total}"),
            };
            root = root.add(
                part("span", "ot-hl-tools")
                    .add(part("span", "").set("role", "status").say(told))
                    .add(step("Previous match", if now <= 1 { total } else { now - 1 }, UP))
                    .add(step("Next match", if total == 0 { 0 } else { now % total + 1 }, DOWN)),
            );
        }
        if writes {
            sheet.add(css::PENNED);
            root = root.on("mouseup", Act::Write).on("touchend", Act::Write);
        }
        root = root.all(body);
        if look.has("count") && asked {
            sheet.add(css::TALLY);
            root = root.add(part("span", "ot-hl-tally").set("role", "status").say(if found.is_empty() { "No matches".to_string() } else { plural(found.len(), "match", "matches") }));
        }
        vec![sheet.done(&name, &vars), root]
    }
}

#[macro_export]
macro_rules! highlight {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_glint!([$($o)*] light $b $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start highlight Highlight; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_glint {
    ([] light $b:tt $p:ident $a:tt) => {{
        $crate::__shine_text!($p);
        $crate::__shine_draw!($p.draw(""), $a)
    }};
    ([] fixes $b:tt $p:ident $a:tt) => {{
        let __tell = $p.onfix.clone();
        $crate::__glint_live!($p.draw(""), $a, move |__act: &$crate::kit::tick::Act| {
            if let (::core::option::Option::Some(__tell), $crate::kit::tick::Act::Say(__word)) = (&__tell, __act) {
                __tell(::core::clone::Clone::clone(__word));
            }
        })
    }};
    ([] tools [] $p:ident $a:tt) => {{
        let __own: State<usize> = state(0usize);
        $crate::__weigh_glint!([] tools [__own] $p $a)
    }};
    ([] tools [$b:expr] $p:ident $a:tt) => {{
        let __at: State<usize> = $b;
        let __uid = uid();
        $p.at = ::core::option::Option::Some(::core::convert::Into::into(__at.get() as i32));
        let __far = __uid.clone();
        $crate::__shine_text!($p);
        let __long = $p.text.as_ref().is_some_and(|__text| __text.len() > 600);
        $crate::__glint_live!($p.draw(&__uid), $a, move |__act: &$crate::kit::tick::Act| {
            if let $crate::kit::tick::Act::Place(__to) = __act {
                __at.set(*__to);
                let __id = ::std::format!("{__far}-{__to}");
                if __long {
                    timer::after(30, move || page::scroll_into_view(&__id, page::Scroll::Smooth));
                }
            }
        })
    }};
    ([] pen [] $p:ident $a:tt) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        $crate::__weigh_glint!([] pen [__own] $p $a)
    }};
    ([] pen [$b:expr] $p:ident $a:tt) => {{
        let __marks: State<::std::vec::Vec<::std::string::String>> = $b;
        $p.marks = ::core::option::Option::Some(::core::convert::Into::into(__marks.get()));
        $crate::__shine_text!($p);
        let __text = $p.text.clone().unwrap_or_default();
        $crate::__glint_live!($p.draw(""), $a, move |__act: &$crate::kit::tick::Act| {
            let (__picked, __have) = (page::selection(), __marks.get());
            let __next = match __act {
                $crate::kit::tick::Act::Say(__quote) if __picked.is_empty() => ::core::option::Option::Some(__have.into_iter().filter(|__one| __one != __quote).collect()),
                $crate::kit::tick::Act::Write => $crate::kit::glint::penned(&__text, &__have, &__picked),
                _ => ::core::option::Option::None,
            };
            if let ::core::option::Option::Some(__next) = __next {
                __marks.set(__next);
            }
        })
    }};
    ([onfix $($o:tt)*] light $($n:tt)*) => { $crate::__weigh_glint!([$($o)*] fixes $($n)*) };
    ([(tools) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_glint!([$($o)*] tools $($n)*) };
    ([(pen) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_glint!([$($o)*] pen $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_glint!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __glint_live {
    ($parts:expr, [$($a:tt)*], $run:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<dyn ::core::ops::Fn(&$crate::kit::tick::Act)>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    if __e.kind != "keydown" || ::core::matches!(__e.key.as_str(), "Enter" | " " | "Delete" | "Backspace") {
                        __mine(&__act);
                    }
                })) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let __made = Node::element(part.tag, __attrs, __kids);
            match __mine {
                ::core::option::Option::Some(__mine) => $crate::__pk_merge!(__made, __mine),
                ::core::option::Option::None => __made,
            }
        }
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __run: ::std::rc::Rc<dyn ::core::ops::Fn(&$crate::kit::tick::Act)> = ::std::rc::Rc::new($run);
        Node::from($parts.into_iter().map(|__part| __node(__part, &__run, &mut __own)).collect::<::std::vec::Vec<Node>>())
    }};
}
