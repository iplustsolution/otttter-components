use super::item::{crumb, CrumbItem};
use crate::kit::menu::address;

fn hex(byte: u8) -> Option<u8> {
    char::from(byte).to_digit(16).map(|digit| digit as u8)
}

pub fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let pair = (bytes[at] == b'%').then(|| Some(hex(*bytes.get(at + 1)?)? * 16 + hex(*bytes.get(at + 2)?)?)).flatten();
        out.push(pair.unwrap_or(bytes[at]));
        at += if pair.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).chars().filter(|c| !c.is_control()).collect()
}

pub fn titled(segment: &str) -> String {
    let text = decoded(segment).replace(['-', '_', '+'], " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => decoded(segment),
    }
}

pub fn from_path(path: &str, home: &str, names: &[(String, String)]) -> Vec<CrumbItem> {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let named = |whole: &str, part: &str| names.iter().find(|(key, _)| key == whole).or_else(|| names.iter().find(|(key, _)| key == part)).map(|(_, name)| name.clone());
    let mut items = Vec::new();
    let start = named("/", "/").unwrap_or_else(|| home.to_string());
    if !start.is_empty() {
        items.push(crumb(start).href("/"));
    }
    let mut whole = String::new();
    for part in path.split(['/', '\\']).filter(|part| !matches!(*part, "" | "." | "..")) {
        whole.push('/');
        whole.push_str(part);
        let name = named(&whole, part).unwrap_or_else(|| titled(part));
        if !name.is_empty() {
            items.push(crumb(name).href(&whole));
        }
    }
    items
}

pub fn destination(typed: &str) -> Option<String> {
    let typed = typed.trim().replace('\\', "/");
    if typed.is_empty() || typed.contains("://") {
        return None;
    }
    address(&format!("/{}", typed.trim_start_matches('/')))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub id: String,
    pub group: usize,
    pub into: Option<usize>,
}

pub fn walk(stops: &[Stop], at: usize, key: &str) -> Option<String> {
    let here = stops.get(at)?;
    let first = |group: usize| stops.iter().find(|stop| stop.group == group).map(|stop| stop.id.clone());
    if let (Some(into), "ArrowDown") = (here.into, key) {
        return first(into);
    }
    let row: Vec<&Stop> = stops.iter().filter(|stop| stop.group == here.group).collect();
    let mine = row.iter().position(|stop| stop.id == here.id)?;
    let last = row.len() - 1;
    let to = match (key, here.group) {
        ("Home", _) => 0,
        ("End", _) => last,
        ("ArrowLeft", 0) => mine.saturating_sub(1),
        ("ArrowRight", 0) => (mine + 1).min(last),
        ("ArrowUp", 1..) => (mine + last) % row.len(),
        ("ArrowDown", 1..) => (mine + 1) % row.len(),
        _ => return None,
    };
    (to != mine).then(|| row[to].id.clone())
}
