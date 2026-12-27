use super::sect::Run;
use super::{Kid, Part, Slots};
use crate::kit::app::thumb_ratio;
use crate::kit::many::Listed;
use crate::kit::many_css::{hex, hue};
use crate::kit::cx;
use crate::{Color, Look, Num, Radius, Strs};
use std::rc::Rc;

pub mod item;
pub mod live;
pub mod math;
pub mod place;
pub(crate) mod view;
pub(crate) mod viewer;

pub use item::{pictured, GalleryPin, GalleryShots, Pictured};
pub use live::{Album, Deed, Kit, Mood};

pub type GalleryLike = Rc<dyn Fn(String, bool)>;
pub type GalleryBell = Rc<dyn Fn(String)>;
pub type GalleryOpen = Rc<dyn Fn(usize)>;
pub type GalleryAsk = Rc<dyn Fn(String, Vec<String>)>;

pub fn likes(tell: impl Fn(String, bool) + 'static) -> GalleryLike {
    Rc::new(tell)
}

pub fn bells(tell: impl Fn(String) + 'static) -> GalleryBell {
    Rc::new(tell)
}

pub fn opens(tell: impl Fn(usize) + 'static) -> GalleryOpen {
    Rc::new(tell)
}

pub fn asks(tell: impl Fn(String, Vec<String>) + 'static) -> GalleryAsk {
    Rc::new(tell)
}

#[derive(Clone)]
pub struct GalleryHands {
    pub full: Rc<dyn Fn(String, bool)>,
    pub share: Rc<dyn Fn(String, String)>,
}

pub struct GalleryTie {
    pub read: Box<dyn Fn(&mut Album)>,
    pub write: Box<dyn Fn(&Album)>,
}

pub fn tie(read: impl Fn(&mut Album) + 'static, write: impl Fn(&Album) + 'static) -> GalleryTie {
    GalleryTie { read: Box::new(read), write: Box::new(write) }
}

props! {
    Gallery [
        "wide", "square", "tall", "masonry", "grid", "justified", "bento", "mosaic", "carousel", "coverflow", "stack", "strip", "marquee", "accordion", "honeycomb",
        "polaroid", "spiral", "orbit", "story", "timeline", "map", "compare", "collage", "parallax", "inline",
        "still", "ends", "loop", "autoplay", "loading", "stagger", "arrive",
        "filter", "search", "sort", "select", "like", "reorder", "delete", "cover", "share", "download", "original", "rotate", "endless", "haptic", "sound",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        images: GalleryShots,
        captions: Strs,
        alts: Strs,
        cols: Num,
        page_size: Num,
        empty: String,
        thumb_class: String,
        image_class: String,
        title: String,
        text: String,
        level: Num,
        label: String,
        layout: String,
        caption: String,
        hover: String,
        frame: String,
        shapes: Strs,
        ratio: String,
        min: Num,
        gap: Num,
        row: Num,
        width: Num,
        rows: Num,
        show: Num,
        more: Num,
        seconds: Num,
        thumbs: String,
        tools: Strs,
        map: String,
        group: String,
        tags: Strs,
        acts: Strs,
        lang: String,
        loading: bool,
        error: String,
        remember: String,
        actions: N,
        add: N,
        foot: GallerySlots<N>,
        hands: GalleryHands,
        screen: (f64, f64),
        window: (usize, usize),
        onretry: Run,
        onmore: Run,
        onlike: GalleryLike,
        ondelete: Listed,
        onorder: Listed,
        onselect: Listed,
        onopen: GalleryOpen,
        oncover: GalleryBell,
        onact: GalleryAsk,
    }
}

pub struct GallerySlots<N>(pub Vec<N>);

