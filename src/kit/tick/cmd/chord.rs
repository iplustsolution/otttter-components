#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chord {
    key: String,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
    either: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tap {
    pub key: String,
    pub code: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub again: bool,
}

const NAMES: [(&str, &str); 16] = [
    ("esc", "escape"), ("space", " "), ("up", "arrowup"), ("down", "arrowdown"), ("left", "arrowleft"), ("right", "arrowright"), ("return", "enter"), ("del", "delete"), ("plus", "+"),
    ("↵", "enter"), ("⏎", "enter"), ("⌫", "backspace"), ("↑", "arrowup"), ("↓", "arrowdown"), ("←", "arrowleft"), ("→", "arrowright"),
];

const SIGNS: [(&str, &str); 9] = [
    ("enter", "↵"), ("backspace", "⌫"), ("delete", "⌦"), ("arrowup", "↑"), ("arrowdown", "↓"), ("arrowleft", "←"), ("arrowright", "→"), (" ", "Space"), ("escape", "Esc"),
];

impl Chord {
    pub fn read(text: &str) -> Option<Chord> {
        let mut spaced = String::new();
        for c in text.trim().chars() {
            match c {
                '⌘' | '⌃' | '⌥' | '⇧' => {
                    spaced.push('+');
                    spaced.push_str(match c {
                        '⌘' => "mod",
                        '⌃' => "ctrl",
                        '⌥' => "alt",
                        _ => "shift",
                    });
                    spaced.push('+');
                }
                c => spaced.extend(c.to_lowercase()),
            }
        }
        let spaced = if spaced.ends_with("++") { format!("{}+plus", spaced.trim_end_matches('+')) } else { spaced };
        let parts: Vec<&str> = spaced.split(['+', ' ']).map(str::trim).filter(|part| !part.is_empty()).collect();
        let (key, held) = parts.split_last()?;
        let mut chord = Chord::default();
        for part in held {
            match *part {
                "ctrl" | "control" => chord.ctrl = true,
                "alt" | "option" => chord.alt = true,
                "shift" => chord.shift = true,
                "meta" | "super" | "win" => chord.meta = true,
                "mod" | "cmd" | "command" => chord.either = true,
                _ => return None,
            }
        }
        if matches!(*key, "ctrl" | "control" | "alt" | "option" | "shift" | "meta" | "mod" | "cmd" | "command" | "then") {
            return None;
        }
        chord.key = NAMES.iter().find(|(name, _)| name == key).map_or(key.to_string(), |(_, known)| known.to_string());
        Some(chord)
    }

    pub fn quiet(&self) -> bool {
        let far = self.key.len() > 1 && self.key.starts_with('f') && self.key[1..].chars().all(|c| c.is_ascii_digit());
        self.either || self.ctrl || self.meta || far
    }

    pub fn hit(&self, tap: &Tap) -> bool {
        let low = tap.key.to_lowercase();
        let readable = low.chars().count() == 1 && low.chars().all(|c| c.is_ascii_alphanumeric());
        let code = tap.code.to_lowercase();
        let named = low == self.key;
        let coded = !readable && (code == format!("key{}", self.key) || code == format!("digit{}", self.key));
        let command = if self.either { tap.ctrl != tap.meta } else { tap.ctrl == self.ctrl && tap.meta == self.meta };
        let shift = tap.shift == self.shift || (named && !self.key.chars().all(char::is_alphanumeric));
        (named || coded) && command && tap.alt == self.alt && shift
    }

    pub fn caps(&self, mac: bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (on, apple, other) in [(self.ctrl, "⌃", "Ctrl"), (self.either && !mac, "", "Ctrl"), (self.alt, "⌥", "Alt"), (self.shift, "⇧", "Shift"), (self.meta || (self.either && mac), "⌘", "Win")] {
            if on {
                out.push(if mac { apple } else { other }.to_string());
            }
        }
        let mut letters = self.key.chars();
        let plain = letters.next().map(|c| c.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default();
        out.push(SIGNS.iter().find(|(name, _)| *name == self.key).map_or(plain, |(_, sign)| sign.to_string()));
        out
    }

    pub fn spoken(&self) -> String {
        let one = |ctrl: bool, meta: bool| {
            let held = [(ctrl, "Control"), (meta, "Meta"), (self.alt, "Alt"), (self.shift, "Shift")];
            let key = if self.key == " " { "Space" } else { &self.key };
            held.iter().filter(|(on, _)| *on).map(|(_, name)| *name).chain([key]).collect::<Vec<&str>>().join("+")
        };
        if self.either {
            format!("{} {}", one(false, true), one(true, false))
        } else {
            one(self.ctrl, self.meta)
        }
    }
}

pub fn caps(text: &str, mac: bool) -> Vec<String> {
    match Chord::read(text) {
        Some(chord) => chord.caps(mac),
        None => text.split([' ', '+']).filter(|part| !part.is_empty()).map(String::from).collect(),
    }
}
