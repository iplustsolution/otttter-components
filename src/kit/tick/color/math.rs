pub const FORMATS: [&str; 6] = ["hex", "rgb", "hsl", "oklch", "hsb", "cmyk"];
const STEPS: [(u16, f64); 11] =
    [(50, 0.972), (100, 0.938), (200, 0.886), (300, 0.812), (400, 0.722), (500, 0.646), (600, 0.574), (700, 0.502), (800, 0.436), (900, 0.384), (950, 0.268)];
const NAMES: &str = "alice blue f0f8ff|antique white faebd7|aqua 00ffff|aquamarine 7fffd4|azure f0ffff|beige f5f5dc|bisque ffe4c4|black 000000|blanched almond ffebcd|blue 0000ff|blue violet 8a2be2|brown a52a2a|burly wood deb887|cadet blue 5f9ea0|chartreuse 7fff00|chocolate d2691e|coral ff7f50|cornflower blue 6495ed|cornsilk fff8dc|crimson dc143c|cyan 00ffff|dark blue 00008b|dark cyan 008b8b|dark goldenrod b8860b|dark gray a9a9a9|dark green 006400|dark khaki bdb76b|dark magenta 8b008b|dark olive green 556b2f|dark orange ff8c00|dark orchid 9932cc|dark red 8b0000|dark salmon e9967a|dark sea green 8fbc8f|dark slate blue 483d8b|dark slate gray 2f4f4f|dark turquoise 00ced1|dark violet 9400d3|deep pink ff1493|deep sky blue 00bfff|dim gray 696969|dodger blue 1e90ff|fire brick b22222|floral white fffaf0|forest green 228b22|fuchsia ff00ff|gainsboro dcdcdc|ghost white f8f8ff|gold ffd700|goldenrod daa520|gray 808080|green 008000|green yellow adff2f|honeydew f0fff0|hot pink ff69b4|indian red cd5c5c|indigo 4b0082|ivory fffff0|khaki f0e68c|lavender e6e6fa|lavender blush fff0f5|lawn green 7cfc00|lemon chiffon fffacd|light blue add8e6|light coral f08080|light cyan e0ffff|light goldenrod yellow fafad2|light gray d3d3d3|light green 90ee90|light pink ffb6c1|light salmon ffa07a|light sea green 20b2aa|light sky blue 87cefa|light slate gray 778899|light steel blue b0c4de|light yellow ffffe0|lime 00ff00|lime green 32cd32|linen faf0e6|magenta ff00ff|maroon 800000|medium aquamarine 66cdaa|medium blue 0000cd|medium orchid ba55d3|medium purple 9370db|medium sea green 3cb371|medium slate blue 7b68ee|medium spring green 00fa9a|medium turquoise 48d1cc|medium violet red c71585|midnight blue 191970|mint cream f5fffa|misty rose ffe4e1|moccasin ffe4b5|navajo white ffdead|navy 000080|old lace fdf5e6|olive 808000|olive drab 6b8e23|orange ffa500|orange red ff4500|orchid da70d6|pale goldenrod eee8aa|pale green 98fb98|pale turquoise afeeee|pale violet red db7093|papaya whip ffefd5|peach puff ffdab9|peru cd853f|pink ffc0cb|plum dda0dd|powder blue b0e0e6|purple 800080|rebecca purple 663399|red ff0000|rosy brown bc8f8f|royal blue 4169e1|saddle brown 8b4513|salmon fa8072|sandy brown f4a460|sea green 2e8b57|sea shell fff5ee|sienna a0522d|silver c0c0c0|sky blue 87ceeb|slate blue 6a5acd|slate gray 708090|snow fffafa|spring green 00ff7f|steel blue 4682b4|tan d2b48c|teal 008080|thistle d8bfd8|tomato ff6347|turquoise 40e0d0|violet ee82ee|wheat f5deb3|white ffffff|white smoke f5f5f5|yellow ffff00|yellow green 9acd32";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
}

pub fn short(number: f64, places: i32) -> String {
    let scale = 10f64.powi(places);
    let number = (number * scale).round() / scale;
    if number == 0.0 { "0".into() } else { number.to_string() }
}

