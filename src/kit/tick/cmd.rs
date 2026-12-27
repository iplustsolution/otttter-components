pub mod board;
pub mod chord;
pub mod item;
pub mod live;
pub mod seek;
pub mod sums;
pub mod view;
pub mod words;

use std::rc::Rc;

use super::sect::{Bell, Run};
use crate::{Num, Strs};

pub use board::{Board, Cache, What};
pub use chord::Tap;
pub use item::{cmdrow, ran, told, CmdField, CmdModes, CmdRow, CmdRows, CmdRun};
pub use live::{Asks, Deed, Done, Mood, Poke};
pub use view::Slots;
pub use words::{Speech, Word};

use board::Scene;

const FOUND: f64 = 5.0;

props! {
    Palette [
        "blur", "persistent",
        "inline", "bar", "spotlight", "dense",
        "grid", "preview", "calc", "multiple", "grouped", "global", "vim", "history", "voice", "loading", "keep",
        "no_foot", "no_close",
        "glass", "aurora", "neon", "terminal",
    ] {
        label: String,
        title: String,
        placeholder: String,
        items: CmdRows,
        hrefs: Strs,
        results: CmdRows,
        results_for: String,
        suggest: Strs,
        modes: CmdModes,
        recent: Num,
        remember: String,
        wait: Num,
        columns: Num,
        create: String,
        ask: String,
        loading: bool,
        keys: String,
        empty: String,
        lang: String,
        words: CmdModes,
        trigger: N,
        footer: N,
        trigger_class: String,
        panel_class: String,
        input_class: String,
        list_class: String,
        item_class: String,
        onrun: Bell<CmdRun>,
        onpick: Bell<Vec<String>>,
        onsearch: Bell<String>,
        oncreate: Bell<String>,
        onask: Bell<String>,
        onmove: Bell<String>,
        onopen: Run,
        onclose: Run,
    }
}

pub struct Kit {
    pub p: Palette<()>,
    pub id: String,
    pub rows: Vec<CmdRow>,
    pub up: Vec<Option<usize>>,
    pub kids: Vec<bool>,
    pub far: Vec<CmdRow>,
    pub modes: CmdModes,
    pub speech: Speech,
    pub own: Vec<String>,
    pub board: Rc<Board>,
    pub hears: bool,
    pub bound: bool,
    pub stale: bool,
    pub drawn: bool,
}

pub struct Given {
    pub id: String,
    pub own: Vec<String>,
    pub hears: bool,
    pub bound: bool,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Palette { look: $from.look, kids: Vec::new(), trigger: None, footer: None, $($field: $from.$field,)* }
    };
}

impl<N> Palette<N> {
    fn split(mut self) -> (Palette<()>, Slots<N>) {
        let slots = Slots { kids: std::mem::take(&mut self.kids), trigger: self.trigger.take(), footer: self.footer.take() };
        let bare = bare!(self: label title placeholder items hrefs results results_for suggest modes recent remember wait columns create ask loading keys empty lang words
            trigger_class panel_class input_class list_class item_class onrun onpick onsearch oncreate onask onmove onopen onclose);
        (bare, slots)
    }

    pub fn trigger_classes(&self) -> String {
        let base = "group/cmd inline-flex h-10 w-full max-w-xs min-w-0 cursor-pointer items-center gap-2.5 rounded-xl border border-stone-900/10 bg-white px-3 text-sm text-stone-500 shadow-xs transition hover:border-stone-900/20 hover:text-stone-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 active:scale-[0.985] dark:border-white/10 dark:bg-stone-900 dark:text-stone-400 dark:hover:border-white/20 dark:hover:text-stone-200 [&_svg]:size-4 [&_svg]:shrink-0";
        crate::tw(base, self.trigger_class.as_deref())
    }
}

fn refused(row: &mut CmdRow, speech: &Speech) {
    if row.refused && row.off.is_none() {
        row.off = Some(speech.say(Word::Refused));
    }
    for act in &mut row.acts {
        refused(act, speech);
    }
}

fn flat(rows: Vec<CmdRow>, over: Option<usize>, out: &mut Vec<CmdRow>, up: &mut Vec<Option<usize>>, kids: &mut Vec<bool>) {
    for mut row in rows {
        let below = std::mem::take(&mut row.rows);
        let at = out.len();
        kids.push(!below.is_empty());
        up.push(over);
        out.push(row);
        flat(below, Some(at), out, up, kids);
    }
}

