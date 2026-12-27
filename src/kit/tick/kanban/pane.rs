use super::draw::Look;
use super::face::{act, due_text, rank_look};
use super::item::{level, level_name, KanbanCard};
use super::live::{Asks, Deed, Done, Field, Job, Kit, Menu, Mood, Poke, What};
use crate::kit::many_css::hue;
use crate::kit::number;
use crate::kit::picker::Date;
use crate::kit::tick::{button, part, sign, Part};
use crate::{icons, Color, Visual};

const DAYS: [(&str, &str); 7] = [("Mo", "Monday"), ("Tu", "Tuesday"), ("We", "Wednesday"), ("Th", "Thursday"), ("Fr", "Friday"), ("Sa", "Saturday"), ("Su", "Sunday")];

pub fn iso(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

pub fn pane_name(field: Field) -> &'static str {
    match field {
        Field::Lane => "Lane",
        Field::Priority => "Priority",
        Field::Due => "Due date",
        Field::Points => "Points",
        Field::Blocked => "Blocked by",
        Field::Title => "Title",
        Field::Text => "Description",
    }
}

impl Kit {
    pub fn pane_id(&self, field: Field) -> String {
        let word = match field {
            Field::Lane => "lane",
            Field::Priority => "rank",
            Field::Due => "due",
            Field::Points => "points",
            Field::Blocked => "stop",
            Field::Title => "title",
            Field::Text => "text",
        };
        format!("{}-p-{word}", self.id)
    }

    fn day_id(&self, date: Date) -> String {
        format!("{}-day-{}", self.id, iso(date))
    }

    pub fn hot_id(&self, mood: &Mood) -> Option<String> {
        let menu = mood.menu.as_ref()?;
        match menu.day {
            Some(day) => Some(self.day_id(day)),
            None => self.rows(mood, &menu.what).get(menu.hot).filter(|row| row.job.is_some()).map(|_| format!("{}-m-{}", self.id, menu.hot)),
        }
    }

    pub fn shut(&self, mood: &mut Mood, done: &mut Done) {
        if let Some(Menu { what: What::Set(_, field), .. }) = mood.menu.take() {
            done.asks.push(Asks::Focus(self.pane_id(field)));
        }
    }

    pub fn start_at(&self, mood: &Mood, what: &What) -> (usize, Option<Date>) {
        match what {
            What::Set(id, Field::Due) => {
                let due = self.deck(mood).find(id).and_then(|card| card.due.as_deref().and_then(Date::parse));
                (usize::MAX, Some(due.or(self.today).unwrap_or(Date::from_days(0))))
            }
            What::Set(..) => (self.rows(mood, what).iter().position(|row| row.on == Some(true)).unwrap_or(0), None),
            _ => (usize::MAX, None),
        }
    }

    pub fn month(&self, mood: &mut Mood, done: &mut Done, by: i32) {
        if let Some(menu) = &mut mood.menu {
            menu.day = menu.day.map(|day| day.add_months(by));
            done.asks.push(Asks::Focus(self.host()));
        }
    }

    pub fn day_key(&self, mood: &mut Mood, done: &mut Done, menu: &Menu, poke: &Poke) {
        let (Some(day), What::Set(id, field)) = (menu.day, &menu.what) else { return };
        let set = |date: Option<Date>| Job::Set(id.clone(), *field, date.map(iso).unwrap_or_default());
        let weekday = i64::from(day.weekday());
        let months = if poke.shift { 12 } else { 1 };
        let new = match poke.key.as_str() {
            "ArrowLeft" => day.add_days(-1),
            "ArrowRight" => day.add_days(1),
            "ArrowUp" => day.add_days(-7),
            "ArrowDown" => day.add_days(7),
            "Home" => day.add_days(-weekday),
            "End" => day.add_days(6 - weekday),
            "PageUp" => day.add_months(-months),
            "PageDown" => day.add_months(months),
            "Enter" | " " => return self.work(mood, done, &set(Some(day))),
            "t" | "T" => return self.work(mood, done, &set(self.today)),
            "Delete" | "Backspace" => return self.work(mood, done, &set(None)),
            "Escape" | "Tab" => return self.shut(mood, done),
            _ => day,
        };
        mood.menu = Some(Menu { day: Some(new), ..menu.clone() });
    }

