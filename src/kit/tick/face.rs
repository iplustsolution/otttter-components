use super::drop::{size_text, Weight};
use super::face_css::css;
use super::{part, Act, Kid, Part};
use crate::kit::display::calm;
use crate::kit::entry::Tell;
use crate::kit::presence::{presence, Presence};
use crate::kit::{cx, number, Tone, BORDER, FOCUS_RING, MUTED};
use crate::{Color, Look, Num, Radius, Size, Variant, Visual};
use shape::{cut, find, measure, place, spot, track, width, Corner, Role, Shape, CUTS, MIDDLE, SOLO};

pub mod art;
pub mod shape;

pub const AVATAR_SIZES: [&str; 5] = ["size-6 text-[0.625rem] [&_svg]:size-3.5", "size-8 text-xs [&_svg]:size-4", "size-10 text-sm [&_svg]:size-5", "size-12 text-base [&_svg]:size-6", "size-16 text-xl [&_svg]:size-8"];
const STEPS: [(f64, &str, &str); 21] = [
    (16.0, "size-4 text-[0.4375rem] [&_svg]:size-2.5", "[--u:16px]"),
    (20.0, "size-5 text-[0.5rem] [&_svg]:size-3", "[--u:20px]"),
    (24.0, "size-6 text-[0.625rem] [&_svg]:size-3.5", "[--u:24px]"),
    (28.0, "size-7 text-[0.6875rem] [&_svg]:size-4", "[--u:28px]"),
    (32.0, "size-8 text-xs [&_svg]:size-4", "[--u:32px]"),
    (36.0, "size-9 text-[0.8125rem] [&_svg]:size-4.5", "[--u:36px]"),
    (40.0, "size-10 text-sm [&_svg]:size-5", "[--u:40px]"),
    (44.0, "size-11 text-[0.9375rem] [&_svg]:size-5.5", "[--u:44px]"),
    (48.0, "size-12 text-base [&_svg]:size-6", "[--u:48px]"),
    (56.0, "size-14 text-lg [&_svg]:size-7", "[--u:56px]"),
    (64.0, "size-16 text-xl [&_svg]:size-8", "[--u:64px]"),
    (72.0, "size-18 text-2xl [&_svg]:size-9", "[--u:72px]"),
    (80.0, "size-20 text-[1.75rem] [&_svg]:size-10", "[--u:80px]"),
    (96.0, "size-24 text-[2rem] [&_svg]:size-12", "[--u:96px]"),
    (112.0, "size-28 text-4xl [&_svg]:size-14", "[--u:112px]"),
    (128.0, "size-32 text-[2.75rem] [&_svg]:size-16", "[--u:128px]"),
    (144.0, "size-36 text-5xl [&_svg]:size-18", "[--u:144px]"),
    (160.0, "size-40 text-[3.5rem] [&_svg]:size-20", "[--u:160px]"),
    (192.0, "size-48 text-6xl [&_svg]:size-24", "[--u:192px]"),
    (224.0, "size-56 text-7xl [&_svg]:size-28", "[--u:224px]"),
    (256.0, "size-64 text-[5.5rem] [&_svg]:size-32", "[--u:256px]"),
];
const RADII: [(&str, f64, &str); 7] = [
    ("rounded-none", 0.0, "[--r:0px]"),
    ("rounded-md", 6.0, "[--r:6px]"),
    ("rounded-lg", 8.0, "[--r:8px]"),
    ("rounded-xl", 12.0, "[--r:12px]"),
    ("rounded-2xl", 16.0, "[--r:16px]"),
    ("rounded-3xl", 24.0, "[--r:24px]"),
    ("rounded-full", 999.0, "[--r:999px]"),
];
const POSITIONS: [(&str, &str); 9] = [
    ("top", "object-top"),
    ("bottom", "object-bottom"),
    ("left", "object-left"),
    ("right", "object-right"),
    ("center", "object-center"),
    ("top left", "object-left-top"),
    ("top right", "object-right-top"),
    ("bottom left", "object-left-bottom"),
    ("bottom right", "object-right-bottom"),
];
const STORY: [&str; 4] = ["#f59e0b", "#f43f5e", "#d946ef", "#8b5cf6"];
const RIM: &str = "p-[calc(var(--e)*.55)] [mask:linear-gradient(#000_0_0)_content-box_exclude,linear-gradient(#000_0_0)]";
const POP: &str = "transition-[scale,opacity] duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] starting:scale-0 starting:opacity-0 motion-reduce:transition-none";
const FILL: &str = "absolute inset-0 h-auto max-h-full min-h-full w-full";
const FADE: &str = "transition-opacity duration-500 motion-reduce:transition-none starting:opacity-0";
const PERSON: &str = "<svg viewBox=\"0 0 100 100\" class=\"absolute inset-0 size-full!\" fill=\"currentColor\" aria-hidden=\"true\"><circle cx=\"50\" cy=\"41\" r=\"17.500\"/><path d=\"M50 64c21 0 35 13 37 40H13c2-27 16-40 37-40z\"/></svg>";
const SEAL: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path fill=\"currentColor\" d=\"M12 .8c1.300 0 2.200 1.500 3.400 2 1.200.500 2.900 0 3.800.900.900.900.400 2.600.900 3.800.500 1.200 2.100 2.100 2.100 3.400v2.200c0 1.300-1.600 2.200-2.100 3.400-.500 1.200 0 2.900-.900 3.800-.900.900-2.600.400-3.800.900-1.200.500-2.100 2-3.400 2s-2.200-1.500-3.400-2c-1.200-.500-2.900 0-3.800-.900-.900-.900-.400-2.600-.900-3.800-.500-1.200-2.100-2.100-2.100-3.400v-2.200c0-1.300 1.600-2.200 2.100-3.400.500-1.200 0-2.900.900-3.800.900-.900 2.600-.400 3.800-.900 1.200-.500 2.100-2 3.400-2z\"/><path fill=\"none\" stroke=\"#fff\" stroke-width=\"2.600\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"M7.600 12.300l3 3 5.900-6.300\"/></svg>";
const MIC: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.600\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M15 10V6a3 3 0 0 0-5.700-1.300M9 9v3a3 3 0 0 0 4.800 2.400M18.500 13.500c.300-.600.500-1.300.500-2M5 11.500a7 7 0 0 0 11.500 5.300M12 19v2.500M3.500 3.500l17 17\"/></svg>";
const LOCK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.200\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M7.500 11V7.500a4.500 4.500 0 0 1 9 0V11\"/><rect x=\"4.500\" y=\"11\" width=\"15\" height=\"10\" rx=\"3\" fill=\"currentColor\"/></svg>";
const CAMERA: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M8.500 6l1-1.700c.300-.500.800-.800 1.400-.800h2.200c.600 0 1.100.300 1.400.800l1 1.700H18a3 3 0 0 1 3 3v8.500a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3z\"/><circle cx=\"12\" cy=\"13\" r=\"3.600\"/></svg>";
const UPLOAD: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.200\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M12 15V4M7.500 8.500L12 4l4.500 4.500M4 15v2.500A2.500 2.500 0 0 0 6.500 20h11a2.500 2.500 0 0 0 2.500-2.500V15\"/></svg>";
const CLOSE: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"3\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M6 6l12 12M18 6L6 18\"/></svg>";
const CLOCK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"8.500\"/><path d=\"M12 7.500V12l3 2\"/></svg>";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen(pub usize);

impl From<bool> for Seen {
    fn from(all: bool) -> Seen {
        Seen(if all { usize::MAX } else { 0 })
    }
}

