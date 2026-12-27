use std::rc::Rc;

use super::{Act, Kid, Part, Slots};
use crate::kit::color::math::Rgba;
use crate::kit::dot::Since;
use crate::kit::entry::Tell;
use crate::kit::sect::{Bell, Run};
use crate::kit::short_hash;
use crate::{Num, Strs, Visual};

pub mod count;
pub mod draw;
pub mod kinds;
pub mod live;
pub mod paint;
pub mod place;

pub use live::{Deed, Mood, Seat};

props! {
    Banner [
        "close", "noclose", "sticky", "bottom", "top", "left", "right", "over", "float", "island", "card", "corner", "side", "tab", "notch", "ribbon", "inline", "split", "start", "hides", "fold",
        "gone", "whole", "enter", "marquee", "reverse", "moving", "shine", "beam", "confetti", "noise", "arrows", "nodots", "paused", "offline",
        "aurora", "neon", "clay", "crystal", "holo", "terminal", "paper", "metal",
    ] {
        icon: Visual,
        label: String,
        href: String,
        link: String,
        action: N,
        name: String,
        text_class: String,
        close_class: String,
        title: String,
        text: String,
        short: String,
        image: String,
        avatar: String,
        alt: String,
        kind: String,
        cta: String,
        cta_href: String,
        cta2: String,
        cta2_href: String,
        count: Num,
        count_text: String,
        rating: Num,
        value: Num,
        max: Num,
        code: String,
        from: Since,
        until: Since,
        after: String,
        units: Strs,
        clock: String,
        time: Num,
        wait: Num,
        items: BannerLines,
        every: Num,
        speed: Num,
        field: String,
        bad: String,
        thanks: String,
        rate: RateScale,
        ends: Strs,
        cookies: Uses,
        days: Num,
        accept: String,
        reject: String,
        settings: String,
        save: String,
        always: String,
        again: String,
        state: String,
        done: String,
        failed: String,
        copied: String,
        remember: String,
        version: String,
        mini: String,
        more: N,
        more_text: String,
        close_text: String,
        says: Says,
        under: Num,
        above: String,
        own: Rgba,
        colors: Strs,
        art: String,
        photo: String,
        video: String,
        poster: String,
        label_class: String,
        title_class: String,
        link_class: String,
        cta_class: String,
        icon_class: String,
        clock_class: String,
        panel_class: String,
        onopen: Run,
        onclose: Run,
        onaction: Run,
        onsecond: Run,
        ondone: Run,
        onsend: Tell,
        onrate: Tell,
        onchoose: Bell<CookieChoice>,
        onturn: Bell<usize>,
        pulse: Pulse,
    }
}

macro_rules! carried {
    ($p:ident $($name:ident)*) => {
        Banner { look: $p.look, kids: Vec::new(), action: None, more: None, $($name: $p.$name,)* }
    };
}

impl<N> Banner<N> {
    fn bare(self) -> (Banner<()>, Slots<N>) {
        let slots = Slots { kids: self.kids, reveal: self.action, panels: self.more.into_iter().collect() };
        let p = carried!(self
            icon label href link name text_class close_class title text short image avatar alt kind cta cta_href cta2 cta2_href count count_text rating value max code
            from until after units clock time wait items every speed field bad thanks rate ends cookies days accept reject settings save always again state done failed copied
            remember version mini more_text close_text says under above own colors art photo video poster
            label_class title_class link_class cta_class icon_class clock_class panel_class
            onopen onclose onaction onsecond ondone onsend onrate onchoose onturn pulse);
        (p, slots)
    }

