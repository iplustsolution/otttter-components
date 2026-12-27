pub mod scene;
pub mod set;
pub mod stage;

use super::feature_css as css;
use super::stat::figure::cells;
use super::{card_css, part, stat_css, Kid, Part};
use crate::kit::display::{muted, panel_round, surface, tile_paint, TILE, TILES};
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::text::level_of;
use crate::kit::{cx, short_hash, Badge, FOCUS_RING, MUTED};
use crate::{icons, Color, Look, Num, Radius, Size, Strs, Variant, Visual};

const PLAIN: &str = "border border-stone-900/10 bg-white text-stone-900 dark:border-white/10 dark:bg-stone-900 dark:text-stone-100";
const DEPTH: &str = "shadow-[inset_0_1px_0_rgba(255,255,255,0.8),0_1px_2px_rgba(28,25,23,0.05),0_14px_30px_-20px_rgba(28,25,23,0.22)] dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.07),0_14px_30px_-18px_rgba(0,0,0,0.8)]";
const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const EFFECTS: [&str; 7] = ["duotone", "ring", "orbit", "float", "draw", "blob", "beam"];
const LAYS: [&str; 6] = ["split", "banner", "center", "inline", "minimal", "tile"];
const TICK: &str = "<svg viewBox=\"0 0 18 18\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M5.4 9.3l2.5 2.5 4.8-5.300\"/></svg>";
const DASH: &str = "<svg viewBox=\"0 0 18 18\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M6 9h6\"/></svg>";
const LEVELS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const STATES: [(&str, &str, Color); 8] = [
    ("shipped", "Shipped", Color::Success),
    ("live", "Live", Color::Success),
    ("beta", "Beta", Color::Violet),
    ("preview", "Preview", Color::Violet),
    ("building", "In progress", Color::Warning),
    ("progress", "In progress", Color::Warning),
    ("planned", "Planned", Color::Slate),
    ("retired", "Retired", Color::Stone),
];

props! {
    Feature [
        "center", "inline", "boxed", "split", "reverse", "minimal", "tile", "banner",
        "duotone", "ring", "orbit", "float", "draw", "blob", "beam",
        "spot", "tilt", "live", "soon", "locked", "view",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"
    ] {
        level: Num,
        icon: Visual,
        title: String,
        text: String,
        href: String,
        icon_class: String,
        title_class: String,
        text_class: String,
        stage_class: String,
        eyebrow: String,
        badge: String,
        status: String,
        tip: String,
        shortcut: String,
        points: Strs,
        stat: String,
        stat_text: String,
        tags: Strs,
        logos: Strs,
        quote: String,
        by: String,
        cta: String,
        cta_href: String,
        number: String,
        hover_icon: Visual,
        icon_place: String,
        surface: String,
        scene: String,
        mock: String,
        address: String,
        image: String,
        alt: String,
        video: String,
        poster: String,
        code: String,
        talk: Texts,
        demo: N,
        tall: Num,
        enter: String,
        pressed: bool,
        nested: bool,
    }
}

#[derive(Default)]
pub struct Ink {
    names: Vec<&'static str>,
    scenes: Vec<&'static str>,
    rules: Vec<String>,
}

impl Ink {
    pub fn want(&mut self, name: &'static str) {
        if !self.names.contains(&name) {
            self.names.push(name);
        }
    }

    pub fn draws(&mut self, name: &'static str) {
        self.want("scene");
        if !self.scenes.contains(&name) {
            self.scenes.push(name);
        }
    }

    pub fn rule(&mut self, rule: String) {
        if !self.rules.contains(&rule) {
            self.rules.push(rule);
        }
    }

    pub fn style<N>(&self) -> Part<N> {
        part("style", "").say(css::sheet(&self.names, &self.scenes) + &self.rules.concat())
    }
}

