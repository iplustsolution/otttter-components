use super::keycap_css as css;
use super::sect::Run;
use super::{part, Kid, Part};
use crate::kit::entry::Tell;
use crate::kit::{cx, MUTED};
use crate::{Look, Num, Radius, Strs, Variant, Visual};

pub mod board;
mod draw;
pub mod live;
pub mod names;
pub mod sheet;

pub use live::{Deed, Kit, Mood};
pub use names::{KeyCombo, KeyHit, KeySystem};
pub use sheet::{keyrow, KeyRow, KeyRows};

use names::{coded, code, joined, KeyChord, KeyWords};

const KEYCAP: &str = "border border-stone-300 bg-gradient-to-b from-white to-stone-100 text-stone-700 shadow-[inset_0_1px_0_#fff,inset_0_-1px_0_rgba(28,25,23,0.05),0_2px_0_-0.5px_#c9c4bf,0_3px_4px_-1px_rgba(28,25,23,0.16)] dark:border-stone-950 dark:from-stone-700 dark:to-stone-800 dark:text-stone-100 dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.14),inset_0_0_0_1px_rgba(255,255,255,0.05),0_2px_0_-0.5px_#0c0a09,0_3px_5px_-1px_rgba(0,0,0,0.55)]";
const KEY_SIZES: [&str; 5] = [
    "h-5 min-w-5 px-1 text-[0.625rem]",
    "h-6 min-w-6 px-1.5 text-[0.7rem]",
    "h-7 min-w-7 px-2 text-xs",
    "h-8 min-w-8 px-2.5 text-sm",
    "h-10 min-w-10 px-3 text-base",
];
pub const SKINS: [&str; 11] = ["mac", "mech", "neon", "clay", "terminal", "typewriter", "crystal", "metal", "minimal", "inline", "pudding"];
const QUIET: [&str; 5] = ["plus", "live", "typing", "haptic", "sound"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyPairs(pub Vec<(String, String)>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyTints(pub Vec<(String, String, String)>);

impl<A: ToString, B: ToString> From<(A, B)> for KeyPairs {
    fn from((one, two): (A, B)) -> KeyPairs {
        KeyPairs(vec![(one.to_string(), two.to_string())])
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for KeyPairs {
    fn from(all: Vec<(A, B)>) -> KeyPairs {
        KeyPairs(all.into_iter().map(|(one, two)| (one.to_string(), two.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for KeyPairs {
    fn from(all: [(A, B); N]) -> KeyPairs {
        KeyPairs(all.into_iter().map(|(one, two)| (one.to_string(), two.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for KeyTints {
    fn from(all: Vec<(A, B)>) -> KeyTints {
        KeyTints(all.into_iter().map(|(keys, hue)| (String::new(), hue.to_string(), keys.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for KeyTints {
    fn from(all: [(A, B); N]) -> KeyTints {
        KeyTints(all.into_iter().map(|(keys, hue)| (String::new(), hue.to_string(), keys.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, C: ToString> From<Vec<(A, B, C)>> for KeyTints {
    fn from(all: Vec<(A, B, C)>) -> KeyTints {
        KeyTints(all.into_iter().map(|(name, hue, keys)| (name.to_string(), hue.to_string(), keys.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, C: ToString, const N: usize> From<[(A, B, C); N]> for KeyTints {
    fn from(all: [(A, B, C); N]) -> KeyTints {
        KeyTints(all.into_iter().map(|(name, hue, keys)| (name.to_string(), hue.to_string(), keys.to_string())).collect())
    }
}

props! {
    Keys [
        "plus", "mac", "mech", "neon", "clay", "terminal", "typewriter", "crystal", "metal", "minimal", "inline", "pudding",
        "symbols", "words", "wide", "bump", "press", "hover", "row", "giant", "rgb", "disabled",
        "live", "typing", "record", "practice", "auto", "strict", "haptic", "sound",
        "search", "dots", "divided", "striped", "dense", "bare", "fingers",
    ] {
        key_class: String,
        label: String,
        label_class: String,
        side: String,
        hint: String,
        tip: String,
        then: String,
        or: String,
        top: String,
        icon: Visual,
        width: Num,
        skin: String,
        system: String,
        colors: KeyTints,
        value: String,
        onpress: Run,
        hold: Num,
        timeout: Num,
        onchange: Tell,
        taken: KeyPairs,
        reset: String,
        steps: Num,
        placeholder: String,
        error: String,
        name: String,
        remember: String,
        practice: String,
        quiz: KeyPairs,
        ondone: Tell,
        onkey: Tell,
        rows: KeyRows,
        columns: Num,
        title: String,
        text: String,
        level: Num,
        empty: String,
        search: String,
        board: String,
        layout: String,
        lit: Strs,
        heat: KeyPairs,
        notes: KeyPairs,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Keys { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

pub enum KeyKid<N> {
    Text(String),
    Own(N),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Caps,
    Sheet,
    Board,
    Record,
    Quiz,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cap {
    pub code: String,
    pub raw: Option<String>,
    pub own: bool,
    pub way: usize,
    pub step: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Bit {
    Cap(Cap),
    Plus,
    Then,
    Or,
}

pub(super) fn bits_of(combo: &KeyCombo) -> Vec<Bit> {
    let mut all = Vec::new();
    for (way, steps) in combo.ways.iter().enumerate() {
        if way > 0 {
            all.push(Bit::Or);
        }
        for (step, keys) in steps.iter().enumerate() {
            if step > 0 {
                all.push(Bit::Then);
            }
            for (at, key) in keys.iter().enumerate() {
                if at > 0 {
                    all.push(Bit::Plus);
                }
                all.push(Bit::Cap(Cap { code: key.clone(), raw: None, own: false, way, step }));
            }
        }
    }
    all
}

pub fn cap_svg(name: &str, size: f64) -> String {
    let (line, fill) = names::shape(name).unwrap_or(("", ""));
    let full = if fill.is_empty() { String::new() } else { format!("<path d=\"{fill}\" fill=\"currentColor\"/>") };
    format!("<g class=\"ot-kc-sign\" transform=\"translate({0} {0}) scale({1})\"><path d=\"{line}\"/>{full}</g>", -size / 2.0, size / 24.0)
}

impl<N> Keys<N> {
    pub fn root_class(&self) -> String {
        self.look.finish("inline-flex flex-wrap items-center gap-1 align-middle font-sans")
    }

    pub fn key_classes(&self) -> String {
        let paint = match self.look.variant {
            None | Some(Variant::Raised) if self.look.color.is_none() => KEYCAP.to_string(),
            None => Variant::Raised.paint(self.look.tone()),
            Some(variant) => variant.paint(self.look.tone()),
        };
        crate::tw(
            &cx(&["inline-flex items-center justify-center font-sans font-semibold leading-none whitespace-nowrap", self.look.pick(KEY_SIZES), self.look.radius_or(Radius::Md).class(), &paint]),
            self.key_class.as_deref(),
        )
    }

    fn strip(self) -> Keys<()> {
        bare!(self: key_class label label_class side hint tip then or top icon width skin system colors value onpress hold timeout onchange taken reset steps placeholder error name remember
            practice quiz ondone onkey rows columns title text level empty search board layout lit heat notes)
    }

    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub(super) fn off(&self) -> bool {
        self.has("disabled")
    }

    pub(super) fn skin(&self) -> Option<&'static str> {
        let named = self.skin.as_deref().and_then(|name| SKINS.into_iter().find(|known| *known == name.trim()));
        named.or_else(|| SKINS.into_iter().find(|name| self.has(name)))
    }

    pub(super) fn wording(&self) -> KeyWords {
        match (self.has("symbols"), self.has("words")) {
            (true, _) => KeyWords::Symbols,
            (_, true) => KeyWords::Words,
            _ => KeyWords::Auto,
        }
    }

    pub(super) fn fixed(&self) -> KeySystem {
        self.system.as_deref().map_or(KeySystem::Unknown, KeySystem::read)
    }

    pub(super) fn mode(&self) -> Mode {
        if self.has("record") {
            Mode::Record
        } else if self.quiz.is_some() {
            Mode::Quiz
        } else if self.board.is_some() {
            Mode::Board
        } else if self.rows.is_some() {
            Mode::Sheet
        } else {
            Mode::Caps
        }
    }

    pub fn listens(&self) -> bool {
        !self.off() && (["live", "practice"].into_iter().any(|word| self.has(word)) || self.onpress.is_some() || self.onkey.is_some() || self.quiz.is_some() || self.practice.is_some())
    }
}

impl Keys<()> {
    pub(super) fn bits(&self, kids: &[Option<String>]) -> Vec<Bit> {
        let mut all = Vec::new();
        for (at, kid) in kids.iter().enumerate() {
            if at > 0 {
                all.push(Bit::Plus);
            }
            match kid {
                Some(text) if joined(text) || coded(text) => all.extend(bits_of(&KeyCombo::read(text))),
                Some(text) => all.push(Bit::Cap(Cap { code: code(text), raw: Some(text.clone()), own: false, way: 0, step: 0 })),
                None => all.push(Bit::Cap(Cap { code: String::new(), raw: None, own: true, way: 0, step: 0 })),
            }
        }
        all
    }

    pub(super) fn combo(&self, kids: &[Option<String>]) -> KeyCombo {
        match kids {
            [Some(text)] => KeyCombo::read(text),
            _ => {
                let keys: KeyChord = kids.iter().flatten().flat_map(|text| if joined(text) { KeyCombo::read(text).ways.concat().concat() } else { vec![code(text)] }).collect();
                KeyCombo { ways: if keys.is_empty() { Vec::new() } else { vec![vec![keys]] } }
            }
        }
    }

    fn is_plain(&self, bits: &[Bit]) -> bool {
        let look = &self.look;
        look.words.iter().all(|word| QUIET.contains(word))
            && [&self.label, &self.hint, &self.tip, &self.top, &self.skin, &self.system, &self.board].into_iter().all(Option::is_none)
            && self.icon.is_none()
            && self.width.is_none()
            && self.colors.is_none()
            && self.rows.is_none()
            && bits.iter().all(|bit| match bit {
                Bit::Cap(cap) => cap.raw.as_deref().map_or(cap.own, |raw| raw != "mod"),
                other => *other == Bit::Plus,
            })
    }

    pub(super) fn vars(&self) -> &'static str {
        const DAY: &str = "[--kc-p:#fff] [--kc-m:#1c1917] [--kc-day:1] dark:[--kc-p:#1c1917] dark:[--kc-m:#fafaf9] dark:[--kc-day:0]";
        const NIGHT: &str = "[--kc-p:#0c0a12] [--kc-m:#fafaf9] [--kc-day:0]";
        match self.skin() {
            Some("neon" | "terminal") => NIGHT,
            _ => DAY,
        }
    }

    pub(super) fn root<N>(&self, tag: &'static str, class: &str) -> Part<N> {
        let look: &Look = &self.look;
        let mut root = part(tag, look.finish(&cx(&["ot-kc", class, self.vars()])))
            .set("data-size", if self.has("giant") { "giant" } else { look.size.name() })
            .put("id", look.id.clone())
            .put("data-skin", self.skin().map(Into::into))
            .put("data-hue", look.color.map(|color| crate::kit::many_css::hue(color).to_string()))
            .put("data-round", look.radius.map(|radius| radius.name().to_string()));
        for word in ["press", "hover", "row", "rgb"] {
            root = root.when(self.has(word), match word {
                "press" => "data-press",
                "hover" => "data-hover",
                "row" => "data-row",
                _ => "data-rgb",
            }, "");
        }
        root = root.when(look.variant == Some(Variant::Glow), "data-glow", "").when(self.off(), "data-off", "");
        root.main = true;
        root
    }
}

pub fn light<N>(p: Keys<N>, kids: Vec<KeyKid<N>>) -> Part<N> {
    let (texts, own) = sort(kids);
    let p = p.strip();
    let bits = p.bits(&texts);
    if p.mode() == Mode::Caps && p.is_plain(&bits) {
        return simple(&p, bits, own);
    }
    let kit = Kit::new(p, texts, "");
    kit.draw(&Mood::default(), "", own, false)
}

fn sort<N>(kids: Vec<KeyKid<N>>) -> (Vec<Option<String>>, Vec<N>) {
    let mut own = Vec::new();
    let texts = kids
        .into_iter()
        .map(|kid| match kid {
            KeyKid::Text(text) => Some(text),
            KeyKid::Own(node) => {
                own.push(node);
                None
            }
        })
        .collect();
    (texts, own)
}

fn simple<N>(p: &Keys<()>, bits: Vec<Bit>, own: Vec<N>) -> Part<N> {
    let class = p.key_classes();
    let mut own = own.into_iter();
    let mut root = part("kbd", p.root_class()).put("id", p.look.id.clone());
    root.main = true;
    for bit in bits {
        match bit {
            Bit::Cap(cap) => root = root.add(part("kbd", class.clone()).all(cap.raw.map(Kid::Text).or_else(|| own.next().map(Kid::Own)))),
            _ if p.has("plus") => root = root.add(part("span", cx(&["text-xs", MUTED])).set("aria-hidden", "true").add(Kid::Text("+".into()))),
            _ => {}
        }
    }
    root
}

pub fn kit<N>(p: Keys<N>, kids: Vec<KeyKid<N>>, uid: &str) -> (Kit, Vec<N>) {
    let (texts, own) = sort(kids);
    (Kit::new(p.strip(), texts, uid), own)
}

pub fn dress<N>(root: Part<N>, more: &str) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    found.sort_unstable();
    found.dedup();
    root.add(part("style", "").add(Kid::Text(css::sheet(&found) + more)))
}

fn collect<N>(root: &Part<N>, found: &mut Vec<String>) {
    if root.main && root.tag == "button" {
        found.push("ot-kc-button".into());
    }
    for (name, value) in &root.attrs {
        match *name {
            "class" => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-kc")).map(String::from)),
            "data-skin" | "data-hue" | "data-w" | "data-plan" | "data-size" => found.push(format!("{}-{value}", name.trim_start_matches("data-"))),
            "data-heat" | "data-press" | "data-rgb" | "data-glow" | "data-row" | "data-hover" | "data-bump" | "data-off" => found.push((*name).into()),
            _ => {}
        }
    }
    for kid in &root.kids {
        match kid {
            Kid::Part(inner) => collect(inner, found),
            Kid::Draw(svg) if svg.contains("ot-kc-pad") => found.push("ot-kc-pad".into()),
            _ => {}
        }
    }
}

#[macro_export]
macro_rules! keys {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_keys!([$($o)*] [$($b)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start keys Keys; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_keys {
    ([] [] $p:ident $a:tt) => { $crate::__keys_light!($p $a) };
    ([] $b:tt $p:ident $a:tt) => { $crate::__keys_rich!($b $p $a) };
    ([(live) $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([(record) $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([(practice) $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([(auto) $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([search $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([practice $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([quiz $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([onpress $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([onkey $($o:tt)*] $($n:tt)*) => { $crate::__keys_rich!($($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_keys!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __keys_sort {
    ($p:ident) => {
        ::std::mem::take(&mut $p.kids)
            .into_iter()
            .map(|__kid| match __kid {
                Node::Text(__text) => $crate::kit::keycap::KeyKid::Text(__text),
                __own => $crate::kit::keycap::KeyKid::Own(__own),
            })
            .collect::<::std::vec::Vec<_>>()
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __keys_light {
    ($p:ident [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, own),
            }).collect();
            let __made = Node::element(part.tag, __attrs, __kids);
            match __mine {
                ::core::option::Option::Some(__mine) => $crate::__pk_merge!(__made, __mine),
                ::core::option::Option::None => __made,
            }
        }
        let __kids = $crate::__keys_sort!($p);
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($crate::kit::keycap::light($p, __kids), &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __keys_rich {
    ([] $p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state($p.value.clone().unwrap_or_default());
        $crate::__keys_rich!([__own] $p $a)
    }};
    ([$b:expr] $p:ident [$($a:tt)*]) => {{
        struct __Run {
            kit: $crate::kit::keycap::Kit,
            mood: State<$crate::kit::keycap::Mood>,
            value: State<::std::string::String>,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::keycap::Deed, hit: &$crate::kit::keycap::KeyHit) {
            let (__before, __value) = (run.mood.get(), run.value.get());
            let mut __mood = __before.clone();
            let __deeds = run.kit.act(&mut __mood, &__value, deed, hit);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__new) = __deeds.value.filter(|__new| *__new != __value) {
                run.value.set(__new);
            }
            if let ::core::option::Option::Some(__tone) = __deeds.tone {
                let (__haptic, __sound) = run.kit.feels();
                if __haptic {
                    vibrate::pulse(12);
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: __tone, milliseconds: 28, volume: 0.06, ..::core::default::Default::default() });
                }
            }
            for __call in __deeds.calls {
                __call();
            }
            if let ::core::option::Option::Some(__focus) = __deeds.focus {
                timer::after(0, move || page::focus(&__focus));
            }
            for (__wait, __act) in __deeds.later {
                if let $crate::kit::tick::Act::Keys(__deed) = __act {
                    let __later = ::std::rc::Rc::clone(run);
                    timer::after(__wait, move || __go(&__later, &__deed, &::core::default::Default::default()));
                }
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Keys(__deed) = __act {
                    let __mine = ::std::rc::Rc::clone(run);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __go(&__mine, &__deed, &$crate::kit::keycap::KeyHit { key: __e.key, code: __e.code, alt: __e.alt, ctrl: __e.ctrl, meta: __e.meta, shift: __e.shift, again: __e.repeat, text: __e.value, now: time::now() });
                    })) });
                }
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(mut p: $crate::kit::Keys<Node>, value: State<::std::string::String>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood: State<$crate::kit::keycap::Mood> = state(::core::default::Default::default());
            let __latest = keep(::core::option::Option::<::std::rc::Rc<__Run>>::None);
            let (__listens, __store) = (p.listens(), p.remember.take());
            let __kids = $crate::__keys_sort!(p);
            let (__kit, __slots) = $crate::kit::keycap::kit(p, __kids, &__uid);
            let __part = __kit.draw(&__mood.get(), &value.get(), __slots, true);
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, value });
            __latest.set(::core::option::Option::Some(::std::rc::Rc::clone(&__run)));
            effect_with_cleanup(__listens, move || {
                let __system = $crate::kit::keycap::Deed::System(device::platform());
                timer::after(0, move || if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &__system, &::core::default::Default::default());
                });
                let __watch = __listens.then(|| window::watch_keys(move |__key| if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &$crate::kit::keycap::Deed::Heard, &$crate::kit::keycap::KeyHit { key: __key.key, code: __key.code, alt: __key.alt, ctrl: __key.ctrl, meta: __key.meta, shift: __key.shift, again: __key.repeat, text: ::std::string::String::new(), now: time::now() });
                }));
                move || if let ::core::option::Option::Some(__watch) = __watch {
                    __watch.stop();
                }
            });
            let (__now, __read) = (value.get(), keep(false));
            effect((__store.clone(), __now.clone()), move || if let ::core::option::Option::Some(__name) = __store {
                if __read.get() {
                    storage::local::set(&__name, &__now);
                } else {
                    __read.set(true);
                    if let ::core::option::Option::Some(__kept) = storage::local::get(&__name) {
                        value.set(__kept);
                    }
                }
            });
            __node(__part, &__run, &mut own)
        }
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __draw($p, $b, __attrs)
    }};
}
