use std::rc::Rc;

pub mod draw;
pub mod item;
pub mod room;
pub mod words;

use self::item::{InboxPairs, InboxRow, InboxRows, When};
use self::room::{Changed, Later, Prefer};
use self::words::Speech;
use super::sect::Run;
use super::Part;
use crate::kit::entry::Tell;
use crate::kit::list::{RowFlip, RowTell};
use crate::kit::many::Listed;
use crate::kit::overlay::{anchored, hanging, place, Align, Side};
use crate::kit::picker::Date;
use crate::kit::when::Time;
use crate::kit::{cx, form::POP_MOTION};
use crate::{Color, Look, Num, Radius, Strs, Variant, Visual};

props! {
    Inbox [
        "start", "end", "center", "top", "bottom", "left", "right",
        "inline", "drawer", "corner", "tabs", "search", "filter", "many", "priority", "summary", "settings", "hints", "flat", "endless", "loading", "offline", "sound", "haptic", "desktop", "tab_badge", "dot", "pill", "dense",
        "neon", "aurora", "terminal", "paper", "clay", "crystal", "holo",
    ] {
        items: InboxRows,
        count: Num,
        title: String,
        read: String,
        empty: String,
        error: String,
        loading: bool,
        offline: bool,
        more: bool,
        height: Num,
        tabs: Strs,
        kinds: InboxPairs,
        channels: InboxPairs,
        quiet: String,
        remember: String,
        lang: String,
        words: InboxPairs,
        footer: N,
        trigger: N,
        icon: Visual,
        label: String,
        trigger_class: String,
        panel_class: String,
        list_class: String,
        row_class: String,
        onopen: Tell,
        onread: RowFlip,
        onact: RowTell,
        onreply: RowTell,
        onarchive: Listed,
        ondelete: Listed,
        onsnooze: Later,
        onundo: Listed,
        onclear: Run,
        onmore: Run,
        onretry: Run,
        onsettings: Prefer,
        onchange: Changed,
    }
}

const PLAIN_SURFACE: &str = "bg-white ring-1 ring-stone-900/[0.08] text-stone-900 dark:bg-[#232120] dark:ring-white/10 dark:text-stone-50 shadow-[inset_0_1px_0_rgb(255_255_255/.95),0_1px_2px_rgb(41_37_36/.07),0_12px_20px_-8px_rgb(41_37_36/.08),0_36px_64px_-20px_rgb(41_37_36/.26)] dark:shadow-[inset_0_1px_0_rgb(255_255_255/.07),0_1px_2px_rgb(0_0_0/.34),0_12px_20px_-8px_rgb(0_0_0/.34),0_36px_64px_-20px_rgb(0_0_0/.7)]";
const HANG: &str = "absolute z-50 transition-[opacity,scale,visibility] duration-150 ease-[cubic-bezier(.22,1,.36,1)] data-[open=false]:invisible data-[open=false]:scale-[.97] data-[open=false]:opacity-0 motion-reduce:data-[open=false]:scale-100";

impl<N> Inbox<N> {
    pub fn place(&self) -> (Side, Align) {
        place(&self.look, Side::Bottom, Align::End)
    }

    pub fn drawn(&self) -> bool {
        const WORDS: [&str; 15] = ["inline", "drawer", "corner", "loading", "offline", "dot", "pill", "dense", "neon", "aurora", "terminal", "paper", "clay", "crystal", "holo"];
        WORDS.iter().any(|word| self.look.has(word)) || self.loading.is_some() || self.offline.is_some() || self.error.is_some() || self.height.is_some() || self.lang.is_some() || self.words.is_some()
    }

    pub fn wrap_classes(&self) -> String {
        self.look.finish("relative inline-flex [anchor-scope:--ot] [anchor-name:--ot]")
    }

    fn panel(&self) -> String {
        cx(&[
            "w-[min(26rem,calc(100vw-1rem))] overflow-hidden border-0 p-0 text-[.8125rem]/5 tracking-[-.003em]",
            PLAIN_SURFACE,
            self.look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-[1.125rem]", "rounded-3xl", "rounded-[2rem]"]),
        ])
    }

