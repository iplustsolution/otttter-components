pub struct Tile {
    pub name: &'static str,
    pub period: f64,
    pub height: f64,
    pub loose: bool,
    pub thin: &'static str,
    pub bold: &'static str,
}

const fn tile(name: &'static str, period: f64, height: f64, loose: bool, thin: &'static str, bold: &'static str) -> Tile {
    Tile { name, period, height, loose, thin, bold }
}

pub const TILES: [Tile; 14] = [
    tile("wave", 24.0, 10.0, false, "~1.5 5|c4.2-4.600 7.8-4.600 12 0s7.8 4.600 12 0", "~3 5|c4.2-4 7.8-4 12 0s7.8 4 12 0"),
    tile("zigzag", 16.0, 10.0, false, "~1.5 8|l8-6 8 6", "~3 7.5|l8-5 8 5"),
    tile("scallop", 18.0, 11.0, false, "~1.5 1.5|a9 8.500 0 0 0 18 0", "~3 2|a9 7.500 0 0 0 18 0"),
    tile("rope", 8.0, 10.0, false, "M0 9.500C5 9.500 4 .5 10 .5h6C10 .5 11 9.500 6 9.500z", "M0 9.500C5 9.500 4 .5 10 .5h6.6C10.6 .5 11.6 9.500 6.6 9.500z"),
    tile("film", 12.0, 20.0, false, "M0 0h12v20H0zM3.500 3v3.500h5V3zM3.500 13.500V17h5v-3.500z", "M0 0h12v20H0zM3 3v4h6V3zM3 13v4h6v-4z"),
    tile("barcode", 64.0, 20.0, false, "M1 0h2v20H1zM5 0h1v20H5zM8 0h4v20H8zM14 0h1v20h-1zM17 0h2v20h-2zM22 0h1v20h-1zM25 0h3v20h-3zM30 0h1v20h-1zM33 0h1v20h-1zM37 0h4v20h-4zM43 0h2v20h-2zM47 0h1v20h-1zM50 0h1v20h-1zM53 0h3v20h-3zM58 0h1v20h-1zM61 0h2v20h-2z", "M1 0h3v20H1zM6 0h2v20H6zM10 0h5v20h-5zM17 0h2v20h-2zM22 0h4v20h-4zM28 0h2v20h-2zM33 0h5v20h-5zM40 0h2v20h-2zM45 0h3v20h-3zM50 0h2v20h-2zM55 0h5v20h-5zM62 0h1v20h-1z"),
    tile("ruler", 40.0, 14.0, false, "M0 0h40v1.2H36.600V6h-1.2V1.2H28.600V6h-1.2V1.2H20.600V14h-1.2V1.2H12.600V6h-1.2V1.2H4.600V6H3.400V1.2H0z", "M0 0h40v2H37V7h-2V2H29V7h-2V2H21V14h-2V2H13V7h-2V2H5V7H3V2H0z"),
    tile("pulse", 168.0, 36.0, false, "~1.5 20|h52l4-1 5-6 5 6 4 1h12l4 3 7-20 8 31 5-14h12l6-1 6-6 6 6 6 1h26", "~2.5 20|h52l4-1 5-6 5 6 4 1h12l4 3 7-20 8 31 5-14h12l6-1 6-6 6 6 6 1h26"),
    tile("dots", 14.0, 6.0, true, "M7 1a2 2 0 1 1 0 4a2 2 0 1 1 0-4z", "M7 0a3 3 0 1 1 0 6a3 3 0 1 1 0-6z"),
    tile("diamonds", 18.0, 9.0, true, "M9 1l3.500 3.500L9 8 5.500 4.500z", "M9 0l4.500 4.500L9 9 4.500 4.500z"),
    tile("stars", 24.0, 12.0, true, "M12 1l1.5 3.500 3.600.3-2.750 2.400.85 3.600L12 8.900l-3.200 1.900.85-3.600L6.900 4.800l3.600-.3z", "M12 0l1.800 4 4.200.4-3.200 2.800 1 4.200L12 9.200l-3.800 2.200 1-4.200L6 4.400 10.200 4z"),
    tile("stitch", 16.0, 6.0, true, "M3.300 4.700a1.1 1.1 0 0 1-.4-2.200l9-1.200a1.1 1.1 0 0 1 .4 2.200z", "M3 5.500a1.6 1.6 0 0 1-.4-3.200l9.600-1.500a1.6 1.6 0 0 1 .5 3.200z"),
    tile("cross", 20.0, 10.0, true, "~1.5 0|M7 2l6 6M13 2l-6 6", "~2.5 0|M7 2l6 6M13 2l-6 6"),
    tile("chevrons", 14.0, 10.0, true, "~1.5 0|M5 1.500L9 5 5 8.500", "~2.5 0|M5 1.500L9 5 5 8.500"),
];

