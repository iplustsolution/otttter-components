use crate::palette::{self, Tone};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Color {
    #[default]
    Default,
    Primary,
    Secondary,
    Success,
    Warning,
    Danger,
    Info,
    Slate,
    Gray,
    Zinc,
    Neutral,
    Stone,
    Red,
    Orange,
    Amber,
    Yellow,
    Lime,
    Green,
    Emerald,
    Teal,
    Cyan,
    Sky,
    Blue,
    Indigo,
    Violet,
    Purple,
    Fuchsia,
    Pink,
    Rose,
}

impl Color {
    pub const ALL: [Color; 29] = [
        Color::Default,
        Color::Primary,
        Color::Secondary,
        Color::Success,
        Color::Warning,
        Color::Danger,
        Color::Info,
        Color::Slate,
        Color::Gray,
        Color::Zinc,
        Color::Neutral,
        Color::Stone,
        Color::Red,
        Color::Orange,
        Color::Amber,
        Color::Yellow,
        Color::Lime,
        Color::Green,
        Color::Emerald,
        Color::Teal,
        Color::Cyan,
        Color::Sky,
        Color::Blue,
        Color::Indigo,
        Color::Violet,
        Color::Purple,
        Color::Fuchsia,
        Color::Pink,
        Color::Rose,
    ];

    pub fn tone(self) -> &'static Tone {
        match self {
            Color::Default => &palette::INK,
            Color::Primary | Color::Orange => &palette::ORANGE,
            Color::Secondary | Color::Violet => &palette::VIOLET,
            Color::Success | Color::Emerald => &palette::EMERALD,
            Color::Warning | Color::Amber => &palette::AMBER,
            Color::Danger | Color::Red => &palette::RED,
            Color::Info | Color::Sky => &palette::SKY,
            Color::Slate => &palette::SLATE,
            Color::Gray => &palette::GRAY,
            Color::Zinc => &palette::ZINC,
            Color::Neutral => &palette::NEUTRAL,
            Color::Stone => &palette::STONE,
            Color::Yellow => &palette::YELLOW,
            Color::Lime => &palette::LIME,
            Color::Green => &palette::GREEN,
            Color::Teal => &palette::TEAL,
            Color::Cyan => &palette::CYAN,
            Color::Blue => &palette::BLUE,
            Color::Indigo => &palette::INDIGO,
            Color::Purple => &palette::PURPLE,
            Color::Fuchsia => &palette::FUCHSIA,
            Color::Pink => &palette::PINK,
            Color::Rose => &palette::ROSE,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Color::Default => "default",
            Color::Primary => "primary",
            Color::Secondary => "secondary",
            Color::Success => "success",
            Color::Warning => "warning",
            Color::Danger => "danger",
            Color::Info => "info",
            Color::Slate => "slate",
            Color::Gray => "gray",
            Color::Zinc => "zinc",
            Color::Neutral => "neutral",
            Color::Stone => "stone",
            Color::Red => "red",
            Color::Orange => "orange",
            Color::Amber => "amber",
            Color::Yellow => "yellow",
            Color::Lime => "lime",
            Color::Green => "green",
            Color::Emerald => "emerald",
            Color::Teal => "teal",
            Color::Cyan => "cyan",
            Color::Sky => "sky",
            Color::Blue => "blue",
            Color::Indigo => "indigo",
            Color::Violet => "violet",
            Color::Purple => "purple",
            Color::Fuchsia => "fuchsia",
            Color::Pink => "pink",
            Color::Rose => "rose",
        }
    }

    pub fn from_text(text: &str) -> Color {
        const LIVELY: [Color; 12] = [
            Color::Orange,
            Color::Amber,
            Color::Lime,
            Color::Emerald,
            Color::Teal,
            Color::Cyan,
            Color::Sky,
            Color::Blue,
            Color::Indigo,
            Color::Violet,
            Color::Fuchsia,
            Color::Rose,
        ];
        LIVELY[(hash(text) % LIVELY.len() as u32) as usize]
    }
}

impl From<&str> for Color {
    fn from(name: &str) -> Color {
        let name = name.trim().to_ascii_lowercase();
        match name.as_str() {
            "error" | "destructive" => Color::Danger,
            "ok" | "positive" => Color::Success,
            "grey" => Color::Gray,
            "brand" | "accent" => Color::Primary,
            _ => Color::ALL.iter().copied().find(|color| color.name() == name).unwrap_or_default(),
        }
    }
}

