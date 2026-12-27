use super::names::{code, drawn, KeyCombo, KeySystem};
use super::super::{part, Act, Kid, Part};
use super::{cap_svg, Deed};
use crate::kit::cx;

struct KeySet {
    name: &'static str,
    title: &'static str,
    iso: bool,
    low: [&'static str; 4],
    high: [&'static str; 4],
}

const SETS: [KeySet; 13] = [
    KeySet { name: "qwerty", title: "QWERTY", iso: false, low: ["`1234567890-=", "qwertyuiop[]\\", "asdfghjkl;'", "zxcvbnm,./"], high: ["~!@#$%^&*()_+", "QWERTYUIOP{}|", "ASDFGHJKL:\"", "ZXCVBNM<>?"] },
    KeySet { name: "uk", title: "QWERTY, United Kingdom", iso: true, low: ["`1234567890-=", "qwertyuiop[]#", "asdfghjkl;'", "zxcvbnm,./\\"], high: ["¬!\"£$%^&*()_+", "QWERTYUIOP{}~", "ASDFGHJKL:@", "ZXCVBNM<>?|"] },
    KeySet { name: "azerty", title: "AZERTY", iso: true, low: ["²&é\"'(-è_çà)=", "azertyuiop^$*", "qsdfghjklmù", "wxcvbn,;:!<"], high: [" 1234567890°+", "AZERTYUIOP¨£µ", "QSDFGHJKLM%", "WXCVBN?./§>"] },
    KeySet { name: "qwertz", title: "QWERTZ", iso: true, low: ["^1234567890ß´", "qwertzuiopü+#", "asdfghjklöä", "yxcvbnm,.-<"], high: ["°!\"§$%&/()=?`", "QWERTZUIOPÜ*'", "ASDFGHJKLÖÄ", "YXCVBNM;:_>"] },
    KeySet { name: "dvorak", title: "Dvorak", iso: false, low: ["`1234567890[]", "',.pyfgcrl/=\\", "aoeuidhtns-", ";qjkxbmwvz"], high: ["~!@#$%^&*(){}", "\"<>PYFGCRL?+|", "AOEUIDHTNS_", ":QJKXBMWVZ"] },
    KeySet { name: "colemak", title: "Colemak", iso: false, low: ["`1234567890-=", "qwfpgjluy;[]\\", "arstdhneio'", "zxcvbkm,./"], high: ["~!@#$%^&*()_+", "QWFPGJLUY:{}|", "ARSTDHNEIO\"", "ZXCVBKM<>?"] },
    KeySet { name: "spanish", title: "QWERTY, Spanish", iso: true, low: ["º1234567890'¡", "qwertyuiop`+ç", "asdfghjklñ´", "zxcvbnm,.-<"], high: ["ª!\"·$%&/()=?¿", "QWERTYUIOP^*Ç", "ASDFGHJKLÑ¨", "ZXCVBNM;:_>"] },
    KeySet { name: "italian", title: "QWERTY, Italian", iso: true, low: ["\\1234567890'ì", "qwertyuiopè+ù", "asdfghjklòà", "zxcvbnm,.-<"], high: ["|!\"£$%&/()=?^", "QWERTYUIOPé*§", "ASDFGHJKLç°", "ZXCVBNM;:_>"] },
    KeySet { name: "portuguese", title: "QWERTY, Portuguese", iso: true, low: ["\\1234567890'«", "qwertyuiop+´~", "asdfghjklçº", "zxcvbnm,.-<"], high: ["|!\"#$%&/()=?»", "QWERTYUIOP*`^", "ASDFGHJKLÇª", "ZXCVBNM;:_>"] },
    KeySet { name: "swedish", title: "QWERTY, Swedish", iso: true, low: ["§1234567890+´", "qwertyuiopå¨'", "asdfghjklöä", "zxcvbnm,.-<"], high: ["½!\"#¤%&/()=?`", "QWERTYUIOPÅ^*", "ASDFGHJKLÖÄ", "ZXCVBNM;:_>"] },
    KeySet { name: "turkish", title: "QWERTY, Turkish", iso: true, low: ["\"1234567890*-", "qwertyuıopğü,", "asdfghjklşi", "zxcvbnmöç.<"], high: ["é!'^+%&/()=?_", "QWERTYUIOPĞÜ;", "ASDFGHJKLŞİ", "ZXCVBNMÖÇ:>"] },
    KeySet { name: "russian", title: "ЙЦУКЕН, Russian", iso: false, low: ["ё1234567890-=", "йцукенгшщзхъ\\", "фывапролджэ", "ячсмитьбю."], high: ["Ё!\"№;%:?*()_+", "ЙЦУКЕНГШЩЗХЪ/", "ФЫВАПРОЛДЖЭ", "ЯЧСМИТЬБЮ,"] },
    KeySet { name: "greek", title: "Greek", iso: false, low: ["`1234567890-=", ";ςερτυθιοπ[]\\", "ασδφγηξκλ΄'", "ζχψωβνμ,./"], high: ["~!@#$%^&*()_+", ":΅ΕΡΤΥΘΙΟΠ{}|", "ΑΣΔΦΓΗΞΚΛ¨\"", "ΖΧΨΩΒΝΜ<>?"] },
];

const SPOTS: [&[&str]; 4] = [
    &["Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Digit0", "Minus", "Equal"],
    &["KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP", "BracketLeft", "BracketRight", "Backslash"],
    &["KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Semicolon", "Quote"],
    &["KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash", "IntlBackslash"],
];

struct Plan {
    name: &'static str,
    title: &'static str,
    units: u32,
    ansi: &'static [&'static str],
    iso: &'static [&'static str],
}

