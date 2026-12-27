use std::rc::Rc;

use super::block::Save;
use super::color::math::parse;
use super::facts::FactTell;
use super::list::RowFlip;
use super::sect::Run;
use super::{Act, Part, Slots};
use crate::kit::entry::Tell;
use crate::kit::short_hash;
use crate::{Choose, Color, Num, Rows, Visual};

mod draw;
pub mod item;
pub mod live;
mod read;
mod sign;
mod words;

pub use item::{tofix, FormRead, ToFix, ToFixes};
pub use live::{Deed, Kit, Mood};

const LAYOUTS: [&str; 10] = ["line", "inline", "rail", "float", "sheet", "banner", "card", "table", "terminal", "box"];
const SKINS: [&str; 7] = ["neon", "aurora", "clay", "crystal", "holo", "paper", "metal"];
const MOST: usize = 50;

props! {
    Errors [
        "live", "native", "walk", "focus", "copy", "search", "fold", "folded", "group", "alike", "fix_all", "offline", "haptic", "sound", "close", "loading", "nocount", "center", "inside", "still", "quiet",
        "line", "inline", "rail", "float", "sheet", "banner", "card", "table",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal",
    ] {
        title: String,
        items: ToFixes,
        level: Num,
        title_class: String,
        item_class: String,
        text: String,
        layout: String,
        icon: Visual,
        actions: N,
        footer: N,
        art: N,
        send: String,
        done: String,
        done_text: String,
        max: Num,
        save: String,
        request: String,
        wait: Num,
        headroom: Num,
        keys: String,
        tries: Num,
        linger: Num,
        json: String,
        form: ToFixes,
        names: Rows,
        prefix: String,
        lang: String,
        say: Rows,
        color: String,
        remember: String,
        loading: bool,
        head_class: String,
        text_class: String,
        list_class: String,
        mark_class: String,
        foot_class: String,
        bar_class: String,
        at: Spot,
        onclear: Run,
        onsend: Run,
        onretry: Run,
        onjump: Tell,
        onfix: Tell,
        onskip: RowFlip,
        onkeep: FactTell,
        past: Past,
        left: u32,
        away: bool,
        saver: Save,
        opener: Tell,
    }
}

#[derive(Clone)]
pub struct Spot {
    pub now: String,
    pub go: Tell,
}

pub trait FaultSpot: Sized {
    fn spot(&self) -> String;
    fn from_spot(text: &str) -> Option<Self>;
}

impl FaultSpot for String {
    fn spot(&self) -> String {
        self.clone()
    }

    fn from_spot(text: &str) -> Option<String> {
        Some(text.into())
    }
}

macro_rules! spots {
    ($($ty:ty),*) => {$(
        impl FaultSpot for $ty {
            fn spot(&self) -> String {
                self.to_string()
            }

            fn from_spot(text: &str) -> Option<$ty> {
                text.trim().parse().ok()
            }
        }
    )*};
}
spots!(usize, i32, i64, u8, u32);

pub fn spot(now: impl FaultSpot, go: impl Fn(String) + 'static) -> Spot {
    Spot { now: now.spot(), go: Rc::new(go) }
}

pub enum Paint {
    Named(Color),
    Own(String),
}

impl Choose<Paint> for Color {
    fn choose(self) -> Option<Paint> {
        Some(Paint::Named(self))
    }
}

impl Choose<Paint> for &str {
    fn choose(self) -> Option<Paint> {
        let name = self.trim();
        Color::parse(name).map(Paint::Named).or_else(|| parse(name).map(|color| Paint::Own(color.solid().hex())))
    }
}

impl Choose<Paint> for String {
    fn choose(self) -> Option<Paint> {
        Choose::<Paint>::choose(self.as_str())
    }
}

impl Choose<Paint> for &String {
    fn choose(self) -> Option<Paint> {
        Choose::<Paint>::choose(self.as_str())
    }
}

