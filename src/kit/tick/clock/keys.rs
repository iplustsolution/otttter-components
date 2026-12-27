use super::*;

const WAIT: u32 = 420;
const AGAIN: u32 = 70;

pub fn keyed(keys: &str, half: bool) -> Option<(u32, Option<u32>)> {
    let part = |text: &str| text.parse::<u32>().ok();
    let hour_ok = |hour: &u32| if half { (1..=12).contains(hour) } else { *hour < 24 };
    let minute = |text: &str| match text.len() {
        0 => Some(None),
        1 => part(text).filter(|ten| *ten < 6).map(|_| None),
        _ => part(text).filter(|minute| *minute < 60).map(Some),
    };
    let read = |cut: usize| {
        let (head, tail) = (keys.get(..cut)?, keys.get(cut..)?);
        if tail.len() > 2 {
            return None;
        }
        Some((part(head).filter(hour_ok)?, minute(tail)?))
    };
    match keys.len() {
        1 => read(1),
        3 => read(1).or_else(|| read(2)),
        _ => read(2).or_else(|| read(1)),
    }
}

pub fn can_key(keys: &str, digit: u32, half: bool) -> bool {
    let next = format!("{keys}{digit}");
    let more = |text: &str| keyed(text, half).is_some();
    next.len() <= 4 && (more(&next) || (next.len() == 1 && (0..=9).any(|tail| more(&format!("{next}{tail}")))))
}

impl Kit {
    pub(super) fn half_width(&self) -> f64 {
        self.p.look.pick([84.0, 92.0, 100.0, 108.0, 116.0])
    }

    pub(super) fn row_size(&self) -> f64 {
        self.p.look.pick([34.0, 36.0, 40.0, 44.0, 48.0])
    }

    pub(super) fn dial(&self) -> f64 {
        self.p.look.pick([216.0, 232.0, 256.0, 276.0, 296.0])
    }

    pub(super) fn curve(&self) -> f64 {
        self.row_size() / 2.0 / (TURN / 2.0).to_radians().tan()
    }

    pub(super) fn rings(&self) -> (f64, f64) {
        let half = self.dial() / 2.0;
        (half - 26.0, half - 62.0)
    }

    pub(super) fn stage(&self, mood: &Mood) -> Reel {
        match mood.stage {
            0 => Reel::Hour,
            1 => Reel::Minute,
            _ if self.has("seconds") => Reel::Second,
            _ => Reel::Minute,
        }
    }

    pub(super) fn angle(&self, reel: Reel, at: u32) -> f64 {
        match reel {
            Reel::Hour => f64::from(at / HOUR % 12) * 30.0,
            Reel::Minute => f64::from(at / 60 % 60) * 6.0,
            _ => f64::from(at % 60) * 6.0,
        }
    }

    pub(super) fn inner(&self, reel: Reel, at: u32) -> bool {
        reel == Reel::Hour && !self.half() && (at / HOUR == 0 || at / HOUR > 12)
    }

    fn pointed(&self, mood: &Mood, base: u32, at: (f64, f64)) -> u32 {
        let middle = self.dial() / 2.0;
        let (x, y) = (at.0 - middle, at.1 - middle);
        let angle = x.atan2(-y).to_degrees().rem_euclid(360.0);
        let reel = self.stage(mood);
        if reel == Reel::Hour {
            let twelfth = (angle / 30.0).round() as u32 % 12;
            let rings = self.rings();
            let hour = if self.half() {
                twelfth + base / HALF * 12
            } else {
                match (x.hypot(y) < (rings.0 + rings.1) / 2.0, twelfth) {
                    (true, 0) => 0,
                    (true, hour) => hour + 12,
                    (false, 0) => 12,
                    (false, hour) => hour,
                }
            };
            return self.with(Reel::Hour, base, hour);
        }
        let count = self.size(reel);
        let index = (angle / 360.0 * f64::from(count)).round() as u32 % count;
        self.with(reel, base, index)
    }

    pub(super) fn spot_at(&self, mood: &Mood, reel: Reel, at: u32) -> f64 {
        let spin = mood.spin[reel as usize];
        match &mood.hold {
            Some(hold) if hold.spot == Spot::Reel(reel) => spin,
            _ if self.loops(reel) => near(spin, self.index(reel, at).round(), f64::from(self.size(reel))),
            _ => self.index(reel, at).round(),
        }
    }

    pub(super) fn rule_at(&self, mood: &Mood, at: u32) -> f64 {
        match &mood.hold {
            Some(hold) if hold.spot == Spot::Rule => mood.rule,
            _ => f64::from(at) / f64::from(HOUR) * RULE,
        }
    }

    pub(super) fn turn_at(&self, mood: &Mood, at: u32) -> f64 {
        near(mood.turn, self.angle(self.stage(mood), at), 360.0)
    }

    fn sync(&self, mood: &mut Mood, value: &str) {
        let at = self.base(mood, value);
        for reel in self.reels() {
            let spot = self.spot_at(mood, reel, at);
            mood.was[reel as usize] = spot;
            mood.spin[reel as usize] = spot;
        }
        mood.turn = self.turn_at(mood, at);
        mood.rule = self.rule_at(mood, at);
    }

