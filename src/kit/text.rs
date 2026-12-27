use crate::{Color, Num};

pub const MARQUEE_CSS: &str = "@keyframes ot-marquee{from{transform:translate3d(0,0,0)}to{transform:translate3d(-50%,0,0)}}";
pub const GRADIENT_DEFAULT: &str = "bg-gradient-to-r from-orange-500 to-amber-400 bg-clip-text text-transparent dark:from-orange-400 dark:to-amber-300";

pub fn level_of(level: Option<Num>, usual: u8) -> u8 {
    level.map_or(usual, |level| level.get().round().clamp(1.0, 6.0) as u8)
}

#[doc(hidden)]
#[macro_export]
macro_rules! __titled {
    ($p:ident $usual:expr; $($t:tt)*) => {
        match $crate::kit::text::level_of($p.level, $usual) {
            1 => h1![$($t)*],
            3 => h3![$($t)*],
            4 => h4![$($t)*],
            5 => h5![$($t)*],
            6 => h6![$($t)*],
            _ => h2![$($t)*],
        }
    };
}

pub(crate) fn cursor(color: Color) -> &'static str {
    match color {
        Color::Default => "after:bg-current",
        Color::Primary | Color::Orange => "after:bg-orange-500",
        Color::Secondary | Color::Violet => "after:bg-violet-500",
        Color::Success | Color::Emerald => "after:bg-emerald-500",
        Color::Warning | Color::Amber => "after:bg-amber-500",
        Color::Danger | Color::Red => "after:bg-red-500",
        Color::Info | Color::Sky => "after:bg-sky-500",
        Color::Slate => "after:bg-slate-500",
        Color::Gray => "after:bg-gray-500",
        Color::Zinc => "after:bg-zinc-500",
        Color::Neutral => "after:bg-neutral-500",
        Color::Stone => "after:bg-stone-500",
        Color::Yellow => "after:bg-yellow-500",
        Color::Lime => "after:bg-lime-500",
        Color::Green => "after:bg-green-500",
        Color::Teal => "after:bg-teal-500",
        Color::Cyan => "after:bg-cyan-500",
        Color::Blue => "after:bg-blue-500",
        Color::Indigo => "after:bg-indigo-500",
        Color::Purple => "after:bg-purple-500",
        Color::Fuchsia => "after:bg-fuchsia-500",
        Color::Pink => "after:bg-pink-500",
        Color::Rose => "after:bg-rose-500",
    }
}
