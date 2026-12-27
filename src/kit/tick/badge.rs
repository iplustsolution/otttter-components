pub mod count;
pub mod words;

use self::count::{cells, changed, clock, counted, Figure};
use self::words::{Kind, READY};
use super::badge_css as css;
use super::sect::Run;
use super::{part, sign, Kid, Part};
use crate::kit::display::label_paint;
use crate::kit::many_css::hue;
use crate::kit::{cx, fx, FOCUS_RING};
use crate::{icons, Color, Look, Num, Radius, Strs, Variant, Visual};

const BASE: &str = "inline-flex max-w-full shrink-0 items-center justify-center whitespace-nowrap font-semibold leading-none tracking-[0.01em] tabular-nums [&_svg]:shrink-0";
const SIZES: [&str; 5] = [
    "h-[1.125rem] gap-1 px-1.5 text-[0.625rem] [&_svg]:size-2.5",
    "h-5 gap-1 px-2 text-[0.6875rem] [&_svg]:size-3",
    "h-6 gap-1.5 px-2.5 text-xs [&_svg]:size-3.5",
    "h-7 gap-1.5 px-3 text-sm [&_svg]:size-4",
    "h-8 gap-2 px-3.5 text-sm [&_svg]:size-[1.125rem]",
];
const COUNTS: [&str; 5] = ["h-4 min-w-4 px-1", "h-[1.125rem] min-w-[1.125rem] px-1 text-[0.625rem]", "h-5 min-w-5 px-1.5 text-[0.6875rem]", "h-6 min-w-6 px-1.5 text-xs", "h-7 min-w-7 px-2 text-sm"];
const TALL: [&str; 5] = ["[--bd-s:1.125rem]", "[--bd-s:1.25rem]", "[--bd-s:1.5rem]", "[--bd-s:1.75rem]", "[--bd-s:2rem]"];
const TALL_COUNTS: [&str; 5] = ["[--bd-s:1rem]", "[--bd-s:1.125rem]", "[--bd-s:1.25rem]", "[--bd-s:1.5rem]", "[--bd-s:1.75rem]"];
const TALL_DOTS: [&str; 5] = ["[--bd-s:0.375rem]", "[--bd-s:0.5rem]", "[--bd-s:0.625rem]", "[--bd-s:0.75rem]", "[--bd-s:0.875rem]"];
const DOTS: [&str; 5] = ["size-1", "size-1.5", "size-1.5", "size-2", "size-2"];
const ALONE: [&str; 5] = ["size-1.5", "size-2", "size-2.5", "size-3", "size-3.5"];
const ONLY: [&str; 5] = ["w-[1.125rem] px-0", "w-5 px-0", "w-6 px-0", "w-7 px-0", "w-8 px-0"];
const FACES: [&str; 5] = ["-ml-1 size-3", "-ml-1 size-3.5", "-ml-1.5 size-[1.125rem]", "-ml-2 size-5", "-ml-2.5 size-6"];
const KEYS: [&str; 5] = ["-ml-1.5 px-1.5", "-ml-2 px-2", "-ml-2.5 px-2.5", "-ml-3 px-3", "-ml-3.5 px-3.5"];
const CLOSES: [&str; 5] = ["-mr-0.5 size-3 [&_svg]:size-2", "-mr-1 size-3.5 [&_svg]:size-2.5", "-mr-1.5 size-4 [&_svg]:size-3", "-mr-1.5 size-5 [&_svg]:size-3.5", "-mr-2 size-5 [&_svg]:size-3.5"];
const SEALS: [&str; 5] = [
    "size-12 text-[0.625rem] [&_svg]:size-3.5",
    "size-14 text-xs [&_svg]:size-4",
    "size-[4.5rem] text-sm [&_svg]:size-5",
    "size-24 text-lg [&_svg]:size-6",
    "size-32 text-2xl [&_svg]:size-8",
];
const BANDS: [&str; 5] = ["size-[4.5rem]", "size-[5.25rem]", "size-24", "size-28", "size-32"];
const SHAPES: [&str; 12] = ["ribbon", "flag", "notch", "tab", "ticket", "hex", "seal", "burst", "bookmark", "slant", "bubble", "fold"];
const CLIPPED: [&str; 9] = ["ribbon", "flag", "ticket", "hex", "seal", "burst", "bookmark", "slant", "fold"];
const LOUD: [&str; 8] = ["ribbon", "notch", "tab", "seal", "burst", "bookmark", "fold", "bubble"];
const SKINS: [&str; 7] = ["neon", "clay", "crystal", "holo", "terminal", "sketch", "metal"];
const LAYERS: [&str; 4] = ["shimmer", "beam", "aurora", "sparkle"];
const PLACES: [(&str, &str, &str, &str, &str, &str); 8] = [
    ("top-right", "right-0 top-0 translate-x-1/2 -translate-y-1/2", "right-[14.6%] top-[14.6%] translate-x-1/2 -translate-y-1/2", "right-3 top-3", "100%", "0%"),
    ("top-left", "left-0 top-0 -translate-x-1/2 -translate-y-1/2", "left-[14.6%] top-[14.6%] -translate-x-1/2 -translate-y-1/2", "left-3 top-3", "0%", "0%"),
    ("bottom-right", "bottom-0 right-0 translate-x-1/2 translate-y-1/2", "bottom-[14.6%] right-[14.6%] translate-x-1/2 translate-y-1/2", "bottom-3 right-3", "100%", "100%"),
    ("bottom-left", "bottom-0 left-0 -translate-x-1/2 translate-y-1/2", "bottom-[14.6%] left-[14.6%] -translate-x-1/2 translate-y-1/2", "bottom-3 left-3", "0%", "100%"),
    ("top", "left-1/2 top-0 -translate-x-1/2 -translate-y-1/2", "left-1/2 top-0 -translate-x-1/2 -translate-y-1/2", "left-1/2 top-3 -translate-x-1/2", "50%", "0%"),
    ("bottom", "bottom-0 left-1/2 -translate-x-1/2 translate-y-1/2", "bottom-0 left-1/2 -translate-x-1/2 translate-y-1/2", "bottom-3 left-1/2 -translate-x-1/2", "50%", "100%"),
    ("left", "left-0 top-1/2 -translate-x-1/2 -translate-y-1/2", "left-0 top-1/2 -translate-x-1/2 -translate-y-1/2", "left-3 top-1/2 -translate-y-1/2", "0%", "50%"),
    ("right", "right-0 top-1/2 translate-x-1/2 -translate-y-1/2", "right-0 top-1/2 translate-x-1/2 -translate-y-1/2", "right-3 top-1/2 -translate-y-1/2", "100%", "50%"),
];
const BAND: &str = "pointer-events-auto absolute flex w-[150%] max-w-none rounded-none px-0 shadow-md";
const PRESS: &str = "cursor-pointer no-underline transition duration-150 hover:brightness-95 active:scale-95 motion-reduce:transition-none dark:hover:brightness-125";
const PRESS_SHELL: &str = "cursor-pointer no-underline";
const PRESS_BODY: &str = "transition duration-150 [:hover>&]:brightness-95 [:active>&]:scale-95 motion-reduce:transition-none dark:[:hover>&]:brightness-125";
const POP: &str = "transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] starting:scale-50 starting:opacity-0 motion-reduce:transition-none";
const EMPTY: &str = "transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] data-none:invisible data-none:scale-0 motion-reduce:transition-none";
const TIP: &str = "ot-bd-tip whitespace-normal rounded-lg bg-stone-900 px-2.5 py-1.5 text-center font-sans text-xs font-medium normal-case leading-snug tracking-normal text-white shadow-lg [text-shadow:none] dark:bg-stone-100 dark:text-stone-900";
const CLOSE: &str = "ot-bd-x relative z-10 inline-flex cursor-pointer items-center justify-center rounded-full opacity-65 transition before:absolute before:-inset-1 hover:bg-current/15 hover:opacity-100 has-[:focus-visible]:opacity-100 has-[:focus-visible]:outline-2";
const TICK: &str = "<svg class=\"ot-bd-tick\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.2 8.6l3.1 3.1 6.5-7.2\"/></svg>";