    pub fn float_classes(&self) -> String {
        let (side, align) = self.place();
        crate::tw(&cx(&["[position-anchor:--ot]", anchored(side, align), POP_MOTION, &self.panel()]), self.panel_class.as_deref())
    }

    pub fn hang_classes(&self) -> String {
        let (side, align) = self.place();
        crate::tw(&cx(&[HANG, hanging(side, align), &self.panel()]), self.panel_class.as_deref())
    }

    pub fn trigger_classes(&self) -> String {
        let mut look = Look { variant: Some(self.look.variant_or(Variant::Ghost)), radius: Some(self.look.radius_or(Radius::Full)), ..self.look.clone() };
        look.class = self.trigger_class.clone();
        look.words = Vec::new();
        crate::kit::button::classes(&look, true, false)
    }

    pub fn haspopup(&self) -> &'static str {
        "dialog"
    }

    pub fn role(&self) -> &'static str {
        "dialog"
    }

    pub fn list_classes(&self) -> String {
        crate::tw("max-h-[min(30rem,62dvh)] overflow-y-auto overscroll-contain px-1.5 pb-1.5 [scrollbar-width:thin] empty:hidden", self.list_class.as_deref())
    }

    pub fn read_classes(&self) -> &'static str {
        "shrink-0 cursor-pointer rounded-lg px-2 py-1 text-xs font-medium text-stone-600 transition hover:bg-stone-900/[0.07] hover:text-stone-950 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 active:scale-[.97] disabled:cursor-default disabled:opacity-40 disabled:hover:bg-transparent disabled:active:scale-100 dark:text-stone-400 dark:hover:bg-white/10 dark:hover:text-white"
    }

    pub fn unread(&self) -> i64 {
        self.count.map_or(0, |n| n.get().max(0.0) as i64)
    }
}

pub fn shift(day: &str, time: &str, now: f64) -> f64 {
    let (Some(day), Some(time)) = (Date::parse(day), Time::parse(time)) else { return 0.0 };
    let local = day.days() as f64 * room::DAY + f64::from(time.seconds()) * 1_000.0;
    ((local - now) / 900_000.0).round() * 900_000.0
}

pub fn ids(rows: &[InboxRow]) -> u32 {
    crate::look::hash(&rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>().join("\u{1f}"))
}

props! {
    Notif ["unread", "urgent", "pinned"] {
        title: String,
        text: String,
        time: String,
        icon: Visual,
        avatar: N,
        href: String,
        unread: bool,
        from: String,
        kind: String,
        quote: String,
        code: String,
        image: String,
        ago: Num,
        progress: Num,
        people: Strs,
        answer: String,
        actions: N,
        lang: String,
    }
}

impl<N> Notif<N> {
    pub fn is_unread(&self) -> bool {
        self.unread == Some(true) || self.look.has("unread")
    }

    pub fn drawn(&self) -> bool {
        self.from.is_some() || self.kind.is_some() || self.quote.is_some() || self.code.is_some() || self.image.is_some() || self.ago.is_some() || self.progress.is_some() || self.people.is_some() || self.answer.is_some() || self.actions.is_some() || self.look.has("urgent") || self.look.has("pinned")
    }

    pub fn address(&mut self) -> Option<String> {
        self.href.take().and_then(|address| item::sound(&address))
    }

    pub fn class(&self) -> String {
        self.look.finish("group/notif relative flex w-full gap-3 rounded-xl px-3 py-[.6875rem] text-left text-[.8125rem]/5 no-underline outline-none transition-colors focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-orange-600")
    }

