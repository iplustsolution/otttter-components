pub mod draw;
pub mod live;
pub mod words;

use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::sect::Bell;
use crate::kit::Pairs;
use crate::{Color, Num, Rows, Variant, Visual};
use live::Tied;

pub const SKINS: [&str; 6] = ["neon", "aurora", "clay", "crystal", "terminal", "paper"];
pub const TONES: &str = "[--ac-p:#fff] [--ac-ink:#1c1917] [--ac-dim:#57534e] [--ac-line:rgb(28_25_23/0.1)] [--ac-wash:rgb(28_25_23/0.04)] [--ac-mix:#1c1917] dark:[--ac-p:#1c1917] dark:[--ac-ink:#fafaf9] dark:[--ac-dim:#b5afaa] dark:[--ac-line:rgb(255_255_255/0.11)] dark:[--ac-wash:rgb(255_255_255/0.05)] dark:[--ac-mix:#fafaf9]";
const SURFACE_HEAD: &str = "data-ac-n";

const CHEVRON: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M6 9.5l6 6 6-6\"/></svg>";
const CARET: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M9.5 6l6 6-6 6\"/></svg>";
const ARROW: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M7 17L17 7M8.5 7H17v8.5\"/></svg>";
const PLUS: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M5.5 12h13\"/><path class=\"ot-ac-z\" d=\"M12 5.5v13\"/></svg>";
const MARKS: [(&str, &str); 6] = [("chevron", CHEVRON), ("plus", PLUS), ("cross", PLUS), ("caret", CARET), ("arrow", ARROW), ("none", "")];

props! {
    Fold ["open", "disabled", "busy", "left", "peek", "anchor"] {
        title: String,
        note: String,
        icon: Visual,
        text: String,
        group: String,
        summary_class: String,
        body_class: String,
        title_class: String,
        icon_class: String,
        opened: bool,
        disabled: bool,
        busy: bool,
        why: String,
        badge: String,
        end: String,
        mark: String,
        value: String,
        picture: String,
        alt: String,
        actions: N,
    }
}

props! {
    Accordion [
        "separate", "flush", "single",
        "search", "expand", "checklist", "helpful", "arrows",
        "numbered", "timeline", "lift", "bar", "tiles", "left", "sticky", "peek", "stage", "anchors", "schema",
        "neon", "aurora", "clay", "crystal", "terminal", "paper",
    ] {
        items: FoldRows<N>,
        value: Num,
        item_class: String,
        title: String,
        text: String,
        title_class: String,
        label: String,
        level: Num,
        mark: String,
        numbers: String,
        columns: Num,
        show: Num,
        empty: String,
        loading: bool,
        placeholder: String,
        lang: String,
        remember: String,
        vote: String,
        thanks: String,
        tied: Tied,
        done: Tied,
        change: Listed,
        onopen: Tell,
        ondone: Listed,
        onvote: Bell<(String, bool)>,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RowKind {
    #[default]
    Fold,
    Title,
}

pub struct FoldRow<N> {
    pub kind: RowKind,
    pub fold: Fold<N>,
    pub rows: Vec<FoldRow<N>>,
}

pub struct FoldRows<N>(pub Vec<FoldRow<N>>);

impl<N> Default for FoldRows<N> {
    fn default() -> Self {
        FoldRows(Vec::new())
    }
}

pub fn foldrow<N>(title: impl Into<String>) -> FoldRow<N> {
    FoldRow { kind: RowKind::Fold, fold: Fold { title: Some(title.into()), ..Fold::default() }, rows: Vec::new() }
}

pub fn foldtitle<N>(text: impl Into<String>) -> FoldRow<N> {
    FoldRow { kind: RowKind::Title, ..foldrow(text) }
}

impl<N> FoldRow<N> {
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.fold.value = Some(id.into());
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.fold.text = Some(text.into());
        self
    }
    pub fn body(mut self, body: impl Into<N>) -> Self {
        self.fold.kids.push(body.into());
        self
    }
    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.fold.note = Some(text.into());
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.fold.icon = Some(icon.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> Self {
        self.fold.badge = Some(text.to_string());
        self
    }
    pub fn end(mut self, text: impl ToString) -> Self {
        self.fold.end = Some(text.to_string());
        self
    }
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.fold.look.color = Some(color.into());
        self
    }
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.fold.look.class = Some(class.into());
        self
    }
    pub fn mark(mut self, name: impl Into<String>) -> Self {
        self.fold.mark = Some(name.into());
        self
    }
    pub fn picture(mut self, address: impl Into<String>, alt: impl Into<String>) -> Self {
        self.fold.picture = Some(address.into());
        self.fold.alt = Some(alt.into());
        self
    }
    pub fn actions(mut self, own: impl Into<N>) -> Self {
        self.fold.actions = Some(own.into());
        self
    }
    pub fn open(self) -> Self {
        self.opened(true)
    }
    pub fn opened(mut self, on: bool) -> Self {
        self.fold.opened = Some(on);
        self
    }
    pub fn busy(mut self, on: bool) -> Self {
        self.fold.busy = Some(on);
        self
    }
    pub fn disabled(mut self, off: bool) -> Self {
        self.fold.disabled = Some(off);
        self
    }
    pub fn why(mut self, reason: impl Into<String>) -> Self {
        self.fold.why = Some(reason.into());
        self
    }
    pub fn rows(mut self, rows: impl Into<FoldRows<N>>) -> Self {
        self.rows = rows.into().0;
        self
    }
}

