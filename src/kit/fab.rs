use crate::kit::press::Choice;
use crate::kit::{cx, short_hash, Btn, BORDER, FOCUS_RING, SURFACE};
use crate::{Color, Num, Radius, Variant, Visual};

props! {
    Fab [
        "left", "right", "top", "bottom", "center", "middle", "inline", "edge", "lift", "disabled",
        "row", "arc", "panel", "dim", "compact", "shrink", "phone_only", "desktop_only",
        "on_scroll", "hide_end", "float", "wiggle", "morph", "blob", "drag", "expand", "shine", "caps", "loading",
        "ripple", "spotlight", "tilt", "magnetic", "beam", "aurora", "pulse", "shimmer", "neon", "burst", "roll", "dot",
        "liquid", "sparkle", "jelly", "glitch", "appear", "fill", "always",
        "once", "repeat", "no_double", "haptic", "sound", "online",
    ] {
        icon: Visual,
        end: Visual,
        label: String,
        title: String,
        href: String,
        target: String,
        disabled: bool,
        loading: bool,
        pressed: bool,
        text_class: String,
        panel_class: String,
        heading: String,
        offset: Num,
        raise: Num,
        spread: Num,
        tip: String,
        bubble: String,
        badge: Num,
        motion: String,
        swap: Visual,
        download: String,
        progress: Num,
        done: bool,
        done_text: String,
        failed: bool,
        failed_text: String,
        hotkey: String,
        hold: Num,
        confirm: String,
        undo: Num,
        undo_text: String,
        cooldown: Num,
        auto: Num,
        copy: String,
        share: String,
        say: String,
        theme: String,
        reveal: String,
    }
}

const ROUND: [&str; 5] = ["size-10 [&_svg]:size-4", "size-12 [&_svg]:size-5", "size-14 [&_svg]:size-6", "size-16 [&_svg]:size-7", "size-[4.5rem] [&_svg]:size-8"];
const WIDE: [&str; 5] = [
    "h-10 gap-1.5 px-4 text-sm [&_svg]:size-4 [--ot-tight:12px]",
    "h-12 gap-2 px-5 text-sm [&_svg]:size-5 [--ot-tight:14px]",
    "h-14 gap-2 px-6 text-base [&_svg]:size-6 [--ot-tight:16px]",
    "h-16 gap-2.5 px-7 text-lg [&_svg]:size-7 [--ot-tight:18px]",
    "h-[4.5rem] gap-3 px-8 text-xl [&_svg]:size-8 [--ot-tight:20px]",
];
const OPENS: [&str; 5] = [
    "h-10 px-3 text-sm [&_svg]:size-4",
    "h-12 px-3.5 text-sm [&_svg]:size-5",
    "h-14 px-4 text-base [&_svg]:size-6",
    "h-16 px-[1.125rem] text-lg [&_svg]:size-7",
    "h-[4.5rem] px-5 text-xl [&_svg]:size-8",
];
const COMPACT: [&str; 5] = [
    "max-sm:w-10 max-sm:gap-0 max-sm:px-0",
    "max-sm:w-12 max-sm:gap-0 max-sm:px-0",
    "max-sm:w-14 max-sm:gap-0 max-sm:px-0",
    "max-sm:w-16 max-sm:gap-0 max-sm:px-0",
    "max-sm:w-[4.5rem] max-sm:gap-0 max-sm:px-0",
];
const EDGE: [&str; 5] = [
    "h-auto gap-1.5 px-1.5 py-3 text-xs [&_svg]:size-3.5",
    "h-auto gap-1.5 px-2 py-3.5 text-sm [&_svg]:size-4",
    "h-auto gap-2 px-2.5 py-4 text-sm [&_svg]:size-[1.125rem]",
    "h-auto gap-2 px-3 py-5 text-base [&_svg]:size-5",
    "h-auto gap-2.5 px-3.5 py-6 text-lg [&_svg]:size-6",
];
const PANEL: &str = "max-h-[min(34rem,70vh)] w-[min(22rem,calc(100vw-2rem))] overflow-auto rounded-2xl border p-3 text-left text-sm shadow-2xl shadow-stone-900/20 dark:shadow-black/60";
const TIP: &str = "ot-fab-tip w-max max-w-52 whitespace-normal rounded-xl bg-stone-900 px-3 py-2 text-left text-xs font-medium normal-case leading-4 tracking-normal text-white shadow-lg [writing-mode:horizontal-tb] dark:bg-white dark:text-stone-900";
pub const HEADING: &str = "px-2 pb-2 pt-1 text-sm font-semibold";

