use super::draw::{page, Pieces, Plan, View};
use super::level::{flat, Level};
use super::{pixels, plain, Drawer, Edge};
use crate::kit::entry::Tell;
use crate::kit::sect::{Bell, Run};
use crate::kit::tick::{part, Act, Part};

pub const PHONE: f64 = 640.0;
const SLOP: f64 = 5.0;
const FLICK: f64 = 0.45;
const BLIND: f64 = 24.0;
const QUICK: f64 = 400.0;
const SHORT: f64 = 320.0;
const REST: f64 = 110.0;

#[derive(Clone, Debug, PartialEq)]
struct Combo {
    key: String,
    command: bool,
    shift: bool,
}

impl Combo {
    fn read(keys: &str) -> Option<Combo> {
        let keys = keys.split(',').next()?.trim().to_ascii_lowercase();
        let parts: Vec<&str> = keys.split('+').map(str::trim).collect();
        let (key, held) = parts.split_last()?;
        let has = |names: &[&str]| held.iter().any(|part| names.contains(part));
        let key = match *key {
            "" => return None,
            "return" => "enter",
            "esc" => "escape",
            "space" => " ",
            key => key,
        };
        Some(Combo { key: key.to_string(), command: has(&["mod", "cmd", "command", "meta", "ctrl", "control"]), shift: has(&["shift"]) })
    }

    fn fits(&self, touch: &Touch) -> bool {
        self.command && touch.command && self.shift == touch.shift && touch.key.to_lowercase() == self.key
    }
}

pub struct Tie<T> {
    pub read: Box<dyn Fn() -> T>,
    pub write: Box<dyn Fn(T)>,
}

