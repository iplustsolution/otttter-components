use std::rc::Rc;

use super::sect::{Bell, Run};
use super::{pager_css, Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use crate::{Num, Nums};

mod draw;
pub mod item;
pub mod sums;
pub mod words;

use item::PageItems;
use words::{backward, word, Word};

const FAR: usize = 5;
const FADE: u32 = 12_000;
const USUAL: usize = 10;

pub type Spot = Rc<dyn Fn() -> usize>;

#[derive(Clone)]
pub struct Tie {
    pub now: usize,
    pub set: Bell<usize>,
}

pub fn tied(now: usize, set: impl Fn(usize) + 'static) -> Tie {
    Tie { now, set: Rc::new(set) }
}

props! {
    Pager [
        "simple", "edges", "spaced", "dots", "progress", "compact", "cards", "scrub", "more", "infinite", "cursor",
        "range", "jump", "leap", "named", "split", "sticky", "full", "back", "keys", "address", "loading", "disabled", "haptic", "sound",
        "glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch"
    ] {
        page: Num,
        pages: Num,
        total: Num,
        per: Num,
        sizes: Nums,
        tie: Tie,
        href: String,
        here: String,
        items: PageItems,
        siblings: Num,
        ends: Num,
        off: Nums,
        marks: Nums,
        before: String,
        after: String,
        auto: Num,
        loading: bool,
        disabled: bool,
        failed: String,
        label: String,
        lang: String,
        prev: String,
        next: String,
        what: String,
        summary: String,
        remember: String,
        param: String,
        top: String,
        hotkey: String,
        item_class: String,
        change: Bell<usize>,
        onsize: Bell<usize>,
        onturn: Bell<String>,
        onmore: Run,
        onretry: Run,
        bound: bool,
        awake: bool,
        spot: Spot,
    }
}

macro_rules! bare {
    ($p:ident: $($field:ident)*) => { Pager { look: $p.look, kids: Vec::new(), $($field: $p.$field,)* } };
}

impl<N> Pager<N> {
    fn bare(self) -> Pager<()> {
        bare!(self: page pages total per sizes tie href here items siblings ends off marks before after auto loading disabled failed label lang prev next what summary
            remember param top hotkey item_class change onsize onturn onmore onretry bound awake spot)
    }

    pub fn linked(&self) -> bool {
        let heard = self.change.is_some() || self.onmore.is_some() || self.onturn.is_some();
        self.bound != Some(true) && (self.href.is_some() || !heard)
    }

    pub fn pattern(&self) -> &str {
        self.href.as_deref().unwrap_or("?page=")
    }

    pub fn start(&self) -> usize {
        let found = || {
            let here = self.here.as_deref()?;
            let named = self.items.as_ref().and_then(|items| items.0.iter().position(|item| item.href.as_deref().is_some_and(|href| sums::same(href, here))));
            named.map(|at| at + 1).or_else(|| sums::found(self.pattern(), here))
        };
        sums::whole(self.page).map(sums::narrow).or_else(found).unwrap_or(1).max(1)
    }

    pub fn listed(&self) -> Vec<usize> {
        let mut sizes: Vec<usize> = self.sizes.iter().flat_map(|sizes| &sizes.0).filter(|size| **size >= 1.0).map(|size| sums::narrow(*size as u64)).collect();
        sizes.sort_unstable();
        sizes.dedup();
        sizes
    }

    pub fn size(&self, chosen: Option<usize>) -> usize {
        let given = sums::whole(self.per).map(sums::narrow).filter(|size| *size > 0);
        self.tie.as_ref().map(|tie| tie.now).or(chosen).or(given).or_else(|| self.listed().first().copied()).unwrap_or(USUAL).max(1)
    }

    pub fn count(&self, chosen: Option<usize>) -> usize {
        let named = self.items.as_ref().map(|items| items.0.len().max(1));
        let told = sums::whole(self.pages).map(|pages| sums::narrow(pages).max(1));
        sums::whole(self.total).map(|total| sums::pages(total, self.size(chosen))).or(told).or(named).unwrap_or(1)
    }

    pub fn param(&self) -> String {
        self.param.clone().filter(|name| !name.trim().is_empty()).unwrap_or_else(|| "page".into())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Go(usize),
    Pick(usize),
    Step(bool),
    Key(bool),
    Edge(bool),
    Type,
    TypeKey,
    Jump,
    Seek,
    Size(usize),
    Drag,
    Drop,
    More,
    Near,
    Retry,
    Turn(String),
    Busy(bool),
    Back,
    Fade(u32),
    Walk(String, usize, usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub typed: String,
    pub wrong: usize,
    pub bad: bool,
    pub from: Option<usize>,
    pub ahead: Option<bool>,
    pub size: Option<usize>,
    pub drag: Option<usize>,
    pub busy: bool,
    pub autos: usize,
}

pub struct Kit {
    p: Pager<()>,
    id: String,
    uid: String,
    linked: bool,
}

impl Kit {
    pub fn new<N>(mut p: Pager<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let id = p.look.id.clone().unwrap_or_else(|| uid.to_string());
        let linked = p.linked();
        (Kit { p: p.bare(), id, uid: uid.to_string(), linked }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn lang(&self) -> Option<&str> {
        self.p.lang.as_deref()
    }

    fn word(&self, which: Word) -> &'static str {
        word(self.lang(), which)
    }

    fn loading(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn still(&self) -> bool {
        self.p.disabled.unwrap_or_else(|| self.has("disabled"))
    }

    fn size(&self, mood: &Mood) -> usize {
        self.p.size(mood.size)
    }

    fn pages(&self, mood: &Mood) -> usize {
        self.p.count(mood.size)
    }

    fn shut(&self, page: usize) -> bool {
        let named = self.p.items.as_ref().and_then(|items| items.0.get(page - 1)).is_some_and(|item| item.off);
        named || self.p.off.as_ref().is_some_and(|off| off.0.contains(&(page as f64)))
    }

    fn beyond(&self, page: usize, pages: usize, ahead: bool) -> Option<usize> {
        let most = self.p.items.as_ref().map_or(0, |items| items.0.len()) + self.p.off.as_ref().map_or(0, |off| off.0.len()) + 1;
        let mut at = page;
        for _ in 0..most {
            at = if ahead { at.checked_add(1).filter(|at| *at <= pages)? } else { at.checked_sub(1).filter(|at| *at > 0)? };
            if !self.shut(at) {
                return Some(at);
            }
        }
        None
    }

    fn address(&self, page: usize, mood: &Mood) -> Option<String> {
        let own = self.p.items.as_ref().and_then(|items| items.0.get(page - 1)).and_then(|item| item.href.as_deref());
        match own {
            Some(own) => sums::clean(own),
            None => sums::address(self.p.pattern(), &page.to_string(), self.sized(mood)),
        }
    }

    fn sized(&self, mood: &Mood) -> Option<usize> {
        (self.p.sizes.is_some() || self.p.pattern().contains("{size}")).then(|| self.size(mood))
    }

    fn ended(&self, now: usize, pages: usize) -> bool {
        if self.has("cursor") {
            self.p.after.as_deref().unwrap_or_default().is_empty()
        } else {
            now >= pages
        }
    }

    fn go(&self, mind: &mut Mind, now: usize, to: usize, out: &mut Deeds<usize>) {
        let pages = self.pages(&mind.pager);
        let to = to.clamp(1, pages);
        if self.still() || to == now || self.shut(to) {
            return;
        }
        if self.linked {
            out.ask = self.address(to, &mind.pager).map(|address| Ask::See("go".into(), address));
            return;
        }
        mind.pager.ahead = Some(to > now);
        mind.pager.from = None;
        if self.has("back") && to.abs_diff(now) >= FAR {
            mind.pager.from = Some(now);
            out.later.push((FADE, Act::Pager(Deed::Fade(mind.renew()))));
        }
        self.tell(to, out);
        out.tone = Some(if to > now { 660.0 } else { 520.0 });
    }

    fn tell(&self, to: usize, out: &mut Deeds<usize>) {
        out.value = Some(to);
        if let Some(change) = self.p.change.clone() {
            out.call(move || change(to));
        }
    }

    fn more(&self, mind: &mut Mind, now: usize, out: &mut Deeds<usize>) -> bool {
        if self.loading() || self.still() || self.linked || self.p.failed.is_some() || self.ended(now, self.pages(&mind.pager)) {
            return false;
        }
        self.tell(now.saturating_add(1), out);
        if let Some(more) = self.p.onmore.clone() {
            out.call(move || more());
        }
        true
    }

    fn jump(&self, mind: &mut Mind, now: usize, text: &str, out: &mut Deeds<usize>) {
        if text.trim().is_empty() {
            return;
        }
        let pages = self.pages(&mind.pager);
        match sums::typed(text, pages).filter(|to| !self.shut(*to)) {
            Some(to) => {
                mind.pager.typed.clear();
                mind.pager.bad = false;
                self.go(mind, now, to, out);
            }
            None => {
                mind.pager.bad = true;
                mind.pager.wrong = mind.pager.wrong.wrapping_add(1);
                out.tone = Some(220.0);
            }
        }
    }

    fn resize(&self, mind: &mut Mind, now: usize, size: usize, out: &mut Deeds<usize>) {
        let old = self.size(&mind.pager);
        if size == old || size == 0 || self.still() {
            return;
        }
        let to = sums::moved(now, old, size);
        mind.pager.size = Some(size);
        mind.pager.from = None;
        if let Some(tie) = self.p.tie.clone() {
            out.call(move || (tie.set)(size));
        }
        if let Some(told) = self.p.onsize.clone() {
            out.call(move || told(size));
        }
        if to != now {
            self.tell(to, out);
        }
    }
}

impl Engine for Kit {
    type Value = usize;

    fn act(&self, mind: &mut Mind, value: &usize, act: &Act, press: &Press) -> Deeds<usize> {
        let mut out = Deeds::default();
        let Act::Pager(deed) = act else {
            return out;
        };
        let pages = self.pages(&mind.pager);
        let now = if self.has("cursor") { (*value).max(1) } else { (*value).clamp(1, pages) };
        match deed {
            Deed::Go(to) => self.go(mind, now, *to, &mut out),
            Deed::Pick(to) => {
                self.go(mind, now, *to, &mut out);
                out.focus = out.value.map(|to| format!("{}-p{to}", self.id));
            }
            Deed::Step(ahead) => {
                if let Some(to) = self.beyond(now, pages, *ahead) {
                    self.go(mind, now, to, &mut out);
                }
            }
            Deed::Key(ahead) if !mind.pager.busy => {
                if let Some(to) = self.beyond(now, pages, *ahead) {
                    self.go(mind, now, to, &mut out);
                }
            }
            Deed::Edge(ahead) if !mind.pager.busy => {
                let from = if *ahead { pages.saturating_add(1) } else { 0 };
                if let Some(to) = self.beyond(from, pages, !*ahead) {
                    self.go(mind, now, to, &mut out);
                }
            }
            Deed::Key(_) | Deed::Edge(_) => {}
            Deed::Type => {
                mind.pager.typed = press.value.chars().take(20).collect();
                mind.pager.bad = false;
            }
            Deed::TypeKey => match press.key.as_str() {
                "Enter" => self.jump(mind, now, &press.value, &mut out),
                "Escape" => {
                    mind.pager.typed.clear();
                    mind.pager.bad = false;
                }
                _ => {}
            },
            Deed::Jump => {
                let text = mind.pager.typed.clone();
                self.jump(mind, now, &text, &mut out);
                out.focus = Some(format!("{}-to", self.id));
            }
            Deed::Seek if !mind.pager.busy => out.focus = Some(format!("{}-to", self.id)),
            Deed::Seek => {}
            Deed::Size(size) => self.resize(mind, now, *size, &mut out),
            Deed::Drag => mind.pager.drag = press.value.parse().ok().map(|page: usize| page.clamp(1, pages)),
            Deed::Drop => {
                let to = press.value.parse().ok().or(mind.pager.drag);
                mind.pager.drag = None;
                if let Some(to) = to {
                    self.go(mind, now, to, &mut out);
                }
            }
            Deed::More => {
                if self.more(mind, now, &mut out) {
                    mind.pager.autos = 0;
                    out.tone = Some(660.0);
                }
            }
            Deed::Near => {
                if mind.pager.autos < self.autos() && self.more(mind, now, &mut out) {
                    mind.pager.autos += 1;
                }
            }
            Deed::Retry => {
                if let Some(again) = self.p.onretry.clone().or_else(|| self.p.onmore.clone()) {
                    out.call(move || again());
                }
            }
            Deed::Turn(token) => {
                if let Some(turn) = self.p.onturn.clone().filter(|_| !self.loading() && !self.still()) {
                    let token = token.clone();
                    out.call(move || turn(token));
                }
            }
            Deed::Busy(on) => mind.pager.busy = *on,
            Deed::Back => {
                if let Some(from) = mind.pager.from.take() {
                    self.go(mind, now, from, &mut out);
                    mind.pager.from = None;
                    out.later.clear();
                    out.focus = Some(format!("{}-p{from}", self.id));
                }
            }
            Deed::Fade(stamp) => {
                if *stamp == mind.stamp {
                    mind.pager.from = None;
                }
            }
            Deed::Walk(list, at, count) => {
                let next = match press.key.as_str() {
                    "ArrowDown" => (at + 1) % count.max(&1),
                    "ArrowUp" => at.checked_sub(1).unwrap_or(count.saturating_sub(1)),
                    _ => return out,
                };
                out.hold = Some(format!("{}-{list}-{next}", self.id));
            }
        }
        out
    }

    fn draw<N>(&self, mind: &Mind, value: &usize, slots: Slots<N>) -> Part<N> {
        self.paint(mind, *value, slots.kids)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        let mut all = Vec::new();
        if self.has("keys") {
            let flip = backward(self.lang());
            for (keys, deed) in [("left", Deed::Key(flip)), ("right", Deed::Key(!flip)), ("shift+left", Deed::Edge(flip)), ("shift+right", Deed::Edge(!flip))] {
                all.push((keys.to_string(), Act::Pager(deed)));
            }
        }
        if let Some(keys) = self.p.hotkey.clone().filter(|_| self.has("jump")) {
            all.push((keys, Act::Pager(Deed::Seek)));
        }
        all
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone()
    }

    fn save(&self, mind: &Mind, value: &usize) -> String {
        let page = if self.linked || self.has("address") { String::new() } else { value.to_string() };
        let size = if self.p.sizes.is_some() { self.size(&mind.pager).to_string() } else { String::new() };
        format!("{page}:{size}")
    }

    fn load(&self, mind: &mut Mind, text: &str) -> usize {
        let (page, size) = sums::kept(text);
        if let Some(size) = size.filter(|size| self.p.listed().contains(size) && !self.linked) {
            mind.pager.size = Some(size);
            if let Some(tie) = &self.p.tie {
                (tie.set)(size);
            }
        }
        let pages = self.pages(&mind.pager);
        let now = || self.p.spot.as_ref().map_or_else(|| self.p.start(), |spot| spot());
        page.filter(|_| !self.linked && !self.has("address")).map(|page| if pages > 1 { page.min(pages) } else { page }).unwrap_or_else(now)
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

impl Kit {
    fn autos(&self) -> usize {
        sums::whole(self.p.auto).map_or(usize::MAX, sums::narrow)
    }
}

pub fn gone(act: &Act) -> Option<usize> {
    match act {
        Act::Pager(Deed::Go(page) | Deed::Pick(page)) => Some(*page),
        _ => None,
    }
}

#[macro_export]
macro_rules! pager {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__pager_weigh!($o $p $a $b $o) };
    ($($t:tt)*) => { $crate::__go!(@start pager Pager; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pager_weigh {
    ([] $p:ident $a:tt [$($b:expr)?] $o:tt) => { $crate::__pager_light!($p $a [$($b)?]) };
    ([(jump) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(keys) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(back) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(more) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(infinite) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(progress) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(scrub) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(compact) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(address) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(haptic) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([(sound) $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([sizes $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([tie $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([top $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([remember $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([change $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([onsize $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([onturn $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([onmore $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([onretry $($x:tt)*] $($n:tt)*) => { $crate::__pager_rich!($($n)*) };
    ([$plain:tt $($x:tt)*] $($n:tt)*) => { $crate::__pager_weigh!([$($x)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pager_light {
    ($p:ident $a:tt []) => {{
        let __now = $p.start();
        $crate::__pager_light!(@draw $p $a __now, |_: usize| {})
    }};
    ($p:ident $a:tt [$b:expr]) => {{
        let __bound = $b;
        let __now: usize = __bound.get();
        $p.bound = ::core::option::Option::Some(true);
        $crate::__pager_light!(@draw $p $a __now, move |__to: usize| __bound.set(__to))
    }};
    (@draw $p:ident [$($a:tt)*] $now:ident, $go:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, go: &::std::rc::Rc<dyn ::core::ops::Fn(usize)>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let ::core::option::Option::Some(__to) = $crate::kit::pager::gone(&__act) {
                    let __mine = ::std::rc::Rc::clone(go);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __mine(__to))) });
                }
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, go, own),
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
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __go: ::std::rc::Rc<dyn ::core::ops::Fn(usize)> = ::std::rc::Rc::new($go);
        let (__kit, __slots) = $crate::kit::pager::Kit::new($p, "");
        let __part = $crate::kit::tick::Engine::draw(&__kit, &::core::default::Default::default(), &$now, __slots);
        __node(__part, &__go, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pager_rich {
    ($p:ident $a:tt [$b:expr] $o:tt) => {{
        $p.bound = ::core::option::Option::Some(true);
        let (__see, __put) = ($b, $b);
        let __read: ::std::rc::Rc<dyn ::core::ops::Fn() -> usize> = ::std::rc::Rc::new(move || __see.get());
        let __write: ::std::rc::Rc<dyn ::core::ops::Fn(usize)> = ::std::rc::Rc::new(move |__new: usize| __put.set(__new));
        $crate::__pager_hooks!($o $p $a __read __write)
    }};
    ($p:ident $a:tt [] $o:tt) => {{
        let (__start, __fixed) = ($p.start(), $p.linked());
        let __own: State<usize> = state(__start);
        let __read: ::std::rc::Rc<dyn ::core::ops::Fn() -> usize> = ::std::rc::Rc::new(move || if __fixed { __start } else { __own.get() });
        let __write: ::std::rc::Rc<dyn ::core::ops::Fn(usize)> = ::std::rc::Rc::new(move |__new: usize| if !__fixed { __own.set(__new) });
        $crate::__pager_hooks!($o $p $a __read __write)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pager_hooks {
    ([] $p:ident [$($a:tt)*] $read:ident $write:ident) => {{
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $p.spot = ::core::option::Option::Some(::std::rc::Rc::clone(&$read));
        $crate::__tick_run!(@with $crate::kit::pager::Kit, $crate::kit::Pager<Node>, $p, move || $read(), move |__new: usize| $write(__new), __attrs, __pager_ask)
    }};
    ([(keys) $($x:tt)*] $($n:tt)*) => { $crate::__pager_hooks!(@wake [$($x)*] $($n)*) };
    ([(infinite) $($x:tt)*] $($n:tt)*) => { $crate::__pager_hooks!(@wake [$($x)*] $($n)*) };
    ([hotkey $($x:tt)*] $($n:tt)*) => { $crate::__pager_hooks!(@wake [$($x)*] $($n)*) };
    (@wake $x:tt $p:ident $a:tt $read:ident $write:ident) => {{
        let __awake: State<bool> = state(false);
        effect((), move || __awake.set(true));
        $p.awake = ::core::option::Option::Some(__awake.get());
        $crate::__pager_hooks!($x $p $a $read $write)
    }};
    ([(address) $($x:tt)*] $p:ident $a:tt $read:ident $write:ident) => {{
        if !$p.linked() {
            let (__name, __most, __put) = ($p.param(), $p.count(::core::option::Option::None), ::std::rc::Rc::clone(&$write));
            effect((), move || {
                if let ::core::option::Option::Some(__page) = navigate::param(&__name).and_then(|__text| $crate::kit::pager::sums::typed(&__text, usize::MAX)) {
                    __put(__page.min(__most));
                }
            });
            let (__name, __page, __ran) = ($p.param(), $read(), keep(false));
            effect(__page, move || {
                if __ran.get() {
                    navigate::replace(&$crate::kit::pager::sums::marked(&navigate::href(), &__name, __page));
                }
                __ran.set(true);
            });
        }
        $crate::__pager_hooks!([$($x)*] $p $a $read $write)
    }};
    ([top $($x:tt)*] $p:ident $a:tt $read:ident $write:ident) => {{
        let (__top, __ran) = ($p.top.clone().unwrap_or_default(), keep(false));
        effect($read(), move || {
            if __ran.get() {
                page::scroll_into_view(&__top, page::Scroll::Instant);
            }
            __ran.set(true);
        });
        $crate::__pager_hooks!([$($x)*] $p $a $read $write)
    }};
    ([$plain:tt $($x:tt)*] $($n:tt)*) => { $crate::__pager_hooks!([$($x)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pager_ask {
    ($run:ident $ask:expr) => {
        if let ::core::option::Option::Some($crate::kit::tick::Ask::See(_, __address)) = $ask {
            navigate::to(&__address);
        }
    };
}
