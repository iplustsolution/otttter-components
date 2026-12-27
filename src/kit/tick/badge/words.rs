use otttter_icon::Icon;

use crate::{icons, Color, Visual};

#[derive(Debug, Default)]
pub struct Kind {
    pub text: String,
    pub color: Option<Color>,
    pub icon: Option<Visual>,
    pub dashed: bool,
    pub live: bool,
    pub mono: bool,
}

type Row = (&'static str, Color, fn() -> Icon);

const STATES: [Row; 45] = [
    ("paid|success|successful|succeeded|completed|complete|done|approved|delivered|passed|passing|resolved|confirmed|fulfilled|signed|accepted|in stock|available|ok|operational|settled", Color::Emerald, icons::circle_check),
    ("active|open|enabled|running|healthy|ready|online|connected|on|on track", Color::Emerald, icons::circle_dot),
    ("published|public|production|prod|deployed", Color::Emerald, icons::globe),
    ("shipped|shipping|in transit|on the way|out for delivery|dispatched", Color::Sky, icons::truck),
    ("processing|in progress|syncing|building|deploying|working|started|doing", Color::Blue, icons::refresh_cw),
    ("in review|reviewing|review|under review|viewed", Color::Violet, icons::eye),
    ("sent|submitted", Color::Sky, icons::send),
    ("invited|unread", Color::Sky, icons::mail),
    ("scheduled|upcoming|booked|planned", Color::Indigo, icons::calendar),
    ("new|just in|fresh|updated", Color::Sky, icons::sparkle),
    ("ai|generated|ai generated|smart", Color::Violet, icons::sparkles),
    ("beta|experimental|labs|canary", Color::Violet, icons::flask_conical),
    ("alpha|early access|preview", Color::Fuchsia, icons::rocket),
    ("staging|test|sandbox", Color::Amber, icons::flask_conical),
    ("development|dev|local", Color::Sky, icons::terminal),
    ("pro|premium|plus|enterprise|vip|owner", Color::Amber, icons::crown),
    ("verified|official|trusted", Color::Sky, icons::badge_check),
    ("secure|protected|insured", Color::Emerald, icons::shield_check),
    ("merged", Color::Violet, icons::git_merge),
    ("closed", Color::Red, icons::git_pull_request),
    ("pending|waiting|queued|awaiting payment|in queue|soon|coming soon", Color::Amber, icons::clock),
    ("on hold|paused|snoozed|stopped", Color::Amber, icons::circle_pause),
    ("trial|trialing|expiring|expires soon", Color::Amber, icons::hourglass),
    ("warning|at risk|low stock|degraded|unstable|limited|partial|partially paid|needs attention", Color::Amber, icons::triangle_exclamation_point),
    ("failed|error|rejected|declined|critical|down|failing|crashed|denied|bounced|lost", Color::Red, icons::circle_x),
    ("overdue|past due|late|unpaid|action needed|off track|disputed", Color::Red, icons::circle_exclamation_point),
    ("blocked|suspended|banned|out of stock|sold out|spam", Color::Red, icons::ban),
    ("draft|unsaved", Color::Stone, icons::file_pen),
    ("archived|retired", Color::Stone, icons::archive),
    ("cancelled|canceled|inactive|disabled|void|voided|off|skipped|expired|ended|deprecated", Color::Stone, icons::ban),
    ("refunded|returned|reversed|reverted|partially refunded", Color::Stone, icons::undo_2),
    ("private|locked|hidden|read only", Color::Stone, icons::lock),
    ("todo|to do|backlog|not started|unknown|none", Color::Stone, icons::circle_dashed),
    ("offline|away|asleep|sleeping", Color::Stone, icons::moon),
    ("hot|trending|popular|bestseller|best seller", Color::Orange, icons::flame),
    ("sale|discount|deal|offer|clearance", Color::Rose, icons::tag),
    ("free|gift|bonus", Color::Emerald, icons::gift),
    ("featured|recommended|top rated|editors choice", Color::Amber, icons::star),
    ("winner|champion", Color::Amber, icons::trophy),
    ("fast|instant", Color::Yellow, icons::zap),
    ("bot|automated|automation", Color::Indigo, icons::bot),
    ("bug|regression", Color::Red, icons::bug),
    ("maintenance|under maintenance|repair", Color::Blue, icons::wrench),
    ("team|shared|members", Color::Blue, icons::users),
    ("live|on air|recording|streaming", Color::Rose, icons::radio),
];
pub const READY: [&str; 6] = ["verified", "live", "new", "beta", "pro", "ai"];
const REASONS: [(u32, &str); 27] = [
    (100, "Continue"), (101, "Switching Protocols"), (200, "OK"), (201, "Created"), (202, "Accepted"), (204, "No Content"), (206, "Partial Content"), (301, "Moved"), (302, "Found"), (304, "Not Modified"),
    (307, "Temporary Redirect"), (308, "Permanent Redirect"), (400, "Bad Request"), (401, "Unauthorized"), (402, "Payment Required"), (403, "Forbidden"), (404, "Not Found"), (405, "Method Not Allowed"),
    (408, "Timeout"), (409, "Conflict"), (410, "Gone"), (418, "Teapot"), (422, "Unprocessable"), (429, "Too Many Requests"), (500, "Server Error"), (502, "Bad Gateway"), (503, "Unavailable"),
];
const LANGUAGES: [(&str, &str, &str); 34] = [
    ("rust|rs", "Rust", "#dea584"), ("javascript|js", "JavaScript", "#f1e05a"), ("typescript|ts", "TypeScript", "#3178c6"), ("python|py", "Python", "#3572a5"), ("go|golang", "Go", "#00add8"), ("c", "C", "#8a8a8a"),
    ("c++|cpp", "C++", "#f34b7d"), ("c#|csharp", "C#", "#178600"), ("java", "Java", "#b07219"), ("kotlin|kt", "Kotlin", "#a97bff"), ("swift", "Swift", "#f05138"), ("dart", "Dart", "#00b4ab"), ("ruby|rb", "Ruby", "#cc342d"),
    ("php", "PHP", "#777bb4"), ("html", "HTML", "#e34c26"), ("css", "CSS", "#663399"), ("scss|sass", "Sass", "#c6538c"), ("shell|bash|sh", "Shell", "#89e051"), ("sql", "SQL", "#e38c00"), ("zig", "Zig", "#ec915c"),
    ("elixir|ex", "Elixir", "#8e6bad"), ("haskell|hs", "Haskell", "#8f74c4"), ("scala", "Scala", "#c22d40"), ("lua", "Lua", "#5a5ad6"), ("r", "R", "#198ce7"), ("julia", "Julia", "#a270ba"), ("vue", "Vue", "#41b883"),
    ("svelte", "Svelte", "#ff3e00"), ("json", "JSON", "#8c8c8c"), ("yaml|yml", "YAML", "#cb171e"), ("toml", "TOML", "#9c4221"), ("markdown|md", "Markdown", "#3b82f6"), ("wasm|webassembly", "WebAssembly", "#654ff0"), ("ocaml", "OCaml", "#ef7a08"),
];

fn title(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() == 2 && text.eq_ignore_ascii_case("ai") {
        return "AI".into();
    }
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect::<String>().replace(['_', '-'], " ")).unwrap_or_default()
}