impl<C: Choose<Paint>> Choose<Paint> for Option<C> {
    fn choose(self) -> Option<Paint> {
        self.and_then(Choose::<Paint>::choose)
    }
}

#[derive(Clone)]
pub struct Seen {
    pub key: String,
    pub one: ToFix,
    pub fixed: bool,
}

#[derive(Clone, Default)]
pub struct Past {
    started: bool,
    pub round: u32,
    pub rows: Vec<Seen>,
    pub cleared: u32,
    pub mended: u32,
    pub last: String,
    pub came: u32,
    pub nudge: u32,
    pub open: bool,
    pub late: bool,
    pub gone: bool,
    pub back: bool,
    tries: Option<f64>,
    sent: bool,
    away: bool,
}

impl Past {
    fn fresh(&mut self, now: Vec<(String, ToFix)>) {
        self.round += 1;
        self.came += 1;
        self.late = self.started;
        self.sent = false;
        self.last.clear();
        self.rows = now.into_iter().map(|(key, one)| Seen { key, one, fixed: false }).collect();
    }

    fn merge(&mut self, now: Vec<(String, ToFix)>) {
        for seen in &mut self.rows {
            let open = now.iter().any(|(key, _)| *key == seen.key);
            if !open && !seen.fixed {
                self.mended += 1;
                self.last = if seen.one.name.is_empty() { seen.one.text.clone() } else { seen.one.name.clone() };
            }
            seen.fixed = !open;
        }
        let mut place = 0;
        for (key, one) in now {
            match self.rows.iter().position(|seen| seen.key == key) {
                Some(at) => {
                    self.rows[at].one = one;
                    place = at + 1;
                }
                None => {
                    self.rows.insert(place, Seen { key, one, fixed: false });
                    place += 1;
                }
            }
        }
    }
}

pub struct Pulse {
    pub cleared: u32,
    pub came: u32,
    pub mended: u32,
    pub linger: Option<u32>,
    pub focus: bool,
    pub feels: (bool, bool),
    pub clear: Option<Run>,
}

impl Pulse {
    pub fn tone(&self) -> f64 {
        520.0 + 60.0 * f64::from(self.mended % 8)
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Errors { look: $from.look, kids: Vec::new(), actions: None, footer: None, art: None, $($field: $from.$field,)* }
    };
}

struct Extra<N> {
    kids: Vec<N>,
    actions: Option<N>,
    footer: Option<N>,
    art: Option<N>,
}

impl<N> Errors<N> {
    fn split(mut self) -> (Errors<()>, Extra<N>) {
        let extra = Extra { kids: std::mem::take(&mut self.kids), actions: self.actions.take(), footer: self.footer.take(), art: self.art.take() };
        let bare = bare!(self: title items level title_class item_class text layout icon send done done_text max save request wait headroom keys tries linger json form names prefix lang say
            color remember loading head_class text_class list_class mark_class foot_class bar_class at onclear onsend onretry onjump onfix onskip onkeep past left away saver opener);
        (bare, extra)
    }

