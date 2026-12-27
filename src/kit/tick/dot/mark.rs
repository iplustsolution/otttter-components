use super::{glyph, paint, quiet, Dot, Glyph, Part, KEEP, SHAPES};
use crate::kit::display::calm;
use crate::kit::tick::{part, Kid};
use crate::kit::{cx, FOCUS_RING, MUTED};
use crate::Radius;

const DISCS: [&str; 5] = ["size-1.5", "size-2", "size-2.5", "size-3", "size-3.5"];
const COUNTS: [&str; 5] = [
    "h-3.5 min-w-3.5 px-1 text-[0.55rem]",
    "h-4 min-w-4 px-1 text-[0.625rem]",
    "h-5 min-w-5 px-1.5 text-[0.6875rem]",
    "h-6 min-w-6 px-1.5 text-xs",
    "h-7 min-w-7 px-2 text-sm",
];
const WHITE: &str = "ring-2 ring-white dark:ring-stone-900";
const DIGITS: [&str; 10] = ["translate-y-0", "-translate-y-[1em]", "-translate-y-[2em]", "-translate-y-[3em]", "-translate-y-[4em]", "-translate-y-[5em]", "-translate-y-[6em]", "-translate-y-[7em]", "-translate-y-[8em]", "-translate-y-[9em]"];
const PATCHES: [&str; 5] = ["h-3.5 text-[0.55rem]", "h-4 text-[0.625rem]", "h-5 text-[0.6875rem]", "h-6 text-xs", "h-7 text-sm"];
const PATCH: [&str; 5] = ["[--dt-h:0.875rem] [--dt-f:0.55rem]", "[--dt-h:1rem] [--dt-f:0.625rem]", "[--dt-h:1.25rem] [--dt-f:0.6875rem]", "[--dt-h:1.5rem] [--dt-f:0.75rem]", "[--dt-h:1.75rem] [--dt-f:0.875rem]"];
const SIGNS: [&str; 8] = ["[--dt-n:1]", "[--dt-n:2]", "[--dt-n:3]", "[--dt-n:4]", "[--dt-n:5]", "[--dt-n:6]", "[--dt-n:7]", "[--dt-n:8]"];
const ROOM: &str = "inline-flex shrink-0 -m-2 p-2 pointer-events-none *:pointer-events-auto";
const HOLE: &str = "[mask-image:radial-gradient(circle_at_var(--dt-x)_var(--dt-y),transparent_var(--dt-r),#000_calc(var(--dt-r)+0.6px))]";
const HOLES: [&str; 5] = ["[--dt-r:5px]", "[--dt-r:6px]", "[--dt-r:7px]", "[--dt-r:8.5px]", "[--dt-r:9.5px]"];
const WIDE: [&str; 5] = ["[--dt-r:6px]", "[--dt-r:7px]", "[--dt-r:8.5px]", "[--dt-r:9.5px]", "[--dt-r:11px]"];
const TIP: &str = "pointer-events-none absolute bottom-full left-1/2 z-50 mb-2 w-max max-w-56 -translate-x-1/2 translate-y-1 scale-95 whitespace-normal rounded-lg bg-stone-900 px-2.5 py-1.5 text-center text-xs font-medium leading-snug text-white opacity-0 shadow-lg ring-1 ring-white/10 transition duration-150 motion-reduce:transition-none group-hover/dt:translate-y-0 group-hover/dt:scale-100 group-hover/dt:opacity-100 group-focus-visible/dt:translate-y-0 group-focus-visible/dt:scale-100 group-focus-visible/dt:opacity-100";

#[derive(Clone, Copy, PartialEq)]
enum Corner {
    Top(bool),
    Bottom(bool),
}

impl<N> Dot<N> {
    fn corner(&self) -> Option<Corner> {
        [("bottom_left", Corner::Bottom(false)), ("bottom_right", Corner::Bottom(true)), ("top_left", Corner::Top(false)), ("top_right", Corner::Top(true)), ("corner", Corner::Top(true))]
            .into_iter()
            .find_map(|(word, corner)| self.has(word).then_some(corner))
    }

