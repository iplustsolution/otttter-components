use std::fmt;

use crate::kit::{cx, FOCUS_RING, MUTED};
use crate::{Color, Radius, Visual};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Date {
        let month = month.clamp(1, 12);
        Date { year, month, day: day.clamp(1, days_in_month(year, month)) }
    }

    pub fn parse(text: &str) -> Option<Date> {
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month: u32 = parts.next()?.parse().ok()?;
        let day: u32 = parts.next()?.parse().ok()?;
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)).then_some(Date { year, month, day })
    }

    pub fn parse_month(text: &str) -> Option<i32> {
        let mut parts = text.trim().splitn(3, '-');
        let year: i32 = parts.next()?.parse().ok()?;
        let month: i32 = parts.next()?.parse().ok()?;
        (1..=12).contains(&month).then_some(year * 12 + month - 1)
    }

    pub fn days(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Date { year, month, day }
    }

    pub fn month_start(index: i32) -> Date {
        Date { year: index.div_euclid(12), month: index.rem_euclid(12) as u32 + 1, day: 1 }
    }

    pub fn month_index(self) -> i32 {
        self.year * 12 + self.month as i32 - 1
    }

    pub fn weekday(self) -> u32 {
        (self.days() + 3).rem_euclid(7) as u32
    }

    pub fn weekday_name(self) -> &'static str {
        WEEKDAYS[self.weekday() as usize]
    }

    pub fn month_name(self) -> &'static str {
        MONTHS[(self.month - 1) as usize]
    }

    pub fn add_days(self, days: i64) -> Date {
        Date::from_days(self.days() + days)
    }

    pub fn month_end(self) -> Date {
        Date { day: days_in_month(self.year, self.month), ..self }
    }

    pub fn short(self) -> String {
        format!("{} {} {}", self.day, &self.month_name()[..3], self.year)
    }

    pub fn nice(self) -> String {
        format!("{}, {}", &self.weekday_name()[..3], self.short())
    }

    pub fn long(self) -> String {
        format!("{}, {} {} {}", self.weekday_name(), self.day, self.month_name(), self.year)
    }

    pub fn add_months(self, months: i32) -> Date {
        let start = Date::month_start(self.month_index() + months);
        Date::new(start.year, start.month, self.day)
    }

    pub fn week(self) -> u32 {
        let thursday = self.add_days(3 - i64::from(self.weekday()));
        ((thursday.days() - Date::new(thursday.year, 1, 1).days()) / 7 + 1) as u32
    }

    pub fn resolve(text: &str, today: Option<Date>) -> Option<Date> {
        let text = text.trim();
        if let Some(date) = Date::parse(text) {
            return Some(date);
        }
        let today = today?;
        if text.is_empty() || text == "0" || text.eq_ignore_ascii_case("today") {
            return Some(today);
        }
        let (body, unit) = match text.chars().last()? {
            unit @ ('d' | 'w' | 'm' | 'y') => (&text[..text.len() - 1], unit),
            _ => (text, 'd'),
        };
        let count: i32 = body.trim_start_matches('+').parse().ok()?;
        Some(match unit {
            'w' => today.add_days(i64::from(count) * 7),
            'm' => today.add_months(count),
            'y' => today.add_months(count * 12),
            _ => today.add_days(i64::from(count)),
        })
    }

    pub fn resolve_range(text: &str, today: Option<Date>) -> Option<(Date, Date)> {
        let (from, to) = text.split_once(',')?;
        let (from, to) = (Date::resolve(from, today)?, Date::resolve(to, today)?);
        Some(if from <= to { (from, to) } else { (to, from) })
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[macro_export]
macro_rules! upload {
    (@view $p:ident [$($a:tt)*] [$($b:expr)?] [$($o:tt)*]) => { $crate::__upload!($p [$($b)?] [$($a)*]) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start upload Upload; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start upload Upload; $($t)*) };
}

props! {
    Swatch [
        "disabled", "nohex", "native", "inline", "alpha", "gradient", "sliders", "named", "recent", "saves", "shades", "harmony",
        "undo", "random", "clear", "confirm", "closes", "nocopy", "nocode", "nodropper", "readonly", "required", "loading",
        "haptic", "sound", "glow", "neon", "aurora", "clay", "raised",
    ] {
        label: String,
        value: String,
        presets: Strs,
        hint: String,
        name: String,
        swatch_class: String,
        preset_class: String,
        hex_class: String,
        label_class: String,
        panel_class: String,
        shape: String,
        trigger: String,
        format: String,
        formats: Strs,
        store: String,
        groups: Strs,
        palettes: Strs,
        saved: Strs,
        columns: Num,
        width: Num,
        height: Num,
        contrast: String,
        ratio: Num,
        empty: String,
        remember: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        loading: bool,
        change: Tell,
        done: Tell,
        kept: Listed,
    }
}