    pub fn link_hover(&self) -> &'static str {
        "cursor-pointer hover:bg-stone-900/[0.045] dark:hover:bg-white/[0.06]"
    }

    pub fn icon_classes(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        cx(&["grid size-9 shrink-0 place-items-center rounded-full [&_svg]:size-[1.0625rem]", tone.fill_soft, tone.text])
    }

    pub fn title_classes(&self) -> &'static str {
        if self.is_unread() { "block min-w-0 flex-1 font-semibold text-stone-950 transition-colors dark:text-stone-50" } else { "block min-w-0 flex-1 font-medium text-stone-700 transition-colors dark:text-stone-300" }
    }

    pub fn dot_classes(&self) -> String {
        cx(&["mt-1.5 size-2 shrink-0 rounded-full", self.look.tone_or(Color::Primary).fill])
    }

    pub fn draw(&mut self, press: bool) -> Part<N> {
        let speech = Speech { lang: self.lang.take(), ..Speech::default() };
        let when = match (self.time.take(), self.ago) {
            (Some(time), _) => When::Said(time),
            (None, Some(minutes)) => When::Ago(minutes.get().max(0.0)),
            (None, None) => When::Never,
        };
        let row = InboxRow {
            title: self.title.take().unwrap_or_default(),
            from: self.from.take().unwrap_or_default(),
            text: self.text.take().unwrap_or_default(),
            quote: self.quote.take().unwrap_or_default(),
            kind: self.kind.take().unwrap_or_default().trim().to_lowercase(),
            icon: self.icon.take(),
            color: self.look.color,
            image: self.image.take().and_then(|src| item::picture(&src)),
            href: self.address(),
            unread: self.is_unread(),
            pinned: self.look.has("pinned"),
            urgent: self.look.has("urgent"),
            answer: self.answer.take(),
            progress: self.progress.map(|share| if share.get().is_finite() { share.get().clamp(0.0, 100.0) } else { 0.0 }),
            people: self.people.take().map(|names| names.0).unwrap_or_default(),
            code: self.code.take(),
            when,
            ..InboxRow::default()
        };
        draw::alone(&row, &self.look, &speech, draw::Lone { press, own: self.actions.take(), kids: std::mem::take(&mut self.kids), face: self.avatar.take() })
    }
}

pub type Read = Rc<dyn Fn() -> Vec<InboxRow>>;
pub type Write = Rc<dyn Fn(Vec<InboxRow>)>;

