pub mod art;
pub mod draw;
pub mod item;
pub mod live;
pub mod sign;
pub mod words;

use super::Part;
use crate::kit::feedback::{urgent, CLOSE};
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::sect::{Bell, Run};
use crate::kit::cx;
use crate::{Color, Num, Radius, Strs, Variant, Visual};
use item::{AlertItems, Lasting};
use live::Kit;
use sign::Sign;
use words::Kind;

pub const SKINS: [&str; 8] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"];
pub const LAYOUTS: [&str; 11] = ["line", "stacked", "center", "split", "card", "side", "top", "edge", "inline", "float", "corner"];
const KIND_WORDS: [&str; 5] = ["tip", "important", "caution", "discovery", "ai"];
const MARKS: [&str; 7] = ["tile", "ring", "pulse", "drawn", "duotone", "line", "none"];

props! {
    Alert [
        "close", "plain",
        "tip", "important", "caution", "discovery", "ai",
        "line", "compact", "stacked", "center", "split", "card", "side", "top", "edge", "inline", "float", "corner",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal",
        "loading", "copy", "quiet", "still", "beam", "shake", "offline", "choice", "given", "list", "noclose",
    ] {
        title: String,
        text: String,
        icon: Visual,
        action: N,
        title_class: String,
        text_class: String,
        icon_class: String,
        close_class: String,
        kind: String,
        state: String,
        tint: String,
        mark: String,
        level: Num,
        lang: String,
        label: String,
        lead: N,
        tail: N,
        footer: N,
        avatar: String,
        by: String,
        image: String,
        alt: String,
        art: String,
        source: String,
        badge: String,
        count: Num,
        stamp: String,
        ago: Num,
        code: String,
        points: Strs,
        steps: Strs,
        step: Num,
        facts: Texts,
        quote: String,
        was: String,
        now: String,
        progress: Num,
        progress_text: String,
        people: Strs,
        people_text: String,
        details: String,
        details_text: String,
        cta: String,
        href: String,
        onaction: Run,
        cta2: String,
        href2: String,
        onsecond: Run,
        more: String,
        link: String,
        busy: bool,
        nudge: Num,
        onclose: Run,
        focus_next: String,
        time: Lasting,
        burn: String,
        until: String,
        after: String,
        onend: Run,
        retry_in: Lasting,
        tries: Num,
        onretry: Run,
        confirm: String,
        confirm_text: String,
        undo: Lasting,
        undo_text: String,
        onundo: Run,
        snooze: Lasting,
        snooze_text: String,
        remember: String,
        items: AlertItems,
        onpick: Bell<String>,
        ondrop: Bell<String>,
        close_text: String,
        body_class: String,
        badge_class: String,
        media_class: String,
        actions_class: String,
        main_class: String,
        second_class: String,
        link_class: String,
        details_class: String,
        footer_class: String,
        left: i64,
    }
}

