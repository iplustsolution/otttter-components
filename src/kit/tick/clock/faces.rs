use super::keys::can_key;
use super::*;
use crate::kit::form::{POP_CARD, POP_SURFACE};
use crate::kit::tick::css::Wants;
use crate::kit::tick::{plural, spinner};
use crate::kit::cx;
use crate::Variant;

fn act(deed: Deed) -> Act {
    Act::Clock(deed)
}

fn icon<N>(class: &str, svg: impl ToString) -> Part<N> {
    sign(class, Visual::Svg(svg.to_string()))
}

fn tool<N>(name: &str, svg: impl ToString, deed: Deed) -> Part<N> {
    button("ot-wh-tool", act(deed)).set("aria-label", name).set("title", name).add(Kid::Draw(svg.to_string()))
}

fn sky(at: u32) -> &'static str {
    match at / 60 {
        330..=449 => "dawn",
        450..=1049 => "day",
        1050..=1229 => "dusk",
        _ => "night",
    }
}

impl Kit {
    fn pop(&self) -> String {
        format!("{}-pop", self.id)
    }

    fn list_id(&self) -> String {
        format!("{}-list", self.id)
    }

    fn title(&self) -> String {
        self.p.label.clone().unwrap_or_else(|| if self.duration() { "Pick a length".into() } else { "Pick a time".into() })
    }

    fn shuts<N>(&self, part: Part<N>, on: bool) -> Part<N> {
        if on && !self.has("inline") { part.set("popovertarget", self.pop()).set("popovertargetaction", "hide") } else { part }
    }

    fn holds<N>(&self, part: Part<N>, spot: Spot) -> Part<N> {
        if self.frozen() {
            return part;
        }
        part.on("pointermove", act(Deed::Move)).on("pointerup", act(Deed::Drop)).on("pointercancel", act(Deed::Drop)).on("wheel", act(Deed::Roll(spot)))
    }

    fn handle<N>(&self, spot: Spot, name: String, now: f64, most: f64, says: String, first: bool) -> Part<N> {
        let mut input = part("input", "ot-clk-key").set("id", self.spot_id(spot)).set("type", "text").set("form", "").set("inputmode", "none").set("readonly", "").set("value", "")
            .set("role", if matches!(spot, Spot::Reel(_)) { "spinbutton" } else { "slider" }).set("aria-label", name).set("aria-valuemin", "0").set("aria-valuemax", most.to_string())
            .set("aria-valuenow", now.to_string()).set("aria-valuetext", says).set("autocomplete", "off")
            .when(self.frozen(), "disabled", "").when(first && !self.has("inline"), "autofocus", "");
        if !self.frozen() {
            input = input.on("keydown", act(Deed::SpotKey(spot)));
        }
        input
    }

    fn drum<N>(&self, mood: &Mood, value: &str, reel: Reel, first: bool) -> Part<N> {
        let at = self.base(mood, value);
        let size = self.size(reel);
        let held = mood.hold.as_ref().is_some_and(|hold| hold.spot == Spot::Reel(reel) && !hold.rolls);
        let (to, was) = (self.spot_at(mood, reel, at), mood.was[reel as usize]);
        let was = if (was - to).abs() > 45.0 { to } else { was };
        let (low, high) = (to.min(was).floor() as i64 - 4, to.max(was).ceil() as i64 + 4);
        let row = |place: i64| {
            let index = if self.loops(reel) { place.rem_euclid(i64::from(size)) } else { place };
            let index = u32::try_from(index).ok().filter(|index| *index < size)?;
            Some(part("span", "ot-clk-row").key(format!("r{place}")).set("data-at", place.to_string()).when(place == to.round() as i64, "data-on", "true")
                .when(!self.row_open(reel, index, at), "data-shut", "true").say(self.row(reel, index)))
        };
        let index = self.rolled(reel, to);
        let input = self.handle(Spot::Reel(reel), self.reel_name(reel), f64::from(index), f64::from(size - 1), self.row(reel, index), first);
        let mut drum = part("div", "ot-clk-drum").set("aria-hidden", "true").add(part("div", "ot-clk-roll").all((low..=high).filter_map(row)));
        if !self.frozen() {
            drum = drum.on("pointerdown", act(Deed::Grip(Spot::Reel(reel))));
        }
        let trap = part("div", "ot-clk-trap").set("tabindex", "-1").add(drum).add(part("div", "ot-clk-spare"));
        self.holds(part("div", "ot-clk-col").set("data-reel", (reel as usize).to_string()).when(held, "data-hold", "true"), Spot::Reel(reel)).add(input).add(trap)
    }

