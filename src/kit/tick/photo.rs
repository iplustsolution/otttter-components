pub mod hash;

use super::photo_css as css;
use super::{part, Kid, Part};
use crate::kit::many_css::{hex, hue};
use crate::kit::{cx, MUTED};
use crate::look::{hash as sum, initials, short_hash};
use crate::{icons, Color, Num, Radius, Rows, Strs, Variant, Visual};

const PLACES: [&str; 6] = ["under", "over", "side", "peek", "slide", "tooltip"];
const HOVERS: [&str; 8] = ["zoom", "color", "lift", "blur", "straight", "gray", "sepia", "vivid"];
const REVEALS: [&str; 5] = ["wipe", "curtain", "blinds", "pixels", "iris"];
const DIRECT: [&str; 9] = ["top", "bottom", "left", "right", "center", "top left", "top right", "bottom left", "bottom right"];

props! {
    Photo [
        "tile", "video", "wide", "portrait", "zoom", "eager", "contain", "center",
        "priority", "skeleton", "fade", "retry", "lens", "pan",
        "circle", "squircle", "hexagon", "blob", "arch", "heart", "star", "torn", "ticket", "diamond", "brush", "cut",
        "polaroid", "filmstrip", "stamp", "postcard", "framed", "laptop", "browser", "tablet", "watch", "stack", "tape", "clip",
        "sepia", "duotone", "vintage", "noir", "vivid", "night",
        "grain", "vignette", "scrim", "aurora", "reflect", "cast", "tilt", "drift", "parallax",
        "over", "side", "peek", "slide", "tooltip",
        "play", "like", "save", "describe"
    ] {
        src: String,
        alt: String,
        caption: String,
        ratio: String,
        width: Num,
        height: Num,
        img_class: String,
        frame_class: String,
        caption_class: String,
        avif: String,
        webp: String,
        phone: String,
        dark: String,
        srcset: String,
        sizes: String,
        double: String,
        blur: String,
        fallback: String,
        broken: String,
        retry_text: String,
        focus: String,
        mask: String,
        frame: String,
        filter: String,
        hover: String,
        reveal: String,
        place: String,
        site: String,
        fig: Num,
        title: String,
        badge: String,
        tags: Strs,
        price: String,
        by: String,
        face: String,
        date: String,
        spot: String,
        credit: String,
        pins: Rows,
        href: String,
        swap: String,
        film: String,
        before: String,
        sides: Strs,
        liked: bool,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub seen: bool,
    pub lost: u8,
    pub tries: u32,
    pub cut: f64,
    pub spot: Option<(f64, f64)>,
}

impl Default for Snap {
    fn default() -> Self {
        Snap { seen: false, lost: 0, tries: 0, cut: 50.0, spot: None }
    }
}

impl Snap {
    pub fn heard(&self) -> bool {
        self.seen || self.lost > 0
    }

    pub fn load(&mut self) {
        self.seen = true;
    }

    pub fn fail(&mut self) {
        self.lost = (self.lost + 1).min(2);
        self.seen = false;
    }

    pub fn again(&mut self) {
        *self = Snap { tries: self.tries + 1, cut: self.cut, ..Snap::default() };
    }

    pub fn cut(&mut self, value: &str) {
        if let Some(cut) = value.parse::<f64>().ok().filter(|cut| cut.is_finite()) {
            self.cut = cut.clamp(0.0, 100.0);
        }
    }
}

#[derive(Default)]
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

    fn rule(&mut self, rule: String) {
        if !self.rules.contains(&rule) {
            self.rules.push(rule);
        }
    }

    fn class(&mut self, css: &str) -> String {
        let name = format!("ot-ph-{}", short_hash(css));
        self.rule(format!(".{name}{{{css}}}"));
        name
    }
}

pub enum Behind {
    Paint(String),
    Picture(String),
}

