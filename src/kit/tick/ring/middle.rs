use super::draw::Now;
use super::shape::{breadth, fit, Row};
use super::Gauge;
use crate::icons;
use crate::kit::cx;
use crate::kit::tick::badge::count::clock;
use crate::kit::tick::pace::draw::{number, reading, trended, Rules, Trend, CROSS, DOWN, HOLD, TICK, UP};
use crate::kit::tick::pace::paint::short;
use crate::kit::tick::pace::read::{self, lasting, percent, Phase};
use crate::kit::tick::stat::meter::Amount;
use crate::kit::tick::{part, Act, Kid, Part};

const WAYS: [(&str, &str); 8] = [("N", "north"), ("NE", "north-east"), ("E", "east"), ("SE", "south-east"), ("S", "south"), ("SW", "south-west"), ("W", "west"), ("NW", "north-west")];

const NOTES: [f64; 5] = [10.0, 10.0, 10.5, 12.0, 14.0];

#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub radius: f64,
    pub floor: Option<f64>,
    pub most: f64,
    pub side: f64,
}

impl Room {
    pub fn round(radius: f64, most: f64) -> Room {
        Room { radius, floor: None, most, side: radius }
    }
}

struct Line<N> {
    row: Row,
    seen: Part<N>,
}

fn small<N>(text: &str) -> Part<N> {
    part("small", "").say(text)
}

fn cut(text: &str) -> (&str, &str, &str) {
    let from = text.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    let to = text.rfind(|c: char| c.is_ascii_digit()).map_or(text.len(), |at| at + 1);
    (&text[..from], &text[from..to], &text[to..])
}

impl<N> Gauge<N> {
    pub fn shows(&self) -> Vec<String> {
        let one = |word: &str| vec![word.to_string()];
        match &self.show {
            Some(show) => show.split([' ', ',', '+', '|']).map(|word| word.trim().to_ascii_lowercase()).filter(|word| !word.is_empty()).collect(),
            None if self.has("bare") || matches!(self.form(), "pie" | "rings") || !self.kids.is_empty() => Vec::new(),
            None if self.timed() => one("left"),
            None if self.has("compass") || self.has("speedometer") || self.has("score") || self.unit.is_some() || self.currency.is_some() || self.min.is_some() || self.parts.is_some() => one("value"),
            None => one("percent"),
        }
    }

    pub fn figure(&self, now: &Now, kind: &str) -> Option<String> {
        let value = now.value.unwrap_or(now.scale.low);
        Some(match kind {
            "percent" => percent(now.share, &now.format),
            "value" if self.has("compass") => format!("{}\u{b0}", crate::kit::number(value.rem_euclid(360.0).round())),
            "value" => now.format.write(self.parts.as_ref().map_or(value, |parts| parts.0.iter().map(|part| part.value()).sum())),
            "of" => read::out_of(value, now.scale.high, &now.format, self.of_text.as_deref().unwrap_or("of")),
            "left" => match self.left {
                Some(left) => clock(left as i64).shown,
                None => format!("{} {}", now.format.write((now.scale.high - value).max(0.0)), self.left_text.as_deref().unwrap_or("left")),
            },
            "change" => trended(&Amount::Number(value - number(self.before)?), &now.format).text,
            _ => return None,
        })
    }

    pub fn state_text(&self, phase: Phase) -> String {
        let own = match phase {
            Phase::Wait => &self.waiting_text,
            Phase::Pause => &self.paused_text,
            Phase::Fail => &self.failed_text,
            Phase::Done => &self.done_text,
            _ => &None,
        };
        own.clone().unwrap_or_else(|| phase.word().into())
    }

    fn word(&self, now: &Now) -> Option<String> {
        if self.has("compass") {
            let way = WAYS[(now.value?.rem_euclid(360.0) / 45.0).round() as usize % 8];
            return Some(way.0.into());
        }
        now.word.clone()
    }

