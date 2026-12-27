use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;

use super::note::{clean, ToastButton, ToastFiles, ToastNote, NOTE, UNDO_MS};
use crate::{Num, Visual};

const FIELD: char = '\u{1f}';
const MOST: usize = 200;
const KEPT: usize = 50;
const MAILS: usize = 60;

pub type Ear = Rc<dyn Fn(bool) -> bool>;
pub type Seen = Option<(u64, bool, String)>;
type Run = Rc<dyn Fn(&str)>;

#[derive(Clone, Copy)]
pub struct Wire {
    pub read: fn(&str, u64) -> Seen,
    pub write: fn(&str, &str) -> u64,
    pub hear: fn(&str, Rc<dyn Fn()>) -> Ear,
    pub now: fn() -> f64,
}

struct Hand {
    queue: &'static str,
    id: u32,
    slot: String,
    run: Run,
}

struct Desk {
    queue: &'static str,
    seen: u64,
    sheet: Sheet,
    ear: Option<Ear>,
    heard: u32,
}

#[derive(Default)]
struct Station {
    wire: Option<Wire>,
    token: String,
    here: Vec<Ear>,
    hands: Vec<Hand>,
    desks: Vec<Desk>,
}

thread_local! {
    static STATION: RefCell<Station> = RefCell::new(Station::default());
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub last: u32,
    pub notes: Vec<ToastNote>,
}

impl Sheet {
    pub fn read(text: &str) -> Sheet {
        let mut parts = text.split(NOTE);
        Sheet { last: parts.next().and_then(|last| last.parse().ok()).unwrap_or_default(), notes: parts.filter_map(ToastNote::read).collect() }
    }

    pub fn write(&self) -> String {
        let mut out = self.last.to_string();
        for note in &self.notes {
            out.push(NOTE);
            out.push_str(&note.write());
        }
        out
    }
}

pub fn place(queue: &str, part: &str) -> String {
    format!("=ot-toasts{part}/{queue}")
}

pub fn presence(token: &str) -> String {
    format!("=ot-toast-here/{token}")
}

pub fn plug(wire: Wire) {
    STATION.with(|station| station.borrow_mut().wire = Some(wire));
}

fn wire() -> Option<Wire> {
    STATION.with(|station| station.borrow().wire)
}

fn with_desk<R>(queue: &'static str, run: impl FnOnce(&mut Desk) -> R) -> R {
    STATION.with(|station| {
        let mut station = station.borrow_mut();
        let at = station.desks.iter().position(|desk| desk.queue == queue).unwrap_or_else(|| {
            station.desks.push(Desk { queue, seen: 0, sheet: Sheet::default(), ear: None, heard: 0 });
            station.desks.len() - 1
        });
        run(&mut station.desks[at])
    })
}

pub fn sheet(queue: &'static str) -> (u64, Sheet) {
    let Some(wire) = wire() else { return (0, Sheet::default()) };
    let seen = with_desk(queue, |desk| desk.seen);
    let fresh = (wire.read)(&place(queue, ""), seen);
    with_desk(queue, |desk| {
        if let Some((version, _, text)) = fresh {
            desk.seen = version;
            desk.sheet = Sheet::read(&text);
        }
        (desk.seen, desk.sheet.clone())
    })
}

fn change<R>(queue: &'static str, edit: impl FnOnce(&mut Sheet) -> R) -> Option<R> {
    let wire = wire()?;
    let (_, mut now) = sheet(queue);
    let answer = edit(&mut now);
    let version = (wire.write)(&place(queue, ""), &now.write());
    with_desk(queue, |desk| {
        desk.seen = version;
        desk.sheet = now;
    });
    Some(answer)
}

pub fn past(queue: &str) -> Vec<ToastNote> {
    wire().and_then(|wire| (wire.read)(&place(queue, "-past"), 0)).map_or_else(Vec::new, |(_, _, text)| Sheet::read(&text).notes)
}

pub fn set_past(queue: &str, notes: Vec<ToastNote>) {
    if let Some(wire) = wire() {
        (wire.write)(&place(queue, "-past"), &Sheet { last: 1, notes }.write());
    }
}

fn bury(queue: &str, mut gone: Vec<ToastNote>) {
    if gone.is_empty() {
        return;
    }
    gone.reverse();
    gone.extend(past(queue));
    gone.truncate(KEPT);
    set_past(queue, gone);
}

