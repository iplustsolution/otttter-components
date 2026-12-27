use std::f64::consts::PI;

const SIDE: usize = 16;
const EIGHTY_THREE: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz#$%*+,-.:;=?@[]^_{|}~";
const SIXTY_FOUR: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

type Paint = [f64; 3];

fn digits(text: &[u8]) -> Option<usize> {
    text.iter().try_fold(0, |sum, letter| EIGHTY_THREE.iter().position(|known| known == letter).map(|at| sum * 83 + at))
}

fn linear(value: usize) -> f64 {
    let value = value as f64 / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn shown(value: f64) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let value = if value <= 0.003_130_8 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 };
    (value * 255.0).round() as u8
}

fn blurhash(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    let size = digits(text.get(..1)?)?;
    let (across, down) = (size % 9 + 1, size / 9 + 1);
    if text.len() < 6 || text.len() != 4 + 2 * across * down {
        return None;
    }
    let most = (digits(&text[1..2])? + 1) as f64 / 166.0;
    let first = digits(&text[2..6])?;
    let mut parts: Vec<Paint> = vec![[linear(first >> 16 & 255), linear(first >> 8 & 255), linear(first & 255)]];
    let part = |value: usize| {
        let value = (value as f64 - 9.0) / 9.0;
        value * value.abs() * most
    };
    for at in 1..across * down {
        let value = digits(&text[4 + at * 2..6 + at * 2])?;
        parts.push([part(value / 361), part(value / 19 % 19), part(value % 19)]);
    }
    let mut out = Vec::with_capacity(SIDE * SIDE * 3);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let mut paint = [0.0; 3];
            for (at, own) in parts.iter().enumerate() {
                let wave = (PI * x as f64 * (at % across) as f64 / SIDE as f64).cos() * (PI * y as f64 * (at / across) as f64 / SIDE as f64).cos();
                paint.iter_mut().zip(own).for_each(|(sum, own)| *sum += own * wave);
            }
            out.extend(paint.map(shown));
        }
    }
    Some(out)
}

fn unpacked(text: &str) -> Option<Vec<u8>> {
    let (mut held, mut bits, mut out) = (0u32, 0, Vec::new());
    for letter in text.trim_end_matches('=').bytes() {
        let letter = match letter {
            b'-' => b'+',
            b'_' => b'/',
            letter => letter,
        };
        held = held << 6 | SIXTY_FOUR.iter().position(|known| *known == letter)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits & 255) as u8);
        }
    }
    Some(out)
}

pub fn packed(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for three in bytes.chunks(3) {
        let held = three.iter().fold(0u32, |held, byte| held << 8 | u32::from(*byte)) << (8 * (3 - three.len()));
        for at in 0..4 {
            out.push(if at <= three.len() { char::from(SIXTY_FOUR[(held >> (18 - at * 6) & 63) as usize]) } else { '=' });
        }
    }
    out
}

struct Waves {
    across: usize,
    down: usize,
    sizes: Vec<f64>,
}

impl Waves {
    fn read(bytes: &[u8], next: &mut usize, across: usize, down: usize, scale: f64) -> Option<Waves> {
        let mut sizes = Vec::new();
        for y in 0..down {
            for _ in (usize::from(y == 0)..).take_while(|x| x * down < across * (down - y)) {
                let four = bytes.get(*next >> 1)? >> ((*next & 1) << 2) & 15;
                sizes.push((f64::from(four) / 7.5 - 1.0) * scale);
                *next += 1;
            }
        }
        Some(Waves { across, down, sizes })
    }

    fn at(&self, x: f64, y: f64) -> f64 {
        let mut sizes = self.sizes.iter();
        let mut sum = 0.0;
        for down in 0..self.down {
            for across in (usize::from(down == 0)..).take_while(|across| across * self.down < self.across * (self.down - down)) {
                sum += sizes.next().copied().unwrap_or_default() * (PI * x * across as f64).cos() * (PI * y * down as f64).cos() * 2.0;
            }
        }
        sum
    }
}

fn thumbhash(text: &str) -> Option<Vec<u8>> {
    let bytes = unpacked(text)?;
    if !(5..=40).contains(&bytes.len()) {
        return None;
    }
    let head = u32::from(bytes[0]) | u32::from(bytes[1]) << 8 | u32::from(bytes[2]) << 16;
    let tail = u32::from(bytes[3]) | u32::from(bytes[4]) << 8;
    let six = |from: u32, shift: u32| f64::from(from >> shift & 63);
    let (light, warm, green) = (six(head, 0) / 63.0, six(head, 6) / 31.5 - 1.0, six(head, 12) / 31.5 - 1.0);
    let clear = head >> 23 == 1;
    let (short, long) = ((tail & 7) as usize, if clear { 5 } else { 7 });
    let (across, down) = if tail >> 15 == 1 { (long, short) } else { (short, long) };
    let body = bytes.get(if clear { 6 } else { 5 }..)?;
    let mut next = 0;
    let lights = Waves::read(body, &mut next, across.max(3), down.max(3), f64::from(head >> 18 & 31) / 31.0)?;
    let warms = Waves::read(body, &mut next, 3, 3, six(tail, 3) / 63.0 * 1.25)?;
    let greens = Waves::read(body, &mut next, 3, 3, six(tail, 9) / 63.0 * 1.25)?;
    let mut out = Vec::with_capacity(SIDE * SIDE * 3);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (x, y) = ((x as f64 + 0.5) / SIDE as f64, (y as f64 + 0.5) / SIDE as f64);
            let (light, warm, green) = (light + lights.at(x, y), warm + warms.at(x, y), green + greens.at(x, y));
            let blue = light - 2.0 / 3.0 * warm;
            let red = (3.0 * light - blue + green) / 2.0;
            out.extend([red, red - green, blue].map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    Some(out)
}

pub fn preview(text: &str) -> Option<String> {
    let pixels = blurhash(text).or_else(|| thumbhash(text))?;
    let long = 54 + pixels.len() as u32;
    let mut file = b"BM".to_vec();
    for number in [long, 0, 54, 40, SIDE as u32, SIDE as u32, 1 | 24 << 16, 0, pixels.len() as u32, 2835, 2835, 0, 0] {
        file.extend(number.to_le_bytes());
    }
    for row in pixels.chunks(SIDE * 3).rev() {
        file.extend(row.chunks(3).flat_map(|pixel| [pixel[2], pixel[1], pixel[0]]));
    }
    Some(format!("data:image/bmp;base64,{}", packed(&file)))
}
