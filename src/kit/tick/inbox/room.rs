use std::rc::Rc;

use super::item::{InboxPrefs, InboxRow, When};
use super::words::Speech;
use crate::kit::entry::Tell;
use crate::kit::list::{RowFlip, RowTell};
use crate::kit::many::Listed;
use crate::kit::picker::Date;
use crate::kit::tick::sect::Run;
use crate::kit::when::{tongue, Time};
use crate::look::short_hash;

pub const DAY: f64 = 86_400_000.0;
const HOUR: f64 = 3_600_000.0;
const MINUTE: f64 = 60_000.0;
const UNDO: u32 = 8_000;
const FAR: f64 = 84.0;
const REPLY: usize = 4_000;
const KEPT: usize = 400;

pub type Later = Rc<dyn Fn(Vec<String>, f64)>;
pub type Prefer = Rc<dyn Fn(InboxPrefs)>;
pub type Changed = Rc<dyn Fn(Vec<InboxRow>)>;

pub fn later(tell: impl Fn(Vec<String>, f64) + 'static) -> Later {
    Rc::new(tell)
}

pub fn prefer(tell: impl Fn(InboxPrefs) + 'static) -> Prefer {
    Rc::new(tell)
}

pub fn changed(tell: impl Fn(Vec<InboxRow>) + 'static) -> Changed {
    Rc::new(tell)
}