    pub fn wear(&mut self, paint: impl Choose<Paint>) {
        match paint.choose() {
            Some(Paint::Named(color)) => self.look.color = Some(color),
            Some(Paint::Own(code)) => self.color = Some(code),
            None => {}
        }
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn says(&self) -> words::Says {
        let mut own: Vec<(String, String)> = self.say.iter().flat_map(Rows::iter).filter_map(|row| Some((row.first()?.clone(), row.get(1)?.clone()))).collect();
        for (key, text) in [("done", &self.done), ("done_text", &self.done_text), ("send", &self.send)] {
            own.extend(text.iter().map(|text| (key.into(), text.clone())));
        }
        words::Says { lang: self.lang.clone(), own }
    }

    fn read(&mut self) {
        let mut all = self.items.take().unwrap_or_default().0;
        all.extend(self.form.take().unwrap_or_default().0);
        if let Some(text) = self.json.take() {
            let rows = self.names.take().unwrap_or_default().0;
            let answer = read::answer(&text, read::Names { rows: &rows, prefix: self.prefix.as_deref().unwrap_or_default() });
            let broken = answer.broken;
            all.extend(answer.fixes.into_iter().map(|one| if broken && one.text.is_empty() { ToFix { text: self.says().say("server"), ..one } } else { one }));
            self.text = self.text.take().or(answer.title);
            self.request = self.request.take().or(answer.request);
            self.wait = self.wait.or(answer.wait.map(Num::from));
        }
        self.items = Some(ToFixes(if self.has("alike") { item::alike(all) } else { all }));
    }

    pub fn waits(&mut self) -> u32 {
        if self.json.is_some() {
            self.read();
        }
        self.wait.map(Num::get).filter(|wait| wait.is_finite() && *wait > 0.0).map_or(0, |wait| wait.ceil().min(86_400.0) as u32)
    }

    pub fn tried(&self) -> u64 {
        self.tries.map_or(0, |tries| tries.get().to_bits())
    }

    pub fn trace(&mut self, past: &Past, gone: u32, kept: &[String]) -> Past {
        self.read();
        let now = item::keyed(self.items.take().unwrap_or_default().0);
        let mut next = past.clone();
        let tries = self.tries.map(Num::get);
        let again = past.started && tries.is_some() && tries != past.tries;
        let shown = !past.sent && (past.cleared == 0 || gone != past.cleared);
        let open = now.iter().any(|(key, one)| one.counts() && !kept.contains(key));
        let known = now.iter().any(|(key, _)| past.rows.iter().any(|seen| seen.key == *key));
        if !now.is_empty() && !past.open && (past.rows.is_empty() || (open && (again || !shown || !known))) {
            next.fresh(now);
        } else {
            next.merge(now);
            next.cleared += u32::from(past.open && !open);
            next.sent |= again && !open;
            if again && past.open && open {
                next.nudge += 1;
                next.came += 1;
                next.late = true;
            }
        }
        let away = self.away.unwrap_or_default();
        next.back = !away && (past.away || (past.back && past.came == next.came));
        next.away = away;
        next.open = open;
        next.started = true;
        next.tries = tries;
        next.gone = !open && (next.sent || (next.cleared > 0 && gone == next.cleared));
        next
    }

    pub fn pulse(&self) -> Pulse {
        let past = self.past.clone().unwrap_or_default();
        let linger = self.linger.map(Num::get).unwrap_or(if self.onsend.is_some() { 0.0 } else { 8.0 });
        Pulse {
            cleared: past.cleared,
            came: past.came,
            mended: past.mended,
            linger: (linger.is_finite() && linger > 0.0).then(|| (linger * 1000.0).min(3_600_000.0) as u32),
            focus: self.has("focus") || (self.tries.is_some() && past.nudge > 0),
            feels: (self.has("haptic"), self.has("sound")),
            clear: self.onclear.clone(),
        }
    }

    fn name(&self, place: &str) -> String {
        let told: Vec<String> = self.items.iter().flat_map(|all| &all.0).map(ToFix::told).collect();
        format!("errors-{}", short_hash(&format!("{place}{}{}", self.title.as_deref().unwrap_or_default(), told.join("\u{1f}"))))
    }

    pub fn calls(&mut self) -> Calls {
        self.read();
        let all = item::keyed(self.items.clone().unwrap_or_default().0);
        Calls { rows: all.into_iter().map(|(key, one)| (key, one.field, one.cures.into_iter().map(|cure| cure.run).collect())).collect() }
    }
}

impl Errors<()> {
    fn lay(&self) -> &'static str {
        let named = self.layout.as_deref().and_then(|name| LAYOUTS.into_iter().find(|known| *known == name.trim()));
        named.or_else(|| LAYOUTS.into_iter().find(|name| self.has(name))).unwrap_or("box")
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.has(name))
    }

    fn cut(&self) -> usize {
        self.max.map(Num::get).filter(|max| *max >= 1.0).map_or(MOST, |max| max as usize)
    }

    fn round(&self) -> Option<&'static str> {
        const NAMES: [(&str, &str); 9] = [
            ("rounded-none", "0"),
            ("rounded-xs", "xs"),
            ("rounded-sm", "xs"),
            ("rounded-md", "sm"),
            ("rounded-lg", "md"),
            ("rounded-xl", "lg"),
            ("rounded-2xl", "xl"),
            ("rounded-3xl", "xxl"),
            ("rounded-full", "xxl"),
        ];
        let given = self.look.class.as_deref().unwrap_or_default().split_whitespace().rev().find_map(|word| NAMES.iter().find(|(name, _)| *name == word));
        given.map(|(_, round)| *round).or_else(|| self.look.radius.map(|radius| radius.pick(["0", "sm", "md", "lg", "xl", "xxl"])))
    }
}

