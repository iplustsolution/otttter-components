use std::rc::Rc;

use super::dot_css::sheet;
use super::{part, Kid, Part};
use crate::kit::display::calm;
use crate::kit::entry::Tell;
use crate::kit::presence::{presence, Presence};
use crate::kit::{cx, Pairs, Tone};
use crate::{Color, Num, Nums, Strs, Variant, Visual};

mod gauge;
mod mark;
mod pick;
mod view;

pub use pick::{minutes, Deed, Kit, Mood};

props! {
    Dot [
        "pulse", "ping", "corner", "ring", "top_left", "top_right", "bottom_left", "bottom_right", "breathe", "ripple", "heartbeat", "blink", "orbit", "radar", "spin", "typing",
        "wave", "bars", "scan", "shape", "say", "zero", "roll", "percent", "charging", "wifi", "traffic", "lower", "legend", "pill", "card", "banner", "bar", "island", "open",
        "reverse", "button", "online", "clock", "timer", "message", "timed", "disabled", "haptic", "sound", "neon", "aurora", "clay", "crystal", "terminal",
    ] {
        label: String,
        count: Num,
        max: Num,
        dot_class: String,
        label_class: String,
        status: String,
        text: String,
        texts: Pairs,
        since: Since,
        now: Num,
        on: N,
        tip: String,
        href: String,
        icon: Visual,
        signal: Num,
        battery: Num,
        level: Num,
        trend: Num,
        latency: Num,
        limits: Nums,
        suffix: String,
        build: String,
        sync: String,
        steps: Services,
        uptime: Uptime,
        average: Num,
        events: Pairs,
        today: String,
        lang: String,
        services: Services,
        title: String,
        updated: String,
        options: Strs,
        message: String,
        messages: Strs,
        times: Strs,
        placeholder: String,
        name: String,
        remember: String,
        change: Tell,
        saved: Saver,
        text_class: String,
        panel_class: String,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Since {
    Text(String),
    At(f64),
}

impl From<&str> for Since {
    fn from(text: &str) -> Since {
        Since::Text(text.into())
    }
}

impl From<String> for Since {
    fn from(text: String) -> Since {
        Since::Text(text)
    }
}

macro_rules! moments {
    ($($ty:ty),*) => {$(
        impl From<$ty> for Since {
            fn from(at: $ty) -> Since {
                let at = at as f64;
                Since::At(if at.abs() < 1e11 { at * 1000.0 } else { at })
            }
        }
    )*};
}
moments!(f64, i64, u64, i32, u32);

#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub up: Option<f64>,
    pub key: &'static str,
    pub note: Option<String>,
}

macro_rules! days {
    ($($ty:ty),*) => {$(
        impl From<$ty> for Day {
            fn from(value: $ty) -> Day {
                let value = value as f64;
                let key = match value {
                    value if value.is_nan() || value < 0.0 => "unknown",
                    value if value >= 99.9 => "ok",
                    value if value >= 95.0 => "slow",
                    _ => "down",
                };
                Day { up: (key != "unknown").then(|| value.min(100.0)), key, note: None }
            }
        }
    )*};
}
days!(f64, f32, i32, u32, i64, u64, u8);

impl From<&str> for Day {
    fn from(text: &str) -> Day {
        Day { up: None, key: health(text), note: None }
    }
}

impl From<String> for Day {
    fn from(text: String) -> Day {
        Day::from(text.as_str())
    }
}

impl<T: Into<Day>, S: ToString> From<(T, S)> for Day {
    fn from((day, note): (T, S)) -> Day {
        let note = note.to_string();
        Day { note: (!note.is_empty()).then_some(note), ..day.into() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uptime(pub Vec<Day>);

impl<T: Into<Day>, const N: usize> From<[T; N]> for Uptime {
    fn from(days: [T; N]) -> Uptime {
        Uptime(days.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Day>> From<Vec<T>> for Uptime {
    fn from(days: Vec<T>) -> Uptime {
        Uptime(days.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Day> + Clone> From<&Vec<T>> for Uptime {
    fn from(days: &Vec<T>) -> Uptime {
        Uptime(days.iter().cloned().map(Into::into).collect())
    }
}

impl<T: Into<Day> + Clone> From<&[T]> for Uptime {
    fn from(days: &[T]) -> Uptime {
        Uptime(days.iter().cloned().map(Into::into).collect())
    }
}

impl Uptime {
    pub fn average(&self) -> Option<f64> {
        let known: Vec<f64> = self.0.iter().filter_map(|day| day.up).collect();
        (!known.is_empty() && self.0.iter().all(|day| day.up.is_some() || day.key == "unknown")).then(|| known.iter().sum::<f64>() / known.len() as f64)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Service {
    pub name: String,
    pub status: String,
    pub text: Option<String>,
    pub href: Option<String>,
    pub group: Option<String>,
    pub latency: Option<f64>,
    pub uptime: Uptime,
    pub average: Option<f64>,
    pub events: Pairs,
}

pub fn service(name: impl Into<String>) -> Service {
    Service { name: name.into(), status: "ok".into(), ..Service::default() }
}

impl Service {
    pub fn status(mut self, status: impl Into<String>) -> Service {
        self.status = status.into();
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Service {
        self.text = Some(text.into());
        self
    }

    pub fn href(mut self, href: impl Into<String>) -> Service {
        self.href = Some(href.into());
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Service {
        self.group = Some(group.into());
        self
    }

    pub fn latency(mut self, latency: impl Into<Num>) -> Service {
        self.latency = Some(latency.into().get());
        self
    }

    pub fn uptime(mut self, uptime: impl Into<Uptime>) -> Service {
        self.uptime = uptime.into();
        self
    }

    pub fn average(mut self, average: impl Into<Num>) -> Service {
        self.average = Some(average.into().get());
        self
    }

    pub fn events(mut self, events: impl Into<Pairs>) -> Service {
        self.events = events.into();
        self
    }
}

impl From<&str> for Service {
    fn from(status: &str) -> Service {
        service("").status(status)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for Service {
    fn from((name, status): (A, B)) -> Service {
        service(name.to_string()).status(status.to_string())
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for Service {
    fn from((name, status, text): (A, B, C)) -> Service {
        service(name.to_string()).status(status.to_string()).text(text.to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Services(pub Vec<Service>);

impl<T: Into<Service>, const N: usize> From<[T; N]> for Services {
    fn from(all: [T; N]) -> Services {
        Services(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Service>> From<Vec<T>> for Services {
    fn from(all: Vec<T>) -> Services {
        Services(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Service> + Clone> From<&Vec<T>> for Services {
    fn from(all: &Vec<T>) -> Services {
        Services(all.iter().cloned().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mine {
    pub status: String,
    pub message: String,
    pub minutes: u32,
    pub until: f64,
}

pub type Saver = Rc<dyn Fn(&Mine)>;

pub fn saver(tell: impl Fn(&Mine) + 'static) -> Saver {
    Rc::new(tell)
}

#[derive(Clone, Debug, PartialEq)]
enum Glyph {
    Shape(&'static str),
    Spin,
    Icon(String, bool),
}

#[derive(Clone, Debug, PartialEq)]
struct Now {
    key: &'static str,
    say: String,
    color: Color,
    glyph: Glyph,
}

fn health(text: &str) -> &'static str {
    match presence(text).map(|one| one.key) {
        Some("ok" | "online") => "ok",
        Some("slow" | "away") => "slow",
        Some("down" | "busy" | "dnd") => "down",
        Some("repair") => "repair",
        _ => "unknown",
    }
}

fn rank(key: &str) -> u8 {
    match health(key) {
        "down" => 4,
        "slow" => 3,
        "repair" => 2,
        "unknown" => 1,
        _ => 0,
    }
}

fn known(key: &str) -> Presence {
    presence(key).unwrap_or(crate::kit::presence::PRESENCES[4])
}

#[derive(Clone, Copy)]
struct Say<'a>(&'a Option<Pairs>);

impl Say<'_> {
    fn own(self, key: &str) -> Option<String> {
        self.0.as_ref()?.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, text)| text.clone())
    }

    fn word(self, key: &str, usual: &str) -> String {
        self.own(key).unwrap_or_else(|| usual.into())
    }

    fn fill(self, key: &str, usual: &str, value: impl ToString) -> String {
        self.word(key, usual).replace("{}", &value.to_string())
    }

    fn state(self, text: &str) -> Now {
        let one = presence(text);
        let shown = one.unwrap_or(known("offline"));
        let say = self.own(text).or_else(|| self.own(shown.key).filter(|_| one.is_some())).unwrap_or_else(|| match one {
            Some(one) => one.say.into(),
            None => text.trim().into(),
        });
        Now { key: shown.key, say, color: shown.color, glyph: Glyph::Shape(shown.path) }
    }

    fn stage(self, text: &str) -> Now {
        let low = text.trim().to_ascii_lowercase();
        let (key, usual, color, glyph) = match low.as_str() {
            "passing" | "passed" | "success" | "succeeded" | "done" | "deployed" | "ready" | "ok" => ("passing", "Passing", Color::Emerald, Glyph::Shape(known("ok").path)),
            "failing" | "failed" | "error" | "broken" | "down" => ("failing", "Failing", Color::Red, Glyph::Shape(known("down").path)),
            "running" | "building" | "in progress" | "deploying" | "live" => ("running", "Running", Color::Amber, Glyph::Spin),
            "queued" | "waiting" | "pending" | "blocked" => ("waiting", "Waiting", Color::Stone, Glyph::Shape(known("unknown").path)),
            "canceled" | "cancelled" | "stopped" => ("canceled", "Canceled", Color::Stone, Glyph::Shape(known("dnd").path)),
            "skipped" => ("skipped", "Skipped", Color::Stone, Glyph::Shape(known("dnd").path)),
            _ => return self.state(text),
        };
        let say = self.own(&low).or_else(|| self.own(key)).unwrap_or_else(|| {
            let mut letters = low.chars();
            let head = letters.next().map(|letter| letter.to_ascii_uppercase());
            head.map_or(usual.into(), |head| format!("{head}{}", letters.as_str()))
        });
        Now { key, say, color, glyph }
    }

    fn sync(self, text: &str) -> Now {
        let low = text.trim().to_ascii_lowercase();
        let icon = |icon: crate::icons::Icon, spin| Glyph::Icon(icon.stroke_width(2.5).to_string(), spin);
        let (key, usual, color, glyph) = match low.as_str() {
            "syncing" | "saving" | "running" | "live" => ("syncing", "Syncing", Color::Sky, icon(crate::icons::refresh_cw(), true)),
            "synced" | "saved" | "done" | "ok" => ("synced", "Synced", Color::Emerald, icon(crate::icons::cloud_check(), false)),
            "waiting" | "pending" => ("waiting", "Waiting to sync", Color::Amber, icon(crate::icons::cloud_upload(), false)),
            "paused" => ("paused", "Sync paused", Color::Stone, icon(crate::icons::circle_pause(), false)),
            "offline" => ("offline", "Offline", Color::Stone, icon(crate::icons::cloud_off(), false)),
            _ => ("failed", "Sync failed", Color::Red, icon(crate::icons::cloud_off(), false)),
        };
        let usual = match low.as_str() {
            "saving" => "Saving",
            "saved" => "Saved",
            _ => usual,
        };
        Now { key, say: self.own(&low).or_else(|| self.own(key)).unwrap_or_else(|| usual.into()), color, glyph }
    }

    fn span(self, ms: f64) -> String {
        let seconds = (ms / 1000.0).max(0.0).floor();
        let (key, usual, value) = match seconds {
            s if s < 60.0 => ("s", "{} s", s),
            s if s < 3600.0 => ("min", "{} min", (s / 60.0).floor()),
            s if s < 86_400.0 => ("h", "{} h", (s / 3600.0).floor()),
            s => ("d", "{} d", (s / 86_400.0).floor()),
        };
        self.fill(key, usual, value)
    }

    fn stretch(self, minutes: u32) -> String {
        let whole = |minutes: u32| self.span(f64::from(minutes) * 60_000.0);
        match (minutes, minutes % 60) {
            (0..=59 | 1440.., _) | (_, 0) => whole(minutes),
            (_, rest) => format!("{} {}", whole(minutes - rest), whole(rest)),
        }
    }

    fn headline(self, services: &[Service]) -> (Now, String) {
        let worst = services.iter().map(|one| one.status.as_str()).max_by_key(|status| rank(status)).unwrap_or("ok");
        let key = health(worst);
        let hit = services.iter().filter(|one| health(&one.status) == key).count();
        let (name, usual) = match key {
            "ok" => ("all ok", "All systems normal"),
            "slow" => ("some slow", "Some systems are slow"),
            "repair" => ("in repair", "Maintenance in progress"),
            "down" if hit == services.len() => ("all down", "Major outage"),
            "down" => ("some down", "Some systems are down"),
            _ => ("no data", "Some systems do not report"),
        };
        (self.state(key), self.word(name, usual))
    }
}

fn clocked(ms: f64) -> String {
    let all = (ms / 1000.0).max(0.0) as u64;
    let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn drawn<N>(path: &str, class: impl Into<String>) -> Part<N> {
    part("svg", class).set("viewBox", "0 0 12 12").set("aria-hidden", "true").add(part("path", "").set("fill-rule", "evenodd").set("d", path))
}

fn quiet<N>(text: impl Into<String>) -> Part<N> {
    part("span", "sr-only").say(text)
}

const KEEP: &str = "[unicode-bidi:plaintext]";
const LIT: &str = "lit";
const LIGHT: Tone = Tone { text: "text-current", fill: "bg-current", svg_fill: "fill-current", stroke: "stroke-current", ..crate::palette::INK };
const SHAPES: [&str; 5] = ["size-2", "size-2.5", "size-3", "size-3.5", "size-4"];

fn glyph<N>(now: &Now, tone: &Tone, size: &str) -> Part<N> {
    let class = |more: &str| cx(&["inline-flex shrink-0", size, more]);
    match &now.glyph {
        Glyph::Shape(path) => part("span", class("")).add(drawn(path, cx(&["size-full transition-colors duration-300", tone.svg_fill]))),
        Glyph::Spin => part("span", class(cx(&["animate-spin motion-reduce:animate-none", tone.text]).as_str())).add(Kid::Draw(ARC.into())),
        Glyph::Icon(svg, spin) => part("span", class(cx(&["[&_svg]:size-full", tone.text, if *spin { "animate-spin [animation-duration:1.4s] motion-reduce:animate-none" } else { "" }]).as_str())).add(Kid::Draw(svg.clone())),
    }
}

const ARC: &str = r#"<svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true" class="size-full"><circle cx="6" cy="6" r="5" opacity=".22"/><path d="M6 1a5 5 0 0 1 5 5" stroke-linecap="round"/></svg>"#;

impl<N> Dot<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn words(&self) -> Say<'_> {
        Say(&self.texts)
    }

    pub fn asks_time(&self) -> bool {
        self.now.is_none() && matches!(self.since, Some(Since::At(_)))
    }

    pub fn wire(&mut self, online: bool) {
        self.status = Some(if online { "online" } else { "offline" }.into());
        if self.label.is_none() {
            self.look.words.push("say");
        }
    }

    pub fn age(&self) -> f64 {
        match (&self.since, self.now) {
            (Some(Since::At(at)), Some(now)) => (now.get() - at).max(0.0),
            _ => 0.0,
        }
    }

    fn state(&self) -> Option<Now> {
        let words = self.words();
        if let Some(services) = &self.services {
            return Some(words.headline(&services.0).0);
        }
        let build = self.build.as_ref().map(|text| words.stage(text));
        let sync = self.sync.as_ref().map(|text| words.sync(text));
        build.or(sync).or_else(|| self.status.as_ref().map(|text| words.state(text)))
    }

    fn passed(&self) -> Option<String> {
        let words = self.words();
        match self.since.as_ref()? {
            Since::Text(text) => (!text.is_empty()).then(|| text.clone()),
            Since::At(_) if self.has("timer") => Some(clocked(self.age())),
            Since::At(_) => {
                let away = self.status.as_deref().is_some_and(|text| words.state(text).key == "offline");
                let span = words.span(self.age());
                Some(if away { words.fill("ago", "{} ago", span) } else { words.fill("for", "for {}", span) })
            }
        }
    }

    fn color(&self) -> Color {
        let usual = || match (self.gauge_color(), self.state()) {
            (Some(color), _) => color,
            (_, Some(now)) => now.color,
            _ if self.count.is_some() => Color::Danger,
            _ => Color::Success,
        };
        self.look.color.unwrap_or_else(usual)
    }

    fn tone(&self) -> &'static Tone {
        if self.has(LIT) {
            &LIGHT
        } else {
            self.color().tone()
        }
    }

    fn sheets(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = ["breathe", "heartbeat", "blink", "ripple", "orbit", "radar", "scan", "typing", "charging", "island"].into_iter().filter(|word| self.has(word)).collect();
        if self.has("wave") || self.has("bars") {
            names.push("wave");
        }
        if self.uptime.is_some() || self.services.as_ref().is_some_and(|all| self.paged() && all.0.iter().any(|one| !one.uptime.0.is_empty())) {
            names.push("track");
        }
        if self.services.is_some() && self.paged() {
            names.push("page");
        }
        if self.on.is_some() {
            if self.cut().is_some() {
                names.push("cut");
            }
        } else if let Some(coat) = self.coat() {
            names.extend(["coat", coat]);
        }
        names
    }

    fn coat(&self) -> Option<&'static str> {
        let big = self.paged() || self.uptime.is_none() && ["pill", "card", "banner", "island"].iter().any(|word| self.has(word));
        ["neon", "aurora", "clay", "crystal", "terminal"].into_iter().find(|word| big && self.has(word))
    }

    fn paged(&self) -> bool {
        self.services.is_some() && !["pill", "card", "banner", "island"].iter().any(|word| self.has(word))
    }

    pub fn draw(&mut self) -> Part<N> {
        let css = sheet(&self.sheets());
        let child = self.on.take();
        let made = match child {
            Some(child) => self.placed(child),
            None if self.paged() => self.page(),
            None if self.uptime.is_some() => self.history(),
            None if self.has("island") => self.island(),
            None if self.has("bar") => self.edge(true),
            None if self.has("pill") || self.has("card") || self.has("banner") => self.surface(),
            None => self.row(),
        };
        match css {
            Some(css) => made.add(part("style", "").add(Kid::Text(css))),
            None => made,
        }
    }
}

fn paint(variant: Option<Variant>, tone: &Tone) -> String {
    match variant {
        None | Some(Variant::Solid | Variant::Link) => tone.fill.into(),
        Some(Variant::Soft) => cx(&[tone.fill, tone.text, "shadow-[0_0_0_0.22rem_color-mix(in_oklab,currentColor_24%,transparent)]"]),
        Some(Variant::Outline) => cx(&["border-2", tone.line]),
        Some(Variant::Dashed) => cx(&["border-2 border-dotted", tone.line]),
        Some(Variant::Ghost) => cx(&[tone.fill, "opacity-50"]),
        Some(Variant::Gradient) => cx(&[tone.fill, "bg-[radial-gradient(circle_at_30%_25%,rgb(255_255_255/0.75),transparent_62%)]"]),
        Some(Variant::Glow) => cx(&[tone.fill, tone.text, "shadow-[0_0_0.6rem_0.08rem_currentColor]"]),
        Some(Variant::Glass) => cx(&[&calm(tone.glass), "shadow-[inset_0_1px_1px_rgb(255_255_255/0.6)]"]),
        Some(Variant::Raised) => cx(&[tone.fill, "shadow-[inset_0_-2px_2px_rgb(0_0_0/0.22),inset_0_1px_1px_rgb(255_255_255/0.6),0_1px_2px_rgb(0_0_0/0.25)]"]),
        Some(Variant::Shadow) => cx(&[tone.fill, "shadow-[0_2px_5px_rgb(0_0_0/0.35)]"]),
    }
}

type Make<'a, N> = &'a dyn Fn(&'static str, Vec<(&'static str, String)>, Vec<N>) -> N;

pub fn grow<N>(part: Part<N>, make: Make<'_, N>, text: &dyn Fn(String) -> N, draw: &dyn Fn(String) -> N, key: &dyn Fn(String, N) -> N) -> N {
    let kids = part
        .kids
        .into_iter()
        .map(|kid| match kid {
            Kid::Text(words) => text(words),
            Kid::Draw(svg) => draw(svg),
            Kid::Own(own) => own,
            Kid::Part(inner) => grow(inner, make, text, draw, key),
        })
        .collect();
    let made = make(part.tag, part.attrs, kids);
    match part.key {
        Some(name) => key(name, made),
        None => made,
    }
}

#[macro_export]
macro_rules! dot {
    (@view $p:ident $a:tt [] []) => { $crate::__dot_light!($p $a) };
    (@view $p:ident $a:tt [] [$($o:tt)+]) => {{
        if $p.look.has("online") {
            let __here = online();
            $p.wire(__here);
        }
        if $p.now.is_none() && ($p.look.has("clock") || $p.look.has("timer")) {
            let __now: State<f64> = state(time::now());
            $p.now = ::core::option::Option::Some(::core::convert::Into::into(__now.get()));
            every(if $p.look.has("timer") || $p.age() < 60_000.0 { 1_000 } else { 15_000 }, move || __now.set(time::now()));
        }
        $crate::__dot_light!($p $a)
    }};
    (@view $p:ident $a:tt [$b:expr] $o:tt) => { $crate::__dot_pick!($p [$b] $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start dot Dot; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start dot Dot; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __dot_light {
    ($p:ident []) => {{
        if $p.asks_time() {
            $p.now = ::core::option::Option::Some(::core::convert::Into::into(time::now()));
        }
        $crate::kit::dot::grow(
            $p.draw(),
            &|__tag, __attrs, __kids| Node::element(__tag, __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect::<::std::vec::Vec<_>>(), __kids),
            &|__text| Node::from(__text),
            &|__svg| markup(__svg),
            &|__key, __made| ::otttter::keyed(__key, __made),
        )
    }};
    ($p:ident [$($a:tt)+]) => { $crate::__join!($crate::__dot_light!($p []); $($a)+) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __dot_pick {
    ($p:ident [$b:expr] $a:tt) => {{
        let __status: State<::std::string::String> = $b;
        let (__back, __saved, __told) = ($p.first(), $p.saved.clone(), $p.change.clone());
        let __rest: State<$crate::kit::dot::Mine> = state($crate::kit::dot::Mine { message: $p.message.take().unwrap_or_default(), ..::core::default::Default::default() });
        let __left: State<u32> = state(0u32);
        every(1_000, move || {
            let __mine = __rest.get();
            let __wait = __mine.until - time::now();
            if __mine.until > 0.0 && __wait <= 0.0 {
                let __mine = $crate::kit::dot::Mine { status: __back.clone(), ..::core::default::Default::default() };
                __status.set(__back.clone());
                __rest.set(__mine.clone());
                if let ::core::option::Option::Some(__told) = &__told {
                    __told(__back.clone());
                }
                if let ::core::option::Option::Some(__saved) = &__saved {
                    __saved(&__mine);
                }
            }
            let __now = if __mine.until > 0.0 { (__wait / 60_000.0).ceil().max(0.0) as u32 } else { 0 };
            if __left.get() != __now {
                __left.set(__now);
            }
        });
        $p.now = ::core::option::Option::Some(::core::convert::Into::into(__left.get()));
        $crate::__tick_run!($crate::kit::dot::Kit, $crate::kit::Dot<Node>, $p,
            move || $crate::kit::dot::Mine { status: __status.get(), ..__rest.get() },
            move |mut __new: $crate::kit::dot::Mine| {
                if __new.minutes > 0 && __new.until <= 0.0 {
                    __new.until = time::now() + f64::from(__new.minutes) * 60_000.0;
                    __left.set(__new.minutes);
                }
                if __status.get() != __new.status {
                    __status.set(__new.status.clone());
                }
                __rest.set(__new);
            }, $a)
    }};
}
