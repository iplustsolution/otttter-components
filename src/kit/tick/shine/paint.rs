use crate::kit::color::math::Rgba;

pub type Stop = (f64, f64, f64);

pub struct Preset {
    pub name: &'static str,
    pub metal: bool,
    pub angle: f64,
    pub stops: &'static [Stop],
}

const fn hues(name: &'static str, stops: &'static [Stop]) -> Preset {
    Preset { name, metal: false, angle: 90.0, stops }
}

const fn metal(name: &'static str, angle: f64, stops: &'static [Stop]) -> Preset {
    Preset { name, metal: true, angle, stops }
}

pub const PRESETS: [Preset; 42] = [
    hues("sunset", &[(0.72, 0.19, 50.0), (0.65, 0.24, 5.0), (0.57, 0.25, 305.0)]),
    hues("ocean", &[(0.76, 0.14, 225.0), (0.63, 0.19, 255.0), (0.53, 0.24, 282.0)]),
    hues("forest", &[(0.8, 0.19, 130.0), (0.69, 0.17, 155.0), (0.6, 0.11, 188.0)]),
    hues("candy", &[(0.7, 0.21, 358.0), (0.66, 0.27, 325.0), (0.61, 0.23, 295.0)]),
    hues("fire", &[(0.87, 0.17, 88.0), (0.71, 0.2, 45.0), (0.59, 0.24, 25.0)]),
    hues("aurora", &[(0.8, 0.17, 162.0), (0.72, 0.14, 215.0), (0.62, 0.23, 300.0)]),
    hues("sunrise", &[(0.62, 0.23, 8.0), (0.73, 0.19, 45.0), (0.86, 0.16, 85.0)]),
    hues("dawn", &[(0.66, 0.17, 285.0), (0.72, 0.18, 350.0), (0.81, 0.14, 60.0)]),
    hues("dusk", &[(0.55, 0.2, 280.0), (0.6, 0.23, 330.0), (0.7, 0.19, 38.0)]),
    hues("midnight", &[(0.52, 0.2, 262.0), (0.55, 0.23, 290.0), (0.62, 0.22, 322.0)]),
    hues("galaxy", &[(0.55, 0.22, 275.0), (0.6, 0.26, 315.0), (0.69, 0.21, 358.0), (0.78, 0.16, 55.0)]),
    hues("neon", &[(0.72, 0.28, 342.0), (0.65, 0.28, 303.0), (0.8, 0.16, 210.0)]),
    hues("cyber", &[(0.84, 0.15, 195.0), (0.66, 0.24, 295.0), (0.68, 0.27, 350.0)]),
    hues("electric", &[(0.6, 0.25, 266.0), (0.7, 0.18, 235.0), (0.82, 0.15, 192.0)]),
    hues("acid", &[(0.9, 0.22, 125.0), (0.82, 0.19, 158.0), (0.76, 0.14, 200.0)]),
    hues("ice", &[(0.86, 0.09, 205.0), (0.75, 0.13, 232.0), (0.66, 0.15, 262.0)]),
    hues("mint", &[(0.86, 0.14, 165.0), (0.74, 0.13, 190.0)]),
    hues("lagoon", &[(0.82, 0.14, 180.0), (0.72, 0.15, 215.0), (0.6, 0.18, 250.0)]),
    hues("tropic", &[(0.78, 0.17, 170.0), (0.84, 0.18, 125.0), (0.76, 0.18, 62.0)]),
    hues("citrus", &[(0.86, 0.2, 122.0), (0.84, 0.17, 85.0), (0.72, 0.19, 48.0)]),
    hues("peach", &[(0.81, 0.13, 55.0), (0.73, 0.17, 18.0)]),
    hues("flamingo", &[(0.68, 0.22, 2.0), (0.76, 0.17, 42.0)]),
    hues("blush", &[(0.8, 0.12, 12.0), (0.7, 0.19, 348.0), (0.64, 0.18, 315.0)]),
    hues("lavender", &[(0.76, 0.14, 305.0), (0.65, 0.17, 278.0)]),
    hues("berry", &[(0.6, 0.23, 5.0), (0.53, 0.24, 328.0), (0.5, 0.22, 298.0)]),
    hues("grape", &[(0.64, 0.24, 318.0), (0.52, 0.24, 286.0)]),
    hues("horizon", &[(0.6, 0.23, 285.0), (0.67, 0.23, 340.0), (0.76, 0.17, 52.0)]),
    hues("lava", &[(0.5, 0.19, 22.0), (0.64, 0.23, 32.0), (0.82, 0.17, 78.0)]),
    hues("autumn", &[(0.57, 0.19, 28.0), (0.7, 0.17, 60.0), (0.62, 0.13, 112.0)]),
    hues("moss", &[(0.72, 0.15, 122.0), (0.55, 0.12, 152.0)]),
    hues("graphite", &[(0.42, 0.012, 260.0), (0.7, 0.015, 260.0), (0.48, 0.012, 260.0)]),
    hues("rainbow", &[(0.65, 0.23, 20.0), (0.74, 0.18, 55.0), (0.82, 0.19, 128.0), (0.75, 0.14, 190.0), (0.62, 0.2, 258.0), (0.62, 0.25, 302.0), (0.66, 0.25, 350.0)]),
    metal("holo", 100.0, &[(0.78, 0.15, 335.0), (0.83, 0.12, 275.0), (0.88, 0.11, 215.0), (0.92, 0.13, 165.0), (0.9, 0.13, 105.0), (0.83, 0.14, 35.0), (0.78, 0.15, 335.0)]),
    metal("gold", 100.0, &[(0.52, 0.1, 72.0), (0.8, 0.15, 84.0), (0.62, 0.13, 74.0), (0.97, 0.09, 98.0), (0.68, 0.14, 80.0), (0.54, 0.11, 70.0), (0.84, 0.14, 88.0)]),
    metal("silver", 100.0, &[(0.55, 0.012, 255.0), (0.88, 0.006, 255.0), (0.62, 0.014, 255.0), (0.98, 0.002, 255.0), (0.7, 0.012, 255.0), (0.56, 0.012, 255.0), (0.9, 0.006, 255.0)]),
    metal("platinum", 100.0, &[(0.66, 0.012, 95.0), (0.93, 0.008, 95.0), (0.74, 0.012, 95.0), (0.98, 0.004, 95.0), (0.72, 0.012, 95.0)]),
    metal("chrome", 180.0, &[(0.97, 0.01, 240.0), (0.8, 0.05, 240.0), (0.55, 0.07, 250.0), (0.98, 0.01, 240.0), (0.75, 0.03, 60.0), (0.9, 0.02, 80.0)]),
    metal("steel", 180.0, &[(0.86, 0.02, 250.0), (0.56, 0.035, 250.0), (0.92, 0.01, 250.0), (0.6, 0.03, 250.0)]),
    metal("bronze", 100.0, &[(0.48, 0.09, 55.0), (0.76, 0.12, 65.0), (0.55, 0.11, 55.0), (0.86, 0.09, 75.0), (0.58, 0.11, 58.0), (0.48, 0.09, 52.0)]),
    metal("copper", 100.0, &[(0.5, 0.12, 38.0), (0.77, 0.13, 48.0), (0.58, 0.14, 40.0), (0.88, 0.08, 55.0), (0.6, 0.14, 42.0), (0.5, 0.12, 36.0)]),
    metal("rosegold", 100.0, &[(0.6, 0.09, 20.0), (0.85, 0.07, 28.0), (0.68, 0.1, 22.0), (0.93, 0.04, 35.0), (0.72, 0.1, 24.0), (0.6, 0.09, 18.0)]),
    metal("foil", 115.0, &[(0.7, 0.16, 300.0), (0.92, 0.07, 280.0), (0.76, 0.14, 230.0), (0.95, 0.06, 190.0), (0.74, 0.15, 340.0), (0.94, 0.06, 20.0)]),
];

