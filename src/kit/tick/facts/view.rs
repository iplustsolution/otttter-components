use super::item::{FactTerm, Sense};
use super::live::{keyed, Deed, How, Live};
use super::value::{chip, copier, lit, mark, soft, star, swatch, text, tick, verdict, Eye};
use super::{heading, sheet, Extra, Facts};
use crate::kit::cx;
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::tick::month::{bar, sheet as month_sheet, Bar, Cell, Sheet};
use crate::kit::tick::{button, part, stat, stat_css, Act, Kid, Part};
use crate::kit::when::Word;
use crate::kit::hash;
use crate::{icons, Color, Num, Radius};

type Row = (String, FactTerm);

struct View<'a> {
    p: &'a Facts<()>,
    live: Option<&'a Live<'a>>,
    lay: &'static str,
    find: &'a str,
    site: Option<&'a str>,
}

pub(super) fn plural(count: usize, one: &str) -> String {
    format!("{count} {one}{}", if count == 1 { "" } else { "s" })
}

fn act(deed: Deed) -> Act {
    Act::Facts(deed)
}

fn tool<N>(icon: icons::Icon, name: String, deed: Deed) -> Part<N> {
    button("ot-dl-tool", act(deed)).set("aria-label", name.clone()).set("title", name).add(mark(icon))
}

fn collect<N>(root: &Part<N>, found: &mut Vec<String>) {
    for (name, value) in &root.attrs {
        match *name {
            "class" => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-dl")).map(String::from)),
            "data-lay" | "data-paint" | "data-skin" | "data-w" | "data-fit" | "data-room" | "data-hue" => found.push(format!("{}-{value}", name.trim_start_matches("data-"))),
            _ => {}
        }
    }
    for kid in &root.kids {
        match kid {
            Kid::Part(inner) => collect(inner, found),
            Kid::Draw(svg) if svg.contains("ot-dl-draw") => found.push("ot-dl-draw".into()),
            _ => {}
        }
    }
}

pub(super) fn dress<N>(root: Part<N>) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    found.sort_unstable();
    found.dedup();
    let mut css = sheet(&found);
    if found.iter().any(|word| word == "ot-dl-roll") {
        css.push_str(&stat::slim(&root, &stat_css::base()));
    }
    root.add(part("style", "").say(css))
}

fn barcode<N>(code: &str) -> Part<N> {
    let mut seed = hash(code) | 1;
    let mut at = 0u32;
    let mut bars = String::new();
    while at < 180 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let (wide, gap) = (1 + seed % 3, 1 + (seed >> 8) % 3);
        bars.push_str(&format!("<rect x=\"{at}\" width=\"{wide}\" height=\"40\"/>"));
        at += wide + gap;
    }
    part("div", "ot-dl-barcode")
        .add(part("span", "").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 {at} 40\" preserveAspectRatio=\"none\" fill=\"currentColor\">{bars}</svg>"))))
        .add(part("span", "ot-dl-mono").say(code))
}

fn check<N>(class: &str, name: &str, on: Option<bool>) -> Part<N> {
    let input = part("input", class).set("type", "checkbox").when(on == Some(true), "checked", "");
    let input = if on.is_some() { input.on("change", act(Deed::Filled)) } else { input };
    part("label", "ot-dl-check").add(input).add(part("span", "ot-dl-track").set("aria-hidden", "true")).say(name)
}

