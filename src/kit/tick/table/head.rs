use super::column::TableColumn;
use super::live::{Deed, Drag};
use super::view::Stage;
use super::{act, button, icon, text};
use crate::kit::cx;
use crate::kit::tick::{part, Kid, Part};
use crate::{icons, Visual};

const HEADING: &str = "ot-tb-heading border-b border-stone-900/10 bg-stone-50 px-4 text-left text-xs font-semibold text-stone-500 dark:border-white/10 dark:bg-stone-900 dark:text-stone-400";

fn title_of(own: &TableColumn, at: usize) -> Vec<Kid<()>> {
    if own.title.trim().is_empty() {
        vec![text("sr-only", format!("Column {}", at + 1)).into()]
    } else {
        vec![Kid::Text(own.title.clone())]
    }
}

fn plain<N>(kids: Vec<Kid<()>>) -> Vec<Kid<N>> {
    kids.into_iter()
        .filter_map(|kid| match kid {
            Kid::Text(words) => Some(Kid::Text(words)),
            Kid::Draw(svg) => Some(Kid::Draw(svg)),
            Kid::Part(kid) => Some(Kid::Part(Part { tag: kid.tag, attrs: kid.attrs, acts: kid.acts, kids: plain(kid.kids), key: kid.key, main: kid.main })),
            Kid::Own(()) => None,
        })
        .collect()
}

