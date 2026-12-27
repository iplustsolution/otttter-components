use std::rc::Rc;

use super::{draw, sign, tag, tell, Desk, Hands, One, Part, Run, Selectbox, Sent, Sort, Tag, View};
use crate::kit::entry::Tell;
use crate::kit::field::waits;
use crate::kit::form::{Choice, Visuals};
use crate::kit::numeric::{conversions, rounded};
use crate::kit::picker::{days_in_month, today_iso, Date};
use crate::kit::picks::{is_sum, sum, Picks};
use crate::{icons, Num, Strs, Visual};

pub type Offers = Rc<dyn Fn(String) -> Picks>;

pub fn offers<P: Into<Picks>>(make: impl Fn(String) -> P + 'static) -> Offers {
    Rc::new(move |text| make(text).into())
}

props! {
    Combo [
        "required", "disabled", "readonly", "underline", "autofocus", "loading", "clear", "lock", "undo", "reset",
        "strict", "first", "complete", "quiet", "stay", "tabs", "legend", "hour24",
        "make", "count", "sticky", "fold", "sheet", "fit",
        "float", "notch", "inset", "beside", "hide_label", "optional",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "lift", "appear",
        "raised", "terminal", "holo", "cyber", "clay", "crystal", "orbit",
    ] {
        label: String,
        loading: bool,
        options: Strs,
        values: Strs,
        hints: Strs,
        icons: Visuals,
        groups: Strs,
        items: Picks,
        suggest: Offers,
        kind: String,
        only: Strs,
        domains: Strs,
        every: Num,
        today: String,
        join: String,
        images: Strs,
        badges: Strs,
        details: Strs,
        dots: Strs,
        meters: Strs,
        about: Strs,
        also: Strs,
        off: Strs,
        off_why: Strs,
        recent: Strs,
        starred: Strs,
        remember: String,
        placeholder: String,
        value: String,
        default: String,
        hint: String,
        error: String,
        good: String,
        warn: String,
        missing: String,
        lock: String,
        corner: String,
        icon: Visual,
        prefix: String,
        suffix: String,
        name: String,
        empty: String,
        failed: String,
        find_from: Num,
        wait: Num,
        page_size: Num,
        list: String,
        columns: Num,
        place: String,
        animate: String,
        tall: Num,
        foot: String,
        action: String,
        change: Tell,
        trying: Tell,
        opened: Tell,
        closed: Tell,
        made: Tell,
        search: Tell,
        more: Tell,
        retry: Tell,
        act: Tell,
        input_class: String,
        box_class: String,
        label_class: String,
        panel_class: String,
        option_class: String,
    }
}

pub struct Wires {
    pub write: Tell,
    pub input: Tell,
    pub change: Tell,
    pub keep: Tell,
}

pub struct Pen {
    strict: bool,
    first: bool,
    live: bool,
    quiet: bool,
    stay: bool,
    ghosts: bool,
    tabbed: bool,
    known: Option<One>,
    full: String,
    head: String,
    join: Option<String>,
    name: Option<String>,
    text: String,
    ghost: Option<(usize, String)>,
    tabs: Vec<String>,
    write: Tell,
    input: Tell,
    change: Tell,
}

pub const PARTS: &str = "ot-cb-tabs ot-cb-tab ot-cb-thumb ot-cb-legend ot-cb-key ot-cb-ghost";

