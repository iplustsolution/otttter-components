pub mod draw;
pub mod live;
pub mod words;

use std::rc::Rc;

use self::live::{Bound, Gate, Kit, ModalEnd, Mood, Placed};
use crate::kit::alert::item::Lasting;
use crate::kit::button::classes;
use crate::kit::sect::{Bell, Run};
use crate::{Maybe, Strs, Variant, Visual};

pub const SKINS: [&str; 7] = ["frost", "aurora", "neon", "crystal", "clay", "paper", "terminal"];
pub const PLACES: [&str; 5] = ["top", "bottom", "side", "corner", "center"];
pub const WAYS: [&str; 4] = ["bar", "dots", "names", "none"];

props! {
    Modal [
        "center", "top", "bottom", "side", "corner", "full", "wide", "fit", "tall",
        "blur", "persistent", "no_close", "swipe", "drag", "resize", "expand", "autofocus",
        "stacked", "centered", "plain", "framed", "stay", "back", "read", "loading", "busy", "done",
        "frost", "aurora", "neon", "crystal", "clay", "paper", "terminal",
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
        text_class: String,
        body_class: String,
        footer_class: String,
        label: String,
        lang: String,
        eyebrow: String,
        badge: String,
        actions: N,
        image: String,
        alt: String,
        video: String,
        poster: String,
        art: String,
        media: N,
        media_class: String,
        aside: N,
        aside_class: String,
        note: String,
        hints: Strs,
        other: String,
        yes_href: String,
        yes_icon: Visual,
        yes_keys: String,
        hotkey: String,
        width: String,
        error: String,
        busy: bool,
        loading: bool,
        done: bool,
        done_text: String,
        tabs: Strs,
        steps: ModalSteps<N>,
        progress: String,
        at: Placed,
        guard: bool,
        guard_title: String,
        guard_text: String,
        guard_stay: String,
        guard_leave: String,
        expires: Lasting,
        remember: String,
        remember_text: String,
        read_text: String,
        back_to: String,
        onopen: Run,
        onclose: Bell<ModalEnd>,
        onconfirm: Run,
        onother: Run,
        onback: Run,
        onexpire: Run,
        onstep: Bell<usize>,
    }
}

pub struct ModalSteps<N>(pub Vec<ModalStep<N>>);

impl<N> From<Vec<ModalStep<N>>> for ModalSteps<N> {
    fn from(steps: Vec<ModalStep<N>>) -> ModalSteps<N> {
        ModalSteps(steps)
    }
}

pub struct ModalStep<N> {
    pub title: String,
    pub text: Option<String>,
    pub body: Option<N>,
    pub ready: bool,
    pub why: Option<String>,
    pub yes: Option<String>,
    pub focus: Option<String>,
}

pub fn modalstep<N>(title: impl Into<String>) -> ModalStep<N> {
    ModalStep { title: title.into(), text: None, body: None, ready: true, why: None, yes: None, focus: None }
}

impl<N> From<&str> for ModalStep<N> {
    fn from(title: &str) -> ModalStep<N> {
        modalstep(title)
    }
}

impl<N> From<String> for ModalStep<N> {
    fn from(title: String) -> ModalStep<N> {
        modalstep(title)
    }
}

impl<N> ModalStep<N> {
    pub fn text(mut self, text: impl Maybe) -> Self {
        self.text = text.maybe();
        self
    }

    pub fn body(mut self, body: impl Into<N>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn ready(mut self, ready: bool) -> Self {
        self.ready = ready;
        self
    }

    pub fn why(mut self, why: impl Maybe) -> Self {
        self.why = why.maybe();
        self
    }

    pub fn yes(mut self, yes: impl Maybe) -> Self {
        self.yes = yes.maybe();
        self
    }

    pub fn focus(mut self, id: impl Maybe) -> Self {
        self.focus = id.maybe();
        self
    }
}

pub fn placed(at: usize, set: impl Fn(usize) + 'static) -> Placed {
    Placed { at, set: Rc::new(set) }
}

pub fn ended(ring: impl Fn(ModalEnd) + 'static) -> Bell<ModalEnd> {
    Rc::new(ring)
}

pub fn stepped(ring: impl Fn(usize) + 'static) -> Bell<usize> {
    Rc::new(ring)
}

impl<N> Modal<N> {
    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn is_busy(&self) -> bool {
        self.busy.unwrap_or(self.has("busy"))
    }

    pub fn is_done(&self) -> bool {
        self.done.unwrap_or(self.has("done"))
    }

