use std::fmt::Write;

use super::board::{Part as Section, What};
use super::chord::{caps, Chord};
use super::item::CmdRow;
use super::live::{Deed, Mood};
use super::seek::lit;
use super::words::Word;
use super::Kit;
use crate::kit::many_css::{hex, hue};
use crate::kit::tick::cmd_css;
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::{cx, initials};
use crate::{icons, Color, Radius, Visual};

const HEAD: usize = 28;
const PAD: usize = 6;
const SUM: usize = 60;
const VIEW: usize = 460;
const SPARE: usize = 900;
const MANY: usize = 150;
const SKINS: [&str; 4] = ["glass", "aurora", "neon", "terminal"];
pub const VARS: &str = "[--cm-k:66%] dark:[--cm-k:55%] [--cm-p:#fff] [--cm-m:#1c1917] [--cm-line:rgb(28_25_23/.08)] [--cm-top:#fff] [--cm-veil:rgb(12_10_9/.45)] [--cm-bad:#b91c1c] [--cm-shade:rgb(12_10_9/.22)] dark:[--cm-p:#211e1c] dark:[--cm-m:#fafaf9] dark:[--cm-line:rgb(255_255_255/.1)] dark:[--cm-top:rgb(255_255_255/.06)] dark:[--cm-veil:rgb(12_10_9/.62)] dark:[--cm-bad:#fca5a5] dark:[--cm-shade:rgb(0_0_0/.6)]";
const WIDTHS: [&str; 5] = ["max-w-md", "max-w-lg", "max-w-xl", "max-w-2xl", "max-w-3xl"];
const ROUND: [&str; 6] = ["[--cm-r:0px]", "[--cm-r:8px]", "[--cm-r:12px]", "[--cm-r:16px]", "[--cm-r:24px]", "[--cm-r:32px]"];

pub struct Slots<N> {
    pub kids: Vec<N>,
    pub trigger: Option<N>,
    pub footer: Option<N>,
}

fn on<N>(made: Part<N>, event: &'static str, deed: Deed) -> Part<N> {
    made.on(event, Act::Cmd(deed))
}

fn press<N>(class: &str, deed: Deed) -> Part<N> {
    on(part("button", class).set("type", "button"), "click", deed)
}

fn sign<N>(class: &str, visual: impl Into<Visual>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::from(visual.into()))
}

fn keys<N>(found: Vec<String>) -> Part<N> {
    part("span", "ot-cm-keys").all(found.into_iter().map(|one| part("kbd", "").say(one)))
}

fn letters<N>(class: &str, text: &str, spots: &[usize]) -> Part<N> {
    part("span", class).all(lit(text, spots).into_iter().map(|(on, words)| if on { Kid::Part(part("mark", "").say(words)) } else { Kid::Text(words) }))
}

fn face<N>(name: &str, photo: Option<&String>) -> Part<N> {
    let round = part("span", "ot-cm-face").set("data-hue", hue(Color::from_text(name))).set("aria-hidden", "true").say(initials(name));
    match photo {
        Some(photo) => round.add(image(photo)),
        None => round,
    }
}

fn image<N>(address: &str) -> Part<N> {
    part("img", "").set("src", address).set("alt", "").set("loading", "lazy").set("decoding", "async").set("draggable", "false")
}

fn glyph<N>(row: &CmdRow) -> Option<Part<N>> {
    if let Some((name, photo)) = &row.face {
        return Some(face(name, photo.as_ref()));
    }
    if let Some(picture) = &row.picture {
        return Some(part("span", "ot-cm-pic").set("aria-hidden", "true").add(image(picture)));
    }
    if let Some(color) = &row.color {
        return Some(part("span", "ot-cm-dye").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 1 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path fill=\"{color}\" d=\"M0 0h1v1H0z\"/></svg>"))));
    }
    if let Some(sign) = &row.sign {
        return Some(part("span", "ot-cm-mark").set("aria-hidden", "true").say(sign.clone()));
    }
    row.icon.clone().map(|icon| sign("ot-cm-ic", icon))
}

#[derive(Default)]
struct Plan {
    from: usize,
    to: usize,
    gaps: [usize; 4],
    all: usize,
    cut: bool,
}

impl Kit {
    pub fn lit(&self, mood: &Mood, own: usize) -> bool {
        self.spot(mood) == Some(self.board.finds.len() + own)
    }