const STYLES: [(&str, &str); 6] = [
    ("plus", "@media(prefers-reduced-motion:no-preference){$m>.ot-icon{transition:rotate .35s cubic-bezier(.34,1.56,.64,1)}}$m:hover>.ot-icon{rotate:90deg}[data-fab~=plus]:has(>:popover-open)>.ot-main>.ot-icon{rotate:135deg}"),
    ("morph", "$m{border-radius:32%;transition:border-radius .45s cubic-bezier(.34,1.56,.64,1),scale .2s,translate .2s,background-color .2s,box-shadow .2s}$m:is(:hover,:focus-visible),[data-fab~=morph]:has(>:popover-open)>.ot-main{border-radius:2.25rem}"),
    ("blob", "$m{border-radius:42% 58% 63% 37%/44% 40% 60% 56%}"),
    ("shrink", "@supports(animation-timeline:scroll()){$m>.ot-words{animation:ot-f-words 1ms linear both;animation-timeline:scroll(root);animation-range:40px 220px}}@keyframes ot-f-words{from{max-width:14em}to{max-width:0;opacity:0}}"),
    ("tip", ".ot-fab-tip{position:absolute;z-index:50;pointer-events:none;opacity:0;scale:.9;inset:auto calc(100% + .75rem) auto auto;transform-origin:100% 50%;transition:opacity .2s,scale .3s cubic-bezier(.34,1.4,.64,1)}\
.ot-fab-tip[data-side=left]{inset:auto auto auto calc(100% + .75rem);transform-origin:0 50%}.ot-fab-tip[data-side=center]{inset:auto auto calc(100% + .75rem) auto;transform-origin:50% 100%}\
:is(:hover,:focus-visible)>.ot-fab-tip{opacity:1;scale:1}.ot-fab-tip[data-hello]{animation:ot-f-hello 9s 1.5s ease-out}[data-dial]:has(>:popover-open)>.ot-main>.ot-fab-tip{display:none}@keyframes ot-f-hello{4%,92%{opacity:1;scale:1}}"),
    ("drag", "$m{touch-action:none;user-select:none;-webkit-user-select:none;cursor:grab}$m>*{pointer-events:none}$m:active::after{content:\"\";position:absolute;inset:-100vmax;z-index:99;cursor:grabbing}"),
];
const DIAL: &str = "[data-dial]{anchor-name:--ot-fab;anchor-scope:--ot-fab}\
[data-dial]>[popover]{position:fixed;position-anchor:--ot-fab;inset:auto;margin:0;transition:display .35s allow-discrete,overlay .35s allow-discrete}\
[data-dial]:not([data-dial~=panel])>[popover]{border:0;padding:0;background:none;color:inherit;overflow:visible;width:max-content}\
@supports not (position-area:top){[data-dial]>[popover]{inset:auto 1.5rem 6rem auto}[data-dial~=left]>[popover]{inset:auto auto 6rem 1.5rem}[data-dial~=top]>[popover]{inset-block:6rem auto}}\
.ot-item{opacity:0;scale:.5;translate:0 1rem;--ot-i:0}\
[popover]:popover-open>.ot-item{opacity:1;scale:1;translate:var(--ot-tx,0) var(--ot-ty,0);@starting-style{opacity:0;scale:.5;translate:0 1rem}}\
@media(prefers-reduced-motion:no-preference){.ot-item{transition:opacity .22s,scale .35s cubic-bezier(.34,1.56,.64,1),translate .35s cubic-bezier(.34,1.56,.64,1);transition-delay:calc(var(--ot-i)*35ms)}}\
.ot-item:nth-last-child(2){--ot-i:1}.ot-item:nth-last-child(3){--ot-i:2}.ot-item:nth-last-child(4){--ot-i:3}.ot-item:nth-last-child(5){--ot-i:4}.ot-item:nth-last-child(6){--ot-i:5}.ot-item:nth-last-child(7){--ot-i:6}.ot-item:nth-last-child(n+8){--ot-i:7}\
.ot-fab-x{position:absolute;inset:0;display:grid;place-items:center;opacity:0;rotate:-90deg;scale:.5}\
@media(prefers-reduced-motion:no-preference){.ot-fab-x,[data-dial~=turns]>.ot-main>*{transition:opacity .2s,rotate .35s cubic-bezier(.34,1.56,.64,1),scale .3s}}\
[data-dial~=turns]:has(>:popover-open)>.ot-main>:not(.ot-l,.ot-zone,.ot-fab-tip){opacity:0;scale:.5}[data-dial~=turns]:has(>:popover-open)>.ot-main>.ot-fab-x{opacity:1;rotate:0deg;scale:1}";
const COLUMN: &str = "[data-dial~=column]>[popover]{position-area:top span-left;position-try-fallbacks:flip-block,flip-inline,flip-block flip-inline;padding-block:.75rem;flex-direction:column;align-items:flex-end;gap:.625rem}\
[data-dial~=column]>:popover-open{display:flex}[data-dial~=column][data-dial~=left]>[popover]{position-area:top span-right;align-items:flex-start}[data-dial~=column][data-dial~=center]>[popover]{position-area:top;align-items:center}\
[data-dial~=column][data-dial~=top]>[popover]{position-area:bottom span-left}[data-dial~=column][data-dial~=top][data-dial~=left]>[popover]{position-area:bottom span-right}[data-dial~=column][data-dial~=top][data-dial~=center]>[popover]{position-area:bottom}";
const SMALL: &str = ".ot-pill{position:relative;width:2.75rem;padding:0;justify-content:center}.ot-pill>.ot-text{position:absolute;bottom:calc(100% + .4rem);width:max-content;padding:.25rem .5rem;border-radius:.5rem;background:#1c1917;color:#fff;font-size:.75rem;line-height:1rem;pointer-events:none;opacity:0;transition:opacity .2s}.ot-pill:is(:hover,:focus-visible){z-index:2}.ot-pill:is(:hover,:focus-visible)>.ot-text{opacity:1}";
const ROW: &str = "[data-dial~=row]>[popover]{position-area:left;position-try-fallbacks:flip-inline;padding-inline:.75rem;align-items:center;gap:.625rem}[data-dial~=row]>:popover-open{display:flex}[data-dial~=row][data-dial~=left]>[popover]{position-area:right}[data-dial~=row][data-dial~=center]>[popover]{position-area:top;padding:.75rem}";
const ARC: &str = "[data-dial~=arc]>[popover]{position-area:center;place-items:center;width:3rem;height:3rem;--ot-n:1;--ot-x:-1;--ot-y:-1;--ot-turn:90deg}[data-dial~=arc]>:popover-open{display:grid}\
[data-dial~=arc][data-dial~=left]>[popover]{--ot-x:1}[data-dial~=arc][data-dial~=top]>[popover]{--ot-y:1}[data-dial~=arc][data-dial~=center]>[popover]{--ot-turn:180deg}\
[data-dial~=arc]>[popover]>.ot-item{grid-area:1/1;--ot-r:max(var(--ot-spread,5.5rem),(var(--ot-n) - 1)*2.1rem*(90deg/var(--ot-turn)));--ot-a:calc(var(--ot-turn)*var(--ot-i)/max(1,var(--ot-n) - 1));--ot-tx:calc(cos(var(--ot-a))*var(--ot-r)*var(--ot-x));--ot-ty:calc(sin(var(--ot-a))*var(--ot-r)*var(--ot-y))}\
[data-dial~=arc]>:popover-open>.ot-item{@starting-style{translate:0 0}}\
[data-dial~=arc]>:has(>:nth-child(2)){--ot-n:2}[data-dial~=arc]>:has(>:nth-child(3)){--ot-n:3}[data-dial~=arc]>:has(>:nth-child(4)){--ot-n:4}[data-dial~=arc]>:has(>:nth-child(5)){--ot-n:5}[data-dial~=arc]>:has(>:nth-child(6)){--ot-n:6}[data-dial~=arc]>:has(>:nth-child(7)){--ot-n:7}[data-dial~=arc]>:has(>:nth-child(8)){--ot-n:8}";
const CARD: &str = "[data-dial~=panel]>[popover]{position-area:top span-left;position-try-fallbacks:flip-block,flip-inline,flip-block flip-inline;margin-block:.75rem;opacity:0;scale:.85;translate:0 1rem;transform-origin:100% 100%}\
[data-dial~=panel][data-dial~=left]>[popover]{position-area:top span-right;transform-origin:0 100%}[data-dial~=panel][data-dial~=center]>[popover]{position-area:top;transform-origin:50% 100%}\
[data-dial~=panel][data-dial~=top]>[popover]{position-area:bottom span-left;transform-origin:100% 0}[data-dial~=panel][data-dial~=top][data-dial~=left]>[popover]{position-area:bottom span-right;transform-origin:0 0}[data-dial~=panel][data-dial~=top][data-dial~=center]>[popover]{position-area:bottom}\
[data-dial~=panel]>:popover-open{opacity:1;scale:1;translate:0 0;@starting-style{opacity:0;scale:.85;translate:0 1rem}}\
@media(prefers-reduced-motion:no-preference){[data-dial~=panel]>[popover]{transition:opacity .2s,scale .35s cubic-bezier(.3,1.3,.5,1),translate .35s cubic-bezier(.3,1.3,.5,1),display .35s allow-discrete,overlay .35s allow-discrete}}\
[data-dial~=panel] .ot-item{display:block}[data-dial~=panel] .ot-pill{width:100%;height:auto;padding:.6rem .75rem;border-color:transparent;border-radius:.75rem;box-shadow:none;scale:none}[data-dial~=panel] .ot-pill:hover{background:color-mix(in oklab,currentColor 8%,transparent)}";
const DIM: &str = "[data-dial~=dim]::before{content:\"\";position:fixed;inset:-100vmax;z-index:-1;background:rgb(12 10 9/.55);opacity:0;pointer-events:none;transition:opacity .3s}[data-dial~=dim]:has(>:popover-open){z-index:60}[data-dial~=dim]:has(>:popover-open)::before{opacity:1;pointer-events:auto}";
struct Loop {
    name: &'static str,
    runs: &'static str,
    range: &'static str,
    frames: &'static str,
    inner: bool,
}

