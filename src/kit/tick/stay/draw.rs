use super::phrase::Span;
use super::{Deed, Grip, Kit, Mood, Pair, FLEX, UNITS};
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::tick::css::Wants;
use crate::kit::tick::month::{board, months, sheet, years, Cell, Sheet};
use crate::kit::tick::month_css::{BOX, MONTH};
use crate::kit::tick::{button, message, part, samples, sign, spinner, stay_css, Act, Face, Kid, Mind, Part, Slots};
use crate::kit::when::Word;
use crate::kit::cx;
use crate::{icons, Visual};

const TRIGGERS: [&str; 3] = ["chip", "text", "icon"];

struct Seen {
    ends: (Option<Date>, Option<Date>),
    live: bool,
}

fn act(deed: Deed) -> Act {
    Act::Stay(deed)
}

fn band(date: Date, (from, to): Span) -> &'static str {
    match (date == from, date == to) {
        (true, true) => "one",
        (true, _) => "from",
        (_, true) => "to",
        _ if date > from && date < to => "mid",
        _ => "",
    }
}

fn word<N>(class: &str, deed: Deed, text: impl Into<String>) -> Part<N> {
    button(class, act(deed)).say(text)
}

impl Kit {
    fn pop(&self) -> String {
        format!("{}-pop", self.id)
    }

    fn busy(&self) -> bool {
        self.has("loading") || self.p.loading == Some(true)
    }

    fn half_name(&self, late: bool) -> String {
        match (&self.p.labels, late) {
            (Some(labels), false) => labels.0.clone(),
            (Some(labels), true) => labels.1.clone(),
            (None, false) => self.tongue.word(Word::From).into(),
            (None, true) => self.tongue.word(Word::To).into(),
        }
    }

