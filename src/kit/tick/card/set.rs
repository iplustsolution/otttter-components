use super::super::{part, Kid, Part};
use super::css;
use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::many_css::hue;
use crate::kit::{cx, short_hash, Card};
use crate::{Color, Look, Maybe, Num, Strs, Visual};

const LAYOUTS: [(&str, &str); 11] = [
    ("bento", "bento"), ("masonry", "masonry"), ("rail", "rail"), ("coverflow", "coverflow"), ("fan", "fan"), ("marquee", "marquee"), ("accordion", "panels"), ("pile", "pile"),
    ("list", "list"), ("stack", "deck"), ("grid", "grid"),
];
const PASSED: [&str; 45] = [
    "hover", "horizontal", "center", "cover", "inset", "reverse", "zoom", "duotone", "parallax", "like", "save", "select", "pick", "dismiss", "undo", "lift", "press", "tilt", "glare",
    "spotlight", "halo", "magnetic", "rim", "beam", "draw", "shine", "shimmer", "notch", "fold", "bar", "loading", "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal",
    "paper", "noise", "dots", "polaroid", "view", "disabled",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardItem {
    pub title: String,
    pub key: Option<String>,
    pub text: Option<String>,
    pub eyebrow: Option<String>,
    pub image: Option<String>,
    pub images: Vec<String>,
    pub alt: Option<String>,
    pub art: Option<String>,
    pub ratio: Option<String>,
    pub kind: Option<String>,
    pub icon: Option<Visual>,
    pub href: Option<String>,
    pub price: Option<String>,
    pub was: Option<String>,
    pub badge: Option<String>,
    pub ribbon: Option<String>,
    pub status: Option<String>,
    pub rating: Option<f64>,
    pub progress: Option<f64>,
    pub meta: Vec<String>,
    pub tags: Vec<String>,
    pub list: Vec<String>,
    pub groups: Vec<String>,
    pub color: Option<Color>,
    pub span: Option<f64>,
    pub rows: Option<f64>,
    pub words: Vec<&'static str>,
}

pub fn carditem(title: impl Into<String>) -> CardItem {
    CardItem { title: title.into(), ..CardItem::default() }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl Maybe) -> Self {
            self.$name = text.maybe();
            self
        }
    )*};
}

macro_rules! lists {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, all: impl Into<Strs>) -> Self {
            self.$name = all.into().0;
            self
        }
    )*};
}

macro_rules! counts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, count: impl Into<Num>) -> Self {
            self.$name = Some(count.into().get()).filter(|count| count.is_finite());
            self
        }
    )*};
}

macro_rules! marks {
    ($($name:ident)*) => {$(
        pub fn $name(mut self) -> Self {
            self.words.push(stringify!($name));
            self
        }
    )*};
}

impl CardItem {
    texts!(key text eyebrow image alt art ratio kind href price was badge ribbon status);
    lists!(images meta tags list groups);
    counts!(rating progress span rows);
    marks!(cover inset center disabled tilt neon aurora clay crystal holo terminal sketch metal paper noise dots);

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn group(mut self, group: impl Maybe) -> Self {
        self.groups.extend(group.maybe());
        self
    }

    pub fn id(&self) -> String {
        self.key.clone().unwrap_or_else(|| self.title.clone())
    }

