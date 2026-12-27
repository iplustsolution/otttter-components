pub mod draw;
pub mod graph;
pub mod item;
pub mod plan;
pub mod rich;
pub mod time;

use super::{part, Kid, Part};
use crate::kit::data::{asked, far};
use crate::kit::entry::Tell;
use crate::kit::stat::figure::Format;
use crate::kit::when::{tongue, Tongue};
use crate::kit::{cx, MUTED};
use crate::{Color, Look, Num, Strs, Variant, Visual};

pub use item::{milestone, Attachment, Filled, Lines, Milestone, Phase, Remark};
pub use rich::{Deed, Kit, Mine, Mood};
pub use time::When;

const LAYOUTS: [&str; 20] = [
    "order", "stepper", "story", "roadmap", "gantt", "agenda", "chapters", "snake", "git", "changelog", "career", "log", "deploy", "alternate", "horizontal", "center", "rail", "compact", "right", "cards",
];
const FAR: &str = "min-w-0 [content-visibility:auto] [contain-intrinsic-block-size:auto_5rem]";
const DOTS: [&str; 5] = [
    "mx-2 mt-2 size-2 md:in-data-across:m-0",
    "mx-[0.4375rem] mt-[0.4375rem] size-2.5 md:in-data-across:m-0",
    "mx-1.5 mt-1.5 size-3 md:in-data-across:m-0",
    "mx-[0.3125rem] mt-[0.3125rem] size-3.5 md:in-data-across:m-0",
    "mx-1 mt-1 size-4 md:in-data-across:m-0",
];
const DOT_STUBS: [&str; 5] = ["h-2", "h-[0.4375rem]", "h-1.5", "h-[0.3125rem]", "h-1"];
const ICONS: [&str; 5] = [
    "mx-1 mt-1 size-6 [&_svg]:size-3 md:in-data-across:m-0",
    "mx-0.5 mt-0.5 size-7 [&_svg]:size-3.5 md:in-data-across:m-0",
    "size-8 [&_svg]:size-4",
    "size-10 [&_svg]:size-5",
    "size-12 [&_svg]:size-6",
];
const ICON_STUBS: [&str; 5] = ["h-1", "h-0.5", "h-0", "h-0", "h-0"];
const ICON_TITLES: [&str; 5] = ["pt-1", "pt-1", "pt-1", "pt-2", "pt-3"];
const ICON_TIMES: [&str; 5] = ["pt-1.5", "pt-1.5", "pt-1.5", "pt-2.5", "pt-3.5"];
const GAPS: [&str; 5] = ["pb-4", "pb-6", "pb-8", "pb-10", "pb-12"];
const REST: &str = "border-stone-900/10 dark:border-white/10";
const REST_DASHED: &str = "border-stone-900/20 dark:border-white/20";

props! {
    Timeline [
        "horizontal", "right", "alternate", "center", "compact", "rail", "cards", "roadmap", "gantt", "agenda", "chapters", "snake", "git", "changelog", "order", "career", "log", "deploy", "stepper", "story",
        "dotted", "grow", "pop", "rise", "flow", "scroll", "sticky", "gaps", "ago", "newest", "oldest", "enter", "hover", "zoom", "play",
        "filter", "pick", "fresh", "sortable", "search", "haptic", "sound", "loading",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"
    ] {
        items: Lines<N>,
        icon: Visual,
        done: Num,
        page_size: Num,
        empty: String,
        item_class: String,
        dot_class: String,
        title_class: String,
        time_class: String,
        text_class: String,
        card_class: String,
        list_class: String,
        title: String,
        text: String,
        aside: N,
        footer: N,
        level: Num,
        label: String,
        today: String,
        lang: String,
        format: String,
        currency: String,
        locale: String,
        group_by: String,
        more: Num,
        more_text: String,
        less_text: String,
        opens: String,
        closes: String,
        carrier: Visual,
        filter: Strs,
        all_text: String,
        fresh_text: String,
        value: String,
        change: Tell,
        remember: String,
        seconds: Num,
        loading: bool,
        inside: Inside,
    }
}