macro_rules! seen {
    ($($ty:ty)*) => {$(
        impl From<$ty> for Seen {
            fn from(count: $ty) -> Seen {
                Seen(count.max(0) as usize)
            }
        }
    )*};
}
seen!(i32 i64 u32 u64 usize);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seal(pub Option<&'static str>);

impl From<bool> for Seal {
    fn from(on: bool) -> Seal {
        Seal(on.then_some("text-sky-500"))
    }
}

impl From<&str> for Seal {
    fn from(name: &str) -> Seal {
        Seal(match name.trim() {
            "" | "no" | "false" => None,
            "gold" | "business" => Some("text-amber-500"),
            "gray" | "grey" | "government" => Some("text-slate-500"),
            "green" => Some("text-emerald-600"),
            "violet" | "purple" => Some("text-violet-500"),
            "ink" | "black" => Some("text-stone-900 dark:text-stone-500"),
            _ => Some("text-sky-500"),
        })
    }
}

impl From<String> for Seal {
    fn from(name: String) -> Seal {
        Seal::from(name.as_str())
    }
}

pub trait Scale {
    fn scale(self, look: &mut Look) -> Option<f64>;
}

impl Scale for &str {
    fn scale(self, look: &mut Look) -> Option<f64> {
        let name = self.trim();
        if let Ok(px) = name.trim_end_matches("px").parse::<f64>() {
            return px.scale(look);
        }
        match name {
            "" | "auto" => {}
            "xxl" | "2xl" => return Some(96.0),
            _ => {
                look.size = Size::from(name);
                look.sized = true;
            }
        }
        None
    }
}

impl Scale for String {
    fn scale(self, look: &mut Look) -> Option<f64> {
        self.as_str().scale(look)
    }
}

impl Scale for &String {
    fn scale(self, look: &mut Look) -> Option<f64> {
        self.as_str().scale(look)
    }
}

impl Scale for Size {
    fn scale(self, look: &mut Look) -> Option<f64> {
        look.size = self;
        look.sized = true;
        None
    }
}

impl<T: Scale> Scale for Option<T> {
    fn scale(self, look: &mut Look) -> Option<f64> {
        self.and_then(|size| size.scale(look))
    }
}

macro_rules! scales {
    ($($ty:ty)*) => {$(
        impl Scale for $ty {
            fn scale(self, _: &mut Look) -> Option<f64> {
                let px = self as f64;
                (px > 0.0).then_some(px)
            }
        }
    )*};
}
scales!(i32 i64 u32 u64 usize f32 f64);

props! {
    Avatar [
        "ring", "bordered", "squircle", "hex", "octagon", "diamond", "flower", "clover", "shield", "heart", "blob", "arch", "leaf",
        "story", "seen", "live", "speaking", "muted", "typing", "beam", "verified", "loading", "disabled", "offline", "anonymous", "locked", "invited", "bot",
        "caption", "below", "card", "above", "tip", "zoom", "tilt", "shine", "lift", "contain", "logo", "eager", "plain_dot", "edit", "xxl",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal",
    ] {
        name: String,
        src: String,
        icon: Visual,
        status: String,
        href: String,
        face_class: String,
        status_class: String,
        alt: String,
        srcset: String,
        sizes: String,
        dark: String,
        hover: String,
        position: String,
        art: String,
        emoji: String,
        initials: String,
        shape: String,
        px: f64,
        segments: Num,
        seen: Seen,
        progress: Num,
        level: Num,
        rank: Num,
        frame: String,
        status_at: String,
        status_text: String,
        badge: Visual,
        badge_at: String,
        badge_src: String,
        badge_class: String,
        flag: String,
        count: Num,
        max: Num,
        count_at: String,
        count_class: String,
        text: String,
        bio: String,
        time: String,
        tip: String,
        caption_class: String,
        card_class: String,
        story: bool,
        live: bool,
        speaking: bool,
        muted: bool,
        typing: bool,
        verified: Seal,
        loading: bool,
        disabled: bool,
        offline: bool,
        locked: bool,
        edit: bool,
        menu: Vec<N>,
        change: Tell,
        field: String,
        max_size: Weight,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub picture: Option<String>,
    pub busy: bool,
    pub over: bool,
    pub error: String,
    pub said: String,
}

pub fn refuse(mime: &str, size: u64, most: Option<Weight>) -> Option<String> {
    if !mime.starts_with("image/") {
        return Some("Choose a picture file".into());
    }
    most.filter(|most| most.0 > 0 && size > most.0).map(|most| format!("Use a picture under {}", size_text(most.0)))
}

#[derive(Clone, Debug, PartialEq)]
enum Rim {
    Bare,
    Plain,
    White,
    Story,
    Progress(f64),
    Beam,
    Metal(&'static str),
    Live,
    Speaking,
    Busy,
}

struct Mark<N> {
    role: Role,
    place: &'static str,
    letters: usize,
    view: Part<N>,
}

fn hue(color: Color) -> &'static str {
    match color {
        Color::Default => "text-stone-700 dark:text-stone-200",
        Color::Primary | Color::Orange => "text-orange-500",
        Color::Secondary | Color::Violet => "text-violet-500",
        Color::Success | Color::Emerald => "text-emerald-500",
        Color::Warning | Color::Amber => "text-amber-500",
        Color::Danger | Color::Red => "text-red-500",
        Color::Info | Color::Sky => "text-sky-500",
        Color::Slate => "text-slate-500",
        Color::Gray => "text-gray-500",
        Color::Zinc => "text-zinc-500",
        Color::Neutral => "text-neutral-500",
        Color::Stone => "text-stone-500",
        Color::Yellow => "text-yellow-500",
        Color::Lime => "text-lime-500",
        Color::Green => "text-green-500",
        Color::Teal => "text-teal-500",
        Color::Cyan => "text-cyan-500",
        Color::Blue => "text-blue-500",
        Color::Indigo => "text-indigo-500",
        Color::Purple => "text-purple-500",
        Color::Fuchsia => "text-fuchsia-500",
        Color::Pink => "text-pink-500",
        Color::Rose => "text-rose-500",
    }
}

fn metal(name: &str) -> Option<&'static str> {
    Some(match name {
        "gold" | "crown" => "bg-[conic-gradient(from_30deg,#fff3b0,#d99a1c,#fbe38a,#b87309,#ffe9a0,#e0a526,#fff6c8,#b87309,#fff3b0)]",
        "silver" => "bg-[conic-gradient(from_30deg,#ffffff,#9ca3af,#eef1f5,#7b8391,#f8fafc,#a9b0bc,#ffffff,#7b8391,#ffffff)]",
        "bronze" => "bg-[conic-gradient(from_30deg,#ffd9b0,#a85b23,#f0b27a,#7d3d12,#fbcb9c,#b9682d,#ffe0be,#7d3d12,#ffd9b0)]",
        "platinum" => "bg-[conic-gradient(from_30deg,#eafcff,#7fb3c8,#d9f3fb,#5b8ea8,#f4feff,#8fc3d6,#eafcff,#5b8ea8,#eafcff)]",
        "diamond" => "bg-[conic-gradient(from_30deg,#e0f2ff,#7dd3fc,#f0abfc,#a5b4fc,#ecfeff,#67e8f9,#c4b5fd,#7dd3fc,#e0f2ff)]",
        "pride" => "bg-[conic-gradient(#ef4444,#f97316,#eab308,#22c55e,#06b6d4,#3b82f6,#8b5cf6,#ec4899,#ef4444)]",
        _ => return None,
    })
}

fn ornament(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "crown" | "gold" => ("left-1/2 bottom-[92%] w-[46%] -translate-x-1/2", "<svg viewBox=\"0 0 60 40\" aria-hidden=\"true\"><path fill=\"#f5b820\" stroke=\"#b87309\" stroke-width=\"2\" stroke-linejoin=\"round\" d=\"M8 34L4 12l13 9L30 4l13 17 13-9-4 22z\"/><path fill=\"#ffe58a\" d=\"M9 34h42l1-6H8z\"/><circle cx=\"30\" cy=\"26\" r=\"3\" fill=\"#ef4444\"/><circle cx=\"18\" cy=\"28\" r=\"2.200\" fill=\"#3b82f6\"/><circle cx=\"42\" cy=\"28\" r=\"2.200\" fill=\"#3b82f6\"/></svg>"),
        "winter" | "santa" => ("left-[6%] bottom-[68%] w-[78%] -rotate-12", "<svg viewBox=\"0 0 80 52\" aria-hidden=\"true\"><path fill=\"#dc2626\" d=\"M10 42C14 18 30 4 48 4c14 0 23 9 26 24-6-5-12-7-17-6 6 5 9 12 10 20z\"/><path fill=\"#b91c1c\" d=\"M57 22c6 5 9 12 10 20H52c2-8 3-14 5-20z\"/><rect x=\"4\" y=\"38\" width=\"68\" height=\"13\" rx=\"6.500\" fill=\"#fff\"/><circle cx=\"73\" cy=\"30\" r=\"6.500\" fill=\"#fff\"/><path stroke=\"#d6dbe3\" stroke-width=\"1.500\" stroke-linecap=\"round\" d=\"M14 46h8M34 46h10M56 46h6\"/></svg>"),
        "birthday" | "party" => ("left-1/2 bottom-[82%] w-[42%] -translate-x-1/2 rotate-6", "<svg viewBox=\"0 0 50 56\" aria-hidden=\"true\"><path fill=\"#8b5cf6\" d=\"M25 8L45 50q-20 7-40 0z\"/><path fill=\"#fbbf24\" d=\"M19.500 19.500l13 8 3.500 7.500-20-9zM12 35l27 10 3.500 6q-3 1.500-7 2L9 41z\"/><circle cx=\"25\" cy=\"8\" r=\"6\" fill=\"#f43f5e\"/><circle cx=\"20\" cy=\"34\" r=\"2\" fill=\"#fff\"/><circle cx=\"31\" cy=\"39\" r=\"2\" fill=\"#fff\"/></svg>"),
        "halloween" => ("left-1/2 bottom-[74%] w-[92%] -translate-x-1/2 -rotate-6", "<svg viewBox=\"0 0 92 58\" aria-hidden=\"true\"><path fill=\"#312e4a\" d=\"M24 44L40 8q3-7 10-4l16 6-9 5 12 29z\"/><path fill=\"#f97316\" d=\"M26 38l41 1 3 7H22z\"/><ellipse cx=\"46\" cy=\"48\" rx=\"44\" ry=\"8.500\" fill=\"#3f3b5e\"/><rect x=\"41\" y=\"37\" width=\"11\" height=\"9\" rx=\"1.500\" fill=\"none\" stroke=\"#fde047\" stroke-width=\"2.400\"/></svg>"),
        "spring" => ("left-1/2 bottom-[76%] w-[88%] -translate-x-1/2", "<svg viewBox=\"0 0 88 34\" aria-hidden=\"true\"><path stroke=\"#4d9a4a\" stroke-width=\"3\" fill=\"none\" d=\"M4 32Q44-6 84 32\"/><g fill=\"#f9a8d4\"><circle cx=\"44\" cy=\"6\" r=\"4.500\"/><circle cx=\"50\" cy=\"11\" r=\"4.500\"/><circle cx=\"48\" cy=\"18\" r=\"4.500\"/><circle cx=\"40\" cy=\"18\" r=\"4.500\"/><circle cx=\"38\" cy=\"11\" r=\"4.500\"/></g><circle cx=\"44\" cy=\"13\" r=\"3.600\" fill=\"#fde047\"/><g fill=\"#c4b5fd\"><circle cx=\"22\" cy=\"13\" r=\"4\"/><circle cx=\"27\" cy=\"18\" r=\"4\"/><circle cx=\"20\" cy=\"22\" r=\"4\"/><circle cx=\"16\" cy=\"17\" r=\"4\"/></g><circle cx=\"21\" cy=\"18\" r=\"3\" fill=\"#fff\"/><g fill=\"#fdba74\"><circle cx=\"66\" cy=\"13\" r=\"4\"/><circle cx=\"72\" cy=\"17\" r=\"4\"/><circle cx=\"68\" cy=\"22\" r=\"4\"/><circle cx=\"61\" cy=\"18\" r=\"4\"/></g><circle cx=\"67\" cy=\"18\" r=\"3\" fill=\"#fff\"/></svg>"),
        "love" => ("left-1/2 bottom-[80%] w-[70%] -translate-x-1/2", "<svg viewBox=\"0 0 70 34\" aria-hidden=\"true\"><path fill=\"#f43f5e\" d=\"M35 28C25 21 21 16 21 10.500 21 6 24.500 3 28.500 3c3 0 5.300 1.600 6.500 4 1.200-2.400 3.500-4 6.500-4C45.500 3 49 6 49 10.500 49 16 45 21 35 28z\"/><path fill=\"#fb7185\" d=\"M11 32C5 28 3 25 3 22c0-2.700 2-4.500 4.300-4.500 1.700 0 3 1 3.700 2.300.700-1.300 2-2.300 3.700-2.300 2.300 0 4.300 1.800 4.300 4.500 0 3-2 6-8 10zM59 32c-6-4-8-7-8-10 0-2.700 2-4.500 4.300-4.500 1.700 0 3 1 3.700 2.300.700-1.300 2-2.300 3.700-2.300 2.300 0 4.300 1.800 4.300 4.500 0 3-2 6-8 10z\"/></svg>"),
        "laurel" => ("left-1/2 top-1/2 w-[138%] -translate-x-1/2 -translate-y-[44%]", "<svg viewBox=\"0 0 138 138\" aria-hidden=\"true\"><g fill=\"#d9a21b\"><path d=\"M66 131C34 128 12 104 11 74l3-1c3 27 24 50 53 55zM72 131c32-3 54-27 55-57l-3-1c-3 27-24 50-53 55z\"/><path d=\"M12 78C2 70 0 60 3 50c8 6 12 16 9 28zM16 94C5 90-1 82-1 72c10 3 17 12 17 22zM25 108C13 108 5 102 2 93c11-1 20 5 23 15zM38 120c-11 3-20-1-26-9 10-4 21-1 26 9zM54 128c-9 6-20 5-28-1 8-7 19-7 28 1zM13 62C7 50 9 40 15 32c6 9 6 20-2 30zM126 78c10-8 12-18 9-28-8 6-12 16-9 28zM122 94c11-4 17-12 17-22-10 3-17 12-17 22zM113 108c12 0 20-6 23-15-11-1-20 5-23 15zM100 120c11 3 20-1 26-9-10-4-21-1-26 9zM84 128c9 6 20 5 28-1-8-7-19-7-28 1zM125 62c6-12 4-22-2-30-6 9-6 20 2 30z\"/></g></svg>"),
        _ => return None,
    })
}

