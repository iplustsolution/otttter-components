use std::rc::Rc;

use super::super::css::Wants;
use super::super::{button, message, part, samples, sign, slide_css, undo_button, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use super::{plain, Show, Slider, MOVES};
use crate::kit::form::Visuals;
use crate::kit::many_css::hue;
use crate::{icons, Color, Num, Nums, Sets, Strs, Visual};

pub type Between = Rc<dyn Fn(f64, f64)>;
pub type Points = Rc<dyn Fn(Vec<f64>)>;

pub fn between(tell: impl Fn(f64, f64) + 'static) -> Between {
    Rc::new(tell)
}

pub fn points(tell: impl Fn(Vec<f64>) + 'static) -> Points {
    Rc::new(tell)
}

props! {
    Range [
        "marks", "disabled", "novalue",
        "vertical", "reverse", "bubble", "pinned", "field", "snap", "ends", "full",
        "drag", "push", "swap", "open", "clear", "split",
        "readonly", "lock", "loading", "undo", "play", "repeat", "haptic", "sound",
        "glow", "neon", "aurora", "clay", "raised",
    ] {
        label: String,
        hint: String,
        min: Num,
        max: Num,
        step: Num,
        value: Nums,
        gap: Num,
        suffix: String,
        prefix: String,
        name: String,
        disabled: bool,
        input_class: String,
        label_class: String,
        value_class: String,
        hint_class: String,
        shape: String,
        motion: String,
        kind: String,
        places: Num,
        show: Show,
        most: Num,
        length: String,
        any: String,
        captions: Strs,
        fixed: String,
        stops: Nums,
        curve: String,
        names: Strs,
        at: Nums,
        parts: Strs,
        tones: Strs,
        icons: Visuals,
        presets: Strs,
        preset_at: Sets,
        reset: Nums,
        compare: Num,
        compare_text: String,
        limit: Num,
        limit_text: String,
        chart: Nums,
        play: Num,
        low_name: String,
        high_name: String,
        remember: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        loading: bool,
        change: Between,
        done: Between,
        all: Points,
    }
}

const NEAR: f64 = 0.05;
const PALETTE: [&str; 8] = ["blue", "emerald", "amber", "rose", "violet", "cyan", "orange", "lime"];

pub struct Kit {
    p: Range<()>,
    s: super::Kit,
    gap: f64,
}

pub fn first<N>(p: &Range<N>) -> Vec<f64> {
    let mut given: Vec<f64> = p.value.iter().chain(&p.reset).next().map(|value| value.0.clone()).unwrap_or_default();
    if given.len() > 2 {
        given.truncate(9);
        return given;
    }
    if let (true, Some(stops)) = (given.is_empty(), p.stops.as_ref().filter(|stops| !stops.is_empty())) {
        let mut stops = stops.0.clone();
        stops.sort_by(f64::total_cmp);
        return vec![stops[0], stops[stops.len() - 1]];
    }
    if p.shape.as_deref() == Some("ring") && given.len() == 2 {
        return given;
    }
    let (low, high) = p.start();
    given = vec![low, high];
    given
}

fn joined(values: &[f64]) -> String {
    values.iter().map(|value| plain(*value)).collect::<Vec<_>>().join("|")
}

impl Kit {
    pub fn new<N>(mut p: Range<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        if let (Some("ring"), None, Some(names)) = (p.shape.as_deref(), &p.at, &p.names) {
            let (low, high) = (p.low(), p.high());
            p.at = Some((0..names.len()).map(|at| low + (high - low) * at as f64 / names.len() as f64).collect::<Vec<f64>>().into());
        }
        let s = Slider::<()> {
            look: p.look.clone(),
            label: p.label.clone(),
            min: p.min,
            max: p.max,
            step: p.step,
            suffix: p.suffix.clone(),
            prefix: p.prefix.clone(),
            disabled: p.disabled,
            shape: p.shape.clone().map(|shape| if shape == "ring" { "dial".into() } else { shape }),
            kind: p.kind.clone(),
            places: p.places,
            show: p.show.clone(),
            stops: p.stops.clone(),
            curve: p.curve.clone(),
            names: p.names.clone(),
            at: p.at.clone(),
            compare: p.compare,
            compare_text: p.compare_text.clone(),
            limit: p.limit,
            limit_text: p.limit_text.clone(),
            chart: p.chart.clone(),
            play: p.play,
            error: p.error.clone(),
            good: p.good.clone(),
            warn: p.warn.clone(),
            lock: p.lock.clone(),
            loading: p.loading,
            ..Slider::default()
        };
        let (s, _) = super::Kit::new(s, uid);
        let mut own = Range::<()> { look: s.p.look.clone(), kids: Vec::new(), ..Range::default() };
        own.gap = p.gap;
        own.label = p.label;
        own.hint = p.hint;
        own.name = p.name;
        own.input_class = p.input_class;
        own.label_class = p.label_class;
        own.value_class = p.value_class;
        own.hint_class = p.hint_class;
        own.shape = p.shape;
        own.motion = p.motion;
        own.most = p.most;
        own.length = p.length;
        own.any = p.any;
        own.captions = p.captions;
        own.fixed = p.fixed;
        own.parts = p.parts;
        own.tones = p.tones;
        own.icons = p.icons;
        own.presets = p.presets;
        own.preset_at = p.preset_at;
        own.reset = p.reset;
        own.low_name = p.low_name;
        own.high_name = p.high_name;
        own.remember = p.remember;
        own.change = p.change;
        own.done = p.done;
        own.all = p.all;
        let gap = own.gap.map_or(0.0, Num::get).max(0.0).min(s.high - s.low);
        (Kit { gap, p: own, s }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.s.has(word)
    }

    fn ring(&self) -> bool {
        self.p.shape.as_deref() == Some("ring")
    }

    fn span(&self) -> f64 {
        self.s.high - self.s.low
    }

    fn hand(&self, at: usize) -> String {
        match at {
            0 => format!("{}-low", self.s.id),
            1 => format!("{}-high", self.s.id),
            _ => format!("{}-{}", self.s.id, at + 1),
        }
    }

    fn caption(&self, at: usize, count: usize) -> String {
        if let Some(own) = self.p.captions.as_ref().and_then(|names| names.get(at)) {
            return own.to_string();
        }
        match (at, count) {
            (0, 2) => "minimum".into(),
            (1, 2) => "maximum".into(),
            _ => format!("handle {}", at + 1),
        }
    }

    fn stuck(&self, at: usize) -> bool {
        matches!((self.p.fixed.as_deref(), at), (Some("low"), 0) | (Some("high"), 1))
    }

    fn length(&self, values: &[f64]) -> f64 {
        let wide = values.last().copied().unwrap_or(0.0) - values.first().copied().unwrap_or(0.0);
        if self.ring() && self.span() > 0.0 { wide.rem_euclid(self.span()) } else { wide }
    }

    fn sized(&self, size: f64) -> String {
        match self.s.p.kind.as_deref() {
            Some("clock") => {
                let all = size.round().max(0.0) as u64;
                match (all / 60, all % 60) {
                    (0, minutes) => format!("{minutes}m"),
                    (hours, 0) => format!("{hours}h"),
                    (hours, minutes) => format!("{hours}h {minutes}m"),
                }
            }
            _ => match self.p.length.as_deref().filter(|unit| !unit.is_empty()) {
                Some(unit) => format!("{}{unit}", plain(size)),
                None => self.s.shown(size),
            },
        }
    }

    fn shown(&self, value: f64) -> String {
        let more = self.has("open") && value >= self.s.fit(self.s.high);
        format!("{}{}", self.s.shown(value), if more { "+" } else { "" })
    }

    fn whole(&self, values: &[f64]) -> bool {
        values.first().is_some_and(|low| *low <= self.s.low) && values.last().is_some_and(|high| *high >= self.s.fit(self.s.high))
    }

    fn text(&self, values: &[f64]) -> String {
        if let Some(any) = self.p.any.as_ref().filter(|_| self.whole(values)) {
            return any.clone();
        }
        let between = if values.len() == 2 { " – " } else { " · " };
        values.iter().map(|value| self.shown(*value)).collect::<Vec<_>>().join(between)
    }

    fn brief(&self, values: &[f64]) -> String {
        match (self.p.any.is_some() && self.whole(values), values) {
            (false, [low, high]) => format!("{}{} – {}", self.s.p.prefix.as_deref().unwrap_or(""), self.s.text(*low), self.shown(*high)),
            _ => self.text(values),
        }
    }

    fn around<N>(&self) -> Vec<Part<N>> {
        let names = self.s.marks().into_iter().enumerate().filter_map(|(at, (value, name))| Some((at, value, name?)));
        names.filter(|_| self.ring()).map(|(at, value, name)| button("ot-gd-mark ot-gd-around", Act::Goto(value)).set("data-around", at.to_string()).when(self.s.frozen(), "disabled", "").say(name)).collect()
    }

    fn turn_to(&self, value: f64) -> f64 {
        let wide = self.span();
        if wide <= 0.0 {
            return self.s.low;
        }
        let near = self.s.fit(self.s.low + (value - self.s.low).rem_euclid(wide));
        if near >= self.s.high { self.s.low } else { near }
    }

    fn within(&self, want: f64, low: f64, high: f64) -> f64 {
        let near = self.s.fit(want.clamp(low.min(high), high));
        if near > high + 1e-9 {
            self.s.after(near, -1.0).max(self.s.low)
        } else if near < low - 1e-9 {
            self.s.after(near, 1.0)
        } else {
            near
        }
    }

    fn put(&self, was: &[f64], hand: usize, want: f64) -> (Vec<f64>, usize, Option<String>) {
        let mut values = was.to_vec();
        let mut at = hand.min(values.len().saturating_sub(1));
        let mut note = None;
        if self.ring() {
            values[at] = self.turn_to(want);
            let size = self.length(&values);
            let most = self.p.most.map_or(f64::MAX, Num::get);
            if size < self.gap || size > most {
                note = Some(self.refused(size < self.gap, most));
                return (was.to_vec(), at, note);
            }
            return (values, at, note);
        }
        let (want, over) = self.s.capped(want);
        if over {
            note = Some(self.s.p.limit_text.clone().unwrap_or_else(|| format!("The most you can pick is {}", self.s.shown(want))));
        }
        let last = values.len() - 1;
        if self.has("swap") {
            while at < last && want > values[at + 1] && !self.stuck(at + 1) {
                values[at] = values[at + 1];
                at += 1;
            }
            while at > 0 && want < values[at - 1] && !self.stuck(at - 1) {
                values[at] = values[at - 1];
                at -= 1;
            }
        }
        let top = self.s.top();
        let most = self.p.most.map(Num::get).filter(|most| values.len() == 2 && *most > 0.0);
        if self.has("push") && !self.stuck(if at == 0 { last } else { 0 }) {
            let low = self.s.low + self.gap * at as f64;
            let high = top - self.gap * (last - at) as f64;
            values[at] = self.within(want, low, high.max(low));
            for next in at + 1..=last {
                values[next] = values[next].max(self.s.fit(values[next - 1] + self.gap)).min(top);
            }
            for next in (0..at).rev() {
                values[next] = values[next].min(self.s.fit(values[next + 1] - self.gap)).max(self.s.low);
            }
            if let Some(most) = most {
                let other = 1 - at;
                values[other] = if at == 0 { values[1].min(self.s.fit(values[0] + most)) } else { values[0].max(self.s.fit(values[1] - most)) };
            }
            return (values, at, note);
        }
        let mut low = if at > 0 { values[at - 1] + self.gap } else { self.s.low };
        let mut high = if at < last { values[at + 1] - self.gap } else { top };
        if let Some(most) = most {
            if at == 0 {
                low = low.max(values[1] - most);
            } else {
                high = high.min(values[0] + most);
            }
        }
        if low > high {
            return (values, at, note);
        }
        values[at] = self.within(want, low, high);
        let far = most.filter(|most| (values[last] - values[0] - most).abs() < 1e-9 && (values[at] - want).abs() > 1e-9);
        let tight = self.gap > 0.0 && (values[at] - want).abs() > 1e-9 && note.is_none();
        if let Some(most) = far {
            note = Some(self.refused(false, most));
        } else if tight {
            let near = (at < last && want > values[at]) || (at > 0 && want < values[at]);
            note = near.then(|| self.refused(true, 0.0));
        }
        (values, at, note)
    }

    fn refused(&self, tight: bool, most: f64) -> String {
        if tight { format!("Keep at least {} between", self.sized(self.gap)) } else { format!("At most {}", self.sized(most)) }
    }

    fn slid(&self, from: &[f64], by: f64) -> Vec<f64> {
        if self.ring() {
            return from.iter().map(|value| self.turn_to(value + by)).collect();
        }
        let (low, high) = (from[0], from[from.len() - 1]);
        let by = by.clamp(self.s.low - low, (self.s.top() - high).max(self.s.low - low));
        from.iter().map(|value| self.s.fit(value + by)).collect()
    }

    fn nearest(&self, values: &[f64], want: f64) -> usize {
        let to = self.s.place(want);
        let far = |value: f64| {
            let far = (self.s.place(value) - to).abs();
            if self.ring() { far.min(1.0 - far) } else { far }
        };
        let free = || (0..values.len()).filter(|at| !self.stuck(*at));
        let best = free().map(|at| far(values[at])).fold(f64::MAX, f64::min);
        let mut near = free().filter(|at| far(values[*at]) <= best + 1e-9);
        let one = near.next().unwrap_or(0);
        if want >= values[one] { near.next_back().unwrap_or(one) } else { one }
    }

    fn inside(&self, values: &[f64], want: f64) -> bool {
        if !self.has("drag") || self.p.fixed.is_some() {
            return false;
        }
        let place = |value: f64| self.s.place(value);
        let (low, high, to) = (place(values[0]), place(values[values.len() - 1]), place(want));
        let far = |a: f64| {
            let far = (a - to).abs();
            if self.ring() { far.min(1.0 - far) } else { far }
        };
        let within = if self.ring() && low > high { to > low || to < high } else { to > low && to < high };
        within && values.iter().all(|value| far(place(*value)) > NEAR)
    }

    fn change(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<f64>>, was: &[f64], next: Vec<f64>, note: Option<String>) {
        mind.live = true;
        if self.s.frozen() {
            if self.s.locked() {
                mind.shakes += 1;
                mind.note = Some(self.s.p.lock.clone().unwrap_or_else(|| "This cannot be changed".into()));
            }
            mind.beat = !mind.beat;
            return;
        }
        mind.note = note;
        if next == was {
            mind.beat = !mind.beat;
            return;
        }
        if mind.from.is_none() {
            mind.from = Some(joined(was));
        }
        let moved = next.iter().zip(was).find(|(a, b)| a != b).map_or((0.0, 0.0), |(a, b)| (self.s.place(*b), self.s.place(*a)));
        if (moved.0 * 20.0).floor() != (moved.1 * 20.0).floor() || moved.1 <= 0.0 || moved.1 >= 1.0 {
            deeds.tone = Some(300.0 + moved.1 * 500.0);
        }
        self.tell(deeds, &self.p.change, &next);
        if let Some(all) = self.p.all.clone() {
            let next = next.clone();
            deeds.call(move || all(next));
        }
        deeds.value = Some(next);
    }

    fn tell(&self, deeds: &mut Deeds<Vec<f64>>, to: &Option<Between>, values: &[f64]) {
        if let (Some(tell), Some(low), Some(high)) = (to.clone(), values.first().copied(), values.last().copied()) {
            deeds.call(move || tell(low, high));
        }
    }

    fn finish(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<f64>>, now: &[f64]) {
        let Some(from) = mind.from.take().filter(|from| *from != joined(now)) else {
            return;
        };
        self.tell(deeds, &self.p.done, now);
        if self.has("undo") {
            let stamp = mind.renew();
            mind.undo = Some((from, Vec::new()));
            deeds.later.push((6000, Act::Hush(stamp)));
        }
    }

    fn jump(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<f64>>, was: &[f64], next: Vec<f64>, note: Option<String>) {
        mind.play = false;
        self.change(mind, deeds, was, next, note);
        let now = deeds.value.clone().unwrap_or_else(|| was.to_vec());
        self.finish(mind, deeds, &now);
    }

    fn steer(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<f64>>, was: &[f64], want: f64) {
        if mind.grip.is_none() && mind.pull.is_none() {
            if self.inside(was, want) {
                mind.pull = Some((want, was.to_vec()));
                mind.live = true;
                return;
            }
            mind.grip = Some(self.nearest(was, want));
        }
        if let Some((from, start)) = mind.pull.clone() {
            return self.change(mind, deeds, was, self.slid(&start, want - from), None);
        }
        let hand = mind.grip.unwrap_or(0);
        let want = self.stick(was.get(hand).copied().unwrap_or(want), want);
        let (next, at, note) = self.put(was, hand, want);
        mind.grip = Some(at);
        mind.last = at;
        self.change(mind, deeds, was, next, note);
    }

    fn stick(&self, was: f64, want: f64) -> f64 {
        if !self.has("snap") {
            return want;
        }
        let (then, now) = (self.s.place(was), self.s.place(want));
        let close = |place: f64| (place - now).abs() < 0.03 && (place - now).abs() < (place - then).abs();
        self.s.marks().into_iter().map(|(at, _)| self.s.fit(at)).find(|at| close(self.s.place(*at))).unwrap_or(want)
    }

    fn pointed(&self, mind: &Mind, press: &Press) -> f64 {
        let (x, y) = (press.page.0 - mind.middle.0, press.page.1 - mind.middle.1);
        let angle = x.atan2(-y).to_degrees();
        let place = match (self.ring(), self.s.shape()) {
            (true, _) => angle.rem_euclid(360.0) / 360.0,
            (_, "arc") => (angle + 90.0) / 180.0,
            _ => (angle + 135.0) / 270.0,
        };
        let place = if self.has("reverse") { 1.0 - place } else { place };
        let value = self.s.value_at(place);
        if self.ring() { self.turn_to(value) } else { self.s.fit(value) }
    }

    fn preset(&self, at: usize) -> Option<Vec<f64>> {
        let pair = self.p.preset_at.as_ref()?.iter().nth(at)?;
        let mut pair: Vec<f64> = pair.iter().map(|value| self.s.fit(*value)).collect();
        if !self.ring() {
            pair.sort_by(f64::total_cmp);
        }
        (pair.len() > 1).then_some(pair)
    }

    fn colored(&self, count: usize) -> bool {
        self.p.tones.is_some() || self.p.parts.is_some() || count > 2
    }

    fn piece(&self, at: usize) -> &'static str {
        let own = self.p.tones.as_ref().map(|tones| tones.get(at).and_then(Color::parse).map_or("stone", hue));
        own.unwrap_or(PALETTE[at % PALETTE.len()])
    }

    fn edges(&self, values: &[f64]) -> Vec<f64> {
        std::iter::once(self.s.low).chain(values.iter().copied()).chain([self.s.high]).collect()
    }

    fn head<N>(&self, mind: &Mind, values: &[f64], kids: Vec<N>) -> Option<Part<N>> {
        let p = &self.p;
        let free = !self.s.frozen();
        let mut side = part("div", "ot-gd-side");
        if mind.undo.is_some() {
            side = side.add(undo_button().key("undo"));
        }
        let back = p.reset.as_ref().map(|reset| reset.0.clone()).filter(|reset| reset.len() == values.len());
        if back.is_some_and(|reset| free && joined(&reset) != joined(values)) {
            side = side.add(button("ot-ck-tool ot-gd-reset", Act::Wipe).set("aria-label", "Reset").add(Kid::from(Visual::from(icons::rotate_ccw()))).key("reset"));
        }
        if self.has("clear") && free && !self.whole(values) {
            side = side.add(button("ot-ck-tool ot-gd-reset", Act::Clear).say("Clear").key("clear"));
        }
        if p.length.is_some() && !self.s.round() {
            side = side.add(part("span", "ot-gd-says").say(self.sized(self.length(values))));
        }
        if self.has("field") {
            let size = self.s.shown(self.s.high).chars().count().max(self.s.shown(self.s.low).chars().count()).clamp(3, 14).to_string();
            for (at, value) in values.iter().enumerate() {
                if at > 0 {
                    side = side.add(part("span", "ot-gd-dash-line").set("aria-hidden", "true").say("–"));
                }
                let text = self.s.shown(*value);
                side = side.add(
                    part("input", crate::tw("ot-gd-field", p.value_class.as_deref()))
                        .set("type", "text")
                        .set("inputmode", "decimal")
                        .set("autocomplete", "off")
                        .set("size", size.clone())
                        .set("aria-label", format!("{} {}, exact value", p.label.as_deref().unwrap_or("Range"), self.caption(at, values.len())))
                        .set("value", if mind.beat { format!("{text} ") } else { text })
                        .when(self.s.p.off() || self.s.busy() || self.stuck(at), "disabled", "")
                        .when(self.s.locked(), "readonly", "")
                        .on("change", Act::Type(at))
                        .on("keydown", Act::TypeKey(at)),
                );
            }
        } else if !self.has("novalue") && !self.s.round() {
            side = side.add(part("output", crate::tw("ot-gd-now", p.value_class.as_deref())).say(self.text(values)));
        }
        if self.s.locked() {
            side = side.add(sign("ot-ck-lock", icons::lock()));
        }
        if p.label.is_none() && kids.is_empty() && side.kids.is_empty() {
            return None;
        }
        let name = part("label", crate::tw("ot-gd-name", p.label_class.as_deref())).set("for", self.hand(0));
        let name = p.label.iter().fold(name, |name, label| name.say(label.clone())).all(kids.into_iter().map(Kid::Own));
        Some(part("div", "ot-gd-head").add(name).add(side))
    }

    fn slider<N>(&self, mind: &Mind, value: f64) -> Part<N> {
        let raw = plain(self.s.raw(value));
        let raw = match (mind.beat, raw.contains('.')) {
            (false, _) => raw,
            (true, true) => format!("{raw}0"),
            (true, false) => format!("{raw}.0"),
        };
        let (low, high, step) = match (self.s.stops.len(), self.s.bent()) {
            (0, false) => (plain(self.s.low), plain(self.s.high), plain(self.s.step)),
            (0, true) => ("0".into(), plain(super::FINE), "1".into()),
            (count, _) => ("0".into(), (count - 1).to_string(), "1".into()),
        };
        part("input", "").set("type", "range").set("min", low).set("max", high).set("step", step).set("value", raw).when(self.s.p.off() || self.s.busy(), "disabled", "")
    }

    fn keys<N>(&self, mind: &Mind, values: &[f64], told: bool) -> Vec<Part<N>> {
        let name = |at: usize| match at {
            0 => self.p.low_name.clone().or_else(|| self.p.name.clone()),
            1 => self.p.high_name.clone().or_else(|| self.p.name.clone()),
            _ => self.p.name.clone(),
        };
        values.iter().enumerate().map(|(at, value)| {
            let marked = self.s.marks().into_iter().find(|(place, _)| self.s.fit(*place) == *value).and_then(|(_, name)| name.map(str::to_string));
            let made = self
                .slider(mind, *value)
                .set("class", "ot-gd-key")
                .set("id", self.hand(at))
                .set("data-hand", at.to_string())
                .put("name", name(at).filter(|_| !self.s.bent()))
                .when(self.stuck(at) && !self.s.p.off(), "disabled", "")
                .when(self.s.locked(), "aria-readonly", "true")
                .when(self.s.upright(), "aria-orientation", "vertical")
                .set("aria-label", format!("{} {}", self.p.label.as_deref().unwrap_or("Range"), self.caption(at, values.len())))
                .set("aria-valuetext", marked.unwrap_or_else(|| self.shown(*value)))
                .put("aria-describedby", told.then(|| format!("{}-hint", self.s.id)))
                .on("input", Act::Hand(at))
                .on("change", Act::Drop);
            Part { main: true, ..made }
        }).collect()
    }

    fn thumb<N>(&self, mind: &Mind, values: &[f64], at: usize, close: bool) -> Part<N> {
        let mut thumb = part("span", "ot-gd-thumb").set("aria-hidden", "true").when(mind.last == at, "data-grip", "true").when(self.stuck(at), "data-stuck", "true");
        if self.s.shape() == "pill" {
            thumb = thumb.add(part("span", "ot-gd-in-pill").say(self.shown(values[at])));
        } else if let Some(icon) = self.p.icons.as_ref().and_then(|icons| icons.0.get(at)) {
            thumb = thumb.add(sign("ot-gd-face", icon.clone()));
        }
        if (self.has("bubble") || self.has("pinned")) && !close {
            thumb = thumb.add(part("span", "ot-gd-tip").when(self.has("pinned"), "data-pinned", "true").say(self.shown(values[at])));
        }
        thumb
    }

    fn close(&self, values: &[f64]) -> bool {
        values.len() == 2 && !self.s.round() && !self.s.upright() && (self.s.place(values[1]) - self.s.place(values[0])).abs() < 0.17
    }

    fn stage<N>(&self, mind: &Mind, values: &[f64], told: bool) -> Part<N> {
        let p = &self.p;
        let mut stage = part("div", crate::tw("ot-gd-stage", p.input_class.as_deref())).set("role", "group").set("aria-label", p.label.clone().unwrap_or_else(|| "Range".into())).all(self.s.chart());
        let count = values.len();
        if self.s.round() {
            let (path, frame) = match (self.ring(), self.s.shape()) {
                (true, _) => ("M50 8A42 42 0 1 1 49.99 8", "0 0 100 100"),
                (_, "arc") => ("M8 50A42 42 0 0 1 92 50", "0 0 100 56"),
                _ => ("M20.3 79.7A42 42 0 1 1 79.7 79.7", "0 0 100 100"),
            };
            let mut core = part("span", "ot-gd-core").set("aria-hidden", "true");
            if !self.has("novalue") {
                let size = p.length.is_some() || self.ring();
                let text = if size { self.sized(self.length(values)) } else { self.brief(values) };
                core = core.add(part("span", "ot-gd-now").when(text.chars().count() > 6, "data-long", "true").say(text));
                if size {
                    core = core.add(part("span", "ot-gd-both").say(self.text(values)));
                }
            }
            let mut pad = part("span", "ot-gd-pad").set("aria-hidden", "true");
            if !self.s.p.off() && !self.s.busy() {
                pad = pad.on("pointerdown", Act::Down(String::new())).on("pointermove", Act::Over(String::new())).on("pointerup", Act::Up).on("pointercancel", Act::Up);
            }
            stage = stage
                .add(Kid::Draw(format!("<svg viewBox=\"{frame}\" fill=\"none\" aria-hidden=\"true\"><path class=\"ot-gd-ring\" d=\"{path}\"/><path class=\"ot-gd-lit\" d=\"{path}\"/></svg>")))
                .all(self.s.marks().iter().map(|(at, _)| part("span", "ot-gd-hand ot-gd-dash").set("aria-hidden", "true").set("data-at", self.s.slot(*at))))
                .add(core)
                .all(self.keys(mind, values, told));
            return stage.all((0..count).map(|at| part("span", "ot-gd-hand").set("aria-hidden", "true").set("data-hand", at.to_string()).add(self.thumb(mind, values, at, true)))).add(pad).all(self.around()).all(self.beat(mind, values));
        }
        let mut rail = part("span", "ot-gd-rail").set("aria-hidden", "true");
        if self.s.p.limit.is_some() {
            rail = rail.add(part("span", "ot-gd-over"));
        }
        if self.colored(count) {
            rail = rail.all((0..=count).filter(|at| self.p.tones.as_ref().map_or(true, |tones| tones.get(*at).is_some_and(|tone| !tone.is_empty()))).map(|at| {
                part("span", "ot-gd-fill ot-gd-piece").set("data-piece", at.to_string()).set("data-hue", self.piece(at)).key(format!("piece {at}"))
            }));
        } else {
            rail = rail.add(part("span", "ot-gd-fill").when(mind.pull.is_some(), "data-held", "true"));
        }
        stage = stage.add(rail);
        if !matches!(self.s.shape(), "blocks" | "wedge" | "ruler") {
            let (low, high) = (values[0], values[count - 1]);
            let ticks = self.s.marks().into_iter().map(|(at, _)| part("span", "ot-gd-tick").when(at >= low && at <= high, "data-lit", "true").set("data-at", self.s.slot(at)));
            stage = stage.add(part("span", "ot-gd-ticks").set("aria-hidden", "true").all(ticks));
        }
        if let Some(compare) = self.s.p.compare.map(Num::get) {
            let text = self.s.p.compare_text.clone().unwrap_or_else(|| self.s.shown(compare));
            stage = stage.add(part("span", "ot-gd-other").set("aria-hidden", "true").add(part("span", "").say(text)));
        }
        let close = self.close(values);
        stage = stage.all(self.keys(mind, values, told));
        stage = stage.all((0..count).map(|at| self.thumb(mind, values, at, close).set("data-hand", at.to_string())));
        if close && (self.has("bubble") || self.has("pinned")) {
            stage = stage.add(part("span", "ot-gd-duo").set("aria-hidden", "true").add(part("span", "ot-gd-tip").when(self.has("pinned"), "data-pinned", "true").say(self.text(values))));
        }
        let held = values.get(mind.last).copied().unwrap_or(values[0]);
        let pad = self
            .slider(mind, held)
            .set("class", "ot-gd-in")
            .set("tabindex", "-1")
            .set("aria-hidden", "true")
            .set("aria-label", "Drag")
            .on("pointerdown", Act::Down(String::new()))
            .on("input", Act::Slide)
            .on("change", Act::Drop)
            .on("pointerup", Act::Up)
            .on("pointercancel", Act::Up);
        stage.add(pad).all(self.beat(mind, values))
    }

    fn beat<N>(&self, mind: &Mind, values: &[f64]) -> Option<Part<N>> {
        mind.play.then(|| part("span", "ot-gd-beat").set("aria-hidden", "true").key(format!("beat {}", joined(values))).on("animationend", Act::Next))
    }

    fn moving(&self, values: &[f64]) -> String {
        let uid = &self.s.uid;
        let place = |value: f64| self.s.seen(value);
        let ends = |a: f64, b: f64| {
            let start = if a <= 0.0 { "0px".into() } else { self.s.spot(a) };
            let end = if b >= 1.0 { "0px".into() } else { self.s.spot(1.0 - b) };
            format!("--gd-a:{a:.5};--gd-b:{b:.5};--gd-s:{start};--gd-e:{end}")
        };
        let (one, two) = (place(values[0]), place(values[values.len() - 1]));
        let (a, b) = if self.ring() { (one, one + (two - one).rem_euclid(1.0)) } else { (one.min(two), one.max(two)) };
        let mut out = format!(".ot-ck-{uid}{{{};--gd-t:{};--gd-w:{};--gd-mid:{}}}", ends(a, b), self.s.spot(b.min(1.0)), self.s.spot(a), self.s.spot(((a + b) / 2.0).min(1.0)));
        for (at, value) in values.iter().enumerate() {
            out.push_str(&format!(".ot-ck-{uid} [data-hand=\"{at}\"]{{--gd-t:{};--gd-p:{:.5}}}", self.s.spot(place(*value)), place(*value)));
        }
        if self.colored(values.len()) {
            for (at, pair) in self.edges(values).windows(2).enumerate() {
                let (a, b) = (place(pair[0]), place(pair[1]));
                out.push_str(&format!(".ot-ck-{uid} [data-piece=\"{at}\"]{{{}}}", ends(a.min(b), a.max(b))));
            }
        }
        out
    }

    fn compass(&self) -> String {
        let spots = self.s.marks().into_iter().enumerate().filter(|(_, (_, name))| self.ring() && name.is_some());
        spots.map(|(at, (value, _))| {
            let (sin, cos) = (self.s.seen(value) * std::f64::consts::TAU).sin_cos();
            format!(".ot-ck-{} [data-around=\"{at}\"]{{left:calc(50% + (50% + 1.5rem)*{sin:.4});top:calc(50% - (50% + .9rem)*{cos:.4})}}", self.s.uid)
        }).collect()
    }

    fn legend<N>(&self, values: &[f64]) -> Option<Part<N>> {
        let names = self.p.parts.as_ref()?;
        let edges = self.edges(values);
        Some(part("ul", "ot-gd-parts").all(edges.windows(2).enumerate().filter_map(|(at, pair)| {
            let name = names.get(at).filter(|name| !name.is_empty())?;
            let mut one = part("li", "").set("data-hue", self.piece(at)).add(part("span", "ot-gd-dot").set("aria-hidden", "true")).add(part("span", "").say(name));
            if self.has("split") {
                one = one.add(part("b", "").say(self.sized(pair[1] - pair[0])));
            }
            Some(one)
        })))
    }

    fn sets<N>(&self, values: &[f64]) -> Option<Part<N>> {
        let names = self.p.presets.as_ref()?;
        Some(part("div", "ot-gd-sets").all(names.iter().enumerate().filter_map(|(at, name)| {
            let on = self.preset(at)? == values;
            Some(button("ot-gd-set", Act::Preset(at)).set("aria-pressed", if on { "true" } else { "false" }).when(self.s.frozen(), "disabled", "").say(name.clone()))
        })))
    }
}

impl Engine for Kit {
    type Value = Vec<f64>;

    fn act(&self, mind: &mut Mind, value: &Vec<f64>, act: &Act, press: &Press) -> Deeds<Vec<f64>> {
        let mut deeds = Deeds::default();
        let was = value.clone();
        if was.len() < 2 {
            return deeds;
        }
        match act {
            Act::Down(_) if press.button == 0 => {
                mind.play = false;
                mind.grip = None;
                mind.pull = None;
                if self.s.round() {
                    let half = self.s.wide() / 2.0;
                    mind.middle = (press.page.0 - press.offset.0 + half, press.page.1 - press.offset.1 + half);
                    mind.down = true;
                    let want = self.pointed(mind, press);
                    self.steer(mind, &mut deeds, &was, want);
                }
            }
            Act::Over(_) if mind.down => {
                if press.buttons & 1 == 0 {
                    mind.down = false;
                    self.finish(mind, &mut deeds, &was);
                } else {
                    let want = self.pointed(mind, press);
                    let have = mind.pull.as_ref().map(|(from, _)| *from).or_else(|| mind.grip.and_then(|at| was.get(at).copied()));
                    let leap = !self.ring() && have.is_some_and(|have| (self.s.place(have) - self.s.place(want)).abs() > 0.6);
                    if !leap && (mind.pull.is_some() || have != Some(want)) {
                        self.steer(mind, &mut deeds, &was, want);
                    }
                }
            }
            Act::Up => {
                mind.down = false;
                if self.s.round() {
                    self.finish(mind, &mut deeds, &was);
                }
                mind.pull = None;
                mind.grip = None;
                deeds.focus = Some(self.hand(mind.last));
            }
            Act::Slide => {
                mind.play = false;
                let held = was.get(mind.last).copied().unwrap_or(was[0]);
                let raw = press.value.trim().parse::<f64>().unwrap_or_else(|_| self.s.raw(held));
                let want = self.s.landed(raw, held);
                self.steer(mind, &mut deeds, &was, want);
            }
            Act::Drop => {
                mind.beat = !mind.beat;
                self.finish(mind, &mut deeds, &was);
            }
            Act::Hand(at) => {
                mind.play = false;
                let held = was.get(*at).copied().unwrap_or(was[0]);
                let raw = press.value.trim().parse::<f64>().unwrap_or_else(|_| self.s.raw(held));
                let (next, now, note) = self.put(&was, *at, self.s.landed(raw, held));
                mind.last = now;
                if now != *at {
                    deeds.focus = Some(self.hand(now));
                }
                self.change(mind, &mut deeds, &was, next, note);
            }
            Act::Goto(to) => {
                let at = self.nearest(&was, *to);
                mind.last = at;
                let (next, now, note) = self.put(&was, at, self.s.fit(*to));
                mind.last = now;
                self.jump(mind, &mut deeds, &was, next, note);
            }
            Act::Type(at) => match self.s.typed(&press.value, was.get(*at).copied().unwrap_or(0.0)) {
                Some(want) => {
                    let (next, now, note) = self.put(&was, *at, self.s.fit(want));
                    mind.last = now;
                    self.jump(mind, &mut deeds, &was, next, note);
                }
                None => {
                    mind.note = Some("Type a number".into());
                    mind.beat = !mind.beat;
                    mind.live = true;
                }
            },
            Act::TypeKey(at) => {
                let by = match press.key.as_str() {
                    "ArrowUp" => 1.0,
                    "ArrowDown" => -1.0,
                    _ => return deeds,
                };
                let held = was.get(*at).copied().unwrap_or(was[0]);
                let (next, _, note) = self.put(&was, *at, self.s.after(held, if press.shift { by * 10.0 } else { by }));
                self.jump(mind, &mut deeds, &was, next, note);
            }
            Act::Preset(at) => {
                if let Some(next) = self.preset(*at) {
                    self.jump(mind, &mut deeds, &was, next, None);
                }
            }
            Act::Clear => {
                let mut next = was.clone();
                next[0] = self.s.low;
                *next.last_mut().unwrap_or(&mut 0.0) = self.s.top();
                self.jump(mind, &mut deeds, &was, next, None);
            }
            Act::Wipe => {
                if let Some(reset) = self.p.reset.as_ref().filter(|reset| reset.len() == was.len()) {
                    let next = reset.iter().map(|value| self.s.fit(*value)).collect();
                    self.jump(mind, &mut deeds, &was, next, None);
                }
            }
            Act::Play if !self.s.frozen() => {
                mind.live = true;
                mind.play = !mind.play;
                if !mind.play {
                    self.finish(mind, &mut deeds, &was);
                } else if !self.ring() && was[was.len() - 1] >= self.s.top() {
                    let next = self.slid(&was, self.s.low - was[0]);
                    self.change(mind, &mut deeds, &was, next, None);
                }
            }
            Act::Next if mind.play => {
                let by = self.s.pace().0 * self.s.step;
                let next = self.slid(&was, by);
                if next != was {
                    self.change(mind, &mut deeds, &was, next, None);
                } else if self.has("repeat") {
                    let next = self.slid(&was, self.s.low - was[0]);
                    self.change(mind, &mut deeds, &was, next, None);
                } else {
                    mind.play = false;
                    self.finish(mind, &mut deeds, &was);
                }
                deeds.tone = None;
            }
            Act::Undo => {
                if let Some((from, _)) = mind.undo.take() {
                    let next: Vec<f64> = from.split('|').filter_map(|one| one.parse().ok()).collect();
                    if next.len() == was.len() {
                        self.change(mind, &mut deeds, &was, next.clone(), None);
                        self.tell(&mut deeds, &self.p.done, &next);
                    }
                    mind.from = None;
                    deeds.focus = Some(self.hand(mind.last));
                }
            }
            Act::Hush(stamp) if *stamp == mind.stamp => mind.undo = None,
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<f64>, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let mut values: Vec<f64> = value.iter().map(|value| value.clamp(self.s.low, self.s.high)).collect();
        values.resize(values.len().max(2), self.s.high);
        let motion = MOVES.into_iter().find(|name| p.motion.as_deref() == Some(name));
        let face = Face { look: &p.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let said = self.s.said(mind);
        let told = said.is_some() || p.hint.is_some();
        let mut root = face
            .root(&self.s.uid, "ot-gd", mind)
            .set("id", self.s.id.clone())
            .set("data-shape", self.s.shape())
            .set("data-span", if self.colored(values.len()) { "parts" } else { "one" })
            .put("data-move", motion.map(Into::into))
            .when(self.ring(), "data-ring", "true")
            .when(self.has("drag"), "data-drag", "true")
            .when(self.s.upright(), "data-up", "true")
            .when(self.has("reverse"), "data-reverse", "true")
            .when(self.s.p.off(), "data-off", "true")
            .when(self.s.busy(), "data-busy", "true")
            .when(self.s.locked(), "data-locked", "true")
            .when(mind.down, "data-down", "true")
            .when(mind.play, "data-playing", "true")
            .when(self.has("pinned") && !self.s.round(), "data-roomy", "true")
            .when(self.s.p.compare.is_some() && !self.s.round(), "data-other", "true")
            .when(mind.shakes > 0, "data-shake", if mind.shakes % 2 == 0 { "even" } else { "odd" });
        let named = self.ring() && self.s.p.names.is_some();
        root = root.when(named, "data-named", "true");
        let below = self.s.below(|at| values.contains(&at)).filter(|_| !named);
        let row = part("div", "ot-gd-row").all(self.s.player(mind.play)).add(part("div", "ot-gd-main").add(self.stage(mind, &values, told)).all(below));
        root = root.all(self.head(mind, &values, slots.kids)).add(row).all(self.legend(&values)).all(self.sets(&values));
        if self.s.bent() {
            for (at, value) in values.iter().enumerate() {
                let own = if at == 0 { &p.low_name } else { &p.high_name };
                root = root.all(own.clone().or_else(|| p.name.clone()).map(|name| part("input", "").set("type", "hidden").set("name", name).set("value", plain(*value))));
            }
        }
        root = match (said, &p.hint) {
            (Some((tone, text)), _) => root.add(message(&self.s.id, tone, &text)),
            (None, Some(hint)) => root.add(part("p", crate::tw("ot-gd-hint", p.hint_class.as_deref())).set("id", format!("{}-hint", self.s.id)).say(hint.clone())),
            _ => root,
        };
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues = vec![hue(p.look.color.unwrap_or(Color::Primary))];
        if self.colored(values.len()) {
            wants.hues.extend((0..=values.len()).map(|at| self.piece(at)));
        }
        wants.shape = slide_css::sheet(self.s.shape(), self.s.upright(), motion, &p.look) + slide_css::SPAN;
        root.add(samples()).add(face.style(&wants, &(self.s.fixed() + &self.compass()))).add(part("style", "").add(Kid::Text(self.moving(&values))))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &Vec<f64>) -> String {
        joined(value)
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<f64> {
        let mut kept: Vec<f64> = text.split('|').filter_map(|one| one.trim().parse().ok()).map(|one| self.s.capped(self.s.fit(one)).0).collect();
        if !self.ring() {
            kept.sort_by(f64::total_cmp);
        }
        if kept.len() < 2 { vec![self.s.low, self.s.top()] } else { kept }
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