    fn trending(&self, now: &Now) -> Option<Trend> {
        if let Some(own) = &self.trend {
            return Some(trended(own, &now.format));
        }
        let gap = now.value? - number(self.before)?;
        self.shows().iter().any(|show| show == "change").then(|| trended(&Amount::Number(gap), &now.format))
    }

    pub fn said(&self, now: &Now) -> String {
        let main = self.text.clone().or_else(|| self.time.map(|time| lasting(time.get()))).unwrap_or_else(|| {
            let shows = self.shows();
            shows.iter().find_map(|show| self.figure(now, show)).unwrap_or_else(|| percent(now.share, &now.format))
        });
        let way = now.value.filter(|_| self.has("compass")).map(|value| WAYS[(value.rem_euclid(360.0) / 45.0).round() as usize % 8].1.to_string());
        let target = number(self.target).map(|target| self.target_text.clone().unwrap_or_else(|| format!("Target {}", now.format.write(target))));
        [Some(main), way, now.word.clone(), Some(self.state_text(now.phase)), target].into_iter().flatten().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(", ")
    }

    pub fn sign(phase: Phase) -> Option<Part<N>> {
        let (name, art) = match phase {
            Phase::Done => ("done", TICK),
            Phase::Fail => ("fail", CROSS),
            Phase::Pause => ("pause", HOLD),
            _ => return None,
        };
        Some(part("span", "ot-gg-tick").set("data-gg-sign", name).key(name).add(Kid::Draw(art.into())))
    }