props! {
    Badge [
        "dot", "pulse", "caps", "mono", "upper",
        "zero", "compact", "still", "nudge", "invert", "announce",
        "circle", "inside", "cut", "ring", "icon_only",
        "ribbon", "flag", "notch", "tab", "ticket", "hex", "seal", "burst", "bookmark", "slant", "bubble", "fold",
        "verified", "live", "new", "beta", "pro", "ai",
        "neon", "clay", "crystal", "holo", "terminal", "sketch", "metal",
        "shimmer", "shine", "beam", "aurora", "sparkle", "float", "pop",
        "loading", "copy", "close",
    ] {
        icon: Visual,
        end: Visual,
        text_class: String,
        dot_class: String,
        key_class: String,
        wrap_class: String,
        count: Num,
        max: Num,
        total: Num,
        delta: Num,
        unit: String,
        prefix: String,
        suffix: String,
        status: String,
        priority: String,
        method: String,
        code: Num,
        language: String,
        version: String,
        rank: Num,
        added: Num,
        removed: Num,
        key: String,
        sub: String,
        progress: Num,
        image: String,
        label: String,
        tip: String,
        href: String,
        on: N,
        corner: String,
        truncate: Num,
        close_text: String,
        copy: String,
        copied_text: String,
        until: String,
        expires: Num,
        soon: Num,
        ended: String,
        finish: Run,
        until_seen: String,
        remember: String,
        copied: bool,
        left: i64,
        shown: bool,
    }
}

props! {
    Badges ["auto", "wrap"] {
        items: Strs,
        max: Num,
        label: String,
        item_class: String,
    }
}

fn read(number: Option<Num>) -> Option<f64> {
    number.map(Num::get).filter(|number| number.is_finite())
}

fn heavy(variant: Variant) -> bool {
    matches!(variant, Variant::Solid | Variant::Glow | Variant::Gradient | Variant::Raised | Variant::Shadow)
}

fn hued(variant: Variant) -> &'static str {
    match variant {
        Variant::Solid => "bg-(--bd-fill) text-(color:--bd-on)",
        Variant::Glow => "bg-(--bd-fill) text-(color:--bd-on) shadow-[0_0_1em_-0.1em_var(--bd-h)]",
        Variant::Gradient => "bg-linear-to-br from-(--bd-fill) to-(--bd-dusk) text-(color:--bd-on)",
        Variant::Raised => "bg-(--bd-fill) text-(color:--bd-on) shadow-[inset_0_-2px_0_rgba(0,0,0,0.22),0_1px_2px_rgba(0,0,0,0.18)]",
        Variant::Shadow => "bg-(--bd-fill) text-(color:--bd-on) shadow-md",
        Variant::Outline => "border border-(color:--bd-h) text-(color:--bd-deep)",
        Variant::Dashed => "border border-dashed border-(color:--bd-h) text-(color:--bd-deep)",
        Variant::Ghost => "text-(color:--bd-deep)",
        Variant::Link => "text-(color:--bd-deep) underline underline-offset-2",
        Variant::Glass => "border border-white/40 bg-(--bd-tint) text-(color:--bd-deep) backdrop-blur-md dark:border-white/15",
        Variant::Soft => "border border-(color:--bd-edge) bg-(--bd-tint) text-(color:--bd-deep)",
    }
}

fn formed(variant: Variant) -> &'static str {
    match variant {
        Variant::Gradient => "bg-linear-to-br from-(--bd-fill) to-(--bd-dusk) text-(color:--bd-on)",
        variant if heavy(variant) => "bg-(--bd-fill) text-(color:--bd-on)",
        Variant::Outline | Variant::Dashed => "text-(color:--bd-deep) [--bd-e:var(--bd-h)]",
        Variant::Ghost | Variant::Link => "text-(color:--bd-deep)",
        _ => "bg-(--bd-tint) text-(color:--bd-deep) [--bd-e:var(--bd-edge)]",
    }
}