pub(super) const LAYOUTS: [&str; 21] = [
    "masonry", "justified", "bento", "mosaic", "carousel", "coverflow", "stack", "strip", "marquee", "accordion", "honeycomb", "polaroid", "spiral", "orbit", "story", "timeline", "map", "compare", "collage",
    "parallax", "inline",
];
pub(super) const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const FRAMES: [&str; 5] = ["mat", "black", "wood", "gold", "tape"];
const HOVERS: [&str; 10] = ["zoom", "tilt", "shine", "color", "dim", "lift", "frame", "reveal", "glow", "burns"];
const SHAPES: [&str; 10] = ["circle", "arch", "leaf", "pill", "blob", "hexagon", "diamond", "star", "squircle", "none"];
const MIXED: [&str; 6] = ["blob", "circle", "arch", "squircle", "hexagon", "leaf"];
const OLD: [&str; 6] = ["wide", "square", "tall", "masonry", "loop", "ends"];
const THUMB: &str = "group/thumb relative block w-full cursor-zoom-in overflow-hidden bg-stone-900/5 p-0 outline-none ring-1 ring-stone-900/10 transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 dark:bg-white/5 dark:ring-white/10";
const THUMB_IMG: &str = "ot-gl-img dark:[--gl-miss:#292524] transition duration-300 group-hover/thumb:scale-105";
const VARS: &str = "[--gl-p:#fff] [--gl-up:#fff] dark:[--gl-up:#44403c] dark:[--gl-miss:#292524] [--gl-ink:#1c1917] [--gl-dim:#57534e] [--gl-line:rgb(28_25_23/0.1)] [--gl-edge:#a8a29e] [--gl-wash:rgb(28_25_23/0.06)] [--gl-bad:#b91c1c] dark:[--gl-p:#1c1917] dark:[--gl-ink:#fafaf9] dark:[--gl-dim:#a8a29e] dark:[--gl-line:rgb(255_255_255/0.13)] dark:[--gl-edge:#78716c] dark:[--gl-wash:rgb(255_255_255/0.08)] dark:[--gl-bad:#fca5a5]";

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Gallery { look: $from.look, kids: Vec::new(), actions: None, add: None, foot: None, $($field: $from.$field,)* }
    };
}

pub(super) struct Extra<N> {
    pub kids: Vec<N>,
    pub actions: Option<N>,
    pub add: Option<N>,
    pub foot: Vec<N>,
}

pub(super) struct Packed {
    actions: bool,
    add: bool,
}

impl Packed {
    pub fn pack<N>(extra: Extra<N>) -> (Packed, Slots<N>) {
        let packed = Packed { actions: extra.actions.is_some(), add: extra.add.is_some() };
        (packed, Slots { kids: extra.kids, reveal: None, panels: extra.actions.into_iter().chain(extra.add).chain(extra.foot).collect() })
    }

    pub fn open<N>(&self, slots: Slots<N>) -> Extra<N> {
        let mut panels = slots.panels.into_iter();
        let actions = if self.actions { panels.next() } else { None };
        let add = if self.add { panels.next() } else { None };
        Extra { kids: slots.kids, actions, add, foot: panels.collect() }
    }
}

fn above(number: Option<Num>, least: f64) -> Option<f64> {
    number.map(Num::get).filter(|number| number.is_finite() && *number >= least)
}

impl<N> Gallery<N> {
    pub fn count(&self) -> usize {
        self.images.as_ref().map_or(0, |images| images.0.len())
    }

    pub fn takes(&mut self, node: N) {
        self.foot.get_or_insert_with(|| GallerySlots(Vec::new())).0.push(node);
    }

    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn row_class(&self) -> &'static str {
        match (self.is_plain(), self.has("masonry")) {
            (true, true) => "[column-span:all]",
            (true, false) => "col-span-full",
            _ => "mt-5",
        }
    }

    pub fn is_plain(&self) -> bool {
        let look = &self.look;
        let texts = [&self.title, &self.text, &self.label, &self.layout, &self.caption, &self.hover, &self.frame, &self.ratio, &self.map, &self.group, &self.error];
        look.words.iter().all(|word| OLD.contains(word))
            && look.color.is_none()
            && look.variant.is_none()
            && texts.into_iter().all(Option::is_none)
            && [self.min, self.gap, self.row, self.width, self.rows, self.show, self.more].iter().all(Option::is_none)
            && self.kids.is_empty()
            && self.loading.is_none()
            && self.shapes.is_none()
            && self.tags.is_none()
            && self.acts.is_none()
            && self.actions.is_none()
            && self.add.is_none()
            && self.onmore.is_none()
            && self.images.iter().flat_map(|images| &images.0).all(Pictured::is_plain)
    }

    pub(super) fn split(mut self) -> (Gallery<()>, Extra<N>) {
        let kids = std::mem::take(&mut self.kids);
        let (actions, add) = (self.actions.take(), self.add.take());
        let foot = self.foot.take().map(|slots| slots.0).unwrap_or_default();
        let (captions, alts) = (self.captions.take().unwrap_or_default(), self.alts.take().unwrap_or_default());
        for (at, item) in self.images.iter_mut().flat_map(|images| &mut images.0).enumerate() {
            if let Some(caption) = captions.get(at).filter(|text| !text.is_empty()) {
                item.title = Some(caption.into());
            }
            if let Some(alt) = alts.get(at).filter(|text| !text.is_empty()) {
                item.alt = Some(alt.into());
            }
        }
        let bare = bare!(self: images captions alts cols page_size empty thumb_class image_class title text level label layout caption hover frame shapes ratio min gap row width rows show more
            seconds thumbs tools map group tags acts lang loading error remember hands screen window onretry onmore onlike ondelete onorder onselect onopen oncover onact);
        (bare, Extra { kids, actions, add, foot })
    }
}

