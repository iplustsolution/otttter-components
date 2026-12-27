use super::super::{fault_css as css, part, Act, Kid, Part};
use super::item::{keyed, Cure, ToFix, Weight};
use super::live::{Deed, Mood};
use super::words::{clock, Says};
use super::{sign, Errors, Extra, Past};
use crate::kit::cx;
use crate::kit::text::level_of;
use crate::{Color, Num, Variant, Visual};

const ARCS: usize = 10;
const SPOTS: usize = 60;
const LONG: usize = 48;
const TICK: &str = "M5 12.5l4.5 4.5L19 7.5";
const CROSS: &str = "M6.5 6.500l11 11M17.500 6.500l-11 11";
const UP: &str = "M6 14.500l6-6 6 6";
const DOWN: &str = "M6 9.500l6 6 6-6";
const ARROW: &str = "M5 12h13M12.500 6.500L18 12l-5.500 5.500";
const TURN: &str = "M5 4v7a4 4 0 0 0 4 4h10M14.500 10.500L19 15l-4.500 4.500";
const WAND: &str = "M5 19L14.500 9.500M13 3.500l1 2.500 2.500 1-2.500 1-1 2.500-1-2.500-2.500-1 2.500-1zM19 12.500l.700 1.800 1.800.700-1.800.700-.700 1.800-.700-1.800-1.800-.700 1.800-.700z";
const COPY: &str = "M9 9h11v11H9zM5.500 15H4V4h11v1.500";
const DISK: &str = "M12 4v11M7.500 10.500L12 15l4.500-4.500M5 19.500h14";
const LENS: &str = "M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0ZM20.500 20.500L16 16";
const AGAIN: &str = "M20 11.500a8 8 0 1 0-2.300 6.200M20 5.500v6h-6";
const SEND: &str = "M4 12l16-8-5.500 16-3-7z";
const WHEEL: &str = "M12 3a9 9 0 1 0 9 9";

pub struct Line {
    pub key: String,
    pub one: ToFix,
    pub fixed: bool,
    pub kept: bool,
}

struct View<'a> {
    p: &'a Errors<()>,
    id: &'a str,
    says: Says,
    lines: Vec<Line>,
    lay: &'static str,
    mood: Option<&'a Mood>,
    past: Past,
}

fn glyph<N>(path: &str) -> Kid<N> {
    Kid::Draw(format!("<svg class=\"ot-er-i\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"{path}\"/></svg>"))
}

fn signed<N>(known: &str, ticks: &str) -> Kid<N> {
    let bold = if known == "warn" { " stroke-width=\"3\"" } else { "" };
    Kid::Draw(format!("<svg class=\"ot-er-i\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path class=\"ot-er-g\"{bold} d=\"{}\"/>{ticks}</svg>", sign::path(known)))
}

fn press<N>(class: &str, deed: Deed) -> Part<N> {
    part("button", class).set("type", "button").on("click", Act::Fault(deed))
}

fn small(weight: Weight) -> Option<String> {
    match weight {
        Weight::Error => None,
        Weight::Warning => Some("warning".into()),
        Weight::Hint => Some("hint".into()),
    }
}

fn clipped(text: &str) -> String {
    let long = text.chars().count();
    if long <= LONG {
        return text.into();
    }
    let (head, tail): (String, String) = (text.chars().take(LONG - 16).collect(), text.chars().skip(long - 14).collect());
    format!("{head}\u{2026}{tail}")
}

fn labelled(says: &Says, key: &str, text: &str) -> String {
    if text.chars().all(|letter| letter.is_ascii_digit() || matches!(letter, ',' | ' ' | '-' | '\u{2026}')) {
        format!("{} {text}", says.say(key))
    } else {
        text.into()
    }
}