const LOOPS: [Loop; 6] = [
    Loop { name: "on_scroll", runs: "ot-f-show 1ms linear both", range: "120px 260px", frames: "@keyframes ot-f-show{from{opacity:0;visibility:hidden;scale:.6}to{opacity:1;visibility:visible;scale:1}}", inner: false },
    Loop { name: "hide_end", runs: "ot-f-hide 1ms linear forwards", range: "calc(100% - 200px) calc(100% - 90px)", frames: "@keyframes ot-f-hide{to{opacity:0;visibility:hidden;scale:.6}}", inner: false },
    Loop { name: "shrink", runs: "ot-f-tight 1ms linear both", range: "40px 220px", frames: "@keyframes ot-f-tight{to{gap:0;padding-inline:var(--ot-tight,16px)}}", inner: true },
    Loop { name: "float", runs: "ot-f-float 3.2s ease-in-out infinite", range: "", frames: "@keyframes ot-f-float{50%{transform:translateY(-.4rem)}}", inner: false },
    Loop { name: "wiggle", runs: "ot-f-wiggle 6s ease-in-out infinite", range: "", frames: "@keyframes ot-f-wiggle{84%,to{rotate:0deg}87%{rotate:-11deg}90%{rotate:10deg}93%{rotate:-7deg}96%{rotate:4deg}}", inner: false },
    Loop { name: "blob", runs: "ot-f-blob 7s ease-in-out infinite", range: "", frames: "@keyframes ot-f-blob{33%{border-radius:61% 39% 45% 55%/53% 61% 39% 47%}66%{border-radius:37% 63% 56% 44%/62% 45% 55% 38%}}", inner: true },
];

