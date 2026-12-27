use std::f64::consts::PI;

use crate::kit::hash;

type Palette = [&'static str; 5];

const PALETTES: [(&str, Palette); 12] = [
    ("violet", ["#1e1038", "#5b2bd9", "#a855f7", "#f0abfc", "#fbbf8f"]),
    ("sky", ["#082f49", "#0b6fb3", "#22b8f0", "#a5f3fc", "#fde68a"]),
    ("orange", ["#431407", "#c2410c", "#fb7a2c", "#fdba74", "#fef3c7"]),
    ("emerald", ["#022c22", "#047857", "#34d399", "#a7f3d0", "#fef08a"]),
    ("rose", ["#4c0519", "#be123c", "#fb5f7f", "#fda4af", "#fed7aa"]),
    ("indigo", ["#1b1a4b", "#4338ca", "#6d7bf7", "#c7d2fe", "#f5b8e0"]),
    ("amber", ["#451a03", "#b45309", "#f5a51b", "#fde08a", "#fecdd3"]),
    ("teal", ["#042f2e", "#0f766e", "#2dd4bf", "#99f6e4", "#fbcfa4"]),
    ("fuchsia", ["#3b0a45", "#a21caf", "#e05cf0", "#f5d0fe", "#a5d8ff"]),
    ("blue", ["#10204f", "#1d4ed8", "#5b9bff", "#bfdbfe", "#fecdd3"]),
    ("lime", ["#1a2e05", "#4d7c0f", "#9bdc2c", "#e3f9a4", "#99f6e4"]),
    ("ink", ["#0c0a09", "#292524", "#57534e", "#d6d3d1", "#fb923c"]),
];

pub const ARTS: [&str; 12] = ["mesh", "waves", "grid", "dots", "rings", "topo", "beams", "noise", "blueprint", "sunrise", "stairs", "orbit"];

struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) % sides.max(1)
    }

    fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.roll((high - low + 1).max(1) as u32) as i32
    }
}

fn wave(base: f64, tall: f64, long: f64, shift: f64) -> String {
    let points: Vec<String> = (0..=20).map(|step| (f64::from(step) * 21.0 - 10.0, base + tall * ((f64::from(step) * 21.0 / long + shift) * PI * 2.0).sin())).map(|(x, y)| format!("{x:.0} {y:.1}")).collect();
    points.join("L")
}

