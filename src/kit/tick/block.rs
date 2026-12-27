use std::rc::Rc;

use super::block_css as css;
use super::{part, Act, Kid, Part, Slots};
use crate::kit::data::{code_accent, code_paint, COPIED_ICON, COPY, COPY_ICON, SR};
use crate::kit::entry::Tell;
use crate::kit::ink::{self, theme};
use crate::kit::{cx, FOCUS_RING};
use crate::{icons, Color, Num, Radius, Strs, Variant, Visual};

pub mod diff;
pub mod draw;
pub mod edit;
pub mod item;
pub mod live;
pub mod morph;

pub use item::{codefile, noted, CodeFile, CodeFiles, CodeLines, CodeNotes, Noted};
pub use live::{Deed, Kit, Mood};

pub type Save = Rc<dyn Fn(&str, &str)>;

pub fn saver(save: impl Fn(&str, &str) + 'static) -> Save {
    Rc::new(save)
}

props! {
    Codeblock [
        "lines", "wrap", "nocopy",
        "split", "links", "space", "guides", "folds", "sticky", "scroll", "pop", "margin", "live", "type", "loop", "tree", "print",
        "beam", "shot", "neon", "float", "loading", "running",
        "pick", "editable",
    ] {
        code: String,
        lang: String,
        title: String,
        head_class: String,
        code_class: String,
        theme: String,
        head: String,
        icon: Visual,
        path: String,
        badge: String,
        actions: N,
        start: Num,
        mark: CodeLines,
        add: CodeLines,
        remove: CodeLines,
        error: CodeLines,
        warn: CodeLines,
        info: CodeLines,
        focus: CodeLines,
        fold: CodeLines,
        words: Strs,
        note: CodeNotes,
        call: CodeNotes,
        tips: CodeNotes,
        before: String,
        after: String,
        context: Num,
        ruler: Num,
        max: Num,
        caption: String,
        foot: Strs,
        output: String,
        exit: Num,
        took: String,
        running: bool,
        loading: bool,
        speed: Num,
        beside: CodeFiles,
        files: CodeFiles,
        steps: CodeFiles,
        auto: Num,
        sync: String,
        remember: String,
        tools: Strs,
        themes: Strs,
        change: Tell,
        onrun: Tell,
        run: String,
        name: String,
        label: String,
        placeholder: String,
        tab: Num,
        save: Save,
        full: Tell,
    }
}

const OLD: [&str; 3] = ["lines", "wrap", "nocopy"];
const HEADS: [&str; 8] = ["mac", "windows", "tab", "plain", "none", "terminal", "browser", "editor"];

pub(super) struct Extra<N> {
    pub kids: Vec<N>,
    pub actions: Option<N>,
}