    fn place(&self, child: bool) -> &'static str {
        if child {
            return match (self.corner().unwrap_or(Corner::Top(true)), self.square()) {
                (Corner::Top(true), false) => "pointer-events-none absolute left-[85.4%] top-[14.6%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Top(false), false) => "pointer-events-none absolute left-[14.6%] top-[14.6%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Bottom(true), false) => "pointer-events-none absolute left-[85.4%] top-[85.4%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Bottom(false), false) => "pointer-events-none absolute left-[14.6%] top-[85.4%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Top(true), true) => "pointer-events-none absolute left-[94%] top-[6%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Top(false), true) => "pointer-events-none absolute left-[6%] top-[6%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Bottom(true), true) => "pointer-events-none absolute left-[94%] top-[94%] z-10 -translate-x-1/2 -translate-y-1/2",
                (Corner::Bottom(false), true) => "pointer-events-none absolute left-[6%] top-[94%] z-10 -translate-x-1/2 -translate-y-1/2",
            };
        }
        match self.corner() {
            Some(Corner::Top(true)) => "pointer-events-none absolute -top-1 -right-1 z-10",
            Some(Corner::Top(false)) => "pointer-events-none absolute -top-1 -left-1 z-10",
            Some(Corner::Bottom(true)) => "pointer-events-none absolute -bottom-1 -right-1 z-10",
            Some(Corner::Bottom(false)) => "pointer-events-none absolute -bottom-1 -left-1 z-10",
            None => "",
        }
    }

    fn square(&self) -> bool {
        self.look.radius.map_or(self.count.is_some(), |radius| radius != Radius::Full)
    }

    pub(super) fn cut(&self) -> Option<String> {
        let signs = self.count_text()?.chars().count();
        let sign = SIGNS.get(signs.checked_sub(1)?).filter(|_| !self.has("ring") && !self.has("bar"))?;
        Some(cx(&["ot-dt-cut", self.look.pick(PATCH), sign]))
    }

    fn hole(&self) -> String {
        let at = match (self.corner().unwrap_or(Corner::Top(true)), self.square()) {
            (Corner::Top(true), false) => "[--dt-x:calc(85.4%-5.66px)] [--dt-y:calc(14.6%+5.66px)]",
            (Corner::Top(false), false) => "[--dt-x:calc(14.6%+5.66px)] [--dt-y:calc(14.6%+5.66px)]",
            (Corner::Bottom(true), false) => "[--dt-x:calc(85.4%-5.66px)] [--dt-y:calc(85.4%-5.66px)]",
            (Corner::Bottom(false), false) => "[--dt-x:calc(14.6%+5.66px)] [--dt-y:calc(85.4%-5.66px)]",
            (Corner::Top(true), true) => "[--dt-x:calc(94%-7.04px)] [--dt-y:calc(6%+7.04px)]",
            (Corner::Top(false), true) => "[--dt-x:calc(6%+7.04px)] [--dt-y:calc(6%+7.04px)]",
            (Corner::Bottom(true), true) => "[--dt-x:calc(94%-7.04px)] [--dt-y:calc(94%-7.04px)]",
            (Corner::Bottom(false), true) => "[--dt-x:calc(6%+7.04px)] [--dt-y:calc(94%-7.04px)]",
        };
        if self.count.is_some() {
            return cx(&[ROOM, "ot-dt-hole", at]);
        }
        cx(&[ROOM, HOLE, self.look.pick(if self.has("shape") { WIDE } else { HOLES }), at])
    }

    fn layers(&self) -> Vec<Part<N>> {
        let tone = self.tone();
        let layer = |class: &str| part("i", cx(&[class, tone.text])).set("aria-hidden", "true");
        let mut all = Vec::new();
        if self.has("ping") {
            all.push(part("span", cx(&["absolute inset-0 -z-10 animate-ping motion-reduce:animate-none rounded-full opacity-60", tone.fill])).set("aria-hidden", "true"));
        }
        for (word, class) in [("ripple", "ot-dt-rip"), ("orbit", "ot-dt-orbit"), ("radar", "ot-dt-radar"), ("scan", "ot-dt-scan")] {
            if self.has(word) {
                all.push(layer(class));
            }
        }
        all
    }

    fn moves(&self, child: bool) -> String {
        let words = [("pulse", "animate-pulse motion-reduce:animate-none"), ("breathe", "ot-dt-breathe"), ("heartbeat", "ot-dt-heart"), ("blink", "ot-dt-blink")];
        let moves = words.into_iter().find_map(|(word, class)| self.has(word).then_some(class)).unwrap_or_default();
        let wide = ["orbit", "scan", "ripple"].into_iter().any(|word| self.has(word));
        let room = match (child || self.corner().is_some(), self.has("radar"), wide) {
            (true, ..) | (_, false, false) => "",
            (_, true, _) => "mx-1.5",
            _ => "mx-1",
        };
        cx(&[moves, if wide || self.has("radar") || self.has("ping") { "isolate" } else { "" }, room])
    }

    pub fn count_text(&self) -> Option<String> {
        self.count.map(|count| match self.max {
            Some(max) if count.get() > max.get() => format!("{max}+"),
            _ => count.to_string(),
        })
    }

    pub fn hidden_now(&self) -> bool {
        !self.has("zero") && self.count.is_some_and(|count| count.get() == 0.0)
    }

    fn rolled(&self, text: &str) -> Part<N> {
        let long = text.chars().count();
        let reels = text.chars().enumerate().map(|(at, letter)| {
            let Some(digit) = letter.to_digit(10) else {
                return part("span", "inline-block").key(format!("mark{}", long - at)).say(letter);
            };
            let strip = part("span", cx(&["block transition-transform duration-500 ease-[cubic-bezier(.3,1.25,.5,1)] motion-reduce:transition-none", DIGITS[digit as usize]]));
            let strip = strip.all((0..10).map(|one| part("span", "block h-[1em] leading-none").say(one.to_string())));
            part("span", "inline-block h-[1em] overflow-hidden").key(format!("reel{}", long - at)).add(strip)
        });
        part("span", "inline-flex leading-none").set("aria-hidden", "true").all(reels)
    }

    pub(super) fn mark(&mut self, root: bool, child: bool) -> (Part<N>, Option<String>) {
        let tone = self.tone();
        let mine = |look: &crate::Look, base: String, class: Option<&str>| {
            let made = crate::tw(&base, class);
            if root { look.finish(&made) } else { made }
        };
        let own = self.dot_class.take();
        let own = own.as_deref();
        let (place, moves) = (Some(self.place(child)).filter(|place| !place.is_empty()).unwrap_or("relative"), self.moves(child));
        let ring = if self.has("ring") || (!child && self.corner().is_some()) || (child && self.count.is_some() && self.cut().is_none()) { WHITE } else { "" };
        if let Some(text) = self.count_text() {
            let size = if child && self.cut().is_some() { cx(&["w-[var(--dt-w)]", self.look.pick(PATCHES)]) } else { self.look.pick(COUNTS).into() };
            let base = cx(&["inline-flex shrink-0 items-center justify-center rounded-full font-semibold leading-none tabular-nums forced-color-adjust-none", &size, &calm(tone.solid), &moves, place, ring]);
            let made = part("span", mine(&self.look, base, own)).set("dir", "ltr").when(self.hidden_now(), "hidden", "").all(self.layers());
            let made = if self.has("roll") { made.add(self.rolled(&text)) } else { made.say(text.clone()) };
            return (made, Some(text));
        }
        let state = self.state();
        let gauge = self.gauge();
        let known = gauge.is_some();
        let (inner, say) = match gauge {
            Some((part, say)) => (Some(part), Some(say)),
            None => (self.beat().or_else(|| self.own_icon()), state.as_ref().map(|now| now.say.clone())),
        };
        if let Some(inner) = inner {
            let say = say.or_else(|| self.has("typing").then(|| self.words().word("typing", "Typing")));
            let base = cx(&["inline-flex shrink-0 forced-color-adjust-none", if known { "" } else { &moves }, place]);
            return (part("span", mine(&self.look, base, own)).add(inner), say);
        }
        let drawn = state.filter(|now| self.has("shape") || !matches!(now.glyph, Glyph::Shape(_)) || self.build.is_some());
        if let Some(now) = drawn {
            let glow = if self.look.variant == Some(crate::Variant::Glow) { "drop-shadow-[0_0_0.3rem_currentColor]" } else { "" };
            let mut made = glyph(&now, tone, cx(&[self.look.pick(SHAPES), &moves, place, tone.text, glow]).as_str());
            made.attrs[0].1 = mine(&self.look, std::mem::take(&mut made.attrs[0].1), own);
            return (made.all(self.layers()), Some(now.say));
        }
        let base = cx(&["inline-flex shrink-0 rounded-full transition-colors duration-300 forced-color-adjust-none", self.look.pick(DISCS), &paint(self.look.variant, tone), &moves, place, ring]);
        (part("span", mine(&self.look, base, own)).all(self.layers()), say)
    }

    fn bubble(&mut self) -> Option<Part<N>> {
        self.tip.take().filter(|text| !text.is_empty()).map(|text| part("span", TIP).set("role", "tooltip").say(text))
    }

    pub(super) fn frame(&mut self, class: String, side: &'static str) -> Part<N> {
        let tone = self.tone();
        let round = if class.contains("rounded-") { "" } else { "rounded-md" };
        let press = cx(&[&class, FOCUS_RING, tone.focus, round, "cursor-pointer transition duration-150 hover:brightness-95 dark:hover:brightness-125 motion-safe:active:scale-[0.98]"]);
        let made = match self.href.take() {
            Some(href) => part("a", self.look.finish(&press)).set("href", href),
            None if self.has("button") => part("button", self.look.finish(&press)).set("type", "button"),
            None => part(side, self.look.finish(&class)),
        };
        made.put("id", self.look.id.take())
    }

    pub(super) fn label_part(&mut self, usual: Option<String>) -> Option<Part<N>> {
        let label = self.label.take().or(usual.filter(|_| self.kids.is_empty()));
        let kids = std::mem::take(&mut self.kids);
        if label.is_none() && kids.is_empty() {
            return None;
        }
        Some(part("span", crate::tw("truncate", self.label_class.as_deref())).all(label.map(Kid::Text)).all(kids.into_iter().map(Kid::Own)))
    }

    pub(super) fn row(&mut self) -> Part<N> {
        let words = self.kids.len();
        let ready = self.has("say") || self.build.is_some() || self.sync.is_some();
        let (value, since) = (self.value(), self.passed());
        let bare = words == 0 && self.label.is_none() && self.text.is_none() && value.is_none() && since.is_none() && !ready;
        if bare && self.tip.is_none() && self.href.is_none() && !self.has("button") {
            let (made, say) = self.mark(true, false);
            let counted = self.count.is_some();
            let made = made.put("id", self.look.id.take());
            return match say {
                Some(say) => made.set("role", if counted { "status" } else { "img" }).set("aria-label", say),
                None => made,
            };
        }
        let tip = self.bubble();
        let (made, say) = self.mark(false, false);
        let mark = made.set("aria-hidden", "true");
        let given = self.label.clone();
        let usual = say.clone().filter(|_| ready || since.is_some()).filter(|_| self.count.is_none());
        let alone = given.is_none() && words == 0;
        let silent = value.is_some() && alone && usual.is_none();
        let hidden = say.filter(|say| !(alone && usual.is_some()) && given.as_ref() != Some(say) && !self.hidden_now());
        let label = self.label_part(usual);
        let text = self.text.take().map(|text| part("span", crate::tw(&cx(&["truncate font-normal", MUTED, self.look.pick(["text-[0.6875rem]", "text-[0.6875rem]", "text-xs", "text-sm", "text-sm"])]), self.text_class.as_deref())).say(text));
        let value = value.map(|value| part("span", cx(&[KEEP, if silent { "whitespace-nowrap tabular-nums" } else { "whitespace-nowrap font-normal tabular-nums text-stone-500 dark:text-stone-400" }])).when(self.has("percent"), "aria-hidden", "true").say(value));
        let since = since.map(|since| part("span", cx(&[KEEP, "whitespace-nowrap font-normal tabular-nums text-stone-500 dark:text-stone-400"])).say(since));
        let class = cx(&[
            "inline-flex min-w-0 items-center gap-2 font-medium text-stone-700 dark:text-stone-300",
            self.look.pick(["text-xs", "text-xs", "text-sm", "text-sm", "text-base"]),
            if self.has("reverse") { "flex-row-reverse" } else { "" },
            if tip.is_some() { "group/dt relative rounded-md" } else { "" },
        ]);
        let still = self.href.is_none() && !self.has("button");
        let class = if tip.is_some() && still { cx(&[&class, FOCUS_RING, self.tone().focus]) } else { class };
        let mut root = self.frame(class, "span");
        if tip.is_some() && still {
            root = root.set("tabindex", "0");
        }
        root = root.add(mark);
        root = match (text, label) {
            (Some(text), label) => root.add(part("span", "grid min-w-0 leading-tight").all(label.map(|label| part("span", "flex min-w-0 items-baseline gap-2").add(label).all(value).all(since))).add(text)),
            (None, label) => root.all(label).all(value).all(since),
        };
        root.all(hidden.map(quiet)).all(tip)
    }

    pub(super) fn placed(&mut self, child: N) -> Part<N> {
        let tip = self.bubble();
        let patch = self.cut();
        let cut = if self.count.is_some() { patch.is_some() && !self.hidden_now() } else { !self.has("ring") && self.gauge().is_none() };
        let edge = self.has("bar");
        let hole = self.hole();
        let label = self.label.take();
        let mark = if edge {
            self.edge(false)
        } else {
            let (made, say) = self.mark(false, true);
            let hidden = self.hidden_now();
            let role = if self.count.is_some() { "status" } else { "img" };
            match label.or(say).filter(|_| !hidden) {
                Some(say) => made.set("role", role).set("aria-label", say),
                None => made,
            }
        };
        let class = if edge { "relative block overflow-hidden" } else { "group/dt relative inline-flex max-w-full shrink-0 align-middle" };
        let root = part(if edge { "div" } else { "span" }, self.look.finish(&cx(&[class, patch.as_deref().unwrap_or_default()]))).put("id", self.look.id.take());
        let child = if cut && !edge { part("span", hole).add(Kid::Own(child)) } else { part(if edge { "div" } else { "span" }, if edge { "contents" } else { "inline-flex max-w-full" }).add(Kid::Own(child)) };
        root.add(child).add(mark).all(tip)
    }

    pub(super) fn edge(&mut self, root: bool) -> Part<N> {
        let tone = self.tone();
        let say = self.label.take().or_else(|| self.state().map(|now| now.say));
        let class = cx(&["pointer-events-none absolute inset-y-1.5 left-0 rounded-r-full rtl:left-auto rtl:right-0 rtl:rounded-r-none rtl:rounded-l-full forced-color-adjust-none", self.look.pick(["w-0.5", "w-[3px]", "w-1", "w-1.5", "w-2"]), tone.fill, &self.moves(true)]);
        let class = crate::tw(&class, self.dot_class.as_deref());
        let made = part("span", if root { self.look.finish(&class) } else { class });
        let made = if root { made.put("id", self.look.id.take()) } else { made };
        match say {
            Some(say) => made.set("role", "img").set("aria-label", say),
            None => made.set("aria-hidden", "true"),
        }
    }
}
