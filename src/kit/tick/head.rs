pub mod words;

use super::head_css as css;
use super::{part, Kid, Part};
use crate::kit::face::Avatar;
use crate::kit::many_css::hue;
use crate::kit::nav::slug;
use crate::kit::text::{level_of, GRADIENT_DEFAULT};
use crate::kit::{cx, short_hash, Badge, MUTED};
use crate::{icons, Color, Look, Num, Size, Strs, Variant, Visual};
use words::{address, joined, letters, segments, spoken, Seg, MOST};

const SCALE: [&str; 7] = [
    "text-5xl font-extrabold leading-[0.95] tracking-[-0.045em] sm:text-7xl lg:text-8xl",
    "text-4xl font-bold leading-[1.05] tracking-[-0.03em] sm:text-5xl lg:text-6xl",
    "text-3xl font-bold leading-tight tracking-[-0.02em] sm:text-4xl lg:text-5xl",
    "text-2xl font-semibold leading-tight tracking-tight sm:text-3xl",
    "text-xl font-semibold leading-snug tracking-tight sm:text-2xl",
    "text-lg font-semibold leading-snug",
    "text-base font-semibold leading-normal",
];
const LEAD: [&str; 3] = ["text-lg leading-8 sm:text-xl sm:leading-9", "text-base leading-7 sm:text-lg sm:leading-8", "text-sm leading-6"];
const LEVELS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const LAYS: [&str; 7] = ["hero", "page", "section", "editorial", "split", "side", "ribbon"];
const LOOKS: [&str; 12] = ["color", "gradient", "marker", "underline", "circle", "serif", "outline", "wavy", "pill", "box", "highlight", "plain"];
const KICKERS: [&str; 6] = ["plain", "line", "lines", "pill", "badge", "dot"];
const LINE: &str = "M2 9.5C28 4.500 60 3 97 5.500";
const LOOP: &str = "M61 3.500C34-1 6 9 3.500 25 1 42 27 48.500 54 48 80 47.500 98 38 97 23.500 96 9 70 2 37 4.500";

props! {
    Heading [
        "center", "hero", "page", "section", "editorial", "split", "side", "ribbon", "bar", "sticky", "reverse",
        "anchor", "copy", "line", "serif", "mono", "display", "load", "view", "scroll", "night"
    ] {
        level: Num,
        kicker: String,
        text: String,
        title_class: String,
        kicker_class: String,
        text_class: String,
        title: String,
        subtitle: String,
        kicker_look: String,
        kicker_icon: Visual,
        kicker_href: String,
        kicker_tag: String,
        number: String,
        icon: Visual,
        image: String,
        cover: String,
        icon_class: String,
        mark: Strs,
        mark_look: String,
        swap: Strs,
        swap_look: String,
        swap_every: Num,
        count: Num,
        badge: String,
        tip: String,
        by: String,
        face: String,
        date: String,
        minutes: Num,
        meta: Strs,
        actions: Vec<N>,
        tabs: N,
        crumbs: N,
        aside: N,
        back: String,
        back_href: String,
        more: String,
        more_href: String,
        effect: String,
        fill: String,
        reveal: String,
        delay: Num,
        clamp: Num,
        measure: Num,
        lang: String,
        dir: String,
    }
}

struct Ink {
    names: Vec<&'static str>,
    rules: Vec<String>,
}

impl Ink {
    fn want(&mut self, name: &'static str) {
        if !self.names.contains(&name) {
            self.names.push(name);
        }
    }
}

struct Plan {
    effect: Option<&'static str>,
    reveal: Option<&'static str>,
    how: &'static str,
    mark: &'static str,
    stamped: bool,
    neutral: bool,
}

const EFFECTS: [(&str, &str); 11] = [
    ("outline", "fx-outline"),
    ("extrude", "fx-solid"),
    ("shadow", "fx-solid"),
    ("glow", "fx-solid"),
    ("neon", "fx-solid"),
    ("metal", "fx-metal"),
    ("gold", "fx-metal"),
    ("duotone", "fx-metal"),
    ("glass", "fx-glass"),
    ("texture", "fx-texture"),
    ("fill", "fx-fill"),
];

