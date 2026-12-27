use crate::kit::{cx, MUTED};
use crate::{Color, Variant};

pub const COPY: &str = "group/copy inline-flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-lg opacity-60 transition hover:bg-current/10 hover:opacity-100 data-[on=true]:opacity-100 focus-visible:outline-2 focus-visible:outline-offset-2 [&_svg]:size-4";
pub const COPY_ICON: &str = "inline-flex group-data-[on=true]/copy:hidden";
pub const COPIED_ICON: &str = "hidden text-emerald-500 group-data-[on=true]/copy:inline-flex dark:text-emerald-400";
pub const SR: &str = "sr-only";

pub type Sorted = Option<(usize, bool)>;

const PAGE_ROWS: usize = 100;
pub const MANY_ROWS: usize = 500;
pub const LONG_PAGE: usize = 20;
pub const FOOT: &str = "flex min-w-0 flex-wrap items-center justify-between gap-x-4 gap-y-2";
pub const FOOT_TEXT: &str = "text-xs tabular-nums";
pub const GHOST: &str = "block h-3.5 w-full min-w-16 animate-pulse rounded bg-stone-900/[0.08] motion-reduce:animate-none dark:bg-white/10";

#[derive(Clone, Debug, PartialEq)]
pub struct Turned {
    page: usize,
    query: String,
    sort: Sorted,
}

impl Turned {
    pub fn first(query: &str, sort: Sorted) -> Turned {
        Turned { page: 1, query: query.to_string(), sort }
    }

    pub fn page(&self, query: &str, sort: Sorted, pages: usize) -> usize {
        if self.query == query && self.sort == sort {
            self.page.clamp(1, pages)
        } else {
            1
        }
    }
}

#[derive(Clone)]
pub struct Turn<F> {
    now: Turned,
    go: F,
}

impl<F: Fn(Turned)> Turn<F> {
    pub fn new(page: usize, query: &str, sort: Sorted, go: F) -> Turn<F> {
        Turn { now: Turned { page, ..Turned::first(query, sort) }, go }
    }

    pub fn get(&self) -> usize {
        self.now.page
    }

    pub fn set(&self, page: usize) {
        (self.go)(Turned { page, ..self.now.clone() });
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    pub from: usize,
    pub to: usize,
    pub page: usize,
    pub pages: usize,
    pub cut: bool,
    total: usize,
    per: usize,
}

impl Sheet {
    pub fn new(total: usize, size: Option<usize>, page: usize) -> Sheet {
        let size = size.filter(|size| *size > 0 && total > *size);
        let per = size.unwrap_or(total).max(1);
        let pages = total.div_ceil(per).max(1);
        let page = page.clamp(1, pages);
        let from = (page - 1) * per;
        Sheet { from, to: (from + per).min(total), page, pages, cut: size.is_some(), total, per }
    }

    pub fn has(&self, at: usize) -> bool {
        (self.from..self.to).contains(&at)
    }

    pub fn count(&self) -> Option<usize> {
        self.cut.then_some(self.total)
    }

    pub fn place(&self, at: usize) -> Option<usize> {
        self.cut.then_some(at + 1)
    }

    pub fn jumps(&self) -> bool {
        self.per > LONG_PAGE
    }