impl From<String> for Color {
    fn from(name: String) -> Color {
        Color::from(name.as_str())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Size {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl Size {
    pub const ALL: [Size; 5] = [Size::Xs, Size::Sm, Size::Md, Size::Lg, Size::Xl];

    pub fn pick<T: Copy>(self, choices: [T; 5]) -> T {
        choices[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.pick(["xs", "sm", "md", "lg", "xl"])
    }
}

impl From<&str> for Size {
    fn from(name: &str) -> Size {
        match name.trim().to_ascii_lowercase().as_str() {
            "xs" | "tiny" => Size::Xs,
            "sm" | "small" => Size::Sm,
            "lg" | "large" => Size::Lg,
            "xl" | "huge" => Size::Xl,
            _ => Size::Md,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Radius {
    None,
    Sm,
    Md,
    Lg,
    Xl,
    Full,
}

impl Radius {
    pub const ALL: [Radius; 6] = [Radius::None, Radius::Sm, Radius::Md, Radius::Lg, Radius::Xl, Radius::Full];

    pub fn pick<T: Copy>(self, choices: [T; 6]) -> T {
        choices[self as usize]
    }

    pub fn class(self) -> &'static str {
        self.pick(["rounded-none", "rounded-md", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-full"])
    }

    pub fn name(self) -> &'static str {
        self.pick(["none", "sm", "md", "lg", "xl", "full"])
    }
}

impl From<&str> for Radius {
    fn from(name: &str) -> Radius {
        match name.trim().to_ascii_lowercase().as_str() {
            "none" | "square" | "0" => Radius::None,
            "sm" | "small" => Radius::Sm,
            "md" => Radius::Md,
            "xl" => Radius::Xl,
            "full" | "pill" | "round" | "circle" => Radius::Full,
            _ => Radius::Lg,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    #[default]
    Solid,
    Soft,
    Outline,
    Ghost,
    Link,
    Gradient,
    Glow,
    Glass,
    Raised,
    Dashed,
    Shadow,
}

impl Variant {
    pub const ALL: [Variant; 11] = [
        Variant::Solid,
        Variant::Soft,
        Variant::Outline,
        Variant::Ghost,
        Variant::Link,
        Variant::Gradient,
        Variant::Glow,
        Variant::Glass,
        Variant::Raised,
        Variant::Dashed,
        Variant::Shadow,
    ];

    pub fn paint(self, tone: &Tone) -> String {
        match self {
            Variant::Solid => tone.solid.to_string(),
            Variant::Soft => tone.soft.to_string(),
            Variant::Outline => tone.outline.to_string(),
            Variant::Ghost => tone.ghost.to_string(),
            Variant::Link => tone.link.to_string(),
            Variant::Gradient => format!("{} shadow-md {}", tone.gradient, tone.shadow),
            Variant::Glow => format!("{} {}", tone.solid, tone.glow),
            Variant::Glass => tone.glass.to_string(),
            Variant::Raised => format!("{} {RAISED}", tone.solid),
            Variant::Dashed => format!("{} border-dashed", tone.outline),
            Variant::Shadow => format!("{} shadow-lg shadow-stone-900/25 hover:shadow-xl dark:shadow-black/50", tone.solid),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Variant::Solid => "solid",
            Variant::Soft => "soft",
            Variant::Outline => "outline",
            Variant::Ghost => "ghost",
            Variant::Link => "link",
            Variant::Gradient => "gradient",
            Variant::Glow => "glow",
            Variant::Glass => "glass",
            Variant::Raised => "raised",
            Variant::Dashed => "dashed",
            Variant::Shadow => "shadow",
        }
    }
}

const RAISED: &str = "shadow-[inset_0_-3px_0_rgba(0,0,0,0.22),0_1px_2px_rgba(0,0,0,0.18)] active:translate-y-px active:shadow-[inset_0_-1px_0_rgba(0,0,0,0.22)]";

impl From<&str> for Variant {
    fn from(name: &str) -> Variant {
        let name = name.trim().to_ascii_lowercase();
        match name.as_str() {
            "flat" | "light" | "tint" => Variant::Soft,
            "bordered" | "border" => Variant::Outline,
            "text" | "plain" => Variant::Ghost,
            "frosted" => Variant::Glass,
            "3d" | "pressable" => Variant::Raised,
            "elevated" => Variant::Shadow,
            _ => Variant::ALL.iter().copied().find(|variant| variant.name() == name).unwrap_or_default(),
        }
    }
}

impl Color {
    pub const fn parse(word: &str) -> Option<Color> {
        let mut i = 0;
        while i < COLOR_WORDS.len() {
            if same(COLOR_WORDS[i].0, word) {
                return Some(COLOR_WORDS[i].1);
            }
            i += 1;
        }
        None
    }
}

const COLOR_WORDS: [(&str, Color); 34] = [
    ("default", Color::Default), ("ink", Color::Default), ("primary", Color::Primary), ("brand", Color::Primary), ("secondary", Color::Secondary),
    ("success", Color::Success), ("warning", Color::Warning), ("danger", Color::Danger), ("error", Color::Danger), ("info", Color::Info),
    ("slate", Color::Slate), ("gray", Color::Gray), ("grey", Color::Gray), ("zinc", Color::Zinc), ("neutral", Color::Neutral), ("stone", Color::Stone),
    ("red", Color::Red), ("orange", Color::Orange), ("amber", Color::Amber), ("yellow", Color::Yellow), ("lime", Color::Lime), ("green", Color::Green),
    ("emerald", Color::Emerald), ("teal", Color::Teal), ("cyan", Color::Cyan), ("sky", Color::Sky), ("blue", Color::Blue), ("indigo", Color::Indigo),
    ("violet", Color::Violet), ("purple", Color::Purple), ("fuchsia", Color::Fuchsia), ("pink", Color::Pink), ("rose", Color::Rose), ("accent", Color::Primary),
];

impl Variant {
    pub const fn parse(word: &str) -> Option<Variant> {
        let mut i = 0;
        while i < VARIANT_WORDS.len() {
            if same(VARIANT_WORDS[i].0, word) {
                return Some(VARIANT_WORDS[i].1);
            }
            i += 1;
        }
        None
    }
}

const VARIANT_WORDS: [(&str, Variant); 13] = [
    ("solid", Variant::Solid), ("soft", Variant::Soft), ("outline", Variant::Outline), ("ghost", Variant::Ghost), ("link", Variant::Link),
    ("gradient", Variant::Gradient), ("glow", Variant::Glow), ("glass", Variant::Glass), ("raised", Variant::Raised), ("dashed", Variant::Dashed),
    ("shadow", Variant::Shadow), ("flat", Variant::Soft), ("bordered", Variant::Outline),
];

impl Size {
    pub const fn parse(word: &str) -> Option<Size> {
        if same(word, "xs") { Some(Size::Xs) } else if same(word, "sm") { Some(Size::Sm) } else if same(word, "md") { Some(Size::Md) } else if same(word, "lg") { Some(Size::Lg) } else if same(word, "xl") { Some(Size::Xl) } else { None }
    }
}

impl From<String> for Size {
    fn from(name: String) -> Size {
        Size::from(name.as_str())
    }
}

impl Radius {
    pub const fn parse(word: &str) -> Option<Radius> {
        if same(word, "square") || same(word, "sharp") { Some(Radius::None) } else if same(word, "rounded") { Some(Radius::Xl) } else if same(word, "pill") || same(word, "round") { Some(Radius::Full) } else { None }
    }
}

impl From<String> for Radius {
    fn from(name: String) -> Radius {
        Radius::from(name.as_str())
    }
}

impl From<String> for Variant {
    fn from(name: String) -> Variant {
        Variant::from(name.as_str())
    }
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

pub const fn common(word: &str) -> bool {
    Color::parse(word).is_some() || Variant::parse(word).is_some() || Size::parse(word).is_some() || Radius::parse(word).is_some()
}

#[doc(hidden)]
pub const fn must(extra: &[&str], word: &str) {
    if common(word) {
        return;
    }
    let mut i = 0;
    while i < extra.len() {
        if same(extra[i], word) {
            return;
        }
        i += 1;
    }
    panic!("this bare word is not a style this component takes. Bare words are styles (red, outline, lg, pill…); write a variable as `{{name}}` or `label: name`");
}

pub type Told = std::rc::Rc<dyn Fn(&str)>;

#[derive(Clone, Default)]
pub struct Also(pub Option<Told>);

impl std::fmt::Debug for Also {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Also").field(&self.0.is_some()).finish()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Look {
    pub also: Also,
    pub color: Option<Color>,
    pub variant: Option<Variant>,
    pub size: Size,
    pub sized: bool,
    pub radius: Option<Radius>,
    pub words: Vec<&'static str>,
    pub class: Option<String>,
    pub id: Option<String>,
}

impl Look {
    pub fn set_in(&mut self, word: &'static str, own: &[&str]) {
        if own.contains(&word) {
            self.words.push(word);
        } else {
            self.set(word);
        }
    }

    pub fn set(&mut self, word: &'static str) {
        if let Some(color) = Color::parse(word) {
            self.color = Some(color);
        } else if let Some(variant) = Variant::parse(word) {
            self.variant = Some(variant);
        } else if let Some(size) = Size::parse(word) {
            self.size = size;
            self.sized = true;
        } else if let Some(radius) = Radius::parse(word) {
            self.radius = Some(radius);
        } else {
            self.words.push(word);
        }
    }

    pub fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    pub fn color_or(&self, default: Color) -> Color {
        self.color.unwrap_or(default)
    }

    pub fn tone(&self) -> &'static Tone {
        self.color.unwrap_or_default().tone()
    }

    pub fn tone_or(&self, default: Color) -> &'static Tone {
        self.color_or(default).tone()
    }

    pub fn variant_or(&self, default: Variant) -> Variant {
        self.variant.unwrap_or(default)
    }

    pub fn radius_or(&self, default: Radius) -> Radius {
        self.radius.unwrap_or(default)
    }

    pub fn pick<T: Copy>(&self, choices: [T; 5]) -> T {
        self.size.pick(choices)
    }

    pub fn finish(&self, base: &str) -> String {
        crate::tw(base, self.class.as_deref())
    }

    pub fn id_with(&self, prefix: &str, uid: &str) -> String {
        self.id.clone().unwrap_or_else(|| format!("{prefix}-{uid}"))
    }

    pub fn id_or(&self, prefix: &str, seed: &str) -> String {
        self.id.clone().unwrap_or_else(|| format!("{prefix}-{}", short_hash(seed)))
    }
}

pub fn hash(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

pub fn short_hash(text: &str) -> String {
    let mut value = hash(text);
    let mut out = String::new();
    while value > 0 || out.is_empty() {
        let digit = (value % 36) as u8;
        out.push(char::from(if digit < 10 { b'0' + digit } else { b'a' + digit - 10 }));
        value /= 36;
    }
    out
}

pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|word| word.chars().find(|c| c.is_alphanumeric())).take(2).flat_map(char::to_uppercase).collect()
}

pub const fn both<const N: usize>(first: &[&'static str], second: &[&'static str]) -> [&'static str; N] {
    let mut all = [""; N];
    let mut at = 0;
    while at < N {
        all[at] = if at < first.len() { first[at] } else { second[at - first.len()] };
        at += 1;
    }
    all
}

pub fn cx(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts.iter().map(|part| part.trim()).filter(|part| !part.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

pub const FOCUS_RING: &str = "focus-visible:outline-2 focus-visible:outline-offset-2";
pub const SURFACE: &str = "bg-white text-stone-900 dark:bg-stone-900 dark:text-stone-100";
pub const BORDER: &str = "border-stone-900/10 dark:border-white/10";
pub const MUTED: &str = "text-stone-500 dark:text-stone-400";

impl Tone {
    pub fn all(&self) -> [&'static str; 34] {
        [self.solid, self.soft, self.outline, self.ghost, self.link, self.gradient, self.glow, self.glass, self.text, self.ink, self.fill, self.fill_soft, self.line, self.line_soft, self.ring, self.focus, self.focus_within, self.accent, self.box_checked, self.peer_solid, self.on_solid, self.on_soft, self.on_text, self.on_line, self.checked_solid, self.checked_soft, self.checked_text, self.checked_line, self.progress, self.stroke, self.svg_fill, self.gradient_text, self.shadow, self.hover_line]
    }
}

impl Color {
    pub fn bank() -> String {
        let mut out: Vec<String> = Vec::new();
        for color in Color::ALL {
            let tone = color.tone();
            out.extend(tone.all().iter().map(|class| class.to_string()));
            out.extend(Variant::ALL.iter().map(|variant| variant.paint(tone)));
            out.push(crate::kit::text::cursor(color).to_string());
        }
        out.extend(Radius::ALL.iter().map(|radius| radius.class().to_string()));
        out.join(" ")
    }
}

pub trait Choose<T> {
    fn choose(self) -> Option<T>;
}

macro_rules! choose {
    ($($ty:ty),*) => {$(
        impl Choose<$ty> for $ty {
            fn choose(self) -> Option<$ty> {
                Some(self)
            }
        }
        impl Choose<$ty> for &str {
            fn choose(self) -> Option<$ty> {
                let name = self.trim();
                (!name.is_empty() && name != "auto").then(|| <$ty>::from(name))
            }
        }
        impl Choose<$ty> for String {
            fn choose(self) -> Option<$ty> {
                Choose::<$ty>::choose(self.as_str())
            }
        }
        impl Choose<$ty> for &String {
            fn choose(self) -> Option<$ty> {
                Choose::<$ty>::choose(self.as_str())
            }
        }
        impl<C: Choose<$ty>> Choose<$ty> for Option<C> {
            fn choose(self) -> Option<$ty> {
                self.and_then(Choose::<$ty>::choose)
            }
        }
    )*};
}
choose!(Color, Variant, Size, Radius);