    fn card<N>(self, look: &Look, layout: &str, name: Option<&String>) -> Card<N> {
        let some = |all: Vec<String>| (!all.is_empty()).then_some(Strs(all));
        let mut own = Look { id: None, class: None, words: look.words.iter().copied().filter(|word| PASSED.contains(word)).collect(), ..look.clone() };
        own.color = self.color.or(own.color);
        own.words.extend(self.words.iter().copied());
        let drawn = self.image.is_some() || !self.images.is_empty() || self.art.is_some();
        if layout == "panels" && drawn && !own.has("cover") {
            own.words.push("cover");
        }
        Card {
            look: own,
            value: Some(self.id()),
            title: Some(self.title),
            text: self.text,
            subtitle: self.eyebrow,
            image: self.image,
            images: some(self.images),
            alt: self.alt,
            art: self.art,
            ratio: self.ratio,
            kind: self.kind,
            icon: self.icon,
            href: self.href,
            price: self.price,
            was: self.was,
            badge_text: self.badge,
            ribbon: self.ribbon,
            status: self.status,
            rating: self.rating.map(Num),
            progress: self.progress.map(Num),
            meta: some(self.meta),
            tags: some(self.tags),
            list: some(self.list),
            span: self.span.map(Num),
            rows: self.rows.map(Num),
            name: name.cloned(),
            ..Card::default()
        }
    }
}

impl From<&str> for CardItem {
    fn from(title: &str) -> CardItem {
        carditem(title)
    }
}

impl From<String> for CardItem {
    fn from(title: String) -> CardItem {
        carditem(title)
    }
}

impl<A: Into<String>, B: Maybe> From<(A, B)> for CardItem {
    fn from((title, text): (A, B)) -> CardItem {
        carditem(title).text(text)
    }
}

