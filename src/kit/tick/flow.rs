pub mod plan;
pub mod pull;
pub mod size;

use super::flow_css as css;
use super::{part, Kid, Part};
use crate::kit::display::{calm, panel_round, surface};
use crate::kit::sect::Run;
use crate::kit::text::MARQUEE_CSS;
use crate::kit::{cx, FOCUS_RING};
use crate::{icons, Color, Look, Num, Radius, Rows, Strs, Visual};
use plan::{Lane, Plan};
use pull::Pull;

const GAPS: [&str; 5] = ["gap-3 pr-3", "gap-4 pr-4", "gap-8 pr-8", "gap-12 pr-12", "gap-16 pr-16"];
const TALL_GAPS: [&str; 5] = ["gap-3 pb-3", "gap-4 pb-4", "gap-6 pb-6", "gap-8 pb-8", "gap-10 pb-10"];
const APART: [&str; 5] = ["gap-3", "gap-4", "gap-4", "gap-6", "gap-8"];
const BANDS: [f64; 5] = [40.0, 64.0, 104.0, 144.0, 208.0];
const SHAPES: [&str; 11] = ["tilt", "recede", "skew", "diagonal", "cross", "wave", "arc", "bowl", "circle", "ring", "focus"];
const HOVERS: [&str; 6] = ["pause", "slower", "faster", "lift", "dim", "gray"];
const SLIDE: f64 = 0.7;
const FAR: &str = "sr-only";

props! {
    Marquee [
        "reverse", "slow", "fast", "pause", "fade",
        "up", "down", "vertical", "alternate", "once", "steps", "scroll", "together",
        "tilt", "recede", "skew", "diagonal", "cross", "wave", "arc", "bowl", "circle", "ring", "focus",
        "slower", "faster", "lift", "dim", "gray", "soften",
        "ticker", "band", "filled", "lines", "control", "drag", "arrows"
    ] {
        label: String,
        track_class: String,
        group_class: String,
        item_class: String,
        rows: Num,
        columns: Num,
        gap: Num,
        speed: Num,
        seconds: Num,
        rate: Num,
        delay: Num,
        times: Num,
        height: Num,
        slot: Num,
        angle: Num,
        hold: Num,
        between: Visual,
        shape: String,
        hover: String,
        edges: String,
        edge: Num,
        text: Strs,
        news: Strs,
        quotes: Rows,
        live: String,
        hub: N,
        playing: bool,
        pause_text: String,
        onloop: Run,
    }
}

type Round<N> = (bool, Vec<Kid<N>>);

#[derive(Clone, Copy)]
struct Going {
    at: usize,
    pace: f64,
    back: bool,
    hand: bool,
}

#[derive(Default)]
struct Ink {
    names: Vec<&'static str>,
    rules: Vec<String>,
}

impl Ink {
    fn want(&mut self, name: &'static str) {
        if !self.names.contains(&name) {
            self.names.push(name);
        }
    }

    fn rule(&mut self, rule: String) {
        if !self.rules.contains(&rule) {
            self.rules.push(rule);
        }
    }
}

