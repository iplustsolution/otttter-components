use super::{listed, words, Deed, Guess, Held, Kit, Mood, Unit};
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::tick::css::Wants;
use crate::kit::tick::month::{bar, board, months, sheet, years, Bar, Cell, Choice, Sheet};
use crate::kit::tick::month_css::{BOX, MONTH};
use crate::kit::tick::{button, day_css, message, part, samples, sign, spinner, Act, Face, Kid, Mind, Part, Slots};
use crate::kit::when::{Time, Word};
use crate::kit::{cx, many_css};
use crate::{icons, Color, Visual};

const SKINS: [&str; 6] = ["glow", "neon", "aurora", "clay", "raised", "crystal"];
const MOTIONS: [&str; 6] = ["slide", "drop", "fade", "zoom", "flip", "none"];
const PLACES: [&str; 6] = ["top", "left", "right", "end", "middle", "bottom"];
const TRIGGERS: [&str; 3] = ["button", "icon", "text"];

fn act(deed: Deed) -> Act {
    Act::Day(deed)
}

fn soon(deed: Deed) -> Act {
    Act::Day(Deed::Soon(Box::new(deed)))
}

fn dot<N>(tone: Option<&'static str>) -> Part<N> {
    part("i", "ot-day-dot").put("data-hue", tone.map(Into::into))
}

impl Kit {
    fn pop(&self) -> String {
        format!("{}-pop", self.id)
    }

    fn shuts<N>(&self, made: Part<N>, on: bool) -> Part<N> {
        if on && !self.has("inline") && !self.frozen() {
            made.set("popovertarget", self.pop()).set("popovertargetaction", "hide")
        } else {
            made
        }
    }

    fn name(&self) -> String {
        self.p.label.clone().unwrap_or_else(|| "Pick a date".into())
    }

    fn empty_text(&self) -> String {
        self.p.placeholder.clone().unwrap_or_else(|| match self.unit {
            _ if self.many() => "Pick dates",
            Unit::Day if self.writes() => "Type a date, like next fri",
            Unit::Day => "Pick a date",
            Unit::Week => "Pick a week",
            Unit::Month => "Pick a month",
            Unit::Quarter => "Pick a quarter",
            Unit::Year => "Pick a year",
        }.into())
    }

    fn icon(&self) -> Visual {
        self.p.icon.clone().unwrap_or_else(|| Visual::Svg(icons::calendar().to_string()))
    }

    fn tool<N>(&self, deed: Deed, name: &str, icon: String) -> Part<N> {
        button("ot-wh-tool", act(deed)).set("aria-label", name).set("title", name).add(Kid::Draw(icon))
    }

    fn badge<N>(&self, held: &Held) -> Option<Part<N>> {
        let day = *held.days.first()?;
        let (text, tone) = if self.has("birthday") {
            (self.age(held)?, "calm")
        } else if self.has("countdown") {
            let left = day.days() - self.today?.days();
            let text = match left {
                2.. if self.english() => format!("{left} days left"),
                ..=-2 if self.english() => format!("{} days late", -left),
                _ => self.away(day)?,
            };
            (text, match left { ..=-1 => "late", 0..=2 => "hot", 3..=7 => "warm", _ => "calm" })
        } else {
            return None;
        };
        Some(part("span", "ot-day-badge").key(text.clone()).set("data-tone", tone).say(text))
    }

    fn extras<N>(&self, held: &Held) -> Vec<Part<N>> {
        let soft = |text: String| part("span", "ot-day-soft").say(text);
        let away = held.days.first().filter(|_| self.has("relative") && !self.many()).and_then(|day| self.away(*day));
        let mut out: Vec<Part<N>> = Vec::new();
        out.extend(away.map(soft));
        out.extend(self.badge(held));
        out.extend(self.p.zone.clone().filter(|_| self.timed()).map(soft));
        out.extend(self.p.suffix.clone().map(soft));
        out
    }