impl Kit {
    pub fn new<N>(p: Palette<N>, given: Given, cache: &Cache, mood: &Mood, typed: &str) -> (Kit, Slots<N>) {
        let (mut p, slots) = p.split();
        let mut items = p.items.take().unwrap_or_default().0;
        for (row, address) in items.iter_mut().zip(p.hrefs.take().unwrap_or_default().iter()) {
            *row = std::mem::take(row).to(address);
        }
        let (mut rows, mut up, mut kids) = (Vec::with_capacity(items.len()), Vec::with_capacity(items.len()), Vec::with_capacity(items.len()));
        flat(items, None, &mut rows, &mut up, &mut kids);
        let stale = p.results_for.as_deref().is_some_and(|text| text.trim() != typed.trim());
        let mut far = p.results.take().filter(|_| !(stale && typed.trim().is_empty())).unwrap_or_default().0;
        let speech = Speech { lang: p.lang.take(), own: p.words.take().unwrap_or_default() };
        for row in rows.iter_mut().chain(&mut far) {
            refused(row, &speech);
        }
        let mut kit = Kit {
            id: given.id,
            drawn: p.oncreate.is_some() || p.onask.is_some() || rows.iter().chain(&far).any(CmdRow::drawn),
            rows,
            up,
            kids,
            far,
            modes: p.modes.take().unwrap_or_default(),
            speech,
            own: given.own,
            board: Rc::default(),
            hears: given.hears,
            bound: given.bound,
            stale,
            p,
        };
        kit.board = kit.found(cache, mood, typed);
        (kit, slots)
    }

    fn found(&self, cache: &Cache, mood: &Mood, typed: &str) -> Rc<Board> {
        let none = Vec::new();
        cache.board(&Scene {
            rows: &self.rows,
            up: &self.up,
            far: &self.far,
            modes: &self.modes,
            suggest: self.p.suggest.as_ref().map_or(&none, |names| &names.0),
            uses: &mood.uses,
            speech: &self.speech,
            typed,
            inside: self.inside(mood),
            field: self.field(mood),
            recent: self.p.recent.map_or(FOUND, |recent| recent.get()).clamp(0.0, 20.0) as usize,
            calc: self.p.look.has("calc"),
            grouped: self.p.look.has("grouped"),
            make: self.p.oncreate.is_some(),
            ask: self.p.onask.is_some(),
        })
    }