impl<N> Heading<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn level_n(&self) -> u8 {
        level_of(self.level, 2)
    }

    fn step(&self) -> usize {
        match self.look.size {
            Size::Xs => 5,
            Size::Sm => 3,
            Size::Md => usize::from(self.level_n()),
            Size::Lg => 1,
            Size::Xl => 0,
        }
    }

    fn grouped(&self) -> bool {
        self.kicker.is_some() || self.text.is_some()
    }

    fn paint(&self) -> &'static str {
        match (self.look.variant, self.look.color) {
            (Some(Variant::Gradient), Some(color)) => color.tone().gradient_text,
            (Some(Variant::Gradient), None) => GRADIENT_DEFAULT,
            (_, Some(Color::Default) | None) => "text-stone-900 dark:text-white",
            (_, Some(color)) => color.tone().ink,
        }
    }

    pub fn title_classes(&self) -> String {
        let look = &self.look;
        let base = cx(&[
            "text-balance",
            SCALE[self.step()],
            self.paint(),
            if look.variant == Some(Variant::Gradient) { "box-decoration-clone pb-[0.08em]" } else { "" },
            if !self.grouped() && look.has("center") { "text-center" } else { "" },
        ]);
        if self.grouped() {
            crate::tw(&base, self.title_class.as_deref())
        } else {
            crate::tw(&look.finish(&base), self.title_class.as_deref())
        }
    }

    pub fn group_classes(&self) -> String {
        self.look.finish(&cx(&["flex min-w-0 flex-col gap-3 sm:gap-4", if self.look.has("center") { "mx-auto items-center text-center" } else { "" }]))
    }

    pub fn kicker_classes(&self) -> String {
        let tone = match self.look.color {
            Some(Color::Default) | None => Color::Primary.tone(),
            Some(color) => color.tone(),
        };
        crate::tw(&cx(&["text-xs font-semibold uppercase tracking-[0.14em] sm:text-sm", tone.text]), self.kicker_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        crate::tw(&cx(&["max-w-2xl text-pretty", self.lead_size(), MUTED]), self.text_class.as_deref())
    }

    fn lead_size(&self) -> &'static str {
        LEAD[match self.step() {
            0..=2 => 0,
            3 | 4 => 1,
            _ => 2,
        }]
    }

    fn lay(&self) -> &'static str {
        match LAYS.into_iter().find(|lay| self.has(lay)) {
            Some(lay) => lay,
            None if self.has("bar") => "bar",
            None => "stack",
        }
    }

    fn plan(&self, lay: &str) -> Plan {
        let named = self.effect.as_deref().map(|name| name.trim().to_lowercase());
        let variant = match self.look.variant {
            Some(Variant::Outline) => Some("outline"),
            Some(Variant::Glow) => Some("glow"),
            Some(Variant::Shadow) => Some("shadow"),
            Some(Variant::Raised) => Some("extrude"),
            Some(Variant::Glass) => Some("glass"),
            _ => None,
        };
        let wanted = if self.fill.is_some() { Some("fill") } else { named.as_deref().or(variant) };
        let effect = wanted.and_then(|name| EFFECTS.iter().map(|(known, _)| *known).find(|known| *known == name)).filter(|_| lay != "ribbon");
        let early = self.has("load") || (!self.has("view") && !self.has("scroll") && (self.level_n() == 1 || matches!(lay, "hero" | "page")));
        let how = if self.has("scroll") { "scroll" } else if early { "load" } else { "view" };
        let clipped = self.look.variant == Some(Variant::Gradient) || matches!(effect, Some("glass" | "texture" | "fill"));
        let asked = self.reveal.as_deref().map(|name| name.trim().to_lowercase());
        let asked = asked.or_else(|| self.has("scroll").then(|| "lit".to_string()));
        let reveal = asked.and_then(|name| css::known(&name)).map(|name| match name {
            "scramble" | "typed" if how != "load" => "letters",
            other => other,
        });
        let reveal = reveal.map(|name| if css::pieced(name) && (clipped || self.title.is_none()) { "rise" } else { name });
        let look = self.mark_look.as_deref().map(|look| look.trim().to_lowercase());
        let mark = look.and_then(|look| LOOKS.into_iter().find(|known| *known == look)).unwrap_or("gradient");
        let mark = if mark == "highlight" { "marker" } else { mark };
        let stamped = effect.is_some_and(|name| css::STAMPED.contains(&name)) && reveal.is_some_and(css::pieced);
        let parts = self.mark.is_some() || self.swap.is_some() || self.icon.is_some() || self.image.is_some() || self.number.is_some();
        let neutral = parts || lay != "stack" || self.kicker_look.is_some() || self.kicker_icon.is_some() || self.kicker_tag.is_some();
        Plan { effect, reveal, how, mark, stamped, neutral }
    }
}

