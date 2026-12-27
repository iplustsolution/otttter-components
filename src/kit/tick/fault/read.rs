use super::item::{tofix, ToFix};
use super::sign::private;
use crate::kit::tree::twig::Kind;
use crate::TreeData;

const MOST: usize = 2000;
const LISTS: [&str; 14] = [
    "errors", "issues", "violations", "invalid-params", "invalidparams", "fielderrors", "field-errors", "formerrors", "validation-errors", "validationerrors", "detail", "details", "fields", "error",
];
const TEXTS: [&str; 10] = ["message", "msg", "detail", "reason", "description", "defaultmessage", "error", "title", "error-description", "text"];
const PLACES: [&str; 11] = ["field", "param", "property", "propertypath", "attribute", "attr", "loc", "path", "target", "key", "name"];
const CODES: [&str; 6] = ["code", "error-code", "errorcode", "rule", "keyword", "type"];
const VALUES: [&str; 5] = ["value", "rejectedvalue", "input", "received", "attemptedvalue"];
const HELPS: [&str; 5] = ["hint", "help", "how", "suggestion", "fix"];
const WHOLE: [&str; 8] = ["non-field-errors", "-errors", "--all--", "-form", "form", "base", "root", "general"];
const REQUESTS: [&str; 8] = ["request-id", "requestid", "trace-id", "traceid", "correlation-id", "correlationid", "x-request-id", "instance"];
const WAITS: [&str; 4] = ["retry-after", "retryafter", "retry-in", "wait"];
const OUTER: [&str; 12] = ["body", "query", "header", "headers", "data", "attributes", "relationships", "input", "formdata", "payload", "request", "params"];
const META: [&str; 10] = ["status", "statuscode", "success", "ok", "timestamp", "version", "method", "url", "docs", "documentation-url"];

#[derive(Default)]
pub struct Answer {
    pub fixes: Vec<ToFix>,
    pub title: Option<String>,
    pub request: Option<String>,
    pub wait: Option<u32>,
    pub broken: bool,
}

#[derive(Default)]
struct Leaf {
    name: String,
    value: Option<String>,
    kids: Vec<Leaf>,
    list: bool,
}

pub struct Names<'a> {
    pub rows: &'a [Vec<String>],
    pub prefix: &'a str,
}

fn plain(name: &str) -> String {
    name.trim().to_lowercase().replace('_', "-")
}

fn grown(data: &TreeData) -> Leaf {
    let mut path: Vec<Leaf> = vec![Leaf::default()];
    let close = |path: &mut Vec<Leaf>, deep: usize| {
        while path.len() > deep + 1 {
            if let (Some(last), Some(above)) = (path.pop(), path.last_mut()) {
                above.kids.push(last);
            }
        }
    };
    for leaf in data.leaves() {
        close(&mut path, leaf.deep);
        let (kind, text) = leaf.twig.value.clone().unwrap_or((Kind::Null, String::new()));
        path.push(Leaf {
            name: leaf.twig.name.clone(),
            value: matches!(kind, Kind::Text | Kind::Number | Kind::Yes).then_some(text),
            kids: Vec::new(),
            list: kind == Kind::Array,
        });
    }
    close(&mut path, 0);
    let mut root = path.pop().unwrap_or_default();
    root.list = !root.kids.is_empty() && root.kids.iter().enumerate().all(|(at, kid)| kid.name == at.to_string());
    root
}

impl Leaf {
    fn kid(&self, names: &[&str]) -> Option<&Leaf> {
        names.iter().find_map(|name| self.kids.iter().find(|kid| plain(&kid.name) == *name))
    }

    fn text(&self, names: &[&str]) -> Option<String> {
        names.iter().find_map(|name| self.kids.iter().find(|kid| plain(&kid.name) == *name).and_then(|kid| kid.value.clone())).filter(|text| !text.trim().is_empty())
    }

    fn many(&self) -> bool {
        self.value.is_none() && !self.kids.is_empty()
    }

    fn record(&self) -> bool {
        let among = |kid: &Leaf, names: &[&str]| names.contains(&plain(&kid.name).as_str());
        let placed = self.kids.iter().any(|kid| among(kid, &PLACES) || among(kid, &["source"]));
        !self.list && self.text(&TEXTS).is_some() && (placed || !self.kids.iter().any(|kid| kid.list && !among(kid, &LISTS)))
    }
}

fn steps(text: &str) -> Vec<String> {
    let text = text.trim().trim_start_matches(['#', '$']);
    text.split(['.', '/', '[', ']']).filter(|part| !part.is_empty()).map(Into::into).collect()
}

fn spoken(name: &str) -> String {
    let mut out = String::new();
    let mut before = ' ';
    for letter in name.chars() {
        if matches!(letter, '_' | '-' | ' ') {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
        } else if letter.is_uppercase() && before.is_lowercase() {
            out.push(' ');
            out.extend(letter.to_lowercase());
        } else if out.is_empty() {
            out.extend(letter.to_uppercase());
        } else {
            out.push(letter);
        }
        before = letter;
    }
    out.trim_end().into()
}

struct Reader<'a> {
    names: Names<'a>,
    fixes: Vec<ToFix>,
}