use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::picks::Picks;
use crate::Strs;

const SWATCH_SIZE: [&str; 5] = ["size-4", "size-5", "size-6", "size-7", "size-8"];
const SWATCH_BUTTON: [&str; 5] = ["h-8 gap-2 px-2 text-xs", "h-9 gap-2 px-2.5 text-sm", "h-11 gap-2.5 px-3 text-sm", "h-12 gap-3 px-3.5 text-base", "h-14 gap-3 px-4 text-lg"];
const SWATCH_TRIGGER: &str = "inline-flex max-w-full cursor-pointer items-center disabled:cursor-not-allowed disabled:opacity-50 [anchor-name:--ot]";
const PRESET: &str = "relative grid aspect-square w-full cursor-pointer place-items-center rounded-lg transition duration-150 hover:scale-110 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-stone-900 aria-pressed:ring-2 aria-pressed:ring-stone-900 aria-pressed:ring-offset-2 aria-pressed:ring-offset-white dark:focus-visible:outline-white dark:aria-pressed:ring-white dark:aria-pressed:ring-offset-stone-900 [&>svg]:size-full";

impl<N> Swatch<N> {
    pub fn label_classes(&self) -> String {
        crate::tw("text-sm font-medium text-stone-800 dark:text-stone-200", self.label_class.as_deref())
    }

    pub fn trigger_classes(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let dot = self.trigger.as_deref() == Some("dot");
        let size = if dot { "p-1.5" } else { self.look.pick(SWATCH_BUTTON) };
        cx(&[SWATCH_TRIGGER, size, self.look.radius_or(if dot { Radius::Full } else { Radius::Lg }).class(), FOCUS_RING, tone.focus])
    }

    pub fn swatch_classes(&self) -> String {
        let round = self.look.radius_or(Radius::Full).pick(["rounded-none", "rounded-[0.2rem]", "rounded-[0.25rem]", "rounded-[0.3rem]", "rounded-[0.4rem]", "rounded-full"]);
        crate::tw(&cx(&["shrink-0", self.look.pick(SWATCH_SIZE), round]), self.swatch_class.as_deref())
    }

    pub fn preset_classes(&self) -> String {
        crate::tw(PRESET, self.preset_class.as_deref())
    }

    pub fn hex_classes(&self) -> String {
        crate::tw(&cx(&["min-w-[4.5rem] text-left font-mono tabular-nums", MUTED]), self.hex_class.as_deref())
    }

    pub fn panel_classes(&self) -> String {
        crate::tw(&cx(&["ot-co-panel", crate::kit::form::POP_CARD, crate::kit::form::POP_SURFACE, "w-max p-3"]), self.panel_class.as_deref())
    }
}