pub const SHEET: &str = "@layer components{[data-cb] .ot-sl-box{cursor:text}[data-cb] .ot-sl-box:has(:disabled){cursor:not-allowed}\
.ot-cb-lead{display:contents}.ot-cb-line{position:relative;display:flex;flex:1 1 0%;align-self:stretch;min-width:0}.ot-cb-input{flex:1 1 0%;width:100%;min-width:0;align-self:stretch;background:none;color:var(--sl-ink);font:inherit;outline:none;text-overflow:ellipsis}\
.ot-cb-input::placeholder{color:var(--sl-dim);opacity:1}.ot-cb-input:disabled{cursor:not-allowed}.ot-cb-input[data-hush=true]::placeholder{color:transparent}\
.ot-cb-ghost{position:absolute;inset:0;display:flex;align-items:center;overflow:hidden;white-space:pre;pointer-events:none;color:var(--sl-dim)}.ot-cb-line.pt-4 .ot-cb-ghost{padding-top:inherit}.ot-cb-ghost>:first-child{visibility:hidden}\
.ot-cb-turn{position:relative;z-index:2;place-items:center;justify-content:center;width:1.75rem;height:1.75rem;margin-inline-end:-.35rem;border-radius:.5rem;cursor:pointer}.ot-cb-turn:hover{background:var(--sl-wash);color:var(--sl-ink)}.ot-cb-turn:disabled{cursor:not-allowed;background:none}.ot-cb-turn::before{content:\"\";position:absolute;inset:-.5rem}\
.ot-cb-tabs{position:relative;display:flex;flex:none;gap:.15rem;overflow-x:auto;padding:.45rem .5rem;border-bottom:1px solid var(--sl-line);scrollbar-width:none;anchor-scope:--ot-cb-tab}\
.ot-cb-tab{position:relative;z-index:1;flex:none;min-height:1.75rem;padding:0 .7rem;border-radius:.6rem;font-size:.8125rem;font-weight:550;color:var(--sl-dim);cursor:pointer}.ot-cb-tab:hover{color:var(--sl-ink)}.ot-cb-tab[aria-pressed=true]{color:var(--sl-ink);anchor-name:--ot-cb-tab}\
.ot-cb-thumb{position:absolute;border-radius:.6rem;background:var(--sl-wash)}@supports(anchor-scope:all){.ot-cb-thumb{position-anchor:--ot-cb-tab;top:anchor(top);left:anchor(left);width:anchor-size(width);height:anchor-size(height)}}@supports not (anchor-scope:all){.ot-cb-tab[aria-pressed=true]{background:var(--sl-wash)}}\
.ot-cb-legend{display:flex;flex:none;flex-wrap:wrap;gap:.3rem .95rem;padding:.5rem .9rem;border-top:1px solid var(--sl-line);font-size:.75rem;color:var(--sl-dim)}.ot-cb-legend>span{display:inline-flex;align-items:center;gap:.35rem}\
.ot-cb-key{display:inline-grid;place-items:center;min-width:1.3rem;height:1.3rem;padding:0 .3rem;border-radius:.35rem;background:var(--sl-wash);box-shadow:inset 0 0 0 1px var(--sl-line);font:inherit;font-size:.6875rem;font-weight:600;color:var(--sl-ink)}\
[data-cb][data-stay=true] .ot-sl-pop{position:static;display:flex;width:100%;max-width:none;margin:.45rem 0 0;max-height:var(--sl-tall,22rem)}[data-cb][data-stay=true]:not(:focus-within) .ot-sl-halo{opacity:0}[data-cb][data-stay=true] .ot-sl-chev{transform:none!important}\
@media(pointer:coarse){.ot-cb-input{font-size:max(1rem,var(--sl-f))}.ot-cb-legend{display:none}.ot-cb-tab{min-height:2.5rem;padding:0 .9rem}}\
@media(max-width:40rem){[data-cb][data-sheet=true][data-open=true] .ot-sl-line{position:fixed;inset:.6rem .6rem auto;z-index:100}[data-cb][data-sheet=true] .ot-sl-pop[data-open=key]{position-area:none;position-try-fallbacks:none;inset:0;margin:0;width:100%;max-width:none;height:100dvh;max-height:none;border-radius:0;padding-top:calc(var(--sl-h) + 1.3rem);--sl-from:translateY(1.5rem)}[data-cb][data-sheet=true] .ot-sl-row{min-height:3rem;font-size:1rem}}\
@media(prefers-reduced-motion:no-preference){.ot-cb-thumb{transition:left .3s cubic-bezier(.3,1.25,.4,1),width .3s cubic-bezier(.3,1.25,.4,1)}.ot-cb-tab,.ot-cb-turn{transition:color .15s,background-color .15s,transform .28s cubic-bezier(.3,1.4,.5,1)}.ot-cb-ghost>:last-child{animation:ot-sl-say .2s ease-out}.ot-cb-lead>*{animation:ot-sl-pop .28s cubic-bezier(.3,1.5,.5,1)}}}";

const MAILS: [&str; 6] = ["gmail.com", "outlook.com", "icloud.com", "yahoo.com", "hotmail.com", "proton.me"];
const WEEK: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
const YEAR: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

fn pick(value: impl Into<String>, text: impl Into<String>, hint: impl Into<String>) -> Choice {
    Choice { value: value.into(), text: text.into(), hint: Some(hint.into()).filter(|hint| !hint.is_empty()), icon: None, group: None }
}

pub fn mails(typed: &str, domains: Option<&Strs>) -> Vec<Choice> {
    let typed = typed.trim();
    let (name, start) = typed.split_once('@').unwrap_or((typed, ""));
    if name.is_empty() || typed.contains(char::is_whitespace) || start.contains('@') {
        return Vec::new();
    }
    let low = start.to_lowercase();
    let all: Vec<&str> = domains.map_or_else(|| MAILS.to_vec(), |own| own.iter().map(String::as_str).collect());
    all.into_iter().filter(|domain| domain.to_lowercase().starts_with(&low)).map(|domain| format!("{name}@{domain}")).map(|mail| pick(mail.clone(), mail, "")).collect()
}

pub fn clock(minutes: u32, full: bool) -> Choice {
    let (hour, minute) = (minutes / 60 % 24, minutes % 60);
    let value = format!("{hour:02}:{minute:02}");
    let text = if full { value.clone() } else { format!("{}:{minute:02} {}", if hour % 12 == 0 { 12 } else { hour % 12 }, if hour < 12 { "AM" } else { "PM" }) };
    pick(value, text, "")
}

pub fn times(typed: &str, every: u32, full: bool) -> Vec<Choice> {
    let every = every.clamp(1, 720);
    let text: String = typed.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if text.is_empty() {
        return (0..1440).step_by(every as usize).map(|at| clock(at, full)).collect();
    }
    let named = [("noon", 720), ("midnight", 0)].into_iter().find(|(name, _)| name.starts_with(&text)).map(|(_, at)| vec![clock(at, full)]);
    if let Some(named) = named {
        return named;
    }
    let cut = text.find(|c: char| c.is_alphabetic()).unwrap_or(text.len());
    let (digits, tail) = text.split_at(cut);
    let half = match tail.chars().next() {
        Some('a') => Some(0),
        Some('p') => Some(12),
        None => None,
        Some(_) => return Vec::new(),
    };
    let (hour, minute) = match digits.split_once([':', '.']) {
        Some((hour, minute)) => (hour, minute),
        None if digits.len() > 2 && digits.is_ascii() => digits.split_at(digits.len() - 2),
        None => (digits, ""),
    };
    let Ok(hour) = hour.parse::<u32>() else { return Vec::new() };
    let minutes = match (minute.len(), minute.parse::<u32>()) {
        (0, _) => None,
        (1, Ok(tens)) => Some(tens * 10),
        (2, Ok(minutes)) => Some(minutes),
        _ => return Vec::new(),
    };
    if hour > 23 || minutes.is_some_and(|minutes| minutes > 59) {
        return Vec::new();
    }
    let hours = match half {
        Some(half) if (1..=12).contains(&hour) => vec![hour % 12 + half],
        _ if hour == 0 || hour > 12 || digits.starts_with('0') => vec![hour],
        _ if (7..12).contains(&hour) => vec![hour, hour + 12],
        _ => vec![hour % 12 + 12, hour % 12],
    };
    match minutes {
        Some(minutes) => hours.into_iter().map(|hour| clock(hour * 60 + minutes, full)).collect(),
        None => {
            let first = hours[0] * 60;
            let whole = hours.iter().map(|hour| hour * 60);
            whole.chain((1..60 / every.min(60)).map(|step| first + step * every)).map(|at| clock(at, full)).collect()
        }
    }
}