    fn opener<N>(&self, held: &Held, told: bool, bad: bool) -> Part<N> {
        let empty = held.days.is_empty();
        let text = match (empty, self.many()) {
            (true, _) => self.empty_text(),
            (_, true) => "Add".into(),
            _ => self.text(held),
        };
        let kind = self.trigger();
        let class = if kind.is_some() { "ot-day-chip" } else { "ot-wh-open" };
        let mut made = part("button", crate::tw(class, self.p.input_class.as_deref())).key("open")
            .set("type", "button").set("id", self.id.clone()).set("popovertarget", self.pop()).set("aria-haspopup", "dialog")
            .when(self.frozen(), "disabled", "").when(self.has("autofocus"), "autofocus", "")
            .when(told, "aria-describedby", &format!("{}-hint", self.id)).when(bad, "aria-invalid", "true")
            .on("click", act(Deed::Open)).on("keydown", act(Deed::Key));
        made.main = true;
        if kind == Some("icon") {
            let said = if empty { self.name() } else { format!("{}, {}", self.name(), self.text(held)) };
            return made.set("aria-label", said.clone()).set("title", said).when(!empty, "data-full", "true").add(sign("ot-wh-icon", self.icon()));
        }
        if kind.is_some() {
            made = made.put("aria-label", self.p.label.as_ref().filter(|_| !empty).map(|label| format!("{label}, {text}")));
            let shown = if empty && self.p.placeholder.is_none() { self.p.label.clone().unwrap_or(text) } else { text };
            made = if kind == Some("button") { made.add(sign("ot-wh-icon", self.icon())) } else { made };
            return made.add(part("span", "ot-wh-text").key(shown.clone()).say(shown)).all(self.extras(held)).add(sign("ot-day-down", icons::chevron_down()));
        }
        if self.p.label.is_some() {
            made = made.set("aria-labelledby", format!("{0}-label {0}", self.id));
        }
        if !self.many() {
            made = made.add(sign("ot-wh-icon", self.icon()));
        }
        let words = part("span", "ot-wh-text").key(text.clone()).when(empty || self.many(), "data-empty", "true").say(text);
        let made = made.all(self.p.prefix.clone().map(|text| part("span", "ot-day-soft").say(text))).add(words);
        if self.many() { made } else { made.all(self.extras(held)) }
    }

