use std::rc::Rc;

use super::{part, Kid, Part, Slots};
use crate::kit::cx;
use crate::kit::sect::Run;
use crate::{Num, Nums, Radius, Strs, Variant};

pub mod clip;
pub mod guest;
pub mod live;
mod sound;
mod view;

pub use clip::{cuecard, playitem, CueCard, PlayFiles, PlayItem, PlayLinks, PlayMarks, PlayNotes, PlayTexts, PlayTime};
pub use guest::{Reel, Seat, Show};
pub use live::{Clock, Deed, Kit, Mood, Tap, Want};

pub type PlayTell = Rc<dyn Fn(f64)>;
pub type PlayChapter = Rc<dyn Fn(usize, String)>;
pub type PlayAnswer = Rc<dyn Fn(usize, usize)>;
pub type PlayPick = Rc<dyn Fn(usize)>;

pub fn picks(tell: impl Fn(usize) + 'static) -> PlayPick {
    Rc::new(tell)
}

pub fn tells(tell: impl Fn(f64) + 'static) -> PlayTell {
    Rc::new(tell)
}

pub fn chapters(tell: impl Fn(usize, String) + 'static) -> PlayChapter {
    Rc::new(tell)
}

pub fn answers(tell: impl Fn(usize, usize) + 'static) -> PlayAnswer {
    Rc::new(tell)
}

pub struct PlayTie<T> {
    pub read: Rc<dyn Fn() -> T>,
    pub write: Rc<dyn Fn(T)>,
}

impl<T> Clone for PlayTie<T> {
    fn clone(&self) -> Self {
        PlayTie { read: Rc::clone(&self.read), write: Rc::clone(&self.write) }
    }
}

pub fn tie<T>(read: impl Fn() -> T + 'static, write: impl Fn(T) + 'static) -> PlayTie<T> {
    PlayTie { read: Rc::new(read), write: Rc::new(write) }
}

