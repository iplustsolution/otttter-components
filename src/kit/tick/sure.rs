pub mod draw;
pub mod live;
pub mod words;

use std::ops::{Deref, DerefMut};

use crate::kit::overlay::{button_look, PLAIN_TRIGGER};
use crate::kit::sect::{Bell, Run};
use crate::{Num, Strs, Variant, Visual};
use live::{Form, Kit};
use words::{Kind, Level, SureWords, Voice, Word};

pub const SKINS: [&str; 7] = ["aurora", "neon", "clay", "crystal", "paper", "terminal", "metal"];

props! {
    Confirm [
        "center", "top", "end", "blur", "persistent", "no_close",
        "ask", "warn", "critical",
        "near", "inline", "card", "system",
        "hold", "slide", "enter", "loose", "paste", "eager", "undo", "haptic", "sound", "still",
        "aurora", "neon", "clay", "crystal", "paper", "terminal", "metal",
    ] {
        title: String,
        text: String,
        icon: Visual,
        trigger: N,
        footer: N,
        no: String,
        yes: String,
        trigger_class: String,
        panel_class: String,
        header_class: String,
        title_class: String,
        body_class: String,
        footer_class: String,
        text_class: String,
        icon_class: String,
        yes_class: String,
        no_class: String,
        kind: String,
        name: String,
        count: Num,
        level: String,
        lang: String,
        words: SureWords,
        effects: Strs,
        lost: Strs,
        kept: Strs,
        people: Strs,
        files: Strs,
        more: Num,
        changes: SureChanges,
        cost: String,
        cost_text: String,
        risk: Num,
        phrase: String,
        hold: Num,
        ticks: Strs,
        wait: Num,
        password: String,
        code: Num,
        approver: String,
        approved: bool,
        save: String,
        undo: Num,
        remember: String,
        busy: bool,
        failed: String,
        done: String,
        expires: Num,
        focus_next: String,
        focus_back: String,
        onyes: Run,
        onno: Run,
        onclose: Bell<String>,
        onopen: Run,
        onsecret: Bell<String>,
        onrequest: Run,
        onsave: Run,
        onundo: Run,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SureChanges(pub Vec<(String, String, String)>);

impl<A: ToString, B: ToString, C: ToString, const N: usize> From<[(A, B, C); N]> for SureChanges {
    fn from(all: [(A, B, C); N]) -> SureChanges {
        SureChanges(all.iter().map(|(name, was, now)| (name.to_string(), was.to_string(), now.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, C: ToString> From<Vec<(A, B, C)>> for SureChanges {
    fn from(all: Vec<(A, B, C)>) -> SureChanges {
        SureChanges(all.iter().map(|(name, was, now)| (name.to_string(), was.to_string(), now.to_string())).collect())
    }
}

fn above(number: Option<Num>, most: f64) -> Option<f64> {
    number.map(Num::get).filter(|number| number.is_finite() && *number > 0.0).map(|number| number.min(most))
}

fn filled(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
}

pub struct Ready<N> {
    asked: Confirm<N>,
    uid: String,
    id: String,
    form: Form,
    level: Level,
    own_icon: bool,
    own_no: bool,
    hint: Option<Word>,
}

impl<N> Deref for Ready<N> {
    type Target = Confirm<N>;
    fn deref(&self) -> &Confirm<N> {
        &self.asked
    }
}

impl<N> DerefMut for Ready<N> {
    fn deref_mut(&mut self) -> &mut Confirm<N> {
        &mut self.asked
    }
}

impl<N> Ready<N> {
    pub fn new(mut asked: Confirm<N>, id: &str, uid: &str, bound: bool) -> Ready<N> {
        let voice = Voice { lang: asked.lang.clone(), own: asked.words.clone().unwrap_or_default() };
        let count = above(asked.count, 1e12).unwrap_or(1.0).round() as u64;
        let kind = asked.kind.as_deref().and_then(|kind| Kind::named(if count == 1 && kind == "delete many" { "delete" } else { kind }));
        let word = ["critical", "warn", "ask"].into_iter().find(|word| asked.look.has(word));
        let told = word.or(asked.level.as_deref()).and_then(Level::named);
        let level = told.or(asked.look.color.map(Level::of)).or(kind.map(|kind| kind.level)).unwrap_or(Level::Danger);
        asked.look.color = Some(asked.look.color.unwrap_or(level.color()));
        let own_icon = asked.icon.is_some();
        let own_no = asked.no.is_some() || asked.onno.is_some();
        let form = if asked.look.has("card") {
            Form::Card
        } else if asked.undo.is_some() || asked.look.has("undo") {
            Form::Undo
        } else if asked.look.has("inline") {
            Form::Inline
        } else if bound {
            Form::Bound
        } else if asked.look.has("near") {
            Form::Near
        } else {
            Form::Pop
        };
        let icon = kind.and_then(|kind| draw::kind_icon(kind.name)).unwrap_or_else(|| draw::level_icon(if told.is_some() { level } else { Level::Danger }));
        asked.icon.get_or_insert(icon);
        asked.title = filled(asked.title.take());
        let lent = asked.yes.is_none() && kind.is_some();
        if let Some(said) = kind.map(|kind| voice.kind(kind, asked.name.as_deref(), count)) {
            asked.title.get_or_insert(said.title);
            asked.text.get_or_insert(said.text);
            asked.yes.get_or_insert(said.yes);
            asked.no.get_or_insert(said.no);
        }
        asked.text = filled(asked.text.take());
        let short = form == Form::Inline;
        let yes = if asked.look.has("slide") {
            Word::Slide
        } else if asked.hold.is_some() || asked.look.has("hold") {
            Word::Hold
        } else if short {
            Word::YesShort
        } else {
            Word::Yes
        };
        asked.yes.get_or_insert_with(|| voice.say(yes));
        asked.no.get_or_insert_with(|| voice.say(if short { Word::NoShort } else { Word::No }));
        let hint = Some(yes).filter(|word| lent && matches!(word, Word::Slide | Word::Hold));
        Ready { asked, uid: uid.into(), id: id.into(), form, level, own_icon, own_no, hint }
    }

    pub fn near(&self) -> bool {
        self.form == Form::Near
    }

    pub fn popped(&self) -> bool {
        matches!(self.form, Form::Pop | Form::Near)
    }

    pub fn wants_trigger(&self) -> bool {
        self.trigger.is_none() && matches!(self.form, Form::Near | Form::Inline | Form::Undo)
    }

    pub fn trigger_text(&self) -> String {
        match self.form {
            Form::Inline => filled(self.title.clone()).map(|title| title.trim_end_matches(['?', '？', '؟', ' ']).to_string()),
            _ => None,
        }
        .or(self.yes.clone())
        .unwrap_or_default()
    }

    pub fn trigger_classes(&self, text: bool) -> String {
        if text {
            button_look(&self.look, None, Variant::Solid, self.trigger_class.as_deref())
        } else {
            PLAIN_TRIGGER.to_string()
        }
    }

    pub fn kit(&mut self, steady: bool) -> Kit {
        let look = &self.asked.look;
        let phrase = filled(self.asked.phrase.clone()).map(|phrase| phrase.trim().to_string());
        let digits = above(self.asked.code, 12.0).map(|digits| digits.round().max(1.0) as usize);
        let secret = self.asked.password.is_some() || digits.is_some();
        let grave = self.level.grave();
        let hold = above(self.asked.hold, 20.0).or(look.has("hold").then_some(1.2)).filter(|_| self.form != Form::Inline);
        let undo = above(self.asked.undo, 600.0).or(look.has("undo").then_some(6.0)).filter(|_| self.form == Form::Undo);
        let slide = look.has("slide") && self.form != Form::Inline;
        let first = if self.form == Form::Undo {
            "undo"
        } else if self.form == Form::Inline {
            "no"
        } else if phrase.is_some() {
            "phrase"
        } else if secret {
            "secret"
        } else if look.has("enter") && !grave {
            "yes"
        } else {
            "no"
        };
        Kit {
            id: self.id.clone(),
            form: self.form,
            level: self.level,
            voice: Voice { lang: self.asked.lang.clone(), own: self.asked.words.clone().unwrap_or_default() },
            open: None,
            own_end: false,
            locked: look.has("persistent"),
            first: if steady || self.form == Form::Card { String::new() } else { format!("{}-{first}", self.id) },
            back: None,
            phrase,
            loose: look.has("loose"),
            paste: look.has("paste"),
            hold: hold.filter(|_| !slide).map(|seconds| (seconds.max(0.4) * 1_000.0) as u32),
            slide,
            ticks: self.asked.ticks.as_ref().map_or(0, Strs::len),
            wait: above(self.asked.wait, 3_600.0).map_or(0, |seconds| seconds.ceil() as u32),
            eager: look.has("eager"),
            secret,
            digits,
            approver: filled(self.asked.approver.clone()),
            approved: self.asked.approved == Some(true),
            undo: undo.map(|seconds| seconds.ceil() as u32),
            remember: filled(self.asked.remember.clone()).filter(|_| !grave),
            works: self.asked.busy.is_some(),
            busy: self.asked.busy == Some(true),
            failed: filled(self.asked.failed.clone()),
            ends: self.asked.done.is_some() || self.asked.busy.is_some(),
            expires: above(self.asked.expires, 86_400.0).map(|seconds| seconds.ceil() as u32),
            focus_next: self.asked.focus_next.clone(),
            feels: (look.has("haptic"), look.has("sound")),
            onyes: self.asked.onyes.take().into_iter().collect(),
            onno: self.asked.onno.take(),
            onclose: self.asked.onclose.take(),
            onopen: self.asked.onopen.take(),
            onsecret: self.asked.onsecret.take(),
            onrequest: self.asked.onrequest.take(),
            onsave: self.asked.onsave.take(),
            onundo: self.asked.onundo.take(),
        }
    }
}

#[macro_export]
macro_rules! confirm {
    (@view $p:ident $a:tt $b:tt []) => { $crate::__confirm!(@light $p $a) };
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__confirm!(@find $p $a $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start confirm Confirm; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start confirm Confirm; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __confirm {
    (@find $p:ident $a:tt [{open $o:expr} $($r:tt)*]) => { $crate::__confirm!(@rich $p $a (::core::option::Option::Some($o))) };
    (@find $p:ident $a:tt [$one:tt $($r:tt)*]) => { $crate::__confirm!(@find $p $a [$($r)*]) };
    (@find $p:ident $a:tt []) => { $crate::__confirm!(@rich $p $a (::core::option::Option::<State<bool>>::None)) };
    (@text $name:literal $value:expr) => {
        ::otttter::Attr { name: $name, value: ::otttter::Value::Text(::std::string::String::from($value)) }
    };
    (@tie $ready:ident $more:expr) => {{
        fn __tie(node: Node, more: &[::otttter::Attr]) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    let children = children.into_iter().map(|child| __tie(child, more)).collect();
                    let closes = attrs.iter().any(|attr| attr.name == "data-close");
                    attrs.retain(|attr| attr.name != "data-close");
                    let more: ::std::vec::Vec<::otttter::Attr> = more.iter().filter(|new| ::core::matches!(new.value, ::otttter::Value::Handler(_)) || !attrs.iter().any(|old| old.name == new.name)).cloned().collect();
                    let node = Node::Element { tag, attrs, children };
                    if closes { $crate::__pk_merge!(node, more) } else { node }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __tie(child, more)).collect()),
                other => other,
            }
        }
        let __more: ::std::vec::Vec<::otttter::Attr> = $more;
        $ready.kids = ::std::mem::take(&mut $ready.kids).into_iter().map(|__kid| __tie(__kid, &__more)).collect();
        $ready.footer = $ready.footer.take().map(|__foot| __tie(__foot, &__more));
    }};
    (@aim $ready:ident $node:expr, $attrs:expr) => {{
        let __attrs: ::std::vec::Vec<::otttter::Attr> = $attrs;
        match $node {
            Node::Element { tag: "button", attrs, children } => $crate::__pk_merge!(Node::Element { tag: "button", attrs, children }, __attrs),
            __other => {
                let __class = $ready.trigger_classes(::core::matches!(__other, Node::Text(_)));
                $crate::__pk_merge!(button![class: __class, "type": "button", __other], __attrs)
            }
        }
    }};
    (@raise $part:expr, $own:ident, $tell:ident) => {
        $crate::kit::alert::raise(
            $part,
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Sure(__deed) = __act else { continue };
                    let __tell = ::core::clone::Clone::clone(&$tell);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __tell(&__deed, $crate::kit::sure::live::Poke { now: time::now(), value: __e.value, key: __e.key, checked: __e.checked, repeat: __e.repeat })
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
    (@light $p:ident $a:tt) => {{
        let (mut __own, _) = $crate::__pk_split!($a, ["-"]);
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("confirm", &__uid);
        let __modal = $p.trigger.is_some() && $p.look.id.is_none();
        let mut __ready = $crate::kit::sure::Ready::<Node>::new($p, &__id, &__uid, false);
        let __modal = __modal && __ready.popped() && !__ready.near();
        let mut __shuts = ::std::vec![$crate::__confirm!(@text "popovertarget" &*__id), $crate::__confirm!(@text "popovertargetaction" "hide")];
        let mut __shows = ::std::vec![$crate::__confirm!(@text "popovertarget" &*__id), $crate::__confirm!(@text "popovertargetaction" "show"), $crate::__confirm!(@text "aria-haspopup" "dialog")];
        if __modal {
            __shuts.extend([$crate::__confirm!(@text "command" "close"), $crate::__confirm!(@text "commandfor" &*__id)]);
            __shows.extend([$crate::__confirm!(@text "command" "show-modal"), $crate::__confirm!(@text "commandfor" &*__id)]);
        }
        $crate::__confirm!(@tie __ready __shuts);
        let __steady = $crate::__asks_for_focus!(&__ready.kids);
        let __kit = __ready.kit(__steady);
        if __ready.wants_trigger() {
            __ready.trigger = ::core::option::Option::Some(Node::from(__ready.trigger_text()));
        }
        let __trigger = match __ready.trigger.take() {
            ::core::option::Option::Some(__node) if __ready.popped() => ::core::option::Option::Some($crate::__confirm!(@aim __ready __node, __shows)),
            __other => __other,
        };
        let (__near, __popped) = (__ready.near(), __ready.popped());
        let __part = __ready.draw(&__kit, &::core::default::Default::default(), false, __modal);
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::sure::live::Deed, $crate::kit::sure::live::Poke)> = ::std::rc::Rc::new(|_, _| {});
        let __pop = $crate::__confirm!(@raise __part, __own, __tell);
        $crate::__confirm!(@join __near __popped __trigger __pop)
    }};
    (@join $near:ident $popped:ident $trigger:ident $pop:ident) => {{
        let __after = $popped.then(|| span![class: "ot-cf-after", aria-hidden: "true"]);
        if $near {
            span![class: "ot-cf-near", $trigger, $pop, __after]
        } else {
            Node::from(::std::vec![Node::from($trigger), $pop, Node::from(__after)])
        }
    }};
    (@rich $p:ident $a:tt ($open:expr)) => {{
        struct __Run {
            kit: $crate::kit::sure::live::Kit,
            mood: State<$crate::kit::sure::live::Mood>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        type __Clicks = ::std::vec::Vec<(&'static str, ::otttter::EventHandler)>;
        fn __poke() -> $crate::kit::sure::live::Poke {
            $crate::kit::sure::live::Poke { now: time::now(), ..::core::default::Default::default() }
        }
        fn __go(hub: &__Hub, deed: &$crate::kit::sure::live::Deed, poke: &$crate::kit::sure::live::Poke) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__tone) = __done.tone {
                let (__haptic, __sound) = run.kit.feels;
                if __haptic {
                    vibrate::pulse(16);
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: __tone, milliseconds: 70, volume: 0.07, ..::core::default::Default::default() });
                }
            }
            if let ::core::option::Option::Some((__name, __text)) = __done.keep {
                storage::local::set(&__name, &__text);
            }
            for __call in __done.calls {
                __call();
            }
            if let ::core::option::Option::Some(__id) = __done.focus {
                timer::after(24, move || page::focus(&__id));
            }
            for (__wait, __next) in __done.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, &__poke()));
            }
        }
        fn __draw(p: $crate::kit::Confirm<Node>, mut own: ::std::vec::Vec<::otttter::Attr>, clicks: __Clicks, open: ::core::option::Option<State<bool>>) -> Node {
            use $crate::kit::sure::live::Deed as __Deed;
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __mood: State<$crate::kit::sure::live::Mood> = state($crate::kit::sure::live::Mood::default());
            let __uid = uid();
            let __id: ::std::string::String = p.look.id_with("confirm", &__uid);
            let mut __ready = $crate::kit::sure::Ready::<Node>::new(p, &__id, &__uid, open.is_some());
            let __mine = ::core::clone::Clone::clone(&__hub);
            let __on = move |__deed: __Deed| {
                let __hub = ::core::clone::Clone::clone(&__mine);
                ::otttter::Attr { name: "click", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __go(&__hub, &__deed, &__poke()))) }
            };
            $crate::__confirm!(@tie __ready ::std::vec![__on(__Deed::No("closed"))]);
            let __steady = $crate::__asks_for_focus!(&__ready.kids);
            let mut __kit = __ready.kit(__steady);
            __kit.own_end = open.is_some() && __kit.onyes.is_empty() && !clicks.is_empty();
            __kit.onyes.extend(clicks.into_iter().map(|(_, __call)| $crate::kit::sect::runner(move || __call.call(::otttter::Event { kind: "click".into(), ..::core::default::Default::default() }))));
            __kit.open = open.map(|__open| (__open.get(), $crate::kit::sect::runner(move || __open.set(false)), $crate::kit::sect::runner(move || __open.set(true))));
            if __ready.wants_trigger() {
                __ready.trigger = ::core::option::Option::Some(Node::from(__ready.trigger_text()));
            }
            let __now = __mood.get();
            let __popped = __ready.popped();
            let __trigger = __ready.trigger.take().map(|__node| {
                let __attrs = if __popped && !__now.known {
                    ::std::vec![$crate::__confirm!(@text "popovertarget" &*__id), $crate::__confirm!(@text "popovertargetaction" "show"), $crate::__confirm!(@text "aria-haspopup" "dialog")]
                } else if __kit.open.is_some() {
                    ::std::vec![__on(__Deed::Go), $crate::__confirm!(@text "aria-haspopup" "dialog"), $crate::__confirm!(@text "aria-expanded" if __kit.shown(&__now) { "true" } else { "false" })]
                } else {
                    ::std::vec![__on(__Deed::Go)]
                };
                let __node = $crate::__confirm!(@aim __ready __node, __attrs);
                $crate::__fill!(__node, [id: ::std::format!("{__id}-trigger"),])
            });
            __kit.back = __ready.focus_back.take().or($crate::__id_in!(&__trigger));
            let __near = __ready.near();
            let __trigger = if __popped || __kit.form == $crate::kit::sure::live::Form::Bound {
                __trigger
            } else {
                __ready.trigger = __trigger;
                ::core::option::Option::None
            };
            let (__bound, __works) = (__kit.open.as_ref().map(|(__shown, ..)| *__shown), __kit.works.then(|| (__kit.busy, __kit.failed.clone())));
            let __name = __kit.remember.clone();
            let __part = __ready.draw(&__kit, &__now, true, false);
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood }));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect((), move || __go(&__mine, &__Deed::Wake(__name.as_deref().and_then(storage::local::get)), &__poke()));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect(__bound, move || if let ::core::option::Option::Some(__shown) = __bound { __go(&__mine, &__Deed::Opened(__shown), &__poke()) });
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect(__works.clone(), move || if let ::core::option::Option::Some((__busy, __failed)) = __works { __go(&__mine, &__Deed::Work(__busy, __failed), &__poke()) });
            let __tell: ::std::rc::Rc<dyn Fn(&__Deed, $crate::kit::sure::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| __go(&__hub, __deed, &__poke));
            let __pop = $crate::__confirm!(@raise __part, own, __tell);
            $crate::__confirm!(@join __near __popped __trigger __pop)
        }
        let (__own, __clicks) = $crate::__pk_split!($a, ["click"]);
        __draw($p, __own, __clicks, $open)
    }};
}