fn icon<N>(class: &str, icon: icons::Icon) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::Draw(icon.to_string()))
}

fn drawn<N>(view: &str, path: &str) -> Kid<N> {
    Kid::Draw(format!("<svg viewBox=\"{view}\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path d=\"{path}\"/></svg>"))
}

fn picture<N>(src: String) -> Part<N> {
    part("img", "").set("src", src).set("alt", "").set("decoding", "async")
}

struct Pieces<'a> {
    reveal: Option<&'static str>,
    stamp: Option<&'a str>,
    at: usize,
}

impl Pieces<'_> {
    fn word<N>(&mut self, word: &str) -> Kid<N> {
        let Some(reveal) = self.reveal else { return Kid::Text(word.to_string()) };
        let mut shell = part("span", if self.stamp.is_some() { "ot-hd-w ot-hd-p" } else { "ot-hd-w" }).put("data-hd-fx", self.stamp.map(Into::into));
        if word.chars().count() > 18 {
            shell = shell.set("data-hd-far", "");
        }
        if !css::lettered(reveal) {
            self.at += 1;
            return shell.set("data-hd-i", self.at.min(MOST).to_string()).say(word).into();
        }
        for letter in letters(word) {
            self.at += 1;
            shell = shell.add(part("i", "").set("data-hd-i", self.at.min(MOST).to_string()).say(letter));
        }
        shell.into()
    }

    fn run<N>(&mut self, text: &str) -> Vec<Kid<N>> {
        let mut out = Vec::new();
        for (row, line) in text.split('\n').enumerate() {
            if row > 0 {
                out.push(part("br", "").into());
            }
            if self.reveal.is_none() {
                if !line.is_empty() {
                    out.push(Kid::Text(line.to_string()));
                }
                continue;
            }
            let mut gap = false;
            for (at, word) in line.split(char::is_whitespace).enumerate() {
                gap |= at > 0;
                if word.is_empty() {
                    continue;
                }
                if gap {
                    out.push(Kid::Text(" ".into()));
                    gap = false;
                }
                out.push(self.word(word));
            }
            if gap {
                out.push(Kid::Text(" ".into()));
            }
        }
        out
    }
}

impl<N: From<String>> Heading<N> {
    fn badge(text: String, color: Color) -> Part<N> {
        Badge { look: Look { size: Size::Sm, color: Some(color), variant: Some(Variant::Soft), ..Look::default() }, kids: vec![N::from(text)], ..Badge::default() }.draw()
    }

    fn eyebrow(&mut self, ink: &mut Ink, color: Color) -> Option<Part<N>> {
        let own = self.lay() == "side";
        let number = if own { None } else { self.number.take() };
        let words = self.kicker.take();
        let sign = self.kicker_icon.take();
        if words.is_none() && number.is_none() && sign.is_none() {
            return None;
        }
        ink.want("kicker");
        let asked = self.kicker_look.as_deref().map(|look| look.trim().to_lowercase()).unwrap_or_default();
        let look = KICKERS.into_iter().find(|known| *known == asked).unwrap_or(if self.kicker_tag.is_some() { "pill" } else { "plain" });
        let base = cx(&["ot-hd-k", if matches!(look, "pill" | "badge") { "text-xs sm:text-sm" } else { "text-xs font-semibold uppercase tracking-[0.14em] sm:text-sm" }]);
        let href = self.kicker_href.take();
        let linked = href.is_some();
        let mut line = part(if linked { "a" } else { "p" }, crate::tw(&base, self.kicker_class.as_deref())).put("href", href).set("data-hd-k", look);
        let tone = color;
        line = line.all(self.kicker_tag.take().map(|tag| part("span", "ot-hd-new").set("data-hd-tone", hue(tone)).say(tag)));
        if look == "dot" {
            line = line.add(part("span", "ot-hd-beat").set("aria-hidden", "true"));
        }
        if let Some(sign) = sign {
            line = line.add(part("span", "inline-flex").set("aria-hidden", "true").add(Kid::from(sign)));
        }
        if let Some(number) = number {
            ink.want("number");
            line = line.add(part("span", "ot-hd-no").say(number));
        }
        line = line.all(words.map(|words| part("span", "").say(words)));
        Some(line.all(linked.then(|| icon("ot-hd-go", icons::arrow_right()))))
    }

