use crate::kit::button::Btn;
use crate::Num;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Idle,
    Asking,
    Holding,
    Ready,
    Undoing(u32),
    Resting(u32),
    Ticking(u32),
    Repeating(u32),
    Copied,
    Missed,
    Spent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Toggle,
    Cycle,
    Only(&'static str),
}

impl Choice {
    pub fn of(name: &str) -> Choice {
        match name {
            "light" => Choice::Only("light"),
            "dark" => Choice::Only("dark"),
            "system" | "auto" => Choice::Only("system"),
            "cycle" => Choice::Cycle,
            _ => Choice::Toggle,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Choice::Toggle => "toggle",
            Choice::Cycle => "cycle",
            Choice::Only(name) => name,
        }
    }

    pub fn next(self, chosen: &str, dark: bool) -> &'static str {
        match self {
            Choice::Only(name) => name,
            Choice::Toggle => if dark { "light" } else { "dark" },
            Choice::Cycle => match chosen {
                "light" => "dark",
                "dark" => "system",
                _ => "light",
            },
        }
    }

    pub fn pressed(self, chosen: &str, dark: bool) -> Option<bool> {
        match self {
            Choice::Only(name) => Some(name == chosen),
            Choice::Toggle => Some(dark),
            Choice::Cycle => None,
        }
    }

    pub fn label(self, chosen: &str) -> String {
        match self {
            Choice::Only("light") => "Light mode".into(),
            Choice::Only("system") => "Same as my device".into(),
            Choice::Only(_) | Choice::Toggle => "Dark mode".into(),
            Choice::Cycle => format!("Theme: {chosen}"),
        }
    }

    pub fn icon(self) -> Option<crate::Visual> {
        match self {
            Choice::Only("light") => Some(crate::icons::sun().into()),
            Choice::Only("system") => Some(crate::icons::monitor().into()),
            Choice::Only(_) => Some(crate::icons::moon().into()),
            Choice::Toggle | Choice::Cycle => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub ask: bool,
    pub hold: u32,
    pub undo: u32,
    pub rest: u32,
    pub auto: u32,
    pub once: bool,
    pub repeat: bool,
    pub calm: bool,
    pub submit: bool,
}

fn whole(seconds: Option<Num>) -> u32 {
    seconds.map_or(0, |seconds| seconds.get().ceil() as u32)
}

impl<N> Btn<N> {
    pub fn plan(&self) -> Plan {
        Plan {
            ask: self.confirm.is_some(),
            hold: self.hold.map_or(0, |seconds| (seconds.get() * 1000.0) as u32),
            undo: whole(self.undo),
            rest: whole(self.cooldown),
            auto: whole(self.auto),
            once: self.look.has("once"),
            repeat: self.look.has("repeat"),
            calm: self.look.has("no_double"),
            submit: self.look.has("submit") || self.kind.as_deref() == Some("submit"),
        }
    }

    pub fn leave(&mut self, plan: &Plan) -> Option<String> {
        if plan.gated() {
            self.href.take()
        } else {
            self.href.clone()
        }
    }
}

impl Plan {
    pub fn gated(&self) -> bool {
        self.ask || self.hold > 0 || self.undo > 0 || self.auto > 0
    }

    pub fn first(&self) -> Step {
        if self.auto > 0 { Step::Ticking(self.auto) } else { Step::Idle }
    }

    pub fn after(&self) -> Step {
        if self.rest > 0 {
            Step::Resting(self.rest)
        } else {
            self.rested()
        }
    }

    fn rested(&self) -> Step {
        if self.once { Step::Spent } else { Step::Idle }
    }

    fn pass(&self) -> (Step, bool) {
        if self.undo > 0 { (Step::Undoing(self.undo), false) } else { (self.after(), true) }
    }

    pub fn sends(&self, step: Step) -> bool {
        self.submit && self.undo == 0 && (!self.gated() || matches!(step, Step::Asking | Step::Ready | Step::Ticking(_)))
    }

    pub fn gap(&self, step: Step) -> f64 {
        if self.calm {
            600.0
        } else if step == Step::Asking {
            350.0
        } else {
            0.0
        }
    }

    pub fn click(&self, step: Step, held: bool) -> (Step, bool) {
        match step {
            Step::Ready => self.pass(),
            _ if held => (step, false),
            Step::Resting(_) | Step::Spent | Step::Repeating(_) | Step::Holding => (step, false),
            Step::Undoing(_) => (Step::Idle, false),
            Step::Asking => self.pass(),
            Step::Ticking(_) => (self.after(), true),
            Step::Idle | Step::Copied | Step::Missed if self.ask || self.hold > 0 => (Step::Asking, false),
            Step::Idle | Step::Copied | Step::Missed => self.pass(),
        }
    }

    pub fn down(&self, step: Step) -> Option<Step> {
        if !matches!(step, Step::Idle | Step::Copied | Step::Missed) {
            None
        } else if self.hold > 0 {
            Some(Step::Holding)
        } else {
            self.repeat.then_some(Step::Repeating(0))
        }
    }

    pub fn up(&self, step: Step) -> Option<Step> {
        matches!(step, Step::Holding | Step::Repeating(_)).then_some(Step::Idle)
    }

    pub fn wait(&self, step: Step) -> Option<u32> {
        match step {
            Step::Asking => Some(4_000),
            Step::Holding => Some(self.hold),
            Step::Ready => Some(1_500),
            Step::Undoing(_) | Step::Resting(_) | Step::Ticking(_) => Some(1_000),
            Step::Repeating(0) => Some(400),
            Step::Repeating(_) => Some(90),
            Step::Copied | Step::Missed => Some(2_000),
            Step::Idle | Step::Spent => None,
        }
    }

    pub fn tick(&self, step: Step) -> (Step, bool) {
        match step {
            Step::Holding if self.ask => (Step::Asking, false),
            Step::Holding if self.submit => (Step::Ready, false),
            Step::Holding => self.pass(),
            Step::Undoing(left) if left > 1 => (Step::Undoing(left - 1), false),
            Step::Resting(left) if left > 1 => (Step::Resting(left - 1), false),
            Step::Ticking(left) if left > 1 => (Step::Ticking(left - 1), false),
            Step::Undoing(_) | Step::Ticking(_) => (self.after(), true),
            Step::Resting(_) => (self.rested(), false),
            Step::Repeating(times) => (Step::Repeating(times % 2 + 1), true),
            Step::Copied => (self.after(), false),
            Step::Asking | Step::Ready | Step::Missed => (Step::Idle, false),
            Step::Idle | Step::Spent => (step, false),
        }
    }
}

pub fn absolute(now: &str, url: &str) -> String {
    if url.is_empty() {
        return now.to_string();
    }
    if !url.starts_with('/') || url.starts_with("//") {
        return url.to_string();
    }
    let host = now.find("://").map_or(0, |at| at + 3);
    let end = now[host..].find('/').map_or(now.len(), |at| host + at);
    format!("{}{url}", &now[..end])
}

pub fn shown_keys(keys: &str) -> String {
    let first = keys.split(',').next().unwrap_or_default();
    let named: Vec<String> = first
        .split('+')
        .map(|part| match part.trim().to_ascii_lowercase().as_str() {
            "mod" => "⌘/Ctrl".to_string(),
            "cmd" | "meta" | "command" => "⌘".to_string(),
            "ctrl" | "control" => "Ctrl".to_string(),
            "shift" => "⇧".to_string(),
            "alt" | "option" => "Alt".to_string(),
            "enter" | "return" => "↵".to_string(),
            "esc" | "escape" => "Esc".to_string(),
            other => other.to_uppercase(),
        })
        .collect();
    named.join(" ")
}

pub fn spoken_keys(keys: &str) -> String {
    let named = |mode: &str| -> Vec<String> {
        keys.split(',')
            .map(|combo| {
                let parts: Vec<String> = combo
                    .split('+')
                    .map(|part| match part.trim().to_ascii_lowercase().as_str() {
                        "mod" => mode.to_string(),
                        "cmd" | "meta" | "command" => "Meta".to_string(),
                        "ctrl" | "control" => "Control".to_string(),
                        "shift" => "Shift".to_string(),
                        "alt" | "option" => "Alt".to_string(),
                        "enter" | "return" => "Enter".to_string(),
                        "esc" | "escape" => "Escape".to_string(),
                        "space" => "Space".to_string(),
                        other => other.to_uppercase(),
                    })
                    .collect();
                parts.join("+")
            })
            .collect()
    };
    let mut all = named("Meta");
    for combo in named("Control") {
        if !all.contains(&combo) {
            all.push(combo);
        }
    }
    all.join(" ")
}

#[doc(hidden)]
#[macro_export]
macro_rules! __theme {
    ($cb:ident $p:ident $v:expr) => {{
        let __name: ::std::string::String = ::core::convert::Into::into($v);
        let __choice = $crate::kit::press::Choice::of(&__name);
        let __mark = uid();
        let __now = state(::core::option::Option::<(theme::Theme, bool)>::None);
        effect_with_cleanup((), move || {
            let __watch = theme::watch(move |__chosen, __dark| {
                let __seen = ::core::option::Option::Some((__chosen, __dark));
                if __now.get() != __seen {
                    __now.set(__seen);
                }
            });
            move || __watch.stop()
        });
        if __now.get().is_none() {
            $p.look.words.push("asleep");
        }
        let (__chosen, __dark) = __now.get().unwrap_or_default();
        $p.theme = ::core::option::Option::Some(__name);
        $p.pressed = __choice.pressed(__chosen.name(), __dark);
        if ::core::stringify!($cb) == "iconbtn" && $p.label.is_none() {
            $p.label = ::core::option::Option::Some(__choice.label(__chosen.name()));
        }
        let __from = __mark.clone();
        $p.look.also = $crate::Also(::core::option::Option::Some(::std::rc::Rc::new(move |__reveal: &str| {
            let __next = __choice.next(theme::chosen().name(), theme::dark());
            theme::set_from(theme::Theme::named(__next), &__from, theme::Motion::named(__reveal));
        })));
        __mark
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __press {
    ($p:ident $square:literal [$($a:tt)*] [$($bound:expr)?]) => {{
        let __plan = $p.plan();
        let __at = state(__plan.first());
        let __held = keep(false);
        let __over = keep(false);
        let __last = keep(0.0f64);
        let __go_now = keep(::core::option::Option::<::std::rc::Rc<dyn Fn(($crate::kit::press::Step, bool), ::otttter::Event, bool)>>::None);
        let __press_now = keep(::core::option::Option::<::std::rc::Rc<dyn Fn(::otttter::Event, bool)>>::None);
        let __step = __at.get();
        if $p.look.has("online") && !online() {
            $p.look.words.push("disabled");
        }
        let __bound: ::core::option::Option<State<bool>> = ::core::option::Option::None$(.or(::core::option::Option::Some($bound)))?;
        if let ::core::option::Option::Some(__on) = __bound {
            $p.pressed = ::core::option::Option::Some(__on.get());
        }
        let (__haptic, __sound) = ($p.look.has("haptic"), $p.look.has("sound"));
        let (__eager, __address) = ($p.look.has("eager"), $p.look.has("address"));
        let (__copy, __share, __say) = ($p.copy.clone(), $p.share.clone(), $p.say.clone());
        let __keys = $p.hotkey.clone();
        let (__also, __reveal) = ($p.look.also.0.take(), $p.reveal.clone().unwrap_or_default());
        let __to = $p.leave(&__plan);
        let __stopped = $p.show(__step, $square).stopped;
        let mut __node: Node = $crate::__btn!($p $square [$($a)*] __step);
        let mut __run: ::core::option::Option<::otttter::EventHandler> = ::core::option::Option::None;
        if let Node::Element { attrs: __mine, .. } = &mut __node {
            __mine.retain(|__attr| match &__attr.value {
                ::otttter::Value::Handler(__found) if __attr.name == "click" => {
                    __run = ::core::option::Option::Some(__found.clone());
                    false
                }
                _ => true,
            });
        }
        let __fire = move |__event: ::otttter::Event, __native: bool| {
            if __haptic {
                vibrate::pulse(12);
            }
            if __sound {
                audio::play(&audio::Tone { frequency: 660.0, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
            }
            if let ::core::option::Option::Some(__on) = __bound.filter(|_| __eager) {
                __on.flip();
            }
            if let ::core::option::Option::Some(__run) = &__run {
                __run.call(__event);
            }
            if let ::core::option::Option::Some(__on) = __bound.filter(|_| !__eager) {
                __on.flip();
            }
            if let ::core::option::Option::Some(__also) = &__also {
                __also(&__reveal);
            }
            let __copied = move |__ok: bool| __at.set(if __ok { $crate::kit::press::Step::Copied } else { $crate::kit::press::Step::Missed });
            if let ::core::option::Option::Some(__text) = &__copy {
                let __text = if __address { $crate::kit::press::absolute(&navigate::href(), __text) } else { __text.clone() };
                clipboard::write_then(&__text, move |__done| __copied(__done.is_ok()));
            }
            if let ::core::option::Option::Some(__url) = &__share {
                let __url = $crate::kit::press::absolute(&navigate::href(), __url);
                let __content = share::Content { url: &__url, ..::core::default::Default::default() };
                if share::can(&__content) {
                    share::send(&__content, move |__done| if __done.is_ok() { __copied(true) });
                } else {
                    clipboard::write_then(&__url, move |__done| __copied(__done.is_ok()));
                }
            }
            if let ::core::option::Option::Some(__words) = &__say {
                speech::speak(__words, &::core::default::Default::default());
            }
            if let ::core::option::Option::Some(__to) = __to.as_ref().filter(|_| !__native) {
                navigate::to(__to);
            }
        };
        let __set = move |__next: $crate::kit::press::Step| {
            if __at.get() == __next {
                return;
            }
            if __plan.submit {
                timer::after(0, move || __at.set(__next));
            } else {
                __at.set(__next);
            }
        };
        let __go: ::std::rc::Rc<dyn Fn(($crate::kit::press::Step, bool), ::otttter::Event, bool)> = ::std::rc::Rc::new(move |(__next, __fires), __event, __native| {
            __set(__next);
            if __fires {
                __fire(__event, __native);
            }
        });
        __go_now.set(::core::option::Option::Some(::std::rc::Rc::clone(&__go)));
        let __press: ::std::rc::Rc<dyn Fn(::otttter::Event, bool)> = ::std::rc::Rc::new(move |__event, __native| {
            if __stopped {
                return;
            }
            let (__step, __was_held, __time) = (__at.get(), __held.get(), time::now());
            __held.set(false);
            if __time > 0.0 && __time - __last.get() < __plan.gap(__step) {
                return;
            }
            __last.set(__time);
            __go(__plan.click(__step, __was_held), __event, __native);
        });
        __press_now.set(::core::option::Option::Some(::std::rc::Rc::clone(&__press)));
        effect_with_cleanup(__step, move || {
            let __ticking = __plan.wait(__step).map(|__wait| {
                timer::every(__wait, move || {
                    let __step = __at.get();
                    if __over.get() && ::core::matches!(__step, $crate::kit::press::Step::Ticking(_)) {
                        return;
                    }
                    if ::core::matches!(__step, $crate::kit::press::Step::Repeating(_)) {
                        __held.set(true);
                    }
                    if let ::core::option::Option::Some(__go) = __go_now.get() {
                        __go(__plan.tick(__step), ::core::default::Default::default(), false);
                    }
                })
            });
            move || {
                if let ::core::option::Option::Some(__ticking) = __ticking {
                    __ticking.stop();
                }
            }
        });
        if let ::core::option::Option::Some(__keys) = __keys {
            hotkey(&__keys, move || {
                if let ::core::option::Option::Some(__press) = __press_now.get() {
                    __press(::core::default::Default::default(), false);
                }
            });
        }
        let __native = ::core::matches!(&__node, Node::Element { tag, .. } if *tag == "a");
        __node = $crate::__join!(__node; onclick: move |__event: ::otttter::Event| __press(__event, __native));
        if __plan.hold > 0 || __plan.repeat {
            let __down = move || {
                let __next = if __stopped { ::core::option::Option::None } else { __plan.down(__at.get()) };
                __held.set(__next.is_some() && __plan.hold > 0);
                if let ::core::option::Option::Some(__next) = __next {
                    __at.set(__next);
                }
            };
            let __up = move || {
                if let ::core::option::Option::Some(__next) = __plan.up(__at.get()) {
                    __at.set(__next);
                }
            };
            let __pushes = |__event: &::otttter::Event| __event.key == "Enter" || __event.key == " ";
            __node = $crate::__join!(__node;
                onpointerdown: move |__event: ::otttter::Event| if __event.button == 0 { __down() },
                onpointerup: move |_: ::otttter::Event| __up(),
                onpointerleave: move |_: ::otttter::Event| __up(),
                onpointercancel: move |_: ::otttter::Event| __up(),
                onkeydown: move |__event: ::otttter::Event| {
                    if __plan.hold == 0 {
                        __held.set(false);
                    } else if !__event.repeat && __pushes(&__event) {
                        __down();
                    }
                },
                onkeyup: move |__event: ::otttter::Event| if __pushes(&__event) { __up() },
                onblur: move |_: ::otttter::Event| __up(),
            );
        }
        if __plan.auto > 0 {
            __node = $crate::__join!(__node;
                onpointerenter: move |_: ::otttter::Event| __over.set(true),
                onpointerleave: move |_: ::otttter::Event| __over.set(false),
                onfocus: move |_: ::otttter::Event| __over.set(true),
                onblur: move |_: ::otttter::Event| __over.set(false),
            );
        }
        __node
    }};
}