    pub fn wear(&mut self, tint: impl Into<paint::Tint>) {
        let paint::Tint(color, own) = tint.into();
        if color.is_some() {
            self.look.color = color;
        }
        self.own = own;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Net {
    #[default]
    Unwatched,
    Fine,
    Lost,
    Back,
}

pub fn chooser(tell: impl Fn(CookieChoice) + 'static) -> Bell<CookieChoice> {
    Rc::new(tell)
}

pub fn turner(tell: impl Fn(usize) + 'static) -> Bell<usize> {
    Rc::new(tell)
}

props! {
    Banners ["top", "bottom", "sticky", "over", "left", "right", "corner"] {
        name: String,
    }
}

impl<N> Banners<N> {
    pub fn class(&self) -> String {
        let has = |word: &str| self.look.has(word);
        let edge = if has("bottom") { "bottom-0" } else { "top-0" };
        let place = match (has("corner"), has("over"), has("sticky")) {
            (true, ..) => {
                let near = if has("top") { "top-3" } else { "bottom-[calc(0.75rem+env(safe-area-inset-bottom))]" };
                format!("fixed z-50 w-[min(23rem,calc(100%-2rem))] gap-3 {near} {} print:hidden", if has("left") { "start-4" } else { "end-4" })
            }
            (_, true, _) => format!("fixed inset-x-0 z-50 {edge} print:hidden"),
            (_, _, true) => format!("sticky z-40 w-full {edge}"),
            _ if has("bottom") => "fixed inset-x-0 bottom-0 z-50 print:hidden".into(),
            _ => "relative w-full".into(),
        };
        self.look.finish(&format!("flex min-w-0 flex-col {place}"))
    }
}

pub type Copier = Rc<dyn Fn(String)>;

#[derive(Clone, Default)]
pub struct Pulse {
    pub now: f64,
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub live: bool,
    pub waiting: bool,
    pub away: bool,
    pub hidden: bool,
    pub note: String,
    pub net: Net,
    pub copy: Option<Copier>,
    pub save: Option<Tell>,
    pub clock: Option<Rc<dyn Fn() -> f64>>,
    pub reload: Option<Run>,
}

impl Pulse {
    pub fn early(&self) -> bool {
        self.start.is_some_and(|start| self.now < start)
    }

    pub fn over(&self) -> bool {
        self.end.is_some_and(|end| self.now >= end)
    }

    pub fn wake(&self) -> Option<u32> {
        if let Some(start) = self.start.filter(|start| *start > self.now) {
            return Some((start - self.now).ceil().min(60_000.0) as u32);
        }
        self.end.and_then(|end| count::wake(end - self.now))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BannerLine {
    pub text: String,
    pub title: Option<String>,
    pub label: Option<String>,
    pub icon: Option<Visual>,
    pub href: Option<String>,
    pub link: Option<String>,
}

pub fn bannerline(text: impl Into<String>) -> BannerLine {
    BannerLine { text: text.into(), ..BannerLine::default() }
}

impl BannerLine {
    pub fn title(mut self, title: impl Into<String>) -> BannerLine {
        self.title = Some(title.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> BannerLine {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> BannerLine {
        self.icon = Some(icon.into());
        self
    }

    pub fn href(mut self, href: impl Into<String>) -> BannerLine {
        self.href = Some(href.into());
        self
    }

    pub fn link(mut self, link: impl Into<String>) -> BannerLine {
        self.link = Some(link.into());
        self
    }
}

impl From<&str> for BannerLine {
    fn from(text: &str) -> BannerLine {
        bannerline(text)
    }
}

impl From<String> for BannerLine {
    fn from(text: String) -> BannerLine {
        bannerline(text)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for BannerLine {
    fn from((text, href): (A, B)) -> BannerLine {
        bannerline(text.to_string()).href(href.to_string())
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for BannerLine {
    fn from((label, text, href): (A, B, C)) -> BannerLine {
        bannerline(text.to_string()).label(label.to_string()).href(href.to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BannerLines(pub Vec<BannerLine>);

impl<T: Into<BannerLine>> From<Vec<T>> for BannerLines {
    fn from(all: Vec<T>) -> BannerLines {
        BannerLines(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<BannerLine>, const COUNT: usize> From<[T; COUNT]> for BannerLines {
    fn from(all: [T; COUNT]) -> BannerLines {
        BannerLines(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CookieGroup {
    pub name: String,
    pub text: Option<String>,
    pub always: bool,
}

pub fn cookiegroup(name: impl Into<String>) -> CookieGroup {
    CookieGroup { name: name.into(), ..CookieGroup::default() }
}

impl CookieGroup {
    pub fn text(mut self, text: impl Into<String>) -> CookieGroup {
        self.text = Some(text.into());
        self
    }

    pub fn always(mut self) -> CookieGroup {
        self.always = true;
        self
    }
}

impl From<&str> for CookieGroup {
    fn from(name: &str) -> CookieGroup {
        cookiegroup(name)
    }
}

impl From<String> for CookieGroup {
    fn from(name: String) -> CookieGroup {
        cookiegroup(name)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for CookieGroup {
    fn from((name, text): (A, B)) -> CookieGroup {
        cookiegroup(name.to_string()).text(text.to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uses(pub Vec<CookieGroup>);

impl<T: Into<CookieGroup>> From<Vec<T>> for Uses {
    fn from(all: Vec<T>) -> Uses {
        Uses(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<CookieGroup>, const COUNT: usize> From<[T; COUNT]> for Uses {
    fn from(all: [T; COUNT]) -> Uses {
        Uses(all.into_iter().map(Into::into).collect())
    }
}

impl Uses {
    pub fn choice(&self, picks: &[String]) -> CookieChoice {
        let (yes, no) = self.0.iter().partition::<Vec<&CookieGroup>, _>(|one| one.always || picks.contains(&one.name));
        let names = |all: Vec<&CookieGroup>| all.into_iter().map(|one| one.name.clone()).collect();
        CookieChoice { accepted: names(yes), refused: names(no) }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CookieChoice {
    pub accepted: Vec<String>,
    pub refused: Vec<String>,
}

impl CookieChoice {
    pub fn has(&self, name: &str) -> bool {
        self.accepted.iter().any(|one| one == name)
    }

    pub fn all(&self) -> bool {
        self.refused.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Says(pub Vec<(String, String)>);

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for Says {
    fn from(all: Vec<(A, B)>) -> Says {
        Says(all.iter().map(|(from, to)| (from.to_string(), to.to_string())).collect())
    }
}

impl<A: ToString, B: ToString, const COUNT: usize> From<[(A, B); COUNT]> for Says {
    fn from(all: [(A, B); COUNT]) -> Says {
        Says(all.iter().map(|(from, to)| (from.to_string(), to.to_string())).collect())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RateScale {
    Faces,
    Thumbs,
    Stars,
    Numbers(u8, u8),
    Words(Vec<String>),
}

impl From<&str> for RateScale {
    fn from(text: &str) -> RateScale {
        let name = text.trim();
        let range = name.split_once('-').and_then(|(low, high)| Some((low.trim().parse().ok()?, high.trim().parse().ok()?))).filter(|(low, high)| low < high && high - low <= 10);
        match (name, range) {
            ("thumbs", _) => RateScale::Thumbs,
            ("stars", _) => RateScale::Stars,
            (_, Some((low, high))) => RateScale::Numbers(low, high),
            _ => RateScale::Faces,
        }
    }
}

impl From<String> for RateScale {
    fn from(text: String) -> RateScale {
        RateScale::from(text.as_str())
    }
}

impl<T: ToString, const COUNT: usize> From<[T; COUNT]> for RateScale {
    fn from(all: [T; COUNT]) -> RateScale {
        RateScale::Words(all.iter().map(ToString::to_string).collect())
    }
}

impl<T: ToString> From<Vec<T>> for RateScale {
    fn from(all: Vec<T>) -> RateScale {
        RateScale::Words(all.iter().map(ToString::to_string).collect())
    }
}

impl RateScale {
    pub fn answers(&self) -> Vec<(String, String)> {
        let pair = |shown: &str, said: &str| (shown.to_string(), said.to_string());
        match self {
            RateScale::Faces => vec![pair("😞", "Very bad"), pair("🙁", "Bad"), pair("😐", "Fine"), pair("🙂", "Good"), pair("😍", "Very good")],
            RateScale::Thumbs => vec![pair("👍", "Yes"), pair("👎", "No")],
            RateScale::Stars => (1..=5).map(|at| ("★".to_string(), format!("{at} of 5"))).collect(),
            RateScale::Numbers(low, high) => (*low..=*high).map(|at| (at.to_string(), at.to_string())).collect(),
            RateScale::Words(all) => all.iter().map(|one| (one.clone(), one.clone())).collect(),
        }
    }
}

pub trait Tie: Sized {
    fn tie(&self) -> Vec<String>;
    fn untie(picks: &[String]) -> Option<Self>;
}

impl Tie for bool {
    fn tie(&self) -> Vec<String> {
        if *self { vec!["yes".into()] } else { Vec::new() }
    }

    fn untie(picks: &[String]) -> Option<bool> {
        Some(!picks.is_empty())
    }
}

impl Tie for usize {
    fn tie(&self) -> Vec<String> {
        vec![self.to_string()]
    }

    fn untie(picks: &[String]) -> Option<usize> {
        picks.first().map_or(Some(0), |at| at.parse().ok())
    }
}

impl Tie for String {
    fn tie(&self) -> Vec<String> {
        if self.is_empty() { Vec::new() } else { vec![self.clone()] }
    }

    fn untie(picks: &[String]) -> Option<String> {
        Some(picks.first().cloned().unwrap_or_default())
    }
}

impl Tie for Vec<String> {
    fn tie(&self) -> Vec<String> {
        self.clone()
    }

    fn untie(picks: &[String]) -> Option<Vec<String>> {
        Some(picks.to_vec())
    }
}

const CUT: char = '\u{1f}';
const DAY: f64 = 86_400_000.0;

#[derive(Clone)]
pub struct Memory {
    pub key: Option<String>,
    version: String,
    days: f64,
    uses: Option<Uses>,
    onchoose: Option<Bell<CookieChoice>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub closed: bool,
    pub picks: Option<Vec<String>>,
}

impl Memory {
    pub fn write(&self, now: f64, picks: &[String]) -> String {
        let cut = CUT.to_string();
        std::iter::once(self.version.clone()).chain([format!("{now:.0}")]).chain(picks.iter().cloned()).collect::<Vec<_>>().join(&cut)
    }

    pub fn read(&self, text: Option<&str>, now: f64) -> Found {
        let Some(text) = text else { return Found::default() };
        let mut bits = text.split(CUT);
        let same = bits.next() == Some(&self.version);
        let at = bits.next().and_then(|at| at.parse::<f64>().ok()).unwrap_or(0.0);
        if !same || now - at > self.days * DAY {
            return Found::default();
        }
        Found { closed: true, picks: self.uses.as_ref().map(|uses| bits.filter(|name| uses.0.iter().any(|one| one.name == *name)).map(Into::into).collect()) }
    }

    pub fn tell(&self, picks: &[String]) {
        if let (Some(tell), Some(uses)) = (&self.onchoose, &self.uses) {
            tell(uses.choice(picks));
        }
    }
}

impl<N> Banner<N> {
    pub fn waits(&self) -> bool {
        self.remember.is_some() || self.cookies.is_some()
    }

    pub fn memory(&self) -> Memory {
        let words = || {
            let lines = self.items.iter().flat_map(|all| &all.0).map(|line| line.text.as_str());
            [&self.kind, &self.label, &self.title, &self.text].into_iter().flatten().map(String::as_str).chain(lines).collect::<Vec<_>>().join(" ")
        };
        let uses = || self.cookies.iter().flat_map(|all| &all.0).map(|one| one.name.as_str()).collect::<Vec<_>>().join(" ");
        let version = self.version.clone().unwrap_or_else(|| short_hash(&if self.cookies.is_some() { uses() } else { words() }));
        Memory {
            key: self.remember.clone().or_else(|| self.cookies.is_some().then(|| "cookies".into())),
            version,
            days: self.days.map(Num::get).filter(|days| *days > 0.0).unwrap_or(if self.cookies.is_some() { 180.0 } else { f64::INFINITY }),
            uses: self.cookies.clone(),
            onchoose: self.onchoose.clone(),
        }
    }

    pub fn span(&self, wall: &dyn Fn(f64) -> String, behind: f64) -> (Option<f64>, Option<f64>) {
        let at = |when: &Option<Since>| when.as_ref().and_then(|when| count::settled(when, wall, behind));
        (at(&self.from), at(&self.until))
    }

    pub fn light(self, open: Option<bool>) -> (live::Kit, Part<N>) {
        let (kit, slots) = live::Kit::new(self, "");
        let seat = Seat { open: open.unwrap_or(true), picks: Vec::new() };
        let part = kit.whole(&seat, &Mood::default(), open.is_some(), slots);
        (kit, part)
    }
}

pub type Attrs = Vec<(&'static str, String)>;
pub type Acts = Vec<(&'static str, Act)>;

pub fn lay<N: From<String>>(piece: Part<N>, make: &mut dyn FnMut(&'static str, Attrs, Acts, Vec<N>, bool) -> N, svg: fn(String) -> N) -> N {
    let mut kids = Vec::new();
    for kid in piece.kids {
        kids.push(match kid {
            Kid::Text(text) => N::from(text),
            Kid::Draw(text) => svg(text),
            Kid::Own(own) => own,
            Kid::Part(inner) => lay(inner, make, svg),
        });
    }
    make(piece.tag, piece.attrs, piece.acts, kids, piece.main)
}

#[macro_export]
macro_rules! banner {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => { $crate::__banner!(@rich $p $a [$b] $o) };
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__weigh_banner!($o $o $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start banner Banner; $($t)*) };
}

#[macro_export]
macro_rules! banners {
    (@view $p:ident [$($a:tt)*] $b:tt $o:tt) => {
        div![class: $p.class(), role: "group", aria-label: $p.name.take().unwrap_or_else(|| "Announcements".into()), id: $p.look.id.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start banners Banners; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_banner {
    ([] $all:tt $p:ident $a:tt) => { $crate::__banner!(@light $p $a $all) };
    ([until $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([from $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([time $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([wait $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([remember $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([cookies $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([code $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([field $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([rate $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([more $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([again $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([(island) $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([(hides) $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([(fold) $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([(offline) $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    ([items $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!(@turns [$($o)*] $all $p $a) };
    ([(marquee) $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!(@runs [$($o)*] $all $p $a) };
    ([$x:tt $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!([$($o)*] $all $p $a) };
    (@turns [] $all:tt $p:ident $a:tt) => { $crate::__banner!(@rich $p $a [] $all) };
    (@turns [(marquee) $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!([$($o)*] $all $p $a) };
    (@turns [$x:tt $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!(@turns [$($o)*] $all $p $a) };
    (@runs [] $all:tt $p:ident $a:tt) => { $crate::__banner!(@light $p $a $all) };
    (@runs [items $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!([$($o)*] $all $p $a) };
    (@runs [$x:tt $($o:tt)*] $all:tt $p:ident $a:tt) => { $crate::__weigh_banner!(@runs [$($o)*] $all $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __banner {
    (@words $p:ident) => {
        if $p.text.is_none() && !$p.kids.is_empty() && $p.kids.iter().all(|__kid| ::core::matches!(__kid, Node::Text(_))) {
            $p.text = ::core::option::Option::Some($p.kids.drain(..).filter_map(|__kid| if let Node::Text(__text) = __kid { ::core::option::Option::Some(__text.to_string()) } else { ::core::option::Option::None }).collect());
        }
    };
    (@open []) => { (::core::option::Option::<bool>::None, ::core::option::Option::<::std::rc::Rc<dyn ::core::ops::Fn(bool)>>::None) };
    (@open [{open $v:expr} $($o:tt)*]) => {{
        let __open = $v;
        let __set: ::std::rc::Rc<dyn ::core::ops::Fn(bool)> = ::std::rc::Rc::new(move |__new: bool| __open.set(__new));
        (::core::option::Option::Some(__open.get()), ::core::option::Option::Some(__set))
    }};
    (@open [$x:tt $($o:tt)*]) => { $crate::__banner!(@open [$($o)*]) };
    (@held []) => {{
        let __own: State<bool> = state(true);
        (::std::rc::Rc::new(move || __own.get()) as ::std::rc::Rc<dyn ::core::ops::Fn() -> bool>, ::std::rc::Rc::new(move |__new: bool| __own.set(__new)) as ::std::rc::Rc<dyn ::core::ops::Fn(bool)>)
    }};
    (@held [{open $v:expr} $($o:tt)*]) => {{
        let __open = $v;
        (::std::rc::Rc::new(move || __open.get()) as ::std::rc::Rc<dyn ::core::ops::Fn() -> bool>, ::std::rc::Rc::new(move |__new: bool| __open.set(__new)) as ::std::rc::Rc<dyn ::core::ops::Fn(bool)>)
    }};
    (@held [$x:tt $($o:tt)*]) => { $crate::__banner!(@held [$($o)*]) };
    (@tied []) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::<::std::string::String>::new());
        $crate::__banner!(@tied [__own])
    }};
    (@tied [$b:expr]) => {{
        let __bound = $b;
        (
            ::std::rc::Rc::new(move || $crate::kit::strip::Tie::tie(&__bound.get())) as ::std::rc::Rc<dyn ::core::ops::Fn() -> ::std::vec::Vec<::std::string::String>>,
            ::std::rc::Rc::new(move |__new: &[::std::string::String]| if let ::core::option::Option::Some(__new) = $crate::kit::strip::Tie::untie(__new) { __bound.set(__new) }) as ::std::rc::Rc<dyn ::core::ops::Fn(&[::std::string::String])>,
        )
    }};
    (@light $p:ident $a:tt $o:tt) => {{
        $crate::__banner!(@words $p);
        let (__shown, __set) = $crate::__banner!(@open $o);
        let (mut __own, _) = $crate::__card!(@own $a);
        let __reload: $crate::kit::sect::Run = ::std::rc::Rc::new(navigate::reload);
        let (__kit, __part) = $p.light(__shown);
        $crate::kit::strip::lay(
            __part,
            &mut |__tag, __attrs, __acts, __kids, __main| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__name, __act) in __acts {
                    if let ::core::option::Option::Some(__run) = __kit.does(&__act, &__set, &__reload) {
                        __attrs.push(::otttter::Attr { name: __name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __run())) });
                    }
                }
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
    (@rich $p:ident $a:tt $b:tt $o:tt) => {{
        $crate::__banner!(@words $p);
        let (__is_open, __set_open) = $crate::__banner!(@held $o);
        let (__picked, __pick) = $crate::__banner!(@tied $b);
        let (__attrs, _) = $crate::__card!(@own $a);
        let __wall = |__at: f64| {
            let __zone = ::core::option::Option::Some("sv-SE");
            ::std::format!("{} {}", format::date(__at, format::Style::Short, __zone), format::time(__at, format::Style::Medium, __zone))
        };
        let (__beat, __seen, __now) = (state(0u32), visible(), $crate::kit::sections::clock(time::now()));
        let (__start, __end) = $p.span(&__wall, if time::now() > 0.0 { 0.0 } else { __now });
        let mut __pulse = $crate::kit::strip::Pulse { now: __now, start: __start, end: __end, live: __beat.get() > 0, hidden: !__seen, ..::core::default::Default::default() };
        let (__wake, __at) = (__pulse.wake(), __beat.get());
        effect_with_cleanup((__at, __seen, __wake.is_some()), move || {
            let __next = __wake.map(|__wait| timer::after(__wait, move || __beat.set(__at.wrapping_add(1))));
            move || if let ::core::option::Option::Some(__next) = __next { __next.stop() }
        });
        let (__over, __ran, __bell) = (__pulse.over(), keep(false), $p.ondone.take());
        effect(__over, move || match (__over, __bell) {
            (true, ::core::option::Option::Some(__bell)) if __ran.get() => __bell(),
            _ => __ran.set(!__over),
        });
        let (__waits, __memory) = ($p.waits(), $p.memory());
        let __waiting = state(__waits);
        {
            let (__memory, __set_open, __pick) = (__memory.clone(), ::std::rc::Rc::clone(&__set_open), ::std::rc::Rc::clone(&__pick));
            effect((), move || if let (true, ::core::option::Option::Some(__key)) = (__waits, &__memory.key) {
                let __found = __memory.read(storage::local::get(__key).as_deref(), $crate::kit::sections::clock(time::now()));
                if __found.closed {
                    __set_open(false);
                }
                if let ::core::option::Option::Some(__picks) = __found.picks {
                    __pick(&__picks);
                    __memory.tell(&__picks);
                }
                __waiting.set(false);
            });
        }
        __pulse.waiting = __waiting.get();
        __pulse.save = __memory.key.map(|__key| ::std::rc::Rc::new(move |__text: ::std::string::String| storage::local::set(&__key, &__text)) as $crate::kit::entry::Tell);
        let __note = state(::std::string::String::new());
        __pulse.note = __note.get();
        __pulse.copy = ::core::option::Option::Some(::std::rc::Rc::new(move |__text: ::std::string::String| clipboard::write_then(&__text, move |__done| {
            __note.set(if __done.is_ok() { "copied" } else { "refused" }.into());
            timer::after(2400, move || __note.set(::std::string::String::new()));
        })));
        __pulse.clock = ::core::option::Option::Some(::std::rc::Rc::new(time::now));
        __pulse.reload = ::core::option::Option::Some(::std::rc::Rc::new(navigate::reload));
        let (__away, __hides) = (state(false), $p.look.has("hides"));
        effect_with_cleanup((), move || {
            let __last = ::std::cell::Cell::new(0.0f64);
            let __watch = __hides.then(|| window::watch_scroll(move |__point| {
                let __by = __point.y - __last.get();
                if __by.abs() > 6.0 || __point.y <= 0.0 {
                    __last.set(__point.y);
                    let __hide = __by > 0.0 && __point.y > 72.0;
                    if __hide != __away.get() {
                        __away.set(__hide);
                    }
                }
            }));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        __pulse.away = __away.get();
        let (__net, __lost, __back, __minds) = (online(), keep(false), state(false), $p.look.has("offline"));
        effect(__net, move || if __minds {
            if !__net {
                __lost.set(true);
            } else if __lost.get() {
                __lost.set(false);
                __back.set(true);
                timer::after(3600, move || __back.set(false));
            }
        });
        if __minds {
            __pulse.net = if !__net { $crate::kit::strip::Net::Lost } else if __back.get() { $crate::kit::strip::Net::Back } else { $crate::kit::strip::Net::Fine };
        }
        $p.pulse = ::core::option::Option::Some(__pulse);
        let (__was_open, __was_picked) = (::std::rc::Rc::clone(&__is_open), ::std::rc::Rc::clone(&__picked));
        $crate::__tick_run!(@with $crate::kit::strip::live::Kit, $crate::kit::Banner<Node>, $p,
            move || $crate::kit::strip::Seat { open: __is_open(), picks: __picked() },
            move |__new: $crate::kit::strip::Seat| {
                if __new.picks != __was_picked() {
                    __pick(&__new.picks);
                }
                if __new.open != __was_open() {
                    __set_open(__new.open);
                }
            }, __attrs)
    }};
}
