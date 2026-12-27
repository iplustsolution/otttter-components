pub struct Theme {
    pub name: &'static str,
    pub dark: bool,
    pub paper: &'static str,
    pub text: &'static str,
    pub main: &'static str,
    pub inks: [&'static str; 12],
}

pub const LETTERS: [char; 12] = ['w', 'n', 't', 's', 'd', 'c', 'p', 'f', 'k', 'g', 'y', 'x'];

const fn theme(name: &'static str, dark: bool, [paper, text, main]: [&'static str; 3], inks: [&'static str; 12]) -> Theme {
    Theme { name, dark, paper, text, main, inks }
}

pub const THEMES: [Theme; 18] = [
    theme("night", true, ["#0f0d0c", "#f5f5f4", "#fb923c"], ["#f0abfc", "#7dd3fc", "#5eead4", "#86efac", "#fdba74", "#a8a29e", "#d6d3d1", "#c4b5fd", "#93c5fd", "#fda4af", "#86efac", "#fca5a5"]),
    theme("abyss", true, ["#07111f", "#d7e5f7", "#38bdf8"], ["#7cc4ff", "#ffd479", "#63e6d8", "#a6e59a", "#ff9e7a", "#7d93ad", "#b4c6db", "#b9a7ff", "#8fd6ff", "#ff8fa8", "#7ee2a0", "#ff8f8f"]),
    theme("nebula", true, ["#130e24", "#e9e3fb", "#a78bfa"], ["#ff8ad4", "#8bd3ff", "#ffd68a", "#a9f0c4", "#ffa98a", "#9386b8", "#c9bfe6", "#c3a6ff", "#9db4ff", "#ff93b5", "#8ff0b8", "#ff97a6"]),
    theme("moss", true, ["#0c1510", "#dfeade", "#84cc16"], ["#a5d66f", "#f2d479", "#7fd8c2", "#c9dd8a", "#f0a873", "#8a9c8c", "#bccabb", "#d3b8ee", "#9ad1e6", "#f29c9c", "#a5e075", "#f59a8e"]),
    theme("ember", true, ["#1a0f0b", "#f7e6da", "#f97316"], ["#ff8f6b", "#ffc66b", "#f0b99a", "#d8c26a", "#ff9d5c", "#a88d80", "#d8c0b2", "#f3a1b7", "#f5cfa0", "#ff8787", "#c9d67a", "#ff8a7a"]),
    theme("carbon", true, ["#121212", "#ededed", "#ffffff"], ["#ffffff", "#ffffff", "#d0d0d0", "#b0b0b0", "#d9d9d9", "#8a8a8a", "#c0c0c0", "#dcdcdc", "#e4e4e4", "#f2f2f2", "#9fd8b0", "#f0a3a3"]),
    theme("synth", true, ["#1b1033", "#fbeaff", "#f472d0"], ["#ff7edb", "#36f9f6", "#fede5d", "#ffb38a", "#ff9e64", "#a08fc9", "#d3c4f0", "#c8a2ff", "#72f1d8", "#fe8a9b", "#72f1b8", "#ff8b98"]),
    theme("ocean", true, ["#0b1b24", "#d8ecf0", "#22d3ee"], ["#5ad1e8", "#f0cb85", "#7ce0c3", "#a5e2a0", "#f4a27e", "#7f9ba6", "#b5cdd4", "#c4b2f5", "#8ec9f2", "#f297a7", "#86e6a6", "#f79a92"]),
    theme("plum", true, ["#1c0f1c", "#f6e4f3", "#e879f9"], ["#f28fe0", "#a7c7ff", "#ffcf8f", "#b8e0a0", "#ffab91", "#a48aa3", "#d6bfd3", "#cdaeff", "#a9bdf5", "#ff93aa", "#9fe6a8", "#ff9a9a"]),
    theme("terminal", true, ["#04110a", "#b9f8cf", "#4ade80"], ["#6ee7a0", "#d9f99d", "#5eead4", "#a7f3d0", "#fde68a", "#6b9a7c", "#8fd3a8", "#99f6e4", "#bbf7d0", "#86efac", "#4ade80", "#fca5a5"]),
    theme("contrast", true, ["#000000", "#ffffff", "#facc15"], ["#ffe14d", "#7fe7ff", "#9dffcb", "#c6ff8f", "#ffc08a", "#c4c4c4", "#e6e6e6", "#e2c2ff", "#a9d4ff", "#ffb3c4", "#8dffa0", "#ffa8a8"]),
    theme("paper", false, ["#fcfbf9", "#292524", "#ea580c"], ["#a21caf", "#1d4ed8", "#0f766e", "#166534", "#a8480a", "#6b645f", "#57534e", "#6d28d9", "#0369a1", "#be123c", "#166534", "#b91c1c"]),
    theme("linen", false, ["#faf3e6", "#40352a", "#b45309"], ["#9a3412", "#1f5f8b", "#5b6b12", "#2f6b3c", "#a1430f", "#776a55", "#5f5342", "#7a3e8e", "#205f86", "#a8323e", "#2c6a36", "#a82a22"]),
    theme("frost", false, ["#f3f7fb", "#1f2d3d", "#0284c7"], ["#1d5fc2", "#6b3fb0", "#0b6e78", "#1f6b46", "#a4460c", "#5c6b7c", "#46566a", "#5a47bd", "#0a5f93", "#b0264f", "#1f6b46", "#b3261e"]),
    theme("sakura", false, ["#fff5f7", "#4a2835", "#db2777"], ["#b8246d", "#5a45b5", "#0d6b6b", "#3b6b2e", "#a84314", "#83606c", "#6d4a57", "#8a36ad", "#1f5d99", "#b91c4a", "#37692b", "#b3202a"]),
    theme("mint", false, ["#f1faf5", "#1d352b", "#059669"], ["#0b7a53", "#1f5fae", "#0c6d7c", "#47690c", "#a1470f", "#577064", "#40594d", "#6a42b0", "#15628a", "#b12d53", "#1b6d3c", "#b02a23"]),
    theme("mono", false, ["#ffffff", "#171717", "#171717"], ["#000000", "#000000", "#3a3a3a", "#525252", "#2f2f2f", "#6f6f6f", "#4d4d4d", "#2b2b2b", "#262626", "#111111", "#1b6338", "#a52222"]),
    theme("citrus", false, ["#fefce8", "#3a3413", "#ca8a04"], ["#9a4a00", "#1c5fa8", "#4c6a0a", "#2b6b2f", "#a33a10", "#716a3f", "#575027", "#7540a8", "#155f7d", "#ab2a3f", "#2b6b2f", "#ab2620"]),
];

pub fn find(name: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.name.eq_ignore_ascii_case(name.trim()))
}

impl Theme {
    pub fn vars(&self) -> String {
        let mut out = format!("--cb-p:{};--cb-m:{};--cb-h:{};color-scheme:{}", self.paper, self.text, self.main, if self.dark { "dark" } else { "light" });
        for (letter, color) in LETTERS.iter().zip(self.inks) {
            out.push_str(&format!(";--ik-{letter}:{color}"));
        }
        out
    }
}