#[derive(Default)]
pub struct Inside {
    pub clock: Option<String>,
    pub cut: Option<(usize, usize, usize)>,
}

pub struct Road {
    pub look: Look,
    pub layout: &'static str,
    pub items: Vec<Milestone>,
    pub keys: Vec<String>,
    pub counts: Vec<usize>,
    pub cut: (usize, usize, usize),
    pub icon: Option<Visual>,
    pub done: Option<f64>,
    pub empty: Option<String>,
    pub item_class: Option<String>,
    pub dot_class: Option<String>,
    pub title_class: Option<String>,
    pub time_class: Option<String>,
    pub text_class: Option<String>,
    pub card_class: Option<String>,
    pub list_class: Option<String>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub level: Option<Num>,
    pub label: Option<String>,
    pub now: Option<When>,
    pub told: bool,
    pub phased: bool,
    pub tongue: &'static Tongue,
    pub pattern: Option<String>,
    pub money: Option<Format>,
    pub group_by: Option<String>,
    pub more: Option<usize>,
    pub more_text: Option<String>,
    pub less_text: String,
    pub hours: (Option<String>, Option<String>),
    pub carrier: Option<Visual>,
    pub waits: bool,
    pub seconds: f64,
}

pub struct Extra<N> {
    pub kids: Vec<Vec<N>>,
    pub aside: Option<N>,
    pub footer: Option<N>,
    pub rest: Vec<N>,
}

impl<N> Timeline<N> {
    fn across(&self) -> bool {
        self.look.has("horizontal")
    }

