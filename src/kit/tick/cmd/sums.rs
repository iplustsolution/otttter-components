const DEEPEST: usize = 24;
const LONGEST: usize = 160;

const UNITS: [(&str, u8, f64); 58] = [
    ("mm", 0, 0.001), ("cm", 0, 0.01), ("m", 0, 1.0), ("meter", 0, 1.0), ("meters", 0, 1.0), ("km", 0, 1000.0), ("in", 0, 0.0254), ("inch", 0, 0.0254), ("inches", 0, 0.0254), ("ft", 0, 0.3048), ("feet", 0, 0.3048),
    ("yd", 0, 0.9144), ("mi", 0, 1609.344), ("mile", 0, 1609.344), ("miles", 0, 1609.344), ("nmi", 0, 1852.0),
    ("mg", 1, 0.000_001), ("g", 1, 0.001), ("kg", 1, 1.0), ("t", 1, 1000.0), ("oz", 1, 0.028_349_523_125), ("lb", 1, 0.453_592_37), ("lbs", 1, 0.453_592_37), ("st", 1, 6.350_293_18),
    ("ms", 2, 0.001), ("s", 2, 1.0), ("sec", 2, 1.0), ("min", 2, 60.0), ("minutes", 2, 60.0), ("h", 2, 3600.0), ("hour", 2, 3600.0), ("hours", 2, 3600.0), ("d", 2, 86400.0), ("day", 2, 86400.0), ("days", 2, 86400.0), ("week", 2, 604_800.0), ("weeks", 2, 604_800.0),
    ("b", 3, 1.0), ("kb", 3, 1e3), ("mb", 3, 1e6), ("gb", 3, 1e9), ("tb", 3, 1e12), ("kib", 3, 1024.0), ("mib", 3, 1_048_576.0), ("gib", 3, 1_073_741_824.0),
    ("ml", 4, 0.001), ("l", 4, 1.0), ("cup", 4, 0.236_588_236_5), ("cups", 4, 0.236_588_236_5), ("gal", 4, 3.785_411_784), ("floz", 4, 0.029_573_529_562_5),
    ("c", 5, 0.0), ("°c", 5, 0.0), ("celsius", 5, 0.0), ("f", 5, 1.0), ("°f", 5, 1.0), ("fahrenheit", 5, 1.0), ("k", 5, 2.0),
];

struct Reader {
    text: Vec<char>,
    at: usize,
    deep: usize,
    work: bool,
}

impl Reader {
    fn skip(&mut self) {
        while self.text.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip();
        self.text.get(self.at).copied()
    }

    fn take(&mut self, wanted: &[char]) -> Option<char> {
        let found = self.peek().filter(|c| wanted.contains(c))?;
        self.at += 1;
        Some(found)
    }

    fn word(&mut self, word: &str) -> bool {
        self.skip();
        let long = word.chars().count();
        let same = self.text[self.at..].iter().take(long).copied().eq(word.chars());
        let ends = self.text.get(self.at + long).map_or(true, |c| !c.is_alphabetic());
        if same && ends {
            self.at += long;
        }
        same && ends
    }

    fn sum(&mut self) -> Option<f64> {
        let (mut left, _) = self.product()?;
        while let Some(sign) = self.take(&['+', '-', '−']) {
            self.work = true;
            let (right, share) = self.product()?;
            let right = if share { left * right } else { right };
            left = if sign == '+' { left + right } else { left - right };
        }
        Some(left)
    }

    fn product(&mut self) -> Option<(f64, bool)> {
        let (mut left, mut share) = self.power()?;
        loop {
            if self.word("of") {
                self.work = true;
                left *= self.power()?.0;
                share = false;
                continue;
            }
            let Some(sign) = self.take(&['*', '×', '·', '/', '÷']) else { return Some((left, share)) };
            self.work = true;
            let right = self.power()?.0;
            left = if matches!(sign, '/' | '÷') { left / right } else { left * right };
            share = false;
        }
    }

