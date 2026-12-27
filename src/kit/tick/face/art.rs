use crate::kit::hash;

type Palette = [&'static str; 5];

const PALETTES: [Palette; 12] = [
    ["#2b1055", "#7b2ff7", "#f107a3", "#ffb86b", "#ffe6c7"],
    ["#0b3d5c", "#0e7fa8", "#2fd3c7", "#b8f2e6", "#ffd166"],
    ["#5b1a18", "#d7263d", "#ff7a3d", "#ffc857", "#fff1cf"],
    ["#123c2c", "#1f8a5b", "#7bd389", "#d8f3a2", "#ffe27a"],
    ["#1b1f5e", "#3d5af1", "#22b8ff", "#a5e8ff", "#ffd6f3"],
    ["#4a1242", "#b5179e", "#ff5d8f", "#ffb3c6", "#ffe5b4"],
    ["#3a2313", "#a85d2a", "#e8a15a", "#f7d9a8", "#8fd0c7"],
    ["#0f2a43", "#345995", "#fb6f92", "#ffc2b4", "#fff0dc"],
    ["#21104a", "#5b34c9", "#9d7bff", "#c9f0ff", "#ffd27d"],
    ["#083d3b", "#0f9b8e", "#5eead4", "#fef3b0", "#ff8a5b"],
    ["#40240b", "#d97706", "#ffcf33", "#fff3b8", "#ff6f61"],
    ["#252a63", "#5f74f0", "#8fc1ff", "#e2ecff", "#ff9ebb"],
];

pub const ARTS: [&str; 14] = ["beam", "marble", "pixel", "rings", "bauhaus", "sunset", "mesh", "glyph", "planet", "orb", "waves", "animal", "otter", "bot"];
const ANIMALS: [&str; 10] = ["otter", "cat", "fox", "bear", "panda", "rabbit", "koala", "owl", "frog", "penguin"];
const INK: &str = "#26201d";

struct Dice(u32);

impl Dice {
    fn new(seed: &str, salt: &str) -> Dice {
        Dice(hash(&format!("{salt}:{}", seed.trim().to_lowercase())) | 1)
    }

    fn roll(&mut self, sides: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) % sides.max(1)
    }

    fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.roll((high - low + 1).max(1) as u32) as i32
    }

    fn one<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.roll(all.len() as u32) as usize]
    }

    fn coin(&mut self) -> bool {
        self.roll(2) == 0
    }
}

fn channels(hex: &str) -> [f64; 3] {
    [1, 3, 5].map(|at| hex.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).map_or(0.0, f64::from))
}

pub fn mix(from: &str, to: &str, share: f64) -> String {
    let (from, to) = (channels(from), channels(to));
    let [red, green, blue] = [0, 1, 2].map(|at| (from[at] + (to[at] - from[at]) * share).round() as u8);
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn known(kind: &str) -> bool {
    ARTS.contains(&kind) || ANIMALS.contains(&kind)
}

pub fn art(kind: &str, seed: &str) -> String {
    let kind = Some(kind.trim()).filter(|kind| known(kind)).unwrap_or("beam");
    let mut dice = Dice::new(seed, if ANIMALS.contains(&kind) { "animal" } else { kind });
    let palette = dice.one(&PALETTES);
    match kind {
        "marble" => marble(&mut dice, palette),
        "pixel" => pixel(&mut dice, palette),
        "rings" => rings(&mut dice, palette),
        "bauhaus" => bauhaus(&mut dice, palette),
        "sunset" => sunset(&mut dice, palette),
        "mesh" => mesh(&mut dice, palette, false),
        "orb" => mesh(&mut dice, palette, true),
        "glyph" => glyph(&mut dice, palette),
        "planet" => planet(&mut dice, palette),
        "waves" => waves(&mut dice, palette),
        "bot" => bot(&mut dice, palette),
        "animal" => {
            let animal = dice.one(&ANIMALS);
            creature(animal, &mut dice, palette)
        }
        animal if ANIMALS.contains(&animal) => creature(animal, &mut dice, palette),
        _ => beam(&mut dice, palette),
    }
}

fn sheet(body: &str) -> String {
    layer("", body)
}

fn layer(class: &str, body: &str) -> String {
    let gap = if class.is_empty() { "" } else { " " };
    format!("<svg viewBox=\"0 0 100 100\" class=\"absolute inset-0 size-full!{gap}{class}\" fill=\"none\" aria-hidden=\"true\">{body}</svg>")
}

fn ground(color: &str) -> String {
    format!("<path fill=\"{color}\" d=\"M-60-60h220v220H-60z\"/>")
}

fn disc(x: i32, y: i32, radius: i32, color: &str) -> String {
    format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\" fill=\"{color}\"/>")
}

fn mesh(dice: &mut Dice, palette: Palette, orb: bool) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let mut body = ground(mid);
    let places = [(12, 14), (88, 20), (82, 90), (14, 84), (50, 46)];
    let turn = dice.roll(5) as usize;
    for (at, color) in [bright, deep, accent, mid, light].into_iter().enumerate() {
        let (x, y) = places[(at + turn) % 5];
        body += &disc(x + dice.between(-14, 14), y + dice.between(-14, 14), if at == 4 { 20 } else { dice.between(30, 44) }, color);
    }
    let soft = layer("scale-[1.3] blur-[.6em]", &body);
    let shine = if orb {
        layer("bg-[radial-gradient(60%_45%_at_35%_18%,rgb(255_255_255/.85),transparent_70%),radial-gradient(75%_75%_at_50%_45%,transparent_60%,rgb(255_255_255/.35)_88%,rgb(0_0_0/.25)_100%)]", "")
    } else {
        layer("bg-[radial-gradient(90%_70%_at_25%_10%,rgb(255_255_255/.35),transparent_65%)]", "")
    };
    soft + &shine
}

