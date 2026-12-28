pub mod draw;
pub mod item;
pub mod plan;
pub mod words;

use std::rc::Rc;

use super::reader::live::{Desk, Heard};
use super::reader::{measure::safe, ReadPart, ReadParts, Readbar};
use super::sect::{bell, Bell};
use crate::{Num, Nums, Strs};

pub use item::{tocitem, TocItem, TocItems};
use plan::{Line, Mood, Teller};

const MOST: usize = 150;
const PACE: f64 = 230.0;
const SPIES: [&str; 2] = ["spy", "keys"];
const LOOKS: [&str; 6] = ["progress", "percent", "collapse", "trail", "dots", "minimap"];

props! {
    Toc [
        "inline", "spy", "keys", "progress", "percent", "collapse", "trail", "numbered", "folds", "folded", "search", "share", "top", "compact", "left",
        "pills", "dots", "minimap", "neon", "aurora", "clay", "crystal"
    ] {
        items: TocItems,
        hrefs: Strs,
        levels: Nums,
        active: Num,
        title: String,
        label: String,
        page_size: Num,
        link_class: String,
        title_class: String,
        list_class: String,
        card_class: String,
        of: String,
        scroller: String,
        offset: Num,
        line: Num,
        minutes: Num,
        words: Num,
        speed: Num,
        phone: String,
        remember: String,
        lang: String,
        onpart: Bell<usize>,
        onread: Bell<f64>,
        onpick: Bell<usize>,
        bound: usize,
        slice: (usize, usize),
        heard: Heard,
        mood: Mood,
        uid: String,
    }
}

fn both(tell: impl Fn(usize) + 'static, more: Option<Bell<usize>>) -> Bell<usize> {
    bell(move |at| {
        tell(at);
        if let Some(more) = &more {
            more(at);
        }
    })
}

impl<N> Toc<N> {
    pub fn follow(&mut self, now: usize) {
        self.bound = Some(now);
    }

    pub fn tie(&mut self, tell: impl Fn(usize) + 'static) {
        self.onpick = Some(both(tell, self.onpick.take()));
    }