struct Plan {
    kind: Kind,
    figure: Option<Figure>,
    trend: Option<Visual>,
    variant: Variant,
    color: Option<Color>,
    hue: Option<Color>,
    shape: Option<&'static str>,
    skin: Option<&'static str>,
    place: Option<usize>,
    band: bool,
    alone: bool,
    tally: bool,
    empty: bool,
    sheets: String,
}

impl<N> Badge<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn first(&self, words: &[&'static str]) -> Option<&'static str> {
        words.iter().copied().find(|word| self.has(word))
    }

    pub fn plain(&self) -> String {
        let kind = self.kind().0;
        if kind.text.is_empty() { read(self.count).map(count::plain).unwrap_or_default() } else { kind.text }
    }

    fn kind(&self) -> (Kind, bool) {
        let named = self.first(&READY);
        if let Some(status) = self.status.as_deref().filter(|status| !status.trim().is_empty()).or(named) {
            return (words::state(status), false);
        }
        if let Some(priority) = &self.priority {
            return (words::priority(priority), false);
        }
        if let Some(method) = &self.method {
            return (words::method(method), false);
        }
        if let Some(code) = read(self.code) {
            return (words::code(code.max(0.0) as u32), false);
        }
        if let Some(language) = &self.language {
            return (words::language(language), false);
        }
        if let Some(version) = &self.version {
            return (words::version(version), false);
        }
        read(self.rank).map_or_else(Default::default, |place| words::rank(place.max(0.0) as u32))
    }

    fn figure(&self) -> (Option<Figure>, Option<Visual>, Option<Color>) {
        if let Some(left) = self.left {
            let soon = read(self.soon).unwrap_or(60.0) as i64;
            return (Some(clock(left)), None, (left <= soon).then_some(Color::Red));
        }
        if let Some(count) = read(self.count) {
            return (Some(counted(count, read(self.max), self.has("compact"))), None, None);
        }
        if let Some(delta) = read(self.delta) {
            let good = if self.has("invert") { delta < 0.0 } else { delta > 0.0 };
            let color = if delta == 0.0 { Color::Stone } else if good { Color::Emerald } else { Color::Red };
            let arrow = if delta > 0.0 { icons::trending_up() } else if delta < 0.0 { icons::trending_down() } else { icons::minus() };
            return (Some(changed(delta, self.unit.as_deref().unwrap_or("%"))), Some(arrow.into()), Some(color));
        }
        let idle = self.kids.is_empty() && self.progress.is_some();
        (read(self.progress).filter(|_| idle).map(|part| counted(part.clamp(0.0, 100.0).round(), None, false)), None, None)
    }

    fn plan(&self) -> Plan {
        let (kind, medal) = self.kind();
        let (figure, trend, turn) = self.figure();
        let look = &self.look;
        let shape = self.first(&SHAPES);
        let skin = self.first(&SKINS).or(medal.then_some("metal"));
        let on = self.on.is_some();
        let corner = self.corner.as_deref().map(|corner| corner.trim().to_lowercase().replace(['_', ' '], "-"));
        let place = match (&corner, on) {
            (None, false) => None,
            (corner, _) => Some(PLACES.iter().position(|place| Some(place.0) == corner.as_deref()).unwrap_or(0)),
        };
        let band = shape == Some("ribbon") && place.is_some_and(|at| at < 4);
        let bare = self.kids.is_empty() && kind.text.is_empty() && self.icon.is_none() && self.image.is_none() && self.added.is_none() && self.removed.is_none();
        let alone = bare && figure.is_none() && (self.has("dot") || self.has("pulse"));
        let tally = bare && self.count.is_some() && self.key.is_none() && self.total.is_none();
        let usual = on.then_some(Color::Danger).filter(|_| shape.is_none());
        let explicit = look.color;
        let color = turn.filter(|_| self.left.is_some() || explicit.is_none()).or(explicit).or(kind.color).or(usual);
        let loud = on || alone || shape.is_some_and(|shape| LOUD.contains(&shape));
        let variant = look.variant.unwrap_or(if loud { Variant::Solid } else { Variant::Soft });
        let driven = explicit.is_none() && kind.color.is_some() || turn.is_some() || self.left.is_some() || kind.live;
        let hue = (driven || shape.is_some() || skin.is_some()).then(|| color.unwrap_or_default());
        let empty = tally && !self.has("zero") && read(self.count) == Some(0.0);
        Plan { kind, figure, trend, variant, color, hue, shape, skin, place, band, alone, tally, empty, sheets: String::new() }
    }

    fn text_classes(&self) -> String {
        crate::tw("truncate leading-[round(1.5em,2px)]", self.text_class.as_deref())
    }

    fn dot(&self, plan: &Plan) -> Part<N> {
        let color = if plan.alone || heavy(plan.variant) && plan.skin.is_none() { "bg-current opacity-80" } else if plan.hue.is_some() { "bg-(--bd-h)" } else { self.look.tone().fill };
        let ping = self.has("pulse").then(|| part("span", cx(&["absolute inset-0 animate-ping motion-reduce:animate-none rounded-full opacity-75", color])));
        let disc = part("span", crate::tw(&cx(&["relative inline-flex rounded-full", self.look.pick(DOTS), color]), self.dot_class.as_deref()));
        part("span", "relative inline-flex shrink-0").set("aria-hidden", "true").all(ping).add(disc)
    }

    fn lead(&mut self, plan: &mut Plan) -> Option<Part<N>> {
        if self.has("loading") {
            return Some(sign("inline-flex animate-spin motion-reduce:animate-none", icons::loader_circle()));
        }
        if let Some(level) = read(self.progress).filter(|_| self.has("ring")) {
            let level = level.clamp(0.0, 100.0) * 0.377;
            let ring = "cx=\"8\" cy=\"8\" r=\"6\"";
            return Some(sign("inline-flex", Visual::Svg(format!("<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.6\" aria-hidden=\"true\"><circle {ring} opacity=\".25\"/><circle class=\"transition-[stroke-dasharray] duration-500 motion-reduce:transition-none\" {ring} stroke-linecap=\"{}\" stroke-dasharray=\"{level:.2} 40\" transform=\"rotate(-90 8 8)\"/></svg>", if level > 0.5 { "round" } else { "butt" }))));
        }
        if let Some(src) = self.image.take() {
            let class = cx(&["shrink-0 rounded-full object-cover", self.look.pick(FACES)]);
            return Some(part("img", class).set("src", src).set("alt", ""));
        }
        if self.has("dot") || self.has("pulse") {
            return Some(self.dot(plan));
        }
        if plan.kind.live {
            return Some(part("span", crate::tw("ot-bd-live", self.dot_class.as_deref())).set("aria-hidden", "true"));
        }
        let usual = match (self.left.is_some(), plan.shape) {
            (true, _) => Some(icons::clock().into()),
            (_, Some("seal")) if self.has("verified") => Some(icons::check().into()),
            _ => plan.trend.take().or_else(|| plan.kind.icon.take()),
        };
        self.icon.take().or(usual).map(|icon| sign("inline-flex", icon))
    }

    fn tail(&mut self, plan: &mut Plan) -> Option<Part<N>> {
        if let Some(done) = self.copied {
            let icon = if done { Visual::Svg(TICK.into()) } else { self.end.take().unwrap_or_else(|| icons::copy().into()) };
            if done {
                plan.sheets.push_str(css::ticked());
            }
            return Some(sign(if done { "inline-flex" } else { "inline-flex opacity-60" }, icon));
        }
        self.end.take().map(|end| sign("inline-flex", end))
    }

    fn number(&self, plan: &mut Plan, words: &str) -> Option<Part<N>> {
        let figure = plan.figure.take()?;
        let (before, after) = (self.prefix.clone().unwrap_or_default(), self.suffix.clone().unwrap_or_default());
        let after = if self.count.is_none() && self.delta.is_none() && self.left.is_none() { "%".into() } else { after };
        let total = read(self.total).map(|total| count::plain(total.max(0.0)));
        let said = match (&self.label, &total) {
            (Some(label), _) => label.clone(),
            (_, Some(total)) => format!("{before}{}{after} of {total}", figure.said),
            _ => format!("{before}{}{after}", figure.said),
        };
        let shown = format!("{before}{}{after}", figure.shown);
        let body = if self.has("still") { part("span", "").set("aria-hidden", "true").say(shown) } else { cells(&shown) };
        if !self.has("still") {
            plan.sheets.push_str(&css::roll());
        }
        let total = total.map(|total| part("span", "opacity-65").set("aria-hidden", "true").say(format!("/{total}")));
        let heard = part("span", "sr-only").when(self.has("announce"), "role", "status").say(said);
        Some(part("span", cx(&["inline-flex shrink-0 items-center", words])).add(body).all(total).add(heard))
    }

    fn text(&mut self, plan: &mut Plan) -> Vec<Part<N>> {
        let class = self.text_classes();
        let mut kids: Vec<Kid<N>> = std::mem::take(&mut self.kids).into_iter().map(Kid::Own).collect();
        let finished = self.left.is_some_and(|left| left <= 0);
        if let (true, Some(ended)) = (finished, self.ended.take()) {
            kids = vec![Kid::Text(ended)];
            plan.figure = None;
        } else if kids.is_empty() && !plan.kind.text.is_empty() {
            kids.push(Kid::Text(std::mem::take(&mut plan.kind.text)));
        }
        let lone = kids.is_empty() && self.text_class.is_some();
        let number = self.number(plan, if lone { &class } else { "" });
        let (added, removed) = (read(self.added), read(self.removed));
        let mut out = Vec::new();
        let hidden = self.label.is_some() && number.is_none();
        if self.has("icon_only") {
            return vec![Part { kids: self.label.take().map_or(kids, |label| vec![Kid::Text(label)]), ..part("span", "sr-only") }];
        }
        if let (true, Some(label)) = (hidden, self.label.take()) {
            out.push(part("span", "sr-only").say(label));
        }
        let words = (!kids.is_empty()).then(|| {
            let letters = read(self.truncate).map(|letters| letters.max(1.0) as usize);
            if let Some(letters) = letters {
                plan.sheets.push_str(&css::narrow(letters));
            }
            let words = Part { kids, ..part("span", class) };
            words.when(hidden, "aria-hidden", "true").put("data-bd-max", letters.map(|letters| letters.to_string()))
        });
        let ahead = self.left.is_some();
        let (one, two) = if ahead { (words, number) } else { (number, words) };
        out.extend(one);
        out.extend(two);
        for (amount, sign, word, tint) in [(added, "+", "added", "text-emerald-700 dark:text-emerald-400"), (removed, "\u{2212}", "removed", "text-red-700 dark:text-red-400")] {
            if let Some(amount) = amount {
                let amount = count::plain(amount.abs());
                out.push(part("span", tint).add(part("span", "").set("aria-hidden", "true").say(format!("{sign}{amount}"))).add(part("span", "sr-only").say(format!("{amount} {word}"))));
            }
        }
        if let Some(sub) = self.sub.take() {
            out.push(part("span", if matches!(plan.shape, Some("seal" | "burst")) { "text-[0.62em] font-bold uppercase tracking-wide opacity-90" } else { "font-medium opacity-75" }).say(sub));
        }
        out
    }

    fn key_part(&mut self, plan: &Plan) -> Option<Part<N>> {
        let key = self.key.take()?;
        let tint = if heavy(plan.variant) { "bg-black/25" } else { "bg-stone-900/[0.07] text-stone-700 dark:bg-white/10 dark:text-stone-200" };
        let line = match plan.shape {
            Some("ticket") => "-ml-[calc(var(--bd-s)*0.5)] rounded-l-none border-r border-dashed border-current/45 pl-[calc(var(--bd-s)*0.5)]",
            Some("hex" | "slant" | "ribbon") => "-ml-[calc(var(--bd-s)*0.55)] pl-[calc(var(--bd-s)*0.55)]",
            _ => "",
        };
        let class = crate::tw(&cx(&["inline-flex shrink-0 items-center gap-[inherit] self-stretch rounded-l-[inherit]", self.look.pick(KEYS), tint]), Some(line));
        let icon = self.icon.take().map(|icon| sign("inline-flex", icon));
        Some(part("span", crate::tw(&class, self.key_class.as_deref())).all(icon).say(key))
    }

    fn close_part(&mut self, plan: &mut Plan) -> Option<Part<N>> {
        if !self.has("close") && !self.has("told") {
            return None;
        }
        plan.sheets.push_str(css::leave());
        if self.shown == Some(false) {
            return None;
        }
        let word = self.close_text.take().unwrap_or_else(|| "Remove".into());
        let input = part("input", "sr-only").set("type", "checkbox").set("aria-label", word);
        let gone = self.has("told").then(|| part("i", "sr-only").set("data-gone", "").set("aria-hidden", "true"));
        Some(part("label", cx(&[CLOSE, self.look.pick(CLOSES)])).add(input).all(gone).add(sign("inline-flex", icons::x())))
    }

    fn layers(&self, plan: &mut Plan) -> Vec<Part<N>> {
        let mut names: Vec<&str> = LAYERS.iter().copied().filter(|name| self.has(name)).collect();
        if self.has("shine") {
            names.push("glint");
        }
        let mut out: Vec<Part<N>> = names.iter().filter_map(|name| fx::layer(name)).map(|class| part("span", class).set("aria-hidden", "true")).collect();
        if self.has("nudge") {
            names.push("bump");
        }
        plan.sheets.push_str(&fx::css(&names).unwrap_or_default());
        if let Some(level) = read(self.progress).filter(|_| !self.has("ring")) {
            let bar = format!("<svg viewBox=\"0 0 100 1\" preserveAspectRatio=\"none\" fill=\"currentColor\" aria-hidden=\"true\"><rect class=\"transition-[width] duration-500 ease-out motion-reduce:transition-none\" width=\"{}\" height=\"1\"/></svg>", level.clamp(0.0, 100.0));
            out.push(part("span", "absolute inset-0 -z-10 overflow-hidden rounded-[inherit] opacity-20 [&_svg]:size-full").set("aria-hidden", "true").add(Kid::Draw(bar)));
        }
        out
    }

    fn paint(&self, plan: &Plan) -> String {
        match (plan.skin, plan.shape, plan.hue) {
            (Some(_), None, _) => String::new(),
            (_, Some(_), _) => formed(plan.variant).into(),
            (_, _, Some(_)) => hued(plan.variant).into(),
            _ => label_paint(&Look { color: plan.color, ..Look::default() }, plan.variant),
        }
    }

    fn own_class(&self, plan: &Plan, layered: bool) -> String {
        let look = &self.look;
        let big = matches!(plan.shape, Some("seal" | "burst")) && !self.has("icon_only");
        let radius = match (plan.shape, plan.skin) {
            (Some("ribbon" | "flag" | "hex" | "slant" | "bookmark" | "seal" | "burst"), _) => "",
            (Some("fold"), _) => "rounded-[0.3em]",
            (None, None) | (None, Some("neon" | "clay" | "crystal" | "holo" | "metal")) => look.radius_or(Radius::Full).class(),
            _ => look.radius.map_or("", Radius::class),
        };
        let extra = cx(&[
            if plan.tally { look.pick(COUNTS) } else { "" },
            match plan.shape {
                Some("hex" | "slant" | "ribbon") if !plan.band => "px-[calc(var(--bd-s)*0.55)]",
                Some("flag") => "pr-[calc(var(--bd-s)*0.6)]",
                Some("ticket") => "px-[calc(var(--bd-s)*0.5)]",
                Some("fold") => "pr-[calc(var(--bd-s)*0.5)]",
                Some("bookmark") => "h-[calc(var(--bd-s)*1.75)] min-w-[calc(var(--bd-s)*1.1)] items-start pt-[calc(var(--bd-s)*0.36_-_0.25em)] [&>*]:min-h-[1.5em] [&>*]:items-center",
                Some("notch") => "h-[calc(var(--bd-s)*0.95)]",
                _ => "",
            },
            if big { "flex-col gap-0 whitespace-normal px-[0.6em] text-center font-extrabold tracking-tight [&>.truncate]:leading-tight" } else { "" },
            if big { look.pick(SEALS) } else { "" },
            if self.has("icon_only") { look.pick(ONLY) } else { "" },
        ]);
        let base = if plan.alone { cx(&["inline-flex shrink-0 forced-colors:border-4", look.pick(ALONE)]) } else { crate::tw(&cx(&[BASE, look.pick(SIZES)]), Some(&extra)) };
        let formed = plan.shape.is_some();
        let band = if plan.band { BAND } else { "" };
        crate::tw(
            &cx(&[
                &base,
                radius,
                &self.paint(plan),
                if plan.hue.is_some() { css::MIXES } else { "" },
                if formed { look.pick(TALL) } else { "" },
                if formed && !plan.band { plan.shape.and_then(|shape| CLASSES.iter().find(|(name, _)| *name == shape)).map_or("", |(_, class)| class) } else { "" },
                if layered { "isolate" } else { "" },
                if plan.kind.dashed && look.variant.is_none() && !formed { "border-dashed" } else { "" },
                if self.has("caps") { "uppercase tracking-[0.1em]" } else if self.has("upper") { "uppercase" } else { "" },
                if self.has("mono") || plan.kind.mono { "font-mono" } else { "" },
                if self.has("nudge") { "ot-bump" } else { "" },
                if self.has("float") { "ot-bd-float" } else { "" },
                if self.has("close") || self.has("told") { "ot-bd-go" } else { "" },
                if self.has("aurora") { "text-white dark:text-white border-transparent dark:border-transparent" } else { "" },
            ]),
            Some(band),
        )
    }

    fn seat(&self, plan: &Plan, cut: bool) -> String {
        let Some(at) = plan.place else { return "relative".into() };
        let (_, edge, circle, inside, ..) = PLACES[at];
        let hangs = matches!(plan.shape, Some("notch" | "bookmark" | "tab"));
        let place = match (plan.shape, self.on.is_some() && !self.has("inside")) {
            _ if hangs => hung(plan.shape, at),
            (_, true) if self.has("circle") => circle,
            (_, true) => edge,
            _ => inside,
        };
        let ring = if self.on.is_some() && !self.has("inside") && plan.shape.is_none() && !cut { "ring-2 ring-white dark:ring-stone-950" } else { "" };
        cx(&["absolute z-10", place, ring, if cut && !plan.alone { "w-(--w) px-0" } else { "" }])
    }

    pub fn draw(mut self) -> Part<N> {
        let mut plan = self.plan();
        let own = std::mem::take(&mut self.look.class);
        let (href, press) = (self.href.take(), self.has("press") || self.copied.is_some());
        let active = href.is_some() || press;
        let closes = self.has("close") || self.has("told");
        let letters = plan.figure.as_ref().map_or(0, |figure| figure.shown.chars().count());
        let cut = self.on.is_some() && self.has("cut") && !self.has("inside") && (plan.alone || plan.tally && letters < 5 && self.prefix.is_none() && self.suffix.is_none());
        if let Some(color) = plan.hue {
            plan.sheets.push_str(&css::hues(color));
        }
        if let (Some(skin), None) = (plan.skin, plan.shape) {
            plan.sheets.push_str(&css::skin(skin).unwrap_or_default());
        }
        if let Some(shape) = plan.shape.filter(|_| !plan.band) {
            plan.sheets.push_str(&css::shape(shape, self.has("icon_only")));
        }
        if self.has("float") {
            plan.sheets.push_str(css::float());
        }
        if plan.kind.live {
            plan.sheets.push_str(&css::loud());
        }
        let counted = plan.figure.is_some();
        let layers = self.layers(&mut plan);
        let key = self.key_part(&plan);
        let mut lead = if plan.alone { None } else { self.lead(&mut plan) };
        let done = self.copied.map(|done| part("span", "sr-only").set("role", "status").all(done.then(|| Kid::Text(self.copied_text.take().unwrap_or_else(|| "Copied".into())))));
        let nested = active && closes;
        let labelled = self.label.is_some();
        let over = self.left.is_some_and(|left| left <= 0) && self.ended.is_none();
        let mut text = if plan.alone { self.label.take().map(|label| part("span", "sr-only").say(label)).into_iter().collect() } else { self.text(&mut plan) };
        let tail = self.tail(&mut plan);
        let close = self.close_part(&mut plan);
        let tip = self.tip.take();
        let clipped = plan.shape.is_some_and(|shape| CLIPPED.contains(&shape)) && !plan.band;
        let shell = clipped && (active || tip.is_some()) || active && tip.is_some();
        let focus = cx(&[FOCUS_RING, plan.color.unwrap_or_default().tone().focus]);
        let formed = !layers.is_empty() || plan.shape.is_some() || plan.skin.is_some();
        let relative = formed || counted || labelled || plan.place.is_some() || tip.is_some() || self.has("icon_only") || nested || press;
        let seat = if relative { self.seat(&plan, cut) } else { String::new() };
        let around = cx(&[
            &seat,
            if !active { "" } else if shell { PRESS_SHELL } else { PRESS },
            if active && !nested || tip.is_some() { &focus } else { "" },
            if self.has("pop") || self.shown.is_some() { POP } else { "" },
            if plan.tally && self.on.is_some() { EMPTY } else { "" },
        ]);
        let gone = plan.empty && self.on.is_none() || self.shown == Some(false) || over;
        let tag = match (&href, press) {
            _ if nested => "span",
            (Some(_), _) => "a",
            (_, true) => "button",
            _ => "span",
        };
        if nested {
            let mut whole = part(if href.is_some() { "a" } else { "button" }, cx(&["inline-flex min-w-0 items-center gap-[inherit] rounded-[inherit] text-inherit no-underline after:absolute after:inset-0 after:rounded-[inherit]", &focus])).put("href", href.clone()).when(href.is_none(), "type", "button").all(lead.take()).all(text);
            whole.main = true;
            text = vec![whole];
        }
        let free = plan.place.is_none() && !self.has("float");
        let bubble = tip.map(|tip| {
            plan.sheets.push_str(&css::tip());
            (part("span", "sr-only").say(format!(", {tip}")), part("span", TIP).set("aria-hidden", "true").when(free, "data-free", "").say(tip))
        });
        let inner = self.own_class(&plan, formed);
        let held = cx(&["relative", if active { PRESS_BODY } else { "" }]);
        let class = crate::tw(&cx(&[&inner, if shell { &held } else { &around }]), own.as_deref());
        let big = matches!(plan.shape, Some("seal" | "burst")) && !self.has("icon_only");
        let ping = (plan.alone && self.has("pulse")).then(|| part("span", "absolute inset-0 -z-10 animate-ping rounded-full bg-inherit opacity-75 motion-reduce:animate-none").set("aria-hidden", "true"));
        let mut body = part(if shell { "span" } else { tag }, class)
            .put("data-bd", plan.hue.map(|color| hue(color).into()))
            .put("data-bd-skin", plan.skin.filter(|_| plan.shape.is_none()).map(Into::into))
            .when(plan.kind.live && self.look.variant.is_none(), "data-bd-live", "")
            .when(big, "data-big", "")
            .when(plan.shape == Some("bubble") && matches!(plan.variant, Variant::Outline | Variant::Dashed), "data-line", "")
            .put("data-pace", self.has("nudge").then(|| if read(self.count).unwrap_or_default() as i64 % 2 == 0 { "even".into() } else { "odd".into() }))
            .all(ping)
            .all(layers)
            .all(key)
            .all(lead);
        body = body.all(text).all(tail).all(close).all(done);
        let mut root = if shell { part(tag, cx(&["inline-flex max-w-full", if plan.shape.is_some() { "rounded-md" } else { self.look.radius_or(Radius::Full).class() }, &around])).add(body) } else { body };
        root = root.put("id", self.look.id.take()).when(gone, "hidden", "").when(plan.empty && self.on.is_some(), "data-none", "");
        if !nested {
            root = root.put("href", href).when(tag == "button", "type", "button").when(tag == "span" && bubble.is_some(), "tabindex", "0");
            root.main = true;
        }
        if let Some((heard, seen)) = bubble {
            root = root.add(heard).add(seen);
        }
        let place = plan.place.map(|at| PLACES[at]);
        if let (true, Some((.., x, y))) = (cut, place) {
            let near = |far: &'static str| match (self.has("circle"), far) {
                (true, "0%") => "14.6%",
                (true, "100%") => "85.4%",
                _ => far,
            };
            let (x, y) = if x == "50%" || y == "50%" { (x, y) } else { (near(x), near(y)) };
            plan.sheets.push_str(&css::layered(&css::hole(x, y)));
            root = self.sheet(root, &plan);
            let letters = if plan.empty { 0 } else { letters.max(1) };
            return self.around(root, plan.band).set("data-bd-hole", format!("h{x}{y}").replace(['%', '.'], "")).set("data-l", letters.to_string());
        }
        root = self.sheet(root, &plan);
        if plan.band {
            root = self.corner_band(root, &plan);
        }
        if self.on.is_some() { self.around(root, plan.band) } else { root }
    }

    fn sheet(&self, root: Part<N>, plan: &Plan) -> Part<N> {
        if plan.sheets.is_empty() { root } else { root.add(part("style", "").say(plan.sheets.clone())) }
    }

    fn corner_band(&self, mut root: Part<N>, plan: &Plan) -> Part<N> {
        let (side, turn) = match plan.place {
            Some(1) => ("left-0 top-0", "left-[-41%] top-[calc(34%-var(--bd-s)/2)] -rotate-45"),
            Some(2) => ("bottom-0 right-0", "bottom-[calc(34%-var(--bd-s)/2)] left-[-9%] -rotate-45"),
            Some(3) => ("bottom-0 left-0", "bottom-[calc(34%-var(--bd-s)/2)] left-[-41%] rotate-45"),
            _ => ("right-0 top-0", "left-[-9%] top-[calc(34%-var(--bd-s)/2)] rotate-45"),
        };
        if let Some((_, class)) = root.attrs.iter_mut().find(|(name, _)| *name == "class") {
            *class = crate::tw(&crate::tw(class, Some("right-auto translate-x-0 translate-y-0")), Some(turn));
        }
        part("span", cx(&["pointer-events-none absolute z-10 overflow-hidden", side, self.look.pick(BANDS), self.look.pick(TALL)])).add(root)
    }

    fn around(&mut self, root: Part<N>, block: bool) -> Part<N> {
        let block = block || self.first(&["notch", "tab", "bookmark"]).is_some();
        let tall = if self.count.is_some() { TALL_COUNTS } else { TALL_DOTS };
        let class = cx(&["ot-bd-on relative", if block { "block" } else { "inline-flex shrink-0 align-middle" }, if self.has("cut") { self.look.pick(tall) } else { "" }]);
        part(if block { "div" } else { "span" }, crate::tw(&class, self.wrap_class.as_deref())).all(self.on.take().map(Kid::Own)).add(root)
    }
}