    pub(super) fn rolled(&self, reel: Reel, spin: f64) -> u32 {
        let size = f64::from(self.size(reel));
        if self.loops(reel) { spin.round().rem_euclid(size) as u32 } else { spin.round().clamp(0.0, size - 1.0) as u32 }
    }

    fn slide(&self, mood: &mut Mood, value: &str, spot: Spot, to: f64) -> bool {
        let base = self.base(mood, value);
        match spot {
            Spot::Reel(reel) => {
                let top = f64::from(self.size(reel) - 1);
                let to = if self.loops(reel) { to } else { to.clamp(-0.4, top + 0.4) };
                let before = mood.spin[reel as usize].round();
                mood.spin[reel as usize] = to;
                mood.aim = Some(self.with(reel, base, self.rolled(reel, to)));
                before as i64 != to.round() as i64
            }
            Spot::Rule => {
                let last = f64::from(self.hours.end()) / f64::from(HOUR) * RULE;
                let to = to.clamp(0.0, last);
                mood.rule = to;
                let snap = self.rule_snap();
                let at = ((to / RULE * f64::from(HOUR) / f64::from(snap)).round() as u32 * snap).min(self.hours.end() / snap * snap);
                let news = mood.aim != Some(at);
                mood.aim = Some(at);
                news
            }
            Spot::Dial => false,
        }
    }

    fn rule_snap(&self) -> u32 {
        self.step.unwrap_or(300)
    }

    fn settle(&self, mind: &mut Mind, value: &str, deeds: &mut Deeds<String>) {
        let Some(hold) = mind.clock.hold.clone() else {
            return;
        };
        let base = self.base(&mind.clock, value);
        let mut done = false;
        let at = match hold.spot {
            Spot::Reel(reel) => {
                let now = mind.clock.spin[reel as usize];
                let to = if hold.rolls {
                    now.round()
                } else if hold.moved {
                    (now + (hold.speed * THROW / self.row_size()).clamp(-30.0, 30.0)).round()
                } else {
                    let lift = ((hold.offset.1 - self.row_size() * 2.5) / self.curve()).clamp(-0.95, 0.95);
                    now.round() + (lift.asin().to_degrees() / TURN).round()
                };
                let to = if self.loops(reel) { to } else { to.clamp(0.0, f64::from(self.size(reel) - 1)) };
                mind.clock.was[reel as usize] = now;
                mind.clock.pace = (300.0 + (to - now).abs() * 55.0).min(1300.0) as u32;
                mind.clock.spin[reel as usize] = to;
                self.with(reel, base, self.rolled(reel, to))
            }
            Spot::Rule => {
                let now = mind.clock.rule;
                let to = if hold.rolls {
                    now
                } else if hold.moved {
                    now + (hold.speed * THROW).clamp(-900.0, 900.0)
                } else {
                    hold.offset.0
                };
                mind.clock.pace = (300.0 + (to - now).abs() * 1.2).min(1100.0) as u32;
                self.slide(&mut mind.clock, value, Spot::Rule, to);
                self.base(&mind.clock, value)
            }
            Spot::Dial => {
                done = true;
                base
            }
        };
        mind.clock.hold = None;
        let last = if self.has("seconds") { 2 } else { 1 };
        let ends = done && mind.clock.stage >= last;
        self.land(mind, value, at, ends, deeds);
        if done && mind.clock.stage < last {
            mind.clock.stage += 1;
        }
    }

    fn drag(&self, mind: &mut Mind, value: &str, press: &Press, deeds: &mut Deeds<String>) {
        let Some(mut hold) = mind.clock.hold.clone().filter(|hold| !hold.rolls) else {
            return;
        };
        if press.buttons & 1 == 0 {
            return self.settle(mind, value, deeds);
        }
        let (dx, dy) = (press.page.0 - hold.from.0, press.page.1 - hold.from.1);
        hold.moved |= dx.hypot(dy) > 4.0;
        let news = match hold.spot {
            Spot::Dial => {
                let base = self.base(&mind.clock, value);
                let at = self.pointed(&mind.clock, base, (hold.offset.0 + dx, hold.offset.1 + dy));
                self.point(&mut mind.clock, at)
            }
            spot => {
                let far = if spot == Spot::Rule { dx } else { dy };
                hold.speed = hold.speed * 0.4 + (hold.last - far) * 0.6;
                hold.last = far;
                let size = if spot == Spot::Rule { 1.0 } else { self.row_size() };
                hold.moved && self.slide(&mut mind.clock, value, spot, hold.base - far / size)
            }
        };
        if news {
            deeds.tone = Some(880.0);
        }
        mind.clock.hold = Some(hold);
        let mark = mind.clock.next();
        deeds.later.push((60, Act::Clock(Deed::Calm(mark))));
    }

    fn point(&self, mood: &mut Mood, at: u32) -> bool {
        let news = mood.aim != Some(at);
        mood.aim = Some(at);
        mood.turn = self.turn_at(mood, at);
        news
    }