fn play(place: &str, loops: &[&Loop]) -> String {
    let rule = |parts: &[&Loop]| {
        let join = |pick: fn(&Loop) -> &'static str| parts.iter().map(|part| pick(part)).collect::<Vec<_>>().join(",");
        let runs = join(|part| part.runs);
        let lines = join(|part| if part.range.is_empty() { "auto" } else { "scroll(root)" });
        let spans = join(|part| if part.range.is_empty() { "normal" } else { part.range });
        let rests = join(|part| if part.range.is_empty() { "paused" } else { "running" });
        format!("{place}{{animation:{runs};animation-timeline:{lines};animation-range:{spans}}}{place}:is(:hover,:has(:popover-open)){{animation-play-state:{rests}}}")
    };
    let mut all = String::new();
    let scrolls: Vec<&Loop> = loops.iter().copied().filter(|part| !part.range.is_empty()).collect();
    let moves: Vec<&Loop> = loops.iter().copied().filter(|part| part.range.is_empty()).collect();
    if !scrolls.is_empty() {
        all.push_str(&format!("@supports(animation-timeline:scroll()){{{}}}", rule(&scrolls)));
    }
    if !moves.is_empty() {
        let plain: Vec<&str> = moves.iter().map(|part| part.runs).collect();
        all.push_str(&format!("@media(prefers-reduced-motion:no-preference){{{place}{{animation:{}}}@supports(animation-timeline:scroll()){{{}}}}}", plain.join(","), rule(loops)));
    }
    all
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub rest: Option<(bool, f64)>,
    pub held: Option<Grip>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grip {
    pub from: (f64, f64),
    pub inner: (f64, f64),
    pub at: (f64, f64),
    pub moved: bool,
}

impl Spot {
    pub fn grab(self, at: (f64, f64), inner: (f64, f64)) -> Spot {
        Spot { held: Some(Grip { from: at, inner, at, moved: false }), ..self }
    }

    pub fn pull(self, at: (f64, f64)) -> Spot {
        let held = self.held.map(|grip| Grip { at, moved: grip.moved || (at.0 - grip.from.0).hypot(at.1 - grip.from.1) > 6.0, ..grip });
        Spot { held, ..self }
    }

    pub fn moving(self) -> bool {
        self.held.is_some_and(|grip| grip.moved)
    }

    pub fn drop_in(self, width: f64, height: f64) -> Spot {
        let rest = match self.held {
            Some(grip) if grip.moved && width > 0.0 && height > 0.0 => Some((grip.at.0 < width / 2.0, ((grip.at.1 - grip.inner.1) / height * 100.0).clamp(0.0, 100.0))),
            _ => self.rest,
        };
        Spot { rest, held: None }
    }

    pub fn save(self) -> Option<String> {
        self.rest.map(|(left, top)| format!("{} {top:.1}", if left { "left" } else { "right" }))
    }

    pub fn load(text: &str) -> Option<Spot> {
        let (side, top) = text.split_once(' ')?;
        let top = top.parse::<f64>().ok().filter(|top| (0.0..=100.0).contains(top))?;
        Some(Spot { rest: Some((side == "left", top)), held: None })
    }

    pub fn css(self, key: &str) -> Option<String> {
        let free = "right:auto;bottom:auto";
        if let Some(grip) = self.held.filter(|grip| grip.moved) {
            let (left, top) = (grip.at.0 - grip.inner.0, grip.at.1 - grip.inner.1);
            return Some(format!("[data-spot=\"{key}\"]{{left:{left:.0}px;top:{top:.0}px;{free};translate:0 0;transition:none;z-index:70}}"));
        }
        let (left, top) = self.rest?;
        let side = if left { "left:0;translate:1.5rem 0" } else { "left:100%;translate:calc(-100% - 1.5rem) 0" };
        Some(format!("[data-spot=\"{key}\"]{{{side};top:clamp(1rem,{top:.1}%,calc(100% - 5.5rem));{free}}}@media(prefers-reduced-motion:no-preference){{[data-spot=\"{key}\"]{{transition:left .5s cubic-bezier(.3,1.3,.5,1),top .5s cubic-bezier(.3,1.3,.5,1),translate .5s cubic-bezier(.3,1.3,.5,1),scale .2s,background-color .2s,box-shadow .2s}}}}"))
    }
}

pub fn fills(tag: &str) -> bool {
    !matches!(tag, "span" | "b" | "strong" | "i" | "em" | "small" | "svg" | "img" | "br" | "code" | "kbd" | "sub" | "sup")
}

impl<N> Fab<N> {
    pub fn key(&self, seed: &str) -> String {
        self.look.id.clone().unwrap_or_else(|| {
            let words = self.look.words.join(" ");
            format!("fab-{}", short_hash(&cx(&[self.label.as_deref().unwrap_or(""), self.heading.as_deref().unwrap_or(""), &words, seed])))
        })
    }

    pub fn turn(&mut self, spot: Spot) {
        if let Some((left, top)) = spot.rest {
            self.look.words.retain(|word| !matches!(*word, "left" | "right" | "center" | "top" | "bottom" | "middle"));
            self.look.words.push(if left { "left" } else { "right" });
            if top < 45.0 {
                self.look.words.push("top");
            }
        }
    }

    pub fn round(&self) -> bool {
        self.kids.is_empty()
    }

    pub fn side(&self) -> &'static str {
        if self.look.has("center") { "center" } else if self.look.has("left") { "left" } else { "right" }
    }

    pub fn place(&self) -> String {
        let look = &self.look;
        let hides = if look.has("phone_only") { "sm:hidden" } else if look.has("desktop_only") { "max-sm:hidden" } else { "" };
        if look.has("inline") {
            return cx(&["relative", hides]);
        }
        let middle = look.has("middle") || look.has("edge") && !look.has("top") && !look.has("bottom");
        let y = if middle {
            "top-1/2 -translate-y-1/2"
        } else if look.has("top") {
            "top-4 sm:top-6"
        } else {
            "bottom-[max(1rem,env(safe-area-inset-bottom))] sm:bottom-6"
        };
        let x = match (look.has("edge"), self.side()) {
            (true, "left") => "left-0",
            (true, _) => "right-0",
            (_, "center") => "left-1/2 -translate-x-1/2",
            (_, "left") => "left-4 sm:left-6",
            _ => "right-4 sm:right-6",
        };
        let mut place = cx(&["fixed z-40", y, x, hides]);
        let (up, side) = (if look.has("top") { "top" } else { "bottom" }, if look.has("left") { "left" } else { "right" });
        let gap = self.offset.map(Num::get);
        if let Some(gap) = gap.filter(|_| !look.has("center") && !look.has("edge")) {
            place = crate::tw(&place, Some(&format!("{side}-[{gap}px] sm:{side}-[{gap}px]")));
        }
        if (gap.is_some() || self.raise.is_some()) && !middle {
            let all = gap.unwrap_or(24.0) + self.raise.map_or(0.0, Num::get);
            let safe = if up == "top" { format!("{all}px") } else { format!("calc({all}px+env(safe-area-inset-bottom))") };
            place = crate::tw(&place, Some(&format!("{up}-[{safe}] sm:{up}-[{safe}]")));
        }
        place
    }

    fn shape(&self) -> String {
        let look = &self.look;
        if look.has("edge") {
            let side = if look.has("left") { "rounded-l-none [writing-mode:vertical-rl] rotate-180" } else { "rounded-r-none [writing-mode:vertical-rl]" };
            return cx(&["w-auto", look.pick(EDGE), look.radius_or(Radius::Lg).class(), side]);
        }
        let size = if self.round() {
            look.pick(ROUND)
        } else if look.has("expand") {
            look.pick(OPENS)
        } else {
            look.pick(WIDE)
        };
        cx(&[size, if look.has("compact") && !self.round() { look.pick(COMPACT) } else { "" }])
    }

    pub fn button(&mut self, dial: bool) -> Btn<N> {
        let round = self.round();
        let place = if dial { "relative".to_string() } else { self.place() };
        let class = cx(&["ot-main shadow-lg shadow-stone-900/20 hover:shadow-xl dark:shadow-black/40", &self.shape(), &place]);
        let mut look = self.look.clone();
        look.also = self.look.also.clone();
        look.class = Some(crate::tw(&class, self.look.class.as_deref()));
        look.id = if dial { None } else { self.look.id.take() };
        look.color = Some(look.color_or(Color::Primary));
        look.variant = Some(look.variant_or(Variant::Solid));
        look.radius = Some(look.radius_or(if look.has("edge") { Radius::Lg } else { Radius::Full }));
        look.words.retain(|word| Btn::<N>::WORDS.contains(word) || *word == "asleep");
        if round {
            look.words.extend(["square_icon", "ring"]);
        }
        let label = self.label.take().or_else(|| self.theme.as_ref().filter(|_| round).map(|name| Choice::of(name).label("")));
        let text = if self.look.has("compact") { "ot-words max-sm:sr-only" } else { "ot-words" };
        Btn {
            look,
            kids: std::mem::take(&mut self.kids),
            icon: self.icon.take(),
            end: self.end.take(),
            title: self.title.take().or_else(|| label.clone().filter(|_| round && self.tip.is_none() && self.bubble.is_none())),
            label,
            href: self.href.take(),
            target: self.target.take(),
            disabled: self.disabled.take(),
            loading: self.loading.take(),
            pressed: self.pressed.take(),
            text_class: Some(cx(&[text, self.text_class.as_deref().unwrap_or("")])),
            badge: self.badge.take(),
            motion: self.motion.take(),
            swap: self.swap.take(),
            download: self.download.take(),
            progress: self.progress.take(),
            done: self.done.take(),
            done_text: self.done_text.take(),
            failed: self.failed.take(),
            failed_text: self.failed_text.take(),
            hotkey: self.hotkey.take(),
            hold: self.hold.take(),
            confirm: self.confirm.take(),
            undo: self.undo.take(),
            undo_text: self.undo_text.take(),
            cooldown: self.cooldown.take(),
            auto: self.auto.take(),
            copy: self.copy.take(),
            share: self.share.take(),
            say: self.say.take(),
            theme: self.theme.take(),
            reveal: self.reveal.take(),
            ..Btn::default()
        }
    }

    pub fn plain_icon(&self) -> bool {
        self.icon.is_none() && self.theme.is_none() && !(self.look.has("edge") && !self.round())
    }

    pub fn hint(&self) -> Option<(String, bool)> {
        self.bubble.clone().map(|text| (text, true)).or_else(|| self.tip.clone().map(|text| (text, false)))
    }

    pub fn hint_class(&self) -> &'static str {
        TIP
    }

    pub fn hint_side(&self) -> &'static str {
        if self.look.has("inline") && !self.look.has("left") { "center" } else { self.side() }
    }

    fn names(&self, plus: bool) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = STYLES.iter().map(|(name, _)| *name).chain(LOOPS.iter().map(|part| part.name).filter(|name| STYLES.iter().all(|(known, _)| known != name))).filter(|name| self.look.has(name)).collect();
        if plus {
            names.push("plus");
        }
        if self.hint().is_some() {
            names.push("tip");
        }
        names
    }

    pub fn marks(&self, plus: bool) -> Option<String> {
        let names = self.names(plus);
        (!names.is_empty()).then(|| names.join(" "))
    }

    pub fn kind(&self, card: bool) -> &'static str {
        if card || self.look.has("panel") {
            "panel"
        } else if self.look.has("arc") {
            "arc"
        } else if self.look.has("row") {
            "row"
        } else {
            "column"
        }
    }

    pub fn dial(&self, card: bool, plus: bool) -> String {
        cx(&[self.kind(card), self.side(), if self.look.has("top") { "top" } else { "" }, if self.look.has("dim") { "dim" } else { "" }, if plus { "" } else { "turns" }])
    }

    pub fn sheet(&self, dial: Option<&str>, plus: bool) -> Option<String> {
        let names = self.names(plus);
        let mut all = String::new();
        for (name, style) in STYLES.iter().filter(|(name, _)| names.contains(name)) {
            all.push_str(&style.replace("$m", &format!(":is([data-fab~={name}].ot-main,[data-fab~={name}]>.ot-main)")));
        }
        let loops: Vec<&Loop> = LOOPS.iter().filter(|part| names.contains(&part.name)).collect();
        if let Some(marks) = self.marks(plus).filter(|_| !loops.is_empty()) {
            all.extend(loops.iter().map(|part| part.frames));
            let place = format!("[data-fab=\"{marks}\"]");
            if dial.is_some() {
                let (inner, outer): (Vec<&Loop>, Vec<&Loop>) = loops.iter().partition(|part| part.inner);
                all.push_str(&play(&place, &outer));
                all.push_str(&play(&format!("{place}>.ot-main"), &inner));
            } else {
                all.push_str(&play(&place, &loops));
            }
        }
        if let Some(dial) = dial {
            let kind = dial.split(' ').next().unwrap_or_default();
            all.push_str(&format!("@layer components{{{DIAL}}}"));
            let (style, small) = match kind {
                "arc" => (ARC, true),
                "row" => (ROW, true),
                "panel" => (CARD, false),
                _ => (COLUMN, false),
            };
            all.push_str(style);
            if small {
                all.push_str(&SMALL.replace(".ot-pill", &format!("[data-dial~={kind}] .ot-pill")));
            }
            if self.look.has("dim") {
                all.push_str(DIM);
            }
        }
        (!all.is_empty()).then_some(all)
    }

    pub fn board(&self, card: bool) -> String {
        let spread = self.spread.map(|spread| format!("[--ot-spread:{spread}px]")).unwrap_or_default();
        let base = if self.kind(card) == "panel" { cx(&[PANEL, SURFACE, BORDER]) } else { spread };
        crate::tw(&base, self.panel_class.as_deref())
    }
}

