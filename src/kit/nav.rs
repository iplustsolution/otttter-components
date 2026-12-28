use crate::Color;

macro_rules! accent {
    ($h:literal) => {
        concat!(
            "[--o-a:var(--color-", $h, "-500)] [--o-a-ink:var(--color-", $h, "-700)] dark:[--o-a-ink:var(--color-", $h, "-400)] ",
            "[--o-a-soft:color-mix(in_oklab,var(--color-", $h, "-500)_13%,transparent)] dark:[--o-a-soft:color-mix(in_oklab,var(--color-", $h, "-400)_17%,transparent)]"
        )
    };
}

const INK_ACCENT: &str = "[--o-a:var(--color-stone-900)] dark:[--o-a:var(--color-white)] [--o-a-ink:var(--color-stone-950)] dark:[--o-a-ink:var(--color-white)] [--o-a-soft:color-mix(in_oklab,var(--color-stone-900)_7%,transparent)] dark:[--o-a-soft:color-mix(in_oklab,var(--color-white)_10%,transparent)]";

pub fn accent(color: Option<Color>) -> &'static str {
    match color.unwrap_or_default() {
        Color::Default => INK_ACCENT,
        Color::Primary | Color::Orange => accent!("orange"),
        Color::Secondary | Color::Violet => accent!("violet"),
        Color::Success | Color::Emerald => accent!("emerald"),
        Color::Warning | Color::Amber => accent!("amber"),
        Color::Danger | Color::Red => accent!("red"),
        Color::Info | Color::Sky => accent!("sky"),
        Color::Slate => accent!("slate"),
        Color::Gray => accent!("gray"),
        Color::Zinc => accent!("zinc"),
        Color::Neutral => accent!("neutral"),
        Color::Stone => accent!("stone"),
        Color::Yellow => accent!("yellow"),
        Color::Lime => accent!("lime"),
        Color::Green => accent!("green"),
        Color::Teal => accent!("teal"),
        Color::Cyan => accent!("cyan"),
        Color::Blue => accent!("blue"),
        Color::Indigo => accent!("indigo"),
        Color::Purple => accent!("purple"),
        Color::Fuchsia => accent!("fuchsia"),
        Color::Pink => accent!("pink"),
        Color::Rose => accent!("rose"),
    }
}

pub fn accent_bank() -> String {
    let mut out: Vec<&str> = Color::ALL.iter().map(|color| accent(Some(*color))).collect();
    out.push(INK_ACCENT);
    out.join(" ")
}

pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pairs(pub Vec<(String, String)>);

impl Pairs {
    pub fn iter(&self) -> std::slice::Iter<'_, (String, String)> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for Pairs {
    fn from(items: [(A, B); N]) -> Pairs {
        Pairs(items.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }
}

impl<S: ToString, const N: usize> From<[[S; 2]; N]> for Pairs {
    fn from(items: [[S; 2]; N]) -> Pairs {
        Pairs(items.iter().map(|[a, b]| (a.to_string(), b.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for Pairs {
    fn from(items: Vec<(A, B)>) -> Pairs {
        Pairs(items.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }
}

impl<S: ToString> From<Vec<[S; 2]>> for Pairs {
    fn from(items: Vec<[S; 2]>) -> Pairs {
        Pairs(items.iter().map(|[a, b]| (a.to_string(), b.to_string())).collect())
    }
}

impl From<crate::Rows> for Pairs {
    fn from(rows: crate::Rows) -> Pairs {
        Pairs(rows.0.into_iter().map(|row| (row.first().cloned().unwrap_or_default(), row.get(1).cloned().unwrap_or_default())).collect())
    }
}
