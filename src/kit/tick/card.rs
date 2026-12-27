pub mod art;
pub mod rich;
pub mod set;

use super::card_css::{self as css, cut, Edge, MIXES, PLAIN};
use super::{part, sign, Kid, Part};
use crate::kit::display::{muted, panel_round, surface, tile_paint, PADDING, TILE, TILES};
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::text::level_of;
use crate::kit::{cx, fx, Badge, FOCUS_RING};
use crate::{icons, Color, Look, Num, Radius, Strs, Variant, Visual};

const FOOT_PADDING: [&str; 5] = ["px-3 py-2", "px-4 py-3", "px-5 py-3.5 sm:px-6", "px-6 py-4 sm:px-8", "px-8 py-5 sm:px-10"];
const GAP: [&str; 5] = ["gap-2", "gap-3", "gap-4", "gap-5", "gap-6"];
const TITLES: [&str; 5] = ["text-sm", "text-base", "text-lg", "text-xl", "text-2xl"];
const LIFT: &str = "hover:-translate-y-1 hover:shadow-[0_30px_60px_-24px_rgba(28,25,23,0.35)] dark:hover:shadow-[0_30px_60px_-24px_rgba(0,0,0,0.9)]";
const SKINS: [&str; 10] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper", "noise"];
const AIMED: [&str; 5] = ["tilt", "magnetic", "glare", "spotlight", "halo"];
const TINTED: [&str; 7] = ["spotlight", "halo", "rim", "draw", "select", "pick", "flash"];
const RATIOS: [(&str, &str); 11] = [
    ("16/9", "aspect-[16/9]"), ("4/3", "aspect-[4/3]"), ("3/2", "aspect-[3/2]"), ("1/1", "aspect-square"), ("4/5", "aspect-[4/5]"), ("3/4", "aspect-[3/4]"),
    ("2/3", "aspect-[2/3]"), ("9/16", "aspect-[9/16]"), ("21/9", "aspect-[21/9]"), ("2/1", "aspect-[2/1]"), ("5/4", "aspect-[5/4]"),
];
const SPOTS: [(&str, &str); 5] = [("top", "object-top"), ("bottom", "object-bottom"), ("left", "object-left"), ("right", "object-right"), ("center", "object-center")];
const CLAMPS: [&str; 6] = ["line-clamp-1", "line-clamp-2", "line-clamp-3", "line-clamp-4", "line-clamp-5", "line-clamp-6"];
const PLACES: [(&str, &str); 4] = [("top-left", "left-3 top-3"), ("top-right", "right-3 top-3"), ("bottom-left", "bottom-3 left-3"), ("bottom-right", "bottom-3 right-3")];
const CURVES: [&str; 6] = ["[--cd-c:0rem]", "[--cd-c:0.5rem]", "[--cd-c:0.75rem]", "[--cd-c:1rem]", "[--cd-c:1.5rem]", "[--cd-c:2rem]"];
const INNER: [&str; 6] = ["rounded-none", "rounded-[0.25rem]", "rounded-[0.35rem]", "rounded-[0.55rem]", "rounded-2xl", "rounded-3xl"];
const HOT_ROUND: [&str; 6] = ["after:rounded-none", "after:rounded-lg", "after:rounded-xl", "after:rounded-2xl", "after:rounded-3xl", "after:rounded-[2rem]"];
const TEXTS: [&str; 5] = ["text-xs", "text-sm", "text-[0.9375rem]", "text-base", "text-lg"];
const PRICES: [&str; 5] = ["text-base", "text-lg", "text-xl", "text-2xl", "text-3xl"];
const SOLID_SHADOW: &str = "shadow-[inset_0_1px_0_rgba(255,255,255,0.7),0_1px_2px_rgba(0,0,0,0.04),0_12px_32px_-16px_rgba(28,25,23,0.18)] dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.06),0_12px_32px_-16px_rgba(0,0,0,0.8)]";
const PASSIVE: &str = "pointer-events-none [&_:is(a,button,input,select,textarea,label,summary,video,audio,iframe,dialog,[tabindex],[popover])]:pointer-events-auto";
const READABLE: &str = "[&_:is(p,li,dt,dd,pre,blockquote,table)]:pointer-events-auto";
const HOT: &str = "ot-cd-go cursor-pointer text-left text-inherit no-underline [font:inherit] [letter-spacing:inherit] focus-visible:outline-0 after:absolute after:inset-0 after:-z-10 after:content-[''] focus-visible:after:outline-2 focus-visible:after:outline-offset-2 after:[outline-color:inherit]";
const UNDER: &str = "decoration-current/30 decoration-2 underline-offset-4 group-hover/card:underline";
const TAP: &str = "ot-cd-do inline-flex cursor-pointer select-none items-center gap-1.5 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2";
const ROUND_TAP: &str = "grid size-8 place-items-center rounded-full opacity-70 transition hover:bg-current/10 hover:opacity-100 [&_svg]:size-4";
const PILL: &str = "inline-flex items-center rounded-full border border-current/10 bg-current/[0.05] px-2.5 py-1 text-xs font-medium leading-none";
const HEART: &str = "ot-cd-heart inline-flex h-9 min-w-9 cursor-pointer select-none items-center justify-center gap-1.5 rounded-full px-2 text-sm font-semibold tabular-nums has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 [&_svg]:size-[1.35rem]";
const TICK: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"#fff\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"size-3.5!\" aria-hidden=\"true\"><path d=\"M3.4 8.6l2.9 2.9 6.2-6.8\"/></svg>";
const OUTER: [&str; 26] = [
    "w-", "h-", "size-", "min-w-", "max-w-", "min-h-", "max-h-", "m-", "mx-", "my-", "mt-", "mb-", "ml-", "mr-", "ms-", "me-", "col-", "row-", "order-", "self-", "justify-self-", "basis-", "grow", "shrink", "flex-1", "z-",
];
const PAINTS: [&str; 7] = ["bg-", "from-", "via-", "to-", "backdrop-", "border", "shadow"];

