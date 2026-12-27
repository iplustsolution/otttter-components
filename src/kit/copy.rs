use crate::kit::button::{Bit, Btn};
use crate::kit::toggle::{button_with, layers, marks, sheet, tinted, turn};
use crate::kit::{cx, fx, FOCUS_RING};
use crate::{Color, Num, Strs, Variant, Visual};

const COPIED: &str = "data-[copied=true]:text-emerald-700 dark:data-[copied=true]:text-emerald-400 [&_svg]:transition [&_svg]:duration-300 [&_svg]:ease-[cubic-bezier(.34,1.56,.64,1)] motion-safe:data-[copied=true]:[&_svg]:starting:scale-0";
const DONE: &str = "data-[phase=done]:text-emerald-700 dark:data-[phase=done]:text-emerald-400";
const TINT: &str = "bg-emerald-700";
const WHEN: &str = "[data-phase=done]";
const BOX: &str = "ot-copy relative isolate flex w-full min-w-0 max-w-full border border-stone-900/10 bg-stone-50 font-mono text-stone-800 shadow-xs dark:border-white/10 dark:bg-white/[0.04] dark:text-stone-200";
const TERMINAL: &str = "border-stone-800 bg-stone-950 text-stone-100 shadow-xl dark:border-white/15 dark:bg-black dark:text-stone-100";
const GLASS: &str = "border-white/50 bg-white/45 shadow-[inset_0_1px_0_rgba(255,255,255,0.7),0_12px_32px_-12px_rgba(0,0,0,0.35)] backdrop-blur-xl dark:border-white/15 dark:bg-white/[0.07]";
const HEAD: &str = "flex min-w-0 items-center gap-3 border-b border-current/10 py-1.5 pl-3.5 pr-1.5 font-sans text-xs font-medium";
const TAB: &str = "relative cursor-pointer rounded-md px-2 py-1.5 opacity-70 transition after:absolute after:inset-x-2 after:-bottom-1.5 after:h-0.5 after:origin-left after:scale-x-0 after:rounded-full after:bg-current after:transition-transform after:duration-300 hover:opacity-100 focus-visible:outline-2 data-[on=true]:opacity-100 data-[on=true]:after:scale-x-100";
const TOOL: &str = "relative grid size-8 shrink-0 cursor-pointer place-items-center rounded-lg text-stone-600 transition hover:bg-stone-900/[0.06] hover:text-stone-900 active:scale-95 dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white [&_svg]:size-4";
const DARK_TOOL: &str = "text-stone-300 hover:bg-white/10 hover:text-white";
const BOXED: &str = "@keyframes ot-c-even{from{opacity:0;translate:0 .5em}}@keyframes ot-c-odd{from{opacity:0;translate:0 .5em}}@keyframes ot-c-flash{from{background-position:150% 0}to{background-position:-50% 0}}\
.ot-copy::after{content:\"\";position:absolute;inset:0;border-radius:inherit;pointer-events:none;background:linear-gradient(105deg,transparent 40%,color-mix(in oklab,#10b981 38%,transparent) 50%,transparent 60%) 150% 0/250% 100% no-repeat}\
.ot-dots{display:inline-flex;gap:.4rem}.ot-dots::before,.ot-dots::after,.ot-dots>i{content:\"\";width:.7rem;height:.7rem;border-radius:50%;background:#ff5f57}.ot-dots>i{background:#febc2e}.ot-dots::after{background:#28c840}\
@media(prefers-reduced-motion:no-preference){.ot-copy[data-phase=done]::after{animation:ot-c-flash .9s ease-out}.ot-rows[data-tab=even]>*{animation:ot-c-even .3s ease-out}.ot-rows[data-tab=odd]>*{animation:ot-c-odd .3s ease-out}}";

props! {
    CopyBtn [
        "icon_only", "inline", "full", "disabled", "secret", "block", "numbers", "terminal", "whole", "bubble",
        "wrap", "stacked", "expand", "caps", "lift", "shine", "touch", "phone_full", "once",
        "ripple", "spotlight", "tilt", "magnetic", "beam", "aurora", "pulse", "shimmer", "neon", "burst", "roll", "liquid", "sparkle", "jelly", "glitch", "appear",
        "sweep", "rise", "wipe", "trace", "halo", "party", "led", "line",
        "haptic", "sound", "online", "no_double",
    ] {
        text: String,
        label: String,
        done: String,
        failed: String,
        icon: Visual,
        code_class: String,
        button_class: String,
        link: String,
        names: Strs,
        texts: Strs,
        prompt: String,
        title: String,
        tail: Num,
        download: String,
        remember: String,
        sub: String,
        picture: String,
        badge: Num,
        tip: String,
        keys: String,
        motion: String,
        on_motion: String,
        hotkey: String,
        hold: Num,
        confirm: String,
        cooldown: Num,
    }
}

