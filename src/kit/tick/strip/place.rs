use crate::kit::cx;
use crate::Look;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Flow,
    Over,
    Foot,
    Float,
    Island,
    Card,
    Corner,
    Side,
    Tab,
    Notch,
    Ribbon,
    Inline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub place: Place,
    pub sticky: bool,
    pub low: bool,
    pub left: bool,
    pub under: bool,
}

const NAMED: [(&str, Place); 9] = [
    ("island", Place::Island),
    ("ribbon", Place::Ribbon),
    ("side", Place::Side),
    ("notch", Place::Notch),
    ("tab", Place::Tab),
    ("corner", Place::Corner),
    ("card", Place::Card),
    ("float", Place::Float),
    ("inline", Place::Inline),
];

const PLACED: [&str; 26] = [
    "w-", "h-", "size-", "min-w-", "max-w-", "min-h-", "max-h-", "m-", "mx-", "my-", "mt-", "mb-", "ml-", "mr-", "ms-", "me-", "col-", "row-", "order-", "self-", "justify-self-", "basis-", "grow", "shrink", "flex-1", "z-",
];
const AIMED: [&str; 9] = ["top-", "bottom-", "left-", "right-", "start-", "end-", "inset-", "translate-", "animate-"];

pub fn split(class: Option<&str>) -> (String, String) {
    let (mut shell, mut strip) = (Vec::new(), Vec::new());
    for word in class.unwrap_or_default().split_whitespace() {
        let bare = word.rsplit(':').next().unwrap_or(word).trim_start_matches(['-', '!']);
        let outer = PLACED.iter().chain(&AIMED).any(|start| bare.starts_with(start)) || matches!(bare, "absolute" | "relative" | "fixed" | "sticky" | "hidden" | "block" | "static");
        if outer { shell.push(word) } else { strip.push(word) }
    }
    (shell.join(" "), strip.join(" "))
}

impl Spot {
    pub fn read(look: &Look, consent: bool, under: bool) -> Spot {
        let named = NAMED.iter().find(|(word, _)| look.has(word)).map(|(_, place)| *place);
        let (sticky, bottom) = (look.has("sticky"), look.has("bottom"));
        let place = named.unwrap_or(match (sticky, bottom, look.has("over")) {
            (false, _, _) if consent => Place::Card,
            (false, false, true) => Place::Over,
            (false, true, _) => Place::Foot,
            _ => Place::Flow,
        });
        let low = match place {
            Place::Card | Place::Corner => !look.has("top"),
            Place::Foot => true,
            _ => bottom,
        };
        Spot { place, sticky: sticky && place == Place::Flow, low, left: look.has("left"), under }
    }

    pub fn full(&self) -> bool {
        matches!(self.place, Place::Flow | Place::Over | Place::Foot)
    }

    pub fn boxed(&self) -> bool {
        !self.full()
    }

    pub fn above(&self) -> bool {
        self.sticky || !matches!(self.place, Place::Flow | Place::Inline)
    }

    pub fn pushes(&self) -> bool {
        matches!(self.place, Place::Flow | Place::Inline)
    }

    pub fn stacked(&self) -> bool {
        matches!(self.place, Place::Card | Place::Corner)
    }