fn marble(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let mut body = ground(mid);
    let turn = dice.between(0, 359);
    body += &format!("<g transform=\"rotate({turn} 50 50)\"><path fill=\"{deep}\" d=\"M-30 20C10-10 40 40 70 10S120 0 140 30V-60H-30Z\"/><path fill=\"{bright}\" d=\"M-30 60C0 40 30 80 60 55S110 50 140 80V20C110 10 90 40 60 30S10 10-30 40Z\"/><path fill=\"{accent}\" d=\"M-30 96C10 70 40 110 70 84S120 90 140 100V160H-30Z\"/></g>");
    let mut veins = String::new();
    for step in 0..6 {
        let (y, bend) = (step * 19 - 6, dice.between(8, 22));
        veins += &format!("<path d=\"M-20 {}C15 {} 30 {} 55 {}S100 {} 125 {}\"/>", y, y - bend, y + bend, y + 4, y - bend, y + 8);
    }
    let lines = format!("<g transform=\"rotate({turn} 50 50)\" stroke=\"{light}\" stroke-width=\"1.5\" stroke-linecap=\"round\" opacity=\".55\">{veins}</g>");
    layer("scale-[1.2] blur-[.28em]", &body) + &layer("", &lines)
}

fn pixel(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, _] = palette;
    let dark = dice.coin();
    let (back, body, second) = if dark { (deep, bright, light) } else { (light, mid, deep) };
    let (mut first, mut other) = (String::new(), String::new());
    for row in 0..8 {
        for column in 0..4 {
            let heart = column >= 2 && (2..6).contains(&row);
            let roll = dice.roll(10);
            let on = if heart { roll < 8 } else { roll < 4 };
            if !on {
                continue;
            }
            let out = if dice.roll(5) == 0 { &mut other } else { &mut first };
            for x in [column, 7 - column] {
                out.push_str(&format!("M{} {}h8.6v8.6h-8.6z", 16 + x * 17 / 2, 16 + row * 17 / 2));
            }
        }
    }
    sheet(&format!("{}<g shape-rendering=\"crispEdges\"><path fill=\"{body}\" d=\"{first}\"/><path fill=\"{second}\" d=\"{other}\"/><path fill=\"{back}\" d=\"M33 41.5h8.5v8.5H33zM58.5 41.5H67v8.5h-8.5z\"/></g>", ground(back)))
}

fn rings(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let colors = [mid, bright, deep, light, accent];
    let start = dice.roll(5) as usize;
    let mut body = ground(colors[start]);
    for (at, radius) in [46, 37, 28, 19].into_iter().enumerate() {
        let turn = dice.one(&[0, 45, 90, 135, 180, 225, 270, 315]);
        let (one, two) = (colors[(start + at + 1) % 5], colors[(start + at + 3) % 5]);
        body += &format!("<g transform=\"rotate({turn} 50 50)\"><path fill=\"{one}\" d=\"M{0} 50a{radius} {radius} 0 0 1 {1} 0z\"/><path fill=\"{two}\" d=\"M{0} 50a{radius} {radius} 0 0 0 {1} 0z\"/></g>", 50 - radius, radius * 2);
    }
    body += &disc(50, 50, 9, colors[(start + 4) % 5]);
    sheet(&body)
}

fn bauhaus(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let colors = [deep, light, bright, mid, accent];
    let shift = dice.roll(5) as usize;
    let mut body = String::new();
    for (cell, (x, y)) in [(0, 0), (50, 0), (0, 50), (50, 50)].into_iter().enumerate() {
        let back = colors[(cell + shift) % 5];
        let front = colors[(cell + shift + 1 + dice.roll(2) as usize) % 5];
        let extra = colors[(cell + shift + 3) % 5];
        let turn = dice.roll(4) * 90;
        let shape = match dice.roll(8) {
            0 => format!("<path fill=\"{front}\" d=\"M0 0h50A50 50 0 0 1 0 50z\"/>"),
            1 => format!("<path fill=\"{front}\" d=\"M0 0h50A50 50 0 0 1 0 50z\"/><path fill=\"{extra}\" d=\"M0 0h27A27 27 0 0 1 0 27z\"/>"),
            2 => format!("<path fill=\"{front}\" d=\"M0 25a25 25 0 0 1 50 0z\"/><path fill=\"{extra}\" d=\"M0 50a25 25 0 0 1 50 0z\"/>"),
            3 => format!("<circle cx=\"25\" cy=\"25\" r=\"17\" fill=\"{front}\"/><circle cx=\"25\" cy=\"25\" r=\"7\" fill=\"{extra}\"/>"),
            4 => format!("<path fill=\"{front}\" d=\"M0 0h50L0 50z\"/>"),
            5 => format!("<path fill=\"{front}\" d=\"M0 0h50v12.5H0zM0 25h50v12.5H0z\"/>"),
            6 => format!("<path fill=\"{front}\" d=\"M25 0a25 25 0 0 0 25 25 25 25 0 0 0-25 25A25 25 0 0 0 0 25 25 25 0 0 0 25 0z\"/>"),
            _ => format!("<path fill=\"{front}\" d=\"M0 25A25 25 0 0 1 25 0h25v25a25 25 0 0 1-25 25H0z\"/>"),
        };
        body += &format!("<g transform=\"translate({x} {y})\"><path fill=\"{back}\" d=\"M0 0h50.4v50.4H0z\"/><g transform=\"rotate({turn} 25 25)\">{shape}</g></g>");
    }
    sheet(&body)
}