const SIZES: [&str; 5] = [
    "gap-2 px-3 py-2 text-xs leading-5",
    "gap-2.5 px-3.5 py-2.5 text-[13px] leading-5",
    "gap-3 px-4 py-3.5 text-sm leading-6",
    "gap-3.5 px-5 py-[1.125rem] text-base leading-6",
    "gap-4 px-6 py-[1.375rem] text-lg leading-7",
];
const TIGHT: [&str; 5] = [
    "gap-1.5 px-2 py-1 text-[11px] leading-4",
    "gap-2 px-2.5 py-1.5 text-xs leading-5",
    "gap-2.5 px-3 py-2 text-[13px] leading-5",
    "gap-3 px-3.5 py-2.5 text-sm leading-6",
    "gap-3 px-4 py-3 text-base leading-6",
];
const WIDE: [&str; 5] = [
    "gap-3 p-4 text-xs leading-5",
    "gap-3 p-4 text-[13px] leading-5",
    "gap-3 p-5 text-sm leading-6",
    "gap-4 p-6 text-base leading-6",
    "gap-4 p-7 text-lg leading-7",
];
const FLUSH: [&str; 5] = ["text-xs leading-5", "text-[13px] leading-5", "text-sm leading-6", "text-base leading-6", "text-lg leading-7"];
const NAKED: [&str; 5] = ["text-[.8em] leading-[inherit]", "text-[.9em] leading-[inherit]", "text-[1em] leading-[inherit]", "text-[1.1em] leading-[inherit]", "text-[1.25em] leading-[inherit]"];
const PADS: [&str; 5] = ["[--al-pad:1rem]", "[--al-pad:1rem]", "[--al-pad:1.25rem]", "[--al-pad:1.5rem]", "[--al-pad:1.75rem]"];
const SIDES: [&str; 5] = ["[--al-pad:.6rem]", "[--al-pad:.75rem]", "[--al-pad:1rem]", "[--al-pad:1.25rem]", "[--al-pad:1.5rem]"];
const SIGN_SIZES: [&str; 5] = ["mt-0.5 size-4", "mt-px size-[18px]", "mt-0.5 size-5", "mt-px size-[22px]", "mt-px size-[26px]"];
const TIGHT_SIGNS: [&str; 5] = ["mt-px size-3.5", "mt-0.5 size-4", "mt-px size-[18px]", "mt-0.5 size-5", "mt-0.5 size-5"];
const ICON_SIZES: [&str; 5] = ["mt-0.5 [&_svg]:size-4", "mt-px [&_svg]:size-[18px]", "mt-0.5 [&_svg]:size-5", "mt-px [&_svg]:size-[22px]", "mt-px [&_svg]:size-[26px]"];
const CORNERS: [(&str, &str); 5] = [
    ("rounded-[10px]", "[--al-r:10px]"),
    ("rounded-[12px]", "[--al-r:12px]"),
    ("rounded-[14px]", "[--al-r:14px]"),
    ("rounded-[16px]", "[--al-r:16px]"),
    ("rounded-[18px]", "[--al-r:18px]"),
];
const RADII: [&str; 6] = ["[--al-r:0px]", "[--al-r:.375rem]", "[--al-r:.5rem]", "[--al-r:.75rem]", "[--al-r:1rem]", "[--al-r:1.75rem]"];

const SHADES: [(&str, &str); 23] = [
    ("ink", "[--al-h:#57534e] [--al-y:5%]"),
    ("slate", "[--al-h:#475569] [--al-y:7%]"),
    ("gray", "[--al-h:#4b5563] [--al-y:5%]"),
    ("zinc", "[--al-h:#52525b] [--al-y:5%]"),
    ("neutral", "[--al-h:#525252] [--al-y:5%]"),
    ("stone", "[--al-h:#57534e] [--al-y:5%]"),
    ("red", "[--al-h:#dc2626]"),
    ("orange", "[--al-h:#ea580c]"),
    ("amber", "[--al-h:#d97706]"),
    ("yellow", "[--al-h:#ca8a04]"),
    ("lime", "[--al-h:#65a30d]"),
    ("green", "[--al-h:#16a34a]"),
    ("emerald", "[--al-h:#059669]"),
    ("teal", "[--al-h:#0d9488]"),
    ("cyan", "[--al-h:#0891b2]"),
    ("sky", "[--al-h:#0284c7]"),
    ("blue", "[--al-h:#2563eb]"),
    ("indigo", "[--al-h:#4f46e5]"),
    ("violet", "[--al-h:#7c3aed]"),
    ("purple", "[--al-h:#9333ea]"),
    ("fuchsia", "[--al-h:#c026d3]"),
    ("pink", "[--al-h:#db2777]"),
    ("rose", "[--al-h:#e11d48]"),
];
pub const OWN_SHADE: &str = "[--al-h:var(--al-lh)] dark:[--al-h:var(--al-dh)]";

const DEEPS: [(&str, &str); 23] = [
    ("ink", "[--al-f:#44403c]"),
    ("slate", "[--al-f:#334155]"),
    ("gray", "[--al-f:#374151]"),
    ("zinc", "[--al-f:#3f3f46]"),
    ("neutral", "[--al-f:#404040]"),
    ("stone", "[--al-f:#44403c]"),
    ("red", "[--al-f:#c01c1c]"),
    ("orange", "[--al-f:#bd3e0a]"),
    ("amber", "[--al-f:#f9b528] [--al-ft:#1c1917]"),
    ("yellow", "[--al-f:#f5cb1f] [--al-ft:#1c1917]"),
    ("lime", "[--al-f:#a8dc3a] [--al-ft:#1c1917]"),
    ("green", "[--al-f:#147a3b]"),
    ("emerald", "[--al-f:#047857]"),
    ("teal", "[--al-f:#0f766e]"),
    ("cyan", "[--al-f:#0e7490]"),
    ("sky", "[--al-f:#0369a1]"),
    ("blue", "[--al-f:#1d4ed8]"),
    ("indigo", "[--al-f:#4338ca]"),
    ("violet", "[--al-f:#6d28d9]"),
    ("purple", "[--al-f:#7e22ce]"),
    ("fuchsia", "[--al-f:#a21caf]"),
    ("pink", "[--al-f:#be185d]"),
    ("rose", "[--al-f:#be123c]"),
];
pub const OWN_DEEP: &str = "[--al-f:color-mix(in_oklab,var(--al-h)_68%,#0c0a09)]";