fn byte(part: f64) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn straight(part: f64) -> f64 {
    if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
}

fn curved(part: f64) -> f64 {
    if part <= 0.003_130_8 { part * 12.92 } else { 1.055 * part.powf(1.0 / 2.4) - 0.055 }
}

fn hue_of(r: f64, g: f64, b: f64) -> f64 {
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let wide = high - low;
    if wide == 0.0 {
        return 0.0;
    }
    let sixth = if high == r {
        ((g - b) / wide).rem_euclid(6.0)
    } else if high == g {
        (b - r) / wide + 2.0
    } else {
        (r - g) / wide + 4.0
    };
    sixth * 60.0
}

impl Rgba {
    pub fn new(r: f64, g: f64, b: f64) -> Rgba {
        Rgba { r, g, b, a: 1.0 }
    }

    pub fn solid(self) -> Rgba {
        Rgba { a: 1.0, ..self }
    }

    pub fn hex(self) -> String {
        let plain = format!("#{:02x}{:02x}{:02x}", byte(self.r), byte(self.g), byte(self.b));
        if byte(self.a) == 255 { plain } else { format!("{plain}{:02x}", byte(self.a)) }
    }

    pub fn from_hex(text: &str) -> Option<Rgba> {
        let digits = text.strip_prefix('#').unwrap_or(text);
        if !matches!(digits.len(), 3 | 4 | 6 | 8) || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let wide = if digits.len() < 5 { digits.chars().flat_map(|digit| [digit, digit]).collect() } else { digits.to_string() };
        let part = |at: usize| wide.get(at..at + 2).map_or(Some(1.0), |two| u8::from_str_radix(two, 16).ok().map(|part| f64::from(part) / 255.0));
        Some(Rgba { r: part(0)?, g: part(2)?, b: part(4)?, a: part(6)? })
    }

    pub fn tone(self) -> Tone {
        let (high, low) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        Tone { h: hue_of(self.r, self.g, self.b), s: if high == 0.0 { 0.0 } else { (high - low) / high }, v: high, a: self.a }
    }

    pub fn hsl(self) -> (f64, f64, f64) {
        let (high, low) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let light = (high + low) / 2.0;
        let rest = 1.0 - (2.0 * light - 1.0).abs();
        (hue_of(self.r, self.g, self.b), if rest < 1e-9 { 0.0 } else { (high - low) / rest }, light)
    }