pub const WHOLE: [(&str, &str, &str); 2] = [
    ("brush", "0 0 600 14", "M4 8C10 3 30 4 60 3.500 160 1.500 280 3 400 2 480 1.500 560 2.500 594 4.500 598 6 590 7 580 7.500 588 9 580 10.500 560 10.800 470 11.500 380 10 280 11.500 180 13 90 11.500 30 12.500 14 12.500 0 11 4 8z"),
    ("sketch", "0 0 600 12", "M3 5C90 3 170 7 260 4.500S470 6 596 3.500l.1 1.300C470 7.400 350 4.500 260 5.900S90 4.500 3 6.400zM22 8.800C150 7 300 10 420 8S540 9 582 7.600l.1 1C540 10 470 8 420 9.100S150 8.200 22 10z"),
];

pub struct Ornament {
    pub name: &'static str,
    pub lines: &'static [&'static str],
    pub fills: &'static [&'static str],
    pub dots: &'static [(f64, f64, f64)],
    pub heart: &'static str,
}

const DIAMOND: &str = "M100 13L105 20L100 27L95 20z";
const STAR: &str = "M100 5L103.500 16.5L115 20L103.500 23.5L100 35L96.500 23.5L85 20L96.500 16.5z";

pub const ORNAMENTS: [Ornament; 10] = [
    Ornament { name: "flourish", lines: &["M94 20C84 8 68 7 58 17C50 25 38 25 35 17C34 10 43 8 45 14", "M94 20C82 32 68 31 56 24C42 15 24 15 6 20"], fills: &[], dots: &[(45.0, 14.0, 1.8)], heart: DIAMOND },
    Ornament { name: "leaf", lines: &["M94 20L14 20"], fills: &["M88 20C82 10 73 7 64 9C68 17 78 21 88 20z", "M88 20C82 30 73 33 64 31C68 23 78 19 88 20z", "M64 20C59 11 51 9 43 11C47 18 55 21 64 20z", "M64 20C59 29 51 31 43 29C47 22 55 19 64 20z", "M42 20C38 14 32 12 26 13C29 19 35 21 42 20z", "M42 20C38 26 32 28 26 27C29 21 35 19 42 20z"], dots: &[], heart: "M100 15C103 15 105 17 105 20C105 23 103 25 100 25C97 25 95 23 95 20C95 17 97 15 100 15z" },
    Ornament { name: "vine", lines: &["M94 20C86 6 76 6 69 20C62 34 51 34 44 20C38 9 27 10 20 20C16 26 10 25 6 20", "M80 9C78 15 80 19 84 21", "M56 31C59 25 57 21 53 19"], fills: &[], dots: &[(85.0, 23.0, 2.6), (51.5, 17.0, 2.6), (31.0, 17.0, 2.2), (6.0, 19.0, 1.8)], heart: DIAMOND },
    Ornament { name: "braid", lines: &["M100 12C84 12 80 28 64 28C48 28 44 12 28 12C18 12 12 20 4 20", "M100 28C84 28 80 12 64 12C48 12 44 28 28 28C18 28 12 20 4 20"], fills: &[], dots: &[], heart: "M100 16L104 20L100 24L96 20z" },
    Ornament { name: "deco", lines: &["M93 28C93 17 89 10 81 5", "M86 28C83 21 77 16 68 14", "M79 28C75 24 69 22 60 22", "M100 28L10 28", "M88 33L36 33"], fills: &[], dots: &[(80.0, 3.5, 1.6), (66.5, 13.5, 1.6)], heart: "M100 3L102.500 9L101 28L99 28L97.500 9z" },
    Ornament { name: "star", lines: &["M58 20L8 20"], fills: &["M76 14L77.500 18.5L82 20L77.500 21.5L76 26L74.500 21.5L70 20L74.500 18.5z"], dots: &[(63.0, 20.0, 1.5)], heart: STAR },
    Ornament { name: "wings", lines: &["M93 19C80 4 55 1 26 7C45 9 56 12 65 17", "M91 21C77 10 62 9 47 13C58 15 66 18 72 21", "M90 24C80 18 70 18 60 21C68 23 78 26 90 24"], fills: &[], dots: &[], heart: DIAMOND },
    Ornament { name: "scroll", lines: &["M95 20C80 20 74 33 60 30C48 27 50 14 60 15C68 16 67 25 60 24", "M60 30C42 34 26 20 6 20", "M82 23C78 14 72 9 62 8"], fills: &[], dots: &[(61.0, 8.0, 1.8), (60.0, 24.0, 1.2)], heart: DIAMOND },
    Ornament { name: "sun", lines: &["M88 22C88 14 93 9 100 9", "M86 16L77 12", "M91 10L85 3", "M85 22L74 22", "M68 22L10 22", "M100 28L60 28"], fills: &[], dots: &[], heart: "M99.300 0L100.700 0L100.700 5L99.300 5z" },
    Ornament { name: "asterism", lines: &[], fills: &["M87 22L88.800 27.2L94 29L88.800 30.8L87 36L85.200 30.8L80 29L85.200 27.2z"], dots: &[], heart: "M100 4L101.800 9.2L107 11L101.800 12.8L100 18L98.200 12.8L93 11L98.200 9.2z" },
];

