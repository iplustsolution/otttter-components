use super::css::Wants;
use super::slide::{commas, plain, Told};
use super::{button, message, part, rate_css, samples, sign, undo_button, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::kit::form::Visuals;
use crate::kit::many::Listed;
use crate::kit::many_css::hue;
use crate::{icons, Color, Num, Nums, Strs, Visual};

props! {
    Stars [
        "readonly", "disabled", "required", "half", "clear", "undo", "once", "score", "compact", "summary", "vertical", "full",
        "loading", "haptic", "sound", "burst", "glow", "neon", "aurora", "clay", "raised",
    ] {
        label: String,
        max: Num,
        value: Num,
        name: String,
        disabled: bool,
        text: String,
        star_class: String,
        heading: String,
        hint: String,
        min: Num,
        step: Num,
        shape: String,
        motion: String,
        icon: Visual,
        icons: Visuals,
        says: Strs,
        empty: String,
        tones: Strs,
        low_name: String,
        high_name: String,
        count: Num,
        count_word: String,
        chart: Nums,
        filter: Told,
        tags: Strs,
        low_tags: Strs,
        low: Num,
        ask: String,
        low_ask: String,
        picked: Listed,
        thanks: String,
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

const MOVES: [&str; 6] = ["jump", "spin", "flip", "jelly", "tada", "none"];
const SKINS: [&str; 6] = ["burst", "glow", "neon", "aurora", "clay", "raised"];
const FACES: [(&str, &str); 5] = [
    ("Awful", "M7.6 7.4l2.6 1.3M16.4 7.4l-2.6 1.3M8 16.6c1-1.8 2.4-2.6 4-2.6s3 .8 4 2.6"),
    ("Bad", "M8.4 16c1-1.1 2.2-1.6 3.6-1.6s2.6.5 3.6 1.6"),
    ("Okay", "M8.4 15.2h7.2"),
    ("Good", "M8 14.2c1 1.5 2.4 2.2 4 2.2s3-.7 4-2.2"),
    ("Great", "M7.4 13.4h9.2c-.4 2.7-2.2 4.2-4.6 4.2s-4.2-1.5-4.6-4.2z"),
];
const FINE: f64 = 1000.0;

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Stars { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Stars<N> {
    fn base(&self) -> f64 {
        match self.shape.as_deref() {
            Some("numbers") => self.min.map_or(1.0, Num::get).round(),
            _ => 1.0,
        }
    }

    fn none(&self) -> f64 {
        (self.base() - 1.0).min(0.0)
    }

    pub fn first(&self) -> f64 {
        let chart = self.chart.iter().flat_map(|chart| chart.iter().copied()).collect::<Vec<f64>>();
        let all: f64 = chart.iter().sum();
        let mean = || chart.iter().enumerate().map(|(at, votes)| (chart.len() - at) as f64 * votes).sum::<f64>() / all;
        match self.value.map(Num::get) {
            Some(value) => value,
            None if all > 0.0 => mean(),
            None => self.none(),
        }
    }

    pub fn shows(&self) -> bool {
        ["readonly", "compact", "summary"].into_iter().any(|word| self.look.has(word))
    }
}

pub struct Kit {
    p: Stars<()>,
    id: String,
    uid: String,
    base: f64,
    none: f64,
    items: usize,
    cuts: usize,
}

impl Kit {
    pub fn new<N>(mut p: Stars<N>, uid: &str) -> (Kit, Slots<N>) {
        let slots = Slots { kids: std::mem::take(&mut p.kids), reveal: None, panels: Vec::new() };
        let (base, none) = (p.base(), p.none());
        let items = match (&p.icons, p.shape.as_deref()) {
            (Some(icons), _) if !icons.0.is_empty() => icons.0.len(),
            (_, Some("faces")) => p.count().clamp(2, 5),
            (_, Some("thumbs")) => 2,
            (_, Some("numbers")) => (p.max.map_or(10.0, Num::get).round() - base + 1.0).clamp(2.0, 21.0) as usize,
            _ => p.count(),
        };
        let step = p.step.map_or(if p.look.has("half") { 0.5 } else { 1.0 }, Num::get).clamp(0.1, 1.0);
        let p = bare!(p: label max value name disabled text star_class heading hint min step shape motion icon icons says empty tones low_name high_name count count_word chart filter tags low_tags low ask low_ask picked thanks remember error good warn lock loading change done);
        let mut kit = Kit { id: p.look.id_with("stars", uid), uid: uid.into(), p, base, none, items, cuts: 1 };
        if !kit.one() {
            kit.cuts = (1.0 / step).round() as usize;
        }
        if kit.one() {
            kit.p.max = Some(Num::from(base + items as f64 - 1.0));
        }
        (kit, slots)
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn shape(&self) -> &str {
        match self.p.shape.as_deref() {
            Some(name) if rate_css::known(name) || matches!(name, "bar" | "numbers" | "faces" | "thumbs") => name,
            _ => "star",
        }
    }

    fn one(&self) -> bool {
        self.p.icons.as_ref().is_some_and(|icons| !icons.0.is_empty()) || matches!(self.shape(), "numbers" | "faces" | "thumbs")
    }

    fn own(&self) -> bool {
        self.p.icon.is_some() && !self.one() && self.shape() != "bar"
    }

    fn top(&self) -> f64 {
        self.base + self.items as f64 - 1.0
    }

    fn rated(&self, value: f64) -> bool {
        value > self.none + 1e-6
    }

    fn busy(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn spent(&self, mind: &Mind, value: f64) -> bool {
        self.has("once") && self.rated(value) && !mind.asks
    }

    fn still(&self, mind: &Mind, value: f64) -> bool {
        self.p.shows() || self.p.lock.is_some() || self.spent(mind, value)
    }

    fn frozen(&self, mind: &Mind, value: f64) -> bool {
        self.p.off() || self.busy() || self.still(mind, value)
    }

    fn at(&self, item: usize, cut: usize) -> f64 {
        let value = if self.one() { self.base + item as f64 } else { item as f64 + (cut + 1) as f64 / self.cuts as f64 };
        (value * 1e6).round() / 1e6
    }

    fn all(&self) -> Vec<f64> {
        (0..self.items).flat_map(|item| (0..self.cuts).map(move |cut| (item, cut))).map(|(item, cut)| self.at(item, cut)).collect()
    }

    pub fn fit(&self, value: f64) -> f64 {
        if !value.is_finite() || !self.rated(value) {
            return self.none;
        }
        self.all().into_iter().min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs())).unwrap_or(self.none)
    }

    fn zone(&self, value: f64, count: usize) -> Option<usize> {
        if !self.rated(value) || count == 0 {
            return None;
        }
        let total = self.items * self.cuts;
        let place = if self.one() { value - self.base } else { value * self.cuts as f64 - 1.0 };
        let place = (place.round().max(0.0) as usize).min(total - 1);
        Some((place * count / total).min(count - 1))
    }

    fn tone(&self, value: f64) -> &'static str {
        let usual: &[Color] = match (self.shape(), self.p.look.color) {
            ("faces", None) => &[Color::Red, Color::Orange, Color::Amber, Color::Lime, Color::Green],
            ("thumbs", None) => &[Color::Red, Color::Green],
            _ => &[],
        };
        let own = self.p.tones.as_ref().and_then(|tones| tones.get(self.zone(value, tones.len())?)).and_then(Color::parse);
        let own = own.or_else(|| usual.get(self.zone(value, usual.len())?).copied());
        hue(own.or(self.p.look.color).unwrap_or(Color::Amber))
    }

    fn face(&self, item: usize) -> usize {
        if self.items < 2 { 4 } else { (item * 4 + (self.items - 1) / 2) / (self.items - 1) }
    }

    fn says(&self, value: f64) -> Option<&str> {
        self.p.says.as_ref().and_then(|says| says.get(self.zone(value, says.len())?))
    }

    fn word(&self, value: f64) -> String {
        let item = self.zone(value, self.items).unwrap_or(0);
        let usual = match self.shape() {
            _ if self.p.icons.is_some() => None,
            "faces" => Some(FACES[self.face(item)].0),
            "thumbs" => Some(["Thumbs down", "Thumbs up"][item.min(1)]),
            _ => None,
        };
        match (self.says(value).or(usual), self.shape()) {
            (Some(word), "faces" | "thumbs") => word.into(),
            (Some(word), _) => format!("{} of {}, {word}", plain(value), plain(self.top())),
            _ => format!("{} of {}", plain(value), plain(self.top())),
        }
    }

    fn shown(&self, value: f64) -> String {
        match (self.rated(value), self.p.shows()) {
            (false, _) => "–".into(),
            (true, true) if !self.one() => format!("{value:.1}"),
            _ => plain((value * 100.0).round() / 100.0),
        }
    }

    fn name(&self) -> String {
        self.p.label.clone().or_else(|| self.p.heading.clone()).unwrap_or_else(|| "Rating".into())
    }

    fn votes(&self) -> Option<String> {
        let chart = || self.p.chart.as_ref().map(|chart| chart.iter().sum::<f64>());
        let count = commas(self.p.count.map(Num::get).or_else(|| chart().filter(|_| self.has("summary")))?, 0);
        Some(match &self.p.count_word {
            Some(word) => format!("{count} {word}"),
            None => format!("({count})"),
        })
    }

    fn poor(&self, value: f64) -> bool {
        value <= self.p.low.map_or(self.top() * 0.6, Num::get)
    }

    fn chips(&self, value: f64) -> Vec<&String> {
        let low = self.p.low_tags.as_ref().filter(|_| self.poor(value));
        low.or(self.p.tags.as_ref()).iter().flat_map(|tags| tags.iter()).collect()
    }

    fn shift(&self, mind: &mut Mind, deeds: &mut Deeds<f64>, was: f64, want: f64) {
        mind.live = true;
        if want == was {
            return;
        }
        if mind.from.is_none() {
            mind.from = Some(plain(was));
        }
        mind.painted = true;
        mind.beat = !mind.beat;
        mind.touched = self.rated(want);
        mind.asks = true;
        let chips = self.chips(want);
        mind.made.retain(|tag| chips.contains(&tag));
        deeds.value = Some(want);
        deeds.tone = Some(320.0 + want / self.top().max(1.0) * 480.0);
        if let Some(tell) = self.p.change.clone() {
            deeds.call(move || tell(want));
        }
    }

    fn finish(&self, mind: &mut Mind, deeds: &mut Deeds<f64>, now: f64) {
        let Some(from) = mind.from.take() else {
            return;
        };
        let stamp = mind.renew();
        deeds.later.push((1600, Act::Expire(stamp)));
        if from == plain(now) {
            return;
        }
        if let Some(tell) = self.p.done.clone() {
            deeds.call(move || tell(now));
        }
        if self.has("undo") {
            mind.undo = Some((from, Vec::new()));
            deeds.later.push((6000, Act::Hush(stamp)));
        }
    }

    fn settle(&self, mind: &mut Mind, deeds: &mut Deeds<f64>, was: f64, want: f64) {
        self.shift(mind, deeds, was, want);
        self.finish(mind, deeds, deeds.value.unwrap_or(was));
    }

    fn art<N>(&self, item: usize) -> Part<N> {
        let art = part("span", "ot-rt-art").set("aria-hidden", "true");
        if self.one() {
            let own = self.p.icons.as_ref().and_then(|icons| icons.0.get(item)).cloned();
            let one = part("span", "ot-rt-one");
            return art.add(match (own, self.shape()) {
                (Some(own), _) => one.add(Kid::from(own)),
                (_, "faces") => {
                    let (_, path) = FACES[self.face(item)];
                    let eyes = if self.face(item) == 0 { 10.6 } else { 9.6 };
                    one.add(Kid::Draw(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle class=\"ot-rt-face\" cx=\"12\" cy=\"12\" r=\"10\"/><circle class=\"ot-rt-dark\" cx=\"8.7\" cy=\"{eyes}\" r=\"1.25\"/><circle class=\"ot-rt-dark\" cx=\"15.3\" cy=\"{eyes}\" r=\"1.25\"/><path class=\"ot-rt-line-art\" d=\"{path}\"/></svg>")))
                }
                (_, "thumbs") => one.add(Kid::from(Visual::from(if item == 0 { icons::thumbs_down() } else { icons::thumbs_up() }))),
                _ => one.say(plain(self.at(item, 0))),
            });
        }
        let (back, front) = (part("span", "ot-rt-back"), part("span", "ot-rt-front"));
        match self.p.icon.clone().filter(|_| self.own()) {
            Some(icon) => art.add(back.add(Kid::from(icon.clone()))).add(front.add(Kid::from(icon))),
            None => art.add(back).add(front),
        }
    }

    fn fill(&self, item: usize, seen: f64) -> f64 {
        if self.has("compact") {
            return 1.0;
        }
        if self.one() {
            let hit = self.rated(seen) && self.zone(seen, self.items) == Some(item);
            return if hit { 1.0 } else { 0.0 };
        }
        (seen - item as f64).clamp(0.0, 1.0)
    }

    fn drawn(&self) -> usize {
        if self.has("compact") { 1 } else { self.items }
    }

    fn spoken(&self, value: f64) -> String {
        let name = self.name();
        if !self.rated(value) {
            return format!("{name}: not rated");
        }
        let score = format!("{} out of {}", self.shown(value), plain(self.top()));
        match self.says(value) {
            Some(says) => format!("{name}: {score}, {says}"),
            None => format!("{name}: {score}"),
        }
    }

    fn list<N>(&self, mind: &Mind, value: f64, seen: f64, told: bool) -> Part<N> {
        let p = &self.p;
        let (still, frozen) = (self.still(mind, value), self.frozen(mind, value));
        let mut list = part("div", "ot-rt-list").set("id", self.id.clone()).when(self.has("vertical"), "data-upright", "true").put("aria-describedby", told.then(|| format!("{}-hint", self.id)));
        list = if still {
            list.set("role", "img").set("aria-label", self.spoken(value))
        } else {
            list.set("role", "radiogroup").set("aria-label", self.name()).when(self.has("required"), "aria-required", "true").when(p.error.is_some(), "aria-invalid", "true")
        };
        if p.lock.is_some() {
            list = list.on("pointerdown", Act::No);
        } else if !frozen {
            list = list.on("pointerdown", Act::Down(String::new())).on("pointerup", Act::Up).on("pointerleave", Act::Settle).on("pointercancel", Act::Settle).on("keydown", Act::WriteKey);
        }
        let name = p.name.clone().unwrap_or_else(|| self.id.clone());
        let pick = if self.one() { self.zone(seen, self.items) } else { self.rated(seen).then(|| (seen.ceil() as usize).max(1) - 1) };
        for item in 0..self.drawn() {
            let lit = self.fill(item, seen) > 0.0;
            let mut cell = part("div", crate::tw("ot-rt-item", p.star_class.as_deref()))
                .set("data-at", item.to_string())
                .when(lit, "data-lit", "true")
                .when(pick == Some(item), "data-pick", "true")
                .add(self.art(item));
            if let Some(tag) = p.says.as_ref().filter(|says| self.one() && says.len() == self.items).and_then(|says| says.get(item)) {
                cell = cell.add(part("span", "ot-rt-tag").set("aria-hidden", "true").say(tag));
            }
            for cut in 0..if still { 0 } else { self.cuts } {
                let at = self.at(item, cut);
                let id = format!("{}-{}", self.id, plain(at).replace('.', "_"));
                let input = part("input", "ot-rt-in")
                    .set("type", "radio")
                    .set("id", id.clone())
                    .set("name", name.clone())
                    .set("value", plain(at))
                    .when((at - value).abs() < 1e-6, "checked", "")
                    .when(frozen, "disabled", "")
                    .when(self.has("required"), "required", "")
                    .on("click", Act::Goto(at));
                let label = part("label", "ot-rt-cut").set("for", id).set("data-cut", cut.to_string()).add(part("span", "ot-rt-hide").say(self.word(at)));
                cell = cell.add(Part { main: true, ..input }).add(if frozen { label } else { label.on("pointerenter", Act::Over(plain(at))) });
            }
            list = list.add(cell);
        }
        if !frozen && !self.has("vertical") {
            list = list.add(
                part("input", "ot-rt-pad")
                    .set("type", "range")
                    .set("min", "0")
                    .set("max", plain(FINE))
                    .set("value", "0")
                    .set("tabindex", "-1")
                    .set("aria-hidden", "true")
                    .on("input", Act::Slide)
                    .on("change", Act::Drop),
            );
        }
        list
    }

    fn tools<N>(&self, mind: &Mind, value: f64) -> Option<Part<N>> {
        let mut tools = part("span", "ot-rt-tools");
        if mind.undo.is_some() {
            tools = tools.add(undo_button().key("undo"));
        }
        if self.has("clear") && self.rated(value) && !self.frozen(mind, value) {
            tools = tools.add(button("ot-ck-tool", Act::Wipe).set("aria-label", "Clear rating").add(Kid::from(Visual::from(icons::x()))).key("clear"));
        }
        (!tools.kids.is_empty()).then_some(tools)
    }

    fn body<N>(&self, mind: &Mind, value: f64, seen: f64, told: bool) -> Part<N> {
        let p = &self.p;
        let body = part("div", "ot-rt-body").add(self.list(mind, value, seen, told));
        if p.low_name.is_none() && p.high_name.is_none() {
            return body;
        }
        let end = |name: &Option<String>| part("span", "").say(name.clone().unwrap_or_default());
        body.add(part("div", "ot-rt-ends").add(end(&p.low_name)).add(end(&p.high_name)))
    }

    fn score<N>(&self, seen: f64) -> Part<N> {
        let text = self.shown(seen);
        let score = part("span", "ot-rt-score").set("aria-hidden", "true").add(part("b", "").key(text.clone()).say(text));
        if self.has("compact") { score } else { score.add(part("small", "").say(format!("/ {}", plain(self.top())))) }
    }

    fn line<N>(&self, mind: &Mind, value: f64, told: bool) -> Part<N> {
        let p = &self.p;
        let seen = mind.hover.unwrap_or(value);
        let mut line = part("div", "ot-rt-line").add(self.body(mind, value, seen, told));
        if self.has("score") || self.has("compact") {
            line = line.add(self.score(seen));
        }
        let tagged = self.tagged();
        if let Some(says) = self.says(seen).filter(|_| !tagged) {
            line = line.add(part("span", "ot-rt-says").set("aria-hidden", "true").key(says).say(says));
        } else if let Some(empty) = p.empty.clone().filter(|_| !self.rated(seen)) {
            line = line.add(part("span", "ot-rt-says").set("data-none", "true").key("empty").say(empty));
        }
        line.all(self.votes().into_iter().chain(p.text.clone()).map(|text| part("span", "ot-rt-note").say(text)))
    }

    fn tagged(&self) -> bool {
        self.one() && self.p.says.as_ref().is_some_and(|says| says.len() == self.items)
    }

    fn rows(&self) -> Vec<(usize, f64, f64)> {
        let chart: Vec<f64> = self.p.chart.iter().flat_map(|chart| chart.iter().copied()).collect();
        let all = chart.iter().sum::<f64>().max(1.0);
        chart.iter().enumerate().map(|(at, votes)| (chart.len() - at, *votes, votes / all)).collect()
    }

    fn summary<N>(&self, mind: &Mind, value: f64) -> Part<N> {
        let big = part("div", "ot-rt-big")
            .add(part("span", "ot-rt-huge").set("aria-hidden", "true").say(self.shown(value)))
            .add(self.list(mind, value, value, false))
            .all(self.votes().into_iter().chain(self.p.text.clone()).map(|text| part("span", "ot-rt-note").say(text)));
        let rows = self.rows();
        let sum = part("div", "ot-rt-sum").add(big);
        if rows.is_empty() {
            return sum;
        }
        sum.add(part("div", "ot-rt-rows").all(rows.into_iter().map(|(score, votes, share)| {
            let name = format!("{score} of {}: {} ratings, {:.0}%", plain(self.top()), commas(votes, 0), share * 100.0);
            let row = if self.p.filter.is_some() {
                button("ot-rt-row", Act::Preset(score)).set("aria-pressed", if mind.last == score { "true" } else { "false" })
            } else {
                part("div", "ot-rt-row").set("role", "img")
            };
            row.set("aria-label", name)
                .set("data-row", score.to_string())
                .add(part("span", "").say(score.to_string()))
                .add(part("span", "ot-rt-track").add(part("span", "")))
                .add(part("span", "").say(format!("{:.0}%", share * 100.0)))
        })))
    }

    fn follow<N>(&self, mind: &Mind, value: f64, kids: Vec<N>) -> Option<Part<N>> {
        let p = &self.p;
        if p.tags.is_none() && p.low_tags.is_none() && kids.is_empty() {
            return None;
        }
        let open = self.rated(value) && (mind.live || !self.spent(mind, value));
        let mut inner = part("div", "");
        let ask = p.low_ask.as_ref().filter(|_| self.poor(value)).or(p.ask.as_ref());
        inner = inner.all(ask.map(|ask| part("span", "ot-rt-title").say(ask.clone())));
        let chips = self.chips(value);
        if !chips.is_empty() {
            inner = inner.add(part("div", "ot-rt-tags").set("role", "group").set("aria-label", ask.cloned().unwrap_or_else(|| "Details".into())).all(chips.into_iter().map(|tag| {
                button("ot-rt-chip", Act::Tick(tag.clone())).key(tag.clone()).set("aria-pressed", if mind.made.contains(tag) { "true" } else { "false" }).say(tag.clone())
            })));
        }
        Some(part("div", "ot-rt-more").when(open, "data-open", "true").add(inner.all(kids.into_iter().map(Kid::Own))))
    }

    fn fixed(&self) -> String {
        let uid = &self.uid;
        let mut out = format!(".ot-ck-{uid}{{--rt-n:{}}}", self.drawn());
        out.extend((0..self.drawn()).map(|item| format!(".ot-ck-{uid} [data-at=\"{item}\"]{{--rt-i:{item}}}")));
        if self.cuts > 1 && !self.p.shows() {
            let (start, size) = if self.has("vertical") { ("bottom", "height") } else { ("left", "width") };
            let free = if self.has("vertical") { "top:auto;" } else { "" };
            let wide = 100.0 / self.cuts as f64;
            out.extend((0..self.cuts).map(|cut| format!(".ot-ck-{uid} [data-cut=\"{cut}\"]{{{free}{start}:{:.3}%;{size}:{wide:.3}%}}", wide * cut as f64)));
        }
        out.extend(self.rows().iter().enumerate().map(|(at, (score, _, share))| format!(".ot-ck-{uid} [data-row=\"{score}\"]{{--rt-i:{at};--rt-w:{:.2}%}}", share * 100.0)));
        out
    }

    fn moving(&self, seen: f64) -> String {
        (0..self.drawn()).map(|item| format!(".ot-ck-{} [data-at=\"{item}\"]{{--rt-f:{:.4}}}", self.uid, self.fill(item, seen))).collect()
    }
}

impl Engine for Kit {
    type Value = f64;

    fn act(&self, mind: &mut Mind, value: &f64, act: &Act, press: &Press) -> Deeds<f64> {
        let mut deeds = Deeds::default();
        let was = *value;
        if self.frozen(mind, was) && !matches!(act, Act::No | Act::Undo | Act::Tick(_) | Act::Preset(_) | Act::Hush(_) | Act::Expire(_)) {
            return deeds;
        }
        match act {
            Act::Down(_) => {
                mind.down = press.button == 0;
                mind.painted = false;
            }
            Act::Over(at) => {
                let at = at.parse().unwrap_or(was);
                if mind.down && press.buttons & 1 == 1 {
                    mind.hover = None;
                    self.shift(mind, &mut deeds, was, at);
                } else {
                    mind.down = false;
                    mind.hover = Some(at);
                }
            }
            Act::Up => {
                mind.down = false;
                self.finish(mind, &mut deeds, was);
            }
            Act::Settle => {
                mind.down = false;
                mind.hover = None;
                self.finish(mind, &mut deeds, was);
            }
            Act::Goto(at) => {
                mind.hover = None;
                let again = *at == was && !std::mem::take(&mut mind.painted);
                self.settle(mind, &mut deeds, was, if again && self.has("clear") { self.none } else { *at });
            }
            Act::Slide => {
                let place = press.value.trim().parse::<f64>().unwrap_or(0.0) / FINE * self.items as f64;
                let want = if self.one() { self.base + place.floor() } else { ((place * self.cuts as f64).ceil() / self.cuts as f64).max(self.at(0, 0)) };
                self.shift(mind, &mut deeds, was, self.fit(want));
            }
            Act::Drop => {
                let want = if self.has("clear") && !std::mem::take(&mut mind.painted) { self.none } else { was };
                self.settle(mind, &mut deeds, was, want);
            }
            Act::WriteKey => match press.key.as_str() {
                "Backspace" | "Delete" if self.has("clear") => self.settle(mind, &mut deeds, was, self.none),
                key => {
                    if let Some(want) = key.parse::<f64>().ok().filter(|want| *want >= self.at(0, 0) && *want <= self.top()) {
                        self.settle(mind, &mut deeds, was, self.fit(want));
                    }
                }
            },
            Act::Wipe => self.settle(mind, &mut deeds, was, self.none),
            Act::No => {
                mind.live = true;
                mind.shakes += 1;
            }
            Act::Undo => {
                if let Some((from, _)) = mind.undo.take() {
                    self.shift(mind, &mut deeds, was, from.parse().unwrap_or(self.none));
                    mind.from = None;
                    let now = deeds.value.unwrap_or(was);
                    if let Some(tell) = self.p.done.clone() {
                        deeds.call(move || tell(now));
                    }
                }
            }
            Act::Tick(tag) => {
                match mind.made.iter().position(|made| made == tag) {
                    Some(at) => drop(mind.made.remove(at)),
                    None => mind.made.push(tag.clone()),
                }
                if let Some(tell) = self.p.picked.clone() {
                    let made = mind.made.clone();
                    deeds.call(move || tell(made));
                }
            }
            Act::Preset(score) => {
                mind.last = if mind.last == *score { 0 } else { *score };
                if let Some(tell) = self.p.filter.clone() {
                    let now = mind.last as f64;
                    deeds.call(move || tell(now));
                }
            }
            Act::Hush(stamp) if *stamp == mind.stamp => mind.undo = None,
            Act::Expire(stamp) if *stamp == mind.stamp => {
                mind.touched = false;
                mind.asks = false;
            }
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &f64, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let value = if self.rated(*value) { value.min(self.top()) } else { self.none };
        let seen = mind.hover.unwrap_or(value);
        let motion = MOVES.into_iter().find(|name| p.motion.as_deref() == Some(name)).unwrap_or("pop");
        let look = Face { look: &p.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let words: Vec<&'static str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        let mut root = look.root(&self.uid, "ot-rt", mind);
        if let Some((_, shown)) = root.attrs.iter_mut().find(|(name, _)| *name == "data-hue") {
            *shown = self.tone(seen).into();
        }
        let said = [("bad", &p.error), ("good", &p.good), ("warn", &p.warn), ("lock", &p.lock)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)));
        let told = said.is_some() || p.hint.is_some();
        root = root
            .set("data-shape", self.shape())
            .set("data-move", motion)
            .when(self.has("full") || self.has("summary"), "data-wide", "true")
            .when(self.own(), "data-own", "true")
            .when(self.one(), "data-one", "true")
            .when(self.tagged(), "data-tagged", "true")
            .when(self.rated(seen), "data-some", "true")
            .when(self.still(mind, value), "data-still", "true")
            .when(p.off(), "data-off", "true")
            .when(self.busy(), "data-busy", "true")
            .when(mind.hover.is_some(), "data-preview", "true")
            .when(mind.touched, "data-beat", if mind.beat { "odd" } else { "even" })
            .when(mind.shakes > 0, "data-shake", if mind.shakes % 2 == 0 { "even" } else { "odd" });
        let tools = self.tools(mind, value);
        let mut spare = None;
        if let Some(heading) = &p.heading {
            let title = part("span", "ot-rt-title").say(heading.clone()).all(self.has("required").then(|| part("span", "ot-rt-star").set("aria-hidden", "true").say("*")));
            root = root.add(part("div", "ot-rt-head").add(title).all(tools));
        } else {
            spare = tools;
        }
        root = root.add(if self.has("summary") { self.summary(mind, value) } else { self.line(mind, value, told).all(spare) });
        let more = self.follow(mind, value, slots.kids);
        let follows = more.is_some();
        root = root.all(more);
        let thanked = self.rated(value) && !self.p.shows() && (mind.live || self.has("once"));
        root = root.all(p.thanks.clone().filter(|_| thanked).map(|thanks| part("p", "ot-rt-thanks").set("role", "status").key("thanks").add(sign("", icons::circle_check())).say(thanks)));
        if self.still(mind, value) && !p.shows() {
            root = root.all(p.name.clone().map(|name| part("input", "").set("type", "hidden").set("name", name).set("value", plain(value))));
        }
        if !mind.made.is_empty() {
            root = root.all(p.name.clone().map(|name| part("input", "").set("type", "hidden").set("name", format!("{name}_tags")).set("value", mind.made.join(", "))));
        }
        root = match (said, &p.hint) {
            (Some((tone, text)), _) => root.add(message(&self.id, tone, &text)),
            (None, Some(hint)) => root.add(part("p", "ot-rt-hint").set("id", format!("{}-hint", self.id)).say(hint.clone())),
            _ => root,
        };
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues = [self.none].into_iter().chain(self.all()).map(|at| self.tone(at)).collect();
        wants.hues.dedup();
        wants.shape = rate_css::sheet(&rate_css::Wear { shape: self.shape(), motion: Some(motion), variant: p.look.variant, words: &words, own: self.own(), one: self.one(), summary: self.has("summary"), more: follows });
        root.add(samples()).add(look.style(&wants, &self.fixed())).add(part("style", "").add(Kid::Text(self.moving(seen))))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty() && !self.p.shows())
    }

    fn save(&self, _: &Mind, value: &f64) -> String {
        plain(*value)
    }

    fn load(&self, _: &mut Mind, text: &str) -> f64 {
        self.fit(text.trim().parse().unwrap_or(self.none))
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