fn apart(date: Date, today: Date) -> String {
    match date.days() - today.days() {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        -1 => "Yesterday".into(),
        days if days > 0 => format!("In {} days", crate::value::grouped(days as f64)),
        days => format!("{} days ago", crate::value::grouped(-days as f64)),
    }
}

fn day_on(year: i32, month: u32, day: u32) -> Option<Date> {
    ((1..=12).contains(&month) && (1..=9999).contains(&year) && day >= 1 && day <= days_in_month(year, month)).then_some(Date { year, month, day })
}

fn coming(today: Date, month: u32, day: u32) -> Option<Date> {
    (0..5).filter_map(|more| day_on(today.year + more, month, day)).find(|date| *date >= today)
}

fn whole_year(text: &str) -> Option<i32> {
    let year: i32 = text.parse().ok()?;
    match text.len() {
        2 => Some(2000 + year),
        4 => Some(year),
        _ => None,
    }
}

fn named_days(today: Date) -> Vec<(String, Date)> {
    let at = i64::from(today.weekday());
    let mut all = vec![("today".to_string(), today), ("tomorrow".into(), today.add_days(1))];
    for (place, name) in WEEK.iter().enumerate() {
        let place = place as i64;
        all.push(((*name).into(), today.add_days((place - at - 1).rem_euclid(7) + 1)));
        all.push((format!("next {name}"), today.add_days(7 - at + place)));
        all.push((format!("last {name}"), today.add_days(-((at - place - 1).rem_euclid(7) + 1))));
    }
    all.extend([
        ("next week".into(), today.add_days(7)),
        ("next month".into(), today.add_months(1)),
        ("end of month".into(), today.month_end()),
        ("next year".into(), today.add_months(12)),
        ("end of year".into(), Date::new(today.year, 12, 31)),
        ("yesterday".into(), today.add_days(-1)),
        ("last week".into(), today.add_days(-7)),
        ("last month".into(), today.add_months(-1)),
    ]);
    all
}

fn counted(text: &str, today: Date) -> Option<Date> {
    let (text, back) = text.strip_suffix("ago").map_or((text, false), |text| (text, true));
    let text = text.trim().trim_start_matches("in ").trim_start_matches('+').trim();
    let cut = text.find(|c: char| !c.is_ascii_digit())?;
    let count: i32 = text[..cut].parse().ok().filter(|count| *count <= 9999)?;
    let count = if back { -count } else { count };
    let word = text[cut..].trim();
    let is = |name: &str| !word.is_empty() && name.starts_with(word);
    if is("days") {
        Some(today.add_days(count.into()))
    } else if is("weeks") {
        Some(today.add_days(i64::from(count) * 7))
    } else if is("months") {
        Some(today.add_months(count))
    } else if is("years") && count.abs() < 1000 {
        Some(today.add_months(count * 12))
    } else {
        None
    }
}

fn written(text: &str, today: Date) -> Vec<Date> {
    let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ',').filter(|word| !word.is_empty()).collect();
    let month = words.iter().find_map(|word| YEAR.iter().position(|name| word.len() > 2 && name.starts_with(word))).map(|at| at as u32 + 1);
    let numbers: Vec<&str> = words.iter().map(|word| word.trim_end_matches(|c: char| c.is_alphabetic())).filter(|word| !word.is_empty()).collect();
    if let Some(month) = month {
        let year = numbers.iter().find(|word| word.len() == 4).and_then(|word| whole_year(word));
        let day: Option<u32> = numbers.iter().find(|word| word.len() < 3).and_then(|word| word.parse().ok());
        let on = |day: u32| year.map_or_else(|| coming(today, month, day), |year| day_on(year, month, day));
        return match day {
            Some(day) => on(day).into_iter().collect(),
            None => [1, 15].into_iter().filter_map(on).chain(on(1).map(Date::month_end)).collect(),
        };
    }
    if let Some(date) = Date::parse(text) {
        return vec![date];
    }
    let parts: Vec<&str> = text.split(['/', '.', '-']).collect();
    let number = |at: usize| parts.get(at).and_then(|part| part.parse::<u32>().ok());
    match (parts.len(), number(0), number(1)) {
        (1, Some(day), _) => (0..12).map(|more| Date::month_start(today.month_index() + more)).filter_map(|start| day_on(start.year, start.month, day)).filter(|date| *date >= today).take(3).collect(),
        (2 | 3, Some(one), Some(two)) => {
            let year = parts.get(2).and_then(|part| whole_year(part));
            if parts.len() == 3 && year.is_none() {
                return Vec::new();
            }
            let on = |month: u32, day: u32| year.map_or_else(|| coming(today, month, day), |year| day_on(year, month, day));
            [on(one, two), on(two, one)].into_iter().flatten().collect()
        }
        _ => Vec::new(),
    }
}

