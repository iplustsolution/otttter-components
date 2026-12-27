use super::super::{part, Kid, Part};
use super::{css, Ink};
use crate::kit::entry::Tell;
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::text::level_of;
use crate::kit::{cx, short_hash, Feature, MUTED};
use crate::{icons, Color, Look, Maybe, Num, Size, Strs, Visual};

const LAYOUTS: [&str; 13] = ["bento", "tabs", "accordion", "scroll", "alternate", "list", "timeline", "compare", "carousel", "marquee", "connected", "orbit", "grid"];
const PASSED: [&str; 26] = [
    "center", "inline", "boxed", "minimal", "tile", "duotone", "ring", "float", "draw", "blob", "beam", "spot", "tilt", "live", "view", "reverse", "locked", "neon", "aurora", "clay", "crystal", "holo",
    "terminal", "sketch", "metal", "paper",
];
const LEVELS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const PAIRS: [&[usize]; 4] = [&[4, 2], &[2, 2, 2], &[2, 4], &[3, 3]];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Perk {
    pub title: String,
    pub key: Option<String>,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub hover_icon: Option<Visual>,
    pub eyebrow: Option<String>,
    pub badge: Option<String>,
    pub status: Option<String>,
    pub number: Option<String>,
    pub stat: Option<String>,
    pub stat_text: Option<String>,
    pub shortcut: Option<String>,
    pub tip: Option<String>,
    pub cta: Option<String>,
    pub href: Option<String>,
    pub scene: Option<String>,
    pub mock: Option<String>,
    pub address: Option<String>,
    pub image: Option<String>,
    pub alt: Option<String>,
    pub video: Option<String>,
    pub poster: Option<String>,
    pub code: Option<String>,
    pub quote: Option<String>,
    pub by: Option<String>,
    pub points: Vec<String>,
    pub tags: Vec<String>,
    pub cells: Vec<String>,
    pub talk: Vec<(String, String)>,
    pub color: Option<Color>,
    pub span: Option<f64>,
    pub rows: Option<f64>,
    pub words: Vec<&'static str>,
}

pub fn perk(title: impl Into<String>) -> Perk {
    Perk { title: title.into(), ..Perk::default() }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl Maybe) -> Self {
            self.$name = text.maybe();
            self
        }
    )*};
}

macro_rules! lists {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, all: impl Into<Strs>) -> Self {
            self.$name = all.into().0;
            self
        }
    )*};
}

macro_rules! marks {
    ($($name:ident)*) => {$(
        pub fn $name(mut self) -> Self {
            self.words.push(stringify!($name));
            self
        }
    )*};
}