    pub fn layout(&self) -> &'static str {
        LAYOUTS.into_iter().find(|name| self.look.has(name)).unwrap_or("list")
    }

    pub fn many(&self) -> usize {
        self.items.as_ref().map_or(0, |items| items.0.len())
    }

    pub fn needs_now(&self) -> bool {
        let ends = || self.items.iter().flat_map(|items| &items.0).any(|one| one.item.until.as_deref().is_some_and(open_ended));
        self.today.as_deref().map_or(true, |today| today.trim().is_empty()) && (self.look.has("ago") || self.group_by.is_some() || matches!(self.layout(), "gantt" | "agenda") || ends())
    }

    pub fn set_clock(&mut self, day: &str, time: &str, browser_ms: f64) {
        let day = crate::kit::picker::local_day(day, browser_ms);
        let time = crate::kit::when::Time::parse(time).unwrap_or_else(|| crate::kit::when::Time::from_seconds((browser_ms / 1000.0) as i64));
        self.inside.get_or_insert_with(Inside::default).clock = Some(format!("{day}T{time}"));
    }

    pub fn names(&self) -> Vec<String> {
        names(self.items.iter().flat_map(|items| items.0.iter().map(|one| &one.item)))
    }

    fn simple(&self) -> bool {
        let words = self.look.words.iter().all(|word| *word == "horizontal");
        let paint = matches!(self.look.variant, None | Some(Variant::Solid | Variant::Dashed));
        let bare = self.title.is_none() && self.text.is_none() && self.aside.is_none() && self.footer.is_none() && self.label.is_none() && self.level.is_none();
        let still = self.today.is_none() && self.group_by.is_none() && self.more.is_none() && self.loading.is_none() && self.card_class.is_none() && self.list_class.is_none();
        words && paint && bare && still && self.items.iter().flat_map(|items| &items.0).all(|one| one.kids.is_empty() && one.item.plain())
    }

    fn is_done(&self, at: usize) -> bool {
        self.done.map_or(true, |done| (at as f64) < done.get())
    }

    fn marker(&self, item: &Milestone) -> Part<N> {
        let tone = item.color.or(self.look.color).unwrap_or(Color::Primary).tone();
        let base = if self.icon.is_some() {
            cx(&["relative z-10 flex shrink-0 items-center justify-center rounded-full ring-1 ring-inset ring-current/20 group-data-[on=false]/item:bg-stone-900/[0.04] group-data-[on=false]/item:text-stone-400 dark:group-data-[on=false]/item:bg-white/5 dark:group-data-[on=false]/item:text-stone-500", self.look.pick(ICONS), tone.fill_soft, tone.text])
        } else {
            cx(&["relative z-10 block shrink-0 rounded-full ring-4 ring-stone-900/[0.06] dark:ring-white/10 group-data-[on=false]/item:bg-transparent group-data-[on=false]/item:ring-2 group-data-[on=false]/item:ring-inset group-data-[on=false]/item:ring-stone-900/20 dark:group-data-[on=false]/item:ring-white/20", self.look.pick(DOTS), tone.fill])
        };
        part("span", crate::tw(&base, self.dot_class.as_deref())).set("aria-hidden", "true").all(self.icon.clone().map(Kid::from))
    }

    fn line(&self, class: &str, on: bool) -> Part<N> {
        let paint = match (on && self.done.is_some(), self.look.variant == Some(Variant::Dashed)) {
            (true, _) => cx(&["border-current", self.look.tone_or(Color::Primary).text]),
            (_, true) => REST_DASHED.into(),
            _ => REST.into(),
        };
        part("span", cx(&[class, &paint, if self.look.variant == Some(Variant::Dashed) { "border-dashed" } else { "" }])).set("aria-hidden", "true")
    }

    fn plain(mut self) -> Part<N> {
        let across = self.across();
        let items = self.items.take().unwrap_or_default().0;
        let total = items.len();
        let (from, to, paged) = self.inside.take().and_then(|inside| inside.cut).unwrap_or((0, total, 0));
        let far = if across { "" } else { far(self.page_size, total, FAR) };
        let (inner, outer): (Vec<&str>, Vec<&str>) = self.item_class.as_deref().unwrap_or_default().split_whitespace().partition(|word| word.rsplit(':').next().is_some_and(|word| word.starts_with("pb-")));
        let item_class = crate::tw(&cx(&["group/item relative flex min-w-0 gap-4", if across { "md:flex-1 md:flex-col md:gap-3" } else { "" }, far]), Some(&outer.join(" ")));
        let tight = crate::tw(&cx(&[self.look.pick(GAPS), "group-last/item:pb-0"]), Some(&inner.join(" ")));
        let size = self.look.pick(["text-xs", "text-sm", "text-[0.95rem]", "text-base", "text-lg"]);
        let title_class = crate::tw(&cx(&["font-semibold leading-6 text-stone-900 group-data-[on=false]/item:text-stone-500 dark:text-white dark:group-data-[on=false]/item:text-stone-400", size]), self.title_class.as_deref());
        let time_class = crate::tw(&cx(&["block text-xs font-medium leading-5 tabular-nums", MUTED]), self.time_class.as_deref());
        let text_class = crate::tw(&cx(&["mt-1 text-sm leading-6", MUTED]), self.text_class.as_deref());
        let rail = cx(&["relative flex shrink-0 flex-col items-center", if across { "md:flex-row" } else { "" }]);
        let stub = cx(&["absolute left-1/2 top-0 w-0 -translate-x-1/2 border-l-2 group-first/item:hidden", self.look.pick(if self.icon.is_some() { ICON_STUBS } else { DOT_STUBS }), if across { "md:hidden" } else { "" }]);
        let line = cx(&["w-0 flex-1 border-l-2 group-last/item:hidden", if across { "md:-mr-6 md:h-0 md:w-auto md:border-l-0 md:border-t-2" } else { "" }]);
        let empty = items.is_empty() && self.kids.is_empty();
        let rows: Vec<Part<N>> = items
            .into_iter()
            .enumerate()
            .take(to)
            .skip(from)
            .map(|(at, one)| {
                let (item, done) = (one.item, self.is_done(at));
                let lead = match (self.icon.is_some(), item.time.is_some()) {
                    (true, true) => self.look.pick(ICON_TIMES),
                    (true, false) => self.look.pick(ICON_TITLES),
                    (false, true) => "pt-0.5",
                    _ => "",
                };
                let marker = part("div", rail.clone()).add(self.line(&stub, done)).add(self.marker(&item)).add(self.line(&line, self.is_done(at + 1)));
                let body = part("div", cx(&["min-w-0 flex-1", lead, &tight, if across { "md:pb-0 md:pt-0" } else { "" }]))
                    .all(item.time.map(|time| part("time", time_class.clone()).say(time)))
                    .add(part("p", title_class.clone()).say(item.title))
                    .all(item.text.map(|text| part("p", text_class.clone()).say(text)))
                    .all((!done).then(|| part("span", "sr-only").say("(to come)")));
                let place = (paged > 0).then(|| (at + 1).to_string());
                part("li", item_class.clone()).set("data-on", done.to_string()).put("aria-setsize", place.as_ref().map(|_| paged.to_string())).put("aria-posinset", place).add(marker).add(body)
            })
            .collect();
        let none = self.empty.take().filter(|_| empty).map(|text| part("li", cx(&["text-sm", MUTED])).say(text));
        let mut root = part("ol", self.look.finish(&cx(&["relative w-full min-w-0", if across { "md:flex md:gap-6" } else { "" }]))).put("id", self.look.id.take()).when(across, "data-across", "");
        root.main = true;
        root.all(rows).all(self.kids.into_iter().map(Kid::Own)).all(none)
    }

    pub fn view(self) -> Part<N> {
        if self.simple() {
            return self.plain();
        }
        let (road, extra) = self.split();
        road.draw(extra, None)
    }

    pub fn split(mut self) -> (Road, Extra<N>) {
        let layout = self.layout();
        let all = self.items.take().unwrap_or_default().0;
        let (mut items, mut kids) = (Vec::with_capacity(all.len()), Vec::with_capacity(all.len()));
        for one in all {
            items.push(one.item);
            kids.push(one.kids);
        }
        let number = |value: Option<Num>| value.map(Num::get).filter(|value| value.is_finite());
        let filled = |text: &Option<String>| text.as_deref().is_some_and(|text| !text.trim().is_empty());
        let told = filled(&self.today);
        let Inside { clock, cut } = self.inside.take().unwrap_or_default();
        let now = self.today.take().filter(|_| told).or(clock).and_then(|today| When::read(&today));
        let total = items.len();
        let road = Road {
            layout,
            keys: names(items.iter()),
            counts: kids.iter().map(Vec::len).collect(),
            cut: cut.unwrap_or((0, total, 0)),
            icon: self.icon,
            done: number(self.done),
            empty: self.empty,
            item_class: match (matches!(layout, "list" | "compact"), far(self.page_size, total, FAR)) {
                (true, away) if !away.is_empty() => Some(cx(&[away, self.item_class.as_deref().unwrap_or_default()])),
                _ => self.item_class,
            },
            dot_class: self.dot_class,
            title_class: self.title_class,
            time_class: self.time_class,
            text_class: self.text_class,
            card_class: self.card_class,
            list_class: self.list_class,
            title: self.title,
            text: self.text,
            level: self.level,
            label: self.label,
            now,
            told,
            phased: items.iter().any(|item| item.phase.is_some()),
            tongue: tongue(self.lang.as_deref()),
            pattern: self.format,
            money: self.currency.is_some().then(|| Format::new(Some("money"), self.currency.as_deref(), self.locale.as_deref())),
            group_by: self.group_by,
            more: number(self.more).map(|more| more.max(1.0) as usize).or(asked(self.page_size).filter(|_| cut.is_none())).filter(|more| total > *more),
            more_text: self.more_text,
            less_text: self.less_text.unwrap_or_else(|| "Show less".into()),
            hours: (self.opens, self.closes),
            carrier: self.carrier,
            waits: self.loading.unwrap_or_else(|| self.look.has("loading")),
            seconds: number(self.seconds).filter(|seconds| *seconds >= 0.5).unwrap_or(5.0),
            look: self.look,
            items,
        };
        (road, Extra { kids, aside: self.aside, footer: self.footer, rest: self.kids })
    }
}