    pub fn count_by(&self, mood: &mut Mood, done: &mut Done, id: &str, more: bool, typed: Option<f64>) {
        let now = typed.or_else(|| self.deck(mood).find(id).and_then(|card| card.points)).unwrap_or(0.0);
        let new = if more { now + 1.0 } else { (now - 1.0).max(0.0) };
        self.save_field(mood, done, id, Field::Points, &number(new));
        mood.said = format!("{} points", number(new));
    }

    pub fn field_key(&self, mood: &mut Mood, done: &mut Done, id: &str, field: Field, poke: &Poke) {
        match (poke.key.as_str(), field) {
            ("Escape", _) => *done = self.act(mood, &Deed::Close, poke),
            ("ArrowUp" | "ArrowDown", Field::Points) => self.count_by(mood, done, id, poke.key == "ArrowUp", poke.value.trim().replace(',', ".").parse().ok()),
            ("ArrowUp" | "ArrowDown", _) => self.menu(mood, done, &What::Set(id.to_string(), field), true, poke),
            _ => {}
        }
    }

    fn opener<N>(&self, mood: &Mood, card: &KanbanCard, field: Field, value: &str) -> Part<N> {
        let what = What::Set(card.id.clone(), field);
        let open = mood.menu.as_ref().is_some_and(|menu| menu.what == what);
        button("ot-kb-opener", act(Deed::Menu(what, true)))
            .set("id", self.pane_id(field))
            .set("aria-haspopup", if field == Field::Due { "dialog" } else { "listbox" })
            .set("aria-expanded", open.to_string())
            .set("aria-label", format!("{}: {value}", pane_name(field)))
            .on("keydown", act(Deed::FieldKey(card.id.clone(), field)))
    }

    fn pane_row<N>(&self, field: Field, control: Part<N>) -> Part<N> {
        part("div", "ot-kb-field").add(part("span", "").set("aria-hidden", "true").say(pane_name(field))).add(control)
    }

    pub(super) fn lane_field<N>(&self, look: &Look<'_, N>, card: &KanbanCard) -> Part<N> {
        let lane = look.lanes.iter().find(|lane| lane.id == card.lane);
        let title = lane.map(|lane| lane.title.clone()).unwrap_or_default();
        let icon = lane.and_then(|lane| lane.icon.clone());
        let color = lane.map_or(Color::Stone, |lane| self.tint(&look.lanes, lane));
        self.pane_row(Field::Lane, picked(self.opener(look.mood, card, Field::Lane, &title), icon, Some(color), &title))
    }

    pub(super) fn rank_field<N>(&self, mood: &Mood, card: &KanbanCard) -> Part<N> {
        let name = level_name(card.priority.as_deref().map_or(0, level));
        let (icon, color) = rank_look(name);
        self.pane_row(Field::Priority, picked(self.opener(mood, card, Field::Priority, name), Some(icon), Some(color), name))
    }

    pub(super) fn due_field<N>(&self, mood: &Mood, card: &KanbanCard) -> Part<N> {
        let due = card.due.as_deref();
        let date = due.and_then(Date::parse);
        let text = date.map(Date::nice).or_else(|| due.map(str::to_string)).unwrap_or_else(|| "No date".into());
        let near = due.map(|due| due_text(due, self.today)).filter(|(word, _)| date.is_some() && !word.starts_with(|letter: char| letter.is_ascii_digit()));
        let says = near.as_ref().map_or(text.clone(), |(word, _)| format!("{text}, {word}"));
        let state = due.map(|due| due_text(due, self.today).1.to_string());
        let mut out = picked(self.opener(mood, card, Field::Due, &says), Some(icons::calendar().into()), None, &text).put("data-due", state).when(due.is_none(), "data-none", "");
        if let Some((word, _)) = near {
            out.kids.insert(2, part("small", "").say(word).into());
        }
        self.pane_row(Field::Due, out)
    }