impl Perk {
    texts!(key text eyebrow badge status number stat stat_text shortcut tip cta href scene mock address image alt video poster code quote by);
    lists!(points tags cells);
    marks!(soon locked live tile center split reverse spot tilt beam neon aurora clay crystal holo terminal sketch metal paper);

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn hover_icon(mut self, icon: impl Into<Visual>) -> Self {
        self.hover_icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn talk(mut self, talk: impl Into<Texts>) -> Self {
        self.talk = talk.into().0;
        self
    }

    pub fn span(mut self, span: impl Into<Num>) -> Self {
        self.span = Some(span.into().get()).filter(|span| span.is_finite());
        self
    }

    pub fn rows(mut self, rows: impl Into<Num>) -> Self {
        self.rows = Some(rows.into().get()).filter(|rows| rows.is_finite());
        self
    }

    pub fn id(&self) -> String {
        self.key.clone().unwrap_or_else(|| self.title.clone())
    }

    fn feature<N>(self, look: &Look, level: u8, demo: Option<N>) -> Feature<N> {
        let some = |all: Vec<String>| (!all.is_empty()).then_some(Strs(all));
        let mut own = Look { id: None, class: None, words: look.words.iter().copied().filter(|word| PASSED.contains(word)).collect(), ..look.clone() };
        own.color = self.color.or(own.color);
        own.words.extend(self.words);
        Feature {
            look: own,
            nested: Some(true),
            level: Some(Num(f64::from(level))),
            title: Some(self.title),
            text: self.text,
            icon: self.icon,
            hover_icon: self.hover_icon,
            eyebrow: self.eyebrow,
            badge: self.badge,
            status: self.status,
            number: self.number,
            stat: self.stat,
            stat_text: self.stat_text,
            shortcut: self.shortcut,
            tip: self.tip,
            cta: self.cta,
            href: self.href,
            scene: self.scene,
            mock: self.mock,
            address: self.address,
            image: self.image,
            alt: self.alt,
            video: self.video,
            poster: self.poster,
            code: self.code,
            quote: self.quote,
            by: self.by,
            points: some(self.points),
            tags: some(self.tags),
            talk: (!self.talk.is_empty()).then_some(Texts(self.talk)),
            demo,
            ..Feature::default()
        }
    }
}

impl From<&str> for Perk {
    fn from(title: &str) -> Perk {
        perk(title)
    }
}

impl From<String> for Perk {
    fn from(title: String) -> Perk {
        perk(title)
    }
}

impl<A: Into<String>, B: Maybe> From<(A, B)> for Perk {
    fn from((title, text): (A, B)) -> Perk {
        perk(title).text(text)
    }
}

impl<I: Into<Visual>, A: Into<String>, B: Maybe> From<(I, A, B)> for Perk {
    fn from((icon, title, text): (I, A, B)) -> Perk {
        perk(title).text(text).icon(icon)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Perks(pub Vec<Perk>);

impl<P: Into<Perk>> From<Vec<P>> for Perks {
    fn from(all: Vec<P>) -> Perks {
        Perks(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Perk>, const N: usize> From<[P; N]> for Perks {
    fn from(all: [P; N]) -> Perks {
        Perks(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Perk> + Clone> From<&[P]> for Perks {
    fn from(all: &[P]) -> Perks {
        Perks(all.iter().cloned().map(Into::into).collect())
    }
}

impl<P: Into<Perk> + Clone> From<&Vec<P>> for Perks {
    fn from(all: &Vec<P>) -> Perks {
        Perks::from(all.as_slice())
    }
}

props! {
    Features [
        "grid", "bento", "list", "alternate", "tabs", "accordion", "scroll", "carousel", "marquee", "timeline", "compare", "orbit", "connected",
        "side", "autoplay", "lined", "highlight", "focus", "stagger", "backwards", "box_scroll",
        "center", "inline", "boxed", "minimal", "tile", "duotone", "ring", "float", "draw", "blob", "beam", "spot", "tilt", "live", "view", "reverse", "locked",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"
    ] {
        items: Perks,
        title: String,
        text: String,
        eyebrow: String,
        level: Num,
        label: String,
        name: String,
        min: Num,
        gap: Num,
        tall: Num,
        cols: Num,
        seconds: Num,
        autoplay: Num,
        open: Num,
        hub: Visual,
        against: Strs,
        item_class: String,
        list_class: String,
        title_class: String,
        text_class: String,
        value: String,
        change: Tell,
    }
}

fn number(value: Option<Num>) -> Option<f64> {
    value.map(Num::get).filter(|value| value.is_finite() && *value > 0.0)
}

pub fn spans(count: usize) -> Vec<usize> {
    let (mut out, mut turn) = (Vec::new(), 0);
    while out.len() < count {
        let left = count - out.len();
        let row: &[usize] = match left {
            1 => &[6],
            3 if turn > 0 => PAIRS[1],
            _ if left == 2 || left == 3 || left == 4 => PAIRS[if turn % 2 == 0 { 0 } else { 2 }],
            _ => PAIRS[turn % PAIRS.len()],
        };
        out.extend_from_slice(row);
        turn += 1;
    }
    out
}

impl<N> Features<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn layout(&self) -> &'static str {
        LAYOUTS.into_iter().find(|layout| self.has(layout)).unwrap_or("grid")
    }

    pub fn names(&self) -> Vec<String> {
        self.items.iter().flat_map(|items| &items.0).map(Perk::id).collect()
    }

    pub fn first(&self) -> String {
        let names = self.names();
        let at = self.open.map_or(0, |open| open.get().max(0.0) as usize);
        self.value.clone().or_else(|| names.get(at).or_else(|| names.first()).cloned()).unwrap_or_default()
    }

    pub fn after(&self, now: &str) -> String {
        let names = self.names();
        let at = names.iter().position(|name| name == now).map_or(0, |at| at + 1);
        names.get(at).or_else(|| names.first()).cloned().unwrap_or_default()
    }

    fn paced(&self) -> Option<f64> {
        number(self.autoplay).or_else(|| self.has("autoplay").then_some(6.0))
    }
}

impl<N: From<String>> Features<N> {
    fn intro(&mut self, level: u8) -> Option<Part<N>> {
        let (eyebrow, title, text) = (self.eyebrow.take(), self.title.take(), self.text.take());
        if eyebrow.is_none() && title.is_none() && text.is_none() {
            return None;
        }
        let words = crate::tw(&cx(&["text-base leading-relaxed", MUTED]), self.text_class.as_deref());
        let intro = part("div", "ot-ft-intro")
            .when(!self.has("side") && !matches!(self.layout(), "list" | "timeline" | "scroll" | "alternate" | "carousel"), "data-ft-mid", "")
            .all(eyebrow.map(|text| part("p", "ot-ft-kick").say(text)))
            .all(title.map(|text| part(LEVELS[usize::from(level) - 1], self.title_class.clone().unwrap_or_default()).say(text)))
            .all(text.map(|text| part("p", words).say(text)));
        Some(intro)
    }

    fn cards(&self, items: Vec<Perk>, demos: Vec<N>, layout: &str, level: u8, ink: &mut Ink) -> Vec<Part<N>> {
        let (many, usual) = (items.len(), spans(items.len()));
        let mut demos = demos.into_iter();
        let halves = items.iter().enumerate().filter(|(at, item)| item.span.map_or(usual[*at], |span| span as usize) != 6).count();
        let mut half = 0;
        let mut out = Vec::new();
        for (at, item) in items.into_iter().enumerate() {
            let span = item.span.map_or(usual[at], |span| (span as usize).clamp(2, 6));
            let rows = item.rows;
            let mut one = item.feature(&self.look, level, demos.next());
            one.look.class = self.item_class.clone();
            let staged = one.staged();
            match layout {
                "bento" => {
                    one.look.words.push("boxed");
                    if span == 6 && staged {
                        one.look.words.push("split");
                    }
                }
                "carousel" | "marquee" | "connected" => one.look.words.push("boxed"),
                "list" => one.look.words.push("inline"),
                "alternate" => {
                    if !one.look.sized {
                        one.look.size = Size::Xl;
                    }
                    one.look.words.push("split");
                    if at % 2 == 1 {
                        one.look.words.push("reverse");
                    }
                }
                _ => {}
            }
            if layout == "timeline" {
                let mark: Kid<N> = match (one.icon.take(), one.number.take()) {
                    (Some(icon), _) => Kid::from(icon),
                    (None, Some(number)) => Kid::Text(number),
                    (None, None) => Kid::Text((at + 1).to_string()),
                };
                out.push(part("li", "").add(part("span", "ot-ft-dot").set("aria-hidden", "true").add(mark)).add(one.inked(ink)));
                continue;
            }
            let mut row = part("li", "").add(one.inked(ink));
            if layout == "bento" {
                row = row.set("data-ft-span", span.to_string()).put("data-ft-rows", rows.map(|rows| rows.clamp(1.0, 2.0).to_string()));
                if span != 6 {
                    half += 1;
                    row = row.when(half == halves && halves % 2 == 1, "data-ft-odd", "");
                }
            }
            if layout == "connected" && at + 1 < many {
                row = row.add(part("span", "ot-ft-wire").set("aria-hidden", "true"));
            }
            out.push(row);
        }
        out
    }

    fn picker(&mut self, items: Vec<Perk>, demos: Vec<N>, level: u8, ink: &mut Ink) -> Part<N> {
        let fold = self.has("accordion");
        let side = fold || self.has("side");
        let now = self.first();
        let pace = self.paced();
        ink.want("tabs");
        if side {
            ink.want("side");
        }
        ink.rule(css::picks(items.len()));
        let name = self.name.clone().unwrap_or_else(|| format!("features-{}", short_hash(&items.iter().map(Perk::id).collect::<String>())));
        let mut demos = demos.into_iter();
        let (mut bar, mut stages) = (Vec::new(), Vec::new());
        for item in items {
            let key = item.id();
            let on = key == now;
            let input = part("input", "").set("type", "radio").set("name", name.clone()).set("value", key).set("data-ft-do", "pick").when(on, "checked", "");
            let pip = item.icon.clone().map(|icon| part("span", "ot-ft-pip").set("aria-hidden", "true").add(Kid::from(icon)));
            let badge = item.badge.clone().map(|badge| super::chip(badge, Look { color: Some(self.look.color.unwrap_or(Color::Primary)), variant: Some(crate::Variant::Soft), ..Look::default() }, false));
            let shown = part("span", if pip.is_some() { "ot-ft-called" } else { "ot-ft-called col-span-2" }).say(item.title.clone()).all(badge.filter(|_| side));
            let mut tab = part("label", "ot-ft-tab").add(input).all(pip).add(shown);
            if let Some(text) = item.text.clone().filter(|_| side) {
                tab = tab.add(part("span", "ot-ft-fold").add(part("span", "").say(text)));
            }
            if pace.is_some() {
                tab = tab.add(part("span", "ot-ft-run").set("aria-hidden", "true").add(part("i", "").set("data-ft-do", "next")));
            }
            bar.push(tab);
            let title = item.title.clone();
            let mut one = item.feature(&self.look, level, demos.next());
            one.look.words.retain(|word| !matches!(*word, "accordion" | "tabs"));
            one.look.class = self.item_class.clone();
            one.tall = self.tall.filter(|_| side);
            if side && one.staged() {
                one.icon = None;
                one.title = None;
                one.text = None;
                one.badge = None;
                one.eyebrow = None;
                if one.points.is_some() || one.cta.is_some() || one.stat.is_some() || one.quote.is_some() || one.tags.is_some() {
                    one.look.words.push("boxed");
                } else {
                    one.look.words.push("split");
                }
            } else {
                one.look.words.push("boxed");
                if one.staged() {
                    one.look.words.push("split");
                }
            }
            stages.push(one.inked(ink).set("role", "group").set("aria-label", title));
        }
        let mut list = part("div", "ot-ft-tablist").set("role", "radiogroup").set("aria-label", self.label.clone().unwrap_or_else(|| "Features".into())).all(bar);
        list = list.add(part("span", "ot-ft-slab").set("aria-hidden", "true"));
        let mut root = part("div", "ot-ft-tabs").when(side, "data-ft-side", "").when(fold, "data-ft-fold", "").add(list).add(part("div", "ot-ft-stages").all(stages));
        if let Some(pace) = pace {
            ink.rule(css::pace(pace, side));
            let hold = part("label", "ot-ft-hold")
                .add(part("input", "").set("type", "checkbox").set("aria-label", "Pause the tour"))
                .add(Kid::from(Visual::from(icons::pause())))
                .add(Kid::from(Visual::from(icons::play())));
            root = root.set("data-ft-pace", format!("{pace}").replace('.', "-")).add(hold);
        }
        root
    }

    fn story(&mut self, items: Vec<Perk>, demos: Vec<N>, level: u8, ink: &mut Ink) -> Part<N> {
        ink.want("scroll");
        let mut demos = demos.into_iter();
        let mut rows = Vec::new();
        for item in items {
            let mut one = item.feature(&self.look, level, demos.next());
            one.look.class = self.item_class.clone();
            one.look.words.push("live");
            if !one.look.sized {
                one.look.size = Size::Xl;
            }
            let color = one.look.color.unwrap_or(Color::Primary);
            let stage = one.stage(ink);
            let step = part("div", "ot-ft-step").add(one.inked(ink));
            rows.push(part("li", "").set("role", "listitem").add(step).all(stage.map(|stage| part("div", "ot-ft ot-ft-frame").set("data-ft-hue", hue(color)).set("data-ft-live", "").add(stage))));
        }
        rows.push(part("li", "ot-ft-thread").set("aria-hidden", "true").add(part("i", "")));
        let list = part("ol", "ot-ft-list").set("role", "list").set("data-ft-set", "scroll").all(rows);
        if !self.has("box_scroll") {
            return list;
        }
        let tall = number(self.tall).unwrap_or(480.0) / 16.0;
        let half = (tall / 2.0 - 2.0).clamp(6.0, 12.0);
        let vars = format!("--ft-tall:{tall}rem;--ft-screen:{tall}rem;--ft-step:{}rem;--ft-half:{half}rem", tall * 0.8);
        let key = short_hash(&vars);
        ink.rule(css::sizes(&key, &vars));
        part("div", "ot-ft-own").set("data-ft-key", key).set("tabindex", "0").set("role", "region").set("aria-label", self.label.clone().unwrap_or_else(|| "Feature story".into())).add(list)
    }

    fn versus(&mut self, items: Vec<Perk>, ink: &mut Ink) -> Part<N> {
        ink.want("versus");
        let sides = self.against.take().map(|all| all.0).filter(|all| !all.is_empty()).unwrap_or_else(|| vec!["Us".into(), "Others".into()]);
        let own = |at: usize| if at == 0 { "us" } else { "" };
        let heads = sides.iter().enumerate().map(|(at, name)| part("th", own(at)).set("scope", "col").say(name.clone()));
        let head = part("thead", "").add(part("tr", "").add(part("th", "").set("scope", "col").add(part("span", "sr-only").say("Feature"))).all(heads));
        let rows = items.into_iter().map(|item| {
            let name = part("th", "").set("scope", "row").say(item.title).all(item.text.map(|text| part("small", "").say(text)));
            let cells = (0..sides.len()).map(|at| {
                let value = item.cells.get(at).cloned().unwrap_or_else(|| if at == 0 { "yes".into() } else { "no".into() });
                let mark = |yes: bool| {
                    let icon = if yes { icons::check() } else { icons::minus() };
                    part("span", "ot-ft-say").when(yes, "data-ft-yes", "").add(Kid::from(Visual::from(icon))).add(part("span", "sr-only").say(if yes { "Yes" } else { "No" }))
                };
                let cell = part("td", own(at));
                match value.trim().to_lowercase().as_str() {
                    "yes" | "true" => cell.add(mark(true)),
                    "no" | "false" | "" => cell.add(mark(false)),
                    _ => cell.say(value),
                }
            });
            part("tr", "").add(name).all(cells)
        });
        let table = part("table", "").add(head).add(part("tbody", "").all(rows));
        let label = self.label.clone().unwrap_or_else(|| "Feature comparison".into());
        part("div", "ot-ft-versus").set("role", "region").set("aria-label", label).set("tabindex", "0").add(table)
    }

    fn sky(&mut self, items: Vec<Perk>, ink: &mut Ink) -> Part<N> {
        ink.want("ringed");
        let two = items.len() > 7;
        let near = if two { items.len() * 2 / 5 } else { 0 };
        let mut rings = [Vec::new(), Vec::new()];
        for (at, item) in items.into_iter().enumerate() {
            let color = item.color;
            if let Some(color) = color {
                ink.rule(css::hues(color));
            }
            let note = part("span", "ot-ft-tell").set("aria-hidden", "true").add(part("b", "").say(item.title.clone())).all(item.text.clone().map(|text| part("span", "").say(text)));
            let called = match &item.text {
                Some(text) => format!("{}: {text}", item.title),
                None => item.title.clone(),
            };
            let linked = item.href.is_some();
            let face: Kid<N> = item.icon.map_or_else(|| Kid::Text(crate::kit::initials(&item.title)), Kid::from);
            let star = part(if linked { "a" } else { "span" }, "ot-ft-star").put("href", item.href).when(!linked, "role", "img").when(!linked, "tabindex", "0").set("aria-label", called).put("data-ft-hue", color.map(|color| hue(color).into())).add(face).add(note);
            let row = part("li", "").add(part("span", "ot-ft-ray").set("aria-hidden", "true")).add(part("div", "ot-ft-node").add(part("div", "").add(part("div", "").add(star))));
            rings[usize::from(at < near)].push(row);
        }
        let hub: Kid<N> = Kid::from(self.hub.take().unwrap_or_else(|| Visual::from(icons::sparkles())));
        let [far, close] = rings;
        let ring = |rows: Vec<Part<N>>, near: bool, ink: &mut Ink| {
            ink.rule(css::ring(rows.len()));
            part("ul", "ot-ft-ringer").set("data-ft-n", rows.len().to_string()).when(near, "data-ft-near", "").all(rows)
        };
        let mut sky = part("div", "ot-ft-sky").when(two, "data-ft-two", "").put("role", self.label.as_ref().map(|_| "group".into())).put("aria-label", self.label.clone());
        let mut vars = Vec::new();
        if let Some(tall) = number(self.tall) {
            vars.push(format!("--ft-tall:{}rem", tall / 16.0));
        }
        if let Some(seconds) = number(self.seconds) {
            vars.push(format!("--ft-pace:{seconds}s"));
        }
        if !vars.is_empty() {
            let vars = vars.join(";");
            let key = short_hash(&vars);
            ink.rule(css::sizes(&key, &vars));
            sky = sky.set("data-ft-key", key);
        }
        sky = sky.add(ring(far, false, ink));
        if two {
            sky = sky.add(ring(close, true, ink));
        }
        sky.add(part("div", "ot-ft-hub").set("aria-hidden", "true").add(part("span", "").add(hub)))
    }

    fn board(&mut self, items: Vec<Perk>, demos: Vec<N>, layout: &'static str, level: u8, ink: &mut Ink) -> Part<N> {
        let many = items.len();
        let twin = if layout == "marquee" { self.cards(items.clone(), Vec::new(), layout, level, ink) } else { Vec::new() };
        let rows = self.cards(items, demos, layout, level, ink);
        for (name, block) in [("bento", "bento"), ("alternate", "alternate"), ("list", "list"), ("timeline", "steps"), ("carousel", "carousel"), ("marquee", "marquee"), ("connected", "wires")] {
            if name == layout {
                ink.want(block);
            }
        }
        let mut vars = Vec::new();
        for (name, value) in [("min", self.min), ("gap", self.gap)] {
            if let Some(value) = number(value) {
                vars.push(format!("--ft-{name}:{}rem", value / 16.0));
            }
        }
        if let Some(cols) = number(self.cols).filter(|_| layout == "grid") {
            vars.push(format!("--ft-min:max(12rem,calc((100% - {} * 2rem)/{}))", cols.floor() - 1.0, cols.floor()));
        }
        if let Some(tall) = number(self.tall) {
            vars.push(format!("--ft-tall:{}rem", tall / 16.0));
        }
        if layout == "marquee" {
            vars.push(format!("--ft-pace:{}s", number(self.seconds).unwrap_or(many.max(1) as f64 * 7.0)));
        }
        let key = (!vars.is_empty()).then(|| {
            let vars = vars.join(";");
            let key = short_hash(&vars);
            ink.rule(css::sizes(&key, &vars));
            key
        });
        let lined = self.has("lined") && layout == "grid";
        for (word, block) in [("highlight", "glide"), ("focus", "dim")] {
            if self.has(word) {
                ink.want(block);
            }
        }
        if self.has("stagger") {
            ink.rule(css::stagger(many));
        }
        if layout == "connected" {
            ink.rule(css::wires(many));
        }
        let class = crate::tw(
            &cx(&["ot-ft-list", if self.has("highlight") { "ot-ft-glide" } else { "" }, if self.has("focus") { "ot-ft-dim" } else { "" }, if self.has("stagger") { "ot-ft-wave" } else { "" }]),
            self.list_class.as_deref(),
        );
        let carousel = layout == "carousel";
        let label = self.label.clone().or_else(|| carousel.then(|| "Features".into()));
        let list = |rows: Vec<Part<N>>| {
            part(if matches!(layout, "timeline" | "connected") { "ol" } else { "ul" }, class.clone())
                .set("role", "list")
                .set("data-ft-set", layout)
                .put("data-ft-key", key.clone())
                .put("data-ft-n", (layout == "connected").then(|| many.to_string()))
                .when(self.has("boxed"), "data-ft-boxed", "")
                .when(lined, "data-ft-lined", "")
                .when(carousel, "tabindex", "0")
                .all(rows)
        };
        let glider = self.has("highlight").then(|| part("li", "ot-ft-under").set("aria-hidden", "true"));
        match layout {
            "marquee" => part("div", "ot-ft-belt").when(self.has("backwards"), "data-ft-back", "").put("role", label.as_ref().map(|_| "group".into())).put("aria-label", label).put("data-ft-key", key.clone()).add(list(rows)).add(list(twin).set("aria-hidden", "true").set("inert", "")),
            "carousel" => part("div", "ot-ft-rail").add(list(rows).put("aria-label", label)).add(part("div", "ot-ft-track").set("aria-hidden", "true").add(part("i", ""))),
            _ => list(rows).put("aria-label", label).all(glider),
        }
    }

    pub fn draw(mut self) -> Part<N> {
        let layout = self.layout();
        let mut ink = Ink::default();
        ink.want("sets");
        let color = self.look.color.unwrap_or(Color::Primary);
        ink.rule(css::hues(color));
        let level = level_of(self.level, 2);
        let intro = self.intro(level);
        let below = if intro.is_some() { (level + 1).min(6) } else { level_of(self.level, 3) };
        let items = self.items.take().unwrap_or_default().0;
        let names = Perks(items.clone());
        let demos = std::mem::take(&mut self.kids);
        self.items = Some(names);
        let body = match layout {
            "tabs" | "accordion" => self.picker(items, demos, below, &mut ink),
            "scroll" => self.story(items, demos, below, &mut ink),
            "compare" => self.versus(items, &mut ink),
            "orbit" => self.sky(items, &mut ink),
            _ => self.board(items, demos, layout, below, &mut ink),
        };
        let mut root = part("div", crate::tw(&cx(&["ot-ft-set", css::MIXES]), self.look.class.as_deref())).put("id", self.look.id.clone()).set("data-ft-hue", hue(color)).all(intro).add(body);
        root.main = true;
        root.add(ink.style())
    }
}

#[macro_export]
macro_rules! features {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_features!($o $b $p $a) };
    ([$($n:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start features Features; items: $crate::kit::feature::set::Perks(::std::vec![$($crate::Perk::from($n)),*]) $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start features Features; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_features {
    ([] [] $p:ident $a:tt) => { $crate::__features!(@light $p $a) };
    ([$($o:tt)*] [$b:expr] $p:ident $a:tt) => { $crate::__features!(@rich $p $a $b) };
    ([autoplay $($o:tt)*] [] $p:ident $a:tt) => { $crate::__features!(@own $p $a) };
    ([(autoplay) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__features!(@own $p $a) };
    ([change $($o:tt)*] [] $p:ident $a:tt) => { $crate::__features!(@own $p $a) };
    ([$x:tt $($o:tt)*] [] $p:ident $a:tt) => { $crate::__weigh_features!([$($o)*] [] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __features {
    (@light $p:ident $a:tt) => {{
        let (__given, _) = $crate::__card!(@own $a);
        $crate::__features!(@paint $p, __given, |_: &str| -> ::core::option::Option<(&'static str, ::otttter::EventHandler)> { ::core::option::Option::None })
    }};
    (@own $p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state($p.first());
        $crate::__features!(@rich $p $a __own)
    }};
    (@rich $p:ident $a:tt $b:expr) => {{
        let __bound: State<::std::string::String> = $b;
        let (__given, _) = $crate::__card!(@own $a);
        if $p.name.is_none() { $p.name = ::core::option::Option::Some(uid()); }
        let __now = __bound.get();
        if !__now.is_empty() { $p.value = ::core::option::Option::Some(__now); }
        let __next = $p.after(&$p.first());
        let __told = $p.change.take();
        let __set = ::std::rc::Rc::new(move |__new: ::std::string::String| {
            if __bound.get() != __new {
                __bound.set(::core::clone::Clone::clone(&__new));
                if let ::core::option::Option::Some(__told) = &__told { __told(__new); }
            }
        });
        $crate::__features!(@paint $p, __given, |__does: &str| {
            let __set = ::std::rc::Rc::clone(&__set);
            if __does == "pick" {
                ::core::option::Option::Some(("change", ::otttter::EventHandler::new(move |__event: ::otttter::Event| __set(__event.value))))
            } else {
                let __next = ::core::clone::Clone::clone(&__next);
                ::core::option::Option::Some(("animationend", ::otttter::EventHandler::new(move |_: ::otttter::Event| __set(::core::clone::Clone::clone(&__next)))))
            }
        })
    }};
    (@paint $p:ident, $own:expr, $hear:expr) => {{
        let __hear = $hear;
        let mut __own = $own;
        $crate::kit::badge::build(
            $p.draw(),
            &mut |__tag, __attrs, __kids, __main| {
                let __event = __attrs.iter().find(|(__name, _)| *__name == "data-ft-do").and_then(|(_, __does)| __hear(__does));
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                __attrs.extend(__event.map(|(__name, __call)| ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(__call) }));
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}