const INK: &str = "[--al-m:#1c1917] [--al-d:#57534e] [--al-p:#fff] [--al-k:90%] dark:[--al-m:#fafaf9] dark:[--al-d:#a8a29e] dark:[--al-p:#1c1917] dark:[--al-k:80%]";
const INK_MORE: &str = "[--al-q:68%] dark:[--al-q:58%] dark:[--al-shine:.14]";
pub const DEEP: &str = "[--al-m:#fff] [--al-d:rgb(255_255_255/.92)] [--al-p:var(--al-f)] [--al-z:#1e1b4b] [--al-k:0%] [--al-q:0%]";
pub const BRIGHT: &str = "[--al-m:#1c1917] [--al-d:rgb(28_25_23/.84)] [--al-p:var(--al-f)] [--al-z:#fdba74] [--al-k:0%] [--al-q:0%]";
pub const NIGHT: &str = "[--al-m:#fafaf9] [--al-d:#b8b2ac] [--al-p:#0c0a09] [--al-k:80%] [--al-q:58%] [--al-shine:.14]";
pub const DAY: &str = "[--al-m:#1c1917] [--al-d:#57534e] [--al-p:#fbf6e8] [--al-k:88%] [--al-q:66%]";
pub const STEEL: &str = "[--al-m1:#e4e6e9] [--al-m2:#c9ccd1] [--al-m3:#d9dce0] [--al-m4:rgb(255_255_255/.7)] [--al-m:#1c1917] [--al-d:#44403c] [--al-p:#e4e6e9] [--al-k:70%] [--al-q:46%] dark:[--al-m1:#3f4247] dark:[--al-m2:#2b2d31] dark:[--al-m3:#35383c] dark:[--al-m4:rgb(0_0_0/.6)] dark:[--al-m:#fafaf9] dark:[--al-d:#c7c9cc] dark:[--al-p:#2b2d31] dark:[--al-k:56%] dark:[--al-q:38%]";

const FILL: &str = "bg-[var(--al-p)]";
const DUSK: &str = "bg-[image:linear-gradient(transparent,rgb(0_0_0/.09))]";
const WASH: &str = "bg-[image:radial-gradient(28rem_9rem_at_var(--al-at,0)_0,color-mix(in_oklab,var(--al-h)_var(--al-y,11%),transparent),transparent)] rtl:[--al-at:100%]";
const LIFT: &str = "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-h)_22%,color-mix(in_oklab,var(--al-m)_7%,transparent)),inset_0_1px_0_rgb(255_255_255/.07),0_1px_2px_rgb(28_25_23/.05),0_8px_20px_-12px_rgb(28_25_23/.16)]";
const LIFT_BARE: &str = "shadow-[0_1px_2px_rgb(28_25_23/.05),0_8px_20px_-12px_rgb(28_25_23/.16)]";

const SHUT: &str = "[&[hidden]]:h-0 [&[hidden]]:my-[calc(var(--al-gap,0px)*-.5)] [&[hidden]]:py-0 [&[hidden]]:overflow-hidden [&[hidden]]:opacity-0";
const SHUT_TICK: &str = "has-[>label>[data-close]:checked]:hidden has-[>label>[data-close]:checked]:h-0 has-[>label>[data-close]:checked]:my-[calc(var(--al-gap,0px)*-.5)] has-[>label>[data-close]:checked]:py-0 has-[>label>[data-close]:checked]:overflow-hidden has-[>label>[data-close]:checked]:opacity-0";