    pub fn from_hsl(h: f64, s: f64, l: f64) -> Rgba {
        let v = l + s * l.min(1.0 - l);
        Tone { h, s: if v == 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) }, v, a: 1.0 }.rgba()
    }

    pub fn oklab(self) -> (f64, f64, f64) {
        let (r, g, b) = (straight(self.r), straight(self.g), straight(self.b));
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_994_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        (
            0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
            1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
            0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
        )
    }

    fn from_oklab(light: f64, a: f64, b: f64) -> Rgba {
        let l = (light + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m = (light - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s = (light - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        Rgba::new(
            curved(4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s),
            curved(-1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s),
            curved(-0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s),
        )
    }

    pub fn oklch(self) -> (f64, f64, f64) {
        let (l, a, b) = self.oklab();
        let c = a.hypot(b);
        (l, c, if c < 0.0005 { 0.0 } else { b.atan2(a).to_degrees().rem_euclid(360.0) })
    }

    pub fn from_oklch(l: f64, c: f64, h: f64) -> Rgba {
        let made = |c: f64| Rgba::from_oklab(l, c * h.to_radians().cos(), c * h.to_radians().sin());
        let fits = |color: Rgba| [color.r, color.g, color.b].iter().all(|part| (-0.002..=1.002).contains(part));
        let (mut low, mut high) = (0.0, c);
        if !fits(made(c)) {
            for _ in 0..18 {
                let middle = (low + high) / 2.0;
                if fits(made(middle)) {
                    low = middle;
                } else {
                    high = middle;
                }
            }
        } else {
            low = c;
        }
        let found = made(low);
        Rgba::new(found.r.clamp(0.0, 1.0), found.g.clamp(0.0, 1.0), found.b.clamp(0.0, 1.0))
    }

    pub fn cmyk(self) -> [f64; 4] {
        let black = 1.0 - self.r.max(self.g).max(self.b);
        let part = |part: f64| if black >= 1.0 { 0.0 } else { (1.0 - part - black) / (1.0 - black) };
        [part(self.r), part(self.g), part(self.b), black]
    }

    pub fn from_cmyk([c, m, y, k]: [f64; 4]) -> Rgba {
        let part = |part: f64| (1.0 - part) * (1.0 - k);
        Rgba::new(part(c), part(m), part(y))
    }

    pub fn write(self, format: &str) -> String {
        let clear = if byte(self.a) == 255 { String::new() } else { format!(" / {}%", short(self.a * 100.0, 0)) };
        let part = |part: f64| short(part * 100.0, 0);
        match format {
            "rgb" => format!("rgb({} {} {}{clear})", byte(self.r), byte(self.g), byte(self.b)),
            "hsl" => {
                let (h, s, l) = self.hsl();
                format!("hsl({} {}% {}%{clear})", short(h, 0), part(s), part(l))
            }
            "hsb" => {
                let tone = self.tone();
                format!("hsb({} {}% {}%{clear})", short(tone.h, 0), part(tone.s), part(tone.v))
            }
            "oklch" => {
                let (l, c, h) = self.oklch();
                format!("oklch({} {} {}{clear})", short(l, 3), short(c, 3), short(h, 1))
            }
            "cmyk" => {
                let [c, m, y, k] = self.cmyk();
                format!("cmyk({}% {}% {}% {}%{clear})", part(c), part(m), part(y), part(k))
            }
            _ => self.hex(),
        }
    }

    pub fn over(self, under: Rgba) -> Rgba {
        let part = |top: f64, low: f64| top * self.a + low * (1.0 - self.a);
        Rgba::new(part(self.r, under.r), part(self.g, under.g), part(self.b, under.b))
    }

    pub fn mix(self, other: Rgba, share: f64) -> Rgba {
        let part = |one: f64, two: f64| one + (two - one) * share;
        Rgba { r: part(self.r, other.r), g: part(self.g, other.g), b: part(self.b, other.b), a: part(self.a, other.a) }
    }

    pub fn glow(self) -> f64 {
        0.2126 * straight(self.r) + 0.7152 * straight(self.g) + 0.0722 * straight(self.b)
    }

    pub fn contrast(self, other: Rgba) -> f64 {
        let (one, two) = (self.over(other).glow() + 0.05, other.glow() + 0.05);
        one.max(two) / one.min(two)
    }

    pub fn dark(self) -> bool {
        self.over(Rgba::new(1.0, 1.0, 1.0)).glow() < 0.36
    }

    pub fn turned(self, by: f64) -> Rgba {
        let (l, c, h) = self.oklch();
        Rgba::from_oklch(l, c, (h + by).rem_euclid(360.0))
    }

    pub fn fixed(self, other: Rgba, want: f64) -> Option<Rgba> {
        let (l, c, h) = self.oklch();
        let good = |light: f64| Some(Rgba::from_hex(&Rgba::from_oklch(light, c, h).hex())?).filter(|color| color.contrast(other) >= want);
        (0..=200).map(|step| f64::from(step) / 200.0).find_map(|far| {
            let (down, up) = (l - far, l + far);
            (down >= 0.0).then(|| good(down)).flatten().or_else(|| (up <= 1.0).then(|| good(up)).flatten())
        })
    }

    pub fn shades(self) -> Vec<(u16, Rgba)> {
        let (light, c, h) = self.oklch();
        let near = STEPS.iter().enumerate().min_by(|one, two| (one.1 .1 - light).abs().total_cmp(&(two.1 .1 - light).abs())).map_or(5, |(at, _)| at);
        STEPS
            .iter()
            .enumerate()
            .map(|(at, (step, l))| {
                let pale = 1.0 - ((l - 0.62).abs() / 0.36).powi(2) * 0.8;
                (*step, if at == near { self.solid() } else { Rgba::from_oklch(*l, c * pale.max(0.12), h) })
            })
            .collect()
    }

    pub fn name(self) -> String {
        let far = |other: Rgba| {
            let (one, two) = (self.oklab(), other.oklab());
            (one.0 - two.0).powi(2) + (one.1 - two.1).powi(2) + (one.2 - two.2).powi(2)
        };
        let near = names().min_by(|one, two| far(one.1).total_cmp(&far(two.1))).map_or("black", |(name, _)| name);
        let mut letters = near.chars();
        letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
    }
}

impl Tone {
    pub fn rgba(self) -> Rgba {
        let part = |shift: f64| {
            let k = (shift + self.h / 60.0).rem_euclid(6.0);
            self.v - self.v * self.s * k.min(4.0 - k).clamp(0.0, 1.0)
        };
        Rgba { r: part(5.0), g: part(3.0), b: part(1.0), a: self.a }
    }
}

fn names() -> impl Iterator<Item = (&'static str, Rgba)> {
    NAMES.split('|').filter_map(|one| one.rsplit_once(' ')).filter_map(|(name, code)| Some((name, Rgba::from_hex(code)?)))
}

pub fn parse(text: &str) -> Option<Rgba> {
    let text = text.trim().trim_end_matches(';').to_ascii_lowercase();
    if let Some(color) = Rgba::from_hex(&text) {
        return Some(color);
    }
    let Some((kind, rest)) = text.split_once('(') else {
        let plain: String = text.chars().filter(|c| c.is_ascii_alphabetic()).collect::<String>().replace("grey", "gray");
        if plain == "transparent" {
            return Some(Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 });
        }
        return names().find(|(name, _)| name.replace(' ', "") == plain).map(|(_, color)| color);
    };
    let words: Vec<&str> = rest.strip_suffix(')')?.split([',', ' ', '/']).filter(|word| !word.is_empty()).collect();
    let number = |at: usize, whole: f64| -> Option<f64> {
        let word = words.get(at)?;
        let found: f64 = match word.strip_suffix('%') {
            Some(part) => part.parse::<f64>().ok()? / 100.0,
            None => word.trim_end_matches("deg").parse::<f64>().ok()? / whole,
        };
        found.is_finite().then_some(found)
    };
    let part = |at: usize, whole: f64| number(at, whole).map(|part| part.clamp(0.0, 1.0));
    let turn = |at: usize| number(at, 1.0).map(|turn| turn.rem_euclid(360.0));
    let kind = kind.trim();
    let count = if kind.ends_with("cmyk") { 4 } else { 3 };
    if words.len() < count || words.len() > count + 1 {
        return None;
    }
    let color = match kind {
        "rgb" | "rgba" => Rgba::new(part(0, 255.0)?, part(1, 255.0)?, part(2, 255.0)?),
        "hsl" | "hsla" => Rgba::from_hsl(turn(0)?, part(1, 100.0)?, part(2, 100.0)?),
        "hsb" | "hsv" => Tone { h: turn(0)?, s: part(1, 100.0)?, v: part(2, 100.0)?, a: 1.0 }.rgba(),
        "hwb" => {
            let (white, black) = (part(1, 100.0)?, part(2, 100.0)?);
            let all = (white + black).max(1.0);
            let v = 1.0 - black / all;
            Tone { h: turn(0)?, s: if v <= 0.0 { 0.0 } else { (1.0 - white / all / v).max(0.0) }, v, a: 1.0 }.rgba()
        }
        "oklch" => {
            let chroma = if words[1].ends_with('%') { number(1, 1.0)? * 0.4 } else { number(1, 1.0)? };
            Rgba::from_oklch(part(0, 1.0)?, chroma.clamp(0.0, 0.5), turn(2)?)
        }
        "cmyk" | "device-cmyk" => Rgba::from_cmyk([part(0, 100.0)?, part(1, 100.0)?, part(2, 100.0)?, part(3, 100.0)?]),
        _ => return None,
    };
    let clear = if words.len() > count { part(count, 1.0)? } else { 1.0 };
    Some(Rgba { a: clear, ..color })
}

pub const KINDS: [&str; 3] = ["linear", "radial", "conic"];

#[derive(Clone, Debug, PartialEq)]
pub struct Blend {
    pub kind: usize,
    pub angle: f64,
    pub stops: Vec<(Rgba, f64)>,
}

impl Blend {
    pub fn around(color: Rgba) -> Blend {
        Blend { kind: 0, angle: 90.0, stops: vec![(color, 0.0), (Rgba { a: color.a, ..color.turned(70.0) }, 1.0)] }
    }

    pub fn parse(text: &str) -> Option<Blend> {
        let text = text.trim();
        let (kind, rest) = text.split_once("-gradient(")?;
        let kind = KINDS.iter().position(|known| *known == kind)?;
        let (mut parts, mut deep, mut from) = (Vec::new(), 0, 0);
        let inner = rest.strip_suffix(')')?;
        for (at, letter) in inner.char_indices() {
            match letter {
                '(' => deep += 1,
                ')' => deep -= 1,
                ',' if deep == 0 => {
                    parts.push(inner[from..at].trim());
                    from = at + 1;
                }
                _ => {}
            }
        }
        parts.push(inner[from..].trim());
        let stop = |part: &str| -> Option<(Rgba, Option<f64>)> {
            if let Some(color) = parse(part) {
                return Some((color, None));
            }
            let (color, at) = part.rsplit_once(' ')?;
            Some((parse(color)?, Some(at.strip_suffix('%')?.parse::<f64>().ok()?.clamp(0.0, 100.0) / 100.0)))
        };
        let first = *parts.first()?;
        let led = stop(first).is_none();
        let angle = first.rsplit(' ').next().and_then(|word| word.strip_suffix("deg")).and_then(|word| word.parse::<f64>().ok()).filter(|angle| led && angle.is_finite());
        let found: Vec<(Rgba, Option<f64>)> = parts.into_iter().skip(usize::from(led)).map(stop).collect::<Option<_>>()?;
        if found.len() < 2 {
            return None;
        }
        let last = (found.len() - 1) as f64;
        let stops = found.into_iter().enumerate().map(|(at, (color, place))| (color, place.unwrap_or(at as f64 / last))).collect();
        let mut made = Blend { kind, angle: angle.unwrap_or(if kind == 0 { 180.0 } else { 0.0 }).rem_euclid(360.0), stops };
        made.sort();
        Some(made)
    }

    fn sort(&mut self) {
        self.stops.sort_by(|one, two| one.1.total_cmp(&two.1));
    }

    fn list(&self, format: &str) -> String {
        self.stops.iter().map(|(color, at)| format!("{} {}%", color.write(format), short(at * 100.0, 0))).collect::<Vec<_>>().join(", ")
    }

    pub fn write(&self, format: &str) -> String {
        let angle = short(self.angle, 0);
        let lead = match self.kind {
            1 => "radial-gradient(circle".into(),
            2 => format!("conic-gradient(from {angle}deg"),
            _ => format!("linear-gradient({angle}deg"),
        };
        format!("{lead}, {})", self.list(format))
    }

    pub fn bar(&self) -> String {
        format!("linear-gradient(90deg, {})", self.list("hex"))
    }

    pub fn at(&self, place: f64) -> Rgba {
        let after = self.stops.iter().position(|(_, at)| *at >= place);
        match after {
            Some(0) => self.stops[0].0,
            None => self.stops[self.stops.len() - 1].0,
            Some(at) => {
                let ((one, from), (two, to)) = (self.stops[at - 1], self.stops[at]);
                one.mix(two, if to > from { (place - from) / (to - from) } else { 1.0 })
            }
        }
    }

    pub fn add(&mut self, place: f64) -> usize {
        let place = place.clamp(0.0, 1.0);
        let at = self.stops.iter().filter(|(_, at)| *at <= place).count();
        self.stops.insert(at, (self.at(place), place));
        at
    }

    pub fn shift(&mut self, stop: usize, place: f64) -> usize {
        let (color, _) = self.stops.remove(stop);
        let place = (place.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        let at = self.stops.iter().filter(|(_, at)| *at < place).count();
        let same = self.stops.iter().filter(|(_, at)| *at == place).count();
        let at = stop.clamp(at, at + same);
        self.stops.insert(at, (color, place));
        at
    }

    pub fn flip(&mut self) {
        self.stops.reverse();
        self.stops.iter_mut().for_each(|(_, at)| *at = 1.0 - *at);
    }
}