    fn turning(&self, ink: &mut Ink, swaps: &[String]) -> Part<N> {
        ink.want("swap");
        let look = self.swap_look.as_deref().map_or("roll", str::trim).to_lowercase();
        let every = self.swap_every.map_or(2.4, |every| if every.get().is_finite() { every.get().clamp(1.0, 20.0) } else { 2.4 });
        let every = (every * 100.0).round() / 100.0;
        let count = swaps.len().min(12);
        let rule = css::swaps(count, every, &look);
        let name = rule.split("data-hd-swap=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default().to_string();
        ink.rules.push(rule);
        part("span", "ot-hd-swap").set("data-hd-swap", name).all(swaps.iter().take(count).map(|word| part("span", "ot-hd-turn").say(word.clone())))
    }

    fn marked(&self, ink: &mut Ink, plan: &Plan, kids: Vec<Kid<N>>) -> Part<N> {
        ink.want("mark");
        let shell = part("span", "ot-hd-m").set("data-hd-m", plan.mark);
        match plan.mark {
            "underline" | "circle" => {
                ink.want("mark-drawn");
                let shape = if plan.mark == "circle" { drawn("0 0 100 50", LOOP) } else { drawn("0 0 100 12", LINE) };
                shell.all(kids).add(shape)
            }
            "box" => {
                ink.want("mark-box");
                shell.all(kids).add(part("i", "").set("aria-hidden", "true"))
            }
            other => {
                let block = match other {
                    "gradient" => "mark-gradient",
                    "marker" => "mark-marker",
                    "serif" => "mark-serif",
                    "outline" => "mark-outline",
                    "wavy" => "mark-wavy",
                    "pill" => "mark-pill",
                    _ => "mark",
                };
                ink.want(block);
                shell.all(kids)
            }
        }
    }

    fn filling(&mut self, ink: &mut Ink, plan: &Plan) -> (Vec<Kid<N>>, Option<String>) {
        let Some(title) = self.title.take() else {
            return (std::mem::take(&mut self.kids).into_iter().map(Kid::Own).collect(), None);
        };
        let swaps: Vec<String> = self.swap.take().map(|swaps| swaps.0).unwrap_or_default().into_iter().filter(|word| !word.trim().is_empty()).collect();
        let marks = self.mark.take().map(|marks| marks.0).unwrap_or_default();
        let reveal = plan.reveal.filter(|reveal| css::pieced(reveal));
        let mut pieces = Pieces { reveal, stamp: plan.effect.filter(|_| plan.stamped), at: 0 };
        let mut out: Vec<Kid<N>> = Vec::new();
        let rolls = swaps.len() > 1;
        let title = if swaps.len() == 1 { spoken(&title, &swaps) } else { title };
        for segment in segments(&title, &marks, rolls) {
            match segment {
                Seg::Text(text) => out.extend(pieces.run(&text)),
                Seg::Mark(text) => {
                    let mut mark = self.marked(ink, plan, vec![Kid::Text(text.clone())]);
                    if plan.how != "load" {
                        ink.want("mark-view");
                    }
                    if reveal.is_some() {
                        pieces.at += 1;
                        if let Some(class) = mark.attrs.iter_mut().find(|(name, _)| *name == "class") {
                            class.1.push_str(" ot-hd-w");
                        }
                        mark = mark.set("data-hd-i", pieces.at.min(MOST).to_string()).when(text.chars().count() > 18, "data-hd-far", "");
                    }
                    out.push(mark.into());
                }
                Seg::Swap => out.push(self.turning(ink, &swaps).into()),
            }
        }
        if reveal.is_some() {
            ink.want("pieces");
            ink.rules.push(css::steps(pieces.at.min(MOST)));
        }
        let said = if rolls { Some(spoken(&title, &swaps)) } else { reveal.is_some().then(|| title.split_whitespace().collect::<Vec<_>>().join(" ")) };
        if said.is_none() {
            return (out, None);
        }
        (vec![part("span", "").set("aria-hidden", "true").put("data-hd-of", reveal.map(|_| pieces.at.min(MOST).to_string())).all(out).into()], said)
    }

    fn line(&mut self, ink: &mut Ink, plan: &Plan, lay: &str, said: &str, copied: Option<bool>, night: bool) -> Part<N> {
        let tall = joined(said);
        let huge = lay == "hero" && !self.look.sized;
        let own = matches!(plan.effect, Some(effect) if !matches!(effect, "shadow" | "glow"));
        let gradient = self.look.variant == Some(Variant::Gradient);
        let paint = if own {
            ""
        } else if night && !gradient {
            if plan.neutral || self.look.color.is_none() {
                "text-white"
            } else {
                "text-[color:var(--hd-t)]"
            }
        } else if plan.neutral && !gradient {
            "text-stone-900 dark:text-white"
        } else {
            self.paint()
        };
        let fonts = [
            ("serif", "font-serif font-medium tracking-[-0.035em]"),
            ("mono", "font-mono tracking-[-0.05em]"),
            ("display", "font-black tracking-[-0.06em] leading-[0.92]"),
        ];
        let base = cx(&[
            "ot-hd-t text-balance",
            if huge { "ot-hd-huge" } else { SCALE[self.step()] },
            paint,
            if !own && self.look.variant == Some(Variant::Gradient) { "box-decoration-clone pb-[0.08em]" } else { "" },
            if plan.effect.is_some_and(|name| css::STAMPED.contains(&name)) && !plan.stamped { "ot-hd-p" } else { "" },
        ]);
        let base = fonts.iter().filter(|(word, _)| self.has(word)).fold(base, |base, (_, font)| crate::tw(&base, Some(font)));
        let base = if matches!(plan.effect, Some("outline" | "extrude")) { crate::tw(&base, Some("tracking-[0.005em]")) } else { base };
        let base = if tall { crate::tw(&base, Some("tracking-normal leading-[1.35]")) } else { base };
        let class = crate::tw(&base, self.title_class.as_deref());
        let chars = said.chars().count();
        let long = match chars {
            0..=9 if self.swap.is_none() => "w",
            0..=20 => "s",
            21..=44 => "m",
            45..=90 => "l",
            _ => "x",
        };
        let mut rules = String::new();
        if huge {
            ink.want("hero");
            rules.push_str(&format!("--hd-w:{};", said.split_whitespace().map(|word| word.chars().count()).max().unwrap_or(8).clamp(5, 40)));
        }
        if self.has("sticky") {
            rules.push_str(["--hd-min:.3;", "--hd-min:.36;", "--hd-min:.44;", "--hd-min:.6;", "--hd-min:.75;", "--hd-min:1;", "--hd-min:1;"][self.step()]);
        }
        if let Some(most) = self.clamp.filter(|most| most.get() >= 1.0) {
            ink.want("clamp");
            rules.push_str(&format!("-webkit-line-clamp:{};line-clamp:{0};", most.get().min(20.0) as u8));
        }
        if let Some(wide) = self.measure.filter(|wide| wide.get() >= 1.0) {
            rules.push_str(&format!("max-width:{}ch;", wide.get().min(200.0) as u8));
        }
        let key = (!rules.is_empty()).then(|| {
            let key = short_hash(&rules);
            ink.rules.push(css::numbers(&key, &rules));
            key
        });
        let fill = self.fill.take().map(|src| {
            let src = address(&src);
            let key = short_hash(&src);
            ink.rules.push(css::picture(&src, &key));
            key
        });
        if let Some((_, block)) = plan.effect.and_then(|name| EFFECTS.iter().find(|(known, _)| *known == name)) {
            ink.want(block);
            ink.want("clip");
        }
        if !self.swap.as_ref().map_or(true, Strs::is_empty) || matches!(plan.mark, "gradient" | "outline") {
            ink.want("clip");
        }
        let level = usize::from(self.level_n()) - 1;
        let anchored = self.has("anchor") || copied.is_some();
        let id = self.look.id.take().or_else(|| {
            anchored.then(|| {
                let id = slug(said);
                if id.is_empty() {
                    format!("part-{}", short_hash(said))
                } else {
                    id
                }
            })
        });
        let (kids, label) = self.filling(ink, plan);
        let mut title = part(LEVELS[level], class)
            .put("id", id.clone())
            .put("aria-label", label)
            .put("data-hd-fx", plan.effect.filter(|_| !plan.stamped).map(Into::into))
            .put("data-hd-fill", fill)
            .put("data-hd-n", key)
            .when(huge, "data-hd-long", long)
            .when(tall, "data-hd-tall", "")
            .when(self.look.color.is_some(), "data-hd-ink", "")
            .when(self.clamp.is_some(), "data-hd-clamp", "")
            .all(kids);
        title.main = true;
        let mut line = part("div", "ot-hd-line").add(title);
        if let Some(count) = self.count {
            ink.want("count");
            line = line.add(part("span", "ot-hd-count").say(crate::kit::grouped(count.get())));
        }
        let color = self.look.color.unwrap_or(Color::Primary);
        line = line.all(self.badge.take().map(|badge| Self::badge(badge, color)));
        if let Some(tip) = self.tip.take() {
            ink.want("tip");
            let id = format!("hd-tip-{}", short_hash(&format!("{said}{tip}")));
            let open = part("button", "ot-hd-tip").set("type", "button").set("popovertarget", id.clone()).set("aria-label", format!("More about {said}"));
            line = line.add(open.add(Kid::Draw(icons::info().to_string()))).add(part("span", "ot-hd-note").set("id", id).set("popover", "auto").set("role", "note").say(tip));
        }
        if let Some(id) = id.filter(|_| anchored) {
            ink.want("anchor");
            let done = copied == Some(true);
            let sign = if done { icons::check() } else { icons::link() };
            let name = if copied.is_some() { format!("Copy the link to {said}") } else { format!("Link to {said}") };
            let link = part("a", "ot-hd-hash").set("href", format!("#{id}")).set("aria-label", name).when(copied.is_some(), "data-hd-copy", "").when(done, "data-on", "");
            line = line.add(link.add(Kid::Draw(sign.to_string())));
            if copied.is_some() {
                line = line.add(part("span", "sr-only").set("aria-live", "polite").all(done.then(|| Kid::Text("Link copied".into()))));
            }
        }
        line
    }

    fn facts(&mut self, ink: &mut Ink) -> Option<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        let by = self.by.take();
        if let Some(src) = self.face.take() {
            let mut face: Avatar<N> =
                Avatar { look: Look { size: Size::Sm, ..Look::default() }, name: Some(by.clone().unwrap_or_else(|| "Author".into())), src: (!src.is_empty()).then_some(src), ..Avatar::default() };
            out.push(part("span", "").add(part("span", "inline-flex").set("aria-hidden", "true").add(face.view())).all(by.map(|by| part("b", "").say(by))));
        } else if let Some(by) = by {
            out.push(part("span", "").add(part("b", "").say(by)));
        }
        let minutes = self.minutes.map(|minutes| format!("{} min read", minutes.get().round().max(1.0)));
        let more = self.meta.take().map(|meta| meta.0).unwrap_or_default();
        out.extend(self.date.take().into_iter().chain(minutes).chain(more).map(|text| part("span", "").say(text)));
        if out.is_empty() {
            return None;
        }
        ink.want("meta");
        Some(part("div", "ot-hd-meta").all(out))
    }