impl<N> Feature<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        let boxed = look.has("boxed");
        let layout = if look.has("inline") {
            "flex-row items-start gap-4"
        } else if look.has("center") {
            "flex-col items-center gap-4 text-center"
        } else {
            "flex-col items-start gap-4"
        };
        look.finish(&cx(&[
            "group/feature relative flex min-w-0 transition duration-200",
            layout,
            if boxed { panel_round(look.radius_or(Radius::Lg)) } else { "" },
            if boxed { PLAIN } else { "" },
            if boxed { DEPTH } else { "" },
            if boxed { "p-6 hover:-translate-y-0.5 hover:shadow-[0_20px_40px_-20px_rgba(28,25,23,0.3)] dark:hover:shadow-[0_20px_40px_-20px_rgba(0,0,0,0.9)] motion-reduce:hover:translate-y-0" } else { "" },
            if boxed { look.tone_or(Color::Primary).hover_line } else { "" },
            if self.href.is_some() { FOCUS_RING } else { "" },
            if self.href.is_some() && !boxed { "rounded-2xl" } else { "" },
        ]))
    }

    fn tile(&self, paint: &str) -> String {
        crate::tw(&cx(&[TILE, self.look.pick(TILES), paint, "transition duration-300 group-hover/feature:scale-105 motion-reduce:group-hover/feature:scale-100"]), self.icon_class.as_deref())
    }

    pub fn tile_classes(&self) -> String {
        self.tile(&tile_paint(&self.look, Color::Primary))
    }

    fn title_with(&self, paint: &str) -> String {
        crate::tw(&cx(&["font-semibold leading-snug tracking-tight", paint, self.look.pick(["text-sm", "text-sm", "text-base", "text-lg", "text-xl"])]), self.title_class.as_deref())
    }

    pub fn title_classes(&self) -> String {
        self.title_with("text-stone-950 dark:text-white")
    }

    fn text_with(&self, paint: &str) -> String {
        crate::tw(&cx(&["mt-1.5 text-pretty leading-relaxed", paint, self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"])]), self.text_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        self.text_with(MUTED)
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn pale(&self) -> bool {
        matches!(self.skin(), Some("metal" | "paper"))
    }

    fn lay(&self) -> &'static str {
        LAYS.into_iter().find(|lay| self.has(lay)).unwrap_or("stack")
    }

    fn aimed(&self) -> bool {
        self.has("spot") || self.has("tilt")
    }

    pub fn staged(&self) -> bool {
        self.scene.is_some() || self.image.is_some() || self.video.is_some() || self.code.is_some() || self.talk.is_some() || self.demo.is_some()
    }

    fn painted(&self) -> (String, bool) {
        if self.skin().is_some() {
            return (String::new(), false);
        }
        let variant = self.surface.as_deref().map(str::trim).and_then(Variant::parse);
        match variant {
            Some(variant) => surface(&Look { variant: Some(variant), color: Some(self.look.color.unwrap_or(Color::Primary)), ..Look::default() }),
            None => (cx(&[PLAIN, DEPTH]), false),
        }
    }
}

fn zone<N>() -> Part<N> {
    part("span", "ot-cd-zone").set("aria-hidden", "true").all((0..35).map(|_| part("i", "")))
}

fn keys<N>(text: &str) -> Part<N> {
    let caps = text.split('+').map(str::trim).filter(|key| !key.is_empty()).map(|key| match key.to_lowercase().as_str() {
        "cmd" | "command" | "meta" => "\u{2318}".into(),
        "shift" => "\u{21e7}".into(),
        "alt" | "option" => "\u{2325}".into(),
        "enter" | "return" => "\u{21b5}".into(),
        "ctrl" | "control" => "Ctrl".into(),
        _ if key.chars().count() == 1 => key.to_uppercase(),
        _ => key.to_string(),
    });
    part("span", "ot-ft-keys").all(caps.map(|key: String| part("kbd", "").say(key)))
}

fn chip<N: From<String>>(text: String, look: Look, status: bool) -> Part<N> {
    let mut words = Vec::new();
    if status {
        words.push("dot");
    }
    Badge { look: Look { size: Size::Sm, words, ..look }, kids: vec![N::from(text)], ..Badge::default() }.draw()
}

pub fn arrow<N>() -> Kid<N> {
    Kid::from(Visual::from(icons::arrow_right()))
}

impl<N: From<String>> Feature<N> {
    fn emblem(&mut self, ink: &mut Ink, filled: bool) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let number = self.number.take().map(|number| {
            ink.want("number");
            (number, self.icon.is_some())
        });
        if let Some((number, true)) = &number {
            out.push(part("span", "ot-ft-no ot-ft-far").say(number.clone()));
        }
        let ghost = self.has("tile") || self.icon_place.as_deref().map(str::trim) == Some("behind");
        match (self.icon.take(), number) {
            (Some(_), _) if ghost => {}
            (Some(icon), _) => {
                ink.want("ico");
                let effects: Vec<&'static str> = EFFECTS.into_iter().filter(|word| self.has(word) && !(*word == "beam" && self.has("boxed"))).collect();
                for effect in &effects {
                    ink.want(effect);
                }
                if effects.contains(&"draw") {
                    ink.want("redraw");
                }
                let paint = if filled || self.skin() == Some("terminal") {
                    "bg-white/15 text-current ring-1 ring-inset ring-white/25".into()
                } else if self.pale() {
                    "bg-stone-900/10 text-stone-900 ring-1 ring-inset ring-stone-900/10".into()
                } else {
                    tile_paint(&self.look, Color::Primary)
                };
                let tile = self.tile(&cx(&["ot-ft-tile", &paint]));
                let inner: Kid<N> = match self.hover_icon.take() {
                    Some(other) => part("span", "ot-ft-swap").add(part("span", "").add(Kid::from(icon))).add(part("span", "").add(Kid::from(other))).into(),
                    None => Kid::from(icon),
                };
                let layer = |class: &str| part("i", class);
                let layers = effects.iter().flat_map(|effect| match *effect {
                    "ring" => vec![layer("ot-ft-ring"), layer("ot-ft-ring")],
                    "orbit" => vec![layer("ot-ft-moon")],
                    "blob" => vec![layer("ot-ft-blob")],
                    "beam" => vec![layer("ot-ft-beam")],
                    _ => Vec::new(),
                });
                out.push(part("span", "ot-ft-ico").set("aria-hidden", "true").put("data-ft-ico", (!effects.is_empty()).then(|| effects.join(" "))).all(layers).add(part("span", tile).add(inner)));
            }
            (None, Some((number, _))) => out.push(part("span", "ot-ft-no").say(number)),
            (None, None) => {}
        }
        out
    }

    fn call(&mut self, ink: &mut Ink, hot: bool) -> Option<Part<N>> {
        let text = self.cta.take()?;
        ink.want("cta");
        let base = |tag: &'static str| part(tag, "ot-ft-cta");
        let own = self.cta_href.take().or_else(|| if hot { None } else { self.href.take() });
        let shell = match own {
            Some(href) => base("a").set("href", href).when(!hot, "data-ft-go", ""),
            None if hot => base("span"),
            None if self.pressed == Some(true) => base("button").set("type", "button").set("data-ft-go", ""),
            None => base("span"),
        };
        Some(shell.add(part("span", "").say(text)).add(arrow()))
    }

    fn words(&mut self, ink: &mut Ink, hot: bool, filled: bool) -> Part<N> {
        let skinned = self.skin().is_some();
        let mut out: Vec<Kid<N>> = Vec::new();
        let mut over: Vec<Part<N>> = self.eyebrow.take().map(|text| part("span", "").say(text)).into_iter().collect();
        if let Some(status) = self.status.take() {
            let known = STATES.iter().find(|(name, ..)| *name == status.trim().to_lowercase());
            let (text, color) = known.map_or((status, Color::Slate), |(_, text, color)| ((*text).to_string(), *color));
            over.push(chip(text, Look { color: Some(color), variant: Some(Variant::Soft), ..Look::default() }, true));
        }
        if !over.is_empty() {
            out.push(part("div", "ot-ft-over").all(over).into());
        }
        let title = self.title.clone();
        let mut head: Vec<Part<N>> = Vec::new();
        if let Some(text) = self.title.take() {
            let paint = if filled || skinned { "text-current" } else { "text-stone-950 dark:text-white" };
            let name = if skinned { "ot-cd-name" } else { "" };
            let tag = LEVELS[usize::from(level_of(self.level, 3)) - 1];
            let shell = part(tag, self.title_with(&cx(&[name, paint])));
            let link = if hot { self.href.take() } else { None };
            head.push(match link {
                Some(href) => shell.add(part("a", "ot-ft-hot").set("href", href).set("data-ft-go", "").say(text).all(self.aimed().then(zone))),
                None => shell.say(text),
            });
        }
        let marks = [self.badge.take(), self.has("soon").then(|| "Soon".to_string())];
        head.extend(marks.into_iter().flatten().map(|text| chip(text, Look { color: Some(self.look.color.unwrap_or(Color::Primary)), variant: Some(Variant::Soft), ..Look::default() }, false)));
        if let Some(shortcut) = self.shortcut.take() {
            ink.want("keys");
            head.push(keys(&shortcut));
        }
        if let Some(tip) = self.tip.take() {
            ink.want("tip");
            let about = title.clone().unwrap_or_else(|| "this feature".into());
            let id = format!("ft-tip-{}", short_hash(&format!("{about}{tip}")));
            head.push(part("button", "ot-ft-tip").set("type", "button").set("popovertarget", id.clone()).set("aria-label", format!("More about {about}")).add(Kid::from(Visual::from(icons::info()))));
            head.push(part("span", "ot-ft-note").set("id", id).set("popover", "auto").set("role", "note").say(tip));
        }
        if !head.is_empty() {
            out.push(part("div", "ot-ft-head").all(head).into());
        }
        let quiet = if filled || skinned { muted(true) } else { MUTED };
        out.extend(self.text.take().map(|text| part("p", self.text_with(quiet)).say(text).into()));
        if let Some(stat) = self.stat.take() {
            ink.want("stat");
            let seen = ["n", "d", "c", "s"].into_iter().map(String::from).collect();
            ink.rule(stat_css::only(&stat_css::base(), &seen));
            let shown = part("span", "").add(cells(&stat, true)).add(part("span", "sr-only").say(stat));
            out.push(part("div", "ot-ft-stat").add(shown).all(self.stat_text.take().map(|text| part("span", "").say(text))).into());
        }
        if let Some(points) = self.points.take().filter(|points| !points.is_empty()) {
            ink.want("points");
            let row = |point: &String| match point.strip_prefix('~') {
                Some(point) => part("li", "").set("data-no", "").add(Kid::Draw(DASH.into())).add(part("span", "").add(part("span", "sr-only").say("Not included: ")).say(point)),
                None => part("li", "").add(Kid::Draw(TICK.into())).add(part("span", "").say(point.clone())),
            };
            out.push(part("ul", "ot-ft-points").set("role", "list").all(points.iter().map(row)).into());
        }
        for (class, list) in [("ot-ft-tags", self.tags.take()), ("ot-ft-logos", self.logos.take())] {
            if let Some(list) = list.filter(|list| !list.is_empty()) {
                ink.want("tags");
                out.push(part("ul", class).set("role", "list").all(list.iter().map(|text| part("li", "").say(text.clone()))).into());
            }
        }
        if let Some(quote) = self.quote.take() {
            ink.want("quote");
            out.push(part("figure", "ot-ft-quote").add(part("blockquote", "").say(quote)).all(self.by.take().map(|by| part("figcaption", "").say(by))).into());
        }
        if !self.kids.is_empty() {
            out.push(part("div", "ot-ft-kids").all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own)).into());
        }
        out.extend(self.call(ink, hot).map(Kid::from));
        part("div", "ot-ft-words").all(out)
    }

    pub fn inked(mut self, ink: &mut Ink) -> Part<N> {
        ink.want("base");
        match self.icon_place.as_deref().map(str::trim) {
            Some("left") => self.look.words.push("inline"),
            Some("right") => self.look.words.extend(["inline", "reverse"]),
            _ => {}
        }
        let lay = self.lay();
        let staged = self.staged();
        let skin = self.skin();
        let surfaced = skin.is_some() || self.surface.is_some();
        let boxed = surfaced || self.has("boxed") || matches!(lay, "banner" | "tile") || staged && !matches!(lay, "split" | "minimal") && !self.has("center");
        if boxed && !self.has("boxed") {
            self.look.words.push("boxed");
        }
        let off = self.has("soon");
        if off {
            self.href = None;
            self.cta_href = None;
        }
        let color = self.look.color.unwrap_or(Color::Primary);
        ink.rule(css::hues(color));
        let (paint, filled) = self.painted();
        let hot = self.href.is_some() && self.title.is_some();
        let whole = self.href.is_some() && !hot && self.cta.is_none();
        let wide = matches!(lay, "split" | "banner");
        if wide {
            ink.want("split");
            ink.want("banner");
        }
        if matches!(lay, "minimal" | "tile") {
            ink.want(lay);
        }
        if boxed {
            ink.want("lift");
        }
        let ghost = if self.has("tile") || self.icon_place.as_deref().map(str::trim) == Some("behind") { self.icon.clone() } else { None };
        let mut layers: Vec<Part<N>> = Vec::new();
        if let Some(icon) = ghost {
            ink.want("tile");
            layers.push(part("span", "ot-ft-ghost").set("aria-hidden", "true").add(part("span", "").add(Kid::from(icon))));
        }
        let aimed = self.aimed();
        let mut borrowed: Vec<&'static str> = skin.into_iter().collect();
        if skin == Some("crystal") {
            ink.want("crystal");
        }
        if aimed {
            ink.want("aimed");
            borrowed.push("aim");
            layers.extend((!hot).then(zone));
        }
        if self.has("spot") {
            borrowed.push("spotlight");
            layers.push(part("span", "ot-cd-spot").set("aria-hidden", "true"));
        }
        if self.has("tilt") {
            borrowed.push("lean");
        }
        let enter = self.enter.take();
        if enter.is_some() {
            borrowed.push("enter");
        }
        if boxed && self.has("beam") {
            ink.want("beam");
            layers.push(part("span", "ot-ft-beam").set("aria-hidden", "true"));
        }
        if !borrowed.is_empty() {
            ink.rule(card_css::sheet(&borrowed));
            ink.rule(card_css::hues(color));
        }
        let stage = self.stage(ink);
        let mut main = part("div", "ot-ft-main").all(self.emblem(ink, filled));
        let words = self.words(ink, hot, filled);
        let empty = words.kids.is_empty() && main.kids.is_empty();
        if !words.kids.is_empty() {
            main = main.add(words);
        }
        let look = &self.look;
        let radius = panel_round(look.radius_or(Radius::Lg));
        let class = look.finish(&cx(&[
            "ot-ft group/feature",
            match (skin, self.nested) {
                (Some("metal" | "paper"), _) => css::PALE,
                (Some("terminal"), _) => css::NIGHT,
                (_, Some(true)) => "",
                _ => css::MIXES,
            },
            if borrowed.is_empty() { "" } else { card_css::MIXES },
            if wide { "ot-ft-wide" } else { "" },
            if boxed { radius } else { "" },
            if boxed { &paint } else { "" },
            if boxed && !off { "ot-ft-lift" } else { "" },
            if filled { "[--ft-t:currentColor]" } else { "" },
            if whole { FOCUS_RING } else { "" },
        ]));
        let seen = enter.is_some() && self.has("view");
        let mut root = part(if whole { "a" } else { "div" }, class)
            .put("id", self.look.id.clone())
            .put("href", self.href.take().filter(|_| whole))
            .when(whole, "data-ft-go", "")
            .set("data-ft-lay", lay)
            .set("data-ft-hue", hue(color))
            .set("data-ft-size", self.look.pick(["xs", "sm", "md", "lg", "xl"]))
            .when(boxed, "data-ft-box", "")
            .when(self.has("reverse"), "data-ft-flip", "")
            .when(self.has("live"), "data-ft-live", "")
            .when(off, "data-ft-off", "")
            .put("data-cd-skin", skin.map(Into::into))
            .put("data-cd-hue", (!borrowed.is_empty()).then(|| hue(color).into()))
            .put("data-cd-fx", aimed.then(|| if self.has("tilt") { "tilt".into() } else { String::new() }))
            .put("data-cd-enter", enter)
            .when(seen, "data-cd-view", "");
        root.main = true;
        root.all(layers).add(part("div", "ot-ft-in").all(stage).all((!empty).then_some(main)))
    }

    pub fn draw(self) -> Part<N> {
        let mut ink = Ink::default();
        let root = self.inked(&mut ink);
        root.add(ink.style())
    }
}

