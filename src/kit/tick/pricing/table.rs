use super::deal::{Mark, Spec};
use super::{info, tick, Deed};
use crate::kit::tick::{part, sign, Act, Kid, Part};
use crate::{icons, Color, Look, Size, Variant, Visual};

pub struct Column {
    pub name: String,
    pub price: String,
    pub best: bool,
    pub off: bool,
    pub href: Option<String>,
    pub action: String,
    pub at: Option<usize>,
}

pub struct Setting {
    pub title: String,
    pub id: String,
    pub only: bool,
    pub color: Color,
}

fn cell<N>(text: &str) -> Vec<Kid<N>> {
    let heard = |mark: Mark, said: &str| vec![tick(mark).into(), part("span", "sr-only").say(said).into()];
    match text.trim().to_lowercase().as_str() {
        "yes" | "true" | "\u{2713}" => heard(Mark::Yes, "Included"),
        "" | "no" | "false" | "-" | "\u{2014}" => heard(Mark::No, "Not included"),
        "soon" => vec![part("span", "ot-pr-chip").say("Soon").into()],
        _ => vec![part("span", "ot-pr-value").say(text).into()],
    }
}

fn go<N>(column: &Column, color: Color) -> Option<Part<N>> {
    let look = Look { color: Some(if column.best { color } else { Color::Default }), variant: Some(if column.best { Variant::Solid } else { Variant::Outline }), size: Size::Sm, ..Look::default() };
    let class = crate::kit::button::classes(&look, false, false);
    let words = format!("{}: {}", column.action, column.name);
    match (&column.href, column.at) {
        (Some(href), _) if !column.off => Some(part("a", class).set("href", href.clone()).set("aria-label", words).say(column.action.clone())),
        (_, Some(at)) => Some(part("button", class).set("type", "button").when(column.off, "disabled", "").set("aria-label", words).on("click", Act::Price(Deed::Choose(at))).say(column.action.clone())),
        _ => None,
    }
}

pub fn draw<N>(rows: &[Spec], columns: Vec<Column>, setting: &Setting) -> Part<N> {
    let plans = columns.len();
    let id = &setting.id;
    let start = columns.iter().position(|column| column.best).unwrap_or(0);
    let same = |row: &Spec| !row.cells.is_empty() && row.same(plans);
    let even = plans < 2 || rows.iter().filter(|row| !row.cells.is_empty()).all(same);
    let toggle = part("label", "ot-pr-diff").add(part("input", "").set("type", "checkbox").set("role", "switch").set("form", "").set("id", format!("{id}-diff")).when(setting.only, "checked", "")).add(part("span", "").say("Only differences"));
    let cap = part("div", "ot-pr-cap").add(part("h3", "").set("id", format!("{id}-title")).say(setting.title.clone())).all((plans > 1).then_some(toggle));
    let tabs = part("div", "ot-pr-seg ot-pr-tabs").set("role", "radiogroup").set("aria-label", "Plan to show").set("data-n", plans.clamp(1, 9).to_string()).all(columns.iter().enumerate().map(|(at, column)| {
        part("label", "").add(part("input", "").set("type", "radio").set("form", "").set("name", format!("{id}-tab")).set("value", at.to_string()).when(at == start, "checked", "")).add(part("span", "").say(column.name.clone()))
    }));
    let head = part("tr", "").add(part("th", "").set("scope", "col").add(part("span", "ot-pr-gone").say("Feature"))).all(columns.iter().map(|column| {
        part("th", "").set("scope", "col").when(column.best, "data-best", "").add(part("div", "ot-pr-col").add(part("b", "").say(column.name.clone())).add(part("span", "").say(column.price.clone())).all(go(column, setting.color)))
    }));
    let mut bodies: Vec<(Option<&Spec>, Vec<&Spec>)> = Vec::new();
    for row in rows {
        if row.cells.is_empty() {
            bodies.push((Some(row), Vec::new()));
        } else if let Some((_, inside)) = bodies.last_mut() {
            inside.push(row);
        } else {
            bodies.push((None, vec![row]));
        }
    }
    let bodies = bodies.into_iter().enumerate().map(|(at, (title, inside))| {
        let group = title.map(|title| {
            let fold = part("label", "")
                .add(part("input", "").set("type", "checkbox").set("form", "").set("id", format!("{id}-fold{at}")).set("aria-label", format!("Hide {}", title.name)))
                .add(part("span", "").say(title.name.clone()))
                .add(sign("inline-flex", icons::chevron_down()));
            part("tr", "").set("data-group", "").add(part("th", "").set("scope", "rowgroup").set("colspan", (plans + 1).to_string()).add(fold))
        });
        let still = plans > 1 && inside.iter().all(|row| same(row));
        let lines = inside.into_iter().map(|row| {
            let name = part("th", "").set("scope", "row").say(row.name.clone()).all(row.badge.clone().map(|text| part("span", "ot-pr-chip").say(text))).all(row.tip.as_deref().map(|tip| info(&row.name, tip)));
            part("tr", "").when(plans > 1 && same(row), "data-same", "").add(name).all(columns.iter().enumerate().map(|(at, column)| part("td", "").when(column.best, "data-best", "").all(cell(row.cells.get(at).map_or("", String::as_str)))))
        });
        part("tbody", "").when(still, "data-same", "").all(group).all(lines)
    });
    let table = part("table", "").set("aria-labelledby", format!("{id}-title")).add(part("thead", "").add(head)).all(bodies);
    let wide = part("div", "ot-pr-wide").set("tabindex", "0").set("role", "region").set("aria-labelledby", format!("{id}-title")).add(table);
    part("section", "ot-pr-cmp")
        .set("aria-labelledby", format!("{id}-title"))
        .set("data-n", plans.clamp(1, 9).to_string())
        .when(even, "data-even", "")
        .add(cap)
        .add(tabs)
        .add(wide)
        .add(part("p", "ot-pr-none").add(sign("", Visual::from(icons::check()))).say("These plans are the same here."))
}