impl Stage<'_> {
    pub fn heads<N>(&self) -> Vec<Part<N>> {
        let mut rows = Vec::new();
        if self.headed {
            rows.push(self.headings());
        }
        let leads = self.leads.iter().map(|lead| self.lead_head(lead));
        let own: Vec<Part<N>> = self.shown.iter().map(|at| self.head(*at)).collect();
        let last = self.has_menu().then(|| part("th", cx(&[&self.head_class_of(None), "ot-tb-lead"])).set("scope", "col").set("data-lead", "menu").put("data-pin", self.menu_pin()).put("role", self.role("columnheader")).add(text("sr-only", "Actions")));
        let mut row = part("tr", "").put("role", self.role("row")).all(leads).all(own).all(last);
        if self.counts() {
            row = row.set("aria-rowindex", rows.len().saturating_add(1).to_string());
        }
        rows.push(row);
        rows
    }

    fn head_class_of(&self, column: Option<usize>) -> String {
        let align = column.map_or(super::Align::Start, |at| self.kit.column(at).aligned());
        self.kit.p.head_classes(align)
    }

    fn headings<N>(&self) -> Part<N> {
        let mut spans: Vec<(Option<String>, usize, Option<usize>)> = Vec::new();
        for at in &self.shown {
            let heading = self.kit.column(*at).heading.clone();
            let pinned = self.kit.pinned(self.mood, *at).map(|_| *at);
            match spans.last_mut().filter(|(known, _, held)| *known == heading && held.is_none() && pinned.is_none()) {
                Some((_, count, _)) => *count += 1,
                None => spans.push((heading, 1, pinned)),
            }
        }
        let blank = |count: usize, pin: Option<String>| part("td", HEADING).put("role", self.role("cell")).when(self.stays(), "data-stays", "").set("colspan", count.to_string()).put("data-pin", pin);
        let lead = (!self.leads.is_empty()).then(|| blank(self.leads.len(), self.lead_pin()));
        let menu = self.has_menu().then(|| blank(1, self.menu_pin()));
        let cells = spans.into_iter().map(|(heading, count, pinned)| {
            let cell = match heading {
                Some(heading) => part("th", HEADING).set("scope", "colgroup").put("role", self.role("columnheader")).set("data-named", "").say(heading),
                None => part("td", HEADING).put("role", self.role("cell")),
            };
            let cell = cell.when(self.stays(), "data-stays", "").set("colspan", count.to_string());
            match pinned {
                Some(at) => self.placed(cell, at),
                None => cell,
            }
        });
        let row = part("tr", "ot-tb-heads").put("role", self.role("row")).all(lead).all(cells).all(menu);
        if self.counts() { row.set("aria-rowindex", "1") } else { row }
    }

    fn lead_head<N>(&self, lead: &'static str) -> Part<N> {
        let cell = part("th", cx(&[&self.head_class_of(None), "ot-tb-lead"])).set("scope", "col").set("data-lead", lead).put("data-pin", self.lead_pin()).put("role", self.role("columnheader"));
        match lead {
            "pick" if self.kit.p.has("single") => cell.add(text("sr-only", "Pick")),
            "pick" => {
                let here: Vec<&String> = self.seen.shown().map(|at| &self.seen.ids[at]).collect();
                let some = here.iter().filter(|id| self.on(id)).count();
                let all = some > 0 && some == here.len();
                let input = part("input", "ot-tb-box")
                    .set("type", "checkbox")
                    .set("form", "")
                    .set("aria-label", "Pick every row here")
                    .when(all, "checked", "")
                    .when(some > 0 && !all, "aria-checked", "mixed")
                    .when(here.is_empty(), "disabled", "")
                    .on("click", act(Deed::Whole));
                cell.add(input)
            }
            "rank" => cell.say("#"),
            "more" => cell.add(text("sr-only", "Details")),
            _ => cell.add(text("sr-only", "Order")),
        }
    }

    fn head<N>(&self, at: usize) -> Part<N> {
        let p = &self.kit.p;
        let own = self.kit.column(at);
        let mut class = self.head_class_of(Some(at));
        if let Some(more) = own.class.as_deref() {
            class = crate::tw(&class, Some(more));
        }
        let cell = part("th", class).set("scope", "col").put("role", self.role("columnheader"));
        let cell = self.placed(cell, at);
        let mark = own.icon.clone().map(|mark| icon("", mark));
        let tip = own.tip.clone().map(|tip| part("span", "ot-tb-tip").set("title", tip.clone()).add(icon("", icons::info())).add(text("sr-only", tip)));
        let sorted = self.hand && p.has("sortable") && !own.still;
        let (menu, moves, sizes) = (self.hand && p.has("columns"), self.hand && p.has("movable"), self.hand && p.has("resize"));
        if !sorted && !menu && !moves && !sizes {
            let title = plain(title_of(&own, at));
            return if mark.is_none() && tip.is_none() { cell.all(title) } else { cell.add(part("span", "ot-tb-top").all(mark).add(part("span", "").all(title)).all(tip)) };
        }
        let sorts = self.kit.sorts(self.mood);
        let place = sorts.iter().position(|(column, _)| *column == at);
        let way = place.map(|place| sorts[place].1);
        let mut cell = cell.key(format!("head {at}"));
        if sorted {
            cell = cell.set("aria-sort", match way {
                Some(true) => "ascending",
                Some(false) => "descending",
                None => "none",
            });
        }
        let name: Part<N> = if sorted {
            let arrow: Visual = if way.is_some() { icons::arrow_up().into() } else { icons::chevrons_up_down().into() };
            let count = place.filter(|_| sorts.len() > 1).map(|place| text("ot-tb-turn", (place + 1).to_string()));
            button("ot-tb-sort", Deed::Sort(at)).all(mark).all(plain(title_of(&own, at))).add(icon("ot-tb-way", arrow)).all(count)
        } else {
            part("span", "ot-tb-title").all(mark).all(plain(title_of(&own, at)))
        };
        let mut top = part("span", "ot-tb-top");
        if moves {
            top = top.add(part("span", "ot-tb-carry").set("aria-hidden", "true").set("title", "Drag to move").on("pointerdown", act(Deed::Carry(at))).add(icon("", icons::grip_vertical())));
            cell = cell.on("pointerover", act(Deed::Over(at)));
            if let Some(Drag::Column { from, over }) = &self.mood.drag {
                let seat = |column: usize| self.shown.iter().position(|one| *one == column);
                let side = if seat(*from) < seat(at) { "after" } else { "before" };
                cell = cell.when(*from == at, "data-held", "").when(*over == Some(at) && *from != at, "data-over", side);
            }
        }
        top = top.add(name).all(tip);
        if menu {
            let now = self.mood.head == Some(at);
            let more = button("ot-tb-tiny ot-tb-dots", Deed::Head(at))
                .set("aria-label", format!("{} column", if own.title.trim().is_empty() { format!("Column {}", at + 1) } else { own.title.clone() }))
                .set("aria-haspopup", "dialog")
                .set("popovertarget", format!("{}-head", self.kit.id))
                .set("popovertargetaction", if now { "toggle" } else { "show" })
                .when(now, "data-now", "")
                .when(self.sifted(at), "data-on", "")
                .add(icon("", icons::ellipsis()));
            top = top.add(more);
        }
        cell = cell.add(top);
        if sizes {
            let held = matches!(&self.mood.drag, Some(Drag::Size { column, .. }) if *column == at);
            cell = cell.add(part("span", "ot-tb-size").set("aria-hidden", "true").when(held, "data-held", "").on("pointerdown", act(Deed::Grip(at))));
        }
        cell
    }
}
