mod draw;
pub mod item;
pub mod live;
pub mod words;

use super::{Part, Slots};
use crate::kit::area::safe;
use crate::kit::sect::{Bell, Judge, Run};
use crate::{Look, Num, Strs, Visual};

pub use item::{stepitem, StepFull, StepItem, StepItems, StepState};
pub use live::{Deed, Kit, Mood};
pub use words::StepWord;

const LAYS: [&str; 6] = ["vertical", "inline", "bar", "arrows", "cards", "ring"];
const SKINS: [&str; 7] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "paper"];

props! {
    Steps [
        "vertical", "dots", "inline", "bar", "arrows", "cards", "ring", "scroll", "boxed", "count", "percent", "unfold", "pulse",
        "clickable", "linear", "wizard", "wait", "again", "haptic", "sound", "loading",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "paper"
    ] {
        items: StepItems<N>,
        notes: Strs,
        times: Strs,
        states: Strs,
        current: Num,
        label: String,
        title: String,
        text: String,
        lang: String,
        path: String,
        phone: String,
        carrier: Visual,
        back: String,
        next: String,
        skip: String,
        finish: String,
        again: String,
        thanks: N,
        error: String,
        loading: bool,
        check: Judge,
        change: Bell<usize>,
        onnext: Bell<usize>,
        onskip: Bell<usize>,
        onfinish: Run,
        remember: String,
        mark_class: String,
        title_class: String,
        text_class: String,
        line_class: String,
        list_class: String,
        item_class: String,
        panel_class: String,
    }
}

pub struct Flight {
    look: Look,
    lay: &'static str,
    items: Vec<StepItem>,
    keys: Vec<String>,
    counts: Vec<usize>,
    first: usize,
    seek: bool,
    busy: bool,
    label: Option<String>,
    title: Option<String>,
    text: Option<String>,
    lang: Option<String>,
    phone: Option<String>,
    carrier: Option<Visual>,
    back: Option<String>,
    next: Option<String>,
    skip: Option<String>,
    finish: Option<String>,
    again: Option<String>,
    error: Option<String>,
    mark_class: Option<String>,
    title_class: Option<String>,
    text_class: Option<String>,
    line_class: Option<String>,
    list_class: Option<String>,
    item_class: Option<String>,
    panel_class: Option<String>,
}

fn trimmed(path: &str) -> &str {
    path.split(['?', '#']).next().unwrap_or_default().trim_end_matches('/')
}

fn placed(items: &[StepItem], path: &str) -> Option<usize> {
    let path = trimmed(path);
    let steps = || items.iter().enumerate().filter_map(|(at, item)| item.href.as_deref().map(|href| (at, trimmed(href))));
    let same = steps().find(|(_, href)| *href == path);
    let above = || steps().filter(|(_, href)| !href.is_empty() && path.strip_prefix(href).is_some_and(|rest| rest.starts_with('/'))).max_by_key(|(_, href)| href.len());
    same.or_else(above).map(|(at, _)| at)
}

fn told(items: &[StepItem]) -> Option<usize> {
    let live = |item: &StepItem| matches!(item.state, Some(StepState::Now | StepState::Busy | StepState::Wrong | StepState::Careful));
    let passed = |item: &StepItem| matches!(item.state, Some(StepState::Done | StepState::Skipped));
    items.iter().any(|item| item.state.is_some()).then(|| items.iter().position(live).unwrap_or_else(|| items.iter().take_while(|item| passed(item)).count()))
}

fn keyed(items: &[StepItem]) -> Vec<String> {
    let twin = |at: usize| items[..at].iter().filter(|item| item.title == items[at].title).count();
    (0..items.len()).map(|at| format!("{} {}", items[at].title, twin(at))).collect()
}

fn filled(list: &Option<Strs>, at: usize) -> Option<String> {
    list.as_ref().and_then(|list| list.get(at)).filter(|text| !text.trim().is_empty()).map(str::to_string)
}

impl<N> Steps<N> {
    fn found(&self) -> Option<usize> {
        let mut items: Vec<StepItem> = self.items.iter().flat_map(|items| &items.0).map(|one| one.item.clone()).collect();
        for (at, item) in items.iter_mut().enumerate() {
            item.state = item.state.or_else(|| filled(&self.states, at).and_then(|name| StepState::named(&name)));
        }
        let given = self.current.map(Num::get).filter(|now| now.is_finite()).map(|now| now.max(0.0).round() as usize);
        given.or_else(|| self.path.as_deref().and_then(|path| placed(&items, path))).or_else(|| told(&items)).map(|now| now.min(items.len()))
    }

    pub fn start(&self) -> usize {
        self.found().unwrap_or(0)
    }
}