pub fn days(typed: &str, today: Date) -> Vec<Choice> {
    let text = typed.trim().to_lowercase();
    let named = named_days(today);
    let mut found: Vec<Date> = if text.is_empty() {
        named.iter().filter(|(name, _)| ["today", "tomorrow", "saturday", "next monday", "next week", "next month"].contains(&name.as_str())).map(|(_, date)| *date).collect()
    } else {
        let starts = named.iter().filter(|(name, _)| name.starts_with(&text));
        let inside = named.iter().filter(|(name, _)| !name.starts_with(&text) && name.split(' ').any(|word| word.starts_with(&text)));
        counted(&text, today).into_iter().chain(written(&text, today)).chain(starts.chain(inside).map(|(_, date)| *date)).collect()
    };
    if text.is_empty() {
        found.sort_unstable();
    }
    let mut kept: Vec<Date> = Vec::new();
    for date in found {
        if !kept.contains(&date) && kept.len() < 7 && (1..=9999).contains(&date.year) {
            kept.push(date);
        }
    }
    kept.into_iter().map(|date| pick(iso(date), date.nice(), apart(date, today))).collect()
}

fn iso(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

fn sums(typed: &str) -> Vec<Choice> {
    let answer = sum(typed).filter(|_| is_sum(typed)).map(rounded);
    answer.map(|answer| pick(answer.clone(), answer, format!("{} =", typed.trim()))).into_iter().collect()
}

impl<N> Combo<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn sort(&self) -> &str {
        self.kind.as_deref().unwrap_or_default()
    }

    fn joins(&self) -> Option<&str> {
        self.join.as_deref().filter(|sign| !sign.trim().is_empty())
    }

    fn live(&self) -> bool {
        matches!(self.sort(), "date" | "time")
    }

    fn strict(&self) -> bool {
        (self.has("strict") || self.live()) && self.joins().is_none()
    }

    fn coded(&self) -> bool {
        self.joins().is_none() && (self.strict() || self.values.is_some() || self.items.is_some() || self.suggest.is_some() || !super::ready(self.sort()).is_empty())
    }

    fn day(&self, now: f64) -> Option<Date> {
        self.today.as_deref().and_then(Date::parse).or_else(|| Date::parse(&today_iso(now)))
    }

    fn made_up(&self, typed: &str, now: f64) -> Option<Picks> {
        if let Some(suggest) = &self.suggest {
            return Some(suggest(typed.to_string()));
        }
        Some(Picks(match self.sort() {
            "email" => mails(typed, self.domains.as_ref()),
            "time" => times(typed, self.every.map_or(30, |every| every.get().max(1.0) as u32), self.has("hour24")),
            "date" => self.day(now).map_or_else(Vec::new, |today| days(typed, today)),
            "math" => sums(typed),
            "unit" => conversions(typed).into_iter().map(|(text, note)| pick(text.clone(), text, note)).collect(),
            _ => return None,
        }))
    }

    fn reads(&self, value: &str) -> Option<One> {
        let one = match self.sort() {
            "date" => Date::parse(value).map(|date| pick(value, date.nice(), "")),
            "time" => value.split_once(':').and_then(|(hour, minute)| Some((hour.parse::<u32>().ok()?, minute.parse::<u32>().ok()?))).filter(|(hour, minute)| *hour < 24 && *minute < 60).map(|(hour, minute)| clock(hour * 60 + minute, self.has("hour24"))),
            _ => None,
        };
        one.map(One::from)
    }

    fn blank(&self) -> &'static str {
        match self.sort() {
            "email" => "Type the part before the @",
            "math" => "Type a sum, like 12 × 4",
            "unit" => "Type an amount, like 5 km",
            _ => "No results",
        }
    }

    fn core(&self, typed: &str, now: f64, mine: &[String]) -> Selectbox<N> {
        let mut look = self.look.clone();
        look.words.iter_mut().filter(|word| **word == "sheet").for_each(|word| *word = "spread");
        look.words.push("find");
        let made = self.made_up(typed, now);
        let lively = made.is_some();
        if lively {
            look.words.push("served");
        }
        let usual: Option<Visual> = match self.sort() {
            "email" => Some(icons::mail().into()),
            "time" => Some(icons::clock().into()),
            "date" => Some(icons::calendar().into()),
            "math" => Some(icons::calculator().into()),
            "unit" => Some(icons::ruler().into()),
            _ => None,
        };
        Selectbox {
            look,
            label: self.label.clone(),
            loading: self.loading,
            options: self.options.clone(),
            values: self.values.clone().filter(|_| !lively),
            hints: self.hints.clone(),
            icons: self.icons.clone(),
            groups: self.groups.clone(),
            items: made.or_else(|| self.items.clone()),
            kind: self.kind.clone(),
            only: self.only.clone(),
            images: self.images.clone(),
            badges: self.badges.clone(),
            details: self.details.clone(),
            dots: self.dots.clone(),
            meters: self.meters.clone(),
            about: self.about.clone(),
            also: self.also.clone(),
            off: self.off.clone(),
            off_why: self.off_why.clone(),
            recent: if mine.is_empty() { self.recent.clone() } else { Some(Strs(mine.to_vec())) },
            starred: self.starred.clone(),
            placeholder: self.placeholder.clone(),
            default: self.default.clone(),
            hint: self.hint.clone(),
            error: self.error.clone(),
            good: self.good.clone(),
            warn: self.warn.clone(),
            missing: self.missing.clone(),
            lock: self.lock.clone(),
            corner: self.corner.clone(),
            icon: self.icon.clone().or(usual),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
            name: self.name.clone().filter(|_| self.coded()),
            empty: self.empty.clone().or_else(|| Some(self.blank().into())),
            failed: self.failed.clone(),
            find_from: self.find_from,
            wait: self.wait,
            page_size: self.page_size,
            list: self.list.clone(),
            columns: self.columns,
            place: self.place.clone().filter(|place| place != "over"),
            animate: self.animate.clone(),
            tall: self.tall,
            foot: self.foot.clone(),
            action: self.action.clone(),
            trying: self.trying.clone(),
            opened: self.opened.clone(),
            closed: self.closed.clone().filter(|_| !self.has("stay")),
            made: self.made.clone(),
            search: self.search.clone(),
            more: self.more.clone(),
            retry: self.retry.clone(),
            act: self.act.clone(),
            input_class: self.input_class.clone(),
            box_class: self.box_class.clone(),
            label_class: self.label_class.clone(),
            panel_class: self.panel_class.clone(),
            option_class: self.option_class.clone(),
            ..Selectbox::default()
        }
    }

    pub fn draw(&self, uid: &str, now: &str, hands: Hands, wires: Wires, mine: &[String]) -> Part {
        let run = (hands.read)();
        let join = self.joins().map(str::to_string);
        let whole = run.raw.clone().unwrap_or_else(|| now.to_string());
        let cut = join.as_ref().and_then(|sign| whole.rfind(sign.as_str()).map(|at| at + sign.len())).unwrap_or(0);
        let head = match whole[..cut].trim_end() {
            "" => String::new(),
            head => format!("{head} "),
        };
        let core = self.core(&run.typed, (hands.now)(), mine);
        let pen = Pen {
            strict: self.strict(),
            first: self.has("first"),
            live: self.live(),
            quiet: self.has("quiet"),
            stay: self.has("stay"),
            ghosts: self.has("complete"),
            tabbed: self.has("tabs"),
            known: self.reads(now),
            full: now.to_string(),
            head: head.clone(),
            join: join.clone(),
            name: self.name.clone().filter(|_| !self.coded()),
            text: String::new(),
            ghost: None,
            tabs: Vec::new(),
            write: Rc::clone(&wires.write),
            input: wires.input,
            change: {
                let (fire, change) = (Rc::clone(&wires.change), self.change.clone());
                Rc::new(move |text: String| {
                    tell(&change, &text);
                    fire(text);
                })
            },
        };
        let (write, change, keep) = (wires.write, Rc::clone(&pen.change), wires.keep);
        let set = move |new: String| {
            let new = match &join {
                Some(sign) if !new.is_empty() => format!("{head}{new}{sign} "),
                _ => new,
            };
            write(new.clone());
            if !new.is_empty() {
                keep(new.clone());
            }
            change(new);
        };
        let read = {
            let (read, stay) = (Rc::clone(&hands.read), pen.stay);
            move || {
                let run = read();
                if stay { Run { open: true, by_key: true, ..run } } else { run }
            }
        };
        let hands = Hands { set: Rc::new(set), read: Rc::new(read), ..hands };
        core.draw_with(uid, if pen.join.is_some() { "" } else { now }, hands, Some(pen))
    }
}