impl<N> From<&str> for FoldRow<N> {
    fn from(title: &str) -> Self {
        foldrow(title)
    }
}

impl<N> From<String> for FoldRow<N> {
    fn from(title: String) -> Self {
        foldrow(title)
    }
}

impl<N, A: ToString, B: ToString> From<(A, B)> for FoldRow<N> {
    fn from((title, text): (A, B)) -> Self {
        foldrow(title.to_string()).text(text.to_string())
    }
}

impl<N, S: ToString> From<[S; 2]> for FoldRow<N> {
    fn from([title, text]: [S; 2]) -> Self {
        foldrow(title.to_string()).text(text.to_string())
    }
}

impl<N, R: Into<FoldRow<N>>, const K: usize> From<[R; K]> for FoldRows<N> {
    fn from(rows: [R; K]) -> Self {
        FoldRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<N, R: Into<FoldRow<N>>> From<Vec<R>> for FoldRows<N> {
    fn from(rows: Vec<R>) -> Self {
        FoldRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<N> From<Pairs> for FoldRows<N> {
    fn from(pairs: Pairs) -> Self {
        FoldRows::from(pairs.0)
    }
}

impl<N> From<Rows> for FoldRows<N> {
    fn from(rows: Rows) -> Self {
        FoldRows::from(Pairs::from(rows))
    }
}

pub trait FoldPick: 'static {
    fn keys(&self, all: &[String]) -> Vec<String>;
    fn made(keys: Vec<String>, all: &[String]) -> Self;
}

impl FoldPick for Vec<String> {
    fn keys(&self, _: &[String]) -> Vec<String> {
        self.clone()
    }
    fn made(keys: Vec<String>, _: &[String]) -> Self {
        keys
    }
}

impl FoldPick for String {
    fn keys(&self, _: &[String]) -> Vec<String> {
        Vec::from([self.clone()])
    }
    fn made(keys: Vec<String>, _: &[String]) -> Self {
        keys.into_iter().next().unwrap_or_default()
    }
}

impl FoldPick for Option<String> {
    fn keys(&self, _: &[String]) -> Vec<String> {
        self.iter().cloned().collect()
    }
    fn made(keys: Vec<String>, _: &[String]) -> Self {
        keys.into_iter().next()
    }
}

impl FoldPick for Option<usize> {
    fn keys(&self, all: &[String]) -> Vec<String> {
        self.and_then(|at| all.get(at)).into_iter().cloned().collect()
    }
    fn made(keys: Vec<String>, all: &[String]) -> Self {
        all.iter().position(|key| keys.contains(key))
    }
}

pub fn slug(text: &str) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .map(|word| word.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>())
        .filter(|word| !word.is_empty())
        .collect();
    if words.is_empty() {
        "section".into()
    } else {
        words.join("-")
    }
}

pub fn clean(key: &str) -> String {
    let key = key.split(|c: char| c.is_whitespace() || c.is_control()).filter(|word| !word.is_empty()).collect::<Vec<_>>().join("-");
    if key.is_empty() {
        "section".into()
    } else {
        key
    }
}

pub fn marked(name: &str) -> (&'static str, &'static str) {
    MARKS.into_iter().find(|(known, _)| *known == name.trim()).unwrap_or(MARKS[0])
}

pub fn bare(class: &str) -> String {
    class.split(' ').filter(|word| !TONES.split(' ').any(|tone| tone == *word)).collect::<Vec<_>>().join(" ")
}

fn hues(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut all: Vec<String> = all.collect();
    all.sort_unstable();
    all.dedup();
    all
}

fn paint(variant: Option<Variant>) -> Option<&'static str> {
    Some(match variant? {
        Variant::Solid => "solid",
        Variant::Soft => "soft",
        Variant::Outline => "outline",
        Variant::Gradient => "gradient",
        Variant::Glow => "glow",
        Variant::Glass => "glass",
        Variant::Raised => "raised",
        Variant::Dashed => "dashed",
        Variant::Shadow => "shadow",
        Variant::Ghost | Variant::Link => return None,
    })
}

fn letters(mut at: usize) -> String {
    let mut out = Vec::new();
    while at > 0 {
        at -= 1;
        out.push(char::from(b'a' + (at % 26) as u8));
        at /= 26;
    }
    out.iter().rev().collect()
}

fn roman(mut at: usize) -> String {
    let mut out = String::new();
    for (worth, sign) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while at >= worth {
            out.push_str(sign);
            at -= worth;
        }
    }
    out
}

