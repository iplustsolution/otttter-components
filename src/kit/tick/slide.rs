use std::rc::Rc;

pub mod span;

use crate::kit::form::Visuals;
use crate::kit::many_css::{hex, hue};
use crate::kit::numeric::money;
use super::css::Wants;
use super::{button, message, part, samples, sign, slide_css, undo_button, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::{icons, Color, Num, Nums, Strs, Visual};

pub type Told = Rc<dyn Fn(f64)>;
pub type Show = Rc<dyn Fn(f64) -> String>;

pub fn told(tell: impl Fn(f64) + 'static) -> Told {
    Rc::new(tell)
}

pub fn shows<S: Into<String>>(show: impl Fn(f64) -> S + 'static) -> Show {
    Rc::new(move |value| show(value).into())
}

props! {
    Slider [
        "marks", "disabled", "novalue",
        "vertical", "reverse", "bubble", "pinned", "buttons", "field", "snap", "ends", "full",
        "readonly", "lock", "loading", "undo", "play", "repeat", "haptic", "sound",
        "glow", "neon", "aurora", "clay", "raised",
    ] {
        label: String,
        hint: String,
        min: Num,
        max: Num,
        step: Num,
        value: Num,
        suffix: String,
        name: String,
        disabled: bool,
        input_class: String,
        label_class: String,
        value_class: String,
        hint_class: String,
        shape: String,
        motion: String,
        prefix: String,
        kind: String,
        places: Num,
        show: Show,
        from: Num,
        stops: Nums,
        curve: String,
        names: Strs,
        at: Nums,
        zones: Nums,
        tones: Strs,
        says: Strs,
        faces: Visuals,
        icon: Visual,
        low_icon: Visual,
        high_icon: Visual,
        track: Strs,
        reset: Num,
        buffer: Num,
        compare: Num,
        compare_text: String,
        limit: Num,
        limit_text: String,
        chart: Nums,
        play: Num,
        keys: Strs,
        remember: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        loading: bool,
        change: Told,
        done: Told,
    }
}

const SHAPES: [&str; 9] = ["bar", "line", "wave", "blocks", "wedge", "ruler", "pill", "arc", "dial"];
const MOVES: [&str; 4] = ["bounce", "slow", "snappy", "none"];
const FINE: f64 = 1000.0;
const DIALS: [f64; 5] = [104.0, 128.0, 160.0, 200.0, 240.0];
const ARCS: [f64; 5] = [144.0, 176.0, 224.0, 272.0, 304.0];

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Slider { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

pub struct Kit {
    p: Slider<()>,
    id: String,
    uid: String,
    low: f64,
    high: f64,
    step: f64,
    stops: Vec<f64>,
}

pub fn plain(value: f64) -> String {
    let near = (value * 1e6).round() / 1e6;
    (if near == 0.0 { 0.0 } else { near }).to_string()
}

pub fn read<T: ToString>(value: &T) -> f64 {
    value.to_string().trim().parse::<f64>().ok().filter(|value| value.is_finite()).unwrap_or(0.0)
}

pub fn write<T: std::str::FromStr>(value: f64) -> Option<T> {
    plain(value).parse().or_else(|_| plain(value.round()).parse()).ok()
}

pub fn first<N>(p: &Slider<N>) -> f64 {
    let usual = || p.reset.or(p.from).map(Num::get);
    match (&p.stops, p.value.map(Num::get).or_else(usual)) {
        (_, Some(value)) => value,
        (Some(stops), None) => stops.iter().next().copied().unwrap_or(0.0),
        _ => p.start(),
    }
}

fn dots(step: f64) -> usize {
    plain(step).split('.').nth(1).map_or(0, |part| part.len().min(6))
}

pub(super) fn commas(value: f64, places: usize) -> String {
    let text = format!("{:.places$}", value.abs());
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    for (at, digit) in whole.chars().enumerate() {
        if at > 0 && (whole.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if !part.is_empty() {
        out.push('.');
        out.push_str(part);
    }
    out
}

fn short(value: f64, marks: &[(f64, &str)]) -> String {
    let (size, mark) = marks.iter().find(|(size, _)| value.abs() >= *size).copied().unwrap_or((1.0, ""));
    format!("{}{mark}", plain((value / size * 10.0).round() / 10.0))
}

pub(super) fn paint(color: &str) -> String {
    match Color::parse(color) {
        Some(color) => hex(hue(color)).to_string(),
        None => color.chars().filter(|c| c.is_ascii_alphanumeric() || "#(),.% /-".contains(*c)).collect(),
    }
}

impl Kit {
    pub fn new<N>(mut p: Slider<N>, uid: &str) -> (Kit, Slots<N>) {
        let slots = Slots { kids: std::mem::take(&mut p.kids), reveal: None, panels: Vec::new() };
        let (low, high) = (p.low().min(p.high()), p.high().max(p.low()));
        let mut stops: Vec<f64> = p.stops.iter().flat_map(|stops| stops.iter().copied()).filter(|stop| stop.is_finite()).collect();
        stops.sort_by(f64::total_cmp);
        stops.dedup();
        let (low, high) = (stops.first().copied().unwrap_or(low), stops.last().copied().unwrap_or(high));
        let step = if p.notch() > f64::EPSILON { p.notch() } else { 1.0 };
        let mut p = bare!(p: label hint min max step value suffix name disabled input_class label_class value_class hint_class shape motion prefix kind places show from stops curve names at zones tones says faces icon low_icon high_icon track reset buffer compare compare_text limit limit_text chart play keys remember error good warn lock loading change done);
        p.look.color = p.look.color.or(Some(Color::Primary));
        (Kit { id: p.look.id_with("slider", uid), uid: uid.into(), p, low, high, step, stops }, slots)
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn shape(&self) -> &'static str {
        let flat = |name: &str| (self.has("vertical") && matches!(name, "wave" | "wedge" | "ruler")) || (self.has("reverse") && name == "wave");
        SHAPES.into_iter().find(|name| self.p.shape.as_deref() == Some(name) && !flat(name)).unwrap_or("slim")
    }

    fn round(&self) -> bool {
        matches!(self.shape(), "arc" | "dial")
    }

    fn upright(&self) -> bool {
        self.has("vertical") && !self.round()
    }

    fn busy(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn locked(&self) -> bool {
        self.has("readonly") || self.has("lock") || self.p.lock.is_some()
    }

    fn frozen(&self) -> bool {
        self.p.off() || self.busy() || self.locked()
    }

    fn bent(&self) -> bool {
        !self.stops.is_empty() || matches!(self.p.curve.as_deref(), Some("log" | "square"))
    }

    pub fn fit(&self, value: f64) -> f64 {
        if let Some(near) = self.stops.iter().copied().min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs())) {
            return near;
        }
        let value = value.clamp(self.low, self.high);
        let steps = ((value - self.low) / self.step).round();
        let near = self.low + steps * self.step;
        let near = if near > self.high + 1e-9 { near - self.step } else { near };
        (near * 1e9).round() / 1e9
    }

    pub fn place(&self, value: f64) -> f64 {
        let wide = self.high - self.low;
        if wide <= 0.0 {
            return 0.0;
        }
        let value = value.clamp(self.low, self.high);
        let part = (value - self.low) / wide;
        let place = match self.p.curve.as_deref() {
            _ if self.stops.len() > 1 => {
                let next = self.stops.iter().position(|stop| *stop >= value).unwrap_or(self.stops.len() - 1);
                let before = next.saturating_sub(1);
                let gap = self.stops[next] - self.stops[before];
                (before as f64 + if gap > 0.0 { (value - self.stops[before]) / gap } else { 0.0 }) / (self.stops.len() - 1) as f64
            }
            Some("log") if self.low > 0.0 => (value / self.low).ln() / (self.high / self.low).ln(),
            Some("log") => (value - self.low).ln_1p() / wide.ln_1p(),
            Some("square") => part.sqrt(),
            _ => part,
        };
        place.clamp(0.0, 1.0)
    }

    fn value_at(&self, place: f64) -> f64 {
        let place = place.clamp(0.0, 1.0);
        let wide = self.high - self.low;
        match self.p.curve.as_deref() {
            _ if self.stops.len() > 1 => self.stops[(place * (self.stops.len() - 1) as f64).round() as usize],
            Some("log") if self.low > 0.0 => self.low * (self.high / self.low).powf(place),
            Some("log") => self.low + (place * wide.ln_1p()).exp_m1(),
            Some("square") => self.low + wide * place * place,
            _ => self.low + wide * place,
        }
    }

    fn raw(&self, value: f64) -> f64 {
        match (self.stops.len(), self.bent()) {
            (0, false) => value,
            (0, true) => (self.place(value) * FINE).round(),
            (count, _) => (self.place(value) * (count - 1) as f64).round(),
        }
    }

    fn landed(&self, raw: f64, was: f64) -> f64 {
        match (self.stops.len(), self.bent()) {
            (0, false) => self.fit(raw),
            (0, true) => {
                let next = self.fit(self.value_at(raw / FINE));
                let moved = raw - self.raw(was);
                if next == was && moved.abs() == 1.0 { self.fit(was + moved * self.step) } else { next }
            }
            (count, _) => self.value_at(raw / (count - 1).max(1) as f64),
        }
    }

    fn after(&self, was: f64, by: f64) -> f64 {
        let Some(at) = self.stops.iter().position(|stop| *stop == self.fit(was)).filter(|_| !self.stops.is_empty()) else {
            return self.fit(was + by * self.step);
        };
        let last = (self.stops.len() - 1) as f64;
        self.stops[(at as f64 + by).clamp(0.0, last) as usize]
    }

    fn marks(&self) -> Vec<(f64, Option<&str>)> {
        let names: Vec<Option<&str>> = self.p.names.iter().flat_map(|names| names.iter().map(|name| Some(name.as_str()).filter(|name| !name.is_empty()))).collect();
        let values: Vec<f64> = match &self.p.at {
            Some(at) => at.iter().copied().collect(),
            None if !self.stops.is_empty() => self.stops.clone(),
            None if names.len() > 1 => (0..names.len()).map(|at| self.fit(self.value_at(at as f64 / (names.len() - 1) as f64))).collect(),
            None if self.has("marks") => self.p.marks(),
            None => Vec::new(),
        };
        values.into_iter().enumerate().map(|(at, value)| (value.clamp(self.low, self.high), names.get(at).copied().flatten())).collect()
    }

    fn text(&self, value: f64) -> String {
        if let Some(show) = &self.p.show {
            return show(value);
        }
        let own = self.p.places.map(|places| places.get().clamp(0.0, 6.0) as usize);
        let places = own.unwrap_or_else(|| self.stops.iter().copied().chain([self.step, self.low]).map(dots).max().unwrap_or(0));
        let minus = if value < 0.0 { "-" } else { "" };
        match self.p.kind.as_deref() {
            Some("percent") => format!("{:.places$}%", value),
            Some("number") => format!("{minus}{}", commas(value, places)),
            Some("compact") => short(value, &[(1e9, "B"), (1e6, "M"), (1e3, "K")]),
            Some("size") => {
                let text = short(value, &[(1e12, " TB"), (1e9, " GB"), (1e6, " MB"), (1e3, " KB")]);
                if value.abs() < 1e3 { format!("{text} B") } else { text }
            }
            Some("time") => {
                let all = value.abs().round() as u64;
                let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
                if hours > 0 { format!("{minus}{hours}:{minutes:02}:{seconds:02}") } else { format!("{minus}{minutes}:{seconds:02}") }
            }
            Some("clock") => {
                let all = value.round().rem_euclid(1440.0) as u64;
                let hour = all / 60;
                format!("{}:{:02} {}", (hour + 11) % 12 + 1, all % 60, if hour < 12 { "AM" } else { "PM" })
            }
            Some(code) if code.len() == 3 && code.chars().all(|c| c.is_ascii_uppercase()) => {
                let (sign, usual) = money(code);
                let whole = own.is_none() && dots(self.step) == 0 && dots(self.low) == 0;
                format!("{minus}{sign}{}", commas(value, own.unwrap_or(if whole { 0 } else { usual })))
            }
            _ => format!("{value:.places$}"),
        }
    }

    pub fn shown(&self, value: f64) -> String {
        format!("{}{}{}", self.p.prefix.as_deref().unwrap_or(""), self.text(value), self.p.suffix.as_deref().unwrap_or(""))
    }

    fn zone(&self, value: f64, count: usize) -> Option<usize> {
        let last = count.checked_sub(1)?;
        Some(match &self.p.zones {
            Some(zones) => zones.iter().position(|top| value <= *top).unwrap_or(last).min(last),
            None => ((self.place(value) * count as f64) as usize).min(last),
        })
    }

    fn tone(&self, value: f64) -> &'static str {
        let own = self.p.tones.as_ref().and_then(|tones| tones.get(self.zone(value, tones.len())?)).and_then(Color::parse);
        hue(own.or(self.p.look.color).unwrap_or(Color::Primary))
    }

    fn says(&self, value: f64) -> Option<&str> {
        self.p.says.as_ref().and_then(|says| says.get(self.zone(value, says.len())?))
    }

    fn face(&self, value: f64) -> Option<(String, Visual)> {
        let faces = self.p.faces.as_ref().map(|faces| &faces.0);
        let own = faces.and_then(|faces| self.zone(value, faces.len()).map(|at| (at.to_string(), faces[at].clone())));
        own.or_else(|| self.p.icon.clone().map(|icon| ("icon".into(), icon)))
    }

    fn typed(&self, text: &str, was: f64) -> Option<f64> {
        let text = text.trim();
        if matches!(self.p.kind.as_deref(), Some("time" | "clock")) && text.contains(':') {
            let mut total = 0.0;
            for piece in text.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').split(':') {
                total = total * 60.0 + piece.trim().parse::<f64>().ok()?;
            }
            let late = self.p.kind.as_deref() == Some("clock");
            let low = text.to_lowercase();
            return Some(match (late, low.ends_with("pm"), low.ends_with("am")) {
                (true, true, _) if total < 720.0 => total + 720.0,
                (true, _, true) if total >= 720.0 => total - 720.0,
                _ => total,
            });
        }
        let digits: String = text.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
        let value = digits.parse::<f64>().ok()?;
        let tail = text.trim_end_matches(self.p.suffix.as_deref().unwrap_or("\n")).trim_end().to_lowercase();
        let times = match self.p.kind.as_deref() {
            Some("size") if tail.contains('t') => 1e12,
            Some("size") if tail.contains('g') => 1e9,
            Some("size") if tail.contains('m') => 1e6,
            Some("size") if tail.contains('k') => 1e3,
            Some("size") => 1.0,
            _ if tail.ends_with('k') => 1e3,
            _ if tail.ends_with('m') => 1e6,
            _ => 1.0,
        };
        Some(if text.starts_with('+') { was + value * times } else { value * times })
    }

    fn capped(&self, value: f64) -> (f64, bool) {
        match self.p.limit.map(Num::get) {
            Some(limit) if value > limit => {
                let most = self.fit(limit);
                (if most > limit { self.after(most, -1.0) } else { most }, true)
            }
            _ => (value, false),
        }
    }

    fn top(&self) -> f64 {
        self.capped(self.fit(self.high)).0
    }

    fn shift(&self, mind: &mut Mind, deeds: &mut Deeds<f64>, was: f64, want: f64) {
        mind.live = true;
        if self.frozen() {
            if self.locked() {
                mind.shakes += 1;
                mind.note = Some(self.p.lock.clone().unwrap_or_else(|| "This cannot be changed".into()));
            }
            mind.beat = !mind.beat;
            return;
        }
        let (next, over) = self.capped(want);
        mind.note = over.then(|| self.p.limit_text.clone().unwrap_or_else(|| format!("The most you can pick is {}", self.shown(next))));
        if next == was {
            mind.beat = !mind.beat;
            return;
        }
        if mind.from.is_none() {
            mind.from = Some(plain(was));
        }
        let (then, now) = (self.place(was), self.place(next));
        if (then * 20.0).floor() != (now * 20.0).floor() || now <= 0.0 || now >= 1.0 {
            deeds.tone = Some(300.0 + now * 500.0);
        }
        deeds.value = Some(next);
        if let Some(tell) = self.p.change.clone() {
            deeds.call(move || tell(next));
        }
    }

    fn finish(&self, mind: &mut Mind, deeds: &mut Deeds<f64>, now: f64) {
        let Some(from) = mind.from.take().filter(|from| *from != plain(now)) else {
            return;
        };
        if let Some(tell) = self.p.done.clone() {
            deeds.call(move || tell(now));
        }
        if self.has("undo") {
            let stamp = mind.renew();
            mind.undo = Some((from, Vec::new()));
            deeds.later.push((6000, Act::Hush(stamp)));
        }
    }

    fn jump(&self, mind: &mut Mind, deeds: &mut Deeds<f64>, was: f64, want: f64) {
        self.shift(mind, deeds, was, want);
        self.finish(mind, deeds, deeds.value.unwrap_or(was));
    }

    fn turned(&self, mind: &Mind, press: &Press, was: f64) -> f64 {
        let (x, y) = (press.page.0 - mind.middle.0, press.page.1 - mind.middle.1);
        let angle = x.atan2(-y).to_degrees();
        let half = if self.shape() == "arc" { 90.0 } else { 135.0 };
        let place = ((angle + half) / (half * 2.0)).clamp(0.0, 1.0);
        let have = self.place(was);
        if mind.painted && (place - have).abs() > 0.6 {
            return was;
        }
        self.fit(self.value_at(if self.has("reverse") { 1.0 - place } else { place }))
    }

    fn wide(&self) -> f64 {
        self.p.look.pick(if self.shape() == "arc" { ARCS } else { DIALS })
    }

    fn pace(&self) -> (f64, u32) {
        let seconds = self.p.play.map_or(5.0, Num::get).clamp(0.2, 86_400.0);
        let steps = if self.stops.is_empty() { ((self.high - self.low) / self.step).max(1.0) } else { (self.stops.len() - 1).max(1) as f64 };
        let beats = steps.min((seconds * 1000.0 / 80.0).max(1.0));
        ((steps / beats).ceil(), (seconds * 1000.0 / (steps / (steps / beats).ceil())) as u32)
    }

    fn plays(&self) -> bool {
        self.has("play") || self.p.play.is_some()
    }

    fn said(&self, mind: &Mind) -> Option<(&'static str, String)> {
        let p = &self.p;
        p.error
            .clone()
            .map(|text| ("bad", text))
            .or_else(|| mind.note.clone().map(|text| ("note", text)))
            .or_else(|| p.good.clone().map(|text| ("good", text)))
            .or_else(|| p.warn.clone().map(|text| ("warn", text)))
            .or_else(|| p.lock.clone().map(|text| ("lock", text)))
    }

    fn head<N>(&self, mind: &Mind, value: f64, kids: Vec<N>) -> Option<Part<N>> {
        let p = &self.p;
        let middle = self.round() && !self.has("field");
        let mut side = part("span", "ot-gd-side");
        if mind.undo.is_some() {
            side = side.add(undo_button().key("undo"));
        }
        if let Some(reset) = p.reset.map(Num::get).filter(|reset| !self.frozen() && self.fit(*reset) != value) {
            side = side.add(button("ot-ck-tool ot-gd-reset", Act::Goto(reset)).set("aria-label", format!("Reset to {}", self.shown(self.fit(reset)))).add(Kid::from(Visual::from(icons::rotate_ccw()))).key("reset"));
        }
        if let Some(says) = self.says(value).filter(|_| !middle) {
            side = side.add(part("span", "ot-gd-says").key(says).say(says));
        }
        if self.has("field") {
            let text = self.shown(value);
            let text = if mind.beat { format!("{text} ") } else { text };
            side = side.add(
                part("input", crate::tw("ot-gd-field", p.value_class.as_deref()))
                    .set("type", "text")
                    .set("inputmode", "decimal")
                    .set("autocomplete", "off")
                    .set("size", self.shown(self.high).chars().count().max(self.shown(self.low).chars().count()).clamp(3, 14).to_string())
                    .set("aria-label", format!("{} exact value", p.label.as_deref().unwrap_or("Slider")))
                    .set("value", text)
                    .when(p.off() || self.busy(), "disabled", "")
                    .when(self.locked(), "readonly", "")
                    .on("change", Act::Write)
                    .on("keydown", Act::WriteKey),
            );
        } else if !self.has("novalue") && !middle && self.shape() != "pill" {
            side = side.add(part("output", crate::tw("ot-gd-now", p.value_class.as_deref())).set("for", self.id.clone()).say(self.shown(value)));
        }
        if self.locked() {
            side = side.add(sign("ot-ck-lock", icons::lock()));
        }
        if p.label.is_none() && kids.is_empty() && side.kids.is_empty() {
            return None;
        }
        let name = part("label", crate::tw("ot-gd-name", p.label_class.as_deref())).set("for", self.id.clone());
        let name = p.label.iter().fold(name, |name, label| name.say(label.clone())).all(kids.into_iter().map(Kid::Own));
        Some(part("div", "ot-gd-head").add(name).add(side))
    }

    fn input<N>(&self, mind: &Mind, value: f64, told: bool) -> Part<N> {
        let raw = plain(self.raw(value));
        let raw = match (mind.beat, raw.contains('.')) {
            (false, _) => raw,
            (true, true) => format!("{raw}0"),
            (true, false) => format!("{raw}.0"),
        };
        let (low, high, step) = match (self.stops.len(), self.bent()) {
            (0, false) => (plain(self.low), plain(self.high), plain(self.step)),
            (0, true) => ("0".into(), plain(FINE), "1".into()),
            (count, _) => ("0".into(), (count - 1).to_string(), "1".into()),
        };
        let name = self.marks().into_iter().find(|(at, _)| self.fit(*at) == value).and_then(|(_, name)| name.map(str::to_string));
        let spoken = name.unwrap_or_else(|| self.shown(value));
        let spoken = self.says(value).map_or_else(|| spoken.clone(), |says| format!("{spoken}, {says}"));
        let input = part("input", "ot-gd-in")
            .set("type", "range")
            .set("id", self.id.clone())
            .put("name", self.p.name.clone().filter(|_| !self.bent()))
            .set("min", low)
            .set("max", high)
            .set("step", step)
            .set("value", raw)
            .when(self.p.off() || self.busy(), "disabled", "")
            .when(self.locked(), "aria-readonly", "true")
            .when(self.busy(), "aria-busy", "true")
            .when(self.upright(), "aria-orientation", "vertical")
            .put("aria-label", self.p.label.is_none().then(|| "Value".into()))
            .set("aria-valuetext", spoken)
            .put("aria-describedby", told.then(|| format!("{}-hint", self.id)))
            .on("input", Act::Slide)
            .on("change", Act::Drop);
        let input = match self.p.reset {
            Some(reset) => input.on("dblclick", Act::Goto(reset.get())),
            None => input,
        };
        Part { main: true, ..input }
    }

    fn thumb<N>(&self, value: f64) -> Part<N> {
        let mut thumb = part("span", "ot-gd-thumb").set("aria-hidden", "true");
        if self.shape() == "pill" {
            thumb = thumb.add(part("span", "ot-gd-in-pill").say(self.shown(value)));
        } else if let Some((key, face)) = self.face(value).filter(|_| !matches!(self.shape(), "bar" | "arc" | "dial")) {
            thumb = thumb.add(sign("ot-gd-face", face).key(key));
        }
        if self.has("bubble") || self.has("pinned") {
            thumb = thumb.add(part("span", "ot-gd-tip").when(self.has("pinned"), "data-pinned", "true").say(self.shown(value)));
        }
        thumb
    }

    pub(super) fn chart<N>(&self) -> Option<Part<N>> {
        let chart = self.p.chart.as_ref().filter(|chart| !chart.is_empty() && !self.round() && !self.upright())?;
        let top = chart.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
        let bars: String = chart.iter().enumerate().map(|(at, size)| {
            let tall = (size / top * 100.0).clamp(2.0, 100.0);
            format!("<rect x=\"{at}.1\" y=\"{:.1}\" width=\".8\" height=\"{tall:.1}\" rx=\".15\"/>", 100.0 - tall)
        }).collect();
        let draw = |class: &str| Kid::Draw(format!("<svg class=\"{class}\" viewBox=\"0 0 {} 100\" preserveAspectRatio=\"none\" aria-hidden=\"true\">{bars}</svg>", chart.len()));
        Some(part("span", "ot-gd-chart").add(draw("ot-gd-all")).add(draw("ot-gd-some")))
    }

    pub(super) fn player<N>(&self, on: bool) -> Option<Part<N>> {
        let shape = if on { "M7 5h3.6v14H7zM13.4 5H17v14h-3.6z" } else { "M8 5.2v13.6a.7.7 0 0 0 1.1.6l10-6.8a.7.7 0 0 0 0-1.2l-10-6.8a.7.7 0 0 0-1.1.6z" };
        self.plays().then(|| {
            button("ot-gd-push ot-gd-play", Act::Play)
                .set("aria-label", if on { "Pause" } else { "Play" })
                .when(self.frozen(), "disabled", "")
                .add(Kid::Draw(format!("<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"{shape}\"/></svg>")))
        })
    }

    fn stage<N>(&self, mind: &Mind, value: f64, told: bool) -> Part<N> {
        let p = &self.p;
        let mut stage = part("div", crate::tw("ot-gd-stage", p.input_class.as_deref())).all(self.chart());
        if self.round() {
            let (path, box_) = if self.shape() == "arc" { ("M8 50A42 42 0 0 1 92 50", "0 0 100 56") } else { ("M20.3 79.7A42 42 0 1 1 79.7 79.7", "0 0 100 100") };
            let ring = format!("<svg viewBox=\"{box_}\" fill=\"none\" aria-hidden=\"true\"><path class=\"ot-gd-ring\" d=\"{path}\"/><path class=\"ot-gd-lit\" d=\"{path}\"/></svg>");
            let mut core = part("span", "ot-gd-core").set("aria-hidden", "true");
            if let Some((key, face)) = self.face(value) {
                core = core.add(sign("ot-gd-face", face).key(key));
            }
            if !self.has("novalue") && !self.has("field") {
                core = core.add(part("span", "ot-gd-now").say(self.shown(value)));
            }
            if let Some(says) = self.says(value) {
                core = core.add(part("span", "ot-gd-says").key(says).say(says));
            }
            let mut pad = part("span", "ot-gd-pad").set("aria-hidden", "true");
            if !self.p.off() && !self.busy() {
                pad = pad.on("pointerdown", Act::Down(String::new())).on("pointermove", Act::Over(String::new())).on("pointerup", Act::Up).on("pointercancel", Act::Up);
                if let Some(reset) = p.reset {
                    pad = pad.on("dblclick", Act::Goto(reset.get()));
                }
            }
            stage = stage.add(Kid::Draw(ring)).all(self.marks().iter().map(|(at, _)| part("span", "ot-gd-hand ot-gd-dash").set("aria-hidden", "true").set("data-at", self.slot(*at))));
            return stage.add(core).add(part("span", "ot-gd-hand").set("aria-hidden", "true").add(self.thumb(value))).add(self.input(mind, value, told)).add(pad).all(self.beat(mind, value));
        }
        let mut rail = part("span", "ot-gd-rail").set("aria-hidden", "true");
        if p.buffer.is_some() {
            rail = rail.add(part("span", "ot-gd-buffer"));
        }
        if p.limit.is_some() {
            rail = rail.add(part("span", "ot-gd-over"));
        }
        rail = rail.add(part("span", "ot-gd-fill"));
        let ticks = self.marks().into_iter().map(|(at, _)| {
            let lit = self.place(at) <= self.place(value);
            part("span", "ot-gd-tick").when(lit, "data-lit", "true").set("data-at", self.slot(at))
        });
        stage = stage.add(rail);
        if !matches!(self.shape(), "blocks" | "wedge" | "ruler") {
            stage = stage.add(part("span", "ot-gd-ticks").set("aria-hidden", "true").all(ticks));
        }
        if let Some((key, face)) = self.face(value).filter(|_| self.shape() == "bar") {
            stage = stage.add(sign("ot-gd-face ot-gd-inside", face).key(key));
        }
        if let Some(compare) = p.compare.map(Num::get) {
            let text = p.compare_text.clone().unwrap_or_else(|| self.shown(compare));
            stage = stage.add(part("span", "ot-gd-other").set("aria-hidden", "true").add(part("span", "").say(text)));
        }
        stage.add(self.thumb(value)).add(self.input(mind, value, told)).all(self.beat(mind, value))
    }

    fn beat<N>(&self, mind: &Mind, value: f64) -> Option<Part<N>> {
        mind.play.then(|| part("span", "ot-gd-beat").set("aria-hidden", "true").key(format!("beat {}", plain(value))).on("animationend", Act::Next))
    }

    fn slot(&self, value: f64) -> String {
        self.marks().iter().position(|(at, _)| *at == value).unwrap_or(0).to_string()
    }

    fn spot(&self, place: f64) -> String {
        format!("calc(var(--gd-k)/2 + (100% - var(--gd-k))*{place:.5})")
    }

    fn seen(&self, value: f64) -> f64 {
        let place = self.place(value);
        if self.has("reverse") { 1.0 - place } else { place }
    }

    fn moving(&self, value: f64) -> String {
        let now = self.seen(value);
        let base = self.seen(self.p.from.map_or(self.low, Num::get));
        let (a, b) = (now.min(base), now.max(base));
        let start = if a <= 0.0 { "0px".into() } else { self.spot(a) };
        let end = if b >= 1.0 { "0px".into() } else { self.spot(1.0 - b) };
        format!(".ot-ck-{}{{--gd-p:{now:.5};--gd-a:{a:.5};--gd-b:{b:.5};--gd-t:{};--gd-s:{start};--gd-e:{end}}}", self.uid, self.spot(now))
    }

    fn fixed(&self) -> String {
        let (p, uid) = (&self.p, &self.uid);
        let marks = self.marks();
        let steps = ((self.high - self.low) / self.step).round();
        let blocks = match self.stops.len() {
            0 if (2.0..=40.0).contains(&steps) => steps,
            0 => 20.0,
            count => (count - 1).max(1) as f64,
        };
        let mut out = format!(".ot-ck-{uid}{{--gd-n:{blocks};--gd-wide:{}px;--gd-beat:{}ms", self.wide(), self.pace().1);
        if self.shape() == "pill" {
            let most = [self.low, self.high].map(|edge| self.shown(edge).chars().count()).into_iter().max().unwrap_or(1);
            out.push_str(&format!(";--gd-k:calc({most}*.62em + 1.5em)"));
        }
        for (name, value) in [("buffer", p.buffer), ("other", p.compare), ("limit", p.limit)] {
            if let Some(value) = value {
                out.push_str(&format!(";--gd-{name}:{}", self.spot(self.seen(value.get()))));
            }
        }
        if let Some(track) = p.track.as_ref().filter(|track| !track.is_empty()) {
            let colors = match track.get(0) {
                Some("hue") => "#ef4444,#eab308,#22c55e,#06b6d4,#3b82f6,#d946ef,#ef4444".into(),
                Some("heat") => "#38bdf8,#a7f3d0,#fde047,#fb923c,#ef4444".into(),
                _ if track.len() == 1 => format!("transparent,{}", track.iter().map(|one| paint(one)).collect::<String>()),
                _ => track.iter().map(|one| paint(one)).collect::<Vec<_>>().join(","),
            };
            out.push_str(&format!(";--gd-track:{colors}"));
        }
        out.push('}');
        for (at, (value, _)) in marks.iter().enumerate() {
            let place = self.seen(*value);
            out.push_str(&format!(".ot-ck-{uid} [data-at=\"{at}\"]{{--gd-m:{};--gd-q:{place:.5}}}", self.spot(place)));
        }
        out
    }

    pub(super) fn below<N>(&self, on: impl Fn(f64) -> bool) -> Option<Part<N>> {
        let marks = self.marks();
        if marks.iter().any(|(_, name)| name.is_some()) {
            let last = marks.len() - 1;
            let edge = |at: f64| if at < 0.03 { "low" } else if at > 0.97 { "high" } else { "mid" };
            return Some(part("div", "ot-gd-names").all(marks.iter().enumerate().take(last + 1).filter_map(|(at, (place, name))| {
                Some(
                    button("ot-gd-mark", Act::Goto(*place))
                        .set("data-at", at.to_string())
                        .set("data-edge", edge(self.seen(*place)))
                        .when(on(self.fit(*place)), "data-on", "true")
                        .when(self.frozen(), "disabled", "")
                        .say((*name)?),
                )
            })));
        }
        (self.has("marks") || self.has("ends")).then(|| {
            let middle = self.has("marks").then(|| part("span", "").say(self.shown(self.fit(self.value_at(0.5)))));
            let (low, high) = if self.has("reverse") { (self.high, self.low) } else { (self.low, self.high) };
            part("div", "ot-gd-ends").set("aria-hidden", "true").add(part("span", "").say(self.shown(low))).all(middle).add(part("span", "").say(self.shown(high)))
        })
    }

    fn pusher<N>(&self, up: bool, value: f64) -> Option<Part<N>> {
        let done = if up { value >= self.top() } else { value <= self.low };
        let name = format!("{} {}", if up { "Increase" } else { "Decrease" }, self.p.label.as_deref().unwrap_or("value"));
        self.has("buttons").then(|| {
            button("ot-gd-push", Act::Nudge(if up { 1.0 } else { -1.0 }))
                .set("aria-label", name)
                .set("aria-controls", self.id.clone())
                .when(done || self.frozen(), "disabled", "")
                .add(Kid::from(Visual::from(if up { icons::plus() } else { icons::minus() })))
                .on("pointerdown", Act::Down(if up { "1" } else { "-1" }.into()))
                .on("pointerup", Act::Up)
                .on("pointerleave", Act::Up)
                .on("pointercancel", Act::Up)
        })
    }
}

impl Engine for Kit {
    type Value = f64;

    fn act(&self, mind: &mut Mind, value: &f64, act: &Act, press: &Press) -> Deeds<f64> {
        let mut deeds = Deeds::default();
        let was = *value;
        match act {
            Act::Slide => {
                mind.play = false;
                let raw = press.value.trim().parse::<f64>().unwrap_or_else(|_| self.raw(was));
                let mut want = self.landed(raw, was);
                if self.has("snap") {
                    let (then, now) = (self.place(was), self.place(want));
                    let close = |place: f64| (place - now).abs() < 0.03 && (place - now).abs() < (place - then).abs();
                    want = self.marks().into_iter().map(|(at, _)| self.fit(at)).find(|at| close(self.place(*at))).unwrap_or(want);
                }
                self.shift(mind, &mut deeds, was, want);
            }
            Act::Drop => self.finish(mind, &mut deeds, was),
            Act::Goto(to) => {
                mind.play = false;
                self.jump(mind, &mut deeds, was, self.fit(*to));
            }
            Act::Nudge(_) if std::mem::take(&mut mind.held) => {}
            Act::Nudge(by) => {
                mind.play = false;
                self.jump(mind, &mut deeds, was, self.after(was, *by));
            }
            Act::Down(way) if press.button == 0 && self.round() && way.is_empty() => {
                let half = self.wide() / 2.0;
                mind.middle = (press.page.0 - press.offset.0 + half, press.page.1 - press.offset.1 + half);
                mind.down = true;
                mind.play = false;
                mind.painted = false;
                deeds.focus = Some(self.id.clone());
                self.shift(mind, &mut deeds, was, self.turned(mind, press, was));
            }
            Act::Over(_) if mind.down => {
                if press.buttons & 1 == 0 {
                    mind.down = false;
                    self.finish(mind, &mut deeds, was);
                } else {
                    mind.painted = true;
                    let want = self.turned(mind, press, was);
                    if want != was {
                        self.shift(mind, &mut deeds, was, want);
                    }
                }
            }
            Act::Down(way) if press.button == 0 && !way.is_empty() => {
                mind.play = false;
                mind.held = true;
                mind.brush = Some((way.clone(), true));
                self.shift(mind, &mut deeds, was, self.after(was, way.parse().unwrap_or(1.0)));
                deeds.later.push((380, Act::Held(mind.renew())));
            }
            Act::Held(stamp) if *stamp == mind.stamp => {
                if let Some((way, _)) = mind.brush.clone() {
                    let want = self.after(was, way.parse().unwrap_or(1.0));
                    if want != was {
                        self.shift(mind, &mut deeds, was, want);
                        if deeds.value.is_some() {
                            deeds.later.push((70, Act::Held(*stamp)));
                        }
                    }
                }
            }
            Act::Up => {
                mind.down = false;
                let pushed = mind.brush.take().is_some();
                let before = mind.stamp;
                self.finish(mind, &mut deeds, was);
                if pushed {
                    let stamp = if mind.stamp == before { mind.renew() } else { mind.stamp };
                    deeds.later.push((400, Act::Expire(stamp)));
                }
            }
            Act::Expire(stamp) if *stamp == mind.stamp => mind.held = false,
            Act::Write => {
                mind.play = false;
                match self.typed(&press.value, was) {
                    Some(want) => self.jump(mind, &mut deeds, was, self.fit(want)),
                    None => {
                        mind.note = Some("Type a number".into());
                        mind.beat = !mind.beat;
                        mind.live = true;
                    }
                }
            }
            Act::WriteKey => match press.key.as_str() {
                "ArrowUp" => self.jump(mind, &mut deeds, was, self.after(was, if press.shift { 10.0 } else { 1.0 })),
                "ArrowDown" => self.jump(mind, &mut deeds, was, self.after(was, if press.shift { -10.0 } else { -1.0 })),
                _ => {}
            },
            Act::Play if !self.frozen() => {
                mind.live = true;
                mind.play = !mind.play;
                if mind.play && was >= self.top() {
                    self.shift(mind, &mut deeds, was, self.low);
                } else if !mind.play {
                    self.finish(mind, &mut deeds, was);
                }
            }
            Act::Next if mind.play => {
                let top = self.top();
                if was < top {
                    self.shift(mind, &mut deeds, was, self.after(was, self.pace().0).min(top));
                } else if self.has("repeat") {
                    self.shift(mind, &mut deeds, was, self.low);
                } else {
                    mind.play = false;
                    self.finish(mind, &mut deeds, was);
                }
                deeds.tone = None;
            }
            Act::Undo => {
                if let Some((from, _)) = mind.undo.take() {
                    self.shift(mind, &mut deeds, was, self.fit(read(&from)));
                    mind.from = None;
                    deeds.focus = Some(self.id.clone());
                    let now = deeds.value.unwrap_or(was);
                    if let Some(tell) = self.p.done.clone() {
                        deeds.call(move || tell(now));
                    }
                }
            }
            Act::Hush(stamp) if *stamp == mind.stamp => mind.undo = None,
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &f64, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let value = value.clamp(self.low, self.high);
        let motion = MOVES.into_iter().find(|name| p.motion.as_deref() == Some(name));
        let face = Face { look: &p.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let said = self.said(mind);
        let told = said.is_some() || p.hint.is_some();
        let tone = self.tone(value);
        let mut root = face.root(&self.uid, "ot-gd", mind);
        if let Some((_, shown)) = root.attrs.iter_mut().find(|(name, _)| *name == "data-hue") {
            *shown = tone.into();
        }
        root = root
            .set("data-shape", self.shape())
            .put("data-move", motion.map(Into::into))
            .when(self.upright(), "data-up", "true")
            .when(self.has("reverse"), "data-reverse", "true")
            .when(p.track.is_some(), "data-track", "true")
            .when(p.off(), "data-off", "true")
            .when(self.busy(), "data-busy", "true")
            .when(self.locked(), "data-locked", "true")
            .when(mind.down, "data-down", "true")
            .when(mind.play, "data-playing", "true")
            .when(self.has("pinned") && !self.round(), "data-roomy", "true")
            .when(p.compare.is_some() && !self.round(), "data-other", "true")
            .when(mind.shakes > 0, "data-shake", if mind.shakes % 2 == 0 { "even" } else { "odd" });
        let mut row = part("div", "ot-gd-row").all(self.player(mind.play));
        let end = |icon: &Option<Visual>, to: f64, name: &str| {
            icon.clone().map(|icon| button("ot-gd-end", Act::Goto(to)).set("aria-label", format!("{name}, {}", self.shown(to))).when(self.frozen(), "disabled", "").add(Kid::from(icon)))
        };
        let top = self.top();
        row = row.all(self.pusher(false, value)).all(end(&p.low_icon, self.low, "Lowest")).add(part("div", "ot-gd-main").add(self.stage(mind, value, told)).all(self.below(|at| at == value)));
        row = row.all(end(&p.high_icon, top, "Highest")).all(self.pusher(true, value));
        root = root.all(self.head(mind, value, slots.kids)).add(row);
        if self.bent() {
            root = root.all(p.name.clone().map(|name| part("input", "").set("type", "hidden").set("name", name).set("value", plain(value))));
        }
        root = match (said, &p.hint) {
            (Some((tone, text)), _) => root.add(message(&self.id, tone, &text)),
            (None, Some(hint)) => root.add(part("p", crate::tw("ot-gd-hint", p.hint_class.as_deref())).set("id", format!("{}-hint", self.id)).say(hint.clone())),
            _ => root,
        };
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues = p.tones.iter().flat_map(|tones| tones.iter()).filter_map(|tone| Color::parse(tone)).map(hue).chain([hue(p.look.color.unwrap_or(Color::Primary))]).collect();
        wants.shape = slide_css::sheet(self.shape(), self.upright(), motion, &p.look);
        root.add(samples()).add(face.style(&wants, &self.fixed())).add(part("style", "").add(Kid::Text(self.moving(value))))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        let by = |at: usize, by: f64| self.p.keys.as_ref().and_then(|keys| keys.get(at)).filter(|key| !key.is_empty()).map(|key| (key.to_string(), Act::Nudge(by)));
        [by(0, -1.0), by(1, 1.0)].into_iter().flatten().collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &f64) -> String {
        plain(*value)
    }

    fn load(&self, _: &mut Mind, text: &str) -> f64 {
        self.capped(self.fit(text.trim().parse().unwrap_or(self.low))).0
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