pub fn tie<T>(read: impl Fn() -> T + 'static, write: impl Fn(T) + 'static) -> Tie<T> {
    Tie { read: Box::new(read), write: Box::new(write) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Head,
    Body,
    Gate,
    Line,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Ask,
    Shut(&'static str),
    Turned,
    Recall(String),
    Grab(Zone),
    Move,
    Let,
    Lost,
    Key,
    Away,
    Gone,
    Yes,
    Scroll,
    Nested(bool),
    Step,
    StepKey,
    LineKey,
    LineReset,
    Keep,
    Toss,
    Into(usize),
    Up,
    Row(usize, usize),
    Wrap(&'static str),
    Fold,
    Reset,
    Back,
    Previous,
    Next,
}

#[derive(Clone, Debug, Default)]
pub struct Touch {
    pub x: f64,
    pub y: f64,
    pub touch: bool,
    pub button: i32,
    pub buttons: i32,
    pub key: String,
    pub shift: bool,
    pub command: bool,
    pub scroll: f64,
    pub room: (f64, f64),
    pub now: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub zone: Zone,
    pub far: bool,
    pub shift: f64,
    pub size: f64,
    pub height: f64,
    pub edge: Edge,
    pub open: bool,
    from: (f64, f64),
    slip: f64,
    mark: (f64, f64),
    born: f64,
    seen: f64,
    touch: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub known: bool,
    pub settled: bool,
    pub why: &'static str,
    pub pull: Option<Pull>,
    pub stop: Option<f64>,
    pub wide: Option<f64>,
    pub asks: bool,
    pub nested: bool,
    pub low: bool,
    pub back: bool,
    pub flung: Option<f64>,
    pub nudge: u32,
    pub level: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Now {
    pub open: bool,
    pub at: f64,
}

#[derive(Default)]
pub struct Out {
    pub open: Option<bool>,
    pub at: Option<f64>,
    pub click: Vec<String>,
    pub keep: Option<(String, String)>,
    pub focus: Option<String>,
    pub calls: Vec<Box<dyn FnOnce()>>,
}

pub struct Facts {
    pub bound: bool,
    pub clicks: bool,
    pub asks: bool,
    pub from: Option<String>,
}

#[derive(Default)]
struct Bells {
    open: Option<Run>,
    close: Option<Tell>,
    snap: Option<Bell<f64>>,
    reset: Option<Run>,
    back: Option<Run>,
    previous: Option<Run>,
    next: Option<Run>,
}

pub struct Kit {
    pub plan: Plan,
    levels: Vec<Level>,
    facts: Facts,
    bells: Bells,
    guard: bool,
    remember: Option<String>,
    snap: Option<f64>,
    least: Option<f64>,
    most: Option<f64>,
    keys: Option<Combo>,
    uid: String,
}

fn ring(out: &mut Out, bell: &Option<Run>) {
    if let Some(run) = bell.clone() {
        out.calls.push(Box::new(move || run()));
    }
}

fn damp(shift: f64) -> f64 {
    42.0 * (1.0 - (-shift.abs() / 110.0).exp())
}

impl<N> Drawer<N> {
    pub fn start(&self) -> bool {
        self.in_page() && !self.look.has("folded")
    }

    pub fn floats(&self) -> bool {
        !self.in_page() && !self.look.has("inside")
    }
}

impl Kit {
    pub fn new<N>(mut p: Drawer<N>, id: &str, uid: &str, facts: Facts) -> Kit {
        let bells = Bells {
            open: p.onopen.take(),
            close: p.onclose.take(),
            snap: p.onsnap.take(),
            reset: p.onreset.take(),
            back: p.onback.take(),
            previous: p.onprev.take(),
            next: p.onnext.take(),
        };
        let levels = p.levels.take().map(|links| flat(&links)).unwrap_or_default();
        let mut plan = Plan::of(&mut p, id);
        plan.live = true;
        plan.answers = facts.bound && facts.clicks;
        plan.back = bells.back.is_some();
        plan.pager = bells.previous.is_some() || bells.next.is_some();
        plan.auto = plan.floats && !facts.bound && !plan.persistent && !plan.modeless && p.guard.is_none() && plan.peek.is_none();
        let keys = plan.yes_keys.as_deref().and_then(Combo::read);
        Kit {
            plan,
            levels,
            facts,
            bells,
            guard: p.guard.unwrap_or(false),
            remember: p.remember.take(),
            snap: p.snap.map(|snap| snap.get()),
            least: p.min.map(|least| least.get()),
            most: p.max.map(|most| most.get()),
            keys,
            uid: uid.to_string(),
        }
    }

    pub fn keeps(&self) -> Option<String> {
        self.remember.as_ref().map(|name| format!("ot-drawer:{name}"))
    }

    fn nearest(&self, at: f64) -> f64 {
        self.plan.stops.iter().copied().min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs())).unwrap_or(0.0)
    }

    pub fn now(&self, open: bool, at: Option<f64>, mood: &Mood) -> Now {
        let first = self.snap.or_else(|| self.plan.stops.first().copied()).unwrap_or(0.0);
        let at = at.filter(|at| *at > 0.0).or(mood.stop).unwrap_or(first);
        Now { open, at: self.nearest(at) }
    }

    pub fn edge(&self, room: (f64, f64)) -> Edge {
        if self.plan.sheet && room.0 < PHONE {
            Edge::Bottom
        } else {
            self.plan.edge
        }
    }

    fn deep(&self, room: (f64, f64)) -> f64 {
        if self.plan.inside {
            pixels(&self.plan.tall, room.1).unwrap_or_else(|| room.1.min(600.0))
        } else {
            room.1
        }
    }

    fn wide(&self, mood: &Mood, room: (f64, f64)) -> f64 {
        let usual = pixels(&self.plan.wide, room.0).unwrap_or(416.0);
        mood.wide.unwrap_or(usual).min((room.0 - 32.0).max(120.0))
    }

    fn bounds(&self, room: (f64, f64)) -> (f64, f64) {
        let least = self.least.unwrap_or(240.0).clamp(80.0, 4000.0);
        let room = if self.plan.in_page { room.0 * 0.7 } else { room.0 - 48.0 };
        (least, self.most.unwrap_or(room).min(room).max(least))
    }

    fn keep(&self, mood: &Mood, now: &Now, out: &mut Out) {
        if let Some(name) = self.keeps() {
            let wide = mood.wide.map(|wide| format!("w={};", plain(wide))).unwrap_or_default();
            let tall = if self.plan.stops.is_empty() { String::new() } else { format!("h={};", plain(out.at.unwrap_or(now.at))) };
            let fold = if self.plan.rail { format!("f={};", u8::from(!out.open.unwrap_or(now.open))) } else { String::new() };
            out.keep = Some((name, wide + &tall + &fold));
        }
    }

    fn settle(&self, mood: &mut Mood, now: &Now, stop: f64, out: &mut Out) {
        mood.stop = Some(stop);
        out.at = Some(stop);
        if stop != now.at {
            if let Some(bell) = self.bells.snap.clone() {
                out.calls.push(Box::new(move || bell(stop)));
            }
            self.keep(mood, now, out);
        }
    }

    fn shut(&self, mood: &mut Mood, why: &'static str, out: &mut Out) {
        mood.pull = None;
        if self.plan.in_page {
            return;
        }
        if self.guard && !matches!(why, "yes" | "discard") {
            mood.asks = true;
            mood.nudge += 1;
            out.focus = Some(format!("{}-keep", self.plan.id));
            return;
        }
        mood.why = why;
        out.open = Some(false);
        if self.plan.floats && self.plan.peek.is_none() {
            out.click.push(format!("{}-shut", self.plan.id));
        }
    }

    fn turned(&self, mood: &mut Mood, now: &Now, out: &mut Out) {
        let first = !mood.settled;
        mood.settled = true;
        if now.open == mood.known {
            return;
        }
        mood.known = now.open;
        if self.plan.in_page {
            return;
        }
        let id = &self.plan.id;
        if now.open {
            (mood.why, mood.flung, mood.back, mood.asks, mood.low) = ("", None, false, false, false);
            if self.plan.floats {
                out.click.push(format!("{id}-show"));
            }
            if first && self.plan.inside {
                return;
            }
            if !self.facts.asks && !self.plan.modeless {
                out.focus = Some(format!("{id}-panel"));
            }
            ring(out, &self.bells.open);
        } else {
            if self.plan.floats {
                out.click.push(format!("{id}-shut"));
            }
            out.focus = self.plan.back_to.clone().or_else(|| self.facts.from.clone());
            let why = if mood.why.is_empty() { "code" } else { mood.why };
            (mood.asks, mood.pull, mood.level) = (false, None, 0);
            if let Some(bell) = self.bells.close.clone() {
                out.calls.push(Box::new(move || bell(why.to_string())));
            }
        }
    }

    fn recall(&self, mood: &mut Mood, now: &Now, text: &str, out: &mut Out) {
        for pair in text.split(';') {
            let Some((name, value)) = pair.split_once('=') else { continue };
            let Some(value) = value.parse::<f64>().ok().filter(|value| value.is_finite()) else { continue };
            match name {
                "w" if self.plan.resize => mood.wide = Some(value.clamp(80.0, 4000.0)),
                "h" if !self.plan.stops.is_empty() => {
                    mood.stop = Some(self.nearest(value));
                    out.at = mood.stop;
                }
                "f" if self.plan.rail && now.open == (value > 0.5) => out.open = Some(value < 0.5),
                _ => {}
            }
        }
    }

    fn grab(&self, mood: &mut Mood, now: &Now, zone: Zone, touch: &Touch) {
        let edge = self.edge(touch.room);
        let first = touch.button == 0;
        let body = zone != Zone::Body || touch.touch;
        let free = zone == Zone::Line || self.plan.swipe;
        if !first || !body || !free || mood.nested || (mood.asks && zone != Zone::Line) {
            return;
        }
        let peek = self.plan.peek.unwrap_or(0.0);
        let deep = self.deep(touch.room);
        let height = match (now.open, self.plan.stops.is_empty()) {
            (true, false) => now.at * deep / 100.0,
            _ => peek,
        };
        let size = match edge {
            _ if zone == Zone::Line => self.wide(mood, touch.room),
            _ if edge.beside() => self.wide(mood, touch.room),
            Edge::Bottom if height > 0.0 && now.open => height,
            Edge::Bottom => (touch.room.1 - touch.y).max(140.0),
            _ => touch.y.max(40.0),
        };
        mood.back = false;
        mood.pull = Some(Pull { zone, far: false, shift: 0.0, size, height, edge, open: now.open, from: (touch.x, touch.y), slip: 0.0, mark: (touch.now, 0.0), born: touch.now, seen: touch.now, touch: touch.touch });
    }

    fn drag(&self, mood: &mut Mood, now: &Now, touch: &Touch, out: &mut Out) {
        match mood.pull {
            Some(pull) if !pull.touch && touch.buttons == 0 => self.release(mood, now, touch, out),
            _ => self.follow(mood, now, touch, out),
        }
    }

    fn follow(&self, mood: &mut Mood, now: &Now, touch: &Touch, out: &mut Out) {
        let Some(mut pull) = mood.pull else { return };
        let (x, y) = (touch.x - pull.from.0, touch.y - pull.from.1);
        let along = pull.edge.toward(x, y);
        if !pull.far {
            let across = if pull.edge.beside() { y.abs() } else { x.abs() };
            if across > SLOP && across > along.abs() && pull.zone != Zone::Line {
                mood.pull = None;
                return;
            }
            if along.abs() < if pull.zone == Zone::Line { 1.0 } else { SLOP } {
                return;
            }
            let top = self.plan.stops.last().copied().unwrap_or(0.0);
            if pull.zone == Zone::Body && pull.open && (along < 0.0 || mood.low) && now.at >= top {
                mood.pull = None;
                return;
            }
            pull.far = true;
            pull.slip = if pull.zone == Zone::Line { 0.0 } else { SLOP * along.signum() };
            pull.mark = (touch.now, 0.0);
        }
        let shift = along - pull.slip;
        if touch.now - pull.mark.0 > 80.0 {
            pull.mark = (touch.now - 16.0, pull.shift);
        }
        pull.shift = shift;
        pull.seen = touch.now;
        mood.pull = Some(pull);
        match pull.zone {
            Zone::Line => {
                let (least, most) = self.bounds(touch.room);
                mood.wide = Some((pull.size - shift).clamp(least, most).round());
            }
            Zone::Gate if shift < -18.0 => {
                mood.pull = None;
                out.open = Some(true);
            }
            _ => {}
        }
    }

    fn release(&self, mood: &mut Mood, now: &Now, touch: &Touch, out: &mut Out) {
        let Some(held) = mood.pull else { return };
        let gone = held.edge.toward(touch.x - held.from.0, touch.y - held.from.1).abs();
        if !held.far && held.zone != Zone::Line && gone > BLIND && touch.now - held.born < QUICK {
            self.follow(mood, now, touch, out);
            if let Some(pull) = &mut mood.pull {
                pull.mark = (held.born, 0.0);
            }
        }
        let Some(pull) = mood.pull.take() else { return };
        if !pull.far || pull.zone == Zone::Gate {
            return;
        }
        if pull.zone == Zone::Line {
            return self.keep(mood, now, out);
        }
        mood.back = true;
        let speed = if touch.now - pull.born < SHORT {
            pull.shift / (pull.seen - pull.born).max(16.0)
        } else if touch.now - pull.seen > REST {
            0.0
        } else {
            (pull.shift - pull.mark.1) / (touch.now - pull.mark.0).max(16.0)
        };
        let shuts = self.plan.peek.is_some() || !self.plan.persistent;
        if self.plan.stops.is_empty() {
            let gone = pull.open && shuts && ((speed > FLICK && pull.shift > 10.0) || (pull.shift > pull.size * 0.38 && speed > -0.15));
            if !pull.open && (speed < -FLICK || pull.shift < -56.0) {
                out.open = Some(true);
            }
            if gone {
                self.fling(mood, &pull, speed);
                self.shut(mood, "swipe", out);
            }
            return;
        }
        let deep = self.deep(touch.room);
        let aim = pull.height - pull.shift - speed * 170.0;
        let floor = shuts.then_some((0.0, self.plan.peek.unwrap_or(0.0)));
        let stops: Vec<(f64, f64)> = floor.into_iter().chain(self.plan.stops.iter().map(|stop| (*stop, stop * deep / 100.0))).collect();
        let near = |stops: &[(f64, f64)]| stops.iter().copied().min_by(|a, b| (a.1 - aim).abs().total_cmp(&(b.1 - aim).abs()));
        let onward: Vec<(f64, f64)> = stops.iter().copied().filter(|stop| if speed > 0.0 { stop.1 < pull.height - 1.0 } else { stop.1 > pull.height + 1.0 }).collect();
        let Some((stop, _)) = (if speed.abs() > FLICK { near(&onward) } else { None }).or_else(|| near(&stops)) else { return };
        if stop > 0.0 {
            self.settle(mood, now, stop, out);
            if !pull.open {
                out.open = Some(true);
            }
        } else if pull.open {
            self.fling(mood, &pull, speed);
            self.shut(mood, "swipe", out);
        }
    }

    fn fling(&self, mood: &mut Mood, pull: &Pull, speed: f64) {
        let left = (pull.size - pull.shift).max(40.0);
        mood.flung = Some(if speed > 0.1 { (left / speed * 1.7 / 1000.0).clamp(0.16, 0.3) } else { 0.26 });
    }

    fn step(&self, mood: &mut Mood, now: &Now, way: i32, out: &mut Out) {
        let stops = &self.plan.stops;
        if !now.open {
            out.open = Some(true);
            return;
        }
        let lowest = stops.first().map_or(true, |stop| *stop == now.at);
        if self.plan.peek.is_some() && ((way < 0 && lowest) || (way == 0 && stops.len() < 2)) {
            return self.shut(mood, "close", out);
        }
        let place = stops.iter().position(|stop| *stop == now.at).unwrap_or(0);
        let next = match way {
            0 if place + 1 >= stops.len() => 0,
            0 => place + 1,
            _ => place.saturating_add_signed(way as isize).min(stops.len().saturating_sub(1)),
        };
        if let Some(stop) = stops.get(next).copied() {
            mood.back = true;
            self.settle(mood, now, stop, out);
        }
    }

    fn escape(&self, mood: &mut Mood, now: &Now, out: &mut Out) {
        if !now.open || mood.nested || self.plan.in_page {
            return;
        }
        if mood.asks {
            mood.asks = false;
            out.focus = Some(format!("{}-panel", self.plan.id));
        } else if self.plan.persistent {
            mood.nudge += 1;
        } else {
            self.shut(mood, "escape", out);
        }
    }

    pub fn act(&self, mood: &mut Mood, now: &Now, deed: &Deed, touch: &Touch) -> Out {
        let mut out = Out::default();
        let id = &self.plan.id;
        match deed {
            Deed::Ask => out.open = Some(true),
            Deed::Shut("outside") if self.plan.persistent => mood.nudge += 1,
            Deed::Shut(why) => self.shut(mood, why, &mut out),
            Deed::Turned => self.turned(mood, now, &mut out),
            Deed::Recall(text) => self.recall(mood, now, text, &mut out),
            Deed::Grab(zone) => self.grab(mood, now, *zone, touch),
            Deed::Move => self.drag(mood, now, touch, &mut out),
            Deed::Let => self.release(mood, now, touch, &mut out),
            Deed::Lost => mood.pull = None,
            Deed::Gone if now.open => self.shut(mood, "escape", &mut out),
            Deed::Yes => mood.why = "yes",
            Deed::Key if touch.key == "Escape" && self.plan.auto => {}
            Deed::Key if touch.key == "Escape" && !self.plan.far() => self.escape(mood, now, &mut out),
            Deed::Away => self.escape(mood, now, &mut out),
            Deed::Key if now.open && !mood.asks && !mood.nested && !self.plan.yes_still() && self.keys.as_ref().is_some_and(|keys| keys.fits(touch)) => out.click.push(format!("{id}-yes")),            Deed::Scroll => mood.low = touch.scroll > 1.0,
            Deed::Nested(on) => mood.nested = *on,
            Deed::Step => self.step(mood, now, 0, &mut out),
            Deed::StepKey => match touch.key.as_str() {
                "ArrowUp" => self.step(mood, now, 1, &mut out),
                "ArrowDown" => self.step(mood, now, -1, &mut out),
                "Home" => self.step(mood, now, -99, &mut out),
                "End" => self.step(mood, now, 99, &mut out),
                _ => return self.act(mood, now, &Deed::Key, touch),
            },
            Deed::LineKey => {
                let (least, most) = self.bounds(touch.room);
                let wide = self.wide(mood, touch.room);
                let by = if touch.shift { 64.0 } else { 16.0 };
                let grows = if self.plan.edge == Edge::Left { "ArrowRight" } else { "ArrowLeft" };
                let next = match touch.key.as_str() {
                    key if key == grows => wide + by,
                    "ArrowLeft" | "ArrowRight" => wide - by,
                    "Home" => least,
                    "End" => most,
                    "Enter" => return self.act(mood, now, &Deed::LineReset, touch),
                    _ => return self.act(mood, now, &Deed::Key, touch),
                };
                mood.wide = Some(next.clamp(least, most).round());
                self.keep(mood, now, &mut out);
            }
            Deed::LineReset => {
                mood.wide = None;
                self.keep(mood, now, &mut out);
            }
            Deed::Keep => {
                mood.asks = false;
                out.focus = Some(format!("{id}-panel"));
            }
            Deed::Toss => self.shut(mood, "discard", &mut out),
            Deed::Into(level) if *level < self.levels.len() => {
                mood.level = *level;
                out.focus = Some(format!("{id}-up-{level}"));
            }
            Deed::Up => {
                if let Some((up, row)) = self.levels.get(mood.level).and_then(|level| level.up) {
                    mood.level = up;
                    out.focus = Some(format!("{id}-row-{up}-{row}"));
                }
            }
            Deed::Row(level, row) => {
                let Some(row) = self.levels.get(*level).and_then(|level| level.rows.get(*row)) else { return out };
                ring(&mut out, &row.link.run);
                if !row.link.stay {
                    self.shut(mood, "pick", &mut out);
                }
            }
            Deed::Wrap(end) => out.focus = Some(format!("{id}{end}")),
            Deed::Fold => {
                out.open = Some(!now.open);
                self.keep(mood, now, &mut out);
            }
            Deed::Reset => ring(&mut out, &self.bells.reset),
            Deed::Back => ring(&mut out, &self.bells.back),
            Deed::Previous => ring(&mut out, &self.bells.previous),
            Deed::Next => ring(&mut out, &self.bells.next),
            Deed::Key | Deed::Gone | Deed::Into(_) => {}
        }
        out
    }

    fn rule(&self, mood: &Mood, now: &Now) -> String {
        let mut said = Vec::new();
        let mut say = |name: &str, value: f64| said.push(format!("--dw-{name}:{}", plain(value)));
        if !self.plan.stops.is_empty() {
            say("h", now.at);
        }
        if let Some(peek) = self.plan.peek {
            say("peek", peek);
        }
        if let Some(flung) = mood.flung {
            say("fast", flung);
        }
        if let Some(pull) = mood.pull.filter(|pull| pull.far && matches!(pull.zone, Zone::Head | Zone::Body)) {
            let room = self.plan.stops.last().map(|top| (top - now.at.min(*top)) * pull.height / now.at.max(1.0));
            let low = self.plan.stops.first().map(|low| pull.height - low * pull.height / now.at.max(1.0));
            let (mut slide, mut grow) = (pull.shift, 0.0);
            match (room, low) {
                (Some(room), Some(low)) if pull.open => {
                    if pull.shift < 0.0 {
                        grow = (-pull.shift).min(room);
                        grow += damp(-pull.shift - grow);
                        slide = 0.0;
                    } else {
                        grow = -pull.shift.min(low);
                        slide = pull.shift + grow;
                    }
                }
                (Some(_), Some(_)) => {
                    grow = -pull.shift.min(0.0);
                    slide = damp(pull.shift.max(0.0));
                }
                _ if !pull.open => slide = pull.shift.min(damp(pull.shift.max(0.0))),
                _ if slide < 0.0 => slide = -damp(slide),
                _ => {}
            }
            if self.plan.persistent && slide > 0.0 {
                slide = damp(slide);
            }
            let slide = pull.edge.toward(slide, slide);
            say(if pull.edge.beside() { "x" } else { "y" }, slide);
            say("grow", grow);
            if pull.open {
                say("dim", (1.0 - pull.shift.max(0.0) / pull.size.max(1.0)).clamp(0.0, 1.0));
            }
        }
        let own = format!(".ot-dw-u{}", self.uid);
        let mut rule = format!("{own}{{{}}}", said.join(";"));
        if let Some(wide) = mood.wide.map(plain) {
            rule.push_str(&format!("{own}{own}{{--dw-w:{wide}px}}"));
            if self.plan.push {
                rule.push_str(&format!("@media(min-width:768px){{body:has({own}[data-push][data-side]:is(:popover-open,[data-open=true])){{padding-{}:min({wide}px,100vw - 2rem)}}}}", self.plan.edge.name()));
            }
        }
        rule
    }

    pub fn draw<N>(&self, mood: &Mood, now: &Now, pieces: Pieces<N>) -> Part<N> {
        let view = View {
            open: now.open,
            at: now.at,
            top: self.plan.stops.iter().all(|stop| *stop <= now.at),
            pulls: mood.pull.is_some(),
            far: mood.pull.is_some_and(|pull| pull.far),
            lines: mood.pull.is_some_and(|pull| pull.zone == Zone::Line),
            back: mood.back,
            flung: mood.flung.is_some(),
            asks: mood.asks,
            low: mood.low,
            nudge: mood.nudge,
            level: mood.level,
            wide: mood.wide,
            rule: self.rule(mood, now),
            mark: format!("ot-dw-u{}", self.uid),
            clicks: self.facts.clicks,
        };
        page(&self.plan, &self.levels, Some(&view), pieces)
    }

    pub fn opener<N>(&self) -> Part<N> {
        let id = &self.plan.id;
        let tap = |name: &str, act: &str| {
            part("button", "").set("type", "button").set("hidden", "").set("tabindex", "-1").set("id", format!("{id}-{name}")).set("popovertarget", id.clone()).set("popovertargetaction", act)
        };
        let span = part("span", "ot-dw-sig").add(tap("show", "show")).add(tap("shut", "hide"));
        if self.plan.auto {
            span.on("animationstart", Act::Drawer(Deed::Gone))
        } else {
            span
        }
    }

    pub fn gate<N>(&self) -> Part<N> {
        part("div", "ot-dw-gate")
            .set("data-edge", self.plan.edge.name())
            .set("aria-hidden", "true")
            .on("pointerdown", Act::Drawer(Deed::Grab(Zone::Gate)))
            .on("pointermove", Act::Drawer(Deed::Move))
            .on("pointerup", Act::Drawer(Deed::Let))
            .on("pointercancel", Act::Drawer(Deed::Lost))
    }
}