fn sunset(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let stops = [deep, mid, bright, light];
    let mut body = String::new();
    for band in 0..18 {
        let place = f64::from(band) / 17.0 * 3.0;
        let at = (place as usize).min(2);
        body += &format!("<path fill=\"{}\" d=\"M0 {1}h100v6H0z\"/>", mix(stops[at], stops[at + 1], place - at as f64), f64::from(band) * 4.0);
    }
    let (x, y) = (dice.between(28, 72), dice.between(36, 50));
    for (radius, light_of) in [(30, ".16"), (23, ".24"), (17, "1")] {
        body += &format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\" fill=\"{accent}\" opacity=\"{light_of}\"/>");
    }
    for _ in 0..5 {
        body += &format!("<circle cx=\"{}\" cy=\"{}\" r=\".9\" fill=\"#fff\" opacity=\".8\"/>", dice.between(8, 92), dice.between(6, 24));
    }
    if dice.coin() {
        let (far, near) = (mix(mid, bright, 0.35), mix(deep, mid, 0.55));
        let (one, two) = (dice.between(-10, 10), dice.between(-8, 8));
        body += &format!(
            "<path fill=\"{far}\" d=\"M0 {0}L{1} {2} 44 68 {3} {4} 100 {5}V100H0z\"/><path fill=\"{near}\" d=\"M0 76Q{6} 60 48 74T100 70V100H0z\"/><path fill=\"{deep}\" d=\"M0 88Q30 76 58 87T100 84V100H0z\"/>",
            64 + two, 24 + one, 48 + two, 70 + one, 46 - two, 62, 24 + one
        );
    } else {
        let sea = mix(deep, mid, 0.7);
        body += &format!("<path fill=\"{sea}\" d=\"M0 62h100v38H0z\"/>");
        for step in 0..5 {
            let half = 19 - step * 3;
            body += &format!("<path stroke=\"{accent}\" stroke-width=\"2.6\" stroke-linecap=\"round\" opacity=\".{}\" d=\"M{} {}h{}\"/>", 9 - step, x - half + dice.between(-4, 4), 67 + step * 7, half * 2);
        }
    }
    sheet(&body)
}

fn waves(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let mut body = ground(light);
    body += &disc(dice.between(26, 74), dice.between(18, 30), 11, accent);
    for (at, share) in [0.0, 0.34, 0.67, 1.0].into_iter().enumerate() {
        let y = 34 + at as i32 * 17;
        let (left, right) = (dice.between(-4, 24), dice.between(8, 22));
        let color = if share < 0.5 { mix(bright, mid, share * 2.0) } else { mix(mid, deep, share * 2.0 - 1.0) };
        body += &format!("<path fill=\"{color}\" d=\"M-5 {}C{} {} {} {} 52 {}S86 {} 105 {}V105H-5z\"/>", y + 8, left, y - right, 26 + left / 2, y + right, y + 4, y - right, y);
    }
    sheet(&body)
}

fn glyph(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, _] = palette;
    let mut body = ground(mid) + &format!("<path fill=\"{bright}\" opacity=\".55\" d=\"M-10-10h120L-10 110z\"/><path fill=\"{deep}\" opacity=\".35\" d=\"M110 40V110H40z\"/>");
    let nodes = [(29, 27), (29, 50), (29, 73), (50, 27), (50, 50), (50, 73)];
    let links = [(0, 1), (1, 2), (0, 3), (2, 5), (1, 4), (0, 4), (2, 4), (3, 4), (4, 5), (1, 3), (1, 5)];
    let (mut path, mut drawn) = (String::new(), 0);
    let start = dice.roll(11) as usize;
    let step = dice.one(&[2, 3, 4, 5]);
    for turn in 0..11 {
        let (from, to) = links[(start + turn * step) % 11];
        let ((ax, ay), (bx, by)) = (nodes[from], nodes[to]);
        path += &format!("M{ax} {ay}L{bx} {by}M{} {ay}L{} {by}", 100 - ax, 100 - bx);
        drawn += if from >= 3 && to >= 3 { 1 } else { 2 };
        if drawn >= 7 {
            break;
        }
    }
    body += &format!("<path stroke=\"{light}\" stroke-width=\"8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"{path}\"/>");
    sheet(&body)
}

