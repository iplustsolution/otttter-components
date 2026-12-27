use crate::kit::tick::pace::paint::short;
use crate::kit::tick::{part, Part};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dial {
    pub start: f64,
    pub sweep: f64,
    pub wide: f64,
    pub edge: f64,
    pub round: bool,
}

pub fn spot(angle: f64, far: f64) -> (f64, f64) {
    let turn = angle * PI / 180.0;
    (50.0 + far * turn.sin(), 50.0 - far * turn.cos())
}

fn at(angle: f64, far: f64) -> String {
    let (x, y) = spot(angle, far);
    format!("{} {}", short(x), short(y))
}

fn bow(from: f64, to: f64, far: f64) -> String {
    let (large, way) = (u8::from((to - from).abs() > 180.0), u8::from(to > from));
    format!("A{0} {0} 0 {large} {way} {1}", short(far), at(to, far))
}

impl Dial {
    pub fn full(&self) -> bool {
        self.sweep >= 360.0
    }

    pub fn radius(&self) -> f64 {
        50.0 - self.edge - self.wide / 2.0
    }

    pub fn inner(&self) -> f64 {
        50.0 - self.edge - self.wide
    }

    pub fn cap(&self) -> f64 {
        if self.round { (self.wide / 2.0 / self.radius()).clamp(0.0, 1.0).asin() * 180.0 / PI } else { 0.0 }
    }

    pub fn angle(&self, share: f64) -> f64 {
        self.start + self.sweep * share / 100.0
    }

    pub fn line(&self) -> String {
        let far = self.radius();
        format!("M{}{}", at(self.start, far), if self.full() { format!("{}{}", bow(self.start, self.start + 180.0, far), bow(self.start + 180.0, self.start + 360.0, far)) } else { bow(self.start, self.start + self.sweep, far) })
    }

    pub fn band(&self) -> String {
        let ends = if self.round && !self.full() { "round" } else { "butt" };
        format!("<path d=\"{}\" fill=\"none\" stroke=\"#000\" stroke-width=\"{}\" stroke-linecap=\"{ends}\"/>", self.line(), short(self.wide))
    }

    pub fn rim(&self) -> String {
        let (out, low, half) = (50.0 - self.edge - 0.4, self.inner() + 0.4, self.wide / 2.0 - 0.4);
        let end = self.start + self.sweep;
        if self.full() {
            let ring = |far: f64| format!("M{}{}{}", at(0.0, far), bow(0.0, 180.0, far), bow(180.0, 360.0, far));
            return format!("{}{}", ring(out), ring(low));
        }
        let turn = |angle: f64, far: f64| if self.round { format!("A{0} {0} 0 0 1 {1}", short(half), at(angle, far)) } else { format!("L{}", at(angle, far)) };
        format!("M{}{}{}{}{}z", at(self.start, out), bow(self.start, end, out), turn(end, low), bow(end, self.start, low), turn(self.start, out))
    }

    fn block(&self, from: f64, to: f64, bend: f64) -> String {
        let (out, low) = (50.0 - self.edge, self.inner());
        let bend = bend.min((out - low) / 2.0 - 0.05).min((to - from) * PI / 180.0 * low / 2.0 - 0.05).max(0.05);
        let (far, near) = (out - bend, low + bend);
        let lean = |radius: f64| (bend / radius).min(1.0).asin() * 180.0 / PI;
        let (a, b) = (lean(far), lean(near));
        format!(
            "<path d=\"M{}{}L{}{}z\" stroke=\"#000\" stroke-width=\"{}\" stroke-linejoin=\"round\"/>",
            at(from + a, far),
            bow(from + a, to - a, far),
            at(to - b, near),
            bow(to - b, from + b, near),
            short(bend * 2.0)
        )
    }

    pub fn blocks(&self, cuts: &[f64], space: f64, bend: f64) -> String {
        let gap = space / self.radius() * 180.0 / PI;
        let ends = if self.full() { gap / 2.0 } else { 0.0 };
        let last = cuts.len().saturating_sub(1);
        cuts.windows(2)
            .enumerate()
            .map(|(one, cut)| {
                let from = self.angle(cut[0]) + if one == 0 { ends } else { gap / 2.0 };
                let to = self.angle(cut[1]) - if one + 1 == last { ends } else { gap / 2.0 };
                self.block(from, to.max(from + 0.4), bend)
            })
            .collect()
    }

    fn places(&self, count: usize) -> Vec<f64> {
        let parts = if self.full() { count } else { count.max(2) - 1 };
        (0..count).map(|one| self.start + self.sweep * one as f64 / parts as f64).collect()
    }