    pub fn says(&self, what: &str) -> String {
        format!("{what} {} to {} of {}", self.from + 1, self.to, self.total)
    }
}

pub fn asked(page_size: Option<Num>) -> Option<usize> {
    page_size.map(|size| size.get() as usize).filter(|size| *size > 0)
}

pub fn turned_off(page_size: Option<Num>) -> bool {
    page_size.is_some() && asked(page_size).is_none()
}

pub fn too_many(page_size: Option<Num>, total: usize) -> bool {
    page_size.is_none() && total > MANY_ROWS
}

pub fn far(page_size: Option<Num>, total: usize, class: &'static str) -> &'static str {
    if too_many(page_size, total) {
        class
    } else {
        ""
    }
}

pub fn page_when(page_size: Option<Num>, total: usize, awake: bool) -> Option<usize> {
    asked(page_size).or_else(|| (awake && too_many(page_size, total)).then_some(PAGE_ROWS))
}

#[doc(hidden)]
#[macro_export]
macro_rules! __awake {
    ($later:expr) => {{
        let __later: bool = $later;
        let __awake = ::otttter::keep(false);
        let __nudge = state(0u8);
        ::otttter::effect(__later, move || {
            if !__awake.get() {
                __awake.set(true);
                if __later {
                    __nudge.set(1);
                }
            }
        });
        __awake.get()
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __foot {
    ($p:ident $sheet:ident $now:ident, $class:expr, $top:expr, $what:literal, $label:literal $(, $word:ident)?) => {{
        let __jump: ::core::option::Option<::std::string::String> = $sheet.jumps().then(|| $top);
        let __turn = $crate::kit::data::Turn::new($sheet.page, "", ::core::option::Option::None, move |__next: $crate::kit::data::Turned| {
            $now.set(__next.page("", ::core::option::Option::None, $sheet.pages));
            if let ::core::option::Option::Some(__top) = &__jump {
                page::scroll_into_view(__top, page::Scroll::Instant);
            }
        });
        $sheet.cut.then(|| div![class: $crate::kit::cx(&[$crate::kit::data::FOOT, $class]),
            span![class: $crate::kit::cx(&[$crate::kit::data::FOOT_TEXT, $crate::kit::MUTED]), aria-live: "polite", $sheet.says($what)],
            $crate::pager!(bind: __turn.clone(), pages: $sheet.pages, color: $p.look.color_or($crate::Color::Primary), size: $p.look.size, label: $label $(, $word)?),
        ])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __foot_sample {
    ($p:ident $sheet:ident) => {
        (!$sheet.cut).then(|| span![hidden: true, aria-hidden: "true", span![class: $crate::kit::data::pager_sample(&$p.look)]])
    };
}

pub fn outline(text: &str) -> Vec<(usize, String)> {
    let mut widths: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let label = line.trim();
        if label.is_empty() {
            continue;
        }
        let width: usize = line.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum();
        while widths.last().is_some_and(|last| *last >= width) {
            widths.pop();
        }
        out.push((widths.len(), label.to_string()));
        widths.push(width);
    }
    out
}

pub fn code_paint(look: &crate::Look) -> String {
    match look.variant {
        None | Some(Variant::Solid) | Some(Variant::Shadow) | Some(Variant::Raised) | Some(Variant::Glow) | Some(Variant::Gradient) => {
            String::from("border border-white/10 bg-stone-950 text-stone-100 shadow-[0_24px_60px_-34px_rgba(0,0,0,0.8)] dark:bg-black/40")
        }
        Some(Variant::Glass) => String::from("border border-white/40 bg-white/50 text-stone-800 backdrop-blur-md dark:border-white/10 dark:bg-white/5 dark:text-stone-100"),
        Some(Variant::Soft) => cx(&["border border-transparent text-stone-800 dark:text-stone-100", look.tone().fill_soft]),
        Some(Variant::Dashed) => String::from("border border-dashed border-stone-900/20 bg-stone-50 text-stone-800 dark:border-white/20 dark:bg-stone-900 dark:text-stone-100"),
        Some(_) => String::from("border border-stone-900/10 bg-stone-50 text-stone-800 shadow-xs dark:border-white/10 dark:bg-stone-900 dark:text-stone-100"),
    }
}

pub fn code_accent(look: &crate::Look) -> &'static str {
    match look.color {
        None => "text-orange-500 dark:text-orange-400",
        Some(color) => color.tone().text,
    }
}

pub fn pager_sample(look: &crate::Look) -> String {
    let look = crate::Look { color: Some(look.color_or(Color::Primary)), size: look.size, ..crate::Look::default() };
    let pager = crate::kit::Pager::<()> { look, ..Default::default() };
    cx(&[
        FOOT,
        FOOT_TEXT,
        MUTED,
        &pager.item_classes(),
        pager.gap_class(),
        pager.row_class(),
        "max-w-full hidden items-center gap-1 sm:flex sm:hidden px-2 text-sm font-semibold text-stone-500 dark:text-stone-400 text-stone-950 dark:text-white pr-1 pl-1 sm:inline",
    ])
}

use crate::Num;

pub const LIST_ITEM_FAR: &str = "min-w-0 [content-visibility:auto] [contain-intrinsic-block-size:auto_1.5rem]";
pub const FACT_FAR: &str = "min-w-0 [content-visibility:auto] [contain-intrinsic-block-size:auto_3rem]";
pub const OPTION_FAR: &str = "min-w-0 [content-visibility:auto] [contain-intrinsic-block-size:auto_1.25rem] [overflow-clip-margin:0.5rem]";
pub const CARD_FAR: &str = "min-w-0 [content-visibility:auto] [contain-intrinsic-block-size:auto_4rem] [overflow-clip-margin:0.5rem]";