fn drawn(icon: Icon) -> Option<Visual> {
    Some(icon.into())
}

pub fn state(word: &str) -> Kind {
    let key = word.trim().to_lowercase().replace(['_', '-'], " ").replace('\'', "");
    let row = STATES.iter().find(|(names, ..)| names.split('|').any(|name| name == key));
    let live = matches!(key.as_str(), "live" | "on air" | "recording" | "streaming");
    let dashed = matches!(key.as_str(), "draft" | "unsaved" | "todo" | "to do" | "backlog" | "not started");
    Kind {
        text: title(word),
        color: Some(row.map_or(Color::Default, |(_, color, _)| *color)),
        icon: if live { None } else { row.and_then(|(.., icon)| drawn(icon())) },
        dashed,
        live,
        mono: false,
    }
}

pub fn method(word: &str) -> Kind {
    let text = word.trim().to_uppercase();
    let color = match text.as_str() {
        "GET" => Color::Blue,
        "POST" => Color::Emerald,
        "PUT" => Color::Amber,
        "PATCH" => Color::Violet,
        "DELETE" => Color::Red,
        "OPTIONS" => Color::Fuchsia,
        "WS" | "WSS" | "SSE" => Color::Cyan,
        _ => Color::Stone,
    };
    Kind { text, color: Some(color), mono: true, ..Kind::default() }
}