impl<N> Codeblock<N> {
    pub(super) fn split(self) -> (Codeblock<()>, Extra<N>) {
        macro_rules! bare {
            ($($field:ident)*) => { Codeblock { look: self.look, kids: Vec::new(), actions: None, $($field: self.$field,)* } };
        }
        let extra = Extra { kids: self.kids, actions: self.actions };
        let bare = bare!(code lang title head_class code_class theme head icon path badge start mark add remove error warn info focus fold words note call tips before after context ruler max
            caption foot output exit took running loading speed beside files steps auto sync remember tools themes change onrun run name label placeholder tab save full);
        (bare, extra)
    }

    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["w-full min-w-0 max-w-full overflow-hidden", self.look.radius_or(Radius::Xl).class(), &code_paint(&self.look)]))
    }

    pub fn head_classes(&self) -> String {
        crate::tw("flex min-w-0 items-center gap-3 border-b border-current/10 bg-current/[0.03] py-1.5 pl-4 pr-2", self.head_class.as_deref())
    }

    pub fn pre_classes(&self) -> String {
        let size = self.look.pick(["text-[0.7rem] leading-5", "text-xs leading-6", "text-[0.8125rem] leading-6", "text-sm leading-7", "text-base leading-7"]);
        let pad = self.look.pick(["px-3 py-2", "px-3.5 py-2.5", "px-4 py-3.5", "px-5 py-4", "px-6 py-5"]);
        let ways = if self.has("wrap") { "whitespace-pre-wrap break-words" } else { "overflow-x-auto whitespace-pre [scrollbar-width:thin]" };
        crate::tw(&cx(&["m-0 min-w-0 font-mono [tab-size:4]", size, pad, ways]), self.code_class.as_deref())
    }

    pub fn copy_class(&self) -> String {
        cx(&[COPY, FOCUS_RING, self.look.tone_or(Color::Primary).focus])
    }

    pub fn badge_class(&self) -> String {
        cx(&["shrink-0 rounded-md bg-current/[0.08] px-1.5 py-0.5 font-mono text-[0.65rem] font-medium uppercase tracking-wider opacity-70", code_accent(&self.look)])
    }

    pub fn text(&self) -> String {
        item::tidy(self.code.as_deref().unwrap_or(""))
    }

    pub fn is_old(&self) -> bool {
        let spans = [&self.mark, &self.add, &self.remove, &self.error, &self.warn, &self.info, &self.focus, &self.fold];
        let texts = [&self.theme, &self.head, &self.path, &self.badge, &self.before, &self.after, &self.caption, &self.output, &self.took, &self.run, &self.label];
        self.look.words.iter().all(|word| OLD.contains(word))
            && spans.into_iter().all(Option::is_none)
            && texts.into_iter().all(Option::is_none)
            && [&self.note, &self.call, &self.tips].into_iter().all(Option::is_none)
            && [&self.start, &self.context, &self.ruler, &self.max, &self.exit].into_iter().all(Option::is_none)
            && [&self.words, &self.foot].into_iter().all(Option::is_none)
            && self.icon.is_none()
            && self.actions.is_none()
            && self.beside.is_none()
            && self.onrun.is_none()
            && self.running.is_none()
            && self.loading.is_none()
    }

    fn known(&self) -> &'static str {
        let named = self.lang.as_deref().map(ink::find);
        named.unwrap_or_else(|| self.title.as_deref().and_then(ink::guess)).map_or("", |lang| lang.name)
    }

    fn plain(mut self, copied: Option<bool>) -> Part<N> {
        let text = self.text();
        let known = if text.is_empty() { "" } else { self.known() };
        let lines = self.has("lines");
        let inked = !matches!(known, "" | "text" | "csv");
        let mut code = part("code", if lines && !self.has("wrap") { "block min-w-max" } else { "block" });
        if lines {
            let rows = ink::read(&text, known);
            let wide = rows.len().to_string().len();
            code = code.set("data-w", wide.to_string()).all(rows.into_iter().enumerate().map(|(at, pieces)| part("span", "ot-cb-l").set("data-n", (at + 1).to_string()).all(draw::pieces(pieces, true))));
        } else if inked {
            let rows = ink::read(&text, known);
            let last = rows.len();
            code = code.all(rows.into_iter().enumerate().flat_map(|(at, pieces)| draw::pieces(pieces, at + 1 < last)));
        } else {
            code = code.say(text);
        }
        let night = matches!(self.look.variant, None | Some(Variant::Solid | Variant::Shadow | Variant::Raised | Variant::Glow | Variant::Gradient));
        let vars = if !inked { "" } else if night { ink::NIGHT } else { ink::PAPER };
        let lang = self.lang.take();
        let title = self.title.take().or_else(|| lang.clone());
        let dots = ["bg-rose-400/90", "bg-amber-400/90", "bg-emerald-400/90"].map(|color| part("span", cx(&["size-2.5 rounded-full", color])));
        let mut name = part("span", "min-w-0 flex-1 truncate font-mono text-xs opacity-70");
        if let Some(title) = title {
            name = name.say(title);
        }
        let head = part("div", self.head_classes())
            .add(part("span", "flex shrink-0 gap-1.5").set("aria-hidden", "true").all(dots))
            .add(name)
            .all(lang.map(|lang| part("span", self.badge_class()).say(lang)))
            .all(copied.map(|copied| copier(&self.copy_class(), copied)));
        let pre = part("pre", cx(&[&self.pre_classes(), vars])).set("tabindex", "0").add(code);
        let sheet = match (inked, lines) {
            (false, false) => None,
            (true, false) => Some(ink::INK.to_string()),
            (true, true) => Some([ink::INK, css::LINES].concat()),
            (false, true) => Some(css::LINES.to_string()),
        };
        let mut root = part("div", self.root_class()).put("id", self.look.id.take()).add(head).add(pre).all(self.kids.drain(..).map(Kid::Own)).all(sheet.map(|css| part("style", "").say(css)));
        root.main = true;
        root
    }
}

pub(super) fn copier<N>(class: &str, copied: bool) -> Part<N> {
    let icon = |class: &str, icon: icons::Icon| part("span", class).set("aria-hidden", "true").add(Kid::Draw(icon.to_string()));
    let mut said = part("span", SR).set("aria-live", "polite");
    if copied {
        said = said.say("Copied");
    }
    super::button(class, Act::Block(Deed::Copy))
        .set("data-on", copied.to_string())
        .set("aria-label", if copied { "Copied" } else { "Copy code" })
        .set("title", if copied { "Copied" } else { "Copy" })
        .add(icon(COPY_ICON, icons::copy()))
        .add(icon(COPIED_ICON, icons::check()))
        .add(said)
}