    pub(super) fn points_field<N>(&self, mood: &Mood, card: &KanbanCard) -> Part<N> {
        let one = |more: bool, label: &str, icon: icons::Icon| button("ot-kb-tool", act(Deed::Step(card.id.clone(), more))).set("aria-label", label).set("title", label).add(sign("ot-kb-ic", icon));
        let typed = part("input", "")
            .key(format!("points-{}", mood.slips))
            .set("id", self.pane_id(Field::Points))
            .set("type", "text")
            .set("inputmode", "decimal")
            .set("autocomplete", "off")
            .set("placeholder", "None")
            .set("aria-label", pane_name(Field::Points))
            .set("value", card.points.map(number).unwrap_or_default())
            .on("keydown", act(Deed::FieldKey(card.id.clone(), Field::Points)))
            .on("change", act(Deed::Save(card.id.clone(), Field::Points)));
        let less = one(false, "One point less", icons::minus()).when(card.points.unwrap_or(0.0) <= 0.0, "disabled", "");
        self.pane_row(Field::Points, part("div", "ot-kb-amount").set("role", "group").set("aria-label", pane_name(Field::Points)).add(less).add(typed).add(one(true, "One point more", icons::plus())))
    }

    pub(super) fn month_box<N>(&self, mood: &Mood, menu: &Menu, day: Date) -> Part<N> {
        let What::Set(id, field) = &menu.what else { return part("div", "") };
        let set = |date: Option<Date>| act(Deed::Do(Job::Set(id.clone(), *field, date.map(iso).unwrap_or_default())));
        let due = self.deck(mood).find(id).and_then(|card| card.due.as_deref().and_then(Date::parse));
        let turn = |by: i32, label: &str, icon: icons::Icon| button("ot-kb-tool", act(Deed::Month(by))).set("tabindex", "-1").set("aria-label", label).set("title", label).add(sign("ot-kb-ic", icon));
        let month = format!("{} {}", day.month_name(), day.year);
        let first = Date::new(day.year, day.month, 1);
        let start = first.add_days(-i64::from(first.weekday()));
        let days = part("div", "ot-kb-days")
            .key(iso(first))
            .set("role", "grid")
            .set("aria-label", &month)
            .add(part("div", "ot-kb-week").set("role", "row").all(DAYS.iter().map(|(short, long)| part("span", "").set("role", "columnheader").set("aria-label", *long).say(*short))))
            .all((0..6).map(|week| {
                part("div", "ot-kb-week").set("role", "row").all((0..7).map(|at| {
                    let date = start.add_days(week * 7 + at);
                    button("ot-kb-day", set(Some(date)))
                        .set("id", self.day_id(date))
                        .set("role", "gridcell")
                        .set("tabindex", "-1")
                        .set("aria-label", date.long())
                        .set("aria-selected", (due == Some(date)).to_string())
                        .when(date.month != day.month, "data-far", "")
                        .when(self.today == Some(date), "aria-current", "date")
                        .when(date == day, "data-hot", "")
                        .say(date.day.to_string())
                }))
            }));
        let foot = |label: &str, key: &str, date: Option<Date>| button("ot-kb-btn", set(date)).set("tabindex", "-1").add(part("span", "").say(label)).add(part("kbd", "").set("aria-hidden", "true").say(key));
        part("div", "ot-kb-menu")
            .set("role", "dialog")
            .set("aria-label", pane_name(*field))
            .set("data-month", "")
            .add(part("div", "ot-kb-monthtop").add(turn(-1, "Previous month", icons::chevron_left())).add(part("b", "").set("aria-live", "polite").say(month)).add(turn(1, "Next month", icons::chevron_right())))
            .add(days)
            .add(part("div", "ot-kb-monthend").all(self.today.map(|today| foot("Today", "T", Some(today)))).all(due.is_some().then(|| foot("Clear", "Del", None))))
    }
}

pub fn mark<N>(icon: Option<Visual>) -> Part<N> {
    match icon {
        Some(icon) => sign("ot-kb-ic", icon),
        None => part("span", "ot-kb-ic").set("aria-hidden", "true").add(part("span", "ot-kb-dot")),
    }
}

fn picked<N>(out: Part<N>, icon: Option<Visual>, color: Option<Color>, text: &str) -> Part<N> {
    out.put("data-hue", color.map(|color| hue(color).to_string())).add(mark(icon)).add(part("span", "ot-kb-mtext").say(text)).add(sign("ot-kb-ic", icons::chevrons_up_down()))
}
