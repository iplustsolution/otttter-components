use super::facts::FactTell;
use super::sect::Run;
use super::{Act, Part, Slots};
use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::ink::{NIGHT, PAPER};
use crate::{Color, Num, Radius, Strs, Variant, Visual};
use quote::{clip, Fill, Row, Sort, Tongue};

pub mod guard;
pub mod item;
pub mod live;
pub mod quote;
pub mod tools;
mod view;

pub use item::{cliflag, fillin, webcall, SnipBlank, SnipBlanks, SnipFlag, SnipFlags, SnipStep, SnipSteps, SnipWay, SnipWays, WebCall};
pub use live::{Deed, Kit, Mood, Wish};

props! {
    Snippet [
        "wrap", "nocopy", "inline", "block", "button", "ticket", "terminal", "hero",
        "anywhere", "select", "lines", "reveal", "uncovered", "masked", "burst", "tip", "swap", "comments", "dev", "global", "cursor",
        "loading", "disabled", "done", "open", "haptic", "sound",
        "beam", "neon", "aurora", "clay", "crystal", "holo", "matrix", "sketch", "metal", "paper",
    ] {
        code: String,
        prompt: String,
        code_class: String,
        box_class: String,
        label_class: String,
        label: String,
        hint: String,
        caption: String,
        title: String,
        icon: Visual,
        badge: String,
        href: String,
        link: String,
        copy: String,
        copied: String,
        kind: String,
        cut: Num,
        mask: Strs,
        user: String,
        path: String,
        branch: String,
        output: String,
        exit: Num,
        count: Num,
        good: String,
        error: String,
        loading: bool,
        shell: String,
        ways: SnipWays,
        systems: SnipWays,
        install: Strs,
        convert: String,
        with: Strs,
        version: String,
        versions: Strs,
        blanks: SnipBlanks,
        flags: SnipFlags,
        curl: WebCall,
        steps: SnipSteps,
        cycle: Strs,
        every: Num,
        remember: String,
        sync: String,
        onchange: Tell,
        oncopy: Tell,
        onrun: Tell,
        onfill: FactTell,
        onretry: Run,
    }
}

pub(super) const SKINS: [&str; 10] = ["beam", "neon", "aurora", "clay", "crystal", "holo", "matrix", "sketch", "metal", "paper"];
const LAYOUTS: [&str; 6] = ["inline", "button", "ticket", "terminal", "hero", "block"];
const FLAGS: &str = "flags";
const VERSION: &str = "version";
const SHEET: &str = "[--sn-paper:#fff] [--sn-text:#1c1917] dark:[--sn-paper:#1c1917] dark:[--sn-text:#fafaf9]";
const DAY: &str = "[--ik-w:#a21caf] [--ik-n:#1d4ed8] [--ik-t:#0f766e] [--ik-s:#166534] [--ik-d:#b45309] [--ik-c:#6b645f] [--ik-p:#57534e] [--ik-f:#6d28d9] [--ik-k:#0369a1] [--ik-g:#be123c] [--ik-y:#166534] [--ik-x:#b91c1c]";

pub(super) struct Plan {
    pub rows: Vec<Row>,
    pub tongue: Tongue,
    pub prompt: String,
}

pub(super) struct Held<'a> {
    pub fills: &'a [(String, String)],
    pub flags: &'a [(String, bool)],
}

