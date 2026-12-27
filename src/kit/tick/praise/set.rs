use super::super::{part, plural, Act, Kid, Part};
use super::item::{average, spread, step, Praise, Praises, Voted};
use super::rich::{Deed, Mood};
use super::{css, fold_tap, number, numeral, score_text, stars, Testimonial, KINDS, SKINS};
use crate::kit::entry::Tell;
use crate::kit::many_css::hue;
use crate::kit::text::level_of;
use crate::kit::{cx, grouped};
use crate::{icons, Color, Look, Num, Nums, Strs, Visual};

const LAYOUTS: [&str; 11] = ["wall", "marquee", "carousel", "coverflow", "stack", "spotlight", "orbit", "logos", "bento", "list", "grid"];
const PASSED: [&str; 7] = ["center", "plain", "lift", "beam", "shine", "typed", "like"];
const FULL: usize = 6;
const TALL: usize = 9;

props! {
    Testimonials [
        "wall", "marquee", "carousel", "coverflow", "stack", "spotlight", "orbit", "logos", "grid", "bento", "list",
        "summary", "aside", "filter", "search", "sort", "focus", "stagger", "backwards", "vertical", "autoplay", "open",
        "center", "plain", "lift", "beam", "shine", "typed", "like",
        "hero", "split", "cover", "bubble", "post", "strip", "letter", "note", "film", "case", "stamp", "compact",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"
    ] {
        items: Praises,
        title: String,
        text: String,
        level: Num,
        min: Num,
        gap: Num,
        cols: Num,
        rows: Num,
        height: Num,
        seconds: Num,
        average: Num,
        total: Num,
        spread: Nums,
        unit: Strs,
        filter: Strs,
        all_text: String,
        search_text: String,
        sort_texts: Strs,
        clear_text: String,
        empty: String,
        more_text: String,
        less_text: String,
        label: String,
        mark_style: String,
        quotes: String,
        lines: Num,
        item_class: String,
        list_class: String,
        onpick: Tell,
        onlike: Voted,
        onhelpful: Voted,
    }
}

pub struct Cell<N> {
    pub key: String,
    pub span: bool,
    pub tall: bool,
    pub card: Kid<N>,
}

pub struct Frame {
    pub look: Look,
    pub layout: &'static str,
    pub items: Vec<Praise>,
    pub keys: Vec<String>,
    pub seconds: Option<f64>,
    pub topics: Vec<String>,
    pub all_text: String,
    pub search_text: String,
    pub sort_texts: Vec<String>,
    pub clear_text: String,
    pub empty: String,
    pub label: Option<String>,
    pub units: (String, String),
    title: Option<String>,
    text: Option<String>,
    level: Option<Num>,
    min: f64,
    gap: f64,
    cols: Option<usize>,
    rows: usize,
    height: Option<f64>,
    average: Option<f64>,
    total: Option<f64>,
    spread: Option<[f64; 5]>,
    more_text: String,
    less_text: String,
    mark_style: Option<String>,
    quotes: Option<String>,
    lines: Option<Num>,
    item_class: Option<String>,
    list_class: Option<String>,
}

fn plain(value: f64) -> String {
    format!("{}", (value * 1000.0).round() / 1000.0)
}