#[derive(Clone, Default)]
pub struct Bells {
    pub open: Option<Tell>,
    pub read: Option<RowFlip>,
    pub act: Option<RowTell>,
    pub reply: Option<RowTell>,
    pub archive: Option<Listed>,
    pub delete: Option<Listed>,
    pub snooze: Option<Later>,
    pub undo: Option<Listed>,
    pub clear: Option<Run>,
    pub more: Option<Run>,
    pub retry: Option<Run>,
    pub settings: Option<Prefer>,
    pub change: Option<Changed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    More,
    Snooze,
    Bulk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bulk {
    Read,
    Archive,
    Delete,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Sync,
    Tick,
    Toggled,
    Hidden(bool),
    Say,
    Tab(usize),
    TabKey(usize),
    Find,
    Clear,
    Wipe,
    Seek,
    Only(String),
    Open(String),
    Read(String),
    Archive(String),
    Delete(String),
    Pin(String),
    Mute(String),
    Menu(String, Sheet),
    MenuKey(usize, usize),
    Snooze(usize),
    Undo,
    Forget(u32),
    Rest(bool),
    Act(String, usize),
    Disarm,
    Restore(String),
    Reply(String),
    Write,
    WriteKey(String),
    Send(String),
    Fold(String),
    Key(String),
    Root,
    Pick(String),
    PickNone,
    Bulk(Bulk),
    ReadAll,
    ArchiveRead,
    Page(bool),
    Switch(String, String),
    Pause,
    Sound,
    Desktop,
    Allowed(bool),
    More,
    Retry,
    Scroll,
    Admit,
    Grab(String),
    Drag,
    Let,
    Lost,
    Hold,
    Slide,
    Drop,
    Gone(u32),
    Aged,
    Away,
    Heard(String),
    Close,
    Flip,
    FindKey,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finger {
    pub x: f64,
    pub y: f64,
    pub buttons: i32,
    pub touch: bool,
    pub key: String,
    pub value: String,
    pub scroll: f64,
    pub command: bool,
    pub now: f64,
    pub shift: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pull {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub by: f64,
    pub far: bool,
    pub since: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Regret {
    pub mark: u32,
    pub words: String,
    pub before: Vec<InboxRow>,
    pub gone: Vec<String>,
    pub prefs: Option<InboxPrefs>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Room {
    pub started: bool,
    pub now: f64,
    pub born: f64,
    pub shift: f64,
    pub tab: usize,
    pub find: String,
    pub seek: bool,
    pub only: String,
    pub reply: Option<(String, String)>,
    pub folds: Vec<String>,
    pub picked: Vec<String>,
    pub menu: Option<(String, Sheet)>,
    pub undo: Option<Regret>,
    pub rests: bool,
    pub armed: Option<(String, usize)>,
    pub known: Vec<String>,
    pub met: Vec<(String, f64)>,
    pub fresh: Vec<String>,
    pub held: Vec<String>,
    pub ring: u32,
    pub kept: Vec<(String, &'static str)>,
    pub leaving: Vec<(String, &'static str, u32)>,
    pub pull: Option<Pull>,
    pub slide: Option<(f64, f64, f64)>,
    pub page: bool,
    pub prefs: InboxPrefs,
    pub refused: bool,
    pub scrolled: bool,
    pub up: bool,
    pub away: bool,
    pub tally: usize,
    pub said: (u32, String),
    pub asked: usize,
    pub mark: u32,
    pub turn: u32,
    pub came: f64,
    pub last: (String, usize, f64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tale {
    Open(String),
    Read(Vec<String>, bool),
    Act(String, String),
    Reply(String, String),
    Archive(Vec<String>),
    Delete(Vec<String>),
    Snooze(Vec<String>, f64),
    Undo(Vec<String>),
    Clear,
    More,
    Retry,
    Settings,
    All,
}

#[derive(Default)]
pub struct Out {
    pub tales: Vec<Tale>,
    pub later: Vec<(u32, Deed)>,
    pub focus: Option<String>,
    pub click: Option<String>,
    pub sound: bool,
    pub feel: bool,
    pub notices: Vec<(String, String)>,
    pub ask: bool,
    pub shut: bool,
    pub flip: bool,
}

#[derive(Clone, Default)]
pub struct Rules {
    pub uid: String,
    pub tabs: Vec<String>,
    pub channels: Vec<(String, String)>,
    pub speech: Speech,
    pub quiet: Option<(u32, u32)>,
    pub priority: bool,
    pub flat: bool,
    pub more: bool,
    pub busy: bool,
    pub bells: Bells,
}

pub fn spot(uid: &str, id: &str) -> String {
    format!("{uid}-{}", short_hash(id))
}

fn change(rows: &mut [InboxRow], id: &str, edit: &mut dyn FnMut(&mut InboxRow)) {
    for row in rows {
        if row.id == id {
            edit(row);
            return;
        }
        change(&mut row.inside, id, edit);
    }
}

pub fn find<'a>(rows: &'a [InboxRow], id: &str) -> Option<&'a InboxRow> {
    rows.iter().find_map(|row| if row.id == id { Some(row) } else { find(&row.inside, id) })
}

fn set_read(row: &mut InboxRow, read: bool) {
    row.unread = !read;
    if read {
        for inner in &mut row.inside {
            set_read(inner, true);
        }
    }
}

impl Room {
    fn next(&mut self) -> u32 {
        self.mark = self.mark.wrapping_add(1);
        self.mark
    }

    pub fn sleeps(&self, row: &InboxRow) -> bool {
        row.until.is_some_and(|until| until > self.now)
    }

    pub fn paused(&self) -> bool {
        self.prefs.paused.is_some_and(|until| until > self.now)
    }

    fn local(&self, moment: f64) -> f64 {
        moment + self.shift
    }

    pub fn minutes(&self, row: &InboxRow) -> Option<f64> {
        let woke = row.until.filter(|until| *until <= self.now && self.now > 0.0);
        match (&row.when, woke) {
            (_, Some(until)) => Some((self.now - until) / MINUTE),
            (When::Ago(minutes), _) => {
                let since = self.met.iter().find(|(id, _)| *id == row.id).map_or(self.born, |(_, met)| *met);
                Some(minutes + if since > 0.0 { ((self.now - since) / MINUTE).max(0.0) } else { 0.0 })
            }
            (When::At(moment), _) if self.now > 0.0 => Some(((self.now - moment) / MINUTE).max(0.0)),
            _ => None,
        }
    }

    pub fn age(&self, row: &InboxRow, speech: &Speech) -> String {
        let date = |moment: f64| {
            let date = Date::from_days((self.local(moment) / DAY).floor() as i64);
            let tongue = tongue(speech.lang.as_deref());
            tongue.write(date, match tongue.order { "ymd" => "m/d", "mdy" => "mmm d", _ => "d mmm" })
        };
        let units = |minutes: f64| {
            let whole = minutes.floor().clamp(0.0, 1e9) as usize;
            match whole {
                0 => speech.say("now"),
                1..=59 => speech.count("min", whole),
                60..=1439 => speech.count("hour", whole / 60),
                _ => speech.count("day", whole / 1440),
            }
        };
        if let When::Said(words) = &row.when {
            return words.clone();
        }
        match (&row.when, self.minutes(row)) {
            (When::At(moment), Some(minutes)) if minutes >= 7.0 * 1440.0 => date(*moment),
            (_, Some(minutes)) => units(minutes),
            (When::At(moment), None) => date(*moment),
            _ => String::new(),
        }
    }

    pub fn clock(&self, moment: f64, speech: &Speech) -> String {
        let tongue = tongue(speech.lang.as_deref());
        let local = self.local(moment);
        let day = (local / DAY).floor() as i64;
        let time = Time::from_seconds((local.rem_euclid(DAY) / 1000.0) as i64).write(tongue.half, false);
        if day - (self.local(self.now) / DAY).floor() as i64 > 0 { format!("{} {time}", tongue.short_day(Date::from_days(day).weekday())) } else { time }
    }

    pub fn sleeps_until(&self) -> Vec<(&'static str, f64)> {
        let local = self.local(self.now);
        let start = (local / DAY).floor() * DAY;
        let weekday = Date::from_days((local / DAY).floor() as i64).weekday();
        let at = |days: u32, hour: f64| start + f64::from(days) * DAY + hour * HOUR - self.shift;
        let mut out = vec![("in_hour", self.now + HOUR)];
        if local - start < 17.0 * HOUR {
            out.push(("evening", at(0, 18.0)));
        }
        out.push(("tomorrow", at(1, 9.0)));
        if weekday < 4 {
            out.push(("weekend", at(5 - weekday, 9.0)));
        }
        if weekday < 6 {
            out.push(("next_week", at(7 - weekday, 9.0)));
        }
        out
    }

    fn quiet_now(&self, quiet: Option<(u32, u32)>) -> bool {
        let minute = (self.local(self.now).rem_euclid(DAY) / MINUTE) as u32;
        self.paused() || quiet.is_some_and(|(from, to)| if from <= to { (from..to).contains(&minute) } else { minute >= from || minute < to })
    }

    pub fn save(&self, rows: &[InboxRow], old: &str) -> String {
        let plain = |text: &str| text.replace(['\n', '\t'], " ");
        let mut out = String::from("1");
        let mut line = |parts: &[&str]| {
            out.push('\n');
            out.push_str(&parts.iter().map(|part| plain(part)).collect::<Vec<_>>().join("\t"));
        };
        for (kind, channel) in &self.prefs.off {
            line(&["off", kind, channel]);
        }
        line(&["set", if self.prefs.sound { "1" } else { "0" }, if self.prefs.desktop { "1" } else { "0" }, &self.prefs.paused.map(|until| format!("{until:.0}")).unwrap_or_default()]);
        fn each<'a>(rows: &'a [InboxRow], out: &mut Vec<&'a InboxRow>) {
            for row in rows {
                out.push(row);
                each(&row.inside, out);
            }
        }
        let mut all = Vec::new();
        each(rows, &mut all);
        let mut left = KEPT;
        for row in all.iter().take(KEPT) {
            let flags: String = [(row.unread, 'u'), (!row.unread, 'r'), (row.archived, 'a'), (row.pinned, 'p'), (row.deleted, 'd')].into_iter().filter(|(on, _)| *on).map(|(_, flag)| flag).collect();
            left -= 1;
            line(&["row", &row.id, &flags, &row.until.map(|until| format!("{until:.0}")).unwrap_or_default(), row.answer.as_deref().unwrap_or_default()]);
        }
        for row in old.lines().filter(|own| own.starts_with("row\t")).filter(|own| own.split('\t').nth(1).is_some_and(|id| !all.iter().any(|row| plain(&row.id) == id))).take(left) {
            line(&row.split('\t').collect::<Vec<_>>());
        }
        out
    }

    pub fn load(&mut self, rows: &mut [InboxRow], text: &str) {
        let mut lines = text.lines();
        if lines.next() != Some("1") {
            return;
        }
        let live = self.started;
        let mut off = Vec::new();
        for line in lines {
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["off", kind, channel] => off.push((kind.to_string(), channel.to_string())),
                ["set", sound, desktop, paused] => {
                    self.prefs.sound = *sound == "1";
                    self.prefs.desktop = *desktop == "1";
                    self.prefs.paused = paused.parse().ok().filter(|until: &f64| until.is_finite());
                }
                ["row", id, flags, until, answer] => change(rows, id, &mut |row| {
                    if flags.contains('r') {
                        row.unread = false;
                    } else if live && flags.contains('u') {
                        row.unread = true;
                    }
                    row.archived = flags.contains('a');
                    row.pinned = flags.contains('p');
                    row.deleted = flags.contains('d');
                    row.until = until.parse().ok().filter(|until: &f64| until.is_finite());
                    if !answer.is_empty() {
                        row.answer = Some(answer.to_string());
                    }
                }),
                _ => {}
            }
        }
        self.prefs.off = off;
    }
}

impl Rules {
    pub fn tab(&self, room: &Room) -> &str {
        self.tabs.get(room.tab).map_or("all", String::as_str)
    }

    pub fn base(&self, room: &Room, row: &InboxRow) -> bool {
        !row.deleted && !row.archived && !room.sleeps(row) && room.prefs.allows(row.family(), "app")
    }

    pub fn belongs(&self, room: &Room, row: &InboxRow, tab: &str) -> bool {
        match tab {
            "archived" => row.archived && !row.deleted,
            "snoozed" => room.sleeps(row) && !row.archived && !row.deleted,
            _ if !self.base(room, row) => false,
            "all" => true,
            "unread" => row.unread,
            "mentions" => row.is_mention() || row.inside.iter().any(InboxRow::is_mention),
            "priority" => row.needs(),
            kind => row.family() == kind,
        }
    }

    pub fn unread(&self, room: &Room, rows: &[InboxRow]) -> usize {
        rows.iter().filter(|row| row.unread && self.base(room, row)).count()
    }

    pub fn done<'a>(&'a self, room: &'a Room, rows: &'a [InboxRow]) -> impl Iterator<Item = &'a InboxRow> {
        rows.iter().filter(move |row| !row.unread && !row.pinned && !row.waits() && self.base(room, row))
    }

    pub fn tally(&self, room: &Room, rows: &[InboxRow], tab: &str) -> usize {
        rows.iter().filter(|row| self.belongs(room, row, tab) && (row.unread || matches!(tab, "snoozed" | "priority"))).count()
    }

    pub fn kinds(&self, rows: &[InboxRow]) -> Vec<String> {
        let mut out: Vec<String> = self.speech.kinds.0.iter().map(|(kind, _)| kind.clone()).collect();
        for row in rows {
            if !out.iter().any(|kind| kind == row.family()) {
                out.push(row.family().into());
            }
        }
        out
    }

    fn group(&self, room: &Room, row: &InboxRow) -> &'static str {
        if let Some((_, group)) = room.kept.iter().find(|(id, _)| *id == row.id) {
            return group;
        }
        if self.flat || matches!(self.tab(room), "archived" | "snoozed") {
            return "";
        }
        if self.priority && row.needs() {
            return "priority";
        }
        if row.pinned {
            return "pinned";
        }
        let days = match row.when {
            When::At(moment) if room.now > 0.0 && row.until.is_none() => (room.local(room.now) / DAY).floor() - (room.local(moment) / DAY).floor(),
            When::Never | When::Said(_) | When::At(_) => return "",
            When::Ago(minutes) => (minutes / 1440.0).floor(),
        };
        match days as i64 {
            i64::MIN..=0 => "today",
            1 => "yesterday",
            2..=6 => "week",
            _ => "earlier",
        }
    }

    pub fn board<'a>(&self, room: &Room, rows: &'a [InboxRow]) -> Vec<(&'static str, Vec<&'a InboxRow>)> {
        let tab = self.tab(room);
        let stays = |row: &InboxRow| room.leaving.iter().any(|(id, ..)| *id == row.id) || room.kept.iter().any(|(id, _)| *id == row.id) && tab != "archived" && tab != "snoozed" && self.base(room, row);
        let fits = |row: &&InboxRow| {
            (self.belongs(room, row, tab) || stays(row)) && !room.held.contains(&row.id) && (room.only.is_empty() || row.family() == room.only) && (row.hits(&room.find) || row.inside.iter().any(|inner| inner.hits(&room.find)))
        };
        let mut out: Vec<(&'static str, Vec<&InboxRow>)> = Vec::new();
        for row in rows.iter().filter(fits) {
            let group = self.group(room, row);
            match out.iter_mut().find(|(name, _)| *name == group) {
                Some((_, list)) => list.push(row),
                None => out.push((group, vec![row])),
            }
        }
        out.sort_by_key(|(name, _)| ["priority", "pinned", "", "today", "yesterday", "week", "earlier"].iter().position(|own| own == name));
        out
    }

    fn order(&self, room: &Room, rows: &[InboxRow]) -> Vec<String> {
        let mut out = Vec::new();
        for row in self.board(room, rows).into_iter().flat_map(|(_, list)| list) {
            if room.leaving.iter().any(|(id, ..)| *id == row.id) {
                continue;
            }
            out.push(row.id.clone());
            if room.folds.contains(&row.id) {
                out.extend(row.inside.iter().map(|inner| inner.id.clone()));
            }
        }
        out
    }

    fn near(&self, room: &Room, rows: &[InboxRow], id: &str) -> Option<String> {
        let inner = find(rows, id).map_or(&[][..], |row| &row.inside);
        let order: Vec<String> = self.order(room, rows).into_iter().filter(|own| !inner.iter().any(|row| row.id == *own)).collect();
        let at = order.iter().position(|own| own == id)?;
        order.get(at + 1).or_else(|| at.checked_sub(1).and_then(|at| order.get(at))).cloned()
    }

    fn after(&self, room: &Room, rows: &[InboxRow], id: &str) -> Option<String> {
        Some(self.near(room, rows, id).map_or_else(|| format!("{}-list", self.uid), |id| spot(&self.uid, &id)))
    }

    fn keep(&self, room: &mut Room, rows: &[InboxRow], ids: &[String]) {
        for id in ids {
            if let Some(row) = rows.iter().find(|row| row.id == *id || row.inside.iter().any(|inner| inner.id == *id)) {
                let group = self.group(room, row);
                if !room.kept.iter().any(|(own, _)| *own == row.id) {
                    room.kept.push((row.id.clone(), group));
                }
            }
        }
    }

    fn regret(&self, room: &mut Room, rows: &mut Vec<InboxRow>, ids: &[String], words: String, prefs: Option<InboxPrefs>, out: &mut Out) {
        self.settle(room, rows, out);
        let mark = room.next();
        room.said = (mark, words.clone());
        room.undo = Some(Regret { mark, words, before: ids.iter().filter_map(|id| find(rows, id)).cloned().collect(), gone: Vec::new(), prefs });
        out.later.push((UNDO, Deed::Forget(mark)));
    }

    fn settle(&self, room: &mut Room, rows: &mut Vec<InboxRow>, out: &mut Out) {
        if let Some(old) = room.undo.take().filter(|old| !old.gone.is_empty()) {
            rows.retain(|row| !old.gone.contains(&row.id));
            out.tales.push(Tale::Delete(old.gone));
        }
    }

    fn leave(&self, room: &mut Room, ids: &[String], side: &'static str, out: &mut Out) {
        let mark = room.next();
        room.leaving.extend(ids.iter().map(|id| (id.clone(), side, mark)));
        room.picked.retain(|id| !ids.contains(id));
        out.later.push((320, Deed::Gone(mark)));
    }

    fn read(&self, room: &mut Room, rows: &mut [InboxRow], ids: &[String], read: bool, out: &mut Out) {
        self.keep(room, rows, ids);
        for id in ids {
            change(rows, id, &mut |row| set_read(row, read));
        }
        for row in rows.iter_mut().filter(|row| row.inside.iter().any(|inner| ids.contains(&inner.id))) {
            row.unread = row.inside.iter().any(|inner| inner.unread);
        }
        out.tales.push(Tale::Read(ids.to_vec(), read));
    }

    fn away(&self, room: &mut Room, rows: &mut Vec<InboxRow>, ids: Vec<String>, side: &'static str, deed: Bulk, out: &mut Out) {
        let ids: Vec<String> = ids.into_iter().filter(|id| !room.leaving.iter().any(|(own, ..)| own == id)).collect();
        if ids.is_empty() {
            return;
        }
        let back = deed == Bulk::Archive && ids.iter().all(|id| find(rows, id).is_some_and(|row| row.archived));
        let words = match deed {
            Bulk::Delete => self.speech.count("did_delete", ids.len()),
            _ if back => self.speech.say("restore"),
            _ => self.speech.count("did_archive", ids.len()),
        };
        self.regret(room, rows, &ids, words, None, out);
        for id in &ids {
            change(rows, id, &mut |row| match deed {
                Bulk::Delete => row.deleted = true,
                _ => {
                    row.archived = !back;
                    row.until = None;
                    if !back {
                        set_read(row, true);
                    }
                }
            });
        }
        self.leave(room, &ids, side, out);
        if deed == Bulk::Delete {
            if let Some(undo) = &mut room.undo {
                undo.gone = ids;
            }
        } else if back {
            out.tales.push(Tale::Undo(ids));
        } else {
            out.tales.push(Tale::Archive(ids));
        }
    }

    fn sleep(&self, room: &mut Room, rows: &mut Vec<InboxRow>, ids: Vec<String>, until: f64, out: &mut Out) {
        if ids.is_empty() || room.now <= 0.0 {
            return;
        }
        let words = self.speech.say("did_snooze").replace("{t}", &room.clock(until, &self.speech));
        self.regret(room, rows, &ids, words, None, out);
        for id in &ids {
            change(rows, id, &mut |row| {
                row.until = Some(until);
                row.unread = true;
                row.archived = false;
            });
        }
        self.leave(room, &ids, "up", out);
        out.tales.push(Tale::Snooze(ids, until));
    }

    fn send(&self, room: &mut Room, rows: &mut [InboxRow], id: &str, out: &mut Out) {
        let Some((_, draft)) = room.reply.clone().filter(|(own, draft)| own == id && !draft.trim().is_empty()) else { return };
        room.reply = None;
        self.keep(room, rows, &[id.to_string()]);
        let words = self.speech.say("replied");
        change(rows, id, &mut |row| {
            row.answer = Some(words.clone());
            set_read(row, true);
        });
        out.tales.push(Tale::Reply(id.into(), draft.trim().to_string()));
        out.focus = Some(spot(&self.uid, id));
        out.feel = true;
    }

    fn press(&self, room: &mut Room, rows: &mut [InboxRow], id: &str, at: usize, out: &mut Out) {
        let Some(row) = find(rows, id).cloned() else { return };
        let Some(act) = row.acts.get(at).cloned().filter(|_| row.answer.is_none()) else { return };
        let same = room.last.0 == id && room.last.1 == at && room.now - room.last.2 < 600.0;
        let armed = room.armed.as_ref().is_some_and(|(own, way)| own == id && *way == at);
        let asks = act.asks.is_some() || act.danger;
        if asks && !armed {
            room.armed = Some((id.into(), at));
            room.last = (id.into(), at, room.now);
            out.later.push((3_500, Deed::Disarm));
            return;
        }
        if same && (!asks || room.now - room.last.2 < 300.0) {
            return;
        }
        room.armed = None;
        room.last = (id.into(), at, room.now);
        self.keep(room, rows, &[id.to_string()]);
        change(rows, id, &mut |row| {
            if let Some(done) = &act.done {
                row.answer = Some(done.clone());
            }
            set_read(row, true);
        });
        out.tales.push(Tale::Act(id.into(), act.name));
        out.feel = true;
        if act.done.is_some() {
            out.focus = Some(spot(&self.uid, id));
        }
    }

    fn key(&self, room: &mut Room, rows: &mut Vec<InboxRow>, id: &str, finger: &Finger, out: &mut Out) {
        if finger.command {
            return;
        }
        let order = self.order(room, rows);
        let at = order.iter().position(|own| own == id);
        let go = |at: Option<usize>| at.and_then(|at| order.get(at)).map(|id| spot(&self.uid, id));
        let own = id.to_string();
        let row = rows.iter().find(|row| row.id == id).cloned();
        let key = if finger.key.chars().count() == 1 { finger.key.to_lowercase() } else { finger.key.clone() };
        match key.as_str() {
            "ArrowDown" | "j" => out.focus = go(at.map_or(Some(0), |at| Some((at + 1).min(order.len().saturating_sub(1))))),
            "ArrowUp" | "k" => out.focus = go(at.map(|at| at.saturating_sub(1))),
            "Home" => out.focus = go(Some(0)),
            "End" => out.focus = go(order.len().checked_sub(1)),
            "Escape" => out.shut = true,
            "z" if room.undo.is_some() => self.act(room, rows, Deed::Undo, finger, out),
            "u" => self.act(room, rows, Deed::Read(own), finger, out),
            _ if row.is_none() => {}
            "e" => self.act(room, rows, Deed::Archive(own), finger, out),
            "#" | "Delete" | "Backspace" => self.act(room, rows, Deed::Delete(own), finger, out),
            "p" => self.act(room, rows, Deed::Pin(own), finger, out),
            "x" => self.act(room, rows, Deed::Pick(own), finger, out),
            "r" if row.as_ref().is_some_and(|row| row.reply && row.answer.is_none()) => self.act(room, rows, Deed::Reply(own), finger, out),
            "s" => out.click = Some(format!("{}-s", spot(&self.uid, id))),
            "ArrowRight" if !room.folds.contains(&own) && row.is_some_and(|row| !row.inside.is_empty()) => room.folds.push(own),
            "ArrowLeft" => room.folds.retain(|fold| *fold != own),
            _ => {}
        }
    }

    pub fn act(&self, room: &mut Room, rows: &mut Vec<InboxRow>, deed: Deed, finger: &Finger, out: &mut Out) {
        if finger.now > 0.0 {
            room.now = finger.now;
            if room.born == 0.0 {
                room.born = finger.now;
                room.shift = finger.shift;
            }
        }
        match deed {
            Deed::Sync => self.sync(room, rows, out),
            Deed::Tick => {
                room.shift = finger.shift;
                let woke: Vec<String> = rows.iter().filter(|row| row.until.is_some_and(|until| until <= room.now && until > room.now - 40_000.0) && !room.fresh.contains(&row.id)).map(|row| row.id.clone()).collect();
                if !woke.is_empty() {
                    room.known.retain(|id| !woke.contains(id));
                    self.sync(room, rows, out);
                }
                if room.prefs.paused.is_some_and(|until| until <= room.now) {
                    room.prefs.paused = None;
                }
                out.later.push((30_000, Deed::Tick));
            }
            Deed::Toggled => {
                room.up = !room.up;
                if !room.up {
                    room.kept.clear();
                    room.menu = None;
                    room.reply = room.reply.take().filter(|(_, draft)| !draft.trim().is_empty());
                    room.page = false;
                    room.pull = None;
                }
            }
            Deed::Hidden(hidden) => {
                if hidden {
                    self.settle(room, rows, out);
                }
            }
            Deed::Say => {
                if room.tally > 0 {
                    room.said = (room.next(), self.speech.count("new", room.tally));
                    room.tally = 0;
                }
            }
            Deed::Tab(at) => {
                room.tab = at.min(self.tabs.len().saturating_sub(1));
                room.kept.clear();
                room.picked.clear();
                room.asked = 0;
            }
            Deed::TabKey(at) => {
                let last = self.tabs.len().saturating_sub(1);
                let to = match finger.key.as_str() {
                    "ArrowRight" => if at == last { 0 } else { at + 1 },
                    "ArrowLeft" => if at == 0 { last } else { at - 1 },
                    "Home" => 0,
                    "End" => last,
                    _ => return,
                };
                self.act(room, rows, Deed::Tab(to), finger, out);
                out.focus = Some(format!("{}-tab{to}", self.uid));
            }
            Deed::Find => room.find = finger.value.chars().take(200).collect(),
            Deed::Clear => {
                room.find.clear();
                out.focus = Some(format!("{}-find", self.uid));
            }
            Deed::Wipe => {
                room.find.clear();
                room.only.clear();
                room.seek = false;
            }
            Deed::Seek => {
                room.seek = !room.seek;
                if room.seek {
                    out.focus = Some(format!("{}-find", self.uid));
                } else {
                    room.find.clear();
                }
            }
            Deed::Only(kind) => room.only = if room.only == kind { String::new() } else { kind },
            Deed::Open(id) => {
                if find(rows, &id).is_some_and(|row| row.unread) {
                    self.read(room, rows, std::slice::from_ref(&id), true, out);
                }
                if rows.iter().any(|row| row.id == id && !row.inside.is_empty() && row.href.is_none()) {
                    flip(&mut room.folds, &id);
                }
                out.tales.push(Tale::Open(id));
            }
            Deed::Read(id) => {
                let read = find(rows, &id).is_some_and(|row| row.unread);
                self.read(room, rows, &[id], read, out);
            }
            Deed::Archive(id) => {
                out.focus = self.after(room, rows, &id);
                self.away(room, rows, vec![id], "left", Bulk::Archive, out);
            }
            Deed::Delete(id) => {
                out.focus = self.after(room, rows, &id);
                self.away(room, rows, vec![id], "down", Bulk::Delete, out);
            }
            Deed::Pin(id) => {
                room.kept.retain(|(own, _)| *own != id);
                change(rows, &id, &mut |row| row.pinned = !row.pinned);
                out.tales.push(Tale::All);
            }
            Deed::Mute(kind) => {
                let before = room.prefs.clone();
                let words = self.speech.say("did_mute").replace("{k}", &self.speech.kind(&kind));
                self.regret(room, rows, &[], words, Some(before), out);
                room.prefs.put(&kind, "app", false);
                out.focus = Some(format!("{}-list", self.uid));
                out.tales.push(Tale::Settings);
            }
            Deed::Menu(id, sheet) => {
                room.menu = Some((id, sheet));
                out.focus = Some(format!("{}-menu0", self.uid));
            }
            Deed::MenuKey(at, many) => {
                let to = match finger.key.as_str() {
                    "ArrowDown" => (at + 1) % many.max(1),
                    "ArrowUp" => (at + many.saturating_sub(1)) % many.max(1),
                    "Home" => 0,
                    "End" => many.saturating_sub(1),
                    _ => return,
                };
                out.focus = Some(format!("{}-menu{to}", self.uid));
            }
            Deed::Snooze(at) => {
                let Some((id, sheet)) = room.menu.clone() else { return };
                let Some((_, until)) = room.sleeps_until().get(at).copied() else { return };
                let ids = if sheet == Sheet::Bulk { room.picked.clone() } else { vec![id] };
                out.focus = ids.last().and_then(|id| self.after(room, rows, id));
                self.sleep(room, rows, ids, until, out);
            }
            Deed::Undo => self.undo(room, rows, out),
            Deed::Forget(mark) => {
                if room.undo.as_ref().is_some_and(|undo| undo.mark == mark) {
                    if room.rests {
                        out.later.push((2_500, Deed::Forget(mark)));
                        return;
                    }
                    self.settle(room, rows, out);
                }
            }
            Deed::Rest(on) => room.rests = on,
            Deed::Act(id, at) => self.press(room, rows, &id, at, out),
            Deed::Disarm => {
                if room.now - room.last.2 >= 3_400.0 {
                    room.armed = None;
                }
            }
            Deed::Restore(id) => {
                out.focus = self.after(room, rows, &id);
                self.regret(room, rows, std::slice::from_ref(&id), self.speech.say("restore"), None, out);
                change(rows, &id, &mut |row| {
                    row.archived = false;
                    row.until = None;
                });
                self.leave(room, std::slice::from_ref(&id), "left", out);
                out.tales.push(Tale::Undo(vec![id]));
            }
            Deed::Reply(id) => {
                let same = room.reply.as_ref().is_some_and(|(own, _)| *own == id);
                room.reply = if same { None } else { Some((id.clone(), String::new())) };
                out.focus = Some(if same { spot(&self.uid, &id) } else { format!("{}-write", self.uid) });
            }
            Deed::Write => {
                if let Some((_, draft)) = &mut room.reply {
                    *draft = finger.value.chars().take(REPLY).collect();
                }
            }
            Deed::WriteKey(id) => match finger.key.as_str() {
                "Enter" if finger.command => self.send(room, rows, &id, out),
                "Escape" if room.reply.as_ref().is_some_and(|(_, draft)| draft.trim().is_empty()) => self.act(room, rows, Deed::Reply(id), finger, out),
                _ => {}
            },
            Deed::Send(id) => self.send(room, rows, &id, out),
            Deed::Fold(id) => flip(&mut room.folds, &id),
            Deed::Key(id) => self.key(room, rows, &id, finger, out),
            Deed::Root => match finger.key.as_str() {
                "ArrowDown" | "j" | "z" => self.key(room, rows, "", finger, out),
                "Escape" => out.shut = true,
                _ => {}
            },
            Deed::Pick(id) => flip(&mut room.picked, &id),
            Deed::PickNone => room.picked.clear(),
            Deed::Bulk(bulk) => {
                let ids = room.picked.clone();
                if bulk == Bulk::Read {
                    let words = self.speech.count("did_read", ids.len());
                    self.regret(room, rows, &ids, words, None, out);
                    self.read(room, rows, &ids, true, out);
                    room.picked.clear();
                } else {
                    self.away(room, rows, ids, "left", bulk, out);
                }
            }
            Deed::ReadAll => {
                let ids: Vec<String> = rows.iter().filter(|row| row.unread && self.base(room, row)).map(|row| row.id.clone()).collect();
                if !ids.is_empty() {
                    let words = self.speech.count("did_read", ids.len());
                    self.regret(room, rows, &ids, words, None, out);
                    self.read(room, rows, &ids, true, out);
                    out.tales.push(Tale::Clear);
                }
                room.last = (String::new(), usize::MAX, room.now);
            }
            Deed::ArchiveRead => {
                if room.last.1 == usize::MAX && room.now - room.last.2 < 900.0 {
                    return;
                }
                let ids = self.done(room, rows).map(|row| row.id.clone()).collect();
                self.away(room, rows, ids, "left", Bulk::Archive, out);
            }
            Deed::Page(on) => {
                room.page = on;
                out.focus = Some(format!("{}-{}", self.uid, if on { "back" } else { "set" }));
            }
            Deed::Switch(kind, channel) => {
                let on = room.prefs.allows(&kind, &channel);
                room.prefs.put(&kind, &channel, !on);
                out.tales.push(Tale::Settings);
            }
            Deed::Pause => {
                let tomorrow = room.sleeps_until().iter().find(|(name, _)| *name == "tomorrow").map(|(_, until)| *until);
                room.prefs.paused = if room.paused() { None } else { tomorrow };
                out.tales.push(Tale::Settings);
            }
            Deed::Sound => {
                room.prefs.sound = !room.prefs.sound;
                out.sound = room.prefs.sound;
                out.tales.push(Tale::Settings);
            }
            Deed::Desktop => {
                if room.prefs.desktop {
                    room.prefs.desktop = false;
                    out.tales.push(Tale::Settings);
                } else {
                    out.ask = true;
                }
            }
            Deed::Allowed(yes) => {
                room.prefs.desktop = yes;
                room.refused = !yes;
                out.tales.push(Tale::Settings);
            }
            Deed::More => {
                if !self.busy {
                    room.asked = rows.len().max(1);
                    out.tales.push(Tale::More);
                }
            }
            Deed::Retry => out.tales.push(Tale::Retry),
            Deed::Scroll => {
                room.scrolled = finger.scroll > 24.0;
                if !room.scrolled && !room.held.is_empty() {
                    room.fresh = std::mem::take(&mut room.held);
                    room.came = room.now;
                    out.later.push((1_600, Deed::Aged));
                }
            }
            Deed::Admit => {
                room.fresh = std::mem::take(&mut room.held);
                room.scrolled = false;
                room.turn = room.turn.wrapping_add(1);
                room.came = room.now;
                out.focus = Some(format!("{}-list", self.uid));
                out.later.push((1_600, Deed::Aged));
            }
            Deed::Grab(id) => {
                if finger.touch && room.reply.is_none() {
                    room.pull = Some(Pull { id, x: finger.x, y: finger.y, since: room.now, ..Pull::default() });
                }
            }
            Deed::Drag => {
                let Some(pull) = &mut room.pull else { return };
                let (by, down) = (finger.x - pull.x, finger.y - pull.y);
                if !pull.far && down.abs() > 10.0 && down.abs() > by.abs() {
                    room.pull = None;
                    return;
                }
                if pull.far || by.abs() > 8.0 {
                    pull.far = true;
                    pull.by = by.round();
                }
            }
            Deed::Let => {
                let Some(pull) = room.pull.take().filter(|pull| pull.far) else { return };
                let quick = room.now - pull.since < 240.0 && pull.by.abs() > 36.0;
                if pull.by.abs() > FAR || quick {
                    out.feel = true;
                    let deed = if pull.by > 0.0 { Deed::Read(pull.id) } else { Deed::Archive(pull.id) };
                    self.act(room, rows, deed, finger, out);
                    out.focus = None;
                }
            }
            Deed::Lost => (room.pull, room.slide) = (None, None),
            Deed::Hold => room.slide = finger.touch.then_some((finger.y, 0.0, room.now)),
            Deed::Slide => {
                if let Some((from, by, _)) = &mut room.slide {
                    *by = (finger.y - *from).max(0.0).round();
                }
            }
            Deed::Drop => {
                let Some((_, by, since)) = room.slide.take() else { return };
                if by > 90.0 || by > 24.0 && room.now - since < 260.0 {
                    out.click = Some(format!("{}-shut", self.uid));
                }
            }
            Deed::Gone(mark) => room.leaving.retain(|(_, _, own)| *own != mark),
            Deed::Aged => {
                if room.now - room.came >= 1_500.0 {
                    room.fresh.clear();
                }
            }
            Deed::Away => room.away = true,
            Deed::Heard(text) => room.load(rows, &text),
            Deed::Close => out.shut = true,
            Deed::Flip => out.flip = true,
            Deed::FindKey => match finger.key.as_str() {
                "ArrowDown" | "Enter" => out.focus = self.order(room, rows).first().map(|id| spot(&self.uid, id)),
                "Escape" => out.shut = true,
                _ => {}
            },
        }
    }

    fn undo(&self, room: &mut Room, rows: &mut [InboxRow], out: &mut Out) {
        let Some(undo) = room.undo.take() else { return };
        for old in &undo.before {
            change(rows, &old.id, &mut |row| {
                row.unread = old.unread;
                row.archived = old.archived;
                row.deleted = old.deleted;
                row.until = old.until;
                row.inside.clone_from(&old.inside);
            });
        }
        let ids: Vec<String> = undo.before.iter().map(|row| row.id.clone()).collect();
        room.leaving.retain(|(id, ..)| !ids.contains(id));
        if let Some(prefs) = undo.prefs {
            room.prefs = prefs;
            out.tales.push(Tale::Settings);
        }
        let mark = room.next();
        room.said = (mark, self.speech.say("undo"));
        if let Some(first) = ids.first() {
            out.focus = Some(spot(&self.uid, first));
        }
        room.fresh.clone_from(&ids);
        room.came = room.now;
        out.later.push((1_600, Deed::Aged));
        if !ids.is_empty() {
            out.tales.push(Tale::Undo(ids));
        }
    }

    fn sync(&self, room: &mut Room, rows: &[InboxRow], out: &mut Out) {
        let here: Vec<&InboxRow> = rows.iter().filter(|row| self.base(room, row)).collect();
        if !room.started {
            room.started = true;
            room.known = rows.iter().map(|row| row.id.clone()).collect();
            return;
        }
        let new: Vec<&InboxRow> = here.into_iter().filter(|row| row.unread && !room.known.contains(&row.id)).collect();
        let older = self.more && room.asked > 0 && rows.len() > room.asked && rows.first().is_some_and(|row| room.known.contains(&row.id));
        let known: std::collections::HashSet<&String> = room.known.iter().collect();
        let late: Vec<String> = rows.iter().filter(|row| !known.contains(&row.id)).map(|row| row.id.clone()).collect();
        room.met.extend(late.iter().map(|id| (id.clone(), room.now)));
        room.known.extend(late);
        if new.is_empty() || older {
            room.asked = 0;
            return;
        }
        let ids: Vec<String> = new.iter().map(|row| row.id.clone()).collect();
        if !room.quiet_now(self.quiet) {
            room.ring = room.ring.wrapping_add(1);
            out.sound = room.prefs.sound;
            out.feel = true;
            if room.prefs.desktop {
                out.notices = new.iter().take(3).map(|row| (if row.who().is_empty() { self.speech.say("name") } else { row.who().to_string() }, row.title.replace("**", ""))).collect();
            }
        }
        room.tally += ids.len();
        if room.scrolled {
            room.held.extend(ids);
        } else {
            room.fresh.extend(ids);
            room.came = room.now;
            out.later.push((1_600, Deed::Aged));
        }
        out.later.push((900, Deed::Say));
    }

    pub fn tell(&self, tale: &Tale, room: &Room, rows: &[InboxRow]) {
        let bells = &self.bells;
        let list = |bell: &Option<Listed>, ids: &[String]| {
            if let Some(bell) = bell {
                bell(ids.to_vec());
            }
        };
        let plain = |bell: &Option<Run>| {
            if let Some(bell) = bell {
                bell();
            }
        };
        match tale {
            Tale::Open(id) => {
                if let Some(open) = &bells.open {
                    open(id.clone());
                }
            }
            Tale::Read(ids, on) => {
                if let Some(read) = &bells.read {
                    for id in ids {
                        read(id.clone(), *on);
                    }
                }
            }
            Tale::Act(id, name) => {
                if let Some(act) = &bells.act {
                    act(id.clone(), name.clone());
                }
            }
            Tale::Reply(id, text) => {
                if let Some(reply) = &bells.reply {
                    reply(id.clone(), text.clone());
                }
            }
            Tale::Archive(ids) => list(&bells.archive, ids),
            Tale::Delete(ids) => list(&bells.delete, ids),
            Tale::Undo(ids) => list(&bells.undo, ids),
            Tale::Snooze(ids, until) => {
                if let Some(snooze) = &bells.snooze {
                    snooze(ids.clone(), *until);
                }
            }
            Tale::Clear => plain(&bells.clear),
            Tale::More => plain(&bells.more),
            Tale::Retry => plain(&bells.retry),
            Tale::Settings => {
                if let Some(settings) = &bells.settings {
                    settings(room.prefs.clone());
                }
            }
            Tale::All => {}
        }
        let moved = !matches!(tale, Tale::Open(_) | Tale::More | Tale::Retry | Tale::Settings | Tale::Clear);
        if let Some(change) = bells.change.as_ref().filter(|_| moved) {
            change(rows.iter().filter(|row| !row.deleted).cloned().collect());
        }
    }
}

fn flip(list: &mut Vec<String>, id: &str) {
    match list.iter().position(|own| own == id) {
        Some(at) => {
            list.remove(at);
        }
        None => list.push(id.into()),
    }
}