fn draw<N>(class: &str, svg: impl Into<String>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::Draw(svg.into()))
}

fn length(token: &str) -> Option<f64> {
    if let Some(inner) = token.strip_prefix('[').and_then(|token| token.strip_suffix(']')) {
        let rem = inner.strip_suffix("rem").and_then(|text| text.parse::<f64>().ok()).map(|value| value * 16.0);
        return rem.or_else(|| inner.strip_suffix("px").and_then(|text| text.parse().ok()));
    }
    token.parse::<f64>().ok().map(|value| value * 4.0)
}

fn sized(class: Option<&str>) -> Option<f64> {
    class?.split_whitespace().rev().find_map(|word| length(word.strip_prefix("size-")?))
}

fn step(px: f64) -> &'static (f64, &'static str, &'static str) {
    STEPS.iter().min_by(|one, two| (one.0 - px).abs().total_cmp(&(two.0 - px).abs())).unwrap_or(&STEPS[6])
}

pub fn flag_of(code: &str) -> String {
    let code = code.trim();
    if code.len() == 2 && code.chars().all(|c| c.is_ascii_alphabetic()) {
        return code.to_ascii_uppercase().bytes().filter_map(|byte| char::from_u32(0x1F1E6 + u32::from(byte - b'A'))).collect();
    }
    code.to_string()
}

impl<N> Avatar<N> {
    pub fn press(&mut self) {
        self.look.words.push("pressed");
    }

    fn on(&self, word: &str) -> bool {
        let given = match word {
            "story" => self.story,
            "live" => self.live,
            "speaking" => self.speaking,
            "muted" => self.muted,
            "typing" => self.typing,
            "loading" => self.loading,
            "disabled" => self.disabled,
            "offline" => self.offline,
            "locked" => self.locked,
            "edit" => self.edit,
            _ => None,
        };
        given.unwrap_or_else(|| self.look.has(word))
    }

    fn unit(&self) -> f64 {
        let own = if self.look.has("xxl") { Some(96.0) } else { self.px };
        sized(self.look.class.as_deref()).or(own).unwrap_or_else(|| self.look.pick([24.0, 32.0, 40.0, 48.0, 64.0]))
    }

