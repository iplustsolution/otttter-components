use std::rc::Rc;

use crate::kit::cx;
use crate::{Look, Num, Strs, Variant};

pub mod draw;
pub mod item;
pub mod live;
pub mod words;

pub use draw::Slots;
pub use item::{CtxHit, CtxItem, CtxItems, CtxPick};
pub use live::{Deed, Deeds, Mood, Tap};
pub use words::CtxWords;

use words::{Speech, Word};

pub type CtxOpens = Rc<dyn Fn(CtxHit)>;
pub type CtxPicks = Rc<dyn Fn(CtxPick)>;
pub type CtxCloses = Rc<dyn Fn(String)>;

pub fn opens(tell: impl Fn(CtxHit) + 'static) -> CtxOpens {
    Rc::new(tell)
}

pub fn picks(tell: impl Fn(CtxPick) + 'static) -> CtxPicks {
    Rc::new(tell)
}

pub fn closes(tell: impl Fn(String) + 'static) -> CtxCloses {
    Rc::new(tell)
}

pub const SKINS: [&str; 7] = ["aurora", "neon", "clay", "crystal", "terminal", "sketch", "paper"];
const PIE: usize = 8;
const AREA: &str = "block min-w-0 outline-none [anchor-name:--ctx-area] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-orange-600 [@media(pointer:coarse)]:select-none [@media(pointer:coarse)]:[-webkit-touch-callout:none]";
const BOX: &str = "grid min-h-40 w-full select-none place-items-center rounded-2xl border-2 border-dashed border-stone-900/15 bg-stone-900/[0.02] p-6 text-center text-sm font-medium text-stone-500 dark:border-white/15 dark:bg-white/[0.03] dark:text-stone-400";