pub fn light<N>(p: Errors<N>, place: &str) -> Part<N> {
    let id = p.look.id.clone().unwrap_or_else(|| p.name(place));
    let (p, extra) = p.split();
    draw::light(p, extra, &id)
}

struct Packed {
    actions: bool,
    footer: bool,
    art: bool,
}

impl Packed {
    fn pack<N>(extra: Extra<N>) -> (Packed, Slots<N>) {
        let packed = Packed { actions: extra.actions.is_some(), footer: extra.footer.is_some(), art: extra.art.is_some() };
        let panels = [extra.actions, extra.footer, extra.art].into_iter().flatten().collect();
        (packed, Slots { kids: extra.kids, reveal: None, panels })
    }

    fn open<N>(&self, slots: Slots<N>) -> Extra<N> {
        let mut panels = slots.panels.into_iter();
        let mut take = |on: bool| if on { panels.next() } else { None };
        Extra { actions: take(self.actions), footer: take(self.footer), art: take(self.art), kids: slots.kids }
    }
}

#[derive(Clone, Default)]
pub struct Calls {
    rows: Vec<(String, Option<String>, Vec<Run>)>,
}

impl Calls {
    pub fn run(&self, act: &Act) -> Option<&str> {
        let row = |key: &str| self.rows.iter().find(|(known, ..)| known == key);
        match act {
            Act::Fault(Deed::Jump(key)) => return row(key).and_then(|(_, field, _)| field.as_deref()),
            Act::Fault(Deed::Cure(key, at)) => row(key).and_then(|(.., runs)| runs.get(*at)).into_iter().for_each(|run| run()),
            _ => {}
        }
        None
    }
}

fn keys(given: Option<&str>) -> Vec<(String, bool)> {
    given.unwrap_or("f8").split(',').map(str::trim).filter(|key| !key.is_empty()).flat_map(|key| [(key.to_string(), true), (format!("shift+{key}"), false)]).collect()
}