    fn look(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn say(&self, word: Word) -> String {
        self.speech.say(word)
    }

    fn sum(&self) -> bool {
        self.board.finds.first().is_some_and(|find| find.what == What::Sum)
    }

    fn tall(&self, mood: &Mood) -> usize {
        let grid = self.look("grid");
        if grid && self.rows.iter().any(|row| row.picture.is_some()) {
            return 112;
        }
        match (grid, mood.touch, self.look("dense"), self.look("spotlight")) {
            (true, ..) => 48,
            (_, true, false, true) => 46,
            (_, true, ..) => 40,
            (_, _, true, _) => 28,
            (.., true) => 42,
            _ => 34,
        }
    }

    fn lines(&self, section: &Section) -> usize {
        section.many.div_ceil(self.columns())
    }

    fn span(&self, section: &Section, tall: usize) -> usize {
        let rows = if section.from == 0 && self.sum() { SUM + (self.lines(section) - 1) * tall } else { self.lines(section) * tall };
        rows + if section.name.is_empty() { 0 } else { HEAD }
    }

    fn plan(&self, mood: &Mood, tall: usize) -> Plan {
        let parts = &self.board.parts;
        let all: usize = parts.iter().map(|section| self.span(section, tall)).sum();
        let mut plan = Plan { from: 0, to: self.board.finds.len(), all: all + PAD * 2, ..Plan::default() };
        if parts.iter().map(|section| self.lines(section)).sum::<usize>() <= MANY {
            return plan;
        }
        let columns = self.columns();
        let middle = if mood.keyed { self.top_of(self.spot(mood).unwrap_or(0), tall) } else { mood.scroll.max(0.0) as usize + VIEW / 2 };
        let (above, under) = (middle.saturating_sub(VIEW + SPARE), middle + VIEW + SPARE);
        let (mut first, mut last) = (None, 0);
        let mut top = PAD;
        for section in parts {
            let start = top + if section.name.is_empty() { 0 } else { HEAD };
            for line in 0..self.lines(section) {
                let at = start + line * tall;
                if at + tall >= above && at <= under {
                    let from = section.from + line * columns;
                    first.get_or_insert(from);
                    last = (from + columns).min(section.from + section.many);
                }
            }
            top += self.span(section, tall);
        }
        plan.cut = true;
        plan.from = first.unwrap_or(0);
        plan.to = last.max(plan.from);
        for section in parts {
            let end = section.from + section.many;
            if end <= plan.from {
                plan.gaps[0] += self.span(section, tall);
            } else if section.from >= plan.to {
                plan.gaps[3] += self.span(section, tall);
            } else {
                plan.gaps[1] += plan.from.saturating_sub(section.from) / columns * tall;
                plan.gaps[2] += end.saturating_sub(plan.to).div_ceil(columns) * tall;
            }
        }
        plan
    }

    fn top_of(&self, spot: usize, tall: usize) -> usize {
        let mut top = PAD;
        for section in &self.board.parts {
            if spot < section.from + section.many {
                return top + if section.name.is_empty() { 0 } else { HEAD } + (spot - section.from) / self.columns() * tall;
            }
            top += self.span(section, tall);
        }
        top
    }

    fn hint(&self, mood: &Mood) -> String {
        if let Some(field) = self.field(mood) {
            return field.name.clone();
        }
        if let Some(at) = self.inside(mood) {
            return self.rows[at].name.clone();
        }
        self.p.placeholder.clone().or_else(|| self.p.label.clone().filter(|_| self.form() != "dialog")).unwrap_or_else(|| self.say(Word::Holder))
    }

    fn bar<N>(&self, mood: &Mood, typed: &str) -> Part<N> {
        let waits = self.waits(mood);
        let deep = !mood.path.is_empty();
        let mode = self.board.sign.as_ref().map(|sign| (sign, self.modes.0.iter().find(|(known, _)| known == sign).map(|(_, name)| name.clone())));
        let start = if deep {
            press("ot-cm-back", Deed::Back(mood.path.len() - 1)).set("aria-label", self.say(Word::Back)).set("tabindex", "-1").add(sign("", icons::arrow_left()))
        } else if waits {
            part("span", "ot-cm-mag").set("aria-hidden", "true").add(part("i", "ot-cm-spin"))
        } else {
            match &mode {
                Some((mark, _)) => part("span", "ot-cm-mag ot-cm-sign").set("aria-hidden", "true").say((*mark).clone()),
                None => sign("ot-cm-mag", icons::search()),
            }
        };
        let finds = !self.board.finds.is_empty() || !self.own.is_empty();
        let shown = finds && (self.form() != "bar" || mood.open);
        let current = self.spot(mood).filter(|_| shown).map(|at| self.dom(at));
        let id = &self.id;
        let input = part("input", crate::tw("ot-cm-input", self.p.input_class.as_deref()))
            .set("id", format!("{id}-input"))
            .set("type", "text")
            .set("role", "combobox")
            .set("inputmode", "search")
            .set("enterkeyhint", "go")
            .set("autocomplete", "off")
            .set("autocorrect", "off")
            .set("autocapitalize", "off")
            .set("spellcheck", "false")
            .set("aria-autocomplete", "list")
            .set("aria-expanded", if shown { "true" } else { "false" })
            .put("aria-controls", finds.then(|| format!("{id}-list")))
            .put("aria-activedescendant", current)
            .set("aria-label", if self.form() == "dialog" { self.say(Word::Holder) } else { self.p.label.clone().unwrap_or_else(|| self.say(Word::Holder)) })
            .put("aria-keyshortcuts", self.p.keys.as_deref().filter(|_| self.form() != "dialog").and_then(Chord::read).map(|chord| chord.spoken()))
            .set("placeholder", self.hint(mood))
            .set("value", if mood.blink { "" } else { typed })
            .when(self.form() == "dialog", "autofocus", "");
        let mut input = on(on(on(on(input, "input", Deed::Typed), "keydown", Deed::Key), "compositionstart", Deed::Compose(true)), "compositionend", Deed::Compose(false));
        input = on(input, "click", Deed::Caret);
        input.main = true;
        let mut bar = part("div", "ot-cm-bar").add(start).all(self.crumbs(mood)).add(input);
        if let Some(name) = mode.and_then(|(_, name)| name) {
            bar = bar.add(part("span", "ot-cm-mode").say(name));
        }
        if !typed.is_empty() {
            bar = bar.add(press("ot-cm-tool ot-cm-wipe", Deed::Wipe).set("aria-label", self.say(Word::Close)).set("tabindex", "-1").add(sign("", icons::x())));
        }
        if self.look("voice") {
            bar = bar.add(press("ot-cm-tool ot-cm-mic", Deed::Listen).set("aria-label", self.say(Word::Voice)).set("aria-pressed", mood.listens.to_string()).add(sign("", icons::mic())));
        }
        if self.form() == "dialog" && !self.look("no_close") {
            bar = bar.add(self.hide("button", "ot-cm-esc").set("aria-label", self.say(Word::Close)).add(part("span", "").say("Esc")).add(sign("", icons::x())));
        }
        if let Some(chord) = self.p.keys.as_deref().filter(|_| self.form() != "dialog" && typed.is_empty() && !deep) {
            bar = bar.add(keys(caps(chord, mood.mac)).set("aria-hidden", "true"));
        }
        bar.when(waits, "data-waits", "")
    }

    fn hide<N>(&self, tag: &'static str, class: &str) -> Part<N> {
        part(tag, class).set("type", "button").set("popovertarget", self.id.clone()).set("popovertargetaction", "hide")
    }

    fn crumbs<N>(&self, mood: &Mood) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let last = mood.path.len();
        for (at, step) in mood.path.iter().enumerate() {
            let Some(row) = self.place(step).and_then(|at| self.rows.get(at)) else { continue };
            if at + 1 < last {
                out.push(press("ot-cm-crumb", Deed::Back(at + 1)).set("tabindex", "-1").say(row.name.clone()));
            } else {
                out.push(part("span", "ot-cm-crumb").set("data-now", "").say(row.name.clone()));
            }
            out.extend(step.values.iter().flatten().map(|value| part("span", "ot-cm-crumb").set("data-value", "").say(value.clone())));
        }
        out
    }