const CLASSES: [(&str, &str); 12] = [
    ("ribbon", "ot-bd-ribbon"), ("flag", "ot-bd-flag"), ("notch", "ot-bd-notch"), ("tab", "ot-bd-tab"), ("ticket", "ot-bd-ticket"), ("hex", "ot-bd-hex"),
    ("seal", "ot-bd-seal"), ("burst", "ot-bd-burst"), ("bookmark", "ot-bd-bookmark"), ("slant", "ot-bd-slant"), ("bubble", "ot-bd-bubble"), ("fold", "ot-bd-fold"),
];

fn hung(shape: Option<&str>, at: usize) -> &'static str {
    match (shape, at) {
        (Some("tab"), 1) => "bottom-full left-5",
        (Some("tab"), 4) => "bottom-full left-1/2 -translate-x-1/2",
        (Some("tab"), _) => "bottom-full right-5",
        (_, 1) => "left-5 top-0",
        (_, 4) => "left-1/2 top-0 -translate-x-1/2",
        _ => "right-5 top-0",
    }
}

impl<N: From<String>> Badges<N> {
    pub fn rows(mut self) -> (Look, Vec<Badge<N>>, String) {
        let items = self.items.take().unwrap_or_default().0;
        let most = read(self.max).map_or(items.len(), |max| max.max(0.0) as usize);
        let most = if items.len() == most + 1 { most + 1 } else { most };
        let make = |text: Option<&String>| {
            let mut look = Look { id: None, class: self.item_class.clone(), ..self.look.clone() };
            if let (true, Some(text)) = (self.look.has("auto"), text) {
                look.color = Some(Color::from_text(text));
            }
            look
        };
        let mut all: Vec<Badge<N>> = items.iter().take(most).map(|text| Badge { look: make(Some(text)), kids: vec![N::from(text.clone())], ..Badge::default() }).collect();
        if items.len() > most {
            let rest = &items[most..];
            all.push(Badge { look: make(None), count: Some(Num(rest.len() as f64)), prefix: Some("+".into()), label: Some(format!("{} more", rest.len())), tip: Some(rest.join(", ")), ..Badge::default() });
        }
        let class = crate::tw(&cx(&["inline-flex min-w-0 max-w-full items-center", if self.look.has("wrap") { "flex-wrap" } else { "" }, self.look.pick(["gap-1", "gap-1", "gap-1.5", "gap-2", "gap-2"])]), self.look.class.as_deref());
        (self.look, all, class)
    }
}

