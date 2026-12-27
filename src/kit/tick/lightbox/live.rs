use super::item::{boxitem, BoxItem, BoxKind};
use super::{view, Lightbox, Packed};
use crate::kit::gallery::live::{Deed as Look, Mood as Looking, Space};
use crate::kit::gallery::math::{self, Point, View};
use crate::kit::gallery::{Album, Gallery, GalleryShots, Kit as Inner, Pictured};
use crate::kit::film::guest::{seated, show, Cast, Show};
use crate::kit::film::Deed as Playing;
use crate::kit::tick::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use crate::Strs;

const CLOSING: u32 = 600;
const SURE: u32 = 300;
const TOLD: u32 = 2600;
const WHOLE_TURN: f64 = 520.0;
const SNAP: f64 = 1.2;
const APART: char = '\u{3}';
const TOP: f64 = 62.4;
pub const MAP: f64 = 152.0;
pub const LENS: f64 = 190.0;
pub const NEARER: f64 = 2.5;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub open: bool,
    pub at: usize,
    pub liked: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Copy(String),
    Share(String, String),
    Full(String, bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Open(usize),
    Shut,
    Toggled,
    Gone(u32),
    Sure(u32),
    Arrived,
    Round(bool),
    Key(bool),
    Quiet,
    Calm,
    Corner,
    Filled,
    Point,
    Leave,
    Loaded(usize),
    Retry(usize),
    Cut,
    Full,
    Unfold,
    Share,
    Copy,
    Told(&'static str),
    Hush(u32),
    Spin(&'static str),
    Map,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub popped: bool,
    pub settled: bool,
    pub shutting: Option<u32>,
    pub sure: Option<u32>,
    pub from: Option<Point>,
    pub unfold: bool,
    pub lens: Option<Point>,
    pub ready: Vec<usize>,
    pub tries: u32,
    pub cut: Option<f64>,
    pub hold: Option<(f64, i64)>,
    pub turn: i64,
    pub full: bool,
    pub say: Option<(&'static str, u32)>,
    pub stamp: u32,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    fn fresh(&mut self) {
        (self.unfold, self.lens, self.cut, self.hold, self.turn) = (false, None, None, None, 0);
    }
}

pub struct Kit {
    pub p: Lightbox<()>,
    pub id: String,
    pub items: Vec<BoxItem>,
    pub inner: Inner,
    pub mine: usize,
    pub thumbs: usize,
    pub(super) packed: Packed,
}

fn act(deed: Deed) -> Act {
    Act::Box(deed)
}

impl<N> Lightbox<N> {
    fn one(&self) -> Option<BoxItem> {
        let src = self.src.clone().unwrap_or_default();
        let named = [(&self.video, BoxKind::Video), (&self.sound, BoxKind::Sound), (&self.web, BoxKind::Web), (&self.pdf, BoxKind::Pdf), (&self.code, BoxKind::Code), (&self.quote, BoxKind::Quote)];
        let mut item = match named.into_iter().find_map(|(text, kind)| Some((text.clone()?, kind))) {
            Some((source, kind)) => BoxItem { kind, source, shot: Pictured { src, ..Pictured::default() }, ..BoxItem::default() },
            None if !src.is_empty() => boxitem(src),
            None => BoxItem::default(),
        };
        if let Some(frames) = &self.spin {
            item = item.spin(frames.clone());
        }
        if let Some(after) = &self.after {
            item = item.after(after);
        }
        if !self.kids.is_empty() {
            item.kind = BoxKind::Slot;
        }
        if item.kind == BoxKind::Picture && item.shot.src.is_empty() && self.poster.is_none() {
            return None;
        }
        let shot = &mut item.shot;
        if let Some(poster) = &self.poster {
            shot.src = poster.clone();
        }
        shot.alt = self.alt.clone();
        shot.title = self.title.clone().or_else(|| self.caption.clone());
        shot.text = self.about.clone();
        (shot.author, shot.avatar, shot.date, shot.place) = (self.author.clone(), self.avatar.clone(), self.date.clone(), self.place.clone());
        (shot.price, shot.badge, shot.length, shot.href) = (self.price.clone(), self.badge.clone(), self.length.clone(), self.href.clone());
        (shot.link, shot.tint, shot.blur, shot.full) = (self.link.clone(), self.tint.clone(), self.blur.clone(), self.full.clone());
        shot.tags = self.tags.clone().map(|tags| tags.0).unwrap_or_default();
        shot.facts = self.facts.clone().map(|facts| facts.0).unwrap_or_default();
        shot.pins = self.pins.clone().map(|pins| pins.0).unwrap_or_default();
        if let Some(size) = self.pixels {
            item = item.size(size.0, size.1);
        }
        item.names = self.names.clone().map(|names| (names.0, names.1));
        (item.lang, item.by, item.cta, item.deep) = (self.lang.clone(), self.by.clone(), self.cta.clone(), self.deep.clone());
        (item.srcset, item.sizes, item.subtitles) = (self.srcset.clone(), self.sizes.clone(), self.subtitles.clone());
        Some(item)
    }

    fn own(&self) -> Vec<BoxItem> {
        match &self.items {
            Some(items) if !items.0.is_empty() => items.0.clone(),
            _ => self.one().into_iter().collect(),
        }
    }

    pub fn count(&self) -> usize {
        self.others.as_ref().map_or_else(|| self.own().len(), Vec::len)
    }

    pub fn packed(&self) -> String {
        self.own().iter().map(BoxItem::pack).collect::<Vec<String>>().join(&APART.to_string())
    }

    pub fn gather(&mut self, all: &[[String; 3]], line: &[String; 3]) {
        let mut found = Vec::new();
        let mut mine = None;
        for other in all.iter().filter(|other| other[0] == line[0]) {
            let own = other[1] == line[1];
            if own {
                mine = Some(found.len());
            }
            let packed = if own { &line[2] } else { &other[2] };
            found.extend(packed.split(APART).filter(|one| !one.is_empty()).map(Into::into));
        }
        if let Some(mine) = mine {
            self.mine = Some(mine);
            self.others = Some(found);
        }
    }
}

pub fn visited(now: &mut Shown, hash: &str, start: &str, many: usize) -> bool {
    let asked = hash.trim_start_matches('#').strip_prefix(start).and_then(|rest| rest.strip_prefix('-')).and_then(|place| place.parse::<usize>().ok()).filter(|place| (1..=many).contains(place));
    let Some(place) = asked else { return false };
    if now.open && now.at == place - 1 {
        return false;
    }
    (now.open, now.at) = (true, place - 1);
    true
}

pub fn address(now: &Shown, href: &str, start: &str) -> Option<String> {
    let (bare, hash) = href.split_once('#').unwrap_or((href, ""));
    let ours = hash.strip_prefix(start).is_some_and(|rest| rest.starts_with('-'));
    if now.open {
        let next = format!("{start}-{}", now.at + 1);
        (hash != next).then(|| format!("{bare}#{next}"))
    } else {
        ours.then(|| bare.to_string())
    }
}

pub fn whole(url: &str, href: &str) -> String {
    let start = href.find("://").and_then(|at| href[at + 3..].find('/').map(|more| &href[..at + 3 + more])).unwrap_or(href);
    if url.is_empty() {
        href.into()
    } else if url.starts_with('/') && !url.starts_with("//") {
        format!("{start}{url}")
    } else {
        url.into()
    }
}

fn space(lay: &str, (wide, tall): Point, side: bool, left: bool) -> Option<Space> {
    let small = wide < 768.0;
    let shift = |by: f64| if side && left { by } else { 0.0 };
    let (x, y, w, h, top, across, low) = match lay {
        "card" if !small => {
            let (whole, h) = ((wide - 48.0).min(1152.0), (tall - 64.0).min(704.0));
            let w = whole - if side { 352.0 } else { 0.0 };
            ((wide - whole) / 2.0 + shift(352.0), (tall - h) / 2.0, w, h, 0.0, 0.0, 0.0)
        }
        "split" if !small => (shift(416.0), 0.0, wide - if side { 416.0 } else { 0.0 }, tall, TOP, 24.0, TOP),
        "card" | "split" => (0.0, 0.0, wide, if side { tall * 0.5 } else { tall }, 0.0, 0.0, 0.0),
        "story" => {
            let h = if small { tall } else { (tall - 32.0).min(896.0) };
            let w = if small { wide } else { wide.min(h * 0.5625) };
            ((wide - w) / 2.0, (tall - h) / 2.0, w, h, 0.0, 0.0, 0.0)
        }
        "sheet" => {
            let w = wide.min(672.0);
            let whole = tall * if side { 0.9 } else { 0.72 };
            ((wide - w) / 2.0, tall - whole, w, if side { tall * 0.46 } else { whole }, 0.0, 0.0, 0.0)
        }
        "mini" => {
            let w = (wide - 32.0).min(352.0);
            (if left { 16.0 } else { wide - 16.0 - w }, tall - 16.0 - w * 0.5625, w, w * 0.5625, 0.0, 0.0, 0.0)
        }
        "medium" => {
            let pad = if small { 8.0 } else { 24.0 };
            (0.0, 0.0, wide, tall, pad, pad, pad)
        }
        _ => return None,
    };
    let room = ((w - across * 2.0).max(1.0), (h - top - low).max(1.0));
    let mid = (across + room.0 / 2.0, top + room.1 / 2.0);
    Some(Space { room, view: View { left: mid.0, right: w - mid.0, top: mid.1, bottom: h - mid.1 }, mid: Some((x + mid.0, y + mid.1)) })
}

impl Kit {
    pub fn new<N>(mut p: Lightbox<N>, uid: &str) -> (Kit, Slots<N>) {
        let own = p.own();
        let thumbs = own.len();
        let mine = p.mine.unwrap_or(0);
        let items = match p.others.take() {
            Some(others) => {
                let mut items: Vec<BoxItem> = others.iter().map(|text| BoxItem::unpack(text)).collect();
                own.into_iter().enumerate().for_each(|(at, item)| {
                    if let Some(slot) = items.get_mut(mine + at) {
                        *slot = item;
                    }
                });
                items
            }
            None => own,
        };
        let id = p.look.id_with("lightbox", uid);
        let (p, extra) = p.split();
        let (packed, slots) = Packed::pack(extra);
        let lay = p.lay();
        let many = items.len() > 1;
        let side = packed.beside() || items.iter().any(BoxItem::has_more);
        let strip = many && lay == "full" && !p.has("dots") && p.thumbs.as_deref() != Some("none");
        let shown = items.iter().map(|item| {
            let mut shot = item.shown();
            if (packed.beside() || item.has_more()) && !shot.has_details() {
                shot.tags.push(String::new());
            }
            shot
        });
        let mut inner = Gallery::<()> { images: Some(GalleryShots(shown.collect())), image_class: p.image_class.clone(), screen: p.screen, seconds: p.seconds, onlike: p.onlike.clone(), ..Gallery::default() };
        inner.look.id = Some(id.clone());
        inner.tools = Some(Strs::from(["info", "rotate"]));
        if !strip {
            inner.thumbs = Some("none".into());
        }
        for (on, word) in [(p.has("ends") || lay == "story", "ends"), (many && (p.has("autoplay") || lay == "story"), "autoplay"), (true, "like")] {
            if on {
                inner.look.set_in(word, Gallery::<()>::WORDS);
            }
        }
        let mut inner = Inner::new(inner, uid).0;
        inner.lay = space(lay, p.screen.unwrap_or((1200.0, 800.0)), side, p.left());
        (Kit { p, id, items, inner, mine, thumbs, packed }, slots)
    }

    pub fn item(&self, at: usize) -> Option<&BoxItem> {
        self.items.get(at)
    }

    pub fn name(&self, at: usize) -> String {
        let Some(item) = self.item(at) else { return "Nothing to show".into() };
        let word = item.kind.word();
        let kind = word[..1].to_uppercase() + &word[1..];
        let says = item.says();
        let place = if self.items.len() > 1 { format!("{kind} {} of {}", at + 1, self.items.len()) } else { kind };
        if says.is_empty() { place } else { format!("{place}: {says}") }
    }

    pub fn full(&self) -> bool {
        matches!(self.p.lay(), "full" | "medium")
    }

    pub fn beside(&self, at: usize) -> bool {
        self.packed.beside() || self.item(at).is_some_and(BoxItem::has_more)
    }

    pub fn tools(&self, at: usize) -> Vec<&'static str> {
        const ALL: [&str; 12] = ["like", "zoom", "play", "rotate", "flip", "fill", "copy", "share", "download", "original", "info", "fullscreen"];
        let Some(item) = self.item(at) else { return Vec::new() };
        let lay = self.p.lay();
        let many = self.items.len() > 1;
        let fits = |name: &str| match name {
            "zoom" | "rotate" | "flip" | "fill" => item.zooms() && lay != "story",
            "play" => many,
            "info" => lay == "full" && self.beside(at),
            "download" | "original" => !item.file().is_empty(),
            _ => true,
        };
        let usual = |name: &str| match (name, lay) {
            ("zoom", "full") | ("play", "full" | "story") | ("info", _) => true,
            _ => self.p.has(name),
        };
        let given = self.p.tools.as_ref();
        ALL.into_iter().filter(|name| lay != "medium" && fits(name) && given.map_or_else(|| usual(name), |given| given.iter().any(|one| one == name))).collect()
    }

    pub fn album(&self, now: &Shown) -> Album {
        Album { at: now.at.min(self.items.len().saturating_sub(1)), liked: now.liked.clone(), ..Album::default() }
    }

    pub fn playing(&self, now: &Shown, mood: &Looking) -> bool {
        self.items.len() > 1 && self.inner.playing(&Looking { open: now.open, ..mood.clone() })
    }

    pub fn spot(&self, page: Point, mind: &Mind, now: &Shown) -> Option<Point> {
        let (space, fitted) = self.inner.fitted(&self.album(now), &mind.gallery);
        let mid = space.mid?;
        let at = ((page.0 - mid.0) / fitted.0.max(1.0) + 0.5, (page.1 - mid.1) / fitted.1.max(1.0) + 0.5);
        ((0.0..=1.0).contains(&at.0) && (0.0..=1.0).contains(&at.1)).then_some(at)
    }

    fn look(&self, mind: &mut Mind, now: &mut Shown, deed: Look, press: &Press, deeds: &mut Deeds<Shown>) {
        mind.gallery.open = now.open;
        let told = Engine::act(&self.inner, mind, &self.album(now), &Act::Gallery(deed), press);
        if let Some(album) = told.value {
            (now.at, now.liked) = (album.at, album.liked);
        }
        deeds.calls.extend(told.calls);
        deeds.later.extend(told.later);
        deeds.focus = told.focus.or_else(|| deeds.focus.take());
        deeds.tone = told.tone.or(deeds.tone);
        now.open = now.open && mind.gallery.open;
    }

    fn watch(&self, mind: &mut Mind, now: &mut Shown, deed: &Look, press: &Press, deeds: &mut Deeds<Shown>) {
        let zooms = self.item(now.at).is_some_and(BoxItem::zooms);
        let lay = self.p.lay();
        match deed {
            Look::Wheel | Look::Tap if lay == "medium" => now.open = false,
            Look::Out if !self.full() => {}
            Look::Tap if lay == "story" => {
                if mind.gallery.slid {
                    return;
                }
                let (space, _) = self.inner.fitted(&self.album(now), &mind.gallery);
                let left = space.mid.is_some_and(|mid| press.page.0 < mid.0 - space.room.0 * 0.17);
                if !left && now.at + 1 == self.items.len() {
                    now.open = false;
                    return;
                }
                let play = mind.gallery.play;
                self.look(mind, now, Look::Go(if left { -1 } else { 1 }), press, deeds);
                mind.gallery.play = play;
            }
            Look::Next if lay == "story" && now.at + 1 == self.items.len() => now.open = false,
            Look::Wheel | Look::Zoom(_) | Look::Tap | Look::Rotate | Look::Mirror | Look::Fill if !zooms => {}
            Look::Up if mind.gallery.pinch.is_some() && mind.gallery.seen.zoom < SNAP => {
                self.look(mind, now, Look::Up, press, deeds);
                self.look(mind, now, Look::Zoom(0), press, deeds);
            }
            deed => self.look(mind, now, deed.clone(), press, deeds),
        }
    }

    fn key(&self, mind: &mut Mind, now: &mut Shown, stage: bool, press: &Press, deeds: &mut Deeds<Shown>) {
        let tools = self.tools(now.at);
        let zooms = self.item(now.at).is_some_and(BoxItem::zooms) && !matches!(self.p.lay(), "medium" | "story");
        let plain = !press.command && !press.alt;
        match press.key.as_str() {
            "Escape" => now.open = false,
            "+" | "=" | "-" | "_" | "0" if zooms && plain => self.look(mind, now, Look::Key(stage), press, deeds),
            "r" | "R" if plain && tools.contains(&"rotate") => self.look(mind, now, Look::Rotate, press, deeds),
            "f" | "F" if plain && tools.contains(&"fullscreen") => self.own(mind, now, &Deed::Full, press, deeds),
            "i" | "I" if plain && tools.contains(&"info") => mind.gallery.info = !mind.gallery.info,
            "l" | "L" if plain && self.p.has("like") => self.look(mind, now, Look::Like(now.at), press, deeds),
            " " if stage && tools.contains(&"play") => self.look(mind, now, Look::Play, press, deeds),
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Home" | "End" if plain => self.look(mind, now, Look::Key(stage), press, deeds),
            _ => {}
        }
    }

    fn spin(&self, mind: &mut Mind, now: &Shown, part: &str, press: &Press) {
        let frames = self.item(now.at).map_or(0, |item| item.frames.len()) as f64;
        let mood = &mut mind.boxed;
        match part {
            "down" => mood.hold = (press.button == 0).then_some((press.page.0, mood.turn)),
            "move" => {
                if let Some((from, turn)) = mood.hold {
                    if press.buttons == 0 {
                        mood.hold = None;
                    } else {
                        mood.turn = turn + ((press.page.0 - from) / WHOLE_TURN * frames).round() as i64;
                    }
                }
            }
            "up" => mood.hold = None,
            _ => match press.key.as_str() {
                "ArrowRight" => mood.turn += 1,
                "ArrowLeft" => mood.turn -= 1,
                "Home" => mood.turn = 0,
                _ => {}
            },
        }
    }

    pub fn show(&self, now: &Shown) -> Option<Show> {
        let at = now.at.min(self.items.len().saturating_sub(1));
        let item = self.item(at).filter(|item| now.open && matches!(item.kind, BoxKind::Video | BoxKind::Sound))?;
        let base = Cast {
            house: format!("{} {at}", self.id),
            item: item.key().into(),
            color: self.p.look.color,
            src: item.source.clone(),
            label: item.told(),
            plays: true,
            ..Cast::default()
        };
        if item.kind == BoxKind::Sound {
            return Some(show(Cast { words: &["podcast", "plain"], ..base }));
        }
        let small = matches!(self.p.lay(), "mini" | "story" | "card" | "sheet");
        Some(show(Cast {
            poster: item.shot.src.clone(),
            subtitles: item.subtitles.clone(),
            ratio: Some(item.shot.size.unwrap_or((16.0, 9.0))),
            frame: if self.p.lay() == "mini" { "rounded-none" } else { "rounded-[.9rem]" },
            words: if small { &["plain", "minimal"] } else { &["plain"] },
            ..base
        }))
    }

    fn film(&self, mind: &mut Mind, now: &mut Shown, deed: &Playing, press: &Press, deeds: &mut Deeds<Shown>) {
        let Some(show) = self.show(now) else { return };
        let at = now.at;
        if show.leaves(mind, deed, press) {
            now.open = false;
        } else if *deed == Playing::Finish && (self.playing(now, &mind.gallery) || self.p.lay() == "story") {
            self.watch(mind, now, &Look::Next, press, deeds);
        }
        if now.open && now.at == at {
            show.act(mind, deed, press, deeds);
        }
    }

    fn chart(&self, mind: &mut Mind, now: &Shown, press: &Press) {
        if press.buttons != 1 {
            return;
        }
        let (space, fitted) = self.inner.fitted(&self.album(now), &mind.gallery);
        let seen = mind.gallery.seen;
        let tall = MAP * fitted.1 / fitted.0.max(1.0);
        let at = (press.offset.0 / MAP - 0.5, press.offset.1 / tall.max(1.0) - 0.5);
        mind.gallery.seen = math::limit(math::Seen { x: -at.0 * fitted.0 * seen.zoom, y: -at.1 * fitted.1 * seen.zoom, ..seen }, space.view, fitted);
    }

    fn own(&self, mind: &mut Mind, now: &mut Shown, deed: &Deed, press: &Press, deeds: &mut Deeds<Shown>) {
        let mood = &mut mind.boxed;
        match deed {
            Deed::Open(at) => {
                let again = now.open;
                if !again {
                    (mood.popped, mood.settled, mood.shutting) = (true, false, None);
                    let scroll = self.p.scrolled.as_ref().map_or((0.0, 0.0), |scrolled| scrolled());
                    mood.from = (press.page != (0.0, 0.0)).then_some((press.page.0 - scroll.0, press.page.1 - scroll.1));
                    mind.gallery.play = None;
                }
                mind.gallery.slid = false;
                now.open = true;
                let corner = mind.gallery.corner;
                self.look(mind, now, Look::Open(*at), press, deeds);
                if again {
                    mind.gallery.corner = corner;
                } else {
                    self.start(mind);
                }
            }
            Deed::Shut => now.open = false,
            Deed::Toggled => {
                if mood.popped && (mood.settled || !now.open) {
                    (mood.popped, mood.settled, now.open) = (false, false, false);
                } else {
                    (mood.popped, mood.settled, mood.sure) = (true, true, None);
                    if !now.open {
                        (now.open, mood.from) = (true, None);
                        self.start(mind);
                    }
                }
            }
            Deed::Gone(stamp) => mood.shutting = mood.shutting.filter(|known| known != stamp),
            Deed::Sure(stamp) => {
                if mood.sure == Some(*stamp) {
                    (mood.sure, mood.settled) = (None, now.open);
                }
            }
            Deed::Arrived => {
                deeds.focus = Some(format!("{}-stage", self.id));
                self.start(mind);
            }
            Deed::Round(end) => deeds.focus = Some(if *end { format!("{}-stage", self.id) } else { format!("{}-shut", self.id) }),
            Deed::Key(stage) => self.key(mind, now, *stage, press, deeds),
            Deed::Quiet => {
                if press.key == "Escape" {
                    now.open = false;
                }
            }
            Deed::Calm => mind.gallery.slid = false,
            Deed::Corner => self.look(mind, now, Look::Corner, press, deeds),
            Deed::Filled => mood.full = !mood.full,
            Deed::Point => {
                self.look(mind, now, Look::Move, press, deeds);
                let over = press.buttons == 0 && !mind.gallery.seen.near() && mind.gallery.turn == 0 && !mind.gallery.mirror;
                mind.boxed.lens = if over { self.spot(press.page, mind, now) } else { None };
            }
            Deed::Leave => mood.lens = None,
            Deed::Loaded(at) => {
                if !mood.ready.contains(at) {
                    mood.ready.push(*at);
                }
            }
            Deed::Retry(at) => {
                mood.tries = mood.tries.wrapping_add(1);
                mood.ready.retain(|ready| ready != at);
                mind.gallery.broken.retain(|broken| broken != at);
                mind.said = "Trying again".into();
            }
            Deed::Cut => mood.cut = press.value.parse::<f64>().ok().filter(|cut| cut.is_finite()).map(|cut| cut.clamp(0.0, 100.0)),
            Deed::Full => deeds.ask = Some(Ask::Box(Wish::Full(format!("{}-hall", self.id), !mood.full))),
            Deed::Unfold => mood.unfold = !mood.unfold,
            Deed::Share | Deed::Copy => {
                let url = self.item(now.at).map(|item| item.shot.link.clone().unwrap_or_else(|| if self.p.has("address") { String::new() } else { item.file().into() })).unwrap_or_default();
                let title = self.item(now.at).map(|item| item.says().to_string()).unwrap_or_default();
                deeds.ask = Some(Ask::Box(if *deed == Deed::Share { Wish::Share(title, url) } else { Wish::Copy(url) }));
            }
            Deed::Told(say) => {
                let stamp = mood.next();
                mood.say = Some((say, stamp));
                mind.said = (*say).into();
                deeds.later.push((TOLD, act(Deed::Hush(stamp))));
            }
            Deed::Hush(stamp) => mood.say = mood.say.filter(|say| say.1 != *stamp),
            Deed::Spin(part) => self.spin(mind, now, part, press),
            Deed::Map => self.chart(mind, now, press),
        }
    }

    fn start(&self, mind: &mut Mind) {
        let wide = self.p.screen.is_some_and(|(wide, _)| wide >= 900.0);
        mind.gallery.info = wide && self.p.has("info");
        mind.gallery.fill = self.p.lay() == "story";
        mind.boxed.fresh();
    }

    fn wake(&self, mind: &mut Mind, now: &mut Shown, act_: &Act, deeds: &mut Deeds<Shown>) {
        let inside = matches!(act_, Act::Box(Deed::Corner | Deed::Key(_) | Deed::Quiet) | Act::Gallery(Look::Down));
        if now.open || !inside || mind.boxed.shutting.is_some() {
            return;
        }
        let stamp = mind.boxed.next();
        now.open = true;
        (mind.boxed.popped, mind.boxed.settled, mind.boxed.sure) = (true, false, Some(stamp));
        self.start(mind);
        deeds.later.push((SURE, act(Deed::Sure(stamp))));
    }

    fn tell(&self, mind: &mut Mind, before: &Shown, now: &Shown, deeds: &mut Deeds<Shown>) {
        let at = now.at;
        if now.at != before.at {
            mind.boxed.fresh();
        }
        if now.open && !before.open {
            mind.said = self.name(at);
            if let Some(open) = self.p.onopen.clone() {
                deeds.call(move || open(at));
            }
        } else if now.open && now.at != before.at {
            mind.said = self.name(at);
            if let Some(change) = self.p.onchange.clone() {
                deeds.call(move || change(at));
            }
        }
        if !now.open && before.open {
            let stamp = mind.boxed.next();
            mind.boxed.shutting = Some(stamp);
            deeds.later.push((CLOSING, act(Deed::Gone(stamp))));
            if mind.boxed.full {
                deeds.ask = Some(Ask::Box(Wish::Full(String::new(), false)));
            }
            if !mind.boxed.popped {
                let shown = self.p.trigger_shown(self.packed.own());
                deeds.focus = self.p.focus_back.clone().or_else(|| shown.then(|| format!("{}-thumb", self.id)));
            }
            if let Some(close) = self.p.onclose.clone() {
                deeds.call(move || close());
            }
        }
    }
}

impl Lightbox<()> {
    fn trigger_shown(&self, own: bool) -> bool {
        !own && self.look_name() != "hidden"
    }
}

impl Engine for Kit {
    type Value = Shown;

    fn act(&self, mind: &mut Mind, value: &Shown, act: &Act, press: &Press) -> Deeds<Shown> {
        let mut deeds = Deeds::default();
        let mut now = value.clone();
        now.at = now.at.min(self.items.len().saturating_sub(1));
        self.wake(mind, &mut now, act, &mut deeds);
        match act {
            Act::Box(deed) => self.own(mind, &mut now, deed, press, &mut deeds),
            Act::Gallery(deed) => self.watch(mind, &mut now, deed, press, &mut deeds),
            Act::Film(deed) => self.film(mind, &mut now, deed, press, &mut deeds),
            _ => {}
        }
        if value.open && !now.open {
            let mut rest = now.clone();
            self.look(mind, &mut rest, Look::Shut, press, &mut deeds);
        }
        self.tell(mind, value, &now, &mut deeds);
        seated(mind, self.show(&now));
        deeds.value = Some(now);
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Shown, slots: Slots<N>) -> Part<N> {
        view::root(self, mind, value, self.packed.open(slots))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        None
    }

    fn save(&self, _: &Mind, _: &Shown) -> String {
        String::new()
    }

    fn load(&self, _: &mut Mind, _: &str) -> Shown {
        Shown::default()
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }

    fn waits(&self, mind: &Mind, value: &Shown) -> bool {
        self.show(value).is_some_and(|show| show.waits(mind))
    }
}