pub(super) fn draw<N>(p: &Facts<()>, live: Option<&Live>, site: Option<&str>, mut extra: Extra<N>) -> Part<N> {
    let own;
    let rows: Vec<&Row> = match live {
        Some(live) => live.kit.order(live.mood).into_iter().map(|at| &live.kit.rows[at]).collect(),
        None => {
            own = keyed(p.terms());
            own.iter().collect()
        }
    };
    let find = live.map_or("", |live| live.mood.find.trim());
    let view = View { p, live, lay: p.lay(), find, site };
    let look = &p.look;
    let paint = p.paint();
    let grabbed = live.and_then(|live| live.mood.grab.as_ref());
    let table = matches!(view.lay, "compare" | "table" | "invoice") && (p.columns.is_some() || rows.iter().any(|(_, term)| term.cells.len() > 1 && term.sense != Sense::Tags));
    let terms: Vec<FactTerm> = rows.iter().map(|(_, term)| term.clone()).collect();
    let mut root = part("div", look.finish(&cx(&["ot-dl w-full min-w-0", &p.vars()])))
        .put("id", look.id.clone().or_else(|| live.map(|live| live.kit.id.clone())))
        .set("data-lay", view.lay)
        .set("data-size", Facts::size(look))
        .set("data-hue", hue(look.color.unwrap_or_default()))
        .set("data-w", p.wide(&terms).to_string())
        .put("data-fit", matches!(view.lay, "list" | "striped" | "spec").then(|| p.fit(&terms).to_string()))
        .put("data-room", table.then(|| p.room(&terms).to_string()))
        .put("data-round", look.radius.map(|radius: Radius| radius.name().into()))
        .put("data-paint", paint.map(Into::into))
        .put("data-skin", p.skin().map(Into::into))
        .when(paint.is_some() || p.skin().is_some(), "data-framed", "")
        .when(p.has("dense"), "data-dense", "")
        .when(p.has("end"), "data-end", "")
        .when(p.has("reverse"), "data-reverse", "")
        .when(p.has("bare"), "data-bare", "")
        .when(p.has("striped"), "data-striped", "")
        .when(p.has("print"), "data-print", "")
        .when(live.is_some_and(|live| live.kit.edits()), "data-edits", "")
        .when(grabbed.is_some(), "data-grab", "")
        .when(p.wait(), "aria-busy", "true");
    if p.title.is_none() {
        if let Some(label) = &p.label {
            root = root.set("role", "group").set("aria-label", label.clone());
        }
    }
    let mut body = part("div", "ot-dl-body");
    if grabbed.is_some() {
        root = root.add(part("div", "ot-dl-catch").on("pointerup", act(Deed::Drop)));
        body = body.on("pointerup", act(Deed::Drop));
    }
    let actions = extra.actions.take();
    body = body.all(view.head(&rows, table, actions));
    if let Some(why) = p.error.as_ref().filter(|why| !why.trim().is_empty()) {
        let retry = p.onretry.is_some().then(|| button("ot-dl-btn", act(Deed::Reload)).add(mark(icons::refresh_cw())).say("Try again"));
        body = body.add(part("div", "ot-dl-error").set("role", "alert").add(mark(icons::circle_exclamation_point())).add(text("", why.clone())).all(retry));
    } else {
        body = view.lists(body, &rows, table, &mut extra);
    }
    if live.is_some_and(|live| live.mood.all.is_some()) {
        let save = button("ot-dl-btn", act(Deed::Save)).set("data-kind", "main").say("Save");
        let cancel = button("ot-dl-btn", act(Deed::Cancel)).say("Cancel");
        body = body.add(part("div", "ot-dl-save").add(text("ot-dl-dim", "Enter saves, Escape drops")).add(cancel).add(save));
    }
    if let Some(code) = &p.barcode {
        body = body.add(barcode(code));
    }
    if let Some(footer) = extra.footer.take() {
        body = body.add(part("div", "ot-dl-foot").add(Kid::Own(footer)));
    }
    root = root.add(body).all(extra.foot.into_iter().map(Kid::Own));
    if let Some(live) = live {
        root = root.add(part("span", "sr-only").key("said").set("role", "status").say(view.says(live)));
    }
    root.main = true;
    root
}