pub fn behind(text: &str) -> Option<Behind> {
    let text = text.trim();
    let hexed = text.strip_prefix('#').is_some_and(|rest| matches!(rest.len(), 3 | 4 | 6 | 8) && rest.bytes().all(|letter| letter.is_ascii_hexdigit()));
    let mixed = ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("].iter().any(|start| text.starts_with(start)) && text.ends_with(')') && text.chars().all(|letter| letter.is_ascii_alphanumeric() || "(),.%/ -".contains(letter));
    if hexed || mixed {
        return Some(Behind::Paint(text.into()));
    }
    if let Some(color) = Color::parse(text) {
        return Some(Behind::Paint(hex(hue(color)).into()));
    }
    let address = ["/", "http", "data:", "./"].iter().any(|start| text.starts_with(start));
    match hash::preview(text) {
        Some(picture) if !address => Some(Behind::Picture(picture)),
        _ => address.then(|| Behind::Picture(text.into())),
    }
}

fn percent(text: &str) -> Option<f64> {
    text.trim().trim_end_matches('%').parse::<f64>().ok().filter(|number| number.is_finite()).map(|number| number.clamp(0.0, 100.0))
}

pub fn aim(text: &str) -> Option<String> {
    let text = text.trim();
    if DIRECT.contains(&text) {
        return Some(text.into());
    }
    let (x, y) = text.split_once([' ', ','])?;
    Some(format!("{}% {}%", percent(x)?, percent(y)?))
}

fn icon<N>(picture: impl Into<Visual>) -> Kid<N> {
    Kid::from(picture.into())
}

impl<N> Photo<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn choice(&self, given: &Option<String>, known: &[&'static str]) -> Option<&'static str> {
        let given = given.as_deref().map(str::trim);
        known.iter().copied().find(|name| given == Some(*name)).or_else(|| known.iter().copied().find(|name| self.has(name)))
    }

    fn aspect(&self) -> &'static str {
        let look = &self.look;
        let by_word = if look.has("tile") {
            "aspect-square"
        } else if look.has("video") {
            "aspect-video"
        } else if look.has("wide") {
            "aspect-[21/9]"
        } else if look.has("portrait") {
            "aspect-[3/4]"
        } else {
            match (self.masked(), self.framed()) {
                (Some("circle" | "squircle" | "blob" | "heart" | "star" | "diamond"), _) | (_, Some("watch")) => "aspect-square",
                (_, Some("phone")) => "aspect-[9/19]",
                _ => "",
            }
        };
        match self.ratio.as_deref().map(str::trim) {
            Some("square" | "1/1" | "1:1") => "aspect-square",
            Some("video" | "16/9" | "16:9") => "aspect-video",
            Some("wide" | "21/9" | "21:9") => "aspect-[21/9]",
            Some("portrait" | "3/4" | "3:4") => "aspect-[3/4]",
            Some("4/3" | "4:3") => "aspect-[4/3]",
            Some("3/2" | "3:2") => "aspect-[3/2]",
            Some("4/5" | "4:5") => "aspect-[4/5]",
            Some("9/16" | "9:16" | "story") => "aspect-[9/16]",
            _ => by_word,
        }
    }

    fn own_ratio(&self) -> Option<String> {
        let (wide, tall) = self.ratio.as_deref()?.trim().split_once(['/', ':'])?;
        let side = |text: &str| text.trim().parse::<f64>().ok().filter(|side| side.is_finite() && *side > 0.0);
        let known = ["1/1", "16/9", "21/9", "3/4", "4/3", "3/2", "4/5", "9/16"].contains(&format!("{}/{}", wide.trim(), tall.trim()).as_str());
        (!known).then_some(())?;
        Some(format!("aspect-ratio:{}/{}", side(wide)?, side(tall)?))
    }

    fn masked(&self) -> Option<&'static str> {
        self.choice(&self.mask, &css::MASKS.map(|(name, _)| name))
    }

    fn framed(&self) -> Option<&'static str> {
        self.choice(&self.frame, &css::frames().collect::<Vec<_>>())
    }

    fn filtered(&self) -> Option<&'static str> {
        self.choice(&self.filter, &css::FILTERS.map(|(name, _)| name))
    }

    fn hovered(&self) -> Option<&'static str> {
        let given = self.hover.as_deref().map(str::trim)?;
        HOVERS.into_iter().find(|name| *name == given)
    }

    fn placed(&self) -> &'static str {
        let usual = if self.hover.as_deref() == Some("peek") { "peek" } else { "under" };
        self.choice(&self.place, &PLACES).unwrap_or(usual)
    }

    fn frame_classes(&self, sized: bool) -> String {
        let look = &self.look;
        let extra = match look.variant {
            _ if look.has("cast") => "",
            Some(Variant::Shadow | Variant::Raised | Variant::Glow) => "shadow-xl shadow-stone-900/15 dark:shadow-black/40",
            Some(Variant::Outline) => "p-1 ring-1 ring-stone-900/15 dark:ring-white/15",
            Some(Variant::Glass) => "border border-white/40 p-1.5 backdrop-blur-md dark:border-white/10",
            _ if self.masked().is_some() => "",
            _ => "ring-1 ring-stone-900/5 dark:ring-white/10",
        };
        let round = if self.masked().is_some() || self.framed().is_some() { "" } else { look.radius_or(Radius::Lg).class() };
        crate::tw(&cx(&["relative overflow-hidden bg-stone-100 dark:bg-stone-800", round, if sized { "" } else { self.aspect() }, extra]), self.frame_class.as_deref())
    }

    fn img_classes(&self, sized: bool) -> String {
        let look = &self.look;
        let inner_radius = if matches!(look.variant, Some(Variant::Outline | Variant::Glass)) { look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-sm", "rounded-md", "rounded-lg", "rounded-xl", "rounded-full"]) } else { "" };
        let free = self.aspect().is_empty() && !sized;
        crate::tw(
            &cx(&[
                "block w-full",
                if free { "h-auto" } else { "h-full" },
                if look.has("contain") { "object-contain" } else { "object-cover" },
                inner_radius,
                if look.has("zoom") { "transition-transform duration-500 ease-out group-hover/photo:scale-105 motion-reduce:transition-none" } else { "" },
                css::MISSING,
                if free { css::STRUT } else { "" },
            ]),
            self.img_class.as_deref(),
        )
    }

    fn caption_classes(&self) -> String {
        crate::tw(&cx(&["mt-2.5 text-sm leading-6", MUTED, if self.has("center") { "text-center" } else { "" }]), self.caption_class.as_deref())
    }

    fn sources(&self) -> Vec<Part<N>> {
        let source = |given: &Option<String>, name: &'static str, value: &str| given.clone().map(|address| part("source", "").set("srcset", address).set(name, value));
        [source(&self.phone, "media", "(max-width: 640px)"), source(&self.avif, "type", "image/avif"), source(&self.webp, "type", "image/webp")].into_iter().flatten().collect()
    }

    fn talks(&self) -> bool {
        self.title.is_some() || self.tags.is_some() || self.price.is_some() || self.by.is_some() || self.date.is_some() || self.spot.is_some() || self.fig.is_some()
    }

    fn words(&mut self, ink: &mut Ink, tag: &'static str) -> Option<Part<N>> {
        if !self.talks() && self.caption.is_none() {
            return None;
        }
        ink.want("words");
        let mut kids: Vec<Part<N>> = Vec::new();
        kids.extend(self.title.take().map(|title| part("p", "ot-ph-title").say(title)));
        let caption = self.caption.take();
        if caption.is_some() || self.fig.is_some() {
            let mut line = part("p", "");
            if let Some(fig) = self.fig.take() {
                line = line.add(part("span", "ot-ph-fig").say(format!("Fig. {fig} ")));
            }
            kids.push(line.say(caption.unwrap_or_default()));
        }
        kids.extend(self.price.take().map(|price| part("p", "ot-ph-price").say(price)));
        let mut line: Vec<Part<N>> = Vec::new();
        if let Some(by) = self.by.take() {
            let face = match self.face.take() {
                Some(face) => part("img", "ot-ph-face").set("src", face).set("alt", "").set("loading", "lazy").set("width", "24").set("height", "24"),
                None => part("span", "ot-ph-face").set("aria-hidden", "true").say(initials(&by)),
            };
            line.push(part("span", "").add(face).say(by));
        }
        line.extend(self.date.take().map(|date| part("span", "").add(icon(icons::calendar())).say(date)));
        line.extend(self.spot.take().map(|spot| part("span", "").add(icon(icons::map_pin())).say(spot)));
        if !line.is_empty() {
            kids.push(part("div", "ot-ph-line").all(line));
        }
        if let Some(tags) = self.tags.take().filter(|tags| !tags.is_empty()) {
            kids.push(part("div", "ot-ph-tags").all(tags.iter().map(|tag| part("span", "").say(tag.clone()))));
        }
        let class = crate::tw(&cx(&["ot-ph-words", if self.has("center") { "justify-items-center text-center" } else { "" }]), self.caption_class.as_deref());
        Some(part(tag, class).all(kids))
    }

    fn image(&mut self, alt: String, classes: String, snap: Option<&Snap>) -> Part<N> {
        let spare = self.fallback.clone().filter(|_| snap.is_some_and(|snap| snap.lost == 1));
        let first = self.src.clone().unwrap_or_default();
        let address = match (&spare, snap) {
            (Some(spare), _) => spare.clone(),
            (None, Some(snap)) if snap.tries > 0 && !first.starts_with("data:") => format!("{first}#{}", snap.tries),
            _ => first,
        };
        let soon = self.has("eager") || self.has("priority");
        let double = self.double.clone().map(|double| format!("{} 1x, {double} 2x", self.src.clone().unwrap_or_default()));
        let mut image = part("img", classes)
            .set("src", address)
            .set("alt", alt)
            .set("loading", if soon { "eager" } else { "lazy" })
            .set("decoding", "async")
            .put("width", self.width.map(|side| side.to_string()))
            .put("height", self.height.map(|side| side.to_string()))
            .put("srcset", self.srcset.clone().or(double).filter(|_| spare.is_none()))
            .put("sizes", self.sizes.clone().filter(|_| spare.is_none()))
            .put("fetchpriority", self.has("priority").then(|| "high".into()));
        image.main = true;
        image
    }

    fn plain(&self) -> bool {
        const OLD: [&str; 9] = ["tile", "video", "wide", "portrait", "zoom", "eager", "contain", "center", "priority"];
        let extra = [&self.blur, &self.focus, &self.mask, &self.frame, &self.filter, &self.hover, &self.reveal, &self.place, &self.badge, &self.credit, &self.href, &self.swap, &self.film, &self.dark];
        self.look.words.iter().all(|word| OLD.contains(word)) && extra.iter().all(|given| given.is_none()) && !self.talks() && self.pins.is_none() && self.own_ratio().is_none()
    }

    pub fn draw(mut self, live: Option<(Snap, String)>) -> Part<N> {
        let alt = self.alt.take().unwrap_or_default();
        let kids = std::mem::take(&mut self.kids);
        let sources = self.sources();
        let inside = |image: Part<N>, sources: Vec<Part<N>>| if sources.is_empty() { image } else { part("picture", "contents").all(sources).add(image) };
        if self.plain() && live.is_none() {
            let classes = self.img_classes(false);
            let image = self.image(alt, classes, None);
            let caption_class = self.caption_classes();
            let caption = self.caption.take().map(|caption| part("figcaption", caption_class).say(caption));
            let frame = part("div", self.frame_classes(false)).add(inside(image, sources));
            let figure = part("figure", self.look.finish("group/photo block w-full min-w-0")).put("id", self.look.id.take()).add(frame).all(caption);
            return with_own(figure, kids);
        }
        self.dressed(alt, kids, sources, live)
    }

    fn dressed(mut self, alt: String, kids: Vec<N>, sources: Vec<Part<N>>, live: Option<(Snap, String)>) -> Part<N> {
        let mut ink = Ink::default();
        ink.want("base");
        ink.want("print");
        let snap = live.as_ref().map(|(snap, _)| *snap);
        let (mask, frame, filter, place, hover) = (self.masked(), self.framed(), self.filtered(), self.placed(), self.hovered());
        let address = self.src.clone().unwrap_or_default();
        let sized = self.own_ratio();
        let mut frame_class = self.frame_classes(sized.is_some());
        let mut join = |class: String| {
            frame_class.push(' ');
            frame_class.push_str(&class);
        };
        join("ot-ph-box".into());
        if let Some(ratio) = &sized {
            join(ink.class(ratio));
        }
        if let Some(cut) = mask.and_then(css::mask) {
            join(ink.class(&cut));
        }
        let mut pictured = cx(&[&self.img_classes(sized.is_some()), "ot-ph-main"]);
        let mut laid = cx(&["ot-ph-lay", if self.has("contain") { "object-contain" } else { "object-cover" }]);
        if let Some(focus) = self.focus.as_deref().and_then(aim) {
            let class = ink.class(&format!("object-position:{focus}"));
            pictured = format!("{pictured} {class}");
            laid = format!("{laid} {class}");
        }
        if let Some((name, value)) = css::FILTERS.iter().find(|(name, _)| Some(*name) == filter) {
            ink.want("filter");
            ink.rule(format!(".ot-ph-f-{name}{{filter:{value}}}"));
            pictured = format!("{pictured} ot-ph-f-{name}");
            laid = format!("{laid} ot-ph-f-{name}");
        }
        match hover {
            Some("color") => ink.want("undo"),
            Some("zoom") => {
                ink.want("filter");
                ink.want("grow");
            }
            Some("lift") => ink.want("lift"),
            Some("blur") => {
                ink.want("filter");
                ink.want("blur");
            }
            Some("straight") => ink.want("tilt"),
            Some(name) => {
                ink.want("filter");
                if let Some((_, value)) = css::FILTERS.iter().find(|(known, _)| *known == name) {
                    ink.rule(format!("@media(hover:hover){{.ot-ph:is(:hover,:focus-within) .ot-ph-w-{name}{{filter:{value}}}}}"));
                    pictured = format!("{pictured} ot-ph-w-{name}");
                }
            }
            None => {}
        }
        for word in ["tilt", "drift", "parallax", "grain", "vignette", "reflect", "aurora", "vintage", "night", "duotone"] {
            if self.has(word) || filter == Some(word) {
                ink.want(word);
            }
        }
        if self.has("cast") {
            join(ink.class(&css::cast()));
        }
        if self.dark.is_some() {
            pictured = format!("{pictured} dark:hidden");
        }
        let hued = filter == Some("duotone") || self.badge.is_some() || self.pins.is_some() || place == "slide";
        let hue_class = if hued && (self.look.color.is_some() || filter == Some("duotone")) { ink.class(&format!("--ph-hue:{}", hex(hue(self.look.color.unwrap_or(Color::Indigo))))) } else { String::new() };

        let link_name = self.title.clone().or_else(|| Some(alt.clone()).filter(|alt| !alt.is_empty())).unwrap_or_else(|| "Open".into());
        let described = alt.clone();
        let mut image = self.image(alt.clone(), pictured, snap.as_ref());
        if snap.is_some() {
            image = image.set("data-ph-do", "main");
        }
        let lost = snap.is_some_and(|snap| snap.lost > 1 || snap.lost == 1 && self.fallback.is_none());
        let picture = if sources.is_empty() || snap.is_some_and(|snap| snap.lost > 0) { image } else { part("picture", "contents").all(sources).add(image) };
        let mut inner: Vec<Part<N>> = Vec::new();
        match self.blur.as_deref().and_then(behind) {
            Some(Behind::Paint(paint)) => {
                ink.want("back");
                inner.push(part("span", format!("ot-ph-back {}", ink.class(&format!("background:{paint}")))).set("aria-hidden", "true"));
            }
            Some(Behind::Picture(small)) => {
                ink.want("back");
                inner.push(part("img", "ot-ph-back").set("src", small).set("alt", "").set("aria-hidden", "true").set("loading", "eager"));
            }
            None => {}
        }
        inner.push(picture);
        let lay = |source: String, class: &str| part("img", cx(&[&laid, class])).set("src", source).set("alt", "").set("aria-hidden", "true").set("loading", "lazy").set("decoding", "async");
        if let Some(dark) = self.dark.take() {
            ink.want("dark");
            let strut = if self.aspect().is_empty() && sized.is_none() { "hidden dark:block w-full h-auto" } else { "hidden dark:block w-full h-full" };
            inner.push(part("img", cx(&[strut, if self.has("contain") { "object-contain" } else { "object-cover" }, css::MISSING])).set("src", dark).set("alt", alt).set("loading", "lazy").set("decoding", "async"));
        }
        if let Some(swap) = self.swap.take() {
            ink.want("filter");
            ink.want("swap");
            inner.push(lay(swap, "ot-ph-swap"));
        }
        if let Some(film) = self.film.take() {
            ink.want("film");
            inner.push(part("video", "ot-ph-lay ot-ph-film").set("src", film).set("poster", address.clone()).set("autoplay", "").set("muted", "").set("loop", "").set("playsinline", "").set("aria-hidden", "true").set("tabindex", "-1"));
        }
        if let (Some(before), Some(snap), Some((_, mark))) = (self.before.take(), snap, &live) {
            ink.want("compare");
            let sides = self.sides.take().unwrap_or_default();
            let named = |at: usize, usual: &str| sides.iter().nth(at).cloned().unwrap_or_else(|| usual.into());
            inner.push(lay(before, "ot-ph-old"));
            inner.push(part("span", "ot-ph-side").set("data-side", "left").set("aria-hidden", "true").say(named(0, "Before")));
            inner.push(part("span", "ot-ph-side").set("data-side", "right").set("aria-hidden", "true").say(named(1, "After")));
            inner.push(part("input", "ot-ph-range").set("type", "range").set("min", "0").set("max", "100").set("step", "0.5").set("value", snap.cut.to_string()).set("aria-label", format!("{} or {}", named(0, "Before"), named(1, "After"))).set("aria-valuetext", format!("{:.0}% {}", snap.cut, named(0, "Before"))).set("data-ph-do", "cut"));
            inner.push(part("span", "ot-ph-bar").set("aria-hidden", "true"));
            ink.rule(format!(".ot-ph-{mark}{{--ph-cut:{:.1}%}}", snap.cut));
            join(format!("ot-ph-{mark}"));
        }
        if filter == Some("duotone") {
            inner.push(veil("ot-ph-duo"));
            inner.push(veil("ot-ph-duo"));
        }
        if matches!(filter, Some("vintage" | "night")) {
            inner.push(veil("ot-ph-tint"));
        }
        for (word, class) in [("grain", "ot-ph-grain"), ("vignette", "ot-ph-shade")] {
            if self.has(word) {
                inner.push(veil(class));
            }
        }
        let over = matches!(place, "over" | "peek" | "slide");
        if self.has("scrim") || matches!(place, "over" | "peek") {
            ink.want("scrim");
            inner.push(veil("ot-ph-scrim"));
        }
        if matches!(place, "peek" | "slide" | "side" | "tooltip" | "over") {
            ink.want(if place == "slide" || place == "peek" { "over" } else { place });
            ink.want(place);
        }
        let framed_words = matches!(frame, Some("polaroid" | "postcard" | "stamp" | "clip")) && place == "under";
        let said = self.words(&mut ink, if over || framed_words || place == "tooltip" { "div" } else { "figcaption" });
        let (mut in_frame, mut in_outer, mut in_figure) = (None, None, None);
        if over {
            in_frame = said.map(|said| said.set("data-over", ""));
        } else if place == "tooltip" {
            in_outer = said.map(|said| said.set("data-tip", ""));
        } else if framed_words {
            in_outer = said;
        } else {
            in_figure = said;
        }
        inner.extend(in_frame);
        if let Some(credit) = self.credit.take() {
            ink.want("credit");
            inner.push(part("span", "ot-ph-credit").say(credit));
        }
        if self.has("play") {
            ink.want("play");
            inner.push(part("span", "ot-ph-play").set("aria-hidden", "true").add(icon(icons::play())));
        }
        if let Some(href) = self.href.take() {
            ink.want("link");
            inner.push(part("a", "ot-ph-go").set("href", href).set("aria-label", link_name));
        }
        if let (true, Some(snap), Some((_, mark))) = (self.has("lens") || self.has("pan"), snap, &live) {
            ink.want("lens");
            if let Some((x, y)) = snap.spot {
                let glass = if self.has("lens") { format!(";clip-path:circle(1.8rem at {x:.0}px {y:.0}px)") } else { String::new() };
                ink.rule(format!(".ot-ph-{mark} .ot-ph-lens{{transform-origin:{x:.0}px {y:.0}px;transform:scale(2.5){glass}}}.ot-ph-{mark} .ot-ph-rim{{left:{x:.0}px;top:{y:.0}px}}"));
                inner.push(lay(address.clone(), "ot-ph-lens"));
                if self.has("lens") {
                    inner.push(part("span", "ot-ph-rim").set("aria-hidden", "true"));
                }
            }
            join(format!("ot-ph-{mark}"));
            inner.push(part("span", "ot-ph-catch").set("aria-hidden", "true").set("data-ph-do", "lens"));
        }
        if self.badge.is_some() || self.has("like") || self.has("save") {
            ink.want("corner");
            let mut top = part("div", "ot-ph-top");
            top = top.all(self.badge.take().map(|badge| part("span", "ot-ph-badge").say(badge))).add(part("span", "ot-ph-gap"));
            if self.has("like") {
                ink.want("beat");
                let tick = part("input", "").set("type", "checkbox").set("aria-label", "Like").when(self.liked == Some(true), "checked", "").set("data-ph-do", "like");
                top = top.add(part("label", "ot-ph-key").add(tick).add(icon(icons::heart())));
            }
            if self.has("save") {
                top = top.add(part("a", "ot-ph-key").set("href", address.clone()).set("download", "").set("aria-label", "Save the picture").add(icon(icons::download())));
            }
            inner.push(top);
        }
        if self.has("describe") && !described.is_empty() {
            ink.want("note");
            inner.push(part("details", "ot-ph-alt").add(part("summary", "").set("aria-label", "Show the description").say("ALT")).add(part("p", "").say(described.clone())));
        }
        if lost {
            ink.want("lost");
            let sign = part("div", "ot-ph-lost").add(icon(icons::image_off())).add(part("p", "").say(self.broken.take().or_else(|| Some(described).filter(|text| !text.is_empty())).unwrap_or_else(|| "This picture could not be loaded".into())));
            let key = self.has("retry").then(|| part("button", "").set("type", "button").set("data-ph-do", "retry").add(icon(icons::refresh_cw())).say(self.retry_text.take().unwrap_or_else(|| "Try again".into())));
            inner.push(sign.all(key));
        }
        let reveal = self.choice(&self.reveal, &REVEALS);
        if let Some(reveal) = reveal {
            ink.want(reveal);
            ink.want("reveal");
            join("ot-ph-show".into());
        }
        let mut boxed = part("div", frame_class).when(lost, "data-lost", "");
        if self.has("fade") || self.has("skeleton") {
            ink.want("wait");
            ink.want("filter");
            boxed = boxed.when(snap.is_some_and(|snap| !snap.heard()), "data-wait", if self.has("skeleton") { "skeleton" } else { "fade" });
        }
        boxed = boxed.all(inner);

        let pins: Vec<Part<N>> = self.pins.take().iter().flat_map(Rows::iter).enumerate().filter_map(|(at, pin)| self.pin(at, pin, &mut ink)).collect();
        let around = frame.is_some() || !pins.is_empty() || in_outer.is_some() || self.has("aurora") || self.has("tilt") || matches!(hover, Some("lift" | "straight"));
        let body = if around {
            let mut outer = part("div", "ot-ph-out").put("data-f", frame.map(Into::into));
            if self.has("aurora") {
                outer = outer.add(part("img", "ot-ph-aura").set("src", address.clone()).set("alt", "").set("aria-hidden", "true").set("loading", "lazy"));
            }
            if let Some(frame) = frame {
                ink.want(frame);
            }
            if frame == Some("browser") {
                outer = outer.add(part("div", "ot-ph-site").set("aria-hidden", "true").say(self.site.take().unwrap_or_default()));
            }
            outer.add(boxed).all(pins).all(in_outer)
        } else {
            boxed
        };
        let words = css::marks(&ink.names);
        let base = cx(&["ot-ph group/photo w-full min-w-0", css::PAINT, &hue_class]);
        let mut figure = part("figure", self.look.finish(&base)).put("id", self.look.id.take()).put("data-ph", (!words.is_empty()).then(|| words.join(" "))).add(body);
        if self.has("reflect") {
            figure = figure.add(part("div", "ot-ph-pool").set("aria-hidden", "true").add(part("img", "block w-full h-auto").set("src", address).set("alt", "").set("loading", "lazy")));
        }
        let figure = with_own(figure.all(in_figure), kids);
        figure.add(part("style", "").say(css::sheet(&ink.names, &ink.rules)))
    }

    fn pin(&self, at: usize, pin: &[String], ink: &mut Ink) -> Option<Part<N>> {
        let (x, y, title) = (percent(pin.first()?)?, percent(pin.get(1)?)?, pin.get(2)?);
        ink.want("pins");
        let place = ink.class(&format!("left:{x}%;top:{y}%"));
        let group = format!("pins{}", sum(self.src.as_deref().unwrap_or_default()));
        let note = part("div", "").add(part("b", "").say(title.clone())).all(pin.get(3).map(|text| part("span", "").say(text.clone())));
        Some(part("details", format!("ot-ph-pin {place}")).set("name", group).when(x > 55.0, "data-end", "").when(y > 60.0, "data-high", "").add(part("summary", "").set("aria-label", title.clone()).say((at + 1).to_string())).add(note))
    }
}

