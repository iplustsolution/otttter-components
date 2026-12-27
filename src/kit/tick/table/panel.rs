use super::cell::{self, harsh, job_icon, TICK};
use super::column::{Hold, Jobs, Side};
use super::live::Deed;
use super::sums::{self, bare, How, Rule, Sieve};
use super::view::Stage;
use super::{act, button, drawing, icon, text};
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::tick::stat::figure::Format;
use crate::kit::tick::{part, plural, Kid, Part};
use crate::kit::when;
use crate::{icons, Color, Visual};

const BARS: usize = 28;
const LISTED: usize = 60;

pub fn hold<N>(id: &str, name: &str, opener: Part<N>, inside: Vec<Part<N>>) -> Part<N> {
    let panel = part("div", "ot-tb-pop").set("id", id).set("popover", "auto").set("role", "dialog").set("aria-label", name).all(inside);
    part("span", "ot-tb-hold").add(opener.set("popovertarget", id).set("aria-haspopup", "dialog")).add(panel)
}

fn spread(low: String, high: String) -> String {
    if low == high { low } else { format!("{low} – {high}") }
}

impl Stage<'_> {
    fn rule(&self, column: usize) -> Option<&Rule> {
        self.mood.sifts.iter().find(|(at, _)| *at == column).map(|(_, rule)| rule)
    }

    fn slot(&self, slot: usize) -> Option<&str> {
        self.mood.typed.iter().find(|(at, _)| *at == slot).map(|(_, text)| text.as_str())
    }

    pub fn told(&self, column: usize, rule: &Rule) -> String {
        let own = self.kit.column(column);
        let date = |date: &Option<Date>| date.map_or_else(|| "…".into(), |date| when::tongue(own.locale.as_deref()).write(date, "d mmm yyyy"));
        match rule {
            Rule::Any(all) if all.len() > 2 => format!("{} of {}", all.len(), all.iter().take(2).cloned().collect::<Vec<_>>().join(", ") + " …"),
            Rule::Any(all) => all.join(" or "),
            Rule::Between(Some(low), Some(high)) => spread(own.figure(*low), own.figure(*high)),
            Rule::Between(Some(low), None) => format!("from {}", own.figure(*low)),
            Rule::Between(None, Some(high)) => format!("up to {}", own.figure(*high)),
            Rule::Between(None, None) => String::new(),
            Rule::Days(Some(low), None) => format!("since {}", date(&Some(*low))),
            Rule::Days(None, Some(high)) => format!("until {}", date(&Some(*high))),
            Rule::Days(low, high) => spread(date(low), date(high)),
            Rule::Words(how, text) if how.alone() => how.say().trim_start_matches("is ").to_string() + if text.is_empty() { "" } else { " " },
            Rule::Words(how, text) => format!("{} “{text}”", how.say()),
        }
    }

    pub fn sieves(&self) -> Vec<usize> {
        if !self.kit.p.has("filters") {
            return Vec::new();
        }
        let all: Vec<usize> = (0..self.kit.width()).filter(|at| self.kit.column(*at).sifts() && !self.kit.buried(*at)).collect();
        let named: Vec<usize> = all.iter().copied().filter(|at| self.kit.column(*at).sift.is_some()).collect();
        if !named.is_empty() {
            return named;
        }
        all.into_iter().filter(|at| self.sieve(*at) != Sieve::Words).take(5).collect()
    }

    fn texts(&self, column: usize, rows: impl IntoIterator<Item = usize>) -> Vec<&str> {
        rows.into_iter().map(|at| self.seen.cell(at, column)).collect()
    }

    fn sieve(&self, column: usize) -> Sieve {
        self.kit.column(column).sieve(&self.texts(column, 0..self.seen.rows.len()))
    }

    pub fn pill<N>(&self, column: usize) -> Part<N> {
        let own = self.kit.column(column);
        let on = self.rule(column).filter(|rule| !rule.idle());
        let id = format!("{}-sieve-{column}", self.kit.id);
        let count = on.map(|rule| if let Rule::Any(all) = rule { all.len() } else { 1 });
        let opener = button("ot-tb-pill", Deed::Tray(column)).when(on.is_some(), "data-on", "").add(icon("", icons::plus())).add(text("", own.title.clone())).all(count.map(|count| part("b", "ot-tb-count").say(count.to_string()).add(text("sr-only", " chosen"))));
        let inside = if self.mood.tray == Some(column) { self.sifter(column, "pill", &id) } else { Vec::new() };
        hold(&id, &format!("Filter by {}", own.title), opener, inside).key(format!("pill {column}"))
    }

    pub fn sifter<N>(&self, column: usize, place: &str, close: &str) -> Vec<Part<N>> {
        let own = self.kit.column(column);
        let sieve = self.sieve(column);
        let rows: Vec<usize> = if self.kit.server() { (0..self.seen.rows.len()).collect() } else { self.kit.ask("", &self.mood.sifts, &[]).sifted(&self.seen.rows, Some(column)) };
        let texts = self.texts(column, rows);
        let id = |name: &str| format!("{}-{name}-{column}{}", self.kit.id, if place == "pill" { "" } else { "-head" });
        let mut out: Vec<Part<N>> = Vec::new();
        match sieve {
            Sieve::Pick => {
                let every = sums::counted(&own, &texts);
                let typed = self.slot(column * 4).unwrap_or_default();
                if every.len() > 8 {
                    out.push(
                        part("label", "ot-tb-seek")
                            .add(icon("", icons::search()))
                            .add(part("input", "").set("type", "text").set("form", "").set("autocomplete", "off").set("placeholder", "Find…").set("aria-label", format!("Find in {}", own.title)).set("value", typed).on("input", act(Deed::Seek(column)))),
                    );
                }
                let chosen: &[String] = if let Some(Rule::Any(all)) = self.rule(column) { all } else { &[] };
                let low = typed.trim().to_lowercase();
                let there: Vec<&(String, usize)> = every.iter().filter(|(name, _)| name.to_lowercase().contains(&low)).collect();
                let left = there.len().saturating_sub(LISTED);
                let options = there.into_iter().take(LISTED).map(|(name, count)| {
                    let on = chosen.iter().any(|one| one.eq_ignore_ascii_case(name));
                    let input = part("input", "ot-tb-box").set("type", "checkbox").when(on, "checked", "").set("form", "").on("change", act(Deed::Any(column, name.clone())));
                    let shown: Part<N> = match own.hold {
                        Hold::Status => cell::status(&own, name, ""),
                        Hold::Person => part("span", "ot-tb-person").add(cell::face(name, None)).add(text("", name.clone())),
                        Hold::Tags => part("span", "ot-tb-tag").set("data-hue", hue(Color::from_text(name))).say(name.clone()),
                        _ => text("", name.clone()),
                    };
                    part("label", "ot-tb-option").key(name.clone()).add(input).add(part("span", "ot-tb-grow").add(shown)).add(part("span", "ot-tb-dim ot-tb-n").say(count.to_string()).add(text("sr-only", " rows")))
                });
                out.push(part("div", "ot-tb-options").set("role", "group").set("aria-label", own.title.clone()).all(options).all((left > 0).then(|| text("ot-tb-dim ot-tb-note", format!("{left} more, type to find them")))).all(every.is_empty().then(|| text("ot-tb-dim ot-tb-note", "Nothing to choose"))));
            }
            Sieve::Range => {
                let values: Vec<f64> = texts.iter().filter_map(|text| sums::value(&own, text, self.kit.p.now())).collect();
                let (low, high) = if let Some(Rule::Between(low, high)) = self.rule(column) { (*low, *high) } else { (None, None) };
                let edges = values.iter().copied().reduce(f64::min).zip(values.iter().copied().reduce(f64::max));
                if let Some((from, to, bars)) = sums::histogram(&values, BARS) {
                    let top = bars.iter().copied().max().unwrap_or(1).max(1) as f64;
                    let step = (to - from) / BARS as f64;
                    let drawn: String = bars
                        .iter()
                        .enumerate()
                        .map(|(at, count)| {
                            let (start, end) = (from + step * at as f64, from + step * (at + 1) as f64);
                            let inside = low.map_or(true, |low| end >= low) && high.map_or(true, |high| start <= high);
                            let tall = if *count == 0 { 0.6 } else { 3.0 + *count as f64 / top * 33.0 };
                            format!("<rect x=\"{}\" y=\"{:.2}\" width=\"5\" height=\"{tall:.2}\" rx=\"1.4\"{}/>", at * 7, 38.0 - tall, if inside { " class=\"ot-tb-in\"" } else { "" })
                        })
                        .collect();
                    out.push(part("div", "ot-tb-bars").add(drawing(format!("<svg viewBox=\"0 0 194 38\" preserveAspectRatio=\"none\" fill=\"currentColor\" aria-hidden=\"true\">{drawn}</svg>"))));
                }
                let field = |name: &str, slot: usize, now: Option<f64>, edge: Option<f64>, deed: Deed| {
                    let shown = self.slot(column * 4 + slot).map(Into::into).or_else(|| now.map(bare)).unwrap_or_default();
                    self.box_field(&id(name), if slot == 1 { "From" } else { "To" }, shown, edge.map(|edge| own.figure(edge)).unwrap_or_default(), deed, true)
                };
                out.push(part("div", "ot-tb-two").add(field("low", 1, low, edges.map(|(low, _)| low), Deed::Low(column))).add(field("high", 2, high, edges.map(|(_, high)| high), Deed::High(column))));
                if let Some((from, to)) = edges.filter(|(low, high)| high > low && values.len() > 7) {
                    let mut all = values;
                    all.sort_by(f64::total_cmp);
                    let at = |share: f64| all[((all.len() - 1) as f64 * share) as usize];
                    let quick = [("Lowest quarter", from, at(0.25)), ("Middle half", at(0.25), at(0.75)), ("Highest quarter", at(0.75), to)];
                    let made = quick.into_iter().map(|(name, a, b)| button("ot-tb-quick", Deed::Span(column, Some(a), Some(b))).set("aria-pressed", (low == Some(a) && high == Some(b)).to_string()).say(name));
                    out.push(part("div", "ot-tb-quicks").all(made));
                }
            }
            Sieve::Days => {
                let (low, high) = if let Some(Rule::Days(low, high)) = self.rule(column) { (*low, *high) } else { (None, None) };
                if let Some(today) = self.kit.p.now() {
                    let to_end = today.month_end().days() - today.days();
                    let year = Date::new(today.year, 1, 1).days() - today.days();
                    let end = Date::new(today.year, 12, 31).days() - today.days();
                    let quick = [("Today", 0, 0), ("Last 7 days", -6, 0), ("Last 30 days", -29, 0), ("This month", 1 - i64::from(today.day), to_end), ("Last 90 days", -89, 0), ("This year", year, end)];
                    let made = quick.into_iter().map(|(name, a, b)| {
                        let on = low == Some(today.add_days(a)) && high == Some(today.add_days(b));
                        button("ot-tb-quick", Deed::Within(column, a, b)).set("aria-pressed", on.to_string()).say(name)
                    });
                    out.push(part("div", "ot-tb-quicks").all(made));
                }
                let nice = |date: Date| when::tongue(own.locale.as_deref()).write(date, "d mmm yyyy");
                let field = |name: &str, slot: usize, now: Option<Date>, hint: &str, deed: Deed| {
                    let shown = self.slot(column * 4 + slot).map(Into::into).or_else(|| now.map(nice)).unwrap_or_default();
                    self.box_field(&id(name), if slot == 1 { "From" } else { "To" }, shown, hint.into(), deed, false)
                };
                out.push(part("div", "ot-tb-two").add(field("low", 1, low, "1 Dec", Deed::Low(column))).add(field("high", 2, high, "today", Deed::High(column))));
                if let Some(rule) = self.rule(column).filter(|rule| !rule.idle()) {
                    out.push(part("p", "ot-tb-dim ot-tb-note").say(self.told(column, rule)));
                }
            }
            Sieve::Words => {
                let (how, typed) = if let Some(Rule::Words(how, typed)) = self.rule(column) { (*how, typed.clone()) } else { (How::Has, String::new()) };
                let made = How::ALL.into_iter().map(|(one, _, say)| button("ot-tb-quick", Deed::How(column, one)).set("aria-pressed", (one == how).to_string()).say(say));
                out.push(part("div", "ot-tb-quicks").set("role", "group").set("aria-label", "How to compare").all(made));
                if !how.alone() {
                    out.push(self.box_field(&id("words"), "Text", typed, format!("{} {}…", own.title, how.say()), Deed::Word(column), false));
                }
            }
        }
        let on = self.rule(column).is_some_and(|rule| !rule.idle());
        let count = if self.kit.server() { "Show the rows".into() } else { format!("Show {}", plural(self.seen.all, "row", "rows")) };
        let clear = button("ot-tb-text", Deed::Drop(column)).when(!on, "disabled", "").say("Clear");
        let done = part("button", "ot-tb-fill").set("type", "button").set("popovertarget", close).set("popovertargetaction", "hide").say(count);
        out.push(part("div", "ot-tb-end").add(clear).add(done));
        out
    }

    fn box_field<N>(&self, id: &str, label: &str, value: String, hint: String, deed: Deed, figures: bool) -> Part<N> {
        let input = part("input", "").set("id", id).set("type", "text").when(figures, "inputmode", "decimal").set("form", "").set("autocomplete", "off").set("placeholder", hint).set("value", value).on("input", act(deed));
        part("label", "ot-tb-field").set("for", id).add(text("", label)).add(input)
    }

    pub fn chips<N>(&self) -> Option<Part<N>> {
        let on: Vec<&(usize, Rule)> = self.mood.sifts.iter().filter(|(_, rule)| !rule.idle()).collect();
        (!on.is_empty()).then(|| {
            let made = on.iter().map(|(column, rule)| {
                let title = self.kit.column(*column).title.clone();
                let cross = button("ot-tb-tiny", Deed::Drop(*column)).set("aria-label", format!("Remove the filter {title}")).add(icon("", icons::x()));
                part("span", "ot-tb-chip").key(format!("chip {column}")).add(text("ot-tb-dim", title)).add(part("b", "").say(self.told(*column, rule))).add(cross)
            });
            part("div", "ot-tb-chips").key("chips").set("role", "group").set("aria-label", "Filters in use").all(made).add(button("ot-tb-text", Deed::Clear).key("clear").say("Clear all"))
        })
    }

    pub fn order_pop<N>(&self) -> Option<Part<N>> {
        if !self.kit.p.has("sortable") || !self.kit.p.has("stack") {
            return None;
        }
        let sorts = self.kit.sorts(self.mood);
        let id = format!("{}-order", self.kit.id);
        let options = self.shown.iter().filter(|at| !self.kit.column(**at).still).map(|at| {
            let now = sorts.iter().find(|(column, _)| column == at).map(|(_, up)| *up);
            let next = now.map_or(true, |up| !up);
            button("ot-tb-option", Deed::SortTo(*at, next)).set("aria-pressed", now.is_some().to_string()).add(text("ot-tb-grow", self.kit.column(*at).title.clone())).all(now.map(|up| icon("", if up { icons::arrow_up() } else { icons::arrow_down() })))
        });
        let options = options.collect();
        let opener = part("button", "ot-tb-pill").set("type", "button").add(icon("", icons::arrow_up_down())).say("Sort");
        let mut made = hold(&id, "Sort the rows", opener, options);
        if let Some((_, class)) = made.attrs.first_mut() {
            class.push_str(" ot-tb-small");
        }
        Some(made)
    }

    pub fn columns_pop<N>(&self) -> Option<Part<N>> {
        let p = &self.kit.p;
        let (columns, export) = (p.has("columns"), p.has("export"));
        if !columns && !export {
            return None;
        }
        let id = format!("{}-columns", self.kit.id);
        let mut inside: Vec<Part<N>> = Vec::new();
        if columns {
            let seats: Vec<usize> = self.kit.seats(self.mood).into_iter().filter(|at| !self.kit.buried(*at) && self.kit.grouped() != Some(*at)).collect();
            let rows = seats.iter().map(|at| {
                let own = self.kit.column(*at);
                let on = !self.kit.hidden(self.mood, *at);
                let pinned = self.kit.pinned(self.mood, *at);
                let input = part("input", "ot-tb-box").set("type", "checkbox").set("form", "").when(on, "checked", "").on("change", act(Deed::Hide(*at)));
                let title = if own.title.trim().is_empty() { format!("Column {}", at + 1) } else { own.title.clone() };
                let label = part("label", "ot-tb-option").add(input).add(text("ot-tb-grow", title.clone()));
                let pin = button("ot-tb-tiny", Deed::Pin(*at, if pinned.is_some() { None } else { Some(Side::Left) })).set("aria-pressed", pinned.is_some().to_string()).set("aria-label", format!("Pin {title}")).set("title", "Pin").add(icon("", icons::pin()));
                let way = |right: bool| {
                    button("ot-tb-tiny", Deed::Shift(*at, right)).set("aria-label", format!("Move {title} {}", if right { "right" } else { "left" })).when(!on, "disabled", "").add(icon("", if right { icons::arrow_down() } else { icons::arrow_up() }))
                };
                part("div", "ot-tb-seat").key(format!("seat {at}")).add(label).add(pin).add(way(false)).add(way(true))
            });
            inside.push(part("p", "ot-tb-legend").say("Columns"));
            inside.push(part("div", "ot-tb-options").all(rows));
            let dense = self.mood.dense.unwrap_or(1);
            let steps = [("Tight", icons::rows_4()), ("Normal", icons::rows_3()), ("Airy", icons::rows_2())];
            let made = steps.into_iter().enumerate().map(|(at, (name, mark))| button("ot-tb-step", Deed::Dense(at)).set("aria-pressed", (at == dense).to_string()).add(icon("", mark)).say(name));
            inside.push(part("p", "ot-tb-legend").say("Row height"));
            inside.push(part("div", "ot-tb-steps").set("role", "group").set("aria-label", "Row height").all(made));
        }
        if export {
            let what = if self.picked.is_empty() { "table" } else { "picked rows" };
            inside.push(
                part("div", "ot-tb-group-of")
                    .add(button("ot-tb-option", Deed::Csv(true)).add(icon("", icons::download())).add(text("ot-tb-grow", format!("Download the {what} as CSV"))))
                    .add(button("ot-tb-option", Deed::Csv(false)).add(icon("", icons::clipboard())).add(text("ot-tb-grow", format!("Copy the {what}")))),
            );
        }
        if columns {
            inside.push(part("div", "ot-tb-end").add(button("ot-tb-text", Deed::Reset).say("Start over")));
        }
        let (word, mark) = if columns { ("Columns", icons::sliders_horizontal()) } else { ("Export", icons::download()) };
        let opener = part("button", "ot-tb-pill").set("type", "button").set("data-solid", "").add(icon("", mark)).add(text("", word));
        Some(hold(&id, if columns { "Columns and rows" } else { "Export" }, opener, inside).key("columns"))
    }

    pub fn head_pop<N>(&self) -> Option<Part<N>> {
        if !self.kit.p.has("columns") {
            return None;
        }
        let id = format!("{}-head", self.kit.id);
        let panel = part("div", "ot-tb-pop").set("id", id.clone()).set("popover", "auto").set("role", "dialog").set("aria-label", "Column").set("data-at", "head").key("head pop");
        let Some(column) = self.mood.head else { return Some(panel) };
        let own = self.kit.column(column);
        let sorts = self.kit.sorts(self.mood);
        let now = sorts.iter().find(|(at, _)| *at == column).map(|(_, up)| *up);
        let pinned = self.kit.pinned(self.mood, column);
        let item = |deed: Deed, mark: icons::Icon, say: &str| button("ot-tb-option", deed).add(icon("", mark)).add(text("ot-tb-grow", say));
        let tick = |on: bool| on.then(|| part("span", "ot-tb-i").set("aria-hidden", "true").add(drawing(TICK)));
        let mut inside: Vec<Part<N>> = vec![part("p", "ot-tb-legend").say(own.title.clone())];
        if self.kit.p.has("sortable") && !own.still {
            let (up, down) = if own.hold.counts() || own.hold == Hold::Plain && self.sieve(column) == Sieve::Range { ("Smallest first", "Largest first") } else if matches!(own.hold, Hold::Date | Hold::Ago) { ("Oldest first", "Newest first") } else { ("A to Z", "Z to A") };
            inside.push(item(Deed::SortTo(column, true), icons::arrow_up(), up).set("aria-pressed", (now == Some(true)).to_string()).all(tick(now == Some(true))));
            inside.push(item(Deed::SortTo(column, false), icons::arrow_down(), down).set("aria-pressed", (now == Some(false)).to_string()).all(tick(now == Some(false))));
            if now.is_some() {
                inside.push(item(Deed::Unsort(column), icons::x(), "Stop sorting"));
            }
        }
        let mut more: Vec<Part<N>> = vec![
            item(Deed::Pin(column, if pinned == Some(Side::Left) { None } else { Some(Side::Left) }), icons::panel_left(), "Pin to the left").set("aria-pressed", (pinned == Some(Side::Left)).to_string()).all(tick(pinned == Some(Side::Left))),
            item(Deed::Pin(column, if pinned == Some(Side::Right) { None } else { Some(Side::Right) }), icons::panel_right(), "Pin to the right").set("aria-pressed", (pinned == Some(Side::Right)).to_string()).all(tick(pinned == Some(Side::Right))),
            item(Deed::Shift(column, false), icons::arrow_left(), "Move left"),
            item(Deed::Shift(column, true), icons::arrow_right(), "Move right"),
        ];
        if self.kit.p.has("resize") {
            let step = |by: i32, say: &str| button("ot-tb-step", Deed::Wider(column, by)).say(say);
            more.push(part("div", "ot-tb-steps").set("role", "group").set("aria-label", "Width").add(step(-24, "Narrower")).add(step(24, "Wider")));
        }
        more.push(item(Deed::Hide(column), icons::eye_off(), "Hide the column").set("popovertarget", id.clone()).set("popovertargetaction", "hide"));
        inside.push(part("div", "ot-tb-group-of").all(more));
        if self.kit.p.has("filters") && own.sifts() {
            inside.push(part("p", "ot-tb-legend").say("Filter"));
            inside.extend(self.sifter(column, "head", &id));
        }
        Some(panel.all(inside))
    }

    fn jobs<N>(&self, list: &str, jobs: &Jobs, deed: fn(String) -> Deed, remove: Option<Deed>) -> Vec<Part<N>> {
        let count = jobs.0.len() + usize::from(remove.is_some());
        let panel = format!("{}-{list}", self.kit.id);
        let item = |at: usize, name: &str, mark: Option<Visual>, deed: Deed| {
            button("ot-tb-option", deed)
                .set("id", format!("{panel}-{at}"))
                .set("role", "menuitem")
                .set("popovertarget", panel.clone())
                .set("popovertargetaction", "hide")
                .when(harsh(name), "data-bad", "")
                .on("keydown", act(Deed::Step(list.into(), at, count)))
                .all(mark.map(|mark| icon("", mark)))
                .add(text("ot-tb-grow", name))
        };
        let mut out: Vec<Part<N>> = jobs.0.iter().enumerate().map(|(at, (name, mark))| item(at, name, mark.clone().or_else(|| job_icon(name)), deed(name.clone()))).collect();
        out.extend(remove.map(|deed| item(count - 1, "Remove", Some(icons::trash().into()), deed)));
        out
    }

    pub fn has_menu(&self) -> bool {
        self.hand && (self.kit.p.menu.is_some() || self.kit.p.has("removable"))
    }

    pub fn row_pop<N>(&self) -> Option<Part<N>> {
        self.has_menu().then(|| {
            let none = Jobs::default();
            let jobs = self.kit.p.menu.as_ref().unwrap_or(&none);
            let remove = self.kit.p.has("removable").then(|| Deed::Remove(String::new()));
            part("div", "ot-tb-pop").set("id", format!("{}-menu", self.kit.id)).set("popover", "auto").set("role", "menu").set("aria-label", "Row").set("data-at", "end").key("row pop").all(self.jobs("menu", jobs, Deed::Job, remove))
        })
    }

    pub fn choice_pop<N>(&self) -> Option<Part<N>> {
        let any = (0..self.kit.width()).any(|at| self.kit.edits(at) && !self.kit.column(at).choices.is_empty());
        any.then(|| {
            let id = format!("{}-choice", self.kit.id);
            let panel = part("div", "ot-tb-pop").set("id", id.clone()).set("popover", "auto").set("role", "menu").set("aria-label", "Choose").set("data-at", "cell").key("choice pop");
            let Some((row, column)) = &self.mood.spot else { return panel };
            let own = self.kit.column(*column);
            let now = self.seen.ids.iter().position(|id| id == row).map_or("", |at| self.seen.cell(at, *column));
            let count = own.choices.len();
            let options = own.choices.iter().enumerate().map(|(at, choice)| {
                let on = choice.eq_ignore_ascii_case(now);
                let shown = if own.hold == Hold::Status { cell::status(&own, choice, "") } else { text("", choice.clone()) };
                button("ot-tb-option", Deed::Choose(choice.clone()))
                    .set("id", format!("{id}-{at}"))
                    .set("role", "menuitemradio")
                    .set("aria-checked", on.to_string())
                    .set("popovertarget", id.clone())
                    .set("popovertargetaction", "hide")
                    .on("keydown", act(Deed::Step("choice".into(), at, count)))
                    .add(part("span", "ot-tb-grow").add(shown))
                    .all(on.then(|| part("span", "ot-tb-i").set("aria-hidden", "true").add(drawing(TICK))))
            });
            panel.set("aria-label", own.title.clone()).all(options)
        })
    }

    pub fn pager<N>(&self) -> Option<Part<N>> {
        let leaf = self.seen.leaf;
        let own = self.footer;
        if self.kit.p.has("more") {
            let left = leaf.total - leaf.to;
            let count = part("span", "ot-tb-dim ot-tb-n").set("aria-live", "polite").say(format!("{} of {}", leaf.to, plural(leaf.total, "row", "rows")));
            let next = (left > 0).then(|| button("ot-tb-pill", Deed::More).set("data-solid", "").say(format!("Show {} more", left.min(leaf.size.unwrap_or(left)))));
            return (leaf.total > 0).then(|| part("div", "ot-tb-foot").key("foot").add(count).all(next));
        }
        let paged = leaf.size.is_some() && leaf.total > 0;
        if !paged && !own {
            return None;
        }
        let mut foot = part("div", "ot-tb-foot").key("foot");
        if !paged {
            return Some(foot);
        }
        foot = foot.add(part("span", "ot-tb-dim ot-tb-n").set("aria-live", "polite").say(self.kit.says(&leaf)));
        if let Some(sizes) = self.kit.p.sizes.as_ref().filter(|sizes| !sizes.is_empty()) {
            let id = format!("{}-size", self.kit.id);
            let now = leaf.size.unwrap_or_default();
            let options = sizes.iter().map(|size| {
                let size = size.max(1.0) as usize;
                button("ot-tb-option", Deed::Size(size)).set("aria-pressed", (size == now).to_string()).set("popovertarget", id.clone()).set("popovertargetaction", "hide").add(text("ot-tb-grow ot-tb-n", size.to_string())).all((size == now).then(|| part("span", "ot-tb-i").set("aria-hidden", "true").add(drawing(TICK))))
            });
            let options = options.collect();
            let opener = part("button", "ot-tb-quiet").set("type", "button").say(format!("{now} a page")).add(icon("", icons::chevron_down()));
            foot = foot.add(hold(&id, "Rows a page", opener, options));
        }
        if leaf.pages > 1 {
            let step = |name: &str, to: Option<usize>, mark: icons::Icon| button("ot-tb-page", Deed::Page(to.unwrap_or(leaf.page))).set("aria-label", name).when(to.is_none(), "disabled", "").add(icon("", mark));
            let pages = sums::steps(leaf.page, leaf.pages).into_iter().enumerate().map(|(place, page)| match page {
                Some(page) => button("ot-tb-page ot-tb-n", Deed::Page(page)).key(format!("page {page}")).set("aria-label", format!("Page {page}")).when(page == leaf.page, "aria-current", "page").say(page.to_string()),
                None => part("span", "ot-tb-page").key(format!("gap {place}")).set("aria-hidden", "true").say("…"),
            });
            let short = part("span", "ot-tb-n ot-tb-short").say(format!("{} / {}", leaf.page, leaf.pages));
            let mut nav = part("nav", "ot-tb-pages").set("aria-label", "Table pages").add(step("Previous page", leaf.page.checked_sub(1).filter(|page| *page > 0), icons::chevron_left())).add(part("span", "ot-tb-numbers").all(pages)).add(short).add(step("Next page", Some(leaf.page + 1).filter(|page| *page <= leaf.pages), icons::chevron_right()));
            if leaf.pages > 7 {
                let input = part("input", "ot-tb-goto").set("type", "text").set("inputmode", "numeric").set("form", "").set("autocomplete", "off").set("placeholder", "Go to").set("aria-label", "Go to page").on("change", act(Deed::Goto));
                nav = nav.add(input);
            }
            foot = foot.add(nav);
        }
        Some(foot)
    }

    pub fn float<N>(&self) -> Option<Part<N>> {
        let p = &self.kit.p;
        let acts = p.actions.is_some() || p.has("removable") && self.kit.picks() || p.has("export") && self.kit.picks();
        if !acts && !p.has("removable") {
            return None;
        }
        let count = self.picked.len();
        let mut stack = part("div", "ot-tb-float").key("float");
        if let Some((_, all)) = &self.mood.last {
            let undo = button("ot-tb-lamp", Deed::Undo).set("id", format!("{}-undo", self.kit.id)).add(drawing("<svg class=\"ot-tb-clock\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"3\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9\" opacity=\".25\"/><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>")).say("Undo");
            stack = stack.add(part("div", "ot-tb-bulk").key(format!("undo {}", self.mood.mark)).add(text("", format!("{} removed", plural(all.len(), "row", "rows")))).add(undo));
        }
        if acts {
            let none = count == 0;
            let mut bar = part("div", "ot-tb-bulk").key("bulk").set("role", "group").set("aria-label", "With the picked rows").when(none, "inert", "").when(none, "data-none", "").add(part("b", "ot-tb-n").say(Format::default().write(count as f64)).add(text("ot-tb-faint", " picked")));
            if count < self.seen.all && !p.has("single") && !self.kit.server() && count > 0 {
                bar = bar.add(button("ot-tb-lamp", Deed::Every).say(format!("Pick all {}", self.seen.all)));
            }
            bar = bar.add(part("i", "ot-tb-rule").set("aria-hidden", "true"));
            for (name, mark) in p.actions.iter().flat_map(|jobs| &jobs.0) {
                bar = bar.add(button("ot-tb-lamp", Deed::Bulk(name.clone())).when(harsh(name), "data-bad", "").all(mark.clone().or_else(|| job_icon(name)).map(|mark| icon("", mark))).add(text("", name.clone())));
            }
            if p.has("export") {
                bar = bar.add(button("ot-tb-lamp", Deed::Csv(false)).add(icon("", icons::copy())).add(text("", "Copy")));
            }
            if p.has("removable") {
                bar = bar.add(button("ot-tb-lamp", Deed::RemoveAll).set("data-bad", "").add(icon("", icons::trash())).add(text("", "Remove")));
            }
            bar = bar.add(button("ot-tb-lamp ot-tb-only", Deed::Nobody).set("aria-label", "Pick nothing").add(icon("", icons::x())));
            stack = stack.add(bar);
        }
        Some(stack)
    }

    pub fn tools<N>(&self, own: Option<N>) -> Option<Part<N>> {
        let p = &self.kit.p;
        let find = p.has("search").then(|| {
            let id = format!("{}-search", self.kit.id);
            let hint = p.placeholder.clone().unwrap_or_else(|| "Search…".into());
            let input = part("input", "").set("id", id.clone()).set("type", "search").set("form", "").set("autocomplete", "off").set("placeholder", hint).set("aria-label", "Search the table").set("aria-controls", self.kit.id.clone()).set("value", self.query).on("input", act(Deed::Find));
            let count = (!self.query.trim().is_empty() && !self.kit.server()).then(|| part("span", "ot-tb-tally ot-tb-n").set("aria-live", "polite").say(format!("{} of {}", self.seen.all, self.seen.rows.len() - self.mood.gone.len())));
            let wipe = (!self.query.is_empty()).then(|| button("ot-tb-tiny", Deed::Wipe).set("aria-label", "Clear the search").add(icon("", icons::x())));
            part("div", "ot-tb-find").add(icon("", icons::search())).add(input).all(count).all(wipe)
        });
        let pills: Vec<Part<N>> = self.sieves().into_iter().map(|column| self.pill(column)).collect();
        let order = self.order_pop();
        let columns = self.columns_pop();
        let add = p.onadd.as_ref().map(|_| button("ot-tb-fill", Deed::Add).key("add").add(icon("", icons::plus())).add(text("", p.add.clone().unwrap_or_else(|| "Add a row".into()))));
        let titled = p.title.is_some();
        let own = own.filter(|_| !titled).map(|own| part("div", "ot-tb-own").add(Kid::Own(own)));
        let last: Vec<Part<N>> = [columns, own, add].into_iter().flatten().collect();
        if find.is_none() && pills.is_empty() && order.is_none() && last.is_empty() {
            return None;
        }
        let middle = (!pills.is_empty() || order.is_some()).then(|| part("div", "ot-tb-pills").key("pills").all(order).all(pills));
        let last = (!last.is_empty()).then(|| part("div", "ot-tb-last").key("last").all(last));
        Some(part("div", "ot-tb-tools").key("tools").all(find).all(middle).all(last))
    }

    pub fn views<N>(&self) -> Option<Part<N>> {
        let views = self.kit.p.views.as_ref()?;
        let now = self.view();
        let tabs = views.0.iter().enumerate().map(|(at, one)| {
            let mut mood = super::Mood::default();
            self.kit.apply(&mut mood, at);
            let count = (!self.kit.server()).then(|| self.kit.ask("", &mood.sifts, &[]).sifted(&self.seen.rows, None).into_iter().filter(|at| !self.mood.gone.contains(&self.seen.ids[*at])).count());
            button("ot-tb-tab", Deed::View(at)).key(format!("view {at}")).set("aria-pressed", (now == Some(at)).to_string()).all(one.icon.clone().map(|mark| icon("", mark))).add(text("", one.name.clone())).all(count.map(|count| part("span", "ot-tb-count").say(count.to_string()).add(text("sr-only", " rows"))))
        });
        Some(part("div", "ot-tb-tabs").key("views").set("role", "group").set("aria-label", "Views").all(tabs))
    }

    fn view(&self) -> Option<usize> {
        self.mood.view.or_else(|| (self.mood.sifts.is_empty()).then_some(0))
    }
}