    fn blank(&self, late: bool) -> &'static str {
        match (&self.p.labels, late) {
            (Some(_), _) => "Add date",
            (None, false) => "Start date",
            (None, true) => "End date",
        }
    }

    fn half_text(&self, mood: &Mood, pair: &Pair, late: bool) -> Option<String> {
        let (from, to) = self.ends(pair);
        let date = if late { to } else { from }?;
        let time = self.timed().then(|| format!(", {}", self.clock(self.times(mood, pair)[usize::from(late)])));
        Some(self.text(date) + &time.unwrap_or_default())
    }

    fn opens<N>(&self, part: Part<N>, mood: &Mood, late: bool) -> Part<N> {
        if self.has("inline") {
            return part.on("click", act(Deed::Half(late)));
        }
        part.set("popovertarget", self.pop()).set("aria-haspopup", "dialog").when(mood.hold, "popovertargetaction", "show").on("click", act(Deed::Open(late)))
    }

    fn half<N>(&self, mood: &Mood, pair: &Pair, late: bool, now: bool, told: bool, bad: bool) -> Part<N> {
        let p = &self.p;
        let name = self.half_name(late);
        let text = self.half_text(mood, pair, late);
        let whole = p.label.as_ref().map_or(name.clone(), |label| format!("{label}, {name}"));
        let id = self.half_id(late);
        let cap = p.labels.is_some().then(|| part("span", "ot-st-cap").set("aria-hidden", "true").say(name));
        let tied = |part: Part<N>| part.when(bad, "aria-invalid", "true").when(told, "aria-describedby", &format!("{}-hint", self.id)).when(self.frozen(), "disabled", "").when(!late && self.has("autofocus"), "autofocus", "");
        if self.has("typed") {
            let typed = mood.typed.as_ref().filter(|(half, _)| *half == late).map(|(_, text)| text.clone());
            let mut input = tied(part("input", crate::tw("ot-wh-in", p.input_class.as_deref())).set("id", id).set("type", "text").set("form", "").set("autocomplete", "off").set("aria-label", whole)
                .set("value", typed.or(text).unwrap_or_default()).set("placeholder", p.placeholder.clone().filter(|_| !late).unwrap_or_else(|| self.blank(late).into()))
                .on("input", act(Deed::Type(late))).on("keydown", act(Deed::TypeKey(late))).on("focusin", act(Deed::Half(late))).on("focusout", act(Deed::TypeOut(late))));
            input.main = !late;
            return part("span", "ot-st-half").when(now, "data-now", "true").all(cap).add(input);
        }
        let said = format!("{whole}, {}", text.clone().unwrap_or_else(|| self.blank(late).into()));
        let mut face = tied(self.opens(part("button", crate::tw("ot-st-half", p.input_class.as_deref())).set("type", "button"), mood, late).set("id", id).set("aria-label", said).when(now, "data-now", "true"))
            .all(cap)
            .add(part("span", "ot-wh-text").when(text.is_none(), "data-empty", "true").say(text.unwrap_or_else(|| self.blank(late).into())));
        face.main = !late;
        face
    }

    fn icon<N>(&self) -> Part<N> {
        if self.busy() {
            return part("span", "ot-wh-icon ot-st-busy").key("busy").add(spinner());
        }
        sign("ot-wh-icon", self.p.icon.clone().unwrap_or_else(|| Visual::from(icons::calendar_range()))).key("icon")
    }

    fn tools<N>(&self, mood: &Mood, pair: &Pair) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let span = self.span(pair);
        if let Some((from, to)) = span.filter(|_| self.p.count.is_some()) {
            out.push(part("span", "ot-st-count").key("count").set("aria-hidden", "true").say(self.counted(self.length(from, to))));
        }
        if self.has("clear") && !self.frozen() && (!pair.0.is_empty() || !pair.1.is_empty()) {
            out.push(button("ot-wh-tool", act(Deed::Clear)).key("clear").set("aria-label", "Clear the dates").add(Kid::Draw(icons::x().to_string())));
        }
        if self.has("typed") && !self.has("inline") {
            let tool = part("button", "ot-wh-tool").key("open").set("type", "button").set("aria-label", "Open the calendar").when(self.frozen(), "disabled", "");
            out.push(self.opens(tool, mood, mood.late).add(Kid::Draw(icons::calendar_days().to_string())));
        }
        out
    }

    fn field<N>(&self, mood: &Mood, pair: &Pair, late: bool, told: bool, bad: bool) -> Part<N> {
        let p = &self.p;
        let boxed = || {
            part("div", crate::tw(&cx(&["ot-wh-box ot-st-box", p.look.radius.map_or("", |radius| radius.class())]), p.box_class.as_deref()))
                .when(bad, "data-bad", "true").when(self.has("disabled") || p.lock.is_some(), "data-off", "true").when(self.busy(), "aria-busy", "true")
        };
        let kind = p.trigger.as_deref().filter(|name| TRIGGERS.contains(name));
        let empty = pair.0.is_empty() && pair.1.is_empty();
        if kind.is_some() || (p.placeholder.is_some() && empty && !self.has("typed") && !self.has("split")) {
            let text = self.span(pair).map(|(from, to)| if from == to { self.text(from) } else { format!("{} – {}", self.text(from), self.text(to)) })
                .or_else(|| self.half_text(mood, pair, false).map(|text| format!("{text} – …")));
            let shown = text.clone().unwrap_or_else(|| p.placeholder.clone().unwrap_or_else(|| "Pick dates".into()));
            let name = p.label.as_ref().map_or(shown.clone(), |label| format!("{label}, {shown}"));
            let mut face = self.opens(part("button", crate::tw(if kind.is_some() { "ot-st-face" } else { "ot-wh-open" }, p.input_class.as_deref())).set("type", "button"), mood, false)
                .set("id", self.id.clone()).set("aria-label", name).put("data-as", kind.map(Into::into)).when(bad, "aria-invalid", "true").when(told, "aria-describedby", &format!("{}-hint", self.id))
                .when(self.frozen(), "disabled", "").when(self.has("autofocus"), "autofocus", "").when(kind == Some("icon"), "title", &shown)
                .add(self.icon());
            if kind != Some("icon") {
                face = face.add(part("span", "ot-wh-text").when(text.is_none(), "data-empty", "true").say(shown));
            }
            if matches!(kind, Some("chip" | "text")) {
                face = face.add(sign("ot-st-down", icons::chevron_down()));
            }
            face.main = true;
            return if kind.is_some() { part("div", "ot-st-anchor").add(face).all(self.tools(mood, pair)) } else { boxed().add(face).all(self.tools(mood, pair)) };
        }
        let now = |half: bool| half == late;
        if self.has("split") {
            let one = |half: bool| boxed().set("data-half", if half { "to" } else { "from" }).when(now(half), "data-now", "true").all((!half).then(|| self.icon())).add(self.half(mood, pair, half, now(half), told, bad));
            return part("div", "ot-st-two").add(one(false)).add(one(true).all(self.tools(mood, pair)));
        }
        let halves = part("div", "ot-st-halves").set("data-half", if late { "to" } else { "from" })
            .add(self.half(mood, pair, false, now(false), told, bad)).add(sign("ot-st-to", icons::arrow_right())).add(self.half(mood, pair, true, now(true), told, bad))
            .add(part("span", "ot-st-ink").set("aria-hidden", "true"));
        boxed().add(self.icon()).add(halves).all(self.tools(mood, pair))
    }

    fn seen(&self, mood: &Mood, value: &Pair) -> Seen {
        let ends = self.ends(self.held(mood, value));
        if let Some(pull) = &mood.pull {
            return Seen { ends: pull.span.map_or(ends, |(from, to)| (Some(from), Some(to))), live: pull.span.is_some() };
        }
        if let Some(over) = mood.hover {
            if let Some((from, to)) = self.single(over).filter(|span| self.p.length.is_none() || self.fault(*span).is_none()) {
                return Seen { ends: (Some(from), Some(to)), live: true };
            }
            if let Some(from) = ends.0.filter(|from| self.choosing(mood, value) && over >= *from && self.far(&self.reach(*from, over), over).is_none()) {
                return Seen { ends: (Some(from), Some(over)), live: true };
            }
        }
        Seen { ends, live: false }
    }

    fn sheets<N>(&self, mood: &Mood, value: &Pair, view: i32, lead: usize) -> Part<N> {
        let many = self.months();
        let scroll = self.has("scroll");
        let seen = self.seen(mood, value);
        let span = seen.ends.0.zip(seen.ends.1);
        let held = self.ends(self.held(mood, value));
        let last = Date::month_start(view + many - 1).month_end();
        let reach = held.0.map(|from| self.reach(from, last));
        let other = self.other(mood, span);
        let flex = self.flexed(mood);
        let best = self.best(view, held.0.zip(held.1));
        let tip = mood.pull.as_ref().map(|pull| if pull.grip == Grip::From { span.map_or(pull.at, |span| span.0) } else { span.map_or(pull.at, |span| if pull.at == span.0 { span.0 } else { span.1 }) }).or(mood.hover);
        let focus = [mood.focus, held.1.filter(|_| mood.late), held.0, held.1, self.rules.today].into_iter().flatten().find(|date| date.month_index() == view + lead as i32)
            .unwrap_or_else(|| Date::month_start(view + lead as i32));
        let cell = |date: Date| {
            let picked = span.map_or(seen.ends.0 == Some(date) || seen.ends.1 == Some(date), |(from, to)| date >= from && date <= to && self.choosing(mood, value));
            let why = if picked { None } else { self.day_fault(mood, value, reach.as_ref(), date) };
            let shut = why.is_some();
            let mut c = Cell { why, ..Cell::default() };
            if let Some(span) = span {
                c.band = band(date, span);
                c.on = date == span.0 || date == span.1;
            } else if seen.ends.0 == Some(date) || seen.ends.1 == Some(date) {
                c.on = true;
            }
            if c.band.is_empty() && !c.on {
                if let Some(other) = other {
                    c.band = band(date, other);
                    c.ghost = !c.band.is_empty();
                }
            }
            if let Some((from, to)) = span.filter(|_| flex > 0 && c.band.is_empty()) {
                if date >= from.add_days(-flex) && date <= to.add_days(flex) {
                    c.band = "mid";
                    c.ghost = true;
                }
            }
            if c.on {
                c.said = self.half_name(seen.ends.0 != Some(date));
            }
            for mark in self.marks.iter().filter(|mark| date >= mark.from && date <= mark.to) {
                c.dots.push(mark.hue);
                if !mark.text.is_empty() {
                    c.said = if c.said.is_empty() { mark.text.clone() } else { format!("{}, {}", c.said, mark.text) };
                }
            }
            let price = self.price(date);
            c.note = self.notes.iter().find(|(when, _)| *when == date).map(|(_, text)| text.clone()).or_else(|| price.filter(|_| !shut).map(|price| self.cash(price)));
            if best.is_some_and(|((from, to), _)| date >= from && date <= to) {
                c.hue = Some("emerald");
            }
            c
        };
        let acts = |date: Date| vec![("click", act(Deed::Day(date))), ("pointerdown", act(Deed::Grab(date))), ("pointerover", act(Deed::Over(date))), ("keydown", act(Deed::DayKey(date)))];
        let dress = |date: Date, mut face: Part<N>| {
            let mid = span.is_some_and(|(from, to)| date > from && date < to);
            if mid {
                if let Some((_, said)) = face.attrs.iter_mut().find(|(name, _)| *name == "aria-label") {
                    said.push_str(", in the range");
                }
                face = face.set("data-mid", "true");
            }
            if self.rules.open(date) && face.attrs.iter().any(|(name, _)| *name == "aria-disabled") {
                face = face.set("data-far", "true");
            }
            if held.0 == Some(date) || held.1 == Some(date) {
                face = face.set("data-end", "true");
            }
            if seen.live && tip == Some(date) {
                if let Some((from, to)) = span {
                    face = face.add(part("span", "ot-st-tip").set("aria-hidden", "true").say(self.counted(self.length(from, to))));
                }
            }
            if !self.has("inline") && date == focus {
                face = face.set("autofocus", "");
            }
            if self.closes(mood, date) {
                face = face.set("popovertarget", self.pop()).set("popovertargetaction", "hide");
            }
            face
        };
        let one = |at: i32| {
            let shown = view + at;
            let month = sheet(&Sheet {
                id: &self.id, month: shown, tongue: self.tongue, first: self.first, today: self.rules.today, focus, weeks: self.has("weeks"), fixed: !scroll, outside: false, weekends: self.has("weekends"),
                many: true, way: mood.way, day_class: self.p.day_class.as_deref(), grid_class: None,
            }, cell, acts, dress);
            let title = self.tongue.title(shown);
            let head = if scroll {
                part("span", "ot-mo-title").set("aria-hidden", "true").say(title)
            } else {
                button("ot-mo-title", act(Deed::Level(1, at as usize))).set("aria-expanded", "false").add(part("span", "").set("aria-live", "polite").say(title)).add(sign("ot-mo-down", icons::chevron_down()))
            };
            part("div", "ot-st-month").when(at as usize == lead, "data-lead", "true").add(part("div", "ot-st-head").add(head)).add(month)
        };
        part("div", "ot-st-months").set("data-many", many.min(4).to_string()).when(scroll, "data-scroll", "true").all((0..many).map(one))
    }

    fn arrow<N>(&self, mood: &Mood, value: &Pair, by: i32) -> Part<N> {
        let name = match (by < 0, mood.level) {
            (true, 0) => "Previous month",
            (false, 0) => "Next month",
            (true, 1) => "Previous year",
            (false, 1) => "Next year",
            (true, _) => "Earlier years",
            _ => "Later years",
        };
        let year = mood.board.div_euclid(12);
        let (open, narrow) = match mood.level {
            0 => {
                let (next, nudge) = self.turn(mood, value, by);
                (next.is_some() || nudge.is_some(), next.is_none() && nudge.is_some())
            }
            1 => (self.rules.year_open(year + by), false),
            _ => {
                let first = year - year.rem_euclid(12) + by * 12;
                ((first..first + 12).any(|year| self.rules.year_open(year)), false)
            }
        };
        let icon = if by < 0 { icons::chevron_left() } else { icons::chevron_right() };
        button("ot-mo-arrow", act(Deed::Step(by))).set("aria-label", name).set("data-side", if by < 0 { "back" } else { "next" }).when(!open, "disabled", "").when(narrow, "data-narrow", "true")
            .on("pointerover", act(Deed::Edge(by))).add(Kid::Draw(icon.to_string()))
    }

    fn jumps<N>(&self, mood: &Mood, value: &Pair) -> Part<N> {
        let on = self.ends(self.held(mood, value)).0;
        let year = mood.board.div_euclid(12);
        let first = year - year.rem_euclid(12);
        let title = if mood.level == 1 { year.to_string() } else { format!("{first} – {}", first + 11) };
        let head = button("ot-mo-title", act(Deed::Level(2, 0))).set("aria-expanded", "true").add(part("span", "").set("aria-live", "polite").say(title.clone())).add(sign("ot-mo-down", icons::chevron_down()));
        let grid = if mood.level == 1 {
            board(&title, mood.way, months(&self.id, mood.board, on, &self.rules, self.tongue, |at| act(Deed::Month(at)), |at| act(Deed::MonthKey(at))))
        } else {
            board(&title, mood.way, years(&self.id, mood.board, on, &self.rules, |at| act(Deed::Year(at)), |at| act(Deed::YearKey(at))))
        };
        part("div", "ot-st-jump").key("jump").add(part("div", "ot-st-head").add(head)).add(grid)
    }

    fn side<N>(&self, mood: &Mood, value: &Pair) -> Option<Part<N>> {
        let presets = self.presets();
        let rolls = self.has("rolling");
        if presets.is_empty() && !rolls {
            return None;
        }
        let now = self.span(self.held(mood, value));
        let shuts = |part: Part<N>| if self.stays() { part } else { part.set("popovertarget", self.pop()).set("popovertargetaction", "hide") };
        let found = presets.iter().position(|preset| now == Some(preset.span));
        let one = |(at, preset): (usize, &super::Preset)| {
            let on = found == Some(at);
            let fault = self.preset_fault(preset.span);
            let title = fault.clone().unwrap_or_else(|| self.words(preset.span));
            shuts(button(&crate::tw("ot-st-preset", self.p.preset_class.as_deref()), act(Deed::Preset(at)))).set("aria-pressed", on.to_string()).when(on, "data-on", "true").when(fault.is_some() || self.frozen(), "disabled", "")
                .set("title", title).add(part("span", "").say(preset.name.clone())).add(sign("ot-st-tick", icons::check()))
        };
        let list = part("div", "ot-st-presets").set("role", "group").set("aria-label", "Quick ranges").all(presets.iter().enumerate().map(one));
        let roll = rolls.then(|| {
            let units = part("span", "ot-st-units").set("role", "group").set("aria-label", "Unit").all(UNITS.iter().enumerate().map(|(at, unit)| {
                button("ot-st-unit", act(Deed::RollUnit(at))).set("aria-label", *unit).set("aria-pressed", (mood.unit == at).to_string()).say(&unit[..1])
            }));
            part("div", "ot-st-roll").set("role", "group").set("aria-label", "The last days, weeks or months").add(part("span", "").set("aria-hidden", "true").say("Last"))
                .add(part("input", "ot-st-num").set("type", "text").set("inputmode", "numeric").set("form", "").set("autocomplete", "off").set("maxlength", "4").set("aria-label", "How many")
                    .set("value", mood.roll.clone().unwrap_or_else(|| "14".into())).on("input", act(Deed::Roll)).on("keydown", act(Deed::RollKey)))
                .add(units)
                .add(shuts(button("ot-st-go", act(Deed::RollGo))).set("aria-label", "Use it").when(self.rolled(mood).is_none(), "disabled", "").add(Kid::Draw(icons::arrow_right().to_string())))
        });
        Some(part("div", "ot-st-side").add(list).all(roll))
    }

    fn chips<N>(&self, name: &str, items: Vec<(String, bool, Deed)>, more: Option<String>) -> Part<N> {
        part("div", "ot-st-chips").set("role", "group").set("aria-label", name)
            .all(items.into_iter().map(|(text, on, deed)| word("ot-st-chip", deed, text).set("aria-pressed", on.to_string())))
            .all(more.map(|more| part("span", "ot-st-more").say(more)))
    }

    fn clocks<N>(&self, mood: &Mood, pair: &Pair) -> Part<N> {
        let times = self.times(mood, pair);
        let one = |late: bool| {
            let name = format!("{} time", self.half_name(late));
            let typed = mood.clock.as_ref().filter(|(half, _)| *half == late).map(|(_, text)| text.clone());
            let step = |by: i32| button("ot-st-nudge", act(Deed::ClockStep(late, by))).set("tabindex", "-1").set("aria-label", if by > 0 { format!("{name} later") } else { format!("{name} earlier") })
                .when(self.frozen(), "disabled", "").add(Kid::Draw(if by > 0 { icons::chevron_up() } else { icons::chevron_down() }.to_string()));
            part("div", "ot-st-clock").add(part("span", "ot-st-cap").set("aria-hidden", "true").say(name.clone()))
                .add(part("input", "ot-wh-in").set("type", "text").set("form", "").set("autocomplete", "off").set("aria-label", name.clone()).when(self.frozen(), "disabled", "")
                    .set("value", typed.unwrap_or_else(|| self.clock(times[usize::from(late)])))
                    .on("input", act(Deed::Clock(late))).on("keydown", act(Deed::ClockKey(late))).on("focusout", act(Deed::ClockOut(late))))
                .add(part("span", "ot-st-nudges").add(step(1)).add(step(-1)))
        };
        part("div", "ot-st-clocks").add(one(false)).add(one(true))
    }

    fn sum<N>(&self, mood: &Mood, value: &Pair) -> Part<N> {
        let seen = self.seen(mood, value);
        let span = seen.ends.0.zip(seen.ends.1);
        let fault = mood.why.clone().or_else(|| {
            let (from, over) = self.ends(self.held(mood, value)).0.zip(mood.hover)?;
            (self.choosing(mood, value) && over >= from && !seen.live && self.single(over).is_none()).then(|| self.far(&self.reach(from, over), over)).flatten()
        });
        let text = fault.clone().or_else(|| span.map(|span| self.words(span))).unwrap_or_else(|| match seen.ends.0 {
            Some(from) => match &self.p.labels {
                Some(labels) => format!("{} – {}?", self.brief(from), labels.1),
                None => format!("{} – {}", self.brief(from), self.prompt(true).to_lowercase()),
            },
            None => self.prompt(false),
        });
        let price = span.and_then(|span| self.total(span)).map(|(sum, many)| {
            let each = if self.nights() { "a night" } else { "a day" };
            format!("{} total, {} {each}", self.cash(sum), self.cash((sum / many as f64).round()))
        });
        part("div", "ot-st-sum").when(mood.shakes > 0 && mood.why.is_some(), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" })
            .add(part("span", "ot-st-line").when(fault.is_some(), "data-bad", "true").say(text))
            .all((!self.prices.is_empty()).then(|| part("span", "ot-st-price").say(price.unwrap_or_else(|| format!("Prices are for one {}", if self.nights() { "night" } else { "day" })))))
    }

    fn panel<N>(&self, mood: &Mood, value: &Pair) -> Vec<Part<N>> {
        let (view, lead) = self.view(mood, value);
        let pair = self.held(mood, value);
        let span = self.span(pair);
        let inline = self.has("inline");
        let shuts = |part: Part<N>| if inline { part } else { part.set("popovertarget", self.pop()).set("popovertargetaction", "hide") };
        let mut stage = part("div", "ot-st-stage").when(mood.level > 0, "data-under", "true").add(self.sheets(mood, value, view, lead));
        if mood.level > 0 {
            stage = stage.add(self.jumps(mood, value));
        }
        if !self.has("scroll") {
            stage = stage.add(self.arrow(mood, value, -1)).add(self.arrow(mood, value, 1));
        }
        let mut main = part("div", "ot-st-main").add(stage);
        if let Some(((from, to), sum)) = self.best(view, span) {
            main = main.add(button("ot-st-best", act(Deed::Best)).when(self.frozen(), "disabled", "").add(sign("ot-wh-icon", icons::sparkles()))
                .add(part("span", "").say(format!("Cheapest {}: {} – {}", self.counted(self.length(from, to)), self.brief(from), self.brief(to)))).add(part("b", "").say(self.cash(sum))));
        }
        if self.timed() {
            main = main.add(self.clocks(mood, pair));
        }
        if self.flexes() {
            let now = self.flexed(mood);
            let text = |many: i64| match many {
                0 => "Exact dates".to_string(),
                1 => "± 1 day".into(),
                many => format!("± {many} days"),
            };
            main = main.add(self.chips("Flexible dates", FLEX.iter().enumerate().map(|(at, many)| (text(*many), *many == now, Deed::Flex(at))).collect(), None));
        }
        if self.compares() {
            let now = self.comparing(mood);
            let names = ["No comparison", "Previous period", "Previous year"];
            let more = self.other(mood, span).map(|(from, to)| format!("vs {} – {}", self.text(from), self.text(to)));
            main = main.add(self.chips("Compare with", names.iter().enumerate().map(|(at, name)| (name.to_string(), at == now, Deed::Compare(at))).collect(), more));
        }
        let mut ends = part("div", "ot-st-ends");
        if (!pair.0.is_empty() || !pair.1.is_empty()) && !self.frozen() {
            ends = ends.add(word("ot-wh-word", Deed::Clear, self.tongue.word(Word::Clear)).key("clear"));
        }
        if self.has("confirm") {
            let half = mood.draft.is_some() && span.is_none() && !pair.0.is_empty();
            let apply = word("ot-wh-word", Deed::Apply, self.tongue.word(Word::Apply)).key("apply").set("data-main", "true").when(half || mood.draft.is_none(), "aria-disabled", "true");
            ends = ends.add(shuts(word("ot-wh-word", Deed::Cancel, self.tongue.word(Word::Cancel))).key("cancel")).add(if half { apply } else { shuts(apply) });
        } else if !inline && span.is_some() {
            let done = Some(self.tongue.word(Word::Apply)).filter(|word| *word != "Apply").unwrap_or("Done");
            ends = ends.add(shuts(part("button", "ot-wh-word").key("done").set("type", "button").set("data-go", "true").say(done)));
        }
        let foot = part("div", "ot-wh-foot ot-st-foot").add(self.sum(mood, value)).add(ends);
        vec![part("div", "ot-st-body").all(self.side(mood, value)).add(main), foot]
    }

    fn said(&self, mood: &Mood, value: &Pair) -> Option<(&'static str, String)> {
        let p = &self.p;
        if let Some(slip) = &mood.slip {
            return Some(("bad", slip.clone()));
        }
        let given = [("bad", &p.error), ("good", &p.good), ("warn", &p.warn), ("lock", &p.lock)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)));
        given.or_else(|| {
            let lost = self.has("required") && mood.shut && !mood.open && self.span(value).is_none();
            lost.then(|| ("bad", "Pick both dates".to_string()))
        }).or_else(|| p.hint.clone().map(|hint| ("hint", hint)))
    }

    fn hidden<N>(&self, mood: &Mood, value: &Pair) -> Vec<Part<N>> {
        let hidden = |name: String, text: String| part("input", "").set("type", "hidden").set("name", name).set("value", text);
        let (one, two) = match self.ends(value) {
            (Some(from), _) if value.1.starts_with(&from.to_string()) && !value.0.starts_with(&from.to_string()) => (value.1.clone(), value.0.clone()),
            _ => value.clone(),
        };
        let mut out = Vec::new();
        if let Some(names) = &self.p.names {
            out.extend([hidden(names.0.clone(), one.clone()), hidden(names.1.clone(), two.clone())]);
        }
        let Some(name) = &self.p.name else { return out };
        match &self.p.join {
            Some(join) => out.push(hidden(name.clone(), if one.is_empty() && two.is_empty() { String::new() } else { format!("{one}{join}{two}") })),
            None if self.p.names.is_none() => out.extend([hidden(format!("{name}_start"), one), hidden(format!("{name}_end"), two)]),
            None => {}
        }
        if self.compares() {
            let (from, to) = self.other(mood, self.span(value)).map_or((String::new(), String::new()), |(from, to)| (from.to_string(), to.to_string()));
            out.extend([hidden(format!("{name}_compare_start"), from), hidden(format!("{name}_compare_end"), to)]);
        }
        if self.flexes() {
            out.push(hidden(format!("{name}_flex"), self.flexed(mood).to_string()));
        }
        out
    }

    pub(super) fn paint<N>(&self, mind: &Mind, value: &Pair, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.stay);
        let motion = p.animate.as_deref().filter(|name| stay_css::MOTIONS.contains(name));
        let face = Face { look: &p.look, mark: None, motion, own: None, off: None, box_class: None, radio: false };
        let said = self.said(mood, value);
        let bad = matches!(said, Some(("bad", _)));
        let late = self.late(mood, value);
        let inline = self.has("inline");
        let whole = self.span(self.held(mood, value)).is_some();
        let mut root = face.root(&self.uid, "ot-wh ot-st", mind)
            .when(self.has("underline"), "data-line", "true").when(self.has("split"), "data-split", "true").when(mood.pull.is_some(), "data-pull", "true")
            .when(self.choosing(mood, value) || mood.hover.is_some() || mood.pull.is_some(), "data-asks", "true").when(whole && !self.frozen(), "data-whole", "true")
            .when(self.has("shift"), "data-shift", "true").when(!self.prices.is_empty() || !self.notes.is_empty(), "data-notes", "true").when(self.tongue.rtl(), "dir", "rtl")
            .on("pointerup", act(Deed::Up));
        let fielded = !inline || self.has("typed");
        if let Some(text) = &p.label {
            let label = part(if fielded { "label" } else { "span" }, crate::tw("ot-wh-label", p.label_class.as_deref())).when(fielded, "for", &self.id).say(text.clone())
                .all(self.has("required").then(|| part("span", "ot-wh-star").set("aria-hidden", "true").say("*")));
            root = root.add(part("div", "ot-wh-top").add(label).all(self.has("optional").then(|| part("span", "ot-wh-soft").say("Optional"))));
        }
        let name = p.label.clone().unwrap_or_else(|| "Choose dates".into());
        if fielded {
            let field = self.field(mood, value, late, said.is_some(), bad);
            root = root.add(if self.has("stepper") {
                let off = self.span(value).is_none() || self.frozen();
                let one = |by: i32| button("ot-st-jog", act(Deed::Shift(by))).set("aria-label", if by < 0 { "Earlier, by the same length" } else { "Later, by the same length" })
                    .when(off || self.span(value).map_or(true, |span| self.preset_fault(super::moved(span, by, self.nights())).is_some()), "disabled", "")
                    .add(Kid::Draw(if by < 0 { icons::chevron_left() } else { icons::chevron_right() }.to_string()));
                part("div", "ot-st-row").add(one(-1)).add(field).add(one(1))
            } else {
                field
            });
        }
        let body = self.panel(mood, value);
        root = root.add(if inline {
            part("div", crate::tw("ot-wh-panel ot-st-panel ot-st-card", p.panel_class.as_deref())).set("role", "group").set("aria-label", name).on("pointerover", act(Deed::Leave)).all(body)
        } else {
            let class = crate::tw(&cx(&["ot-wh-panel ot-st-panel", POP_CARD, POP_MOTION, POP_SURFACE]), Some(&cx(&["p-3", p.panel_class.as_deref().unwrap_or_default()])));
            part("div", class).set("id", self.pop()).set("popover", "auto").set("role", "dialog").set("aria-label", name).on("pointerover", act(Deed::Leave)).on("toggle", act(Deed::Toggle)).all(body)
        });
        root = root.all(self.hidden(mood, value));
        if self.has("required") {
            root = root.add(part("input", "ot-st-must").set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true").set("value", if self.span(value).is_some() { "yes" } else { "" }));
        }
        root = root.all(said.map(|(tone, text)| message(&self.id, tone, &text))).all(slots.kids.into_iter().map(Kid::Own));
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues.extend(self.marks.iter().filter_map(|mark| mark.hue));
        if self.has("cheapest") {
            wants.hues.push(hue(crate::Color::Emerald));
        }
        let words: Vec<&str> = stay_css::SKINS.iter().map(|(name, _)| *name).filter(|name| self.has(name)).collect();
        wants.shape = [MONTH, BOX, &stay_css::sheet(&words)].concat();
        root.add(part("span", "ot-wh-live").set("role", "status").say(mind.said.clone())).add(samples()).add(face.style(&wants, ""))
    }
}