props! {
    Fabitem ["disabled"] {
        icon: Visual,
        href: String,
        target: String,
        label: String,
        sub: String,
        text_class: String,
    }
}

impl<N> Fabitem<N> {
    pub fn class(&self) -> String {
        let look = &self.look;
        let tone = look.tone_or(Color::Primary);
        let paint = look.variant.map(|variant| variant.paint(tone)).unwrap_or_else(|| cx(&[SURFACE, "border", BORDER]));
        look.finish(&cx(&[
            "ot-pill group/item inline-flex h-11 max-w-[calc(100vw-2rem)] cursor-pointer items-center gap-2.5 whitespace-nowrap pl-3 pr-4 text-left text-sm font-semibold shadow-lg shadow-stone-900/15 transition duration-200 hover:scale-105 active:scale-95 disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 dark:shadow-black/40 motion-reduce:transform-none [&_svg]:size-5 [&_svg]:shrink-0",
            look.radius_or(Radius::Full).class(),
            &paint,
            FOCUS_RING,
            tone.focus,
        ]))
    }

    pub fn icon_class(&self) -> String {
        cx(&["inline-flex transition duration-300 group-hover/item:scale-110", if self.look.variant.is_none() { self.look.tone_or(Color::Primary).text } else { "" }])
    }