impl View<'_> {
    fn rich(&self) -> bool {
        self.mood.is_some()
    }

    fn has(&self, word: &str) -> bool {
        self.p.has(word)
    }

    fn counted(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(|line| line.one.counts())
    }

    fn left(&self) -> usize {
        self.counted().filter(|line| !line.fixed && !line.kept).count()
    }

    fn settled(&self) -> bool {
        self.mood.is_some_and(|mood| mood.keeps == 0) && !self.past.open && self.past.mended == 0 && self.lines.iter().any(|line| line.kept)
    }

    fn good(&self) -> bool {
        self.rich() && self.past.cleared > 0 && !self.past.open && !self.lines.is_empty()
    }

    fn gone(&self) -> bool {
        self.lines.is_empty() || self.past.gone || self.mood.is_some_and(|mood| mood.shut.is_some() && mood.shut == Some(self.past.came))
    }

    fn busy(&self) -> bool {
        self.p.loading == Some(true) || self.has("loading")
    }

    fn numbered(&self) -> bool {
        self.p.icon.is_none() && !self.has("nocount") && self.counted().any(|line| line.one.field.is_some() || !line.one.name.is_empty())
    }

    fn folds(&self) -> bool {
        self.has("fold") || self.has("folded") || matches!(self.lay, "float")
    }

    fn night(&self) -> bool {
        self.lay == "terminal" || matches!(self.p.skin(), Some("neon" | "aurora"))
    }

    fn day(&self) -> bool {
        self.p.skin() == Some("paper")
    }

    fn color(&self) -> Color {
        let worst = self.lines.iter().filter(|line| !line.fixed && !line.kept).map(|line| line.one.weight).max();
        let worst = worst.or_else(|| self.lines.iter().map(|line| line.one.weight).max()).unwrap_or_default();
        self.p.look.color.unwrap_or(match worst {
            Weight::Error => Color::Danger,
            Weight::Warning => Color::Warning,
            Weight::Hint => Color::Info,
        })
    }

    fn paint(&self) -> Option<&'static str> {
        self.p.look.variant.filter(|variant| *variant != Variant::Soft).map(Variant::name)
    }

    fn title(&self) -> String {
        if self.good() {
            self.says.say("done")
        } else {
            self.p.title.clone().unwrap_or_else(|| self.says.say("title"))
        }
    }

    fn cheer(&self) -> Option<String> {
        let own = self.says.own.iter().any(|(key, _)| key == "done_text");
        (own || self.p.onsend.is_none()).then(|| self.says.say("done_text")).filter(|text| !text.is_empty())
    }

    fn sub(&self) -> Option<String> {
        let (left, all) = (self.left(), self.counted().count());
        if self.good() {
            return self.cheer();
        }
        if let Some(text) = &self.p.text {
            return Some(text.clone());
        }
        if !self.numbered() || self.lay == "line" || self.has("native") && !self.rich() {
            return None;
        }
        let key = if left < all {
            "left"
        } else if self.lines.iter().any(|line| line.one.weight == Weight::Error) {
            "count"
        } else {
            "check"
        };
        Some(self.says.count(key, left, all)).filter(|text| *text != self.title())
    }

    fn arcs<N>(&self) -> Part<N> {
        let all: Vec<&Line> = self.counted().collect();
        let arc = |long: f64, start: f64| {
            let arc = part("circle", "ot-er-arc").set("cx", "18").set("cy", "18").set("r", "15.5").set("pathLength", "100");
            if long >= 100.0 {
                arc
            } else {
                arc.set("stroke-dasharray", format!("{long:.2} 200")).set("stroke-dashoffset", format!("{:.2}", -start))
            }
        };
        let turn = part("g", "").set("transform", "rotate(-90 18 18)");
        let turn = if all.len() <= ARCS {
            let piece = 100.0 / all.len().max(1) as f64;
            let gap = if all.len() > 1 && !self.good() { 6.6 } else { 0.0 };
            turn.all(all.iter().enumerate().map(|(at, line)| {
                arc(piece - gap, piece * at as f64 + gap / 2.0)
                    .set("data-er-k", at.to_string())
                    .key(line.key.clone())
                    .put("data-er-w", small(line.one.weight))
                    .when(line.fixed || line.kept, "data-er-fixed", "")
            }))
        } else {
            let done = 100.0 * (all.len() - self.left()) as f64 / all.len() as f64;
            turn.add(arc(100.0, 0.0).key("all")).all((done > 0.0).then(|| arc(done, 0.0).key("done").set("data-er-fixed", "")))
        };
        part("svg", "ot-er-arcs").set("viewBox", "0 0 36 36").add(turn)
    }

    fn digits<N>(&self) -> Part<N> {
        let left = self.left();
        let over = left > 999;
        let left = if over { "999+".to_string() } else { left.to_string() };
        let long = left.len();
        let number = part("b", "ot-er-n").key("n").put("data-er-long", (long > 2).then(|| long.to_string()));
        if self.rich() && !over {
            number.all(left.chars().enumerate().map(|(at, digit)| part("i", "").set("data-er-d", digit.to_string()).key((long - at).to_string())))
        } else {
            number.say(left)
        }
    }

    fn ring<N>(&self) -> Part<N> {
        let ring = part("span", "ot-er-ring").set("aria-hidden", "true").key("ring").add(self.arcs());
        if self.good() {
            let rays: String = (0..8).map(|at| format!("<path d=\"M18 2.500v-5\" transform=\"rotate({} 18 18)\"/>", at * 45)).collect();
            ring.set("data-er-won", "")
                .add(Kid::Draw(format!("<svg class=\"ot-er-i ot-er-won\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"{TICK}\"/></svg>")))
                .add(Kid::Draw(format!("<svg class=\"ot-er-rays\" viewBox=\"-10 -10 56 56\" aria-hidden=\"true\">{rays}</svg>")))
        } else if self.has("native") && !self.rich() {
            ring.add(Kid::Draw(format!("<svg class=\"ot-er-i ot-er-win\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"{TICK}\"/></svg>")))
        } else {
            ring.add(self.digits())
        }
    }

    fn lead<N>(&self) -> Part<N> {
        if self.numbered() || self.good() {
            return self.ring();
        }
        let tile = part("span", "ot-er-tile").set("aria-hidden", "true").key("tile");
        match &self.p.icon {
            Some(icon) => tile.add(self.drawn(icon)),
            None => tile.add(signed(if self.p.wait.is_some() { "time" } else { "warn" }, "")),
        }
    }

    fn drawn<N>(&self, icon: &Visual) -> Kid<N> {
        match icon {
            Visual::Text(name) => match sign::known(name) {
                Some(known) => signed(known, ""),
                None => Kid::from(icon.clone()),
            },
            Visual::Svg(_) => Kid::from(icon.clone()),
        }
    }

    fn tool<N>(&self, label: &str, path: &str, deed: Deed) -> Part<N> {
        press("ot-er-tool", deed).set("aria-label", label).set("title", label).add(glyph(path))
    }

    fn copied(&self, what: &str) -> bool {
        self.mood.is_some_and(|mood| mood.copied == Some(what))
    }

    fn tools<N>(&self) -> Option<Part<N>> {
        let mut tools: Vec<Part<N>> = Vec::new();
        let working = self.rich() && !self.good();
        if working && self.has("copy") {
            let done = self.copied("all");
            tools.push(self.tool(&self.says.say(if done { "copied" } else { "copy" }), if done { TICK } else { COPY }, Deed::Copy).when(done, "data-er-on", "").key("copy"));
        }
        if working && self.has("walk") && self.lines.iter().any(|line| line.one.field.is_some()) {
            tools.push(self.tool(&self.says.say("back"), UP, Deed::Walk(false)).key("back"));
            tools.push(self.tool(&self.says.say("next"), DOWN, Deed::Walk(true)).key("next"));
        }
        if self.folds() && !self.good() {
            tools.push(part("span", "ot-er-chev").set("aria-hidden", "true").key("fold").add(Kid::Draw(format!("<svg class=\"ot-er-i ot-er-turned\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"{DOWN}\"/></svg>"))));
        }
        if self.rich() && self.has("close") {
            tools.push(self.tool(&self.says.say("close"), CROSS, Deed::Close).key("close"));
        }
        (!tools.is_empty()).then(|| part("div", "ot-er-tools").key("tools").all(tools))
    }

    fn send<N>(&self) -> Option<Part<N>> {
        (self.good() && self.p.onsend.is_some()).then(|| press("ot-er-send", Deed::Send).key("send").add(glyph(SEND)).say(self.says.say("send")))
    }

    fn head<N>(&self, art: Option<N>) -> Part<N> {
        let good = self.good();
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.p.level, 2)) - 1];
        let title = part(tag, crate::tw("ot-er-title", self.p.title_class.as_deref())).set("id", format!("{}-title", self.id)).key(if good { "good" } else { "title" }).say(self.title());
        let sub = self.sub().map(|text| part("p", crate::tw("ot-er-sub", self.p.text_class.as_deref())).key(if good { "good-sub" } else { "sub" }).say(text));
        let folds = self.folds() && !good;
        let head = part(if folds { "summary" } else { "div" }, crate::tw("ot-er-head", self.p.head_class.as_deref())).key("head");
        let lead = match (self.lay, art) {
            ("terminal", _) => Kid::from(part("span", "ot-er-dots").set("aria-hidden", "true").key("dots").add(part("i", "")).add(part("i", "")).add(part("i", ""))),
            (_, Some(art)) => Kid::Own(art),
            ("card", None) if !good => Kid::from(self.sketch()),
            _ => Kid::from(self.lead()),
        };
        head.add(lead).add(part("div", "ot-er-top").key("top").add(title).all(sub)).all(self.send()).all(self.tools())
    }

    fn sketch<N>(&self) -> Part<N> {
        part("span", "ot-er-art").set("aria-hidden", "true").key("art").all(self.counted().take(6).enumerate().map(|(at, line)| part("span", "ot-er-bit").key(at.to_string()).when(line.fixed || line.kept, "data-er-fixed", "")))
    }

    fn mark<N>(&self, line: &Line) -> Part<N> {
        let mark = part("span", crate::tw("ot-er-mark", self.p.mark_class.as_deref())).set("aria-hidden", "true");
        if line.one.has("busy") && !line.fixed {
            return mark.add(Kid::Draw(format!("<svg class=\"ot-er-i ot-er-spin\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"{WHEEL}\"/></svg>")));
        }
        if let Some(icon) = line.one.icon.as_ref().filter(|_| !line.fixed) {
            return mark.add(self.drawn(icon));
        }
        let ticks = if self.rich() || self.has("native") { format!("<path class=\"ot-er-v\" d=\"{TICK}\"/>") } else { String::new() };
        mark.add(signed(line.one.sign(), &ticks))
    }

    fn tags<N>(&self, one: &ToFix, placed: bool) -> Vec<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        if !placed {
            for (key, text) in [("step", one.step.as_ref()), ("row", one.row.as_ref()), ("column", one.column.as_ref())] {
                out.extend(text.map(|text| part("span", "ot-er-tag").say(labelled(&self.says, key, text))));
            }
        }
        out.extend(one.file.as_ref().map(|file| part("span", "ot-er-tag").say(file.clone())));
        out.extend(one.code.as_ref().map(|code| part("span", "ot-er-tag").set("data-er-code", "").say(code.clone())));
        if one.times > 1 {
            out.push(part("span", "ot-er-tag").say(format!("\u{d7}{}", one.times)));
        }
        out
    }

    fn value<N>(&self, one: &ToFix) -> Option<Part<N>> {
        one.shown().map(|value| {
            let short = clipped(&value);
            let cut = short != value || self.lay == "table" && value.chars().count() > 12;
            part("code", "ot-er-val").when(cut, "title", &value).say(short)
        })
    }

    fn how<N>(&self, one: &ToFix) -> Option<Part<N>> {
        one.how.as_ref().map(|how| part("span", "ot-er-how").add(glyph(TURN)).add(part("span", "").say(how.clone())))
    }

    fn arrow<N>(&self) -> Part<N> {
        part("span", "ot-er-arrow").set("aria-hidden", "true").add(part("span", "").say(self.says.say("fix"))).add(glyph(ARROW))
    }

    fn link<N>(&self, line: &Line, class: &str) -> Part<N> {
        let one = &line.one;
        let class = crate::tw(class, self.p.item_class.as_deref());
        match &one.field {
            Some(_) if line.fixed => part("a", class),
            Some(field) => {
                let bare = self.mood.is_some_and(|mood| mood.bare && mood.to.as_ref() == Some(&line.key));
                part("a", class).put("href", (!bare).then(|| format!("#{field}"))).on("click", Act::Fault(Deed::Jump(line.key.clone())))
            }
            None => part("div", class),
        }
    }

    fn words<N>(&self, line: &Line, grouped: bool) -> Part<N> {
        let one = &line.one;
        let compact = self.lay == "line";
        let (first, class) = if one.name.is_empty() { (&one.text, "ot-er-lone") } else { (&one.name, "ot-er-name") };
        let words = part("span", "ot-er-words").add(part("span", class).say(first.clone()).all(if compact { Vec::new() } else { self.tags(one, grouped) }));
        if compact {
            return words;
        }
        let text = (!one.name.is_empty() && !one.text.is_empty()).then(|| one.text.clone());
        let value = self.value(one);
        let told = (text.is_some() || value.is_some()).then(|| {
            let gap = text.is_some() && value.is_some();
            part("span", "ot-er-text").all(text.map(Kid::Text)).all(gap.then(|| Kid::Text(" ".into()))).all(value)
        });
        words.all(told).all(self.how(one))
    }

    fn cells<N>(&self, line: &Line, go: Part<N>) -> Part<N> {
        let one = &line.one;
        let rows = self.lines.iter().any(|line| line.one.row.is_some());
        let place = one.column.clone().or_else(|| Some(one.name.clone()).filter(|name| !name.is_empty())).unwrap_or_default();
        go.when(!rows, "data-er-flat", "")
            .all(rows.then(|| part("span", "ot-er-num").say(one.row.clone().unwrap_or_default())))
            .add(part("span", "ot-er-cell ot-er-name").say(place))
            .add(part("span", "ot-er-cell").all(self.value(one)))
            .add(part("span", "ot-er-cell").add(part("span", "ot-er-text").say(one.text.clone())).all(self.tags(&ToFix { row: None, column: None, ..one.clone() }, false)).all(self.how(one)))
    }

    fn output<N>(&self, line: &Line) -> Part<N> {
        let one = &line.one;
        let kind = match one.weight {
            Weight::Error => "error",
            Weight::Warning => "warning",
            Weight::Hint => "note",
        };
        let code = one.code.as_ref().map(|code| format!("[{code}]")).unwrap_or_default();
        let mut out = self.link(line, "ot-er-out").add(part("span", "").add(part("b", "").say(format!("{kind}{code}"))).say(": ").add(part("strong", "").say(one.head())));
        let place: Vec<String> = [one.file.clone(), one.step.as_ref().map(|step| labelled(&self.says, "step", step)), one.row.as_ref().map(|row| labelled(&self.says, "row", row)), one.column.clone(), one.field.as_ref().map(|field| format!("#{field}"))]
            .into_iter()
            .flatten()
            .collect();
        if !place.is_empty() {
            out = out.add(part("span", "").say("  ").add(part("em", "").say("-->")).say(format!(" {}", place.join(":"))));
        }
        if let Some(value) = one.shown() {
            let value = clipped(&value);
            let carets = "^".repeat(value.chars().count().clamp(1, LONG));
            out = out.add(part("span", "").say("   ").add(part("em", "").say("|")).say(format!("  {value}"))).add(part("span", "").set("aria-hidden", "true").say("   ").add(part("em", "").say("|")).say("  ").add(part("u", "").say(carets)));
        }
        if let Some(how) = &one.how {
            out = out.add(part("span", "").say("   ").add(part("em", "").say("=")).say(" ").add(part("q", "").say("help")).say(format!(": {how}")));
        }
        out
    }

    fn cure<N>(&self, line: &Line, at: usize, cure: &Cure) -> Part<N> {
        press("ot-er-btn", Deed::Cure(line.key.clone(), at)).set("data-er-kind", "fix").add(glyph(WAND)).add(part("span", "").say(cure.label.clone()))
    }

    fn extra<N>(&self, line: &Line) -> Option<(Part<N>, bool)> {
        let one = &line.one;
        if self.lay == "line" {
            return None;
        }
        let mut kids: Vec<Part<N>> = Vec::new();
        if !one.rules.is_empty() {
            kids.push(part("ul", "ot-er-rules").all(one.rules.iter().map(|(text, met)| {
                part("li", "ot-er-rule").when(*met, "data-er-met", "").add(glyph(TICK)).add(part("span", "").say(text.clone()))
            })));
        }
        if let Some((mine, theirs)) = &one.sides {
            let live = self.p.onkeep.is_some();
            let side = |key: &str, text: &str, ours: bool| {
                let face = if live { press("ot-er-side", Deed::Side(line.key.clone(), ours)) } else { part("span", "ot-er-side") };
                face.add(part("small", "").say(self.says.say(key))).say(text)
            };
            kids.push(part("div", "ot-er-sides").add(side("mine", mine, true)).add(side("theirs", theirs, false)));
        }
        let short = kids.is_empty() && one.how.is_none();
        kids.extend(one.cures.iter().enumerate().map(|(at, cure)| self.cure(line, at, cure)));
        if let Some((label, href)) = &one.link {
            kids.push(part("a", "ot-er-btn").set("data-er-kind", "quiet").set("href", href.clone()).say(label.clone()));
        }
        if self.rich() && one.has("skippable") && one.weight != Weight::Error {
            let kept = line.kept;
            kids.push(press("ot-er-btn", Deed::Keep(line.key.clone())).set("data-er-kind", if kept { "kept" } else { "quiet" }).set("aria-pressed", if kept { "true" } else { "false" }).all(kept.then(|| glyph(TICK))).say(self.says.say(if kept { "kept" } else { "keep" })));
        }
        (!kids.is_empty()).then(|| (part("div", "ot-er-extra").all(kids), short))
    }

    fn row<N>(&self, at: usize, line: &Line, grouped: bool) -> Part<N> {
        let one = &line.one;
        let inner = match self.lay {
            "terminal" => self.output(line),
            "table" => {
                let go = self.cells(line, self.link(line, "ot-er-go"));
                if one.field.is_some() { go.add(self.arrow()) } else { go }
            }
            _ => {
                let go = self.link(line, "ot-er-go").add(self.mark(line)).add(self.words(line, grouped));
                if one.field.is_some() && one.cures.is_empty() && self.lay != "line" { go.add(self.arrow()) } else { go }
            }
        };
        let mends = self.rich() && self.lines.iter().any(|line| !line.one.cures.is_empty() || line.one.sides.is_some());
        let inner = inner.put("id", mends.then(|| format!("{}-line-{at}", self.id))).when(mends && one.field.is_none(), "tabindex", "-1");
        let extra = self.extra(line);
        let short = extra.as_ref().is_some_and(|(_, short)| *short);
        let body = part("div", "ot-er-in").when(short, "data-er-short", "").add(inner).all(extra.map(|(extra, _)| extra));
        part("li", "ot-er-row")
            .set("data-er-k", at.to_string())
            .key(format!("{}-{}", self.past.round, line.key))
            .put("data-er-w", small(one.weight))
            .when(line.fixed, "data-er-fixed", "")
            .when(line.kept, "data-er-kept", "")
            .add(if self.rich() { part("div", "ot-er-fit").add(body) } else { body })
    }

    fn list<N>(&self, rows: Vec<Part<N>>) -> Part<N> {
        part("ul", crate::tw("ot-er-list", self.p.list_class.as_deref())).key("list").all(rows)
    }

    fn groups<N>(&self, seen: &[(usize, &Line)]) -> Vec<Part<N>> {
        let name = |line: &Line| match (&line.one.step, &line.one.section) {
            (Some(step), Some(section)) => format!("{} \u{b7} {section}", labelled(&self.says, "step", step)),
            (Some(step), None) => labelled(&self.says, "step", step),
            (None, Some(section)) => section.clone(),
            _ => self.says.say("other"),
        };
        let mut all: Vec<(String, Vec<(usize, &Line)>)> = Vec::new();
        for (at, line) in seen {
            let name = name(line);
            match all.iter_mut().find(|(known, _)| *known == name) {
                Some((_, lines)) => lines.push((*at, line)),
                None => all.push((name, vec![(*at, line)])),
            }
        }
        all.into_iter()
            .map(|(name, lines)| {
                let left = lines.iter().filter(|(_, line)| !line.fixed && !line.kept).count();
                let chevron = Kid::Draw(format!("<svg class=\"ot-er-i ot-er-turned\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"{DOWN}\"/></svg>"));
                part("details", "ot-er-group")
                    .set("open", "")
                    .key(name.clone())
                    .when(left == 0, "data-er-done", "")
                    .add(part("summary", "ot-er-sum").add(chevron).add(part("span", "").say(name)).add(part("i", "ot-er-tally").say(if left == 0 { "\u{2713}".into() } else { left.to_string() })))
                    .add(self.list(lines.into_iter().map(|(at, line)| self.row(at, line, line.one.section.is_some() || line.one.row.is_none())).collect()))
            })
            .collect()
    }

    fn panel<N>(&self) -> Part<N> {
        let needle = self.mood.map(|mood| mood.find.trim().to_lowercase()).unwrap_or_default();
        let seen: Vec<(usize, &Line)> = self.lines.iter().enumerate().filter(|(_, line)| needle.is_empty() || line.one.hits(&needle)).collect();
        let cut = self.p.cut() + self.mood.map_or(0, |mood| mood.more);
        let shown = &seen[..seen.len().min(cut)];
        let find = (self.rich() && self.has("search")).then(|| {
            let label = self.says.say("search");
            let input = part("input", "ot-er-find")
                .set("id", format!("{}-find", self.id))
                .set("type", "search")
                .set("value", self.mood.map(|mood| mood.find.clone()).unwrap_or_default())
                .set("placeholder", label.clone())
                .set("aria-label", label)
                .set("autocomplete", "off")
                .on("input", Act::Fault(Deed::Find));
            part("div", "ot-er-look").key("find").add(glyph(LENS)).add(input)
        });
        let cols = (self.lay == "table" && !shown.is_empty()).then(|| {
            let rows = self.lines.iter().any(|line| line.one.row.is_some());
            let [value, problem] = self.says.heads();
            let names = rows.then(|| self.says.say("row")).into_iter().chain([self.says.say("column"), value, problem]);
            part("div", "ot-er-cols").key("cols").set("aria-hidden", "true").when(!rows, "data-er-flat", "").all(names.map(|name| part("span", "ot-er-cell").say(name)))
        });
        let none = (shown.is_empty() && !self.lines.is_empty()).then(|| part("p", "ot-er-none").key("none").say(self.says.say("none")));
        let grouped = self.has("group") && self.lay != "line";
        let body = if grouped { self.groups(shown) } else { vec![self.list(shown.iter().map(|(at, line)| self.row(*at, line, false)).collect())] };
        let over = seen.len() - shown.len();
        let more = (over > 0).then(|| {
            if self.rich() {
                return press("ot-er-next", Deed::More).key("more").say(self.says.count("more", over.min(40), 0)).add(glyph(DOWN));
            }
            part("details", "ot-er-rest")
                .key("more")
                .add(part("summary", "").say(self.says.count("more", over, 0)).add(glyph(DOWN)))
                .add(self.list(seen[shown.len()..].iter().map(|(at, line)| self.row(*at, line, false)).collect()))
        });
        let end = (self.lay == "terminal").then(|| {
            let left = self.left();
            part("p", "ot-er-end").key("end").say(if left == 0 { self.says.say("done") } else { self.says.count("count", left, left) })
        });
        part("div", "ot-er-panel").key("panel").all(find).all(cols).all(none).all(body).all(more).all(end)
    }

    fn foot<N>(&self, actions: Option<N>, footer: Option<N>) -> Option<Part<N>> {
        let request = self.p.request.as_ref().filter(|_| self.rich()).map(|request| {
            let done = self.copied("request");
            let label = self.says.say(if done { "copied" } else { "copy" });
            part("span", "ot-er-req")
                .say(self.says.say("request"))
                .add(part("code", "").say(request.clone()))
                .add(press("ot-er-tool", Deed::Request).set("aria-label", label.clone()).set("title", label).when(done, "data-er-on", "").add(glyph(if done { TICK } else { COPY })))
        });
        let mut ends: Vec<Kid<N>> = Vec::new();
        if self.rich() && self.p.save.is_some() {
            ends.push(press("ot-er-btn", Deed::Save).add(glyph(DISK)).say(self.says.say("save")).into());
        }
        if self.rich() && self.has("fix_all") && self.lines.iter().any(|line| (!line.fixed || self.good()) && !line.one.cures.is_empty()) {
            ends.push(press("ot-er-btn", Deed::CureAll).set("data-er-kind", "fix").add(glyph(WAND)).say(self.says.say("fix_all")).into());
        }
        if self.rich() && self.p.onretry.is_some() {
            let left = self.p.left.unwrap_or_default();
            let text = if left > 0 { self.says.after(left) } else { self.says.say("retry") };
            ends.push(press("ot-er-btn ot-er-retry", Deed::Retry).key("retry").when(left > 0, "aria-disabled", "true").when(left > 0, "data-er-wait", "").add(glyph(AGAIN)).say(text).into());
        } else if let Some(left) = self.p.left.filter(|left| *left > 0) {
            ends.push(part("span", "").set("role", "timer").say(clock(left)).into());
        }
        ends.extend(actions.map(Kid::Own));
        let ends = (!ends.is_empty()).then(|| part("div", "ot-er-ends").key("ends").all(ends));
        if request.is_none() && ends.is_none() && footer.is_none() {
            return None;
        }
        Some(part("div", crate::tw("ot-er-foot", self.p.foot_class.as_deref())).key("foot").all(request).all(footer.map(Kid::Own)).all(ends))
    }

    fn note<N>(&self) -> Option<Part<N>> {
        let away = self.p.away.unwrap_or_default();
        let back = self.past.back && !self.good();
        (away || back).then(|| {
            part("p", "ot-er-note")
                .set("role", "status")
                .key(if away { "away" } else { "back" })
                .when(!away, "data-er-on", "")
                .add(glyph(if away { sign::path("offline") } else { TICK }))
                .add(part("span", "").say(self.says.say(if away { "offline" } else { "online" })))
        })
    }

    fn ids(&self) -> Vec<(usize, &str)> {
        self.lines.iter().enumerate().filter_map(|(at, line)| line.one.field.as_deref().map(|field| (at, field))).take(SPOTS).collect()
    }

    fn sheet(&self, foot: bool, tools: bool) -> String {
        let p = self.p;
        let any = |test: fn(&ToFix) -> bool| self.lines.iter().any(|line| test(&line.one));
        let numbered = self.numbered() || self.good();
        let mut wants = vec!["base"];
        let mut want = |on: bool, name: &'static str| if on { wants.push(name) };
        want(numbered || self.rich(), "ring");
        want(!self.numbered(), "tile");
        want(any(|one| one.field.is_some()), "go");
        want(any(|one| [&one.value, &one.how, &one.step, &one.row, &one.column, &one.file, &one.code].into_iter().any(Option::is_some) || one.times > 1), "parts");
        want(foot || any(|one| !one.cures.is_empty() || !one.rules.is_empty() || one.sides.is_some() || one.link.is_some() || one.has("skippable")), "more");
        want(any(|one| !one.rules.is_empty()), "rules");
        want(any(|one| one.sides.is_some()), "sides");
        want(self.busy() || any(|one| one.has("busy")), "busy");
        want(tools || foot, "tools");
        want(foot, "foot");
        want(p.away.is_some(), "note");
        want(self.has("search"), "find");
        want(self.lines.len() > p.cut(), "rest");
        want(self.has("group"), "group");
        want(self.folds() || self.has("group"), "fold");
        want(self.has("center"), "mid");
        want(self.rich(), "live");
        want(self.rich(), "moves");
        want(self.has("native") && !self.rich(), "native");
        want(any(|one| one.weight != Weight::Error), "weights");
        want(p.wait.is_some() || p.left.is_some(), "wait");
        want(self.rich() && self.has("walk"), "walk");
        want(self.lay != "box", self.lay);
        match self.paint() {
            Some("outline") => want(true, "paint-outline"),
            Some("dashed") => want(true, "paint-dashed"),
            Some("ghost" | "link") => want(true, "paint-ghost"),
            Some("solid") => want(true, "paint-solid"),
            Some(_) => want(true, "paint-rest"),
            None => {}
        }
        want(true, "calm");
        let (_, code, hue) = css::tone(self.color(), p.color.as_deref());
        let mut extra = hue;
        extra += &p.round().map(css::round).unwrap_or_default();
        extra += &css::size(p.look.pick(["xs", "sm", "md", "lg", "xl"]));
        if self.rich() {
            extra += &css::digits();
        }
        let room = p.headroom.map(Num::get).filter(|room| room.is_finite() && *room >= 0.0).map_or(6.0, |room| room / 16.0);
        let ids = self.ids();
        let names: Vec<&str> = ids.iter().map(|(_, id)| *id).collect();
        let over = matches!(self.lay, "float" | "sheet");
        let below = if over { 8.0 } else { 5.0 };
        let mut own = if over { css::duck(self.id, &names, self.lay == "float", self.has("inside")) } else { String::new() };
        if self.rich() {
            let host = self.host();
            own += &css::eyes(&host, &ids);
            if !over && self.lay != "rail" {
                own += &css::hold(&host, &names);
            }
        } else if self.has("native") {
            own += &css::native(self.id, &ids);
        }
        let own = if own.is_empty() { own } else { css::layered(&own) };
        let tail = own + &if self.rich() { css::margins(&names, room, below) } else { css::hop(&names, &code, room, below) };
        format!("{}{}{tail}", css::sheet(&wants, p.skin()), css::layered(&extra))
    }

    fn host(&self) -> String {
        format!("{}-all", self.id)
    }

    fn body<N>(&self, extra: Extra<N>) -> Part<N> {
        let p = self.p;
        let good = self.good();
        let (name, ..) = css::tone(self.color(), p.color.as_deref());
        let mixes = if self.night() { css::NIGHT } else if self.day() { css::DAY } else { css::MIXES };
        let late = self.rich() && self.past.late;
        let mut root = part("div", p.look.finish(&cx(&["ot-er", mixes])))
            .set("id", self.id)
            .set("role", if self.rich() { "group" } else { "alert" })
            .set("tabindex", "-1")
            .set("aria-labelledby", format!("{}-title", self.id))
            .when(self.gone() && !(good && self.past.gone), "hidden", "")
            .when(good && self.past.gone, "data-er-gone", "")
            .when(self.busy(), "aria-busy", "true")
            .put("lang", p.lang.clone())
            .put("dir", self.says.dir().map(Into::into))
            .set("data-er-hue", name)
            .put("data-er-lay", (self.lay != "box").then(|| self.lay.into()))
            .put("data-er-skin", p.skin().map(Into::into))
            .put("data-er-paint", self.paint().map(Into::into))
            .put("data-er-size", p.look.sized.then(|| p.look.size.name().into()))
            .put("data-er-round", p.round().map(Into::into))
            .when(self.has("center"), "data-er-mid", "")
            .when(self.has("inside"), "data-er-inside", "")
            .when(self.has("still"), "data-er-still", "")
            .when(self.rich(), "data-er-live", "")
            .when(good, "data-er-good", "")
            .when(good && !self.has("still") && !self.lines.iter().any(|line| line.kept), "data-er-shut", "")
            .put("data-er-late", late.then(|| if self.past.came % 2 == 0 { "a".into() } else { "b".into() }));
        let tools = self.tools::<N>().is_some();
        let kids = (!extra.kids.is_empty()).then(|| part("div", "ot-er-own").key("own").all(extra.kids.into_iter().map(Kid::Own)));
        let foot = self.foot(extra.actions, extra.footer);
        let sheet = self.sheet(foot.is_some() || kids.is_some(), tools);
        let (head, note, panel) = (self.head(extra.art), self.note(), self.panel());
        root = root.all((self.lay == "sheet").then(|| part("i", "ot-er-grip").set("aria-hidden", "true").key("grip")));
        root = if self.folds() && !good {
            root.add(part("details", "ot-er-fold").key("folds").when(!self.has("folded"), "open", "").add(head).all(note).add(panel).all(kids).all(foot))
        } else {
            root.add(head).all(note).add(panel).all(kids).all(foot)
        };
        if self.has("native") && !self.rich() && self.numbered() {
            root = root.add(part("b", "ot-er-nat ot-er-pre").set("aria-hidden", "true"));
        }
        root.main = true;
        root.add(part("style", "").key("sheet").add(Kid::Text(sheet)))
    }

    fn told(&self) -> String {
        if self.gone() {
            return String::new();
        }
        if self.good() {
            return format!("{}. {}", self.says.say("done"), self.says.say("done_text"));
        }
        let (left, all) = (self.left(), self.counted().count());
        if !self.past.last.is_empty() && left > 0 {
            return format!("{}: {}. {}", self.says.say("fixed"), self.past.last, self.says.count("left", left, all));
        }
        match self.lines.iter().find(|line| !line.fixed && !line.kept) {
            Some(line) if self.past.late => format!("{}. {}. {}: {}", self.title(), self.says.count("count", left, all), self.says.say("first"), line.one.told()),
            _ => String::new(),
        }
    }

    fn walker<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let good = self.good();
        if !self.has("walk") || self.gone() || mood.now.is_none() || mood.quit == Some(self.past.came) || (good && self.p.onsend.is_none() && self.has("still")) {
            return None;
        }
        let all = self.counted().count();
        let at = mood.now.as_ref().and_then(|now| self.counted().position(|line| line.key == *now));
        let line = at.and_then(|at| self.counted().nth(at));
        let name = match line {
            _ if good => self.says.say("done"),
            Some(line) if line.fixed => format!("{}: {}", self.says.say("fixed"), if line.one.name.is_empty() { &line.one.text } else { &line.one.name }),
            Some(line) if line.one.name.is_empty() => line.one.text.clone(),
            Some(line) => line.one.name.clone(),
            None => self.title(),
        };
        let below = if good { self.cheer().unwrap_or_default() } else { at.map(|at| self.says.count("walk", at + 1, all)).unwrap_or_default() };
        let below = match line {
            Some(line) if !good && !line.fixed && !line.one.name.is_empty() && !line.one.text.is_empty() => format!("{below} \u{b7} {}", line.one.text),
            _ => below,
        };
        let mut pill = part("div", crate::tw("ot-er-pill", self.p.bar_class.as_deref()))
            .set("role", "group")
            .set("aria-label", self.title())
            .add(self.ring())
            .add(part("div", "ot-er-at").key("at").add(part("b", "").say(name)).all((!below.is_empty()).then(|| part("small", "").say(below))));
        if good {
            pill = pill.all(self.send());
        } else {
            let fixed = line.is_some_and(|line| line.fixed);
            pill = pill.add(self.tool(&self.says.say("back"), UP, Deed::Walk(false)).key("back"));
            pill = if fixed {
                pill.add(press("ot-er-tool ot-er-step", Deed::Walk(true)).key("onward").say(self.says.say("next")).add(glyph(DOWN)))
            } else {
                pill.add(self.tool(&self.says.say("next"), DOWN, Deed::Walk(true)).key("next"))
            };
        }
        Some(part("div", "ot-er-bar").key("bar").set("data-er-hue", css::tone(self.color(), self.p.color.as_deref()).0).add(pill.add(self.tool(&self.says.say("close"), CROSS, Deed::Quit).key("quit"))))
    }
}

