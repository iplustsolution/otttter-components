use crate::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Info,
    Done,
    Careful,
    Stop,
    Halt,
    Idea,
    Loud,
    Spark,
    Find,
    Ask,
}

pub const SIGNS: [Sign; 10] = [Sign::Info, Sign::Done, Sign::Careful, Sign::Stop, Sign::Halt, Sign::Idea, Sign::Loud, Sign::Spark, Sign::Find, Sign::Ask];

const DISC: &str = "M12 1.5a10.5 10.5 0 1 1 0 21 10.5 10.5 0 0 1 0-21z";
const TRIANGLE: &str = "M9.6 2.9a2.8 2.8 0 0 1 4.8 0l8 14.1a2.8 2.8 0 0 1-2.4 4.2H4A2.8 2.8 0 0 1 1.6 17z";
const OCTAGON: &str = "M8.5 1.7h7a2 2 0 0 1 1.4.6l4.8 4.8a2 2 0 0 1 .6 1.4v7a2 2 0 0 1-.6 1.4l-4.8 4.8a2 2 0 0 1-1.4.6h-7a2 2 0 0 1-1.4-.6l-4.8-4.8a2 2 0 0 1-.6-1.4v-7a2 2 0 0 1 .6-1.4l4.8-4.8a2 2 0 0 1 1.4-.6z";
const STAR: &str = "M10.5 2.2c.8 5.8 3.3 8.3 9.1 9.1-5.8.8-8.3 3.3-9.1 9.1-.8-5.8-3.3-8.3-9.1-9.1 5.8-.8 8.3-3.3 9.1-9.1zM19.2 15.2c.4 2.4 1.4 3.4 3.8 3.8-2.4.4-3.4 1.4-3.8 3.8-.4-2.4-1.4-3.4-3.8-3.8 2.4-.4 3.4-1.4 3.8-3.8z";
const BULB: &str = "M12 5.3a4.7 4.7 0 0 0-2.7 8.5c.4.3.6.7.6 1.2v.5h4.2V15c0-.5.2-.9.6-1.2A4.7 4.7 0 0 0 12 5.3zM10.2 17.1h3.6v.4a1.5 1.5 0 0 1-1.5 1.5h-.6a1.5 1.5 0 0 1-1.5-1.5z";
const NEEDLE: &str = "M16.4 7.6l-2.7 6.1-6.1 2.7 2.7-6.1z";
const DRAW: &str = "transition-[stroke-dashoffset] delay-100 duration-400 ease-out motion-reduce:transition-none";

impl Sign {
    pub fn of(color: Color) -> Sign {
        match color {
            Color::Success | Color::Emerald | Color::Green | Color::Teal | Color::Lime => Sign::Done,
            Color::Warning | Color::Amber | Color::Yellow | Color::Orange => Sign::Careful,
            Color::Danger | Color::Red | Color::Rose => Sign::Stop,
            Color::Primary => Sign::Idea,
            _ => Sign::Info,
        }
    }

    pub fn outline(self) -> &'static str {
        match self {
            Sign::Careful => TRIANGLE,
            Sign::Stop | Sign::Halt => OCTAGON,
            Sign::Spark => STAR,
            _ => DISC,
        }
    }

    pub fn strokes(self) -> Option<&'static str> {
        match self {
            Sign::Info => Some("M12 11.3v5.3M12 7.3v.01"),
            Sign::Done => Some("M7.5 12.5l3.1 3.1 6-6.7"),
            Sign::Careful => Some("M12 8.3v4.9M12 17v.01"),
            Sign::Stop => Some("M8.8 8.8l6.4 6.4M15.2 8.8l-6.4 6.4"),
            Sign::Halt => Some("M12 7v5.6M12 16.8v.01"),
            Sign::Loud => Some("M7.6 10v4M10.6 9.7v4.6l5.4 2.6V7.1z"),
            Sign::Ask => Some("M9.3 9.3a2.8 2.8 0 0 1 5.4.9c0 1.9-2.7 2.3-2.7 4M12 17.3v.01"),
            Sign::Idea | Sign::Spark | Sign::Find => None,
        }
    }

    fn filled(self) -> Option<&'static str> {
        match self {
            Sign::Idea => Some(BULB),
            Sign::Find => Some(NEEDLE),
            _ => None,
        }
    }

    pub fn svg(self, ink: &str) -> String {
        let shape = format!("<path d=\"{}\"/>", self.outline());
        let glyph = match (self.strokes(), self.filled()) {
            (Some(path), _) => {
                let (far, from) = if self == Sign::Loud { ("27", "starting:[stroke-dashoffset:27]") } else { ("14", "starting:[stroke-dashoffset:14]") };
                format!("<path class=\"{DRAW} {from}\" d=\"{path}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"2.3\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-dasharray=\"{far}\"/>")
            }
            (None, Some(path)) => format!("<path d=\"{path}\" fill=\"{ink}\"/>"),
            _ => String::new(),
        };
        format!("<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\">{shape}{glyph}</svg>")
    }
}

const POINTS: usize = 40;

fn at_ray(corners: &[(f64, f64)], turn: f64, round: f64) -> (f64, f64) {
    let (dx, dy) = (turn.sin(), -turn.cos());
    let count = corners.len();
    let far = (0..count).fold(f64::MAX, |far, at| {
        let ((ax, ay), (bx, by)) = (corners[at], corners[(at + 1) % count]);
        let (ex, ey) = (bx - ax, by - ay);
        let across = dx * ey - dy * ex;
        if across.abs() < 1e-9 {
            return far;
        }
        let along = (ax * ey - ay * ex) / across;
        if along > 0.0 { far.min(along) } else { far }
    });
    let far = far.min(round);
    (50.0 + dx * far, 50.0 + dy * far)
}

fn polygon(corners: &[(f64, f64)], round: f64) -> String {
    let all: Vec<String> = (0..POINTS)
        .map(|at| {
            let (x, y) = at_ray(corners, at as f64 / POINTS as f64 * std::f64::consts::TAU, round);
            format!("{x:.1}% {y:.1}%")
        })
        .collect();
    format!("polygon({})", all.join(","))
}

pub fn disc() -> String {
    polygon(&[], 44.0)
}

pub fn triangle() -> String {
    polygon(&[(0.0, -56.0), (52.0, 37.0), (-52.0, 37.0)], 47.5)
}

pub fn octagon() -> String {
    let far = 43.0;
    let near = far * (std::f64::consts::PI / 8.0).tan();
    polygon(&[(near, -far), (far, -near), (far, near), (near, far), (-near, far), (-far, near), (-far, -near), (-near, -far)], 45.6)
}