    pub fn text_classes(&self) -> String {
        crate::tw("ot-text flex min-w-0 flex-col items-start leading-tight", self.text_class.as_deref())
    }

    pub fn new_tab(&self) -> bool {
        self.target.as_deref() == Some("_blank")
    }
}

#[macro_export]
macro_rules! fabitem {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let (__class, __off) = ($p.class(), $p.look.has("disabled"));
        let __icon = $crate::__icon!($p.icon.take(), $p.icon_class());
        let __label = $p.label.take();
        if $p.kids.is_empty() {
            $p.kids.extend(__label.clone().map(|__label| ::core::convert::Into::into(__label)));
        }
        let __sub = $p.sub.take().map(|__sub| span![class: "text-xs font-normal opacity-80", __sub]);
        let __text = span![class: $p.text_classes(), ::std::mem::take(&mut $p.kids), __sub];
        match $p.href.take() {
            ::core::option::Option::Some(__href) => a![
                class: __class, "href": (!__off).then_some(__href), "rel": $p.new_tab().then_some("noopener noreferrer"), "target": $p.target.take(), aria-label: __label,
                aria-disabled: __off.then_some("true"), "role": __off.then_some("link"), "tabindex": __off.then_some("0"), id: $p.look.id.take(), $($a)* __icon, __text,
            ],
            ::core::option::Option::None => button![class: __class, "type": "button", aria-label: __label, disabled: __off, id: $p.look.id.take(), $($a)* __icon, __text],
        }
    }};
    ($($t:tt)*) => { $crate::__go!(@start fabitem Fabitem; $($t)*) };
}