const F_ROW: &str = "Escape _ F1 F2 F3 F4 _:50 F5 F6 F7 F8 _:50 F9 F10 F11 F12";
const NUM: &str = "#0 Backspace:200";
const LOW: &str = "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight:125 MetaRight:125 ContextMenu:125 ControlRight:125";

const PLANS: [Plan; 8] = [
    Plan {
        name: "mac",
        title: "Laptop",
        units: 1450,
        ansi: &[
            "Escape:150 F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 Power",
            "#0 Backspace:150",
            "Tab:150 #1",
            "CapsLock:175 #2 Enter:175",
            "ShiftLeft:225 #3 ShiftRight:225",
            "Fn ControlLeft AltLeft MetaLeft:125 Space:500 MetaRight:125 AltRight ArrowLeft/ ArrowUp/ArrowDown ArrowRight/",
        ],
        iso: &[
            "Escape:150 F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 Power",
            "#0 Backspace:150",
            "Tab:150 #1- Enter!",
            "CapsLock:175 #2 Backslash _:75",
            "ShiftLeft:125 IntlBackslash #3 ShiftRight:225",
            "Fn ControlLeft AltLeft MetaLeft:125 Space:500 MetaRight:125 AltRight ArrowLeft/ ArrowUp/ArrowDown ArrowRight/",
        ],
    },
    Plan {
        name: "60",
        title: "60%",
        units: 1500,
        ansi: &[NUM, "Tab:150 #1+", "CapsLock:175 #2 Enter:225", "ShiftLeft:225 #3 ShiftRight:275", LOW],
        iso: &[NUM, "Tab:150 #1- Enter:150!", "CapsLock:175 #2 Backslash _:125", "ShiftLeft:125 IntlBackslash #3 ShiftRight:275", LOW],
    },
    Plan {
        name: "65",
        title: "65%",
        units: 1600,
        ansi: &[
            "#0 Backspace:200 Delete",
            "Tab:150 #1+ PageUp",
            "CapsLock:175 #2 Enter:225 PageDown",
            "ShiftLeft:225 #3 ShiftRight:175 ArrowUp End",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight Fn ControlRight ArrowLeft ArrowDown ArrowRight",
        ],
        iso: &[
            "#0 Backspace:200 Delete",
            "Tab:150 #1- Enter:150! PageUp",
            "CapsLock:175 #2 Backslash _:125 PageDown",
            "ShiftLeft:125 IntlBackslash #3 ShiftRight:175 ArrowUp End",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight Fn ControlRight ArrowLeft ArrowDown ArrowRight",
        ],
    },
    Plan {
        name: "75",
        title: "75%",
        units: 1600,
        ansi: &[
            "Escape F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 PrintScreen Insert Delete",
            "#0 Backspace:200 Home",
            "Tab:150 #1+ PageUp",
            "CapsLock:175 #2 Enter:225 PageDown",
            "ShiftLeft:225 #3 ShiftRight:175 ArrowUp End",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight Fn ControlRight ArrowLeft ArrowDown ArrowRight",
        ],
        iso: &[
            "Escape F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 PrintScreen Insert Delete",
            "#0 Backspace:200 Home",
            "Tab:150 #1- Enter:150! PageUp",
            "CapsLock:175 #2 Backslash _:125 PageDown",
            "ShiftLeft:125 IntlBackslash #3 ShiftRight:175 ArrowUp End",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight Fn ControlRight ArrowLeft ArrowDown ArrowRight",
        ],
    },
    Plan {
        name: "tkl",
        title: "Tenkeyless",
        units: 1825,
        ansi: &[
            "Escape _ F1 F2 F3 F4 _:50 F5 F6 F7 F8 _:50 F9 F10 F11 F12 _:25 PrintScreen ScrollLock Pause",
            "#0 Backspace:200 _:25 Insert Home PageUp",
            "Tab:150 #1+ _:25 Delete End PageDown",
            "CapsLock:175 #2 Enter:225 _:25 _:300",
            "ShiftLeft:225 #3 ShiftRight:275 _:25 _ ArrowUp _",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight:125 MetaRight:125 ContextMenu:125 ControlRight:125 _:25 ArrowLeft ArrowDown ArrowRight",
        ],
        iso: &[
            "Escape _ F1 F2 F3 F4 _:50 F5 F6 F7 F8 _:50 F9 F10 F11 F12 _:25 PrintScreen ScrollLock Pause",
            "#0 Backspace:200 _:25 Insert Home PageUp",
            "Tab:150 #1- Enter:150! _:25 Delete End PageDown",
            "CapsLock:175 #2 Backslash _:125 _:25 _:300",
            "ShiftLeft:125 IntlBackslash #3 ShiftRight:275 _:25 _ ArrowUp _",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight:125 MetaRight:125 ContextMenu:125 ControlRight:125 _:25 ArrowLeft ArrowDown ArrowRight",
        ],
    },
    Plan {
        name: "ansi",
        title: "Full size",
        units: 2250,
        ansi: &[
            "Escape _ F1 F2 F3 F4 _:50 F5 F6 F7 F8 _:50 F9 F10 F11 F12 _:25 PrintScreen ScrollLock Pause _:25 _:400",
            "#0 Backspace:200 _:25 Insert Home PageUp _:25 NumLock NumpadDivide NumpadMultiply NumpadSubtract",
            "Tab:150 #1+ _:25 Delete End PageDown _:25 Numpad7 Numpad8 Numpad9 NumpadAdd!",
            "CapsLock:175 #2 Enter:225 _:25 _:300 _:25 Numpad4 Numpad5 Numpad6 _",
            "ShiftLeft:225 #3 ShiftRight:275 _:25 _ ArrowUp _ _:25 Numpad1 Numpad2 Numpad3 NumpadEnter!",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight:125 MetaRight:125 ContextMenu:125 ControlRight:125 _:25 ArrowLeft ArrowDown ArrowRight _:25 Numpad0:200 NumpadDecimal _",
        ],
        iso: &[
            "Escape _ F1 F2 F3 F4 _:50 F5 F6 F7 F8 _:50 F9 F10 F11 F12 _:25 PrintScreen ScrollLock Pause _:25 _:400",
            "#0 Backspace:200 _:25 Insert Home PageUp _:25 NumLock NumpadDivide NumpadMultiply NumpadSubtract",
            "Tab:150 #1- Enter:150! _:25 Delete End PageDown _:25 Numpad7 Numpad8 Numpad9 NumpadAdd!",
            "CapsLock:175 #2 Backslash _:125 _:25 _:300 _:25 Numpad4 Numpad5 Numpad6 _",
            "ShiftLeft:125 IntlBackslash #3 ShiftRight:275 _:25 _ ArrowUp _ _:25 Numpad1 Numpad2 Numpad3 NumpadEnter!",
            "ControlLeft:125 MetaLeft:125 AltLeft:125 Space:625 AltRight:125 MetaRight:125 ContextMenu:125 ControlRight:125 _:25 ArrowLeft ArrowDown ArrowRight _:25 Numpad0:200 NumpadDecimal _",
        ],
    },
    Plan {
        name: "numpad",
        title: "Number pad",
        units: 400,
        ansi: &["NumLock NumpadDivide NumpadMultiply NumpadSubtract", "Numpad7 Numpad8 Numpad9 NumpadAdd!", "Numpad4 Numpad5 Numpad6 _", "Numpad1 Numpad2 Numpad3 NumpadEnter!", "Numpad0:200 NumpadDecimal _"],
        iso: &["NumLock NumpadDivide NumpadMultiply NumpadSubtract", "Numpad7 Numpad8 Numpad9 NumpadAdd!", "Numpad4 Numpad5 Numpad6 _", "Numpad1 Numpad2 Numpad3 NumpadEnter!", "Numpad0:200 NumpadDecimal _"],
    },
    Plan { name: "function", title: "Function row", units: 1500, ansi: &[F_ROW], iso: &[F_ROW] },
];