fn planet(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let mut body = ground(&mix(deep, "#05050d", 0.45));
    for _ in 0..12 {
        body += &format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#fff\" opacity=\".{}\"/>", dice.between(4, 96), dice.between(4, 96), dice.one(&["0.7", "1", "1.5"]), dice.between(4, 9));
    }
    let tilt = dice.between(-32, 32);
    let ringed = dice.roll(3) != 0;
    let (band, dark) = (mix(mid, bright, 0.55), mix(mid, deep, 0.45));
    let ring = |front: bool| if front { "M10 50a40 11 0 0 0 80 0" } else { "M10 50a40 11 0 0 1 80 0" };
    body += &format!("<g transform=\"rotate({tilt} 50 50)\">");
    if ringed {
        body += &format!("<path d=\"{}\" stroke=\"{accent}\" stroke-width=\"5\" opacity=\".75\"/>", ring(false));
    }
    body += &format!("<circle cx=\"50\" cy=\"50\" r=\"26\" fill=\"{bright}\"/><path fill=\"{band}\" d=\"M27 38h46a26 26 0 0 1 2.6 7H24.4a26 26 0 0 1 2.6-7z\"/><path fill=\"{light}\" opacity=\".7\" d=\"M24.2 54h51.6a26 26 0 0 1-1.6 6H25.8a26 26 0 0 1-1.6-6z\"/><path fill=\"{dark}\" opacity=\".5\" d=\"M58 25.300A26 26 0 0 1 58 74.700 34 34 0 0 0 58 25.300z\"/>");
    if ringed {
        body += &format!("<path d=\"{}\" stroke=\"{accent}\" stroke-width=\"5\" stroke-linecap=\"round\"/>", ring(true));
    }
    body += "</g>";
    body += &disc(dice.one(&[17, 82]), dice.between(15, 26), dice.between(4, 6), light);
    sheet(&body)
}

fn eyes(dice: &mut Dice, y: i32, half: i32, ink: &str) -> String {
    let shape = match dice.roll(5) {
        0 => format!("<path stroke=\"{ink}\" stroke-width=\"3.6\" stroke-linecap=\"round\" d=\"M{0} {1}q4-5 8 0M{2} {1}q4-5 8 0\"/>", 46 - half, y + 1, 46 + half),
        1 => format!("<path stroke=\"{ink}\" stroke-width=\"3.6\" stroke-linecap=\"round\" d=\"M{0} {1}q4 3 8 0\"/><ellipse cx=\"{2}\" cy=\"{y}\" rx=\"3.8\" ry=\"4.8\" fill=\"{ink}\"/>", 46 - half, y, 50 + half),
        _ => format!("<ellipse cx=\"{0}\" cy=\"{y}\" rx=\"3.8\" ry=\"4.8\" fill=\"{ink}\"/><ellipse cx=\"{1}\" cy=\"{y}\" rx=\"3.8\" ry=\"4.8\" fill=\"{ink}\"/><circle cx=\"{2}\" cy=\"{3}\" r=\"1.3\" fill=\"#fff\"/><circle cx=\"{4}\" cy=\"{3}\" r=\"1.3\" fill=\"#fff\"/>", 50 - half, 50 + half, 51 - half, y - 2, 51 + half),
    };
    let middle = if y < 48 { "origin-[50%_46%]" } else { "origin-[50%_50%]" };
    format!("<g class=\"{middle} transition-transform duration-150 group-hover/av:scale-y-[.15] motion-reduce:transition-none\">{shape}</g>")
}

fn beam(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let (back, skin, dark) = dice.one(&[(deep, bright, false), (light, mid, true), (accent, mid, true), (mid, light, false), (bright, light, false), (deep, accent, false)]);
    let ink = if dark { "#ffffff" } else { INK };
    let (x, y, turn) = (dice.between(-9, 9), dice.between(4, 14), dice.between(-26, 26));
    let radius = dice.one(&[50, 50, 38, 26]);
    let mut body = ground(back) + &format!("<rect x=\"{}\" y=\"{}\" width=\"100\" height=\"104\" rx=\"{radius}\" fill=\"{skin}\" transform=\"rotate({turn} 50 60)\"/>", x, y + 8);
    let (lean, half, eye) = (x * 2 / 3, dice.between(11, 15), dice.between(44, 50));
    body += &format!("<g transform=\"translate({lean} {}) rotate({} 50 55)\">", y / 3, turn / 3);
    body += &eyes(dice, eye, half, ink);
    let low = eye + 14;
    body += &match dice.roll(5) {
        0 => format!("<path fill=\"{ink}\" d=\"M40 {low}h20a10 9 0 0 1-20 0z\"/>"),
        1 => format!("<ellipse cx=\"50\" cy=\"{}\" rx=\"4\" ry=\"5\" fill=\"{ink}\"/>", low + 3),
        2 => format!("<path stroke=\"{ink}\" stroke-width=\"3.6\" stroke-linecap=\"round\" d=\"M43 {}q8 5 15-2\"/>", low + 2),
        3 => format!("<path fill=\"{ink}\" d=\"M39 {low}h22a11 11 0 0 1-22 0z\"/><path fill=\"#ff7a90\" d=\"M44 {}a6 5 0 0 1 12 0 11 11 0 0 1-12 0z\"/>", low + 8),
        _ => format!("<path stroke=\"{ink}\" stroke-width=\"3.6\" stroke-linecap=\"round\" d=\"M40 {low}q10 10 20 0\"/>"),
    };
    if dice.coin() {
        body += &format!("<g fill=\"#ff5d73\" opacity=\".4\"><ellipse cx=\"{}\" cy=\"{low}\" rx=\"5\" ry=\"3.4\"/><ellipse cx=\"{}\" cy=\"{low}\" rx=\"5\" ry=\"3.4\"/></g>", 42 - half, 58 + half);
    }
    if dice.roll(4) == 0 {
        body += &format!("<g stroke=\"{ink}\" stroke-width=\"2.4\" fill=\"#ffffff\" fill-opacity=\".25\"><circle cx=\"{}\" cy=\"{eye}\" r=\"9.500\"/><circle cx=\"{}\" cy=\"{eye}\" r=\"9.500\"/><path d=\"M{} {eye}h{}\"/></g>", 50 - half, 50 + half, 59 - half, half * 2 - 18);
    }
    body += "</g>";
    sheet(&body)
}