    pub(super) fn is_loading(&self) -> bool {
        self.loading.unwrap_or(self.has("loading"))
    }

    pub fn trigger_classes(&self) -> String {
        crate::kit::overlay::button_look(&self.look, None, Variant::Solid, self.trigger_class.as_deref())
    }

    pub fn light_kit(&self, id: &str) -> Kit {
        Kit { id: id.to_string(), persistent: self.has("persistent"), busy: self.is_busy(), done: self.is_done(), ..Kit::default() }
    }

    pub fn kit(&mut self, id: &str, bound: Option<Bound>, clicked: bool, focus: Option<String>, back: Option<String>) -> Kit {
        let gates = self.steps.as_ref().map_or_else(Vec::new, |steps| steps.0.iter().map(|step| Gate { ready: step.ready, why: step.why.clone(), focus: step.focus.clone() }).collect());
        Kit {
            id: id.to_string(),
            bound,
            placed: self.at.take(),
            gates,
            guard: self.guard.is_some(),
            guarded: self.guard == Some(true),
            persistent: self.has("persistent"),
            works: self.busy.is_some() || self.done.is_some() || self.has("holds"),
            busy: self.is_busy(),
            stays: self.has("stay") || self.done.is_some(),
            clicked,
            read: self.has("read"),
            done: self.is_done(),
            expires: self.expires.map(|all| all.0),
            remember: self.remember.clone(),
            focus: focus.unwrap_or_else(|| id.to_string()),
            back: self.back_to.clone().or(back),
            scrolled: Rc::default(),
            onopen: self.onopen.take(),
            onclose: self.onclose.take(),
            onconfirm: self.onconfirm.take(),
            onother: self.onother.take(),
            onback: self.onback.take(),
            onexpire: self.onexpire.take(),
            onstep: self.onstep.take(),
        }
    }

    pub fn keys(&self) -> Option<String> {
        self.yes_keys.as_ref().map(|keys| keys.trim().to_lowercase()).filter(|keys| {
            let parts: Vec<&str> = keys.split('+').map(str::trim).collect();
            parts.len() > 1 && parts.iter().all(|part| !part.is_empty()) && parts[..parts.len() - 1].iter().any(|part| *part != "shift")
        })
    }
}

props! {
    CloseBtn ["full", "x"] {
        of: String,
        icon: Visual,
        label: String,
        lang: String,
    }
}

impl<N> CloseBtn<N> {
    pub fn class(&self) -> String {
        let mut look = self.look.clone();
        look.variant = look.variant.or(Some(if self.bare() { Variant::Ghost } else { Variant::Outline }));
        classes(&look, self.bare(), false)
    }

    pub fn bare(&self) -> bool {
        self.look.has("x") && self.kids.is_empty()
    }

    pub fn word(&self) -> String {
        self.label.clone().unwrap_or_else(|| words::say(self.lang.as_deref(), "close").to_string())
    }
}

pub fn start() -> Mood {
    Mood::default()
}

#[macro_export]
macro_rules! close {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let (__of, __word, __bare, __class) = ($p.of.take(), $p.word(), $p.bare(), $p.class());
        let __kids: ::std::vec::Vec<Node> = ::std::mem::take(&mut $p.kids);
        let __words: ::core::option::Option<Node> = if __bare { ::core::option::Option::None } else if __kids.is_empty() { ::core::option::Option::Some(Node::from(::core::clone::Clone::clone(&__word))) } else { ::core::option::Option::Some(Node::from(__kids)) };
        let __shown = $p.icon.take().or_else(|| __bare.then(|| $crate::Visual::from($crate::icons::x())));
        let __icon = $crate::__icon!(__shown, "inline-flex");
        let __hides = __of.is_some().then_some("hide");
        let mut __button: Node = button![
            class: __class, "type": "button", data-close: "", id: $p.look.id.take(), aria-label: __bare.then_some(__word), "popovertarget": __of, "popovertargetaction": __hides,
            $($a)*
            __icon, __words,
        ];
        if let Node::Element { attrs, .. } = &mut __button {
            attrs.retain(|__attr| !__attr.name.starts_with("popovertarget") || __attr.rendered().is_some());
        }
        __button
    }};
    ($($t:tt)*) => { $crate::__go!(@start close CloseBtn; $($t)*) };
}