fn veil<N>(class: &str) -> Part<N> {
    part("span", format!("ot-ph-veil {class}")).set("aria-hidden", "true")
}

fn with_own<N>(mut figure: Part<N>, kids: Vec<N>) -> Part<N> {
    figure.kids.extend(kids.into_iter().map(Kid::Own));
    figure
}

#[macro_export]
macro_rules! photo {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__snap!(@need $p $a $b $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start photo Photo; src: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start photo Photo; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __snap {
    (@need $p:ident $a:tt $b:tt []) => { $crate::__snap!(@draw $p $a $b []) };
    (@need $p:ident $a:tt $b:tt $o:tt) => {{
        let __snap: State<$crate::kit::photo::Snap> = state(::core::default::Default::default());
        let __mark = uid();
        effect((), move || {
            timer::after(900, move || if !__snap.get().heard() { __snap.update(|__now| __now.tries += 1) });
        });
        $crate::__snap!(@draw $p $a $b [__snap __mark])
    }};
    (@draw $p:ident [$($a:tt)*] [$($b:expr)?] [$($snap:ident $mark:ident)?]) => {{
        let mut __own: ::std::vec::Vec<::otttter::Attr> = match img![$($a)*] { Node::Element { attrs: __attrs, .. } => __attrs, _ => ::std::vec::Vec::new() };
        $(
            let __liked: State<bool> = $b;
            $p.liked = ::core::option::Option::Some(__liked.get());
        )?
        let __live: ::core::option::Option<($crate::kit::photo::Snap, ::std::string::String)> = $crate::__snap!(@now $($snap $mark)?);
        $crate::kit::badge::build(
            $p.draw(__live),
            &mut |__tag, __attrs, __kids, __main| {
                let mut __does = ::core::option::Option::None;
                let mut __mine: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::with_capacity(__attrs.len() + 2);
                for (__name, __value) in __attrs {
                    if __name == "data-ph-do" {
                        __does = ::core::option::Option::Some(__value);
                    } else {
                        __mine.push(::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) });
                    }
                }
                let __does: ::core::option::Option<::std::string::String> = __does;
                match __does.as_deref() {
                    $(::core::option::Option::Some("like") => {
                        let __liked: State<bool> = $b;
                        __mine.retain(|__attr| __attr.name != "checked");
                        __mine.push(::otttter::Attr { name: "checked", value: ::otttter::Value::Bool(__liked.get()) });
                        __mine.push($crate::__snap!(@on "change", move |__event: ::otttter::Event| __liked.set(__event.checked)));
                    },)?
                    $(
                        ::core::option::Option::Some("main") => {
                            __mine.push($crate::__snap!(@on "load", move |_: ::otttter::Event| $snap.update(|__now| __now.load())));
                            __mine.push($crate::__snap!(@on "error", move |_: ::otttter::Event| $snap.update(|__now| __now.fail())));
                        }
                        ::core::option::Option::Some("retry") => __mine.push($crate::__snap!(@on "click", move |_: ::otttter::Event| $snap.update(|__now| __now.again()))),
                        ::core::option::Option::Some("cut") => __mine.push($crate::__snap!(@on "input", move |__event: ::otttter::Event| $snap.update(|__now| __now.cut(&__event.value)))),
                        ::core::option::Option::Some("lens") => {
                            for __name in ["pointermove", "pointerdown"] {
                                __mine.push($crate::__snap!(@on __name, move |__event: ::otttter::Event| $snap.update(|__now| __now.spot = ::core::option::Option::Some((__event.offset_x, __event.offset_y)))));
                            }
                            for __name in ["pointerleave", "pointercancel"] {
                                __mine.push($crate::__snap!(@on __name, move |_: ::otttter::Event| $snap.update(|__now| __now.spot = ::core::option::Option::None)));
                            }
                        }
                    )?
                    _ => {}
                }
                let __node = Node::element(__tag, __mine, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
    (@on $name:expr, $run:expr) => { ::otttter::Attr { name: $name, value: ::otttter::Value::Handler(::otttter::EventHandler::new($run)) } };
    (@now) => { ::core::option::Option::None };
    (@now $snap:ident $mark:ident) => { ::core::option::Option::Some(($snap.get(), $mark)) };
}