    fn mark_of(&self, what: What) -> usize {
        match what {
            What::Row(at) => at * 64,
            What::Far(at) => at * 64 + 32,
            _ => usize::MAX,
        }
    }

    fn row<N>(&self, mood: &Mood, at: usize, cut: bool) -> Part<N> {
        let find = &self.board.finds[at];
        let now = self.spot(mood) == Some(at);
        let row = self.row_of(find.what);
        let link = row.filter(|row| row.off.is_none() && row.sure.is_none() && !self.look("multiple")).and_then(|row| row.to.clone());
        let mut made = part(if link.is_some() { "a" } else { "div" }, cx(&["ot-cm-row", self.p.item_class.as_deref().unwrap_or_default()]))
            .set("id", format!("{}-item-{at}", self.id))
            .set("role", "option")
            .set("aria-selected", now.to_string());
        if let Some(link) = link {
            made = made.set("href", link).set("tabindex", "-1").set("draggable", "false");
        }
        if cut {
            made = made.set("aria-setsize", self.count().to_string()).set("aria-posinset", (at + 1).to_string());
        }
        made = on(on(made, "click", Deed::Pick(at)), "pointermove", Deed::Over(at));
        let grid = self.look("grid");
        let speak = |icon: icons::Icon, text: String, class: &'static str| [Kid::Part(sign("ot-cm-ic", icon)), Kid::Part(part("span", class).say(text))];
        match find.what {
            What::Row(_) | What::Far(_) => match row {
                Some(row) if grid => self.cell(made, row, &find.spots),
                Some(row) => self.line(made, row, mood, find.what, &find.spots),
                None => made,
            },
            What::Option(option) => {
                let name = self.field(mood).and_then(|field| field.options.get(option)).cloned().unwrap_or_default();
                made.add(sign("ot-cm-ic", icons::arrow_right())).add(letters("ot-cm-nm", &name, &find.spots))
            }
            What::Sign(at) => {
                let (mark, name) = self.modes.0.get(at).cloned().unwrap_or_default();
                made.add(part("span", "ot-cm-key").say(mark)).add(letters("ot-cm-nm", &name, &find.spots))
            }
            What::Sum => {
                let sum = self.board.sum.clone().unwrap_or_default();
                made.set("data-sum", "").add(part("span", "ot-cm-ask").say(self.board.text.clone())).add(part("b", "ot-cm-sum").say(format!("= {sum}"))).add(part("span", "ot-cm-end").say(self.say(Word::Copy)).add(keys(vec!["↵".into()])))
            }
            What::Make => made.set("data-extra", "").all(speak(icons::plus(), self.p.create.clone().unwrap_or_else(|| self.say(Word::Create)), "ot-cm-nm")).add(part("span", "ot-cm-said").say(format!("“{}”", self.board.text))),
            What::Ask => made.set("data-extra", "").all(speak(icons::sparkles(), self.p.ask.clone().unwrap_or_else(|| self.say(Word::Ask)), "ot-cm-nm")).add(part("span", "ot-cm-said").say(format!("“{}”", self.board.text))),
        }
    }