impl View<'_> {
    fn eye(&self, flat: bool) -> Eye<'_> {
        Eye { flat, find: self.find, ..self.p.eye() }
    }

    fn shown(&self, row: &Row) -> String {
        self.live.map_or_else(|| row.1.text(), |live| live.kit.shown(live.mood, live.value, &row.0))
    }

    fn says(&self, live: &Live) -> String {
        if let Some(key) = &live.mood.fresh {
            if live.kit.failure(live.mood, key).is_some() {
                return format!("{key} was not saved");
            }
            if live.kit.saving(key) {
                return format!("Saving {key}");
            }
            if live.said.is_empty() {
                return format!("{key} saved");
            }
        }
        live.said.into()
    }

    fn plain(&self, row: &Row) -> String {
        self.p.eye().plain(&row.1, &self.shown(row))
    }

    fn copied(&self, name: &str) -> bool {
        self.live.is_some_and(|live| live.mood.copied.as_deref() == Some(name))
    }

    fn head<N>(&self, rows: &[&Row], table: bool, actions: Option<N>) -> Option<Part<N>> {
        let p = self.p;
        let title = p.title.as_ref().map(|title| part(heading(p.level), crate::tw("ot-dl-title", p.title_class.as_deref())).say(title.clone()));
        let words = p.text.as_ref().map(|text| part("p", "ot-dl-text").say(text.clone()));
        let icon = p.icon.clone().map(|icon| part("span", "ot-dl-tile").set("aria-hidden", "true").add(Kid::from(icon)));
        let mut end: Vec<Kid<N>> = Vec::new();
        if let Some(live) = self.live {
            if p.has("search") {
                let id = format!("{}-find", live.kit.id);
                let input = part("input", "ot-dl-find").set("id", id).set("type", "search").set("form", "").set("autocomplete", "off").set("placeholder", "Search").set("aria-label", "Search these details").set("value", live.mood.find.clone())
                    .on("input", act(Deed::Find)).on("keydown", act(Deed::FindKey));
                let wipe = (!live.mood.find.is_empty()).then(|| tool(icons::x(), "Clear search".into(), Deed::Clear));
                end.push(part("span", "ot-dl-finder").add(mark(icons::search())).add(input).all(wipe).into());
            }
        }
        if p.has("filled") {
            end.push(check("ot-dl-only", "Only filled", self.live.map(|live| live.mood.filled)).into());
        }
        if p.has("differences") && table {
            end.push(check("ot-dl-differ", "Only differences", None).into());
        }
        if p.has("copy_all") {
            let all = rows.iter().map(|row| format!("{}: {}", row.1.name, self.plain(row))).collect::<Vec<_>>().join("\n");
            end.push(copier("all details", "all details", &all, self.copied("all details"), self.site).into());
        }
        if let Some(live) = self.live.filter(|live| live.kit.forms() && live.mood.all.is_none() && !p.wait()) {
            end.push(button("ot-dl-btn", act(Deed::Edit)).set("id", format!("{}-edit", live.kit.id)).add(mark(icons::pencil())).say("Edit").into());
        }
        end.extend(actions.map(Kid::Own));
        if title.is_none() && words.is_none() && icon.is_none() && end.is_empty() {
            return None;
        }
        let said = part("div", "ot-dl-words").all(title).all(words);
        Some(part("div", "ot-dl-top").all(icon).add(said).all((!end.is_empty()).then(|| part("div", "ot-dl-end").all(end))))
    }

    fn sections<'r>(&self, rows: &[&'r Row]) -> Vec<(Option<String>, Vec<&'r Row>)> {
        let mut out: Vec<(Option<String>, Vec<&Row>)> = Vec::new();
        for row in rows {
            let pinned = self.live.is_some_and(|live| live.mood.pins.contains(&row.0));
            let name = if pinned { Some("Pinned".to_string()) } else { row.1.group.clone() };
            match out.iter_mut().find(|(known, _)| *known == name) {
                Some((_, list)) => list.push(row),
                None => out.push((name, vec![row])),
            }
        }
        out
    }

    fn lists<N>(&self, mut body: Part<N>, all: &[&Row], table: bool, extra: &mut Extra<N>) -> Part<N> {
        let p = self.p;
        if p.wait() {
            return body.add(self.bones(all));
        }
        let needle = self.find.to_lowercase();
        let eye = p.eye();
        let hit = |row: &&&Row| p.hunt.is_some() || eye.hits(&row.1, &self.shown(row), &needle);
        let rows: Vec<&Row> = all.iter().filter(hit).copied().collect();
        let kids = std::mem::take(&mut extra.kids);
        if rows.is_empty() && kids.is_empty() {
            let clear = (!self.find.is_empty()).then(|| button("ot-dl-btn", act(Deed::Clear)).say("Clear search"));
            let why = if self.find.is_empty() { p.empty.clone() } else { Some(format!("Nothing matches \u{201c}{}\u{201d}", self.find)) };
            return body.all(why.map(|why| part("div", "ot-dl-empty").add(part("p", "").say(why)).all(clear)));
        }
        if table {
            return body.add(self.table(&rows)).all(self.sums(&rows, extra)).all(kids.into_iter().map(Kid::Own));
        }
        let most = p.more.filter(|_| self.find.is_empty()).map_or(usize::MAX, |more| more.get().max(1.0) as usize);
        let sections = self.sections(&rows);
        let last = sections.len().saturating_sub(1);
        let mut kids = Some(kids);
        let mut seen = 0;
        for (at, (name, list)) in sections.into_iter().enumerate() {
            let late = seen >= most;
            let count = list.len();
            let mut made = part("dl", "ot-dl-list");
            for row in list {
                made = made.add(self.row(row, seen >= most, extra));
                seen += 1;
            }
            if at == last {
                made = made.all(kids.take().unwrap_or_default().into_iter().map(Kid::Own));
            }
            let level = Num(f64::from(crate::kit::text::level_of(p.level, 3) + 1).min(6.0));
            body = body.add(match name {
                None => made,
                Some(name) if p.has("fold") => {
                    let summary = part("summary", "ot-dl-group").add(text("", name.clone())).add(text("ot-dl-count", count.to_string())).add(mark(icons::chevron_down()));
                    part("details", "ot-dl-part").key(name).set("open", "").when(late, "data-late", "").add(summary).add(made)
                }
                Some(name) => part("div", "ot-dl-part").key(name.clone()).when(late, "data-late", "").add(part(heading(Some(level)), "ot-dl-group").say(name)).add(made),
            });
        }
        if seen > most {
            let input = part("input", "ot-dl-all").set("type", "checkbox").set("aria-label", "Show all details");
            let words = part("span", "ot-dl-less").set("aria-hidden", "true").add(text("", format!("Show {} more", seen - most))).add(text("", "Show less"));
            body = body.add(part("label", "ot-dl-more").add(input).add(words).add(mark(icons::chevron_down())));
        }
        body
    }

    fn bones<N>(&self, rows: &[&Row]) -> Part<N> {
        let count = if rows.is_empty() { 4 } else { rows.len().min(12) };
        let line = |at: usize| {
            let name = rows.get(at).map(|row| row.1.name.clone());
            let label = part("dt", "ot-dl-k").add(match name {
                Some(name) => text("ot-dl-n", name),
                None => part("span", "ot-dl-bone").set("data-n", ((at + 1) % 3).to_string()),
            });
            part("div", "ot-dl-row").add(label).add(part("dd", "ot-dl-v").add(part("span", "ot-dl-bone").set("data-n", (at % 4).to_string())).add(text("sr-only", "Loading")))
        };
        part("dl", "ot-dl-list").all((0..count).map(line))
    }

    fn label<N>(&self, term: &FactTerm, key: &str) -> Part<N> {
        let tag = crate::tw("ot-dl-k", self.p.label_class.as_deref());
        let icon = term.icon.clone().map(|icon| part("span", "ot-dl-i").put("data-hue", term.color.map(|color| hue(color).into())).set("aria-hidden", "true").add(Kid::from(icon)));
        let dot = (self.lay == "audit" && icon.is_none()).then(|| part("i", "ot-dl-i ot-dl-pin").put("data-hue", term.color.map(|color| hue(color).into())).set("aria-hidden", "true"));
        let mut label = part("dt", tag).all(icon).all(dot).add(part("span", "ot-dl-n").all(lit(&term.name, self.find)));
        if term.has("required") {
            label = label.add(part("span", "ot-dl-must").set("title", "Needed").add(part("span", "").set("aria-hidden", "true").say("*")).add(text("sr-only", "needed")));
        }
        if term.has("edited") || self.live.is_some_and(|live| live.kit.edits() && live.mood.all.is_none() && live.kit.stored(live.mood, live.value, key) != term.text()) {
            label = label.add(part("span", "ot-dl-was").set("title", "Edited").add(text("sr-only", "edited")));
        }
        if let Some(tip) = &term.tip {
            label = label.add(part("button", "ot-dl-tip").set("type", "button").set("aria-label", format!("{}: {tip}", term.name)).add(mark(icons::info())).add(part("span", "ot-dl-hintbox").set("aria-hidden", "true").say(tip.clone())));
        }
        label.all(term.hint.clone().map(|hint| text("ot-dl-hint", hint)))
    }

    fn row<N>(&self, row: &Row, late: bool, extra: &mut Extra<N>) -> Part<N> {
        let (key, term) = row;
        let shown = self.shown(row);
        let slot = term.slot.and_then(|at| extra.puts.get_mut(at)).and_then(Option::take);
        let nothing = shown.trim().is_empty() && slot.is_none() && term.inside.is_empty();
        let total = term.has("total");
        let mut made = part("div", crate::tw("ot-dl-row", self.p.row_class.as_deref()))
            .key(key.clone())
            .when(late, "data-late", "")
            .when(nothing, "data-none", "")
            .when(total, "data-total", "")
            .when(term.has("rule"), "data-rule", "")
            .when(term.has("wide") || !term.inside.is_empty(), "data-wide", "")
            .when(term.has("muted"), "data-muted", "")
            .when(term.has("strong"), "data-strong", "")
            .put("data-tone", ["good", "bad", "warn"].into_iter().find(|tone| term.has(tone)).map(Into::into))
            .add(self.label(term, key));
        if let Some(live) = self.live {
            made = made.when(live.mood.grab.as_ref() == Some(key), "data-held", "");
            if live.mood.grab.is_some() {
                made = made.on("pointerover", act(Deed::Over(key.clone())));
            }
        }
        let mut value = part("dd", crate::tw("ot-dl-v", self.p.value_class.as_deref()));
        let editor = self.live.and_then(|live| self.editor(live, row, &shown));
        let edited = editor.is_some();
        value = match (slot, editor) {
            (Some(node), _) => value.add(Kid::Own(node)),
            (None, Some(editor)) => value.all(editor),
            (None, None) if !term.inside.is_empty() => {
                let inner = keyed(term.inside.clone());
                value.add(part("dl", "ot-dl-nest").all(inner.iter().map(|(_, one)| part("div", "").add(self.label(one, &one.name)).add(part("dd", "ot-dl-v").all(self.eye(false).draw(one, &one.text()))))))
            }
            (None, None) if self.lay == "diff" => value.all(self.lines(term, &shown)),
            (None, None) if term.sense == Sense::Text && term.cells.len() > 1 => value.all(term.cells.iter().map(|cell| text("ot-dl-t", cell.clone()))),
            (None, None) => {
                let mut inner = self.eye(false).draw(term, &shown);
                if term.has("struck") {
                    inner = vec![part("s", "ot-dl-del").all(inner).into()];
                }
                value.all(inner)
            }
        };
        if term.beat > 0 {
            value = value.add(part("span", "ot-dl-flash").key(format!("beat{}", term.beat)).set("aria-hidden", "true"));
        }
        let note = term.note.clone();
        if self.lay != "audit" {
            value = value.all(note.clone().map(|note| text("ot-dl-note", note)));
        }
        value = value.all(self.tools(row, &shown, nothing, edited)).all(self.story(row));
        made = made.add(value);
        if self.lay == "audit" {
            made = made.all(note.map(|note| part("dd", "ot-dl-when").say(note)));
        }
        made
    }

    fn lines<N>(&self, term: &FactTerm, shown: &str) -> Vec<Kid<N>> {
        let eye = self.eye(false);
        let Some(before) = term.was.as_deref().filter(|before| *before != shown) else { return eye.draw(&FactTerm { was: None, ..term.clone() }, shown) };
        let line = |tag: &'static str, class: &str, sign: &str, text: &str| part(tag, class).add(part("span", "").set("aria-hidden", "true").say(sign)).add(part("span", "").all(soft(&eye.written(term, text))));
        let mut out: Vec<Kid<N>> = Vec::new();
        if !before.trim().is_empty() {
            out.push(line("del", "ot-dl-line", "\u{2212}", before).into());
        }
        if !shown.trim().is_empty() {
            out.push(line("ins", "ot-dl-line", "+", shown).into());
        }
        out
    }

    fn tools<N>(&self, row: &Row, shown: &str, nothing: bool, edited: bool) -> Option<Part<N>> {
        let (key, term) = row;
        let mut out: Vec<Part<N>> = Vec::new();
        if edited && !nothing {
            let href = match term.sense {
                Sense::Email => Some(format!("mailto:{shown}")),
                Sense::Link => Some(if shown.contains("://") { shown.to_string() } else { format!("https://{shown}") }),
                _ => None,
            };
            out.extend(href.map(|href| part("a", "ot-dl-tool").set("href", href).set("target", "_blank").set("rel", "noopener noreferrer").set("aria-label", format!("Open {}", term.name)).add(mark(icons::arrow_up_right()))));
        }
        if (term.has("copy") || (self.p.has("copy") && term.slot.is_none())) && !nothing {
            out.push(copier(key, &term.name, &self.plain(row), self.copied(&term.name), self.site));
        }
        if let Some(what) = &term.action {
            out.push(button("ot-dl-btn", act(Deed::Ask(key.clone(), what.clone()))).set("data-kind", "text").set("aria-label", format!("{what} {}", term.name)).say(what.clone()));
        }
        if let Some(live) = self.live {
            let spot = live.kit.spot(key);
            if self.p.has("pin") {
                let on = live.mood.pins.contains(key);
                out.push(tool(icons::bookmark(), format!("Pin {}", term.name), Deed::Pin(key.clone())).set("id", format!("{spot}-pin")).set("aria-pressed", on.to_string()));
            }
            if self.p.has("reorder") && self.find.is_empty() {
                out.push(tool(icons::arrow_up(), format!("Move {} up", term.name), Deed::Move(key.clone(), true)).set("data-touch", ""));
                out.push(tool(icons::arrow_down(), format!("Move {} down", term.name), Deed::Move(key.clone(), false)).set("data-touch", ""));
                let grip = part("button", "ot-dl-tool ot-dl-grip").set("type", "button").set("id", format!("{spot}-grip")).set("aria-label", format!("Move {}, use the arrow keys", term.name))
                    .on("pointerdown", act(Deed::Grab(key.clone()))).on("keydown", act(Deed::Shift(key.clone()))).add(mark(icons::grip_vertical()));
                out.push(grip);
            }
        }
        (!out.is_empty()).then(|| part("span", "ot-dl-tools").all(out))
    }

    fn story<N>(&self, row: &Row) -> Vec<Part<N>> {
        let Some(live) = self.live.filter(|live| live.kit.edits()) else { return Vec::new() };
        let key = &row.0;
        let spot = live.kit.spot(key);
        let mut out: Vec<Part<N>> = Vec::new();
        if let Some((_, why)) = live.mood.bad.as_ref().filter(|(bad, _)| bad == key) {
            out.push(part("p", "ot-dl-say").key("bad").set("id", format!("{spot}-say")).set("role", "alert").add(mark(icons::circle_exclamation_point())).add(text("", why.clone())));
        } else if let Some(why) = live.kit.failure(live.mood, key).filter(|_| !live.kit.saving(key)) {
            let again = button("ot-dl-btn", act(Deed::Again(key.clone()))).set("data-kind", "text").add(mark(icons::refresh_cw())).say("Try again");
            let back = button("ot-dl-btn", act(Deed::Revert(key.clone()))).set("data-kind", "text").say("Undo");
            out.push(part("p", "ot-dl-say").key("failed").set("role", "alert").add(mark(icons::circle_exclamation_point())).add(text("", why)).add(again).add(back));
        }
        out
    }

    fn state<N>(&self, live: &Live, key: &str) -> Vec<Kid<N>> {
        let mut out: Vec<Kid<N>> = Vec::new();
        if live.kit.saving(key) {
            out.push(part("span", "ot-dl-state").key("saving").set("aria-hidden", "true").add(part("span", "ot-dl-spin")).add(text("", "Saving")).into());
        } else if live.kit.failure(live.mood, key).is_none() && live.mood.fresh.as_deref() == Some(key) && live.mood.all.is_none() {
            if live.mood.undo.as_ref().is_some_and(|(undo, _)| undo == key) {
                let ring = "<svg viewBox=\"0 0 20 20\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"7.500\"/></svg>";
                out.push(button("ot-dl-btn ot-dl-undo", act(Deed::Undo(key.into()))).key("undo").set("data-kind", "text").add(Kid::Draw(ring.into())).say("Undo").into());
            } else if live.kit.p.onedit.is_some() {
                out.push(part("span", "ot-dl-state").key(format!("saved{}", live.mood.mark)).set("data-done", "").set("aria-hidden", "true").add(tick()).add(text("", "Saved")).into());
            }
        }
        out
    }

    fn choice<N>(&self, term: &FactTerm, one: &str) -> Vec<Kid<N>> {
        match term.sense {
            Sense::Status => vec![chip("status", one, None).into()],
            Sense::Tags => vec![chip("tag", one, term.color.or_else(|| Some(Color::from_text(one)))).into()],
            Sense::Swatch => vec![swatch(one).into(), text("", one).into()],
            _ => self.eye(true).draw(&FactTerm { was: None, ..term.clone() }, one),
        }
    }

    fn press<N>(&self, row: &Row, spot: &str, shown: &str) -> Part<N> {
        let term = &row.1;
        let inner = if shown.trim().is_empty() {
            vec![part("span", "ot-dl-none ot-dl-add").add(mark(icons::plus())).say(format!("Add {}", term.name.to_lowercase())).into()]
        } else {
            self.eye(true).draw(term, shown)
        };
        let told = if shown.trim().is_empty() { "empty".to_string() } else if term.sense == Sense::Secret { "hidden".into() } else { self.p.eye().written(term, shown) };
        part("button", "ot-dl-press").set("type", "button").set("id", spot).set("aria-label", format!("Edit {}: {told}", term.name)).all(inner)
    }

    fn input<N>(&self, live: &Live, row: &Row, spot: &str, value: String, tall: bool) -> Part<N> {
        let (key, term) = row;
        let bad = live.mood.bad.as_ref().is_some_and(|(bad, _)| bad == key);
        let mode = match term.sense {
            Sense::Number | Sense::Money | Sense::Percent | Sense::Meter => Some("decimal"),
            Sense::Email => Some("email"),
            Sense::Phone => Some("tel"),
            Sense::Link => Some("url"),
            _ => None,
        };
        let input = if tall { part("textarea", "ot-dl-in").set("rows", "2") } else { part("input", "ot-dl-in").set("type", "text").set("form", "").put("inputmode", mode.map(Into::into)) };
        let input = input.key(format!("{key}-in")).set("id", format!("{spot}-in")).set("aria-label", term.name.clone()).set("autocomplete", "off").set("spellcheck", "false").set("value", value)
            .when(bad, "aria-invalid", "true").put("aria-describedby", bad.then(|| format!("{spot}-say")))
            .on("input", act(Deed::Type(key.clone()))).on("keydown", act(Deed::Key(key.clone())));
        if live.mood.all.is_some() { input } else { input.on("focusout", act(Deed::Leave(key.clone()))) }
    }

    fn editor<N>(&self, live: &Live, row: &Row, shown: &str) -> Option<Vec<Kid<N>>> {
        let (key, term) = row;
        let kind = live.kit.how(live.mood, key)?;
        let spot = live.kit.spot(key);
        let form = live.mood.all.is_some();
        let open = live.mood.open.as_ref().filter(|(open, _)| open == key).map(|(_, text)| text.clone());
        let mut out: Vec<Kid<N>> = Vec::new();
        match kind {
            How::Line | How::Area | How::Day => {
                let draft = open.or_else(|| form.then(|| shown.to_string()));
                let field: Part<N> = match draft {
                    Some(draft) => self.input(live, row, &spot, draft, kind == How::Area),
                    None => {
                        let mut press = self.press(row, &spot, shown);
                        press.acts.push(("click", act(Deed::Open(key.clone()))));
                        press.key(format!("{key}-press"))
                    }
                };
                if kind == How::Day {
                    out.push(part("span", "ot-dl-hold").add(field).all(self.calendar(live, row, &spot, shown)).into());
                } else {
                    out.push(field.into());
                }
            }
            How::Switch => {
                let on = super::item::on(shown).unwrap_or(false);
                out.push(button("ot-dl-switch", act(Deed::Flip(key.clone()))).set("id", spot).set("role", "switch").set("aria-checked", on.to_string()).set("aria-label", term.name.clone()).add(part("span", "").set("aria-hidden", "true")).into());
                out.push(part("span", "ot-dl-dim").set("aria-hidden", "true").say(if on { "On" } else { "Off" }).into());
            }
            How::Stars => {
                let score = super::item::number(shown).unwrap_or(0.0);
                let most = term.most.unwrap_or(5.0).clamp(1.0, 10.0) as usize;
                let stars = (1..=most).map(|at| {
                    let name = format!("{} of {most}", at);
                    button("ot-dl-pick", act(Deed::Set(key.clone(), at.to_string()))).put("id", (at == 1).then(|| spot.clone())).set("aria-label", name).set("aria-pressed", (score == at as f64).to_string()).add(star(score - at as f64 + 1.0))
                });
                out.push(part("span", "ot-dl-stars").set("role", "group").set("aria-label", term.name.clone()).all(stars).into());
            }
            How::Choice | How::Tags => out.push(self.picker(live, row, &spot, shown, kind == How::Tags).into()),
        }
        out.extend(self.state(live, key));
        Some(out)
    }

    fn picker<N>(&self, live: &Live, row: &Row, spot: &str, shown: &str, tags: bool) -> Part<N> {
        let (key, term) = row;
        let pop = format!("{spot}-pop");
        let mut door = self.press(row, spot, shown).set("popovertarget", pop.clone()).set("aria-haspopup", "dialog").add(mark(icons::chevron_down()));
        door.acts.push(("click", act(Deed::Peek(key.clone()))));
        let offers = live.kit.offers(live.mood, live.value, key);
        let on = |one: &str| if tags { shown.split(',').any(|tag| tag.trim() == one) } else { shown == one };
        let first = offers.iter().position(|one| on(one)).unwrap_or(0);
        let seeks = tags || term.choices.len() > 7;
        let hot = live.kit.hot(live.mood, live.value, &offers, key).filter(|_| seeks);
        let (menu_role, role, chosen) = if seeks { ("listbox", "option", "aria-selected") } else { ("menu", "menuitemradio", "aria-checked") };
        let list = offers.iter().enumerate().map(|(at, one)| {
            let deed = if tags { Deed::Tag(key.clone(), one.clone()) } else { Deed::Set(key.clone(), one.clone()) };
            let item = button("ot-dl-option", act(deed)).key(one.clone()).set("id", format!("{spot}-{at}")).set("role", role).set(chosen, on(one).to_string())
                .on("keydown", act(Deed::Step(key.clone(), at))).when(at == first && !seeks, "autofocus", "").when(hot == Some(at), "data-hot", "");
            let item = if tags { item } else { item.set("popovertarget", pop.clone()).set("popovertargetaction", "hide") };
            item.add(part("span", "").all(self.choice(term, one))).add(tick())
        });
        let list = part("div", "").set("id", format!("{spot}-list")).set("role", menu_role).set("aria-label", term.name.clone()).when(tags, "aria-multiselectable", "true").all(list);
        let typed = live.mood.seek.trim();
        let fresh = live.kit.novel(live.mood, &offers, key).map(|new| {
            let at = offers.len();
            button("ot-dl-option", act(Deed::Tag(key.clone(), new))).key("\u{1f}new").set("id", format!("{spot}-{at}")).set("role", role).set(chosen, "false").when(hot == Some(at), "data-hot", "")
                .add(mark(icons::plus())).say(format!("Add \u{201c}{typed}\u{201d}"))
        });
        let empty = offers.is_empty() && fresh.is_none();
        let ask = if tags { "Search or add" } else { "Search" };
        let seek = seeks.then(|| {
            part("input", "ot-dl-seek").set("id", format!("{spot}-seek")).set("type", "text").set("form", "").set("autocomplete", "off").set("placeholder", ask).set("aria-label", format!("{ask} {}", term.name.to_lowercase())).set("value", live.mood.seek.clone()).set("autofocus", "")
                .set("role", "combobox").set("aria-expanded", (!empty).to_string()).set("aria-autocomplete", "list").put("aria-controls", (!empty).then(|| format!("{spot}-list"))).put("aria-activedescendant", hot.map(|at| format!("{spot}-{at}")))
                .on("input", act(Deed::Seek)).on("keydown", act(Deed::SeekKey(key.clone())))
        });
        let none = empty.then(|| part("p", "ot-dl-dim ot-dl-pad").say(if typed.is_empty() { "Type to add the first one" } else { "Nothing like that" }));
        let panel = part("div", cx(&["ot-dl-pop", POP_CARD, POP_MOTION, POP_SURFACE])).set("id", pop).set("popover", if live.mood.shut { "manual" } else { "auto" }).set("role", "dialog").set("aria-label", term.name.clone()).all(seek).all((!empty).then(|| list.all(fresh))).all(none);
        part("span", "ot-dl-hold").add(door).add(panel)
    }

    fn calendar<N>(&self, live: &Live, row: &Row, spot: &str, shown: &str) -> Vec<Part<N>> {
        let (key, term) = row;
        let tongue = self.p.eye().tongue;
        let now = Date::parse(shown);
        let today = self.p.today.as_deref().and_then(Date::parse);
        let base = now.or(today).unwrap_or(Date { year: 2026, month: 1, day: 1 });
        let month = live.mood.month.unwrap_or_else(|| base.month_index());
        let focus = if base.month_index() == month { base } else { Date::month_start(month) };
        let (id, pop) = (format!("{spot}-cal"), format!("{spot}-pop"));
        let top = bar(Bar { title: tongue.title(month), level: 0, back: Some(act(Deed::Month(month - 1))), next: Some(act(Deed::Month(month + 1))), far_back: None, far_next: None, up: None, years: false, unit: "month", head_class: None });
        let sheet = Sheet { id: &id, month, tongue, first: tongue.first, today, focus, weeks: false, fixed: true, outside: true, weekends: true, many: false, way: live.mood.way, day_class: None, grid_class: None };
        let days = month_sheet(
            &sheet,
            |date| Cell { on: Some(date) == now, ..Cell::default() },
            |date| vec![("click", act(Deed::Set(key.clone(), date.to_string()))), ("keydown", act(Deed::DayKey(key.clone(), date)))],
            |_, face: Part<N>| face.set("popovertarget", pop.clone()).set("popovertargetaction", "hide"),
        );
        let quick = |name: &str, to: String| button("ot-dl-btn", act(Deed::Set(key.clone(), to))).set("data-kind", "text").set("popovertarget", pop.clone()).set("popovertargetaction", "hide").say(name);
        let foot = part("div", "ot-dl-days")
            .all(today.map(|today| quick(tongue.word(Word::Today), today.to_string())))
            .all((now.is_some() && !term.has("required")).then(|| quick(tongue.word(Word::Clear), String::new())));
        let panel = part("div", cx(&["ot-dl-pop ot-dl-cal", POP_CARD, POP_MOTION, POP_SURFACE])).set("id", pop.clone()).set("popover", "auto").set("role", "dialog").set("aria-label", term.name.clone()).add(top).add(days).add(foot);
        let door = tool(icons::calendar(), format!("Choose {}", term.name.to_lowercase()), Deed::Peek(key.clone())).set("popovertarget", pop).set("aria-haspopup", "dialog");
        vec![door, panel]
    }

    fn cell<N>(&self, term: &FactTerm, text: &str) -> Vec<Kid<N>> {
        if term.sense == Sense::Text {
            if let Some(good) = super::item::on(text).filter(|_| self.lay != "invoice" && text.parse::<f64>().is_err()) {
                return verdict(good);
            }
        }
        if text.trim().is_empty() {
            return vec![part("span", "ot-dl-none").set("aria-hidden", "true").say("\u{2014}").into(), super::value::text("sr-only", "None").into()];
        }
        self.eye(false).draw(&FactTerm { was: None, ..term.clone() }, text)
    }

    fn table<N>(&self, rows: &[&Row]) -> Part<N> {
        let p = self.p;
        let body: Vec<&Row> = rows.iter().filter(|row| !row.1.has("total")).copied().collect();
        let names: Vec<String> = p.columns.iter().flat_map(|all| all.iter().cloned()).collect();
        let across = body.iter().map(|row| row.1.cells.len()).max().unwrap_or(0).max(names.len()).max(1);
        let pick = p.pick.as_ref().and_then(|pick| names.iter().position(|name| name == pick));
        let sided = |made: Part<N>, at: usize| made.when(pick == Some(at), "data-pick", "");
        let mut table = part("table", "ot-dl-table").put("aria-label", p.title.clone().or_else(|| p.label.clone()));
        if !names.is_empty() {
            let corner = part("td", "");
            table = table.add(part("thead", "").add(part("tr", "").add(corner).all(names.iter().enumerate().map(|(at, name)| sided(part("th", "").set("scope", "col").say(name.clone()), at)))));
        }
        for (name, list) in self.sections(&body) {
            let mut group = part("tbody", "");
            if let Some(name) = name {
                group = group.add(part("tr", "ot-dl-head").add(part("th", "").set("scope", "rowgroup").set("colspan", (across + 1).to_string()).say(name)));
            }
            for (key, term) in list {
                let first = term.cells.first().cloned().unwrap_or_default();
                let differs = p.has("differences") && (0..across).any(|at| term.cells.get(at).map_or("", String::as_str).trim() != first.trim());
                let label: Part<N> = self.label(term, key);
                let head = part("th", "").set("scope", "row").add(part("span", "ot-dl-k").all(label.kids)).all(differs.then(|| text("sr-only", "differs")));
                let cells = (0..across).map(|at| {
                    let text = term.cells.get(at).map_or("", String::as_str);
                    let other = differs && text.trim() != first.trim();
                    let cell = part("td", "").put("data-name", names.get(at).cloned()).when(other, "data-other", "").add(part("span", crate::tw("ot-dl-v", p.value_class.as_deref())).all(self.cell(term, text)));
                    sided(cell, at)
                });
                group = group.add(part("tr", crate::tw("ot-dl-line-row", p.row_class.as_deref())).key(key.clone()).when(differs, "data-differs", "").add(head).all(cells));
            }
            table = table.add(group);
        }
        table
    }

    fn sums<N>(&self, rows: &[&Row], extra: &mut Extra<N>) -> Option<Part<N>> {
        let totals: Vec<&Row> = rows.iter().filter(|row| row.1.has("total")).copied().collect();
        (!totals.is_empty()).then(|| part("dl", "ot-dl-list ot-dl-sums").all(totals.into_iter().map(|row| self.row(row, false, extra))))
    }
}
