use super::folk::People;
use super::{part, Kid, Part, Slots};
use crate::kit::entry::Tell;
use crate::kit::sect::Run;
use crate::kit::Avatar;
use crate::{Look, Num, Nums, Strs, Visual};
use std::rc::Rc;

mod bits;
mod cover;
pub mod crew;
pub mod live;
mod view;

pub use crew::{member, Crew, Member, Users};
pub use live::{bell, Deed, Kit, Mood};
pub use view::light;

pub type Renamed = Rc<dyn Fn(String, String)>;

pub fn saver(tell: impl Fn(String, String) + 'static) -> Renamed {
    Rc::new(tell)
}

pub trait Held: Sized {
    fn say(&self) -> String;
    fn hear(text: &str) -> Self;
}

impl Held for bool {
    fn say(&self) -> String {
        if *self { "yes".into() } else { String::new() }
    }

    fn hear(text: &str) -> bool {
        !text.is_empty()
    }
}

impl Held for String {
    fn say(&self) -> String {
        self.clone()
    }

    fn hear(text: &str) -> String {
        text.into()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pairs(pub Vec<(String, String)>);

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for Pairs {
    fn from(all: [(A, B); N]) -> Pairs {
        Pairs(all.iter().map(|(key, text)| (key.to_string(), text.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for Pairs {
    fn from(all: Vec<(A, B)>) -> Pairs {
        Pairs(all.iter().map(|(key, text)| (key.to_string(), text.to_string())).collect())
    }
}

impl<const N: usize> From<[&str; N]> for Pairs {
    fn from(all: [&str; N]) -> Pairs {
        Pairs(all.iter().map(|key| (key.to_string(), String::new())).collect())
    }
}

impl<const N: usize> From<[String; N]> for Pairs {
    fn from(all: [String; N]) -> Pairs {
        Pairs(all.into_iter().map(|key| (key, String::new())).collect())
    }
}

impl From<Vec<String>> for Pairs {
    fn from(all: Vec<String>) -> Pairs {
        Pairs(all.into_iter().map(|key| (key, String::new())).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Levels(pub Vec<(String, f64)>);

impl<A: ToString, B: Into<Num>, const N: usize> From<[(A, B); N]> for Levels {
    fn from(all: [(A, B); N]) -> Levels {
        Levels(all.into_iter().map(|(key, share)| (key.to_string(), share.into().get().clamp(0.0, 1.0))).collect())
    }
}

impl<A: ToString, B: Into<Num>> From<Vec<(A, B)>> for Levels {
    fn from(all: Vec<(A, B)>) -> Levels {
        Levels(all.into_iter().map(|(key, share)| (key.to_string(), share.into().get().clamp(0.0, 1.0))).collect())
    }
}

props! {
    User [
        "row", "compact", "reverse", "stacked", "profile", "banner", "portrait", "business", "id", "member", "team", "author", "quote", "contact", "mini", "org", "lead",
        "center", "inset", "flip", "drift", "playing", "code", "open", "you", "new", "deactivated", "selected", "hover", "mention",
        "follow", "connect", "invite", "select", "pick", "copy", "edit", "remove", "mute", "block", "wave",
        "haptic", "sound", "paper",
    ] {
        layout: String,
        handle: String,
        role: String,
        company: String,
        pronouns: String,
        location: String,
        country: String,
        local_time: String,
        timezone: String,
        joined: String,
        since: String,
        last_seen: String,
        languages: Strs,
        tags: Strs,
        badges: Strs,
        skills: Levels,
        facts: Pairs,
        stats: Pairs,
        links: Pairs,
        mutual: People,
        mutual_total: Num,
        fit: Num,
        rating: Num,
        reviews: Num,
        price: String,
        open: String,
        availability: Nums,
        activity: Nums,
        now: String,
        now_icon: Visual,
        email: String,
        phone: String,
        address: String,
        website: String,
        cover: String,
        cover_art: String,
        cover_position: String,
        date: String,
        read: String,
        quote: String,
        logo: Visual,
        number: String,
        plan: String,
        expires: String,
        reports: Num,
        score: String,
        moved: Num,
        share: Num,
        heading: Num,
        message: String,
        followers: Num,
        value: String,
        accounts: People,
        role_menu: Pairs,
        wave: String,
        label: String,
        shown: String,
        actions: N,
        kebab: N,
        on: N,
        onaccept: Run,
        ondecline: Run,
        onremove: Run,
        onwave: Run,
        onsave: Renamed,
        onrole: Tell,
        onmute: Tell,
        onblock: Tell,
        name_class: String,
        text_class: String,
        body_class: String,
        cover_class: String,
    } over Avatar
}

const LAYOUTS: [&str; 17] =
    ["row", "compact", "reverse", "stacked", "profile", "banner", "portrait", "business", "id", "member", "team", "author", "quote", "contact", "mini", "org", "lead"];
const FACE_WORDS: [&str; 35] = [
    "ring", "bordered", "squircle", "hex", "octagon", "diamond", "flower", "clover", "shield", "heart", "blob", "arch", "leaf", "story", "seen", "live", "speaking", "muted",
    "typing", "beam", "offline", "anonymous", "locked", "invited", "bot", "zoom", "tilt", "shine", "lift", "contain", "logo", "eager", "plain_dot", "xxl", "tip",
];
const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];

macro_rules! faced {
    ($from:expr => $($field:ident)*) => {
        Avatar { look: $from.look.clone(), kids: Vec::new(), menu: None, $($field: $from.$field.clone(),)* }
    };
}

pub(super) fn faced<M, N>(from: &Avatar<M>) -> Avatar<N> {
    faced!(from => name src icon status href face_class status_class alt srcset sizes dark hover position art emoji initials shape px segments seen progress level rank frame
        status_at status_text badge badge_at badge_src badge_class flag count max count_at count_class text bio time tip caption_class card_class story live speaking muted
        typing verified loading disabled offline locked edit change field max_size)
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        User { look: $from.look, kids: Vec::new(), base: faced(&$from.base), actions: None, kebab: None, on: None, $($field: $from.$field,)* }
    };
}

pub struct Extra<N> {
    pub kids: Vec<Kid<N>>,
    pub actions: Vec<Kid<N>>,
    pub on: Option<N>,
}

impl<N> Default for Extra<N> {
    fn default() -> Self {
        Extra { kids: Vec::new(), actions: Vec::new(), on: None }
    }
}

impl<N> User<N> {
    pub(super) fn split(mut self) -> (User<()>, Slots<N>) {
        let kids = std::mem::take(&mut self.kids);
        let panels = [self.actions.take(), self.kebab.take()].into_iter().flatten().collect();
        let reveal = self.on.take();
        let bare = bare!(self: layout handle role company pronouns location country local_time timezone joined since last_seen languages tags badges skills facts stats links
            mutual mutual_total fit rating reviews price open availability activity now now_icon email phone address website cover cover_art cover_position date read quote
            logo number plan expires reports score moved share heading message followers value accounts role_menu wave label shown onaccept ondecline onremove onwave
            onsave onrole onmute onblock name_class text_class body_class cover_class);
        (bare, Slots { kids, reveal, panels })
    }

    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub(super) fn layout(&self) -> &'static str {
        let named = self.layout.as_deref().and_then(|name| LAYOUTS.into_iter().find(|known| *known == name.trim()));
        let word = || LAYOUTS.into_iter().find(|name| self.has(name));
        named.or_else(word).unwrap_or_else(|| {
            if self.quote.is_some() {
                "quote"
            } else if self.rank.is_some() {
                "lead"
            } else if self.floats() {
                "profile"
            } else {
                "row"
            }
        })
    }

    pub(super) fn floats(&self) -> bool {
        self.has("hover") || self.has("mention")
    }

    pub(super) fn who(&self) -> String {
        let name = self.name.clone().or_else(|| self.handle.clone()).unwrap_or_default();
        if name.trim().is_empty() {
            return if self.has("anonymous") { "Anonymous".into() } else { "Someone".into() };
        }
        name
    }

    pub(super) fn wait(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub(super) fn off(&self) -> bool {
        self.disabled.unwrap_or_else(|| self.has("disabled"))
    }

    pub(super) fn at(&self) -> Option<String> {
        let handle = self.handle.as_deref().map(str::trim).filter(|handle| !handle.is_empty())?;
        Some(if handle.starts_with('@') || handle.contains('/') { handle.into() } else { format!("@{handle}") })
    }

    pub fn trigger(&mut self, text: Option<String>, own: Option<N>) {
        self.shown = text;
        self.on = own;
    }

    pub fn menu_name(&self) -> String {
        format!("More about {}", self.who())
    }
}

pub(super) fn look_of(look: &Look, words: &[&'static str]) -> Look {
    Look { size: look.size, radius: look.radius, color: look.color, variant: look.variant, words: look.words.iter().copied().filter(|word| words.contains(word)).collect(), ..Look::default() }
}

pub(super) fn span<N>(class: &str, text: impl Into<String>) -> Part<N> {
    part("span", class).say(text)
}

pub const DOTS: &str = "inline-flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-full text-current opacity-70 transition hover:bg-current/10 hover:opacity-100 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-current [&_svg]:size-4.5";

#[macro_export]
macro_rules! user {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_user!([$($o)*] [$($b)*] $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start user User; name: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start user User; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_user {
    ([] [] $p:ident $a:tt) => { $crate::__user_light!($p $a) };
    ([] [$b:expr] $p:ident $a:tt) => { $crate::__user_rich!([$b] $p $a) };
    ([menu $($o:tt)*] $b:tt $p:ident $a:tt) => {{
        let __items = $p.menu.take().unwrap_or_default();
        let __name = $p.menu_name();
        let __dots = button![class: $crate::kit::user::DOTS, "type": "button", aria-label: __name.clone(), markup($crate::icons::ellipsis().to_string())];
        $p.kebab = ::core::option::Option::Some($crate::dropdown!(trigger: __dots, label: __name, end, { __items }));
        $crate::__weigh_user!([$($o)*] $b $p $a)
    }};
    ([on $($o:tt)*] $b:tt $p:ident $a:tt) => {{
        match $p.on.take() {
            ::core::option::Option::Some(Node::Text(__text)) => $p.trigger(::core::option::Option::Some(__text.to_string()), ::core::option::Option::None),
            __own => $p.trigger(::core::option::Option::None, __own),
        }
        $crate::__weigh_user!([$($o)*] $b $p $a)
    }};
    ([(follow) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(connect) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(invite) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(select) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(pick) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(copy) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(edit) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(remove) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(mute) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(block) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([(wave) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([wave $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([accounts $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([role_menu $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
    ([$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!([$($o)*] $b $p $a) };
    (@live [] $b:tt $p:ident $a:tt) => { $crate::__user_rich!($b $p $a) };
    (@live [menu $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!([menu $($o)* (follow)] $b $p $a) };
    (@live [on $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!([on $($o)* (follow)] $b $p $a) };
    (@live [$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_user!(@live [$($o)*] $b $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __user_light {
    ($p:ident [$($a:tt)*]) => {{
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__avatar_node!($crate::kit::user::light($p), &__own, |__none: ()| ::otttter::EventHandler::new(|_: ::otttter::Event| ()), &())
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __user_rich {
    ([] $p:ident $a:tt) => {{
        let __own: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        $crate::__user_rich!([__own] $p $a)
    }};
    ([$b:expr] $p:ident [$($a:tt)*]) => {{
        let __bound = $b;
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::user::Kit, $crate::kit::User<Node>, $p,
            move || $crate::kit::user::Held::say(&__bound.get()),
            move |__new: ::std::string::String| __bound.set($crate::kit::user::Held::hear(&__new)), __attrs, __user_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __user_ask {
    ($run:ident $ask:expr) => {
        if let ::core::option::Option::Some($crate::kit::tick::Ask::Copy(__text)) = $ask {
            clipboard::write(&__text);
        }
    };
}