const MEDIA: [&str; 12] = ["dim", "bright", "view", "search", "mic", "lock", "previous", "play", "next", "mute", "volumedown", "volumeup"];

pub const FINGERS: [(&str, &str, &str); 9] = [
    ("Left little finger", "rose", "` 1 q a z shiftleft tab capslock controlleft fn"),
    ("Left ring finger", "orange", "2 w s x"),
    ("Left middle finger", "amber", "3 e d c"),
    ("Left index finger", "emerald", "4 5 r t f g v b"),
    ("Thumbs", "slate", "space"),
    ("Right index finger", "teal", "6 7 y u h j n m"),
    ("Right middle finger", "sky", "8 i k ,"),
    ("Right ring finger", "indigo", "9 o l ."),
    ("Right little finger", "violet", "0 - = p [ ] \\ ; ' / enter shiftright backspace"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    pub id: String,
    pub name: String,
    pub low: String,
    pub high: String,
    pub wide: u32,
    pub tall: bool,
    pub half: bool,
}

pub struct Layout {
    pub title: String,
    pub name: &'static str,
    pub units: u32,
    pub iso: bool,
    pub apple: bool,
    pub rows: Vec<Vec<Vec<Spot>>>,
}

fn letters(set: &KeySet, id: &str) -> Option<(String, String)> {
    SPOTS.iter().enumerate().find_map(|(row, spots)| {
        let at = spots.iter().position(|spot| *spot == id)?;
        let get = |all: &str| all.chars().nth(at).filter(|letter| *letter != ' ').map(String::from);
        Some((get(set.low[row])?, get(set.high[row]).unwrap_or_default()))
    })
}

fn common(id: &str) -> String {
    let short = id.trim_end_matches("Left").trim_end_matches("Right");
    match short {
        "Arrow" => id.to_lowercase(),
        "Control" => "ctrl".into(),
        "Shift" | "Alt" | "Meta" | "Fn" => short.to_lowercase(),
        _ => match id.strip_prefix("Numpad") {
            Some("Enter") => "enter".into(),
            Some("Add") => "plus".into(),
            Some("Subtract") => "-".into(),
            Some("Multiply") => "*".into(),
            Some("Divide") => "/".into(),
            Some("Decimal") => ".".into(),
            Some(digit) => digit.to_string(),
            None => code(id),
        },
    }
}

fn spot(set: &KeySet, token: &str) -> Spot {
    let tall = token.ends_with('!');
    let token = token.trim_end_matches('!');
    let half = token.ends_with('/');
    let (id, wide) = token.trim_end_matches('/').split_once(':').unwrap_or((token.trim_end_matches('/'), "100"));
    let wide = wide.parse().unwrap_or(100);
    if id == "_" {
        return Spot { wide, ..Spot::default() };
    }
    let (low, high) = letters(set, id).unwrap_or_default();
    let name = if low.is_empty() { common(id) } else { low.clone() };
    Spot { id: id.to_lowercase(), name, low, high, wide, tall, half }
}

fn row(set: &KeySet, text: &str) -> Vec<Vec<Spot>> {
    let mut all = Vec::new();
    for token in text.split_whitespace() {
        if let Some(rest) = token.strip_prefix('#') {
            let at = rest.chars().next().and_then(|digit| digit.to_digit(10)).unwrap_or(0) as usize;
            let count = match rest.get(1..) {
                Some("-") => 12,
                _ if at == 3 => 10,
                _ => SPOTS[at].len(),
            };
            for (place, id) in SPOTS[at].iter().take(count).enumerate() {
                let wide = if rest.ends_with('+') && place + 1 == count { ":150" } else { "" };
                all.push(vec![spot(set, &format!("{id}{wide}"))]);
            }
        } else if let Some((one, two)) = token.split_once('/').filter(|(_, two)| !two.is_empty()) {
            all.push(vec![spot(set, &format!("{one}/")), spot(set, &format!("{two}/"))]);
        } else {
            all.push(vec![spot(set, token)]);
        }
    }
    all
}

pub fn layout(board: &str, letters: &str) -> Option<Layout> {
    let name = board.trim().to_lowercase();
    let (name, forced) = match name.as_str() {
        "iso" => ("ansi", true),
        "full" | "100" | "windows" | "pc" => ("ansi", false),
        "laptop" | "macbook" | "apple" => ("mac", false),
        "80" => ("tkl", false),
        "keypad" => ("numpad", false),
        other => (other, false),
    };
    let plan = PLANS.iter().find(|plan| plan.name == name)?;
    let wanted = letters.trim().to_lowercase();
    let set = SETS.iter().find(|set| set.name == wanted).unwrap_or(&SETS[usize::from(forced && wanted.is_empty())]);
    let iso = set.iso || forced;
    let rows = if iso { plan.iso } else { plan.ansi };
    let title = if matches!(plan.name, "numpad" | "function") { plan.title.to_string() } else { format!("{} keyboard, {}", plan.title, set.title) };
    Some(Layout { title, name: plan.name, units: plan.units, iso, apple: plan.name == "mac", rows: rows.iter().map(|text| row(set, text)).collect() })
}

impl Layout {
    pub fn spots(&self) -> impl Iterator<Item = &Spot> {
        self.rows.iter().flatten().flatten().filter(|spot| !spot.id.is_empty())
    }

    pub fn finds(&self, spot: &Spot, wanted: &str) -> bool {
        let wanted = if wanted == "mod" { if self.apple { "meta" } else { "ctrl" } } else { wanted };
        if spot.id.starts_with("numpad") && self.name != "numpad" {
            return spot.id == wanted;
        }
        spot.id == wanted || spot.name == wanted || spot.low == wanted || (!spot.high.is_empty() && spot.high.to_lowercase() == wanted && wanted != "plus") || (wanted == "plus" && (spot.high == "+" || spot.low == "+"))
    }

    pub fn keys(&self, letter: char) -> Vec<String> {
        if letter == ' ' {
            return vec!["space".into()];
        }
        let text = letter.to_string();
        for spot in self.spots() {
            if spot.low == text {
                return vec![spot.id.clone()];
            }
            if spot.high == text {
                let place = spot.id.trim_start_matches("key").trim_start_matches("digit");
                let left = place == "backquote" || place == "intlbackslash" || "12345qwertasdfgzxcvb".contains(place);
                return vec![spot.id.clone(), if left { "shiftright".into() } else { "shiftleft".into() }];
            }
        }
        Vec::new()
    }

    pub fn typed(&self, id: &str, shift: bool) -> String {
        match self.spots().find(|spot| spot.id == id) {
            Some(spot) if !spot.low.is_empty() => if shift && !spot.high.is_empty() { spot.high.clone() } else { spot.low.clone() },
            Some(spot) => spot.name.clone(),
            None => String::new(),
        }
    }
}

pub fn wanted(list: &[String]) -> Vec<String> {
    list.iter().flat_map(|text| KeyCombo::read(text).ways).flatten().flatten().collect()
}

pub struct KeyLook<'a> {
    pub lit: &'a [String],
    pub down: &'a [String],
    pub next: &'a [String],
    pub wrong: &'a [String],
    pub heat: &'a [(String, f64)],
    pub tints: &'a [(String, String, Vec<String>)],
    pub notes: &'a [(String, String)],
    pub presses: bool,
    pub off: bool,
    pub words: bool,
}

