use super::menu_css::{fly_css, panel_css, SKIN_NAMES};
use super::{part, Kid, Part};
use crate::kit::entry::Tell;
use crate::kit::overlay::{anchored, button_look, hanging, place, Align, Side};
use crate::kit::cx;
use crate::{Color, Look, Num, Variant, Visual};

mod face;
pub mod plan;
pub mod words;

pub use face::{Asking, Opens};
pub use plan::{Chord, MenuPick, Route, Spot, Stroke, Travel};

use words::{word, MenuWord};

const SURFACE: &str = "flex-col max-w-[calc(100vw-1rem)] border border-stone-900/[0.08] bg-white p-1.5 text-stone-700 shadow-[inset_0_1px_0_rgb(255_255_255/0.8),0_1px_2px_-1px_rgb(28_25_23/0.14),0_14px_28px_-14px_rgb(28_25_23/0.2),0_40px_72px_-28px_rgb(28_25_23/0.34)] dark:border-white/10 dark:bg-stone-900 dark:text-stone-200 dark:shadow-[inset_0_1px_0_rgb(255_255_255/0.06),0_2px_4px_-1px_rgb(0_0_0/0.5),0_18px_34px_-14px_rgb(0_0_0/0.7),0_48px_80px_-24px_rgb(0_0_0/0.9)] dark:[--ot-me-p:var(--color-stone-900)]";
const HEIGHT: &str = "max-h-[min(26rem,calc(100dvh-2rem))]";
const FIND: &str = "h-9 w-full min-w-0 flex-1 appearance-none border-0 bg-transparent p-0 text-[1em] text-stone-900 outline-none placeholder:text-stone-500 dark:text-white dark:placeholder:text-stone-400 [&::-webkit-search-cancel-button]:hidden max-sm:text-base";
const FIND_BOX: &str = "ot-me-m -mx-1.5 -mt-1.5 mb-1.5 flex shrink-0 items-center gap-2.5 border-b border-stone-900/[0.08] px-4 py-0.5 text-stone-500 dark:border-white/10 dark:text-stone-400 [&_svg]:size-4 [&_svg]:shrink-0";
const HEAD: &str = "-mx-1.5 -mt-1.5 mb-1.5 shrink-0 border-b border-stone-900/[0.08] px-4 py-3 dark:border-white/10";
const FOOT: &str = "ot-me-m -mx-1.5 -mb-1.5 mt-1.5 flex shrink-0 items-center gap-2 border-t border-stone-900/[0.08] px-4 py-2.5 text-[0.86em] text-stone-600 dark:border-white/10 dark:text-stone-400";
const LINE: &str = "-mx-1.5 my-1.5 h-px shrink-0 bg-stone-900/[0.08] dark:bg-white/10";
const TITLE: &str = "ot-me-m px-2.5 pt-2 pb-1 text-[0.78em] font-medium text-stone-500 dark:text-stone-400";
pub const MANY: usize = 7;

props! {
    #[derive(Clone)]
    MenuItem ["disabled", "stay", "new", "external", "loading", "live", "ask", "radio", "switch"] {
        label: String,
        icon: Visual,
        hint: String,
        keys: String,
        href: String,
        disabled: bool,
        checked: bool,
        radio: bool,
        switch: bool,
        value: String,
        text: String,
        badge: String,
        tile: Color,
        dot: Color,
        avatar: String,
        photo: String,
        picture: String,
        end: N,
        ask: String,
        why: String,
        loading: bool,
        lang: String,
    }
}

props! {
    Submenu ["disabled", "wide"] {
        label: String,
        icon: Visual,
        hint: String,
        text: String,
        badge: String,
        tile: Color,
        dot: Color,
        avatar: String,
        photo: String,
        disabled: bool,
        back: String,
        lang: String,
        panel_class: String,
    }
}

props! {
    MenuSep [] {}
}

props! {
    MenuLabel [] {}
}

props! {
    MenuGroup ["quick"] {
        label: String,
    }
}

