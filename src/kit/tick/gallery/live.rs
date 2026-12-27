use super::math::{self, Point, Seen, View};
use super::view::{act, icon};
use super::{place, view, Extra, Gallery, Packed, Pictured};
use crate::icons;
use crate::kit::film::guest::{seated, Cast, Show};
use crate::kit::film::Deed as Playing;
use crate::kit::short_hash;
use crate::kit::tick::{button, part, plural, Act, Deeds, Engine, Mind, Part, Press, Slots};

const REGRET: u32 = 6000;
const CALM: u32 = 700;
const TWICE: u32 = 270;
const TOLD: u32 = 1200;
const FLIGHT: u32 = 520;
const LEAVE: f64 = 110.0;
const TOP: f64 = 62.4;
const PANEL: f64 = 336.0;
pub const LIKED: &str = "\u{2665}";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Album {
    pub at: usize,
    pub chosen: Vec<String>,
    pub order: Vec<String>,
    pub tag: String,
    pub liked: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Open(usize),
    Shut,
    Again,
    Toggled,
    Go(i64),
    Jump(usize),
    Next,
    Key(bool),
    Down,
    Finger,
    Touch,
    Move,
    Up,
    Cancel,
    Corner,
    Middle,
    Wheel,
    Rest(u32),
    Tap,
    Single(u32),
    Out,
    Calm,
    Zoom(i8),
    Play,
    All,
    Info,
    Rotate,
    Mirror,
    Fill,
    Full,
    Filled,
    Pair,
    Both,
    Share,
    Hush(u32),
    Broken(usize),
    Like(usize),
    Pick(usize),
    Everything,
    Nothing,
    Tag(String),
    Seek,
    SeekKey,
    Wipe,
    Sort(usize),
    More,
    Near,
    Kill(usize),
    KillAll,
    Undo,
    Forget(u32),
    Cover(usize),
    Grab(usize),
    Start,
    Edge,
    Drag,
    Drop,
    Abort,
    Step(usize),
    Settle,
    Ask(String),
    Retry,
    Cut,
    Deck(&'static str),
    Throw(bool),
    DeckKey,
    Landed(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Side,
    Down,
    Pan,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub room: Point,
    pub view: View,
    pub mid: Option<Point>,
}

impl Space {
    fn center(&self, page: Point) -> Point {
        self.mid.map_or((0.0, 0.0), |mid| (page.0 - mid.0, page.1 - mid.1))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    pub from: Point,
    pub last: Point,
    pub step: Point,
    pub axis: Option<Axis>,
    pub seen: Seen,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pinch {
    pub from: (Point, Point),
    pub now: (Point, Point),
    pub seen: Seen,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub at: usize,
    pub to: usize,
    pub from: Point,
    pub now: Point,
    pub rect: (f64, f64, f64, f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub at: usize,
    pub turn: u32,
    pub right: bool,
    pub from: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub open: bool,
    pub settled: bool,
    pub shut: bool,
    pub spin: i64,
    pub left: Option<i64>,
    pub seen: Seen,
    pub hold: Option<Hold>,
    pub pinch: Option<Pinch>,
    pub pull: Point,
    pub slid: bool,
    pub touch: bool,
    pub corner: Option<Point>,
    pub mid: Option<Point>,
    pub turn: i32,
    pub mirror: bool,
    pub fill: bool,
    pub info: bool,
    pub all: bool,
    pub quiet: bool,
    pub full: bool,
    pub play: Option<bool>,
    pub beat: u32,
    pub pair: Option<usize>,
    pub broken: Vec<usize>,
    pub tapped: Option<u32>,
    pub rolling: Option<u32>,
    pub say: Option<(String, u32)>,
    pub stamp: u32,
    pub query: String,
    pub sort: usize,
    pub more: usize,
    pub asked: Option<usize>,
    pub last: Option<usize>,
    pub grab: Option<(usize, Point)>,
    pub drag: Option<Drag>,
    pub land: Option<usize>,
    pub grip: Option<usize>,
    pub start: Option<Point>,
    pub edge: Option<Point>,
    pub gone: Vec<String>,
    pub undo: Option<(Vec<String>, u32)>,
    pub cut: Option<f64>,
    pub flown: Vec<Flight>,
    pub dom: Vec<usize>,
    pub cover: Option<String>,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    fn fresh(&mut self) {
        self.seen = Seen::default();
        self.turn = 0;
        self.mirror = false;
        self.hold = None;
        self.pinch = None;
        self.pull = (0.0, 0.0);
        self.beat = self.beat.wrapping_add(1);
    }

    fn tell(&mut self, text: String, deeds: &mut Deeds<Album>) {
        let stamp = self.next();
        self.say = Some((text, stamp));
        deeds.later.push((TOLD, act(Deed::Hush(stamp))));
    }
}

pub struct Kit {
    pub p: Gallery<()>,
    pub id: String,
    pub keys: Vec<String>,
    pub lay: Option<Space>,
    packed: Packed,
    plain: bool,
}

pub(crate) struct Eye<'a> {
    pub id: &'a str,
    pub keys: &'a [String],
    pub album: &'a Album,
    pub mood: &'a Mood,
    pub shown: &'a [usize],
    pub run: &'a [usize],
    pub rest: usize,
    pub said: &'a str,
    pub play: bool,
    pub film: Option<(&'a Show, &'a Mind)>,
}

impl Kit {
    pub fn new<N>(p: Gallery<N>, uid: &str) -> (Kit, Slots<N>) {
        let plain = p.is_plain();
        let (p, extra) = p.split();
        let (packed, slots) = Packed::pack(extra);
        let keys = p.images.as_ref().map(super::GalleryShots::keys).unwrap_or_default();
        let id = p.look.id_with("gallery", uid);
        (Kit { p, id, keys, lay: None, packed, plain }, slots)
    }

    fn pops(&self) -> bool {
        !matches!(self.p.lay(), "inline" | "story")
    }

    fn round(&self) -> bool {
        !self.p.has("ends") && self.p.lay() != "story"
    }

    fn place_of(&self, key: &str) -> Option<usize> {
        self.keys.iter().position(|known| known == key)
    }

    fn busy(&self, album: &Album, mood: &Mood) -> bool {
        !album.tag.is_empty() || !mood.query.trim().is_empty()
    }

    fn fits(&self, at: usize, album: &Album, mood: &Mood) -> bool {
        let item = &self.p.items()[at];
        let tag = match album.tag.as_str() {
            "" => true,
            LIKED => album.liked.contains(&self.keys[at]),
            tag => item.tags.iter().any(|known| known == tag),
        };
        let words: Vec<String> = mood.query.to_lowercase().split_whitespace().map(Into::into).collect();
        tag && !mood.gone.contains(&self.keys[at]) && item.finds(&words)
    }

    fn arranged(&self, base: Vec<usize>, album: &Album, mood: &Mood) -> Vec<usize> {
        let mut all: Vec<usize> = base.into_iter().filter(|at| self.fits(*at, album, mood)).collect();
        if !album.order.is_empty() {
            let spot = |at: usize| album.order.iter().position(|key| *key == self.keys[at]).unwrap_or(album.order.len() + at);
            all.sort_by_key(|at| spot(*at));
        }
        let items = self.p.items();
        match mood.sort {
            1 => all.sort_by(|a, b| items[*b].date.cmp(&items[*a].date)),
            2 => all.sort_by_key(|at| items[*at].title.clone().unwrap_or_default().to_lowercase()),
            3 => all.sort_by_key(|at| std::cmp::Reverse(items[*at].likes.unwrap_or(0) + u32::from(album.liked.contains(&self.keys[*at])))),
            _ => {}
        }
        if let Some(drag) = mood.drag {
            if let Some(from) = all.iter().position(|at| *at == drag.at) {
                let held = all.remove(from);
                all.insert(drag.to.min(all.len()), held);
            }
        }
        all
    }

    pub fn run(&self, album: &Album, mood: &Mood) -> Vec<usize> {
        self.arranged((0..self.keys.len()).collect(), album, mood)
    }

    fn most(&self, mood: &Mood) -> Option<usize> {
        super::above(self.p.more, 1.0).map(|step| step as usize * (mood.more + 1))
    }

    pub fn shown(&self, album: &Album, mood: &Mood) -> (Vec<usize>, usize) {
        let paged = !self.busy(album, mood) && self.p.window.is_some_and(|(from, to)| to - from < self.keys.len());
        let mut all = if paged { self.arranged(self.p.all(), album, mood) } else { self.run(album, mood) };
        let rest = self.most(mood).map_or(0, |most| all.len().saturating_sub(most));
        all.truncate(all.len() - rest);
        (all, rest)
    }

    pub fn space(&self, album: &Album, mood: &Mood) -> Space {
        if let Some(lay) = self.lay {
            return Space { mid: mood.corner.zip(lay.mid).map(|(corner, mid)| (corner.0 + mid.0, corner.1 + mid.1)), ..lay };
        }
        let (wide, tall) = self.p.screen.unwrap_or((1200.0, 800.0));
        if !self.pops() {
            let room = match (mood.corner, mood.mid) {
                (Some(corner), Some(mid)) => ((mid.0 - corner.0) * 2.0, (mid.1 - corner.1) * 2.0),
                _ => (wide.min(900.0), tall.min(600.0)),
            };
            return Space { room, view: View::even(room), mid: mood.mid };
        }
        let small = wide < 640.0;
        let details = mood.info && self.p.items().get(album.at).is_some_and(Pictured::has_details) && super::viewer::tools(&self.p, true).contains(&"info");
        let side = if small { 8.0 } else { 76.8 };
        let right = if details && !small { PANEL } else { 0.0 };
        let under = if details && small { tall * 0.58 } else { 0.0 };
        let low = if under > 0.0 {
            under
        } else if super::viewer::striped(&self.p) {
            121.6
        } else {
            80.0
        };
        let room = ((wide - side * 2.0 - right).max(1.0), (tall - TOP - low).max(1.0));
        let mid = (side + room.0 / 2.0, TOP + room.1 / 2.0);
        let view = View { left: mid.0, right: wide - right - mid.0, top: mid.1, bottom: tall - under - mid.1 };
        Space { room, view, mid: mood.corner.map(|corner| (corner.0 + mid.0, corner.1 + mid.1)) }
    }

    pub fn fitted(&self, album: &Album, mood: &Mood) -> (Space, Point) {
        let space = self.space(album, mood);
        let size = self.p.items().get(album.at).and_then(|item| item.size);
        let turned = mood.turn % 2 != 0;
        let fitted = math::fit(space.room, size, turned, mood.fill);
        let most = size.map_or(f64::INFINITY, |(wide, tall)| super::viewer::GROW * if turned { tall } else { wide });
        (space, if mood.fill || fitted.0 <= most { fitted } else { (most, fitted.1 * most / fitted.0) })
    }

    fn spot(&self, run: &[usize], album: &Album) -> usize {
        run.iter().position(|at| *at == album.at).unwrap_or(0)
    }

    fn move_to(&self, mind: &mut Mind, album: &mut Album, at: usize, (spin, left): (i64, Option<i64>), deeds: &mut Deeds<Album>) {
        let mood = &mut mind.gallery;
        album.at = at;
        mood.fresh();
        mood.spin = spin;
        mood.left = left;
        if let Some(open) = self.p.onopen.clone() {
            deeds.call(move || open(at));
        }
    }

    fn go(&self, mind: &mut Mind, album: &mut Album, by: i64, deeds: &mut Deeds<Album>) -> bool {
        let run = self.run(album, &mind.gallery);
        let spot = self.spot(&run, album);
        let place = placed(mind.gallery.spin, spot, run.len());
        let Some(to) = math::step(spot, by, run.len(), self.round()) else {
            return false;
        };
        self.move_to(mind, album, run[to], (place + by, None), deeds);
        true
    }

    fn jump(&self, mind: &mut Mind, album: &mut Album, spot: usize, deeds: &mut Deeds<Album>) {
        let run = self.run(album, &mind.gallery);
        let here = self.spot(&run, album);
        let Some(at) = run.get(spot).copied().filter(|_| spot != here) else { return };
        let place = placed(mind.gallery.spin, here, run.len());
        let near = place + spot as i64 - here as i64;
        let left = ((near - place).abs() > 1).then_some(place);
        self.move_to(mind, album, at, (near, left), deeds);
    }

    fn zoom(&self, mood: &mut Mood, album: &Album, zoom: f64, at: Point, deeds: &mut Deeds<Album>) {
        if mood.pair.is_some() {
            return;
        }
        let (space, fitted) = self.fitted(album, mood);
        let zoom = if zoom < 1.03 { 1.0 } else { zoom };
        let before = mood.seen;
        mood.seen = math::zoom_at(mood.seen, zoom, at, space.view, fitted);
        if (before.zoom - mood.seen.zoom).abs() > 0.001 {
            mood.tell(format!("{}%", mood.seen.percent()), deeds);
        }
    }

    fn close(&self, mood: &mut Mood, deeds: &mut Deeds<Album>) {
        mood.open = false;
        mood.shut = true;
        mood.pair = None;
        mood.all = false;
        deeds.later.push((40, act(Deed::Again)));
    }

    fn release(&self, mind: &mut Mind, album: &mut Album, press: &Press, deeds: &mut Deeds<Album>) {
        let (Space { room, view, .. }, fitted) = self.fitted(album, &mind.gallery);
        let mood = &mut mind.gallery;
        if mood.pinch.take().is_some() {
            mood.hold = None;
            mood.pull = (0.0, 0.0);
            deeds.later.push((0, act(Deed::Calm)));
            return;
        }
        let Some(hold) = mood.hold.take() else { return };
        let pull = (press.page.0 - hold.from.0, press.page.1 - hold.from.1);
        let last = (press.page.0 - hold.last.0, press.page.1 - hold.last.1);
        let step = if last.0.abs() + last.1.abs() > 1.0 { last } else { hold.step };
        let axis = hold.axis.or_else(|| axis_of(pull, hold.seen.near(), self.pops()));
        mood.pull = (0.0, 0.0);
        if axis.is_some() {
            mood.slid = true;
            deeds.later.push((0, act(Deed::Calm)));
        }
        match axis {
            Some(Axis::Pan) => mood.seen = math::glide(math::pan(hold.seen, pull, view, fitted), step, view, fitted),
            Some(Axis::Down) => {
                let quick = step.1.abs() > 14.0 && pull.1.abs() > 40.0 && step.1.signum() == pull.1.signum();
                if pull.1.abs() > LEAVE || quick {
                    self.close(mood, deeds);
                }
            }
            Some(Axis::Side) => {
                let way = math::swipe(pull.0, step.0, room.0);
                if way != 0 && mood.pair.is_none() {
                    self.go(mind, album, i64::from(way), deeds);
                }
            }
            None => {}
        }
    }

    fn follow(&self, mood: &mut Mood, album: &Album, press: &Press) {
        let page = press.page;
        if let Some(pinch) = &mut mood.pinch {
            if math::apart(page, pinch.now.1) <= math::apart(page, pinch.now.0) {
                pinch.now.1 = page;
            } else {
                pinch.now.0 = page;
            }
            self.spread(mood, album);
            return;
        }
        let Some(mut hold) = mood.hold else { return };
        if press.buttons == 0 {
            mood.hold = None;
            mood.pull = (0.0, 0.0);
            let (space, fitted) = self.fitted(album, mood);
            mood.seen = math::limit(mood.seen, space.view, fitted);
            return;
        }
        let pull = (page.0 - hold.from.0, page.1 - hold.from.1);
        hold.step = (page.0 - hold.last.0, page.1 - hold.last.1);
        hold.last = page;
        hold.axis = hold.axis.or_else(|| axis_of(pull, hold.seen.near(), self.pops()));
        mood.hold = Some(hold);
        let (space, fitted) = self.fitted(album, mood);
        match hold.axis {
            Some(Axis::Pan) => mood.seen = math::pan(hold.seen, pull, space.view, fitted),
            Some(Axis::Down) => mood.pull = pull,
            Some(Axis::Side) => {
                let run = self.run(album, mood);
                let edge = mood.pair.is_some() || math::step(self.spot(&run, album), if pull.0 < 0.0 { 1 } else { -1 }, run.len(), self.round()).is_none();
                mood.pull = (if edge { math::rubber(pull.0, (0.0, 0.0)) } else { pull.0 }, 0.0);
            }
            None => {}
        }
        mood.slid |= hold.axis.is_some();
    }

    fn spread(&self, mood: &mut Mood, album: &Album) {
        if let Some(pinch) = mood.pinch {
            let (space, fitted) = self.fitted(album, mood);
            let near = |point: Point| space.center(point);
            mood.seen = math::pinch(pinch.seen, (near(pinch.from.0), near(pinch.from.1)), (near(pinch.now.0), near(pinch.now.1)), space.view, fitted);
            mood.slid = true;
        }
    }

    fn tap(&self, mood: &mut Mood, album: &Album, press: &Press, deeds: &mut Deeds<Album>) {
        if mood.slid {
            return;
        }
        if mood.tapped.take().is_some() {
            let (space, fitted) = self.fitted(album, mood);
            let zoom = math::twice(mood.seen, space.view, self.p.items().get(album.at).and_then(|item| item.size), fitted);
            let at = space.center(press.page);
            self.zoom(mood, album, zoom, at, deeds);
        } else {
            let stamp = mood.next();
            mood.tapped = Some(stamp);
            deeds.later.push((TWICE, act(Deed::Single(stamp))));
        }
    }

    fn key(&self, mind: &mut Mind, album: &mut Album, stage: bool, press: &Press, deeds: &mut Deeds<Album>) {
        let pops = self.pops();
        let many = self.run(album, &mind.gallery).len();
        let film = self.p.items().get(album.at).is_some_and(|item| item.video.is_some());
        let slide = |mood: &mut Mood, x: f64, y: f64| {
            let (space, fitted) = self.fitted(album, mood);
            let by = math::pan(mood.seen, (x, y), space.view, fitted);
            mood.seen = math::limit(by, space.view, fitted);
        };
        let near = mind.gallery.seen.near();
        match press.key.as_str() {
            "ArrowLeft" if near => slide(&mut mind.gallery, 90.0, 0.0),
            "ArrowRight" if near => slide(&mut mind.gallery, -90.0, 0.0),
            "ArrowUp" if near && pops => slide(&mut mind.gallery, 0.0, 90.0),
            "ArrowDown" if near && pops => slide(&mut mind.gallery, 0.0, -90.0),
            "ArrowRight" => {
                self.go(mind, album, 1, deeds);
            }
            "ArrowLeft" => {
                self.go(mind, album, -1, deeds);
            }
            "PageDown" if pops => {
                self.go(mind, album, 1, deeds);
            }
            "PageUp" if pops => {
                self.go(mind, album, -1, deeds);
            }
            "Home" if pops => self.jump(mind, album, 0, deeds),
            "End" if pops => self.jump(mind, album, many.saturating_sub(1), deeds),
            "Escape" if self.pops() => {
                mind.gallery.open = false;
                mind.gallery.all = false;
                mind.gallery.pair = None;
                mind.gallery.fresh();
            }
            _ if press.command || press.alt => {}
            "+" | "=" => self.act_on(mind, album, &Deed::Zoom(1), press, deeds),
            "-" | "_" => self.act_on(mind, album, &Deed::Zoom(-1), press, deeds),
            "0" => self.act_on(mind, album, &Deed::Zoom(0), press, deeds),
            " " if stage && pops && many > 1 && !film => self.act_on(mind, album, &Deed::Play, press, deeds),
            "f" | "F" => self.act_on(mind, album, if self.pops() { &Deed::Fill } else { &Deed::Full }, press, deeds),
            "i" | "I" if self.p.items().get(album.at).is_some_and(Pictured::has_details) => mind.gallery.info = !mind.gallery.info,
            "g" | "G" if pops && many > 1 => self.act_on(mind, album, &Deed::All, press, deeds),
            "r" | "R" if super::viewer::tools(&self.p, self.pops()).contains(&"rotate") => self.act_on(mind, album, &Deed::Rotate, press, deeds),
            "l" | "L" if self.p.has("like") => self.act_on(mind, album, &Deed::Like(album.at), press, deeds),
            _ => {}
        }
    }

    fn kill(&self, mind: &mut Mind, album: &mut Album, keys: Vec<String>, deeds: &mut Deeds<Album>) {
        if keys.is_empty() {
            return;
        }
        let before = mind.gallery.undo.take();
        if let (Some((old, _)), Some(tell)) = (before, self.p.ondelete.clone()) {
            deeds.call(move || tell(old));
        }
        let stamp = mind.gallery.next();
        album.chosen.retain(|key| !keys.contains(key));
        mind.gallery.gone.extend(keys.iter().cloned());
        mind.said = format!("{} deleted", plural(keys.len(), "picture", "pictures"));
        mind.gallery.undo = Some((keys, stamp));
        deeds.later.push((REGRET, act(Deed::Forget(stamp))));
    }

    fn told_choice(&self, mind: &mut Mind, album: &Album, deeds: &mut Deeds<Album>) {
        mind.said = format!("{} chosen", album.chosen.len());
        if let Some(tell) = self.p.onselect.clone() {
            let chosen = album.chosen.clone();
            deeds.call(move || tell(chosen));
        }
    }

    fn pick(&self, mind: &mut Mind, album: &mut Album, at: usize, press: &Press, deeds: &mut Deeds<Album>) {
        let (shown, _) = self.shown(album, &mind.gallery);
        let on = !album.chosen.contains(&self.keys[at]);
        let ends = mind.gallery.last.filter(|_| press.shift).and_then(|last| Some((shown.iter().position(|one| *one == last)?, shown.iter().position(|one| *one == at)?)));
        let keys: Vec<String> = match ends {
            Some((a, b)) => shown[a.min(b)..=a.max(b)].iter().map(|at| self.keys[*at].clone()).collect(),
            None => vec![self.keys[at].clone()],
        };
        album.chosen.retain(|key| !keys.contains(key));
        if on {
            album.chosen.extend(keys);
        }
        mind.gallery.last = Some(at);
        self.told_choice(mind, album, deeds);
    }

    fn count_said(&self, mind: &mut Mind, album: &Album, deeds: &mut Deeds<Album>) {
        mind.gallery.more = 0;
        mind.said = plural(self.run(album, &mind.gallery).len(), "picture", "pictures");
        deeds.later.push((CALM, act(Deed::Settle)));
    }

    fn sheet_wide(&self, album: &Album, mood: &Mood) -> Option<(Vec<usize>, place::Sheet, f64)> {
        let wide = mood.edge?.0 - mood.start?.0;
        let (shown, _) = self.shown(album, &Mood { drag: None, ..mood.clone() });
        let sheet = place::sheet_at(&self.p.sheets(&shown), wide)?.clone();
        (wide > 1.0).then_some((shown, sheet, wide))
    }

    fn drag(&self, mood: &mut Mood, album: &Album, press: &Press) {
        let Some((at, from)) = mood.grab else { return };
        if press.buttons == 0 {
            mood.grab = None;
            mood.drag = None;
            return;
        }
        if mood.drag.is_none() && math::apart(from, press.page) < math::SLIP {
            return;
        }
        let (Some((shown, sheet, wide)), Some(corner)) = (self.sheet_wide(album, mood), mood.start) else { return };
        let Some(spot) = shown.iter().position(|one| *one == at) else { return };
        let to = place::nearest(&sheet, wide, (press.page.0 - corner.0, press.page.1 - corner.1)).unwrap_or(spot);
        let rect = sheet.rects[spot];
        mood.slid = true;
        mood.drag = Some(Drag { at, to, from, now: press.page, rect: (rect.x.at(wide), rect.y.at(wide), rect.w.at(wide), rect.h.at(wide)) });
    }

    fn reorder(&self, mind: &mut Mind, album: &mut Album, shown: Vec<usize>, at: usize, deeds: &mut Deeds<Album>) {
        let mut order: Vec<String> = shown.iter().map(|at| self.keys[*at].clone()).collect();
        let place = shown.iter().position(|one| *one == at).unwrap_or(0) + 1;
        let whole = self.run(album, &Mood::default());
        order.extend(whole.into_iter().filter(|at| !shown.contains(at)).map(|at| self.keys[at].clone()));
        mind.said = format!("Moved to place {place} of {}", shown.len());
        album.order = order.clone();
        if let Some(tell) = self.p.onorder.clone() {
            deeds.call(move || tell(order));
        }
        deeds.later.push((CALM, act(Deed::Settle)));
    }

    fn throw(&self, mind: &mut Mind, album: &mut Album, right: bool, from: f64, deeds: &mut Deeds<Album>) {
        let at = album.at;
        let run = self.run(album, &mind.gallery);
        let at = if run.contains(&at) { at } else { run.first().copied().unwrap_or(0) };
        if !self.go(mind, album, 1, deeds) {
            return;
        }
        let turn = mind.gallery.next();
        mind.gallery.flown.push(Flight { at, turn, right, from });
        deeds.later.push((FLIGHT, act(Deed::Landed(turn))));
    }

    fn deck(&self, mind: &mut Mind, album: &mut Album, part: &str, press: &Press, deeds: &mut Deeds<Album>) {
        let mood = &mut mind.gallery;
        match part {
            "down" => {
                if press.button == 0 {
                    mood.slid = false;
                    mood.hold = Some(Hold { from: press.page, last: press.page, step: (0.0, 0.0), axis: None, seen: Seen::default() });
                }
            }
            "move" | "up" => {
                let Some(mut hold) = mood.hold else { return };
                let pull = press.page.0 - hold.from.0;
                let last = press.page.0 - hold.last.0;
                let up = part == "up";
                if up || press.buttons == 0 {
                    mood.hold = None;
                    mood.pull = (0.0, 0.0);
                    let step = if last.abs() > 1.0 { last } else { hold.step.0 };
                    if pull.abs() > math::SLIP {
                        mood.slid = true;
                        deeds.later.push((0, act(Deed::Calm)));
                    }
                    if math::swipe(pull, step, 360.0) != 0 {
                        self.throw(mind, album, pull > 0.0, pull, deeds);
                    }
                } else {
                    hold.step = (last, 0.0);
                    hold.last = press.page;
                    mood.hold = Some(hold);
                    if pull.abs() > math::SLIP || mood.pull.0 != 0.0 {
                        mood.pull = (pull, 0.0);
                        mood.slid = true;
                    }
                }
            }
            _ => {
                mood.hold = None;
                mood.pull = (0.0, 0.0);
                mood.slid = false;
            }
        }
    }

    fn act_on(&self, mind: &mut Mind, album: &mut Album, deed: &Deed, press: &Press, deeds: &mut Deeds<Album>) {
        let playing = self.playing(&mind.gallery);
        let mood = &mut mind.gallery;
        match deed {
            Deed::Open(at) => {
                if mood.slid || mood.drag.is_some() {
                    return;
                }
                let run = self.run(album, mood);
                let spot = run.iter().position(|one| one == at).unwrap_or(0);
                (mood.open, mood.settled, mood.quiet, mood.all, mood.pair) = (true, false, false, false, None);
                (mood.corner, mood.mid) = (None, None);
                if let Some(at) = run.get(spot).copied() {
                    self.move_to(mind, album, at, (spot as i64, None), deeds);
                }
            }
            Deed::Shut => {
                (mood.open, mood.all, mood.pair) = (false, false, None);
                mood.fresh();
            }
            Deed::Again => {
                mood.shut = false;
                mood.fresh();
            }
            Deed::Toggled => {
                if mood.settled {
                    (mood.open, mood.settled, mood.all, mood.pair) = (false, false, false, None);
                    mood.fresh();
                } else {
                    mood.settled = true;
                }
            }
            Deed::Go(by) => {
                mood.play = if playing { Some(false) } else { mood.play };
                let story = self.p.lay() == "story";
                if !self.go(mind, album, *by, deeds) && !story {
                    mind.said = if *by > 0 { "That was the last picture" } else { "That is the first picture" }.into();
                }
                if story {
                    mind.gallery.play = None;
                }
            }
            Deed::Jump(spot) => {
                if std::mem::take(&mut mood.all) {
                    deeds.focus = Some(format!("{}-stage", self.id));
                }
                self.jump(mind, album, *spot, deeds);
            }
            Deed::Next => {
                if !self.go(mind, album, 1, deeds) {
                    mind.gallery.play = Some(false);
                }
            }
            Deed::Key(stage) => self.key(mind, album, *stage, press, deeds),
            Deed::Down => {
                if press.button != 0 {
                    return;
                }
                match mood.hold.filter(|hold| mood.touch && math::apart(hold.last, press.page) > 24.0) {
                    Some(hold) => {
                        let both = (hold.last, press.page);
                        mood.pull = (0.0, 0.0);
                        mood.pinch = Some(Pinch { from: both, now: both, seen: mood.seen });
                    }
                    None => {
                        (mood.slid, mood.touch, mood.pinch) = (false, false, None);
                        mood.hold = Some(Hold { from: press.page, last: press.page, step: (0.0, 0.0), axis: None, seen: mood.seen });
                    }
                }
            }
            Deed::Finger => mood.touch = true,
            Deed::Touch => {
                if let Some(pinch) = &mut mood.pinch {
                    pinch.now.0 = press.page;
                    self.spread(mood, album);
                }
            }
            Deed::Move => self.follow(mood, album, press),
            Deed::Up => self.release(mind, album, press, deeds),
            Deed::Cancel => {
                (mood.hold, mood.pinch, mood.pull) = (None, None, (0.0, 0.0));
                let (space, fitted) = self.fitted(album, mood);
                mood.seen = math::limit(mood.seen, space.view, fitted);
            }
            Deed::Corner => mood.corner = Some((press.page.0 - press.offset.0, press.page.1 - press.offset.1)),
            Deed::Middle => mood.mid = Some((press.page.0 - press.offset.0, press.page.1 - press.offset.1)),
            Deed::Wheel => {
                if self.pops() && !press.command && press.delta != 0.0 {
                    let at = self.space(album, mood).center(press.page);
                    self.zoom(mood, album, mood.seen.zoom * math::roll(press.delta), at, deeds);
                    let stamp = mood.next();
                    mood.rolling = Some(stamp);
                    deeds.later.push((160, act(Deed::Rest(stamp))));
                }
            }
            Deed::Rest(stamp) => mood.rolling = mood.rolling.filter(|known| known != stamp),
            Deed::Tap => self.tap(mood, album, press, deeds),
            Deed::Single(stamp) => {
                if mood.tapped == Some(*stamp) {
                    mood.tapped = None;
                    if self.pops() && !mood.seen.near() {
                        mood.quiet = !mood.quiet;
                    }
                }
            }
            Deed::Out => {
                if !mood.slid && self.pops() && !mood.seen.near() && mood.pair.is_none() {
                    self.close(mood, deeds);
                }
            }
            Deed::Calm => mood.slid = false,
            Deed::Zoom(way) => {
                let zoom = match way {
                    0 => 1.0,
                    1 => mood.seen.zoom * math::STEP,
                    _ => mood.seen.zoom / math::STEP,
                };
                self.zoom(mood, album, zoom, (0.0, 0.0), deeds);
                mind.said = format!("Zoom {}%", mind.gallery.seen.percent());
            }
            Deed::Play => {
                mood.play = Some(!playing);
                mood.beat = mood.beat.wrapping_add(1);
                mind.said = if playing { "Slideshow paused" } else { "Slideshow playing" }.into();
            }
            Deed::All => {
                mood.all = !mood.all;
                deeds.focus = Some(format!("{}-{}", self.id, if mood.all { "all" } else { "stage" }));
            }
            Deed::Info => mood.info = !mood.info,
            Deed::Rotate => {
                mood.seen = Seen::default();
                mood.turn += 1;
            }
            Deed::Mirror => mood.mirror = !mood.mirror,
            Deed::Fill => {
                mood.seen = Seen::default();
                mood.fill = !mood.fill;
                mood.tell(if mood.fill { "Fill" } else { "Fit" }.into(), deeds);
            }
            Deed::Full => {
                if let Some(hands) = self.p.hands.clone() {
                    let (id, on) = (format!("{}-box", self.id), !mood.full);
                    deeds.call(move || (hands.full)(id, on));
                }
            }
            Deed::Filled => {
                mood.full = !mood.full;
                (mood.corner, mood.mid, mood.seen) = (None, None, Seen::default());
            }
            Deed::Pair => {
                let run = self.run(album, mood);
                let next = math::step(self.spot(&run, album), 1, run.len(), true).and_then(|spot| run.get(spot).copied());
                mood.pair = if mood.pair.is_some() { None } else { next };
                mood.fresh();
            }
            Deed::Both => {
                let picked: Vec<usize> = album.chosen.iter().filter_map(|key| self.place_of(key)).collect();
                if let [first, second, ..] = picked[..] {
                    self.act_on(mind, album, &Deed::Open(first), press, deeds);
                    mind.gallery.pair = Some(second);
                }
            }
            Deed::Share => {
                let (Some(item), Some(hands)) = (self.p.items().get(album.at), self.p.hands.clone()) else { return };
                let (title, url) = (item.says().to_string(), item.link.clone().unwrap_or_else(|| item.big_src().to_string()));
                deeds.call(move || (hands.share)(title, url));
                mood.tell("Link ready to share".into(), deeds);
            }
            Deed::Hush(stamp) => mood.say = mood.say.take().filter(|say| say.1 != *stamp),
            Deed::Broken(at) => {
                if !mood.broken.contains(at) {
                    mood.broken.push(*at);
                }
            }
            Deed::Like(at) => {
                let Some(key) = self.keys.get(*at).cloned() else { return };
                let on = !album.liked.contains(&key);
                album.liked.retain(|known| *known != key);
                if on {
                    album.liked.push(key.clone());
                }
                deeds.tone = Some(if on { 720.0 } else { 440.0 });
                mind.said = if on { "Added to favourites" } else { "Removed from favourites" }.into();
                if let Some(tell) = self.p.onlike.clone() {
                    deeds.call(move || tell(key, on));
                }
            }
            Deed::Pick(at) => {
                if !mood.slid && *at < self.keys.len() {
                    self.pick(mind, album, *at, press, deeds);
                }
            }
            Deed::Everything => {
                album.chosen = self.run(album, mood).into_iter().map(|at| self.keys[at].clone()).collect();
                self.told_choice(mind, album, deeds);
            }
            Deed::Nothing => {
                album.chosen.clear();
                self.told_choice(mind, album, deeds);
            }
            Deed::Tag(tag) => {
                album.tag = if album.tag == *tag { String::new() } else { tag.clone() };
                self.count_said(mind, album, deeds);
            }
            Deed::Seek => {
                mood.query = press.value.clone();
                self.count_said(mind, album, deeds);
            }
            Deed::SeekKey => {
                if press.key == "Escape" && !mood.query.is_empty() {
                    self.act_on(mind, album, &Deed::Wipe, press, deeds);
                }
            }
            Deed::Wipe => {
                mood.query.clear();
                album.tag.clear();
                self.count_said(mind, album, deeds);
                deeds.focus = self.p.has("search").then(|| format!("{}-seek", self.id));
            }
            Deed::Sort(way) => {
                mood.sort = *way;
                self.count_said(mind, album, deeds);
            }
            Deed::More => {
                let (shown, rest) = self.shown(album, mood);
                if rest > 0 {
                    mood.more += 1;
                    let (now, _) = self.shown(album, mood);
                    mind.said = format!("{} shown", plural(now.len(), "picture", "pictures"));
                    deeds.focus = now.get(shown.len()).filter(|_| !self.p.has("endless")).map(|at| format!("{}-tile-{at}", self.id));
                } else if let Some(more) = self.p.onmore.clone() {
                    deeds.call(move || more());
                }
            }
            Deed::Near => {
                let (_, rest) = self.shown(album, mood);
                if rest > 0 || mood.asked != Some(self.keys.len()) {
                    mood.asked = (rest == 0).then_some(self.keys.len());
                    self.act_on(mind, album, &Deed::More, press, deeds);
                }
            }
            Deed::Kill(at) => {
                let key = self.keys[*at].clone();
                self.kill(mind, album, vec![key], deeds);
            }
            Deed::KillAll => {
                let keys = album.chosen.clone();
                self.kill(mind, album, keys, deeds);
            }
            Deed::Undo => {
                if let Some((keys, _)) = mood.undo.take() {
                    mood.gone.retain(|key| !keys.contains(key));
                    mind.said = format!("{} back", plural(keys.len(), "picture", "pictures"));
                }
            }
            Deed::Forget(stamp) => {
                if mood.undo.as_ref().is_some_and(|undo| undo.1 == *stamp) {
                    let keys = mood.undo.take().map(|undo| undo.0).unwrap_or_default();
                    if let Some(tell) = self.p.ondelete.clone() {
                        deeds.call(move || tell(keys));
                    }
                }
            }
            Deed::Cover(at) => {
                let key = self.keys[*at].clone();
                mood.cover = Some(key.clone());
                mind.said = "Set as the cover".into();
                if let Some(tell) = self.p.oncover.clone() {
                    deeds.call(move || tell(key));
                }
            }
            Deed::Grab(at) => {
                if press.button == 0 && album.chosen.is_empty() {
                    mood.grab = Some((*at, press.page));
                    mood.slid = false;
                }
            }
            Deed::Start => mood.start = Some((press.page.0 - press.offset.0, press.page.1 - press.offset.1)),
            Deed::Edge => mood.edge = Some((press.page.0 - press.offset.0, press.page.1 - press.offset.1)),
            Deed::Drag => self.drag(mood, album, press),
            Deed::Drop => {
                mood.grab = None;
                if let Some(drag) = mood.drag {
                    let (shown, _) = self.shown(album, mood);
                    mood.drag = None;
                    mood.sort = 0;
                    mood.land = Some(drag.at);
                    deeds.later.push((0, act(Deed::Calm)));
                    self.reorder(mind, album, shown, drag.at, deeds);
                }
            }
            Deed::Abort => {
                (mood.grab, mood.drag, mood.slid) = (None, None, false);
            }
            Deed::Step(at) => {
                let (mut shown, _) = self.shown(album, mood);
                let Some(spot) = shown.iter().position(|one| one == at) else { return };
                let to = match press.key.as_str() {
                    "ArrowLeft" => spot.checked_sub(1),
                    "ArrowRight" => Some(spot + 1),
                    _ => None,
                };
                if let Some(to) = to.filter(|to| *to < shown.len() && *to != spot) {
                    let held = shown.remove(spot);
                    shown.insert(to, held);
                    mood.sort = 0;
                    mood.grip = Some(*at);
                    self.reorder(mind, album, shown, *at, deeds);
                }
            }
            Deed::Settle => {
                mood.land = None;
                if mood.drag.is_none() {
                    mood.dom = self.shown(album, mood).0;
                    deeds.focus = mood.grip.take().map(|at| format!("{}-grip-{at}", self.id));
                }
            }
            Deed::Ask(name) => {
                if let Some(ask) = self.p.onact.clone() {
                    let (name, chosen) = (name.clone(), album.chosen.clone());
                    deeds.call(move || ask(name, chosen));
                }
            }
            Deed::Retry => {
                if let Some(retry) = self.p.onretry.clone() {
                    deeds.call(move || retry());
                }
            }
            Deed::Cut => mood.cut = press.value.parse::<f64>().ok().filter(|cut| cut.is_finite()).map(|cut| cut.clamp(0.0, 100.0)),
            Deed::Deck(part) => self.deck(mind, album, part, press, deeds),
            Deed::Throw(right) => {
                if *right {
                    self.throw(mind, album, true, 0.0, deeds);
                } else {
                    self.go(mind, album, -1, deeds);
                }
            }
            Deed::DeckKey => match press.key.as_str() {
                "ArrowRight" => self.throw(mind, album, true, 0.0, deeds),
                "ArrowLeft" => {
                    self.go(mind, album, -1, deeds);
                }
                _ => {}
            },
            Deed::Landed(turn) => mood.flown.retain(|flight| flight.turn != *turn),
        }
    }

    fn films(&self) -> bool {
        self.p.items().iter().any(|item| item.video.is_some())
    }

    fn show(&self, album: &Album, mood: &Mood) -> Option<Show> {
        if !self.films() || self.plain || self.pops() && !mood.open {
            return None;
        }
        let run = self.run(album, mood);
        let at = if run.contains(&album.at) { album.at } else { *run.first()? };
        let item = self.p.items().get(at)?;
        let (frame, words): (&str, &[&str]) = if self.pops() { ("rounded-xl", &["plain"]) } else { ("rounded-none", &["plain", "minimal"]) };
        item.projector.show(Cast {
            house: format!("{} {at}", self.id),
            item: self.keys[at].clone(),
            color: self.p.look.color,
            src: item.video.clone()?,
            poster: item.src.clone(),
            label: item.says().to_string(),
            ratio: Some(item.size.unwrap_or((16.0, 9.0))),
            frame,
            words,
            ..Cast::default()
        })
    }

    fn film(&self, mind: &mut Mind, album: &mut Album, deed: &Playing, press: &Press, deeds: &mut Deeds<Album>) {
        let Some(show) = self.show(album, &mind.gallery) else { return };
        let at = album.at;
        match deed {
            Playing::Stir if mind.gallery.hold.is_some() => return self.act_on(mind, album, &Deed::Move, press, deeds),
            Playing::Face(_) if mind.gallery.slid => {
                mind.gallery.slid = false;
                return;
            }
            Playing::Finish if self.playing(&mind.gallery) => self.act_on(mind, album, &Deed::Next, press, deeds),
            _ if self.pops() && show.leaves(mind, deed, press) => return self.act_on(mind, album, &Deed::Key(false), press, deeds),
            _ => {}
        }
        if album.at == at {
            show.act(mind, deed, press, deeds);
        }
    }

    pub fn playing(&self, mood: &Mood) -> bool {
        mood.play.unwrap_or_else(|| !self.pops() && (self.p.has("autoplay") || self.p.lay() == "story") || self.pops() && self.p.has("autoplay") && mood.open)
    }
}

pub fn placed(spin: i64, spot: usize, many: usize) -> i64 {
    if many > 0 && spin.rem_euclid(many as i64) == spot as i64 { spin } else { spot as i64 }
}

fn axis_of(pull: Point, near: bool, pops: bool) -> Option<Axis> {
    if pull.0.abs().max(pull.1.abs()) <= math::SLIP {
        None
    } else if near {
        Some(Axis::Pan)
    } else if pull.1.abs() > pull.0.abs() * 1.2 {
        pops.then_some(Axis::Down)
    } else {
        Some(Axis::Side)
    }
}

impl Eye<'_> {
    pub fn pop(&self) -> String {
        format!("{}-box", self.id)
    }

    pub fn anchor(&self) -> String {
        format!("ot-gl-{}", short_hash(self.id))
    }

    pub fn choosing(&self) -> bool {
        !self.album.chosen.is_empty()
    }

    pub fn picked(&self, at: usize) -> bool {
        self.album.chosen.contains(&self.keys[at])
    }

    pub fn liked(&self, at: usize) -> bool {
        self.album.liked.contains(&self.keys[at])
    }

    pub fn busy(&self) -> bool {
        !self.album.tag.is_empty() || !self.mood.query.trim().is_empty()
    }

    pub fn name(&self, p: &Gallery<()>, at: usize) -> String {
        let says = p.items()[at].says();
        if says.is_empty() { format!("picture {}", at + 1) } else { says.into() }
    }

    pub fn cover(&self, p: &Gallery<()>, at: usize) -> bool {
        match &self.mood.cover {
            Some(key) => *key == self.keys[at],
            None => p.items()[at].has("cover"),
        }
    }

    pub fn fading(&self, shown: &[usize]) -> Vec<usize> {
        let undone = |at: &usize| !self.mood.gone.contains(&self.keys[*at]) || self.mood.undo.is_some();
        let more = self.rest > 0;
        if self.keys.len() > 120 || more {
            return Vec::new();
        }
        (0..self.keys.len()).filter(|at| !shown.contains(at) && undone(at)).collect()
    }

    pub fn standing(&self, shown: &[usize], gone: &[usize]) -> Vec<usize> {
        let mut all: Vec<usize> = self.mood.dom.iter().copied().filter(|at| shown.contains(at) || gone.contains(at)).collect();
        let mut rest: Vec<usize> = shown.iter().chain(gone).copied().filter(|at| !all.contains(at)).collect();
        rest.sort_unstable();
        all.extend(rest);
        all
    }

    pub fn dragged(&self) -> String {
        self.mood.drag.map_or(String::new(), |drag| {
            let (x, y, w, h) = drag.rect;
            format!(
                "ROOT .ot-gl-tile[data-held]{{translate:{x:.1}px {y:.1}px!important;width:{w:.1}px!important;height:{h:.1}px!important;transform:translate({:.0}px,{:.0}px)}}",
                drag.now.0 - drag.from.0,
                drag.now.1 - drag.from.1
            )
        })
    }

    pub fn hands<N>(&self, p: &Gallery<()>, at: usize, tile: Part<N>) -> Part<N> {
        let name = self.name(p, at);
        let held = self.mood.drag.is_some_and(|drag| drag.at == at);
        let key = |what: &'static str, label: String, look: icons::Icon, deed: Deed| button("ot-gl-act", act(deed)).set("data-do", what).set("aria-label", label).add(icon(look));
        let tile = tile
            .set("id", format!("{}-tile-{at}", self.id))
            .set("tabindex", "-1")
            .when(self.album.at == at && (self.mood.open || self.mood.shut), "data-on", "")
            .when(self.picked(at), "data-picked", "")
            .when(held, "data-held", "")
            .when(self.mood.land == Some(at), "data-land", "")
            .all(p.has("select").then(|| key("pick", format!("Choose {name}"), icons::check(), Deed::Pick(at)).set("aria-pressed", self.picked(at).to_string())))
            .all(p.has("like").then(|| key("like", format!("Like {name}"), icons::heart(), Deed::Like(at)).set("aria-pressed", self.liked(at).to_string())))
            .all((p.has("delete") && !self.choosing()).then(|| key("kill", format!("Delete {name}"), icons::trash(), Deed::Kill(at))))
            .all((p.has("cover") && !self.choosing()).then(|| key("cover", format!("Use {name} as the cover"), icons::star(), Deed::Cover(at)).set("aria-pressed", self.cover(p, at).to_string())));
        if p.has("reorder") && !self.choosing() {
            let grip = key("grip", format!("Move {name}, use the arrow keys"), icons::grip(), Deed::Calm).set("id", format!("{}-grip-{at}", self.id)).on("keydown", act(Deed::Step(at)));
            tile.on("pointerdown", act(Deed::Grab(at))).add(grip)
        } else {
            tile
        }
    }

    pub fn tools<N>(&self, p: &Gallery<()>) -> Option<Part<N>> {
        if p.items().is_empty() {
            return None;
        }
        let mut tags: Vec<String> = p.tags.clone().map(|tags| tags.0).unwrap_or_default();
        if tags.is_empty() && p.has("filter") {
            for tag in p.items().iter().flat_map(|item| &item.tags) {
                if !tags.contains(tag) {
                    tags.push(tag.clone());
                }
            }
        }
        let alive = |at: &usize| !self.mood.gone.contains(&self.keys[*at]);
        let chip = |name: &str, text: Part<N>, many: usize| {
            button("ot-gl-chip", act(Deed::Tag(name.into()))).key(format!("tag {name}")).set("aria-pressed", (self.album.tag == name).to_string()).add(text).add(part("small", "").say(many.to_string()))
        };
        let whole = 0..self.keys.len();
        let chips = (!tags.is_empty()).then(|| {
            let liked = p.has("like").then(|| {
                let many = whole.clone().filter(alive).filter(|at| self.liked(*at)).count();
                chip(LIKED, part("span", "inline-flex items-center gap-1.5").add(icon(icons::heart())).say("Favourites"), many)
            });
            let count = |tag: &String| whole.clone().filter(alive).filter(|at| p.items()[*at].tags.contains(tag)).count();
            part("div", "ot-gl-chips")
                .key("chips")
                .set("role", "group")
                .set("aria-label", "Filter pictures")
                .add(chip("", part("span", "").say("All"), whole.clone().filter(alive).count()))
                .all(tags.iter().map(|tag| chip(tag, part("span", "").say(tag.clone()), count(tag))))
                .all(liked)
        });
        let seek = p.has("search").then(|| {
            let input = part("input", "")
                .key("box")
                .set("id", format!("{}-seek", self.id))
                .set("type", "text")
                .set("form", "")
                .set("autocomplete", "off")
                .set("enterkeyhint", "search")
                .set("placeholder", "Search pictures")
                .set("aria-label", "Search pictures")
                .set("value", self.mood.query.clone())
                .on("input", act(Deed::Seek))
                .on("keydown", act(Deed::SeekKey));
            let wipe = (!self.mood.query.is_empty()).then(|| button("", act(Deed::Wipe)).key("wipe").set("aria-label", "Clear the search").add(icon(icons::x())));
            part("div", "ot-gl-seek").key("seek").set("role", "search").add(part("span", "").set("aria-hidden", "true").add(icon(icons::search()))).add(input).all(wipe)
        });
        let ways = sorts(p);
        let sort = (p.has("sort") && ways.len() > 1).then(|| {
            let keys = ways.into_iter().map(|(way, name)| button("", act(Deed::Sort(way))).key(format!("sort {way}")).set("aria-pressed", (self.mood.sort == way).to_string()).say(name));
            part("div", "ot-gl-sort").key("sort").set("role", "group").set("aria-label", "Order of the pictures").all(keys)
        });
        let none = chips.is_none() && seek.is_none() && sort.is_none();
        (!none).then(|| part("div", "ot-gl-tools").key("tools").all(seek).all(chips).all(sort))
    }

    pub fn lost<N>(&self, p: &Gallery<()>) -> Part<N> {
        let busy = self.busy();
        let text = if busy { "No picture fits".into() } else { p.empty.clone().unwrap_or_else(|| "No pictures left".into()) };
        let clear = busy.then(|| button("ot-gl-key", act(Deed::Wipe)).say("Show all"));
        part("div", "ot-gl-none").key("none").add(part("span", "").set("aria-hidden", "true").add(icon(icons::images()))).add(part("p", "").say(text)).all(clear)
    }

    pub fn feet<N>(&self, p: &Gallery<()>) -> Option<Part<N>> {
        let asks = self.rest > 0 || p.onmore.is_some();
        if !asks || p.wait() {
            return None;
        }
        let spy = p.has("endless").then(|| part("span", "ot-gl-spy").key(format!("spy {}", self.shown.len())).set("aria-hidden", "true").add(part("i", "").on("animationiteration", act(Deed::Near))));
        let tell = (self.rest > 0).then(|| part("span", "").say(format!("{} of {}", self.shown.len(), self.shown.len() + self.rest)));
        Some(part("div", "ot-gl-foot").key("more").all(spy).all(tell).add(button("ot-gl-key", act(Deed::More)).say("Show more")))
    }

    pub fn dock<N>(&self, p: &Gallery<()>) -> Option<Part<N>> {
        if let Some((keys, _)) = &self.mood.undo {
            let text = format!("{} deleted", plural(keys.len(), "picture", "pictures"));
            return Some(part("div", "ot-gl-dock").key("undo").add(part("span", "").say(text)).add(button("", act(Deed::Undo)).add(icon(icons::undo_2())).say("Undo")));
        }
        if !self.choosing() {
            return None;
        }
        let acts = p.acts.iter().flat_map(|acts| acts.iter()).map(|name| button("", act(Deed::Ask(name.clone()))).say(name.clone()));
        let both = (self.album.chosen.len() == 2).then(|| button("", act(Deed::Both)).set("popovertarget", self.pop()).add(icon(icons::columns_2())).say("Compare"));
        let kill = p.has("delete").then(|| button("", act(Deed::KillAll)).set("data-bad", "").add(icon(icons::trash())).say("Delete"));
        let bar = part("div", "ot-gl-dock").key("dock").set("role", "group").set("aria-label", "Chosen pictures").add(part("span", "").say(format!("{} chosen", self.album.chosen.len())));
        Some(bar.all(acts).all(both).all(kill).add(button("", act(Deed::Everything)).say("All")).add(button("", act(Deed::Nothing)).set("aria-label", "Clear the choice").add(icon(icons::x()))))
    }

    pub fn pile<N>(&self, p: &Gallery<()>, rules: &mut String) -> Part<N> {
        let many = self.run.len();
        let top = self.run.iter().position(|at| *at == self.album.at).unwrap_or(0);
        let held = self.mood.pull.0;
        let deck = |name: &'static str| act(Deed::Deck(name));
        let leaves = self.run.iter().enumerate().map(|(spot, at)| {
            let deep = (spot + many - top) % many;
            let flight = self.mood.flown.iter().find(|flight| flight.at == *at && deep != 0);
            if let Some(flight) = flight {
                rules.push_str(&format!("ROOT #{}{{--gl-fx:{}px;--gl-side:{}}}", format_args!("{}-tile-{at}", self.id), flight.from.round(), if flight.right { 1 } else { -1 }));
            }
            p.tile(*at, 0, Some(self)).key(self.keys[*at].clone()).put("data-d", (deep < 4).then(|| deep.to_string())).when(deep != 0, "inert", "").put("data-fly", flight.map(|flight| (flight.turn % 2).to_string()))
        });
        let leaves: Vec<Part<N>> = leaves.collect();
        if held != 0.0 {
            rules.push_str(&format!("ROOT .ot-gl-pile>[data-d=\"0\"]{{translate:{held:.0}px {:.1}px;rotate:{:.2}deg;transition:none}}", held.abs() * 0.05, held * 0.045));
        }
        let pile = part("ul", "ot-gl-pile")
            .key("pile")
            .set("role", "group")
            .set("aria-roledescription", "stack of pictures")
            .set("aria-label", p.label.clone().unwrap_or_else(|| "Pictures".into()))
            .set("tabindex", "0")
            .when(self.mood.hold.is_some(), "data-hold", "")
            .on("pointerdown", deck("down"))
            .on("pointermove", deck("move"))
            .on("pointerup", deck("up"))
            .on("pointercancel", deck("off"))
            .on("keydown", act(Deed::DeckKey))
            .all(leaves);
        let key = |label: &str, look: icons::Icon, deed: Deed| button("ot-gl-key", act(deed)).set("aria-label", label).add(icon(look));
        let deal = part("div", "ot-gl-deal").key("deal").add(key("Previous picture", icons::arrow_left(), Deed::Throw(false))).add(part("span", "").say(format!("{} of {many}", top + 1))).add(key("Next picture", icons::arrow_right(), Deed::Throw(true)));
        part("div", "").key("room").add(pile).all((many > 1).then_some(deal))
    }
}

fn sorts(p: &Gallery<()>) -> Vec<(usize, &'static str)> {
    let any = |test: &dyn Fn(&Pictured) -> bool| p.items().iter().any(test);
    let ways = [(0, "Default", true), (1, "Newest", any(&|item| item.date.is_some())), (2, "Name", any(&|item| item.title.is_some())), (3, "Most liked", any(&|item| item.likes.is_some()))];
    ways.into_iter().filter(|way| way.2).map(|(at, name, _)| (at, name)).collect()
}

impl Engine for Kit {
    type Value = Album;

    fn act(&self, mind: &mut Mind, value: &Album, act: &Act, press: &Press) -> Deeds<Album> {
        let mut deeds = Deeds::default();
        let mut album = value.clone();
        match act {
            Act::Gallery(deed) => self.act_on(mind, &mut album, deed, press, &mut deeds),
            Act::Film(deed) => self.film(mind, &mut album, deed, press, &mut deeds),
            _ => return deeds,
        }
        if self.films() {
            let show = self.show(&album, &mind.gallery);
            seated(mind, show);
        }
        deeds.value = Some(album);
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Album, slots: Slots<N>) -> Part<N> {
        let extra: Extra<N> = self.packed.open(slots);
        let mood = &mind.gallery;
        let run = self.run(value, mood);
        let (shown, rest) = self.shown(value, mood);
        let show = self.show(value, mood);
        let film = show.as_ref().map(|show| (show, mind));
        let eye = Eye { id: &self.id, keys: &self.keys, album: value, mood, shown: &shown, run: &run, rest, said: &mind.said, play: self.playing(mood), film };
        if self.plain {
            view::plain_live(&self.p, &eye, extra)
        } else {
            view::draw(&self.p, Some(&eye), extra)
        }
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &Album) -> String {
        let lines = |mark: char, all: &[String]| all.iter().map(|key| format!("{mark}{key}\n")).collect::<String>();
        format!("s{}\nt{}\n{}{}", mind.gallery.sort, value.tag, lines('o', &value.order), lines('l', &value.liked))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> Album {
        let mut album = Album::default();
        for line in text.lines() {
            let mut letters = line.chars();
            let (mark, rest) = (letters.next(), letters.as_str());
            match mark {
                Some('s') => mind.gallery.sort = rest.parse().unwrap_or(0),
                Some('t') => album.tag = rest.into(),
                Some('o') => album.order.push(rest.into()),
                Some('l') => album.liked.push(rest.into()),
                _ => {}
            }
        }
        album
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }

    fn waits(&self, mind: &Mind, value: &Album) -> bool {
        self.show(value, &mind.gallery).is_some_and(|show| show.waits(mind))
    }
}