impl<N> Testimonials<N> {
    pub fn frame(&mut self) -> Frame {
        let layout = LAYOUTS.iter().copied().find(|word| self.look.has(word)).unwrap_or("grid");
        let or = |text: Option<String>, usual: &str| text.unwrap_or_else(|| usual.into());
        let items = self.items.take().unwrap_or_default().0;
        let mut keys: Vec<String> = Vec::new();
        for item in &items {
            let key = item.id();
            let key = if keys.contains(&key) { format!("{key} {}", keys.len() + 1) } else { key };
            keys.push(key);
        }
        let mut topics = self.filter.take().map(|all| all.0).unwrap_or_default();
        if topics.is_empty() {
            for topic in items.iter().flat_map(|item| &item.topics) {
                if !topics.contains(topic) {
                    topics.push(topic.clone());
                }
            }
        }
        let mut sort_texts: Vec<String> = ["Suggested", "Newest", "Highest", "Lowest", "Most helpful"].map(Into::into).into();
        for (usual, own) in sort_texts.iter_mut().zip(self.sort_texts.take().unwrap_or_default().0) {
            *usual = own;
        }
        let mut units = self.unit.take().unwrap_or_default().0.into_iter();
        let one = units.next();
        let many = units.next().or_else(|| one.clone());
        let rem = |value: Option<Num>, usual: f64| number(value).filter(|value| *value >= 0.0).map_or(usual, |pixels| pixels / 16.0);
        let usual = match layout {
            "spotlight" | "logos" | "orbit" => 40.0,
            "stack" => 27.0,
            "marquee" | "wall" | "bento" => 19.0,
            _ => 20.0,
        };
        Frame {
            layout,
            keys,
            topics,
            sort_texts,
            all_text: or(self.all_text.take(), "All"),
            search_text: or(self.search_text.take(), "Search reviews"),
            clear_text: or(self.clear_text.take(), "Clear filters"),
            empty: or(self.empty.take(), "No reviews match"),
            more_text: or(self.more_text.take(), "Show more"),
            less_text: or(self.less_text.take(), "Show less"),
            units: (or(one, "review"), or(many, "reviews")),
            label: self.label.take(),
            title: self.title.take(),
            text: self.text.take(),
            level: self.level,
            seconds: number(self.seconds).filter(|seconds| *seconds > 0.0),
            min: rem(self.min, usual),
            gap: rem(self.gap, 1.25),
            cols: number(self.cols).filter(|cols| *cols >= 1.0).map(|cols| cols.min(12.0) as usize),
            rows: number(self.rows).map_or(if self.look.has("vertical") { 3 } else { 1 }, |rows| rows.clamp(1.0, 6.0) as usize),
            height: number(self.height).filter(|height| *height > 0.0).map(|pixels| pixels / 16.0),
            average: number(self.average),
            total: number(self.total),
            spread: self.spread.take().map(|all| {
                let mut out = [0.0; 5];
                out.iter_mut().zip(all.0).for_each(|(slot, count)| *slot = if count.is_finite() { count.max(0.0) } else { 0.0 });
                out
            }),
            mark_style: self.mark_style.take(),
            quotes: self.quotes.take(),
            lines: self.lines,
            item_class: self.item_class.take(),
            list_class: self.list_class.take(),
            look: std::mem::take(&mut self.look),
            items,
        }
    }
}