impl Reader<'_> {
    fn add(&mut self, path: &[String], text: String, code: Option<String>, value: Option<String>, how: Option<String>, row: Option<String>) {
        if self.fixes.len() >= MOST || text.trim().is_empty() {
            return;
        }
        let mut path: Vec<String> = path.iter().filter(|part| !part.is_empty()).cloned().collect();
        while path.len() > 1 && OUTER.contains(&plain(&path[0]).as_str()) {
            path.remove(0);
        }
        let whole = path.join(".");
        let last = path.iter().rev().find(|part| part.parse::<usize>().is_err()).cloned().unwrap_or_default();
        let at = path.iter().rev().find_map(|part| part.parse::<usize>().ok()).map(|at| (at + 1).to_string());
        let named = |key: &str| self.names.rows.iter().find(|row| row.first().is_some_and(|name| name == key));
        let row_named = named(&whole).or_else(|| named(&last));
        let label = row_named.and_then(|row| row.get(1)).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| spoken(&last));
        let id = row_named.and_then(|row| row.get(2)).filter(|id| !id.is_empty()).cloned().unwrap_or_else(|| if path.is_empty() { String::new() } else { format!("{}{}", self.names.prefix, path.join("-")) });
        let mut made = tofix(label, text.trim()).field(id);
        made.code = code.filter(|code| code.chars().count() < 40);
        made.value = value.filter(|value| !value.trim().is_empty() && value.chars().count() < 200);
        made.how = how;
        made.row = row.or(at);
        if path.is_empty() && made.code.is_some() {
            made.sort = Some("server".into());
        }
        self.fixes.push(if path.iter().any(|part| private(part)) { made.secret() } else { made.guarded() });
    }

    fn record(&mut self, leaf: &Leaf, above: &[String]) {
        let mut path = above.to_vec();
        let source = leaf.kid(&["source"]).and_then(|source| source.text(&["pointer", "parameter", "header"]));
        let extra = leaf.kid(&["extensions", "meta", "context"]);
        let place = PLACES.iter().find_map(|name| leaf.kids.iter().find(|kid| plain(&kid.name) == *name && (kid.value.is_some() || kid.list)));
        if let Some(source) = source {
            path.extend(steps(&source));
        } else if let Some(field) = extra.and_then(|extra| extra.text(&["field", "param", "property"])) {
            path.extend(steps(&field));
        } else if let Some(place) = place {
            match &place.value {
                Some(text) => path.extend(steps(text)),
                None => path.extend(place.kids.iter().filter_map(|kid| kid.value.clone())),
            }
        }
        let code = leaf.text(&CODES).or_else(|| extra.and_then(|extra| extra.text(&CODES)));
        let text = leaf.text(&TEXTS).unwrap_or_default();
        self.add(&path, text, code, leaf.text(&VALUES), leaf.text(&HELPS), leaf.text(&["row", "line"]));
    }

    fn walk(&mut self, leaf: &Leaf, path: &[String]) {
        if let Some(text) = &leaf.value {
            return self.add(path, text.clone(), None, None, None, None);
        }
        let inner = leaf.kids.iter().find(|kid| kid.many() && LISTS.contains(&plain(&kid.name).as_str()));
        if leaf.record() {
            return match inner {
                Some(inner) => self.walk(inner, path),
                None => self.record(leaf, path),
            };
        }
        for (at, kid) in leaf.kids.iter().enumerate() {
            let name = plain(&kid.name);
            let mut path = path.to_vec();
            let quiet = WHOLE.contains(&name.as_str()) || LISTS.contains(&name.as_str());
            if leaf.list && kid.many() && !kid.record() {
                path.push(at.to_string());
            } else if !leaf.list && !quiet {
                path.extend(steps(&kid.name));
            }
            self.walk(kid, &path);
        }
    }
}

pub fn answer(text: &str, names: Names<'_>) -> Answer {
    let text = text.trim();
    if text.is_empty() {
        return Answer::default();
    }
    let Ok(data) = TreeData::json(text) else {
        let short = text.chars().count() < 240 && !text.starts_with(['<', '{', '[']);
        return Answer { fixes: vec![tofix("", if short { text } else { "" }).kind("server")], broken: !short, ..Answer::default() };
    };
    let root = grown(&data);
    let mut reader = Reader { names, fixes: Vec::new() };
    let lists: Vec<&Leaf> = LISTS.iter().flat_map(|name| root.kids.iter().filter(move |kid| plain(&kid.name) == *name && kid.many())).collect();
    if root.list {
        reader.walk(&root, &[]);
    } else {
        for list in lists.iter().take(if lists.iter().any(|list| plain(&list.name) == "fielderrors") { 2 } else { 1 }) {
            reader.walk(list, &[]);
        }
    }
    let inner = lists.iter().find(|list| !list.list);
    let look = |names: &[&str]| root.text(names).or_else(|| inner.and_then(|inner| inner.text(names)));
    let code = look(&["code", "error-code", "errorcode", "status", "statuscode"]);
    let mut title = root.text(&["title", "message", "error-description"]).filter(|_| !reader.fixes.is_empty());
    if reader.fixes.is_empty() && !root.list {
        match root.text(&TEXTS) {
            Some(text) => reader.add(&[], text, code, None, root.text(&HELPS), None),
            None => {
                for kid in root.kids.iter().filter(|kid| {
                    let name = plain(&kid.name);
                    !META.contains(&name.as_str()) && !REQUESTS.contains(&name.as_str()) && !CODES.contains(&name.as_str()) && !WAITS.contains(&name.as_str())
                }) {
                    let path = if WHOLE.contains(&plain(&kid.name).as_str()) { Vec::new() } else { steps(&kid.name) };
                    reader.walk(kid, &path);
                }
            }
        }
    }
    if let [only] = &reader.fixes[..] {
        title = title.filter(|title| *title != only.text);
    }
    let broken = reader.fixes.is_empty() && root.kids.is_empty() && !text.starts_with(['{', '[']);
    Answer {
        fixes: reader.fixes,
        title,
        request: look(&REQUESTS),
        wait: look(&WAITS).and_then(|wait| wait.parse::<f64>().ok()).filter(|wait| wait.is_finite() && *wait > 0.0).map(|wait| wait.ceil().min(86_400.0) as u32),
        broken,
    }
}
