use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::presence::{presence, Presence};
use crate::kit::sect::Run;
use crate::{icons, Color, Maybe, Num, Strs, Visual};

mod light;
mod rich;

pub use light::{light, Maker};
pub use rich::{Deed, Ghost, Kit, Mood};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Person {
    pub name: String,
    pub src: Option<String>,
    pub text: Option<String>,
    pub status: Option<String>,
    pub href: Option<String>,
    pub mark: Option<String>,
    pub group: Option<String>,
    pub count: Option<f64>,
    pub level: Option<f64>,
    pub color: Option<Color>,
    pub icon: Option<Visual>,
    pub art: Option<String>,
    pub ring: bool,
    pub speaking: bool,
}

pub fn person(name: impl Into<String>) -> Person {
    Person { name: name.into(), ..Person::default() }
}

impl Person {
    pub fn src(mut self, src: impl Maybe) -> Self {
        self.src = src.maybe();
        self
    }

    pub fn text(mut self, text: impl Maybe) -> Self {
        self.text = text.maybe();
        self
    }

    pub fn status(mut self, status: impl Maybe) -> Self {
        self.status = status.maybe();
        self
    }

    pub fn href(mut self, href: impl Maybe) -> Self {
        self.href = href.maybe();
        self
    }

    pub fn mark(mut self, mark: impl Maybe) -> Self {
        self.mark = mark.maybe();
        self
    }

    pub fn group(mut self, group: impl Maybe) -> Self {
        self.group = group.maybe();
        self
    }

    pub fn count(mut self, count: impl Into<Num>) -> Self {
        self.count = Some(count.into().get()).filter(|count| count.is_finite());
        self
    }