props! {
    Card [
        "hover", "horizontal", "center",
        "cover", "inset", "reverse", "zoom", "duotone", "parallax",
        "like", "save", "flip", "flip_hover", "expand", "collapse", "shut", "select", "pick", "dismiss", "undo", "modal",
        "loading", "busy", "disabled", "done", "empty",
        "lift", "press", "tilt", "glare", "spotlight", "halo", "magnetic", "rim", "beam", "draw", "shine", "shimmer",
        "notch", "fold", "stack", "window", "phone", "polaroid", "bar", "drag",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper", "noise", "grid", "dots",
        "view", "divided"
    ] {
        level: Num,
        title: String,
        subtitle: String,
        text: String,
        icon: Visual,
        image: String,
        alt: String,
        aside: N,
        footer: N,
        href: String,
        header_class: String,
        body_class: String,
        footer_class: String,
        image_class: String,
        title_class: String,
        text_class: String,
        kind: String,
        eyebrow: String,
        lines: Num,
        srcset: String,
        sizes: String,
        ratio: String,
        position: String,
        place: String,
        media: N,
        images: Strs,
        alts: Strs,
        video: String,
        hover_image: String,
        caption: String,
        art: String,
        seed: String,
        badge: N,
        badge_text: String,
        corner: String,
        ribbon: String,
        overlay: N,
        header: N,
        meta: Strs,
        author: String,
        author_src: String,
        tags: Strs,
        price: String,
        was: String,
        per: String,
        rating: Num,
        reviews: Num,
        progress: Num,
        progress_text: String,
        list: Strs,
        facts: Texts,
        sections: Texts,
        actions: N,
        action: N,
        menu: Vec<N>,
        dots: N,
        code: String,
        quote: String,
        by: String,
        shortcut: String,
        status: String,
        edge: String,
        number: Num,
        stub: N,
        more: N,
        more_text: String,
        less_text: String,
        back: N,
        back_class: String,
        locked: N,
        error: String,
        tab: String,
        address: String,
        name: String,
        value: String,
        likes: Num,
        swipe: N,
        compare: Strs,
        labels: Strs,
        cut: Num,
        enter: String,
        flash: String,
        loading: bool,
        span: Num,
        rows: Num,
        undo_text: String,
        states: Vec<(&'static str, bool)>,
        pressed: bool,
        told: bool,
        uid: String,
    }
}

fn number(value: Option<Num>) -> Option<f64> {
    value.map(Num::get).filter(|value| value.is_finite())
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
    Behind,
}

struct Plan {
    side: Side,
    filled: bool,
    aimed: bool,
    hot: bool,
    waits: bool,
    corner: usize,
    wants: Vec<&'static str>,
    rules: String,
    names: Vec<&'static str>,
}

impl Plan {
    fn want(&mut self, name: &'static str) {
        if !self.wants.contains(&name) {
            self.wants.push(name);
        }
    }

    fn rule(&mut self, rule: &str) {
        if !self.rules.contains(rule) {
            self.rules.push_str(rule);
        }
    }
}

fn split(class: Option<&str>, takes: impl Fn(&str) -> bool) -> (String, String) {
    let (mut yes, mut no) = (Vec::new(), Vec::new());
    for word in class.unwrap_or_default().split_whitespace() {
        let bare = word.rsplit(':').next().unwrap_or(word).trim_start_matches(['-', '!']);
        if takes(bare) { yes.push(word) } else { no.push(word) }
    }
    (yes.join(" "), no.join(" "))
}

fn outer(word: &str) -> bool {
    OUTER.iter().any(|start| word.starts_with(start)) || matches!(word, "absolute" | "relative" | "fixed" | "sticky" | "hidden" | "block")
}

impl<N> Card<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn any(&self, words: &[&'static str]) -> Option<&'static str> {
        words.iter().copied().find(|word| self.has(word))
    }

    pub fn main_switch(&self) -> &'static str {
        if self.back.is_some() {
            return "flip";
        }
        self.any(&["select", "flip", "flip_hover", "expand", "collapse", "dismiss", "like", "save"]).map_or(if self.more.is_some() { "expand" } else { "select" }, |word| if word == "flip_hover" { "flip" } else { word })
    }

    pub fn turn(&mut self, name: &'static str, on: bool) {
        let states = self.states.get_or_insert_with(Vec::new);
        states.retain(|(known, _)| *known != name);
        states.push((name, on));
        if !self.has(name) {
            self.look.words.push(name);
        }
    }

    fn state(&self, name: &str) -> Option<bool> {
        self.states.iter().flatten().find(|(known, _)| *known == name).map(|(_, on)| *on)
    }

    pub fn key(&self) -> String {
        self.value.clone().or_else(|| self.title.clone()).unwrap_or_default()
    }

    fn ready(&mut self) {
        let mut add = |ratio: &str, words: &[&'static str]| {
            if self.ratio.is_none() && !ratio.is_empty() {
                self.ratio = Some(ratio.into());
            }
            for word in words {
                if !self.look.has(word) {
                    self.look.words.push(word);
                }
            }
        };
        let icon = match self.kind.as_deref().map(str::trim).unwrap_or_default() {
            "product" => {
                add("1/1", &["zoom"]);
                None
            }
            "article" => {
                add("16/9", &["hover"]);
                None
            }
            "event" => {
                add("21/9", &[]);
                Some(icons::calendar())
            }
            "place" => {
                add("1/1", &["save"]);
                None
            }
            "recipe" => {
                add("4/3", &["save"]);
                None
            }
            "course" => {
                add("16/9", &["zoom"]);
                None
            }
            "song" => {
                add("1/1", &["horizontal", "inset"]);
                None
            }
            "job" => Some(icons::briefcase()),
            "file" => Some(icons::file_text()),
            "link" => {
                add("", &["horizontal", "reverse"]);
                None
            }
            "notification" => Some(icons::bell()),
            "integration" => Some(icons::plug()),
            "plan" => Some(icons::sparkles()),
            "task" => {
                self.edge.get_or_insert_with(|| "left".into());
                None
            }
            _ => None,
        };
        let small = matches!(self.kind.as_deref(), Some("notification" | "task" | "file" | "song" | "link"));
        if small && !self.look.sized {
            self.look.size = crate::Size::Sm;
        }
        if self.icon.is_none() && self.number.is_none() {
            self.icon = icon.map(Into::into);
        }
        if self.has("empty") {
            self.look.variant = self.look.variant.or(Some(Variant::Dashed));
            self.look.words.push("center");
        }
        if self.has("done") {
            self.icon = Some(icons::check().into());
            self.look.color = self.look.color.or(Some(Color::Success));
        }
        if self.subtitle.is_none() {
            self.subtitle = self.eyebrow.take();
        }
    }

    fn waits(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn drawn(&self) -> bool {
        self.image.is_some() || self.images.as_ref().is_some_and(|images| !images.is_empty()) || self.video.is_some() || self.art.is_some() || self.media.is_some() || self.compare.is_some()
    }

    fn plan(&mut self) -> Plan {
        let place = self.place.as_deref().map(str::trim).unwrap_or_default();
        let side = match place {
            "behind" | "cover" => Side::Behind,
            _ if self.has("cover") => Side::Behind,
            "bottom" => Side::Bottom,
            "left" => Side::Left,
            "right" => Side::Right,
            _ if self.has("horizontal") && self.has("reverse") => Side::Right,
            _ if self.has("horizontal") => Side::Left,
            _ if self.has("reverse") => Side::Bottom,
            _ => Side::Top,
        };
        let waits = self.waits();
        if waits {
            self.title.get_or_insert_with(|| "Loading title".into());
            self.text.get_or_insert_with(|| "Loading the text of this card, which takes about two lines".into());
        }
        let off = self.has("disabled") || waits;
        let hot = (self.href.is_some() || self.pressed == Some(true)) && self.title.is_some() && !off;
        let corner = match self.corner.as_deref().map(|corner| corner.trim().replace([' ', '_'], "-")).as_deref() {
            Some("top-left") => 0,
            Some("top-right") => 1,
            Some("bottom-left") => 3,
            Some("bottom-right") => 2,
            _ if self.drawn() && matches!(side, Side::Top | Side::Behind) => 1,
            _ => 2,
        };
        let filled = surface(&self.look).1 && self.any(&SKINS).is_none() || side == Side::Behind && self.drawn();
        Plan { side, filled, aimed: self.any(&AIMED).is_some() && !off, hot, waits, corner, wants: Vec::new(), rules: String::new(), names: Vec::new() }
    }

    fn paint(&self) -> String {
        let look = &self.look;
        if let Some(skin) = self.any(&SKINS) {
            return if skin == "metal" || skin == "paper" { "text-stone-900 [--cd-m:#1c1917] dark:[--cd-m:#1c1917]".into() } else { String::new() };
        }
        if self.has("polaroid") {
            return "border border-stone-900/5 bg-white text-stone-900 shadow-[0_1px_2px_rgba(0,0,0,0.12),0_18px_36px_-16px_rgba(28,25,23,0.45)]".into();
        }
        let colored = look.color.is_some_and(|color| color != Color::Default);
        if look.variant.is_none() || look.variant == Some(Variant::Solid) && !colored {
            return cx(&["border border-stone-900/10 bg-white text-stone-900 dark:border-white/10 dark:bg-stone-900 dark:text-stone-100", SOLID_SHADOW]);
        }
        surface(look).0
    }

    fn radius(&self) -> Radius {
        self.look.radius_or(if self.has("phone") { Radius::Full } else if self.has("polaroid") { Radius::None } else { Radius::Lg })
    }

    fn header_classes(&self) -> String {
        crate::tw(&cx(&["ot-cd-head flex w-full min-w-0 gap-3", if self.has("center") { "flex-col items-center" } else { "items-start" }]), self.header_class.as_deref())
    }

    fn title_classes(&self, plan: &Plan) -> String {
        crate::tw(
            &cx(&[
                "ot-cd-name text-balance font-semibold leading-snug tracking-tight",
                self.look.pick(TITLES),
                if plan.filled || self.any(&SKINS).is_some() || self.has("polaroid") { "" } else { "text-stone-950 dark:text-white" },
                if self.href.is_some() && plan.hot { UNDER } else { "" },
                if self.has("done") { "line-through decoration-1 opacity-60" } else { "" },
            ]),
            self.title_class.as_deref(),
        )
    }

    fn tone_text(&self, plan: &Plan) -> &'static str {
        if plan.filled || self.any(&SKINS).is_some() { "opacity-80" } else { self.look.tone_or(Color::Primary).text }
    }

    fn quiet(&self, plan: &Plan) -> &'static str {
        if self.look.variant == Some(Variant::Soft) && !plan.filled {
            return "text-stone-600 dark:text-stone-300";
        }
        muted(plan.filled || self.any(&SKINS).is_some() || self.has("polaroid"))
    }

    fn words(&self, plan: &Plan, text: String) -> Kid<N> {
        match (plan.waits, plan.aimed && !plan.hot) {
            (true, _) => part("span", "ot-cd-bone").say(text).into(),
            (_, true) => part("span", "pointer-events-auto").say(text).into(),
            _ => Kid::Text(text),
        }
    }

    fn zone(&self) -> Part<N> {
        part("span", "ot-cd-zone").set("aria-hidden", "true").all((0..35).map(|_| part("i", "")))
    }

    fn tap(&self, plan: &mut Plan, name: &'static str, class: &str, label: String, start: bool) -> Part<N> {
        plan.names.push(name);
        let on = self.state(name).unwrap_or(start);
        let input = part("input", "sr-only").set("type", "checkbox").set("aria-label", label).set("data-cd-do", name).when(on, "checked", "");
        part("label", class).add(input)
    }

    fn called(&self) -> String {
        self.title.clone().unwrap_or_else(|| "this card".into())
    }
}

impl<N: From<String>> Card<N> {
    fn badge_part(&mut self, plan: &Plan) -> Option<Part<N>> {
        let own = self.badge.take();
        let text = self.badge_text.take();
        let spot = if self.has("notch") { PLACES[if plan.corner == 0 { 1 } else { 0 }].1 } else { self.corner.as_deref().and_then(|corner| PLACES.iter().find(|(name, _)| *name == corner)).map_or(PLACES[0].1, |(_, class)| class) };
        let inner: Kid<N> = match (text, own) {
            (Some(text), _) => part("span", "inline-flex items-center rounded-full bg-white/95 px-2.5 py-1.5 text-xs font-semibold leading-none text-stone-900 shadow-[0_2px_10px_rgba(0,0,0,0.16)]").say(text).into(),
            (None, Some(own)) => Kid::Own(own),
            _ => return None,
        };
        Some(part("div", cx(&["ot-cd-far absolute z-[2]", spot])).add(inner))
    }

    fn heart(&mut self, plan: &mut Plan, flat: bool) -> Vec<Part<N>> {
        let mut out = Vec::new();
        for (name, icon, say) in [("like", icons::heart(), "Like"), ("save", if self.has("like") { icons::bookmark() } else { icons::heart() }, "Save")] {
            if !self.has(name) {
                continue;
            }
            plan.want("heart");
            let label = format!("{say} {}", self.called());
            let count = number(self.likes).filter(|_| name == "like");
            let on = self.state(name).unwrap_or(false);
            let icon = part("span", "").set("aria-hidden", "true").add(Kid::from(Visual::from(icon)));
            let mut tap = self.tap(plan, name, HEART, label, false).when(flat, "data-flat", "").set("data-cd-kind", if name == "save" && self.has("like") { "save" } else { "like" }).add(icon);
            if let Some(count) = count {
                let base = if self.state(name).is_some() && on { count - 1.0 } else { count };
                let show = |count: f64| if count >= 10_000.0 { crate::kit::number(count / 1000.0) + "k" } else { crate::kit::grouped(count) };
                tap = tap.add(part("span", "ot-cd-was").say(show(base))).add(part("span", "ot-cd-plus").say(show(base + 1.0)));
            }
            out.push(tap);
        }
        out
    }

    fn picture(&mut self, plan: &mut Plan, src: String, alt: String, class: &str) -> Part<N> {
        let spot = self.position.as_deref().map(str::trim).unwrap_or_default();
        let object = SPOTS.iter().find(|(name, _)| *name == spot).map_or("", |(_, class)| class);
        if !spot.is_empty() && object.is_empty() {
            plan.rule(&format!("[data-cd-at=\"{spot}\"]{{object-position:{spot}}}", spot = spot.replace(['"', '{', '}', '<', ';', '\\'], "")));
        }
        part("img", cx(&[class, object]))
            .set("src", src)
            .put("srcset", self.srcset.take())
            .put("sizes", self.sizes.take())
            .set("alt", alt)
            .set("loading", "lazy")
            .put("data-cd-at", (!spot.is_empty() && object.is_empty()).then(|| spot.to_string()))
    }