#[macro_export]
macro_rules! modal {
    (@view $p:ident $a:tt [] []) => { $crate::__modal!(@view $p $a [] []) };
    (@view $p:ident $a:tt [] [$o:expr]) => { $crate::__modal!(@view $p $a [$o] []) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start __modal Modal; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start __modal Modal; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __modal {
    (@view $p:ident $a:tt [] []) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("modal", &__uid);
        let (__own, __caught) = $crate::__modal!(@own $a);
        let __kit = $p.light_kit(&__id);
        let __trigger = $crate::__modal!(@opener $p __id);
        let __led = $crate::__id_in!(&__trigger);
        $p.look.words.extend(__led.is_some().then_some("led"));
        let __mood = $crate::kit::modal::start();
        let __asks = $crate::__modal!(@asks $p);
        let mut __first = ($p.look.has("autofocus") && !__asks).then(|| ::std::format!("{__id}-first"));
        $crate::__modal!(@kids $p, ["popovertarget": __id.clone(), "popovertargetaction": "hide"], __first);
        $p.look.words.extend((!__asks && __first.is_none()).then_some("takes"));
        let (__other, __home) = ($p.onother.clone(), $p.onback.clone());
        let __part = $p.draw(&__kit, &__mood, false);
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::modal::live::Deed, ::otttter::Event)> = ::std::rc::Rc::new(move |__deed, __event| match __deed {
            $crate::kit::modal::live::Deed::Yes => for __call in &__caught { __call.call(::core::clone::Clone::clone(&__event)); },
            $crate::kit::modal::live::Deed::Return => if let ::core::option::Option::Some(__led) = &__led { page::focus(__led) },
            $crate::kit::modal::live::Deed::Other => if let ::core::option::Option::Some(__run) = &__other { __run() },
            $crate::kit::modal::live::Deed::Home => if let ::core::option::Option::Some(__run) = &__home { __run() },
            _ => {}
        });
        Node::from(::std::vec![Node::from(__trigger), $crate::__modal!(@raise __part, __own, __tell)])
    }};
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__modal!(@rich $p $a (::core::option::Option::<State<bool>>::None)) };
    (@view $p:ident $a:tt [$b:expr] $o:tt) => { $crate::__modal!(@rich $p $a (::core::option::Option::Some($b))) };
    (@own [$($a:tt)*]) => {{
        let (__own, __caught) = $crate::__pk_split!([$($a)*], ["click"]);
        (__own, __caught.into_iter().map(|(_, __call)| __call).collect::<::std::vec::Vec<::otttter::EventHandler>>())
    }};
    (@opener $p:ident $id:ident) => {
        $p.trigger.take().map(|__t: Node| {
            let __class = if ::core::matches!(__t, Node::Text(_)) { $p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
            let __aimed = $crate::__aim!(__t, __class, ["popovertarget": $id.clone(), aria-haspopup: "dialog",]);
            $crate::__fill!(__aimed, [id: ::std::format!("{}-trigger", $id),])
        })
    };
    (@asks $p:ident) => {
        $crate::__asks_for_focus!(&$p.kids) || $p.footer.as_ref().is_some_and(|__node| $crate::__asks_for_focus!(::core::slice::from_ref(__node))) || $p.steps.as_ref().is_some_and(|__steps| __steps.0.iter().filter_map(|__step| __step.body.as_ref()).any(|__node| $crate::__asks_for_focus!(::core::slice::from_ref(__node))))
    };
    (@kids $p:ident, [$($t:tt)*], $spot:ident) => {
        let mut __marked = $spot.is_none();
        let __shut: ::std::vec::Vec<::otttter::Attr> = match span![$($t)*] { Node::Element { attrs, .. } => attrs, _ => ::std::vec::Vec::new() };
        $p.kids = ::std::mem::take(&mut $p.kids).into_iter().map(|__kid| __modal_walk(__kid, &__shut, &mut $spot, &mut __marked)).collect();
        if let ::core::option::Option::Some(__steps) = &mut $p.steps {
            for __step in &mut __steps.0 {
                __step.body = __step.body.take().map(|__body| __modal_walk(__body, &__shut, &mut $spot, &mut __marked));
            }
        }
        for __slot in [&mut $p.footer, &mut $p.actions, &mut $p.aside, &mut $p.media] {
            *__slot = __slot.take().map(|__node| __modal_walk(__node, &__shut, &mut ::core::option::Option::None, &mut true));
        }
        if !__marked {
            $spot = ::core::option::Option::None;
        }
        let __holds = __modal_holds(&$p.kids) || $p.footer.as_ref().is_some_and(|__node| __modal_holds(::core::slice::from_ref(__node))) || $p.steps.as_ref().is_some_and(|__steps| __steps.0.iter().filter_map(|__step| __step.body.as_ref()).any(|__node| __modal_holds(::core::slice::from_ref(__node))));
        $p.look.words.extend(__holds.then_some("holds"));
        fn __modal_holds(nodes: &[Node]) -> bool {
            nodes.iter().any(|node| match node {
                Node::Element { attrs, children, .. } => (attrs.iter().any(|attr| attr.name == "data-ml") && attrs.iter().filter_map(|attr| attr.rendered()).any(|(name, value)| name == "popover" && value == "manual")) || __modal_holds(children),
                Node::Fragment(nodes) => __modal_holds(nodes),
                _ => false,
            })
        }
        fn __modal_walk(node: Node, shut: &[::otttter::Attr], first: &mut ::core::option::Option<::std::string::String>, marked: &mut bool) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if attrs.iter().any(|attr| attr.name == "data-close" || attr.name == "data-item") {
                        attrs.retain(|attr| attr.name != "data-close" && attr.name != "data-item");
                        let aimed = attrs.iter().any(|attr| attr.name == "popovertarget" && attr.rendered().is_some());
                        if !aimed {
                            attrs.retain(|attr| attr.name != "popovertarget" && attr.name != "popovertargetaction");
                            let node = Node::Element { tag, attrs, children };
                            return $crate::__pk_merge!(node, shut.to_vec());
                        }
                    }
                    if !*marked && ::core::matches!(tag, "input" | "textarea" | "select") && !attrs.iter().filter_map(|attr| attr.rendered()).any(|(name, value)| name == "disabled" || name == "hidden" || value == "hidden" || value == "radio" || value == "checkbox") {
                        *marked = true;
                        match attrs.iter().find(|attr| attr.name == "id").and_then(|attr| attr.rendered()) {
                            ::core::option::Option::Some((_, own)) => *first = ::core::option::Option::Some(own),
                            ::core::option::Option::None => {
                                attrs.retain(|attr| attr.name != "id");
                                attrs.extend(::core::clone::Clone::clone(first).map(|id| ::otttter::Attr { name: "id", value: ::otttter::Value::Text(id) }));
                            }
                        }
                        attrs.push(::otttter::Attr { name: "autofocus", value: ::otttter::Value::Bool(true) });
                    }
                    let children = children.into_iter().map(|child| __modal_walk(child, shut, first, marked)).collect();
                    Node::Element { tag, attrs, children }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __modal_walk(child, shut, first, marked)).collect()),
                other => other,
            }
        }
    };
    (@raise $part:expr, $own:ident, $tell:ident) => {{
        let mut __mine = $own;
        $crate::kit::alert::raise(
            $part,
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Modal(__deed) = __act else { continue };
                    let __tell = ::core::clone::Clone::clone(&$tell);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __tell(&__deed, __e))) });
                }
                let mut __node = Node::element(__bare.tag, __attrs, __bare.kids);
                if __bare.main {
                    __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __mine));
                }
                match __bare.key {
                    ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __node),
                    ::core::option::Option::None => __node,
                }
            },
            |__svg| markup(__svg),
        )
    }};
    (@rich $p:ident $a:tt ($open:expr)) => {{
        struct __Run {
            kit: $crate::kit::modal::live::Kit,
            mood: State<$crate::kit::modal::live::Mood>,
            calls: ::std::vec::Vec<::otttter::EventHandler>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        fn __go(hub: &__Hub, deed: &$crate::kit::modal::live::Deed, poke: &$crate::kit::modal::live::Poke, event: ::core::option::Option<::otttter::Event>) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __out = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if __out.sure {
                let __event = event.unwrap_or_default();
                for __call in &run.calls {
                    __call.call(::core::clone::Clone::clone(&__event));
                }
            }
            for __call in __out.calls {
                __call();
            }
            if let ::core::option::Option::Some((__name, __text)) = __out.keep {
                storage::local::set(&__name, &__text);
            }
            if let ::core::option::Option::Some(__see) = __out.see {
                let __still = window::scroll();
                page::scroll_into_view(&__see, page::Scroll::Instant);
                page::scroll_to(__still.x, __still.y, page::Scroll::Instant);
            }
            if let ::core::option::Option::Some(__focus) = __out.focus {
                timer::after(0, move || page::focus(&__focus));
            }
            for (__wait, __next) in __out.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, &__poke(), ::core::option::Option::None));
            }
        }
        fn __poke() -> $crate::kit::modal::live::Poke {
            $crate::kit::modal::live::Poke { now: time::now(), ..::core::default::Default::default() }
        }
        fn __draw(mut p: $crate::kit::Modal<Node>, own: ::std::vec::Vec<::otttter::Attr>, calls: ::std::vec::Vec<::otttter::EventHandler>, open: ::core::option::Option<State<bool>>) -> Node {
            use $crate::kit::modal::live::{Deed as __Deed, ModalEnd as __ModalEnd};
            let __uid = uid();
            let __id: ::std::string::String = p.look.id_with("modal", &__uid);
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __scrolled = ::otttter::keep::<::std::rc::Rc<::std::cell::Cell<(f64, bool)>>>(::core::default::Default::default()).get();
            let __mood: State<$crate::kit::modal::live::Mood> = state($crate::kit::modal::start());
            let __asks = $crate::__modal!(@asks p);
            let mut __first = (p.look.has("autofocus") && !__asks).then(|| ::std::format!("{__id}-first"));
            let __trigger = match open {
                ::core::option::Option::None => $crate::__modal!(@opener p __id),
                ::core::option::Option::Some(__open) => p.trigger.take().map(|__t: Node| {
                    let __class = if ::core::matches!(__t, Node::Text(_)) { p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
                    let __aimed = $crate::__aim!(__t, __class, [aria-haspopup: "dialog", aria-expanded: __open.get().to_string(), aria-controls: __id.clone(), onclick: move |_| __open.set(true),]);
                    $crate::__fill!(__aimed, [id: ::std::format!("{__id}-trigger"),])
                }),
            };
            let __back = $crate::__id_in!(&__trigger);
            p.look.words.extend(__back.is_some().then_some("led"));
            let __mine = ::core::clone::Clone::clone(&__hub);
            $crate::__modal!(@kids p, [onclick: move |_| __go(&__mine, &__Deed::Leave(__ModalEnd::Close), &__poke(), ::core::option::Option::None)], __first);
            p.look.words.extend((!__asks && __first.is_none()).then_some("takes"));
            let __bound = open.map(|__open| $crate::kit::modal::live::Bound { on: __open.get(), set: ::std::rc::Rc::new(move |__on| __open.set(__on)) });
            let (__shown, __keys, __hot, __name) = (__bound.as_ref().map(|__bound| __bound.on), p.keys(), p.hotkey.clone(), p.remember.clone());
            let mut __kit = p.kit(&__id, __bound, !calls.is_empty(), __first, __back);
            __kit.scrolled = __scrolled;
            let __done = __kit.done;
            let __part = p.draw(&__kit, &__mood.get(), true);
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, calls }));
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect((), move || {
                let __apple = { let __on = device::platform().to_lowercase(); __on.contains("mac") || __on.contains("iphone") || __on.contains("ipad") };
                __go(&__mine, &__Deed::Wake(__name.as_deref().and_then(storage::local::get), __apple), &__poke(), ::core::option::Option::None);
            });
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect(__shown, move || if let ::core::option::Option::Some(__on) = __shown { __go(&__mine, &__Deed::Told(__on), &__poke(), ::core::option::Option::None) });
            let __mine = ::core::clone::Clone::clone(&__hub);
            effect(__done, move || __go(&__mine, &__Deed::Done(__done), &__poke(), ::core::option::Option::None));
            if let ::core::option::Option::Some(__keys) = __keys {
                let __mine = ::core::clone::Clone::clone(&__hub);
                hotkey(&__keys, move || {
                    let __up = __mine.borrow().as_ref().is_some_and(|__run| { let __now = __run.mood.get(); __now.open && !__now.inner && __now.asks.is_none() });
                    if __up {
                        __go(&__mine, &__Deed::Yes, &__poke(), ::core::option::Option::None);
                    }
                });
            }
            if let (::core::option::Option::Some(__hot), ::core::option::Option::Some(__open)) = (__hot, open) {
                hotkey(&__hot, move || __open.set(true));
            }
            let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::modal::live::Deed, ::otttter::Event)> = ::std::rc::Rc::new(move |__deed, __e| {
                let __poke = $crate::kit::modal::live::Poke { now: time::now(), key: ::core::clone::Clone::clone(&__e.key), at: (__e.x, __e.y), buttons: __e.buttons, scroll: __e.scroll_top, checked: __e.checked };
                __go(&__hub, __deed, &__poke, ::core::option::Option::Some(__e))
            });
            Node::from(::std::vec![Node::from(__trigger), $crate::__modal!(@raise __part, own, __tell)])
        }
        let (__own, __calls) = $crate::__modal!(@own $a);
        __draw($p, __own, __calls, $open)
    }};
}