fn bot(dice: &mut Dice, palette: Palette) -> String {
    let [deep, mid, bright, light, accent] = palette;
    let (back, shell, shade) = dice.one(&[(deep, light, bright), (bright, "#ffffff", light), (mid, light, bright), (light, mid, deep), (accent, deep, mid)]);
    let screen = mix(deep, "#07070d", 0.55);
    let glow = if channels(light).iter().sum::<f64>() > 600.0 { light } else { accent };
    let wide = dice.between(30, 34);
    let mut body = ground(back);
    body += &match dice.roll(3) {
        0 => format!("<path stroke=\"{shade}\" stroke-width=\"4\" stroke-linecap=\"round\" d=\"M50 30V17\"/><circle cx=\"50\" cy=\"15\" r=\"5.500\" fill=\"{accent}\"/>"),
        1 => format!("<path stroke=\"{shade}\" stroke-width=\"4\" stroke-linecap=\"round\" d=\"M36 30L30 17M64 30l6-13\"/><circle cx=\"29\" cy=\"15\" r=\"4.500\" fill=\"{accent}\"/><circle cx=\"71\" cy=\"15\" r=\"4.500\" fill=\"{accent}\"/>"),
        _ => format!("<path fill=\"{accent}\" d=\"M38 27a12 12 0 0 1 24 0z\"/>"),
    };
    body += &format!(
        "<rect x=\"{}\" y=\"42\" width=\"10\" height=\"22\" rx=\"5\" fill=\"{shade}\"/><rect x=\"{}\" y=\"42\" width=\"10\" height=\"22\" rx=\"5\" fill=\"{shade}\"/><rect x=\"26\" y=\"84\" width=\"48\" height=\"40\" rx=\"16\" fill=\"{shade}\"/><rect x=\"{2}\" y=\"26\" width=\"{3}\" height=\"54\" rx=\"20\" fill=\"{shell}\"/><rect x=\"{4}\" y=\"35\" width=\"{5}\" height=\"34\" rx=\"14\" fill=\"{screen}\"/>",
        44 - wide, 46 + wide, 50 - wide, wide * 2, 57 - wide, wide * 2 - 14
    );
    let look = match dice.roll(5) {
        0 => "<path d=\"M35 51q4-6 8 0M57 51q4-6 8 0\"/>",
        1 => "<path d=\"M36 50h7M57 50h7\"/>",
        2 => "<path d=\"M36 46l5 4-5 4M64 46l-5 4 5 4\"/>",
        _ => "<path stroke-width=\"7\" d=\"M39 47v4M61 47v4\"/>",
    };
    let mouth = dice.one(&["M43 60q7 5 14 0", "M44 61h12", "M46 60q4 3 8 0"]);
    body += &format!("<g stroke=\"{glow}\" stroke-width=\"3.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><g class=\"origin-[50%_50%] transition-transform duration-150 group-hover/av:scale-y-[.15] motion-reduce:transition-none\">{look}</g><path stroke-width=\"2.8\" d=\"{mouth}\"/></g>");
    sheet(&body)
}

fn gaze(y: i32, half: i32) -> String {
    let middle = if y < 40 { "origin-[50%_28%]" } else { "origin-[50%_51%]" };
    format!(
        "<g class=\"{middle} transition-transform duration-150 group-hover/av:scale-y-[.15] motion-reduce:transition-none\"><circle cx=\"{0}\" cy=\"{y}\" r=\"4.600\" fill=\"{INK}\"/><circle cx=\"{1}\" cy=\"{y}\" r=\"4.600\" fill=\"{INK}\"/><circle cx=\"{2}\" cy=\"{3}\" r=\"1.600\" fill=\"#fff\"/><circle cx=\"{4}\" cy=\"{3}\" r=\"1.600\" fill=\"#fff\"/></g>",
        50 - half, 50 + half, 51 - half, y - 2, 51 + half
    )
}

fn snout(y: i32, nose: &str) -> String {
    format!("<path fill=\"{nose}\" d=\"M43.500 {y}q6.500-3 13 0 1.500 2-1 4.500l-3.500 3q-2 1.500-4 0l-3.500-3q-2.500-2.500-1-4.500z\"/><path stroke=\"{INK}\" stroke-width=\"2.400\" stroke-linecap=\"round\" d=\"M50 {}v3.500M50 {}q-3.500 5-8.500 2.500M50 {}q3.500 5 8.500 2.500\"/>", y + 7, y + 10, y + 10)
}

fn whiskers(y: i32, color: &str) -> String {
    format!("<path stroke=\"{color}\" stroke-width=\"1.500\" stroke-linecap=\"round\" opacity=\".75\" d=\"M27 {}l-13-3M27 {}l-13 2M73 {}l13-3M73 {}l13 2\"/>", y, y + 5, y, y + 5)
}