impl Pen {
    pub fn known(&self) -> Option<Rc<One>> {
        self.known.clone().map(Rc::new)
    }

    pub fn trim(&mut self, all: &mut Vec<Rc<One>>, run: &Run) {
        if self.join.is_some() {
            let sign = self.join.clone().unwrap_or_default();
            let used: Vec<String> = self.head.split(sign.as_str()).map(|part| part.trim().to_lowercase()).collect();
            all.retain(|one| !used.contains(&one.text.to_lowercase()));
        }
        if !self.tabbed {
            return;
        }
        for group in all.iter().filter_map(|one| one.group.as_ref()) {
            if !self.tabs.contains(group) {
                self.tabs.push(group.clone());
            }
        }
        if let Some(tab) = run.tab.as_ref().filter(|tab| self.tabs.contains(tab)) {
            all.retain(|one| one.group.as_ref() == Some(tab));
            all.iter_mut().for_each(|one| Rc::make_mut(one).group = None);
        }
    }

    pub fn seek(&self, run: Run, all: &[Rc<One>], current: bool) -> Run {
        let free = !self.strict && self.join.is_none() && run.raw.is_none() && run.tab.is_none();
        if free && !current && !self.full.is_empty() && !all.is_empty() {
            Run { typed: self.full.clone(), ..run }
        } else {
            run
        }
    }
}

impl Desk {
    pub(super) fn hold(&mut self, mut pen: Pen, run: &Run, current: Option<&One>) {
        let typing = run.raw.is_some() && !run.typed.trim().is_empty();
        let first = self.stops.iter().position(|stop| stop.sort != Sort::Head && !stop.one.off);
        self.start = match (typing, pen.strict) {
            (true, strict) => first.filter(|_| strict || pen.first),
            (false, true) => self.start,
            (false, false) => None,
        };
        pen.text = run.raw.clone().or_else(|| current.map(|one| one.text.clone())).unwrap_or_else(|| pen.full.clone());
        if pen.ghosts && typing && run.open && run.at.is_none() {
            let low = run.typed.to_lowercase();
            let next = self.stops.iter().enumerate().find(|(_, stop)| stop.sort == Sort::Row && !stop.one.off && stop.one.text.to_lowercase().starts_with(&low));
            pen.ghost = next.and_then(|(at, stop)| {
                let rest: String = stop.one.text.chars().skip(run.typed.chars().count()).collect();
                (!rest.is_empty()).then_some((at, rest))
            });
            if pen.ghost.is_some() && self.start.is_some() {
                self.start = pen.ghost.as_ref().map(|(at, _)| *at);
            }
        }
        self.pen = Some(pen);
    }