fn small(name: &str, apple: bool) -> Option<(&'static str, &'static str)> {
    let found = match (name, apple) {
        ("escape", true) => ("", "esc"),
        ("escape", _) => ("", "Esc"),
        ("backspace", true) => ("", "delete"),
        ("backspace", _) => ("backspace", "Backspace"),
        ("tab", true) => ("", "tab"),
        ("tab", _) => ("tab", "Tab"),
        ("capslock", true) => ("", "caps lock"),
        ("capslock", _) => ("", "Caps"),
        ("enter", true) => ("", "return"),
        ("enter", _) => ("enter", "Enter"),
        ("shift", true) => ("", "shift"),
        ("shift", _) => ("shift", "Shift"),
        ("ctrl", true) => ("control", "control"),
        ("ctrl", _) => ("", "Ctrl"),
        ("alt", true) => ("option", "option"),
        ("alt", _) => ("", "Alt"),
        ("meta", true) => ("command", "command"),
        ("meta", _) => ("windows", ""),
        ("fn", true) => ("globe", "fn"),
        ("fn", _) => ("", "Fn"),
        ("contextmenu", _) => ("menu", ""),
        ("arrowup", _) => ("up", ""),
        ("arrowdown", _) => ("down", ""),
        ("arrowleft", _) => ("left", ""),
        ("arrowright", _) => ("right", ""),
        ("printscreen", _) => ("", "PrtSc"),
        ("scrolllock", _) => ("", "ScrLk"),
        ("pause", _) => ("", "Pause"),
        ("insert", _) => ("", "Ins"),
        ("delete", _) => ("", "Del"),
        ("home", _) => ("", "Home"),
        ("end", _) => ("", "End"),
        ("pageup", _) => ("", "PgUp"),
        ("pagedown", _) => ("", "PgDn"),
        ("numlock", _) => ("", "Num"),
        ("plus", _) => ("", "+"),
        ("power", _) => ("ring", ""),
        ("space", _) => ("", ""),
        _ => return None,
    };
    Some(found)
}