props! {
    Player [
        "audio", "square", "portrait", "classic", "autoplay", "muted", "loop", "nocontrols", "plain",
        "ultrawide", "native", "background", "hover", "sticky", "live", "like", "download", "transcript", "shuffle", "nonext", "together", "haptic",
        "compact", "voice", "podcast", "music", "mini", "vinyl", "dock",
        "minimal", "floating", "cinema", "neon", "retro", "phone", "browser",
    ] {
        src: String,
        sources: Strs,
        poster: String,
        caption: String,
        title: String,
        artist: String,
        album: String,
        text: String,
        cover: String,
        subtitles: PlayTexts,
        lang: String,
        kind: String,
        label: String,
        media_class: String,
        frame_class: String,
        ratio: String,
        quality: PlayFiles,
        chapters: PlayMarks,
        marks: PlayMarks,
        comments: PlayNotes,
        heat: Nums,
        preview: String,
        columns: Num,
        count: Num,
        start: PlayTime,
        end: PlayTime,
        length: PlayTime,
        cues: PlayCues,
        playlist: PlayList,
        next: Num,
        related: PlayLinks,
        back: Num,
        skip: Num,
        speeds: Nums,
        wave: Nums,
        lyrics: String,
        logo: String,
        share: String,
        remember: String,
        badge: String,
        action: N,
        at: PlayTie<f64>,
        playing: PlayTie<bool>,
        ontime: PlayTell,
        onseek: PlayTell,
        onspeed: PlayTell,
        onvolume: PlayTell,
        onchapter: PlayChapter,
        onnext: PlayPick,
        onlike: crate::kit::tick::Ticked,
        onanswer: PlayAnswer,
        onfail: Run,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayCues(pub Vec<CueCard>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayList(pub Vec<PlayItem>);

macro_rules! listed {
    ($($List:ident $Item:ident)*) => {$(
        impl From<Vec<$Item>> for $List {
            fn from(items: Vec<$Item>) -> $List {
                $List(items)
            }
        }
        impl<const N: usize> From<[$Item; N]> for $List {
            fn from(items: [$Item; N]) -> $List {
                $List(Vec::from(items))
            }
        }
    )*};
}
listed!(PlayCues CueCard PlayList PlayItem);

const SOUNDS: [&str; 8] = ["dock", "mini", "voice", "podcast", "music", "vinyl", "compact", "audio"];
const LOOKS: [&str; 7] = ["minimal", "floating", "cinema", "neon", "retro", "phone", "browser"];
const EDGE: &str = "shadow-[0_30px_70px_-30px_rgba(0,0,0,0.6)] ring-1 ring-stone-900/10 dark:ring-white/10";
const CARD: &str = "border border-stone-900/10 bg-white shadow-sm dark:border-white/10 dark:bg-stone-900";

impl<N> Player<N> {
    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub(super) fn sound(&self) -> Option<&'static str> {
        SOUNDS.into_iter().find(|kind| self.has(kind))
    }

    pub(super) fn style(&self) -> &'static str {
        match LOOKS.into_iter().find(|name| self.has(name)) {
            Some(name) => name,
            None if self.look.variant == Some(Variant::Glass) => "glass",
            None => "bar",
        }
    }

    pub(super) fn class(&self) -> String {
        self.look.finish("m-0 w-full min-w-0")
    }

    pub(super) fn corner(&self) -> &'static str {
        self.look.radius_or(Radius::Xl).pick(["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"])
    }

    pub(super) fn ratio(&self) -> f64 {
        let own = self.ratio.as_deref().and_then(|text| {
            let (wide, tall) = text.split_once(['/', ':']).unwrap_or((text, "1"));
            let ratio = wide.trim().parse::<f64>().ok()? / tall.trim().parse::<f64>().ok()?;
            (ratio.is_finite() && ratio > 0.0).then_some(ratio.clamp(0.3, 5.0))
        });
        own.unwrap_or(if self.has("square") {
            1.0
        } else if self.has("portrait") {
            9.0 / 16.0
        } else if self.has("classic") {
            4.0 / 3.0
        } else if self.has("ultrawide") {
            21.0 / 9.0
        } else {
            16.0 / 9.0
        })
    }

    pub(super) fn shape(&self) -> &'static str {
        if self.ratio.is_some() || self.has("ultrawide") {
            "ot-vp-ratio"
        } else if self.has("square") {
            "aspect-square"
        } else if self.has("portrait") {
            "aspect-[9/16] max-w-[45dvh] mx-auto"
        } else if self.has("classic") {
            "aspect-[4/3]"
        } else {
            "aspect-video"
        }
    }

    pub(super) fn frame_classes(&self) -> String {
        let edge = if self.has("plain") { "" } else { EDGE };
        crate::tw(&cx(&["relative w-full overflow-hidden bg-stone-950", self.shape(), self.corner(), edge]), self.frame_class.as_deref())
    }

    pub(super) fn card_classes(&self) -> String {
        let card = if self.has("plain") || self.has("voice") || self.has("music") || self.has("vinyl") || self.style() != "bar" { "" } else { CARD };
        crate::tw(&cx(&["relative w-full min-w-0", self.corner(), card]), self.frame_class.as_deref())
    }

    pub(super) fn media_classes(&self, audio: bool) -> String {
        crate::tw(if audio { "block h-10 w-full min-w-0" } else { "block size-full object-contain" }, self.media_class.as_deref())
    }

    pub(super) fn named(&self) -> Option<String> {
        self.label.clone().or_else(|| self.title.clone()).or_else(|| self.caption.clone())
    }

    pub(super) fn files(&self) -> Vec<String> {
        let first = self.src.iter().filter(|src| !src.is_empty()).cloned();
        first.chain(self.sources.iter().flat_map(|more| more.0.iter().cloned())).collect()
    }
}

pub(super) fn sort<'a>(src: &str, kind: Option<&'a str>) -> Option<&'a str> {
    kind.or_else(|| {
        let end = src.split(['?', '#']).next()?.rsplit('.').next()?;
        [("mp4", "video/mp4"), ("m4v", "video/mp4"), ("webm", "video/webm"), ("ogv", "video/ogg"), ("mp3", "audio/mpeg"), ("m4a", "audio/mp4"), ("ogg", "audio/ogg"), ("opus", "audio/ogg"), ("wav", "audio/wav"), ("m3u8", "application/vnd.apple.mpegurl")]
            .into_iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(end))
            .map(|(_, kind)| kind)
    })
}

pub(super) fn caption<N>(text: Option<String>) -> Option<Part<N>> {
    text.map(|text| part("figcaption", "mt-3 text-center text-sm text-stone-500 dark:text-stone-400").say(text))
}