pub fn mirror(path: &str) -> String {
    let mut out = String::new();
    let mut number = String::new();
    let mut across = true;
    let mut close = |number: &mut String, out: &mut String| {
        if let Ok(value) = number.parse::<f64>() {
            let value = if across { 200.0 - value } else { value };
            out.push_str(&format!("{}", (value * 100.0).round() / 100.0));
            across = !across;
        }
        number.clear();
    };
    for letter in path.chars() {
        match letter {
            '0'..='9' | '.' => number.push(letter),
            _ => {
                close(&mut number, &mut out);
                out.push(letter);
            }
        }
    }
    close(&mut number, &mut out);
    out
}

pub fn ornament(name: &str) -> Option<String> {
    let found = ORNAMENTS.iter().find(|one| one.name == name)?;
    let both = |all: &[&str]| all.iter().flat_map(|path| [path.to_string(), mirror(path)]).collect::<String>();
    let mut out = String::from("<svg viewBox=\"0 0 200 40\" aria-hidden=\"true\">");
    if !found.lines.is_empty() {
        out.push_str(&format!("<path fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"{}\"/>", both(found.lines)));
    }
    out.push_str(&format!("<path fill=\"currentColor\" d=\"{}{}\"/>", both(found.fills), found.heart));
    for (x, y, r) in found.dots {
        out.push_str(&format!("<circle fill=\"currentColor\" cx=\"{x}\" cy=\"{y}\" r=\"{r}\"/><circle fill=\"currentColor\" cx=\"{}\" cy=\"{y}\" r=\"{r}\"/>", 200.0 - x));
    }
    Some(out + "</svg>")
}

fn uri(box_of: &str, inner: &str) -> String {
    let svg = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='{box_of}' preserveAspectRatio='none'>{inner}</svg>");
    format!("url(\"data:image/svg+xml,{}\")", svg.replace('<', "%3C").replace('>', "%3E").replace('#', "%23"))
}

impl Tile {
    pub fn find(name: &str) -> Option<&'static Tile> {
        TILES.iter().find(|tile| tile.name == name)
    }

    pub fn picture(&self, bold: bool, up: bool) -> String {
        let drawn = if bold { self.bold } else { self.thin };
        let count = if self.loose { 1 } else { 2 };
        let inner = match drawn.strip_prefix('~').and_then(|rest| rest.split_once('|')) {
            Some((head, step)) => {
                let (width, start) = head.split_once(' ').unwrap_or((head, "0"));
                let path = if self.loose { step.to_string() } else { format!("M{} {start}{}", -self.period, step.repeat(4)) };
                format!("<path fill='none' stroke='#000' stroke-width='{width}' stroke-linejoin='round' stroke-linecap='round' d='{path}'/>")
            }
            None => (if self.loose { 0 } else { -1 }..=count - 1).map(|at| format!("<path transform='translate({})' fill-rule='evenodd' d='{drawn}'/>", f64::from(at) * self.period)).collect(),
        };
        let wide = self.period * f64::from(count);
        if up {
            uri(&format!("0 0 {} {wide}", self.height), &format!("<g transform='matrix(0 1 1 0 0 0)'>{inner}</g>"))
        } else {
            uri(&format!("0 0 {wide} {}", self.height), &inner)
        }
    }
}

pub fn whole(name: &str, up: bool) -> Option<(f64, String)> {
    let (_, view, path) = WHOLE.iter().find(|(known, ..)| *known == name)?;
    let height: f64 = view.rsplit(' ').next()?.parse().ok()?;
    Some((height, if up { uri(&format!("0 0 {height} 600"), &format!("<path transform='matrix(0 1 1 0 0 0)' d='{path}'/>")) } else { uri(view, &format!("<path d='{path}'/>")) }))
}

