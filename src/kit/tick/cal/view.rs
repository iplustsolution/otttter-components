use std::cmp::Reverse;
use std::rc::Rc;

use super::plan::{clock, lanes, pack, spots, Lane, Spot, DAY};
use super::{button, icon, part, plural, whole, CalEvent, Card, Date, Deed, Deeds, Form, Grab, Hold, Kit, Mind, Mood, Part, Press, Swap, Time, When, Word, REGRET, VIEWS};
use crate::kit::many_css::hue;
use crate::kit::tick::cal::{closer, sentence, tool};
use crate::kit::tick::month::{day_id, sheet, Cell, Sheet};
use crate::kit::tick::{sign, undo_button_for, Act};
use crate::kit::when::read;
use crate::kit::{initials, tick::Kid};
use crate::{icons, Color, Visual};

const DRAFT: &str = "+";
const BELOW: &str = "below-";
const FAR: f64 = 4.0;
const LEAST: i64 = 22;
const SPILL: f64 = 1.6;
const ARM: u32 = 350;
const COLORS: [Color; 6] = [Color::Orange, Color::Emerald, Color::Sky, Color::Violet, Color::Pink, Color::Amber];
const FIELDS: [(&str, &str); 5] = [("Title", "Add a title"), ("Day", "Today"), ("Last day", "Same day"), ("Starts", "All day"), ("Ends", "1 hour later")];
const YEARS: i32 = 2;

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn color_name(event: &CalEvent) -> String {
    event.hue().unwrap_or("ink").to_string()
}