props! {
    Ctxmenu [
        "head", "search", "lift", "still", "radial", "native_twice", "page", "recent", "noring", "haptic", "sound", "disabled", "inline",
        "aurora", "neon", "clay", "crystal", "terminal", "sketch", "paper",
    ] {
        area: N,
        hint: String,
        label: String,
        title: String,
        text: String,
        image: String,
        header: N,
        foot: N,
        items: CtxItems,
        quick: CtxItems,
        reactions: Strs,
        picked: Strs,
        delay: Num,
        width: Num,
        remember: String,
        lang: String,
        words: CtxWords,
        disabled: bool,
        area_class: String,
        panel_class: String,
        row_class: String,
        onopen: CtxOpens,
        onpick: CtxPicks,
        onclose: CtxCloses,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thing {
    pub id: String,
    pub hit: CtxHit,
    pub still: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stop {
    pub key: String,
    pub id: String,
    pub label: String,
    pub lane: bool,
}

pub struct Kit {
    pub uid: String,
    pub id: String,
    pub things: Vec<Thing>,
    pub kids: Vec<Stop>,
    pub focusable: bool,
    look: Look,
    speech: Speech,
    items: Vec<CtxItem>,
    quick: Vec<CtxItem>,
    reactions: Vec<String>,
    picked: Vec<String>,
    own: CtxHit,
    label: Option<String>,
    hint: Option<String>,
    delay: u32,
    width: Option<f64>,
    remember: Option<String>,
    off: bool,
    bare: bool,
    born: usize,
    area_class: Option<String>,
    panel_class: Option<String>,
    row_class: Option<String>,
    onopen: Option<CtxOpens>,
    onpick: Option<CtxPicks>,
    onclose: Option<CtxCloses>,
}

impl Kit {
    pub fn new<N>(p: &mut Ctxmenu<N>, uid: &str) -> Kit {
        let look = p.look.clone();
        Kit {
            uid: uid.into(),
            id: look.id_with("ctxmenu", uid),
            things: Vec::new(),
            kids: Vec::new(),
            born: 0,
            focusable: p.area.is_none(),
            speech: Speech { lang: p.lang.take().unwrap_or_default(), own: p.words.take().unwrap_or_default() },
            items: p.items.take().unwrap_or_default().0,
            quick: p.quick.take().unwrap_or_default().0,
            reactions: p.reactions.take().map(|all| all.0).unwrap_or_default(),
            picked: p.picked.take().map(|all| all.0).unwrap_or_default(),
            own: CtxHit { label: p.title.take().unwrap_or_default(), text: p.text.take().unwrap_or_default(), image: p.image.take().unwrap_or_default(), ..CtxHit::default() },
            label: p.label.take(),
            hint: p.hint.take(),
            delay: p.delay.take().map_or(480, |delay| delay.get().clamp(200.0, 3000.0) as u32),
            width: p.width.take().map(|width| width.get().clamp(120.0, 640.0)),
            remember: p.remember.take(),
            off: p.disabled == Some(true) || look.has("disabled"),
            bare: p.header.is_none() && p.foot.is_none() && p.kids.is_empty(),
            area_class: p.area_class.take(),
            panel_class: p.panel_class.take(),
            row_class: p.row_class.take(),
            onopen: p.onopen.take(),
            onpick: p.onpick.take(),
            onclose: p.onclose.take(),
            look,
        }
    }

    pub fn area_id(&self) -> String {
        format!("{}-area", self.id)
    }

    pub fn row_id(&self, key: &str) -> String {
        format!("{}-i-{key}", self.id)
    }

    pub fn lift_id(&self, up: bool) -> String {
        format!("{}-{}", self.id, if up { "lift" } else { "drop" })
    }

    pub fn remembers(&self) -> Option<&str> {
        self.remember.as_deref()
    }

    pub fn feels(&self) -> (bool, bool) {
        (self.look.has("haptic"), self.look.has("sound"))
    }

    pub fn off(&self) -> bool {
        self.off
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn inline(&self) -> bool {
        self.has("inline")
    }

    fn radial(&self) -> bool {
        self.has("radial") && !self.items.is_empty()
    }

    fn area_classes(&self) -> String {
        let more = if self.has("page") { "min-h-dvh" } else { "" };
        crate::tw(&cx(&[AREA, more]), self.area_class.as_deref())
    }

    fn skins(&self) -> Option<String> {
        let mut all: Vec<&str> = SKINS.iter().copied().filter(|skin| self.has(skin)).collect();
        match self.look.variant {
            Some(Variant::Glass) => all.push("glass"),
            Some(Variant::Solid) => all.push("solid"),
            _ => {}
        }
        (!all.is_empty()).then(|| all.join(" "))
    }

    fn name(&self) -> String {
        self.label.clone().unwrap_or_else(|| self.speech.say(Word::Name))
    }

    fn told(&self, text: &str, hit: &CtxHit) -> String {
        if !text.contains('{') {
            return text.into();
        }
        text.replace("{name}", &hit.label).replace("{n}", &hit.count().max(1).to_string())
    }

    fn hit(&self, thing: Option<usize>, x: f64, y: f64) -> CtxHit {
        let mut hit = thing.and_then(|at| self.things.get(at)).map_or_else(|| self.own.clone(), |thing| thing.hit.clone());
        hit.ids = if thing.is_none() || (self.picked.len() > 1 && self.picked.contains(&hit.id)) {
            self.picked.clone()
        } else if hit.id.is_empty() {
            Vec::new()
        } else {
            vec![hit.id.clone()]
        };
        hit.x = x;
        hit.y = y;
        hit
    }

    fn lane(&self, lane: char) -> &[CtxItem] {
        match lane {
            'i' => &self.items,
            'q' => &self.quick,
            _ => &[],
        }
    }

    fn find(&self, key: &str) -> Option<&CtxItem> {
        let mut letters = key.chars();
        let mut items = self.lane(letters.next()?);
        let mut found = None;
        for step in letters.as_str().split('-') {
            let item = items.get(step.parse::<usize>().ok()?)?;
            items = &item.under;
            found = Some(item);
        }
        found
    }

    fn below(&self, parent: &str, hit: &CtxHit) -> Vec<(String, &CtxItem)> {
        let (items, lead): (&[CtxItem], String) = match parent {
            "" | "i" => (&self.items, "i".into()),
            "q" => (&self.quick, "q".into()),
            _ => (self.find(parent).map_or(&[], |item| &item.under), format!("{parent}-")),
        };
        let mut out: Vec<(String, &CtxItem)> = Vec::new();
        for (at, item) in items.iter().enumerate().filter(|(_, item)| item.fits(hit)) {
            let split = item.kind != item::CtxKind::Row;
            if split {
                while out.last().is_some_and(|(_, last)| last.kind == item::CtxKind::Title || (last.kind == item::CtxKind::Line && item.kind == item::CtxKind::Line)) {
                    out.pop();
                }
            }
            if !(item.kind == item::CtxKind::Line && out.is_empty()) {
                out.push((format!("{lead}{at}"), item));
            }
        }
        while out.last().is_some_and(|(_, last)| last.kind != item::CtxKind::Row) {
            out.pop();
        }
        out
    }

    fn found(&self, mood: &Mood) -> Vec<(String, &CtxItem, String)> {
        let mut out = Vec::new();
        self.dig("", "", mood, &mut out);
        out
    }

    fn dig<'a>(&'a self, parent: &str, trail: &str, mood: &Mood, out: &mut Vec<(String, &'a CtxItem, String)>) {
        for (key, item) in self.below(parent, &mood.hit) {
            if item.kind != item::CtxKind::Row {
                continue;
            }
            let label = self.told(&item.label, &mood.hit);
            let full = if trail.is_empty() { label } else { format!("{trail} › {label}") };
            if item.under.is_empty() {
                if crate::kit::overlay::matches(&format!("{full} {}", item.hint), &mood.query) {
                    out.push((key, item, trail.to_string()));
                }
            } else {
                self.dig(&key, &full, mood, out);
            }
        }
    }

    fn again(&self, mood: &Mood) -> Option<&CtxItem> {
        let key = mood.recent.as_deref().filter(|_| self.has("recent"))?;
        self.find(key).filter(|item| item.fits(&mood.hit) && item.off.is_none() && item.kind == item::CtxKind::Row && item.under.is_empty())
    }

    fn real<'a>(&self, mood: &'a Mood, key: &'a str) -> &'a str {
        if key == "a" {
            mood.recent.as_deref().unwrap_or(key)
        } else {
            key
        }
    }

    fn stop(&self, key: String, label: String, lane: bool) -> Stop {
        Stop { id: self.row_id(&key), key, label, lane }
    }

    pub fn stops(&self, mood: &Mood, parent: &str) -> Vec<Stop> {
        let hit = &mood.hit;
        let rows = |parent: &str, lane: bool| {
            let all: Vec<Stop> = self
                .below(parent, hit)
                .into_iter()
                .filter(|(_, item)| item.kind == item::CtxKind::Row)
                .map(|(key, item)| self.stop(key, self.told(&item.label, hit), lane))
                .collect();
            all
        };
        if !parent.is_empty() {
            return rows(parent, false).into_iter().take(if self.radial() { PIE } else { usize::MAX }).collect();
        }
        if !mood.query.trim().is_empty() {
            return self.found(mood).into_iter().map(|(key, item, _)| self.stop(key, self.told(&item.label, hit), false)).collect();
        }
        if self.radial() {
            return rows("i", false).into_iter().take(PIE).collect();
        }
        let mut all: Vec<Stop> = self.reactions.iter().enumerate().map(|(at, sign)| self.stop(format!("r{at}"), sign.clone(), true)).collect();
        all.extend(rows("q", true));
        all.extend(self.again(mood).map(|item| self.stop("a".into(), self.told(&item.label, hit), false)));
        all.extend(rows("i", false));
        all.extend(self.kids.iter().cloned());
        all
    }
}

fn parent(key: &str) -> &str {
    key.rsplit_once('-').map_or("", |(parent, _)| parent)
}

fn lineage(key: &str) -> Vec<String> {
    key.match_indices('-').map(|(at, _)| key[..at].to_string()).collect()
}

#[macro_export]
macro_rules! ctxmenu {
    (@view $p:ident [$($a:tt)*] $b:tt [$($o:tt)*]) => { $crate::__ctx_bound!($p [$($a)*] [$($o)*]) };
    ($($t:tt)*) => { $crate::__go!(@start ctxmenu Ctxmenu; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ctx_bound {
    ($p:ident $a:tt [{open $v:expr} $($o:tt)*]) => {{
        let __bound = $v;
        $crate::__ctx_run!($p $a __bound)
    }};
    ($p:ident $a:tt [$x:tt $($o:tt)*]) => { $crate::__ctx_bound!($p $a [$($o)*]) };
    ($p:ident $a:tt []) => {{
        let __own = state(false);
        $crate::__ctx_run!($p $a __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ctx_run {
    ($p:ident [$($a:tt)*] $open:ident) => {{
        type __Kit = $crate::kit::ctx::Kit;
        type __Mood = $crate::kit::ctx::Mood;
        type __Deed = $crate::kit::ctx::Deed;
        struct __Run {
            kit: __Kit,
            mood: State<__Mood>,
            read: ::std::boxed::Box<dyn ::core::ops::Fn() -> bool>,
            write: ::std::boxed::Box<dyn ::core::ops::Fn(bool)>,
        }
        fn __tap(e: ::otttter::Event, deed: &__Deed) -> $crate::kit::ctx::Tap {
            let __view = if deed.measures() { window::size() } else { window::Size { width: 0.0, height: 0.0 } };
            let __apple = deed.measures() && $crate::kit::ctx::live::apple(&device::platform());
            $crate::kit::ctx::Tap { x: e.x, y: e.y, button: e.button, buttons: e.buttons, ctrl: e.ctrl, alt: e.alt, meta: e.meta, shift: e.shift, key: e.key, value: e.value, touch: e.pointer_type == "touch", touches: e.touches, now: time::now(), wide: __view.width, high: __view.height, apple: __apple }
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &__Deed, event: ::otttter::Event) {
            let __before = run.mood.get();
            let mut __mood = ::core::clone::Clone::clone(&__before);
            let __deeds = run.kit.act(&mut __mood, deed, &__tap(event, deed));
            let __on = __mood.on;
            if __mood != __before {
                if let (::core::option::Option::Some(__name), true) = (run.kit.remembers(), __mood.recent != __before.recent) {
                    storage::local::set(__name, __mood.recent.as_deref().unwrap_or_default());
                }
                run.mood.set(__mood);
            }
            if (run.read)() != __on && !run.kit.inline() {
                (run.write)(__on);
            }
            if let ::core::option::Option::Some(__up) = __deeds.lift {
                ::otttter::functions::files::ask(&run.kit.lift_id(__up));
            }
            for __id in &__deeds.focus {
                page::focus(__id);
            }
            let (__haptic, __sound) = run.kit.feels();
            if __deeds.buzz && __haptic {
                vibrate::pulse(10);
            }
            if let (::core::option::Option::Some(__tone), true) = (__deeds.tone, __sound) {
                audio::play(&audio::Tone { frequency: __tone, milliseconds: 45, volume: 0.06, ..::core::default::Default::default() });
            }
            for (__wait, __next) in __deeds.later {
                let __mine = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || __go(&__mine, &__next, ::core::default::Default::default()));
            }
            for __call in __deeds.calls {
                __call();
            }
        }
        fn __hear(run: &::std::rc::Rc<__Run>, name: &'static str, deed: __Deed) -> ::otttter::Attr {
            let __mine = ::std::rc::Rc::clone(run);
            ::otttter::Attr { name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __go(&__mine, &deed, __e))) }
        }
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::core::option::Option<::std::string::String> {
            attrs.iter().find(|__a| __a.name == name).and_then(|__a| match &__a.value {
                ::otttter::Value::Text(__text) => ::core::option::Option::Some(::core::clone::Clone::clone(__text)),
                ::otttter::Value::Bool(true) => ::core::option::Option::Some(::std::string::String::new()),
                _ => ::core::option::Option::None,
            })
        }
        fn __name_it(attrs: &mut ::std::vec::Vec<::otttter::Attr>, name: &'static str, text: ::std::string::String) {
            match attrs.iter_mut().find(|__a| __a.name == name) {
                ::core::option::Option::Some(__a) => __a.value = ::otttter::Value::Text(text),
                ::core::option::Option::None => attrs.push(::otttter::Attr { name, value: ::otttter::Value::Text(text) }),
            }
        }
        fn __letters(node: &Node, out: &mut ::std::string::String) {
            match node {
                Node::Text(__text) => { out.push_str(__text); out.push(' '); }
                Node::Element { children, .. } | Node::Fragment(children) => children.iter().for_each(|__kid| __letters(__kid, out)),
                _ => {}
            }
        }
        fn __things(node: &mut Node, kit: &mut __Kit, inner: bool) {
            match node {
                Node::Element { tag, attrs, children } => {
                    if __said(attrs, "data-ctx-layer").is_some() {
                        return;
                    }
                    let __inner = inner || __said(attrs, "data-ctx-root").is_some();
                    kit.focusable = kit.focusable && !$crate::kit::ctx::live::reachable(tag, __said(attrs, "tabindex").as_deref());
                    if !__inner {
                        if let ::core::option::Option::Some(__kind) = __said(attrs, "data-ctx") {
                            let __id = kit.thing(&__kind, |__name| __said(attrs, __name));
                            __name_it(attrs, "data-cx-t", (kit.things.len() - 1).to_string());
                            __name_it(attrs, "id", __id);
                        }
                    }
                    children.iter_mut().for_each(|__kid| __things(__kid, kit, __inner));
                }
                Node::Fragment(__kids) => __kids.iter_mut().for_each(|__kid| __things(__kid, kit, inner)),
                _ => {}
            }
        }
        fn __tie(node: &mut Node, run: &::std::rc::Rc<__Run>) {
            match node {
                Node::Element { tag, attrs, children } => {
                    if __said(attrs, "data-ctx-layer").is_some() {
                        return;
                    }
                    let __zone = __said(attrs, "data-native").is_some();
                    if __zone || $crate::kit::ctx::live::writes(tag, __said(attrs, "contenteditable").as_deref(), __said(attrs, "type").as_deref()) {
                        let mut __more = ::std::vec![__hear(run, "touchstart", __Deed::Still)];
                        if __zone {
                            __more.extend([__hear(run, "mousedown", __Deed::Zone), __hear(run, "mouseup", __Deed::Zone)]);
                        } else {
                            __more.extend([__hear(run, "focus", __Deed::Free(true)), __hear(run, "blur", __Deed::Free(false))]);
                        }
                        $crate::__app_merge!(attrs, __more);
                    }
                    if let ::core::option::Option::Some(__at) = __said(attrs, "data-cx-t").filter(|_| __said(attrs, "data-ctx-root").is_none()).and_then(|__at| __at.parse::<usize>().ok()) {
                        let mut __more = ::std::vec![__hear(run, "touchstart", __Deed::Touch(::core::option::Option::Some(__at))), __hear(run, "focus", __Deed::Near(::core::option::Option::Some(__at)))];
                        if !run.mood.get().free {
                            __more.push(__hear(run, "contextmenu", __Deed::Menu(::core::option::Option::Some(__at))));
                        }
                        $crate::__app_merge!(attrs, __more);
                    }
                    if __said(attrs, "data-ctx-root").is_none() {
                        children.iter_mut().for_each(|__kid| __tie(__kid, run));
                    }
                }
                Node::Fragment(__kids) => __kids.iter_mut().for_each(|__kid| __tie(__kid, run)),
                _ => {}
            }
        }
        fn __rows(node: &mut Node, kit: &mut __Kit) {
            match node {
                Node::Element { tag: _, attrs, children } => {
                    if $crate::kit::ctx::live::row(__said(attrs, "data-item").is_some(), __said(attrs, "role").as_deref()) {
                        let mut __text = __said(attrs, "aria-label").unwrap_or_default();
                        if __text.is_empty() {
                            children.iter().for_each(|__kid| __letters(__kid, &mut __text));
                        }
                        let __off = __said(attrs, "disabled").is_some() || __said(attrs, "aria-disabled").as_deref() == ::core::option::Option::Some("true");
                        let __id = kit.kid(__said(attrs, "id"), __text, __off);
                        __name_it(attrs, "id", __id);
                        return;
                    }
                    if __said(attrs, "role").as_deref() != ::core::option::Option::Some("menu") {
                        children.iter_mut().for_each(|__kid| __rows(__kid, kit));
                    }
                }
                Node::Fragment(__kids) => __kids.iter_mut().for_each(|__kid| __rows(__kid, kit)),
                _ => {}
            }
        }
        fn __tie_rows(node: &mut Node, run: &::std::rc::Rc<__Run>, deep: bool) {
            match node {
                Node::Element { tag: _, attrs, children } => {
                    if $crate::kit::ctx::live::row(__said(attrs, "data-item").is_some(), __said(attrs, "role").as_deref()) {
                        let __key = __said(attrs, "id").and_then(|__id| run.kit.key_of(&__id));
                        let __stays = __said(attrs, "aria-haspopup").is_some() || __said(attrs, "data-stay").is_some();
                        let mut __more = ::std::vec::Vec::new();
                        if let (::core::option::Option::Some(__key), false) = (__key, deep) {
                            __more.push(__hear(run, "pointermove", __Deed::Over(::core::clone::Clone::clone(&__key))));
                            __more.push(__hear(run, "pointerup", __Deed::Release(__key)));
                            __more.push(__hear(run, "keydown", __Deed::Key));
                        }
                        if !__stays {
                            __more.push(__hear(run, "click", __Deed::Done));
                        }
                        $crate::__app_merge!(attrs, __more);
                    }
                    let __deep = deep || __said(attrs, "role").as_deref() == ::core::option::Option::Some("menu");
                    children.iter_mut().for_each(|__kid| __tie_rows(__kid, run, __deep));
                }
                Node::Fragment(__kids) => __kids.iter_mut().for_each(|__kid| __tie_rows(__kid, run, deep)),
                _ => {}
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Ctx(__deed) = __act {
                    __attrs.push(__hear(run, __event, __deed));
                }
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, ::std::mem::take(own));
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(mut p: $crate::kit::Ctxmenu<Node>, read: ::std::boxed::Box<dyn ::core::ops::Fn() -> bool>, write: ::std::boxed::Box<dyn ::core::ops::Fn(bool)>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood: State<__Mood> = state(::core::default::Default::default());
            let mut __kit = __Kit::new(&mut p, &__uid);
            let __seen = __mood.get();
            let __wanted = read();
            let mut __slots = $crate::kit::ctx::Slots { area: p.area.take(), header: p.header.take(), foot: p.foot.take(), kids: ::std::mem::take(&mut p.kids) };
            if let ::core::option::Option::Some(__area) = &mut __slots.area {
                __kit.focusable = true;
                __things(__area, &mut __kit, false);
            }
            __slots.kids.iter_mut().for_each(|__kid| __rows(__kid, &mut __kit));
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, read, write });
            if !__run.kit.off() {
                __slots.area.iter_mut().for_each(|__area| __tie(__area, &__run));
            }
            let __placed = __run.kit.inline();
            if __seen.up || __placed {
                __slots.kids.iter_mut().for_each(|__kid| __tie_rows(__kid, &__run, false));
            }
            let __mine = ::std::rc::Rc::clone(&__run);
            effect(__wanted, move || {
                if __mine.mood.get().on != __wanted && !__placed {
                    __go(&__mine, &__Deed::Outside(__wanted), ::core::default::Default::default());
                }
            });
            if __placed {
                let __mine = ::std::rc::Rc::clone(&__run);
                effect((), move || __go(&__mine, &__Deed::Meet, ::core::default::Default::default()));
            }
            let __mine = ::std::rc::Rc::clone(&__run);
            let __floats = __seen.on && !__placed;
            effect_with_cleanup(__floats, move || {
                let __watches = if __floats {
                    let (__from, __view) = (window::scroll(), window::size());
                    let __other = ::std::rc::Rc::clone(&__mine);
                    ::std::vec![
                        window::watch_scroll(move |__now| {
                            if (__now.y - __from.y).abs() + (__now.x - __from.x).abs() > 8.0 {
                                __go(&__mine, &__Deed::Roll, ::core::default::Default::default());
                            }
                        }),
                        window::watch_resize(move |__now| {
                            if (__now.width - __view.width).abs() > 1.0 {
                                __go(&__other, &__Deed::Roll, ::core::default::Default::default());
                            }
                        }),
                    ]
                } else {
                    ::std::vec::Vec::new()
                };
                move || __watches.iter().for_each(|__watch| __watch.stop())
            });
            if let ::core::option::Option::Some(__name) = __run.kit.remembers().map(::std::string::String::from) {
                let __mine = ::std::rc::Rc::clone(&__run);
                effect((), move || {
                    if let ::core::option::Option::Some(__text) = storage::local::get(&__name) {
                        __go(&__mine, &__Deed::Recall(__text), ::core::default::Default::default());
                    }
                });
            }
            let __part = __run.kit.draw(&__seen, __slots);
            __node(__part, &__run, &mut own)
        }
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __draw($p, ::std::boxed::Box::new(move || $open.get()), ::std::boxed::Box::new(move |__new| $open.set(__new)), __attrs)
    }};
}