pub enum Shape {
    Stretch(&'static str),
    Loop(&'static str),
    Repeat(f64, f64, &'static str),
    Point,
}

pub const SHAPES: [(&str, Shape); 10] = [
    ("wave", Shape::Loop("M0 70C150 20 300 20 600 60S1050 120 1200 70S1500 20 1800 60S2250 120 2400 70V121H0z")),
    ("curve", Shape::Stretch("M0 121V120Q600-110 1200 120V121z")),
    ("tilt", Shape::Stretch("M0 121V116L1200 2V121z")),
    ("steps", Shape::Stretch("M0 121V104H200V86H400V68H600V50H800V32H1000V14H1200V121z")),
    ("valley", Shape::Stretch("M0 121V4L600 112L1200 4V121z")),
    ("peaks", Shape::Repeat(100.0, 120.0, "M0 121V90L22 48 36 66 62 14 84 60 92 52 100 90V121z")),
    ("clouds", Shape::Repeat(260.0, 120.0, "M0 121V84C-2 58 34 48 50 66 52 26 108 18 124 50 140 30 178 38 180 66 200 48 246 54 260 84V121z")),
    ("torn", Shape::Repeat(300.0, 40.0, "M0 41V22L9 17 17 21 30 12 41 18 52 15 66 25 74 20 90 26 101 16 118 21 127 13 143 17 158 9 170 19 183 16 199 24 210 18 224 27 239 20 251 23 263 14 279 19 289 16 300 22V41z")),
    ("drips", Shape::Repeat(280.0, 120.0, "M0-1H280V38C268 38 266 60 254 60S240 40 228 40 216 96 202 96 188 46 174 46 160 66 148 66 136 34 122 34 110 112 94 112 78 50 64 50 52 72 40 72 28 38 14 38 6 38 0 38z")),
    ("arrow", Shape::Point),
];

impl Shape {
    pub fn find(name: &str) -> Option<&'static (&'static str, Shape)> {
        SHAPES.iter().find(|(known, _)| *known == name)
    }

    pub fn picture(&self) -> String {
        match self {
            Shape::Stretch(path) => uri("0 0 1200 120", &format!("<path d='{path}'/>")),
            Shape::Loop(path) => uri("0 0 2400 120", &format!("<path d='{path}'/>")),
            Shape::Repeat(wide, tall, path) => {
                let all: String = [-1.0, 0.0, 1.0, 2.0].iter().map(|at| format!("<path transform='translate({})' d='{path}'/>", at * wide)).collect();
                uri(&format!("0 0 {} {tall}", wide * 2.0), &all)
            }
            Shape::Point => String::new(),
        }
    }
}

pub const PAINTS: [(&str, &str); 23] = [
    ("ink", "44.4% .011 73.639"),
    ("slate", "44.6% .043 257.281"),
    ("gray", "44.6% .03 256.802"),
    ("zinc", "44.2% .017 285.786"),
    ("neutral", "43.9% 0 0"),
    ("stone", "44.4% .011 73.639"),
    ("red", "57.7% .245 27.325"),
    ("orange", "64.6% .222 41.116"),
    ("amber", "66.6% .179 58.318"),
    ("yellow", "68.1% .162 75.834"),
    ("lime", "64.8% .2 131.684"),
    ("green", "62.7% .194 149.214"),
    ("emerald", "59.6% .145 163.225"),
    ("teal", "60% .118 184.704"),
    ("cyan", "60.9% .126 221.723"),
    ("sky", "58.8% .158 241.966"),
    ("blue", "54.6% .245 262.881"),
    ("indigo", "51.1% .262 276.966"),
    ("violet", "54.1% .281 293.009"),
    ("purple", "55.8% .288 302.321"),
    ("fuchsia", "59.1% .293 322.896"),
    ("pink", "59.2% .249 .584"),
    ("rose", "58.6% .253 17.585"),
];

pub fn color(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some((day, night)) = text.split_once(" / ") {
        return Some(format!("color-mix(in srgb,{} var(--dv-n,0%),{})", color(night)?, color(day)?));
    }
    if let Some(code) = text.strip_prefix('#') {
        return (matches!(code.len(), 3 | 4 | 6 | 8) && code.chars().all(|digit| digit.is_ascii_hexdigit())).then(|| format!("#{code}"));
    }
    if matches!(text, "white" | "black" | "transparent") {
        return Some(text.into());
    }
    if let Some((_, code)) = PAINTS.iter().find(|(name, _)| *name == text.strip_suffix("-600").unwrap_or(text)) {
        return Some(format!("oklch({code})"));
    }
    let inside = ["oklch(", "oklab(", "rgb(", "hsl("].iter().find_map(|start| text.strip_prefix(start))?.strip_suffix(')')?;
    (!inside.is_empty() && inside.chars().all(|letter| letter.is_ascii_digit() || " .,%-".contains(letter))).then(|| text.into())
}