    fn wheel<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let units = ["h", "min", "s", ""];
        let reels = self.reels();
        let heads = self.duration().then(|| part("div", "ot-clk-units").set("aria-hidden", "true").all(reels.iter().map(|reel| part("span", "").say(units[*reel as usize]))));
        part("div", "ot-clk-wheel").set("dir", "ltr").set("role", "group").set("aria-label", self.title())
            .add(part("span", "ot-clk-lens").set("aria-hidden", "true"))
            .all(reels.iter().enumerate().map(|(place, reel)| self.drum(mood, value, *reel, place == 0))).all(heads)
    }

    fn halves<N>(&self, mood: &Mood, value: &str) -> Option<Part<N>> {
        if !self.half() {
            return None;
        }
        let pm = match mood.pm.filter(|_| !mood.keys.is_empty()) {
            Some(pm) => Some(pm),
            None if self.panel_face() == "keypad" => self.keys_time(mood, value).map(|at| at >= HALF).or(mood.pm),
            None => self.active(mood, value).map(|at| at >= HALF),
        };
        let (am, late) = read::halves(self.tongue);
        let one = |text: &str, on: bool| button("ot-clk-half", act(Deed::Half(on))).set("aria-pressed", (pm == Some(on)).to_string()).when(self.frozen(), "disabled", "").say(text);
        Some(part("div", "ot-clk-halves").set("role", "group").set("aria-label", format!("{am} / {late}")).add(one(am, false)).add(one(late, true)))
    }

    fn dial_face<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let at = self.base(mood, value);
        let reel = self.stage(mood);
        let held = mood.hold.as_ref().is_some_and(|hold| hold.spot == Spot::Dial && !hold.rolls);
        let number = |index: u32, open: bool| {
            let on = match reel {
                Reel::Hour if self.half() => at / HOUR % 12 == index % 12,
                Reel::Hour => at / HOUR == index,
                _ => self.index(reel, at) * f64::from(60 / self.size(reel)) == f64::from(index),
            };
            let text = if reel == Reel::Hour && (1..=12).contains(&index) { index.to_string() } else { format!("{index:02}") };
            part("span", "ot-clk-n").when(on, "data-on", "true").when(!open, "data-shut", "true").say(text)
        };
        let numbers: Vec<Part<N>> = match reel {
            Reel::Hour => {
                let shut = |hour: u32| self.row_open(Reel::Hour, hour, at);
                let outer = (1..=12).map(|hour| number(hour, shut(hour)));
                if self.half() { outer.collect() } else { outer.chain((13..=24).map(|hour| number(hour % 24, shut(hour % 24)))).collect() }
            }
            _ => (1..=12).map(|five| five * 5 % 60).map(|minute| {
                let step = 60 / self.size(reel);
                number(minute, minute % step == 0 && self.row_open(reel, minute / step, at))
            }).collect(),
        };
        let half = self.dial() / 2.0;
        let ticks: String = (0..60).map(|tick| {
            let (sin, cos) = (f64::from(tick) * 6.0).to_radians().sin_cos();
            let (far, close) = (half - 5.0, half - if tick % 5 == 0 { 11.0 } else { 8.0 });
            format!("M{:.1} {:.1}L{:.1} {:.1}", half + sin * close, half - cos * close, half + sin * far, half - cos * far)
        }).collect();
        let odd = reel != Reel::Hour && self.angle(reel, at) as u32 % 30 != 0;
        let live = self.has("live").then(|| self.now()).flatten().map(|_| part("span", "ot-clk-live-hand"));
        let mut dial = part("div", "ot-clk-dial").set("aria-hidden", "true")
            .add(Kid::Draw(format!("<svg class=\"ot-clk-ticks\" viewBox=\"0 0 {0} {0}\" aria-hidden=\"true\"><path d=\"{ticks}\"/></svg>", half * 2.0)))
            .all(live)
            .add(part("span", "ot-clk-hand").when(odd, "data-odd", "true").when(self.inner(reel, at), "data-inner", "true"))
            .add(part("div", "ot-clk-ring").key(format!("s{}", mood.stage)).all(numbers));
        if !self.frozen() {
            dial = dial.on("pointerdown", act(Deed::Grip(Spot::Dial)));
        }
        let shown = |reel: Reel| self.row(reel, self.index(reel, at).floor() as u32);
        let minute = |reel: Reel| if reel == Reel::Hour { shown(reel) } else { format!("{:02}", if reel == Reel::Minute { at / 60 % 60 } else { at % 60 }) };
        let mut read = part("div", "ot-clk-read").set("role", "group").set("aria-label", "What the hand sets");
        for (stage, reel) in self.reels().into_iter().filter(|reel| *reel != Reel::Half).enumerate() {
            if stage > 0 {
                read = read.add(part("span", "").set("aria-hidden", "true").say(":"));
            }
            read = read.add(button("ot-clk-stage", act(Deed::Stage(stage))).set("aria-label", format!("{} {}", self.reel_name(reel), minute(reel))).set("aria-pressed", (mood.stage == stage).to_string())
                .when(self.frozen(), "disabled", "").say(minute(reel)));
        }
        let most = f64::from(self.size(reel) - 1);
        let input = self.handle(Spot::Dial, self.reel_name(reel), self.index(reel, at).round(), most, self.show(at), true);
        let middle = part("div", "ot-clk-middle").add(read).all(self.halves(mood, value));
        let trap = part("div", "ot-clk-trap").set("tabindex", "-1").add(part("div", "ot-clk-plate").add(dial).add(middle)).add(part("div", "ot-clk-spare"));
        self.holds(part("div", "ot-clk-round").set("dir", "ltr").when(held, "data-hold", "true"), Spot::Dial).add(input).add(trap)
    }

    fn strip<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let at = self.base(mood, value);
        let held = mood.hold.as_ref().is_some_and(|hold| hold.spot == Spot::Rule && !hold.rolls);
        let count = self.hours.end() / HOUR + 1;
        let count = if self.duration() { count } else { count + SPILL * 2 };
        let label = |hour: u32| if self.duration() { format!("{hour}h") } else { write((hour + 24 - SPILL) % 24 * HOUR, if self.half() { "h a" } else { "HH:mm" }, self.tongue) };
        let hours = part("div", "ot-clk-hours").all((0..=count).map(|hour| part("span", "ot-clk-hour").add(part("b", "").say(label(hour)))));
        let mut ruler = part("div", "ot-clk-ruler").set("aria-hidden", "true").when(!self.duration(), "data-spill", "true");
        ruler = ruler.all(self.pieces(mood, value).into_iter().map(|piece| part("span", "ot-clk-piece").set("data-kind", piece.kind).put("data-hue", piece.hue.map(Into::into)).all((!piece.text.is_empty()).then(|| part("i", "").say(piece.text))))).add(hours);
        if !self.frozen() {
            ruler = ruler.on("pointerdown", act(Deed::Grip(Spot::Rule)));
        }
        let view = part("div", "ot-clk-view").when(self.has("daylight") && !self.duration(), "data-sky", "true").add(ruler).add(part("span", "ot-clk-needle").set("aria-hidden", "true"));
        let trap = part("div", "ot-clk-trap").set("tabindex", "-1").add(view).add(part("div", "ot-clk-spare"));
        let input = self.handle(Spot::Rule, self.title(), f64::from(at / 60), f64::from(self.hours.end() / 60), self.show(at), true);
        self.holds(part("div", "ot-clk-strip").set("dir", "ltr").when(held, "data-hold", "true"), Spot::Rule).add(input).add(self.big(mood, value)).add(trap)
    }

    fn big<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        part("div", "ot-clk-big").add(part("span", "ot-clk-num").say(self.show(self.base(mood, value))))
    }

    fn pieces(&self, mood: &Mood, value: &str) -> Vec<Piece> {
        let mut out = Vec::new();
        let mut put = |from: u32, long: u32, kind: &'static str, text: &str, hue: Option<&'static str>| {
            let (day, long, spill) = (i64::from(DAY), i64::from(long), i64::from(SPILL * HOUR));
            for from in [i64::from(from) - day, i64::from(from), i64::from(from) + day] {
                let (start, end) = (from.max(-spill), (from + long).min(day + spill));
                if end > start {
                    out.push(Piece { from: start, long: end - start, kind, text: text.into(), hue });
                }
            }
        };
        if self.duration() {
            return out;
        }
        match (self.hours.min, self.hours.max) {
            (Some(min), Some(max)) if self.hours.wraps() => put(max, min - max, "shut", "", None),
            (min, max) => {
                if let Some(min) = min.filter(|min| *min > 0) {
                    put(0, min, "shut", "", None);
                }
                if let Some(max) = max.filter(|max| *max < DAY - 60) {
                    put(max, DAY - max, "shut", "", None);
                }
            }
        }
        for block in &self.hours.off {
            put(block.from, block.long, "off", &block.why, None);
        }
        for block in &self.marks {
            put(block.from, block.long, "mark", &block.why, block.hue);
        }
        let mut times = self.times(Kit::held(mood, value));
        if self.range() {
            if let Some(aim) = mood.aim {
                times[mood.side.min(1)] = Some(aim);
            }
        }
        if let Some((long, _)) = self.length_of(&times) {
            put(times[0].unwrap_or_default(), long, "band", "", None);
        }
        if self.many() {
            for at in times.into_iter().flatten() {
                put(at, 60, "pin", "", None);
            }
        }
        if let Some(now) = self.has("live").then(|| self.now()).flatten() {
            put(now, 60, "now", "", None);
        }
        out
    }

    fn columns<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let (held, base) =(self.active(mood, value), self.base(mood, value));
        let reels = self.reels();
        let column = |(place, reel): (usize, &Reel)| {
            let stop = self.stop(mood, value, *reel);
            let row = |index: u32| {
                let on = held.is_some_and(|at| self.row_on(*reel, index, at));
                let open = self.row_open(*reel, index, base);
                let deed = if self.frozen() { None } else { Some(act(Deed::Pick(*reel, index))) };
                let mut one = part("button", crate::tw("ot-clk-opt", self.p.slot_class.as_deref())).set("type", "button").set("id", self.row_id(*reel, index)).set("role", "option").set("aria-selected", on.to_string())
                    .set("tabindex", if index == stop { "0" } else { "-1" }).when(!open, "aria-disabled", "true").when(index == stop && place == 0 && !self.has("inline"), "autofocus", "")
                    .on("keydown", act(Deed::PickKey(*reel, index))).say(self.row(*reel, index));
                one.acts.extend(deed.map(|deed| ("click", deed)));
                self.shuts(one, mood.over)
            };
            part("div", "ot-clk-list").set("role", "listbox").set("aria-label", self.reel_name(*reel)).set("tabindex", "-1").all(self.rows(*reel).into_iter().map(row))
        };
        let heads = part("div", "ot-clk-heads").set("aria-hidden", "true").all(reels.iter().map(|reel| part("span", "").say(if *reel == Reel::Half { String::new() } else { self.reel_name(*reel) })));
        part("div", "ot-clk-cols").set("dir", "ltr").add(heads).add(part("div", "ot-clk-lists").all(reels.iter().enumerate().map(column)))
    }

    fn note_at(&self, list: &[(u32, String)], at: u32) -> Option<String> {
        list.iter().find(|(have, _)| *have == at).map(|(_, text)| text.clone())
    }

    fn slots<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let times = self.times(Kit::held(mood, value));
        let all = self.slots_of();
        let side = if self.range() { mood.side.min(1) } else { 0 };
        let on = |at: u32| if self.range() { times[side] == Some(at) } else { times.contains(&Some(at)) };
        let stop = all.iter().copied().find(|at| on(*at)).or_else(|| all.iter().copied().find(|at| self.why(mood, &times, *at).is_none())).or_else(|| all.first().copied());
        let next = self.has("live").then(|| self.now()).flatten().and_then(|now| all.iter().copied().find(|at| *at >= now));
        let between = |at: u32| match (self.length_of(&times), times.first().copied().flatten()) {
            (Some((long, _)), Some(from)) => (at + DAY - from) % DAY > 0 && (at + DAY - from) % DAY < long,
            _ => false,
        };
        let one = |at: u32| {
            let why = self.why(mood, &times, at);
            let reason = self.hours.why(at).and_then(|why| if let hours::Why::Closed(text) = why { Some(text.to_string()) } else { None }).filter(|text| !text.is_empty());
            let left = self.note_at(&self.left, at).filter(|_| why.is_none());
            let mark = self.marks.iter().find(|mark| at >= mark.from && at < mark.end());
            let text = if self.hours.long > 0 && !self.has("chips") { format!("{} – {}", self.show(at), self.show((at + self.hours.long) % DAY)) } else { self.show(at) };
            let side = reason.or(left.clone()).or_else(|| self.note_at(&self.notes, at)).or_else(|| mark.map(|mark| mark.why.clone())).filter(|text| !text.is_empty());
            let class = [self.p.slot_class.as_deref(), self.p.day_class.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" ");
            let mut slot = part("button", crate::tw("ot-clk-slot", Some(&class))).set("type", "button").key(format!("t{at}")).set("id", self.slot_id(at)).set("role", "option").set("aria-selected", on(at).to_string())
                .set("tabindex", if stop == Some(at) { "0" } else { "-1" }).when(stop == Some(at) && !self.has("inline"), "autofocus", "").when(why.is_some(), "aria-disabled", "true")
                .when(between(at), "data-between", "true").when(next == Some(at), "data-next", "true").put("title", why.clone())
                .put("data-hue", mark.and_then(|mark| mark.hue).map(Into::into)).when(mark.is_some(), "data-mark", "true").when(left.is_some(), "data-left", "true")
                .on("keydown", act(Deed::SlotKey(at))).add(part("span", "ot-clk-when").say(text)).all(side.map(|text| part("span", "ot-clk-side").say(text)));
            if !self.frozen() {
                slot = slot.on("click", act(Deed::Slot(at)));
            }
            self.shuts(slot, mood.over)
        };
        let mut list = part("div", "ot-clk-slots").set("id", self.list_id()).set("role", "listbox").set("aria-label", "Times").set("tabindex", "-1").when(self.many(), "aria-multiselectable", "true").when(self.has("chips"), "data-chips", "true");
        if all.is_empty() {
            return part("p", "ot-clk-none").say(self.p.empty.clone().unwrap_or_else(|| "No times".into()));
        }
        if !self.has("chips") || self.duration() {
            return list.all(all.into_iter().map(one));
        }
        let part_of = |at: u32| match at / HOUR {
            5..=11 => Term::Morning,
            12..=16 => Term::Afternoon,
            17..=20 => Term::Evening,
            _ => Term::Night,
        };
        let mut groups: Vec<(Term, Vec<u32>)> = Vec::new();
        for at in all {
            match groups.last_mut().filter(|(term, _)| *term == part_of(at)) {
                Some((_, held)) => held.push(at),
                None => groups.push((part_of(at), vec![at])),
            }
        }
        for (place, (name, held)) in groups.into_iter().enumerate() {
            let free = held.iter().filter(|at| self.why(mood, &times, **at).is_none()).count();
            let sun = match name {
                Term::Morning => icons::sunrise().to_string(),
                Term::Afternoon => icons::sun().to_string(),
                Term::Evening => icons::sunset().to_string(),
                _ => icons::moon().to_string(),
            };
            let said = term(self.tongue, name);
            let head = part("div", "ot-clk-part").set("aria-hidden", "true").add(icon("ot-clk-sun", sun)).add(part("span", "").say(said)).add(part("span", "ot-clk-count").say(free.to_string()));
            list = list.add(part("div", "ot-clk-group").key(format!("g{place}")).set("role", "group").set("aria-label", format!("{said}, {free} free")).add(head).add(part("div", "ot-clk-grid").all(held.into_iter().map(one))));
        }
        list
    }

    fn keypad<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let heard = self.keys_time(mood, value);
        let shown = if mood.keys.is_empty() || self.duration() {
            heard.map(|at| if self.duration() { stamp(at, false) } else { self.show(at) }).unwrap_or_else(|| "––:––".into())
        } else {
            let keys = &mood.keys;
            let whole = keys.len() == 4 || (keys.len() == 3 && super::keys::keyed(keys, self.half()).is_some_and(|(_, minute)| minute.is_some()));
            let cut = match keys.len() {
                1 => 1,
                3 if whole => 1,
                2 if super::keys::keyed(keys, self.half()).is_some_and(|(hour, _)| hour < 10) => 1,
                _ => 2,
            };
            let mut tail = keys[cut..].to_string();
            while tail.chars().count() < 2 {
                tail.push('–');
            }
            format!("{}:{tail}", &keys[..cut])
        };
        let digit = |digit: u32| {
            let shut = !self.duration() && mood.keys.len() < 4 && !can_key(&mood.keys, digit, self.half());
            self.shuts(button("ot-clk-digit", act(Deed::Digit(digit))).when(self.frozen(), "disabled", "").when(shut, "aria-disabled", "true").say(digit.to_string()), mood.over)
        };
        let screen = part("div", "ot-clk-screen").set("role", "status").when(!mood.keys.is_empty(), "data-typing", "true").add(part("span", "ot-clk-num").key(shown.clone()).say(shown));
        let back = button("ot-clk-digit", act(Deed::Back)).set("aria-label", "Delete the last digit").when(self.frozen() || mood.keys.is_empty(), "disabled", "").add(Kid::Draw(icons::delete().to_string()));
        let times = self.times(Kit::held(mood, value));
        let good = heard.filter(|_| !mood.keys.is_empty()).is_some_and(|at| self.why(mood, &times, at).is_none());
        let set = button("ot-clk-digit", act(if self.many() { Deed::Add } else { Deed::Set })).set("id", self.set_id()).set("aria-label", "Set this time").set("data-main", "true")
            .when(self.frozen(), "disabled", "").when(!good, "aria-disabled", "true").when(!self.has("inline"), "autofocus", "").add(Kid::Draw(icons::check().to_string()));
        let set = self.shuts(set, mood.over);
        let mut pad = part("div", "ot-clk-pad").set("role", "group").set("aria-label", "Number pad").set("dir", "ltr").add(screen).all(self.halves(mood, value))
            .add(part("div", "ot-clk-digits").all((1..=9).map(digit)).add(back).add(digit(0)).add(set));
        if !self.frozen() {
            pad = pad.on("keydown", act(Deed::PadKey));
        }
        pad
    }

    fn sides<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let mut times = self.times(Kit::held(mood, value));
        if let Some(aim) = mood.aim {
            times[mood.side.min(1)] = Some(aim);
        }
        let tab = |side: usize, word: Word| {
            button("ot-clk-tab", act(Deed::Side(side))).set("aria-pressed", (mood.side == side).to_string()).when(self.frozen() || (side == 1 && times[0].is_none()), "disabled", "")
                .add(part("small", "").say(self.tongue.word(word))).add(part("b", "").say(times[side].map_or_else(|| "--:--".into(), |at| self.show(at))))
        };
        let long = self.length_of(&times).map(|(long, over)| {
            part("span", "ot-clk-long").add(part("span", "").say(length(long))).all(over.then(|| icon("ot-clk-moon", icons::moon())))
        });
        part("div", "ot-clk-sides").set("role", "group").set("aria-label", "Start and end").add(tab(0, Word::From)).add(long.unwrap_or_else(|| icon("ot-clk-long", icons::arrow_right()))).add(tab(1, Word::To))
    }

    fn chosen<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let times = self.times(Kit::held(mood, value));
        let chips = times.iter().flatten().enumerate().map(|(place, at)| {
            let text = self.show(*at);
            let chip = part("span", "ot-clk-chip").key(format!("m{at}")).add(part("span", "").say(text.clone()));
            if self.frozen() { chip } else { chip.add(button("ot-clk-x", act(Deed::Remove(place))).set("aria-label", format!("Remove {text}")).add(Kid::Draw(icons::x().to_string()))) }
        });
        let empty = times.is_empty().then(|| part("span", "ot-clk-soft").say("No times yet"));
        let at = self.keys_time(mood, value).unwrap_or_else(|| self.base(mood, value));
        let add = (self.panel_face() != "slots" && !self.frozen()).then(|| {
            button("ot-clk-add", act(Deed::Add)).key("add").when(times.contains(&Some(at)) || self.why(mood, &times, at).is_some(), "disabled", "").add(Kid::Draw(icons::plus().to_string())).say(self.show(at))
        });
        part("div", "ot-clk-many").set("role", "group").set("aria-label", "Picked times").all(chips).all(empty).all(add)
    }

    fn heaven<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let at = self.base(mood, value);
        let when = sky(at);
        let night = when == "night";
        part("div", "ot-clk-sky").set("data-when", when).set("aria-hidden", "true").add(part("i", "ot-clk-stars"))
            .add(icon("ot-clk-orb", if night { icons::moon() } else { icons::sun() }).key(if night { "moon" } else { "sun" }))
            .add(part("b", "").say(term(self.tongue, match when { "dawn" => Term::Morning, "day" if at < HALF => Term::Morning, "day" => Term::Afternoon, "dusk" => Term::Evening, _ => Term::Night })))
    }

    fn quicks<N>(&self, mood: &Mood, value: &str) -> Option<Part<N>> {
        let presets = self.presets();
        if presets.0.is_empty() {
            return None;
        }
        let held = self.store(&self.times(Kit::held(mood, value)));
        let one = |(place, one): (usize, &crate::kit::form::Choice)| {
            let moves = one.value.starts_with(['+', '-']) || one.value.starts_with("in ") || one.value == "now";
            let on = !moves && !self.many() && self.store(&self.preset(&one.value, None)) == held && !held.is_empty();
            let pick = button(&crate::tw("ot-clk-preset", self.p.preset_class.as_deref()), act(Deed::Preset(place))).set("aria-pressed", on.to_string()).when(self.frozen(), "disabled", "")
                .all(one.icon.clone().map(|icon| sign("ot-clk-sun", icon))).say(one.hint.clone().unwrap_or_else(|| one.text.clone()));
            self.shuts(pick, mood.over)
        };
        Some(part("div", "ot-clk-presets").set("role", "group").set("aria-label", "Quick picks").all(presets.0.iter().enumerate().map(one)))
    }

    fn foot<N>(&self, mood: &Mood, value: &str) -> Option<Part<N>> {
        let word = |deed: Deed, text: String| button("ot-wh-word", act(deed)).when(self.frozen(), "disabled", "").say(text);
        let mut left: Vec<Part<N>> = Vec::new();
        if self.has("now") && !self.duration() {
            let live = self.has("live").then(|| self.now()).flatten().map(|now| part("span", "ot-clk-tick").say(self.show(now)));
            left.push(self.shuts(word(Deed::Now, self.tongue.word(Word::Now).into()).set("data-go", "true").all(live), mood.over));
        }
        if self.has("clear") {
            left.push(word(Deed::Clear, self.tongue.word(Word::Clear).into()).when(value.is_empty() && !self.frozen(), "disabled", ""));
        }
        let mut right: Vec<Part<N>> = Vec::new();
        if self.has("confirm") {
            right.push(self.shuts(word(Deed::Cancel, self.tongue.word(Word::Cancel).into()), true));
            right.push(self.shuts(word(Deed::Apply, self.tongue.word(Word::Apply).into()).set("data-main", "true"), true));
        } else if !self.has("inline") && (self.many() || self.has("stay") || !matches!(self.panel_face(), "slots" | "columns" | "keypad")) {
            right.push(part("button", "ot-wh-word").set("type", "button").set("data-main", "true").set("popovertarget", self.pop()).set("popovertargetaction", "hide").say(term(self.tongue, Term::Done)));
        }
        (!left.is_empty() || !right.is_empty()).then(|| part("div", "ot-wh-foot").add(part("span", "ot-clk-words").all(left)).add(part("span", "ot-clk-words").all(right)))
    }

    fn told_inside<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let note = mood.note.as_ref().filter(|note| note.inside)?;
        let offer = note.offer.map(|at| button("ot-clk-offer", act(Deed::Offer(at))).say(format!("Use {}", self.show(at))));
        Some(part("div", "ot-clk-note").key("note").set("role", "alert").add(icon("ot-clk-sun", icons::clock())).add(part("span", "").say(note.text.clone())).all(offer))
    }

    fn body<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let face = match self.panel_face() {
            "wheel" => self.wheel(mood, value),
            "clock" => self.dial_face(mood, value),
            "strip" => self.strip(mood, value),
            "keypad" => self.keypad(mood, value),
            "slots" => self.slots(mood, value),
            _ => self.columns(mood, value),
        };
        part("div", "ot-clk-body")
            .all((self.has("daylight") && !self.duration()).then(|| self.heaven(mood, value)))
            .all(self.range().then(|| self.sides(mood, value))).all(self.many().then(|| self.chosen(mood, value)))
            .add(part("div", "ot-clk-face").when(mood.note.is_some(), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" }).add(face))
            .all(self.told_inside(mood)).all(self.quicks(mood, value)).all(self.foot(mood, value))
    }

    fn opener<N>(&self, part: Part<N>) -> Part<N> {
        let frozen = self.frozen();
        let part = part.set("type", "button").set("popovertarget", self.pop()).set("aria-haspopup", "dialog").when(frozen, "disabled", "");
        if frozen { part } else { part.on("click", act(Deed::Open)) }
    }

    fn described<N>(&self, part: Part<N>, told: Option<&(&'static str, String)>) -> Part<N> {
        part.when(told.is_some(), "aria-describedby", &format!("{}-hint", self.id)).when(told.is_some_and(|told| told.0 == "bad"), "aria-invalid", "true")
    }

    fn hold_text(&self) -> String {
        let running = self.has("live").then(|| self.now()).flatten().map(|now| self.show(now));
        let usual = || match (self.duration(), self.range(), self.half()) {
            (true, ..) => "0 h 00 min".into(),
            (_, true, _) => "--:-- – --:--".into(),
            (.., true) => "--:-- --".into(),
            _ => "--:--".into(),
        };
        self.p.placeholder.clone().or(running).unwrap_or_else(usual)
    }

    fn typing<N>(&self, mood: &Mood, value: &str, told: Option<&(&'static str, String)>) -> Vec<Part<N>> {
        let text = mood.text.clone().unwrap_or_else(|| self.said(&self.times(value)).unwrap_or_default());
        let mut input = part("input", crate::tw("ot-wh-in", self.p.input_class.as_deref())).key("in").set("id", self.id.clone()).set("type", "text").set("form", "").set("value", text.clone())
            .set("placeholder", self.hold_text()).set("autocomplete", "off").set("autocapitalize", "off").set("spellcheck", "false").set("enterkeyhint", "done")
            .when(self.has("disabled"), "disabled", "").when(self.has("readonly") || self.p.lock.is_some(), "readonly", "").when(self.has("autofocus"), "autofocus", "")
            .when(self.p.label.is_none(), "aria-label", &self.title());
        if !self.frozen() {
            input = input.on("input", act(Deed::Type)).on("keydown", act(Deed::TypeKey)).on("focusout", act(Deed::Leave));
        }
        input.main = true;
        let heard = mood.text.as_ref().filter(|text| !text.trim().is_empty()).map(|text| self.hear(text).and_then(|times| self.said(&times)));
        let chip = heard.map(|heard| part("span", "ot-clk-heard").key("heard").set("aria-hidden", "true").when(heard.is_none(), "data-lost", "true").say(heard.unwrap_or_else(|| "?".into())));
        std::iter::once(self.described(input, told)).chain(chip).collect()
    }

    fn segments<N>(&self, mood: &Mood, value: &str, told: Option<&(&'static str, String)>) -> Part<N> {
        let bits = self.bits(mood, value);
        let per = self.reels().len();
        let mut group = part("span", "ot-clk-segs").set("dir", "ltr").set("role", "group").set("aria-label", self.title());
        for (place, (side, reel)) in self.segs().into_iter().enumerate() {
            let first = place % per == 0;
            if side == 1 && first {
                group = group.add(part("span", "ot-clk-dash").set("aria-hidden", "true").say("–"));
            } else if !first && reel != Reel::Half && self.reels()[place % per - 1] != Reel::Half {
                group = group.add(part("span", "ot-clk-colon").set("aria-hidden", "true").say(":"));
            }
            let bit = bits[place];
            let text = match &mood.raw {
                Some((at, raw)) if *at == place => raw.clone(),
                _ => self.bit_text(reel, bit),
            };
            let (least, most) = self.bit_edge(reel);
            let end = if self.range() { if side == 0 { format!("{} ", self.tongue.word(Word::From)) } else { format!("{} ", self.tongue.word(Word::To)) } } else { String::new() };
            let mut one = part("input", crate::tw("ot-clk-seg", self.p.input_class.as_deref())).set("id", self.seg_id(place)).set("type", "text").set("form", "").set("role", "spinbutton")
                .set("aria-label", format!("{end}{}", self.reel_name(reel))).set("aria-valuemin", least.to_string()).set("aria-valuemax", most.to_string())
                .put("aria-valuenow", bit.map(|bit| bit.to_string())).set("aria-valuetext", bit.map_or_else(|| "Empty".into(), |bit| self.bit_text(reel, Some(bit))))
                .set("value", text).set("placeholder", "––").set("inputmode", if reel == Reel::Half { "text" } else { "numeric" }).set("autocomplete", "off").set("enterkeyhint", "next")
                .when(reel == Reel::Half, "data-half", "true").when(self.has("disabled"), "disabled", "").when(self.has("readonly") || self.p.lock.is_some(), "readonly", "")
                .when(self.has("autofocus") && place == 0, "autofocus", "");
            if !self.frozen() {
                one = one.on("input", act(Deed::Seg(place))).on("keydown", act(Deed::SegKey(place))).on("focusin", act(Deed::SegFocus(place)));
            }
            one.main = place == 0;
            group = group.add(self.described(one, told));
        }
        group
    }

    fn extras<N>(&self, value: &str) -> Vec<Part<N>> {
        let live = !self.frozen();
        let mut out: Vec<Part<N>> = Vec::new();
        if let Some((long, over)) = self.length_of(&self.times(value)) {
            out.push(part("span", "ot-clk-soft").key("long").say(if over { format!("{} +1", length(long)) } else { length(long) }));
        }
        if self.has("loading") || self.p.loading == Some(true) {
            out.push(spinner().key("busy"));
        }
        if live && self.has("clear") && !value.is_empty() {
            out.push(tool(self.tongue.word(Word::Clear), icons::x(), Deed::Clear).key("clear"));
        }
        if self.has("stepper") && !self.range() && !self.many() {
            let one = |name: &str, svg: String, back: bool| {
                let step = button("ot-clk-step", act(Deed::Step(back))).set("aria-label", name).set("tabindex", "-1").when(!live, "disabled", "").add(Kid::Draw(svg));
                if live { step.on("pointerdown", act(Deed::Push(back))).on("pointerup", act(Deed::Hush)).on("pointerleave", act(Deed::Hush)).on("pointercancel", act(Deed::Hush)) } else { step }
            };
            out.push(part("span", "ot-clk-steps").key("steps").add(one("Later", icons::chevron_up().to_string(), false)).add(one("Earlier", icons::chevron_down().to_string(), true)));
        }
        out
    }

    fn field<N>(&self, mood: &Mood, value: &str, told: Option<&(&'static str, String)>) -> Part<N> {
        let p = &self.p;
        let lead = p.icon.clone().unwrap_or_else(|| Visual::Svg(if self.duration() { icons::timer().to_string() } else { icons::clock().to_string() }));
        let shown = self.field_text(mood, value);
        let form = p.trigger.as_deref().filter(|form| ["icon", "text", "big"].contains(form));
        let open = |class: &str| {
            let mut open = self.described(self.opener(part("button", class)), told).set("id", self.id.clone()).key("open").when(self.has("autofocus"), "autofocus", "");
            if !self.frozen() {
                open = open.on("keydown", act(Deed::FieldKey));
            }
            open.main = true;
            open
        };
        let name = |text: &str| format!("{}: {text}", self.title());
        if let Some(form) = form {
            let text = shown.clone().unwrap_or_else(|| self.hold_text());
            let face = open(&crate::tw("ot-clk-open", p.box_class.as_deref())).set("data-form", form).set("aria-label", name(&text)).when(shown.is_none(), "data-empty", "true");
            return match form {
                "icon" => face.set("title", text).add(sign("ot-wh-icon", lead)),
                "text" => face.add(part("span", "").say(text)).add(icon("ot-clk-down", icons::chevron_down())),
                _ => face.all(text.chars().enumerate().map(|(place, letter)| part("span", if letter.is_ascii_digit() { "ot-clk-flip" } else { "ot-clk-sep" }).key(format!("{place}{letter}")).say(letter.to_string()))),
            };
        }
        let round = p.look.radius.map_or("", Radius::class);
        let mut well = part("div", crate::tw(&cx(&["ot-wh-box", round]), p.box_class.as_deref())).when(told.is_some_and(|told| told.0 == "bad"), "data-bad", "true").when(self.has("disabled"), "data-off", "true");
        let parts = self.face() == "parts";
        if parts || self.has("typed") {
            well = well.add(sign("ot-wh-icon", lead).key("icon"));
            well = if parts { well.add(self.segments(mood, value, told).key("segs")) } else { well.all(self.typing(mood, value, told)) };
            return well.all(self.extras(value)).add(self.opener(part("button", "ot-wh-tool")).key("open").set("aria-label", "Open the clock").add(Kid::Draw(icons::chevron_down().to_string())));
        }
        let text = shown.clone().unwrap_or_else(|| self.hold_text());
        let zone = part("span", crate::tw("ot-wh-text", p.input_class.as_deref())).when(shown.is_none(), "data-empty", "true").say(text.clone());
        well.add(open("ot-wh-open").set("aria-label", name(&text)).add(sign("ot-wh-icon", lead)).add(zone)).all(self.extras(value))
    }

    fn world<N>(&self, mood: &Mood, value: &str) -> Option<Part<N>> {
        if self.zones.is_empty() || self.duration() {
            return None;
        }
        let at = mood.aim.or(self.times(value).into_iter().flatten().next());
        let home = self.home()?;
        let one = |(name, shift): &(String, i32)| {
            let there = at.map(|at| at as i32 - home + shift);
            let day = there.map_or(0, |there| there.div_euclid(DAY as i32));
            let text = there.map_or_else(|| "--:--".into(), |there| self.show(there.rem_euclid(DAY as i32) as u32));
            part("span", "ot-clk-zone").add(part("span", "").say(name.clone())).add(part("b", "").say(text)).all((day != 0).then(|| part("sup", "").set("role", "note").set("aria-label", if day > 0 { "next day" } else { "the day before" }).say(format!("{day:+}"))))
        };
        Some(part("div", "ot-clk-zones").set("role", "group").set("aria-label", "In other places").add(icon("ot-clk-sun", icons::globe())).all(self.zones.iter().map(one)))
    }

    pub(super) fn paint<N>(&self, mind: &Mind, value: &str, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.clock);
        let motion = p.animate.as_deref().filter(|name| MOTIONS.contains(name));
        let face = Face { look: &p.look, mark: None, motion, own: None, off: None, box_class: None, radio: false };
        let told = self.told(mind);
        let inline = self.has("inline");
        let paint = match p.look.variant {
            Some(Variant::Solid) => Some("solid"),
            Some(Variant::Link) => Some("ghost"),
            _ => None,
        };
        let mut root = face.root(&self.uid, "ot-wh ot-clk", mind).set("data-face", self.panel_face()).put("data-tone", paint.map(Into::into))
            .when(tongue(p.lang.as_deref()).rtl(), "dir", "rtl")
            .when(self.has("underline"), "data-line", "true").when(self.frozen(), "data-off", "true").when(mood.hold.is_some(), "data-hold", "true")
            .when(mood.note.as_ref().is_some_and(|note| !note.inside), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" });
        let star = self.has("required").then(|| part("span", "ot-wh-star").set("aria-hidden", "true").say("*"));
        let soft = self.has("optional").then(|| part("span", "ot-wh-soft").say("Optional"));
        if let Some(label) = &p.label {
            let words = part(if inline { "span" } else { "label" }, crate::tw("ot-wh-label", p.label_class.as_deref()));
            root = root.add(part("div", "ot-wh-top").add((if inline { words } else { words.set("for", self.id.clone()) }).say(label.clone()).all(star)).all(soft));
        }
        if inline {
            let card = self.described(part("div", crate::tw("ot-clk-panel ot-clk-card", p.panel_class.as_deref())).set("role", "group").set("aria-label", self.title()), told.as_ref().filter(|told| told.0 != "bad"));
            root = root.add(card.add(self.body(mood, value)));
        } else {
            let panel = part("div", crate::tw(&cx(&["ot-clk-panel ot-wh-panel", POP_CARD, POP_SURFACE, "p-3 rounded-2xl"]), p.panel_class.as_deref())).set("id", self.pop()).set("popover", "auto").set("role", "dialog").set("aria-label", self.title());
            root = root.add(self.field(mood, value, told.as_ref())).add(panel.add(self.body(mood, value)));
        }
        root = root.all(self.world(mood, value));
        if let Some(name) = &p.name {
            let hidden = |text: String| part("input", "").set("type", "hidden").set("name", name.clone()).set("value", text);
            root = if self.has("each") { root.all(self.times(value).into_iter().flatten().map(|at| hidden(stamp(at, self.has("seconds"))).key(format!("v{at}")))) } else { root.add(hidden(value.to_string())) };
        }
        if self.has("required") {
            let times = self.times(value);
            let whole = !times.is_empty() && times.iter().all(Option::is_some);
            root = root.add(part("input", "ot-clk-must").set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true").set("value", if whole { "yes" } else { "" }));
        }
        root = root.all(told.map(|(tone, text)| message(&self.id, tone, &text)));
        if let Some(at) = mood.note.as_ref().filter(|note| !note.inside).and_then(|note| note.offer) {
            root = root.add(button("ot-clk-offer", act(Deed::Offer(at))).key("offer").say(format!("Use {}", self.show(at))));
        }
        root = root.all(slots.kids.into_iter().map(Kid::Own));
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues.extend(self.marks.iter().filter_map(|mark| mark.hue));
        let words: Vec<&str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        wants.shape = [BOX, &clock_css::sheet(&words, motion, self.panel_face())].concat();
        let said = if self.many() && !value.is_empty() { format!("{}. {}", mind.said, plural(self.times(value).len(), "time", "times")) } else { mind.said.clone() };
        root.add(part("span", "ot-wh-live").set("role", "status").say(if mind.live { said } else { String::new() })).add(samples()).add(face.style(&wants, ""))
            .add(part("style", "").add(Kid::Text(self.moving(mood, value))))
    }

    fn moving(&self, mood: &Mood, value: &str) -> String {
        let me = format!(".ot-ck-{}", self.uid);
        let at = self.base(mood, value);
        let mut out = format!("{me}{{--clk-ms:{}ms}}", mood.pace.max(90));
        match self.panel_face() {
            "wheel" => {
                out.push_str(&format!("{me}{{--clk-row:{}px;--clk-curve:{:.1}px}}", self.row_size(), self.curve()));
                let mut seen: Vec<i64> = Vec::new();
                for reel in self.reels() {
                    let (to, was) = (self.spot_at(mood, reel, at), mood.was[reel as usize]);
                    let was = if (was - to).abs() > 45.0 { to } else { was };
                    out.push_str(&format!("{me} [data-reel=\"{}\"] .ot-clk-roll{{--clk-p:{to:.3}}}", reel as usize));
                    seen.extend(to.min(was).floor() as i64 - 4..=to.max(was).ceil() as i64 + 4);
                }
                seen.sort_unstable();
                seen.dedup();
                for place in seen {
                    out.push_str(&format!("{me} [data-at=\"{place}\"]{{--i:{place}}}"));
                }
            }
            "clock" => {
                let (outer, inner) = self.rings();
                out.push_str(&format!("{me}{{--clk-dial:{}px;--clk-outer:{outer}px;--clk-inner:{inner}px;--clk-hub:{}px}}{me} .ot-clk-hand{{rotate:{:.2}deg}}", self.dial(), if self.half() { self.half_width() * 1.3 } else { self.half_width() }, self.turn_at(mood, at)));
                for place in 0..24 {
                    let (sin, cos) = (f64::from(place + 1) * 30.0).to_radians().sin_cos();
                    let far = if place < 12 { outer } else { inner };
                    out.push_str(&format!("{me} .ot-clk-n:nth-child({}){{translate:{:.1}px {:.1}px}}", place + 1, sin * far, -cos * far));
                }
                if let Some(now) = self.has("live").then(|| self.now()).flatten() {
                    out.push_str(&format!("{me} .ot-clk-live-hand{{rotate:{:.1}deg}}", if self.stage(mood) == Reel::Hour { f64::from(now % HALF) / 120.0 } else { self.angle(self.stage(mood), now) }));
                }
            }
            "strip" => {
                let px = |seconds: i64| seconds as f64 / f64::from(HOUR) * RULE;
                let count = i64::from(self.hours.end() / HOUR + 1);
                out.push_str(&format!("{me}{{--clk-hour:{RULE}px;--clk-wide:{}px}}{me} .ot-clk-ruler{{translate:{:.1}px 0}}", px(count * i64::from(HOUR)), -self.rule_at(mood, at)));
                for (place, piece) in self.pieces(mood, value).iter().enumerate() {
                    out.push_str(&format!("{me} .ot-clk-piece:nth-child({}){{left:{:.1}px;width:{:.1}px}}", place + 1, px(piece.from), px(piece.long)));
                }
            }
            _ => {}
        }
        if self.has("daylight") && !self.duration() {
            let day = if (330..1230).contains(&(at / 60)) { (f64::from(at / 60) - 330.0) / 900.0 } else { (f64::from((at / 60 + 1440 - 1230) % 1440)) / 540.0 };
            let high = (day * std::f64::consts::PI).sin();
            out.push_str(&format!("{me} .ot-clk-orb{{left:{:.1}%;top:{:.1}%}}", 8.0 + day * 84.0, 74.0 - high * 52.0));
        }
        out
    }
}

const SPILL: u32 = 6;

struct Piece {
    from: i64,
    long: i64,
    kind: &'static str,
    text: String,
    hue: Option<&'static str>,
}