pub fn mails(queue: &str) -> Vec<(u32, u32, String, String)> {
    let text = wire().and_then(|wire| (wire.read)(&place(queue, "-back"), 0)).map_or_else(String::new, |(_, _, text)| text);
    text.split(NOTE)
        .filter_map(|line| {
            let mut parts = line.splitn(4, FIELD);
            Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect()
}

pub fn tell(queue: &str, id: u32, slot: &str, value: &str) {
    let Some(wire) = wire() else { return };
    let mut all = mails(queue);
    let next = all.last().map_or(0, |(number, ..)| *number) + 1;
    all.push((next, id, slot.to_string(), clean(value)));
    let from = all.len().saturating_sub(MAILS);
    let text: Vec<String> = all[from..].iter().map(|(number, id, slot, value)| format!("{number}{FIELD}{id}{FIELD}{slot}{FIELD}{value}")).collect();
    (wire.write)(&place(queue, "-back"), &text.join(&NOTE.to_string()));
}

pub fn rests(queue: &str) -> Vec<String> {
    let text = wire().and_then(|wire| (wire.read)(&place(queue, "-rest"), 0)).map_or_else(String::new, |(_, _, text)| text);
    text.split_whitespace().map(Into::into).collect()
}

pub fn rest(queue: &str, host: &str, holds: bool) {
    let Some(wire) = wire() else { return };
    let mut all = rests(queue);
    if all.iter().any(|other| other == host) != holds {
        all.retain(|other| other != host);
        if holds {
            all.push(host.into());
        }
        (wire.write)(&place(queue, "-rest"), &all.join(" "));
    }
}

pub fn shut(queue: &'static str, id: u32, why: &str) -> bool {
    let gone = change(queue, |sheet| {
        let at = sheet.notes.iter().position(|note| note.id == id)?;
        Some(sheet.notes.remove(at))
    });
    let Some(Some(note)) = gone else { return false };
    if why != "again" {
        bury(queue, vec![note]);
    }
    tell(queue, id, "x", why);
    true
}

pub fn strip(queue: &'static str, token: &str) {
    let mut lost = Vec::new();
    change(queue, |sheet| {
        for note in sheet.notes.iter_mut().filter(|note| note.owner == token) {
            if note.busy() {
                lost.push(note.id);
            }
            note.buttons.retain(|button| !button.href.is_empty());
            note.choices.clear();
            note.field = None;
            note.owner.clear();
            note.hands = false;
            note.turn += 1;
        }
    });
    for id in lost {
        shut(queue, id, "left");
    }
}

pub fn count(queue: &'static str, id: u32, count: u32) {
    change(queue, |sheet| {
        if let Some(note) = sheet.notes.iter_mut().find(|note| note.id == id) {
            note.count = count;
        }
    });
}

pub fn homes(queue: &'static str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for note in sheet(queue).1.notes {
        if !note.owner.is_empty() && !found.contains(&note.owner) {
            found.push(note.owner);
        }
    }
    found
}

pub fn alive(token: &str) -> bool {
    wire().and_then(|wire| (wire.read)(&presence(token), 0)).is_some_and(|(_, others, _)| others)
}

fn here(wire: Wire) -> String {
    let standing = STATION.with(|station| {
        let station = station.borrow();
        station.here.iter().any(|ear| ear(false)).then(|| station.token.clone())
    });
    standing.unwrap_or_else(|| {
        let next = (wire.read)("=ot-toast-doors", 0).and_then(|(_, _, text)| text.parse::<u32>().ok()).unwrap_or_default() + 1;
        (wire.write)("=ot-toast-doors", &next.to_string());
        let token = next.to_string();
        let key = presence(&token);
        (wire.write)(&key, "1");
        let ears = vec![(wire.hear)(&key, Rc::new(|| {})), (wire.hear)(&key, Rc::new(|| {}))];
        STATION.with(|station| {
            let mut station = station.borrow_mut();
            station.token.clone_from(&token);
            station.here = ears;
            station.hands.clear();
        });
        token
    })
}

fn hear(queue: &'static str) {
    let heard = with_desk(queue, |desk| desk.heard);
    for (number, id, slot, value) in mails(queue).into_iter().filter(|(number, ..)| *number > heard) {
        with_desk(queue, |desk| desk.heard = number);
        let runs: Vec<Run> = STATION.with(|station| {
            let mut station = station.borrow_mut();
            let wanted = |hand: &Hand| hand.queue == queue && hand.id == id && (hand.slot == slot || slot == "x" && hand.slot == "then" && !matches!(value.as_str(), "undo" | "left"));
            let runs = station.hands.iter().filter(|hand| wanted(hand)).map(|hand| Rc::clone(&hand.run)).collect();
            if slot == "x" {
                station.hands.retain(|hand| hand.queue != queue || hand.id != id);
            }
            runs
        });
        for run in runs {
            run(&value);
        }
    }
}

fn listen(wire: Wire, queue: &'static str) {
    if with_desk(queue, |desk| desk.ear.as_ref().is_some_and(|ear| ear(false))) {
        return;
    }
    let heard = mails(queue).last().map_or(0, |(number, ..)| *number);
    let ear = (wire.hear)(&place(queue, "-back"), Rc::new(move || hear(queue)));
    with_desk(queue, |desk| {
        desk.heard = heard;
        desk.ear = Some(ear);
    });
}

fn plain(visual: Visual) -> String {
    match visual {
        Visual::Svg(text) | Visual::Text(text) => text,
    }
}

#[doc(hidden)]
pub fn open(queue: &'static str, wire: Wire) -> Toasts {
    plug(wire);
    Toasts::of(queue)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toasts {
    queue: &'static str,
    key: u32,
}

impl Toasts {
    pub fn of(queue: &'static str) -> Toasts {
        Toasts { queue, key: 0 }
    }

    pub fn key(self, key: impl AsRef<str>) -> Toasts {
        Toasts { key: crate::look::hash(key.as_ref()).max(1), ..self }
    }

    pub fn kind(self, kind: &str, title: impl Into<String>) -> Toasted {
        let Some(wire) = wire() else { return Toasted { queue: self.queue, id: 0 } };
        let mut note = ToastNote { born: (wire.now)(), key: if self.key == 0 { String::new() } else { self.key.to_string() }, ..ToastNote::new(kind, title) };
        if note.busy() {
            note.owner = here(wire);
        }
        let mut over = Vec::new();
        let made = change(self.queue, |sheet| {
            let old = sheet.notes.iter().position(|old| !note.key.is_empty() && old.key == note.key);
            if let Some(at) = old {
                note.id = sheet.notes[at].id;
                note.turn = sheet.notes[at].turn + 1;
                sheet.notes[at] = note;
                return (sheet.notes[at].id, true);
            }
            sheet.last += 1;
            note.id = sheet.last;
            sheet.notes.push(note);
            while sheet.notes.len() > MOST {
                let at = sheet.notes.iter().position(|note| note.lasts() > 0).unwrap_or(0);
                over.push(sheet.notes.remove(at));
            }
            (sheet.last, false)
        });
        bury(self.queue, over);
        let (id, again) = made.unwrap_or_default();
        if again {
            STATION.with(|station| station.borrow_mut().hands.retain(|hand| hand.queue != self.queue || hand.id != id));
        }
        Toasted { queue: self.queue, id }
    }

    pub fn say(self, title: impl Into<String>) -> Toasted {
        self.kind("say", title)
    }

    pub fn good(self, title: impl Into<String>) -> Toasted {
        self.kind("good", title)
    }

    pub fn bad(self, title: impl Into<String>) -> Toasted {
        self.kind("bad", title)
    }

    pub fn warn(self, title: impl Into<String>) -> Toasted {
        self.kind("warn", title)
    }

    pub fn info(self, title: impl Into<String>) -> Toasted {
        self.kind("info", title)
    }

    pub fn busy(self, title: impl Into<String>) -> Toasted {
        self.kind("busy", title)
    }

    pub fn undo(self, title: impl Into<String>, run: impl Fn() + 'static) -> Toasted {
        self.kind("say", title).undo(run)
    }

    pub fn pick(self, id: u32) -> Toasted {
        Toasted { queue: self.queue, id }
    }

    pub fn count(self) -> usize {
        sheet(self.queue).1.notes.len()
    }

    pub fn past(self) -> Vec<ToastNote> {
        past(self.queue)
    }

    pub fn forget(self) {
        set_past(self.queue, Vec::new());
    }

    pub fn recall(self) -> Option<Toasted> {
        let mut all = past(self.queue);
        if all.is_empty() {
            return None;
        }
        let old = all.remove(0);
        set_past(self.queue, all);
        let born = wire().map_or(0.0, |wire| (wire.now)());
        let id = change(self.queue, |sheet| {
            sheet.last += 1;
            let mut note = ToastNote { id: sheet.last, turn: 0, born, owner: String::new(), hands: false, field: None, choices: Vec::new(), ..old };
            note.buttons.retain(|button| !button.href.is_empty());
            note.time = note.time.filter(|time| *time >= UNDO_MS || *time == 0).or(Some(UNDO_MS));
            sheet.notes.push(note);
            sheet.last
        })?;
        Some(Toasted { queue: self.queue, id })
    }

    pub fn close(self) {
        let key = self.key.to_string();
        if let Some(note) = sheet(self.queue).1.notes.iter().rev().find(|note| self.key == 0 || note.key == key) {
            shut(self.queue, note.id, "code");
        }
    }

    pub fn clear(self) {
        for note in sheet(self.queue).1.notes {
            shut(self.queue, note.id, "clear");
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toasted {
    queue: &'static str,
    id: u32,
}

impl Toasted {
    fn set(self, edit: impl FnOnce(&mut ToastNote)) -> Toasted {
        change(self.queue, |sheet| {
            if let Some(note) = sheet.notes.iter_mut().find(|note| note.id == self.id) {
                edit(note);
                note.turn += 1;
            }
        });
        self
    }

    fn hand(self, slot: impl Into<String>, run: Run) -> Toasted {
        let Some(wire) = wire() else { return self };
        let owner = here(wire);
        listen(wire, self.queue);
        STATION.with(|station| station.borrow_mut().hands.push(Hand { queue: self.queue, id: self.id, slot: slot.into(), run }));
        self.set(|note| {
            note.owner = owner;
            note.hands = true;
        })
    }

    fn button(self, name: String, undo: bool, run: impl Fn() + 'static) -> Toasted {
        let place = sheet(self.queue).1.notes.iter().find(|note| note.id == self.id).map_or(0, |note| note.buttons.len());
        self.set(|note| note.buttons.push(ToastButton { name, href: String::new(), undo })).hand(format!("b{place}"), Rc::new(move |_| run()))
    }

    pub fn turn_to(self, kind: &str, title: impl Into<String>) -> Toasted {
        let Some(wire) = wire() else { return self };
        let title = title.into();
        let known = change(self.queue, |sheet| {
            let note = sheet.notes.iter_mut().find(|note| note.id == self.id)?;
            note.kind = kind.into();
            if !title.is_empty() {
                note.title.clone_from(&title);
            }
            if note.kind != "busy" {
                note.progress = None;
                note.time = None;
            }
            note.buttons.clear();
            note.turn += 1;
            Some(())
        });
        STATION.with(|station| station.borrow_mut().hands.retain(|hand| hand.queue != self.queue || hand.id != self.id || !hand.slot.starts_with('b')));
        if known == Some(None) && self.id > 0 {
            change(self.queue, |sheet| sheet.notes.push(ToastNote { id: self.id, born: (wire.now)(), ..ToastNote::new(kind, title) }));
        }
        self
    }

    pub fn done(self, title: impl Into<String>) -> Toasted {
        self.turn_to("good", title)
    }

    pub fn fail(self, title: impl Into<String>) -> Toasted {
        self.turn_to("bad", title)
    }

    pub fn warn(self, title: impl Into<String>) -> Toasted {
        self.turn_to("warn", title)
    }

    pub fn busy(self, title: impl Into<String>) -> Toasted {
        self.turn_to("busy", title)
    }

    pub fn settle<T: Into<String>, E: Display>(self, result: Result<T, E>) -> Toasted {
        match result {
            Ok(title) => self.done(title),
            Err(problem) => self.fail(problem.to_string()),
        }
    }

    pub fn update(self, title: impl Into<String>) -> Toasted {
        let title = title.into();
        self.set(|note| note.title = title)
    }

    pub fn text(self, text: impl Into<String>) -> Toasted {
        let text = text.into();
        self.set(|note| note.text = text)
    }

    pub fn icon(self, icon: impl Into<Visual>) -> Toasted {
        let icon = plain(icon.into());
        self.set(|note| note.icon = icon)
    }

    pub fn look(self, look: impl Into<String>) -> Toasted {
        let look = look.into();
        self.set(|note| note.look = look)
    }

    pub fn color(self, color: impl Into<String>) -> Toasted {
        let color = color.into();
        self.set(|note| note.color = color)
    }

    pub fn time(self, time: impl Into<Num>) -> Toasted {
        let time = time.into().get().clamp(0.0, 86_400_000.0) as u32;
        self.set(|note| note.time = Some(time))
    }

    pub fn stay(self) -> Toasted {
        self.time(0)
    }

    pub fn badge(self, badge: impl Into<String>) -> Toasted {
        let badge = badge.into();
        self.set(|note| note.badge = badge)
    }

    pub fn from(self, from: impl Into<String>) -> Toasted {
        let from = from.into();
        self.set(|note| note.from = from)
    }

    pub fn stamp(self, stamp: impl Into<String>) -> Toasted {
        let stamp = stamp.into();
        self.set(|note| note.stamp = stamp)
    }

    pub fn avatar(self, avatar: impl Into<String>) -> Toasted {
        let avatar = avatar.into();
        self.set(|note| note.avatar = avatar)
    }

    pub fn image(self, image: impl Into<String>) -> Toasted {
        let image = image.into();
        self.set(|note| note.image = image)
    }

    pub fn copy(self, code: impl Into<String>) -> Toasted {
        let code = code.into();
        self.set(|note| note.code = code)
    }

    pub fn amount(self, amount: impl Into<String>) -> Toasted {
        let amount = amount.into();
        self.set(|note| note.amount = amount)
    }

    pub fn date(self, date: impl Into<String>) -> Toasted {
        let date = date.into();
        self.set(|note| note.date = date)
    }

    pub fn progress(self, progress: impl Into<Num>) -> Toasted {
        let progress = progress.into().get().clamp(0.0, 100.0);
        self.set(|note| note.progress = Some(progress))
    }

    pub fn step(self, step: impl Into<Num>, all: impl Into<Num>) -> Toasted {
        let (step, all) = (step.into().get().max(0.0) as u32, all.into().get().max(1.0) as u32);
        self.set(|note| note.steps = Some((step.min(all), all)))
    }

    pub fn files(self, files: impl Into<ToastFiles>) -> Toasted {
        let files = files.into().0;
        self.set(|note| note.files = files)
    }

    pub fn row(self, name: impl Into<String>, value: impl Into<String>) -> Toasted {
        let (name, value) = (name.into(), value.into());
        self.set(|note| match note.rows.iter_mut().find(|(old, _)| *old == name) {
            Some(row) => row.1 = value,
            None => note.rows.push((name, value)),
        })
    }

    pub fn action(self, name: impl Into<String>, run: impl Fn() + 'static) -> Toasted {
        self.button(name.into(), false, run)
    }

    pub fn undo(self, run: impl Fn() + 'static) -> Toasted {
        self.button(String::new(), true, run)
    }

    pub fn link(self, name: impl Into<String>, href: impl Into<String>) -> Toasted {
        let (name, href) = (name.into(), href.into());
        self.set(|note| note.buttons.push(ToastButton { name, href, undo: false }))
    }

    pub fn choices<C: Into<String>>(self, choices: impl IntoIterator<Item = C>, run: impl Fn(String) + 'static) -> Toasted {
        let choices: Vec<String> = choices.into_iter().map(Into::into).collect();
        self.set(|note| note.choices = choices).hand("c", Rc::new(move |choice| run(choice.to_string())))
    }

    pub fn reply(self, hint: impl Into<String>, run: impl Fn(String) + 'static) -> Toasted {
        let hint = hint.into();
        self.set(|note| note.field = Some(hint)).hand("r", Rc::new(move |text| run(text.to_string())))
    }

    pub fn onclose(self, run: impl Fn(String) + 'static) -> Toasted {
        self.hand("x", Rc::new(move |why| run(why.to_string())))
    }

    pub fn then(self, run: impl Fn() + 'static) -> Toasted {
        self.hand("then", Rc::new(move |_| run()))
    }

    pub fn open(self) -> bool {
        sheet(self.queue).1.notes.iter().any(|note| note.id == self.id)
    }

    pub fn close(self) {
        shut(self.queue, self.id, "code");
    }
}