fn word(name: &Option<String>, known: &[&'static str]) -> Option<&'static str> {
    let name = name.as_deref()?.trim();
    known.iter().copied().find(|known| *known == name)
}

pub fn whole(number: Option<Num>, most: usize) -> Option<usize> {
    number.map(Num::get).filter(|number| *number >= 1.0).map(|number| (number as usize).min(most))
}

fn above(number: Option<Num>, least: f64, most: f64) -> Option<f64> {
    number.map(Num::get).filter(|number| number.is_finite()).map(|number| number.clamp(least, most))
}

impl<N> Marquee<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn ready(&mut self) {
        let known = [(word(&self.shape, &SHAPES), &SHAPES[..]), (word(&self.hover, &HOVERS), &HOVERS[..])];
        for name in known.into_iter().filter_map(|(name, _)| name) {
            if !self.has(name) {
                self.look.words.push(name);
            }
        }
    }

    pub fn shape(&self) -> Option<&'static str> {
        SHAPES.into_iter().find(|shape| self.has(shape))
    }

    fn path(&self) -> Option<&'static str> {
        self.shape().filter(|shape| matches!(*shape, "wave" | "arc" | "bowl" | "circle" | "ring" | "focus"))
    }

    fn upright(&self) -> bool {
        self.path().is_none() && self.shape() != Some("cross") && !self.has("steps") && (self.has("up") || self.has("down") || self.has("vertical") || self.columns.is_some())
    }

    fn turned(&self) -> bool {
        self.has("reverse") != self.has("down")
    }

    fn gap_px(&self) -> f64 {
        above(self.gap, 0.0, 400.0).unwrap_or_else(|| if self.upright() { self.look.pick([12.0, 16.0, 24.0, 32.0, 40.0]) } else { self.look.pick([12.0, 16.0, 32.0, 48.0, 64.0]) })
    }

    fn per_second(&self) -> f64 {
        let usual = if self.has("band") {
            90.0
        } else if self.has("ticker") {
            55.0
        } else if self.upright() {
            30.0
        } else {
            42.0
        };
        let paced = if self.has("slow") {
            usual * 0.5
        } else if self.has("fast") {
            usual * 2.4
        } else {
            usual
        };
        above(self.speed, 1.0, 4000.0).unwrap_or(paced)
    }

    fn swift(&self, long: f64) -> f64 {
        let raw = (long / self.per_second()).max(0.4);
        let step = 1.12_f64;
        ((raw.ln() / step.ln()).round() * step.ln()).exp()
    }

    fn drags(&self) -> bool {
        (self.has("drag") || self.has("arrows")) && self.path().is_none() && !self.has("steps") && !self.has("alternate") && !self.has("scroll")
    }

    fn spare(&self) -> usize {
        if self.has("scroll") {
            return 1;
        }
        1 + if self.rate.is_some() { 3 } else { 0 } + usize::from(self.has("slower") || self.has("faster")) + usize::from(self.drags())
    }

    fn old(&self) -> bool {
        self.track_class.as_deref().is_some_and(|class| class.contains("[ot-marquee_"))
    }

    fn tall_px(&self) -> f64 {
        let usual = match self.shape() {
            Some("tilt") => 480.0,
            Some("ring") => 300.0,
            Some("arc" | "bowl") => 200.0,
            Some("wave") => 140.0,
            Some("focus") => 120.0,
            _ => 416.0,
        };
        above(self.height, 40.0, 4000.0).unwrap_or(usual)
    }

    fn drawn_sizes(&self) -> Vec<f64> {
        let grown = if self.has("band") { self.letters() / 14.0 } else { 1.0 };
        let long = |text: &str| text.chars().count() as f64 * 7.6 * grown;
        let quotes = self.quotes.iter().flat_map(Rows::iter).map(|row| row.iter().map(|text| long(text) + 10.0).sum());
        self.text.iter().chain(&self.news).flat_map(Strs::iter).map(|text| long(text)).chain(quotes).collect()
    }

    pub fn plan(&self, own: &[size::Room]) -> Plan {
        let upright = self.upright();
        let each = self.group_class.as_deref().and_then(|class| size::given(class, if upright { "h-" } else { "w-" }, true));
        let grown = [&self.track_class, &self.group_class, &self.look.class].into_iter().flatten().find_map(|class| size::scale(class)).unwrap_or(1.0);
        let mut sizes = self.drawn_sizes();
        sizes.extend(own.iter().map(|room| each.unwrap_or(if upright { room.tall } else { room.wide * grown })));
        let gap = self.gap_px() + if self.between.is_some() || self.news.is_some() || self.has("band") { self.gap_px() + 10.0 } else { 0.0 };
        let rows = whole(if upright { self.columns } else { self.rows }, 12).unwrap_or(if self.shape() == Some("cross") { 2 } else { 1 });
        let one = |long: f64| Plan { lanes: plan::split(sizes.len(), rows).into_iter().map(|items| Lane { items, rounds: 1, long }).collect(), sizes: sizes.clone() };
        if self.has("steps") {
            return Plan { lanes: vec![Lane { items: (0..sizes.len()).collect(), rounds: 1, long: 0.0 }], sizes };
        }
        if let Some(shape) = self.path() {
            let widest = own.iter().map(|room| room.wide * grown).chain(self.drawn_sizes()).fold(24.0, f64::max);
            let slot = above(self.slot, 8.0, 2000.0).unwrap_or(widest * 1.25 + self.gap_px());
            let mut plan = one(slot);
            for lane in &mut plan.lanes {
                let many = lane.items.len().max(1) as f64;
                let room = match shape {
                    "circle" => 0.0,
                    "ring" => 1500.0_f64.max(slot * 7.0),
                    _ => 2000.0 + slot,
                };
                lane.rounds = ((room / (many * slot)).ceil() as usize).clamp(1, 40);
                lane.long = slot * many * lane.rounds as f64;
            }
            return plan;
        }
        let spare = self.spare();
        let stretch = match self.shape() {
            Some("tilt") => 1.4,
            Some("recede") => css::far(above(self.angle, -80.0, 80.0).unwrap_or(34.0)),
            _ => 1.0,
        };
        let room = if upright { self.tall_px() * 1.25 } else { 1440.0 } * stretch;
        let mut plan = one(0.0);
        for lane in &mut plan.lanes {
            let long = lane.items.iter().map(|at| plan.sizes[*at] + gap).sum::<f64>().max(24.0);
            let cover = ((room / long).ceil() as usize).clamp(1, 24);
            lane.long = long;
            lane.rounds = match (self.has("alternate"), self.old()) {
                (true, _) => 1,
                (_, true) => cover * 2,
                _ => cover + spare,
            };
        }
        plan
    }

    fn frame(&self) -> (String, bool) {
        let plain = self.look.variant.is_none();
        if plain && !self.has("ticker") || self.shape() == Some("cross") {
            return (String::new(), false);
        }
        let look = Look { variant: self.look.variant, color: self.look.color.filter(|_| !plain), ..Look::default() };
        let (paint, _) = surface(&look);
        let round = panel_round(self.look.radius_or(if self.has("ticker") { Radius::Lg } else { Radius::Md }));
        (cx(&[&paint, round]), true)
    }

    fn separator(&self) -> Option<Part<N>> {
        let given = self.between.clone().or_else(|| (self.news.is_some() || self.has("band") && self.text.is_some()).then(|| Visual::Text(if self.has("band") { "star" } else { "dot" }.into())))?;
        let shell = part("span", "ot-mq-b").set("aria-hidden", "true");
        Some(match given {
            Visual::Text(text) => match text.trim() {
                "none" => return None,
                name @ ("dot" | "line" | "diamond" | "star") => shell.set("data-b", name),
                "slash" => shell.say("/"),
                _ => shell.say(text),
            },
            svg => shell.add(Kid::from(svg)),
        })
    }

    fn letters(&self) -> f64 {
        above(self.height, 16.0, 600.0).unwrap_or_else(|| self.look.pick(BANDS))
    }

    fn hollow(&self) -> Option<String> {
        let words: Vec<String> = self.text.iter().chain(&self.news).flat_map(Strs::iter).map(ToString::to_string).collect();
        (self.has("band") && !self.has("filled") && words.len() > 1).then(|| format!("ot-mq-h{}", crate::look::short_hash(&format!("{}{}", self.letters(), words.join(" ")))))
    }

    fn drawn_items(&self) -> Vec<Part<N>> {
        let hollow = self.hollow();
        let words = self.text.iter().chain(&self.news).flat_map(Strs::iter).enumerate().map(|(at, text)| part("span", "ot-mq-word").put("data-hollow", hollow.clone().filter(|_| at % 2 == 1)).say(text.clone()));
        let quotes = self.quotes.iter().flat_map(Rows::iter).map(|row| {
            let mut shell = part("span", "ot-mq-q");
            for (at, text) in row.iter().enumerate() {
                let sign = text.trim().chars().next();
                let moved = at > 0 && matches!(sign, Some('+' | '-' | '\u{2212}'));
                shell = match (at, moved) {
                    (0, _) => shell.add(part("b", "").say(text.clone())),
                    (_, false) => shell.add(part("span", "").say(text.clone())),
                    _ => {
                        let bare = text.trim().trim_start_matches(['+', '-', '\u{2212}']).to_string();
                        let flat = !bare.chars().any(|letter| matches!(letter, '1'..='9'));
                        let (way, class, says) = if flat {
                            ("data-flat", "opacity-70", "unchanged ")
                        } else if sign == Some('+') {
                            ("data-up", "text-emerald-700 dark:text-emerald-400", "up ")
                        } else {
                            ("data-down", "text-red-700 dark:text-red-400", "down ")
                        };
                        shell.add(part("span", class).set(way, "").add(part("i", "").set("aria-hidden", "true")).add(part("span", FAR).say(says)).say(bare))
                    }
                };
            }
            shell
        });
        words.chain(quotes).collect()
    }

    fn drawn_count(&self) -> usize {
        self.text.as_ref().map_or(0, Strs::len) + self.news.as_ref().map_or(0, Strs::len) + self.quotes.as_ref().map_or(0, Rows::len)
    }

    pub fn own_order(&self, plan: &Plan) -> Vec<(usize, bool)> {
        let drawn = self.drawn_count();
        plan.order().into_iter().filter(|(at, _)| *at >= drawn).map(|(at, twin)| (at - drawn, twin)).collect()
    }

    fn pause_key(&self) -> Part<N> {
        part("label", "ot-mq-key")
            .add(part("input", "").set("type", "checkbox").set("aria-label", self.pause_text.clone().unwrap_or_else(|| "Pause the motion".into())).when(self.playing == Some(false), "checked", "").set("data-mq-do", "pause"))
            .add(Kid::from(Visual::from(icons::pause())))
            .add(Kid::from(Visual::from(icons::play())))
    }

    pub fn draw(mut self, plan: &Plan, hand: Option<(Pull, String)>) -> Part<N> {
        let mut ink = Ink::default();
        let pull = hand.as_ref().map(|(pull, _)| *pull);
        let mut own = std::mem::take(&mut self.kids).into_iter();
        let drawn = self.drawn_count();
        let upright = self.upright();
        let shape = self.shape();
        let path = self.path();
        let steps = self.has("steps");
        let mut words: Vec<&'static str> = Vec::new();
        let mut seen = vec![false; plan.sizes.len()];
        let mut lanes: Vec<Part<N>> = Vec::new();
        for (at, lane) in plan.lanes.iter().enumerate() {
            let mut rounds: Vec<Round<N>> = Vec::new();
            for round in 0..lane.rounds {
                let twin = round > 0 || lane.items.first().is_some_and(|first| seen[*first]);
                let mut made: Vec<Option<Part<N>>> = self.drawn_items().into_iter().map(Some).collect();
                let mut kids: Vec<Kid<N>> = Vec::new();
                for item in &lane.items {
                    let kid = if *item < drawn { made[*item].take().map(Kid::Part) } else { own.next().map(Kid::Own) };
                    let Some(kid) = kid else { continue };
                    let kid = match &self.item_class {
                        Some(class) if path.is_none() && !steps => Kid::Part(part("div", class.clone()).add(kid)),
                        _ => kid,
                    };
                    kids.push(kid);
                    if path.is_none() && !steps {
                        kids.extend(self.separator().map(|mark| {
                            ink.want("between");
                            Kid::Part(mark)
                        }));
                    }
                }
                rounds.push((twin, kids));
            }
            for item in &lane.items {
                seen[*item] = true;
            }
            let pace = above(self.seconds, 0.2, 3600.0).unwrap_or_else(|| self.swift(lane.long)) * if plan.lanes.len() > 1 && !self.has("together") { [1.0, 1.24, 0.86, 1.12][at % 4] } else { 1.0 };
            let odd = plan.lanes.len() > 1 && !self.has("together") && at % 2 == 1;
            let going = Going { at, pace, back: self.turned() != odd, hand: pull.is_some() };
            lanes.push(if steps {
                self.stepping(rounds, &mut ink)
            } else if let Some(shape) = path {
                self.along(shape, lane, rounds, going, &mut ink)
            } else {
                self.running(lane, rounds, going, &mut ink)
            });
        }
        if upright {
            words.push("upright");
            ink.want("upright");
        }
        for word in ["pause", "lift", "dim", "gray", "scroll", "drag", "arrows", "ticker", "band", "lines", "fade", "soften", "alternate"] {
            if self.has(word) {
                words.push(word);
                ink.want(if word == "alternate" { "swing" } else { word });
            }
        }
        if self.has("reverse") && shape == Some("recede") {
            words.push("reverse");
        }
        if let Some(shape) = shape {
            words.push(shape);
            ink.want(shape);
        }
        if self.playing == Some(false) {
            words.push("off");
            ink.want("off");
        }
        if let Some(pull) = pull {
            ink.want("hand");
            words.extend(pull.pressed().then_some("pressed"));
            words.extend(pull.pulled().then_some("pulled"));
        }
        if self.text.is_some() || self.news.is_some() {
            ink.want("words");
        }
        if self.quotes.is_some() {
            ink.want("quotes");
        }
        let (paint, framed) = self.frame();
        if framed && !self.has("ticker") {
            words.push("framed");
            ink.want("framed");
        }
        let keyed = self.has("control");
        if keyed {
            ink.want("key");
        }
        let many = plan.lanes.len() > 1;
        let boxed = upright || many || matches!(shape, Some("tilt" | "recede" | "circle" | "ring"));
        if keyed && !boxed {
            words.push("keyed");
        }
        let solo = lanes.len() == 1 && !keyed && !self.has("arrows") && !self.has("ticker") && !self.has("soften") && !self.has("alternate") && !upright && self.onloop.is_none() && pull.is_none() && !steps && path.is_none() && !matches!(shape, Some("recede" | "tilt" | "diagonal"));
        let mut grid = "";
        if many && path.is_none() && shape != Some("cross") {
            grid = if upright { "ot-mq-columns" } else { "ot-mq-rows" };
            ink.want(if upright { "columns" } else { "rows" });
            if upright {
                let count = plan.lanes.len();
                ink.rule(format!(".ot-mq-w{count}{{grid-template-columns:repeat({count},minmax(11rem,1fr))}}"));
            }
        }
        let columns = if grid == "ot-mq-columns" { format!("ot-mq-w{}", plan.lanes.len()) } else { String::new() };
        let tall = if upright || matches!(shape, Some("tilt" | "wave" | "arc" | "bowl" | "focus" | "ring")) || path.is_some() && shape != Some("circle") {
            let high = self.tall_px();
            ink.rule(format!(".ot-mq-high{high:.0}{{height:{high:.0}px}}"));
            format!("ot-mq-tall ot-mq-high{high:.0}")
        } else {
            String::new()
        };
        if let Some(angle) = above(self.angle, -80.0, 80.0) {
            let turn = angle.clamp(-48.0, 48.0);
            ink.rule(format!(".ot-mq-a{0}{{--mq-lean:{angle}deg;--mq-turn:{turn}deg;--mq-far:{1:.0}%}}", css::named(angle), css::far(turn) * 101.0));
        }
        let leaning = above(self.angle, -80.0, 80.0).map(|angle| format!("ot-mq-a{}", css::named(angle))).unwrap_or_default();
        let edge = above(self.edge, 0.0, 50.0).map(|edge| {
            ink.rule(format!(".ot-mq.ot-mq.ot-mq-e{0}{{--mq-e:{edge}%}}", css::named(edge)));
            format!("ot-mq-e{}", css::named(edge))
        });
        let size = if self.has("band") {
            let size = self.letters();
            ink.rule(format!(".ot-mq-z{size:.0}{{--mq-size:{size:.0}px}}"));
            format!("ot-mq-z{size:.0}")
        } else {
            String::new()
        };
        let colored = keyed || self.has("arrows") || self.has("lines") || shape == Some("circle");
        let class = self.look.finish(&cx(&[
            "ot-mq group/marquee relative",
            if boxed && (many || shape == Some("circle")) { "" } else { "flex" },
            "w-full min-w-0",
            if solo { "ot-mq-l" } else { "" },
            if shape == Some("tilt") { "" } else { grid },
            if shape == Some("tilt") { "" } else { &columns },
            &tall,
            &leaning,
            edge.as_deref().unwrap_or_default(),
            &size,
            if grid.is_empty() { "" } else { self.look.pick(APART) },
            if colored { css::LINES } else { "" },
            &paint,
        ]));
        let edges = word(&self.edges, &["left", "right"]);
        let name = self.label.take();
        let mut root = part("div", class)
            .put("id", self.look.id.take())
            .set("role", "marquee")
            .put("aria-label", name)
            .put("data-mq", (!words.is_empty()).then(|| words.join(" ")))
            .put("data-mq-edge", edges.map(Into::into));
        root.main = true;
        if self.has("arrows") && pull.is_some() {
            root = root.add(self.arrow(false, upright));
        }
        if let Some(live) = self.live.take() {
            let paint = if self.look.color.is_some() || self.look.variant.is_none() { calm(self.look.tone_or(Color::Danger).solid) } else { String::new() };
            root = root.add(part("span", cx(&["ot-mq-live", &paint])).add(part("i", "").set("aria-hidden", "true")).say(live));
        }
        root = match shape {
            Some("tilt") => root.add(part("div", cx(&["ot-mq-wall", grid, &columns, self.look.pick(APART)])).all(lanes)),
            Some("recede") => root.add(part("div", "ot-mq-deep").all(lanes)),
            _ if solo => {
                let lane = lanes.pop();
                root.all(lane.into_iter().flat_map(|lane| lane.kids))
            }
            _ => root.all(lanes),
        };
        root = root.all(self.hub.take().map(|hub| part("div", "ot-mq-hub").add(Kid::Own(hub))));
        if self.has("soften") {
            root = root.all(["left", "right"].map(|side| part("i", "ot-mq-haze").set("data-side", side).set("aria-hidden", "true")));
        }
        if self.has("arrows") && pull.is_some() {
            root = root.add(self.arrow(true, upright));
        }
        if keyed {
            root = root.add(self.pause_key());
        }
        if let Some(lane) = plan.lanes.first().filter(|_| self.onloop.is_some()) {
            ink.want("clock");
            let pace = above(self.seconds, 0.2, 3600.0).unwrap_or_else(|| self.swift(lane.long));
            ink.rule(css::pace(pace));
            root = root.add(part("i", format!("ot-mq-clock ot-mq-d{}", css::named(pace))).set("aria-hidden", "true").set("data-mq-do", "loop"));
        }
        if self.old() {
            ink.rule(MARQUEE_CSS.into());
        }
        if let Some(mark) = self.hollow() {
            ink.rule(format!(".ot-mq-word[data-hollow={mark}]{{filter:url(#{mark})}}"));
            let thick = if self.letters() > 150.0 { "2" } else { "1" };
            let fat = part("feMorphology", "").set("in", "SourceGraphic").set("operator", "dilate").set("radius", thick).set("result", "fat");
            let rim = part("feComposite", "").set("in", "fat").set("in2", "SourceGraphic").set("operator", "out");
            let filter = part("filter", "").set("id", mark).set("color-interpolation-filters", "sRGB").add(fat).add(rim);
            root = root.add(part("svg", "absolute").set("aria-hidden", "true").set("width", "0").set("height", "0").add(filter));
        }
        let root = root.add(part("style", "").say(css::sheet(&ink.names, &ink.rules)));
        match hand {
            Some((pull, mark)) => root.also(&format!("ot-mq-u{mark}")).add(part("style", "").say(format!(".ot-mq-u{mark} .ot-mq-hand{{--mq-x:{:.1}px}}", pull.at()))),
            None => root,
        }
    }

    fn arrow(&self, next: bool, upright: bool) -> Part<N> {
        let icon = match (next, upright) {
            (false, false) => icons::chevron_left(),
            (true, false) => icons::chevron_right(),
            (false, true) => icons::chevron_up(),
            (true, true) => icons::chevron_down(),
        };
        part("button", cx(&["ot-mq-arrow", FOCUS_RING]))
            .set("type", "button")
            .set("aria-label", if next { "Next" } else { "Previous" })
            .set("data-mq-do", if next { "next" } else { "back" })
            .add(Kid::from(Visual::from(icon)))
    }

    fn stepping(&self, rounds: Vec<Round<N>>, ink: &mut Ink) -> Part<N> {
        ink.want("steps");
        let hold = above(self.hold, 0.2, 60.0).unwrap_or(if self.has("slow") { 4.0 } else if self.has("fast") { 1.4 } else { 2.4 });
        let kids: Vec<Kid<N>> = rounds.into_iter().flat_map(|(_, kids)| kids).collect();
        let count = kids.len();
        let side = !(self.has("up") || self.has("down") || self.has("vertical"));
        let shell = part("div", format!("ot-mq-one ot-mq-n{count}h{}", css::named(hold))).when(side, "data-mq-x", "");
        if count > 1 {
            let whole = count as f64 * (hold + SLIDE);
            ink.rule(css::step(count, hold, SLIDE));
            ink.rule(format!(".ot-mq-n{count}h{0}{{--mq-d:{whole:.2}s;--mq-step:ot-mq-s{count}-{0}}}", css::named(hold)));
            for at in 0..count {
                let wait = at as f64 * (hold + SLIDE) - SLIDE;
                ink.rule(format!("CALM{{.ot-mq-n{count}h{}>:nth-child({}){{animation-delay:{wait:.2}s}}}}", css::named(hold), at + 1));
            }
        }
        let back = self.has("down") || side && self.has("reverse");
        if back {
            ink.rule(".ot-mq-one[data-mq-back]>*{--mq-ty:-100%}.ot-mq-one[data-mq-back][data-mq-x]>*{--mq-tx:-100%;--mq-ty:0}".into());
        }
        shell.when(back, "data-mq-back", "").all(kids.into_iter().map(|kid| part("div", self.item_class.clone().unwrap_or_default()).add(kid)))
    }

    fn along(&self, shape: &'static str, lane: &Lane, rounds: Vec<Round<N>>, going: Going, ink: &mut Ink) -> Part<N> {
        ink.want("path");
        let Going { at, pace, back, .. } = going;
        let long = lane.long.round();
        let many = rounds.iter().map(|(_, kids)| kids.len()).sum::<usize>().max(1);
        let pace = if shape == "circle" { above(self.seconds, 0.2, 3600.0).unwrap_or(if self.has("slow") { 60.0 } else if self.has("fast") { 14.0 } else { 30.0 }) * (1.0 + at as f64 * 0.35) } else { pace };
        ink.rule(css::pace(pace));
        for step in 0..many {
            ink.rule(format!(".ot-mq-i{step}{{--i:{step}}}"));
        }
        let class = format!("ot-mq-p ot-mq-n{many} ot-mq-d{}", css::named(pace));
        ink.rule(format!(".ot-mq-n{many}{{--mq-n:{many}}}"));
        let mut items = Vec::new();
        for (twin, kids) in rounds {
            for kid in kids {
                let class = cx(&["ot-mq-i", &format!("ot-mq-i{}", items.len()), self.item_class.as_deref().unwrap_or_default()]);
                items.push(part("div", class).when(twin, "aria-hidden", "true").add(kid));
            }
        }
        let way = if back { "reverse" } else { "normal" };
        let extra = match shape {
            "ring" => {
                let around = (long / std::f64::consts::TAU).max(120.0);
                ink.rule(format!(".ot-mq-r{around:.0}{{--mq-r:{around:.0}px}}"));
                let spin = part("div", "ot-mq-spin").all(items);
                return part("div", format!("{class} ot-mq-r{around:.0}")).when(back, "data-mq-back", "").add(part("div", "ot-mq-turn").add(spin));
            }
            "circle" => {
                let reach = 42.0 - at as f64 * 14.0;
                ink.rule(format!(".ot-mq-o{at}{{--mq-r:{reach}cqw}}"));
                format!("ot-mq-o{at}")
            }
            "wave" => {
                let bumps = (long / 640.0).round().max(1.0);
                ink.rule(css::line(long));
                ink.rule(css::WAVE.into());
                ink.rule(format!(
                    "CALM{{.ot-mq-m{long:.0}wave{way}>.ot-mq-i{{animation-name:ot-mq-go{long:.0},ot-mq-bob,ot-mq-sway;animation-duration:var(--mq-d),calc(var(--mq-d)/{0}),calc(var(--mq-d)/{0});animation-timing-function:linear,ease-in-out,ease-in-out;animation-direction:{way},alternate,alternate;animation-delay:calc(var(--mq-d)*var(--i)/var(--mq-n)*-1),calc(var(--mq-d)*var(--i)/var(--mq-n)*-1),calc(var(--mq-d)*(var(--i)/var(--mq-n) + {1:.5})*-1)}}}}",
                    bumps * 2.0,
                    0.25 / bumps
                ));
                format!("ot-mq-m{long:.0}wave{way}")
            }
            _ => {
                let moves = if shape == "focus" { "ot-mq-near".into() } else { format!("ot-mq-{shape}") };
                ink.rule(css::line(long));
                ink.rule(if shape == "focus" { css::focus(long) } else { css::arc(long, shape == "bowl") });
                ink.rule(format!("CALM{{.ot-mq-m{long:.0}{shape}{way}>.ot-mq-i{{animation-name:ot-mq-go{long:.0},{moves}{long:.0};animation-direction:{way}}}}}"));
                format!("ot-mq-m{long:.0}{shape}{way}")
            }
        };
        part("div", format!("{class} {extra}")).when(back, "data-mq-back", "").all(items)
    }

    fn running(&self, lane: &Lane, rounds: Vec<Round<N>>, going: Going, ink: &mut Ink) -> Part<N> {
        ink.want("run");
        let Going { at, pace, back, hand } = going;
        let upright = self.upright();
        let spare = if self.old() { lane.rounds / 2 } else { self.spare() };
        let count = lane.rounds;
        let swing = self.has("alternate");
        let pace = if swing { above(self.seconds, 0.2, 3600.0).unwrap_or_else(|| self.swift(lane.long) * 0.8) } else { pace };
        ink.rule(css::pace(pace));
        let shifts = if swing { String::new() } else { css::counted(count, spare, upright) };
        if !swing {
            ink.rule(css::copies(count, spare, upright));
        }
        let gap = match above(self.gap, 0.0, 400.0) {
            Some(gap) => {
                ink.rule(format!(".ot-mq-{0}{1}{{gap:{gap}px;padding-{2}:{gap}px}}", if upright { "v" } else { "s" }, css::named(gap), if upright { "bottom" } else { "right" }));
                format!("ot-mq-{}{}", if upright { "v" } else { "s" }, css::named(gap))
            }
            None => self.look.pick(if upright { TALL_GAPS } else { GAPS }).into(),
        };
        let group = crate::tw(&cx(&["ot-mq-g", &gap]), self.group_class.as_deref());
        let groups = rounds.into_iter().map(|(twin, kids)| part("div", group.clone()).when(twin, "aria-hidden", "true").when(twin, "data-mq-twin", "").all(kids));
        let paced = |pace: f64, ink: &mut Ink| {
            ink.rule(css::pace(pace));
            format!("ot-mq-d{}", css::named(pace))
        };
        let mut extras: Vec<String> = Vec::new();
        if back {
            ink.rule(".ot-mq .ot-mq-back{animation-direction:reverse}".into());
            extras.push("ot-mq-back".into());
        }
        let times = if self.has("once") { Some(1) } else { whole(self.times, 10_000) };
        if let Some(times) = times {
            ink.rule(format!(".ot-mq .ot-mq-x{times}{{animation-iteration-count:{times}}}"));
            extras.push(format!("ot-mq-x{times}"));
        }
        let wait = above(self.delay, -3600.0, 3600.0).unwrap_or(0.0) - if at > 0 && self.delay.is_none() { pace * 0.37 * at as f64 % pace } else { 0.0 };
        if wait != 0.0 {
            ink.rule(format!(".ot-mq .ot-mq-w{}s{{animation-delay:{wait:.1}s}}", css::named(wait)));
            extras.push(format!("ot-mq-w{}s", css::named(wait)));
        }
        let rate = above(self.rate, 0.0, 3.75);
        let base = if rate.is_some() { 4.0 } else { 1.0 };
        let paint = paced(pace * base, ink);
        let outer = !hand && rate.is_none() && !self.has("slower") && !self.has("faster");
        let quarters = rate.map_or(0, |rate| (rate * 4.0).round() as usize);
        let idle = rate.is_some() && quarters & 1 == 0;
        if idle {
            ink.rule(".ot-mq .ot-mq-idle{animation-play-state:paused}".into());
        }
        let track = crate::tw(&cx(&["ot-mq-t", if outer { &shifts } else { "" }, &paint, &extras.join(" "), if idle { "ot-mq-idle" } else { "" }]), self.track_class.as_deref());
        let mut made = part("div", track).all(groups);
        let mut wraps: Vec<Part<N>> = Vec::new();
        if rate.is_some() {
            ink.want("layers");
            for (bit, share) in [(2, 2.0), (4, 1.0), (8, 0.5)] {
                let class = cx(&["ot-mq-v", &paced(pace * share, ink), if back { "ot-mq-back" } else { "" }]);
                wraps.push(part("div", class).when(quarters & bit == 0, "data-off", ""));
            }
        }
        if self.has("slower") || self.has("faster") {
            ink.want("layers");
            ink.want("hover");
            let slower = self.has("slower");
            if slower != back {
                ink.rule(".ot-mq .ot-mq-back{animation-direction:reverse}".into());
            }
            let class = cx(&["ot-mq-v ot-mq-hover", &paced(if slower { pace / 0.7 } else { pace / 1.6 }, ink), if slower != back { "ot-mq-back" } else { "" }]);
            wraps.push(part("div", class));
        }
        if hand {
            wraps.push(part("div", "ot-mq-hand"));
        }
        let last = wraps.len();
        for (step, wrap) in wraps.into_iter().enumerate() {
            let wrap = wrap.add(made);
            made = if step + 1 == last { wrap.also(&shifts) } else { wrap };
        }
        let fill = if self.shape() == Some("cross") { calm(if at == 0 { self.look.tone_or(Color::Primary).solid } else { Color::Default.tone().solid }) } else { String::new() };
        part("div", cx(&["ot-mq-l", &fill])).when(upright, "data-mq-y", "").add(made)
    }

    pub fn reach(&self) -> f64 {
        above(self.slot, 8.0, 2000.0).unwrap_or(320.0)
    }

    pub fn stands(&self) -> bool {
        self.upright()
    }
}