impl Kit {
    pub fn views(&self) -> Vec<&'static str> {
        let known = |name: &String| VIEWS.into_iter().find(|view| view == name);
        self.p.views.as_ref().map_or_else(|| VIEWS.to_vec(), |views| views.iter().filter_map(known).collect())
    }

    pub fn view(&self, mood: &Mood) -> &'static str {
        let named = self.p.view.as_ref().and_then(|name| VIEWS.into_iter().find(|view| view == name));
        mood.view.or(named).or_else(|| self.views().first().copied()).unwrap_or("month")
    }

    fn step(&self) -> i64 {
        whole(self.p.step).unwrap_or(15).clamp(5, 120) as i64
    }

    fn tall(&self) -> i64 {
        whole(self.p.tall).unwrap_or(48).clamp(24, 200) as i64
    }

    fn rows(&self) -> usize {
        whole(self.p.rows).unwrap_or(3).clamp(1, 12)
    }

    fn free(&self) -> bool {
        !self.frozen() && !self.busy()
    }

    fn moves(&self) -> bool {
        self.free() && (self.has("movable") || self.p.moved.is_some() || self.p.saved.is_some())
    }

    fn creates(&self) -> bool {
        self.free() && (self.has("create") || self.p.added.is_some() || self.p.saved.is_some())
    }

    fn removes(&self) -> bool {
        self.free() && (self.has("remove") || self.p.removed.is_some() || self.p.saved.is_some())
    }

    pub fn list<'a>(&'a self, mood: &'a Mood) -> &'a [CalEvent] {
        match &mood.own {
            Some((base, now)) if *base == self.events => now,
            _ => &self.events,
        }
    }

    fn tint(&self, event: &CalEvent) -> &'static str {
        let group = || self.p.groups.as_ref()?.iter().find(|(name, _)| same(name, &event.group)).and_then(|(_, color)| Color::parse(color)).map(hue);
        event.hue().or_else(group).unwrap_or_else(|| self.p.look.color.map_or("ink", hue))
    }

    fn group_of(&self, event: &CalEvent) -> String {
        if event.group.is_empty() { color_name(event) } else { event.group.clone() }
    }

    fn sees(&self, mood: &Mood, event: &CalEvent) -> bool {
        event.id == DRAFT || !mood.hide.iter().any(|name| *name == self.group_of(event))
    }

    fn moved(&self, mood: &Mood) -> Option<(String, When)> {
        let Some(Grab { what: Hold::Event(id, stretch), from, now, lifted: true, .. }) = &mood.grab else {
            return None;
        };
        let event = self.list(mood).iter().find(|event| event.id == *id)?;
        let step = self.step();
        let days = now.0.days() - from.0.days();
        let minutes = ((now.1 - from.1) as f64 / step as f64).round() as i64 * step;
        let when = event.when(self.today)?;
        Some((id.clone(), if *stretch { when.stretch(days, minutes, step) } else { when.shift(days, minutes) }))
    }

    fn swept(&self, mood: &Mood) -> Option<When> {
        let Some(Grab { what: Hold::Slot, from, now, lifted: true, .. }) = &mood.grab else {
            return None;
        };
        let step = self.step();
        let (low, high) = (from.1.min(now.1).div_euclid(step) * step, from.1.max(now.1).div_euclid(step) * step + step);
        Some(When::timed(from.0, low, high.min(DAY)))
    }

    fn live(&self, mood: &Mood) -> Vec<CalEvent> {
        let mut all = self.list(mood).to_vec();
        if let Some((id, when)) = self.moved(mood) {
            all.iter_mut().filter(|event| event.id == id).for_each(|event| event.when = when.write());
        }
        let draft = match &mood.card {
            Some(Card::Form(form)) if form.fresh => self.formed(form).ok().map(|event| CalEvent { id: DRAFT.into(), ..event }),
            _ => self.swept(mood).map(|when| CalEvent { id: DRAFT.into(), title: self.term("New"), when: when.write(), ..CalEvent::default() }),
        };
        all.extend(draft);
        all
    }

    fn shown(&self, mood: &Mood, all: &[CalEvent], from: Date, to: Date) -> Vec<Spot> {
        spots(all, self.today, from, to).into_iter().filter(|spot| self.sees(mood, &all[spot.at])).collect()
    }

    pub fn period(&self, mood: &Mood, picked: &[Date]) -> (Date, Date) {
        let at = self.anchor(mood, picked);
        let first = Date::month_start(at.month_index());
        match self.view(mood) {
            "week" => {
                let from = self.week_of(at);
                (from, from.add_days(6))
            }
            "day" => (at, at),
            "agenda" => (first, first.month_end()),
            "year" => (Date::new(at.year, 1, 1), Date::new(at.year, 12, 31)),
            _ => {
                let from = self.week_of(first);
                let last = if self.has("fixed") { from.add_days(41) } else { self.week_of(first.month_end()).add_days(6) };
                (from, last)
            }
        }
    }

    fn days(&self, mood: &Mood, picked: &[Date]) -> Vec<Date> {
        let (from, to) = self.period(mood, picked);
        (0..=to.days() - from.days()).map(|step| from.add_days(step)).filter(|date| from == to || !self.has("workdays") || date.weekday() < 5).collect()
    }

    pub fn turn(&self, mind: &mut Mind, picked: &[Date], by: i32) {
        let mood = &mut mind.cal;
        let at = self.anchor(mood, picked);
        let to = match self.view(mood) {
            "week" => at.add_days(i64::from(by) * 7),
            "day" => at.add_days(i64::from(by)),
            "year" => at.add_months(by * 12),
            _ => at.add_months(by),
        };
        self.show(mood, picked, self.rules.clamp(to));
        mood.way = if by > 0 { "next" } else { "prev" };
    }

    fn change_view(&self, mood: &mut Mood, view: &'static str) {
        let place = |name: &str| VIEWS.iter().position(|known| *known == name);
        let was = self.view(mood);
        if was != view {
            mood.way = if place(view) > place(was) { "in" } else { "out" };
            mood.view = Some(view);
        }
        mood.level = 0;
    }

    fn put(&self, mind: &mut Mind, swap: Swap, undoing: bool, deeds: &mut Deeds<String>) {
        let mut all = self.list(&mind.cal).to_vec();
        let (before, after) = &swap;
        let place = before.as_ref().and_then(|before| all.iter().position(|event| event.id == before.id));
        match (place, after) {
            (Some(at), Some(after)) => all[at] = after.clone(),
            (Some(at), None) => {
                all.remove(at);
            }
            (None, Some(after)) => all.push(after.clone()),
            (None, None) => return,
        }
        let (tell, event) = match (before, after) {
            (None, Some(after)) => (&self.p.added, after),
            (Some(before), None) => (&self.p.removed, before),
            (_, Some(after)) => (&self.p.moved, after),
            _ => return,
        };
        let owned = tell.is_some() || self.p.saved.is_some();
        if let Some(tell) = tell {
            let (tell, event) = (Rc::clone(tell), event.clone());
            deeds.call(move || tell(event));
        }
        if let Some(saved) = &self.p.saved {
            let (saved, all) = (Rc::clone(saved), all.clone());
            deeds.call(move || saved(all));
        }
        if !owned {
            mind.cal.own = Some((self.events.clone(), all));
        }
        mind.live = true;
        mind.said = match (&swap, undoing) {
            (_, true) => "Undone".into(),
            ((None, _), _) => format!("Added {}", event.title),
            ((_, None), _) => format!("Deleted {}", event.title),
            ((Some(before), Some(after)), _) if before.when == after.when => format!("Saved {}", event.title),
            _ => format!("Moved {} to {}", event.title, event.when(self.today).map(|when| self.span(when)).unwrap_or_default()),
        };
        deeds.tone = Some(if after.is_some() { 660.0 } else { 440.0 });
        mind.cal.regret = (!undoing).then(|| (mind.said.clone(), swap));
        mind.cal.mark = mind.cal.next();
        deeds.later.push((REGRET, Act::Cal(Deed::Regret(mind.cal.mark))));
    }

    fn retime(&self, mind: &mut Mind, id: &str, when: When, deeds: &mut Deeds<String>) -> bool {
        let Some(event) = self.list(&mind.cal).iter().find(|event| event.id == id).cloned() else {
            return false;
        };
        let text = when.write();
        if event.when(self.today) == Some(when) || event.locked {
            return false;
        }
        if let Some(why) = self.closed(when.first()).or_else(|| self.closed(when.last())) {
            self.refuse(mind, Some(when.first()), why, deeds);
            return false;
        }
        mind.cal.note = None;
        let next = CalEvent { when: text, ..event.clone() };
        self.put(mind, (Some(event), Some(next)), false, deeds);
        true
    }

    pub fn drag(&self, mind: &mut Mind, date: Date, minute: Option<i64>, press: &Press) {
        let Some(grab) = &mut mind.cal.grab else {
            return;
        };
        if press.buttons & 1 == 0 {
            mind.cal.grab = None;
            return;
        }
        grab.lifted = grab.lifted || (press.page.0 - grab.page.0).hypot(press.page.1 - grab.page.1) > FAR;
        let here = (date, minute.unwrap_or(grab.now.1));
        if grab.lifted && (grab.now.0, grab.now.1.div_euclid(5)) != (here.0, here.1.div_euclid(5)) {
            grab.now = here;
        }
    }

    pub fn drop_event(&self, mind: &mut Mind, deeds: &mut Deeds<String>) {
        let (moved, swept) = (self.moved(&mind.cal), self.swept(&mind.cal));
        let Some(grab) = mind.cal.grab.take() else {
            return;
        };
        mind.cal.slip = grab.lifted;
        if let Some((id, when)) = moved {
            self.retime(mind, &id, when, deeds);
        }
        if let Some(when) = swept {
            self.open_form(mind, self.fresh(when), true, deeds);
        }
    }

    fn fresh(&self, when: When) -> CalEvent {
        let group = self.p.groups.as_ref().and_then(|groups| groups.iter().next()).map(|(name, _)| name.clone()).unwrap_or_default();
        CalEvent { when: when.write(), group, ..CalEvent::default() }
    }

    fn open_form(&self, mind: &mut Mind, event: CalEvent, fresh: bool, deeds: &mut Deeds<String>) {
        let Some(when) = event.when(self.today) else {
            return;
        };
        let (first, last) = (when.first(), when.last());
        let time = |minute: i64| if when.timed { clock(minute).write(self.tongue.half, false) } else { String::new() };
        let short = self.tongue.nice.replace("ddd", "");
        let day = |date: Date| self.tongue.write(date, short.trim_matches(|letter: char| " ,،()".contains(letter)));
        let texts = [event.title.clone(), day(first), if first == last { String::new() } else { day(last) }, time(when.from), time(when.to)];
        self.open(mind, Card::Form(Box::new(Form { event, fresh, texts, wrong: None })), deeds);
    }

    fn open(&self, mind: &mut Mind, card: Card, deeds: &mut Deeds<String>) {
        mind.live = true;
        mind.cal.card = Some(card);
        mind.cal.raw = true;
        deeds.later.push((ARM, Act::Cal(Deed::Arm)));
        self.hold_focus(&mind.cal, deeds);
    }

    fn hold_focus(&self, mood: &Mood, deeds: &mut Deeds<String>) {
        deeds.focus = Some(format!("{}-{}", self.id, if matches!(mood.card, Some(Card::Form(_))) { "f0" } else { "x" }));
    }

    pub fn formed(&self, form: &Form) -> Result<CalEvent, String> {
        let [title, day, last, start, end] = &form.texts;
        let date = |text: &str| read(text, self.today, self.tongue).ok_or_else(|| "Type a day, like 4 dec or next fri".to_string());
        let time = |text: &str| Time::read(text).map(|time| i64::from(time.hour * 60 + time.minute)).ok_or_else(|| "Type a time, like 9:30 or 3pm".to_string());
        let first = if day.trim().is_empty() { self.today.ok_or("Type a day")? } else { date(day)? };
        let last = if last.trim().is_empty() { first } else { date(last)? };
        if last < first {
            return Err("The last day is before the first".into());
        }
        let when = if start.trim().is_empty() {
            When::days(first, last)
        } else {
            let from = time(start)?;
            let to = if end.trim().is_empty() { from + 60 } else { time(end)? } + (last.days() - first.days()) * DAY;
            When::timed(first, from, if to <= from { to + DAY } else { to })
        };
        if let Some(why) = self.closed(first) {
            return Err(why);
        }
        let name = if title.trim().is_empty() { self.term("New") } else { title.trim().to_string() };
        Ok(CalEvent { title: name, when: when.write(), ..form.event.clone() })
    }

    fn close(&self, mind: &mut Mind, deeds: &mut Deeds<String>) {
        mind.cal.card = None;
        deeds.focus = mind.cal.back.take();
    }

    fn event_id(&self, id: &str, from: i64) -> String {
        format!("{}-e{}-{from}", self.id, crate::kit::short_hash(id))
    }

    fn place(&self, id: &str, when: When, day: Date) -> String {
        let id = self.event_id(id, when.from);
        if day == when.first() { id } else { format!("{id}-{day}") }
    }

    fn found(&self, mood: &Mood) -> Option<CalEvent> {
        match &mood.card {
            Some(Card::See(id, _)) => self.list(mood).iter().find(|event| event.id == *id).cloned(),
            _ => None,
        }
    }

    fn event_key(&self, mind: &mut Mind, picked: &[Date], id: &str, from: i64, press: &Press, deeds: &mut Deeds<String>) {
        let Some(event) = self.list(&mind.cal).iter().find(|event| event.id == id).cloned() else {
            return;
        };
        match press.key.as_str() {
            "z" if press.command => return self.undo(mind, deeds),
            "Delete" | "Backspace" if self.removes() && !event.locked => {
                self.put(mind, (Some(event), None), false, deeds);
                deeds.focus = Some(day_id(&self.id, self.anchor(&mind.cal, picked)));
                return;
            }
            _ => {}
        }
        if !press.alt || !self.moves() {
            return;
        }
        let grid = matches!(self.view(&mind.cal), "week" | "day");
        let across = if self.tongue.rtl() { -1 } else { 1 };
        let Some(when) = event.when(self.today) else {
            return;
        };
        let (days, minutes) = match (press.key.as_str(), grid && when.timed) {
            ("ArrowLeft", _) => (-across, 0),
            ("ArrowRight", _) => (across, 0),
            ("ArrowUp", true) => (0, -self.step()),
            ("ArrowDown", true) => (0, self.step()),
            ("ArrowUp", false) => (-7, 0),
            ("ArrowDown", false) => (7, 0),
            _ => return,
        };
        let next = if press.shift { when.stretch(days, minutes, self.step()) } else { when.shift(days, minutes) };
        if self.retime(mind, id, next, deeds) {
            let moved = if press.shift { from } else { from + next.from - when.from };
            let day = Date::from_days(moved.div_euclid(DAY));
            let (low, high) = self.period(&mind.cal, picked);
            if day < low || day > high {
                self.show(&mut mind.cal, picked, day);
            }
            deeds.focus = Some(self.event_id(id, moved));
        }
    }

    fn undo(&self, mind: &mut Mind, deeds: &mut Deeds<String>) {
        if let Some((_, (before, after))) = mind.cal.regret.take() {
            self.put(mind, (after, before), true, deeds);
        }
    }

    pub fn plan_act(&self, mind: &mut Mind, picked: &[Date], deed: &Deed, press: &Press, deeds: &mut Deeds<String>) {
        match deed {
            Deed::View(view) => {
                mind.live = true;
                self.change_view(&mut mind.cal, view);
            }
            Deed::More(date) => {
                mind.cal.back = Some(format!("{}-n{date}", self.id));
                self.open(mind, Card::Day(*date), deeds);
            }
            Deed::Arm => mind.cal.raw = false,
            Deed::Veil if mind.cal.raw => self.hold_focus(&mind.cal, deeds),
            Deed::Zoom(date, view) => {
                mind.live = true;
                self.show(&mut mind.cal, picked, self.rules.clamp(*date));
                self.change_view(&mut mind.cal, view);
                mind.cal.card = None;
            }
            Deed::See(id, from, place) => {
                if std::mem::take(&mut mind.cal.slip) {
                    return;
                }
                if let Some(event) = self.list(&mind.cal).iter().find(|event| event.id == *id) {
                    if let Some(opened) = &self.p.opened {
                        let (opened, event) = (Rc::clone(opened), event.clone());
                        deeds.call(move || opened(event));
                    }
                    if !self.has("nocard") {
                        if mind.cal.card.is_none() {
                            mind.cal.back = Some(place.clone());
                        }
                        self.open(mind, Card::See(id.clone(), *from), deeds);
                    }
                }
            }
            Deed::New(date, timed) => {
                if std::mem::take(&mut mind.cal.slip) {
                    return;
                }
                if let Some(why) = self.closed(*date) {
                    return self.refuse(mind, Some(*date), why, deeds);
                }
                mind.cal.note = None;
                let when = if *timed {
                    let at = self.minute_at(&mind.cal, picked, press) / 30 * 30;
                    When::timed(*date, at, at + 60)
                } else {
                    When::days(*date, *date)
                };
                mind.cal.back = Some(day_id(&self.id, *date));
                self.open_form(mind, self.fresh(when), true, deeds);
            }
            Deed::Edit => {
                if let Some(event) = self.found(&mind.cal) {
                    self.open_form(mind, event, false, deeds);
                }
            }
            Deed::Remove => {
                if let Some(event) = self.found(&mind.cal) {
                    mind.cal.card = None;
                    self.put(mind, (Some(event), None), false, deeds);
                    deeds.focus = Some(day_id(&self.id, self.anchor(&mind.cal, picked)));
                }
            }
            Deed::Nudge(days) => {
                if let (Some(event), Some(Card::See(_, from))) = (self.found(&mind.cal), mind.cal.card.clone()) {
                    let Some(when) = event.when(self.today) else {
                        return;
                    };
                    if self.retime(mind, &event.id, when.shift(*days, 0), deeds) {
                        let to = from + days * DAY;
                        self.show(&mut mind.cal, picked, Date::from_days(to.div_euclid(DAY)));
                        let below = mind.cal.back.as_ref().is_some_and(|place| place.starts_with(BELOW));
                        mind.cal.back = Some(format!("{}{}", if below { BELOW } else { "" }, self.event_id(&event.id, to)));
                        mind.cal.card = Some(Card::See(event.id, to));
                    }
                }
            }
            Deed::Close | Deed::Veil => self.close(mind, deeds),
            Deed::CardKey => {
                if press.key == "Escape" {
                    self.close(mind, deeds);
                }
            }
            Deed::Field(at) => {
                if let Some(Card::Form(form)) = &mut mind.cal.card {
                    form.texts[*at].clone_from(&press.value);
                    form.wrong = None;
                }
            }
            Deed::FieldKey => match press.key.as_str() {
                "Enter" => self.save_form(mind, picked, deeds),
                "Escape" => self.close(mind, deeds),
                _ => {}
            },
            Deed::Group(name) => {
                if let Some(Card::Form(form)) = &mut mind.cal.card {
                    form.event.group.clone_from(name);
                    form.event.color = None;
                }
            }
            Deed::Hue(color) => {
                if let Some(Card::Form(form)) = &mut mind.cal.card {
                    form.event.color = Some(*color);
                }
            }
            Deed::Save => self.save_form(mind, picked, deeds),
            Deed::EventKey(id, from) => self.event_key(mind, picked, id, *from, press, deeds),
            Deed::Grab(id, (date, low), stretch) => {
                let locked = self.list(&mind.cal).iter().any(|event| event.id == *id && event.locked);
                if press.button == 0 && self.moves() && !locked {
                    mind.cal.slip = false;
                    mind.live = true;
                    let inside = if *stretch { 0 } else { (press.offset.1 * 60.0 / self.tall() as f64) as i64 };
                    let here = (*date, low + inside);
                    mind.cal.grab = Some(Grab { what: Hold::Event(id.clone(), *stretch), page: press.page, lifted: false, from: here, now: here });
                }
            }
            Deed::Sweep(date) => {
                if press.button == 0 && self.creates() {
                    mind.cal.slip = false;
                    let here = (*date, self.minute_at(&mind.cal, picked, press));
                    mind.cal.grab = Some(Grab { what: Hold::Slot, page: press.page, lifted: false, from: here, now: here });
                }
            }
            Deed::Slide(date) => {
                let minute = self.minute_at(&mind.cal, picked, press);
                self.drag(mind, *date, Some(minute), press);
            }
            Deed::Shift => {
                if let Some((date, _)) = mind.cal.grab.as_ref().filter(|grab| !grab.lifted).map(|grab| grab.now) {
                    self.drag(mind, date, None, press);
                }
            }
            Deed::Undo => self.undo(mind, deeds),
            Deed::Find => {
                mind.live = true;
                mind.cal.typed.clone_from(&press.value);
                deeds.focus = press.value.is_empty().then(|| format!("{}-q", self.id));
            }
            Deed::Filter(name) => {
                mind.live = true;
                match mind.cal.hide.iter().position(|have| have == name) {
                    Some(at) => {
                        mind.cal.hide.remove(at);
                    }
                    None => mind.cal.hide.push(name.clone()),
                }
            }
            _ => {}
        }
    }

    fn save_form(&self, mind: &mut Mind, picked: &[Date], deeds: &mut Deeds<String>) {
        let Some(Card::Form(form)) = mind.cal.card.clone() else {
            return;
        };
        match self.formed(&form) {
            Err(why) => {
                mind.said.clone_from(&why);
                mind.cal.shakes += 1;
                deeds.tone = Some(220.0);
                mind.cal.card = Some(Card::Form(Box::new(Form { wrong: Some(why), ..*form })));
            }
            Ok(mut event) => {
                let before = (!form.fresh).then(|| form.event.clone());
                if form.fresh {
                    let mut at = self.list(&mind.cal).len() + 1;
                    while self.list(&mind.cal).iter().any(|have| have.id == format!("event-{at}")) {
                        at += 1;
                    }
                    event.id = format!("event-{at}");
                }
                mind.cal.card = None;
                if let Some(when) = event.when(self.today) {
                    let (low, high) = self.period(&mind.cal, picked);
                    if when.last() < low || when.first() > high {
                        self.show(&mut mind.cal, picked, when.first());
                    }
                    deeds.focus = Some(self.event_id(&event.id, when.from));
                }
                if before.as_ref() != Some(&event) {
                    self.put(mind, (before, Some(event)), false, deeds);
                }
            }
        }
    }

    fn hours(&self, mood: &Mood, picked: &[Date]) -> (i64, i64) {
        let span = |text: &str| {
            let (from, to) = text.split_once('-')?;
            let read = |text: &str| Time::read(text).map(|time| i64::from(time.hour)).or_else(|| (text.trim() == "24").then_some(24));
            Some((read(from)?, read(to)?)).filter(|(from, to)| from < to)
        };
        if let Some(fixed) = self.p.hours.as_deref().and_then(span) {
            return fixed;
        }
        let days = self.days(mood, picked);
        let (from, to) = (days[0], days[days.len() - 1]);
        let timed: Vec<When> = spots(self.list(mood), self.today, from, to).into_iter().map(|spot| spot.when).filter(|when| !when.long()).collect();
        if timed.iter().any(|when| when.first() != when.last()) {
            return (0, 24);
        }
        let low = timed.iter().map(|when| when.start() / 60).min().unwrap_or(8).min(8);
        let high = timed.iter().map(|when| (when.start() + when.to - when.from + 59) / 60).max().unwrap_or(19).max(19);
        (low, high.min(24))
    }

    fn minute_at(&self, mood: &Mood, picked: &[Date], press: &Press) -> i64 {
        let (from, to) = self.hours(mood, picked);
        (from * 60 + (press.offset.1 * 60.0 / self.tall() as f64) as i64).clamp(from * 60, to * 60 - 1)
    }

    fn time(&self, minute: i64) -> String {
        clock(minute).write(self.tongue.half, false)
    }

    fn short_time(&self, minute: i64) -> String {
        let text = self.time(minute);
        if self.tongue.half { text.replace(":00", "").replace(" AM", "am").replace(" PM", "pm") } else { text }
    }

    fn span(&self, when: When) -> String {
        let (first, last) = (when.first(), when.last());
        let day = |date: Date| self.day_text(date);
        match (when.timed, first == last) {
            (false, true) => day(first),
            (false, false) => format!("{} – {}", day(first), day(last)),
            (true, true) => format!("{}, {} – {}", day(first), self.time(when.from), self.time(when.to)),
            (true, false) => format!("{}, {} – {}, {}", day(first), self.time(when.from), day(Date::from_days(when.to.div_euclid(DAY))), self.time(when.to)),
        }
    }

    fn told(&self, event: &CalEvent, when: When) -> String {
        let mut out = vec![event.title.clone(), if when.first() == when.last() && !when.timed { self.tongue.long(when.first()) } else { self.span(when) }];
        out.extend([&event.place, &event.person, &event.group].into_iter().filter(|text| !text.is_empty()).cloned());
        out.extend(self.fast(event).then(|| "Locked".to_string()));
        out.join(", ")
    }

    fn fast(&self, event: &CalEvent) -> bool {
        event.locked && (self.moves() || self.removes())
    }

    fn lock<N>(&self, event: &CalEvent) -> Option<Part<N>> {
        self.fast(event).then(|| icon("ot-cal-lock", icons::lock().to_string()))
    }

    fn chip<N>(&self, mood: &Mood, event: &CalEvent, when: When, (class, place): (&str, String), hold: Option<(Date, i64)>) -> Part<N> {
        let from = when.from;
        let draft = event.id == DRAFT;
        let mut chip = button(&crate::tw(class, self.p.event_class.as_deref()), Act::Cal(Deed::See(event.id.clone(), from, place.clone())))
            .when(!draft, "id", &place).set("aria-label", self.told(event, when)).set("data-hue", self.tint(event))
            .when(draft, "data-draft", "true")
            .when(event.locked, "data-locked", "true")
            .when(self.now_at().is_some_and(|now| when.to <= now), "data-past", "true")
            .when(self.moved(mood).is_some_and(|(id, _)| id == event.id), "data-lift", "true")
            .on("keydown", Act::Cal(Deed::EventKey(event.id.clone(), from)));
        if let Some(hold) = hold.filter(|_| self.loose(event)) {
            chip = chip.set("data-move", "true").on("pointerdown", Act::Cal(Deed::Grab(event.id.clone(), hold, false)));
        }
        chip
    }

    fn loose(&self, event: &CalEvent) -> bool {
        self.moves() && !event.locked && event.id != DRAFT
    }

    fn segments<N>(&self, event: &CalEvent, days: &[Date]) -> Option<Part<N>> {
        let one = |date: &Date| Kid::from(part("i", "").on("pointerdown", Act::Cal(Deed::Grab(event.id.clone(), (*date, 0), false))));
        (days.len() > 1 && self.loose(event)).then(|| part("span", "ot-cal-parts").set("aria-hidden", "true").all(days.iter().map(one)))
    }

    fn now_at(&self) -> Option<i64> {
        Some(self.today?.days() * DAY + self.now?)
    }

    fn grip<N>(&self, event: &CalEvent, hold: (Date, i64)) -> Option<Part<N>> {
        (self.loose(event) && event.every.is_empty())
            .then(|| part("i", "ot-cal-grip").set("aria-hidden", "true").on("pointerdown", Act::Cal(Deed::Grab(event.id.clone(), hold, true))))
    }

    fn face<N>(event: &CalEvent) -> Option<Part<N>> {
        event.icon.clone().map(|icon| sign("ot-cal-face", icon))
    }

    fn line<N>(&self, mood: &Mood, all: &[CalEvent], lane: &Lane, first: Date) -> Part<N> {
        let (event, when) = (&all[lane.spot.at], lane.spot.when);
        let bar = when.bar();
        let days: Vec<Date> = (0..lane.span as i64).map(|step| first.add_days(step)).collect();
        self.chip(mood, event, when, ("ot-cal-ev", self.place(&event.id, when, first)), Some((first, 0)))
            .key(format!("b{} {} {}", event.id, when.from, lane.before))
            .set("data-n", lane.span.to_string()).set("data-lane", lane.lane.to_string())
            .when(bar, "data-bar", "true").when(lane.before, "data-before", "true").when(lane.after, "data-after", "true")
            .all((!bar).then(|| part("i", "ot-cal-dot")))
            .all(Kit::face(event))
            .all((when.timed && !lane.before).then(|| part("span", "ot-cal-at").say(self.short_time(when.from))))
            .add(part("span", "ot-cal-name").say(event.title.clone())).all(self.lock(event))
            .all(self.segments(event, &days))
            .all((!lane.after && bar).then(|| self.grip(event, (when.last(), 0))).flatten())
    }

    fn month_view<N>(&self, mood: &Mood, picked: &[Date], all: &[CalEvent]) -> Part<N> {
        let days = self.days(mood, picked);
        let wide = if self.has("workdays") { 5 } else { 7 };
        let at = self.anchor(mood, picked);
        let found = self.shown(mood, all, days[0], days[days.len() - 1]);
        let names = part("div", "ot-cal-names").set("role", "row").all(days[..wide].iter().map(|date| {
            part("span", "ot-cal-wd").set("role", "columnheader").set("aria-label", self.tongue.day(date.weekday())).say(self.tongue.short_day(date.weekday()).trim_end_matches('.'))
        }));
        let week = |week: &[Date]| {
            let full = week_of_lanes(&found, week);
            part("div", "ot-cal-week").set("role", "row").all(week.iter().enumerate().map(|(col, &date)| self.month_cell(mood, all, &full, (col, date), at)))
        };
        part("div", "ot-cal-month").set("role", "grid").set("aria-label", self.tongue.title(at.month_index())).set("data-cols", wide.to_string()).set("data-rows", self.rows().to_string())
            .add(names).add(part("div", "ot-cal-weeks").set("role", "rowgroup").all(days.chunks(wide).map(week)))
    }

    fn month_cell<N>(&self, mood: &Mood, all: &[CalEvent], full: &[Lane], (col, date): (usize, Date), at: Date) -> Part<N> {
        let rows = self.rows();
        let here: Vec<&Lane> = full.iter().filter(|lane| (lane.col..lane.col + lane.span).contains(&col)).collect();
        let hidden = here.iter().filter(|lane| lane.lane >= rows).count();
        let out = date.month_index() != at.month_index();
        let why = self.closed(date);
        let mut said = self.tongue.long(date);
        if !here.is_empty() {
            said = format!("{said}, {}", plural(here.len(), "event", "events"));
        }
        if let Some(why) = &why {
            said = format!("{said}, {why}");
        }
        let num = button(&crate::tw("ot-cal-num", self.p.day_class.as_deref()), Act::Cal(Deed::Pick(date))).set("id", day_id(&self.id, date)).set("aria-label", said)
            .set("tabindex", if date == at { "0" } else { "-1" }).when(self.today == Some(date), "aria-current", "date").when(why.is_some(), "aria-disabled", "true")
            .on("keydown", Act::Cal(Deed::Key(date))).on("dblclick", Act::Cal(Deed::Zoom(date, "day"))).add(part("span", "").say(date.day.to_string()));
        let mut cell = part("div", "ot-cal-cell").set("role", "gridcell").set("aria-selected", (date == at).to_string())
            .when(out, "data-out", "true").when(date.weekday() >= 5, "data-weekend", "true").when(why.is_some(), "data-shut", "true")
            .when(mood.shaken == Some(date), "data-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" })
            .when(mood.grab.as_ref().is_some_and(|grab| grab.lifted && grab.now.0 == date), "data-over", "true")
            .add(num);
        if self.moves() {
            cell = cell.on("pointerover", Act::Cal(Deed::Over(date)));
        }
        if self.creates() && why.is_none() {
            cell = cell.add(button("ot-cal-add", Act::Cal(Deed::New(date, false))).set("tabindex", "-1").set("aria-label", format!("Add an event on {}", self.tongue.long(date))).add(icon("ot-cal-plus", icons::plus())));
        }
        cell = cell.all(full.iter().filter(|lane| lane.col == col && lane.lane < rows).map(|lane| self.line(mood, all, lane, date)));
        if hidden > 0 {
            cell = cell.add(button("ot-cal-more", Act::Cal(Deed::More(date))).set("id", format!("{}-n{date}", self.id)).set("aria-label", format!("{hidden} more on {}", self.tongue.long(date))).say(format!("+{hidden} {}", self.term("more"))));
        }
        let mut hues: Vec<&'static str> = here.iter().map(|lane| self.tint(&all[lane.spot.at])).collect();
        hues.dedup();
        cell.all((!hues.is_empty()).then(|| part("span", "ot-cal-dots").set("aria-hidden", "true").all(hues.into_iter().take(4).map(|hue| part("i", "").set("data-hue", hue)))))
    }

    fn time_view<N>(&self, mood: &Mood, picked: &[Date], all: &[CalEvent]) -> Part<N> {
        let days = self.days(mood, picked);
        let found = self.shown(mood, all, days[0], days[days.len() - 1]);
        let (long, timed): (Vec<Spot>, Vec<Spot>) = found.into_iter().partition(|spot| spot.when.long());
        let bars = lanes(&long, &days);
        let deep = bars.iter().map(|lane| lane.lane + 1).max().unwrap_or(0);
        let (from, to) = self.hours(mood, picked);
        let one = days.len() == 1;
        let head = days.iter().map(|&date| {
            let act = if one || !self.views().contains(&"day") { Deed::Pick(date) } else { Deed::Zoom(date, "day") };
            button("ot-cal-top", Act::Cal(act)).set("id", day_id(&self.id, date)).set("aria-label", self.tongue.long(date)).when(self.today == Some(date), "aria-current", "date")
                .add(part("span", "ot-cal-wd").say(self.tongue.short_day(date.weekday()).trim_end_matches('.'))).add(part("b", "").say(date.day.to_string()))
        });
        let strip = days.iter().enumerate().map(|(col, &date)| {
            let mut cell = part("div", "ot-cal-long").set("role", "group").set("aria-label", format!("{}, {}", self.term("All day"), self.tongue.long(date)));
            if self.moves() {
                cell = cell.on("pointerover", Act::Cal(Deed::Over(date)));
            }
            cell.all(bars.iter().filter(|lane| lane.col == col).map(|lane| self.line(mood, all, lane, date)))
        });
        let shown = |hour: i64| if hour == from { String::new() } else { self.short_time(hour * 60) };
        let gutter = part("div", "ot-cal-gutter").set("aria-hidden", "true").all((from..to).map(|hour| part("span", "").say(shown(hour))));
        let grid = part("div", "ot-cal-grid").set("data-cols", days.len().to_string())
            .add(part("div", "ot-cal-heads").add(part("span", "ot-cal-corner")).all(head))
            .add(part("div", "ot-cal-strip").set("data-deep", deep.min(8).to_string()).add(part("span", "ot-cal-corner").say(if deep > 0 { self.term("All day") } else { String::new() })).all(strip))
            .add(part("div", "ot-cal-cols").add(gutter).all(days.iter().map(|&date| self.column(mood, all, &timed, date, (from, to)))));
        part("div", "ot-cal-scroll").set("role", "group").set("aria-label", self.heading(mood, picked)).set("tabindex", "0").add(grid)
    }

    fn cut(timed: &[Spot], date: Date) -> Vec<(Spot, i64, i64)> {
        let zero = date.days() * DAY;
        timed.iter().filter(|spot| spot.when.from < zero + DAY && spot.when.to > zero).map(|spot| (*spot, (spot.when.from - zero).max(0), (spot.when.to - zero).min(DAY))).collect()
    }

    fn column<N>(&self, mood: &Mood, all: &[CalEvent], timed: &[Spot], date: Date, hours: (i64, i64)) -> Part<N> {
        let shut = self.closed(date).is_some();
        let mut col = part("div", "ot-cal-col").set("role", "group").set("aria-label", self.tongue.long(date)).when(shut, "data-shut", "true").when(self.today == Some(date), "data-today", "true").when(date.weekday() >= 5, "data-weekend", "true");
        if self.creates() && !shut {
            col = col.on("click", Act::Cal(Deed::New(date, true))).on("pointerdown", Act::Cal(Deed::Sweep(date)));
        }
        if mood.grab.is_some() {
            col = col.on("pointermove", Act::Cal(Deed::Slide(date)));
        }
        for (spot, low, high) in Kit::cut(timed, date) {
            let (event, when) = (&all[spot.at], spot.when);
            let small = high - low <= 40;
            col = col.add(self.chip(mood, event, when, ("ot-cal-slot", self.place(&event.id, when, date)), Some((date, low))).key(format!("s{} {}", event.id, when.from))
                .set("data-k", slot_key(date, &event.id, when.from)).when(small, "data-small", "true")
                .add(part("span", "ot-cal-name").all(Kit::face(event)).say(event.title.clone()))
                .add(part("span", "ot-cal-at").say(if small { self.short_time(when.from) } else { format!("{} – {}", self.short_time(when.from), self.short_time(when.to)) }))
                .all((!small && !event.place.is_empty()).then(|| part("span", "ot-cal-where").say(event.place.clone())))
                .all(self.lock(event)).all(self.grip(event, (date, high))));
        }
        let now = self.now.filter(|now| self.today == Some(date) && (hours.0 * 60..hours.1 * 60).contains(now));
        col.all(now.map(|now| part("span", "ot-cal-now").key("now").set("aria-hidden", "true").add(part("b", "").say(self.short_time(now)))))
    }

    pub fn places(&self, mood: &Mood, picked: &[Date]) -> String {
        let me = format!(".ot-ck-{}", self.uid);
        let near = mood.back.as_ref().filter(|_| mood.card.is_some()).map(|id| format!("{me} [id=\"{id}\"]{{anchor-name:--ot-cal}}")).unwrap_or_default();
        if !self.plans() || !matches!(self.view(mood), "week" | "day") {
            return near;
        }
        let all = self.live(mood);
        let days = self.days(mood, picked);
        let ((from, to), tall) = (self.hours(mood, picked), self.tall());
        let y = |minute: i64| (minute - from * 60) as f64 * tall as f64 / 60.0;
        let mut out = format!("{near}{me}{{--cal-hour:{tall}px;--cal-hours:{}}}", to - from);
        let work = self.p.work.as_deref().and_then(|text| text.split_once('-')).and_then(|(from, to)| Some((Time::read(from)?, Time::read(to)?)));
        if let Some((start, end)) = work {
            let place = |time: Time| y(i64::from(time.hour * 60 + time.minute)).max(0.0);
            out.push_str(&format!("{me} .ot-cal-col{{--cal-from:{}px;--cal-to:{}px}}", place(start), place(end)));
        }
        if let Some(now) = self.now {
            out.push_str(&format!("{me} .ot-cal-now{{top:{:.1}px}}", y(now)));
        }
        let timed: Vec<Spot> = self.shown(mood, &all, days[0], days[days.len() - 1]).into_iter().filter(|spot| !spot.when.long()).collect();
        for date in days {
            let cuts = Kit::cut(&timed, date);
            let least = LEAST * 60 / tall;
            let boxes = pack(&cuts.iter().map(|(_, low, high)| (*low, (*high).max(low + least))).collect::<Vec<_>>());
            for ((spot, low, high), (col, span, cols)) in cuts.iter().zip(boxes) {
                let (low, high) = ((*low).max(from * 60), (*high).min(to * 60).max(low + least));
                let share = 100.0 / cols as f64;
                let left = share * col as f64;
                let width = (share * span as f64 * SPILL).min(100.0 - left);
                out.push_str(&format!(
                    "{me} [data-k=\"{}\"]{{--cal-z:{};top:{:.1}px;height:{:.1}px;inset-inline-start:{:.2}%;width:calc({:.2}% - 3px)}}",
                    slot_key(date, &all[spot.at].id, spot.when.from), 2 + col.min(2), y(low), y(high) - y(low) - 1.0, left, width
                ));
            }
        }
        out
    }

    fn row<N>(&self, mood: &Mood, all: &[CalEvent], spot: Spot, day: Date, prefix: &str) -> Part<N> {
        let (event, when) = (&all[spot.at], spot.when);
        let time = match (when.timed, when.first() == when.last()) {
            (true, true) => vec![self.time(when.from), self.time(when.to)],
            (true, false) if day == when.first() => vec![self.time(when.from), "→".into()],
            (true, false) if day == when.last() => vec!["→".into(), self.time(when.to)],
            (false, false) => vec![self.term("All day"), format!("{}/{}", day.days() - when.first().days() + 1, when.last().days() - when.first().days() + 1)],
            _ => vec![self.term("All day")],
        };
        let more: Vec<String> = [&event.place, &event.note].into_iter().filter(|text| !text.is_empty()).cloned().collect();
        part("div", "ot-cal-item").set("role", "listitem").key(format!("{} {} {day}", event.id, when.from)).add(
            self.chip(mood, event, when, ("ot-cal-row", if prefix.is_empty() { self.place(&event.id, when, day) } else { format!("{prefix}{}", self.event_id(&event.id, when.from)) }), None)
                .add(part("span", "ot-cal-when").all(time.into_iter().map(|text| part("span", "").say(text)))).add(part("i", "ot-cal-stripe"))
                .add(part("span", "ot-cal-body2").add(part("span", "ot-cal-name").all(Kit::face(event)).say(event.title.clone())).all((!more.is_empty()).then(|| part("span", "ot-cal-where").say(more.join(" · ")))))
                .all((!event.every.is_empty()).then(|| icon("ot-cal-again", icons::repeat())))
                .all((!event.person.is_empty()).then(|| part("span", "ot-cal-who").set("aria-hidden", "true").say(initials(&event.person)))),
        )
    }

    fn agenda<N>(&self, mood: &Mood, all: &[CalEvent], found: &[Spot], from: Date, to: Date) -> Part<N> {
        let mut groups: Vec<Part<N>> = Vec::new();
        let first = found.iter().map(|spot| spot.when.first()).min().map_or(from, |date| date.max(from));
        for step in 0..=(to.days() - first.days()).clamp(0, 800) {
            let date = first.add_days(step);
            let mut here: Vec<Spot> = found.iter().filter(|spot| (spot.when.first()..=spot.when.last()).contains(&date)).copied().collect();
            if here.is_empty() {
                continue;
            }
            here.sort_by_key(|spot| (!spot.when.long(), spot.when.from));
            let relative = self.today.and_then(|today| [(0, Word::Today), (1, Word::Tomorrow), (-1, Word::Yesterday)].into_iter().find(|(step, _)| today.add_days(*step) == date)).map(|(_, word)| self.tongue.word(word));
            groups.push(part("div", "ot-cal-group").key(format!("g{date}")).when(self.today == Some(date), "data-today", "true")
                .add(part("div", "ot-cal-date").set("aria-hidden", "true").add(part("b", "").say(date.day.to_string())).add(part("span", "").say(sentence(self.tongue.short_day(date.weekday()).trim_end_matches('.'))))
                    .add(part("small", "").say(relative.map_or_else(|| sentence(self.tongue.short_month(date.month).trim_end_matches('.')), str::to_string))))
                .add(part("div", "ot-cal-items").set("role", "list").set("aria-label", self.tongue.long(date)).all(here.into_iter().map(|spot| self.row(mood, all, spot, date, "")))));
        }
        if groups.is_empty() {
            return self.nothing();
        }
        part("div", "ot-cal-agenda").all(groups)
    }

    fn nothing<N>(&self) -> Part<N> {
        let draw = self.p.icon.clone().unwrap_or_else(|| Visual::Svg(icons::calendar().to_string()));
        part("div", "ot-cal-none").add(sign("ot-cal-art", draw)).add(part("span", "").say(self.p.empty.clone().unwrap_or_else(|| self.term("Nothing planned"))))
            .all(self.creates().then(|| button("ot-wh-word", Act::Cal(Deed::New(self.today.unwrap_or(Date::new(2026, 1, 1)), false))).set("data-go", "true").say(self.term("New"))))
    }

    fn year_view<N>(&self, mood: &Mood, picked: &[Date], all: &[CalEvent]) -> Part<N> {
        let at = self.anchor(mood, picked);
        let (from, to) = self.period(mood, picked);
        let zero = from.days();
        let mut counts = vec![0usize; (to.days() - zero + 1) as usize];
        for spot in self.shown(mood, all, from, to) {
            for day in spot.when.first().max(from).days()..=spot.when.last().min(to).days() {
                counts[(day - zero) as usize] += 1;
            }
        }
        let count = |date: Date| usize::try_from(date.days() - zero).ok().and_then(|at| counts.get(at)).copied().unwrap_or(0);
        let one = |month: i32| {
            let s = Sheet {
                id: &self.id, month, tongue: self.tongue, first: self.first, today: self.today, focus: at, weeks: false, fixed: true, outside: false, weekends: false, many: false, way: "",
                day_class: self.p.day_class.as_deref(), grid_class: self.p.grid_class.as_deref(),
            };
            let cell = |date: Date| Cell { said: if count(date) > 0 { plural(count(date), "event", "events") } else { String::new() }, why: self.closed(date), ..Cell::default() };
            let acts = |date: Date| vec![("click", Act::Cal(Deed::Zoom(date, "day"))), ("keydown", Act::Cal(Deed::Key(date)))];
            let grid = sheet(&s, cell, acts, |date, mut face| {
                face.attrs.retain(|(name, _)| *name != "title");
                face.put("data-heat", Some(count(date).min(5)).filter(|count| *count > 0).map(|count| count.to_string()))
            });
            part("div", "ot-cal-mini").add(button("ot-cal-cap", Act::Cal(Deed::Zoom(Date::month_start(month), "month"))).set("aria-label", self.tongue.title(month)).say(sentence(self.tongue.month(month.rem_euclid(12) as u32 + 1)))).add(grid)
        };
        part("div", "ot-cal-year").all((at.year * 12..at.year * 12 + 12).map(one))
    }

    fn heading(&self, mood: &Mood, picked: &[Date]) -> String {
        let at = self.anchor(mood, picked);
        match self.view(mood) {
            "day" => self.tongue.write(at, self.tongue.nice),
            "year" => at.year.to_string(),
            "week" => {
                let days = self.days(mood, picked);
                let (from, to) = (days[0], days[days.len() - 1]);
                let short = |date: Date| sentence(self.tongue.short_month(date.month).trim_end_matches('.'));
                match (from.year == to.year, from.month == to.month) {
                    (true, true) => self.tongue.title(from.month_index()),
                    (true, false) => format!("{} – {} {}", short(from), short(to), to.year),
                    _ => format!("{} {} – {} {}", short(from), from.year, short(to), to.year),
                }
            }
            _ => self.tongue.title(at.month_index()),
        }
    }

    fn switch<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let (views, now) = (self.views(), self.view(mood));
        let at = views.iter().position(|view| *view == now)?;
        (views.len() > 1).then(|| {
            part("div", "ot-cal-views").key("views").set("role", "group").set("aria-label", "View").set("data-of", views.len().to_string()).set("data-at", at.to_string())
                .add(part("i", "ot-cal-thumb")).all(views.into_iter().map(|view| button("ot-cal-view", Act::Cal(Deed::View(view))).set("aria-pressed", (view == now).to_string()).say(self.term(view))))
        })
    }

    fn chips<N>(&self, mood: &Mood) -> Option<Part<N>> {
        if !self.has("filters") {
            return None;
        }
        let list = self.list(mood);
        let mut names: Vec<String> = self.p.groups.iter().flat_map(|groups| groups.iter()).map(|(name, _)| name.clone()).collect();
        for event in list {
            let name = self.group_of(event);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let one = |name: String| {
            let mine: Vec<&CalEvent> = list.iter().filter(|event| self.group_of(event) == name).collect();
            let fallback = CalEvent { group: name.clone(), ..CalEvent::default() };
            let tint = self.tint(mine.first().copied().unwrap_or(&fallback));
            button("ot-cal-chip", Act::Cal(Deed::Filter(name.clone()))).key(name.clone()).set("aria-pressed", (!mood.hide.contains(&name)).to_string()).set("data-hue", tint)
                .add(icon("ot-cal-tick", icons::check())).add(part("span", "").say(sentence(&name))).add(part("small", "").say(mine.len().to_string()))
        };
        Some(part("div", "ot-cal-chips").key("chips").set("role", "group").set("aria-label", "Show or hide").all(names.into_iter().map(one)))
    }

    fn hits(&self, mood: &Mood, all: &[CalEvent]) -> Vec<Spot> {
        let query = mood.typed.trim().to_lowercase();
        let at = self.today.unwrap_or(Date::new(2026, 1, 1));
        let hit = |event: &CalEvent| [&event.title, &event.place, &event.person, &event.note, &event.group].into_iter().any(|text| text.to_lowercase().contains(&query));
        let mut out = self.shown(mood, all, at.add_months(-12 * YEARS), at.add_months(12 * YEARS));
        out.retain(|spot| hit(&all[spot.at]));
        let mut seen: Vec<usize> = Vec::new();
        out.retain(|spot| all[spot.at].every.is_empty() || (spot.when.first() >= at && !seen.contains(&spot.at) && { seen.push(spot.at); true }));
        out
    }

    pub fn planner<N>(&self, mood: &Mood, picked: &[Date]) -> Vec<Part<N>> {
        let (view, at) = (self.view(mood), self.anchor(mood, picked));
        let all = self.live(mood);
        let level = self.level(mood);
        let mut out = Vec::new();
        let head = self.head_bar(mood, self.month(mood, picked), self.heading(mood, picked), view);
        let today = self.today.map(|_| button("ot-wh-word ot-cal-today", Act::Cal(Deed::Today)).set("data-go", "true").say(self.tongue.word(Word::Today)));
        let find = self.has("search").then(|| {
            part("label", "ot-cal-find").add(icon("", icons::search())).add(part("input", "").set("id", format!("{}-q", self.id)).set("type", "text").set("role", "searchbox").set("enterkeyhint", "search").set("form", "").set("value", mood.typed.clone()).set("placeholder", self.term("Search"))
                .set("aria-label", self.term("Search")).set("autocomplete", "off").on("input", Act::Cal(Deed::Find)))
                .all((!mood.typed.is_empty()).then(|| tool("Clear the search", icons::x(), Deed::Find)))
        });
        let fresh = self.creates().then(|| button("ot-cal-new", Act::Cal(Deed::New(at, false))).set("aria-label", format!("{}, {}", self.term("New"), self.tongue.long(at))).add(icon("", icons::plus())).add(part("span", "").say(self.term("New"))));
        out.push(part("div", "ot-cal-bar").key("bar").all(today).add(head).add(part("span", "ot-cal-gap")).all(find).all(self.switch(mood)).all(fresh));
        out.extend(self.chips(mood));
        if !mood.typed.trim().is_empty() {
            let found = self.hits(mood, &all);
            let now = self.today.unwrap_or(Date::new(2026, 1, 1));
            let (low, high) = (now.add_months(-12 * YEARS), now.add_months(12 * YEARS));
            out.push(part("div", "ot-cal-body").key("found").add(part("p", "ot-cal-count").set("role", "status").say(plural(found.len(), "result", "results"))).add(self.agenda(mood, &all, &found, low, high)));
            return out;
        }
        if level > 0 {
            out.push(part("div", "ot-cal-body ot-cal-jump").key("board").add(self.boards(mood, picked, self.month(mood, picked))));
            return out;
        }
        let (from, to) = self.period(mood, picked);
        let shape = match view {
            "week" | "day" => self.time_view(mood, picked, &all),
            "agenda" => self.agenda(mood, &all, &self.shown(mood, &all, from, to), from, to),
            "year" => self.year_view(mood, picked, &all),
            _ => self.month_view(mood, picked, &all),
        };
        let stage = part("div", "ot-cal-stage").key(format!("{view} {from}")).put("data-way", (!mood.way.is_empty()).then(|| mood.way.into())).add(shape);
        out.push(part("div", "ot-cal-body").key("plan").set("data-view", view).when(self.busy(), "data-busy", "true").add(stage).all(self.busy().then(|| bones(view))));
        if view == "month" {
            let found = self.shown(mood, &all, at, at);
            let rows = found.iter().map(|spot| self.row(mood, &all, *spot, at, BELOW));
            let add = self.creates().then(|| button("ot-cal-new", Act::Cal(Deed::New(at, false))).set("aria-label", format!("Add an event on {}", self.tongue.long(at))).add(icon("", icons::plus())));
            out.push(part("div", "ot-cal-below").key("below").add(part("div", "ot-cal-dayhead").add(part("b", "").say(sentence(&self.tongue.long(at)))).all(add))
                .add(if found.is_empty() { part("p", "ot-cal-quiet").say(self.p.empty.clone().unwrap_or_else(|| self.term("Nothing planned"))) } else { part("div", "ot-cal-items").key(format!("b{at}")).set("role", "list").set("aria-label", self.tongue.long(at)).all(rows) }));
        }
        out
    }

    pub fn hues(&self, mood: &Mood) -> Vec<&'static str> {
        if !self.plans() {
            return Vec::new();
        }
        let mut out: Vec<&'static str> = self.list(mood).iter().map(|event| self.tint(event)).collect();
        out.extend(self.p.groups.iter().flat_map(|groups| groups.iter()).filter_map(|(_, color)| Color::parse(color)).map(hue));
        if self.creates() {
            out.extend(COLORS.map(hue));
        }
        out
    }

    pub fn regret<N>(&self, mood: &Mood) -> Option<Part<N>> {
        mood.regret.as_ref().map(|(text, _)| part("div", "ot-cal-regret").key(format!("regret {}", mood.mark)).add(part("span", "").say(text.clone())).add(undo_button_for(Act::Cal(Deed::Undo))))
    }

    pub fn card<N>(&self, mood: &Mood, _: &[Date]) -> Vec<Part<N>> {
        let Some(card) = &mood.card else {
            return Vec::new();
        };
        let made = match card {
            Card::See(..) => self.found(mood).and_then(|event| self.see(mood, &event)).map(|card| card.when(mood.back.is_some(), "data-near", "true")),
            Card::Day(date) => Some(self.day_card(mood, *date).set("data-near", "true")),
            Card::Form(form) => Some(self.form(mood, form)),
        };
        let veil = part("div", "ot-cal-veil").key("veil").set("aria-hidden", "true").on("click", Act::Cal(Deed::Veil));
        made.map(|made| vec![veil, made.on("keydown", Act::Cal(Deed::CardKey))]).unwrap_or_default()
    }

    fn dialog<N>(&self, key: &str, label: &str) -> Part<N> {
        part("div", "ot-cal-pop").key(key.to_string()).set("role", "dialog").set("aria-modal", "true").set("aria-label", label)
    }

    fn see<N>(&self, mood: &Mood, event: &CalEvent) -> Option<Part<N>> {
        let Some(Card::See(_, from)) = &mood.card else {
            return None;
        };
        let base = event.when(self.today)?;
        let when = base.shift((from - base.from).div_euclid(DAY), 0);
        let fact = |draw: String, text: &str| (!text.is_empty()).then(|| part("p", "ot-cal-fact").add(icon("", draw)).add(part("span", "").say(text.to_string())));
        let every = if event.every.is_empty() { String::new() } else { format!("Every {}", event.every) };
        let open = !event.locked;
        let (moves, removes) = (self.moves() && open, self.removes() && open);
        let edits = moves || (self.creates() && open);
        let foot = part("div", "ot-cal-tools")
            .all(moves.then(|| tool("A day earlier", icons::arrow_left(), Deed::Nudge(-1)))).all(moves.then(|| tool("A day later", icons::arrow_right(), Deed::Nudge(1))))
            .add(part("span", "ot-cal-gap"))
            .all(removes.then(|| tool("Delete", icons::trash(), Deed::Remove).set("data-bad", "true")))
            .all(edits.then(|| button("ot-wh-word", Act::Cal(Deed::Edit)).set("data-go", "true").say(self.term("Edit"))));
        Some(self.dialog("see", &event.title).set("data-hue", self.tint(event))
            .add(part("div", "ot-cal-cover").all(Kit::face(event)).add(part("b", "").say(event.title.clone())).add(closer(&self.id)))
            .add(part("div", "ot-cal-facts")
                .all(fact(icons::clock().to_string(), &if when.timed { self.span(when) } else { format!("{}, {}", self.span(when), self.term("All day").to_lowercase()) }))
                .all(self.fast(event).then(|| fact(icons::lock().to_string(), "Locked, so it stays where it is")).flatten())
                .all(fact(icons::repeat().to_string(), &every)).all(fact(icons::map_pin().to_string(), &event.place)).all(fact(icons::user().to_string(), &event.person))
                .all(fact(icons::calendar().to_string(), &event.group)).all(fact(icons::file_text().to_string(), &event.note))
                .all((!event.link.is_empty()).then(|| part("a", "ot-cal-link").set("href", event.link.clone()).say("Open link").add(icon("", icons::external_link())))))
            .all((edits || removes).then_some(foot)))
    }

    fn day_card<N>(&self, mood: &Mood, date: Date) -> Part<N> {
        let all = self.live(mood);
        let found = self.shown(mood, &all, date, date);
        let title = sentence(&self.tongue.long(date));
        let foot = part("div", "ot-cal-tools").all(self.views().contains(&"day").then(|| button("ot-wh-word", Act::Cal(Deed::Zoom(date, "day"))).say("Open the day"))).add(part("span", "ot-cal-gap"))
            .all(self.creates().then(|| button("ot-wh-word", Act::Cal(Deed::New(date, false))).set("data-go", "true").say(self.term("New"))));
        self.dialog("day", &title).add(part("div", "ot-cal-cover").add(part("b", "").say(title.clone())).add(closer(&self.id)))
            .add(part("div", "ot-cal-items").set("role", "list").set("aria-label", title.clone()).all(found.iter().map(|spot| self.row(mood, &all, *spot, date, "card-")))).add(foot)
    }

    fn form<N>(&self, mood: &Mood, form: &Form) -> Part<N> {
        let title = if form.fresh { "New event" } else { "Edit event" };
        let bad = form.wrong.is_some();
        let field = |at: usize| {
            let (name, held) = FIELDS[at];
            let id = format!("{}-f{at}", self.id);
            part("label", "ot-cal-field").set("data-f", at.to_string()).set("for", id.clone()).add(part("span", "").say(name)).add(
                part("input", "").set("id", id).set("type", "text").set("form", "").set("value", form.texts[at].clone()).set("placeholder", held).set("autocomplete", "off").set("enterkeyhint", "done")
                    .when(bad, "aria-invalid", "true").when(bad, "aria-describedby", &format!("{}-wrong", self.id))
                    .on("input", Act::Cal(Deed::Field(at))).on("keydown", Act::Cal(Deed::FieldKey)))
        };
        let groups = self.p.groups.as_ref().filter(|groups| !groups.is_empty());
        let picks = part("div", "ot-cal-picks").set("role", "group").set("aria-label", if groups.is_some() { "Calendar" } else { "Color" });
        let picks = match groups {
            Some(groups) => picks.all(groups.iter().map(|(name, color)| {
                button("ot-cal-chip", Act::Cal(Deed::Group(name.clone()))).set("aria-pressed", same(name, &form.event.group).to_string()).set("data-hue", Color::parse(color).map_or("ink", hue)).add(icon("ot-cal-tick", icons::check())).add(part("span", "").say(name.clone()))
            })),
            None => picks.all(COLORS.into_iter().map(|color| button("ot-cal-hue", Act::Cal(Deed::Hue(color))).set("aria-label", sentence(hue(color))).set("aria-pressed", (form.event.color == Some(color)).to_string()).set("data-hue", hue(color)).add(icon("", icons::check())))),
        };
        let shake = if mood.shakes % 2 == 0 { "even" } else { "odd" };
        self.dialog("form", title).set("data-hue", self.tint(&form.event)).when(bad, "data-shake", shake)
            .add(part("div", "ot-cal-cover").add(part("b", "").say(title)).add(closer(&self.id)))
            .add(part("div", "ot-cal-fields").all((0..FIELDS.len()).map(field))).add(picks)
            .all(form.wrong.clone().map(|why| part("p", "ot-cal-wrong").set("id", format!("{}-wrong", self.id)).set("role", "alert").say(why)))
            .add(part("div", "ot-cal-tools").add(part("span", "ot-cal-gap")).add(button("ot-wh-word", Act::Cal(Deed::Close)).say(self.tongue.word(Word::Cancel))).add(button("ot-wh-word", Act::Cal(Deed::Save)).set("data-main", "true").say(if form.fresh { "Add event" } else { "Save" })))
    }
}

fn slot_key(date: Date, id: &str, from: i64) -> String {
    format!("{}-{}-{from}", date.days(), crate::kit::short_hash(id))
}

fn week_of_lanes(found: &[Spot], week: &[Date]) -> Vec<Lane> {
    let mut all = lanes(found, week);
    all.sort_by_key(|lane| (lane.lane, lane.col, Reverse(lane.span)));
    all
}

fn bones<N>(view: &str) -> Part<N> {
    let count = if view == "agenda" { 6 } else { 10 };
    part("div", "ot-cal-bones").key("bones").set("aria-hidden", "true").all((0..count).map(|_| Kid::from(part("i", ""))))
}
