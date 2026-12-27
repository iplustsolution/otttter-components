use std::rc::Rc;

pub mod menu;
pub mod set;

use super::css::OUTER;
use super::{button, part, sign, whole, Act, Ask, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use crate::kit::display::{calm, label_paint};
pub use crate::kit::entry::{teller, Tell};
use crate::kit::many_css::hue;
use crate::kit::picks::Picks;
use crate::kit::presence::presence;
use crate::kit::{cx, grouped, initials, picks, FOCUS_RING};
use crate::{icons, Color, Look, Num, Radius, Strs, Variant, Visual};

use super::chip_css;
use menu::{Board, Clause, Field};

pub type Gone = Rc<dyn Fn()>;

pub trait Kept: Clone {
    const MANY: bool;
    fn give(&self) -> Vec<String>;
    fn take(list: Vec<String>) -> Self;
}

impl Kept for bool {
    const MANY: bool = false;
    fn give(&self) -> Vec<String> {
        if *self { vec!["on".into()] } else { Vec::new() }
    }
    fn take(list: Vec<String>) -> bool {
        !list.is_empty()
    }
}

impl Kept for String {
    const MANY: bool = false;
    fn give(&self) -> Vec<String> {
        if self.is_empty() { Vec::new() } else { vec![self.clone()] }
    }
    fn take(list: Vec<String>) -> String {
        list.join(",")
    }
}

impl Kept for Vec<String> {
    const MANY: bool = true;
    fn give(&self) -> Vec<String> {
        self.clone()
    }
    fn take(list: Vec<String>) -> Vec<String> {
        list
    }
}

pub fn give<K: Kept>(held: &K) -> Vec<String> {
    held.give()
}

pub fn take<K: Kept>(list: Vec<String>) -> K {
    K::take(list)
}

pub fn many<K: Kept>(_: &K) -> bool {
    K::MANY
}

pub fn flagged(tell: impl Fn(bool) + 'static) -> Tell {
    Rc::new(move |text: String| tell(!text.is_empty()))
}

pub const SKINS: [&str; 8] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal"];
const LEAVE: u32 = 240;
const REGRET: u32 = 6000;
const DONE: u32 = 1500;

const CHIP: &str = "group/chip relative inline-flex max-w-full shrink-0 select-none items-center whitespace-nowrap align-middle font-medium transition duration-150 has-[[data-dismiss]:checked]:hidden [&_svg]:shrink-0";
const SIZES: [&str; 5] = [
    "h-6 gap-1 px-2 text-xs [&_svg]:size-3",
    "h-7 gap-1.5 px-2.5 text-xs [&_svg]:size-3.5",
    "h-8 gap-1.5 px-3 text-sm [&_svg]:size-4",
    "h-10 gap-2 px-4 text-sm [&_svg]:size-[1.125rem]",
    "h-12 gap-2 px-5 text-base [&_svg]:size-5",
];
const TALL: [&str; 5] = [
    "h-auto min-h-6 whitespace-normal py-0.5 rounded-xl",
    "h-auto min-h-7 whitespace-normal py-1 rounded-xl",
    "h-auto min-h-8 whitespace-normal py-1.5 rounded-2xl",
    "h-auto min-h-10 whitespace-normal py-2 rounded-2xl",
    "h-auto min-h-12 whitespace-normal py-2.5 rounded-3xl",
];
const FACE: [&str; 5] = ["-ml-1 size-4 text-[0.5rem]", "-ml-1.5 size-5 text-[0.55rem]", "-ml-2 size-6 text-[0.6rem]", "-ml-2.5 size-7 text-xs", "-ml-3 size-9 text-sm"];
const PICTURE: [&str; 5] = ["-ml-1 size-4 rounded-[0.3rem]", "-ml-1.5 size-5 rounded-md", "-ml-1.5 size-6 rounded-lg", "-ml-2 size-7 rounded-lg", "-ml-2.5 size-9 rounded-xl"];
const CROSS: [&str; 5] = [
    "-mr-1 size-4 [&_svg]:size-2.5",
    "-mr-1 size-[1.125rem] [&_svg]:size-3",
    "-mr-1.5 size-5 [&_svg]:size-3",
    "-mr-2 size-6 [&_svg]:size-3.5",
    "-mr-2.5 size-7 [&_svg]:size-4",
];
const CLOSE: &str = "relative z-10 inline-flex shrink-0 cursor-pointer items-center justify-center rounded-full opacity-60 transition hover:bg-current/15 hover:opacity-100 focus-visible:opacity-100 has-[:focus-visible]:opacity-100 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 pointer-coarse:after:absolute pointer-coarse:after:-inset-2";
const PRESS: &str = "cursor-pointer before:pointer-events-none before:absolute before:-inset-px before:rounded-[inherit] before:bg-current before:opacity-0 before:transition-opacity before:duration-150 hover:before:opacity-[0.07] active:before:opacity-[0.14]";
const MAIN: &str = "inline-flex min-w-0 cursor-pointer items-center gap-[inherit] rounded-[inherit] text-inherit after:absolute after:-inset-px after:rounded-[inherit] focus-visible:outline-0 focus-visible:after:outline-2 focus-visible:after:outline-offset-2 focus-visible:after:outline-current";
const TICKED: &str = "px-[1.14em]";
const EVEN: &str = "border border-transparent bg-origin-border";
const OFF: &str = "border border-stone-900/15 bg-white text-stone-700 dark:border-white/15 dark:bg-white/[0.04] dark:text-stone-200";
const OFF_BAR: &str = "border border-transparent bg-stone-900/[0.06] text-stone-800 dark:bg-white/10 dark:text-stone-100";
const QUIET: &str = "border border-dashed border-stone-900/25 text-stone-600 dark:border-white/25 dark:text-stone-300";
const SKIN: &str = "ot-cp-skin [--cp-p:#fff] [--cp-mix:#1c1917] [--cp-g:#44403c] dark:[--cp-p:#1c1917] dark:[--cp-mix:#fff] dark:[--cp-g:#d6d3d1]";
const TIP: &str = "pointer-events-none absolute bottom-full left-1/2 z-30 mb-2 hidden w-max max-w-56 -translate-x-1/2 whitespace-normal rounded-lg bg-stone-900 px-2.5 py-1.5 text-center text-xs font-medium leading-snug text-white shadow-lg transition-[opacity,translate,display] transition-discrete delay-200 duration-150 group-hover/chip:block group-has-[:focus-visible]/chip:block group-focus-visible/chip:block starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none dark:bg-stone-100 dark:text-stone-900";
const COUNT: &str = "inline-flex min-w-[1.55em] shrink-0 items-center justify-center rounded-full bg-current/12 px-[0.45em] py-[0.2em] text-[0.8em] font-semibold leading-[1.15] tabular-nums";
const TAIL: &str = "-mr-[0.35em]";
const KEYS: &str = "shrink-0 rounded-[0.35em] border border-current/20 px-[0.4em] font-mono text-[0.75em] font-medium leading-[1.5] opacity-70";
const FADE: &str = "overflow-hidden [mask-image:linear-gradient(90deg,#000_calc(100%-1.5em),transparent)]";
const SLIDE: &str = "min-w-0 overflow-hidden [mask-image:linear-gradient(90deg,#000_calc(100%-0.9em),transparent)] group-hover/chip:[mask-image:linear-gradient(90deg,transparent,#000_0.6em,#000_calc(100%-0.2em),transparent)]";
const SLIDER: &str = "relative left-0 inline-block min-w-full whitespace-nowrap pr-[0.4em] transition-[left,translate] duration-300 ease-linear group-hover/chip:left-full group-hover/chip:-translate-x-full group-hover/chip:delay-200 group-hover/chip:duration-[2.4s] group-focus-within/chip:left-full group-focus-within/chip:-translate-x-full motion-reduce:transition-none";
const DIGITS: &str = "0\n1\n2\n3\n4\n5\n6\n7\n8\n9";
const ROLL: [&str; 10] = [
    "translate-y-0", "-translate-y-[1lh]", "-translate-y-[2lh]", "-translate-y-[3lh]", "-translate-y-[4lh]", "-translate-y-[5lh]", "-translate-y-[6lh]", "-translate-y-[7lh]", "-translate-y-[8lh]", "-translate-y-[9lh]",
];
const BAR: [&str; 21] = [
    "w-0", "w-[5%]", "w-[10%]", "w-[15%]", "w-[20%]", "w-[25%]", "w-[30%]", "w-[35%]", "w-[40%]", "w-[45%]", "w-[50%]", "w-[55%]", "w-[60%]", "w-[65%]", "w-[70%]", "w-[75%]", "w-[80%]", "w-[85%]", "w-[90%]", "w-[95%]", "w-full",
];
const CHECK: &str = "<svg class=\"ot-cp-check\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.2 8.6l3.1 3.1 6.5-7.2\"/></svg>";
const RING: &str = "<svg class=\"ot-cp-ring\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.5\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"10\"/></svg>";

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Press(usize),
    Key(usize),
    Close(usize),
    Yes,
    No,
    Hold,
    Loose,
    Held(u32),
    Edit,
    EditType,
    EditKey,
    EditDone,
    Open(String),
    Find,
    Seek,
    Choose(usize),
    Peek(usize),
    Leave,
    Shut,
    Back,
    Undo,
    Regret(u32),
    Bury(u32),
    Copied(u32),
    Grab(usize),
    Over(usize),
    Release,
    Write,
    Type,
    TypeKey,
    TypeDone,
    More,
    Clear,
    Focus,
    Step(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snap {
    pub list: Vec<String>,
    pub order: Vec<String>,
    pub dropped: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ghost {
    pub mark: u32,
    pub at: usize,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub drawn: Vec<String>,
    pub at: String,
    pub typed: String,
    pub row: usize,
    pub shut: bool,
    pub field: Option<usize>,
    pub fresh: Option<usize>,
    pub spot: usize,
    pub text: Option<String>,
    pub ask: bool,
    pub hold: bool,
    pub tapped: bool,
    pub gone: bool,
    pub buried: bool,
    pub regret: Option<String>,
    pub before: Option<Snap>,
    pub ghosts: Vec<Ghost>,
    pub copied: bool,
    pub mark: u32,
    pub note: Option<String>,
    pub shakes: u32,
    pub all: bool,
    pub made: Vec<String>,
    pub dropped: Vec<String>,
    pub order: Vec<String>,
    pub drag: Option<usize>,
    pub over: Option<String>,
    pub loose: bool,
    pub moved: bool,
    pub nudge: Option<(String, bool)>,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.mark = self.mark.wrapping_add(1);
        self.mark
    }
}

props! {
    Chip [
        "close", "disabled", "loading", "wrap", "fade", "slide", "split", "toggle", "filter", "edit", "copy", "multiple", "required", "undo", "haptic", "sound",
        "pulse", "shimmer", "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal",
    ] {
        avatar: String,
        icon: Visual,
        label: String,
        close_class: String,
        text_class: String,
        key: String,
        href: String,
        target: String,
        count: Num,
        max: Num,
        badge: String,
        end: Visual,
        image: String,
        status: String,
        swatch: String,
        tip: String,
        progress: Num,
        shortcut: String,
        loading: bool,
        said: String,
        on_text: String,
        pick: String,
        copy: String,
        value: Strs,
        field: String,
        op: String,
        ops: Strs,
        tones: Strs,
        menu: Picks,
        fields: menu::Fields,
        placeholder: String,
        confirm: String,
        yes: String,
        no: String,
        hold: Num,
        remember: String,
        hotkey: String,
        name: String,
        many: bool,
        change: Tell,
        gone: Gone,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Chip { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

pub fn skins(look: &Look) -> Option<String> {
    let found: Vec<&str> = SKINS.into_iter().filter(|word| look.has(word)).collect();
    (!found.is_empty()).then(|| found.join(" "))
}

pub fn shape(look: &Look, paint: &str, live: bool) -> String {
    let skinned = skins(look).is_some();
    cx(&[
        CHIP,
        look.pick(SIZES),
        if look.radius.is_none() && (look.has("terminal") || look.has("sketch")) { "" } else { look.radius_or(Radius::Full).class() },
        if skinned { SKIN } else { paint },
        if live { PRESS } else { "" },
        if live { FOCUS_RING } else { "" },
        if live { look.tone().focus } else { "" },
    ])
}

fn level(paint: String) -> String {
    if paint.split_whitespace().any(|word| word == "border") { paint } else { cx(&[EVEN, &paint]) }
}

pub fn rolled<N>(text: &str) -> Part<N> {
    let size = text.chars().count();
    let digit = |(at, c): (usize, char)| match c.to_digit(10) {
        Some(value) => part("span", "inline-block h-[1lh] overflow-hidden").key(format!("d{}", size - at)).add(
            part("span", cx(&["block whitespace-pre transition-[translate] duration-500 ease-[cubic-bezier(0.2,0.9,0.3,1)] motion-reduce:transition-none", ROLL[value as usize]])).say(DIGITS),
        ),
        None => part("span", "").key(format!("s{}", size - at)).say(c.to_string()),
    };
    part("span", "inline-flex").set("aria-hidden", "true").all(text.chars().enumerate().map(digit))
}

fn counted<N>(count: f64, max: Option<Num>, last: bool) -> Vec<Part<N>> {
    let text = match max.map(Num::get).filter(|max| count > *max) {
        Some(max) => format!("{}+", grouped(max)),
        None if count.fract() == 0.0 => grouped(count),
        None => crate::kit::number(count),
    };
    vec![part("span", cx(&[COUNT, if last { TAIL } else { "" }])).add(part("span", "sr-only").say(format!(" {text}"))).add(rolled(&text))]
}

pub fn dot(color: Color) -> String {
    cx(&["size-2 rounded-full", color.tone().fill])
}

impl<N> Chip<N> {
    fn bare(self) -> Chip<()> {
        bare!(self: avatar icon label close_class text_class key href target count max badge end image status swatch tip progress shortcut loading said on_text pick copy value
            field op ops tones menu fields placeholder confirm yes no hold remember hotkey name many change gone)
    }

    fn off(&self) -> bool {
        self.look.has("disabled")
    }

    fn busy(&self) -> bool {
        self.look.has("loading") || self.loading == Some(true)
    }

    fn has_text(&self) -> String {
        crate::tw(if self.look.has("wrap") { "min-w-0 [overflow-wrap:anywhere]" } else if self.look.has("fade") { FADE } else { "truncate" }, self.text_class.as_deref())
    }

    fn painted(&self, paint: &str, live: bool) -> String {
        let look = &self.look;
        let base = cx(&[&shape(look, paint, live), if self.off() { "pointer-events-none opacity-50" } else { "" }, if look.has("pulse") { "ot-cp-pulse" } else { "" }, if look.has("shimmer") { "ot-cp-shimmer" } else { "" }]);
        let round = look.radius.map(Radius::class);
        let base = if look.has("wrap") { crate::tw(&crate::tw(&base, Some(look.pick(TALL))), round) } else { base };
        look.finish(&base)
    }

    fn lead<M>(&self) -> Option<Part<M>> {
        let look = &self.look;
        if self.busy() {
            return Some(sign("inline-flex animate-spin motion-reduce:animate-none", icons::loader_circle()));
        }
        if let Some(src) = &self.image {
            return Some(part("img", cx(&["shrink-0 object-cover", look.pick(PICTURE)])).set("src", src.clone()).set("alt", "").set("loading", "lazy"));
        }
        if let Some(who) = &self.avatar {
            let class = cx(&["relative inline-flex shrink-0 items-center justify-center overflow-hidden rounded-full font-semibold leading-none", look.pick(FACE), &calm(Color::from_text(who).tone().solid)]);
            let face = part("span", class).set("aria-hidden", "true");
            return Some(if who.contains('/') || who.contains('.') {
                face.add(part("img", "size-full object-cover").set("src", who.clone()).set("alt", "").set("loading", "lazy"))
            } else {
                face.say(initials(who))
            });
        }
        if let Some(state) = self.status.as_deref().and_then(|text| presence(text).or_else(|| presence("offline"))) {
            return Some(part("span", cx(&["inline-flex [&_svg]:!size-[0.7em]", state.color.tone().text])).add(part("span", "sr-only").say(format!("{}: ", state.say))).add(Kid::Draw(state.svg())));
        }
        if let Some(visual) = self.swatch.as_deref().and_then(picks::swatch) {
            return Some(sign("inline-flex [&_svg]:!size-[0.95em]", visual));
        }
        self.icon.clone().map(|icon| sign("inline-flex", icon))
    }

    fn title<M>(&self) -> Vec<Part<M>> {
        let Some(key) = &self.key else {
            return Vec::new();
        };
        let class = if self.look.has("split") { "-my-px self-stretch inline-flex items-center border-r border-current/20 pr-[0.65em] font-normal opacity-75" } else { "font-normal opacity-70" };
        vec![part("span", class).say(key.clone()).add(part("span", "sr-only").say(": "))]
    }

    fn words<M>(&self, words: Vec<Kid<M>>) -> Part<M> {
        let text = part("span", self.has_text());
        if self.look.has("slide") {
            return part("span", crate::tw(SLIDE, self.text_class.as_deref())).add(part("span", SLIDER).all(words));
        }
        text.all(words)
    }

    fn after<M>(&self, last: bool) -> Vec<Part<M>> {
        let mut out: Vec<Part<M>> = Vec::new();
        let ends = self.badge.is_none() && self.end.is_none() && self.shortcut.is_none() && last;
        if let Some(count) = self.count.map(Num::get).filter(|count| count.is_finite()) {
            out.extend(counted(count, self.max, ends));
        }
        if let Some(badge) = &self.badge {
            out.push(part("span", cx(&[COUNT, if self.end.is_none() && self.shortcut.is_none() && last { TAIL } else { "" }])).say(badge.clone()));
        }
        if let Some(keys) = &self.shortcut {
            out.push(part("kbd", KEYS).say(keys.clone()));
        }
        out.extend(self.end.clone().map(|end| sign("inline-flex", end)));
        out
    }

    fn under<M>(&self) -> Option<Part<M>> {
        let share = self.progress.map(Num::get).filter(|share| share.is_finite())?;
        let share = if share > 0.0 && share <= 1.0 { share * 100.0 } else { share }.clamp(0.0, 100.0);
        let fill = part("span", cx(&["block h-full bg-current/15 transition-[width] duration-500 ease-out motion-reduce:transition-none", BAR[(share / 5.0).round() as usize]]));
        Some(
            part("span", "pointer-events-none absolute inset-0 overflow-hidden rounded-[inherit]")
                .set("role", "progressbar")
                .set("aria-label", "Progress")
                .set("aria-valuemin", "0")
                .set("aria-valuemax", "100")
                .set("aria-valuenow", format!("{share:.0}"))
                .add(fill),
        )
    }

    fn cross_class(&self) -> String {
        crate::tw(&cx(&[CLOSE, FOCUS_RING, self.look.tone().focus, self.look.pick(CROSS)]), self.close_class.as_deref())
    }

    fn cross_name(&self) -> String {
        self.label.clone().unwrap_or_else(|| "Remove".into())
    }

    fn cross<M>(&self, act: Act) -> Part<M> {
        button(&self.cross_class(), act).set("aria-label", self.cross_name()).set("title", self.cross_name()).when(self.off(), "disabled", "").add(sign("inline-flex", icons::x()))
    }

    fn sheet(&self) -> Option<String> {
        let words: Vec<&str> = SKINS.into_iter().chain(["pulse", "shimmer"]).filter(|word| self.look.has(word)).collect();
        (!words.is_empty()).then(|| chip_css::light(&words, self.look.color.map(hue)))
    }

    pub fn light(mut self, closes: bool, clicks: bool) -> Part<N> {
        let kids: Vec<Kid<N>> = std::mem::take(&mut self.kids).into_iter().map(Kid::Own).collect();
        let look = &self.look;
        let hides = look.has("close") && !closes;
        let cross = closes || hides;
        let live = clicks || self.href.is_some();
        let paint = label_paint(look, look.variant_or(Variant::Soft));
        let class = self.painted(&paint, live && !cross);
        let name = if self.href.is_some() && !self.off() { "a" } else if clicks { "button" } else { "span" };
        let dress = |main: Part<N>| match name {
            "a" => {
                let blank = self.target.as_deref() == Some("_blank");
                main.put("href", self.href.clone()).put("target", self.target.clone()).when(blank, "rel", "noopener")
            }
            "button" => main.set("type", "button").when(self.off(), "disabled", ""),
            _ => main,
        };
        let inner: Vec<Part<N>> = self.lead().into_iter().chain(self.title()).chain([self.words(kids)]).chain(self.after(!cross)).collect();
        let mut root = part(if live && !cross { name } else { "span" }, class)
            .put("id", self.look.id.clone())
            .put("data-skin", skins(&self.look))
            .put("data-hue", skins(&self.look).and(self.look.color).map(|color| hue(color).into()))
            .when(self.off(), "aria-disabled", "true")
            .when(self.busy(), "aria-busy", "true")
            .all(self.under());
        if live && !cross {
            root = dress(root).all(inner);
            root.main = true;
        } else if live {
            let mut main = dress(part(name, MAIN)).all(inner);
            main.main = true;
            root = root.add(main);
        } else {
            root = root.all(inner);
            root.main = true;
        }
        if closes {
            root = root.add(self.cross(Act::Chip(Deed::Close(0))));
        } else if hides {
            let boxed = part("input", "sr-only").set("type", "checkbox").set("data-dismiss", "true").set("aria-label", self.cross_name());
            root = root.add(part("label", self.cross_class()).set("title", self.cross_name()).add(boxed).add(sign("inline-flex", icons::x())));
        }
        if let Some(tip) = &self.tip {
            root = root.set("aria-description", tip.clone()).add(part("span", TIP).set("aria-hidden", "true").say(tip.clone()));
        }
        root.all(self.sheet().map(|css| part("style", "").add(Kid::Text(css))))
    }

    pub fn start(&self) -> Vec<String> {
        if let Some(field) = &self.field {
            let clause = Clause { field: field.clone(), op: self.op.clone().unwrap_or_default(), values: self.value.clone().unwrap_or_default().0 };
            return vec![clause.to_string()];
        }
        self.value.clone().unwrap_or_default().0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Field,
    Menu,
    Toggle,
    Copy,
    Edit,
    Plain,
}

pub struct Kit {
    pub p: Chip<()>,
    id: String,
    fields: Vec<Field>,
}

impl Kit {
    pub fn new<N>(mut p: Chip<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let p = p.bare();
        let id = p.look.id_with("chip", uid);
        let own = p.field.clone().or_else(|| p.menu.is_some().then(String::new)).map(|name| Field {
            name,
            icon: p.icon.clone(),
            options: p.menu.clone().unwrap_or_default().0,
            ops: p.ops.clone().unwrap_or_default().0,
            tones: p.tones.clone().unwrap_or_default().0,
            one: !(p.look.has("multiple") || p.many == Some(true)),
            ..Field::default()
        });
        let more = p.fields.clone().unwrap_or_default().0;
        let mut fields: Vec<Field> = own.into_iter().filter(|own| own.options.is_empty() || !more.iter().any(|field| field.name == own.name)).collect();
        if fields.first().is_some_and(|own| own.options.is_empty() && more.iter().any(|field| field.name == own.name)) {
            fields.clear();
        }
        fields.extend(more);
        (Kit { p, id, fields }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn way(&self) -> Way {
        if self.p.field.is_some() {
            Way::Field
        } else if self.p.menu.is_some() {
            Way::Menu
        } else if self.has("edit") {
            Way::Edit
        } else if self.has("copy") || self.p.copy.is_some() {
            Way::Copy
        } else if self.has("toggle") || self.has("filter") || self.p.pick.is_some() || self.p.many.is_some() || self.p.on_text.is_some() {
            Way::Toggle
        } else {
            Way::Plain
        }
    }

    fn closes(&self) -> bool {
        self.has("close") || self.p.gone.is_some()
    }

    fn wait(&self) -> u32 {
        whole(self.p.hold).unwrap_or(700).clamp(200, 10_000) as u32
    }

    fn board(&self) -> Board<'_> {
        Board { fields: &self.fields, id: &self.id, live: !self.p.off(), hue: self.p.look.color.map(hue), empty: self.p.placeholder.as_deref() }
    }

    fn clauses(&self, value: &[String]) -> Vec<String> {
        if self.way() == Way::Field {
            return if value.is_empty() { self.p.start() } else { vec![value.join(",")] };
        }
        let values = if self.has("multiple") && self.p.many != Some(true) { value.iter().flat_map(|one| one.split(',')).map(str::to_string).collect() } else { value.to_vec() };
        vec![Clause { values, ..Clause::default() }.to_string()]
    }

    fn unclaused(&self, list: Vec<String>) -> Vec<String> {
        if self.way() == Way::Field { list } else { list.first().map(|text| menu::clause(text).values).unwrap_or_default() }
    }

    fn on(&self, value: &[String]) -> bool {
        match &self.p.pick {
            Some(pick) => value.contains(pick),
            None => !value.is_empty(),
        }
    }

    fn text(&self, value: &[String]) -> String {
        if self.way() == Way::Edit {
            if let Some(text) = value.first() {
                return text.clone();
            }
        }
        self.p.said.clone().unwrap_or_default()
    }

    fn put(&self, mind: &mut Mind, value: Vec<String>, deeds: &mut Deeds<Vec<String>>) {
        mind.live = true;
        deeds.tone = Some(if value.is_empty() { 440.0 } else { 660.0 });
        if let Some(tell) = &self.p.change {
            let (tell, text) = (Rc::clone(tell), value.join(","));
            deeds.call(move || tell(text));
        }
        deeds.value = Some(value);
    }

    fn turn(&self, mind: &mut Mind, value: &[String], deeds: &mut Deeds<Vec<String>>) {
        let on = self.on(value);
        if on && self.has("required") {
            return;
        }
        let key = self.p.pick.clone().unwrap_or_else(|| "on".into());
        let next = match (self.p.many == Some(true) && self.p.pick.is_some(), on) {
            (true, true) => value.iter().filter(|one| **one != key).cloned().collect(),
            (true, false) => value.iter().cloned().chain([key]).collect(),
            (false, true) => Vec::new(),
            (false, false) => vec![key],
        };
        self.put(mind, next, deeds);
    }

    fn leave(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>) {
        mind.live = true;
        mind.chip.ask = false;
        mind.chip.hold = false;
        mind.said = "Removed".into();
        deeds.tone = Some(440.0);
        if self.has("undo") {
            mind.chip.gone = true;
            mind.chip.regret = Some(mind.said.clone());
            let mark = mind.chip.next();
            deeds.later.push((REGRET, Act::Chip(Deed::Regret(mark))));
            deeds.focus = Some(format!("{}-undo", self.id));
        } else {
            self.go(mind, deeds);
        }
    }

    fn go(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>) {
        mind.chip.regret = None;
        match &self.p.gone {
            Some(gone) => {
                let gone = Rc::clone(gone);
                mind.chip.gone = false;
                deeds.call(move || gone());
            }
            None => {
                mind.chip.gone = true;
                let mark = mind.chip.next();
                deeds.later.push((LEAVE, Act::Chip(Deed::Bury(mark))));
            }
        }
    }

    fn close(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>) {
        if self.p.confirm.is_some() && !mind.chip.ask {
            mind.live = true;
            mind.chip.ask = true;
            deeds.focus = Some(format!("{}-no", self.id));
        } else {
            self.leave(mind, deeds);
        }
    }

    fn edited(&self, mind: &mut Mind, value: &[String], back: bool, deeds: &mut Deeds<Vec<String>>) {
        if let Some(text) = mind.chip.text.take() {
            let text = text.trim().to_string();
            if !text.is_empty() && text != self.text(value) {
                mind.said = format!("Changed to {text}");
                self.put(mind, vec![text], deeds);
            }
            if back {
                deeds.focus = Some(self.id.clone());
            }
        }
    }

    fn act_on(&self, mind: &mut Mind, value: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        match deed {
            Deed::Focus => deeds.focus = Some(self.id.clone()),
            Deed::Press(_) => match self.way() {
                Way::Toggle => self.turn(mind, value, deeds),
                Way::Copy => {
                    mind.live = true;
                    mind.chip.copied = true;
                    mind.said = "Copied".into();
                    let mark = mind.chip.next();
                    deeds.later.push((DONE, Act::Chip(Deed::Copied(mark))));
                    deeds.tone = Some(660.0);
                    deeds.ask = Some(Ask::Copy(self.p.copy.clone().unwrap_or_else(|| self.text(value))));
                }
                _ => {}
            },
            Deed::Copied(mark) => {
                if *mark == mind.chip.mark {
                    mind.chip.copied = false;
                    mind.said.clear();
                }
            }
            Deed::Key(_) => match press.key.as_str() {
                "Backspace" | "Delete" if self.closes() => self.close(mind, deeds),
                "Enter" | "F2" if self.way() == Way::Edit => self.act_on(mind, value, &Deed::Edit, press, deeds),
                _ => {}
            },
            Deed::Step(_) => {
                if self.closes() && matches!(press.key.as_str(), "Backspace" | "Delete") {
                    self.close(mind, deeds);
                }
            }
            Deed::Close(_) => {
                let tapped = std::mem::take(&mut mind.chip.tapped);
                if self.p.hold.is_none() || !tapped {
                    self.close(mind, deeds);
                }
            }
            Deed::Yes => self.leave(mind, deeds),
            Deed::No => {
                mind.chip.ask = false;
                deeds.focus = Some(self.id.clone());
            }
            Deed::Hold => {
                mind.live = true;
                mind.chip.hold = true;
                mind.chip.tapped = true;
                let mark = mind.chip.next();
                deeds.later.push((self.wait(), Act::Chip(Deed::Held(mark))));
            }
            Deed::Loose => {
                if mind.chip.hold {
                    mind.chip.hold = false;
                    mind.chip.next();
                }
            }
            Deed::Held(mark) => {
                if mind.chip.hold && *mark == mind.chip.mark {
                    mind.chip.tapped = false;
                    self.leave(mind, deeds);
                }
            }
            Deed::Edit => {
                mind.live = true;
                mind.chip.text = Some(self.text(value));
                deeds.ask = Some(Ask::Select(format!("{}-edit", self.id)));
            }
            Deed::EditType => mind.chip.text = Some(press.value.clone()),
            Deed::EditKey => match press.key.as_str() {
                "Enter" => self.edited(mind, value, true, deeds),
                "Escape" => {
                    mind.chip.text = None;
                    deeds.focus = Some(self.id.clone());
                }
                _ => {}
            },
            Deed::EditDone => self.edited(mind, value, false, deeds),
            Deed::Undo => {
                mind.chip.gone = false;
                mind.chip.regret = None;
                mind.chip.next();
                mind.said = "Put back".into();
                deeds.focus = Some(self.id.clone());
            }
            Deed::Regret(mark) => {
                if mind.chip.regret.is_some() && *mark == mind.chip.mark {
                    self.go(mind, deeds);
                }
            }
            Deed::Bury(mark) => mind.chip.buried = *mark == mind.chip.mark,
            _ => {
                let list = self.clauses(value);
                if let Some(next) = self.board().act(mind, &list, deed, press, deeds) {
                    self.put(mind, self.unclaused(next), deeds);
                }
            }
        }
    }

    fn pill<N>(&self, mind: &Mind, value: &[String], kids: Vec<N>) -> Part<N> {
        let (p, way) = (&self.p, self.way());
        let look = &p.look;
        let on = way == Way::Toggle && self.on(value);
        let usual = label_paint(look, look.variant_or(if way == Way::Toggle && !self.has("filter") { Variant::Solid } else { Variant::Soft }));
        let paint = if way == Way::Toggle { level(if on { usual } else { OFF.into() }) } else { usual };
        let live = way != Way::Plain && !self.closes();
        let mut class = if way == Way::Toggle && !on && skins(look).is_some() {
            look.finish(&shape(&Look { words: Vec::new(), ..look.clone() }, OFF, live))
        } else {
            p.painted(&paint, live)
        };
        let ticks = way == Way::Toggle || way == Way::Copy;
        let lead: Option<Part<N>> = p.lead();
        let bare = lead.is_none();
        if ticks && bare {
            class = crate::tw(&class, Some(TICKED));
        }
        let text = match (way, &p.on_text) {
            (Way::Edit, _) if !value.is_empty() || p.said.is_some() => p.words(vec![Kid::Text(self.text(value))]),
            (Way::Toggle, Some(other)) => {
                let rest: Vec<Kid<N>> = kids.into_iter().map(Kid::Own).collect();
                part("span", "ot-cp-two").add(part("span", "").when(on, "aria-hidden", "true").all(rest)).add(part("span", "").when(!on, "aria-hidden", "true").say(other.clone()))
            }
            _ => p.words(kids.into_iter().map(Kid::Own).collect()),
        };
        let mut inner: Vec<Part<N>> = Vec::new();
        let done = on || mind.chip.copied;
        if ticks {
            let mark = part("span", "ot-cp-tick").set("aria-hidden", "true").add(Kid::Draw(CHECK.into()));
            inner.push(match lead {
                Some(lead) => part("span", "ot-cp-lead").add(lead).add(mark),
                None => mark,
            });
        } else {
            inner.extend(lead);
        }
        inner.extend(p.title());
        inner.push(text);
        inner.extend(p.after(!self.closes()));
        if ticks && bare {
            let tick = inner.remove(0);
            inner = vec![tick, part("span", "ot-cp-shift").all(inner)];
        }
        let skin = if way == Way::Toggle && !on { None } else { skins(look) };
        let root = part(if live { "button" } else { "span" }, class)
            .key("pill")
            .put("data-hue", skin.as_ref().and(look.color).map(|color| hue(color).into()))
            .put("data-skin", skin)
            .when(done, "data-on", "true")
            .when(p.off(), "aria-disabled", "true")
            .when(p.busy(), "aria-busy", "true")
            .put("aria-description", p.tip.clone())
            .all(p.under());
        let dress = |main: Part<N>| {
            let mut main = main.set("id", self.id.clone()).set("type", "button").when(p.off(), "disabled", "").when(way == Way::Toggle, "aria-pressed", if on { "true" } else { "false" }).on("click", Act::Chip(Deed::Press(0))).on("keydown", Act::Chip(Deed::Key(0)));
            if way == Way::Edit {
                main = main.on("dblclick", Act::Chip(Deed::Edit)).put("title", p.tip.is_none().then(|| "Double-click to edit".into()));
            }
            main.main = true;
            main
        };
        let tip = p.tip.clone().map(|tip| part("span", TIP).set("aria-hidden", "true").say(tip));
        if live {
            return dress(root).all(inner).all(tip);
        }
        let cross = self.closes().then(|| {
            let cross = p.cross(Act::Chip(Deed::Close(0)));
            if p.hold.is_some() {
                let cross = cross.on("pointerdown", Act::Chip(Deed::Hold)).on("pointerup", Act::Chip(Deed::Loose)).on("pointerout", Act::Chip(Deed::Loose));
                cross.when(mind.chip.hold, "data-hold", "true").add(Kid::Draw(RING.into()))
            } else {
                cross.on("keydown", Act::Chip(Deed::Key(0)))
            }
        });
        let body = if way == Way::Plain {
            let mut body = part("span", "inline-flex min-w-0 items-center gap-[inherit]").set("id", self.id.clone()).set("tabindex", "-1").all(inner);
            body.main = true;
            body
        } else {
            dress(part("button", MAIN)).all(inner)
        };
        root.add(body).all(cross).all(tip)
    }

    fn quiet<N>(&self) -> Part<N> {
        part("span", cx(&[CHIP, self.p.look.pick(SIZES), self.p.look.radius_or(Radius::Full).class(), QUIET]))
    }

    fn small<N>(&self, name: &str, act: Deed, text: &str, sure: bool) -> Part<N> {
        button(if sure { "ot-cp-small ot-cp-sure" } else { "ot-cp-small" }, Act::Chip(act)).set("id", format!("{}-{name}", self.id)).say(text)
    }

    fn body<N>(&self, mind: &Mind, value: &[String], kids: Vec<N>) -> Part<N> {
        let (p, mood) = (&self.p, &mind.chip);
        if mood.regret.is_some() {
            let undo = self.small("undo", Deed::Undo, "Undo", false).add(Kid::Draw(RING.into()));
            return self.quiet().key("regret").add(part("span", "truncate").say("Removed")).add(undo);
        }
        if let (true, Some(question)) = (mood.ask, &p.confirm) {
            return self.quiet().key("ask").set("role", "group").set("aria-label", question.clone()).add(part("span", "truncate").say(question.clone()))
                .add(self.small("no", Deed::No, p.no.as_deref().unwrap_or("Keep"), false))
                .add(self.small("yes", Deed::Yes, p.yes.as_deref().unwrap_or("Remove"), true));
        }
        if let Some(text) = &mood.text {
            let input = part("input", "ot-cp-field").set("id", format!("{}-edit", self.id)).set("type", "text").set("form", "").set("value", text.clone())
                .set("size", text.chars().count().clamp(2, 40).to_string()).set("aria-label", "Edit").set("autocomplete", "off").set("spellcheck", "false")
                .on("input", Act::Chip(Deed::EditType)).on("keydown", Act::Chip(Deed::EditKey)).on("focusout", Act::Chip(Deed::EditDone));
            let class = p.painted(&label_paint(&p.look, p.look.variant_or(Variant::Soft)), false);
            return part("span", class).key("edit").set("data-edit", "true").all(p.lead()).add(input);
        }
        if matches!(self.way(), Way::Field | Way::Menu) {
            let list = self.clauses(value);
            let cross = self.closes().then(|| p.cross(Act::Chip(Deed::Close(0))).on("keydown", Act::Chip(Deed::Key(0))));
            let made = if self.way() == Way::Field {
                self.board().clause(mind, &list, 0, &p.look, cross)
            } else {
                let paint = label_paint(&p.look, p.look.variant_or(Variant::Soft));
                let quiet = if value.is_empty() && p.placeholder.is_none() { "" } else { "font-normal opacity-70" };
                let title = p.title().into_iter().chain(kids.into_iter().map(|kid| part("span", quiet).add(Kid::Own(kid)))).collect();
                self.board().single(mind, &list, p.painted(&paint, !self.closes()), title, cross, p.lead())
            };
            return made.key("clause");
        }
        self.pill(mind, value, kids)
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        if let Act::Chip(deed) = act {
            if !self.p.off() || matches!(deed, Deed::Regret(_) | Deed::Bury(_) | Deed::Copied(_) | Deed::Shut) {
                self.act_on(mind, value, deed, press, &mut deeds);
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let gone = mind.chip.gone && mind.chip.regret.is_none();
        let mut root = part("span", cx(&["ot-cp ot-cp-one", OUTER]))
            .put("data-hue", p.look.color.map(|color| hue(color).into()))
            .set("data-size", p.look.size.name())
            .when(mind.live, "data-live", "true")
            .when(gone, "data-gone", "true")
            .when(mind.chip.buried && gone, "hidden", "");
        if !(gone && mind.chip.buried) {
            root = root.add(self.body(mind, value, slots.kids));
        }
        if let Some(name) = &p.name {
            root = root.add(part("input", "").set("type", "hidden").set("name", name.clone()).set("value", value.join(",")));
        }
        let words: Vec<&str> = SKINS.into_iter().chain(["pulse", "shimmer"]).filter(|word| self.has(word)).collect();
        let menus = matches!(self.way(), Way::Field | Way::Menu);
        let mut hues: Vec<&'static str> = p.look.color.map(hue).into_iter().collect();
        hues.extend(self.fields.iter().flat_map(Field::hues));
        let mut css = chip_css::sheet(&[if menus { "menu" } else { "" }], &words, hues);
        if p.hold.is_some() {
            root = root.set("data-wait", self.wait().to_string());
            css.push_str(&format!(".ot-cp-one[data-wait=\"{0}\"]{{--cp-wait:{0}ms}}", self.wait()));
        }
        root.add(part("span", "ot-cp-say").set("role", "status").say(mind.said.clone())).add(part("style", "").add(Kid::Text(css)))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        let act = if matches!(self.way(), Way::Toggle | Way::Copy) { Deed::Press(0) } else { Deed::Focus };
        self.p.hotkey.iter().map(|combo| (combo.clone(), Act::Chip(act.clone()))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &Vec<String>) -> String {
        value.join("\n")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<String> {
        text.lines().filter(|line| !line.is_empty()).map(str::to_string).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

#[macro_export]
macro_rules! chip {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_chip!($o $p $a $b $o) };
    ($($t:tt)*) => { $crate::__go!(@start chip Chip; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_chip {
    ([] $p:ident $a:tt [] $o:tt) => { $crate::__chip_light!($p $a) };
    ([] $p:ident $a:tt $b:tt $o:tt) => { $crate::__chip_rich!($p $a $b $o) };
    ([(toggle) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([(filter) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([(edit) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([(copy) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([(undo) $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([on_text $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([pick $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([copy $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([field $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([menu $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([confirm $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([hold $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([remember $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([hotkey $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([name $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([{ $c:expr } $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!(@rich $($n)*) };
    ([$k:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_chip!([$($r)*] $($n)*) };
    (@rich $p:ident $a:tt $b:tt $o:tt) => { $crate::__chip_rich!($p $a $b $o) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __chip_light {
    ($p:ident [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, own: &mut ::std::vec::Vec<::otttter::Attr>, close: &mut ::std::vec::Vec<(&'static str, ::otttter::EventHandler)>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            if !part.acts.is_empty() {
                __attrs.extend(close.drain(..).map(|(_, __handler)| ::otttter::Attr { name: "click", value: ::otttter::Value::Handler(__handler) }));
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, own, close),
            }).collect();
            let __made = Node::element(part.tag, __attrs, __kids);
            match __mine {
                ::core::option::Option::Some(__mine) if !__mine.is_empty() => $crate::__pk_merge!(__made, __mine),
                _ => __made,
            }
        }
        let (mut __own, mut __close) = $crate::__pk_split!([$($a)*], ["close"]);
        let __clicks = __own.iter().any(|__attr| __attr.name == "click");
        let __closes = !__close.is_empty();
        __node($p.light(__closes, __clicks), &mut __own, &mut __close)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __chip_rich {
    ($p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__chip_rich!(@hear teller [$($o)*] $p $a $b) };
    (@hear $how:ident [] $p:ident $a:tt $b:tt) => { $crate::__chip_rich!(@go $p $a $b) };
    (@hear $how:ident [(toggle) $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear flagged [$($o)*] $($n)*) };
    (@hear $how:ident [(filter) $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear flagged [$($o)*] $($n)*) };
    (@hear $how:ident [on_text $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear flagged [$($o)*] $($n)*) };
    (@hear $how:ident [{ $c:expr } (toggle) $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear flagged [{ $c } $($o)*] $($n)*) };
    (@hear $how:ident [{ $c:expr } (filter) $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear flagged [{ $c } $($o)*] $($n)*) };
    (@hear $how:ident [{ $c:expr } on_text $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear flagged [{ $c } $($o)*] $($n)*) };
    (@hear $how:ident [{ $c:expr } $k:tt $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear $how [{ $c } $($o)*] $($n)*) };
    (@hear $how:ident [{ $c:expr }] $p:ident $a:tt $b:tt) => {{
        $p.change = ::core::option::Option::Some($crate::kit::chip::$how($c));
        $crate::__chip_rich!(@go $p $a $b)
    }};
    (@hear $how:ident [$k:tt $($o:tt)*] $($n:tt)*) => { $crate::__chip_rich!(@hear $how [$($o)*] $($n)*) };
    (@go $p:ident $a:tt [$b:expr]) => {{
        let __bound = $b;
        $p.many = ::core::option::Option::Some($crate::kit::chip::many(&__bound.get()));
        $crate::__chip_rich!(@run $p $a move || $crate::kit::chip::give(&__bound.get()), move |__new| __bound.set($crate::kit::chip::take(__new)))
    }};
    (@go $p:ident $a:tt []) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state($p.start());
        $crate::__chip_rich!(@run $p $a move || __own.get(), move |__new| __own.set(__new))
    }};
    (@run $p:ident [$($a:tt)*] $read:expr, $write:expr) => {{
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["close"]);
        if let ::core::option::Option::Some((_, __close)) = __caught.into_iter().next() {
            $p.gone = ::core::option::Option::Some(::std::rc::Rc::new(move || __close.call(::core::default::Default::default())));
        }
        if $p.said.is_none() {
            $p.said = ::core::option::Option::Some($p.kids.iter().filter_map(|__kid| if let Node::Text(__text) = __kid { ::core::option::Option::Some(__text.as_str()) } else { ::core::option::Option::None }).collect());
        }
        $crate::__tick_run!(@with $crate::kit::chip::Kit, $crate::kit::Chip<Node>, $p, $read, $write, __attrs, __chip_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __chip_ask {
    ($run:ident $ask:expr) => {
        match $ask {
            ::core::option::Option::Some($crate::kit::tick::Ask::Copy(__text)) => clipboard::write(&__text),
            ::core::option::Option::Some($crate::kit::tick::Ask::Select(__box)) => {
                timer::after(0, move || page::select(&__box));
            }
            ::core::option::Option::Some($crate::kit::tick::Ask::See(__row, __box)) => {
                timer::after(0, move || {
                    page::focus(&__row);
                    page::focus(&__box);
                });
            }
            _ => {}
        }
    };
}