impl<N> Part<N> {
    fn also(mut self, class: &str) -> Self {
        if let Some((_, own)) = self.attrs.iter_mut().find(|(name, _)| *name == "class") {
            own.push(' ');
            own.push_str(class);
        }
        self
    }
}

#[macro_export]
macro_rules! marquee {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__flow!(@bind $p $a $b $o) };
    ($($t:tt)*) => { $crate::__go!(@start marquee Marquee; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __flow {
    (@bind $p:ident $a:tt [] $o:tt) => { $crate::__flow!(@hand $p $a [] $o) };
    (@bind $p:ident $a:tt [$b:expr] $o:tt) => {{
        let __playing: State<bool> = $b;
        $p.playing = ::core::option::Option::Some(__playing.get());
        $crate::__flow!(@hand $p $a [__playing] $o)
    }};
    (@hand $p:ident $a:tt $b:tt []) => { $crate::__flow!(@draw $p $a $b []) };
    (@hand $p:ident $a:tt $b:tt [(drag) $($o:tt)*]) => { $crate::__flow!(@pull $p $a $b) };
    (@hand $p:ident $a:tt $b:tt [(arrows) $($o:tt)*]) => { $crate::__flow!(@pull $p $a $b) };
    (@hand $p:ident $a:tt $b:tt [$x:tt $($o:tt)*]) => { $crate::__flow!(@hand $p $a $b [$($o)*]) };
    (@pull $p:ident $a:tt $b:tt) => {{
        let __pull: State<$crate::kit::flow::pull::Pull> = state(::core::default::Default::default());
        let __mark = uid();
        $crate::__flow!(@draw $p $a $b [__pull __mark])
    }};
    (@draw $p:ident [$($a:tt)*] [$($b:ident)?] [$($pull:ident $mark:ident)?]) => {{
        fn __flat(__node: Node, __all: &mut ::std::vec::Vec<Node>) {
            match __node {
                Node::Fragment(__kids) => __kids.into_iter().for_each(|__kid| __flat(__kid, __all)),
                __node => __all.push(__node),
            }
        }
        fn __twin(__node: Node, __copy: bool) -> (Node, bool) {
            match __node {
                Node::Element { tag: __tag, attrs: __attrs, children: __kids } => {
                    let mut __live = __attrs.iter().any(|__attr| matches!(__attr.value, ::otttter::Value::Handler(_)));
                    let __stops = $crate::kit::flow::plan::stops(__tag, __attrs.iter().any(|__attr| __attr.name == "href"));
                    let mut __mine: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().filter(|__attr| !__copy || !$crate::kit::flow::plan::ONCE.contains(&__attr.name)).collect();
                    if __tag == "img" {
                        __mine.retain(|__attr| __attr.name != "loading");
                        __mine.push(::otttter::Attr { name: "loading", value: ::otttter::Value::Text("eager".into()) });
                        if !__mine.iter().any(|__attr| __attr.name == "fetchpriority") {
                            __mine.push(::otttter::Attr { name: "fetchpriority", value: ::otttter::Value::Text("low".into()) });
                        }
                    }
                    if __copy && (__stops || __mine.iter().any(|__attr| __attr.name == "tabindex")) {
                        __mine.retain(|__attr| __attr.name != "tabindex");
                        __mine.push(::otttter::Attr { name: "tabindex", value: ::otttter::Value::Text("-1".into()) });
                        __live = true;
                    }
                    let __kids = __kids.into_iter().map(|__kid| { let (__kid, __more) = __twin(__kid, __copy); __live |= __more; __kid }).collect();
                    (Node::element(__tag, __mine, __kids), __live)
                }
                Node::Fragment(__kids) => {
                    let mut __live = false;
                    let __kids = __kids.into_iter().map(|__kid| { let (__kid, __more) = __twin(__kid, __copy); __live |= __more; __kid }).collect();
                    (Node::Fragment(__kids), __live)
                }
                Node::Kept(__node) => __twin(::core::clone::Clone::clone(&*__node), __copy),
                __node => (__node, false),
            }
        }
        $p.ready();
        let mut __items: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        ::std::mem::take(&mut $p.kids).into_iter().for_each(|__kid| __flat(__kid, &mut __items));
        let __plan = $p.plan(&__items.iter().map(|__item| $crate::kit::flow::size::measure(&__item.to_string())).collect::<::std::vec::Vec<$crate::kit::flow::size::Room>>());
        let mut __twins: ::std::vec::Vec<::core::option::Option<(Node, bool)>> = __items.iter().map(|_| ::core::option::Option::None).collect();
        let mut __live = false;
        let __order = $p.own_order(&__plan);
        $p.kids = __order.into_iter().map(|(__at, __copy)| {
            if !__copy {
                return __twin(::core::clone::Clone::clone(&__items[__at]), false).0;
            }
            let (__node, __acts) = __twins[__at].get_or_insert_with(|| __twin(::core::clone::Clone::clone(&__items[__at]), true));
            __live |= *__acts;
            ::core::clone::Clone::clone(&*__node)
        }).collect();
        let __loops = $p.onloop.take();
        if __loops.is_some() {
            $p.onloop = ::core::option::Option::Some(::std::rc::Rc::new(|| {}));
        }
        let mut __own: ::std::vec::Vec<::otttter::Attr> = match div![$($a)*] { Node::Element { attrs: __attrs, .. } => __attrs, _ => ::std::vec::Vec::new() };
        let __hand: ::core::option::Option<($crate::kit::flow::pull::Pull, ::std::string::String)> = $crate::__flow!(@now $($pull $mark)?);
        $(
            let __step = $p.reach();
            __own.extend($crate::__flow!(@events $pull $p));
        )?
        $crate::kit::badge::build(
            $p.draw(&__plan, __hand),
            &mut |__tag, __attrs, __kids, __main| {
                let __does = __attrs.iter().find(|(__name, _)| *__name == "data-mq-do").map(|(_, __value)| __value.clone());
                let mut __mine: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::with_capacity(__attrs.len() + 1);
                for (__name, __value) in __attrs {
                    match __name {
                        "data-mq-do" => {}
                        "data-mq-twin" => if !__live { __mine.push(::otttter::Attr { name: "inert", value: ::otttter::Value::Bool(true) }) },
                        _ => __mine.push(::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }),
                    }
                }
                match __does.as_deref() {
                    ::core::option::Option::Some("loop") => if let ::core::option::Option::Some(__bell) = &__loops {
                        let __bell = ::std::rc::Rc::clone(__bell);
                        __mine.push(::otttter::Attr { name: "animationiteration", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __bell())) });
                    },
                    $(::core::option::Option::Some("pause") => {
                        let __playing = $b;
                        __mine.retain(|__attr| __attr.name != "checked");
                        __mine.push(::otttter::Attr { name: "checked", value: ::otttter::Value::Bool(!__playing.get()) });
                        __mine.push(::otttter::Attr { name: "change", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| __playing.set(!__event.checked))) });
                    },)?
                    $(::core::option::Option::Some(__way @ ("next" | "back")) => {
                        let (__pull, __by) = ($pull, if __way == "next" { -__step } else { __step });
                        __mine.push(::otttter::Attr { name: "click", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __pull.update(|__now| __now.nudge(__by)))) });
                    },)?
                    _ => {}
                }
                let __node = Node::element(__tag, __mine, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
    (@now) => { ::core::option::Option::None };
    (@now $pull:ident $mark:ident) => { ::core::option::Option::Some(($pull.get(), $mark)) };
    (@events $pull:ident $p:ident) => {{
        let (__hold, __drag, __upright) = ($pull, $p.look.has("drag"), $p.stands());
        let __on = |__name: &'static str, __run: ::std::rc::Rc<dyn ::core::ops::Fn(::otttter::Event)>| ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| __run(__event))) };
        let __place = move |__event: &::otttter::Event| if __upright { __event.y } else { __event.x };
        let mut __all: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::new();
        if __drag {
            __all.push(__on("pointerdown", ::std::rc::Rc::new(move |__event| if __event.button == 0 { __hold.update(|__now| __now.press(__place(&__event))) })));
            __all.push(__on("pointermove", ::std::rc::Rc::new(move |__event| {
                if !__hold.get().pressed() {
                    return;
                }
                __hold.update(|__now| if __event.buttons == 0 { __now.release() } else { __now.follow(__place(&__event)) });
                let __stamp = __hold.get().stamp();
                timer::after(90, move || if __hold.get().stamp() == __stamp && __hold.get().pressed() { __hold.update(|__now| __now.rest()) });
            })));
            for __name in ["pointerup", "pointercancel"] {
                __all.push(__on(__name, ::std::rc::Rc::new(move |_| if __hold.get().pressed() { __hold.update(|__now| __now.release()) })));
            }
        }
        __all
    }};
}