pub fn mask(text: &str, tail: usize) -> String {
    let count = text.chars().count();
    let shown = tail.min(count.saturating_sub(4));
    let end: String = text.chars().skip(count - shown).collect();
    format!("{}{end}", "•".repeat((count - shown).min(24)))
}

impl<N> CopyBtn<N> {
    pub fn button_label(&self) -> String {
        self.label.clone().unwrap_or_else(|| if self.link.is_some() { "Copy link".into() } else { "Copy".into() })
    }

    pub fn done_label(&self) -> String {
        self.done.clone().unwrap_or_else(|| "Copied".into())
    }

    pub fn class(&self) -> String {
        button_with(&self.look, Variant::Outline, self.look.has("icon_only"), &[COPIED])
    }

    pub fn box_classes(&self) -> String {
        let look = &self.look;
        look.finish(&cx(&[
            "flex w-full min-w-0 max-w-full items-center gap-2 rounded-xl border border-stone-900/10 bg-stone-50 py-1.5 pl-3.5 pr-1.5 font-mono text-stone-800 shadow-xs dark:border-white/10 dark:bg-white/[0.04] dark:text-stone-200",
            self.text_size(),
        ]))
    }

    fn text_size(&self) -> &'static str {
        self.look.pick(["text-xs", "text-xs", "text-sm", "text-sm", "text-base"])
    }

    pub fn code_classes(&self) -> String {
        crate::tw("min-w-0 flex-1 overflow-x-auto whitespace-nowrap py-1 [scrollbar-width:none]", self.code_class.as_deref())
    }

    pub fn small_button(&self) -> String {
        crate::tw(
            &cx(&[
                "grid size-8 shrink-0 cursor-pointer place-items-center rounded-lg text-stone-500 transition hover:bg-stone-900/[0.06] hover:text-stone-900 active:scale-95 dark:text-stone-400 dark:hover:bg-white/10 dark:hover:text-white [&_svg]:size-4",
                COPIED,
                FOCUS_RING,
                self.look.tone().focus,
            ]),
            self.button_class.as_deref(),
        )
    }

    pub fn marks(&self) -> Option<String> {
        let names = marks(&self.look);
        (!names.is_empty()).then(|| names.join(" "))
    }

    pub fn turns(&self) -> Option<&'static str> {
        turn(self.on_motion.as_deref(), WHEN).map(|(name, _)| name)
    }

    pub fn sheet(&self) -> Option<String> {
        let all = sheet(&marks(&self.look), WHEN) + &turn(self.on_motion.as_deref(), WHEN).map(|(_, css)| css).unwrap_or_default();
        (!all.is_empty()).then_some(all)
    }

    pub fn layers(&self) -> Vec<Bit> {
        let mut bits = layers(&marks(&self.look), Color::Success.tone(), TINT, false);
        bits.extend(self.said());
        bits
    }

    pub fn said(&self) -> Option<Bit> {
        self.look.has("bubble").then(|| Bit { text: Some(self.done_label()), ..Bit::hidden("ot-said") })
    }

    pub fn button(&mut self) -> Btn<N>
    where
        N: From<String>,
    {
        let mut look = self.look.clone();
        look.id = self.look.id.take();
        let done = if tinted(&look) { "data-[phase=done]:text-white dark:data-[phase=done]:text-white" } else { DONE };
        look.class = Some(crate::tw(done, self.look.class.as_deref()));
        look.variant = Some(look.variant_or(Variant::Outline));
        look.words.retain(|word| Btn::<N>::WORDS.contains(word));
        let only = self.look.has("icon_only");
        if only {
            look.words.push("square_icon");
        }
        if self.link.is_some() {
            look.words.push("address");
        }
        let words = self.button_label();
        Btn {
            look,
            kids: if only { Vec::new() } else { vec![N::from(words.clone())] },
            title: only.then(|| words.clone()).filter(|_| self.tip.is_none()),
            label: only.then_some(words),
            icon: Some(self.icon.take().unwrap_or_else(|| if self.link.is_some() { crate::icons::link().into() } else { crate::icons::copy().into() })),
            copy: self.link.take().or_else(|| self.text.take()).or_else(|| Some(String::new())),
            done_text: Some(self.done_label()),
            failed_text: self.failed.take(),
            sub: self.sub.take(),
            picture: self.picture.take(),
            badge: self.badge.take(),
            tip: self.tip.take(),
            keys: self.keys.take(),
            motion: self.motion.take(),
            hotkey: self.hotkey.take(),
            hold: self.hold.take(),
            confirm: self.confirm.take(),
            cooldown: self.cooldown.take(),
            ..Btn::default()
        }
    }

    pub fn entries(&mut self) -> Vec<(String, String)> {
        let names = self.names.take().unwrap_or_default();
        let texts = self.texts.take().unwrap_or_default();
        if texts.is_empty() {
            let text = self.link.clone().or_else(|| self.text.take()).unwrap_or_default();
            return vec![(String::new(), text)];
        }
        texts.0.into_iter().enumerate().map(|(at, text)| (names.get(at).map_or_else(|| format!("{}", at + 1), str::to_string), text)).collect()
    }

    pub fn shown(&self, text: &str, seen: bool) -> Vec<String> {
        if self.look.has("secret") && !seen {
            return vec![mask(text, self.tail.map_or(0, |tail| tail.get().max(0.0) as usize))];
        }
        if text.is_empty() && self.link.is_some() {
            return vec!["This page".into()];
        }
        text.lines().map(str::to_string).collect()
    }

    pub fn tall(&self, tabs: usize) -> bool {
        tabs > 1 || self.title.is_some() || ["block", "terminal", "numbers"].iter().any(|word| self.look.has(word))
    }

    pub fn shell(&self, tall: bool) -> String {
        let look = &self.look;
        let extra = cx(&[
            if tall { "flex-col rounded-2xl" } else { "items-center gap-2 rounded-xl py-1.5 pl-3.5 pr-1.5" },
            if look.has("terminal") { TERMINAL } else if look.variant == Some(Variant::Glass) { GLASS } else { "" },
            self.text_size(),
        ]);
        look.finish(&crate::tw(BOX, Some(&extra)))
    }

    pub fn head_class(&self) -> &'static str {
        HEAD
    }

    pub fn tab_class(&self) -> &'static str {
        TAB
    }

    pub fn body_class(&self, tall: bool) -> String {
        let base = cx(&["ot-rows min-w-0 flex-1 overflow-x-auto [scrollbar-width:thin]", if tall { "w-full px-3.5 py-3 leading-6" } else { "py-1 [scrollbar-width:none]" }, if self.look.has("whole") { "cursor-copy" } else { "" }]);
        crate::tw(&base, self.code_class.as_deref())
    }

    pub fn row_class(&self) -> &'static str {
        if self.look.has("wrap") { "flex whitespace-pre-wrap break-words" } else { "flex w-max whitespace-pre" }
    }

    pub fn tool_class(&self, copies: bool) -> String {
        let base = cx(&[TOOL, FOCUS_RING, self.look.tone().focus]);
        let base = crate::tw(&base, self.look.has("terminal").then_some(DARK_TOOL));
        let done = if self.look.has("terminal") { "data-[copied=true]:text-emerald-400 motion-safe:data-[copied=true]:[&_svg]:starting:scale-0" } else { COPIED };
        if copies { crate::tw(&cx(&[&base, done]), self.button_class.as_deref()) } else { base }
    }

    pub fn box_css(&self) -> String {
        let beam = if self.look.has("beam") { fx::css(&["beam"]).unwrap_or_default() } else { String::new() };
        format!("{BOXED}{beam}{}", self.sheet().unwrap_or_default())
    }

    pub fn box_layers(&self) -> Vec<Bit> {
        let mut bits = layers(&marks(&self.look), Color::Success.tone(), "bg-emerald-600/20", false);
        if self.look.has("beam") {
            bits.push(Bit::hidden("ot-l ot-beam"));
        }
        bits
    }
}

