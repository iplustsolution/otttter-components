use super::item::{CtxHit, CtxPick};
use super::{lineage, parent, Kit, Stop, Thing};

pub const LEAVE: u32 = 130;
const ARMED: f64 = 350.0;
pub const RING: f64 = 124.0;
const HEART: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Menu(Option<usize>),
    Touch(Option<usize>),
    Slide,
    Lift,
    Long(u32),
    Near(Option<usize>),
    Free(bool),
    Zone,
    Unfree(u32),
    AreaKey,
    Outside(bool),
    Away,
    AwayDown,
    Roll,
    Still,
    Toggled,
    Gone(u32),
    Home(u32),
    Over(String),
    Out,
    Settle(String, u32),
    Unfold(String, u32),
    Pick(String),
    Release(String),
    Done,
    Key,
    Typed,
    Back,
    Unsure(u32),
    Spin,
    SpinUp,
    Recall(String),
    Meet,
}

impl Deed {
    pub fn measures(&self) -> bool {
        matches!(self, Deed::Meet |Deed::Menu(_) | Deed::Long(_) | Deed::AreaKey | Deed::Outside(_) | Deed::Touch(_))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tap {
    pub x: f64,
    pub y: f64,
    pub button: i32,
    pub buttons: i32,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    pub shift: bool,
    pub key: String,
    pub value: String,
    pub touch: bool,
    pub touches: u32,
    pub now: f64,
    pub wide: f64,
    pub high: f64,
    pub apple: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spot {
    #[default]
    Point,
    Thing,
    Area,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub on: bool,
    pub up: bool,
    pub x: f64,
    pub y: f64,
    pub spot: Spot,
    pub thing: Option<usize>,
    pub hit: CtxHit,
    pub free: bool,
    pub recent: Option<String>,
    pub(super) query: String,
    pub(super) at: Option<String>,
    pub(super) path: Vec<String>,
    pub(super) keys: bool,
    pub(super) sure: Option<String>,
    pub(super) shaken: Option<String>,
    pub(super) shakes: u32,
    pub(super) finger: bool,
    pub(super) rise: bool,
    pub(super) holding: bool,
    pub(super) turn: u32,
    pub(super) far: bool,
    pub(super) low: bool,
    pub(super) apple: bool,
    pressed: bool,
    freed: f64,
    from: (f64, f64),
    last: (f64, f64),
    toward: Option<String>,
    near: Option<usize>,
    lifted: bool,
    away: bool,
    since: f64,
    asked: f64,
    typed: String,
    typed_at: f64,
    stamp: u32,
    aim: u32,
    zone: u32,
}

#[derive(Default)]
pub struct Deeds {
    pub lift: Option<bool>,
    pub focus: Vec<String>,
    pub later: Vec<(u32, Deed)>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub buzz: bool,
    pub tone: Option<f64>,
}

pub fn apple(platform: &str) -> bool {
    let name = platform.to_lowercase();
    ["mac", "iphone", "ipad", "ipod", "ios"].iter().any(|mark| name.contains(mark))
}

pub fn reachable(tag: &str, tabindex: Option<&str>) -> bool {
    tabindex.map_or(matches!(tag, "a" | "button" | "input" | "select" | "textarea" | "summary"), |index| !index.starts_with('-'))
}

pub fn writes(tag: &str, editable: Option<&str>, kind: Option<&str>) -> bool {
    match tag {
        "textarea" => true,
        "input" => !matches!(kind, Some("checkbox" | "radio" | "button" | "submit" | "reset" | "range" | "color" | "file" | "image" | "hidden")),
        _ => editable.is_some_and(|said| said != "false"),
    }
}

pub fn row(item: bool, role: Option<&str>) -> bool {
    item || role.is_some_and(|role| role.starts_with("menuitem"))
}

fn pressed(keys: &str, tap: &Tap) -> bool {
    let first = keys.split(',').next().unwrap_or_default().trim().to_lowercase();
    let mut parts: Vec<&str> = first.split('+').map(str::trim).collect();
    let Some(last) = parts.pop().filter(|last| !last.is_empty()) else { return false };
    let said = |names: &[&str]| parts.iter().any(|part| names.contains(part));
    let (command, control) = (said(&["mod"]), said(&["ctrl", "control"]));
    let meta = said(&["cmd", "command", "meta"]) || (command && tap.meta);
    let ctrl = control || (command && !tap.meta);
    let named = matches!(last, "delete" | "del" | "backspace" | "f1" | "f2" | "f3" | "f4" | "f5" | "f6" | "f7" | "f8" | "f9" | "f11" | "f12");
    let key = tap.key.to_lowercase();
    let same = key == last || (last == "del" && key == "delete") || (last == "delete" && key == "backspace" && tap.meta);
    same && (named || !parts.is_empty()) && tap.meta == meta && tap.ctrl == ctrl && tap.shift == said(&["shift"]) && tap.alt == said(&["alt", "option"])
}

impl Mood {
    fn tick(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    pub(super) fn level(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }
}

impl Kit {
    pub fn thing(&mut self, kind: &str, said: impl Fn(&str) -> Option<String>) -> String {
        let id = said("id").unwrap_or_else(|| format!("{}-t-{}", self.id, self.things.len()));
        let take = |name: &str| said(name).unwrap_or_default();
        let label = take("data-ctx-label");
        let own = said("data-ctx-id").unwrap_or_else(|| label.clone());
        let still = take("class").split_whitespace().any(|class| matches!(class, "absolute" | "fixed" | "sticky"));
        self.things.push(Thing { id: id.clone(), hit: CtxHit { kind: kind.into(), id: own, label, text: take("data-ctx-text"), image: take("data-ctx-image"), ..CtxHit::default() }, still });
        id
    }

    pub fn kid(&mut self, id: Option<String>, label: String, off: bool) -> String {
        let key = format!("k{}", self.born);
        self.born += 1;
        let id = id.unwrap_or_else(|| self.row_id(&key));
        if !off {
            self.kids.push(Stop { key, id: id.clone(), label: label.split_whitespace().collect::<Vec<_>>().join(" "), lane: false });
        }
        id
    }

    pub fn key_of(&self, id: &str) -> Option<String> {
        self.kids.iter().find(|stop| stop.id == id).map(|stop| stop.key.clone())
    }

    fn typing(&self) -> bool {
        self.has("search") && !self.radial()
    }

    fn goes(&self, mood: &Mood, id: String, deeds: &mut Deeds) {
        if !self.typing() || mood.finger {
            deeds.focus.push(id);
        }
    }

    fn lifts(&self, mood: &Mood, thing: Option<usize>) -> bool {
        mood.finger && !self.has("still") && !self.radial() && (self.has("lift") || thing.and_then(|at| self.things.get(at)).is_some_and(|thing| !thing.still))
    }

    fn open(&self, mood: &mut Mood, thing: Option<usize>, spot: Spot, by_keys: bool, tap: &Tap, deeds: &mut Deeds) {
        if self.off {
            return;
        }
        let (mut x, mut y) = (tap.x, tap.y);
        if spot != Spot::Point {
            (x, y) = (tap.wide / 2.0, tap.high / 2.0);
        }
        if self.radial() {
            let edge = RING + 10.0;
            x = x.min(tap.wide - edge).max(edge);
            y = y.min(tap.high - edge).max(edge);
        }
        mood.tick();
        mood.turn = mood.turn.wrapping_add(1);
        mood.hit = self.hit(thing, tap.x, tap.y);
        if self.bare && self.reactions.is_empty() && self.below("i", &mood.hit).is_empty() && self.below("q", &mood.hit).is_empty() {
            (mood.holding, mood.finger, mood.pressed) = (false, false, false);
            return self.close(mood, "again", deeds);
        }
        (mood.x, mood.y) = (x, y);
        (mood.on, mood.up, mood.thing, mood.holding) = (true, true, thing, false);
        mood.rise = self.lifts(mood, thing);
        mood.spot = if mood.rise { Spot::Thing } else { spot };
        mood.keys = by_keys;
        mood.apple = tap.apple;
        mood.since = tap.now;
        mood.path.clear();
        mood.query.clear();
        mood.typed.clear();
        (mood.at, mood.sure, mood.toward, mood.shaken) = (None, None, None, None);
        let stops = self.stops(mood, "");
        mood.far = x + self.width.unwrap_or(230.0) > tap.wide;
        mood.low = y + stops.len() as f64 * 34.0 + 14.0 > tap.high;
        if self.typing() && !mood.finger {
            deeds.focus.push(format!("{}-find", self.id));
            mood.at = stops.first().filter(|_| by_keys).map(|stop| stop.key.clone());
        } else if let Some(first) = stops.first().filter(|_| by_keys) {
            mood.at = Some(first.key.clone());
            deeds.focus.push(first.id.clone());
        } else {
            deeds.focus.push(self.id.clone());
        }
        deeds.lift = Some(true);
        deeds.buzz = true;
        deeds.tone = Some(520.0);
        if let Some(tell) = &self.onopen {
            let (tell, hit) = (tell.clone(), mood.hit.clone());
            deeds.calls.push(Box::new(move || tell(hit)));
        }
    }

    fn close(&self, mood: &mut Mood, why: &'static str, deeds: &mut Deeds) {
        if self.inline() {
            (mood.at, mood.sure, mood.toward) = (None, None, None);
            mood.path.clear();
            return;
        }
        if !mood.on {
            return;
        }
        (mood.on, mood.toward, mood.sure) = (false, None, None);
        mood.away = self.focusable && mood.lifted && !mood.finger && mood.thing.is_none() && mood.spot == Spot::Point && why == "escape";
        let stamp = mood.tick();
        deeds.later.push((LEAVE, Deed::Gone(stamp)));
        if !mood.finger && !matches!(why, "again" | "scroll") {
            deeds.focus.extend((!mood.lifted).then(|| self.area_id()));
            deeds.focus.extend(mood.thing.and_then(|at| self.things.get(at)).map(|thing| thing.id.clone()));
        }
        if let Some(tell) = &self.onclose {
            let tell = tell.clone();
            deeds.calls.push(Box::new(move || tell(why.into())));
        }
    }

    fn pick(&self, mood: &mut Mood, key: &str, tap: &Tap, deeds: &mut Deeds) {
        if !mood.on || mood.pressed {
            return;
        }
        if let Some(sign) = key.strip_prefix('r').and_then(|at| at.parse::<usize>().ok()).and_then(|at| self.reactions.get(at)) {
            self.tell(mood, CtxPick { id: "react".into(), value: sign.clone(), ..CtxPick::default() }, deeds);
            return self.close(mood, "pick", deeds);
        }
        let real = self.real(mood, key).to_string();
        let Some(item) = self.find(&real) else { return };
        if item.off.is_some() || item.loading {
            mood.shaken = Some(key.into());
            mood.shakes = mood.shakes.wrapping_add(1);
            return;
        }
        if !item.under.is_empty() {
            return self.enter(mood, key, mood.keys, deeds);
        }
        if item.sure.is_some() {
            if mood.sure.as_deref() != Some(key) {
                (mood.sure, mood.at, mood.asked) = (Some(key.into()), Some(key.into()), tap.now);
                let stamp = mood.tick();
                deeds.later.push((5000, Deed::Unsure(stamp)));
                deeds.tone = Some(330.0);
                return;
            }
            if tap.now - mood.asked < ARMED {
                return;
            }
        }
        let on = item.check.map(|on| item.radio || !on);
        if let Some(run) = item.run.clone() {
            deeds.calls.push(Box::new(move || run()));
        }
        if item.check.is_none() && item.sure.is_none() && !item.danger {
            mood.recent = Some(real);
        }
        self.tell(mood, CtxPick { id: item.name().into(), value: item.value.clone(), on, ..CtxPick::default() }, deeds);
        deeds.tone = Some(660.0);
        if item.stay {
            mood.sure = None;
        } else {
            self.close(mood, "pick", deeds);
        }
    }

    fn tell(&self, mood: &Mood, pick: CtxPick, deeds: &mut Deeds) {
        if let Some(tell) = &self.onpick {
            let (tell, hit) = (tell.clone(), mood.hit.clone());
            deeds.calls.push(Box::new(move || tell(CtxPick { hit, ..pick })));
        }
    }

    fn enter(&self, mood: &mut Mood, key: &str, inside: bool, deeds: &mut Deeds) {
        mood.path = lineage(key);
        mood.path.push(key.into());
        mood.toward = None;
        if self.radial() || mood.finger {
            mood.at = None;
            return;
        }
        if let Some(first) = self.stops(mood, key).into_iter().next().filter(|_| inside) {
            mood.at = Some(first.key);
            self.goes(mood, first.id, deeds);
        }
    }

    fn land(&self, mood: &mut Mood, key: &str, deeds: &mut Deeds) {
        let lineage = lineage(key);
        (mood.toward, mood.keys) = (None, false);
        let kept = mood.path.get(lineage.len()).map(String::as_str) == Some(key);
        if !kept {
            mood.path = lineage;
        }
        if mood.at.as_deref() == Some(key) {
            return;
        }
        if mood.sure.as_deref().is_some_and(|sure| sure != key) {
            mood.sure = None;
        }
        mood.at = Some(key.into());
        let id = self.kids.iter().find(|stop| stop.key == key).map_or_else(|| self.row_id(key), |stop| stop.id.clone());
        self.goes(mood, id, deeds);
        if !kept && self.find(key).is_some_and(|item| !item.under.is_empty() && item.off.is_none()) {
            mood.aim = mood.aim.wrapping_add(1);
            deeds.later.push((110, Deed::Unfold(key.into(), mood.aim)));
        }
    }

    fn over(&self, mood: &mut Mood, key: &str, tap: &Tap, deeds: &mut Deeds) {
        if !mood.on || tap.touch || mood.finger {
            return;
        }
        let depth = lineage(key).len();
        let deeper = mood.path.len() > depth && mood.path.get(depth).map(String::as_str) != Some(key);
        let (dx, dy) = (tap.x - mood.last.0, tap.y - mood.last.1);
        if !mood.path.is_empty() || self.find(key).is_some_and(|item| !item.under.is_empty()) {
            mood.last = (tap.x, tap.y);
        }
        if deeper && dx.abs() > 0.5 && dx.abs() * 1.3 >= dy.abs() {
            if mood.toward.as_deref() != Some(key) {
                mood.toward = Some(key.into());
                mood.aim = mood.aim.wrapping_add(1);
                deeds.later.push((190, Deed::Settle(key.into(), mood.aim)));
            }
            return;
        }
        self.land(mood, key, deeds);
    }

    fn step(&self, mood: &mut Mood, way: &str, deeds: &mut Deeds) {
        let level = mood.level().to_string();
        let stops = self.stops(mood, if mood.query.trim().is_empty() { &level } else { "" });
        if stops.is_empty() {
            return;
        }
        let here = mood.at.as_deref().and_then(|at| stops.iter().position(|stop| stop.key == at));
        let mut rows: Vec<Vec<usize>> = Vec::new();
        for (at, stop) in stops.iter().enumerate() {
            let joins = stop.lane && at > 0 && stops[at - 1].lane && stops[at - 1].key.chars().next() == stop.key.chars().next();
            match rows.last_mut() {
                Some(row) if joins => row.push(at),
                _ => rows.push(vec![at]),
            }
        }
        let row = here.and_then(|here| rows.iter().position(|row| row.contains(&here)));
        let next = match (way, row) {
            ("Home", _) | ("ArrowDown", None) => 0,
            ("End", _) | ("ArrowUp", None) => stops.len() - 1,
            ("ArrowDown", Some(row)) => rows[(row + 1) % rows.len()][0],
            ("ArrowUp", Some(row)) => rows[(row + rows.len() - 1) % rows.len()][0],
            (side, Some(row)) => {
                let place = rows[row].iter().position(|at| Some(*at) == here).unwrap_or(0);
                let many = rows[row].len();
                rows[row][if side == "ArrowRight" { (place + 1) % many } else { (place + many - 1) % many }]
            }
            _ => 0,
        };
        self.reach(mood, &stops[next], deeds);
    }

    fn reach(&self, mood: &mut Mood, stop: &Stop, deeds: &mut Deeds) {
        mood.keys = true;
        mood.toward = None;
        if mood.sure.as_deref().is_some_and(|sure| sure != stop.key) {
            mood.sure = None;
        }
        mood.at = Some(stop.key.clone());
        deeds.focus.push(stop.id.clone());
        if self.typing() && !mood.finger {
            deeds.focus.push(format!("{}-find", self.id));
        }
    }

    fn letters(&self, mood: &mut Mood, tap: &Tap, deeds: &mut Deeds) {
        if tap.now - mood.typed_at > 700.0 {
            mood.typed.clear();
        }
        mood.typed_at = tap.now;
        mood.typed.push_str(&tap.key.to_lowercase());
        let mut letters = mood.typed.chars();
        let first = letters.next();
        let same = letters.all(|letter| Some(letter) == first);
        let wanted: String = if same { first.into_iter().collect() } else { mood.typed.clone() };
        let level = mood.level().to_string();
        let stops = self.stops(mood, &level);
        let here = mood.at.as_deref().and_then(|at| stops.iter().position(|stop| stop.key == at));
        let from = here.map_or(0, |here| if same { here + 1 } else { here });
        let found = (0..stops.len()).map(|step| &stops[(from + step) % stops.len()]).find(|stop| stop.label.to_lowercase().starts_with(&wanted)).cloned();
        if let Some(found) = found {
            self.reach(mood, &found, deeds);
        }
    }

    fn shortcut(&self, mood: &Mood, tap: &Tap) -> Option<String> {
        if tap.key.is_empty() {
            return None;
        }
        let mut open = vec![String::from("i"), String::from("q")];
        while let Some(parent) = open.pop() {
            for (key, item) in self.below(&parent, &mood.hit) {
                if !item.keys.is_empty() && item.off.is_none() && pressed(&item.keys, tap) {
                    return Some(key);
                }
                if !item.under.is_empty() {
                    open.push(key);
                }
            }
        }
        None
    }

    fn keyed(&self, mood: &mut Mood, tap: &Tap, deeds: &mut Deeds) {
        if !mood.on {
            return;
        }
        let (forward, back) = if self.speech.rtl() { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let quiet = !self.typing() || mood.query.is_empty();
        if let Some(key) = self.shortcut(mood, tap) {
            return self.pick(mood, &key, tap, deeds);
        }
        let key = tap.key.as_str();
        match key {
            "Escape" => self.close(mood, "escape", deeds),
            "Tab" => self.close(mood, "tab", deeds),
            "ArrowDown" | "ArrowUp" => self.step(mood, key, deeds),
            "Home" | "End" if quiet => self.step(mood, key, deeds),
            side if side == forward && quiet => match mood.at.clone() {
                Some(at) if self.find(&at).is_some_and(|item| !item.under.is_empty() && item.off.is_none()) => {
                    mood.keys = true;
                    self.enter(mood, &at, true, deeds);
                }
                Some(at) if at.starts_with(['q', 'r']) || self.radial() => self.step(mood, if self.radial() { "ArrowDown" } else { "ArrowRight" }, deeds),
                _ => {}
            },
            side if side == back && quiet => match mood.at.clone() {
                Some(at) if !parent(&at).is_empty() => self.leave(mood, deeds),
                Some(at) if at.starts_with(['q', 'r']) || self.radial() => self.step(mood, if self.radial() { "ArrowUp" } else { "ArrowLeft" }, deeds),
                _ => {}
            },
            "Enter" if self.typing() || self.radial() => {
                let chosen = mood.at.clone().or_else(|| self.stops(mood, "").first().map(|stop| stop.key.clone()));
                if let Some(chosen) = chosen {
                    mood.keys = true;
                    self.pick(mood, &chosen, tap, deeds);
                }
            }
            _ if !self.typing() && !tap.ctrl && !tap.meta && !tap.alt && key.chars().count() == 1 && key != " " => self.letters(mood, tap, deeds),
            _ => {}
        }
    }

    fn leave(&self, mood: &mut Mood, deeds: &mut Deeds) {
        if let Some(key) = mood.path.pop() {
            mood.at = (!mood.finger).then(|| key.clone());
            if !mood.finger {
                mood.keys = true;
                self.goes(mood, self.row_id(&key), deeds);
            }
        }
    }

    fn aimed(&self, mood: &Mood, tap: &Tap) -> Option<String> {
        let (dx, dy) = (tap.x - mood.x, tap.y - mood.y);
        if dx.hypot(dy) < HEART {
            return None;
        }
        let stops = self.stops(mood, mood.level());
        if stops.is_empty() {
            return None;
        }
        let turn = dx.atan2(-dy).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * stops.len() as f64;
        stops.get(turn.round() as usize % stops.len()).map(|stop| stop.key.clone())
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, tap: &Tap) -> Deeds {
        let mut deeds = Deeds::default();
        if self.inline() && !mood.up {
            (mood.up, mood.lifted) = (true, true);
            mood.hit = self.hit(None, 0.0, 0.0);
        }
        mood.on = mood.on || self.inline();
        match deed {
            Deed::Menu(thing) => {
                let mouse = tap.button == 2 || tap.ctrl;
                if !(mood.on && mood.finger) {
                    mood.finger = mood.finger && !mouse;
                    mood.pressed = mood.finger;
                    self.open(mood, *thing, Spot::Point, !mouse && !mood.finger && !tap.touch, tap, &mut deeds);
                }
            }
            Deed::Touch(thing) => {
                if tap.touches > 1 || mood.on || self.off {
                    mood.holding = false;
                } else {
                    (mood.finger, mood.holding, mood.thing, mood.from) = (true, true, *thing, (tap.x, tap.y));
                    let stamp = mood.tick();
                    deeds.later.push((self.delay, Deed::Long(stamp)));
                }
            }
            Deed::Slide => {
                if mood.holding && (tap.x - mood.from.0).hypot(tap.y - mood.from.1) > 10.0 {
                    mood.holding = false;
                    mood.tick();
                } else if mood.on && mood.pressed && self.radial() {
                    mood.at = self.aimed(mood, tap);
                }
            }
            Deed::Lift => {
                let aimed = if mood.on && mood.pressed && self.radial() { mood.at.clone() } else { None };
                if mood.pressed {
                    mood.freed = tap.now;
                }
                (mood.pressed, mood.holding) = (false, false);
                if let Some(aimed) = aimed {
                    self.pick(mood, &aimed, tap, &mut deeds);
                } else if !mood.on {
                    mood.tick();
                }
            }
            Deed::Long(stamp) => {
                if mood.holding && mood.stamp == *stamp {
                    let at = Tap { x: mood.from.0, y: mood.from.1, ..tap.clone() };
                    self.open(mood, mood.thing, Spot::Point, false, &at, &mut deeds);
                    mood.pressed = true;
                }
            }
            Deed::Near(thing) => (mood.near, mood.away) = (*thing, false),
            Deed::Free(free) => mood.free = *free,
            Deed::Zone => {
                if tap.button == 2 || tap.ctrl {
                    self.let_go(mood, &mut deeds);
                }
            }
            Deed::Unfree(stamp) => {
                if mood.zone == *stamp {
                    mood.free = false;
                }
            }
            Deed::AreaKey => {
                if tap.key == "ContextMenu" || (tap.key == "F10" && tap.shift) {
                    let near = mood.near.filter(|at| *at < self.things.len());
                    self.open(mood, near, if near.is_some() { Spot::Thing } else { Spot::Area }, true, tap, &mut deeds);
                }
            }
            Deed::Outside(true) => {
                if !mood.on {
                    self.open(mood, None, Spot::Area, false, tap, &mut deeds);
                }
            }
            Deed::Outside(false) => self.close(mood, "app", &mut deeds),
            Deed::Away => {
                if !mood.pressed && tap.now - mood.freed > 400.0 {
                    match mood.at.clone().filter(|_| self.radial() && self.aimed(mood, tap).is_some()) {
                        Some(at) => self.pick(mood, &at, tap, &mut deeds),
                        None if self.radial() && !mood.path.is_empty() => self.back(mood),
                        None => self.close(mood, "away", &mut deeds),
                    }
                }
            }
            Deed::AwayDown => {
                if tap.button == 2 || (tap.ctrl && tap.button == 0) {
                    if self.has("native_twice") {
                        self.let_go(mood, &mut deeds);
                    }
                    self.close(mood, "again", &mut deeds);
                }
            }
            Deed::Roll => {
                if !(mood.finger && mood.pressed) {
                    self.close(mood, "scroll", &mut deeds);
                }
            }
            Deed::Still => {}
            Deed::Toggled => {
                if !mood.on {
                    mood.lifted = false;
                } else if mood.lifted && tap.now - mood.since > 60.0 {
                    self.close(mood, "escape", &mut deeds);
                    mood.lifted = false;
                } else {
                    mood.lifted = true;
                }
            }
            Deed::Gone(stamp) => {
                if !mood.on && mood.stamp == *stamp {
                    (mood.up, mood.rise, mood.finger) = (false, false, false);
                    deeds.lift = Some(false);
                    deeds.later.extend(mood.away.then_some((30, Deed::Home(*stamp))));
                }
            }
            Deed::Home(stamp) => {
                if mood.away && !mood.on && mood.stamp == *stamp {
                    mood.away = false;
                    deeds.focus.push(self.area_id());
                }
            }
            Deed::Over(key) => self.over(mood, key, tap, &mut deeds),
            Deed::Out => {
                if mood.path.is_empty() && !mood.keys && mood.sure.is_none() {
                    mood.at = None;
                }
            }
            Deed::Settle(key, stamp) => {
                if mood.on && mood.aim == *stamp && mood.toward.as_ref() == Some(key) {
                    self.land(mood, key, &mut deeds);
                }
            }
            Deed::Unfold(key, stamp) => {
                if mood.on && mood.aim == *stamp && mood.at.as_ref() == Some(key) {
                    self.enter(mood, key, false, &mut deeds);
                }
            }
            Deed::Pick(key) => self.pick(mood, key, tap, &mut deeds),
            Deed::Release(key) => {
                if tap.button == 2 && tap.now - mood.since > 260.0 {
                    self.pick(mood, key, tap, &mut deeds);
                }
            }
            Deed::Done => self.close(mood, "pick", &mut deeds),
            Deed::Key => self.keyed(mood, tap, &mut deeds),
            Deed::Typed => {
                mood.query = tap.value.clone();
                mood.path.clear();
                mood.sure = None;
                mood.at = if mood.query.trim().is_empty() { None } else { self.stops(mood, "").first().map(|stop| stop.key.clone()) };
            }
            Deed::Back => self.leave(mood, &mut deeds),
            Deed::Unsure(stamp) => {
                if mood.stamp == *stamp {
                    mood.sure = None;
                }
            }
            Deed::Spin => {
                if mood.on && !tap.touch {
                    mood.at = self.aimed(mood, tap);
                    mood.keys = false;
                }
            }
            Deed::SpinUp => {
                if let Some(at) = self.aimed(mood, tap).filter(|_| tap.button == 2 && tap.now - mood.since > 160.0) {
                    self.pick(mood, &at, tap, &mut deeds);
                }
            }
            Deed::Meet => mood.apple = tap.apple,
            Deed::Recall(text) => {
                if self.find(text).is_some() {
                    mood.recent = Some(text.clone());
                }
            }
        }
        deeds
    }

    fn back(&self, mood: &mut Mood) {
        mood.path.pop();
        mood.at = None;
    }

    fn let_go(&self, mood: &mut Mood, deeds: &mut Deeds) {
        mood.free = true;
        mood.zone = mood.zone.wrapping_add(1);
        deeds.later.push((700, Deed::Unfree(mood.zone)));
    }
}