    pub fn moves(&self) -> &'static str {
        match (self.place, self.low) {
            (Place::Flow | Place::Inline, false) => "roll",
            (Place::Flow | Place::Inline, true) => "sink",
            (Place::Foot, _) | (Place::Tab | Place::Notch, true) => "foot",
            (Place::Over | Place::Tab | Place::Notch, _) => "head",
            (Place::Side, _) => "side",
            (Place::Ribbon, _) => "fade",
            (_, true) => "up",
            (_, false) => "down",
        }
    }

    pub fn shell(&self) -> String {
        let top = if self.under { "top-[var(--bn-under)]" } else { "top-0" };
        let near = if self.under { "top-[calc(var(--bn-under)+0.75rem)]" } else { "top-[calc(0.75rem+env(safe-area-inset-top))]" };
        let edge = if self.low { "bottom-[calc(0.75rem+env(safe-area-inset-bottom))]" } else { near };
        let hand = if self.left { "start-4" } else { "end-4" };
        match self.place {
            Place::Flow if self.sticky && self.low => "sticky bottom-0 z-40 w-full min-w-0".into(),
            Place::Flow if self.sticky => cx(&["sticky z-40 w-full min-w-0", top]),
            Place::Flow => "relative w-full min-w-0".into(),
            Place::Inline => "relative w-full min-w-0".into(),
            Place::Over => cx(&["fixed inset-x-0 z-50 print:hidden", top]),
            Place::Foot => "fixed inset-x-0 bottom-0 z-50 print:hidden".into(),
            Place::Float => cx(&["fixed inset-x-0 z-50 mx-auto w-fit max-w-[calc(100%-1.5rem)] print:hidden", edge]),
            Place::Island => cx(&["pointer-events-none fixed inset-x-0 z-50 mx-auto w-[min(23rem,calc(100%-1.5rem))] print:hidden", edge]),
            Place::Card => cx(&["fixed inset-x-0 z-50 mx-auto w-[min(48rem,calc(100%-1.5rem))] print:hidden", edge]),
            Place::Corner => cx(&["fixed z-50 w-[min(23rem,calc(100%-2rem))] print:hidden", edge, hand]),
            Place::Side => cx(&["fixed top-1/2 z-40 -translate-y-1/2 print:hidden", if self.left { "start-0" } else { "end-0" }]),
            Place::Tab => cx(&["fixed inset-x-0 z-50 mx-auto w-fit max-w-[calc(100%-4rem)] print:hidden", if self.low { "bottom-0" } else { top }]),
            Place::Notch => cx(&["pointer-events-none fixed inset-x-0 z-50 print:hidden", if self.low { "bottom-0" } else { top }]),
            Place::Ribbon => cx(&["pointer-events-none absolute z-10 size-28 overflow-hidden", if self.low { "bottom-0" } else { "top-0" }, if self.left { "start-0" } else { "end-0" }]),
        }
    }

    pub fn plain(&self) -> &'static str {
        match (self.place, self.sticky, self.low) {
            (Place::Flow, true, true) => "sticky bottom-0 z-40",
            (Place::Flow, true, false) => "sticky top-0 z-40",
            (Place::Foot, ..) => "fixed inset-x-0 bottom-0 z-50 shadow-[0_-8px_30px_-12px_rgb(0_0_0/0.35)] print:hidden",
            _ => "relative",
        }
    }

    pub fn round(&self) -> &'static str {
        match (self.place, self.low) {
            (Place::Float, _) => "rounded-[1.375rem]",
            (Place::Card | Place::Corner, _) => "rounded-[1.25rem]",
            (Place::Inline, _) => "rounded-xl",
            (Place::Tab | Place::Notch, false) => "rounded-b-2xl",
            (Place::Tab | Place::Notch, true) => "rounded-t-2xl",
            (Place::Side, ..) => "rounded-l-xl",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn your_classes_go_where_they_work() {
        let (shell, strip) = split(Some("mt-4 bg-red-500 sm:max-w-lg hover:underline -mx-2 px-9 top-8"));
        assert_eq!(shell, "mt-4 sm:max-w-lg -mx-2 top-8");
        assert_eq!(strip, "bg-red-500 hover:underline px-9");
    }

    #[test]
    fn words_find_a_place() {
        let spot = |words: &[&'static str], consent: bool| {
            let mut look = Look::default();
            look.words.extend(words);
            Spot::read(&look, consent, false)
        };
        assert_eq!(spot(&[], false).place, Place::Flow);
        assert_eq!(spot(&[], true).place, Place::Card);
        assert_eq!(spot(&["bottom"], false).place, Place::Foot);
        assert!(spot(&["sticky", "bottom"], false).sticky && spot(&["sticky", "bottom"], false).low);
        assert_eq!(spot(&["sticky"], true).place, Place::Flow);
        assert!(!spot(&["corner", "top"], false).low);
        assert!(spot(&["sticky", "island"], false).boxed());
    }
}