fn legend<N>(spot: &Spot, apple: bool) -> Vec<Part<N>> {
    let text = |class: &str, text: &str| part("span", class).add(Kid::Text(text.to_string()));
    let icon = |class: &str, name: &str| part("span", class).add(Kid::Draw(drawn(name)));
    if !spot.low.is_empty() {
        let upper: String = spot.low.chars().flat_map(char::to_uppercase).collect();
        if spot.high.is_empty() {
            return vec![text("ot-kc-l", &spot.low)];
        }
        if upper == spot.high || (spot.low == "ß" && spot.high == "?") && upper.chars().count() == 1 {
            return vec![text("ot-kc-l", &upper)];
        }
        return vec![text("ot-kc-hi", &spot.high), text("ot-kc-lo", &spot.low)];
    }
    if let Some(number) = spot.id.strip_prefix('f').and_then(|digits| digits.parse::<usize>().ok()) {
        let mut all = Vec::new();
        if let Some(name) = MEDIA.get(number.wrapping_sub(1)).filter(|_| apple) {
            all.push(icon("ot-kc-fi", name));
        }
        all.push(text(if apple { "ot-kc-fn" } else { "ot-kc-sm" }, &format!("F{number}")));
        return all;
    }
    match small(&spot.name, apple) {
        Some(("", "")) => Vec::new(),
        Some((name, "")) => vec![icon("ot-kc-ic", name)],
        Some(("", word)) => vec![text(if word.chars().count() == 1 { "ot-kc-l" } else { "ot-kc-sm" }, word)],
        Some((name, word)) => vec![icon("ot-kc-si", name), text("ot-kc-sm", word)],
        None => vec![text("ot-kc-l", &spot.name)],
    }
}