    fn aspect(&self, plan: &mut Plan, usual: &str) -> (&'static str, Option<String>) {
        let wanted = self.ratio.as_deref().map_or_else(|| usual.to_string(), |ratio| ratio.replace([' ', ':'], if ratio.contains(':') { "/" } else { "" }));
        if let Some((_, class)) = RATIOS.iter().find(|(name, _)| *name == wanted) {
            return (class, None);
        }
        let sane = !wanted.is_empty() && wanted.chars().all(|c| c.is_ascii_digit() || matches!(c, '/' | '.'));
        if sane {
            plan.rule(&format!("[data-cd-ratio=\"{wanted}\"]{{aspect-ratio:{wanted}}}"));
        }
        ("", sane.then_some(wanted))
    }

    fn gallery(&mut self, plan: &mut Plan, images: Strs) -> Vec<Part<N>> {
        plan.want("snap");
        let label = format!("Pictures of {}", self.called());
        let alts = self.alts.take().unwrap_or_default();
        let count = images.len();
        let link = self.href.clone().filter(|_| plan.hot);
        let slides: Vec<Part<N>> = images.0.into_iter().enumerate().map(|(at, src)| {
            let alt = alts.get(at).map_or_else(|| format!("Picture {} of {count}", at + 1), Into::into);
            let img = self.picture(plan, src, if link.is_some() { String::new() } else { alt }, "size-full object-cover");
            match &link {
                Some(href) => part("a", "block").set("href", href.clone()).set("tabindex", "-1").set("aria-hidden", "true").add(img),
                None => img,
            }
        }).collect();
        let track = part("div", "ot-cd-track relative z-[2] focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-white").set("role", "group").set("aria-label", label).set("tabindex", "0").all(slides);
        let pips = (count > 1).then(|| part("span", "ot-cd-pips").set("aria-hidden", "true").all((0..count.min(7)).map(|_| part("i", ""))).add(part("b", "")));
        [track].into_iter().chain(pips).collect()
    }

    fn pair(&mut self, plan: &mut Plan, both: &Strs) -> Part<N> {
        plan.want("compare");
        let cut = number(self.cut).unwrap_or(50.0).clamp(0.0, 100.0).round();
        plan.rule(&format!("[data-cd-cut=\"{cut}\"]{{--cd-cut:{cut}}}"));
        let labels = self.labels.take().unwrap_or_else(|| Strs::from(["Before", "After"]));
        let name = |at: usize| labels.get(at).unwrap_or_default().to_string();
        let img = |at: usize| part("img", "").set("src", both.get(at).unwrap_or_default()).set("alt", name(at)).set("draggable", "false");
        let input = part("input", "").set("type", "range").set("min", "0").set("max", "100").set("value", cut.to_string()).set("aria-label", format!("Compare {} and {}", name(0), name(1))).set("aria-valuetext", format!("{} percent {}", cut, name(0))).set("data-cd-do", "compare");
        let knob = part("span", "ot-cd-knob").set("aria-hidden", "true").add(part("span", "[&_svg]:size-5").add(Kid::from(Visual::from(icons::chevrons_left_right()))));
        part("div", "ot-cd-pair").set("data-cd-cut", cut.to_string()).add(img(0)).add(img(1)).add(input).add(knob).add(part("small", "").set("aria-hidden", "true").say(name(0))).add(part("small", "").set("aria-hidden", "true").say(name(1)))
    }

    fn pic(&mut self, plan: &mut Plan) -> Option<Part<N>> {
        if !self.drawn() {
            return None;
        }
        let wide = matches!(plan.side, Side::Left | Side::Right);
        let behind = plan.side == Side::Behind;
        let radius = self.radius();
        let round = if self.has("inset") {
            radius.pick(INNER)
        } else {
            match plan.side {
                Side::Top => "rounded-t-[inherit]",
                Side::Bottom => "rounded-b-[inherit]",
                Side::Left => "rounded-t-[inherit] @sm:rounded-tr-none @sm:rounded-l-[inherit]",
                Side::Right => "rounded-t-[inherit] @sm:rounded-tl-none @sm:rounded-r-[inherit]",
                Side::Behind => "rounded-[inherit]",
            }
        };
        let gap = match (self.has("inset"), plan.side) {
            (false, _) => "",
            (_, Side::Top) => "m-2 mb-0",
            (_, Side::Bottom) => "order-last m-2 mt-0",
            (_, Side::Behind) => "",
            _ => "m-2",
        };
        let images = self.images.take().filter(|images| !images.is_empty());
        let both = self.compare.take();
        let simple = images.is_none() && both.is_none() && self.video.is_none() && self.art.is_none() && self.media.is_none() && !behind && !plan.waits;
        let usual = if images.is_some() { "4/3" } else { "16/9" };
        let (aspect, custom) = if behind { ("", None) } else { self.aspect(plan, usual) };
        let own = self.image_class.take();
        let grow = match (plan.aimed && self.has("tilt"), self.has("zoom")) {
            (true, _) => "",
            (_, true) => "transition duration-700 ease-out group-hover/card:scale-[1.09] motion-reduce:transition-none",
            _ => "transition duration-500 ease-out group-hover/card:scale-[1.03]",
        };
        let fill = cx(&["size-full object-cover", grow]);
        let side = if self.ratio.is_some() { "" } else { "@sm:aspect-auto @sm:h-full @sm:min-h-48" };
        let mut views: Vec<Kid<N>> = Vec::new();
        if let Some(kind) = self.art.take() {
            let seed = self.seed.take().or_else(|| self.title.clone()).unwrap_or_default();
            let drawing = art::art(&kind, &seed, self.look.color.map(hue));
            views.push(part("div", crate::tw(&cx(&["ot-cd-art size-full", if self.image.is_some() { "absolute inset-0" } else { "" }, grow]), own.as_deref())).put("role", self.alt.as_ref().map(|_| "img".into())).put("aria-label", self.alt.clone().filter(|_| self.image.is_none())).when(self.alt.is_none() || self.image.is_some(), "aria-hidden", "true").add(Kid::Draw(drawing)).into());
        }
        if let Some(images) = images {
            views.extend(self.gallery(plan, images).into_iter().map(Kid::from));
        } else if let Some(both) = both {
            views.push(self.pair(plan, &both).into());
        } else if let Some(src) = self.image.take() {
            let alt = self.alt.take().unwrap_or_default();
            let class = if simple { crate::tw(&cx(&[aspect, "w-full object-cover", grow, if wide { side } else { "" }]), own.as_deref()) } else { crate::tw(&fill, own.as_deref()) };
            let image = if plan.waits { part("div", cx(&["ot-cd-bone", &class])) } else { self.picture(plan, src, alt, &class) };
            views.push(image.put("data-cd-ratio", custom.clone().filter(|_| simple)).into());
        }
        if let Some(src) = self.hover_image.take() {
            views.push(part("img", "absolute inset-0 size-full object-cover opacity-0 transition-opacity duration-500 group-hover/card:opacity-100 group-has-[:focus-visible]/card:opacity-100 motion-reduce:transition-none").set("src", src).set("alt", "").set("loading", "lazy").into());
        }
        if let Some(src) = self.video.take() {
            let over = !views.is_empty();
            let class = if over { "absolute inset-0 hidden size-full object-cover group-hover/card:block motion-reduce:hidden!" } else { "size-full object-cover" };
            views.push(part("video", class).set("src", src).set("autoplay", "").set("muted", "").set("loop", "").set("playsinline", "").set("aria-hidden", "true").set("tabindex", "-1").into());
        }
        if self.has("duotone") {
            views.push(part("span", cx(&["pointer-events-none absolute inset-0 mix-blend-color transition-opacity duration-500 group-hover/card:opacity-0 motion-reduce:transition-none", self.look.tone_or(Color::Primary).fill])).set("aria-hidden", "true").into());
        }
        if let Some(own) = self.media.take() {
            views.push(Kid::Own(own));
        }
        if let Some(caption) = self.caption.take() {
            views.push(part("p", "pointer-events-none absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/80 to-transparent px-4 pb-3 pt-10 text-xs font-medium text-white").say(caption).into());
        }
        if let Some(overlay) = self.overlay.take() {
            views.push(part("div", "absolute inset-0 z-[2] grid translate-y-2 place-items-center bg-stone-950/55 p-4 text-white opacity-0 backdrop-blur-[3px] transition duration-300 ease-out group-focus-within/card:translate-y-0 group-focus-within/card:opacity-100 group-hover/card:translate-y-0 group-hover/card:opacity-100 motion-reduce:transition-none").add(Kid::Own(overlay)).into());
        }
        if !behind {
            views.extend(self.pic_marks(plan).into_iter().map(Kid::from));
        }
        let mut class = cx(&[
            "ot-cd-pic",
            if behind { "absolute inset-0" } else { "relative shrink-0" },
            "overflow-hidden",
            if plan.hot || plan.aimed { PASSIVE } else { "" },
            round,
            gap,
            if plan.side == Side::Bottom { "order-last" } else { "" },
            if simple { "" } else { aspect },
            match (wide, plan.side) {
                (true, Side::Right) => "@sm:order-last @sm:w-2/5",
                (true, _) => "@sm:w-2/5",
                _ => "",
            },
            if wide && !simple { side } else { "" },
        ]);
        if self.has("parallax") {
            plan.want("parallax");
            class.push_str(" ot-cd-drift");
        }
        if plan.wants.contains(&"snap") {
            class.push_str(" ot-cd-pics");
        }
        if self.has("notch") && !self.has("inset") {
            let mut edges = [Edge::Round; 4];
            edges[plan.corner] = Edge::Notch;
            if behind {
                plan.rule(&cut(&format!(".ot-cd-whole-{}", plan.corner), edges));
                class.push_str(["", " ot-cd-whole-0", " ot-cd-whole-1", " ot-cd-whole-2", " ot-cd-whole-3"][plan.corner + 1]);
                class.push_str(" [--i:1px]");
            } else if plan.side == Side::Top && plan.corner < 2 {
                (edges[2], edges[3]) = (Edge::Square, Edge::Square);
                plan.rule(&cut(&format!(".ot-cd-half-{}", plan.corner), edges));
                class.push_str([" ot-cd-half-0", " ot-cd-half-1"][plan.corner]);
                class.push_str(" [--i:1px]");
            }
        }
        if self.has("duotone") {
            class.push_str(" [&>img]:grayscale [&>img]:contrast-125 hover:[&>img]:grayscale-0 group-hover/card:[&>img]:grayscale-0");
        }
        Some(part("div", class).put("data-cd-ratio", custom.filter(|_| !simple)).all(views))
    }

