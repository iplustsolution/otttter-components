use std::rc::Rc;

use super::rows::{clash, clean, starts, KbdRow, Kept};
use super::words::{Voice, Word};
use super::{Kbdhelp, Shape};
use crate::kit::keycap::live::chord_of;
use crate::kit::keycap::names::{is_modifier, reserved, same, KeyChord, KeyCombo, KeyHit, KeySystem};

pub type Changer = Rc<dyn Fn(String, String)>;

pub fn changer(tell: impl Fn(String, String) + 'static) -> Changer {
    Rc::new(tell)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(String, bool),
    Typing(bool),
    Secret(bool),
    Veiled(bool),
    Busy(bool),
    Control(bool),
    Near(String, bool),
    Heard,
    Rest(u32),
    Lapse(u32),
    Clear(u32),
    Forget(u32),
    Calm(u32),
    Hush(u32),
    Toggle,
    Close(&'static str),
    Turn(bool),
    First,
    Last,
    Search,
    Wipe,
    Listen,
    Tab(usize),
    Choose(usize),
    Edit,
    Record(usize),
    Settle(u32),
    Replace,
    Cancel,
    Reset(usize),
    ResetAll,
    Undo,
    Map(usize),
    Practice,
    Show,
    Skip,
    Print,
    Copy,
    Told(bool),
    Import,
    Typed,
    Apply,
    Peek(u32),
    Up,
    Gone,
    Layer(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Print,
    Copy(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quiz {
    pub list: Vec<usize>,
    pub at: usize,
    pub right: usize,
    pub missed: bool,
    pub shown: bool,
    pub flash: Option<bool>,
    pub pressed: String,
    pub weak: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Take {
    pub row: usize,
    pub got: Vec<KeyChord>,
    pub held: KeyChord,
    pub clash: Option<(String, usize)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub awake: bool,
    pub touch: bool,
    pub system: KeySystem,
    pub typing: bool,
    pub secret: bool,
    pub veiled: bool,
    pub busy: bool,
    pub control: bool,
    pub near: Vec<String>,
    pub stamp: u32,
    pub fired: u32,
    pub trail: Vec<KeyHit>,
    pub pend: Option<usize>,
    pub asks: Vec<(u32, Option<usize>)>,
    pub down: Vec<(String, u32)>,
    pub lit: Option<usize>,
    pub once: bool,
    pub reason: &'static str,
    pub query: String,
    pub listen: bool,
    pub heard: String,
    pub tab: usize,
    pub edit: bool,
    pub take: Option<Take>,
    pub warn: Option<usize>,
    pub undo: Option<Vec<(String, String)>>,
    pub note: Option<(bool, String)>,
    pub noted: u32,
    pub said: String,
    pub quiz: Option<Quiz>,
    pub text: Option<String>,
    pub peek: bool,
    pub hold: Option<u32>,
    pub layer: String,
}

impl Mood {
    fn next(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }
}

#[derive(Default)]
pub struct Out {
    pub kept: Option<Kept>,
    pub open: Option<bool>,
    pub focus: Option<String>,
    pub leave: Option<String>,
    pub bring: Option<String>,
    pub wish: Option<Wish>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Deed)>,
}

pub struct Kit {
    pub p: Kbdhelp<()>,
    pub rows: Vec<KbdRow>,
    pub voice: Voice,
    pub uid: String,
    pub shape: Shape,
    pub rich: bool,
    pub trigger: bool,
}

pub struct Group {
    pub name: String,
    pub here: bool,
    pub at: usize,
    pub rows: Vec<usize>,
}

const HANDS: [&str; 14] = ["click", "rightclick", "middleclick", "doubleclick", "scroll", "scrollup", "scrolldown", "drag", "tap", "fn", "globe", "power", "arrows", "lock"];
const BARE: [&str; 7] = ["enter", "space", "arrowup", "arrowdown", "arrowleft", "arrowright", "tab"];

fn way_text(way: &[KeyChord]) -> String {
    KeyCombo { ways: vec![way.to_vec()] }.text()
}

impl Kit {
    pub fn system(&self, mood: &Mood) -> KeySystem {
        match self.p.system.as_deref().map(KeySystem::read) {
            Some(KeySystem::Unknown) | None => mood.system,
            Some(fixed) => fixed,
        }
    }

    pub fn hotkey(&self) -> Option<&str> {
        let hangs = self.shape.hangs() && self.rich;
        self.p.hotkey.as_deref().or(hangs.then_some("?")).filter(|keys| hangs && !keys.trim().is_empty())
    }

    pub fn hold_key(&self) -> Option<&str> {
        self.p.hold.as_deref().or((self.p.has("hold") || self.p.has("hints")).then_some("mod")).filter(|key| !key.trim().is_empty())
    }

    fn patience(&self) -> u32 {
        self.p.timeout.map_or(1500, |time| if time.get() < 20.0 { time.get() * 1000.0 } else { time.get() }.clamp(300.0, 20_000.0) as u32)
    }

    pub fn wait(&self) -> u32 {
        self.patience()
    }

    pub fn active(&self, mood: &Mood, row: &KbdRow) -> bool {
        row.scope.is_empty() || self.named(row) || mood.near.contains(&row.scope)
    }

    fn named(&self, row: &KbdRow) -> bool {
        self.p.scope.as_ref().is_some_and(|scope| scope.0.iter().flat_map(|name| name.split(',')).any(|name| name.trim() == row.scope))
    }

    pub fn runs(&self, row: &KbdRow) -> bool {
        self.rich && !row.off && (row.run.is_some() || self.p.onrun.is_some())
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for row in &self.rows {
            if !names.contains(&row.group.as_str()) {
                names.push(&row.group);
            }
        }
        names
    }

    pub fn has_tabs(&self) -> bool {
        self.p.has("tabs") && self.names().len() > 1
    }

    pub fn groups(&self, mood: &Mood, kept: &Kept) -> Vec<Group> {
        let system = self.system(mood);
        let query = mood.query.trim();
        let free = !query.is_empty() || mood.listen;
        let mut all: Vec<Group> = self.names().into_iter().enumerate().map(|(at, name)| Group { name: name.to_string(), here: false, at: at + 1, rows: Vec::new() }).collect();
        for (at, row) in self.rows.iter().enumerate() {
            let keys = kept.keys(row);
            let found = match (mood.listen, mood.heard.as_str()) {
                (true, "") => true,
                (true, heard) => starts(keys, heard, system),
                _ => query.is_empty() || row.finds(keys, query),
            };
            if let Some(group) = all.iter_mut().find(|group| found && group.name == row.group) {
                group.rows.push(at);
                group.here |= !row.scope.is_empty() && self.active(mood, row);
            }
        }
        all.retain(|group| !group.rows.is_empty() && (free || !self.rich || !self.has_tabs() || mood.tab == 0 || group.at == mood.tab));
        all.sort_by_key(|group| !group.here);
        all
    }

    pub fn doubles(&self, kept: &Kept, at: usize, system: KeySystem) -> Option<usize> {
        let row = &self.rows[at];
        if row.off || !(self.p.has("live") || self.p.has("edit")) {
            return None;
        }
        let keys = kept.keys(row);
        self.rows.iter().enumerate().find(|(other, two)| *other != at && !two.off && clash(row, two) && same(keys, kept.keys(two), system)).map(|(other, _)| other)
    }

    pub fn slow(&self, kept: &Kept) -> Option<(usize, u32)> {
        let mut best: Option<(usize, u32)> = None;
        for (id, keys, clicks) in &kept.used {
            let row = self.rows.iter().position(|row| row.id == *id && !row.off && !KeyCombo::read(kept.keys(row)).is_empty());
            if let Some(at) = row.filter(|_| *keys == 0 && *clicks >= 3 && best.map_or(true, |(_, most)| *clicks > most)) {
                best = Some((at, *clicks));
            }
        }
        best
    }

    pub fn next_keys(&self, mood: &Mood, kept: &Kept) -> Vec<(usize, Vec<KeyChord>)> {
        if mood.trail.is_empty() {
            return Vec::new();
        }
        let system = self.system(mood);
        self.ways(mood, kept)
            .into_iter()
            .filter(|(_, way)| way.len() > mood.trail.len() && way.iter().zip(&mood.trail).all(|(keys, hit)| hit.is(keys, system)))
            .map(|(at, way)| (at, way[mood.trail.len()..].to_vec()))
            .collect()
    }

    pub fn done(&self, mood: &Mood, way: &[KeyChord]) -> usize {
        let fits = way.len() > mood.trail.len() && way.iter().zip(&mood.trail).all(|(keys, hit)| hit.is(keys, self.system(mood)));
        if fits { mood.trail.len() } else { 0 }
    }

    fn ways(&self, mood: &Mood, kept: &Kept) -> Vec<(usize, Vec<KeyChord>)> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.off && self.active(mood, row))
            .flat_map(|(at, row)| KeyCombo::read(kept.keys(row)).ways.into_iter().map(move |way| (at, way)))
            .collect()
    }

    fn calm(&self, mood: &mut Mood, out: &mut Out, wait: u32) {
        let stamp = mood.next();
        mood.fired = stamp;
        out.later.push((wait, Deed::Calm(stamp)));
    }

    fn tell(&self, mood: &mut Mood, out: &mut Out, good: bool, text: String) {
        mood.said = text.clone();
        mood.note = Some((good, text));
        let stamp = mood.next();
        mood.noted = stamp;
        out.later.push((6000, Deed::Hush(stamp)));
    }

    fn run(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, at: usize, by_keys: bool) {
        let Some(row) = self.rows.get(at).filter(|row| self.runs(row)) else { return };
        if let Some(run) = row.run.clone() {
            out.calls.push(Box::new(move || run()));
        }
        if let Some(tell) = self.p.onrun.clone() {
            let id = row.id.clone();
            out.calls.push(Box::new(move || tell(id)));
        }
        if self.p.has("counts") {
            let mut new = kept.clone();
            new.count(&row.id, by_keys);
            out.kept = Some(new);
        }
        mood.said = row.text.clone();
    }

    fn light(&self, mood: &mut Mood, out: &mut Out, at: usize) {
        mood.lit = Some(at);
        mood.said = self.rows[at].text.clone();
        if mood.tab > 0 {
            mood.tab = self.names().iter().position(|name| *name == self.rows[at].group).map_or(0, |place| place + 1);
        }
        out.bring = Some(format!("{}-r{at}", self.uid));
        self.calm(mood, out, 1400);
    }

    fn follow(&self, mood: &mut Mood, hit: &KeyHit, ways: &[(usize, Vec<KeyChord>)]) -> (Option<usize>, bool) {
        let system = self.system(mood);
        let fits = |trail: &[KeyHit], way: &[KeyChord]| way.len() >= trail.len() && way.iter().zip(trail).all(|(keys, hit)| hit.is(keys, system));
        mood.trail.push(hit.clone());
        if !ways.iter().any(|(_, way)| fits(&mood.trail, way)) {
            mood.trail = vec![hit.clone()];
        }
        let long = mood.trail.len();
        let full = ways.iter().find(|(_, way)| way.len() == long && fits(&mood.trail, way)).map(|(at, _)| *at);
        let more = ways.iter().any(|(_, way)| way.len() > long && fits(&mood.trail, way));
        if !more {
            mood.trail.clear();
        }
        (full, more)
    }

    fn sink(&self, mood: &mut Mood, out: &mut Out, hit: &KeyHit) {
        if self.p.board_name().is_none() || !self.p.has("live") {
            return;
        }
        let stamp = mood.next();
        for key in [hit.spot(), hit.name(), hit.code.to_lowercase()] {
            mood.down.retain(|(known, _)| *known != key);
            if !key.is_empty() {
                mood.down.push((key, stamp));
            }
        }
        out.later.push((if is_modifier(&hit.name()) { 700 } else { 220 }, Deed::Rest(stamp)));
    }

    fn arm(&self, mood: &mut Mood, out: &mut Out, hit: &KeyHit) {
        mood.hold = None;
        let Some(key) = self.hold_key() else { return };
        let wanted = KeyCombo::read(key).ways.concat().concat();
        let alone = hit.flags().len() <= 1 && !hit.again;
        if alone && hit.is(&wanted, self.system(mood)) && !mood.typing && !mood.busy && !mood.veiled {
            let stamp = mood.next();
            mood.hold = Some(stamp);
            out.focus = Some(format!("{}-hold", self.uid));
            out.later.push((550, Deed::Peek(stamp)));
        }
    }

    fn drop_hold(&self, mood: &mut Mood, out: &mut Out) {
        if mood.hold.take().is_some() || mood.peek {
            out.leave = Some(format!("{}-hold", self.uid));
        }
        mood.peek = false;
    }

    fn heard(&self, mood: &mut Mood, kept: &Kept, open: bool, out: &mut Out, hit: &KeyHit) {
        let name = hit.name();
        if mood.secret || hit.key.is_empty() || matches!(name.as_str(), "process" | "unidentified" | "dead") {
            return;
        }
        self.sink(mood, out, hit);
        if hit.again {
            return;
        }
        if mood.take.is_some() {
            return self.record(mood, kept, out, hit);
        }
        let system = self.system(mood);
        let alone = is_modifier(&name);
        if mood.quiz.is_some() && (open || !self.shape.hangs()) {
            if name == "escape" && hit.flags().is_empty() {
                mood.quiz = None;
            } else if !alone && !(mood.control && name == "tab") {
                self.answer(mood, kept, out, hit);
            }
            return;
        }
        if mood.listen {
            if name == "escape" {
                (mood.listen, mood.heard) = (false, String::new());
            } else if !alone {
                mood.heard = way_text(&[chord_of(hit, system)]);
            }
            return;
        }
        if open && self.shape.hangs() {
            return self.heard_open(mood, kept, out, hit);
        }
        if alone {
            self.arm(mood, out, hit);
            return;
        }
        self.drop_hold(mood, out);
        if mood.veiled {
            return;
        }
        let command = hit.ctrl != hit.meta || hit.alt;
        if let Some(keys) = self.hotkey() {
            let combo = KeyCombo::read(keys);
            if combo.ways.iter().any(|way| way.len() == 1 && hit.is(&way[0], system)) && (!mood.typing || command) {
                mood.trail.clear();
                if command {
                    out.open = Some(true);
                } else {
                    self.probe(mood, out, None);
                }
                return;
            }
        }
        let lone = hit.flags().is_empty() && BARE.contains(&name.as_str());
        let ways: Vec<(usize, Vec<KeyChord>)> = self
            .ways(mood, kept)
            .into_iter()
            .filter(|(at, _)| (self.runs(&self.rows[*at]) || !self.shape.hangs()) && (!mood.typing || self.rows[*at].always) && !(lone && mood.control))
            .collect();
        if ways.is_empty() {
            return;
        }
        mood.pend = None;
        let (full, more) = self.follow(mood, hit, &ways);
        match (full, more) {
            (Some(at), false) => self.ask(mood, kept, out, at),
            (_, true) => {
                mood.pend = full;
                let stamp = mood.next();
                mood.fired = stamp;
                out.later.push((self.patience(), Deed::Lapse(stamp)));
            }
            _ => {}
        }
    }

    fn ask(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, at: usize) {
        if self.rows[at].always {
            self.fire(mood, kept, out, at);
        } else {
            self.probe(mood, out, Some(at));
        }
    }

    fn probe(&self, mood: &mut Mood, out: &mut Out, target: Option<usize>) {
        let stamp = mood.next();
        mood.asks.push((stamp, target));
        out.later.push((600, Deed::Forget(stamp)));
    }

    fn fire(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, at: usize) {
        self.run(mood, kept, out, at, true);
        if !self.shape.hangs() {
            self.light(mood, out, at);
            out.bring = None;
        }
    }

    fn heard_open(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, hit: &KeyHit) {
        let name = hit.name();
        let system = self.system(mood);
        if name == "escape" {
            if mood.query.is_empty() {
                mood.reason = "escape";
                out.open = Some(false);
            } else {
                mood.query = String::new();
            }
            return;
        }
        let command = hit.ctrl != hit.meta || hit.alt;
        if is_modifier(&name) || (mood.typing && !command) || name == "tab" || (mood.control && hit.flags().is_empty() && BARE.contains(&name.as_str())) {
            return;
        }
        if self.hotkey().is_some_and(|keys| KeyCombo::read(keys).ways.iter().any(|way| way.len() == 1 && hit.is(&way[0], system))) {
            mood.reason = "key";
            out.open = Some(false);
            return;
        }
        let ways: Vec<(usize, Vec<KeyChord>)> = self.rows.iter().enumerate().flat_map(|(at, row)| KeyCombo::read(kept.keys(row)).ways.into_iter().map(move |way| (at, way))).collect();
        let (full, more) = self.follow(mood, hit, &ways);
        if let Some(at) = full {
            mood.query = String::new();
            self.light(mood, out, at);
        } else if more {
            let stamp = mood.next();
            mood.fired = stamp;
            out.later.push((self.patience(), Deed::Lapse(stamp)));
        }
    }

    fn key_id(&self, at: usize) -> String {
        format!("{}-k{at}", self.uid)
    }

    fn record(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, hit: &KeyHit) {
        let system = self.system(mood);
        let Some(take) = mood.take.as_mut().filter(|take| take.clash.is_none()) else { return };
        let name = hit.name();
        let bare = hit.flags().is_empty() && take.got.is_empty();
        if bare && matches!(name.as_str(), "escape" | "tab") {
            out.focus = Some(self.key_id(take.row));
            mood.take = None;
            return;
        }
        if bare && matches!(name.as_str(), "backspace" | "delete") {
            let row = take.row;
            return self.accept(mood, kept, out, row, String::new());
        }
        let keys = chord_of(hit, system);
        if is_modifier(&name) {
            take.held = keys;
            return;
        }
        take.held.clear();
        let command = keys.iter().any(|key| is_modifier(key) && key != "shift");
        take.got.push(keys);
        if command || take.got.len() >= 2 {
            self.finish(mood, kept, out);
        } else {
            let stamp = mood.next();
            out.later.push((1000, Deed::Settle(stamp)));
        }
    }

    fn finish(&self, mood: &mut Mood, kept: &Kept, out: &mut Out) {
        let system = self.system(mood);
        let Some(take) = mood.take.as_mut() else { return };
        let text = way_text(&take.got);
        let row = &self.rows[take.row];
        let rival = self.rows.iter().enumerate().find(|(at, two)| *at != take.row && !two.off && clash(row, two) && starts(&text, kept.keys(two), system)).map(|(at, _)| at);
        let opens = self.hotkey().is_some_and(|keys| same(keys, &text, system));
        match rival {
            Some(other) => {
                take.clash = Some((text, other));
                mood.said = self.voice.with(Word::Used, &self.rows[other].text);
                out.focus = Some(format!("{}-no", self.uid));
            }
            None if opens => {
                let at = take.row;
                mood.take = None;
                out.focus = Some(self.key_id(at));
                self.tell(mood, out, false, self.voice.with(Word::Used, &self.voice.say(Word::Title)));
            }
            None => {
                let at = take.row;
                self.accept(mood, kept, out, at, text);
            }
        }
    }

    fn accept(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, at: usize, text: String) {
        let system = self.system(mood);
        let row = &self.rows[at];
        mood.take = None;
        out.focus = Some(self.key_id(at));
        let Some(text) = clean(&text).filter(|_| !row.fixed) else { return };
        let mut new = out.kept.take().unwrap_or_else(|| kept.clone());
        new.set(row, text.clone());
        let combo = KeyCombo::read(&text);
        mood.warn = reserved(&combo, system).map(|_| at);
        mood.said = if combo.is_empty() { self.voice.say(Word::Unset) } else { format!("{}: {}", row.text, combo.spoken(system)) };
        self.told(out, row, text);
        out.kept = Some(new);
        mood.lit = Some(at);
        self.calm(mood, out, 1400);
    }

    fn told(&self, out: &mut Out, row: &KbdRow, keys: String) {
        if let Some(tell) = self.p.onchange.clone() {
            let id = row.id.clone();
            out.calls.push(Box::new(move || tell(id, keys)));
        }
    }

    fn whole(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, new: Kept) {
        let moved: Vec<&KbdRow> = self.rows.iter().filter(|row| kept.keys(row) != new.keys(row)).collect();
        for row in &moved {
            self.told(out, row, KeyCombo::read(new.keys(row)).text());
        }
        mood.undo = Some(kept.own.clone());
        mood.warn = None;
        self.tell(mood, out, true, self.voice.count(Word::Applied, moved.len(), 0));
        out.kept = Some(new);
    }

    pub fn can_press(&self, row: &KbdRow, keys: &str) -> bool {
        let combo = KeyCombo::read(keys);
        let real = |key: &String| !HANDS.contains(&key.as_str()) && !key.starts_with("pad.");
        !row.off && !combo.is_empty() && combo.ways[0].iter().all(|chord| chord.iter().all(real) && chord.iter().any(|key| !is_modifier(key))) && KeyCombo::read(keys).ways[0] != [["escape"]]
            && [KeySystem::Apple, KeySystem::Other].into_iter().all(|system| reserved(&combo, system).is_none())
    }

    fn start(&self, mood: &mut Mood, kept: &Kept) {
        let mut list: Vec<usize> = self.rows.iter().enumerate().filter(|(_, row)| self.can_press(row, kept.keys(row))).map(|(at, _)| at).collect();
        list.sort_by_key(|at| kept.known.contains(&self.rows[*at].id));
        list.truncate(12);
        mood.trail.clear();
        mood.quiz = (!list.is_empty()).then(|| Quiz { list, ..Quiz::default() });
    }

    fn answer(&self, mood: &mut Mood, kept: &Kept, out: &mut Out, hit: &KeyHit) {
        let system = self.system(mood);
        let Some(quiz) = mood.quiz.clone() else { return };
        let Some(at) = quiz.list.get(quiz.at).copied().filter(|_| quiz.flash != Some(true)) else { return };
        let ways: Vec<(usize, Vec<KeyChord>)> = KeyCombo::read(kept.keys(&self.rows[at])).ways.into_iter().map(|way| (at, way)).collect();
        if mood.control && hit.flags().is_empty() && matches!(hit.name().as_str(), "enter" | "space") {
            return;
        }
        let (full, more) = self.follow(mood, hit, &ways);
        let Some(quiz) = mood.quiz.as_mut() else { return };
        if full.is_some() {
            let clean = !quiz.missed && !quiz.shown;
            quiz.flash = Some(true);
            quiz.pressed = String::new();
            if clean {
                quiz.right += 1;
                let id = &self.rows[at].id;
                if !kept.known.contains(id) {
                    let mut new = kept.clone();
                    new.known.push(id.clone());
                    out.kept = Some(new);
                }
            } else if !quiz.weak.contains(&at) {
                quiz.weak.push(at);
            }
            mood.said = self.voice.say(Word::Right);
            self.calm(mood, out, 700);
        } else if more {
            quiz.flash = None;
            let stamp = mood.next();
            mood.fired = stamp;
            out.later.push((self.patience(), Deed::Lapse(stamp)));
        } else {
            (quiz.missed, quiz.flash) = (true, Some(false));
            quiz.pressed = way_text(&[chord_of(hit, system)]);
            let heard = KeyCombo::read(&quiz.pressed).spoken(system);
            mood.said = self.voice.with(Word::Wrong, &heard);
            self.calm(mood, out, 1100);
        }
    }

    fn turn(&self, mood: &mut Mood) {
        let voice = &self.voice;
        mood.trail.clear();
        if let Some(quiz) = mood.quiz.as_mut() {
            let weak = quiz.list.get(quiz.at).copied().filter(|at| (quiz.missed || quiz.shown || quiz.flash != Some(true)) && !quiz.weak.contains(at));
            quiz.weak.extend(weak);
            quiz.at += 1;
            (quiz.missed, quiz.shown, quiz.flash) = (false, false, None);
            quiz.pressed = String::new();
            mood.said = match quiz.list.get(quiz.at) {
                Some(at) => format!("{} {}", voice.say(Word::Other), self.rows[*at].text),
                None => voice.count(Word::Score, quiz.right, quiz.list.len()),
            };
        }
    }

    pub fn act(&self, mood: &mut Mood, kept: &Kept, open: bool, deed: &Deed, hit: &KeyHit) -> Out {
        let mut out = Out::default();
        let find = format!("{}-find", self.uid);
        match deed {
            Deed::Wake(name, touch) => (mood.awake, mood.system, mood.touch) = (true, KeySystem::read(name), *touch),
            Deed::Typing(on) => mood.typing = *on,
            Deed::Secret(on) => mood.secret = *on,
            Deed::Veiled(on) => mood.veiled = *on,
            Deed::Busy(on) => mood.busy = *on,
            Deed::Control(on) => mood.control = *on,
            Deed::Near(name, on) => {
                mood.near.retain(|known| known != name);
                if *on {
                    mood.near.push(name.clone());
                }
            }
            Deed::Heard => self.heard(mood, kept, open, &mut out, hit),
            Deed::Rest(stamp) => mood.down.retain(|(_, at)| at != stamp),
            Deed::Lapse(stamp) if mood.fired == *stamp => {
                mood.trail.clear();
                if let Some(at) = mood.pend.take() {
                    self.ask(mood, kept, &mut out, at);
                }
            }
            Deed::Clear(stamp) => {
                if let Some(place) = mood.asks.iter().position(|(known, _)| known == stamp) {
                    match mood.asks.remove(place).1 {
                        Some(at) => self.fire(mood, kept, &mut out, at),
                        None => out.open = Some(true),
                    }
                }
            }
            Deed::Forget(stamp) => mood.asks.retain(|(known, _)| known != stamp),
            Deed::Calm(stamp) if mood.fired == *stamp => {
                mood.lit = None;
                match mood.quiz.as_mut().map(|quiz| quiz.flash) {
                    Some(Some(true)) => self.turn(mood),
                    Some(_) => {
                        if let Some(quiz) = mood.quiz.as_mut() {
                            (quiz.flash, quiz.pressed) = (None, String::new());
                        }
                    }
                    None => {}
                }
            }
            Deed::Hush(stamp) if mood.noted == *stamp => (mood.note, mood.undo) = (None, None),
            Deed::Toggle => {
                mood.reason = "button";
                out.open = Some(!open);
            }
            Deed::Close(reason) => {
                mood.reason = reason;
                out.open = Some(false);
            }
            Deed::Turn(true) => {
                (mood.once, mood.reason, mood.peek, mood.hold) = (true, "", false, None);
                (mood.query, mood.listen, mood.heard, mood.tab) = (String::new(), false, String::new(), 0);
                (mood.edit, mood.take, mood.quiz, mood.text) = (false, None, None, None);
                out.focus = Some(if self.p.searches() && !mood.touch { find } else { format!("{}-box", self.uid) });
                if let Some(run) = self.p.onopen.clone() {
                    out.calls.push(Box::new(move || run()));
                }
            }
            Deed::Turn(false) if mood.once => {
                mood.trail.clear();
                mood.take = None;
                out.focus = self.p.back.clone().or(self.trigger.then(|| format!("{}-go", self.uid)));
                if let Some(tell) = self.p.onclose.clone() {
                    let reason = if mood.reason.is_empty() { "app" } else { mood.reason }.to_string();
                    out.calls.push(Box::new(move || tell(reason)));
                }
            }
            Deed::First => out.focus = Some(format!("{}-box", self.uid)),
            Deed::Last => out.focus = Some(format!("{}-end", self.uid)),
            Deed::Search => (mood.query, mood.listen) = (hit.text.chars().take(80).collect(), false),
            Deed::Wipe => {
                (mood.query, mood.listen, mood.heard) = (String::new(), false, String::new());
                out.focus = Some(find);
            }
            Deed::Listen => {
                (mood.listen, mood.heard, mood.query) = (!mood.listen, String::new(), String::new());
                mood.said = if mood.listen { self.voice.say(Word::Keys) } else { String::new() };
            }
            Deed::Tab(at) => mood.tab = *at,
            Deed::Choose(at) => {
                if self.shape.hangs() && open {
                    mood.reason = "run";
                    out.open = Some(false);
                } else {
                    mood.lit = Some(*at);
                    self.calm(mood, &mut out, 700);
                }
                self.run(mood, kept, &mut out, *at, false);
            }
            Deed::Edit => (mood.edit, mood.take, mood.text, mood.warn) = (!mood.edit, None, None, None),
            Deed::Record(at) if self.rows.get(*at).is_some_and(|row| !row.fixed && !row.off) => {
                mood.take = Some(Take { row: *at, ..Take::default() });
                mood.warn = None;
                mood.said = self.voice.say(Word::Press);
            }
            Deed::Settle(stamp) if mood.stamp == *stamp && mood.take.as_ref().is_some_and(|take| take.clash.is_none()) => self.finish(mood, kept, &mut out),
            Deed::Replace => {
                if let Some(take) = mood.take.clone() {
                    if let Some((text, other)) = take.clash {
                        let loser = &self.rows[other];
                        if loser.fixed {
                            mood.take = None;
                            out.focus = Some(self.key_id(take.row));
                            return out;
                        }
                        let mut new = kept.clone();
                        new.set(loser, String::new());
                        self.told(&mut out, loser, String::new());
                        out.kept = Some(new);
                        self.accept(mood, kept, &mut out, take.row, text);
                    }
                }
            }
            Deed::Cancel => {
                if let Some(take) = mood.take.take() {
                    out.focus = Some(self.key_id(take.row));
                }
            }
            Deed::Reset(at) => {
                if let Some(row) = self.rows.get(*at) {
                    let text = KeyCombo::read(&row.keys).text();
                    self.accept(mood, kept, &mut out, *at, text);
                }
            }
            Deed::ResetAll => {
                let new = Kept { own: Vec::new(), ..kept.clone() };
                self.whole(mood, kept, &mut out, new);
            }
            Deed::Undo => {
                if let Some(own) = mood.undo.take() {
                    let new = Kept { own, ..kept.clone() };
                    self.whole(mood, kept, &mut out, new);
                    mood.undo = None;
                }
            }
            Deed::Map(at) => {
                let maps = self.p.maps.clone().unwrap_or_default();
                let mut new = Kept { own: Vec::new(), ..kept.clone() };
                for (id, keys) in at.checked_sub(1).and_then(|at| maps.0.get(at)).map(|map| map.keys.clone()).unwrap_or_default() {
                    if let (Some(row), Some(keys)) = (self.rows.iter().find(|row| row.id == id && !row.fixed), clean(&keys)) {
                        new.set(row, keys);
                    }
                }
                self.whole(mood, kept, &mut out, new);
            }
            Deed::Practice => {
                if mood.quiz.as_ref().is_some_and(|quiz| quiz.at < quiz.list.len()) {
                    mood.quiz = None;
                } else {
                    self.start(mood, kept);
                }
            }
            Deed::Show => {
                if let Some(quiz) = mood.quiz.as_mut() {
                    quiz.shown = true;
                }
            }
            Deed::Skip => self.turn(mood),
            Deed::Print => out.wish = Some(Wish::Print),
            Deed::Copy => out.wish = Some(Wish::Copy(kept.share(&self.rows))),
            Deed::Told(true) => self.tell(mood, &mut out, true, self.voice.say(Word::Copied)),
            Deed::Told(false) => mood.text = Some(kept.share(&self.rows)),
            Deed::Import => {
                mood.text = if mood.text.is_some() { None } else { Some(String::new()) };
                out.focus = mood.text.is_some().then(|| format!("{}-text", self.uid));
            }
            Deed::Typed => mood.text = Some(hit.text.chars().take(20_000).collect()),
            Deed::Apply => {
                if let Some(text) = mood.text.take() {
                    let mut new = kept.clone();
                    new.take(&text, &self.rows);
                    self.whole(mood, kept, &mut out, new);
                }
            }
            Deed::Peek(stamp) if mood.hold == Some(*stamp) => (mood.peek, mood.once) = (true, true),
            Deed::Up if mood.hold.is_some() || mood.peek => self.drop_hold(mood, &mut out),
            Deed::Gone if mood.peek || mood.hold.is_some() => (mood.peek, mood.hold) = (false, None),
            Deed::Layer(name) => mood.layer = if mood.layer == *name { String::new() } else { name.clone() },
            _ => {}
        }
        out
    }
}