impl Flight {
    pub fn new<N>(p: Steps<N>) -> (Flight, Slots<N>) {
        let found = p.found();
        let (mut items, mut bodies): (Vec<StepItem>, Vec<Vec<N>>) = p.items.unwrap_or_default().0.into_iter().map(|one| (one.item, one.body)).unzip();
        for (at, kid) in p.kids.into_iter().enumerate() {
            if let Some(body) = bodies.get_mut(at) {
                body.push(kid);
            }
        }
        for (at, item) in items.iter_mut().enumerate() {
            item.text = item.text.take().or_else(|| filled(&p.notes, at));
            item.time = item.time.take().or_else(|| filled(&p.times, at));
            item.state = item.state.or_else(|| filled(&p.states, at).and_then(|name| StepState::named(&name)));
            item.href = item.href.take().and_then(|href| safe(href.trim()));
        }
        let flight = Flight {
            lay: LAYS.into_iter().find(|lay| p.look.has(lay)).unwrap_or("row"),
            keys: keyed(&items),
            counts: bodies.iter().map(Vec::len).collect(),
            first: found.unwrap_or(0),
            seek: found.is_none() && p.path.is_none() && items.iter().any(|item| item.href.is_some()),
            busy: p.loading.unwrap_or_else(|| p.look.has("loading")),
            label: p.label,
            title: p.title,
            text: p.text,
            lang: p.lang,
            phone: p.phone,
            carrier: p.carrier,
            back: p.back,
            next: p.next,
            skip: p.skip,
            finish: p.finish,
            again: p.again,
            error: p.error.filter(|error| !error.is_empty()),
            mark_class: p.mark_class,
            title_class: p.title_class,
            text_class: p.text_class,
            line_class: p.line_class,
            list_class: p.list_class,
            item_class: p.item_class,
            panel_class: p.panel_class,
            look: p.look,
            items,
        };
        (flight, Slots { kids: bodies.into_iter().flatten().collect(), reveal: p.thanks, panels: Vec::new() })
    }

    fn word(&self, which: StepWord) -> &'static str {
        words::word(self.lang.as_deref(), which)
    }

    fn place(&self, at: usize) -> String {
        let many = self.items.len();
        self.word(StepWord::Count).replace("{n}", &(at + 1).min(many).to_string()).replace("{m}", &many.to_string())
    }

    fn after(&self, at: usize) -> usize {
        (at + 1..self.items.len()).find(|next| !self.items[*next].disabled).unwrap_or(self.items.len())
    }

    fn before(&self, at: usize) -> Option<usize> {
        (0..at.min(self.items.len())).rev().find(|back| !self.items[*back].disabled)
    }

    pub fn state(&self, at: usize, now: usize, mood: &Mood) -> StepState {
        let here = at == now;
        match self.items[at].state {
            _ if here && self.error.is_some() => StepState::Wrong,
            _ if here && self.busy => StepState::Busy,
            Some(own) => own,
            None if !here && mood.skipped.contains(&at) => StepState::Skipped,
            None if here => StepState::Now,
            None if at < now || at < mood.seen => StepState::Done,
            None => StepState::Next,
        }
    }

    pub fn minutes(&self, now: usize, mood: &Mood) -> Option<f64> {
        let left: f64 = self.items.iter().enumerate().skip(now).filter(|(at, _)| !mood.skipped.contains(at)).filter_map(|(_, item)| item.minutes).sum();
        (left > 0.0).then(|| left.ceil())
    }
}

pub fn light<N>(p: Steps<N>, now: Option<usize>) -> Part<N> {
    let (mut flight, slots) = Flight::new(p);
    flight.seek &= now.is_none();
    let now = now.unwrap_or(flight.first);
    flight.draw(now, None, slots)
}

#[macro_export]
macro_rules! steps {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_steps!([$($o)*] $b $p $a) };
    ([$($v:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start steps Steps; items: [$($v),*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start steps Steps; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_steps {
    ([] [] $p:ident $a:tt) => { $crate::__steps!(@light $p $a ::core::option::Option::None) };
    ([] [$b:expr] $p:ident $a:tt) => { $crate::__steps!(@light $p $a ::core::option::Option::Some($b.get())) };
    ([(clickable) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__steps!(@rich $p $a $b) };
    ([(linear) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__steps!(@rich $p $a $b) };
    ([(wizard) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__steps!(@rich $p $a $b) };
    ([remember $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__steps!(@rich $p $a $b) };
    ([$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_steps!([$($o)*] $b $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __steps {
    (@rich $p:ident $a:tt []) => {{
        let __own: State<usize> = state($p.start());
        $crate::__steps!(@rich $p $a [__own])
    }};
    (@rich $p:ident $a:tt [$b:expr]) => { $crate::__tick_run!($crate::kit::stepper::Kit, $crate::kit::Steps<Node>, $p, $b, $a) };
    (@light $p:ident [$($a:tt)*] $now:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, own),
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
        let __now: ::core::option::Option<usize> = $now;
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($crate::kit::stepper::light($p, __now), &mut __own)
    }};
}
