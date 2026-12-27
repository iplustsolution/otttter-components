mod forms;
pub mod langs;
pub mod pen;
pub mod scan;
pub mod shell;
pub mod theme;
pub mod words;

pub use forms::prompt;
pub use langs::{find, guess, Lang};
pub use theme::Theme;

pub fn read<'a>(code: &'a str, lang: &str) -> Vec<Vec<(Ink, &'a str)>> {
    let mut pen = pen::Pen::new(code);
    inside(&mut pen, code.len(), lang);
    pen.lines()
}

fn inside(pen: &mut pen::Pen, end: usize, lang: &str) {
    let deep = pen.at > 0;
    match find(lang) {
        Some(lang) => lang.form.run(pen, end, deep),
        None => pen.put(Ink::Plain, end),
    }
    pen.put(Ink::Plain, end);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Plain,
    Word,
    Name,
    Type,
    Text,
    Number,
    Note,
    Mark,
    Flag,
    Key,
    Tag,
    Good,
    Bad,
}

impl Ink {
    pub fn class(self) -> &'static str {
        match self {
            Ink::Plain => "",
            Ink::Word => "ot-ik-w",
            Ink::Name => "ot-ik-n",
            Ink::Type => "ot-ik-t",
            Ink::Text => "ot-ik-s",
            Ink::Number => "ot-ik-d",
            Ink::Note => "ot-ik-c",
            Ink::Mark => "ot-ik-p",
            Ink::Flag => "ot-ik-f",
            Ink::Key => "ot-ik-k",
            Ink::Tag => "ot-ik-g",
            Ink::Good => "ot-ik-y",
            Ink::Bad => "ot-ik-x",
        }
    }
}

pub const PAPER: &str = "[--ik-w:#a21caf] [--ik-n:#1d4ed8] [--ik-t:#0f766e] [--ik-s:#166534] [--ik-d:#b45309] [--ik-c:#6b645f] [--ik-p:#57534e] [--ik-f:#6d28d9] [--ik-k:#0369a1] [--ik-g:#be123c] [--ik-y:#166534] [--ik-x:#b91c1c] dark:[--ik-w:#f0abfc] dark:[--ik-n:#7dd3fc] dark:[--ik-t:#5eead4] dark:[--ik-s:#86efac] dark:[--ik-d:#fdba74] dark:[--ik-c:#a8a29e] dark:[--ik-p:#d6d3d1] dark:[--ik-f:#c4b5fd] dark:[--ik-k:#93c5fd] dark:[--ik-g:#fda4af] dark:[--ik-y:#86efac] dark:[--ik-x:#fca5a5]";
pub const NIGHT: &str = "[--ik-w:#f0abfc] [--ik-n:#7dd3fc] [--ik-t:#5eead4] [--ik-s:#86efac] [--ik-d:#fdba74] [--ik-c:#a8a29e] [--ik-p:#d6d3d1] [--ik-f:#c4b5fd] [--ik-k:#93c5fd] [--ik-g:#fda4af] [--ik-y:#86efac] [--ik-x:#fca5a5]";

pub const INK: &str = ".ot-ik-w{color:var(--ik-w)}.ot-ik-n{color:var(--ik-n)}.ot-ik-t{color:var(--ik-t)}.ot-ik-s{color:var(--ik-s)}.ot-ik-d{color:var(--ik-d)}.ot-ik-c{color:var(--ik-c);font-style:italic}.ot-ik-p{color:var(--ik-p)}.ot-ik-f{color:var(--ik-f)}.ot-ik-k{color:var(--ik-k)}.ot-ik-g{color:var(--ik-g)}.ot-ik-y{color:var(--ik-y)}.ot-ik-x{color:var(--ik-x)}";