fn extra(dice: &mut Dice, palette: Palette, eye: i32, half: i32) -> String {
    let [deep, mid, _, _, accent] = palette;
    match dice.roll(7) {
        0 => format!("<path fill=\"{accent}\" d=\"M20 84q30 14 60 0l3 9q-33 16-66 0z\"/><path fill=\"{accent}\" d=\"M60 92l12-2 3 18-12 2z\"/><path stroke=\"{mid}\" stroke-width=\"2\" opacity=\".6\" d=\"M30 88l-2 8M42 91l-1 8M56 91l1 8M70 88l2 8\"/>"),
        1 => format!("<g stroke=\"{deep}\" stroke-width=\"2.800\" fill=\"#ffffff\" fill-opacity=\".22\"><circle cx=\"{0}\" cy=\"{eye}\" r=\"10\"/><circle cx=\"{1}\" cy=\"{eye}\" r=\"10\"/><path d=\"M{2} {eye}h{3}\"/></g>", 50 - half, 50 + half, 60 - half, half * 2 - 20),
        2 => format!("<path fill=\"{accent}\" d=\"M50 90l-15-8q-3 8 0 16zM50 90l15-8q3 8 0 16z\"/><circle cx=\"50\" cy=\"90\" r=\"4.500\" fill=\"{mid}\"/>"),
        3 => format!("<path stroke=\"{deep}\" stroke-width=\"5\" d=\"M17 52C17 8 83 8 83 52\"/><rect x=\"10\" y=\"45\" width=\"12\" height=\"21\" rx=\"6\" fill=\"{accent}\"/><rect x=\"78\" y=\"45\" width=\"12\" height=\"21\" rx=\"6\" fill=\"{accent}\"/>"),
        _ => String::new(),
    }
}