pub fn light<N>(p: Codeblock<N>, copied: Option<bool>) -> Part<N> {
    if p.is_old() {
        return p.plain(copied);
    }
    let (p, extra) = p.split();
    draw::light(&p, copied, extra)
}

impl Codeblock<()> {
    pub(super) fn head(&self) -> &'static str {
        let named = self.head.as_deref().and_then(|name| HEADS.into_iter().find(|known| *known == name.trim()));
        named.unwrap_or("mac")
    }

    pub(super) fn paint(&self) -> &'static str {
        match self.look.variant {
            Some(variant @ (Variant::Glass | Variant::Soft | Variant::Dashed | Variant::Outline | Variant::Ghost | Variant::Glow | Variant::Gradient | Variant::Raised)) => variant.name(),
            _ => "",
        }
    }

    pub(super) fn skins(&self, name: Option<&str>) -> (&'static theme::Theme, &'static theme::Theme) {
        let of = |name: &str| theme::find(name).unwrap_or(&theme::THEMES[0]);
        let paper = of("paper");
        let light = matches!(self.look.variant, Some(Variant::Glass | Variant::Soft | Variant::Dashed | Variant::Outline | Variant::Ghost | Variant::Link));
        match name.or(self.theme.as_deref()).map(str::trim).filter(|name| !name.is_empty()) {
            Some("auto") => (paper, of("night")),
            Some(name) => match name.split_once('/') {
                Some((day, dusk)) => (of(day), of(dusk)),
                None => (of(name), of(name)),
            },
            None if light => (paper, of("night")),
            None => (of("night"), of("night")),
        }
    }

    pub(super) fn mainly(&self) -> CodeFile {
        let before = match (&self.before, &self.after) {
            (Some(before), _) => Some(item::tidy(before)),
            (None, Some(_)) => Some(self.text()),
            _ => None,
        };
        let code = match (&self.after, &self.before) {
            (Some(after), _) => item::tidy(after),
            _ => self.text(),
        };
        CodeFile { name: self.title.clone().unwrap_or_default(), code, before, lang: self.lang.clone(), start: self.start.map_or(1, |start| start.get().max(0.0) as usize), ..self.marks() }
    }

    fn marks(&self) -> CodeFile {
        let mut tones = Vec::new();
        for (name, lines) in [("error", &self.error), ("warn", &self.warn), ("info", &self.info), ("add", &self.add), ("remove", &self.remove), ("mark", &self.mark)] {
            tones.extend(lines.clone().map(|lines| (name, lines)));
        }
        CodeFile { tones, focus: self.focus.clone().unwrap_or_default(), ..CodeFile::default() }
    }

    pub(super) fn worn(&self, mut file: CodeFile) -> CodeFile {
        file.lang = file.lang.or_else(|| if ink::guess(&file.name).is_none() { self.lang.clone() } else { None });
        file
    }

    pub(super) fn whole(&self) -> Vec<CodeFile> {
        let list = self.files.as_ref().or(self.steps.as_ref());
        match list.filter(|list| !list.0.is_empty()) {
            Some(list) => list.0.iter().cloned().map(|file| self.worn(file)).collect(),
            None => vec![self.mainly()],
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.running.unwrap_or_else(|| self.has("running"))
    }

    pub(super) fn waits(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub(super) fn copy_text(&self, file: &CodeFile, chosen: &[usize]) -> String {
        let lines = file.code.split('\n').enumerate().map(|(at, line)| (at + file.start, line));
        if !chosen.is_empty() {
            return lines.filter(|(at, _)| chosen.contains(at)).map(|(_, line)| line).collect::<Vec<&str>>().join("\n");
        }
        let kept: Vec<&str> = lines.filter(|(at, _)| file.tone_at(*at) != Some("remove")).map(|(_, line)| line).collect();
        if file.read() == "console" {
            let typed: Vec<&str> = kept.iter().filter(|line| ink::prompt(line) > 0).map(|line| &line[ink::prompt(line)..]).collect();
            if !typed.is_empty() {
                return typed.join("\n");
            }
        }
        kept.join("\n")
    }
}

pub type Copier = Rc<dyn Fn(&str)>;

#[derive(Clone, Default)]
pub struct Calls {
    pub copy: Option<Copier>,
    run: Option<Tell>,
    text: String,
    whole: String,
}

impl Calls {
    pub fn new<N>(p: &Codeblock<N>) -> Calls {
        let file = CodeFile { code: item::tidy(p.after.as_deref().or(p.code.as_deref()).unwrap_or("")), name: p.title.clone().unwrap_or_default(), lang: p.lang.clone(), start: p.start.map_or(1, |start| start.get().max(0.0) as usize), ..CodeFile::default() };
        let bare = Codeblock::<()>::default();
        let tones = p.remove.clone().map(|lines| ("remove", lines)).into_iter().collect();
        let file = CodeFile { tones, ..file };
        Calls { copy: None, run: p.onrun.clone(), text: bare.copy_text(&file, &[]), whole: file.code }
    }

    pub fn act(&self, act: &Act) {
        match act {
            Act::Block(Deed::Copy) => self.copy.iter().for_each(|copy| copy(&self.text)),
            Act::Block(Deed::Run) => self.run.iter().for_each(|run| run(self.whole.clone())),
            _ => {}
        }
    }
}

pub(super) struct Packed(bool);

impl Packed {
    pub fn pack<N>(extra: Extra<N>) -> (Packed, Slots<N>) {
        (Packed(extra.actions.is_some()), Slots { kids: extra.kids, reveal: extra.actions, panels: Vec::new() })
    }

    pub fn open<N>(&self, slots: Slots<N>) -> Extra<N> {
        Extra { kids: slots.kids, actions: if self.0 { slots.reveal } else { None } }
    }
}

pub trait Held: Clone {
    fn give(&self) -> String;
    fn take(text: String) -> Self;
}

impl Held for String {
    fn give(&self) -> String {
        self.clone()
    }
    fn take(text: String) -> String {
        text
    }
}

macro_rules! held {
    ($($ty:ty),*) => {$(
        impl Held for $ty {
            fn give(&self) -> String {
                self.to_string()
            }
            fn take(text: String) -> $ty {
                text.parse().unwrap_or_default()
            }
        }
    )*};
}
held!(usize, i32, i64, u32);

pub fn give<H: Held>(held: &H) -> String {
    held.give()
}

pub fn take<H: Held>(text: String) -> H {
    H::take(text)
}

#[macro_export]
macro_rules! codeblock {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_block!([$($o)*] light copy [$($b)*] $p $a) };
    ($code:literal $(, $($t:tt)*)?) => { $crate::__go!(@start codeblock Codeblock; code: $code $(, $($t)*)?) };
    ($k:ident : $($t:tt)*) => { $crate::__go!(@start codeblock Codeblock; $k: $($t)*) };
    ($code:expr $(, $($t:tt)*)?) => { $crate::__go!(@start codeblock Codeblock; code: $code $(, $($t)*)?) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_block {
    ([] light copy []$p:ident $a:tt) => {{
        let __copy = copier();
        let mut __calls = $crate::kit::block::Calls::new(&$p);
        __calls.copy = ::core::option::Option::Some(::std::rc::Rc::new(move |__text: &str| __copy.copy(__text)));
        $crate::__block_light!($p $a __calls ::core::option::Option::Some(__copy.copied()))
    }};
    ([] light none []$p:ident $a:tt) => {{
        let __calls = $crate::kit::block::Calls::new(&$p);
        $crate::__block_light!($p $a __calls ::core::option::Option::None)
    }};
    ([] $m:ident $c:ident [$b:expr] $p:ident $a:tt) => {{
        let __bound = $b;
        $crate::__block_rich!($p $a move || $crate::kit::block::give(&__bound.get()), move |__new: ::std::string::String| __bound.set($crate::kit::block::take(__new)))
    }};
    ([] rich $c:ident []$p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state($p.first());
        $crate::__block_rich!($p $a move || __own.get(), move |__new: ::std::string::String| __own.set(__new))
    }};
    ([(nocopy) $($o:tt)*] $m:ident $c:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] $m none $($n)*) };
    ([(pick) $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([(editable) $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([(links) $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([(pop) $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([remember $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([tips $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([files $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([steps $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([tools $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([{sync $v:expr} $($o:tt)*] $m:ident $c:ident [] $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $c [share($v, ::std::string::String::new())] $($n)*) };
    ([{sync $v:expr} $($o:tt)*] $m:ident $($n:tt)*) => { $crate::__weigh_block!([$($o)*] rich $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_block!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __block_light {
    ($p:ident [$($a:tt)*] $calls:ident $copied:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &::std::rc::Rc<$crate::kit::block::Calls>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = ::std::rc::Rc::clone(calls);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __mine.act(&__act))) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($crate::kit::block::light($p, $copied), &::std::rc::Rc::new($calls), &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __block_rich {
    ($p:ident [$($a:tt)*] $read:expr, $write:expr) => {{
        $p.save = ::core::option::Option::Some($crate::kit::block::saver(|__name, __text| download::text(__name, __text)));
        $p.full = ::core::option::Option::Some($crate::kit::entry::teller(|__id| if fullscreen::active() { fullscreen::exit() } else { fullscreen::enter(&__id, |_| {}) }));
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::block::Kit, $crate::kit::Codeblock<Node>, $p, $read, $write, __attrs, __chip_ask)
    }};
}