    fn power(&mut self) -> Option<(f64, bool)> {
        self.deep += 1;
        if self.deep > DEEPEST {
            return None;
        }
        let made = if self.take(&['-', '−']).is_some() {
            let (value, share) = self.power()?;
            (-value, share)
        } else {
            let base = self.atom()?;
            if self.take(&['^']).is_some() {
                self.work = true;
                (base.powf(self.power()?.0), false)
            } else if self.take(&['%']).is_some() {
                self.work = true;
                (base / 100.0, true)
            } else {
                (base, false)
            }
        };
        self.deep -= 1;
        Some(made)
    }

    fn atom(&mut self) -> Option<f64> {
        if self.take(&['(']).is_some() {
            let inside = self.sum()?;
            self.take(&[')'])?;
            return Some(inside);
        }
        for (name, run) in [("sqrt", f64::sqrt as fn(f64) -> f64), ("round", f64::round), ("abs", f64::abs), ("floor", f64::floor), ("ceil", f64::ceil)] {
            let start = self.at;
            if self.word(name) {
                if self.peek() != Some('(') {
                    self.at = start;
                    return None;
                }
                self.work = true;
                return self.atom().map(run);
            }
        }
        if self.word("pi") || self.word("π") {
            return Some(std::f64::consts::PI);
        }
        self.number()
    }

    fn number(&mut self) -> Option<f64> {
        self.skip();
        let mut digits = String::new();
        while let Some(c) = self.text.get(self.at).copied() {
            match c {
                '0'..='9' | '.' => digits.push(c),
                ',' if self.text.get(self.at + 1..self.at + 4).is_some_and(|next| next.iter().all(char::is_ascii_digit)) => {}
                _ => break,
            }
            self.at += 1;
        }
        digits.parse().ok()
    }
}

fn worth(text: &str) -> Option<(f64, bool)> {
    let text: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    if text.is_empty() || text.len() > LONGEST {
        return None;
    }
    let mut reader = Reader { text, at: 0, deep: 0, work: false };
    let value = reader.sum()?;
    (reader.peek().is_none() && value.is_finite()).then_some((value, reader.work))
}

pub fn shown(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    if value.abs() >= 1e15 || (value != 0.0 && value.abs() < 1e-6) {
        return format!("{value:e}");
    }
    let size = value.abs().log10().max(0.0) as usize;
    let text = format!("{value:.*}", 12usize.saturating_sub(size).min(10));
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let (sign, whole) = whole.strip_prefix('-').map_or(("", whole), |whole| ("-", whole));
    let mut out = String::from(sign);
    for (at, c) in whole.chars().enumerate() {
        if at > 0 && (whole.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    let part = part.trim_end_matches('0');
    if part.is_empty() {
        out
    } else {
        format!("{out}.{part}")
    }
}

fn kelvin(value: f64, kind: f64) -> f64 {
    match kind as u8 {
        0 => value + 273.15,
        1 => (value - 32.0) / 1.8 + 273.15,
        _ => value,
    }
}

fn turned(text: &str) -> Option<String> {
    let text = text.trim().to_lowercase();
    let (left, to) = [" in ", " to ", " as "].iter().find_map(|word| text.rsplit_once(word))?;
    let left = left.trim();
    let cut = left.char_indices().rev().take_while(|(_, c)| c.is_alphabetic() || *c == '°').last().map(|(at, _)| at)?;
    let (number, from) = left.split_at(cut);
    let unit = |name: &str| UNITS.iter().find(|(known, ..)| *known == name.trim());
    let ((_, kind, from), (name, other, into)) = (unit(from)?, unit(to)?);
    if kind != other {
        return None;
    }
    let value = worth(number)?.0;
    let value = if *kind == 5 {
        let base = kelvin(value, *from);
        match *into as u8 {
            0 => base - 273.15,
            1 => (base - 273.15) * 1.8 + 32.0,
            _ => base,
        }
    } else {
        value * from / into
    };
    let rounded = (value * 1e6).round() / 1e6;
    Some(format!("{} {name}", shown(if rounded == 0.0 { value } else { rounded })))
}

pub fn answer(text: &str, asked: bool) -> Option<String> {
    let text = text.trim();
    if let Some(text) = turned(text) {
        return Some(text);
    }
    worth(text).filter(|(_, work)| *work || asked).map(|(value, _)| shown(value))
}