    fn sizes_class(&self) -> &'static str {
        match self.px.or_else(|| self.look.has("xxl").then_some(96.0)) {
            Some(px) => step(px).1,
            None => self.look.pick(AVATAR_SIZES),
        }
    }

    fn outline(&self) -> Option<&'static Shape> {
        let word = shape::SHAPES.iter().find(|shape| self.look.has(shape.name));
        let named = self.shape.as_deref().and_then(find);
        named.or(word).or_else(|| (self.look.has("bot") && self.look.radius.is_none() && self.shape.is_none()).then(|| &shape::SHAPES[0]))
    }

    pub fn round(&self) -> &'static str {
        let radius = match self.shape.as_deref() {
            Some("square") => Radius::None,
            Some("circle" | "round") => Radius::Full,
            _ => self.look.radius_or(Radius::Full),
        };
        match radius {
            Radius::None => match self.px.or_else(|| self.look.has("xxl").then_some(96.0)) {
                Some(px) if px >= 96.0 => "rounded-3xl",
                Some(px) if px >= 64.0 => "rounded-2xl",
                Some(px) if px >= 48.0 => "rounded-xl",
                Some(px) if px > 32.0 => "rounded-lg",
                Some(_) => "rounded-md",
                None => self.look.pick(["rounded-md", "rounded-md", "rounded-lg", "rounded-xl", "rounded-2xl"]),
            },
            Radius::Sm => "rounded-md",
            Radius::Md => "rounded-lg",
            Radius::Lg => "rounded-xl",
            Radius::Xl => "rounded-2xl",
            Radius::Full => "rounded-full",
        }
    }

    fn corners(&self) -> &'static (&'static str, f64, &'static str) {
        let own = self.look.class.as_deref().unwrap_or_default().split_whitespace().rev().find_map(|word| RADII.iter().find(|(name, ..)| *name == word));
        own.or_else(|| RADII.iter().find(|(name, ..)| *name == self.round())).unwrap_or(&RADII[6])
    }

    pub fn name_text(&self) -> String {
        self.name.clone().unwrap_or_default()
    }

    pub fn color(&self) -> Color {
        self.look.color.unwrap_or_else(|| Color::from_text(&self.name_text()))
    }

    fn tone(&self) -> &'static Tone {
        self.color().tone()
    }

    fn state(&self) -> Option<Presence> {
        let word = self.status.as_deref().map(str::trim).filter(|word| !word.is_empty())?;
        presence(word).or_else(|| presence("offline"))
    }

    fn says(&self) -> Option<String> {
        let state = self.state()?;
        Some(self.status_text.clone().unwrap_or_else(|| state.say.into()))
    }

    fn seal(&self) -> Option<&'static str> {
        self.verified.map_or_else(|| self.look.has("verified").then_some("text-sky-500"), |seal| seal.0)
    }

    fn counted(&self) -> Option<String> {
        let count = self.count?.get();
        let most = self.max.map_or(99.0, Num::get);
        (count > 0.0).then(|| if count > most { format!("{}+", number(most)) } else { number(count) })
    }

    fn parts(&self) -> (usize, usize) {
        let all = self.segments.map_or(1, |all| all.get().clamp(1.0, 24.0) as usize);
        let seen = self.seen.map_or(if self.look.has("seen") { all } else { 0 }, |seen| seen.0.min(all));
        (all, seen)
    }

    fn told(&self) -> bool {
        self.on("story") || self.segments.is_some() || (self.story.is_none() && (self.seen.is_some() || self.look.has("seen")))
    }

    fn facts(&self) -> Vec<String> {
        let mut facts: Vec<String> = Vec::new();
        let mut add = |on: bool, text: &str| {
            if on {
                facts.push(text.into());
            }
        };
        add(self.seal().is_some(), "verified");
        add(self.look.has("bot"), "bot");
        add(self.on("live"), "live");
        add(self.on("speaking"), "speaking");
        add(self.on("muted"), "muted");
        add(self.on("typing"), "typing");
        add(self.on("locked"), "private");
        add(self.look.has("invited"), "invited");
        add(self.on("offline") && self.status.is_none(), "offline");
        if self.told() {
            let (all, seen) = self.parts();
            facts.push(match all - seen {
                0 => "story seen".into(),
                _ if all == 1 => "new story".into(),
                new => format!("{new} new stories"),
            });
        }
        if let Some(done) = self.done() {
            facts.push(format!("{}% done", number((done * 100.0).round())));
        }
        facts.extend(self.rank.map(|rank| format!("rank {}", number(rank.get()))));
        facts.extend(self.level.map(|level| format!("level {}", number(level.get()))));
        facts.extend(self.counted().map(|count| format!("{count} new")));
        facts
    }

    fn known(&self) -> String {
        let name = self.alt.clone().unwrap_or_else(|| self.name_text());
        if name.trim().is_empty() && self.look.has("anonymous") {
            return "Anonymous".into();
        }
        name
    }

    pub fn aria(&self) -> String {
        let mut facts: Vec<String> = self.says().map(|say| if self.status_text.is_some() { say } else { say.to_lowercase() }).into_iter().collect();
        facts.extend(self.facts());
        let name = self.known();
        let own = self.tip.as_deref().filter(|tip| !tip.trim().is_empty()).map(|tip| format!(", {tip}")).unwrap_or_default();
        match (name.is_empty(), facts.is_empty()) {
            (_, true) => format!("{name}{own}"),
            (true, _) => format!("{}{own}", facts.join(", ")),
            _ => format!("{name} ({}){own}", facts.join(", ")),
        }
    }

    pub fn initials(&self) -> String {
        self.initials.clone().unwrap_or_else(|| crate::kit::initials(&self.name_text()))
    }

    fn done(&self) -> Option<f64> {
        self.progress.map(|done| if done.get() > 0.0 { done.get().min(1.0) } else { 0.0 })
    }

    fn rim(&self, busy: bool) -> Rim {
        let frame = self.frame.as_deref().map(str::trim);
        let rank = self.rank.and_then(|rank| match rank.get() as i64 {
            1 => Some("gold"),
            2 => Some("silver"),
            3 => Some("bronze"),
            _ => None,
        });
        if busy {
            Rim::Busy
        } else if let Some(done) = self.done() {
            Rim::Progress(done)
        } else if self.on("live") {
            Rim::Live
        } else if self.on("speaking") {
            Rim::Speaking
        } else if self.told() {
            Rim::Story
        } else if let Some(paint) = frame.or(rank).and_then(metal) {
            Rim::Metal(paint)
        } else if self.look.has("beam") {
            Rim::Beam
        } else if self.look.has("ring") && !self.own_ring() {
            Rim::Plain
        } else if self.look.has("bordered") && self.outline().is_some() {
            Rim::White
        } else {
            Rim::Bare
        }
    }

    fn own_ring(&self) -> bool {
        self.look.class.as_deref().is_some_and(|class| class.split_whitespace().any(|word| word.starts_with("ring-"))) && self.outline().is_none()
    }

    fn rims(&self, rim: &Rim) -> Vec<Part<N>> {
        let unit = self.unit();
        let edge = unit * 0.075 + 1.0;
        let wide = unit + edge * 2.0;
        let stroke = edge * 0.55 / wide * 100.0;
        let tone = self.tone();
        let shape = self.outline();
        let round = if self.corners().1 > 99.0 { "rounded-full" } else { "rounded-[calc(var(--r)+var(--e))]" };
        let path = match shape {
            Some(shape) => shape.path.to_string(),
            None => track((self.corners().1.min(unit / 2.0) + edge) / wide * 100.0 - stroke / 2.0, stroke),
        };
        let fit = shape.is_some().then(|| format!("translate({0} {0}) scale({1:.4})", number(stroke / 2.0), (100.0 - stroke) / 100.0));
        let line = |class: &str| part::<N>("path", class).set("d", path.clone()).set("stroke-width", format!("{stroke:.2}"));
        let arc = |class: &str, dash: String, cap: &str| line(class).set("pathLength", "100").set("stroke-dasharray", dash).set("stroke-linecap", cap);
        let sheet = |class: &str, body: Vec<Part<N>>| {
            let art = part("svg", "size-full! overflow-visible").set("viewBox", "0 0 100 100").set("fill", "none").set("aria-hidden", "true");
            part("span", cx(&["absolute inset-0", class])).set("aria-hidden", "true").add(art.add(part("g", "").put("transform", fit.clone()).all(body)))
        };
        let layer = |class: &str| match shape {
            Some(shape) => part("span", cx(&["ot-av-in absolute inset-0", class])).set("data-shape", shape.name).set("aria-hidden", "true"),
            None => part("span", cx(&["absolute inset-0", round, RIM, class])).set("aria-hidden", "true"),
        };
        let plain = |line_of: &str, stroke_of: &str| match shape {
            Some(_) => sheet("", vec![line(stroke_of)]),
            None => part("span", cx(&["absolute inset-0 border-[length:calc(var(--e)*.5)]", round, line_of])).set("aria-hidden", "true"),
        };
        match rim {
            Rim::Bare => Vec::new(),
            Rim::Plain => vec![plain(tone.line, tone.stroke)],
            Rim::White => vec![plain("border-white dark:border-stone-900", "stroke-white dark:stroke-stone-900")],
            Rim::Live => vec![plain("border-rose-500", "stroke-rose-500")],
            Rim::Speaking => vec![plain("border-emerald-500", "stroke-emerald-500")],
            Rim::Metal(paint) => vec![layer(&cx(&["p-[calc(var(--e)*.85)]", paint]))],
            Rim::Beam => vec![layer("overflow-hidden bg-current/15").add(
                part("span", "absolute -inset-1/4 animate-spin rounded-full bg-[conic-gradient(transparent_35%,#38bdf8,#a78bfa,#f472b6,#fb923c,transparent)] [animation-duration:2.6s] motion-reduce:animate-none"),
            )],
            Rim::Busy => vec![sheet("animate-spin text-emerald-500 motion-reduce:animate-none", vec![arc("stroke-current", "28 100".into(), "round")])],
            Rim::Progress(done) => {
                let full = if *done > 0.0 { format!("{} 100", number(done * 100.0)) } else { "0 100".into() };
                let cap = if *done > 0.0 && *done < 1.0 { "round" } else { "butt" };
                let done = arc(&cx(&[tone.stroke, "transition-[stroke-dasharray] duration-700 ease-out motion-reduce:transition-none"]), full, cap);
                vec![sheet("", vec![line("stroke-stone-900/12 dark:stroke-white/18"), done])]
            }
            Rim::Story => {
                let (all, seen) = self.parts();
                let quiet = seen >= all;
                if all == 1 && shape.is_none() {
                    let paint = match (quiet, self.look.color) {
                        (true, _) => "bg-stone-300 dark:bg-stone-600".to_string(),
                        (_, Some(color)) => calm(color.tone().gradient),
                        _ => "bg-[conic-gradient(from_200deg,#f59e0b,#f43f5e,#d946ef,#8b5cf6,#d946ef,#f43f5e,#f59e0b)]".to_string(),
                    };
                    return vec![layer(&paint)];
                }
                let pieces = if all == 1 { 24 } else { all };
                let gap = if all == 1 { -0.3 } else { stroke * 0.72 };
                let cap = if all == 1 { "butt" } else { "round" };
                let long = 100.0 / pieces as f64;
                let mut body = Vec::new();
                for at in 0..pieces {
                    let share = at as f64 / (pieces - 1).max(1) as f64;
                    let turn = if all == 1 { 1.0 - (share * 2.0 - 1.0).abs() } else { share } * 2.999;
                    let color = art::mix(STORY[turn as usize], STORY[turn as usize + 1], turn.fract());
                    let old = quiet || at < seen;
                    let class = match (old, self.look.color) {
                        (true, _) => "stroke-stone-300 dark:stroke-stone-600",
                        (_, Some(color)) => color.tone().stroke,
                        _ => "",
                    };
                    let start = long * at as f64 + gap.max(0.0) / 2.0;
                    body.push(arc(class, format!("{:.2} 100", long - gap), cap).set("stroke-dashoffset", format!("-{start:.2}")).put("stroke", class.is_empty().then_some(color)));
                }
                vec![sheet("", body)]
            }
        }
    }

    fn free(taken: &[Corner], order: [Corner; 4]) -> Corner {
        order.into_iter().find(|corner| !taken.contains(corner)).unwrap_or(order[0])
    }

    fn marks(&self, editing: Option<(&str, bool)>) -> Vec<Mark<N>> {
        use Corner::{BottomLeft, BottomRight, TopLeft, TopRight};
        let read = |text: &Option<String>| text.as_deref().and_then(Corner::read);
        let mut taken: Vec<Corner> = Vec::new();
        let mut marks: Vec<Mark<N>> = Vec::new();
        let plate = if self.on("live") {
            Some(("LIVE".to_string(), 4))
        } else if self.on("typing") {
            Some((String::new(), 4))
        } else {
            self.level.map(|level| (number(level.get()), number(level.get()).len()))
        };
        let typing = self.on("typing") && !self.on("live");
        if typing {
            taken.push(BottomRight);
        }
        if let Some(state) = self.state().filter(|_| !typing) {
            let corner = read(&self.status_at).unwrap_or(BottomRight);
            taken.push(corner);
            let own = self.status_class.as_deref();
            let filled = own.is_some_and(|class| class.split_whitespace().any(|word| word.starts_with("bg-")));
            let mark = match state.key {
                _ if filled || self.look.has("plain_dot") => "",
                "dnd" | "vacation" | "focus" | "repair" | "live" | "ok" | "down" => "before:absolute before:inset-[14%] before:rounded-full before:bg-white",
                "mobile" => "before:absolute before:inset-x-[30%] before:bottom-[28%] before:top-[14%] before:bg-white",
                "slow" => "before:absolute before:inset-x-[40%] before:bottom-[16%] before:top-[30%] before:bg-white",
                _ => "",
            };
            let class = crate::tw(&cx(&[place(Role::Status), "block rounded-full [&>svg]:relative [&>svg]:size-full! [&>svg]:overflow-visible", mark, POP, hue(state.color)]), own);
            let view = part("span", class).set("aria-hidden", "true").key(state.key);
            let view = match (filled, self.look.has("plain_dot")) {
                (true, _) => view,
                (_, true) => view.add(part("span", "block size-full rounded-full bg-current")),
                _ => view.add(Kid::Draw(state.svg())),
            };
            marks.push(Mark { role: Role::Status, place: spot(Role::Status, corner), letters: 0, view });
        }
        if let Some(count) = self.counted() {
            let corner = read(&self.count_at).unwrap_or_else(|| Self::free(&taken, [TopRight, TopLeft, BottomRight, BottomLeft]));
            taken.push(corner);
            let class = crate::tw(&cx(&[place(Role::Count), "grid place-items-center rounded-full bg-red-600 text-[length:calc(var(--c)*.66)] font-bold leading-none tabular-nums tracking-normal text-white", POP]), self.count_class.as_deref());
            let letters = count.chars().count();
            marks.push(Mark { role: Role::Count, place: spot(Role::Count, corner), letters, view: part("span", class).set("aria-hidden", "true").key(count.clone()).say(count) });
        }
        let gem = self.seal().filter(|_| !self.captioned());
        if let Some((_, true)) = editing {
            let corner = Self::free(&taken, [TopRight, TopLeft, BottomLeft, BottomRight]);
            taken.push(corner);
            let class = cx(&[place(Role::Seal), "grid cursor-pointer place-items-center rounded-full bg-stone-900 text-white transition before:absolute before:-inset-1.5 before:rounded-full before:content-[''] hover:bg-red-600 active:scale-90 dark:bg-stone-100 dark:text-stone-900 dark:hover:bg-red-600 dark:hover:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600 [&_svg]:size-[60%]!"]);
            let view = part("button", class).set("type", "button").set("aria-label", "Remove the picture").on("click", Act::Clear).add(Kid::Draw(CLOSE.into()));
            marks.push(Mark { role: Role::Seal, place: spot(Role::Seal, corner), letters: 0, view });
        } else if let Some(gem) = gem {
            let corner = Self::free(&taken, [BottomRight, TopRight, BottomLeft, TopLeft]);
            taken.push(corner);
            marks.push(Mark { role: Role::Seal, place: spot(Role::Seal, corner), letters: 0, view: draw(&cx(&[place(Role::Seal), "[&>svg]:size-full!", POP, gem]), SEAL) });
        }
        if let Some(view) = self.badge_view(editing.map(|(id, _)| id)) {
            let corner = read(&self.badge_at).unwrap_or_else(|| Self::free(&taken, [BottomRight, BottomLeft, TopRight, TopLeft]));
            marks.push(Mark { role: Role::Badge, place: spot(Role::Badge, corner), letters: 0, view });
        }
        if let Some((text, letters)) = plate {
            let look = if typing {
                "bg-white text-stone-500 shadow-sm ring-1 ring-stone-900/10 dark:bg-stone-800 dark:text-stone-300 dark:ring-white/15"
            } else if self.on("live") {
                "bg-rose-600 text-white tracking-[.06em]"
            } else {
                "bg-stone-900 text-white tabular-nums dark:bg-white dark:text-stone-900"
            };
            let class = cx(&[place(Role::Plate), "flex items-center justify-center rounded-full text-[length:calc(var(--p)*.6)] font-extrabold leading-none", POP, look]);
            let mut view = part("span", class).set("aria-hidden", "true").key(format!("plate {text}"));
            if typing {
                for wait in ["", "[animation-delay:.14s]", "[animation-delay:.28s]"] {
                    view = view.add(part("span", cx(&["mx-[calc(var(--p)*.09)] mt-[calc(var(--p)*.2)] size-[calc(var(--p)*.24)] animate-bounce rounded-full bg-current [animation-duration:.9s] motion-reduce:animate-none motion-reduce:mt-0", wait])));
                }
            } else {
                view = view.say(text);
            }
            marks.push(Mark { role: Role::Plate, place: if typing { spot(Role::Plate, BottomRight) } else { MIDDLE }, letters, view });
        }
        marks
    }

    fn badge_view(&self, editing: Option<&str>) -> Option<Part<N>> {
        const DISC: &str = "grid place-items-center overflow-hidden rounded-full text-[length:calc(var(--b)*.58)] font-bold leading-none tracking-normal [&_svg]:size-[62%]!";
        const PAPER: &str = "bg-white text-stone-700 shadow-sm ring-1 ring-stone-900/10 dark:bg-stone-800 dark:text-stone-100 dark:ring-white/15";
        const EMOJI: &str = "grid place-items-center text-[length:calc(var(--b)*.88)] leading-none";
        let own = self.badge_class.as_deref();
        let made = |look: &str| crate::tw(&cx(&[place(Role::Badge), look, POP]), own);
        let disc = |paint: &str| made(&cx(&[DISC, paint]));
        if let Some(src) = self.badge_src.as_deref().filter(|src| !src.is_empty()) {
            let picture = part("img", "h-auto max-h-full min-h-full w-full object-cover").set("src", src).set("alt", "").set("loading", "lazy").set("draggable", "false");
            return Some(part("span", disc(PAPER)).set("aria-hidden", "true").add(picture));
        }
        if let Some(badge) = self.badge.clone() {
            let plain = matches!(&badge, Visual::Text(text) if !text.is_ascii());
            let class = if plain { made(EMOJI) } else { disc(PAPER) };
            return Some(part("span", class).set("aria-hidden", "true").add(Kid::from(badge)));
        }
        if let Some(flag) = self.flag.as_deref() {
            return Some(part("span", made(EMOJI)).set("aria-hidden", "true").say(flag_of(flag)));
        }
        if let Some(id) = editing {
            let class = disc("cursor-pointer bg-stone-900 text-white transition group-hover/av:scale-110 dark:bg-white dark:text-stone-900");
            return Some(part("label", class).set("for", id).set("aria-hidden", "true").add(Kid::Draw(CAMERA.into())));
        }
        if self.on("muted") {
            return Some(draw(&disc("bg-red-600 text-white"), MIC));
        }
        let rank = self.rank?.get();
        let paint = match rank as i64 {
            1 => "bg-gradient-to-b from-amber-200 to-amber-500 text-amber-950",
            2 => "bg-gradient-to-b from-slate-100 to-slate-400 text-slate-900",
            3 => "bg-gradient-to-b from-orange-200 to-orange-500 text-orange-950",
            _ => PAPER,
        };
        Some(part("span", disc(paint)).set("aria-hidden", "true").say(number(rank)))
    }

    fn captioned(&self) -> bool {
        self.look.has("caption") || self.look.has("below")
    }

    fn class(&self, vars: &[&str], tappable: bool, plain_ring: bool) -> String {
        let look = &self.look;
        let tone = self.tone();
        let shape = self.outline();
        let shadow = match look.variant {
            Some(Variant::Glow) => calm(tone.glow),
            Some(Variant::Shadow) => "shadow-lg shadow-stone-900/25 dark:shadow-black/60".into(),
            _ => String::new(),
        };
        look.finish(&cx(&[
            "relative inline-flex shrink-0 select-none align-middle",
            self.sizes_class(),
            if shape.is_some() { "rounded-[28%]" } else { self.round() },
            if shape.is_some() { "" } else { &shadow },
            if plain_ring { "ring-2 ring-offset-2 ring-offset-white dark:ring-offset-stone-900" } else { "" },
            if plain_ring { tone.ring } else { "" },
            if look.has("bordered") && !look.has("ring") && shape.is_none() { "ring-2 ring-white dark:ring-stone-900" } else { "" },
            if self.on("offline") || self.on("disabled") { "opacity-60 grayscale" } else { "" },
            if look.has("lift") { "transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] hover:-translate-y-1 hover:scale-105 motion-reduce:transition-none" } else { "" },
            if tappable { "cursor-pointer appearance-none transition hover:brightness-105 active:scale-95 motion-reduce:active:scale-100" } else { "" },
            if tappable { FOCUS_RING } else { "" },
            if tappable { tone.focus } else { "" },
            &cx(vars),
        ]))
    }

    fn face_class(&self, stage: bool, mask: &str) -> String {
        let look = &self.look;
        let tone = self.tone();
        let shape = self.outline();
        let art = self.art.is_some() || (look.has("bot") && self.src.is_none() && self.icon.is_none());
        let soft = format!("{} {}", tone.fill_soft, tone.ink);
        let paint = if look.has("neon") {
            format!("bg-stone-950 {} brightness-125 border-[length:max(1.5px,.09em)] border-current [text-shadow:0_0_.5em_currentColor] shadow-[inset_0_0_.7em_-.1em_currentColor]", hue(self.color()))
        } else if look.has("terminal") {
            "bg-[#07130c] font-mono text-[#4ade80] [text-shadow:0_0_.4em_rgb(74_222_128/.6)]".into()
        } else if look.has("metal") {
            "bg-[conic-gradient(from_20deg,#9ea3aa,#f4f6f8,#a9afb7,#eceff2,#868c95,#f7f8fa,#9ea3aa)] text-stone-800 [text-shadow:0_1px_0_rgb(255_255_255/.8)]".into()
        } else if look.has("sketch") {
            "border-2 border-stone-800 bg-[#fffdf5] text-stone-800 dark:border-stone-200 dark:bg-stone-900 dark:text-stone-100".into()
        } else if look.has("invited") {
            "border-[length:max(1.5px,.1em)] border-dashed border-stone-400 bg-transparent text-stone-500 dark:border-stone-500 dark:text-stone-400".into()
        } else if look.has("anonymous") && look.color.is_none() {
            "bg-stone-200 text-stone-500 dark:bg-stone-700 dark:text-stone-300".into()
        } else if art {
            "bg-stone-200 dark:bg-stone-800".into()
        } else {
            match look.variant_or(Variant::Soft) {
                Variant::Solid | Variant::Shadow | Variant::Glow => calm(tone.solid),
                Variant::Raised => format!("{} shadow-[inset_0_-.18em_0_rgba(0,0,0,.2),inset_0_.08em_0_rgba(255,255,255,.35)]", calm(tone.solid)),
                Variant::Gradient => calm(tone.gradient),
                Variant::Outline if shape.is_none() => format!("border-2 {} {} bg-white dark:bg-stone-900", tone.line, tone.ink),
                Variant::Dashed if shape.is_none() => format!("border-2 border-dashed {} {} bg-white dark:bg-stone-900", tone.line, tone.ink),
                Variant::Outline | Variant::Dashed => format!("{} bg-white dark:bg-stone-900", tone.ink),
                Variant::Glass => calm(tone.glass),
                _ => soft,
            }
        };
        let round = match (shape, look.has("sketch")) {
            (Some(_), _) => "ot-av-in",
            (_, true) => "rounded-[47%_53%_56%_44%/55%_46%_54%_45%]",
            _ => self.round(),
        };
        let spot = if stage { "absolute inset-[var(--e)] flex" } else { "relative flex size-full" };
        crate::tw(&cx(&[spot, "items-center justify-center overflow-hidden font-semibold uppercase leading-none tracking-wide", round, &paint, mask]), self.face_class.as_deref())
    }

    fn inside(&mut self) -> Vec<Kid<N>> {
        let kids = if self.look.has("card") { Vec::new() } else { std::mem::take(&mut self.kids) };
        let mut inside: Vec<Kid<N>> = Vec::new();
        let letters = self.initials();
        let lonely = self.src.is_none() && self.icon.is_none();
        let art = self.art.clone().filter(|art| !art.trim().is_empty()).or_else(|| (self.look.has("bot") && lonely).then(|| "bot".into()));
        let sign = part("span", "").set("aria-hidden", "true");
        if let Some(icon) = self.icon.clone() {
            inside.push(part("span", "inline-flex").set("aria-hidden", "true").add(Kid::from(icon)).into());
        } else if let Some(emoji) = self.emoji.clone() {
            inside.push(part("span", "text-[1.45em] normal-case tracking-normal").set("aria-hidden", "true").say(emoji).into());
        } else if let Some(art) = art {
            inside.push(Kid::Draw(art::art(&art, &self.name_text())));
        } else if self.look.has("anonymous") || (letters.is_empty() && kids.is_empty()) {
            inside.push(Kid::Draw(PERSON.into()));
        } else if self.on("locked") {
            inside.push(sign.set("class", "opacity-0").say(letters).into());
        } else if letters.chars().count() > 2 {
            inside.push(sign.set("class", "text-[.78em]").say(letters).into());
        } else {
            inside.push(sign.say(letters).into());
        }
        inside.extend(self.pictures().into_iter().map(Kid::from));
        inside.extend(self.gloss().into_iter().map(Kid::from));
        inside.extend(kids.into_iter().map(Kid::Own));
        inside
    }

    fn pictures(&mut self) -> Vec<Part<N>> {
        let clean = |src: Option<String>| src.filter(|src| !src.trim().is_empty());
        let Some(src) = clean(self.src.clone()) else { return Vec::new() };
        let look = &self.look;
        let at = self.position.as_deref().and_then(|at| POSITIONS.iter().find(|(name, _)| *name == at.trim())).map_or("", |(_, class)| class);
        let fit = if look.has("logo") {
            "bg-white object-contain p-[14%] after:absolute after:inset-0 after:grid after:place-items-center after:text-stone-700 after:content-[attr(data-letters)]"
        } else if look.has("contain") {
            "object-contain"
        } else {
            "object-cover"
        };
        let zoom = if look.has("zoom") { "transition-[opacity,scale] duration-500 ease-out group-hover/av:scale-112 motion-reduce:transition-none starting:opacity-0" } else { FADE };
        let blur = if self.on("locked") { "scale-125 blur-[.3em]" } else { "" };
        let letters = look.has("logo").then(|| self.initials());
        let base = cx(&[FILL, fit, at, zoom, blur]);
        let picture = |src: String, more: &str| {
            part("img", cx(&[&base, more]))
                .set("src", src)
                .set("alt", "")
                .put("data-letters", letters.clone())
                .set("loading", if look.has("eager") { "eager" } else { "lazy" })
                .set("decoding", "async")
                .set("draggable", "false")
        };
        let dark = clean(self.dark.clone());
        let mut all = vec![picture(src, if dark.is_some() { "dark:hidden" } else { "" }).put("srcset", self.srcset.clone()).put("sizes", self.sizes.clone())];
        all.extend(dark.map(|dark| picture(dark, "hidden dark:block")));
        all.extend(clean(self.hover.clone()).map(|hover| {
            part("img", cx(&[FILL, "opacity-0 transition-opacity duration-300 group-hover/av:opacity-100 group-has-[:focus-visible]/av:opacity-100 group-focus-visible/av:opacity-100 motion-reduce:transition-none", fit, at]))
                .set("src", hover)
                .set("alt", "")
                .set("loading", "lazy")
                .set("draggable", "false")
        }));
        all
    }

    fn gloss(&self) -> Vec<Part<N>> {
        let look = &self.look;
        let tone = self.tone();
        let veil = |class: &str| part("span", cx(&["pointer-events-none absolute inset-0 rounded-[inherit]", class])).set("aria-hidden", "true");
        let mut all = Vec::new();
        if look.has("clay") {
            all.push(veil("shadow-[inset_.14em_.16em_.34em_rgb(255_255_255/.6),inset_-.16em_-.22em_.42em_rgb(0_0_0/.24)]"));
        }
        if look.has("crystal") {
            all.push(veil("bg-[linear-gradient(160deg,rgb(255_255_255/.62),rgb(255_255_255/.08)_42%,transparent_60%,rgb(255_255_255/.28))] shadow-[inset_0_0_0_1px_rgb(255_255_255/.55),inset_0_-.5em_.8em_-.5em_rgb(255_255_255/.6)]"));
        }
        if look.has("holo") {
            all.push(veil("bg-[linear-gradient(115deg,#ff7ad9,#7afcff_25%,#fff38a_45%,#8aa9ff_65%,#ff7ad9_85%,#7afcff)] bg-[length:260%_100%] opacity-45 mix-blend-color transition-[background-position,opacity] duration-700 group-hover/av:opacity-75 group-hover/av:[background-position:100%_0] motion-reduce:transition-none"));
            all.push(veil("bg-[linear-gradient(115deg,transparent_30%,rgb(255_255_255/.5)_46%,transparent_60%)]"));
        }
        if look.has("terminal") {
            all.push(veil("bg-[repeating-linear-gradient(0deg,rgb(0_0_0/.28)_0_1px,transparent_1px_3px)] shadow-[inset_0_0_0_1px_rgb(74_222_128/.5)]"));
        }
        if look.has("neon") && self.src.is_some() {
            all.push(veil("shadow-[inset_0_0_.9em_currentColor]"));
        }
        if look.has("metal") && self.src.is_some() {
            all.push(veil("bg-[linear-gradient(135deg,rgb(255_255_255/.5),transparent_35%,rgb(0_0_0/.2)_70%,rgb(255_255_255/.35))]"));
        }
        if look.has("shine") {
            all.push(veil("-translate-x-full bg-gradient-to-r from-transparent via-white/45 to-transparent transition-transform duration-700 ease-out group-hover/av:translate-x-full motion-reduce:hidden"));
        }
        if let (Some(shape), Some(Variant::Outline | Variant::Dashed)) = (self.outline(), look.variant) {
            let dash = if look.variant == Some(Variant::Dashed) { " stroke-dasharray=\"9 7\"" } else { "" };
            all.push(draw("pointer-events-none absolute inset-0", format!("<svg viewBox=\"0 0 100 100\" class=\"size-full! {}\" fill=\"none\" aria-hidden=\"true\"><path d=\"{}\" stroke-width=\"10\"{dash}/></svg>", tone.stroke, shape.path)));
        }
        if self.on("locked") {
            all.push(draw("absolute inset-0 grid place-items-center bg-stone-900/45 text-white [&>svg]:size-[42%]!", LOCK));
        }
        all
    }

    fn core(&mut self, tag: &'static str, silent: bool, editing: Option<(&str, &Mood)>) -> Part<N> {
        let shape = self.outline();
        let picture = self.src.as_deref().is_some_and(|src| !src.is_empty());
        let marks = self.marks(editing.map(|(id, _)| (id, picture && !self.on("disabled"))));
        let rim = self.rim(editing.is_some_and(|(_, mood)| mood.busy));
        let framed = rim != Rim::Bare;
        let stage = framed || (shape.is_some() && !marks.is_empty());
        let waves = matches!(rim, Rim::Live | Rim::Speaking);
        let mut vars: Vec<&str> = Vec::new();
        if framed || !marks.is_empty() {
            vars.push(step(self.unit()).2);
            vars.push(if framed { "[--e:calc(var(--u)*.075_+_1px)]" } else { "[--e:0px]" });
        }
        if framed && shape.is_none() && self.corners().1 < 99.0 {
            vars.push(self.corners().2);
        }
        if !marks.is_empty() {
            vars.push(match shape {
                Some(shape) => shape.corner,
                None if self.corners().1 > 99.0 => "[--k:.146]",
                None => "[--k:.07]",
            });
        }
        for mark in &marks {
            vars.extend([measure(mark.role), mark.place]);
            if matches!(mark.role, Role::Count | Role::Plate) {
                vars.push(width(mark.role, mark.letters));
            }
        }
        let hold = match marks.as_slice() {
            [] => String::new(),
            [mark] if mark.role == Role::Status && !framed => SOLO.into(),
            marks => {
                let cuts: Vec<&str> = marks.iter().map(|mark| cut(mark.role)).collect();
                cx(&[CUTS, &cx(&cuts)])
            }
        };
        let look = &self.look;
        let lively = self.art.is_some() || self.hover.is_some() || look.has("bot") || editing.is_some() || ["zoom", "shine", "holo", "tip", "lift"].iter().any(|word| look.has(word)) || self.tip.is_some();
        if lively && !self.captioned() {
            vars.push("group/av");
        }
        let tappable = matches!(tag, "a" | "button") && !self.on("disabled");
        let class = self.class(&vars, tappable, look.has("ring") && self.own_ring());
        let face_class = self.face_class(stage, if stage { "" } else { &hold });
        let glows = look.variant == Some(Variant::Glow) || look.has("neon");
        let aura = look.has("aurora");
        let tilt = look.has("tilt");
        let said = self.aria();
        let title = self.name_text();
        let tip = self.bubble();
        let frame = self.frame.as_deref().and_then(ornament);
        let rims = self.rims(&rim);
        let glow = hue(self.color());
        let mut face = part("span", face_class).put("data-shape", shape.map(|shape| shape.name.into())).all(self.inside());
        if let Some((id, mood)) = editing {
            let class = "absolute inset-0 grid cursor-pointer place-items-center bg-stone-950/55 text-white opacity-0 transition-[opacity,background-color] duration-200 hover:opacity-100 data-[over=true]:bg-stone-950/85 data-[over=true]:opacity-100 group-has-[input:focus-visible]/av:opacity-100 motion-reduce:transition-none [&>svg]:pointer-events-none [&>svg]:size-[38%]!";
            face = face.add(part("label", class).set("for", id).set("aria-hidden", "true").set("data-over", mood.over.to_string()).add(Kid::Draw(if mood.over { UPLOAD } else { CAMERA }.into())));
        }
        let body = if stage {
            let class = cx(&["absolute inset-[calc(var(--e)*-1)]", &hold, if glows && shape.is_some() { "[filter:drop-shadow(0_.2em_.55em_currentColor)]" } else { "" }, if glows && shape.is_some() { glow } else { "" }]);
            part("span", class).all(rims).add(face)
        } else {
            face
        };
        let mut root = part(tag, class);
        let named = !said.trim().is_empty();
        match tag {
            "button" => root = root.set("type", "button").when(self.on("disabled"), "disabled", ""),
            "a" => root = root.put("href", self.href.clone()),
            _ if editing.is_some() => root = root.set("role", "group").set("data-drop", "true").when(self.on("disabled"), "data-off", "true"),
            _ if silent || !named => root = root.set("aria-hidden", "true"),
            _ => root = root.set("role", "img"),
        }
        if !silent && named {
            root = root.set("aria-label", said);
        }
        if tip.is_none() && !silent && !self.look.has("card") && !title.is_empty() {
            root = root.set("title", title);
        }
        if tilt {
            root = root.set("data-fx", "tilt");
        }
        if let Some(sheet) = css(shape, waves, tilt) {
            root = root.add(part("style", "").say(sheet));
        }
        if aura {
            root = root.add(part("span", "absolute -inset-[14%] animate-spin rounded-full bg-[conic-gradient(#38bdf8,#a78bfa,#f472b6,#fb923c,#34d399,#38bdf8)] opacity-75 blur-[.55em] [animation-duration:7s] motion-reduce:animate-none dark:opacity-90").set("aria-hidden", "true"));
        }
        if waves {
            let paint = if rim == Rim::Live { "border-rose-500 text-rose-500" } else { "border-emerald-500 text-emerald-500" };
            let wave = match shape {
                Some(_) => "ot-av-wave ot-av-in absolute inset-0 bg-current",
                None => "ot-av-wave absolute inset-0 rounded-[inherit] border-[length:calc(var(--e)*.45)]",
            };
            for _ in 0..2 {
                root = root.add(part("span", cx(&[wave, paint])).put("data-shape", shape.map(|shape| shape.name.into())).set("aria-hidden", "true"));
            }
        }
        root = root.add(body);
        if tilt {
            root = root.add(part("span", "ot-zone").set("aria-hidden", "true").all((0..15).map(|_| part("i", ""))));
        }
        if let Some((spot, svg)) = frame {
            root = root.add(draw(&cx(&["pointer-events-none absolute z-[1] [&>svg]:block [&>svg]:h-auto! [&>svg]:w-full!", spot]), svg));
        }
        root.all(marks.into_iter().map(|mark| mark.view)).all(tip)
    }

    fn bubble(&self) -> Option<Part<N>> {
        if !self.look.has("tip") && self.tip.is_none() {
            return None;
        }
        let mut words = part("span", "").say(self.known());
        if let Some(more) = self.tip.clone().or_else(|| self.says()).or_else(|| self.text.clone()) {
            words = words.add(part("span", "ml-1.5 opacity-65").say(more));
        }
        let class = "pointer-events-none invisible absolute bottom-full left-1/2 z-50 mb-2 w-max max-w-[min(16rem,calc(100vw-2rem))] origin-bottom -translate-x-1/2 translate-y-1 scale-95 rounded-lg bg-stone-900 px-2.5 py-1.5 text-xs font-medium normal-case leading-tight tracking-normal text-white opacity-0 shadow-lg transition-[opacity,scale,translate,visibility] duration-150 ease-out group-hover/av:visible group-hover/av:translate-y-0 group-hover/av:scale-100 group-hover/av:opacity-100 group-focus-visible/av:visible group-focus-visible/av:translate-y-0 group-focus-visible/av:scale-100 group-focus-visible/av:opacity-100 motion-reduce:transition-none dark:bg-white dark:text-stone-900";
        Some(part("span", class).set("aria-hidden", "true").add(words).add(part("span", "absolute left-1/2 top-full -mt-1 size-2 -translate-x-1/2 rotate-45 bg-inherit")))
    }

    fn tick(&self, class: &str) -> Option<Part<N>> {
        self.seal().map(|gem| draw(&cx(&["inline-flex shrink-0 [&>svg]:size-full!", class, gem]), SEAL))
    }

    fn bones(&self) -> Part<N> {
        let bone = "animate-pulse bg-stone-900/10 motion-reduce:animate-none dark:bg-white/12";
        let shape = self.outline();
        let mut disc = part("span", self.class(&[bone, if shape.is_some() { "ot-av-in" } else { "" }], false, false)).put("data-shape", shape.map(|shape| shape.name.into()));
        if let Some(sheet) = css(shape, false, false) {
            disc = disc.add(part("style", "").say(sheet));
        }
        let told = |part: Part<N>| part.set("role", "img").set("aria-label", "Loading").set("aria-busy", "true").main();
        if !self.captioned() {
            return told(disc);
        }
        let line = |size: &str| part("span", cx(&["block rounded-full", size, bone]));
        told(part("span", self.around(false)).add(disc).add(part("span", "grid gap-1.5").add(line("h-3 w-24")).add(line("h-2.5 w-16"))))
    }

    fn around(&self, tappable: bool) -> String {
        let look = &self.look;
        let below = look.has("below");
        crate::tw(
            &cx(&[
                "group/av inline-flex min-w-0 max-w-full align-middle",
                if below { "flex-col items-center text-center" } else { "items-center text-left" },
                if below { look.pick(["gap-1.5", "gap-1.5", "gap-2", "gap-2.5", "gap-3"]) } else { look.pick(["gap-2", "gap-2.5", "gap-3", "gap-3.5", "gap-4"]) },
                if tappable { "cursor-pointer appearance-none rounded-xl active:scale-[.98] motion-reduce:active:scale-100" } else { "" },
                if tappable { FOCUS_RING } else { "" },
                if tappable { self.tone().focus } else { "" },
                if tappable { "focus-visible:outline-offset-4" } else { "" },
            ]),
            self.caption_class.as_deref(),
        )
    }

    fn words(&self, linked: bool) -> Part<N> {
        let below = self.look.has("below");
        let big = self.unit() >= 80.0;
        let first = if big { "text-xl" } else { self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"]) };
        let second = if big { "text-base" } else { self.look.pick(["text-[0.6875rem]", "text-xs", "text-[0.8125rem]", "text-sm", "text-base"]) };
        let name = part("span", cx(&["flex min-w-0 items-center gap-1 font-semibold leading-tight text-stone-900 dark:text-white", if below { "justify-center" } else { "" }, first]))
            .add(part("span", cx(&["truncate", if linked { "decoration-current/40 underline-offset-2 group-hover/av:underline" } else { "" }])).say(self.known()))
            .all(self.tick("size-[1.05em]"));
        let room = match below {
            true if self.frame.as_deref().is_some_and(|frame| frame.trim() == "laurel") => "mt-2",
            false if self.on("typing") => "ml-2",
            _ => "",
        };
        let mut words = part("span", cx(&["grid min-w-0 gap-0.5", if below { "-mx-2 w-0 min-w-[calc(100%+1rem)]" } else { "" }, room])).add(name);
        if let Some(text) = self.text.clone() {
            words = words.add(part("span", cx(&["truncate leading-tight", MUTED, second])).say(text));
        }
        let mut facts: Vec<String> = self.says().into_iter().collect();
        facts.extend(self.facts());
        if !facts.is_empty() {
            words = words.add(part("span", "sr-only").say(facts.join(", ")));
        }
        words
    }

    fn sheet(&mut self) -> Part<N> {
        let above = self.look.has("above");
        let copy: Avatar<N> = Avatar {
            look: Look { size: Size::Lg, color: Some(self.color()), variant: self.look.variant, radius: self.look.radius, words: self.look.words.iter().copied().filter(|word| shape::SHAPES.iter().any(|shape| shape.name == *word)).collect(), class: Some("ring-4 ring-white dark:ring-stone-900".into()), ..Look::default() },
            name: self.name.clone(),
            src: self.src.clone(),
            icon: self.icon.clone(),
            art: self.art.clone(),
            emoji: self.emoji.clone(),
            initials: self.initials.clone(),
            position: self.position.clone(),
            shape: self.shape.clone(),
            px: Some(56.0),
            ..Avatar::default()
        };
        let mut copy = copy;
        let picture = copy.core("span", true, None);
        let place = if above {
            "bottom-full left-1/2 mb-2.5 origin-bottom -translate-x-1/2 supports-[anchor-scope:all]:fixed supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:translate-x-0 supports-[anchor-scope:all]:[position-area:top] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block]"
        } else {
            "left-1/2 top-full mt-2.5 origin-top -translate-x-1/2 supports-[anchor-scope:all]:fixed supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:translate-x-0 supports-[anchor-scope:all]:[position-area:bottom] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block]"
        };
        let class = crate::tw(
            &cx(&[
                "invisible absolute z-50 isolate block w-72 max-w-[calc(100vw-1rem)] scale-95 rounded-2xl border bg-white text-left text-sm font-normal leading-normal text-stone-600 opacity-0 shadow-[0_24px_60px_-20px_rgba(0,0,0,0.35)] transition-[opacity,scale,visibility] duration-200 ease-out [position-anchor:--ot-av] before:absolute before:-inset-3 before:-z-10 before:content-[''] group-hover/card:visible group-hover/card:scale-100 group-hover/card:opacity-100 group-hover/card:delay-150 group-has-[:focus-visible]/card:visible group-has-[:focus-visible]/card:scale-100 group-has-[:focus-visible]/card:opacity-100 pointer-coarse:group-focus-within/card:visible pointer-coarse:group-focus-within/card:scale-100 pointer-coarse:group-focus-within/card:opacity-100 motion-reduce:transition-none dark:bg-stone-900 dark:text-stone-300 dark:shadow-[0_24px_60px_-20px_rgba(0,0,0,0.9)]",
                BORDER,
                place,
            ]),
            self.card_class.as_deref(),
        );
        let name = part("span", "mt-2.5 flex min-w-0 items-center gap-1 text-base font-semibold leading-tight text-stone-950 dark:text-white").add(part("span", "truncate").say(self.known())).all(self.tick("size-4"));
        let mut body = part("span", "-mt-8 block px-4 pb-4").add(picture).add(name);
        if let Some(text) = self.text.clone() {
            body = body.add(part("span", cx(&["mt-0.5 block truncate text-[0.8125rem]", MUTED])).say(text));
        }
        if let Some(bio) = self.bio.clone() {
            body = body.add(part("span", "mt-2.5 block text-[0.8125rem] leading-5").say(bio));
        }
        let row = "mt-2 flex items-center gap-2 text-[0.8125rem]";
        if let (Some(state), Some(say)) = (self.state(), self.says()) {
            body = body.add(part("span", row).add(draw(&cx(&["inline-flex w-3.5 justify-center [&>svg]:size-2.5!", hue(state.color)]), state.svg())).add(part("span", "").say(say)));
        }
        if let Some(time) = self.time.clone() {
            body = body.add(part("span", row).add(draw(&cx(&["inline-flex w-3.5 justify-center [&>svg]:size-3.5!", MUTED]), CLOCK)).add(part("span", "").say(time)));
        }
        let kids = std::mem::take(&mut self.kids);
        if !kids.is_empty() {
            body = body.add(part("span", "mt-3.5 flex flex-wrap gap-2").all(kids.into_iter().map(Kid::Own)));
        }
        let cover = part("span", cx(&["block h-14 rounded-t-[.9375rem] opacity-80", &calm(self.tone().gradient)])).set("aria-hidden", "true");
        part("span", class).set("role", "group").set("aria-label", format!("About {}", self.known())).add(cover).add(body)
    }

    pub fn view(&mut self) -> Part<N> {
        if self.on("loading") {
            return self.bones();
        }
        self.src = self.src.take().filter(|src| !src.trim().is_empty());
        let card = self.look.has("card");
        let off = self.on("disabled");
        let tag = match self.href.as_deref() {
            Some(_) if !off => "a",
            None if self.look.has("pressed") || (card && !off) => "button",
            _ => "span",
        };
        let id = self.look.id.take();
        let whole = if self.captioned() {
            let words = self.words(tag == "a");
            let picture = self.core("span", true, None);
            let around = part(tag, self.around(tag != "span" && !off));
            let around = match tag {
                "a" => around.put("href", self.href.clone()),
                "button" => around.set("type", "button").when(off, "disabled", ""),
                _ => around,
            };
            around.add(picture).add(words)
        } else {
            self.core(tag, false, None)
        };
        let whole = whole.put("id", id).main();
        if !card {
            return whole;
        }
        part("span", "group/card relative inline-flex max-w-full align-middle [anchor-name:--ot-av] [anchor-scope:--ot-av]").add(whole).add(self.sheet())
    }

    pub fn editor(&mut self, id: &str, mood: &Mood) -> Part<N> {
        if let Some(picture) = &mood.picture {
            self.src = Some(picture.clone());
        }
        self.src = self.src.take().filter(|src| !src.trim().is_empty());
        if self.on("loading") || self.edit == Some(false) {
            return self.view();
        }
        let who = self.known();
        let words = self.captioned().then(|| self.words(false));
        let around = self.around(false);
        self.look.words.retain(|word| !matches!(*word, "caption" | "below" | "card" | "tip"));
        self.tip = None;
        let label = if who.is_empty() { "Choose a picture".to_string() } else { format!("Choose a picture for {who}") };
        let input = part("input", "sr-only")
            .set("type", "file")
            .set("id", id)
            .set("accept", "image/*")
            .set("aria-label", label)
            .put("name", self.field.clone())
            .when(self.on("disabled"), "disabled", "");
        let mut root = self.core("span", false, Some((id, mood))).set("id", format!("{id}-box")).main().add(input);
        root = root.add(part("span", "sr-only").set("role", "status").say(if mood.error.is_empty() { mood.said.clone() } else { mood.error.clone() }));
        if !mood.error.is_empty() {
            root = root.add(part("span", cx(&["absolute left-1/2 top-full z-10 mt-2 w-max max-w-44 -translate-x-1/2 rounded-lg bg-red-600 px-2.5 py-1.5 text-center text-xs font-medium normal-case leading-tight text-white shadow-lg", POP])).set("aria-hidden", "true").key(mood.error.clone()).say(mood.error.clone()));
        }
        match words {
            Some(words) => part("span", around).add(root).add(words),
            None => root,
        }
    }
}

