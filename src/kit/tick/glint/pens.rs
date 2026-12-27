use crate::kit::shine::drawing;

pub struct Strip {
    pub kind: &'static str,
    pub tall: u32,
    pub tile: u32,
    pub height: &'static str,
    pub place: &'static str,
    pub inked: bool,
    body: &'static str,
}

const fn line(kind: &'static str, tall: u32, tile: u32, height: &'static str, place: &'static str, body: &'static str) -> Strip {
    Strip { kind, tall, tile, height, place, inked: true, body }
}

const fn felt(kind: &'static str, tall: u32, tile: u32, height: &'static str, place: &'static str, body: &'static str) -> Strip {
    Strip { kind, tall, tile, height, place, inked: false, body }
}

pub const STRIPS: [Strip; 10] = [
    felt("felt", 40, 400, "1.2em", "50%", "<path fill='C' d='M0 4C60 1 130 6 200 3S340 5 400 4V36C340 38 270 34 200 37S60 37 0 36Z'/><path fill='none' stroke='C' stroke-opacity='.28' stroke-width='1.6' d='M0 11C120 9 260 13 400 11M0 29C140 31 280 27 400 29'/>"),
    felt("strokes", 40, 400, "1.28em", "50%", "<path fill='C' d='M0 2C70 0 150 4 220 1S350 3 400 2V23C330 25 260 21 190 24S70 22 0 23Z'/><path fill='C' d='M0 17C60 15 140 19 210 16S340 18 400 17V38C330 40 250 36 180 39S60 37 0 38Z'/>"),
    felt("low", 16, 400, ".48em", "88%", "<path fill='C' d='M0 2C70 1 140 3 210 1S340 3 400 2V14C330 15 260 13 190 15S70 13 0 14Z'/>"),
    line("sketch", 12, 480, ".36em", "97%", "<path stroke-width='3' d='M-6 5C40 2.4 90 5 130 5.6S230 7.6 290 5 420 7.4 486 5'/><path stroke-width='1.5' stroke-opacity='.7' d='M-6 8.6C60 10.6 120 10 190 7.6S300 6.4 360 9.4 440 7.4 486 8.6'/>"),
    line("double", 12, 480, ".34em", "97%", "<path stroke-width='2.1' d='M-6 2.6H486M-6 9H486'/>"),
    line("wavy", 12, 24, ".34em", "98%", "<path stroke-width='2.7' d='M-12 6C-8 1.6-4 1.6 0 6S8 10.4 12 6 20 1.6 24 6 32 10.4 36 6'/>"),
    line("dashed", 12, 28, ".34em", "96%", "<path stroke-width='3.4' d='M5 6H19'/>"),
    line("dotted", 12, 11, ".34em", "97%", "<path stroke-width='4.2' d='M5.5 6h.01'/>"),
    line("strike", 12, 480, ".3em", "58%", "<path stroke-width='3.2' d='M-6 6.2C70 4 150 8 240 6S380 4.6 486 6.2'/>"),
    line("scribble", 40, 96, "1.02em", "54%", "<path stroke-width='3.6' d='M-12 34C-8 26-2 10 2 6S6 14 10 33 20 14 24 5 30 20 34 35 42 16 47 6 54 22 57 34 66 14 71 5 76 22 79 33 86 20 90 8 95 12 98 6 100 14 106 33'/>"),
];

const EDGE: &str = "M9 0H9000V40H9C7 38 4 37 3.4 33S5 27 3 22 5 14 3 9 6 2 9 0Z";
const CAP: &str = "M0 T1C5 T2 9 T1 11 T3S12.6 M1 11.4 M2 13 M3 10.4 B3 5 B2 0 B1Z";

pub fn strip(kind: &str) -> Option<&'static Strip> {
    STRIPS.iter().find(|strip| strip.kind == kind)
}

impl Strip {
    pub fn picture(&self, color: &str) -> String {
        let (tall, tile) = (self.tall, self.tile);
        let pen = if self.inked { format!(" fill='none' stroke='{color}' stroke-linecap='round'") } else { String::new() };
        let edge = if self.inked { String::new() } else { format!("<clipPath id='e'><path d='{EDGE}'/></clipPath>") };
        let clip = if self.inked { "" } else { " clip-path='url(#e)'" };
        drawing(&format!(
            "<svg viewBox='0 0 9000 {tall}' preserveAspectRatio='xMinYMid slice'><defs>{edge}<pattern id='p' width='{tile}' height='{tall}' patternUnits='userSpaceOnUse'><g{pen}>{}</g></pattern></defs><path{clip} fill='url(#p)' d='M0 0H9000V{tall}H0Z'/></svg>",
            self.body.replace("'C'", &format!("'{color}'"))
        ))
    }

    pub fn cap(&self, color: &str) -> String {
        let bands: &[(f64, f64)] = match self.kind {
            "strokes" => &[(2.0, 23.0), (17.0, 38.0)],
            "low" => &[(2.0, 14.0)],
            _ => &[(4.0, 36.0)],
        };
        let shapes: String = bands
            .iter()
            .map(|(top, bottom)| {
                let far = bottom - top;
                let shape = [("T1", *top), ("T2", top - 0.8), ("T3", top + far * 0.1), ("M1", top + far * 0.3), ("M2", top + far * 0.5), ("M3", top + far * 0.72), ("B3", bottom - far * 0.06), ("B2", bottom + 0.6), ("B1", *bottom)]
                    .iter()
                    .fold(CAP.to_string(), |shape, (name, at)| shape.replace(name, &format!("{at:.1}")));
                format!("<path fill='{color}' d='{shape}'/>")
            })
            .collect();
        drawing(&format!("<svg viewBox='0 0 14 {}' preserveAspectRatio='none'>{shapes}</svg>", self.tall))
    }
}

pub const RING: &str = "<path d=\"M14 6.4C32 2 62 1.6 80 4.4 95 7 98.8 13.5 98.4 21 97.8 31.5 88 36 70 37.3 48 38.6 26 38 14 35 3.6 32 1.4 26 1.8 19.4 2.6 8.5 16 4.4 44 2.8\"/>";
pub const CRATE: &str = "<path d=\"M1.5 3.4C32 2 70 2.8 98.4 2.4 99 14 98 27 98.7 37.4 66 38.2 34 36.8 1.2 37.8.8 27 1.8 13 1.2 2.2\"/>";
pub const CROSS: &str = "<path d=\"M1 3C30 13 66 27 99 37.5\"/><path d=\"M99 2.5C68 12 32 28 1.5 37.5\"/>";
pub const ARROW: &str = "<svg viewBox=\"0 0 44 30\" aria-hidden=\"true\"><path d=\"M43 23C27 28 11 22 8 4\"/><path d=\"M2 11C4 8.6 6.4 6 7.8 3 9.6 6 12.4 8 15.6 9.4\"/></svg>";

pub fn sheet(shape: &str) -> String {
    format!("<svg viewBox=\"0 0 100 40\" preserveAspectRatio=\"none\" aria-hidden=\"true\">{shape}</svg>")
}