#[macro_export]
macro_rules! fab {
    (@view $p:ident $a:tt [] []) => { $crate::__fab!($p $a plain [] []) };
    (@view $p:ident $a:tt $b:tt [drag $($o:tt)*]) => { $crate::__fab!($p $a smart $b [__spot]) };
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__fab!($p $a smart $b []) };
    ($($t:tt)*) => { $crate::__go!(@start fab Fab; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __fab {
    (@main $p:ident [$($a:tt)*] plain $b:tt) => { $crate::__btn!($p false [$($a)*] $crate::kit::press::Step::Idle) };
    (@main $p:ident [$($a:tt)*] smart $b:tt) => { $crate::__press!($p false [$($a)*] $b) };
    ($p:ident [$($a:tt)*] $how:ident $b:tt [$($spot:ident)?]) => {{
        let (mut __words, mut __items, mut __more): (::std::vec::Vec<Node>, ::std::vec::Vec<Node>, ::std::vec::Vec<Node>) = ::core::default::Default::default();
        for __kid in ::std::mem::take(&mut $p.kids) {
            match &__kid {
                Node::Element { tag: "button" | "a", .. } => __items.push(__kid),
                Node::Element { tag, .. } if $crate::kit::fab::fills(tag) => __more.push(__kid),
                _ => __words.push(__kid),
            }
        }
        let __seed: ::std::string::String = __words.iter().map(|__word| __word.to_string()).collect();
        $p.kids = __words;
        let __key = $p.key(&__seed);
        $(
            let $spot = state($crate::kit::fab::Spot::default());
            let __mine = __key.clone();
            effect_with_cleanup((), move || {
                if let ::core::option::Option::Some(__kept) = storage::local::get(&::std::format!("ot-{__mine}")).and_then(|__text| $crate::kit::fab::Spot::load(&__text)) {
                    $spot.set(__kept);
                }
                || {}
            });
            let __still = $p.href.is_some() || $p.look.has("inline");
            if !__still {
                $p.turn($spot.get());
            }
        )?
        let __moving = false $(|| $spot.get().moving())?;
        let (__opens, __card, __plus) = (!__items.is_empty() || !__more.is_empty(), !__more.is_empty(), $p.plain_icon());
        if __plus {
            $p.icon = ::core::option::Option::Some($crate::Visual::from($crate::icons::plus()));
        }
        let (__marks, __place, __side) = ($p.marks(__plus), $p.place(), $p.hint_side());
        let __dial = __opens.then(|| $p.dial(__card, __plus));
        let __css = $p.sheet(__dial.as_deref(), __plus);
        let (__hint, __about) = ($p.hint(), $p.hint().map(|(__text, _)| __text));
        let __hint = __hint.map(|(__text, __hello)| span![class: $p.hint_class(), data-side: __side, data-hello: __hello.then_some(""), aria-hidden: "true", __text]);
        let (__board, __heading) = ($p.board(__card), $p.heading.take());
        let __name = __heading.clone().or_else(|| $p.label.clone()).unwrap_or_else(|| __seed.clone());
        let mut __q = $p.button(__opens);
        let mut __node: Node = $crate::__fab!(@main __q [
            "popovertarget": (__opens && !__moving).then(|| __key.clone()), aria-haspopup: __opens.then_some("dialog"), aria-description: __about,
            $($a)*
        ] $how $b);
        $(
            if !__still {
                if let Node::Element { attrs: __mine, .. } = &mut __node {
                    for __attr in __mine.iter_mut().filter(|__attr| __attr.name == "click") {
                        if let ::otttter::Value::Handler(__run) = __attr.value.clone() {
                            __attr.value = ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| if !$spot.get().moving() { __run.call(__event) }));
                        }
                    }
                }
                let __mine = __key.clone();
                let __let_go = ::std::rc::Rc::new(move || {
                    if $spot.get().held.is_none() {
                        return;
                    }
                    let __room = window::size();
                    let __next = $spot.get().drop_in(__room.width, __room.height);
                    if let ::core::option::Option::Some(__text) = __next.save() {
                        storage::local::set(&::std::format!("ot-{__mine}"), &__text);
                    }
                    timer::after(0, move || $spot.set(__next));
                });
                let __stop = ::std::rc::Rc::clone(&__let_go);
                __node = $crate::__join!(__node;
                    onpointerdown: move |__event: ::otttter::Event| if __event.button == 0 { $spot.set($spot.get().grab((__event.x, __event.y), (__event.offset_x, __event.offset_y))) },
                    onpointermove: move |__event: ::otttter::Event| if $spot.get().held.is_some() { $spot.set($spot.get().pull((__event.x, __event.y))) },
                    onpointerup: move |_: ::otttter::Event| __let_go(),
                    onpointercancel: move |_: ::otttter::Event| __stop(),
                );
            }
        )?
        let mut __spots: ::core::option::Option<::std::string::String> = ::core::option::Option::None;
        let mut __where: ::core::option::Option<::std::string::String> = ::core::option::Option::None;
        $(
            if !__still {
                __spots = $spot.get().css(&__key);
                __where = ::core::option::Option::Some(__key.clone());
            }
        )?
        let __styles: ::std::vec::Vec<Node> = __css.into_iter().chain(__spots.take()).map(|__css| tag!("style", __css)).collect();
        if let Node::Element { children: __inside, .. } = &mut __node {
            __inside.extend(__hint);
            if __opens && !__plus {
                __inside.push(span![class: "ot-fab-x", aria-hidden: "true", markup($crate::icons::x().to_string())]);
            }
        }
        if !__opens {
            if let Node::Element { children: __inside, .. } = &mut __node {
                __inside.extend(__styles);
            }
            $crate::__join!(__node; "data-fab": __marks, "data-spot": __where.take())
        } else {
            let __items: ::std::vec::Vec<Node> = __items.into_iter().map(|__item| {
                let __item: Node = if ::core::matches!(&__item, Node::Element { tag: "button", .. }) {
                    $crate::__join!(__item; "popovertarget": __key.clone(), "popovertargetaction": "hide")
                } else {
                    __item
                };
                span![class: "ot-item", __item]
            }).collect();
            let __more = $crate::__patch!(__more, ["popovertarget": __key.clone(), "popovertargetaction": "hide",]);
            div![
                class: __place, "data-fab": __marks, "data-spot": __where.take(), "data-dial": __dial,
                __styles, __node,
                div![
                    class: __board, popover: "auto", id: __key, role: "dialog", aria-label: __name,
                    __heading.map(|__heading| p![class: $crate::kit::fab::HEADING, __heading]), __more, __items,
                ],
            ]
        }
    }};
}
