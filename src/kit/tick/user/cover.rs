use super::User;
use crate::kit::tick::{part, Kid, Part};
use crate::kit::hash;
use crate::Color;

const ARTS: [&str; 8] = ["mesh", "aurora", "waves", "rings", "grid", "beams", "dots", "topo"];

pub(super) fn tint(color: Color) -> &'static str {
    match color {
        Color::Default | Color::Stone => "[--us-h:#57534e]",
        Color::Primary | Color::Orange => "[--us-h:#ea580c]",
        Color::Secondary | Color::Violet => "[--us-h:#7c3aed]",
        Color::Success | Color::Emerald => "[--us-h:#059669]",
        Color::Warning | Color::Amber => "[--us-h:#d97706]",
        Color::Danger | Color::Red => "[--us-h:#dc2626]",
        Color::Info | Color::Sky => "[--us-h:#0284c7]",
        Color::Slate => "[--us-h:#475569]",
        Color::Gray => "[--us-h:#4b5563]",
        Color::Zinc => "[--us-h:#52525b]",
        Color::Neutral => "[--us-h:#525252]",
        Color::Yellow => "[--us-h:#ca8a04]",
        Color::Lime => "[--us-h:#65a30d]",
        Color::Green => "[--us-h:#16a34a]",
        Color::Teal => "[--us-h:#0d9488]",
        Color::Cyan => "[--us-h:#0891b2]",
        Color::Blue => "[--us-h:#2563eb]",
        Color::Indigo => "[--us-h:#4f46e5]",
        Color::Purple => "[--us-h:#9333ea]",
        Color::Fuchsia => "[--us-h:#c026d3]",
        Color::Pink => "[--us-h:#db2777]",
        Color::Rose => "[--us-h:#e11d48]",
    }
}

fn waves(seed: u32) -> String {
    let mut body = String::new();
    for layer in 0..4u32 {
        let high = 44 + layer * 30;
        let lean = ((seed >> (layer * 3)) % 34) as i32 - 17;
        let (near, far) = (high as i32 - 34 + lean, high as i32 + 34 - lean);
        body += &format!("<path opacity=\".{}\" d=\"M0 {high}C110 {near} 190 {near} 300 {high}S490 {far} 600 {high}V200H0z\"/>", 16 + layer * 9);
    }
    format!("<svg viewBox=\"0 0 600 200\" preserveAspectRatio=\"none\" fill=\"#fff\" aria-hidden=\"true\">{body}</svg>")
}

fn topo(seed: u32) -> String {
    let mut body = String::new();
    for (at, (x, y)) in [(130 + seed % 90, 60 + seed % 50), (430 + (seed >> 5) % 90, 120 - (seed >> 7) % 60)].into_iter().enumerate() {
        for ring in 1..9u32 {
            let (wide, tall) = (ring * 26 + at as u32 * 5, ring * 17 + (seed >> ring) % 7);
            let bend = (seed >> (ring + 2)) % 13;
            body += &format!(
                "<path d=\"M{} {y}C{} {} {} {} {x} {}S{} {} {} {y}S{} {} {x} {}S{} {} {} {y}z\"/>",
                x as i32 - wide as i32,
                x as i32 - wide as i32,
                y as i32 - tall as i32 / 2 - bend as i32,
                x as i32 - wide as i32 / 2,
                y as i32 - tall as i32,
                y as i32 - tall as i32,
                x + wide,
                y as i32 - tall as i32 / 2,
                x + wide,
                x + wide / 2,
                y + tall + bend,
                y + tall,
                x as i32 - wide as i32,
                y + tall / 2,
                x as i32 - wide as i32,
            );
        }
    }
    format!("<svg viewBox=\"0 0 600 200\" preserveAspectRatio=\"xMidYMid slice\" fill=\"none\" stroke=\"#fff\" stroke-opacity=\".5\" stroke-width=\"1.4\" aria-hidden=\"true\">{body}</svg>")
}

pub(super) fn drawn<N>(who: &User<()>, more: Option<&str>) -> Part<N> {
    let seed = hash(&format!("cover {}", who.who().to_lowercase()));
    let art = who.cover_art.as_deref().and_then(|name| ARTS.into_iter().find(|known| *known == name.trim())).unwrap_or("mesh");
    let cover = part("span", crate::tw("ot-us-cover", more)).set("aria-hidden", "true").set("data-art", art).set("data-turn", (seed % 4).to_string()).when(who.has("drift"), "data-drift", "true");
    match art {
        "waves" => cover.add(Kid::Draw(waves(seed))),
        "topo" => cover.add(Kid::Draw(topo(seed))),
        _ => cover,
    }
}

pub(super) fn cover<N>(who: &User<()>) -> Part<N> {
    let cover = drawn(who, who.cover_class.as_deref());
    let photo = who.cover.as_deref().map(str::trim).filter(|src| !src.is_empty());
    cover.all(photo.map(|src| {
        let class = match who.cover_position.as_deref().map(str::trim) {
            Some("top") => "object-top",
            Some("bottom") => "object-bottom",
            Some("left") => "object-left",
            Some("right") => "object-right",
            _ => "object-center",
        };
        part("img", class).set("src", src).set("alt", "").set("loading", "lazy").set("draggable", "false")
    }))
}