fn level(value: f64, most: f64) -> u32 {
    if most <= 0.0 || value <= 0.0 {
        return 0;
    }
    ((value / most * 10.0).ceil() as u32).clamp(1, 10)
}

fn cell<N>(plan: &Layout, spot: &Spot, look: &KeyLook) -> Part<N> {
    let finds = |list: &[String]| list.iter().any(|name| plan.finds(spot, name));
    let exact = |list: &[String]| list.contains(&spot.id);
    let most = look.heat.iter().map(|(_, value)| *value).fold(0.0, f64::max);
    let heat = look.heat.iter().find(|(name, _)| plan.finds(spot, name));
    let tint = look.tints.iter().find(|(_, _, names)| finds(names));
    let note = look.notes.iter().find(|(name, _)| plan.finds(spot, name)).map(|(_, text)| text.clone());
    let mut kids = legend(spot, plan.apple);
    if let Some(note) = &note {
        kids.push(part("span", "ot-kc-note").add(Kid::Text(note.clone())));
    }
    let accent = matches!(spot.name.as_str(), "escape" | "enter");
    let soft = spot.low.is_empty() && spot.id != "space" && !spot.id.starts_with("numpad");
    let role = if accent { "accent" } else if soft { "soft" } else { "" };
    let said = super::names::word(&spot.name, if plan.apple { KeySystem::Apple } else { KeySystem::Other });
    let mut key = part(if look.presses { "button" } else { "span" }, cx(&["ot-kc-c", if note.is_some() { "ot-kc-noted" } else { "" }]))
        .set("data-c", spot.id.clone())
        .when(!role.is_empty(), "data-role", role)
        .when(matches!(spot.id.as_str(), "keyf" | "keyj" | "numpad5"), "data-bump", "")
        .when(exact(look.down), "data-on", "")
        .when(finds(look.lit), "data-lit", "")
        .when(exact(look.next), "data-next", "")
        .when(exact(look.wrong), "data-wrong", "")
        .when(spot.tall && spot.name == "enter" && spot.id == "enter", "data-ell", if plan.apple { "a" } else { "b" })
        .put("data-heat", (!look.heat.is_empty()).then(|| level(heat.map_or(0.0, |(_, value)| *value), most).to_string()))
        .put("data-hue", tint.map(|(_, hue, _)| hue.clone()))
        .put("title", heat.map(|(_, value)| format!("{said}: {}", crate::kit::grouped(*value))))
        .add(part("span", "ot-kc-t").all(kids));
    if look.presses {
        key = key
            .set("type", "button")
            .set("aria-label", said)
            .set("tabindex", if spot.id == "keyq" || spot.id == "numpad7" { "0" } else { "-1" })
            .when(look.off, "disabled", "")
            .on("click", Act::Keys(Deed::Tap(spot.id.clone())));
    }
    key
}

