const LETTERS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. *";
const WIDE: [&str; 40] = [
    "000110100", "100100001", "001100001", "101100000", "000110001", "100110000", "001110000", "000100101", "100100100", "001100100", "100001001", "001001001", "101001000", "000011001", "100011000", "001011000", "000001101", "100001100", "001001100",
    "000011100", "100000011", "001000011", "101000010", "000010011", "100010010", "001010010", "000000111", "100000110", "001000110", "000010110", "110000001", "011000001", "111000000", "010010001", "110010000", "011010000", "010000101", "110000100",
    "011000100", "010010100",
];
const LONGEST: usize = 24;

pub fn coded(text: &str) -> String {
    text.trim().to_uppercase().chars().filter(|letter| *letter != '*' && LETTERS.contains(*letter)).take(LONGEST).collect()
}

pub fn stripes(text: &str) -> Vec<(u32, u32)> {
    let mut at = 0;
    let mut bars = Vec::new();
    for letter in format!("*{}*", coded(text)).chars() {
        let Some(wide) = LETTERS.find(letter).and_then(|place| WIDE.get(place)) else { continue };
        for (step, mark) in wide.bytes().enumerate() {
            let width = if mark == b'1' { 3 } else { 1 };
            if step % 2 == 0 {
                bars.push((at, width));
            }
            at += width;
        }
        at += 1;
    }
    bars
}

pub fn svg(text: &str) -> String {
    let bars = stripes(text);
    let wide = bars.last().map_or(1, |(at, width)| at + width);
    let path: String = bars.iter().map(|(at, width)| format!("M{at} 0h{width}v40h-{width}z")).collect();
    format!("<svg viewBox=\"0 0 {wide} 40\" preserveAspectRatio=\"none\" shape-rendering=\"crispEdges\" aria-hidden=\"true\"><path d=\"{path}\" fill=\"currentColor\"/></svg>")
}