    fn grip(&self, mind: &mut Mind, value: &str, spot: Spot, press: &Press, deeds: &mut Deeds<String>) {
        self.sync(&mut mind.clock, value);
        let base = match spot {
            Spot::Reel(reel) => mind.clock.spin[reel as usize],
            Spot::Rule => mind.clock.rule,
            Spot::Dial => 0.0,
        };
        mind.live = true;
        mind.clock.note = None;
        mind.clock.pace = 90;
        mind.clock.hold = Some(Hold { spot, from: press.page, offset: press.offset, base, last: 0.0, speed: 0.0, moved: false, rolls: false });
        if spot == Spot::Dial {
            let at = self.base(&mind.clock, value);
            let at = self.pointed(&mind.clock, at, press.offset);
            self.point(&mut mind.clock, at);
        }
        deeds.focus = Some(self.spot_id(spot));
    }

    fn roll(&self, mind: &mut Mind, value: &str, spot: Spot, press: &Press, deeds: &mut Deeds<String>) {
        if mind.clock.hold.as_ref().is_some_and(|hold| !hold.rolls) || press.delta == 0.0 {
            return;
        }
        if mind.clock.hold.is_none() {
            self.sync(&mut mind.clock, value);
            mind.clock.note = None;
            mind.clock.hold = Some(Hold { spot, from: (0.0, 0.0), offset: (0.0, 0.0), base: 0.0, last: 0.0, speed: 0.0, moved: true, rolls: true });
        }
        mind.live = true;
        mind.clock.pace = 160;
        let notch = press.delta.abs() >= 50.0;
        let news = match spot {
            Spot::Reel(reel) => {
                let now = mind.clock.spin[reel as usize];
                let to = if notch { now.round() + press.delta.signum() } else { now + press.delta / self.row_size() };
                self.slide(&mut mind.clock, value, spot, to)
            }
            Spot::Rule => {
                let by = f64::from(self.rule_snap()) / f64::from(HOUR) * RULE;
                let to = mind.clock.rule + if notch { press.delta.signum() * by } else { press.delta };
                self.slide(&mut mind.clock, value, spot, to)
            }
            Spot::Dial => {
                let reel = self.stage(&mind.clock);
                let far = mind.clock.hold.as_ref().map_or(0.0, |hold| hold.last) + if notch { press.delta.signum() * 60.0 } else { press.delta };
                let turns = (far / 60.0).trunc();
                if let Some(hold) = &mut mind.clock.hold {
                    hold.last = far - turns * 60.0;
                }
                let base = self.base(&mind.clock, value);
                let size = self.size(reel) as i32;
                let index = (self.index(reel, base).round() as i32 + turns as i32).rem_euclid(size) as u32;
                turns != 0.0 && self.point(&mut mind.clock, self.with(reel, base, index))
            }
        };
        if news {
            deeds.tone = Some(880.0);
        }
        let mark = mind.clock.next();
        deeds.later.push((SETTLE, Act::Clock(Deed::Settle(mark))));
    }

    fn spot_key(&self, mind: &mut Mind, value: &str, spot: Spot, press: &Press, deeds: &mut Deeds<String>) {
        let reel = match spot {
            Spot::Reel(reel) => reel,
            Spot::Dial => self.stage(&mind.clock),
            Spot::Rule => Reel::Minute,
        };
        let more: i32 = match press.key.as_str() {
            "ArrowUp" => if matches!(spot, Spot::Reel(_)) { -1 } else { 1 },
            "ArrowDown" => if matches!(spot, Spot::Reel(_)) { 1 } else { -1 },
            "ArrowRight" if spot != Spot::Rule && !matches!(spot, Spot::Dial) => return self.beside(reel, true, deeds),
            "ArrowLeft" if spot != Spot::Rule && !matches!(spot, Spot::Dial) => return self.beside(reel, false, deeds),
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            "PageUp" => if matches!(spot, Spot::Reel(_)) { -5 } else { 12 },
            "PageDown" => if matches!(spot, Spot::Reel(_)) { 5 } else { -12 },
            "Enter" if spot == Spot::Dial => {
                mind.clock.stage = (mind.clock.stage + 1) % if self.has("seconds") { 3 } else { 2 };
                return;
            }
            "a" | "A" if self.half() => return self.halve(mind, value, false, deeds),
            "p" | "P" if self.half() => return self.halve(mind, value, true, deeds),
            _ => return,
        };
        mind.clock.pace = 260;
        if spot == Spot::Rule {
            let by = self.step.unwrap_or(60) * more.unsigned_abs();
            return self.step(mind, value, more < 0, by, true, deeds);
        }
        self.sync(&mut mind.clock, value);
        let base = self.base(&mind.clock, value);
        let size = self.size(reel) as i32;
        let from = self.index(reel, base).round() as i32;
        let next = if self.loops(reel) { (from + more).rem_euclid(size) } else { (from + more).clamp(0, size - 1) };
        if let Spot::Reel(reel) = spot {
            mind.clock.spin[reel as usize] += f64::from(if self.loops(reel) { more } else { next - from });
        }
        self.land(mind, value, self.with(reel, base, next as u32), false, deeds);
    }