pub fn draw<N>(plan: &Layout, look: &KeyLook) -> Part<N> {
    let rows = plan.rows.iter().map(|row| {
        part("div", "ot-kc-r").all(row.iter().map(|spots| {
            let first = &spots[0];
            let slot = part("span", "ot-kc-g").set("data-w", first.wide.to_string()).when(first.tall, "data-tall", "").when(first.half, "data-half", if spots.len() > 1 { "both" } else { "low" });
            slot.all(spots.iter().filter(|spot| !spot.id.is_empty()).map(|spot| cell(plan, spot, look)))
        }))
    });
    part("div", "ot-kc-plate").set("data-plan", plan.name).when(look.words, "data-noted", "").all(rows)
}

const PADS: [(&str, &str, f64, f64, &str); 16] = [
    ("lt", "LT", 100.0, 34.0, "wide"),
    ("lb", "LB", 100.0, 63.0, "wide"),
    ("rt", "RT", 300.0, 34.0, "wide"),
    ("rb", "RB", 300.0, 63.0, "wide"),
    ("ls", "stick", 92.0, 128.0, "stick"),
    ("rs", "stick", 250.0, 186.0, "stick"),
    ("up", "up", 150.0, 162.0, "way"),
    ("down", "down", 150.0, 210.0, "way"),
    ("left", "left", 126.0, 186.0, "way"),
    ("right", "right", 174.0, 186.0, "way"),
    ("y", "Y", 308.0, 98.0, "round"),
    ("a", "A", 308.0, 158.0, "round"),
    ("x", "X", 278.0, 128.0, "round"),
    ("b", "B", 338.0, 128.0, "round"),
    ("view", "view", 172.0, 128.0, "tiny"),
    ("menu", "menu", 228.0, 128.0, "tiny"),
];

const SHAPES: [(&str, &str); 4] = [("y", "triangle"), ("a", "cross"), ("x", "square"), ("b", "circle")];
const TWINS: [(&str, &str); 12] = [
    ("l1", "lb"), ("r1", "rb"), ("l2", "lt"), ("r2", "rt"), ("l3", "ls"), ("r3", "rs"), ("triangle", "y"), ("cross", "a"), ("square", "x"), ("circle", "b"), ("options", "menu"), ("share", "view"),
];

fn pad_name(text: &str) -> String {
    let name = text.trim().to_lowercase();
    let name = name.strip_prefix("pad.").unwrap_or(&name);
    let name = name.strip_prefix("arrow").unwrap_or(name);
    TWINS.iter().find(|(from, _)| *from == name).map_or(name, |(_, to)| *to).to_string()
}

fn strokes(text: &str, size: f64) -> String {
    let paths = text.chars().enumerate().map(|(at, letter)| {
        let path = match letter {
            'A' => "M0 14L5 0l5 14M1.8 9h6.4",
            'B' => "M1 0h5a3.3 3.3 0 0 1 0 6.6H1zM1 6.6h5.6a3.7 3.7 0 0 1 0 7.4H1z",
            'X' => "M0 0l10 14M10 0L0 14",
            'Y' => "M0 0l5 7 5-7M5 7v7",
            'L' => "M1 0v14h8",
            'T' => "M0 0h10M5 0v14",
            'R' => "M1 14V0h5a3.6 3.6 0 0 1 0 7.2H1M5.5 7.2L9.5 14",
            '1' => "M2 3l3.5-3v14",
            _ => "M1 3.5A3.8 3.8 0 0 1 8.7 4C8.7 7 1 10 1 14h8.5",
        };
        format!("<path d=\"{path}\" transform=\"translate({} 0)\"/>", at * 14)
    });
    let wide = text.chars().count() as f64 * 14.0 - 4.0;
    format!("<g class=\"ot-kc-sign\" transform=\"scale({}) translate({} -7)\">{}</g>", size / 21.0, -wide / 2.0, paths.collect::<String>())
}

