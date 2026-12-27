use super::paint::{self, short, Dye};
use super::read::{self, lasting, out_of, Phase, Scale, PALETTE};
use super::{renewed, Progressbar, MOVES, PLACES, SHAPES, SKINS};
use crate::kit::cx;
use crate::kit::tick::badge::count::clock;
use crate::kit::tick::stat::figure::{letters, Format};
use crate::kit::tick::stat::meter::Amount;
use crate::kit::tick::{pace_css as css, part, Act, Kid, Part};
use crate::look::short_hash;
use crate::{icons, Color, Num, Radius, Size, Variant, Visual};

pub const TICK: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M3.6 8.5l2.9 2.9 5.9-6.6\"/></svg>";
pub const CROSS: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.4\" stroke-linecap=\"round\"><path d=\"M4.7 4.7l6.6 6.6M11.3 4.7l-6.6 6.6\"/></svg>";
pub const HOLD: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.4\" stroke-linecap=\"round\"><path d=\"M5.4 4v8M10.6 4v8\"/></svg>";
const BOLT: &str = "<svg viewBox=\"0 0 16 16\" fill=\"currentColor\"><path d=\"M9.4 1.2L3.2 9.1h3.9l-.8 5.7 6.5-8.2H8.7z\"/></svg>";
pub const UP: &str ="<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M8 13V3.4M3.8 7.4L8 3.2l4.2 4.2\"/></svg>";
pub const DOWN: &str ="<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M8 3v9.6M3.8 8.6L8 12.8l4.2-4.2\"/></svg>";

pub fn number(value: Option<Num>) -> Option<f64> {
    value.map(Num::get).filter(|value| value.is_finite())
}

pub fn blend(stops: &[Dye], share: f64) -> Option<Dye> {
    let last = stops.len().checked_sub(1)?;
    let place = (share / 100.0).clamp(0.0, 1.0) * last as f64;
    let at = (place.floor() as usize).min(last.saturating_sub(1));
    Some(match stops.get(at + 1) {
        Some(next) => stops[at].mix(*next, place - at as f64),
        None => stops[at],
    })
}

pub fn curve(name: &str) -> Option<String> {
    let name = name.trim();
    let safe = name.len() < 400 && name.chars().all(|c| c.is_ascii_alphanumeric() || " .,()%-".contains(c)) && name.matches('(').count() == name.matches(')').count();
    match name.to_ascii_lowercase().as_str() {
        "spring" | "bounce" => Some(css::SPRING.into()),
        "linear" | "even" => Some("linear".into()),
        "ease" | "smooth" => Some("cubic-bezier(.4,0,.2,1)".into()),
        "out" | "expo" => Some(css::EXPO.into()),
        low if safe && ["cubic-bezier(", "linear(", "steps("].iter().any(|start| low.starts_with(start)) && low.ends_with(')') => Some(name.into()),
        _ => None,
    }
}

pub fn seconds(value: f64) -> f64 {
    (if value > 20.0 { value / 1000.0 } else { value }).clamp(0.0, 20.0)
}

pub fn amount(amount: &Amount, write: impl Fn(f64) -> String) -> String {
    match amount {
        Amount::Number(value) if value.is_finite() => write(*value),
        Amount::Number(_) => String::new(),
        Amount::Text(text) => text.clone(),
    }
}

#[derive(Default)]
pub struct Rules {
    own: String,
    rest: Vec<(String, String)>,
    narrow: Option<(f64, String)>,
}

impl Rules {
    pub fn own(&mut self, name: &str, value: impl AsRef<str>) {
        self.own.push_str(&format!("{name}:{};", value.as_ref()));
    }

    pub fn on(&mut self, place: &str, body: impl Into<String>) {
        self.rest.push((place.into(), body.into()));
    }

    pub fn nth(&mut self, list: &str, at: usize, body: impl Into<String>) {
        self.on(&format!("{list}>:nth-child({})", at + 1), body);
    }

    pub fn narrow(&mut self, below: f64, rules: String) {
        self.narrow = Some((below, rules));
    }

    pub fn sheet(self, root: &str) -> (String, String) {
        let all: String = self.rest.iter().map(|(one, body)| format!("{one}{body}")).collect();
        let small = self.narrow.map(|(below, rules)| format!("@container {root} (max-width:{}px){{{rules}}}", short(below))).unwrap_or_default();
        let key = short_hash(&format!("{}{all}{small}", self.own));
        let me = format!(".{root}[data-{}-k=\"{key}\"]", &root[3..]);
        let inner: String = self.rest.iter().map(|(one, body)| format!("{me} {one}{{{body}}}")).collect();
        let css = format!("@layer components{{.{root}.{root}{me}{{{}}}{inner}{}}}", self.own, small.replace('&', &me));
        (key, css)
    }
}

pub struct Reading<N> {
    pub value: String,
    pub by: String,
    pub seen: Part<N>,
}