impl Gallery<()> {
    pub(super) fn items(&self) -> &[Pictured] {
        self.images.as_ref().map_or(&[], |images| &images.0)
    }

    pub(super) fn lay(&self) -> &'static str {
        let named = self.layout.as_deref().map(str::trim);
        if named == Some("grid") {
            return "grid";
        }
        named
            .and_then(|name| LAYOUTS.into_iter().find(|known| *known == name))
            .or_else(|| LAYOUTS.into_iter().find(|name| self.has(name)))
            .unwrap_or(if self.map.is_some() { "map" } else { "grid" })
    }

    pub(super) fn wait(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub(super) fn cols(&self) -> usize {
        let usual = match self.lay() {
            "honeycomb" => 5,
            "masonry" | "bento" | "grid" | "polaroid" | "timeline" => 4,
            _ => 3,
        };
        above(self.cols, 1.0).map_or(usual, |cols| cols as usize).min(12)
    }

    pub(super) fn gap(&self) -> f64 {
        let usual = match self.lay() {
            "justified" | "mosaic" | "spiral" | "timeline" => 8.0,
            "polaroid" => 30.0,
            _ if self.look.sized => self.look.pick([4.0, 8.0, 12.0, 18.0, 28.0]),
            _ => 12.0,
        };
        above(self.gap, 0.0).unwrap_or(usual)
    }

    pub(super) fn ratio(&self) -> f64 {
        let read = |text: &str| -> Option<f64> {
            let (wide, tall) = text.split_once(['/', ':']).unwrap_or((text, "1"));
            let ratio = wide.trim().parse::<f64>().ok()? / tall.trim().parse::<f64>().ok()?;
            (ratio.is_finite() && ratio > 0.0).then_some(ratio.clamp(0.2, 6.0))
        };
        if let Some(ratio) = self.ratio.as_deref().and_then(read) {
            return ratio;
        }
        match (thumb_ratio(&self.look), self.lay()) {
            ("aspect-video", _) => 16.0 / 9.0,
            ("aspect-[3/4]", _) => 0.75,
            ("aspect-square", _) => 1.0,
            (_, "carousel" | "map") => 16.0 / 9.0,
            (_, "stack" | "coverflow") => 0.8,
            (_, "compare" | "inline") => 1.5,
            _ => 1.0,
        }
    }

    pub(super) fn row(&self) -> f64 {
        let usual = match self.lay() {
            "marquee" | "strip" => 170.0,
            "accordion" => 420.0,
            _ => 220.0,
        };
        above(self.row, 40.0).unwrap_or(usual)
    }

    pub(super) fn cap(&self) -> &'static str {
        let usual = match self.lay() {
            "polaroid" | "map" => "under",
            "accordion" | "coverflow" | "carousel" | "stack" => "over",
            _ => "none",
        };
        self.caption.as_deref().map(str::trim).and_then(|name| ["none", "under", "over", "hover", "slide", "bar", "card"].into_iter().find(|known| *known == name)).unwrap_or(usual)
    }

    pub(super) fn foot(&self) -> f64 {
        let twice = self.items().iter().any(|item| view::second(item).is_some());
        match (self.lay(), self.cap()) {
            ("polaroid", _) => 67.0,
            (_, "under") => if twice { 48.0 } else { 30.0 },
            (_, "card") => if twice { 60.0 } else { 42.0 },
            _ => 0.0,
        }
    }

    pub(super) fn hovers(&self) -> Vec<&'static str> {
        match self.hover.as_deref() {
            None => vec!["zoom"],
            Some(names) => names.split([' ', ',']).filter_map(|name| HOVERS.into_iter().find(|known| *known == name)).collect(),
        }
    }

    pub(super) fn frame(&self) -> Option<&'static str> {
        self.frame.as_deref().and_then(|name| FRAMES.into_iter().find(|known| *known == name.trim()))
    }

    pub(super) fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.has(name))
    }

    pub(super) fn shape(&self, at: usize) -> Option<&'static str> {
        let known = |name: &str| SHAPES.into_iter().find(|known| *known == name.trim());
        let own = self.items().get(at).and_then(|item| item.shape.as_deref()).and_then(known);
        let given: Vec<&'static str> = self.shapes.iter().flat_map(Strs::iter).filter_map(|name| known(name)).collect();
        let turn = if !given.is_empty() {
            Some(given[at % given.len()])
        } else if self.lay() == "collage" {
            Some(MIXED[at % MIXED.len()])
        } else {
            None
        };
        own.or(turn).filter(|name| *name != "none")
    }

    pub(super) fn round(&self) -> &'static str {
        let usual = if self.lay() == "strip" { Radius::Md } else { Radius::Lg };
        self.look.radius_or(usual).pick(["0px", ".375rem", ".5rem", ".75rem", "1rem", "1.5rem"])
    }

    pub(super) fn turns(&self) -> f64 {
        above(self.seconds, 1.0).unwrap_or(4.0)
    }

    pub(super) fn accent(&self) -> &'static str {
        hex(hue(self.look.color.unwrap_or(Color::Primary)))
    }

    pub(super) fn plain_class(&self) -> String {
        let cols = self.cols.map_or(4, |n| n.get() as i64);
        let layout = if self.has("masonry") {
            match cols {
                ..=2 => "columns-2 gap-3 [&>*]:mb-3",
                3 => "columns-2 gap-3 sm:columns-3 [&>*]:mb-3",
                4 => "columns-2 gap-3 sm:columns-3 lg:columns-4 [&>*]:mb-3",
                _ => "columns-2 gap-3 sm:columns-3 lg:columns-5 [&>*]:mb-3",
            }
        } else {
            match cols {
                ..=2 => "grid grid-cols-2 gap-2 sm:gap-3",
                3 => "grid grid-cols-2 gap-2 sm:grid-cols-3 sm:gap-3",
                4 => "grid grid-cols-2 gap-2 sm:grid-cols-3 sm:gap-3 lg:grid-cols-4",
                5 => "grid grid-cols-2 gap-2 sm:grid-cols-3 sm:gap-3 lg:grid-cols-5",
                _ => "grid grid-cols-2 gap-2 sm:grid-cols-4 sm:gap-3 lg:grid-cols-6",
            }
        };
        self.look.finish(&cx(&["w-full min-w-0", layout]))
    }

    pub(super) fn thumb_classes(&self) -> String {
        let ratio = if self.has("masonry") {
            "break-inside-avoid"
        } else {
            match thumb_ratio(&self.look) {
                "" => "aspect-square",
                ratio => ratio,
            }
        };
        crate::tw(&cx(&[THUMB, self.look.radius_or(Radius::Lg).pick(["rounded-none", "rounded-md", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl"]), ratio]), self.thumb_class.as_deref())
    }
}

pub fn light<N>(p: Gallery<N>) -> Part<N> {
    let plain = p.is_plain();
    let (p, extra) = p.split();
    if plain {
        view::plain_still(&p, extra)
    } else {
        view::draw(&p, None, extra)
    }
}

pub(super) fn own<N>(node: N) -> Kid<N> {
    Kid::Own(node)
}

pub(super) fn vars(look: &Look) -> String {
    look.finish(&cx(&["ot-gl", VARS]))
}

#[macro_export]
macro_rules! gallery {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_gallery!([$($o)*] $b [$($o)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start gallery Gallery; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_gallery {
    ([] $b:tt $o:tt $p:ident $a:tt) => { $crate::__gallery_rich!($b $o $p $a) };
    ([(still) $($r:tt)*] $b:tt $o:tt $p:ident $a:tt) => { $crate::__weigh_gallery!(@still $o $p $a) };
    ([$x:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_gallery!([$($r)*] $($n)*) };
    (@still [] $p:ident $a:tt) => { $crate::__gallery_light!($p $a) };
    (@still [page_size $($r:tt)*] $p:ident $a:tt) => {{
        let __uid = uid();
        $crate::__gallery_pages!($p __uid);
        $crate::__gallery_light!($p $a)
    }};
    (@still [$x:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_gallery!(@still [$($r)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __gallery_pages {
    ($p:ident $uid:ident) => {
        let __n = $p.count();
        let __id = $p.look.id.get_or_insert_with(|| ::std::format!("gallery-{}", $uid)).clone();
        let __awake = $crate::__awake!($crate::kit::data::too_many($p.page_size, __n));
        let __turned = state(1usize);
        let __sheet = $crate::kit::data::Sheet::new(__n, $crate::kit::data::page_when($p.page_size, __n, __awake), __turned.get());
        let __whole_row = $p.row_class();
        if let ::core::option::Option::Some(__pages) = $crate::__foot!($p __sheet __turned, __whole_row, __id, "Pictures", "Picture pages") {
            $p.takes(__pages);
        }
        if !$crate::kit::data::turned_off($p.page_size) {
            if let ::core::option::Option::Some(__sample) = $crate::__foot_sample!($p __sheet) {
                $p.takes(__sample);
            }
        }
        $p.window = ::core::option::Option::Some((__sheet.from, __sheet.to));
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __gallery_light {
    ($p:ident [$($a:tt)*]) => {{
        let __node = $crate::kit::badge::build(
            $crate::kit::gallery::light($p),
            &mut |__tag, __attrs, __kids, _| {
                let __attrs = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                Node::element(__tag, __attrs, __kids)
            },
            |__svg| markup(__svg),
        );
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__pk_merge!(__node, __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __gallery_tie {
    ($ties:ident) => {};
    ($ties:ident {$field:ident $v:expr} $($r:tt)*) => {
        let __bound = $v;
        $ties.borrow_mut().push($crate::kit::gallery::tie(
            move |__album| __album.$field = ::core::convert::Into::into(__bound.get()),
            move |__album| {
                let __new = ::core::convert::Into::into(::core::clone::Clone::clone(&__album.$field));
                if __bound.get() != __new {
                    __bound.set(__new);
                }
            },
        ));
        $crate::__gallery_tie!($ties $($r)*);
    };
    ($ties:ident $x:tt $($r:tt)*) => { $crate::__gallery_tie!($ties $($r)*); };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __gallery_rich {
    ([$($b:expr)?] [$($o:tt)*] $p:ident [$($a:tt)*]) => {{
        let __own: State<$crate::kit::gallery::Album> = state($crate::kit::gallery::Album::default());
        let __uid = uid();
        $crate::__gallery_pages!($p __uid);
        let __ties = ::std::cell::RefCell::new(::std::vec::Vec::<$crate::kit::gallery::GalleryTie>::new());
        $crate::__gallery_tie!(__ties $({at $b})? $($o)*);
        let __ties = ::std::rc::Rc::new(__ties.into_inner());
        let __told = ::std::rc::Rc::clone(&__ties);
        let __room = window::size();
        $p.screen = ::core::option::Option::Some((__room.width, __room.height));
        $p.hands = ::core::option::Option::Some($crate::kit::gallery::GalleryHands {
            full: ::std::rc::Rc::new(|__id: ::std::string::String, __on: bool| if __on { fullscreen::enter(&__id, |_| {}) } else { fullscreen::exit() }),
            share: ::std::rc::Rc::new(|__title: ::std::string::String, __url: ::std::string::String| {
                let __sent = share::Content { title: &__title, text: "", url: &__url };
                if share::can(&__sent) { share::send(&__sent, |_| {}) } else { clipboard::write(&__url) }
            }),
        });
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $crate::kit::gallery::Kit, $crate::kit::Gallery<Node>, $p,
            move || {
                let mut __album = __own.get();
                for __tie in __ties.iter() { (__tie.read)(&mut __album); }
                __album
            },
            move |__new: $crate::kit::gallery::Album| {
                for __tie in __told.iter() { (__tie.write)(&__new); }
                __own.set(__new);
            }, __attrs, __gallery_ask)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __gallery_ask {
    ($run:ident $ask:expr) => {
        if let ::core::option::Option::Some($crate::kit::tick::Ask::Film(__reel)) = $ask {
            $crate::__film_reel!($run __reel);
        }
    };
}