    pub fn dots(&self, count: usize) -> String {
        let far = self.radius();
        let room = 2.0 * PI * far * self.sweep / 360.0 / count as f64;
        let size = (self.wide / 2.0).min(room * 0.36);
        self.places(count).into_iter().map(|angle| { let (x, y) = spot(angle, far); format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>", short(x), short(y), short(size)) }).collect()
    }

    pub fn ticks(&self, count: usize, every: usize) -> String {
        let far = 50.0 - self.edge;
        let room = 2.0 * PI * far * self.sweep / 360.0 / count as f64;
        let size = (room * 0.42).clamp(0.5, 2.6);
        let ends = if self.round { "round" } else { "butt" };
        let rows: String = self.places(count).into_iter().enumerate().map(|(one, angle)| {
            let long = if every > 0 && one % every != 0 { self.wide * 0.62 } else { self.wide };
            format!("M{}L{}", at(angle, far - size / 2.0), at(angle, far - long + size / 2.0))
        }).collect();
        format!("<path d=\"{rows}\" fill=\"none\" stroke=\"#000\" stroke-width=\"{}\" stroke-linecap=\"{ends}\"/>", short(size))
    }

    pub fn petals(&self, count: usize) -> String {
        let (out, low) = (50.0 - self.edge, self.inner());
        let half = (180.0 / count as f64 * 0.84).min(38.0);
        let step = self.sweep / count as f64;
        (0..count).map(|one| {
            let turn = self.start + step * (one as f64 + 0.5);
            let (belly, tip) = (low + (out - low) * 0.62, out);
            let side = (half * PI / 180.0).sin() * belly;
            format!(
                "<path transform=\"rotate({} 50 50)\" d=\"M50 {}C{} {} {} {} 50 {}C{} {} {} {} 50 {}z\"/>",
                short(turn),
                short(50.0 - low),
                short(50.0 + side * 0.9),
                short(50.0 - low - (out - low) * 0.22),
                short(50.0 + side * 1.35),
                short(50.0 - tip),
                short(50.0 - tip),
                short(50.0 - side * 1.35),
                short(50.0 - tip),
                short(50.0 - side * 0.9),
                short(50.0 - low - (out - low) * 0.22),
                short(50.0 - low)
            )
        }).collect()
    }

    pub fn low(&self) -> f64 {
        let end = self.start + self.sweep;
        let reach = self.radius();
        let ends = [self.start, end].map(|angle| spot(angle, reach).1 + if self.round { self.wide / 2.0 } else { self.wide / 2.0 * (angle * PI / 180.0).cos().abs() });
        let below = (0..=3).any(|turn| { let down = 180.0 + 360.0 * (turn as f64 - 2.0); self.start <= down && down <= end });
        if below { 100.0 } else { (ends[0].max(ends[1]) + self.edge).min(100.0) }
    }
}

pub fn art(shapes: &str) -> String {
    format!("<svg viewBox=\"0 0 100 100\">{shapes}</svg>")
}

pub fn svg<N>(class: &str) -> Part<N> {
    part("svg", class).set("viewBox", "0 0 100 100").set("fill", "none").set("aria-hidden", "true")
}

pub fn squircle(inset: f64) -> String {
    let (low, high) = (inset, 100.0 - inset);
    let soft = (high - low) * 0.09;
    let (near, far) = (low + soft, high - soft);
    let s = short;
    format!(
        "M50 {l}C{f} {l} {h} {n} {h} 50C{h} {f} {f} {h} 50 {h}C{n} {h} {l} {f} {l} 50C{l} {n} {n} {l} 50 {l}z",
        l = s(low),
        h = s(high),
        n = s(near),
        f = s(far)
    )
}

const SLIM: &str = "iljI.,:;'|!\u{b7}\u{2019}";
const WIDE: &str = "mwMW@%\u{20b9}";

pub fn breadth(text: &str) -> f64 {
    text.chars()
        .map(|one| match one {
            '0'..='9' => 0.63,
            ' ' | '\u{a0}' | '\u{202f}' => 0.28,
            _ if SLIM.contains(one) => 0.3,
            _ if WIDE.contains(one) => 0.92,
            _ if one.is_ascii_uppercase() => 0.7,
            _ if one.is_ascii() => 0.58,
            _ if one as u32 > 0x2e80 => 1.05,
            _ => 0.64,
        })
        .sum()
}

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub wide: f64,
    pub scale: f64,
    pub least: f64,
    pub tall: f64,
}

pub fn fit(rows: &[Row], radius: f64, floor: Option<f64>, most: f64) -> f64 {
    let sits = |size: f64| {
        let sizes: Vec<f64> = rows.iter().map(|row| (row.scale * size).max(row.least)).collect();
        let whole: f64 = rows.iter().zip(&sizes).map(|(row, one)| row.tall * one).sum();
        let mut top = match floor {
            Some(floor) => floor - whole,
            None => -whole / 2.0,
        };
        rows.iter().zip(&sizes).all(|(row, one)| {
            let (from, to) = (top + row.tall * one * 0.16, top + row.tall * one * 0.84);
            top += row.tall * one;
            let high = if floor.is_some() { from.min(0.0).abs() } else { from.abs().max(to.abs()) };
            high < radius && row.wide * one / 2.0 <= (radius * radius - high * high).sqrt()
        })
    };
    let mut size = most;
    while size > 4.0 && !sits(size) {
        size -= 0.25;
    }
    size
}

pub fn steps(low: f64, high: f64, about: f64) -> Vec<f64> {
    let span = high - low;
    if !(span > 0.0 && span.is_finite()) {
        return Vec::new();
    }
    let rough = span / about.clamp(2.0, 20.0);
    let ten = 10f64.powf(rough.log10().floor());
    let whole = |step: f64| { let count = span / step; (count - count.round()).abs() < 1e-6 && count >= 3.0 && count <= about };
    let nice = [1.0, 2.0, 5.0, 10.0, 2.5, 4.0, 3.0, 6.0].map(|one| one * ten);
    let step = nice.into_iter().find(|step| whole(*step)).or_else(|| [1.0, 2.0, 2.5, 5.0, 10.0].map(|one| one * ten).into_iter().find(|step| *step >= rough * 0.999)).unwrap_or(10.0 * ten);
    let first = (low / step).ceil() as i64;
    let last = (high / step + 1e-6).floor() as i64;
    let mut all: Vec<f64> = (first..=last).map(|one| one as f64 * step).collect();
    if all.first().is_some_and(|one| (*one - low).abs() > step * 1e-6) {
        all.insert(0, low);
    }
    all
}