pub fn reading<N>(text: &str, names: [&'static str; 3]) -> Option<Reading<N>> {
    let all: Vec<char> = text.chars().collect();
    let gap = |at: usize| matches!(all[at], '.' | ',' | ' ' | '\'' | '\u{a0}' | '\u{202f}' | '\u{2019}') && all.get(at + 1).is_some_and(char::is_ascii_digit);
    let from = all.iter().position(char::is_ascii_digit)?;
    let to = (from..all.len()).take_while(|at| all[*at].is_ascii_digit() || gap(*at)).last()? + 1;
    let digits = all[from..to].iter().filter(|one| one.is_ascii_digit()).count();
    if digits > 13 {
        return None;
    }
    let point = (from..to).rev().find(|at| matches!(all[*at], '.' | ',')).filter(|at| {
        let after = to - at - 1;
        let other = (from..*at).any(|one| matches!(all[one], '.' | ',') && all[one] != all[*at]);
        after != 3 || other || (*at == from + 1 && all[from] == '0')
    });
    let small = point.map_or(0, |at| to - at - 1);
    let mut left = digits;
    let row = (from..to).map(|at| {
        let letter = all[at];
        match letter.to_digit(10) {
            Some(digit) => {
                left -= 1;
                part("span", names[1]).set("data-n", digit.to_string()).set("data-p", left.to_string()).when(left > small, "data-lead", "").key(format!("d{}", left as i64 - small as i64))
            }
            None => part("span", names[2]).when(Some(at) != point, "data-lead", "").when(Some(at) != point, "data-p", &left.to_string()).key(format!("s{}", left as i64 - small as i64)).say(if letter == ' ' { '\u{a0}'.to_string() } else { letter.to_string() }),
        }
    });
    let row: Vec<Part<N>> = row.collect();
    let (before, after): (String, String) = (all[..from].iter().collect(), all[to..].iter().collect());
    let value: f64 = all[from..to].iter().enumerate().filter_map(|(at, one)| if Some(at + from) == point { Some('.') } else { one.is_ascii_digit().then_some(*one) }).collect::<String>().parse().ok()?;
    let seen = part("span", names[0]).key(format!("{before}|{after}")).all((!before.is_empty()).then(|| Kid::Text(before))).add(part("span", "").all(row)).all((!after.is_empty()).then(|| Kid::Text(after)));
    Some(Reading { value: value.to_string(), by: 10_f64.powi(small as i32).to_string(), seen })
}

pub struct Trend {
    pub way: &'static str,
    pub text: String,
}

pub fn trend<N>(trend: &Trend, class: &str) -> Part<N> {
    let art = match trend.way {
        "up" => Some(UP),
        "down" => Some(DOWN),
        _ => None,
    };
    part("span", class).set("data-pg-way", trend.way).all(art.map(|art| Kid::Draw(art.into()))).add(part("span", "").say(trend.text.clone()))
}

pub fn trended(one: &Amount, format: &Format) -> Trend {
    let (number, text) = match one {
        Amount::Number(value) => (*value, format.write(value.abs())),
        Amount::Text(text) => {
            let text = text.trim();
            (if text.starts_with(['-', '\u{2212}', '\u{2193}']) { -1.0 } else if text.starts_with(['+', '\u{2191}']) { 1.0 } else { 0.0 }, text.trim_start_matches(['+', '-', '\u{2212}', '\u{2191}', '\u{2193}']).trim().to_string())
        }
    };
    Trend { way: if number > 0.0 { "up" } else if number < 0.0 { "down" } else { "same" }, text }
}

pub struct Now {
    pub phase: Phase,
    pub scale: Scale,
    pub format: Format,
    pub value: Option<f64>,
    pub share: f64,
    pub dye: Dye,
    pub stops: Vec<Dye>,
    pub was: Option<String>,
    pub word: Option<String>,
}

impl<N> Progressbar<N> {
    fn first(&self, words: &[&'static str]) -> Option<&'static str> {
        words.iter().copied().find(|word| self.look.has(word))
    }

    fn paint(&self) -> Option<&'static str> {
        match self.look.variant {
            Some(Variant::Solid | Variant::Link) | None => self.colors.is_some().then_some("gradient").filter(|_| !self.look.has("shift")),
            Some(other) => Some(other.name()),
        }
    }

    fn now(&self) -> Now {
        let phase = self.phase();
        let scale = self.scale();
        let format = read::format(self.unit.as_deref(), self.currency.as_deref(), self.locale.as_deref(), self.decimals);
        let value = self.known();
        let free = match (self.left, value) {
            (Some(left), _) => scale.free(left),
            (None, Some(value)) => scale.free(value),
            _ => 0.0,
        };
        let top = if self.look.has("over") { 1000.0 } else { 100.0 };
        let share = match phase {
            Phase::Done if self.left.is_none() => free.clamp(100.0, top),
            Phase::Busy => 0.0,
            _ => free.clamp(0.0, top),
        };
        let own = self.dye.unwrap_or(Dye::of(self.look.color.unwrap_or(Color::Primary)));
        let zone = self.zones.as_ref().and_then(|zones| value.or(self.left).and_then(|value| zones.at(value)));
        let mut stops = self.colors.as_ref().map(paint::stops).unwrap_or_default();
        if stops.is_empty() && self.paint() == Some("gradient") {
            stops = vec![own.turned(-38.0), own, own.turned(34.0)];
        }
        let done = self.done_color.as_deref().map(str::trim);
        let turns = done != Some("same") && self.battery().is_none();
        let running = zone.map(|zone| zone.dye).or_else(|| blend(&stops, share)).unwrap_or(own);
        let dye = match phase {
            Phase::Fail => Dye::of(Color::Danger),
            Phase::Pause => Dye::of(Color::Stone),
            Phase::Done if turns => done.and_then(Dye::read).unwrap_or(Dye::of(Color::Success)),
            _ => running,
        };
        if zone.is_some() {
            stops.clear();
        }
        let flat = matches!(self.look.variant, None | Some(Variant::Solid | Variant::Link | Variant::Soft | Variant::Outline | Variant::Ghost | Variant::Dashed | Variant::Gradient | Variant::Shadow | Variant::Glow));
        let flat = flat && self.first(&SKINS).is_none() && self.first(&SHAPES).is_none() && !self.look.has("pixels") && self.cells().is_none();
        let was = (phase == Phase::Done && turns && flat).then(|| match stops.is_empty() {
            true => format!("linear-gradient(var(--pg-dir,90deg),{},transparent min(80%,26rem)),{}", paint::shade(running.light).0, running.css()),
            false => format!("linear-gradient(var(--pg-dir,90deg),{})", paint::row(&paint::fine(&stops), 0.0, 100.0)),
        });
        if matches!(phase, Phase::Pause | Phase::Fail) || phase == Phase::Done && turns {
            stops.clear();
        }
        Now { phase, scale, format, value, share, dye, stops, was, word: zone.and_then(|zone| zone.word.clone()).filter(|word| !word.is_empty() && value.is_some()) }
    }

    fn battery(&self) -> Option<()> {
        self.look.has("battery").then_some(())
    }

    fn shows(&self) -> Vec<String> {
        match &self.show {
            Some(show) => show.split([' ', ',', '+', '|']).map(|word| word.trim().to_ascii_lowercase()).filter(|word| !word.is_empty()).collect(),
            None if self.look.has("show") && (self.unit.is_some() || self.currency.is_some()) => vec!["of".into()],
            None if self.look.has("show") => vec!["percent".into()],
            None if self.time.is_some() && self.segments.is_none() || self.left.is_some() => vec!["left".into()],
            None => Vec::new(),
        }
    }

    fn figure(&self, now: &Now, kind: &str) -> Option<String> {
        let value = now.value.unwrap_or(now.scale.low);
        Some(match kind {
            "percent" => read::percent(now.share, &now.format),
            "value" => now.format.write(value),
            "of" => out_of(value, now.scale.high, &now.format, self.of_text.as_deref().unwrap_or("of")),
            "left" => match self.left {
                Some(left) => clock(left as i64).shown,
                None => format!("{} {}", now.format.write((now.scale.high - value).max(0.0)), self.left_text.as_deref().unwrap_or("left")),
            },
            "change" => trended(&Amount::Number(value - number(self.before)?), &now.format).text,
            _ => return None,
        })
    }

    fn state_text(&self, phase: Phase) -> String {
        let own = match phase {
            Phase::Wait => &self.waiting_text,
            Phase::Pause => &self.paused_text,
            Phase::Fail => &self.failed_text,
            Phase::Done => &self.done_text,
            _ => &None,
        };
        own.clone().unwrap_or_else(|| phase.word().into())
    }

    fn trending(&self, now: &Now) -> Option<Trend> {
        if let Some(own) = &self.trend {
            return Some(trended(own, &now.format));
        }
        let gap = now.value? - number(self.before)?;
        self.shows().iter().any(|show| show == "change").then(|| trended(&Amount::Number(gap), &now.format))
    }

    fn buttons(&self, now: &Now) -> Option<Part<N>> {
        let name = self.label.clone().unwrap_or_default();
        let one = |call: &'static str, text: &Option<String>, usual: &str, art: Visual| {
            let text = text.clone().unwrap_or_else(|| usual.into());
            part("button", "ot-pg-btn")
                .set("type", "button")
                .set("aria-label", cx(&[&text, &name]))
                .set("title", text)
                .on("click", Act::Down(call.into()))
                .key(if call == "cancel" { "cancel" } else { "main" })
                .add(part("span", "contents").set("aria-hidden", "true").add(Kid::from(art)))
        };
        let main = match now.phase {
            Phase::Run | Phase::Busy | Phase::Wait => self.onpause.as_ref().map(|_| one("pause", &self.pause_text, "Pause", icons::pause().into())),
            Phase::Pause => self.onresume.as_ref().map(|_| one("resume", &self.resume_text, "Resume", icons::play().into())),
            Phase::Fail => self.onretry.as_ref().map(|_| one("retry", &self.retry_text, "Try again", icons::rotate_cw().into())),
            Phase::Done => None,
        };
        let cancel = self.oncancel.as_ref().filter(|_| now.phase != Phase::Done).map(|_| one("cancel", &self.cancel_text, "Cancel", icons::x().into()));
        let all: Vec<_> = main.into_iter().chain(cancel).collect();
        (!all.is_empty()).then(|| part("span", "ot-pg-btns").all(all))
    }

    fn sign(phase: Phase) -> Option<Part<N>> {
        let (name, art) = match phase {
            Phase::Done => ("done", TICK),
            Phase::Fail => ("fail", CROSS),
            Phase::Pause => ("pause", HOLD),
            _ => return None,
        };
        Some(part("span", "ot-pg-tick").set("data-pg-sign", name).set("aria-hidden", "true").key(name).add(Kid::Draw(art.into())))
    }

    fn named(&self) -> Option<Part<N>> {
        let icon = self.icon.clone().filter(|_| !self.look.has("card")).map(|icon| self.mark(icon, None));
        (icon.is_some() || self.label.is_some()).then(|| part("span", crate::tw("ot-pg-label", self.label_class.as_deref())).all(icon).all(self.label.clone().map(|label| part("b", "").say(label))))
    }

    fn mark(&self, icon: Visual, kind: Option<String>) -> Part<N> {
        part("span", "ot-pg-icon").put("data-pg-icon", kind).set("aria-hidden", "true").add(Kid::from(icon))
    }

    fn figures(&self, now: &Now) -> Vec<Part<N>> {
        let closed = matches!(now.phase, Phase::Done | Phase::Fail | Phase::Wait) && self.time.is_none();
        let shows = self.shows();
        let first = shows.iter().find(|show| *show != "change");
        let word = |text: String| part("span", "ot-pg-word").say(text);
        let state = self.state_text(now.phase);
        let tells = self.label.is_some() || first.is_some() || self.text.is_some();
        let class = crate::tw("ot-pg-num", self.value_class.as_deref());
        let mut all: Vec<Part<N>> = Vec::new();
        all.extend(self.trending(now).filter(|_| !closed).map(|one| trend(&one, "ot-pg-trend")));
        if tells && now.phase != Phase::Run && !(state.is_empty() && !closed) {
            all.push(part("span", if now.phase == Phase::Wait { "" } else { "ot-pg-word" }).all(Self::sign(now.phase).map(Kid::Part)).all((!state.is_empty()).then_some(Kid::Text(state))));
        }
        if closed {
            return all;
        }
        all.extend(now.word.clone().map(word));
        if let Some(text) = &self.text {
            all.push(part("span", class).say(text.clone()));
        } else if self.time.is_some() && first.is_some_and(|show| show == "left") {
            let long = number(self.time).is_some_and(|time| time > 60.0);
            all.push(part("span", cx(&["ot-pg-left", &class])).when(long, "data-pg-long", "").all(long.then(|| part("i", ""))));
        } else if let Some(text) = first.filter(|_| now.phase != Phase::Busy).and_then(|show| self.figure(now, show)) {
            let rolled = if self.look.has("still") || self.left.is_some() { None } else { reading(&text, ["ot-pg-roll", "ot-pg-d", "ot-pg-s"]) };
            all.push(match rolled {
                Some(rolled) => part("span", class).add(rolled.seen),
                None => part("span", class).say(text),
            });
        }
        all
    }

    fn head(&mut self, now: &Now, inside: bool) -> Option<Part<N>> {
        let own = std::mem::take(&mut self.aside).unwrap_or_default();
        let label = if inside { None } else { self.named() };
        let figures = if inside { Vec::new() } else { self.figures(now) };
        let buttons = self.buttons(now);
        let end = (!figures.is_empty() || buttons.is_some() || !own.is_empty()).then(|| {
            part("span", "ot-pg-end").all(figures.into_iter().map(|one| if one.tag == "span" { one.set("aria-hidden", "true") } else { one })).all(own.into_iter().map(Kid::Own)).all(buttons)
        });
        (label.is_some() || end.is_some()).then(|| part("div", crate::tw("ot-pg-head", self.head_class.as_deref())).all(label).all(end))
    }

    fn foot(&self, now: &Now) -> Option<Part<N>> {
        let moving = now.phase == Phase::Run;
        let shows = self.shows();
        let mut facts: Vec<String> = shows.iter().filter(|show| *show != "change").skip(1).filter_map(|show| self.figure(now, show)).collect();
        facts.extend(self.speed.as_ref().filter(|_| moving).map(|speed| amount(speed, |speed| format!("{}/s", now.format.write(speed)))).filter(|text| !text.is_empty()));
        let eta = self.eta.as_ref().filter(|_| moving).map(|eta| amount(eta, |left| cx(&[&lasting(left), self.left_text.as_deref().unwrap_or("left")])));
        let failed = self.error.clone().filter(|_| now.phase == Phase::Fail);
        let note = match failed {
            Some(error) => Some(part("span", "").set("data-pg-bad", "").say(error)),
            None => self.note.clone().map(|note| part("span", "").say(note)),
        };
        let wanted = note.is_some() || !facts.is_empty() || self.speed.is_some() || self.eta.is_some() || self.look.has("eta") || self.error.is_some();
        let facts = (!facts.is_empty()).then(|| part("span", "ot-pg-facts").all(facts.into_iter().map(|fact| part("span", "").say(fact))));
        let empty = note.is_none() && facts.is_none() && eta.is_none();
        wanted.then(|| part("div", crate::tw("ot-pg-foot", self.foot_class.as_deref())).all(note).all(facts).all(eta.map(|eta| part("span", "").say(eta))).all(empty.then(|| part("span", "").say("\u{a0}"))))
    }

    fn said(&self, now: &Now) -> String {
        let main = self.text.clone().or_else(|| self.time.map(|time| lasting(time.get()))).unwrap_or_else(|| {
            let shows = self.shows();
            shows.iter().find_map(|show| self.figure(now, show)).unwrap_or_else(|| read::percent(now.share, &now.format))
        });
        let state = self.state_text(now.phase);
        [Some(main), now.word.clone(), Some(state), self.goal_said(now)].into_iter().flatten().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(", ")
    }

    fn goal_said(&self, now: &Now) -> Option<String> {
        let goal = number(self.goal)?;
        Some(self.goal_text.clone().unwrap_or_else(|| format!("Goal {}", self.scaled(now, goal))))
    }

    fn scaled(&self, now: &Now, value: f64) -> String {
        if self.unit.is_some() || self.currency.is_some() || self.max.is_some() { now.format.write(value) } else { read::percent(value, &now.format) }
    }

    fn cells(&self) -> Option<(&'static str, usize)> {
        let count = |value: Option<Num>, most: f64| number(value).filter(|count| *count >= 1.0).map(|count| count.min(most) as usize);
        if self.look.has("signal") {
            return Some(("signal", count(self.segments, 12.0).unwrap_or(4)));
        }
        count(self.segments, 60.0).map(|count| ("blocks", count)).or_else(|| count(self.dots, 60.0).map(|count| ("dots", count))).or_else(|| count(self.ticks, 101.0).map(|count| ("ticks", count)))
    }

    fn waits(&self, now: &Now) -> Option<Part<N>> {
        let kept = self.busy.is_some() || self.motion.is_some();
        let busy = now.phase == Phase::Busy;
        if !busy && !kept {
            return None;
        }
        let asked = self.motion.as_deref().map(|name| name.trim().to_ascii_lowercase());
        let name = MOVES.into_iter().find(|name| asked.as_deref() == Some(*name)).unwrap_or("duo");
        let count = match name {
            "duo" | "pulse" => 2,
            "dots" => 5,
            _ => 1,
        };
        Some(part("span", "ot-pg-busy").set("data-pg-move", name).when(!busy, "data-pg-rest", "").set("aria-hidden", "true").key("busy").all((0..count).map(|_| part("i", ""))))
    }

    fn track(&mut self, now: &Now, rules: &mut Rules, inside: bool) -> Part<N> {
        let mut track = part("div", crate::tw("ot-pg-track", self.track_class.as_deref()));
        let quiet = |tag: &'static str, class: &str| part(tag, class).set("aria-hidden", "true");
        if let Some(parts) = &self.parts {
            let sum: f64 = parts.0.iter().map(|part| part.value()).sum();
            let all = number(self.max).unwrap_or(sum).max(sum);
            let row = quiet("span", "ot-pg-parts").all(parts.0.iter().enumerate().map(|(at, one)| {
                let tone = one.dye.unwrap_or(Dye::of(PALETTE[at % PALETTE.len()])).css();
                rules.nth(".ot-pg-parts", at, format!("--pg-w:{};--pg-tone:{tone}", short(if all > 0.0 { one.value() / all * 100.0 } else { 0.0 })));
                rules.nth(".ot-pg-legend", at, format!("--pg-tone:{tone}"));
                part("i", "ot-pg-part").set("data-pg-i", (at + 1).to_string())
            }));
            let said = parts.0.iter().map(|one| format!("{} {}", one.name, one.shown(&now.format))).collect::<Vec<_>>().join(", ");
            let mut track = track.put("id", self.look.id.clone()).set("role", "img").set("aria-label", match &self.label { Some(label) if !said.is_empty() => format!("{label}: {said}"), None if !said.is_empty() => said, _ => self.name() }).add(row);
            track.main = true;
            return track;
        }
        if let Some(zones) = self.zones.as_ref().filter(|_| self.look.has("bands")) {
            let mut from = 0.0;
            track = track.add(quiet("span", "ot-pg-bands").all(zones.0.iter().enumerate().map(|(at, zone)| {
                let end = now.scale.share(zone.end).max(from);
                rules.nth(".ot-pg-bands", at, format!("--pg-w:{};--pg-tone:{}", short(end - from), zone.dye.css()));
                from = end;
                part("i", "")
            })));
        }
        if let Some(buffer) = number(self.buffer) {
            rules.own("--pg-b", short(now.scale.share(buffer)));
            track = track.add(quiet("span", "ot-pg-buffer").key("buffer"));
        }
        if let Some(before) = number(self.before) {
            rules.own("--pg-b4", short(now.scale.share(before)));
            track = track.add(quiet("span", "ot-pg-ghost").key("ghost"));
        }
        if self.look.has("optimistic") {
            track = track.add(quiet("span", "ot-pg-guess").key("guess"));
        }
        let split = number(self.from).map(|from| ("span", from)).or_else(|| (now.scale.low < 0.0 && now.scale.high > 0.0).then_some(("diverge", 0.0)));
        if let Some((kind, from)) = split {
            let zero = now.scale.share(from);
            rules.own("--pg-zero", short(zero));
            if kind == "diverge" {
                rules.own("--pg-turn", if now.share >= zero { "0 var(--pg-r) var(--pg-r) 0" } else { "var(--pg-r) 0 0 var(--pg-r)" });
            }
        }
        if let Some((kind, count)) = self.cells() {
            rules.own("--pg-n", count.to_string());
            if let Some(gap) = number(self.gap) {
                rules.own("--pg-gap", format!("{}px", short(gap.clamp(0.0, 40.0))));
            }
            if !now.stops.is_empty() {
                for at in 0..count {
                    if let Some(tone) = blend(&now.stops, at as f64 / (count.max(2) - 1) as f64 * 100.0) {
                        rules.nth(".ot-pg-cells", at, format!("--pg-tone:{}", tone.css()));
                    }
                }
            }
            let row = quiet("span", "ot-pg-cells").key("cells").all((0..count).map(|_| part("i", renewed(self.bar_class.as_deref()).unwrap_or_default())));
            track = track.when(kind != "blocks", "data-pg-cells", kind).add(row);
        } else {
            let mut fill = quiet("span", &crate::tw("ot-pg-fill", renewed(self.bar_class.as_deref()).as_deref())).key("fill");
            if inside {
                fill = fill.add(self.line(now));
                track = track.add(self.line(now).set("aria-hidden", "true"));
            }
            track = track.add(fill);
        }
        if self.look.has("over") {
            track = track.add(quiet("span", "ot-pg-extra").key("extra"));
        }
        if split.is_some_and(|(kind, _)| kind == "diverge") {
            track = track.add(quiet("span", "ot-pg-zero").key("zero"));
        }
        if self.battery().is_some() && self.look.has("live") {
            track = track.add(quiet("span", "ot-pg-bolt").key("bolt").add(Kid::Draw(BOLT.into())));
        }
        track = track.all(self.waits(now));
        if number(self.before).is_some() {
            track = track.add(quiet("span", "ot-pg-was").key("was"));
        }
        self.role(track, now.phase == Phase::Busy, self.said(now))
    }

    fn line(&self, now: &Now) -> Part<N> {
        let figures = self.figures(now);
        part("span", "ot-pg-in").all(self.named()).all((!figures.is_empty()).then(|| part("span", "ot-pg-end").all(figures)))
    }

    fn milestones(&self, now: &Now, rules: &mut Rules) -> Option<Part<N>> {
        let marks = self.marks.as_ref().filter(|marks| !marks.0.is_empty())?;
        let next = marks.0.iter().position(|mark| now.scale.share(mark.at) > now.share);
        Some(part("ol", "ot-pg-marks").all(marks.0.iter().enumerate().map(|(at, mark)| {
            let place = now.scale.share(mark.at);
            rules.nth(".ot-pg-marks", at, format!("--pg-at:{}", short(place)));
            let edge = if place <= 6.0 { Some("start") } else if place >= 94.0 { Some("end") } else { None };
            let passed = now.share >= place;
            part("li", "ot-pg-mark")
                .put("data-pg-edge", edge.map(Into::into))
                .when(next == Some(at), "data-pg-next", "")
                .add(part("i", "").set("aria-hidden", "true").all(mark.icon.clone().map(Kid::from)))
                .all((!mark.name.is_empty()).then(|| part("span", "").say(mark.name.clone()).all(passed.then(|| part("span", "ot-pg-sr").say(format!(", {}", self.done_text.as_deref().unwrap_or("reached").to_lowercase()))))))
        })))
    }

    fn staged(&mut self, now: &Now, rules: &mut Rules) -> Option<Part<N>> {
        let stages = self.stages.take()?;
        let step = self.step.map_or(0.0, Num::get).max(0.0) as usize;
        let widest = stages.0.iter().map(|stage| letters(&stage.name) as f64 * 7.4 + if stage.time.is_empty() { 0.0 } else { letters(&stage.time) as f64 * 6.6 + 12.0 }).fold(0.0, f64::max);
        let keep = if now.phase == Phase::Done { ":last-child" } else { ":is([data-pg-is=now],[data-pg-is=fail])" };
        rules.narrow((widest + 44.0) * stages.0.len() as f64, format!("& .ot-pg-stage:not({keep}) .ot-pg-step{{display:none}}& .ot-pg-stage{keep} .ot-pg-step{{width:max-content}}& .ot-pg-stage{keep}:last-child:not(:first-child) .ot-pg-step{{justify-self:end}}"));
        let mut list = part("ol", crate::tw("ot-pg-stages", self.track_class.as_deref())).put("id", self.look.id.clone()).set("aria-label", self.name()).all(stages.0.into_iter().enumerate().map(|(at, stage)| {
            let (is, word) = if at < step || now.phase == Phase::Done { ("done", self.done_text.as_deref().unwrap_or("Done")) } else if at > step { ("next", self.waiting_text.as_deref().unwrap_or("Waiting")) } else if now.phase == Phase::Fail { ("fail", self.failed_text.as_deref().unwrap_or("Failed")) } else { ("now", "In progress") };
            let art = match is {
                "done" => Some(TICK),
                "fail" => Some(CROSS),
                _ => None,
            };
            part("li", "ot-pg-stage")
                .set("data-pg-is", is)
                .when(is == "now", "aria-current", "step")
                .add(part("i", "").set("aria-hidden", "true"))
                .add(part("span", "ot-pg-step").add(part("span", "ot-pg-dot").set("aria-hidden", "true").all(art.map(|art| Kid::Draw(art.into())))).add(part("b", "").say(stage.name)).add(part("span", "ot-pg-sr").say(format!(", {word}"))).all((!stage.time.is_empty()).then(|| part("small", "").say(stage.time))))
        }));
        list.main = true;
        Some(list)
    }

    fn table(&mut self, now: &Now, rules: &mut Rules) -> Option<Part<N>> {
        let rows = self.rows.take()?;
        let poll = self.look.has("poll");
        let sum: f64 = rows.0.iter().map(|row| row.value()).sum();
        let most = rows.0.iter().map(|row| row.value()).fold(0.0, f64::max);
        let colored = rows.0.iter().any(|row| row.dye.is_some());
        let shows = self.shows();
        let mut list = part("ul", "ot-pg-rows").put("id", self.look.id.clone()).set("aria-label", self.name()).all(rows.0.into_iter().enumerate().map(|(at, row)| {
            let value = row.value();
            let share = if poll { if sum > 0.0 { value / sum * 100.0 } else { 0.0 } } else { now.scale.share(value) };
            let zone = self.zones.as_ref().and_then(|zones| zones.at(value)).map(|zone| zone.dye);
            let tone = row.dye.or(zone).or_else(|| blend(&now.stops, share));
            rules.nth(".ot-pg-rows", at, format!("--pg-v:{}{}", short(share), tone.filter(|_| colored || tone.is_some()).map(|tone| format!(";--pg-tone:{}", tone.css())).unwrap_or_default()));
            let shown = match (&row.amount, shows.first().map(String::as_str)) {
                (Amount::Text(text), _) => text.clone(),
                (_, Some("value")) => now.format.write(value),
                (_, Some("of")) => out_of(value, now.scale.high, &now.format, self.of_text.as_deref().unwrap_or("of")),
                _ if self.unit.is_some() || self.currency.is_some() => now.format.write(value),
                _ => read::percent(share, &now.format),
            };
            let bar = part("div", crate::tw("ot-pg-track", self.track_class.as_deref()))
                .set("role", "progressbar")
                .set("aria-label", row.name.clone())
                .set("aria-valuemin", "0")
                .set("aria-valuemax", "100")
                .set("aria-valuenow", crate::kit::number(share))
                .set("aria-valuetext", shown.clone())
                .add(part("span", crate::tw("ot-pg-fill", self.bar_class.as_deref())).set("aria-hidden", "true"));
            part("li", "ot-pg-row").when(poll && value > 0.0 && value == most, "data-pg-win", "").add(part("b", self.label_class.clone().unwrap_or_default()).say(row.name)).add(part("div", "ot-pg-rail").add(bar)).add(part("span", self.value_class.clone().unwrap_or_default()).set("aria-hidden", "true").say(shown))
        }));
        list.main = true;
        Some(list)
    }

    fn legend(&self, now: &Now) -> Option<Part<N>> {
        let parts = self.parts.as_ref()?;
        let sum: f64 = parts.0.iter().map(|part| part.value()).sum();
        let rest = self.rest.clone().filter(|rest| !rest.is_empty());
        let row = |name: String, shown: String| part("li", "").add(part("i", "").set("aria-hidden", "true")).add(part("span", "").say(name)).add(part("b", "").say(shown));
        Some(part("ul", "ot-pg-legend").all(parts.0.iter().enumerate().map(|(at, one)| row(one.name.clone(), one.shown(&now.format)).set("data-pg-i", (at + 1).to_string()))).all(rest.zip(number(self.max)).map(|(name, all)| row(name, now.format.write((all - sum).max(0.0))).set("data-pg-free", ""))))
    }

    fn timed(&self, now: &Now, rules: &mut Rules) -> Option<&'static str> {
        let time = number(self.time)?.clamp(0.1, 604_800.0);
        rules.own("--pg-time", format!("{}s", short(time)));
        rules.own("--pg-all", short(time));
        let rise = self.look.has("rise") || self.segments.is_some();
        let (from, to) = match (self.segments, now.value) {
            (Some(count), Some(value)) => {
                let one = 100.0 / count.get().max(1.0);
                (value.max(0.0) * one, ((value + 1.0) * one).min(100.0))
            }
            _ if rise => (0.0, 100.0),
            _ => (100.0, 0.0),
        };
        rules.own("--pg-a1", short(from));
        rules.own("--pg-a2", short(to));
        Some(if now.value.is_some_and(|value| value as i64 % 2 != 0) { "odd" } else { "even" })
    }

    pub fn drawn(&mut self) -> Part<N> {
        let mut now = self.now();
        let mut rules = Rules::default();
        let inside = self.look.has("inside") && self.cells().is_none();
        if inside {
            now.dye = now.dye.base();
            now.stops = now.stops.iter().map(|stop| stop.base()).collect();
        }
        rules.own("--pg-v", short(now.share));
        if let Some(rolled) = self.shows().iter().find(|show| *show != "change").and_then(|show| self.figure(&now, show)).and_then(|text| reading::<N>(&text, [""; 3])) {
            rules.own("--pg-q0", rolled.value);
            rules.own("--pg-by", rolled.by);
        }
        rules.own("--pg-c", now.dye.css());
        rules.own("--pg-deep", now.dye.deep().css());
        rules.own("--pg-on", now.dye.base().on().css());
        rules.own("--pg-ink", now.dye.mark().css());
        if now.phase == Phase::Fail && self.stages.is_some() {
            let own = self.dye.unwrap_or(Dye::of(self.look.color.unwrap_or(Color::Primary)));
            rules.own("--pg-was", own.css());
            rules.own("--pg-was-ink", own.mark().css());
        }
        rules.own("--pg-base", now.dye.base().css());
        rules.own("--pg-shade", paint::shade(now.dye.light).0);
        if !now.stops.is_empty() {
            rules.own("--pg-stops", paint::row(&paint::fine(&now.stops), 0.0, 100.0));
        }
        if let Some(was) = &now.was {
            rules.own("--pg-old", was);
        }
        if self.left.is_some() {
            rules.own("--pg-g", "1s");
            rules.own("--pg-e", "linear");
        }
        if let Some(glide) = number(self.glide) {
            rules.own("--pg-g", format!("{}s", short(seconds(glide))));
        }
        if let Some(curve) = self.curve.as_deref().and_then(curve) {
            rules.own("--pg-e", curve);
        }
        if let Some(guess) = number(self.guess) {
            rules.own("--pg-guess", format!("{}s", short(guess.clamp(1.0, 3600.0))));
        }
        if let Some(height) = number(self.height) {
            rules.own("--pg-h", format!("{}px", short(height.clamp(1.0, 200.0))));
        }
        if let Some(tall) = number(self.tall) {
            rules.own("--pg-tall", format!("{}px", short(tall.clamp(24.0, 1000.0))));
        }
        let clock = self.timed(&now, &mut rules);
        let listed = self.stages.is_some() || self.rows.is_some();
        let bubble = self.look.has("bubble") && !listed;
        let head = if bubble {
            let label = self.named();
            let buttons = self.buttons(&now);
            (label.is_some() || buttons.is_some()).then(|| part("div", crate::tw("ot-pg-head", self.head_class.as_deref())).all(label).all(buttons.map(|buttons| part("span", "ot-pg-end").add(buttons))))
        } else {
            self.head(&now, inside && !listed)
        };
        let body = if self.stages.is_some() {
            self.staged(&now, &mut rules)
        } else if self.rows.is_some() {
            self.table(&now, &mut rules)
        } else {
            let goal = number(self.goal).map(|goal| {
                rules.own("--pg-goal", short(now.scale.share(goal)));
                part("span", "ot-pg-goal").set("aria-hidden", "true")
            });
            let track = self.track(&now, &mut rules, inside);
            let tip = bubble.then(|| {
                let figures = self.figures(&now);
                let figures = if figures.is_empty() { vec![part("span", "").say(read::percent(now.share, &now.format))] } else { figures };
                part("span", "ot-pg-bubble").set("aria-hidden", "true").all(figures)
            });
            let rider = self.rider.take().map(|rider| part("span", "ot-pg-rider").set("aria-hidden", "true").add(Kid::from(rider)));
            let party = (self.look.has("confetti") && now.phase == Phase::Done).then(|| part("span", "ot-pg-party").set("aria-hidden", "true").all((0..css::CONFETTI).map(|_| part("i", ""))));
            Some(part("div", crate::tw("ot-pg-rail", self.rail_class.as_deref())).add(track).all(goal).all(self.milestones(&now, &mut rules)).all(tip).all(rider).all(party))
        };
        let aim = self.goal_said(&now).filter(|text| !listed && !text.is_empty()).map(|text| {
            let met = number(self.goal).is_some_and(|goal| now.share >= now.scale.share(goal) && now.value.is_some());
            part("div", "ot-pg-aim").when(met, "data-pg-met", "").set("aria-hidden", "true").add(part("span", "").say(text))
        });
        let level = number(self.level).filter(|_| !listed);
        let chip = |level: f64, next: bool| part("span", "ot-pg-lvl").set("aria-hidden", "true").when(next, "data-pg-next", "").key(format!("level{}{next}", short(level))).say(short(level));
        let told = self.managed() || self.closes() || self.state.is_some();
        let status = told.then(|| {
            let state = self.state_text(now.phase);
            let error = self.error.clone().filter(|_| now.phase == Phase::Fail).unwrap_or_default();
            part("span", "ot-pg-sr").set("role", "status").say(if state.is_empty() { String::new() } else { cx(&[self.label.as_deref().unwrap_or_default(), &state, &error]) })
        });
        let end = (self.onend.is_some() && clock.is_some()).then(|| part("i", "ot-pg-end-of-time").set("aria-hidden", "true").set("data-pg-late", clock.unwrap_or("even")).on("animationend", Act::Down("end".into())));
        let foot = self.foot(&now);
        let legend = self.legend(&now);
        let tile = self.icon.take().filter(|_| self.look.has("card")).map(|icon| self.mark(icon, Some("tile".into())));
        let live = self.look.has("live") || self.managed();
        let running = now.phase == Phase::Run;
        let split = if self.from.is_some() { Some("span") } else { (now.scale.low < 0.0 && now.scale.high > 0.0).then_some("diverge") };
        let striped = self.look.has("striped") || self.look.has("animated");
        let (key, numbers) = rules.sheet("ot-pg");
        let root = part("div", self.look.finish(&cx(&["ot-pg", css::MIXES])))
            .set("data-pg-k", key)
            .set("data-pg-phase", now.phase.name())
            .put("data-pg-size", (self.look.size != Size::Md).then(|| Size::name(self.look.size).into()))
            .put("data-pg-round", self.look.radius.map(|radius| Radius::name(radius).into()))
            .put("data-pg-paint", self.paint().filter(|paint| *paint != "gradient" || !now.stops.is_empty()).map(Into::into))
            .when(now.was.is_some(), "data-pg-wipe", "")
            .put("data-pg-shape", self.first(&SHAPES).map(Into::into))
            .put("data-pg-skin", self.first(&SKINS).map(Into::into))
            .put("data-pg-place", self.first(&PLACES).filter(|place| *place != "inside" || inside).map(Into::into))
            .put("data-pg-stripes", (striped && now.phase != Phase::Busy).then(|| if self.look.has("animated") && running { "run".into() } else { "still".into() }))
            .put("data-pg-split", split.map(Into::into))
            .put("data-pg-clock", clock.map(Into::into))
            .when(live && running && clock.is_none() && self.battery().is_none(), "data-pg-sheen", "")
            .when(self.look.has("over"), "data-pg-over", "")
            .when(self.look.has("pixels"), "data-pg-pixels", "")
            .when(self.battery().is_some(), "data-pg-battery", "")
            .when(self.look.has("signal"), "data-pg-signal", "")
            .when(self.look.has("vertical"), "data-pg-up", "")
            .when(self.look.has("reverse"), "data-pg-reverse", "")
            .when(self.look.has("top"), "data-pg-top", "")
            .when(self.look.has("scroll"), "data-pg-scroll", "")
            .when(self.look.has("card"), "data-pg-card", "")
            .when(self.look.has("poll"), "data-pg-poll", "")
            .when(self.look.has("grow"), "data-pg-grow", "")
            .when(self.look.has("hold"), "data-pg-hold", "")
            .when(level.is_some(), "data-pg-level", "")
            .all(tile)
            .all(head)
            .all(level.map(|level| chip(level, false)))
            .all(body)
            .all(level.map(|level| chip(level + 1.0, true)))
            .all(aim)
            .all(foot)
            .all(legend)
            .all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own))
            .all(status)
            .all(end)
            .when(self.look.has("still"), "data-pg-still", "");
        let count = self.cells().map_or(0, |(_, count)| count);
        let parts = self.parts.as_ref().map_or(0, |parts| parts.0.len());
        let sheet = css::sheet(&root, count, parts);
        root.add(part("style", "").say(sheet)).add(part("style", "").say(numbers))
    }
}
