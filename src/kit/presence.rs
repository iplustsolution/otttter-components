use crate::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Presence {
    pub key: &'static str,
    pub say: &'static str,
    pub color: Color,
    pub path: &'static str,
}

const DISC: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0Z";
const RING: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0ZM6 2.4a3.6 3.6 0 1 0 0 7.2 3.6 3.6 0 0 0 0-7.2Z";
const MOON: &str = "M5.2.1A6 6 0 1 0 11.9 6.8 4.8 4.8 0 0 1 5.2.1Z";
const BLOCK: &str = "M2.5 0h7A2.5 2.5 0 0 1 12 2.5v7A2.5 2.5 0 0 1 9.5 12h-7A2.5 2.5 0 0 1 0 9.5v-7A2.5 2.5 0 0 1 2.5 0Z";
const MINUS: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0ZM3 5v2h6V5Z";
const PLAY: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0ZM4.6 3.3v5.4L9 6Z";
const TARGET: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0ZM6 1.9a4.1 4.1 0 1 0 0 8.2 4.1 4.1 0 0 0 0-8.2ZM6 4a2 2 0 1 1 0 4 2 2 0 0 1 0-4Z";
const PHONE: &str = "M4 0h4a1.6 1.6 0 0 1 1.6 1.6v8.8A1.6 1.6 0 0 1 8 12H4a1.6 1.6 0 0 1-1.6-1.6V1.6A1.6 1.6 0 0 1 4 0ZM3.9 1.9v6.4h4.2V1.9Z";
const ALERT: &str = "M6 .4c.5 0 .9.3 1.1.7l4.7 8.7c.4.8-.2 1.8-1.1 1.8H1.3c-.9 0-1.5-1-1.1-1.8L4.9 1.1C5.1.7 5.5.4 6 .4ZM5.2 4v3.4h1.6V4ZM5.2 8.3v1.5h1.6V8.3Z";
const CROSS: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0ZM4.4 3.2 3.2 4.4 4.8 6 3.2 7.6l1.2 1.2L6 7.2l1.6 1.6 1.2-1.2L7.2 6l1.6-1.6-1.2-1.2L6 4.8Z";
const TICK: &str = "M6 0a6 6 0 1 1 0 12A6 6 0 0 1 6 0ZM8.3 3.4 5.2 6.7 3.7 5.3 2.6 6.4l2.6 2.6 4.3-4.5Z";

const fn one(key: &'static str, say: &'static str, color: Color, path: &'static str) -> Presence {
    Presence { key, say, color, path }
}

pub const PRESENCES: [Presence; 15] = [
    one("online", "Online", Color::Emerald, DISC),
    one("away", "Away", Color::Amber, MOON),
    one("busy", "Busy", Color::Red, BLOCK),
    one("dnd", "Do not disturb", Color::Red, MINUS),
    one("offline", "Offline", Color::Stone, RING),
    one("live", "Live", Color::Rose, PLAY),
    one("meeting", "In a meeting", Color::Violet, BLOCK),
    one("focus", "Focusing", Color::Indigo, TARGET),
    one("mobile", "On a phone", Color::Emerald, PHONE),
    one("vacation", "On vacation", Color::Sky, MINUS),
    one("ok", "Operational", Color::Emerald, TICK),
    one("slow", "Slow", Color::Amber, ALERT),
    one("down", "Down", Color::Red, CROSS),
    one("repair", "Under repair", Color::Blue, TARGET),
    one("unknown", "Unknown", Color::Stone, RING),
];

fn key(text: &str) -> Option<&'static str> {
    Some(match text.trim().to_ascii_lowercase().replace(['-', '_'], " ").as_str() {
        "online" | "active" | "available" | "here" => "online",
        "away" | "idle" | "brb" | "be right back" => "away",
        "busy" | "occupied" => "busy",
        "dnd" | "do not disturb" => "dnd",
        "offline" | "invisible" | "inactive" => "offline",
        "live" | "streaming" | "recording" | "on air" => "live",
        "meeting" | "in a meeting" | "call" | "in a call" | "presenting" => "meeting",
        "focus" | "focusing" | "deep work" => "focus",
        "mobile" | "phone" | "on a phone" => "mobile",
        "vacation" | "holiday" | "on vacation" | "out of office" | "ooo" => "vacation",
        "ok" | "operational" | "healthy" | "up" | "running" | "passing" => "ok",
        "slow" | "degraded" | "unstable" | "partial outage" => "slow",
        "down" | "outage" | "major outage" | "failed" | "failing" | "error" => "down",
        "repair" | "maintenance" | "under maintenance" | "under repair" => "repair",
        "unknown" | "pending" => "unknown",
        _ => return None,
    })
}

pub fn presence(text: &str) -> Option<Presence> {
    let key = key(text)?;
    PRESENCES.into_iter().find(|one| one.key == key)
}

impl Presence {
    pub fn svg(&self) -> String {
        format!(r#"<svg viewBox="0 0 12 12" fill="currentColor" aria-hidden="true"><path fill-rule="evenodd" d="{}"/></svg>"#, self.path)
    }
}