fn creature(kind: &str, dice: &mut Dice, palette: Palette) -> String {
    let [_, mid, bright, light, accent] = palette;
    let back = dice.one(&[light, bright, accent, mid]);
    let mut body = ground(back);
    let (eye, half) = match kind {
        "owl" => (48, 15),
        "frog" => (28, 21),
        "penguin" => (48, 11),
        "panda" => (52, 15),
        _ => (50, 15),
    };
    let coat = |fur: &str, inner: &str| format!("<ellipse cx=\"50\" cy=\"112\" rx=\"40\" ry=\"31\" fill=\"{fur}\"/><ellipse cx=\"50\" cy=\"112\" rx=\"21\" ry=\"25\" fill=\"{inner}\"/>");
    let head = |fur: &str| format!("<path fill=\"{fur}\" d=\"M50 24c22 0 35 13 35 32 0 20-15 31-35 31S15 76 15 56c0-19 13-32 35-32z\"/>");
    match kind {
        "otter" => {
            let (fur, dark, pale) = dice.one(&[("#8b5e3f", "#6a432b", "#f2dcc0"), ("#a5714a", "#7d5133", "#fbe8cf"), ("#6e4a36", "#4f3324", "#e8cfb3"), ("#7d6a5c", "#5b4b40", "#efe2d3")]);
            body += &coat(dark, pale);
            body += &format!("<circle cx=\"20\" cy=\"37\" r=\"8.500\" fill=\"{dark}\"/><circle cx=\"80\" cy=\"37\" r=\"8.500\" fill=\"{dark}\"/><circle cx=\"21\" cy=\"38\" r=\"4\" fill=\"{pale}\" opacity=\".7\"/><circle cx=\"79\" cy=\"38\" r=\"4\" fill=\"{pale}\" opacity=\".7\"/>");
            body += &head(fur);
            body += &format!("<path fill=\"{pale}\" d=\"M50 57c4-5 27-5 28 9 .6 12-14 21-28 21s-28.600-9-28-21c1-14 24-14 28-9z\"/>");
            body += &gaze(eye - 1, half + 2);
            body += &snout(59, INK);
            body += &whiskers(68, "#5b4438");
        }
        "cat" => {
            let (fur, dark, pale) = dice.one(&[("#f0a04b", "#cf7a27", "#fff0dd"), ("#8d93a5", "#686e80", "#eef0f5"), ("#3f3a45", "#28242d", "#8f8898"), ("#f3e3cd", "#d8b88f", "#ffffff")]);
            body += &coat(fur, pale);
            body += &format!("<path fill=\"{fur}\" d=\"M17 52L15 15q1-4 5-1l25 18zM83 52l2-37q-1-4-5-1L55 32z\"/><path fill=\"#ff9aa8\" d=\"M22 36l0-13 12 9zM78 36V23l-12 9z\"/>");
            body += &head(fur);
            body += &format!("<path stroke=\"{dark}\" stroke-width=\"4\" stroke-linecap=\"round\" d=\"M50 27v9M41 29v6M59 29v6\"/><ellipse cx=\"42\" cy=\"70\" rx=\"10\" ry=\"8.500\" fill=\"{pale}\"/><ellipse cx=\"58\" cy=\"70\" rx=\"10\" ry=\"8.500\" fill=\"{pale}\"/>");
            body += &gaze(eye, half);
            body += &snout(61, "#f0728a");
            body += &whiskers(66, "#ffffff");
        }
        "fox" => {
            let (fur, dark) = dice.one(&[("#ee7a30", "#7a3414"), ("#d95d2b", "#5b2414"), ("#9aa7bb", "#4a566b")]);
            body += &coat(fur, "#fff6ec");
            body += &format!("<path fill=\"{dark}\" d=\"M15 54L11 13q0-5 5-2l30 21zM85 54l4-41q0-5-5-2L54 32z\"/><path fill=\"#ffd9c2\" d=\"M20 38l-1-15 14 9zM80 38l1-15-14 9z\"/><path fill=\"{fur}\" d=\"M50 25c23 0 38 12 38 27 0 9-8 17-18 24-7 6-13 13-20 13s-13-7-20-13C20 69 12 61 12 52c0-15 15-27 38-27z\"/><path fill=\"#fff6ec\" d=\"M12 52c14-2 25 5 31 16 2 4 4 5 7 5s5-1 7-5c6-11 17-18 31-16 0 9-8 17-18 24-7 6-13 13-20 13s-13-7-20-13C20 69 12 61 12 52z\"/>");
            body += &gaze(eye + 1, half + 2);
            body += &format!("<ellipse cx=\"50\" cy=\"76\" rx=\"6\" ry=\"4.800\" fill=\"{INK}\"/><ellipse cx=\"48.500\" cy=\"74.500\" rx=\"1.800\" ry=\"1.100\" fill=\"#fff\" opacity=\".7\"/>");
        }
        "bear" => {
            let (fur, dark, pale) = dice.one(&[("#9c6b45", "#74492b", "#f0d5b4"), ("#6b4a3a", "#4b3126", "#dcbd9f"), ("#f4f1ea", "#d9d2c4", "#ffffff"), ("#c98d54", "#a26a37", "#ffe9cc")]);
            body += &coat(fur, pale);
            body += &format!("<circle cx=\"23\" cy=\"30\" r=\"13\" fill=\"{fur}\"/><circle cx=\"77\" cy=\"30\" r=\"13\" fill=\"{fur}\"/><circle cx=\"23\" cy=\"30\" r=\"7\" fill=\"{dark}\"/><circle cx=\"77\" cy=\"30\" r=\"7\" fill=\"{dark}\"/>");
            body += &head(fur);
            body += &format!("<ellipse cx=\"50\" cy=\"69\" rx=\"17\" ry=\"13.500\" fill=\"{pale}\"/>");
            body += &gaze(eye, half);
            body += &snout(61, INK);
        }
        "panda" => {
            body += &coat("#2d2a30", "#ffffff");
            body += "<circle cx=\"22\" cy=\"30\" r=\"13\" fill=\"#2d2a30\"/><circle cx=\"78\" cy=\"30\" r=\"13\" fill=\"#2d2a30\"/>";
            body += &head("#ffffff");
            body += "<ellipse cx=\"34\" cy=\"53\" rx=\"9.500\" ry=\"12\" fill=\"#2d2a30\" transform=\"rotate(28 34 53)\"/><ellipse cx=\"66\" cy=\"53\" rx=\"9.500\" ry=\"12\" fill=\"#2d2a30\" transform=\"rotate(-28 66 53)\"/><circle cx=\"36\" cy=\"52\" r=\"3.600\" fill=\"#fff\"/><circle cx=\"64\" cy=\"52\" r=\"3.600\" fill=\"#fff\"/><circle cx=\"36.500\" cy=\"52\" r=\"2.200\" fill=\"#111\"/><circle cx=\"63.500\" cy=\"52\" r=\"2.200\" fill=\"#111\"/><g fill=\"#ff8fa3\" opacity=\".5\"><ellipse cx=\"25\" cy=\"69\" rx=\"5\" ry=\"3.400\"/><ellipse cx=\"75\" cy=\"69\" rx=\"5\" ry=\"3.400\"/></g>";
            body += &snout(64, "#2d2a30");
        }
        "rabbit" => {
            let (fur, dark) = dice.one(&[("#fdf6ee", "#e8d8c6"), ("#c9b3a0", "#a88f7a"), ("#a9adb8", "#858a97"), ("#e9c7a6", "#caa27c")]);
            body += &coat(fur, "#ffffff");
            body += &format!("<rect x=\"24\" y=\"-6\" width=\"18\" height=\"48\" rx=\"9\" fill=\"{fur}\" transform=\"rotate(-10 33 40)\"/><rect x=\"58\" y=\"-6\" width=\"18\" height=\"48\" rx=\"9\" fill=\"{fur}\" transform=\"rotate(10 67 40)\"/><rect x=\"29\" y=\"1\" width=\"8\" height=\"36\" rx=\"4\" fill=\"#ffb3bf\" transform=\"rotate(-10 33 40)\"/><rect x=\"63\" y=\"1\" width=\"8\" height=\"36\" rx=\"4\" fill=\"#ffb3bf\" transform=\"rotate(10 67 40)\"/><path fill=\"{fur}\" d=\"M50 32c20 0 32 12 32 28 0 18-14 28-32 28S18 78 18 60c0-16 12-28 32-28z\"/><path fill=\"#ffffff\" stroke=\"{dark}\" stroke-width=\"1.200\" d=\"M45.500 77h9v7q-4.500 3-9 0z\"/>");
            body += &gaze(eye + 5, half);
            body += &snout(66, "#f0728a");
            body += "<g fill=\"#ff8fa3\" opacity=\".45\"><ellipse cx=\"27\" cy=\"68\" rx=\"5\" ry=\"3.400\"/><ellipse cx=\"73\" cy=\"68\" rx=\"5\" ry=\"3.400\"/></g>";
        }
        "koala" => {
            let (fur, dark) = dice.one(&[("#9aa3b2", "#737c8d"), ("#b3a89f", "#8c8078"), ("#8494a8", "#5f6e82")]);
            body += &coat(fur, "#eef1f6");
            body += &format!("<circle cx=\"17\" cy=\"40\" r=\"18\" fill=\"{fur}\"/><circle cx=\"83\" cy=\"40\" r=\"18\" fill=\"{fur}\"/><circle cx=\"17\" cy=\"41\" r=\"11\" fill=\"#ffd3da\"/><circle cx=\"83\" cy=\"41\" r=\"11\" fill=\"#ffd3da\"/>");
            body += &head(fur);
            body += &gaze(eye + 1, half + 3);
            body += &format!("<rect x=\"42\" y=\"50\" width=\"16\" height=\"23\" rx=\"8\" fill=\"{INK}\"/><ellipse cx=\"47\" cy=\"55\" rx=\"2.200\" ry=\"3\" fill=\"#fff\" opacity=\".4\"/><path stroke=\"{dark}\" stroke-width=\"2.600\" stroke-linecap=\"round\" d=\"M43 78q7 4.500 14 0\"/>");
        }
        "owl" => {
            let (fur, dark, pale) = dice.one(&[("#8a5f3d", "#63412a", "#f6dfbd"), ("#6d6b8f", "#4b4a6b", "#e4e3f6"), ("#4f7f7b", "#335a57", "#dff3ec")]);
            body += &coat(fur, pale);
            body += &format!("<path fill=\"{dark}\" d=\"M14 46L13 14q1-4 5-2l24 13zM86 46l1-32q-1-4-5-2L58 25z\"/>");
            body += &head(fur);
            body += &format!("<circle cx=\"35\" cy=\"49\" r=\"16.500\" fill=\"{pale}\"/><circle cx=\"65\" cy=\"49\" r=\"16.500\" fill=\"{pale}\"/><circle cx=\"35\" cy=\"49\" r=\"10\" fill=\"#ffc53d\"/><circle cx=\"65\" cy=\"49\" r=\"10\" fill=\"#ffc53d\"/>");
            body += &gaze(eye + 1, half);
            body += "<path fill=\"#f28c28\" d=\"M44 59q6-4 12 0l-4.500 10q-1.500 2.500-3 0z\"/>";
        }
        "frog" => {
            let (fur, dark, pale) = dice.one(&[("#5cb85a", "#3b8f43", "#d9f5c2"), ("#3fae8a", "#26806a", "#ccf5e2"), ("#a3c93a", "#7a9d22", "#f1fac4")]);
            body += &coat(fur, pale);
            body += &format!("<circle cx=\"29\" cy=\"30\" r=\"14\" fill=\"{fur}\"/><circle cx=\"71\" cy=\"30\" r=\"14\" fill=\"{fur}\"/><path fill=\"{fur}\" d=\"M50 30c25 0 39 12 39 29S72 88 50 88 11 76 11 59s14-29 39-29z\"/><circle cx=\"29\" cy=\"28\" r=\"9.500\" fill=\"#fff\"/><circle cx=\"71\" cy=\"28\" r=\"9.500\" fill=\"#fff\"/>");
            body += &gaze(eye, half);
            body += &format!("<path stroke=\"{dark}\" stroke-width=\"3.600\" stroke-linecap=\"round\" d=\"M27 60q23 19 46 0\"/><path stroke=\"{dark}\" stroke-width=\"2.600\" stroke-linecap=\"round\" d=\"M46 50h.1M54 50h.1\"/><g fill=\"#ff8fa3\" opacity=\".5\"><ellipse cx=\"22\" cy=\"58\" rx=\"5.500\" ry=\"3.600\"/><ellipse cx=\"78\" cy=\"58\" rx=\"5.500\" ry=\"3.600\"/></g>");
        }
        _ => {
            let fur = dice.one(&["#2c3550", "#1f2530", "#3b4c78"]);
            body += &coat(fur, "#ffffff");
            body += &head(fur);
            body += "<path fill=\"#ffffff\" d=\"M50 46c3-9 26-10 26 9 0 18-12 28-26 28S24 73 24 55c0-19 23-18 26-9z\"/>";
            body += &gaze(eye + 5, half + 2);
            body += "<path fill=\"#ffa62b\" d=\"M41 63q9-6 18 0-3 8-9 9-6-1-9-9z\"/><path stroke=\"#d97b10\" stroke-width=\"1.600\" d=\"M42 64q8 3.500 16 0\"/><g fill=\"#ff8fa3\" opacity=\".5\"><ellipse cx=\"31\" cy=\"67\" rx=\"4.500\" ry=\"3\"/><ellipse cx=\"69\" cy=\"67\" rx=\"4.500\" ry=\"3\"/></g>";
        }
    }
    if !matches!(kind, "frog" | "owl" | "panda" | "penguin") {
        body += &extra(dice, palette, eye, half + 2);
    }
    sheet(&body)
}