fn film<N>(p: &Player<N>, tag: &'static str, class: String) -> Part<N> {
    let files = p.files();
    let (auto, muted) = (p.has("autoplay") || p.has("background"), p.has("muted") || p.has("autoplay") || p.has("background"));
    let single = files.len() == 1 && p.kind.is_none();
    let sources = files.iter().filter(|_| !single).map(|src| part("source", "").set("src", src.clone()).put("type", sort(src, p.kind.as_deref()).map(Into::into)));
    let tracks = p.subtitles.iter().flat_map(|texts| &texts.0).filter(|text| !text.src.contains('\n')).enumerate().map(|(at, text)| {
        let lang = if text.lang.is_empty() { p.lang.clone().unwrap_or_else(|| "en".into()) } else { text.lang.clone() };
        let name = if text.name.is_empty() { "Subtitles".into() } else { text.name.clone() };
        part("track", "").set("kind", "subtitles").set("src", text.src.clone()).set("srclang", lang).set("label", name).when(at == 0, "default", "")
    });
    let mut film = part(tag, class)
        .put("src", files.first().filter(|_| single).cloned())
        .put("poster", p.poster.clone().filter(|_| tag == "video"))
        .when(p.has("native"), "controls", "")
        .when(auto, "autoplay", "")
        .when(muted, "muted", "")
        .when(p.has("loop") || p.has("background"), "loop", "")
        .when(tag == "video", "playsinline", "")
        .set("preload", "metadata")
        .put("aria-label", p.named())
        .when(p.has("background") && p.named().is_none(), "aria-hidden", "true")
        .all(sources)
        .all(tracks.filter(|_| tag == "video"));
    film.main = true;
    film
}

pub fn light<N>(mut p: Player<N>) -> Part<N> {
    let kids: Vec<Kid<N>> = std::mem::take(&mut p.kids).into_iter().map(Kid::Own).collect();
    let id = p.look.id.clone();
    if p.has("background") {
        let class = p.look.finish(&cx(&["ot-vp-hero relative isolate m-0 w-full min-w-0 overflow-hidden bg-stone-950 text-white", p.corner()]));
        let media = film(&p, "video", p.media_classes(false).replace("object-contain", "object-cover"));
        let still = p.poster.clone().map(|src| part("img", "ot-vp-still").set("src", src).set("alt", "").set("loading", "lazy"));
        let sheet = part("style", "").say(crate::kit::tick::film_css::HERO);
        let words = part("div", crate::tw("ot-vp-words", p.frame_class.as_deref())).all(kids);
        return part("section", class).put("id", id).put("aria-label", p.label.clone().or_else(|| p.title.clone())).add(sheet).add(part("div", "ot-vp-behind").all(still).add(media)).add(words);
    }
    let body = if p.sound().is_some() {
        let cover = p.cover.clone().map(|src| part("img", "size-16 shrink-0 rounded-lg object-cover shadow-sm ring-1 ring-stone-900/10 sm:size-20 dark:ring-white/10").set("src", src).set("alt", "").set("loading", "lazy"));
        let title = p.title.clone().map(|text| part("p", "truncate font-semibold text-stone-950 dark:text-white").say(text));
        let artist = p.artist.clone().map(|text| part("p", "truncate text-sm text-stone-500 dark:text-stone-400").say(text));
        let words = part("div", "min-w-0 flex-1").all(title).all(artist).add(film(&p, "audio", p.media_classes(true))).all(kids);
        part("div", crate::tw("flex items-center gap-4 p-3 sm:p-4", Some(&p.card_classes()))).all(cover).add(words)
    } else {
        let sheet = p.frame_classes().contains("ot-vp-ratio").then(|| part("style", "").say(format!(".ot-vp-ratio{{aspect-ratio:{:.4}}}", p.ratio())));
        part("div", p.frame_classes()).all(sheet).add(film(&p, "video", p.media_classes(false))).all(kids)
    };
    part("figure", p.class()).put("id", id).add(body).all(caption(p.caption.clone()))
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Player { look: $from.look, kids: Vec::new(), action: None, $($field: $from.$field,)* }
    };
}

pub(super) struct Packed {
    pub action: bool,
}

impl<N> Player<N> {
    pub(super) fn split(mut self) -> (Player<()>, Packed, Slots<N>) {
        let slots = Slots { kids: std::mem::take(&mut self.kids), reveal: self.action.take(), panels: Vec::new() };
        let packed = Packed { action: slots.reveal.is_some() };
        let bare = bare!(self: src sources poster caption title artist album text cover subtitles lang kind label media_class frame_class ratio quality chapters marks comments heat preview columns count start end length
            cues playlist next related back skip speeds wave lyrics logo share remember badge at playing ontime onseek onspeed onvolume onchapter onnext onlike onanswer onfail);
        (bare, packed, slots)
    }
}

