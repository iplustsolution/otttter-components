#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Soft,
    Duotone,
    Line,
    Iso,
}

impl Style {
    pub fn named(name: &str) -> Style {
        match name.trim() {
            "duotone" | "duo" => Style::Duotone,
            "line" | "outline" => Style::Line,
            "iso" | "theatre" | "layers" => Style::Iso,
            _ => Style::Soft,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Style::Soft => "soft",
            Style::Duotone => "duotone",
            Style::Line => "line",
            Style::Iso => "iso",
        }
    }
}

const MOTIONS: [(char, &str); 11] = [
    ('b', "bob"),
    ('s', "sway"),
    ('k', "blink"),
    ('d', "drift"),
    ('p', "pulse"),
    ('r', "turn"),
    ('w', "draw"),
    ('z', "rise"),
    ('y', "breathe"),
    ('f', "flicker"),
    ('t', "twinkle"),
];

const EDGE: &str = "color-mix(in oklab,var(--sc-h) 46%,var(--sc-e))";

enum Paint {
    Fill(&'static str, &'static str),
    Stroke(&'static str, &'static str),
    Both(&'static str, &'static str, &'static str),
    Dash(&'static str),
}

#[derive(Clone, Copy)]
struct Place {
    near: bool,
    small: bool,
}

const INK: &str = "var(--sc-i)";
const HUE: &str = "var(--sc-h)";
const DEEP: &str = "var(--sc-d)";
const PAPER: &str = "var(--sc-p)";
const TINT: &str = "var(--sc-t)";
const PALE: &str = "var(--sc-u)";
const FAINT: &str = "var(--sc-l)";

fn paint(style: Style, role: char, near: bool) -> Option<Paint> {
    use Paint::{Both, Dash, Fill, Stroke};
    Some(match (style, role) {
        (Style::Line, 'P' | 'p' | 'B' | 'T' | 't') => Both(PAPER, INK, "1.8"),
        (Style::Line, 'H' | 'D') => Both(PALE, HUE, "2"),
        (Style::Line, 'Q' | 'q') => Fill(HUE, "1"),
        (Style::Line, 'V') => Fill(PAPER, ".6"),
        (Style::Line, 'L' | 'S' | 'G' | 'g') => return None,
        (Style::Line, 'I') => Fill(FAINT, "1"),
        (Style::Line, 'J') => Both(PALE, INK, "1.8"),
        (Style::Line, 'l') => Stroke(FAINT, "2.2"),
        (Style::Line, 'i') => Stroke(INK, "2"),
        (Style::Line, 'h' | 'd' | 'w') => Stroke(HUE, "2.2"),
        (Style::Duotone, 'P') if near => Fill("var(--sc-v)", "1"),
        (Style::Duotone, 'P' | 'p') => Fill(PALE, "1"),
        (Style::Duotone, 'T') => Fill("color-mix(in oklab,var(--sc-h) 46%,var(--sc-p))", "1"),
        (Style::Duotone, 't') => Fill("var(--sc-v)", "1"),
        (Style::Duotone, 'B') => Fill(TINT, "1"),
        (Style::Duotone, 'I') => Fill(HUE, ".26"),
        (Style::Duotone, 'l') => Stroke("color-mix(in oklab,var(--sc-h) 34%,transparent)", "3"),
        (Style::Duotone, 'i') => Stroke(DEEP, "2.4"),
        (_, 'P') => Both(PAPER, "var(--sc-k)", "1"),
        (_, 'p') => Fill(PAPER, "1"),
        (_, 'q') => Fill("var(--sc-w)", "1"),
        (_, 'Q') => Fill(HUE, "1"),
        (_, 'T') => Fill(TINT, "1"),
        (_, 't') => Fill(PALE, "1"),
        (_, 'B') => Fill("var(--sc-b)", "1"),
        (_, 'H') => Fill(HUE, "1"),
        (_, 'D') => Fill(DEEP, "1"),
        (_, 'I') => Fill(FAINT, "1"),
        (_, 'J') => Fill("var(--sc-j)", "1"),
        (_, 'V') => Fill(PAPER, ".55"),
        (_, 'L') => Fill("#fff", ".24"),
        (_, 'S') => Fill("#0c0a09", ".1"),
        (_, 'G') => Fill("var(--sc-g)", "1"),
        (_, 'l') => Stroke(FAINT, "3"),
        (_, 'i') => Stroke(INK, "2.4"),
        (_, 'h') => Stroke(HUE, "3"),
        (_, 'd') => Stroke(DEEP, "3"),
        (_, 'w') => Stroke("var(--sc-w)", "3"),
        (_, 'g') => Stroke("rgb(255 255 255/.3)", "1.2"),
        (_, 'o') => Dash(HUE),
        _ => return None,
    })
}

fn numbers(text: &str) -> [f64; 5] {
    let mut out = [0.0; 5];
    for (slot, word) in out.iter_mut().zip(text.split_whitespace()) {
        *slot = word.parse().unwrap_or(0.0);
    }
    out
}

fn trace(shape: &str) -> String {
    let shape = shape.trim();
    let Some(kind) = shape.chars().next() else { return String::new() };
    let [a, b, c, d, e] = numbers(&shape[1..]);
    match kind {
        'r' if e > 0.0 => {
            let (across, down) = (c - 2.0 * e, d - 2.0 * e);
            format!("M{} {b}h{across}a{e} {e} 0 0 1 {e} {e}v{down}a{e} {e} 0 0 1-{e} {e}h-{across}a{e} {e} 0 0 1-{e}-{e}v-{down}a{e} {e} 0 0 1 {e}-{e}z", a + e)
        }
        'r' => format!("M{a} {b}h{c}v{d}h-{c}z"),
        'c' => format!("M{} {b}a{c} {c} 0 1 1 {} 0a{c} {c} 0 1 1-{} 0z", a - c, 2.0 * c, 2.0 * c),
        'e' => format!("M{} {b}a{c} {d} 0 1 1 {} 0a{c} {d} 0 1 1-{} 0z", a - c, 2.0 * c, 2.0 * c),
        _ => shape.to_string(),
    }
}

fn wide(width: &str, asked: &str, style: Style) -> String {
    let base: f64 = width.parse().unwrap_or(2.0);
    match asked.parse::<f64>() {
        Ok(asked) if style == Style::Line => format!("{}", if asked > 6.0 { asked } else { base }),
        Ok(asked) => format!("{asked}"),
        Err(_) => width.to_string(),
    }
}

fn small(shape: &str) -> bool {
    let shape = shape.trim();
    let sizes = numbers(shape.get(1..).unwrap_or_default());
    match shape.chars().next() {
        Some('c') => sizes[2] < 12.0,
        Some('r') => sizes[2].min(sizes[3]) < 20.0,
        _ => false,
    }
}

fn shape(style: Style, role: char, asked: &str, path: &str, place: Place, out: &mut String) {
    let Some(paint) = paint(style, role, place.near) else { return };
    let solid = matches!(role, 'P' | 'H') && !place.small;
    if style == Style::Soft && solid {
        for (drop, width) in [("4", "9"), ("2", "3.5")] {
            out.push_str(&format!("<path d=\"{path}\" transform=\"translate(0 {drop})\" fill=\"var(--sc-s)\" stroke=\"var(--sc-s)\" stroke-width=\"{width}\"/>"));
        }
    }
    if style == Style::Iso && (solid || matches!(role, 'T' | 'D' | 'B')) && !place.small {
        let edge = if role == 'P' { "var(--sc-c)" } else { EDGE };
        for step in ["3 -1.8", "2 -1.2", "1 -.6"] {
            out.push_str(&format!("<path d=\"{path}\" transform=\"translate({step})\" fill=\"{edge}\"/>"));
        }
    }
    let round = "stroke-linecap=\"round\" stroke-linejoin=\"round\"";
    let drawn = match paint {
        Paint::Fill(fill, "1") => format!("<path d=\"{path}\" fill=\"{fill}\"/>"),
        Paint::Fill(fill, share) => format!("<path d=\"{path}\" fill=\"{fill}\" opacity=\"{share}\"/>"),
        Paint::Stroke(ink, width) => {
            let width = wide(width, asked, style);
            if style == Style::Line && width.parse::<f64>().is_ok_and(|width| width > 6.0) {
                let inner = width.parse::<f64>().map_or(4.0, |width| width - 4.0);
                format!("<g fill=\"none\" {round}><path d=\"{path}\" stroke=\"{ink}\" stroke-width=\"{width}\"/><path d=\"{path}\" stroke=\"{}\" stroke-width=\"{inner}\"/></g>", if ink == HUE { TINT } else { PAPER })
            } else {
                format!("<path d=\"{path}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"{width}\" {round}/>")
            }
        }
        Paint::Both(fill, ink, width) => format!("<path d=\"{path}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"{width}\" stroke-linejoin=\"round\"/>"),
        Paint::Dash(ink) => format!("<path d=\"{path}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"2\" stroke-dasharray=\"4.5 5\" {round}/>"),
    };
    out.push_str(&drawn);
}

fn layer(style: Style, text: &str) -> String {
    let (head, shapes) = text.split_once(':').unwrap_or(("1", text));
    let (moves, turn) = head.split_once('@').map_or((head, None), |(moves, turn)| (moves, Some(turn)));
    let depth = moves.chars().next().and_then(|letter| letter.to_digit(10)).unwrap_or(1);
    let mut inside = String::new();
    for piece in shapes.split(';').map(str::trim).filter(|piece| !piece.is_empty()) {
        let (pen, traces) = piece.split_once(' ').unwrap_or((piece, ""));
        let role = pen.chars().next().unwrap_or('P');
        if style == Style::Iso && role == 'G' {
            continue;
        }
        let path: String = traces.split(',').map(trace).collect();
        let place = Place { near: depth > 2, small: moves.contains('t') || traces.split(',').all(small) };
        shape(style, role, &pen[1..], &path, place, &mut inside);
    }
    if inside.is_empty() {
        return inside;
    }
    if let Some(turn) = turn {
        inside = format!("<g transform=\"rotate({turn})\">{inside}</g>");
    }
    for (letter, name) in MOTIONS {
        if moves.contains(letter) {
            inside = format!("<g class=\"ot-sc-{name}\">{inside}</g>");
        }
    }
    if style == Style::Iso {
        let step = f64::from(depth) - 2.0;
        let (across, down) = (15.0 - step * 6.0, step * 3.5 - 14.0);
        inside = format!("<g transform=\"matrix(.82 .24 0 .92 {across} {down})\">{inside}</g>");
    }
    format!("<g class=\"ot-sc-z{depth}\">{inside}</g>")
}

pub fn plate(style: Style, layers: &str, frame: &str) -> String {
    let drawn: String = layers.split('|').map(|text| layer(style, text.trim())).collect();
    format!("<svg viewBox=\"{frame}\" fill=\"none\" aria-hidden=\"true\">{drawn}</svg>")
}

pub fn scene(style: Style, layers: &str) -> String {
    plate(style, layers, "0 0 160 120")
}