    fn open(&self, last: Option<bool>) {
        if self.frozen {
            return;
        }
        let picked = self.stops.iter().position(|stop| stop.sort == Sort::Row && stop.one.value == self.now && !self.now.is_empty());
        let edge = |up: bool| super::walk(if up { "ArrowUp" } else { "ArrowDown" }, None, &self.stops.iter().map(|stop| stop.one.off).collect::<Vec<_>>(), 1);
        let at = last.and_then(|up| picked.or_else(|| edge(up)));
        self.keep(Run { open: true, by_key: true, keyed: last.is_some(), loose: false, at, said: String::new(), ..self.run() });
        tell(&self.opened, &self.now);
    }

    fn enter(&self) {
        let run = self.run();
        let calm = self.pen.as_ref().is_some_and(|pen| !pen.quiet);
        if calm && !run.open && !self.stops.is_empty() && (self.hands.now)() - run.left > 250.0 {
            self.open(None);
        }
    }

    fn settle(self: &Rc<Self>, run: &mut Run) {
        let Some(pen) = &self.pen else { return };
        let (Some(raw), was) = (run.raw.take(), run.was.take()) else { return };
        if !pen.strict {
            if was.as_ref() != Some(&pen.full) {
                (pen.change)(pen.full.clone());
            }
            return;
        }
        let low = raw.trim().to_lowercase();
        if low.is_empty() {
            return self.put(run, "");
        }
        let same = self.all.iter().find(|one| !one.off && (one.text.to_lowercase() == low || one.value.to_lowercase() == low));
        let near = self.stops.iter().find(|stop| stop.sort == Sort::Row && !stop.one.off).filter(|_| pen.live).map(|stop| &stop.one);
        match same.or(near) {
            Some(one) => {
                let value = one.value.clone();
                self.put(run, &value);
            }
            None => run.said = format!("{} is not in the list", raw.trim()),
        }
    }

    fn shut(self: &Rc<Self>) {
        let mut run = self.run();
        self.settle(&mut run);
        let (said, open) = (run.said.clone(), run.open);
        self.tidy(&mut run);
        run.said = said;
        self.keep(run);
        if open {
            tell(&self.closed, &self.now);
        }
    }

    fn write_in(self: &Rc<Self>, text: &str) {
        let Some(pen) = &self.pen else { return };
        let mut run = self.run();
        let fresh = !run.open;
        run.was = run.was.or_else(|| Some(pen.full.clone()));
        run.raw = Some(text.into());
        run.by_key = true;
        run.open = true;
        self.keep(run);
        if !pen.strict {
            (pen.write)(text.into());
        }
        (pen.input)(text.into());
        if fresh {
            tell(&self.opened, &self.now);
        }
        let piece = pen.join.as_ref().and_then(|sign| text.rsplit(sign.as_str()).next()).unwrap_or(text);
        self.typed(if pen.join.is_some() { piece.trim_start() } else { piece });
    }

    pub(super) fn fill(self: &Rc<Self>, text: &str) {
        match &self.pen {
            Some(pen) => self.write_in(&format!("{}{text}", pen.head)),
            None => self.typed(text),
        }
    }

    fn take(self: &Rc<Self>, at: usize) -> bool {
        let Some(stop) = self.stops.get(at).filter(|stop| matches!(stop.sort, Sort::Row | Sort::Make) && !stop.one.off) else { return false };
        let mut run = self.run();
        if stop.sort == Sort::Make {
            run.kept = Some((*stop.one).clone());
            tell(&self.made, &stop.one.text);
        }
        self.put(&mut run, &stop.one.value);
        self.tidy(&mut run);
        self.keep(run);
        tell(&self.closed, &stop.one.value);
        true
    }

    fn turn_tab(&self, back: bool) {
        let Some(pen) = &self.pen else { return };
        let run = self.run();
        let here = run.tab.as_ref().and_then(|tab| pen.tabs.iter().position(|one| one == tab)).map_or(0, |at| at + 1);
        let count = pen.tabs.len() + 1;
        let next = (here + if back { count - 1 } else { 1 }) % count;
        self.show_tab(next.checked_sub(1).and_then(|at| pen.tabs.get(at)).cloned());
    }

    fn show_tab(&self, tab: Option<String>) {
        self.keep(Run { said: tab.clone().unwrap_or_else(|| "All".into()), tab, at: None, ..self.run() });
    }

    fn press(self: &Rc<Self>, sent: &Sent) {
        let run = self.run();
        let Some(pen) = self.pen.as_ref().filter(|_| !run.composing && !self.frozen) else { return };
        let at = self.at(&run).filter(|_| run.open);
        let typing = run.raw.as_ref().is_some_and(|raw| !raw.trim().is_empty());
        match sent.key.as_str() {
            "ArrowRight" | "End" if pen.ghost.is_some() && !sent.chord => {
                if pen.ghost.as_ref().is_some_and(|(at, _)| self.take(*at)) {
                    (self.hands.focus)(&self.id);
                }
            }
            "Tab" => {
                let chosen = pen.ghost.as_ref().map(|(at, _)| *at).or(at.filter(|_| typing || run.at.is_some()));
                if !chosen.is_some_and(|at| self.take(at)) && (!run.open || !self.extras) {
                    self.shut();
                }
            }
            "Enter" if at.is_some() => self.key(sent),
            "Enter" => self.shut(),
            "Escape" if run.open && !pen.stay => {
                let mut run = run;
                if !pen.strict {
                    self.settle(&mut run);
                }
                self.leave(&mut run);
                self.keep(run);
            }
            "Escape" if self.has("clear") && !pen.text.is_empty() => {
                self.choose("");
            }
            "Escape" => {}
            "ArrowDown" | "ArrowUp" if !run.open => self.open(Some(sent.key == "ArrowUp")),
            "ArrowLeft" | "ArrowRight" if run.open && pen.text.is_empty() && !pen.tabs.is_empty() => self.turn_tab(sent.key == "ArrowLeft"),
            "ArrowLeft" | "ArrowRight" | "Home" | "End" if !pen.text.is_empty() => {}
            _ if run.open => self.key(sent),
            _ => {}
        }
    }