pub fn preset(name: &str) -> Option<&'static Preset> {
    let name = name.trim();
    PRESETS.iter().find(|preset| preset.name.eq_ignore_ascii_case(name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    Light,
    Dark,
}

impl Paper {
    pub fn color(self) -> Rgba {
        match self {
            Paper::Light => Rgba::new(1.0, 1.0, 1.0),
            Paper::Dark => Rgba::new(28.0 / 255.0, 25.0 / 255.0, 23.0 / 255.0),
        }
    }
}

pub const NEAR: f64 = 4.9;
pub const LARGE: f64 = 3.3;

fn turned(from: f64, to: f64, h: f64) -> f64 {
    if (60.0..118.0).contains(&h) && to < from {
        h - (h - 48.0) * ((from - to) * 2.2).clamp(0.0, 0.9)
    } else {
        h
    }
}

fn made((l, c, h): Stop, light: f64) -> Rgba {
    Rgba::from_oklch(light, c, turned(l, light, h))
}

pub fn readable(stop: Stop, paper: Paper, want: f64) -> Rgba {
    let under = paper.color();
    let good = |light: f64| made(stop, light).contrast(under) >= want;
    if good(stop.0) {
        return made(stop, stop.0);
    }
    let (mut bad, mut fine) = (stop.0, if paper == Paper::Light { 0.0 } else { 1.0 });
    for _ in 0..12 {
        let middle = (bad + fine) / 2.0;
        if good(middle) {
            fine = middle;
        } else {
            bad = middle;
        }
    }
    made(stop, fine)
}

fn edge(paper: Paper, want: f64) -> f64 {
    readable((if paper == Paper::Light { 1.0 } else { 0.0 }, 0.0, 0.0), paper, want).oklch().0
}

fn pressed(stops: &[Stop], paper: Paper, want: f64) -> Vec<Stop> {
    let (low, high) = stops.iter().fold((1.0f64, 0.0f64), |(low, high), stop| (low.min(stop.0), high.max(stop.0)));
    let edge = edge(paper, want);
    let (floor, roof) = if paper == Paper::Light { (edge - 0.3, edge + 0.02) } else { (edge, 0.98) };
    let far = (high - low).max(0.01);
    stops.iter().map(|(l, c, h)| (floor + (l - low) / far * (roof - floor), *c, *h)).collect()
}

fn between(one: Stop, two: Stop, far: f64) -> Stop {
    let part = |a: f64, b: f64| a + (b - a) * far;
    let turn = (two.2 - one.2 + 540.0).rem_euclid(360.0) - 180.0;
    (part(one.0, two.0), part(one.1, two.1), (one.2 + turn * far).rem_euclid(360.0))
}

pub fn spread(stops: &[Stop], count: usize) -> Vec<Stop> {
    let last = stops.len().saturating_sub(1);
    (0..count)
        .filter_map(|at| {
            let place = at as f64 / count.saturating_sub(1).max(1) as f64 * last as f64;
            let from = (place.floor() as usize).min(last.saturating_sub(1));
            Some(between(*stops.get(from)?, *stops.get(from + 1).or_else(|| stops.get(from))?, place - from as f64))
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub stops: Vec<Stop>,
    pub metal: bool,
    pub raw: bool,
    pub want: f64,
}

impl Paint {
    pub fn fitted(&self, paper: Paper, count: usize) -> Vec<Rgba> {
        let pressed = if self.metal && !self.raw { pressed(&self.stops, paper, self.want) } else { self.stops.clone() };
        spread(&pressed, count).into_iter().map(|stop| if self.raw { Rgba::from_oklch(stop.0, stop.1, stop.2) } else { readable(stop, paper, self.want) }).collect()
    }

    pub fn smooth(&self, paper: Paper) -> Vec<Rgba> {
        let gaps = self.stops.len().saturating_sub(1).max(1);
        let each = match gaps {
            1 => 4,
            2 => 3,
            _ => 1,
        };
        self.fitted(paper, gaps * each + 1)
    }
}

pub fn hexes(colors: &[Rgba]) -> String {
    colors.iter().map(|color| color.hex()).collect::<Vec<_>>().join(",")
}