    fn pic_marks(&mut self, plan: &mut Plan) -> Vec<Part<N>> {
        let mut out: Vec<Part<N>> = self.badge_part(plan).into_iter().collect();
        let hearts = self.heart(plan, false);
        if !hearts.is_empty() {
            let spot = if self.has("notch") && plan.corner == 1 { "left-2 top-2" } else { "right-2 top-2" };
            out.push(part("div", cx(&["ot-cd-far absolute z-[3] flex text-white [&>*]:drop-shadow-[0_1px_3px_rgb(0_0_0/0.45)]", spot])).all(hearts));
        }
        out
    }

    fn title(&mut self, plan: &mut Plan) -> Option<Part<N>> {
        let class = self.title_classes(plan);
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.level, 3)) - 1];
        let title = self.title.clone()?;
        let heading = part(tag, class);
        let lifts = plan.aimed && self.has("tilt");
        if !plan.hot {
            let words = self.words(plan, title);
            return Some(heading.add(if lifts { part("span", "ot-cd-lift").add(words).into() } else { words }));
        }
        let hot = cx(&[HOT, self.radius().pick(HOT_ROUND), self.look.tone_or(Color::Primary).focus]);
        let link = part(if self.href.is_some() { "a" } else { "button" }, hot).put("href", self.href.take()).set("data-cd-go", "").add(if lifts { part("span", "ot-cd-lift").say(title).into() } else { Kid::Text(title) });
        let link = if link.tag == "button" { link.set("type", "button") } else { link };
        Some(heading.add(if plan.aimed { link.add(self.zone()) } else { link }))
    }

    fn head(&mut self, plan: &mut Plan, pictured: bool) -> Option<Part<N>> {
        let quiet = self.quiet(plan);
        let tile = if let Some(number) = number(self.number) {
            Some(part("span", cx(&[&self.tile_classes(plan), "text-base font-semibold tabular-nums"])).say(crate::kit::number(number)))
        } else {
            self.icon.take().map(|icon| sign(&self.tile_classes(plan), icon))
        };
        let tile = tile.map(|tile| if plan.waits { part("span", "ot-cd-bone size-11 shrink-0 rounded-xl!") } else { tile });
        let above = self.subtitle.take().map(|line| {
            let class = cx(&["mb-1 text-xs font-semibold uppercase tracking-[0.14em]", if plan.aimed && self.has("tilt") { "ot-cd-over-title" } else { "" }, self.tone_text(plan)]);
            let line = self.words(plan, line);
            part("p", class).add(line)
        });
        let title = self.title(plan);
        let meta = if self.author.is_none() { self.meta_line(plan) } else { None };
        let rating = number(self.rating).map(|rating| {
            let said = match number(self.reviews) {
                Some(reviews) => format!("Rated {} out of 5, {} reviews", crate::kit::number(rating), crate::kit::grouped(reviews)),
                None => format!("Rated {} out of 5", crate::kit::number(rating)),
            };
            let star = sign("inline-flex text-amber-500 [&_path]:fill-current [&_svg]:size-3.5", icons::star());
            let count = number(self.reviews).map(|reviews| part("span", cx(&["font-normal", quiet])).set("aria-hidden", "true").say(format!("({})", crate::kit::grouped(reviews))));
            part("span", "mt-0.5 inline-flex shrink-0 items-center gap-1 text-sm font-semibold tabular-nums").add(star).add(part("span", "").set("aria-hidden", "true").say(if (rating * 10.0).fract().abs() < 1e-6 { format!("{rating:.1}") } else { format!("{rating:.2}") })).all(count).add(part("span", "sr-only").say(said))
        });
        let status = self.status.take().map(|status| Badge { look: Look { size: crate::Size::Sm, ..Look::default() }, status: Some(status), ..Badge::default() }.draw());
        let keys = self.shortcut.take().map(|keys| part("kbd", cx(&["rounded-md border border-current/15 bg-current/[0.04] px-1.5 py-0.5 font-sans text-xs font-medium", quiet])).say(keys));
        let hearts = if pictured { Vec::new() } else { self.heart(plan, true) };
        let grip = self.has("drag").then(|| sign("inline-flex cursor-grab opacity-40 transition-opacity hover:opacity-80 active:cursor-grabbing [&_svg]:size-4", icons::grip_vertical()));
        let mut ends: Vec<Kid<N>> = rating.into_iter().chain(status).chain(keys).map(Kid::from).collect();
        ends.extend(self.aside.take().map(Kid::Own));
        ends.extend(hearts.into_iter().map(Kid::from));
        ends.extend(self.dots.take().map(|dots| part("div", "-my-1.5 -mr-1.5").add(Kid::Own(dots)).into()));
        if self.has("collapse") {
            plan.want("more");
            let label = format!("Show {}", self.called());
            let open = !self.has("shut");
            let tap = self.tap(plan, "collapse", "ot-cd-shut -my-1 grid size-7 cursor-pointer place-items-center rounded-lg opacity-60 after:absolute after:inset-0 has-[:focus-visible]:outline-2 [&_svg]:size-4", label, open);
            ends.push(tap.add(part("span", "inline-flex").set("aria-hidden", "true").set("data-turns", "").add(Kid::from(Visual::from(icons::chevron_down())))).into());
        }
        if tile.is_none() && above.is_none() && title.is_none() && meta.is_none() && ends.is_empty() && self.header.is_none() && grip.is_none() {
            return None;
        }
        let reserve = !pictured && (self.has("select") || self.has("pick") || self.has("dismiss")) || self.has("notch") && plan.corner == 1 && plan.side != Side::Top && !pictured;
        let own = self.header.take();
        let alone = tile.is_some() && above.is_none() && meta.is_none() && !self.has("center");
        let words = part("div", if alone { "min-w-0 flex-1 self-center" } else { "min-w-0 flex-1" }).all(above).all(title).all(meta);
        let end = if ends.len() == 1 { Some(part("div", "shrink-0").all(ends)) } else { (!ends.is_empty()).then(|| part("div", "flex shrink-0 items-center gap-2").all(ends)) };
        let class = self.header_classes();
        Some(part("div", if reserve { cx(&[&class, if self.has("notch") { "pr-[calc(var(--cd-s)-0.5rem)]" } else { "pr-8" }]) } else { class }).all(grip).all(tile).add(words).all(end).all(own.map(Kid::Own)))
    }

    fn tile_classes(&self, plan: &Plan) -> String {
        if plan.filled {
            cx(&["ot-cd-tile", TILE, self.look.pick(TILES), "bg-white/20 text-current"])
        } else {
            cx(&["ot-cd-tile", TILE, self.look.pick(TILES), &tile_paint(&Look { variant: None, ..self.look.clone() }, Color::Primary)])
        }
    }

    fn meta_line(&mut self, plan: &Plan) -> Option<Part<N>> {
        let meta = self.meta.take().filter(|meta| !meta.is_empty())?;
        let class = cx(&["mt-1.5 flex flex-wrap items-center gap-x-1.5 gap-y-0.5 text-[0.8125rem]", self.quiet(plan)]);
        let mut line = part("p", class);
        for (at, text) in meta.0.into_iter().enumerate() {
            if at > 0 {
                line = line.add(part("span", "opacity-50").set("aria-hidden", "true").say("\u{b7}"));
            }
            let text = self.words(plan, text);
            line = line.add(part("span", "").add(text));
        }
        Some(line)
    }

    fn byline(&mut self, plan: &Plan) -> Option<Part<N>> {
        let author = self.author.take()?;
        let face = part("span", "relative size-8 shrink-0 overflow-hidden rounded-full");
        let face = match self.author_src.take() {
            Some(src) => face.add(part("img", "size-full object-cover").set("src", src).set("alt", "").set("loading", "lazy")),
            None => face.set("aria-hidden", "true").add(Kid::Draw(crate::kit::face::art::art("beam", &author))),
        };
        let meta = self.meta_line(plan).map(|line| Part { attrs: line.attrs.into_iter().map(|(name, value)| (name, value.replace("mt-1.5 ", ""))).collect(), ..line });
        let name = self.words(plan, author);
        Some(part("div", "flex min-w-0 items-center gap-2.5").add(face).add(part("div", "min-w-0").add(part("p", "truncate text-sm font-semibold leading-tight").add(name)).all(meta)))
    }

    fn progress(&mut self, plan: &Plan) -> Option<Part<N>> {
        let level = number(self.progress)?.clamp(0.0, 100.0);
        let say = self.progress_text.take().unwrap_or_else(|| "Progress".into());
        let bar = format!("<svg viewBox=\"0 0 100 1\" preserveAspectRatio=\"none\" fill=\"currentColor\" class=\"size-full!\" aria-hidden=\"true\"><rect class=\"transition-[width] duration-700 ease-out motion-reduce:transition-none\" width=\"{level}\" height=\"1\"/></svg>");
        let tone = if plan.filled { "text-current" } else { self.look.tone_or(Color::Primary).text };
        let head = part("div", cx(&["flex justify-between gap-3 text-[0.8125rem]", self.quiet(plan)])).add(part("span", "").say(say.clone())).add(part("span", "font-semibold tabular-nums").say(format!("{}%", level.round())));
        let track = part("div", cx(&["h-1.5 overflow-hidden rounded-full bg-current/15", tone])).set("role", "progressbar").set("aria-label", say).set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", level.round().to_string()).add(Kid::Draw(bar));
        Some(part("div", "grid gap-1.5").add(head).add(track))
    }

    fn extras(&mut self, plan: &mut Plan) -> Vec<Kid<N>> {
        let quiet = self.quiet(plan);
        let mut out: Vec<Kid<N>> = Vec::new();
        if let Some(error) = self.error.take().filter(|error| !error.is_empty()) {
            out.push(part("p", "flex items-start gap-2 rounded-xl bg-red-500/10 px-3 py-2.5 text-sm font-medium text-red-700 dark:text-red-300 [&_svg]:mt-0.5 [&_svg]:size-4 [&_svg]:shrink-0").set("role", "alert").add(sign("inline-flex", icons::info())).say(error).into());
        }
        if let Some(quote) = self.quote.take() {
            let by = self.by.take().map(|by| part("figcaption", cx(&["mt-3 text-sm", quiet])).say(by));
            out.push(part("figure", "").add(part("blockquote", "text-pretty text-[1.05em] font-medium leading-relaxed before:content-['\u{201c}'] after:content-['\u{201d}']").say(quote)).all(by).into());
        }
        if let Some(code) = self.code.take() {
            out.push(part("pre", "overflow-x-auto rounded-xl bg-stone-950 px-4 py-3 font-mono text-[0.8125rem] leading-relaxed text-stone-100 [scrollbar-width:thin]").set("tabindex", "0").add(part("code", "").say(code)).into());
        }
        out.extend(self.byline(plan).map(Kid::from));
        if let Some(tags) = self.tags.take().filter(|tags| !tags.is_empty()) {
            out.push(part("ul", "flex flex-wrap gap-1.5").all(tags.0.into_iter().map(|tag| part("li", PILL).say(tag))).into());
        }
        if let Some(list) = self.list.take() {
            let tone = if plan.filled { "text-current" } else { self.look.tone_or(Color::Primary).text };
            out.push(part("ul", "grid gap-2.5 text-sm").all(list.0.into_iter().map(|line| part("li", "flex items-start gap-2.5").add(sign(&cx(&["mt-px inline-flex shrink-0 [&_svg]:size-[1.125rem]", tone]), icons::check())).add(part("span", "min-w-0").say(line)))).into());
        }
        if let Some(facts) = self.facts.take() {
            let rows = facts.0.into_iter().map(|(key, text)| part("div", "flex justify-between gap-4 border-t border-current/10 py-2 first:border-t-0 first:pt-0 last:pb-0").add(part("dt", quiet).say(key)).add(part("dd", "min-w-0 text-right font-medium").say(text)));
            out.push(part("dl", "text-sm").all(rows).into());
        }
        out.extend(self.progress(plan).map(Kid::from));
        out
    }

    fn folds(&mut self) -> Option<Part<N>> {
        let sections = self.sections.take()?;
        let rows = sections.0.into_iter().map(|(title, text)| {
            let summary = part("summary", cx(&["flex cursor-pointer list-none items-center justify-between gap-3 rounded-lg py-2.5 text-sm font-medium [&::-webkit-details-marker]:hidden", FOCUS_RING])).say(title).add(sign("inline-flex opacity-50 transition-transform duration-300 group-open/fold:rotate-180 motion-reduce:transition-none [&_svg]:size-4", icons::chevron_down()));
            part("details", "group/fold border-t border-current/10 [interpolate-size:allow-keywords] [&::details-content]:h-0 [&::details-content]:overflow-clip [&::details-content]:transition-[height,content-visibility] [&::details-content]:duration-300 [&::details-content]:[transition-behavior:allow-discrete] open:[&::details-content]:h-auto motion-reduce:[&::details-content]:transition-none").add(summary).add(part("p", "pb-3 text-sm leading-relaxed opacity-75").say(text))
        });
        Some(part("div", "-mb-2").all(rows))
    }

    fn opened(&mut self, plan: &mut Plan) -> Option<Part<N>> {
        if self.has("modal") {
            return None;
        }
        let more = self.more.take()?;
        plan.want("more");
        let (open, less) = (self.more_text.take().unwrap_or_else(|| "Show more".into()), self.less_text.take().unwrap_or_else(|| "Show less".into()));
        let label = format!("{open}: {}", self.called());
        let tone = self.tone_text(plan);
        let tap = self.tap(plan, "expand", &cx(&[TAP, "w-max rounded-md text-sm font-semibold", tone]), label, self.has("open")).add(part("span", "ot-cd-open").say(open)).add(part("span", "ot-cd-less").say(less)).add(sign("inline-flex [&_svg]:size-4", icons::chevron_down()).set("data-turns", ""));
        Some(part("div", "ot-cd-opens").add(part("div", "ot-cd-more").add(part("div", "").add(part("div", "pb-3").add(Kid::Own(more))))).add(tap))
    }

    fn ends(&mut self, plan: &Plan) -> Option<Part<N>> {
        let quiet = self.quiet(plan);
        let price = self.price.take().map(|price| {
            let was = self.was.take().map(|was| part("s", cx(&["text-sm tabular-nums", quiet])).add(part("span", "sr-only").say("Was ")).say(was));
            let per = self.per.take().map(|per| part("span", cx(&["text-sm font-normal", quiet])).say(format!("/ {per}")));
            let price = self.words(plan, price);
            part("p", "flex flex-wrap items-baseline gap-x-1.5").add(part("span", cx(&["font-semibold tabular-nums tracking-tight", self.look.pick(PRICES)])).add(price)).all(was).all(per)
        });
        let actions = self.actions.take().map(|actions| part("div", "flex flex-wrap items-center gap-2").add(Kid::Own(actions)));
        if price.is_none() && actions.is_none() {
            return None;
        }
        let reserve = if self.has("notch") { ["", "", "min-h-[calc(var(--cd-s)-1rem)] pr-[calc(var(--cd-s)-0.5rem)]", "min-h-[calc(var(--cd-s)-1rem)] pl-[calc(var(--cd-s)-0.5rem)]"][plan.corner] } else { "" };
        Some(part("div", cx(&["ot-cd-ends mt-auto flex flex-wrap items-center gap-3", if self.has("center") { "justify-center" } else { "justify-between" }, reserve])).all(price).all(actions))
    }

    fn main(&mut self, plan: &mut Plan, pictured: bool) -> Part<N> {
        let head = self.head(plan, pictured);
        let clamp = number(self.lines).map(|lines| lines.max(1.0) as usize);
        let fixed = clamp.and_then(|lines| CLAMPS.get(lines - 1)).copied().unwrap_or_default();
        if let Some(lines) = clamp.filter(|_| fixed.is_empty()) {
            plan.rule(&format!("[data-cd-lines=\"{lines}\"]{{display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:{lines};overflow:hidden}}"));
        }
        let text = self.text.take().map(|text| {
            let class = crate::tw(&cx(&["ot-cd-text text-pretty leading-relaxed", self.look.pick(TEXTS), self.quiet(plan), fixed, if plan.aimed { "pointer-events-none!" } else { "" }]), self.text_class.as_deref());
            let words = self.words(plan, text);
            part("p", class).put("data-cd-lines", clamp.filter(|_| fixed.is_empty()).map(|lines| lines.to_string())).add(words)
        });
        let mut rest: Vec<Kid<N>> = text.into_iter().map(Kid::from).collect();
        rest.extend(self.extras(plan));
        rest.extend(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        rest.extend(self.folds().map(Kid::from));
        rest.extend(self.opened(plan).map(Kid::from));
        rest.extend(self.ends(plan).map(Kid::from));
        if let Some(own) = self.locked.take() {
            let door = part("div", "absolute inset-0 grid place-content-center justify-items-center gap-3 text-center").add(sign("inline-grid size-11 place-items-center rounded-full bg-white text-stone-900 shadow-lg ring-1 ring-stone-900/10 dark:bg-stone-800 dark:text-white dark:ring-white/15 [&_svg]:size-5", icons::lock())).add(Kid::Own(own));
            let blurred = part("div", cx(&["flex select-none flex-col opacity-70 blur-[5px]", self.look.pick(GAP)])).set("inert", "").set("aria-hidden", "true").all(rest);
            rest = vec![part("div", "relative min-h-40 flex-1").add(blurred).add(door).into()];
        }
        let foot = self.footer.take().map(|footer| {
            let line = match (plan.filled || self.any(&SKINS).is_some(), plan.side) {
                (_, Side::Behind) => "border-t border-white/20",
                (true, _) => "border-t border-current/12 bg-current/[0.04]",
                _ => "border-t border-stone-900/[0.07] bg-stone-50/70 dark:border-white/10 dark:bg-white/[0.02]",
            };
            let class = cx(&["ot-cd-foot flex flex-wrap items-center gap-2 text-sm", if plan.side == Side::Bottom { "" } else { "rounded-b-[inherit]" }, line, self.look.pick(FOOT_PADDING), if self.has("center") { "justify-center" } else { "" }]);
            part("div", crate::tw(&class, self.footer_class.as_deref())).add(Kid::Own(footer))
        });
        let behind = plan.side == Side::Behind && pictured;
        let passive = plan.hot || plan.aimed || behind || self.has("select") || self.has("pick");
        let bottom = self.has("notch") && plan.corner > 1 && !rest.iter().any(|kid| matches!(kid, Kid::Part(one) if one.attrs.iter().any(|(_, value)| value.contains("ot-cd-ends")))) && foot.is_none();
        let own = self.body_class.as_deref();
        let flat = own.is_some_and(|class| class.split_whitespace().any(|word| matches!(word, "p-0" | "px-0" | "!p-0" | "p-0!")));
        let body = crate::tw(
            &cx(&[
                "ot-cd-body flex min-w-0 flex-1 flex-col",
                self.look.pick(PADDING),
                self.look.pick(GAP),
                if self.has("center") { "items-center text-center" } else { "" },
                if self.has("divided") { "[&>*+*]:border-t [&>*+*]:border-current/12 [&>*+*]:pt-4" } else { "" },
                if self.has("polaroid") { "px-1! py-3! text-center" } else { "" },
                if bottom { "pb-[calc(var(--cd-s)+0.25rem)]!" } else { "" },
                if flat { "overflow-hidden rounded-[inherit]" } else { "" },
            ]),
            own,
        );
        let main = cx(&[
            "ot-cd-main flex min-w-0 flex-1 flex-col rounded-[inherit]",
            if behind { "mt-auto flex-none! bg-gradient-to-t from-black/90 via-black/65 via-55% to-transparent pt-16 text-white" } else { "" },
            if passive { "z-[1]" } else { "" },
            if passive { PASSIVE } else { "" },
            if plan.aimed && !plan.hot { READABLE } else { "" },
        ]);
        let main = part("div", main).when(self.has("disabled"), "inert", "");
        if self.has("collapse") {
            let top = part("div", crate::tw(&body, Some("relative flex-none rounded-[inherit]"))).all(head);
            let top = Part { attrs: top.attrs.into_iter().map(|(name, value)| (name, format!("ot-cd-top {value}"))).collect(), ..top };
            let inner = part("div", "").add(part("div", crate::tw(&body, Some("pt-0"))).all(rest)).all(foot);
            let main = Part { attrs: main.attrs.into_iter().map(|(name, value)| if name == "class" { (name, format!("ot-cd-opens {value}")) } else { (name, value) }).collect(), ..main };
            return main.add(top).add(part("div", "ot-cd-more").add(inner));
        }
        main.add(part("div", body).all(head).all(rest)).all(foot)
    }

    fn frame(&mut self) -> Vec<Part<N>> {
        let mut out = Vec::new();
        if self.has("window") || self.address.is_some() {
            let light = |color: &str| part("i", cx(&["size-2.5 rounded-full", color]));
            let address = self.address.take().map(|address| part("span", "mx-auto max-w-[60%] truncate rounded-md bg-current/[0.06] px-3 py-1 text-xs opacity-75").say(address));
            let dots = part("span", "absolute left-4 flex gap-1.5").set("aria-hidden", "true").add(light("bg-red-400")).add(light("bg-amber-400")).add(light("bg-emerald-400"));
            out.push(part("div", "relative flex min-h-10 shrink-0 items-center border-b border-current/10 px-4 py-1.5").add(dots).all(address));
        }
        if self.has("phone") {
            out.push(part("div", "relative flex h-9 shrink-0 items-center justify-center").set("aria-hidden", "true").add(part("span", "h-5 w-20 rounded-full bg-stone-950")));
        }
        if let Some(tab) = self.tab.take() {
            out.push(part("span", "absolute bottom-full left-5 z-[1] -mb-px rounded-t-xl border border-b-0 border-[inherit] bg-inherit px-4 pb-1.5 pt-2 text-xs font-semibold").say(tab));
        }
        out
    }

    fn cover_layers(&mut self, plan: &mut Plan) -> Vec<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        let layer = |class: &str| part("span", class).set("aria-hidden", "true");
        for (word, class) in [("spotlight", "ot-cd-spot"), ("grid", "ot-cd-grid"), ("dots", "ot-cd-dots"), ("glare", "ot-cd-glare"), ("halo", "ot-cd-halo"), ("rim", "ot-cd-rim"), ("draw", "ot-cd-draw")] {
            if self.has(word) {
                plan.want(match word {
                    "spotlight" => "spotlight",
                    "grid" => "grid",
                    "dots" => "dots",
                    "glare" => "glare",
                    "halo" => "halo",
                    "rim" => "rim",
                    _ => "draw",
                });
                out.push(layer(class));
            }
        }
        let borrowed: Vec<&str> = [("beam", "beam"), ("shine", "glint"), ("shimmer", "shimmer")].into_iter().filter(|(word, _)| self.has(word)).map(|(_, name)| name).collect();
        out.extend(borrowed.iter().filter_map(|name| fx::layer(name)).map(layer));
        plan.rule(&fx::css(&borrowed).unwrap_or_default());
        let edge = self.edge.take().or_else(|| self.has("bar").then(|| "top".into()));
        if let Some(edge) = edge {
            let place = match edge.as_str() {
                "top" => "inset-x-5 top-0 h-[3px] rounded-b-full",
                "bottom" => "inset-x-5 bottom-0 h-[3px] rounded-t-full",
                "right" => "inset-y-4 right-0 w-[3px] rounded-l-full",
                _ => "inset-y-4 left-0 w-[3px] rounded-r-full",
            };
            out.push(layer(&cx(&["pointer-events-none absolute z-[2]", place, self.look.tone_or(Color::Primary).fill])));
        }
        if let Some(ribbon) = self.ribbon.take() {
            let look = Look { color: Some(self.look.color.unwrap_or(Color::Primary)), words: vec!["ribbon"], ..Look::default() };
            let corner = if self.has("like") || self.has("save") || self.has("select") { "top-left" } else { "top-right" };
            out.push(part("div", "pointer-events-none absolute inset-0 z-[2] overflow-hidden rounded-[inherit]").add(Badge { look, kids: vec![N::from(ribbon)], corner: Some(corner.into()), ..Badge::default() }.draw()));
        }
        if let Some(value) = self.flash.take() {
            plan.want("flash");
            out.push(layer("ot-cd-flash").set("data-cd-key", value));
        }
        if self.has("busy") {
            out.push(part("div", "absolute inset-0 z-[5] grid place-items-center rounded-[inherit] bg-white/60 backdrop-blur-[2px] dark:bg-stone-900/60").add(sign("inline-flex animate-spin motion-reduce:animate-none [&_svg]:size-6", icons::loader_circle())).add(part("span", "sr-only").say("Working")));
        }
        out
    }

    fn switches(&mut self, plan: &mut Plan) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let radio = self.has("pick");
        if radio || self.has("select") {
            plan.want("pick");
            let name = if radio { "pick" } else { "select" };
            let (title, value) = (self.called(), self.key());
            let mut tap = self.tap(plan, name, "ot-cd-do absolute inset-0 cursor-pointer rounded-[inherit] has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-4", title, self.has("open"));
            if let Some(Kid::Part(input)) = tap.kids.first_mut() {
                for (key, value) in input.attrs.iter_mut() {
                    if radio && *key == "type" {
                        *value = "radio".into();
                    }
                }
                input.attrs.extend(self.name.take().map(|name| ("name", name)));
                input.attrs.push(("value", value));
            }
            let round = if radio { "rounded-full" } else { "rounded-[0.45rem]" };
            out.push(tap.add(part("span", cx(&["ot-cd-tick absolute right-4 top-4 z-[3] grid size-[1.375rem] place-items-center border-[1.5px] border-stone-400 bg-white/85 dark:border-stone-500 dark:bg-stone-900/85", round])).set("aria-hidden", "true").add(Kid::Draw(TICK.into()))));
        }
        if self.has("dismiss") {
            let undo = self.has("undo");
            plan.want(if undo { "undo" } else { "gone" });
            let tap = self.tap(plan, "dismiss", &cx(&["ot-cd-do absolute right-2.5 top-2.5 z-[4] cursor-pointer has-[:focus-visible]:outline-2", ROUND_TAP]), format!("Remove {}", self.called()), false);
            let tap = tap.set("data-cd-kind", "gone").when(undo, "data-undo", "Undo").add(sign("inline-flex", icons::x()));
            out.push(if self.told == Some(true) && !undo { tap.add(part("i", "sr-only").set("data-gone", "").set("aria-hidden", "true")) } else { tap });
            if undo {
                out.push(part("p", "ot-cd-sorry min-w-0 items-center px-5 py-4 text-sm font-medium").set("role", "status").say(self.undo_text.take().unwrap_or_else(|| format!("{} was removed", self.called()))));
            }
        }
        out
    }

    fn cut_layer(&mut self, plan: &mut Plan, paint: &str) -> Vec<Part<N>> {
        plan.want("shape");
        let notch = self.has("notch");
        let mut edges = PLAIN;
        edges[plan.corner] = if notch { Edge::Notch } else { Edge::Fold };
        let name = [["ot-cd-n0", "ot-cd-n1", "ot-cd-n2", "ot-cd-n3"], ["ot-cd-f0", "ot-cd-f1", "ot-cd-f2", "ot-cd-f3"]][usize::from(!notch)][plan.corner];
        plan.rule(&cut(&format!(".{name}>i"), edges));
        let mut out = vec![part("span", cx(&["ot-cd-cut", name])).set("aria-hidden", "true").add(part("i", "")).add(part("i", paint))];
        let corner = ["left-0 top-0", "right-0 top-0", "bottom-0 right-0", "bottom-0 left-0"][plan.corner];
        if notch {
            let own = self.action.take();
            let look = if self.look.color.is_some() { crate::kit::display::calm(self.look.tone().solid) } else { "bg-stone-900 text-white dark:bg-white dark:text-stone-900".into() };
            let inner: Kid<N> = match own {
                Some(own) => Kid::Own(own),
                None => sign(&cx(&["grid size-(--cd-b) place-items-center rounded-full transition duration-300 ease-out group-hover/card:rotate-45 motion-reduce:transition-none [&_svg]:size-5", &look]), icons::arrow_up_right()).into(),
            };
            out.push(part("div", cx(&["absolute z-[3] grid size-(--cd-b) place-items-center", corner, if plan.hot { PASSIVE } else { "" }])).add(inner));
        } else {
            let flap = ["[clip-path:polygon(100%_0,100%_100%,0_100%)] rounded-br-lg", "[clip-path:polygon(0_0,100%_100%,0_100%)] rounded-bl-lg", "[clip-path:polygon(0_0,100%_0,0_100%)] rounded-tl-lg", "[clip-path:polygon(0_0,100%_0,100%_100%)] rounded-tr-lg"][plan.corner];
            out.push(part("span", cx(&["pointer-events-none absolute z-[2] size-(--cd-f) bg-linear-to-br from-stone-300 to-stone-100 shadow-md dark:from-stone-600 dark:to-stone-800", corner, flap])).set("aria-hidden", "true"));
        }
        out
    }

    fn sheet(&self, plan: &Plan) -> Option<Part<N>> {
        let text = css::sheet(&plan.wants) + &plan.rules;
        (!text.is_empty()).then(|| part("style", "").say(text))
    }

    fn ticket(&mut self, plan: &mut Plan, inner: Vec<Part<N>>, stub: N, paint: &str) -> Part<N> {
        plan.want("shape");
        use Edge::{Round, Scoop};
        plan.rule(&cut(".ot-cd-tm>i", [Round, Round, Scoop, Scoop]));
        plan.rule(&cut(".ot-cd-ts>i", [Scoop, Scoop, Round, Round]));
        plan.rule(&format!("@container(min-width:28rem){{{}{}}}", cut(".ot-cd-tm>i", [Round, Scoop, Scoop, Round]), cut(".ot-cd-ts>i", [Scoop, Round, Round, Scoop])));
        let back = |name: &str| part("span", cx(&["ot-cd-cut", name])).set("aria-hidden", "true").add(part("i", "")).add(part("i", paint));
        let seam = part("span", "pointer-events-none absolute inset-x-[calc(var(--cd-o)+0.35rem)] -top-px border-t-2 border-dashed border-(color:--cd-line) @md:inset-x-auto @md:inset-y-[calc(var(--cd-o)+0.35rem)] @md:-left-px @md:border-l-2 @md:border-t-0").set("aria-hidden", "true");
        let first = part("div", "relative isolate flex min-w-0 flex-1 flex-col rounded-[inherit]").add(back("ot-cd-tm")).all(inner);
        let last = part("div", cx(&["relative isolate flex min-w-0 flex-col items-center justify-center gap-2 text-center @md:w-40", self.look.pick(PADDING)])).add(back("ot-cd-ts")).add(seam).add(Kid::Own(stub));
        part("div", "flex flex-col rounded-[inherit] @md:flex-row").add(first).add(last)
    }

    pub fn draw(mut self) -> Part<N> {
        self.ready();
        let mut plan = self.plan();
        let own = std::mem::take(&mut self.look.class);
        let pictured = self.drawn();
        let wide = pictured && matches!(plan.side, Side::Left | Side::Right);
        let whole = self.href.is_some() && !plan.hot && !self.has("disabled") && !plan.waits;
        let skin = self.any(&SKINS);
        let paint = self.paint();
        let color = self.look.color.unwrap_or(Color::Primary);
        let radius = self.radius();
        let flips = self.back.is_some();
        let (cuts, stub) = (self.any(&["notch", "fold"]).is_some(), self.stub.take());
        if let Some(skin) = skin {
            plan.want(skin);
        }
        if plan.aimed {
            plan.want("aim");
        }
        if self.has("tilt") || self.has("magnetic") {
            plan.want("lean");
        }
        let modal = if self.has("modal") { self.modal(&mut plan) } else { Vec::new() };
        let mut inner = self.frame();
        inner.extend(self.pic(&mut plan));
        if pictured && plan.side == Side::Behind {
            inner.extend(self.pic_marks(&mut plan));
        }
        inner.push(self.main(&mut plan, pictured));
        if wide {
            inner = vec![part("div", "flex min-w-0 flex-1 flex-col rounded-[inherit] @sm:flex-row").all(inner)];
        }
        let mut layers = self.cover_layers(&mut plan);
        layers.extend(modal);
        if plan.aimed && !plan.hot {
            layers.insert(0, self.zone());
        }
        let moves = self.has("tilt") && plan.aimed;
        let shaped = cuts && !flips;
        let solid = shaped || stub.is_some();
        let undo = self.has("dismiss") && self.has("undo");
        let vars = cx(&[
            if skin.is_some() || solid || undo || plan.waits || !plan.names.is_empty() || self.has("grid") || self.has("dots") || self.has("stack") || !plan.wants.is_empty() { MIXES } else { "" },
            if solid { radius.pick(CURVES) } else { "" },
            if self.has("notch") { "[--cd-b:2.75rem] [--cd-q:1.875rem] [--cd-r:1rem] [--cd-s:3.25rem]" } else { "" },
            if self.has("fold") { "[--cd-f:1.75rem]" } else { "" },
            if stub.is_some() { "[--cd-o:0.6rem]" } else { "" },
        ]);
        let base = cx(&[
            "ot-cd group/card relative flex min-w-0",
            if moves || self.has("stack") { "" } else { "isolate" },
            if plan.aimed { "" } else { "transition duration-300 ease-out" },
            "flex-col",
            if wide { "@container w-full" } else { "" },
            if self.has("phone") { "border-[10px]! border-stone-950! dark:border-stone-700! aspect-[9/18] w-full max-w-72" } else { panel_round(radius) },
            if self.has("phone") { "rounded-[2.75rem]" } else { "" },
            if pictured && plan.side == Side::Behind { "min-h-72" } else { "" },
            if self.has("hover") || self.has("lift") { LIFT } else { "" },
            if self.has("press") { "active:scale-[0.98]" } else { "" },
            if self.has("polaroid") { "-rotate-2 p-3 hover:rotate-0" } else { "" },
            if self.has("stack") { "ot-cd-stack" } else { "" },
            if self.tab.is_some() { "mt-8" } else { "" },
            if self.has("select") || self.has("pick") { "ot-cd-picks" } else { "" },
            if plan.waits { "ot-cd-load" } else { "" },
            if self.has("disabled") { "opacity-55 grayscale-[0.6]" } else { "" },
            if undo { "ot-cd-does" } else if self.has("dismiss") { "ot-cd-goes" } else { "" },
            if self.has("modal") { "ot-cd-opened" } else { "" },
            if whole { cx(&["cursor-pointer", FOCUS_RING, self.look.tone_or(Color::Primary).focus]) } else { String::new() }.as_str(),
            &vars,
        ]);
        let ratio = if pictured && plan.side == Side::Behind { self.aspect(&mut plan, "4/5") } else { ("", None) };
        if self.has("stack") {
            plan.want("stack");
        }
        if plan.waits {
            plan.want("load");
        }
        if self.enter.is_some() {
            plan.want("enter");
        }
        let hued = skin.is_some() || TINTED.iter().any(|word| self.has(word)) || plan.wants.contains(&"flash") || plan.wants.contains(&"compare");
        if hued {
            plan.rule(&css::hues(color));
        }
        let fx = plan.aimed.then(|| ["tilt", "magnetic"].into_iter().filter(|word| self.has(word)).collect::<Vec<_>>().join(" "));
        let id = self.look.id.take();
        let (span, rows) = (number(self.span), number(self.rows));
        let (enter, waits) = (self.enter.take(), plan.waits || self.has("busy"));
        let seen = enter.is_some() && self.has("view");
        let marks = move |root: Part<N>| {
            root.put("id", id)
                .put("data-cd-hue", hued.then(|| hue(color).into()))
                .put("data-cd-fx", fx)
                .put("data-cd-span", span.map(|span| span.clamp(1.0, 4.0).to_string()))
                .put("data-cd-rows", rows.map(|rows| rows.clamp(1.0, 3.0).to_string()))
                .put("data-cd-enter", enter)
                .when(seen, "data-cd-view", "")
                .when(waits, "aria-busy", "true")
        };
        let root = if flips {
            let (placed, painted) = split(own.as_deref(), outer);
            let back = self.back.take();
            let hover = self.has("flip_hover");
            let shell = part("article", crate::tw(&cx(&["ot-cd ot-cd-shell group/card relative grid min-w-0", panel_round(radius), MIXES, FOCUS_RING]), Some(&placed)));
            let mut shell = marks(shell);
            shell.main = true;
            plan.want("turn");
            let face = cx(&["relative isolate flex min-w-0 flex-col", panel_round(radius), &paint, if pictured && plan.side == Side::Behind { "min-h-72" } else { "" }, ratio.0]);
            let front = part("div", crate::tw(&face, Some(&painted))).put("data-cd-skin", skin.map(Into::into)).all(layers).all(inner);
            let behind = part("div", crate::tw(&crate::tw(&cx(&["relative flex min-w-0 flex-col justify-center", panel_round(radius), &paint, self.look.pick(PADDING), self.look.pick(GAP)]), Some(&painted)), self.back_class.as_deref())).put("data-cd-skin", skin.map(Into::into)).all(back.map(Kid::Own));
            if hover {
                shell = shell.set("data-cd-flip", "hover").set("tabindex", "0");
            } else {
                let label = format!("Turn {} over", self.called());
                let tap = self.tap(&mut plan, "flip", "ot-cd-do absolute inset-0 cursor-pointer rounded-[inherit] has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-4", label, self.has("open"));
                shell = shell.add(tap.add(sign("absolute bottom-3 right-3 z-[3] grid size-8 place-items-center rounded-full bg-black/45 text-white backdrop-blur-sm [&_svg]:size-4", icons::refresh_cw())));
            }
            shell.add(part("div", "ot-cd-turn").add(front).add(behind))
        } else if let Some(actions) = self.swipe.take() {
            plan.want("swipe");
            let (placed, painted) = split(own.as_deref(), outer);
            let front = part("div", crate::tw(&cx(&["relative isolate flex min-w-0 flex-col", panel_round(radius), &paint]), Some(&painted))).put("data-cd-skin", skin.map(Into::into)).all(layers).all(inner);
            let mut root = marks(part("article", crate::tw(&cx(&["ot-cd ot-cd-swipe group/card relative min-w-0", panel_round(radius), FOCUS_RING, &vars]), Some(&placed))).set("tabindex", "0").set("role", "group").set("aria-label", format!("{}, swipe for actions", self.called())));
            root.main = true;
            root.add(front).add(part("div", "ot-cd-hidden").add(Kid::Own(actions)))
        } else {
            let tag = if whole { "a" } else { "article" };
            let (skins, placed) = if solid { split(own.as_deref(), |word| PAINTS.iter().any(|start| word.starts_with(start))) } else { (String::new(), own.clone().unwrap_or_default()) };
            let bare = crate::kit::display::calm(&paint);
            let (_, bare) = split(Some(&bare), |word| word.starts_with("shadow") || word.starts_with("border") || word.starts_with("text-"));
            let bare = crate::tw(&bare, Some(&skins));
            let cutting = if shaped { self.cut_layer(&mut plan, &bare) } else { Vec::new() };
            let text = if plan.filled { "text-white" } else { "text-stone-900 dark:text-stone-100" };
            let class = crate::tw(&cx(&[&base, if stub.is_some() { "@container w-full" } else { "" }, if solid { text } else { &paint }, ratio.0]), Some(&placed));
            let switches = self.switches(&mut plan);
            let mut root = marks(part(tag, class)).put("href", self.href.take().filter(|_| whole)).put("data-cd-skin", skin.map(Into::into).filter(|_| !solid)).put("data-cd-ratio", ratio.1);
            root.main = true;
            if whole {
                root = root.set("data-cd-go", "");
            }
            let root = root.all(cutting).all(layers).all(switches);
            match stub {
                Some(stub) => {
                    let ticket = self.ticket(&mut plan, inner, stub, &bare);
                    root.add(ticket)
                }
                None => root.all(inner),
            }
        };
        let sheet = self.sheet(&plan);
        root.all(sheet)
    }

    fn modal(&mut self, plan: &mut Plan) -> Vec<Part<N>> {
        let Some(more) = self.more.take() else { return Vec::new() };
        plan.want("sheet");
        let id = format!("card-{}", self.uid.take().unwrap_or_else(|| crate::kit::short_hash(&self.called())));
        let title = self.called();
        let open = part("button", cx(&["absolute inset-0 z-[2] cursor-pointer rounded-[inherit]", FOCUS_RING, self.look.tone_or(Color::Primary).focus])).set("type", "button").set("popovertarget", id.clone()).set("aria-haspopup", "dialog").set("aria-label", format!("Open {title}"));
        let shut = part("button", cx(&["absolute right-3 top-3 z-[3] grid size-9 cursor-pointer place-items-center rounded-full bg-stone-950/60 text-white backdrop-blur-sm transition hover:bg-stone-950/80 [&_svg]:size-4", FOCUS_RING])).set("type", "button").set("popovertarget", id.clone()).set("popovertargetaction", "hide").set("aria-label", "Close").add(Kid::from(Visual::from(icons::x())));
        let art = self.art.clone().filter(|_| self.image.is_none()).map(|kind| art::art(&kind, self.seed.as_deref().unwrap_or(&title), self.look.color.map(hue)));
        let picture = match (self.image.clone(), art) {
            (Some(src), _) => Some(part("img", "aspect-[16/9] w-full object-cover").set("src", src).set("alt", self.alt.clone().unwrap_or_default()).set("loading", "lazy")),
            (_, Some(art)) => Some(part("div", "aspect-[16/9] w-full overflow-hidden").set("aria-hidden", "true").add(Kid::Draw(art))),
            _ => None,
        };
        let above = self.subtitle.clone().map(|line| part("p", cx(&["text-xs font-semibold uppercase tracking-[0.14em]", self.look.tone_or(Color::Primary).text])).say(line));
        let body = part("div", "grid gap-4 p-6 sm:p-8").all(above).add(part("h2", "text-balance text-2xl font-semibold tracking-tight").say(title.clone())).add(Kid::Own(more));
        let panel = part("div", "ot-cd-sheet rounded-3xl border-0 bg-white p-0 text-stone-900 shadow-[0_40px_100px_-20px_rgba(0,0,0,0.5)] ring-1 ring-stone-900/10 dark:bg-stone-900 dark:text-stone-100 dark:ring-white/10")
            .set("id", id).set("popover", "auto").set("role", "dialog").set("aria-label", title).add(shut).all(picture).add(body);
        vec![open, panel]
    }
}