#[macro_export]
macro_rules! swatch {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __color: State<::std::string::String> = $b;
        $crate::__swatch!($p __color [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __color: State<::std::string::String> = state($crate::kit::color::first(&$p));
        $crate::__swatch!($p __color [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start swatch Swatch; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start swatch Swatch; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __swatch {
    ($p:ident $color:ident [$($a:tt)*]) => {{
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["input", "change"]);
        $crate::__tick_run!(@with $crate::kit::color::Kit, $crate::kit::Swatch<Node>, $p, move || $color.get(), move |__new: ::std::string::String| {
            $color.set(__new.clone());
            $crate::__pk_fire!(__caught, "input", __new.clone());
            $crate::__pk_fire!(__caught, "change", __new);
        }, __attrs, __swatch_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __swatch_ask {
    ($run:ident $ask:expr) => {
        match $ask {
            ::core::option::Option::Some($crate::kit::tick::Ask::Copy(__text)) => clipboard::write(&__text),
            ::core::option::Option::Some($crate::kit::tick::Ask::Dropper) => {
                let __mine = ::std::rc::Rc::clone($run);
                eye_dropper::pick(move |__picked| {
                    let (__value, __checked) = match __picked {
                        ::core::result::Result::Ok(__code) => (__code, true),
                        ::core::result::Result::Err(__why) => (__why.message, false),
                    };
                    __go(&__mine, &$crate::kit::tick::Act::Color($crate::kit::color::Deed::Dropped), &$crate::kit::tick::Press { value: __value, checked: __checked, ..::core::default::Default::default() });
                });
            }
            _ => {}
        }
    };
}

props! {
    Tags [
        "disabled", "readonly", "required", "optional", "loading", "counter", "only", "exact", "repeat", "loose", "leave", "careful", "pull",
        "editable", "sortable", "sorts", "copy", "clear", "undo", "one_line", "noghost", "each", "auto_tones", "faces",
        "haptic", "sound", "glow", "neon", "aurora", "clay", "raised", "crystal",
    ] {
        label: String,
        kind: String,
        placeholder: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        lock: String,
        min: Num,
        max: Num,
        shortest: Num,
        longest: Num,
        shown: Num,
        find_from: Num,
        value: Strs,
        fixed: Strs,
        suggest: Picks,
        quick: Picks,
        tones: Strs,
        badges: Strs,
        wrong: Strs,
        pending: Strs,
        split: Strs,
        rules: Strs,
        write: String,
        prefix: String,
        suffix: String,
        icon: Visual,
        name: String,
        join: String,
        remember: String,
        hotkey: String,
        place: String,
        animate: String,
        empty: String,
        action: String,
        loading: bool,
        change: Listed,
        added: Tell,
        removed: Tell,
        refused: Tell,
        search: Tell,
        act: Tell,
        check: crate::kit::tick::tag::Judge,
        chip_class: String,
        input_class: String,
        box_class: String,
        label_class: String,
        list_class: String,
    }
}

#[macro_export]
macro_rules! tags {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __list: State<::std::vec::Vec<::std::string::String>> = $b;
        $crate::__tags!($p __list [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __list: State<::std::vec::Vec<::std::string::String>> = state($p.start());
        $crate::__tags!($p __list [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start tags Tags; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start tags Tags; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tags {
    ($p:ident $list:ident [$($a:tt)*]) => {{
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::tag::Kit, $crate::kit::Tags<Node>, $p, move || $list.get(), move |__new| $list.set(__new), __attrs, __tags_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tags_ask {
    ($run:ident $ask:expr) => {
        match $ask {
            ::core::option::Option::Some($crate::kit::tick::Ask::Copy(__text)) => clipboard::write(&__text),
            ::core::option::Option::Some($crate::kit::tick::Ask::Select(__box)) => {
                timer::after(0, move || page::select(&__box));
            }
            _ => {}
        }
    };
}

use crate::Num;

pub fn quick_days() -> [(&'static str, &'static str); 5] {
    [("Today", "0"), ("Tomorrow", "+1"), ("In a week", "+7"), ("In two weeks", "+14"), ("In a month", "+1m")]
}

pub fn quick_ranges(today: Date) -> Vec<(String, Date, Date)> {
    let month = Date::month_start(today.month_index());
    let last = Date::month_start(today.month_index() - 1);
    vec![
        ("Today".into(), today, today),
        ("Last 7 days".into(), today.add_days(-6), today),
        ("Last 30 days".into(), today.add_days(-29), today),
        ("This month".into(), month, month.month_end()),
        ("Last month".into(), last, last.month_end()),
        ("This year".into(), Date::new(today.year, 1, 1), Date::new(today.year, 12, 31)),
    ]
}

pub fn today_iso(browser_ms: f64) -> String {
    let ms = if browser_ms > 0.0 {
        browser_ms
    } else {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|since| since.as_millis() as f64).unwrap_or(0.0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0.0
        }
    };
    if ms <= 0.0 {
        return String::new();
    }
    Date::from_days((ms / 86_400_000.0).floor() as i64).to_string()
}

pub fn local_day(written: &str, browser_ms: f64) -> String {
    Date::parse(written).map_or_else(|| today_iso(browser_ms), |date| date.to_string())
}

#[doc(hidden)]
#[macro_export]
macro_rules! __today {
    ($p:ident) => {
        if $p.today.as_deref().map_or(true, str::is_empty) {
            let __now = time::now();
            $p.today = ::core::option::Option::Some($crate::kit::picker::local_day(&format::date(__now, format::Style::Short, ::core::option::Option::Some("sv-SE")), __now));
        }
    };
}