    pub fn echo(&mut self, tell: impl Fn(usize) + 'static) {
        if self.spies() {
            self.onpart = Some(both(tell, self.onpart.take()));
        }
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn spies(&self) -> bool {
        SPIES.iter().any(|word| self.has(word)) || self.of.is_some() || self.scroller.is_some() || self.remember.is_some() || self.onpart.is_some() || self.onread.is_some()
    }

    pub fn current(&self) -> Option<usize> {
        self.bound.or_else(|| super::whole(self.active))
    }

    fn fixed(&self) -> bool {
        !self.spies() && self.current().is_some()
    }

    fn time(&self, lines: &[Line]) -> Option<f64> {
        let speed = self.speed.map_or(PACE, Num::get).max(1.0);
        let parts: f64 = lines.iter().filter_map(|line| line.item.minutes).sum();
        self.minutes.map(Num::get).or_else(|| self.words.map(|words| words.get() / speed)).or((parts > 0.0).then_some(parts)).filter(|all| all.is_finite() && *all > 0.0)
    }

    pub fn lines(&self) -> Vec<Line> {
        plan::lines(self.items.clone().unwrap_or_default().0, self.hrefs.as_ref(), self.levels.as_ref())
    }

    fn measures(&self, lines: &[Line]) -> bool {
        let wants = self.spies() || LOOKS.iter().any(|word| self.has(word)) || self.phone.is_some() || self.minutes.is_some() || self.words.is_some();
        wants && !self.fixed() && self.slice.is_none() && lines.len() <= MOST && lines.iter().any(|line| !line.id.is_empty())
    }

    fn eye(&self, lines: &[Line]) -> Readbar<N> {
        let mut eye: Readbar<N> = Readbar {
            of: self.of.clone(),
            scroller: self.scroller.clone(),
            offset: self.offset,
            line: self.line,
            minutes: self.time(lines).map(Num::from),
            remember: self.remember.clone(),
            onpart: self.onpart.clone(),
            onread: self.onread.clone(),
            lang: self.lang.clone(),
            ..Readbar::default()
        };
        if self.measures(lines) {
            let parts = lines.iter().map(|line| ReadPart { id: safe(&line.id), name: line.item.text.clone(), minutes: line.item.minutes });
            eye.parts = Some(ReadParts(parts.collect()));
        }
        for word in ["inline", "each", "keys"] {
            if word != "keys" || self.has("keys") {
                eye.look.words.push(word);
            }
        }
        eye
    }

    pub fn desk(&mut self, uid: &str, heard: Heard, mood: Mood) -> Rc<Desk> {
        let lines = self.lines();
        let mut eye = self.eye(&lines);
        if let Some(now) = self.bound.filter(|_| self.spies()) {
            eye.follow(now);
        }
        let desk = eye.desk(uid, heard.clone());
        self.uid = Some(uid.into());
        self.heard = Some(heard);
        self.mood = Some(mood);
        desk
    }

    pub fn teller(&self) -> Teller {
        Teller {
            uid: self.uid.clone().unwrap_or_default(),
            lines: self.lines(),
            folded: self.has("folded"),
            local: self.scroller.is_some(),
            onpick: self.onpick.clone(),
        }
    }

    pub fn count(&self) -> usize {
        self.items.as_ref().map_or(0, |items| items.0.len())
    }
}

#[macro_export]
macro_rules! toc {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_toc!($o $p $a $b) };
    ($($t:tt)*) => { $crate::__go!(@start toc Toc; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_toc {
    ([] $($n:tt)*) => { $crate::__toc_still!($($n)*) };
    ([page_size $($o:tt)*] $($n:tt)*) => { $crate::__toc_paged!($($n)*) };
    ([(spy) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([(keys) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([(folds) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([(folded) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([(share) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([(compact) $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([scroller $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([phone $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([remember $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([onpart $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([onread $($o:tt)*] $($n:tt)*) => { $crate::__toc_live!($($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_toc!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toc_still {
    ($p:ident $a:tt [$($b:expr)?]) => {{
        $(
            let __bound = $b;
            $p.follow(__bound.get());
            $p.tie(move |__new| __bound.set(__new));
        )?
        let __told = $p.onpick.clone();
        $crate::__read_draw!($p.draw(), $a, move |__name: &str, _: ::otttter::Event| {
            if let ::core::option::Option::Some(__at) = __name.strip_prefix("pick:").and_then(|__at| __at.parse::<usize>().ok()) {
                if let ::core::option::Option::Some(__told) = &__told {
                    __told(__at);
                }
            }
        })
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toc_paged {
    ($p:ident $a:tt [$($b:expr)?]) => {{
        $($p.follow($b.get());)?
        let (__now, __count) = ($p.current(), $p.count());
        if let ::core::option::Option::Some(__size) = $crate::kit::data::asked($p.page_size) {
            let (__uid, __kept) = (uid(), state((0usize, __now)));
            let __page = match __kept.get() {
                (__page, __seen) if __page > 0 && __seen == __now => __page,
                _ => __now.unwrap_or(0) / __size + 1,
            };
            let __sheet = $crate::kit::data::Sheet::new(__count, ::core::option::Option::Some(__size), __page);
            let __id = $p.look.id.take().unwrap_or_else(|| ::std::format!("{__uid}-toc"));
            let __turn = $crate::kit::data::Turn::new(__sheet.page, "", ::core::option::Option::None, move |__next: $crate::kit::data::Turned| {
                __kept.set((__next.page("", ::core::option::Option::None, __sheet.pages), __now));
            });
            let __foot = $crate::__foot!($p __sheet __turn, "mt-3", __id.clone(), "Links", "Pages of links", simple);
            let __sample = $crate::__foot_sample!($p __sheet);
            $p.kids.extend(__foot);
            $p.kids.extend(__sample);
            $p.look.id = ::core::option::Option::Some(__id);
            $p.slice = __sheet.cut.then_some((__sheet.from, __sheet.to));
        }
        $crate::__toc_still!($p $a [$($b)?])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toc_live {
    ($p:ident $a:tt [$($b:expr)?]) => {{
        $(
            let __bound = $b;
            $p.follow(__bound.get());
            $p.tie(move |__new| __bound.set(__new));
            $p.echo(move |__new| if __bound.get() != __new { __bound.set(__new) });
        )?
        let __mind = keep($crate::kit::reader::live::Heard::default());
        let __seen: State<$crate::kit::reader::live::Heard> = state($crate::kit::reader::live::Heard::default());
        let __mood: State<$crate::kit::toc::plan::Mood> = state($crate::kit::toc::plan::Mood::default());
        let __copier = copier();
        let __uid = uid();
        let __felt = __mood.get();
        let __felt = $crate::kit::toc::plan::Mood { copied: __felt.copied.filter(|_| __copier.copied()), ..__felt };
        let __desk = $p.desk(&__uid, __seen.get(), __felt);
        let __bells = keep(::std::rc::Rc::clone(&__desk));
        __bells.set(::std::rc::Rc::clone(&__desk));
        let __run = move |__news: $crate::kit::reader::live::News| {
            let (__now, __desk) = (__mind.get(), __bells.get());
            let (__next, __deeds) = __desk.hear(&__now, __news, window::scroll().y, window::size().height);
            let __new = __next.seen(false);
            __mind.set(__next);
            if __new != __seen.get() {
                __seen.set(__new);
            }
            for __call in __deeds.calls {
                __call();
            }
            if let ::core::option::Option::Some((__name, __text)) = __deeds.keep {
                storage::local::set(&__name, &__text);
            }
            if let ::core::option::Option::Some(__id) = __deeds.go {
                if __deeds.still {
                    $crate::__read_go!(::std::format!("go:{__id}"));
                } else {
                    page::scroll_into_view(&__id, page::Scroll::Smooth);
                }
            }
            if let ::core::option::Option::Some(__far) = __deeds.far {
                page::scroll_to(window::scroll().x, __far, page::Scroll::Smooth);
            }
        };
        let __name = __desk.remember.clone();
        effect_with_cleanup((), move || {
            __run($crate::kit::reader::live::News::Woke(__name.and_then(|__name| storage::local::get(&__name))));
            let __first = window::watch_scroll(move |_| __run($crate::kit::reader::live::News::Scrolled));
            let __second = window::watch_resize(move |_| __run($crate::kit::reader::live::News::Scrolled));
            move || {
                __first.stop();
                __second.stop();
            }
        });
        let __asked = __desk.asked;
        effect(__asked, move || __run($crate::kit::reader::live::News::Asked(__asked)));
        if __desk.keys {
            hotkey("j", move || __run($crate::kit::reader::live::News::Step(1)));
            hotkey("k", move || __run($crate::kit::reader::live::News::Step(-1)));
        }
        let __teller = $p.teller();
        $crate::__read_draw!($p.draw(), $a, move |__name: &str, __e: ::otttter::Event| {
            let __was = __mood.get();
            let ::core::option::Option::Some((__next, __wish)) = __teller.hear(&__was, __name, &__e.key, &__e.value) else {
                return __run($crate::kit::reader::live::News::of(__name, __e.scroll_top, __e.scroll_left));
            };
            if __next != __was {
                __mood.set(__next);
            }
            if let ::core::option::Option::Some(__at) = __wish.pick {
                if let ::core::option::Option::Some(__told) = &__teller.onpick {
                    __told(__at);
                }
            }
            if let ::core::option::Option::Some(__href) = __wish.copy {
                __copier.copy(&$crate::kit::toc::plan::address(&navigate::href(), &__href));
            }
            if let ::core::option::Option::Some(__id) = __wish.go {
                if __teller.local {
                    $crate::__read_go!(::std::format!("go:{__id}"));
                } else {
                    page::scroll_into_view(&__id, page::Scroll::Smooth);
                }
            }
            if let ::core::option::Option::Some(__focus) = __wish.focus {
                timer::after(0, move || page::focus(&__focus));
            }
        })
    }};
}