#[macro_export]
macro_rules! inbox {
    (@view $p:ident $a:tt [$b:expr] [$($o:tt)*]) => {{
        let __bound = $b;
        $crate::__inbox_open!([$($o)*] $p $a [::std::rc::Rc::new(move || $crate::kit::inbox::item::named(__bound.get()))] [::std::rc::Rc::new(move |__new| __bound.set(__new))])
    }};
    (@view $p:ident $a:tt [] [items $($o:tt)*]) => { $crate::__inbox_mine!([$($o)*] $p $a) };
    (@view $p:ident $a:tt [] [$one:tt items $($o:tt)*]) => { $crate::__inbox_mine!([$one $($o)*] $p $a) };
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__inbox_light!($p $a $o) };
    ($($t:tt)*) => { $crate::__go!(@start inbox Inbox; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inbox_mine {
    ($o:tt $p:ident $a:tt) => {{
        let __past = keep($crate::kit::inbox::item::Past::default());
        let __beat: State<u32> = state(0u32);
        let _ = __beat.get();
        __past.set(__past.get().settle($crate::kit::inbox::item::named($p.items.take().unwrap_or_default().0)));
        $crate::__inbox_open!($o $p $a [::std::rc::Rc::new(move || __past.get().now.to_vec())] [::std::rc::Rc::new(move |__new| {
            let mut __told = __past.get();
            __told.now = ::std::rc::Rc::new(__new);
            __past.set(__told);
            __beat.set(__beat.get().wrapping_add(1));
        })])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inbox_open {
    ([{open $v:expr} $($o:tt)*] $p:ident $a:tt [$read:expr] [$write:expr]) => { $crate::__inbox_host!($p $a [$read] [$write] [::core::option::Option::Some($v)]) };
    ([] $p:ident $a:tt [$read:expr] [$write:expr]) => { $crate::__inbox_host!($p $a [$read] [$write] [::core::option::Option::None]) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inbox_drawn {
    ($part:expr, $own:expr) => {{
        let mut __own = $own;
        $crate::kit::badge::build(
            $part,
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inbox_light {
    ($p:ident [$($a:tt)*] []) => {{
        if $p.drawn() {
            let __uid = uid();
            let __trigger = $p.trigger.take();
            let (mut __kit, mut __slots) = $crate::kit::inbox::draw::Kit::new($p, &__uid, false);
            __slots.trigger = __trigger.map(|__node| $crate::__arm!(__node; "popovertarget": __kit.id.clone(), aria-haspopup: "dialog",));
            let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
            __kit.reads = !__own.is_empty();
            $crate::__inbox_drawn!(__kit.draw(&::core::default::Default::default(), &[], __slots, false), __own)
        } else {
            $crate::__inbox_plain!($p [$($a)*] [])
        }
    }};
    ($p:ident [$($a:tt)*] [{open $v:expr}]) => {{
        let __asked = $v;
        if $p.drawn() {
            $crate::__inbox_host!($p [$($a)*] [::std::rc::Rc::new(::std::vec::Vec::new)] [::std::rc::Rc::new(|_| {})] [::core::option::Option::Some(__asked)])
        } else {
            $crate::__inbox_plain!($p [$($a)*] [__asked])
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inbox_plain {
    ($p:ident [$($a:tt)*] $open:tt) => {{
        let __n = $p.unread();
        let __label = $p.label.take().unwrap_or_else(|| "Notifications".into());
        if $p.trigger.is_none() {
            let __icon: Node = match $p.icon.take() {
                ::core::option::Option::Some(__v) => $crate::__vis!(__v),
                ::core::option::Option::None => markup($crate::icons::bell().to_string()),
            };
            $p.trigger = ::core::option::Option::Some(button![
                class: $p.trigger_classes(), "type": "button",
                aria-label: if __n > 0 { ::std::format!("{}, {} unread", __label, __n) } else { ::core::clone::Clone::clone(&__label) },
                span![class: "relative inline-flex", aria-hidden: "true", __icon,
                    span![
                        class: "absolute bottom-[calc(50%+.0625rem)] left-[calc(50%+.0625rem)] grid h-[1.0625rem] min-w-[1.0625rem] place-items-center rounded-full bg-red-600 px-1 text-[0.65625rem] font-bold leading-none text-white tabular-nums ring-2 ring-white transition-[scale,opacity] duration-300 ease-[cubic-bezier(.3,1.5,.5,1)] [&[hidden]]:grid [&[hidden]]:scale-0 [&[hidden]]:opacity-0 motion-reduce:transition-none dark:ring-stone-900",
                        hidden: __n == 0,
                        ::otttter::keyed(__n.min(100).to_string(), span![class: "block transition duration-300 [body:has([data-o])_&]:starting:translate-y-1.5 [body:has([data-o])_&]:starting:opacity-0 motion-reduce:transition-none", if __n > 99 { "99+".to_string() } else { __n.to_string() }]),
                    ],
                ],
            ]);
        }
        let __title = $p.title.take().unwrap_or_else(|| ::core::clone::Clone::clone(&__label));
        let __title_name = ::core::clone::Clone::clone(&__title);
        $crate::__anchor!($p "inbox" $open [aria-label: __title_name,] {
            let __kids = ::std::mem::take(&mut $p.kids);
            let __none = __kids.is_empty();
            ::std::vec![
                div![class: "flex min-h-13 items-center gap-2 px-[1.125rem] pr-3 pt-2.5 pb-2",
                    p![class: "min-w-0 flex-1 truncate text-[.9375rem]/[1.375rem] font-[650] tracking-[-.014em]", __title,
                        (__n > 0).then(|| span![class: "ml-2 rounded-full bg-orange-500/12 px-2 py-0.5 align-[.0625rem] text-[0.6875rem] font-semibold tracking-normal text-orange-700 tabular-nums dark:bg-orange-400/15 dark:text-orange-300", __n.to_string(), " new"]),
                    ],
                    button![class: $p.read_classes(), "type": "button", disabled: __n == 0, $($a)* $p.read.take().unwrap_or_else(|| "Mark all read".into())],
                ],
                div![class: $p.list_classes(), role: "list", __kids],
                if __none {
                    div![class: "flex flex-col items-center gap-2.5 px-6 pt-8 pb-11 text-center",
                        span![class: "grid size-12 place-items-center rounded-full bg-emerald-500/10 text-emerald-700 ring-8 ring-emerald-500/5 dark:text-emerald-400 [&_svg]:size-5.5", aria-hidden: "true", markup($crate::icons::check_check().to_string())],
                        p![class: "mt-2 text-sm font-medium text-stone-600 dark:text-stone-300", $p.empty.take().unwrap_or_else(|| "You're all caught up".into())],
                    ]
                } else {
                    Node::from(::std::vec::Vec::<Node>::new())
                },
                Node::from($p.footer.take().map(|__f| div![class: "border-t border-stone-900/[0.08] px-4 py-2.5 text-center text-[.8125rem] dark:border-white/10", __f])),
            ]
        })
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inbox_host {
    ($p:ident [$($a:tt)*] [$read:expr] [$write:expr] [$open:expr]) => {{
        type __Room = $crate::kit::inbox::room::Room;
        type __Deed = $crate::kit::inbox::room::Deed;
        type __Finger = $crate::kit::inbox::room::Finger;
        #[derive(Clone)]
        struct __Run {
            kit: ::std::rc::Rc<$crate::kit::inbox::draw::Kit>,
            room: State<__Room>,
            read: $crate::kit::inbox::Read,
            write: $crate::kit::inbox::Write,
            open: ::core::option::Option<State<bool>>,
            clear: ::std::rc::Rc<::std::vec::Vec<(&'static str, ::otttter::EventHandler)>>,
        }
        type __Newest = ::otttter::Keep<::core::option::Option<__Run>>;
        fn __shift(now: f64) -> f64 {
            $crate::kit::inbox::shift(&format::date(now, format::Style::Short, ::core::option::Option::Some("sv-SE")), &format::time(now, format::Style::Short, ::core::option::Option::Some("sv-SE")), now)
        }
        fn __go(newest: __Newest, deed: __Deed, mut finger: __Finger) {
            let ::core::option::Option::Some(__run) = newest.get() else { return };
            finger.now = time::now();
            if ::core::matches!(deed, __Deed::Sync | __Deed::Tick) {
                finger.shift = __shift(finger.now);
            }
            let (__before, __old) = (__run.room.get(), (__run.read)());
            let (mut __room, mut __rows) = (__before.clone(), __old.clone());
            let mut __out = $crate::kit::inbox::room::Out::default();
            __run.kit.rules.act(&mut __room, &mut __rows, deed, &finger, &mut __out);
            let __told = __room.clone();
            if __room != __before {
                __run.room.set(__room);
            }
            if __rows != __old {
                (__run.write)(__rows.clone());
            }
            for __tale in &__out.tales {
                __run.kit.rules.tell(__tale, &__told, &__rows);
                if *__tale == $crate::kit::inbox::room::Tale::Clear {
                    $crate::__pk_fire!(__run.clear, "click", "");
                }
            }
            if __out.feel && __run.kit.look.has("haptic") {
                vibrate::pulse(12);
            }
            if __out.sound {
                for (__wait, __tone) in [(0, 740.0), (90, 988.0)] {
                    timer::after(__wait, move || audio::play(&audio::Tone { frequency: __tone, milliseconds: 110, volume: 0.05, ..::core::default::Default::default() }));
                }
            }
            if ::otttter::functions::visibility::hidden() && ::otttter::functions::notification::permission() == ::otttter::functions::notification::Permission::Granted {
                for (__name, __words) in &__out.notices {
                    let _ = ::otttter::functions::notification::show(__name, __words, ::core::option::Option::None, |_| {});
                }
            }
            if __out.ask {
                ::otttter::functions::notification::request(move |__answer| __go(newest, __Deed::Allowed(::core::matches!(__answer, ::core::result::Result::Ok(::otttter::functions::notification::Permission::Granted))), __Finger::default()));
            }
            if __out.shut {
                if let ::core::option::Option::Some(__open) = __run.open {
                    if __open.get() {
                        __open.set(false);
                        page::focus(&::std::format!("{}-bell", __run.kit.uid));
                    }
                }
            }
            if __out.flip {
                if let ::core::option::Option::Some(__open) = __run.open {
                    __open.set(!__open.get());
                }
            }
            if let ::core::option::Option::Some(__id) = __out.click {
                timer::after(0, move || ::otttter::functions::files::ask(&__id));
            }
            if let ::core::option::Option::Some(__id) = __out.focus {
                timer::after(20, move || page::focus(&__id));
            }
            for (__wait, __deed) in __out.later {
                timer::after(__wait, move || __go(newest, __deed, __Finger::default()));
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, newest: __Newest, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Inbox(__deed) = __act {
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __go(newest, __deed.clone(), __Finger { x: __e.x, y: __e.y, buttons: __e.buttons, touch: __e.pointer_type == "touch", key: __e.key, value: __e.value, scroll: __e.scroll_top, command: __e.ctrl || __e.meta || __e.alt, ..::core::default::Default::default() });
                    })) });
                }
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, newest, own),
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
        fn __host(mut p: $crate::kit::Inbox<Node>, read: $crate::kit::inbox::Read, write: $crate::kit::inbox::Write, open: ::core::option::Option<State<bool>>, clear: ::std::vec::Vec<(&'static str, ::otttter::EventHandler)>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __first = __Room { prefs: $crate::kit::inbox::item::InboxPrefs { sound: p.look.has("sound"), desktop: p.look.has("desktop"), ..::core::default::Default::default() }, ..::core::default::Default::default() };
            let __room: State<__Room> = state(__first);
            let __trigger = p.trigger.take();
            let (__kit, mut __slots) = $crate::kit::inbox::draw::Kit::new(p, &__uid, true);
            let __run = __Run { kit: ::std::rc::Rc::new(__kit), room: __room, read, write, open, clear: ::std::rc::Rc::new(clear) };
            let __newest: __Newest = keep(::core::option::Option::None);
            __newest.set(::core::option::Option::Some(__run.clone()));
            let (__rows, __seen) = ((__run.read)(), __room.get());
            let __name = __run.kit.remember.clone();
            let __line: ::otttter::Keep<::core::option::Option<broadcast::Channel>> = keep(::core::option::Option::None);
            let __text = keep(::std::string::String::new());
            let __saves = __name.clone();
            effect_with_cleanup((), move || {
                if let ::core::option::Option::Some(__name) = &__saves {
                    if let ::core::option::Option::Some(__old) = storage::local::get(__name) {
                        __text.set(__old.clone());
                        __go(__newest, __Deed::Heard(__old), __Finger::default());
                    }
                    __line.set(::core::option::Option::Some(broadcast::open(__name, move |__heard| {
                        __go(__newest, __Deed::Heard(__heard.clone()), __Finger::default());
                        if let ::core::option::Option::Some(__run) = __newest.get() {
                            __text.set(__run.room.get().save(&(__run.read)(), &__heard));
                        }
                    })));
                }
                __go(__newest, __Deed::Tick, __Finger::default());
                let __eyes = ::otttter::functions::visibility::watch(move |__hidden| __go(__newest, __Deed::Hidden(__hidden), __Finger::default()));
                move || {
                    __eyes.stop();
                    if let ::core::option::Option::Some(__line) = __line.get() {
                        __line.close();
                    }
                    if let ::core::option::Option::Some(__run) = __newest.get() {
                        let __left = __run.room.get();
                        if let ::core::option::Option::Some(__undo) = __left.undo.as_ref().filter(|__undo| !__undo.gone.is_empty()) {
                            __run.kit.rules.tell(&$crate::kit::inbox::room::Tale::Delete(__undo.gone.clone()), &__left, &(__run.read)());
                        }
                    }
                }
            });
            effect($crate::kit::inbox::ids(&__rows), move || __go(__newest, __Deed::Sync, __Finger::default()));
            let __now = (__name.is_some() && __seen.started).then(|| __seen.save(&__rows, &__text.get()));
            effect(__now.clone(), move || {
                if let (::core::option::Option::Some(__name), ::core::option::Option::Some(__now)) = (&__name, &__now) {
                    if *__now != __text.get() {
                        __text.set(__now.clone());
                        storage::local::set(__name, __now);
                        if let ::core::option::Option::Some(__line) = __line.get() {
                            __line.post(__now);
                        }
                    }
                }
            });
            let __number = __run.kit.number(&__seen, &__rows);
            let __shown = __run.kit.look.has("tab_badge").then_some(__number as u64);
            effect(__shown, move || match __shown {
                ::core::option::Option::Some(0) => ::otttter::functions::badge::clear(),
                ::core::option::Option::Some(__many) => ::otttter::functions::badge::set(__many),
                ::core::option::Option::None => {}
            });
            let __wish = open.map(|__open| __open.get());
            let __lift = __run.kit.lift();
            effect(__wish, move || {
                if __wish.is_some_and(|__wish| __wish != __room.get().up) {
                    ::otttter::functions::files::ask(&__lift);
                }
            });
            __slots.trigger = __trigger.map(|__node| match open {
                ::core::option::Option::Some(__open) => $crate::__arm!(__node; aria-haspopup: "dialog", aria-expanded: __open.get().to_string(), onclick: move || __open.set(!__open.get()),),
                ::core::option::Option::None => $crate::__arm!(__node; "popovertarget": __run.kit.id.clone(), aria-haspopup: "dialog",),
            });
            __node(__run.kit.draw(&__seen, &__rows, __slots, open.is_some()), __newest, &mut own)
        }
        let (__own, __clear) = $crate::__pk_split!([$($a)*], ["click"]);
        __host($p, $read, $write, $open, __clear, __own)
    }};
}

#[macro_export]
macro_rules! notif {
    (@view $p:ident [] $b:tt $o:tt) => {{
        if $p.drawn() {
            $crate::__inbox_drawn!($p.draw(false), ::std::vec::Vec::<::otttter::Attr>::new())
        } else {
            let (__class, __body) = $crate::__notif_body!($p);
            let __unread = $p.is_unread();
            match $p.address() {
                ::core::option::Option::Some(__h) => div![role: "listitem", a![class: $crate::kit::cx(&[&__class, $p.link_hover()]), href: __h, data-unread: __unread.to_string(), id: $p.look.id.take(), __body]],
                ::core::option::Option::None => div![class: __class, role: "listitem", data-unread: __unread.to_string(), id: $p.look.id.take(), __body],
            }
        }
    }};
    (@view $p:ident [$($a:tt)+] $b:tt $o:tt) => {{
        if $p.drawn() {
            let (__own, _) = $crate::__pk_split!([$($a)+], ["-"]);
            $crate::__inbox_drawn!($p.draw(true), __own)
        } else {
            let (__class, __body) = $crate::__notif_body!($p);
            let __unread = $p.is_unread();
            div![role: "listitem",
                button![class: $crate::kit::cx(&[&__class, $p.link_hover()]), "type": "button", data-unread: __unread.to_string(), id: $p.look.id.take(), $($a)+ __body],
            ]
        }
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start notif Notif; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start notif Notif; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __notif_body {
    ($p:ident) => {{
        let __unread = $p.is_unread();
        let __pic: ::core::option::Option<Node> = match $p.avatar.take() {
            ::core::option::Option::Some(__a) => ::core::option::Option::Some(span![class: "inline-flex size-9 shrink-0 items-center justify-center", __a]),
            ::core::option::Option::None => $p.icon.take().map(|__v: $crate::Visual| span![class: $p.icon_classes(), aria-hidden: "true", $crate::__vis!(__v)]),
        };
        let __kids = ::std::mem::take(&mut $p.kids);
        let __body: ::std::vec::Vec<Node> = ::std::vec![
            Node::from(__pic),
            span![class: "block min-w-0 flex-1 py-0.5",
                span![class: "flex items-baseline gap-3",
                    $p.title.take().map(|__t| span![class: $p.title_classes(), __t]),
                    $p.time.take().map(|__t| span![class: "shrink-0 text-xs text-stone-600 tabular-nums dark:text-stone-400", __t]),
                ],
                $p.text.take().map(|__t| span![class: "mt-0.5 block text-stone-600 [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:2] overflow-hidden dark:text-stone-400", __t]),
                __kids,
            ],
            span![class: $p.dot_classes(), hidden: !__unread, span![class: "sr-only", "Unread"]],
        ];
        ($p.class(), __body)
    }};
}