impl<N> Part<N> {
    fn main(mut self) -> Self {
        self.main = true;
        self
    }
}

#[macro_export]
macro_rules! avatar {
    (@view $p:ident [$($a:tt)*] [] []) => { $crate::__avatar!($p [$($a)*]) };
    (@view $p:ident $a:tt [] [menu]) => { $crate::__avatar_menu!($p $a) };
    (@view $p:ident $a:tt [$($b:expr)?] [$($o:tt)*]) => { $crate::__avatar_edit!($p $a [$($b)?]) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start avatar Avatar; name: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start avatar Avatar; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __avatar_node {
    ($part:expr, $own:expr, |$slot:ident: $Slot:ty| $run:expr, $given:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, own: &[::otttter::Attr], $slot: &$Slot) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, _) in part.acts {
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler($run) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, own, $slot),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, own.to_vec());
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        __node($part, $own, $given)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __avatar {
    ($p:ident [$($a:tt)*]) => {{
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        if __own.iter().any(|__attr| __attr.name == "click") {
            $p.press();
        }
        $crate::__avatar_node!($p.view(), &__own, |__none: ()| ::otttter::EventHandler::new(|_: ::otttter::Event| ()), &())
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __avatar_menu {
    ($p:ident [$($a:tt)*]) => {{
        $p.press();
        let __items = $p.menu.take().unwrap_or_default();
        let __name = $p.name_text();
        let __face = $crate::__avatar!($p [$($a)*]);
        $crate::dropdown!(trigger: __face, label: __name, { __items })
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __avatar_edit {
    ($p:ident [$($a:tt)*] [$($b:expr)?]) => {{
        #[derive(Default)]
        struct __Slot {
            watch: ::core::cell::Cell<::core::option::Option<files::Handle>>,
            tell: ::core::cell::RefCell<::core::option::Option<::std::rc::Rc<dyn ::core::ops::Fn(::std::string::String)>>>,
        }
        type __Shared = (::std::rc::Rc<__Slot>, State<$crate::kit::face::Mood>, ::std::string::String);
        fn __show(shared: &__Shared, picture: ::std::string::String, said: &str) {
            shared.1.set($crate::kit::face::Mood { picture: ::core::option::Option::Some(picture.clone()), said: said.into(), ..::core::default::Default::default() });
            let __tell = shared.0.tell.borrow().clone();
            if let ::core::option::Option::Some(__tell) = __tell {
                __tell(picture);
            }
        }
        fn __drop(shared: &__Shared) {
            if let ::core::option::Option::Some(__watch) = shared.0.watch.get() {
                files::keep(__watch, &shared.2, &[]);
            }
            __show(shared, ::std::string::String::new(), "Picture removed");
        }
        fn __hear(shared: &__Shared, seen: files::Seen, most: ::core::option::Option<$crate::kit::drop::Weight>) {
            let (__slot, __mood, __id) = shared;
            let __now = __mood.get();
            match seen {
                files::Seen::Over(_) => __mood.set($crate::kit::face::Mood { over: true, ..__now }),
                files::Seen::Out | files::Seen::Nothing => __mood.set($crate::kit::face::Mood { over: false, ..__now }),
                files::Seen::Reset => __mood.set(::core::default::Default::default()),
                files::Seen::Added(__files) => {
                    let (::core::option::Option::Some(__file), ::core::option::Option::Some(__watch)) = (__files.into_iter().last(), __slot.watch.get()) else { return };
                    if let ::core::option::Option::Some(__why) = $crate::kit::face::refuse(&__file.mime, __file.size, most) {
                        files::keep(__watch, __id, &[]);
                        __mood.set($crate::kit::face::Mood { over: false, busy: false, error: __why, ..__now });
                        return;
                    }
                    __mood.set($crate::kit::face::Mood { over: false, busy: true, error: ::std::string::String::new(), ..__now });
                    files::keep(__watch, __id, &[__file.id]);
                    let __later = __shared(shared);
                    files::look(__watch, __file.id, 640, move |__peek| if __peek.image.is_empty() {
                        let __now = __later.1.get();
                        __later.1.set($crate::kit::face::Mood { busy: false, error: "This picture cannot be opened".into(), ..__now });
                    } else {
                        __show(&__later, __peek.image, "New picture chosen");
                    });
                }
            }
        }
        fn __shared(shared: &__Shared) -> __Shared {
            (::std::rc::Rc::clone(&shared.0), shared.1, shared.2.clone())
        }
        fn __draw(mut p: $crate::kit::Avatar<Node>, bound: ::core::option::Option<(::std::string::String, ::std::rc::Rc<dyn ::core::ops::Fn(::std::string::String)>)>, own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood = state($crate::kit::face::Mood::default());
            let __slot = keep(::std::rc::Rc::<__Slot>::default()).get();
            let __id: ::std::string::String = p.look.id.take().unwrap_or_else(|| ::std::format!("face-{__uid}"));
            let __told = p.change.take();
            let mut __now = __mood.get();
            let __write = bound.map(|(__value, __write)| {
                __now.picture = ::core::option::Option::Some(__value);
                __write
            });
            *__slot.tell.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(move |__new: ::std::string::String| {
                if let ::core::option::Option::Some(__write) = &__write {
                    __write(__new.clone());
                }
                if let ::core::option::Option::Some(__told) = &__told {
                    __told(__new);
                }
            }));
            let __most = p.max_size;
            let __all: __Shared = (__slot, __mood, __id.clone());
            let __mine = __shared(&__all);
            effect_with_cleanup(__id.clone(), move || {
                let __heard = __shared(&__mine);
                let __handle = files::watch(&__mine.2, files::Ways::default(), move |__seen| __hear(&__heard, __seen, __most));
                __mine.0.watch.set(::core::option::Option::Some(__handle));
                move || {
                    __mine.0.watch.set(::core::option::Option::None);
                    __handle.stop();
                }
            });
            $crate::__avatar_node!(p.editor(&__id, &__now), &own, |__run: __Shared| { let __run = __shared(__run); ::otttter::EventHandler::new(move |_: ::otttter::Event| __drop(&__run)) }, &__all)
        }
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __bound: ::core::option::Option<(::std::string::String, ::std::rc::Rc<dyn ::core::ops::Fn(::std::string::String)>)> = $crate::__avatar_bind!($($b)?);
        __draw($p, __bound, __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __avatar_bind {
    () => { ::core::option::Option::None };
    ($b:expr) => {{
        let __bound = $b;
        ::core::option::Option::Some((__bound.get(), ::std::rc::Rc::new(move |__new: ::std::string::String| __bound.set(__new))))
    }};
}