    fn beside(&self, reel: Reel, on: bool, deeds: &mut Deeds<String>) {
        let reels = self.reels();
        let at = reels.iter().position(|one| *one == reel).unwrap_or_default();
        let next = if on { (at + 1).min(reels.len() - 1) } else { at.saturating_sub(1) };
        deeds.focus = Some(self.spot_id(Spot::Reel(reels[next])));
    }

    fn halve(&self, mind: &mut Mind, value: &str, pm: bool, deeds: &mut Deeds<String>) {
        self.sync(&mut mind.clock, value);
        mind.clock.pace = 320;
        mind.clock.pm = Some(pm);
        if self.panel_face() == "keypad" && (!mind.clock.keys.is_empty() || self.active(&mind.clock, value).is_none()) {
            return;
        }
        let at = match self.active(&mind.clock, value) {
            Some(at) => self.with(Reel::Half, at, u32::from(pm)),
            None => u32::from(pm) * HALF,
        };
        self.land(mind, value, at, false, deeds);
    }

    fn pick(&self, mind: &mut Mind, value: &str, reel: Reel, index: u32, deeds: &mut Deeds<String>) {
        let held = self.active(&mind.clock, value);
        let at = match (held, reel) {
            (Some(at), Reel::Hour) if self.half() => self.with(reel, at, index % 12 + at / HALF * 12),
            (Some(at), _) => self.with(reel, at, index),
            (None, Reel::Hour) if self.half() => index % 12 * HOUR,
            (None, Reel::Hour | Reel::Half) => self.with(reel, 0, index),
            (None, _) if self.duration() => self.with(reel, 0, index),
            (None, _) => self.with(reel, NOON, index),
        };
        let last = self.reels().into_iter().rev().find(|reel| *reel != Reel::Half) == Some(reel);
        self.land(mind, value, at, last, deeds);
    }

    fn pick_key(&self, mind: &mut Mind, value: &str, reel: Reel, index: u32, key: &str, deeds: &mut Deeds<String>) {
        let rows = self.rows(reel);
        let count = rows.len();
        let at = rows.iter().position(|row| *row == index).unwrap_or_default();
        let next = match key {
            "ArrowDown" => (at + 1) % count,
            "ArrowUp" => (at + count - 1) % count,
            "PageDown" => (at + 5).min(count - 1),
            "PageUp" => at.saturating_sub(5),
            "Home" => 0,
            "End" => count - 1,
            "ArrowLeft" | "ArrowRight" => {
                let reels = self.reels();
                let place = reels.iter().position(|one| *one == reel).unwrap_or_default();
                let to = if key == "ArrowRight" { place + 1 } else { place.wrapping_sub(1) };
                if let Some(to) = reels.get(to) {
                    deeds.focus = Some(self.row_id(*to, self.stop(&mind.clock, value, *to)));
                }
                return;
            }
            _ => return,
        };
        deeds.focus = Some(self.row_id(reel, rows[next]));
    }

    pub(super) fn rows(&self, reel: Reel) -> Vec<u32> {
        match reel {
            Reel::Hour if self.half() => std::iter::once(12).chain(1..12).collect(),
            _ => (0..self.size(reel)).collect(),
        }
    }

    pub(super) fn row_on(&self, reel: Reel, index: u32, at: u32) -> bool {
        match reel {
            Reel::Hour if self.half() => at / HOUR % 12 == index % 12,
            _ => self.index(reel, at) == f64::from(index),
        }
    }

    pub(super) fn stop(&self, mood: &Mood, value: &str, reel: Reel) -> u32 {
        let rows = self.rows(reel);
        let held = self.active(mood, value).and_then(|at| rows.iter().copied().find(|index| self.row_on(reel, *index, at)));
        held.or_else(|| rows.iter().copied().find(|index| self.row_open(reel, *index, self.base(mood, value)))).unwrap_or(rows[0])
    }

    pub(super) fn row_open(&self, reel: Reel, index: u32, base: u32) -> bool {
        match reel {
            Reel::Hour => {
                let hour = if self.half() { index % 12 + base / HALF % 2 * 12 } else { index };
                self.hours.any_open(hour * HOUR, HOUR, self.minute_step() * 60)
            }
            Reel::Minute => self.hours.any_open(self.with(reel, base, index) / 60 * 60, 60, if self.has("seconds") { self.second_step() } else { 60 }),
            Reel::Second => self.hours.open(self.with(reel, base, index)),
            Reel::Half => self.hours.any_open(index * HALF, HALF, 300),
        }
    }

    pub(super) fn slots_of(&self) -> Vec<u32> {
        self.hours.slots(self.step.unwrap_or(1800))
    }