props! {
    Dropdown [
        "top", "bottom", "left", "right", "start", "end", "center",
        "fit", "wide", "search", "stay", "sheet", "show", "dense", "inline",
        "glass", "neon", "terminal", "paper", "clay", "aurora",
    ] {
        label: String,
        trigger: N,
        header: N,
        icon: Visual,
        trigger_class: String,
        panel_class: String,
        main: N,
        footer: N,
        user: String,
        user_text: String,
        user_photo: String,
        cols: Num,
        items: MenuRows,
        onpick: Tell,
        placeholder: String,
        empty: String,
        by: String,
        lang: String,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    Row,
    Line,
    Title,
    Group,
    Quick,
}

#[derive(Clone)]
pub struct MenuRow {
    pub kind: RowKind,
    pub id: String,
    pub item: MenuItem<()>,
    pub rows: Vec<MenuRow>,
}

#[derive(Clone, Default)]
pub struct MenuRows(pub Vec<MenuRow>);

fn made(kind: RowKind, label: String, rows: Vec<MenuRow>) -> MenuRow {
    MenuRow { kind, id: label.clone(), item: MenuItem { label: Some(label), ..MenuItem::default() }, rows }
}

pub fn menurow(label: impl Into<String>) -> MenuRow {
    made(RowKind::Row, label.into(), Vec::new())
}

pub fn menuline() -> MenuRow {
    made(RowKind::Line, String::new(), Vec::new())
}

pub fn menutitle(text: impl Into<String>) -> MenuRow {
    made(RowKind::Title, text.into(), Vec::new())
}

pub fn menuset(label: impl Into<String>, rows: impl Into<MenuRows>) -> MenuRow {
    made(RowKind::Group, label.into(), rows.into().0)
}

pub fn menustrip(label: impl Into<String>, rows: impl Into<MenuRows>) -> MenuRow {
    made(RowKind::Quick, label.into(), rows.into().0)
}

impl MenuRow {
    pub fn id(mut self, id: impl Into<String>) -> MenuRow {
        self.id = id.into();
        self
    }
    pub fn icon(mut self, icon: impl Into<Visual>) -> MenuRow {
        self.item.icon = Some(icon.into());
        self
    }
    pub fn hint(mut self, text: impl Into<String>) -> MenuRow {
        self.item.hint = Some(text.into());
        self
    }
    pub fn keys(mut self, keys: impl Into<String>) -> MenuRow {
        self.item.keys = Some(keys.into());
        self
    }
    pub fn href(mut self, address: impl Into<String>) -> MenuRow {
        self.item.href = Some(address.into());
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> MenuRow {
        self.item.text = Some(text.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> MenuRow {
        self.item.badge = Some(text.to_string());
        self
    }
    pub fn tile(mut self, color: impl Into<Color>) -> MenuRow {
        self.item.tile = Some(color.into());
        self
    }
    pub fn dot(mut self, color: impl Into<Color>) -> MenuRow {
        self.item.dot = Some(color.into());
        self
    }
    pub fn avatar(mut self, name: impl Into<String>) -> MenuRow {
        self.item.avatar = Some(name.into());
        self
    }
    pub fn photo(mut self, address: impl Into<String>) -> MenuRow {
        self.item.photo = Some(address.into());
        self
    }
    pub fn picture(mut self, address: impl Into<String>) -> MenuRow {
        self.item.picture = Some(address.into());
        self
    }
    pub fn checked(mut self, on: bool) -> MenuRow {
        self.item.checked = Some(on);
        self
    }
    pub fn radio(mut self, on: bool) -> MenuRow {
        self.item.radio = Some(on);
        self
    }
    pub fn switch(mut self, on: bool) -> MenuRow {
        self.item.switch = Some(on);
        self
    }
    pub fn disabled(mut self, off: bool) -> MenuRow {
        self.item.disabled = Some(off);
        self
    }
    pub fn why(mut self, reason: impl Into<String>) -> MenuRow {
        self.item.why = Some(reason.into());
        self
    }
    pub fn loading(mut self, on: bool) -> MenuRow {
        self.item.loading = Some(on);
        self
    }
    pub fn danger(mut self) -> MenuRow {
        self.item.look.color = Some(Color::Danger);
        self
    }
    pub fn color(mut self, color: impl Into<Color>) -> MenuRow {
        self.item.look.color = Some(color.into());
        self
    }
    pub fn ask(mut self, words: impl Into<String>) -> MenuRow {
        self.item.ask = Some(words.into());
        self
    }
    pub fn stay(mut self) -> MenuRow {
        self.item.look.words.push("stay");
        self
    }
    pub fn fresh(mut self) -> MenuRow {
        self.item.look.words.push("new");
        self
    }
    pub fn external(mut self) -> MenuRow {
        self.item.look.words.push("external");
        self
    }
    pub fn rows(mut self, rows: impl Into<MenuRows>) -> MenuRow {
        self.rows = rows.into().0;
        self
    }

    pub fn open<N>(self) -> (Submenu<N>, Vec<MenuRow>) {
        let MenuItem { look, label, icon, hint, text, badge, tile, dot, avatar, photo, disabled, lang, .. } = self.item;
        (Submenu { look, label, icon, hint, text, badge, tile, dot, avatar, photo, disabled, lang, ..Submenu::default() }, self.rows)
    }
}

impl From<&str> for MenuRow {
    fn from(label: &str) -> MenuRow {
        if label.trim() == "-" {
            menuline()
        } else {
            menurow(label)
        }
    }
}

impl From<String> for MenuRow {
    fn from(label: String) -> MenuRow {
        MenuRow::from(label.as_str())
    }
}

impl<R: Into<MenuRow>, const N: usize> From<[R; N]> for MenuRows {
    fn from(rows: [R; N]) -> MenuRows {
        MenuRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<MenuRow>> From<Vec<R>> for MenuRows {
    fn from(rows: Vec<R>) -> MenuRows {
        MenuRows(rows.into_iter().map(Into::into).collect())
    }
}

pub fn dress<N>(from: MenuItem<()>) -> MenuItem<N> {
    let MenuItem { look, label, icon, hint, keys, href, disabled, checked, radio, switch, value, text, badge, tile, dot, avatar, photo, picture, ask, why, loading, lang, .. } = from;
    MenuItem { look, kids: Vec::new(), end: None, label, icon, hint, keys, href, disabled, checked, radio, switch, value, text, badge, tile, dot, avatar, photo, picture, ask, why, loading, lang }
}

pub fn address(url: &str) -> Option<String> {
    let url: String = url.trim().chars().filter(|c| !c.is_control()).collect();
    let head: String = url.split(['/', '?', '#']).next().unwrap_or_default().chars().filter(|c| !c.is_whitespace()).collect();
    let scheme = head.split_once(':').map(|(scheme, _)| scheme.to_ascii_lowercase());
    (!scheme.is_some_and(|scheme| ["javascript", "vbscript", "data"].contains(&scheme.as_str()))).then_some(url)
}

impl<N> MenuItem<N> {
    pub fn named(&self) -> String {
        self.value.clone().or_else(|| self.label.clone()).unwrap_or_default()
    }

    pub fn asks(&self) -> bool {
        (self.ask.is_some() || self.look.has("ask")) && !self.silent()
    }

    pub fn hold(&mut self, on: bool) {
        self.look.words.push("bound");
        if self.radio.is_none() && self.switch.is_none() && self.checked.is_none() {
            self.checked = Some(on);
        }
    }

    pub fn wants(&mut self, on: bool, many: bool) {
        self.look.words.push("bound");
        if many {
            self.checked = Some(on);
        } else {
            self.radio = Some(on);
        }
    }

    pub fn chord(&self) -> Option<Chord> {
        let ready = self.look.has("live") && !self.silent() && self.ask.is_none() && !self.look.has("ask");
        self.keys.as_deref().filter(|_| ready).and_then(Chord::read)
    }

    pub fn light(self) -> Part<N> {
        self.row(Asking::Never, None, None)
    }
}

impl<N> Submenu<N> {
    pub fn named(&self) -> String {
        self.label.clone().unwrap_or_default()
    }

    pub fn opener(&mut self, opens: &Opens) -> Part<N> {
        let mut look = Look { color: self.look.color, class: self.look.class.take(), ..Look::default() };
        if self.look.has("disabled") {
            look.words.push("disabled");
        }
        let item = MenuItem {
            look,
            label: self.label.take(),
            icon: self.icon.take(),
            hint: self.hint.take(),
            text: self.text.take(),
            badge: self.badge.take(),
            tile: self.tile,
            dot: self.dot,
            avatar: self.avatar.take(),
            photo: self.photo.take(),
            disabled: self.disabled,
            lang: self.lang.clone(),
            ..MenuItem::default()
        };
        item.row(Asking::Never, None, Some(opens))
    }

    pub fn fly_class(&self) -> String {
        crate::tw(&cx(&["ot-me-f rounded-[0.875rem]", SURFACE, if self.look.has("wide") { "min-w-[18rem]" } else { "min-w-[12rem]" }]), self.panel_class.as_deref())
    }

    pub fn back<M>(&self, panel: &str, label: &str) -> Part<M> {
        let words = self.back.clone().unwrap_or_else(|| word(self.lang.as_deref(), MenuWord::Back).to_string());
        part("button", "ot-me-k -mx-1.5 mb-1.5 min-h-10 w-[calc(100%+0.75rem)] shrink-0 cursor-pointer items-center gap-2 border-b border-stone-900/[0.08] px-3 pb-1.5 text-left font-semibold outline-none focus-visible:bg-stone-900/[0.05] dark:border-white/10 [&_svg]:size-4")
            .set("type", "button")
            .set("role", "menuitem")
            .set("aria-label", words)
            .set("popovertarget", panel)
            .set("popovertargetaction", "hide")
            .add(part("span", "inline-flex rtl:-scale-x-100").set("aria-hidden", "true").add(Kid::from(Visual::from(crate::icons::chevron_left()))))
            .add(part("span", "min-w-0 flex-1 truncate").say(label))
    }

    pub fn mirrored(&self) -> bool {
        words::backward(self.lang.as_deref())
    }

    pub fn css(&self) -> String {
        fly_css()
    }
}

impl<N> MenuGroup<N> {
    pub fn quick(&self) -> bool {
        self.look.has("quick")
    }

    pub fn class(&self) -> String {
        self.look.finish(if self.quick() { "ot-me-q ot-me-g" } else { "ot-me-g min-w-0" })
    }
}

impl<N> MenuSep<N> {
    pub fn class(&self) -> String {
        self.look.finish(LINE)
    }
}

impl<N> MenuLabel<N> {
    pub fn class(&self) -> String {
        self.look.finish(TITLE)
    }
}

pub fn title_class() -> &'static str {
    TITLE
}

fn sides(side: Side) -> &'static str {
    match side {
        Side::Top => "top",
        Side::Left => "left",
        Side::Right => "right",
        Side::Bottom => "bottom",
    }
}

impl<N> Dropdown<N> {
    pub fn place(&self) -> (Side, Align) {
        place(&self.look, Side::Bottom, Align::Start)
    }

    pub fn side(&self) -> &'static str {
        sides(self.place().0)
    }

    pub fn wrap_classes(&self) -> String {
        let split = if self.main.is_some() { "[&>:first-child]:rounded-e-none [&>:nth-child(2)]:-ms-px [&>:nth-child(2)]:rounded-s-none" } else { "" };
        self.look.finish(&cx(&["relative inline-flex max-w-full [anchor-scope:--ot,--ot-me-p] [anchor-name:--ot]", split]))
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKIN_NAMES.into_iter().find(|name| self.look.has(name))
    }

    pub fn columns(&self) -> Option<String> {
        self.cols.map(|cols| cols.get().clamp(1.0, 4.0) as usize).filter(|cols| *cols > 1).map(|cols| cols.to_string())
    }

    pub fn css(&self, deep: bool) -> String {
        panel_css(self.columns().is_some(), self.look.has("sheet"), deep, self.skin())
    }

    fn panel(&self, layer: &str) -> String {
        let wide = match (self.columns().as_deref(), self.look.has("wide"), self.look.has("fit")) {
            (Some("2"), ..) => "min-w-[13rem] sm:w-[34rem]",
            (Some("3"), ..) => "min-w-[13rem] sm:w-[48rem]",
            (Some(_), ..) => "min-w-[13rem] sm:w-[60rem]",
            (_, true, _) => "w-[22rem]",
            (_, _, true) => "",
            _ => "min-w-[13rem]",
        };
        let radius = self.look.radius.map_or("rounded-[0.875rem]", |radius| radius.pick(["rounded-none", "rounded-md", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl"]));
        let skin = self.skin().map(|name| format!("ot-me-{name}")).unwrap_or_default();
        let dense = if self.look.has("dense") { "[&_.ot-me-r]:min-h-7 [&_.ot-me-r]:py-0.5" } else { "" };
        let size = self.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"]);
        crate::tw(&cx(&["ot-me-p", layer, SURFACE, HEIGHT, wide, radius, size, dense, &skin]), self.panel_class.as_deref())
    }

    pub fn flat(&self) -> bool {
        self.look.has("inline")
    }

    pub fn mirrored(&self) -> bool {
        words::backward(self.lang.as_deref())
    }

    pub fn stays(&self) -> bool {
        self.flat() || self.look.has("stay")
    }

    pub fn float_classes(&self) -> String {
        let (side, align) = self.place();
        if self.flat() {
            return self.panel("relative");
        }
        self.panel(&cx(&["[position-anchor:--ot]", anchored(side, align)]))
    }

    pub fn hang_classes(&self) -> String {
        let (side, align) = self.place();
        self.panel(&cx(&["absolute z-[80] supports-[anchor-scope:all]:fixed supports-[anchor-scope:all]:translate-none [position-anchor:--ot]", hanging(side, align), anchored(side, align)]))
    }

    pub fn trigger_classes(&self) -> String {
        button_look(&self.look, None, Variant::Outline, self.trigger_class.as_deref())
    }

    pub fn split_classes(&self) -> String {
        let line = if matches!(self.look.variant, None | Some(Variant::Outline)) { "" } else { "relative before:absolute before:inset-y-2 before:start-0 before:w-px before:bg-current before:opacity-30" };
        crate::tw(&cx(&[&button_look(&self.look, None, Variant::Outline, None), "px-2.5", line]), self.trigger_class.as_deref())
    }

    pub fn say(&self, which: MenuWord) -> &'static str {
        word(self.lang.as_deref(), which)
    }

    pub fn header_classes(&self) -> &'static str {
        HEAD
    }

    pub fn footer_classes(&self) -> &'static str {
        FOOT
    }

    pub fn find_classes(&self) -> (&'static str, &'static str) {
        (FIND_BOX, FIND)
    }

    pub fn summary(&self, chosen: &[String]) -> Option<String> {
        fn find(rows: &[MenuRow], id: &str) -> Option<String> {
            rows.iter().find_map(|row| if row.id == id && row.rows.is_empty() { row.item.label.clone() } else { find(&row.rows, id) })
        }
        let name = |id: &String| self.items.as_ref().and_then(|rows| find(&rows.0, id)).unwrap_or_else(|| id.clone());
        match chosen {
            _ if !self.look.has("show") => None,
            [] => None,
            [one] => Some(name(one)),
            many => Some(self.say(MenuWord::Chosen).replace("{n}", &many.len().to_string())),
        }
    }

    pub fn card(&mut self) -> Option<Part<N>> {
        let name = self.user.take()?;
        let photo = self.user_photo.take().and_then(|src| address(&src));
        let tone = Color::from_text(&name).tone();
        let letters: String = name.split_whitespace().filter_map(|word| word.chars().next()).take(2).collect();
        let image = photo.map(|src| part("img", "absolute inset-0 h-auto max-h-full min-h-full w-full max-w-none object-cover").set("src", src).set("alt", "").set("decoding", "async"));
        let face = part("span", cx(&["relative inline-grid size-9 shrink-0 place-items-center overflow-hidden rounded-full text-xs font-semibold", tone.fill_soft, tone.ink])).set("aria-hidden", "true").say(letters.to_uppercase()).all(image);
        let words = part("span", "min-w-0 flex-1")
            .add(part("span", "block truncate font-semibold text-stone-900 dark:text-white").say(name))
            .all(self.user_text.take().map(|text| part("span", "block truncate text-[0.86em] text-stone-500 dark:text-stone-400").say(text)));
        Some(part("div", cx(&["ot-me-m flex items-center gap-3", HEAD])).add(face).add(words))
    }
}

pub fn edge<N>(up: bool) -> Part<N> {
    let icon = if up { crate::icons::chevron_up() } else { crate::icons::chevron_down() };
    part("span", "ot-me-x").set("aria-hidden", "true").add(part("i", "").add(Kid::from(Visual::from(icon))))
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_count {
    ($node:expr) => {{
        fn __count(node: &Node) -> usize {
            match node {
                Node::Element { attrs, children, .. } => usize::from(attrs.iter().any(|__attr| __attr.name == "data-item")) + children.iter().map(__count).sum::<usize>(),
                Node::Fragment(__all) => __all.iter().map(__count).sum(),
                _ => 0,
            }
        }
        __count($node)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_node {
    ($part:expr, $own:expr) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __attrs: ::std::vec::Vec<::otttter::Attr> = part
                .attrs
                .into_iter()
                .map(|(__name, __value)| ::otttter::Attr { name: __name, value: if __name == "disabled" { ::otttter::Value::Bool(true) } else { ::otttter::Value::Text(__value) } })
                .collect();
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part
                .kids
                .into_iter()
                .map(|__kid| match __kid {
                    $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                    $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                    $crate::kit::tick::Kid::Own(__own) => __own,
                    $crate::kit::tick::Kid::Part(__part) => __node(__part, own),
                })
                .collect();
            let __made = Node::element(part.tag, __attrs, __kids);
            match __mine {
                ::core::option::Option::Some(__mine) => $crate::__pk_merge!(__made, __mine),
                ::core::option::Option::None => __made,
            }
        }
        let mut __own: ::std::vec::Vec<::otttter::Attr> = $own;
        __node($part, &mut __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_own {
    ($silent:expr, [$($a:tt)*]) => {{
        let __silent: bool = $silent;
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __own.retain(|__attr| !(__silent && ::core::matches!(__attr.value, ::otttter::Value::Handler(_))));
        __own
    }};
}

#[macro_export]
macro_rules! item {
    (@view $p:ident $a:tt [] [$($o:tt)*]) => { $crate::__weigh_item!([$($o)*] $p $a) };
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __bound = $b;
        let __name = $p.named();
        fn __many<T: $crate::kit::menu::MenuPick>(_: &T) -> bool {
            T::many()
        }
        let __value = __bound.get();
        $p.look.words.extend($crate::kit::menu::MenuPick::keeps(&__value).then_some("stay"));
        if __many(&__value) || $p.look.has("switch") {
            $p.hold($crate::kit::menu::MenuPick::holds(&__value, &__name));
        } else {
            $p.wants($crate::kit::menu::MenuPick::holds(&__value, &__name), false);
        }
        $crate::__weigh_item!([$($o)*] $p [onclick: move |_| __bound.set($crate::kit::menu::MenuPick::pick(&__bound.get(), &__name)), $($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start item MenuItem; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start item MenuItem; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_item {
    ([] $p:ident [$($a:tt)*]) => {{
        let __own = $crate::__me_own!($p.silent(), [$($a)*]);
        $crate::__me_node!($p.light(), __own)
    }};
    ([ask $($o:tt)*] $p:ident $a:tt) => { $crate::__item_rich!($p $a) };
    ([(ask) $($o:tt)*] $p:ident $a:tt) => { $crate::__item_rich!($p $a) };
    ([(live) $($o:tt)*] $p:ident $a:tt) => { $crate::__item_rich!($p $a) };
    ([$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_item!([$($o)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_press {
    ($stage:expr, $key:expr, $acts:expr) => {{
        let (__stage, __key, __acts) = ($stage, $key, $acts);
        move |__e: ::otttter::Event| {
            let (__now, __phase, __round): (::std::string::String, u8, u32) = __stage.get();
            if __now != __key {
                let __round = __round.wrapping_add(1);
                __stage.set((__key.clone(), 1, __round));
                let __wake = __key.clone();
                timer::after(320, move || {
                    if __stage.get() == (__wake.clone(), 1, __round) {
                        __stage.set((__wake, 2, __round));
                    }
                });
                timer::after(4500, move || {
                    if __stage.get().2 == __round {
                        __stage.set((::std::string::String::new(), 0, __round));
                    }
                });
            } else if __phase == 2 {
                __stage.set((__key.clone(), 3, __round));
                __acts(__e);
                timer::after(400, move || {
                    if __stage.get().2 == __round {
                        __stage.set((::std::string::String::new(), 0, __round));
                    }
                });
            }
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_held {
    ($stage:expr, $key:expr) => {{
        let (__stage, __key) = ($stage, $key);
        ::otttter::Attr { name: "keypress", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
            let (__now, __phase, __round): (::std::string::String, u8, u32) = __stage.get();
            if __e.repeat && __now == __key && __phase < 3 {
                let __round = __round.wrapping_add(1);
                __stage.set((__key.clone(), 1, __round));
                let __wake = __key.clone();
                timer::after(320, move || {
                    if __stage.get() == (__wake.clone(), 1, __round) {
                        __stage.set((__wake, 2, __round));
                    }
                });
                timer::after(4500, move || {
                    if __stage.get().2 == __round {
                        __stage.set((::std::string::String::new(), 0, __round));
                    }
                });
            }
        })) }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_asking {
    ($stage:expr, $key:expr, $asks:expr) => {
        match $stage.get() {
            (__now, __phase, _) if $asks && __now == $key => if __phase == 1 { $crate::kit::menu::Asking::Early } else { $crate::kit::menu::Asking::Ready },
            _ if $asks => $crate::kit::menu::Asking::Waiting,
            _ => $crate::kit::menu::Asking::Never,
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __item_rich {
    ($p:ident [$($a:tt)*]) => {{
        let __stage: State<(::std::string::String, u8, u32)> = state((::std::string::String::new(), 0, 0));
        let __apple: State<::core::option::Option<bool>> = state(::core::option::Option::None);
        let __latest: ::otttter::Keep<::std::vec::Vec<::otttter::EventHandler>> = keep(::std::vec::Vec::new());
        let __asks = $p.asks();
        let mut __own = $crate::__me_own!($p.silent(), [$($a)*]);
        let __clicks: ::std::vec::Vec<::otttter::EventHandler> = __own.iter().filter(|__attr| __attr.name == "click").filter_map(|__attr| match &__attr.value {
            ::otttter::Value::Handler(__run) => ::core::option::Option::Some(__run.clone()),
            _ => ::core::option::Option::None,
        }).collect();
        __latest.set(__clicks.clone());
        let __chord = $p.chord();
        effect(__chord.is_some(), move || __apple.set($crate::kit::menu::apple(&device::platform())));
        effect_with_cleanup(__chord.clone(), move || {
            let __watch = __chord.map(|__chord| window::watch_keys(move |__key| {
                let __stroke = $crate::kit::menu::Stroke { key: __key.key, code: __key.code, ctrl: __key.ctrl, alt: __key.alt, shift: __key.shift, meta: __key.meta };
                if !__key.repeat && __chord.hit(&__stroke) {
                    for __run in __latest.get() {
                        __run.call(::core::default::Default::default());
                    }
                }
            }));
            move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
        });
        if __asks {
            __own.retain(|__attr| __attr.name != "click");
            let __run = move |__e: ::otttter::Event| for __one in &__clicks { __one.call(__e.clone()); };
            __own.push(::otttter::Attr { name: "click", value: ::otttter::Value::Handler(::otttter::EventHandler::new($crate::__me_press!(__stage, ::std::string::String::from("row"), __run))) });
            __own.push($crate::__me_held!(__stage, ::std::string::String::from("row")));
            __own.push(::otttter::Attr { name: "blur", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| {
                let (__key, __phase, __round) = __stage.get();
                if !__key.is_empty() && __phase < 3 {
                    __stage.set((::std::string::String::new(), 0, __round));
                }
            })) });
        }
        let __asking = $crate::__me_asking!(__stage, "row", __asks);
        $crate::__me_node!($p.row(__asking, __apple.get(), ::core::option::Option::None), __own)
    }};
}

#[macro_export]
macro_rules! sep {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), role: "separator", $($a)*]
    };
    ($($t:tt)*) => { $crate::__go!(@start sep MenuSep; $($t)*) };
}

#[macro_export]
macro_rules! menulabel {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {
        div![class: $p.class(), role: "presentation", $($a)* ::std::mem::take(&mut $p.kids)]
    };
    ($($t:tt)*) => { $crate::__go!(@start menulabel MenuLabel; $($t)*) };
}

#[macro_export]
macro_rules! menugroup {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let (__quick, __label) = ($p.quick(), $p.label.take());
        div![
            class: $p.class(), role: "group", aria-label: __label.clone(), data-group: if __quick { "quick" } else { "" }, $($a)*
            __label.filter(|_| !__quick).map(|__label| div![class: $crate::kit::menu::title_class(), role: "presentation", __label]),
            ::std::mem::take(&mut $p.kids),
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start menugroup MenuGroup; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start menugroup MenuGroup; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_wire {
    ($node:expr, $route:expr, $base:expr, $target:expr, $close:expr, $begun:expr) => {{
        type __Close = ::core::option::Option<::std::rc::Rc<dyn Fn()>>;
        struct __Wire<'a> {
            route: &'a ::std::rc::Rc<$crate::kit::menu::Route>,
            base: &'a str,
            target: ::core::option::Option<::std::string::String>,
            close: __Close,
            groups: usize,
            turned: bool,
            begun: bool,
        }
        fn __words(nodes: &[Node]) -> ::std::string::String {
            for __one in nodes {
                let __text = match __one {
                    Node::Text(__text) => __text.to_string(),
                    Node::Element { children, .. } => __words(children),
                    Node::Fragment(__all) => __words(__all),
                    _ => ::std::string::String::new(),
                };
                if !__text.trim().is_empty() {
                    return __text;
                }
            }
            ::std::string::String::new()
        }
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::core::option::Option<::std::string::String> {
            attrs.iter().find(|__attr| __attr.name == name).and_then(|__attr| __attr.rendered()).map(|(_, __text)| __text)
        }
        fn __hear(attrs: &mut ::std::vec::Vec<::otttter::Attr>, name: &'static str, run: impl Fn(::otttter::Event) + 'static) {
            attrs.push(::otttter::Attr { name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(run)) });
        }
        fn __turned(node: &Node) -> bool {
            match node {
                Node::Element { attrs, children, .. } => (__said(attrs, "role").as_deref() == ::core::option::Option::Some("menuitemradio") && __said(attrs, "aria-checked").as_deref() == ::core::option::Option::Some("true")) || children.iter().any(__turned),
                Node::Fragment(__all) => __all.iter().any(__turned),
                _ => false,
            }
        }
        fn __shut(attrs: &mut ::std::vec::Vec<::otttter::Attr>, kind: &str, wire: &__Wire) {
            if wire.route.stay && wire.route.parent.is_none() {
                return;
            }
            if let ::core::option::Option::Some(__target) = &wire.target {
                if !attrs.iter().any(|__attr| __attr.name == "popovertarget") {
                    attrs.push(::otttter::Attr { name: "popovertarget", value: ::otttter::Value::Text(__target.clone()) });
                    attrs.push(::otttter::Attr { name: "popovertargetaction", value: ::otttter::Value::Text("hide".into()) });
                }
            } else if let ::core::option::Option::Some(__close) = &wire.close {
                let __close = ::std::rc::Rc::clone(__close);
                let __mine = attrs.iter().position(|__attr| __attr.name == "click");
                match (__mine, kind) {
                    (::core::option::Option::None, _) => __hear(attrs, "click", move |_| __close()),
                    (::core::option::Option::Some(__at), "bound") => {
                        if let ::otttter::Value::Handler(__first) = attrs[__at].value.clone() {
                            attrs[__at].value = ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                                __first.call(__e);
                                __close();
                            }));
                        }
                    }
                    _ => {}
                }
            } else {
                attrs.push(::otttter::Attr { name: "data-close", value: ::otttter::Value::Text(kind.to_string()) });
            }
        }
        fn __wire(node: Node, wire: &mut __Wire, group: (usize, bool)) -> Node {
            let (tag, mut attrs, children) = match node {
                Node::Element { tag, attrs, children } => (tag, attrs, children),
                Node::Fragment(__all) => return Node::Fragment(__all.into_iter().map(|__one| __wire(__one, wire, group)).collect()),
                __other => return __other,
            };
            if let ::core::option::Option::Some(__kind) = __said(&attrs, "data-close") {
                attrs.retain(|__attr| __attr.name != "data-close");
                __shut(&mut attrs, &__kind, wire);
            }
            let ::core::option::Option::Some(__kind) = __said(&attrs, "data-item") else {
                let __group = match __said(&attrs, "data-group") {
                    ::core::option::Option::Some(__name) => {
                        wire.groups += 1;
                        (wire.groups, __name == "quick")
                    }
                    ::core::option::Option::None => group,
                };
                let __nest = __said(&attrs, "class").as_deref() == ::core::option::Option::Some("ot-me-s");
                if __nest {
                    wire.route.deep.set(true);
                }
                let children = children.into_iter().filter(|__one| !(__nest && ::core::matches!(__one, Node::Element { tag: "style", .. }))).map(|__one| __wire(__one, wire, __group)).collect();
                return Node::Element { tag, attrs, children };
            };
            attrs.retain(|__attr| __attr.name != "data-item" && !(__kind == "sub" && __attr.name == "keyup"));
            let __into = __said(&attrs, "data-into");
            attrs.retain(|__attr| __attr.name != "data-into");
            let __off = __said(&attrs, "disabled").is_some() || (__said(&attrs, "aria-disabled").is_some() && __said(&attrs, "tabindex").is_some());
            if !__off {
                let __id = __said(&attrs, "id").filter(|__id| !__id.is_empty()).unwrap_or_else(|| {
                    let __id = ::std::format!("{}-item-{}", wire.base, wire.route.len());
                    attrs.retain(|__attr| __attr.name != "id");
                    attrs.push(::otttter::Attr { name: "id", value: ::otttter::Value::Text(__id.clone()) });
                    __id
                });
                let __on = __said(&attrs, "role").as_deref() == ::core::option::Option::Some("menuitemradio") && __said(&attrs, "aria-checked").as_deref() == ::core::option::Option::Some("true");
                if !wire.begun && (__on || !wire.turned) {
                    wire.begun = true;
                    attrs.push(::otttter::Attr { name: "autofocus", value: ::otttter::Value::Bool(true) });
                }
                let __at = wire.route.add($crate::kit::menu::Spot { id: __id.clone(), word: __words(&children), into: __into.clone(), group: group.0, flat: group.1, on: __on });
                if !attrs.iter().any(|__attr| __attr.name == "keydown") {
                    let (__route, __close, __sub) = (::std::rc::Rc::clone(wire.route), wire.close.clone(), __into.clone());
                    __hear(&mut attrs, "keydown", move |__e: ::otttter::Event| match (__e.key.as_str(), &__close, &__route.parent, &__sub) {
                        ("Escape", ::core::option::Option::Some(__close), _, _) => __close(),
                        ("Escape", _, ::core::option::Option::Some(__parent), _) => page::focus(__parent),
                        ("Enter" | " ", _, _, ::core::option::Option::Some(__sub)) => {
                            let __sub = __sub.clone();
                            timer::after(20, move || page::focus(&__sub));
                        }
                        _ => {
                            if let ::core::option::Option::Some(__to) = __route.key(__at, &__e.key, __e.ctrl || __e.meta || __e.alt, time::now()) {
                                page::focus(&__to);
                            }
                        }
                    });
                }
                if !attrs.iter().any(|__attr| __attr.name == "pointermove") {
                    let __route = ::std::rc::Rc::clone(wire.route);
                    __hear(&mut attrs, "pointermove", move |__e: ::otttter::Event| if __e.pointer_type != "touch" && __route.moved(__e.x, __e.y) {
                        page::focus(&__id);
                    });
                }
            }
            if __kind.is_empty() || __kind == "bound" {
                __shut(&mut attrs, &__kind, wire);
            }
            Node::Element { tag, attrs, children }
        }
        let __route: &::std::rc::Rc<$crate::kit::menu::Route> = $route;
        let __base: &str = $base;
        let __whole = Node::from($node);
        let mut __wires = __Wire { route: __route, base: __base, target: $target, close: $close, groups: 0, turned: __turned(&__whole), begun: $begun || __route.field.is_some() };
        __wire(__whole, &mut __wires, (0, false))
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_sub {
    ($p:ident, $id:expr, $kids:expr, $own:expr) => {{
        let __id: ::std::string::String = $id;
        let __row = ::std::format!("{__id}-row");
        let __name = $p.named();
        let __route = ::std::rc::Rc::new($crate::kit::menu::Route { parent: ::core::option::Option::Some(__row.clone()), mirrored: $p.mirrored(), ..::core::default::Default::default() });
        let __kids = $crate::__me_wire!($kids, &__route, &__id, ::core::option::Option::None, ::core::option::Option::None, true);
        let __back = $crate::__me_node!($p.back(&__id, &__name), ::std::vec::Vec::new());
        let __first = __route.first().unwrap_or_default();
        let __enter = __first.clone();
        let __inward = if $p.mirrored() { "ArrowLeft" } else { "ArrowRight" };
        let mut __own: ::std::vec::Vec<::otttter::Attr> = $own;
        __own.push(::otttter::Attr { name: "data-into", value: ::otttter::Value::Text(__first) });
        __own.push(::otttter::Attr { name: "keyup", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| if [__inward, "Enter", " "].contains(&__e.key.as_str()) {
            page::focus(&__enter);
        })) });
        let __opener = $crate::__me_node!($p.opener(&$crate::kit::menu::Opens { panel: __id.clone(), id: __row.clone() }), __own);
        let __wedge = |__right: bool| {
            let (__travel, __row) = (::std::rc::Rc::new($crate::kit::menu::Travel::default()), __row.clone());
            i![class: "ot-me-w", aria-hidden: "true", onpointermove: move |__e: Event| {
                let (__lost, __turn) = __travel.step(__e.x, __e.y, __right, time::now());
                if __lost {
                    page::blur(&__row);
                } else {
                    let (__travel, __row) = (::std::rc::Rc::clone(&__travel), __row.clone());
                    timer::after(280, move || if __travel.rests(__turn) { page::blur(&__row) });
                }
            }]
        };
        div![
            class: "ot-me-s", role: "none",
            tag!("style", $p.css()),
            __opener,
            div![
                class: $p.fly_class(), id: __id, "popover": "auto", role: "menu", aria-label: __name,
                div![class: "ot-me-l", role: "none", __back, __kids, i![class: "ot-me-h", aria-hidden: "true"]],
                __wedge(true), __wedge(false),
            ],
        ]
    }};
}

#[macro_export]
macro_rules! submenu {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("submenu", &__uid);
        let __kids = ::std::mem::take(&mut $p.kids);
        let __own = $crate::__me_own!(false, [$($a)*]);
        $crate::__me_sub!($p, __id, __kids, __own)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start submenu Submenu; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start submenu Submenu; $($t)*) };
}

#[macro_export]
macro_rules! dropdown {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_menu!([$($o)*] [] [] [] [] $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start dropdown Dropdown; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start dropdown Dropdown; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_menu {
    ([{open $v:expr} $($o:tt)*] $open:tt $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_menu!([$($o)*] [::core::option::Option::Some($v)] $by $find $rows $($n)*) };
    ([by $($o:tt)*] $open:tt $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_menu!([$($o)*] $open [::core::option::Option::Some(state(false))] $find $rows $($n)*) };
    ([(search) $($o:tt)*] $open:tt $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_menu!([$($o)*] $open $by [::core::option::Option::Some(state(::std::string::String::new()))] $rows $($n)*) };
    ([items $($o:tt)*] $open:tt $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_menu!([$($o)*] $open $by $find [rows] $($n)*) };
    ([$x:tt $($o:tt)*] $open:tt $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__weigh_menu!([$($o)*] $open $by $find $rows $($n)*) };
    ([] [] [] $find:tt $rows:tt $($n:tt)*) => { $crate::__menu_make!([::core::option::Option::None] $find $rows $($n)*) };
    ([] [] $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__menu_make!($by $find $rows $($n)*) };
    ([] $open:tt $by:tt $find:tt $rows:tt $($n:tt)*) => { $crate::__menu_make!($open $find $rows $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __menu_rows {
    ([] $p:ident $id:ident $b:tt) => { ::std::vec::Vec::<Node>::new() };
    ([rows] $p:ident $id:ident [$($b:expr)?]) => {{
        type __Stage = State<(::std::string::String, u8, u32)>;
        struct __Deal {
            stage: __Stage,
            tell: ::core::option::Option<$crate::kit::entry::Tell>,
            pick: ::core::option::Option<::std::rc::Rc<dyn Fn(&str)>>,
            chosen: ::std::vec::Vec<::std::string::String>,
            bound: ::core::option::Option<bool>,
        }
        fn __deal(rows: ::std::vec::Vec<$crate::MenuRow>, base: &str, deal: &::std::rc::Rc<__Deal>) -> ::std::vec::Vec<Node> {
            rows.into_iter().enumerate().map(|(__at, __row)| {
                let __base = ::std::format!("{base}-{__at}");
                match __row.kind {
                    $crate::kit::menu::RowKind::Line => $crate::sep!(),
                    $crate::kit::menu::RowKind::Title => $crate::menulabel!(__row.item.label.unwrap_or_default()),
                    $crate::kit::menu::RowKind::Group | $crate::kit::menu::RowKind::Quick => {
                        let mut __group: $crate::kit::MenuGroup<Node> = ::core::default::Default::default();
                        __group.look.words.extend((__row.kind == $crate::kit::menu::RowKind::Quick).then_some("quick"));
                        __group.label = __row.item.label.clone().filter(|__label| !__label.is_empty());
                        __group.kids = __deal(__row.rows, &__base, deal);
                        $crate::menugroup!(@view __group [] [] [])
                    }
                    $crate::kit::menu::RowKind::Row if !__row.rows.is_empty() => {
                        let (mut __sub, __rows) = __row.open::<Node>();
                        let __kids = __deal(__rows, &__base, deal);
                        $crate::__me_sub!(__sub, __base, __kids, ::std::vec::Vec::new())
                    }
                    $crate::kit::menu::RowKind::Row => {
                        let __key = __row.id;
                        let mut __item: $crate::kit::MenuItem<Node> = $crate::kit::menu::dress(__row.item);
                        if let ::core::option::Option::Some(__many) = deal.bound.filter(|_| __item.href.is_none()) {
                            __item.wants(deal.chosen.contains(&__key), __many);
                            __item.look.words.extend(__many.then_some("stay"));
                        }
                        let __asks = __item.asks();
                        let __asking = $crate::__me_asking!(deal.stage, __key, __asks);
                        let mut __own: ::std::vec::Vec<::otttter::Attr> = ::std::vec::Vec::new();
                        if !__item.silent() {
                            let (__mine, __name) = (::std::rc::Rc::clone(deal), __key.clone());
                            let __run = move |_: ::otttter::Event| {
                                if let ::core::option::Option::Some(__pick) = &__mine.pick {
                                    __pick(&__name);
                                }
                                if let ::core::option::Option::Some(__tell) = &__mine.tell {
                                    __tell(__name.clone());
                                }
                            };
                            let __press = if __asks { ::otttter::EventHandler::new($crate::__me_press!(deal.stage, __key.clone(), __run)) } else { ::otttter::EventHandler::new(__run) };
                            __own.push(::otttter::Attr { name: "click", value: ::otttter::Value::Handler(__press) });
                        }
                        if __asks {
                            let __stage = deal.stage;
                            __own.push($crate::__me_held!(__stage, __key.clone()));
                            __own.push(::otttter::Attr { name: "blur", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| {
                                let (__now, __phase, __round) = __stage.get();
                                if __now == __key && __phase < 3 {
                                    __stage.set((::std::string::String::new(), 0, __round));
                                }
                            })) });
                        }
                        $crate::__me_node!(__item.row(__asking, ::core::option::Option::None, ::core::option::Option::None), __own)
                    }
                }
            }).collect()
        }
        let __stage: __Stage = state((::std::string::String::new(), 0, 0));
        let (mut __chosen, mut __pick, mut __bound): (::std::vec::Vec<::std::string::String>, ::core::option::Option<::std::rc::Rc<dyn Fn(&str)>>, ::core::option::Option<bool>) = ::core::default::Default::default();
        $(
            fn __many<T: $crate::kit::menu::MenuPick>(_: &T) -> bool {
                T::many()
            }
            let __value = $b;
            __chosen = $crate::kit::menu::MenuPick::all(&__value.get());
            __bound = ::core::option::Option::Some(__many(&__value.get()));
            __pick = ::core::option::Option::Some(::std::rc::Rc::new(move |__name: &str| __value.set($crate::kit::menu::MenuPick::pick(&__value.get(), __name))));
        )?
        if let ::core::option::Option::Some(__text) = $p.summary(&__chosen) {
            $p.label = ::core::option::Option::Some(__text);
        }
        let __rows = $p.items.take().unwrap_or_default().0;
        __deal(__rows, &::std::format!("{}-row", $id), &::std::rc::Rc::new(__Deal { stage: __stage, tell: $p.onpick.take(), pick: __pick, chosen: __chosen, bound: __bound }))
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __me_sift {
    ($node:expr, $asked:expr) => {{
        fn __text(node: &Node, out: &mut ::std::string::String) {
            match node {
                Node::Text(__text) => {
                    out.push_str(__text);
                    out.push(' ');
                }
                Node::Element { tag, children, .. } if *tag != "style" => children.iter().for_each(|__one| __text(__one, out)),
                Node::Fragment(__all) => __all.iter().for_each(|__one| __text(__one, out)),
                _ => {}
            }
        }
        fn __sift(node: Node, asked: &str, found: &mut usize) -> Node {
            let (tag, mut attrs, children) = match node {
                Node::Element { tag, attrs, children } => (tag, attrs, children),
                Node::Fragment(__all) => return Node::Fragment(__all.into_iter().map(|__one| __sift(__one, asked, found)).collect()),
                __other => return __other,
            };
            let __has = |__name: &str, __value: &str| attrs.iter().any(|__attr| __attr.name == __name && __attr.rendered().is_some_and(|(_, __text)| __value.is_empty() || __text == __value));
            let __row = __has("data-item", "") || __has("class", "ot-me-s");
            let __quiet = __has("role", "separator") || __has("role", "presentation");
            let __group = __has("data-group", "");
            let mut __hide = __quiet;
            let mut children = children;
            if __row {
                let mut __all = ::std::string::String::new();
                children.iter().for_each(|__one| __text(__one, &mut __all));
                __hide = !$crate::kit::menu::plan::fits(&__all, asked);
                *found += usize::from(!__hide);
            } else if !__quiet {
                let __before = *found;
                children = children.into_iter().map(|__one| __sift(__one, asked, found)).collect();
                __hide = __group && *found == __before;
            }
            if __hide {
                return Node::from(::std::vec::Vec::<Node>::new());
            }
            attrs.retain(|__attr| !(__attr.name == "autofocus"));
            Node::Element { tag, attrs, children }
        }
        let mut __found = 0usize;
        let __node = __sift(Node::from($node), $asked, &mut __found);
        (__node, __found)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __menu_make {
    ([$open:expr] [$($find:expr)?] $rows:tt $p:ident [$($a:tt)*] $b:tt) => {{
        let __uid = uid();
        let __id: ::std::string::String = $p.look.id_with("menu", &__uid);
        let __open: ::core::option::Option<State<bool>> = $open;
        let __typed: ::core::option::Option<State<::std::string::String>> = $crate::__either!([$($find)?] ::core::option::Option::None);
        let __shown = __open.is_some_and(|__open| __open.get());
        let __asked = __typed.map(|__typed| __typed.get()).unwrap_or_default();
        let __name = $p.label.clone();
        let mut __kids: ::std::vec::Vec<Node> = $crate::__menu_rows!($rows $p __id $b);
        __kids.append(&mut $p.kids);
        let __cols = $p.columns();
        let __field = __typed.map(|_| ::std::format!("{__id}-find"));
        let __route = ::std::rc::Rc::new($crate::kit::menu::Route { field: __field.clone(), cols: __cols.is_some(), stay: $p.stays(), mirrored: $p.mirrored(), ..::core::default::Default::default() });
        let __flat = $p.flat();
        let __open = __open.filter(|_| !__flat);
        let (__kids, __found) = if __asked.trim().is_empty() { (Node::from(__kids), 1) } else { $crate::__me_sift!(__kids, &__asked) };
        let __split = $p.main.is_some();
        let __by = $p.by.take();
        let __trigger: Node = match ($p.trigger.take(), __split) {
            (::core::option::Option::Some(__own), _) => __own,
            (_, true) => button![class: $p.split_classes(), "type": "button", aria-label: $p.say($crate::kit::menu::words::MenuWord::Up), span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::chevron_down().to_string())]],
            _ => {
                let __icon = $crate::__icon!($p.icon.take(), "inline-flex");
                button![
                    class: $p.trigger_classes(), "type": "button", __icon,
                    span![class: "truncate", $p.label.take().unwrap_or_else(|| $p.say($crate::kit::menu::words::MenuWord::Options).into())],
                    span![class: "inline-flex opacity-60 transition", aria-hidden: "true", markup($crate::icons::chevron_down().to_string())],
                ]
            }
        };
        let __class = if ::core::matches!(__trigger, Node::Text(_)) { $p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
        let __way = ::std::rc::Rc::clone(&__route);
        let __arrows = move |__e: Event| {
            let __to = match __e.key.as_str() {
                "ArrowDown" => __way.first(),
                "ArrowUp" => __way.last(),
                _ => ::core::option::Option::None,
            };
            if let ::core::option::Option::Some(__to) = __to {
                if let ::core::option::Option::Some(__open) = __open {
                    __open.set(true);
                }
                timer::after(30, move || page::focus(&__to));
            }
        };
        let __trigger = match (__open, __by) {
            (::core::option::Option::Some(__open), ::core::option::Option::Some(__by)) => {
                let __hold = __by == "hold";
                let __down: ::otttter::Keep<u32> = keep(0);
                $crate::__aim!(__trigger, __class, [
                    aria-haspopup: "menu", aria-expanded: __shown.to_string(), aria-controls: __id.clone(), onkeydown: __arrows,
                    onpointerdown: move |__e: Event| if __hold && __e.button == 0 {
                        let __mine = __down.get().wrapping_add(1);
                        __down.set(__mine);
                        timer::after(420, move || if __down.get() == __mine { __open.set(true) });
                    },
                    onpointerup: move |_| __down.set(__down.get().wrapping_add(1)),
                    onpointerleave: move |_| __down.set(__down.get().wrapping_add(1)),
                    oncontextmenu: move |_| __open.set(true),
                ])
            }
            (::core::option::Option::Some(__open), _) => $crate::__aim!(__trigger, __class, [aria-haspopup: "menu", aria-expanded: __shown.to_string(), aria-controls: __id.clone(), onkeydown: __arrows, onclick: move |_| __open.set(!__open.get()),]),
            _ => $crate::__aim!(__trigger, __class, ["popovertarget": __id.clone(), aria-haspopup: "menu", onkeydown: __arrows,]),
        };
        let __trigger = ::core::option::Option::Some($crate::__fill!(__trigger, [id: ::std::format!("{__id}-trigger"),]));
        let __by_id = $crate::__id_in!(&__trigger);
        let __back = __by_id.clone().unwrap_or_default();
        let __close: ::core::option::Option<::std::rc::Rc<dyn Fn()>> = match __open {
            ::core::option::Option::Some(__open) => ::core::option::Option::Some(::std::rc::Rc::new(move || {
                __open.set(false);
                page::focus(&__back);
            })),
            ::core::option::Option::None => ::core::option::Option::None,
        };
        let __target = (__close.is_none()).then(|| __id.clone());
        let __card = $p.card().map(|__card| $crate::__me_node!(__card, ::std::vec::Vec::new()));
        let __head = $p.header.take().map(|__own| div![class: $p.header_classes(), __own]);
        let __foot = $p.footer.take().map(|__own| div![class: $p.footer_classes(), __own]);
        let (__find_box, __find_class) = $p.find_classes();
        let __says = $p.placeholder.take().unwrap_or_else(|| $p.say($crate::kit::menu::words::MenuWord::Search).into());
        let __find = __typed.map(|__typed| {
            let (__way, __close) = (::std::rc::Rc::clone(&__route), __close.clone());
            div![
                class: __find_box, span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::search().to_string())],
                input![
                    class: __find_class, id: __field.clone(), "type": "search", placeholder: __says.clone(), aria-label: __says, "autocomplete": "off", "spellcheck": "false", "enterkeyhint": "go", autofocus: !__flat, bind: __typed,
                    onkeydown: move |__e: Event| match (__e.key.as_str(), &__close) {
                        ("ArrowDown" | "Enter", _) => page::focus(&__way.first().unwrap_or_default()),
                        ("ArrowUp", _) => page::focus(&__way.last().unwrap_or_default()),
                        ("Escape", ::core::option::Option::Some(__close)) => __close(),
                        _ => {}
                    },
                ],
            ]
        });
        let __none = (__found == 0).then(|| p![class: "ot-me-m px-3 py-6 text-center text-stone-500 dark:text-stone-400", role: "status", $p.empty.take().unwrap_or_else(|| $p.say($crate::kit::menu::words::MenuWord::Nothing).into())]);
        let __long = $crate::__me_count!(&__kids) > $crate::kit::menu::MANY;
        let __labelled = __by_id.filter(|_| __name.is_none());
        let __list = div![
            class: "ot-me-l", id: ::std::format!("{__id}-list"), role: "menu", "tabindex": "-1", aria-label: __name, aria-labelledby: __labelled, data-cols: __cols,
            __long.then(|| $crate::__me_node!($crate::kit::menu::edge(true), ::std::vec::Vec::new())),
            __kids,
            i![class: "ot-me-h", aria-hidden: "true"],
            __long.then(|| $crate::__me_node!($crate::kit::menu::edge(false), ::std::vec::Vec::new())),
        ];
        let __inner = ::std::vec![Node::from(__card), Node::from(__head), Node::from(__find), __list, Node::from(__none), Node::from(__foot)];
        let __inner = $crate::__me_wire!(__inner, &__route, &__id, __target, __close, __flat);
        let __panel = div![
            id: __id.clone(), data-side: $p.side(), data-fit: $p.look.has("fit").then_some(""), data-sheet: ($p.look.has("sheet") && !__flat).then_some(""),
            class: if __open.is_some() { $p.hang_classes() } else { $p.float_classes() },
        ];
        let __panel = match (__open, __typed) {
            _ if __flat => $crate::__pk_merge!(__panel, $crate::__me_own!(false, [data-open: "true", data-flat: "", $($a)*])),
            (::core::option::Option::Some(_), _) => {
                let __to = __field.or_else(|| __route.start()).unwrap_or_default();
                effect(__shown, move || if __shown { timer::after(20, move || page::focus(&__to)); });
                $crate::__pk_merge!(__panel, $crate::__me_own!(false, [data-open: __shown.to_string(), $($a)*]))
            }
            (_, ::core::option::Option::Some(__typed)) => $crate::__pk_merge!(__panel, $crate::__me_own!(false, ["popover": "auto", ontoggle: move |_| if !__typed.get().is_empty() { __typed.set(::std::string::String::new()) }, $($a)*])),
            _ => $crate::__pk_merge!(__panel, $crate::__me_own!(false, ["popover": "auto", $($a)*])),
        };
        let __trigger = __trigger.filter(|_| !__flat);
        let __panel = match __panel {
            Node::Element { tag, attrs, .. } => Node::Element { tag, attrs, children: ::std::vec![Node::from(__inner)] },
            __other => __other,
        };
        span![
            class: $p.wrap_classes(),
            $p.main.take(),
            __trigger,
            __shown.then(|| span![class: "fixed inset-0 z-[79]", aria-hidden: "true", onclick: move |_| if let ::core::option::Option::Some(__open) = __open { __open.set(false) }]),
            tag!("style", $p.css(__route.deep.get())),
            __panel,
        ]
    }};
}

pub fn apple(platform: &str) -> Option<bool> {
    let name = platform.trim().to_lowercase();
    (!name.is_empty()).then(|| ["mac", "iphone", "ipad", "ipod", "ios"].iter().any(|start| name.starts_with(start)))
}