pub fn number(style: &str, place: &[usize]) -> String {
    let one = |at: &usize| match style {
        "01" => format!("{at:02}"),
        "a" => letters(*at),
        "A" => letters(*at).to_uppercase(),
        "I" => roman(*at),
        "i" => roman(*at).to_lowercase(),
        _ => at.to_string(),
    };
    place.iter().map(one).collect::<Vec<_>>().join(".")
}

#[macro_export]
macro_rules! fold {
    (@view $p:ident $a:tt $b:tt [$o:expr]) => {{
        let __shown = $o;
        $p.opened = ::core::option::Option::Some(__shown.get());
        let (mut __own, _) = $crate::__card!(@own $a);
        $crate::kit::alert::raise(
            $p.draw(true, true, ::core::option::Option::None),
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Accord($crate::kit::fold::live::Deed::Seen(_, __on)) = __act else { continue };
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| if __shown.get() != __on { __shown.set(__on) })) });
                }
                let __node = Node::element(__bare.tag, __attrs, __bare.kids);
                if __bare.main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
    (@view $p:ident $a:tt $b:tt []) => {{
        let (__own, _) = $crate::__card!(@own $a);
        $crate::__me_node!($p.draw(true, false, ::core::option::Option::None), __own)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start fold Fold; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start fold Fold; $($t)*) };
}