    fn emblem(&mut self, ink: &mut Ink) -> Option<Part<N>> {
        let shell = |class: Option<&str>| part("span", crate::tw("ot-hd-ico", class)).set("aria-hidden", "true");
        let class = self.icon_class.take();
        let sign = match (self.image.take(), self.icon.take()) {
            (Some(src), _) => shell(class.as_deref()).add(picture(src)),
            (None, Some(icon)) => shell(class.as_deref()).add(Kid::from(icon)),
            (None, None) => return None,
        };
        ink.want("ico");
        Some(sign)
    }

    pub fn draw(mut self, said: &str, copied: Option<bool>) -> Part<N> {
        let mut ink = Ink { names: vec!["base"], rules: Vec::new() };
        let lay = self.lay();
        let plan = self.plan(lay);
        let color = self.look.color.unwrap_or(Color::Primary);
        let pic = lay == "hero" && self.cover.is_some();
        let night = pic || self.has("night");
        let middle = self.has("center");
        let barred = self.has("bar");
        let sticky = self.has("sticky");
        ink.rules.push(css::hues(color));

        let mut top: Vec<Part<N>> = Vec::new();
        top.extend(self.crumbs.take().map(|crumbs| part("div", "min-w-0").add(Kid::Own(crumbs))));
        if self.back.is_some() || self.back_href.is_some() {
            ink.want("back");
            let words = self.back.take().unwrap_or_else(|| "Back".into());
            top.push(part("a", "ot-hd-back").set("href", self.back_href.take().unwrap_or_else(|| "/".into())).add(Kid::Draw(icons::arrow_left().to_string())).add(part("span", "").say(words)));
        }
        let emblem = self.emblem(&mut ink);
        let eyebrow = self.eyebrow(&mut ink, color);
        let line = self.line(&mut ink, &plan, lay, said, copied, night || lay == "ribbon");
        let lead_class = {
            let class = self.text_classes();
            let class = if night { crate::tw(&class, Some("text-white/85 dark:text-white/85")) } else { class };
            cx(&["ot-hd-lead", &class])
        };
        let subtitle = self.subtitle.take().map(|text| part("p", "ot-hd-sub").say(text));
        let lead = self.text.take().map(|text| part("p", lead_class).say(text));
        let facts = self.facts(&mut ink);
        let more = self.more.take().map(|text| {
            ink.want("link");
            let href = self.more_href.take().unwrap_or_else(|| "#".into());
            part("a", "ot-hd-more").set("href", href).add(part("span", "").say(text)).add(icon("ot-hd-go", icons::arrow_right()))
        });
        let acts = self.actions.take().filter(|acts| !acts.is_empty()).map(|acts| {
            ink.want("acts");
            part("div", "ot-hd-acts").all(acts.into_iter().map(Kid::Own))
        });
        let line = if lay == "ribbon" { part("div", "ot-hd-band").add(line) } else { line };
        let far = (lay == "side").then(|| self.number.take()).flatten().map(|number| part("span", "ot-hd-far").say(number));

        let mut inner = part("div", "ot-hd-in").when(barred, "data-hd-bar", "");
        let words = part("div", "ot-hd-words");
        let split = matches!(lay, "split" | "editorial" | "side");
        if barred {
            let words = words.all(eyebrow).add(line).all(subtitle).all(lead).all(facts).all(more);
            inner = match emblem {
                Some(emblem) => inner.add(part("div", "ot-hd-beside flex-[1_1_16rem]").add(emblem).add(words)),
                None => inner.add(words),
            };
            inner = inner.all(acts);
        } else if split {
            let (first, above) = if lay == "side" && far.is_none() { (emblem, None) } else { (far, emblem) };
            let first = first.or_else(|| (lay == "side").then(|| part("span", "")));
            let rest = part("div", "ot-hd-rest").all(lead);
            let rest = if lay == "editorial" && (facts.is_some() || more.is_some() || acts.is_some()) {
                rest.add(part("div", "ot-hd-words").all(facts).all(more).all(acts))
            } else {
                rest.all(facts).all(more).all(acts)
            };
            inner = inner.all(first).add(words.all(above).all(eyebrow).add(line).all(subtitle));
            if !rest.kids.is_empty() {
                inner = inner.add(rest);
            }
        } else {
            inner = inner.add(words.all(emblem).all(eyebrow).add(line).all(subtitle).all(lead).all(facts).all(more).all(acts));
        }
        if let Some(aside) = self.aside.take() {
            ink.want("side-pic");
            inner = inner.add(part("div", "ot-hd-aside").add(Kid::Own(aside)));
        }

        let laid = lay != "stack" || inner.kids.len() > 1 || sticky;
        if laid {
            ink.want("layout");
        }
        if barred {
            ink.want("bar");
        }
        if let Some(name) = ["split", "section", "editorial", "side", "page", "ribbon", "hero"].into_iter().find(|name| *name == lay) {
            ink.want(name);
        }
        let shell = cx(&["ot-hd", if night { css::NIGHT } else { css::MIXES }]);
        let mut root = part(if matches!(lay, "hero" | "page") { "header" } else { "div" }, self.look.finish(&shell))
            .set("data-hd-hue", hue(color))
            .put("lang", self.lang.take())
            .put("dir", self.dir.take())
            .when(laid, "data-hd-lay", lay)
            .when(middle, "data-hd-mid", "")
            .when(pic, "data-hd-pic", "")
            .when(sticky, "data-hd-stick", "")
            .when(self.has("reverse"), "data-hd-flip", "");
        if let Some(reveal) = plan.reveal {
            let wait = self.delay.map_or(0, |wait| wait.get().clamp(0.0, 10_000.0) as u32);
            root = root.set("data-hd-in", format!("{reveal}-{}-{wait}", plan.how));
            ink.rules.push(css::reveal(reveal, plan.how, wait));
        }
        if sticky {
            ink.want("sticky");
            root = root.add(part("div", "ot-hd-pane").set("aria-hidden", "true"));
        }
        if !top.is_empty() {
            ink.want("top");
            root = root.add(part("div", "ot-hd-top").all(top));
        }
        if let Some(cover) = self.cover.take() {
            let picture = (!cover.trim().is_empty()).then(|| picture(cover));
            ink.want(if pic { "behind" } else { "page" });
            root = root.add(part("div", if pic { "ot-hd-behind" } else { "ot-hd-cover" }).set("aria-hidden", "true").all(picture));
        }
        root = root.add(inner);
        if let Some(tabs) = self.tabs.take() {
            ink.want("tabs");
            root = root.add(part("div", "ot-hd-tabs").add(Kid::Own(tabs)));
        }
        if self.has("line") {
            ink.want("rule");
            root = root.add(part("div", "ot-hd-rule").set("aria-hidden", "true"));
        }
        let rules = ink.rules.concat();
        root.add(part("style", "").say(css::sheet(&ink.names) + &rules))
    }
}