    fn buttons(&self, now: &Now) -> Option<Part<N>> {
        if !self.has("controls") {
            return None;
        }
        let name = self.label.clone().unwrap_or_default();
        let one = |act: &'static str, text: &Option<String>, usual: &str, art: crate::Visual| {
            let text = text.clone().unwrap_or_else(|| usual.into());
            part("button", "ot-gg-btn").set("type", "button").set("aria-label", cx(&[&text, &name])).set("title", text).on("click", Act::Down(act.into())).key(act).add(part("span", "contents").set("aria-hidden", "true").add(Kid::from(art)))
        };
        let main = match (now.phase, self.running) {
            (Phase::Done, _) => None,
            (_, Some(true)) => Some(one("pause", &self.pause_text, "Pause", icons::pause().into())),
            _ => Some(one("start", &self.start_text, "Start", icons::play().into())),
        };
        Some(part("span", "ot-gg-btns").all(main).add(one("reset", &self.reset_text, "Start again", icons::rotate_ccw().into())))
    }

    pub fn least(&self) -> f64 {
        NOTES[self.place()] / self.pixels() * 100.0
    }

    fn count(&self, class: String, text: &str, rolls: bool) -> (Part<N>, f64) {
        let (before, digits, after) = cut(text);
        let wide = breadth(before.trim()) * 0.62 + breadth(digits) + breadth(after.trim()) * 0.62;
        let line = part("span", class);
        let rolled = if rolls { reading(text, ["ot-gg-roll", "ot-gg-d", "ot-gg-s"]) } else { None };
        let line = match rolled {
            Some(mut rolled) => {
                rolled.seen.kids = rolled.seen.kids.into_iter().map(|kid| match kid {
                    Kid::Text(text) => Kid::Part(small(text.trim())),
                    other => other,
                }).collect();
                line.add(rolled.seen)
            }
            None => line.all((!before.trim().is_empty()).then(|| small(before.trim()))).add(part("span", "").say(digits)).all((!after.trim().is_empty()).then(|| small(after.trim()))),
        };
        (line, wide)
    }

    fn note(&self, class: &'static str, own: Option<&str>, text: String) -> Line<N> {
        Line { row: Row { wide: breadth(&text).min(5.6), scale: 0.42, least: self.least(), tall: 1.35 }, seen: part("span", crate::tw(class, own)).say(text) }
    }

    fn named(&self) -> Option<Line<N>> {
        self.label.clone().filter(|label| self.form() != "pie" && !label.trim().is_empty()).map(|label| self.note("ot-gg-note", self.label_class.as_deref(), label))
    }

    fn pressed(&self, now: &Now) -> Option<Line<N>> {
        self.buttons(now).map(|seen| Line { row: Row { wide: 2.4, scale: 0.0, least: 3000.0 / self.pixels(), tall: 1.2 }, seen })
    }

    fn close(&self, now: &Now) -> Vec<Line<N>> {
        let mut lines: Vec<Line<N>> = Self::sign(now.phase).map(|sign| Line { row: Row { wide: 1.2, scale: 1.3, least: 0.0, tall: 1.1 }, seen: sign }).into_iter().collect();
        let state = self.state_text(now.phase);
        lines.extend(if state.is_empty() { self.named() } else { Some(self.note("ot-gg-word", None, state)) });
        lines.extend(self.pressed(now));
        lines
    }

    fn front(&self, now: &Now, held: bool, ended: bool, rules: &mut Rules) -> Vec<Line<N>> {
        let main = self.shows().into_iter().find(|show| show != "change").filter(|_| !held || self.show.is_some());
        let least = self.least();
        let mut lines: Vec<Line<N>> = Vec::new();
        let bare = self.has("bare");
        let note = |class: &'static str, own: Option<&str>, text: String| self.note(class, own, text);
        if let Some(icon) = self.icon.clone() {
            let alone = main.is_none() && self.text.is_none() && self.label.is_none();
            lines.push(Line { row: Row { wide: 1.0, scale: if alone { 1.5 } else { 0.72 }, least: least * 1.1, tall: 1.2 }, seen: part("span", "ot-gg-icon").when(alone, "data-gg-alone", "").add(Kid::from(icon)) });
        }
        lines.extend(self.above.clone().filter(|_| !bare).map(|above| note("ot-gg-note", None, above)));
        let class = crate::tw("ot-gg-num", self.text_class.as_deref());
        match now.phase {
            Phase::Busy | Phase::Wait => {}
            _ => {
                if let Some(text) = self.text.clone().filter(|_| !bare) {
                    lines.push(Line { row: Row { wide: breadth(&text), scale: 1.0, least: 0.0, tall: 1.0 }, seen: part("span", class).say(text) });
                } else if self.time.is_some() && main.as_deref() == Some("left") {
                    let long = number(self.time).is_some_and(|time| time > 60.0);
                    let digits = if long { lasting_wide(number(self.time).unwrap_or(0.0)) } else { 1.95 };
                    lines.push(Line { row: Row { wide: digits, scale: 1.0, least: 0.0, tall: 1.0 }, seen: part("span", cx(&["ot-gg-left", &class])).when(long, "data-gg-long", "").all(long.then(|| part("i", ""))) });
                } else if let Some(show) = &main {
                    let rolls = !self.has("still") && self.left.is_none();
                    let mut text = self.figure(now, show).unwrap_or_default();
                    let mut under = None;
                    if show == "of" {
                        let value = now.format.write(now.value.unwrap_or(now.scale.low));
                        let whole = now.format.write(now.scale.high);
                        let (_, _, unit) = cut(&value);
                        under = Some(format!("{} {whole}", self.of_text.as_deref().unwrap_or("of")));
                        text = value[..value.len() - unit.len()].to_string();
                    } else if self.left.is_none() {
                        let (_, _, after) = cut(&text);
                        if breadth(after.trim()) > 1.5 && !after.trim().starts_with('\u{b0}') {
                            under = Some(after.trim().to_string());
                            text = text[..text.len() - after.len()].to_string();
                        }
                    }
                    if rolls {
                        if let Some(rolled) = reading::<N>(&text, [""; 3]) {
                            rules.own("--gg-q0", rolled.value);
                            rules.own("--gg-by", rolled.by);
                        }
                    }
                    let (seen, wide) = self.count(class, &text, rolls);
                    lines.push(Line { row: Row { wide, scale: 1.0, least: 0.0, tall: 1.0 }, seen });
                    lines.extend(under.map(|under| note("ot-gg-unit", None, under)));
                }
            }
        }
        if !bare {
            let state = self.state_text(now.phase);
            if now.phase == Phase::Run || ended {
                lines.extend(self.word(now).map(|word| note("ot-gg-word", None, word)));
                lines.extend(self.trending(now).map(|trend| Line { row: Row { wide: breadth(&trend.text) + 1.0, scale: 0.4, least, tall: 1.35 }, seen: turned(&trend) }));
            } else if !state.is_empty() && !held {
                lines.push(note("ot-gg-word", None, state));
            }
            lines.extend(self.named().filter(|_| !held));
        }
        if held || self.has("controls") {
            lines = lines.into_iter().map(|line| Line { seen: line.seen.set("aria-hidden", "true"), ..line }).collect();
        }
        lines.extend(self.pressed(now).filter(|_| !ended));
        lines
    }

    fn stack(&self, class: &'static str, mut lines: Vec<Line<N>>, room: Room, sizes: [&'static str; 2], rules: &mut Rules) -> Option<Part<N>> {
        if !matches!(self.form(), "pie" | "thermo") {
            lines.retain(|line| line.row.scale != 0.42 || line.row.wide * line.row.least <= room.radius * 1.92);
        }
        if lines.is_empty() {
            return None;
        }
        let rows: Vec<Row> = lines.iter().map(|line| line.row).collect();
        let most = rows.iter().filter(|row| row.scale == 1.0).fold(room.most, |most, row| most.min(room.side * 2.0 / row.wide.max(0.1)));
        let size = fit(&rows, room.radius, room.floor, most);
        let alone = rows.iter().find(|row| row.scale >= 1.0).map_or(size, |row| fit(&[*row], room.radius, room.floor, most));
        rules.own(sizes[0], short(size));
        rules.own(sizes[1], short(alone));
        Some(part("span", class).key(class).all(lines.into_iter().map(|line| line.seen)))
    }

    pub fn middle(&mut self, now: &Now, room: Room, rules: &mut Rules) -> Option<Part<N>> {
        let kids = std::mem::take(&mut self.kids);
        let held = !kids.is_empty();
        let ended = matches!(now.phase, Phase::Done | Phase::Fail) && !(held || self.has("bare") || self.form() == "rings");
        if self.place() != self.step() {
            rules.own("--gg-l", format!("{}px", short(NOTES[self.place()])));
        }
        let front = self.front(now, held, ended, rules);
        let front = self.stack("ot-gg-now", front, room, ["--gg-fs", "--gg-f1"], rules).map(|front| front.when(ended, "data-gg-gone", ""));
        let close = if ended { self.stack("ot-gg-end", self.close(now), room, ["--gg-fe", "--gg-f2"], rules) } else { None };
        if front.is_none() && close.is_none() && !held {
            return None;
        }
        if let Some(floor) = room.floor {
            rules.own("--gg-floor", format!("{}%", short(50.0 - floor)));
        }
        let own = held.then(|| part("span", "ot-gg-kid").all(kids.into_iter().map(Kid::Own)));
        let hidden = !held && !self.has("controls");
        Some(part("span", crate::tw("ot-gg-mid", self.middle_class.as_deref())).when(hidden, "aria-hidden", "true").when(room.floor.is_some(), "data-gg-floor", "").all(own).all(front).all(close))
    }
}

fn lasting_wide(seconds: f64) -> f64 {
    let minutes = (seconds / 60.0).floor().max(0.0);
    breadth(&format!("{minutes}:00"))
}

fn turned<N>(trend: &Trend) -> Part<N> {
    let art = match trend.way {
        "up" => Some(UP),
        "down" => Some(DOWN),
        _ => None,
    };
    part("span", "ot-gg-trend").set("data-gg-way", trend.way).all(art.map(|art| Kid::Draw(art.into()))).add(part("span", "").say(trend.text.clone()))
}