#[macro_export]
macro_rules! accordion {
    (@view $p:ident $a:tt [] []) => { $crate::__accord!(@light $p $a) };
    (@view $p:ident $a:tt [] $o:tt) => { $crate::__accord!(@live $p $a) };
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        let __bound = $b;
        $p.tied = ::core::option::Option::Some($crate::kit::fold::live::tied(move || __bound.get(), move |__new| __bound.set(__new)));
        $crate::__accord!(@live $p $a)
    }};
    ($($t:tt)*) => { $crate::__go!(@start accordion Accordion; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __accord {
    (@tools) => {
        type __Hear = ::core::option::Option<(::otttter::EventHandler, ::otttter::EventHandler)>;
        type __Tell = ::std::rc::Rc<dyn Fn(&$crate::kit::fold::live::Deed, $crate::kit::fold::live::Poke)>;
        struct __Pass<'a> {
            kit: &'a $crate::kit::fold::live::Kit,
            mood: &'a $crate::kit::fold::live::Mood,
            looks: &'a $crate::kit::Accordion<Node>,
            on: ::std::vec::Vec<bool>,
            shown: ::std::vec::Vec<bool>,
            done: ::std::vec::Vec<bool>,
            tell: ::core::option::Option<__Tell>,
            asked: ::std::string::String,
            at: usize,
        }
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::core::option::Option<::std::string::String> {
            attrs.iter().find(|__attr| __attr.name == name).and_then(|__attr| __attr.rendered()).map(|(_, __text)| __text)
        }
        fn __words(nodes: &[Node], out: &mut ::std::string::String) {
            for __one in nodes {
                match __one {
                    Node::Text(__text) => out.push_str(__text),
                    Node::Element { tag, children, .. } if !["style", "script", "svg", "textarea", "select"].contains(tag) => {
                        __words(children, out);
                        out.push(' ');
                    }
                    Node::Fragment(__all) => __words(__all, out),
                    _ => {}
                }
            }
        }
        fn __scan(nodes: &[Node], parent: ::core::option::Option<usize>, panes: &mut ::std::vec::Vec<$crate::kit::fold::live::Pane>, hears: &mut ::std::vec::Vec<__Hear>) {
            for __one in nodes {
                match __one {
                    Node::Fragment(__all) => __scan(__all, parent, panes, hears),
                    Node::Element { attrs, children, .. } if __said(attrs, "data-ac").is_none() => {
                        let ::core::option::Option::Some(__key) = __said(attrs, "data-ac-f") else {
                            __scan(children, parent, panes, hears);
                            continue;
                        };
                        let mut __pane = $crate::kit::fold::live::Pane {
                            key: __key, id: __said(attrs, "id"), parent, hue: __said(attrs, "data-ac-hue"),
                            open: __said(attrs, "open").is_some(), off: __said(attrs, "data-ac-off").is_some(), bound: __said(attrs, "data-ac-tied").is_some(),
                            ..::core::default::Default::default()
                        };
                        let mut __heard: ::std::vec::Vec<::otttter::EventHandler> = ::std::vec::Vec::new();
                        for __part in children {
                            match __part {
                                Node::Element { tag, children: __inside, .. } if *tag == "summary" => {
                                    for __bit in __inside {
                                        let Node::Element { attrs: __mine, children: __deep, .. } = __bit else { continue };
                                        if __said(__mine, "data-ac-t").is_some() {
                                            __words(__deep, &mut __pane.title);
                                        }
                                        __heard.extend(__mine.iter().filter(|__attr| __attr.name == "animationstart").filter_map(|__attr| match &__attr.value {
                                            ::otttter::Value::Handler(__run) => ::core::option::Option::Some(__run.clone()),
                                            _ => ::core::option::Option::None,
                                        }));
                                    }
                                }
                                __body => __words(::core::slice::from_ref(__body), &mut __pane.text),
                            }
                        }
                        let __at = panes.len();
                        panes.push(__pane);
                        let mut __heard = __heard.into_iter();
                        hears.push(__heard.next().zip(__heard.next()));
                        __scan(children, ::core::option::Option::Some(__at), panes, hears);
                    }
                    _ => {}
                }
            }
        }
        fn __put(attrs: &mut ::std::vec::Vec<::otttter::Attr>, changes: ::std::vec::Vec<(&'static str, ::core::option::Option<::std::string::String>)>) {
            for (__name, __value) in changes {
                if ["name", "data-ac-look"].contains(&__name) && __said(attrs, __name).is_some() {
                    continue;
                }
                attrs.retain(|__attr| __attr.name != __name);
                attrs.extend(__value.map(|__value| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }));
            }
        }
        fn __lift(part: $crate::kit::tick::Part<Node>, tell: &::core::option::Option<__Tell>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            $crate::kit::alert::raise(
                part,
                &mut |__bare| {
                    let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                    for (__event, __act) in __bare.acts {
                        let ($crate::kit::tick::Act::Accord(__deed), ::core::option::Option::Some(__tell)) = (__act, tell) else { continue };
                        let __tell = ::std::rc::Rc::clone(__tell);
                        __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __tell(&__deed, $crate::kit::fold::live::Poke { value: __e.value, key: __e.key }))) });
                    }
                    let __node = Node::element(__bare.tag, __attrs, __bare.kids);
                    if __bare.main { $crate::__pk_merge!(__node, ::std::mem::take(own)) } else { __node }
                },
                |__svg| markup(__svg),
            )
        }
        fn __row(node: Node, pass: &mut __Pass<'_>) -> Node {
            if let Node::Fragment(__all) = node {
                return Node::Fragment(__all.into_iter().map(|__one| __row(__one, pass)).collect());
            }
            let __before = pass.at;
            let mut __node = __dress(node, pass);
            if pass.at == __before && !pass.mood.asked.trim().is_empty() {
                match &mut __node {
                    Node::Element { attrs, .. } => __put(attrs, ::std::vec![("hidden", ::core::option::Option::Some(::std::string::String::new()))]),
                    __other => *__other = Node::from(::std::string::String::new()),
                }
            }
            __node
        }
        fn __lit(node: Node, asked: &str) -> Node {
            match node {
                Node::Text(__text) if !asked.is_empty() => Node::Fragment(
                    $crate::kit::fold::live::cuts(&__text, asked).into_iter().map(|(__piece, __hit)| if __hit { mark![class: "ot-ac-hit", __piece] } else { Node::from(__piece) }).collect(),
                ),
                Node::Element { tag, attrs, children } => Node::Element { tag, attrs, children: children.into_iter().map(|__one| __lit(__one, asked)).collect() },
                __other => __other,
            }
        }
        fn __dress(node: Node, pass: &mut __Pass<'_>) -> Node {
            let (tag, mut attrs, children) = match node {
                Node::Element { tag, attrs, children } => (tag, attrs, children),
                Node::Fragment(__all) => return Node::Fragment(__all.into_iter().map(|__one| __dress(__one, pass)).collect()),
                __text @ Node::Text(_) => return __lit(__text, &pass.asked),
                __other => return __other,
            };
            if __said(&attrs, "data-ac").is_some() || ["style", "script", "svg", "textarea", "select", "title"].contains(&tag) {
                return Node::Element { tag, attrs, children };
            }
            if __said(&attrs, "data-ac-f").is_none() {
                return Node::Element { tag, attrs, children: children.into_iter().map(|__one| __dress(__one, pass)).collect() };
            }
            let __at = pass.at;
            pass.at += 1;
            let mut __suit = pass.kit.suit(__at, pass.mood, &pass.on, &pass.shown, &pass.done);
            let __outside = ::std::mem::take(&mut pass.asked);
            attrs.retain(|__attr| __attr.name != "open");
            if __suit.open {
                attrs.push(::otttter::Attr { name: "open", value: ::otttter::Value::Bool(true) });
            }
            let __class = $crate::kit::fold::bare(&__said(&attrs, "class").unwrap_or_default());
            __put(&mut attrs, ::std::vec![("class", ::core::option::Option::Some(__class))]);
            __put(&mut attrs, ::std::mem::take(&mut __suit.root));
            let mut __made: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
            for __part in children {
                let (tag, mut attrs, children) = match __part {
                    Node::Element { tag, attrs, children } => (tag, attrs, children),
                    __other => {
                        __made.push(__other);
                        continue;
                    }
                };
                if __said(&attrs, "data-ac-css").is_some() {
                    continue;
                }
                let mut __kids: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
                if tag == "summary" {
                    __put(&mut attrs, ::std::mem::take(&mut __suit.head));
                    if let (true, ::core::option::Option::Some(__tell)) = (__suit.steps, &pass.tell) {
                        let (__tell, __key) = (::std::rc::Rc::clone(__tell), __suit.key.clone());
                        attrs.push(::otttter::Attr { name: "keydown", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __tell(&$crate::kit::fold::live::Deed::Step(__key.clone()), $crate::kit::fold::live::Poke { value: ::std::string::String::new(), key: __e.key }))) });
                    }
                    for __bit in children {
                        __kids.push(match __bit {
                            Node::Element { tag, mut attrs, children } if __said(&attrs, "data-ac-m").is_some() && __said(&attrs, "data-ac-own").is_none() && __suit.mark.is_some() => {
                                let (__name, __svg) = __suit.mark.unwrap_or_default();
                                __put(&mut attrs, ::std::vec![("data-ac-m", ::core::option::Option::Some(__name.to_string()))]);
                                ::core::mem::drop(children);
                                Node::Element { tag, attrs, children: ::std::vec![markup(__svg.to_string())] }
                            }
                            Node::Element { tag, attrs, children } if __said(&attrs, "data-ac-t").is_some() => {
                                let children = children.into_iter().map(|__word| match __lit(__word, &__suit.asked) {
                                    Node::Element { tag, mut attrs, children } => {
                                        if __said(&attrs, "data-ac-q").is_some() {
                                            __put(&mut attrs, ::std::mem::take(&mut __suit.title));
                                        }
                                        Node::Element { tag, attrs, children }
                                    }
                                    __other => __other,
                                }).collect();
                                Node::Element { tag, attrs, children }
                            }
                            __other => __other,
                        });
                    }
                    __kids.extend(__suit.said.map(|__word| __lift($crate::kit::fold::draw::done_word(__word), &pass.tell, &mut ::std::vec::Vec::new())));
                    if __suit.hears {
                        __kids.extend($crate::kit::fold::draw::sentinels(&__suit.key).into_iter().map(|__part| __lift(__part, &pass.tell, &mut ::std::vec::Vec::new())));
                    }
                } else {
                    __put(&mut attrs, ::std::mem::take(&mut __suit.body));
                    if let ::core::option::Option::Some((__id, __label)) = &__suit.anchor {
                        __kids.push(__lift($crate::kit::fold::draw::anchored(__id), &pass.tell, &mut ::std::vec::Vec::new()));
                        __kids.push(__lift($crate::kit::fold::draw::anchor_link(__id, __label), &pass.tell, &mut ::std::vec::Vec::new()));
                    }
                    for __bit in children {
                        __kids.push(match __bit {
                            Node::Element { tag, mut attrs, children } if __said(&attrs, "data-ac-x").is_some() => {
                                __put(&mut attrs, ::std::mem::take(&mut __suit.inner));
                                pass.asked = __suit.asked.clone();
                                let children = children.into_iter().map(|__one| __dress(__one, pass)).collect();
                                pass.asked.clear();
                                Node::Element { tag, attrs, children }
                            }
                            __other => __dress(__other, pass),
                        });
                    }
                    __kids.extend(pass.looks.foot(pass.kit, pass.mood, __at, pass.done[__at]).map(|__part| __lift(__part, &pass.tell, &mut ::std::vec::Vec::new())));
                }
                __made.push(Node::Element { tag, attrs, children: __kids });
            }
            pass.asked = __outside;
            Node::Element { tag, attrs, children: __made }
        }
        fn __whole(p: $crate::kit::Accordion<Node>, kit: &$crate::kit::fold::live::Kit, mood: &$crate::kit::fold::live::Mood, nodes: ::std::vec::Vec<Node>, tell: ::core::option::Option<__Tell>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __pass = __Pass { kit, mood, looks: &p, on: kit.opened(mood), shown: kit.shown(mood), done: kit.finished(mood), tell: tell.clone(), asked: ::std::string::String::new(), at: 0 };
            let __rows: ::std::vec::Vec<Node> = nodes.into_iter().map(|__one| __row(__one, &mut __pass)).collect();
            __lift(p.draw(kit, mood, __rows), &tell, &mut own)
        }
        fn __gather(p: &mut $crate::kit::Accordion<Node>) -> (::std::vec::Vec<Node>, ::std::vec::Vec<$crate::kit::fold::live::Pane>, ::std::vec::Vec<__Hear>) {
            let mut __nodes = ::std::mem::take(&mut p.kids);
            __nodes.extend(p.rows().into_iter().map(|__part| __lift(__part, &::core::option::Option::None, &mut ::std::vec::Vec::new())));
            let (mut __panes, mut __hears) = (::std::vec::Vec::new(), ::std::vec::Vec::new());
            __scan(&__nodes, ::core::option::Option::None, &mut __panes, &mut __hears);
            (__nodes, __panes, __hears)
        }
    };
    (@light $p:ident $a:tt) => {{
        $crate::__accord!(@tools);
        let (__own, _) = $crate::__card!(@own $a);
        let __uid = uid();
        let (__nodes, __panes, _) = __gather(&mut $p);
        let __kit = $p.kit(&__uid, __panes, false);
        __whole($p, &__kit, &::core::default::Default::default(), __nodes, ::core::option::Option::None, __own)
    }};
    (@live $p:ident $a:tt) => {{
        $crate::__accord!(@tools);
        struct __Run {
            kit: $crate::kit::fold::live::Kit,
            mood: State<$crate::kit::fold::live::Mood>,
            hears: ::std::vec::Vec<__Hear>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        fn __go(hub: &__Hub, deed: &$crate::kit::fold::live::Deed, poke: &$crate::kit::fold::live::Poke) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            for __call in __done.calls {
                __call();
            }
            for (__at, __on) in __done.flips {
                if let ::core::option::Option::Some(::core::option::Option::Some((__open, __shut))) = run.hears.get(__at) {
                    (if __on { __open } else { __shut }).call(::core::default::Default::default());
                }
            }
            if let (::core::option::Option::Some(__name), ::core::option::Option::Some(__text)) = (&run.kit.remember, __done.keep) {
                storage::local::set(__name, &__text);
            }
            if let ::core::option::Option::Some(__focus) = __done.focus {
                timer::after(30, move || page::focus(&__focus));
            }
            if let ::core::option::Option::Some(__bring) = __done.bring {
                timer::after(60, move || page::scroll_into_view(&__bring, page::Scroll::Instant));
            }
        }
        fn __draw(mut p: $crate::kit::Accordion<Node>, own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
            let __mood: State<$crate::kit::fold::live::Mood> = state($crate::kit::fold::live::Mood::default());
            let (__nodes, __panes, __hears) = __gather(&mut p);
            let __kit = p.kit(&__uid, __panes, true);
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, hears: __hears });
            *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::clone(&__run));
            let (__mine, __name) = (::std::rc::Rc::clone(&__hub), __run.kit.remember.clone());
            effect((), move || {
                let __saved = __name.as_deref().and_then(storage::local::get);
                __go(&__mine, &$crate::kit::fold::live::Deed::Wake(__saved, navigate::hash()), &::core::default::Default::default());
            });
            let __tell: __Tell = ::std::rc::Rc::new(move |__deed, __poke| __go(&__hub, __deed, &__poke));
            __whole(p, &__run.kit, &__mood.get(), __nodes, ::core::option::Option::Some(__tell), own)
        }
        let (__own, _) = $crate::__card!(@own $a);
        __draw($p, __own)
    }};
}