impl Frame {
    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn card<N>(&self, at: usize, still: bool, more: &[&'static str], hits: &[String]) -> Testimonial<N> {
        let mut look = Look { id: None, class: self.item_class.clone(), words: self.look.words.iter().copied().filter(|word| KINDS.contains(word) || SKINS.contains(word) || PASSED.contains(word)).collect(), ..self.look.clone() };
        let own = self.items[at].words.iter().any(|word| KINDS.contains(word)) || look.words.iter().any(|word| KINDS.contains(word));
        look.words.extend(more.iter().copied().filter(|word| !own || !KINDS.contains(word)));
        let mut card: Testimonial<N> = self.items[at].clone().card(&look);
        card.key = Some(self.keys[at].clone());
        card.mark_style = self.mark_style.clone();
        card.quotes = self.quotes.clone();
        card.lines = self.lines;
        card.still = still.then_some(true);
        card.hits = (!hits.is_empty()).then(|| Strs(hits.to_vec()));
        card
    }

    pub fn cells<N>(&self, shown: &[usize], still: bool, hits: &[String]) -> Vec<Cell<N>> {
        shown
            .iter()
            .map(|at| {
                let item = &self.items[*at];
                let more: &[&'static str] = if self.layout == "list" { &["plain"] } else { &[] };
                Cell { key: self.keys[*at].clone(), span: item.span > 1, tall: item.rows > 1, card: self.card::<N>(*at, still, more, hits).draw().into() }
            })
            .collect()
    }

    pub fn list<N>(&self, mut cells: Vec<Cell<N>>, live: bool) -> Part<N> {
        let many = cells.len();
        if self.layout == "bento" && !cells.iter().any(|cell| cell.span || cell.tall) {
            let wide: &[usize] = match (many, many % 3) {
                (0..=3, _) => &[],
                (_, 0) => &[0, 3, 4],
                (_, 1) => &[0, usize::MAX],
                _ => &[0],
            };
            for at in wide {
                cells[(*at).min(many - 1)].span = true;
            }
        }
        let scrolls = matches!(self.layout, "carousel" | "coverflow");
        let class = crate::tw(if scrolls { "ot-qt-list ot-qt-rail" } else { "ot-qt-list" }, self.list_class.as_deref());
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "What customers say".into());
        let list = part("ul", class)
            .set("data-qt-set", self.layout)
            .set("aria-label", label)
            .when(scrolls, "tabindex", "0")
            .when(live, "data-live", "")
            .when(self.has("focus"), "data-qt-dim", "")
            .when(self.has("stagger") && !live && !scrolls, "data-qt-wave", "")
            .all(cells.into_iter().map(|cell| part("li", "").key(cell.key).when(cell.span, "data-qt-span", "").when(cell.tall, "data-qt-rows", "").add(cell.card)));
        if self.layout != "wall" || (self.height.is_none() && many <= TALL) {
            return list;
        }
        let tap = fold_tap("ot-qt-broad", format!("{}: {}", self.more_text, self.units.1), self.more_text.clone(), self.less_text.clone(), self.has("open"));
        part("div", "ot-qt-fold").key("fold").set("data-qt-wide", "").set("data-qt-tall", plain(self.height.unwrap_or(40.0))).add(part("div", "ot-qt-clip ot-qt-wall").add(list)).add(tap)
    }

    fn passing<N>(&self, at: usize, still: bool) -> Kid<N> {
        let mut card = self.card::<N>(at, still, &[], &[]);
        (card.likes, card.helpful) = (None, None);
        card.look.words.retain(|word| *word != "like");
        card.draw().into()
    }

    fn belts<N: Clone>(&self, kids: &[N]) -> Part<N> {
        let many = self.items.len() + kids.len();
        let rows = self.rows.min(many.max(1));
        let label = self.label.clone().or_else(|| self.title.clone()).unwrap_or_else(|| "What customers say".into());
        let belts = (0..rows).map(|row| {
            let mine: Vec<usize> = (0..many).filter(|at| at % rows == row).collect();
            let run = |twin: bool| {
                part("ul", "").when(twin, "inert", "").all(mine.iter().map(|at| {
                    let card = if *at < self.items.len() { self.passing(*at, twin) } else { Kid::Own(kids[*at - self.items.len()].clone()) };
                    part("li", "").add(card)
                }))
            };
            let copies = 1 + (FULL + mine.len() - 1) / mine.len().max(1);
            let pace = self.seconds.unwrap_or(mine.len() as f64 * 8.0) * [1.0, 1.18, 1.08][row % 3];
            let turn = (row % 2 == 1) != self.has("backwards");
            part("div", "ot-qt-belt").set("data-qt-pace", plain(pace)).when(turn, "data-qt-turn", "").all((0..copies).map(|copy| run(copy > 0)))
        });
        part("div", crate::tw("ot-qt-belts", self.list_class.as_deref()))
            .when(self.has("vertical"), "data-qt-down", "")
            .set("data-qt-tall", plain(self.height.unwrap_or(36.0)))
            .set("role", "group")
            .set("aria-label", label)
            .set("tabindex", "0")
            .all(belts)
    }

    pub fn head<N>(&self) -> Option<Part<N>> {
        if self.title.is_none() && self.text.is_none() {
            return None;
        }
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.level, 2)) - 1];
        let title = self.title.clone().map(|title| part(tag, "text-balance text-3xl font-semibold leading-tight tracking-[-0.03em] text-stone-950 sm:text-4xl dark:text-white").say(title));
        let text = self.text.clone().map(|text| part("p", "text-pretty text-base leading-7 text-stone-600 dark:text-stone-300").say(text));
        Some(part("div", if self.has("aside") || self.layout == "list" { "grid max-w-2xl gap-3" } else { "mx-auto grid max-w-2xl gap-3 text-center" }).key("head").all(title).all(text))
    }

    pub fn summary<N>(&self, picks: Option<&Mood>) -> Option<Part<N>> {
        if !(self.has("summary") || self.has("aside") || self.average.is_some() || self.spread.is_some()) {
            return None;
        }
        let own = spread(&self.items);
        let shares = self.spread.unwrap_or(own);
        let sum: f64 = shares.iter().sum();
        let worked = if self.spread.is_some() && sum > 0.0 { Some(shares.iter().enumerate().map(|(at, count)| (5 - at) as f64 * count).sum::<f64>() / sum) } else { average(&self.items) };
        let score = self.average.or(worked).unwrap_or(0.0).clamp(0.0, 5.0);
        let total = self.total.unwrap_or(if sum > 0.0 { sum } else { self.items.len() as f64 });
        let said = format!("{} {}", grouped(total), if total == 1.0 { &self.units.0 } else { &self.units.1 });
        let big = part("div", "grid gap-2.5")
            .add(part("div", "ot-qt-average text-stone-950 dark:text-white").add(numeral(&format!("{score:.1}"))))
            .add(stars(score, "h-5 text-amber-400", true))
            .add(part("p", "text-sm text-stone-600 dark:text-stone-300").say(said));
        let rows = shares.iter().enumerate().map(|(at, count)| {
            let star = 5 - at;
            let level = if sum > 0.0 { count / sum * 100.0 } else { 0.0 };
            let bar = format!("<svg viewBox=\"0 0 100 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"{level:.2}\" height=\"1\" fill=\"currentColor\"/></svg>");
            let name = format!("{}, {} {}", plural(star, "star", "stars"), grouped(*count), self.units.1);
            let cells = [
                part("span", "").set("aria-hidden", "true").say(star.to_string()).add(Kid::Draw("<svg viewBox=\"0 0 20 20\" width=\"13\" height=\"13\" fill=\"#f59e0b\" aria-hidden=\"true\"><path d=\"M10 1.8l2.5 5.2 5.7.8-4.1 4 1 5.7-5.1-2.7-5.1 2.7 1-5.7-4.1-4 5.7-.8z\"/></svg>".into())),
                part("span", "ot-qt-bar").set("aria-hidden", "true").add(Kid::Draw(bar)),
                part("span", "").set("aria-hidden", "true").say(grouped(*count)),
            ];
            match picks {
                Some(mood) => part("li", "").add(part("button", "ot-qt-share").set("type", "button").on("click", Act::Praise(Deed::Star(star))).set("aria-pressed", (mood.star == star).to_string()).set("aria-label", name).when(own[at] == 0.0, "aria-disabled", "true").all(cells)),
                None => part("li", "relative").add(part("span", "sr-only").say(name)).add(part("div", "ot-qt-share").all(cells)),
            }
        });
        Some(part("div", "ot-qt-sum").key("sum").add(big).add(part("ul", "ot-qt-shares").all(rows)))
    }

    pub fn root<N>(&self) -> Part<N> {
        let base = cx(&["ot-qt-set grid w-full min-w-0 gap-8 text-stone-950 dark:text-white", css::MIXES]);
        let mut root = part("section", crate::tw(&base, self.look.class.as_deref()))
            .put("id", self.look.id.clone())
            .put("aria-label", self.label.clone().or_else(|| self.title.clone()))
            .set("data-qt-hue", hue(self.look.color.unwrap_or(Color::Primary)))
            .set("data-qt-min", plain(self.min))
            .set("data-qt-gap", plain(self.gap))
            .put("data-qt-cols", self.cols.map(|cols| cols.to_string()));
        root.main = true;
        root
    }

    pub fn sheet<N>(&self, root: &Part<N>) -> Part<N> {
        let borrowed: Vec<&'static str> = [("beam", "beam"), ("shine", "glint")].into_iter().filter(|(word, _)| self.has(word)).map(|(_, name)| name).collect();
        part("style", "").key("sheet").say(css::sheet(root, &[], &borrowed))
    }

    pub fn room<N>(&self, sum: Option<Part<N>>, main: Part<N>) -> Part<N> {
        let aside = self.has("aside") && sum.is_some();
        part("div", "ot-qt-room grid min-w-0 grid-cols-1 gap-8").key("room").when(aside, "data-qt-aside", "").all(sum).add(main)
    }

    pub fn matches(&self, topic: &str, mood: &Mood) -> Vec<usize> {
        let mut shown: Vec<usize> = (0..self.items.len())
            .filter(|at| {
                let item = &self.items[*at];
                let topical = topic.is_empty() || item.topics.iter().any(|own| own == topic);
                topical && (mood.star == 0 || item.stars.map(step) == Some(mood.star)) && item.holds(&mood.query)
            })
            .collect();
        let score = |at: &usize| self.items[*at].stars.unwrap_or(0.0);
        let date = |at: &usize| self.items[*at].date.as_deref().and_then(super::item::age).unwrap_or(i64::MIN);
        let votes = |at: &usize| self.items[*at].helpful.or(self.items[*at].likes).unwrap_or(0.0);
        match mood.sort {
            1 => shown.sort_by_key(|at| std::cmp::Reverse(date(at))),
            2 => shown.sort_by(|one, two| score(two).total_cmp(&score(one))),
            3 => shown.sort_by(|one, two| score(one).total_cmp(&score(two))),
            4 => shown.sort_by(|one, two| votes(two).total_cmp(&votes(one))),
            _ => {}
        }
        shown
    }

    pub fn sorts(&self) -> Vec<usize> {
        let any = |test: fn(&Praise) -> bool| self.items.iter().any(test);
        let mut out = vec![0];
        out.extend(any(|item| item.date.is_some()).then_some(1));
        if any(|item| item.stars.is_some()) {
            out.extend([2, 3]);
        }
        out.extend(any(|item| item.helpful.is_some() || item.likes.is_some()).then_some(4));
        out
    }
}

