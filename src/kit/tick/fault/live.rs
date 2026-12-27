use super::super::{Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};
use super::item::{csv_of, text_of};
use super::{draw, keys, Errors, Packed, Seen, ToFix};

const STEP: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Jump(String),
    Seek(u32, bool),
    Open(u32),
    Here(String),
    Walk(bool),
    Quit,
    Cure(String, usize),
    CureAll,
    Keep(String),
    Side(String, bool),
    Copy,
    Request,
    Quiet(u32),
    Save,
    Find,
    More,
    Close,
    Retry,
    Send,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub to: Option<String>,
    pub now: Option<String>,
    pub beat: u32,
    pub bare: bool,
    pub landed: bool,
    pub copied: Option<&'static str>,
    pub copies: u32,
    pub find: String,
    pub more: usize,
    pub shut: Option<u32>,
    pub quit: Option<u32>,
    pub keeps: u32,
}

pub struct Kit {
    p: Errors<()>,
    id: String,
    packed: Packed,
}

impl Kit {
    pub fn new<N>(p: Errors<N>, _: &str) -> (Kit, Slots<N>) {
        let id = p.look.id.clone().unwrap_or_default();
        let (p, extra) = p.split();
        let (packed, slots) = Packed::pack(extra);
        (Kit { p, id, packed }, slots)
    }

    fn rows(&self) -> &[Seen] {
        self.p.past.as_ref().map_or(&[], |past| &past.rows[..])
    }

    fn came(&self) -> u32 {
        self.p.past.as_ref().map_or(0, |past| past.came)
    }

    fn open(&self, kept: &[String]) -> Vec<ToFix> {
        self.rows().iter().filter(|seen| !seen.fixed && !kept.contains(&seen.key)).map(|seen| seen.one.clone()).collect()
    }

    fn field(&self, key: &str) -> Option<String> {
        self.rows().iter().find(|seen| seen.key == key).and_then(|seen| seen.one.field.clone())
    }

    fn next(&self, mood: &Mood, kept: &[String], onward: bool) -> Option<String> {
        let rows = self.rows();
        let (long, at) = (rows.len(), mood.now.as_ref().and_then(|now| rows.iter().position(|seen| seen.key == *now)));
        let start = at.unwrap_or(if onward { long.wrapping_sub(1) } else { 0 });
        (1..=long).map(|step| if onward { (start + step) % long } else { (start + long - step) % long }).map(|at| &rows[at]).find(|seen| !seen.fixed && seen.one.field.is_some() && !kept.contains(&seen.key)).map(|seen| seen.key.clone())
    }

    fn onward(&self, kept: &[String], skip: impl Fn(&str, &Seen) -> bool, from: &str) -> String {
        let rows = self.rows();
        let start = rows.iter().position(|seen| seen.key == from).unwrap_or(0);
        let next = (0..rows.len()).map(|step| (start + step) % rows.len()).find(|at| !skip(&rows[*at].key, &rows[*at]) && !kept.contains(&rows[*at].key));
        next.map_or_else(|| self.id.clone(), |at| format!("{}-line-{at}", self.id))
    }

    fn jump(&self, mood: &mut Mood, key: &str, sure: bool, deeds: &mut Deeds<Vec<String>>) {
        let Some(seen) = self.rows().iter().find(|seen| seen.key == key) else { return };
        let Some(field) = &seen.one.field else { return };
        mood.landed = sure && mood.now.as_deref() == Some(key);
        mood.beat = mood.beat.wrapping_add(1);
        mood.to = Some(key.into());
        mood.now = Some(key.into());
        mood.bare = true;
        let mut moved = false;
        if let (Some(spot), Some(place)) = (&self.p.at, seen.one.step.as_ref().or(seen.one.section.as_ref())) {
            if spot.now != *place {
                let (go, place) = (spot.go.clone(), place.clone());
                deeds.call(move || go(place));
                moved = true;
            }
        }
        if let Some(tell) = self.p.onjump.clone() {
            let field = field.clone();
            deeds.call(move || tell(field));
        }
        deeds.hold = Some(field.clone());
        deeds.later.push((if moved { 60 } else { 130 }, Act::Fault(Deed::Seek(mood.beat, moved))));
        deeds.later.push((240, Act::Fault(Deed::Open(mood.beat))));
    }