const GROWS: &str = "transition-[overflow,opacity,translate,height,padding,margin,display,box-shadow,--al-h] transition-discrete [transition-delay:.3s,0s,0s,0s,0s,0s,0s,0s,0s] [&[hidden]]:[transition-delay:0s] has-[[data-close]:checked]:[transition-delay:0s] [transition-duration:0s,.3s,.3s,.3s,.3s,.3s,.3s,.3s,.3s] ease-out [interpolate-size:allow-keywords] [body:has([data-o])_&]:motion-safe:starting:h-0 [body:has([data-o])_&]:motion-safe:starting:my-[calc(var(--al-gap,0px)*-.5)] [body:has([data-o])_&]:motion-safe:starting:py-0 [body:has([data-o])_&]:motion-safe:starting:overflow-clip motion-safe:starting:translate-y-1.5 starting:opacity-0 motion-reduce:transition-none";

const SIGN_INK: &str = "text-[color:color-mix(in_oklab,var(--al-h)_var(--al-k),var(--al-m))]";
const TITLE: &str = "m-0 font-semibold tracking-[-0.008em] text-[color:var(--al-m)]";
const TEXT: &str = "m-0 text-[color:var(--al-d)]";

pub fn shade(name: &str) -> &'static str {
    SHADES.iter().find(|(known, _)| *known == name).map_or(SHADES[0].1, |(_, class)| class)
}

pub fn deep(name: &str) -> &'static str {
    DEEPS.iter().find(|(known, _)| *known == name).map_or(DEEPS[0].1, |(_, class)| class)
}

pub fn bright(color: Color) -> bool {
    matches!(hue(color), "amber" | "yellow" | "lime")
}

struct Paint {
    ink: &'static str,
    fill: &'static str,
    wash: &'static str,
    line: &'static str,
    bare: &'static str,
}

const CARD: Paint = Paint { ink: INK, fill: FILL, wash: WASH, line: LIFT, bare: LIFT_BARE };

fn paint(variant: Option<Variant>) -> Paint {
    match variant {
        Some(Variant::Soft) => Paint {
            fill: "bg-[color:color-mix(in_oklab,var(--al-h)_9%,var(--al-p))]",
            wash: "",
            line: "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-h)_20%,transparent)]",
            bare: "",
            ..CARD
        },
        Some(Variant::Outline | Variant::Ghost | Variant::Link) => Paint {
            wash: "",
            line: "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-h)_52%,transparent)]",
            bare: "",
            ..CARD
        },
        Some(Variant::Dashed) => Paint {
            fill: "bg-[color:color-mix(in_oklab,var(--al-h)_4%,transparent)]",
            wash: "",
            line: "border border-dashed border-[color:color-mix(in_oklab,var(--al-h)_55%,transparent)]",
            bare: "",
            ..CARD
        },
        Some(Variant::Solid | Variant::Raised | Variant::Shadow) => Paint {
            ink: DEEP,
            fill: FILL,
            wash: DUSK,
            line: "shadow-[inset_0_1px_0_rgb(255_255_255/.22),inset_0_0_0_1px_rgb(0_0_0/.08),0_1px_2px_rgb(28_25_23/.12),0_12px_24px_-14px_var(--al-h)]",
            bare: "shadow-[0_16px_30px_-18px_var(--al-h)]",
        },
        Some(Variant::Glow) => Paint {
            ink: DEEP,
            fill: FILL,
            wash: DUSK,
            line: "shadow-[inset_0_1px_0_rgb(255_255_255/.22),0_0_36px_-4px_var(--al-h)]",
            bare: "shadow-[0_0_36px_-4px_var(--al-h)]",
        },
        Some(Variant::Gradient) => Paint {
            ink: DEEP,
            fill: FILL,
            wash: "bg-[image:linear-gradient(110deg,var(--al-p),color-mix(in_oklab,var(--al-h)_52%,var(--al-z)))]",
            line: "shadow-[inset_0_1px_0_rgb(255_255_255/.22),inset_0_0_0_1px_rgb(0_0_0/.08),0_1px_2px_rgb(28_25_23/.12),0_12px_24px_-14px_var(--al-h)]",
            bare: "shadow-[0_16px_30px_-18px_var(--al-h)]",
        },
        Some(Variant::Glass) => Paint {
            fill: "bg-[color:color-mix(in_oklab,var(--al-p)_64%,transparent)] backdrop-blur-xl backdrop-saturate-150",
            wash: "",
            line: "shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--al-m)_12%,transparent),inset_0_1px_0_rgb(255_255_255/.24),0_18px_36px_-22px_rgb(12_10_9/.6)]",
            bare: "shadow-[0_18px_36px_-22px_rgb(12_10_9/.6)]",
            ..CARD
        },
        _ => CARD,
    }
}