pub fn open_ended(text: &str) -> bool {
    matches!(text.trim().to_lowercase().as_str(), "now" | "today" | "present")
}

pub fn names<'a>(items: impl Iterator<Item = &'a Milestone>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for item in items {
        let name = item.key.clone().unwrap_or_else(|| item.title.clone());
        let count = seen.entry(name.clone()).and_modify(|count| *count += 1).or_insert(1);
        out.push(if *count > 1 { format!("{name} ({count})") } else { name });
    }
    out
}

#[macro_export]
macro_rules! timeline {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_timeline!([$($o)*] $b $p $a) };
    ([$($v:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start timeline Timeline; items: [$($v),*] $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start timeline Timeline; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_timeline {
    ([] [] $p:ident $a:tt) => { $crate::__timeline!(@light $p $a) };
    ([$($o:tt)*] [$b:expr] $p:ident $a:tt) => { $crate::__timeline!(@rich $p $a $b) };
    ([(story) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([(filter) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([(pick) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([(fresh) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([(sortable) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([(search) $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([filter $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([remember $($o:tt)*] [] $p:ident $a:tt) => { $crate::__timeline!(@own $p $a) };
    ([$x:tt $($o:tt)*] [] $p:ident $a:tt) => { $crate::__weigh_timeline!([$($o)*] [] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __timeline {
    (@clock $p:ident) => {
        if $p.needs_now() {
            let __now = time::now();
            let __zone = ::core::option::Option::Some("sv-SE");
            $p.set_clock(&format::date(__now, format::Style::Short, __zone), &format::time(__now, format::Style::Medium, __zone), __now);
        }
    };
    (@own $p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        $crate::__timeline!(@rich $p $a __own)
    }};
    (@rich $p:ident $a:tt $b:expr) => {{
        $crate::__timeline!(@clock $p);
        let __at: State<::std::string::String> = $b;
        let __known: State<::std::vec::Vec<::std::string::String>> = state($p.names());
        $crate::__tick_run!($crate::kit::line::Kit, $crate::kit::Timeline<Node>, $p,
            move || $crate::kit::line::Mine { at: __at.get(), known: __known.get() },
            move |__new: $crate::kit::line::Mine| {
                if __new.at != __at.get() { __at.set(__new.at) }
                if __new.known != __known.get() { __known.set(__new.known) }
            }, $a)
    }};
    (@light $p:ident $a:tt) => {{
        $crate::__timeline!(@clock $p);
        let __paged = $crate::kit::data::asked($p.page_size).map(|__size| (__size, uid(), state(1usize)));
        let __sheet = $crate::kit::data::Sheet::new($p.many(), __paged.as_ref().map(|__paged| __paged.0), __paged.as_ref().map_or(1, |__paged| __paged.2.get()));
        $p.inside.get_or_insert_with(::core::default::Default::default).cut = ::core::option::Option::Some((__sheet.from, __sheet.to, __sheet.count().unwrap_or(0)));
        if __sheet.page != __sheet.pages {
            $p.kids.clear();
        }
        if let ::core::option::Option::Some(__paged) = &__paged {
            $p.look.id.get_or_insert_with(|| ::std::format!("{}-events", __paged.1));
        }
        let __foot: ::core::option::Option<(::core::option::Option<Node>, ::core::option::Option<Node>)> = __paged.map(|(_, _, __now)| {
            ($crate::__foot!($p __sheet __now, "", $p.look.id.clone().unwrap_or_default(), "Events", "Timeline pages"), $crate::__foot_sample!($p __sheet))
        });
        let __node = $crate::kit::badge::build(
            $p.view(),
            &mut |__tag, mut __attrs, __kids, _| {
                let __key = __attrs.iter().position(|(__name, _)| *__name == "data-tl-key").map(|__at| __attrs.remove(__at).1);
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __made = Node::element(__tag, __attrs, __kids);
                match __key {
                    ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                    ::core::option::Option::None => __made,
                }
            },
            |__svg| markup(__svg),
        );
        let (__own, _) = $crate::__card!(@own $a);
        let __root = $crate::__pk_merge!(__node, __own);
        match __foot {
            ::core::option::Option::None => __root,
            ::core::option::Option::Some((__foot, __sample)) => div![class: "grid w-full min-w-0 gap-3", __root, __foot, __sample],
        }
    }};
}
