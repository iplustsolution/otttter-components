use super::{button, part, sign, Act, Kid, Part};
use crate::icons;
use crate::kit::picker::Date;
use crate::kit::when::{Rules, Tongue, Word};

pub struct Sheet<'a> {
    pub id: &'a str,
    pub month: i32,
    pub tongue: &'static Tongue,
    pub first: u32,
    pub today: Option<Date>,
    pub focus: Date,
    pub weeks: bool,
    pub fixed: bool,
    pub outside: bool,
    pub weekends: bool,
    pub many: bool,
    pub way: &'static str,
    pub day_class: Option<&'a str>,
    pub grid_class: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    pub on: bool,
    pub band: &'static str,
    pub ghost: bool,
    pub why: Option<String>,
    pub dots: Vec<Option<&'static str>>,
    pub note: Option<String>,
    pub said: String,
    pub hue: Option<&'static str>,
}

pub fn day_id(id: &str, date: Date) -> String {
    format!("{id}-{date}")
}

pub fn dates(month: i32, first: u32, fixed: bool) -> Vec<Date> {
    let start = Date::month_start(month);
    let lead = i64::from((start.weekday() + 7 - first) % 7);
    let used = lead + i64::from(start.month_end().day);
    let rows = if fixed { 6 } else { (used + 6) / 7 };
    (0..rows * 7).map(|step| start.add_days(step - lead)).collect()
}

