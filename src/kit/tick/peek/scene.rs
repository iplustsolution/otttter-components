use crate::kit::hash;

pub struct Dice(u32);

impl Dice {
    pub fn new(seed: &str) -> Dice {
        Dice(hash(seed) | 1)
    }

    pub fn roll(&mut self, low: i32, high: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        let wide = (high - low + 1).max(1) as u32;
        low + ((self.0 >> 9) % wide) as i32
    }
}

pub fn map(seed: &str) -> String {
    let mut dice = Dice::new(seed);
    let lean = dice.roll(-26, 26);
    let (one, two, three) = (dice.roll(24, 60), dice.roll(100, 122), dice.roll(204, 236));
    let (high, low) = (dice.roll(30, 46), dice.roll(98, 116));
    let bank = dice.roll(-14, 14);
    let mut out = String::from("<svg viewBox=\"0 0 320 140\" preserveAspectRatio=\"xMidYMid slice\" aria-hidden=\"true\"><rect class=\"ot-hc-land\" width=\"320\" height=\"140\"/>");
    let (left, top) = (dice.roll(236, 262), dice.roll(8, 22));
    out.push_str(&format!("<rect class=\"ot-hc-park\" x=\"{left}\" y=\"{top}\" width=\"74\" height=\"46\" rx=\"12\"/>"));
    for _ in 0..7 {
        out.push_str(&format!("<circle class=\"ot-hc-tree\" cx=\"{}\" cy=\"{}\" r=\"{}\"/>", left + dice.roll(8, 66), top + dice.roll(8, 38), dice.roll(3, 5)));
    }
    for column in 0..9 {
        for row in 0..4 {
            if dice.roll(0, 9) < 7 {
                let (x, y) = (column * 36 + dice.roll(2, 10), row * 36 + dice.roll(0, 8));
                if x < left - 24 {
                    out.push_str(&format!("<rect class=\"ot-hc-home\" x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" rx=\"2.5\"/>", dice.roll(12, 24), dice.roll(10, 20)));
                }
            }
        }
    }
    out.push_str(&format!("<path class=\"ot-hc-water\" d=\"M-10 {}C70 {} 150 {} 330 {}\"/>", 128 + bank, 104 - bank, 150 + bank, 118 - bank));
    let mut roads = String::new();
    for x in [one, two, three] {
        roads.push_str(&format!("M{} -8L{} 150", x + lean, x - lean));
    }
    roads.push_str(&format!("M-8 {}L330 {}", high - lean / 4, high + lean / 4));
    roads.push_str(&format!("M-8 {}C90 {} 210 {} 330 {}", low + 6, low - 12, low + 4, low - 16));
    out.push_str(&format!("<path class=\"ot-hc-edge\" d=\"{roads}\"/><path class=\"ot-hc-road\" d=\"{roads}\"/>"));
    out.push_str(&format!("<path class=\"ot-hc-way\" d=\"M{} {}L{} {}L160 74\"/>", one - lean / 3, low, two, low - 6));
    out.push_str("</svg>");
    out
}

pub fn sky(text: &str) -> &'static str {
    let text = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if has(&["storm", "thunder", "lightning"]) {
        "storm"
    } else if has(&["snow", "sleet", "hail", "frost"]) {
        "snow"
    } else if has(&["rain", "drizzle", "shower"]) {
        "rain"
    } else if has(&["fog", "mist", "haze"]) {
        "fog"
    } else if has(&["night", "moon"]) {
        "night"
    } else if has(&["partly", "sun and cloud", "few clouds"]) {
        "part"
    } else if has(&["cloud", "overcast", "grey", "gray"]) {
        "cloud"
    } else {
        "sun"
    }
}

const CLOUD: &str = "M20 46a13 13 0 0 1 1.5-25.9A19 19 0 0 1 58 17.5 14.5 14.5 0 0 1 62 46z";