fn pad_svg(lit: &[String], down: &[String], shapes: bool) -> String {
    let body = "M112 76h176c44 0 66 26 76 74l18 88c7 34-28 52-52 26l-38-42a26 26 0 0 0-19-8H127a26 26 0 0 0-19 8l-38 42c-24 26-59 8-52-26l18-88c10-48 32-74 76-74z";
    let mut out = String::new();
    for (name, sign, x, y, kind) in PADS {
        if name == "ls" {
            out.push_str(&format!("<path class=\"ot-kc-body\" d=\"{body}\"/><path class=\"ot-kc-rim\" d=\"{body}\"/><circle class=\"ot-kc-well\" cx=\"92\" cy=\"128\" r=\"29\"/><circle class=\"ot-kc-well\" cx=\"250\" cy=\"186\" r=\"29\"/><circle class=\"ot-kc-well\" cx=\"150\" cy=\"186\" r=\"41\"/><circle class=\"ot-kc-well\" cx=\"308\" cy=\"128\" r=\"49\"/>"));
        }
        let on = |list: &[String]| list.iter().any(|key| pad_name(key) == name);
        let state = cx(&["ot-kc-b", if on(lit) { "ot-kc-hot" } else { "" }, if on(down) { "ot-kc-in" } else { "" }]);
        let shape = SHAPES.iter().find(|(from, _)| *from == name).filter(|_| shapes).map(|(_, shape)| *shape);
        let (face, size) = match kind {
            "wide" => ("<rect x=\"-38\" y=\"-13\" width=\"76\" height=\"26\" rx=\"11\"/>", 14.0),
            "stick" => ("<circle r=\"21\"/><circle class=\"ot-kc-dip\" r=\"14\"/>", 0.0),
            "way" => ("<rect x=\"-12.5\" y=\"-12.5\" width=\"25\" height=\"25\" rx=\"6\"/>", 13.0),
            "round" => ("<circle r=\"16\"/>", 16.0),
            _ => ("<circle r=\"9\"/>", 9.0),
        };
        let icon = match (shape, sign.chars().count()) {
            (Some(shape), _) => cap_svg(shape, size),
            (_, 0..=2) if kind != "way" => {
                let twin = TWINS.iter().find(|(_, to)| *to == name && shapes).map_or(sign.to_string(), |(from, _)| from.to_uppercase());
                strokes(&twin, size)
            }
            _ if kind == "stick" => String::new(),
            _ => cap_svg(sign, size),
        };
        out.push_str(&format!("<g transform=\"translate({x} {y})\"><g class=\"{state}\">{face}{icon}</g></g>"));
    }
    format!("<svg viewBox=\"0 14 400 272\" class=\"ot-kc-pad\" aria-hidden=\"true\">{out}</svg>")
}

fn mouse_svg(lit: &[String], down: &[String]) -> String {
    const PARTS: [(&str, &str); 5] = [
        ("leftclick", "M96 10C46 10 20 44 20 96v26h76z"),
        ("rightclick", "M104 10c50 0 76 34 76 86v26h-76z"),
        ("middleclick", "M90 40a10 10 0 0 1 20 0v34a10 10 0 0 1-20 0z"),
        ("back", "M14 152a5 5 0 0 1 10 0v22a5 5 0 0 1-10 0z"),
        ("forward", "M14 184a5 5 0 0 1 10 0v22a5 5 0 0 1-10 0z"),
    ];
    let twin = |name: &str| match name.trim().to_lowercase().as_str() {
        "left" | "click" | "lmb" | "left click" | "arrowleft" => "leftclick".to_string(),
        "right" | "rmb" | "right click" | "arrowright" => "rightclick".to_string(),
        "middle" | "wheel" | "scroll" | "mmb" | "middle click" => "middleclick".to_string(),
        other => other.to_string(),
    };
    let mut out = String::from("<path class=\"ot-kc-body\" d=\"M100 6c56 0 84 38 84 92v88c0 56-34 88-84 88s-84-32-84-88V98C16 44 44 6 100 6z\"/><path class=\"ot-kc-rim\" d=\"M100 6c56 0 84 38 84 92v88c0 56-34 88-84 88s-84-32-84-88V98C16 44 44 6 100 6z\"/>");
    for (name, path) in PARTS {
        let on = |list: &[String]| list.iter().any(|key| twin(key) == name);
        out.push_str(&format!("<g class=\"{}\"><path d=\"{path}\"/></g>", cx(&["ot-kc-b", if on(lit) { "ot-kc-hot" } else { "" }, if on(down) { "ot-kc-in" } else { "" }])));
    }
    format!("<svg viewBox=\"0 0 200 280\" class=\"ot-kc-pad ot-kc-mouse\" aria-hidden=\"true\">{out}</svg>")
}

pub fn device(name: &str, layout: &str, lit: &[String], down: &[String]) -> Option<(String, String)> {
    let shapes = matches!(layout.trim().to_lowercase().as_str(), "shapes" | "playstation" | "ps");
    match name.trim().to_lowercase().as_str() {
        "gamepad" | "pad" | "controller" => Some(("Game controller".into(), pad_svg(lit, down, shapes))),
        "mouse" => Some(("Mouse".into(), mouse_svg(lit, down))),
        _ => None,
    }
}

pub fn pad_key(text: &str, shapes: bool) -> String {
    let name = pad_name(text);
    let shape = SHAPES.iter().find(|(from, _)| *from == name && shapes).map(|(_, shape)| *shape);
    format!("pad.{}", shape.unwrap_or(&name))
}