pub fn sheet<N>(s: &Sheet, cell: impl Fn(Date) -> Cell, acts: impl Fn(Date) -> Vec<(&'static str, Act)>, dress: impl Fn(Date, Part<N>) -> Part<N>) -> Part<N> {
    let head = part("div", "ot-mo-row ot-mo-names").set("role", "row")
        .all(s.weeks.then(|| part("span", "ot-mo-wk").set("role", "columnheader").set("aria-label", s.tongue.word(Word::Week)).say("#")))
        .all((0..7).map(|step| (s.first + step) % 7).map(|day| {
            part("span", "ot-mo-name").set("role", "columnheader").set("aria-label", s.tongue.day(day)).when(s.weekends && day >= 5, "data-weekend", "true").say(s.tongue.short_day(day).trim_end_matches('.'))
        }));
    let row = |week: &[Date]| {
        let monday = week.iter().copied().find(|date| date.weekday() == 0).unwrap_or(week[0]);
        let shown = s.outside || week.iter().any(|date| date.month_index() == s.month);
        let number = || {
            let mark = part("span", "ot-mo-wk");
            if shown { mark.set("role", "rowheader").set("aria-label", format!("{} {}", s.tongue.word(Word::Week), monday.week())).say(monday.week().to_string()) } else { mark.set("aria-hidden", "true") }
        };
        part("div", "ot-mo-row").set("role", "row")
            .all(s.weeks.then(number))
            .all(week.iter().map(|&date| day(s, date, &cell, &acts, &dress)))
    };
    let days = dates(s.month, s.first, s.fixed);
    let body = part("div", "ot-mo-body").key(format!("m{}", s.month)).set("role", "rowgroup").put("data-way", (!s.way.is_empty()).then(|| s.way.into())).all(days.chunks(7).map(row));
    part("div", crate::tw("ot-mo", s.grid_class)).set("role", "grid").set("aria-label", s.tongue.title(s.month))
        .when(s.many, "aria-multiselectable", "true").when(s.weeks, "data-weeks", "true").add(head).add(body)
}

fn day<N>(s: &Sheet, date: Date, cell: &impl Fn(Date) -> Cell, acts: &impl Fn(Date) -> Vec<(&'static str, Act)>, dress: &impl Fn(Date, Part<N>) -> Part<N>) -> Part<N> {
    let out = date.month_index() != s.month;
    let slot = part("div", "ot-mo-cell").set("role", "gridcell");
    if out && !s.outside {
        return slot;
    }
    let c = cell(date);
    let mut said = s.tongue.long(date);
    for more in [Some(&c.said), c.note.as_ref(), c.why.as_ref()].into_iter().flatten().filter(|more| !more.is_empty()) {
        said.push_str(", ");
        said.push_str(more);
    }
    let mut face = part("button", crate::tw("ot-mo-day", s.day_class)).set("type", "button").set("aria-label", said)
        .set("tabindex", if !out && date == s.focus { "0" } else { "-1" })
        .put("id", (!out).then(|| day_id(s.id, date)))
        .put("title", c.why.clone().or_else(|| (!c.said.is_empty()).then(|| c.said.clone())))
        .when(out, "data-out", "true")
        .when(c.on, "data-on", "true")
        .when(c.ghost, "data-ghost", "true")
        .when(s.weekends && date.weekday() >= 5, "data-weekend", "true")
        .when(s.today == Some(date), "aria-current", "date")
        .when(c.why.is_some(), "aria-disabled", "true")
        .put("data-hue", c.hue.map(Into::into))
        .add(part("span", "ot-mo-num").say(date.day.to_string()));
    if let Some(note) = c.note {
        face = face.add(part("span", "ot-mo-note").say(note));
    }
    if !c.dots.is_empty() {
        face = face.add(part("span", "ot-mo-dots").set("aria-hidden", "true").all(c.dots.iter().take(3).map(|dot| part("i", "").put("data-hue", dot.map(Into::into)))));
    }
    for (event, act) in acts(date) {
        face = face.on(event, act);
    }
    slot.set("aria-selected", c.on.to_string()).put("data-band", (!c.band.is_empty()).then(|| c.band.into())).when(c.ghost, "data-ghost", "true").add(dress(date, face))
}

pub struct Bar<'a> {
    pub title: String,
    pub level: u8,
    pub back: Option<Act>,
    pub next: Option<Act>,
    pub far_back: Option<Act>,
    pub far_next: Option<Act>,
    pub up: Option<Act>,
    pub years: bool,
    pub unit: &'a str,
    pub head_class: Option<&'a str>,
}

pub fn bar<N>(b: Bar) -> Part<N> {
    let arrow = |act: Option<Act>, name: String, icon: String| {
        let off = act.is_none();
        let made = part("button", "ot-mo-arrow").set("type", "button").set("aria-label", name).when(off, "disabled", "").add(Kid::Draw(icon));
        match act {
            Some(act) => made.on("click", act),
            None => made,
        }
    };
    let title = match b.up {
        Some(up) => button(&crate::tw("ot-mo-title", b.head_class), up).set("aria-expanded", (b.level > 0).to_string()).add(part("span", "").set("aria-live", "polite").say(b.title)).add(sign("ot-mo-down", icons::chevron_down())),
        None => part("span", crate::tw("ot-mo-title", b.head_class)).set("aria-live", "polite").say(b.title),
    };
    part("div", "ot-mo-bar").add(title).add(part("span", "ot-mo-arrows")
        .all(b.years.then(|| arrow(b.far_back, "Previous year".into(), icons::chevrons_left().to_string())))
        .add(arrow(b.back, format!("Previous {}", b.unit), icons::chevron_left().to_string()))
        .add(arrow(b.next, format!("Next {}", b.unit), icons::chevron_right().to_string()))
        .all(b.years.then(|| arrow(b.far_next, "Next year".into(), icons::chevrons_right().to_string()))))
}

pub struct Choice {
    pub id: String,
    pub text: String,
    pub said: String,
    pub on: bool,
    pub now: bool,
    pub off: bool,
    pub focus: bool,
    pub act: Act,
    pub key: Act,
}

pub fn board<N>(label: &str, way: &str, choices: Vec<Choice>) -> Part<N> {
    part("div", "ot-mo-board").key(format!("b {label}")).set("role", "group").set("aria-label", label).put("data-way", (!way.is_empty()).then(|| way.into())).all(choices.into_iter().map(|one| {
        button("ot-mo-pick", one.act).set("id", one.id).set("aria-label", one.said).set("aria-pressed", one.on.to_string()).set("tabindex", if one.focus { "0" } else { "-1" })
            .when(one.on, "data-on", "true").when(one.now, "data-now", "true").when(one.off, "disabled", "").on("keydown", one.key).say(one.text)
    }))
}

pub fn months(id: &str, shown: i32, on: Option<Date>, rules: &Rules, tongue: &Tongue, act: impl Fn(i32) -> Act, key: impl Fn(i32) -> Act) -> Vec<Choice> {
    let year = shown.div_euclid(12);
    (0..12).map(|step| {
        let at = year * 12 + step;
        Choice {
            id: format!("{id}-m{at}"), text: tongue.short_month(step as u32 + 1).trim_end_matches('.').into(), said: tongue.title(at),
            on: on.is_some_and(|on| on.month_index() == at), now: rules.today.is_some_and(|today| today.month_index() == at),
            off: !rules.month_open(at), focus: at == shown, act: act(at), key: key(at),
        }
    }).collect()
}

pub fn years(id: &str, shown: i32, on: Option<Date>, rules: &Rules, act: impl Fn(i32) -> Act, key: impl Fn(i32) -> Act) -> Vec<Choice> {
    let now = shown.div_euclid(12);
    let from = now - now.rem_euclid(12);
    (from..from + 12).map(|year| Choice {
        id: format!("{id}-y{year}"), text: year.to_string(), said: year.to_string(),
        on: on.is_some_and(|on| on.year == year), now: rules.today.is_some_and(|today| today.year == year),
        off: !rules.year_open(year), focus: year == now, act: act(year), key: key(year),
    }).collect()
}