pub fn weather(sky: &str) -> String {
    let mut out = String::from("<svg viewBox=\"0 0 84 72\" aria-hidden=\"true\">");
    let sun = |x: i32, y: i32, r: i32| {
        let rays: String = (0..8).map(|step| format!("<path d=\"M{x} {}v-5\" transform=\"rotate({} {x} {y})\"/>", y - r - 5, step * 45)).collect();
        format!("<g class=\"ot-hc-rays\" stroke=\"#fde68a\" stroke-width=\"3\" stroke-linecap=\"round\">{rays}</g><circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"#fcd34d\"/>")
    };
    match sky {
        "sun" => out.push_str(&sun(42, 36, 15)),
        "night" => out.push_str("<path d=\"M50 12a24 24 0 1 0 17 38A20 20 0 0 1 50 12z\" fill=\"#fef3c7\"/><g fill=\"#fff\"><circle cx=\"18\" cy=\"16\" r=\"1.6\"/><circle cx=\"70\" cy=\"22\" r=\"1.3\"/><circle cx=\"26\" cy=\"58\" r=\"1.2\"/></g>"),
        "part" => out.push_str(&format!("{}<path class=\"ot-hc-float\" d=\"{CLOUD}\" transform=\"translate(4 18)\" fill=\"#fff\"/>", sun(54, 26, 12))),
        "fog" => out.push_str(&format!("<path d=\"{CLOUD}\" transform=\"translate(2 -4)\" fill=\"#fff\" opacity=\".85\"/><path class=\"ot-hc-float\" d=\"M12 52h52M22 61h50\" stroke=\"#fff\" stroke-width=\"4\" stroke-linecap=\"round\" opacity=\".75\"/>")),
        _ => {
            out.push_str(&format!("<path d=\"{CLOUD}\" transform=\"translate(14 -8) scale(.8)\" fill=\"#fff\" opacity=\".5\"/><path class=\"ot-hc-float\" d=\"{CLOUD}\" transform=\"translate(0 2)\" fill=\"#fff\"/>"));
            match sky {
                "rain" => out.push_str("<g class=\"ot-hc-drops\" stroke=\"#bae6fd\" stroke-width=\"3\" stroke-linecap=\"round\"><path d=\"M26 54l-3 8\"/><path d=\"M42 54l-3 8\"/><path d=\"M58 54l-3 8\"/></g>"),
                "snow" => out.push_str("<g class=\"ot-hc-drops\" fill=\"#fff\"><circle cx=\"25\" cy=\"58\" r=\"2.6\"/><circle cx=\"41\" cy=\"62\" r=\"2.6\"/><circle cx=\"57\" cy=\"58\" r=\"2.6\"/></g>"),
                "storm" => out.push_str("<path class=\"ot-hc-bolt\" d=\"M44 44L34 58h8l-3 12 13-17h-8l4-9z\" fill=\"#fde047\"/>"),
                _ => {}
            }
        }
    }
    out.push_str("</svg>");
    out
}

pub fn ink_of(name: &str) -> &'static str {
    let ending = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match ending.as_str() {
        "pdf" => "red",
        "doc" | "docx" | "txt" | "md" | "rtf" => "blue",
        "xls" | "xlsx" | "csv" | "numbers" => "emerald",
        "ppt" | "pptx" | "key" => "orange",
        "zip" | "gz" | "tar" | "rar" => "amber",
        "png" | "jpg" | "jpeg" | "svg" | "avif" | "webp" | "gif" => "teal",
        "mp3" | "wav" | "m4a" | "flac" => "pink",
        "mp4" | "mov" | "webm" => "violet",
        "rs" | "toml" | "json" | "html" | "css" | "py" | "go" => "slate",
        "fig" | "sketch" | "psd" => "fuchsia",
        _ => "stone",
    }
}

pub fn sheet(seed: &str) -> String {
    let mut dice = Dice::new(seed);
    let mut out = String::from("<svg viewBox=\"0 0 56 70\" aria-hidden=\"true\"><path class=\"ot-hc-page\" d=\"M8 1h29l18 18v44a6 6 0 0 1-6 6H8a6 6 0 0 1-6-6V7a6 6 0 0 1 6-6z\"/><path class=\"ot-hc-fold\" d=\"M37 1v12a6 6 0 0 0 6 6h12z\"/><g class=\"ot-hc-rules\">");
    for row in 0..5 {
        let wide = if row == 0 { 18 } else { dice.roll(24, 38) };
        out.push_str(&format!("<rect x=\"9\" y=\"{}\" width=\"{wide}\" height=\"2.6\" rx=\"1.3\"/>", 14 + row * 7));
    }
    out.push_str("</g></svg>");
    out
}

pub fn language(name: &str) -> &'static str {
    match name.to_lowercase().as_str() {
        "rust" => "#dea584",
        "css" => "#7c5cc4",
        "html" => "#e34c26",
        "javascript" => "#e8c94a",
        "typescript" => "#3178c6",
        "python" => "#3f7fb0",
        "go" => "#00add8",
        "shell" => "#7ac943",
        "c" => "#6b7280",
        "c++" => "#f34b7d",
        "java" => "#b07219",
        "ruby" => "#c0392b",
        "swift" => "#f05138",
        "kotlin" => "#a97bff",
        "sql" => "#0ea5a4",
        _ => "#a8a29e",
    }
}

pub fn spark(points: &[f64], filled: bool) -> Option<(String, (f64, f64))> {
    let points: Vec<f64> = points.iter().copied().filter(|point| point.is_finite()).collect();
    if points.len() < 2 {
        return None;
    }
    let most = 60;
    let points: Vec<f64> = if points.len() > most { (0..most).map(|at| points[at * (points.len() - 1) / (most - 1)]).collect() } else { points };
    let (low, high) = points.iter().fold((f64::MAX, f64::MIN), |(low, high), point| (low.min(*point), high.max(*point)));
    let wide = (high - low).max(1e-9);
    let spots: Vec<(f64, f64)> = points.iter().enumerate().map(|(at, point)| (at as f64 / (points.len() - 1) as f64 * 288.0, 58.0 - (point - low) / wide * 50.0)).collect();
    let mut line = format!("M{:.1} {:.1}", spots[0].0, spots[0].1);
    for pair in spots.windows(2) {
        let half = (pair[0].0 + pair[1].0) / 2.0;
        line.push_str(&format!("C{half:.1} {:.1} {half:.1} {:.1} {:.1} {:.1}", pair[0].1, pair[1].1, pair[1].0, pair[1].1));
    }
    if filled {
        line.push_str("L288 64L0 64z");
    }
    Some((line, spots[spots.len() - 1]))
}