    fn cell<N>(&self, made: Part<N>, row: &CmdRow, spots: &[usize]) -> Part<N> {
        let art = glyph(row).unwrap_or_else(|| part("span", "ot-cm-mark").set("aria-hidden", "true").say(row.name.chars().take(2).collect::<String>()));
        let made = made.add(art).put("title", row.picture.is_none().then(|| row.name.clone())).when(row.off.is_some(), "aria-disabled", "true");
        if row.picture.is_some() {
            made.add(letters("ot-cm-nm", &row.name, spots))
        } else {
            made.add(part("span", "sr-only").say(row.name.clone()))
        }
    }

    fn line<N>(&self, made: Part<N>, row: &CmdRow, mood: &Mood, what: What, spots: &[usize]) -> Part<N> {
        let sure = mood.sure.as_ref().filter(|sure| sure.row == self.mark_of(what));
        let mut made = made.when(row.danger, "data-danger", "").when(row.off.is_some(), "aria-disabled", "true").put("aria-keyshortcuts", row.keys.as_deref().and_then(Chord::read).map(|chord| chord.spoken()));
        if self.look("multiple") {
            let picked = mood.picked.iter().any(|one| one == row.key());
            made = made.set("aria-checked", picked.to_string()).add(sign("ot-cm-box", icons::check()));
        } else if let Some(on) = row.on {
            made = made.set("aria-checked", on.to_string());
        }
        if let Some(sure) = sure {
            let question = row.sure.clone().unwrap_or_default();
            return made
                .set("data-sure", if sure.ready { "ready" } else { "wait" })
                .add(sign("ot-cm-ic", icons::triangle_exclamation_point()))
                .add(part("span", "ot-cm-nm").say(question))
                .add(part("span", "ot-cm-end").add(part("span", "").say(self.say(Word::Again))).add(keys(vec!["↵".into()])));
        }
        let empty = || self.drawn.then(|| part("span", "ot-cm-ic").set("aria-hidden", "true"));
        made = made.all(glyph(row).or_else(empty)).add(letters("ot-cm-nm", &row.name, spots));
        if let Some(text) = row.off.as_ref().or(row.text.as_ref()) {
            made = made.add(part("span", "ot-cm-tx").say(text.clone()));
        }
        made.add(self.tail(row, mood, what))
    }

    fn tail<N>(&self, row: &CmdRow, mood: &Mood, what: What) -> Part<N> {
        let mut end = part("span", "ot-cm-end");
        if !self.board.text.is_empty() && !self.look("grouped") {
            if let What::Row(at) = what {
                let names = self.names(at);
                let skip = mood.path.iter().filter(|step| step.values.is_none()).count().min(names.len());
                let path = names[skip..].join(" › ");
                let group = if path.is_empty() { row.group.clone().unwrap_or_default() } else { path };
                if !group.is_empty() {
                    end = end.add(part("span", "ot-cm-path").say(group));
                }
            }
        }
        if let Some(value) = &row.value {
            end = end.add(part("span", "ot-cm-val").say(value.clone()));
        }
        if let Some(badge) = &row.badge {
            end = end.add(part("span", "ot-cm-badge").say(badge.clone()));
        }
        if row.off.is_some() {
            return end.add(sign("ot-cm-lock", icons::lock()));
        }
        if let Some(on) = row.on {
            end = end.add(part("span", "ot-cm-flip").set("aria-hidden", "true").when(on, "data-on", "").add(part("i", "")));
        }
        if let Some(chord) = &row.keys {
            end = end.add(keys(caps(chord, mood.mac)));
        }
        let deeper = row.deeper() || matches!(what, What::Row(at) if self.kids[at]);
        if deeper {
            end = end.add(sign("ot-cm-more", icons::chevron_right()));
        } else if row.to.as_deref().is_some_and(|to| to.contains("://")) {
            end = end.add(sign("ot-cm-more", icons::arrow_up_right()));
        }
        end
    }

