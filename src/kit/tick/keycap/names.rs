#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeySystem {
    #[default]
    Unknown,
    Apple,
    Other,
}

impl KeySystem {
    pub fn read(platform: &str) -> KeySystem {
        let name = platform.trim().to_lowercase();
        if name.is_empty() {
            KeySystem::Unknown
        } else if ["mac", "iphone", "ipad", "ipod", "ios"].iter().any(|start| name.starts_with(start)) {
            KeySystem::Apple
        } else {
            KeySystem::Other
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyWords {
    #[default]
    Auto,
    Symbols,
    Words,
}

pub type KeyChord = Vec<String>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyCombo {
    pub ways: Vec<Vec<KeyChord>>,
}

struct Known {
    code: &'static str,
    word: &'static str,
    icon: &'static str,
    signs: &'static [&'static str],
}

const fn known(code: &'static str, word: &'static str, icon: &'static str, signs: &'static [&'static str]) -> Known {
    Known { code, word, icon, signs }
}

const KNOWN: [Known; 74] = [
    known("mod", "Command", "command", &["cmdorctrl", "commandorcontrol"]),
    known("meta", "Command", "command", &["⌘", "cmd", "command", "super", "win", "windows", "os"]),
    known("ctrl", "Ctrl", "control", &["⌃", "control", "ctl"]),
    known("alt", "Alt", "option", &["⌥", "option", "opt"]),
    known("shift", "Shift", "shift", &["⇧"]),
    known("altgraph", "AltGr", "", &["altgr"]),
    known("enter", "Enter", "enter", &["↵", "⏎", "↩", "return"]),
    known("escape", "Esc", "", &["⎋", "esc"]),
    known("space", "Space", "space", &["␣", "spacebar"]),
    known("tab", "Tab", "tab", &["⇥", "↹"]),
    known("backspace", "Backspace", "backspace", &["⌫", "bksp"]),
    known("delete", "Del", "delete", &["⌦", "del"]),
    known("insert", "Ins", "", &["ins"]),
    known("arrowup", "Up", "up", &["↑", "up", "arrow up", "up arrow"]),
    known("arrowdown", "Down", "down", &["↓", "down", "arrow down", "down arrow"]),
    known("arrowleft", "Left", "left", &["←", "left", "arrow left", "left arrow"]),
    known("arrowright", "Right", "right", &["→", "right", "arrow right", "right arrow"]),
    known("arrows", "Arrow keys", "arrows", &["arrow keys"]),
    known("home", "Home", "home", &["↖"]),
    known("end", "End", "end", &["↘"]),
    known("pageup", "Page Up", "pageup", &["⇞", "pgup", "page up"]),
    known("pagedown", "Page Down", "pagedown", &["⇟", "pgdn", "pgdown", "page down"]),
    known("capslock", "Caps Lock", "caps", &["⇪", "caps", "caps lock"]),
    known("fn", "Fn", "", &["function"]),
    known("globe", "Globe", "globe", &["🌐"]),
    known("contextmenu", "Menu", "menu", &["menu", "▤"]),
    known("printscreen", "PrtSc", "print", &["prtsc", "prtscn", "print screen"]),
    known("scrolllock", "ScrLk", "", &["scroll lock"]),
    known("pause", "Pause", "", &["break"]),
    known("numlock", "Num", "", &["num lock"]),
    known("power", "Power", "power", &["⏻", "touchid"]),
    known("play", "Play", "play", &["⏯", "mediaplaypause", "playpause"]),
    known("next", "Next", "next", &["⏭", "mediatracknext"]),
    known("previous", "Previous", "previous", &["⏮", "mediatrackprevious", "prev"]),
    known("mute", "Mute", "mute", &["🔇", "audiovolumemute"]),
    known("volumeup", "Volume up", "volumeup", &["🔊", "audiovolumeup"]),
    known("volumedown", "Volume down", "volumedown", &["🔉", "audiovolumedown"]),
    known("brightnessup", "Brightness up", "bright", &["🔆"]),
    known("brightnessdown", "Brightness down", "dim", &["🔅"]),
    known("mic", "Microphone", "mic", &["🎤", "dictation"]),
    known("search", "Search", "search", &["🔍", "spotlight", "browsersearch"]),
    known("lock", "Lock", "lock", &["🔒"]),
    known("plus", "+", "", &["+", "numpadadd"]),
    known("click", "Click", "leftclick", &["leftclick", "left click", "lmb", "🖱"]),
    known("rightclick", "Right click", "rightclick", &["right click", "rmb"]),
    known("middleclick", "Middle click", "middleclick", &["middle click", "mmb"]),
    known("doubleclick", "Double click", "leftclick", &["double click"]),
    known("scroll", "Scroll", "wheel", &["wheel", "mousewheel"]),
    known("scrollup", "Scroll up", "wheelup", &["scroll up", "wheelup"]),
    known("scrolldown", "Scroll down", "wheeldown", &["scroll down", "wheeldown"]),
    known("drag", "Drag", "drag", &[]),
    known("tap", "Tap", "tap", &[]),
    known("pad.a", "A", "", &[]),
    known("pad.b", "B", "", &[]),
    known("pad.x", "X", "", &[]),
    known("pad.y", "Y", "", &[]),
    known("pad.cross", "Cross", "cross", &[]),
    known("pad.circle", "Circle", "circle", &[]),
    known("pad.square", "Square", "square", &[]),
    known("pad.triangle", "Triangle", "triangle", &[]),
    known("pad.up", "D-pad up", "padup", &[]),
    known("pad.down", "D-pad down", "paddown", &[]),
    known("pad.left", "D-pad left", "padleft", &[]),
    known("pad.right", "D-pad right", "padright", &[]),
    known("pad.dpad", "D-pad", "dpad", &[]),
    known("pad.lb", "LB", "", &["pad.l1"]),
    known("pad.rb", "RB", "", &["pad.r1"]),
    known("pad.lt", "LT", "", &["pad.l2"]),
    known("pad.rt", "RT", "", &["pad.r2"]),
    known("pad.ls", "Left stick", "stick", &["pad.l3"]),
    known("pad.rs", "Right stick", "stick", &["pad.r3"]),
    known("pad.view", "View", "view", &["pad.select", "pad.share"]),
    known("pad.menu", "Menu", "menu", &["pad.start", "pad.options"]),
    known("pad.home", "Home button", "ring", &[]),
];

pub const MODIFIERS: [&str; 6] = ["mod", "meta", "ctrl", "alt", "shift", "altgraph"];

fn find(text: &str) -> Option<&'static Known> {
    let name = text.trim().to_lowercase();
    KNOWN.iter().find(|known| known.code == name || known.signs.contains(&name.as_str()))
}

pub fn code(text: &str) -> String {
    if text == " " {
        return "space".into();
    }
    match find(text) {
        Some(known) => known.code.to_string(),
        None => text.trim().to_lowercase(),
    }
}

pub fn is_modifier(code: &str) -> bool {
    MODIFIERS.contains(&code)
}

fn chord(text: &str) -> KeyChord {
    if text.chars().count() < 2 || find(text).is_some() {
        return vec![code(text)];
    }
    let (front, plus) = match text.strip_suffix("++") {
        Some(front) => (front, true),
        None => (text, false),
    };
    let mut keys: KeyChord = front.split('+').map(str::trim).filter(|part| !part.is_empty()).map(code).collect();
    if plus {
        keys.push("plus".into());
    }
    keys
}

fn steps(text: &str) -> Vec<KeyChord> {
    if text == " " || find(text).is_some() {
        return vec![vec![code(text)]];
    }
    let tight = text.split('+').map(str::trim).collect::<Vec<_>>().join("+");
    let text = if text.trim_end().ends_with("++") { text } else { &tight };
    text.split_whitespace().filter(|word| *word != "then").map(chord).filter(|keys| !keys.is_empty()).collect()
}

impl KeyCombo {
    pub fn read(text: &str) -> KeyCombo {
        let ways = if text.contains(" / ") { text.split(" / ").collect() } else { vec![text] };
        KeyCombo { ways: ways.into_iter().map(steps).filter(|way| !way.is_empty()).collect() }
    }

    pub fn is_empty(&self) -> bool {
        self.ways.is_empty()
    }

    pub fn text(&self) -> String {
        let one = |way: &Vec<KeyChord>| way.iter().map(|keys| keys.iter().map(|key| if key == "plus" && keys.len() > 1 { "+" } else { key.as_str() }).collect::<Vec<_>>().join("+")).collect::<Vec<_>>().join(" ");
        self.ways.iter().map(one).collect::<Vec<_>>().join(" / ")
    }

    pub fn spoken(&self, system: KeySystem) -> String {
        let say = |system: KeySystem| {
            let one = |way: &Vec<KeyChord>| way.iter().map(|keys| keys.iter().map(|key| say_key(key, system)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(", then ");
            self.ways.iter().map(one).collect::<Vec<_>>().join(", or ")
        };
        if system != KeySystem::Unknown {
            return say(system);
        }
        let (apple, other) = (say(KeySystem::Apple), say(KeySystem::Other));
        if apple == other { apple } else { format!("{apple}, or {other}") }
    }

    pub fn aria(&self) -> Option<String> {
        let name = |key: &String, system: KeySystem| match key.as_str() {
            "mod" if system == KeySystem::Apple => "Meta".to_string(),
            "mod" | "ctrl" => "Control".to_string(),
            "altgraph" => "AltGraph".to_string(),
            "plus" => "plus".to_string(),
            "escape" => "Escape".to_string(),
            "arrowup" => "ArrowUp".to_string(),
            "arrowdown" => "ArrowDown".to_string(),
            "arrowleft" => "ArrowLeft".to_string(),
            "arrowright" => "ArrowRight".to_string(),
            "pageup" => "PageUp".to_string(),
            "pagedown" => "PageDown".to_string(),
            "delete" => "Delete".to_string(),
            other => {
                let mut letters = other.chars();
                letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
            }
        };
        let mut all: Vec<String> = Vec::new();
        for way in self.ways.iter().filter(|way| way.len() == 1) {
            for system in [KeySystem::Apple, KeySystem::Other] {
                let text = way[0].iter().map(|key| name(key, system)).collect::<Vec<_>>().join("+");
                if !all.contains(&text) {
                    all.push(text);
                }
            }
        }
        (!all.is_empty()).then(|| all.join(" "))
    }
}

pub fn joined(text: &str) -> bool {
    let text = text.trim();
    let plus = text.contains('+') && text.chars().any(|letter| letter != '+' && !letter.is_whitespace());
    (plus && find(text).is_none()) || text.contains(" then ") || text.contains(" / ")
}

pub fn coded(text: &str) -> bool {
    text.contains('.') && text.starts_with("pad.") || (text.chars().count() > 1 && text.chars().all(|letter| letter.is_ascii_lowercase() || letter == ' ') && find(text).is_some())
}

fn say_key(code: &str, system: KeySystem) -> String {
    match (code, system) {
        ("mod", KeySystem::Apple) => "Command".into(),
        ("mod" | "ctrl", _) => "Control".into(),
        ("meta", KeySystem::Other) => "Windows".into(),
        ("alt", KeySystem::Apple) => "Option".into(),
        ("enter", KeySystem::Apple) => "Return".into(),
        ("escape", _) => "Escape".into(),
        ("delete", _) => "Delete".into(),
        ("insert", _) => "Insert".into(),
        ("arrowup" | "arrowdown" | "arrowleft" | "arrowright", _) => format!("{} arrow", word(code, system)),
        ("plus", _) => "Plus".into(),
        ("-", _) => "Minus".into(),
        (",", _) => "Comma".into(),
        (".", _) => "Period".into(),
        ("/", _) => "Slash".into(),
        ("\\", _) => "Backslash".into(),
        ("?", _) => "Question mark".into(),
        ("`", _) => "Backtick".into(),
        ("[", _) => "Left bracket".into(),
        ("]", _) => "Right bracket".into(),
        (";", _) => "Semicolon".into(),
        ("'", _) => "Quote".into(),
        ("=", _) => "Equals".into(),
        _ => word(code, system),
    }
}

pub fn word(code: &str, system: KeySystem) -> String {
    match (code, system) {
        ("mod" | "meta", KeySystem::Apple) => "Cmd".into(),
        ("mod", _) => "Ctrl".into(),
        ("meta", _) => "Win".into(),
        ("alt", KeySystem::Apple) => "Option".into(),
        ("enter", KeySystem::Apple) => "Return".into(),
        ("backspace", KeySystem::Apple) => "Delete".into(),
        _ => match find(code) {
            Some(known) => known.word.into(),
            None if code.chars().count() <= 3 => code.to_uppercase(),
            None => {
                let mut letters = code.chars();
                letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
            }
        },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Legend {
    Icon(&'static str),
    Text(String),
}

pub fn legend(code: &str, system: KeySystem, words: KeyWords) -> Legend {
    let icon = match (code, system) {
        ("mod", KeySystem::Apple) => "command",
        ("mod", _) => "",
        ("meta", KeySystem::Other) => "windows",
        _ => find(code).map_or("", |known| known.icon),
    };
    let symbol = match words {
        KeyWords::Words => false,
        KeyWords::Symbols => true,
        KeyWords::Auto => match (code, system) {
            ("ctrl", _) => false,
            ("mod" | "meta", _) => true,
            ("alt" | "shift", system) => system == KeySystem::Apple,
            ("tab" | "home" | "end" | "pageup" | "pagedown" | "capslock" | "space" | "delete" | "contextmenu" | "printscreen", _) => false,
            _ => true,
        },
    };
    if symbol && !icon.is_empty() {
        Legend::Icon(icon)
    } else {
        Legend::Text(word(code, system))
    }
}

const ICONS: [(&str, &str); 55] = [
    ("command", "M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"),
    ("windows", "M4 4.5h7v7H4zM13 4.5h7v7h-7zM4 13.5h7v7H4zM13 13.5h7v7h-7z"),
    ("control", "M6 14l6-6 6 6"),
    ("option", "M3 5h6l6 14h6M14 5h7"),
    ("shift", "M9 19v-6H5l7-8 7 8h-4v6z"),
    ("caps", "M9 15v-3H5l7-8 7 8h-4v3zM9 20h6"),
    ("enter", "M9 9l-5 5 5 5M20 5v5a4 4 0 0 1-4 4H4"),
    ("space", "M3 13v3a1 1 0 0 0 1 1h16a1 1 0 0 0 1-1v-3"),
    ("tab", "M3 12h13M11 6l6 6-6 6M21 5v14"),
    ("backspace", "M9 5h11a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9l-7-7zM12 9l6 6M18 9l-6 6"),
    ("delete", "M15 5H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h11l7-7zM6 9l6 6M12 9l-6 6"),
    ("up", "M12 19V5M6 11l6-6 6 6"),
    ("down", "M12 5v14M6 13l6 6 6-6"),
    ("left", "M19 12H5M11 6l-6 6 6 6"),
    ("right", "M5 12h14M13 6l6 6-6 6"),
    ("arrows", "M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"),
    ("home", "M18 18L6 6M6 15V6h9"),
    ("end", "M6 6l12 12M18 9v9H9"),
    ("pageup", "M12 21V9M7 14l5-5 5 5M6 4h12"),
    ("pagedown", "M12 3v12M7 10l5 5 5-5M6 20h12"),
    ("globe", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M3 12h18M12 3c4.5 5 4.5 13 0 18M12 3c-4.5 5-4.5 13 0 18"),
    ("menu", "M4 6h16M4 12h16M4 18h16"),
    ("print", "M7 9V3h10v6M7 17H4V9h16v8h-3M7 14h10v7H7z"),
    ("power", "M12 3v9M18.4 6.6a9 9 0 1 1-12.8 0"),
    ("play", "M4 5l9 7-9 7zM17 5v14M21 5v14"),
    ("next", "M4 5l8 7-8 7zM12 5l8 7-8 7z"),
    ("previous", "M20 5l-8 7 8 7zM12 5l-8 7 8 7z"),
    ("mute", "M11 5L6 9H3v6h3l5 4zM16 9l6 6M22 9l-6 6"),
    ("volumeup", "M11 5L6 9H3v6h3l5 4zM15.5 9a4 4 0 0 1 0 6M18.5 6a8.5 8.5 0 0 1 0 12"),
    ("volumedown", "M11 5L6 9H3v6h3l5 4zM15.5 9a4 4 0 0 1 0 6"),
    ("bright", "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.4 1.4M17.6 17.6L19 19M19 5l-1.4 1.4M6.4 17.6L5 19"),
    ("dim", "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6M12 5v.1M12 19v.1M5 12h.1M19 12h.1M7 7h.1M17 17h.1M17 7h.1M7 17h.1"),
    ("mic", "M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21"),
    ("search", "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5"),
    ("lock", "M5 11h14v9H5zM8 11V8a4 4 0 0 1 8 0v3"),
    ("leftclick", "M12 2.5a7 7 0 0 1 7 7v5a7 7 0 0 1-14 0v-5a7 7 0 0 1 7-7M12 2.5v8M5 10.5h14@M12 2.5v8H5v-1a7 7 0 0 1 7-7z"),
    ("rightclick", "M12 2.5a7 7 0 0 1 7 7v5a7 7 0 0 1-14 0v-5a7 7 0 0 1 7-7M12 2.5v8M5 10.5h14@M12 2.5v8h7v-1a7 7 0 0 0-7-7z"),
    ("middleclick", "M12 2.5a7 7 0 0 1 7 7v5a7 7 0 0 1-14 0v-5a7 7 0 0 1 7-7@M10.2 6h3.6v5.4h-3.6z"),
    ("wheel", "M12 2.5a7 7 0 0 1 7 7v5a7 7 0 0 1-14 0v-5a7 7 0 0 1 7-7M12 7v4"),
    ("wheelup", "M12 2.5a7 7 0 0 1 7 7v5a7 7 0 0 1-14 0v-5a7 7 0 0 1 7-7M12 14V8M9.5 10L12 7.5l2.5 2.5"),
    ("wheeldown", "M12 2.5a7 7 0 0 1 7 7v5a7 7 0 0 1-14 0v-5a7 7 0 0 1 7-7M12 7.5v6M9.5 11.5L12 14l2.5-2.5"),
    ("drag", "M5 3l6 16 2.4-6.6L20 10zM16 16l5 5"),
    ("tap", "M9 12V5.5a1.5 1.5 0 0 1 3 0V11l5 1.2a2.5 2.5 0 0 1 2 2.6l-.4 3.7a3 3 0 0 1-3 2.5h-3.3a4 4 0 0 1-3.2-1.6L5.5 14a1.5 1.5 0 0 1 2.3-1.9z"),
    ("cross", "M6 6l12 12M18 6L6 18"),
    ("circle", "M12 4.5a7.5 7.5 0 1 0 0 15 7.5 7.5 0 0 0 0-15"),
    ("square", "M5.5 5.5h13v13h-13z"),
    ("triangle", "M12 4.5l8.5 14.5h-17z"),
    ("dpad", "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z"),
    ("padup", "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z@M9 3h6v6l-3 3-3-3z"),
    ("paddown", "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z@M9 21h6v-6l-3-3-3 3z"),
    ("padleft", "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z@M3 9v6h6l3-3-3-3z"),
    ("padright", "M9 3h6v6h6v6h-6v6H9v-6H3V9h6z@M21 9v6h-6l-3-3 3-3z"),
    ("stick", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 7.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9"),
    ("view", "M4 4h11v9H4zM9 13v6h11V9h-5"),
    ("ring", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 8v5"),
];

pub fn shape(name: &str) -> Option<(&'static str, &'static str)> {
    ICONS.iter().find(|(known, _)| *known == name).map(|(_, path)| path.split_once('@').unwrap_or((path, "")))
}

pub fn drawn(name: &str) -> String {
    let (line, fill) = shape(name).unwrap_or(("", ""));
    let solid = if name == "windows" { " fill=\"currentColor\" stroke=\"none\"" } else { "" };
    let full = if fill.is_empty() { String::new() } else { format!("<path d=\"{fill}\" fill=\"currentColor\"/>") };
    format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"{line}\"{solid}/>{full}</svg>")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyHit {
    pub key: String,
    pub code: String,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
    pub again: bool,
    pub text: String,
    pub now: f64,
}

impl KeyHit {
    pub fn name(&self) -> String {
        match self.key.as_str() {
            "Meta" | "OS" => "meta".into(),
            "Control" => "ctrl".into(),
            "Alt" => "alt".into(),
            key => code(key),
        }
    }

    pub fn spot(&self) -> String {
        let code = self.code.as_str();
        let one = |start: &str| code.strip_prefix(start).filter(|rest| rest.chars().count() == 1).map(str::to_lowercase);
        one("Key").or_else(|| one("Digit")).unwrap_or_else(|| match code {
            "Minus" => "-".into(),
            "Equal" => "=".into(),
            "Comma" => ",".into(),
            "Period" => ".".into(),
            "Slash" => "/".into(),
            "Backslash" => "\\".into(),
            "Semicolon" => ";".into(),
            "Quote" => "'".into(),
            "Backquote" => "`".into(),
            "BracketLeft" => "[".into(),
            "BracketRight" => "]".into(),
            _ => String::new(),
        })
    }

    pub fn flags(&self) -> Vec<&'static str> {
        [("ctrl", self.ctrl), ("alt", self.alt), ("shift", self.shift), ("meta", self.meta)].into_iter().filter(|(_, on)| *on).map(|(name, _)| name).collect()
    }

    pub fn best(&self) -> String {
        let (name, spot) = (self.name(), self.spot());
        let plain = name.chars().count() == 1 && name.is_ascii() && !(self.shift && !name.chars().all(char::is_alphanumeric));
        if self.shift && !(self.ctrl || self.alt || self.meta) && name.len() == 1 && name.chars().all(|sign| sign.is_ascii_punctuation()) {
            return name;
        }
        let odd = !name.is_ascii() || name == "dead" || (self.shift && name.chars().count() == 1 && !plain);
        if odd && !spot.is_empty() { spot } else { name }
    }

    pub fn is(&self, keys: &[String], system: KeySystem) -> bool {
        let Some(last) = keys.last() else { return false };
        let wants = |name: &str| keys.iter().any(|key| key == name);
        let (name, spot) = (self.name(), self.spot());
        let named = name == *last || (last == "mod" && matches!(name.as_str(), "meta" | "ctrl"));
        let single = last.chars().count() == 1 || last == "plus";
        let readable = name.chars().count() == 1 && name.chars().all(|letter| letter.is_ascii_alphanumeric());
        if !(named || (single && !readable && spot == *last)) {
            return false;
        }
        let own = |modifier: &str| is_modifier(last) && name == modifier;
        let command = if wants("mod") && !own("meta") && !own("ctrl") {
            match system {
                KeySystem::Apple => self.meta && self.ctrl == wants("ctrl"),
                KeySystem::Other => self.ctrl && self.meta == wants("meta"),
                KeySystem::Unknown => self.meta != self.ctrl,
            }
        } else {
            (own("ctrl") || self.ctrl == wants("ctrl")) && (own("meta") || self.meta == wants("meta"))
        };
        let loose = named && single && !last.chars().all(char::is_alphanumeric) && !wants("shift") || last == "plus" && !wants("shift");
        command && (own("alt") || self.alt == wants("alt")) && (own("shift") || loose || self.shift == wants("shift"))
    }
}

const TAKEN: [(&str, &str, bool); 27] = [
    ("mod+w", "closes the tab", true),
    ("mod+t", "opens a new tab", true),
    ("mod+n", "opens a new window", true),
    ("mod+q", "quits the browser", true),
    ("mod+shift+n", "opens a private window", true),
    ("mod+shift+t", "opens the last closed tab", true),
    ("mod+shift+w", "closes the window", true),
    ("mod+tab", "switches between apps", true),
    ("alt+tab", "switches between windows", true),
    ("alt+f4", "closes the window", true),
    ("ctrl+tab", "switches tabs", true),
    ("mod+space", "belongs to the system", true),
    ("mod+m", "minimizes the window on a Mac", true),
    ("mod+h", "hides the window on a Mac", true),
    ("mod+r", "reloads the page", false),
    ("mod+shift+r", "reloads the page", false),
    ("f5", "reloads the page", false),
    ("mod+l", "moves to the address bar", false),
    ("mod+s", "opens the save window", false),
    ("mod+p", "opens the print window", false),
    ("mod+f", "searches the page", false),
    ("mod+g", "searches the page", false),
    ("mod+d", "adds a bookmark", false),
    ("mod+o", "opens a file", false),
    ("f11", "turns full screen on and off", false),
    ("f12", "opens the developer tools", false),
    ("mod+shift+i", "opens the developer tools", false),
];

pub fn reserved(combo: &KeyCombo, system: KeySystem) -> Option<String> {
    let first = combo.ways.first()?.first()?;
    let own = |key: &str| match (key, system) {
        ("meta", KeySystem::Apple) | ("ctrl", KeySystem::Other) => "mod".to_string(),
        (key, _) => key.to_string(),
    };
    let sorted = |keys: Vec<String>| {
        let mut keys = keys;
        keys.sort();
        keys
    };
    let mine = sorted(first.iter().map(|key| own(key)).collect());
    let (_, what, never) = TAKEN.iter().find(|(keys, ..)| sorted(chord(keys)) == mine)?;
    let end = if *never { "It may never reach your page." } else { "Both will happen." };
    Some(format!("In the browser this {what}. {end}"))
}

pub fn same(one: &str, two: &str, system: KeySystem) -> bool {
    let plain = |text: &str| -> Vec<Vec<KeyChord>> {
        let mut ways = KeyCombo::read(text).ways;
        for keys in ways.iter_mut().flatten() {
            for key in keys.iter_mut().filter(|key| *key == "mod") {
                *key = if system == KeySystem::Apple { "meta".into() } else { "ctrl".into() };
            }
            keys.sort();
        }
        ways
    };
    let (one, two) = (plain(one), plain(two));
    one.iter().any(|way| two.contains(way))
}