    fn slot_key(&self, at: u32, key: &str, deeds: &mut Deeds<String>) {
        let all = self.slots_of();
        let place = all.iter().position(|one| *one == at).unwrap_or_default();
        let (last, wide) = (all.len().saturating_sub(1), if self.has("chips") { 3 } else { 1 });
        let next = match key {
            "ArrowDown" => (place + wide).min(last),
            "ArrowUp" => place.saturating_sub(wide),
            "ArrowRight" => (place + 1).min(last),
            "ArrowLeft" => place.saturating_sub(1),
            "PageDown" => (place + 6).min(last),
            "PageUp" => place.saturating_sub(6),
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        deeds.focus = all.get(next).map(|at| self.slot_id(*at));
    }

    pub(super) fn keys_time(&self, mood: &Mood, value: &str) -> Option<u32> {
        if mood.keys.is_empty() {
            return self.active(mood, value);
        }
        if self.duration() {
            let all: u32 = mood.keys.parse().ok()?;
            return Some((all / 100 * HOUR + all % 100 * 60).min(self.hours.end()));
        }
        let (hour, minute) = keyed(&mood.keys, self.half())?;
        let minutes = minute.unwrap_or_default() * 60;
        if self.half() {
            let at = hour % 12 * HOUR + minutes;
            let pm = mood.pm.unwrap_or_else(|| !self.hours.open(at) && self.hours.open(at + HALF));
            return Some(at + u32::from(pm) * HALF);
        }
        Some(hour * HOUR + minutes)
    }

    fn digit(&self, mind: &mut Mind, value: &str, digit: u32, deeds: &mut Deeds<String>) {
        if mind.clock.keys.len() >= 4 {
            mind.clock.keys.clear();
        }
        if !self.duration() && !can_key(&mind.clock.keys, digit, self.half()) {
            return;
        }
        mind.live = true;
        mind.clock.note = None;
        mind.clock.keys.push_str(&digit.to_string());
        deeds.tone = Some(880.0);
        if !self.duration() && mind.clock.keys.len() == 4 {
            self.keys_set(mind, value, deeds);
        }
    }

    fn keys_set(&self, mind: &mut Mind, value: &str, deeds: &mut Deeds<String>) {
        if mind.clock.keys.is_empty() {
            return;
        }
        if let Some(at) = self.keys_time(&mind.clock, value) {
            mind.clock.aim = None;
            if self.take(mind, value, at, true, true, deeds) {
                mind.clock.keys.clear();
            }
        }
    }

    pub(super) fn segs(&self) -> Vec<(usize, Reel)> {
        let sides = if self.range() { 2 } else { 1 };
        (0..sides).flat_map(|side| self.reels().into_iter().map(move |reel| (side, reel))).collect()
    }

    pub(super) fn bits(&self, mood: &Mood, value: &str) -> Vec<Option<u32>> {
        let times = self.times(value);
        if !mood.bits.is_empty() {
            return mood.bits.clone();
        }
        let one = |(side, reel): (usize, Reel)| times.get(side).copied().flatten().map(|at| self.bit(reel, at));
        self.segs().into_iter().map(one).collect()
    }

    fn bit(&self, reel: Reel, at: u32) -> u32 {
        match reel {
            Reel::Hour if self.half() => if at / HOUR % 12 == 0 { 12 } else { at / HOUR % 12 },
            Reel::Hour => at / HOUR,
            Reel::Minute => at / 60 % 60,
            Reel::Second => at % 60,
            Reel::Half => at / HALF,
        }
    }

    pub(super) fn bit_text(&self, reel: Reel, bit: Option<u32>) -> String {
        match (bit, reel) {
            (None, _) => String::new(),
            (Some(bit), Reel::Half) => self.row(Reel::Half, bit),
            (Some(bit), Reel::Hour) if self.half() || self.duration() => bit.to_string(),
            (Some(bit), _) => format!("{bit:02}"),
        }
    }

    pub(super) fn bit_edge(&self, reel: Reel) -> (u32, u32) {
        match reel {
            Reel::Hour if self.half() => (1, 12),
            Reel::Hour => (0, self.hours.end().min(if self.duration() { u32::MAX } else { DAY - 1 }) / HOUR),
            Reel::Half => (0, 1),
            _ => (0, 59),
        }
    }

    fn bit_set(&self, mind: &mut Mind, value: &str, place: usize, bit: Option<u32>, deeds: &mut Deeds<String>) {
        let mut bits = self.bits(&mind.clock, value);
        let Some(slot) = bits.get_mut(place) else {
            return;
        };
        *slot = bit;
        let per = self.reels().len();
        let all = |bits: &[Option<u32>]| {
            let whole: Vec<u32> = bits.iter().copied().collect::<Option<_>>()?;
            let mut at = 0;
            for (reel, bit) in self.reels().into_iter().zip(whole) {
                at += match reel {
                    Reel::Hour if self.half() => bit % 12 * HOUR,
                    Reel::Hour => bit * HOUR,
                    Reel::Minute => bit * 60,
                    Reel::Second => bit,
                    Reel::Half => bit * HALF,
                };
            }
            Some(at)
        };
        let times: Times = bits.chunks(per).map(all).collect();
        mind.live = true;
        mind.clock.note = None;
        mind.clock.bits = bits.clone();
        if bits.iter().all(Option::is_none) {
            self.commit(mind, value, &times, deeds);
        } else if times.iter().all(Option::is_some) {
            self.put_all(mind, value, times, false, deeds);
        }
    }

    fn seg_go(&self, to: usize, deeds: &mut Deeds<String>) {
        if to < self.segs().len() {
            deeds.focus = Some(self.seg_id(to));
        }
    }

    fn seg_type(&self, mind: &mut Mind, value: &str, place: usize, press: &Press, deeds: &mut Deeds<String>) {
        let Some((_, reel)) = self.segs().get(place).copied() else {
            return;
        };
        let shown = match &mind.clock.raw {
            Some((at, raw)) if *at == place => raw.clone(),
            _ => self.bit_text(reel, self.bits(&mind.clock, value)[place]),
        };
        mind.clock.raw = Some((place, press.value.clone()));
        deeds.later.push((0, Act::Clock(Deed::Tidy)));
        if std::mem::take(&mut mind.clock.skip) {
            return;
        }
        let new = press.value.strip_prefix(shown.as_str()).filter(|new| !new.is_empty()).unwrap_or(&press.value).to_lowercase();
        if reel == Reel::Half {
            let (am, pm) = read::halves(self.tongue);
            let is = |word: &str, short: char| new.contains(short) || word.chars().next().is_some_and(|first| new.contains(first) && word != am);
            let pm = if is(pm, 'p') && pm != am { Some(1) } else { (new.contains('a') || new.contains(am)).then_some(0) };
            if pm.is_some() {
                self.bit_set(mind, value, place, pm, deeds);
            }
            return;
        }
        let (_, most) = self.bit_edge(reel);
        let mut buffer = std::mem::take(&mut mind.clock.buffer);
        for digit in new.chars().filter(char::is_ascii_digit) {
            buffer.push(digit);
            if buffer.parse().map_or(true, |number: u32| number > most) || buffer.len() > 2 {
                buffer = digit.to_string();
            }
        }
        let Ok(number) = buffer.parse::<u32>() else {
            return;
        };
        let full = buffer.len() > 1 || number * 10 > most;
        mind.clock.buffer = if full { String::new() } else { buffer };
        if number > 0 || self.bit_edge(reel).0 == 0 {
            self.bit_set(mind, value, place, Some(number), deeds);
        }
        if full {
            self.seg_go(place + 1, deeds);
        }
    }

    fn seg_key(&self, mind: &mut Mind, value: &str, place: usize, key: &str, deeds: &mut Deeds<String>) {
        let Some((_, reel)) = self.segs().get(place).copied() else {
            return;
        };
        let bits = self.bits(&mind.clock, value);
        let (least, most) = self.bit_edge(reel);
        let by = match reel {
            Reel::Minute => self.minute_step().min(30),
            Reel::Second => self.second_step(),
            _ => 1,
        };
        mind.clock.skip = false;
        let next = |more: i64| {
            let size = i64::from(most - least + 1);
            let start = if reel == Reel::Hour && self.half() { 12 } else if reel == Reel::Hour && !self.duration() { 9 } else { 0 };
            Some(bits[place].map_or(start, |bit| ((i64::from(bit) - i64::from(least) + more).rem_euclid(size) + i64::from(least)) as u32))
        };
        match key {
            "ArrowUp" | "ArrowDown" => {
                mind.clock.buffer.clear();
                let more = if key == "ArrowUp" { i64::from(by) } else { -i64::from(by) };
                self.bit_set(mind, value, place, next(more), deeds);
            }
            "Home" => self.bit_set(mind, value, place, Some(least), deeds),
            "End" => self.bit_set(mind, value, place, Some(most), deeds),
            "ArrowRight" | ":" => self.seg_go(place + 1, deeds),
            "ArrowLeft" => if let Some(to) = place.checked_sub(1) {
                self.seg_go(to, deeds);
            },
            "Backspace" | "Delete" => {
                mind.clock.buffer.clear();
                if bits[place].is_some() {
                    mind.clock.skip = true;
                    self.bit_set(mind, value, place, None, deeds);
                } else if let Some(to) = place.checked_sub(1).filter(|_| key == "Backspace") {
                    self.seg_go(to, deeds);
                }
            }
            _ => {}
        }
    }

    fn opens(&self, mind: &mut Mind, value: &str, deeds: &mut Deeds<String>) {
        let mood = &mut mind.clock;
        mood.draft = None;
        mood.aim = None;
        mood.hold = None;
        mood.note = None;
        mood.side = 0;
        mood.stage = 0;
        mood.keys.clear();
        mood.pm = None;
        self.sync(mood, value);
        if self.panel_face() == "columns" {
            for (wait, reel) in self.reels().into_iter().rev().enumerate() {
                deeds.later.push((wait as u32 * 16, Act::Clock(Deed::Aim(reel))));
            }
        }
        if self.panel_face() == "slots" {
            let all = self.slots_of();
            let at = self.times(value).into_iter().flatten().find(|at| all.contains(at)).or_else(|| all.iter().copied().find(|at| self.hours.open(*at)));
            deeds.focus = at.map(|at| self.slot_id(at));
        }
    }

    pub(super) fn act_on(&self, mind: &mut Mind, value: &str, deed: &Deed, press: &Press, deeds: &mut Deeds<String>) {
        match deed {
            Deed::Open => self.opens(mind, value, deeds),
            Deed::Focus => deeds.focus = Some(self.id.clone()),
            Deed::Side(side) => {
                mind.clock.side = *side;
                mind.clock.stage = 0;
                mind.clock.aim = None;
                mind.clock.keys.clear();
                mind.clock.note = None;
                mind.clock.pace = 420;
            }
            Deed::Stage(stage) => {
                self.sync(&mut mind.clock, value);
                mind.clock.stage = *stage;
                mind.live = true;
            }
            Deed::Grip(spot) => if press.button == 0 {
                self.grip(mind, value, *spot, press, deeds);
            },
            Deed::Move => self.drag(mind, value, press, deeds),
            Deed::Drop => if mind.clock.hold.as_ref().is_some_and(|hold| !hold.rolls) {
                self.settle(mind, value, deeds);
            },
            Deed::Calm(mark) => if *mark == mind.clock.mark {
                if let Some(hold) = &mut mind.clock.hold {
                    hold.speed = 0.0;
                }
            },
            Deed::Roll(spot) => self.roll(mind, value, *spot, press, deeds),
            Deed::Settle(mark) => if *mark == mind.clock.mark && mind.clock.hold.as_ref().is_some_and(|hold| hold.rolls) {
                let stage = mind.clock.stage;
                self.settle(mind, value, deeds);
                mind.clock.stage = stage;
            },
            Deed::SpotKey(spot) => self.spot_key(mind, value, *spot, press, deeds),
            Deed::Pick(reel, index) => self.pick(mind, value, *reel, *index, deeds),
            Deed::PickKey(reel, index) => self.pick_key(mind, value, *reel, *index, &press.key, deeds),
            Deed::Aim(reel) => deeds.focus = Some(self.row_id(*reel, self.stop(&mind.clock, value, *reel))),
            Deed::Slot(at) => if self.many() {
                self.toggle(mind, value, *at, deeds);
            } else {
                self.take(mind, value, *at, true, true, deeds);
            },
            Deed::SlotKey(at) => self.slot_key(*at, &press.key, deeds),
            Deed::Digit(digit) => self.digit(mind, value, *digit, deeds),
            Deed::Back => {
                mind.clock.keys.pop();
                mind.clock.note = None;
            }
            Deed::Half(pm) => self.halve(mind, value, *pm, deeds),
            Deed::Set => if mind.clock.keys.is_empty() && self.active(&mind.clock, value).is_none() {
                self.refuse(mind, "Write a time first".into(), None, true, deeds);
            } else {
                self.keys_set(mind, value, deeds);
            },
            Deed::PadKey => match press.key.as_str() {
                "Backspace" => self.act_on(mind, value, &Deed::Back, press, deeds),
                "a" | "A" if self.half() => self.halve(mind, value, false, deeds),
                "p" | "P" if self.half() => self.halve(mind, value, true, deeds),
                key => if let Ok(digit) = key.parse::<u32>() {
                    deeds.focus = Some(self.set_id());
                    self.digit(mind, value, digit % 10, deeds);
                },
            },
            Deed::Type => {
                mind.clock.text = Some(press.value.clone());
                mind.clock.note = None;
            }
            Deed::TypeKey => match press.key.as_str() {
                "Enter" => self.typed(mind, value, deeds),
                "Escape" => {
                    mind.clock.text = None;
                    mind.clock.note = None;
                }
                "ArrowUp" | "ArrowDown" if !self.range() && !self.many() => {
                    if mind.clock.text.is_some() {
                        self.typed(mind, value, deeds);
                    } else {
                        let by = if press.shift { HOUR } else { self.nudge() };
                        self.step(mind, value, press.key == "ArrowDown", by, false, deeds);
                    }
                }
                _ => {}
            },
            Deed::Leave => self.typed(mind, value, deeds),
            Deed::Seg(place) => self.seg_type(mind, value, *place, press, deeds),
            Deed::SegKey(place) => self.seg_key(mind, value, *place, &press.key, deeds),
            Deed::SegFocus(place) => {
                mind.clock.buffer.clear();
                deeds.ask = Some(Ask::Select(self.seg_id(*place)));
            }
            Deed::Tidy => mind.clock.raw = None,
            Deed::FieldKey => match press.key.as_str() {
                "ArrowRight" | "ArrowLeft" if !self.range() && !self.many() => {
                    let by = if press.shift { HOUR } else { self.nudge() };
                    self.step(mind, value, (press.key == "ArrowLeft") != self.tongue.rtl(), by, false, deeds);
                }
                "Backspace" | "Delete" if self.has("clear") => self.act_on(mind, value, &Deed::Clear, press, deeds),
                _ => {}
            },
            Deed::Push(back) => {
                let mark = mind.clock.next();
                mind.clock.push = mark;
                mind.clock.pushed = false;
                deeds.later.push((WAIT, Act::Clock(Deed::Again(*back, mark))));
            }
            Deed::Again(back, mark) => if *mark == mind.clock.push && *mark > 0 {
                mind.clock.pushed = true;
                self.step(mind, value, *back, self.nudge(), false, deeds);
                deeds.later.push((AGAIN, Act::Clock(Deed::Again(*back, *mark))));
            },
            Deed::Hush => mind.clock.push = 0,
            Deed::Step(back) => {
                mind.clock.push = 0;
                if !std::mem::take(&mut mind.clock.pushed) {
                    self.step(mind, value, *back, self.nudge(), false, deeds);
                }
            }
            Deed::Preset(place) => if let Some(one) = self.presets().0.get(*place) {
                self.sync(&mut mind.clock, value);
                mind.clock.pace = 520;
                mind.clock.keys.clear();
                let held = self.active(&mind.clock, value);
                let times = self.preset(&one.value, held);
                if self.many() {
                    if let Some(at) = times.first().copied().flatten() {
                        self.toggle(mind, value, at, deeds);
                    }
                } else {
                    self.put_all(mind, value, times, true, deeds);
                }
            },
            Deed::Offer(at) => {
                self.sync(&mut mind.clock, value);
                mind.clock.pace = 520;
                mind.clock.keys.clear();
                if self.many() {
                    self.toggle(mind, value, *at, deeds);
                } else {
                    self.take(mind, value, *at, true, true, deeds);
                }
            }
            Deed::Now => if let Some(now) = self.now() {
                self.sync(&mut mind.clock, value);
                mind.clock.pace = 520;
                mind.clock.keys.clear();
                let snap = self.snap();
                self.act_on(mind, value, &Deed::Offer(now / snap * snap), press, deeds);
            },
            Deed::Clear => {
                mind.clock.side = 0;
                mind.clock.stage = 0;
                mind.clock.aim = None;
                mind.clock.keys.clear();
                let none = self.times("");
                self.commit(mind, value, &none, deeds);
                deeds.tone = Some(440.0);
            }
            Deed::Add => {
                let at = self.keys_time(&mind.clock, value).unwrap_or_else(|| self.base(&mind.clock, value));
                mind.clock.keys.clear();
                if !self.times(Kit::held(&mind.clock, value)).contains(&Some(at)) {
                    self.toggle(mind, value, at, deeds);
                }
            }
            Deed::Remove(place) => {
                let mut times = self.times(Kit::held(&mind.clock, value));
                if *place < times.len() {
                    times.remove(*place);
                    self.commit(mind, value, &times, deeds);
                }
            }
            Deed::Apply => {
                self.keys_set(mind, value, deeds);
                if let Some(next) = mind.clock.draft.take() {
                    if next != value {
                        self.send(next, deeds);
                    }
                }
            }
            Deed::Cancel => {
                mind.clock.draft = None;
                mind.clock.aim = None;
                mind.clock.note = None;
            }
        }
    }

    pub(super) fn finishes(&self, mood: &Mood, value: &str, deed: &Deed, last: bool) -> bool {
        if self.has("inline") || self.has("confirm") || self.has("stay") || self.many() || mood.note.is_some() {
            return false;
        }
        let times = self.times(value);
        let whole = !times.is_empty() && times.iter().all(Option::is_some);
        let lists = matches!(self.panel_face(), "slots" | "columns" | "keypad");
        whole && match deed {
            Deed::Pick(reel, _) => last && self.reels().into_iter().rev().find(|reel| *reel != Reel::Half) == Some(*reel),
            Deed::Slot(_) => last,
            Deed::Set | Deed::Digit(_) => last && mood.keys.is_empty(),
            Deed::Now => last && lists,
            Deed::Preset(place) => lists && !self.presets().0.get(*place).is_some_and(|one| self.duration() && one.value.starts_with('+')),
            _ => false,
        }
    }

    pub(super) fn set_id(&self) -> String {
        format!("{}-set", self.id)
    }

    pub(super) fn spot_id(&self, spot: Spot) -> String {
        match spot {
            Spot::Reel(reel) => format!("{}-w{}", self.id, reel as usize),
            Spot::Dial => format!("{}-dial", self.id),
            Spot::Rule => format!("{}-rule", self.id),
        }
    }

    pub(super) fn row_id(&self, reel: Reel, index: u32) -> String {
        format!("{}-c{}-{index}", self.id, reel as usize)
    }

    pub(super) fn slot_id(&self, at: u32) -> String {
        format!("{}-t{at}", self.id)
    }

    pub(super) fn seg_id(&self, place: usize) -> String {
        if place == 0 { self.id.clone() } else { format!("{}-p{place}", self.id) }
    }

    pub(super) fn length_of(&self, times: &[Option<u32>]) -> Option<(u32, bool)> {
        match times {
            [Some(from), Some(to)] if self.range() => Some((far(*from, *to), to <= from)),
            _ => None,
        }
    }
}