pub fn choose(list: &mut Vec<String>, key: &str, on: bool) {
    list.retain(|known| known != key);
    if on {
        list.push(key.into());
    }
}

#[macro_export]
macro_rules! card {
    (@view $p:ident $a:tt $b:tt $o:tt) => {{
        let mut __hears: ::std::vec::Vec<(&'static str, ::otttter::EventHandler)> = ::std::vec::Vec::new();
        $crate::__card!(@wire $p __hears $b $o);
        $crate::__card!(@draw $p $a __hears)
    }};
    ($($t:tt)*) => { $crate::__go!(@start card Card; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __card {
    (@wire $p:ident $h:ident [] []) => {};
    (@wire $p:ident $h:ident [$b:expr] []) => {
        let __bound: State<bool> = $b;
        let __which = $p.main_switch();
        $p.turn(__which, __bound.get());
        $h.push((__which, ::otttter::EventHandler::new(move |__event: ::otttter::Event| __bound.set(__event.checked))));
    };
    (@wire $p:ident $h:ident [$b:expr] [(pick) $($o:tt)*]) => { $crate::__card!(@wire $p $h [] [{pick $b} $($o)*]); };
    (@wire $p:ident $h:ident [] [(pick) $($o:tt)*]) => { $crate::__card!(@wire $p $h [] [$($o)*]); };
    (@wire $p:ident $h:ident $b:tt [{pick $v:expr} $($o:tt)*]) => {
        let __picked: State<::std::string::String> = $v;
        let __mine = $p.key();
        $p.turn("pick", __picked.get() == __mine);
        $h.push(("pick", ::otttter::EventHandler::new(move |_: ::otttter::Event| __picked.set(::core::clone::Clone::clone(&__mine)))));
        $crate::__card!(@wire $p $h $b [$($o)*]);
    };
    (@wire $p:ident $h:ident $b:tt [{$k:ident $v:expr} $($o:tt)*]) => {
        let __state: State<bool> = $v;
        $p.turn(::core::stringify!($k), __state.get());
        $h.push((::core::stringify!($k), ::otttter::EventHandler::new(move |__event: ::otttter::Event| __state.set(__event.checked))));
        $crate::__card!(@wire $p $h $b [$($o)*]);
    };
    (@wire $p:ident $h:ident [] [compare $($o:tt)*]) => {
        let __own: State<f64> = state($p.cut.take().map_or(50.0, |__cut| __cut.get()));
        $crate::__card!(@wire $p $h [__own] [compare $($o)*]);
    };
    (@wire $p:ident $h:ident [$b:expr] [compare $($o:tt)*]) => {
        let __at: State<f64> = $b;
        $p.cut = ::core::option::Option::Some($crate::Num(__at.get()));
        $h.push(("compare", ::otttter::EventHandler::new(move |__event: ::otttter::Event| if let ::core::result::Result::Ok(__new) = __event.value.parse::<f64>() { __at.set(__new) })));
        $crate::__card!(@wire $p $h [] [$($o)*]);
    };
    (@wire $p:ident $h:ident $b:tt [menu $($o:tt)*]) => {
        let __items = $p.menu.take().unwrap_or_default();
        $p.dots = ::core::option::Option::Some($crate::dropdown!(trigger: $crate::iconbtn!($crate::icons::ellipsis(), label: "More actions", ghost, sm, round), label: "More actions", { __items }));
        $crate::__card!(@wire $p $h $b [$($o)*]);
    };
    (@wire $p:ident $h:ident $b:tt [(modal) $($o:tt)*]) => {
        $p.uid = ::core::option::Option::Some(uid());
        $crate::__card!(@wire $p $h $b [$($o)*]);
    };
    (@own []) => { (::std::vec::Vec::<::otttter::Attr>::new(), ::std::vec::Vec::<(&'static str, ::otttter::EventHandler)>::new()) };
    (@own $a:tt) => { $crate::__pk_split!($a, ["click", "close"]) };
    (@draw $p:ident $a:tt $h:ident) => {{
        let (__given, __caught) = $crate::__card!(@own $a);
        $p.pressed = ::core::option::Option::Some(__caught.iter().any(|(__name, _)| *__name == "click"));
        $p.told = ::core::option::Option::Some(__caught.iter().any(|(__name, _)| *__name == "close"));
        if let ::core::option::Option::Some(Node::Text(__text)) = &$p.badge {
            $p.badge_text = ::core::option::Option::Some(__text.to_string());
        }
        let __undoes = $p.look.has("undo");
        let __part = $p.draw();
        let __hot = $crate::kit::card::goes(&__part);
        let (mut __link, mut __root): (::std::vec::Vec<::otttter::Attr>, ::std::vec::Vec<::otttter::Attr>) = __given.into_iter().partition(|__attr| __hot && $crate::kit::card::LINKED.contains(&__attr.name));
        let mut __shut: ::std::vec::Vec<::otttter::EventHandler> = ::std::vec::Vec::new();
        for (__name, __call) in __caught {
            match __name {
                "close" => __shut.push(__call),
                _ => (if __hot { &mut __link } else { &mut __root }).push(::otttter::Attr { name: __name, value: ::otttter::Value::Handler(__call) }),
            }
        }
        let __calls: ::std::rc::Rc<::std::vec::Vec<::otttter::EventHandler>> = ::std::rc::Rc::new(__shut);
        let __on = |__name: &'static str| {
            let __calls = ::std::rc::Rc::clone(&__calls);
            ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| if __name != "change" || __event.checked { __calls.iter().for_each(|__call| __call.call(__event.clone())) })) }
        };
        $crate::kit::badge::build(
            __part,
            &mut |__tag, __attrs, __kids, __main| {
                let __does = __attrs.iter().find(|(__name, _)| *__name == "data-cd-do").map(|(_, __value)| __value.clone());
                let __key = __attrs.iter().find(|(__name, _)| *__name == "data-cd-key").map(|(_, __value)| __value.clone());
                let (__goes, __gone) = (__attrs.iter().any(|(__name, _)| *__name == "data-cd-go"), __attrs.iter().any(|(__name, _)| *__name == "data-gone"));
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                if let ::core::option::Option::Some(__does) = __does {
                    let __event = if __does == "compare" { "input" } else { "change" };
                    let __mine: ::std::vec::Vec<::otttter::EventHandler> = $h.iter().filter(|(__name, _)| *__name == __does).map(|(_, __call)| __call.clone()).collect();
                    if __does == "dismiss" && __undoes && !__calls.is_empty() && __mine.is_empty() {
                        __attrs.push(__on("change"));
                    }
                    __attrs.extend(__mine.into_iter().map(|__call| ::otttter::Attr { name: __event, value: ::otttter::Value::Handler(__call) }));
                }
                if __gone && !__calls.is_empty() {
                    __attrs.push(__on("animationend"));
                }
                let mut __node = Node::element(__tag, __attrs, __kids);
                if __goes { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __link)); }
                if __main { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __root)); }
                match __key {
                    ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __node),
                    ::core::option::Option::None => __node,
                }
            },
            |__svg| markup(__svg),
        )
    }};
}

pub const LINKED: [&str; 9] = ["target", "rel", "download", "hreflang", "type", "ping", "referrerpolicy", "aria-label", "aria-current"];

pub fn goes<N>(part: &Part<N>) -> bool {
    part.attrs.iter().any(|(name, _)| *name == "data-cd-go") || part.kids.iter().any(|kid| matches!(kid, Kid::Part(inner) if goes(inner)))
}