    fn copy(mood: &mut Mood, what: &'static str, text: String, deeds: &mut Deeds<Vec<String>>) {
        mood.copies = mood.copies.wrapping_add(1);
        mood.copied = Some(what);
        deeds.ask = Some(Ask::Copy(text));
        deeds.tone = Some(880.0);
        deeds.later.push((1800, Act::Fault(Deed::Quiet(mood.copies))));
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, kept: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        let Act::Fault(deed) = act else { return deeds };
        let mood = &mut mind.fault;
        match deed {
            Deed::Jump(key) => self.jump(mood, key, false, &mut deeds),
            Deed::Walk(onward) => {
                if let Some(key) = self.next(mood, kept, *onward) {
                    mood.quit = None;
                    self.jump(mood, &key, true, &mut deeds);
                }
            }
            Deed::Seek(beat, moved) if *beat == mood.beat => {
                mood.bare = false;
                if let Some(field) = mood.to.as_ref().filter(|_| !mood.landed).and_then(|key| self.field(key)) {
                    deeds.focus = Some(format!("{field}-0"));
                    deeds.hold = moved.then_some(field);
                }
            }
            Deed::Open(beat) if *beat == mood.beat && !mood.landed => {
                if let (Some(field), Some(opener)) = (mood.to.as_ref().and_then(|key| self.field(key)), self.p.opener.clone()) {
                    let place = field.clone();
                    deeds.call(move || opener(place));
                    deeds.focus = Some(field);
                }
            }
            Deed::Here(key) => {
                mood.landed |= mood.to.as_ref() == Some(key);
                mood.now = Some(key.clone());
            }
            Deed::Quit => mood.quit = Some(self.came()),
            Deed::Cure(key, at) => {
                if let Some(seen) = self.rows().iter().find(|seen| seen.key == *key && !seen.fixed) {
                    if let Some(cure) = seen.one.cures.get(*at) {
                        let (run, label, tell) = (cure.run.clone(), cure.label.clone(), self.p.onfix.clone());
                        deeds.call(move || {
                            run();
                            tell.iter().for_each(|tell| tell(label.clone()));
                        });
                        deeds.focus = Some(self.onward(kept, |other, one| other == key || one.fixed, key));
                    }
                }
            }
            Deed::CureAll => {
                for run in self.rows().iter().filter(|seen| !seen.fixed).filter_map(|seen| seen.one.cures.first()).map(|cure| cure.run.clone()) {
                    deeds.call(move || run());
                }
                deeds.focus = Some(self.onward(kept, |_, one| one.fixed || !one.one.cures.is_empty(), ""));
            }
            Deed::Keep(key) => {
                mood.keeps = mood.keeps.wrapping_add(1);
                let mut next = kept.clone();
                let on = !next.contains(key);
                if on {
                    next.push(key.clone());
                } else {
                    next.retain(|known| known != key);
                }
                deeds.value = Some(next);
                deeds.tone = Some(if on { 660.0 } else { 440.0 });
                if let Some(tell) = self.p.onskip.clone() {
                    let key = key.clone();
                    deeds.call(move || tell(key, on));
                }
            }
            Deed::Side(key, mine) => {
                if let Some(tell) = self.p.onkeep.clone() {
                    let (key, side) = (key.clone(), if *mine { "mine" } else { "theirs" });
                    deeds.focus = Some(self.onward(kept, |other, one| other == key || one.fixed, &key));
                    deeds.call(move || tell(key, side.into()));
                }
            }
            Deed::Copy => Self::copy(mood, "all", text_of(&self.open(kept)), &mut deeds),
            Deed::Request => Self::copy(mood, "request", self.p.request.clone().unwrap_or_default(), &mut deeds),
            Deed::Quiet(turn) if *turn == mood.copies => mood.copied = None,
            Deed::Save => {
                if let (Some(save), Some(name)) = (self.p.saver.clone(), self.p.save.clone()) {
                    let all = self.open(kept);
                    let text = if name.ends_with(".txt") { text_of(&all) } else { csv_of(&all) };
                    deeds.call(move || save(&name, &text));
                }
            }
            Deed::Find => {
                mood.find = press.value.clone();
                mood.more = 0;
            }
            Deed::More => mood.more += STEP,
            Deed::Close => mood.shut = Some(self.came()),
            Deed::Retry if self.p.left.is_some_and(|left| left > 0) => {}
            Deed::Retry => deeds.calls.extend(self.p.onretry.clone().map(|run| Box::new(move || run()) as Box<dyn FnOnce()>)),
            Deed::Send => deeds.calls.extend(self.p.onsend.clone().map(|run| Box::new(move || run()) as Box<dyn FnOnce()>)),
            Deed::Seek(..) | Deed::Open(_) | Deed::Quiet(_) => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, kept: &Vec<String>, slots: Slots<N>) -> Part<N> {
        draw::rich(&self.p, &self.id, &mind.fault, kept, self.packed.open(slots))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        if self.p.has("walk") {
            keys(self.p.keys.as_deref()).into_iter().map(|(key, onward)| (key, Act::Fault(Deed::Walk(onward)))).collect()
        } else {
            Vec::new()
        }
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone()
    }

    fn save(&self, _: &Mind, kept: &Vec<String>) -> String {
        kept.join("\n")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<String> {
        text.lines().filter(|line| !line.is_empty()).map(Into::into).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }
}