impl<N: Clone> Testimonials<N> {
    pub fn draw(mut self) -> Part<N> {
        let kids = std::mem::take(&mut self.kids);
        let frame = self.frame();
        let main = if frame.layout == "marquee" {
            frame.belts(&kids)
        } else {
            let all: Vec<usize> = (0..frame.items.len()).collect();
            let mut cells = frame.cells(&all, false, &[]);
            let many = cells.len();
            cells.extend(kids.into_iter().enumerate().map(|(at, kid)| Cell { key: format!("own {}", many + at), span: false, tall: false, card: Kid::Own(kid) }));
            frame.list(cells, false)
        };
        let root = frame.root().all(frame.head()).add(frame.room(frame.summary(None), main));
        let sheet = frame.sheet(&root);
        root.add(sheet)
    }
}

pub fn icon<N>(icon: icons::Icon) -> Kid<N> {
    Kid::from(Visual::from(icon))
}

pub fn spoken(item: &Praise) -> String {
    match item.stars {
        Some(score) => format!("{}, {} stars", item.who(), score_text(score)),
        None => item.who(),
    }
}

#[macro_export]
macro_rules! testimonials {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_praises!($o $b $p $a) };
    ([$($n:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start testimonials Testimonials; items: $crate::kit::praise::item::Praises(::std::vec![$($crate::Praise::from($n)),*]) $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start testimonials Testimonials; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_praises {
    ([] $b:tt $p:ident $a:tt) => {{
        let __reel: ::core::option::Option<(State<$crate::kit::praise::Reel>, ::std::string::String)> = ::core::option::Option::None;
        $crate::__praise!($p $a __reel)
    }};
    ([(filter) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    ([(search) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    ([(sort) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    ([filter $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    ([$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@turn $b $p $a) };
    (@place [] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@topic $b $p $a) };
    (@place [(filter) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    (@place [(search) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    (@place [(sort) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    (@place [filter $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@place [$($o)*] $b $p $a) };
    (@place [$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_praises!(@turn $b $p $a) };
    (@topic [] $p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state(::std::string::String::new());
        $crate::__weigh_praises!(@topic [__own] $p $a)
    }};
    (@topic [$b:expr] $p:ident $a:tt) => {{
        let __bound: State<::std::string::String> = $b;
        $crate::__tick_run!($crate::kit::praise::rich::Kit, $crate::kit::Testimonials<Node>, $p, __bound, $a)
    }};
    (@turn [] $p:ident $a:tt) => {{
        let __own: State<usize> = state(0);
        $crate::__weigh_praises!(@turn [__own] $p $a)
    }};
    (@turn [$b:expr] $p:ident $a:tt) => {{
        let __bound: State<usize> = $b;
        $crate::__tick_run!($crate::kit::praise::rich::Kit, $crate::kit::Testimonials<Node>, $p,
            move || ::std::string::ToString::to_string(&__bound.get()),
            move |__new: ::std::string::String| if let ::core::result::Result::Ok(__at) = __new.parse() { __bound.set(__at) }, $a)
    }};
}