pub fn worn(class: Option<&str>, start: &str) -> bool {
    class.unwrap_or("").split_whitespace().any(|class| class.trim_start_matches('!').strip_prefix(start).is_some_and(|rest| rest.is_empty() || rest.starts_with('-')))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tone {
    pub color: Color,
    pub sign: Sign,
    pub loading: bool,
}

pub fn told(state: &str) -> &'static str {
    match state.trim().to_lowercase().as_str() {
        "loading" | "busy" | "pending" | "working" | "sending" | "saving" => "loading",
        other => Kind::of(other).map_or("", |kind| kind.name),
    }
}

impl<N> Alert<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn own_kind(&self) -> Option<Kind> {
        KIND_WORDS.into_iter().find(|word| self.has(word)).or(self.kind.as_deref()).and_then(Kind::of)
    }

    pub fn tone(&self) -> Tone {
        let state = self.state.as_deref().map(told).unwrap_or("");
        let loading = state == "loading" || self.has("loading");
        let kind = self.own_kind();
        let now = if loading { None } else { Kind::of(state).filter(|_| !state.is_empty()) };
        let color = now.map(|kind| kind.color).or(self.look.color).or(kind.map(|kind| kind.color)).unwrap_or(Color::Default);
        let sign = now.or(kind).map_or_else(|| Sign::of(color), |kind| kind.sign);
        Tone { color, sign, loading }
    }

    pub fn role(&self) -> Option<&'static str> {
        let tone = self.tone();
        if self.has("quiet") {
            self.label.as_ref().map(|_| "group")
        } else if self.items.is_some() {
            Some("group")
        } else if urgent(tone.color) && !tone.loading {
            Some("alert")
        } else {
            Some("status")
        }
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn layout(&self) -> Option<&'static str> {
        LAYOUTS.into_iter().find(|layout| self.has(layout))
    }

    fn mark_name(&self) -> &'static str {
        let asked = self.mark.as_deref().map(str::trim);
        MARKS.into_iter().find(|mark| Some(*mark) == asked).unwrap_or("sign")
    }

    pub fn styled(&self) -> bool {
        let words = self.look.words.iter().any(|word| !matches!(*word, "close" | "plain" | "still" | "quiet" | "noclose"));
        let head = self.kind.is_some() || self.state.is_some() || self.tint.is_some() || self.mark.is_some() || self.level.is_some();
        let slots = self.lead.is_some() || self.tail.is_some() || self.footer.is_some() || self.avatar.is_some() || self.by.is_some() || self.image.is_some() || self.art.is_some();
        let notes = self.source.is_some() || self.badge.is_some() || self.count.is_some() || self.stamp.is_some() || self.code.is_some() || self.quote.is_some() || self.was.is_some() || self.now.is_some();
        let lists = self.points.is_some() || self.steps.is_some() || self.facts.is_some() || self.progress.is_some() || self.people.is_some() || self.details.is_some() || self.items.is_some();
        let deeds = self.cta.is_some() || self.cta2.is_some() || self.more.is_some() || self.link.is_some() || self.nudge.is_some() || self.confirm.is_some() || self.snooze.is_some();
        let times = self.time.is_some() || self.until.is_some() || self.retry_in.is_some() || self.undo.is_some() || self.remember.is_some() || self.onretry.is_some();
        words || head || slots || notes || lists || deeds || times
    }

    fn sizes(&self) -> [&'static str; 5] {
        match self.layout() {
            Some("inline") => NAKED,
            Some("line") => TIGHT,
            Some("stacked" | "center" | "card") => WIDE,
            Some("split" | "side") => FLUSH,
            _ if self.has("compact") => TIGHT,
            _ => SIZES,
        }
    }

    fn shaded(&self) -> &'static str {
        if self.tint.is_some() {
            OWN_SHADE
        } else {
            shade(hue(self.tone().color))
        }
    }

    fn deepened(&self) -> &'static str {
        if self.tint.is_some() {
            OWN_DEEP
        } else {
            deep(hue(self.tone().color))
        }
    }

    pub fn root_class(&self, styled: bool, ticks: bool, hides: bool, layers: usize) -> String {
        let look = &self.look;
        let (layout, skin) = (self.layout(), self.skin());
        let paint = paint(look.variant);
        let theirs = look.class.as_deref();
        let bare = layout == Some("inline");
        let ink = match skin {
            Some("neon" | "terminal") => NIGHT,
            Some("paper") => DAY,
            Some("metal") => STEEL,
            _ if paint.ink == DEEP && self.tint.is_none() && bright(self.tone().color) => BRIGHT,
            _ => paint.ink,
        };
        let surface = if bare || skin.is_some() {
            String::new()
        } else {
            let framed = worn(theirs, "border") || worn(theirs, "ring");
            cx(&[paint.fill, if worn(theirs, "bg") { "" } else { paint.wash }, if framed { paint.bare } else { paint.line }])
        };
        let (corner, radius) = match look.radius {
            Some(radius) => (radius.class(), radius.pick(RADII)),
            None => look.pick(CORNERS),
        };
        let corner = match (layout, look.radius) {
            (Some("edge"), None) => "rounded-none",
            (_, Some(Radius::Full)) => "rounded-[1.75rem]",
            _ if bare => "",
            _ => corner,
        };
        let pads = match layout {
            Some("card" | "split") => PADS,
            _ => SIDES,
        };
        look.finish(&cx(&[
            if styled { "ot-al" } else { "" },
            "relative",
            if bare { "inline-flex max-w-full" } else { "flex w-full" },
            if skin == Some("aurora") || self.mark_name() == "pulse" { "isolate" } else { "" },
            if bare { "min-w-0 items-baseline text-[color:var(--al-m)]" } else { "min-w-0 items-start text-[color:var(--al-m)]" },
            look.pick(self.sizes()),
            corner,
            self.shaded(),
            if styled || ink == DEEP || ink == BRIGHT { self.deepened() } else { "" },
            ink,
            if styled && ink == INK { INK_MORE } else { "" },
            if styled { radius } else { "" },
            if styled { look.pick(pads) } else { "" },
            &surface,
            ["", "mb-1.5", "mb-3"][layers.min(2)],
            match self.has("still") {
                true => "",
                false => GROWS,
            },
            if ticks && !styled { SHUT_TICK } else { "" },
            if hides { SHUT } else { "" },
        ]))
    }

    fn sign_size(&self) -> &'static str {
        match self.layout() {
            Some("inline") => "size-[1.1em]",
            Some("line") => self.look.pick(TIGHT_SIGNS),
            _ if self.has("compact") => self.look.pick(TIGHT_SIGNS),
            _ => self.look.pick(SIGN_SIZES),
        }
    }

    fn sign_classes(&self, own: bool) -> String {
        let shape = if own { cx(&["inline-flex shrink-0", self.look.pick(ICON_SIZES)]) } else { cx(&["block shrink-0", self.sign_size()]) };
        let ink = if self.layout() == Some("side") { "text-current" } else { SIGN_INK };
        crate::tw(&cx(&[&shape, ink]), self.icon_class.as_deref())
    }

    pub fn title_classes(&self) -> String {
        crate::tw(TITLE, self.title_class.as_deref())
    }

    pub fn text_classes(&self, titled: bool) -> String {
        crate::tw(&cx(&[TEXT, if titled { "leading-[1.5]" } else { "" }]), self.text_class.as_deref())
    }

    pub fn close_classes(&self) -> String {
        crate::tw(CLOSE, self.close_class.as_deref())
    }

    pub fn kit(&mut self) -> Kit {
        let items = self.items.as_ref().map(|items| &items.0[..]).unwrap_or_default();
        let titled = [self.title.as_deref(), self.text.as_deref(), self.code.as_deref(), self.details.as_deref()];
        let all: Vec<&str> = titled.into_iter().flatten().collect();
        let copies = [("code", self.code.clone()), ("details", self.details.clone()), ("all", Some(all.join("\n")))];
        Kit {
            time: self.time.map(Lasting::millis),
            undo: self.undo.map(|undo| undo.millis().max(6_000.0)),
            snooze: self.snooze.map(Lasting::millis),
            retry: self.retry_in.map(Lasting::millis),
            tries: self.tries.map(|tries| tries.get().max(0.0) as u32),
            remember: self.remember.clone(),
            choice: self.has("choice"),
            confirm: self.confirm.clone(),
            focus: self.focus_next.clone(),
            offline: self.has("offline"),
            ids: items.iter().map(|item| item.id.clone()).collect(),
            copies: copies.into_iter().filter_map(|(name, text)| Some((name, text?))).collect(),
            mark: None,
            open: None,
            main_leads: self.href.is_some(),
            onclose: self.onclose.take(),
            onaction: self.onaction.take(),
            onsecond: self.onsecond.take(),
            onundo: self.onundo.take(),
            onretry: self.onretry.take(),
            onend: self.onend.take(),
            onpick: self.onpick.take(),
            ondrop: self.ondrop.take(),
            runs: items.iter().filter_map(|item| Some((item.id.clone(), item.run.clone()?))).collect(),
        }
    }

    pub fn settle(&mut self) {
        if !self.has("given") {
            self.items = self.items.take().map(AlertItems::sorted);
        }
    }
}