    fn trigger(&self) -> Option<&'static str> {
        TRIGGERS.into_iter().find(|kind| self.p.trigger.as_deref() == Some(kind)).filter(|_| !self.writes() && !self.splits() && !self.many())
    }

    fn input<N>(&self, mood: &Mood, value: &str, told: bool, bad: bool) -> Vec<Part<N>> {
        let held = self.read(value);
        let shown = Kit::typed(mood, value).map_or_else(|| self.typing_text(&held), str::to_string);
        let mask = words::hint_mask(self.tongue().order);
        let guesses = self.guesses(&shown).len();
        let open = mood.open && guesses > 0;
        let mut input = part("input", crate::tw("ot-wh-in", self.p.input_class.as_deref())).set("id", self.id.clone()).set("type", "text").set("form", "")
            .set("value", shown.clone()).set("placeholder", if self.masks() { self.p.placeholder.clone().unwrap_or_else(|| mask.into()) } else { self.empty_text() })
            .set("autocomplete", "off").set("spellcheck", "false").set("enterkeyhint", "done").when(self.masks(), "inputmode", "numeric")
            .set("role", "combobox").set("aria-autocomplete", "list").set("aria-expanded", open.to_string()).set("aria-controls", format!("{}-list", self.id))
            .put("aria-activedescendant", open.then(|| format!("{}-o{}", self.id, mood.spot.min(guesses - 1))))
            .when(self.p.label.is_none(), "aria-label", "Date").when(told, "aria-describedby", &format!("{}-hint", self.id)).when(bad, "aria-invalid", "true")
            .when(self.has("disabled"), "disabled", "").when(self.has("readonly") || self.p.lock.is_some(), "readonly", "").when(self.has("autofocus"), "autofocus", "");
        input.main = true;
        if !self.frozen() {
            input = input.on("input", act(Deed::Type)).on("keydown", act(Deed::TypeKey)).on("focusin", act(Deed::TypeIn)).on("focusout", act(Deed::Out));
        }
        let ghost = (self.masks() && !shown.is_empty()).then(|| part("span", "ot-day-ghost").set("aria-hidden", "true").add(part("span", "").say(shown.clone())).say(mask.get(shown.len()..).unwrap_or_default()));
        vec![part("span", "ot-day-type").key("type").all(ghost).add(input)]
    }

    fn bits_row<N>(&self, mood: &Mood, value: &str, told: bool, bad: bool) -> Vec<Part<N>> {
        let bits = self.bits(mood, value);
        let mut row = part("span", crate::tw("ot-day-bits", self.p.input_class.as_deref())).key("bits").set("role", "group").set("aria-label", self.name());
        let order = self.order();
        for (at, bit) in order.iter().copied().enumerate() {
            let (name, held, low, high) = [("Day", "dd", 1, 31), ("Month", "mm", 1, 12), ("Year", "yyyy", 1, 9999), ("Hour", "––", 0, 23), ("Minute", "––", 0, 59), ("AM or PM", "AM", 0, 1)][bit];
            if at > 0 {
                let between = match (bit, self.tongue().order) { (3, _) => " · ", (4, _) => ":", (5, _) => " ", (_, "ymd") => "-", _ => "/" };
                row = row.add(part("span", "ot-day-cut").set("aria-hidden", "true").say(between));
            }
            let number = if bit == 5 { Some(i32::from(bits[5] == "PM")) } else { bits[bit].parse::<i32>().ok() };
            let said = match (bit, number) {
                (1, Some(month @ 1..=12)) => self.tongue().month(month as u32).to_string(),
                (_, Some(_)) => bits[bit].clone(),
                _ => "Empty".into(),
            };
            let mut one = part("input", "ot-day-bit").set("id", self.bit_id(bit)).set("type", "text").set("form", "").set("role", "spinbutton").set("inputmode", if bit == 5 { "none" } else { "numeric" })
                .set("data-wide", if bit == 2 { "4" } else { "2" }).set("aria-label", name).set("placeholder", held).set("value", bits[bit].clone()).set("autocomplete", "off")
                .set("aria-valuemin", low.to_string()).set("aria-valuemax", high.to_string()).set("aria-valuenow", number.unwrap_or(low).to_string()).set("aria-valuetext", said)
                .when(told, "aria-describedby", &format!("{}-hint", self.id)).when(bad, "aria-invalid", "true")
                .when(self.has("disabled"), "disabled", "").when(bit == 5 || self.has("readonly") || self.p.lock.is_some(), "readonly", "").when(at == 0 && self.has("autofocus"), "autofocus", "");
            one.main = at == 0;
            if !self.frozen() {
                one = one.on("keydown", act(Deed::BitKey(bit))).on("focusin", act(Deed::BitIn(bit))).on("focusout", act(Deed::Out));
                one = if bit == 5 { one.on("click", act(Deed::Flip)) } else { one.on("input", act(Deed::Bit(bit))) };
            }
            row = row.add(one);
        }
        let rest = part("span", "ot-day-rest").key("rest");
        vec![row, if self.frozen() { rest } else { rest.on("click", act(Deed::Focus)) }]
    }

    fn chips<N>(&self, held: &Held) -> Option<Part<N>> {
        let chip = |day: &Date| {
            let text = self.short(*day);
            let made = part("span", "ot-day-one").key(day.to_string()).add(part("span", "").say(text.clone()));
            if self.frozen() { made } else { made.add(button("ot-day-x", act(Deed::Drop(*day))).set("aria-label", format!("Remove {text}")).add(Kid::Draw(icons::x().to_string()))) }
        };
        (self.many() && !held.days.is_empty()).then(|| part("span", "ot-day-chips").key("chips").all(held.days.iter().map(chip)))
    }

    fn field<N>(&self, mood: &Mood, value: &str, told: bool, bad: bool) -> Part<N> {
        let held = self.read(value);
        if self.trigger().is_some() {
            return self.opener(&held, told, bad);
        }
        let own = self.writes() || self.splits();
        let radius = self.p.look.radius.map_or("", |radius| radius.class());
        let mut field = part("div", crate::tw(&cx(&["ot-wh-box ot-day-box", radius]), self.p.box_class.as_deref())).key("box")
            .when(bad, "data-bad", "true").when(self.has("disabled"), "data-off", "true");
        if self.has("float") {
            field = field.all(self.label().map(|label| label.key("float").set("data-float", "true").when(!held.days.is_empty() || Kit::typed(mood, value).is_some_and(|text| !text.is_empty()) || self.splits(), "data-up", "true")));
        }
        if self.many() || (own && self.p.icon.is_some()) {
            field = field.add(sign("ot-wh-icon", self.icon()).key("icon"));
        }
        if own {
            let none = Held::default();
            field = field.all(self.p.prefix.clone().map(|text| part("span", "ot-day-soft").key("prefix").say(text)));
            field = field.all(if self.writes() { self.input(mood, value, told, bad) } else { self.bits_row(mood, value, told, bad) });
            field = field.all(self.extras(if Kit::typed(mood, value).is_some() { &none } else { &held }));
        } else {
            field = field.all(self.chips(&held)).add(self.opener(&held, told, bad));
        }
        let typed = Kit::typed(mood, value).is_some_and(|text| !text.is_empty());
        if (!held.days.is_empty() || typed) && !self.frozen() && !self.has("noclear") && !self.has("required") {
            field = field.add(self.tool(Deed::Wipe, "Clear", icons::x().to_string()).key("wipe"));
        }
        if self.has("loading") || self.p.loading == Some(true) {
            field = field.add(spinner().key("busy"));
        }
        if own {
            field = field.add(self.tool(Deed::Open, "Open the calendar", icons::calendar_days().to_string()).key("open").set("popovertarget", self.pop()).set("aria-haspopup", "dialog").when(self.frozen(), "disabled", ""));
        }
        field
    }

    fn label<N>(&self) -> Option<Part<N>> {
        let text = self.p.label.clone()?;
        Some(part("label", crate::tw("ot-wh-label", self.p.label_class.as_deref())).set("id", format!("{}-label", self.id)).set("for", self.id.clone()).say(text)
            .all(self.has("required").then(|| part("span", "ot-wh-star").set("aria-hidden", "true").say("*"))))
    }

    fn list<N>(&self, mood: &Mood, value: &str) -> Part<N> {
        let text = Kit::typed(mood, value).unwrap_or_default();
        let guesses = if mood.open { self.guesses(text) } else { Vec::new() };
        let lost = mood.open && guesses.is_empty() && !self.masks() && text.trim().chars().count() > 2;
        let spot = mood.spot.min(guesses.len().max(1) - 1);
        let row = |(at, guess): (usize, &Guess)| {
            let away = || self.away(guess.date).unwrap_or_default();
            let hint = guess.why.clone().unwrap_or_else(|| if guess.text.is_empty() { away() } else { guess.text.clone() });
            let shown = self.text(&Held { days: vec![guess.date], time: guess.time });
            let made = part("div", "ot-day-row").key(guess.date.to_string()).set("id", format!("{}-o{at}", self.id)).set("role", "option").set("aria-selected", (at == spot).to_string())
                .when(guess.why.is_some(), "aria-disabled", "true").on("click", act(Deed::Take(at)))
                .add(sign("ot-day-mark", if guess.why.is_some() { icons::calendar_x() } else { icons::calendar_check() }))
                .add(part("span", "ot-day-said").say(shown)).add(part("span", "ot-day-hint").say(hint));
            if at == spot { made } else { made.on("pointermove", act(Deed::Peek(at))) }
        };
        let none = lost.then(|| part("div", "ot-day-none").key("none").set("role", "option").set("aria-disabled", "true").set("aria-selected", "false").say("Keep typing, like 4 dec or next friday"));
        part("div", "ot-day-list").key("list").set("id", format!("{}-list", self.id)).set("role", "listbox").set("aria-label", "Dates found").set("tabindex", "-1")
            .on("focusin", act(Deed::In)).on("focusout", act(Deed::Out))
            .when(!guesses.is_empty() || lost, "data-open", "true").all(guesses.iter().enumerate().map(row)).all(none)
    }

    fn cell(&self, held: &Held, date: Date) -> Cell {
        let on = match self.unit {
            Unit::Week => held.days.iter().any(|day| (0..7).contains(&(date.days() - day.days()))),
            _ => held.days.contains(&date),
        };
        let marks: Vec<_> = self.marks.iter().filter(|mark| (mark.from..=mark.to).contains(&date)).collect();
        let feast = self.feast(date);
        let mut said: Vec<&str> = marks.iter().map(|mark| mark.text.as_str()).filter(|text| !text.is_empty()).collect();
        said.extend(feast);
        Cell {
            on,
            why: self.why(date),
            dots: marks.iter().map(|mark| mark.hue).chain(feast.map(|_| Some(hue(Color::Rose)))).collect(),
            note: self.notes.iter().find(|(day, _)| *day == date).map(|(_, text)| text.clone()),
            said: said.join(", "),
            ..Cell::default()
        }
    }

    fn grids<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let (month, count) = (self.month(mood, held), self.count());
        let focus = self.focus(mood, held);
        let one = |at: i32| {
            let s = Sheet {
                id: &self.id, month: at, tongue: self.tongue(), first: self.first(), today: self.today, focus, weeks: self.has("weeks") || self.unit == Unit::Week,
                fixed: self.has("fixed"), outside: count == 1, weekends: self.has("weekends"), many: self.many(), way: mood.way,
                day_class: self.p.day_class.as_deref(), grid_class: None,
            };
            let grid = sheet(&s, |date| self.cell(held, date), |date| vec![("click", act(Deed::Day(date))), ("keydown", act(Deed::DayKey(date)))], |date, face| {
                let open = !face.attrs.iter().any(|(name, _)| *name == "aria-disabled");
                self.shuts(face, open && self.closes() && !self.timed()).when(date == focus && date.month_index() == at && !self.has("inline"), "autofocus", "")
            });
            let name = (count > 1).then(|| part("div", "ot-day-cap").set("aria-hidden", "true").say(self.tongue().title(at)));
            part("div", "ot-day-month").key(format!("g{}", at - month)).all(name).add(grid)
        };
        part("div", "ot-day-months").key("days").when(!self.notes.is_empty(), "data-notes", "true").all((month..month + count).map(one))
    }

    fn pick_board<N>(&self, mut made: Part<N>, choices: &[bool], leaf: bool) -> Part<N> {
        let inline = self.has("inline");
        made.kids = made.kids.into_iter().zip(choices).map(|(kid, focus)| match kid {
            Kid::Part(one) => {
                let off = one.attrs.iter().any(|(name, _)| *name == "disabled");
                Kid::Part(self.shuts(one, leaf && !off && self.closes()).when(*focus && !inline, "autofocus", ""))
            }
            other => other,
        }).collect();
        made
    }

    fn month_board<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let month = self.month(mood, held);
        let on = held.days.first().copied();
        let leaf = self.floor() == 1;
        let tongue = self.tongue();
        let (pick, key) = (|at| act(Deed::Month(at)), |at| act(Deed::MonthKey(at)));
        let mut choices: Vec<Choice> = if self.unit == Unit::Quarter {
            (0..4).map(|quarter| {
                let at = month.div_euclid(12) * 12 + quarter * 3;
                let start = Date::month_start(at);
                let span = format!("{} – {}", tongue.short_month(start.month).trim_end_matches('.'), tongue.short_month(start.month + 2).trim_end_matches('.'));
                Choice {
                    id: format!("{}-m{at}", self.id), text: format!("Q{} · {span}", quarter + 1), said: format!("Q{} {}, {span}", quarter + 1, start.year), on: on == Some(start),
                    now: self.today.is_some_and(|today| self.unit.start(today) == start), off: self.why(start).is_some(), focus: (at..at + 3).contains(&month), act: pick(at), key: key(at),
                }
            }).collect()
        } else {
            months(&self.id, month, on, &self.rules, tongue, pick, key)
        };
        if self.unit == Unit::Month {
            for (at, choice) in (month.div_euclid(12) * 12..).zip(&mut choices) {
                choice.off = self.why(Date::month_start(at)).is_some();
            }
        }
        let focus: Vec<bool> = choices.iter().map(|choice| choice.focus).collect();
        self.pick_board(board(&month.div_euclid(12).to_string(), mood.way, choices), &focus, leaf)
    }

    fn year_span(&self) -> (i32, i32) {
        let now = self.today.map_or(2026, |today| today.year);
        let to = self.rules.max.map_or(now, |max| max.year);
        (self.rules.min.map_or(to - 110, |min| min.year).max(1), to)
    }

    fn year_board<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let month = self.month(mood, held);
        let on = held.days.first().copied();
        let (pick, key) = (|at| act(Deed::Year(at)), |at| act(Deed::YearKey(at)));
        let mut choices: Vec<Choice> = if self.has("birthday") {
            let (from, to) = self.year_span();
            (from..=to).rev().map(|year| Choice {
                id: format!("{}-y{year}", self.id), text: year.to_string(), said: year.to_string(), on: on.is_some_and(|on| on.year == year), now: false, off: false,
                focus: year == month.div_euclid(12), act: pick(year), key: key(year),
            }).collect()
        } else {
            years(&self.id, month, on, &self.rules, pick, key)
        };
        if self.unit == Unit::Year {
            for choice in &mut choices {
                choice.off = choice.text.parse().map_or(true, |year| self.why(Date::new(year, 1, 1)).is_some());
            }
        }
        let focus: Vec<bool> = choices.iter().map(|choice| choice.focus).collect();
        let made = self.pick_board(board("Years", mood.way, choices), &focus, self.floor() == 2);
        if self.has("birthday") { part("div", "ot-day-ages").key("ages").add(made) } else { made }
    }

    fn head<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let (month, count, level) = (self.month(mood, held), self.count(), self.level(mood, held));
        let tongue = self.tongue();
        let year = month.div_euclid(12);
        let go = |step: i32, open: bool| open.then(|| act(Deed::Go(step)));
        let up = Some(act(Deed::Up));
        let head = match level {
            0 => {
                let last = month + count - 1;
                let title = if count > 1 { format!("{} – {}", tongue.title(month), tongue.title(last)) } else { tongue.title(month) };
                let edge = |back: bool| {
                    let at = if back { month - 12 } else { last + 12 };
                    let near = if back { month - 1 } else { last + 1 };
                    let whole = self.rules.month_open(near);
                    let step = if self.rules.month_open(at) { 12 } else { 1 };
                    go(if back { -step } else { step }, whole)
                };
                Bar { title, level, back: go(-1, self.rules.month_open(month - 1)), next: go(1, self.rules.month_open(last + 1)), far_back: edge(true), far_next: edge(false), up, years: self.has("years"), unit: "month", head_class: None }
            }
            1 => Bar { title: year.to_string(), level: if self.floor() == 1 { 0 } else { 1 }, back: go(-12, self.rules.year_open(year - 1)), next: go(12, self.rules.year_open(year + 1)), far_back: None, far_next: None, up, years: false, unit: "year", head_class: None },
            _ => {
                let ages = self.has("birthday");
                let from = year - year.rem_euclid(12);
                let (low, high) = if ages { self.year_span() } else { (from, from + 11) };
                Bar {
                    title: format!("{low} – {high}"), level, back: go(-144, !ages && self.rules.year_open(from - 1)), next: go(144, !ages && self.rules.year_open(from + 12)),
                    far_back: None, far_next: None, up: up.filter(|_| self.floor() < 2), years: false, unit: "12 years", head_class: None,
                }
            }
        };
        bar(head)
    }

    fn clock_part<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let time = self.time(mood, held);
        let half = self.half();
        let unit = |place: usize| {
            let (name, number, low, high) = match (place, half) {
                (0, true) => ("Hour", if time.hour % 12 == 0 { 12 } else { time.hour % 12 }, 1, 12),
                (0, false) => ("Hour", time.hour, 0, 23),
                _ => ("Minute", time.minute, 0, 59),
            };
            let shown = mood.clock.as_ref().filter(|(at, _)| *at == place).map_or_else(|| format!("{number:02}"), |(_, text)| text.clone());
            let arrow = |count: i32, icon: String| button("ot-day-ud", act(Deed::Nudge(place, count))).set("tabindex", "-1").set("aria-label", format!("{name} {}", if count > 0 { "up" } else { "down" })).add(Kid::Draw(icon));
            part("span", "ot-day-unit").add(arrow(1, icons::chevron_up().to_string())).add(
                part("input", "ot-day-num").set("id", format!("{}-t{place}", self.id)).set("type", "text").set("form", "").set("inputmode", "numeric").set("autocomplete", "off").set("role", "spinbutton").set("aria-label", name)
                    .set("aria-valuemin", low.to_string()).set("aria-valuemax", high.to_string()).set("aria-valuenow", number.to_string()).set("value", shown)
                    .on("input", act(Deed::Clock(place))).on("keydown", act(Deed::ClockKey(place))).on("focusin", act(Deed::ClockIn(place))).on("focusout", act(Deed::ClockOut)),
            ).add(arrow(-1, icons::chevron_down().to_string()))
        };
        let part_of_day = |pm: bool| {
            let on = (time.hour >= 12) == pm;
            button("ot-day-half", act(Deed::Half(pm))).set("aria-pressed", on.to_string()).say(if pm { "PM" } else { "AM" })
        };
        part("div", "ot-day-time").key("time").set("role", "group").set("aria-label", "Time").set("dir", "ltr")
            .add(sign("ot-day-mark", icons::clock())).add(unit(0)).add(part("span", "ot-day-colon").set("aria-hidden", "true").say(":")).add(unit(1))
            .all(half.then(|| part("span", "ot-day-halves").add(part_of_day(false)).add(part_of_day(true))))
            .all(self.p.zone.clone().map(|zone| part("span", "ot-day-soft").say(zone)))
    }

    fn slot_list<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let day = held.days.first().copied();
        let on = held.time.or(mood.time);
        let one = |time: Time| {
            let taken = self.is_taken(day, time);
            let made = button("ot-day-slot", act(Deed::Slot(time))).set("aria-pressed", (on == Some(time)).to_string()).when(taken, "disabled", "").say(time.write(self.half(), false));
            self.shuts(made, day.is_some() && self.closes())
        };
        part("div", "ot-day-side").key("slots").set("role", "group").set("aria-label", "Time").add(part("div", "ot-day-slots").all(self.times().into_iter().map(one)))
            .all(self.p.zone.clone().map(|zone| part("span", "ot-day-soft").say(zone)))
    }

    fn preset_list<N>(&self, held: &Held) -> Option<Part<N>> {
        let presets = self.presets();
        let one = |(at, (name, date)): (usize, (String, Date))| {
            let off = self.why(date).is_some();
            let made = button("", act(Deed::Preset(at))).key(name.clone()).set("aria-pressed", held.days.contains(&date).to_string()).when(off, "aria-disabled", "true")
                .add(part("span", "ot-day-said").say(name)).add(part("span", "ot-day-hint").say(if self.unit == Unit::Day { self.short(date) } else { self.day_text(date) }));
            self.shuts(Part { attrs: std::iter::once(("class", crate::tw("ot-day-preset", self.p.preset_class.as_deref()))).chain(made.attrs).collect(), ..made }, !off && self.closes() && !self.timed())
        };
        (!presets.is_empty()).then(|| part("div", "ot-day-presets").key("presets").set("role", "group").set("aria-label", "Quick picks").all(presets.into_iter().enumerate().map(one)))
    }

    fn natural<N>(&self, mood: &Mood) -> Part<N> {
        let guess = self.guesses(&mood.ask).into_iter().find(|guess| guess.why.is_none()).filter(|_| !mood.ask.trim().is_empty());
        let take = guess.map(|guess| {
            let same = self.today.map_or(true, |today| today.year == guess.date.year);
            let text = self.day_text(guess.date);
            let made = button("ot-day-got", soon(Deed::AskTake)).key("got").set("aria-label", format!("Use {text}")).say(if same && self.unit == Unit::Day { self.short(guess.date) } else { text }).add(sign("", icons::corner_down_left()));
            self.shuts(made, self.closes() && !self.timed())
        });
        part("div", "ot-day-ask").key("ask").add(sign("ot-day-mark", icons::sparkles())).add(
            part("input", "ot-day-in").set("type", "text").set("form", "").set("value", mood.ask.clone()).set("aria-label", "Type a date").set("placeholder", "next fri, 4 dec, +2w").set("autocomplete", "off").set("spellcheck", "false").set("enterkeyhint", "done")
                .on("input", act(Deed::Ask)).on("keydown", act(Deed::AskKey)),
        ).all(take)
    }

    fn info<N>(&self, held: &Held) -> Option<Part<N>> {
        let day = held.days.first().copied().filter(|_| !self.many())?;
        let mut words: Vec<String> = Vec::new();
        if self.has("relative") {
            words.extend(self.away(day));
            words.extend(self.work_days(day).filter(|_| self.english()).map(|count| crate::kit::tick::plural(count as usize, "working day", "working days")));
        }
        words.extend(self.age(held));
        (!words.is_empty()).then(|| part("p", "ot-day-info").key(words.join(" ")).say(words.join(" · ")))
    }

    fn legend<N>(&self, mood: &Mood, held: &Held) -> Option<Part<N>> {
        let month = self.month(mood, held);
        let (from, to) = (Date::month_start(month), Date::month_start(month + self.count() - 1).month_end());
        let feasts = (0..=to.days() - from.days()).map(|step| from.add_days(step)).filter_map(|day| Some((self.short(day), Some(hue(Color::Rose)), self.feast(day)?.to_string())));
        let marks = listed(&self.marks, from, to).into_iter().map(|mark| {
            let when = if mark.from == mark.to { self.short(mark.from) } else { format!("{} – {}", self.short(mark.from), self.short(mark.to)) };
            (when, mark.hue, mark.text.clone())
        });
        let line = |(when, tone, text): (String, Option<&'static str>, String)| part("li", "").add(dot(tone)).add(part("b", "").say(when)).add(part("span", "").say(text));
        let lines: Vec<Part<N>> = marks.chain(feasts).take(6).map(line).collect();
        (self.has("legend") && self.level(mood, held) == 0 && !lines.is_empty()).then(|| part("ul", "ot-day-legend").key(format!("legend {month}")).all(lines))
    }

    fn foot<N>(&self, mood: &Mood, held: &Held) -> Part<N> {
        let tongue = self.tongue();
        let word = |deed: Deed, text: &str| button("ot-wh-word", soon(deed)).say(text);
        let simple = self.closes() && !self.timed();
        let mut foot = part("div", "ot-wh-foot ot-day-foot").key("foot");
        if !held.days.is_empty() && !self.has("required") {
            foot = foot.add(self.shuts(word(Deed::Clear, tongue.word(Word::Clear)).key("clear"), simple));
        }
        foot = foot.add(part("span", "ot-day-rest").key("rest"));
        if let Some(today) = self.today.map(|today| self.unit.start(today)).filter(|today| self.why(*today).is_none() && self.presets().is_empty() && !self.has("birthday")) {
            let on = held.days.contains(&today) && self.month(mood, held) == today.month_index();
            let text = match self.unit {
                Unit::Day => tongue.word(Word::Today),
                Unit::Week if self.english() => "This week",
                Unit::Month if self.english() => "This month",
                Unit::Quarter if self.english() => "This quarter",
                Unit::Year if self.english() => "This year",
                _ => tongue.word(Word::Now),
            };
            foot = foot.add(self.shuts(word(Deed::Today, text).key("today").set("data-go", "true"), simple || (on && self.closes())));
        }
        if self.has("confirm") {
            let still = mood.draft.is_none();
            foot = foot.add(self.shuts(word(Deed::Cancel, tongue.word(Word::Cancel)).key("cancel").when(still && self.has("inline"), "disabled", ""), true))
                .add(self.shuts(word(Deed::Apply, tongue.word(Word::Apply)).key("apply").set("data-main", "true").when(still, "disabled", ""), true));
        } else if (self.timed() || self.many()) && !self.has("inline") {
            foot = foot.add(self.shuts(word(Deed::Done, if self.english() { "Done" } else { tongue.word(Word::Apply) }).key("done").set("data-main", "true"), true));
        }
        foot
    }

    fn note<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let note = mood.note.as_ref().filter(|note| note.inside)?;
        let near = note.near.map(|near| self.shuts(button("ot-wh-word", soon(Deed::Near(near))).set("data-main", "true").say(self.short(near)).set("aria-label", format!("Use {}", self.day_text(near))), self.closes() && !self.timed()));
        Some(part("div", "ot-day-note").key(format!("note {}", mood.mark)).add(part("span", "").say(note.text.clone())).all(near))
    }

    fn panel<N>(&self, mind: &Mind, value: &str, kids: Vec<N>) -> Vec<Kid<N>> {
        let mood = &mind.day;
        let held = self.held(mood, value);
        let days = match self.level(mood, &held) {
            0 => self.grids(mood, &held),
            1 => self.month_board(mood, &held),
            _ => self.year_board(mood, &held),
        };
        let quarter = self.unit == Unit::Quarter && self.level(mood, &held) == 1;
        let view = part("div", "ot-day-view").key("view").when(quarter, "data-quarter", "true").add(self.head(mood, &held)).add(days);
        let clock = self.timed() && !self.has("slots");
        let main = part("div", "ot-day-main").key("main").all(self.has("natural").then(|| self.natural(mood))).add(view).all(clock.then(|| self.clock_part(mood, &held)))
            .all(self.legend(mood, &held)).all(self.info(&held));
        let body = part("div", "ot-day-body").key("body").all(self.preset_list(&held)).add(main).all((self.timed() && !clock).then(|| self.slot_list(mood, &held)));
        let mut out: Vec<Kid<N>> = vec![body.into()];
        out.extend(kids.into_iter().map(Kid::Own));
        let foot = self.foot(mood, &held);
        if foot.kids.len() > 1 || !self.has("birthday") {
            out.push(foot.into());
        }
        out.extend(self.note(mood).map(Into::into));
        out
    }

    fn said(&self, mood: &Mood) -> Option<(&'static str, String)> {
        if let Some(note) = mood.note.as_ref().filter(|note| !note.inside) {
            return Some(("bad", note.text.clone()));
        }
        [("bad", &self.p.error), ("good", &self.p.good), ("warn", &self.p.warn), ("lock", &self.p.lock), ("hint", &self.p.hint)].into_iter().find_map(|(tone, text)| Some((tone, text.clone()?)))
    }

    pub(super) fn whole<N>(&self, mind: &Mind, value: &str, slots: Slots<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.day);
        let held = self.read(value);
        let motion = p.animate.as_deref().and_then(|name| MOTIONS.into_iter().find(|known| *known == name));
        let place = p.place.as_deref().and_then(|name| PLACES.into_iter().find(|known| *known == name));
        let face = Face { look: &p.look, mark: None, motion, own: None, off: None, box_class: None, radio: false };
        let said = self.said(mood);
        let bad = matches!(said, Some(("bad", _)));
        let inline = self.has("inline");
        let mut root = face.root(&self.uid, "ot-wh ot-day", mind)
            .put("data-place", place.map(Into::into)).put("data-trigger", self.trigger().map(Into::into))
            .put("data-unit", (self.unit == Unit::Week).then(|| "week".into()))
            .when(self.tongue().rtl(), "dir", "rtl").put("lang", p.lang.clone())
            .when(self.has("float"), "data-float", "true").when(self.has("underline"), "data-under", "true").when(self.frozen(), "data-still", "true")
            .when(self.has("loading") || p.loading == Some(true), "aria-busy", "true")
            .when(mood.note.is_some(), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" });
        let soft = self.has("optional").then(|| part("span", "ot-wh-soft").say("Optional"));
        if self.trigger().is_none() && ((p.label.is_some() && !self.has("float")) || soft.is_some()) {
            let label = if inline { p.label.clone().map(|text| part("span", crate::tw("ot-wh-label", p.label_class.as_deref())).say(text)) } else { self.label().filter(|_| !self.has("float")) };
            root = root.add(part("div", "ot-wh-top").add(label.unwrap_or_else(|| part("span", ""))).all(soft));
        }
        let body = self.panel(mind, value, slots.kids);
        let panel_class = |class: &str| crate::tw(class, p.panel_class.as_deref());
        if inline {
            root = root.add(part("div", panel_class("ot-day-card")).set("id", self.id.clone()).set("role", "group").set("aria-label", self.name()).all(body));
        } else {
            let panel = part("div", panel_class("ot-day-panel")).key("panel").set("id", self.pop()).set("popover", "auto").set("role", "dialog").set("aria-label", self.name()).all(body);
            let hold = part("div", "ot-day-hold").key("hold").add(self.field(mood, value, said.is_some(), bad)).all(self.writes().then(|| self.list(mood, value))).add(panel);
            let step = |count: i32, name: &str, icon: String| button("ot-day-step", act(Deed::Step(count))).key(name).set("aria-label", name).when(self.frozen(), "disabled", "").add(Kid::Draw(icon));
            root = root.add(if self.has("stepper") && !self.many() {
                let (back, next) = match self.unit { Unit::Day => ("Previous day", "Next day"), Unit::Week => ("Previous week", "Next week"), Unit::Month => ("Previous month", "Next month"), Unit::Quarter => ("Previous quarter", "Next quarter"), Unit::Year => ("Previous year", "Next year") };
                part("div", "ot-day-line").add(step(-1, back, icons::chevron_left().to_string())).add(hold).add(step(1, next, icons::chevron_right().to_string()))
            } else {
                hold
            });
        }
        if let Some(name) = &p.name {
            root = root.add(part("input", "").set("type", "hidden").set("name", name.clone()).set("value", self.sent(&held)));
        }
        if self.has("required") {
            root = root.add(part("input", "ot-day-must").set("type", "text").set("required", "").set("tabindex", "-1").set("aria-hidden", "true").set("value", if held.days.is_empty() { "" } else { "yes" }));
        }
        root = root.all(said.map(|(tone, text)| message(&self.id, tone, &text)));
        if let Some(near) = mood.note.as_ref().filter(|note| !note.inside).and_then(|note| note.near) {
            root = root.add(button("ot-day-fix", act(Deed::Near(near))).key("fix").add(sign("", icons::calendar_check())).say(format!("Use {}", self.day_text(near))));
        }
        let mut wants = Wants::new(&p.look, None);
        wants.looks = false;
        wants.words = Vec::new();
        wants.hues.extend(self.marks.iter().filter_map(|mark| mark.hue).chain(p.holidays.as_ref().map(|_| many_css::hue(Color::Rose))));
        let skins: Vec<&str> = SKINS.into_iter().filter(|word| self.has(word)).collect();
        wants.shape = [MONTH, BOX, &day_css::sheet(&skins, motion)].concat();
        root.add(part("span", "ot-wh-live").set("role", "status").say(mind.said.clone())).add(samples()).add(face.style(&wants, ""))
    }
}