#[macro_export]
macro_rules! player {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_player!([$($o)*] $b $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start player Player; src: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start player Player; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_player {
    ([] $b:tt $p:ident $a:tt) => { $crate::__player_rich!($b $p $a) };
    ([(nocontrols) $($r:tt)*] $b:tt $p:ident $a:tt) => { $crate::__player_light!($p $a) };
    ([(background) $($r:tt)*] $b:tt $p:ident $a:tt) => { $crate::__player_light!($p $a) };
    ([(native) $($r:tt)*] $b:tt $p:ident $a:tt) => { $crate::__player_light!($p $a) };
    ([$x:tt $($r:tt)*] $($n:tt)*) => { $crate::__weigh_player!([$($r)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __player_light {
    ($p:ident [$($a:tt)*]) => {{
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            $crate::kit::film::light($p),
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __made = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__made, __own.clone()) } else { __made }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __film_tap {
    ($e:ident) => {
        $crate::kit::film::Tap {
            key: $e.key.clone(), value: $e.value.clone(), shift: $e.shift, other: $e.alt || $e.ctrl || $e.meta, page: $e.page_x, offset: $e.offset_x,
            pointer: $e.pointer_type.clone(), time: $e.current_time, length: $e.duration, paused: $e.paused, now: time::performance_now(), ..::core::default::Default::default()
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __film_look {
    () => {
        fn __look(id: &str) -> $crate::kit::film::Tap {
            let mut __tap = $crate::kit::film::Tap { now: time::performance_now(), full: fullscreen::active(), small: picture_in_picture::active(), ..::core::default::Default::default() };
            if let ::core::option::Option::Some(__state) = media::state(id) {
                __tap.time = __state.time;
                __tap.length = __state.duration.unwrap_or(0.0);
                __tap.paused = __state.paused;
                __tap.sound = ::core::option::Option::Some((__state.volume, __state.muted));
            }
            __tap
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __film_guest {
    ($ask:ident) => {
        $crate::__film_look!();
        fn __tell(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::film::Deed, mut tap: $crate::kit::film::Tap) {
            if tap.now == 0.0 {
                tap.now = time::performance_now();
            }
            __go(run, &$crate::kit::tick::Act::Film(deed.clone()), &$crate::kit::tick::Press { tap: ::core::option::Option::Some(::std::boxed::Box::new(tap)), ..::core::default::Default::default() })
        }
    };
    ($act:ident $e:ident) => { ::core::option::Option::None };
    ($act:ident $e:ident $ask:ident) => {
        ::core::matches!($act, $crate::kit::tick::Act::Film(_)).then(|| ::std::boxed::Box::new($crate::__film_tap!($e)))
    };
    (@wake $run:ident $seen:ident $now:ident $ask:ident) => {
        if $run.kit.waits(&$seen, &$now) {
            let __mine = ::std::rc::Rc::clone(&$run);
            timer::after(0, move || __tell(&__mine, &$crate::kit::film::Deed::Wake, ::core::default::Default::default()));
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __film_reel {
    ($run:ident $reel:ident) => {{
        use $crate::kit::film::{Deed, Tap, Want};
        let __id = $reel.media;
        for __want in $reel.wants {
            match __want {
                Want::Play => {
                    let __mine = ::std::rc::Rc::clone($run);
                    media::play_then(&__id, move |__done| if let ::core::result::Result::Err(__why) = __done {
                        __tell(&__mine, &Deed::Refused, Tap { value: __why.message, ..Tap::default() })
                    });
                }
                Want::Pause => media::pause(&__id),
                Want::Quiet(__other) => media::pause(&__other),
                Want::Seek(__time) => media::seek(&__id, __time),
                Want::Volume(__level) => media::volume(&__id, __level),
                Want::Mute(__on) => media::mute(&__id, __on),
                Want::Speed(__rate) => media::speed(&__id, __rate),
                Want::Full(true) => {
                    let __mine = ::std::rc::Rc::clone($run);
                    fullscreen::enter(&$reel.stage, move |__done| if __done.is_err() { __tell(&__mine, &Deed::NoFull, Tap::default()) });
                }
                Want::Full(false) => fullscreen::exit(),
                Want::Small(true) => {
                    let __mine = ::std::rc::Rc::clone($run);
                    picture_in_picture::enter(&__id, move |__done| __tell(&__mine, &Deed::Small(__done.is_ok()), Tap::default()));
                }
                Want::Small(false) => picture_in_picture::exit(),
                Want::Copy(__text) => {
                    let __mine = ::std::rc::Rc::clone($run);
                    clipboard::write_then(&__text, move |__done| __tell(&__mine, &Deed::Copied(__done.is_ok()), Tap::default()));
                }
                Want::Share(__title, __url) => {
                    let __sent = share::Content { title: &__title, text: "", url: &__url };
                    let __mine = ::std::rc::Rc::clone($run);
                    if share::can(&__sent) {
                        share::send(&__sent, |_| {});
                    } else {
                        clipboard::write_then(&__url, move |__done| __tell(&__mine, &Deed::Copied(__done.is_ok()), Tap::default()));
                    }
                }
                Want::Fetch(__url) => {
                    let (__mine, __from) = (::std::rc::Rc::clone($run), __url.clone());
                    http::get(&__url, move |__reply| {
                        let __text = __reply.ok().filter(|__reply| __reply.ok()).map(|__reply| __reply.body);
                        __tell(&__mine, &Deed::Read(__from, __text.is_some()), Tap { value: __text.unwrap_or_default(), ..Tap::default() })
                    });
                }
                Want::Probe(__url) => {
                    let __mine = ::std::rc::Rc::clone($run);
                    http::fetch(http::Fetch::new("HEAD", &__url), move |__reply| if __reply.is_ok_and(|__reply| __reply.status >= 400) {
                        __tell(&__mine, &Deed::Missing, Tap::default())
                    });
                }
                Want::Keep(__name, __text) => storage::local::set(&__name, &__text),
                Want::Recall(__name) => if let ::core::option::Option::Some(__text) = storage::local::get(&__name) {
                    __tell($run, &Deed::Recalled, Tap { value: __text, ..__look(&__id) })
                },
                Want::Look => __tell($run, &Deed::Seen, __look(&__id)),
                Want::Pulse => {
                    vibrate::pulse(12);
                }
                Want::Focus(__at) => page::focus(&__at),
                Want::Bring(__at) => {
                    let __still = window::scroll();
                    page::scroll_into_view(&__at, page::Scroll::Instant);
                    page::scroll_to(__still.x, __still.y, page::Scroll::Instant);
                }
            }
        }
        for (__wait, __deed) in $reel.later {
            let (__mine, __id) = (::std::rc::Rc::clone($run), __id.clone());
            timer::after(__wait, move || __tell(&__mine, &__deed, __look(&__id)));
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __player_rich {
    ([$($b:expr)?] $p:ident [$($a:tt)*]) => {{
        $(
            let __bound = $b;
            $p.playing = ::core::option::Option::Some($crate::kit::film::tie(move || __bound.get(), move |__on| if __bound.get() != __on { __bound.set(__on) }));
        )?
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        struct __Run {
            kit: $crate::kit::film::Kit,
            mood: State<$crate::kit::film::Mood>,
            clock: ::otttter::Keep<$crate::kit::film::Clock>,
        }
        $crate::__film_look!();
        fn __tell(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::film::Deed, mut tap: $crate::kit::film::Tap) {
            if tap.now == 0.0 {
                tap.now = time::performance_now();
            }
            let __before = run.mood.get();
            let (mut __mood, mut __clock) = (__before.clone(), run.clock.get());
            let __orders = run.kit.act(&mut __mood, &mut __clock, deed, &tap);
            run.clock.set(__clock);
            if __mood != __before {
                run.mood.set(__mood);
            }
            let __reel = $crate::kit::film::Reel { media: run.kit.media(), stage: run.kit.stage(), wants: __orders.wants, later: __orders.later };
            $crate::__film_reel!(run __reel);
            for __call in __orders.calls {
                __call();
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &[::otttter::Attr]) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let $crate::kit::tick::Act::Film(__deed) = __act else { continue };
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    let __tap = $crate::__film_tap!(__e);
                    __tell(&__mine, &__deed, __tap)
                })) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, own.to_vec());
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(p: $crate::kit::Player<Node>, own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            use $crate::kit::film::{Clock, Deed, Kit, Mood, Tap};
            let __uid = uid();
            let __mood: State<Mood> = state(Mood::default());
            let __clock = ::otttter::keep(Clock::default());
            let (__kit, __slots) = Kit::new(p, &__uid);
            let __part = __kit.draw(&__mood.get(), __slots);
            let (__wanted, __placed) = (__kit.wanted(), __kit.placed());
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood, clock: __clock });
            let (__first, __second, __third) = (::std::rc::Rc::clone(&__run), ::std::rc::Rc::clone(&__run), ::std::rc::Rc::clone(&__run));
            ::otttter::effect((), move || __tell(&__first, &Deed::Wake, Tap::default()));
            ::otttter::effect(__wanted, move || __tell(&__second, &Deed::Wanted, Tap::default()));
            ::otttter::effect(__placed, move || __tell(&__third, &Deed::Placed, Tap::default()));
            __node(__part, &__run, &own)
        }
        __draw($p, __attrs)
    }};
}
