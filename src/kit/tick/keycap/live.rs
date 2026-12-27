use super::super::{Act, Deeds, Part};
use super::board::{layout, Layout};
use super::names::{is_modifier, reserved, same, KeyChord, KeyCombo, KeyHit, KeySystem};
use super::{Keys, Mode};
use crate::kit::entry::Tell;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    System(String),
    Typing(bool),
    Secret(bool),
    In,
    Out,
    Heard,
    Down,
    Up,
    Rest(u32),
    Lapse(u32),
    Click,
    Grab,
    Drop,
    Check(u32),
    Full(u32),
    Calm(u32),
    Tap(String),
    Choose(usize),
    Listen,
    Record,
    Release,
    Leave,
    Done(u32),
    Clear,
    Reset,
    Anyway,
    Cancel,
    Search,
    Typed,
    Again,
    Hint,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyTone {
    Good,
    Warn,
    Bad,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub system: KeySystem,
    pub typing: bool,
    pub secret: bool,
    pub inside: bool,
    pub stamp: u32,
    pub down: Vec<(String, u32)>,
    pub trail: Vec<KeyHit>,
    pub flash: Option<bool>,
    pub lit: Option<usize>,
    pub fired: u32,
    pub hold: Option<u32>,
    pub by_key: bool,
    pub beats: bool,
    pub record: bool,
    pub got: Vec<KeyChord>,
    pub held: Vec<String>,
    pub note: Option<(KeyTone, String)>,
    pub clash: Option<String>,
    pub pressed: String,
    pub said: String,
    pub query: String,
    pub at: usize,
    pub right: usize,
    pub missed: bool,
    pub shown: bool,
    pub typed: String,
    pub slips: usize,
    pub began: f64,
    pub ended: f64,
    pub round: usize,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    pub fn is_down(&self, code: &str) -> bool {
        self.down.iter().any(|(key, _)| key == code || (code == "mod" && matches!(key.as_str(), "meta" | "ctrl")))
    }

    fn lift(&mut self, gone: impl Fn(&str) -> bool) {
        self.down.retain(|(key, _)| !gone(key));
    }

    fn push(&mut self, key: String, stamp: u32) {
        if key.is_empty() {
            return;
        }
        match self.down.iter_mut().find(|(known, _)| *known == key) {
            Some(found) => found.1 = stamp,
            None => self.down.push((key, stamp)),
        }
    }
}

pub struct Kit {
    pub(super) p: Keys<()>,
    pub(super) texts: Vec<Option<String>>,
    pub(super) uid: String,
    pub(super) mode: Mode,
    pub(super) combo: KeyCombo,
    pub(super) plan: Option<Layout>,
}

const FLAGS: [(&str, &str); 4] = [("meta", "meta"), ("control", "ctrl"), ("alt", "alt"), ("shift", "shift")];

fn later(deeds: &mut Deeds<String>, wait: u32, deed: Deed) {
    deeds.later.push((wait, Act::Keys(deed)));
}

fn tell(deeds: &mut Deeds<String>, to: &Option<Tell>, text: String) {
    if let Some(to) = to.clone() {
        deeds.call(move || to(text));
    }
}

pub fn chord_of(hit: &KeyHit, system: KeySystem) -> KeyChord {
    let own = |flag: &str| match (flag, system) {
        ("meta", KeySystem::Apple) | ("ctrl", KeySystem::Other) => "mod".to_string(),
        (flag, _) => flag.to_string(),
    };
    let order = ["mod", "ctrl", "meta", "alt", "shift"];
    let mut keys: KeyChord = hit.flags().into_iter().map(own).collect();
    keys.sort_by_key(|key| order.iter().position(|name| name == key));
    let best = hit.best();
    if !is_modifier(&best) {
        if hit.shift && best.chars().count() == 1 && !best.chars().all(char::is_alphanumeric) && hit.name() == best {
            keys.retain(|key| key != "shift");
        }
        keys.push(best);
    }
    keys
}

pub fn speed(letters: usize, millis: f64) -> usize {
    if millis < 500.0 {
        return 0;
    }
    (letters as f64 / 5.0 / (millis / 60_000.0)).round() as usize
}