pub fn code(number: u32) -> Kind {
    let color = match number {
        0..=199 => Color::Stone,
        200..=299 => Color::Emerald,
        300..=399 => Color::Sky,
        400..=499 => Color::Amber,
        _ => Color::Red,
    };
    let reason = REASONS.iter().find(|(known, _)| *known == number).map_or(String::new(), |(_, reason)| format!(" {reason}"));
    Kind { text: format!("{number}{reason}"), color: Some(color), ..Kind::default() }
}

pub fn language(word: &str) -> Kind {
    let key = word.trim().to_lowercase();
    let found = LANGUAGES.iter().find(|(names, ..)| names.split('|').any(|name| name == key));
    let (text, hex) = found.map_or_else(|| (title(word), "#8c8c8c"), |(_, text, hex)| (text.to_string(), hex));
    let dot = format!("<svg viewBox=\"0 0 12 12\" aria-hidden=\"true\"><circle cx=\"6\" cy=\"6\" r=\"4.6\" fill=\"{hex}\" stroke=\"currentColor\" stroke-opacity=\".25\"/></svg>");
    Kind { text, icon: Some(Visual::Svg(dot)), ..Kind::default() }
}

pub fn version(text: &str) -> Kind {
    let text = text.trim();
    let early = ["alpha", "beta", "rc", "canary", "next", "dev"].iter().any(|word| text.to_lowercase().contains(word));
    let shown = if text.starts_with(|c: char| c.is_ascii_digit()) { format!("v{text}") } else { text.to_string() };
    Kind { text: shown, color: Some(if early { Color::Amber } else { Color::Default }), icon: drawn(icons::tag()), mono: true, ..Kind::default() }
}

pub fn priority(word: &str) -> Kind {
    let (level, color) = match word.trim().to_lowercase().as_str() {
        "urgent" | "critical" | "p0" | "highest" => (4, Color::Red),
        "high" | "p1" => (3, Color::Orange),
        "medium" | "normal" | "p2" => (2, Color::Amber),
        "low" | "p3" => (1, Color::Sky),
        _ => (0, Color::Stone),
    };
    let bars = if level == 4 {
        "<rect x=\"1\" y=\"1\" width=\"14\" height=\"14\" rx=\"4\"/><path d=\"M8 4v4.6M8 11.4v.2\" stroke=\"#fff\" stroke-width=\"2\" stroke-linecap=\"round\"/>".to_string()
    } else {
        (0..3).map(|at| format!("<rect x=\"{}\" y=\"{}\" width=\"3.4\" height=\"{}\" rx=\"1.2\" opacity=\"{}\"/>", 1.4 + 4.9 * f64::from(at), 9.5 - 3.6 * f64::from(at), 5.0 + 3.6 * f64::from(at), if at < level { "1" } else { ".28" })).collect()
    };
    let icon = Visual::Svg(format!("<svg viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\">{bars}</svg>"));
    Kind { text: title(word), color: Some(color), icon: Some(icon), ..Kind::default() }
}

pub fn rank(place: u32) -> (Kind, bool) {
    let color = match place {
        1 => Color::Amber,
        2 => Color::Slate,
        3 => Color::Orange,
        _ => Color::Stone,
    };
    let icon = if place == 1 { drawn(icons::trophy()) } else if place < 4 { drawn(icons::medal()) } else { None };
    (Kind { text: format!("#{place}"), color: Some(color), icon, ..Kind::default() }, place < 4)
}
