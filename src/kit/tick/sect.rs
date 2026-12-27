mod draw;
mod rows;
mod see;

use std::rc::Rc;

use super::{whole, Act, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::cx;
use crate::{Maybe, Num, Strs, Visual};

pub use rows::{blend, entries, recalled, settled, written, Entry, Kept, Pool, Slot};
pub use see::{changed, packed, tally, unpacked, Found, Sight, Tally, Typed};

pub type Run = Rc<dyn Fn()>;
pub type Bell<T> = Rc<dyn Fn(T)>;
pub type Judge = Rc<dyn Fn(usize) -> Option<String>>;

pub fn runner(run: impl Fn() + 'static) -> Run {
    Rc::new(run)
}

pub fn bell<T>(ring: impl Fn(T) + 'static) -> Bell<T> {
    Rc::new(ring)
}

pub fn judge<R: Maybe>(check: impl Fn(usize) -> R + 'static) -> Judge {
    Rc::new(move |step| check(step).maybe())
}

const LEAVE: u32 = 260;
const SETTLE: u32 = 350;
const REGRET: u32 = 7000;
const USUAL_MOST: usize = 10;
const TALLEST_POOL: usize = 60;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mark(pub Option<String>);

impl Mark {
    pub fn text(&self, usual: &str) -> Option<String> {
        self.0.as_ref().map(|text| if text.is_empty() { usual.to_string() } else { text.clone() })
    }
}

impl From<bool> for Mark {
    fn from(on: bool) -> Mark {
        Mark(on.then(String::new))
    }
}

impl From<&str> for Mark {
    fn from(text: &str) -> Mark {
        Mark(text.maybe())
    }
}

impl From<String> for Mark {
    fn from(text: String) -> Mark {
        Mark(text.maybe())
    }
}

impl<T: Maybe> From<Option<T>> for Mark {
    fn from(text: Option<T>) -> Mark {
        Mark(text.maybe())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spans(pub Vec<usize>);

impl From<&str> for Spans {
    fn from(text: &str) -> Spans {
        Spans(text.split([' ', ',']).filter(|word| !word.is_empty()).map(|word| word.parse().unwrap_or(0)).collect())
    }
}

impl<T: ToString, const N: usize> From<[T; N]> for Spans {
    fn from(all: [T; N]) -> Spans {
        Spans(all.iter().map(|one| one.to_string().parse().unwrap_or(0)).collect())
    }
}

impl<T: ToString> From<Vec<T>> for Spans {
    fn from(all: Vec<T>) -> Spans {
        Spans(all.iter().map(|one| one.to_string().parse().unwrap_or(0)).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Faults(pub Vec<(String, String)>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for Faults {
    fn from(all: [(A, B); N]) -> Faults {
        Faults(all.into_iter().map(|(field, why)| (field.into(), why.into())).collect())
    }
}

impl<A: Into<String>, B: Into<String>> From<Vec<(A, B)>> for Faults {
    fn from(all: Vec<(A, B)>) -> Faults {
        Faults(all.into_iter().map(|(field, why)| (field.into(), why.into())).collect())
    }
}

props! {
    Formset [
        "card", "split", "disabled",
        "boxed", "right", "inset", "table", "notch", "rail", "banner", "panel", "bento", "compact", "wide", "tight", "roomy", "flow", "center",
        "progress", "required", "optional", "pinned", "faults", "done",
        "fold", "digest", "switch", "addable",
        "numbered", "sortable", "copies",
        "busy", "saved", "dirty", "skeleton", "readonly", "locked", "sticky", "track",
        "steps", "tabs", "accordion", "ask", "dots", "numbers", "segments", "bar", "review", "free", "bare",
        "glow", "neon", "aurora", "clay", "raised", "crystal", "glass", "paper", "terminal", "spotlight", "appear",
        "haptic", "sound",
    ] {
        level: Num,
        title: String,
        text: String,
        cols: Num,
        actions: N,
        title_class: String,
        text_class: String,
        grid_class: String,
        body_class: String,
        head_class: String,
        icon: Visual,
        badge: String,
        eyebrow: String,
        step: Num,
        tools: N,
        help: String,
        learn: String,
        learn_text: String,
        cover: String,
        face: N,
        spans: Spans,
        progress: Num,
        done: bool,
        open: bool,
        summary: N,
        group: String,
        add: String,
        remove: String,
        name: String,
        item: String,
        heads: Strs,
        widths: String,
        min: Num,
        max: Num,
        empty: String,
        busy: Mark,
        saved: Mark,
        dirty: Mark,
        nudge: Num,
        skeleton: bool,
        lock: Mark,
        lock_title: String,
        unlock: N,
        error: String,
        errors: Faults,
        good: String,
        warn: String,
        note: String,
        actions_text: String,
        align: String,
        footer: N,
        titles: Strs,
        next: String,
        back: String,
        send: String,
        skip: String,
        thanks: N,
        again: String,
        motion: String,
        remember: String,
        draft: String,
        autosave: Num,
        hotkey: String,
        change: Bell<Vec<Entry>>,
        moved: Bell<usize>,
        toggled: Bell<bool>,
        check: Judge,
        save: Run,
        discard: Run,
        finish: Run,
        live: bool,
        changes: Num,
        landing: String,
        sights: Vec<Sight>,
        mark: Bell<Vec<String>>,
        submit: Run,
        revert: Run,
        rebase: Run,
    }
}

const FACES: [&str; 9] = ["glow", "neon", "aurora", "clay", "raised", "crystal", "glass", "paper", "terminal"];

impl<N> Formset<N> {
    pub fn split(&self) -> bool {
        self.look.has("split")
    }

    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&[
            "m-0 min-w-0 w-full border-0 p-0 text-left",
            if self.split() { "grid gap-x-8 gap-y-6 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)]" } else { "grid gap-6" },
        ]))
    }

    pub fn body_classes(&self) -> &'static str {
        if self.look.has("card") {
            "@container min-w-0 rounded-2xl border border-stone-900/10 bg-white shadow-sm dark:border-white/10 dark:bg-stone-900"
        } else {
            "@container min-w-0"
        }
    }

    pub fn columns(&self) -> usize {
        self.cols.map_or(2.0, Num::get).round().clamp(1.0, 6.0) as usize
    }

    pub fn grid_classes(&self) -> String {
        let grid = match self.columns() {
            1 => "grid grid-cols-1 gap-x-6 gap-y-5",
            2 => "grid grid-cols-1 gap-x-6 gap-y-5 @md:grid-cols-2 @max-md:*:col-span-full! [&>[class*=col-span-2]]:col-span-full!",
            3 => "grid grid-cols-1 gap-x-6 gap-y-5 @md:grid-cols-2 @2xl:grid-cols-3 @max-md:*:col-span-full! [&>[class*=col-span-3]]:col-span-full! [&>.grid:has(>label)]:grid-cols-[minmax(0,1fr)]",
            _ => "grid grid-cols-1 gap-x-6 gap-y-5 @md:grid-cols-2 @2xl:grid-cols-4 @max-md:*:col-span-full! @max-2xl:[&>[class*=col-span-3]]:col-span-full! [&>[class*=col-span-4]]:col-span-full! [&>.grid:has(>label)]:grid-cols-[minmax(0,1fr)]",
        };
        crate::tw(&cx(&[grid, if self.look.has("card") { "p-5 sm:p-6" } else { "" }]), self.grid_class.as_deref())
    }

    pub fn actions_class(&self) -> &'static str {
        if self.look.has("card") {
            "flex flex-wrap items-center justify-end gap-3 rounded-b-2xl border-t border-stone-900/10 bg-stone-50 px-5 py-4 sm:px-6 dark:border-white/10 dark:bg-white/[0.03]"
        } else {
            "mt-6 flex flex-wrap items-center justify-end gap-3"
        }
    }

    pub fn title_classes(&self) -> String {
        crate::tw("text-base font-semibold text-stone-950 dark:text-white", self.title_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        crate::tw("mt-1 max-w-prose text-sm leading-6 text-stone-500 dark:text-stone-400", self.text_class.as_deref())
    }

    pub fn flow(&self) -> bool {
        self.look.has("steps") || self.look.has("ask")
    }

    pub fn shelf(&self) -> bool {
        self.flow() || self.look.has("tabs") || self.look.has("accordion")
    }

    pub fn most(&self) -> usize {
        whole(self.max).unwrap_or(USUAL_MOST).clamp(1, TALLEST_POOL)
    }

    pub fn least(&self) -> usize {
        whole(self.min).unwrap_or(0).min(self.most())
    }

    pub fn watched(&self) -> bool {
        self.look.has("track") || self.draft.is_some() || self.autosave.is_some()
    }

    pub fn hears(&self) -> bool {
        self.watched() || self.look.has("review") || self.look.has("digest")
    }

    pub fn shut(&self) -> bool {
        self.look.has("disabled") || (self.lock.as_ref().map_or(self.look.has("locked"), |lock| lock.0.is_some()))
    }

    pub fn start(&self) -> Now {
        Now { on: self.open.unwrap_or(false), at: 0, rows: Vec::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub on: bool,
    pub at: usize,
    pub rows: Vec<Entry>,
}

pub trait Fit: Clone + PartialEq + 'static {
    fn lend(&self, now: &mut Now);
    fn take(now: &Now) -> Self;
}

impl Fit for bool {
    fn lend(&self, now: &mut Now) {
        now.on = *self;
    }
    fn take(now: &Now) -> bool {
        now.on
    }
}

macro_rules! places {
    ($($ty:ty)*) => {$(
        impl Fit for $ty {
            fn lend(&self, now: &mut Now) {
                now.at = usize::try_from(*self).unwrap_or(0);
            }
            fn take(now: &Now) -> $ty {
                <$ty>::try_from(now.at).unwrap_or_default()
            }
        }
    )*};
}
places!(usize i32 u32 i64 u8);

impl Fit for Vec<Entry> {
    fn lend(&self, now: &mut Now) {
        now.rows.clone_from(self);
    }
    fn take(now: &Now) -> Vec<Entry> {
        now.rows.clone()
    }
}

pub fn taken<T: Fit>(now: &Now, _: &T) -> T {
    T::take(now)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Flip,
    Open,
    Shut,
    Regret,
    Forget(u32),
    Add,
    Take(u32),
    Gone(u32),
    Twin(u32),
    Grab(u32),
    Over(u32),
    Pull(u32),
    Drop,
    Tap(u32),
    Key(u32),
    Shift(u32, bool),
    Submit,
    Tried,
    Back,
    Skip,
    Go(usize),
    Tab(usize),
    Fold(usize),
    Bad(String),
    Good(String),
    Save,
    Discard,
    Saw(String),
    Again,
    Settled,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drag {
    pub id: u32,
    pub tall: f64,
    pub last: f64,
    pub down: bool,
    pub moved: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub tried: bool,
    pub heard: bool,
    pub wrong: Vec<String>,
    pub shown: Vec<String>,
    pub back: bool,
    pub moving: bool,
    pub seen: usize,
    pub skipped: Vec<usize>,
    pub shut: bool,
    pub over: bool,
    pub leaving: Vec<u32>,
    pub fresh: Vec<u32>,
    pub gone: Option<(usize, Entry)>,
    pub regret: bool,
    pub drag: Option<Drag>,
    pub dragged: bool,
    pub lifted: Option<u32>,
    pub slid: Option<(u32, bool, usize)>,
}

pub struct Kit {
    p: Formset<()>,
    held: Vec<&'static str>,
    kids: usize,
    id: String,
    uid: String,
}

macro_rules! carried {
    ($p:ident $out:ident; $($field:ident)*) => { $($out.$field = $p.$field;)* };
}

fn and(all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl Kit {
    pub fn new<N>(mut p: Formset<N>, uid: &str) -> (Kit, Slots<N>) {
        let id = p.look.id_with("formset", uid);
        let mut held = Vec::new();
        let mut panels = Vec::new();
        for (name, slot) in [
            ("actions", p.actions.take()), ("tools", p.tools.take()), ("face", p.face.take()), ("summary", p.summary.take()),
            ("unlock", p.unlock.take()), ("footer", p.footer.take()), ("thanks", p.thanks.take()),
        ] {
            if let Some(slot) = slot {
                held.push(name);
                panels.push(slot);
            }
        }
        let kids = std::mem::take(&mut p.kids);
        let mut out = Formset::<()> { look: p.look, ..Formset::default() };
        carried!(p out; level title text cols title_class text_class grid_class body_class head_class icon badge eyebrow step help learn learn_text cover spans progress done
            open group add remove name item heads widths min max empty busy saved dirty nudge skeleton lock lock_title error errors good warn note actions_text align
            titles next back send skip again motion remember draft autosave hotkey change moved toggled check save discard finish live changes landing sights mark submit revert rebase);
        (Kit { p: out, held, kids: kids.len(), id, uid: uid.into() }, Slots { kids, reveal: None, panels })
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn mark(&self, mark: Option<&Mark>, word: &str, usual: &str) -> Option<String> {
        mark.map_or_else(|| self.has(word).then(|| usual.to_string()), |mark| mark.text(usual))
    }

    fn sights(&self) -> &[Sight] {
        self.p.sights.as_deref().unwrap_or_default()
    }

    fn steps(&self) -> usize {
        self.kids + usize::from(self.has("review"))
    }

    fn step_id(&self, at: usize) -> String {
        format!("{}-s{at}", self.id)
    }

    fn tab_id(&self, at: usize) -> String {
        format!("{}-t{at}", self.id)
    }

    fn row_id(&self, id: u32) -> String {
        format!("{}-r{id}", self.id)
    }

    fn add_id(&self) -> String {
        format!("{}-add", self.id)
    }

    fn item(&self) -> &str {
        self.p.item.as_deref().unwrap_or("Row")
    }

    fn title_of(&self, at: usize) -> String {
        if let Some(title) = self.p.titles.as_ref().and_then(|all| all.get(at)) {
            return title.into();
        }
        if at >= self.kids {
            return "Review".into();
        }
        let sight = self.sights().get(at);
        let found = sight.map(|sight| if sight.title.is_empty() { sight.seen().next().map_or("", |found| &found.label) } else { &sight.title });
        found.filter(|title| !title.is_empty()).map_or_else(|| format!("Step {}", at + 1), Into::into)
    }

    fn optional(&self, at: usize) -> bool {
        self.sights().get(at).is_some_and(|sight| sight.optional)
    }

    fn scope(&self, at: usize) -> Vec<&Found> {
        match self.p.shelf() {
            true => self.sights().get(at).map(|sight| sight.seen().collect()).unwrap_or_default(),
            false => self.sights().iter().flat_map(Sight::seen).collect(),
        }
    }

    fn faults(&self, mind: &Mind, at: usize) -> Vec<&Found> {
        self.scope(at).into_iter().filter(|found| mind.sect.wrong.contains(&found.id)).collect()
    }

    fn names(&self, faults: &[&Found]) -> String {
        let names: Vec<String> = faults.iter().map(|found| if found.label.is_empty() { "A field".into() } else { found.label.clone() }).collect();
        match names.len() {
            0 => String::new(),
            1 if names[0].ends_with('?') => "This one needs an answer".into(),
            1 => format!("{} needs a look", names[0]),
            2 | 3 => format!("{} need a look", and(&names)),
            count => format!("{count} fields need a look"),
        }
    }

    fn show(&self, mind: &mut Mind, at: usize, deeds: &mut Deeds<Now>) {
        let shown: Vec<String> = if mind.sect.tried { self.faults(mind, at).iter().map(|found| found.id.clone()).collect() } else { Vec::new() };
        if shown.is_empty() && !mind.sect.shown.is_empty() {
            mind.note = None;
        }
        if shown != mind.sect.shown {
            mind.sect.shown.clone_from(&shown);
            if let Some(mark) = self.p.mark.clone() {
                deeds.call(move || mark(shown));
            }
        }
    }

    fn refused(&self, mind: &mut Mind, at: usize, deeds: &mut Deeds<Now>) -> bool {
        let faults = self.faults(mind, at);
        let Some(first) = faults.first().map(|found| found.id.clone()) else { return false };
        let names = self.names(&faults);
        mind.sect.tried = true;
        mind.said.clone_from(&names);
        mind.refuse("step", Some(names));
        deeds.focus = Some(first);
        deeds.tone = Some(180.0);
        self.show(mind, at, deeds);
        true
    }

    fn land(&self, at: usize) -> String {
        self.sights().get(at).and_then(Sight::first).map_or_else(|| self.step_id(at), |found| found.id.clone())
    }

    fn go(&self, mind: &mut Mind, now: &Now, to: usize, deeds: &mut Deeds<Now>) {
        let to = to.min(self.steps().saturating_sub(1));
        if to == now.at {
            return;
        }
        mind.sect.moving = true;
        deeds.later.push((SETTLE, Act::Sect(Deed::Settled)));
        mind.sect.back = to < now.at;
        mind.sect.seen = mind.sect.seen.max(to).max(now.at);
        mind.sect.tried = false;
        mind.note = None;
        mind.said = format!("Step {} of {}: {}", to + 1, self.steps(), self.title_of(to));
        self.show(mind, to, deeds);
        deeds.value = Some(Now { at: to, ..now.clone() });
        deeds.focus = Some(self.land(to));
        deeds.tone = Some(520.0);
        if let Some(moved) = self.p.moved.clone() {
            deeds.call(move || moved(to));
        }
    }

    fn submit(&self, mind: &mut Mind, now: &Now, deeds: &mut Deeds<Now>) {
        if self.mark(self.p.busy.as_ref(), "busy", "").is_some() || mind.sect.over || mind.sect.moving {
            return;
        }
        mind.sect.skipped.retain(|at| *at != now.at);
        if self.refused(mind, now.at, deeds) {
            return;
        }
        if let Some(why) = self.p.check.as_ref().and_then(|check| check(now.at)) {
            mind.said.clone_from(&why);
            mind.refuse("step", Some(why));
            deeds.tone = Some(180.0);
            return;
        }
        if now.at + 1 < self.steps() {
            return self.go(mind, now, now.at + 1, deeds);
        }
        let early = (0..self.kids).filter(|at| !mind.sect.skipped.contains(at)).find(|at| !self.faults(mind, *at).is_empty());
        if let Some(at) = early {
            self.go(mind, now, at, deeds);
            self.refused(mind, at, deeds);
            return;
        }
        mind.sect.tried = false;
        mind.note = None;
        mind.said = "Sent".into();
        mind.sect.over = self.held.contains(&"thanks") && self.p.done.is_none();
        deeds.tone = Some(780.0);
        for run in [self.p.finish.clone(), self.p.submit.clone(), self.p.rebase.clone()].into_iter().flatten() {
            deeds.call(move || run());
        }
    }

    fn most(&self) -> usize {
        self.p.most()
    }

    fn landing(&self) -> Option<String> {
        self.p.landing.clone().filter(|id| !id.is_empty())
    }

    fn least(&self) -> usize {
        self.p.least()
    }

    fn put(&self, mind: &mut Mind, now: &Now, at: usize, entry: Entry, deeds: &mut Deeds<Now>) {
        let mut rows = now.rows.clone();
        let at = at.min(rows.len());
        mind.sect.fresh.retain(|id| *id != entry.id());
        mind.sect.fresh.push(entry.id());
        rows.insert(at, entry);
        mind.note = None;
        mind.sect.lifted = None;
        deeds.value = Some(Now { rows, ..now.clone() });
        deeds.tone = Some(620.0);
    }

    fn shift(&self, mind: &mut Mind, now: &Now, id: u32, to: usize, deeds: &mut Deeds<Now>) -> bool {
        let Some(from) = now.rows.iter().position(|entry| entry.id() == id) else { return false };
        let to = to.min(now.rows.len() - 1);
        if from == to {
            return false;
        }
        let mut rows = now.rows.clone();
        let entry = rows.remove(from);
        let neighbour = now.rows[to].id();
        rows.insert(to, entry);
        mind.sect.slid = Some((neighbour, to > from, mind.sect.slid.as_ref().map_or(0, |(.., count)| count + 1)));
        mind.said = format!("{} moved to {} of {}", self.item(), to + 1, rows.len());
        deeds.value = Some(Now { rows, ..now.clone() });
        deeds.tone = Some(440.0);
        true
    }

    fn toggle(&self, mind: &mut Mind, now: &Now, on: bool, deeds: &mut Deeds<Now>) {
        if now.on == on || self.has("disabled") {
            return;
        }
        deeds.value = Some(Now { on, ..now.clone() });
        deeds.tone = Some(if on { 620.0 } else { 360.0 });
        let what = self.p.title.as_deref().unwrap_or("Section");
        mind.said = match (self.has("switch"), self.has("addable"), on) {
            (true, _, true) => format!("{what} is on"),
            (true, _, false) => format!("{what} is off"),
            (_, true, true) => format!("{what} added"),
            (_, true, false) => format!("{what} removed"),
            _ => String::new(),
        };
        if let Some(toggled) = self.p.toggled.clone() {
            deeds.call(move || toggled(on));
        }
    }

    fn act_on(&self, mind: &mut Mind, now: &Now, deed: &Deed, press: &Press, deeds: &mut Deeds<Now>) {
        let place = |id: u32| now.rows.iter().position(|entry| entry.id() == id);
        match deed {
            Deed::Flip => self.toggle(mind, now, !now.on, deeds),
            Deed::Open => {
                self.toggle(mind, now, true, deeds);
                mind.sect.regret = false;
                deeds.focus = self.scope(0).first().map(|found| found.id.clone());
            }
            Deed::Shut => {
                self.toggle(mind, now, false, deeds);
                mind.sect.regret = true;
                deeds.focus = Some(self.add_id());
                deeds.later.push((REGRET, Act::Sect(Deed::Forget(mind.renew()))));
            }
            Deed::Regret => {
                if let Some((at, entry)) = mind.sect.gone.take() {
                    deeds.focus = Some(self.row_id(entry.id()));
                    self.put(mind, now, at, entry, deeds);
                    mind.said = format!("{} is back", self.item());
                } else if mind.sect.regret {
                    self.toggle(mind, now, true, deeds);
                }
                mind.sect.regret = false;
            }
            Deed::Forget(stamp) => if *stamp == mind.stamp {
                mind.sect.gone = None;
                mind.sect.regret = false;
            },
            Deed::Add => {
                if now.rows.len() >= self.most() {
                    let why = format!("{} is the most you can add", self.most());
                    mind.said.clone_from(&why);
                    mind.refuse("add", Some(why));
                    return;
                }
                self.put(mind, now, now.rows.len(), Entry::new(), deeds);
                mind.said = format!("{} {} added", self.item(), now.rows.len() + 1);
                deeds.focus = self.landing();
            }
            Deed::Twin(id) => if let Some(at) = place(*id) {
                if now.rows.len() >= self.most() {
                    return self.act_on(mind, now, &Deed::Add, press, deeds);
                }
                self.put(mind, now, at + 1, now.rows[at].twin(), deeds);
                mind.said = format!("{} copied", self.item());
                deeds.focus = self.landing();
            },
            Deed::Take(id) => {
                let staying = now.rows.iter().filter(|entry| !mind.sect.leaving.contains(&entry.id())).count();
                if place(*id).is_none() || mind.sect.leaving.contains(id) {
                    return;
                }
                if staying <= self.least() {
                    let why = format!("Keep at least {}", self.least());
                    mind.said.clone_from(&why);
                    mind.refuse("add", Some(why));
                    return;
                }
                mind.sect.leaving.push(*id);
                mind.said = format!("{} removed", self.item());
                deeds.tone = Some(300.0);
                deeds.later.push((LEAVE, Act::Sect(Deed::Gone(*id))));
                deeds.focus = Some(self.add_id());
            }
            Deed::Gone(id) => {
                mind.sect.leaving.retain(|one| one != id);
                mind.sect.fresh.retain(|one| one != id);
                if let Some(at) = place(*id) {
                    let mut rows = now.rows.clone();
                    let entry = rows.remove(at);
                    if !entry.is_empty() {
                        mind.sect.gone = Some((at, entry));
                        deeds.later.push((REGRET, Act::Sect(Deed::Forget(mind.renew()))));
                    }
                    mind.note = None;
                    deeds.value = Some(Now { rows, ..now.clone() });
                }
            }
            Deed::Grab(id) => if press.button == 0 {
                mind.sect.dragged = false;
                mind.sect.drag = Some(Drag { id: *id, tall: 0.0, last: press.page.1, down: false, moved: false });
            },
            Deed::Over(id) => if let Some(drag) = mind.sect.drag.clone() {
                if press.buttons == 0 {
                    mind.sect.drag = None;
                } else if let Some(to) = place(*id).filter(|_| *id != drag.id) {
                    if self.shift(mind, now, drag.id, to, deeds) {
                        mind.sect.drag = Some(Drag { moved: true, ..drag });
                    }
                }
            },
            Deed::Pull(id) => self.pull(mind, now, *id, press, deeds),
            Deed::Drop => mind.sect.dragged = mind.sect.drag.take().is_some_and(|drag| drag.moved),
            Deed::Tap(id) => {
                let moved = std::mem::take(&mut mind.sect.dragged);
                mind.sect.lifted = (!moved && mind.sect.lifted != Some(*id)).then_some(*id);
            }
            Deed::Key(id) => if let Some(at) = place(*id) {
                let to = match press.key.as_str() {
                    "ArrowUp" => at.checked_sub(1),
                    "ArrowDown" => Some(at + 1),
                    "Home" => Some(0),
                    "End" => Some(now.rows.len() - 1),
                    "Escape" => {
                        mind.sect.lifted = None;
                        None
                    }
                    _ => None,
                };
                if to.is_some_and(|to| self.shift(mind, now, *id, to, deeds)) {
                    deeds.focus = Some(format!("{}-grip", self.row_id(*id)));
                }
            },
            Deed::Shift(id, down) => if let Some(at) = place(*id) {
                if let Some(to) = if *down { Some(at + 1) } else { at.checked_sub(1) } {
                    self.shift(mind, now, *id, to, deeds);
                }
            },
            Deed::Tried => if !mind.sect.moving {
                mind.sect.tried = true;
                self.show(mind, now.at, deeds);
            }
            Deed::Submit => self.submit(mind, now, deeds),
            Deed::Back => if let Some(to) = now.at.checked_sub(1) {
                self.go(mind, now, to, deeds);
            },
            Deed::Skip => {
                if !mind.sect.skipped.contains(&now.at) {
                    mind.sect.skipped.push(now.at);
                }
                self.go(mind, now, now.at + 1, deeds);
            }
            Deed::Go(to) => {
                let known = *to <= mind.sect.seen.max(now.at) || self.has("free");
                if !known || (*to > now.at && !self.has("free") && !mind.sect.skipped.contains(&now.at) && self.refused(mind, now.at, deeds)) {
                    return;
                }
                self.go(mind, now, *to, deeds);
            }
            Deed::Tab(at) => {
                let last = self.steps().saturating_sub(1);
                let to = match press.key.as_str() {
                    "" => *at,
                    "ArrowRight" | "ArrowDown" => if *at == last { 0 } else { at + 1 },
                    "ArrowLeft" | "ArrowUp" => if *at == 0 { last } else { at - 1 },
                    "Home" => 0,
                    "End" => last,
                    _ => return,
                };
                if to != now.at {
                    self.go(mind, now, to, deeds);
                }
                deeds.focus = Some(self.tab_id(to));
            }
            Deed::Fold(at) => {
                if *at == now.at {
                    mind.sect.shut = !mind.sect.shut;
                    return;
                }
                mind.sect.shut = false;
                self.go(mind, now, *at, deeds);
                deeds.focus = None;
            }
            Deed::Bad(id) => {
                mind.sect.heard = true;
                if !mind.sect.wrong.contains(id) {
                    mind.sect.wrong.push(id.clone());
                }
                self.show(mind, now.at, deeds);
            }
            Deed::Good(id) => {
                mind.sect.heard = true;
                mind.sect.wrong.retain(|one| one != id);
                self.show(mind, now.at, deeds);
            }
            Deed::Save => {
                if self.refused(mind, now.at, deeds) {
                    return;
                }
                let hidden = if self.p.shelf() { (0..self.kids).find(|at| !self.faults(mind, *at).is_empty()) } else { None };
                if let Some(at) = hidden {
                    mind.sect.shut = false;
                    self.go(mind, now, at, deeds);
                    self.refused(mind, at, deeds);
                    return;
                }
                deeds.tone = Some(700.0);
                for run in [self.p.save.clone(), self.p.rebase.clone()].into_iter().flatten() {
                    deeds.call(move || run());
                }
            }
            Deed::Discard => {
                mind.sect.tried = false;
                self.show(mind, now.at, deeds);
                mind.said = "Changes undone".into();
                for run in [self.p.revert.clone(), self.p.discard.clone()].into_iter().flatten() {
                    deeds.call(move || run());
                }
            }
            Deed::Saw(id) => deeds.focus = Some(id.clone()),
            Deed::Settled => mind.sect.moving = false,
            Deed::Again => {
                mind.sect.over = false;
                mind.sect.seen = 0;
                mind.sect.back = true;
                mind.said.clear();
                deeds.focus = Some(self.land(0));
                deeds.value = Some(Now { at: 0, ..now.clone() });
            }
        }
    }

    fn pull(&self, mind: &mut Mind, now: &Now, id: u32, press: &Press, deeds: &mut Deeds<Now>) {
        let Some(drag) = mind.sect.drag.clone().filter(|drag| drag.id == id && press.buttons != 0) else { return };
        let Some(at) = now.rows.iter().position(|entry| entry.id() == id) else { return };
        let off = press.offset.1;
        let step = if drag.tall > 0.0 { drag.tall * 0.55 } else { 46.0 };
        let gone = press.page.1 - drag.last;
        let down = off > 0.0;
        let turned = drag.moved && down != drag.down;
        let ready = if turned { gone.abs() > step.max(24.0) && (gone > 0.0) == down } else { (off - 18.0).abs() > step };
        let to = if down { Some(at + 1).filter(|to| *to < now.rows.len()) } else { at.checked_sub(1) };
        if let Some(to) = to.filter(|_| ready) {
            if self.shift(mind, now, id, to, deeds) {
                let tall = if drag.moved { gone.abs().max(40.0) } else { 0.0 };
                mind.sect.drag = Some(Drag { id, tall, last: press.page.1, down, moved: true });
            }
        }
    }

    pub fn still<N>(&self, slots: Slots<N>) -> Part<N> {
        self.view(&Mind::default(), &self.p.start(), slots, false)
    }
}

impl Engine for Kit {
    type Value = Now;

    fn act(&self, mind: &mut Mind, now: &Now, act: &Act, press: &Press) -> Deeds<Now> {
        let mut deeds = Deeds::default();
        if let Act::Sect(deed) = act {
            mind.live = true;
            self.act_on(mind, now, deed, press, &mut deeds);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, now: &Now, slots: Slots<N>) -> Part<N> {
        self.view(mind, now, slots, true)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        let first = self.sights().iter().find_map(Sight::first).map(|found| Deed::Saw(found.id.clone()));
        let deed = if self.p.save.is_some() { Some(Deed::Save) } else if self.has("addable") { Some(Deed::Open) } else { first };
        self.p.hotkey.clone().zip(deed.map(Act::Sect)).into_iter().collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone()
    }

    fn save(&self, mind: &Mind, now: &Now) -> String {
        format!("{} {} {}\n{}", u8::from(now.on), now.at, mind.sect.seen, written(&now.rows))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> Now {
        let (head, rows) = text.split_once('\n').unwrap_or((text, ""));
        let mut parts = head.split(' ').map(|part| part.parse::<usize>().unwrap_or(0));
        let (on, at, seen) = (parts.next() == Some(1), parts.next().unwrap_or(0), parts.next().unwrap_or(0));
        let last = self.steps().saturating_sub(1);
        mind.sect.seen = seen.min(last);
        Now { on, at: at.min(last), rows: if rows.is_empty() { Vec::new() } else { recalled(rows) } }
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

#[macro_export]
macro_rules! formset {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_sect!($o [] __sect_light $b $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start formset Formset; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start formset Formset; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_sect {
    ([] $row:tt $path:ident [] $p:ident $a:tt $b:tt) => { $crate::$path!($p $a $b $row) };
    ([] $row:tt $path:ident [$($v:tt)+] $p:ident $a:tt $b:tt) => { $crate::__sect_live!($p $a $b $row) };
    ([{row $f:expr} $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] [$f] __sect_live $($n)*) };
    ([title $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([level $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([text $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([cols $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([actions $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([title_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([text_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([grid_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([(card) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([(split) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([(disabled) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $($n)*) };
    ([($(switch)? $(addable)? $(steps)? $(tabs)? $(accordion)? $(ask)? $(track)?) $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([$new:tt $($o:tt)*] $row:tt __sect_live $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([remember $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([draft $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([autosave $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([hotkey $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([toggled $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([save $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([discard $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_live $($n)*) };
    ([$new:tt $($o:tt)*] $row:tt $path:ident $($n:tt)*) => { $crate::__weigh_sect!([$($o)*] $row __sect_calm $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_light {
    ($p:ident [$($a:tt)*] $b:tt $row:tt) => {{
        let __uid = uid();
        let __id = $p.look.id_with("formset", &__uid);
        let __title_id = ::std::format!("{__id}-title");
        let __title = $p.title.take();
        let __text = $p.text.take();
        let __kids = ::std::mem::take(&mut $p.kids);
        let __actions = $p.actions.take();
        fieldset![class: $p.root_class(), id: __id.clone(), disabled: $p.look.has("disabled"),
            aria-labelledby: __title.as_ref().map(|_| __title_id.clone()), $($a)*
            (__title.is_some() || __text.is_some()).then(|| div![class: "min-w-0",
                __title.map(|title| $crate::__titled!($p 2; class: $p.title_classes(), id: __title_id.clone(), title)),
                __text.map(|text| p![class: $p.text_classes(), text]),
            ]),
            div![class: $p.body_classes(),
                div![class: $p.grid_classes(), __kids],
                __actions.map(|actions| div![class: $p.actions_class(), actions]),
            ],
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_see {
    ($kids:expr) => {{
        fn __see(node: &Node, sight: &mut $crate::kit::sect::Sight) {
            match node {
                Node::Element { tag, attrs, children } => {
                    sight.open(tag, &|__name| attrs.iter().find(|__attr| __attr.name == __name).and_then(::otttter::Attr::rendered).map(|(_, __text)| __text));
                    children.iter().for_each(|__kid| __see(__kid, sight));
                    sight.close();
                }
                Node::Text(text) => sight.text(text),
                Node::Fragment(children) => children.iter().for_each(|__kid| __see(__kid, sight)),
                Node::Kept(inner) => __see(inner, sight),
                Node::Slot(_, inner) | Node::Part(_, inner) | Node::Region(_, _, inner) => __see(inner, sight),
            }
        }
        $kids.iter().map(|__kid: &Node| {
            let mut __sight = $crate::kit::sect::Sight::default();
            __see(__kid, &mut __sight);
            __sight.end()
        }).collect::<::std::vec::Vec<$crate::kit::sect::Sight>>()
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_mark {
    ($p:ident $wrong:expr) => {{
        fn __mark(node: &mut Node, wrong: &[::std::string::String], still: bool) {
            if let Node::Kept(inner) = node {
                *node = (**inner).clone();
            }
            match node {
                Node::Element { tag, attrs, children } => {
                    let __is = |__name: &str| attrs.iter().find(|__attr| __attr.name == __name).and_then(::otttter::Attr::rendered).map(|(_, __text)| __text);
                    let __bad = !wrong.is_empty() && __is("id").is_some_and(|__id| wrong.contains(&__id));
                    let __lock = if still { $crate::kit::sect::stiff(tag, __is("type").as_deref()) } else { ::core::option::Option::None };
                    if __bad {
                        let __told = $crate::kit::sect::tied(__is("aria-describedby"), __is("id"));
                        attrs.retain(|__attr| __attr.name != "aria-invalid");
                        attrs.push(::otttter::Attr::new("aria-invalid", "true"));
                        attrs.retain(|__attr| __attr.name != "aria-describedby");
                        attrs.push(::otttter::Attr::new("aria-describedby", __told));
                    }
                    if let ::core::option::Option::Some(__name) = __lock {
                        attrs.retain(|__attr| __attr.name != __name);
                        attrs.push(::otttter::Attr::new(__name, true));
                    }
                    children.iter_mut().for_each(|__kid| __mark(__kid, wrong, still));
                }
                Node::Fragment(children) => children.iter_mut().for_each(|__kid| __mark(__kid, wrong, still)),
                Node::Slot(_, inner) | Node::Part(_, inner) | Node::Region(_, _, inner) => __mark(inner, wrong, still),
                _ => {}
            }
        }
        let (__wrong, __still): (::std::vec::Vec<::std::string::String>, bool) = ($p.told($wrong), $p.look.has("readonly"));
        if __still || !__wrong.is_empty() {
            $p.kids.iter_mut().for_each(|__kid| __mark(__kid, &__wrong, __still));
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_hear {
    ($p:ident) => {{
        type __Heard = ::std::vec::Vec<$crate::kit::sect::Typed>;
        fn __hear(node: &mut Node, all: State<__Heard>, now: &__Heard) {
            if let Node::Kept(inner) = node {
                *node = (**inner).clone();
            }
            match node {
                Node::Element { tag, attrs, children } => {
                    let __is = |__name: &str| attrs.iter().find(|__attr| __attr.name == __name).and_then(::otttter::Attr::rendered).map(|(_, __text)| __text).unwrap_or_default();
                    let __deaf = !attrs.iter().any(|__attr| ::core::matches!(__attr.name, "input" | "change") && ::core::matches!(__attr.value, ::otttter::Value::Handler(_)));
                    let __blank = $crate::kit::sect::Typed::new(tag, &__is("type"), __is("id"), __is("name"), __is("value"));
                    if let ::core::option::Option::Some(__blank) = __blank.filter(|_| __deaf) {
                        if let ::core::option::Option::Some(__told) = __blank.told(now) {
                            attrs.retain(|__attr| __attr.name != __blank.holds());
                            attrs.push(if __blank.ticks() { ::otttter::Attr::new("checked", __told.on) } else { ::otttter::Attr::new("value", __told.value) });
                        }
                        attrs.push(::otttter::Attr { name: __blank.event(), value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                            all.set(__blank.heard(all.get(), __e.value, __e.checked));
                        })) });
                    }
                    children.iter_mut().for_each(|__kid| __hear(__kid, all, now));
                }
                Node::Fragment(children) => children.iter_mut().for_each(|__kid| __hear(__kid, all, now)),
                Node::Slot(_, inner) | Node::Part(_, inner) | Node::Region(_, _, inner) => __hear(inner, all, now),
                _ => {}
            }
        }
        let __all: State<__Heard> = state(::std::vec::Vec::new());
        if $p.hears() {
            let __now = __all.get();
            $p.kids.iter_mut().for_each(|__kid| __hear(__kid, __all, &__now));
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_calm {
    ($p:ident [$($a:tt)*] $b:tt $row:tt) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, own: &[::otttter::Attr]) -> Node {
            let __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, own),
            }).collect();
            let __made = Node::element(part.tag, __attrs, __kids);
            let __made = if part.main { $crate::__pk_merge!(__made, own.to_vec()) } else { __made };
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __uid = uid();
        $p.sights = ::core::option::Option::Some($crate::__sect_see!($p.kids));
        $crate::__sect_mark!($p ::std::vec::Vec::new());
        let (__kit, __slots) = $crate::kit::sect::Kit::new($p, &__uid);
        __node(__kit.still(__slots), &__attrs)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_hold {
    ($own:ident []) => { (move || $own.get(), move |__new: $crate::kit::sect::Now| $own.set(__new)) };
    ($own:ident [$b:expr]) => {{
        let __bound = $b;
        (
            move || {
                let mut __now = $own.get();
                $crate::kit::sect::Fit::lend(&__bound.get(), &mut __now);
                __now
            },
            move |__new: $crate::kit::sect::Now| {
                let __held = __bound.get();
                let __next = $crate::kit::sect::taken(&__new, &__held);
                $own.set(__new);
                if __next != __held {
                    __bound.set(__next);
                }
            },
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_rows {
    ($p:ident $read:ident $write:ident []) => {};
    ($p:ident $read:ident $write:ident [$f:expr]) => {
        #[derive(Clone, Copy)]
        struct Row {
            slot: ::otttter::Keep<$crate::kit::sect::Slot>,
        }
        impl Row {
            fn cell<T: $crate::kit::sect::Kept>(&self, name: &str) -> State<T> {
                let __was: T = $crate::kit::sect::Kept::read(&self.slot.with(|__slot| __slot.get(name)));
                let (__cell, __seen) = (state(__was.clone()), keep(__was.clone()));
                let __now = __cell.get();
                if __now != __seen.get() {
                    self.slot.update(|__slot| __slot.typed.push((name.to_string(), $crate::kit::sect::Kept::write(&__now))));
                    __seen.set(__now);
                } else if __now != __was {
                    __cell.set(__was.clone());
                    __seen.set(__was);
                }
                __cell
            }
            fn text(&self, name: &str) -> State<::std::string::String> {
                self.cell(name)
            }
            fn on(&self, name: &str) -> State<bool> {
                self.cell(name)
            }
            fn number(&self, name: &str) -> State<f64> {
                self.cell(name)
            }
            fn list(&self, name: &str) -> State<::std::vec::Vec<::std::string::String>> {
                self.cell(name)
            }
            fn at(&self) -> usize {
                self.slot.with(|__slot| __slot.at)
            }
            fn count(&self) -> usize {
                self.slot.with(|__slot| __slot.count)
            }
            fn name(&self, name: &str) -> ::std::string::String {
                self.slot.with(|__slot| ::std::format!("{}[{}][{}]", __slot.list, __slot.at, name))
            }
        }
        fn __shaped<R: Into<Node>>(shape: impl Fn(Row) -> R + 'static) -> impl Fn(Row) -> Node {
            move |__row| shape(__row).into()
        }
        let __shape = __shaped($f);
        let mut __now = $read();
        if $crate::kit::sect::settled(&mut __now.rows, $p.least()) {
            $write(__now.clone());
        }
        let __pool = keep($crate::kit::sect::Pool::new($p.most().max(__now.rows.len())));
        __pool.update(|__pool| __pool.seat(&__now.rows));
        let mut __typed = ::std::vec::Vec::new();
        let mut __made: ::std::vec::Vec<(usize, Node, $crate::kit::sect::Sight)> = ::std::vec::Vec::new();
        let __next = __pool.with($crate::kit::sect::Pool::next);
        for __seat in 0..__pool.with($crate::kit::sect::Pool::len) {
            let __who = __pool.with(|__pool| __pool.who(__seat));
            let __at = __now.rows.iter().position(|__entry| __entry.id() == __who);
            let __slot = keep($crate::kit::sect::Slot::default());
            __slot.set($crate::kit::sect::Slot {
                entry: __at.map(|__at| __now.rows[__at].clone()),
                typed: ::std::vec::Vec::new(),
                at: __at.unwrap_or(__now.rows.len()),
                count: __now.rows.len(),
                list: $p.name.clone().unwrap_or_else(|| "rows".into()),
            });
            let __node = __shape(Row { slot: __slot });
            let __sight = if __at.is_some() || __next == ::core::option::Option::Some(__seat) { $crate::__sect_see!(::std::slice::from_ref(&__node)).pop().unwrap_or_default() } else { ::core::default::Default::default() };
            if __next == ::core::option::Option::Some(__seat) {
                $p.landing = ::core::option::Option::Some(__sight.first().map(|__found| __found.id.clone()).unwrap_or_default());
            }
            if let ::core::option::Option::Some(__at) = __at {
                __typed.extend(__slot.with(|__slot| __slot.typed.clone()).into_iter().map(|(__name, __value)| (__who, __name, __value)));
                __made.push((__at, __node, __sight));
            }
        }
        if let ::core::option::Option::Some(__rows) = $crate::kit::sect::blend(&__now.rows, __typed) {
            __now.rows = __rows;
            $write(__now.clone());
        }
        if let ::core::option::Option::Some(__change) = $p.change.clone() {
            let (__told, __rows) = (keep(::core::option::Option::<::std::vec::Vec<$crate::kit::sect::Entry>>::None), __now.rows.clone());
            effect(__now.rows.clone(), move || {
                let __first = __told.get().is_none();
                __told.set(::core::option::Option::Some(__rows.clone()));
                if !__first {
                    __change(__rows);
                }
            });
        }
        __made.sort_by_key(|(__at, ..)| *__at);
        $p.sights = ::core::option::Option::Some(__made.iter().map(|(.., __sight)| __sight.clone()).collect());
        $p.kids = __made.into_iter().map(|(_, __node, _)| __node).collect();
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_live {
    ($p:ident [$($a:tt)*] $b:tt $row:tt) => {{
        let (__attrs, __caught) = $crate::__pk_split!([$($a)*], ["submit"]);
        let (__attrs, __caught) = if $p.flow() { (__attrs, __caught) } else {
            (__attrs.into_iter().chain(__caught.into_iter().map(|(__name, __hand)| ::otttter::Attr { name: __name, value: ::otttter::Value::Handler(__hand) })).collect(), ::std::vec::Vec::new())
        };
        if !__caught.is_empty() {
            $p.submit = ::core::option::Option::Some($crate::kit::sect::runner(move || $crate::__pk_fire!(__caught, "submit", "")));
        }
        let __own: State<$crate::kit::sect::Now> = state($p.start());
        let __wrong: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        let __ready: State<bool> = state(false);
        effect((), move || __ready.set(true));
        let (__read, __write) = $crate::__sect_hold!(__own $b);
        $crate::__sect_rows!($p __read __write $row);
        $crate::__sect_hear!($p);
        if $p.sights.is_none() {
            $p.sights = ::core::option::Option::Some($crate::__sect_see!($p.kids));
        }
        $p.live = ::core::option::Option::Some(__ready.get());
        $p.mark = ::core::option::Option::Some($crate::kit::sect::bell(move |__all| __wrong.set(__all)));
        $crate::__sect_mark!($p __wrong.get());
        $crate::__sect_watch!($p __ready);
        $crate::__tick_run!(@with $crate::kit::sect::Kit, $crate::kit::Formset<Node>, $p, __read, __write, __attrs)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sect_watch {
    ($p:ident $ready:ident) => {{
        type __Ear = (::std::string::String, &'static str, ::otttter::EventHandler);
        fn __ears(node: &Node, out: &mut ::std::vec::Vec<__Ear>) {
            match node {
                Node::Element { attrs, children, .. } => {
                    let __id = attrs.iter().find(|__attr| __attr.name == "id").and_then(::otttter::Attr::rendered).map(|(_, __id)| __id);
                    if let ::core::option::Option::Some(__id) = __id {
                        for __attr in attrs {
                            if let ::otttter::Value::Handler(__hand) = &__attr.value {
                                if ::core::matches!(__attr.name, "input" | "change") {
                                    out.push((__id.clone(), __attr.name, __hand.clone()));
                                }
                            }
                        }
                    }
                    children.iter().for_each(|__kid| __ears(__kid, out));
                }
                Node::Fragment(children) => children.iter().for_each(|__kid| __ears(__kid, out)),
                Node::Kept(inner) => __ears(inner, out),
                Node::Slot(_, inner) | Node::Part(_, inner) | Node::Region(_, _, inner) => __ears(inner, out),
                Node::Text(_) => {}
            }
        }
        let __now: ::std::vec::Vec<$crate::kit::sect::Found> = if $p.watched() { $p.sights.iter().flatten().flat_map(|__sight| __sight.found.iter().cloned()).collect() } else { ::std::vec::Vec::new() };
        let __base: State<::core::option::Option<::std::vec::Vec<$crate::kit::sect::Found>>> = state(::core::option::Option::None);
        let __latest = keep(__now.clone());
        __latest.set(__now.clone());
        let __hands = keep(::std::vec::Vec::<__Ear>::new());
        if $p.watched() {
            let mut __all = ::std::vec::Vec::new();
            $p.kids.iter().for_each(|__kid| __ears(__kid, &mut __all));
            __hands.set(__all);
        }
        let __put = move |__old: ::std::vec::Vec<$crate::kit::sect::Found>| {
            for __found in __old {
                let __hand = __hands.with(|__all| ["input", "change"].iter().find_map(|__kind| __all.iter().find(|(__id, __name, _)| *__id == __found.id && __name == __kind).cloned()));
                if let ::core::option::Option::Some((_, __kind, __hand)) = __hand {
                    __hand.call(::otttter::Event { kind: ::std::string::String::from(__kind), value: __found.value, checked: __found.on, ..::core::default::Default::default() });
                }
            }
        };
        let __draft = $p.draft.clone();
        {
            let (__name, __on) = (__draft.clone(), $p.watched());
            effect((), move || if __on {
                __base.set(::core::option::Option::Some(__latest.get()));
                if let ::core::option::Option::Some(__text) = __name.and_then(|__name| storage::local::get(&__name)) {
                    __put($crate::kit::sect::unpacked(&__text, &__latest.get()));
                }
            });
        }
        let __changed = __base.get().map(|__base| $crate::kit::sect::changed(&__base, &__now)).unwrap_or_default();
        {
            let (__name, __ready, __some) = (__draft.clone(), $ready.get(), !__changed.is_empty());
            let __packed = $crate::kit::sect::packed(&__now);
            effect((__packed.clone(), __ready), move || if let ::core::option::Option::Some(__name) = __name.filter(|_| __ready) {
                if __some { storage::local::set(&__name, &__packed) } else { storage::local::remove(&__name) }
            });
        }
        {
            let __turn = keep(0u32);
            let (__wait, __save) = ($p.autosave.map(|__wait| __wait.get().max(0.0) as u32), $p.save.clone());
            let __some = !__changed.is_empty();
            effect(__now.clone(), move || if let (::core::option::Option::Some(__wait), true) = (__wait, __some) {
                __turn.update(|__turn| *__turn = __turn.wrapping_add(1));
                let __mine = __turn.get();
                timer::after(__wait, move || if __turn.get() == __mine {
                    __base.set(::core::option::Option::Some(__latest.get()));
                    if let ::core::option::Option::Some(__save) = &__save {
                        __save();
                    }
                });
            });
        }
        if $p.watched() {
            $p.changes = ::core::option::Option::Some($crate::Num(__changed.len() as f64));
            $p.revert = ::core::option::Option::Some($crate::kit::sect::runner(move || __put(__changed.clone())));
            $p.rebase = ::core::option::Option::Some($crate::kit::sect::runner(move || {
                __base.set(::core::option::Option::Some(__latest.get()));
                if let ::core::option::Option::Some(__name) = &__draft {
                    storage::local::remove(__name);
                }
            }));
        }
    }};
}

pub fn why_id(field: &str) -> String {
    format!("{field}-why")
}

pub fn tied(before: Option<String>, field: Option<String>) -> String {
    before.into_iter().filter(|ids| !ids.is_empty()).chain(field.map(|field| why_id(&field))).collect::<Vec<_>>().join(" ")
}

pub fn stiff(tag: &str, kind: Option<&str>) -> Option<&'static str> {
    match (tag, kind) {
        ("input", Some("hidden")) => None,
        ("input", Some("checkbox" | "radio" | "range" | "color" | "file")) | ("select" | "button", _) => Some("disabled"),
        ("input" | "textarea", _) => Some("readonly"),
        _ => None,
    }
}

impl<N> Formset<N> {
    pub fn told(&self, mut wrong: Vec<String>) -> Vec<String> {
        for (field, _) in self.errors.iter().flat_map(|errors| &errors.0) {
            wrong.extend(self.aim(field));
        }
        wrong
    }

    fn aim(&self, field: &str) -> Option<String> {
        let all = || self.sights.iter().flatten().flat_map(|sight| &sight.found);
        let found = all().find(|found| found.id == field).or_else(|| all().find(|found| found.name == field)).or_else(|| all().find(|found| found.label == field));
        found.map(|found| found.id.clone()).filter(|id| !id.is_empty())
    }
}