impl<A: Into<String>, B: Maybe, C: Maybe> From<(A, B, C)> for CardItem {
    fn from((title, text, image): (A, B, C)) -> CardItem {
        carditem(title).text(text).image(image)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Items(pub Vec<CardItem>);

impl<P: Into<CardItem>> From<Vec<P>> for Items {
    fn from(all: Vec<P>) -> Items {
        Items(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<CardItem>, const N: usize> From<[P; N]> for Items {
    fn from(all: [P; N]) -> Items {
        Items(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<CardItem> + Clone> From<&[P]> for Items {
    fn from(all: &[P]) -> Items {
        Items(all.iter().cloned().map(Into::into).collect())
    }
}

impl<P: Into<CardItem> + Clone> From<&Vec<P>> for Items {
    fn from(all: &Vec<P>) -> Items {
        Items::from(all.as_slice())
    }
}

props! {
    Cards [
        "grid", "bento", "masonry", "rail", "stack", "fan", "marquee", "coverflow", "accordion", "pile", "list",
        "focus", "highlight", "stagger", "loose", "backwards", "filter", "sortable", "vote", "loop", "haptic", "sound",
        "hover", "horizontal", "center", "cover", "inset", "reverse", "zoom", "duotone", "parallax", "like", "save", "select", "pick", "dismiss", "undo",
        "lift", "press", "tilt", "glare", "spotlight", "halo", "magnetic", "rim", "beam", "draw", "shine", "shimmer", "notch", "fold", "bar", "loading",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper", "noise", "dots", "polaroid", "view", "disabled"
    ] {
        items: Items,
        min: Num,
        gap: Num,
        cols: Num,
        row: Num,
        tall: Num,
        seconds: Num,
        open: Num,
        ratio: String,
        kind: String,
        label: String,
        name: String,
        item_class: String,
        list_class: String,
        filter: Strs,
        all_text: String,
        groups: Strs,
        keys: Strs,
        value: Strs,
        change: Listed,
        yes: Tell,
        no: Tell,
        yes_text: String,
        no_text: String,
        empty: String,
        again_text: String,
        remember: String,
        still: Vec<bool>,
        rows: Num,
    }
}

pub struct Made<N> {
    pub focusable: bool,
    pub card: Kid<N>,
}

fn rem(number: Option<Num>, usual: f64) -> f64 {
    number.map(Num::get).filter(|number| number.is_finite() && *number >= 0.0).map_or(usual, |pixels| pixels / 16.0)
}

fn count(number: Option<Num>) -> Option<usize> {
    number.map(Num::get).filter(|number| number.is_finite()).map(|number| number.max(0.0) as usize)
}

impl<N> Cards<N> {
    pub fn layout(&self) -> &'static str {
        LAYOUTS.iter().find(|(word, _)| self.look.has(word)).map_or("grid", |(_, name)| name)
    }

    pub fn space(&self) -> (f64, f64) {
        let usual = match self.layout() {
            "coverflow" | "rail" | "marquee" => 18.0,
            "deck" => 21.0,
            "fan" => 14.0,
            "bento" => 12.0,
            _ => 16.25,
        };
        (rem(self.min, usual), rem(self.gap, 1.25))
    }

    pub fn meta(&self, at: usize) -> (String, Vec<String>) {
        let key = self.keys.as_ref().and_then(|keys| keys.get(at)).map_or_else(|| format!("card {}", at + 1), Into::into);
        let groups = self.groups.as_ref().and_then(|groups| groups.get(at)).map(|groups| groups.split(',').map(|group| group.trim().to_string()).filter(|group| !group.is_empty()).collect()).unwrap_or_default();
        (key, groups)
    }

    pub fn names(&self) -> (Vec<String>, Vec<Vec<String>>) {
        let items = self.items.iter().flat_map(|items| &items.0).map(|item| (item.id(), item.groups.clone()));
        let given = self.items.as_ref().map_or(0, |items| items.0.len());
        items.chain((given..given + self.kids.len()).map(|at| self.meta(at))).unzip()
    }

    fn sizes(&self, layout: &str, many: usize) -> (String, String) {
        let (min, gap) = self.space();
        let mut vars = format!("--cd-min:{min}rem;--cd-gap:{gap}rem");
        if let Some(cols) = count(self.cols) {
            vars.push_str(&format!(";--cd-cols:{}", cols.max(1)));
        }
        if self.row.is_some() {
            vars.push_str(&format!(";--cd-row:{}rem", rem(self.row, 12.0)));
        }
        if self.tall.is_some() {
            vars.push_str(&format!(";--cd-tall:{}rem", rem(self.tall, 24.0)));
        }
        if layout == "panels" {
            vars.push_str(&format!(";--cd-count:{many}"));
        }
        let key = short_hash(&vars);
        let rule = format!("@layer components{{[data-cd-size=\"{key}\"]{{{vars}}}}}");
        (key, rule)
    }
}

impl<N: From<String>> Cards<N> {
    pub fn made(&mut self) -> Vec<Made<N>> {
        let layout = self.layout();
        let items = self.items.take().unwrap_or_default().0;
        let name = self.name.clone().or_else(|| self.look.has("pick").then(|| format!("cards-{}", short_hash(&items.iter().map(CardItem::id).collect::<Vec<_>>().join(" ")))));
        let picked = self.value.take().map(|value| value.0);
        let mut all: Vec<Made<N>> = items
            .into_iter()
            .map(|item| {
                let (key, focusable) = (item.id(), item.href.is_some());
                let mut card: Card<N> = item.card(&self.look, layout, name.as_ref());
                if let Some(picked) = &picked {
                    for word in ["select", "pick"] {
                        if self.look.has(word) {
                            card.turn(word, picked.contains(&key));
                        }
                    }
                }
                card.ratio = card.ratio.or_else(|| self.ratio.clone());
                card.kind = card.kind.or_else(|| self.kind.clone());
                if self.item_class.is_some() {
                    card.look.class = self.item_class.clone();
                }
                Made { focusable, card: card.draw().into() }
            })
            .collect();
        all.extend(std::mem::take(&mut self.kids).into_iter().map(|kid| Made { focusable: true, card: Kid::Own(kid) }));
        all
    }

    pub fn draw(mut self) -> Part<N> {
        let layout = self.layout();
        let still = self.still.take().unwrap_or_default();
        let mut all = std::mem::take(&mut self.kids);
        let late = if layout == "marquee" { all.split_off(all.len() / 2) } else { Vec::new() };
        let many = all.len();
        let has = |word: &str| self.look.has(word);
        let (key, mut rules) = self.sizes(layout, many);
        let mut wants = vec!["set"];
        wants.extend(["bento", "masonry", "rail", "coverflow", "panels", "pile"].into_iter().filter(|name| *name == layout));
        if layout == "coverflow" {
            wants.push("rail");
        }
        for (word, name) in [("focus", "dim"), ("highlight", "glide")] {
            if has(word) {
                wants.push(name);
            }
        }
        let rows = count(self.rows).unwrap_or_default();
        let lined = layout == "grid" && !has("loose") && rows > 0;
        let class = crate::tw(&cx(&["ot-cd-list", if has("focus") { "ot-cd-dim" } else { "" }, if has("highlight") { "ot-cd-glide" } else { "" }, if has("stagger") { "ot-cd-wave" } else { "" }]), self.list_class.as_deref());
        let open = count(self.open).unwrap_or(0);
        let titles = self.keys.take().unwrap_or_default();
        let list = |all: Vec<N>, twin: bool| {
            let rows = all.into_iter().enumerate().map(|(at, card)| {
                let panel = layout == "panels";
                let still = panel && still.get(at) == Some(&true);
                part("li", if still { "focus-visible:outline-2" } else { "" }).when(panel && at == open, "data-on", "").put("data-cd-name", titles.get(at).filter(|_| panel).map(Into::into)).when(still, "tabindex", "0").add(Kid::Own(card))
            });
            let scrolls = matches!(layout, "rail" | "coverflow");
            part("ul", class.clone())
                .set("data-cd-set", layout)
                .put("aria-label", self.label.clone().filter(|_| !twin))
                .when(twin, "aria-hidden", "true")
                .when(twin, "inert", "")
                .when(scrolls, "tabindex", "0")
                .when(lined, "data-cd-lined", "")
                .put("data-cd-n", (layout == "fan").then(|| many.to_string()))
                .all(rows)
                .all(has("highlight").then(|| part("li", "ot-cd-under").set("aria-hidden", "true")))
        };
        let color = self.look.color.unwrap_or(Color::Primary);
        rules.push_str(&css::hues(color));
        if lined {
            rules.push_str(&css::lined(rows.max(3) + 1));
        }
        if has("stagger") {
            rules.push_str(&css::stagger(many));
        }
        if layout == "fan" {
            rules.push_str(&css::fan(many));
        }
        if layout == "pile" {
            let steps: String = (1..many).map(|at| format!("[data-cd-set=pile]>:nth-child({}){{--cd-k:{at}}}", at + 1)).collect();
            rules.push_str(&format!("@layer components{{{steps}}}"));
        }
        let lists = if layout == "marquee" {
            let seconds = self.seconds.map(Num::get).filter(|seconds| seconds.is_finite() && *seconds > 0.0).unwrap_or(many.max(1) as f64 * 7.0);
            rules.push_str(&css::marquee(seconds));
            part("div", "ot-cd-belt").set("data-cd-pace", format!("{seconds}").replace('.', "-")).when(has("backwards"), "data-cd-back", "").when(self.label.is_some(), "role", "group").put("aria-label", self.label.clone()).add(list(all, false)).add(list(late, true))
        } else {
            list(all, false)
        };
        let base = cx(&["ot-cd-set relative w-full min-w-0 [container:ot-cd/inline-size]", css::MIXES, if matches!(layout, "rail" | "coverflow") { "ot-cd-rails" } else { "" }]);
        let mut root = part("div", crate::tw(&base, self.look.class.as_deref())).put("id", self.look.id.clone()).set("data-cd-size", key).set("data-cd-hue", hue(color)).add(lists);
        root.main = true;
        if layout == "rail" {
            root = root.add(part("div", "ot-cd-far-bar").set("aria-hidden", "true").add(part("i", "")));
        }
        root.add(part("style", "").say(css::sheet(&wants) + &rules))
    }
}

#[macro_export]
macro_rules! cards {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_cards!([$($o)*] $b $p $a) };
    ([$($n:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start cards Cards; items: $crate::kit::card::set::Items(::std::vec![$($crate::CardItem::from($n)),*]) $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start cards Cards; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_cards {
    ([] [] $p:ident $a:tt) => { $crate::__cards!(@light $p $a [] []) };
    ([] [$b:expr] $p:ident $a:tt) => { $crate::__cards!(@light $p $a [$b] []) };
    ([(pick) $($o:tt)*] [$b:expr] $p:ident $a:tt) => { $crate::__cards!(@one $p $a $b) };
    ([(stack) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__cards!(@deck $p $a $b) };
    ([(sortable) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__cards!(@order $p $a $b) };
    ([(filter) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__cards!(@filter [$($o)*] $b $p $a) };
    ([filter $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__cards!(@filter [$($o)*] $b $p $a) };
    ([$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_cards!([$($o)*] $b $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cards {
    (@filter [] $b:tt $p:ident $a:tt) => { $crate::__cards!(@tabs $p $a $b) };
    (@filter [(sortable) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__cards!(@order $p $a $b) };
    (@filter [$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__cards!(@filter [$($o)*] $b $p $a) };
    (@one $p:ident $a:tt $b:expr) => {{
        let __bound: State<::std::string::String> = $b;
        $p.value = ::core::option::Option::Some(::std::vec![__bound.get()].into());
        let __hear = ::core::option::Option::Some(::otttter::EventHandler::new(move |__event: ::otttter::Event| __bound.set(__event.value)));
        $crate::__cards!(@paint $p $a __hear)
    }};
    (@light $p:ident $a:tt [] []) => {{
        let __hear: ::core::option::Option<::otttter::EventHandler> = ::core::option::Option::None;
        $crate::__cards!(@paint $p $a __hear)
    }};
    (@light $p:ident $a:tt [$b:expr] []) => {{
        let __bound: State<::std::vec::Vec<::std::string::String>> = $b;
        if !$p.look.has("select") { $p.look.words.push("select"); }
        $p.value = ::core::option::Option::Some(__bound.get().into());
        let __hear = ::core::option::Option::Some(::otttter::EventHandler::new(move |__event: ::otttter::Event| __bound.update(|__list| $crate::kit::card::choose(__list, &__event.value, __event.checked))));
        $crate::__cards!(@paint $p $a __hear)
    }};
    (@paint $p:ident $a:tt $hear:ident) => {{
        fn __rows(__node: &Node) -> ::core::option::Option<usize> {
            fn __class(__node: &Node) -> (&str, &[Node]) {
                match __node {
                    Node::Element { attrs: __attrs, children: __kids, .. } => (__attrs.iter().find(|__attr| __attr.name == "class").and_then(|__attr| if let ::otttter::Value::Text(__text) = &__attr.value { ::core::option::Option::Some(__text.as_str()) } else { ::core::option::Option::None }).unwrap_or_default(), __kids),
                    _ => ("", &[]),
                }
            }
            let (__own, __kids) = __class(__node);
            if !__own.starts_with("ot-cd ") {
                return ::core::option::Option::None;
            }
            let __main = __kids.iter().map(__class).find(|(__name, _)| __name.starts_with("ot-cd-main"))?;
            let __body = __main.1.iter().map(__class).find(|(__name, _)| __name.starts_with("ot-cd-body"))?;
            ::core::option::Option::Some(__body.1.iter().map(|__kid| if let Node::Fragment(__all) = __kid { __all.len() } else { 1 }).sum())
        }
        if $p.items.is_some() {
            $p.keys = ::core::option::Option::Some($p.names().0.into());
        }
        let __all = $p.made();
        $p.still = ::core::option::Option::Some(__all.iter().map(|__one| !__one.focusable).collect());
        let __made = __all.into_iter().map(|__one| $crate::__cards!(@node __one.card, $hear)).collect::<::std::vec::Vec<Node>>();
        let __lines: ::core::option::Option<::std::vec::Vec<usize>> = __made.iter().map(__rows).collect();
        $p.rows = __lines.and_then(|__all| __all.into_iter().max()).map(::core::convert::Into::into);
        if $p.look.has("marquee") {
            let __twin = __made.clone();
            $p.kids = __made.into_iter().chain(__twin).collect();
        } else {
            $p.kids = __made;
        }
        let __node = $crate::__cards!(@node $crate::kit::tick::Kid::Part($p.draw()), $hear);
        let (__own, _) = $crate::__card!(@own $a);
        $crate::__pk_merge!(__node, __own)
    }};
    (@node $kid:expr, $hear:ident) => {
        match $kid {
            $crate::kit::tick::Kid::Own(__own) => __own,
            $crate::kit::tick::Kid::Part(__part) => $crate::kit::badge::build(
                __part,
                &mut |__tag, __attrs, __kids, _| {
                    let __picks = __attrs.iter().any(|(__name, __value)| *__name == "data-cd-do" && (__value == "select" || __value == "pick"));
                    let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                    if let (true, ::core::option::Option::Some(__call)) = (__picks, &$hear) {
                        __attrs.push(::otttter::Attr { name: "change", value: ::otttter::Value::Handler(__call.clone()) });
                    }
                    Node::element(__tag, __attrs, __kids)
                },
                |__svg| markup(__svg),
            ),
            _ => Node::Fragment(::std::vec::Vec::new()),
        }
    };
    (@ready $p:ident) => {
        let (__keys, __groups) = $p.names();
        $p.keys = ::core::option::Option::Some(__keys.into());
        $p.groups = ::core::option::Option::Some(__groups.into_iter().map(|__all| __all.join(",")).collect::<::std::vec::Vec<_>>().into());
        let __hear: ::core::option::Option<::otttter::EventHandler> = ::core::option::Option::None;
        $p.kids = $p.made().into_iter().map(|__one| $crate::__cards!(@node __one.card, __hear)).collect();
    };
    (@deck $p:ident $a:tt []) => {{
        let __own: State<usize> = state(0);
        $crate::__cards!(@deck $p $a [__own])
    }};
    (@deck $p:ident $a:tt [$b:expr]) => {{
        let __bound: State<usize> = $b;
        $crate::__cards!(@ready $p);
        $crate::__tick_run!($crate::kit::card::rich::Kit, $crate::kit::Cards<Node>, $p,
            move || ::std::vec![__bound.get().to_string()],
            move |__new: ::std::vec::Vec<::std::string::String>| if let ::core::option::Option::Some(__at) = __new.first().and_then(|__at| __at.parse().ok()) { __bound.set(__at) }, $a)
    }};
    (@tabs $p:ident $a:tt []) => {{
        let __own: State<::std::string::String> = state(::std::string::String::new());
        $crate::__cards!(@tabs $p $a [__own])
    }};
    (@tabs $p:ident $a:tt [$b:expr]) => {{
        let __bound: State<::std::string::String> = $b;
        $crate::__cards!(@ready $p);
        $crate::__tick_run!($crate::kit::card::rich::Kit, $crate::kit::Cards<Node>, $p,
            move || ::std::vec![__bound.get()],
            move |__new: ::std::vec::Vec<::std::string::String>| __bound.set(__new.into_iter().next().unwrap_or_default()), $a)
    }};
    (@order $p:ident $a:tt []) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        $crate::__cards!(@order $p $a [__own])
    }};
    (@order $p:ident $a:tt [$b:expr]) => {{
        let __bound: State<::std::vec::Vec<::std::string::String>> = $b;
        $crate::__cards!(@ready $p);
        $crate::__tick_run!($crate::kit::card::rich::Kit, $crate::kit::Cards<Node>, $p, __bound, $a)
    }};
}