impl Kit {
    pub(super) fn new(p: Keys<()>, texts: Vec<Option<String>>, uid: &str) -> Kit {
        let mode = p.mode();
        let texts = if texts.is_empty() && mode == Mode::Caps { p.value.clone().map(Some).into_iter().collect() } else { texts };
        let plan = p.board.as_deref().and_then(|board| layout(board, p.layout.as_deref().unwrap_or_default()));
        let combo = p.combo(&texts);
        Kit { mode, combo, plan, texts, uid: uid.to_string(), p }
    }

    pub fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }

    pub fn draw<N>(&self, mood: &Mood, value: &str, own: Vec<N>, rich: bool) -> Part<N> {
        super::draw::draw(self, mood, value, own, rich)
    }

    pub(super) fn system(&self, mood: &Mood) -> KeySystem {
        let fixed = self.p.fixed();
        if fixed != KeySystem::Unknown {
            return fixed;
        }
        match &self.plan {
            Some(plan) if plan.apple => KeySystem::Apple,
            _ => mood.system,
        }
    }

    pub(super) fn target(&self) -> Option<&str> {
        self.p.practice.as_deref().filter(|text| self.mode == Mode::Board && !text.is_empty())
    }

    pub(super) fn holds(&self) -> Option<u32> {
        self.p.hold.map(|seconds| (seconds.get().clamp(0.3, 10.0) * 1000.0) as u32)
    }

    pub(super) fn patience(&self) -> u32 {
        self.p.timeout.map_or(1500, |time| if time.get() < 20.0 { time.get() * 1000.0 } else { time.get() }.clamp(300.0, 20_000.0) as u32)
    }

    pub(super) fn done(&self, mood: &Mood, way: usize) -> usize {
        let Some(steps) = self.combo.ways.get(way) else { return 0 };
        let matches = steps.len() >= mood.trail.len() && steps.iter().zip(&mood.trail).all(|(keys, hit)| hit.is(keys, self.system(mood)));
        if matches { mood.trail.len() } else { 0 }
    }

    fn calm(&self, mood: &mut Mood, deeds: &mut Deeds<String>, good: bool, wait: u32) {
        mood.flash = Some(good);
        let stamp = mood.next();
        mood.fired = stamp;
        later(deeds, wait, Deed::Calm(stamp));
    }

    fn wait(&self, mood: &mut Mood, deeds: &mut Deeds<String>) {
        mood.flash = None;
        let stamp = mood.next();
        mood.fired = stamp;
        later(deeds, self.patience(), Deed::Lapse(stamp));
    }

    fn fire(&self, mood: &mut Mood, deeds: &mut Deeds<String>) {
        if self.p.off() {
            return;
        }
        mood.hold = None;
        self.calm(mood, deeds, true, 420);
        deeds.tone = Some(880.0);
        if let Some(run) = self.p.onpress.clone() {
            deeds.call(move || run());
        }
    }

    fn grab(&self, mood: &mut Mood, deeds: &mut Deeds<String>, by_key: bool, wait: u32) {
        let stamp = mood.next();
        (mood.hold, mood.by_key, mood.beats) = (Some(stamp), by_key, false);
        later(deeds, wait, Deed::Full(stamp));
        if by_key && !mood.inside {
            later(deeds, 750, Deed::Check(stamp));
        }
    }

    fn follow(&self, mood: &mut Mood, hit: &KeyHit, ways: &[Vec<KeyChord>], system: KeySystem) -> (Option<usize>, bool) {
        let fits = |trail: &[KeyHit], way: &Vec<KeyChord>| way.len() >= trail.len() && way.iter().zip(trail).all(|(keys, hit)| hit.is(keys, system));
        mood.trail.push(hit.clone());
        if !ways.iter().any(|way| fits(&mood.trail, way)) {
            mood.trail = vec![hit.clone()];
        }
        let full = ways.iter().position(|way| way.len() == mood.trail.len() && fits(&mood.trail, way));
        let partial = ways.iter().any(|way| way.len() > mood.trail.len() && fits(&mood.trail, way));
        if full.is_some() || !partial {
            mood.trail.clear();
        }
        (full, partial)
    }

    fn sink(&self, mood: &mut Mood, deeds: &mut Deeds<String>, hit: &KeyHit) {
        let stamp = mood.next();
        let flags = hit.flags();
        mood.lift(|key| FLAGS.iter().any(|(start, name)| (key == *name || key.strip_prefix(start).is_some_and(|side| side == "left" || side == "right")) && !flags.contains(name)));
        let name = hit.name();
        for flag in &flags {
            let known = mood.down.iter().any(|(key, _)| key == flag);
            mood.push((*flag).into(), stamp);
            let start = FLAGS.iter().find(|(_, name)| name == flag).map_or("", |(start, _)| *start);
            if !known && *flag != name {
                mood.push(format!("{start}left"), stamp);
            }
            for (_, at) in mood.down.iter_mut().filter(|(key, _)| key.starts_with(start)) {
                *at = stamp;
            }
        }
        mood.push(hit.spot(), stamp);
        mood.push(name.clone(), stamp);
        mood.push(hit.code.to_lowercase(), stamp);
        if !mood.inside || (hit.meta && !is_modifier(&name)) {
            later(deeds, if is_modifier(&name) { 700 } else if hit.again { 160 } else { 210 }, Deed::Rest(stamp));
        }
    }

    fn heard(&self, mood: &mut Mood, deeds: &mut Deeds<String>, hit: &KeyHit) {
        if mood.secret || (mood.typing && !mood.inside && !self.p.has("typing")) || hit.key.is_empty() {
            return;
        }
        self.sink(mood, deeds, hit);
        if hit.again {
            mood.beats = true;
            return;
        }
        let system = self.system(mood);
        let name = hit.name();
        let alone = is_modifier(&name);
        match self.mode {
            Mode::Caps if self.p.onpress.is_some() || self.p.has("practice") => {
                let native = mood.inside && self.p.onpress.is_some() && matches!(name.as_str(), "enter" | "space");
                let wants_alone = self.combo.ways.iter().flatten().any(|keys| keys.iter().all(|key| is_modifier(key)));
                if native || mood.hold.is_some() || (alone && !wants_alone) {
                    return;
                }
                let (full, partial) = self.follow(mood, hit, &self.combo.ways, system);
                if full.is_some() {
                    if self.p.has("practice") {
                        mood.right += 1;
                        mood.pressed = String::new();
                        mood.said = format!("Right. {}", self.combo.spoken(system));
                        self.calm(mood, deeds, true, 1100);
                        deeds.tone = Some(880.0);
                        if let Some(run) = self.p.onpress.clone() {
                            deeds.call(move || run());
                        }
                        return;
                    }
                    match self.holds() {
                        Some(wait) => self.grab(mood, deeds, true, wait),
                        None => self.fire(mood, deeds),
                    }
                } else if partial {
                    self.wait(mood, deeds);
                } else if self.p.has("practice") {
                    let keys = KeyCombo { ways: vec![vec![chord_of(hit, system)]] };
                    mood.pressed = keys.text();
                    mood.said = format!("That was {}", keys.spoken(system));
                    self.calm(mood, deeds, false, 1600);
                    deeds.tone = Some(220.0);
                }
            }
            Mode::Caps => deeds.tone = Some(640.0),
            Mode::Board => {
                deeds.tone = Some(if name == "space" { 420.0 } else { 640.0 });
                if self.p.onkey.is_some() && self.target().is_none() {
                    let text = if name.chars().count() == 1 { hit.key.clone() } else { name };
                    tell(deeds, &self.p.onkey, text);
                }
            }
            Mode::Sheet if !alone => {
                let rows = self.p.rows.as_ref().map_or(&[][..], |rows| &rows.0);
                let ways: Vec<(usize, Vec<KeyChord>)> = rows.iter().enumerate().filter(|(_, row)| !row.off).flat_map(|(at, row)| KeyCombo::read(&row.keys).ways.into_iter().map(move |way| (at, way))).collect();
                let plain: Vec<Vec<KeyChord>> = ways.iter().map(|(_, way)| way.clone()).collect();
                let (full, partial) = self.follow(mood, hit, &plain, system);
                if let Some(at) = full {
                    self.choose(mood, deeds, ways[at].0);
                } else if partial {
                    self.wait(mood, deeds);
                }
            }
            Mode::Quiz if !alone && mood.round > 0 && mood.flash.is_none() => self.answer(mood, deeds, hit),
            _ => {}
        }
    }

    fn choose(&self, mood: &mut Mood, deeds: &mut Deeds<String>, at: usize) {
        let Some(row) = self.p.rows.as_ref().and_then(|rows| rows.0.get(at)).filter(|row| !row.off) else { return };
        mood.lit = Some(at);
        mood.said = row.text.clone();
        self.calm(mood, deeds, true, 900);
        deeds.tone = Some(880.0);
        if let Some(run) = row.run.clone() {
            deeds.call(move || run());
        }
    }

    pub(super) fn questions(&self) -> &[(String, String)] {
        self.p.quiz.as_ref().map_or(&[], |quiz| &quiz.0)
    }

    fn answer(&self, mood: &mut Mood, deeds: &mut Deeds<String>, hit: &KeyHit) {
        let system = self.system(mood);
        let Some((_, keys)) = self.questions().get(mood.at) else { return };
        let combo = KeyCombo::read(keys);
        let (full, partial) = self.follow(mood, hit, &combo.ways, system);
        if full.is_some() {
            if !mood.missed && !mood.shown {
                mood.right += 1;
            }
            mood.pressed = String::new();
            mood.said = format!("Right. {}", combo.spoken(system));
            self.calm(mood, deeds, true, 850);
            deeds.tone = Some(880.0);
        } else if partial {
            self.wait(mood, deeds);
        } else {
            mood.missed = true;
            let keys = KeyCombo { ways: vec![vec![chord_of(hit, system)]] };
            mood.pressed = keys.text();
            mood.said = format!("Not {}", keys.spoken(system));
            self.calm(mood, deeds, false, 1000);
            deeds.tone = Some(220.0);
        }
    }

    fn turn(&self, mood: &mut Mood, deeds: &mut Deeds<String>) {
        mood.at += 1;
        (mood.missed, mood.shown) = (false, false);
        mood.pressed = String::new();
        mood.trail.clear();
        let all = self.questions().len();
        if mood.at >= all {
            mood.said = format!("{} of {all} right", mood.right);
            tell(deeds, &self.p.ondone, mood.right.to_string());
        }
    }

    fn accept(&self, mood: &mut Mood, deeds: &mut Deeds<String>, text: String) {
        let system = self.system(mood);
        let combo = KeyCombo::read(&text);
        (mood.record, mood.clash) = (false, None);
        mood.got.clear();
        mood.held.clear();
        mood.note = reserved(&combo, system).map(|why| (KeyTone::Warn, why));
        mood.said = if combo.is_empty() { "No shortcut".into() } else { format!("Set to {}", combo.spoken(system)) };
        deeds.value = Some(text.clone());
        deeds.tone = Some(760.0);
        tell(deeds, &self.p.onchange, text);
    }

    fn close(&self, mood: &mut Mood, deeds: &mut Deeds<String>, value: &str) {
        let text = KeyCombo { ways: vec![std::mem::take(&mut mood.got)] }.text();
        mood.record = false;
        mood.held.clear();
        if text.is_empty() {
            mood.note = None;
            mood.said = String::new();
            return;
        }
        let system = self.system(mood);
        let taken = self.p.taken.iter().flat_map(|taken| &taken.0).find(|(keys, _)| same(keys, &text, system) && !same(keys, value, system));
        match taken {
            Some((_, who)) => {
                mood.note = Some((KeyTone::Bad, format!("{} is already used for {who}.", KeyCombo::read(&text).spoken(system))));
                mood.clash = Some(text);
                deeds.tone = Some(220.0);
            }
            None => self.accept(mood, deeds, text),
        }
    }

    fn listen(&self, mood: &mut Mood) {
        (mood.record, mood.note, mood.clash) = (true, None, None);
        mood.got.clear();
        mood.held.clear();
        mood.said = "Press the keys now. Escape cancels.".into();
    }

    fn record(&self, mood: &mut Mood, deeds: &mut Deeds<String>, value: &str, hit: &KeyHit) {
        if self.p.off() || hit.again || hit.name() == "tab" {
            return;
        }
        let bare = hit.flags().is_empty();
        let name = hit.name();
        if !mood.record {
            match name.as_str() {
                "enter" | "space" if bare => self.listen(mood),
                "backspace" | "delete" if bare && !value.is_empty() => self.accept(mood, deeds, String::new()),
                _ => {}
            }
            return;
        }
        if bare && mood.got.is_empty() && matches!(name.as_str(), "escape" | "backspace") {
            (mood.record, mood.note) = (false, None);
            mood.said = "Cancelled".into();
            if name == "backspace" {
                self.accept(mood, deeds, String::new());
            }
            return;
        }
        let system = self.system(mood);
        let keys = chord_of(hit, system);
        if is_modifier(&name) {
            mood.held = keys;
            return;
        }
        let function = name.strip_prefix('f').is_some_and(|digits| digits.parse::<u8>().is_ok());
        if self.p.has("strict") && !function && mood.got.is_empty() && !keys.iter().any(|key| is_modifier(key) && key != "shift") {
            let wanted = if system == KeySystem::Apple { "⌘, ⌃ or ⌥" } else { "Ctrl or Alt" };
            mood.note = Some((KeyTone::Warn, format!("Add {wanted}. One key alone would run while people type.")));
            return;
        }
        mood.got.push(keys);
        mood.held.clear();
        let steps = self.p.steps.map_or(1, |steps| steps.get().clamp(1.0, 4.0) as usize);
        if mood.got.len() >= steps {
            self.close(mood, deeds, value);
        } else {
            let stamp = mood.next();
            later(deeds, 1200, Deed::Done(stamp));
        }
    }

    fn typed(&self, mood: &mut Mood, deeds: &mut Deeds<String>, hit: &KeyHit) {
        let Some(target) = self.target().filter(|_| mood.ended == 0.0) else { return };
        let wanted: Vec<char> = target.chars().collect();
        let now: Vec<char> = hit.text.chars().take(wanted.len()).collect();
        if mood.began == 0.0 && !now.is_empty() {
            mood.began = hit.now;
        }
        let before = mood.typed.chars().count();
        if now.len() > before {
            mood.slips += (before..now.len()).filter(|at| now[*at] != wanted[*at]).count();
        }
        mood.typed = now.iter().collect();
        if now.len() == wanted.len() {
            mood.ended = hit.now.max(mood.began + 1.0);
            let speed = speed(wanted.len(), mood.ended - mood.began);
            mood.said = format!("{speed} words a minute, {}% right", self.exact(mood));
            tell(deeds, &self.p.ondone, speed.to_string());
        }
    }

    pub(super) fn exact(&self, mood: &Mood) -> usize {
        let count = mood.typed.chars().count();
        (count.saturating_sub(mood.slips) * 100).checked_div(count).unwrap_or(100)
    }

    pub fn act(&self, mood: &mut Mood, value: &str, deed: &Deed, hit: &KeyHit) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let still = |mood: &Mood, stamp: &u32| mood.fired == *stamp;
        match deed {
            Deed::System(name) => mood.system = KeySystem::read(name),
            Deed::Typing(on) => mood.typing = *on,
            Deed::Secret(on) => mood.secret = *on,
            Deed::In => mood.inside = true,
            Deed::Out => {
                mood.inside = false;
                mood.down.clear();
                if mood.hold.is_some() {
                    mood.hold = None;
                }
            }
            Deed::Heard => self.heard(mood, &mut deeds, hit),
            Deed::Down => {
                let native = matches!(hit.name().as_str(), "enter" | "space");
                if let Some(wait) = self.holds().filter(|_| native && !hit.again && mood.hold.is_none() && !self.p.off()) {
                    self.grab(mood, &mut deeds, true, wait);
                }
            }
            Deed::Up => {
                let (name, spot, code) = (hit.name(), hit.spot(), hit.code.to_lowercase());
                let meta = name == "meta";
                let letter = |key: &str| !FLAGS.iter().any(|(start, flag)| key == *flag || key.starts_with(start));
                mood.lift(|key| key == name || key == spot || key == code || (meta && letter(key)));
                if mood.by_key {
                    mood.hold = None;
                }
            }
            Deed::Rest(stamp) => {
                let before = mood.down.len();
                mood.down.retain(|(_, at)| at != stamp);
                if before != mood.down.len() && mood.by_key && mood.beats && !mood.inside {
                    mood.hold = None;
                }
            }
            Deed::Lapse(stamp) if still(mood, stamp) => mood.trail.clear(),
            Deed::Click if self.p.hold.is_none() => self.fire(mood, &mut deeds),
            Deed::Grab => {
                if let Some(wait) = self.holds().filter(|_| !self.p.off()) {
                    self.grab(mood, &mut deeds, false, wait);
                }
            }
            Deed::Drop if !mood.by_key => mood.hold = None,
            Deed::Check(stamp) if mood.hold == Some(*stamp) && !mood.beats && !mood.inside => mood.hold = None,
            Deed::Full(stamp) if mood.hold == Some(*stamp) => self.fire(mood, &mut deeds),
            Deed::Calm(stamp) if still(mood, stamp) => {
                let good = mood.flash.take() == Some(true);
                mood.lit = None;
                if self.mode == Mode::Quiz && good {
                    self.turn(mood, &mut deeds);
                } else {
                    mood.pressed = String::new();
                }
            }
            Deed::Tap(id) => {
                let shift = mood.is_down("shift");
                let stamp = mood.next();
                mood.push(id.clone(), stamp);
                later(&mut deeds, 180, Deed::Rest(stamp));
                deeds.tone = Some(640.0);
                let text = self.plan.as_ref().map(|plan| plan.typed(id, shift)).unwrap_or_default();
                tell(&mut deeds, &self.p.onkey, text);
            }
            Deed::Choose(at) => self.choose(mood, &mut deeds, *at),
            Deed::Listen if !self.p.off() => {
                if mood.record {
                    self.close(mood, &mut deeds, value);
                } else {
                    self.listen(mood);
                }
            }
            Deed::Record => self.record(mood, &mut deeds, value, hit),
            Deed::Release if mood.record => mood.held = chord_of(hit, self.system(mood)).into_iter().filter(|key| is_modifier(key)).collect(),
            Deed::Leave if mood.record => self.close(mood, &mut deeds, value),
            Deed::Done(stamp) if mood.stamp == *stamp && mood.record => self.close(mood, &mut deeds, value),
            Deed::Clear => {
                self.accept(mood, &mut deeds, String::new());
                deeds.focus = Some(format!("{}-in", self.uid));
            }
            Deed::Reset => {
                self.accept(mood, &mut deeds, self.p.reset.clone().unwrap_or_default());
                deeds.focus = Some(format!("{}-in", self.uid));
            }
            Deed::Anyway => {
                if let Some(text) = mood.clash.take() {
                    self.accept(mood, &mut deeds, text);
                    deeds.focus = Some(format!("{}-in", self.uid));
                }
            }
            Deed::Cancel => {
                (mood.clash, mood.note) = (None, None);
                deeds.focus = Some(format!("{}-in", self.uid));
            }
            Deed::Search => mood.query = hit.text.clone(),
            Deed::Typed => self.typed(mood, &mut deeds, hit),
            Deed::Again => {
                let fresh = Mood { system: mood.system, typing: mood.typing, inside: mood.inside, stamp: mood.stamp, round: mood.round + 1, ..Mood::default() };
                *mood = fresh;
                if self.target().is_some() {
                    deeds.focus = Some(format!("{}-type-{}", self.uid, mood.round));
                }
            }
            Deed::Hint => mood.shown = true,
            Deed::Skip => self.turn(mood, &mut deeds),
            _ => {}
        }
        deeds
    }
}
