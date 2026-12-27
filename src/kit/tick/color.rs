pub mod math;

use super::css::Wants;
use super::{button, color_css, message, part, samples, sign, spinner, Act, Ask, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::kit::{cx, Swatch};
use crate::look::hash;
use crate::{icons, Num, Strs, Visual};
use math::{parse, short, Blend, Rgba, Tone, FORMATS, KINDS};

const PALETTES: [(&str, &str); 6] = [
    ("basic", "ef4444 f97316 f59e0b eab308 84cc16 22c55e 10b981 14b8a6 06b6d4 0ea5e9 3b82f6 6366f1 8b5cf6 a855f7 ec4899 0c0a09 78716c ffffff"),
    ("pastel", "fecaca fed7aa fde68a fef08a d9f99d bbf7d0 a7f3d0 99f6e4 a5f3fc bae6fd bfdbfe c7d2fe ddd6fe e9d5ff f5d0fe fbcfe8 fecdd3 e7e5e4"),
    ("vivid", "ff0040 ff4d00 ff9500 ffd500 b6ff00 3dff00 00ff85 00ffd5 00d5ff 0095ff 0040ff 4d00ff 8c00ff c800ff ff00e1 ff0099 111111 ffffff"),
    ("earth", "7c2d12 9a3412 b45309 a16207 713f12 57534e 78350f 92400e 854d0e 3f6212 365314 14532d 134e4a 44403c 8b5e3c c19a6b d6c3a5 efe6d8"),
    ("gray", "ffffff fafaf9 f5f5f4 e7e5e4 d6d3d1 c4c0bc a8a29e 8f8983 78716c 68625c 57534e 4b4743 44403c 363230 292524 1c1917 0c0a09 000000"),
    ("skin", "fbe5d6 f7d7c4 f1c9a5 e8b98f dda77b d29a6a c68863 b97a55 a86b46 96603d 855434 73472c 603a24 4f2f1e 402619 331e15 271711 1b100c"),
];
const WIDE: [f64; 5] = [208.0, 224.0, 256.0, 288.0, 320.0];
const RIM: f64 = 24.0;
const COLUMNS: usize = 12;
const ROWS: usize = 9;
const SKINS: [&str; 5] = ["glow", "neon", "aurora", "clay", "raised"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Plane,
    Ring,
    Wheel,
    Grid,
    Bar,
    Stop(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rail {
    Hue,
    Clear,
    Light,
    Channel(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Open,
    Hold(Spot),
    Move,
    Drop,
    Key(Spot),
    Rail(Rail),
    Settle,
    Text,
    Typed,
    Format(usize),
    Group(usize),
    Pick(String),
    Turn(bool),
    Old,
    Copy(String),
    Calm(u32),
    Note(u32),
    Dropper,
    Dropped,
    Random,
    Clear,
    Save(String),
    Apply,
    Cancel,
    Kind(usize),
    Angle,
    Flip,
    Remove,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub tone: Tone,
    pub code: String,
    pub from: Option<String>,
    pub base: Option<String>,
    pub draft: Option<String>,
    pub past: Vec<String>,
    pub next: Vec<String>,
    pub recent: Vec<String>,
    pub saved: Option<Vec<String>>,
    pub format: usize,
    pub group: usize,
    pub hold: Option<Spot>,
    pub origin: (f64, f64),
    pub stop: usize,
    pub bad: bool,
    pub lost: bool,
    pub copied: Option<String>,
    pub turns: u32,
}

pub struct Kit {
    p: Swatch<()>,
    uid: String,
    id: String,
    groups: Vec<(String, Vec<(String, Rgba)>)>,
}

struct Channel {
    name: &'static str,
    max: f64,
    step: f64,
    now: f64,
}

fn named(text: &str) -> Option<(String, Rgba)> {
    if let Some(color) = parse(text) {
        return Some((String::new(), color));
    }
    let (name, code) = text.trim().rsplit_once(' ')?;
    Some((name.trim().into(), parse(code)?))
}

fn title(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().to_string() + letters.as_str()).unwrap_or_default()
}

fn listed(strs: &Option<Strs>) -> impl Iterator<Item = &String> {
    strs.iter().flat_map(Strs::iter)
}

fn chip(color: Rgba) -> String {
    format!("<svg viewBox=\"0 0 1 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path fill=\"{}\" d=\"M0 0h1v1H0z\"/></svg>", color.hex())
}

fn tile(column: usize, row: usize) -> Rgba {
    if row == 0 {
        let light = 1.0 - column as f64 / (COLUMNS - 1) as f64;
        return Rgba::new(light, light, light);
    }
    Rgba::from_hsl(column as f64 * 360.0 / COLUMNS as f64, 0.86, 0.92 - row as f64 * 0.095)
}

fn tile_near(color: Rgba) -> (usize, usize) {
    let far = |(column, row): &(usize, usize)| {
        let (one, two) = (color.oklab(), tile(*column, *row).oklab());
        (one.0 - two.0).powi(2) + (one.1 - two.1).powi(2) + (one.2 - two.2).powi(2)
    };
    (0..COLUMNS * ROWS).map(|at| (at % COLUMNS, at / COLUMNS)).min_by(|one, two| far(one).total_cmp(&far(two))).unwrap_or_default()
}

fn channels(format: &str, tone: Tone) -> Vec<Channel> {
    let color = tone.rgba();
    let row = |name, max, step, now| Channel { name, max, step, now };
    match format {
        "hsl" => {
            let (h, s, l) = color.hsl();
            vec![row("Hue", 360.0, 1.0, if s == 0.0 { tone.h } else { h }), row("Saturation", 100.0, 1.0, s * 100.0), row("Lightness", 100.0, 1.0, l * 100.0)]
        }
        "hsb" => vec![row("Hue", 360.0, 1.0, tone.h), row("Saturation", 100.0, 1.0, tone.s * 100.0), row("Brightness", 100.0, 1.0, tone.v * 100.0)],
        "oklch" => {
            let (l, c, h) = color.oklch();
            vec![row("Lightness", 1.0, 0.005, l), row("Chroma", 0.37, 0.005, c), row("Hue", 360.0, 1.0, h)]
        }
        "cmyk" => ["Cyan", "Magenta", "Yellow", "Black"].into_iter().zip(color.cmyk()).map(|(name, now)| row(name, 100.0, 1.0, now * 100.0)).collect(),
        _ => vec![row("Red", 255.0, 1.0, color.r * 255.0), row("Green", 255.0, 1.0, color.g * 255.0), row("Blue", 255.0, 1.0, color.b * 255.0)],
    }
}

fn channel_set(format: &str, tone: Tone, at: usize, to: f64) -> Tone {
    let mut now: Vec<f64> = channels(format, tone).into_iter().map(|channel| channel.now).collect();
    if let Some(one) = now.get_mut(at) {
        *one = to;
    }
    let part = |at: usize| now[at] / 100.0;
    let made = match format {
        "hsb" => return Tone { h: now[0], s: part(1), v: part(2), a: tone.a },
        "hsl" => Tone { h: now[0], ..Rgba::from_hsl(now[0], part(1), part(2)).tone() },
        "oklch" => Rgba::from_oklch(now[0], now[1], now[2]).tone(),
        "cmyk" => Rgba::from_cmyk([part(0), part(1), part(2), part(3)]).tone(),
        _ => Rgba::new(now[0] / 255.0, now[1] / 255.0, now[2] / 255.0).tone(),
    };
    Tone { h: if made.s == 0.0 && format != "hsl" { tone.h } else { made.h }, a: tone.a, ..made }
}

pub fn first<N>(p: &Swatch<N>) -> String {
    if let Some(value) = &p.value {
        if p.look.has("gradient") && Blend::parse(value).is_some() || p.look.has("clear") && value.trim().is_empty() {
            return value.trim().into();
        }
    }
    let kept = p.value.as_deref().and_then(parse).or_else(|| listed(&p.presets).find_map(|one| named(one)).map(|(_, color)| color));
    let grouped = || listed(&p.groups).find_map(|group| group.rsplit(':').next()?.split_whitespace().find_map(parse));
    let color = kept.or_else(grouped).or_else(|| Rgba::from_hex("ef4444").filter(|_| p.presets.is_none())).unwrap_or(Rgba::new(249.0 / 255.0, 115.0 / 255.0, 22.0 / 255.0));
    if p.look.has("gradient") {
        return Blend::around(color).write("hex");
    }
    if p.value.is_none() && p.look.has("clear") {
        return String::new();
    }
    (if p.look.has("alpha") { color } else { color.solid() }).write(store(p.store.as_deref()))
}

fn store(name: Option<&str>) -> &'static str {
    FORMATS[..4].iter().find(|known| name == Some(known)).copied().unwrap_or("hex")
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Swatch { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl Kit {
    pub fn new<N>(mut p: Swatch<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = bare!(p: label value presets hint name swatch_class preset_class hex_class label_class panel_class shape trigger format formats store
            groups palettes saved columns width height contrast ratio empty remember error good warn lock loading change done kept);
        let mut groups: Vec<(String, Vec<(String, Rgba)>)> = Vec::new();
        if p.presets.is_some() {
            groups.push(("Colors".into(), listed(&p.presets).filter_map(|one| named(one)).collect()));
        }
        for group in listed(&p.groups) {
            let (name, codes) = group.split_once(':').unwrap_or(("Colors", group));
            groups.push((name.trim().into(), codes.split_whitespace().filter_map(parse).map(|color| (String::new(), color)).collect()));
        }
        let basic = groups.is_empty() && p.palettes.is_none();
        let wanted: Vec<&str> = if basic { vec!["basic"] } else { listed(&p.palettes).map(String::as_str).collect() };
        for name in wanted {
            if let Some((_, codes)) = PALETTES.iter().find(|(known, _)| *known == name) {
                groups.push((title(name), codes.split(' ').filter_map(Rgba::from_hex).map(|color| (String::new(), color)).collect()));
            }
        }
        groups.retain(|(_, colors)| !colors.is_empty());
        let id = p.look.id_with("swatch", uid);
        (Kit { p, uid: uid.into(), id, groups }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn busy(&self) -> bool {
        self.has("loading") || self.p.loading == Some(true)
    }

    fn frozen(&self) -> bool {
        self.has("disabled") || self.has("readonly") || self.p.lock.is_some() || self.busy()
    }

    fn shape(&self) -> &'static str {
        ["wheel", "ring", "grid", "sliders", "none"].into_iter().find(|name| self.p.shape.as_deref() == Some(name)).unwrap_or("area")
    }

    fn trigger(&self) -> &'static str {
        ["dot", "bar", "field"].into_iter().find(|name| self.p.trigger.as_deref() == Some(name)).unwrap_or("button")
    }

    fn wide(&self) -> f64 {
        self.p.width.map_or(self.p.look.pick(WIDE), Num::get).clamp(160.0, 900.0).round()
    }

    fn high(&self) -> f64 {
        let usual = self.wide() * if self.shape() == "grid" { 0.72 } else { 0.62 };
        self.p.height.map_or(usual, Num::get).clamp(80.0, 900.0).round()
    }

    fn inner(&self) -> f64 {
        ((self.wide() / 2.0 - RIM - 7.0) * std::f64::consts::SQRT_2).floor()
    }

    fn field_size(&self) -> (f64, f64) {
        match self.shape() {
            "ring" => (self.inner(), self.inner()),
            "wheel" => (self.wide(), self.wide()),
            _ => (self.wide(), self.high()),
        }
    }

    fn formats(&self) -> Vec<&'static str> {
        let asked: Vec<&'static str> = listed(&self.p.formats).filter_map(|name| FORMATS.into_iter().find(|known| known == name)).collect();
        let mut all = if asked.is_empty() { FORMATS[..4].to_vec() } else { asked };
        if let Some(first) = FORMATS.into_iter().find(|known| self.p.format.as_deref() == Some(known)) {
            all.retain(|name| *name != first);
            all.insert(0, first);
        }
        all
    }

    fn format(&self, mind: &Mind) -> &'static str {
        let all = self.formats();
        all[mind.color.format.min(all.len() - 1)]
    }

    fn held(&self, mind: &Mind, value: &str) -> String {
        mind.color.draft.clone().filter(|_| self.has("confirm")).unwrap_or_else(|| value.into())
    }

    fn blend(&self, text: &str) -> Blend {
        Blend::parse(text).unwrap_or_else(|| Blend::around(parse(text).unwrap_or(Rgba::new(0.976, 0.451, 0.086))))
    }

    fn color(&self, mind: &Mind, text: &str) -> Option<Rgba> {
        let color = if self.has("gradient") {
            let blend = self.blend(text);
            Some(blend.stops[mind.color.stop.min(blend.stops.len() - 1)].0)
        } else {
            parse(text)
        };
        color.map(|color| if self.has("alpha") { color } else { color.solid() })
    }

    fn tone(&self, mind: &Mind, text: &str) -> Tone {
        let Some(color) = self.color(mind, text) else {
            return Tone { a: 1.0, ..Tone::default() };
        };
        let kept = mind.color.tone;
        if mind.color.code == color.hex() {
            return kept;
        }
        let tone = color.tone();
        if tone.s == 0.0 { Tone { h: kept.h, ..tone } } else { tone }
    }

    fn write(&self, mind: &Mind, text: &str, color: Rgba) -> String {
        let kind = store(self.p.store.as_deref());
        if !self.has("gradient") {
            return color.write(kind);
        }
        let mut blend = self.blend(text);
        let at = mind.color.stop.min(blend.stops.len() - 1);
        blend.stops[at].0 = color;
        blend.write(kind)
    }

    fn put(&self, mind: &mut Mind, deeds: &mut Deeds<String>, was: &str, new: String) {
        mind.live = true;
        mind.color.bad = false;
        if new == was {
            return;
        }
        let mood = &mut mind.color;
        mood.from.get_or_insert_with(|| was.into());
        mood.base.get_or_insert_with(|| was.into());
        if self.has("confirm") {
            mood.draft = Some(new);
            return;
        }
        self.tell(deeds, false, &new);
        deeds.value = Some(new);
    }

    fn tell(&self, deeds: &mut Deeds<String>, done: bool, new: &str) {
        if let Some(tell) = if done { &self.p.done } else { &self.p.change }.clone() {
            let new = new.to_string();
            deeds.call(move || tell(new));
        }
    }

    fn paint(&self, mind: &mut Mind, deeds: &mut Deeds<String>, was: &str, tone: Tone) {
        let tone = if self.has("alpha") { tone } else { Tone { a: 1.0, ..tone } };
        let new = self.write(mind, was, tone.rgba());
        mind.color.code = self.color(mind, &new).map(Rgba::hex).unwrap_or_default();
        mind.color.tone = tone;
        self.put(mind, deeds, was, new);
    }

    fn settle(&self, mind: &mut Mind, deeds: &mut Deeds<String>, was: &str) {
        let now = deeds.value.clone().unwrap_or_else(|| self.held(mind, was));
        let mood = &mut mind.color;
        let Some(base) = mood.base.take().filter(|base| *base != now) else {
            return;
        };
        mood.past.push(base);
        if mood.past.len() > 60 {
            mood.past.remove(0);
        }
        mood.next.clear();
        self.finish(mind, deeds, &now);
    }

    fn finish(&self, mind: &mut Mind, deeds: &mut Deeds<String>, now: &str) {
        if !self.has("confirm") {
            self.tell(deeds, true, now);
        }
        deeds.tone = Some(620.0);
        if self.has("recent") {
            mind.color.turns = mind.color.turns.wrapping_add(1);
            deeds.later.push((700, Act::Color(Deed::Note(mind.color.turns))));
        }
    }

    fn pick(&self, mind: &mut Mind, deeds: &mut Deeds<String>, was: &str, color: Rgba) {
        let tone = color.tone();
        let kept = self.tone(mind, was);
        self.paint(mind, deeds, was, if tone.s == 0.0 { Tone { h: kept.h, ..tone } } else { tone });
        self.settle(mind, deeds, was);
    }

    fn place(&self, mind: &mut Mind, deeds: &mut Deeds<String>, was: &str, spot: Spot, (x, y): (f64, f64)) {
        let tone = self.tone(mind, was);
        let (wide, high) = self.field_size();
        let part = |at: f64, of: f64| (at / of).clamp(0.0, 1.0);
        let around = |of: f64| {
            let (x, y) = (x - of / 2.0, y - of / 2.0);
            (x.atan2(-y).to_degrees().rem_euclid(360.0), x.hypot(y) / (of / 2.0))
        };
        match spot {
            Spot::Plane => self.paint(mind, deeds, was, Tone { s: part(x, wide), v: 1.0 - part(y, high), ..tone }),
            Spot::Ring => self.paint(mind, deeds, was, Tone { h: around(self.wide()).0, ..tone }),
            Spot::Wheel => {
                let (h, s) = around(wide);
                self.paint(mind, deeds, was, Tone { h, s: s.min(1.0), v: if tone.v == 0.0 { 1.0 } else { tone.v }, ..tone });
            }
            Spot::Grid => {
                let cell = |at: f64, of: f64, count: usize| ((part(at, of) * count as f64) as usize).min(count - 1);
                let color = tile(cell(x, wide, COLUMNS), cell(y, high, ROWS)).tone();
                self.paint(mind, deeds, was, Tone { h: if color.s == 0.0 { tone.h } else { color.h }, a: tone.a, ..color });
            }
            Spot::Bar | Spot::Stop(_) => {
                let mut blend = self.blend(was);
                let at = mind.color.stop.min(blend.stops.len() - 1);
                mind.color.stop = blend.shift(at, x / self.wide());
                self.put(mind, deeds, was, blend.write(store(self.p.store.as_deref())));
            }
        }
    }

    fn step(&self, mind: &mut Mind, deeds: &mut Deeds<String>, was: &str, spot: Spot, press: &Press) {
        let far = if press.shift { 10.0 } else { 1.0 };
        let (x, y) = match press.key.as_str() {
            "ArrowRight" => (far, 0.0),
            "ArrowLeft" => (-far, 0.0),
            "ArrowUp" => (0.0, far),
            "ArrowDown" => (0.0, -far),
            _ => return,
        };
        let tone = self.tone(mind, was);
        let near = |at: f64, by: f64| (at + by / 100.0).clamp(0.0, 1.0);
        let next = match spot {
            Spot::Ring => Tone { h: (tone.h + x + y).rem_euclid(360.0), ..tone },
            Spot::Wheel => Tone { h: (tone.h + x * 2.0).rem_euclid(360.0), s: near(tone.s, y), ..tone },
            Spot::Grid => {
                let (column, row) = tile_near(tone.rgba());
                let near = |at: usize, by: f64, count: usize| (at as f64 + by.clamp(-1.0, 1.0)).clamp(0.0, (count - 1) as f64) as usize;
                Tone { a: tone.a, ..tile(near(column, x, COLUMNS), near(row, -y, ROWS)).tone() }
            }
            _ => Tone { s: near(tone.s, x), v: near(tone.v, y), ..tone },
        };
        self.paint(mind, deeds, was, next);
    }

    fn saved(&self, mind: &Mind) -> Vec<String> {
        mind.color.saved.clone().unwrap_or_else(|| listed(&self.p.saved).filter_map(|one| parse(one)).map(Rgba::hex).collect())
    }

    fn against(&self) -> Option<Rgba> {
        self.p.contrast.as_deref().and_then(parse).map(Rgba::solid)
    }

    fn ratio(&self) -> f64 {
        self.p.ratio.map_or(4.5, Num::get).clamp(1.0, 21.0)
    }

    fn shown(&self, mind: &Mind, text: &str) -> String {
        if self.has("gradient") {
            let blend = self.blend(text);
            return if blend.kind == 1 { title(KINDS[1]) } else { format!("{} {}°", title(KINDS[blend.kind]), short(blend.angle, 0)) };
        }
        match self.color(mind, text) {
            None if self.has("clear") || self.p.empty.is_some() => self.p.empty.clone().unwrap_or_else(|| "No color".into()),
            found => self.code(mind, found.unwrap_or(Rgba::new(0.0, 0.0, 0.0))),
        }
    }

    fn called(&self, color: Rgba) -> String {
        let own = self.groups.iter().flat_map(|(_, colors)| colors).find(|(name, one)| !name.is_empty() && one.hex() == color.hex());
        own.map_or_else(|| color.name(), |(name, _)| name.clone())
    }

    fn code(&self, mind: &Mind, color: Rgba) -> String {
        match self.format(mind) {
            "hex" => color.hex().to_uppercase(),
            format => color.write(format),
        }
    }

    fn copies(&self, mind: &Mind, text: &str) -> String {
        let format = self.format(mind);
        if self.has("gradient") {
            return self.blend(text).write(store(Some(format)));
        }
        self.color(mind, text).map(|color| color.write(format)).unwrap_or_default()
    }

    fn copier<N>(&self, mind: &Mind, text: String, name: &str) -> Part<N> {
        let done = mind.color.copied.as_ref() == Some(&text);
        button("ot-co-tool", Act::Color(Deed::Copy(text)))
            .set("aria-label", if done { "Copied" } else { name })
            .when(done, "data-done", "true")
            .add(sign("ot-co-swap", if done { icons::check() } else { icons::copy() }).key(if done { "done" } else { "copy" }))
    }

    fn tool<N>(&self, deed: Deed, name: &str, icon: impl Into<Visual>, off: bool) -> Part<N> {
        button("ot-co-tool", Act::Color(deed)).set("aria-label", name).set("title", name).when(off, "disabled", "").add(sign("", icon))
    }

    fn net<N>(&self, mind: &Mind, spots: &[Spot]) -> Option<Part<N>> {
        mind.color.hold.filter(|hold| spots.contains(hold)).map(|_| part("span", "ot-co-net").key("net"))
    }

    fn spin_id(&self, spot: Spot) -> String {
        format!("{}-{}", self.id, if spot == Spot::Ring { "ring" } else { "spin" })
    }

    fn spin<N>(&self, spot: Spot, name: &str, now: f64, most: f64, text: String) -> Part<N> {
        part("input", "ot-co-spin")
            .set("id", self.spin_id(spot))
            .set("type", "text")
            .set("role", "spinbutton")
            .set("readonly", "")
            .set("inputmode", "none")
            .set("autocomplete", "off")
            .set("aria-label", name)
            .set("aria-valuemin", "0")
            .set("aria-valuemax", short(most, 0))
            .set("aria-valuenow", short(now, 0))
            .set("aria-valuetext", text)
            .set("value", "")
            .when(self.frozen(), "disabled", "")
            .when(spot != Spot::Ring, "autofocus", "")
            .on("keydown", Act::Color(Deed::Key(spot)))
            .on("keyup", Act::Color(Deed::Settle))
    }

    fn grips<N>(&self, held: Part<N>, spot: Spot) -> Part<N> {
        held.on("pointerdown", Act::Color(Deed::Hold(spot))).on("pointermove", Act::Color(Deed::Move)).on("pointerup", Act::Color(Deed::Drop)).on("pointercancel", Act::Color(Deed::Drop))
    }

    fn surface<N>(&self, mind: &Mind, tone: Tone) -> Option<Part<N>> {
        let round = |part: f64| format!("{}%", short(part * 100.0, 0));
        let spot = match self.shape() {
            "wheel" => Spot::Wheel,
            "grid" => Spot::Grid,
            "sliders" | "none" => return None,
            _ => Spot::Plane,
        };
        let says = match spot {
            Spot::Wheel => format!("Hue {} degrees, saturation {}", short(tone.h, 0), round(tone.s)),
            Spot::Grid => tone.rgba().name(),
            _ => format!("Saturation {}, brightness {}", round(tone.s), round(tone.v)),
        };
        let now = if spot == Spot::Wheel { tone.h } else { tone.s * 100.0 };
        let spin = self.spin(spot, if spot == Spot::Grid { "Color grid" } else { "Color field" }, now, if spot == Spot::Wheel { 360.0 } else { 100.0 }, says);
        let mut field = self.grips(part("div", "ot-co-field"), spot).set("data-spot", match spot {
            Spot::Wheel => "wheel",
            Spot::Grid => "grid",
            _ => "plane",
        });
        if spot == Spot::Grid {
            let cells: String = (0..COLUMNS * ROWS)
                .map(|at| format!("<path fill=\"{}\" d=\"M{} {}h1.02v1.02h-1.02z\"/>", tile(at % COLUMNS, at / COLUMNS).hex(), at % COLUMNS, at / COLUMNS))
                .collect();
            field = field.add(Kid::Draw(format!("<svg viewBox=\"0 0 {COLUMNS} {ROWS}\" preserveAspectRatio=\"none\" aria-hidden=\"true\">{cells}</svg>")));
        }
        field = field.add(spin).add(part("span", "ot-co-thumb").set("aria-hidden", "true")).all(self.net(mind, &[Spot::Plane, Spot::Wheel, Spot::Grid]));
        if self.shape() != "ring" {
            return Some(field);
        }
        let ring = self.grips(part("div", "ot-co-ring"), Spot::Ring)
            .add(self.spin(Spot::Ring, "Hue", tone.h, 360.0, format!("{} degrees", short(tone.h, 0))))
            .add(part("span", "ot-co-thumb").set("aria-hidden", "true"))
            .all(self.net(mind, &[Spot::Ring]));
        Some(part("div", "ot-co-hoop").add(ring).add(field))
    }

    fn rail<N>(&self, rail: Rail, name: &str, most: f64, step: f64, now: f64, says: String) -> Part<N> {
        let kind = match rail {
            Rail::Hue => "hue".into(),
            Rail::Clear => "clear".into(),
            Rail::Light => "light".into(),
            Rail::Channel(at) => format!("c{at}"),
        };
        part("input", "ot-co-rail")
            .set("type", "range")
            .set("min", "0")
            .set("max", short(most, 3))
            .set("step", short(step, 3))
            .set("value", short(now, 3))
            .set("data-rail", kind)
            .set("aria-label", name)
            .set("aria-valuetext", says)
            .when(self.frozen(), "disabled", "")
            .on("input", Act::Color(Deed::Rail(rail)))
            .on("change", Act::Color(Deed::Settle))
    }

    fn rails<N>(&self, tone: Tone) -> Vec<Part<N>> {
        let round = |part: f64| format!("{}%", short(part * 100.0, 0));
        let mut rails = Vec::new();
        match self.shape() {
            "area" => rails.push(self.rail(Rail::Hue, "Hue", 360.0, 1.0, tone.h, format!("{} degrees", short(tone.h, 0)))),
            "wheel" => rails.push(self.rail(Rail::Light, "Brightness", 100.0, 1.0, tone.v * 100.0, round(tone.v))),
            _ => {}
        }
        if self.has("alpha") {
            rails.push(self.rail(Rail::Clear, "Opacity", 100.0, 1.0, tone.a * 100.0, round(tone.a)));
        }
        rails
    }

    fn sliders<N>(&self, mind: &Mind, tone: Tone) -> Option<Part<N>> {
        (self.has("sliders") || self.shape() == "sliders").then(|| {
            let format = self.format(mind);
            part("div", "ot-co-rows").all(channels(format, tone).into_iter().enumerate().map(|(at, channel)| {
                let places = if channel.max <= 1.0 { 3 } else { 0 };
                let now = short(channel.now, places);
                part("div", "ot-co-row")
                    .key(format!("{format}-{at}"))
                    .add(part("span", "ot-co-dim").set("aria-hidden", "true").set("title", channel.name).say(&channel.name[..1]))
                    .add(self.rail(Rail::Channel(at), channel.name, channel.max, channel.step, channel.now, now.clone()))
                    .add(part("span", "ot-co-count").set("aria-hidden", "true").say(now))
            }))
        })
    }

    fn compare<N>(&self, mind: &Mind, held: &str) -> Part<N> {
        let from = mind.color.from.as_ref().filter(|from| *from != held);
        let same = from.is_none();
        button("ot-co-pair", Act::Color(Deed::Old))
            .set("aria-label", if same { "The color now" } else { "Go back to the color before" })
            .set("title", if same { "Now" } else { "Before and now" })
            .when(same || self.frozen(), "disabled", "")
            .add(part("span", "ot-co-was"))
            .add(part("span", "ot-co-is"))
    }

    fn typing<N>(&self, mind: &Mind, held: &str, id: String, class: String) -> Part<N> {
        let shown = self.color(mind, held).map(|color| self.code(mind, color)).unwrap_or_default();
        part("input", class)
            .set("id", id)
            .set("type", "text")
            .set("value", shown)
            .set("aria-label", "Color code")
            .set("placeholder", "#F97316")
            .set("spellcheck", "false")
            .set("autocomplete", "off")
            .set("autocapitalize", "off")
            .when(mind.color.bad, "aria-invalid", "true")
            .when(self.frozen(), "disabled", "")
            .on("input", Act::Color(Deed::Text))
            .on("change", Act::Color(Deed::Typed))
    }

    fn codes<N>(&self, mind: &Mind, held: &str) -> Vec<Part<N>> {
        let all = self.formats();
        let mut rows = Vec::new();
        if all.len() > 1 {
            rows.push(part("div", "ot-co-tabs").set("role", "group").set("aria-label", "Color format").all(all.iter().enumerate().map(|(at, name)| {
                button("ot-co-tab", Act::Color(Deed::Format(at))).set("aria-pressed", (mind.color.format.min(all.len() - 1) == at).to_string()).say(name.to_uppercase())
            })));
        }
        let mut line = part("div", "ot-co-line").add(self.typing(mind, held, format!("{}-hex", self.id), "ot-co-text".into()));
        if !self.has("nocopy") {
            line = line.add(self.copier(mind, self.copies(mind, held), "Copy the color"));
        }
        rows.push(line);
        if mind.color.bad {
            rows.push(part("p", "ot-co-bad").set("role", "alert").say("Type a color, like #f97316, rgb(249 115 22) or tomato"));
        }
        rows
    }

    fn chips<N>(&self, colors: impl IntoIterator<Item = (String, Rgba)>, now: Option<Rgba>, class: &str, focus: bool) -> Vec<Part<N>> {
        let colors: Vec<(String, Rgba)> = colors.into_iter().collect();
        let on = now.and_then(|now| colors.iter().position(|(_, color)| color.hex() == now.hex()));
        let lead = on.unwrap_or(0);
        colors
            .into_iter()
            .enumerate()
            .map(|(at, (name, color))| {
                let code = color.hex();
                let said = if name.is_empty() { code.to_uppercase() } else { format!("{name}, {}", code.to_uppercase()) };
                let mut chip = button(class, Act::Color(Deed::Pick(code)))
                    .set("title", said.clone())
                    .set("aria-label", said)
                    .set("aria-pressed", (on == Some(at)).to_string())
                    .when(self.frozen(), "disabled", "")
                    .when(focus && lead == at, "autofocus", "")
                    .when(color.dark(), "data-dark", "true")
                    .when(color.a < 1.0, "data-clear", "true")
                    .add(Kid::Draw(chip(color)));
                if self.has("closes") && !self.has("inline") {
                    chip = chip.set("popovertarget", self.pop()).set("popovertargetaction", "hide");
                }
                chip.add(sign("ot-co-tick", icons::check().stroke_width(3.0)))
            })
            .collect()
    }

    fn pop(&self) -> String {
        format!("{}-pop", self.id)
    }

    fn section<N>(&self, name: &str, tools: Vec<Part<N>>, body: Part<N>) -> Part<N> {
        part("div", "ot-co-part").add(part("div", "ot-co-title").add(part("span", "").say(name)).all(tools)).add(body)
    }

    fn row<N>(&self, name: &str) -> Part<N> {
        part("div", "ot-co-chips").set("role", "group").set("aria-label", name)
    }

    fn palettes<N>(&self, mind: &Mind, now: Option<Rgba>) -> Option<Part<N>> {
        let at = mind.color.group.min(self.groups.len().checked_sub(1)?);
        let (name, colors) = &self.groups[at];
        let tabs = (self.groups.len() > 1).then(|| {
            part("div", "ot-co-tabs").set("role", "group").set("aria-label", "Palettes").all(
                self.groups.iter().enumerate().map(|(one, (name, _))| button("ot-co-tab", Act::Color(Deed::Group(one))).set("aria-pressed", (one == at).to_string()).say(name.clone())),
            )
        });
        let chips = self.chips(colors.iter().cloned(), now, &self.p.preset_classes(), self.shape() == "none");
        Some(part("div", "ot-co-part").all(tabs).add(self.row(name).key(format!("group-{at}")).all(chips)))
    }

    fn keeps<N>(&self, mind: &Mind, now: Option<Rgba>) -> Vec<Part<N>> {
        let small = "ot-co-chip";
        let plain = |colors: Vec<String>| colors.into_iter().filter_map(|code| Some((String::new(), parse(&code)?))).collect::<Vec<_>>();
        let mut parts = Vec::new();
        if self.has("saves") || self.p.saved.is_some() {
            let saved = self.saved(mind);
            let code = now.map(Rgba::hex).unwrap_or_default();
            let kept = saved.contains(&code);
            let tool = button("ot-co-word", Act::Color(Deed::Save(code.clone()))).when(self.frozen() || code.is_empty(), "disabled", "").add(sign("", if kept { icons::minus() } else { icons::plus() })).say(if kept { "Remove" } else { "Save" });
            let body = if saved.is_empty() { part("p", "ot-co-dim").say("Save a color to find it here") } else { self.row("Saved colors").all(self.chips(plain(saved), now, small, false)) };
            parts.push(self.section("Saved", vec![tool], body));
        }
        if self.has("recent") && !mind.color.recent.is_empty() {
            parts.push(self.section("Recent", Vec::new(), self.row("Recent colors").all(self.chips(plain(mind.color.recent.clone()), now, small, false))));
        }
        parts
    }

    fn ideas<N>(&self, mind: &Mind, now: Rgba) -> Vec<Part<N>> {
        let mut parts = Vec::new();
        if self.has("shades") {
            let shades = now.shades();
            let css = shades.iter().map(|(step, color)| format!("--color-brand-{step}: {};", color.hex())).collect::<Vec<_>>().join("\n");
            let chips = self.chips(shades.into_iter().map(|(step, color)| (step.to_string(), color)), Some(now.solid()), "ot-co-step", false);
            parts.push(self.section("Shades", vec![self.copier(mind, css, "Copy all shades as CSS")], part("div", "ot-co-steps").set("role", "group").set("aria-label", "Shades").all(chips)));
        }
        if self.has("harmony") {
            let kin = [("Opposite", 180.0), ("Triad", 120.0), ("Triad", 240.0), ("Split", 150.0), ("Split", 210.0), ("Neighbor", 30.0), ("Neighbor", 330.0)];
            let chips = self.chips(kin.map(|(name, by)| (name.to_string(), now.solid().turned(by))), None, "ot-co-chip", false);
            parts.push(self.section("Goes well with", Vec::new(), self.row("Goes well with").all(chips)));
        }
        if let Some(other) = self.against() {
            let found = (now.contrast(other) * 100.0).floor() / 100.0;
            let badge = |name: &str, want: f64| part("span", "ot-co-badge").set("data-ok", (found >= want).to_string()).set("aria-label", format!("{name} {}", if found >= want { "passes" } else { "fails" })).set("role", "img").say(name);
            let mut line = part("div", "ot-co-line").add(part("span", "ot-co-sample").set("aria-hidden", "true").say("Aa")).add(part("strong", "").say(format!("{} : 1", short(found, 2)))).add(badge("AA", 4.5)).add(badge("AAA", 7.0));
            if found < self.ratio() {
                if let Some(better) = now.fixed(other, self.ratio()) {
                    line = line.add(button("ot-co-word ot-co-fix", Act::Color(Deed::Pick(better.hex()))).when(self.frozen(), "disabled", "").add(sign("", icons::wand_sparkles())).say("Fix"));
                }
            }
            parts.push(self.section("Easy to read", Vec::new(), line));
        }
        parts
    }

    fn mixer<N>(&self, mind: &Mind, held: &str) -> Option<Part<N>> {
        if !self.has("gradient") {
            return None;
        }
        let blend = self.blend(held);
        let at = mind.color.stop.min(blend.stops.len() - 1);
        let off = self.frozen();
        let stops = blend.stops.iter().enumerate().map(|(one, (_, place))| {
            part("button", "ot-co-stop")
                .set("type", "button")
                .set("data-at", one.to_string())
                .set("aria-pressed", (one == at).to_string())
                .set("aria-label", format!("Color {} at {}%", one + 1, short(place * 100.0, 0)))
                .when(off, "disabled", "")
                .on("pointerdown", Act::Color(Deed::Hold(Spot::Stop(one))))
                .on("keydown", Act::Color(Deed::Key(Spot::Stop(one))))
                .on("keyup", Act::Color(Deed::Settle))
        });
        let held_stops: Vec<Spot> = (0..blend.stops.len()).map(Spot::Stop).collect();
        let bar = self.grips(part("div", "ot-co-blend"), Spot::Bar).all(stops).all(self.net(mind, &held_stops));
        let kinds = part("div", "ot-co-tabs").set("role", "group").set("aria-label", "Gradient kind").all(
            KINDS.iter().enumerate().map(|(one, name)| button("ot-co-tab", Act::Color(Deed::Kind(one))).set("aria-pressed", (one == blend.kind).to_string()).when(off, "disabled", "").say(title(name))),
        );
        let mut line = part("div", "ot-co-line");
        if blend.kind != 1 {
            let angle = short(blend.angle, 0);
            let rail = part("input", "ot-co-rail").set("type", "range").set("min", "0").set("max", "360").set("step", "5").set("value", angle.clone()).set("data-rail", "angle").set("aria-label", "Angle").set("aria-valuetext", format!("{angle} degrees"));
            line = line.add(rail.when(off, "disabled", "").on("input", Act::Color(Deed::Angle)).on("change", Act::Color(Deed::Settle))).add(part("span", "ot-co-count").set("aria-hidden", "true").say(format!("{angle}°")));
        }
        line = line.add(self.tool(Deed::Flip, "Flip the gradient", icons::arrow_left_right(), off)).add(self.tool(Deed::Remove, "Remove this color", icons::trash(), off || blend.stops.len() < 3));
        Some(part("div", "ot-co-part").add(part("div", "ot-co-view").set("aria-hidden", "true")).add(bar).add(kinds).add(line))
    }

    fn panel<N>(&self, mind: &Mind, held: &str) -> Part<N> {
        let tone = self.tone(mind, held);
        let now = self.color(mind, held);
        let off = self.frozen();
        let mut body = part("div", "ot-co-body").all(self.mixer(mind, held)).all(self.surface(mind, tone));
        let rails = self.rails(tone);
        let drops = !self.has("nodropper") && !mind.color.lost;
        if drops || !rails.is_empty() {
            let dropper = drops.then(|| self.tool(Deed::Dropper, "Pick a color from the screen", icons::pipette(), off));
            body = body.add(part("div", "ot-co-line").all(dropper).add(part("div", "ot-co-rails").all(rails)).add(self.compare(mind, held)));
        }
        body = body.all(self.sliders(mind, tone));
        if mind.color.lost {
            body = body.add(part("p", "ot-co-dim").set("role", "status").say("This browser cannot pick from the screen"));
        }
        if !self.has("nocode") {
            body = body.all(self.codes(mind, held));
        }
        if self.has("named") {
            body = body.all(now.map(|color| {
                let name = self.called(color);
                part("p", "ot-co-called").key(name.clone()).say(name)
            }));
        }
        body = body.all(self.palettes(mind, now)).all(self.keeps(mind, now)).all(self.ideas(mind, now.unwrap_or(tone.rgba())));
        if self.has("native") {
            let native = part("input", "ot-co-native").set("type", "color").set("value", now.map_or("#000000".into(), |color| color.solid().hex())).set("aria-label", "System color picker").when(off, "disabled", "");
            body = body.add(part("label", "ot-co-more").add(sign("", icons::pipette())).add(part("span", "").say("More colors")).add(native.on("input", Act::Color(Deed::Text)).on("change", Act::Color(Deed::Settle))));
        }
        let mut foot = Vec::new();
        if self.has("undo") {
            foot.push(self.tool(Deed::Turn(true), "Undo", icons::undo_2(), off || mind.color.past.is_empty()));
            foot.push(self.tool(Deed::Turn(false), "Redo", icons::redo_2(), off || mind.color.next.is_empty()));
        }
        if self.has("random") {
            foot.push(self.tool(Deed::Random, "Surprise me", icons::shuffle(), off));
        }
        if self.has("clear") && !self.has("gradient") {
            foot.push(button("ot-co-word", Act::Color(Deed::Clear)).when(off || held.is_empty(), "disabled", "").say("Clear"));
        }
        if self.has("confirm") {
            let shuts = |part: Part<N>| if self.has("inline") { part } else { part.set("popovertarget", self.pop()).set("popovertargetaction", "hide") };
            foot.push(shuts(button("ot-co-word ot-co-end", Act::Color(Deed::Cancel)).say("Cancel")));
            foot.push(shuts(button("ot-co-word ot-co-go", Act::Color(Deed::Apply)).when(off, "disabled", "").say("Apply")));
        }
        if !foot.is_empty() {
            body = body.add(part("div", "ot-co-line ot-co-foot").all(foot));
        }
        body
    }

    fn opener<N>(&self, mind: &Mind, value: &str, told: bool) -> Part<N> {
        let p = &self.p;
        let label = p.label.clone().unwrap_or_else(|| "Color".into());
        let shown = self.shown(mind, value);
        let name = self.color(mind, value).filter(|_| self.has("named") && !self.has("gradient")).map(|color| self.called(color));
        let kind = self.trigger();
        let dot = part("span", cx(&["ot-co-dot", &p.swatch_classes()])).when(value.trim().is_empty(), "data-none", "true").set("aria-hidden", "true");
        let opens = |part: Part<N>| {
            part.set("type", "button")
                .set("popovertarget", self.pop())
                .set("aria-haspopup", "dialog")
                .set("aria-label", format!("{label}: {}{shown}", name.as_ref().map(|name| format!("{name}, ")).unwrap_or_default()))
                .when(self.has("disabled") || self.busy(), "disabled", "")
                .on("click", Act::Color(Deed::Open))
        };
        let tie = |part: Part<N>| part.when(told, "aria-describedby", &format!("{}-hint", self.id)).when(p.error.is_some(), "aria-invalid", "true");
        if kind == "field" {
            let mut input = tie(self.typing(mind, value, self.id.clone(), cx(&["ot-co-entry", &p.hex_classes()])).when(self.busy(), "aria-busy", "true"));
            input.main = true;
            return part("div", cx(&["ot-co-open", &p.trigger_classes()])).set("data-kind", kind).add(opens(part("button", "ot-co-peek")).add(dot)).add(input).all(self.busy().then(spinner));
        }
        let mut open = tie(opens(part("button", cx(&["ot-co-open", &p.trigger_classes()])).set("id", self.id.clone())).set("data-kind", kind));
        open.main = true;
        if kind != "bar" {
            open = open.add(dot);
        }
        if kind != "dot" {
            if let Some(name) = name {
                open = open.add(part("span", "ot-co-name").key(name.clone()).say(name));
            }
            if !self.has("nohex") {
                let class = if kind == "bar" { crate::tw(&p.hex_classes(), Some("text-inherit dark:text-inherit")) } else { p.hex_classes() };
                open = open.add(part("span", class).say(shown));
            }
            let side = if self.busy() { spinner() } else if p.lock.is_some() { sign("ot-co-arrow", icons::lock()) } else { sign("ot-co-arrow", icons::chevron_down()) };
            open = open.add(side);
        }
        open
    }

    fn fixed(&self) -> String {
        let most = self.groups.iter().map(|(_, colors)| colors.len()).max().unwrap_or(6);
        let columns = self.p.columns.map_or(most.clamp(6, 9), |count| count.get().clamp(1.0, 24.0) as usize);
        format!(
            ".ot-ck-{}{{--co-w:{}px;--co-tall:{}px;--co-in:{}px;--co-rim:{RIM}px;--co-cols:{columns}}}",
            self.uid,
            self.wide(),
            self.field_size().1,
            self.inner()
        )
    }

    fn moving(&self, mind: &Mind, value: &str, held: &str) -> String {
        let tone = self.tone(mind, held);
        let color = tone.rgba();
        let me = format!(".ot-ck-{}", self.uid);
        let image = |text: &str| {
            if self.has("gradient") {
                return self.blend(text).write("hex");
            }
            let hex = if text.trim().is_empty() { "#0000".into() } else { self.color(mind, text).unwrap_or(Rgba::new(0.0, 0.0, 0.0)).hex() };
            format!("linear-gradient({hex},{hex})")
        };
        let (wide, high) = self.field_size();
        let around = |of: f64, far: f64| (of / 2.0 + tone.h.to_radians().sin() * far, of / 2.0 - tone.h.to_radians().cos() * far);
        let (x, y) = match self.shape() {
            "wheel" => around(wide, tone.s * wide / 2.0),
            "grid" => {
                let (column, row) = tile_near(color);
                ((column as f64 + 0.5) * wide / COLUMNS as f64, (row as f64 + 0.5) * high / ROWS as f64)
            }
            _ => (tone.s * wide, (1.0 - tone.v) * high),
        };
        let (ring_x, ring_y) = around(self.wide(), (self.wide() - RIM) / 2.0);
        let shown = self.color(mind, value).unwrap_or(Rgba::new(1.0, 1.0, 1.0));
        let mut out = format!(
            "{me}{{--co-now:{};--co-is:{};--co-was:{};--co-solid:{};--co-pure:{};--co-full:{};--co-dim:{};--co-on:{};--co-x:{}px;--co-y:{}px;--co-rx:{}px;--co-ry:{}px}}",
            image(value),
            image(held),
            image(mind.color.from.as_deref().unwrap_or(held)),
            color.solid().hex(),
            Tone { s: 1.0, v: 1.0, a: 1.0, ..tone }.rgba().hex(),
            Tone { v: 1.0, a: 1.0, ..tone }.rgba().hex(),
            short((1.0 - tone.v) * 0.85, 3),
            if shown.dark() { "#fff" } else { "#1c1917" },
            short(x, 1),
            short(y, 1),
            short(ring_x, 1),
            short(ring_y, 1)
        );
        if let Some(other) = self.against() {
            out += &format!("{me}{{--co-against:{}}}", other.hex());
        }
        if self.has("sliders") || self.shape() == "sliders" {
            let format = self.format(mind);
            for (at, channel) in channels(format, tone).into_iter().enumerate() {
                let stops: Vec<String> = (0..=8).map(|step| channel_set(format, Tone { a: 1.0, ..tone }, at, channel.max * f64::from(step) / 8.0).rgba().hex()).collect();
                out += &format!("{me} [data-rail=c{at}]{{--co-rail:linear-gradient(90deg,{})}}", stops.join(","));
            }
        }
        if self.has("gradient") {
            let blend = self.blend(held);
            out += &format!("{me}{{--co-bar:{}}}", blend.bar());
            for (at, (color, place)) in blend.stops.iter().enumerate() {
                out += &format!("{me} [data-at=\"{at}\"]{{left:{}%;--co-stop:{}}}", short(place * 100.0, 0), color.hex());
            }
        }
        out
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::Color(deed) = act else {
            return deeds;
        };
        let was = self.held(mind, value);
        let free = matches!(deed, Deed::Open | Deed::Format(_) | Deed::Group(_) | Deed::Copy(_) | Deed::Calm(_) | Deed::Note(_));
        if self.frozen() && !free {
            return deeds;
        }
        match deed {
            Deed::Open => {
                mind.live = true;
                mind.color.draft = None;
                mind.color.base = None;
                mind.color.bad = false;
                mind.color.from = Some(value.clone());
            }
            Deed::Hold(spot) if press.button == 0 => {
                mind.live = true;
                mind.color.origin = (press.page.0 - press.offset.0, press.page.1 - press.offset.1);
                match *spot {
                    Spot::Bar => {
                        let mut blend = self.blend(&was);
                        let at = blend.add(press.offset.0 / self.wide());
                        mind.color.stop = at;
                        mind.color.hold = Some(Spot::Stop(at));
                        self.put(mind, &mut deeds, &was, blend.write(store(self.p.store.as_deref())));
                    }
                    Spot::Stop(at) => {
                        let place = self.blend(&was).stops.get(at).map_or(0.0, |(_, place)| *place);
                        mind.color.origin.0 = press.page.0 - place * self.wide();
                        mind.color.stop = at;
                        mind.color.hold = Some(*spot);
                    }
                    _ => {
                        mind.color.hold = Some(*spot);
                        deeds.focus = Some(self.spin_id(*spot));
                        self.place(mind, &mut deeds, &was, *spot, press.offset);
                    }
                }
            }
            Deed::Move => {
                if let Some(spot) = mind.color.hold {
                    if press.buttons & 1 == 0 {
                        mind.color.hold = None;
                        self.settle(mind, &mut deeds, &was);
                    } else {
                        let (x, y) = mind.color.origin;
                        self.place(mind, &mut deeds, &was, spot, (press.page.0 - x, press.page.1 - y));
                    }
                }
            }
            Deed::Drop => {
                mind.color.hold = None;
                self.settle(mind, &mut deeds, &was);
            }
            Deed::Key(Spot::Stop(at)) => {
                let mut blend = self.blend(&was);
                let far = if press.shift { 0.1 } else { 0.01 };
                let by = match press.key.as_str() {
                    "ArrowRight" | "ArrowUp" => far,
                    "ArrowLeft" | "ArrowDown" => -far,
                    "Enter" | " " => {
                        mind.color.stop = *at;
                        return deeds;
                    }
                    "Delete" | "Backspace" => {
                        mind.color.stop = *at;
                        return self.act(mind, value, &Act::Color(Deed::Remove), press);
                    }
                    _ => return deeds,
                };
                let Some(place) = blend.stops.get(*at).map(|(_, place)| *place) else {
                    return deeds;
                };
                let low = at.checked_sub(1).map_or(0.0, |before| blend.stops[before].1);
                let high = blend.stops.get(at + 1).map_or(1.0, |(_, after)| *after);
                mind.color.stop = blend.shift(*at, (place + by).clamp(low, high));
                self.put(mind, &mut deeds, &was, blend.write(store(self.p.store.as_deref())));
            }
            Deed::Key(spot) => self.step(mind, &mut deeds, &was, *spot, press),
            Deed::Rail(rail) => {
                if let Ok(to) = press.value.trim().parse::<f64>() {
                    let tone = self.tone(mind, &was);
                    let next = match rail {
                        Rail::Hue => Tone { h: to, ..tone },
                        Rail::Clear => Tone { a: to / 100.0, ..tone },
                        Rail::Light => Tone { v: to / 100.0, ..tone },
                        Rail::Channel(at) => channel_set(self.format(mind), tone, *at, to),
                    };
                    self.paint(mind, &mut deeds, &was, next);
                }
            }
            Deed::Settle => self.settle(mind, &mut deeds, &was),
            Deed::Text => {
                let text = press.value.trim();
                let whole = text.ends_with(')') || (text.starts_with('#') && matches!(text.len(), 7 | 9)) || (text.len() == 6 && Rgba::from_hex(text).is_some());
                if let Some(color) = parse(text).filter(|_| whole) {
                    self.paint(mind, &mut deeds, &was, color.tone());
                }
            }
            Deed::Typed => match parse(&press.value) {
                Some(color) => {
                    self.paint(mind, &mut deeds, &was, color.tone());
                    self.settle(mind, &mut deeds, &was);
                }
                None if press.value.trim().is_empty() && self.has("clear") => {
                    self.put(mind, &mut deeds, &was, String::new());
                    self.settle(mind, &mut deeds, &was);
                }
                None => {
                    mind.live = true;
                    mind.color.bad = !press.value.trim().is_empty();
                }
            },
            Deed::Format(at) => mind.color.format = *at,
            Deed::Group(at) => mind.color.group = *at,
            Deed::Pick(code) => {
                if let Some(color) = parse(code) {
                    self.pick(mind, &mut deeds, &was, color);
                }
            }
            Deed::Turn(back) => {
                let mood = &mut mind.color;
                let (from, to) = if *back { (&mut mood.past, &mut mood.next) } else { (&mut mood.next, &mut mood.past) };
                if let Some(old) = from.pop() {
                    to.push(was.clone());
                    self.put(mind, &mut deeds, &was, old.clone());
                    mind.color.base = None;
                    self.finish(mind, &mut deeds, &old);
                }
            }
            Deed::Old => {
                if let Some(from) = mind.color.from.clone() {
                    self.put(mind, &mut deeds, &was, from);
                    self.settle(mind, &mut deeds, &was);
                }
            }
            Deed::Copy(text) => {
                mind.color.copied = Some(text.clone());
                deeds.ask = Some(Ask::Copy(text.clone()));
                deeds.later.push((1500, Act::Color(Deed::Calm(mind.renew()))));
            }
            Deed::Calm(stamp) if *stamp == mind.stamp => mind.color.copied = None,
            Deed::Note(turn) if *turn == mind.color.turns => {
                if let Some(code) = self.color(mind, value).map(Rgba::hex) {
                    let recent = &mut mind.color.recent;
                    recent.retain(|one| *one != code);
                    recent.insert(0, code);
                    recent.truncate(9);
                }
            }
            Deed::Dropper => deeds.ask = Some(Ask::Dropper),
            Deed::Dropped if press.checked => {
                if let Some(color) = parse(&press.value) {
                    self.pick(mind, &mut deeds, &was, color);
                }
            }
            Deed::Dropped => mind.color.lost = press.value.contains("not supported"),
            Deed::Random => {
                let seed = hash(&format!("{was}{}{}", mind.color.past.len(), self.uid));
                let part = |shift: u32| f64::from((seed >> shift) & 0xff) / 255.0;
                let tone = Tone { h: (self.tone(mind, &was).h + 60.0 + part(0) * 240.0).rem_euclid(360.0).round(), s: 0.5 + part(8) * 0.45, v: 0.7 + part(16) * 0.28, a: 1.0 };
                self.pick(mind, &mut deeds, &was, tone.rgba());
            }
            Deed::Clear => {
                self.put(mind, &mut deeds, &was, String::new());
                self.settle(mind, &mut deeds, &was);
            }
            Deed::Save(code) => {
                let mut saved = self.saved(mind);
                match saved.iter().position(|one| one == code) {
                    Some(at) => drop(saved.remove(at)),
                    None => saved.push(code.clone()),
                }
                mind.live = true;
                mind.color.saved = Some(saved.clone());
                if let Some(tell) = self.p.kept.clone() {
                    deeds.call(move || tell(saved));
                }
            }
            Deed::Apply => {
                if let Some(new) = mind.color.draft.take() {
                    self.tell(&mut deeds, false, &new);
                    self.tell(&mut deeds, true, &new);
                    mind.color.from = Some(new.clone());
                    deeds.value = Some(new);
                }
            }
            Deed::Cancel => {
                mind.color.draft = None;
                mind.color.base = None;
            }
            Deed::Kind(_) | Deed::Angle | Deed::Flip | Deed::Remove => {
                let mut blend = self.blend(&was);
                match deed {
                    Deed::Kind(kind) => blend.kind = *kind,
                    Deed::Angle => blend.angle = press.value.trim().parse::<f64>().unwrap_or(blend.angle).rem_euclid(360.0),
                    Deed::Flip => {
                        blend.flip();
                        mind.color.stop = blend.stops.len() - 1 - mind.color.stop.min(blend.stops.len() - 1);
                    }
                    _ if blend.stops.len() > 2 => {
                        let at = mind.color.stop.min(blend.stops.len() - 1);
                        blend.stops.remove(at);
                        mind.color.stop = at.saturating_sub(1);
                    }
                    _ => {}
                }
                self.put(mind, &mut deeds, &was, blend.write(store(self.p.store.as_deref())));
                if *deed != Deed::Angle {
                    self.settle(mind, &mut deeds, &was);
                }
            }
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let held = self.held(mind, value);
        let face = Face { look: &p.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let words: Vec<&'static str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        let said = [("bad", &p.error), ("good", &p.good), ("warn", &p.warn), ("lock", &p.lock)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)));
        let told = said.is_some() || p.hint.is_some();
        let label = p.label.clone();
        let inline = self.has("inline");
        let mut root = face
            .root(&self.uid, "ot-co", mind)
            .set("data-shape", self.shape())
            .when(mind.color.hold.is_some(), "data-hold", "true")
            .when(self.frozen(), "data-off", "true");
        let star = self.has("required").then(|| part("span", "ot-co-star").set("aria-hidden", "true").say("*"));
        let words_of = |tag| label.clone().map(|text| part(tag, p.label_classes()).say(text));
        let body = self.panel(mind, &held);
        if inline {
            root = root.all(words_of("span").map(|label| label.all(star))).add(
                part("div", crate::tw("ot-co-card", p.panel_class.as_deref())).set("role", "group").set("aria-label", label.clone().unwrap_or_else(|| "Pick a color".into())).when(told, "aria-describedby", &format!("{}-hint", self.id)).add(body),
            );
        } else {
            let panel = part("div", p.panel_classes()).set("id", self.pop()).set("popover", "auto").set("role", "dialog").set("aria-label", label.clone().unwrap_or_else(|| "Pick a color".into()));
            root = root.all(words_of("label").map(|label| label.set("for", self.id.clone()).all(star))).add(self.opener(mind, value, told)).add(panel.add(body));
        }
        if let Some(name) = &p.name {
            let field = part("input", if self.has("required") { "ot-co-must" } else { "" }).set("name", name.clone()).set("value", value.clone());
            root = root.add(if self.has("required") { field.set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true") } else { field.set("type", "hidden") });
        }
        root = match (said, &p.hint) {
            (Some((tone, text)), _) => root.add(message(&self.id, tone, &text)),
            (None, Some(hint)) => root.add(message(&self.id, "hint", hint)),
            _ => root,
        };
        root = root.all(slots.kids.into_iter().map(Kid::Own));
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.shape = color_css::sheet(&words, self.has("gradient"));
        root.add(samples()).add(face.style(&wants, &self.fixed())).add(part("style", "").add(Kid::Text(self.moving(mind, value, &held))))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &String) -> String {
        format!("{value}\n{}\n{}", self.saved(mind).join(" "), mind.color.recent.join(" "))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        let mut lines = text.split('\n');
        let value = lines.next().unwrap_or("").to_string();
        let mut list = || lines.next().unwrap_or("").split(' ').filter(|code| Rgba::from_hex(code).is_some()).map(String::from).collect::<Vec<_>>();
        mind.color.saved = Some(list());
        mind.color.recent = list();
        value
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
