use super::super::{part, plural, Kid, Part};
use super::draw::{half, seconds, Ink};
use super::time::{columns, heading, marks, window, Fine, When, ZOOMS};
use super::{Phase, Road};
use crate::kit::when::{Time, Word};
use crate::kit::{cx, short_hash};
use crate::{icons, Visual};

const DAY: f64 = 1440.0;

struct Slot {
    at: usize,
    from: i64,
    to: i64,
}

impl Road {
    pub fn roadmap<N>(&self, order: &[usize], own: Vec<Vec<N>>, ink: &mut Ink) -> Part<N> {
        for name in ["lanes", "bits", "scroll"] {
            ink.want(name);
        }
        let mut own = own;
        let mut lanes: Vec<(String, Vec<usize>)> = Vec::new();
        for at in order {
            let item = &self.items[*at];
            let name = item.group.clone().or_else(|| self.when(item).and_then(|when| heading(self.group_by.as_deref().unwrap_or("quarter"), &when, self.now.as_ref(), self.tongue))).unwrap_or_else(|| "Later".into());
            match lanes.iter_mut().find(|lane| lane.0 == name) {
                Some(lane) => lane.1.push(*at),
                None => lanes.push((name, vec![*at])),
            }
        }
        let state = |all: &[usize]| {
            let phases: Vec<Phase> = all.iter().map(|at| self.phase(*at)).collect();
            if phases.iter().all(|phase| matches!(phase, Phase::Done | Phase::Skipped)) {
                Phase::Done
            } else if phases.iter().any(|phase| phase.reached()) {
                Phase::Now
            } else {
                Phase::Next
            }
        };
        let states: Vec<Phase> = lanes.iter().map(|lane| state(&lane.1)).collect();
        let reached: Vec<bool> = states.iter().map(|state| state.reached()).collect();
        let edges: Vec<bool> = states.iter().map(|state| *state == Phase::Now).collect();
        let seams = self.seams(&reached, &edges);
        let (class, skin, filled) = self.paint_card(ink);
        let grows = self.has("grow");
        let rows: Vec<Part<N>> = lanes
            .into_iter()
            .enumerate()
            .map(|(place, (name, all))| {
                let phase = states[place];
                let done = all.iter().filter(|at| self.phase(**at) == Phase::Done).count();
                let mark = part("span", "ot-tl-dot").set("data-k", "glyph").set("aria-hidden", "true").all((phase == Phase::Done).then(|| Kid::from(Visual::from(icons::check()))));
                let title = part("span", "").add(part("b", "ot-tl-title").say(name.clone())).add(part("small", "").say(if phase == Phase::Now { format!("{done} of {}", all.len()) } else { plural(all.len(), "item", "items") }));
                let bar = (phase == Phase::Now).then(|| Road::bar(done as f64 / all.len().max(1) as f64 * 100.0, &name));
                let cards: Vec<Part<N>> = all
                    .iter()
                    .map(|at| {
                        let (item, phase) = (&self.items[*at], self.phase(*at));
                        let word = item.kind.clone().unwrap_or_else(|| phase.says().into());
                        let said = item.kind.is_some().then(|| part("span", "sr-only").say(format!(", {}", phase.says().to_lowercase())));
                        let kids = self.body(*at, std::mem::take(&mut own[*at]), ink, None, None);
                        part("li", crate::tw(&class, self.item_class.as_deref()))
                            .set("data-at", phase.key())
                            .set("data-tl-hue", ink.tint(self.color(*at, *at)))
                            .put("data-cd-skin", skin.map(Into::into))
                            .when(filled, "data-own", "")
                            .add(part("p", "ot-tl-state").say(word).all(said))
                            .all(kids)
                    })
                    .collect();
                part("li", "ot-tl-lane")
                    .set("data-at", phase.key())
                    .all(place.checked_sub(1).map(|at| half("a", seams[at], grows)))
                    .all(seams.get(place).map(|on| half("z", on, grows)))
                    .add(mark)
                    .add(part("div", "").add(part("header", "").add(title).all(bar)).add(part("ul", "ot-tl-cards").set("aria-label", name).all(cards)))
            })
            .collect();
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "Roadmap".into());
        part("ol", crate::tw("ot-tl-lanes", self.list_class.as_deref())).set("aria-label", label).set("tabindex", "0").all(rows)
    }

    pub fn gantt<N>(&self, order: &[usize], ink: &mut Ink) -> Vec<Part<N>> {
        let spans: Vec<(usize, When, Option<i64>)> = order
            .iter()
            .filter_map(|at| {
                let item = &self.items[*at];
                let from = self.when(item).filter(When::dated)?;
                let until = self.until(item).map(|until| if until.fine == Fine::Minute { until.at.max(from.at + 60) } else { until.end() });
                let until = until.or_else(|| item.duration.as_deref().and_then(seconds).map(|long| from.at + (long / 60.0) as i64));
                Some((*at, from, until.filter(|until| *until > from.at)))
            })
            .collect();
        let all: Vec<(i64, i64)> = spans.iter().map(|(_, from, until)| (from.at, until.unwrap_or(from.at + 1))).collect();
        let now = self.now.filter(When::dated);
        let Some((first, last)) = window(&all, now.map(|now| now.at)) else {
            return vec![part("p", "ot-tl-none").say(self.empty.clone().unwrap_or_else(|| "Give each item a start date with .on(\"2026-03-02\")".into()))];
        };
        let days = (last - first) as f64;
        let place = |at: i64| ((at as f64 / DAY - first as f64) / days * 100.0).clamp(0.0, 100.0);
        let level = if days > 100.0 { 0 } else if days > 28.0 { 1 } else { 2 };
        let zooms = self.has("zoom");
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "Plan".into());
        let mut out: Vec<Part<N>> = Vec::new();
        if zooms {
            let name = format!("tl-{}", short_hash(&format!("{label} {} {first}", self.keys.join(" "))));
            out.push(part("div", "ot-tl-zoom justify-self-start").set("role", "radiogroup").set("aria-label", "Zoom").all(ZOOMS.iter().enumerate().map(|(at, text)| {
                part("label", "").add(part("input", "sr-only").set("type", "radio").set("name", name.clone()).when(at == level, "checked", "")).say(*text)
            })));
        }
        let scale = |level: usize, ink: &mut Ink| {
            let cells: Vec<Part<N>> = marks(level, first, last, self.tongue)
                .into_iter()
                .map(|mark| part("span", "").set("data-tl-v", ink.vars(format!("--tl-x:{:.3};--tl-y:{:.3}", mark.at, mark.wide))).say(mark.text).all(mark.sub.map(|sub| part("small", "").say(sub))))
                .collect();
            part("div", "ot-tl-scale").set("aria-hidden", "true").set("data-level", level.to_string()).when(!zooms, "data-only", "").all(cells)
        };
        let mut sheet = part("div", "ot-tl-sheet");
        for one in 0..ZOOMS.len() {
            if zooms || one == level {
                sheet = sheet.add(scale(one, ink));
            }
        }
        if let Some(now) = now.filter(|now| now.day() >= first && now.day() < last) {
            let spot = ink.vars(format!("--tl-x:{:.3}", place(now.at)));
            let here = part("span", "ot-tl-here").set("data-tl-v", spot).add(part("i", "")).add(part("span", "").say(self.tongue.word(Word::Today)));
            sheet = sheet.add(part("div", "ot-tl-over").set("aria-hidden", "true").add(here));
        }
        let mut rows: Vec<Part<N>> = Vec::new();
        let mut group = None::<&String>;
        for (at, from, until) in &spans {
            let (item, phase) = (&self.items[*at], self.phase(*at));
            if item.group.as_ref() != group {
                group = item.group.as_ref();
                rows.extend(group.map(|name| part("li", "ot-tl-lead").add(part("span", "").say(name.clone()))));
            }
            let start = from.write(self.tongue, self.pattern.as_deref());
            let brief = self.tongue.write(from.date(), if self.tongue.order == "mdy" { "mmm d" } else { "d mmm" });
            let share = item.progress.map(|share| format!("{}%", share.round()));
            let last = |until: i64| When { at: until - 1, fine: Fine::Day }.write(self.tongue, self.pattern.as_deref());
            let said = match (until, &share) {
                (None, _) => format!(", {start}"),
                (Some(until), None) => format!(", {start} to {}, {}", last(*until), phase.says().to_lowercase()),
                (Some(until), Some(share)) => format!(", {start} to {}, {share}, {}", last(*until), phase.says().to_lowercase()),
            };
            let title = match &item.href {
                Some(href) => part("a", "hover:underline").set("href", href.clone()).say(item.title.clone()),
                None => part("span", "").say(item.title.clone()),
            };
            let label = part("div", crate::tw("ot-tl-label", self.title_class.as_deref())).all(item.icon.clone().map(|icon| part("i", "ot-tl-ic").set("aria-hidden", "true").add(Kid::from(icon)))).add(title).add(part("span", "sr-only").say(said));
            let track = part("div", "ot-tl-track").set("aria-hidden", "true");
            let track = match until {
                Some(until) => {
                    let (x, end) = (place(from.at), place(*until));
                    let fill = item.progress.filter(|_| phase != Phase::Done).unwrap_or(0.0);
                    let vars = ink.vars(format!("--tl-x:{x:.3};--tl-y:{:.3};--tl-fill:{fill}", end - x));
                    let text = item.badge.clone().or(share).unwrap_or(brief);
                    track.add(part("span", crate::tw("ot-tl-span", self.card_class.as_deref())).set("data-tl-v", vars).add(part("b", "")).add(part("span", "").say(text)))
                }
                None => {
                    let x = place(from.at);
                    let vars = ink.vars(format!("--tl-x:{x:.3}"));
                    track.add(part("i", "ot-tl-gem").set("data-tl-v", vars.clone()).when(x > 72.0, "data-late", "")).add(part("span", "").set("data-tl-v", vars).say(item.badge.clone().unwrap_or(brief)))
                }
            };
            rows.push(part("li", crate::tw("ot-tl-row", self.item_class.as_deref())).set("data-at", phase.key()).set("data-tl-hue", ink.tint(self.color(*at, 0))).add(label).add(track));
        }
        let wide = ink.vars(format!("--tl-days:{days}"));
        let sheet = sheet.add(part("ul", crate::tw("ot-tl-rows", self.list_class.as_deref())).set("aria-label", label.clone()).all(rows));
        out.push(part("div", "ot-tl-plan").set("role", "region").set("tabindex", "0").set("aria-label", label).set("data-tl-v", wide).add(sheet));
        out
    }

    pub fn agenda<N>(&self, order: &[usize], ink: &mut Ink) -> Part<N> {
        let dated: Vec<(usize, When)> = order.iter().filter_map(|at| self.when(&self.items[*at]).map(|when| (*at, when))).filter(|(_, when)| matches!(when.fine, Fine::Minute | Fine::Clock)).collect();
        let today = self.now.filter(When::dated).map(|now| now.day());
        let first = dated.iter().find(|(_, when)| when.dated()).map(|(_, when)| when.day());
        let day = today.filter(|day| first.is_none() || dated.iter().any(|(_, when)| when.dated() && when.day() == *day)).or(first);
        let slots: Vec<Slot> = dated
            .iter()
            .filter(|(_, when)| !when.dated() || Some(when.day()) == day)
            .map(|(at, when)| {
                let item = &self.items[*at];
                let from = when.minute();
                let until = self.until(item).map(|until| if until.dated() && until.day() > when.day() { 1440 } else { until.minute() });
                let until = until.or_else(|| item.duration.as_deref().and_then(seconds).map(|long| from + (long / 60.0) as i64)).filter(|until| *until > from);
                Slot { at: *at, from, to: until.unwrap_or(from + 30).min(1440) }
            })
            .collect();
        let read = |text: &Option<String>| text.as_deref().and_then(Time::read).map(|time| i64::from(time.seconds() / 3600));
        let open = read(&self.hours.0).unwrap_or(9).min(slots.iter().map(|slot| slot.from / 60).min().unwrap_or(24));
        let shut = read(&self.hours.1).unwrap_or(open + 4).max(slots.iter().map(|slot| (slot.to + 59) / 60).max().unwrap_or(0)).clamp(open + 1, 24);
        let hour = |minutes: i64| (minutes as f64 / 60.0 - open as f64).clamp(0.0, (shut - open) as f64);
        let clock = |minutes: i64| When { at: minutes, fine: Fine::Clock }.clock(self.tongue);
        let lines: Vec<Part<N>> = (open..=shut).map(|one| part("div", "ot-tl-hour").set("data-tl-v", ink.vars(format!("--tl-x:{}", one - open))).add(part("span", "").say(clock(one % 24 * 60)))).collect();
        let places = columns(&slots.iter().map(|slot| (slot.from, slot.to)).collect::<Vec<_>>());
        let mut order: Vec<usize> = (0..slots.len()).collect();
        order.sort_by_key(|at| slots[*at].from);
        let kids: Vec<Part<N>> = order
            .into_iter()
            .map(|one| {
                let (slot, (column, of)) = (&slots[one], places[one]);
                let (item, phase) = (&self.items[slot.at], self.phase(slot.at));
                let short = slot.to - slot.from < 50;
                let vars = ink.vars(format!("--tl-x:{:.3};--tl-y:{:.3};--tl-col:{column};--tl-of:{of}", hour(slot.from), hour(slot.to) - hour(slot.from)));
                let time = part("span", "ot-tl-time").say(format!("{} – {}", clock(slot.from), clock(slot.to % 1440)));
                let text = item.place.clone().or_else(|| item.text.clone()).filter(|_| slot.to - slot.from >= 75);
                part("li", crate::tw("ot-tl-slot", self.item_class.as_deref()))
                    .set("data-at", phase.key())
                    .set("data-tl-hue", ink.tint(self.color(slot.at, 0)))
                    .set("data-tl-v", vars)
                    .when(short, "data-short", "")
                    .when(phase == Phase::Now, "aria-current", "time")
                    .add(self.title(slot.at, None))
                    .add(time)
                    .all(text.map(|text| part("p", "ot-tl-text").say(text)))
            })
            .collect();
        let now = self.now.filter(|now| (!now.dated() || Some(now.day()) == day || first.is_none()) && now.fine != Fine::Day);
        let now = now.map(|now| now.minute()).filter(|now| *now >= open * 60 && *now <= shut * 60);
        let hand = now.map(|now| part("div", "ot-tl-clock").set("aria-hidden", "true").set("data-tl-v", ink.vars(format!("--tl-x:{:.3}", hour(now)))).add(part("span", "").say(clock(now))));
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "Agenda".into());
        let list = part("ol", cx(&["ot-tl-slots", self.list_class.as_deref().unwrap_or_default()])).set("aria-label", label).all(kids);
        let many = ink.vars(format!("--tl-n:{}", shut - open));
        part("div", "ot-tl-day").set("data-tl-v", many).add(part("div", "").set("aria-hidden", "true").all(lines)).add(list).all(hand)
    }
}