pub(super) const NONE: Held<'static> = Held { fills: &[], flags: &[] };

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Snippet { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Snippet<N> {
    pub(super) fn split(mut self) -> (Snippet<()>, Vec<N>) {
        let kids = std::mem::take(&mut self.kids);
        let bare = bare!(self: code prompt code_class box_class label_class label hint caption title icon badge href link copy copied kind cut mask user path branch output exit count good error loading
            shell ways systems install convert with version versions blanks flags curl steps cycle every remember sync onchange oncopy onrun onfill onretry);
        (bare, kids)
    }

    pub fn names(&self) -> Vec<String> {
        self.systems.iter().flat_map(|all| &all.0).map(|way| way.name.clone()).collect()
    }
}

pub fn guess(names: &[String], platform: &str) -> Option<String> {
    let platform = platform.to_lowercase();
    let marks: [&str; 4] = if ["mac", "iphone", "ipad", "ipod"].iter().any(|mark| platform.contains(mark)) {
        ["mac", "osx", "os x", "apple"]
    } else if platform.contains("win") {
        ["win", "powershell", "cmd", "windows"]
    } else {
        ["linux", "unix", "ubuntu", "debian"]
    };
    names.iter().find(|name| marks.iter().any(|mark| name.to_lowercase().contains(mark))).cloned()
}

impl Snippet<()> {
    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub(super) fn wait(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub(super) fn off(&self) -> bool {
        self.has("disabled") || self.wait()
    }

    pub(super) fn sort(&self) -> &'static str {
        self.kind.as_deref().and_then(|name| guard::KINDS.into_iter().find(|kind| *kind == name.trim())).unwrap_or("")
    }

    pub(super) fn lay(&self) -> &'static str {
        let usual = if self.sort() == "coupon" { "ticket" } else { "" };
        LAYOUTS.into_iter().find(|name| self.has(name)).unwrap_or(usual)
    }

    pub(super) fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.has(name))
    }

    pub(super) fn dark(&self) -> bool {
        match self.skin() {
            Some("neon" | "matrix" | "aurora" | "holo") => true,
            Some("clay" | "crystal" | "sketch" | "metal" | "paper") => false,
            _ if self.lay() == "inline" => false,
            _ => matches!(self.look.variant, None | Some(Variant::Solid | Variant::Shadow | Variant::Raised | Variant::Glow | Variant::Gradient)),
        }
    }

    pub(super) fn inks(&self) -> String {
        let both = if matches!(self.skin(), Some("clay" | "crystal" | "sketch")) { SHEET } else { "" };
        if self.dark() {
            cx(&["[--sn-mix:#fff] [--sn-good:#34d399]", NIGHT])
        } else if matches!(self.skin(), Some("paper" | "metal")) {
            cx(&["[--sn-mix:#000] [--sn-good:#047857]", DAY])
        } else {
            cx(&["[--sn-mix:#000] [--sn-good:#047857] dark:[--sn-mix:#fff] dark:[--sn-good:#34d399]", both, PAPER])
        }
    }

    pub(super) fn ways(&self) -> Vec<SnipWay> {
        let named = || tools::chosen(&self.with.clone().unwrap_or_else(|| Strs::from("js")).0);
        if let Some(all) = self.systems.as_ref().or(self.ways.as_ref()) {
            return all.0.clone();
        }
        if let Some(names) = &self.install {
            let packages = tools::packages(&names.0);
            let version = if self.versions.is_some() { Some("{version}") } else { self.version.as_deref() };
            return named()
                .into_iter()
                .filter_map(|name| tools::install(&name, &packages, version, self.has("dev"), self.has("global")).map(|code| SnipWay { name, code, prompt: None }))
                .collect();
        }
        if let Some(code) = &self.convert {
            return named().into_iter().filter_map(|name| tools::convert(&name, code).map(|code| SnipWay { name, code, prompt: None })).collect();
        }
        self.curl.as_ref().map(|call| call.ways().0).unwrap_or_default()
    }

    pub(super) fn way(&self, value: &str) -> SnipWay {
        let ways = self.ways();
        let at = ways.iter().position(|way| way.name == value).unwrap_or(0);
        ways.into_iter().nth(at).unwrap_or_else(|| SnipWay { name: String::new(), code: self.code.clone().unwrap_or_default(), prompt: None })
    }

    pub(super) fn blanks(&self) -> Vec<SnipBlank> {
        let mut all = self.blanks.clone().unwrap_or_default().0;
        if let Some(versions) = self.versions.clone().filter(|versions| !versions.is_empty()) {
            let value = self.version.clone().unwrap_or_else(|| versions.0[0].clone());
            all.push(fillin(VERSION).value(value).choices(versions));
        }
        all
    }

    pub(super) fn flags(&self) -> &[SnipFlag] {
        self.flags.as_ref().map_or(&[], |flags| &flags.0)
    }

    pub(super) fn marks(&self) -> bool {
        self.sort().is_empty()
    }

    fn mark(&self, way: &SnipWay) -> String {
        let lower = way.name.to_lowercase();
        let windows = lower.starts_with("win") || matches!(lower.as_str(), "powershell" | "scoop" | "choco");
        let usual = if !self.marks() { "" } else if windows { "PS>" } else { "$" };
        way.prompt.clone().or_else(|| self.prompt.clone()).unwrap_or_else(|| usual.into())
    }

    pub(super) fn plan(&self, way: &SnipWay) -> Plan {
        let prompt = self.mark(way);
        let blanks = self.blanks();
        let named = self.shell.as_deref().and_then(Tongue::named);
        let quiet = !self.marks() || (prompt.trim().is_empty() && blanks.is_empty());
        let tongue = named.unwrap_or(if quiet { Tongue::Plain } else { Tongue::of(&prompt) });
        let mut names: Vec<String> = blanks.into_iter().map(|blank| blank.name).collect();
        let mut code = way.code.trim_end_matches(['\n', '\r']).to_string();
        if let Some(version) = self.version.as_ref().filter(|_| self.versions.is_none()) {
            code = code.replace("{version}", &quote::tidy(version));
        }
        if !self.flags().is_empty() {
            names.push(FLAGS.into());
            if !code.contains("{flags}") {
                let mut lines: Vec<String> = code.lines().map(String::from).collect();
                let last = lines.iter().rposition(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'));
                if let Some(line) = last.and_then(|at| lines.get_mut(at)) {
                    line.push_str(" {flags}");
                }
                code = lines.join("\n");
            }
        }
        Plan { rows: quote::read(&code, tongue, &names), tongue, prompt }
    }

    pub(super) fn filled(&self, held: &Held, name: &str) -> String {
        let kept = held.fills.iter().find(|(known, _)| known == name).map(|(_, value)| value.clone());
        kept.unwrap_or_else(|| self.blanks().into_iter().find(|blank| blank.name == name).map(|blank| blank.value).unwrap_or_default())
    }

    pub(super) fn flagged(&self, held: &Held, flag: &SnipFlag) -> bool {
        held.flags.iter().find(|(known, _)| *known == flag.text).map_or(flag.on, |(_, on)| *on)
    }

    pub(super) fn fill(&self, held: &Held, name: &str) -> Fill {
        if name == FLAGS && !self.flags().is_empty() {
            let on: Vec<&str> = self.flags().iter().filter(|flag| self.flagged(held, flag)).map(|flag| flag.text.as_str()).collect();
            return if on.is_empty() { Fill::Skip } else { Fill::Raw(on.join(" ")) };
        }
        let Some(blank) = self.blanks().into_iter().find(|blank| blank.name == name) else { return Fill::Lost };
        let value = self.filled(held, name);
        match (value.trim().is_empty(), blank.optional) {
            (true, true) => Fill::Skip,
            (true, false) => Fill::Lost,
            _ if blank.encoded => Fill::Text(item::encode(value.trim())),
            _ => Fill::Text(value),
        }
    }

    pub(super) fn spots(&self, line: &str) -> Vec<(usize, usize)> {
        if self.has("uncovered") {
            return Vec::new();
        }
        guard::spots(line, self.sort(), self.mask.as_ref().map_or(&[], |mask| &mask.0))
    }

    pub(super) fn text(&self, plan: &Plan, rows: &[Row], held: &Held) -> Result<String, String> {
        let text = clip(rows, plan.tongue, self.has("comments"), &|name| self.fill(held, name))?;
        if !self.has("masked") {
            return Ok(text);
        }
        Ok(text.lines().map(|line| guard::blot(line, &self.spots(line))).collect::<Vec<_>>().join("\n"))
    }

    pub(super) fn groups(rows: &[Row]) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for (at, row) in rows.iter().enumerate() {
            match row.sort {
                Sort::Command => out.push((at, at + 1)),
                Sort::More => {
                    if let Some(last) = out.last_mut() {
                        last.1 = at + 1;
                    }
                }
                _ => {}
            }
        }
        out
    }

    pub(super) fn wide(&self) -> bool {
        self.lay() == "terminal" || self.lay() == "block" || !self.ways().is_empty() || !self.flags().is_empty() || self.steps.is_some() || self.output.is_some() || self.title.is_some()
    }

    pub(super) fn paint(&self) -> String {
        if self.skin().is_some_and(|skin| skin != "beam") {
            return self.inks();
        }
        if self.lay() == "button" {
            return self.look.variant.unwrap_or_default().paint(self.look.tone());
        }
        cx(&[&crate::kit::data::code_paint(&self.look), &self.inks()])
    }

    pub(super) fn root_class(&self) -> String {
        let text = self.look.pick(["text-[0.7rem]", "text-xs", "text-[0.8125rem]", "text-sm", "text-base"]);
        let round = self.look.radius_or(if self.lay() == "hero" { Radius::Full } else { Radius::Xl });
        let round = if self.wide() && round == Radius::Full { Radius::Xl } else { round };
        let space = if self.wide() {
            "flex-col"
        } else if self.lay() == "ticket" {
            "items-center"
        } else {
            self.look.pick(["items-center gap-2 py-1 pl-3 pr-1", "items-center gap-2 py-1 pl-3.5 pr-1", "items-center gap-3 py-1.5 pl-4 pr-1.5", "items-center gap-3 py-2 pl-5 pr-2", "items-center gap-4 py-2.5 pl-6 pr-2.5"])
        };
        match self.lay() {
            "inline" => cx(&["ot-sn ot-sn-in-line font-mono", &self.inks(), round_small(self.look.radius)]),
            "button" => cx(&["ot-sn ot-sn-btn font-mono", text, self.look.radius_or(Radius::Lg).class(), &self.paint()]),
            lay => cx(&["ot-sn flex min-w-0 max-w-full font-mono", if matches!(lay, "hero" | "ticket") { "" } else { "w-full" }, space, text, round.class(), &self.paint()]),
        }
    }

    pub(super) fn pre_class(&self) -> String {
        let flow = if self.has("wrap") {
            "whitespace-pre-wrap break-all"
        } else if !self.flags().is_empty() || !self.blanks().is_empty() {
            "overflow-x-auto whitespace-pre-wrap break-words [scrollbar-width:none] sm:whitespace-pre sm:break-normal"
        } else {
            "overflow-x-auto whitespace-pre [scrollbar-width:none]"
        };
        crate::tw(&cx(&["m-0 min-w-0 flex-1 py-1.5 leading-6", flow]), self.code_class.as_deref())
    }

    pub(super) fn copy_class(&self) -> String {
        cx(&[crate::kit::FOCUS_RING, self.look.tone_or(Color::Primary).focus])
    }
}

