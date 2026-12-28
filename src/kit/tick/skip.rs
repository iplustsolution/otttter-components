use super::skip_css::{ease, escaped, landing, present, room, AURORA, CLAY, CRYSTAL, GLASS, NEON, PLATE};
use super::{part, sign, Kid, Part};
use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::many_css::{hex, hue};
use crate::kit::menu::{address, words::backward};
use crate::kit::press::{shown_keys, spoken_keys};
use crate::kit::tip::bright;
use crate::{Color, Num, Radius, Variant, Visual};

pub mod words;

use words::{place, spoken, word, SkipWord};

const INK: &str = "bg-stone-950 text-white dark:bg-white dark:text-stone-950";
const RING: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600";
const TINT: &str = "isolate before:pointer-events-none before:absolute before:inset-0 before:-z-10 before:rounded-[inherit] before:bg-current/10 before:content-['']";
const CAP: &str = "inline-flex shrink-0 items-center rounded border border-current/35 px-[0.45em] font-sans text-[0.78em] font-medium leading-[1.6]";
const HELD: [&str; 8] = ["alt", "option", "ctrl", "control", "mod", "meta", "cmd", "command"];

props! {
    Skiplink [
        "left", "center", "right", "bottom", "wide", "inline", "shown", "menu",
        "auto", "smooth", "quiet", "enter", "neon", "aurora", "clay", "crystal",
    ] {
        text: String,
        to: String,
        icon: Visual,
        items: SkipItems,
        label: String,
        lang: String,
        offset: Num,
        motion: String,
        hotkey: String,
        onskip: Tell,
        item_class: String,
        first: String,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkipItem {
    pub to: String,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub hint: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkipItems(pub Vec<SkipItem>);

pub fn skipto(to: impl Into<String>) -> SkipItem {
    SkipItem { to: to.into(), text: None, icon: None, hint: None }
}

impl SkipItem {
    pub fn text(mut self, text: impl Into<String>) -> SkipItem {
        self.text = Some(text.into());
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> SkipItem {
        self.icon = Some(icon.into());
        self
    }
    pub fn hint(mut self, hint: impl ToString) -> SkipItem {
        self.hint = Some(hint.to_string());
        self
    }
}

impl From<&str> for SkipItem {
    fn from(to: &str) -> SkipItem {
        skipto(to)
    }
}

impl From<String> for SkipItem {
    fn from(to: String) -> SkipItem {
        skipto(to)
    }
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for SkipItem {
    fn from((to, text): (A, B)) -> SkipItem {
        skipto(to).text(text)
    }
}

impl<R: Into<SkipItem>> From<Vec<R>> for SkipItems {
    fn from(all: Vec<R>) -> SkipItems {
        SkipItems(all.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<SkipItem>, const N: usize> From<[R; N]> for SkipItems {
    fn from(all: [R; N]) -> SkipItems {
        SkipItems(all.into_iter().map(Into::into).collect())
    }
}

fn away(to: &str) -> bool {
    to.starts_with(['/', '?', '.']) || (to.contains(':') && !to.starts_with('#'))
}

fn spot(to: &str) -> &str {
    match to.trim().trim_start_matches('#') {
        "" => "main",
        id => id,
    }
}

fn link(to: &str) -> Option<String> {
    let to = to.trim();
    if away(to) {
        return address(to);
    }
    let mut link = String::from("#");
    for letter in spot(to).chars().filter(|letter| !letter.is_control()) {
        if letter.is_whitespace() {
            link.push_str("%20");
        } else {
            link.push(letter);
        }
    }
    Some(link)
}

fn on_focus(classes: &str) -> String {
    let kept = classes.split(' ').filter(|class| !class.contains("hover:") && !class.contains("active:"));
    kept.map(|class| format!("focus:{class} ")).collect()
}

impl<N> Skiplink<N> {
    fn many(&self) -> bool {
        self.items.as_ref().is_some_and(|items| !items.0.is_empty())
    }

    fn mirrored(&self) -> bool {
        backward(self.lang.as_deref())
    }

    fn pinned(&self) -> bool {
        self.look.has("shown") || self.look.has("inline")
    }

    fn say(&self, which: SkipWord) -> String {
        word(self.lang.as_deref(), which).into()
    }

    fn title(&self) -> String {
        self.label.clone().unwrap_or_else(|| self.say(SkipWord::Title))
    }

    fn layer(&self, when: &str) -> String {
        let look = &self.look;
        if look.has("shown") {
            return "relative w-fit max-w-full".into();
        }
        if look.has("inline") {
            return format!("relative w-fit max-w-full transition-opacity duration-200 motion-reduce:transition-none not-{when}:not-active:sr-only not-{when}:not-active:opacity-0");
        }
        let lit = |class: &str| format!("{when}:{class} active:{class}");
        let low = look.has("bottom");
        let across = match () {
            () if look.has("wide") => "inset-x-0 justify-center",
            () if look.has("center") => "inset-x-0 mx-auto w-fit",
            () if look.has("right") || (self.mirrored() && !look.has("left")) => "right-4",
            () => "left-4",
        };
        let up = match (low, look.has("wide")) {
            (false, false) => "top-4",
            (false, true) => "top-0",
            (true, false) => "bottom-[max(1rem,env(safe-area-inset-bottom))]",
            (true, true) => "bottom-0 pb-[max(0.5rem,env(safe-area-inset-bottom))]",
        };
        let moves = match (self.motion.as_deref().map(str::trim), low, self.many()) {
            (Some("fade"), ..) => String::new(),
            (Some("pop"), ..) => cx(&["scale-90", &lit("scale-100"), if low { "origin-bottom" } else { "origin-top" }]),
            (Some("unfold"), ..) => cx(&["[clip-path:inset(0_50%)]", &lit("[clip-path:inset(-4rem)]")]),
            (_, true, true) => cx(&["translate-y-[calc(100%+2rem)]", &lit("translate-y-0")]),
            (_, false, true) => cx(&["-translate-y-[calc(100%+2rem)]", &lit("translate-y-0")]),
            (_, true, false) => cx(&["translate-y-24", &lit("translate-y-0")]),
            (_, false, false) => cx(&["-translate-y-24", &lit("translate-y-0")]),
        };
        let quiet = if self.many() || matches!(self.motion.as_deref().map(str::trim), Some("fade" | "pop" | "unfold")) { cx(&["pointer-events-none", &lit("pointer-events-auto")]) } else { String::new() };
        let width = if look.has("wide") { "" } else { "max-w-[calc(100vw-2rem)]" };
        cx(&["fixed z-[100] opacity-0 transition duration-200 ease-[cubic-bezier(.22,1,.36,1)] motion-reduce:transition-none print:hidden", &lit("opacity-100"), across, up, width, &moves, &quiet])
    }

    fn skin(&self) -> Option<String> {
        let look = &self.look;
        let named = bright(hue(look.color.unwrap_or_default()));
        match () {
            () if look.has("neon") => Some(cx(&[NEON, named])),
            () if look.has("aurora") => Some(AURORA.into()),
            () if look.has("clay") => Some(CLAY.into()),
            () if look.has("crystal") => Some(CRYSTAL.into()),
            () => None,
        }
    }

    fn paint(&self) -> String {
        let (look, tone) = (&self.look, self.look.tone());
        if let Some(skin) = self.skin() {
            return skin;
        }
        match look.variant_or(Variant::Solid) {
            Variant::Solid if matches!(look.color, None | Some(Color::Default)) => cx(&[INK, "shadow-lg"]),
            Variant::Solid => cx(&[tone.solid, "shadow-lg"]),
            Variant::Soft => cx(&[PLATE, tone.text, TINT]),
            Variant::Outline => cx(&[PLATE, tone.text, tone.line]),
            Variant::Dashed => cx(&[PLATE, tone.text, tone.line, "border-dashed"]),
            Variant::Ghost => cx(&[PLATE, tone.text]),
            Variant::Link => cx(&[PLATE, tone.text, "underline underline-offset-4"]),
            Variant::Glass => cx(&[GLASS, if look.color.is_some() { tone.text } else { "" }]),
            filled => filled.paint(tone),
        }
    }

    fn filled(&self) -> bool {
        let strong = matches!(self.look.variant, Some(Variant::Solid | Variant::Gradient | Variant::Glow | Variant::Raised | Variant::Shadow));
        self.look.has("neon") || self.look.has("aurora") || (strong && self.skin().is_none())
    }

    fn plate(&self) -> String {
        match self.look.variant {
            _ if self.filled() => self.paint(),
            _ => self.skin().unwrap_or_else(|| if self.look.variant == Some(Variant::Glass) { GLASS.into() } else { cx(&[PLATE, "text-stone-700 dark:text-stone-200"]) }),
        }
    }

    fn row(&self) -> String {
        let (look, tone) = (&self.look, self.look.tone());
        let size = look.pick([
            "min-h-6 gap-1.5 px-2 text-xs",
            "min-h-7 gap-1.5 px-2.5 text-xs",
            "min-h-[2.125rem] gap-2 px-3 text-sm",
            "min-h-10 gap-2 px-4 text-base",
            "min-h-12 gap-2.5 px-5 text-lg",
        ]);
        let round = match look.radius {
            None => "rounded-lg",
            Some(Radius::None) => "rounded-none",
            Some(Radius::Sm) => "rounded",
            Some(Radius::Full) if !look.has("menu") => "rounded-full",
            Some(_) => "rounded-lg",
        };
        let rest = match look.variant {
            _ if self.filled() => "",
            Some(Variant::Soft) => tone.soft,
            Some(Variant::Outline | Variant::Dashed) => tone.outline,
            Some(Variant::Link) => "underline underline-offset-4",
            _ if look.color.is_some() => tone.text,
            _ => "",
        };
        let lit = if self.filled() { "hover:bg-current/10 focus:bg-current/20 focus:outline-2 focus:outline-current".to_string() } else { cx(&["hover:bg-stone-900/[0.06] dark:hover:bg-white/10 focus:outline-2 focus:outline-offset-1 focus:outline-transparent", &on_focus(tone.solid)]) };
        let shape = if look.has("menu") { "w-full" } else { "w-fit whitespace-nowrap" };
        crate::tw(&cx(&["group/skip flex items-center font-medium transition-colors duration-150 motion-reduce:transition-none pointer-coarse:min-h-10", shape, size, round, rest, &lit]), self.item_class.as_deref())
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        if self.many() {
            let round = match look.radius {
                None => "rounded-[0.875rem]",
                Some(Radius::Full) if look.has("menu") => "rounded-2xl",
                Some(round) => round.class(),
            };
            let shape = match (look.has("menu"), look.has("wide") && !self.pinned()) {
                (true, _) => "flex min-w-56 flex-col p-1.5",
                (_, true) => "flex flex-wrap items-center gap-x-3 gap-y-1 px-4 py-2 border-x-0",
                _ => "flex flex-wrap items-center gap-x-2 gap-y-1 p-1.5",
            };
            return look.finish(&cx(&[&self.layer("focus-within"), shape, if look.has("wide") && !self.pinned() { "rounded-none" } else { round }, &self.plate()]));
        }
        let round = match look.radius {
            None => "rounded-lg",
            Some(round) => round.class(),
        };
        let size = look.pick(["px-2.5 py-1 text-xs", "px-3 py-1.5 text-xs", "px-4 py-2 text-sm", "px-5 py-2.5 text-base", "px-6 py-3 text-lg"]);
        let round = if look.has("wide") && !self.pinned() { "rounded-none" } else { round };
        look.finish(&cx(&["inline-flex items-center gap-2 font-semibold", &self.layer("focus"), size, round, &self.paint(), RING]))
    }

    fn all(&self) -> Vec<String> {
        let single = [self.to.clone().unwrap_or_else(|| "main".into())];
        let given: Vec<&String> = match &self.items {
            Some(items) if !items.0.is_empty() => items.0.iter().map(|item| &item.to).collect(),
            _ => single.iter().collect(),
        };
        let mut ids: Vec<String> = Vec::new();
        for to in given.into_iter().filter(|to| !away(to.trim())) {
            let id = escaped(spot(to));
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    pub fn css(&self) -> String {
        let (look, ids) = (&self.look, self.all());
        let mut css = String::new();
        if ids.is_empty() {
            return css;
        }
        if !look.has("quiet") {
            let ring = match look.color {
                None | Some(Color::Default) => "#ea580c",
                Some(color) => hex(hue(color)),
            };
            css.push_str(&landing(&ids, ring));
        }
        if let Some(offset) = self.offset.map(Num::get).filter(|offset| offset.is_finite()) {
            css.push_str(&room(&ids, offset.clamp(0.0, 2000.0)));
        }
        if look.has("smooth") {
            css.push_str(ease());
        }
        if look.has("auto") {
            css.push_str(&present(&ids));
        }
        css
    }

    pub fn hot(&mut self) -> Option<(String, String)> {
        let held = |keys: &&str| keys.split('+').any(|key| HELD.contains(&key.trim().to_ascii_lowercase().as_str()));
        let keys: Vec<&str> = self.hotkey.as_deref()?.split(',').map(str::trim).filter(held).collect();
        if keys.is_empty() {
            self.hotkey = None;
            return None;
        }
        let keys = keys.join(",");
        let id = if self.many() { format!("{}-first", self.look.id_or("skip", &keys)) } else { self.look.id_or("skip", &keys) };
        self.hotkey = Some(keys.clone());
        self.first = Some(id.clone());
        Some((keys, id))
    }

    fn caps(&self) -> Option<Part<N>> {
        let mut caps = Vec::new();
        if let Some(keys) = &self.hotkey {
            caps.push(shown_keys(keys));
        }
        if self.look.has("enter") {
            caps.push("↵".into());
        }
        (!caps.is_empty()).then(|| {
            part("span", "ms-auto inline-flex shrink-0 gap-1 ps-1 opacity-75").set("aria-hidden", "true").all(caps.into_iter().map(|cap| part("kbd", CAP).say(cap)))
        })
    }

    fn tongue(&self, root: Part<N>) -> Part<N> {
        let known = spoken(self.lang.as_deref());
        root.put("lang", known.map(Into::into)).when(known.is_some() && self.mirrored(), "dir", "rtl")
    }

    fn here(&self, link: Part<N>, to: &str) -> Part<N> {
        link.put("data-jp", (self.look.has("auto") && !away(to.trim())).then(|| spot(to).to_string()))
    }

    fn styled(&self, mut root: Part<N>, css: String) -> Part<N> {
        root.main = true;
        let root = root.when(self.look.has("smooth"), "data-jp-ease", "");
        if css.is_empty() {
            return root;
        }
        root.add(part("style", "").say(css))
    }

    pub fn draw(&mut self) -> Part<N> {
        let class = self.class();
        if self.many() {
            return self.bar(class);
        }
        let to = self.to.clone().unwrap_or_else(|| "main".into());
        let mut root = part("a", class)
            .set("href", link(&to).unwrap_or_else(|| "#main".into()))
            .put("id", self.first.take().or_else(|| self.look.id.take()))
            .put("aria-label", self.label.clone())
            .put("aria-keyshortcuts", self.hotkey.as_deref().map(spoken_keys));
        if let Some(icon) = self.icon.take() {
            root = root.add(sign("inline-flex shrink-0 [&_svg]:size-[1.15em]", icon));
        }
        let kids = std::mem::take(&mut self.kids);
        root = match (self.text.take(), kids.is_empty()) {
            (Some(text), _) => root.say(text),
            (None, true) => root.say(self.say(SkipWord::Jump)),
            (None, false) => root.all(kids.into_iter().map(Kid::Own)),
        };
        if let Some(caps) = self.caps() {
            root = root.add(caps);
        }
        root = self.here(self.tongue(root), &to);
        let css = self.css();
        self.styled(root, css)
    }

    fn bar(&mut self, class: String) -> Part<N> {
        let (title, row, menu, css) = (self.title(), self.row(), self.look.has("menu"), self.css());
        let mut head = part("div", if menu { "flex items-center gap-2 px-3 pb-1 pt-1.5 text-xs font-medium opacity-80" } else { "flex shrink-0 items-center gap-2 ps-2.5 text-xs font-medium opacity-80" });
        if let Some(icon) = self.icon.take() {
            head = head.add(sign("inline-flex shrink-0 [&_svg]:size-4", icon));
        }
        head = head.add(part("span", "").set("aria-hidden", "true").say(title.clone()));
        if let (true, Some(caps)) = (menu, self.caps()) {
            head = head.add(caps);
        }
        let (first, keys) = (self.first.take(), self.hotkey.as_deref().map(spoken_keys));
        let mut list = part("ul", if menu { "flex list-none flex-col gap-px" } else { "flex list-none flex-wrap items-center gap-1" }).set("role", "list");
        let links = self.items.take().unwrap_or_default().0.into_iter().filter_map(|item| link(&item.to).map(|href| (item, href)));
        for (at, (item, href)) in links.enumerate() {
            let text = item.text.unwrap_or_else(|| place(self.lang.as_deref(), if away(item.to.trim()) { item.to.trim() } else { spot(&item.to) }));
            let mut row = part("a", row.clone()).set("href", href);
            if at == 0 {
                row = row.put("id", first.clone()).put("aria-keyshortcuts", keys.clone());
            }
            if let Some(icon) = item.icon {
                row = row.add(sign("inline-flex shrink-0 opacity-80 [&_svg]:size-4", icon));
            }
            row = row.add(part("span", if menu { "min-w-0 flex-1 truncate" } else { "" }).say(text));
            if let Some(hint) = item.hint {
                row = row.say(" ").add(part("span", "shrink-0 text-[0.86em] font-normal tabular-nums opacity-80").say(hint));
            }
            list = list.add(self.here(part("li", "min-w-0").add(row), &item.to));
        }
        list = list.all(std::mem::take(&mut self.kids).into_iter().map(|kid| part("li", "min-w-0").add(Kid::Own(kid))));
        let mut root = part("nav", class).put("id", self.look.id.take()).set("aria-label", title).add(head).add(list);
        if let (false, Some(caps)) = (menu, self.caps()) {
            root = root.add(caps);
        }
        root = self.tongue(root);
        self.styled(root, css)
    }
}

pub fn landed(href: &str) -> String {
    href.trim_start_matches('#').replace("%20", " ")
}

#[macro_export]
macro_rules! skiplink {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__skiplink!(@weigh $p $a plain $o) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start skiplink Skiplink; text: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start skiplink Skiplink; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __skiplink {
    (@weigh $p:ident $a:tt $how:ident [hotkey $($o:tt)*]) => {{
        if let ::core::option::Option::Some((__keys, __first)) = $p.hot() {
            hotkey(&__keys, move || page::focus(&__first));
        }
        $crate::__skiplink!(@weigh $p $a $how [$($o)*])
    }};
    (@weigh $p:ident $a:tt $how:ident [onskip $($o:tt)*]) => { $crate::__skiplink!(@weigh $p $a told [$($o)*]) };
    (@weigh $p:ident [$($a:tt)*] $how:ident []) => {{
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __told = $p.onskip.take();
        let __node: Node = $crate::kit::badge::build(
            $p.draw(),
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = $crate::__skiplink!(@tell $how __told __tag __attrs __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        );
        __node
    }};
    (@tell plain $told:ident $tag:ident $attrs:ident $kids:ident) => {{
        let _ = &$told;
        Node::element($tag, $attrs, $kids)
    }};
    (@tell told $told:ident $tag:ident $attrs:ident $kids:ident) => {{
        let __href = $attrs.iter().find(|__attr| __attr.name == "href").and_then(|__attr| __attr.rendered()).map(|(_, __href)| $crate::kit::skip::landed(&__href));
        let __node = Node::element($tag, $attrs, $kids);
        match (__href, $told.clone()) {
            (::core::option::Option::Some(__place), ::core::option::Option::Some(__tell)) if $tag == "a" => $crate::__join!(__node; onclick: move |_: ::otttter::Event| __tell(__place.clone())),
            _ => __node,
        }
    }};
}