    pub fn level(mut self, level: impl Into<Num>) -> Self {
        self.level = Some(level.into().get()).filter(|level| level.is_finite()).map(|level| level.clamp(0.0, 1.0));
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn art(mut self, art: impl Maybe) -> Self {
        self.art = art.maybe();
        self
    }

    pub fn drawn(&self, group: Option<&str>) -> Option<String> {
        self.art.as_deref().or(group).map(str::trim).filter(|art| !matches!(*art, "" | "none")).map(Into::into)
    }

    pub fn ring(mut self) -> Self {
        self.ring = true;
        self
    }

    pub fn speaking(mut self) -> Self {
        self.speaking = true;
        self
    }

    pub fn lead(self) -> Self {
        self.mark("leader")
    }

    pub fn presence(&self) -> Option<Presence> {
        self.status.as_deref().map(|status| presence(status).unwrap_or_else(|| presence("offline").unwrap_or(crate::kit::presence::PRESENCES[4])))
    }

    pub fn here(&self) -> bool {
        self.presence().is_some_and(|presence| !matches!(presence.key, "away" | "offline" | "vacation" | "unknown" | "down"))
    }

    pub fn tint(&self) -> Color {
        self.color.unwrap_or_else(|| Color::from_text(&self.name))
    }
}

macro_rules! named {
    ($($ty:ty),*) => {$(
        impl From<$ty> for Person {
            fn from(name: $ty) -> Person {
                person(name.to_string())
            }
        }
    )*};
}
named!(&str, &&str, String, &String);

impl<A: Into<String>, B: Maybe> From<(A, B)> for Person {
    fn from((name, src): (A, B)) -> Person {
        person(name).src(src)
    }
}

impl<A: Into<String>, B: Maybe, C: Maybe> From<(A, B, C)> for Person {
    fn from((name, src, status): (A, B, C)) -> Person {
        person(name).src(src).status(status)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct People(pub Vec<Person>);

impl<P: Into<Person>, const N: usize> From<[P; N]> for People {
    fn from(all: [P; N]) -> People {
        People(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Person>> From<Vec<P>> for People {
    fn from(all: Vec<P>) -> People {
        People(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Person> + Clone> From<&[P]> for People {
    fn from(all: &[P]) -> People {
        People(all.iter().cloned().map(Into::into).collect())
    }
}

impl<P: Into<Person> + Clone> From<&Vec<P>> for People {
    fn from(all: &Vec<P>) -> People {
        People::from(all.as_slice())
    }
}

impl<P: Into<Person> + Clone, const N: usize> From<&[P; N]> for People {
    fn from(all: &[P; N]) -> People {
        People::from(all.as_slice())
    }
}

impl From<Strs> for People {
    fn from(all: Strs) -> People {
        People::from(all.0)
    }
}

impl From<&str> for People {
    fn from(name: &str) -> People {
        People(vec![person(name)])
    }
}

impl From<String> for People {
    fn from(name: String) -> People {
        People(vec![person(name)])
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Texts(pub Vec<(String, String)>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for Texts {
    fn from(all: [(A, B); N]) -> Texts {
        Texts(all.into_iter().map(|(key, text)| (key.into(), text.into())).collect())
    }
}

impl<A: Into<String>, B: Into<String>> From<Vec<(A, B)>> for Texts {
    fn from(all: Vec<(A, B)>) -> Texts {
        Texts(all.into_iter().map(|(key, text)| (key.into(), text.into())).collect())
    }
}

props! {
    Avatars [
        "spread", "tight", "loose", "first", "last", "lift", "tips", "below", "named", "grid", "orbit", "spin", "pile", "honeycomb", "list", "ranked", "cascade", "tile", "cursors",
        "fit", "capsule", "typing", "online", "short", "expand", "everyone", "loading", "pop", "ring", "bordered", "disabled", "pick", "single", "assign", "search", "removable",
        "sortable", "haptic", "sound", "neon", "aurora", "holo", "clay", "crystal", "sketch", "metal"
    ] {
        names: People,
        srcs: Strs,
        art: String,
        max: Num,
        total: Num,
        label: String,
        cols: Num,
        spell: Num,
        say: String,
        before: String,
        text: String,
        online: Num,
        add: String,
        add_href: String,
        more_href: String,
        onadd: Run,
        center: Visual,
        progress: Num,
        status: String,
        empty: String,
        texts: Texts,
        loading: bool,
        value: Strs,
        most: Num,
        name: String,
        remember: String,
        placeholder: String,
        change: Listed,
        added: Tell,
        removed: Tell,
        more_class: String,
        item_class: String,
        text_class: String,
        panel_class: String,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Avatars { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

const TALLEST: usize = 999;

impl<N> Avatars<N> {
    fn bare(self) -> Avatars<()> {
        bare!(self: names srcs art max total label cols spell say before text online add add_href more_href onadd center progress status empty texts loading value most name
            remember placeholder change added removed more_class item_class text_class panel_class)
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn busy(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn word<'a>(&'a self, key: &'a str) -> &'a str {
        self.texts.iter().flat_map(|texts| &texts.0).find(|(name, _)| name == key).map_or(key, |(_, text)| text)
    }

    fn people(&mut self) -> Vec<Person> {
        let mut people = self.names.take().unwrap_or_default().0;
        for (person, src) in people.iter_mut().zip(self.srcs.iter().flat_map(Strs::iter)) {
            if !src.is_empty() {
                person.src = Some(src.clone());
            }
        }
        people
    }

    pub fn counts(&self, given: usize) -> (usize, usize) {
        let shown = self.max.map(|max| max.get().max(0.0) as usize).unwrap_or(given).min(given);
        let total = self.total.map(|total| total.get().max(0.0) as usize).unwrap_or(given);
        (shown, total.saturating_sub(shown))
    }
}

pub fn plus(count: usize) -> String {
    let short = |size: f64, unit: &str| {
        let text = format!("{:.1}", (count as f64 / size * 10.0).floor() / 10.0);
        format!("+{}{unit}", text.trim_end_matches(".0"))
    };
    match count {
        0..=TALLEST => format!("+{count}"),
        1_000..=999_999 => short(1e3, "k"),
        _ => short(1e6, "M"),
    }
}

pub struct Mark {
    pub kind: &'static str,
    pub say: String,
    pub draw: Visual,
}

pub fn mark(text: &str) -> Mark {
    let word = text.trim().to_lowercase();
    let (kind, icon) = match word.as_str() {
        "ok" | "yes" | "going" | "approved" | "done" | "signed" | "accepted" | "paid" | "ready" => ("ok", icons::check()),
        "no" | "declined" | "rejected" | "changes" | "changes requested" | "not going" | "failed" => ("no", icons::x()),
        "maybe" | "waiting" | "pending" | "invited" | "late" => ("wait", icons::clock()),
        "leader" | "lead" | "owner" | "admin" | "host" | "crown" | "winner" => ("crown", icons::crown()),
        "star" | "favorite" | "vip" => ("crown", icons::star()),
        "muted" | "mute" => ("off", icons::mic_off()),
        "talking" | "speaking" | "on mic" => ("ok", icons::mic()),
        "hand" | "raised hand" | "hand up" => ("wait", icons::hand()),
        "editing" | "typing" | "writing" => ("work", icons::pencil()),
        "listening" => ("work", icons::headphones()),
        "pinned" => ("work", icons::pin()),
        "bot" | "ai" | "assistant" => ("work", icons::bot()),
        _ => return Mark { kind: "own", say: text.trim().to_string(), draw: Visual::from(text.trim()) },
    };
    let mut letters = text.trim().chars();
    let say = letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default();
    Mark { kind, say, draw: Visual::from(icon.stroke_width(3.2)) }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Bit {
    Text(String),
    Name(String),
    More(String),
}

pub fn sentence(names: &[String], total: usize, spell: usize, word: &dyn Fn(&'static str) -> String) -> Vec<Bit> {
    let total = total.max(names.len());
    let mut told = spell.max(1).min(names.len());
    if total - told == 1 && names.len() > told {
        told += 1;
    }
    let rest = total - told;
    let more = |rest: usize, one: &'static str, many: &'static str| Bit::More(format!("{rest} {}", word(if rest == 1 { one } else { many })));
    if told == 0 {
        return if rest == 0 { Vec::new() } else { vec![more(rest, "person", "people")] };
    }
    let mut out = Vec::new();
    for (at, name) in names.iter().take(told).enumerate() {
        if at > 0 {
            out.push(Bit::Text(if at + 1 == told && rest == 0 { format!(" {} ", word("and")) } else { ", ".into() }));
        }
        out.push(Bit::Name(name.clone()));
    }
    if rest > 0 {
        out.push(Bit::Text(format!(" {} ", word("and"))));
        out.push(more(rest, "other", "others"));
    }
    out
}

pub fn size_in(class: &str) -> Option<crate::Size> {
    use crate::Size::{Lg, Md, Sm, Xl, Xs};
    class.split_whitespace().find_map(|class| {
        Some(match class {
            "size-6" => Xs,
            "size-8" => Sm,
            "size-10" => Md,
            "size-12" => Lg,
            "size-16" => Xl,
            _ => return None,
        })
    })
}

#[macro_export]
macro_rules! avatars {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_folk!([$($o)*] [$($b)*] $p [$($a)*]) };
    ([$($n:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start avatars Avatars; names: $crate::kit::folk::People(::std::vec![$($crate::kit::folk::Person::from($n)),*]) $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start avatars Avatars; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_folk {
    ([] [] $p:ident $a:tt) => { $crate::__folk_light!($p $a) };
    ([] [$b:expr] $p:ident $a:tt) => { $crate::__folk_rich!([$b] $p $a) };
    ([(pick) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__folk_rich!($b $p $a) };
    ([(single) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__folk_rich!($b $p $a) };
    ([(assign) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__folk_rich!($b $p $a) };
    ([(search) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__folk_rich!($b $p $a) };
    ([(removable) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__folk_rich!($b $p $a) };
    ([(sortable) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__folk_rich!($b $p $a) };
    ([$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_folk!([$($o)*] $b $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __folk_rich {
    ([] $p:ident $a:tt) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state($crate::kit::folk::Kit::start(&$p));
        $crate::__tick_run!($crate::kit::folk::Kit, $crate::kit::Avatars<Node>, $p, __own, $a)
    }};
    ([$b:expr] $p:ident $a:tt) => {{
        let __bound: State<::std::vec::Vec<::std::string::String>> = $b;
        $p.look.words.push("pick");
        $crate::__tick_run!($crate::kit::folk::Kit, $crate::kit::Avatars<Node>, $p, __bound, $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __folk_light {
    ($p:ident []) => {{
        fn __face(mut __ap: $crate::kit::Avatar<Node>, __quiet: bool) -> Node {
            let mut __made: Node = $crate::__avatar!(__ap []);
            if let (true, Node::Element { attrs: __attrs, .. }) = (__quiet, &mut __made) {
                __attrs.retain(|__attr| __attr.name != "title");
            }
            __made
        }
        fn __class(node: &Node) -> ::core::option::Option<::std::string::String> {
            match node {
                Node::Element { attrs: __attrs, .. } => __attrs.iter().find(|__attr| __attr.name == "class").and_then(|__attr| match &__attr.value {
                    ::otttter::Value::Text(__text) => ::core::option::Option::Some(__text.to_string()),
                    _ => ::core::option::Option::None,
                }),
                _ => ::core::option::Option::None,
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, press: &::core::option::Option<$crate::kit::sect::Run>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            if let (true, ::core::option::Option::Some(__press)) = (part.main, press) {
                let __press = ::std::rc::Rc::clone(__press);
                __attrs.push(::otttter::Attr { name: "click", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __press())) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, press),
            }).collect();
            let __made = Node::element(part.tag, __attrs, __kids);
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        let __press = $p.onadd.take();
        __node($crate::kit::folk::light($p, &__face, &__class), &__press)
    }};
    ($p:ident [$($a:tt)+]) => {{
        let (__attrs, _) = $crate::__pk_split!([$($a)+], ["-"]);
        $crate::__pk_merge!($crate::__folk_light!($p []), __attrs)
    }};
}