fn round_small(radius: Option<Radius>) -> &'static str {
    radius.unwrap_or(Radius::Sm).class()
}

pub struct Calm {
    pub text: String,
    pub oncopy: Option<Tell>,
}

impl<N> Snippet<N> {
    pub fn calm(self) -> (Snippet<()>, Vec<N>, Calm) {
        let (p, kids) = self.split();
        let plan = p.plan(&p.way(""));
        let text = p.text(&plan, &plan.rows, &NONE).unwrap_or_default();
        let oncopy = p.oncopy.clone();
        (p, kids, Calm { text, oncopy })
    }
}

pub fn light<N>(p: &Snippet<()>, kids: Vec<N>, copied: bool) -> Part<N> {
    view::dress(view::draw(p, &view::Now { on: copied.then_some(""), live: None }, kids), p)
}

fn lively<N>(kit: &Kit, mind: &super::Mind, value: &str, slots: Slots<N>) -> Part<N> {
    let mood = &mind.snip;
    let now = view::Now { on: mood.on.as_deref(), live: Some(view::Live { kit, mood, said: &mind.said, shakes: mind.shakes, value }) };
    view::dress(view::draw(&kit.p, &now, slots.kids), &kit.p)
}

pub fn shared(act: &Act) -> Option<String> {
    match act {
        Act::Snip(Deed::Share(url)) => Some(url.clone()),
        _ => None,
    }
}

