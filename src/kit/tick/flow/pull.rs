const SLIP: f64 = 5.0;
const THROW: f64 = 14.0;
const FAR: f64 = 1600.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pull {
    at: f64,
    from: Option<(f64, f64)>,
    last: f64,
    step: f64,
    moved: bool,
    stamp: u32,
}

impl Pull {
    pub fn at(&self) -> f64 {
        self.at
    }

    pub fn pressed(&self) -> bool {
        self.from.is_some()
    }

    pub fn pulled(&self) -> bool {
        self.pressed() && self.moved
    }

    pub fn stamp(&self) -> u32 {
        self.stamp
    }

    pub fn press(&mut self, place: f64) {
        *self = Pull { at: self.at, from: Some((place, self.at)), last: place, stamp: self.stamp.wrapping_add(1), ..Pull::default() };
    }

    pub fn follow(&mut self, place: f64) {
        let Some((start, home)) = self.from else { return };
        self.stamp = self.stamp.wrapping_add(1);
        self.moved |= (place - start).abs() > SLIP;
        if self.moved {
            self.step = (place - self.last) * 0.7 + self.step * 0.3;
            self.at = home + place - start;
        }
        self.last = place;
    }

    pub fn rest(&mut self) {
        self.step = 0.0;
    }

    pub fn release(&mut self) {
        if self.from.take().is_some() && self.moved {
            self.at += (self.step * THROW).clamp(-FAR, FAR);
        }
        self.moved = false;
        self.step = 0.0;
        self.stamp = self.stamp.wrapping_add(1);
    }

    pub fn nudge(&mut self, by: f64) {
        self.at += by;
    }
}