pub fn goes<N>(part: &Part<N>) -> bool {
    part.attrs.iter().any(|(name, _)| *name == "data-ft-go") || part.kids.iter().any(|kid| matches!(kid, Kid::Part(inner) if goes(inner)))
}

#[macro_export]
macro_rules! feature {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_feature!($o $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start feature Feature; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_feature {
    ([] $p:ident $a:tt) => { $crate::__feature!(@plain $p $a) };
    ([icon $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([title $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([text $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([href $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([level $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([icon_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([title_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([text_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([($(center)? $(inline)? $(boxed)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(gradient)? $(glow)? $(glass)? $(raised)? $(dashed)? $(shadow)? $(flat)? $(bordered)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_feature!([$($o)*] $p $a) };
    ([$($o:tt)+] $p:ident $a:tt) => { $crate::__feature!(@drawn $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __feature {
    (@plain $p:ident [$($a:tt)*]) => {{
        let __tile = $p.icon.take().map(|icon| span![class: $p.tile_classes(), aria-hidden: "true", $crate::__vis!(icon)]);
        let __words = div![class: "min-w-0",
            $p.title.take().map(|title| $crate::__titled!($p 3; class: $p.title_classes(), title)),
            $p.text.take().map(|text| p![class: $p.text_classes(), text]),
            ::std::mem::take(&mut $p.kids),
        ];
        let __class = $p.class();
        match $p.href.take() {
            ::core::option::Option::Some(href) => a![class: __class, href: href, id: $p.look.id.take(), $($a)* __tile, __words],
            ::core::option::Option::None => div![class: __class, id: $p.look.id.take(), $($a)* __tile, __words],
        }
    }};
    (@drawn $p:ident $a:tt) => {{
        let (__given, __caught) = $crate::__card!(@own $a);
        $p.pressed = ::core::option::Option::Some(__caught.iter().any(|(__name, _)| *__name == "click"));
        let __part = $p.draw();
        let __hot = $crate::kit::feature::goes(&__part);
        let (mut __link, mut __root): (::std::vec::Vec<::otttter::Attr>, ::std::vec::Vec<::otttter::Attr>) = __given.into_iter().partition(|__attr| __hot && $crate::kit::card::LINKED.contains(&__attr.name));
        (if __hot { &mut __link } else { &mut __root }).extend(__caught.into_iter().map(|(__name, __call)| ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(__call) }));
        $crate::kit::badge::build(
            __part,
            &mut |__tag, __attrs, __kids, __main| {
                let __goes = __attrs.iter().any(|(__name, _)| *__name == "data-ft-go");
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let mut __node = Node::element(__tag, __attrs, __kids);
                if __goes { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __link)); }
                if __main { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __root)); }
                __node
            },
            |__svg| markup(__svg),
        )
    }};
}