#[macro_export]
macro_rules! snippet {
    (@view $p:ident $a:tt [] [$($o:tt)*]) => { $crate::__weigh_snip!([$($o)*] bell [] [] $p $a) };
    (@view $p:ident $a:tt [$b:expr] [$($o:tt)*]) => { $crate::__weigh_snip!([$($o)*] rich [$b] [] $p $a) };
    ($code:literal $(, $($t:tt)*)?) => { $crate::__go!(@start snippet Snippet; code: $code $(, $($t)*)?) };
    ({ $($code:tt)* } $(, $($t:tt)*)?) => { $crate::__go!(@start snippet Snippet; code: { $($code)* } $(, $($t)*)?) };
    ($k:ident : $($t:tt)*) => { $crate::__go!(@start snippet Snippet; $k : $($t)*) };
    ($code:expr $(, $($t:tt)*)?) => { $crate::__go!(@start snippet Snippet; code: $code $(, $($t)*)?) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_snip {
    ([] bell [] [] $p:ident $a:tt) => { $crate::__snip_light!(bell $p $a) };
    ([] mute [] [] $p:ident $a:tt) => { $crate::__snip_light!(mute $p $a) };
    ([] rich $b:tt $d:tt $p:ident $a:tt) => { $crate::__snip_rich!($b $d $p $a) };
    ([{sync $v:expr} $($o:tt)*] $k:ident [] $d:tt $p:ident $a:tt) => { $crate::__weigh_snip!([$($o)*] rich [share($v, ::std::string::String::new())] $d $p $a) };
    ([{sync $v:expr} $($o:tt)*] $k:ident $b:tt $d:tt $p:ident $a:tt) => { $crate::__weigh_snip!([$($o)*] rich $b $d $p $a) };
    ([systems $($o:tt)*] $k:ident $b:tt $d:tt $p:ident $a:tt) => { $crate::__weigh_snip!([$($o)*] rich $b [on] $p $a) };
    ([(nocopy) $($o:tt)*] bell $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] mute $($n)*) };
    ([ways $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([install $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([convert $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([versions $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([blanks $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([flags $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([curl $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([steps $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([cycle $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([output $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([onrun $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([onretry $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([(lines) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([(select) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([(haptic) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([(sound) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] rich $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_snip!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __snip_light {
    (bell $p:ident $a:tt) => {{
        let __copier = copier();
        $crate::__snip_light!(@draw $p $a __copier.copied(), move |__text: &str| __copier.copy(__text))
    }};
    (mute $p:ident $a:tt) => { $crate::__snip_light!(@draw $p $a false, |_: &str| {}) };
    (@draw $p:ident [$($a:tt)*] $done:expr, $copy:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<dyn ::core::ops::Fn(&$crate::kit::tick::Act)>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __mine(&__act))) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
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
        let (__copied, __copy) = ($done, $copy);
        let (__bare, __kids, __calm) = $p.calm();
        let __run: ::std::rc::Rc<dyn ::core::ops::Fn(&$crate::kit::tick::Act)> = ::std::rc::Rc::new(move |__act| match $crate::kit::snip::shared(__act) {
            ::core::option::Option::Some(__url) => share::send(&share::Content { url: &__url, ..::core::default::Default::default() }, |_| {}),
            ::core::option::Option::None => {
                __copy(&__calm.text);
                if let ::core::option::Option::Some(__tell) = &__calm.oncopy {
                    __tell(::core::clone::Clone::clone(&__calm.text));
                }
            }
        });
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($crate::kit::snip::light(&__bare, __kids, __copied), &__run, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __snip_rich {
    ([] $d:tt $p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state(::std::string::String::new());
        $crate::__snip_rich!([__own] $d $p $a)
    }};
    ([$b:expr] [$($d:ident)?] $p:ident [$($a:tt)*]) => {{
        let __bound = $b;
        $crate::__snip_guess!($($d)? $p __bound);
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::snip::Kit, $crate::kit::Snippet<Node>, $p, move || __bound.get(), move |__new| __bound.set(__new), __attrs, __snip_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __snip_guess {
    ($p:ident $bound:ident) => {};
    ($d:ident $p:ident $bound:ident) => {
        let __names = $p.names();
        effect((), move || {
            if $bound.get().is_empty() {
                if let ::core::option::Option::Some(__name) = $crate::kit::snip::guess(&__names, &device::platform()) {
                    $bound.set(__name);
                }
            }
        });
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __snip_ask {
    ($run:ident $ask:expr) => {
        match $ask {
            ::core::option::Option::Some($crate::kit::tick::Ask::Snip($crate::kit::snip::Wish::Copy(__key, __text))) => {
                let __mine = ::std::rc::Rc::clone($run);
                let __told = ::core::clone::Clone::clone(&__text);
                clipboard::write_then(&__text, move |__answer| {
                    __go(&__mine, &$crate::kit::tick::Act::Snip($crate::kit::snip::Deed::Wrote(__key, __told, __answer.is_ok())), &::core::default::Default::default());
                });
            }
            ::core::option::Option::Some($crate::kit::tick::Ask::Snip($crate::kit::snip::Wish::Picked)) => {
                let __text = page::selection();
                if !__text.trim().is_empty() {
                    __go($run, &$crate::kit::tick::Act::Snip($crate::kit::snip::Deed::Take(__text)), &::core::default::Default::default());
                }
            }
            ::core::option::Option::Some($crate::kit::tick::Ask::Snip($crate::kit::snip::Wish::Share(__url))) => {
                share::send(&share::Content { url: &__url, ..::core::default::Default::default() }, |_| {});
            }
            ::core::option::Option::Some($crate::kit::tick::Ask::Select(__box)) => {
                timer::after(0, move || page::select(&__box));
            }
            _ => {}
        }
    };
}