    fn sections<N>(&self, mood: &Mood, plan: &Plan) -> Vec<Part<N>> {
        let gap = |name: &str, size: usize| (size > 0).then(|| part("div", "ot-cm-gap").set("role", "presentation").set("data-gap", name));
        let mut out: Vec<Part<N>> = Vec::new();
        out.extend(gap("a", plan.gaps[0]));
        for (at, section) in self.board.parts.iter().enumerate() {
            let (from, to) = (section.from.max(plan.from), (section.from + section.many).min(plan.to));
            if from >= to {
                continue;
            }
            let id = format!("{}-head-{at}", self.id);
            let mut made = part("div", "ot-cm-part").set("role", if section.name.is_empty() { "presentation" } else { "group" });
            if !section.name.is_empty() {
                let mut head = part("div", "ot-cm-head").set("role", "presentation").add(part("span", "").set("id", id.clone()).say(section.name.clone()));
                if section.name == self.say(Word::Recent) && !mood.uses.is_empty() && self.board.text.is_empty() {
                    head = head.add(on(part("span", "ot-cm-forget").set("aria-hidden", "true"), "click", Deed::Forget).say(self.say(Word::Forget)));
                }
                made = made.set("aria-labelledby", id).add(head);
            }
            made = made.all(gap("b", if from > section.from { plan.gaps[1] } else { 0 }));
            let rows = (from..to).map(|at| self.row(mood, at, plan.cut));
            made = if self.look("grid") { made.add(part("div", "ot-cm-grid").set("role", "presentation").all(rows)) } else { made.all(rows) };
            made = made.all(gap("c", if to < section.from + section.many { plan.gaps[2] } else { 0 }));
            out.push(made);
        }
        out.extend(gap("d", plan.gaps[3]));
        out
    }

    fn nothing<N>(&self) -> Part<N> {
        let mut made = part("div", "ot-cm-none").add(sign("ot-cm-none-ic", icons::search_x())).add(part("p", "").say(self.p.empty.clone().unwrap_or_else(|| self.say(Word::None))));
        made = match &self.board.mean {
            Some(mean) => made.add(press("ot-cm-mean", Deed::Mean).say(format!("{} ", self.say(Word::Mean))).add(part("b", "").say(mean.clone()))),
            None => made.all((!self.board.text.is_empty()).then(|| part("p", "ot-cm-dim").say(self.say(Word::Hint)))),
        };
        made
    }

    fn list<N>(&self, mood: &Mood, plan: &Plan, kids: Vec<N>) -> Part<N> {
        let id = &self.id;
        let finds = !self.board.finds.is_empty();
        let bare = !finds && kids.is_empty();
        let body = if bare && self.waits(mood) {
            part("div", "ot-cm-list").set("aria-hidden", "true").add(part("div", "ot-cm-ghosts").all((0..5).map(|_| part("i", ""))))
        } else if bare && self.field(mood).is_some_and(|field| field.options.is_empty()) {
            part("div", "ot-cm-none").add(part("p", "ot-cm-dim").say(format!("{} ↵", self.say(Word::Next))))
        } else if bare && self.board.sign.as_deref() == Some("=") {
            part("div", "ot-cm-none").add(part("p", "ot-cm-dim").say("12% of 80, 5 km in mi, sqrt(2)"))
        } else if bare {
            self.nothing()
        } else {
            let kept = !kids.is_empty();
            let mut list = part("div", crate::tw("ot-cm-list", self.p.list_class.as_deref()))
                .set("id", format!("{id}-list"))
                .set("role", "listbox")
                .set("aria-label", self.say(Word::List))
                .when(self.look("multiple"), "aria-multiselectable", "true")
                .when(self.waits(mood), "aria-busy", "true")
                .when(self.stale, "data-old", "")
                .when(mood.keyed, "data-keyed", "")
                .when(mood.glide, "data-glide", "")
                .when(!kept, "data-fits", "")
                .add(part("i", "ot-cm-glide").set("aria-hidden", "true"))
                .all(self.sections(mood, plan))
                .all(kids.into_iter().map(Kid::Own));
            list = on(list, "wheel", Deed::Wheel);
            if plan.cut {
                list = on(list, "scroll", Deed::Scroll);
            }
            list
        };
        let shift = if mood.turn == 0 {
            None
        } else if mood.way {
            Some("in".to_string())
        } else {
            Some("out".to_string())
        };
        part("div", "ot-cm-body").put("data-turn", shift).add(body).key(format!("body-{}", mood.turn))
    }

