use super::item::PageItem;
use super::sums::{self, Slot};
use super::words::{backward, number, Word};
use super::{pager_css, Act, Deed, Kit, Mind, Part};
use crate::kit::many_css::hue;
use crate::kit::tick::{part, sign, Kid, OUTER};
use crate::{icons, Variant, Visual};

const MOST_SEGMENTS: usize = 12;
const MOST_DOTS: usize = 9;
const MOST_ROWS: usize = 100;
const MOST_NAMED: usize = 40;

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Numbers,
    Simple,
    Dots,
    Progress,
    Compact,
    Cards,
    Scrub,
    More,
    Cursor,
}

struct Stage<'a> {
    kit: &'a Kit,
    mind: &'a Mind,
    now: usize,
    pages: usize,
    size: usize,
    form: Form,
}

struct Choice {
    text: String,
    on: bool,
    href: Option<String>,
    deed: Option<Deed>,
}

fn act(deed: Deed) -> Act {
    Act::Pager(deed)
}

fn icon<N>(class: &str, icon: icons::Icon) -> Part<N> {
    sign(class, Visual::from(icon))
}

fn fill(text: &str, pairs: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match pairs.iter().find(|(name, _)| rest.starts_with(name)) {
            Some((name, value)) => {
                out.push_str(value);
                rest = &rest[name.len()..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

impl Kit {
    fn form(&self) -> Form {
        let known = [
            ("cards", Form::Cards),
            ("infinite", Form::More),
            ("more", Form::More),
            ("cursor", Form::Cursor),
            ("compact", Form::Compact),
            ("dots", Form::Dots),
            ("progress", Form::Progress),
            ("scrub", if self.linked { Form::Progress } else { Form::Scrub }),
            ("simple", Form::Simple),
        ];
        known.into_iter().find(|(word, _)| self.has(word)).map_or(Form::Numbers, |(_, form)| form)
    }

    pub fn paint<N>(&self, mind: &Mind, value: usize, kids: Vec<N>) -> Part<N> {
        let pages = self.pages(&mind.pager);
        let form = self.form();
        let now = if self.has("cursor") { value.max(1) } else { value.clamp(1, pages) };
        Stage { kit: self, mind, now, pages, size: self.size(&mind.pager), form }.root(kids)
    }
}

impl Stage<'_> {
    fn count(&self, count: usize) -> String {
        number(self.kit.lang(), count as u64)
    }

    fn told(&self, which: Word, page: usize) -> String {
        fill(self.kit.word(which), &[("{n}", self.count(page)), ("{m}", self.count(self.pages))])
    }

    fn item(&self, page: usize) -> Option<&PageItem> {
        self.kit.p.items.as_ref().and_then(|items| items.0.get(page.checked_sub(1)?))
    }

    fn name(&self, page: usize) -> String {
        self.item(page).map_or_else(|| self.told(Word::Page, page), |item| item.title.clone())
    }

    fn beside(&self, ahead: bool) -> Option<usize> {
        self.kit.beyond(self.now, self.pages, ahead).filter(|_| !self.kit.still())
    }

    fn child(&self, name: &str) -> Option<String> {
        (!self.kit.id.is_empty()).then(|| format!("{}-{name}", self.kit.id))
    }

    fn cell<N>(&self, class: &str, to: Option<usize>, deed: fn(usize) -> Deed) -> Part<N> {
        let to = to.filter(|_| !self.kit.still());
        if self.kit.linked {
            let href = to.and_then(|to| self.kit.address(to, &self.mind.pager));
            let stopped = href.is_none();
            return part("a", class).put("href", href).when(stopped, "role", "link").when(stopped, "aria-disabled", "true").when(stopped, "tabindex", "-1");
        }
        let cell = part("button", class).set("type", "button");
        match to {
            Some(to) => cell.on("click", act(deed(to))),
            None => cell.set("aria-disabled", "true"),
        }
    }

    fn class(&self, more: &str) -> String {
        crate::tw(&format!("ot-pn-i {more}"), self.kit.p.item_class.as_deref())
    }

    fn arrow<N>(&self, ahead: bool, text: bool) -> Part<N> {
        let to = self.beside(ahead);
        let (own, which, spoken) = if ahead { (&self.kit.p.next, Word::Next, Word::NextPage) } else { (&self.kit.p.prev, Word::Previous, Word::PreviousPage) };
        let text = text || self.kit.has("named") || own.is_some();
        let shown = own.clone().unwrap_or_else(|| self.kit.word(which).into());
        let label = own.clone().unwrap_or_else(|| self.kit.word(spoken).into());
        let mark = if ahead { icon("ot-pn-icon ot-pn-flip ot-pn-ahead", icons::chevron_right()) } else { icon("ot-pn-icon ot-pn-flip ot-pn-behind", icons::chevron_left()) };
        let words = text.then(|| part("span", "ot-pn-say ot-pn-wide").say(shown));
        let cell = self.cell(&self.class("ot-pn-arrow"), to, Deed::Go).set("aria-label", label).put("rel", self.rel(ahead)).set("data-on", "false");
        if ahead {
            cell.all(words).add(mark)
        } else {
            cell.add(mark).all(words)
        }
    }

    fn rel(&self, ahead: bool) -> Option<String> {
        self.kit.linked.then(|| if ahead { "next" } else { "prev" }.into())
    }

    fn edge<N>(&self, ahead: bool) -> Part<N> {
        let (from, spoken, mark) = if ahead { (self.pages.saturating_add(1), Word::Last, icons::chevrons_right()) } else { (0, Word::First, icons::chevrons_left()) };
        let to = self.kit.beyond(from, self.pages, !ahead).filter(|to| *to != self.now);
        self.cell(&self.class("ot-pn-arrow"), to, Deed::Go).set("aria-label", self.kit.word(spoken)).set("data-on", "false").add(icon("ot-pn-icon ot-pn-flip", mark))
    }

    fn page<N>(&self, page: usize) -> Part<N> {
        let on = page == self.now;
        let item = self.item(page);
        let to = Some(page).filter(|page| !self.kit.shut(*page));
        let marked = self.kit.p.marks.as_ref().is_some_and(|marks| marks.0.contains(&(page as f64)));
        let text = item.map_or_else(|| page.to_string(), |item| item.title.clone());
        self.cell(&self.class(""), to, Deed::Pick)
            .put("id", self.child(&format!("p{page}")))
            .put("aria-label", item.is_none().then(|| self.told(Word::Page, page)))
            .when(on, "aria-current", "page")
            .put("rel", self.kit.linked.then(|| self.near(page)).flatten())
            .set("data-on", on.to_string())
            .all(item.and_then(|item| item.icon.clone()).map(|mark| sign("ot-pn-icon", mark)))
            .add(part("span", "ot-pn-t").key(format!("t{page}")).say(text))
            .all(item.and_then(|item| item.badge.clone()).map(|badge| part("span", "ot-pn-badge").say(badge)))
            .all(marked.then(|| part("i", "ot-pn-mark").set("aria-hidden", "true")))
    }

    fn near(&self, page: usize) -> Option<String> {
        let (before, after) = (self.beside(false), self.beside(true));
        if after == Some(page) {
            Some("next".into())
        } else if before == Some(page) {
            Some("prev".into())
        } else {
            None
        }
    }

    fn numbers<N>(&self) -> Part<N> {
        let named = self.kit.p.items.is_some();
        let few = if named && self.pages <= MOST_NAMED { MOST_NAMED } else { 1 };
        let read = |given, usual| sums::whole(given).map_or(usual, sums::narrow);
        let slots = sums::slots(self.now, self.pages, read(self.kit.p.siblings, few), read(self.kit.p.ends, 1));
        let leap = self.kit.has("leap");
        part("ul", "ot-pn-nums").set("role", "list").all(slots.into_iter().map(|slot| {
            part("li", "").add(match slot {
                Slot::Page(page) => self.page(page),
                Slot::Gap(to) if leap => {
                    let mark = if to > self.now { icons::chevrons_right() } else { icons::chevrons_left() };
                    let to = Some(to).filter(|to| !self.kit.shut(*to));
                    let label = to.map_or_else(String::new, |to| self.told(Word::Skip, to));
                    self.cell(&self.class("ot-pn-leap"), to, Deed::Go)
                        .set("aria-label", if label.is_empty() { "…".into() } else { label })
                        .set("data-on", "false")
                        .add(part("span", "ot-pn-dash").set("aria-hidden", "true").say("…"))
                        .add(icon("ot-pn-icon ot-pn-flip", mark))
                }
                Slot::Gap(_) => part("span", "ot-pn-gap").set("aria-hidden", "true").say("…"),
            })
        }))
    }

    fn place<N>(&self, small: bool) -> Part<N> {
        let text = self.kit.word(Word::Of);
        let (before, after) = text.split_once("{n}").unwrap_or(("", text));
        let swap = |text: &str| fill(text, &[("{m}", self.count(self.pages))]);
        part("span", "ot-pn-where").when(small, "data-small", "").set("aria-live", "polite").say(swap(before)).add(part("b", "").say(self.count(self.now))).say(swap(after))
    }

    fn dots<N>(&self) -> Part<N> {
        let run = sums::run(self.now, self.pages, MOST_DOTS);
        let (first, last) = (*run.start(), *run.end());
        part("ul", "ot-pn-dots").set("role", "list").all(run.map(|page| {
            let far = (page == first && first > 1) || (page == last && last < self.pages);
            let on = page == self.now;
            let dot = self
                .cell("ot-pn-d", Some(page).filter(|page| !self.kit.shut(*page)), Deed::Pick)
                .put("id", self.child(&format!("p{page}")))
                .set("aria-label", self.name(page))
                .when(on, "aria-current", "page")
                .when(far && !on, "data-far", "");
            part("li", "").key(format!("d{page}")).add(dot)
        }))
    }

    fn bar<N>(&self) -> Part<N> {
        let total = self.pages.max(self.now);
        part("div", "ot-pn-bar")
            .set("role", "progressbar")
            .set("aria-label", self.label())
            .set("aria-valuemin", "0")
            .set("aria-valuemax", total.to_string())
            .set("aria-valuenow", self.now.to_string())
            .set("aria-valuetext", self.told(Word::Of, self.now))
            .add(part("i", ""))
    }

    fn progress<N>(&self) -> Part<N> {
        if self.pages > MOST_SEGMENTS {
            return self.bar();
        }
        part("ul", "ot-pn-segs").set("role", "list").all((1..=self.pages).map(|page| {
            let segment = self
                .cell("ot-pn-s", Some(page).filter(|page| !self.kit.shut(*page)), Deed::Pick)
                .put("id", self.child(&format!("p{page}")))
                .set("aria-label", self.name(page))
                .when(page == self.now, "aria-current", "page")
                .when(page <= self.now, "data-done", "");
            part("li", "").add(segment)
        }))
    }

    fn menu<N>(&self, list: &str, name: &str, text: String, choices: Vec<Choice>) -> Part<N> {
        let panel = self.child(list).unwrap_or_default();
        let count = choices.len();
        let rows = choices.into_iter().enumerate().map(|(at, choice)| {
            let row = match (choice.href, choice.deed) {
                (Some(href), _) => part("a", "ot-pn-o").set("href", href),
                (None, Some(deed)) => part("button", "ot-pn-o").set("type", "button").set("popovertarget", panel.clone()).set("popovertargetaction", "hide").on("click", act(deed)),
                (None, None) => part("button", "ot-pn-o").set("type", "button").set("aria-disabled", "true"),
            };
            row.put("id", self.child(&format!("{list}-{at}")))
                .set("data-on", choice.on.to_string())
                .when(choice.on, "aria-current", "true")
                .on("keydown", act(Deed::Walk(list.into(), at, count)))
                .add(part("span", "").say(choice.text))
                .all(choice.on.then(|| icon("ot-pn-icon", icons::check())))
        });
        let opener = part("button", self.class("ot-pn-open"))
            .set("type", "button")
            .set("popovertarget", panel.clone())
            .set("aria-haspopup", "dialog")
            .when(self.kit.still(), "disabled", "")
            .set("data-on", "false")
            .add(part("span", "").say(text))
            .add(icon("ot-pn-icon", icons::chevron_down()));
        part("span", "ot-pn-hold").key(list).add(opener).add(part("div", "ot-pn-pop").set("id", panel.clone()).set("popover", "auto").set("role", "dialog").set("aria-label", name).all(rows))
    }

    fn choose<N>(&self, text: String) -> Part<N> {
        let choices = sums::run(self.now, self.pages, MOST_ROWS).map(|page| {
            let open = !self.kit.shut(page);
            Choice {
                text: self.name(page),
                on: page == self.now,
                href: (open && self.kit.linked).then(|| self.kit.address(page, &self.mind.pager)).flatten(),
                deed: (open && !self.kit.linked).then_some(Deed::Go(page)),
            }
        });
        self.menu("pages", self.kit.word(Word::Goto), text, choices.collect())
    }

    fn sizes<N>(&self) -> Option<Part<N>> {
        let sizes = self.kit.p.listed();
        (!sizes.is_empty()).then(|| {
            let say = |size: usize| fill(self.kit.word(Word::PerPage), &[("{n}", self.count(size))]);
            let choices = sizes.into_iter().map(|size| {
                let to = sums::moved(self.now, self.size, size).to_string();
                Choice {
                    text: say(size),
                    on: size == self.size,
                    href: self.kit.linked.then(|| sums::address(self.kit.p.pattern(), &to, Some(size))).flatten(),
                    deed: (!self.kit.linked).then_some(Deed::Size(size)),
                }
            });
            self.menu("sizes", &say(self.size), say(self.size), choices.collect())
        })
    }

    fn jump<N>(&self) -> Option<Part<N>> {
        if !self.kit.has("jump") || self.form == Form::Cursor {
            return None;
        }
        let text = self.kit.word(Word::Goto);
        let form = self.kit.linked.then(|| sums::form(self.kit.p.pattern(), self.kit.sized(&self.mind.pager)));
        if matches!(form, Some(None)) || (self.kit.linked && self.kit.p.items.is_some()) {
            return (self.form != Form::Compact).then(|| self.choose(text.into()));
        }
        let id = self.child("to");
        let label = part("label", "").put("for", id.clone()).say(text);
        let input = part("input", "ot-pn-in")
            .put("id", id)
            .set("type", "text")
            .set("inputmode", "numeric")
            .set("autocomplete", "off")
            .set("maxlength", "20")
            .set("placeholder", self.now.to_string())
            .when(self.kit.still(), "disabled", "");
        let mood = &self.mind.pager;
        let go = |kind: &str| part("button", "ot-pn-go").key("go").set("type", kind).say(self.kit.word(Word::Go));
        if let Some(Some(form)) = form {
            let hidden = form.fields.into_iter().map(|(name, value)| part("input", "").set("type", "hidden").set("name", name).set("value", value));
            let field = part("span", "ot-pn-box").add(input.set("name", form.name).set("pattern", "[0-9]*").set("required", "")).add(go("submit"));
            return Some(part("form", "ot-pn-jump").key("jump").set("method", "get").put("action", Some(form.action).filter(|action| !action.is_empty())).all(hidden).add(label).add(field));
        }
        let shake = if mood.wrong % 2 == 1 { "odd" } else { "even" };
        let note = self.child("note").filter(|_| mood.bad);
        let input = input
            .set("form", "")
            .set("value", mood.typed.clone())
            .when(mood.bad, "aria-invalid", "true")
            .put("aria-describedby", note)
            .on("input", act(Deed::Type))
            .on("keydown", act(Deed::TypeKey));
        let press = (!mood.typed.trim().is_empty()).then(|| go("button").on("click", act(Deed::Jump)));
        Some(part("span", "ot-pn-jump").key("jump").add(label).add(part("span", "ot-pn-box").when(mood.bad, "data-bad", shake).add(input).all(press)))
    }

    fn back<N>(&self) -> Option<Part<N>> {
        let from = self.mind.pager.from.filter(|_| self.kit.has("back"))?;
        Some(part("button", "ot-pn-i ot-pn-back").key("back").set("type", "button").on("click", act(Deed::Back)).add(icon("ot-pn-icon", icons::corner_up_left())).add(part("span", "").say(self.told(Word::Back, from))))
    }

    fn summary(&self) -> Option<String> {
        let own = self.kit.p.summary.as_deref();
        if own.is_none() && !self.kit.has("range") {
            return None;
        }
        let total = sums::whole(self.kit.p.total).unwrap_or_else(|| (self.pages as u64).saturating_mul(self.size as u64));
        let (mut first, last) = sums::rows(self.now, self.size, total);
        if self.form == Form::More && total > 0 {
            first = 1;
        }
        let say = |value: u64| number(self.kit.lang(), value);
        if let Some(own) = own {
            let page = self.count(self.now);
            return Some(fill(own, &[("{from}", say(first)), ("{to}", say(last)), ("{total}", say(total)), ("{page}", page), ("{pages}", self.count(self.pages))]));
        }
        if total == 0 {
            return Some(self.kit.word(Word::Nothing).into());
        }
        let text = fill(self.kit.word(Word::Showing), &[("{a}", say(first)), ("{b}", say(last)), ("{t}", say(total))]);
        Some(self.kit.p.what.as_ref().map_or(text.clone(), |what| format!("{text} {what}")))
    }

    fn scrub<N>(&self) -> Part<N> {
        let at = self.mind.pager.drag.unwrap_or(self.now).clamp(1, self.pages);
        let name = self.name(at);
        let range = part("input", "ot-pn-range")
            .set("type", "range")
            .set("form", "")
            .set("min", "1")
            .set("max", self.pages.to_string())
            .set("step", "1")
            .set("value", at.to_string())
            .set("aria-label", self.kit.word(Word::Goto))
            .set("aria-valuetext", name.clone())
            .when(self.kit.still() || self.pages < 2, "disabled", "")
            .on("input", act(Deed::Drag))
            .on("change", act(Deed::Drop));
        part("div", "ot-pn-scrub").add(part("span", "ot-pn-rail").set("aria-hidden", "true")).add(range).add(part("span", "ot-pn-bubble").set("aria-hidden", "true").say(name))
    }

    fn card<N>(&self, ahead: bool) -> Part<N> {
        let Some(to) = self.beside(ahead) else {
            return part("span", "ot-pn-none").set("aria-hidden", "true");
        };
        let (own, which) = if ahead { (&self.kit.p.next, Word::Next) } else { (&self.kit.p.prev, Word::Previous) };
        let mark = if ahead { icons::arrow_right() } else { icons::arrow_left() };
        let side = if ahead { "ot-pn-icon ot-pn-flip ot-pn-ahead" } else { "ot-pn-icon ot-pn-flip ot-pn-behind" };
        self.cell(&crate::tw("ot-pn-card", self.kit.p.item_class.as_deref()), Some(to), Deed::Go)
            .put("rel", self.rel(ahead))
            .when(ahead, "data-end", "")
            .add(icon(side, mark))
            .add(part("span", "ot-pn-kind").say(own.clone().unwrap_or_else(|| self.kit.word(which).into())))
            .add(part("span", "ot-pn-name").say(self.name(to)))
            .all(self.item(to).and_then(|item| item.text.clone()).map(|text| part("span", "ot-pn-about").say(text)))
    }

    fn turn<N>(&self, ahead: bool) -> Part<N> {
        let p = &self.kit.p;
        let (own, which, token) = if ahead { (&p.next, Word::Older, &p.after) } else { (&p.prev, Word::Newer, &p.before) };
        let token = token.clone().filter(|token| !token.is_empty() && !self.kit.still());
        let mark = if ahead { icon("ot-pn-icon ot-pn-flip ot-pn-ahead", icons::chevron_right()) } else { icon("ot-pn-icon ot-pn-flip ot-pn-behind", icons::chevron_left()) };
        let words = part("span", "ot-pn-say").say(own.clone().unwrap_or_else(|| self.kit.word(which).into()));
        let class = self.class("ot-pn-arrow");
        let cell = if self.kit.linked {
            let href = token.and_then(|token| sums::address(p.pattern(), &sums::encode(&token), self.kit.sized(&self.mind.pager)));
            let stopped = href.is_none();
            part("a", class).put("href", href).when(stopped, "role", "link").when(stopped, "aria-disabled", "true").when(stopped, "tabindex", "-1").put("rel", self.rel(ahead))
        } else {
            let cell = part("button", class).set("type", "button");
            match token {
                Some(token) => cell.on("click", act(Deed::Turn(token))),
                None => cell.set("aria-disabled", "true"),
            }
        };
        let cell = cell.set("data-on", "false");
        if ahead {
            cell.add(words).add(mark)
        } else {
            cell.add(mark).add(words)
        }
    }

    fn more<N>(&self) -> Part<N> {
        let kit = self.kit;
        let mood = &self.mind.pager;
        let mut all = part("div", "ot-pn-more").all(self.summary().map(|text| part("span", "ot-pn-sum").set("role", "status").say(text)));
        if !kit.has("cursor") {
            all = all.add(self.bar());
        }
        if let Some(why) = &kit.p.failed {
            let again = part("button", self.class("ot-pn-big")).key("again").set("type", "button").on("click", act(Deed::Retry)).add(icon("ot-pn-icon", icons::rotate_cw())).add(part("span", "").say(kit.word(Word::Again)));
            return all.add(part("p", "ot-pn-note").key("why").set("role", "alert").say(why.clone())).add(again);
        }
        if kit.ended(self.now, self.pages) && !kit.loading() {
            return all.add(part("span", "ot-pn-end").key("end").set("role", "status").add(icon("ot-pn-icon", icons::circle_check())).add(part("span", "").say(kit.word(Word::End))));
        }
        let busy = kit.loading();
        let text = if busy { kit.word(Word::Wait).to_string() } else { kit.p.next.clone().unwrap_or_else(|| kit.word(Word::Load).into()) };
        let class = self.class("ot-pn-big");
        let press = if kit.linked {
            let token = kit.p.after.as_deref().filter(|_| kit.has("cursor")).map(|token| sums::address(kit.p.pattern(), &sums::encode(token), kit.sized(mood)));
            let href = token.unwrap_or_else(|| kit.address(self.now.saturating_add(1), mood)).filter(|_| !busy && !kit.still());
            let stopped = href.is_none();
            part("a", class).put("href", href).when(stopped, "role", "link").when(stopped, "aria-disabled", "true").when(stopped, "tabindex", "-1").set("rel", "next")
        } else if busy || kit.still() {
            part("button", class).set("type", "button").set("aria-disabled", "true")
        } else {
            part("button", class).set("type", "button").on("click", act(Deed::More))
        };
        all = all.add(press.key("press").all(busy.then(|| part("span", "ot-pn-spin").set("aria-hidden", "true"))).add(part("span", "").say(text)));
        let watch = kit.has("infinite") && kit.p.awake == Some(true) && !busy && !kit.still() && !kit.linked && mood.autos < kit.autos();
        all.all(watch.then(|| part("i", "ot-pn-eye ot-pn-near").key(format!("near {}", self.now)).set("aria-hidden", "true").on("animationstart", act(Deed::Near))))
    }

    fn label(&self) -> String {
        self.kit.p.label.clone().unwrap_or_else(|| self.kit.word(Word::Pages).into())
    }

    fn body<N>(&self) -> Part<N> {
        let row = part("div", "ot-pn-row");
        match self.form {
            Form::More => return self.more(),
            Form::Cards => return part("div", "ot-pn-cards").add(self.card(false)).add(self.card(true)),
            Form::Cursor => return row.add(self.turn(false)).add(self.turn(true)),
            _ => {}
        }
        let wordy = self.form == Form::Simple;
        let edges = self.kit.has("edges");
        let row = row.all(edges.then(|| self.edge(false))).add(self.arrow(false, wordy));
        let row = match self.form {
            Form::Simple => row.add(self.place(false)),
            Form::Dots => row.add(self.dots()),
            Form::Progress => row.add(self.progress()).add(self.place(false)),
            Form::Compact => row.add(self.choose(self.told(Word::Of, self.now))),
            Form::Scrub => row.add(self.scrub()).add(self.place(false)),
            _ => row.add(self.numbers()).add(self.place(true)),
        };
        let glide = self.form == Form::Numbers && self.kit.p.item_class.is_none();
        row.add(self.arrow(true, wordy)).all(edges.then(|| self.edge(true))).all(glide.then(|| part("span", "ot-pn-glide").set("aria-hidden", "true")))
    }

    fn hue(&self) -> &'static str {
        self.kit.p.look.color.map_or("ink", hue)
    }

    fn style<N>(&self, skins: &[&str]) -> Part<N> {
        let kit = self.kit;
        let mut parts = match self.form {
            Form::Numbers => vec!["nums", "glide"],
            Form::Simple => vec!["nums"],
            Form::Dots => vec!["dots"],
            Form::Progress => vec!["progress"],
            Form::Compact => vec!["pop"],
            Form::Cards => vec!["cards"],
            Form::Scrub => vec!["scrub"],
            Form::More => vec!["progress", "more"],
            Form::Cursor => Vec::new(),
        };
        let wants = [("jump", kit.has("jump")), ("pop", kit.has("jump") || !kit.p.listed().is_empty()), ("back", kit.has("back")), ("sticky", kit.has("sticky")), ("eyes", kit.p.awake.is_some())];
        parts.extend(wants.into_iter().filter(|(_, on)| *on).map(|(name, _)| name));
        let more = if kit.uid.is_empty() {
            String::new()
        } else {
            let at = self.mind.pager.drag.unwrap_or(self.now).clamp(1, self.pages.max(self.now));
            let part = if self.form == Form::Scrub { (at - 1) as f64 / (self.pages - 1).max(1) as f64 } else { self.now as f64 / self.pages.max(self.now) as f64 };
            format!(".ot-pn-{}{{--pn-at:{:.3}%;--pn-part:{part:.5}}}", kit.uid, part * 100.0)
        };
        part("style", "").add(Kid::Text(pager_css::sheet(self.hue(), skins, &parts, &more)))
    }

    fn eyes<N>(&self) -> Vec<Part<N>> {
        if self.kit.p.awake != Some(true) || !(self.kit.has("keys") || self.kit.p.hotkey.is_some()) {
            return Vec::new();
        }
        let eye = |name: &str, on: bool| part("i", "ot-pn-eye").key(format!("eye {name}")).set("data-eye", name).set("aria-hidden", "true").on("animationstart", act(Deed::Busy(on)));
        vec![eye("busy", true), eye("free", false)]
    }

    fn root<N>(&self, kids: Vec<N>) -> Part<N> {
        let kit = self.kit;
        let look = &kit.p.look;
        let mut skins: Vec<&'static str> = look.words.iter().copied().filter(|word| pager_css::skin(word)).collect();
        let paint = match look.variant {
            Some(Variant::Soft) => Some("soft"),
            Some(Variant::Outline) => Some("outline"),
            Some(Variant::Dashed) => Some("dashed"),
            Some(Variant::Ghost | Variant::Link) => Some("ghost"),
            Some(Variant::Glass) => Some("glass"),
            Some(Variant::Gradient) => Some("gradient"),
            Some(Variant::Shadow) => Some("shadow"),
            _ => None,
        };
        skins.extend(match look.variant {
            Some(Variant::Glow) => Some("glow"),
            Some(Variant::Raised) => Some("raised"),
            _ => None,
        });
        let form = match self.form {
            Form::Numbers => "numbers",
            Form::Simple => "simple",
            Form::Dots => "dots",
            Form::Progress => "progress",
            Form::Compact => "compact",
            Form::Cards => "cards",
            Form::Scrub => "scrub",
            Form::More => "more",
            Form::Cursor => "cursor",
        };
        let own = if kit.uid.is_empty() { String::new() } else { format!(" ot-pn-{}", kit.uid) };
        let mood = &self.mind.pager;
        let round = look.radius.map(|radius| radius.pick(["none", "sm", "md", "lg", "xl", "full"]));
        let split = kit.has("split");
        let summary = self.summary().filter(|_| self.form != Form::More);
        let tools: Vec<Part<N>> = [self.back(), self.jump(), self.sizes()].into_iter().flatten().collect();
        let some = !tools.is_empty() || !kids.is_empty();
        let bad = mood.bad.then(|| part("p", "ot-pn-note").key("note").put("id", self.child("note")).set("role", "alert").say(fill(kit.word(Word::Wrong), &[("{m}", self.count(self.pages))])));
        let failed = kit.p.failed.clone().filter(|_| self.form != Form::More).map(|why| part("p", "ot-pn-note").key("failed").set("role", "alert").say(why));
        let mut root = part("nav", look.finish(&format!("ot-pn{own} {OUTER}")))
            .put("id", look.id.clone())
            .set("aria-label", self.label())
            .put("dir", backward(kit.lang()).then(|| "rtl".into()))
            .put("lang", kit.p.lang.clone())
            .set("data-form", form)
            .set("data-hue", self.hue())
            .set("data-size", look.pick(["xs", "sm", "md", "lg", "xl"]))
            .put("data-round", round.map(Into::into))
            .put("data-paint", paint.map(Into::into))
            .put("data-skin", (!skins.is_empty()).then(|| skins.join(" ")))
            .set("data-wide", self.pages.to_string().len().min(7).to_string())
            .put("data-way", mood.ahead.map(|ahead| if ahead { "next" } else { "back" }.into()))
            .when(kit.loading(), "aria-busy", "true")
            .when(kit.still(), "data-off", "")
            .when(kit.has("spaced"), "data-spaced", "")
            .when(kit.has("full"), "data-full", "")
            .when(kit.has("sticky"), "data-sticky", "")
            .when(split, "data-split", "")
            .when(kit.p.items.is_some(), "data-named", "")
            .add(self.style(&skins))
            .all(summary.map(|text| part("span", "ot-pn-sum").set("aria-live", "polite").say(text)))
            .add(self.body());
        root.main = true;
        if some {
            root = root.add(part("div", "ot-pn-tools").key("tools").all(tools).all(kids.into_iter().map(Kid::Own)));
        }
        root.all(bad).all(failed).all(self.eyes())
    }
}