pub(super) fn light<N>(p: Errors<()>, extra: Extra<N>, id: &str) -> Part<N> {
    let lines = keyed(p.items.clone().unwrap_or_default().0).into_iter().map(|(key, one)| Line { key, one, fixed: false, kept: false }).collect();
    View { p: &p, id, says: p.says(), lines, lay: p.lay(), mood: None, past: Past::default() }.body(extra)
}

pub(super) fn rich<N>(p: &Errors<()>, id: &str, mood: &Mood, kept: &[String], extra: Extra<N>) -> Part<N> {
    let past = p.past.clone().unwrap_or_default();
    let lines = past.rows.iter().map(|seen| Line { key: seen.key.clone(), one: seen.one.clone(), fixed: seen.fixed, kept: kept.contains(&seen.key) }).collect();
    let mut view = View { p, id, says: p.says(), lines, lay: p.lay(), mood: Some(mood), past };
    if view.settled() {
        view.lines.clear();
    }
    let host = view.host();
    let eyes = part("div", "ot-er-eyes").key("eyes").set("aria-hidden", "true").all(view.ids().into_iter().map(|(at, _)| {
        let key = view.lines[at].key.clone();
        part("i", "ot-er-eye").set("data-er-k", at.to_string()).key(format!("{}-{key}", view.past.round)).on("animationstart", Act::Fault(Deed::Here(key)))
    }));
    let (_, code, _) = css::tone(view.color(), p.color.as_deref());
    let field = mood.to.as_ref().and_then(|to| view.lines.iter().find(|line| line.key == *to)).and_then(|line| line.one.field.as_deref());
    let mut small = field.map(|field| css::leap(&host, field, &code, mood.beat)).unwrap_or_default();
    if p.left.is_some_and(|left| left > 0) {
        small += &css::fill(&host, p.wait.map(Num::get).filter(|wait| wait.is_finite()).map_or(30, |wait| wait.clamp(1.0, 86_400.0) as u32));
    }
    part("div", "ot-er-host")
        .set("id", host)
        .add(view.body(extra).key("box"))
        .all((!p.has("quiet")).then(|| part("p", "ot-er-said").key("said").set("role", "status").say(view.told())))
        .add(eyes)
        .all(view.walker(mood))
        .all((!small.is_empty()).then(|| part("style", "").key("leap").add(Kid::Text(small))))
}