pub type Attrs = Vec<(&'static str, String)>;

pub fn build<N: From<String>>(piece: Part<N>, make: &mut dyn FnMut(&'static str, Attrs, Vec<N>, bool) -> N, svg: fn(String) -> N) -> N {
    let kids = piece
        .kids
        .into_iter()
        .map(|kid| match kid {
            Kid::Text(text) => N::from(text),
            Kid::Draw(text) => svg(text),
            Kid::Own(own) => own,
            Kid::Part(inner) => build(inner, make, svg),
        })
        .collect();
    make(piece.tag, piece.attrs, kids, piece.main)
}

#[macro_export]
macro_rules! badge {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__badge!(@wake $p $a $o) };
    ($($t:tt)*) => { $crate::__go!(@start badge Badge; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __badge {
    (@wake $p:ident $a:tt []) => { $crate::__badge!(@draw $p $a) };
    (@wake $p:ident [$($a:tt)*] [copy $($o:tt)*]) => {{
        let __copier = copier();
        $p.copied = ::core::option::Option::Some(__copier.copied());
        let __text = $p.copy.take().unwrap_or_else(|| $crate::__badge!(@text $p));
        $crate::__badge!(@wake $p [$($a)* onclick: move || __copier.copy(&__text),] [$($o)*])
    }};
    (@wake $p:ident $a:tt [until $($o:tt)*]) => {{
        let __now = now();
        let __zone = ::core::option::Option::Some("sv-SE");
        $p.left = ::core::option::Option::Some($crate::kit::badge::count::until(&$p.until.take().unwrap_or_default(), __now, &format::date(__now, format::Style::Short, __zone), &format::time(__now, format::Style::Medium, __zone)));
        $crate::__badge!(@ring $p $a [$($o)*])
    }};
    (@wake $p:ident $a:tt [expires $($o:tt)*]) => {{
        let __now = now();
        let __from = keep(__now);
        $p.left = $p.expires.take().map(|__all| (__all.get() - (__now - __from.get()) / 1000.0).ceil() as i64);
        $crate::__badge!(@ring $p $a [$($o)*])
    }};
    (@ring $p:ident $a:tt $o:tt) => {{
        let __over = $p.left.is_some_and(|__left| __left <= 0);
        let __bell = $p.finish.take();
        effect(__over, move || if let (true, ::core::option::Option::Some(__bell)) = (__over, __bell) { __bell() });
        $crate::__badge!(@wake $p $a $o)
    }};
    (@wake $p:ident $a:tt [until_seen $($o:tt)*]) => {{
        let __name = $p.until_seen.take().unwrap_or_default();
        let __shown = state(false);
        effect(__name.clone(), move || {
            if storage::local::get(&__name).is_none() {
                __shown.set(true);
                timer::after(2000, move || storage::local::set(&__name, "seen"));
            }
        });
        $p.shown = ::core::option::Option::Some(__shown.get());
        $crate::__badge!(@wake $p $a [$($o)*])
    }};
    (@wake $p:ident [$($a:tt)*] [remember $($o:tt)*]) => {{
        let __name = $p.remember.take().unwrap_or_default();
        let __shown = state(false);
        let __key = __name.clone();
        effect(__name.clone(), move || if storage::local::get(&__key).is_none() { __shown.set(true) });
        $p.shown = ::core::option::Option::Some(__shown.get());
        $crate::__badge!(@wake $p [$($a)* onclose: move || { storage::local::set(&__name, "closed"); __shown.set(false) },] [$($o)*])
    }};
    (@wake $p:ident $a:tt [$light:tt $($o:tt)*]) => { $crate::__badge!(@wake $p $a [$($o)*]) };
    (@text $p:ident) => {{
        let __said: ::std::string::String = $p.kids.iter().filter_map(|__kid| if let Node::Text(__text) = __kid { ::core::option::Option::Some(__text.as_str()) } else { ::core::option::Option::None }).collect();
        if __said.is_empty() { $p.plain() } else { __said }
    }};
    (@own []) => { (::std::vec::Vec::<::otttter::Attr>::new(), ::std::vec::Vec::<(&'static str, ::otttter::EventHandler)>::new()) };
    (@own $a:tt) => { $crate::__pk_split!($a, ["close"]) };
    (@draw $p:ident $a:tt) => {{
        let (mut __own, __heard) = $crate::__badge!(@own $a);
        let __name = (!__heard.is_empty()).then(|| {
            $p.look.words.push("told");
            $crate::__badge!(@text $p)
        });
        if let (::core::option::Option::Some(__name), ::core::option::Option::None) = (&__name, &$p.close_text) {
            $p.close_text = ::core::option::Option::Some(::std::format!("Remove {__name}"));
        }
        let __node: Node = $crate::kit::badge::build(
            $p.draw(),
            &mut |__tag, __attrs, __kids, __main| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                if __attrs.iter().any(|__attr| __attr.name == "data-gone") {
                    let __calls: ::std::vec::Vec<::otttter::EventHandler> = __heard.iter().map(|(_, __call)| __call.clone()).collect();
                    __attrs.push(::otttter::Attr { name: "animationend", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| __calls.iter().for_each(|__call| __call.call(__event.clone())))) });
                }
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        );
        match __name {
            ::core::option::Option::Some(__name) => ::otttter::keyed(__name, __node),
            ::core::option::Option::None => __node,
        }
    }};
}

#[macro_export]
macro_rules! badges {
    (@view $p:ident [$($a:tt)*] $b:tt $o:tt) => {{
        let __name = $p.label.take();
        let (mut __look, __all, __class) = $p.rows();
        let __all: ::std::vec::Vec<Node> = __all.into_iter().map(|mut __p| $crate::__badge!(@draw __p [])).collect();
        span![class: __class, id: __look.id.take(), role: __name.is_some().then_some("group"), aria-label: __name, $($a)* __all]
    }};
    ([$($item:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start badges Badges; items: [$($item),*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start badges Badges; $($t)*) };
}