    fn live(&self, run: &Run) -> bool {
        run.open || run.raw.is_some()
    }

    fn grab(self: &Rc<Self>) {
        let run = self.run();
        if !self.live(&run) || run.pressed {
            return;
        }
        self.keep(Run { pressed: true, ..run });
        let desk = Rc::clone(self);
        (self.hands.after)(400, Box::new(move || desk.keep(Run { pressed: false, ..desk.run() })));
    }

    fn back(&self) {
        let run = self.run();
        if self.live(&run) {
            self.keep(Run { turn: run.turn.wrapping_add(1), ..run });
        }
    }

    fn away(self: &Rc<Self>) {
        let run = self.run();
        if !self.live(&run) {
            return;
        }
        let desk = Rc::clone(self);
        if run.pressed {
            self.keep(Run { pressed: false, ..run });
            return (self.hands.after)(0, Box::new(move || (desk.hands.focus)(&desk.id)));
        }
        let turn = run.turn.wrapping_add(1);
        self.keep(Run { turn, ..run });
        (self.hands.after)(140, Box::new(move || if desk.run().turn == turn { desk.shut() }));
    }
}

impl<N> View<'_, N> {
    fn pen(&self) -> Option<&Pen> {
        self.desk.pen.as_ref()
    }

    pub(super) fn shows(&self) -> &str {
        self.pen().map_or(self.now, |pen| &pen.text)
    }

    pub(super) fn said(&self) -> String {
        let p = self.p;
        let counted = self.pen().is_some() && self.run.open && self.run.raw.is_some() && p.broke().is_none() && !p.stalled(self.board) && self.board.total > 0;
        match self.board.total {
            1 if counted => "1 result".into(),
            total if counted => format!("{total} results"),
            _ => self.run.said.clone(),
        }
    }

    pub(super) fn around(&self, whole: Tag) -> Tag {
        let Some(pen) = self.pen() else { return whole };
        whole
            .set("data-cb", "")
            .set("data-open", self.run.open.to_string())
            .mark("data-stay", pen.stay)
            .mark("data-sheet", self.p.look.has("spread"))
            .on("focusin", self.does(|desk, _| desk.back()))
            .on("focusout", self.does(|desk, _| desk.away()))
            .on("pointerdown", self.does(|desk, _| desk.grab()))
    }

    pub(super) fn entry(&self) -> Tag {
        let (p, id) = (self.p, self.id);
        let Some(pen) = self.pen() else { return tag("span") };
        let active = self.desk.at(self.run).filter(|_| self.run.open && !self.board.stops.is_empty() && p.broke().is_none() && !p.stalled(self.board));
        let hushed = p.field().name_place().is_some() && !self.run.open && pen.text.is_empty();
        let mut input = tag("input")
            .class(crate::tw("ot-cb-input", p.input_class.as_deref()))
            .set("id", id)
            .set("type", "text")
            .set("role", "combobox")
            .maybe("name", pen.name.clone())
            .maybe("form", active.map(|_| String::new()))
            .set("value", pen.text.clone())
            .set("autocomplete", "off")
            .set("autocapitalize", "off")
            .set("spellcheck", "false")
            .maybe("placeholder", p.placeholder.clone())
            .maybe("aria-label", p.label.is_none().then(|| p.placeholder.clone().unwrap_or_else(|| "Type or choose".into())))
            .set("aria-autocomplete", if pen.ghosts { "both" } else { "list" })
            .set("aria-expanded", self.run.open.to_string())
            .set("aria-controls", format!("{id}-list"))
            .maybe("aria-activedescendant", active.map(|at| self.desk.row(at)))
            .maybe("aria-describedby", self.says.then(|| format!("{id}-hint")))
            .mark("aria-invalid", self.bad)
            .mark("aria-busy", waits(p.loading, &p.look) == Some(true))
            .mark("data-hush", hushed)
            .flag("required", p.look.has("required"))
            .flag("disabled", p.off())
            .flag("readonly", p.frozen() && !p.off())
            .flag("autofocus", p.look.has("autofocus"))
            .on("input", self.does(|desk, sent| desk.write_in(&sent.value)))
            .on("keydown", self.does(|desk, sent| desk.press(&sent)))
            .on("focus", self.does(|desk, _| desk.enter()))
            .on("click", self.does(|desk, _| if !desk.run().open && desk.pen.as_ref().is_some_and(|pen| !pen.quiet) { desk.open(None) }))
            .on("compositionstart", self.does(|desk, _| desk.keep(Run { composing: true, ..desk.run() })))
            .on("compositionend", self.does(|desk, _| desk.keep(Run { composing: false, ..desk.run() })));
        input.lead = true;
        let ghost = pen.ghost.as_ref().map(|(_, rest)| tag("span").class("ot-cb-ghost").set("aria-hidden", "true").kid(tag("span").kid(pen.text.as_str())).kid(tag("span").key(format!("rest {rest}")).kid(rest.as_str())));
        tag("span").class("ot-cb-line").kid(input).kids(ghost)
    }

    pub(super) fn slot(&self) -> Option<Tag> {
        self.pen().map(|_| tag("span").class("ot-cb-lead").kids(self.lead()))
    }

    pub(super) fn turner(&self) -> Option<Tag> {
        let shown = !self.p.look.has("readonly") && self.pen().is_some_and(|pen| !pen.stay);
        shown.then(|| {
            tag("button")
                .class("ot-sl-chev ot-cb-turn")
                .set("type", "button")
                .set("tabindex", "-1")
                .set("aria-label", if self.run.open { "Hide suggestions" } else { "Show suggestions" })
                .flag("disabled", self.p.off())
                .on("click", self.does(|desk, _| {
                    if desk.run().open {
                        desk.shut();
                    } else {
                        desk.open(None);
                    }
                    (desk.hands.focus)(&desk.id);
                }))
                .kid(draw(icons::chevron_down()))
        })
    }

    pub(super) fn tabs(&self) -> Option<Tag> {
        let pen = self.pen().filter(|pen| !pen.tabs.is_empty())?;
        let here = self.run.tab.as_ref().filter(|tab| pen.tabs.contains(tab));
        let one = |name: &str, tab: Option<String>| {
            tag("button").class("ot-cb-tab").set("type", "button").set("tabindex", "-1").set("aria-pressed", (here == tab.as_ref()).to_string()).kid(name).on("click", self.does(move |desk, _| {
                desk.show_tab(tab.clone());
                desk.refocus();
            }))
        };
        Some(tag(self.block).class("ot-cb-tabs").set("role", "group").set("aria-label", "Show").kid(sign("ot-cb-thumb", "")).kid(one("All", None)).kids(pen.tabs.iter().map(|name| one(name, Some(name.clone())))))
    }

    pub(super) fn legend(&self) -> Option<Tag> {
        let pen = self.pen().filter(|_| self.p.look.has("legend"))?;
        let one = |keys: &[&str], text: &str| tag("span").kids(keys.iter().map(|key| tag("kbd").class("ot-cb-key").kid(*key))).kid(text);
        let row = tag(self.block).class("ot-cb-legend").set("aria-hidden", "true").kid(one(&["↑", "↓"], "Move")).kid(one(&["↵"], "Pick"));
        let row = row.kids(pen.ghosts.then(|| one(&["Tab"], "Complete"))).kids((!pen.tabs.is_empty()).then(|| one(&["←", "→"], "Tabs")));
        Some(row.kids((!pen.stay).then(|| one(&["Esc"], "Close"))))
    }
}