pub struct Bare<N> {
    pub tag: &'static str,
    pub attrs: Vec<(&'static str, String)>,
    pub acts: Vec<(&'static str, super::Act)>,
    pub kids: Vec<N>,
    pub key: Option<String>,
    pub main: bool,
}

pub fn raise<N: From<String>>(part: Part<N>, make: &mut dyn FnMut(Bare<N>) -> N, svg: fn(String) -> N) -> N {
    let kids = part
        .kids
        .into_iter()
        .map(|kid| match kid {
            super::Kid::Text(text) => N::from(text),
            super::Kid::Draw(text) => svg(text),
            super::Kid::Own(own) => own,
            super::Kid::Part(inner) => raise(inner, make, svg),
        })
        .collect();
    make(Bare { tag: part.tag, attrs: part.attrs, acts: part.acts, kids, key: part.key, main: part.main })
}

#[macro_export]
macro_rules! alert {
    (@view $p:ident $a:tt $b:tt []) => { $crate::__alert!(@light $p $a (::core::option::Option::<State<bool>>::None)) };
    (@view $p:ident $a:tt $b:tt [{open $o:expr}]) => { $crate::__alert!(@light $p $a (::core::option::Option::Some($o))) };
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__alert!(@find $p $a $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start alert Alert; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start alert Alert; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __alert {
    (@find $p:ident $a:tt [{open $o:expr} $($r:tt)*]) => { $crate::__alert!(@rich $p $a (::core::option::Option::Some($o))) };
    (@find $p:ident $a:tt [$one:tt $($r:tt)*]) => { $crate::__alert!(@find $p $a [$($r)*]) };
    (@find $p:ident $a:tt []) => { $crate::__alert!(@rich $p $a (::core::option::Option::<State<bool>>::None)) };
    (@tie $kit:ident $open:ident) => {
        if let ::core::option::Option::Some(__open) = $open {
            $kit.open = ::core::option::Option::Some((__open.get(), $crate::kit::sect::runner(move || __open.set(false))));
        }
    };
    (@raise $part:expr, $own:ident, $tell:ident) => {
        $crate::kit::alert::raise(
            $part,
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Alert(__deed) = __act else { continue };
                    let __tell = ::core::clone::Clone::clone(&$tell);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __tell(&__deed, $crate::kit::alert::live::Poke { now: time::now(), value: __e.value, key: __e.key, checked: __e.checked })
                    })) });
                }
                let mut __node = Node::element(__bare.tag, __attrs, __bare.kids);
                if __bare.main {
                    __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut $own));
                }
                match __bare.key {
                    ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __node),
                    ::core::option::Option::None => __node,
                }
            },
            |__svg| markup(__svg),
        )
    };
    (@done $done:ident) => {
        for __call in $done.calls {
            __call();
        }
        for (__wait, __call) in $done.after {
            timer::after(__wait, move || __call());
        }
    };
    (@light $p:ident $a:tt ($open:expr)) => {{
        let __open = $open;
        let (mut __own, _) = $crate::__card!(@own $a);
        $p.settle();
        let mut __kit = $p.kit();
        $crate::__alert!(@tie __kit __open);
        let __part = $p.draw(&__kit, &::core::default::Default::default(), 0.0, false);
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::alert::live::Deed, $crate::kit::alert::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| {
            let __done = __kit.act(&mut ::core::default::Default::default(), __deed, &__poke);
            $crate::__alert!(@done __done);
            for __ask in __done.asks {
                if let $crate::kit::alert::live::Ask::Focus(__id) = __ask {
                    timer::after(0, move || page::focus(&__id));
                }
            }
        });
        $crate::__alert!(@raise __part, __own, __tell)
    }};
    (@rich $p:ident $a:tt ($open:expr)) => {{
        struct __Run {
            kit: $crate::kit::alert::live::Kit,
            mood: State<$crate::kit::alert::live::Mood>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        fn __go(hub: &__Hub, deed: &$crate::kit::alert::live::Deed, poke: &$crate::kit::alert::live::Poke) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            $crate::__alert!(@done __done);
            for __ask in __done.asks {
                match __ask {
                    $crate::kit::alert::live::Ask::Focus(__id) => {
                        timer::after(0, move || page::focus(&__id));
                    }
                    $crate::kit::alert::live::Ask::Copy(__name, __text) => {
                        let __hub = ::core::clone::Clone::clone(hub);
                        clipboard::write_then(&__text, move |__end| __go(&__hub, &$crate::kit::alert::live::Deed::Copied(__name, __end.is_ok()), &__poke()));
                    }
                    $crate::kit::alert::live::Ask::Keep(__name, __text) => storage::local::set(&__name, &__text),
                    $crate::kit::alert::live::Ask::Forget(__name) => storage::local::remove(&__name),
                }
            }
            for (__wait, __next) in __done.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, &__poke()));
            }
        }
        fn __poke() -> $crate::kit::alert::live::Poke {
            $crate::kit::alert::live::Poke { now: time::now(), ..::core::default::Default::default() }
        }
        fn __draw(mut p: $crate::kit::Alert<Node>, mut own: ::std::vec::Vec<::otttter::Attr>, open: ::core::option::Option<State<bool>>) -> Node {
            use $crate::kit::alert::live::{Deed as __Deed, BUSY as __BUSY, HIDDEN as __HIDDEN};
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __mood: State<$crate::kit::alert::live::Mood> = state($crate::kit::alert::live::Mood::default());
            p.settle();
            let mut __kit = p.kit();
            $crate::__alert!(@tie __kit open);
            if __kit.undo.is_some() {
                __kit.mark = ::core::option::Option::Some(uid());
            }
            if let ::core::option::Option::Some(__from) = p.ago.take() {
                p.stamp = ::core::option::Option::Some(ago(__from.get()));
            }
            let __now = if __kit.retry.is_some() || p.until.is_some() { now() } else { 0.0 };
            if let ::core::option::Option::Some(__end) = p.until.take() {
                let __from = keep(__now);
                let __zone = ::core::option::Option::Some("sv-SE");
                let __left = match $crate::kit::alert::item::Lasting::parse(&__end) {
                    ::core::option::Option::Some(__all) => (__all.0 - (__now - __from.get()) / 1000.0).ceil() as i64,
                    ::core::option::Option::None => $crate::kit::badge::count::until(&__end, __now, &format::date(__now, format::Style::Short, __zone), &format::time(__now, format::Style::Medium, __zone)),
                };
                p.left = ::core::option::Option::Some(__left);
                let __mine = ::core::clone::Clone::clone(&__hub);
                effect(__left <= 0, move || if __left <= 0 { __go(&__mine, &__Deed::Ended, &__poke()) });
            }
            if __kit.offline {
                let (__up, __mine) = (online(), ::core::clone::Clone::clone(&__hub));
                effect(__up, move || __go(&__mine, &__Deed::Net(__up), &__poke()));
            }
            if __kit.time.is_some() || __kit.undo.is_some() {
                let (__seen, __mine) = (visible(), ::core::clone::Clone::clone(&__hub));
                effect(__seen, move || __go(&__mine, &__Deed::Hold(__HIDDEN, !__seen), &__poke()));
            }
            let (__busy, __shown) = (p.busy == ::core::option::Option::Some(true), __kit.open.as_ref().map(|(__shown, _)| *__shown));
            let __name = __kit.remember.clone();
            let __part = p.draw(&__kit, &__mood.get(), __now, true);
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood }));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect((), move || __go(&__mine, &__Deed::Wake(__name.as_deref().and_then(storage::local::get)), &__poke()));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect(__shown, move || if let ::core::option::Option::Some(__shown) = __shown { __go(&__mine, &__Deed::Opened(__shown), &__poke()) });
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect(__busy, move || __go(&__mine, &__Deed::Hold(__BUSY, __busy), &__poke()));
            let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::alert::live::Deed, $crate::kit::alert::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| __go(&__hub, __deed, &__poke));
            $crate::__alert!(@raise __part, own, __tell)
        }
        let (__own, _) = $crate::__card!(@own $a);
        __draw($p, __own, $open)
    }};
}