#[macro_export]
macro_rules! errors {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_errors!([$($o)*] [$($b)*] $p $a [$($o)*]) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start errors Errors; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start errors Errors; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_errors {
    ([] [] $p:ident $a:tt $all:tt) => { $crate::__errors_light!($p $a) };
    ([] $b:tt $p:ident $a:tt $all:tt) => { $crate::__errors_rich!($b $p $a $all) };
    ([(live) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(walk) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(focus) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(copy) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(fix_all) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(offline) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(haptic) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(sound) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([(close) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([json $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([request $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([save $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([wait $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([keys $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([tries $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([linger $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([remember $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([at $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onclear $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onsend $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onretry $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onjump $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onfix $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onskip $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([onkeep $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!(@rich $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_errors!([$($o)*] $($n)*) };
    (@rich $b:tt $p:ident $a:tt $all:tt) => { $crate::__errors_rich!($b $p $a $all) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __errors_light {
    ($p:ident [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &$crate::kit::fault::Calls, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = calls.clone();
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| {
                    if let ::core::option::Option::Some(__field) = __mine.run(&__act) {
                        page::focus(__field);
                        let __first = ::std::format!("{__field}-0");
                        timer::after(60, move || page::focus(&__first));
                    }
                })) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, own),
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
        let __calls = $p.calls();
        __node($crate::kit::fault::light($p, ::core::concat!(::core::line!(), ":", ::core::column!())), &__calls, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __errors_wants {
    ($p:ident []) => {};
    ($p:ident [(offline) $($o:tt)*]) => {
        $p.away = ::core::option::Option::Some(!online());
        $crate::__errors_wants!($p [$($o)*]);
    };
    ($p:ident [$x:tt $($o:tt)*]) => { $crate::__errors_wants!($p [$($o)*]); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __errors_waits {
    ($p:ident []) => {};
    ($p:ident [wait $($o:tt)*]) => { $crate::__errors_waits!(@clock $p); };
    ($p:ident [json $($o:tt)*]) => { $crate::__errors_waits!(@clock $p); };
    ($p:ident [$x:tt $($o:tt)*]) => { $crate::__errors_waits!($p [$($o)*]); };
    (@clock $p:ident) => {
        let __long = $p.waits();
        let (__end, __left) = (keep(0.0f64), state(__long));
        effect((__long, $p.tried()), move || {
            __end.set(time::now() + f64::from(__long) * 1000.0);
            __left.set(__long);
        });
        effect_with_cleanup(__left.get() > 0, move || {
            let __ticks = (__left.get() > 0).then(|| timer::every(1000, move || __left.set(((__end.get() - time::now()) / 1000.0).ceil().clamp(0.0, 86_400.0) as u32)));
            move || __ticks.into_iter().for_each(|__ticks| __ticks.stop())
        });
        $p.left = ::core::option::Option::Some(__left.get());
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __errors_rich {
    ([] $p:ident $a:tt $all:tt) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        $crate::__errors_rich!([__own] $p $a $all)
    }};
    ([$b:expr] $p:ident [$($a:tt)*] $all:tt) => {{
        let __kept: State<::std::vec::Vec<::std::string::String>> = $b;
        let (__gone, __past) = (state(0u32), keep($crate::kit::fault::Past::default()));
        let __name = uid();
        let __id = $p.look.id.get_or_insert_with(|| ::std::format!("errors-{__name}")).clone();
        $crate::__errors_wants!($p $all);
        $crate::__errors_waits!($p $all);
        let __next = $p.trace(&__past.get(), __gone.get(), &__kept.get());
        __past.set(__next.clone());
        $p.past = ::core::option::Option::Some(__next);
        let __pulse = ::std::rc::Rc::new($p.pulse());
        let (__came, __mended, __cleared) = (::std::rc::Rc::clone(&__pulse), ::std::rc::Rc::clone(&__pulse), __pulse);
        effect(__came.came, move || if __came.came > 0 && __came.focus {
            timer::after(0, move || page::focus(&__id));
        });
        effect(__mended.mended, move || if __mended.mended > 0 {
            if __mended.feels.0 {
                vibrate::pulse(12);
            }
            if __mended.feels.1 {
                audio::play(&audio::Tone { frequency: __mended.tone(), milliseconds: 60, volume: 0.07, ..::core::default::Default::default() });
            }
        });
        effect(__cleared.cleared, move || if __cleared.cleared > 0 {
            if let ::core::option::Option::Some(__clear) = &__cleared.clear {
                __clear();
            }
            if let ::core::option::Option::Some(__linger) = __cleared.linger {
                let __turn = __cleared.cleared;
                timer::after(__linger, move || __gone.set(__turn));
            }
        });
        $p.saver = ::core::option::Option::Some($crate::kit::block::saver(|__file, __text| download::file(__file, __text)));
        $p.opener = ::core::option::Option::Some($crate::kit::entry::teller(|__to| navigate::to(&::std::format!("#{__to}"))));
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::fault::Kit, $crate::kit::Errors<Node>, $p, move || __kept.get(), move |__new| __kept.set(__new), __attrs, __chip_ask)
    }};
}