#[macro_export]
macro_rules! combo {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __typed: State<::std::string::String> = $b;
        $crate::__combo!($p __typed [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __typed: State<::std::string::String> = state($p.value.take().or_else(|| $p.default.clone()).unwrap_or_default());
        $crate::__combo!($p __typed [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start combo Combo; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start combo Combo; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __combo {
    ($p:ident $typed:ident [$($a:tt)*]) => {{
        $crate::__sl_plant!();
        fn __draw(
            __p: $crate::kit::Combo<Node>, __typed: State<::std::string::String>, mut __extra: ::std::vec::Vec<::otttter::Attr>,
            __heard: ::std::vec::Vec<(&'static str, ::otttter::EventHandler)>,
        ) -> Node {
            let __uid = uid();
            let __run: State<$crate::kit::choose::Run> = state($crate::kit::choose::Run::default());
            let __mine: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
            let __store = __p.remember.clone().filter(|__name| !__name.is_empty());
            {
                let __store = __store.clone();
                effect((), move || {
                    if let ::core::option::Option::Some(__kept) = __store.and_then(|__name| storage::local::get(&__name)) {
                        __mine.set(__kept.lines().filter(|__one| !__one.is_empty()).map(::std::string::ToString::to_string).collect());
                    }
                });
            }
            let __heard = ::std::rc::Rc::new(__heard);
            let __hears = ::std::rc::Rc::clone(&__heard);
            let __wires = $crate::kit::choose::combo::Wires {
                write: ::std::rc::Rc::new(move |__new| __typed.set(__new)),
                input: ::std::rc::Rc::new(move |__new: ::std::string::String| $crate::__pk_fire!(__heard, "input", __new)),
                change: ::std::rc::Rc::new(move |__new: ::std::string::String| $crate::__pk_fire!(__hears, __new)),
                keep: ::std::rc::Rc::new(move |__new: ::std::string::String| if let ::core::option::Option::Some(__name) = &__store {
                    let __all = $crate::kit::entry::recall(&__mine.get(), &__new);
                    storage::local::set(__name, &__all.join("\n"));
                    __mine.set(__all);
                }),
            };
            let __hands = $crate::kit::choose::Hands {
                read: ::std::rc::Rc::new(move || __run.get()),
                write: ::std::rc::Rc::new(move |__new| __run.set(__new)),
                set: ::std::rc::Rc::clone(&__wires.write),
                focus: |__at| page::focus(__at.strip_suffix("-search").unwrap_or(__at)),
                after: |__wait, __then| {
                    timer::after(__wait, __then);
                },
                now: time::now,
            };
            let (__now, __past) = (__typed.get(), __mine.get());
            let __part = $crate::kit::entry::stage(|| __p.draw(&__uid, &__now, __hands, __wires, &__past));
            $crate::kit::entry::stage(|| __plant(__part, &mut __extra))
        }
        let (__attrs, __heard) = $crate::__pk_split!([$($a)*], ["input", "change"]);
        __draw($p, $typed, __attrs, __heard)
    }};
}