    fn preview<N>(&self, mood: &Mood) -> Part<N> {
        let side = part("div", "ot-cm-side");
        let Some(row) = self.current(mood).and_then(|what| self.row_of(what)) else { return side };
        let mut card = part("div", "ot-cm-card").key(row.key());
        card = match &row.cover {
            Some(cover) => card.add(part("span", "ot-cm-cover").set("aria-hidden", "true").add(image(cover))),
            None => card.all(glyph(row).map(|art| part("span", "ot-cm-big").set("aria-hidden", "true").add(art))),
        };
        card = card.add(part("p", "ot-cm-card-nm").say(row.name.clone()));
        if let Some(about) = row.about.as_ref().or(row.text.as_ref()) {
            card = card.add(part("p", "ot-cm-card-tx").say(about.clone()));
        }
        if !row.facts.is_empty() {
            card = card.add(part("dl", "ot-cm-facts").all(row.facts.iter().map(|(name, value)| part("div", "").add(part("dt", "").say(name.clone())).add(part("dd", "").say(value.clone())))));
        }
        side.add(card)
    }

    fn foot<N>(&self, mood: &Mood, footer: Option<N>) -> Option<Part<N>> {
        if self.look("no_foot") && footer.is_none() {
            return None;
        }
        let quiet = self.count() == 0 && mood.path.is_empty() && mood.picked.is_empty() && mood.flash.is_empty();
        if quiet && footer.is_none() && !self.waits(mood) {
            return None;
        }
        let mut foot = part("div", "ot-cm-foot");
        let own = footer.is_some();
        if let Some(footer) = footer {
            foot = foot.add(part("div", "ot-cm-own").add(Kid::Own(footer)));
        } else if !mood.flash.is_empty() {
            foot = foot.add(part("span", "ot-cm-now").set("data-flash", "").say(mood.flash.clone()).key(format!("flash-{}", mood.nudge)));
        } else if !mood.picked.is_empty() || self.look("grid") {
            let name = self.current(mood).and_then(|what| self.row_of(what)).map(|row| row.name.clone()).unwrap_or_default();
            foot = foot.add(part("span", "ot-cm-now").say(if mood.picked.is_empty() { name } else { self.speech.count(Word::Chosen, mood.picked.len()) }));
        } else {
            foot = foot.add(part("span", "ot-cm-now").say(self.told_text(&self.board, mood)));
        }
        let pair = |signs: &[&str], word: Word| part("span", "ot-cm-hint").add(keys(signs.iter().map(|sign| sign.to_string()).collect())).say(self.say(word));
        if !own {
            let mut hints = part("div", "ot-cm-hints").set("aria-hidden", "true");
            if !mood.path.is_empty() {
                hints = hints.add(pair(&["⌫"], Word::Back));
            }
            hints = hints.all((self.count() > 1).then(|| pair(&["↑", "↓"], Word::Move)));
            let what = self.current(mood);
            let row = what.and_then(|what| self.row_of(what));
            let word = match what {
                Some(What::Row(at)) if self.kids[at] || row.is_some_and(CmdRow::deeper) => Word::Next,
                Some(What::Option(_)) => Word::Next,
                Some(What::Sum) => Word::Copy,
                _ if row.is_some_and(|row| row.to.is_some()) => Word::Open,
                _ => Word::Run,
            };
            let ready = self.count() > 0 && row.map_or(true, |row| row.off.is_none());
            foot = foot.add(hints.all(ready.then(|| pair(&["↵"], word))));
        }
        if self.acts_of(mood).is_some() {
            foot = foot.add(
                part("button", "ot-cm-acts-on")
                    .set("type", "button")
                    .set("id", format!("{}-more", self.id))
                    .set("popovertarget", format!("{}-acts", self.id))
                    .set("aria-haspopup", "dialog")
                    .say(self.say(Word::Actions))
                    .add(keys(caps("mod+k", mood.mac)).set("aria-hidden", "true")),
            );
        }
        Some(foot)
    }