#[macro_export]
macro_rules! copybtn {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh!($o plain __copybtn $p $a $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start copybtn CopyBtn; text: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start copybtn CopyBtn; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __copybtn {
    (@plain $p:ident $a:tt $o:tt) => { $crate::__copybtn!(@sort $o simple $p $a) };
    (@rich $p:ident $a:tt $o:tt) => { $crate::__copybtn!(@sort $o button $p $a) };
    (@smart $p:ident $a:tt $o:tt) => { $crate::__copybtn!(@sort $o button $p $a) };
    (@sort [] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@$how $p $a) };
    (@sort [inline $($o:tt)*] button $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [texts $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [prompt $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [title $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [download $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [secret $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [block $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [numbers $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [terminal $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [whole $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@boxed $p $a) };
    (@sort [$light:tt $($o:tt)*] $how:ident $p:ident $a:tt) => { $crate::__copybtn!(@sort [$($o)*] $how $p $a) };
    (@simple $p:ident [$($a:tt)*]) => {{
        let __copier = copier();
        let __done = __copier.copied();
        let __text = $p.text.take().unwrap_or_default();
        let __words = if __done { $p.done_label() } else { $p.button_label() };
        let __icon: Node = if __done {
            markup($crate::icons::check().to_string())
        } else {
            $crate::__vis!($p.icon.take().unwrap_or_else(|| $crate::icons::copy().into()))
        };
        let __icon = span![class: "inline-flex", aria-hidden: "true", __icon];
        let __status = span![class: "sr-only", role: "status", aria-live: "polite", __done.then(|| $p.done_label())];
        let __off = $p.look.has("disabled");
        if $p.look.has("inline") {
            let __clip = __text.clone();
            div![class: $p.box_classes(), id: $p.look.id.take(),
                code![class: $p.code_classes(), __text],
                $crate::__arm!(button![class: $p.small_button(), "type": "button", data-copied: __done.to_string(), aria-label: __words.clone(), "title": __words,
                    disabled: __off, onclick: move |_| __copier.copy(&__clip), __icon]; $($a)*),
                __status,
            ]
        } else {
            let __only = $p.look.has("icon_only");
            $crate::__arm!(button![
                class: $p.class(), "type": "button", data-copied: __done.to_string(), disabled: __off, id: $p.look.id.take(),
                aria-label: __only.then(|| __words.clone()), "title": __only.then(|| __words.clone()),
                onclick: move |_| __copier.copy(&__text),
                __icon,
                (!__only).then(|| span![class: "truncate", __words]),
                __status,
            ]; $($a)*)
        }
    }};
    (@button $p:ident [$($a:tt)*]) => {{
        let (__marks, __turns, __css, __layers) = ($p.marks(), $p.turns(), $p.sheet(), $p.layers());
        let mut __q: $crate::kit::Btn<Node> = $p.button();
        let mut __node: Node = $crate::__press!(__q false [data-toggle: __marks, data-turn: __turns, $($a)*] []);
        if let Node::Element { children: __inside, .. } = &mut __node {
            __inside.extend(__css.map(|__css| tag!("style", __css)));
            __inside.extend($crate::__bits!(__layers));
        }
        __node
    }};
    (@boxed $p:ident [$($a:tt)*]) => {{
        let __copier = copier();
        let (__tab, __eye) = (state(0usize), state(false));
        let __go_now = keep(::core::option::Option::<::std::rc::Rc<dyn Fn()>>::None);
        let __all = $p.entries();
        let __count = __all.len();
        let __at = __tab.get().min(__count - 1);
        let (__done, __seen, __off) = (__copier.copied(), __eye.get(), $p.look.has("disabled"));
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let __read = keep(false);
            effect(__at, move || {
                if __read.get() {
                    return storage::local::set(&__name, &__at.to_string());
                }
                __read.set(true);
                if let ::core::option::Option::Some(__kept) = storage::local::get(&__name).and_then(|__text| __text.parse::<usize>().ok()) {
                    if __kept < __count && __kept != __at {
                        __tab.set(__kept);
                    }
                }
            });
        }
        let __text = __all[__at].1.clone();
        let __lines = $p.shown(&__text, __seen);
        let (__here, __haptic, __sound, __clip) = ($p.link.is_some(), $p.look.has("haptic"), $p.look.has("sound"), __text.clone());
        let __go: ::std::rc::Rc<dyn Fn()> = ::std::rc::Rc::new(move || {
            if __off {
                return;
            }
            if __haptic {
                vibrate::pulse(12);
            }
            if __sound {
                audio::play(&audio::Tone { frequency: 660.0, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
            }
            if __here {
                __copier.copy(&$crate::kit::press::absolute(&navigate::href(), &__clip));
            } else {
                __copier.copy(&__clip);
            }
        });
        __go_now.set(::core::option::Option::Some(::std::rc::Rc::clone(&__go)));
        if let ::core::option::Option::Some(__keys) = $p.hotkey.take() {
            hotkey(&__keys, move || if let ::core::option::Option::Some(__go) = __go_now.get() { __go() });
        }
        let __words = if __done { $p.done_label() } else { $p.button_label() };
        let __icon: Node = if __done {
            markup($crate::icons::check().to_string())
        } else {
            $crate::__vis!($p.icon.take().unwrap_or_else(|| $crate::icons::copy().into()))
        };
        let __tall = $p.tall(__count);
        let __press = ::std::rc::Rc::clone(&__go);
        let __hides = $p.look.has("secret");
        let __tools: ::std::vec::Vec<Node> = ::std::vec![
            __hides.then(|| button![class: $p.tool_class(false), "type": "button", aria-label: "Show the text", "title": if __seen { "Hide" } else { "Show" }, aria-pressed: __seen.to_string(),
                onclick: move |_| __eye.flip(), markup(if __seen { $crate::icons::eye_off().to_string() } else { $crate::icons::eye().to_string() })]).into(),
            $p.download.take().map(|__file| button![class: $p.tool_class(false), "type": "button", aria-label: ::std::format!("Download {__file}"), "title": ::std::format!("Download {__file}"),
                disabled: __off, onclick: move |_| download::file(&__file, &__text), markup($crate::icons::download().to_string())]).into(),
            $crate::__arm!(button![class: $p.tool_class(true), "type": "button", data-copied: __done.to_string(), data-phase: __done.then_some("done"), data-toggle: $p.look.has("bubble").then_some("bubble"),
                aria-label: __words.clone(), "title": __words, disabled: __off, onclick: move |_| __press(),
                span![class: "inline-flex", aria-hidden: "true", __icon], $crate::__bits!($p.said())]; $($a)*),
        ];
        let __prompt = $p.prompt.take();
        let __numbers = $p.look.has("numbers");
        let __rows: ::std::vec::Vec<Node> = __lines.into_iter().enumerate().map(|(__line, __words)| span![class: $p.row_class(),
            __numbers.then(|| span![class: "mr-4 w-5 shrink-0 select-none text-right opacity-60", aria-hidden: "true", (__line + 1).to_string()]),
            __prompt.clone().map(|__sign| span![class: "mr-2.5 shrink-0 select-none font-semibold opacity-60", aria-hidden: "true", __sign]),
            span![if __words.is_empty() { " ".to_string() } else { __words }],
        ]).collect();
        let __whole = $p.look.has("whole");
        let __body = code![class: $p.body_class(__tall), data-tab: (__count > 1).then_some(if __at % 2 == 0 { "even" } else { "odd" }), onclick: move |_| if __whole { __go() }, __rows];
        let __status = span![class: "sr-only", role: "status", aria-live: "polite", __done.then(|| $p.done_label())];
        let __title = $p.title.take();
        let __shell = $p.shell(__tall);
        let (__marks, __turns, __css, __layers) = ($p.marks(), $p.turns(), $p.box_css(), $p.box_layers());
        let __inside: ::std::vec::Vec<Node> = if __tall {
            let __tabs: ::std::vec::Vec<Node> = if __count > 1 {
                __all.iter().enumerate().map(|(__mine, (__name, _))| button![class: $p.tab_class(), "type": "button", aria-pressed: (__mine == __at).to_string(), data-on: (__mine == __at).to_string(),
                    onclick: move |_| __tab.set(__mine), __name.clone()]).collect()
            } else {
                ::std::vec::Vec::new()
            };
            ::std::vec![
                div![class: $p.head_class(),
                    $p.look.has("terminal").then(|| span![class: "ot-dots", aria-hidden: "true", tag!("i")]),
                    __title.clone().map(|__title| span![class: "truncate", __title]),
                    (!__tabs.is_empty()).then(|| div![class: "flex min-w-0 items-center gap-1 overflow-x-auto [scrollbar-width:none] [&>*]:shrink-0", role: "group", aria-label: __title.unwrap_or_else(|| "Choose".into()), __tabs]),
                    span![class: "ml-auto flex shrink-0 items-center", __tools],
                ],
                pre![class: "m-0 flex min-w-0 max-w-full bg-transparent p-0", __body],
            ]
        } else {
            ::std::iter::once(__body).chain(__tools).collect()
        };
        div![class: __shell, id: $p.look.id.take(), data-phase: __done.then_some("done"), data-toggle: __marks, data-turn: __turns,
            tag!("style", __css), $crate::__bits!(__layers), __inside, __status]
    }};
}
