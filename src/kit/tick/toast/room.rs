use super::note::ToastNote;
use super::words::{Speech, Word};

const FAR: f64 = 45.0;
const FAST: f64 = 0.11;
const BETWEEN: f64 = 150.0;
pub const GOING: u32 = 280;
const MORPH: u32 = 420;
const GRACE: u32 = 260;
const REST: u32 = 7_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Time,
    Close,
    Button,
    Undo,
    Code,
    Escape,
    Clear,
    Again,
    Left,
    Right,
    Up,
    Down,
}

impl Way {
    pub fn name(self) -> &'static str {
        match self {
            Way::Time => "time",
            Way::Close => "close",
            Way::Button => "button",
            Way::Undo => "undo",
            Way::Code => "code",
            Way::Escape => "escape",
            Way::Clear => "clear",
            Way::Again => "again",
            Way::Left | Way::Right | Way::Up | Way::Down => "swipe",
        }
    }

    pub fn thrown(self) -> Option<&'static str> {
        match self {
            Way::Left => Some("left"),
            Way::Right => Some("right"),
            Way::Up => Some("up"),
            Way::Down => Some("down"),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Pile,
    List,
    One,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rules {
    pub mode: Mode,
    pub top: bool,
    pub newest: bool,
    pub max: usize,
    pub time: Option<u32>,
    pub speech: Speech,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Tick(u32),
    Drop(u32),
    Calm(u32, u32),
    Enter,
    Leave,
    Cool(u32),
    Idle(u32),
    Focus(u32),
    Blur,
    Out(u32),
    Grab(u32, Option<usize>),
    Rest,
    Still,
    Drag,
    Let,
    Lost,
    Late(u32),
    Press(u32, usize),
    Choose(u32, usize),
    After(u32, u32, Way),
    Close(u32),
    Copy(u32),
    Fresh,
    Type(u32),
    TypeKey(u32),
    Send(u32),
    Key(u32),
    Clear,
    Less,
    Admit,
    Hotkey,
    Hidden(bool),
    Elsewhere(bool),
}

#[derive(Clone, Debug, Default)]
pub struct Finger {
    pub x: f64,
    pub y: f64,
    pub buttons: i32,
    pub touch: bool,
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub key: u32,
    pub note: ToastNote,
    pub was: Option<Box<ToastNote>>,
    pub all: f64,
    pub left: f64,
    pub gone: Option<Way>,
    pub told: u32,
    pub nod: u32,
    pub typed: String,
    pub begun: f64,
    spent: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub key: u32,
    pub far: bool,
    pub across: bool,
    pub shift: f64,
    from: (f64, f64),
    mark: (f64, f64),
    since: f64,
    touch: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pressed {
    key: u32,
    place: usize,
    serial: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Room {
    pub live: bool,
    pub seats: Vec<Seat>,
    pub waiting: Vec<ToastNote>,
    pub hover: bool,
    pub focus: Option<u32>,
    pub pinned: bool,
    pub hidden: bool,
    pub elsewhere: bool,
    pub raised: bool,
    pub pull: Option<Pull>,
    pub copied: Option<u32>,
    pub laps: u32,
    pub quiet: (u32, String),
    pub loud: (u32, String),
    pressed: Option<Pressed>,
    done: Option<(u32, usize, f64)>,
    now: Option<u32>,
    next: u32,
    stamp: u32,
    due: f64,
    cool: u32,
    blurs: u32,
    idle: u32,
    clock: f64,
    gone_at: f64,
    grabbed: f64,
    deaf: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    pub later: Vec<(u32, Deed)>,
    pub tell: Vec<(u32, String, String)>,
    pub shut: Vec<(u32, &'static str)>,
    pub count: Vec<(u32, u32)>,
    pub focus: Option<u32>,
    pub blur: Option<u32>,
    pub copy: Option<String>,
    pub feel: Option<String>,
    pub recall: bool,
    pub raise: usize,
}

impl Seat {
    fn new(key: u32, note: ToastNote, all: f64) -> Seat {
        Seat { key, note, was: None, all, left: all, gone: None, told: 0, nod: 0, typed: String::new(), begun: 0.0, spent: false }
    }

    pub fn here(&self) -> bool {
        self.gone.is_none()
    }

    fn wind(&mut self, all: f64) {
        self.all = all;
        self.left = all;
        self.begun = 0.0;
    }

    fn mark(&mut self) {
        self.begun = (self.all - self.left).max(0.0);
    }
}

fn lasts(note: &ToastNote, rules: &Rules) -> f64 {
    let own = note.lasts();
    f64::from(match rules.time {
        Some(time) if note.time.is_none() && own > 0 => time,
        _ => own,
    })
}

impl Room {
    pub fn aims(&self) -> bool {
        self.hover || self.focus.is_some() || self.pinned || self.pull.is_some()
    }

    pub fn open(&self) -> bool {
        self.hover || self.focus.is_some() || self.pinned
    }

    pub fn holds(&self) -> bool {
        self.aims() || self.pressed.is_some()
    }

    pub fn rests(&self) -> bool {
        self.holds() || self.hidden || self.elsewhere
    }

    pub fn here(&self) -> impl Iterator<Item = &Seat> {
        self.seats.iter().filter(|seat| seat.here())
    }

    pub fn shown(&self, rules: &Rules) -> Vec<u32> {
        match rules.mode {
            Mode::Pile => self.here().map(|seat| seat.key).collect(),
            Mode::List => {
                let mut keys: Vec<u32> = self.seats.iter().rev().filter(|seat| seat.here()).map(|seat| seat.key).take(rules.max).collect();
                keys.reverse();
                keys
            }
            Mode::One => self.now.into_iter().collect(),
        }
    }

    fn seat(&mut self, key: u32) -> Option<&mut Seat> {
        self.seats.iter_mut().find(|seat| seat.key == key)
    }

    fn settle(&mut self, now: f64, rules: &Rules) {
        let past = (now - self.clock).max(0.0);
        self.clock = now;
        if self.rests() || !self.live {
            return;
        }
        let shown = self.shown(rules);
        for seat in self.seats.iter_mut().filter(|seat| seat.all > 0.0 && seat.here() && shown.contains(&seat.key)) {
            seat.left -= past;
        }
    }

    fn plan(&mut self, now: f64, rules: &Rules, out: &mut Out) {
        if rules.mode == Mode::One {
            let newest = self.here().next().map(|seat| seat.key);
            let stays = self.now.is_some_and(|key| self.here().any(|seat| seat.key == key));
            if rules.newest && newest.is_some() {
                if newest != self.now {
                    self.now = newest;
                    self.seats.iter_mut().filter(|seat| Some(seat.key) == newest).for_each(Seat::mark);
                }
                return self.count_down(now, rules, out);
            }
            if !stays {
                let next = self.seats.iter().rev().filter(|seat| seat.here());
                let urgent = next.clone().find(|seat| seat.note.urgent()).map(|seat| seat.key);
                self.now = urgent.or_else(|| next.map(|seat| seat.key).next());
            }
        }
        let front = self.here().next().map(|seat| seat.key);
        if rules.mode == Mode::Pile && front != self.now {
            self.now = front;
            if let Some(seat) = self.seats.iter_mut().find(|seat| Some(seat.key) == front) {
                seat.mark();
            }
        }
        self.count_down(now, rules, out);
    }

    fn count_down(&mut self, now: f64, rules: &Rules, out: &mut Out) {
        if self.rests() || !self.live {
            return;
        }
        let shown = self.shown(rules);
        let seen: Vec<u32> = if rules.mode == Mode::Pile { shown.iter().copied().take(rules.max).collect() } else { shown.clone() };
        let ended: Vec<u32> = self.seats.iter().rev().filter(|seat| seat.here() && seat.all > 0.0 && seat.left <= 1.0 && shown.contains(&seat.key)).map(|seat| seat.key).collect();
        for key in ended {
            if !seen.contains(&key) {
                self.leave(key, Way::Time, out);
            } else if now - self.gone_at >= BETWEEN {
                self.gone_at = now;
                self.leave(key, Way::Time, out);
            }
        }
        if rules.mode == Mode::One && !self.here().any(|seat| Some(seat.key) == self.now) && self.here().next().is_some() {
            return self.plan(now, rules, out);
        }
        let wait = self.seats.iter().filter(|seat| seat.here() && seat.all > 0.0 && shown.contains(&seat.key)).map(|seat| if seat.left <= 1.0 { BETWEEN - (now - self.gone_at) } else { seat.left }).fold(f64::INFINITY, f64::min);
        if !wait.is_finite() {
            return;
        }
        let due = now + wait.max(16.0);
        if self.due > now && self.due <= due + 4.0 {
            return;
        }
        self.due = due;
        self.stamp = self.stamp.wrapping_add(1);
        out.later.push(((due - now).ceil() as u32, Deed::Tick(self.stamp)));
    }

    fn leave(&mut self, key: u32, way: Way, out: &mut Out) {
        let Some(seat) = self.seat(key).filter(|seat| seat.here()) else { return };
        seat.gone = Some(way);
        let id = seat.note.id;
        if !matches!(way, Way::Time | Way::Code) {
            out.shut.push((id, way.name()));
        }
        out.later.push((GOING, Deed::Drop(key)));
        if self.pull.is_some_and(|pull| pull.key == key) {
            self.pull = None;
        }
    }

    fn catch(&mut self) {
        for seat in self.seats.iter_mut().filter(|seat| seat.gone == Some(Way::Time)) {
            seat.gone = None;
            seat.left = seat.left.max(1_800.0);
        }
    }

    fn admit(&mut self, rules: &Rules) {
        for note in std::mem::take(&mut self.waiting) {
            self.take(note, rules);
        }
    }

    fn take(&mut self, note: ToastNote, rules: &Rules) {
        self.next += 1;
        let all = lasts(&note, rules);
        self.seats.insert(0, Seat::new(self.next, note, all));
    }

    fn speak(&mut self, notes: &[ToastNote], rules: &Rules) {
        for loud in [false, true] {
            let mine: Vec<&ToastNote> = notes.iter().filter(|note| note.urgent() == loud).collect();
            if mine.is_empty() {
                continue;
            }
            let mut text: Vec<String> = mine.iter().rev().take(3).map(|note| sentence(note, &rules.speech)).collect();
            if mine.len() > 3 {
                text.insert(0, rules.speech.count(Word::Many, mine.len()));
            }
            let line = if loud { &mut self.loud } else { &mut self.quiet };
            *line = (line.0 + 1, text.join(" "));
        }
    }

    pub fn sync(&mut self, notes: Vec<ToastNote>, now: f64, rules: &Rules) -> Out {
        let mut out = Out::default();
        self.settle(now, rules);
        let first = !self.live;
        self.live = true;
        self.clock = now;
        let lost: Vec<u32> = self.here().filter(|seat| !notes.iter().any(|note| note.id == seat.note.id)).map(|seat| seat.key).collect();
        for key in lost {
            self.leave(key, Way::Code, &mut out);
        }
        self.waiting.retain(|old| notes.iter().any(|note| note.id == old.id));
        let mut news = Vec::new();
        for note in notes {
            if let Some(old) = self.waiting.iter_mut().find(|old| old.id == note.id) {
                *old = note;
                continue;
            }
            let all = lasts(&note, rules);
            if let Some(seat) = self.seats.iter_mut().find(|seat| seat.note.id == note.id) {
                if seat.note.turn == note.turn || seat.gone.is_some_and(|way| way != Way::Time) {
                    continue;
                }
                seat.gone = None;
                seat.spent = false;
                if !note.told(&seat.note) {
                    news.push(note.clone());
                }
                if note.kind != seat.note.kind || note.time != seat.note.time || note.title != seat.note.title || note.text != seat.note.text || all != seat.all {
                    seat.wind(all);
                }
                seat.told += 1;
                out.later.push((MORPH, Deed::Calm(seat.key, seat.told)));
                let old = std::mem::replace(&mut seat.note, note);
                seat.was = Some(Box::new(old));
                continue;
            }
            if first {
                let left = all - (now - note.born).max(0.0);
                if all > 0.0 && left <= 0.0 {
                    out.shut.push((note.id, "time"));
                    continue;
                }
                self.take(note, rules);
                if all > 0.0 {
                    self.seats[0].left = left.max(1_500.0).min(all);
                    self.seats[0].mark();
                }
                continue;
            }
            self.arrive(note, rules, &mut news, &mut out);
        }
        if !news.is_empty() {
            let loud = news.iter().rev().find(|note| note.urgent()).or(news.last());
            out.feel = loud.map(|note| note.kind.clone());
            out.raise = if self.raised { 2 } else { 1 };
            self.raised = true;
            self.speak(&news, rules);
        }
        self.plan(now, rules, &mut out);
        out
    }

    fn arrive(&mut self, mut note: ToastNote, rules: &Rules, news: &mut Vec<ToastNote>, out: &mut Out) {
        let all = lasts(&note, rules);
        let aims = self.aims() && rules.mode != Mode::One;
        if let Some(old) = self.waiting.iter_mut().find(|old| old.same(&note)) {
            note.count += old.count;
            out.shut.push((old.id, "again"));
            out.count.push((note.id, note.count));
            *old = note;
            return;
        }
        if let Some(at) = self.seats.iter().position(|seat| seat.here() && seat.note.same(&note)) {
            note.count += self.seats[at].note.count;
            out.shut.push((self.seats[at].note.id, "again"));
            out.count.push((note.id, note.count));
            news.retain(|old| !old.same(&note));
            news.push(note.clone());
            if at == 0 || aims || rules.mode != Mode::Pile {
                let seat = &mut self.seats[at];
                seat.note = note;
                seat.nod += 1;
                seat.wind(all);
                return;
            }
            self.seats[at].gone = Some(Way::Again);
            out.later.push((GOING, Deed::Drop(self.seats[at].key)));
            return self.take(note, rules);
        }
        news.push(note.clone());
        if aims && self.here().next().is_some() {
            self.waiting.push(note);
        } else {
            self.take(note, rules);
        }
    }

    pub fn act(&mut self, deed: Deed, finger: &Finger, now: f64, rules: &Rules) -> Out {
        let mut out = Out::default();
        self.settle(now, rules);
        self.run(deed, finger, now, rules, &mut out);
        if !self.aims() && !self.waiting.is_empty() {
            self.admit(rules);
        }
        self.plan(now, rules, &mut out);
        out
    }

    fn inward(&self, rules: &Rules, across: bool, shift: f64) -> bool {
        !across && (shift < 0.0) != rules.top && rules.mode == Mode::Pile && self.here().count() > 1
    }

    fn drag(&mut self, finger: &Finger, now: f64, rules: &Rules) {
        let Some(mut pull) = self.pull else { return };
        let (x, y) = (finger.x - pull.from.0, finger.y - pull.from.1);
        if !pull.far {
            if x.hypot(y) < 6.0 {
                return;
            }
            pull.far = true;
            pull.across = x.abs() >= y.abs();
            pull.mark = (now, 0.0);
            self.pressed = None;
        }
        let shift = if pull.across { x } else { y };
        if now - pull.mark.0 > 90.0 {
            pull.mark = (now - 16.0, pull.shift);
        }
        pull.shift = if self.inward(rules, pull.across, shift) { shift.signum() * 34.0 * (1.0 - (-shift.abs() / 90.0).exp()) } else { shift };
        self.pull = Some(pull);
    }

    fn release(&mut self, now: f64, rules: &Rules, out: &mut Out) {
        let Some(pull) = self.pull.take() else { return };
        if !pull.far {
            if pull.touch && self.pressed.is_none() && rules.mode == Mode::Pile && self.here().count() > 1 && !self.pinned {
                self.pin(out);
            }
            return;
        }
        self.deaf = now + 350.0;
        let (far, speed) = (pull.shift.abs(), (pull.shift - pull.mark.1).abs() / (now - pull.mark.0).max(16.0));
        let onward = pull.shift.signum() == (pull.shift - pull.mark.1).signum() || far > FAR * 2.0;
        if self.inward(rules, pull.across, pull.shift) {
            if far > 12.0 && !self.open() {
                self.pin(out);
            }
        } else if onward && (far > FAR || speed > FAST && far > 10.0) {
            let way = match (pull.across, pull.shift > 0.0) {
                (true, true) => Way::Right,
                (true, false) => Way::Left,
                (false, true) => Way::Down,
                (false, false) => Way::Up,
            };
            self.leave(pull.key, way, out);
        }
    }

    fn pin(&mut self, out: &mut Out) {
        self.pinned = true;
        self.idle += 1;
        out.later.push((REST, Deed::Idle(self.idle)));
    }

    fn near(&self, key: u32) -> Option<u32> {
        let at = self.seats.iter().position(|seat| seat.key == key)?;
        self.seats[at + 1..].iter().chain(self.seats[..at].iter().rev()).find(|seat| seat.here()).map(|seat| seat.key)
    }

    fn step(&self, key: u32, older: bool) -> Option<u32> {
        let at = self.seats.iter().position(|seat| seat.key == key)?;
        if older { self.seats[at + 1..].iter().find(|seat| seat.here()) } else { self.seats[..at].iter().rev().find(|seat| seat.here()) }.map(|seat| seat.key)
    }

    fn close(&mut self, key: u32, way: Way, out: &mut Out) {
        if self.focus.is_some() {
            out.focus = self.near(key);
            self.focus = out.focus;
        }
        self.leave(key, way, out);
    }

    fn perform(&mut self, key: u32, place: usize, now: f64, out: &mut Out) {
        self.done = Some((key, place, now));
        let Some(seat) = self.seat(key).filter(|seat| !seat.spent && !matches!(seat.gone, Some(way) if way != Way::Time)) else { return };
        let Some(button) = seat.note.buttons.get(place) else { return };
        let way = if button.undo { Way::Undo } else { Way::Button };
        seat.gone = None;
        seat.spent = true;
        out.tell.push((seat.note.id, format!("b{place}"), String::new()));
        out.later.push((40, Deed::After(key, seat.note.turn, way)));
    }

    fn answer(&mut self, key: u32, slot: &str, value: String, out: &mut Out) {
        let Some(seat) = self.seat(key).filter(|seat| !seat.spent && seat.here()) else { return };
        seat.spent = true;
        out.tell.push((seat.note.id, slot.into(), value));
        out.later.push((if slot == "c" { 380 } else { 40 }, Deed::After(key, seat.note.turn, Way::Button)));
    }

    fn run(&mut self, deed: Deed, finger: &Finger, now: f64, rules: &Rules, out: &mut Out) {
        match deed {
            Deed::Tick(stamp) => {
                if stamp == self.stamp {
                    self.due = 0.0;
                }
            }
            Deed::Drop(key) => {
                let Some(at) = self.seats.iter().position(|seat| seat.key == key && !seat.here()) else { return };
                let seat = self.seats.remove(at);
                if seat.gone == Some(Way::Time) {
                    out.shut.push((seat.note.id, "time"));
                }
                if self.focus == Some(key) {
                    self.focus = None;
                }
                if self.seats.is_empty() {
                    (self.hover, self.pinned, self.focus) = (false, false, None);
                }
            }
            Deed::Calm(key, told) => {
                if let Some(seat) = self.seat(key).filter(|seat| seat.told == told) {
                    seat.was = None;
                }
            }
            Deed::Enter => {
                if !finger.touch {
                    self.cool += 1;
                    self.hover = true;
                    self.catch();
                }
            }
            Deed::Leave => {
                if self.hover {
                    self.cool += 1;
                    out.later.push((GRACE, Deed::Cool(self.cool)));
                }
            }
            Deed::Cool(stamp) => {
                if stamp == self.cool {
                    self.hover = false;
                }
            }
            Deed::Idle(stamp) => {
                if stamp == self.idle && self.pinned {
                    if self.hover || self.focus.is_some() {
                        self.pin(out);
                    } else {
                        self.pinned = false;
                    }
                }
            }
            Deed::Focus(key) => {
                if now - self.grabbed > 400.0 {
                    self.blurs += 1;
                    self.focus = Some(key);
                    self.catch();
                }
            }
            Deed::Blur => {
                self.blurs += 1;
                out.later.push((60, Deed::Out(self.blurs)));
            }
            Deed::Out(stamp) => {
                if stamp == self.blurs {
                    self.focus = None;
                    self.pinned = false;
                }
            }
            Deed::Grab(key, button) => {
                self.grabbed = now;
                if self.pinned {
                    self.pin(out);
                }
                self.catch();
                if !self.seats.iter().any(|seat| seat.key == key && seat.here()) {
                    return;
                }
                self.next += 1;
                let serial = self.next;
                self.pressed = button.map(|place| Pressed { key, place, serial });
                self.pull = Some(Pull { key, far: false, across: false, shift: 0.0, from: (finger.x, finger.y), mark: (now, 0.0), since: now, touch: finger.touch });
            }
            Deed::Rest => self.grabbed = now - 1_000.0,
            Deed::Still => self.grabbed = now,
            Deed::Drag => {
                if self.pull.is_some_and(|pull| !pull.touch && finger.buttons == 0 && now - pull.since > 30.0) {
                    self.release(now, rules, out);
                    self.pressed = None;
                } else {
                    self.drag(finger, now, rules);
                }
            }
            Deed::Let => {
                self.drag(finger, now, rules);
                self.release(now, rules, out);
                if let Some(pressed) = self.pressed {
                    out.later.push((70, Deed::Late(pressed.serial)));
                }
            }
            Deed::Lost => (self.pull, self.pressed) = (None, None),
            Deed::Late(serial) => {
                if let Some(pressed) = self.pressed.filter(|pressed| pressed.serial == serial) {
                    self.pressed = None;
                    self.perform(pressed.key, pressed.place, now, out);
                }
            }
            Deed::Press(key, place) => {
                self.pressed = None;
                let twice = self.done.is_some_and(|(old, spot, at)| old == key && spot == place && now - at < 400.0);
                if now >= self.deaf && !twice {
                    self.perform(key, place, now, out);
                }
            }
            Deed::Choose(key, place) => {
                if now < self.deaf {
                    return;
                }
                if let Some(value) = self.seat(key).and_then(|seat| seat.note.choices.get(place).cloned()) {
                    self.answer(key, "c", value, out);
                }
            }
            Deed::After(key, turn, way) => {
                let Some(seat) = self.seat(key) else { return };
                if seat.note.turn == turn {
                    self.close(key, way, out);
                } else {
                    seat.spent = false;
                }
            }
            Deed::Close(key) => {
                if now >= self.deaf {
                    self.pressed = None;
                    self.close(key, Way::Close, out);
                }
            }
            Deed::Copy(key) => {
                if let Some(code) = self.seat(key).map(|seat| seat.note.code.clone()) {
                    out.copy = Some(code);
                    self.copied = Some(key);
                    out.later.push((1_800, Deed::Fresh));
                }
            }
            Deed::Fresh => self.copied = None,
            Deed::Type(key) => {
                if let Some(seat) = self.seat(key) {
                    seat.typed.clone_from(&finger.value);
                }
            }
            Deed::TypeKey(key) => match finger.key.as_str() {
                "Enter" => self.send(key, out),
                "Escape" => self.close(key, Way::Escape, out),
                _ => {}
            },
            Deed::Send(key) => self.send(key, out),
            Deed::Key(key) => match finger.key.as_str() {
                "Escape" | "Delete" | "Backspace" => self.close(key, Way::Escape, out),
                "ArrowDown" | "ArrowRight" => out.focus = self.step(key, rules.top),
                "ArrowUp" | "ArrowLeft" => out.focus = self.step(key, !rules.top),
                _ => {}
            },
            Deed::Clear => {
                for key in self.here().map(|seat| seat.key).collect::<Vec<_>>() {
                    self.leave(key, Way::Clear, out);
                }
                for note in std::mem::take(&mut self.waiting) {
                    out.shut.push((note.id, "clear"));
                }
                (self.hover, self.pinned, self.focus) = (false, false, None);
            }
            Deed::Less => (self.hover, self.pinned, self.focus) = (false, false, None),
            Deed::Admit => self.admit(rules),
            Deed::Hotkey => match self.shown(rules).first() {
                None => out.recall = true,
                Some(_) if self.focus.is_some() => {
                    out.blur = self.focus;
                    (self.focus, self.pinned) = (None, false);
                }
                Some(key) => {
                    let key = *key;
                    self.pin(out);
                    self.grabbed = 0.0;
                    out.focus = Some(key);
                }
            },
            Deed::Hidden(hidden) => {
                if self.hidden && !hidden {
                    self.laps += 1;
                    self.seats.iter_mut().for_each(Seat::mark);
                }
                self.hidden = hidden;
            }
            Deed::Elsewhere(rests) => self.elsewhere = rests,
        }
    }

    fn send(&mut self, key: u32, out: &mut Out) {
        let text = self.seat(key).map(|seat| seat.typed.trim().to_string()).unwrap_or_default();
        if !text.is_empty() {
            self.answer(key, "r", text, out);
        }
    }
}

pub fn sentence(note: &ToastNote, speech: &Speech) -> String {
    let mut out = speech.kind(&note.kind).map_or_else(String::new, |kind| format!("{kind}: "));
    if !note.from.is_empty() {
        out += &format!("{}, ", note.from);
    }
    out += &note.title;
    let more = [note.amount.as_str(), note.text.as_str()];
    for part in more.iter().filter(|part| !part.is_empty()) {
        if !out.ends_with(['.', '!', '?', ':', ' ']) {
            out.push('.');
        }
        out.push(' ');
        out += part;
    }
    if let Some((at, all)) = note.steps {
        out += &format!(". {}", speech.count(Word::Step, at as usize).replace("{m}", &all.to_string()));
    }
    if note.count > 1 {
        out += &format!(", {}", speech.count(Word::Times, note.count as usize));
    }
    out
}