    fn acts<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let row = self.acts_of(mood)?;
        let id = &self.id;
        let shown = self.acts_shown(mood);
        let at = mood.acts_at.min(shown.len().saturating_sub(1));
        let base = self.current(mood).map_or(usize::MAX, |what| self.mark_of(what));
        let rows = shown.iter().enumerate().map(|(nth, (act, spots))| {
            let one = &row.acts[*act];
            let sure = mood.sure.as_ref().filter(|sure| sure.row == base.saturating_add(act % 31 + 1));
            let made = part("div", "ot-cm-row").set("id", format!("{id}-act-{nth}")).set("role", "option").set("aria-selected", (nth == at).to_string()).when(one.danger, "data-danger", "").when(one.off.is_some(), "aria-disabled", "true");
            let made = on(on(made, "click", Deed::ActsPick(nth)), "pointermove", Deed::ActsOver(nth)).all(glyph(one).or_else(|| row.acts.iter().any(CmdRow::drawn).then(|| part("span", "ot-cm-ic").set("aria-hidden", "true"))));
            match sure {
                Some(sure) => made.set("data-sure", if sure.ready { "ready" } else { "wait" }).add(part("span", "ot-cm-nm").say(one.sure.clone().unwrap_or_default())),
                None => made.add(letters("ot-cm-nm", &one.name, spots)).all(one.off.as_ref().map(|why| part("span", "ot-cm-tx").say(why.clone()))).all(one.keys.as_ref().map(|chord| part("span", "ot-cm-end").add(keys(caps(chord, mood.mac))))),
            }
        });
        let list = part("div", "ot-cm-acts-list").set("id", format!("{id}-acts-list")).set("role", "listbox").set("aria-label", self.say(Word::Actions)).add(part("i", "ot-cm-glide").set("aria-hidden", "true")).all(rows);
        let none = shown.is_empty();
        let input = part("input", "ot-cm-acts-in")
            .set("id", format!("{id}-acts-input"))
            .set("type", "text")
            .set("role", "combobox")
            .set("aria-label", self.say(Word::Actions))
            .set("aria-autocomplete", "list")
            .set("aria-expanded", (!none).to_string())
            .put("aria-controls", (!none).then(|| format!("{id}-acts-list")))
            .put("aria-activedescendant", (!none).then(|| format!("{id}-act-{at}")))
            .set("autocomplete", "off")
            .set("autocapitalize", "off")
            .set("spellcheck", "false")
            .set("placeholder", self.say(Word::Trigger))
            .set("value", mood.acts_text.clone())
            .set("autofocus", "");
        let input = on(on(input, "input", Deed::ActsTyped), "keydown", Deed::ActsKey);
        let panel = part("div", "ot-cm-acts")
            .set("id", format!("{id}-acts"))
            .set("popover", "auto")
            .set("role", "dialog")
            .set("aria-label", format!("{}: {}", self.say(Word::Actions), row.name))
            .add(part("p", "ot-cm-acts-nm").set("aria-hidden", "true").say(row.name.clone()))
            .add(if none { part("p", "ot-cm-none").say(self.say(Word::None)) } else { list })
            .add(input)
            .add(self.unseen(format!("{id}-acts-hide"), format!("{id}-acts"), "hide"));
        Some(on(panel, "toggle", Deed::ActsToggled))
    }

    fn unseen<N>(&self, id: String, target: String, action: &str) -> Part<N> {
        let name = self.say(if action == "show" { Word::Open } else { Word::Close });
        part("button", "").set("type", "button").set("hidden", "").set("tabindex", "-1").set("id", id).set("aria-label", name).set("popovertarget", target).set("popovertargetaction", action)
    }

    fn sheet(&self, plan: &Plan, tall: usize) -> String {
        let id = &self.id;
        let mut css = cmd_css::sheet(self.form(), &|name: &str| match name {
            "acts" => self.rows.iter().chain(&self.far).any(|row| !row.acts.is_empty()),
            "face" => self.rows.iter().chain(&self.far).any(|row| row.face.is_some()),
            name => self.look(name),
        });
        let mut hues: Vec<&str> = self.rows.iter().chain(&self.far).filter_map(|row| row.face.as_ref()).map(|(name, _)| hue(Color::from_text(name))).collect();
        hues.sort_unstable();
        hues.dedup();
        for name in hues {
            let _ = write!(css, ".ot-cm-face[data-hue={name}]{{--cm-f:{}}}", hex(name));
        }
        let safe: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).collect();
        let _ = write!(css, "[data-cm={safe}]{{--cm-h:{};--cm-row:{tall}px;--cm-len:{}px;--cm-cols:{}}}", hex(hue(self.p.look.color_or(Color::Primary))), plan.all, self.columns());
        for (name, size) in ["a", "b", "c", "d"].iter().zip(plan.gaps) {
            if size > 0 {
                let _ = write!(css, "[data-cm={safe}] [data-gap={name}]{{height:{size}px}}");
            }
        }
        format!("@layer theme,base,components,utilities;@layer components{{{css}}}")
    }

    fn root<N>(&self, made: Part<N>, mood: &Mood) -> Part<N> {
        let safe: String = self.id.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).collect();
        made.set("data-cm", safe).when(mood.touch, "data-touch", "").when(self.look("spotlight"), "data-spot", "").when(self.look("dense"), "data-dense", "")
    }

    fn panel_class(&self) -> String {
        let look = &self.p.look;
        let width = if look.sized || !(look.has("preview") || look.has("spotlight")) { look.pick(WIDTHS) } else { "max-w-3xl" };
        let round = look.radius.map_or("[--cm-r:20px]", |radius: Radius| radius.pick(ROUND));
        let base = if self.form() == "bar" { cx(&["ot-cm", round]) } else { look.finish(&cx(&["ot-cm", width, round])) };
        crate::tw(&base, self.p.panel_class.as_deref())
    }

    fn panel<N>(&self, mood: &Mood, bar: Option<Part<N>>, slots: (Vec<N>, Option<N>), plan: &Plan) -> Part<N> {
        let (kids, footer) = slots;
        let skin = SKINS.into_iter().find(|skin| self.look(skin)).map(String::from);
        let mut middle = part("div", "ot-cm-mid").add(self.list(mood, plan, kids));
        if self.look("preview") {
            middle = middle.set("data-side", "").add(self.preview(mood));
        }
        let shake = (mood.nudge > 0).then(|| if mood.nudge % 2 == 0 { "a" } else { "b" }.to_string());
        part("div", self.panel_class())
            .put("data-skin", skin)
            .put("data-shake", shake)
            .all(bar)
            .add(part("i", "ot-cm-rail").set("aria-hidden", "true").when(self.waits(mood), "data-on", ""))
            .add(middle)
            .all(self.foot(mood, footer))
            .all(self.acts(mood))
            .add(part("p", "sr-only").set("role", "status").say(mood.said.clone()))
    }

    fn trigger<N>(&self, mood: &Mood, trigger: Option<N>) -> Kid<N> {
        match trigger {
            Some(trigger) => Kid::Own(trigger),
            None => part("button", self.p.trigger_classes())
                .set("type", "button")
                .set("popovertarget", self.id.clone())
                .set("aria-haspopup", "dialog")
                .put("aria-keyshortcuts", self.p.keys.as_deref().and_then(Chord::read).map(|chord| chord.spoken()))
                .add(Kid::Draw(icons::search().to_string()))
                .add(part("span", "min-w-0 flex-1 truncate text-left").say(self.p.label.clone().unwrap_or_else(|| self.say(Word::Trigger))))
                .all(self.p.keys.as_deref().map(|chord| part("kbd", "hidden shrink-0 rounded-md border border-stone-900/10 bg-stone-900/[0.04] px-1.5 py-0.5 font-sans text-[0.7rem] font-medium text-stone-600 sm:inline-block dark:border-white/10 dark:bg-white/[0.06] dark:text-stone-300").say(caps(chord, mood.mac).join(if mood.mac { "" } else { " " }))))
                .into(),
        }
    }

    pub fn draw<N>(&self, mood: &Mood, typed: &str, slots: Slots<N>) -> Vec<Kid<N>> {
        let tall = self.tall(mood);
        let plan = self.plan(mood, tall);
        let sheet = part("style", "").say(self.sheet(&plan, tall));
        let bar = self.bar(mood, typed);
        let id = self.id.clone();
        let inner = (slots.kids, slots.footer);
        let name = self.p.title.clone().unwrap_or_else(|| self.say(Word::Name));
        let show = self.unseen(format!("{id}-show"), id.clone(), "show");
        let hide = self.unseen(format!("{id}-hide"), id.clone(), "hide");
        match self.form() {
            "inline" => {
                let root = self.root(part("div", cx(&["ot-cm-in", VARS])).set("id", id).set("role", "group").set("aria-label", name), mood);
                vec![root.add(sheet).add(self.panel(mood, Some(bar), inner, &plan)).into()]
            }
            "bar" => {
                let panel = self.panel(mood, None, inner, &plan).set("id", id).set("popover", "manual").set("tabindex", "-1");
                let root = self.root(part("div", self.p.look.finish(&cx(&["ot-cm-line", VARS]))).set("role", "search").set("aria-label", name), mood);
                let root = on(on(root, "focusin", Deed::Focus), "focusout", Deed::Blur);
                vec![root.add(sheet).add(bar).add(on(panel, "toggle", Deed::Toggled)).add(show).add(hide).into()]
            }
            _ => {
                let fixed = self.look("persistent");
                let veil = if fixed { press("ot-cm-veil", Deed::Nudge) } else { self.hide("button", "ot-cm-veil") };
                let guard = || on(part("span", "sr-only").set("tabindex", "0"), "focus", Deed::Caught);
                let pop = self
                    .root(part("div", cx(&["ot-cm-pop", VARS])), mood)
                    .set("id", id)
                    .set("popover", if fixed { "manual" } else { "auto" })
                    .set("role", "dialog")
                    .set("aria-modal", "true")
                    .set("aria-label", name)
                    .when(self.look("blur"), "data-blur", "");
                let hall = part("div", "ot-cm-hall").add(self.panel(mood, Some(bar), inner, &plan));
                let bell = on(part("i", "ot-cm-bell").set("aria-hidden", "true"), "animationstart", Deed::Rang);
                let pop = pop.add(sheet).add(veil.set("tabindex", "-1").set("aria-label", self.say(Word::Close))).add(bell).add(guard()).add(part("div", "ot-cm-tall").add(hall)).add(guard()).add(show).add(hide);
                vec![self.trigger(mood, slots.trigger), on(pop, "toggle", Deed::Toggled).into()]
            }
        }
    }
}