pub fn art(kind: &str, seed: &str, hue: Option<&str>) -> String {
    let kind = kind.trim();
    let kind = if ARTS.contains(&kind) { kind } else { ARTS[0] };
    let mut dice = Dice(hash(&format!("{kind}:{}", seed.trim().to_lowercase())) | 1);
    let own = dice.roll(PALETTES.len() as u32 - 1) as usize;
    let near = hue.map(|hue| match hue {
        "cyan" => "sky",
        "yellow" => "amber",
        "green" => "emerald",
        "purple" => "violet",
        "pink" => "fuchsia",
        "red" => "rose",
        "slate" | "gray" | "zinc" | "neutral" | "stone" => "ink",
        other => other,
    });
    let [deep, mid, bright, light, accent] = near.and_then(|hue| PALETTES.iter().find(|(name, _)| *name == hue)).unwrap_or(&PALETTES[own]).1;
    let ground = |color: &str| format!("<path fill=\"{color}\" d=\"M-60-60h520v345H-60z\"/>");
    let mut body = String::new();
    match kind {
        "mesh" => {
            body += &ground(mid);
            let places = [(40, 30), (350, 40), (320, 210), (60, 200), (200, 110)];
            let turn = dice.roll(5) as usize;
            body += "<g class=\"blur-[34px]\">";
            for (at, color) in [bright, deep, accent, mid, light].into_iter().enumerate() {
                let (x, y) = places[(at + turn) % 5];
                body += &format!("<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{color}\"/>", x + dice.between(-40, 40), y + dice.between(-25, 25), dice.between(90, 150), dice.between(60, 100));
            }
            body += "</g>";
        }
        "waves" => {
            body += &ground(light);
            body += &format!("<circle fill=\"{accent}\" cx=\"{}\" cy=\"{}\" r=\"{}\"/>", dice.between(80, 320), dice.between(52, 74), dice.between(24, 36));
            for (at, color) in [bright, mid, deep].into_iter().enumerate() {
                let line = wave(96.0 + at as f64 * 42.0, f64::from(dice.between(10, 22)), f64::from(dice.between(230, 420)), f64::from(dice.between(0, 90)) / 100.0);
                body += &format!("<path fill=\"{color}\" opacity=\".9\" d=\"M{line}V300H-10z\"/>");
            }
        }
        "grid" => {
            body += &ground(deep);
            let (glow, tall) = (dice.between(90, 320), dice.between(40, 90));
            body += &format!("<ellipse class=\"blur-[40px]\" cx=\"{glow}\" cy=\"{tall}\" rx=\"130\" ry=\"80\" fill=\"{mid}\"/>");
            let lines: String = (0..=16).map(|at| format!("M{} 0V225", at * 25)).chain((0..=9).map(|at| format!("M0 {}H400", at * 25))).collect();
            body += &format!("<path stroke=\"{light}\" stroke-width=\".7\" opacity=\".28\" d=\"{lines}\"/>");
            for _ in 0..9 {
                let (x, y) = (dice.between(0, 15) * 25, dice.between(0, 8) * 25);
                body += &format!("<path fill=\"{}\" opacity=\".{}\" d=\"M{x} {y}h25v25h-25z\"/>", if dice.roll(3) == 0 { accent } else { bright }, dice.between(3, 8));
            }
        }
        "dots" => {
            body += &ground(deep);
            let (cx, cy) = (f64::from(dice.between(80, 320)), f64::from(dice.between(40, 180)));
            for at in 0..273 {
                let (x, y) = (f64::from(at % 21) * 20.0, f64::from(at / 21) * 18.0 + 4.0);
                let near = 1.0 - ((x - cx).hypot(y - cy) / 230.0).min(1.0);
                let size = 0.9 + near * near * 7.2;
                body += &format!("<circle cx=\"{x:.0}\" cy=\"{y:.0}\" r=\"{size:.1}\" fill=\"{}\"/>", if near > 0.72 { accent } else if near > 0.4 { bright } else { mid });
            }
        }
        "rings" => {
            body += &ground(deep);
            let (x, y) = (dice.between(60, 340), dice.between(150, 240));
            for (at, color) in [mid, bright, mid, light, bright, accent].into_iter().enumerate() {
                body += &format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{}\" fill=\"{color}\" opacity=\".{}\"/>", 240 - at * 38, 35 + at * 11);
            }
        }
        "topo" => {
            body += &ground(deep);
            body += &format!("<g stroke=\"{bright}\" stroke-width=\"1.2\" opacity=\".75\">");
            let (x, y) = (f64::from(dice.between(110, 290)), f64::from(dice.between(70, 150)));
            let (a, b) = (f64::from(dice.between(0, 60)) / 10.0, f64::from(dice.between(0, 60)) / 10.0);
            for ring in 1..15 {
                let far = f64::from(ring) * 17.0;
                let points: Vec<String> = (0..48).map(|step| {
                    let turn = f64::from(step) / 48.0 * PI * 2.0;
                    let far = far * (1.0 + 0.16 * (turn * 3.0 + a).sin() + 0.1 * (turn * 2.0 + b + f64::from(ring) * 0.16).cos());
                    format!("{:.0} {:.0}", x + far * 1.35 * turn.cos(), y + far * turn.sin())
                }).collect();
                body += &format!("<path d=\"M{}z\"{}/>", points.join("L"), if ring % 5 == 1 { format!(" stroke=\"{accent}\" stroke-width=\"2\"") } else { String::new() });
            }
            body += "</g>";
        }
        "beams" => {
            body += &ground(deep);
            let from = dice.between(20, 380);
            body += "<g class=\"blur-[9px]\">";
            for (at, color) in [mid, bright, accent, bright, light, mid, bright].into_iter().enumerate() {
                let to = at as i32 * 74 - 40 + dice.between(-18, 18);
                body += &format!("<path fill=\"{color}\" opacity=\".{}\" d=\"M{from}-30L{to} 260h{}z\"/>", dice.between(28, 62), dice.between(24, 62));
            }
            body += "</g>";
        }
        "noise" => {
            body += &ground(mid);
            body += &format!("<g class=\"blur-[40px]\"><ellipse cx=\"{}\" cy=\"40\" rx=\"170\" ry=\"90\" fill=\"{accent}\"/><ellipse cx=\"{}\" cy=\"210\" rx=\"180\" ry=\"90\" fill=\"{deep}\"/></g>", dice.between(40, 360), dice.between(40, 360));
            let mut specks = String::new();
            for _ in 0..620 {
                specks += &format!("M{} {}h1.2", dice.between(0, 400), dice.between(0, 225));
            }
            body += &format!("<path stroke=\"#fff\" stroke-width=\"1.2\" opacity=\".3\" d=\"{specks}\"/>");
        }
        "blueprint" => {
            body += &ground(mid);
            let lines: String = (0..=20).map(|at| format!("M{} 0V225", at * 20)).chain((0..=11).map(|at| format!("M0 {}H400", at * 20))).collect();
            body += &format!("<path stroke=\"#fff\" stroke-width=\".5\" opacity=\".25\" d=\"{lines}\"/>");
            let (x, y, r) = (dice.between(6, 13) * 20, dice.between(4, 6) * 20, dice.between(2, 4) * 20);
            body += &format!("<g stroke=\"#fff\" stroke-width=\"1.6\"><circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\"/><circle cx=\"{x}\" cy=\"{y}\" r=\"{}\" stroke-dasharray=\"5 4\"/><path d=\"M{} {}h{}v{}h-{}zM{} {y}h{}M{x} {}v{}\"/></g>", r / 2, x - r, y - r, r * 2, r * 2, r * 2, x - r - 30, r * 2 + 60, y - r - 30, r * 2 + 60);
            body += &format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"4\" fill=\"{accent}\"/>");
        }
        "sunrise" => {
            body += &ground(mid);
            body += &format!("<ellipse class=\"blur-[30px]\" cx=\"200\" cy=\"150\" rx=\"230\" ry=\"70\" fill=\"{accent}\"/>");
            body += &format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{light}\"/>", dice.between(110, 290), dice.between(95, 125), dice.between(34, 50));
            for (at, color) in [bright, mid, deep].into_iter().enumerate() {
                let line = wave(150.0 + at as f64 * 24.0, f64::from(dice.between(8, 20)), f64::from(dice.between(190, 330)), f64::from(dice.between(0, 90)) / 100.0);
                body += &format!("<path fill=\"{color}\" d=\"M{line}V300H-10z\"/>");
            }
        }
        "stairs" => {
            body += &ground(deep);
            for at in 0..8 {
                let color = [mid, bright, light, accent][(at as usize + dice.roll(2) as usize) % 4];
                let tall = 24 + at * 22 + dice.between(-9, 14);
                body += &format!("<path fill=\"{color}\" d=\"M{} 225v-{tall}h50v{tall}z\"/><path fill=\"#fff\" opacity=\".16\" d=\"M{} 225v-{tall}h9v{tall}z\"/>", at * 50, at * 50);
            }
        }
        _ => {
            body += &ground(deep);
            let (x, y) = (dice.between(150, 250), dice.between(95, 130));
            for ring in 1..6 {
                let (rx, ry) = (ring * 38 + 14, ring * 17 + 8);
                let turn = f64::from(dice.between(0, 628)) / 100.0;
                let (px, py) = (f64::from(rx) * turn.cos(), f64::from(ry) * turn.sin());
                body += &format!("<g transform=\"rotate(-16 {x} {y})\"><ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" stroke=\"{mid}\" stroke-width=\"1.4\"/><circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"{}\" fill=\"{}\"/></g>", f64::from(x) + px, f64::from(y) + py, 3 + ring, [bright, accent, light][(ring % 3) as usize]);
            }
            body += &format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"19\" fill=\"{accent}\"/>");
        }
    }
    format!("<svg viewBox=\"0 0 400 225\" preserveAspectRatio=\"xMidYMid slice\" class=\"size-full!\" fill=\"none\" aria-hidden=\"true\">{body}</svg>")
}