#[macro_export]
macro_rules! heading {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_heading!(plain $o $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start heading Heading; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_heading {
    ($m:ident [] $p:ident $a:tt) => { $crate::__heading!(@$m $p $a) };
    ($m:ident [level $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [kicker $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [text $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [title_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [kicker_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [text_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [($(center)? $(gradient)?
        $(solid)? $(soft)? $(ghost)? $(link)? $(dashed)? $(flat)? $(bordered)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!($m [$($o)*] $p $a) };
    ($m:ident [(copy) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!(copied [$($o)*] $p $a) };
    (copied [$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!(copied [$($o)*] $p $a) };
    ($m:ident [$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_heading!(drawn [$($o)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __heading {
    (@plain $p:ident [$($a:tt)*]) => {{
        let __class = $p.title_classes();
        let __id = $p.look.id.take();
        let __kids = ::std::mem::take(&mut $p.kids);
        let __title: Node = $crate::__titled!($p 2; class: __class, id: __id, $($a)* __kids);
        if $p.kicker.is_some() || $p.text.is_some() {
            hgroup![
                class: $p.group_classes(),
                $p.kicker.take().map(|__k| p![class: $p.kicker_classes(), __k]),
                __title,
                $p.text.take().map(|__t| p![class: $p.text_classes(), __t]),
            ]
        } else {
            __title
        }
    }};
    (@drawn $p:ident $a:tt) => { $crate::__heading!(@build $p $a [::core::option::Option::None] []) };
    (@copied $p:ident $a:tt) => {{
        let __copier = copier();
        $crate::__heading!(@build $p $a [::core::option::Option::Some(__copier.copied())] [__copier])
    }};
    (@build $p:ident [$($a:tt)*] [$copied:expr] [$($copier:ident)?]) => {{
        let __said = $crate::__words_in!($p.kids.iter());
        if $p.title.is_none() && $p.kids.iter().all(|__kid| ::core::matches!(__kid, Node::Text(_))) {
            $p.title = ::core::option::Option::Some(__said.clone());
            $p.kids.clear();
        }
        let __said = $p.title.clone().unwrap_or(__said);
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            $p.draw(&__said, $copied),
            &mut |__tag, __attrs, __kids, __main| {
                let __hash = __attrs.iter().any(|(__name, _)| *__name == "data-hd-copy").then(|| __attrs.iter().find(|(__name, _)| *__name == "href").map(|(_, __to)| __to.clone()).unwrap_or_default());
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let mut __node = Node::element(__tag, __attrs, __kids);
                if let ::core::option::Option::Some(__hash) = __hash {
                    $(
                        let __more = a![onclick: move || {
                            let __here = navigate::href();
                            let __base = __here.split('#').next().unwrap_or_default();
                            $copier.copy(&::std::format!("{__base}{__hash}"));
                        }];
                        if let Node::Element { attrs: __more, .. } = __more { __node = $crate::__pk_merge!(__node, __more); }
                    )?
                }
                if __main { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)); }
                __node
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __words_in {
    ($nodes:expr) => {{
        fn __read(__node: &Node, __out: &mut ::std::string::String) {
            match __node {
                Node::Text(__text) => __out.push_str(__text),
                Node::Element { tag: "br", .. } => __out.push(' '),
                Node::Element { tag: "style" | "svg", .. } => {}
                Node::Element { children, .. } | Node::Fragment(children) => children.iter().for_each(|__kid| __read(__kid, __out)),
                _ => {}
            }
        }
        let mut __out = ::std::string::String::new();
        $nodes.for_each(|__node: &Node| __read(__node, &mut __out));
        __out
    }};
}