    pub fn waits(&self, mood: &Mood) -> bool {
        self.p.loading.unwrap_or(false) || self.p.look.has("loading") || mood.waits || (self.stale && !self.board.text.is_empty())
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cmd_own {
    ($kids:expr, $id:expr) => {{
        fn __mark(node: Node, id: &str, own: &mut ::std::vec::Vec<::std::string::String>) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if attrs.iter().any(|__one| __one.name == "data-item") {
                        let __off = attrs.iter().filter_map(::otttter::Attr::rendered).any(|(__name, __text)| ::core::matches!(__name, "disabled" | "hidden") || (__name == "aria-disabled" && __text == "true"));
                        if !__off {
                            let __known = attrs.iter().filter_map(::otttter::Attr::rendered).find(|(__name, __text)| *__name == "id" && !__text.is_empty()).map(|(_, __text)| __text);
                            let __name = __known.unwrap_or_else(|| ::std::format!("{id}-own-{}", own.len()));
                            attrs.retain(|__one| __one.name != "id");
                            attrs.push(::otttter::Attr::new("id", __name.clone()));
                            own.push(__name);
                        }
                        attrs.retain(|__one| !::core::matches!(__one.name, "role" | "tabindex"));
                        attrs.push(::otttter::Attr::new("role", "option"));
                        attrs.push(::otttter::Attr::new("tabindex", "-1"));
                        return Node::Element { tag, attrs, children };
                    }
                    for __one in &mut attrs {
                        if __one.name == "role" && __one.rendered().is_some_and(|(_, __role)| __role == "separator") {
                            *__one = ::otttter::Attr::new("role", "presentation");
                        }
                    }
                    Node::Element { tag, attrs, children: children.into_iter().map(|__kid| __mark(__kid, id, own)).collect() }
                }
                Node::Fragment(__nodes) => Node::Fragment(__nodes.into_iter().map(|__kid| __mark(__kid, id, own)).collect()),
                __other => __other,
            }
        }
        let mut __own: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
        let __kids: ::std::vec::Vec<Node> = $kids.into_iter().map(|__kid: Node| __mark(__kid, $id, &mut __own)).collect();
        (__kids, __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cmd_open {
    ([$o:expr]) => {
        ::core::option::Option::Some($o)
    };
    ([]) => {
        ::core::option::Option::<State<bool>>::None
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cmd_bound {
    ([$b:expr]) => {
        ::core::option::Option::Some($b)
    };
    ([]) => {
        ::core::option::Option::<State<::std::string::String>>::None
    };
}

#[macro_export]
macro_rules! command {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        use $crate::kit::cmd::{Asks as __Asks, Deed as __Deed, Kit as __Kit, Mood as __Mood, Poke as __Poke, Tap as __Tap};
        struct __Run {
            kit: __Kit,
            mood: State<__Mood>,
            text: State<::std::string::String>,
            open: ::core::option::Option<State<bool>>,
            latest: ::otttter::Keep<::core::option::Option<::std::rc::Rc<__Run>>>,
            hears: ::otttter::Keep<::core::option::Option<Watch>>,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &__Deed, poke: &__Poke) {
            let (__before, __typed) = (run.mood.get(), run.text.get());
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, &__typed, deed, poke);
            if ::core::matches!(deed, __Deed::Global) && (__done.idle() || !$crate::kit::cmd::live::claim(&run.kit.id, time::now())) {
                return;
            }
            if let ::core::option::Option::Some(__open) = __done.open {
                $crate::kit::cmd::live::leads(&run.kit.id, __open);
            }
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__text) = __done.text.filter(|__text| *__text != __typed) {
                run.text.set(__text);
            }
            if let (::core::option::Option::Some(__open), ::core::option::Option::Some(__want)) = (run.open, __done.open) {
                if __open.get() != __want {
                    __open.set(__want);
                }
            }
            for __ask in __done.asks {
                match __ask {
                    __Asks::Click(__id) => {
                        timer::after(0, move || ::otttter::functions::files::ask(&__id));
                    }
                    __Asks::Focus(__id) => {
                        timer::after(0, move || page::focus(&__id));
                    }
                    __Asks::Select(__id) => {
                        timer::after(0, move || page::select(&__id));
                    }
                    __Asks::Copy(__text) => {
                        let __latest = run.latest;
                        clipboard::write_then(&__text, move |__went| if let ::core::option::Option::Some(__run) = __latest.get() {
                            __go(&__run, &__Deed::Copied(__went.is_ok()), &::core::default::Default::default());
                        });
                    }
                    __Asks::Go(__to) => navigate::to(&__to),
                    __Asks::Listen(__lang) => {
                        if let ::core::option::Option::Some(__old) = run.hears.get() {
                            __old.stop();
                            run.hears.set(::core::option::Option::None);
                        }
                        if let ::core::option::Option::Some(__lang) = __lang {
                            let __latest = run.latest;
                            run.hears.set(::core::option::Option::Some(speech::listen(&__lang, move |__heard| if let ::core::option::Option::Some(__run) = __latest.get() {
                                let __deed = match __heard {
                                    ::core::result::Result::Ok(__heard) => __Deed::Heard(__heard.text, __heard.finished),
                                    ::core::result::Result::Err(_) => __Deed::Deaf,
                                };
                                __go(&__run, &__deed, &::core::default::Default::default());
                            })));
                        }
                    }
                }
            }
            for __call in __done.calls {
                __call();
            }
            for (__wait, __next) in __done.later {
                let __latest = run.latest;
                timer::after(__wait, move || if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &__next, &::core::default::Default::default());
                });
            }
        }
        fn __heard(run: &::std::rc::Rc<__Run>, event: &'static str, deed: __Deed) -> ::otttter::Attr {
            let __mine = ::std::rc::Rc::clone(run);
            ::otttter::Attr { name: event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                __go(&__mine, &deed, &__Poke {
                    tap: __Tap { key: __e.key, code: __e.code, ctrl: __e.ctrl, alt: __e.alt, shift: __e.shift, meta: __e.meta, again: __e.repeat },
                    value: __e.value, at: (__e.x, __e.y), scroll: __e.scroll_top,
                });
            })) }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Cmd(__deed) = __act {
                    __attrs.push(__heard(run, __event, __deed));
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
        fn __lead(node: Node, run: &::std::rc::Rc<__Run>, at: &mut usize) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    let __item = attrs.iter().any(|__one| __one.name == "data-item");
                    if __item {
                        attrs.retain(|__one| __one.name != "data-item");
                        attrs.push(::otttter::Attr::new("data-cm-own", ""));
                        let __known = attrs.iter().filter_map(::otttter::Attr::rendered).any(|(__name, __text)| __name == "id" && run.kit.own.get(*at) == ::core::option::Option::Some(&__text));
                        attrs.push(::otttter::Attr::new("aria-selected", (__known && run.kit.lit(&run.mood.get(), *at)).to_string()));
                        if __known {
                            let mut __more = ::std::vec![__heard(run, "pointermove", __Deed::Over(run.kit.board.finds.len() + *at))];
                            let __hears = attrs.iter().any(|__one| __one.name == "click");
                            if run.kit.form() == "dialog" && !(__hears && run.open.is_some()) {
                                if tag == "a" {
                                    __more.push(__heard(run, "click", __Deed::Shut));
                                } else {
                                    __more.push(::otttter::Attr::new("popovertarget", run.kit.id.clone()));
                                    __more.push(::otttter::Attr::new("popovertargetaction", "hide"));
                                }
                            }
                            *at += 1;
                            return $crate::__pk_merge!(Node::Element { tag, attrs, children }, __more);
                        }
                    }
                    Node::Element { tag, attrs, children: children.into_iter().map(|__kid| __lead(__kid, run, at)).collect() }
                }
                Node::Fragment(__nodes) => Node::Fragment(__nodes.into_iter().map(|__kid| __lead(__kid, run, at)).collect()),
                __other => __other,
            }
        }
        fn __draw(mut p: $crate::kit::Palette<Node>, bound: ::core::option::Option<State<::std::string::String>>, open: ::core::option::Option<State<bool>>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __id: ::std::string::String = p.look.id_with("command", &__uid);
            let __mine = state(::std::string::String::new());
            let __mood: State<__Mood> = state(::core::default::Default::default());
            let __cache: ::otttter::Keep<$crate::kit::cmd::Cache> = keep(::core::default::Default::default());
            let __latest = keep(::core::option::Option::<::std::rc::Rc<__Run>>::None);
            let __hears = keep(::core::option::Option::<Watch>::None);
            let __text = bound.unwrap_or(__mine);
            let (__kids, __names) = $crate::__cmd_own!(::std::mem::take(&mut p.kids), &__id);
            let __trigger = p.trigger.take().map(|__t: Node| {
                let __class = if ::core::matches!(__t, Node::Text(_)) { p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
                $crate::__aim!(__t, __class, ["popovertarget": __id.clone(), aria-haspopup: "dialog",])
            });
            let __remember = p.remember.clone();
            let __given = $crate::kit::cmd::Given { id: __id, own: __names, hears: own.iter().any(|__one| __one.name == "keydown"), bound: bound.is_some() };
            let (__kit, mut __slots) = __Kit::new(p, __given, &__cache.get(), &__mood.get(), &__text.get());
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, text: __text, open, latest: __latest, hears: __hears });
            __latest.set(::core::option::Option::Some(::std::rc::Rc::clone(&__run)));
            let mut __at = 0;
            __slots.kids = __kids.into_iter().map(|__kid| __lead(__kid, &__run, &mut __at)).collect();
            __slots.trigger = __trigger;
            let __saved = __run.kit.save(&__mood.get());
            let __woken = keep(false);
            effect((__remember.clone(), __saved.clone()), move || {
                if !__woken.get() {
                    __woken.set(true);
                    let __kept = __remember.as_deref().and_then(storage::local::get);
                    let __deed = __Deed::Wake(window::matches("(pointer: coarse)"), device::platform(), __kept);
                    timer::after(0, move || if let ::core::option::Option::Some(__run) = __latest.get() {
                        __go(&__run, &__deed, &::core::default::Default::default());
                    });
                } else if let ::core::option::Option::Some(__name) = __remember {
                    storage::local::set(&__name, &__saved);
                }
            });
            let __wanted = open.map(|__open| __open.get());
            effect(__wanted, move || if let ::core::option::Option::Some(__want) = __wanted {
                timer::after(0, move || if let ::core::option::Option::Some(__run) = __latest.get() {
                    __go(&__run, &__Deed::Follow(__want), &::core::default::Default::default());
                });
            });
            effect_with_cleanup(__run.kit.listens(), {
                let (__listens, __name) = (__run.kit.listens(), __run.kit.id.clone());
                move || {
                    let __watch = __listens.then(|| window::watch_keys(move |__key| if let ::core::option::Option::Some(__run) = __latest.get() {
                        let __tap = __Tap { key: __key.key, code: __key.code, ctrl: __key.ctrl, alt: __key.alt, shift: __key.shift, meta: __key.meta, again: __key.repeat };
                        __go(&__run, &__Deed::Global, &__Poke { tap: __tap, ..::core::default::Default::default() });
                    }));
                    move || {
                        $crate::kit::cmd::live::leads(&__name, false);
                        if let ::core::option::Option::Some(__watch) = __watch {
                            __watch.stop();
                        }
                    }
                }
            });
            Node::from(__run.kit.draw(&__mood.get(), &__text.get(), __slots).into_iter().map(|__part| match __part {
                $crate::kit::tick::Kid::Part(__part) => __node(__part, &__run, &mut own),
                $crate::kit::tick::Kid::Own(__node) => __node,
                $crate::kit::tick::Kid::Text(__text) | $crate::kit::tick::Kid::Draw(__text) => Node::from(__text),
            }).collect::<::std::vec::Vec<Node>>())
        }
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __draw($p, $crate::__cmd_bound!([$($b)*]), $crate::__cmd_open!([$($o)*]), __own)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start command Palette; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start command Palette; $($t)*) };
}
